//! 時刻ごとの推移 $p_{t+1}=p_tP_t$ と、見えない状態の列（隠れマルコフ）。横が時刻、縦が状態の格子の図で描く。
//!
//! | 行 | 値・図 |
//! |---|---|
//! | `forward(π,A,B,o)` | 行が時刻、列が状態の表 $\alpha_t(j)=P(o_1,\dots,o_t,\ s_t=j)$。丸の濃さは $P(s_t=j\mid o_1,\dots,o_t)$ |
//! | `posterior(π,A,B,o)` | すべての観測を知ったときの $P(s_t=j\mid o)$ |
//! | `viterbi(π,A,B,o)` | 一番起きやすい道（状態の番号 1, 2, … の並び） |
//! | $p_{t+1}=p_tP_t$ に ⚙「推移の図」 | 分布の移り変わり（帯の太さは $p_t(i)P_t(i,j)$） |
//!
//! `π` は初めの確率、`A` は推移（行の和が 1。文字 $t$ の入った行列なら、$t=1,2,\dots$ の順に時刻 $t$ から $t+1$ の推移）、`B` は状態ごとの
//! 観測の確率（行が状態、列が観測の番号）、`o` は観測の番号の並び。和が 1 でない行・負の成分は、直さずに、どこかを言って断る。
//! 観測の並びの確率が 0 なら、条件つきの確率も道も決まらないと言って断る。
//!
//! 時刻ごとに一番起きやすい状態を並べたものは、一番起きやすい道と同じとは限らない（つながらない道になることもある）。図に両方を出す。
//! 計算の芯は `fieldnum::hidden`。成分が有理数で、列が短ければ分数で計算する

use fieldnum::hidden::{largest, Chain, Compared};
use fieldnum::markov::Number;

use super::values::fraction;
use super::{names, Rat, Show, Table};
use crate::equation::format_number;
use crate::expand::linalg::Mat;
use crate::expand::{matrix_value, Expander, Val};
use crate::linalg::Matrix;
use crate::parser::{BinOp, Expr, Rel};
use crate::scene::{Act, Action, Follow, Label, Layer, MiniSeries, Palette, Role, Scene, Series, BREAK, P3};
use crate::views::{Row, Shaped};

/// これより長い列は、分数でなく浮動小数点数で計算する（分母が長くなり、待たせるため）
const EXACT_STEPS: usize = 40;

impl Compared for Rat {
    fn more(&self, o: &Rat) -> bool {
        self.0 > o.0
    }
    fn scale(_: &Rat) -> Option<Rat> {
        None
    }
    fn ln(&self) -> f64 {
        self.f().ln()
    }
}

/// 確率の並び・表が、足して 1 で負が無いか。違えば、どこが違うかの文（直して続けない）
fn sound(m: &Matrix, what: &str, line: &dyn Fn(usize) -> String) -> Result<(), String> {
    for i in 0..m.rows {
        let row: Vec<f64> = (0..m.cols).map(|j| m.at(i, j)).collect();
        if let Some(j) = row.iter().position(|v| *v < 0.0) {
            return Err(format!("{what}{}の {} 番目が負（{}）なので、確率として読めません", line(i), j + 1, format_number(row[j])));
        }
        let (sum, one) = match m.rationals() {
            Some(q) => {
                let s = q[i * m.cols..(i + 1) * m.cols].iter().fold(Rat::zero(), |s, v| Number::add(&s, v));
                (s.cell().text, s == Rat::one())
            }
            None => {
                let s = row.iter().sum::<f64>();
                (format_number(s), (s - 1.0).abs() < super::NEAR)
            }
        };
        if !one {
            return Err(format!("{what}{}の和が {sum} で、1 ではありません。確率の表ではないので、計算しません（和が 1 になるように、表を書き直してください）", line(i)));
        }
    }
    Ok(())
}

fn row_of(i: usize) -> String {
    format!(" の {} 行目", i + 1)
}

/// 命令の引数を読んだもの
struct Read {
    n: usize,
    start: Matrix,
    /// 時刻ごとの推移（1 つ目は 1 → 2）
    moves: Vec<Matrix>,
    emit: Matrix,
    /// 観測の番号（0 から）
    seen: Vec<usize>,
    /// 推移が時刻で変わるか
    varied: bool,
}

/// 式 `e`（文字 `t` が残っていれば `at` を入れる）の行列
fn table(x: &mut Expander, e: &Expr, what: &str) -> Result<Mat, String> {
    let v = x.scalar(e)?;
    Mat::of(&v).ok_or_else(|| format!("{what}には、行列か数の組を書いてください"))
}

/// 成分に残った、スライダーでない文字
fn letters(m: &Mat, x: &Expander) -> Vec<String> {
    let mut out = Vec::new();
    m.items.iter().for_each(|e| e.collect_vars(&mut out));
    out.retain(|v| !x.params.contains_key(v));
    out
}

fn fixed(m: &Mat, x: &Expander, what: &str) -> Result<Matrix, String> {
    if m.items.iter().any(crate::parser::uses_i) {
        return Err(format!("{what}の成分は、実数にしてください"));
    }
    crate::expand::note_names(&m.items);
    Matrix::from_items(m.rows, m.cols, &m.items, x.params).ok_or_else(|| {
        let own = letters(m, x);
        let first = m.items.iter().find_map(|e| crate::eval::param_error_in(e, &[], x.params));
        first.filter(|_| !own.is_empty()).unwrap_or_else(|| format!("{what}の成分を、数にできません"))
    })
}

/// 並び（横でも縦でもよい）を横 1 行に
fn flat(m: Matrix, what: &str) -> Result<Matrix, String> {
    if m.rows.min(m.cols) != 1 {
        return Err(format!("{what}は、数の並び (…) にしてください（今は {}×{} の行列）", m.rows, m.cols));
    }
    let n = m.rows * m.cols;
    Ok(match m.rationals() {
        Some(q) => Matrix::from_rationals(1, n, q),
        None => Matrix::new(1, n, (0..n).map(|k| m.at(k / m.cols, k % m.cols)).collect()),
    })
}

fn read(x: &mut Expander, op: &str, args: &[Expr]) -> Result<Read, String> {
    let [start, a, b, o] = args else {
        return Err(format!("{op}(π, A, B, o) と、4 つ書いてください（初めの確率・推移の行列・状態ごとの観測の確率の行列・観測の番号の並び）"));
    };
    let start = {
        let m = table(x, start, "初めの確率 π")?;
        flat(fixed(&m, x, "初めの確率 π")?, "初めの確率 π")?
    };
    let n = start.cols;
    let emit = {
        let m = table(x, b, "観測の確率 B")?;
        fixed(&m, x, "観測の確率 B")?
    };
    let seen = {
        // 並び [1, 2, 1] も組 (1, 2, 1) も
        let v = x.scalar(o)?;
        let m = match v {
            Expr::List(items, _) => Mat { rows: items.len(), cols: 1, items },
            v => Mat::of(&v).unwrap_or(Mat { rows: 1, cols: 1, items: vec![v] }),
        };
        flat(fixed(&m, x, "観測の並び o")?, "観測の並び o")?
    };
    if emit.rows != n {
        return Err(format!("状態は {n} 個（π の長さ）なので、観測の確率 B も {n} 行にしてください（今は {} 行）", emit.rows));
    }
    sound(&start, "初めの確率 π ", &|_| String::new())?;
    sound(&emit, "観測の確率 B", &row_of)?;
    let seen: Vec<usize> = (0..seen.cols)
        .map(|k| {
            let v = seen.at(0, k);
            if v.fract() == 0.0 && v >= 1.0 && v <= emit.cols as f64 {
                Ok(v as usize - 1)
            } else {
                Err(format!("観測の {} 番目が {} です。観測の番号は、1 から {}（B の列の数）までの整数にしてください", k + 1, format_number(v), emit.cols))
            }
        })
        .collect::<Result<_, _>>()?;
    // 番号つきの行列 A_t（P_t = … の行で決めたもの）は、番号に時刻を入れてから開く
    let step = {
        let mut own = Vec::new();
        a.collect_vars(&mut own);
        let defs = crate::expand::current_defs();
        own.retain(|v| !x.params.contains_key(v) && defs.get(v).is_none() && defs.views.get(v).is_none());
        if own.len() == 1 { own.pop() } else { None }
    };
    let timed = |t: f64| a.substitute(&|v: &str| (step.as_deref() == Some(v)).then_some(Expr::Num(t)));
    let general = table(x, &timed(1.0), "推移の行列 A")?;
    if general.rows != n || general.cols != n {
        return Err(format!("状態は {n} 個（π の長さ）なので、推移の行列 A は {n}×{n} にしてください（今は {}×{}）", general.rows, general.cols));
    }
    let own = letters(&general, x);
    let varied = !own.is_empty() || step.is_some();
    if own.len() > 1 {
        return Err(format!("推移の行列 A に、決めていない文字が {} つあります（{}）。時刻の文字は 1 つにしてください", own.len(), own.join("・")));
    }
    let mut moves: Vec<Matrix> = Vec::new();
    for t in 1..seen.len() {
        if !varied && t > 1 {
            moves.push(moves[0].clone());
            continue;
        }
        let general = if step.is_some() { table(x, &timed(t as f64), "推移の行列 A")? } else { Mat { rows: n, cols: n, items: general.items.clone() } };
        if general.rows != n || general.cols != n {
            return Err(format!("時刻 {t} の推移の行列 A が {n}×{n} ではありません（{}×{}）", general.rows, general.cols));
        }
        let at = Mat { rows: n, cols: n, items: general.items.iter().map(|e| e.substitute(&|v: &str| own.first().filter(|o| *o == v).map(|_| Expr::Num(t as f64)))).collect() };
        let m = fixed(&at, x, "推移の行列 A")?;
        sound(&m, &if varied { format!("時刻 {t} の推移の行列 A") } else { "推移の行列 A".into() }, &row_of)?;
        moves.push(m);
    }
    if seen.len() == 1 {
        // 1 つだけの観測では使わないが、表として正しいかは見る
        let one = Mat { rows: n, cols: n, items: general.items.iter().map(|e| e.substitute(&|v: &str| own.first().filter(|o| *o == v).map(|_| Expr::Num(1.0)))).collect() };
        sound(&fixed(&one, x, "推移の行列 A")?, "推移の行列 A", &row_of)?;
    }
    Ok(Read { n, start, moves, emit, seen, varied })
}

/// 計算した答えの全部
struct Study {
    /// $\alpha_t(j)$（割る前の値）
    forward: Vec<Vec<Expr>>,
    /// 時刻ごとに、それまでの観測で分かる確率
    so_far: Vec<Vec<f64>>,
    /// すべての観測を使った確率（分数の文つき）
    after: Vec<Vec<Expr>>,
    after_text: Vec<Vec<String>>,
    after_value: Vec<Vec<f64>>,
    /// $P(o)$ の文
    chance: String,
    path: Vec<usize>,
    path_chance: String,
    tied: bool,
    /// 時刻ごとに一番起きやすい状態
    modes: Vec<usize>,
    /// その並びを 1 本の道と見たときの確率の文と、0 か
    modes_chance: (String, bool),
    modes_tied: bool,
}

trait Answer: Compared + Show {
    fn expr(&self) -> Expr;
}

impl Answer for Rat {
    fn expr(&self) -> Expr {
        fraction(self)
    }
}

impl Answer for f64 {
    fn expr(&self) -> Expr {
        Expr::Num(*self)
    }
}

/// $e^{\text{log}}v$ の文（小さすぎて f64 で書けなければ、10 の累乗で）
fn scaled<T: Answer>(v: &T, log: f64) -> String {
    if log == 0.0 {
        return v.cell().text;
    }
    let ten = (log + v.ln()) / std::f64::consts::LN_10;
    if ten > -300.0 {
        return format!("約 {}", format_number(10f64.powf(ten)));
    }
    format!("約 {} × 10^({})", format_number(10f64.powf(ten - ten.floor())), ten.floor())
}

fn solve<T: Answer>(r: &Read, start: &[T], moves: &[Vec<T>], emit: &[T]) -> Option<Study> {
    let n = r.n;
    let seen: Vec<Vec<T>> = r.seen.iter().map(|o| (0..n).map(|i| emit[i * r.emit.cols + o].clone()).collect()).collect();
    let c = Chain { n, start, moves, seen: &seen };
    let f = c.forward();
    let total = |v: &[T]| v.iter().fold(T::zero(), |s, x| s.add(x));
    let after = c.posterior()?;
    let best = c.best()?;
    let modes: Vec<usize> = after.iter().map(|v| largest(v)).collect();
    let modes_tied = after.iter().zip(&modes).any(|(v, k)| v.iter().enumerate().any(|(i, x)| i != *k && !v[*k].more(x)));
    // 並びを道と見たときの確率
    let (mut log, mut chance) = (0.0, start[modes[0]].mul(&seen[0][modes[0]]));
    for t in 1..modes.len() {
        chance = chance.mul(&moves[t - 1][modes[t - 1] * n + modes[t]]).mul(&seen[t][modes[t]]);
        if let Some(s) = T::scale(&chance) {
            log += s.ln();
            chance = chance.div(&s);
        }
    }
    let last = f.table.last()?;
    let whole = total(last);
    Some(Study {
        forward: f.table.iter().zip(&f.logs).map(|(v, log)| v.iter().map(|x| if *log == 0.0 { x.expr() } else { Expr::Num(x.cell().v * log.exp()) }).collect()).collect(),
        so_far: f.table.iter().map(|v| {
            let s = total(v);
            v.iter().map(|x| x.div(&s).cell().v).collect()
        }).collect(),
        after_text: after.iter().map(|v| v.iter().map(|x| x.cell().text).collect()).collect(),
        after_value: after.iter().map(|v| v.iter().map(|x| x.cell().v).collect()).collect(),
        after: after.iter().map(|v| v.iter().map(Answer::expr).collect()).collect(),
        chance: scaled(&whole, *f.logs.last()?),
        path_chance: scaled(&best.chance, best.log),
        path: best.path,
        tied: best.tied,
        modes_chance: (scaled(&chance, log), chance.is_zero()),
        modes,
        modes_tied,
    })
}

/// 観測の並びの確率が 0 のときの誤り
const NEVER: &str = "この観測の並びが起きる確率は 0 なので、観測を条件にした確率も、最も確率の高い状態の列も決まりません（どの道も、どこかの確率が 0 です）";

fn study(r: &Read) -> Result<Study, String> {
    let values = |m: &Matrix| (0..m.rows * m.cols).map(|k| m.at(k / m.cols, k % m.cols)).collect::<Vec<f64>>();
    let exact = (r.seen.len() <= EXACT_STEPS)
        .then(|| Some((r.start.rationals()?, r.moves.iter().map(Matrix::rationals).collect::<Option<Vec<_>>>()?, r.emit.rationals()?)))
        .flatten();
    match exact {
        Some((s, m, e)) => solve(r, &s, &m, &e),
        None => solve(r, &values(&r.start), &r.moves.iter().map(values).collect::<Vec<_>>(), &values(&r.emit)),
    }
    .ok_or_else(|| NEVER.to_string())
}

fn grid(rows: Vec<Vec<Expr>>) -> Expr {
    let cols = rows.first().map_or(0, Vec::len);
    Mat { rows: rows.len(), cols, items: rows.into_iter().flatten().collect() }.into_expr()
}

/// $\alpha_t(j)$ の表（観測の並びの確率が 0 でも、値は 0 と決まる）
pub(crate) fn forward(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let r = read(x, "forward", args)?;
    match study(&r) {
        Ok(s) => Ok(Val::S(grid(s.forward))),
        Err(e) if e == NEVER => {
            let values = |m: &Matrix| (0..m.rows * m.cols).map(|k| m.at(k / m.cols, k % m.cols)).collect::<Vec<f64>>();
            let (start, moves, emit) = (values(&r.start), r.moves.iter().map(values).collect::<Vec<_>>(), values(&r.emit));
            let seen: Vec<Vec<f64>> = r.seen.iter().map(|o| (0..r.n).map(|i| emit[i * r.emit.cols + o]).collect()).collect();
            let f = Chain { n: r.n, start: &start, moves: &moves, seen: &seen }.forward();
            Ok(Val::S(grid(f.table.iter().zip(&f.logs).map(|(v, l)| v.iter().map(|v| Expr::Num(v * l.exp())).collect()).collect())))
        }
        Err(e) => Err(e),
    }
}

/// すべての観測を知ったときの、時刻ごとの状態の確率
pub(crate) fn posterior(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let r = read(x, "posterior", args)?;
    Ok(Val::S(grid(study(&r)?.after)))
}

/// 一番起きやすい道（状態の番号の並び）
pub(crate) fn viterbi(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let r = read(x, "viterbi", args)?;
    let path = study(&r)?.path;
    Ok(Val::S(Mat { rows: path.len(), cols: 1, items: path.into_iter().map(|k| Expr::Num((k + 1) as f64)).collect() }.into_expr()))
}

// ---------------------------------------------------------------------------
// 絵
// ---------------------------------------------------------------------------

const ROUND: usize = 28;
/// 丸・線を描く時刻の数の目安（これより長い列は、初めのほうだけを描いてそう書く）
const SHOWN: usize = 60;

/// 横が時刻、縦が状態の格子
struct Lattice<'a> {
    row: &'a Row<'a>,
    n: usize,
    steps: usize,
    names: Vec<String>,
}

impl Lattice<'_> {
    const WIDE: f64 = 2.2;
    const TALL: f64 = 2.4;
    const R: f64 = 0.5;

    fn at(&self, t: usize, i: usize) -> [f64; 2] {
        [(t as f64 - 0.5 * (self.steps - 1) as f64) * Self::WIDE, (0.5 * (self.n - 1) as f64 - i as f64) * Self::TALL]
    }

    fn place(&self, p: [f64; 2]) -> P3 {
        self.row.place(&p)
    }

    fn label(&self, out: &mut Scene, p: [f64; 2], text: String, role: Role) {
        out.labels.push(Label { at: self.place(p), text, role });
    }

    /// 帯（太さが重み）
    fn flows(&self, out: &mut Scene, weight: &dyn Fn(usize, usize, usize) -> f64, name: &str) {
        let mut points: Vec<P3> = Vec::new();
        let mut thin: Vec<P3> = Vec::new();
        for t in 0..self.steps.saturating_sub(1) {
            for i in 0..self.n {
                for j in 0..self.n {
                    let w = weight(t, i, j);
                    if w <= 0.0 {
                        continue;
                    }
                    let (a, b) = (self.at(t, i), self.at(t + 1, j));
                    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                    let len = dx.hypot(dy);
                    let (u, v) = ([dx / len, dy / len], [-dy / len, dx / len]);
                    let (from, to) = ([a[0] + Self::R * u[0], a[1] + Self::R * u[1]], [b[0] - Self::R * u[0], b[1] - Self::R * u[1]]);
                    let h = 0.42 * Self::R * w;
                    let side = |p: [f64; 2], s: f64| self.place([p[0] + s * h * v[0], p[1] + s * h * v[1]]);
                    points.extend([side(from, 1.0), side(from, -1.0), side(to, -1.0), side(from, 1.0), side(to, -1.0), side(to, 1.0)]);
                    thin.extend([self.place(from), self.place(to), BREAK]);
                }
            }
        }
        out.line(Layer::new(Role::Faint, &thin));
        out.fill(Layer::new(Role::Aux, &points).named(name));
    }

    /// 丸（濃さが確率）と、中の数
    fn discs(&self, out: &mut Scene, p: &dyn Fn(usize, usize) -> f64, text: &dyn Fn(usize, usize) -> String) {
        let (mut fill, mut shade, mut ring): (Vec<P3>, Vec<f32>, Vec<P3>) = (Vec::new(), Vec::new(), Vec::new());
        for t in 0..self.steps {
            for i in 0..self.n {
                let c = self.at(t, i);
                let on = |k: usize| {
                    let a = std::f64::consts::TAU * k as f64 / ROUND as f64;
                    self.place([c[0] + Self::R * a.cos(), c[1] + Self::R * a.sin()])
                };
                for k in 0..ROUND {
                    fill.extend([self.place(c), on(k), on(k + 1)]);
                    shade.extend([p(t, i) as f32; 3]);
                }
                ring.extend((0..=ROUND).map(on));
                ring.push(BREAK);
                if self.steps * self.n <= 80 {
                    self.label(out, [c[0], c[1] - 1.55 * Self::R], text(t, i), Role::Main);
                }
            }
        }
        // 0 は白、1 は濃い赤（推移の図と同じ色）
        let mut l = Layer::new(Role::Main, &fill).colored(shade, Palette::Diverging);
        l.range = Some((-1.0, 1.0));
        out.fill(l);
        out.line(Layer::new(Role::Main, &ring));
        for i in 0..self.n {
            let c = self.at(0, i);
            self.label(out, [c[0] - 2.2 * Self::R, c[1]], self.names[i].clone(), Role::Main);
        }
    }

    fn path(&self, out: &mut Scene, path: &[usize]) {
        let points: Vec<P3> = path.iter().take(self.steps).enumerate().map(|(t, i)| self.place(self.at(t, *i))).collect();
        out.line(Layer::new(Role::Result, &points).named("一番起きやすい道"));
    }

    fn heads(&self, out: &mut Scene, text: &dyn Fn(usize) -> String) {
        for t in 0..self.steps {
            let c = self.at(t, 0);
            self.label(out, [c[0], c[1] + 1.9 * Self::R], text(t), Role::Aux);
        }
    }

    fn zoom(&self, out: &mut Scene) {
        let half = (0.5 * (self.steps as f64 * Self::WIDE)).max(0.5 * self.n as f64 * Self::TALL) + 0.6;
        out.actions.push(Action { label: "図に合わせて拡大".into(), what: Act::Zoom([0.0, 0.0, 0.0, half]) });
    }
}

fn percent_text(v: f64) -> String {
    format_number((v * 1000.0).round() / 1000.0)
}

/// 命令だけの行 `viterbi(…)`・`posterior(…)`・`forward(…)`（`V=viterbi(…)` も）
pub(super) fn row(row: &Row) -> Result<Shaped, String> {
    const OPS: [&str; 3] = ["forward", "posterior", "viterbi"];
    if !OPS.iter().any(|w| row.source.contains(&format!("{{{w}}}"))) {
        return Ok(Shaped::No);
    }
    let Ok(chains) = crate::parser::parse_system_with(row.source, &crate::expand::names()) else { return Ok(Shaped::No) };
    let [chain] = chains.as_slice() else { return Ok(Shaped::No) };
    let (e, name) = match (chain.rels.as_slice(), chain.exprs.as_slice()) {
        ([], [e]) => (e, None),
        ([Rel::Eq], [Expr::Var(n), e]) => (e, Some(n.clone())),
        _ => return Ok(Shaped::No),
    };
    let Expr::Op { op, args } = e else { return Ok(Shaped::No) };
    if !OPS.contains(&op.as_str()) {
        return Ok(Shaped::No);
    }
    let defs = crate::expand::current_defs();
    let r = read(&mut Expander::new(&defs, row.params), op, args)?;
    let s = match study(&r) {
        // 前向きの和は、確率が 0 の観測の並びでも決まる
        Err(e) if e == NEVER && op == "forward" => {
            let mut out = Scene::new("前向きの和: P(o) = 0".to_string());
            out.note(NEVER);
            if let Some(n) = name {
                crate::expand::mark_def_line(&n, Some(out.kind.clone()));
            }
            return Ok(Shaped::Scene(out));
        }
        s => s?,
    };
    let names = names(row, r.n);
    let word = |p: &[usize]| p.iter().take(30).map(|i| names[*i].as_str()).collect::<Vec<_>>().join(" → ") + if p.len() > 30 { " → …" } else { "" };
    let title = match op.as_str() {
        "viterbi" => format!("一番起きやすい道: {}", word(&s.path)),
        "posterior" => "すべての観測を知ったときの、時刻ごとの状態の確率".into(),
        _ => format!("前向きの和: P(o) = {}", s.chance),
    };
    let mut out = Scene::new(title);
    out.note(format!("観測の並びの確率 P(o) = {}{}", s.chance, if r.varied { "（推移は時刻ごとに違う）" } else { "" }));
    out.note(format!("一番起きやすい道は {}（観測といっしょに起きる確率 {}）{}", word(&s.path), s.path_chance, if s.tied { "。同じ確率の道がほかにもあります" } else { "" }));
    let same = s.path == s.modes;
    out.note(format!(
        "時刻ごとに一番起きやすい状態は {}{}。{}",
        word(&s.modes),
        if s.modes_tied { "（同じ確率の状態がある時刻では、番号の小さいほう）" } else { "" },
        if same {
            "道と同じ並びです".to_string()
        } else if s.modes_chance.1 {
            "道とは違い、つなげた並びは起こりえません（確率 0 の移り方が入る）".into()
        } else {
            format!("道とは違います（つなげた並びを 1 本の道と見た確率は {}）", s.modes_chance.0)
        }
    ));
    let steps = r.seen.len();
    if row.draw {
        let shown = steps.min(SHOWN);
        if shown < steps {
            out.note(format!("図は初めの {shown} 個の時刻だけです（計算は {steps} 個の全部）"));
        }
        let board = Lattice { row, n: r.n, steps: shown, names };
        board.flows(&mut out, &|t, i, j| r.moves[t].at(i, j), "推移の確率");
        let far = op == "forward";
        let p = |t: usize, i: usize| if far { s.so_far[t][i] } else { s.after_value[t][i] };
        board.discs(&mut out, &p, &|t, i| if far || s.after_text[t][i].chars().count() > 6 { percent_text(p(t, i)) } else { s.after_text[t][i].clone() });
        board.path(&mut out, &s.path);
        let own: Vec<P3> = s.modes.iter().take(shown).enumerate().map(|(t, i)| board.place(board.at(t, *i))).collect();
        out.point(Layer::new(Role::Warn, &own).named("時刻ごとに一番起きやすい状態"));
        board.heads(&mut out, &|t| format!("観測 {}", r.seen[t] + 1));
        board.zoom(&mut out);
        out.note(format!("丸の濃さと数は {}、帯の太さは推移の確率、線は一番起きやすい道、点は時刻ごとに一番起きやすい状態", if far { "その時刻までの観測で分かる確率" } else { "すべての観測を使った確率" }));
    }
    if let Some(n) = name {
        crate::expand::mark_def_line(&n, Some(out.kind.clone()));
    }
    Ok(Shaped::Scene(out))
}

/// $p_{t+1}=p_tP_t$ の形なら、(名前, 番号の文字, 左に $p_t$ を除いた行列の式)
fn step_rule(row: &Row) -> Option<(String, String, Expr)> {
    let chains = crate::parser::parse_system_with(row.source, &crate::expand::names()).ok()?;
    let chain = chains.first()?;
    let [Rel::Eq, ..] = chain.rels.as_slice() else { return None };
    let Expr::Index { name, index } = &chain.exprs[0] else { return None };
    let Expr::Bin(BinOp::Add, v, one) = &**index else { return None };
    let (Expr::Var(t), Expr::Num(1.0)) = (&**v, &**one) else { return None };
    let own = |e: &Expr| matches!(e, Expr::Index { name: n, index } if n == name && matches!(&**index, Expr::Var(v) if v == t));
    // p_t P_t Q_t（左から順に掛ける）も
    fn right(e: &Expr, own: &dyn Fn(&Expr) -> bool) -> Option<Option<Expr>> {
        if own(e) {
            return Some(None);
        }
        let Expr::Bin(BinOp::Mul, a, b) = e else { return None };
        Some(Some(match right(a, own)? {
            None => (**b).clone(),
            Some(m) => Expr::Bin(BinOp::Mul, Box::new(m), b.clone()),
        }))
    }
    Some((name.clone(), t.clone(), right(&chain.exprs[1], &own)??))
}

/// ⚙「推移の図」を入れた $p_{t+1}=p_tP_t$ の行
pub(super) fn course(row: &Row) -> Result<Option<Scene>, String> {
    let Some((name, letter, matrix)) = step_rule(row) else { return Ok(None) };
    let start = Expr::Index { name: name.clone(), index: Box::new(Expr::Num(0.0)) };
    let missing = || format!("初めの分布の行 {name}_0 = (1, 0) を足してください（成分は、負でなく、足して 1）");
    let (rows, cols, items) = matrix_value(&start, row.params)?.ok_or_else(missing)?;
    let what = format!("初めの分布 {name}_0 ");
    let p = flat(Matrix::from_items(rows, cols, &items, row.params).ok_or_else(missing)?, &what)?;
    sound(&p, &what, &|_| String::new())?;
    let n = p.cols;
    let steps = row.settings.number("mcn", 10.0).round().clamp(1.0, 1e6) as usize;
    let mut shares: Vec<Vec<f64>> = vec![(0..n).map(|k| p.at(0, k)).collect()];
    let mut exact = p.rationals();
    let mut moves: Vec<Table> = Vec::new();
    for t in 0..steps {
        let at = matrix.substitute(&|v: &str| (v == letter).then_some(Expr::Num(t as f64)));
        let what = format!("時刻 {letter} = {t} の推移の行列");
        let Some((r, c, items)) = matrix_value(&at, row.params)? else { return Err(format!("{what}が、行列になりません")) };
        if (r, c) != (n, n) {
            return Err(format!("{what}は {n}×{n} にしてください（今は {r}×{c}）"));
        }
        let m = Matrix::from_items(n, n, &items, row.params).ok_or_else(|| format!("{what}に、値の決まっていない文字があります"))?;
        sound(&m, &what, &row_of)?;
        let last = &shares[t];
        shares.push((0..n).map(|j| (0..n).map(|i| last[i] * m.at(i, j)).sum()).collect());
        exact = match (exact.filter(|_| t < EXACT_STEPS), m.rationals()) {
            (Some(p), Some(q)) => Some((0..n).map(|j| (0..n).fold(Rat::zero(), |s, i| Number::add(&s, &Number::mul(&p[i], &q[i * n + j])))).collect()),
            _ => None,
        };
        moves.push(Table::new(&m, false));
    }
    let names = names(row, n);
    let mut out = Scene::new(format!("分布の移り変わり（{n} 状態、{letter} = 0 〜 {steps}）"));
    let text = match &exact {
        Some(q) => super::tuple(&super::cells(q)),
        None => super::tuple(&super::cells(&shares[steps])),
    };
    out.note(format!("{name}_{steps} = {text}{}", if exact.is_some() { "" } else { "（数値で求めた値）" }));
    let same = moves.windows(2).all(|w| w[0].p == w[1].p);
    out.note(if same { "推移の行列は、見た時刻のどれでも同じです" } else { "推移の行列は、時刻ごとに違います（極限分布があるとは限りません）" });
    let modes: Vec<&str> = shares.iter().take(16).map(|v| names[largest(v)].as_str()).collect();
    out.note(format!("時刻ごとに一番多い状態: {}{}", modes.join(" → "), if shares.len() > 16 { " → …" } else { "" }));
    if row.draw {
        let shown = (steps + 1).min(SHOWN);
        if shown <= steps {
            out.note(format!("図は {letter} = {} までです", shown - 1));
        }
        let board = Lattice { row, n, steps: shown, names: names.clone() };
        board.flows(&mut out, &|t, i, j| shares[t][i] * moves[t].at(i, j), "移る割合");
        board.discs(&mut out, &|t, i| shares[t][i], &|t, i| percent_text(shares[t][i]));
        board.heads(&mut out, &|t| format!("{letter} = {t}"));
        board.zoom(&mut out);
        out.note("丸の濃さと数は、その時刻にその状態にいる割合。帯の太さは、移る割合 p_t(i) P_t(i, j)");
        out.graphs.push(MiniSeries {
            title: "時刻ごとの割合".into(),
            xs: (0..=steps).map(|t| t as f64).collect(),
            series: (0..n).map(|i| Series { name: names[i].clone(), ys: shares.iter().map(|v| v[i]).collect() }).collect(),
            log: [false, false],
            follow: Follow::None,
        });
    }
    crate::expand::mark_def_line(&name, Some(out.kind.clone()));
    Ok(Some(out))
}
