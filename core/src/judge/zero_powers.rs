//! 番号の肩の付いた $0^n$ のある文 $\forall n\in\mathbb N_0\ \sum_{k=0}^n(-1)^k\binom nk=0^n$ を、$0^0=1$ の番号と、残りの番号（$0^n=0$）に分ける。
//!
//! $\forall n\ge a\ P(0^{n-c})\iff P(a)\land\dots\land P(c)\land\forall n>c\ P(0)$（$a\le c$）

use crate::eval::Params;
use crate::parser::{BinOp, Expr, Formula, SetE};

pub(super) const WHY: &str = "0 の 0 乗（= 1）の番号と、ほかの番号（0 の n 乗 = 0）に分けて確かめました";

/// 番号の範囲の、下の端
fn low(range: &SetE) -> Option<i64> {
    match range {
        SetE::Numbers('ℕ') => Some(1),
        SetE::Inter(a, b) => match (&**a, &**b) {
            (SetE::Numbers('ℤ'), SetE::Interval { lo: Expr::Num(v), hi, lo_open, .. }) if hi.infinity_sign() == Some(1) && v.fract() == 0.0 && v.abs() < 1e6 => Some(*v as i64 + i64::from(*lo_open)),
            _ => None,
        },
        _ => None,
    }
}

/// 肩が `n − c` の $0^{n-c}$ の c（ちがう肩がまじれば None）
fn corner(body: &Formula, n: &str) -> Option<i64> {
    let (found, bad) = (std::cell::Cell::new(None::<i64>), std::cell::Cell::new(false));
    let _ = body.rewrite_exprs(&|e| {
        if let Expr::Bin(BinOp::Pow, b, k) = e {
            if matches!(**b, Expr::Num(0.0)) && k.uses_var(n) {
                match super::induction::linear(k, n) {
                    Some((1, c)) if found.get().is_none_or(|f| f == -c) => found.set(Some(-c)),
                    _ => bad.set(true),
                }
            }
        }
        None
    });
    found.get().filter(|_| !bad.get())
}

pub(super) fn split(f: &Formula, _: &Params) -> Option<Formula> {
    // 外側の ∀ は、どの場合にも付ける
    let (mut heads, mut at) = (Vec::new(), f);
    while let Formula::Quant { exists: false, var, range, body } = at {
        heads.push((var.clone(), range.clone()));
        at = body;
    }
    let (k, from, c) = heads.iter().enumerate().find_map(|(k, (v, r))| Some((k, low(r.as_deref()?)?, corner(at, v)?)))?;
    let n = heads[k].0.clone();
    // ほかの文字の範囲に n があれば、代入の形が変わる
    let depends = heads.iter().any(|(_, r)| r.as_ref().is_some_and(|r| {
        let mut v = Vec::new();
        Formula::Set((**r).clone()).collect_vars(&mut v);
        v.contains(&n)
    }));
    if depends || c - from > 8 {
        return None;
    }
    let wrap = |body: Formula, own: Option<SetE>| {
        heads.iter().enumerate().rev().fold(body, |f, (j, (v, r))| {
            let range = if j == k { own.clone().map(Box::new) } else { r.clone() };
            if j == k && own.is_none() { f } else { Formula::Quant { exists: false, var: v.clone(), range, body: Box::new(f) } }
        })
    };
    let mut all: Vec<Formula> = (from..=c).map(|j| wrap(super::fill(at, &n, &if j < 0 { Expr::Neg(Box::new(Expr::Num(-j as f64))) } else { Expr::Num(j as f64) }), None)).collect();
    let rest = at.rewrite_exprs(&|e| matches!(e, Expr::Bin(BinOp::Pow, b, k) if matches!(**b, Expr::Num(0.0)) && k.uses_var(&n)).then_some(Expr::Num(0.0)));
    let start = from.max(c + 1);
    let range = if start == 1 { SetE::Numbers('ℕ') } else { SetE::Inter(Box::new(SetE::Numbers('ℤ')), Box::new(SetE::Interval { lo: Expr::Num(start as f64), hi: Expr::Num(f64::INFINITY), lo_open: false, hi_open: true })) };
    all.push(wrap(rest, Some(range)));
    Some(if all.len() == 1 { all.remove(0) } else { Formula::And(all) })
}
