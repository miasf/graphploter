//! 分布の見せ方（文書 30 の DF1）の計算の芯: 並べた値の分位・四分位の箱・滑らかな密度・経験分布の段・累積の逆。
//!
//! - `sorted` は、有限の値を小さい順に並べた、空でない列
//! - 累積の逆は、累積と密度を関数でもらう（正規・ガンマ・ベータの累積は、使う側 `core/src/views/spread.rs` が持っている）

use crate::dist::{ln_gamma, Dist};

/// 並べた値の p 分位（0 ≤ p ≤ 1。外なら `NaN`）: 端から端までを n − 1 等分した目盛りに値を置き、間を直線でつなぐ
pub fn quantile(sorted: &[f64], p: f64) -> f64 {
    if !(0.0..=1.0).contains(&p) || sorted.is_empty() {
        return f64::NAN;
    }
    let at = p * (sorted.len() - 1) as f64;
    // p = 0.7・n = 11 の 7 が 6.999… になる丸めを直す
    let at = if (at - at.round()).abs() < 1e-9 { at.round() } else { at };
    let (k, t) = (at.floor() as usize, at.fract());
    if t > 0.0 { sorted[k] + t * (sorted[k + 1] - sorted[k]) } else { sorted[k] }
}

/// 等しい確率の値の分布の p 分位: 累積が p に届く値。ちょうど分かれ目なら、両側の値の真ん中
pub fn level(sorted: &[f64], p: f64) -> f64 {
    if !(0.0..=1.0).contains(&p) || sorted.is_empty() {
        return f64::NAN;
    }
    let n = sorted.len();
    let at = p * n as f64;
    if (at - at.round()).abs() < 1e-9 {
        let k = at.round() as usize;
        return if k == 0 { sorted[0] } else if k == n { sorted[n - 1] } else { 0.5 * sorted[k - 1] + 0.5 * sorted[k] };
    }
    sorted[(at.ceil() as usize).clamp(1, n) - 1]
}

/// 平均と、n で割った分散
pub fn moments(values: &[f64]) -> (f64, f64) {
    let n = values.len() as f64;
    let mean = values.iter().sum::<f64>() / n;
    (mean, values.iter().map(|v| (v - mean) * (v - mean)).sum::<f64>() / n)
}

/// ひげの決まり
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Whisker {
    /// 箱の端から、箱の幅のこの倍までに入る、いちばん遠い値まで
    Fence(f64),
    /// 最小から最大まで
    Ends,
}

/// 箱ひげ図の値
#[derive(Debug, Clone, PartialEq)]
pub struct Boxed {
    pub q1: f64,
    pub median: f64,
    pub q3: f64,
    /// ひげの先
    pub low: f64,
    pub high: f64,
    /// ひげの外の値（小さい順。`sorted` のはじめと終わりから何個か）
    pub below: usize,
    pub above: usize,
}

pub fn boxed(sorted: &[f64], rule: Whisker) -> Boxed {
    let n = sorted.len();
    let (q1, median, q3) = (quantile(sorted, 0.25), quantile(sorted, 0.5), quantile(sorted, 0.75));
    let (below, above) = match rule {
        Whisker::Ends => (0, 0),
        Whisker::Fence(k) => {
            let (lo, hi) = (q1 - k * (q3 - q1), q3 + k * (q3 - q1));
            // 境目ちょうどの値は中（丸めの分だけ広げる）
            let slack = 1e-12 * lo.abs().max(hi.abs());
            (sorted.partition_point(|v| *v < lo - slack), n - sorted.partition_point(|v| *v <= hi + slack))
        }
    };
    // 値が少ないと、中に残る値が箱の内側にしか無いことがある。そのときは、ひげを箱の端で止める
    let (low, high) = (sorted[below.min(n - 1)].min(q1), sorted[n - 1 - above.min(n - 1)].max(q3));
    Boxed { q1, median, q3, low, high, below, above }
}

/// 経験分布の段: (値, その手前までの割合, その値までの割合)
pub fn steps(sorted: &[f64]) -> Vec<(f64, f64, f64)> {
    let n = sorted.len() as f64;
    let mut out: Vec<(f64, f64, f64)> = Vec::new();
    for (k, &v) in sorted.iter().enumerate() {
        let to = (k + 1) as f64 / n;
        match out.last_mut() {
            Some(s) if s.0 == v => s.2 = to,
            _ => out.push((v, k as f64 / n, to)),
        }
    }
    out
}

/// 滑らかにする幅の目安: 0.9·min(標準偏差, 四分位範囲/1.349)·n^(−1/5)。どの値も同じなら 0
pub fn bandwidth(sorted: &[f64]) -> f64 {
    let n = sorted.len() as f64;
    let sd = moments(sorted).1.sqrt();
    let iqr = (quantile(sorted, 0.75) - quantile(sorted, 0.25)) / 1.349;
    let size = if iqr > 0.0 { sd.min(iqr) } else { sd };
    // 平均の丸めだけの散らばりは 0
    if size <= 1e-14 * sorted[0].abs().max(sorted[sorted.len() - 1].abs()) { 0.0 } else { 0.9 * size * n.powf(-0.2) }
}

/// 滑らかな密度: 値ごとに標準偏差 `h` の正規分布の山を置いて、平均したもの
#[derive(Debug, Clone)]
pub struct Smooth {
    /// 山の中心（小さい順）と重さ（合計 1）
    at: Vec<f64>,
    weight: Vec<f64>,
    h: f64,
}

/// これより多ければ、近い値をまとめてから足す
const DIRECT: usize = 4096;
/// 山の裾を見る幅（e^(−8.5²/2) は 10⁻¹⁶ より小さい）
const REACH: f64 = 8.5;

impl Smooth {
    /// `h` は正の数
    pub fn new(sorted: &[f64], h: f64) -> Smooth {
        let one = 1.0 / sorted.len() as f64;
        if sorted.len() <= DIRECT {
            return Smooth { at: sorted.to_vec(), weight: vec![one; sorted.len()], h };
        }
        // 幅 h/64 の中の値を、平均の 1 点にまとめる（平均が合うので、値のずれは 10⁻⁵ 倍ほど）
        let (mut at, mut weight): (Vec<f64>, Vec<f64>) = (Vec::new(), Vec::new());
        let mut from = 0;
        while from < sorted.len() {
            let to = from + sorted[from..].partition_point(|v| *v < sorted[from] + h / 64.0).max(1);
            let part = &sorted[from..to];
            at.push(sorted[from] + part.iter().map(|v| v - sorted[from]).sum::<f64>() / part.len() as f64);
            weight.push(part.len() as f64 * one);
            from = to;
        }
        Smooth { at, weight, h }
    }

    pub fn at(&self, x: f64) -> f64 {
        let from = self.at.partition_point(|v| *v < x - REACH * self.h);
        let sum: f64 = self.at[from..]
            .iter()
            .zip(&self.weight[from..])
            .take_while(|(v, _)| **v <= x + REACH * self.h)
            .map(|(v, w)| {
                let z = (x - v) / self.h;
                w * (-0.5 * z * z).exp()
            })
            .sum();
        sum / (self.h * std::f64::consts::TAU.sqrt())
    }
}

/// 続いた値の累積の逆。`cdf` は増える関数、`pdf` はその微分、(lo, hi) は値の範囲（無限でもよい）、`start` は初めの見当
pub fn invert(cdf: &dyn Fn(f64) -> f64, pdf: &dyn Fn(f64) -> f64, (mut lo, mut hi): (f64, f64), start: f64, p: f64) -> f64 {
    if !(0.0..=1.0).contains(&p) {
        return f64::NAN;
    }
    if p == 0.0 {
        return lo;
    }
    if p == 1.0 {
        return hi;
    }
    // 端が無限なら、答えを挟む有限の端を探す
    let mut step = start.abs().max(1.0);
    while lo == f64::NEG_INFINITY || hi == f64::INFINITY {
        let (a, b) = (start - step, start + step);
        if lo == f64::NEG_INFINITY && cdf(a) < p {
            lo = a;
        }
        if hi == f64::INFINITY && cdf(b) >= p {
            hi = b;
        }
        step *= 2.0;
        if !step.is_finite() {
            return f64::NAN;
        }
    }
    let mut x = if start > lo && start < hi { start } else { 0.5 * lo + 0.5 * hi };
    for _ in 0..400 {
        let miss = cdf(x) - p;
        if miss == 0.0 {
            return x;
        }
        if miss < 0.0 { lo = x } else { hi = x }
        let slope = pdf(x);
        let next = x - miss / slope;
        // ニュートンの 1 歩が区間の外なら半分に（0 のすぐそばの答えは、桁の真ん中で）
        let next = if slope > 0.0 && next > lo && next < hi {
            next
        } else if lo >= 0.0 && hi > 4.0 * lo {
            (lo.max(1e-300) * hi).sqrt()
        } else {
            0.5 * lo + 0.5 * hi
        };
        if (next - x).abs() <= 4e-16 * x.abs() || hi - lo <= 4e-16 * hi.abs() || next <= lo || next >= hi {
            return next.clamp(lo, hi);
        }
        x = next;
    }
    x
}

/// 整数の値の分布の p 分位（`cdf(k)` は k 以下の確率）: 累積が p に届く値。ちょうど分かれ目なら、次の値との真ん中
pub fn invert_whole(cdf: &dyn Fn(f64) -> f64, last: f64, start: f64, p: f64) -> f64 {
    if !(0.0..=1.0).contains(&p) {
        return f64::NAN;
    }
    if p == 1.0 {
        return last;
    }
    let tie = 1e-13;
    // 答えを (lo, hi] に挟む
    let (mut lo, mut hi) = (-1.0, start.floor().clamp(0.0, last));
    let mut step = 1.0;
    while hi < last && cdf(hi) < p - tie {
        lo = hi;
        hi = (hi + step).min(last);
        step *= 2.0;
    }
    while hi - lo > 1.0 {
        let c = ((lo + hi) / 2.0).floor();
        if cdf(c) < p - tie { lo = c } else { hi = c }
    }
    if p > 0.0 && hi < last && (cdf(hi) - p).abs() <= tie { hi + 0.5 } else { hi }
}

/// 正則化した不完全ガンマ関数の、下側 P(a, x)（`upper` なら上側 Q(a, x)）。a が大きくても桁があふれないように、前の因子は対数で計算する
pub fn gamma_share(a: f64, x: f64, upper: bool) -> f64 {
    if x.is_nan() || a.is_nan() || a <= 0.0 {
        return f64::NAN;
    }
    if x <= 0.0 || x == f64::INFINITY {
        return if (x <= 0.0) == upper { 1.0 } else { 0.0 };
    }
    let front = (a * x.ln() - x - ln_gamma(a)).exp();
    let (value, is_upper) = if x < a + 1.0 {
        // 級数 Σ xⁿ/(a(a + 1)…(a + n))。項は初めから減り、√a の何倍かで終わる
        let (mut term, mut sum, mut n) = (1.0 / a, 1.0 / a, a);
        while term > 1e-17 * sum {
            n += 1.0;
            term *= x / n;
            sum += term;
        }
        (front * sum, false)
    } else {
        // 連分数（レンツの方法）
        let mut b = x + 1.0 - a;
        let mut c = 1e300;
        let mut d = 1.0 / b;
        let mut h = d;
        let mut k = 1.0;
        loop {
            let an = -k * (k - a);
            b += 2.0;
            let near = |v: f64| if v.abs() < 1e-300 { 1e-300 } else { v };
            d = 1.0 / near(an * d + b);
            c = near(b + an / c);
            h *= d * c;
            k += 1.0;
            if (d * c - 1.0).abs() < 1e-16 || k > 1e6 {
                break;
            }
        }
        (front * h, true)
    };
    let value = value.clamp(0.0, 1.0);
    if is_upper == upper { value } else { 1.0 - value }
}

impl Dist {
    /// 値の範囲
    pub fn support(&self) -> (f64, f64) {
        match *self {
            Dist::Normal { .. } | Dist::StudentT { .. } | Dist::Cauchy { .. } => (f64::NEG_INFINITY, f64::INFINITY),
            Dist::Uniform { a, b } => (a, b),
            Dist::Exp { .. } | Dist::Gamma { .. } | Dist::FRatio { .. } | Dist::LogNormal { .. } | Dist::Weibull { .. } => (0.0, f64::INFINITY),
            Dist::Beta { .. } => (0.0, 1.0),
            Dist::Binomial { .. } | Dist::Poisson { .. } | Dist::NegBinomial { .. } | Dist::Hypergeometric { .. } => self.whole_range(),
        }
    }

    /// 累積が p になる値（整数の値の分布では、累積が p に届く値）。`cdf` はこの分布の累積
    pub fn quantile(&self, cdf: &dyn Fn(f64) -> f64, p: f64) -> f64 {
        if self.check().is_err() || !(0.0..=1.0).contains(&p) {
            return f64::NAN;
        }
        // 平均の決まらない分布では、中央値の目安から探す
        let (mean, sd) = self.middle();
        match *self {
            Dist::Uniform { a, b } => a + (b - a) * p,
            Dist::Exp { rate } => -(-p).ln_1p() / rate,
            Dist::Normal { .. } if sd == 0.0 => mean,
            // 上の裾は、下の裾を折り返して桁を保つ
            Dist::Normal { .. } if p > 0.5 => 2.0 * mean - self.quantile(cdf, 1.0 - p),
            Dist::Normal { .. } if p == 0.5 => mean,
            Dist::Cauchy { .. } | Dist::StudentT { .. } if p == 0.0 || p == 1.0 => if p == 0.0 { f64::NEG_INFINITY } else { f64::INFINITY },
            Dist::Cauchy { at, .. } if p == 0.5 => at,
            // 端に近い割合でも桁を保つ（cot）
            Dist::Cauchy { at, width } => if p < 0.5 { at - width / (std::f64::consts::PI * p).tan() } else { at + width / (std::f64::consts::PI * (1.0 - p)).tan() },
            Dist::StudentT { .. } if p == 0.5 => 0.0,
            Dist::StudentT { .. } if p > 0.5 => -self.quantile(cdf, 1.0 - p),
            Dist::LogNormal { mean, var } => match p {
                0.0 => 0.0,
                1.0 => f64::INFINITY,
                _ => (Dist::Normal { mean, var }).quantile(&|x| cdf(x.exp()), p).exp(),
            },
            Dist::Weibull { k, lambda } => lambda * (-(-p).ln_1p()).powf(1.0 / k),
            _ if self.discrete() && sd == 0.0 => mean,
            _ if self.discrete() => invert_whole(cdf, self.support().1, mean, p).max(self.support().0),
            Dist::Normal { .. } => {
                // 裾の見当: φ(z)/|z| ≒ p
                let t = (-2.0 * p.ln()).sqrt();
                let z = -(t - (2.515517 + 0.802853 * t + 0.010328 * t * t) / (1.0 + 1.432788 * t + 0.189269 * t * t + 0.001308 * t * t * t));
                invert(cdf, &|x| self.pdf(x), self.support(), mean + sd * z, p)
            }
            _ => invert(cdf, &|x| self.pdf(x), self.support(), mean, p),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: f64, b: f64, by: f64) {
        assert!((a - b).abs() <= by, "{a} と {b}");
    }

    #[test]
    fn quantiles_of_values() {
        let v = [1.0, 2.0, 4.0, 8.0];
        // 目盛りは 0, 1/3, 2/3, 1
        near(quantile(&v, 0.5), 3.0, 1e-15);
        near(quantile(&v, 0.25), 1.75, 1e-15);
        assert_eq!((quantile(&v, 0.0), quantile(&v, 1.0), quantile(&v, 2.0 / 3.0)), (1.0, 8.0, 4.0));
        assert!(quantile(&v, 1.1).is_nan() && quantile(&v, -0.1).is_nan() && quantile(&v, f64::NAN).is_nan());
        assert_eq!(quantile(&[7.0], 0.3), 7.0);
        let tens: Vec<f64> = (0..11).map(f64::from).collect();
        assert_eq!(quantile(&tens, 0.7), 7.0);
    }

    #[test]
    fn levels_of_equal_chances() {
        let die = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
        assert_eq!((level(&die, 0.5), level(&die, 0.4), level(&die, 0.0), level(&die, 1.0)), (3.5, 3.0, 1.0, 6.0));
        assert_eq!(level(&die, 1.0 / 3.0), 2.5);
        assert_eq!(level(&[1.0, 2.0, 9.0], 0.5), 2.0);
    }

    #[test]
    fn boxes() {
        let v = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 100.0];
        let b = boxed(&v, Whisker::Fence(1.5));
        // 四分位 3・5・7、柵は −3 と 13
        assert_eq!((b.q1, b.median, b.q3, b.low, b.high, b.below, b.above), (3.0, 5.0, 7.0, 1.0, 8.0, 0, 1));
        assert_eq!(boxed(&v, Whisker::Ends).high, 100.0);
        // 柵ちょうどの値（13）は中
        let b = boxed(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 13.0], Whisker::Fence(1.5));
        assert_eq!((b.high, b.above), (13.0, 0));
        let b = boxed(&[5.0], Whisker::Fence(1.5));
        assert_eq!((b.low, b.median, b.high, b.below, b.above), (5.0, 5.0, 5.0, 0, 0));
        // 幅 0 の箱: 違う値は全部外
        let b = boxed(&[0.0, 5.0, 5.0, 5.0, 5.0, 5.0, 9.0], Whisker::Fence(1.5));
        assert_eq!((b.low, b.high, b.below, b.above), (5.0, 5.0, 1, 1));
    }

    #[test]
    fn stairs() {
        assert_eq!(steps(&[1.0, 2.0, 2.0, 4.0]), [(1.0, 0.0, 0.25), (2.0, 0.25, 0.75), (4.0, 0.75, 1.0)]);
    }

    #[test]
    fn smooth_density() {
        // 1 点だけなら正規分布の密度
        let s = Smooth::new(&[2.0], 0.5);
        near(s.at(2.0), 0.7978845608028654, 1e-15);
        near(s.at(2.5), 0.4839414490382867, 1e-15);
        assert_eq!(s.at(100.0), 0.0);
        // 2 点の真ん中
        near(Smooth::new(&[-1.0, 1.0], 1.0).at(0.0), 0.24197072451914337, 1e-15);
        // 合計は 1
        let s = Smooth::new(&[0.0, 0.3, 5.0], 0.2);
        near((0..10_000).map(|k| s.at(-3.0 + 0.0011 * k as f64) * 0.0011).sum(), 1.0, 1e-9);
        // 多い値をまとめても、全部を足した値と同じ
        let many: Vec<f64> = (0..20_000).map(|k| ((k as f64 + 0.5) / 20_000.0).powi(2)).collect();
        let s = Smooth::new(&many, 0.05);
        assert!(s.at.len() < 2_000);
        for x in [-0.05, 0.0, 0.2, 0.9, 1.02] {
            let all: f64 = many.iter().map(|v| (-0.5 * ((x - v) / 0.05f64).powi(2)).exp()).sum::<f64>() / (20_000.0 * 0.05 * std::f64::consts::TAU.sqrt());
            near(s.at(x), all, 2e-5 * all);
        }
        // 幅の目安: 標準偏差 √2 と 2/1.349 の小さいほう
        let v = [1.0, 2.0, 3.0, 4.0, 5.0];
        near(bandwidth(&v), 0.9 * 2f64.sqrt() * 5f64.powf(-0.2), 1e-15);
        assert_eq!(bandwidth(&[3.1, 3.1, 3.1]), 0.0);
    }

    #[test]
    fn gamma_shares() {
        // P(1, x) = 1 − e^(−x)、Q(3, x) = e^(−x)(1 + x + x²/2)、P(1/2, x) = erf(√x)
        for x in [0.01, 0.5, 1.9, 2.5, 7.0, 40.0f64] {
            near(gamma_share(1.0, x, false), 1.0 - (-x).exp(), 1e-14);
            let q = (-x).exp() * (1.0 + x + 0.5 * x * x);
            near(gamma_share(3.0, x, true) / q, 1.0, 1e-12);
            near(gamma_share(3.0, x, true) + gamma_share(3.0, x, false), 1.0, 1e-15);
        }
        near(gamma_share(0.5, 1.0, false), 0.8427007929497149, 1e-14);
        // 大きな a: 真ん中は 1/2 + 1/(3√(2πa))
        near(gamma_share(1e4, 1e4, false), 0.5 + 1.0 / (3.0 * (std::f64::consts::TAU * 1e4f64).sqrt()), 1e-7);
        assert_eq!((gamma_share(2.0, 0.0, false), gamma_share(2.0, f64::INFINITY, false), gamma_share(2.0, -1.0, true)), (0.0, 1.0, 1.0));
    }

    #[test]
    fn inverses() {
        // ロジスティック分布の累積の逆は ln(p/(1 − p))
        let cdf = |x: f64| 1.0 / (1.0 + (-x).exp());
        let pdf = |x: f64| cdf(x) * (1.0 - cdf(x));
        let all = (f64::NEG_INFINITY, f64::INFINITY);
        for p in [1e-12f64, 0.01, 0.5, 0.9, 0.999] {
            let want: f64 = (p / (1.0 - p)).ln();
            near(invert(&cdf, &pdf, all, 0.0, p), want, 1e-12 * want.abs().max(1.0));
            // 初めの見当が遠くても
            near(invert(&cdf, &pdf, all, 300.0, p), want, 1e-12 * want.abs().max(1.0));
        }
        assert_eq!(invert(&cdf, &pdf, all, 0.0, 0.0), f64::NEG_INFINITY);
        // 0 のすぐそばの答え: x^0.01 = p
        let tiny = invert(&|x: f64| x.powf(0.01), &|x: f64| 0.01 * x.powf(-0.99), (0.0, 1.0), 0.5, 0.5);
        near(tiny / 0.5f64.powi(100), 1.0, 1e-9);
        // 2 枚の硬貨の表の数: 1/4, 3/4, 1
        let coins = |k: f64| if k < 0.0 { 0.0 } else { [0.25, 0.75, 1.0][k.min(2.0) as usize] };
        let q = |p| invert_whole(&coins, 2.0, 1.0, p);
        assert_eq!((q(0.0), q(0.2), q(0.25), q(0.5), q(0.75), q(0.8), q(1.0)), (0.0, 0.0, 0.5, 1.0, 1.5, 2.0, 2.0));
        // 指数・一様は式で
        near(Dist::Exp { rate: 2.0 }.quantile(&|_| f64::NAN, 0.5), 0.5 * 2f64.ln(), 1e-16);
        assert_eq!(Dist::Uniform { a: -1.0, b: 3.0 }.quantile(&|_| f64::NAN, 0.25), 0.0);
    }
}
