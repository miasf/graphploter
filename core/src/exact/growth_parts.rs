//! 級数の項 $c_k$ の増え方のうち、[`super::circle::parts`] が式の形だけでは分けられないもの（検算 q11）。
//!
//! - [`smooth`]: $k\to\infty$ の展開（[`super::series`]）の先頭 $C\,k^{-r}(\ln k)^q$ から。打ち消し合う $\sqrt{k+1}-\sqrt k$・$1-\cos\frac1k$・
//!   $\frac1k-\ln(1+\frac1k)$ と、指数の動く $k^{-1-1/k}$・$2^{-\ln k}=k^{-\ln2}$・$e^{-\sqrt k}$。展開できる式は、いつか単調なので、
//!   符号の変わる因子 $\omega^k$ を掛けたときも、項が 0 に近づけば収束する（ディリクレの判定法）
//! - [`turned`]: $\cos k\pi=(-1)^k$・$\sin^2k=\frac{1-\cos2k}2$・$\frac1{2^k+k}$（いちばん大きい部分だけの逆数。残りは指数の速さで小さい）
//! - [`by_parity`]: $(2+(-1)^k)^k$ を、偶数番の $3^k$ と奇数番の $1$ に
//! - [`paired`]: $(-1)^k$ が分母などにも入る項 $\frac{(-1)^k}{k+(-1)^k}$。$k$ の偶奇で 2 つの項に分け、どちらも 0 に近づくなら、
//!   隣り合う 2 項の和の級数と、収束・発散が同じ

use super::circle::{self, Part};
use super::infinite_sum::{has, linear_in};
use super::num::{self, Int, Nat, Rat};
use super::series::{self, Map, LOG_H};
use super::term::{add, call, div, mul, pow, Atom, Term};
use super::{diff, solve};
use crate::functions::Func;

/// どんな $k$ のべきよりも速いことを表す指数
const HUGE: i64 = 1_000_000;

fn int(n: i64) -> Rat {
    Rat::from(Int::from(n))
}

fn one() -> Part {
    Part { mag: Term::one(), turn: 0.0, s: Rat::ZERO, p: Rat::ZERO, q: 0 }
}

/// 数の指数。無理数は近い分数で持つが、比べる相手（-1・0 などの分母の小さい分数）と見分けられないほど近ければ None
fn exponent(t: &Term) -> Option<Rat> {
    if let Some(q) = t.as_rat() {
        return Some(q.clone());
    }
    let v = circle::real(t)?;
    let near = (1..=12).any(|q| (v * q as f64 - (v * q as f64).round()).abs() < 1e-9);
    if near || v.abs() > 1e6 {
        return None;
    }
    Some(Rat::from_parts(Int::from((v * f64::from(1 << 30)).round() as i64), Nat::from(1u64 << 30)))
}

/// 係数 $c(\ell)$（$\ell=\ln h=-\ln k$ の多項式）の、$\ell$ のいちばん高い次数と係数
fn logs(c: &Term) -> Option<(i64, Term)> {
    let v = solve::poly_in(c, LOG_H)?;
    let q = v.iter().rposition(|t| !t.is_zero())?;
    circle::complex(&v[q]).filter(|z| z.norm() > 0.0)?;
    Some((q as i64, v[q].clone()))
}

/// $e^{E(k)}$ の形の増え方
fn exponential(e: &Term, k: &str) -> Option<Part> {
    let s = series::expand(e, k, &Map::Infinite(1), &int(2)).ok()?;
    if s.order <= Rat::ZERO {
        return None;
    }
    let mut out = one();
    let mut first = true;
    for (at, c) in &s.terms {
        if num::sign(at) > 0 {
            break;
        }
        if c.is_zero() || c.is_number() && circle::complex(c).is_none_or(|v| v.norm() < 1e-300) {
            continue;
        }
        let (q, top) = logs(c)?;
        // ℓ → −∞ なので、奇数次は向きが逆
        let up = circle::real(&top)? > 0.0;
        let up = if q % 2 == 0 { up } else { !up };
        let linear = *at == -Rat::ONE;
        if num::sign(at) < 0 {
            if first && linear && q == 0 {
                out.mag = pow(Term::Atom(Atom::E), top);
            } else if first {
                let way = if up { HUGE } else { -HUGE };
                // k より速い指数は、階乗の側で比べる
                if *at < -Rat::ONE || linear { out.s = int(way) } else { out.p = int(way) }
                return Some(out);
            } else if q == 0 || !linear {
                // e^{ak+b√k}: 大きさ e^a のまま、べきより速い（遅い）因子
                out.p = int(if up { HUGE } else { -HUGE });
                return Some(out);
            }
            first = false;
            continue;
        }
        // 定数の項 c₀ + c₁ℓ: k^{−c₁}
        match q {
            0 => {}
            1 => out.p = -exponent(&top)?,
            _ => out.p = int(if up { HUGE } else { -HUGE }),
        }
    }
    Some(out)
}

/// $k\to\infty$ の展開の先頭から
fn smooth(t: &Term, k: &str) -> Option<Part> {
    match t {
        Term::Pow(b, e) if has(e, k) && !(has(b, k) && circle::real(&diff::subst(b, k, &Term::int(1 << 20))).is_none_or(|v| v <= 0.0)) => {
            if !has(b, k) && circle::real(b)? <= 0.0 {
                return None;
            }
            return exponential(&mul(vec![(**e).clone(), call(Func::Ln, vec![(**b).clone()])]), k);
        }
        Term::Fn(Func::Exp, v) if v.len() == 1 && has(&v[0], k) => return exponential(&v[0], k),
        // k^{−ln 2}: 無理数の指数
        Term::Pow(b, e) if e.as_rat().is_none() => {
            let one = smooth(b, k).filter(|p| p.q == 0 && num::sign(&p.s) == 0 && p.mag.is_one())?;
            circle::real(&diff::subst(b, k, &Term::int(1 << 20))).filter(|v| *v > 0.0)?;
            return Some(Part { p: exponent(&mul(vec![Term::Num(one.p.clone()), (**e).clone()]))?, ..one });
        }
        _ => {}
    }
    let (at, c) = series::leading(t, k, &Map::Infinite(1)).ok()?;
    let (q, _) = logs(&c)?;
    Some(Part { p: -at, q, ..one() })
}

/// 三角関数の半分の角・$k$ の偶奇で決まる因子・いちばん大きい部分の逆数
fn turned(t: &Term, k: &str, parts: &dyn Fn(&Term) -> Option<Vec<Part>>) -> Option<Vec<Part>> {
    match t {
        // cos(mπk+c) = (−1)^{mk} cos c
        Term::Fn(f @ (Func::Sin | Func::Cos), v) if v.len() == 1 => {
            let (a, c) = linear_in(&v[0], k)?;
            let m = div(a, Term::Atom(Atom::Pi)).as_rat().and_then(num::as_int)?;
            let at = call(*f, vec![c]);
            if at.is_zero() {
                return Some(Vec::new());
            }
            circle::real(&at).filter(|v| v.abs() > 1e-12)?;
            let odd = !(m % Int::from(2)).is_zero();
            Some(vec![Part { turn: if odd { 0.5 } else { 0.0 }, ..one() }])
        }
        // |sin(βk+γ)| は、平均が正の決まった数のまわりの振動。平均の分だけで収束・発散が決まる（残りは、番号の 1 次式の三角関数の和）
        Term::Fn(Func::Abs, v) if v.len() == 1 => match &v[0] {
            Term::Mul(fs) => {
                let each = fs.iter().map(|f| parts(&call(Func::Abs, vec![f.clone()]))).collect::<Option<Vec<_>>>()?;
                each.into_iter().try_fold(one(), |s, v| if let [p] = v.as_slice() { Some(s.times(p)) } else { None }).map(|p| vec![p])
            }
            f @ Term::Fn(Func::Sin | Func::Cos, u) if u.len() == 1 => {
                linear_in(&u[0], k).filter(|(a, c)| circle::real(a).is_some() && circle::real(c).is_some())?;
                // 1 周期の全部で 0 になるのは、sin(mπk) と cos((m+½)π) だけ
                match turned(f, k, parts) {
                    Some(v) if v.is_empty() => Some(v),
                    _ => Some(vec![one()]),
                }
            }
            _ => None,
        },
        // sin²u = (1 − cos 2u)/2
        Term::Pow(b, e) if e.as_rat() == Some(&int(2)) => {
            let Term::Fn(f @ (Func::Sin | Func::Cos), v) = &**b else { return None };
            let [u] = v.as_slice() else { return None };
            let sign = if *f == Func::Sin { -1 } else { 1 };
            let twice = call(Func::Cos, vec![super::commands::expand(&mul(vec![Term::int(2), u.clone()]))]);
            parts(&add(vec![Term::rat(1, 2), mul(vec![Term::rat(sign, 2), twice])]))
        }
        Term::Pow(b, e) if !has(e, k) => {
            let e = e.as_rat()?;
            let inner = parts(b)?;
            let size = |p: &Part| Some((p.s.to_f64().value(), circle::real(&p.mag)?));
            let sizes = inner.iter().map(size).collect::<Option<Vec<_>>>()?;
            let top = (0..inner.len()).max_by(|a, b| sizes[*a].partial_cmp(&sizes[*b]).unwrap_or(std::cmp::Ordering::Equal))?;
            let less = |j: usize| sizes[j].0 < sizes[top].0 || sizes[j].0 == sizes[top].0 && sizes[j].1 < 0.999 * sizes[top].1;
            if inner.len() < 2 || !(0..inner.len()).all(|j| j == top || less(j)) {
                return None;
            }
            let one = &inner[top];
            let whole = num::as_int(e).is_some();
            if !whole && one.turn != 0.0 || one.q != 0 && !whole {
                return None;
            }
            let q = i64::try_from(num::as_int(&(int(one.q) * e))?).ok()?;
            Some(vec![Part { mag: pow(one.mag.clone(), Term::Num(e.clone())), turn: (one.turn * e.to_f64().value()).rem_euclid(1.0), s: &one.s * e, p: &one.p * e, q }])
        }
        _ => None,
    }
}

/// 式の形だけでは分けられない項の部分
pub(super) fn more(t: &Term, k: &str, parts: &dyn Fn(&Term) -> Option<Vec<Part>>) -> Option<Vec<Part>> {
    turned(t, k, parts).or_else(|| by_parity(t, k, parts)).or_else(|| smooth(t, k).map(|p| vec![p]))
}

/// $(2+(-1)^k)^k$ のように $(-1)^k$ が中に入る項: $k$ が偶数の式 $E$ と奇数の式 $O$ で $\frac{1+(-1)^k}2E+\frac{1-(-1)^k}2O$
fn by_parity(t: &Term, k: &str, parts: &dyn Fn(&Term) -> Option<Vec<Part>>) -> Option<Vec<Part>> {
    let mut found = false;
    let (even, odd) = (at_parity(t, k, false, &mut found)?, at_parity(t, k, true, &mut found)?);
    if !found {
        return None;
    }
    let all: Vec<Part> = parts(&even)?.into_iter().chain(parts(&odd)?).collect();
    circle::merged(all.into_iter().flat_map(|p| [Part { turn: (p.turn + 0.5).rem_euclid(1.0), ..p.clone() }, p]).collect())
}

/// $(-1)^{ak+b}$（$a$・$b$ は整数）を、$k$ の偶奇 `odd` のときの値にした式。1 つも無ければ None
fn at_parity(t: &Term, k: &str, odd: bool, found: &mut bool) -> Option<Term> {
    if !has(t, k) {
        return Some(t.clone());
    }
    let mut all = |v: &[Term]| v.iter().map(|x| at_parity(x, k, odd, found)).collect::<Option<Vec<_>>>();
    match t {
        Term::Sym(_) => Some(t.clone()),
        Term::Add(v) => all(v).map(add),
        Term::Mul(v) => all(v).map(mul),
        Term::Pow(b, e) if **b == Term::int(-1) => {
            let (a, c) = linear_in(e, k)?;
            let (a, c) = (num::as_int(a.as_rat()?)?, num::as_int(c.as_rat()?)?);
            *found = true;
            let n = if odd { a + c } else { c };
            Some(Term::int(if (n % Int::from(2)).is_zero() { 1 } else { -1 }))
        }
        Term::Pow(b, e) => {
            let b = at_parity(b, k, odd, found)?;
            Some(pow(b, at_parity(e, k, odd, found)?))
        }
        Term::Fn(f, v) => {
            let v = v.iter().map(|x| at_parity(x, k, odd, found)).collect::<Option<Vec<_>>>()?;
            Some(call(*f, v))
        }
        _ => None,
    }
}

/// $(-1)^k$ がどこにでも入る項の級数が収束するか。偶数番と奇数番の項がどちらも 0 に近づくときだけ
pub(crate) fn paired(t: &Term, k: &str) -> Option<bool> {
    let mut found = false;
    let half = |odd: bool, found: &mut bool| {
        let s = at_parity(t, k, odd, found)?;
        let at = add(vec![mul(vec![Term::int(2), Term::Sym(k.into())]), Term::int(i64::from(odd))]);
        diff::subst_checked(&s, k, &at).ok()
    };
    let (a, b) = (half(false, &mut found)?, half(true, &mut found)?);
    if !found {
        return None;
    }
    let of = |t: &Term| circle::parts(t, k, &|_| None);
    let fades = |t: &Term| of(t).is_some_and(|v| v.iter().all(|p| p.turn == 0.0 && num::sign(&p.s) == 0 && p.mag.is_one() && (num::sign(&p.p) < 0 || num::sign(&p.p) == 0 && p.q < 0)));
    if !fades(&a) || !fades(&b) {
        return None;
    }
    let both = add(vec![a, b]);
    let both = match super::poly::to_rational(&both, k) {
        Some((n, _)) if n.is_zero() => return Some(true),
        _ => both,
    };
    circle::settles(&of(&both)?)
}
