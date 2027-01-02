//! 多変数の多項式の、$\mathbb Q$・$\mathbb R$・$\mathbb C$ の上の既約な因子。係数は有理数。
//!
//! 重なりの無い $f\in\mathbb Q[x_1,\dots,x_n]$（次数 $d$）が $\mathbb C$ の上で $f=f_1\cdots f_r$ と割れるとき、
//! 次数 $d-1$ 以下の $g_j$ で $\omega=\sum_j\frac{g_j}f\,dx_j$ が閉じている（$d\omega=0$）ものの全体は、
//! $\sum_i\lambda_i\frac{df_i}{f_i}$（$\lambda_i\in\mathbb C$）だけなので、次元はちょうど $r$。閉じている条件は $g_j$ の係数の 1 次方程式で、
//! 有理数だけで解ける（[`closed_forms`]）。**$r=1$ なら $\mathbb C$ の上で既約**という証明になり、点を入れて試すことはしない。
//!
//! $r>1$ なら、有理数の解 1 つの $\lambda_i=\left.\frac{g_1}{\partial_1f}\right|_{f_i=0}$ の最小多項式 $E$ を求める。
//! - $E$ の $\mathbb Q$ の上の因数 1 つずつが、$f$ の $\mathbb Q$ の上の既約な因子
//! - $E$ の実数の根と、共役な根の組の 1 つずつが、$\mathbb R$ の上の既約な因子（$\overline{f_i}$ の値は $\overline{\lambda_i}$）
//! - $E$ の根の 1 つずつが、$\mathbb C$ の上の既約な因子
//!
//! 因子の式は、直線の上（1 変数）で最大公約数をとり、次数ごとに元の変数へ持ち上げる（[`lifted`]）。掛けて元の式に戻ることを確かめる。

use fieldnum::trees::CollectTree as _;
use num_complex::Complex64;

use super::field::{inverse_mod, near, product, quotient, shared, sum, trimmed, Echelon, Field, Line, Poly, Sparse};
use crate::exact::mpoly::MPoly;
use crate::exact::num::Rat;
use crate::exact::poly::{self, Poly as Line1};
use crate::exact::{roots, Budget};
use crate::views::singular::numbers::{self as numbers, Cx};

/// 連立方程式の未知数の数の目安（超えれば断る）
const UNKNOWNS: usize = 900;
const EFFORT: u64 = 20_000_000;

pub(crate) fn from_exact(p: &MPoly) -> Poly<Rat> {
    Poly { n: p.n, t: p.t.iter().map(|(e, c)| (e.to_vec(), c.clone())).collect_tree() }
}

pub(crate) fn to_exact(p: &Poly<Rat>) -> MPoly {
    MPoly { n: p.n, t: p.t.clone().into() }
}

/// $\mathbb C$ の上の既約な因子 1 つ
#[derive(Debug, Clone)]
pub(crate) struct Part {
    /// 平方根の数で書けたときの式
    pub exact: Option<Poly<Cx>>,
    /// 小数の係数の式（描く・見せるため）
    pub near: Poly<Complex64>,
    pub times: u32,
}

/// $\mathbb Q$ の上の既約な因子 1 つと、その $\mathbb C$ の上の因子
#[derive(Debug, Clone)]
pub(crate) struct Rational {
    pub poly: MPoly,
    pub times: u32,
    /// $\mathbb C$ の上の既約な因子の数・$\mathbb R$ の上の既約な因子の数
    pub over_c: usize,
    pub over_r: usize,
    pub parts: Vec<Part>,
}

/// 定数倍を除いた因数分解。0 と定数なら空。計算が大きすぎれば None
pub(crate) fn factors(f: &MPoly) -> Option<Vec<Rational>> {
    if f.is_zero() || f.as_constant().is_some() {
        return Some(Vec::new());
    }
    let free = numbers::squarefree(f)?;
    // 出てくる変数だけの式にする
    let used: Vec<usize> = (0..f.n).filter(|k| free.deg_in(*k) > 0).collect();
    let small = MPoly { n: used.len(), t: free.t.iter().map(|(e, c)| (used.iter().map(|k| e[*k]).collect::<crate::exact::terms::Exps>(), c.clone())).collect_tree().into() };
    fn wide<F: Clone>(t: &std::collections::BTreeMap<Vec<u32>, F>, used: &[usize], n: usize) -> std::collections::BTreeMap<Vec<u32>, F> {
        t.iter().map(|(e, c)| { let mut w = vec![0; n]; used.iter().zip(e).for_each(|(k, d)| w[*k] = *d); (w, c.clone()) }).collect_tree()
    }
    let mut out = Vec::new();
    for mut r in squarefree(&small)? {
        r.poly = numbers::tidy(&MPoly { n: f.n, t: wide(&from_exact(&r.poly).t, &used, f.n).into() });
        let (mut left, mut times) = (f.clone(), 0);
        while let Some(q) = numbers::divided(&left, &r.poly) {
            (left, times) = (q, times + 1);
        }
        r.times = times;
        for p in &mut r.parts {
            p.times = times;
            p.exact = p.exact.take().map(|e| Poly { n: f.n, t: wide(&e.t, &used, f.n) });
            p.near = Poly { n: f.n, t: wide(&p.near.t, &used, f.n) };
        }
        out.push(r);
    }
    out.sort_by_key(|r| (r.poly.t.keys().map(|e| e.iter().sum::<u32>()).max(), r.poly.t.len(), format!("{:?}", r.poly.t)));
    Some(out)
}

/// 斜めの変数替え $x_j\to x_j+s_jx_1$ と、直線 $x_j=c_j$
struct Slant {
    s: Vec<Rat>,
    c: Vec<Rat>,
}

impl Slant {
    /// 替えた式で、$x_1$ の一番高い係数が定数、直線の上で重なりが無いもの
    fn find(f: &Poly<Rat>) -> Option<(Slant, Poly<Rat>, Line<Rat>)> {
        const S: [i64; 9] = [0, 1, -1, 2, -2, 3, -3, 5, 7];
        const C: [i64; 9] = [1, 2, -1, 3, -2, 5, -4, 7, 11];
        let d = f.degree();
        for k in 0..40usize {
            let pick = |t: &[i64; 9], j: usize, a: usize| Rat::from(t[(a + a / 9 * j + if a > 2 { j } else { 0 }) % 9]);
            let slant = Slant { s: (0..f.n - 1).map(|j| pick(&S, j, k / 5)).collect(), c: (0..f.n - 1).map(|j| pick(&C, j, k)).collect() };
            let g = slant.sheared(f, false);
            let lead = g.t.iter().filter(|(e, _)| e[0] == d).map(|(_, c)| c.clone()).next();
            let Some(lead) = lead else { continue };
            let g = g.scale(&(Rat::ONE / lead));
            let line = slant.on_line(&g);
            if line.len() as u32 == d + 1 && shared(&line, &slope(&line))?.len() == 1 {
                return Some((slant, g, line));
            }
        }
        None
    }

    fn sheared<F: Field>(&self, f: &Poly<F>, back: bool) -> Poly<F> {
        let n = f.n;
        let into: Vec<Poly<F>> = (0..n).map(|k| {
            let x = Poly::var(n, k);
            if k == 0 { return x; }
            let s = F::of(&self.s[k - 1]);
            x.add(&Poly::var(n, 0).scale(&if back { s.minus_self() } else { s }))
        }).collect();
        if self.s.iter().all(|s| s.is_zero()) { f.clone() } else { f.composed(&into, n) }
    }

    /// 直線 $x_j=c_j$ の上の、$x_1$ の式
    fn on_line<F: Field>(&self, g: &Poly<F>) -> Line<F> {
        let top = g.t.keys().map(|e| e[0]).max().unwrap_or(0) as usize;
        let mut out = vec![F::zero(); top + 1];
        for (e, v) in &g.t {
            let c = self.c.iter().zip(&e[1..]).fold(v.clone(), |v, (c, k)| (0..*k).fold(v, |v, _| v.times(&F::of(c))));
            out[e[0] as usize] = out[e[0] as usize].plus(&c);
        }
        trimmed(out)
    }

    /// 原点を直線の上に移す（`back` なら戻す）
    fn moved<F: Field>(&self, g: &Poly<F>, back: bool) -> Poly<F> {
        let n = g.n;
        let into: Vec<Poly<F>> = (0..n).map(|k| {
            let x = Poly::var(n, k);
            if k == 0 { return x; }
            let c = F::of(&self.c[k - 1]);
            x.add(&Poly::constant(n, if back { c.minus_self() } else { c }))
        }).collect();
        g.composed(&into, n)
    }
}

pub(crate) fn slope<F: Field>(a: &[F]) -> Line<F> {
    trimmed(a.iter().enumerate().skip(1).map(|(k, c)| c.times(&F::of(&Rat::from(k as u32)))).collect())
}

/// 次数が `most` 以下の指数の全部
fn exponents(n: usize, most: u32) -> Vec<Vec<u32>> {
    if n == 0 {
        return vec![Vec::new()];
    }
    (0..=most).flat_map(|k| exponents(n - 1, most - k).into_iter().map(move |mut e| { e.insert(0, k); e })).collect()
}

/// 閉じた $\sum\frac{g_j}fdx_j$（$\deg g_j<d$）の基底の $g_1$ の並び。並びの長さが、$\mathbb C$ の上の因子の数
fn closed_forms<F: Field>(f: &Poly<F>) -> Option<Vec<Poly<F>>> {
    let n = f.n;
    let list = exponents(n, f.degree() - 1);
    let m = list.len();
    if m * n > UNKNOWNS {
        return None;
    }
    let slopes: Vec<Poly<F>> = (0..n).map(|k| f.slope(k)).collect();
    let mut all = Echelon::new();
    for i in 0..n {
        for j in i + 1..n {
            // f ∂_j g_i − g_i ∂_j f − f ∂_i g_j + g_j ∂_i f = 0
            let mut rows: std::collections::BTreeMap<Vec<u32>, Sparse<F>> = Default::default();
            for (own, other, sign) in [(i, j, F::one()), (j, i, F::one().minus_self())] {
                for (k, e) in list.iter().enumerate() {
                    let one = Poly { n, t: [(e.clone(), sign.clone())].into() };
                    let p = f.mul(&one.slope(other)).sub(&one.mul(&slopes[other]));
                    for (at, c) in p.t {
                        rows.entry(at).or_default().insert(own * m + k, c);
                    }
                }
            }
            for r in rows.into_values() {
                all.push(r);
            }
        }
    }
    Some(all.kernel(m * n).into_iter().map(|v| {
        let mut g = Poly::zero(n);
        list.iter().zip(&v).for_each(|(e, c)| g.put(e.clone(), c.clone()));
        g
    }).collect())
}

/// $\mathbb C$ の上の既約な因子の数（係数はどの体でもよい。重なりの無い式）
pub(crate) fn count<F: Field>(f: &Poly<F>) -> Option<usize> {
    let used: Vec<usize> = (0..f.n).filter(|k| f.t.keys().any(|e| e[*k] > 0)).collect();
    match used.len() {
        0 => Some(0),
        1 => Some(f.degree() as usize),
        _ => Some(closed_forms(&Poly { n: used.len(), t: f.t.iter().map(|(e, c)| (used.iter().map(|k| e[*k]).collect(), c.clone())).collect_tree() })?.len()),
    }
}

/// u の p を法とする最小多項式（先頭の係数は 1）
fn minimal(u: &[Rat], p: &[Rat]) -> Option<Line<Rat>> {
    let d = p.len() - 1;
    let mut all: Echelon<Rat> = Echelon::new();
    let mut now: Line<Rat> = vec![Rat::ONE];
    // 列は、値の係数 d 個の後ろに、何乗かの印
    for k in 0..=d {
        let mut r: Sparse<Rat> = now.iter().enumerate().filter(|(_, c)| !c.is_zero()).map(|(j, c)| (j, c.clone())).collect_tree();
        r.insert(d + k, Rat::ONE);
        let left = all.reduced(r.clone());
        if left.keys().next().is_none_or(|j| *j >= d) {
            let c: Line<Rat> = (0..=k).map(|j| left.get(&(d + j)).cloned().unwrap_or(Rat::ZERO)).collect();
            let top = c.last()?.inverse()?;
            return Some(c.iter().map(|x| x.clone() * &top).collect());
        }
        all.push(r);
        now = quotient(&product(&now, u), p)?.1;
    }
    None
}

/// 式 E に u を入れた値（p を法として）
fn at_mod<F: Field>(e: &[F], u: &[F], p: &[F]) -> Option<Line<F>> {
    let mut out: Line<F> = Vec::new();
    for c in e.iter().rev() {
        out = quotient(&sum(&product(&out, u), std::slice::from_ref(c)), p)?.1;
    }
    Some(out)
}

/// 直線の上の互いに素な因子 `parts`（先頭は 1、積は `g` の直線の上の値）を、`g`（先頭が 1）の因子に持ち上げる
fn lifted<F: Field>(g: &Poly<F>, slant: &Slant, parts: &[Line<F>], close: bool) -> Option<Vec<Poly<F>>> {
    let (n, d) = (g.n, g.degree());
    if parts.len() == 1 {
        return Some(vec![g.clone()]);
    }
    let g = slant.moved(g, false);
    let wide = |p: &Line<F>, tail: &[u32]| {
        let mut out = Poly::zero(n);
        p.iter().enumerate().for_each(|(k, c)| { let mut e = vec![k as u32]; e.extend(tail); out.put(e, c.clone()); });
        out
    };
    let shares: Vec<Line<F>> = (0..parts.len()).map(|i| {
        let rest = parts.iter().enumerate().filter(|(j, _)| *j != i).fold(vec![F::one()], |a, (_, b)| product(&a, b));
        inverse_mod(&rest, &parts[i])
    }).collect::<Option<_>>()?;
    let mut now: Vec<Poly<F>> = parts.iter().map(|p| wide(p, &vec![0; n - 1])).collect();
    let whole = |v: &[Poly<F>], most: u32| v.iter().skip(1).fold(v[0].clone(), |a, b| {
        let mut out = Poly::zero(n);
        for (e, c) in &a.t {
            for (f, d) in b.t.iter().filter(|(f, _)| e[1..].iter().sum::<u32>() + f[1..].iter().sum::<u32>() <= most) {
                out.put(e.iter().zip(f).map(|(x, y)| x + y).collect(), c.times(d));
            }
        }
        out
    });
    for k in 1..=d {
        let gap = g.sub(&whole(&now, k));
        let mut by: std::collections::BTreeMap<Vec<u32>, Line<F>> = Default::default();
        for (e, c) in gap.t.iter().filter(|(e, _)| e[1..].iter().sum::<u32>() == k) {
            let v = by.entry(e[1..].to_vec()).or_default();
            if v.len() <= e[0] as usize {
                v.resize(e[0] as usize + 1, F::zero());
            }
            v[e[0] as usize] = c.clone();
        }
        for (tail, v) in by {
            for (i, p) in parts.iter().enumerate() {
                now[i] = now[i].add(&wide(&quotient(&product(&v, &shares[i]), p)?.1, &tail));
            }
        }
    }
    // 掛けて元に戻ることを確かめる（小数の体では、係数の近さで）
    let gap = whole(&now, 2 * d).sub(&g);
    if !close && !gap.is_zero() {
        return None;
    }
    Some(now.iter().map(|p| slant.moved(p, true)).collect())
}

/// 重なりの無い式（変数は全部出てくる）
fn squarefree(f: &MPoly) -> Option<Vec<Rational>> {
    let g = from_exact(f);
    let (slant, g, line, u, e) = if g.n == 1 {
        let slant = Slant { s: Vec::new(), c: Vec::new() };
        let g = g.monic();
        let line = slant.on_line(&g);
        (slant, g, line.clone(), vec![Rat::ZERO, Rat::ONE], line)
    } else {
        let forms = closed_forms(&g)?;
        let r = forms.len();
        let (slant, sheared, line) = Slant::find(&g)?;
        if r <= 1 {
            let part = Part { exact: Some(g.map(&Cx::of).monic()), near: g.map(&Complex64::of).monic(), times: 1 };
            return Some(vec![Rational { poly: f.clone(), times: 1, over_c: 1, over_r: 1, parts: vec![part] }]);
        }
        // 閉じた形は変数替えで替わるので、替えた式でもう一度求める
        let forms = if slant.s.iter().all(|s| s.is_zero()) { forms } else { closed_forms(&sheared)? };
        let under = inverse_mod(&slope(&line), &line)?;
        let mut found = None;
        for k in 0..12i64 {
            let mix = forms.iter().enumerate().fold(Poly::zero(g.n), |a, (j, g)| {
                let c = if k == 0 { j as i64 } else { ((j as i64 + 1) * (j as i64 + k) * (2 * k + 1)) % 23 - 7 };
                a.add(&g.scale(&Rat::from(c)))
            });
            let u = quotient(&product(&slant.on_line(&mix), &under), &line)?.1;
            let e = minimal(&u, &line)?;
            if e.len() == r + 1 {
                found = Some((u, e));
                break;
            }
        }
        let (u, e) = found?;
        (slant, sheared, line, u, e)
    };
    let budget = Budget::new(EFFORT);
    let split = poly::factor(&Line1::new(e), &budget);
    if !split.complete {
        return None;
    }
    let own: Vec<Line<Rat>> = split.factors.iter().map(|(p, _)| p.monic().0).collect();
    let lines: Vec<Line<Rat>> = own.iter().map(|e| shared(&line, &at_mod(e, &u, &line)?)).collect::<Option<_>>()?;
    let polys = lifted(&g, &slant, &lines, false)?;
    // 根が全部、平方根の数で書けるか
    let values: Vec<Option<Vec<Cx>>> = own.iter().map(|e| numbers::all_roots(&e.iter().map(Cx::of).collect::<Vec<_>>())).collect();
    let u_c: Line<Cx> = u.iter().map(Cx::of).collect();
    let mut out = Vec::new();
    for ((e, p), (l, v)) in own.iter().zip(&polys).zip(lines.iter().zip(&values)) {
        let over_c = e.len() - 1;
        let real = roots::isolate(&Line1::new(e.clone()), &budget).ok()?.len();
        let exact: Option<Vec<Poly<Cx>>> = v.as_ref().and_then(|v| {
            let l: Line<Cx> = l.iter().map(Cx::of).collect();
            let own = quotient(&u_c, &l)?.1;
            let lines: Vec<Line<Cx>> = v.iter().map(|r| shared(&l, &sum(&own, &[r.neg()]))).collect::<Option<_>>()?;
            lifted(&p.map(&Cx::of), &slant, &lines, false)
        });
        let parts: Vec<Part> = match exact {
            Some(v) => v.into_iter().map(|q| {
                let q = slant.sheared(&q, true).monic();
                Part { near: q.map(&near), exact: Some(q), times: 1 }
            }).collect(),
            None => numeric(e, l, &u, p, &slant).unwrap_or_default(),
        };
        out.push(Rational { poly: to_exact(&slant.sheared(p, true)), times: 1, over_c, over_r: real + (over_c - real) / 2, parts });
    }
    Some(out)
}

/// 根を平方根で書けない因子の、小数の係数の式
fn numeric(e: &[Rat], l: &[Rat], u: &[Rat], p: &Poly<Rat>, slant: &Slant) -> Option<Vec<Part>> {
    let c = |v: &[Rat]| v.iter().map(Complex64::of).collect::<Vec<_>>();
    let value = |v: &[Complex64], x: Complex64| v.iter().rev().fold(Complex64::zero(), |s, c| s * x + c);
    let (lambda, spots, u) = (simple_roots(&c(e))?, simple_roots(&c(l))?, c(u));
    let mut own: Vec<Vec<Complex64>> = vec![vec![Complex64::one()]; lambda.len()];
    for x in spots {
        let v = value(&u, x);
        let k = (0..lambda.len()).min_by(|a, b| (lambda[*a] - v).norm().total_cmp(&(lambda[*b] - v).norm()))?;
        own[k] = product(&own[k], &[-x, Complex64::one()]);
    }
    if own.iter().any(|p| p.len() < 2) {
        return None;
    }
    let made = lifted(&p.map(&Complex64::of), slant, &own, true)?;
    Some(made.into_iter().map(|q| Part { exact: None, near: slant.sheared(&q, true).monic(), times: 1 }).collect())
}

/// 重なりの無い 1 変数の式の根の全部（小数。アバース法）
pub(crate) fn simple_roots(c: &[Complex64]) -> Option<Vec<Complex64>> {
    let d = c.len().checked_sub(1)?;
    let top = *c.last()?;
    let r = 1.0 + c[..d].iter().map(|x| (x / top).norm()).fold(0.0, f64::max);
    let mut z: Vec<Complex64> = (0..d).map(|k| Complex64::from_polar(r * 0.7, 0.4 + std::f64::consts::TAU * k as f64 / d as f64)).collect();
    for _ in 0..500 {
        let mut most: f64 = 0.0;
        for k in 0..d {
            let (p, q) = c.iter().rev().fold((Complex64::zero(), Complex64::zero()), |(p, q), a| (p * z[k] + a, q * z[k] + p));
            if p.norm() == 0.0 {
                continue;
            }
            let push: Complex64 = (0..d).filter(|j| *j != k).map(|j| (z[k] - z[j]).inv()).sum();
            let w = p / (q - p * push);
            if !w.is_finite() {
                return None;
            }
            z[k] -= w;
            most = most.max(w.norm() / (1.0 + z[k].norm()));
        }
        if most < 1e-15 {
            break;
        }
    }
    Some(z)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(t: &str) -> MPoly {
        numbers::polynomial(t, &["z".to_string(), "w".to_string(), "u".to_string()]).unwrap()
    }

    /// （ℚ の因子の数, ℝ, ℂ）。重なりも数える
    fn counts(t: &str) -> [usize; 3] {
        let v = factors(&p(t)).unwrap();
        // 掛けて元に戻る
        let whole = v.iter().fold(MPoly::one(3), |a, r| (0..r.times).fold(a, |a, _| a.mul(&r.poly).unwrap()));
        assert!(numbers::divided(&p(t), &whole).unwrap().as_constant().is_some(), "{t}");
        for r in &v {
            assert_eq!(r.parts.len(), r.over_c, "{t}");
            let real = r.parts.iter().filter(|p| p.near.t.values().all(|c| c.im.abs() < 1e-9)).count();
            assert_eq!(real + (r.parts.len() - real) / 2, r.over_r, "{t}");
        }
        let sum = |f: &dyn Fn(&Rational) -> usize| v.iter().map(|r| f(r) * r.times as usize).sum();
        [sum(&|_| 1), sum(&|r| r.over_r), sum(&|r| r.over_c)]
    }

    #[test]
    fn factors_over_the_three_fields() {
        assert_eq!(counts("z^(2)-w^(2)"), [2, 2, 2]);
        assert_eq!(counts("z^(2)+w^(2)-1"), [1, 1, 1]);
        assert_eq!(counts("z^(3)-w^(2)"), [1, 1, 1]);
        assert_eq!(counts("z^(2)*w-w^(3)"), [3, 3, 3]);
        assert_eq!(counts("z^(2)+w^(2)"), [1, 1, 2]);
        assert_eq!(counts("z^(2)-2*w^(2)"), [1, 2, 2]);
        assert_eq!(counts("z^(3)-2*w^(3)"), [1, 2, 3]);
        assert_eq!(counts("z^(4)+w^(4)"), [1, 2, 4]);
        assert_eq!(counts("(z^(2)+w^(2))^(2)*(z-1)"), [3, 3, 5]);
        assert_eq!(counts("z^(2)+1"), [1, 1, 2]);
        assert_eq!(counts("z*w-1"), [1, 1, 1]);
        assert_eq!(counts("z*w"), [2, 2, 2]);
        assert_eq!(counts("(z^(2)+w^(3)+1)*(z*w-3)"), [2, 2, 2]);
        // (z² + w)² + 1 = (z² + w + i)(z² + w − i)
        assert_eq!(counts("(z^(2)+w)^(2)+1"), [1, 1, 2]);
        // 変数 3 つ
        assert_eq!(counts("z^(2)+w^(2)+u^(2)"), [1, 1, 1]);
        assert_eq!(counts("z^(2)*u-w^(2)*u"), [3, 3, 3]);
        assert_eq!(counts("(z+w*u)^(2)-3*(u+1)^(2)"), [1, 2, 2]);
    }

    #[test]
    fn cubic_coefficients_come_as_numbers() {
        let v = factors(&p("z^(3)-2*w^(3)")).unwrap();
        for part in &v[0].parts {
            assert!(part.exact.is_none());
            // z = 2^{1/3} ζ w
            let c = part.near.t.get(&vec![0, 1, 0]).unwrap();
            assert!((c.powu(3) + Complex64::new(2.0, 0.0)).norm() < 1e-9, "{c}");
        }
    }
}
