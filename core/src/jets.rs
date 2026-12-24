//! 式のテイラー係数 $\frac{f^{(k)}}{k!}$ の、区間での値（文書 41 の CG1）。導関数の式を作らずに、係数の漸化式で計算する（式が長くならず、
//! 根号・割り算でも、区間の全部で定義されていて何回でも微分できることが分かる）。[`crate::selfsimilar`] の積分の誤差の限界に使う。
//!
//! 数は、丸めの分だけ外へ広げた区間 [`Range`]。知らない関数・区間の中で定義されないか微分できない所があるものは `None`

use crate::eval::Params;
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};

/// 閉区間（両端は有限）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Range {
    pub lo: f64,
    pub hi: f64,
}

/// 計算 1 回の丸めを外へ広げる
fn wide(lo: f64, hi: f64) -> Option<Range> {
    (lo.is_finite() && hi.is_finite()).then(|| Range { lo: lo.next_down(), hi: hi.next_up() })
}

/// 関数の値（ライブラリの誤差は数 ulp とみて、多めに広げる）
fn loose(lo: f64, hi: f64) -> Option<Range> {
    let by = |v: f64| 4.0 * f64::EPSILON * v.abs() + f64::MIN_POSITIVE;
    wide(lo - by(lo), hi + by(hi))
}

impl Range {
    pub fn point(v: f64) -> Range {
        Range { lo: v, hi: v }
    }

    pub fn mid(&self) -> f64 {
        0.5 * self.lo + 0.5 * self.hi
    }

    /// 真ん中からの幅
    pub fn radius(&self) -> f64 {
        (0.5 * (self.hi - self.lo)).next_up()
    }

    pub fn size(&self) -> f64 {
        self.lo.abs().max(self.hi.abs())
    }

    fn add(self, o: Range) -> Option<Range> {
        wide(self.lo + o.lo, self.hi + o.hi)
    }

    fn neg(self) -> Range {
        Range { lo: -self.hi, hi: -self.lo }
    }

    fn sub(self, o: Range) -> Option<Range> {
        self.add(o.neg())
    }

    fn mul(self, o: Range) -> Option<Range> {
        let all = [self.lo * o.lo, self.lo * o.hi, self.hi * o.lo, self.hi * o.hi];
        wide(all.iter().copied().fold(f64::INFINITY, f64::min), all.iter().copied().fold(f64::NEG_INFINITY, f64::max))
    }

    fn div(self, o: Range) -> Option<Range> {
        if o.lo <= 0.0 && o.hi >= 0.0 {
            return None;
        }
        self.mul(wide(1.0 / o.hi, 1.0 / o.lo)?)
    }

    fn times(self, k: f64) -> Option<Range> {
        self.mul(Range::point(k))
    }
}

type Jet = Vec<Range>;

const ZERO: Range = Range { lo: 0.0, hi: 0.0 };

fn constant(r: Range, n: usize) -> Jet {
    let mut out = vec![ZERO; n + 1];
    out[0] = r;
    out
}

fn product(a: &Jet, b: &Jet) -> Option<Jet> {
    (0..a.len()).map(|k| (0..=k).try_fold(ZERO, |s, j| if a[j] == ZERO || b[k - j] == ZERO { Some(s) } else { s.add(a[j].mul(b[k - j])?) })).collect()
}

fn quotient(a: &Jet, b: &Jet) -> Option<Jet> {
    let mut out: Jet = Vec::with_capacity(a.len());
    for k in 0..a.len() {
        let rest = (1..=k).try_fold(a[k], |s, j| if b[j] == ZERO { Some(s) } else { s.sub(b[j].mul(out[k - j])?) })?;
        out.push(rest.div(b[0])?);
    }
    Some(out)
}

/// 導関数が $f'=u'g$ となる関数（`g` の係数は `f` の低い係数から決まる）の係数: $kf_k=\sum_jju_jg_{k-j}$
fn integrated(first: Range, u: &Jet, mut g: impl FnMut(usize, &Jet) -> Option<Range>) -> Option<Jet> {
    let mut out = vec![first];
    let mut other: Jet = Vec::new();
    for k in 1..u.len() {
        other.push(g(k - 1, &out)?);
        let sum = (1..=k).try_fold(ZERO, |s, j| if u[j] == ZERO { Some(s) } else { s.add(u[j].times(j as f64)?.mul(other[k - j])?) })?;
        out.push(sum.div(Range::point(k as f64))?);
    }
    Some(out)
}

fn exp(u: &Jet) -> Option<Jet> {
    integrated(loose(u[0].lo.exp(), u[0].hi.exp())?, u, |k, f| Some(f[k]))
}

fn ln(u: &Jet) -> Option<Jet> {
    if u[0].lo <= 0.0 {
        return None;
    }
    let one = quotient(&constant(Range::point(1.0), u.len() - 1), u)?;
    integrated(loose(u[0].lo.ln(), u[0].hi.ln())?, u, |k, _| Some(one[k]))
}

fn atan(u: &Jet) -> Option<Jet> {
    let mut below = product(u, u)?;
    below[0] = below[0].add(Range::point(1.0))?;
    let one = quotient(&constant(Range::point(1.0), u.len() - 1), &below)?;
    integrated(loose(u[0].lo.atan(), u[0].hi.atan())?, u, |k, _| Some(one[k]))
}

/// $\sin u$・$\cos u$
fn waves(u: &Jet) -> Option<(Jet, Jet)> {
    let (sin, cos) = (wave(u[0], std::f64::consts::FRAC_PI_2, f64::sin)?, wave(u[0], 0.0, f64::cos)?);
    let (mut s, mut c) = (vec![sin], vec![cos]);
    for k in 1..u.len() {
        let sum = |g: &Jet| (1..=k).try_fold(ZERO, |a, j| if u[j] == ZERO { Some(a) } else { a.add(u[j].times(j as f64)?.mul(g[k - j])?) })?.div(Range::point(k as f64));
        let (p, q) = (sum(&c)?, sum(&s)?.neg());
        s.push(p);
        c.push(q);
    }
    Some((s, c))
}

/// 波の値の範囲。`top` は、値が 1 になる点の 1 つ
fn wave(r: Range, top: f64, f: fn(f64) -> f64) -> Option<Range> {
    use std::f64::consts::{PI, TAU};
    // 大きな引数では、山の位置の丸めが効くので決めない
    if r.size() > 1e9 {
        return None;
    }
    let near = 1e-6;
    let holds = |at: f64| ((r.lo - near - at) / TAU).ceil() * TAU + at <= r.hi + near;
    let (a, b) = (f(r.lo), f(r.hi));
    let hi = if holds(top) { 1.0 } else { a.max(b) };
    let lo = if holds(top + PI) { -1.0 } else { a.min(b) };
    loose(lo, hi)
}

/// $u^c$（c は数）。整数乗のほかは $u>0$ の所だけ
fn power(u: &Jet, c: f64) -> Option<Jet> {
    if c.fract() == 0.0 && c.abs() <= 64.0 {
        let (mut out, mut base, mut n) = (constant(Range::point(1.0), u.len() - 1), u.clone(), c.abs() as u32);
        while n > 0 {
            if n & 1 == 1 {
                out = product(&out, &base)?;
            }
            n >>= 1;
            if n > 0 {
                base = product(&base, &base)?;
            }
        }
        return if c < 0.0 { quotient(&constant(Range::point(1.0), u.len() - 1), &out) } else { Some(out) };
    }
    if u[0].lo <= 0.0 {
        return None;
    }
    let (a, b) = (u[0].lo.powf(c), u[0].hi.powf(c));
    let mut out = vec![loose(a.min(b), a.max(b))?];
    // k u₀ f_k = Σ_{j ≥ 1} (jc − (k − j)) u_j f_{k−j}
    for k in 1..u.len() {
        let sum = (1..=k).try_fold(ZERO, |s, j| {
            if u[j] == ZERO {
                return Some(s);
            }
            let w = wide(j as f64 * c - (k - j) as f64, j as f64 * c - (k - j) as f64)?;
            s.add(w.mul(u[j])?.mul(out[k - j])?)
        })?;
        out.push(sum.div(u[0].times(k as f64)?)?);
    }
    Some(out)
}

/// 区間 `at` のどの点でも成り立つ、`e`（変数 `v`）のテイラー係数 $f_0,\dots,f_n$
pub fn jet(e: &Expr, v: &str, at: Range, n: usize, params: &Params) -> Option<Jet> {
    let go = |e: &Expr| jet(e, v, at, n, params);
    let value = |e: &Expr| if e.uses_var(v) { None } else { go(e).map(|j| j[0]) };
    Some(match e {
        // 2 進で割り切れない小数・分数は、丸めの分だけ広げる
        Expr::Num(x) => constant(if x.fract() == 0.0 { Range::point(*x) } else { wide(*x, *x)? }, n),
        Expr::Const(Constant::Pi) => constant(wide(std::f64::consts::PI, std::f64::consts::PI)?, n),
        Expr::Const(Constant::E) => constant(wide(std::f64::consts::E, std::f64::consts::E)?, n),
        Expr::Var(name) if name == v => {
            let mut out = constant(at, n);
            if n > 0 {
                out[1] = Range::point(1.0);
            }
            out
        }
        Expr::Var(name) => {
            let p = params.get(name).filter(|p| p.im == 0.0)?;
            constant(Range::point(p.re), n)
        }
        Expr::Neg(a) => go(a)?.into_iter().map(Range::neg).collect(),
        Expr::Bin(op, a, b) => match op {
            BinOp::Add => go(a)?.into_iter().zip(go(b)?).map(|(a, b)| a.add(b)).collect::<Option<_>>()?,
            BinOp::Sub => go(a)?.into_iter().zip(go(b)?).map(|(a, b)| a.sub(b)).collect::<Option<_>>()?,
            BinOp::Mul => product(&go(a)?, &go(b)?)?,
            BinOp::Div => quotient(&go(a)?, &go(b)?)?,
            BinOp::Pow => match value(b) {
                Some(c) if c.lo == c.hi => power(&go(a)?, c.lo)?,
                // 丸めた指数・指数に変数: e^{b ln a}
                _ => match &**a {
                    Expr::Const(Constant::E) => exp(&go(b)?)?,
                    a => exp(&product(&go(b)?, &ln(&go(a)?)?)?)?,
                },
            },
        },
        Expr::Call(f, args) => {
            let [a] = args.as_slice() else { return None };
            let u = go(a)?;
            match f {
                Func::Exp => exp(&u)?,
                Func::Ln => ln(&u)?,
                Func::Sqrt => power(&u, 0.5)?,
                Func::Sin => waves(&u)?.0,
                Func::Cos => waves(&u)?.1,
                Func::Tan => {
                    let (s, c) = waves(&u)?;
                    quotient(&s, &c)?
                }
                Func::Atan => atan(&u)?,
                Func::Sinh | Func::Cosh => {
                    let (p, q) = (exp(&u)?, exp(&u.iter().map(|r| r.neg()).collect())?);
                    let both = p.into_iter().zip(q).map(|(p, q)| if *f == Func::Sinh { p.sub(q) } else { p.add(q) }?.times(0.5));
                    both.collect::<Option<_>>()?
                }
                Func::Abs if u[0].lo > 0.0 => u,
                Func::Abs if u[0].hi < 0.0 => u.into_iter().map(Range::neg).collect(),
                _ => return None,
            }
        }
        _ => return None,
    })
}

/// 区間 `at` の上の値の範囲（連続なことだけが要る所。0 を含む区間の √ も）
pub fn range(e: &Expr, v: &str, at: Range, params: &Params) -> Option<Range> {
    if let Expr::Call(Func::Sqrt, a) = e {
        let u = range(&a[0], v, at, params).filter(|u| u.hi >= 0.0)?;
        // 丸めの分だけ負にはみ出した端は 0
        return (u.lo >= -1e-12).then(|| loose(u.lo.max(0.0).sqrt(), u.hi.sqrt()))?;
    }
    let go = |e: &Expr| range(e, v, at, params);
    match e {
        Expr::Neg(a) => Some(go(a)?.neg()),
        Expr::Bin(BinOp::Add, a, b) => go(a)?.add(go(b)?),
        Expr::Bin(BinOp::Sub, a, b) => go(a)?.sub(go(b)?),
        Expr::Bin(BinOp::Mul, a, b) => go(a)?.mul(go(b)?),
        Expr::Bin(BinOp::Div, a, b) => go(a)?.div(go(b)?),
        e => jet(e, v, at, 0, params).map(|j| j[0]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coefficients_enclose_the_true_ones() {
        let params = Params::new();
        let at = |f: &str, x: f64| jet(&crate::parser::parse(f).unwrap(), "x", Range::point(x), 4, &params).unwrap();
        for (f, x, want) in [
            ("x^3-2x", 1.0, [-1.0, 1.0, 3.0, 1.0, 0.0]),
            ("1/(1-x)", 0.0, [1.0, 1.0, 1.0, 1.0, 1.0]),
            ("sqrt(x)", 1.0, [1.0, 0.5, -0.125, 0.0625, -0.0390625]),
            ("e^(2x)", 0.0, [1.0, 2.0, 2.0, 4.0 / 3.0, 2.0 / 3.0]),
            ("ln(1+x)", 0.0, [0.0, 1.0, -0.5, 1.0 / 3.0, -0.25]),
            ("sin(x)", 0.0, [0.0, 1.0, 0.0, -1.0 / 6.0, 0.0]),
            ("cos(x)", 0.0, [1.0, 0.0, -0.5, 0.0, 1.0 / 24.0]),
            ("arctan(x)", 0.0, [0.0, 1.0, 0.0, -1.0 / 3.0, 0.0]),
            ("2^x", 0.0, [1.0, 2f64.ln(), 2f64.ln().powi(2) / 2.0, 2f64.ln().powi(3) / 6.0, 2f64.ln().powi(4) / 24.0]),
        ] {
            for (r, w) in at(f, x).iter().zip(want) {
                assert!(r.lo <= w + 1e-15 && w - 1e-15 <= r.hi && r.radius() < 1e-13, "{f}: {r:?} ≠ {w}");
            }
        }
    }

    #[test]
    fn ranges_hold_on_the_whole_interval() {
        let params = Params::new();
        let f = crate::parser::parse("sin(3x)/(1+x^2)+sqrt(x)").unwrap();
        let r = jet(&f, "x", Range { lo: 0.5, hi: 0.6 }, 3, &params).unwrap();
        for k in 0..=20 {
            let p = jet(&f, "x", Range::point(0.5 + 0.005 * f64::from(k)), 3, &params).unwrap();
            assert!(r.iter().zip(&p).all(|(r, p)| r.lo <= p.lo && p.hi <= r.hi));
        }
        // 定義されない・微分できない所のある区間
        for f in ["1/x", "sqrt(x)", "abs(x)", "ln(x)", "floor(x)"] {
            assert!(jet(&crate::parser::parse(f).unwrap(), "x", Range { lo: -0.1, hi: 0.1 }, 1, &params).is_none(), "{f}");
        }
        let wave = jet(&crate::parser::parse("sin(x)").unwrap(), "x", Range { lo: 1.0, hi: 2.0 }, 0, &params).unwrap()[0];
        assert!(wave.hi >= 1.0 && wave.lo > 0.8);
    }
}
