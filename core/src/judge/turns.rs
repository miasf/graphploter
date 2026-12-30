//! 円周を等分した点の和 $\sum_{k=0}^{n-1}e^{2\pi ik/n}=0$（$n\ge2$）を、どの番号でも。
//!
//! $\sum_ke^{i(\alpha+\pi wk)}$ は公比 $e^{i\pi w}$ の等比の和なので、公比が 1 でなく、項の個数だけ回した角 $\pi w\cdot(\text{個数})$ が
//! $2\pi$ の整数倍なら 0。公比が 1 でないことは $0<w<2$（か $-2<w<0$）を条件の下で確かめて言う。
//! $\cos(\alpha+\pi wk)$・$\sin(\alpha+\pi wk)$ の和は、その実部と虚部

use crate::eval::Params;
use crate::exact::num::Rat;
use crate::functions::Func;
use crate::parser::{BinOp, Chain, Constant, Expr, Formula, Rel};
use std::cell::Cell;

const PI: &str = "#p";
const IMAGINARY: &str = "#i";

fn chain(a: Expr, rel: Rel, b: Expr) -> Formula {
    Formula::Chain(Chain { exprs: vec![a, b], rels: vec![rel], pos: vec![0; 2] })
}

/// 項が $C\,e^{i(\alpha+\pi wk)}$・$C\cos(\alpha+\pi wk)$・$C\sin(\alpha+\pi wk)$（C・α・w に k は無い）なら、その $w$
fn swing(body: &Expr, k: &str, letters: &[String], params: &Params) -> Option<Expr> {
    let of = |u: &Expr, turned: bool| -> Option<Expr> {
        let named = u.rewrite(&|x| match x {
            Expr::Const(Constant::I) => Some(Expr::Var(IMAGINARY.into())),
            Expr::Const(Constant::Pi) => Some(Expr::Var(PI.into())),
            _ => None,
        });
        let names: Vec<String> = letters.iter().cloned().chain([k, PI, IMAGINARY].map(String::from)).collect();
        let same = |a: &Expr, b: &Expr| crate::discrete::letters::proved(a, b, &names, &[], params);
        // k・π（と i）を 1 にした傾きが w。元の傾きは π w（と i の積）のはず
        let slope = crate::diff::diff(&named, k).ok()?;
        let w = slope.substitute(&|v| [k, PI, IMAGINARY].contains(&v).then_some(Expr::Num(1.0)));
        let unit = if turned { crate::diff::mul(Expr::Var(PI.into()), Expr::Var(IMAGINARY.into())) } else { Expr::Var(PI.into()) };
        same(&slope, &crate::diff::mul(unit, w.clone())).then_some(w)
    };
    match body {
        Expr::Neg(a) => swing(a, k, letters, params),
        Expr::Bin(BinOp::Mul, a, b) if !a.uses_var(k) => swing(b, k, letters, params),
        Expr::Bin(BinOp::Mul | BinOp::Div, a, b) if !b.uses_var(k) => swing(a, k, letters, params),
        Expr::Call(Func::Exp, u) => of(&u[0], true),
        Expr::Call(Func::Cos | Func::Sin, u) => of(&u[0], false),
        _ => None,
    }
}

/// 整数の文字の 1 次式で、係数が全部偶数か（値がいつも偶数）
fn even(w: &Expr, letters: &[String], params: &Params) -> bool {
    let go = || -> Option<bool> {
        let at = |more: Option<usize>| {
            super::rational(&w.substitute(&|v| letters.iter().position(|l| l == v).map(|j| Expr::Num((2 * j + 5 + usize::from(more == Some(j))) as f64))))
        };
        let base = at(None)?;
        let (mut rest, mut line) = (base.clone(), Expr::Num(0.0));
        let mut fine = true;
        let two = |c: &Rat| (c.clone() / Rat::from(2i64)).is_int();
        for (j, l) in letters.iter().enumerate() {
            let c = at(Some(j))? - base.clone();
            fine &= two(&c);
            rest = rest - c.clone() * Rat::from((2 * j + 5) as i64);
            line = crate::diff::add(line, crate::diff::mul(Expr::Num(c.to_f64().value()), Expr::Var(l.clone())));
        }
        fine &= two(&rest);
        line = crate::diff::add(line, Expr::Num(rest.to_f64().value()));
        Some(fine && crate::discrete::letters::proved(w, &line, letters, &[], params))
    };
    go() == Some(true)
}

/// 1 回り以上そろった和を 0 に替えた文。替えるものが無ければ None
pub(super) fn closed(f: &Formula, params: &Params) -> Option<Formula> {
    let (mut letters, mut at) = (Vec::new(), f);
    loop {
        match at {
            Formula::Quant { exists: false, var, range: Some(r), body } if super::integers_only(r) => {
                letters.push(var.clone());
                at = body;
            }
            Formula::Implies(_, b) => at = b,
            _ => break,
        }
    }
    let Formula::Chain(Chain { exprs, rels, pos }) = at else { return None };
    if letters.is_empty() {
        return None;
    }
    let sure = |a: Expr, rel: Rel, b: f64| {
        let need = super::with_core(f, &chain(a, rel, Expr::Num(b)));
        super::holds(&need, params) == Some(true)
    };
    let changed = Cell::new(false);
    let swept = |e: &Expr| {
        super::monotone::exponentials(e).rewrite(&|x| {
            let Expr::Binder { op, var, args, body } = x else { return None };
            let [lo, hi] = args.as_slice() else { return None };
            if op != "sum" || letters.contains(var) {
                return None;
            }
            let w = swing(body, var, &letters, params)?;
            let count = crate::diff::add(crate::diff::sub(hi.clone(), lo.clone()), Expr::Num(1.0));
            if !even(&crate::diff::mul(w.clone(), count), &letters, params) {
                return None;
            }
            let moves = sure(w.clone(), Rel::Gt, 0.0) && sure(w.clone(), Rel::Lt, 2.0) || sure(w.clone(), Rel::Lt, 0.0) && sure(w, Rel::Gt, -2.0);
            moves.then(|| {
                changed.set(true);
                Expr::Num(0.0)
            })
        })
    };
    let exprs: Vec<Expr> = exprs.iter().map(swept).collect();
    changed.get().then(|| super::with_core(f, &Formula::Chain(Chain { exprs, rels: rels.clone(), pos: pos.clone() })))
}
