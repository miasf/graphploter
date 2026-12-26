//! 円の上の弧長の積分 $\oint_{\lvert z-c\rvert=r}\frac{K}{\lvert\alpha z+\beta\rvert^{2m}}\lvert dz\rvert$ を、半径・中心・点が文字のままの式に（文書 44）。
//!
//! 点 $p=-\beta/\alpha$ と中心の距離を $\rho$ とすると、円の上で $\lvert z-p\rvert^2=A-B\cos t$（$A=r^2+\rho^2$、$B=2r\rho$）。
//! ルジャンドル多項式のラプラスの積分 $\int_0^{2\pi}\frac{dt}{(A-B\cos t)^m}=\frac{2\pi}{D^m}P_{m-1}\bigl(\frac AD\bigr)$、$D=\sqrt{A^2-B^2}=\lvert r^2-\rho^2\rvert$ から
//!
//! $$\oint_{\lvert z-c\rvert=r}\frac{\lvert dz\rvert}{\lvert z-p\rvert^{2m}}=\frac{2\pi r}{D^m}P_{m-1}\Bigl(\frac{r^2+\rho^2}D\Bigr)$$
//!
//! $m=1$ が $\frac{2\pi r}{\lvert r^2-\rho^2\rvert}$。点が円の上（$D=0$）なら積分は発散し、右の式も値を持たない。$p$ が円の中でも外でも同じ式。

use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};

use super::{bin, num};

/// $m$ の上限（係数が倍精度の整数で正確に書ける所まで）
const MOST: usize = 16;

fn abs(e: Expr) -> Expr {
    Expr::Call(Func::Abs, vec![e])
}

fn power(e: Expr, k: usize) -> Expr {
    if k == 1 { e } else { bin(BinOp::Pow, e, num(k as f64)) }
}

fn times(a: Expr, b: Expr) -> Expr {
    match (&a, &b) {
        (Expr::Num(v), _) if *v == 1.0 => b,
        (_, Expr::Num(v)) if *v == 1.0 => a,
        _ => bin(BinOp::Mul, a, b),
    }
}

/// $\alpha z+\beta$ の $\alpha$ と $\beta$（$\beta$ が無ければ None）
fn line(e: &Expr, z: &str) -> Option<(Expr, Option<Expr>)> {
    let slope = crate::diff::diff(e, z).ok()?;
    if slope.uses_var(z) || slope == Expr::Num(0.0) || !crate::expand::is_polynomial_in(e, z) {
        return None;
    }
    let rest = match e {
        Expr::Var(_) => None,
        _ => Some(e.substitute(&|n| (n == z).then_some(Expr::Num(0.0)))),
    };
    Some((slope, rest))
}

/// 中身を、$z$ の無い因子 $K$ と、分母の $\lvert\alpha z+\beta\rvert^{2m}$ に分ける
struct Parts {
    factor: Expr,
    below: Option<(Expr, usize)>,
}

fn parts(e: &Expr, z: &str) -> Option<Parts> {
    if !e.uses_var(z) {
        return Some(Parts { factor: e.clone(), below: None });
    }
    match e {
        Expr::Neg(a) => parts(a, z).map(|p| Parts { factor: Expr::Neg(Box::new(p.factor)), ..p }),
        Expr::Bin(BinOp::Mul, a, b) => {
            let (a, b) = (parts(a, z)?, parts(b, z)?);
            let below = match (a.below, b.below) {
                (Some((u, j)), Some((v, k))) => (u == v).then_some((u, j + k)).map(Some)?,
                (a, b) => a.or(b),
            };
            Some(Parts { factor: times(a.factor, b.factor), below })
        }
        Expr::Bin(BinOp::Div, a, b) => {
            let top = parts(a, z)?;
            let (c, below) = denominator(b, z)?;
            let below = match (top.below, below) {
                (Some((u, j)), Some((v, k))) => (u == v).then_some((u, j + k)).map(Some)?,
                (a, b) => a.or(b),
            };
            Some(Parts { factor: if c == Expr::Num(1.0) { top.factor } else { bin(BinOp::Div, top.factor, c) }, below })
        }
        Expr::Bin(BinOp::Pow, b, k) => {
            let k = super::literal(k).filter(|k| *k < 0.0 && *k % 2.0 == 0.0)?;
            let Expr::Call(Func::Abs, u) = &**b else { return None };
            Some(Parts { factor: Expr::Num(1.0), below: Some((u.first()?.clone(), (-k / 2.0) as usize)) })
        }
        _ => None,
    }
}

/// 分母: $z$ の無い因子と、$\lvert u\rvert^{2m}$
fn denominator(e: &Expr, z: &str) -> Option<(Expr, Option<(Expr, usize)>)> {
    if !e.uses_var(z) {
        return Some((e.clone(), None));
    }
    match e {
        Expr::Bin(BinOp::Mul, a, b) => {
            let ((c, u), (d, v)) = (denominator(a, z)?, denominator(b, z)?);
            let u = match (u, v) {
                (Some((u, j)), Some((v, k))) => (u == v).then_some((u, j + k)).map(Some)?,
                (a, b) => a.or(b),
            };
            Some((times(c, d), u))
        }
        Expr::Bin(BinOp::Pow, b, k) => {
            let k = super::literal(k).filter(|k| *k > 0.0 && *k % 2.0 == 0.0)?;
            let Expr::Call(Func::Abs, u) = &**b else { return None };
            Some((Expr::Num(1.0), Some((u.first()?.clone(), (k / 2.0) as usize))))
        }
        _ => None,
    }
}

/// $P_n(x)$ の係数の $2^n$ 倍（整数。低い次数から）
fn legendre(n: usize) -> Vec<f64> {
    // P_n(x) = 2^{-n} Σ_k (−1)^k C(n,k) C(2n−2k,n) x^{n−2k}
    let choose = |n: usize, k: usize| (0..k).fold(1.0f64, |c, j| c * (n - j) as f64 / (j + 1) as f64).round();
    let mut c = vec![0.0; n + 1];
    for k in 0..=n / 2 {
        c[n - 2 * k] = if k % 2 == 0 { 1.0 } else { -1.0 } * choose(n, k) * choose(2 * n - 2 * k, n);
    }
    c
}

/// `@intset((z),abs(z-c)=r; {absd_z})(中身)` の、文字のままの値。この形でなければ None
pub(super) fn closed(args: &[Expr]) -> Option<Expr> {
    let [Expr::Var(z), Expr::Op { op: rel, args: sides }, Expr::Op { op: mark, args: none }, body] = args else { return None };
    let ([Expr::Call(Func::Abs, inside), r], "rel:=", true) = (sides.as_slice(), rel.as_str(), none.is_empty()) else { return None };
    if mark.strip_prefix("mode:absd_") != Some(z.as_str()) || r.uses_var(z) {
        return None;
    }
    let (one, shift) = line(inside.first()?, z)?;
    if one != Expr::Num(1.0) {
        return None;
    }
    // 円の上では |z − c| = r
    let on = &inside[0];
    let body = &body.rewrite(&|e| matches!(e, Expr::Call(Func::Abs, a) if a.len() == 1 && a[0] == *on).then(|| r.clone()));
    let Parts { factor, below } = parts(body, z)?;
    let around = times(times(bin(BinOp::Mul, num(2.0), Expr::Const(Constant::Pi)), r.clone()), factor);
    let Some((u, m)) = below else { return Some(around) };
    if m > MOST {
        return None;
    }
    let (slope, rest) = line(&u, z)?;
    // p − c（p = −β/α、c = −shift）
    let p = rest.map(|b| Expr::Neg(Box::new(if slope == Expr::Num(1.0) { b } else { bin(BinOp::Div, b, slope.clone()) })));
    let apart = match (p, shift) {
        (Some(p), Some(s)) => bin(BinOp::Add, p, s),
        (Some(p), None) => p,
        (None, Some(s)) => s,
        (None, None) => Expr::Num(0.0),
    };
    let (near, far) = (power(r.clone(), 2), power(abs(apart), 2));
    let size = abs(bin(BinOp::Sub, near.clone(), far.clone()));
    // P_{m−1}(A/D)/D^m = 2^{1−m} Σ_j c_j A^j / D^{m+j}
    let total = bin(BinOp::Add, near, far);
    let terms = legendre(m - 1).into_iter().enumerate().filter(|(_, c)| *c != 0.0).map(|(j, c)| {
        let top = if j == 0 { num(c) } else { times(num(c), power(total.clone(), j)) };
        bin(BinOp::Div, top, power(size.clone(), m + j))
    });
    let sum = super::sum(terms);
    let scale = 2f64.powi(m as i32 - 1);
    let sum = if scale == 1.0 { sum } else { bin(BinOp::Div, sum, num(scale)) };
    let whole = times(around, sum);
    // |αz + β|^{2m} = |α|^{2m} |z − p|^{2m}
    Some(if slope == Expr::Num(1.0) { whole } else { bin(BinOp::Div, whole, power(abs(slope), 2 * m)) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legendre_polynomials() {
        assert_eq!(legendre(0), [1.0]);
        assert_eq!(legendre(1), [0.0, 2.0]);
        // P₂ = (3x² − 1)/2、P₃ = (5x³ − 3x)/2
        assert_eq!(legendre(2), [-2.0, 0.0, 6.0]);
        assert_eq!(legendre(3), [0.0, -12.0, 0.0, 20.0]);
    }
}
