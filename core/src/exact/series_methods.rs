//! 無限級数の値の求め方のうち、項が有理関数・等比・階乗の型に入らないもの。
//!
//! - **望遠鏡の形**（[`telescoping`]）: $\arctan\frac{N(k)}{D(k)}=\arctan g(k+s)-\arctan g(k)$ となる多項式 $g$ を探す。
//!   $\tan$ の加法定理から $g(k+s)-g(k)=tN$、$1+g(k)g(k+s)=tD$（$t$ は数）なので、$t^2N^2+4tD-4=(2g+tN)^2$。右辺が平方になる $g$ を求め、
//!   多項式の等式として確かめ直す。$tD(k)<0$ の番号では $\pi$ ずれるので、その番号（有限個）を数えて直す
//! - **中央二項係数の逆数**（[`central`]）: $\sum_{k\ge1}\frac{z^k}{k^2\binom{2k}k}=2\arcsin^2\frac{\sqrt z}2$（$z<0$ なら $-2\operatorname{arsinh}^2\frac{\sqrt{-z}}2$）。
//!   $z\frac d{dz}$ を掛けるごとに、項の $k$ のべきが 1 つ上がる。分母に $2k+1$ のあるもの（$\sum\frac{(k!)^2}{(2k+1)!}$）は $\frac{\arcsin u}{u\sqrt{1-u^2}}$ から
//! - **ゼータ関数の値の級数**（[`zetas`]）: $\zeta(ak+b)=\sum_{m\ge1}m^{-ak-b}$ を入れて、和の順を交換する。絶対収束する範囲だけ。
//!   $\sum_k P(k)y^k$ は $y$ の有理関数なので、$m$ の有理関数の級数になる。$\sum\frac{\zeta(k)}kr^k$ は $\ln\Gamma$ のテイラー展開

use super::infinite_prod::reduced;
use super::infinite_sum::{has, infinite_sum, linear_in, split_geometric};
use super::num::{self, Int, Rat};
use super::poly::{self, Poly};
use super::term::{add, call, mul, neg, pow, sub, Atom, Term};
use super::Stop;
use crate::functions::Func;

/// 望遠鏡の歩幅 $s$ の目安
const STRIDE: i64 = 12;
/// 番号を 1 つずつ見る個数の目安
const CHECKED: i64 = 20_000;

/// 上の形の級数 $\sum_{k\ge lo}t$ なら、その値
pub(super) fn closed(t: &Term, k: &str, lo: &Int) -> Option<Result<Term, Stop>> {
    if !mentions(t) {
        return None;
    }
    let lo = i64::try_from(lo).ok()?;
    let (c, r, rest) = split_geometric(t, k);
    let v = telescoping(&r, &rest, k, lo).or_else(|| central(&r, &rest, k, lo)).or_else(|| zetas(&r, &rest, k, lo))?;
    Some(Ok(mul(vec![c, v])))
}

fn mentions(t: &Term) -> bool {
    match t {
        Term::Fn(Func::Atan | Func::NCr | Func::Zeta | Func::Gamma, _) => true,
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) => v.iter().any(mentions),
        Term::Pow(b, e) => mentions(b) || mentions(e),
        _ => false,
    }
}

fn whole(q: &Rat) -> Option<i64> {
    num::as_int(q).and_then(|k| i64::try_from(&k).ok())
}

fn int(v: i64) -> Rat {
    Rat::from(Int::from(v))
}

fn factors(t: &Term) -> Vec<Term> {
    if let Term::Mul(v) = t { v.clone() } else { vec![t.clone()] }
}

// ---------------------------------------------------------------- 望遠鏡の形

/// $p$ が多項式の 2 乗なら、最高次の係数の符号が `up` のほうの平方根
fn root(p: &Poly, up: bool) -> Option<Poly> {
    let n = usize::try_from(p.deg()).ok().filter(|n| n % 2 == 0)? / 2;
    let lead = super::term::pow(Term::Num(p.lc()), Term::rat(1, 2)).as_rat().cloned()?;
    let mut s = vec![Rat::ZERO; n + 1];
    s[n] = if up { lead } else { -lead };
    // 高い次数から: p の x^{n+j} の係数 = 2 s_n s_j + (もう決まった係数の積)
    for j in (0..n).rev() {
        let known = (j + 1..n).fold(Rat::ZERO, |v, i| v + s[i].clone() * s[n + j - i].clone());
        s[j] = (p.coefficient(n + j) - known) / (int(2) * s[n].clone());
    }
    let s = Poly::new(s);
    s.mul(&s).sub(p).is_zero().then_some(s)
}

fn moved(p: &Poly, s: i64) -> Poly {
    super::finite_sum::shifted(p, &int(s))
}

/// $\arctan\frac nd=\arctan g(k+s)-\arctan g(k)$（$\pi$ の整数倍を除いて）の (g, s, t)
fn difference(n: &Poly, d: &Poly) -> Option<(Poly, i64, Rat)> {
    // g の次数 e は 2e = deg D、e − 1 = deg N
    let e = d.deg() / 2;
    if d.deg() < 2 || d.deg() % 2 != 0 || n.deg() != e - 1 {
        return None;
    }
    (1..=STRIDE).find_map(|s| {
        // g の先頭の係数 α: α² = t·lc D、e·s·α = t·lc N
        let alpha = int(e * s) * d.lc() / n.lc();
        let t = alpha.clone() * alpha.clone() / d.lc();
        if num::sign(&t) == 0 {
            return None;
        }
        let tn = n.scale(&t);
        let square = tn.mul(&tn).add(&d.scale(&(int(4) * t.clone()))).sub(&Poly::constant(int(4)));
        let g = root(&square, num::sign(&alpha) > 0)?.sub(&tn).scale(&(Rat::ONE / int(2)));
        let next = moved(&g, s);
        let steps = next.sub(&g).sub(&tn).is_zero();
        let fits = g.mul(&next).add(&Poly::constant(Rat::ONE)).sub(&d.scale(&t)).is_zero();
        (steps && fits).then_some((g, s, t))
    })
}

/// 多項式の実根の絶対値の上限（コーシーの上限）
fn beyond(p: &Poly) -> Option<i64> {
    let lead = p.lc();
    let most = p.0.iter().map(|c| (c.clone() / lead.clone()).to_f64().value().abs()).fold(0.0, f64::max);
    (most < 1e9).then_some(most as i64 + 2)
}

fn telescoping(r: &Term, rest: &Term, k: &str, lo: i64) -> Option<Term> {
    let Term::Fn(Func::Atan, v) = rest else { return None };
    if !r.is_one() || v.len() != 1 {
        return None;
    }
    let (n, d) = reduced(&v[0], k)?;
    let (g, s, t) = difference(&n, &d)?;
    let end = beyond(&d)?;
    if end - lo > CHECKED {
        return None;
    }
    // tD(k) < 0 の番号では arctan(n/d) は差から π だけずれる
    let mut slips = 0i64;
    for j in lo..end.max(lo) {
        let at = int(j);
        match num::sign(&d.eval(&at)) * num::sign(&t) {
            0 => return None,
            1 => {}
            _ => slips += i64::from(num::sign(&(g.eval(&(at.clone() + int(s))) - g.eval(&at)))),
        }
    }
    let up = i64::from(num::sign(&g.lc()));
    let mut out = vec![mul(vec![Term::Num(int(up * s) / int(2) - int(slips)), Term::Atom(Atom::Pi)])];
    out.extend((0..s).map(|i| neg(call(Func::Atan, vec![Term::Num(g.eval(&int(lo + i)))]))));
    Some(add(out))
}

// ---------------------------------------------------------------- 中央二項係数の逆数

/// $\sum_ip_i\left(z\frac d{dz}\right)^ig$
fn applied(p: &[Rat], g: &Term, z: &str) -> Option<Term> {
    let mut now = g.clone();
    let mut out = Vec::new();
    for (i, c) in p.iter().enumerate() {
        if i > 0 {
            now = mul(vec![Term::Sym(z.into()), super::diff::diff(&now, z).ok()?]);
        }
        out.push(mul(vec![Term::Num(c.clone()), now.clone()]));
    }
    Some(add(out))
}

/// $\binom{2m}m$
fn choose_middle(m: i64) -> Rat {
    (1..=m).fold(Rat::ONE, |b, i| b * int(2 * (2 * i - 1)) / int(i))
}

fn central(r: &Term, rest: &Term, k: &str, lo: i64) -> Option<Term> {
    let me = Term::Sym(k.into());
    let twice = mul(vec![Term::int(2), me.clone()]);
    let next = |t: &Term| add(vec![t.clone(), Term::one()]);
    let (mut choose, mut single, mut double, mut others) = (0, 0, 0, Vec::new());
    for f in factors(rest) {
        let (b, e) = match &f {
            Term::Pow(b, e) => ((**b).clone(), e.as_rat().and_then(whole)),
            f => (f.clone(), Some(1)),
        };
        match (&b, e) {
            (Term::Fn(Func::NCr, v), Some(e)) if *v == [twice.clone(), me.clone()] => choose += e,
            (Term::Fn(Func::Gamma, v), Some(e)) if v[..] == [next(&me)] => single += e,
            (Term::Fn(Func::Gamma, v), Some(e)) if v[..] == [next(&twice)] => double += e,
            // $(2k+1)!=(2k+1)(2k)!$
            (Term::Fn(Func::Gamma, v), Some(e)) if v[..] == [add(vec![twice.clone(), Term::int(2)])] => {
                double += e;
                others.push(pow(next(&twice), Term::int(e)));
            }
            _ => others.push(f),
        }
    }
    if (choose, single, double) != (-1, 0, 0) && (choose, single, double) != (0, 2, -1) {
        return None;
    }
    let z = r.as_rat()?.clone();
    let (p, d) = reduced(&mul(others), k)?;
    // 分母が 2k + 1 なら、もとの級数が替わる
    let halves = d.deg() == 1 && d.0[1] == int(2) * d.0[0].clone();
    if halves {
        if !(0..=400).contains(&lo) || num::sign(&(int(4) - z.clone())) <= 0 || num::sign(&(int(4) + z.clone())) <= 0 || z.is_zero() {
            return None;
        }
        // $\sum_{k\ge0}\frac{z^k}{(2k+1)\binom{2k}k}=\frac{\arcsin u}{u\sqrt{1-u^2}}$、$u=\frac{\sqrt z}2$
        let up = num::sign(&z) > 0;
        let zs = Term::Sym("#z".into());
        let u = mul(vec![Term::rat(1, 2), pow(if up { zs.clone() } else { neg(zs.clone()) }, Term::rat(1, 2))]);
        let under = add(vec![Term::one(), mul(vec![Term::rat(-1, 4), zs])]);
        let g = mul(vec![call(if up { Func::Asin } else { Func::Asinh }, vec![u.clone()]), pow(u, Term::int(-1)), pow(under, Term::rat(-1, 2))]);
        let c: Vec<Rat> = p.0.iter().map(|v| v.clone() / d.0[0].clone()).collect();
        let whole_sum = super::diff::subst_checked(&applied(&c, &g, "#z")?, "#z", &Term::Num(z.clone())).ok()?;
        let head = (0..lo).map(|m| p.eval(&int(m)) / d.eval(&int(m)) * z.pow(m as isize) / choose_middle(m)).fold(Rat::ZERO, |a, b| a - b);
        return Some(super::commands::expand(&add(vec![whole_sum, Term::Num(head)])));
    }
    // 分母は 1・k・k² の数倍
    let j = usize::try_from(d.deg()).ok().filter(|j| *j <= 2)?;
    if d.0[..j].iter().any(|c| !c.is_zero()) || !(0..=CHECKED).contains(&lo) || lo == 0 && j > 0 {
        return None;
    }
    let size = if num::sign(&z) < 0 { -z.clone() } else { z.clone() };
    // 収束の円の上では、k⁻² の項だけ（アーベルの定理）
    if size.is_zero() || size > int(4) || size == int(4) && (j != 2 || p.deg() > 0) {
        return None;
    }
    let var = "#z";
    let base = |t: Term| mul(vec![Term::rat(1, 2), pow(t, Term::rat(1, 2))]);
    let g = if num::sign(&z) > 0 {
        mul(vec![Term::int(2), pow(call(Func::Asin, vec![base(Term::Sym(var.into()))]), Term::int(2))])
    } else {
        mul(vec![Term::int(-2), pow(call(Func::Asinh, vec![base(neg(Term::Sym(var.into())))]), Term::int(2))])
    };
    // k⁻² から数えて、項の k のべきだけ z d/dz を掛ける
    let mut c: Vec<Rat> = vec![Rat::ZERO; 2 - j];
    c.extend(p.0.iter().map(|v| v.clone() / d.lc()));
    let whole_sum = super::diff::subst_checked(&applied(&c, &g, var)?, var, &Term::Num(z.clone())).ok()?;
    let term = |m: i64| p.eval(&int(m)) / d.eval(&int(m)) * z.pow(m as isize) / choose_middle(m);
    let head = if lo == 0 { term(0) } else { (1..lo.min(400)).map(term).fold(Rat::ZERO, |a, b| a - b) };
    (lo <= 400).then(|| super::commands::expand(&add(vec![whole_sum, Term::Num(head)])))
}

// ---------------------------------------------------------------- ζ の値の級数

fn zetas(r: &Term, rest: &Term, k: &str, lo: i64) -> Option<Term> {
    let mut found = None;
    let mut others = Vec::new();
    for f in factors(rest) {
        let (z, less) = match &f {
            Term::Fn(Func::Zeta, v) => (v.first().cloned(), false),
            Term::Add(v) => match v.as_slice() {
                [Term::Fn(Func::Zeta, a), one] | [one, Term::Fn(Func::Zeta, a)] if *one == Term::int(-1) => (a.first().cloned(), true),
                _ => (None, false),
            },
            _ => (None, false),
        };
        match z {
            Some(z) if found.is_none() => found = Some((z, less)),
            Some(_) => return None,
            None => others.push(f),
        }
    }
    let (at, less) = found?;
    let (a, b) = linear_in(&at, k)?;
    let (a, b) = (a.as_rat().and_then(whole)?, b.as_rat().and_then(whole)?);
    let r = r.as_rat()?.clone();
    let size = if num::sign(&r) < 0 { -r.clone() } else { r.clone() };
    let from = if less { 2i64 } else { 1 };
    if !(1..=12).contains(&a) || a * lo + b < 2 || r.is_zero() || lo > 400 || lo < -400 || b.abs() > 400 {
        return None;
    }
    let limit = int(from).pow(a as isize);
    let (p, d) = reduced(&mul(others), k)?;
    if d.deg() == 1 && d.0[0].is_zero() && p.deg() == 0 && (a, b) == (1, 0) {
        // $\sum_{k\ge2}\frac{\zeta(k)}kr^k=\ln\Gamma(1-r)-\gamma r$、ζ(k)−1 なら $\ln\Gamma(2-r)+(1-\gamma)r$
        let edge = size == limit && num::sign(&r) < 0;
        if size > limit || size == limit && !edge {
            return None;
        }
        let gamma = call(Func::Ln, vec![call(Func::Gamma, vec![Term::Num(int(from) - r.clone())])]);
        let line = mul(vec![Term::Num(r.clone()), sub(Term::int(from - 1), Term::Atom(Atom::EulerGamma))]);
        let head = (2..lo).map(|m| {
            let z = call(Func::Zeta, vec![Term::int(m)]);
            let z = if less { sub(z, Term::one()) } else { z };
            mul(vec![Term::Num(-(r.pow(m as isize) / int(m))), z])
        });
        let all = add([gamma, line].into_iter().chain(head).collect());
        return Some(mul(vec![Term::Num(p.lc() / d.lc()), all]));
    }
    if d.deg() != 0 || size >= limit {
        return None;
    }
    // $\sum_{k\ge lo}P(k)y^k$、$y=r\,m^{-a}$
    let (y, m) = ("#y", "#m");
    let ys = Term::Sym(y.into());
    let geometric = mul(vec![pow(ys.clone(), Term::int(lo)), pow(sub(Term::one(), ys), Term::int(-1))]);
    let c: Vec<Rat> = p.0.iter().map(|v| v.clone() / d.lc()).collect();
    let inner = applied(&c, &geometric, y)?;
    let ms = Term::Sym(m.into());
    let inner = super::diff::subst_checked(&inner, y, &mul(vec![Term::Num(r), pow(ms.clone(), Term::int(-a))])).ok()?;
    let (n, d) = reduced(&mul(vec![inner, pow(ms, Term::int(-b))]), m)?;
    let t = mul(vec![poly::from_poly(&n, m), pow(poly::from_poly(&d, m), Term::int(-1))]);
    (!has(&t, k)).then_some(())?;
    infinite_sum(&t, m, &Int::from(from)).ok()
}
