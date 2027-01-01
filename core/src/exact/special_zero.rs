//! 特殊関数・対数・指数の入った数が、恒等式だけでちょうど 0 になるか（検算 q11）。
//!
//! 数の式を $\dfrac{\sum_jc_jm_j}{\sum_kd_kn_k}$ の形にする。$c_j$ は代数的数（[`super::separation`] で 0 かを決める）、$m_j$ は $e^x$・$\pi$・$\ln p$・$\Gamma$・$\zeta$・
//! $\operatorname{erf}$・ベッセル・楕円積分・多重対数の値の積。値は、次の恒等式で引数を代表に寄せてから積にする:
//! - $\Gamma(x+1)=x\Gamma(x)$・$\Gamma(x)\Gamma(1-x)=\frac\pi{\sin\pi x}$・$\Gamma(x)\Gamma(x+\frac12)=2^{1-2x}\sqrt\pi\,\Gamma(2x)$、$\lvert\Gamma(n+bi)\rvert^2$・$\lvert\Gamma(n+\frac12+bi)\rvert^2$
//! - $\zeta(s)=2^s\pi^{s-1}\sin\frac{\pi s}2\Gamma(1-s)\zeta(1-s)$、$\operatorname{erfc}x=1-\operatorname{erf}x$、$\operatorname{erf}(-x)=-\operatorname{erf}x$
//! - ベッセルの漸化式（次数 0 と 1 へ）・半整数の次数・$J_1Y_0-J_0Y_1=\frac2{\pi x}$・$I_0K_1+I_1K_0=\frac1x$
//! - $K(\frac m{m-1})$・$E(\frac m{m-1})$、ルジャンドルの関係式、$K(\frac12)=\frac{\Gamma(1/4)^2}{4\sqrt\pi}$
//! - $\operatorname{Li}_s$ の $s\le1$・$x=\pm1$・$\operatorname{Li}_2$ の反転と $x\mapsto\frac x{x-1}$・$\operatorname{Li}_s(x)+\operatorname{Li}_s(-x)=2^{1-s}\operatorname{Li}_s(x^2)$
//! - $\sin$・$\cosh$ などは指数関数に、$\operatorname{arsinh}$・$\operatorname{artanh}$ は対数に。対数の中身どうしの積が有理数になるものは 1 つに
//!
//! 係数が全部 0 なら、もとの数はちょうど 0（使ったのは恒等式だけ）。残りがあるときは**何も言わない**（ほかの関係があるかもしれない）

use fieldnum::trees::CollectTree as _;
use super::num::{self, Int, Nat, Rat};
use super::separation;
use super::term::{add, call, div, mul, neg, pow, sub, Atom, Term};
use super::values::as_pi_multiple;
use super::ball;
use crate::functions::Func;
use std::collections::BTreeMap;

/// 展開した項の数の目安
const TERMS: usize = 400;
/// 次数・ずらしの目安
const SHIFTS: i64 = 200;
/// 1 つの式に使う仕事の量
const WORK: u64 = 400_000;

/// $e^{x}\prod b_j^{q_j}$
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Mono {
    exp: Term,
    pows: BTreeMap<Term, Rat>,
}

impl Mono {
    fn one() -> Mono {
        Mono { exp: Term::zero(), pows: BTreeMap::new() }
    }

    fn mul(&self, o: &Mono) -> Mono {
        let mut out = self.clone();
        out.exp = add(vec![out.exp, o.exp.clone()]);
        for (b, q) in &o.pows {
            let v = out.pows.get(b).cloned().unwrap_or(Rat::ZERO) + q;
            if v.is_zero() { out.pows.remove(b) } else { out.pows.insert(b.clone(), v) };
        }
        out
    }

    fn pow(&self, q: &Rat) -> Mono {
        Mono { exp: mul(vec![Term::Num(q.clone()), self.exp.clone()]), pows: self.pows.iter().map(|(b, e)| (b.clone(), e.clone() * q)).collect_tree() }
    }
}

/// $\sum c_jm_j$（$c_j$ は代数的数）
type Sum = BTreeMap<Mono, Term>;

fn put(s: &mut Sum, m: Mono, c: Term) {
    let v = match s.remove(&m) {
        Some(old) => add(vec![old, c]),
        None => c,
    };
    if !v.is_zero() {
        s.insert(m, v);
    }
}

fn product(a: &Sum, b: &Sum) -> Option<Sum> {
    if a.len() * b.len() > TERMS {
        return None;
    }
    super::spend((a.len() * b.len()) as u64 * 8);
    let mut out = Sum::new();
    for (m, c) in a {
        for (n, d) in b {
            put(&mut out, m.mul(n), mul(vec![c.clone(), d.clone()]));
        }
    }
    Some(out)
}

#[derive(Debug, Clone)]
struct Frac {
    top: Sum,
    low: Sum,
}

fn single(m: Mono, c: Term) -> Sum {
    let mut s = Sum::new();
    put(&mut s, m, c);
    s
}

impl Frac {
    fn number(c: Term) -> Frac {
        Frac { top: single(Mono::one(), c), low: single(Mono::one(), Term::one()) }
    }

    fn atom(t: Term) -> Frac {
        Frac { top: single(Mono { exp: Term::zero(), pows: [(t, Rat::ONE)].into() }, Term::one()), low: single(Mono::one(), Term::one()) }
    }

    fn add(&self, o: &Frac) -> Option<Frac> {
        if self.low == o.low {
            let mut top = self.top.clone();
            o.top.iter().for_each(|(m, c)| put(&mut top, m.clone(), c.clone()));
            return Some(Frac { top, low: self.low.clone() });
        }
        let mut top = product(&self.top, &o.low)?;
        product(&o.top, &self.low)?.into_iter().for_each(|(m, c)| put(&mut top, m, c));
        Some(Frac { top, low: product(&self.low, &o.low)? }.reduced())
    }

    fn mul(&self, o: &Frac) -> Option<Frac> {
        Some(Frac { top: product(&self.top, &o.top)?, low: product(&self.low, &o.low)? }.reduced())
    }

    fn inv(self) -> Option<Frac> {
        (!self.top.is_empty()).then(|| Frac { top: self.low, low: self.top }.reduced())
    }

    /// 分母が 1 項なら、分子に掛けて消す
    fn reduced(self) -> Frac {
        let Some((m, c)) = self.low.iter().next().filter(|_| self.low.len() == 1) else { return self };
        if *m == Mono::one() && c.is_one() {
            return self;
        }
        let back = m.pow(&-Rat::ONE);
        let by = pow(c.clone(), Term::int(-1));
        let mut top = Sum::new();
        for (n, d) in &self.top {
            put(&mut top, n.mul(&back), mul(vec![d.clone(), by.clone()]));
        }
        Frac { top, low: single(Mono::one(), Term::one()) }
    }

    /// 1 項だけの形（単項式と係数）
    fn alone(&self) -> Option<(Mono, Term)> {
        let ((m, c), (n, d)) = (self.top.iter().next().filter(|_| self.top.len() == 1)?, self.low.iter().next().filter(|_| self.low.len() == 1)?);
        Some((m.mul(&n.pow(&-Rat::ONE)), div(c.clone(), d.clone())))
    }
}

fn i() -> Term {
    Term::Atom(Atom::I)
}

fn pi() -> Term {
    Term::Atom(Atom::Pi)
}

fn e_to(x: Term) -> Term {
    pow(Term::Atom(Atom::E), x)
}

fn r(n: i64, d: u64) -> Term {
    Term::rat(n, d)
}

fn half() -> Rat {
    Rat::from_parts(Int::ONE, Nat::from(2u8))
}

fn small(q: &Rat) -> Option<i64> {
    num::as_int(q).and_then(|k| i64::try_from(&k).ok()).filter(|k| k.abs() <= SHIFTS)
}

/// 値の符号（実数で、0 を含まないとき）
fn sign(t: &Term) -> Option<i32> {
    super::values::real_sign(t)
}

struct Reader {
    /// 対数の中身の代表
    logs: Vec<Term>,
    /// $\operatorname{Li}_2$ の負の引数を $\frac x{x-1}$ に移すか（移さないときは $x^2$ の値と組にする）
    landen: bool,
}

impl Reader {
    fn sum(&mut self, parts: impl IntoIterator<Item = Term>) -> Option<Frac> {
        parts.into_iter().try_fold(Frac::number(Term::zero()), |s, t| s.add(&self.read(&t)?))
    }

    fn power(&mut self, b: Frac, q: &Rat) -> Option<Frac> {
        if let Some((m, c)) = b.alone() {
            // 根は、正の数の積だけ外に出す
            let whole = *q.denominator() == Nat::ONE;
            let positive = || m.pows.keys().all(|t| sign(t) == Some(1) || matches!(t, Term::Fn(Func::Abs, _))) && separation::real_sign(&c) == Some(1) && (m.exp.is_zero() || super::term::is_real_number(&m.exp));
            if whole || positive() {
                return Some(Frac { top: single(m.pow(q), pow(c, Term::Num(q.clone()))), low: single(Mono::one(), Term::one()) });
            }
        }
        let k = small(q).filter(|k| k.abs() <= 24)?;
        let b = if k < 0 { b.inv()? } else { b };
        (0..k.abs()).try_fold(Frac::number(Term::one()), |s, _| s.mul(&b))
    }

    /// $e^x$。$i\pi r$ の部分は 1 のべき根に、$c\ln p$ の部分は $p^c$ に
    fn exp(&mut self, x: &Term) -> Option<Frac> {
        let (mut free, mut root) = (Vec::new(), Vec::new());
        let parts = if let Term::Add(v) = x { v.clone() } else { vec![x.clone()] };
        // e^{ci arctan u} = ((1+iu)/√(1+u²))^c（|c| ≤ 2 の分数か整数の c。偏角は π を超えない）
        let turned = |p: &Term| -> Option<Term> {
            let (c, body) = super::term::split_coeff(p);
            let Term::Mul(v) = &body else { return None };
            let [Term::Atom(Atom::I), Term::Fn(Func::Atan, u)] = v.as_slice() else { return None };
            let u = u.first().filter(|u| separation::real_sign(u).is_some())?;
            if num::as_int(&c).is_none() && (c > Rat::from(Int::from(2)) || c < Rat::from(Int::from(-2))) || small(&c.clone().floor().into()).is_none_or(|k| k.abs() > 24) {
                return None;
            }
            let size = pow(add(vec![Term::one(), pow(u.clone(), Term::int(2))]), r(-1, 2));
            Some(pow(mul(vec![add(vec![Term::one(), mul(vec![i(), u.clone()])]), size]), Term::Num(c)))
        };
        for p in parts {
            let u = e_to(p.clone());
            if separation::algebraic(&u) {
                root.push(u)
            } else if let Some(u) = turned(&p) {
                root.push(u)
            } else {
                free.push(p)
            }
        }
        let m = Mono { exp: add(free), pows: BTreeMap::new() };
        Some(Frac { top: single(m, mul(root)), low: single(Mono::one(), Term::one()) })
    }

    /// 正の代数的数の対数。代表 $v$ と $u^p=qv^k$（$q$ は有理数）の関係があれば、代表で書く
    fn log(&mut self, u: &Term) -> Option<Frac> {
        if u.as_rat().is_some() {
            let v = call(Func::Ln, vec![u.clone()]);
            let parts = if let Term::Add(v) = v { v } else { vec![v] };
            return parts.into_iter().try_fold(Frac::number(Term::zero()), |s, t| {
                let (c, body) = super::term::split_coeff(&t);
                s.add(&if body.is_one() { Frac::number(Term::Num(c)) } else { Frac::atom(body).mul(&Frac::number(Term::Num(c)))? })
            });
        }
        let rational = |w: &Term| -> Option<Rat> {
            let (x, _) = ball::value(w, 64).ok()?.to_f64();
            let q = near_fraction(x)?;
            (separation::zero(&sub(w.clone(), Term::Num(q.clone()))) == Some(true)).then_some(q)
        };
        for p in 1..=4i64 {
            if let Some(q) = rational(&pow(u.clone(), Term::int(p))) {
                return self.log(&Term::Num(q))?.mul(&Frac::number(r(1, p as u64)));
            }
        }
        for v in self.logs.clone() {
            if v == *u {
                break;
            }
            for (p, k) in [(1, 1), (1, -1), (1, 2), (1, -2), (2, 1), (2, -1), (1, 3), (1, -3), (3, 1), (3, -1)] {
                if let Some(q) = rational(&mul(vec![pow(u.clone(), Term::int(p)), pow(v.clone(), Term::int(-k))])) {
                    let known = Frac::atom(call(Func::Ln, vec![v.clone()])).mul(&Frac::number(r(k, p as u64)))?;
                    return known.add(&self.log(&Term::Num(q))?.mul(&Frac::number(r(1, p as u64)))?);
                }
            }
        }
        if !self.logs.contains(u) {
            self.logs.push(u.clone());
        }
        Some(Frac::atom(call(Func::Ln, vec![u.clone()])))
    }

    /// 代数的数の偏角（主値）。π の有理数倍と示せれば、その数
    fn arg(&mut self, u: &Term) -> Option<Frac> {
        let (x, y) = ball::value(u, 64).ok()?.to_f64();
        if x == 0.0 && y == 0.0 {
            return None;
        }
        if let Some(turn) = near_fraction(y.atan2(x) / std::f64::consts::PI).filter(|t| *t > -Rat::ONE) {
            let back = mul(vec![u.clone(), e_to(mul(vec![Term::Num(-turn.clone()), pi(), i()]))]);
            if separation::real_sign(&back) == Some(1) {
                return Frac::atom(pi()).mul(&Frac::number(Term::Num(turn)));
            }
        }
        Some(Frac::atom(Term::Fn(Func::Arg, vec![u.clone()])))
    }

    /// 主値の対数
    fn ln(&mut self, u: &Term) -> Option<Frac> {
        if separation::algebraic(u) {
            if separation::real_sign(u) == Some(1) {
                return self.log(u);
            }
            // ln u = ½ ln|u|² + i Arg u
            let size = super::commands::expand(&mul(vec![u.clone(), Term::Fn(Func::Conj, vec![u.clone()])]));
            let size = if separation::zero(&sub(size.clone(), Term::one())) == Some(true) { Frac::number(Term::zero()) } else { self.log(&size)?.mul(&Frac::number(r(1, 2)))? };
            return size.add(&self.arg(u)?.mul(&Frac::number(i()))?);
        }
        let (m, c) = self.read(u)?.alone()?;
        if separation::real_sign(&c)? != 1 || !(m.exp.is_zero() || super::term::is_real_number(&m.exp)) || !m.pows.keys().all(|t| sign(t) == Some(1)) {
            return None;
        }
        let mut out = self.log(&c)?.add(&self.read(&m.exp)?)?;
        for (b, q) in &m.pows {
            out = out.add(&Frac::atom(call(Func::Ln, vec![b.clone()])).mul(&Frac::number(Term::Num(q.clone())))?)?;
        }
        Some(out)
    }

    /// $\Gamma(q)$（q は有理数で、0 以下の整数でない）
    fn gamma(&mut self, q: &Rat) -> Option<Frac> {
        let below = q.floor();
        let mut f = q.clone() - Rat::from(below.clone());
        let mut k = small(&Rat::from(below))?;
        if f.is_zero() {
            (f, k) = (Rat::ONE, k - 1);
            if k < 0 {
                return None;
            }
        }
        // Γ(f+k) = f(f+1)⋯(f+k−1)Γ(f)
        let mut c = Rat::ONE;
        for j in 0..k.abs() {
            let at = f.clone() + Rat::from(Int::from(if k > 0 { j } else { -j - 1 }));
            c = if k > 0 { c * at } else { c / at };
        }
        let rest = if f == Rat::ONE {
            Frac::number(Term::one())
        } else if f == half() {
            self.power(Frac::atom(pi()), &half())?
        } else if f > half() {
            // Γ(f) = π/(sin πf · Γ(1−f))
            let s = call(Func::Sin, vec![mul(vec![Term::Num(f.clone()), pi()])]);
            Frac::atom(pi()).mul(&Frac::number(pow(s, Term::int(-1))))?.mul(&self.gamma(&(Rat::ONE - &f))?.inv()?)?
        } else {
            let quarter = Rat::from_parts(Int::ONE, Nat::from(4u8));
            let even = |n: &Nat, k: u8| (n.clone() % Nat::from(k)).is_zero();
            let d = f.denominator();
            if even(d, 2) && (!even(d, 4) || f > quarter) {
                // Γ(f) = 2^{1−2f}√π Γ(2f)/Γ(f+½)
                let two = f.clone() + &f;
                let c = pow(Term::int(2), Term::Num(Rat::ONE - &two));
                Frac::number(c).mul(&self.power(Frac::atom(pi()), &half())?)?.mul(&self.gamma(&two)?)?.mul(&self.gamma(&(f + half()))?.inv()?)?
            } else {
                Frac::atom(Term::Fn(Func::Gamma, vec![Term::Num(f)]))
            }
        };
        rest.mul(&Frac::number(Term::Num(c)))
    }

    /// $\lvert\Gamma(a+bi)\rvert^2$（$2a$ が整数、$b\ne0$ は有理数）
    fn gamma_square(&mut self, z: &Term) -> Option<Frac> {
        let (a, b) = super::term::re_im(z)?;
        let (a, b) = (a.as_rat()?.clone(), b.as_rat()?.clone());
        if b.is_zero() {
            return None;
        }
        let whole = *a.denominator() == Nat::ONE;
        if !whole && *a.denominator() != Nat::from(2u8) {
            return None;
        }
        let from = if whole { Rat::ZERO } else { half() };
        let k = small(&(a - &from))?;
        let mut c = if whole { Rat::ONE / &b } else { Rat::ONE };
        for j in 0..k.abs() {
            let at = from.clone() + Rat::from(Int::from(if k > 0 { j } else { -j - 1 }));
            let size = at.clone() * &at + b.clone() * &b;
            c = if k > 0 { c * size } else { c / size };
        }
        let s = Term::Fn(if whole { Func::Sinh } else { Func::Cosh }, vec![mul(vec![Term::Num(b), pi()])]);
        Frac::atom(pi()).mul(&Frac::number(Term::Num(c)))?.mul(&self.read(&s)?.inv()?)
    }

    /// $\operatorname{Li}_s(x)$（$s$ は整数、$x$ は実数の代数的数）
    fn polylog(&mut self, s: i64, x: &Term) -> Option<Frac> {
        let sg = separation::real_sign(x)?;
        let one = |t: &Term| separation::zero(t) == Some(true);
        if sg == 0 {
            return Some(Frac::number(Term::zero()));
        }
        let rest = sub(Term::one(), x.clone());
        if s <= 0 {
            // (x d/dx)^{−s} x/(1−x) = Σ_j a_j (1/(1−x))^j。u = 1/(1−x) は x u' = u² − u
            let n = small(&Rat::from(Int::from(-s))).filter(|n| *n <= 40)?;
            let mut a = vec![Rat::from(Int::from(-1)), Rat::ONE];
            for _ in 0..n {
                let mut b = vec![Rat::ZERO; a.len() + 1];
                for (j, c) in a.iter().enumerate() {
                    let w = c.clone() * Rat::from(Int::from(j as i64));
                    b[j + 1] += &w;
                    b[j] -= &w;
                }
                a = b;
            }
            let u = pow(rest, Term::int(-1));
            return Some(Frac::number(add(a.into_iter().enumerate().map(|(j, c)| mul(vec![Term::Num(c), pow(u.clone(), Term::int(j as i64))])).collect())));
        }
        if s == 1 {
            return self.ln(&rest)?.mul(&Frac::number(Term::int(-1)));
        }
        if one(&rest) {
            return self.read(&call(Func::Zeta, vec![Term::int(s)]));
        }
        let atom = |x: Term| Frac::atom(Term::Fn(Func::Polylog, vec![Term::int(s), x]));
        let minus = |f: Frac| f.mul(&Frac::number(Term::int(-1)));
        if one(&add(vec![x.clone(), Term::one()])) {
            return self.read(&mul(vec![sub(pow(Term::int(2), Term::int(1 - s)), Term::one()), call(Func::Zeta, vec![Term::int(s)])]));
        }
        if sg < 0 {
            let up = neg(x.clone());
            if s == 2 && self.landen {
                // Li₂(x) = −Li₂(x/(x−1)) − ½ln²(1−x)
                let log = self.ln(&rest)?;
                let half_square = log.mul(&log)?.mul(&Frac::number(r(1, 2)))?;
                return minus(self.polylog(2, &div(up, rest))?.add(&half_square)?);
            }
            let square = self.polylog(s, &pow(x.clone(), Term::int(2)))?.mul(&Frac::number(pow(Term::int(2), Term::int(1 - s))))?;
            return square.add(&minus(self.polylog(s, &up)?)?);
        }
        if s == 2 && separation::real_sign(&rest) == Some(1) {
            let past = separation::real_sign(&sub(x.clone(), r(1, 2)))?;
            // Li₂(x) + Li₂(1−x) = π²/6 − ln x ln(1−x)
            let both = self.read(&mul(vec![r(1, 6), pow(pi(), Term::int(2))]))?;
            if past == 0 {
                let log = self.ln(x)?;
                return both.add(&minus(log.mul(&log)?)?)?.mul(&Frac::number(r(1, 2)));
            }
            if past > 0 {
                let logs = self.ln(x)?.mul(&self.ln(&rest)?)?;
                return both.add(&minus(logs)?)?.add(&minus(atom(rest))?);
            }
        }
        Some(atom(x.clone()))
    }

    /// ベッセル関数（次数は整数か半整数、引数は正の実数）
    fn bessel(&mut self, f: Func, n: &Rat, x: &Term) -> Option<Frac> {
        if sign(x)? != 1 || !(separation::algebraic(x) || as_pi_multiple(x).is_some()) {
            return None;
        }
        // Z_{n−1} + s Z_{n+1} = (2n/x) t Z_n
        let (s, t) = match f {
            Func::BesselI => (-1, 1),
            Func::BesselK => (-1, -1),
            _ => (1, 1),
        };
        if *n.denominator() == Nat::from(2u8) {
            return self.half_bessel(f, n, x);
        }
        let k = small(n)?;
        if k < 0 {
            let flip = matches!(f, Func::BesselJ | Func::BesselY) && k % 2 != 0;
            return self.bessel(f, &-n.clone(), x)?.mul(&Frac::number(Term::int(if flip { -1 } else { 1 })));
        }
        let atom = |k: i64| Frac::atom(Term::Fn(f, vec![Term::int(k), x.clone()]));
        let (mut a, mut b) = (atom(0), atom(1));
        if k == 0 {
            return Some(a);
        }
        let over = self.read(&pow(x.clone(), Term::int(-1)))?;
        for j in 1..k {
            // Z_{j+1} = s((2j t/x) Z_j − Z_{j−1})
            let next = b.mul(&over)?.mul(&Frac::number(Term::int(2 * j * t * s)))?.add(&a.mul(&Frac::number(Term::int(-s)))?)?;
            (a, b) = (b, next);
        }
        Some(b)
    }

    /// 次数が半整数のもの: $J_{\frac12}=\sqrt{\frac2{\pi x}}\sin x$・$J_{-\frac12}=\sqrt{\frac2{\pi x}}\cos x$ から漸化式で
    fn half_bessel(&mut self, f: Func, n: &Rat, x: &Term) -> Option<Frac> {
        let k = small(&(n.clone() - half()))?;
        if f == Func::BesselY {
            // Y_{k+½} = (−1)^{k+1} J_{−k−½}
            return self.half_bessel(Func::BesselJ, &-n.clone(), x)?.mul(&Frac::number(Term::int(if k % 2 == 0 { -1 } else { 1 })));
        }
        let front = |c: Term| pow(mul(vec![c, pow(x.clone(), Term::int(-1))]), r(1, 2));
        let two = div(Term::int(2), pi());
        let of = |g: Func| mul(vec![front(two.clone()), Term::Fn(g, vec![x.clone()])]);
        let (low, high, s, t) = match f {
            Func::BesselJ => (of(Func::Cos), of(Func::Sin), 1, 1),
            Func::BesselI => (of(Func::Cosh), of(Func::Sinh), -1, 1),
            _ => {
                let v = mul(vec![front(div(pi(), Term::int(2))), e_to(neg(x.clone()))]);
                (v.clone(), v, -1, -1)
            }
        };
        let (mut a, mut b) = (self.read(&low)?, self.read(&high)?);
        let over = self.read(&pow(x.clone(), Term::int(-1)))?;
        // a = Z_{j−½}, b = Z_{j+½}
        for j in 0..k.max(0) {
            let next = b.mul(&over)?.mul(&Frac::number(Term::int((2 * j + 1) * t * s)))?.add(&a.mul(&Frac::number(Term::int(-s)))?)?;
            (a, b) = (b, next);
        }
        for j in 0..(-1 - k).max(0) {
            // Z_{m−1} = (2m t/x) Z_m − s Z_{m+1}（m = −j − ½）
            let next = a.mul(&over)?.mul(&Frac::number(Term::int(-(2 * j + 1) * t)))?.add(&b.mul(&Frac::number(Term::int(-s)))?)?;
            (b, a) = (a, next);
        }
        Some(if k >= 0 { b } else { a })
    }

    /// 完全楕円積分 $K(m)$・$E(m)$（$m<1$ の実数の代数的数）
    fn elliptic(&mut self, second: bool, m: &Term) -> Option<Frac> {
        let rest = sub(Term::one(), m.clone());
        let side = separation::real_sign(&rest)?;
        if side == 0 && second {
            return Some(Frac::number(Term::one()));
        }
        if side != 1 {
            return None;
        }
        match separation::real_sign(m)? {
            0 => return Frac::atom(pi()).mul(&Frac::number(r(1, 2))),
            -1 => {
                // K(m) = K(m/(m−1))/√(1−m)、E(m) = √(1−m) E(m/(m−1))
                let c = pow(rest.clone(), r(if second { 1 } else { -1 }, 2));
                return self.elliptic(second, &div(neg(m.clone()), rest))?.mul(&Frac::number(c));
            }
            _ => {}
        }
        if separation::real_sign(&sub(m.clone(), r(1, 2)))? == 0 {
            let g = self.gamma(&Rat::from_parts(Int::ONE, Nat::from(4u8)))?;
            let (square, root) = (g.mul(&g)?, self.power(Frac::atom(pi()), &half())?);
            // K = Γ(¼)²/(4√π)、E = K/2 + π/(4K)
            let k = square.mul(&root.clone().inv()?)?.mul(&Frac::number(r(1, 4)))?;
            return if second { k.mul(&Frac::number(r(1, 2)))?.add(&Frac::atom(pi()).mul(&Frac::number(r(1, 4)))?.mul(&k.inv()?)?) } else { Some(k) };
        }
        Some(Frac::atom(Term::Fn(if second { Func::EllipticE } else { Func::EllipticK }, vec![m.clone()])))
    }

    fn read(&mut self, t: &Term) -> Option<Frac> {
        super::spend(8);
        if super::exhausted() {
            return None;
        }
        if separation::algebraic(t) {
            return Some(Frac::number(t.clone()));
        }
        match t {
            Term::Atom(Atom::E) => self.exp(&Term::one()),
            Term::Atom(_) => Some(Frac::atom(t.clone())),
            Term::Add(v) => self.sum(v.clone()),
            Term::Mul(v) => v.iter().try_fold(Frac::number(Term::one()), |s, u| s.mul(&self.read(u)?)),
            Term::Pow(b, e) if **b == Term::Atom(Atom::E) => self.exp(e),
            Term::Pow(b, e) => match e.as_rat() {
                Some(q) => {
                    if let (Term::Fn(Func::Abs, v), Some(k)) = (&**b, small(q).filter(|k| k % 2 == 0)) {
                        if let [Term::Fn(Func::Gamma, z)] = v.as_slice() {
                            let square = self.gamma_square(z.first()?)?;
                            return self.power(square, &Rat::from(Int::from(k / 2)));
                        }
                    }
                    let b = self.read(b)?;
                    self.power(b, q)
                }
                // b^e = e^{e ln b}（b は正の数か、±i・負の数）
                None => {
                    let ln = match &**b {
                        Term::Atom(Atom::I) => mul(vec![r(1, 2), pi(), i()]),
                        Term::Num(q) if num::sign(q) < 0 => add(vec![call(Func::Ln, vec![neg((**b).clone())]), mul(vec![pi(), i()])]),
                        b if separation::real_sign(b) == Some(1) => call(Func::Ln, vec![b.clone()]),
                        b if separation::zero(&add(vec![b.clone(), i()])) == Some(true) => mul(vec![r(-1, 2), pi(), i()]),
                        _ => return None,
                    };
                    self.exp(&super::commands::expand(&mul(vec![(**e).clone(), ln])))
                }
            },
            Term::Fn(f, v) => self.function(*f, v),
            _ => None,
        }
    }

    fn function(&mut self, f: Func, v: &[Term]) -> Option<Frac> {
        match (f, v) {
            (Func::Exp, [u]) => self.exp(u),
            (Func::Sqrt, [u]) => self.read(&pow(u.clone(), r(1, 2))),
            (Func::Ln, [u]) => self.ln(u),
            (Func::Sin | Func::Cos | Func::Sinh | Func::Cosh, [u]) => {
                let turned = matches!(f, Func::Sin | Func::Cos);
                let x = if turned { super::commands::expand(&mul(vec![i(), u.clone()])) } else { u.clone() };
                let (a, b) = (self.exp(&x)?, self.exp(&super::commands::expand(&neg(x)))?);
                let odd = matches!(f, Func::Sin | Func::Sinh);
                let c = if f == Func::Sin { mul(vec![r(-1, 2), i()]) } else { r(1, 2) };
                a.add(&b.mul(&Frac::number(Term::int(if odd { -1 } else { 1 })))?)?.mul(&Frac::number(c))
            }
            (Func::Tan | Func::Tanh | Func::Cot | Func::Sec | Func::Csc, [_]) => {
                let (s, c) = if f == Func::Tanh { (Func::Sinh, Func::Cosh) } else { (Func::Sin, Func::Cos) };
                let one = Frac::number(Term::one());
                let (top, low) = match f {
                    Func::Cot => (self.function(c, v)?, self.function(s, v)?),
                    Func::Sec => (one, self.function(c, v)?),
                    Func::Csc => (one, self.function(s, v)?),
                    _ => (self.function(s, v)?, self.function(c, v)?),
                };
                top.mul(&low.inv()?)
            }
            (Func::Abs, [u]) => match sign(u) {
                Some(s) => self.read(&if s < 0 { neg(u.clone()) } else { u.clone() }),
                None => {
                    // |c e^{x+iy} ∏b^q| = |c| e^x ∏b^q（b は正の数）
                    let known = self.read(u).and_then(|f| f.alone()).filter(|(m, _)| m.pows.keys().all(|b| sign(b) == Some(1)));
                    let Some((m, c)) = known else { return Some(Frac::atom(Term::Fn(f, v.to_vec()))) };
                    let exp = if m.exp.is_zero() { Term::zero() } else { super::term::re_im(&super::commands::expand(&m.exp))?.0 };
                    let c = if separation::algebraic(&c) { Term::Fn(Func::Abs, vec![c]) } else { return None };
                    Some(Frac { top: single(Mono { exp, pows: m.pows }, c), low: single(Mono::one(), Term::one()) })
                }
            },
            // 実数の逆三角関数は、複素数の偏角に。複素数の arctan u = (ln(1+iu) − ln(1−iu))/2i
            (Func::Atan | Func::Asin | Func::Acos | Func::Arg, [u]) if separation::algebraic(u) => {
                let side = || pow(sub(Term::one(), pow(u.clone(), Term::int(2))), r(1, 2));
                let turned = |x: Term, y: Term| add(vec![x, mul(vec![i(), y])]);
                let real = separation::real_sign(u).is_some();
                match f {
                    Func::Arg => self.arg(u),
                    Func::Atan if real => self.arg(&turned(Term::one(), u.clone())),
                    Func::Atan => {
                        let (a, b) = (turned(Term::one(), u.clone()), turned(Term::one(), neg(u.clone())));
                        let gap = self.ln(&a)?.add(&self.ln(&b)?.mul(&Frac::number(Term::int(-1)))?)?;
                        gap.mul(&Frac::number(mul(vec![r(-1, 2), i()])))
                    }
                    _ if !real || separation::real_sign(&sub(Term::one(), pow(u.clone(), Term::int(2)))).is_none_or(|s| s < 0) => None,
                    Func::Asin => self.arg(&turned(side(), u.clone())),
                    _ => self.arg(&turned(u.clone(), side())),
                }
            }
            (Func::Gamma, [u]) => match u.as_rat() {
                Some(q) => self.gamma(&q.clone()),
                None => {
                    // Γ(z+k) = z(z+1)⋯Γ(z)。0 < Re z ≤ 1 へ
                    let (a, b) = super::term::re_im(u)?;
                    let k = small(&Rat::from(a.as_rat()?.ceil()))? - 1;
                    let z = sub(u.clone(), Term::int(k));
                    if !separation::algebraic(&b) {
                        return None;
                    }
                    let c = mul((0..k.abs()).map(|j| add(vec![z.clone(), Term::int(if k > 0 { j } else { -j - 1 })])).collect());
                    let c = if k < 0 { pow(c, Term::int(-1)) } else { c };
                    Frac::atom(Term::Fn(f, vec![z])).mul(&Frac::number(c))
                }
            },
            (Func::Beta, [a, b]) => {
                let of = |t: Term| Term::Fn(Func::Gamma, vec![t]);
                let top = self.read(&of(a.clone()))?.mul(&self.read(&of(b.clone()))?)?;
                top.mul(&self.read(&of(add(vec![a.clone(), b.clone()])))?.inv()?)
            }
            (Func::Zeta, [u]) => {
                let q = u.as_rat()?.clone();
                if num::as_int(&q).is_some() {
                    let v = call(f, v.to_vec());
                    return if matches!(v, Term::Fn(..)) { Some(Frac::atom(v)) } else { self.read(&v) };
                }
                if q > half() {
                    return Some(Frac::atom(Term::Fn(f, v.to_vec())));
                }
                let rest = Rat::ONE - &q;
                let c = mul(vec![pow(Term::int(2), u.clone()), call(Func::Sin, vec![mul(vec![r(1, 2), u.clone(), pi()])])]);
                let p = self.power(Frac::atom(pi()), &-rest.clone())?;
                Frac::number(c).mul(&p)?.mul(&self.gamma(&rest)?)?.mul(&Frac::atom(Term::Fn(f, vec![Term::Num(rest)])))
            }
            (Func::Eta, [s]) => self.read(&mul(vec![sub(Term::one(), pow(Term::int(2), sub(Term::one(), s.clone()))), call(Func::Zeta, vec![s.clone()])])),
            (Func::Erfc, [u]) => Frac::number(Term::one()).add(&self.function(Func::Erf, std::slice::from_ref(u))?.mul(&Frac::number(Term::int(-1)))?),
            (Func::Erf | Func::Erfi, [u]) => match (separation::zero(u), sign(u)) {
                (Some(true), _) => Some(Frac::number(Term::zero())),
                (_, Some(-1)) => Frac::atom(Term::Fn(f, vec![neg(u.clone())])).mul(&Frac::number(Term::int(-1))),
                (_, Some(_)) => Some(Frac::atom(Term::Fn(f, v.to_vec()))),
                _ => None,
            },
            (Func::BesselJ | Func::BesselY | Func::BesselI | Func::BesselK, [n, x]) => self.bessel(f, &n.as_rat()?.clone(), x),
            (Func::EllipticK, [m]) => self.elliptic(false, m),
            (Func::EllipticE, [m]) => self.elliptic(true, m),
            (Func::Polylog, [s, x]) if separation::algebraic(x) => self.polylog(small(s.as_rat()?)?, x),
            _ => None,
        }
    }
}

/// 分母の小さい分数（連分数）。近い分数が無ければ None
fn near_fraction(x: f64) -> Option<Rat> {
    if !x.is_finite() || x.abs() > 1e9 {
        return None;
    }
    let (mut y, mut a, mut b) = (x, (1i128, 0i128), (0i128, 1i128));
    for _ in 0..24 {
        let n = y.floor();
        a = (n as i128 * a.0 + a.1, a.0);
        b = (n as i128 * b.0 + b.1, b.0);
        if b.0 > 100_000 {
            return None;
        }
        if (a.0 as f64 / b.0 as f64 - x).abs() <= 1e-13 * (1.0 + x.abs()) {
            return Some(Rat::from_parts(Int::from(a.0), Nat::from(b.0 as u128)));
        }
        y = 1.0 / (y - n);
    }
    None
}

/// $\operatorname{arsinh}$・$\operatorname{arcosh}$・$\operatorname{artanh}$ を対数に直した式
fn opened(t: &Term) -> Term {
    let all = |v: &[Term]| v.iter().map(opened).collect::<Vec<_>>();
    match t {
        Term::Add(v) => add(all(v)),
        Term::Mul(v) => mul(all(v)),
        Term::Pow(b, e) => pow(opened(b), opened(e)),
        Term::Fn(f, v) => {
            let v = all(v);
            let ln = |u: Term| call(Func::Ln, vec![u]);
            match (f, v.as_slice()) {
                (Func::Asinh, [x]) => ln(add(vec![x.clone(), pow(add(vec![pow(x.clone(), Term::int(2)), Term::one()]), r(1, 2))])),
                (Func::Acosh, [x]) if sign(&sub(x.clone(), Term::one())) == Some(1) => ln(add(vec![x.clone(), pow(sub(pow(x.clone(), Term::int(2)), Term::one()), r(1, 2))])),
                (Func::Atanh, [x]) if sign(&sub(Term::one(), pow(x.clone(), Term::int(2)))) == Some(1) => {
                    mul(vec![r(1, 2), ln(div(add(vec![Term::one(), x.clone()]), sub(Term::one(), x.clone())))])
                }
                _ => call(*f, v),
            }
        }
        _ => t.clone(),
    }
}

/// 積の関係式（$J_0Y_1=J_1Y_0-\frac2{\pi x}$・$I_1K_0=\frac1x-I_0K_1$・ルジャンドル）で、片方の積を消した和
fn related(s: &Sum) -> Option<Sum> {
    let mut todo: Vec<(Mono, Term)> = s.iter().map(|(m, c)| (m.clone(), c.clone())).collect();
    let mut out = Sum::new();
    let mut steps = 0;
    while let Some((m, c)) = todo.pop() {
        steps += 1;
        if steps > 4 * TERMS {
            return None;
        }
        let has = |f: Func, v: &[Term]| m.pows.get(&Term::Fn(f, v.to_vec())).is_some_and(|q| *q >= Rat::ONE);
        // (消す 2 つ, かわりの積（関数と引数）と係数の並び)
        type Values = Vec<(Func, Vec<Term>)>;
        let found: Option<(Values, Vec<(Values, Term, bool)>)> = m.pows.keys().find_map(|k| {
            let Term::Fn(f, v) = k else { return None };
            match (f, v.as_slice()) {
                (Func::BesselY, [n, x]) if n.is_one() && has(Func::BesselJ, &[Term::zero(), x.clone()]) => {
                    let (a, b) = (vec![Term::zero(), x.clone()], vec![Term::one(), x.clone()]);
                    let over = pow(x.clone(), Term::int(-1));
                    Some((vec![(Func::BesselY, b.clone()), (Func::BesselJ, a.clone())], vec![(vec![(Func::BesselJ, b), (Func::BesselY, a)], Term::one(), false), (vec![], mul(vec![Term::int(-2), over]), true)]))
                }
                (Func::BesselI, [n, x]) if n.is_one() && has(Func::BesselK, &[Term::zero(), x.clone()]) => {
                    let (a, b) = (vec![Term::zero(), x.clone()], vec![Term::one(), x.clone()]);
                    Some((vec![(Func::BesselI, b.clone()), (Func::BesselK, a.clone())], vec![(vec![(Func::BesselI, a), (Func::BesselK, b)], Term::int(-1), false), (vec![], pow(x.clone(), Term::int(-1)), false)]))
                }
                (Func::EllipticE, [x]) if sign(&sub(r(1, 2), x.clone())) == Some(1) => {
                    // E(m)K(1−m) = π/2 + K(m)K(1−m) − E(1−m)K(m)
                    let y = sub(Term::one(), x.clone());
                    let (x, y) = (vec![x.clone()], vec![y]);
                    has(Func::EllipticK, &y).then(|| {
                        (vec![(Func::EllipticE, x.clone()), (Func::EllipticK, y.clone())], vec![
                            (vec![(Func::EllipticK, x.clone()), (Func::EllipticK, y.clone())], Term::one(), false),
                            (vec![(Func::EllipticE, y), (Func::EllipticK, x)], Term::int(-1), false),
                            (vec![], r(-1, 2), true),
                        ])
                    })
                }
                _ => None,
            }
        });
        let Some((gone, with)) = found else {
            put(&mut out, m, c);
            continue;
        };
        let of = |v: Values, q: Rat| v.into_iter().fold(Mono::one(), |s, (f, a)| s.mul(&Mono { exp: Term::zero(), pows: [(Term::Fn(f, a), q.clone())].into() }));
        let rest = m.mul(&of(gone.clone(), -Rat::ONE));
        let legendre = gone[0].0 == Func::EllipticE;
        for (v, d, circle) in with {
            // 印の付いた項は π の付く定数: 2/(πx) と π/2
            let mut n = rest.mul(&of(v, Rat::ONE));
            if circle {
                n = n.mul(&Mono { exp: Term::zero(), pows: [(pi(), if legendre { Rat::ONE } else { -Rat::ONE })].into() });
            }
            let d = if circle && legendre { neg(d) } else { d };
            todo.push((n, mul(vec![c.clone(), d])));
        }
    }
    Some(out)
}

/// 係数の比が有理数の、偏角の和 $\sum k_j\operatorname{Arg}u_j+k_0\pi$ と対数の和 $\sum k_j\ln a_j$ のうち、ちょうど 0 になるものを除いた和。
/// 偏角の和は、$\prod u_j^{k_j}e^{ik_0\pi}$ が正の実数で、値が 1 より小さければ 0。対数の和は、$\prod a_j^{k_j}=1$ なら 0
fn combined(s: &Sum) -> Sum {
    let mut out = s.clone();
    for f in [Func::Arg, Func::Ln] {
        // 残りの因子 → (中身, 係数)
        let mut groups: BTreeMap<Mono, Vec<(Term, Term, Mono)>> = BTreeMap::new();
        for (m, c) in &out {
            let mut own = m.pows.iter().filter(|(b, _)| matches!(b, Term::Fn(g, _) if *g == f));
            let (Some((b, q)), None) = (own.next(), own.next()) else { continue };
            let (Term::Fn(_, v), true) = (b, *q == Rat::ONE) else { continue };
            let mut rest = m.clone();
            rest.pows.remove(b);
            groups.entry(rest).or_default().push((v[0].clone(), c.clone(), m.clone()));
        }
        for (rest, mut terms) in groups {
            let circle = rest.mul(&Mono { exp: Term::zero(), pows: [(pi(), Rat::ONE)].into() });
            let turns = if f == Func::Arg { out.get(&circle).cloned() } else { None };
            let first = terms[0].1.clone();
            let ratio = |c: &Term| -> Option<Rat> {
                let w = div(c.clone(), first.clone());
                let (x, _) = ball::value(&w, 64).ok()?.to_f64();
                near_fraction(x).filter(|q| separation::zero(&sub(w, Term::Num(q.clone()))) == Some(true))
            };
            let Some(qs) = terms.iter().map(|t| ratio(&t.1)).collect::<Option<Vec<_>>>() else { continue };
            let Some(q0) = turns.as_ref().map_or(Some(Rat::ZERO), &ratio) else { continue };
            let scale = qs.iter().chain([&q0]).fold(Int::ONE, |l, q| num::lcm(&l, &Int::from(q.denominator().clone())));
            let whole = |q: &Rat| num::as_int(&(q.clone() * Rat::from(scale.clone()))).and_then(|k| i64::try_from(&k).ok()).filter(|k| k.abs() <= 48);
            let (Some(ks), Some(k0)) = (qs.iter().map(whole).collect::<Option<Vec<_>>>(), whole(&q0)) else { continue };
            let product = Term::Mul(terms.iter().zip(&ks).map(|(t, k)| pow(t.0.clone(), Term::int(*k))).collect());
            let gone = if f == Func::Ln {
                separation::zero(&sub(product, Term::one())) == Some(true)
            } else {
                let angle = |t: &Term| ball::value(t, 64).ok().map(|b| b.to_f64()).map(|(x, y)| y.atan2(x));
                let sum = terms.iter().zip(&ks).map(|(t, k)| Some(angle(&t.0)? * *k as f64)).sum::<Option<f64>>();
                let sign = Term::int(if k0 % 2 == 0 { 1 } else { -1 });
                sum.is_some_and(|v| (v + k0 as f64 * std::f64::consts::PI).abs() < 1.0) && separation::real_sign(&Term::Mul(vec![sign, product])) == Some(1)
            };
            if gone {
                terms.drain(..).for_each(|t| {
                    out.remove(&t.2);
                });
                if turns.is_some() {
                    out.remove(&circle);
                }
            }
        }
    }
    out
}

/// 数の式が、恒等式だけでちょうど 0 と示せるか（示せないときは false で、0 でないという意味ではない）
pub(crate) fn proved(d: &Term) -> bool {
    if !d.is_number() {
        return false;
    }
    if let Some(answer) = separation::zero(d) {
        return answer;
    }
    // 呼ぶ側の仕事の残りによらず、同じ式には同じ答えを出す
    let (found, used) = super::with_work_limit(WORK, || {
        let d = super::commands::expand(&opened(d));
        let gone = |s: &Sum| s.values().all(|c| separation::zero(c) == Some(true)) || combined(s).values().all(|c| separation::zero(c) == Some(true));
        [true, false].into_iter().any(|landen| {
            let Some(f) = (Reader { logs: Vec::new(), landen }).read(&d) else { return false };
            gone(&f.top) || related(&f.top).is_some_and(|s| gone(&s))
        })
    });
    super::spend(used / 16);
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f(f: Func, v: Vec<Term>) -> Term {
        Term::Fn(f, v)
    }

    #[test]
    fn gamma_identities() {
        // Γ(1/6) = 2^{−1/3} √(3/π) Γ(1/3)²
        let g = |n, d| f(Func::Gamma, vec![r(n, d)]);
        let right = |c: Term| mul(vec![c, pow(Term::int(2), r(-1, 3)), pow(div(Term::int(3), pi()), r(1, 2)), pow(g(1, 3), Term::int(2))]);
        assert!(proved(&sub(g(1, 6), right(Term::one()))));
        assert!(!proved(&sub(g(1, 6), right(Term::int(2)))));
        assert!(proved(&sub(mul(vec![g(1, 8), g(5, 8)]), mul(vec![pow(Term::int(2), r(3, 4)), pow(pi(), r(1, 2)), g(1, 4)]))));
    }

    #[test]
    fn bessel_products() {
        let b = |k, n| f(k, vec![Term::int(n), Term::int(3)]);
        let w = |c| sub(sub(mul(vec![b(Func::BesselJ, 1), b(Func::BesselY, 0)]), mul(vec![b(Func::BesselJ, 0), b(Func::BesselY, 1)])), div(Term::int(c), mul(vec![Term::int(3), pi()])));
        assert!(proved(&w(2)));
        assert!(!proved(&w(3)));
        let k = sub(add(vec![mul(vec![b(Func::BesselI, 0), b(Func::BesselK, 1)]), mul(vec![b(Func::BesselI, 1), b(Func::BesselK, 0)])]), r(1, 3));
        assert!(proved(&k));
    }

    #[test]
    fn dilogarithms() {
        let l = |t: Term| f(Func::Polylog, vec![Term::int(2), t]);
        let ln = |t: Term| f(Func::Ln, vec![t]);
        // Li₂(1/5) + Li₂(−1/4) = −½ ln²(4/5)
        let s = |c| add(vec![l(r(1, 5)), l(r(-1, 4)), mul(vec![r(1, c), pow(sub(ln(Term::int(4)), ln(Term::int(5))), Term::int(2))])]);
        assert!(proved(&s(2)));
        assert!(!proved(&s(3)));
        // Li₂(1/3) + Li₂(−1/3) = ½ Li₂(1/9)
        assert!(proved(&add(vec![l(r(1, 3)), l(r(-1, 3)), mul(vec![r(-1, 2), l(r(1, 9))])])));
    }
}
