//! 端が無限大でもよい区間の計算: 1 変数の式 $g(x)$ の、$[a,b]$（$a=-\infty$・$b=\infty$ も）での値の範囲。
//!
//! 描画に使う [`crate::interval`] は、端が無限大なら何も答えない。ここは「ある所から先に解が無い」「傾きがどこまで行っても 1 以上」
//! のような、限りの無い側の話のための計算。
//!
//! - $c\,x^a e^{bx}$ の形（積・商・累乗）は 1 つにまとめ、極値 $x=-a/b$ と両端（無限大では極限）から範囲をちょうど出す
//! - 答えがあれば、$g$ は区間の内側のどこでも定義されて連続。言えなければ None
//! - 端は、丸めの分だけ外へ広げる。ちょうどの和（$1-1$ など）は広げない

use crate::eval::Params;
use crate::functions::Func;
use crate::interval::{self, Interval};
use crate::parser::{BinOp, Constant, Expr};

/// 計算の形に直した式
#[derive(Debug, Clone)]
pub(super) enum Wide {
    /// $c\,x^a e^{bx}$
    Mono(f64, i32, f64),
    Add(Box<Wide>, Box<Wide>),
    Mul(Box<Wide>, Box<Wide>),
    /// 1/g
    Under(Box<Wide>),
    /// 整数乗
    Power(Box<Wide>, i32),
    /// 0 以上の数の実数乗
    Root(Box<Wide>, f64),
    Call(Func, Box<Wide>),
}

type Span = (f64, f64);

/// 丸めの分だけ外へ（0 と無限大はそのまま）
fn out((lo, hi): Span) -> Option<Span> {
    let pad = |v: f64| if v.is_finite() { 1e-14 * v.abs() } else { 0.0 };
    (lo <= hi).then(|| (lo - pad(lo), hi + pad(hi)))
}

/// 和の端。丸めが無ければそのまま
fn plus(a: f64, b: f64, way: f64) -> f64 {
    let s = a + b;
    if s.is_nan() {
        return way * f64::INFINITY;
    }
    let back = s - a;
    let lost = (a - (s - back)) + (b - back);
    if s.is_infinite() || lost == 0.0 { s } else { s + way * 1e-15 * (a.abs() + b.abs()) }
}

/// 端どうしの積（0 と無限大の積は、片方がずっと 0 なので 0）
fn times(a: f64, b: f64) -> f64 {
    if a == 0.0 || b == 0.0 { 0.0 } else { a * b }
}

impl Wide {
    pub(super) fn new(e: &Expr, var: &str, params: &Params) -> Option<Wide> {
        let go = |e: &Expr| Wide::new(e, var, params).map(Box::new);
        if !e.uses_var(var) {
            return super::orbits::value(e, params).map(|c| Wide::Mono(c, 0, 0.0));
        }
        let node = match e {
            Expr::Var(_) => Wide::Mono(1.0, 1, 0.0),
            Expr::Neg(a) => Wide::Mul(Box::new(Wide::Mono(-1.0, 0, 0.0)), go(a)?),
            Expr::Bin(BinOp::Add, a, b) => Wide::Add(go(a)?, go(b)?),
            Expr::Bin(BinOp::Sub, a, b) => Wide::Add(go(a)?, Box::new(Wide::Mul(Box::new(Wide::Mono(-1.0, 0, 0.0)), go(b)?).packed())),
            Expr::Bin(BinOp::Mul, a, b) => Wide::Mul(go(a)?, go(b)?),
            Expr::Bin(BinOp::Div, a, b) => Wide::Mul(go(a)?, Box::new(Wide::Under(go(b)?).packed())),
            Expr::Bin(BinOp::Pow, a, b) if !b.uses_var(var) => {
                let n = super::orbits::value(b, params)?;
                if n.fract() == 0.0 && n.abs() <= 1024.0 { Wide::Power(go(a)?, n as i32) } else { Wide::Root(go(a)?, n) }
            }
            Expr::Bin(BinOp::Pow, a, b) if !a.uses_var(var) => {
                let k = if matches!(**a, Expr::Const(Constant::E)) { 1.0 } else { super::orbits::value(a, params).filter(|v| *v > 0.0)?.ln() };
                Wide::Call(Func::Exp, Box::new(Wide::Mul(Box::new(Wide::Mono(k, 0, 0.0)), go(b)?).packed()))
            }
            Expr::Call(f, v) => {
                let [a] = v.as_slice() else { return None };
                use Func::*;
                if !matches!(f, Exp | Ln | Log10 | Sqrt | Sin | Cos | Sinh | Cosh | Tanh | Atan | Asinh | Abs) {
                    return None;
                }
                Wide::Call(*f, go(a)?)
            }
            _ => return None,
        };
        Some(node.packed())
    }

    /// $c\,x^a e^{bx}$ にまとまるなら、まとめる
    fn packed(self) -> Wide {
        use Wide::*;
        let m = match &self {
            Mul(a, b) => match (&**a, &**b) {
                (Mono(c, p, r), Mono(d, q, s)) => Some((c * d, p + q, r + s)),
                _ => None,
            },
            Under(a) => match **a {
                Mono(c, p, r) if c != 0.0 => Some((1.0 / c, -p, -r)),
                _ => None,
            },
            Power(a, n) => match **a {
                Mono(c, p, r) if *n != 0 => Some((c.powi(*n), p * n, r * f64::from(*n))),
                _ => None,
            },
            Call(Func::Exp, a) => a.linear().map(|(k, c)| (c.exp(), 0, k)),
            _ => None,
        };
        match m {
            Some((c, p, r)) if c.is_finite() && r.is_finite() => Mono(c, p, r),
            _ => self,
        }
    }

    /// $kx+c$ なら (k, c)
    pub(super) fn linear(&self) -> Option<(f64, f64)> {
        match self {
            Wide::Mono(c, 0, 0.0) => Some((0.0, *c)),
            Wide::Mono(c, 1, 0.0) => Some((*c, 0.0)),
            Wide::Add(a, b) => {
                let ((k, c), (l, d)) = (a.linear()?, b.linear()?);
                Some((k + l, c + d))
            }
            Wide::Mul(a, b) => match (a.linear()?, b.linear()?) {
                ((0.0, c), (k, d)) | ((k, d), (0.0, c)) => Some((c * k, c * d)),
                _ => None,
            },
            _ => None,
        }
    }

    /// 区間 [lo, hi] での値の範囲
    pub(super) fn over(&self, lo: f64, hi: f64) -> Option<Span> {
        crate::effort::pay(1).ok()?;
        match self {
            Wide::Mono(c, a, b) => mono(*c, *a, *b, lo, hi),
            Wide::Add(p, q) => {
                let (p, q) = (p.over(lo, hi)?, q.over(lo, hi)?);
                Some((plus(p.0, q.0, -1.0), plus(p.1, q.1, 1.0)))
            }
            Wide::Mul(p, q) => {
                let (p, q) = (p.over(lo, hi)?, q.over(lo, hi)?);
                let v = [times(p.0, q.0), times(p.0, q.1), times(p.1, q.0), times(p.1, q.1)];
                out((v.iter().copied().fold(f64::INFINITY, f64::min), v.iter().copied().fold(f64::NEG_INFINITY, f64::max)))
            }
            Wide::Under(p) => under(p.over(lo, hi)?),
            Wide::Power(p, n) => {
                let (a, b) = p.over(lo, hi)?;
                let up = |(a, b): Span, n: i32| {
                    let (l, h) = (a.powi(n), b.powi(n));
                    if n % 2 == 1 {
                        out((l, h))
                    } else {
                        out((if a <= 0.0 && b >= 0.0 { 0.0 } else { l.min(h) }, l.max(h)))
                    }
                };
                match n {
                    0 => Some((1.0, 1.0)),
                    n if *n > 0 => up((a, b), *n),
                    n => under(up((a, b), -n)?),
                }
            }
            Wide::Root(p, r) => {
                let (a, b) = p.over(lo, hi)?;
                if a < 0.0 {
                    return None;
                }
                let v = out((a.powf(r.abs()), b.powf(r.abs())))?;
                if *r > 0.0 { Some(v) } else { under(v) }
            }
            Wide::Call(f, p) => call(*f, p.over(lo, hi)?),
        }
    }
}

/// 1/[a, b]。0 が内側にあれば言えない。端がちょうど 0 なら、そちらは無限大
fn under((a, b): Span) -> Option<Span> {
    if a < 0.0 && b > 0.0 || a == 0.0 && b == 0.0 {
        return None;
    }
    out((if b == 0.0 { f64::NEG_INFINITY } else { 1.0 / b }, if a == 0.0 { f64::INFINITY } else { 1.0 / a }))
}

/// $c\,x^a e^{bx}$ の、両端と、間にある極値・0 からの範囲
fn mono(c: f64, a: i32, b: f64, lo: f64, hi: f64) -> Option<Span> {
    if c == 0.0 {
        return Some((0.0, 0.0));
    }
    if a < 0 && lo < 0.0 && hi > 0.0 {
        return None;
    }
    // x の側から近づくときの値。`way` は区間の中へ向かう向き
    let at = |x: f64, way: f64| -> f64 {
        let odd = if a % 2 != 0 && (x < 0.0 || x == 0.0 && way < 0.0) { -1.0 } else { 1.0 };
        if x == 0.0 {
            return match a {
                0 => 1.0,
                a if a > 0 => 0.0,
                _ => odd * f64::INFINITY,
            };
        }
        if x.is_infinite() {
            let grows = b * x.signum();
            return if grows > 0.0 || b == 0.0 && a > 0 {
                odd * f64::INFINITY
            } else if grows < 0.0 || a < 0 {
                0.0
            } else {
                1.0
            };
        }
        // 途中であふれないように、大きいときは対数で
        let v = x.powi(a) * (b * x).exp();
        if v.is_finite() && v != 0.0 { v } else { odd * (f64::from(a) * x.abs().ln() + b * x).exp() }
    };
    let mut v = vec![at(lo, 1.0), at(hi, -1.0)];
    if a > 0 && lo < 0.0 && hi > 0.0 {
        v.push(0.0);
    }
    if a != 0 && b != 0.0 {
        let top = -f64::from(a) / b;
        if lo < top && top < hi {
            v.push(at(top, 1.0));
        }
    }
    let span = (v.iter().copied().fold(f64::INFINITY, f64::min), v.iter().copied().fold(f64::NEG_INFINITY, f64::max));
    let (p, q) = if c > 0.0 { (c * span.0, c * span.1) } else { (c * span.1, c * span.0) };
    // 変数そのもの・定数は丸めない。b の丸めは、肩が大きいほど効く
    if c.abs() == 1.0 && a == 1 && b == 0.0 || a == 0 && b == 0.0 && c.fract() == 0.0 {
        return Some((p, q));
    }
    let far = [lo, hi].iter().filter(|x| x.is_finite()).fold(0.0f64, |m, x| m.max((b * x).abs()));
    let pad = |v: f64| if v.is_finite() { 1e-13 * (1.0 + far) * v.abs() } else { 0.0 };
    Some((p - pad(p), q + pad(q)))
}

fn call(f: Func, (a, b): Span) -> Option<Span> {
    use Func::*;
    let rising = |g: fn(f64) -> f64| out((g(a), g(b)));
    match f {
        Exp => rising(f64::exp),
        Sinh => rising(f64::sinh),
        Asinh => rising(f64::asinh),
        Atan => rising(f64::atan),
        Tanh => rising(f64::tanh),
        // 端がちょうど 0 なら −∞
        Ln if a >= 0.0 && b > 0.0 => rising(f64::ln),
        Log10 if a >= 0.0 && b > 0.0 => rising(f64::log10),
        Sqrt if a >= 0.0 => rising(f64::sqrt),
        Abs => Some(if a >= 0.0 { (a, b) } else if b <= 0.0 { (-b, -a) } else { (0.0, b.max(-a)) }),
        Cosh => {
            let (p, q) = call(Abs, (a, b))?;
            out((p.cosh(), q.cosh())).map(|(p, q)| (p.max(1.0), q))
        }
        Sin | Cos => {
            if !(a.is_finite() && b.is_finite()) || b - a >= std::f64::consts::TAU {
                return Some((-1.0, 1.0));
            }
            let i = Interval::new(a, b);
            let v = if f == Sin { interval::sin(i) } else { interval::cos(i) }?;
            Some((v.lo.max(-1.0), v.hi.min(1.0)))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn range(e: &str, lo: f64, hi: f64) -> Option<Span> {
        Wide::new(&crate::parser::parse(e).unwrap(), "x", &Params::new())?.over(lo, hi)
    }

    #[test]
    fn rays() {
        let inf = f64::INFINITY;
        let near = |v: Option<Span>, p: f64, q: f64| {
            let (a, b) = v.unwrap();
            let same = |u: f64, w: f64| u == w || (u - w).abs() <= 1e-9 * (1.0 + w.abs());
            assert!(same(a, p) && same(b, q), "{a} {b} / {p} {q}");
        };
        near(range("e^(x)-1", 0.0, inf), 0.0, inf);
        near(range("e^(x)", -inf, 0.0), 0.0, 1.0);
        near(range("x*e^(-x)", 2.0, inf), 0.0, 2.0 * (-2f64).exp());
        near(range("x*e^(-x)", 0.0, inf), 0.0, (-1f64).exp());
        near(range("x^2*e^(x)", -inf, 0.0), 0.0, 4.0 * (-2f64).exp());
        near(range("1/x", 2.0, inf), 0.0, 0.5);
        near(range("1/x", -inf, 0.0), -inf, 0.0);
        near(range("ln(x)", 0.0, 1.0), -inf, 0.0);
        near(range("cos(x)-1", -inf, inf), -2.0, 0.0);
        near(range("2^(x)/x^3", 100.0, inf), 100f64.exp2() / 1e6, inf);
        assert!(range("1/x", -1.0, inf).is_none());
        assert!(range("ln(x)", -1.0, inf).is_none());
        assert!(range("1/(x^2-1)", 0.0, inf).is_none());
    }

    /// 範囲の中に、点での値がいつも入る
    #[test]
    fn points_lie_inside() {
        let mut seed = 7u64;
        let mut next = || {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (seed >> 33) as f64 / (1u64 << 31) as f64
        };
        for e in ["x^3-2x+1", "e^(x)-x-2", "x^2*e^(-x)-x", "sin(x)/(1+x^2)", "sqrt(x^2+1)-x", "ln(x^2+1)*cos(x)", "tanh(x)-atan(x)", "2^(x)-x^2", "abs(x-1)/(e^(x)+1)"] {
            let g = Wide::new(&crate::parser::parse(e).unwrap(), "x", &Params::new()).unwrap();
            let p = crate::eval::Program::compile_with(&crate::parser::parse(e).unwrap(), &["x"], &Params::new()).unwrap();
            for _ in 0..500 {
                let a = 20.0 * next() - 10.0;
                let b = a + 10.0 * next() * next();
                let x = a + (b - a) * next();
                let mut v = [0.0];
                p.eval_batch_real(&[&[x]], &mut v);
                for (lo, hi) in [(a, b), (a, f64::INFINITY), (f64::NEG_INFINITY, b)] {
                    let (l, h) = g.over(lo, hi).unwrap();
                    assert!(l <= v[0] && v[0] <= h, "{e} [{lo}, {hi}] {x}: {} not in {l} {h}", v[0]);
                }
            }
        }
    }
}
