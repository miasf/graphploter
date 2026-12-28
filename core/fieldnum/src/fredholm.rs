//! 積分核 $K(x,y)$ と、両端の決まった積分方程式 $u(x)=g(x)+\lambda\int_a^bK(x,y)u(y)\,dy$ の計算の芯。
//!
//! - 関数は、区間を分けた小区間ごとのルジャンドル多項式（長さ 1 にそろえた正規直交な基底。[`Basis`]）の係数で持つ
//! - 作用素を基底に掛けた値 $\int_a^bK(x_i,y)\varphi_j(y)\,dy$（[`rows`]）は、核の折れ目（$|x-y|$ の $y=x$）で積分を切ってからガウスの点で足す。
//!   折れ目をまたいで足すと、点を増やしても誤差が点の数の 2 乗でしか減らない
//! - 解（[`solve`]）は、小区間のガウスの点で式が成り立つ係数。残差（[`residual`]）は、**解くのに使っていない点**で、別の点の数の積分で測る
//! - 特異値の展開（[`singular`]）は、正規直交な基底での行列 $B_{mn}=\iint\varphi_m(x)K(x,y)\varphi_n(y)$ の特異値分解

use crate::decompose::C;
use crate::matrices::Z;

/// 区間 $[-1,1]$ のガウスの点と重み（小さい順）
pub fn gauss(n: usize) -> Vec<(f64, f64)> {
    let mut out = vec![(0.0, 0.0); n];
    for k in 0..n.div_ceil(2) {
        let mut t = (std::f64::consts::PI * (k as f64 + 0.75) / (n as f64 + 0.5)).cos();
        let mut slope = 1.0;
        for _ in 0..100 {
            let (mut p, mut q) = (1.0, 0.0);
            for j in 1..=n {
                (p, q) = (((2 * j - 1) as f64 * t * p - (j - 1) as f64 * q) / j as f64, p);
            }
            slope = n as f64 * (t * p - q) / (t * t - 1.0);
            let step = p / slope;
            t -= step;
            if step.abs() < 1e-16 {
                break;
            }
        }
        if n % 2 == 1 && k == n / 2 {
            t = 0.0;
        }
        let w = 2.0 / ((1.0 - t * t) * slope * slope);
        out[k] = (-t, w);
        out[n - 1 - k] = (t, w);
    }
    out
}

/// 核: 値（点の並びでまとめて）と、`x` を決めたときの `y` の折れ目
pub struct Kernel<'a> {
    pub value: &'a dyn Fn(&[f64], &[f64], &mut [f64]),
    pub cuts: &'a dyn Fn(f64) -> Vec<f64>,
    /// 折れ目へ向かって 1/3 ずつ細かく切る回数（$\ln\lvert x-y\rvert$ のように、折れ目で値が限りなく大きくなる核。0 なら切るだけ）
    pub grade: usize,
}

/// 小区間ごとのルジャンドル多項式の基底
#[derive(Debug, Clone, PartialEq)]
pub struct Basis {
    /// 小区間の端（小さい順。2 個以上）
    pub breaks: Vec<f64>,
    /// 小区間ごとの多項式の数（次数は 1 つ下まで）
    pub degree: usize,
}

impl Basis {
    pub fn len(&self) -> usize {
        (self.breaks.len() - 1) * self.degree
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// 解くのに使う点（小区間ごとのガウスの点）と重み
    pub fn nodes(&self) -> Vec<(f64, f64)> {
        let rule = gauss(self.degree);
        self.breaks.windows(2).flat_map(|p| spread(&rule, p[0], p[1])).collect()
    }

    fn panel(&self, y: f64) -> usize {
        self.breaks[1..self.breaks.len() - 1].iter().take_while(|b| y > **b).count()
    }

    /// 小区間 `p` の基底の、`y` での値
    fn at(&self, p: usize, y: f64) -> Vec<f64> {
        let (c, d) = (self.breaks[p], self.breaks[p + 1]);
        let t = (2.0 * y - c - d) / (d - c);
        let mut out = Vec::with_capacity(self.degree);
        let (mut now, mut last) = (1.0, 0.0);
        for k in 0..self.degree {
            out.push(now * ((2 * k + 1) as f64 / (d - c)).sqrt());
            let j = (k + 1) as f64;
            (now, last) = (((2.0 * j - 1.0) * t * now - (j - 1.0) * last) / j, now);
        }
        out
    }

    /// 係数 `c` の関数の、`y` での値（端の外は、端の小区間の多項式）
    pub fn value(&self, c: &[f64], y: f64) -> f64 {
        let p = self.panel(y);
        self.at(p, y).iter().zip(&c[p * self.degree..]).map(|(a, b)| a * b).sum()
    }

    /// 小区間ごとの、$t=(2y-c-d)/(d-c)$ の多項式の係数（低い次数から）
    pub fn powers(&self, c: &[f64]) -> Vec<Vec<f64>> {
        let n = self.degree;
        // 低い次数からのルジャンドル多項式の係数
        let mut list: Vec<Vec<f64>> = vec![vec![1.0]];
        for j in 1..n {
            let mut next = vec![0.0; j + 1];
            for (k, v) in list[j - 1].iter().enumerate() {
                next[k + 1] += (2 * j - 1) as f64 * v / j as f64;
            }
            if j > 1 {
                for (k, v) in list[j - 2].iter().enumerate() {
                    next[k] -= (j - 1) as f64 * v / j as f64;
                }
            }
            list.push(next);
        }
        (0..self.breaks.len() - 1)
            .map(|p| {
                let size = self.breaks[p + 1] - self.breaks[p];
                let mut out = vec![0.0; n];
                for (k, poly) in list.iter().enumerate() {
                    let scale = c[p * n + k] * ((2 * k + 1) as f64 / size).sqrt();
                    poly.iter().enumerate().for_each(|(i, v)| out[i] += scale * v);
                }
                out
            })
            .collect()
    }

    /// 関数を基底で表した係数
    pub fn project(&self, f: &dyn Fn(&[f64], &mut [f64])) -> Vec<f64> {
        let nodes = self.nodes();
        let xs: Vec<f64> = nodes.iter().map(|n| n.0).collect();
        let mut v = vec![0.0; xs.len()];
        f(&xs, &mut v);
        self.coefficients(&nodes, &v)
    }

    /// 点 [`Basis::nodes`] での値から、係数
    fn coefficients(&self, nodes: &[(f64, f64)], v: &[f64]) -> Vec<f64> {
        let mut out = vec![0.0; self.len()];
        for (i, (x, w)) in nodes.iter().enumerate() {
            let p = i / self.degree;
            for (k, b) in self.at(p, *x).iter().enumerate() {
                out[p * self.degree + k] += w * v[i] * b;
            }
        }
        out
    }
}

fn spread(rule: &[(f64, f64)], c: f64, d: f64) -> Vec<(f64, f64)> {
    rule.iter().map(|(t, w)| ((c + d) / 2.0 + (d - c) / 2.0 * t, w * (d - c) / 2.0)).collect()
}

/// 端 `ends` の間を、`cuts` で分けた区間（`grade` 回、折れ目へ向かって細かく）
fn between(c: f64, d: f64, cuts: &[f64], grade: usize) -> Vec<(f64, f64)> {
    let mut at = vec![c];
    at.extend(cuts.iter().copied().filter(|y| *y > c && *y < d));
    at.push(d);
    let size = d - c;
    // すぐ隣の小区間にある折れ目も
    for y in cuts.iter().filter(|_| grade > 0).filter(|y| **y > c - size && **y < d + size) {
        let mut step = size;
        for _ in 0..grade {
            step /= 3.0;
            at.extend([y - step, y + step].into_iter().filter(|p| *p > c && *p < d));
        }
    }
    at.sort_by(f64::total_cmp);
    at.windows(2).filter(|w| w[1] > w[0]).map(|w| (w[0], w[1])).collect()
}

/// 端の列の、どの区間も両端へ向かって 1/3 ずつ `levels` 回細かく切ったもの（端で傾きが限りなく大きくなる解を、短い小区間で表す）
pub fn graded(breaks: &[f64], levels: usize) -> Vec<f64> {
    let mut out = breaks.to_vec();
    for w in breaks.windows(2) {
        let mut step = w[1] - w[0];
        for _ in 0..levels {
            step /= 3.0;
            out.extend([w[0] + step, w[1] - step]);
        }
    }
    out.sort_by(f64::total_cmp);
    out.dedup_by(|p, q| (*p - *q).abs() <= 1e-13 * (breaks[breaks.len() - 1] - breaks[0]));
    out
}

/// $\int_a^bK(x_i,y)\varphi_j(y)\,dy$（行の順）。1 つの切れ端に `points` 個のガウスの点
pub fn rows(k: &Kernel, basis: &Basis, xs: &[f64], points: usize) -> Vec<f64> {
    let rule = gauss(points);
    let n = basis.len();
    let (mut at, mut left, mut right) = (Vec::new(), Vec::new(), Vec::new());
    for (i, x) in xs.iter().enumerate() {
        let cuts = (k.cuts)(*x);
        for (p, ends) in basis.breaks.windows(2).enumerate() {
            for (c, d) in between(ends[0], ends[1], &cuts, k.grade) {
                for (y, w) in spread(&rule, c, d) {
                    at.push((i, p, w));
                    left.push(*x);
                    right.push(y);
                }
            }
        }
    }
    let mut v = vec![0.0; at.len()];
    (k.value)(&left, &right, &mut v);
    // 折れ目のすぐ隣で、丸めて折れ目そのものになった点の値（ln 0 など）は使わない。重みは区間の 10⁻¹⁴ 倍ほどしかない
    let whole = basis.breaks[basis.breaks.len() - 1] - basis.breaks[0];
    for j in 0..v.len() {
        if !v[j].is_finite() && at[j].2 < 1e-13 * whole && (k.cuts)(left[j]).iter().any(|c| (c - right[j]).abs() <= 1e-13 * whole) {
            v[j] = 0.0;
        }
    }
    let mut out = vec![0.0; xs.len() * n];
    for (j, (i, p, w)) in at.iter().enumerate() {
        for (m, b) in basis.at(*p, right[j]).iter().enumerate() {
            out[i * n + p * basis.degree + m] += w * v[j] * b;
        }
    }
    out
}

/// 逆行列（行の交換つきの掃き出し）。割る数が 0 か、有限でなければ None
pub fn inverse(n: usize, a: &[f64]) -> Option<Vec<f64>> {
    let mut m = a.to_vec();
    let mut inv: Vec<f64> = (0..n * n).map(|k| f64::from(u8::from(k / n == k % n))).collect();
    for c in 0..n {
        let p = (c..n).max_by(|i, j| m[i * n + c].abs().total_cmp(&m[j * n + c].abs()))?;
        if m[p * n + c] == 0.0 || !m[p * n + c].is_finite() {
            return None;
        }
        for j in 0..n {
            m.swap(p * n + j, c * n + j);
            inv.swap(p * n + j, c * n + j);
        }
        let by = 1.0 / m[c * n + c];
        for j in 0..n {
            m[c * n + j] *= by;
            inv[c * n + j] *= by;
        }
        for i in (0..n).filter(|i| *i != c) {
            let f = m[i * n + c];
            if f != 0.0 {
                for j in 0..n {
                    m[i * n + j] -= f * m[c * n + j];
                    inv[i * n + j] -= f * inv[c * n + j];
                }
            }
        }
    }
    inv.iter().all(|v| v.is_finite()).then_some(inv)
}

/// 解いた係数と、$g$ の誤差が解で何倍になるか（$\lVert(I-\lambda K)^{-1}\rVert$ のめやす。最大値の大きさで）
#[derive(Debug, Clone)]
pub struct Solved {
    pub c: Vec<f64>,
    pub growth: f64,
}

/// $u=g+\lambda\int Ku$ を、点 [`Basis::nodes`] で成り立つように解く
pub fn solve(k: &Kernel, g: &dyn Fn(&[f64], &mut [f64]), lambda: f64, basis: &Basis) -> Option<Solved> {
    let n = basis.len();
    let xs: Vec<f64> = basis.nodes().iter().map(|p| p.0).collect();
    let t = rows(k, basis, &xs, basis.degree + 6);
    let own: Vec<Vec<f64>> = xs.iter().enumerate().map(|(i, x)| basis.at(i / basis.degree, *x)).collect();
    let mut m: Vec<f64> = t.iter().map(|v| -lambda * v).collect();
    for i in 0..n {
        for (j, b) in own[i].iter().enumerate() {
            m[i * n + i / basis.degree * basis.degree + j] += b;
        }
    }
    let inv = inverse(n, &m)?;
    let mut right = vec![0.0; n];
    g(&xs, &mut right);
    let c: Vec<f64> = (0..n).map(|i| (0..n).map(|j| inv[i * n + j] * right[j]).sum()).collect();
    let growth = (0..n)
        .map(|i| {
            let from = i / basis.degree * basis.degree;
            (0..n).map(|j| own[i].iter().enumerate().map(|(s, b)| b * inv[(from + s) * n + j]).sum::<f64>().abs()).sum::<f64>()
        })
        .fold(0.0, f64::max);
    c.iter().all(|v| v.is_finite()).then_some(Solved { c, growth })
}

/// 残差を測る点: 解くのに使った点の間と、端の近く
pub fn probes(basis: &Basis) -> Vec<f64> {
    let nodes = basis.nodes();
    let mut at = vec![basis.breaks[0]];
    at.extend(nodes.iter().map(|n| n.0));
    at.push(basis.breaks[basis.breaks.len() - 1]);
    // 使った点と重ならないよう、間を 0.37 : 0.63 に分けた所
    at.windows(2).map(|w| w[0] + 0.37 * (w[1] - w[0])).collect()
}

/// 点 `at` での $g+\lambda\int Ku-u$ の絶対値の最大（積分は、解いたときと違う点で足す）
pub fn residual(k: &Kernel, g: &dyn Fn(&[f64], &mut [f64]), lambda: f64, basis: &Basis, c: &[f64], at: &[f64]) -> f64 {
    let n = basis.len();
    let t = rows(k, basis, at, basis.degree + 9);
    let mut right = vec![0.0; at.len()];
    g(at, &mut right);
    at.iter().enumerate().map(|(i, x)| (right[i] + lambda * (0..n).map(|j| t[i * n + j] * c[j]).sum::<f64>() - basis.value(c, *x)).abs()).fold(0.0, |m, v| if v.is_nan() { f64::INFINITY } else { m.max(v) })
}

/// 基底での行列 $B_{mn}=\iint\varphi_m(x)K(x,y)\varphi_n(y)\,dx\,dy$（行の順）
pub fn matrix(k: &Kernel, basis: &Basis) -> Vec<f64> {
    let n = basis.len();
    let nodes = basis.nodes();
    let xs: Vec<f64> = nodes.iter().map(|p| p.0).collect();
    let t = rows(k, basis, &xs, basis.degree + 6);
    let mut out = vec![0.0; n * n];
    for j in 0..n {
        let column: Vec<f64> = (0..n).map(|i| t[i * n + j]).collect();
        for (i, v) in basis.coefficients(&nodes, &column).into_iter().enumerate() {
            out[i * n + j] = v;
        }
    }
    out
}

/// 核の特異値の展開 $K(x,y)=\sum_r\sigma_ru_r(x)v_r(y)$: 大きい順の特異値と、$u_r$・$v_r$ の係数
#[derive(Debug, Clone)]
pub struct Singular {
    pub s: Vec<f64>,
    pub u: Vec<Vec<f64>>,
    pub v: Vec<Vec<f64>>,
}

pub fn singular(basis: &Basis, b: &[f64]) -> Option<Singular> {
    let n = basis.len();
    let z: Vec<C> = b.iter().map(|v| C(*v, 0.0)).collect();
    let d = crate::decompose::svd(n, n, &z)?;
    let column = |m: &[C], r: usize| -> Vec<f64> { (0..n).map(|i| m[i * n + r].0).collect() };
    let (mut u, mut v): (Vec<_>, Vec<_>) = (0..n).map(|r| (column(&d.u, r), column(&d.v, r))).unzip();
    // 向きをそろえる: u_r の、左の端に近い所の値が正になるように（機械で向きが変わらない）
    let (a, e) = (basis.breaks[0], basis.breaks[basis.breaks.len() - 1]);
    for r in 0..n {
        let near = basis.value(&u[r], a + 1e-3 * (e - a));
        let sign = if near.abs() > 1e-9 { near } else { basis.value(&u[r], a + 0.0137 * (e - a)) };
        if sign < 0.0 {
            u[r].iter_mut().chain(v[r].iter_mut()).for_each(|x| *x = -*x);
        }
    }
    Some(Singular { s: d.s, u, v })
}

/// 固有値（絶対値の大きい順。実部と虚部）
pub fn eigenvalues(n: usize, b: &[f64]) -> Option<Vec<(f64, f64)>> {
    let z: Vec<Z> = b.iter().map(|v| (*v, 0.0)).collect();
    let mut out: Vec<(f64, f64)> = crate::matrices::eigenvalues(n, &z)?.iter().map(|z| (z.0, z.1)).collect();
    out.sort_by(|p, q| q.0.hypot(q.1).total_cmp(&p.0.hypot(p.1)).then(q.0.total_cmp(&p.0)).then(q.1.total_cmp(&p.1)));
    Some(out)
}

/// 実数の固有値 `mu` の固有ベクトル（長さ 1）。$B-\mu I$ のいちばん小さい特異値の向き
pub fn eigenvector(n: usize, b: &[f64], mu: f64) -> Option<Vec<f64>> {
    let z: Vec<C> = (0..n * n).map(|k| C(b[k] - if k / n == k % n { mu } else { 0.0 }, 0.0)).collect();
    let d = crate::decompose::svd(n, n, &z)?;
    Some((0..n).map(|i| d.v[i * n + n - 1].0).collect())
}

/// くり返し $c_0=g,\ c_{m+1}=g+\lambda Bc_m$ の係数（`steps` 回まで。あふれたら止める）
pub fn iterates(n: usize, b: &[f64], g: &[f64], lambda: f64, steps: usize) -> Vec<Vec<f64>> {
    let mut out = vec![g.to_vec()];
    for _ in 0..steps {
        let c = &out[out.len() - 1];
        let next: Vec<f64> = (0..n).map(|i| g[i] + lambda * (0..n).map(|j| b[i * n + j] * c[j]).sum::<f64>()).collect();
        if next.iter().any(|v| !v.is_finite() || v.abs() > 1e200) {
            break;
        }
        out.push(next);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;

    fn least(x: &[f64], y: &[f64], out: &mut [f64]) {
        out.iter_mut().zip(x.iter().zip(y)).for_each(|(o, (x, y))| *o = x.min(*y));
    }

    fn whole(degree: usize) -> Basis {
        Basis { breaks: vec![0.0, 1.0], degree }
    }

    #[test]
    fn gauss_points_integrate_polynomials() {
        for n in [1, 2, 5, 16, 33] {
            let r = gauss(n);
            assert!(r.windows(2).all(|w| w[0].0 < w[1].0));
            // ∫ t^(2n−2) = 2/(2n−1)
            let got: f64 = r.iter().map(|(t, w)| w * t.powi(2 * n as i32 - 2)).sum();
            assert!((got - 2.0 / (2 * n - 1) as f64).abs() < 1e-13, "{n}: {got}");
        }
    }

    /// $u=1+\int_0^1\min(x,y)u(y)dy$ は $u''=-u,\ u(0)=1,\ u'(1)=0$: $\cos x+\tan1\sin x$
    #[test]
    fn the_smaller_of_two_against_its_differential_equation() {
        let k = Kernel { value: &least, cuts: &|x| vec![x], grade: 0 };
        let g = |_: &[f64], out: &mut [f64]| out.fill(1.0);
        let b = whole(16);
        let u = solve(&k, &g, 1.0, &b).unwrap();
        for x in [0.0f64, 0.3, 0.77, 1.0] {
            let want = x.cos() + 1f64.tan() * x.sin();
            assert!((b.value(&u.c, x) - want).abs() < 1e-12, "{x}");
        }
        assert!(residual(&k, &g, 1.0, &b, &u.c, &probes(&b)) < 1e-12);
        // 折れ目で切らないと、残差は小さくならない（切る意味の確かめ）
        let blind = Kernel { value: &least, cuts: &|_| Vec::new(), grade: 0 };
        assert!(residual(&blind, &g, 1.0, &b, &u.c, &probes(&b)) > 1e-6);
        // 冪の係数に直しても同じ
        let p = &b.powers(&u.c)[0];
        let x = 0.3f64;
        let v = p.iter().rev().fold(0.0, |s, c| s * (2.0 * x - 1.0) + c);
        assert!((v - x.cos() - 1f64.tan() * x.sin()).abs() < 1e-12);
    }

    /// 固有値は 1/((r−1/2)²π²)、固有関数は √2 sin((r−1/2)πx)
    #[test]
    fn singular_values_of_the_smaller_of_two() {
        let k = Kernel { value: &least, cuts: &|x| vec![x], grade: 0 };
        let b = whole(24);
        let m = matrix(&k, &b);
        let d = singular(&b, &m).unwrap();
        let e = eigenvalues(24, &m).unwrap();
        for r in 0..8 {
            let w = (r as f64 + 0.5) * PI;
            assert!((d.s[r] - 1.0 / (w * w)).abs() < 1e-10, "{r}: {}", d.s[r]);
            assert!((e[r].0 - 1.0 / (w * w)).abs() < 1e-10 && e[r].1.abs() < 1e-12);
            // 24 個の多項式で表せる細かさの関数だけ
            for x in [0.2, 0.9].into_iter().filter(|_| r < 6) {
                let want = 2f64.sqrt() * (w * x).sin();
                assert!((b.value(&d.u[r], x) - want).abs() < 1e-6 && (b.value(&d.v[r], x) - want).abs() < 1e-6, "{r}, {x}");
            }
        }
    }

    /// 左右で違う核 x·y²: 特異値は ‖x‖‖y²‖ = 1/√15 の 1 つだけ、固有値は ∫x³ = 1/4
    #[test]
    fn a_kernel_that_is_not_symmetric() {
        let value = |x: &[f64], y: &[f64], out: &mut [f64]| out.iter_mut().enumerate().for_each(|(i, o)| *o = x[i] * y[i] * y[i]);
        let k = Kernel { value: &value, cuts: &|_| Vec::new(), grade: 0 };
        let b = whole(6);
        let m = matrix(&k, &b);
        let d = singular(&b, &m).unwrap();
        assert!((d.s[0] - 1.0 / 15f64.sqrt()).abs() < 1e-14 && d.s[1] < 1e-14);
        let e = eigenvalues(6, &m).unwrap();
        assert!((e[0].0 - 0.25).abs() < 1e-13);
        let v = eigenvector(6, &m, 0.25).unwrap();
        // 固有関数は x の倍
        assert!((b.value(&v, 0.8) / b.value(&v, 0.4) - 2.0).abs() < 1e-10);
    }

    /// 小区間を分けても同じ。折れた g は、折れ目を小区間の端にすれば正しい
    #[test]
    fn a_bent_right_side() {
        let k = Kernel { value: &|_, _, out| out.fill(1.0), cuts: &|_| Vec::new(), grade: 0 };
        let g = |x: &[f64], out: &mut [f64]| out.iter_mut().zip(x).for_each(|(o, x)| *o = (x - 0.25).abs());
        let b = Basis { breaks: vec![0.0, 0.25, 1.0], degree: 4 };
        let u = solve(&k, &g, 0.5, &b).unwrap();
        // ∫g = 1/32 + 9/32 = 5/16、∫u = 5/16 ÷ (1 − 1/2) = 5/8
        for x in [0.1f64, 0.25, 0.6] {
            assert!((b.value(&u.c, x) - (x - 0.25).abs() - 5.0 / 16.0).abs() < 1e-14);
        }
    }

    /// 対角で限りなく大きくなる核: ∫₀¹ln|x−y|dy = x ln x + (1−x)ln(1−x) − 1
    #[test]
    fn a_kernel_that_grows_on_the_diagonal() {
        let value = |x: &[f64], y: &[f64], out: &mut [f64]| out.iter_mut().enumerate().for_each(|(i, o)| *o = (x[i] - y[i]).abs().ln());
        let one = |_: &[f64], out: &mut [f64]| out.fill(1.0);
        let b = Basis { breaks: graded(&[0.0, 1.0], 6), degree: 8 };
        let k = Kernel { value: &value, cuts: &|x| vec![x], grade: 24 };
        let c = b.project(&one);
        for x in [0.02f64, 0.3, 0.71] {
            let got: f64 = rows(&k, &b, &[x], 14).iter().zip(&c).map(|(t, c)| t * c).sum();
            assert!((got - x * x.ln() - (1.0 - x) * (1.0 - x).ln() + 1.0).abs() < 1e-11, "{x}: {got}");
        }
    }

    /// 折れ目が丸めで 2 つに分かれて見つかっても、対角の無限大に当たらない
    #[test]
    fn cuts_that_split_by_rounding() {
        let value = |x: &[f64], y: &[f64], out: &mut [f64]| out.iter_mut().enumerate().for_each(|(i, o)| *o = (x[i] - y[i]).abs().ln());
        let one = |_: &[f64], out: &mut [f64]| out.fill(1.0);
        for (grade, breaks) in [(0, vec![0.0, 1.0]), (30, graded(&[0.0, 1.0], 6))] {
            let k = Kernel { value: &value, cuts: &|x| vec![x, x * (1.0 + 2.3e-16), x + 1e-15], grade };
            let u = solve(&k, &one, 1.0, &Basis { breaks, degree: 8 }).unwrap();
            assert!(u.growth < 10.0);
        }
    }

    /// λ = 2 のとき K = 1 のくり返しは 2 倍ずつ離れるが、解は 1/(1 − 2) = −1
    #[test]
    fn iterations_leave_although_a_solution_exists() {
        let k = Kernel { value: &|_, _, out| out.fill(1.0), cuts: &|_| Vec::new(), grade: 0 };
        let g = |_: &[f64], out: &mut [f64]| out.fill(1.0);
        let b = whole(3);
        let u = solve(&k, &g, 2.0, &b).unwrap();
        assert!((b.value(&u.c, 0.4) + 1.0).abs() < 1e-13);
        let steps = iterates(3, &matrix(&k, &b), &b.project(&g), 2.0, 5);
        assert!((b.value(&steps[5], 0.4) - 63.0).abs() < 1e-10);
    }
}
