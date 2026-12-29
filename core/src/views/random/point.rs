//! 続いた値の量が 1 つの値に決まる条件 $E[Y\mid X=1]$・$P(Y\le\frac12\mid X=\frac14)$・$\operatorname{Var}(Y\mid X=1)$。
//!
//! $P(X=1)=0$ なので割り算では決まらない。教科書のとおり、条件つきの密度 $f_{Y\mid X}(y\mid1)$ での値、つまり値ごとの平均 $E[Y\mid X]$ の
//! $X=1$ での値とする（[`super::moments`] の式に、値を入れる）。そこで密度が 0 なら決まらない

use std::cell::Cell;

use super::expect::{atoms_of, parts_of, How};
use super::*;

thread_local! {
    /// この道で値を出したか（値だけの行の種類の文に使う）
    static USED: Cell<bool> = const { Cell::new(false) };
}

pub(super) fn reset() {
    USED.set(false);
}

pub(super) fn used() -> bool {
    USED.get()
}

/// 条件が、続いた値の量 1 つの等式 $L=c$ だけなら、量とその値（決めた同時分布の成分は、$L-c$ と 0 のまま）
fn split(cond: &Expr, params: &Params) -> Option<(Expr, f64)> {
    let events = events_of(cond)?;
    let [(a, false), (Expr::Neg(b), false)] = events.as_slice() else { return None };
    if **b != *a {
        return None;
    }
    if given::involved(a) {
        return Some((a.clone(), 0.0));
    }
    let (rest, terms) = parts_of(a, params)?;
    if terms.iter().all(|t| atoms_of(&t.0).is_some()) {
        return None;
    }
    if let [(node, d)] = terms.as_slice() {
        let at = -rest / d;
        let v = density::of_node(node, &num(at), params).and_then(|e| constant(&e, params));
        // 密度が 0 の値（範囲の外）は、起こらない条件
        return (v != Some(0.0)).then(|| (node.clone(), at));
    }
    Some((a.clone(), 0.0))
}

/// $E[g\mid Y=c]$（`spread` なら分散）の値。この形の条件でない・求められないなら `None`
pub(super) fn value(g: &Expr, cond: &Expr, spread: bool, params: &Params) -> Option<(f64, How)> {
    if !free_vars(g, params).is_empty() || !free_vars(cond, params).is_empty() {
        return None;
    }
    let (y, at) = split(cond, params)?;
    let (e, how) = if given::involved(&y) || given::involved(g) {
        // 自分で決めた同時密度は、値を入れた断面の積分の比
        let mean = |g: &Expr| given::given_value(g, std::slice::from_ref(&y), &[num(at)], params);
        let (m, how) = mean(g)?;
        if !spread {
            (m, how)
        } else {
            let (q, _) = mean(&bin(BinOp::Pow, g.clone(), num(2.0)))?;
            (sub(q, bin(BinOp::Pow, m, num(2.0))), how)
        }
    } else {
        let (e, how) = moments::both(g, &[y], spread, params)?;
        (e.substitute(&|v: &str| (v == moments::given_var_name(0)).then(|| num(at))), how)
    };
    let v = constant(&e, params).filter(|v| v.is_finite())?;
    USED.set(true);
    crate::expand::add_note("続いた値の量がちょうど 1 つの値になる条件は、条件つきの密度で計算します");
    Some((v, how))
}
