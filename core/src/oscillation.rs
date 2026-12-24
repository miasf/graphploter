//! 三角関数の積を、1 つの位相の項の和に直す（$\cos x\cos x^2=\tfrac12\cos(x^2-x)+\tfrac12\cos(x^2+x)$）。
//!
//! $\int_0^\infty\cos x\cos x^2\,dx$ のように 2 つの速さで揺れる積分は、数値では収束を確かめられない（零点の間隔も山の高さも揃わない）。
//! 位相が 1 つの項なら確かめられるので、項ごとに積分して足す。**どの項も収束すると確かめられたときだけ**使う
//! （収束する積分の和は収束する。逆に、1 つでも確かめられなければ、もとの答えのまま。$\cos^2x^2$ は定数の項が残って発散する）。

use crate::functions::Func;
use crate::parser::{BinOp, Expr};

/// 項の数の上限
const MOST: usize = 12;

#[derive(Clone)]
enum Wave {
    /// 三角関数なし
    Still,
    Sin(Expr),
    Cos(Expr),
}

type Term = (Expr, Wave);

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

fn times(a: Expr, b: Expr) -> Expr {
    match (&a, &b) {
        (Expr::Num(p), Expr::Num(q)) => Expr::Num(p * q),
        (Expr::Num(p), _) if *p == 1.0 => b,
        (_, Expr::Num(q)) if *q == 1.0 => a,
        _ => bin(BinOp::Mul, a, b),
    }
}

/// `var` で揺れる sin・cos が中にあるか
fn waves(e: &Expr, var: &str) -> bool {
    let found = std::cell::Cell::new(false);
    let _ = e.rewrite(&|e| {
        found.set(found.get() || matches!(e, Expr::Call(Func::Sin | Func::Cos, a) if a.iter().any(|a| a.uses_var(var))));
        None
    });
    found.get()
}

fn product(a: &Term, b: &Term) -> Vec<Term> {
    let c = times(a.0.clone(), b.0.clone());
    let half = |k: f64| times(Expr::Num(0.5 * k), c.clone());
    let sum = |p: &Expr, q: &Expr| bin(BinOp::Add, p.clone(), q.clone());
    let less = |p: &Expr, q: &Expr| bin(BinOp::Sub, p.clone(), q.clone());
    match (&a.1, &b.1) {
        (Wave::Still, w) | (w, Wave::Still) => vec![(c, w.clone())],
        (Wave::Cos(p), Wave::Cos(q)) => vec![(half(1.0), Wave::Cos(less(p, q))), (half(1.0), Wave::Cos(sum(p, q)))],
        (Wave::Sin(p), Wave::Sin(q)) => vec![(half(1.0), Wave::Cos(less(p, q))), (half(-1.0), Wave::Cos(sum(p, q)))],
        (Wave::Sin(p), Wave::Cos(q)) | (Wave::Cos(q), Wave::Sin(p)) => vec![(half(1.0), Wave::Sin(sum(p, q))), (half(1.0), Wave::Sin(less(p, q)))],
    }
}

fn multiplied(a: &[Term], b: &[Term]) -> Option<Vec<Term>> {
    let out: Vec<Term> = a.iter().flat_map(|a| b.iter().flat_map(|b| product(a, b)).collect::<Vec<_>>()).collect();
    (out.len() <= MOST).then_some(out)
}

fn split(e: &Expr, var: &str) -> Option<Vec<Term>> {
    if !waves(e, var) {
        return Some(vec![(e.clone(), Wave::Still)]);
    }
    let out = match e {
        Expr::Call(Func::Sin, a) if a.len() == 1 && !waves(&a[0], var) => vec![(Expr::Num(1.0), Wave::Sin(a[0].clone()))],
        Expr::Call(Func::Cos, a) if a.len() == 1 && !waves(&a[0], var) => vec![(Expr::Num(1.0), Wave::Cos(a[0].clone()))],
        Expr::Neg(a) => split(a, var)?.into_iter().map(|(c, w)| (times(Expr::Num(-1.0), c), w)).collect(),
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            let sign = if *op == BinOp::Add { 1.0 } else { -1.0 };
            let mut out = split(a, var)?;
            out.extend(split(b, var)?.into_iter().map(|(c, w)| (times(Expr::Num(sign), c), w)));
            out
        }
        Expr::Bin(BinOp::Mul, a, b) => multiplied(&split(a, var)?, &split(b, var)?)?,
        Expr::Bin(BinOp::Div, a, b) if !waves(b, var) => split(a, var)?.into_iter().map(|(c, w)| (bin(BinOp::Div, c, (**b).clone()), w)).collect(),
        Expr::Bin(BinOp::Pow, a, n) => {
            let Expr::Num(n) = **n else { return None };
            if !(n.fract() == 0.0 && (2.0..=4.0).contains(&n)) {
                return None;
            }
            let one = split(a, var)?;
            (1..n as usize).try_fold(one.clone(), |t, _| multiplied(&t, &one))?
        }
        _ => return None,
    };
    (out.len() <= MOST).then_some(out)
}

/// `body` を、位相が 1 つの項の和に。分けられない・分けても 1 つのままなら None
pub(crate) fn terms(body: &Expr, var: &str) -> Option<Vec<Expr>> {
    let v = split(body, var)?;
    (v.len() > 1).then(|| {
        v.into_iter()
            .map(|(c, w)| match w {
                Wave::Still => c,
                Wave::Sin(p) => times(c, Expr::Call(Func::Sin, vec![p])),
                Wave::Cos(p) => times(c, Expr::Call(Func::Cos, vec![p])),
            })
            .collect()
    })
}
