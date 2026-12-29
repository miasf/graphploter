//! 実部と虚部に分ける（$z_j=x_j+iy_j$）。$|z_j|$ だけでは決まらない範囲・中身のとき。

use super::exprs::{add, call, div, is_num, mul, neg, num, pow, value};
use super::Letters;
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};

type Pair = (Expr, Expr);

fn minus(a: Expr, b: Expr) -> Expr {
    add(a, neg(b))
}

fn times(a: &Pair, b: &Pair) -> Pair {
    let m = |x: &Expr, y: &Expr| mul(x.clone(), y.clone());
    (minus(m(&a.0, &b.0), m(&a.1, &b.1)), add(m(&a.0, &b.1), m(&a.1, &b.0)))
}

fn squares(a: &Pair) -> Expr {
    add(pow(a.0.clone(), num(2.0)), pow(a.1.clone(), num(2.0)))
}

fn real(e: &Expr) -> bool {
    matches!(e, Expr::Num(v) if *v == 0.0)
}

/// 式 `e` の実部と虚部。`to` は、文字ごとの実部と虚部の文字
pub(super) fn split(e: &Expr, at: &Letters, to: &[(String, String)]) -> Option<Pair> {
    let zero = || num(0.0);
    let go = |e: &Expr| split(e, at, to);
    Some(match e {
        Expr::Const(Constant::I) => (zero(), num(1.0)),
        Expr::Var(v) => match at.index(v) {
            Some(j) => (Expr::Var(to[j].0.clone()), Expr::Var(to[j].1.clone())),
            None if at.plane() && v == "x" => (Expr::Var(to[0].0.clone()), zero()),
            None if at.plane() && v == "y" => (Expr::Var(to[0].1.clone()), zero()),
            // 複素数かもしれない定数
            None => (e.clone(), zero()),
        },
        Expr::Num(_) | Expr::Const(_) => (e.clone(), zero()),
        Expr::Neg(a) => {
            let a = go(a)?;
            (neg(a.0), neg(a.1))
        }
        Expr::Bin(BinOp::Add, a, b) => {
            let (a, b) = (go(a)?, go(b)?);
            (add(a.0, b.0), add(a.1, b.1))
        }
        Expr::Bin(BinOp::Sub, a, b) => {
            let (a, b) = (go(a)?, go(b)?);
            (minus(a.0, b.0), minus(a.1, b.1))
        }
        Expr::Bin(BinOp::Mul, a, b) => times(&go(a)?, &go(b)?),
        Expr::Bin(BinOp::Div, a, b) => {
            let (a, b) = (go(a)?, go(b)?);
            if real(&b.1) {
                (div(a.0, b.0.clone()), if real(&a.1) { zero() } else { div(a.1, b.0) })
            } else {
                let size = squares(&b);
                let top = times(&a, &(b.0, neg(b.1)));
                (div(top.0, size.clone()), div(top.1, size))
            }
        }
        Expr::Bin(BinOp::Pow, a, b) => {
            let up = go(b)?;
            if matches!(**a, Expr::Const(Constant::E)) {
                return Some(exponential(up));
            }
            if !real(&up.1) {
                return None;
            }
            let v = value(b, at.params).filter(|v| v.fract() == 0.0 && (0.0..=12.0).contains(v) && is_num(b));
            // |E|^{2k}
            if let (Expr::Call(Func::Abs, inner), Some(v)) = (&**a, v) {
                if v >= 2.0 && v % 2.0 == 0.0 {
                    return Some((pow(size(&inner[0], at, to)?, num(v / 2.0)), zero()));
                }
            }
            let base = go(a)?;
            match v {
                _ if real(&base.1) => (pow(base.0, up.0), zero()),
                Some(v) => (0..v as usize).fold((num(1.0), zero()), |out, _| times(&out, &base)),
                None => return None,
            }
        }
        Expr::Call(Func::Abs, v) => (call(Func::Sqrt, size(v.first()?, at, to)?), zero()),
        Expr::Call(Func::Conj, v) => {
            let a = go(v.first()?)?;
            (a.0, neg(a.1))
        }
        Expr::Call(Func::Re, v) => (go(v.first()?)?.0, zero()),
        Expr::Call(Func::Im, v) => (go(v.first()?)?.1, zero()),
        Expr::Call(Func::Exp, v) => exponential(go(v.first()?)?),
        Expr::Call(f, v) => {
            let v = v.iter().map(go).collect::<Option<Vec<_>>>()?;
            if !v.iter().all(|a| real(&a.1)) {
                return None;
            }
            (Expr::Call(*f, v.into_iter().map(|a| a.0).collect()), zero())
        }
        _ => return None,
    })
}

fn exponential(up: Pair) -> Pair {
    let size = pow(Expr::Const(Constant::E), up.0);
    if real(&up.1) {
        return (size, num(0.0));
    }
    (mul(size.clone(), call(Func::Cos, up.1.clone())), mul(size, call(Func::Sin, up.1)))
}

/// $|E|^2$（ベクトル $z$ なら $\sum|z_j|^2$）
fn size(e: &Expr, at: &Letters, to: &[(String, String)]) -> Option<Expr> {
    if at.whole(e) {
        return to.iter().map(|(x, y)| squares(&(Expr::Var(x.clone()), Expr::Var(y.clone())))).reduce(add);
    }
    Some(squares(&split(e, at, to)?))
}
