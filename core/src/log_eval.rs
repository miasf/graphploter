//! 途中の値だけが f64 をあふれる項の値。$\frac{\binom{2n}{n}}{4^n}$ は $n\ge512$ で $\infty/\infty$ になるが、値は $\frac{1}{\sqrt{\pi n}}$ くらい。
//! 階乗・二項係数・累乗の比で書いた項（$\arcsin$ のべき級数・スターリングの公式）を、大きさの対数で計算し直す

use crate::eval::Params;
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};

/// 値 `sign`·e^`log`
#[derive(Clone, Copy, Debug)]
struct Size {
    sign: f64,
    log: f64,
}

impl Size {
    fn of(v: f64) -> Option<Size> {
        v.is_finite().then(|| Size { sign: if v == 0.0 { 0.0 } else { v.signum() }, log: v.abs().ln() })
    }

    /// ふつうの数（あふれるなら None）
    fn value(self) -> Option<f64> {
        if self.sign == 0.0 {
            return Some(0.0);
        }
        (self.log < 709.0).then(|| self.sign * self.log.exp())
    }

    fn times(self, o: Size, power: f64) -> Size {
        let sign = self.sign * o.sign;
        Size { sign, log: if sign == 0.0 { f64::NEG_INFINITY } else { self.log + power * o.log } }
    }
}

/// 計算の途中の値: あふれていない間は f64 のまま（対数にすると下の桁が落ちる）
#[derive(Clone, Copy)]
enum Part {
    Plain(f64),
    Large(Size),
}

impl Part {
    fn size(self) -> Option<Size> {
        match self {
            Part::Plain(v) => Size::of(v),
            Part::Large(s) => Some(s),
        }
    }

    fn plain(self) -> Option<f64> {
        match self {
            Part::Plain(v) => Some(v),
            Part::Large(s) => s.value(),
        }
    }
}

/// 計算した f64 が、あふれも 0 へのつぶれもしていなければそのまま、していれば大きさの対数で
fn kept(v: f64, by_size: impl FnOnce() -> Option<Size>) -> Option<Part> {
    if v.is_normal() { Some(Part::Plain(v)) } else { by_size().map(Part::Large) }
}

/// $\ln\Gamma(x)$（$x>0$）。大きい $x$ の対数の差（$\binom{2n}n$）で桁が残るように、丸めの幅までの正確さで
fn log_gamma(x: f64) -> f64 {
    if x < 20.0 {
        return crate::special::log_gamma(num_complex::Complex64::new(x, 0.0)).re;
    }
    let y = 1.0 / (x * x);
    let rest = (1.0 / 12.0 - y * (1.0 / 360.0 - y * (1.0 / 1260.0 - y * (1.0 / 1680.0 - y / 1188.0)))) / x;
    (x - 0.5) * x.ln() - x + 0.5 * (2.0 * std::f64::consts::PI).ln() + rest
}

fn part(e: &Expr, var: &str, x: f64, params: &Params) -> Option<Part> {
    let go = |e: &Expr| part(e, var, x, params);
    match e {
        Expr::Num(v) => Some(Part::Plain(*v)),
        Expr::Const(Constant::Pi) => Some(Part::Plain(std::f64::consts::PI)),
        Expr::Const(Constant::E) => Some(Part::Plain(std::f64::consts::E)),
        Expr::Var(v) if v == var => Some(Part::Plain(x)),
        Expr::Var(v) => params.get(v).filter(|p| p.im == 0.0).map(|p| Part::Plain(p.re)),
        Expr::Neg(e) => Some(match go(e)? {
            Part::Plain(v) => Part::Plain(-v),
            Part::Large(s) => Part::Large(Size { sign: -s.sign, ..s }),
        }),
        Expr::Bin(op, a, b) => {
            let (a, b) = (go(a)?, go(b)?);
            match op {
                BinOp::Mul | BinOp::Div => {
                    let power = if *op == BinOp::Mul { 1.0 } else { -1.0 };
                    if let (Part::Plain(u), Part::Plain(v)) = (a, b) {
                        if power < 0.0 && v == 0.0 {
                            return None;
                        }
                        if u == 0.0 || (power > 0.0 && v == 0.0) {
                            return Some(Part::Plain(0.0));
                        }
                        return kept(if power > 0.0 { u * v } else { u / v }, || Some(a.size()?.times(b.size()?, power)));
                    }
                    let (u, v) = (a.size()?, b.size()?);
                    (power > 0.0 || v.sign != 0.0).then(|| Part::Large(u.times(v, power)))
                }
                BinOp::Add | BinOp::Sub => {
                    let turn = if *op == BinOp::Add { 1.0 } else { -1.0 };
                    if let (Some(u), Some(v)) = (a.plain(), b.plain()) {
                        let s = u + turn * v;
                        // 対数から戻した数の差は、打ち消し合うと桁が残らない
                        let exact = matches!((a, b), (Part::Plain(_), Part::Plain(_)));
                        return (exact || s.abs() >= 1e-3 * u.abs().max(v.abs())).then_some(Part::Plain(s)).filter(|_| s.is_finite());
                    }
                    let (u, mut v) = (a.size()?, b.size()?);
                    v.sign *= turn;
                    let (big, small) = if u.log >= v.log { (u, v) } else { (v, u) };
                    let r = 1.0 + big.sign * small.sign * (small.log - big.log).exp();
                    (r >= 1e-3).then(|| Part::Large(Size { sign: big.sign, log: big.log + r.ln() }))
                }
                BinOp::Pow => {
                    let n = b.plain()?;
                    let base = a.size()?;
                    if base.sign == 0.0 {
                        return (n > 0.0).then_some(Part::Plain(0.0));
                    }
                    if base.sign < 0.0 && n.fract() != 0.0 {
                        return None;
                    }
                    let sign = if base.sign < 0.0 && n % 2.0 != 0.0 { -1.0 } else { 1.0 };
                    let direct = a.plain().map_or(f64::NAN, |v| v.powf(n));
                    kept(direct, || Some(Size { sign, log: n * base.log }))
                }
            }
        }
        Expr::Call(f, args) => {
            let v: Vec<Part> = args.iter().map(go).collect::<Option<_>>()?;
            let first = *v.first()?;
            match (f, v.len()) {
                (Func::Exp, 1) => {
                    let t = first.plain()?;
                    kept(t.exp(), || Some(Size { sign: 1.0, log: t }))
                }
                (Func::Ln, 1) => first.size().filter(|s| s.sign > 0.0).map(|s| Part::Plain(s.log)),
                (Func::Abs, 1) => Some(match first {
                    Part::Plain(v) => Part::Plain(v.abs()),
                    Part::Large(s) => Part::Large(Size { sign: s.sign.abs(), ..s }),
                }),
                (Func::Sqrt, 1) => match first {
                    Part::Plain(v) => (v >= 0.0).then(|| Part::Plain(v.sqrt())),
                    Part::Large(s) => (s.sign >= 0.0).then(|| Part::Large(Size { log: 0.5 * s.log, ..s })),
                },
                (Func::Gamma, 1) => {
                    let t = first.plain().filter(|t| *t > 0.0)?;
                    Some(Part::Large(Size { sign: 1.0, log: log_gamma(t) }))
                }
                (Func::NCr, 2) => {
                    let (n, k) = (first.plain()?, v[1].plain()?);
                    (k >= 0.0 && n >= k).then(|| Part::Large(Size { sign: 1.0, log: log_gamma(n + 1.0) - log_gamma(k + 1.0) - log_gamma(n - k + 1.0) }))
                }
                (Func::Sin, 1) => first.plain().map(|t| Part::Plain(t.sin())),
                (Func::Cos, 1) => first.plain().map(|t| Part::Plain(t.cos())),
                _ => None,
            }
        }
        _ => None,
    }
}

/// とても大きい番号 2²⁸・2²⁹・2³⁰ で、式 `e` の絶対値が 1 より大きいまま増え続けていれば、その符号（$\frac{3^n}{n^{25}}$・$\frac{n!}{50^n}$ は、
/// 始めの数十項では 0 に近づいて見える）。大きさを対数で計算できない式・符号の変わる式は None
pub(crate) fn blows_up(e: &Expr, var: &str, params: &Params) -> Option<f64> {
    let at = [28, 29, 30].map(|k| part(e, var, f64::from(1u32 << k), params).and_then(Part::size));
    let [Some(a), Some(b), Some(c)] = at else { return None };
    let grows = a.log > 50.0 && b.log > a.log + 10.0 && c.log > b.log + 10.0;
    (grows && a.sign == b.sign && b.sign == c.sign && c.sign != 0.0).then_some(c.sign)
}

/// `values`（`xs` での式 `e` の値）のうち、数にならなかった所・∞・0（分母だけがあふれると 0 になる）を計算し直す。
/// 計算し直しても数にならない所は、そのまま
pub(crate) fn mend(e: &Expr, var: &str, xs: &[f64], values: &mut [f64], params: &Params) {
    for (v, &x) in values.iter_mut().zip(xs) {
        if (*v == 0.0 || !v.is_finite()) && x.is_finite() {
            if let Some(w) = part(e, var, x, params).and_then(Part::plain) {
                *v = w;
            }
        }
    }
}
