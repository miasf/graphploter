//! 逆三角関数の値の和が、ちょうど 0 か（$4\arctan\frac15-\arctan\frac1{239}=\frac\pi4$・$\arcsin\frac35+\arcsin\frac45=\frac\pi2$）。
//!
//! 角ごとに、その角を偏角に持つ複素数を置く: $\arctan u\to1+iu$、$\arcsin u\to\sqrt{1-u^2}+iu$、$\arccos u\to u+i\sqrt{1-u^2}$。
//! 整数倍の和 $\sum k_j\theta_j$ は積 $\prod z_j^{k_j}$ の偏角なので、積の虚部がちょうど 0 なら和は $\pi$ の整数倍。
//! あとは和の大きさが $\pi$ より小さいと、誤差の範囲つきの計算で言えれば 0（近いだけで「等しい」とは言わない）。

use super::num::{self, Int, Rat};
use super::term::{add, mul, neg, pow, split_coeff, sub, Atom, Term};
use super::{ball, commands};
use crate::functions::Func;

/// 角の倍率の上限（積の計算を長くしない）
const TIMES: i64 = 48;
/// 角の個数の上限
const ANGLES: usize = 12;

/// 数 `d` が、逆三角関数の値の有理数倍と π の有理数倍の和で、ちょうど 0 か。`zero` は、根号の入った数が 0 と示せるか
pub fn cancel(d: &Term, zero: &dyn Fn(&Term) -> bool) -> bool {
    let terms: Vec<Term> = match d {
        Term::Add(v) => v.clone(),
        other => vec![other.clone()],
    };
    let mut angles: Vec<(Rat, Term, Term)> = Vec::new();
    let mut turns = Rat::ZERO;
    for t in &terms {
        let (c, body) = split_coeff(t);
        let side = |u: &Term| pow(sub(Term::one(), pow(u.clone(), Term::int(2))), Term::rat(1, 2));
        match &body {
            Term::Atom(Atom::Pi) => turns += c,
            Term::Fn(f, v) if v.len() == 1 && v[0].is_number() => match f {
                Func::Atan => angles.push((c, Term::one(), v[0].clone())),
                Func::Asin => angles.push((c, side(&v[0]), v[0].clone())),
                Func::Acos => angles.push((c, v[0].clone(), side(&v[0]))),
                _ => return false,
            },
            _ => return false,
        }
    }
    if angles.is_empty() || angles.len() > ANGLES {
        return false;
    }
    // 全部の倍率を整数にする
    let scale = angles.iter().map(|a| &a.0).chain([&turns]).fold(Int::from(1), |l, q| num::lcm(&l, &Int::from(q.denominator().clone())));
    let times = |q: &Rat| num::as_int(&(q.clone() * Rat::from(scale.clone()))).and_then(|k| i64::try_from(&k).ok()).filter(|k| k.abs() <= TIMES);
    // 和の大きさが π より小さい（実数で、範囲の中）。関数の定義域の外（arcsin 2）は、ここで実数でなくなる
    let Some(scaled) = i64::try_from(&scale).ok().filter(|k| *k <= TIMES) else { return false };
    let small = |t: &Term, most: f64| ball::value(t, 128).is_ok_and(|b| b.is_real() && b.to_f64().0.abs() + b.rad.to_f64() < most);
    if !small(d, 1.0 / scaled as f64) || !angles.iter().all(|(_, a, b)| small(a, f64::MAX) && small(b, f64::MAX)) {
        return false;
    }
    let (mut re, mut im) = (Term::one(), Term::zero());
    for (c, a, b) in &angles {
        let Some(k) = times(c) else { return false };
        let b = if k < 0 { neg(b.clone()) } else { b.clone() };
        for _ in 0..k.abs() {
            let next = sub(mul(vec![re.clone(), a.clone()]), mul(vec![im.clone(), b.clone()]));
            im = commands::expand(&add(vec![mul(vec![re, b.clone()]), mul(vec![im, a.clone()])]));
            re = commands::expand(&next);
        }
    }
    zero(&im)
}
