//! 周期の比が無理数の波の和の上限・下限 $\sup_{x\in\mathbb R}(\sin x+\sin\sqrt2x)=2$（担当 ap1）。
//!
//! 角 $\omega_jx+\varphi_j$ の角速度 $\omega_1,\dots,\omega_k$ が有理数の上で 1 次独立なら、角の組は $k$ 次元のトーラスの上で稠密（クロネッカーの定理）。
//! だから $\sum_jg_j(\omega_jx+\varphi_j)$ の上限は、1 つずつの上限の和。取られるかは別の話なので、上限・下限（`@sup`・`@inf`）だけに使う。
//!
//! 1 次独立と言うのは、$\omega_j=q_j\sqrt{m_j}\,\pi^{e_j}$（$q_j$ は有理数、$m_j$ は平方因子の無い正の整数、$e_j$ は整数）で、組 $(m_j,e_j)$ がどれも違うとき
//! （平方因子の無い整数の平方根は有理数の上で 1 次独立、$\pi$ は超越数）

use super::diff::{diff, subst};
use super::num::{self, Int, Rat};
use super::term::{add, mul, Atom, Term};
use crate::functions::Func;

/// 平方因子を調べる数の上限
const ROOT: i64 = 1_000_000;

/// 和 `parts` の、$x$ が限りなく大きくなる範囲の上での上限（`max` でなければ下限）。この形でなければ None
pub(super) fn bound(parts: &[Term], x: &str, max: bool) -> Option<Term> {
    let mut keys = Vec::new();
    let mut total = Vec::new();
    for t in parts {
        if !super::circle::uses(t, x) {
            total.push(t.clone());
            continue;
        }
        let (k, power, angle) = wave(t, x)?;
        let key = speed(&angle, x)?;
        if keys.contains(&key) {
            return None;
        }
        keys.push(key);
        let up = super::extremum::sign(&k).filter(|s| *s != 0)? > 0;
        // g = sin^p・cos^p の値の範囲は、p が奇数なら [−1, 1]、偶数なら [0, 1]
        total.push(match (up == max, power % 2 == 0) {
            (true, _) => k,
            (false, false) => super::term::neg(k),
            (false, true) => Term::zero(),
        });
    }
    (keys.len() > 1).then(|| super::commands::expand(&add(total)))
}

/// $k\sin^p\theta$・$k\cos^p\theta$ の $(k,p,\theta)$
fn wave(t: &Term, x: &str) -> Option<(Term, u32, Term)> {
    let factors = match t {
        Term::Mul(v) => v.clone(),
        t => vec![t.clone()],
    };
    let (with, rest): (Vec<Term>, Vec<Term>) = factors.into_iter().partition(|f| super::circle::uses(f, x));
    let [one] = with.as_slice() else { return None };
    let (base, power) = match one {
        Term::Pow(b, e) => (&**b, e.as_rat().and_then(num::as_int).and_then(|e| u32::try_from(&e).ok()).filter(|e| *e > 0)?),
        t => (t, 1),
    };
    let Term::Fn(Func::Sin | Func::Cos, a) = base else { return None };
    let k = mul(rest);
    (a.len() == 1 && k.is_number()).then(|| (k, power, a[0].clone()))
}

/// 角速度の組 $(m,e)$
fn speed(angle: &Term, x: &str) -> Option<(i64, i64)> {
    let w = super::commands::expand(&diff(angle, x).ok()?);
    if super::circle::uses(&w, x) || w.is_zero() || !subst(angle, x, &Term::zero()).is_number() {
        return None;
    }
    let factors = match &w {
        Term::Mul(v) => v.clone(),
        t => vec![t.clone()],
    };
    let (mut m, mut e) = (1i64, 0i64);
    for f in &factors {
        match f {
            Term::Num(_) => {}
            Term::Atom(Atom::Pi) => e += 1,
            Term::Pow(b, k) => {
                let k = k.as_rat()?.clone();
                match &**b {
                    Term::Atom(Atom::Pi) => e += i64::try_from(&num::as_int(&k)?).ok()?,
                    Term::Num(q) if num::sign(q) > 0 => {
                        // q^{j/2} は、j が奇数なら √q の有理数倍
                        let j = num::as_int(&(k * Rat::from(Int::from(2))))?;
                        if !(j % Int::from(2)).is_zero() {
                            let whole = Rat::from(q.numerator().clone()) * Rat::from(Int::from(q.denominator().clone()));
                            m = m.checked_mul(i64::try_from(&num::as_int(&whole)?).ok()?)?;
                        }
                    }
                    _ => return None,
                }
            }
            _ => return None,
        }
    }
    Some((square_free(m)?, e))
}

/// 平方の因子を除いた数
fn square_free(m: i64) -> Option<i64> {
    if !(1..=ROOT).contains(&m) {
        return None;
    }
    let mut m = m;
    let mut p = 2;
    while p * p <= m {
        while m % (p * p) == 0 {
            m /= p * p;
        }
        p += 1;
    }
    Some(m)
}
