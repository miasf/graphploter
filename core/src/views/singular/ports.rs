//! 特異点の計算（多項式の厳密な計算と、行の元の文）を、ほかの見せ方の行（`views/complex_zeros.rs`）が使う口

use super::germ::Cx;
use super::zeros::{self, Zeros};
use super::*;

/// 書き直した後の行 `source` の、元の文と、一覧の行
pub(crate) fn written_row(source: &str) -> Option<(String, Vec<String>)> {
    MEMORY.with(|m| { let m = m.borrow(); Some((m.rows.iter().find(|(r, _)| r == source)?.1.clone(), m.lines.clone())) })
}

/// 集合 $\{(z,w)\in\mathbb C^n\mid\dots\}$ の行（名前を付けていてもよい）の、文字と条件の文
pub(crate) fn complex_set(given: &str) -> Option<(Vec<String>, String)> {
    set_parts(head_of(given).1).filter(|s| s.1).map(|s| (s.0, bare(&s.2).to_string()))
}

pub(crate) fn gaps(row: &Row, text: &str) -> Option<Vec<Expr>> {
    gaps_of(row, text)
}

pub(crate) fn with_values(e: &Expr, vars: &[String], params: &Params) -> Option<MPoly> {
    words::with_values(e, vars, params)
}

/// 「左 − 右」が球面の式なら、その半径（正でなければ中が None）
pub(crate) fn sphere(e: &Expr, vars: &[String; 2], params: &Params) -> Option<Option<f64>> {
    link::radius(e, vars, params)
}

pub(crate) fn decimal(v: f64) -> String {
    words::decimal(v)
}

pub(crate) fn plain(p: &MPoly, names: &[String]) -> String {
    words::plain(p, names)
}

pub(crate) fn squarefree(p: &MPoly) -> Option<MPoly> {
    zeros::squarefree(p)
}

/// 約分した分数（分子, 分母）
pub(crate) fn reduced(a: &MPoly, b: &MPoly) -> Option<(MPoly, MPoly)> {
    let g = zeros::common(a, b)?;
    Some((zeros::divided(a, &g)?, zeros::divided(b, &g)?))
}

/// 1 点（文字ごとの実部と虚部）
pub(crate) type Spot = Vec<(f64, f64)>;

/// 多項式の連立の、複素数の解の全部と、その文（空なら空の文。無限個なら、点は並べずに式の文）。厳密に全部を求められなければ None
pub(crate) fn common_points(sys: &[MPoly], names: &[String]) -> Option<(Vec<Spot>, String)> {
    match zeros::zeros(sys, names.len(), false) {
        Zeros::Many(eqs, _) => Some((Vec::new(), format!("無限個: {} の全部", eqs.iter().map(|p| format!("{} = 0", words::plain(p, names))).collect::<Vec<_>>().join(", ")))),
        Zeros::Points(p) => Some((p.iter().map(|q| q.iter().map(Cx::approx).collect()).collect(), listed(&p))),
        _ => None,
    }
}
