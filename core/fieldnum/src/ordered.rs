//! 順番のある指数の、次数ごとの項 $D_0=I$、$D_n(t)=\int_a^tA(s)D_{n-1}(s)\,ds$
//! （$D_2=\int_a^t\!\int_a^sA(s)A(r)\,dr\,ds$。後の時刻が左）と、行列のべき $\lambda^nK^n$ の部分和。
//!
//! 項は $D_n'=A\,D_{n-1}$ をまとめて解いたもの: 区間ごとに 4 点のガウスの点で積み、分け方を 2 倍にした値との差で確かめる
//! （差は [`Terms::gap`]。見積もりで、証明のある上限ではない）。行列は行の順の実数、$m\times m$。

/// 行列の積
pub fn times(m: usize, a: &[f64], b: &[f64]) -> Vec<f64> {
    let w = b.len() / m;
    let mut out = vec![0.0; m * w];
    for i in 0..m {
        for k in 0..m {
            let x = a[i * m + k];
            if x != 0.0 {
                for j in 0..w {
                    out[i * w + j] += x * b[k * w + j];
                }
            }
        }
    }
    out
}

pub fn identity(m: usize) -> Vec<f64> {
    (0..m * m).map(|k| f64::from(u8::from(k / m == k % m))).collect()
}

fn largest(a: &[f64]) -> f64 {
    a.iter().fold(0.0, |s, v| s.max(v.abs()))
}

/// 時刻ごとの、0 次から `most` 次までの項
#[derive(Debug, Clone)]
pub struct Terms {
    /// `at[時刻][次数]`
    pub at: Vec<Vec<Vec<f64>>>,
    /// 分け方を半分にした値との、いちばん大きい差
    pub gap: f64,
}

/// ガウスの 4 点（区間 [0, 1]）と、点 c_i までの積分の係数・全体の重み
struct Rule {
    c: [f64; 4],
    b: [f64; 4],
    a: [[f64; 4]; 4],
}

fn rule() -> Rule {
    let inner = (3.0f64 / 7.0 - 2.0 / 7.0 * (6.0f64 / 5.0).sqrt()).sqrt();
    let outer = (3.0f64 / 7.0 + 2.0 / 7.0 * (6.0f64 / 5.0).sqrt()).sqrt();
    let c = [0.5 - outer / 2.0, 0.5 - inner / 2.0, 0.5 + inner / 2.0, 0.5 + outer / 2.0];
    let integral = |j: usize, u: f64| {
        let (mut p, mut down) = (vec![1.0], 1.0);
        for (k, x) in c.iter().enumerate().filter(|(k, _)| *k != j) {
            let mut q = vec![0.0; p.len() + 1];
            for (i, v) in p.iter().enumerate() {
                q[i + 1] += v;
                q[i] -= v * x;
            }
            p = q;
            down *= c[j] - c[k];
        }
        p.iter().enumerate().map(|(i, v)| v * u.powi(i as i32 + 1) / (i + 1) as f64).sum::<f64>() / down
    };
    Rule { c, b: std::array::from_fn(|j| integral(j, 1.0)), a: std::array::from_fn(|i| std::array::from_fn(|j| integral(j, c[i]))) }
}

/// `times_at` を 1 区間 `cuts` 個に分けて積む。値の決まらない点があれば、その点
fn run(m: usize, field: &dyn Fn(f64) -> Option<Vec<f64>>, times_at: &[f64], most: usize, cuts: usize) -> Result<Vec<Vec<Vec<f64>>>, f64> {
    let r = rule();
    let mut now: Vec<Vec<f64>> = (0..=most).map(|n| if n == 0 { identity(m) } else { vec![0.0; m * m] }).collect();
    let mut out = vec![now.clone()];
    for w in times_at.windows(2) {
        let h = (w[1] - w[0]) / cuts as f64;
        for k in 0..cuts {
            let s = w[0] + h * k as f64;
            let a = r.c.iter().map(|c| field(s + c * h).ok_or(s + c * h)).collect::<Result<Vec<_>, _>>()?;
            // 段の点での前の次数の値から、A·D_{n−1} を積む
            let mut stage: Vec<Vec<f64>> = vec![now[0].clone(); 4];
            for n in 1..=most {
                let slope: Vec<Vec<f64>> = (0..4).map(|i| times(m, &a[i], &stage[i])).collect();
                stage = (0..4).map(|i| (0..m * m).map(|e| now[n][e] + h * (0..4).map(|j| r.a[i][j] * slope[j][e]).sum::<f64>()).collect()).collect();
                (0..m * m).for_each(|e| now[n][e] += h * (0..4).map(|j| r.b[j] * slope[j][e]).sum::<f64>());
            }
        }
        out.push(now.clone());
    }
    Ok(out)
}

/// 初めの時刻から、`times_at` の時刻ごとの項。値の決まらない点があれば、その点
pub fn terms(m: usize, field: &dyn Fn(f64) -> Option<Vec<f64>>, times_at: &[f64], most: usize) -> Result<Terms, f64> {
    let mut cuts = 1;
    let mut last = run(m, field, times_at, most, cuts)?;
    loop {
        cuts *= 2;
        let next = run(m, field, times_at, most, cuts)?;
        let size = next.iter().flatten().fold(1.0f64, |s, d| s.max(largest(d)));
        let gap = next.iter().flatten().zip(last.iter().flatten()).flat_map(|(p, q)| p.iter().zip(q).map(|(x, y)| (x - y).abs())).fold(0.0, f64::max);
        // 8 次の方法なので、2 倍にすると差は 1/256 ほどになる
        if gap <= 1e-13 * size || cuts * times_at.len() >= 1 << 13 {
            return Ok(Terms { at: next, gap });
        }
        last = next;
    }
}

/// $e^{M}$（縮めてからべき級数、2 乗をくり返す）
pub fn exponential(m: usize, a: &[f64]) -> Vec<f64> {
    let size = (0..m).map(|i| (0..m).map(|j| a[i * m + j].abs()).sum::<f64>()).fold(0.0, f64::max);
    let halves = if size > 0.25 { (size / 0.25).log2().ceil() as i32 } else { 0 };
    let small: Vec<f64> = a.iter().map(|v| v / 2f64.powi(halves)).collect();
    let (mut sum, mut term) = (identity(m), identity(m));
    for k in 1..=14 {
        term = times(m, &term, &small).iter().map(|v| v / k as f64).collect();
        sum.iter_mut().zip(&term).for_each(|(s, t)| *s += t);
    }
    (0..halves).fold(sum, |s, _| times(m, &s, &s))
}

/// 行列のべき $A^0,\dots,A^{most}$
pub fn powers(m: usize, a: &[f64], most: usize) -> Vec<Vec<f64>> {
    let mut out = vec![identity(m)];
    for _ in 0..most {
        out.push(times(m, out.last().expect("初めは I"), a));
    }
    out
}

/// 逆行列（行を選ぶ掃き出し）。丸めの範囲で逆が無ければ `None`
pub fn inverse(m: usize, a: &[f64]) -> Option<Vec<f64>> {
    let (mut a, mut b) = (a.to_vec(), identity(m));
    let size = largest(&a);
    for k in 0..m {
        let p = (k..m).max_by(|i, j| a[i * m + k].abs().total_cmp(&a[j * m + k].abs()))?;
        if a[p * m + k].abs() <= 1e-14 * size {
            return None;
        }
        for j in 0..m {
            a.swap(p * m + j, k * m + j);
            b.swap(p * m + j, k * m + j);
        }
        let d = 1.0 / a[k * m + k];
        for j in 0..m {
            a[k * m + j] *= d;
            b[k * m + j] *= d;
        }
        for i in (0..m).filter(|i| *i != k) {
            let f = a[i * m + k];
            for j in 0..m {
                a[i * m + j] -= f * a[k * m + j];
                b[i * m + j] -= f * b[k * m + j];
            }
        }
    }
    Some(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: &[f64], b: &[f64], tol: f64) {
        assert!(a.iter().zip(b).all(|(x, y)| (x - y).abs() < tol), "{a:?} {b:?}");
    }

    #[test]
    fn constant_matrices_give_the_exponential() {
        let a = vec![0.0, -1.0, 1.0, 0.0];
        let t = terms(2, &|_| Some(a.clone()), &[0.0, 0.5, 1.0], 6).unwrap();
        // D_n = tⁿAⁿ/n!
        near(&t.at[2][2], &[-0.5, 0.0, 0.0, -0.5], 1e-14);
        near(&t.at[1][3], &[0.0, 1.0 / 48.0, -1.0 / 48.0, 0.0], 1e-14);
        near(&exponential(2, &a), &[1f64.cos(), -1f64.sin(), 1f64.sin(), 1f64.cos()], 1e-14);
    }

    #[test]
    fn the_later_time_is_on_the_left() {
        // A(s) = P + sQ、P = (0 1;0 0)、Q = (0 0;1 0): D_2 = ∫₀¹∫₀ˢ (P+sQ)(P+rQ) dr ds。PQ の係数 ∫∫ r = 1/6、QP は ∫∫ s = 1/3
        let t = terms(2, &|s| Some(vec![0.0, 1.0, s, 0.0]), &[0.0, 1.0], 3).unwrap();
        near(&t.at[1][1], &[0.0, 1.0, 0.5, 0.0], 1e-14);
        near(&t.at[1][2], &[1.0 / 6.0, 0.0, 0.0, 1.0 / 3.0], 1e-14);
        assert!(t.gap < 1e-13);
    }

    #[test]
    fn a_sum_that_does_not_converge_still_has_an_inverse() {
        // K = (0 1; 1/2 0)、λ = 2: λK の固有値は ±√2。I − 2K の逆行列は (−1 −2; −1 −1)
        let a = [0.0, 2.0, 1.0, 0.0];
        let left: Vec<f64> = identity(2).iter().zip(&a).map(|(i, k)| i - k).collect();
        near(&inverse(2, &left).unwrap(), &[-1.0, -2.0, -1.0, -1.0], 1e-15);
        assert_eq!(powers(2, &a, 4)[4], vec![4.0, 0.0, 0.0, 4.0]);
        assert_eq!(inverse(2, &[1.0, 2.0, 2.0, 4.0]), None);
    }

    #[test]
    fn a_point_without_a_value_is_reported() {
        assert!(terms(1, &|s| (s < 0.5).then(|| vec![1.0]), &[0.0, 1.0], 2).is_err());
    }
}
