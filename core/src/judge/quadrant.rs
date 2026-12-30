//! 0 以上の 2 つの数の不等式 $\forall s,t\ge0\ G(s,t)\ge0$ を、縁と導関数で。
//!
//! - $\partial_tG\ge0$ と $G(s,0)\ge0$ なら真（$s$ と $t$ を入れ替えた形も）
//! - $\partial_s\partial_tG\ge0$ と $G(s,0)+G(0,t)-G(0,0)\ge0$ なら真。
//!   凹関数の劣加法性 $F(s+t)\le F(s)+F(t)$（$\partial_s\partial_tG=-F''(s+t)$）はこの形

use super::monotone::{chain, quant, told};
use crate::diff::{add, diff, sub};
use crate::eval::Params;
use crate::functions::Func;
use crate::parser::{BinOp, Chain, Expr, Formula, Rel, SetE};

fn from_zero(s: &Option<Box<SetE>>) -> bool {
    matches!(s.as_deref(), Some(SetE::Interval { lo: Expr::Num(a), hi, lo_open: false, .. }) if *a == 0.0 && hi.infinity_sign() == Some(1))
}

struct Quadrant<'a> {
    s: &'a str,
    t: &'a str,
    range: &'a SetE,
    params: &'a Params,
}

impl Quadrant<'_> {
    /// 0 以上の全部で $e$ が 0 以上（`strict` なら正）か
    fn holds(&self, e: &Expr, strict: bool) -> bool {
        let rel = if strict { Rel::Gt } else { Rel::Ge };
        let mut f = chain(e.clone(), rel, Expr::Num(0.0));
        for v in [self.t, self.s] {
            if e.uses_var(v) {
                f = quant(v, Some(self.range), f);
            }
        }
        told(&f, self.params) == Some(true)
    }

    /// 縁まで何回でも微分できると、形から分かるか
    fn smooth(&self, e: &Expr) -> bool {
        match e {
            Expr::Num(_) | Expr::Const(_) | Expr::Var(_) => true,
            Expr::Neg(a) => self.smooth(a),
            Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => self.smooth(a) && self.smooth(b),
            Expr::Bin(BinOp::Div, a, b) => self.smooth(a) && self.smooth(b) && self.holds(b, true),
            Expr::Bin(BinOp::Pow, a, k) => match **k {
                Expr::Num(k) if k >= 0.0 && k.fract() == 0.0 => self.smooth(a),
                _ if matches!(**a, Expr::Const(crate::parser::Constant::E)) => self.smooth(k),
                _ => false,
            },
            Expr::Call(Func::Exp | Func::Atan, a) => a.iter().all(|a| self.smooth(a)),
            Expr::Call(Func::Ln | Func::Sqrt, a) if a.len() == 1 => self.smooth(&a[0]) && self.holds(&a[0], true),
            _ => false,
        }
    }

    fn at(&self, e: &Expr, v: &str) -> Expr {
        tidy(&e.substitute(&|w| (w == v).then_some(Expr::Num(0.0))))
    }
}

/// 0 を足す・掛ける所をたたむ
fn tidy(e: &Expr) -> Expr {
    match e {
        Expr::Neg(a) => crate::diff::neg(tidy(a)),
        Expr::Bin(BinOp::Add, a, b) => add(tidy(a), tidy(b)),
        Expr::Bin(BinOp::Sub, a, b) => sub(tidy(a), tidy(b)),
        Expr::Bin(BinOp::Mul, a, b) => crate::diff::mul(tidy(a), tidy(b)),
        Expr::Bin(BinOp::Div, a, b) => crate::diff::div(tidy(a), tidy(b)),
        Expr::Call(f, a) => Expr::Call(*f, a.iter().map(tidy).collect()),
        e => e.clone(),
    }
}

thread_local! {
    /// 導関数の文の中で、もう一度この道に入らない（導関数を取り続けて終わらない）
    static INSIDE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub(super) fn shown(f: &Formula, params: &Params) -> bool {
    if INSIDE.with(|i| i.replace(true)) {
        return false;
    }
    let found = within(f, params);
    INSIDE.with(|i| i.set(false));
    found
}

fn within(f: &Formula, params: &Params) -> bool {
    let go = || -> Option<bool> {
        let Formula::Quant { exists: false, var: s, range: rs, body } = f else { return None };
        let Formula::Quant { exists: false, var: t, range: rt, body } = &**body else { return None };
        let Formula::Chain(Chain { exprs, rels, .. }) = &**body else { return None };
        let ([l, r], [rel @ (Rel::Le | Rel::Ge)]) = (exprs.as_slice(), rels.as_slice()) else { return None };
        if s == t || !from_zero(rs) || !from_zero(rt) {
            return None;
        }
        let g = super::monotone::exponentials(&if *rel == Rel::Le { sub(r.clone(), l.clone()) } else { sub(l.clone(), r.clone()) });
        // tanh u = 1 − 2/(e^{2u} + 1)
        let g = tidy(&g.rewrite(&|e| match e {
            Expr::Call(Func::Tanh, u) => {
                let grown = Expr::Call(Func::Exp, vec![crate::diff::mul(Expr::Num(2.0), u[0].clone())]);
                Some(sub(Expr::Num(1.0), crate::diff::div(Expr::Num(2.0), add(grown, Expr::Num(1.0)))))
            }
            _ => None,
        }));
        let q = Quadrant { s, t, range: rs.as_deref()?, params };
        // 多項式・分数式は、代数の道が反例まで答える
        let raised = std::cell::Cell::new(false);
        let _ = g.rewrite(&|e| {
            raised.set(raised.get() || matches!(e, Expr::Call(Func::Exp | Func::Ln | Func::Atan, _)));
            None
        });
        if !raised.get() || !q.smooth(&g) {
            return Some(false);
        }
        let (gs, gt) = (diff(&g, s).ok()?, diff(&g, t).ok()?);
        let (on_s, on_t) = (q.at(&g, t), q.at(&g, s));
        if q.holds(&on_s, false) && q.holds(&gt, false) || q.holds(&on_t, false) && q.holds(&gs, false) {
            return Some(true);
        }
        let edge = sub(add(on_s.clone(), on_t), q.at(&on_s, s));
        Some(q.holds(&diff(&gs, t).ok()?, false) && q.holds(&edge, false))
    };
    go() == Some(true)
}
