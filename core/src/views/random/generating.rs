//! 文字の残った母関数 $E[e^{tX}]$・$E[s^X]$ の式（名前のある分布の、独立な乱数の 1 次式の指数）。
//!
//! 値が有限個の乱数の母関数は [`super::given::lettered`] が和の式にする。ここでは、続いた値・限りなくある値の分布を、標本の平均でなく式にする。
//! $\ln E[e^{tX}]$ の微分がキュムラントになる（[`super::cumulant`]）のを、教科書の定義の式のままの行で確かめられる

use super::*;

/// $b^{L}$（$b$ は乱数を使わない式）の $b$ と $L$
fn power(e: &Expr) -> Option<(Expr, Expr)> {
    match e {
        Expr::Bin(BinOp::Pow, b, k) if !random(b) && random(k) => Some(((**b).clone(), (**k).clone())),
        Expr::Call(Func::Exp, a) => Some((Expr::Const(Constant::E), a[0].clone())),
        _ => None,
    }
}

/// 乱数の 1 次式の、文字の残った係数: (乱数の無い所, 節と係数)
pub(super) fn slopes(e: &Expr) -> Option<(Expr, Vec<(Expr, Expr)>)> {
    if !random(e) {
        return Some((e.clone(), Vec::new()));
    }
    if is_draw(e) {
        return Some((num(0.0), vec![(e.clone(), num(1.0))]));
    }
    let join = |a: Vec<(Expr, Expr)>, b: Vec<(Expr, Expr)>, minus: bool| {
        let mut out = a;
        for (n, c) in b {
            let c = if minus { Expr::Neg(Box::new(c)) } else { c };
            match out.iter_mut().find(|t| t.0 == n) {
                Some(t) => t.1 = add(t.1.clone(), c),
                None => out.push((n, c)),
            }
        }
        out
    };
    let scale = |(r, t): (Expr, Vec<(Expr, Expr)>), f: &dyn Fn(Expr) -> Expr| (f(r), t.into_iter().map(|(n, c)| (n, f(c))).collect());
    match e {
        Expr::Neg(a) => Some(scale(slopes(a)?, &|c| Expr::Neg(Box::new(c)))),
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            let ((r, s), (p, q)) = (slopes(a)?, slopes(b)?);
            Some((bin(*op, r, p), join(s, q, *op == BinOp::Sub)))
        }
        Expr::Bin(BinOp::Mul, a, b) if !random(b) => Some(scale(slopes(a)?, &|c| if c == num(1.0) { (**b).clone() } else { mul(c, (**b).clone()) })),
        Expr::Bin(BinOp::Mul, a, b) if !random(a) => Some(scale(slopes(b)?, &|c| if c == num(1.0) { (**a).clone() } else { mul((**a).clone(), c) })),
        Expr::Bin(BinOp::Div, a, b) if !random(b) => Some(scale(slopes(a)?, &|c| div(c, (**b).clone()))),
        _ => None,
    }
}

/// 文字の残った母関数 $E[e^{tX}]$・$E[s^X]$ の式（名前のある分布の、独立な乱数の 1 次式の指数）。
/// 有限になる範囲の外では値なし。式の分からない分布（対数正規など。どの $t>0$ でも有限でないものも）があれば `None`
pub(super) fn exponential(e: &Expr) -> Option<Expr> {
    written(e, true)
}

/// 厳密値の道が微分・級数の係数に使う形: 範囲の場合分けを書かず、母数が 2 進の短い小数の分布と、書き並べた値だけ
pub(super) fn formal(e: &Expr) -> Option<Expr> {
    written(e, false)
}

/// `guarded` なら、有限になる範囲の外を値なしにする
fn written(e: &Expr, guarded: bool) -> Option<Expr> {
    // 前に掛かった、乱数の無い因子
    if let Expr::Bin(BinOp::Mul, a, b) = e {
        if !random(a) {
            return Some(mul((**a).clone(), written(b, guarded)?));
        }
        if !random(b) {
            return Some(mul(written(a, guarded)?, (**b).clone()));
        }
    }
    let (base, exponent) = power(e)?;
    let (rest, terms) = slopes(&exponent)?;
    let natural = matches!(base, Expr::Const(Constant::E));
    let exp = |v: Expr| call(Func::Exp, vec![v]);
    let raised = |c: &Expr| if natural { exp(c.clone()) } else if *c == num(1.0) { base.clone() } else { bin(BinOp::Pow, base.clone(), c.clone()) };
    let one = || num(1.0);
    // 虚数の入った指数（特性関数 E[e^{itX}]）には、範囲が無い
    let complex = crate::parser::uses_i(&exponent) || crate::parser::uses_i(&base);
    let sure = |margin: Expr, v: Expr| if complex || !guarded { v } else { when(Expr::Neg(Box::new(margin)), num(f64::NAN), v) };
    let mut out = if rest == num(0.0) { one() } else { raised(&rest) };
    for (node, c) in &terms {
        if !guarded {
            if let Some(v) = super::closed::values(node) {
                let n = v.len() as f64;
                let sum = v.into_iter().map(|v| if v == 0.0 { one() } else { raised(&mul(super::closed::fraction(v).unwrap_or(num(v)), c.clone())) }).reduce(add)?;
                out = mul(out, div(sum, num(n)));
                continue;
            }
        }
        let law = if guarded { law_of_node(node)?.0 } else { super::closed::named_law(node)? };
        // 指数の係数 θ = c ln b
        let theta = if natural { c.clone() } else { mul(c.clone(), call(Func::Ln, vec![base.clone()])) };
        let square = |v: Expr| bin(BinOp::Pow, v, num(2.0));
        let m = match law {
            Dist::Normal { mean, var } => {
                let half = mul(num(0.5 * var), square(theta.clone()));
                exp(if mean == 0.0 { half } else { add(mul(num(mean), theta.clone()), half) })
            }
            Dist::Exp { rate } => sure(sub(num(rate), theta.clone()), div(num(rate), sub(num(rate), theta.clone()))),
            Dist::Gamma { k, theta: size } => {
                let gap = sub(one(), mul(num(size), theta.clone()));
                sure(gap.clone(), bin(BinOp::Pow, gap, num(-k)))
            }
            Dist::Poisson { rate } => exp(mul(num(rate), sub(raised(c), one()))),
            Dist::Binomial { n, p } => bin(BinOp::Pow, add(num(1.0 - p), mul(num(p), raised(c))), num(n)),
            // $\left(\frac{pz}{1-(1-p)z}\right)^r$（$z=b^c$。$(1-p)z<1$ のとき有限）
            Dist::NegBinomial { r, p } if p > 0.0 => {
                let z = raised(c);
                let gap = sub(one(), mul(num(1.0 - p), z.clone()));
                let one = div(mul(num(p), z), gap.clone());
                let whole = if r == 1.0 { one } else { bin(BinOp::Pow, one, num(r)) };
                if complex || !guarded { whole } else { when(Expr::Neg(Box::new(gap)), num(f64::NAN), whole) }
            }
            Dist::Uniform { a, b } => {
                // 真ん中 m と半分の幅 h: e^{θm} sinh(θh)/(θh)
                let (m, h) = (0.5 * (a + b), 0.5 * (b - a));
                let z = mul(num(h), theta.clone());
                let near = add(one(), div(square(z.clone()), num(6.0)));
                let whole = div(call(Func::Sinh, vec![z.clone()]), z.clone());
                let shape = when(sub(num(1e-5), call(Func::Abs, vec![z])), near, whole);
                let shape = if guarded { shape } else { return None };
                if m == 0.0 { shape } else { mul(exp(mul(num(m), theta.clone())), shape) }
            }
            // 特性関数 E[e^{isX}] = e^{is·at − width|s|}（指数の係数が純虚数のときだけ）
            Dist::Cauchy { at, width } if complex && guarded => {
                let real = call(Func::Abs, vec![call(Func::Re, vec![theta.clone()])]);
                let v = exp(sub(mul(num(at), theta.clone()), mul(num(width), call(Func::Abs, vec![theta]))));
                when(Expr::Neg(Box::new(real)), v, num(f64::NAN))
            }
            // 裾がべきで減る分布では、どの t ≠ 0 でも有限でない（t 分布の特性関数は、ここでは作らない）
            Dist::Cauchy { .. } | Dist::StudentT { .. } if guarded && !complex => when(Expr::Neg(Box::new(call(Func::Abs, vec![theta]))), one(), num(f64::NAN)),
            _ => return None,
        };
        out = if out == num(1.0) { m } else { mul(out, m) };
    }
    Some(out)
}
