//! 三角関数の積を、1 つの位相の項の和に直す（$\cos x\cos x^2=\tfrac12\cos(x^2-x)+\tfrac12\cos(x^2+x)$）。
//!
//! $\int_0^\infty\cos x\cos x^2\,dx$ のように 2 つの速さで揺れる積分は、数値では収束を確かめられない（零点の間隔も山の高さも揃わない）。
//! 位相が 1 つの項なら確かめられるので、項ごとに積分して足す。**どの項も収束すると確かめられたときだけ**使う
//! （収束する積分の和は収束する。逆に、1 つでも確かめられなければ、もとの答えのまま。$\cos^2x^2$ は定数の項が残って発散する）。

//!
//! 肩に $i$ のある $e^{i\varphi}$ も、$\cos\varphi+i\sin\varphi$ の 2 つの項にする（$\int_{-\infty}^\infty\frac{e^{ix}}{1+x^2}dx=\frac\pi e$・ラプラス逆変換の縦の直線）。

use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};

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
        (Expr::Num(p), _) | (_, Expr::Num(p)) if *p == 0.0 => Expr::Num(0.0),
        _ => bin(BinOp::Mul, a, b),
    }
}

/// `var` で揺れる sin・cos・$e^{i\varphi}$ が中にあるか
pub(crate) fn waves(e: &Expr, var: &str) -> bool {
    let found = std::cell::Cell::new(false);
    let _ = e.rewrite(&|e| {
        let hit = matches!(e, Expr::Call(Func::Sin | Func::Cos, a) if a.iter().any(|a| a.uses_var(var))) || exponent(e).is_some_and(|p| p.uses_var(var) && has_i(p));
        found.set(found.get() || hit);
        None
    });
    found.get()
}

/// $e^p$ の $p$
fn exponent(e: &Expr) -> Option<&Expr> {
    match e {
        Expr::Bin(BinOp::Pow, b, p) if **b == Expr::Const(Constant::E) => Some(p),
        Expr::Call(Func::Exp, a) if a.len() == 1 => Some(&a[0]),
        _ => None,
    }
}

pub(crate) fn has_i(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    let _ = e.rewrite(&|e| {
        found.set(found.get() || *e == Expr::Const(Constant::I));
        None
    });
    found.get()
}

/// 実部・虚部・絶対値・偏角の外に $i$ があるか（無ければ、値は実数）
pub(crate) fn bare_i(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    let _ = e.rewrite(&|e| {
        found.set(found.get() || *e == Expr::Const(Constant::I));
        matches!(e, Expr::Call(Func::Re | Func::Im | Func::Abs | Func::Arg, _)).then(|| e.clone())
    });
    found.get()
}

fn zero(e: &Expr) -> bool {
    matches!(e, Expr::Num(v) if *v == 0.0)
}

fn plus(a: Expr, b: Expr) -> Expr {
    match (zero(&a), zero(&b)) {
        (true, _) => b,
        (_, true) => a,
        _ => bin(BinOp::Add, a, b),
    }
}

fn minus(a: Expr) -> Expr {
    times(Expr::Num(-1.0), a)
}

/// 式を $p+iq$（$p$・$q$ に $i$ は無い）に。四則と 2〜6 乗だけの恒等式なので、文字が複素数でも正しい。直せなければ None
pub(crate) fn parted(e: &Expr) -> Option<(Expr, Expr)> {
    if !has_i(e) {
        return Some((e.clone(), Expr::Num(0.0)));
    }
    let product = |(a, b): &(Expr, Expr), (c, d): &(Expr, Expr)| {
        let by = |x: &Expr, y: &Expr| times(x.clone(), y.clone());
        (plus(by(a, c), minus(by(b, d))), plus(by(a, d), by(b, c)))
    };
    Some(match e {
        Expr::Const(Constant::I) => (Expr::Num(0.0), Expr::Num(1.0)),
        // 端が実数の積分は、実部と虚部の積分
        Expr::Binder { op, var, args, body } if op == "int" && args.len() == 2 && !args.iter().any(has_i) => {
            let part = |f: Func| Expr::Binder { op: op.clone(), var: var.clone(), args: args.clone(), body: Box::new(Expr::Call(f, vec![(**body).clone()])) };
            (part(Func::Re), part(Func::Im))
        }
        Expr::Neg(a) => {
            let (p, q) = parted(a)?;
            (minus(p), minus(q))
        }
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            let ((p, q), (r, s)) = (parted(a)?, parted(b)?);
            if *op == BinOp::Add { (plus(p, r), plus(q, s)) } else { (plus(p, minus(r)), plus(q, minus(s))) }
        }
        Expr::Bin(BinOp::Mul, a, b) => product(&parted(a)?, &parted(b)?),
        Expr::Bin(BinOp::Div, a, b) => {
            let (r, s) = parted(b)?;
            let square = |x: &Expr| if zero(x) { Expr::Num(0.0) } else { bin(BinOp::Pow, x.clone(), Expr::Num(2.0)) };
            let size = plus(square(&r), square(&s));
            let (p, q) = product(&parted(a)?, &(r, minus(s)));
            let over = |x: Expr| if zero(&x) { x } else { bin(BinOp::Div, x, size.clone()) };
            (over(p), over(q))
        }
        Expr::Bin(BinOp::Pow, a, n) => {
            let Expr::Num(n) = **n else { return None };
            if !(n.fract() == 0.0 && (1.0..=6.0).contains(&n)) {
                return None;
            }
            let one = parted(a)?;
            (1..n as usize).fold(one.clone(), |t, _| product(&t, &one))
        }
        _ => return None,
    })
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
    if let Some(p) = exponent(e) {
        let (p, q) = parted(p)?;
        if waves(&p, var) || waves(&q, var) {
            return None;
        }
        let size = if zero(&p) { Expr::Num(1.0) } else { bin(BinOp::Pow, Expr::Const(Constant::E), p) };
        return Some(vec![(size.clone(), Wave::Cos(q.clone())), (times(size, Expr::Const(Constant::I)), Wave::Sin(q))]);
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

/// `body` を、位相が 1 つの項の和に（$i$ 倍の項なら true）。分けられない・分けても 1 つのままなら None
pub(crate) fn terms(body: &Expr, var: &str) -> Option<Vec<(bool, Expr)>> {
    let v = split(body, var)?;
    let one = |c: Expr, w: &Wave| match w {
        Wave::Still => c,
        Wave::Sin(p) => times(c, Expr::Call(Func::Sin, vec![p.clone()])),
        Wave::Cos(p) => times(c, Expr::Call(Func::Cos, vec![p.clone()])),
    };
    let mut out = Vec::new();
    for (c, w) in v {
        match parted(&c) {
            Some((p, q)) => out.extend([(false, p), (true, q)].into_iter().filter(|(_, c)| !zero(c)).map(|(i, c)| (i, one(c, &w)))),
            None => out.push((false, one(c, &w))),
        }
    }
    (out.len() > 1).then_some(out)
}
