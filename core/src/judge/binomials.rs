//! 二項係数・順列の数・階乗の、どの番号でもの等式 $\forall n,k\in\mathbb N\ (k\le n\Rightarrow\binom{n+1}k=\binom nk+\binom n{k-1})$ を、階乗に直して。
//!
//! $\binom ab=\frac{\Gamma(a+1)}{\Gamma(b+1)\Gamma(a-b+1)}$ が言えるのは $0\le b\le a$ のときなので、条件からそれが出ることを
//! 整数の 1 次の文として確かめ、分母が 0 にならないことも確かめる。どれか 1 つでも言えなければ、この道では何も言わない

use crate::eval::Params;
use crate::functions::Func;
use crate::parser::{BinOp, Chain, Expr, Formula, Rel};
use std::cell::{Cell, RefCell};

/// 0 でないと確かめる分母。数の 0 以上の整数の指数のほかの累乗・和・場合分けなどがあれば None
fn divisors(e: &Expr) -> Option<Vec<Expr>> {
    let (out, fine) = (RefCell::new(Vec::new()), Cell::new(true));
    let _ = e.rewrite(&|x| {
        match x {
            Expr::Num(_) | Expr::Const(_) | Expr::Var(_) | Expr::Neg(_) | Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, ..) => {}
            Expr::Bin(BinOp::Div, _, d) => out.borrow_mut().push((**d).clone()),
            Expr::Bin(BinOp::Pow, _, k) if matches!(**k, Expr::Num(k) if k >= 0.0 && k.fract() == 0.0) => {}
            Expr::Call(Func::NCr | Func::NPr | Func::Gamma, _) => {}
            _ => fine.set(false),
        }
        None
    });
    fine.get().then(|| out.into_inner())
}

pub(super) fn shown(f: &Formula, params: &Params) -> bool {
    let (mut letters, mut at) = (Vec::new(), f);
    loop {
        match at {
            Formula::Quant { exists: false, var, range: Some(r), body } if super::integers_only(r) && !letters.contains(var) => {
                letters.push(var.clone());
                at = body;
            }
            Formula::Implies(_, b) => at = b,
            _ => break,
        }
    }
    let Formula::Chain(Chain { exprs, rels, .. }) = at else { return false };
    if letters.is_empty() || rels.iter().any(|r| *r != Rel::Eq) || !exprs.iter().any(crate::discrete::counting::counts) {
        return false;
    }
    let sides: Vec<Expr> = exprs.iter().map(super::induction::opened).collect();
    let Some(under) = sides.iter().map(divisors).collect::<Option<Vec<_>>>() else { return false };
    let compared = |e: Expr, rel: Rel| Formula::Chain(Chain { exprs: vec![e, Expr::Num(0.0)], rels: vec![rel], pos: vec![0; 2] });
    // 下の数が決まった 0 以上の整数の C(a, j) は a の多項式なので、a ≥ 0 だけでよい（a < j なら、どちらの決め方でも 0）
    let fixed = |e: &Expr| {
        let tops = RefCell::new(Vec::new());
        let rest = e.rewrite(&|x| match x {
            Expr::Call(Func::NCr, v) if matches!(v.as_slice(), [_, Expr::Num(j)] if *j >= 0.0 && j.fract() == 0.0) => {
                tops.borrow_mut().push(v[0].clone());
                Some(Expr::Num(1.0))
            }
            _ => None,
        });
        tops.into_inner().into_iter().chain(crate::discrete::counting::needs(&rest)).collect::<Vec<_>>()
    };
    let mut needs: Vec<Formula> = sides.iter().flat_map(fixed).map(|e| compared(e, Rel::Ge)).collect();
    needs.extend(under.into_iter().flatten().map(|d| Formula::Not(Box::new(compared(d, Rel::Eq)))));
    sides.windows(2).all(|p| crate::discrete::counting::proved(&p[0], &p[1], &letters, params))
        && needs.into_iter().all(|need| {
            let need = super::with_core(f, &need);
            super::holds(&need, params) == Some(true) || super::presburger::decide(&need, params).is_some_and(|d| d.0)
        })
}
