//! どの実数でも値のある式だけでできた等式 $\forall t\in\mathbb R\ (|\cos t|^3)^{2/3}+(|\sin t|^3)^{2/3}=1$ を、恒等式の計算で確かめる。
//!
//! 恒等式の計算（[`crate::exact::vanish`]）の「等しい」は、両辺に値のある所での話。ここで受けるのは、値の無い点の現れない
//! 式（和・積・0 でない数での割り算・整数乗・0 以上と分かる式の正の累乗・sin, cos, exp など）だけなので、∀ の文としても真

use crate::eval::Params;
use crate::exact::vanish::{self, Zero};
use crate::functions::Func;
use crate::parser::{BinOp, Expr, Formula, Rel, SetE};

/// 答えの注
pub(super) const WHY: &str = "どの点でも値のある式なので、両辺の差を計算して 0 になることを確かめました";

/// 0 以上と、形だけで分かるか
fn nonnegative(e: &Expr) -> bool {
    match e {
        Expr::Num(v) => *v >= 0.0,
        Expr::Const(crate::parser::Constant::Pi | crate::parser::Constant::E) => true,
        Expr::Call(Func::Abs | Func::Exp | Func::Sqrt, _) => true,
        Expr::Bin(BinOp::Add | BinOp::Mul | BinOp::Div, a, b) => nonnegative(a) && nonnegative(b),
        Expr::Bin(BinOp::Pow, a, k) => nonnegative(a) || matches!(**k, Expr::Num(k) if k > 0.0 && k % 2.0 == 0.0),
        _ => false,
    }
}

/// どの実数でも、値がただ 1 つの実数に決まる式か
fn total(e: &Expr) -> bool {
    match e {
        Expr::Num(v) => v.is_finite(),
        Expr::Const(crate::parser::Constant::Pi | crate::parser::Constant::E) | Expr::Var(_) => true,
        Expr::Neg(a) => total(a),
        Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => total(a) && total(b),
        Expr::Bin(BinOp::Div, a, b) => total(a) && super::rational(b).is_some_and(|q| !q.is_zero()),
        Expr::Bin(BinOp::Pow, a, k) => {
            let up = super::rational(k).filter(|q| *q > crate::exact::num::Rat::ZERO);
            total(a) && up.is_some_and(|q| q.is_int() || nonnegative(a)) || matches!(**a, Expr::Const(crate::parser::Constant::E)) && total(k)
        }
        Expr::Call(Func::Sqrt, v) => v.iter().all(|a| total(a) && nonnegative(a)),
        Expr::Call(Func::Abs | Func::Sin | Func::Cos | Func::Exp | Func::Atan | Func::Sinh | Func::Cosh | Func::Tanh, v) => v.iter().all(total),
        _ => false,
    }
}

/// ∀ だけの文の、どの等式も恒等式か。決まらなければ false（偽とは言わない）
pub(super) fn equal(f: &Formula, params: &Params) -> bool {
    // 決めた関数 x(t) は、中身に開いてから
    let f = &super::induction::unfolded(f);
    let (mut names, mut body) = (Vec::new(), f);
    while let Formula::Quant { exists: false, var, range, body: b } = body {
        // どの範囲でも、実数の全体で等しければ真
        let real = |s: &SetE| matches!(s, SetE::Numbers('ℝ' | 'ℚ' | 'ℤ' | 'ℕ') | SetE::Interval { .. });
        if !range.as_deref().is_none_or(real) || params.contains_key(var) || crate::expand::current_defs().get(var).is_some() {
            return false;
        }
        names.push(var.clone());
        body = b;
    }
    let same = |a: &Expr, b: &Expr| {
        let gap = Expr::Bin(BinOp::Sub, Box::new(a.clone()), Box::new(b.clone()));
        let mut used = Vec::new();
        gap.collect_vars(&mut used);
        used.iter().all(|n| names.contains(n)) && total(&gap) && vanish::expr_with(&gap, params, &names).is_ok_and(|(t, asm)| matches!(vanish::decide(&t, &asm, &[], params), Zero::Always(false)))
    };
    let all = |f: &Formula| matches!(f, Formula::Chain(c) if !c.rels.is_empty() && c.rels.iter().all(|r| *r == Rel::Eq) && c.exprs.windows(2).all(|w| same(&w[0], &w[1])));
    !names.is_empty() && match body {
        Formula::And(v) => v.iter().all(all),
        f => all(f),
    }
}
