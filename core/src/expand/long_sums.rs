//! 項の多い有限の和 $\sum_{k=1}^{10^9}k^3$ の値を、1 項ずつ足さずに、閉じた形（[`crate::exact`] の道）から出す。
//!
//! 足した値が正確な整数でないときは、丸めた値の印を付ける。印が無いと、主張の判定が丸めた和を正確な数とみなして、
//! $\sum_{k=0}^{10^6}2^{-k}=2-2^{-10^6}$ の左を「ちょうど 2」と読み、偽と答えた。

use super::{mark_rounded, note_param, Expander};
use crate::parser::Expr;

/// 倍精度で、整数が 1 つずつ書ける大きさ $2^{53}$
const SAFE: f64 = 9_007_199_254_740_992.0;
/// これより短い和は、今までどおり足す
const LONG: u64 = 10_000;

/// 足した・掛けた項が、どれも整数で、桁が落ちていないか
#[derive(Clone)]
pub(super) struct Whole {
    all: bool,
    sum: f64,
    product: f64,
}

impl Default for Whole {
    fn default() -> Self {
        Whole { all: true, sum: 0.0, product: 1.0 }
    }
}

impl Whole {
    pub(super) fn add(&mut self, v: f64) {
        self.all &= v.fract() == 0.0;
        self.sum += v.abs();
        self.product *= v.abs().max(1.0);
    }

    /// 丸めた値なら、印を付ける
    pub(super) fn mark(&self, sum: bool) {
        if !self.all || if sum { self.sum } else { self.product } >= SAFE {
            mark_rounded();
        }
    }
}

impl Expander<'_> {
    /// $\sum_{k=a}^b$（`sum` でなければ $\prod$）`body` の値を、厳密値の道の閉じた形で。数にならない・閉じた形が無いなら None
    pub(super) fn closed_total(&mut self, sum: bool, var: &str, (a, b): (i64, i64), body: &Expr) -> Option<f64> {
        if b.abs_diff(a) < LONG || [a, b].iter().any(|v| v.unsigned_abs() >= 1 << 53) {
            return None;
        }
        let e = Expr::Binder { op: if sum { "sum" } else { "prod" }.into(), var: var.to_string(), args: vec![Expr::Num(a as f64), Expr::Num(b as f64)], body: Box::new(body.clone()) };
        let t = crate::exact::term_of(&e, self.params).filter(|t| t.is_number())?;
        let (re, im) = crate::exact::ball::value(&t, 80).ok()?.to_f64();
        if im != 0.0 || re.is_nan() {
            return None;
        }
        // $\sum_{k=1}^{20000}k2^k$ は f64 に収まらない（$2^{20000}$ と同じに ∞ と計算し、主張の判定は式のまま比べる）
        let mut names = Vec::new();
        body.collect_vars(&mut names);
        names.iter().filter(|n| *n != var && self.params.contains_key(*n)).for_each(|n| note_param(n));
        if re.fract() != 0.0 || re.abs() >= SAFE || t.as_rat().is_none_or(|q| !q.is_int()) {
            mark_rounded();
        }
        Some(re)
    }
}
