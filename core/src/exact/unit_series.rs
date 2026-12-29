//! 無限級数の閉じた形のうち、[`super::infinite_sum`] の型に入らないもの（検算 q11）。
//!
//! - 公比の大きさがちょうど 1（$r\ne1$）: アーベルの定理で $\sum_{k\ge1}\frac{r^k}k=-\ln(1-r)$。$\sum\frac{i^n}n$・$\sum\frac1n\left(\frac{3+4i}5\right)^n$
//! - $\sum\frac{\cos(ak+b)}{k+s}$・$\sum\frac{\sin(ak+b)}{k+s}$: $0<a'<2\pi$（$a'=a-2\pi m$）で
//!   $\sum_{k\ge1}\frac{\cos ka}k=-\ln\left(2\sin\frac{a'}2\right)$、$\sum_{k\ge1}\frac{\sin ka}k=\frac{\pi-a'}2$
//! - 分母が既約の 2 次式 $(k+s)^2+c^2$（$2s$ は整数）: $\sum_{m\ge1}\frac1{m^2+c^2}=\frac{\pi c\coth\pi c-1}{2c^2}$、
//!   $\sum_{m\ge1/2}\frac1{m^2+c^2}=\frac{\pi\tanh\pi c}{2c}$（$m$ は半整数）
//! - $\sum\frac{r^k}{2k+1}$（$\ln\frac{1+\sqrt r}{1-\sqrt r}$ か $\arctan$）
//! - $\sum\frac{x^k}{(2k)!}=\cosh\sqrt x$（$x<0$ なら $\cos\sqrt{-x}$）・$\sum\frac{x^k}{(2k+1)!}=\frac{\sinh\sqrt x}{\sqrt x}$

use super::infinite_sum::{has, linear_in, split_geometric};
use super::num::{self, Int, Nat, Rat};
use super::poly::{self, Poly};
use super::term::{add, call, div, mul, neg, pow, sub, Atom, Term};
use super::{ball, separation, Budget, Stop};
use crate::functions::Func;

/// 有限個の項を足して合わせるときの、項の数の目安
const HEAD: i64 = 400;

fn nf(m: &str) -> Stop {
    Stop::NotFound(m.into())
}

fn no_limit() -> Stop {
    Stop::NotExist("項が 0 に近づかないので発散します".into())
}

fn pi() -> Term {
    Term::Atom(Atom::Pi)
}

fn half() -> Rat {
    Rat::from_parts(Int::ONE, Nat::from(2u8))
}

/// 1 位の極だけの部分分数 $\sum\frac{c_j}{k+s_j}$（$s_j$ は整数）の $(c_j,s_j)$。分子の次数が低くなければ、項が 0 に近づかない
fn simple_parts(n: &Poly, d: &Poly, lo: i64) -> Result<Vec<(Rat, i64)>, Stop> {
    if n.deg() >= d.deg() {
        return Err(no_limit());
    }
    let (_, parts) = poly::apart(n, d, &Budget::new(5_000_000)).ok_or_else(|| nf("分母を因数分解できません"))?;
    parts
        .iter()
        .map(|(numer, f, j)| {
            if *j != 1 || f.deg() != 1 {
                return Err(nf("多重対数（Li₂ など）になる級数はまだ求められません"));
            }
            let s = num::as_int(&(f.0[0].clone() / &f.0[1])).and_then(|s| i64::try_from(&s).ok()).ok_or_else(|| nf("分母のずれが整数でない級数はまだ求められません"))?;
            if lo + s < 1 || lo + s > HEAD {
                return Err(nf("項の分母が 0 になる k があるか、始まりの番号が大きすぎます"));
            }
            Ok((numer.0.first().cloned().unwrap_or(Rat::ZERO) / &f.0[1], s))
        })
        .collect()
}

/// 公比 $r$ の大きさがちょうど 1 のとき（$r\ne1$）の $\sum_{k\ge lo}r^k\frac nd$
pub(super) fn on_circle(r: &Term, n: &Poly, d: &Poly, lo: &Int) -> Result<Term, Stop> {
    let lo = i64::try_from(lo).map_err(|_| nf("和の下端が大きすぎます"))?;
    let one = |t: Term| separation::zero(&sub(t, Term::one()));
    let size = mul(vec![r.clone(), Term::Fn(Func::Conj, vec![r.clone()])]);
    if one(size) != Some(true) || one(r.clone()) != Some(false) {
        return Err(nf("公比の大きさが 1 か、確かめられません"));
    }
    let mut out = Vec::new();
    for (c, s) in simple_parts(n, d, lo)? {
        // Σ_{k≥lo} r^k/(k+s) = r^{−s}(−ln(1−r) − Σ_{m=1}^{lo+s−1} r^m/m)
        let head = (1..lo + s).map(|m| mul(vec![Term::rat(1, m as u64), pow(r.clone(), Term::int(m))])).collect();
        let whole = neg(add(vec![call(Func::Ln, vec![sub(Term::one(), r.clone())]), add(head)]));
        out.push(mul(vec![Term::Num(c), pow(r.clone(), Term::int(-s)), whole]));
    }
    Ok(super::commands::expand(&add(out)))
}

/// $\sum_{k\ge lo}t$ の、項が $\sin(ak+b)$ か $\cos(ak+b)$ を 1 つだけ因子に持つもの。その形でなければ None
pub(super) fn waves(t: &Term, k: &str, lo: &Int) -> Option<Result<Term, Stop>> {
    let factors = if let Term::Mul(v) = t { v.clone() } else { vec![t.clone()] };
    let wave = |f: &Term| matches!(f, Term::Fn(Func::Sin | Func::Cos, v) if v.len() == 1 && has(&v[0], k));
    let (turning, rest): (Vec<Term>, Vec<Term>) = factors.into_iter().partition(wave);
    let [Term::Fn(f, v)] = turning.as_slice() else { return None };
    let (a, b) = linear_in(&v[0], k)?;
    let real = |t: &Term| ball::value(t, 64).ok().filter(|b| b.is_real()).map(|b| b.to_f64().0);
    let (av, _) = (real(&a)?, real(&b)?);
    let (c, r, rest) = split_geometric(&mul(rest), k);
    let minus = r == Term::int(-1);
    if !(r.is_one() || minus) {
        return None;
    }
    let (n, d) = poly::to_rational(&rest, k)?;
    // (−1)^k cos(ak) = cos((a+π)k) （k は整数）
    let a = if minus { add(vec![a, pi()]) } else { a };
    let av = if minus { av + std::f64::consts::PI } else { av };
    // a を (0, 2π) へ
    let m = (av / std::f64::consts::TAU).floor();
    let a = sub(a, mul(vec![Term::int(2 * m as i64), pi()]));
    let inside = ball::value(&a, 128).ok()?;
    let at = inside.to_f64().0;
    if m.abs() > 1e6 || inside.contains_zero() || !(1e-9..std::f64::consts::TAU - 1e-9).contains(&at) {
        return None;
    }
    let first = i64::try_from(lo).ok()?;
    let parts = match simple_parts(&n, &d, first) {
        Ok(p) => p,
        Err(e) => return Some(Err(e)),
    };
    let trig = |f: Func, u: Term| call(f, vec![super::commands::expand(&u)]);
    let mut out = Vec::new();
    for (q, s) in parts {
        let head = |f: Func| add((1..first + s).map(|m| mul(vec![Term::rat(1, m as u64), trig(f, mul(vec![Term::int(m), a.clone()]))])).collect());
        let half_angle = mul(vec![Term::rat(1, 2), a.clone()]);
        let cos = sub(neg(call(Func::Ln, vec![mul(vec![Term::int(2), trig(Func::Sin, half_angle)])])), head(Func::Cos));
        let sin = sub(mul(vec![Term::rat(1, 2), sub(pi(), a.clone())]), head(Func::Sin));
        // k = m − s なので、角は a m + (b − a s)
        let shift = sub(b.clone(), mul(vec![Term::int(s), a.clone()]));
        let (cp, sp) = (trig(Func::Cos, shift.clone()), trig(Func::Sin, shift));
        let v = if *f == Func::Cos { sub(mul(vec![cp, cos]), mul(vec![sp, sin])) } else { add(vec![mul(vec![sp, cos]), mul(vec![cp, sin])]) };
        out.push(mul(vec![Term::Num(q), v]));
    }
    Some(Ok(mul(vec![c, add(out)])))
}

/// $\sum_{k\ge lo}\frac{n_0}{f(k)}$（$f$ は実数の根の無い 2 次式）。閉じた形にならない形なら None
pub(super) fn quadratic(numer: &Poly, f: &Poly, lo: &Rat) -> Option<Term> {
    if f.deg() != 2 || numer.deg() > 0 {
        return None;
    }
    let lead = f.0[2].clone();
    let s = f.0[1].clone() / (&lead + &lead);
    let c2 = f.0[0].clone() / &lead - s.clone() * &s;
    let whole = num::as_int(&s).is_some();
    if num::sign(&c2) <= 0 || !whole && num::as_int(&(s.clone() + &s)).is_none() {
        return None;
    }
    let c = pow(Term::Num(c2.clone()), Term::rat(1, 2));
    let turn = mul(vec![pi(), c.clone()]);
    let both = |f: Func| call(f, vec![turn.clone()]);
    let term = |m: &Rat| Rat::ONE / (m.clone() * m + &c2);
    // m = k + s は from, from + 1, …
    let from = lo.clone() + &s;
    let start = if whole { Rat::ONE } else { half() };
    let full = if whole {
        let coth = div(both(Func::Cosh), both(Func::Sinh));
        div(sub(mul(vec![pi(), c.clone(), coth]), Term::one()), Term::Num(c2.clone() + &c2))
    } else {
        div(mul(vec![pi(), both(Func::Tanh)]), mul(vec![Term::int(2), c]))
    };
    let gap = i64::try_from(&num::as_int(&(from.clone() - &start))?).ok().filter(|g| g.abs() <= HEAD)?;
    let mut rest = Rat::ZERO;
    for j in 0..gap.abs() {
        let at = if gap > 0 { start.clone() + Rat::from(Int::from(j)) } else { from.clone() + Rat::from(Int::from(j)) };
        rest = if gap > 0 { rest - term(&at) } else { rest + term(&at) };
    }
    let top = numer.0.first()?.clone() / lead;
    Some(mul(vec![Term::Num(top), add(vec![full, Term::Num(rest)])]))
}

/// $\sum_{k\ge lo}\frac{r^k}{k+a}$（$a$ は半整数、$r\ne0$ は $\lvert r\rvert<1$ の有理数）: $\sum_{m\ge0}\frac{r^m}{m+\frac12}=\frac{1}{\sqrt r}\ln\frac{1+\sqrt r}{1-\sqrt r}$、
/// $r<0$ なら $\frac{2\arctan\sqrt{-r}}{\sqrt{-r}}$
pub(super) fn half_shift(r: &Term, a: &Rat, lo: i64) -> Option<Term> {
    let q = r.as_rat().filter(|q| !q.is_zero())?;
    let s = i64::try_from(&num::as_int(&(a.clone() - half()))?).ok()?;
    // m = k + s は lo + s から
    let from = lo.checked_add(s)?;
    if *a.denominator() != Nat::from(2u8) || !(0..=HEAD).contains(&from) || s.abs() > HEAD {
        return None;
    }
    let negative = num::sign(q) < 0;
    let root = pow(Term::Num(if negative { -q.clone() } else { q.clone() }), Term::rat(1, 2));
    let full = if negative {
        div(mul(vec![Term::int(2), call(Func::Atan, vec![root.clone()])]), root)
    } else {
        div(call(Func::Ln, vec![div(add(vec![Term::one(), root.clone()]), sub(Term::one(), root.clone()))]), root)
    };
    let head = (0..from).fold(Rat::ZERO, |h, m| h + q.pow(m as isize) / (Rat::from(Int::from(m)) + half()));
    let back = if s >= 0 { Rat::ONE / q.pow(s as isize) } else { q.pow(-s as isize) };
    Some(mul(vec![Term::Num(back), sub(full, Term::Num(head))]))
}

/// $\sum_{k\ge lo}\frac{x^k}{(2k+j)!}$（$x\ne0$ は有理数、$2lo+j\ge0$）
pub(super) fn even_factorial(x: &Rat, j: i64, lo: i64) -> Option<Term> {
    if x.is_zero() || lo.abs() > HEAD || j.abs() > HEAD || 2 * lo + j < 0 {
        return None;
    }
    let negative = num::sign(x) < 0;
    let root = pow(Term::Num(if negative { -x.clone() } else { x.clone() }), Term::rat(1, 2));
    let odd = j.rem_euclid(2);
    // Σ_{i≥0} x^i/(2i+odd)!
    let full = match (odd == 1, negative) {
        (false, false) => call(Func::Cosh, vec![root]),
        (false, true) => call(Func::Cos, vec![root]),
        (true, false) => div(call(Func::Sinh, vec![root.clone()]), root),
        (true, true) => div(call(Func::Sin, vec![root.clone()]), root),
    };
    // 2k + j = 2i + odd
    let shift = (j - odd) / 2;
    let mut head = Rat::ZERO;
    let mut term = Rat::ONE;
    for i in 0..lo + shift {
        head += &term;
        term = term * x / Rat::from(Int::from((2 * i + odd + 1) * (2 * i + odd + 2)));
    }
    let back = if shift >= 0 { Rat::ONE / x.pow(shift as isize) } else { x.pow(-shift as isize) };
    Some(mul(vec![Term::Num(back), sub(full, Term::Num(head))]))
}
