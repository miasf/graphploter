//! 絶対値の比べの文を、実部と虚部に直しやすい形に。
//!
//! - [`cleared`]: $\left\lvert\frac uv\right\rvert\ \square\ c$ を、$v\ne0$ が条件から言えるときに $\lvert u\rvert\ \square\ c\lvert v\rvert$ に
//!   （$\lvert a\rvert<1\land\lvert z\rvert<1\Rightarrow\left\lvert\frac{z-a}{1-\bar az}\right\rvert<1$）
//! - [`bounded`]: $\lvert z\rvert\le r\Rightarrow\lvert P(z)\rvert\le M$ を、三角不等式 $\lvert P(z)\rvert\le\sum\lvert c_k\rvert r^k$ で

use super::{condition::chain, open, region};
use crate::eval::Params;
use crate::functions::Func;
use crate::parser::{BinOp, Chain, Expr, Formula, Rel};

/// ∀ と条件をほどいた、頭・条件・いちばん中の文
fn core(f: &Formula) -> &Formula {
    match f {
        Formula::Quant { exists: false, body, .. } => core(body),
        Formula::Implies(_, b) => core(b),
        f => f,
    }
}

/// いちばん中の文を替えたもの
fn with(f: &Formula, new: &Formula) -> Formula {
    match f {
        Formula::Quant { exists: false, var, range, body } => Formula::Quant { exists: false, var: var.clone(), range: range.clone(), body: Box::new(with(body, new)) },
        Formula::Implies(a, b) => Formula::Implies(a.clone(), Box::new(with(b, new))),
        _ => new.clone(),
    }
}

/// $\lvert u/v\rvert$ の $u$ と $v$（積の中の割り算も 1 つの分数に）
fn fraction(e: &Expr) -> Option<(Expr, Expr)> {
    let Expr::Call(Func::Abs, a) = e else { return None };
    match &open(&a[0]) {
        Expr::Bin(BinOp::Div, u, v) => {
            let mut names = Vec::new();
            v.collect_vars(&mut names);
            (!names.is_empty()).then(|| ((**u).clone(), (**v).clone()))
        }
        _ => None,
    }
}

/// 分母を払った文。払う所が無いか、分母が 0 でないと言えなければ None
pub(super) fn cleared(f: &Formula, params: &Params) -> Option<Formula> {
    let Formula::Chain(Chain { exprs, rels, .. }) = core(f) else { return None };
    let ([l, r], [rel]) = (&exprs[..], &rels[..]) else { return None };
    let abs = |e: &Expr| Expr::Call(Func::Abs, vec![e.clone()]);
    let times = |a: &Expr, v: &Expr| if matches!(a, Expr::Num(x) if *x == 1.0) { abs(v) } else { Expr::Bin(BinOp::Mul, Box::new(a.clone()), Box::new(abs(v))) };
    let (new, v) = match (fraction(l), fraction(r)) {
        (Some((u, v)), None) => (chain(abs(&u), *rel, times(r, &v)), v),
        (None, Some((u, v))) => (chain(times(l, &v), *rel, abs(&u)), v),
        _ => return None,
    };
    let sure = with(f, &Formula::Ne(v, Expr::Num(0.0)));
    super::statement::decide(&sure, params).is_some_and(|d| d.truth == Some(true)).then(|| with(f, &new))
}

/// $\forall z\ (\lvert z\rvert\le r\Rightarrow\lvert P(z)\rvert\le M)$ が、三角不等式で言えるか（P は数の係数の多項式）
pub(super) fn bounded(f: &Formula, params: &Params) -> bool {
    let go = || -> Option<bool> {
        let Formula::Quant { exists: false, var: z, body, .. } = f else { return None };
        let Formula::Implies(given, then) = &**body else { return None };
        let less = |f: &Formula| -> Option<(Expr, Expr, bool)> {
            let Formula::Chain(Chain { exprs, rels, .. }) = f else { return None };
            let ([l, r], [rel]) = (&exprs[..], &rels[..]) else { return None };
            let (a, b, strict) = match rel {
                Rel::Lt => (l, r, true),
                Rel::Le => (l, r, false),
                Rel::Gt => (r, l, true),
                Rel::Ge => (r, l, false),
                Rel::Eq => return None,
            };
            let Expr::Call(Func::Abs, u) = a else { return None };
            Some((u[0].clone(), b.clone(), strict))
        };
        let (own, radius, inside) = less(given)?;
        let (p, most, strict) = less(then)?;
        if own != Expr::Var(z.clone()) || radius.uses_var(z) || most.uses_var(z) {
            return None;
        }
        let c = region::polynomial(&open(&p), z)?;
        if c.len() < 2 || c.len() > 24 {
            return None;
        }
        let size = |e: &Expr| Expr::Call(Func::Abs, vec![e.clone()]);
        let top = c.iter().enumerate().map(|(k, a)| Expr::Bin(BinOp::Mul, Box::new(size(a)), Box::new(Expr::Bin(BinOp::Pow, Box::new(radius.clone()), Box::new(Expr::Num(k as f64)))))).reduce(crate::diff::add)?;
        // 円の内側だけなら、値も内側（定数でない多項式）
        let rel = if strict && !inside { Rel::Lt } else { Rel::Le };
        crate::belongs::holds(&chain(top, rel, most), params)
    };
    crate::expand::isolated(go) == Some(true)
}
