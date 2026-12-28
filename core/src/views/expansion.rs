//! 行列と流れの展開（⚙「展開して見る」）: 元の式・選んだ 1 項・足した所まで・元との差を、本体の図の同じ場所で切り替える。
//!
//! | 行 | 項 | 中身 |
//! |---|---|---|
//! | 対称行列 $S$ 1 つの関数 $S^3$・$F(S)$・$e^S$ | $a_kS^k$（k = 0, …, n − 1） | [`symmetric`] |
//! | 指数の積 $e^{tA}e^{tB}$（ベクトルを掛けてもよい） | 指数の中身の、t の次数ごと | [`ordered`] |
//! | $\prod_a^b(I+A(s)\,ds)$・$U'=A(t)U$ | 指数の中身の、A の次数ごと | [`ordered`] |
//! | 微分方程式 $y'=f(y)$・連立 | 根のある木 1 本ごと | [`trees`] |
//! | 流れ $F(x,y)=(\dots)$（両端がつながる） | 渦の無い部分・湧き出しの無い部分・一定の流れ | [`flow`] |
//!
//! ⚙ を入れなくても読む行（今までは誤りだったもの。[`row`]）: $U'=A(t)U$・端が文字の $\prod_0^t$・決めていない $f$ の $y''=f'f$（[`trees::claim_row`]）・
//! 表の次数 $\operatorname{rkorder}(A,b)$（[`trees::order_row`]）・関数の名前だけの流れの等式 $F=G+H$（[`flow::names_row`]）・
//! 直交する Q のどれでも成り立つか（[`isotropy`]）・三角形の網（[`mesh`]）
//!
//! ⚙ の鍵: `exp`（入り切り）・`exshow`（`whole`・`term`・`sum`・`rest`）・`exk`（項の番号）・`exform`（`direct` なら直接足す形）・
//! `exlen`（文字のままの時刻の終わり・木の級数の刻み）・`expx`・`expy`・`expz`（動かす点）・`exper`（周期）・`exedge`（縁の条件）・`exmesh`（三角形の網の上で）。
//! 計算の芯は `core/fieldnum/src/expansion.rs`、テストは `core/tests/view_expansion.rs`

mod flow;
mod isotropy;
mod mesh;
mod ordered;
mod symmetric;
mod trees;

pub(crate) use mesh::{incidence, left_over};
pub(crate) use isotropy::declared;
pub(crate) use ordered::claim;
pub use mesh::row as mesh_row;
pub use trees::order_row;
pub(crate) use trees::order_value;

use super::{Row, Shaped};
use crate::exact::term::Term;
use crate::parser::Expr;
use crate::scene::{Layer, Role, Scene, P3};
use fieldnum::expansion::Num;

impl Num for Term {
    fn zero() -> Term {
        Term::zero()
    }
    fn one() -> Term {
        Term::one()
    }
    fn add(&self, o: &Term) -> Term {
        crate::exact::term::add(vec![self.clone(), o.clone()])
    }
    fn mul(&self, o: &Term) -> Term {
        crate::exact::commands::expand(&crate::exact::term::mul(vec![self.clone(), o.clone()]))
    }
    fn over(&self, k: i64) -> Term {
        let part = Term::rat(k.signum(), k.unsigned_abs());
        crate::exact::commands::expand(&crate::exact::term::mul(vec![part, self.clone()]))
    }
}

/// 図に出すもの
#[derive(Debug, Clone, Copy, PartialEq)]
enum Show {
    Whole,
    Term,
    Sum,
    Rest,
}

/// 選ぶ欄の値と、項の番号
#[derive(Debug, Clone, Copy)]
struct Choice {
    show: Show,
    k: usize,
}

impl Choice {
    /// `first`・`last` は項の番号の範囲、`usual` は何も選ばないときの番号
    fn of(row: &Row, first: usize, last: usize, usual: usize) -> Choice {
        let show = match row.settings.text("exshow") {
            Some("whole") => Show::Whole,
            Some("term") => Show::Term,
            Some("rest") => Show::Rest,
            _ => Show::Sum,
        };
        let k = row.settings.number("exk", usual as f64).round().clamp(first as f64, last.max(first) as f64) as usize;
        Choice { show, k }
    }
}

/// 展開した絵と、行が決める名前（定義の行のとき）
struct Made {
    scene: Scene,
    name: Option<String>,
}

pub(super) fn wanted(row: &Row) -> bool {
    row.settings.on("exp", false)
}

/// ⚙ を入れた行の絵を、展開の絵に替える。展開できない行は、今までの絵のまま、わけを注に書く
pub(super) fn attach(row: &Row, feature: &'static str, shaped: Shaped) -> Result<(&'static str, Shaped), String> {
    let found = flow::made(row).transpose().or_else(|| ordered::made(row).transpose()).or_else(|| trees::made(row).transpose()).or_else(|| symmetric::made(row).transpose());
    let made = match found {
        Some(Ok(m)) => m,
        other => {
            let why = other.and_then(Result::err).unwrap_or_else(|| {
                "この行は展開できません（対称行列 S 1 つの関数・指数の積 e^A e^B・U′ = A(t)U・微分方程式 y′ = f(y)・両端のつながった流れ F(x, y) の行で使えます）".into()
            });
            return Ok(with_note(feature, shaped, why));
        }
    };
    if let Some(n) = &made.name {
        crate::expand::mark_def_line(n, Some(made.scene.kind.clone()));
    }
    super::note_sliders(row.source, row.params);
    Ok(("expansion", Shaped::Scene(made.scene)))
}

fn with_note(feature: &'static str, shaped: Shaped, why: String) -> (&'static str, Shaped) {
    let only = || {
        let mut s = Scene::default();
        s.note(why.clone());
        s
    };
    match shaped {
        Shaped::No => ("expansion", Shaped::Over(only())),
        Shaped::Scene(mut s) => {
            s.note(why);
            (feature, Shaped::Scene(s))
        }
        Shaped::Over(mut s) => {
            s.note(why);
            (feature, Shaped::Over(s))
        }
        Shaped::Recast(t, mut s) => {
            s.note(why);
            (feature, Shaped::Recast(t, s))
        }
        Shaped::Rewrite(t) => (feature, Shaped::Recast(t, only())),
        s => (feature, s),
    }
}

/// ⚙ を入れなくても読む行（`SHAPES` から）。印の字が無ければすぐ帰る
pub fn row(row: &Row) -> Result<Shaped, String> {
    let s = row.source;
    // U(2) を使う行は、積の積分に直して、その規則で決める
    if let Some(text) = ordered::spelled(row) {
        let own = Row { source: &text, params: row.params, space: row.space, view: row.view, flat: row.flat, coarse: row.coarse, draw: row.draw, settings: row.settings };
        let shaped = super::product_integral::row(&own)?;
        if !matches!(shaped, Shaped::No) {
            return Ok(shaped);
        }
    }
    if let Some(shaped) = trees::claim_row(row)? {
        return Ok(shaped);
    }
    // 直交すると決めた文字の入った等式 PQ=QP は、数の積と読ませない
    if s.contains('=') {
        if let Some(kind) = isotropy::declared(s, row.params).or_else(|| isotropy::decide(row)) {
            super::note_sliders(s, row.params);
            return Ok(Shaped::Scene(Scene::new(kind)));
        }
    }
    if let Some(text) = flow::names_row(row) {
        if let Some(kind) = flow::everywhere(&text, row.params) {
            super::note_sliders(s, row.params);
            let mut told = Scene::new(kind);
            told.note("関数の名前だけの等式なので、どの点でも等しいかを答えます");
            return Ok(Shaped::Scene(told));
        }
        return Ok(Shaped::Rewrite(text));
    }
    match ordered::unopened(row)? {
        Some(m) => {
            super::note_sliders(s, row.params);
            if let Some(n) = &m.name {
                crate::expand::mark_def_line(n, Some(m.scene.kind.clone()));
            }
            Ok(Shaped::Scene(m.scene))
        }
        None => Ok(Shaped::No),
    }
}

// ---------------------------------------------------------------------------
// どの展開でも使うもの
// ---------------------------------------------------------------------------

/// 桁の数と符号の幅をそろえた数（スライダーで値が変わっても、文の長さが変わらない）
fn padded(v: f64) -> String {
    if !v.is_finite() {
        return "値なし".into();
    }
    if v.abs() >= 1e5 {
        return sized(v);
    }
    let v = (v * 1e4).round() / 1e4 + 0.0;
    format!("{}{:.4}", if v < 0.0 { '−' } else { '\u{2007}' }, v.abs())
}

/// 文の中に書く数（前の空白と、終わりの 0 を付けない）
fn plain(v: f64) -> String {
    let t = padded(v);
    let t = t.trim_start_matches('\u{2007}');
    if t.contains('.') && !t.contains('×') { t.trim_end_matches('0').trim_end_matches('.').to_string() } else { t.to_string() }
}

/// 大きさを見る数 $1.23\times10^{-4}$
fn sized(v: f64) -> String {
    if v == 0.0 {
        return "0".into();
    }
    if !v.is_finite() {
        return "値なし".into();
    }
    let e = v.abs().log10().floor() as i32;
    let m = v / 10f64.powi(e);
    let up: String = e.to_string().chars().map(|c| if c == '-' { '⁻' } else { UP[c as usize - 48] }).collect();
    format!("{}×10{up}", format!("{m:.2}").replace('-', "−"))
}

const UP: [char; 10] = ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'];

fn below(k: usize) -> String {
    k.to_string().chars().map(|c| ['₀', '₁', '₂', '₃', '₄', '₅', '₆', '₇', '₈', '₉'][c as usize - 48]).collect()
}

fn above(k: usize) -> String {
    k.to_string().chars().map(|c| UP[c as usize - 48]).collect()
}

/// 行列の文 `[a, b; c, d]`
fn grid(n: usize, m: &[f64]) -> String {
    format!("[{}]", m.chunks(n).map(|r| r.iter().map(|v| padded(*v)).collect::<Vec<_>>().join(", ")).collect::<Vec<_>>().join("; "))
}

fn vector(v: &[f64]) -> String {
    if let [one] = v {
        return plain(*one);
    }
    format!("({})", v.iter().map(|v| padded(*v)).collect::<Vec<_>>().join(", "))
}

fn minus(a: &[f64], b: &[f64]) -> Vec<f64> {
    a.iter().zip(b).map(|(x, y)| x - y).collect()
}

/// $Mp$
fn image(n: usize, m: &[f64], p: &[f64]) -> Vec<f64> {
    (0..n).map(|i| (0..n).map(|j| m[i * n + j] * p[j]).sum()).collect()
}

/// 行の全体が 1 つの式（関係・区切りの無い行）なら、読んだ式
fn single(row: &Row) -> Option<Expr> {
    if row.source.contains(['=', '<', '>', '≤', '≥', '∈', '≠', '∼', '⦃', '≺', '≻', '≼', '≽', '⇒', '⇔', '∀', '∃']) {
        return None;
    }
    crate::parser::parse_with(row.source, &crate::expand::names()).ok()
}

/// 式を展開した正方行列: 次数と、成分の式
fn square(e: &Expr, row: &Row) -> Option<(usize, Vec<Expr>)> {
    let (r, c, items) = crate::expand::isolated(|| crate::expand::matrix_value(e, row.params)).ok()??;
    (r == c && r > 1).then_some((r, items))
}

/// 成分に残った、スライダーでない文字
fn free_letters(items: &[Expr], row: &Row) -> Vec<String> {
    let mut all = Vec::new();
    items.iter().for_each(|e| e.collect_vars(&mut all));
    all.retain(|v| !row.params.contains_key(v));
    all
}

fn line(s: &mut Scene, role: Role, tone: u8, name: &str, points: &[P3]) -> usize {
    s.line(Layer::new(role, points).tone(tone).named(name))
}

fn dot(s: &mut Scene, role: Role, tone: u8, name: &str, at: P3) -> usize {
    s.point(Layer::new(role, &[at]).tone(tone).named(name))
}
