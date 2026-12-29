//! 点電荷の集まりを、中心から遠くで見た展開（単極・双極・四重極・…）。
//!
//! 中心から見た電荷の位置を $p_k$、大きさ $r_k=|p_k|$、見る点を $x$、$r=|x|$、間の角を $\gamma_k$ とすると、$r>\max_kr_k$ で
//!
//! | 1 つの電荷の値 | $n$ 次の項 |
//! |---|---|
//! | $\frac1{\lvert x-p_k\rvert}$（[`Kernel::Inverse`]） | $\frac{1}{r^{n+1}}\sum_kq_kr_k^n\,P_n(\cos\gamma_k)$ |
//! | $-\ln\lvert x-p_k\rvert$（[`Kernel::Log`]。平面だけ） | $n=0$ は $-Q\ln r$、$n\ge1$ は $\frac1{n\,r^n}\sum_kq_kr_k^n\cos n\gamma_k$ |
//!
//! 有限個の項の和は、原点のほかのどこでも計算できる。無限級数として元の値に近づくのは $r>\max_kr_k$（電荷の半径の外）だけ。
//! 外での残りは [`Charges::rest`] で上から押さえられる（格子で見た最大ではなく、証明のある上限）。

/// 1 つの電荷の作る値
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kernel {
    /// $1/|x-p|$
    Inverse,
    /// $-\ln|x-p|$
    Log,
}

/// 点電荷の集まり（位置は中心から）
#[derive(Debug, Clone, PartialEq)]
pub struct Charges {
    pub kernel: Kernel,
    /// 大きさと位置
    pub list: Vec<(f64, [f64; 3])>,
}

fn dot(a: &[f64; 3], b: &[f64; 3]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

impl Charges {
    /// 展開の中心を `c` に移したもの
    pub fn seen_from(&self, c: [f64; 3]) -> Charges {
        Charges { kernel: self.kernel, list: self.list.iter().map(|(q, p)| (*q, [p[0] - c[0], p[1] - c[1], p[2] - c[2]])).collect() }
    }

    /// 電荷のある半径 $\max_kr_k$（大きさ 0 の電荷は数えない）
    pub fn radius(&self) -> f64 {
        self.list.iter().filter(|(q, _)| *q != 0.0).map(|(_, p)| dot(p, p).sqrt()).fold(0.0, f64::max)
    }

    /// 元の値（電荷の上では ±∞ か NaN）
    pub fn value(&self, x: [f64; 3]) -> f64 {
        self.list
            .iter()
            .filter(|(q, _)| *q != 0.0)
            .map(|(q, p)| {
                let d = [x[0] - p[0], x[1] - p[1], x[2] - p[2]];
                let far = d[0].hypot(d[1]).hypot(d[2]);
                match self.kernel {
                    Kernel::Inverse => q / far,
                    Kernel::Log => -q * far.ln(),
                }
            })
            .sum()
    }

    /// 0 次から `most` 次までの項の値（中心では、決まらないので NaN か ±∞）
    pub fn terms(&self, x: [f64; 3], most: usize) -> Vec<f64> {
        let r = x[0].hypot(x[1]).hypot(x[2]);
        let mut out = vec![0.0; most + 1];
        for (q, p) in self.list.iter().filter(|(q, _)| *q != 0.0) {
            let own = p[0].hypot(p[1]).hypot(p[2]);
            // 割合 r_k/r と、角の余弦（中心にある電荷は 0 次だけ）
            let (rate, c) = (own / r, if own > 0.0 { (dot(p, &x) / own / r).clamp(-1.0, 1.0) } else { 0.0 });
            match self.kernel {
                Kernel::Inverse => {
                    // (n+1)P_{n+1} = (2n+1)cP_n − nP_{n−1}
                    let (mut before, mut now, mut power) = (0.0, 1.0, q / r);
                    for (n, o) in out.iter_mut().enumerate() {
                        *o += power * now;
                        let next = ((2 * n + 1) as f64 * c * now - n as f64 * before) / (n + 1) as f64;
                        (before, now) = (now, next);
                        power *= rate;
                    }
                }
                Kernel::Log => {
                    // cos nγ も、同じ形の漸化式で
                    let (mut before, mut now, mut power) = (c, 1.0, *q);
                    for (n, o) in out.iter_mut().enumerate() {
                        *o += if n == 0 { -q * r.ln() } else { power * now / n as f64 };
                        (before, now) = (now, 2.0 * c * now - before);
                        power *= rate;
                    }
                }
            }
        }
        out
    }

    /// 中心から $r$ 以上離れたすべての点での、`most` 次までの和と元の値の差の上限。電荷の半径の外でなければ `None`
    pub fn rest(&self, r: f64, most: usize) -> Option<f64> {
        if r.partial_cmp(&self.radius()) != Some(std::cmp::Ordering::Greater) {
            return None;
        }
        Some(
            self.list
                .iter()
                .map(|(q, p)| {
                    let rate = dot(p, p).sqrt() / r;
                    let tail = rate.powi(most as i32 + 1) / (1.0 - rate);
                    q.abs() * tail * if self.kernel == Kernel::Inverse { 1.0 / r } else { 1.0 / (most + 1) as f64 }
                })
                .sum(),
        )
    }

    /// 単極 $Q=\sum q_k$
    pub fn total(&self) -> f64 {
        self.list.iter().map(|c| c.0).sum()
    }

    /// 双極 $\sum q_kp_k$
    pub fn dipole(&self) -> [f64; 3] {
        std::array::from_fn(|i| self.list.iter().map(|(q, p)| q * p[i]).sum())
    }

    /// 四重極 $\sum q_k(3p_ip_j-|p|^2\delta_{ij})$（空間の $1/r$ のもの）
    pub fn quadrupole(&self) -> [[f64; 3]; 3] {
        std::array::from_fn(|i| std::array::from_fn(|j| self.list.iter().map(|(q, p)| q * (3.0 * p[i] * p[j] - if i == j { dot(p, p) } else { 0.0 })).sum()))
    }

    /// 打ち消して 0 になる次数でない、いちばん低い次数（`most` まで。遠くではこの次数の項がいちばん大きい）
    pub fn leading(&self, most: usize) -> Option<usize> {
        let a = self.radius();
        if a == 0.0 {
            return (self.total() != 0.0).then_some(0);
        }
        // 電荷の半径の 2 倍の球（平面なら円）の上の、ばらばらの向きで見る
        let size: f64 = self.list.iter().map(|c| c.0.abs()).sum();
        let flat = self.kernel == Kernel::Log;
        let spots: Vec<[f64; 3]> = (0..41)
            .map(|k| {
                let turn = 2.399_963_229_728_653 * k as f64 + 0.3;
                let up = if flat { 0.0 } else { 1.0 - (2 * k + 1) as f64 / 41.0 };
                let side = (1.0f64 - up * up).sqrt();
                [2.0 * a * side * turn.cos(), 2.0 * a * side * turn.sin(), 2.0 * a * up]
            })
            .collect();
        let all: Vec<Vec<f64>> = spots.iter().map(|x| self.terms(*x, most)).collect();
        (0..=most).find(|&n| {
            let scale = size * 0.5f64.powi(n as i32) / if flat { 1.0 } else { 2.0 * a };
            if n == 0 { self.total().abs() > 1e-13 * size } else { all.iter().any(|t| t[n].abs() > 1e-12 * scale) }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pair(q: f64, kernel: Kernel) -> Charges {
        Charges { kernel, list: vec![(1.0, [0.5, 0.0, 0.0]), (q, [-0.5, 0.0, 0.0])] }
    }

    #[test]
    fn known_terms() {
        // x 軸の上 r = 2: 1/(2−1/2) + 1/(2+1/2) = 16/15。項は 1, 0, 2·(1/4)/8 = 1/16, 0, 2·(1/16)/32
        let same = pair(1.0, Kernel::Inverse);
        assert!((same.value([2.0, 0.0, 0.0]) - 16.0 / 15.0).abs() < 1e-15);
        let t = same.terms([2.0, 0.0, 0.0], 4);
        for (a, b) in t.iter().zip([1.0, 0.0, 1.0 / 16.0, 0.0, 1.0 / 256.0]) {
            assert!((a - b).abs() < 1e-15, "{t:?}");
        }
        // 符号が逆なら、単極が消えて双極 p·x/r³ から
        let opposite = pair(-1.0, Kernel::Inverse);
        let t = opposite.terms([0.0, 3.0, 4.0], 3);
        assert!(t.iter().all(|v| v.abs() < 1e-15));
        let t = opposite.terms([3.0, 4.0, 0.0], 2);
        assert!(t[0] == 0.0 && (t[1] - 3.0 / 125.0).abs() < 1e-15 && t[2].abs() < 1e-15, "{t:?}");
        assert_eq!((same.leading(5), opposite.leading(5)), (Some(0), Some(1)));
        assert_eq!((same.total(), opposite.dipole()), (2.0, [1.0, 0.0, 0.0]));
        assert_eq!(same.quadrupole()[0][0], 1.0);
    }

    #[test]
    fn quadrupole_term_is_the_tensor() {
        // ½ x·Q·x / r⁵ と、ルジャンドルの項が同じ
        let c = Charges { kernel: Kernel::Inverse, list: vec![(2.0, [0.3, -0.2, 0.1]), (-1.5, [0.0, 0.4, -0.3]), (0.7, [-0.5, 0.1, 0.2])] };
        let (x, q) = ([1.1, -0.7, 0.4], c.quadrupole());
        let r = dot(&x, &x).sqrt();
        let form: f64 = (0..3).flat_map(|i| (0..3).map(move |j| (i, j))).map(|(i, j)| q[i][j] * x[i] * x[j]).sum();
        assert!((c.terms(x, 2)[2] - form / 2.0 / r.powi(5)).abs() < 1e-14);
    }

    #[test]
    fn outside_the_sums_approach_and_stay_under_the_bound() {
        for kernel in [Kernel::Inverse, Kernel::Log] {
            let c = Charges { kernel, list: vec![(1.0, [0.5, 0.0, 0.0]), (-2.0, [-0.3, 0.6, 0.0]), (1.5, [0.1, -0.4, 0.0])] };
            let a = c.radius();
            for most in 0..30 {
                for k in 0..24 {
                    let (turn, r) = (k as f64 * 0.7, a * (1.05 + 0.1 * k as f64));
                    let x = [r * turn.cos(), r * turn.sin(), 0.0];
                    let gap = (c.terms(x, most).iter().sum::<f64>() - c.value(x)).abs();
                    assert!(gap <= c.rest(r, most).unwrap() + 1e-13, "{kernel:?} {most} {gap}");
                }
            }
            assert_eq!(c.rest(a, 3), None);
        }
    }

    #[test]
    fn inside_the_sums_leave() {
        let c = pair(1.0, Kernel::Inverse);
        let x = [0.2, 0.1, 0.0];
        let gap = |n: usize| (c.terms(x, n).iter().sum::<f64>() - c.value(x)).abs();
        assert!(gap(20) > 100.0 * gap(4), "{} {}", gap(4), gap(20));
    }

    #[test]
    fn centre_matters_only_for_the_dipole_when_charged() {
        let c = pair(1.0, Kernel::Inverse);
        // 中心を (1/2, 0, 0) へ移すと、双極 = 0 − Q·c
        assert_eq!(c.seen_from([0.5, 0.0, 0.0]).dipole(), [-1.0, 0.0, 0.0]);
        // 合わせて 0 の電荷では、双極は中心によらない
        let d = pair(-1.0, Kernel::Inverse);
        assert_eq!(d.seen_from([3.0, -2.0, 1.0]).dipole(), d.dipole());
    }
}
