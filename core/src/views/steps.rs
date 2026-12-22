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

use super::{Arg, Claim, Known, Row, Shaped};
use crate::diff::{diff, div, sub};
use crate::eval::{as_real, Program};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};
use crate::scene::{Follow, Frames, Label, Layer, MiniSeries, Part, Role, Scene, Series, Target, Track, BREAK, P3};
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
    if parts.iter().any(|p| matches!(p, Expr::Tuple(_) | Expr::List(_))) {
        return Err("初めの点は 1 つだけにしてください（点の並びではなく、(4, 1) のような点 1 つ）".into());
    }
    if parts.len() > 3 {
        return Err(format!("初めの点は 1〜3 成分にしてください（今は {} 成分）", parts.len()));
    }
    if let [one] = parts.as_slice() {
        if crate::parser::uses_i(one) {
            let p = row.compile(one, &[]).map_err(|_| "歩みの初めの点は、数とスライダーだけで書いてください".to_string())?;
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
    if out.iter().any(|e| matches!(e, Expr::Matrix { .. } | Expr::Tuple(_) | Expr::List(_))) {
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

/// `orbit(G, 点, 歩数)` の行
pub fn orbit(row: &Row) -> Result<Shaped, String> {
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
fn contour(xs: &[f64], ys: &[f64], grid: &[f64], level: f64) -> Vec<[f64; 2]> {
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
// 関数の列（FV11）
// ---------------------------------------------------------------------------

/// 関数の列 `F_(n+1)(x) = …`・`F_0(x) = …` の行を引き受けるか
pub fn claim(_: &str, _: &Known) -> Option<Claim> {
    None
}

/// 関数の列の行を描く
pub fn row(_: &Row) -> Result<Shaped, String> {
    Ok(Shaped::No)
}
