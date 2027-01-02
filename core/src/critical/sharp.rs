//! 陽関数 $y=f(x)$ の注目する点のうち、微分の零点（[`super::find`]）では決まらないもの。
//!
//! - 尖った極値（$|x|$・$\max(x,1-x)$・三角波・場合分けの継ぎ目）: 標本の山・谷を 3 分割で詰め、両側から値が続いていれば極値
//! - 停留点に見える跳びの端（$x^2+\lfloor x\rfloor$ の 0）: すぐ隣に、もっと大きい（小さい）値がある
//! - 標本の 1 区間の中で 2 回 0 を通る所（$(x-1)(x-1.001)$）: 区間の中の極値と両端で、符号が変わる

/// 山・谷の候補がこれより多い曲線は、細かい振動か丸めの揺れなので、印を足さない
const MOST: usize = 60;

pub(super) struct Curve<'a> {
    pub f: &'a dyn Fn(f64) -> f64,
    pub xs: &'a [f64],
    pub ys: &'a [f64],
    /// 縦の表示範囲の幅
    pub height: f64,
}

impl Curve<'_> {
    fn width(&self) -> f64 {
        self.xs[self.xs.len() - 1] - self.xs[0]
    }

    /// x のすぐ隣に、もっと大きい（`max` が偽なら小さい）値が無いか。値の無い側は見ない
    pub fn peak(&self, x: f64, v: f64, max: bool) -> bool {
        let s = if max { 1.0 } else { -1.0 };
        let h = 1e-7 * self.width();
        // なめらかな極値の、位置の誤差の分だけ許す
        let slack = 1e-9 * (self.height + v.abs());
        [x - h, x + h].into_iter().all(|x| { let y = (self.f)(x); !(s * (y - v) > slack) })
    }

    /// 尖った極値（位置・値・極大か）。`known` は、もう見つけた停留点の位置
    pub fn corners(&self, known: &[f64]) -> Vec<(f64, f64, bool)> {
        let (xs, ys, m) = (self.xs, self.ys, self.xs.len() - 1);
        let least = 1e-9 * self.height;
        let mut list: Vec<(usize, usize, bool)> = Vec::new();
        for max in [true, false] {
            let s = if max { 1.0 } else { -1.0 };
            for i in 1..m {
                // 山の上の 2 点がちょうど同じ高さのこともある（頂点が 2 点の真ん中）
                let end = if ys[i] == ys[i + 1] && i + 2 <= m { i + 2 } else { i + 1 };
                let (a, b, c) = (s * ys[i - 1], s * ys[i], s * ys[end]);
                if b - a > least && b - c > least && !known.iter().any(|x| *x >= xs[i - 1] && *x <= xs[end]) {
                    list.push((i - 1, end, max));
                }
            }
        }
        if list.len() > MOST {
            return Vec::new();
        }
        list.into_iter().filter_map(|(a, b, max)| self.climb(xs[a], xs[b], (ys[a], ys[b]), max)).collect()
    }

    fn climb(&self, mut p: f64, mut q: f64, ends: (f64, f64), max: bool) -> Option<(f64, f64, bool)> {
        let s = if max { 1.0 } else { -1.0 };
        let at = |x: f64| s * (self.f)(x);
        for _ in 0..90 {
            let (u, v) = (p + 0.4 * (q - p), p + 0.6 * (q - p));
            let (fu, fv) = (at(u), at(v));
            if !(fu.is_finite() && fv.is_finite()) {
                return None;
            }
            if fu > fv { q = v } else { p = u }
        }
        let (mut x, mut v) = (0.5 * (p + q), at(0.5 * (p + q)));
        // きりの良い所がすぐそばにあれば、そこ。そこに値が無いなら、抜けた点で、極値ではない（sin x / x の 0）
        let unit = 10f64.powf((1e-7 * self.width()).log10().ceil());
        let near = (x / unit).round() * unit;
        if (near - x).abs() <= 1e-8 * self.width() {
            let w = at(near);
            if !w.is_finite() {
                return None;
            }
            if w >= v - 1e-14 * v.abs() {
                (x, v) = (near, w);
            }
        }
        // 両側から値が続いているか（跳びの端は、抜けた上限のことがある）
        let rise = (v - s * ends.0).min(v - s * ends.1);
        let h = 1e-9 * self.width();
        let joined = [x - h, x + h].into_iter().all(|x| { let y = at(x); y.is_finite() && (v - y).abs() <= 1e-2 * rise && y <= v + 1e-12 * v.abs() });
        (v.is_finite() && rise > 0.0 && joined).then_some((x, s * v, max))
    }

    /// 標本の区間の両端と、中の極値との間で符号が変わる所の組
    pub fn hidden_pairs(&self, peaks: &[(f64, f64)]) -> Vec<(f64, f64, f64, f64)> {
        let (xs, ys) = (self.xs, self.ys);
        let mut out = Vec::new();
        for &(x, v) in peaks {
            let i = xs.partition_point(|t| *t <= x);
            if v == 0.0 || i == 0 || i >= xs.len() {
                continue;
            }
            for k in [i - 1, i] {
                if ys[k].is_finite() && ys[k] != 0.0 && ys[k].signum() != v.signum() {
                    out.push(if k < i { (xs[k], ys[k], x, v) } else { (x, v, xs[k], ys[k]) });
                }
            }
        }
        out
    }
}
