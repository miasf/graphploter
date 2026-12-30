//! 原始関数の無い広義積分の値（メリン変換と、ベキ級数の項別積分）。
//!
//! # ベキ級数の項別積分（[`unit`]）
//!
//! $\int_0^1x^p(\ln x)^m\frac{N(x)}{D(x)}dx$（$D$ は $1\pm x^q$ の約数）・$\int_0^1x^p(\ln x)^mS(x)dx$（$S=\ln(1\pm x^q)$・$\arctan x^q$）は、
//! $\frac1{1\mp x^q}=\sum(\pm1)^kx^{qk}$ などの級数の項ごとに $\int_0^1x^{s-1}(\ln x)^mdx=\frac{(-1)^mm!}{s^{m+1}}$ を使う。
//! 級数の部分和は $[0,1]$ で同じ符号か有界なので、和と積分の順は交換できる。残った $k$ の有理関数の級数は [`super::infinite_sum`]。
//! $(1,\infty)$ は $x\to\frac1x$ で $(0,1)$ に、$(0,\infty)$ は 2 つに分ける。
//!
//! # 三角関数（[`waves`]）
//!
//! - $\int_0^\infty x^{s-1}\cos(ax^p)dx=\frac{a^{-s/p}}p\Gamma\left(\frac sp\right)\cos\frac{\pi s}{2p}$（$0<\frac sp<1$）、$\sin$ は $-1<\frac sp<1$。フレネル積分 $\int_0^\infty\cos x^2dx$ もここ
//! - $\sin^2x/x^2$・$(\cos ax-\cos bx)/x$ のような、三角多項式とべきの積は、積を和に直し、上の公式を $s\to1-m$ へ解析接続した値の和。
//!   項ごとには $x=0$ で発散しても、まとめた式の $x=0$ での展開に負のべきが残らないこと（正確に 0）を確かめるので、極は打ち消す

use super::assume::{self, Assumptions, Sign};
use super::infinite_sum::has;
use super::limit::Point;
use super::num::{self, Int, Nat, Rat};
use super::poly::{self, Poly};
use super::term::{add, call, mul, neg, pow, sub, Atom, Term};
use crate::functions::Func;
use std::collections::BTreeMap;

/// 級数の番号の文字
const K: &str = "#k";
/// 分母が割り切る $1\pm x^q$ を探す $q$ の目安
const ORDER: usize = 24;
/// 三角関数の累乗を開く次数の目安
const POWER: i64 = 12;

/// 上の形の積分なら、その値
pub(super) fn closed(f: &Term, x: &str, a: &Point, b: &Point, asm: &Assumptions) -> Option<Term> {
    let zero = |p: &Point| matches!(p, Point::Finite(t) if t.is_zero());
    let one = |p: &Point| matches!(p, Point::Finite(t) if t.is_one());
    match (a, b) {
        _ if zero(a) && one(b) => unit(f, x),
        (_, Point::PlusInf) if one(a) => unit(&turned(f, x)?, x),
        (_, Point::PlusInf) if zero(a) => waves(f, x, asm).or_else(|| Some(add(vec![unit(f, x)?, unit(&turned(f, x)?, x)?]))),
        // 偶関数は、右半分の 2 倍
        (Point::MinusInf, Point::PlusInf) => {
            let back = super::diff::subst(f, x, &neg(Term::Sym(x.into())));
            let even = super::commands::expand(&sub(back, f.clone())).is_zero();
            if even { waves(f, x, asm).map(|v| mul(vec![Term::int(2), v])) } else { None }
        }
        _ => None,
    }
}

/// $\frac1{x^2}f\left(\frac1x\right)$（$x>0$）
fn turned(f: &Term, x: &str) -> Option<Term> {
    if !holds(f, &|f| matches!(f, Term::Fn(Func::Ln, _))) {
        return None;
    }
    let me = Term::Sym(x.into());
    let t = super::diff::subst_checked(f, x, &pow(me.clone(), Term::int(-1))).ok()?;
    Some(mul(vec![inverted(&t, x), pow(me, Term::int(-2))]))
}

/// $x>0$ での $\ln\frac1x=-\ln x$・$\left(\frac1x\right)^p=x^{-p}$
fn inverted(t: &Term, x: &str) -> Term {
    let own = |b: &Term| matches!(b, Term::Pow(s, e) if **s == Term::Sym(x.into()) && e.as_rat() == Some(&-Rat::ONE));
    match t {
        Term::Fn(Func::Ln, v) if v.len() == 1 && own(&v[0]) => neg(call(Func::Ln, vec![Term::Sym(x.into())])),
        Term::Pow(b, e) if own(b) && e.as_rat().is_some() => pow(Term::Sym(x.into()), neg((**e).clone())),
        Term::Pow(b, e) => pow(inverted(b, x), inverted(e, x)),
        Term::Add(v) => add(v.iter().map(|t| inverted(t, x)).collect()),
        Term::Mul(v) => mul(v.iter().map(|t| inverted(t, x)).collect()),
        t => t.clone(),
    }
}

fn holds(t: &Term, f: &dyn Fn(&Term) -> bool) -> bool {
    f(t) || match t {
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) => v.iter().any(|t| holds(t, f)),
        Term::Pow(b, e) => holds(b, f) || holds(e, f),
        _ => false,
    }
}

fn whole(q: &Rat) -> Option<i64> {
    num::as_int(q).and_then(|k| i64::try_from(&k).ok())
}

fn factors(t: &Term) -> Vec<Term> {
    if let Term::Mul(v) = t { v.clone() } else { vec![t.clone()] }
}

// ---------------------------------------------------------------- 0 から 1

/// ベキ級数に開く因子
enum Series {
    /// $\frac1{1-\rho x^q}$（$\rho=\pm1$）
    Geometric(i64, i64),
    /// $\ln(1-\rho x^q)$
    Logarithm(i64, i64),
    /// $\arctan x^q$
    Arctangent(i64),
}

/// $1-\rho x^q$ の (ρ, q)
fn binomial(u: &Term, x: &str) -> Option<(i64, i64)> {
    let p = poly::to_poly(u, x)?;
    let q = p.deg();
    let few = q >= 1 && p.0.iter().filter(|c| !c.is_zero()).count() == 2 && p.0[0] == Rat::ONE;
    let r = whole(&-p.lc())?;
    (few && r.abs() == 1).then_some((r, q))
}

fn unit(f: &Term, x: &str) -> Option<Term> {
    let me = Term::Sym(x.into());
    let log = call(Func::Ln, vec![me.clone()]);
    let (mut front, mut rest) = (Vec::new(), Vec::new());
    let (mut m, mut shift, mut inner) = (0i64, Rat::ZERO, None);
    for t in factors(f) {
        match &t {
            t if !has(t, x) => front.push(t.clone()),
            t if *t == log => m += 1,
            Term::Pow(b, e) if **b == log => m += e.as_rat().and_then(whole).filter(|k| (1..=20).contains(k))?,
            t if *t == me => shift += Rat::ONE,
            Term::Pow(b, e) if **b == me => shift += e.as_rat()?,
            Term::Fn(Func::Ln, v) if v.len() == 1 && inner.is_none() => {
                let (r, q) = binomial(&v[0], x)?;
                inner = Some(Series::Logarithm(r, q));
            }
            Term::Fn(Func::Atan, v) if v.len() == 1 && inner.is_none() => {
                let p = poly::to_poly(&v[0], x)?;
                let plain = p.deg() >= 1 && p.lc() == Rat::ONE && p.0.iter().filter(|c| !c.is_zero()).count() == 1;
                inner = plain.then(|| Series::Arctangent(p.deg()));
                inner.as_ref()?;
            }
            t => rest.push(t.clone()),
        }
    }
    let (mut top, mut bottom) = poly::to_rational(&mul(rest), x)?;
    // 分母の x のべき
    while bottom.deg() >= 1 && bottom.0[0].is_zero() {
        bottom = Poly::new(bottom.0[1..].to_vec());
        shift -= Rat::ONE;
    }
    if top.is_zero() || bottom.is_zero() {
        return None;
    }
    let series = match (inner, bottom.deg()) {
        (Some(s), 0) => s,
        // 対数の因子が無ければ、原始関数の道
        (None, d) if d >= 1 && m >= 1 => {
            let (q, r, cofactor) = (1..=ORDER).flat_map(|q| [(q, 1), (q, -1)]).find_map(|(q, r)| {
                let mut c = vec![Rat::ZERO; q + 1];
                c[0] = Rat::ONE;
                c[q] = Rat::from(Int::from(-r));
                let (cofactor, left) = Poly::new(c).divrem(&bottom);
                left.is_zero().then_some((q, r, cofactor))
            })?;
            top = top.mul(&cofactor);
            bottom = Poly::constant(Rat::ONE);
            Series::Geometric(r, q as i64)
        }
        _ => return None,
    };
    // 級数の k 番目の項 $\rho^k c(k)x^{ak+b}$ と、始まりの番号
    let k = Term::Sym(K.into());
    let (rho, coefficient, a, b, from) = match &series {
        Series::Geometric(r, q) => (*r, Term::one(), *q, 0, 0),
        Series::Logarithm(r, q) => (*r, neg(pow(k.clone(), Term::int(-1))), *q, 0, 1),
        Series::Arctangent(q) => (-1, pow(add(vec![mul(vec![Term::int(2), k.clone()]), Term::one()]), Term::int(-1)), 2 * q, *q, 0),
    };
    // 対数も極も無い $\int x^n\ln(1+x)dx$ は、原始関数の道
    if m == 0 && !matches!(series, Series::Geometric(..)) && !(top.deg() == 0 && shift == -Rat::ONE) {
        return None;
    }
    let factorial = (1..=m).fold(Int::ONE, |p, j| p * Int::from(j));
    let sign = if m % 2 == 0 { Int::ONE } else { -Int::ONE };
    let mut items = Vec::new();
    for (i, c) in top.0.iter().enumerate().filter(|(_, c)| !c.is_zero()) {
        // $\int_0^1x^{e-1}(\ln x)^mdx=\frac{(-1)^mm!}{e^{m+1}}$、$e=ak+b+i+p+1$
        let e0 = Rat::from(Int::from(b + i as i64 + 1)) + &shift;
        if num::sign(&(e0.clone() + Rat::from(Int::from(a * from)))) <= 0 {
            return None;
        }
        let e = add(vec![mul(vec![Term::int(a), k.clone()]), Term::Num(e0)]);
        items.push(mul(vec![Term::Num(c.clone() / bottom.lc()), pow(e, Term::int(-m - 1))]));
    }
    let scale = Term::Num(Rat::from(factorial * sign));
    let mut total = Vec::new();
    // m ≥ 1 か級数の係数 1/k があるので、分けても、どれも絶対収束する
    for t in items {
        let mut t = mul(vec![scale.clone(), coefficient.clone(), t]);
        if rho < 0 {
            t = mul(vec![pow(Term::int(-1), k.clone()), t]);
        }
        total.push(super::infinite_sum::infinite_sum(&t, K, &Int::from(from)).ok()?);
    }
    front.push(super::commands::expand(&add(total)));
    Some(mul(front))
}

// ---------------------------------------------------------------- 0 から ∞ の三角関数

/// 角の速さ・$\cos$ の係数・$\sin$ の係数
type Wave = (Term, Term, Term);
/// $x$ のべきごとの三角多項式
type Waves = BTreeMap<i64, Vec<Wave>>;

fn simple(t: &Term) -> Term {
    super::commands::expand(t)
}

fn push(list: &mut Vec<Wave>, w: Wave) {
    match list.iter_mut().find(|v| simple(&sub(v.0.clone(), w.0.clone())).is_zero()) {
        Some(v) => {
            v.1 = simple(&add(vec![v.1.clone(), w.1]));
            v.2 = simple(&add(vec![v.2.clone(), w.2]));
        }
        None => list.push(w),
    }
}

/// 項を「べき × 三角多項式」の和に
fn opened(t: &Term, x: &str) -> Option<Waves> {
    let single = |e: i64, w: Wave| Some(BTreeMap::from([(e, vec![w])]));
    let z = Term::zero;
    if !has(t, x) {
        return single(0, (z(), t.clone(), z()));
    }
    match t {
        Term::Sym(_) => single(1, (z(), Term::one(), z())),
        Term::Add(v) => v.iter().try_fold(Waves::new(), |mut all, t| {
            for (e, list) in opened(t, x)? {
                let to = all.entry(e).or_default();
                list.into_iter().for_each(|w| push(to, w));
            }
            Some(all)
        }),
        Term::Mul(v) => v.iter().try_fold(BTreeMap::from([(0, vec![(z(), Term::one(), z())])]), |all, t| Some(times(&all, &opened(t, x)?))),
        Term::Pow(b, e) => {
            let e = e.as_rat().and_then(whole)?;
            if **b == Term::Sym(x.into()) {
                return single(e, (z(), Term::one(), z()));
            }
            if !(1..=POWER).contains(&e) {
                return None;
            }
            let one = opened(b, x)?;
            (1..e).try_fold(one.clone(), |all, _| Some(times(&all, &one)))
        }
        Term::Fn(f @ (Func::Sin | Func::Cos), v) if v.len() == 1 => {
            let u = super::solve::poly_in(&v[0], x)?;
            let [c, a] = u.as_slice() else { return None };
            if !c.is_zero() {
                return None;
            }
            single(0, if *f == Func::Cos { (a.clone(), Term::one(), z()) } else { (a.clone(), z(), Term::one()) })
        }
        _ => None,
    }
}

/// 積を和に
fn times(a: &Waves, b: &Waves) -> Waves {
    let half = Term::rat(1, 2);
    let mut out = Waves::new();
    for (e, p) in a {
        for (g, q) in b {
            let to = out.entry(e + g).or_default();
            for (u, c, s) in p {
                for (v, d, t) in q {
                    let m = |a: &Term, b: &Term, sign: i64| mul(vec![Term::int(sign), half.clone(), a.clone(), b.clone()]);
                    // cos u cos v・sin u sin v・sin u cos v・cos u sin v
                    push(to, (simple(&add(vec![u.clone(), v.clone()])), add(vec![m(c, d, 1), m(s, t, -1)]), add(vec![m(s, d, 1), m(c, t, 1)])));
                    push(to, (simple(&sub(u.clone(), v.clone())), add(vec![m(c, d, 1), m(s, t, 1)]), add(vec![m(s, d, 1), m(c, t, -1)])));
                }
            }
        }
    }
    out
}

fn positive(t: &Term, asm: &Assumptions) -> Option<i32> {
    match assume::sign(t, asm) {
        Sign::Pos => Some(1),
        Sign::Neg => Some(-1),
        Sign::Zero => Some(0),
        _ => super::separation::real_sign(t),
    }
}

fn waves(f: &Term, x: &str, asm: &Assumptions) -> Option<Term> {
    if !holds(f, &|t| matches!(t, Term::Fn(Func::Sin | Func::Cos, _))) {
        return None;
    }
    powered(f, x, asm).or_else(|| combined(f, x, asm))
}

/// 1 つの $C\,x^{s-1}\cos(ax^p)$・$C\,x^{s-1}\sin(ax^p)$
fn powered(f: &Term, x: &str, asm: &Assumptions) -> Option<Term> {
    let me = Term::Sym(x.into());
    let power = |t: &Term| -> Option<Rat> {
        match t {
            t if *t == me => Some(Rat::ONE),
            Term::Pow(b, e) if **b == me => e.as_rat().cloned(),
            _ => None,
        }
    };
    let (mut front, mut s, mut wave) = (Vec::new(), Rat::ONE, None);
    for t in factors(f) {
        match &t {
            t if !has(t, x) => front.push(t.clone()),
            Term::Fn(g @ (Func::Sin | Func::Cos), v) if v.len() == 1 && wave.is_none() => {
                let (mut a, mut p) = (Vec::new(), None);
                for u in factors(&v[0]) {
                    match power(&u) {
                        Some(q) if p.is_none() => p = Some(q),
                        None if !has(&u, x) => a.push(u),
                        _ => return None,
                    }
                }
                wave = Some((*g, mul(a), p?));
            }
            t => s += power(t)?,
        }
    }
    let (g, a, p) = wave?;
    if num::sign(&p) <= 0 {
        return None;
    }
    let way = positive(&a, asm).filter(|s| *s != 0)?;
    let size = if way < 0 { neg(a) } else { a };
    let r = s / p.clone();
    let low = if g == Func::Cos { Rat::ZERO } else { -Rat::ONE };
    if r <= low || r >= Rat::ONE {
        return None;
    }
    let half = Rat::from_parts(Int::ONE, Nat::from(2u8));
    let value = if r.is_zero() {
        // $\Gamma(s)\sin\frac{\pi s}2\to\frac\pi2$
        mul(vec![Term::Num(half), Term::Atom(Atom::Pi)])
    } else {
        let angle = mul(vec![Term::Num(r.clone() * half), Term::Atom(Atom::Pi)]);
        mul(vec![pow(size, Term::Num(-r.clone())), call(Func::Gamma, vec![Term::Num(r)]), call(g, vec![angle])])
    };
    front.push(Term::Num(Rat::ONE / p));
    if way < 0 && g == Func::Sin {
        front.push(Term::int(-1));
    }
    front.push(value);
    Some(mul(front))
}

/// 三角多項式とべきの積の和
fn combined(f: &Term, x: &str, asm: &Assumptions) -> Option<Term> {
    let all = opened(f, x)?;
    // (M, 速さ > 0, cos, sin)。中身は x^{−1−M}
    let mut parts: Vec<(i64, Wave)> = Vec::new();
    for (e, list) in &all {
        let mut merged: Vec<Wave> = Vec::new();
        for (a, c, s) in list {
            let w = match positive(a, asm)? {
                0 => (Term::zero(), c.clone(), Term::zero()),
                1 => (a.clone(), c.clone(), s.clone()),
                _ => (neg(a.clone()), c.clone(), neg(s.clone())),
            };
            push(&mut merged, w);
        }
        merged.retain(|w| !w.1.is_zero() || !w.2.is_zero());
        for w in merged {
            // ∞ で収束するのは、振動する項は x⁻¹ から、一定の項は x⁻² から
            let most = if w.0.is_zero() { -2 } else { -1 };
            if *e > most || *e < -40 {
                return None;
            }
            parts.push((-1 - e, w));
        }
    }
    let deepest = parts.iter().map(|p| p.0).max()?;
    let factorial = |n: i64| (1..=n).fold(Int::ONE, |p, j| p * Int::from(j));
    let over = |n: i64| Term::Num(Rat::ONE / Rat::from(factorial(n)));
    // x = 0 での展開の x^{−1−j}（j ≥ 0）の係数が、どれも 0
    for j in 0..=deepest {
        let mut sum = Vec::new();
        for (m, (a, c, s)) in &parts {
            let i = m - j;
            if i < 0 {
                continue;
            }
            // cos(ax)・sin(ax) の x^i の係数
            let sign = if (i / 2) % 2 == 0 { 1 } else { -1 };
            let part = if i % 2 == 0 { c } else { s };
            let size = if i == 0 { Term::one() } else { pow(a.clone(), Term::int(i)) };
            sum.push(mul(vec![Term::int(sign), part.clone(), size, over(i)]));
        }
        let sum = simple(&add(sum));
        if !sum.is_zero() && !(sum.is_number() && super::ball::is_zero(&sum, &mut Vec::new()) == Some(true)) {
            return None;
        }
    }
    let mut out = Vec::new();
    for (m, (a, c, s)) in &parts {
        if a.is_zero() {
            continue;
        }
        // $\Gamma(-M+\varepsilon)=\frac{(-1)^M}{M!}\left(\frac1\varepsilon+H_M-\gamma+\cdots\right)$。極の係数の和は 0 なので γ は消える
        let size = mul(vec![if *m == 0 { Term::one() } else { pow(a.clone(), Term::int(*m)) }, over(*m)]);
        let sign = if (m / 2) % 2 == 0 { 1 } else { -1 };
        let harmonic = (1..=*m).fold(Rat::ZERO, |h, j| h + Rat::from_parts(Int::ONE, Nat::from(j as u64)));
        let pole = sub(Term::Num(harmonic), call(Func::Ln, vec![a.clone()]));
        let half = mul(vec![Term::rat(1, 2), Term::Atom(Atom::Pi)]);
        // cos は M が偶数で極、奇数で $\frac\pi2$ の値。sin はその逆
        let (cosine, sine) = if m % 2 == 0 { (mul(vec![Term::int(sign), pole]), mul(vec![Term::int(sign), half])) } else { (mul(vec![Term::int(-sign), half]), mul(vec![Term::int(sign), pole])) };
        out.push(mul(vec![c.clone(), size.clone(), cosine]));
        out.push(mul(vec![s.clone(), size, sine]));
    }
    Some(simple(&add(out)))
}
