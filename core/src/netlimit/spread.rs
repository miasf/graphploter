//! 計算の芯（文書 28 の 2.4）: $\delta = 2^{-k}$ ごとの $E$ の広がり $[\min, \max]$ と、1 点に縮むか・縮まないか・発散するかの判定。
//!
//! $X$ が何か（点・数列の番号・分割）は、ここでは知らない。[`Nearby`] を 1 つ作れば、同じ判定・同じパネルになる（RL6 の分割も）。
//! 上端の列の極限が上極限、下端の列の極限が下極限で、2 つが同じ有限の値なら収束。標本は有限個なので、判定はどれも**数値判定**

/// $\delta = 2^{-k}$ の段の数の既定
pub const STEPS: usize = 40;

/// 広がりの端 1 つ
#[derive(Clone, Debug)]
pub struct End {
    /// $E$ の値（あふれれば ±∞）
    pub e: f64,
    /// $E$ の丸め誤差の見積もり
    pub noise: f64,
    /// その値を取った $X$（点の成分・番号）
    pub at: Vec<f64>,
}

/// 1 段の広がり: $2^{-k-1} \lesssim |q - q_0| < 2^{-k}$ の $X$ の上の $E$ の最小と最大
#[derive(Clone, Debug)]
pub struct Shell {
    pub k: usize,
    pub lo: End,
    pub hi: End,
}

/// $k$ 段目の $\delta$
pub fn delta(k: usize) -> f64 {
    (-(k as f64)).exp2()
}

/// 近くの $X$ の作り方（差し替え口）。`shell(k)` は $k$ 段目の広がり。使える $X$ が無い段（丸めに埋もれる・数列の項が無い）は `None`
pub trait Nearby {
    fn shell(&mut self, k: usize) -> Result<Option<Shell>, String>;
}

/// 判定
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Verdict {
    /// 1 点に縮む
    Value(f64),
    /// どの近づき方でも限りなく大きい（小さい）
    Infinite(f64),
    /// 縮まない: 下極限と上極限（±∞ も）
    Differ(f64, f64),
    /// 数値では決められない
    Unknown,
}

/// 遠い段から順の並びを、$\delta_k$ より近い所**全部**の広がり（$|q - q_0| < \delta_k$）にする
pub fn cumulative(shells: &[Shell]) -> Vec<(f64, f64)> {
    let mut out = vec![(f64::INFINITY, f64::NEG_INFINITY); shells.len()];
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for (s, o) in shells.iter().zip(&mut out).rev() {
        lo = lo.min(s.lo.e);
        hi = hi.max(s.hi.e);
        *o = (lo, hi);
    }
    out
}

/// 端の列が $+\infty$ に行くか: 後ろの 2/3 で増え続け、増え方が衰えない（$\ln$ の速さまで。$\ln\ln$ や収束する列は増え方が衰える）
fn grows(v: &[f64]) -> bool {
    let n = v.len();
    if v[n - 1] == f64::INFINITY {
        // あふれた: 前の有限の値も増えている
        let end = v.iter().position(|x| *x == f64::INFINITY).unwrap_or(n);
        let before = &v[end.saturating_sub(4)..end];
        return v[end..].iter().all(|x| *x == f64::INFINITY) && before.windows(2).all(|w| w[1] > w[0]);
    }
    let (a, b) = (n / 3, n - n / 3);
    if v[a..].iter().any(|x| !x.is_finite()) || v[a..].windows(2).any(|w| w[1] <= w[0]) {
        return false;
    }
    let speed = |i: usize, j: usize| (v[j] - v[i]) / (j - i) as f64;
    v[n - 1] > 0.0 && speed(b, n - 1) >= 0.7 * speed(a, b) && v[n - 1] - v[a] > 0.2 * v[a].abs().max(v[n - 1])
}

/// 縮まないか・縮むか・発散するか。`hint` は、決まった道の上の外挿の値（あれば、広がりに合うことを確かめて値に使う）
pub fn judge(shells: &[Shell], hint: Option<f64>) -> Verdict {
    let n = shells.len();
    if n < 6 {
        return Verdict::Unknown;
    }
    let hi: Vec<f64> = shells.iter().map(|s| s.hi.e).collect();
    let lo: Vec<f64> = shells.iter().map(|s| s.lo.e).collect();
    let negative = |v: &[f64]| v.iter().map(|x| -x).collect::<Vec<f64>>();
    if grows(&lo) {
        return Verdict::Infinite(f64::INFINITY);
    }
    if grows(&negative(&hi)) {
        return Verdict::Infinite(f64::NEG_INFINITY);
    }
    let (a, b) = (n / 3, n - n / 3);
    let up = hi[b..].iter().all(|x| *x == f64::INFINITY) || grows(&hi);
    let down = lo[b..].iter().all(|x| *x == f64::NEG_INFINITY) || grows(&negative(&lo));
    // 近づいていると言うための縮み方: 段の 1/3 の間に δ^(1/4) ほど（1/ln は 1/2・1/4 ほどにしかならない）
    let pace = (-0.5 * (n - b) as f64).exp2().clamp(0.11, 0.2);
    let noise = shells[b..].iter().map(|s| s.hi.noise.max(s.lo.noise)).filter(|v| v.is_finite()).fold(0.0, f64::max);
    let width = |i: usize| hi[i] - lo[i];
    let most = |r: std::ops::Range<usize>, f: &dyn Fn(usize) -> f64| r.map(f).fold(0.0, f64::max);
    // 縮まない: 幅が終わりまで同じか増える（ゆっくり縮む 1/ln の幅は、この間に 1 % よりずっと縮む）
    let floor = (b..n).map(width).fold(f64::INFINITY, f64::min);
    let steady = floor >= 0.99 * most(a..b, &width).min(width(b)) && floor > 50.0 * noise && floor > 0.0;
    if up || down || steady {
        let end = |v: &[f64], go: bool, inf: f64, pick: fn(f64, f64) -> f64| if go { inf } else { v[b..].iter().copied().fold(-inf, pick) };
        // 発散しない端は、落ち着いていること
        let settled = |v: &[f64]| {
            let spread = |s: &[f64]| s.iter().copied().fold(f64::NEG_INFINITY, f64::max) - s.iter().copied().fold(f64::INFINITY, f64::min);
            let size = v[b..].iter().fold(0.0, |m: f64, x| m.max(x.abs()));
            let last = spread(&v[b..]);
            last <= 1e-6 * size || last <= pace * spread(&v[a..b]) || last <= 0.01 * floor
        };
        let ok = (up || settled(&hi)) && (down || settled(&lo));
        return if ok { Verdict::Differ(end(&lo, down, f64::NEG_INFINITY, f64::min), end(&hi, up, f64::INFINITY, f64::max)) } else { Verdict::Unknown };
    }
    if hi[a..].iter().chain(&lo[a..]).any(|x| !x.is_finite()) {
        return Verdict::Unknown;
    }
    // 縮む: 値からの離れ方が、段を追って縮む
    let last = n - 1;
    let centre = 0.5 * (hi[last] + lo[last]);
    let scale = most(0..n, &|i| hi[i].abs().max(lo[i].abs()));
    let room = 4.0 * width(last) + 100.0 * noise + 1e-3 * most(a..b, &width) + 1e-12 * scale;
    let v = hint.filter(|v| (v - centre).abs() <= room).unwrap_or(centre);
    let off = |i: usize| (hi[i] - v).abs().max((lo[i] - v).abs());
    let (middle, end) = (most(a..b, &off), most(b..n, &off));
    // 1/ln の離れ方は、a 段目から終わりまでに 1/3 ほどにしかならない。べきの δ^(1/6) なら 1/20 になる
    let floor = 100.0 * noise + 1e-13 * scale;
    let small = off(last) <= floor + 0.05 * off(a);
    // 外挿の値が別にあれば、少しゆっくりでもよい（値を終わりの段から決めたなら、終わりに近づいて見えるのは当たり前）
    let enough = if hint == Some(v) { 0.6 } else { pace };
    let shrinking = end <= enough * middle || end <= floor;
    if small && shrinking { Verdict::Value(v) } else { Verdict::Unknown }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 段ごとの下端・上端から判定
    fn of(lo: impl Fn(f64) -> f64, hi: impl Fn(f64) -> f64) -> Verdict {
        let end = |e: f64| End { e, noise: 1e-16 * e.abs(), at: vec![] };
        judge(&(1..=STEPS).map(|k| Shell { k, lo: end(lo(delta(k))), hi: end(hi(delta(k))) }).collect::<Vec<_>>(), None)
    }

    #[test]
    fn closing_bands() {
        assert!(matches!(of(|d| 2.0 - d.sqrt(), |d| 2.0 + d), Verdict::Value(v) if (v - 2.0).abs() < 1e-5));
        assert_eq!(of(|_| 3.0, |_| 3.0), Verdict::Value(3.0));
        assert!(matches!(of(|d| -d.powf(0.25), |d| d.powf(0.25)), Verdict::Value(v) if v.abs() < 1e-3));
    }

    #[test]
    fn bands_that_stay_open() {
        assert_eq!(of(|_| -0.5, |_| 0.5), Verdict::Differ(-0.5, 0.5));
        assert_eq!(of(|_| 0.0, |d| 1.0 / d), Verdict::Differ(0.0, f64::INFINITY));
        assert!(matches!(of(|d| d, |d| 1.0 + d.sqrt()), Verdict::Differ(l, h) if l < 1e-3 && (h - 1.0).abs() < 1e-3));
    }

    #[test]
    fn slow_bands_are_not_decided() {
        // 1/ln は 40 段では 0 とも 0 でないとも言えない。ln ln も発散と言わない
        assert_eq!(of(|_| 0.0, |d| 1.0 / (1.0 / d).ln()), Verdict::Unknown);
        assert_eq!(of(|d| (1.0 + (1.0 / d).ln()).ln(), |d| (1.0 + (1.0 / d).ln()).ln() + 0.1), Verdict::Unknown);
    }

    #[test]
    fn diverging_bands() {
        assert_eq!(of(|d| 1.0 / d, |d| 2.0 / d), Verdict::Infinite(f64::INFINITY));
        assert_eq!(of(|d| 2.0 * d.ln(), |d| d.ln()), Verdict::Infinite(f64::NEG_INFINITY));
        assert_eq!(of(|d| (1.0 / d).exp(), |d| (2.0 / d).exp()), Verdict::Infinite(f64::INFINITY));
    }

    #[test]
    fn a_drop_close_to_the_target_wins() {
        let f = |d: f64| (1e6 * d).tanh();
        assert!(matches!(of(|d| f(d / 2.0), |d| f(2.0 * d)), Verdict::Value(v) if v.abs() < 1e-5));
    }

    #[test]
    fn cumulative_takes_everything_closer() {
        let end = |e: f64| End { e, noise: 0.0, at: vec![] };
        let s: Vec<Shell> = [(0.0, 1.0), (-2.0, 0.5), (0.1, 3.0)].iter().enumerate().map(|(k, (l, h))| Shell { k: k + 1, lo: end(*l), hi: end(*h) }).collect();
        assert_eq!(cumulative(&s), [(-2.0, 3.0), (-2.0, 3.0), (0.1, 3.0)]);
    }
}
