//! 偏角の原理: 円を 1 周したときの $f(z)$ の偏角の増え方から、円の中の零点の個数（重複度つき。極は引く）を決める。
//!
//! - 偏角の増え方は、円を弧に分け、弧の全体の像を誤差の幅つきの値（[`ball`]）で囲んで足す。囲んだ円板が 0 を含まなければ、
//!   弧の両端の偏角の差は主値に等しいので、和は $2\pi$ のちょうど整数倍になる。0 に近すぎる弧があれば None（標本の点だけで数えない）
//! - [`complete`]: 整関数の零点のうち、厳密に 0 と分かる点の位数の和が、この個数と合えば、円の中の零点はそれで全部

use super::num::{self, Rat};
use super::series::{self, Map};
use super::term::{add, div, mul, neg, sub, Atom, Term};
use super::{ball, diff, solve, vanish};
use crate::functions::Func;
use num_complex::Complex64;

/// 弧を分ける回数の限り（円の上か、とても近くに零点があると、いくら分けても 0 を含む）
const PIECES: usize = 6000;

/// 数の値
fn value(t: &Term) -> Option<Complex64> {
    if !t.is_number() || t.has_division_by_zero() {
        return None;
    }
    let (re, im) = ball::value(t, 64).ok()?.to_f64();
    (re.is_finite() && im.is_finite()).then(|| Complex64::new(re, im))
}

/// z の整関数か
pub(crate) fn entire(t: &Term, z: &str) -> bool {
    if !solve::contains(t, z) {
        return true;
    }
    match t {
        Term::Sym(_) => true,
        Term::Add(v) | Term::Mul(v) => v.iter().all(|t| entire(t, z)),
        Term::Pow(b, e) if solve::contains(e, z) => **b == Term::Atom(Atom::E) && entire(e, z),
        Term::Pow(b, e) => e.as_rat().is_some_and(|q| q.is_int() && num::sign(q) >= 0) && entire(b, z),
        Term::Fn(Func::Sin | Func::Cos | Func::Sinh | Func::Cosh | Func::Exp, v) => v.iter().all(|t| entire(t, z)),
        _ => false,
    }
}

/// 点のまわりの円板 $\lvert z-c\rvert\le r$ での値を囲む円板
fn disc(f: &Term, z: &str, c: Complex64, r: f64) -> Option<(Complex64, f64)> {
    const P: usize = 64;
    let part = |x: f64| num::rat_of_literal(x).map(|q| ball::fl_rat(&q, P));
    let at = ball::Ball::new(part(c.re)?, part(c.im)?, ball::Mag::from_f64(r), P);
    let b = ball::with_values(vec![(z.to_string(), at)], || ball::eval(f, P)).ok()?;
    let (re, im) = b.to_f64();
    let rad = b.rad.to_f64();
    (re.is_finite() && im.is_finite() && rad.is_finite()).then(|| (Complex64::new(re, im), rad))
}

/// 円 $\lvert z-c\rvert=r$ を反時計回りに 1 周したときの、$f$ の偏角の増え方を $2\pi$ で割った整数
pub(crate) fn turns(f: &Term, z: &str, center: Complex64, radius: f64) -> Option<i64> {
    if !(radius > 0.0 && radius.is_finite()) {
        return None;
    }
    // 分点を実軸・虚軸に乗せない（中心がちょうど実数のとき、複素の幅の見積もりが実数用になるため）
    const START: f64 = 0.123_456_789;
    let slack = 1e-12 * (1.0 + center.norm() + radius);
    let point = |t: f64| center + Complex64::from_polar(radius, t);
    let first = 24;
    let step = std::f64::consts::TAU / first as f64;
    let mut open: Vec<(f64, f64)> = (0..first).rev().map(|k| (START + step * k as f64, START + step * (k + 1) as f64)).collect();
    let (mut total, mut used) = (0.0, 0);
    let mut before = disc(f, z, point(START), slack)?;
    while let Some((a, b)) = open.pop() {
        used += 1;
        if used > PIECES {
            return None;
        }
        let whole = disc(f, z, point(0.5 * (a + b)), radius * 0.5 * (b - a) + slack);
        let next = whole.filter(|(m, r)| m.norm() > *r * (1.0 + 1e-9)).and_then(|_| disc(f, z, point(b), slack));
        // 端の値の幅が大きければ、偏角の和の誤差が積もる
        match next.filter(|(m, r)| *r < 1e-6 * m.norm()) {
            Some(next) => {
                total += (next.0 / before.0).arg();
                before = next;
            }
            None => {
                let m = 0.5 * (a + b);
                if b - a < 1e-9 {
                    return None;
                }
                open.push((m, b));
                open.push((a, m));
            }
        }
    }
    let n = total / std::f64::consts::TAU;
    ((n - n.round()).abs() < 1e-3).then(|| n.round() as i64)
}

/// $f$ の点 $a$ での位数（零点なら正、極なら負）と、先頭の係数。$f$ は $a$ のまわりで有理型の形だけ
pub(crate) fn order(f: &Term, z: &str, a: &Term) -> Option<(i64, Term)> {
    let (e, c) = series::leading(f, z, &Map::Finite(a.clone(), 1)).ok()?;
    if solve::contains(&c, series::LOG_H) {
        return None;
    }
    Some((i64::try_from(&num::as_int(&e)?).ok()?, c))
}

/// 小数を、分数・$\pi$ の分数倍として書く候補
fn exact_parts(x: f64) -> Vec<Term> {
    let near = |x: f64| {
        (1..=60u64).find_map(|q| {
            let n = (x * q as f64).round();
            ((n / q as f64 - x).abs() <= 1e-10 * (1.0 + x.abs()) && n.abs() < 1e9).then(|| Term::rat(n as i64, q))
        })
    };
    let mut out: Vec<Term> = near(x).into_iter().collect();
    if let Some(q) = near(x / std::f64::consts::PI).filter(|q| !q.is_zero()) {
        out.push(mul(vec![q, Term::Atom(Atom::Pi)]));
    }
    out
}

/// 円の中か近くの、$f=0$ の数値の解（ニュートン法。漏れていてよい）
fn numeric(f: &Term, z: &str, center: Complex64, radius: f64) -> Vec<Complex64> {
    let Ok(slope) = diff::diff(f, z) else { return Vec::new() };
    let at = |t: &Term, p: Complex64| disc(t, z, p, 0.0).map(|v| v.0);
    let mut out: Vec<Complex64> = Vec::new();
    const SIDE: i32 = 7;
    for j in -SIDE..=SIDE {
        for k in -SIDE..=SIDE {
            let d = Complex64::new(f64::from(j) + 0.31, f64::from(k) + 0.17) * (radius / f64::from(SIDE));
            if d.norm() > radius * 1.2 {
                continue;
            }
            let mut p = center + d;
            for _ in 0..60 {
                let (Some(v), Some(s)) = (at(f, p), at(&slope, p)) else { break };
                if v.norm() == 0.0 {
                    break;
                }
                let step = v / s;
                if !step.re.is_finite() || !step.im.is_finite() {
                    break;
                }
                p -= step;
                if step.norm() < 1e-14 * (1.0 + p.norm()) || (p - center).norm() > 4.0 * radius {
                    break;
                }
            }
            let small = at(f, p).zip(at(&slope, p)).is_some_and(|(v, s)| v.norm() == 0.0 || (v / s).norm() < 1e-9 * (1.0 + p.norm()));
            if small && (p - center).norm() <= 1.3 * radius && !out.iter().any(|q| (q - p).norm() < 1e-7 * (1.0 + p.norm())) {
                out.push(p);
            }
        }
    }
    out
}

/// 整関数 $f$ の、円 $\lvert z-c\rvert\le r$ の中の零点の全部（少し外の点も入る）。漏れが無いと言い切れなければ None
pub(crate) fn complete(f: &Term, z: &str, center: &Term, radius: &Term) -> Option<Vec<Term>> {
    if !entire(f, z) || !solve::contains(f, z) {
        return None;
    }
    let (c, r) = (value(center)?, value(radius)?.re);
    let mut found: Vec<(Term, Complex64, i64)> = Vec::new();
    let mut keep = |t: Term| {
        let Some(v) = value(&t) else { return };
        if found.iter().any(|x| (x.1 - v).norm() < 1e-9 * (1.0 + v.norm())) {
            return;
        }
        let zero = diff::subst_checked(f, z, &t).ok().is_some_and(|v| vanish::vanishes(&super::commands::expand(&v)));
        if let Some((k, _)) = zero.then(|| order(f, z, &t)).flatten().filter(|o| o.0 > 0) {
            found.push((t, v, k));
        }
    };
    keep(center.clone());
    keep(Term::zero());
    // 円の縁に零点があると数えられないので、少し広げた円でも試す（どれか 1 つで合えばよい）
    let wide = [1.0, 1.0 + 1.0 / 64.0, 1.0 + 1.0 / 16.0, 1.25];
    let mut counts: [Option<Option<i64>>; 4] = [None; 4];
    let mut whole = |found: &[(Term, Complex64, i64)]| {
        wide.iter().enumerate().any(|(k, w)| {
            let n = *counts[k].get_or_insert_with(|| turns(f, z, c, r * w));
            let own: i64 = found.iter().filter(|x| (x.1 - c).norm() < r * w).map(|x| x.2).sum();
            n == Some(own)
        })
    };
    if whole(&found) {
        return Some(found.into_iter().map(|x| x.0).collect());
    }
    for p in numeric(f, z, c, r * 1.25) {
        for x in exact_parts(p.re) {
            for y in exact_parts(p.im) {
                let t = add(vec![x.clone(), mul(vec![y, Term::Atom(Atom::I)])]);
                let Some(v) = value(&t) else { continue };
                if found.iter().any(|q| (q.1 - v).norm() < 1e-9 * (1.0 + v.norm())) {
                    continue;
                }
                let zero = diff::subst_checked(f, z, &t).ok().is_some_and(|v| vanish::vanishes(&super::commands::expand(&v)));
                if let Some((k, _)) = zero.then(|| order(f, z, &t)).flatten().filter(|o| o.0 > 0) {
                    found.push((t, v, k));
                }
            }
        }
    }
    whole(&found).then(|| found.into_iter().map(|x| x.0).collect())
}

/// 分母（負の整数乗の底の積）
pub(super) fn denominator(t: &Term) -> Term {
    match t {
        Term::Mul(v) => mul(v.iter().map(denominator).collect()),
        Term::Pow(b, e) => match e.as_rat().filter(|q| q.is_int() && num::sign(q) < 0) {
            Some(q) => super::term::pow((**b).clone(), Term::Num(-q.clone())),
            None => Term::one(),
        },
        _ => Term::one(),
    }
}

/// 被積分関数が $m\frac{g'(z)}{g(z)}$（$g$ は整関数、$m$ は有理数）なら、円の上の積分を $2\pi i$ で割った値。円の近くに零点があれば None
pub(crate) fn logarithmic(f: &Term, z: &str, center: &Term, radius: &Term) -> Option<Term> {
    let g = denominator(f);
    if !entire(&g, z) || !solve::contains(&g, z) {
        return None;
    }
    let slope = diff::diff(&g, z).ok()?;
    let top = vanish::simple(&mul(vec![f.clone(), g.clone()]), &Default::default());
    // 倍率は、1 点の値の比で見当をつけてから、式として確かめる
    let p = num::rat_of_literal(0.371).map(Term::Num)?;
    let ratio = value(&div(diff::subst_checked(&top, z, &p).ok()?, diff::subst_checked(&slope, z, &p).ok()?))?;
    let m = (1..=60u64).find_map(|q| {
        let n = (ratio.re * q as f64).round();
        (n != 0.0 && ratio.im.abs() < 1e-9 && (n / q as f64 - ratio.re).abs() < 1e-9 * (1.0 + ratio.re.abs())).then(|| Rat::from_parts(num::Int::from(n as i64), num::Nat::from(q)))
    })?;
    let gap = super::commands::expand(&sub(top, mul(vec![Term::Num(m.clone()), slope])));
    if !vanish::vanishes(&gap) {
        return None;
    }
    let n = turns(&g, z, value(center)?, value(radius)?.re)?;
    Some(mul(vec![Term::Num(m), Term::int(n)]))
}

/// 円 $\lvert z-c\rvert=r$ の上に、$f$ の零点がちょうど乗っているか（厳密に 0 と分かる点だけ）
pub(crate) fn on_circle(f: &Term, z: &str, center: &Term, radius: &Term) -> Option<Term> {
    if !entire(f, z) {
        return None;
    }
    let (c, r) = (value(center)?, value(radius)?.re);
    let candidates = numeric(f, z, c, r).into_iter().filter(|p| ((p - c).norm() - r).abs() < 1e-7 * (1.0 + r)).flat_map(|p| {
        exact_parts(p.re).into_iter().flat_map(move |x| exact_parts(p.im).into_iter().map(move |y| add(vec![x.clone(), mul(vec![y, Term::Atom(Atom::I)])])))
    });
    candidates.into_iter().find(|t| {
        let d = add(vec![t.clone(), neg(center.clone())]);
        let gap = sub(super::term::call(Func::Abs, vec![d]), radius.clone());
        diff::subst_checked(f, z, t).ok().is_some_and(|v| vanish::vanishes(&super::commands::expand(&v))) && vanish::vanishes(&super::commands::expand(&gap))
    })
}

/// 数値で見つけた特異点 `near` のすぐそばにある、厳密な極とその位数（数値の円の上の値では、打ち消し合いで極と分からないことがある）。
/// 近さは目安だけに使い、極であることは展開の先頭の項で確かめる
pub(crate) fn pole_near(f: &crate::parser::Expr, z: &str, near: Complex64, params: &crate::eval::Params) -> Option<(Complex64, u32)> {
    let t = crate::complex_rows::term_of(f, &[(z, Term::Sym(z.into()), super::assume::Props::NONE)], params).ok()?;
    let round = |x: f64| -> Vec<Term> {
        let small = |x: f64| (1..=12u64).find_map(|q| { let n = (x * q as f64).round(); ((n / q as f64 - x).abs() < 1e-3 && n.abs() < 1e6).then(|| Term::rat(n as i64, q)) });
        let turn = small(x / std::f64::consts::PI).filter(|q| !q.is_zero()).map(|q| mul(vec![q, Term::Atom(Atom::Pi)]));
        small(x).into_iter().chain(turn).collect()
    };
    round(near.re).into_iter().flat_map(|x| round(near.im).into_iter().map(move |y| (x.clone(), y))).find_map(|(x, y)| {
        let a = add(vec![x, mul(vec![y, Term::Atom(Atom::I)])]);
        match super::laurent_value::at(&t, z, &a)? {
            super::laurent_value::At::Pole(k) => Some((value(&a)?, u32::try_from(k).ok()?)),
            super::laurent_value::At::Regular(..) => None,
        }
    })
}
