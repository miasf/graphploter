//! 平方根の数の複素数と、有理数の係数の多項式の計算を、代数の行（`crate::varieties`）が使う口

use super::{words, zeros};
use crate::exact::mpoly::MPoly;

pub(crate) use super::germ::Cx;

/// 1 変数の式（低い次数から）の、違う根の全部。平方根の数で書けなければ None
pub(crate) fn all_roots(c: &[Cx]) -> Option<Vec<Cx>> {
    zeros::all_roots(c)
}

pub(crate) fn squarefree(p: &MPoly) -> Option<MPoly> {
    zeros::squarefree(p)
}

pub(crate) fn divided(a: &MPoly, b: &MPoly) -> Option<MPoly> {
    zeros::divided(a, b)
}

/// 最大公約数
pub(crate) fn common(a: &MPoly, b: &MPoly) -> Option<MPoly> {
    zeros::common(a, b)
}

pub(crate) fn tidy(p: &MPoly) -> MPoly {
    zeros::tidy(p)
}

/// 連立の共通の零点の全部（複素数まで。有限個で、平方根の数で書けるとき）
pub(crate) fn finite_points(sys: &[MPoly], n: usize) -> Option<Vec<Vec<Cx>>> {
    match zeros::zeros(sys, n, false) {
        zeros::Zeros::Points(p) => Some(p),
        _ => None,
    }
}

/// 数の文
pub(crate) fn number(c: &Cx) -> String {
    words::number(c)
}

pub(crate) fn point(p: &[Cx]) -> String {
    words::point(p)
}

#[cfg(test)]
pub(crate) fn polynomial(text: &str, names: &[String]) -> Option<MPoly> {
    words::polynomial(text, names)
}
