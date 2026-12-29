//! 式を組み立てる小さい道具と、計算エンジンの文。

use crate::eval::Params;
use crate::exact::num::{rat_of_literal, Int, Rat};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};

pub(super) fn num(v: f64) -> Expr {
    Expr::Num(v)
}

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

pub(super) fn is(e: &Expr, v: f64) -> bool {
    matches!(e, Expr::Num(x) if *x == v)
}

pub(super) fn add(a: Expr, b: Expr) -> Expr {
    match (&a, &b) {
        _ if is(&a, 0.0) => b,
        _ if is(&b, 0.0) => a,
        (_, Expr::Neg(m)) => bin(BinOp::Sub, a, (**m).clone()),
        _ => bin(BinOp::Add, a, b),
    }
}

pub(super) fn neg(a: Expr) -> Expr {
    match a {
        Expr::Neg(a) => *a,
        a if is(&a, 0.0) => a,
        a => Expr::Neg(Box::new(a)),
    }
}

pub(super) fn mul(a: Expr, b: Expr) -> Expr {
    match (&a, &b) {
        _ if is(&a, 0.0) || is(&b, 1.0) => a,
        _ if is(&b, 0.0) || is(&a, 1.0) => b,
        _ => bin(BinOp::Mul, a, b),
    }
}

pub(super) fn div(a: Expr, b: Expr) -> Expr {
    if is(&b, 1.0) { a } else { bin(BinOp::Div, a, b) }
}

pub(super) fn pow(a: Expr, b: Expr) -> Expr {
    if is(&b, 1.0) { a } else { bin(BinOp::Pow, a, b) }
}

pub(super) fn call(f: Func, a: Expr) -> Expr {
    Expr::Call(f, vec![a])
}

/// 数字だけで書いた式か
pub(super) fn is_num(e: &Expr) -> bool {
    match e {
        Expr::Num(_) => true,
        Expr::Neg(a) => is_num(a),
        Expr::Bin(_, a, b) => is_num(a) && is_num(b),
        _ => false,
    }
}

/// 数字だけの四則の、有理数の値
pub(super) fn rational(e: &Expr) -> Option<Rat> {
    Some(match e {
        Expr::Num(v) => rat_of_literal(*v)?,
        Expr::Neg(a) => -rational(a)?,
        Expr::Bin(op, a, b) => {
            let (a, b) = (rational(a)?, rational(b)?);
            match op {
                BinOp::Add => a + b,
                BinOp::Sub => a - b,
                BinOp::Mul => a * b,
                BinOp::Div if b != Rat::ZERO => a / b,
                _ => return None,
            }
        }
        _ => return None,
    })
}

/// 有理数の式（53 ビットに入らなければ None）
pub(super) fn literal(r: &Rat) -> Option<Expr> {
    let int = |v: Int| i64::try_from(&v).ok().filter(|v| v.unsigned_abs() < 1 << 53).map(|v| num(v as f64));
    Some(div(int(r.numerator().clone())?, int(Int::from(r.denominator().clone()))?))
}

/// 文字の入っていない式の、実数の値
pub(super) fn value(e: &Expr, params: &Params) -> Option<f64> {
    crate::expand::numbers(std::slice::from_ref(e), params).and_then(|v| v.first().copied()).filter(|v| v.is_finite())
}

/// 計算エンジンの文
pub(super) fn text(e: &Expr) -> Option<String> {
    let list = |v: &[Expr]| Some(v.iter().map(text).collect::<Option<Vec<_>>>()?.join(","));
    Some(match e {
        Expr::Num(v) if v.is_finite() => format!("({v})"),
        Expr::Const(Constant::Pi) => "(pi)".into(),
        Expr::Const(Constant::E) => "(e)".into(),
        Expr::Const(Constant::I) => "(i)".into(),
        Expr::Var(v) => crate::views::written(v),
        Expr::Neg(a) => format!("(-{})", text(a)?),
        Expr::Bin(op, a, b) => {
            let sign = match op {
                BinOp::Add => '+',
                BinOp::Sub => '-',
                BinOp::Mul => '*',
                BinOp::Div => '/',
                BinOp::Pow => '^',
            };
            format!("({}{sign}{})", text(a)?, text(b)?)
        }
        Expr::Call(f, v) => format!("{}({})", f.names().first()?, list(v)?),
        Expr::Apply { name, primes, args } => format!("{}{}({})", crate::views::written(name), "'".repeat(usize::from(*primes)), list(args)?),
        _ => return None,
    })
}
