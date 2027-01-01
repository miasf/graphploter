//! 2 つの正の数の、同次の不等式 $0<a<b\Rightarrow\sqrt{ab}<\frac{b-a}{\ln b-\ln a}<\frac{a+b}2$ を、$b=at$（$t>1$）の 1 変数の文で決める。
//!
//! どの辺も $a,b$ を同じ倍にすると同じ次数で増えるなら、$a=1$・$b=t$ の文と同じこと。分母が $t>1$ で正なら、払ってから調べる。
//! $\ln b-\ln a$ は $\ln\frac ba$ と読む

use super::monotone::{chain, quant};
use super::{Answer, Params};
use crate::functions::Func;
use crate::parser::{BinOp, Expr, Formula, Rel, SetE};

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

fn is(e: &Expr, v: f64) -> bool {
    matches!(e, Expr::Num(n) if *n == v)
}

/// 条件 `0 < a < b`（`b > a > 0`）の a と b
fn ordered(f: &Formula) -> Option<(String, String)> {
    let Formula::Chain(c) = f else { return None };
    let [p, q, r] = c.exprs.as_slice() else { return None };
    let (zero, a, b) = match c.rels.as_slice() {
        [Rel::Lt, Rel::Lt] => (p, q, r),
        [Rel::Gt, Rel::Gt] => (r, q, p),
        _ => return None,
    };
    match (zero, a, b) {
        (Expr::Num(z), Expr::Var(a), Expr::Var(b)) if *z == 0.0 && a != b => Some((a.clone(), b.clone())),
        _ => None,
    }
}

/// $\ln u-\ln v$ を $\ln\frac uv$ に（どれも正の範囲で使う）
fn joined(e: &Expr) -> Expr {
    e.rewrite(&|x| match x {
        Expr::Bin(BinOp::Sub, a, b) => match (&**a, &**b) {
            (Expr::Call(f @ (Func::Ln | Func::Log10), u), Expr::Call(g, v)) if f == g && u.len() == 1 && v.len() == 1 && [&u[0], &v[0]].iter().all(|e| matches!(e, Expr::Var(_))) => {
                Some(Expr::Call(f.clone(), vec![bin(BinOp::Div, u[0].clone(), v[0].clone())]))
            }
            _ => None,
        },
        _ => None,
    })
}

/// `a`・`b` を同じ倍 c にしたとき、c の何乗が掛かるか
fn degree(e: &Expr, names: [&str; 2]) -> Option<f64> {
    if !names.iter().any(|n| e.uses_var(n)) {
        return Some(0.0);
    }
    let go = |e: &Expr| degree(e, names);
    match e {
        Expr::Var(_) => Some(1.0),
        Expr::Neg(a) => go(a),
        Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => {
            let (p, q) = (go(a)?, go(b)?);
            (p == q).then_some(p)
        }
        Expr::Bin(BinOp::Mul, a, b) => Some(go(a)? + go(b)?),
        Expr::Bin(BinOp::Div, a, b) => Some(go(a)? - go(b)?),
        Expr::Bin(BinOp::Pow, a, b) => match &**b {
            Expr::Num(k) => Some(go(a)? * k),
            _ => None,
        },
        Expr::Call(Func::Sqrt, v) => Some(go(v.first()?)? / 2.0),
        Expr::Call(Func::Ln | Func::Log10 | Func::Exp | Func::Sin | Func::Cos | Func::Tan | Func::Atan, v) => (go(v.first()?)? == 0.0).then_some(0.0),
        _ => None,
    }
}

/// $a=1$・$b=t$ を入れて、1 との積・商を消した式
fn placed(e: &Expr, a: &str) -> Expr {
    let go = |e: &Expr| placed(e, a);
    match e {
        Expr::Var(v) if v == a => Expr::Num(1.0),
        Expr::Neg(x) => Expr::Neg(Box::new(go(x))),
        Expr::Bin(op, x, y) => {
            let (x, y) = (go(x), go(y));
            match op {
                BinOp::Mul if is(&x, 1.0) => y,
                BinOp::Mul | BinOp::Div | BinOp::Pow if is(&y, 1.0) => x,
                BinOp::Pow if is(&x, 1.0) => x,
                _ => bin(*op, x, y),
            }
        }
        Expr::Call(f, v) => Expr::Call(f.clone(), v.iter().map(go).collect()),
        e => e.clone(),
    }
}

/// 同次の不等式の答え。受けない文・決まらない文は None
pub(super) fn decide(f: &Formula, params: &Params) -> Option<Answer> {
    let Formula::Quant { exists: false, var: u, range: first, body } = f else { return None };
    let Formula::Quant { exists: false, var: v, range: second, body } = &**body else { return None };
    let real = |r: &Option<Box<SetE>>| r.is_none() || matches!(r.as_deref(), Some(SetE::Numbers('ℝ')));
    let (Formula::Implies(given, claim), true, true) = (&**body, real(first), real(second)) else { return None };
    let (a, b) = ordered(given)?;
    if !([u, v].contains(&&a) && [u, v].contains(&&b)) {
        return None;
    }
    let Formula::Chain(c) = &**claim else { return None };
    let order = |r: &Rel| matches!(r, Rel::Lt | Rel::Le | Rel::Gt | Rel::Ge);
    let sides: Vec<Expr> = c.exprs.iter().map(joined).collect();
    let degrees: Vec<f64> = sides.iter().map(|e| degree(e, [&a, &b])).collect::<Option<_>>()?;
    if !c.rels.iter().all(order) || degrees.iter().any(|d| *d != degrees[0]) {
        return None;
    }
    let set = SetE::Interval { lo: Expr::Num(1.0), hi: Expr::Num(f64::INFINITY), lo_open: true, hi_open: true };
    let ask = |l: Expr, r: Rel, e: Expr| super::known(&quant(&b, Some(&set), chain(l, r, e)), params);
    for (k, r) in c.rels.iter().enumerate() {
        let ((p, q), (s, w)) = (super::ladder::fraction(&placed(&sides[k], &a)), super::ladder::fraction(&placed(&sides[k + 1], &a)));
        for d in [&q, &w] {
            let fixed = matches!(d, Expr::Num(n) if *n > 0.0);
            if !fixed && !matches!(ask(d.clone(), Rel::Gt, Expr::Num(0.0)), Some((true, _))) {
                return None;
            }
        }
        let times = |x: Expr, y: Expr| if is(&y, 1.0) { x } else if is(&x, 1.0) { y } else { bin(BinOp::Mul, x, y) };
        let (held, at) = ask(times(p, w), *r, times(s, q))?;
        if !held {
            return (at.len() == 1).then(|| Answer::Known(false, vec![(a.clone(), "= 1".into()), at[0].clone()]));
        }
    }
    Some(Answer::Known(true, Vec::new()))
}
