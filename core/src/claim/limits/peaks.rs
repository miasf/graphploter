//! 一様収束の $\sup_x\lvert f_n(x)-f(x)\rvert$ を、番号ごとに細かく追う（誤った真偽の直し 1 の A2）。
//!
//! 山が $x=\frac1n$ のように動く列（$\frac{nx}{1+n^2x^2}$・$n^2xe^{-nx}$）は、等分した点だけでは、$n$ が大きいと山が点の間に入って
//! 0 に近づくように見える。それで、
//!
//! - 範囲の両端・等分点と、小さい番号で追った山の行き先のまわりに、$2^{-k}$ ずつ近づく点を置く
//! - いちばん高い点のまわりを、せばめながら調べ直す
//!
//! それでも点の見本なので、0 に近づくことの証明ではない

/// 等分した点の数
const GRID: usize = 401;
/// 山の行き先の候補にする等分（範囲の 1/12 ごと）
const PARTS: usize = 12;
/// 近づく点の段（$2^{-52}$ まで）
const DEPTH: i32 = 52;
/// 調べ直す山の数・せばめる回数・1 回の点の数
const TOPS: usize = 3;
const ROUNDS: usize = 6;
const FINE: usize = 17;
/// 山を追う番号（2 のべき）
const TRACK: std::ops::RangeInclusive<i32> = 2..=6;

pub(super) struct Peaks {
    /// 小さい順の点
    xs: Vec<f64>,
}

type Gap<'a> = &'a dyn Fn(f64, &[f64]) -> Vec<f64>;

impl Peaks {
    pub(super) fn new(a: f64, b: f64, gap: Gap) -> Peaks {
        let grid: Vec<f64> = (0..GRID).map(|k| a + (b - a) * k as f64 / (GRID - 1) as f64).collect();
        let first = Peaks { xs: grid.clone() };
        // 山の場所が p + c/n と動くなら、番号を 2 倍にした山からの外挿 2p′ − p が行き先
        let path: Vec<f64> = TRACK.map(|k| first.top(2f64.powi(k), gap).0).collect();
        let ends = path.windows(2).map(|w| 2.0 * w[1] - w[0]).chain(path.last().copied());
        let mut centers: Vec<f64> = (0..=PARTS).map(|k| a + (b - a) * k as f64 / PARTS as f64).chain((1..10).map(|k| a + (b - a) * f64::from(k) / 10.0)).collect();
        centers.extend(ends);
        let mut xs = grid;
        for c in centers {
            xs.push(c);
            for k in 2..=DEPTH {
                let d = (b - a) * 2f64.powi(-k);
                xs.extend([c - d, c + d]);
            }
        }
        xs.retain(|x| (a..=b).contains(x));
        xs.sort_by(f64::total_cmp);
        xs.dedup();
        Peaks { xs }
    }

    /// 番号 n での最大
    pub(super) fn sup(&self, n: f64, gap: Gap) -> f64 {
        self.top(n, gap).1
    }

    /// いちばん高い所と、その高さ（数にならない点があれば ∞）
    fn top(&self, n: f64, gap: Gap) -> (f64, f64) {
        let ys = gap(n, &self.xs);
        if let Some(k) = ys.iter().position(|y| y.is_nan()) {
            return (self.xs[k], f64::INFINITY);
        }
        let at = |k: usize| (self.xs[k], ys[k]);
        let mut best = (0..ys.len()).map(at).fold((self.xs[0], 0.0), |m, p| if p.1 > m.1 { p } else { m });
        let last = ys.len() - 1;
        // 両隣より低くない点を、高い順に
        let mut tops: Vec<usize> = (0..=last).filter(|&k| ys[k] > 0.0 && ys[k].is_finite() && (k == 0 || ys[k - 1] <= ys[k]) && (k == last || ys[k + 1] < ys[k])).collect();
        tops.sort_by(|&i, &j| ys[j].total_cmp(&ys[i]));
        for k in tops.into_iter().take(TOPS) {
            let (mut lo, mut hi) = (self.xs[k.saturating_sub(1)], self.xs[(k + 1).min(last)]);
            for _ in 0..ROUNDS {
                let xs: Vec<f64> = (0..FINE).map(|j| lo + (hi - lo) * j as f64 / (FINE - 1) as f64).collect();
                let ys = gap(n, &xs);
                let Some(j) = (0..FINE).filter(|&j| ys[j].is_finite()).max_by(|&i, &j| ys[i].total_cmp(&ys[j])) else { break };
                if ys[j] > best.1 {
                    best = (xs[j], ys[j]);
                }
                (lo, hi) = (xs[j.saturating_sub(1)], xs[(j + 1).min(FINE - 1)]);
            }
        }
        best
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 山が動いても、最大が手計算の値になる（$n=2^{20}$・$2^{40}$）
    #[test]
    fn a_moving_peak_is_followed() {
        let e = std::f64::consts::E;
        let cases: Vec<(&str, Box<dyn Fn(f64, f64) -> f64>, f64)> = vec![
            ("nx/(1+n²x²)", Box::new(|n, x| n * x / (1.0 + n * n * x * x)), 0.5),
            ("nx e^(−nx)", Box::new(|n, x| n * x * (-n * x).exp()), 1.0 / e),
            ("xⁿ(1−xⁿ)", Box::new(|n, x| x.powf(n) * (1.0 - x.powf(n))), 0.25),
            ("真ん中へ動く山", Box::new(|n, x| n * (x - 0.5).abs() * (-n * (x - 0.5).abs()).exp()), 1.0 / e),
            ("1/3 へ動く山", Box::new(|n, x| 1.0 / (1.0 + (n * (x - 1.0 / 3.0) - 1.0).powi(2))), 1.0),
        ];
        for (name, f, want) in &cases {
            let gap = |n: f64, xs: &[f64]| xs.iter().map(|x| f(n, *x).abs()).collect::<Vec<f64>>();
            let p = Peaks::new(0.0, 1.0, &gap);
            for k in [3, 10, 20, 40] {
                let got = p.sup(2f64.powi(k), &gap);
                assert!((got - want).abs() < 0.02, "{name} n = 2^{k}: {got}、正しくは {want}");
            }
        }
    }
}
