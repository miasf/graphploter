//! 収束の種類を見比べる表（文書 28 の 2.7a・RL7）。$f_n\to f$ の行の ⚙「収束の種類を見比べる」で出す。
//!
//! 番号 $n$ を並べて $\sup\lvert f_n-f\rvert$・$\mu(\{\lvert f_n-f\rvert>\varepsilon\})$・$\lVert f_n-f\rVert_p$ の 3 つの数を表にし、
//! 各点・一様・a.e.・測度・$L^p$ の収束を「する／しない／数値では決められません」で言う。
//!
//! - 3 つの数は、番号ごとに今ある計算（[`reach_over`]・[`Ask::level`]・[`norms::norm`]）で。標本ではないので、幅 $\frac1n$ の細いこぶも落とさない
//! - 各点・a.e. は、点ごとに番号の組 $[2^k,2^{k+1})$ の**全部の番号**での最大を見る。番号を飛ばすと、すべるこぶ（何度でも戻ってくる）を見落とす
//! - 行き先は [`decide`] の 1 つの決まりで。ゆっくりすぎて決まらないもの（$\frac1{\ln n}$）は「数値では決められません」
//!
//! ⚙: `modes`（見比べる）・`modeseps`（$\varepsilon$）・`modesp`（$p$）

use super::super::draw::axis;
use super::super::exprs::{self, num, sub, var};
use super::super::mass::Measure;
use super::super::sets::{Sets, UNKNOWN};
use super::super::short;
use super::{almost, norms, slices, Ask};
use crate::eval::Program;
use crate::expand::Expander;
use crate::functions::Func;
use crate::parser::{Expr, Rel, SetE};
use crate::scene::{Follow, Frames, Layer, MiniSeries, Part, Role, Scene, Series, Target, Track, P3};
use crate::timing::{note_unfinished, resume, save, Resumed};
use crate::views::choice::reach::reach_over;
use crate::views::riemann::form::number_tex;
use crate::views::{Row, Shaped};

/// 番号の代わりの文字（利用者が書けない名前）
pub(in crate::views) const INDEX: &str = "#modes";
/// 3 つの数を調べる番号（2 のべきだけだと、2 のべきで組になる列の一部しか見えない）
const NUMBERS: [f64; 19] = [1.0, 2.0, 5.0, 10.0, 20.0, 50.0, 100.0, 200.0, 500.0, 1e3, 2e3, 5e3, 1e4, 2e4, 5e4, 1e5, 2e5, 5e5, 1e6];
/// 表に書く番号の数（初めから。残りは行き先の判定にだけ使う）
const SHOWN: usize = 10;
/// 大きさを測る境目 ε の既定（画面の MeasureSettings.svelte と同じ数に）
const EPS: f64 = 0.1;
/// 点ごとに全部の番号を見る組の数（$2^{11}$ まで）と、組の中の 4 つの番号だけを見る組
const FULL: u32 = 11;
const FAR: u32 = 20;
/// 見る点の数
const SEEN: usize = 256;
/// ▶ の番号
const PLAYED: [u32; 19] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 20, 30, 50];

/// ⚙「収束の種類を見比べる」が入っているか
pub(super) fn on(row: &Row) -> bool {
    row.settings.on("modes", false)
}

/// 0 に近づくか
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Says {
    Yes,
    No,
    Unknown,
}

impl Says {
    fn text(self) -> &'static str {
        match self {
            Says::Yes => "する",
            Says::No => "しない",
            Says::Unknown => UNKNOWN,
        }
    }
}

/// 番号 `ns` での 0 以上の値 `v` が、0 に近づくか
pub(super) fn decide(ns: &[f64], v: &[f64]) -> Says {
    let n = v.len();
    if n < 6 {
        return Says::Unknown;
    }
    // 大きくなりすぎて計算できなくなった
    if let Some(k) = v.iter().position(|g| g.is_nan()) {
        return if k >= 2 && v[k - 1] > 1e6 && (v[k - 1] > v[k - 2] || v[k - 1].is_infinite()) { Says::No } else { Says::Unknown };
    }
    let top = |w: &[f64]| w.iter().copied().fold(0.0, f64::max);
    let (before, last) = (&v[n - 6..n - 3], &v[n - 3..]);
    if top(before).max(top(last)) <= 1e-9 {
        return Says::Yes;
    }
    // 減っていかない（いちばん終わりでも大きい）
    if top(last) > 1e-6 && top(last) >= 0.999 * top(before) && v[n - 1] >= 0.5 * top(last) {
        return Says::No;
    }
    // n^{-0.1} より速く減って、もう小さい（1/ln n は、この速さに届かない）
    let weighed = |from: usize, to: usize| (from..to).map(|k| v[k] * ns[k].powf(0.1)).fold(0.0, f64::max);
    if weighed(n - 3, n) <= 0.9 * weighed(n - 6, n - 3) && top(last) <= (0.05 * top(v)).max(1e-2) {
        return Says::Yes;
    }
    Says::Unknown
}

/// 関数の列と行き先（$x$ の式。列は番号 [`INDEX`] も）
pub(in crate::views) struct Run {
    pub(in crate::views) f: Expr,
    pub(in crate::views) goal: Expr,
    on: SetE,
    /// 範囲を書かなかった（表示範囲で調べた）
    bare: bool,
}

impl Run {
    /// 列の名前の文 `text`（定義の式に開く）か番号の文字 `n` の式 `f` と、行き先
    pub(super) fn written(text: &str, f: Option<&Expr>, n: &str, goal: &Expr, on: &SetE) -> Option<Run> {
        let f = body_of(text).or_else(|| f.map(|e| exprs::put(e, n, &var(INDEX))))?;
        Some(Run { f, goal: goal.clone(), on: on.clone(), bare: false })
    }

    /// 番号 n での差 $f_n-f$ の頼み
    fn at(&self, x: &mut Expander, n: f64) -> Result<Ask, String> {
        Ask::of(x, &sub(exprs::put(&self.f, INDEX, &num(n)), self.goal.clone()), "x", &self.on, Measure::lebesgue())
    }

    /// 式の計算で決まる、収束の真偽と理由
    pub(super) fn by_formula(&self, uniform: bool, params: &crate::eval::Params) -> Option<(bool, String)> {
        let SetE::Interval { lo, hi, .. } = &self.on else { return None };
        let number = |e: &Expr| crate::expand::isolated(|| crate::expand::expand(e, params)).ok().and_then(|e| crate::views::measure::number(&e, params)).filter(|v| v.is_finite());
        // 一様収束は、終わりの無い範囲 ℝ・[0,∞) でも、差の上限の極限を式で求める
        let end = |e: &Expr| e.infinity_sign().filter(|_| uniform).map(|s| f64::from(s) * f64::INFINITY).or_else(|| number(e));
        let span = [end(lo)?, end(hi)?];
        crate::claim::convergence_by_formula(&exprs::put(&self.f, INDEX, &var("n")), &self.goal, "x", span, uniform, params)
    }

    /// 範囲の端のほかの、どの点でも近づくと分かるか
    pub(super) fn inside(&self, span: [f64; 2], params: &crate::eval::Params) -> bool {
        crate::claim::inside_convergence(&exprs::put(&self.f, INDEX, &var("n")), &self.goal, "x", span, params)
    }

    /// 番号と x の計算
    fn program(&self, x: &mut Expander) -> Result<Program, String> {
        let d = almost(x, &sub(self.f.clone(), self.goal.clone()), 1)?;
        let d = x.scalar(&d)?;
        let p = Program::compile_with(&d, &[INDEX, "x"], x.params).map_err(|_| format!("{UNKNOWN}（f_n を、n の式で決めてください）"))?;
        crate::expand::note_params(p.used_params());
        Ok(p)
    }
}

/// 点ごとの行き先
struct Points {
    xs: Vec<f64>,
    says: Vec<Says>,
    /// むらの無い点の数（残りは端と、切りのよい点）
    generic: usize,
}

/// 点 `xs` ごとに、番号の組の最大を見る
fn pointwise(p: &Program, xs: &[f64], full: u32) -> Vec<Says> {
    let mut tops: Vec<Vec<f64>> = vec![Vec::new(); xs.len()];
    let mut v = vec![0.0; xs.len()];
    for k in 0..=FAR {
        let (a, b) = (1u32 << k, 2u32 << k);
        // 遠くの組は、散らした 4 つの番号だけ
        let ns: Vec<u32> = if k <= full { (a..b).collect() } else { [0.0, 0.236, 0.618, 0.854].iter().map(|t| a + (f64::from(b - a) * t) as u32).collect() };
        let mut top = vec![0.0f64; xs.len()];
        for n in ns {
            p.eval_batch_real(&[&vec![f64::from(n); xs.len()], xs], &mut v);
            top.iter_mut().zip(&v).for_each(|(t, v)| *t = if t.is_nan() || v.is_nan() { f64::NAN } else { t.max(v.abs()) });
        }
        tops.iter_mut().zip(top).for_each(|(l, t)| l.push(t));
    }
    let ns: Vec<f64> = (0..=FAR).map(|k| 2f64.powi(k as i32)).collect();
    let near = full as usize + 1;
    let mut clash = Vec::new();
    let mut out: Vec<Says> = tops
        .iter()
        .enumerate()
        .map(|(j, g)| {
            let (all, close) = (decide(&ns, g), decide(&ns[..near], &g[..near]));
            // 全部の番号を見た所では減っていかないのに、飛ばして見た所では 0: 何度も戻ってくるか、まだ減り始めていないか
            if close == Says::No && all == Says::Yes {
                clash.push(j);
            }
            if close == Says::No { Says::No } else { all }
        })
        .collect();
    // 減り始めていない点は、限られた所（1/n の幅の中など）にしか無い
    if 20 * clash.len() <= xs.len() {
        clash.into_iter().for_each(|j| out[j] = Says::Yes);
    } else if 2 * clash.len() < xs.len() {
        clash.into_iter().for_each(|j| out[j] = Says::Unknown);
    }
    out
}

/// 見る点: 範囲（終わりが無ければ、表示範囲との共通部分）の、むらの無い点と、端・短い小数の点
fn places(row: &Row, on: &SetE) -> Result<Points, String> {
    let sets = Sets::new(row.params);
    let whole = sets.line(on).ok_or_else(|| sets.unknown(on))?;
    let wide = row.view[1] - row.view[0];
    let spans: Vec<(f64, f64)> = whole
        .irrational
        .spans
        .iter()
        .map(|s| (if s.lo.is_finite() { s.lo } else { row.view[0].min(s.hi - wide) }, if s.hi.is_finite() { s.hi } else { row.view[1].max(s.lo + wide) }))
        .filter(|s| s.1 > s.0)
        .collect();
    let total: f64 = spans.iter().map(|s| s.1 - s.0).sum();
    if total == 0.0 {
        return Err("範囲の長さが 0 なので、収束の種類を見比べられません".into());
    }
    let mut xs = Vec::new();
    for (a, b) in &spans {
        let m = ((SEEN as f64 * (b - a) / total).ceil() as usize).max(8);
        xs.extend((0..m).map(|k| a + (b - a) * (k as f64 + 0.414_213_562) / m as f64));
    }
    let generic = xs.len();
    for (a, b) in &spans {
        let step = (b - a) / 8.0;
        let inside = |v: &f64| whole.irrational.contains(*v) || whole.rational.contains(*v) || whole.whole.contains(*v);
        xs.extend((0..=8).map(|k| a + step * f64::from(k)).filter(inside));
    }
    Ok(Points { xs, says: Vec::new(), generic })
}

/// 番号を飛ばさずに見ると、ほとんどの点で何度も戻ってくる列か（`f_n → f a.e.` の行の確かめ。`almost.rs` から）。
/// `f` は列の名前か式の文。近づかない点の 1 つを返す
pub(super) fn returns(row: &Row, x: &mut Expander, f: &str, goal: &Expr, xs: &[f64]) -> Option<f64> {
    let f = match body_of(f) {
        Some(e) => e,
        None => exprs::put(&crate::parser::parse_with(f, &crate::expand::names()).ok()?, "n", &var(INDEX)),
    };
    let run = Run { f, goal: goal.clone(), on: SetE::Numbers('ℝ'), bare: false };
    let p = run.program(x).ok()?;
    let few: Vec<f64> = xs.iter().step_by(xs.len().div_ceil(if row.coarse { 32 } else { 128 })).copied().collect();
    let says = pointwise(&p, &few, FULL);
    if says.iter().filter(|s| **s == Says::No).count() < 3 {
        return None;
    }
    says.iter().position(|s| *s == Says::No).map(|k| few[k])
}

/// 関数の列の名前 $f_n$・$f_n(x)$ の、定義の行 `f_(n)(x)=…` の右辺（番号を [`INDEX`]、引数を x にしたもの）。右辺が自分を使う行・
/// ほかの形なら `None`。（値の道は、番号に整数を入れてから計算するので、番号の文字の式にならない）
fn body_of(text: &str) -> Option<Expr> {
    // 名前_(番号)(引数) か 名前_(番号)
    fn head(text: &str) -> Option<(String, String, Option<String>)> {
        let t: String = text.chars().filter(|c| !c.is_whitespace()).collect();
        let (name, rest) = t.split_once("_(")?;
        let (index, rest) = rest.split_once(')')?;
        let arg = match rest {
            "" => None,
            r => Some(r.strip_prefix('(')?.strip_suffix(')')?.to_string()),
        };
        let word = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_alphabetic() || c == '{' || c == '}');
        (word(name) && word(index) && arg.as_deref().is_none_or(word)).then(|| (name.to_string(), index.to_string(), arg))
    }
    let (name, _, arg) = head(text)?;
    if arg.is_some_and(|a| a != "x") {
        return None;
    }
    let defs = crate::expand::current_defs();
    for line in defs.views.lines() {
        let Some((left, right)) = line.split_once('=') else { continue };
        let Some((own, n, Some(v))) = head(left) else { continue };
        if own != name || right.contains(&format!("{name}_")) {
            continue;
        }
        let e = crate::parser::parse_with(right.trim(), &crate::expand::names()).ok()?;
        crate::expand::note_used(&crate::views::unwritten(&name));
        return Some(exprs::put(&exprs::put(&e, &v, &var("x")), &n, &var(INDEX)));
    }
    None
}

/// 行の読み: 列・行き先・範囲（ε と N の絵 `neighborhood/uniform.rs` も使う）
pub(in crate::views) fn read(row: &Row, x: &mut Expander) -> Result<Option<Run>, String> {
    let Some(inner) = ["@tends(", "@unif("].iter().find_map(|h| row.source.strip_prefix(h)).and_then(|t| t.strip_suffix(')')) else { return Ok(None) };
    let Some(args) = crate::views::split_outside(inner, ',') else { return Ok(None) };
    let bare = |t: &str| t.trim().strip_prefix('(').and_then(|t| t.strip_suffix(')')).unwrap_or(t.trim()).to_string();
    let [from, to, rest @ ..] = args.as_slice() else { return Ok(None) };
    let names = crate::expand::names();
    let claimed = super::almost::split(&bare(&to.text));
    let (goal, on) = match (&claimed, rest) {
        (Some(c), []) => (c.text.clone(), super::almost::place(&c.on)?),
        (None, []) => (bare(&to.text), SetE::closed(num(row.view[0]), num(row.view[1]))),
        (None, [v, a, b]) if v.text == "x" => {
            let end = |t: &str| crate::parser::parse_with(t, &names).map_err(|e| e.to_string());
            (bare(&to.text), SetE::closed(end(&a.text)?, end(&b.text)?))
        }
        _ => return Ok(None),
    };
    // 行き先に言葉が残っていれば、0 を掛けた積などとして計算しない
    if goal.chars().any(|c| matches!(c, 'ぁ'..='ヿ' | '一'..='鿿')) {
        return Err(format!("{UNKNOWN}（行き先「{goal}」の言葉を読めません）"));
    }
    let parsed = |t: &str| crate::parser::parse_with(t, &names).map_err(|e| e.to_string());
    let left = bare(&from.text);
    let f = match body_of(&left) {
        Some(e) => e,
        None => match parsed(&left)? {
            // 前の番号から決める列（漸化式）などは、番号の式にならない
            Expr::Index { name, .. } => return if claimed.is_some() { Err(format!("{UNKNOWN}（{0} を、{0}_n(x) = … と番号 n の式で決めてください）", crate::views::written(&name))) } else { Ok(None) },
            e => exprs::put(&e, "n", &var(INDEX)),
        },
    };
    // 番号だけの列（数列の極限）は、関数の列ではない
    if claimed.is_none() && crate::expand::isolated(|| x.scalar(&f)).is_ok_and(|e| !e.uses_var("x")) {
        return Ok(None);
    }
    let goal = Ask::of(x, &parsed(&goal)?, "x", &on, Measure::lebesgue())?;
    if goal.dim != 1 {
        return Err("収束の種類は、1 変数の関数だけ見比べられます".into());
    }
    Ok(Some(Run { f, goal: goal.f, on: goal.on, bare: claimed.is_none() && rest.is_empty() }))
}

/// 番号 1 つでの数: sup・ε を超える所の大きさ・ノルム・ε/100 を超える所の大きさ
type Numbers = [f64; 4];

///
/// `p` が無ければ sup だけ（一様収束の主張）
fn numbers(x: &mut Expander, run: &Run, n: f64, eps: f64, p: Option<f64>) -> Result<Numbers, String> {
    let q = run.at(x, n)?;
    let mut quiet = |f: &mut dyn FnMut(&mut Expander) -> Result<f64, String>| crate::expand::isolated(|| f(x)).unwrap_or(f64::NAN);
    let over = |x: &mut Expander, e: f64| Ok(super::layers::level(x, &q, Rel::Gt, &num(e))?.value + super::layers::level(x, &q, Rel::Lt, &num(-e))?.value);
    // 計算できない値（あふれ）を 0 にしない（f64::max は NaN を捨てる）
    let sup = quiet(&mut |x| {
        let hi = reach_over(x, &Expr::Call(Func::Abs, vec![q.f.clone()]), "x", &q.on)?.hi;
        Ok(if hi.is_nan() { hi } else { hi.max(0.0) })
    });
    let Some(p) = p else { return Ok([sup, f64::NAN, f64::NAN, f64::NAN]) };
    let size = quiet(&mut |x| over(x, eps));
    let fine = quiet(&mut |x| over(x, 0.01 * eps));
    let norm = quiet(&mut |x| Ok(norms::norm(x, &q, &num(p))?.value));
    Ok([sup, size, norm, fine])
}

/// 収束の種類の行（⚙ が切ってあれば、⚙ の項目を出すための空の絵だけを重ねる）。ほかの行は `None`
pub(in crate::views::measure) fn row(row: &Row) -> Option<Result<Shaped, String>> {
    let text = row.source;
    if !text.starts_with("@tends(") && !text.starts_with("@unif(") || text.contains('⇔') {
        return None;
    }
    let defs = crate::expand::current_defs();
    let mut x = Expander::new(&defs, row.params);
    let almost = super::almost::marked(text);
    // 番号つきの関数の名前で書いた主張 f_n(x) → 0・f_n ⇉ 0 は、今までの道が読めないので、ここで答える
    let named = !almost && text.split(',').next().is_some_and(|l| l.contains("_("));
    if !on(row) {
        // a.e. の行は、自分の絵がある
        if almost {
            return None;
        }
        return match crate::expand::isolated(|| read(row, &mut x)) {
            Ok(Some(_)) if !named => Some(Ok(Shaped::Over(Scene::default()))),
            Ok(Some(run)) => Some(crate::expand::without_param("n", || claim(row, &mut x, &run)).map(Shaped::Scene)),
            _ => None,
        };
    }
    let run = match read(row, &mut x) {
        Ok(Some(r)) => r,
        Ok(None) => return None,
        Err(e) => return Some(Err(e)),
    };
    Some(crate::expand::without_param("n", || compare(row, &mut x, &run)).map(|s| if almost || named { Shaped::Scene(s) } else { Shaped::Over(s) }))
}

/// 番号つきの関数の名前で書いた主張の真偽（一様収束・各点の収束）
fn claim(row: &Row, x: &mut Expander, run: &Run) -> Result<Scene, String> {
    if !row.draw {
        return Ok(Scene::new("収束の主張"));
    }
    if run.bare {
        // 真偽は範囲で変わる（x/n は、ℝ 全体では一様に近づかない）
        crate::expand::add_note(&format!("範囲を書いていないので、表示範囲 [{}, {}] で調べた。実数全体なら「ℝ で一様」のように書く", short(row.view[0]), short(row.view[1])));
    }
    let uniform = row.source.starts_with("@unif(");
    if let Some((t, why)) = run.by_formula(uniform, row.params) {
        return Ok(Scene::new(format!("{}: {why}", if t { "成り立つ（真）" } else { "成り立たない（偽）" })));
    }
    // 場合分け・大きい数のある列は、調べた番号の先で変わるかもしれない
    let steady = crate::claim::steady_sequence(&run.f);
    if uniform {
        let (found, done) = gathered(row, x, run, EPS, None)?;
        if !done {
            // 時間で区切った途中。続きは次の描画で
            return Ok(Scene::new("一様収束を調べています"));
        }
        let sup: Vec<f64> = found.iter().map(|v| v[0]).collect();
        return match decide(&NUMBERS, &sup) {
            Says::Yes => Ok(Scene::new("調べた番号では成り立つ: sup|f_n − f| が 0 に近づいて見えます（数値判定。真か偽かは決められません）")),
            Says::No if !steady => Err(format!("{UNKNOWN}（sup|f_n − f| の極限）")),
            Says::No => Ok(Scene::new(format!("成り立たない（偽）: sup|f_n − f| が 0 に近づきません（n = {} で {}。数値判定）", short(NUMBERS[found.len() - 1]), short(sup[sup.len() - 1])))),
            Says::Unknown => Err(format!("{UNKNOWN}（sup|f_n − f| の極限）")),
        };
    }
    let prog = run.program(x)?;
    let at = places(row, &run.on)?;
    let says = pointwise(&prog, &at.xs, if row.coarse { FULL - 2 } else { FULL });
    if let Some(k) = says.iter().position(|s| *s == Says::No).filter(|_| steady) {
        return Ok(Scene::new(format!("成り立たない（偽）: x = {} で近づきません（数値判定）", short(at.xs[k]))));
    }
    if let Some(k) = says.iter().position(|s| *s != Says::Yes) {
        return Err(format!("{UNKNOWN}（x = {} で近づくかどうか）", short(at.xs[k])));
    }
    Ok(Scene::new(format!("調べた点では成り立つ: 範囲の {} 点で近づいて見えます（数値判定。真か偽かは決められません）", at.xs.len())))
}

/// 番号ごとの数（時間で区切って続きから）と、最後まで済んだか
fn gathered(row: &Row, x: &mut Expander, run: &Run, eps: f64, p: Option<f64>) -> Result<(Vec<Numbers>, bool), String> {
    let key = crate::timing::digest(&[&"modes", &run.f, &run.goal, &run.on, &eps.to_bits(), &p.map(f64::to_bits), row.params, &crate::expand::current_defs()]);
    let (mut found, go) = match resume::<Vec<Numbers>>(&key) {
        Resumed::Done(v) | Resumed::Paused(v) => (v, false),
        Resumed::Continue(v) => (v.unwrap_or_default(), true),
    };
    let job = crate::timing::job();
    while go && found.len() < NUMBERS.len() {
        found.push(numbers(x, run, NUMBERS[found.len()], eps, p)?);
        if job.out_of_time() {
            break;
        }
    }
    let done = found.len() == NUMBERS.len();
    if !done {
        note_unfinished(&format!("番号 {} まで", short(NUMBERS[found.len().max(1) - 1])));
    }
    save(&key, found.clone(), done);
    Ok((found, done))
}

fn compare(row: &Row, x: &mut Expander, run: &Run) -> Result<Scene, String> {
    let mut out = Scene::new("収束の種類の表");
    if !row.draw {
        return Ok(out);
    }
    let eps = Some(row.settings.number("modeseps", EPS)).filter(|v| *v > 0.0).unwrap_or(EPS);
    let p = Some(row.settings.number("modesp", 1.0)).filter(|v| *v >= 1.0).unwrap_or(1.0);
    let (found, done) = gathered(row, x, run, eps, Some(p))?;
    let column = |k: usize| -> Vec<f64> { found.iter().map(|v| v[k]).collect() };
    let far = |k: usize| if done { decide(&NUMBERS, &column(k)) } else { Says::Unknown };
    let mut uniform = far(0);
    let mut measure = match (far(1), far(3)) {
        (Says::No, _) | (_, Says::No) => Says::No,
        (Says::Yes, Says::Yes) => Says::Yes,
        _ => Says::Unknown,
    };
    let mut norm = far(2);
    // 点ごと
    let prog = run.program(x)?;
    let mut at = places(row, &run.on)?;
    at.says = pointwise(&prog, &at.xs, if row.coarse { FULL - 2 } else { FULL });
    let first = |s: Says, from: usize, to: usize| at.says[from..to].iter().position(|w| *w == s).map(|k| at.xs[from + k]);
    let (many, all) = (at.generic, at.xs.len());
    let count = |s: Says| at.says[..many].iter().filter(|w| **w == s).count();
    let mut each = if first(Says::No, 0, all).is_some() { Says::No } else if first(Says::Unknown, 0, all).is_some() { Says::Unknown } else { Says::Yes };
    let mut almost = if count(Says::No) >= 3 { Says::No } else if count(Says::No) + count(Says::Unknown) > 0 { Says::Unknown } else { Says::Yes };
    // 食い違う答え（一様なら各点・測度、各点なら a.e.、L^p なら測度）は、どちらも言わない
    if uniform == Says::Yes && each == Says::No {
        (uniform, each) = (Says::Unknown, Says::Unknown);
    }
    if each == Says::Yes && almost == Says::No {
        (each, almost) = (Says::Unknown, Says::Unknown);
    }
    if measure == Says::No && (norm == Says::Yes || uniform == Says::Yes) {
        measure = Says::Unknown;
        if norm == Says::Yes { norm = Says::Unknown } else { uniform = Says::Unknown }
    }
    let power = short(p);
    let modes = [("各点", each), ("一様", uniform), ("a.e.（ほとんど至る所）", almost), ("測度", measure)];
    let mut told: Vec<String> = modes.iter().map(|(n, s)| format!("{n}: {}", s.text())).collect();
    told.push(format!("L^{power}: {}", norm.text()));
    out.kind = "収束の種類の表（数値判定）".into();
    out.note(told.join("、"));
    if let (Says::No, Some(v)) = (each, first(Says::No, 0, many).filter(|_| almost == Says::No).or(first(Says::No, many, all)).or(first(Says::No, 0, all))) {
        out.note(if almost == Says::No {
            format!("近づかない点が、長さのある所に広がっています（たとえば x = {}）", short(v))
        } else {
            format!("近づかない点は x = {} など、長さ 0 の集合だけです", short(v))
        });
    }
    table(&found, eps, &power, &mut out);
    out.note(format!("数は n = {} まで、点は {} 個で確かめました", short(NUMBERS[found.len().max(1) - 1]), at.xs.len()));
    let positive = |v: f64| if v > 0.0 && v.is_finite() { v } else { f64::NAN };
    let names = ["sup|f_n − f|".to_string(), format!("{} を超える長さ", short(eps)), format!("L^{power} ノルム")];
    let series: Vec<Series> = names.into_iter().enumerate().map(|(k, name)| Series { name, ys: column(k).into_iter().map(positive).collect() }).collect();
    if series.iter().any(|s| s.ys.iter().filter(|v| v.is_finite()).count() > 1) {
        out.graphs.push(MiniSeries { title: "番号 n を大きくしたときの 3 つの数".into(), xs: NUMBERS[..found.len()].to_vec(), series, log: [true, true], follow: Follow::None });
    }
    picture(row, x, run, &prog, eps, &mut out);
    Ok(out)
}

/// 3 つの数の表（数式の 1 行）
fn table(found: &[Numbers], eps: f64, p: &str, out: &mut Scene) {
    let cell = |v: f64| if v.is_nan() { "?".to_string() } else { let (t, sure) = number_tex(v); if sure { t } else { tidy(&t) } };
    let lines: Vec<String> = NUMBERS.iter().zip(found).take(SHOWN).map(|(n, v)| format!("{}&{}&{}&{}", short(*n), cell(v[0]), cell(v[1]), cell(v[2]))).collect();
    let (eps, _) = number_tex(eps);
    out.note(format!(
        "$\\begin{{array}}{{r|rrr}}n&\\sup\\left|f_n-f\\right|&\\mu\\left(\\left|f_n-f\\right|>{eps}\\right)&\\left\\|f_n-f\\right\\|_{{{p}}}\\\\{}\\end{{array}}$",
        lines.join("\\\\ ")
    ));
}

/// 「3.25×10⁻⁵」を数式に
fn tidy(t: &str) -> String {
    let Some((a, b)) = t.split_once("×10") else { return t.to_string() };
    let digits: String = b.chars().map(|c| "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().position(|d| d == c).map_or('-', |k| char::from(b'0' + k as u8))).collect();
    format!("{a}\\cdot10^{{{digits}}}")
}

/// 列の曲線（▶ で番号を進める）と、行き先のまわりの幅 ε の帯の線
fn picture(row: &Row, x: &mut Expander, run: &Run, p: &Program, eps: f64, out: &mut Scene) {
    let line = axis(row);
    let Ok(goal) = almost(x, &run.goal, 1).and_then(|e| x.scalar(&e)) else { return };
    let within = SetE::Inter(Box::new(SetE::closed(num(line.lo), num(line.hi))), Box::new(run.on.clone()));
    let Some(set) = Sets::new(row.params).line(&within) else { return };
    let spans: Vec<(f64, f64)> = set.irrational.spans.iter().map(|s| (s.lo, s.hi)).filter(|s| s.1 > s.0).collect();
    let wide = line.hi - line.lo;
    let grids: Vec<Vec<f64>> = spans
        .iter()
        .map(|(a, b)| {
            let m = ((1200.0 * (b - a) / wide).ceil() as usize).max(2);
            (0..=m).map(|k| a + (b - a) * (k as f64).clamp(1e-6, m as f64 - 1e-6) / m as f64).collect()
        })
        .collect();
    let goals: Vec<Vec<f64>> = grids.iter().map(|xs| exprs::values(&goal, "x", xs, row.params).unwrap_or_else(|| vec![f64::NAN; xs.len()])).collect();
    let (mut points, mut shown): (Vec<P3>, Vec<f64>) = (Vec::new(), Vec::new());
    for n in PLAYED {
        let from = points.len();
        for (xs, g) in grids.iter().zip(&goals) {
            let mut v = vec![f64::NAN; xs.len()];
            p.eval_batch_real(&[&vec![f64::from(n); xs.len()], xs], &mut v);
            v.iter_mut().zip(g).for_each(|(v, g)| *v += g);
            points.extend(slices::trace(&line, xs, &v));
        }
        shown.extend([from as f64, (points.len() - from) as f64]);
    }
    if points.is_empty() {
        return;
    }
    for (d, role) in [(0.0, Role::Aux), (eps, Role::Faint), (-eps, Role::Faint)] {
        let all: Vec<P3> = grids.iter().zip(&goals).flat_map(|(xs, g)| slices::trace(&line, xs, &g.iter().map(|v| v + d).collect::<Vec<_>>())).collect();
        out.line(Layer::new(role, &all).tone(1).named(if d == 0.0 { "極限 f" } else { "" }));
    }
    let k = out.line(Layer::new(Role::Main, &points).named("f_n"));
    out.frames = Some(Frames {
        name: "n".into(),
        times: PLAYED.iter().map(|n| f64::from(*n)).collect(),
        at: 0,
        tracks: vec![Track { target: Target::Lines(k), part: Part::Shown, data: shown }],
        texts: PLAYED.iter().map(|n| format!("n = {n}")).collect(),
    });
}

#[cfg(test)]
mod tests {
    use super::{decide, Says, NUMBERS};

    #[test]
    fn slow_sequences_are_not_guessed() {
        let of = |f: &dyn Fn(f64) -> f64| decide(&NUMBERS, &NUMBERS.map(f));
        assert_eq!(of(&|n| 1.0 / n), Says::Yes);
        assert_eq!(of(&|n| n.powf(-0.5)), Says::Yes);
        assert_eq!(of(&|n| 0.5f64.powf(n)), Says::Yes);
        assert_eq!(of(&|_| 1.0), Says::No);
        assert_eq!(of(&|n| 1.0 - 0.5 / n), Says::No);
        assert_eq!(of(&|n| n), Says::No);
        assert_eq!(of(&|n| 1.0 / (n + 1.0).ln()), Says::Unknown);
        assert_eq!(of(&|n| n.powf(-0.01)), Says::Unknown);
    }
}
