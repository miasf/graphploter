//! 正の数と負の数で式の変わる積分の文 $\forall a\ne0\ \int_{-\infty}^\infty\frac{dx}{x^2+a^2}=\frac\pi{|a|}$ を、正の数だけの 2 つの文に。
//!
//! $\forall a\in\mathbb R\setminus\{0\}\ P(a)\iff(\forall a>0\ P(a))\land(\forall a>0\ P(-a))$。負の範囲だけの文も、$a$ を $-a$ に替えて正の範囲の文にする

use crate::eval::Params;
use crate::functions::Func;
use crate::parser::{BinOp, Expr, Formula, SetE};

pub(super) const WHY: &str = "文字が正のときと負のときに分けて確かめました";

fn zero(e: &Expr) -> bool {
    matches!(e, Expr::Num(v) if *v == 0.0)
}

/// 文字 `var`（正の数）についての式を、そのままか、$-a$ を入れて。$(-a)^2$・$|{-a}|$ は $a^2$・$a$ に
fn turned(e: &Expr, var: &str, back: bool) -> Expr {
    let own = Expr::Var(var.into());
    let e = if back { crate::bound::put(e, var, &Expr::Neg(Box::new(own.clone()))) } else { e.clone() };
    fn go(e: &Expr, own: &Expr) -> Expr {
        e.rewrite(&|x| match x {
            Expr::Bin(BinOp::Pow, a, k) => match (&**a, &**k) {
                (Expr::Neg(a), Expr::Num(n)) if n.rem_euclid(2.0) == 0.0 => Some(Expr::Bin(BinOp::Pow, Box::new(go(a, own)), k.clone())),
                _ => None,
            },
            Expr::Call(Func::Abs, v) => match &v[..] {
                [Expr::Neg(a)] if **a == *own => Some(own.clone()),
                [a] if a == own => Some(own.clone()),
                _ => None,
            },
            _ => None,
        })
    }
    go(&e, &own)
}

/// 文字 `var` の積分・和のある等式・不等式だけの文か。導関数の値 $f'(-a)$ は扱わない
fn fits(body: &Formula, var: &str) -> bool {
    let (hit, other) = (std::cell::Cell::new(false), std::cell::Cell::new(!matches!(body, Formula::Chain(_))));
    let _ = body.rewrite_exprs(&|e| {
        let _ = super::induction::opened(e).rewrite(&|x| {
            hit.set(hit.get() || matches!(x, Expr::Binder { op, body, .. } if op == "int" && body.uses_var(var)));
            other.set(other.get() || matches!(x, Expr::Apply { primes, .. } if *primes > 0) || matches!(x, Expr::Binder { op, .. } if op == "diff"));
            None
        });
        None
    });
    hit.get() && !other.get()
}

pub(super) fn split(f: &Formula, _: &Params) -> Option<Formula> {
    let Formula::Quant { exists: false, var, range, body } = f else { return None };
    let half = |back: bool, open: bool| {
        let range = SetE::Interval { lo: Expr::Num(0.0), hi: Expr::Num(f64::INFINITY), lo_open: open, hi_open: true };
        Formula::Quant { exists: false, var: var.clone(), range: Some(Box::new(range)), body: Box::new(body.rewrite_exprs(&|e| Some(turned(&super::induction::opened(e), var, back)))) }
    };
    match range.as_deref()? {
        SetE::Diff(a, b) if matches!(**a, SetE::Numbers('ℝ')) && matches!(&**b, SetE::Finite(v) if v.len() == 1 && zero(&v[0])) && fits(body, var) => Some(Formula::And(vec![half(false, true), half(true, true)])),
        SetE::Interval { lo, hi, hi_open, .. } if lo.infinity_sign() == Some(-1) && zero(hi) && fits(body, var) => Some(half(true, *hi_open)),
        _ => None,
    }
}
