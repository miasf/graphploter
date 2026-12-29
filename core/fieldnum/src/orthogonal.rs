//! 確率の重みについての直交多項式: 3 項の漸化式 $p_{k+1}(x)=(x-a_k)p_k(x)-b_kp_{k-1}(x)$（先頭の係数は 1）と、ガウスの公式の点と重さ。
//!
//! $h_k=E[p_k(X)^2]=b_1b_2\cdots b_k$。漸化式の係数があれば、値 $m$ 個の分布でも同じ形で書ける（$b_m=0$ で終わる）

/// 漸化式の係数。`a[k]` は $a_0,a_1,\dots$、`b[k]` は $b_0=1,b_1,\dots$（同じ長さ）
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Recurrence {
    pub a: Vec<f64>,
    pub b: Vec<f64>,
}

impl Recurrence {
    /// 使える係数の数（$p_0,\dots,p_{len-1}$ の大きさが 0 でない）
    pub fn len(&self) -> usize {
        self.a.len()
    }

    pub fn is_empty(&self) -> bool {
        self.a.is_empty()
    }

    /// $h_k=E[p_k^2]$
    pub fn size(&self, k: usize) -> f64 {
        self.b[1..=k].iter().product()
    }

    /// $p_0,\dots,p_n$ の、低い次数からの係数
    pub fn coefficients(&self, n: usize) -> Vec<Vec<f64>> {
        let mut out: Vec<Vec<f64>> = vec![vec![1.0]];
        for k in 0..n {
            let mut next = vec![0.0; k + 2];
            for (j, c) in out[k].iter().enumerate() {
                next[j + 1] += c;
                next[j] -= self.a[k] * c;
            }
            if k > 0 {
                out[k - 1].iter().enumerate().for_each(|(j, c)| next[j] -= self.b[k] * c);
            }
            out.push(next);
        }
        out
    }

    /// $p_0(x),\dots,p_n(x)$
    pub fn values(&self, n: usize, x: f64) -> Vec<f64> {
        let mut out = vec![1.0];
        for k in 0..n {
            let before = if k > 0 { self.b[k] * out[k - 1] } else { 0.0 };
            out.push((x - self.a[k]) * out[k] - before);
        }
        out
    }

    /// ガウスの公式の点と重さ（`m` 点。$2m-1$ 次まで正確。係数が足りなければ、ある数まで）。点は対称な 3 重対角行列の固有値
    pub fn gauss(&self, m: usize) -> Vec<(f64, f64)> {
        let m = m.min(self.len());
        let mut d = self.a[..m].to_vec();
        // e[i] は i 行と i + 1 行の間
        let mut e: Vec<f64> = (1..m).map(|k| self.b[k].max(0.0).sqrt()).chain([0.0]).collect();
        let mut z: Vec<f64> = (0..m).map(|k| if k == 0 { 1.0 } else { 0.0 }).collect();
        tridiagonal(&mut d, &mut e, &mut z);
        let mut out: Vec<(f64, f64)> = d.into_iter().zip(z).map(|(x, v)| (x, v * v)).collect();
        out.sort_by(|p, q| p.0.total_cmp(&q.0));
        out
    }
}

/// 対称な 3 重対角行列の固有値を `d` に、固有ベクトルの初めの成分を `z` に（シフトつきの QL 法）
fn tridiagonal(d: &mut [f64], e: &mut [f64], z: &mut [f64]) {
    let n = d.len();
    for l in 0..n {
        for _ in 0..200 {
            let m = (l..n.saturating_sub(1)).find(|&m| e[m].abs() <= f64::EPSILON * (d[m].abs() + d[m + 1].abs())).unwrap_or(n - 1);
            if m == l {
                break;
            }
            let mut g = (d[l + 1] - d[l]) / (2.0 * e[l]);
            let mut r = g.hypot(1.0);
            g = d[m] - d[l] + e[l] / (g + r.copysign(g));
            let (mut s, mut c, mut p) = (1.0, 1.0, 0.0);
            let mut stopped = false;
            for i in (l..m).rev() {
                let f = s * e[i];
                let b = c * e[i];
                r = f.hypot(g);
                e[i + 1] = r;
                if r == 0.0 {
                    d[i + 1] -= p;
                    e[m] = 0.0;
                    stopped = true;
                    break;
                }
                s = f / r;
                c = g / r;
                g = d[i + 1] - p;
                r = (d[i] - g) * s + 2.0 * c * b;
                p = s * r;
                d[i + 1] = g + p;
                g = c * r - b;
                let f = z[i + 1];
                z[i + 1] = s * z[i] + c * f;
                z[i] = c * z[i] - s * f;
            }
            if stopped {
                continue;
            }
            d[l] -= p;
            e[l] = g;
            e[m] = 0.0;
        }
    }
}

/// 平均 0・分散 1 の正規分布（エルミート多項式 $He_k$）
pub fn hermite(n: usize) -> Recurrence {
    Recurrence { a: vec![0.0; n], b: (0..n).map(|k| if k == 0 { 1.0 } else { k as f64 }).collect() }
}

/// $[-1,1]$ の一様分布（ルジャンドル多項式の、先頭の係数を 1 にしたもの）
pub fn legendre(n: usize) -> Recurrence {
    let b = |k: usize| if k == 0 { 1.0 } else { (k * k) as f64 / (4 * k * k - 1) as f64 };
    Recurrence { a: vec![0.0; n], b: (0..n).map(b).collect() }
}

/// ガンマ分布（形 `shape`・尺度 1。`shape` = 1 は指数分布で、ラゲール多項式）
pub fn laguerre(shape: f64, n: usize) -> Recurrence {
    let k = |k: usize| k as f64;
    Recurrence { a: (0..n).map(|j| 2.0 * k(j) + shape).collect(), b: (0..n).map(|j| if j == 0 { 1.0 } else { k(j) * (k(j) + shape - 1.0) }).collect() }
}

/// ポアソン分布（シャリエ多項式）
pub fn charlier(rate: f64, n: usize) -> Recurrence {
    Recurrence { a: (0..n).map(|j| j as f64 + rate).collect(), b: (0..n).map(|j| if j == 0 { 1.0 } else { j as f64 * rate }).collect() }
}

/// 有限個の値と確率の分布。係数の数は、値の数か `n` まで（スティルチェスの手順）
pub fn discrete(atoms: &[(f64, f64)], n: usize) -> Recurrence {
    let mut out = Recurrence::default();
    let (mut before, mut now) = (vec![0.0; atoms.len()], vec![1.0; atoms.len()]);
    let mut last = 1.0;
    let mut different: Vec<f64> = atoms.iter().filter(|a| a.1 > 0.0).map(|a| a.0).collect();
    different.sort_by(f64::total_cmp);
    different.dedup();
    for k in 0..n.min(different.len()) {
        let size: f64 = atoms.iter().zip(&now).map(|(a, p)| a.1 * p * p).sum();
        let a: f64 = atoms.iter().zip(&now).map(|(a, p)| a.1 * a.0 * p * p).sum::<f64>() / size;
        let b = if k == 0 { 1.0 } else { size / last };
        out.a.push(a);
        out.b.push(b);
        let next = atoms.iter().zip(&now).zip(&before).map(|((x, p), q)| (x.0 - a) * p - if k == 0 { 0.0 } else { b * q }).collect();
        before = std::mem::replace(&mut now, next);
        last = size;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn polynomials_have_the_known_coefficients() {
        // He₃ = x³ − 3x、P₃/先頭 = x³ − 3x/5
        assert_eq!(hermite(4).coefficients(3)[3], [0.0, -3.0, 0.0, 1.0]);
        let p = &legendre(4).coefficients(3)[3];
        assert!((p[1] + 0.6).abs() < 1e-15 && p[3] == 1.0);
        // L₂ × 2 = x² − 4x + 2
        assert_eq!(laguerre(1.0, 3).coefficients(2)[2], [2.0, -4.0, 1.0]);
        assert_eq!(hermite(5).size(4), 24.0);
    }

    #[test]
    fn gauss_rules_are_exact_for_polynomials() {
        let moment = |r: &Recurrence, k: i32| r.gauss(6).iter().map(|(x, w)| w * x.powi(k)).sum::<f64>();
        assert!((moment(&hermite(6), 10) - 945.0).abs() < 1e-9);
        assert!((moment(&legendre(6), 10) - 1.0 / 11.0).abs() < 1e-14);
        assert!((moment(&laguerre(1.0, 6), 6) - 720.0).abs() < 1e-8);
        // ポアソン(2): E[X³] = λ³ + 3λ² + λ = 22
        assert!((moment(&charlier(2.0, 6), 3) - 22.0).abs() < 1e-10);
    }

    #[test]
    fn finite_values_end_the_list() {
        // 確率 1/2 ずつの ±1: p₀ = 1、p₁ = x だけ
        let r = discrete(&[(-1.0, 0.5), (1.0, 0.5)], 10);
        assert_eq!((r.len(), r.a[0], r.b[1]), (2, 0.0, 1.0));
        let g = r.gauss(10);
        assert!(g.len() == 2 && (g[0].0 + 1.0).abs() < 1e-14 && (g[0].1 - 0.5).abs() < 1e-14);
        // さいころの目の 5 次までと、値の全部が点になる
        let die: Vec<(f64, f64)> = (1..=6).map(|k| (f64::from(k), 1.0 / 6.0)).collect();
        let g = discrete(&die, 20).gauss(20);
        assert!(g.len() == 6 && g.iter().zip(&die).all(|(p, q)| (p.0 - q.0).abs() < 1e-10 && (p.1 - q.1).abs() < 1e-10));
    }
}
