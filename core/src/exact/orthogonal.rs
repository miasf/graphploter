//! 直交多項式を、有理数の係数の多項式そのものに開く: $P_3(x)=\frac{5x^3-3x}2$・$T_n$・$U_n$・$H_n$（物理の約束。重み $e^{-x^2}$）・
//! $L_n$・$L_n^{(a)}$・$C_n^{(\lambda)}$・$P_n^m$ と、球面調和関数 $Y_\ell^m(\theta,\phi)$。
//!
//! 次数が 0 以上の整数に決まるときだけ（$P_{5/2}$・$P_n$ の文字の $n$ は、今までどおり関数のまま）。開けば、直交の積分
//! $\int_{-1}^{1}P_2P_3\,dx=0$・$\int_{-\infty}^{\infty}H_3^2e^{-x^2}dx=48\sqrt\pi$ は、多項式の積分として厳密に決まる。

use super::num::{as_int, Int, Rat};
use super::term::{add, call, mul, pow, Atom, Term};
use crate::functions::Func;

/// 0 以上の整数
fn degree(t: &Term) -> Option<usize> {
    let n = integer(t)?;
    usize::try_from(n).ok()
}

fn integer(t: &Term) -> Option<i64> {
    i64::try_from(&as_int(t.as_rat()?)?).ok()
}

fn r(a: i64, b: i64) -> Rat {
    Rat::from(Int::from(a)) / Rat::from(Int::from(b))
}

/// $p_{k+1}=(a_kx+b_k)p_k-c_kp_{k-1}$（`step(k)` が $(a_k,b_k,c_k)$）の $p_n$ の係数（低い次数から）
fn recur(n: usize, first: Vec<Rat>, step: impl Fn(i64) -> (Rat, Rat, Rat)) -> Vec<Rat> {
    let (mut before, mut now) = (vec![Rat::ONE], first);
    if n == 0 {
        return before;
    }
    for k in 1..n {
        let (a, b, c) = step(k as i64);
        let mut next = vec![Rat::ZERO; now.len() + 1];
        for (j, v) in now.iter().enumerate() {
            next[j + 1] = &next[j + 1] + &(&a * v);
            next[j] = &next[j] + &(&b * v);
        }
        for (j, v) in before.iter().enumerate() {
            next[j] = &next[j] - &(&c * v);
        }
        (before, now) = (now, next);
    }
    now
}

fn legendre(n: usize) -> Vec<Rat> {
    recur(n, vec![Rat::ZERO, Rat::ONE], |k| (r(2 * k + 1, k + 1), Rat::ZERO, r(k, k + 1)))
}

/// 係数の並びの、$x$ での値
fn at(c: &[Rat], x: &Term) -> Term {
    add(c
        .iter()
        .enumerate()
        .filter(|(_, v)| !v.is_zero())
        .map(|(k, v)| match k {
            0 => Term::Num(v.clone()),
            1 => mul(vec![Term::Num(v.clone()), x.clone()]),
            _ => mul(vec![Term::Num(v.clone()), pow(x.clone(), Term::int(k as i64))]),
        })
        .collect())
}

fn derived(c: &[Rat], m: usize) -> Vec<Rat> {
    (0..m).fold(c.to_vec(), |c, _| c.iter().enumerate().skip(1).map(|(k, v)| v * &r(k as i64, 1)).collect())
}

fn factorial(n: usize) -> Rat {
    (1..=n as i64).fold(Rat::ONE, |a, k| a * r(k, 1))
}

/// 開いた式（次数が決まらない・この関数でないなら None）
pub(super) fn open(f: Func, args: &[Term]) -> Option<Term> {
    let zero = || Rat::ZERO;
    let two = || r(2, 1);
    Some(match (f, args) {
        (Func::LegendreP, [n, x]) => at(&legendre(degree(n)?), x),
        (Func::LegendreP, [n, m, x]) => {
            let (n, m) = (degree(n)?, integer(m)?);
            let size = usize::try_from(m.abs()).ok()?;
            if size > n {
                return Some(Term::zero());
            }
            // P_n^m = (−1)^m (1−x²)^{m/2} dᵐP_n/dxᵐ、P_n^{−m} = (−1)^m (n−m)!/(n+m)! P_n^m（数値の関数と同じ約束）
            let mut scale = if size % 2 == 1 { -Rat::ONE } else { Rat::ONE };
            if m < 0 {
                scale = factorial(n - size) / factorial(n + size);
            }
            let root = pow(add(vec![Term::int(1), mul(vec![Term::int(-1), pow(x.clone(), Term::int(2))])]), Term::rat(size as i64, 2));
            mul(vec![Term::Num(scale), root, at(&derived(&legendre(n), size), x)])
        }
        (Func::ChebyshevT, [n, x]) => at(&recur(degree(n)?, vec![zero(), Rat::ONE], |_| (two(), zero(), Rat::ONE)), x),
        (Func::ChebyshevU, [n, x]) => at(&recur(degree(n)?, vec![zero(), two()], |_| (two(), zero(), Rat::ONE)), x),
        (Func::HermiteH, [n, x]) => at(&recur(degree(n)?, vec![zero(), two()], |k| (two(), zero(), r(2 * k, 1))), x),
        (Func::LaguerreL, [n, rest @ ..]) => {
            let (a, x) = match rest {
                [x] => (zero(), x),
                [a, x] => (a.as_rat()?.clone(), x),
                _ => return None,
            };
            let first = vec![&a + &Rat::ONE, -Rat::ONE];
            at(&recur(degree(n)?, first, |k| (r(-1, k + 1), (r(2 * k + 1, 1) + &a) / r(k + 1, 1), (r(k, 1) + &a) / r(k + 1, 1))), x)
        }
        (Func::GegenbauerC, [n, l, x]) => {
            let l = l.as_rat()?.clone();
            let first = vec![zero(), two() * &l];
            at(&recur(degree(n)?, first, |k| (two() * (r(k, 1) + &l) / r(k + 1, 1), zero(), (r(k - 1, 1) + two() * &l) / r(k + 1, 1))), x)
        }
        (Func::SphericalHarmonicY, [l, m, theta, phi]) => {
            let (n, m) = (degree(l)?, integer(m)?);
            let size = usize::try_from(m.abs()).ok()?;
            if size > n {
                return Some(Term::zero());
            }
            // Y_ℓ^m = (−1)^m √((2ℓ+1)/(4π)·(ℓ−m)!/(ℓ+m)!) sin^mθ P_ℓ^{(m)}(cos θ) e^{imφ}（m < 0 は、符号 (−1)^m が消える）。
            // sin θ ≥ 0（θ は 0〜π）の約束
            let sign = if m > 0 && size % 2 == 1 { -1 } else { 1 };
            let norm = mul(vec![Term::Num(r(2 * n as i64 + 1, 4) * factorial(n - size) / factorial(n + size)), pow(Term::Atom(Atom::Pi), Term::int(-1))]);
            let turn = call(Func::Exp, vec![mul(vec![Term::Atom(Atom::I), Term::int(m), phi.clone()])]);
            let poly = at(&derived(&legendre(n), size), &call(Func::Cos, vec![theta.clone()]));
            mul(vec![Term::int(sign), pow(norm, Term::rat(1, 2)), pow(call(Func::Sin, vec![theta.clone()]), Term::int(size as i64)), poly, if m == 0 { Term::int(1) } else { turn }])
        }
        _ => return None,
    })
}
