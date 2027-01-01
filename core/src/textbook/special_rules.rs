//! 特殊関数の公式（∀ を書かない）: $\Gamma(s)\Gamma(1-s)=\frac\pi{\sin\pi s}$・$B(p,q)=\frac{\Gamma(p)\Gamma(q)}{\Gamma(p+q)}$・
//! $\zeta(s)\Gamma(s)=\int_0^\infty\frac{x^{s-1}}{e^x-1}dx$・$P_n(x)=\frac1{2^nn!}\frac{d^n}{dx^n}(x^2-1)^n$・$\operatorname{dn}^2+m\operatorname{sn}^2=1$。
//! 自分で決めた名前 $G(s)=\int_0^\infty t^{s-1}e^{-t}dt$・$K(k)=\int_0^{\pi/2}\dots$ も、行の右辺を入れて同じ道で。
//!
//! 両辺を、つぎの決まった形にそろえて比べる（[`Rules::normal`]）。
//! - 積分・級数・$n$ 回の導関数は、特殊関数の値に（[`super::special_forms`]）
//! - $B$ と階乗は $\Gamma$ に。$\Gamma(u)$ は、$\Gamma(u+1)=u\Gamma(u)$・相反公式・2 倍の公式で、$u$ の文字の係数が正、数の項が $(0,1]$ の値だけに
//! - $\zeta(1-s)$ は関数等式で $\zeta(s)$ に。$\eta(s)=(1-2^{1-s})\zeta(s)$。$\psi(u+1)=\psi(u)+\frac1u$
//! - $P_n(-x)$・$H_n(-x)$・$J_{-n}(x)$ は符号を前に。$P_n(1)=1$・$T_n(\cos\theta)=\cos n\theta$ など
//!
//! 差が 0 なら真。「偽」は、そろえた両辺の値が、いくつかの点ではっきり違うときだけ。$x,y,z$ だけの式で成り立たないものは、方程式の図のまま

use fieldnum::trees::CollectTree as _;
use std::cell::RefCell;
use std::collections::BTreeMap;

use super::chance::poly::{self, Frac, Poly};
use super::inner_products::told;
use super::{special_forms, Read, Sheet};
use crate::exact::num::Rat;
use crate::exact::vanish::{self, Zero};
use crate::functions::Func;
use crate::parser::{parse_with, BinOp, Constant, Expr};
use crate::views::set_of_sets::split;

pub(super) fn num(v: f64) -> Expr {
    Expr::Num(v)
}

fn is(e: &Expr, v: f64) -> bool {
    matches!(e, Expr::Num(x) if *x == v)
}

fn bin(op: BinOp, a: &Expr, b: &Expr) -> Expr {
    Expr::Bin(op, Box::new(a.clone()), Box::new(b.clone()))
}

fn whole_numbers(a: &Expr, b: &Expr) -> Option<(f64, f64)> {
    match (a, b) {
        (Expr::Num(x), Expr::Num(y)) if (2.0 * x).fract() == 0.0 && (2.0 * y).fract() == 0.0 && x.abs() < 1e6 && y.abs() < 1e6 => Some((*x, *y)),
        _ => None,
    }
}

pub(super) fn add(a: &Expr, b: &Expr) -> Expr {
    match whole_numbers(a, b) {
        Some((x, y)) => num(x + y),
        _ if is(a, 0.0) => b.clone(),
        _ if is(b, 0.0) => a.clone(),
        _ => bin(BinOp::Add, a, b),
    }
}

pub(super) fn neg(a: &Expr) -> Expr {
    match a {
        Expr::Num(v) => num(-v),
        Expr::Neg(a) => (**a).clone(),
        a => Expr::Neg(Box::new(a.clone())),
    }
}

pub(super) fn sub(a: &Expr, b: &Expr) -> Expr {
    add(a, &neg(b))
}

pub(super) fn mul(a: &Expr, b: &Expr) -> Expr {
    match whole_numbers(a, b) {
        Some((x, y)) if (2.0 * x * y).fract() == 0.0 => num(x * y),
        _ if is(a, 1.0) => b.clone(),
        _ if is(b, 1.0) => a.clone(),
        _ if is(a, 0.0) || is(b, 0.0) => num(0.0),
        _ => bin(BinOp::Mul, a, b),
    }
}

pub(super) fn div(a: &Expr, b: &Expr) -> Expr {
    if is(b, 1.0) { a.clone() } else { bin(BinOp::Div, a, b) }
}

pub(super) fn pow(a: &Expr, k: &Expr) -> Expr {
    if is(k, 1.0) {
        a.clone()
    } else if is(k, 0.0) || is(a, 1.0) {
        num(1.0)
    } else {
        bin(BinOp::Pow, a, k)
    }
}

pub(super) fn call(f: Func, v: Vec<Expr>) -> Expr {
    Expr::Call(f, v)
}

fn letters(e: &Expr) -> Vec<String> {
    let mut v = Vec::new();
    e.collect_vars(&mut v);
    v
}

/// 番号の文字
fn index_letter(n: &str) -> bool {
    matches!(n, "n" | "m" | "k" | "l" | "j")
}

/// 決まった形の値に付けた名前と、もとの値
type Kept = Vec<(String, String, Expr)>;

pub(super) struct Rules<'a> {
    sheet: &'a Sheet<'a>,
    kept: RefCell<Kept>,
    /// 特殊関数・特殊関数になる積分が出てきたか
    special: std::cell::Cell<bool>,
    /// 積分・級数・無限積を、値に直したか
    summed: std::cell::Cell<bool>,
    /// 符号 $(-1)^n$ に付けた名前
    signs: RefCell<Vec<String>>,
    /// 読んだ行の名前
    used: RefCell<Vec<String>>,
}

impl Rules<'_> {
    pub(super) fn vanishes(&self, e: &Expr) -> bool {
        let Ok((t, a)) = vanish::expr_with(e, self.sheet.params, &letters(e)) else { return false };
        !t.has_division_by_zero() && matches!(vanish::decide(&t, &a, &[], self.sheet.params), Zero::Always(_))
    }

    pub(super) fn same(&self, a: &Expr, b: &Expr) -> bool {
        if a == b {
            return true;
        }
        let (mut x, mut y) = (letters(a), letters(b));
        x.sort();
        y.sort();
        // 文字の違う式は、数の点で先に見分ける
        if let (Some(p), Some(q)) = (self.sample(a, 0), self.sample(b, 0)) {
            if (p - q).norm() > 1e-7 * (1.0 + p.norm() + q.norm()) {
                return false;
            }
        }
        self.vanishes(&sub(a, b))
    }

    /// 整数の番号か
    pub(super) fn whole(&self, e: &Expr) -> bool {
        match e {
            Expr::Num(v) => v.fract() == 0.0,
            Expr::Var(n) => index_letter(n),
            Expr::Neg(a) => self.whole(a),
            Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => self.whole(a) && self.whole(b),
            Expr::Bin(BinOp::Div, ..) => self.tidy(e) != *e && self.whole(&self.tidy(e)),
            _ => false,
        }
    }

    /// 四則の式を整理する
    pub(super) fn tidy(&self, e: &Expr) -> Expr {
        let Ok((t, a)) = vanish::expr_with(e, self.sheet.params, &letters(e)) else { return e.clone() };
        let text = crate::exact::latex::to_engine(&vanish::simple(&t, &a));
        parse_with(&text, &[]).unwrap_or_else(|_| e.clone())
    }

    /// k 組目の数の点での値
    fn sample(&self, e: &Expr, k: usize) -> Option<num_complex::Complex64> {
        const REAL: [f64; 7] = [2.3, 1.7, 0.6, 3.1, 1.2, 0.35, 2.75];
        const WHOLE: [f64; 5] = [2.0, 3.0, 1.0, 4.0, 5.0];
        let at = |n: &str| -> Expr {
            let size = n.bytes().map(usize::from).sum::<usize>();
            if index_letter(n) { num(WHOLE[(size + k) % 5]) } else if matches!(n, "t" | "m") || n == "k" { num(0.3 + 0.1 * (k % 4) as f64) } else { num(REAL[(size + 3 * k) % 7]) }
        };
        let e = e.substitute(&|n| (!self.sheet.params.contains_key(n)).then(|| at(n)));
        let p = crate::eval::Program::compile_with(&e, &[], self.sheet.params).ok()?;
        let mut out = [num_complex::Complex64::new(0.0, 0.0)];
        p.eval_batch(&[], &mut out);
        (out[0].re.is_finite() && out[0].im.is_finite()).then_some(out[0])
    }

    /// 値に名前を付ける（同じ値は同じ名前）
    fn keep(&self, key: String, value: Expr) -> Expr {
        let mut kept = self.kept.borrow_mut();
        if let Some(k) = kept.iter().find(|k| k.0 == key) {
            return Expr::Var(k.1.clone());
        }
        let name = format!("hat_s{}", kept.len());
        kept.push((key, name.clone(), value));
        Expr::Var(name)
    }

    /// 名前を、もとの値に
    fn restored(&self, e: &Expr) -> Expr {
        let kept = self.kept.borrow();
        e.substitute(&|n| kept.iter().find(|k| k.1 == n).map(|k| k.2.clone()))
    }

    /// 引数を、文字の多項式と数の項に
    fn argument(&self, u: &Expr) -> Option<(Poly, Rat)> {
        let Frac(p, q) = poly::read(u, &|n| Some(Frac::of(Poly::var(n))))?;
        let q = q.letters().is_empty().then(|| q.eval(&|_| None)).flatten().filter(|q| *q != Rat::ZERO)?;
        let p = p.scale(&(Rat::ONE / q));
        let c = p.0.get(&BTreeMap::new()).cloned().unwrap_or(Rat::ZERO);
        Some((p.sub(&Poly::num(c.clone())), c))
    }

    fn written(p: &Poly) -> Expr {
        let rat = |r: &Rat| {
            let (n, d) = (r.numerator().to_f64().value(), r.denominator().to_f64().value());
            if d == 1.0 { num(n) } else { div(&num(n), &num(d)) }
        };
        p.0.iter().fold(num(0.0), |s, (k, c)| {
            let m = k.iter().fold(num(1.0), |m, (n, e)| mul(&m, &pow(&Expr::Var(n.clone()), &num(f64::from(*e)))));
            let t = if k.is_empty() { rat(c) } else if *c == Rat::ONE { m } else { mul(&rat(c), &m) };
            add(&s, &t)
        })
    }

    /// 文字の項の、初めの係数の符号
    fn leading(p: &Poly) -> bool {
        p.0.values().next().is_some_and(|c| *c < Rat::ZERO)
    }

    fn gamma(&self, u: &Expr) -> Expr {
        let plain = call(Func::Gamma, vec![u.clone()]);
        let Some((p, c)) = self.argument(u) else { return self.keep(format!("gamma {u:?}"), plain) };
        if p.is_zero() {
            return plain;
        }
        self.special.set(true);
        let pi = Expr::Const(Constant::Pi);
        // 相反公式
        if Self::leading(&p) {
            let other = sub(&num(1.0), &Self::written(&p.add(&Poly::num(c))));
            return div(&pi, &mul(&call(Func::Sin, vec![mul(&pi, u)]), &self.gamma(&other)));
        }
        // m 倍の公式 Γ(mw) = (2π)^{(1−m)/2} m^{mw−1/2} Π_k Γ(w+k/m): 文字の係数が全部 m の倍数
        for m in [2i64, 3] {
            if !p.0.values().all(|c| crate::exact::num::as_int(&(c.clone() / Rat::from(m))).is_some()) {
                continue;
            }
            let w = p.add(&Poly::num(c.clone())).scale(&(Rat::ONE / Rat::from(m)));
            let half = |v: i64| div(&num(v as f64), &num(2.0));
            let front = mul(&self.power(&mul(&num(2.0), &pi), &half(1 - m)), &self.power(&num(m as f64), &sub(u, &half(1))));
            return (0..m).fold(front, |s, k| mul(&s, &self.gamma(&Self::written(&w.add(&Poly::num(Rat::from(k) / Rat::from(m)))))));
        }
        // 数の項を (0, 1] に
        let steps = (c.to_f64().value() - 1.0).ceil();
        if steps.abs() > 30.0 {
            return self.keep(format!("gamma {p:?} {c:?}"), plain);
        }
        let base_c = c - Rat::from(steps as i64);
        let base = Self::written(&p.add(&Poly::num(base_c.clone())));
        let one = self.keep(format!("gamma {p:?} {base_c:?}"), call(Func::Gamma, vec![base.clone()]));
        let rise = |from: i64, count: i64| (0..count).fold(num(1.0), |s, j| mul(&s, &add(&base, &num((from + j) as f64))));
        let k = steps as i64;
        if k >= 0 { mul(&one, &rise(0, k)) } else { div(&one, &rise(k, -k)) }
    }

    /// 累乗: $4^n=2^{2n}$、整数の番号の $(-1)^{n+c}$ は符号の文字に
    fn power(&self, b: &Expr, k: &Expr) -> Expr {
        let positive = |e: &Expr| matches!(e, Expr::Num(v) if *v > 0.0) || matches!(e, Expr::Const(Constant::Pi));
        // (2π)^s = 2^s π^s
        if let Expr::Bin(BinOp::Mul, a, c) = b {
            if positive(a) && positive(c) {
                return mul(&self.power(a, k), &self.power(c, k));
            }
        }
        // 2^{2s−1} = 2^{2s} 2^{−1}（数の底は、文字の部分と数の部分に分けて、同じ形に）
        if positive(b) {
            if let Some((p, c)) = self.argument(k).filter(|(p, c)| !p.is_zero() && *c != Rat::ZERO) {
                let c = div(&num(c.numerator().to_f64().value()), &num(c.denominator().to_f64().value()));
                return mul(&self.power(b, &Self::written(&p)), &pow(b, &c));
            }
        }
        let base = match b {
            Expr::Num(v) => *v,
            Expr::Neg(v) if matches!(&**v, Expr::Num(_)) => if let Expr::Num(v) = &**v { -v } else { 0.0 },
            _ => return pow(b, k),
        };
        if matches!(k, Expr::Num(_)) {
            return pow(b, k);
        }
        if base == -1.0 && self.whole(k) {
            if let Some((p, c)) = self.argument(k) {
                // 偶数の係数は 1
                let odd = Poly(p.0.into_iter().filter(|(_, c)| c.numerator().to_f64().value() % 2.0 != 0.0).map(|(k, _)| (k, Rat::ONE)).collect_tree());
                let front = if c.to_f64().value().rem_euclid(2.0) == 0.0 { 1.0 } else { -1.0 };
                if odd.is_zero() {
                    return num(front);
                }
                // 文字ごとの符号の積
                if odd.0.keys().all(|k| k.len() == 1 && k.values().all(|e| *e == 1)) {
                    return odd.0.keys().fold(num(front), |s, k| {
                        let n = k.keys().next().cloned().unwrap_or_default();
                        let one = self.keep(format!("sign {n}"), pow(&num(-1.0), &Expr::Var(n)));
                        if let Expr::Var(v) = &one {
                            if !self.signs.borrow().contains(v) {
                                self.signs.borrow_mut().push(v.clone());
                            }
                        }
                        mul(&s, &one)
                    });
                }
            }
        }
        for p in [2.0, 3.0, 5.0] {
            let e = (base.ln() / f64::ln(p)).round();
            if base > 0.0 && e >= 2.0 && f64::powf(p, e) == base {
                return pow(&num(p), &mul(&num(e), k));
            }
        }
        pow(b, k)
    }

    /// 符号の文字のどの値でも 0 か
    fn holds(&self, gap: &Expr) -> bool {
        let signs = self.signs.borrow().clone();
        let mut all = Vec::new();
        gap.collect_vars(&mut all);
        let signs: Vec<&String> = signs.iter().filter(|s| all.contains(s)).collect();
        signs.len() <= 4 && (0..1u32 << signs.len()).all(|k| {
            let one = gap.substitute(&|n| signs.iter().position(|s| *s == n).map(|j| num(if k >> j & 1 == 0 { 1.0 } else { -1.0 })));
            self.vanishes(&one)
        })
    }

    /// $\sin\pi s=2\sin\frac{\pi s}2\cos\frac{\pi s}2$（関数等式は半分の角で、相反公式はもとの角で書く）
    fn halved(&self, e: &Expr) -> Expr {
        const PI: &str = "hat_pi";
        e.rewrite(&|x| {
            let Expr::Call(f @ (Func::Sin | Func::Cos), v) = x else { return None };
            let angle = v.first()?.rewrite(&|c| matches!(c, Expr::Const(Constant::Pi)).then(|| Expr::Var(PI.into())));
            let (p, c) = self.argument(&angle)?;
            let whole = c == Rat::ZERO && !p.is_zero() && p.0.iter().all(|(m, c)| m.get(PI) == Some(&1) && m.len() == 2 && crate::exact::num::as_int(c).is_some());
            let half = Self::written(&whole.then_some(p)?.scale(&(Rat::ONE / Rat::from(2)))).substitute(&|n| (n == PI).then_some(Expr::Const(Constant::Pi)));
            let (s, c) = (call(Func::Sin, vec![half.clone()]), call(Func::Cos, vec![half]));
            Some(if *f == Func::Sin { mul(&num(2.0), &mul(&s, &c)) } else { sub(&mul(&num(2.0), &pow(&c, &num(2.0))), &num(1.0)) })
        })
    }

    /// 決まった形にして 0 か
    pub(super) fn reduced(&self, e: &Expr) -> bool {
        self.normal(e).is_some_and(|e| self.holds(&e))
    }

    fn digamma(&self, u: &Expr) -> Expr {
        let plain = call(Func::Digamma, vec![u.clone()]);
        let Some((p, c)) = self.argument(u).filter(|(p, _)| !p.is_zero()) else { return plain };
        self.special.set(true);
        if Self::leading(&p) {
            // ψ(u) = ψ(1−u) + π cot π(1−u)
            let other = Self::written(&Poly::num(Rat::ONE).sub(&p).sub(&Poly::num(c)));
            let angle = mul(&Expr::Const(Constant::Pi), &other);
            let cot = div(&call(Func::Cos, vec![angle.clone()]), &call(Func::Sin, vec![angle]));
            return add(&self.digamma(&other), &mul(&Expr::Const(Constant::Pi), &cot));
        }
        let steps = (c.to_f64().value() - 1.0).ceil();
        if steps.abs() > 30.0 {
            return plain;
        }
        let base_c = c - Rat::from(steps as i64);
        let base = Self::written(&p.add(&Poly::num(base_c.clone())));
        let one = self.keep(format!("psi {p:?} {base_c:?}"), call(Func::Digamma, vec![base.clone()]));
        let k = steps as i64;
        let sum = |from: i64, count: i64| (0..count).fold(num(0.0), |s, j| add(&s, &div(&num(1.0), &add(&base, &num((from + j) as f64)))));
        if k >= 0 { add(&one, &sum(0, k)) } else { sub(&one, &sum(k, -k)) }
    }

    fn zeta(&self, u: &Expr) -> Expr {
        let Some((p, c)) = self.argument(u).filter(|(p, _)| !p.is_zero()) else { return call(Func::Zeta, vec![u.clone()]) };
        self.special.set(true);
        if Self::leading(&p) {
            // ζ(u) = 2(2π)^{u−1} sin(πu/2) Γ(1−u) ζ(1−u)
            let pi = Expr::Const(Constant::Pi);
            let other = Self::written(&Poly::num(Rat::ONE).sub(&p).sub(&Poly::num(c)));
            let front = mul(&num(2.0), &self.power(&mul(&num(2.0), &pi), &neg(&other)));
            let wave = call(Func::Sin, vec![div(&mul(&pi, u), &num(2.0))]);
            return mul(&mul(&front, &wave), &mul(&self.gamma(&other), &self.zeta(&other)));
        }
        self.keep(format!("zeta {p:?} {c:?}"), call(Func::Zeta, vec![Self::written(&p.add(&Poly::num(c)))]))
    }

    /// 半整数の次数
    fn half(&self, n: &Expr) -> Option<f64> {
        let v = letters(n).is_empty().then(|| self.sample(n, 0)).flatten()?;
        (v.im == 0.0 && (v.re - 0.5).fract() == 0.0 && v.re.abs() <= 12.0).then_some(v.re)
    }

    /// $J_{1/2}(x)=\sqrt{\frac2{\pi x}}\sin x$・$J_{-1/2}(x)=\sqrt{\frac2{\pi x}}\cos x$ と漸化式
    fn half_bessel(&self, n: f64, x: &Expr) -> Expr {
        self.special.set(true);
        let front = call(Func::Sqrt, vec![div(&num(2.0), &mul(&Expr::Const(Constant::Pi), x))]);
        let of = |f: Func| mul(&front, &call(f, vec![x.clone()]));
        let (mut low, mut high) = (of(Func::Cos), of(Func::Sin));
        // (J_{k−1/2}, J_{k+1/2})
        let mut k = 0.5;
        while k < n {
            let next = sub(&mul(&div(&num(2.0 * k), x), &high), &low);
            (low, high, k) = (high, next, k + 1.0);
        }
        while k > n && k > n + 1.0 {
            let next = sub(&mul(&div(&num(2.0 * (k - 1.0)), x), &low), &high);
            (high, low, k) = (low, next, k - 1.0);
        }
        if k == n { high } else { low }
    }

    /// 対数を、積・商・累乗の項に分ける（$\Gamma$ の値があるときだけ）
    fn logarithm(&self, u: &Expr) -> Expr {
        let known = letters(u).iter().any(|n| n.starts_with("hat_s"));
        if !known {
            return call(Func::Ln, vec![u.clone()]);
        }
        fn go(u: &Expr) -> Expr {
            match u {
                Expr::Bin(BinOp::Mul, a, b) => add(&go(a), &go(b)),
                Expr::Bin(BinOp::Div, a, b) => sub(&go(a), &go(b)),
                Expr::Bin(BinOp::Pow, a, k) => mul(k, &go(a)),
                _ => call(Func::Ln, vec![u.clone()]),
            }
        }
        go(u)
    }

    /// 番号の文字のある $F_n(x)$
    fn indexed(&self, f: Func, n: &Expr, x: &Expr) -> Expr {
        let plain = || call(f, vec![n.clone(), x.clone()]);
        let sign = |k: &Expr| self.power(&num(-1.0), k);
        if let (Func::BesselJ, Some(v)) = (f, self.half(n)) {
            return self.half_bessel(v, x);
        }
        if matches!(n, Expr::Num(_)) || !self.whole(n) {
            return plain();
        }
        self.special.set(true);
        let polynomial = f != Func::BesselJ;
        // 次数が負
        if !polynomial {
            if let Some((p, c)) = self.argument(n).filter(|(p, _)| Self::leading(p)) {
                let up = Self::written(&Poly::num(Rat::ZERO).sub(&p).sub(&Poly::num(c)));
                return mul(&sign(&up), &self.indexed(f, &up, x));
            }
        }
        if matches!(x, Expr::Num(v) if *v == 1.0) {
            match f {
                Func::LegendreP | Func::ChebyshevT => return num(1.0),
                Func::ChebyshevU => return add(n, &num(1.0)),
                _ => {}
            }
        }
        if matches!(x, Expr::Num(v) if *v == 0.0) && f == Func::LaguerreL {
            return num(1.0);
        }
        if let (Func::ChebyshevT | Func::ChebyshevU, Expr::Call(Func::Cos, v)) = (f, x) {
            return if f == Func::ChebyshevT { call(Func::Cos, vec![mul(n, &v[0])]) } else { div(&call(Func::Sin, vec![mul(&add(n, &num(1.0)), &v[0])]), &call(Func::Sin, vec![v[0].clone()])) };
        }
        let down = match x {
            Expr::Num(v) => *v < 0.0,
            _ => self.argument(x).is_some_and(|(p, _)| Self::leading(&p)),
        };
        if down && f != Func::LaguerreL {
            return mul(&sign(n), &self.indexed(f, n, &self.tidy(&neg(x))));
        }
        plain()
    }

    /// 決まった形
    fn normal(&self, e: &Expr) -> Option<Expr> {
        let all = |v: &[Expr]| v.iter().map(|a| self.normal(a)).collect::<Option<Vec<_>>>();
        Some(match e {
            Expr::Num(_) | Expr::Const(_) | Expr::Var(_) => e.clone(),
            Expr::Neg(a) => neg(&self.normal(a)?),
            Expr::Bin(BinOp::Pow, a, b) => self.power(&self.normal(a)?, &self.normal(b)?),
            Expr::Bin(op, a, b) => bin(*op, &self.normal(a)?, &self.normal(b)?),
            Expr::Op { op, args } if op == crate::parser::SUBCALL => {
                let c = crate::parser::SubCall::of(args)?;
                if c.sub.is_none() && crate::derivatives::taken(self.sheet, c.name) {
                    let body = self.defined(c.name, c.args)?;
                    return self.normal(&body);
                }
                if crate::derivatives::taken(self.sheet, c.name) && !matches!(c.name, "J" | "P" | "H" | "T" | "U" | "L" | "I") {
                    return None;
                }
                let (f, _) = crate::parser::special_sub(c.name, c.sub.is_some(), c.sup.is_some(), c.args.len())?;
                self.normal(&Expr::Call(f, c.sub.into_iter().chain(c.sup).chain(c.args).cloned().collect()))?
            }
            // $I_{n-2}$: 番号の付いた積分 $I_n=\int_0^{\pi/2}\sin^nx\,dx$ の行
            Expr::Index { name, index } => {
                let body = self.sequence(name, index)?;
                self.normal(&body)?
            }
            Expr::Apply { name, primes: 0, args } => {
                let body = self.defined(name, args)?;
                self.normal(&body)?
            }
            Expr::Call(f, v) => {
                let v = all(v)?;
                let end = match v.as_slice() {
                    [u] => u.infinity_sign(),
                    _ => None,
                };
                match (f, v.as_slice()) {
                    (Func::Erf | Func::Erfc | Func::SinInt, [_]) if end.is_some() => {
                        self.special.set(true);
                        match f {
                            Func::Erf => num(f64::from(end?)),
                            Func::Erfc => num(if end? > 0 { 0.0 } else { 2.0 }),
                            _ => div(&mul(&num(f64::from(end?)), &Expr::Const(Constant::Pi)), &num(2.0)),
                        }
                    }
                    (Func::Gamma, [u]) => self.gamma(u),
                    (Func::Beta, [a, b]) => {
                        self.special.set(true);
                        div(&mul(&self.gamma(a), &self.gamma(b)), &self.gamma(&add(a, b)))
                    }
                    (Func::Digamma, [u]) => self.digamma(u),
                    (Func::Ln, [u]) => self.logarithm(u),
                    // Li₂(1−u) = π²/6 − ln u ln(1−u) − Li₂(u)
                    (Func::Polylog, [s, u]) if is(s, 2.0) && self.argument(u).is_some_and(|(p, _)| Self::leading(&p)) => {
                        self.special.set(true);
                        let other = self.tidy(&sub(&num(1.0), u));
                        let ln = |v: &Expr| call(Func::Ln, vec![v.clone()]);
                        sub(&sub(&div(&pow(&Expr::Const(Constant::Pi), &num(2.0)), &num(6.0)), &mul(&ln(&other), &ln(&self.tidy(u)))), &call(Func::Polylog, vec![s.clone(), other]))
                    }
                    (Func::Zeta, [u]) => self.zeta(u),
                    (Func::Eta, [u]) => {
                        self.special.set(true);
                        mul(&sub(&num(1.0), &pow(&num(2.0), &sub(&num(1.0), u))), &self.zeta(u))
                    }
                    (Func::Erfc, [u]) => {
                        self.special.set(true);
                        sub(&num(1.0), &self.odd(Func::Erf, u))
                    }
                    (Func::Erf | Func::Erfi | Func::SinInt, [u]) => {
                        self.special.set(true);
                        self.odd(*f, u)
                    }
                    (Func::LegendreP | Func::HermiteH | Func::LaguerreL | Func::ChebyshevT | Func::ChebyshevU | Func::BesselJ, [n, x]) => {
                        self.special.set(true);
                        self.indexed(*f, n, x)
                    }
                    // ルジャンドルの関係式
                    (Func::EllipticK | Func::EllipticE, [m]) => {
                        self.special.set(true);
                        let m = &self.tidy(m);
                        if is(m, 0.0) {
                            return Some(div(&Expr::Const(Constant::Pi), &num(2.0)));
                        }
                        if is(m, 1.0) && *f == Func::EllipticE {
                            return Some(num(1.0));
                        }
                        let named = |f: Func, m: &Expr| self.keep(format!("{f:?} {m:?}"), call(f, vec![m.clone()]));
                        named(*f, m)
                    }
                    (Func::JacobiSN | Func::JacobiCN | Func::JacobiDN | Func::AiryAi | Func::AiryBi | Func::Polylog | Func::BesselY | Func::BesselI | Func::BesselK, _) => {
                        self.special.set(true);
                        call(*f, v)
                    }
                    _ => call(*f, v),
                }
            }
            Expr::Binder { op, var, args, body } => match (op.as_str(), args.as_slice()) {
                ("int", [lo, hi]) => {
                    let (lo, hi) = (self.end(lo)?, self.end(hi)?);
                    let body = self.inlined(body)?;
                    let found = special_forms::integral(self, var, &lo, &hi, &body).inspect(|v| self.noticed(&body, v)).or_else(|| self.family(&Expr::Binder { op: op.clone(), var: var.clone(), args: vec![lo, hi], body: Box::new(body) }))?;
                    self.summed.set(true);
                    self.normal(&found)?
                }
                ("sum", [lo, hi]) if hi.infinity_sign() == Some(1) => {
                    let body = self.inlined(body)?;
                    let found = special_forms::series(self, var, lo, &body).inspect(|v| self.noticed(&body, v)).or_else(|| self.family(&Expr::Binder { op: op.clone(), var: var.clone(), args: args.clone(), body: Box::new(body) }))?;
                    self.summed.set(true);
                    self.normal(&found)?
                }
                ("diff", [n]) if !matches!(n, Expr::Num(_)) => {
                    self.special.set(true);
                    self.normal(&special_forms::rodrigues(self, var, n, body)?)?
                }
                _ => return None,
            },
            Expr::Op { op, args } if op == "prodset" => {
                let [Expr::Var(p), _, body] = args.as_slice() else { return None };
                (p == "p").then_some(())?;
                let found = special_forms::primes(self, p, body)?;
                self.summed.set(true);
                self.normal(&found)?
            }
            _ => return None,
        })
    }

    /// 表で読んだ積分・級数に、特殊関数があったか
    fn noticed(&self, body: &Expr, value: &Expr) {
        let hit = std::cell::Cell::new(false);
        for e in [body, value] {
            e.rewrite(&|x| {
                hit.set(hit.get() || matches!(x, Expr::Call(Func::Zeta | Func::Eta | Func::BesselJ | Func::BesselI | Func::EllipticK | Func::EllipticE | Func::SinInt | Func::Erf | Func::Erfc | Func::LegendreP | Func::HermiteH | Func::LaguerreL | Func::ChebyshevT | Func::ChebyshevU, _)));
                None
            });
        }
        if hit.get() {
            self.special.set(true);
        }
    }

    fn end(&self, e: &Expr) -> Option<Expr> {
        if e.infinity_sign().is_some() { Some(e.clone()) } else { self.normal(e) }
    }

    fn odd(&self, f: Func, u: &Expr) -> Expr {
        if self.argument(u).is_some_and(|(p, _)| Self::leading(&p)) { neg(&call(f, vec![self.tidy(&neg(u))])) } else { call(f, vec![u.clone()]) }
    }

    /// 積分・級数の中身: 名前を開き、番号の付いた関数を [`Expr::Call`] に（値には直さない）
    fn inlined(&self, e: &Expr) -> Option<Expr> {
        let failed = std::cell::Cell::new(false);
        let out = e.rewrite(&|x| {
            let new = match x {
                Expr::Op { op, args } if op == crate::parser::SUBCALL => crate::parser::SubCall::of(args).and_then(|c| {
                    let (f, _) = crate::parser::special_sub(c.name, c.sub.is_some(), c.sup.is_some(), c.args.len())?;
                    Some(Expr::Call(f, c.sub.into_iter().chain(c.sup).chain(c.args).cloned().collect()))
                }),
                Expr::Apply { name, primes: 0, args } => self.defined(name, args).and_then(|b| self.inlined(&b)),
                Expr::Binder { .. } | Expr::Op { .. } | Expr::Apply { .. } | Expr::Prime { .. } | Expr::Index { .. } => None,
                _ => return None,
            };
            failed.set(failed.get() || new.is_none());
            new
        });
        (!failed.get()).then_some(out)
    }

    /// 母数の文字を残した積分・和の表（[`crate::judge::families`]）。収束の条件は、言えるものとして使う
    fn family(&self, e: &Expr) -> Option<Expr> {
        let sign = |e: &Expr| -> Option<f64> {
            letters(e).is_empty().then(|| self.sample(e, 0)).flatten().map(|v| v.re)
        };
        let ask = crate::judge::families::Ask {
            positive: &|e| sign(e).is_none_or(|v| v > 0.0),
            nonzero: &|e| sign(e).is_none_or(|v| v != 0.0),
            real: &|_| true,
            same: &|a, b| self.same(a, b),
            counts: &|e| matches!(e, Expr::Var(n) if index_letter(n)) || matches!(e, Expr::Num(v) if *v >= 0.0 && v.fract() == 0.0),
            nonnegative: &|e| sign(e).is_none_or(|v| v >= 0.0),
        };
        crate::judge::families::closed(e, &ask).filter(|e| {
            let plain = std::cell::Cell::new(true);
            e.rewrite(&|x| {
                plain.set(plain.get() && !matches!(x, Expr::Binder { .. }));
                None
            });
            plain.get()
        })
    }

    /// 番号の付いた積分の行 $I_n=\int\dots$ の、番号に式を入れた右辺
    fn sequence(&self, name: &str, index: &Expr) -> Option<Expr> {
        for l in &self.sheet.lines {
            let Some((h, r)) = l.split_once('=') else { continue };
            let Some((n, i)) = h.trim().split_once("_(") else { continue };
            let i = i.trim().trim_end_matches(')').trim();
            if n.trim() != name || !index_letter(i) || !r.contains("@int(") {
                continue;
            }
            let body = parse_with(r, &names(self.sheet)).ok()?;
            self.used.borrow_mut().push(name.to_string());
            self.special.set(true);
            return Some(crate::bound::put(&body, i, index));
        }
        None
    }

    /// 決めた関数 $B(p,q)=\dots$ の右辺に引数を入れた式。$K(k)$・$E(k)$ は、決めていなければ完全楕円積分
    fn defined(&self, name: &str, args: &[Expr]) -> Option<Expr> {
        for l in &self.sheet.lines {
            let Some((n, params)) = crate::parser::definition_head(l) else { continue };
            if n != name || params.len() != args.len() {
                continue;
            }
            let body = parse_with(l.split_once('=')?.1, &names(self.sheet)).ok()?;
            // f(x)=-f(-x) のような、関数への条件の行は、定義ではない
            let again = std::cell::Cell::new(false);
            body.rewrite(&|x| {
                again.set(again.get() || matches!(x, Expr::Apply { name: m, .. } | Expr::Prime { name: m, .. } | Expr::Var(m) if m == name));
                None
            });
            if again.get() || self.used.borrow().len() > 24 {
                return None;
            }
            self.used.borrow_mut().push(name.to_string());
            let deep = std::cell::Cell::new(false);
            body.rewrite(&|x| {
                deep.set(deep.get() || matches!(x, Expr::Binder { op, .. } if matches!(op.as_str(), "int" | "sum")));
                None
            });
            if deep.get() {
                self.special.set(true);
            }
            // 同時に入れ替える
            let held: Vec<String> = (0..params.len()).map(|k| format!("hat_p{k}")).collect();
            let body = params.iter().zip(&held).fold(body, |b, (p, h)| crate::bound::put(&b, p, &Expr::Var(h.clone())));
            return Some(held.iter().zip(args).fold(body, |b, (h, a)| crate::bound::put(&b, h, a)));
        }
        match (name, args) {
            ("K", [k]) => Some(call(Func::EllipticK, vec![modulus(k)])),
            ("E", [k]) => Some(call(Func::EllipticE, vec![modulus(k)])),
            _ => None,
        }
    }
}

/// 母数 $m=k^2$。$K(m)$ と書いてあれば、そのまま
fn modulus(k: &Expr) -> Expr {
    if letters(k).iter().any(|n| n == "m") { k.clone() } else { pow(k, &num(2.0)) }
}

/// 決めた関数と、決めていない $K$・$E$ の名前
fn names(sheet: &Sheet) -> Vec<String> {
    let mut out: Vec<String> = sheet.lines.iter().filter_map(|l| crate::parser::definition_head(l)).map(|h| h.0).collect();
    for n in ["K", "E"] {
        if !out.iter().any(|m| m == n) && !crate::derivatives::taken(sheet, n) {
            out.push(n.into());
        }
    }
    out
}

/// 引数を省いたヤコビの楕円関数 $\operatorname{dn}^2+m\operatorname{sn}^2=1$・$\operatorname{dn}^2u+k^2\operatorname{sn}^2u=1$ に、$u$ と母数を補う
fn jacobi(t: &str) -> Option<String> {
    let heads = ["jacobiSN", "jacobiCN", "jacobiDN"];
    let shorts = ["sn", "cn", "dn"];
    let uses = |w: &str| t.contains(w);
    if !heads.iter().chain(&shorts).any(|h| uses(h)) {
        return None;
    }
    let m = if t.contains("k^(2)") { "k^(2)" } else { "m" };
    let (mut out, mut at, mut hit) = (String::new(), 0, false);
    while at < t.len() {
        let rest = &t[at..];
        let before = t[..at].chars().next_back();
        let head = (0..3).find_map(|k| [heads[k], shorts[k]].into_iter().find(|h| rest.starts_with(h)).map(|h| (heads[k], h)));
        let Some((name, written)) = head.filter(|_| !before.is_some_and(|c| c.is_alphabetic())) else {
            let c = rest.chars().next()?;
            out.push(c);
            at += c.len_utf8();
            continue;
        };
        let mut after = rest[written.len()..].trim_start();
        // 後ろの累乗
        let mut power = String::new();
        if let Some(p) = after.strip_prefix('^') {
            let end = crate::views::set_of_sets::matching(p)?;
            power = format!("^{}", &p[..=end]);
            after = p[end + 1..].trim_start();
        }
        let arg = if after.starts_with('(') {
            let end = crate::views::set_of_sets::matching(after)?;
            let inner = after[1..end].to_string();
            after = &after[end + 1..];
            inner
        } else if let Some(c) = after.chars().next().filter(|c| matches!(c, 'u' | 'x' | 'z' | 'v')) {
            after = &after[1..];
            c.to_string()
        } else {
            "u".to_string()
        };
        let full = if arg.contains(',') { arg } else { hit = true; format!("{arg},{m}") };
        out += &format!("({name}({full})){power}");
        at = t.len() - after.len();
    }
    hit.then_some(out)
}

const SPECIAL: [&str; 26] = ["gamma", "beta", "zeta", "psi", "erf", "{eta}", "jacobi", "sn", "cn", "dn", "J_", "P_", "H_", "L_", "T_", "U_", "K(", "K (", "E(", "E (", "Si", "airy", "Li", "digamma", "polylog", "B("];

/// 定義の行に見えて自分の名前に直された $\Gamma(s)=\int\dots$（`own_letters.rs`）の字を、組み込みの関数に戻す
fn builtin(t: &str, sheet: &Sheet) -> Option<String> {
    const FACES: [(&str, &str); 3] = [("{Gamma}", "gamma"), ("{zeta}", "zeta"), ("{psi}", "psi")];
    let (face, name) = FACES.into_iter().find(|(f, _)| t.contains(f))?;
    // 引数が図の文字なら、自分で決めた関数。ほかの行が使うときも
    let (head, args) = crate::parser::definition_head(t).filter(|h| face.contains(h.0.as_str()))?;
    let _ = head;
    let letter = args.iter().all(|a| !matches!(a.as_str(), "x" | "y" | "z" | "t" | "u" | "v"));
    (letter && !sheet.lines.iter().any(|l| l.trim() != t && l.contains(face))).then(|| t.replace(face, &format!(" {name} ")))
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let t = line.trim();
    let back = builtin(t, sheet);
    let t = back.as_deref().unwrap_or(t);
    if !t.contains('=') || t.contains(['∈', '⇒', '⇔', '⦃', '⟦', '<', '>', '≤', '≥', '∧', ';', '[', '≈', '∼']) && !t.contains("@prodset(p; ⊤)") || t.contains('≠') && !t.rsplit_once(',').is_some_and(|(h, c)| !h.contains('≠') && c.contains('≠')) || ["@forall", "@exists", "@lim", "{cal_", "@laplace", "@prob"].iter().any(|w| t.contains(w)) {
        return Ok(None);
    }
    let defined = || sheet.lines.iter().filter(|l| l.trim() != t && ["@int", "@sum", "gamma", "zeta"].iter().any(|w| l.contains(w))).filter_map(|l| crate::parser::definition_head(l)).any(|h| t.contains(&format!("{}(", crate::generic::body::written(&h.0))) || t.contains(&format!("{} (", crate::generic::body::written(&h.0))));
    let listed = || sheet.lines.iter().filter(|l| l.trim() != line.trim() && l.contains("@int(")).filter_map(|l| l.split_once("_(")).any(|(n, _)| n.trim().len() == 1 && t.contains(&format!("{}_(", n.trim())));
    if !SPECIAL.iter().any(|w| t.contains(w)) && !(t.contains("@int(") || t.contains("@sum(")) && !defined() && !listed() {
        return Ok(None);
    }
    // ζ(s)=… の行は、組み込みの名前の定義に見えるので、定義に入れない
    // B(p,q)=B(q,p) のように右辺にも同じ名前のある行は、公式で、定義ではない
    let formula = |l: &str| crate::parser::definition_head(l).zip(l.split_once('=')).is_some_and(|((n, _), (_, r))| crate::generic::Scan::new(r).is_some_and(|s| s.uses(&n).any(|k| s.tok(k + 1) == Some(&crate::parser::Tok::LParen))));
    let others: Vec<String> = sheet.lines.iter().filter(|l| l.trim() != line.trim() && !formula(l)).cloned().collect();
    let sheet = &Sheet::new(sheet.params, &others, &[]);
    // 微分形式 L_X(x dy)・方向微分 DJ(p)[h]・汎関数 DN(u) は、ここの L・D ではない
    if t.contains("@gauss(") || differential(t) || sheet.lines.iter().any(|l| differential(l)) {
        return Ok(None);
    }
    Ok(crate::derivatives::with_definitions(sheet, || {
        let answer = decided(t, sheet, notes)?;
        // 積分・級数だけの行は、いつもの判定が「a > 0 のとき成り立つ（真）」と言えれば、そちらを
        let mine = crate::derivatives::answered(&answer).is_some_and(|a| a.kind.contains("（真）"));
        let agrees = |k: String| k.contains(if mine { "（真）" } else { "（偽）" });
        let letters_kept = || {
            crate::expand::isolated(|| {
                crate::limits_state::row::settle(t, sheet.params, Err("収束を確かめられません".into())).ok()?;
                crate::expand::kind_label()
            })
        };
        let plain = !SPECIAL.iter().any(|w| t.contains(w)) && sheet.lines.iter().all(|l| !l.contains('=')) && (super::inner_products::plain_kind(t, sheet).is_some_and(agrees) || t.matches("@int(").count() == 1 && letters_kept().is_some_and(agrees));
        (!plain).then_some(answer)
    }))
}

/// 微分形式の行 $x\,dy$・$ds^2=dr^2+\dots$ か（積分の $dx$ は、もう `@int` に入っている）
pub(crate) fn differential(t: &str) -> bool {
    let c: Vec<char> = t.chars().collect();
    (0..c.len()).any(|k| {
        let free = k == 0 || !c[k - 1].is_alphanumeric() && !matches!(c[k - 1], '{' | '_' | '@');
        let end = |j: usize| c.get(j).is_none_or(|n| !n.is_alphanumeric() && *n != '}');
        free && c[k] == 'd' && (c.get(k + 1).is_some_and(|n| matches!(n, 'x' | 'y' | 'z' | 'r' | 's' | 't' | 'u' | 'v')) && end(k + 2) || c[k + 1..].iter().collect::<String>().starts_with(" theta"))
    })
}

/// 値だけを決めた行 `n=3` の文字か
fn others_value(sheet: &Sheet, n: &str) -> bool {
    sheet.lines.iter().any(|l| l.split_once('=').is_some_and(|(h, r)| h.trim() == crate::generic::body::written(n).trim() && crate::generic::Scan::new(r).is_some_and(|s| s.names().iter().all(|m| m == "pi"))))
}

/// 条件 $m\ne n$ の行があるか
fn apart(sheet: &Sheet, t: &str) -> Option<(String, String)> {
    sheet.lines.iter().filter(|l| l.trim() != t).find_map(|l| {
        let (a, b) = l.split_once('≠')?;
        let (a, b) = (a.trim().to_string(), b.trim().to_string());
        (index_letter(&a) && index_letter(&b)).then_some((a, b))
    })
}

/// 決めていない $B(x,y)=B(y,x)$ は、双線型形式の性質の行かもしれない。$B(p,q)$・$B(m,n)$ はベータ関数
fn bilinear(t: &str) -> bool {
    let inner = |k: usize| crate::views::set_of_sets::matching(&t[k + 1..]).map(|e| t[k + 2..k + 1 + e].to_string());
    t.match_indices("B(").filter(|(k, _)| !t[..*k].ends_with(|c: char| c.is_alphanumeric() || c == '_')).any(|(k, _)| inner(k).is_none_or(|i| {
        let names = crate::generic::Scan::new(&i).map(|s| s.names()).unwrap_or_default();
        names.iter().any(|n| !matches!(n.as_str(), "p" | "q" | "m" | "n" | "a" | "b" | "s" | "t")) || crate::views::set_of_sets::split(&i, |c| c == ',').len() != 2
    }))
}

/// 特殊関数と同じ字の名前を、自分で別のものに決めているか: $J(x)=\sum\dots$（番号の無い $J$）・$K(t)=\ln\int\dots$ の行そのものと、
/// $P_n(x)=x^n$ の行の下の $P_2(3)=9$。ほかの行で決めた名前は、その行が教科書の公式として成り立つときだけ、特殊関数と読む
fn own_letter(t: &str, sheet: &Sheet) -> bool {
    const NUMBERED: [&str; 6] = ["J", "P", "H", "T", "U", "L"];
    const PLAIN: [&str; 3] = ["K", "E", "B"];
    if let Some((name, numbered, args)) = head(t) {
        let axis = args.iter().any(|a| matches!(a.as_str(), "x" | "y" | "z" | "t" | "u" | "v"));
        if NUMBERED.contains(&name.as_str()) && !numbered || matches!(name.as_str(), "K" | "E") && axis {
            return true;
        }
    }
    let scan = crate::generic::Scan::new(t);
    let used = |letter: &str| scan.as_ref().is_some_and(|s| s.names().iter().any(|n| family(n) == letter));
    NUMBERED.iter().chain(&PLAIN).filter(|n| used(n)).any(|n| sheet.lines.iter().filter(|l| l.trim() != t && head(l).is_some_and(|h| h.0 == *n)).any(|l| !textbook(l.trim(), sheet)))
}

/// 名前を決める行 `J(x)=…`・`P_(n)(x)=…`・`P_(0)(x)=…` の、字・番号があるか・引数（引数は文字だけ）
fn head(line: &str) -> Option<(String, bool, Vec<String>)> {
    let left: String = line.split_once('=')?.0.chars().filter(|c| !c.is_whitespace()).collect();
    let letter = left.chars().next().filter(char::is_ascii_uppercase)?;
    let (index, args) = left[1..].strip_suffix(')')?.rsplit_once('(')?;
    let args: Vec<String> = args.split(',').map(String::from).collect();
    let word = |t: &str| !t.is_empty() && t.chars().all(|c| c.is_ascii_alphanumeric());
    let plain = index.is_empty() || index.strip_prefix('_').is_some_and(|i| word(i.strip_prefix('(').and_then(|i| i.strip_suffix(')')).unwrap_or(i)));
    (plain && args.iter().all(|a| word(a) && a.starts_with(|c: char| c.is_ascii_lowercase()))).then(|| (letter.to_string(), !index.is_empty(), args))
}

/// 番号を除いた名前（P_n・P_2 の P）
fn family(name: &str) -> &str {
    name.split('_').next().unwrap_or(name).trim_end_matches(|c: char| c.is_ascii_digit())
}

/// 1 つだけで見て、特殊関数の公式として成り立つ行か
fn textbook(row: &str, sheet: &Sheet) -> bool {
    let none: Vec<String> = Vec::new();
    let alone = Sheet::new(sheet.params, &none, &[]);
    crate::derivatives::with_definitions(&alone, || decided(row, &alone, &mut Vec::new())).and_then(|s| crate::derivatives::answered(&s)).is_some_and(|a| a.kind.starts_with("成り立つ（真）"))
}

fn decided(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let tail = t.rsplit_once(',').filter(|(_, c)| c.split_once('≠').is_some_and(|(a, b)| index_letter(a.trim()) && index_letter(b.trim())));
    let condition = tail.map(|p| p.1.trim().to_string());
    let t = tail.map_or(t, |p| p.0.trim());
    let full = jacobi(t);
    if full.is_some() {
        notes.push("sn・cn・dn は、同じ u と母数 m（= k²）のヤコビの楕円関数と読みました".into());
    }
    let t = full.as_deref().unwrap_or(t);
    let sides = split(t, |c| c == '=');
    let [left, right] = sides.as_slice() else { return None };
    // 自分の行で決める名前
    let own = crate::parser::definition_head(t).map(|h| h.0);
    // J_0・P_{n} は、番号を除いた文字で
    let own = own.map(|n| if n.starts_with(['J', 'P', 'H', 'T', 'U', 'L']) && n[1..].chars().all(|c| c.is_ascii_digit() || c == '_' || c == 'n' || c == 'm') { n[..1].to_string() } else { n });
    if own.as_ref().is_some_and(|n| sheet.lines.iter().filter(|l| l.trim() != t).filter_map(|l| crate::parser::definition_head(l)).all(|h| h.0 != *n) && !matches!(n.as_str(), "J" | "P" | "H" | "T" | "U" | "L" | "B" | "K" | "E" | "gamma" | "Gamma" | "zeta" | "eta" | "beta" | "psi" | "erf" | "erfc" | "Si")) {
        return None;
    }
    if own_letter(t, sheet) {
        return None;
    }
    // 値を決めた文字（n=3 の行）のある式は、今までの道で
    let given = |n: &str| others_value(sheet, n);
    if crate::generic::Scan::new(t).is_some_and(|s| s.names().iter().any(|n| given(n))) {
        return None;
    }
    // B(a,b)=a+b は、自分で決めた B
    if matches!(own.as_deref(), Some("B" | "K" | "E" | "J" | "P" | "H" | "T" | "U" | "L")) && !SPECIAL.iter().chain(&["@int(", "@sum(", "@diff(", "!"]).any(|w| right.contains(w)) && !(t.contains("_") && right.contains('x')) && !right.trim().starts_with(|c: char| c.is_ascii_digit()) && !t.starts_with("K(0)") && !t.starts_with("E(0)") {
        return None;
    }
    let all: Vec<String> = names(sheet).into_iter().filter(|n| !Func::all().any(|f| f.names().contains(&n.as_str()))).collect();
    // 添え字の列 P_n(x) を、ほかの行で決めてあれば読まない
    let others: Vec<String> = sheet.lines.iter().filter(|l| l.trim() != t).cloned().collect();
    let borrowed = Sheet::new(sheet.params, &others, &[]);
    if t.contains("B(") && !crate::derivatives::taken(&borrowed, "B") && bilinear(t) {
        return None;
    }
    let beta = own.as_deref() == Some("B") && others.iter().filter_map(|l| crate::parser::definition_head(l)).all(|h| h.0 != "B");
    // 決めていない B(p,q) はベータ関数
    let beta = beta || t.contains("B(") && !crate::derivatives::taken(&borrowed, "B") && !sheet.lines.iter().any(|l| l.contains('⦃') || l.contains('⟦') || l.contains("∼"));
    let parsed = |s: &str| {
        let s = if beta { replaced(s, "B") } else { s.to_string() };
        parse_with(&s, &all.iter().filter(|n| !(beta && *n == "B")).cloned().collect::<Vec<_>>()).ok()
    };
    // 決めていない関数の呼び出し f(t) は、積に見える。1 つでもあれば読まない
    let calls = |s: &str| crate::generic::Scan::new(s).is_none_or(|s| (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(crate::parser::Tok::Var(v)) if matches!(v.as_str(), "f" | "g" | "h" | "u" | "v" | "w" | "F" | "G" | "H" | "phi" | "varphi" | "y") && !all.contains(v)) && matches!(s.tok(k + 1), Some(crate::parser::Tok::LParen | crate::parser::Tok::Prime))));
    if calls(t) || others.iter().filter_map(|l| crate::parser::definition_head(l).zip(l.split_once('='))).any(|((n, _), (_, r))| all.contains(&n) && t.contains(crate::generic::body::written(&n).as_str()) && calls(r)) {
        return None;
    }
    // 作用素 (T_af)(x)=f(x-a) の T は、多項式 T_n ではない
    if ["J", "P", "H", "T", "U", "L", "K", "E", "B"].iter().any(|n| t.contains(n) && sheet.lines.iter().any(|l| l.split_once('=').is_some_and(|(h, _)| h.contains(&format!("({n}"))))) {
        return None;
    }
    // P_n(x)=x^n の行のある P_2 は、その行の P
    if ["J", "P", "H", "T", "U", "L"].iter().any(|n| t.contains(&format!("{n}_")) && others.iter().any(|l| l.split_once('=').is_some_and(|(h, _)| h.trim_start().starts_with(&format!("{n}_")) || h.trim_start().starts_with(&format!("{n}("))))) {
        return None;
    }
    // 汎関数 J(p)=∫p(t)dt の p は関数なので、J(pq) の積は数の積ではない
    if others.iter().filter_map(|l| Some((crate::parser::definition_head(l)?, l.split_once('=')?.1))).any(|((_, args), r)| {
        crate::generic::Scan::new(r).is_some_and(|s| args.iter().any(|a| s.uses(a).any(|k| s.tok(k + 1) == Some(&crate::parser::Tok::LParen))))
    }) {
        return None;
    }
    let (l, r) = (parsed(left)?, parsed(right)?);
    let rules = Rules { sheet: &borrowed, kept: RefCell::default(), special: false.into(), summed: false.into(), used: RefCell::default(), signs: RefCell::default() };
    let (mut a, mut b) = (rules.normal(&l)?, rules.normal(&r)?);
    if !rules.special.get() {
        return None;
    }
    let given = condition.as_ref().and_then(|c| c.split_once('≠')).map(|(a, b)| (a.trim().to_string(), b.trim().to_string()));
    if let Some((m, n)) = given.clone().or_else(|| apart(sheet, t)) {
        // δ_{mn} = 0
        let nodes = [crate::discrete::kronecker::node(Expr::Var(m.clone()), Expr::Var(n.clone())), crate::discrete::kronecker::node(Expr::Var(n), Expr::Var(m))];
        let off = |e: &Expr| e.rewrite(&|x| nodes.contains(x).then(|| num(0.0)));
        if off(&a) != a || off(&b) != b {
            if given.is_none() {
                notes.push("上の行を条件にしました".into());
            }
            a = off(&a);
            b = off(&b);
        }
    }
    let mut free: Vec<String> = [&l, &r].iter().flat_map(|e| letters(e)).filter(|n| !sheet.params.contains_key(n) && !all.contains(n) && n != "p" || t.contains("p") && n == "p" && !t.contains("@prodset")).collect();
    free.sort();
    free.dedup();
    let shown = free.iter().filter(|n| !bound(&l, n) && !bound(&r, n)).map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("、");
    let gap = legendre(&rules, &sub(&a, &b));
    // m = n と m ≠ n
    let kronecker = |e: &Expr, v: f64| e.rewrite(&|x| match x {
        Expr::Bin(BinOp::Sub, one, s) if is(one, 1.0) && matches!(&**s, Expr::Call(Func::Abs, g) if matches!(g.as_slice(), [Expr::Call(Func::Sign, _)])) => Some(num(v)),
        _ => None,
    });
    let split_cases = kronecker(&gap, 0.0) != gap;
    let holds = if split_cases {
        let on = kronecker(&gap, 1.0).substitute(&|n| (n == "m").then(|| Expr::Var("n".into())));
        rules.holds(&kronecker(&gap, 0.0)) && rules.holds(&on)
    } else {
        rules.holds(&gap) || rules.holds(&rules.halved(&gap))
    };
    for n in rules.used.borrow().iter() {
        crate::derivatives::remember(vec![n.clone()]);
    }
    let every = if shown.is_empty() { String::new() } else { format!("。両辺が決まるどの {shown} でも") };
    if holds {
        let how = if rules.summed.get() { "（積分・級数を特殊関数の値に直して比べました。収束する所で）" } else { "（特殊関数の公式で、両辺を同じ形にそろえました）" };
        return told(format!("成り立つ（真）{every}{how}"));
    }
    if split_cases {
        // m = n の値か、m ≠ n の値が違う
        let on = kronecker(&gap, 1.0).substitute(&|n| (n == "m").then(|| Expr::Var("n".into())));
        let off = |e: &Expr| (0..6).filter_map(|k| rules.sample(&rules.restored(e), k)).filter(|v| v.norm() > 1e-6).count() >= 3;
        return if ["m", "n"].iter().all(|n| free.iter().any(|f| f == n)) && off(&on) { told("一般には成り立たない（偽）。m = n のとき、両辺の値が違います".into()) } else { None };
    }
    // 方程式の図になる x, y, z だけの式は、そのまま
    if free.iter().all(|n| matches!(n.as_str(), "x" | "y" | "z")) && !free.is_empty() {
        return None;
    }
    // y=Γ((ν+1)/2)… の ν の行を忘れた図・Y=3+2 sn(…) の定義: 片側が、もう片側に無い文字 1 つだけなら、その文字を決める行
    if [(&l, &r), (&r, &l)].iter().any(|(a, b)| matches!(a, Expr::Var(n) if !letters(b).contains(n))) {
        return None;
    }
    // 片側が数だけの ζ(s)=0 は、解を求める方程式
    if !free.is_empty() && [&l, &r].iter().any(|e| letters(e).iter().all(|n| bound(e, n))) && !t.contains("@int(") && !t.contains("@sum(") {
        return None;
    }
    // P_n(x)=x^n は、その P を決める行。文字の無い ∫…=0 は、数の値で答える今までの道で
    let head: String = left.chars().filter(|c| !c.is_whitespace()).collect();
    let index = ["J", "P", "H", "T", "U", "L"].iter().any(|n| ["x", "t", "z"].iter().any(|x| head == format!("{n}_(n)({x})")));
    if index || free.is_empty() && others.is_empty() && !SPECIAL.iter().any(|w| t.contains(w)) {
        return None;
    }
    let (p, q) = (rules.restored(&a), rules.restored(&b));
    let mut off = Vec::new();
    for k in 0..6 {
        let (Some(u), Some(v)) = (rules.sample(&p, k), rules.sample(&q, k)) else { continue };
        if (u - v).norm() > 1e-6 * (1.0 + u.norm().max(v.norm())) {
            off.push((u, v));
        }
    }
    let (u, v) = *off.first()?;
    if off.len() < 2 && !shown.is_empty() || u.im.abs() > 1e-12 || v.im.abs() > 1e-12 {
        return None;
    }
    let number = crate::critical::num_text;
    told(format!("{}（偽）。反例: 両辺を特殊関数の値に直すと、左辺 {}・右辺 {} になる所があります", if shown.is_empty() || !others.is_empty() { "成り立たない" } else { "一般には成り立たない" }, number(u.re), number(v.re)))
}

/// 式の中で束縛された文字か
fn bound(e: &Expr, n: &str) -> bool {
    let hit = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        hit.set(hit.get() || matches!(x, Expr::Binder { var, .. } if var == n));
        None
    });
    hit.get()
}

/// 名前 `B` の呼び出しを `beta` に
fn replaced(s: &str, name: &str) -> String {
    let Some(scan) = crate::generic::Scan::new(s) else { return s.to_string() };
    let (mut out, mut from) = (String::new(), 0);
    for k in scan.uses(name).collect::<Vec<_>>() {
        if scan.tok(k + 1) != Some(&crate::parser::Tok::LParen) {
            continue;
        }
        out += &scan.chars(from, scan.start(k));
        out += " beta ";
        from = scan.end(k);
    }
    out + &scan.chars(from, scan.len())
}

/// ルジャンドルの関係式 $E(m)K(1-m)+E(1-m)K(m)-K(m)K(1-m)=\frac\pi2$ で、$E(m)K(1-m)$ を消す
fn legendre(r: &Rules, e: &Expr) -> Expr {
    let kept = r.kept.borrow().clone();
    let find = |f: Func| kept.iter().filter_map(move |k| match &k.2 { Expr::Call(g, v) if *g == f => Some((k.1.clone(), v[0].clone())), _ => None }).collect::<Vec<_>>();
    let (ks, es) = (find(Func::EllipticK), find(Func::EllipticE));
    for (e1, m) in &es {
        for (k2, n) in &ks {
            if !r.same(&add(m, n), &num(1.0)) {
                continue;
            }
            let (Some((e2, _)), Some((k1, _))) = (es.iter().find(|x| r.same(&x.1, n)), ks.iter().find(|x| r.same(&x.1, m))) else { continue };
            // E(m) = (π/2 + K K' − E' K)/K'
            let v = |n: &String| Expr::Var(n.clone());
            let by = div(&sub(&add(&div(&Expr::Const(Constant::Pi), &num(2.0)), &mul(&v(k1), &v(k2))), &mul(&v(e2), &v(k1))), &v(k2));
            return crate::bound::put(e, e1, &by);
        }
    }
    e.clone()
}
