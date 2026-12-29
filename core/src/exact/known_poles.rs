//! ガンマ関数・ゼータ関数の、極のまわりの展開と、極の場所。
//!
//! - $\Gamma(1+t)=\exp\left(-\gamma t+\sum_{k\ge2}\frac{(-1)^k\zeta(k)}{k}t^k\right)$ と $\Gamma(s+1)=s\Gamma(s)$ から、整数の点のまわりは何次まででも
//!   （$\Gamma(-n+t)=\frac{\Gamma(1+t)}{t(t-1)\cdots(t-n)}$ なので $\operatorname{Res}_{z=-n}\Gamma=\frac{(-1)^n}{n!}$）
//! - $\zeta(1+t)=\frac1t+\gamma+O(t)$。次の係数（スティルチェス定数）は式で書けないので、そこで打ち切る（`order` に書くので、足りない計算は値を返さない）
//! - ほかの点では、値だけ（1 次から先は打ち切り）

use super::num::{self, Int, Rat};
use super::series::{compose, s_add, s_exp, s_mul, s_recip, Ser};
use super::term::{call, mul, neg, pow, Atom, Term};
use super::{ball, Stop};
use crate::functions::Func;

/// 極・整数の点の番号の大きさの目安（積の因子の数）
const FAR: i64 = 200;

fn not_found(f: Func) -> Stop {
    Stop::NotFound(format!("{f:?} の展開はまだできません"))
}

/// 値だけの級数（1 次から先は分からない）
fn value_only(f: Func, at: &Term, t: &Ser) -> Ser {
    Ser { terms: vec![(Rat::ZERO, call(f, vec![at.clone()]))], order: t.terms.first().map_or_else(|| t.order.clone(), |x| x.0.clone()) }
}

/// $\Gamma(s)$・$\zeta(s)$ の級数。`at` は s の定数の部分、`t` は残り（指数は正）
pub(super) fn expand(f: Func, at: &Term, t: &Ser, cap: &Rat) -> Result<Ser, Stop> {
    // 複素数の点・文字の点は、極かどうかが分からない
    if !at.is_number() || t.lead().is_none() {
        return Err(not_found(f));
    }
    let whole = at.as_rat().and_then(num::as_int).and_then(|n| i64::try_from(&n).ok());
    if at.as_rat().is_none() {
        // 整数にとても近い数でないこと
        let (re, im) = ball::value(at, 64).map_err(|_| not_found(f))?.to_f64();
        if im.abs() < 1e-9 && (re - re.round()).abs() < 1e-9 {
            return Err(not_found(f));
        }
        return Ok(value_only(f, at, t));
    }
    if f == Func::Zeta {
        return match whole {
            Some(1) => {
                let step = t.terms[0].0.clone();
                let mut out = s_add(&s_recip(t, cap)?, &Ser::constant(Term::Atom(Atom::EulerGamma), cap));
                out.order = out.order.min(step.clone());
                out.terms.retain(|x| x.0 < step);
                Ok(out)
            }
            _ => Ok(value_only(f, at, t)),
        };
    }
    let Some(n) = whole.filter(|n| n.abs() <= FAR) else { return Ok(value_only(f, at, t)) };
    // 極で割ると、下の次数が 1 つ減る
    let wide = cap.clone() + Rat::from(Int::from(2)) * t.terms[0].0.clone();
    let log = compose(
        &|m| {
            Some(match m {
                0 => Term::zero(),
                1 => neg(Term::Atom(Atom::EulerGamma)),
                m => mul(vec![Term::rat(if m % 2 == 0 { 1 } else { -1 }, m as u64), call(Func::Zeta, vec![Term::int(m as i64)])]),
            })
        },
        t,
        &wide,
    )?;
    let mut out = s_exp(&log, &wide)?;
    let shifted = |j: i64| s_add(&Ser::constant(Term::int(j), &wide), t);
    if n >= 1 {
        for j in 1..n {
            out = s_mul(&out, &shifted(j), &wide);
        }
    } else {
        for j in 0..=-n {
            out = s_mul(&out, &s_recip(&shifted(-j), &wide)?, &wide);
        }
    }
    Ok(out)
}

/// $\Gamma(\alpha z+\beta)$・$\zeta(\alpha z+\beta)$ の、中心 `center`・半径 `rad` の円の近くの極。求められなければ None
pub(super) fn poles(f: Func, inside: &Term, z: &str, center: &Term, rad: &Term) -> Option<Vec<Term>> {
    let c = super::solve::poly_in(inside, z).filter(|c| c.len() == 2 && c.iter().all(Term::is_number))?;
    let (beta, alpha) = (&c[0], &c[1]);
    let at = |v: i64| mul(vec![super::term::add(vec![Term::int(v), neg(beta.clone())]), pow(alpha.clone(), Term::int(-1))]);
    if f == Func::Zeta {
        return Some(vec![at(1)]);
    }
    let value = |t: &Term| ball::value(t, 64).ok().map(|b| b.to_f64());
    let (a, b, c, r) = (value(alpha)?, value(beta)?, value(center)?, value(rad)?.0);
    // αc + β から、半径 |α| r の中の 0, −1, −2, …
    let middle = (a.0 * c.0 - a.1 * c.1 + b.0, a.0 * c.1 + a.1 * c.0 + b.1);
    let reach = a.0.hypot(a.1) * r + 1.0;
    if !(middle.0.is_finite() && reach < FAR as f64) {
        return None;
    }
    let (lo, hi) = ((middle.0 - reach).floor() as i64, ((middle.0 + reach).ceil() as i64).min(0));
    Some(if middle.1.abs() > reach { Vec::new() } else { (lo..=hi).map(at).collect() })
}
