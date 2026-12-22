//! 最小二乗（文書 25 の FV2）: 1 次の当てはめ（列の選びつきのハウスホルダー変換）と、1 次でない当てはめ（減衰つきのガウス・ニュートン）。
//!
//! 計画行列 $A$（行 = 点、列 = 決める数）は**列ごとの並び**で受ける。条件数を 2 乗しないように、正規方程式 $A^\top A$ は作らない

/// 1 次の最小二乗 $\min |A c - y|$ の答え
#[derive(Debug, Clone, PartialEq)]
pub enum Solved {
    /// 1 通りに決まった
    One(Vec<f64>),
    /// 1 通りに決まらない（行が足りないか、列どうしが比例・組み合わせで同じ）。独立な列の数
    Many(usize),
}

/// 行列の階数を決めるときの、いちばん大きい対角に対する小ささ
const RANK: f64 = 1e-14;

/// 列 `cols`（どれも長さは `y` と同じ）の 1 次の最小二乗。列は大きさを 1 にそろえてから解くので、桁の違う列が混じってもよい
pub fn linear(cols: &[Vec<f64>], y: &[f64]) -> Solved {
    let (n, p) = (y.len(), cols.len());
    let norm = |v: &[f64]| {
        let top = v.iter().fold(0.0f64, |m, x| m.max(x.abs()));
        if top == 0.0 { 0.0 } else { top * v.iter().map(|x| (x / top) * (x / top)).sum::<f64>().sqrt() }
    };
    let scale: Vec<f64> = cols.iter().map(|c| norm(c)).collect();
    let mut a: Vec<Vec<f64>> = cols.iter().zip(&scale).map(|(c, s)| c.iter().map(|v| if *s > 0.0 { v / s } else { 0.0 }).collect()).collect();
    let mut b = y.to_vec();
    let mut order: Vec<usize> = (0..p).collect();
    let mut diag = Vec::with_capacity(p);
    for k in 0..p {
        if k >= n {
            return Solved::Many(k);
        }
        // 残りの列のうち、残りの長さがいちばん大きいもの
        let lens: Vec<f64> = a[k..].iter().map(|c| norm(&c[k..])).collect();
        let (top, len) = lens.iter().enumerate().fold((0, -1.0), |best, (j, l)| if *l > best.1 { (j, *l) } else { best });
        if len.is_nan() || len <= RANK {
            return Solved::Many(k);
        }
        a.swap(k, k + top);
        order.swap(k, k + top);
        // 鏡映 I − 2vvᵀ/|v|²
        let mut v = a[k][k..].to_vec();
        let alpha = if v[0] > 0.0 { -len } else { len };
        v[0] -= alpha;
        let vv: f64 = v.iter().map(|x| x * x).sum();
        let reflect = |c: &mut [f64]| {
            let d: f64 = 2.0 * v.iter().zip(c.iter()).map(|(x, y)| x * y).sum::<f64>() / vv;
            c.iter_mut().zip(&v).for_each(|(y, x)| *y -= d * x);
        };
        a[k + 1..].iter_mut().for_each(|c| reflect(&mut c[k..]));
        reflect(&mut b[k..]);
        diag.push(alpha);
    }
    let mut c = vec![0.0; p];
    for k in (0..p).rev() {
        let s: f64 = (k + 1..p).map(|j| a[j][k] * c[j]).sum();
        c[k] = (b[k] - s) / diag[k];
    }
    let mut out = vec![0.0; p];
    for (k, j) in order.into_iter().enumerate() {
        out[j] = c[k] / scale[j];
    }
    Solved::One(out)
}

/// ずれの 2 乗の和
pub fn square_sum(r: &[f64]) -> f64 {
    r.iter().map(|v| v * v).sum()
}

/// 当てはめる式: 決める数 `c` での、点ごとのずれ（計算 − 値）と、決める数ごとの微分の列。計算できない点があれば `None`
pub trait Model {
    fn residual(&self, c: &[f64]) -> Option<Vec<f64>>;
    fn slopes(&self, c: &[f64]) -> Option<Vec<Vec<f64>>>;
}

/// 減衰つきのガウス・ニュートン（レーベンバーグ・マルカート）の途中の状態
#[derive(Debug, Clone)]
pub struct Descent {
    pub c: Vec<f64>,
    /// 今のずれの 2 乗の和
    pub cost: f64,
    damping: f64,
    pub steps: usize,
    /// もう動かない（収束したか、進めない）
    pub done: bool,
}

impl Descent {
    /// 初めの値から始める（計算できない点があれば `None`）
    pub fn new(model: &dyn Model, c: Vec<f64>) -> Option<Descent> {
        let cost = square_sum(&model.residual(&c)?);
        cost.is_finite().then_some(Descent { c, cost, damping: 1e-3, steps: 0, done: false })
    }

    /// 1 歩進める。減衰は列の大きさに比例させる（決める数の単位を変えても同じ歩み）
    pub fn step(&mut self, model: &dyn Model) {
        self.steps += 1;
        let (Some(r), Some(j)) = (model.residual(&self.c), model.slopes(&self.c)) else {
            self.done = true;
            return;
        };
        let (n, p) = (r.len(), self.c.len());
        let sizes: Vec<f64> = j.iter().map(|col| square_sum(col).sqrt()).collect();
        let target: Vec<f64> = r.iter().map(|v| -v).chain(std::iter::repeat_n(0.0, p)).collect();
        let largest = sizes.iter().fold(0.0f64, |m, v| m.max(*v));
        if largest == 0.0 || !largest.is_finite() {
            self.done = true;
            return;
        }
        loop {
            // 減衰の行 √λ·|列| を下に足した 1 次の最小二乗
            let cols: Vec<Vec<f64>> = j
                .iter()
                .enumerate()
                .map(|(k, col)| {
                    let mut c = col.clone();
                    c.resize(n + p, 0.0);
                    c[n + k] = self.damping.sqrt() * if sizes[k] > 0.0 { sizes[k] } else { largest };
                    c
                })
                .collect();
            let Solved::One(d) = linear(&cols, &target) else {
                self.done = true;
                return;
            };
            let next: Vec<f64> = self.c.iter().zip(&d).map(|(a, b)| a + b).collect();
            // 丸めの大きさまで動かなくなった
            let still = self.c.iter().zip(&d).all(|(a, b)| b.abs() <= 4.0 * f64::EPSILON * a.abs().max(f64::MIN_POSITIVE));
            let cost = model.residual(&next).map_or(f64::INFINITY, |r| square_sum(&r));
            if cost < self.cost {
                // 減り方が丸めの大きさなら終わり
                self.done = still || self.cost - cost <= 1e-15 * self.cost;
                (self.c, self.cost) = (next, cost);
                self.damping = (self.damping * 0.1).max(1e-300);
                return;
            }
            if still || self.damping > 1e12 {
                self.done = true;
                return;
            }
            self.damping = (self.damping * 10.0).max(1e-12);
        }
    }
}

/// 偏らずに散らばる数の並び（ハルトン列）の `k` 番目の、`base` 進の成分。$[0, 1)$
pub fn halton(mut k: u64, base: u64) -> f64 {
    let (mut f, mut out) = (1.0, 0.0);
    while k > 0 {
        f /= base as f64;
        out += f * (k % base) as f64;
        k /= base;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(s: Solved) -> Vec<f64> {
        match s {
            Solved::One(c) => c,
            Solved::Many(k) => panic!("1 通りに決まらない（{k}）"),
        }
    }

    #[test]
    fn a_line_through_points_is_exact() {
        let xs = [0.0, 1.0, 2.0, 3.0, 4.0];
        let c = one(linear(&[xs.to_vec(), vec![1.0; 5]], &xs.map(|x| 2.0 * x + 1.0)));
        assert!((c[0] - 2.0).abs() < 1e-14 && (c[1] - 1.0).abs() < 1e-14, "{c:?}");
    }

    /// (0,1),(1,2),(3,2),(4,5): 平均は x = 2・y = 2.5、傾き = Σ(x−2)(y−2.5)/Σ(x−2)² = (3 + 0.5 − 0.5 + 5)/(4 + 1 + 1 + 4) = 0.8、切片 0.9
    #[test]
    fn a_line_near_points_matches_the_hand_calculation() {
        let c = one(linear(&[vec![0.0, 1.0, 3.0, 4.0], vec![1.0; 4]], &[1.0, 2.0, 2.0, 5.0]));
        assert!((c[0] - 0.8).abs() < 1e-14 && (c[1] - 0.9).abs() < 1e-14, "{c:?}");
    }

    #[test]
    fn columns_of_very_different_size_are_fine() {
        // 年 2000〜2020 の 2 次式（正規方程式だと条件数が 10^20 を超える）
        let xs: Vec<f64> = (0..21).map(|k| 2000.0 + k as f64).collect();
        let y: Vec<f64> = xs.iter().map(|x| 3.0 * x - 5.0).collect();
        let c = one(linear(&[xs.iter().map(|x| 1e9 * x).collect(), vec![1e-9; 21]], &y));
        assert!((c[0] * 1e9 - 3.0).abs() < 1e-10 && (c[1] * 1e-9 + 5.0).abs() < 1e-6, "{c:?}");
    }

    #[test]
    fn what_is_not_decided_is_told() {
        // 同じ列 2 つ・点が 1 つ・同じ x だけの点
        assert_eq!(linear(&[vec![1.0; 4], vec![2.0; 4]], &[1.0, 2.0, 3.0, 4.0]), Solved::Many(1));
        assert_eq!(linear(&[vec![1.0], vec![2.0]], &[1.0]), Solved::Many(1));
        assert_eq!(linear(&[vec![3.0, 3.0], vec![1.0, 1.0]], &[1.0, 2.0]), Solved::Many(1));
        assert_eq!(linear(&[vec![0.0, 0.0]], &[1.0, 2.0]), Solved::Many(0));
    }

    struct Growth {
        x: Vec<f64>,
        y: Vec<f64>,
    }

    impl Model for Growth {
        fn residual(&self, c: &[f64]) -> Option<Vec<f64>> {
            let r: Vec<f64> = self.x.iter().zip(&self.y).map(|(x, y)| c[0] * (c[1] * x).exp() + c[2] - y).collect();
            r.iter().all(|v| v.is_finite()).then_some(r)
        }
        fn slopes(&self, c: &[f64]) -> Option<Vec<Vec<f64>>> {
            let e: Vec<f64> = self.x.iter().map(|x| (c[1] * x).exp()).collect();
            Some(vec![e.clone(), self.x.iter().zip(&e).map(|(x, e)| c[0] * x * e).collect(), vec![1.0; e.len()]])
        }
    }

    #[test]
    fn growth_is_found_from_a_poor_start() {
        let x: Vec<f64> = (0..20).map(|k| 0.25 * k as f64).collect();
        let y = x.iter().map(|x| 3.0 * (-0.7 * x).exp() + 1.5).collect();
        let m = Growth { x, y };
        let mut d = Descent::new(&m, vec![1.0, -0.1, 0.0]).unwrap();
        while !d.done && d.steps < 200 {
            d.step(&m);
        }
        assert!(d.done && (d.c[0] - 3.0).abs() < 1e-9 && (d.c[1] + 0.7).abs() < 1e-9 && (d.c[2] - 1.5).abs() < 1e-9, "{d:?}");
    }

    #[test]
    fn halton_spreads() {
        assert_eq!([1, 2, 3, 4].map(|k| halton(k, 2)), [0.5, 0.25, 0.75, 0.125]);
        assert!((halton(5, 3) - 7.0 / 9.0).abs() < 1e-15);
    }
}
