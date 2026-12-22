//! 点を通る曲線の係数（文書 25 の FV2）: 3 次スプラインの区間ごとの係数と、全部の点を通る多項式の重み。
//!
//! 横の座標 `x` は小さい順で、同じ値が無いこと（並べ替えと調べは呼ぶ側）

/// 自然な 3 次スプラインの、区間ごとの係数。`k` 番目の区間 $[x_k, x_{k+1}]$ で
/// $y_k + b_k s + c_k s^2 + d_k s^3$（$s = x - x_k$）。両端の 2 階の微分は 0。点が 2 つなら直線。
/// 答えは $[b_k, c_k, d_k]$ の並び（区間の数 = 点の数 − 1）
pub fn natural(x: &[f64], y: &[f64]) -> Vec<[f64; 3]> {
    let n = x.len();
    if n < 2 {
        return Vec::new();
    }
    let h: Vec<f64> = x.windows(2).map(|w| w[1] - w[0]).collect();
    let slope: Vec<f64> = y.windows(2).zip(&h).map(|(w, h)| (w[1] - w[0]) / h).collect();
    // 2 階の微分 M_1, …, M_{n−2} の 3 重対角の方程式 h_{k−1}M_{k−1} + 2(h_{k−1}+h_k)M_k + h_k M_{k+1} = 6(s_k − s_{k−1})
    let mut m = vec![0.0; n];
    let mut up = vec![0.0; n];
    for k in 1..n - 1 {
        let d = 2.0 * (h[k - 1] + h[k]) - h[k - 1] * up[k - 1];
        up[k] = h[k] / d;
        m[k] = (6.0 * (slope[k] - slope[k - 1]) - h[k - 1] * m[k - 1]) / d;
    }
    for k in (1..n - 1).rev() {
        m[k] -= up[k] * m[k + 1];
    }
    (0..n - 1).map(|k| [slope[k] - h[k] * (2.0 * m[k] + m[k + 1]) / 6.0, m[k] / 2.0, (m[k + 1] - m[k]) / (6.0 * h[k])]).collect()
}

/// 全部の点を通る多項式（ラグランジュの形）の重み $w_k = 1/\prod_{j \ne k} r(x_k - x_j)$ を途中まで計算したもの。
/// $r$ は、点の並ぶ区間の長さを 4 にする倍率（積が大きくも小さくもなりにくい長さ）
#[derive(Debug, Clone)]
pub struct Weights {
    pub x: Vec<f64>,
    /// 倍率 $r$（点が 1 つなら 1）
    pub scale: f64,
    pub w: Vec<f64>,
}

impl Weights {
    pub fn new(x: &[f64]) -> Weights {
        let length = x.last().zip(x.first()).map_or(0.0, |(b, a)| b - a);
        Weights { x: x.to_vec(), scale: if length > 0.0 { 4.0 / length } else { 1.0 }, w: Vec::with_capacity(x.len()) }
    }

    pub fn done(&self) -> bool {
        self.w.len() == self.x.len()
    }

    /// 次の点の重み 1 つを計算する（1 つに点の数だけの掛け算）
    pub fn step(&mut self) {
        let k = self.w.len();
        // 途中のあふれを避けて、指数は別に数える
        let (mut m, mut e) = (1.0f64, 0i32);
        for (j, x) in self.x.iter().enumerate() {
            if j != k {
                m *= (self.x[k] - x) * self.scale;
                if !(1e-100..1e100).contains(&m.abs()) && m != 0.0 {
                    let t = m.abs().log2().floor() as i32;
                    m *= 2f64.powi(-t);
                    e += t;
                }
            }
        }
        self.w.push((1.0 / m) * 2f64.powi(-e));
    }

    /// 点 `at` での、値の丸めの誤差の見積もり: $\varepsilon \sum_k |y_k \ell_k|$ に、丸めの重なりの目安 $\sqrt n$ を掛けたもの
    pub fn rounding(&self, y: &[f64], at: f64) -> f64 {
        let n = self.x.len();
        // 前からの積と、後ろからの積
        let mut left = vec![1.0; n + 1];
        for k in 0..n {
            left[k + 1] = left[k] * (at - self.x[k]) * self.scale;
        }
        let (mut right, mut sum) = (1.0, 0.0);
        for k in (0..n).rev() {
            sum += (y[k] * self.w[k] * left[k] * right).abs();
            right *= (at - self.x[k]) * self.scale;
        }
        sum * f64::EPSILON * (n as f64).sqrt()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(x: &[f64], y: &[f64], c: &[[f64; 3]], k: usize, p: f64) -> f64 {
        let s = p - x[k];
        y[k] + s * (c[k][0] + s * (c[k][1] + s * c[k][2]))
    }

    /// (0,0),(1,1),(2,0): 4M₁ = 6(−1 − 1) から M₁ = −3。初めの区間は 3s/2 − s³/2、x = 1/2 で 11/16
    #[test]
    fn three_points_by_hand() {
        let (x, y) = ([0.0, 1.0, 2.0], [0.0, 1.0, 0.0]);
        let c = natural(&x, &y);
        assert_eq!(c[0], [1.5, 0.0, -0.5]);
        assert_eq!(c[1], [0.0, -1.5, 0.5]);
        assert_eq!(at(&x, &y, &c, 0, 0.5), 11.0 / 16.0);
        assert_eq!(at(&x, &y, &c, 1, 1.5), 11.0 / 16.0);
    }

    #[test]
    fn pieces_meet_smoothly_and_the_ends_are_straight() {
        let x = [0.0, 0.3, 1.0, 1.1, 4.0, 6.5];
        let y = [1.0, -2.0, 0.5, 3.0, 3.0, -1.0];
        let c = natural(&x, &y);
        for k in 0..c.len() {
            let h = x[k + 1] - x[k];
            let [b, q, d] = c[k];
            assert!((at(&x, &y, &c, k, x[k + 1]) - y[k + 1]).abs() < 1e-12);
            let (slope, bend) = (b + h * (2.0 * q + 3.0 * h * d), 2.0 * q + 6.0 * h * d);
            let next = c.get(k + 1).map_or([slope, 0.0], |n| [n[0], 2.0 * n[1]]);
            assert!((slope - next[0]).abs() < 1e-11 && (bend - next[1]).abs() < 1e-11, "{k}: {slope} {bend} {next:?}");
        }
        assert_eq!(c[0][1], 0.0);
        assert_eq!(natural(&[1.0, 3.0], &[0.0, 4.0]), [[2.0, 0.0, 0.0]]);
    }

    #[test]
    fn weights_are_the_products() {
        let mut w = Weights::new(&[0.0, 1.0, 3.0, 4.0]);
        while !w.done() {
            w.step();
        }
        assert_eq!(w.scale, 1.0);
        // 1/((-1)(-3)(-4)), 1/((1)(-2)(-3)), …
        for (a, b) in w.w.iter().zip([-1.0 / 12.0, 1.0 / 6.0, -1.0 / 6.0, 1.0 / 12.0]) {
            assert!((a - b).abs() < 1e-16);
        }
        // 点の上では、ほかの項が全部 0
        assert!((w.rounding(&[1.0, 2.0, 2.0, 5.0], 3.0) - 2.0 * 2.0 * f64::EPSILON).abs() < 1e-18);
    }

    #[test]
    fn many_points_do_not_overflow() {
        // チェビシェフ点なら、点が多くても重みはそろった大きさ
        let n = 2000;
        let mut x: Vec<f64> = (0..n).map(|k| ((2 * k + 1) as f64 * std::f64::consts::PI / (2 * n) as f64).cos()).collect();
        x.reverse();
        let mut w = Weights::new(&x);
        while !w.done() {
            w.step();
        }
        assert!(w.w.iter().all(|v| v.is_finite() && *v != 0.0));
    }
}
