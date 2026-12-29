//! 係数がガウス有理数 $a+bi$ の多項式の根と、円の中の零点の個数（検算 q11）。
//!
//! - [`roots`]: 数値の根を近いガウス有理数に直して入れ、ちょうど 0 になるものだけを割っていく。残りが 2 次以下なら根の公式で。
//!   $z^3+(1-i)z^2-(1+2i)z-1-i$ のように展開して書いた分母の極も、これで厳密に求まる
//! - [`logarithmic`]: $f=\frac{mD'}D$ の形なら $\frac1{2\pi i}\oint f\,dz=m\cdot$（円の中の $D$ の零点の個数）。根が式で書けなくても、個数は整数なので決まる
//!   （重複度は、$\gcd(D,D')$ をくり返して厳密に。零点が円に近すぎれば決めない）

use super::num::{Int, Nat, Rat};
use super::term::{add, div, mul, neg, pow, Atom, Term};
use num_complex::Complex64 as C;

type Q = (Rat, Rat);
/// 低い次数からの係数。最高次は 0 でない
pub(super) type Coeffs = Vec<Q>;

fn is_zero(a: &Q) -> bool {
    a.0.is_zero() && a.1.is_zero()
}

fn times(a: &Q, b: &Q) -> Q {
    (a.0.clone() * &b.0 - a.1.clone() * &b.1, a.0.clone() * &b.1 + a.1.clone() * &b.0)
}

fn less(a: &Q, b: &Q) -> Q {
    (a.0.clone() - &b.0, a.1.clone() - &b.1)
}

fn over(a: &Q, b: &Q) -> Q {
    let n = b.0.clone() * &b.0 + b.1.clone() * &b.1;
    let v = times(a, &(b.0.clone(), -b.1.clone()));
    (v.0 / &n, v.1 / &n)
}

pub(super) fn trimmed(mut p: Coeffs) -> Coeffs {
    while p.last().is_some_and(is_zero) {
        p.pop();
    }
    p
}

/// 商と余り（`d` は 0 でない）
fn divided(p: &Coeffs, d: &Coeffs) -> (Coeffs, Coeffs) {
    let mut r = p.clone();
    let mut q = vec![(Rat::ZERO, Rat::ZERO); (p.len() + 1).saturating_sub(d.len())];
    while r.len() >= d.len() {
        let at = r.len() - d.len();
        let c = over(&r[r.len() - 1], &d[d.len() - 1]);
        for (k, x) in d.iter().enumerate() {
            r[at + k] = less(&r[at + k], &times(&c, x));
        }
        q[at] = c;
        r.pop();
        r = trimmed(r);
    }
    (trimmed(q), r)
}

fn common(a: &Coeffs, b: &Coeffs) -> Coeffs {
    let (mut a, mut b) = (a.clone(), b.clone());
    while !b.is_empty() {
        let r = divided(&a, &b).1;
        // 係数が大きくならないよう、最高次を 1 に
        a = b;
        b = match r.last().cloned() {
            Some(top) => r.iter().map(|c| over(c, &top)).collect(),
            None => r,
        };
    }
    a
}

fn derivative(p: &Coeffs) -> Coeffs {
    let up = |k: usize, c: &Q| (c.0.clone() * Rat::from(Int::from(k as i64)), c.1.clone() * Rat::from(Int::from(k as i64)));
    trimmed(p.iter().enumerate().skip(1).map(|(k, c)| up(k, c)).collect())
}

fn value(p: &Coeffs, z: &Q) -> Q {
    p.iter().rev().fold((Rat::ZERO, Rat::ZERO), |s, c| {
        let v = times(&s, z);
        (v.0 + &c.0, v.1 + &c.1)
    })
}

/// 重根の無い多項式の、数値の根（デュラン・ケルナー法）。収束しなければ None
fn numeric(p: &Coeffs) -> Option<Vec<C>> {
    let top = p.last()?;
    let a: Vec<C> = p.iter().map(|c| over(c, top)).map(|c| C::new(c.0.to_f64().value(), c.1.to_f64().value())).collect();
    let n = a.len() - 1;
    let bound = 1.0 + a[..n].iter().map(|c| c.norm()).fold(0.0, f64::max);
    if !bound.is_finite() || n > 40 {
        return None;
    }
    let mut z: Vec<C> = (0..n).map(|k| C::from_polar(bound.min(2.0) * 0.7, 0.4 + std::f64::consts::TAU * k as f64 / n as f64)).collect();
    let eval = |x: C| a.iter().rev().fold(C::new(0.0, 0.0), |s, c| s * x + c);
    for _ in 0..500 {
        let mut most = 0.0f64;
        for k in 0..n {
            let d: C = (0..n).filter(|j| *j != k).map(|j| z[k] - z[j]).product();
            let step = eval(z[k]) / d;
            if !step.re.is_finite() || !step.im.is_finite() {
                return None;
            }
            z[k] -= step;
            most = most.max(step.norm() / (1.0 + z[k].norm()));
        }
        if most < 1e-15 {
            return Some(z);
        }
    }
    // 最後の桁だけ揺れているなら使う
    let close = (0..n).all(|k| {
        let d: C = (0..n).filter(|j| *j != k).map(|j| z[k] - z[j]).product();
        (eval(z[k]) / d).norm() < 1e-10 * (1.0 + z[k].norm())
    });
    close.then_some(z)
}

fn near(x: f64) -> Option<Rat> {
    (1..=720u64).find_map(|q| {
        let n = (x * q as f64).round();
        ((n / q as f64 - x).abs() <= 1e-9 * (1.0 + x.abs()) && n.abs() < 1e12).then(|| Rat::from_parts(Int::from(n as i64), Nat::from(q)))
    })
}

fn term(z: &Q) -> Term {
    add(vec![Term::Num(z.0.clone()), mul(vec![Term::Num(z.1.clone()), Term::Atom(Atom::I)])])
}

/// 相異なる根の全部。式で書けない根が残れば None
pub(super) fn roots(p: &Coeffs) -> Option<Vec<Term>> {
    if p.len() <= 1 {
        return Some(Vec::new());
    }
    let mut left = divided(p, &common(p, &derivative(p))).0;
    let mut out = Vec::new();
    if left.len() > 3 {
        for z in numeric(&left)? {
            let (Some(x), Some(y)) = (near(z.re), near(z.im)) else { continue };
            let at = (x, y);
            if is_zero(&value(&left, &at)) {
                left = divided(&left, &vec![(-at.0.clone(), -at.1.clone()), (Rat::ONE, Rat::ZERO)]).0;
                out.push(term(&at));
            }
        }
    }
    match left.as_slice() {
        [] | [_] => {}
        [b, a] => {
            let v = over(b, a);
            out.push(term(&(-v.0, -v.1)));
        }
        [c, b, a] => {
            let four = Rat::from(Int::from(4));
            let (bb, ac) = (times(b, b), times(a, c));
            let d = pow(term(&less(&bb, &(ac.0 * &four, ac.1 * &four))), Term::rat(1, 2));
            let low = mul(vec![Term::int(2), term(a)]);
            for s in [d.clone(), neg(d)] {
                out.push(div(add(vec![neg(term(b)), s]), low.clone()));
            }
        }
        _ => return None,
    }
    Some(out)
}

/// $\frac nd=\frac{mD'}D$（$D=d$、$m$ は数）なら、円の中の $d$ の零点の個数（重複度つき）の $m$ 倍
pub(super) fn logarithmic(n: &Coeffs, d: &Coeffs, center: C, radius: f64) -> Option<Term> {
    let slope = derivative(d);
    let m = over(n.last()?, slope.last()?);
    if n.len() != slope.len() || !n.iter().zip(&slope).all(|(a, b)| is_zero(&less(a, &times(&m, b)))) {
        return None;
    }
    let mut count = 0i64;
    let mut level = d.clone();
    while level.len() > 1 {
        let rest = common(&level, &derivative(&level));
        for z in numeric(&divided(&level, &rest).0)? {
            let gap = (z - center).norm() - radius;
            if gap.abs() < 1e-6 * (1.0 + radius) {
                return None;
            }
            count += i64::from(gap < 0.0);
        }
        level = rest;
    }
    Some(mul(vec![Term::int(count), term(&m)]))
}

#[cfg(test)]
mod tests {
    use super::super::num;
    use super::*;

    fn poly(v: &[(i64, i64)]) -> Coeffs {
        v.iter().map(|(a, b)| (Rat::from(Int::from(*a)), Rat::from(Int::from(*b)))).collect()
    }

    /// (z−1−i)²(z+2)(z−i): 重根も 1 回ずつ
    #[test]
    fn splits_expanded_products() {
        let one = |a: i64, b: i64| poly(&[(-a, -b), (1, 0)]);
        let up = |p: &Coeffs, q: &Coeffs| {
            let mut out = vec![(Rat::ZERO, Rat::ZERO); p.len() + q.len() - 1];
            for (i, a) in p.iter().enumerate() {
                for (j, b) in q.iter().enumerate() {
                    let v = times(a, b);
                    out[i + j] = (out[i + j].0.clone() + v.0, out[i + j].1.clone() + v.1);
                }
            }
            out
        };
        let p = [one(1, 1), one(1, 1), one(-2, 0), one(0, 1)].iter().fold(poly(&[(1, 0)]), |p, q| up(&p, q));
        let found = roots(&p).unwrap();
        assert_eq!(found.len(), 3);
        for z in [(1, 1), (-2, 0), (0, 1)] {
            assert!(found.contains(&term(&(Rat::from(Int::from(z.0)), Rat::from(Int::from(z.1))))), "{found:?}");
        }
        let slope = derivative(&p);
        let count = |r: f64| logarithmic(&slope, &p, C::new(0.0, 0.0), r).and_then(|t| t.as_rat().and_then(num::as_int));
        assert_eq!(count(1.2), Some(Int::from(1)));
        assert_eq!(count(1.8), Some(Int::from(3)));
        assert_eq!(count(3.0), Some(Int::from(4)));
        assert_eq!(count(2.0), None);
    }
}
