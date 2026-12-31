//! 見落としやすい恒等式の規則（正規化の中で当てる）。
//!
//! - 奇関数・偶関数: $\sin(-a) = -\sin a$、$\cos(-a) = \cos a$（中身の項が全部負のとき）
//! - $\frac{\pi}{2}$ の倍だけずれた中身: $\sin(a + \pi) = -\sin a$、$\cos(\pi - a) = -\cos a$、$\tan(a + \pi) = \tan a$
//! - 逆関数との合成: $\sin(\arcsin u) = u$、$\cos(\arcsin u) = \sqrt{1 - u^2}$、…、$\arcsin(\sin a)$ は $a$ が実数のとき値の範囲に戻す
//! - $\ln e^{z}$（$z$ が複素数の数）は虚部を $(-\pi, \pi]$ に戻す
//! - 常用対数の完全累乗 $\log 8 = 3\log 2$ と、$a^{\log b / \log a} = b$
//! - 和の中の $\sin^2 u + \cos^2 u = 1$・$\cosh^2 u - \sinh^2 u = 1$・$\frac{1}{\cos^2 u} - \tan^2 u = 1$（[`pythagorean`]）
//!
//! どれも複素数の主値でも成り立つ形か、成り立つ範囲（実数の数）を確かめてから当てる。答えは最後に必ず照らし合わせる（計画の 2.4）

use super::ball;
use super::num::{self, Int, Rat};
use super::term::{add, call, mul, neg, pow, split_coeff, Atom, Term};
use crate::functions::Func;
use dashu::base::UnsignedAbs;
use std::collections::BTreeMap;

/// 関数の呼び出しに当てる恒等式（当たらなければ None）
pub fn call_identity(f: Func, a: &[Term]) -> Option<Term> {
    if let (Func::JacobiSN | Func::JacobiCN | Func::JacobiDN, [u, m]) = (f, a) {
        return jacobi(f, u, m);
    }
    let [u] = a else { return None };
    if let Some(t) = inverse_composition(f, u) {
        return Some(t);
    }
    if let Some(t) = quarter_turn(f, u) {
        return Some(t);
    }
    if let Some(t) = parity(f, u) {
        return Some(t);
    }
    match f {
        Func::Ln => ln_of_exp(u),
        Func::Log10 => log10_power(u),
        _ => None,
    }
}

/// ヤコビの楕円関数の決まった値（$m=k^2$）: $u=0$、$m=0$ は三角関数、$m=1$ は双曲線関数、$u=K(m)$、偶奇
fn jacobi(f: Func, u: &Term, m: &Term) -> Option<Term> {
    use super::term::pow;
    let odd = f == Func::JacobiSN;
    if u.is_zero() {
        return Some(if odd { Term::zero() } else { Term::one() });
    }
    if m.is_zero() {
        return Some(match f {
            Func::JacobiSN => call(Func::Sin, vec![u.clone()]),
            Func::JacobiCN => call(Func::Cos, vec![u.clone()]),
            _ => Term::one(),
        });
    }
    if m.is_one() {
        return Some(if odd { call(Func::Tanh, vec![u.clone()]) } else { pow(call(Func::Cosh, vec![u.clone()]), Term::int(-1)) });
    }
    if matches!(u, Term::Fn(Func::EllipticK, v) if v.as_slice() == std::slice::from_ref(m)) && m.as_rat().is_some_and(|q| *q < Rat::ONE) {
        return Some(match f {
            Func::JacobiSN => Term::one(),
            Func::JacobiCN => Term::zero(),
            _ => pow(super::term::sub(Term::one(), m.clone()), Term::rat(1, 2)),
        });
    }
    if all_negative(u) {
        let v = call(f, vec![neg(u.clone()), m.clone()]);
        return Some(if odd { neg(v) } else { v });
    }
    None
}

/// 中身の項が全部負（係数が負の 1 項か、全部の項の係数が負の和）
fn all_negative(u: &Term) -> bool {
    let neg_term = |t: &Term| num::sign(&split_coeff(t).0) < 0;
    match u {
        Term::Add(v) => v.iter().all(neg_term),
        t => neg_term(t),
    }
}

fn parity(f: Func, u: &Term) -> Option<Term> {
    if !all_negative(u) {
        return None;
    }
    let m = neg(u.clone());
    match f {
        Func::Sin | Func::Tan | Func::Sinh | Func::Tanh | Func::Asin | Func::Atan | Func::Asinh | Func::Atanh => Some(neg(call(f, vec![m]))),
        Func::Cos | Func::Cosh => Some(call(f, vec![m])),
        _ => None,
    }
}

/// 中身 = 残り + (k/2)π（残りは π の項を含まず 0 でない）なら、(残り, k mod 4)
fn split_quarter(u: &Term) -> Option<(Term, i64)> {
    let Term::Add(v) = u else { return None };
    let mut q = None;
    let mut rest = Vec::new();
    for t in v {
        let (c, r) = split_coeff(t);
        if r == Term::Atom(Atom::Pi) && q.is_none() {
            q = Some(c);
        } else {
            rest.push(t.clone());
        }
    }
    let q = q?;
    let k2 = num::as_int(&(q * Rat::from(Int::from(2))))?;
    let k = i64::try_from(&(k2 % Int::from(4))).ok()?.rem_euclid(4);
    if rest.is_empty() {
        return None;
    }
    Some((add(rest), k))
}

fn quarter_turn(f: Func, u: &Term) -> Option<Term> {
    if !matches!(f, Func::Sin | Func::Cos | Func::Tan) {
        return None;
    }
    let (r, k) = split_quarter(u)?;
    let s = |g: Func| call(g, vec![r.clone()]);
    Some(match (f, k) {
        (Func::Sin, 0) => s(Func::Sin),
        (Func::Sin, 1) => s(Func::Cos),
        (Func::Sin, 2) => neg(s(Func::Sin)),
        (Func::Sin, _) => neg(s(Func::Cos)),
        (Func::Cos, 0) => s(Func::Cos),
        (Func::Cos, 1) => neg(s(Func::Sin)),
        (Func::Cos, 2) => neg(s(Func::Cos)),
        (Func::Cos, _) => s(Func::Sin),
        (_, 0 | 2) => s(Func::Tan),
        // tan(a + π/2) = −1/tan a
        _ => neg(pow(s(Func::Tan), Term::int(-1))),
    })
}

/// 実数の数 a の値（f64）
fn real_value(a: &Term) -> Option<f64> {
    if !a.is_number() {
        return None;
    }
    let b = ball::value(a, 128).ok()?;
    let (re, im) = b.to_f64();
    (b.is_real() || im == 0.0).then_some(re).filter(|v| v.is_finite())
}

/// 1 − u² の平方根・1 + u² の平方根
fn sqrt_one_minus_sq(u: &Term) -> Term {
    pow(add(vec![Term::one(), neg(mul(vec![u.clone(), u.clone()]))]), Term::rat(1, 2))
}
fn sqrt_one_plus_sq(u: &Term) -> Term {
    pow(add(vec![Term::one(), mul(vec![u.clone(), u.clone()])]), Term::rat(1, 2))
}

fn inverse_composition(f: Func, u: &Term) -> Option<Term> {
    let Term::Fn(g, args) = u else { return None };
    let [v] = args.as_slice() else { return None };
    let v = v.clone();
    let inv = |t: Term| pow(t, Term::int(-1));
    match (f, *g) {
        // f(f⁻¹(v)) = v（主値でもいつも成り立つ）
        (Func::Sin, Func::Asin) | (Func::Cos, Func::Acos) | (Func::Tan, Func::Atan) | (Func::Sinh, Func::Asinh) | (Func::Cosh, Func::Acosh) | (Func::Tanh, Func::Atanh) => Some(v),
        (Func::Cos, Func::Asin) | (Func::Sin, Func::Acos) => Some(sqrt_one_minus_sq(&v)),
        (Func::Tan, Func::Asin) => Some(mul(vec![v.clone(), inv(sqrt_one_minus_sq(&v))])),
        (Func::Tan, Func::Acos) => Some(mul(vec![sqrt_one_minus_sq(&v), inv(v)])),
        (Func::Sin, Func::Atan) => Some(mul(vec![v.clone(), inv(sqrt_one_plus_sq(&v))])),
        (Func::Cos, Func::Atan) => Some(inv(sqrt_one_plus_sq(&v))),
        // f⁻¹(f(a))（a が実数の数のときだけ。値の範囲に戻す）
        (Func::Asin, Func::Sin) | (Func::Acos, Func::Cos) | (Func::Atan, Func::Tan) => {
            let x = real_value(&v)? / std::f64::consts::PI;
            let pi_times = |k: f64| mul(vec![Term::int(k as i64), Term::Atom(Atom::Pi)]);
            // 境目のそば（値が決めきれない所）では当てない
            let near = |y: f64| (y - y.round()).abs() < 1e-9;
            match f {
                Func::Asin => {
                    if near(x - 0.5) {
                        return None;
                    }
                    let k = x.round();
                    let d = add(vec![v, neg(pi_times(k))]);
                    Some(if (k as i64).rem_euclid(2) == 0 { d } else { neg(d) })
                }
                Func::Acos => {
                    if near(x) {
                        return None;
                    }
                    let k = x.floor();
                    Some(if (k as i64).rem_euclid(2) == 0 { add(vec![v, neg(pi_times(k))]) } else { add(vec![pi_times(k + 1.0), neg(v)]) })
                }
                _ => {
                    if near(x - 0.5) {
                        return None;
                    }
                    Some(add(vec![v, neg(pi_times(x.round()))]))
                }
            }
        }
        _ => None,
    }
}

/// ln e^{a + bi}（a, b は実数の数）= a + (b − 2πk) i（虚部を (−π, π] に）
fn ln_of_exp(u: &Term) -> Option<Term> {
    let Term::Pow(b, e) = u else { return None };
    if **b != Term::Atom(Atom::E) || !e.is_number() {
        return None;
    }
    let (re, im) = super::term::re_im(e)?;
    let y = real_value(&im)? / (2.0 * std::f64::consts::PI);
    if ((y - 0.5) - (y - 0.5).round()).abs() < 1e-9 {
        return None;
    }
    let k = y.round();
    let shifted = add(vec![im, mul(vec![Term::int(-2 * k as i64), Term::Atom(Atom::Pi)])]);
    Some(add(vec![re, mul(vec![shifted, Term::Atom(Atom::I)])]))
}

/// log q = k log b（q = b^k、k ≥ 2 が最大。q は正の有理数で 10 の累乗でない）
fn log10_power(u: &Term) -> Option<Term> {
    let q = u.as_rat()?;
    if num::sign(q) <= 0 {
        return None;
    }
    let n = num::as_int(&Rat::from(q.numerator().clone()))?;
    let d = Int::from(q.denominator().clone());
    for k in (2..=64usize).rev() {
        let (Some(rn), Some(rd)) = (num::exact_root(&n, k), num::exact_root(&d, k)) else { continue };
        let base = Rat::from_parts(rn, rd.unsigned_abs());
        if base == Rat::ONE {
            return None;
        }
        // 1 より小さい底は逆数にする（log(1/27) = −3 log 3）
        if base < Rat::ONE {
            return Some(mul(vec![Term::int(-(k as i64)), call(Func::Log10, vec![Term::Num(Rat::ONE / base)])]));
        }
        return Some(mul(vec![Term::int(k as i64), call(Func::Log10, vec![Term::Num(base)])]));
    }
    None
}

/// a^{c log b / log a} = b^c（log は ln か常用対数。a・b は正の数）
pub fn log_ratio_power(b: &Term, e: &Term) -> Option<Term> {
    if !super::term::is_positive_number(b) {
        return None;
    }
    let factors = match e {
        Term::Mul(v) => v.clone(),
        _ => return None,
    };
    for l in [Func::Ln, Func::Log10] {
        let den = Term::Pow(Box::new(Term::Fn(l, vec![b.clone()])), Box::new(Term::int(-1)));
        let Some(i) = factors.iter().position(|f| *f == den) else { continue };
        let mut rest: Vec<Term> = factors.clone();
        rest.remove(i);
        let (c, r) = split_coeff(&mul(rest));
        if let Term::Fn(g, args) = &r {
            if *g == l && args.len() == 1 && super::term::is_positive_number(&args[0]) {
                return Some(pow(args[0].clone(), Term::Num(c)));
            }
        }
    }
    None
}

/// 恒等式 P + σQ = 1 の組（P・Q は f(u)^e の形）
const PAIRS: [(Func, i64, Func, i64, i32); 3] = [(Func::Sin, 2, Func::Cos, 2, 1), (Func::Cosh, 2, Func::Sinh, 2, -1), (Func::Cos, -2, Func::Tan, 2, -1)];

/// 項（係数を除いた積）の中の f(u)^e の因子の位置と u
fn find_power(r: &Term, f: Func, e: i64) -> Option<(Vec<Term>, usize, Term)> {
    let fs = match r {
        Term::Mul(v) => v.clone(),
        t => vec![t.clone()],
    };
    let i = fs.iter().position(|x| matches!(x, Term::Pow(b, k) if matches!(&**b, Term::Fn(g, a) if *g == f && a.len() == 1) && **k == Term::int(e)))?;
    let Term::Pow(b, _) = &fs[i] else { return None };
    let Term::Fn(_, a) = &**b else { return None };
    Some((fs.clone(), i, a[0].clone()))
}

/// 和の項（係数を除いた積 → 係数）と定数に、三角関数・双曲線関数の 2 乗の恒等式を当てる。当てたら true
pub fn pythagorean(map: &mut BTreeMap<Term, Rat>, extra: &mut Vec<Term>) -> bool {
    let mut changed = false;
    for (pf, pe, qf, qe, sigma) in PAIRS {
        let keys: Vec<Term> = map.keys().cloned().collect();
        for key in keys {
            let Some(a) = map.get(&key).cloned() else { continue };
            if a.is_zero() {
                continue;
            }
            let Some((fs, i, u)) = find_power(&key, pf, pe) else { continue };
            let mut partner = fs.clone();
            partner[i] = pow(call(qf, vec![u.clone()]), Term::int(qe));
            let pkey = super::term::split_coeff(&mul(partner)).1;
            let Some(b) = map.get(&pkey).cloned() else { continue };
            // a P + b Q から t (P + σQ) を取り出す（t は a と同じ符号、σb も同じ符号）
            let sa = num::sign(&a);
            let sb = num::sign(&b) * sigma;
            if sa == 0 || sa != sb {
                continue;
            }
            let (aa, bb) = (a.clone().abs_rat(), b.clone().abs_rat());
            let m = if aa < bb { aa } else { bb };
            let t = if sa > 0 { m } else { -m };
            map.insert(key.clone(), a - t.clone());
            map.insert(pkey.clone(), b - t.clone() * Rat::from(Int::from(sigma)));
            let mut rest = fs.clone();
            rest.remove(i);
            extra.push(mul(vec![Term::Num(t), mul(rest)]));
            changed = true;
        }
    }
    changed
}

trait AbsRat {
    fn abs_rat(self) -> Rat;
}
impl AbsRat for Rat {
    fn abs_rat(self) -> Rat {
        if num::sign(&self) < 0 {
            -self
        } else {
            self
        }
    }
}
