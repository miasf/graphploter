//! 反復の歩み（文書 25 の 2.5・FV4）と、関数の列（FV11 の後半。#379）。
//!
//! - 届く文: `@orbit(G,(4,1),20)`・`{descent}(f,(4,1),h,20)`・`F_(n+1)(x)=1+@int(0,x)…`・`F_0(x)=1`
//! - [`orbit`] は今ある命令と同じ名前。1 つ目の引数が自分の写像の名前のときだけ受け、ほかは [`Shaped::No`] で今までの道
//! - 初めの点は [`Row::handle`] でつかめる（引数の数に書き戻す）。1 歩ずつの ▶ は `Part::Shown`、方法ごとの色は `Layer::tone`
//! - 歩みを進めるのは [`walk`]（式の種類によらない）。1 歩の決まりは [`Rule`]、行く先（収束・周期・発散）の見分けは [`Walk::judge`]
//! - ⚙ の鍵: `method`（orbit。`newton` なら $G(p) = 0$ を解く）・`gradient`・`momentum`・`newton`・`coordinate`・`beta`（descent）・
//!   `contours`・`numbers`・`graph`（`value`・`coords`・`step`）・`log`
//! - 関数の列は [`claim`]（`Claim::indexed` を真にすると、ほかの行の `F_5(x)` が [`super::ValueFn`] に届く）と [`row`]
//! - テストは `core/tests/view_steps.rs`

mod whole;

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;

use fieldnum::cheb;

use super::{Arg, Claim, Known, Row, Shaped, Use};
use crate::diff::{diff, div, sub};
use crate::eval::{as_real, Params, Program};
use crate::expand::{Expander, Val};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};
use crate::scene::{Act, Action, Follow, Frames, Label, Layer, MiniSeries, Part, Role, Scene, Series, Target, Track, BREAK, P3};
use crate::timing;

/// 行く先（収束・発散・周期）を見るために、書いた歩数より先まで計算する歩数（絵には入れない）
const AHEAD: usize = 10_000;
/// 1 回に続けて進める歩数（この間は時間を見ない）
const CHUNK: usize = 256;
/// ▶ のコマの数の目安（これより長い歩みは、1 コマで何歩か進める。歩みの点は全部描く）
const FRAMES: usize = 2000;
/// 点ごとの札（たたくと出る）を付ける歩数。これより長い歩みは付けない
const TAGS: usize = 5000;

// ---------------------------------------------------------------------------
// 歩み（式の種類によらない）
// ---------------------------------------------------------------------------

/// 1 歩の決まり。$d$ 成分の点を写す
enum Rule {
    /// $p \mapsto G(p)$
    Map(Vec<Program>),
    /// $p \mapsto p - h\nabla f(p)$
    Gradient { slope: Vec<Program>, h: f64 },
    /// $v \mapsto \beta v - h\nabla f(p),\ p \mapsto p + v$
    Momentum { slope: Vec<Program>, h: f64, beta: f64 },
    /// 1 歩に 1 つの座標だけ $-h\,\partial f/\partial x_k$ 動かす（座標は順番に）
    Coordinate { slope: Vec<Program>, h: f64 },
    /// $F(p) = 0$ のニュートン法 $p \mapsto p - F'(p)^{-1}F(p)$（`jacobian` は行の順に d × d 個）
    Newton { field: Vec<Program>, jacobian: Vec<Program> },
}

/// 点（初めの 3 つ）と速さ（後ろの 3 つ。慣性つきだけ）
type State = [f64; 6];

/// 計算できない 1 歩
enum Stuck {
    /// 値が無い・有限でない
    Undefined,
    /// ニュートン法の連立方程式が解けない
    Singular,
}

fn values(progs: &[Program], p: &[f64]) -> Vec<f64> {
    let cols: Vec<&[f64]> = p.chunks(1).collect();
    progs
        .iter()
        .map(|g| {
            let mut out = [f64::NAN];
            g.eval_batch_real(&cols, &mut out);
            out[0]
        })
        .collect()
}

/// 連立 1 次方程式 $Ax = b$（$d \le 3$。部分的な軸の選び）。軸がほとんど 0 なら `None`
fn solve(mut a: Vec<f64>, mut b: Vec<f64>) -> Option<Vec<f64>> {
    let d = b.len();
    let size = a.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    for c in 0..d {
        let top = (c..d).max_by(|i, j| a[i * d + c].abs().total_cmp(&a[j * d + c].abs()))?;
        if a[top * d + c].abs() <= 1e-14 * size {
            return None;
        }
        for k in 0..d {
            a.swap(c * d + k, top * d + k);
        }
        b.swap(c, top);
        for r in c + 1..d {
            let m = a[r * d + c] / a[c * d + c];
            for k in c..d {
                a[r * d + k] -= m * a[c * d + k];
            }
            b[r] -= m * b[c];
        }
    }
    for c in (0..d).rev() {
        let s: f64 = (c + 1..d).map(|k| a[c * d + k] * b[k]).sum();
        b[c] = (b[c] - s) / a[c * d + c];
    }
    Some(b)
}

impl Rule {
    /// `k` 番目の点から次の点へ
    fn next(&self, k: usize, s: &State, d: usize) -> Result<State, Stuck> {
        let mut out = *s;
        let p = &s[..d];
        match self {
            Rule::Map(g) => out[..d].copy_from_slice(&values(g, p)),
            Rule::Gradient { slope, h } => {
                for (o, g) in out.iter_mut().zip(values(slope, p)) {
                    *o -= h * g;
                }
            }
            Rule::Momentum { slope, h, beta } => {
                for (c, g) in values(slope, p).into_iter().enumerate() {
                    out[3 + c] = beta * s[3 + c] - h * g;
                    out[c] = s[c] + out[3 + c];
                }
            }
            Rule::Coordinate { slope, h } => {
                let c = k % d;
                out[c] -= h * values(&slope[c..=c], p)[0];
            }
            Rule::Newton { field, jacobian } => {
                let (f, j) = (values(field, p), values(jacobian, p));
                if f.iter().chain(&j).any(|v| !v.is_finite()) {
                    return Err(Stuck::Undefined);
                }
                // もう解の上なら、行列が逆にできなくても動かない
                if f.iter().any(|v| *v != 0.0) {
                    for (o, v) in out.iter_mut().zip(solve(j, f).ok_or(Stuck::Singular)?) {
                        *o -= v;
                    }
                }
            }
        }
        if out.iter().all(|v| v.is_finite()) { Ok(out) } else { Err(Stuck::Undefined) }
    }

    /// 同じ点に戻ったと言える歩数の区切り（座標ごとは、同じ座標の番のときだけ比べる）
    fn beat(&self, d: usize) -> usize {
        if matches!(self, Rule::Coordinate { .. }) { d } else { 1 }
    }
}

/// 歩みの行く先（番号は歩みの番号）
#[derive(Debug, Clone, Copy, PartialEq)]
enum Fate {
    /// この番号の点から、丸めの大きさまで動かない
    Fixed(usize),
    /// この番号の点と、周期だけ前の点が同じ
    Period(usize, usize),
    /// この番号の点が、とても大きい
    Diverges(usize),
    /// この番号の点の値が無い
    Undefined(usize),
    /// この番号の点へのニュートン法の 1 歩が決まらない
    Singular(usize),
}

impl Fate {
    /// その先の点が無いもの
    fn stops(self) -> bool {
        matches!(self, Fate::Diverges(_) | Fate::Undefined(_) | Fate::Singular(_))
    }
}

/// 歩みの途中の状態（時間で区切ったら、覚えておいて続きから進める）
#[derive(Clone)]
struct Walk {
    d: usize,
    /// 初めの点からの点（書いた歩数まで。発散・値なしの点は入れない）
    path: Vec<P3>,
    state: State,
    /// 今の点の番号
    k: usize,
    /// 見くらべる点（番号が 2 のべきの所で置き直す。周期を見つける）
    mark: State,
    mark_at: usize,
    /// 続けて動かなかった歩数
    still: usize,
    /// 点の大きさの物差し（丸めの大きさを決める）
    first: f64,
    fate: Option<Fate>,
    done: bool,
}

/// 成分の絶対値の最大
fn size(v: &[f64]) -> f64 {
    v.iter().fold(0.0, |m, x| m.max(x.abs()))
}

fn gap(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).fold(0.0, |m, (x, y)| m.max((x - y).abs()))
}

impl Walk {
    fn new(start: &[f64]) -> Walk {
        let mut state = [0.0; 6];
        state[..start.len()].copy_from_slice(start);
        let path = vec![[state[0], state[1], state[2]]];
        Walk { d: start.len(), path, state, k: 0, mark: state, mark_at: 0, still: 0, first: size(start), fate: None, done: false }
    }

    /// 次の点を見て、行く先が決まったかを調べる（`self.k` はもう次の番号）
    fn judge(&self, next: &State, moved: f64, beat: usize) -> Option<Fate> {
        let p = size(&next[..self.d]);
        if p > 1e12 * self.first.max(1.0) {
            return Some(Fate::Diverges(self.k));
        }
        let unit = f64::EPSILON * self.first.max(p);
        // 1 つの座標だけ動く方法・たまたま速さが 0 の歩みと間違えないように、続けて動かないことを見る
        if self.still > 2 * beat {
            return Some(Fate::Fixed(self.k - self.still));
        }
        // 丸めの分だけのずれ（64 個分）で前の点に戻り、しかもはっきり動いている
        let m = self.k - self.mark_at;
        (m > 1 && m % beat == 0 && gap(next, &self.mark) <= 64.0 * unit && moved > 1e6 * unit).then_some(Fate::Period(self.k, m))
    }

    /// `steps` 歩目までと、行く先を見る `ahead` 歩を進める。時間が来たら途中で返す（`done` が偽）
    fn run(&mut self, rule: &Rule, steps: usize, ahead: usize, job: &timing::Job) -> Result<(), String> {
        let beat = rule.beat(self.d);
        loop {
            for _ in 0..CHUNK {
                if self.k >= steps && (self.fate.is_some() || self.k >= steps.saturating_add(ahead)) {
                    self.done = true;
                    return Ok(());
                }
                let next = rule.next(self.k, &self.state, self.d);
                self.k += 1;
                let next = match next {
                    Ok(s) => s,
                    Err(why) => {
                        let far = size(&self.state[..self.d]) > 1e6 * self.first.max(1.0);
                        self.fate = Some(match why {
                            Stuck::Singular => Fate::Singular(self.k),
                            Stuck::Undefined if far => Fate::Diverges(self.k),
                            Stuck::Undefined => Fate::Undefined(self.k),
                        });
                        self.done = true;
                        return Ok(());
                    }
                };
                let moved = gap(&next[..self.d], &self.state[..self.d]);
                if self.k == 1 {
                    // 0 から始めたときの物差し
                    self.first = self.first.max(moved);
                }
                self.still = if moved <= 4.0 * f64::EPSILON * self.first.max(size(&next[..self.d])) { self.still + 1 } else { 0 };
                if self.fate.is_none() {
                    self.fate = self.judge(&next, moved, beat);
                    if self.fate.is_some_and(Fate::stops) {
                        self.done = true;
                        return Ok(());
                    }
                }
                if self.k.is_power_of_two() {
                    (self.mark, self.mark_at) = (next, self.k);
                }
                self.state = next;
                if self.k <= steps {
                    if self.path.len() == self.path.capacity() && self.path.try_reserve(self.path.len()).is_err() {
                        return Err(format!("歩みが長くて、覚えておく場所が足りません（{} 歩まで計算しました。歩数を減らしてください）", timing::count_text(self.k as f64)));
                    }
                    self.path.push([next[0], next[1], next[2]]);
                }
            }
            if job.out_of_time() {
                return Ok(());
            }
        }
    }
}

/// 歩みを計算する（前の頼みの続きがあれば、そこから）。鍵には、使う式と数の全部が要る
fn walk(rule: &Rule, start: &[f64], steps: usize, ahead: usize, key: &str) -> Result<Walk, String> {
    let mut w = match timing::resume::<Walk>(key) {
        timing::Resumed::Done(w) => {
            timing::save(key, w.clone(), true);
            return Ok(w);
        }
        timing::Resumed::Paused(w) => {
            timing::save(key, w.clone(), false);
            w
        }
        timing::Resumed::Continue(w) => {
            let mut w = w.unwrap_or_else(|| Walk::new(start));
            w.run(rule, steps, ahead, &timing::job())?;
            timing::save(key, w.clone(), w.done);
            w
        }
    };
    if !w.done {
        timing::note_unfinished(&format!("歩み {} 歩まで", timing::count_text(w.k as f64)));
        w.fate = w.fate.filter(|f| f.stops());
    }
    Ok(w)
}

// ---------------------------------------------------------------------------
// 文
// ---------------------------------------------------------------------------

/// 有効数字 5 桁の数
fn num(v: f64) -> String {
    if !v.is_finite() {
        return "値なし".into();
    }
    let a = v.abs();
    let s = if v == 0.0 {
        "0".into()
    } else if !(1e-4..1e6).contains(&a) {
        let e = a.log10().floor();
        let m = format!("{:.3}", v / 10f64.powf(e));
        format!("{}×10^{}", m.trim_end_matches('0').trim_end_matches('.'), e)
    } else {
        let digits = (4.0 - a.log10().floor()).clamp(0.0, 9.0) as usize;
        let t = format!("{v:.digits$}");
        if t.contains('.') { t.trim_end_matches('0').trim_end_matches('.').to_string() } else { t }
    };
    s.replace('-', "−")
}

fn point_text(p: &P3, d: usize, complex: bool) -> String {
    match (d, complex) {
        (1, _) => num(p[0]),
        (2, true) => format!("{} {} {}i", num(p[0]), if p[1] < 0.0 { "−" } else { "+" }, num(p[1].abs())),
        _ => format!("({})", p[..d].iter().map(|v| num(*v)).collect::<Vec<_>>().join(", ")),
    }
}

/// 行く先の文
fn fate_text(w: &Walk, steps: usize, complex: bool) -> String {
    let ahead = |k: usize| if k > steps { "この先 " } else { "" };
    // 丸めの残り（8.9×10^−16 など）は 0 と書く
    let dust = 1e4 * f64::EPSILON * w.first;
    let to = |p: &P3| point_text(&p.map(|v| if v.abs() <= dust { 0.0 } else { v }), w.d, complex);
    let end = [w.state[0], w.state[1], w.state[2]];
    match w.fate {
        Some(Fate::Fixed(0)) => "初めの点が動きません（動かない点です）".into(),
        Some(Fate::Fixed(k)) => format!("{}{k} 歩目で {} に収束（丸めの大きさまで動かなくなりました）", ahead(k), to(&end)),
        Some(Fate::Period(k, m)) => {
            // 何歩目からくり返すか（書いた歩数の中にあれば）
            let tol = 64.0 * f64::EPSILON * w.first.max(size(&end[..w.d]));
            let from = w.path.windows(m + 1).position(|q| gap(&q[0], &q[m]) <= tol);
            match from {
                Some(0) => format!("周期 {m}（{m} 歩ごとに同じ点へ戻ります）"),
                Some(j) => format!("{j} 歩目から周期 {m}（{m} 歩ごとに同じ点へ戻ります）"),
                None => format!("{}{k} 歩目までに周期 {m} に落ち着きます", ahead(k)),
            }
        }
        Some(Fate::Diverges(k)) => format!("{}{k} 歩目で発散（点の大きさが 10^12 を超えました）", ahead(k)),
        Some(Fate::Undefined(k)) => format!("{}{k} 歩目の値がありません（0 での割り算か、式の定義域の外です）", ahead(k)),
        Some(Fate::Singular(k)) => format!("{}{k} 歩目へ進めません（ニュートン法の 1 歩を決める連立方程式が解けません）", ahead(k)),
        None if w.done => format!("{} 歩目まで見ても、収束・周期・発散のどれとも決まりません", timing::count_text(w.k as f64)),
        None => String::new(),
    }
}

// ---------------------------------------------------------------------------
// 引数
// ---------------------------------------------------------------------------

/// 状態の変数の名前（利用者が書けない名前）
const VARS: [&str; 3] = ["#s0", "#s1", "#s2"];

fn vars(d: usize) -> Vec<Expr> {
    VARS[..d].iter().map(|v| Expr::Var((*v).into())).collect()
}

/// 初めの点。`complex` は、1 成分で実数でない数
struct Start {
    at: Vec<f64>,
    complex: bool,
}

fn start(row: &Row, arg: &Arg) -> Result<Start, String> {
    let parts = row.exprs(&arg.text)?;
    if parts.iter().any(|p| matches!(p, Expr::Tuple(_) | Expr::List(..))) {
        return Err("初めの点は 1 つだけにしてください（点の並びではなく、(4, 1) のような点 1 つ）".into());
    }
    if parts.len() > 3 {
        return Err(format!("初めの点は 1〜3 成分にしてください（今は {} 成分）", parts.len()));
    }
    if let [one] = parts.as_slice() {
        if crate::parser::uses_i(one) {
            let p = row.compile(one, &[]).map_err(|err| crate::eval::param_error(err, || "歩みの初めの点は、数とスライダーだけで書いてください".to_string()))?;
            let mut out = [num_complex::Complex64::new(0.0, 0.0)];
            p.eval_batch(&[], &mut out);
            if out[0].re.is_finite() && out[0].im.is_finite() && !as_real(out[0]).is_finite() {
                return Ok(Start { at: vec![out[0].re, out[0].im], complex: true });
            }
        }
    }
    Ok(Start { at: row.numbers(&arg.text, "歩みの初めの点")?, complex: false })
}

/// 歩数（0 以上の整数。上限は無い）
fn steps(row: &Row, arg: &Arg) -> Result<usize, String> {
    let n = row.number(&arg.text, "歩数")?;
    if n < 0.0 || n.fract() != 0.0 {
        return Err(format!("歩数は 0 以上の整数にしてください（今は {}。スライダーなら刻みを 1 に）", num(n)));
    }
    Ok(n as usize)
}

/// 名前だけの引数か（`G`・`phi`・`G_1`）
fn bare(text: &str) -> Option<String> {
    let name = super::unwritten(text);
    let ok = !text.contains("_(") && !name.is_empty() && name.chars().next().is_some_and(|c| c.is_alphabetic()) && name.chars().all(|c| c.is_alphanumeric() || c == '_');
    ok.then_some(name)
}

/// 関数 `name` に点を入れた式（成分ごと）。引数 1 つの関数 $G(\mathbf x)$ には、点をまるごと入れる
fn applied(row: &Row, name: &str, arity: usize, d: usize) -> Result<Vec<Expr>, String> {
    let out = if arity == 1 && d > 1 {
        // 定義の右辺に点を入れてから展開する（A 𝐱・𝐱/2 が成分ごとの式になるように）
        let defs = crate::expand::current_defs();
        let Some(crate::expand::Def::Function { args, body }) = defs.get(name) else { return Err(mismatch(name, arity, d)) };
        crate::expand::note_used(name);
        row.expanded(&body.substitute(&|v: &str| (v == args[0]).then(|| Expr::Tuple(vars(d)))))?
    } else {
        row.expanded(&Expr::Apply { name: name.into(), primes: 0, args: vars(d) })?
    };
    if out.iter().any(|e| matches!(e, Expr::Matrix { .. } | Expr::Tuple(_) | Expr::List(..))) {
        return Err(format!("{name} の値は、数か、点 (a, b) の形にしてください（行列やリストのままでは歩みになりません）"));
    }
    Ok(out)
}

/// 点の成分の数と、関数の引数の数が合わないときの誤り
fn mismatch(name: &str, arity: usize, d: usize) -> String {
    let example = ["1", "(4, 1)", "(4, 1, 2)"][(arity - 1).min(2)];
    format!("{name} は引数が {arity} 個ですが、初めの点は {d} 成分です（初めの点を {example} のように {arity} 成分にしてください）")
}

/// $\partial F_r/\partial x_c$ を行の順に
fn jacobian(field: &[Expr]) -> Result<Vec<Expr>, String> {
    field.iter().flat_map(|f| VARS[..field.len()].iter().map(move |v| diff(f, v))).collect()
}

fn compiled(row: &Row, es: &[Expr], d: usize) -> Result<Vec<Program>, String> {
    es.iter().map(|e| row.compile(e, &VARS[..d]).map_err(own_words)).collect()
}

/// 決まっていない文字の誤り「変数 'k' はここでは使えません（使える変数: #s0, #s1）」の後ろを、内部の名前を見せずに直し方にする
/// （頭の文は、画面がスライダーを足すボタンに使うので変えない）
fn own_words(e: String) -> String {
    match e.split_once("（使える変数: #s0") {
        Some((head, _)) => format!("{head}（スライダーの行を足すか、関数の引数に入れてください）"),
        None => e,
    }
}

/// 途中を覚える鍵。式は定義を展開したもの（[`Row::key`] には、定義の行の中身が入らない）、数はスライダーの値を入れたもの
fn key(row: &Row, what: &str, es: &[Expr], numbers: &[f64]) -> String {
    timing::digest(&[&"steps", &what, &es, &numbers, &row.params])
}

// ---------------------------------------------------------------------------
// orbit(G, 点, 歩数)
// ---------------------------------------------------------------------------

/// 歩み 1 本の点（誤差の図 `convergence.rs` が読む）
#[derive(Debug, Clone)]
pub(super) struct Path {
    /// 方法の名前
    pub name: String,
    pub d: usize,
    /// 初めの点から、書いた歩数まで
    pub points: Vec<P3>,
    /// 動かなくなった点（収束したときだけ）
    pub end: Option<P3>,
}

impl Path {
    fn of(name: &str, w: &Walk) -> Path {
        let end = [w.state[0], w.state[1], w.state[2]];
        Path { name: name.into(), d: w.d, points: w.path.clone(), end: matches!(w.fate, Some(Fate::Fixed(_))).then_some(end) }
    }
}

/// `orbit(…)`・`descent(…)` の行の歩み（写像の名前で書いた歩みでなければ空）
pub(super) fn paths(row: &Row) -> Result<Vec<Path>, String> {
    let mut out = Vec::new();
    match super::head(row.source).map(|h| h.name).as_deref() {
        Some("orbit") => orbit_into(row, &mut out)?,
        Some("descent") => descent_into(row, &mut out)?,
        _ => Shaped::No,
    };
    Ok(out)
}

/// `orbit(G, 点, 歩数)` の行
pub fn orbit(row: &Row) -> Result<Shaped, String> {
    orbit_into(row, &mut Vec::new())
}

fn orbit_into(row: &Row, out: &mut Vec<Path>) -> Result<Shaped, String> {
    let args = row.args();
    let defs = crate::expand::current_defs();
    let Some(name) = args.first().and_then(|a| bare(&a.text)) else {
        // 写像を G(x, y) と書いた
        let called = args.first().and_then(|a| a.text.split_once('(')).map(|(f, _)| super::unwritten(f)).filter(|f| crate::expand::function_arity(f).is_some());
        return match called {
            Some(f) if args.len() == 3 => Err(format!("1 つ目には、写像の名前 {f} だけを書いてください（orbit({f}, 初めの点, 歩数)）")),
            _ => Ok(Shaped::No),
        };
    };
    let Some(arity) = crate::expand::function_arity(&name) else {
        // どこにも無い名前（行列・数列・スライダー・今までの関数でもない）だけ、何を足せばよいかを言う
        let unknown = args.len() == 3
            && !args[0].text.contains('_')
            && defs.get(&name).is_none()
            && defs.seq(&name).is_none()
            && !row.params.contains_key(&name)
            && row.claim(&name).is_none();
        if args.len() == 3 && !crate::expand::definable(&name) {
            return Err(format!("{name} は座標や定数の文字なので、写像の名前には使えません（G や F のような名前にしてください）"));
        }
        if unknown && Func::all().any(|f| f.names().contains(&name.as_str())) {
            return Err(format!("{name} は、G(x) = {name}(x) のように自分の関数にしてから、orbit(G, …) と書いてください"));
        }
        if unknown {
            return Err(format!("写像 {name} がありません（{name}(x, y) = … の行を足してください。行列なら {name} = … の行）"));
        }
        return Ok(Shaped::No);
    };
    let [_, from, count] = args.as_slice() else {
        return Err(format!("歩みは orbit({name}, 初めの点, 歩数) の形で書いてください（例: orbit({name}, {}, 20)）", ["1", "(4, 1)", "(4, 1, 2)"][(arity.max(1) - 1).min(2)]));
    };
    let first = start(row, from)?;
    let n = steps(row, count)?;
    let newton = row.settings.text("method") == Some("newton");
    let d = if first.complex { 1 } else { first.at.len() };
    if arity != d && arity != 1 {
        return Err(mismatch(&name, arity, d));
    }
    let mut field = applied(row, &name, arity, d)?;
    if field.len() != d && arity != d {
        return Err(mismatch(&name, arity, d));
    }
    if field.len() != d {
        return Err(format!("{name} の値は {} 成分ですが、点は {d} 成分です（歩みには、点と同じ数の成分の値が要ります）", field.len()));
    }
    let complex = first.complex || (d == 1 && crate::parser::uses_i(&field[0]));
    let mut at = first.at;
    // ニュートン法。1 成分なら p − G/G′ をそのまま写像にする（複素数でも同じ）
    if newton && d == 1 {
        let slope = diff(&field[0], VARS[0])?;
        field = vec![sub(Expr::Var(VARS[0].into()), div(field[0].clone(), slope))];
    }
    let rule = if complex {
        // z = u + iv の実部と虚部
        let z = Expr::Bin(
            BinOp::Add,
            Box::new(Expr::Var(VARS[0].into())),
            Box::new(Expr::Bin(BinOp::Mul, Box::new(Expr::Const(Constant::I)), Box::new(Expr::Var(VARS[1].into())))),
        );
        let w = field[0].substitute(&|v: &str| (v == VARS[0]).then(|| z.clone()));
        field = vec![Expr::Call(Func::Re, vec![w.clone()]), Expr::Call(Func::Im, vec![w])];
        at.resize(2, 0.0);
        Rule::Map(compiled(row, &field, 2)?)
    } else if newton && d > 1 {
        Rule::Newton { jacobian: compiled(row, &jacobian(&field)?, d)?, field: compiled(row, &field, d)? }
    } else {
        Rule::Map(compiled(row, &field, d)?)
    };
    let kind = if newton { "ニュートン法の歩み" } else { "反復の歩み" };
    if !row.draw {
        return Ok(Shaped::Scene(Scene::new(kind)));
    }
    let numbers: Vec<f64> = at.iter().copied().chain([n as f64, f64::from(u8::from(newton))]).collect();
    let w = walk(&rule, &at, n, AHEAD, &key(row, &name, &field, &numbers))?;
    out.push(Path::of(kind, &w));
    let mut s = Scene::new(format!("{kind}（{}）", walked(&w, n)));
    if newton {
        s.note(format!("{name} = 0 をニュートン法で解きます"));
    }
    let track = Drawn { w: &w, name: kind, heights: None, unit: 0.0 };
    draw(row, &mut s, n, &[track], complex, from);
    Ok(Shaped::Scene(s))
}

/// 種類の文の歩数（途中で止まったら、何歩目まで描いたか）
fn walked(w: &Walk, n: usize) -> String {
    if w.path.len() > n { format!("{n} 歩") } else { format!("{n} 歩のうち {} 歩目まで", w.path.len() - 1) }
}

// ---------------------------------------------------------------------------
// descent(f, 点, h, 歩数)
// ---------------------------------------------------------------------------

/// `descent(f, 点, h, 歩数)` の行
pub fn descent(row: &Row) -> Result<Shaped, String> {
    descent_into(row, &mut Vec::new())
}

fn descent_into(row: &Row, out: &mut Vec<Path>) -> Result<Shaped, String> {
    let args = row.args();
    let [target, from, step, count] = args.as_slice() else {
        return Err("勾配降下の歩みは descent(f, 初めの点, 歩幅, 歩数) の形で書いてください（例: descent(f, (4, 1), 0.1, 20)）".into());
    };
    let first = start(row, from)?;
    if first.complex {
        return Err("勾配降下の初めの点は、実数にしてください".into());
    }
    let (at, d) = (first.at.clone(), first.at.len());
    let h = row.number(&step.text, "歩幅")?;
    if h == 0.0 {
        return Err("歩幅が 0 なので動きません（0.1 のような正の数にしてください）".into());
    }
    let n = steps(row, count)?;
    let name = bare(&target.text);
    let value = match name.as_deref().and_then(|f| crate::expand::function_arity(f).map(|a| (f, a))) {
        Some((f, arity)) if arity != d => return Err(mismatch(f, arity, d)),
        Some((f, arity)) => applied(row, f, arity, d)?,
        None => {
            if let Some(f) = name.as_deref().filter(|f| !["x", "y", "z", "e", "pi"].contains(f) && !row.params.contains_key(*f)) {
                if crate::expand::current_defs().get(f).is_none() && row.claim(f).is_none() {
                    let xs = ["x", "x, y", "x, y, z"][d - 1];
                    return Err(format!("関数 {f} がありません（{f}({xs}) = … の行を足してください）"));
                }
            }
            // x, y, z の式（`x^2 + 10y^2`）
            let es = row.exprs(&target.text)?;
            let to = |v: &str| ["x", "y", "z"][..d].iter().position(|c| *c == v).map(|k| Expr::Var(VARS[k].into()));
            es.iter().map(|e| e.substitute(&to)).collect()
        }
    };
    let [f] = value.as_slice() else {
        return Err(format!("勾配降下に使う関数の値は、数 1 つにしてください（今は {} 成分。点を写す写像の歩みは orbit(G, 点, 歩数)）", value.len()));
    };
    if let Some(c) = ["x", "y", "z"][d..].iter().find(|c| f.uses_var(c)) {
        return Err(format!("式に {c} がありますが、初めの点は {d} 成分です（初めの点の成分を、変数の数にそろえてください）"));
    }
    let height = row.compile(f, &VARS[..d]).map_err(own_words)?;
    let slope: Vec<Expr> = VARS[..d].iter().map(|v| diff(f, v)).collect::<Result<_, _>>()?;
    let compiled_slope = || compiled(row, &slope, d);
    // 方法（初めの 1 つが行の色。小さなグラフの色も同じ順）
    let beta = row.settings.number("beta", 0.9);
    let on = |key: &str| row.settings.on(key, false);
    let mut methods: Vec<(&str, Rule)> = Vec::new();
    if row.settings.on("gradient", true) || !(on("momentum") || on("newton") || on("coordinate")) {
        methods.push(("勾配降下", Rule::Gradient { slope: compiled_slope()?, h }));
    }
    if on("momentum") {
        methods.push(("慣性つき", Rule::Momentum { slope: compiled_slope()?, h, beta }));
    }
    if on("newton") {
        methods.push(("ニュートン法", Rule::Newton { field: compiled_slope()?, jacobian: compiled(row, &jacobian(&slope)?, d)? }));
    }
    if on("coordinate") {
        methods.push(("座標ごと", Rule::Coordinate { slope: compiled_slope()?, h }));
    }
    let kind = format!("{}の歩み", methods[0].0);
    if !row.draw {
        return Ok(Shaped::Scene(Scene::new(kind)));
    }
    let numbers: Vec<f64> = at.iter().copied().chain([n as f64, h, beta]).collect();
    let walks: Vec<Walk> =
        methods.iter().map(|(what, rule)| walk(rule, &at, n, AHEAD, &key(row, what, std::slice::from_ref(f), &numbers))).collect::<Result<_, _>>()?;
    out.extend(methods.iter().zip(&walks).map(|((what, _), w)| Path::of(what, w)));
    let mut s = Scene::new(format!("{kind}（{}）", walked(&walks[0], n)));
    if h < 0.0 {
        s.note("歩幅が負なので、f が増える向きへ進みます");
    }
    if row.settings.on("contours", true) {
        level_lines(row, &mut s, &height, d);
    }
    let heights: Vec<Vec<f64>> = walks.iter().map(|w| heights(&height, &w.path, d)).collect();
    let drawn: Vec<Drawn> = methods.iter().zip(&walks).zip(&heights).map(|(((name, _), w), hs)| Drawn { w, name, heights: Some(hs), unit: h }).collect();
    draw(row, &mut s, n, &drawn, false, from);
    for ((what, rule), w) in methods.iter().zip(&walks) {
        if let (Rule::Newton { jacobian, .. }, Some(Fate::Fixed(_))) = (rule, w.fate) {
            if !positive(values(jacobian, &w.state[..d]), d) {
                s.note(format!("{what}の行き先は極小点ではありません（傾きが 0 の点なら、鞍点や極大点にも向かいます）"));
            }
        }
    }
    Ok(Shaped::Scene(s))
}

/// 対称な行列が正定値か（軸を選ばない掃き出しの軸が全部正）
fn positive(mut a: Vec<f64>, d: usize) -> bool {
    for c in 0..d {
        if !(a[c * d + c] > 0.0) {
            return false;
        }
        for r in c + 1..d {
            let m = a[r * d + c] / a[c * d + c];
            for k in c..d {
                a[r * d + k] -= m * a[c * d + k];
            }
        }
    }
    true
}

/// 点の並びでの $f$ の値
fn heights(f: &Program, path: &[P3], d: usize) -> Vec<f64> {
    let cols: Vec<Vec<f64>> = (0..d).map(|c| path.iter().map(|p| p[c]).collect()).collect();
    let mut out = vec![0.0; path.len()];
    f.eval_batch_real(&cols.iter().map(Vec::as_slice).collect::<Vec<_>>(), &mut out);
    out
}

// ---------------------------------------------------------------------------
// 絵
// ---------------------------------------------------------------------------

/// 描く歩み 1 本
struct Drawn<'a> {
    w: &'a Walk,
    /// 方法の名前
    name: &'a str,
    /// 点ごとの $f$ の値（descent）
    heights: Option<&'a [f64]>,
    /// 歩幅 h（descent。発散の注に使う）
    unit: f64,
}

impl Drawn<'_> {
    /// `k` 番目の点の、描く所（元の座標）: 1 変数の descent はグラフの上 (x, f(x))、3D の表示の 2 変数の descent は面の上
    fn at(&self, k: usize, flat: bool) -> P3 {
        let p = self.w.path[k];
        match (self.heights, self.w.d) {
            (Some(h), 1) => [p[0], h[k], 0.0],
            (Some(h), 2) if !flat => [p[0], p[1], h[k]],
            _ => p,
        }
    }
}

/// 歩みの線・点・番号・▶・小さなグラフ・つかめる点・注を入れる
fn draw(row: &Row, s: &mut Scene, n: usize, all: &[Drawn], complex: bool, from: &Arg) {
    let main = &all[0];
    let d = main.w.d;
    // 1 成分の orbit は数直線の上の弧（今ある orbit(a_0, N) と同じ。行きは上、戻りは下）
    let arcs = d == 1 && main.heights.is_none();
    const ARC: usize = 13;
    let longest = all.iter().map(|m| m.w.path.len()).max().unwrap_or(1);
    let stride = longest.div_ceil(FRAMES);
    let frames: Vec<usize> = (0..longest - 1).step_by(stride).chain([longest - 1]).collect();
    let mut tracks = Vec::new();
    for (tone, m) in all.iter().enumerate() {
        let path = &m.w.path;
        let spots: Vec<P3> = (0..path.len()).map(|k| row.place(&m.at(k, row.flat))).collect();
        let line: Vec<P3> = if arcs {
            path.windows(2)
                .flat_map(|q| {
                    let (a, b) = (q[0][0], q[1][0]);
                    (0..ARC).map(move |j| {
                        let t = j as f64 / (ARC - 1) as f64;
                        row.place(&[a + (b - a) * t, (b - a) * t * (1.0 - t), 0.0])
                    }).chain([BREAK])
                })
                .collect()
        } else {
            spots.clone()
        };
        let name = if all.len() > 1 { m.name } else { "" };
        // 散らばる歩み（カオスの写像など）は、線を消すと点の集まる形が見える
        let line = row.settings.on("links", true).then(|| s.line(Layer::new(Role::Main, &line).tone(tone as u8).named(name)));
        let mut dots = Layer::new(Role::Main, &spots).tone(tone as u8).named(if line.is_none() { name } else { "" });
        if path.len() <= TAGS {
            dots.pieces = (0..path.len() as u32).collect();
            dots.tags = (0..path.len()).map(|k| step_text(m, k, complex)).collect();
        }
        let dots = s.point(dots);
        let count = |k: usize| path.len().min(k + 1) as f64;
        let drawn = |k: usize| if arcs { (count(k) - 1.0) * (ARC + 1) as f64 } else { count(k) };
        tracks.extend(line.map(|line| Track { target: Target::Lines(line), part: Part::Shown, data: frames.iter().flat_map(|&k| [0.0, drawn(k)]).collect() }));
        tracks.push(Track { target: Target::Points(dots), part: Part::Shown, data: frames.iter().flat_map(|&k| [0.0, count(k)]).collect() });
        let last = *spots.last().unwrap_or(&[0.0; 3]);
        match m.w.fate {
            Some(Fate::Fixed(k)) if k <= n => {
                s.point(Layer::new(Role::Result, &[last]).named("行き着いた点"));
            }
            Some(f) if f.stops() && path.len() <= n => {
                s.point(Layer::new(Role::Warn, &[last]).named("ここで止まった点"));
            }
            _ => {}
        }
        let text = fate_text(m.w, n, complex);
        if !text.is_empty() {
            let hint = if matches!(m.w.fate, Some(Fate::Diverges(_))) && m.unit != 0.0 { "。歩幅を小さくすると止まることがあります" } else { "" };
            s.note(if all.len() > 1 { format!("{}: {text}{hint}", m.name) } else { format!("{text}{hint}") });
        }
    }
    if row.settings.on("numbers", true) {
        numbers(row, s, main);
    }
    s.frames = Some(Frames {
        name: "歩".into(),
        times: frames.iter().map(|&k| k as f64).collect(),
        at: frames.len() - 1,
        tracks,
        texts: frames
            .iter()
            .map(|&k| match all {
                [m] => step_text(m, k, complex),
                _ => {
                    let each = all.iter().map(|m| match (m.heights, k < m.w.path.len()) {
                        (Some(h), true) => format!("{} f = {}", m.name, num(h[k])),
                        _ => format!("{} なし", m.name),
                    });
                    format!("{k} 歩目: {}", each.collect::<Vec<_>>().join("、"))
                }
            })
            .collect(),
    });
    if stride > 1 {
        s.note(format!("▶ は 1 コマで {stride} 歩進みます"));
    }
    graph(row, s, all, complex);
    s.handles.extend(row.handle(from, row.place(&main.at(0, row.flat))));
}

/// 「3 歩目 (1.2, 0.5)、f = 0.3」
fn step_text(m: &Drawn, k: usize, complex: bool) -> String {
    let p = point_text(&m.w.path[k], m.w.d, complex);
    let h = m.heights.map_or(String::new(), |h| format!("、f = {}", num(h[k])));
    format!("{k} 歩目 {p}{h}")
}

/// 番号の札。近くにもう番号があれば書かない（収束した所・周期の点で重ならないように）
fn numbers(row: &Row, s: &mut Scene, m: &Drawn) {
    let near: Vec<f64> = (0..3).map(|c| (row.view[2 * c + 1] - row.view[2 * c]).abs() * 0.025).collect();
    let axes = if row.flat { 2 } else { 3 };
    let mut put: Vec<P3> = Vec::new();
    for k in 0..m.w.path.len() {
        if put.len() >= 60 {
            break;
        }
        let at = row.place(&m.at(k, row.flat));
        let inside = (0..axes).all(|c| at[c] >= row.view[2 * c] && at[c] <= row.view[2 * c + 1]);
        if inside && !put.iter().any(|q| (0..axes).all(|c| (q[c] - at[c]).abs() < near[c])) {
            put.push(at);
            s.labels.push(Label { at, text: k.to_string(), role: Role::Main });
        }
    }
}

/// 式の下の小さなグラフ（⚙ の `graph`: f の値・座標・歩幅。`log` で縦を対数に）
fn graph(row: &Row, s: &mut Scene, all: &[Drawn], complex: bool) {
    let main = &all[0];
    let what = match (row.settings.text("graph"), main.heights) {
        (Some("value"), Some(_)) | (None, Some(_)) => "value",
        (Some("step"), _) => "step",
        (Some("coords"), _) => "coords",
        _ if main.w.d == 1 => "coords",
        _ => "step",
    };
    let log = row.settings.on("log", false);
    let longest = all.iter().map(|m| m.w.path.len()).max().unwrap_or(1);
    let padded = |f: &dyn Fn(usize) -> Option<f64>| -> Vec<f64> { (0..longest).map(|k| f(k).unwrap_or(f64::NAN)).collect() };
    let names = if all.len() > 1 { |m: &Drawn| m.name.to_string() } else { |_: &Drawn| String::new() };
    let (title, series): (&str, Vec<Series>) = match what {
        "value" => ("f の値", all.iter().map(|m| Series { name: names(m), ys: padded(&|k| m.heights?.get(k).copied()) }).collect()),
        "step" => (
            "1 歩の長さ |pₖ₊₁ − pₖ|",
            all.iter()
                .map(|m| {
                    let step = |k: usize| -> Option<f64> {
                        let (a, b) = (m.w.path.get(k)?, m.w.path.get(k + 1)?);
                        Some(a.iter().zip(b).map(|(a, b)| (a - b).powi(2)).sum::<f64>().sqrt())
                    };
                    Series { name: names(m), ys: padded(&step) }
                })
                .collect(),
        ),
        // 座標は初めの方法だけ（色が方法の色と紛れるので、方法を重ねても混ぜない）
        _ => {
            let parts: &[&str] = if complex { &["実部", "虚部"] } else { &["x", "y", "z"][..main.w.d] };
            ("座標", parts.iter().enumerate().map(|(c, p)| Series { name: p.to_string(), ys: main.w.path.iter().map(|q| q[c]).collect() }).collect())
        }
    };
    let xs = (0..series[0].ys.len()).map(|k| k as f64).collect();
    if log && series.iter().any(|q| q.ys.iter().any(|v| *v <= 0.0)) {
        s.note("小さなグラフの対数の縦では、0 以下の値は描けません");
    }
    s.graphs = vec![MiniSeries { title: title.into(), xs, series, log: [false, log], follow: Follow::Frames }];
}

/// $f$ の形をうすく敷く: 1 変数はグラフ、2 変数は等高線（3D の表示では、その高さに）。3 変数は描かない
fn level_lines(row: &Row, s: &mut Scene, f: &Program, d: usize) {
    let [x0, x1, y0, y1, ..] = row.view;
    let line = |a: f64, b: f64, m: usize| -> Vec<f64> { (0..=m).map(|k| a + (b - a) * k as f64 / m as f64).collect() };
    if d == 1 {
        let xs = line(x0, x1, if row.coarse { 128 } else { 1024 });
        let mut ys = vec![0.0; xs.len()];
        f.eval_batch_real(&[&xs], &mut ys);
        let points: Vec<P3> = xs.iter().zip(&ys).map(|(x, y)| if y.is_finite() { row.place(&[*x, *y]) } else { BREAK }).collect();
        s.line(Layer::new(Role::Aux, &points).named("f のグラフ"));
    }
    if d != 2 {
        return;
    }
    let m = if row.coarse { 40 } else { 160 };
    let (xs, ys) = (line(x0, x1, m), line(y0, y1, m));
    let mut grid = Vec::with_capacity(xs.len() * ys.len());
    let job = timing::job();
    for y in &ys {
        let mut out = vec![0.0; xs.len()];
        f.eval_batch_real(&[&xs, &vec![*y; xs.len()]], &mut out);
        grid.extend(out);
        // 重い式（積分など）: 歩みを優先して、等高線はあきらめる（同じ頼みを繰り返しても終わらないので「計算中」にはしない）
        if job.out_of_time() && grid.len() < xs.len() * ys.len() {
            s.note("等高線は、式の計算に時間がかかるので描いていません");
            return;
        }
    }
    let mut points = Vec::new();
    for level in levels(&grid) {
        for q in contour(&xs, &ys, &grid, level) {
            points.push(row.place(&[q[0], q[1], if row.flat { 0.0 } else { level }]));
            if points.len() % 3 == 2 {
                points.push(BREAK);
            }
        }
    }
    if !points.is_empty() {
        s.line(Layer::new(Role::Aux, &points).named("f の等高線"));
    }
}

/// 等高線の高さ: 低い方ほど細かく 12 本。とても高い所（極の近く。上の 5 %）は外す
fn levels(grid: &[f64]) -> Vec<f64> {
    let mut v: Vec<f64> = grid.iter().copied().filter(|v| v.is_finite()).collect();
    v.sort_unstable_by(f64::total_cmp);
    let (Some(&lo), Some(&hi)) = (v.first(), v.get(v.len() * 19 / 20)) else { return Vec::new() };
    if hi - lo <= 1e-12 * hi.abs().max(lo.abs()) {
        return Vec::new();
    }
    (1..=12).map(|j| lo + (hi - lo) * (j as f64 / 12.0).powi(2)).collect()
}

/// 格子の値の等高線（線分の端を 2 つずつ）
pub(crate) fn contour(xs: &[f64], ys: &[f64], grid: &[f64], level: f64) -> Vec<[f64; 2]> {
    let w = xs.len();
    let mut out = Vec::new();
    for j in 0..ys.len() - 1 {
        for i in 0..w - 1 {
            // 左下から左回りの 4 つの角
            let v = [grid[j * w + i], grid[j * w + i + 1], grid[(j + 1) * w + i + 1], grid[(j + 1) * w + i]].map(|v| v - level);
            if v.iter().any(|v| !v.is_finite()) || v.iter().all(|v| *v >= 0.0) || v.iter().all(|v| *v < 0.0) {
                continue;
            }
            let c = [[xs[i], ys[j]], [xs[i + 1], ys[j]], [xs[i + 1], ys[j + 1]], [xs[i], ys[j + 1]]];
            let cross: Vec<[f64; 2]> = (0..4)
                .filter(|&k| (v[k] >= 0.0) != (v[(k + 1) % 4] >= 0.0))
                .map(|k| {
                    let (a, b, t) = (c[k], c[(k + 1) % 4], v[k] / (v[k] - v[(k + 1) % 4]));
                    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
                })
                .collect();
            match cross.as_slice() {
                [a, b] => out.extend([*a, *b]),
                // 鞍: 真ん中の値と同じ側の、向かい合う角をつなぐ
                [a, b, c, d] if (v.iter().sum::<f64>() >= 0.0) == (v[0] >= 0.0) => out.extend([*a, *b, *c, *d]),
                [a, b, c, d] => out.extend([*d, *a, *b, *c]),
                _ => {}
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------
// 関数の列 F_(n+1)(x) = …（FV11。#379）
//
// 段 1 つを「番号の付いた関数」（[`Stage`]）にする。段 n の右辺を展開した式の中で、前の段は
// - 式が短く、積分の無いうち（[`INLINE`]）は、式そのものを入れる（微分・積分も、そのまま今までの道で正確にできる）
// - 長くなったら、表から引く命令 `Func::RandAt`（種類 [`STAGE`]、段の番号、引数）にする。**式は段の数だけしか大きくならない**
//
// 表から引く段の値は、2 通りの計算のどちらかで出す（[`Stage::direct`]）:
// - **そのまま**: 前の段の同じ点の値を覚えておく。F_n(x − h) + F_n(x + h) のように点が重なる列は、段の数の 2 乗で済む（誤差は丸めだけ）
// - **表**: 点の重ならない列（積分・F_n(3x) + F_n(3x − 2)）は、前の段を小区間ごとの補間（`fieldnum::cheb`）にしておく。いちばん上の段だけは
//   式のとおりに計算する。小区間は使う所だけを作り、足りない小区間が見つかったら、それを先に作ってからやり直す（入れ子に呼ばない。[`top`]）
// ---------------------------------------------------------------------------

/// `Func::RandAt` の種類の番号（1 つ目の引数。ほかの番号は `random.rs`）
pub(super) const STAGE: usize = 11;
/// 前の段の入った積分 1 つ（[`Integral`]）の種類の番号
pub(super) const INTEGRAL: usize = 12;
/// この節の数までの段は、式そのものを入れる
const INLINE: usize = 300;
/// 右辺に微分のある列は、ここまで式のまま進める（数の表は微分できない）
const INLINE_DIFF: usize = 60_000;
/// 右辺に積分のある列は、段が多項式のうちは、ここまで式のまま進める（次の積分も正確にできる。[`whole`]）
const INLINE_WHOLE: usize = 6_000;
/// 「そのまま」計算する段の、1 点あたりの計算の数と、入れ子の深さの上限（これを超えたら表に）
const DIRECT: usize = 300;
/// 「そのまま」計算する段の、1 点あたりの節の数の上限と、表のある段の中でも「そのまま」計算する、軽い段の節の数
const DIRECT_WORK: usize = 10_000;
const LIGHT: usize = 1_500;
const DIRECT_DEPTH: usize = 48;
/// いちばん細かい小区間の幅は、段が使う範囲の 1/2^SPLITS
const SPLITS: i32 = 13;
/// 分けきれない小区間（折れ目・跳び・フラクタル）では、補間でなく、その点を式のとおりに計算する。1 点あたりの、その数の上限
/// （悪魔の階段のように、折れ目が細かくても片方の枝が平らな列は、段の数だけで正確な値になる。どこも細かい列は、超えた分を直線でつなぐ）
const EXACT: usize = 300;
const EXACT_IN_CELL: usize = 32;
const EXACT_NODES: usize = 600;
/// 覚えておく点・小区間・段の数（超えたら忘れて作り直す。上限ではない）
const KEPT_POINTS: usize = 1 << 18;
const KEPT_CELLS: usize = 300_000;
const KEPT_STAGES: usize = 20_000;

/// 段の行 `F_(n+1)(x) = 右辺` を読んだもの（文字の並びだけで分かること）
#[derive(Debug, Clone, PartialEq)]
pub(super) struct StepRule {
    pub name: String,
    /// 番号の文字と、左辺の番号 n + shift
    var: String,
    shift: i64,
    args: Vec<String>,
    right: String,
    /// 同じ行に書いた初めの段（番号, 引数, 式）
    starts: Vec<(i64, Vec<String>, String)>,
    /// 番号の式で決まる列 $f_n(x)=x^n$（右辺が前の段を使わない。文書 30 の NX2）。番号は整数でなくても、文字のままでもよい
    explicit: bool,
}

/// 名前 1 つ（1 文字か、波括弧の中の名前・theta など）
fn single_name(text: &str) -> Option<String> {
    let t = text.trim();
    let inner = t.strip_prefix('{').and_then(|r| r.strip_suffix('}'));
    let word = inner.unwrap_or(t);
    let letters = !word.is_empty() && word.chars().all(|c| c.is_alphabetic() || (inner.is_some() && c == '_'));
    (letters && (inner.is_some() || word.chars().count() == 1 || super::written(word) == word)).then(|| word.to_string())
}

/// 番号の文字か（引数が全部これなら、格子の漸化式 b_(n+1)(i) = …。FV22）
fn index_letter(name: &str) -> bool {
    matches!(name, "i" | "j" | "k" | "l" | "m" | "n" | "p" | "q")
}

/// `F_(番号)(引数)` を頭から読む: 名前・番号の文・引数・読んだ文字の数
fn indexed_head(text: &str) -> Option<(String, String, Vec<String>, usize)> {
    let chars: Vec<char> = text.chars().collect();
    let sub = (0..chars.len().min(40)).find(|&k| chars[k] == '_' && chars.get(k + 1) == Some(&'('))?;
    let name = single_name(&chars[..sub].iter().collect::<String>())?;
    let end = super::matching(&chars, sub + 1)?;
    let mut open = end + 1;
    while chars.get(open) == Some(&' ') {
        open += 1;
    }
    if chars.get(open) != Some(&'(') {
        return None;
    }
    let close = super::matching(&chars, open)?;
    let args = super::split_args(&chars[open + 1..close].iter().collect::<String>())?;
    let args: Vec<String> = args.iter().map(|a| single_name(&a.text)).collect::<Option<_>>()?;
    Some((name, chars[sub + 2..end].iter().filter(|c| **c != ' ').collect(), args, close + 1))
}

/// 段の行か（文字の並びだけを見る）。番号は `n+1`・`n`・`k-1` の形、引数は番号の文字でない 1 つ以上の名前
pub(super) fn step_rule(line: &str) -> Option<StepRule> {
    any_rule(line).filter(|r| !r.explicit)
}

/// 特殊関数の名前。$P_n(x)=0$ は方程式
fn special(name: &str) -> bool {
    matches!(name, "J" | "Y" | "I" | "K" | "T" | "U" | "H" | "L" | "P" | "C" | "A")
}

/// 段の行か、番号の式で決まる列の行 $f_n(x)=x^n$。右辺に引数でない座標があれば（$a_n(x)=y$）、方程式かもしれないので読まない
fn any_rule(line: &str) -> Option<StepRule> {
    if !line.contains("_(") {
        return None;
    }
    let (name, index, args, used) = indexed_head(line)?;
    // Inf_x(f) = 1/4 は、影響度の命令の値を比べる文（文書 32）
    if super::subscripted(&name).is_some() {
        return None;
    }
    // 番号の文字は、1 文字か、波括弧の名前 `{lambda}`
    let letter = match index.strip_prefix('{').and_then(|r| r.find('}')) {
        // 写像の式 `{G∘F}` は、番号の文字ではない
        Some(end) if index[1..end + 1].bytes().all(|b| b.is_ascii_lowercase()) => &index[..end + 2],
        Some(_) => return None,
        None => &index[..index.find(|c: char| !c.is_alphabetic()).unwrap_or(index.len())],
    };
    let var = single_name(letter)?;
    let shift: i64 = match &index[letter.len()..] {
        "" => 0,
        s if s.starts_with(['+', '-']) && s[1..].bytes().all(|b| b.is_ascii_digit()) => s.parse().ok()?,
        _ => return None,
    };
    let repeated = args.iter().enumerate().any(|(k, a)| args[..k].contains(a) || *a == var || *a == name);
    if args.is_empty() || repeated {
        return None;
    }
    let rest: String = line.chars().skip(used).collect();
    let rest = rest.trim_start().strip_prefix('=')?;
    // 引数が番号の文字だけなら格子の漸化式。前の段を使わない p_k(n,q) は、番号つきの関数（文書 33 の TI11）
    if args.iter().all(|a| index_letter(a)) && (args.len() == 1 || shift != 0 || rest.contains(&format!("{}_", super::written(&name)))) {
        return None;
    }
    // 同じ行の初めの段 `, F_0(x) = …`
    let parts = super::split_args(rest)?;
    let (right, more) = parts.split_first()?;
    let mut starts = Vec::new();
    for p in more {
        let (head, body) = p.text.split_once('=')?;
        let (own, args) = crate::parser::definition_head(&p.text)?;
        let digits = own.strip_prefix(name.as_str())?;
        starts.push((digits.parse().ok()?, args, body.to_string()));
        head.contains('(').then_some(())?;
    }
    // 右辺が自分の段を使わない行は、P_n(x) = 0・P_n(x) = x + n のような特殊関数の方程式かもしれない: 特殊関数の名前の行は、引き受けない（今までの道）
    let own = format!("{}_", super::written(&name));
    let explicit = !right.text.contains(&own) && shift == 0;
    // 右辺が番号の文字も使う $P_n(x)=x^n$・$T_n(x)=\cos(n\arccos x)$ は、名前が特殊関数と同じでも、書いたとおりの定義
    // （$P_n(x)=0$ は方程式。定義と読まないと、$P_2(3)=9$ を特殊関数の値と比べて偽と言う）
    let numbered = explicit && crate::generic::Scan::new(&right.text).is_some_and(|s| s.names().contains(&var));
    // 番号に使わない文字で動かす族 $H_a(x)=\mathbf 1_{[a,\infty)}(x)$ は、名前が特殊関数と同じでも、書いたとおりの定義
    let moving = explicit && !crate::generic::members::numbering(&var) && !matches!(var.as_str(), "nu" | "mu" | "alpha" | "beta") && crate::generic::Scan::new(&right.text).is_some_and(|s| s.names().contains(&var));
    if !right.text.contains(&own) && special(&name) && !moving && !numbered || explicit && !starts.is_empty() || right.text.is_empty() || right.text.starts_with('=') {
        return None;
    }
    if explicit {
        let mut vars = Vec::new();
        crate::parser::parse_with(&right.text, &crate::expand::names()).ok()?.collect_vars(&mut vars);
        if vars.iter().any(|v| matches!(v.as_str(), "x" | "y" | "z") && !args.contains(v)) {
            return None;
        }
    }
    Some(StepRule { name, var, shift, args, right: right.text.clone(), starts, explicit })
}

/// 番号の式で決まる列・下付きの文字で決まる族の行（自分の前の段を使わない）か
pub(crate) fn explicit(line: &str) -> bool {
    any_rule(line).is_some_and(|r| r.explicit)
}

/// 下付きの文字が番号でなく、族を動かす数か: 番号に使わない文字の $f_a(x)=ax$ と、値が点の $c_n(t)=(\cos nt,\sin t)$
fn moved(r: &StepRule, params: &Params) -> bool {
    if !crate::generic::members::numbering(&r.var) {
        return true;
    }
    let defs = crate::expand::current_defs();
    let mut x = Expander::new(&defs, params);
    pointed(&mut x, r, params)
}

/// 右辺の値が点・リスト・行列か（下付きの文字に 1 を入れて見る）
fn pointed(x: &mut Expander, r: &StepRule, params: &Params) -> bool {
    let body = expand_text(x, params, &r.right, &|v| if v == r.var { Some(Expr::Num(1.0)) } else { r.args.iter().position(|a| a == v).map(arg) });
    matches!(body, Ok(Expr::Tuple(_) | Expr::List(..) | Expr::Matrix { .. }))
}

/// 族の行の、下付きの文字のスライダーがまだ無いときの説明とボタン（スライダーがあれば、[`crate::generic::members`] がその値の関数の行にしている）
fn family(r: &StepRule, params: &Params) -> Scene {
    let letter = crate::expand::screen_name(&r.var);
    let kind = format!("{letter} ごとの関数");
    crate::expand::set_kind(format!("{} の定義（{kind}）", crate::expand::screen_name(&r.name)));
    let mut s = Scene::new(kind);
    // 座標・媒介変数・定数の文字はスライダーにできないので、別の文字を入れた 1 つを描く
    let fixed = !crate::expand::definable(&r.var) || r.var == "r";
    if !fixed {
        s.note(format!("{letter} のスライダーを足すと、その値の形を描きます"));
        s.actions = vec![Action { label: format!("{letter} をスライダーにして描く"), what: Act::AddRows(vec![format!("{}=1", latex_name(&r.var).trim_end())]) }];
        return s;
    }
    let defs = crate::expand::current_defs();
    let busy = |c: &str| params.contains_key(c) || defs.get(c).is_some() || c == r.name || r.args.iter().any(|a| a == c) || crate::generic::uses(&r.right, c);
    let Some(other) = ["a", "b", "c", "k", "q", "m", "p"].into_iter().find(|c| !busy(c)) else { return s };
    let one = |args: &str| format!("{}_{{{other}}}\\left({args}\\right)", latex_name(&r.name).trim_end());
    let row = match (r.args.len(), pointed(&mut Expander::new(&defs, params), r, params)) {
        (1, true) => one("t"),
        (1, false) => format!("y={}", one("x")),
        (2, true) => one("u,v"),
        (2, false) => format!("z={}", one("x,y")),
        _ => return s,
    };
    s.note(format!("{letter} に数を入れたものが、1 つの関数です（{letter} はスライダーの名前に使えないので、別の文字を入れて描けます）"));
    s.actions = vec![Action { label: format!("{other} をスライダーにして {}_{other} を描く", crate::expand::screen_name(&r.name)), what: Act::AddRows(vec![format!("{other}=1"), row]) }];
    s
}

fn rule_of(c: &Claim) -> Option<&StepRule> {
    c.data.as_ref()?.downcast_ref::<StepRule>()
}

/// 名前の、ほかの所に出す書き方（`F`・`phi` → φ の代わりに LaTeX でなく名前のまま）と、行を足すときの LaTeX
fn latex_name(name: &str) -> String {
    if name.chars().count() == 1 { name.into() } else { format!("\\{name} ") }
}

/// 関数の列の段の行を引き受けるか。初めの段 `F_0(x) = …` は、ふつうの関数 F₀ の定義のまま（引き受けない）
pub fn claim(line: &str, known: &Known) -> Option<Claim> {
    let r = any_rule(line)?;
    if !super::random::usable(&r.name) || known.params.contains_key(&r.name) {
        return None;
    }
    // 数列 a_n = … か段の行が別にあれば、a_n(x) = … は引き受けない
    let other = |l: &str| *l != *line && (step_rule(l).is_some_and(|o| o.name == r.name) || l.split_once('=').is_some_and(|(h, _)| h.trim_end().ends_with(')') && indexed_head(h).is_none() && h.trim().starts_with(&format!("{}_(", super::written(&r.name)))));
    if r.explicit && known.lines.iter().any(|l| other(l)) {
        return None;
    }
    let mut c = Claim::new("関数の列", line, &[&r.name]);
    c.indexed = true;
    c.value = Some(stage_value);
    c.data = Some(Rc::new(r));
    Some(c)
}

/// 段 1 つ: 引数 `#0`, `#1`, … の式
struct Stage {
    id: u64,
    arity: usize,
    prog: Program,
    /// 式そのもの（短くて、表から引く命令も積分も無いとき）
    inline: Option<Expr>,
    /// 右辺に、前の段の入った積分があるか（値の誤差は丸めより大きい）
    sums: bool,
    /// 右辺が引く、前の段と引数の式（引数が、値を計算しないと決まらないもの（合成・積分の変数）は `None`）
    calls: Vec<(Rc<Stage>, Option<Vec<Program>>)>,
    /// 前の段の点の値を覚えて「そのまま」計算する段か
    direct: bool,
    /// 「そのまま」計算するときの、1 点あたりの式の節の数（前の段の点の分も）と、この段だけの節の数
    work: usize,
    nodes: usize,
    /// 表から引く段の、入れ子の深さ
    rank: usize,
    /// 覚えた値（点のビットを丸めたもの → 値）
    memo: RefCell<HashMap<[u64; 3], f64>>,
}

/// 右辺の中の、前の段の入った積分 $\int_a^b g\,ds$。前の段の折れ目・跳びは式から見えないので、組み込みの積分（決まった点の和と、
/// 誤差が大きければ値なし）でなく、点ごとに区間を分けていく（[`integral_at`]）
struct Integral {
    /// 端の式（無限なら ±∞）
    ends: [Result<Program, f64>; 2],
    /// 中身（変数は、右辺の引数・積分の変数の順）
    body: Program,
    /// 中身が引く前の段（表に残しておくため）
    uses: Vec<Rc<Stage>>,
}

/// 小区間: 段・これより細かく分けない幅 2^leaf の leaf・左の端（ビット）・幅 2^e の e
type CellId = (u64, i32, u64, i32);

/// 小区間 1 つ
enum Piece {
    /// 半分に分けた
    Split,
    /// チェビシェフの係数
    Smooth([f64; cheb::N]),
    /// 点の間を直線で（折れ目・跳びのある、これ以上分けない所）
    Broken([f64; cheb::N]),
}

/// 小区間の切り方。真ん中 `center`（表示範囲の真ん中の近く）の両側 8 個ずつは幅 2^`near`（表示範囲の 1/8 ほど）で、そこから遠くは、
/// 遠さに合わせて幅を広げる（遠さが 2 倍になるごとに 2 倍）。F_n(3x) のように使う範囲が 3ⁿ 倍に広がる列でも、もとの形のある真ん中の近くは
/// 細かいまま、小区間の数は段の数ほどで済む（はじめは範囲の全部を等分していて、真ん中の形を 1 つの広い小区間が見落とした）
struct Widths {
    center: f64,
    near: i32,
    /// 段ごとの、これより細かく分けない幅（使う範囲の 1/8192 ほど。画面の点より細かい所は見えない）
    leaf: HashMap<u64, i32>,
}

impl Widths {
    /// x の入る、分ける前の小区間の左の端と幅 2^e の e
    fn base(&self, x: f64) -> (f64, i32) {
        let unit = 2f64.powi(self.near);
        let far = (x - self.center).abs() / unit;
        let e = if far < 8.0 { self.near } else { self.near + far.log2().floor() as i32 - 3 };
        let w = 2f64.powi(e);
        (self.center + ((x - self.center) / w).floor() * w, e)
    }
}

thread_local! {
    static STAGE_TABLE: RefCell<HashMap<u64, Rc<Stage>>> = RefCell::new(HashMap::new());
    static INTEGRALS: RefCell<HashMap<u64, Rc<Integral>>> = RefCell::new(HashMap::new());
    static CELLS: RefCell<HashMap<CellId, Piece>> = RefCell::new(HashMap::new());
    /// (いちばん上の段, 表示範囲) → 幅。新しいものが後ろ
    #[allow(clippy::type_complexity)]
    static WIDTHS: RefCell<Vec<((u64, u64, u64), Rc<Widths>)>> = const { RefCell::new(Vec::new()) };
    /// 表から引いている間の幅（`None` なら、段の計算の外）
    static NOW: RefCell<Option<Rc<Widths>>> = const { RefCell::new(None) };
    /// 段の計算の途中か
    static INSIDE: Cell<bool> = const { Cell::new(false) };
    /// 分けきれない小区間で、式のとおりに計算してよい残りの数と、今の入れ子の深さ
    static BUDGET: Cell<usize> = const { Cell::new(0) };
    static DEEP: Cell<usize> = const { Cell::new(0) };
    /// 見つかった、足りない小区間
    static NEEDED: RefCell<Vec<CellId>> = const { RefCell::new(Vec::new()) };
    /// 小区間を作りきれずに時間切れになった頼みの番号
    static LATE: Cell<Option<u64>> = const { Cell::new(None) };
    /// 1 回の頼みの間の、名前と番号 → 段
    static BUILT: RefCell<Option<Built>> = const { RefCell::new(None) };
    /// 作っている途中の段（自分自身を使う段を見つける）
    static MAKING: RefCell<Vec<(String, i64)>> = const { RefCell::new(Vec::new()) };
}

/// 作った段の表。定義・スライダー・⚙・標本の番号のどれかが変わったら作り直す
struct Built {
    defs: Rc<crate::expand::Defs>,
    params: Params,
    settings: super::Settings,
    sample: Option<u64>,
    stages: HashMap<(String, i64), Made>,
    parsed: HashMap<String, Expr>,
}

/// 作った段と、作るときに使った定義とスライダー（使い回すときも「使った」に数える）
#[derive(Clone)]
struct Made {
    stage: Rc<Stage>,
    used: Vec<String>,
}

/// 表を使って `f` を行う（入力が変わっていれば、表を空にしてから）
fn with_built<T>(params: &Params, f: impl FnOnce(&mut Built) -> T) -> T {
    let (defs, settings, sample) = (crate::expand::current_defs(), super::settings(), super::random::single_sample());
    BUILT.with(|b| {
        let mut b = b.borrow_mut();
        let same = b.as_ref().is_some_and(|b| Rc::ptr_eq(&b.defs, &defs) && b.settings == settings && b.sample == sample && b.params == *params);
        if !same {
            *b = Some(Built { defs, params: params.clone(), settings, sample, stages: HashMap::new(), parsed: HashMap::new() });
        }
        f(b.as_mut().expect("入れたばかり"))
    })
}

/// 引数の変数
fn arg(k: usize) -> Expr {
    Expr::Var(crate::expand::arg_name(k))
}

/// 式の中での値 `F_(5)(x)`（引数が無ければ、関数そのもの）
fn stage_value(x: &mut Expander, claim: &Claim, of: &Use) -> Result<Option<Val>, String> {
    let r = rule_of(claim).ok_or("内部エラー: 関数の列の形")?;
    let Some(index) = of.index else {
        return Err(format!("{0} は関数の列です。{0}_5(x) のように、段の番号を付けてください", r.name));
    };
    if r.explicit {
        return explicit_value(x, r, index, of.args).map(Some);
    }
    let k = x.integer(index, &format!("{} の段の番号", r.name))?;
    if !of.args.is_empty() && of.args.len() != r.args.len() {
        return Err(format!("{}_{k} の引数は {} 個です（{} 個あります）", r.name, r.args.len(), of.args.len()));
    }
    let stage = build(x.params, r, k)?;
    let args = of.args.iter().map(|a| x.scalar(a)).collect::<Result<Vec<_>, _>>()?;
    if args.is_empty() {
        let args: Vec<Expr> = (0..stage.arity).map(arg).collect();
        return Ok(Some(Val::Fn { arity: stage.arity, body: call(&stage, args) }));
    }
    Ok(Some(Val::S(call(&stage, args))))
}

/// 引数が数の値 $F_4(1)$ の、右辺の積分が全部、区間ごとの多項式の定積分（$f_n(x)=nx^{n-1},\ 0\le x\le1$ のような場合分けの中身）なら、
/// 分数のままの値の式。積分が無いか、値の無い所を含む積分が 1 つでもあれば `None`（今までの道）
fn pieced_value(x: &mut Expander, r: &StepRule, n: &Expr, args: &[Expr]) -> Option<Expr> {
    let plain = |e: &Expr| {
        let mut seen = Vec::new();
        e.collect_vars(&mut seen);
        seen.is_empty()
    };
    if args.is_empty() || !args.iter().all(plain) || !r.right.contains("@int(") {
        return None;
    }
    let params = x.params;
    let e = parsed(params, &r.right, r.var == "i" || r.args.iter().any(|a| a == "i")).ok()?;
    let e = e.substitute(&|v: &str| if v == r.var { Some(n.clone()) } else { r.args.iter().position(|a| a == v).map(|k| args[k].clone()) });
    let (found, failed) = (Cell::new(false), Cell::new(false));
    let x = RefCell::new(x);
    let out = e.rewrite(&|e: &Expr| {
        let Expr::Binder { op, var, args, body } = e else { return None };
        let value = match (op.as_str(), args.as_slice()) {
            ("int", [lo, hi]) => {
                let mut x = x.borrow_mut();
                let f = x.scalar(body).ok();
                f.and_then(|f| x.pieced_integral(var, lo, hi, &f).and_then(|(q, _)| whole::number(q.rational())).or_else(|| x.empty_integral(var, lo, hi, &f)))
            }
            _ => None,
        };
        match &value {
            Some(_) => found.set(true),
            None => failed.set(true),
        }
        value
    });
    if !found.get() || failed.get() {
        return None;
    }
    x.into_inner().scalar(&out).ok()
}

/// 番号の式で決まる列の値: 番号と引数を右辺に入れる
fn explicit_value(x: &mut Expander, r: &StepRule, index: &Expr, given: &[Expr]) -> Result<Val, String> {
    if !given.is_empty() && given.len() != r.args.len() {
        return Err(format!("{}_{} の引数は {} 個です（{} 個あります）", r.name, r.var, r.args.len(), given.len()));
    }
    let key = (r.name.clone(), i64::MIN);
    if MAKING.with(|m| m.borrow().iter().filter(|k| **k == key).count() > 8) {
        return Err(format!("{0}_{1} の右辺をたどると {0}_{1} に戻ります", r.name, r.var));
    }
    let n = x.scalar(index)?;
    let args = given.iter().map(|a| x.scalar(a)).collect::<Result<Vec<_>, _>>()?;
    MAKING.with(|m| m.borrow_mut().push(key));
    let params = x.params;
    if let Some(v) = pieced_value(x, r, &n, &args) {
        MAKING.with(|m| m.borrow_mut().pop());
        crate::expand::note_used(&r.name);
        return Ok(Val::S(v));
    }
    let body = expand_text(x, params, &r.right, &|v| if v == r.var { Some(n.clone()) } else { r.args.iter().position(|a| a == v).map(arg) });
    MAKING.with(|m| m.borrow_mut().pop());
    let body = body?;
    let body = whole::reduced(&body, &|v| v.starts_with('#') || params.contains_key(v)).unwrap_or(body);
    crate::expand::note_used(&r.name);
    if args.is_empty() {
        return Ok(Val::Fn { arity: r.args.len(), body });
    }
    Ok(Val::S(body.substitute(&|v: &str| v.strip_prefix('#').and_then(|k| args.get(k.parse::<usize>().ok()?).cloned()))))
}

/// 段の値の式（短ければ式そのもの、長ければ表から引く命令）
fn call(stage: &Stage, args: Vec<Expr>) -> Expr {
    if let Some(e) = &stage.inline {
        return e.substitute(&|v: &str| v.strip_prefix('#').and_then(|k| args.get(k.parse::<usize>().ok()?).cloned()));
    }
    let mut all = vec![Expr::Num(STAGE as f64), Expr::Num(stage.id as f64)];
    all.extend(args);
    all.resize(7, Expr::Num(0.0));
    Expr::Call(Func::RandAt, all)
}

/// いちばん小さい、初めの段の番号（同じ行か、F_0(x) = … の行）
fn first(r: &StepRule) -> Option<i64> {
    if r.explicit {
        return Some(1);
    }
    let defs = crate::expand::current_defs();
    let row = r.starts.iter().map(|s| s.0).min();
    let own = (0..=99).find(|k| matches!(defs.get(&format!("{}{k}", r.name)), Some(crate::expand::Def::Function { .. })));
    match (row, own) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    }
}

/// 番号の範囲を調べる広さ（−これ〜これ。範囲がこれより広ければ、端まで続くと見る）
const INDEX_REACH: i64 = 4096;

/// 列 $r_j(t)=\ldots,\ 1\le j\le n$ の、番号だけの条件に合う番号の 1 つ目の並び（初めと終わり。終わりが決まらなければ None）。
/// 番号だけの条件が無い場合が 1 つでもあれば、番号に範囲は無い
fn index_range(r: &StepRule, params: &Params) -> Option<Result<(i64, Option<i64>), String>> {
    let Ok(Expr::Op { op, args: cases }) = crate::parser::parse_with(&r.right, &crate::expand::names()) else { return None };
    if op != "cases" {
        return None;
    }
    // 場合ごとの、番号とスライダーだけの条件
    let ours = |e: &Expr| (r.var == "i" && matches!(e, Expr::Const(Constant::I))) || matches!(e, Expr::Var(v) if *v == r.var);
    let mut used = Vec::new();
    let mut every = Vec::new();
    for c in &cases {
        let Expr::Op { args, .. } = c else { return None };
        let mut own = Vec::new();
        for a in args.iter().skip(1) {
            let Expr::Op { op, args: exprs } = a else { continue };
            let Some(signs) = op.strip_prefix("rel:") else { continue };
            let index = Cell::new(false);
            let exprs: Vec<Expr> = exprs.iter().map(|e| e.rewrite(&|x| ours(x).then(|| { index.set(true); Expr::Var("#0".into()) }))).collect();
            let mut names = Vec::new();
            exprs.iter().for_each(|e| e.collect_vars(&mut names));
            if !index.get() || names.iter().any(|v| v != "#0" && !params.contains_key(v)) {
                continue;
            }
            let progs = exprs.iter().map(|e| Program::compile_with(e, &["#0"], params)).collect::<Result<Vec<_>, _>>().ok()?;
            used.extend(names.into_iter().filter(|v| v != "#0"));
            own.push((progs, signs.chars().collect::<Vec<char>>()));
        }
        if own.is_empty() {
            return None;
        }
        every.push(own);
    }
    let holds = |k: i64| {
        every.iter().any(|own| own.iter().all(|(progs, signs)| {
            let v = values(progs, &[k as f64]);
            signs.iter().enumerate().all(|(j, c)| match c {
                '<' => v[j] < v[j + 1],
                '≤' => v[j] <= v[j + 1],
                '>' => v[j] > v[j + 1],
                '≥' => v[j] >= v[j + 1],
                _ => v[j] == v[j + 1],
            })
        }))
    };
    crate::expand::note_params(&used);
    // 1 から先を先に見る（$j\le n$ だけなら 1 から）
    let from = if holds(1) { Some(if holds(0) && !holds(-1) { 0 } else { 1 }) } else { (2..=INDEX_REACH).find(|k| holds(*k)).or_else(|| (-INDEX_REACH..1).rev().find(|k| holds(*k))) };
    let Some(from) = from else { return Some(Err(format!("条件に合う番号 {} がありません", r.var))) };
    let to = (from..=from + INDEX_REACH).find(|k| !holds(k + 1));
    Some(Ok((from, to)))
}

/// 初めの段が無いときの文
fn no_start(r: &StepRule) -> String {
    format!("初めの段がありません。{}_0({}) = … の行を足してください", r.name, r.args.join(", "))
}

/// 段 k（前の段から順に作る。もうあれば使い回す）
fn build(params: &Params, r: &StepRule, k: i64) -> Result<Rc<Stage>, String> {
    let start = first(r).ok_or_else(|| no_start(r))?;
    if k < start && !r.explicit {
        return Err(format!("{0}_{k} はありません（{0} は {start} 番の段から始まります）", r.name));
    }
    let found = |j: i64| with_built(params, |b| b.stages.get(&(r.name.clone(), j)).cloned());
    let mut last = None;
    // k まで続けて作ってあれば、その先だけ
    let from = if r.explicit { k } else { (start..=k).rev().find(|&j| found(j).is_some()).unwrap_or(start) };
    for j in from..=k {
        let made = match found(j) {
            Some(m) => m,
            None => {
                let key = (r.name.clone(), j);
                if MAKING.with(|m| m.borrow().contains(&key)) {
                    return Err(format!("{0}_{j} の計算に {0}_{j} 自身が要ります。右辺で使えるのは、前の段だけです", r.name));
                }
                MAKING.with(|m| m.borrow_mut().push(key.clone()));
                let made = make(params, r, j, start);
                MAKING.with(|m| m.borrow_mut().pop());
                let made = made?;
                with_built(params, |b| b.stages.insert(key, made.clone()));
                made
            }
        };
        made.used.iter().for_each(|n| crate::expand::note_used(n));
        crate::expand::note_params(made.stage.prog.used_params());
        last = Some(made.stage);
    }
    last.ok_or_else(|| "内部エラー: 段がありません".into())
}

/// 段 j を 1 つ作る
fn make(params: &Params, r: &StepRule, j: i64, start: i64) -> Result<Made, String> {
    let defs = crate::expand::current_defs();
    // 使う所の展開の途中（積分の入れ子の深さなど）を持ち込まないように、新しく展開する
    let mut x = Expander::new(&defs, params);
    let own = format!("{}{j}", r.name);
    let count = |n: usize, what: &str| {
        if n == r.args.len() { Ok(()) } else { Err(format!("{what} の引数の数（{n} 個）が、段の行 {}_({} + 1)({}) と違います", r.name, r.var, r.args.join(", "))) }
    };
    let mut used = vec![r.name.clone()];
    let mut differentiates = false;
    let body = if let Some((_, args, text)) = r.starts.iter().find(|s| s.0 == j) {
        count(args.len(), &format!("{}_{j}", r.name))?;
        expand_text(&mut x, params, text, &|v| args.iter().position(|a| a == v).map(arg))?
    } else if let Some(crate::expand::Def::Function { .. }) = defs.get(&own) {
        used.push(own.clone());
        match x.def_value(&own)? {
            Some(Val::Fn { arity, body }) => {
                count(arity, &format!("{}_{j}", r.name))?;
                body
            }
            _ => return Err(format!("{}_{j} は関数にしてください", r.name)),
        }
    } else if j == start && !r.explicit {
        return Err(no_start(r));
    } else {
        let n = (j - r.shift) as f64;
        let text = derivatives(&r.right, &r.name).unwrap_or_else(|| r.right.clone());
        differentiates = text.contains("@diff");
        expand_text(&mut x, params, &text, &|v| {
            if v == r.var { Some(Expr::Num(n)) } else { r.args.iter().position(|a| a == v).map(arg) }
        })
        .map_err(|e| missing_before(r, j, start, e))?
    };
    if matches!(body, Expr::Tuple(_) | Expr::List(..) | Expr::Matrix { .. }) {
        return Err(format!("{} の段の値は、数 1 つにしてください（点・リストの列は使えません）", r.name));
    }
    let names: Vec<String> = (0..r.args.len()).map(crate::expand::arg_name).collect();
    let vars: Vec<&str> = names.iter().map(String::as_str).collect();
    let mut seen = Vec::new();
    body.collect_vars(&mut seen);
    if seen.iter().any(|v| super::random::is_sample(v)) {
        return Err(format!("乱数の入った関数の列 {} は、P(…)・E[…]・分布の中ではまだ使えません（曲線の行 y = {}_{j}(x) なら、標本 1 本で描けます）", r.name, r.name));
    }
    if let Some(v) = seen.iter().find(|v| !vars.contains(&v.as_str()) && !params.contains_key(*v)) {
        if crate::equation::coord_index(v).is_some() || crate::equation::is_param_var(v) || v.as_str() == "theta" || v.as_str() == "phi" {
            return Err(format!("{} の右辺の {v} は、左辺の引数（{}）にありません", r.name, r.args.join(", ")));
        }
    }
    let prog = Program::compile_with(&body, &vars, params).map_err(|e| {
        let plain = e.clone();
        crate::eval::param_error(e, || plain)
    })?;
    let (calls, unclear, sums) = calls_of(&body, &vars, params)?;
    let nodes = body.node_count();
    let plain = calls.is_empty() && !super::random::any_binder(&body);
    if differentiates && !plain {
        return Err(format!("{}_{j} の式が大きくなりすぎて、右辺の微分を正確に計算できません（{}_{} までは計算できます）", r.name, r.name, j - 1));
    }
    let limit = if r.right.contains("@diff") || r.right.contains('\'') { INLINE_DIFF } else { INLINE };
    let whole = || nodes <= INLINE_WHOLE && r.right.contains("@int") && whole::polynomial(&body, &|v| vars.contains(&v) || params.contains_key(v));
    let inline = (plain && (nodes <= limit || whole())).then(|| body.clone());
    let rank = calls.iter().map(|c| c.0.rank + 1).max().unwrap_or(0);
    let id = fieldnum::rng::name_id(&format!("stage{}{}", r.args.len(), super::random::print_of(&[&body], params)));
    let mut stage = Stage { id, arity: r.args.len(), prog, inline, sums, calls, direct: true, work: nodes, nodes, rank, memo: RefCell::default() };
    if !stage.calls.is_empty() {
        stage.work = points_needed(&stage).unwrap_or(usize::MAX);
        stage.direct = !sums && rank <= DIRECT_DEPTH && !(unclear && rank > 3) && stage.calls.iter().all(|c| c.0.direct) && stage.work <= if stage.arity > 1 { 10 * DIRECT_WORK } else { DIRECT_WORK };
    }
    if !stage.direct && stage.arity > 1 {
        return Err(format!("引数が 2 つ以上の関数の列は、前の段の点が重ならない形や積分のある形だと、段 {j} が計算しきれません（{}_{} までは計算できます）", r.name, j - 1));
    }
    let stage = Rc::new(stage);
    STAGE_TABLE.with(|s| {
        let mut s = s.borrow_mut();
        if s.len() >= KEPT_STAGES {
            s.clear();
        }
        s.insert(id, stage.clone());
    });
    Ok(Made { stage, used })
}

/// 前の段が足りない誤りに、どの行を足せばよいかを添える
fn missing_before(r: &StepRule, j: i64, start: i64, e: String) -> String {
    if e.starts_with(&format!("{}_", r.name)) && e.contains("番の段から始まります") {
        return format!("{}_{j} を計算するには、もう 1 つ初めの段が要ります。{}_{}({}) = … の行を足してください", r.name, r.name, start + 1, r.args.join(", "));
    }
    e
}

/// 右辺の文を読んだ式（覚えておく。`index_i` なら、右辺の i は番号）
fn parsed(params: &Params, text: &str, index_i: bool) -> Result<Expr, String> {
    let key = if index_i { format!("i:{text}") } else { text.to_string() };
    if let Some(e) = with_built(params, |b| b.parsed.get(&key).cloned()) {
        return Ok(e);
    }
    let e = crate::parser::parse_with(text, &crate::expand::names()).map_err(|e| e.to_string())?;
    let e = if index_i { e.rewrite(&crate::parser::imaginary_to_index) } else { e };
    with_built(params, |b| b.parsed.insert(key, e.clone()));
    Ok(e)
}

/// 右辺の文を読んで展開する（`put` は番号の文字と引数に入れる式）
fn expand_text(x: &mut Expander, params: &Params, text: &str, put: &dyn Fn(&str) -> Option<Expr>) -> Result<Expr, String> {
    // 番号が i の列 ℓ_i(x) = Π_{j ≠ i} … の右辺の i は、虚数単位でなく番号（文書 33 の TI10）
    let e = parsed(params, text, put("i").is_some())?;
    let names: Vec<String> = (0..5).map(crate::expand::arg_name).collect();
    let e = sum_nodes(params, &e.substitute(put), &names[..1])?;
    x.scalar(&e)
}

/// 前の段の入った積分を、点ごとに計算する命令（種類 [`INTEGRAL`]）に替える。`vars` は、この場所の変数（右辺の引数・外の積分の変数）。
/// 前の段を使わない積分・引数が 2 つ以上の列は、今までの道のまま
fn sum_nodes(params: &Params, e: &Expr, vars: &[String]) -> Result<Expr, String> {
    let failed: RefCell<Option<String>> = RefCell::new(None);
    let out = e.rewrite(&|e: &Expr| {
        let Expr::Binder { op, var, args, body } = e else { return None };
        let ([lo, hi], "int", true) = (args.as_slice(), op.as_str(), vars.len() < 5) else { return None };
        match integral_node(params, var, [lo, hi], body, vars) {
            Ok(e) => e,
            Err(e) => {
                failed.borrow_mut().get_or_insert(e);
                None
            }
        }
    });
    match failed.into_inner() {
        Some(e) => Err(e),
        None => Ok(out),
    }
}

fn integral_node(params: &Params, var: &str, ends: [&Expr; 2], body: &Expr, vars: &[String]) -> Result<Option<Expr>, String> {
    let defs = crate::expand::current_defs();
    let own = format!("#s{}", vars.len());
    let mut names = vars.to_vec();
    names.push(own.clone());
    // 中の積分を先に
    let body = sum_nodes(params, &body.substitute(&|v: &str| (v == var).then(|| Expr::Var(own.clone()))), &names)?;
    let body = Expander::new(&defs, params).scalar(&body)?;
    // 多項式の積分は、分数の係数のまま
    let letter = |v: &str| vars.iter().any(|w| w == v) || params.contains_key(v);
    if ends.iter().all(|e| e.infinity_sign().is_none()) {
        let mut x = Expander::new(&defs, params);
        if let (Ok(lo), Ok(hi)) = (x.scalar(ends[0]), x.scalar(ends[1])) {
            if let Some(e) = whole::integral(&body, &own, [&lo, &hi], &letter) {
                return Ok(Some(e));
            }
        }
    }
    let mut seen = Vec::new();
    body.collect_vars(&mut seen);
    let refs: Vec<&str> = names.iter().map(String::as_str).collect();
    let (calls, _, _) = calls_of(&body, &refs, params)?;
    if calls.is_empty() || seen.iter().any(|v| v.starts_with('#') && !refs.contains(&v.as_str())) {
        return Ok(None);
    }
    let compiled = |e: &Expr, vars: &[&str]| {
        Program::compile_with(e, vars, params).map_err(|e| {
            let plain = e.clone();
            crate::eval::param_error(e, || plain)
        })
    };
    let outer = &refs[..vars.len()];
    let mut print = String::new();
    let mut end = |e: &Expr| -> Result<Result<Program, f64>, String> {
        let e = Expander::new(&defs, params).scalar(&sum_nodes(params, e, vars)?)?;
        print += &super::random::print_of(&[&e], params);
        Ok(match e.infinity_sign() {
            Some(s) => Err(f64::from(s) * f64::INFINITY),
            None => Ok(compiled(&e, outer)?),
        })
    };
    let ends = [end(ends[0])?, end(ends[1])?];
    let id = fieldnum::rng::name_id(&format!("integral{}{print}{}", vars.len(), super::random::print_of(&[&body], params)));
    let made = Integral { ends, body: compiled(&body, &refs)?, uses: calls.into_iter().map(|c| c.0).collect() };
    crate::expand::note_params(made.body.used_params());
    INTEGRALS.with(|i| {
        let mut i = i.borrow_mut();
        if i.len() >= KEPT_STAGES {
            i.clear();
        }
        i.insert(id, Rc::new(made));
    });
    let mut all = vec![Expr::Num(INTEGRAL as f64), Expr::Num(id as f64)];
    all.extend(vars.iter().map(|v| Expr::Var(v.clone())));
    all.resize(7, Expr::Num(0.0));
    Ok(Some(Expr::Call(Func::RandAt, all)))
}

/// 命令 `Func::RandAt`（種類 [`INTEGRAL`]）の値: 区間を 8 つに分けてから、ガウス・クロンロッドの 15 点と 7 点の和の差が大きい区間を
/// 半分にしていく（前の段の折れ目・跳びの所だけが細かくなる）
pub(super) fn integral_at(id: u64, args: &[f64]) -> f64 {
    use crate::quad::{WG, WGK, XGK};
    let Some(i) = INTEGRALS.with(|i| i.borrow().get(&id).cloned()) else { return f64::NAN };
    let vars = i.body.vars().len() - 1;
    let p = &args[..vars];
    let end = |e: &Result<Program, f64>| match e {
        Ok(e) => inside(|| at_point(std::slice::from_ref(e), p)[0]),
        Err(v) => *v,
    };
    let (a, b) = (end(&i.ends[0]), end(&i.ends[1]));
    if a.is_nan() || b.is_nan() {
        return f64::NAN;
    }
    if a == b {
        return 0.0;
    }
    // 無限の端は s = t/(1 − t²)（両側）・a ± t/(1 − t)（片側）
    let map = |t: f64| -> (f64, f64) {
        match (a.is_infinite(), b.is_infinite()) {
            (false, false) => (t, 1.0),
            (true, true) => (a.signum() * -t / (1.0 - t * t), (1.0 + t * t) / (1.0 - t * t).powi(2) * -a.signum()),
            (false, true) => (a + b.signum() * t / (1.0 - t), b.signum() / (1.0 - t).powi(2)),
            (true, false) => (b + a.signum() * t / (1.0 - t), -a.signum() / (1.0 - t).powi(2)),
        }
    };
    let (from, to) = match (a.is_infinite(), b.is_infinite()) {
        (false, false) => (a, b),
        (true, true) => (-1.0, 1.0),
        _ => (0.0, 1.0),
    };
    let fixed: Vec<Vec<f64>> = p.iter().map(|v| vec![*v; 15]).collect();
    // 1 区間の和 K と、差 |K − G|・大きさ
    let sum = |lo: f64, hi: f64| -> [f64; 3] {
        let (mid, h) = (0.5 * (lo + hi), 0.5 * (hi - lo));
        let (mut s, mut w) = ([0.0; 15], [0.0; 15]);
        for k in 0..15 {
            let x = if k < 8 { -XGK[k] } else { XGK[14 - k] };
            (s[k], w[k]) = map(mid + h * x);
        }
        let mut inputs: Vec<&[f64]> = fixed.iter().map(Vec::as_slice).collect();
        inputs.push(&s);
        let mut y = [0.0; 15];
        inside(|| i.body.eval_batch_real(&inputs, &mut y));
        let (mut k15, mut g7, mut size) = (0.0, 0.0, 0.0);
        for k in 0..15 {
            let j = if k < 8 { k } else { 14 - k };
            let v = y[k] * w[k];
            // 無限の端のすぐそばで、中身がとても小さい所は 0
            let v = if y[k] == 0.0 { 0.0 } else { v };
            k15 += WGK[j] * v;
            size += WGK[j] * v.abs();
            if j % 2 == 1 {
                g7 += WG[j / 2] * v;
            }
        }
        [k15 * h, (k15 - g7).abs() * h.abs(), size * h.abs()]
    };
    let start: Vec<(f64, f64, [f64; 3])> = (0..8)
        .map(|k| {
            let at = |k: i32| from + (to - from) * f64::from(k) / 8.0;
            let (lo, hi) = (at(k), if k == 7 { to } else { at(k + 1) });
            (lo, hi, sum(lo, hi))
        })
        .collect();
    if NEEDED.with(|n| !n.borrow().is_empty()) {
        return f64::NAN;
    }
    let scale: f64 = start.iter().map(|s| s.2[2]).sum();
    if scale.is_nan() {
        return f64::NAN;
    }
    let mut total = 0.0;
    // 中身がどこもとても小さい所（正規の核の、とても遠い点）で、丸めだけを追いかけないための回数の区切り
    let mut splits = 0;
    let mut wait: Vec<(f64, f64, [f64; 3], u8)> = start.into_iter().map(|(a, b, s)| (a, b, s, 0)).collect();
    while let Some((lo, hi, s, depth)) = wait.pop() {
        if s[1] <= (1e-10 * scale).max(1e-250) || depth >= 36 || splits >= 1_000 || s[0].is_nan() {
            total += s[0];
            continue;
        }
        splits += 1;
        let mid = 0.5 * (lo + hi);
        wait.push((lo, mid, sum(lo, mid), depth + 1));
        wait.push((mid, hi, sum(mid, hi), depth + 1));
    }
    total
}

/// 文の中の `F_(n)'(x)`・`F_5''(x)` を、微分 `@at( @diff(s) F_(n)(s),s,(x))` に書き直す。無ければ `None`
fn derivatives(text: &str, name: &str) -> Option<String> {
    if !text.contains('\'') {
        return None;
    }
    let chars: Vec<char> = text.chars().collect();
    let head: Vec<char> = format!("{}_", super::written(name)).chars().collect();
    let mut out = String::new();
    let (mut k, mut changed) = (0, false);
    while k < chars.len() {
        let whole = k == 0 || !(chars[k - 1].is_alphanumeric() || chars[k - 1] == '_');
        if whole && chars[k..].starts_with(&head) {
            // 番号: `_(n)` か `_5`
            let mut end = k + head.len();
            if chars.get(end) == Some(&'(') {
                end = super::matching(&chars, end)? + 1;
            } else {
                while chars.get(end).is_some_and(char::is_ascii_digit) {
                    end += 1;
                }
            }
            let order = chars[end..].iter().take_while(|c| **c == '\'').count();
            let mut open = end + order;
            while chars.get(open) == Some(&' ') {
                open += 1;
            }
            if order > 0 && chars.get(open) == Some(&'(') {
                let close = super::matching(&chars, open)?;
                let inner: String = chars[open + 1..close].iter().collect();
                let inner = derivatives(&inner, name).unwrap_or(inner);
                let call: String = chars[k..end].iter().collect();
                let marks = "@diff(s) (".repeat(order);
                out.push_str(&format!(" @at({marks}{call}(s){},s,({inner}))", ")".repeat(order)));
                (k, changed) = (close + 1, true);
                continue;
            }
        }
        out.push(chars[k]);
        k += 1;
    }
    changed.then_some(out)
}

/// 式の中の、前の段を引く命令（同じものは 1 つ）と、引数の式。2 つ目は、引数が計算しないと決まらないものがあるか、3 つ目は、前の段の入った積分があるか
#[allow(clippy::type_complexity)]
fn calls_of(e: &Expr, vars: &[&str], params: &Params) -> Result<(Vec<(Rc<Stage>, Option<Vec<Program>>)>, bool, bool), String> {
    let mut found: Vec<(u64, Vec<Expr>)> = Vec::new();
    let mut sums: Vec<u64> = Vec::new();
    super::random::walk(e, &mut |e| {
        if let Expr::Call(Func::RandAt, args) = e {
            if let (Expr::Num(kind), Expr::Num(id)) = (&args[0], &args[1]) {
                if *kind == INTEGRAL as f64 {
                    sums.push(*id as u64);
                }
                if *kind == STAGE as f64 {
                    let one = (*id as u64, args[2..].to_vec());
                    if !found.contains(&one) {
                        found.push(one);
                    }
                }
            }
        }
        false
    });
    let mut unclear = false;
    let mut out: Vec<(Rc<Stage>, Option<Vec<Program>>)> = Vec::new();
    for (id, args) in found {
        let stage = lookup(id).ok_or("内部エラー: 前の段がありません")?;
        let clear = args[..stage.arity].iter().all(|a| {
            let mut seen = Vec::new();
            a.collect_vars(&mut seen);
            let mut inner = false;
            super::random::walk(a, &mut |e| {
                inner |= matches!(e, Expr::Call(Func::RandAt, a) if a[0] == Expr::Num(STAGE as f64) || a[0] == Expr::Num(INTEGRAL as f64));
                inner
            });
            !inner && seen.iter().all(|v| vars.contains(&v.as_str()) || params.contains_key(v))
        });
        let progs = if clear { Some(args[..stage.arity].iter().map(|a| Program::compile_with(a, vars, params)).collect::<Result<Vec<_>, _>>()?) } else { None };
        unclear |= !clear;
        out.push((stage, progs));
    }
    for id in &sums {
        let i = INTEGRALS.with(|i| i.borrow().get(id).cloned()).ok_or("内部エラー: 積分がありません")?;
        for stage in &i.uses {
            if !out.iter().any(|(s, p)| s.id == stage.id && p.is_none()) {
                out.push((stage.clone(), None));
            }
        }
    }
    Ok((out, unclear, !sums.is_empty()))
}

fn lookup(id: u64) -> Option<Rc<Stage>> {
    STAGE_TABLE.with(|s| s.borrow().get(&id).cloned())
}

/// 点の座標の、覚えるときの鍵（終わりの 4 ビットを丸める。x + h − h と x を同じ点とみる）
fn key_of(p: &[f64]) -> [u64; 3] {
    std::array::from_fn(|k| p.get(k).map_or(0, |v| (v.to_bits().wrapping_add(8)) >> 4))
}

/// 1 点の値に要る、前の段の点の分までの式の節の数（重なる点は 1 つに数える。点が [`DIRECT`] を超えたら `None`）
fn points_needed(top: &Stage) -> Option<usize> {
    // 段の深いほうから順に、要る点の集まりを前の段へ送る
    let mut wait: BTreeMap<(usize, u64), (Rc<Stage>, HashMap<[u64; 3], Vec<f64>>)> = BTreeMap::new();
    let (mut total, mut work) = (1, top.nodes);
    let mut send = |calls: &[(Rc<Stage>, Option<Vec<Program>>)], points: &[Vec<f64>], wait: &mut BTreeMap<(usize, u64), (Rc<Stage>, HashMap<[u64; 3], Vec<f64>>)>| {
        for (stage, progs) in calls {
            let entry = wait.entry((stage.rank, stage.id)).or_insert_with(|| (stage.clone(), HashMap::new()));
            for (j, p) in points.iter().enumerate() {
                let q = match progs {
                    Some(progs) => at_point(progs, p),
                    // 合成・積分の変数: 点は重ならないとみる
                    None => (0..stage.arity).map(|c| p[c.min(p.len() - 1)] + 1e-3 * (j + 1 + entry.1.len()) as f64 + 0.123).collect(),
                };
                if entry.1.insert(key_of(&q), q).is_none() {
                    total += 1;
                    work += stage.nodes;
                }
                if total > DIRECT {
                    return false;
                }
            }
        }
        true
    };
    let probe: Vec<f64> = (0..top.arity).map(|k| 0.371_234_567 + 0.17 * k as f64).collect();
    if !send(&top.calls, &[probe], &mut wait) {
        return None;
    }
    while let Some((_, (stage, points))) = wait.pop_last() {
        let points: Vec<Vec<f64>> = points.into_values().collect();
        if !send(&stage.calls, &points, &mut wait) {
            return None;
        }
    }
    Some(work)
}

/// 式の並びの、1 点での値
fn at_point(progs: &[Program], p: &[f64]) -> Vec<f64> {
    values(progs, p)
}

/// 段の計算の中で `f` を行う
fn inside<T>(f: impl FnOnce() -> T) -> T {
    let before = INSIDE.replace(true);
    let out = f();
    INSIDE.set(before);
    out
}

/// 命令 `Func::RandAt`（種類 [`STAGE`]）の値
pub(super) fn stage_at(id: u64, args: &[f64]) -> f64 {
    let Some(stage) = lookup(id) else { return f64::NAN };
    let p = &args[..stage.arity];
    if p.iter().any(|v| v.is_nan()) {
        return f64::NAN;
    }
    if stage.direct && (stage.work <= LIGHT || NOW.with(|n| n.borrow().is_none())) {
        return remembered(&stage, p, &|| inside(|| at_point(std::slice::from_ref(&stage.prog), p)[0]));
    }
    if INSIDE.get() { from_cells(&stage, p[0]) } else { remembered(&stage, p, &|| top(&stage, &[p[0]])[0]) }
}

/// 覚えた値（無ければ計算して覚える）
fn remembered(stage: &Stage, p: &[f64], f: &dyn Fn() -> f64) -> f64 {
    let key = key_of(p);
    if let Some(v) = stage.memo.borrow().get(&key) {
        return *v;
    }
    let v = f();
    if late() || NEEDED.with(|n| !n.borrow().is_empty()) {
        // 前の段の小区間がまだ無い（値は仮のもの）
        return v;
    }
    let mut memo = stage.memo.borrow_mut();
    if memo.len() >= KEPT_POINTS {
        memo.clear();
    }
    memo.insert(key, v);
    v
}

/// 段の値をまとめて計算する（引数 1 つ）
fn stage_values(stage: &Rc<Stage>, xs: &[f64]) -> Vec<f64> {
    if stage.inline.is_some() {
        let mut out = vec![0.0; xs.len()];
        stage.prog.eval_batch_real(&[xs], &mut out);
        return out;
    }
    if stage.direct {
        return xs.iter().map(|x| stage_at(stage.id, &[*x])).collect();
    }
    top(stage, xs)
}

/// 今の頼みで、もう時間切れになったか
fn late() -> bool {
    LATE.get().is_some() && LATE.get() == timing::current_slice()
}

/// 表を使う段の値: 右辺のとおりに計算し、足りない小区間があれば、作ってからやり直す
fn top(stage: &Rc<Stage>, xs: &[f64]) -> Vec<f64> {
    if late() {
        return vec![f64::NAN; xs.len()];
    }
    let job = timing::job();
    let mut grown = false;
    let widths = widths_of(stage);
    let before = NOW.with(|n| n.borrow_mut().replace(widths));
    let mut out = vec![f64::NAN; xs.len()];
    loop {
        NEEDED.with(|n| n.borrow_mut().clear());
        BUDGET.set(EXACT * xs.len());
        inside(|| stage.prog.eval_batch_real(&[xs], &mut out));
        let mut todo = NEEDED.take();
        if todo.is_empty() {
            break;
        }
        while let Some(id) = todo.last().copied() {
            // 作った小区間は覚えているので、次の頼みは続きから（1 回に 1 つは作る。段が深いと、作り始めるまでにも時間がかかる）
            if grown && job.out_of_time() {
                LATE.set(timing::current_slice());
                timing::note_cut();
                timing::note_unfinished("関数の列の値（前の段の積分を、細かい区間ごとに計算しています）");
                NOW.with(|n| *n.borrow_mut() = before);
                return vec![f64::NAN; xs.len()];
            }
            if CELLS.with(|c| c.borrow().contains_key(&id)) {
                todo.pop();
                continue;
            }
            NEEDED.with(|n| n.borrow_mut().clear());
            let made = make_cell(id);
            let more = NEEDED.take();
            if more.is_empty() {
                todo.pop();
                CELLS.with(|c| c.borrow_mut().insert(id, made));
                grown = true;
            } else {
                todo.extend(more);
            }
        }
    }
    NOW.with(|n| *n.borrow_mut() = before);
    // 忘れるのは、計算の外でだけ（途中で消すと、作ったそばから足りなくなる）
    CELLS.with(|c| {
        if c.borrow().len() > KEPT_CELLS {
            c.borrow_mut().clear();
        }
    });
    out
}

/// 小区間の補間を作る（前の段の小区間が足りなければ、[`NEEDED`] に入り、値は使わない）
fn make_cell((id, leaf, lo, e): CellId) -> Piece {
    let Some(stage) = lookup(id) else { return Piece::Broken([f64::NAN; cheb::N]) };
    let h = 2f64.powi(e - 1);
    let mid = f64::from_bits(lo) + h;
    let xs = cheb::nodes().map(|t| mid + h * t);
    let mut ys = [0.0; cheb::N];
    BUDGET.set(EXACT_IN_CELL * cheb::N);
    inside(|| stage.prog.eval_batch_real(&[&xs], &mut ys));
    if ys.iter().all(|v| v.is_finite()) {
        let c = cheb::coefficients(&ys);
        if cheb::settled(&c, if stage.sums { 1e-9 } else { 1e-12 }, 1e-200) {
            return Piece::Smooth(c);
        }
    }
    // 倍精度で、これより細かい小区間が作れない所（とても遠い所）も分けない
    if e <= leaf || h <= 1e-13 * mid.abs() || ys.iter().all(|v| v.is_nan()) { Piece::Broken(ys) } else { Piece::Split }
}

/// 前の段の値を小区間から引く。まだ無ければ [`NEEDED`] に入れて NaN
fn from_cells(stage: &Stage, x: f64) -> f64 {
    let Some(widths) = NOW.with(|n| n.borrow().clone()) else { return f64::NAN };
    if x.is_nan() || x.abs() > 1e290 {
        return f64::NAN;
    }
    let leaf = widths.leaf.get(&stage.id).copied().unwrap_or(widths.near - 10);
    let (mut lo, mut e) = widths.base(x);
    let mut broken = false;
    let v = CELLS.with(|cells| {
        let cells = cells.borrow();
        loop {
            let id = (stage.id, leaf, lo.to_bits(), e);
            let h = 2f64.powi(e - 1);
            let t = ((x - lo) / h - 1.0).clamp(-1.0, 1.0);
            match cells.get(&id) {
                Some(Piece::Split) => {
                    e -= 1;
                    if x >= lo + h {
                        lo += h;
                    }
                }
                Some(Piece::Smooth(c)) => return cheb::value(c, t),
                Some(Piece::Broken(v)) => {
                    broken = true;
                    return cheb::broken_line(&cheb::nodes(), v, t);
                }
                None => {
                    NEEDED.with(|n| {
                        let mut n = n.borrow_mut();
                        if n.last() != Some(&id) && !n.contains(&id) {
                            n.push(id);
                        }
                    });
                    return f64::NAN;
                }
            }
        }
    });
    let (left, deep) = (BUDGET.get(), DEEP.get());
    // 積分のある重い右辺は、折れ目の 1 区間の直線のつなぎで十分（足し合わせると見えない）
    if !broken || left == 0 || deep >= DIRECT_DEPTH || stage.sums || stage.nodes > EXACT_NODES {
        return v;
    }
    remembered(stage, &[x], &|| {
        BUDGET.set(left - 1);
        DEEP.set(deep + 1);
        let v = at_point(std::slice::from_ref(&stage.prog), &[x])[0];
        DEEP.set(deep);
        v
    })
}

/// 小区間の切り方を決める: 表示範囲の点から、段ごとに使う範囲を前の段へたどる。
/// F_n(3x) のように範囲が広がる列では、前の段ほど粗くてよい（画面の点より細かい所は見えない）
fn widths_of(stage: &Rc<Stage>) -> Rc<Widths> {
    const POINTS: usize = 65;
    let (lo, hi) = crate::expand::view_x();
    let (lo, hi) = if hi > lo && lo.is_finite() && hi.is_finite() { (lo, hi) } else { (-10.0, 10.0) };
    let key = (stage.id, lo.to_bits(), hi.to_bits());
    if let Some(w) = WIDTHS.with(|w| w.borrow().iter().rev().find(|(k, _)| *k == key).map(|(_, v)| v.clone())) {
        return w;
    }
    let thin = |mut p: Vec<f64>| -> Vec<f64> {
        p.retain(|v| v.is_finite());
        p.sort_by(f64::total_cmp);
        if p.len() <= POINTS { p } else { (0..POINTS).map(|k| p[k * (p.len() - 1) / (POINTS - 1)]).collect() }
    };
    let near = ((hi - lo) / 8.0).log2().ceil().clamp(-900.0, 900.0) as i32;
    let unit = 2f64.powi(near);
    let mut leaf = HashMap::new();
    // 段・使う点・引いた側の段の範囲の広さ
    let mut wait: BTreeMap<(usize, u64), (Rc<Stage>, Vec<f64>, f64)> = BTreeMap::new();
    wait.insert((stage.rank, stage.id), (stage.clone(), (0..POINTS).map(|k| lo + (hi - lo) * k as f64 / (POINTS - 1) as f64).collect(), 0.0));
    while let Some((_, (s, points, outer))) = wait.pop_last() {
        let points = thin(points);
        if points.is_empty() {
            continue;
        }
        // 端の 1 割ずつは見ない（無限の範囲の積分の、とても遠い点に引きずられない）
        let n = points.len() - 1;
        let span = (points[n - n / 10] - points[n / 10]) * 1.25;
        // 少し狭いだけなら、引いた側と同じ幅に（段ごとに幅が違うと、同じ段の表をいくつも作ることになる）
        let span = if span >= outer / 8.0 { span.max(outer) } else { span };
        leaf.insert(s.id, if span > 0.0 { span.log2().ceil().clamp(-900.0, 900.0) as i32 - SPLITS } else { near - 10 });
        for (kid, progs) in &s.calls {
            let entry = wait.entry((kid.rank, kid.id)).or_insert_with(|| (kid.clone(), Vec::new(), 0.0));
            entry.2 = entry.2.max(span);
            match progs {
                Some(p) => {
                    let mut ys = vec![0.0; points.len()];
                    p[0].eval_batch_real(&[&points], &mut ys);
                    entry.1.extend(ys);
                }
                None => entry.1.extend(&points),
            }
        }
    }
    let out = Rc::new(Widths { center: (0.5 * (lo + hi) / unit).round() * unit, near, leaf });
    WIDTHS.with(|w| {
        let mut w = w.borrow_mut();
        if w.len() >= 64 {
            w.remove(0);
        }
        w.push((key, out.clone()));
    });
    out
}

// ---- 行 ----

/// ⚙ の、見せる段の数（既定）
const SHOWN: f64 = 8.0;

/// 関数の列の行と、`F_5'(x)` のある行
pub fn row(row: &Row) -> Result<Shaped, String> {
    let defs = crate::expand::current_defs();
    if row.source.contains('\'') && !defs.views.is_empty() && step_rule(row.source).is_none() {
        // ほかの行の F_5'(x) を微分に
        let mut text = row.source.to_string();
        for r in defs.views.iter().filter_map(rule_of) {
            text = derivatives(&text, &r.name).unwrap_or(text);
        }
        return Ok(if text == row.source { Shaped::No } else { Shaped::Rewrite(text) });
    }
    let Some(r) = any_rule(row.source) else { return Ok(Shaped::No) };
    if r.explicit && defs.views.get(&r.name).is_none_or(|c| c.line != row.source) {
        return Ok(Shaped::No);
    }
    if row.params.contains_key(&r.name) {
        return Err(format!("{0} という名前のスライダーがあるので、関数の列 {0}_n の名前に使えません（スライダーの行を消すか、別の文字にしてください）", r.name));
    }
    if !super::random::usable(&r.name) {
        return Err(format!("{} は座標や媒介変数・定数の名前なので、関数の列の名前に使えません", r.name));
    }
    // ほかの機能か、上の行が同じ名前を決めている
    match defs.views.get(&r.name) {
        Some(c) if c.line == row.source => {}
        Some(_) => return Err(format!("{} はもう、ほかの行で決めています", r.name)),
        None => {}
    }
    let Some(start) = first(&r) else {
        let mut s = Scene::new("関数の列");
        s.problem = Some(no_start(&r));
        let args = r.args.iter().map(|a| latex_name(a)).collect::<Vec<_>>().join(",");
        let line = format!("{}_0\\left({args}\\right)={}", latex_name(&r.name), latex_name(&r.args[0]));
        s.actions = vec![Action { label: format!("初めの段 {}_0 の行を足す", r.name), what: Act::AddRows(vec![line]) }];
        return Ok(Shaped::Scene(s));
    };
    // 番号の文字がスライダーなら、その番号の曲線が今の段
    let slider = r.explicit.then(|| row.params.get(&r.var)).flatten().map(|v| v.re.round().clamp(-1e15, 1e15) as i64);
    // 番号の範囲を式に書いた列（1 ≤ j ≤ n）は、その中の段だけ
    let range = if r.explicit && slider.is_none() { index_range(&r, row.params).transpose()? } else { None };
    if r.explicit && slider.is_none() && range.is_none() && moved(&r, row.params) {
        return Ok(Shaped::Scene(family(&r, row.params)));
    }
    let start = range.map_or(start, |(from, _)| from);
    let last = match slider {
        Some(n) => {
            crate::expand::note_params(std::slice::from_ref(&r.var));
            n
        }
        None => start.saturating_add(row.settings.number("stages", SHOWN).max(1.0).floor().min(1e15) as i64 - i64::from(r.explicit)),
    };
    let last = range.and_then(|(_, to)| to).map_or(last, |to| last.min(to));
    let start = start.min(last);
    // 段の番号の文字（漸化式の列は、今までどおり n）
    let letter = if r.explicit { r.var.as_str() } else { "n" };
    if r.args.len() > 1 {
        // 面は 1 つの段だけ（▶ は無い）
        build(row.params, &r, last)?;
        if r.args.len() == 2 {
            crate::expand::add_note(&format!("段 {letter} = {last}。⚙ で段を変えられます"));
            return Ok(Shaped::Rewrite(format!("z={}_({last})(x,y)", super::written(&r.name))));
        }
        let mut s = Scene::new("関数の列");
        s.note(format!("引数が {} 個なので図にはしません。ほかの行で {}_{last}(…) と使えます", r.args.len(), r.name));
        return Ok(Shaped::Scene(s));
    }
    if !row.draw {
        build(row.params, &r, start + 1)?;
        return Ok(Shaped::Scene(Scene::new(format!("関数の列（{letter} = {start}〜{last}）"))));
    }
    stages_scene(row, &r, start, last).map(Shaped::Scene)
}

/// 描いた段の途中の状態
#[derive(Clone, Default)]
struct Stages {
    /// 段ごとの高さ（終わった段は点の数だけある）
    ys: Vec<Vec<f64>>,
}

/// 段ごとの曲線・▶・隣の段との差のグラフ
fn stages_scene(row: &Row, r: &StepRule, start: i64, last: i64) -> Result<Scene, String> {
    use timing::Resumed;
    let points = if row.coarse { 201 } else { 801 };
    let (lo, hi) = (row.view[0], row.view[1]);
    let letter = if r.explicit { r.var.as_str() } else { "n" };
    let xs = crate::log_axes::spread(lo, hi, points - 1);
    let key = row.key("stages") + &timing::digest(&[&row.settings.text("stages"), &start, &build(row.params, r, start + 1)?.id]);
    let mut done = match timing::resume::<Stages>(&key) {
        Resumed::Done(d) | Resumed::Paused(d) => d,
        Resumed::Continue(d) => d.unwrap_or_default(),
    };
    let job = timing::job();
    // 段ごと・点の 32 個ごとに時間を見る
    'stages: for j in start..=last {
        let at = (j - start) as usize;
        if done.ys.get(at).is_some_and(|y| y.len() == points) {
            continue;
        }
        let stage = build(row.params, r, j)?;
        if done.ys.len() <= at {
            done.ys.push(Vec::with_capacity(points));
        }
        while done.ys[at].len() < points {
            let from = done.ys[at].len();
            let to = (from + 32).min(points);
            let part = stage_values(&stage, &xs[from..to]);
            done.ys[at].extend(part);
            if (to < points || j < last) && job.out_of_time() {
                break 'stages;
            }
        }
    }
    let whole = done.ys.iter().take_while(|y| y.len() == points).count();
    let finished = whole as i64 == last - start + 1;
    if !finished {
        timing::note_unfinished(&format!("段 {letter} = {} まで", start + whole as i64 - 1));
    }
    timing::save(&key, done.clone(), finished);
    let shown = start + whole as i64 - 1;
    let mut s = Scene::new(format!("関数の列（{letter} = {start}〜{}）", if finished { last } else { shown.max(start) }));
    if whole == 0 {
        return Ok(s);
    }
    let (bottom, height) = (row.view[2], row.view[3] - row.view[2]);
    let mut curves: Vec<P3> = Vec::with_capacity(2 * points * whole);
    for (k, ys) in done.ys[..whole].iter().enumerate() {
        let stage = build(row.params, r, start + k as i64)?;
        let at = |x: f64| stage_values(&stage, &[x])[0];
        for i in 0..points {
            let here = if ys[i].is_finite() { row.place(&[xs[i], ys[i]]) } else { BREAK };
            let cut = i + 1 == points || {
                let (a, b) = (ys[i], ys[i + 1]);
                // 画面の外どうしは調べない
                let seen = !(a.max(b) < bottom || a.min(b) > bottom + height);
                (a - b).abs() > 0.02 * height && seen && super::random::jumps(&at, (xs[i], a), (xs[i + 1], b), 0.02 * height)
            };
            curves.push(here);
            curves.push(if cut { BREAK } else { here });
        }
    }
    let per = 2 * points;
    let at = whole - 1;
    if row.settings.on("faint", true) && whole > 1 {
        s.line(Layer::new(Role::Faint, &curves[..per * at]).named("前の段"));
    }
    let main = s.line(Layer::new(Role::Main, &curves[per * at..]).named("今の段"));
    // 隣の段との差（画面の横の範囲で、いちばん大きい所）。両方に値のある点が 1 つも無ければ、比べられない（NaN）
    let gap = |k: usize| done.ys[k].iter().zip(&done.ys[k - 1]).map(|(a, b)| (a - b).abs()).filter(|d| d.is_finite()).fold(f64::NAN, f64::max);
    let gaps: Vec<f64> = (1..whole).map(gap).collect();
    let mut tracks = vec![Track { target: Target::Lines(main), part: Part::All, data: curves.iter().flatten().copied().collect() }];
    if main > 0 {
        tracks.push(Track { target: Target::Lines(0), part: Part::Shown, data: (0..whole).flat_map(|k| [0.0, (per * k) as f64]).collect() });
    }
    if whole > 1 {
        let texts = (0..whole)
            .map(|k| format!("{letter} = {}{}", start + k as i64, if k == 0 { "（初めの段）".to_string() } else { if gaps[k - 1].is_nan() { "。前の段とは比べられません（両方に値のある所がありません）".into() } else { format!("。前の段との差は {} まで", super::random::short(gaps[k - 1])) } }))
            .collect();
        s.frames = Some(Frames { name: letter.into(), times: (0..whole).map(|k| (start + k as i64) as f64).collect(), at, tracks, texts });
        let spread = gaps.iter().all(|g| *g > 0.0 || g.is_nan()) && gaps.iter().copied().fold(0.0, f64::max) > 1e3 * gaps.iter().copied().fold(f64::INFINITY, f64::min);
        s.graphs.push(MiniSeries {
            title: "前の段との差（画面の横の範囲でいちばん大きい所）".into(),
            xs: (1..whole).map(|k| (start + k as i64) as f64).collect(),
            series: vec![Series { name: "差".into(), ys: gaps.clone() }],
            log: [false, spread],
            follow: Follow::Frames,
        });
    }
    s.note(format!("ほかの行では {}_{shown}({}) のように、段の番号を付けて使えます", r.name, r.args[0]));
    // 値のある所が変わる段・比べられない段は、動いている側に数える
    let moves = |k: usize| !(gaps[k] <= 1e-3 * height) || done.ys[k].iter().zip(&done.ys[k + 1]).any(|(a, b)| a.is_finite() != b.is_finite());
    if let Some(k) = (0..gaps.len()).rev().find(|k| moves(*k)).map(|k| k + 1).filter(|k| *k < gaps.len()) {
        s.note(format!("この画面では、{letter} = {} から先の段はほとんど動きません（差は画面の高さの 1/1000 まで）", start + k as i64));
    }
    if done.ys[whole - 1].iter().all(|v| !v.is_finite()) {
        // 途中の数が大きすぎただけ（n = 171 の n!·xⁿ/n!）のこともあるので、値が無いとは言わない
        s.note("この段は、画面の横の範囲のどの点でも値を計算できませんでした（実数の値が無いか、途中の数が扱える大きさ 10³⁰⁸ を超えました）");
    }
    Ok(s)
}
