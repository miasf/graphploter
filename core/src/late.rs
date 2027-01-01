//! 今までの段がどれも真偽を決められなかった行だけに掛ける、証明と注の段。
//!
//! [`crate::equation::compile_with`] の終わりで呼ぶ。ほかの段の答えがある行（真・偽・値）には何もしないので、横取りが起きない:
//!
//! - 誤り・「決められません」・「調べた範囲では成り立つ」の行: [`PROOFS`] を順に試し、どれかが真偽を示せたら、その答え
//! - 図になる行で、真偽の注が無いもの: 図は変えずに、注を足す（[`figures`]）
//!
//! | ファイル | 受ける形 |
//! |---|---|
//! | [`series`] | べき級数で決めた関数の微分方程式 $xJ''+J'+xJ=0$ と、中心での値 $J(0)=1$（係数を比べる） |
//! | [`theorems`] | 和・積分・上限の公式で値の式に直せる等式（$\sum\frac{\mu(k)}{k^s}=\frac1{\zeta(s)}$・$\int_0^\infty g(\lfloor x\rfloor)dx=\sum g(n)$ など） |
//! | [`bounds`] | 名前のある不等式（対数の和の不等式・2 進の桁数・減っていく波の積分） |
//! | [`letters`] | 書いていない「どの値でも」を補う等式・$\{1,2,3\}$ を動く $\pi$・決めていない関数の値 |
//! | [`fields`] | 勾配の場のポテンシャルの有無・曲面の第一基本量・曲線の上の積分 |
//! | [`partial`] | 添字で書いた偏微分方程式 $u_t+uu_x+u_{xxx}=0$（時間がかかるので、先に [`early`] で） |
//! | [`readings`] | もう 1 つの読み（波括弧・実数の根・ヘッセ行列・積分方程式に入れる・作用素を開く・$x^x=1$） |
//! | [`steps`] | 漸化式の数列の単調さ |

use crate::equation::{Plot, Space};
use crate::eval::Params;
use crate::parser::{Expr, Formula};
use std::cell::{Cell, RefCell};

mod bounds;
mod fields;
mod figures;
mod letters;
mod partial;
mod readings;
mod series;
mod steps;
mod theorems;

/// 示せた真偽
pub(crate) struct Found {
    pub truth: bool,
    /// 何を使ったか・反例
    pub why: String,
}

impl Found {
    fn yes(why: impl Into<String>) -> Option<Found> {
        Some(Found { truth: true, why: why.into() })
    }
    fn no(why: impl Into<String>) -> Option<Found> {
        Some(Found { truth: false, why: why.into() })
    }
}

/// 調べる行
pub(crate) struct Ask<'a> {
    pub source: &'a str,
    /// 文として読めたとき（前の段が答えの番号 `@derived(0)` に替えた行は、書いたままの文）
    pub formula: Option<&'a Formula>,
    pub params: &'a Params,
}

type Proof = fn(&Ask) -> Option<Found>;

/// 今までの段が決められなかった行に、順に試す
const PROOFS: &[Proof] = &[series::equation, readings::hessian, readings::braces, readings::real_root, readings::substituted, readings::unit_power, fields::potential, fields::along, letters::bound_constant, letters::norms, letters::function_values, letters::unsaid, bounds::bits, bounds::gibbs, bounds::decaying_wave, bounds::halves, steps::monotone, letters::antiderivative, letters::closed_sums, theorems::rewritten];
/// 今までの段が長くかかる形。自分の形だと確かめられた行だけを読む
const EARLY: &[Proof] = &[series::equation, partial::refuted, steps::with_division, bounds::bits, bounds::gibbs];

/// 読んでいる行: 一覧の行・書いたままの文・書き直した後の文
struct Given {
    src: String,
    row: String,
    read: String,
}

thread_local! {
    static INSIDE: Cell<bool> = const { Cell::new(false) };
    static GIVEN: RefCell<Option<Given>> = const { RefCell::new(None) };
}

/// 一覧を入れた後に、書いたままの文を覚える（[`crate::generic::install`]）
pub(crate) fn remember(src: &str, row: Option<String>, read: Option<&String>) {
    if INSIDE.with(Cell::get) {
        return;
    }
    GIVEN.with(|g| *g.borrow_mut() = row.zip(read).map(|(row, read)| Given { src: src.into(), row, read: read.clone() }));
}

/// 式の一覧の行（書いたまま）
fn lines() -> Vec<String> {
    GIVEN.with(|g| g.borrow().as_ref().map_or_else(Vec::new, |g| g.src.lines().map(String::from).collect()))
}

/// 読んでいる行より上の行。一覧に自分の行が入っていれば、その手前まで（前の段が文を書き直していても、書いたままの文で見分ける）
fn above() -> Vec<String> {
    GIVEN.with(|g| g.borrow().as_ref().map_or_else(Vec::new, |g| g.src.lines().take_while(|l| l.trim() != g.row.trim()).map(String::from).collect()))
}

/// 書いたままの行
fn written(source: &str) -> Option<String> {
    GIVEN.with(|g| g.borrow().as_ref().filter(|g| g.read == source).map(|g| g.row.clone()))
}

/// 読んでいる行の、書いたままの文・その上の行・一覧の全部（[`crate::counterexamples`]）
pub(crate) fn given(source: &str) -> Option<(String, Vec<String>, String)> {
    written(source).map(|row| (row, above(), lines().join("\n")))
}

fn inside<T>(f: impl FnOnce() -> T) -> T {
    INSIDE.with(|i| i.set(true));
    let out = f();
    INSIDE.with(|i| i.set(false));
    out
}

fn tried(source: &str, params: &Params, proofs: &[Proof]) -> Option<Result<Plot, String>> {
    let (found, ..) = crate::expand::recorded(|| {
        crate::expand::isolated(|| {
            inside(|| {
                let own = if source.starts_with("@derived(") { written(source)? } else { source.to_string() };
                let source = own.as_str();
                let formula = crate::parser::parse_formula(source, &crate::expand::names()).ok();
                let ask = Ask { source, formula: formula.as_ref(), params };
                let found = proofs.iter().find_map(|p| p(&ask))?;
                let used = formula.as_ref().map_or_else(Vec::new, |f| crate::expand::reached_by(f, params));
                Some((found, used))
            })
        })
    });
    let (found, used) = found?;
    let kept: Vec<String> = crate::expand::notes().into_iter().filter(|n| n.contains("読みました") || n.contains("と読んだ")).collect();
    crate::expand::clear_notes();
    kept.iter().for_each(|n| crate::expand::add_note(n));
    let out = crate::judge::report(crate::judge::Answer::Known(found.truth, Vec::new()), &used, params);
    match found.why.strip_prefix("反例: ") {
        // ほかの段の偽の文と同じ書き方に
        Some(_) if !found.truth => crate::expand::set_kind(format!("{}。{}", crate::expand::kind_label().unwrap_or_default(), found.why)),
        _ if !found.why.is_empty() => crate::expand::add_note(&found.why),
        _ => {}
    }
    out
}

/// 決めていない関数に掛けた作用素の行を、値の等式の文に（[`readings::operators_opened`]）
pub(crate) fn operators_opened(src: &str, row: &str, params: &Params) -> Option<String> {
    readings::operators_opened(src, row, params)
}

/// ほかの段より先に答える行
pub(crate) fn early(source: &str, params: &Params) -> Option<Result<Plot, String>> {
    if INSIDE.with(Cell::get) {
        return None;
    }
    // J(0)=1 の形の短い行
    if source.contains("(0)") && source.len() < 60 && !source.contains(['@', '∈', '⇒', '⇔']) && crate::expand::names().iter().any(|n| series::defined(n).is_some()) {
        return tried(source, params, &[series::at_zero]);
    }
    // 積分方程式で決めた u の 2 つ目の行 u(x)=1: u を開くと、自分に戻り続ける
    if readings::solution_row(source) {
        return tried(source, params, &[readings::substituted]);
    }
    if !source.contains("@forall") {
        return None;
    }
    tried(source, params, EARLY)
}

/// 種類の文が、真偽を決められなかったものか
fn open(kind: &str) -> bool {
    ["決められません", "調べた ", "見えている範囲では成り立つ", "H の方程式"].iter().any(|w| kind.contains(w))
}

pub(crate) fn settled(mut read: Result<Plot, String>, source: &str, params: &Params, _space: &Space) -> Result<Plot, String> {
    if INSIDE.with(Cell::get) {
        return read;
    }
    let kind = read.as_ref().ok().map(|p| crate::expand::kind_label().or_else(crate::expand::def_line_label).unwrap_or_else(|| p.kind_label()));
    if kind.as_deref().is_none_or(open) {
        if !source.contains(['=', '<', '>', '≤', '≥', '⇒', '⇔']) && !source.contains("@mapexists") && !source.starts_with("@derived(") {
            return read;
        }
        return tried(source, params, PROOFS).unwrap_or(read);
    }
    if let (Ok(plot), Some(kind)) = (&read, &kind) {
        let already = crate::expand::notes();
        let note = crate::expand::recorded(|| crate::expand::isolated(|| inside(|| figures::note(source, plot, kind, &already, params)))).0;
        if let Some(n) = note {
            crate::expand::add_note(&n);
            // 正確に比べた行に、前の段の「証明ではありません」を残さない
            if let Ok(Plot::Scene(s)) = &mut read {
                s.notes.retain(|n| !n.contains("証明ではありません"));
            }
        }
    }
    read
}

// ---------------------------------------------------------------------------
// 共通の道具
// ---------------------------------------------------------------------------

/// 式の中の、どこかで
fn any(e: &Expr, f: &dyn Fn(&Expr) -> bool) -> bool {
    let hit = Cell::new(false);
    let _ = e.rewrite(&|x| {
        hit.set(hit.get() || f(x));
        None
    });
    hit.get()
}

/// 外側の ∀ を外した中身と、文字・範囲の並び
fn unwrapped(f: &Formula) -> (Vec<(&str, Option<&crate::parser::SetE>)>, &Formula) {
    let (mut names, mut g) = (Vec::new(), f);
    while let Formula::Quant { exists: false, var, range, body } = g {
        names.push((var.as_str(), range.as_deref()));
        g = body;
    }
    (names, g)
}

/// 2 辺の等式
fn sides(f: &Formula) -> Option<(&Expr, &Expr)> {
    let Formula::Chain(c) = f else { return None };
    let ([l, r], [crate::parser::Rel::Eq]) = (c.exprs.as_slice(), c.rels.as_slice()) else { return None };
    Some((l, r))
}

/// 関係 1 つの文
fn chain(l: Expr, rel: crate::parser::Rel, r: Expr) -> Formula {
    Formula::Chain(crate::parser::Chain { exprs: vec![l, r], rels: vec![rel], pos: vec![0; 2] })
}

/// 文字に数を入れた式の、実数の値
fn value_at(e: &Expr, at: &[(&str, f64)], params: &Params) -> Option<f64> {
    let names: Vec<&str> = at.iter().map(|a| a.0).collect();
    // 積分・決めた関数のある式は、数を入れてから展開する
    let p = crate::eval::Program::compile_with(e, &names, params).ok().or_else(|| {
        let filled = e.substitute(&|v: &str| at.iter().find(|x| x.0 == v).map(|x| Expr::Num(x.1)));
        crate::eval::Program::compile_with(&crate::expand::expand(&filled, params).ok()?, &names, params).ok()
    })?;
    let columns: Vec<[f64; 1]> = at.iter().map(|a| [a.1]).collect();
    let point: Vec<&[f64]> = columns.iter().map(|c| c.as_slice()).collect();
    let mut out = [num_complex::Complex64::new(0.0, 0.0)];
    p.eval_batch(&point, &mut out);
    (out[0].re.is_finite() && out[0].im.abs() <= 1e-9 * (1.0 + out[0].re.abs())).then_some(out[0].re)
}

/// 整数の数の式
fn integer(e: &Expr) -> Option<i64> {
    match e {
        Expr::Num(v) if v.fract() == 0.0 && v.abs() < 1e9 => Some(*v as i64),
        Expr::Neg(a) => integer(a).map(|v| -v),
        _ => None,
    }
}

/// 式に使う文字のうち、値の決まっていないもの
fn free(e: &Expr, params: &Params) -> Vec<String> {
    let mut v = Vec::new();
    e.collect_vars(&mut v);
    v.retain(|n| !params.contains_key(n) && !crate::expand::is_defined(n));
    v
}
