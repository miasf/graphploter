//! 対数の和と差だけの不等式・等式 $\ln\frac{x+y}2\ge\frac{\ln x+\ln y}2$ を、対数の無い文に。
//!
//! 両辺の差が $\sum c_j\ln u_j$（$c_j$ は分数）で、条件の下でどの $u_j$ も正なら、分母を払って
//! $\prod_{c_j>0}u_j^{c_j}\ \text{rel}\ \prod_{c_j<0}u_j^{-c_j}$ と同じ文になる（対数は増加するので、向きは変わらない）

use crate::eval::Params;
use crate::exact::num::Rat;
use crate::functions::Func;
use crate::parser::{BinOp, Chain, Expr, Formula, Rel};

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

fn has_log(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    let _ = e.rewrite(&|x| {
        found.set(found.get() || matches!(x, Expr::Call(Func::Ln, _)));
        None
    });
    found.get()
}

/// $k\cdot e$ を、対数の分数倍の和に。0 のほかの項があれば None
fn parts(e: &Expr, k: &Rat, out: &mut Vec<(Rat, Expr)>) -> Option<()> {
    match e {
        Expr::Num(n) if *n == 0.0 => Some(()),
        Expr::Neg(a) => parts(a, &-k.clone(), out),
        Expr::Bin(BinOp::Add, a, b) => {
            parts(a, k, out)?;
            parts(b, k, out)
        }
        Expr::Bin(BinOp::Sub, a, b) => {
            parts(a, k, out)?;
            parts(b, &-k.clone(), out)
        }
        Expr::Bin(BinOp::Mul, a, b) => match (super::rational(a), super::rational(b)) {
            (Some(q), _) => parts(b, &(k.clone() * q), out),
            (_, Some(q)) => parts(a, &(k.clone() * q), out),
            _ => None,
        },
        Expr::Bin(BinOp::Div, a, b) => {
            let q = super::rational(b).filter(|q| *q != Rat::ZERO)?;
            parts(a, &(k.clone() / q), out)
        }
        Expr::Call(Func::Ln, v) if v.len() == 1 && !has_log(&v[0]) => {
            out.push((k.clone(), v[0].clone()));
            Some(())
        }
        _ => None,
    }
}

/// 対数の無い、同じ真偽の文
pub(super) fn cleared(f: &Formula, params: &Params) -> Option<Formula> {
    let mut at = f;
    let mut letters = 0;
    loop {
        match at {
            Formula::Quant { exists: false, body, .. } => {
                letters += 1;
                at = body;
            }
            Formula::Implies(_, b) => at = b,
            _ => break,
        }
    }
    let Formula::Chain(Chain { exprs, rels, .. }) = at else { return None };
    let ([l, r], [rel]) = (&exprs[..], &rels[..]) else { return None };
    if letters < 2 || !(has_log(l) || has_log(r)) {
        return None;
    }
    let mut all = Vec::new();
    parts(l, &Rat::ONE, &mut all)?;
    parts(r, &-Rat::ONE, &mut all)?;
    // 分母を払う（小さい指数だけ）
    let scale = (1..=12i64).find(|m| all.iter().all(|(c, _)| (c.clone() * Rat::from(*m)).is_int()))?;
    let side = |up: bool| -> Option<Expr> {
        let mut out: Option<Expr> = None;
        for (c, u) in &all {
            let k = (c.clone() * Rat::from(scale)).to_f64().value();
            if k == 0.0 || (k > 0.0) != up {
                continue;
            }
            if k.abs() > 12.0 {
                return None;
            }
            let p = if k.abs() == 1.0 { u.clone() } else { bin(BinOp::Pow, u.clone(), Expr::Num(k.abs())) };
            out = Some(match out {
                Some(q) => bin(BinOp::Mul, q, p),
                None => p,
            });
        }
        Some(out.unwrap_or(Expr::Num(1.0)))
    };
    let chain = |a: Expr, rel: Rel, b: Expr| Formula::Chain(Chain { exprs: vec![a, b], rels: vec![rel], pos: vec![0; 2] });
    let new = chain(side(true)?, *rel, side(false)?);
    let sure = all.iter().all(|(_, u)| super::holds(&super::with_core(f, &chain(u.clone(), Rel::Gt, Expr::Num(0.0))), params) == Some(true));
    sure.then(|| super::with_core(f, &new))
}
