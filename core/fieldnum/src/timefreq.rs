//! 時間と周波数の図（文書 30 の DF8）の計算の芯: 高速フーリエ変換・窓・短い区間ごとのスペクトル・ウェーブレット・相関。
//!
//! 大きさの決まり: どの図も「$A\sin(2\pi\nu t)$ の所が $A$」になるようにそろえる（[`Stft::amplitude`]・[`Cwt::row`]）。
//! 信号は等間隔の標本で、値の無い所は呼ぶ側が 0 にしておく（端の外も 0 とみる。どこが端の影響かは呼ぶ側が決める）

use std::f64::consts::{LN_2, PI, TAU};

// ---------------------------------------------------------------------------
// 高速フーリエ変換
// ---------------------------------------------------------------------------

/// 長さ $n$（2 の累乗）の離散フーリエ変換。回転因子を覚えておき、同じ長さで何度も使う
#[derive(Debug, Clone)]
pub struct Fft {
    n: usize,
    /// $e^{-2\pi i k/n}$（$k < n/2$）
    turn: Vec<[f64; 2]>,
}

impl Fft {
    pub fn new(n: usize) -> Fft {
        assert!(n.is_power_of_two(), "FFT の長さは 2 の累乗");
        Fft { n, turn: (0..n / 2).map(|k| -TAU * k as f64 / n as f64).map(|a| [a.cos(), a.sin()]).collect() }
    }

    pub fn len(&self) -> usize {
        self.n
    }

    pub fn is_empty(&self) -> bool {
        self.n == 0
    }

    /// $X_k = \sum_j x_j e^{\mp 2\pi i jk/n}$（`back` なら +。どちらも $1/n$ を掛けない）
    pub fn run(&self, x: &mut [[f64; 2]], back: bool) {
        let n = self.n;
        assert_eq!(x.len(), n);
        let mut j = 0;
        for i in 1..n {
            let mut bit = n >> 1;
            while j & bit != 0 {
                j ^= bit;
                bit >>= 1;
            }
            j |= bit;
            if i < j {
                x.swap(i, j);
            }
        }
        let mut half = 1;
        while half < n {
            let skip = n / (2 * half);
            for block in x.chunks_exact_mut(2 * half) {
                let (low, high) = block.split_at_mut(half);
                for (k, (a, b)) in low.iter_mut().zip(high).enumerate() {
                    let [c, s] = self.turn[k * skip];
                    let s = if back { -s } else { s };
                    let t = [b[0] * c - b[1] * s, b[0] * s + b[1] * c];
                    *b = [a[0] - t[0], a[1] - t[1]];
                    *a = [a[0] + t[0], a[1] + t[1]];
                }
            }
            half *= 2;
        }
    }
}

// ---------------------------------------------------------------------------
// 窓
// ---------------------------------------------------------------------------

/// 短い区間の重み。幅 $W$ は、重みが 0 でない（ガウスは $\pm3\sigma$ で切る）所の長さ
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Window {
    Rect,
    Hann,
    Gauss,
}

impl Window {
    /// 真ん中から $u$（幅を 1 とした長さ）の重み
    pub fn weight(self, u: f64) -> f64 {
        // 標本の時刻の丸めで、端の標本が入ったり落ちたりしないように少しゆるめる
        if u.abs() > 0.5 + 1e-9 {
            return 0.0;
        }
        match self {
            Window::Rect => 1.0,
            Window::Hann => (PI * u).cos().powi(2),
            Window::Gauss => (-0.5 * (6.0 * u).powi(2)).exp(),
        }
    }

    /// 窓 1 つ分の四角の横: 重みが半分になる所の幅（$W$ の何倍か）
    pub fn time_share(self) -> f64 {
        match self {
            Window::Rect => 1.0,
            Window::Hann => 0.5,
            Window::Gauss => (8.0 * LN_2).sqrt() / 6.0,
        }
    }

    /// 窓 1 つ分の四角の縦: 1 つの波の山の高さが半分になる所の幅（$1/W$ の何倍か）
    pub fn frequency_share(self) -> f64 {
        match self {
            // sin(πu)/(πu) = 1/2 の u の 2 倍
            Window::Rect => 1.206_709_128_803_1,
            Window::Hann => 2.0,
            Window::Gauss => 6.0 * (8.0 * LN_2).sqrt() / TAU,
        }
    }

    /// 山の真ん中から、裾が 0 になる所まで（$1/W$ の何倍か。ガウスはだいたい）
    pub fn reach(self) -> f64 {
        match self {
            Window::Rect => 1.0,
            Window::Hann | Window::Gauss => 2.0,
        }
    }
}

// ---------------------------------------------------------------------------
// 信号と、短い区間ごとのスペクトル
// ---------------------------------------------------------------------------

/// 等間隔の標本（$k$ 番目の時刻は $t_0 + k\,dt$）
#[derive(Debug, Clone, Default)]
pub struct Signal {
    pub t0: f64,
    pub dt: f64,
    /// 値（実部, 虚部）
    pub values: Vec<[f64; 2]>,
    /// 実数の信号か（正と負の周波数をまとめる）
    pub real: bool,
}

/// 決まった幅の窓で、時刻ごとのスペクトルを取る道具
#[derive(Debug, Clone)]
pub struct Stft {
    fft: Fft,
    window: Window,
    width: f64,
    dt: f64,
    real: bool,
    /// 今の時刻のスペクトル（[`Stft::look`] が書く）
    now: Vec<f64>,
    work: Vec<[f64; 2]>,
}

impl Stft {
    /// `finest` は、読み取る周波数の間隔（これより細かい周波数の刻みで計算する）
    pub fn new(s: &Signal, window: Window, width: f64, finest: f64) -> Stft {
        let inside = (width / s.dt).ceil() as usize + 2;
        // 山 1 つ（幅 1/W ほど）に 8 つは刻みを置く
        let fine = (1.0 / (finest.min(0.125 / width) * s.dt)).ceil() as usize;
        let n = inside.max(fine).max(8).next_power_of_two();
        Stft { fft: Fft::new(n), window, width, dt: s.dt, real: s.real, now: vec![0.0; n], work: vec![[0.0; 2]; n] }
    }

    /// 1 回の変換の長さ
    pub fn size(&self) -> usize {
        self.fft.len()
    }

    /// 時刻 `t` を真ん中にした窓のスペクトルを計算する
    pub fn look(&mut self, s: &Signal, t: f64) {
        self.work.fill([0.0; 2]);
        let hair = 1e-9 * self.width / self.dt;
        let first = ((t - 0.5 * self.width - s.t0) / self.dt - hair).ceil() as i64;
        let last = ((t + 0.5 * self.width - s.t0) / self.dt + hair).floor() as i64;
        let mut total = 0.0;
        for (slot, k) in self.work.iter_mut().zip(first..=last) {
            let w = self.window.weight((s.t0 + k as f64 * self.dt - t) / self.width);
            total += w;
            if let Some(v) = usize::try_from(k).ok().and_then(|k| s.values.get(k)) {
                *slot = [v[0] * w, v[1] * w];
            }
        }
        self.fft.run(&mut self.work, false);
        let scale = if total > 0.0 { 1.0 / total } else { 0.0 };
        for (o, v) in self.now.iter_mut().zip(&self.work) {
            *o = v[0].hypot(v[1]) * scale;
        }
    }

    /// 周波数 `f` の波の大きさ（$A\sin(2\pi\nu t)$ は $f = \nu$ で $A$、定数 $c$ は $f = 0$ で $|c|$）。
    /// 実数の信号では正と負の周波数を足す。0 の近くでは 2 つの山が重なるので、足す割合を 0 に向けて減らす
    pub fn amplitude(&self, f: f64) -> f64 {
        let n = self.now.len();
        let at = (f * self.dt * n as f64).rem_euclid(n as f64);
        let (k, part) = (at.floor() as usize % n, at.fract());
        let v = self.now[k] * (1.0 - part) + self.now[(k + 1) % n] * part;
        if !self.real {
            return v;
        }
        // 標本で見えるいちばん高い周波数（1/2dt）でも、同じ理由で 2 つが重なる
        let gap = f.abs().min((0.5 / self.dt - f.abs()).abs());
        // 2 乗で減らすと、山は 0 の上（と 1/2dt の上）に 1 つだけ残る
        v * (1.0 + (gap * self.width / self.window.reach()).min(1.0).powi(2))
    }

    /// `f` を真ん中にした幅 `wide` の周波数の中の、いちばん大きい波の大きさ（図の 1 マスより細い線も、消えずに本当の高さで出るように）
    pub fn strongest(&self, f: f64, wide: f64) -> f64 {
        let unit = 1.0 / (self.now.len() as f64 * self.dt);
        let (from, to) = (((f - 0.5 * wide) / unit).ceil() as i64, ((f + 0.5 * wide) / unit).floor() as i64);
        (from..=to).map(|k| self.amplitude(k as f64 * unit)).fold(self.amplitude(f), f64::max)
    }
}

// ---------------------------------------------------------------------------
// ウェーブレット
// ---------------------------------------------------------------------------

/// 伸び縮みさせて当てる短い波
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Wavelet {
    /// $(e^{i\omega_0 t} - e^{-\omega_0^2/2})\,e^{-t^2/2}$
    Morlet(f64),
    /// $(1 - t^2)\,e^{-t^2/2}$
    Mexican,
}

impl Wavelet {
    /// 端から尺度の何倍までを「端の影響のある所」とみるか（包む形が $1/e$ になる所）
    pub const EDGE: f64 = std::f64::consts::SQRT_2;

    /// 波の値が 0 とみてよくなる所（真ん中から尺度の何倍か）
    const REACH: f64 = 6.0;

    /// 尺度 1 の応えに足りる標本の間隔（周波数 $0.4/dt$ までが元のまま残る。[`halved`]）
    const FINE: f64 = 0.19;

    /// 高さをそろえる前のフーリエ変換
    fn raw(self, w: f64) -> f64 {
        match self {
            Wavelet::Morlet(w0) => (-0.5 * (w - w0).powi(2)).exp() - (-0.5 * (w * w + w0 * w0)).exp(),
            Wavelet::Mexican => w * w * (-0.5 * w * w).exp(),
        }
    }

    /// 尺度 1 のとき、いちばん強く応える角周波数
    pub fn peak(self) -> f64 {
        match self {
            Wavelet::Morlet(w0) => (0..60).fold(w0, |w, _| w0 / (1.0 - (-w * w0).exp())),
            Wavelet::Mexican => 2f64.sqrt(),
        }
    }

    /// 尺度 `s` がいちばん強く応える周波数
    pub fn frequency(self, s: f64) -> f64 {
        self.peak() / (TAU * s)
    }

    /// 尺度 1 の波の値（実部。真ん中の高さを 1 に）
    pub fn value(self, t: f64) -> f64 {
        match self {
            Wavelet::Morlet(w0) => {
                let k = (-0.5 * w0 * w0).exp();
                ((w0 * t).cos() - k) * (-0.5 * t * t).exp() / (1.0 - k)
            }
            Wavelet::Mexican => (1.0 - t * t) * (-0.5 * t * t).exp(),
        }
    }

    /// 応えが 0 とみてよくなる角周波数の範囲（尺度 1）
    pub fn band(self) -> [f64; 2] {
        match self {
            Wavelet::Morlet(w0) => [(w0 - 5.0).max(0.0), w0 + 5.0],
            Wavelet::Mexican => [-6.0, 6.0],
        }
    }

    /// 尺度 1 の「窓 1 つ分の四角」: 包む形が半分になる時間の幅と、応えが半分になる角周波数の下・上
    pub fn tile(self) -> (f64, [f64; 2]) {
        let half = |f: &dyn Fn(f64) -> f64, mut inner: f64, mut outer: f64| {
            for _ in 0..80 {
                let m = 0.5 * (inner + outer);
                if f(m) > 0.5 { inner = m } else { outer = m }
            }
            0.5 * (inner + outer)
        };
        let peak = self.peak();
        let top = self.raw(peak);
        let hat = |w: f64| self.raw(w) / top;
        let edges = [half(&hat, peak, 0.0), half(&hat, peak, peak + 8.0)];
        let wide = match self {
            Wavelet::Morlet(_) => (8.0 * LN_2).sqrt(),
            Wavelet::Mexican => 2.0 * half(&|t| self.value(t), 0.0, 1.0),
        };
        (wide, edges)
    }
}

/// 尺度ごとの行を作る道具。信号を半分ずつ粗くした列（[`halved`]）を覚えておき、尺度に合う細かさの列で、波の値を掛けて足す。
/// どの尺度でも 1 つの時刻に 70〜140 個の和なので、尺度の範囲がどれだけ広くても重くならない
#[derive(Debug, Clone)]
pub struct Cwt {
    /// 細かい順
    levels: Vec<Signal>,
}

/// 粗くするときの重みの片側の長さ
const TAPS: usize = 31;

/// 標本の間隔を 2 倍にした列。間に入らない高い周波数は、先に消しておく（周波数 $0.2/dt$ までは変えず、$0.3/dt$ から上を消す）。
/// 端の外は 0 として、にじんだ分も両側に残す
fn halved(s: &Signal) -> Signal {
    // カイザー窓を掛けた sin(πk/2)/(πk)。偶数番目は真ん中のほか 0
    let bessel = |x: f64| (1..40).fold((1.0, 1.0), |(sum, term), k| { let t: f64 = term * (0.5 * x / f64::from(k)).powi(2); (sum + t, t) }).0;
    let beta = 8.0;
    let mut weights: Vec<f64> = (0..=TAPS)
        .map(|k| {
            let u = k as f64 / (TAPS + 1) as f64;
            let sinc = if k == 0 { 0.5 } else { (0.5 * PI * k as f64).sin() / (PI * k as f64) };
            sinc * bessel(beta * (1.0 - u * u).sqrt()) / bessel(beta)
        })
        .collect();
    let total = weights[0] + 2.0 * weights[1..].iter().sum::<f64>();
    weights.iter_mut().for_each(|w| *w /= total);
    let v = &s.values;
    let reach = TAPS.div_ceil(2);
    let get = |k: i64| usize::try_from(k).ok().and_then(|k| v.get(k)).copied().unwrap_or([0.0; 2]);
    let one = |j: usize| {
        let c = 2 * (j as i64 - reach as i64);
        let mut sum = get(c).map(|x| x * weights[0]);
        for k in (1..=TAPS).step_by(2) {
            let (a, b) = (get(c - k as i64), get(c + k as i64));
            sum[0] += weights[k] * (a[0] + b[0]);
            sum[1] += weights[k] * (a[1] + b[1]);
        }
        sum
    };
    Signal { t0: s.t0 - (2 * reach) as f64 * s.dt, dt: 2.0 * s.dt, values: (0..v.len().div_ceil(2) + 2 * reach).map(one).collect(), real: s.real }
}

impl Cwt {
    /// 使ういちばん大きい尺度 `most`（どこまで粗い列を作っておくか）
    pub fn new(s: &Signal, most: f64) -> Cwt {
        let mut levels = vec![s.clone()];
        while levels[levels.len() - 1].dt * 2.0 <= Wavelet::FINE * most && levels.len() < 64 {
            levels.push(halved(&levels[levels.len() - 1]));
        }
        Cwt { levels }
    }

    /// 尺度 `s` の、時刻ごとの大きさ $\left|\frac1s\int f(u)\,\overline{\psi}\!\left(\frac{u-t}{s}\right)du\right|$
    /// （$A\sin(2\pi\nu t)$ が、いちばん強く応える尺度で $A$ になる倍率。メキシカンハットは波の値のまま揺れ、その山が $A$）
    pub fn row(&self, w: Wavelet, s: f64, times: &[f64]) -> Vec<f64> {
        // ω₀ の大きいモルレーは速く揺れるので、その分だけ細かい列で
        let fine = Wavelet::FINE * s * (11.0 / w.band()[1]).min(1.0);
        let level = self.levels.iter().rev().find(|l| l.dt <= fine).unwrap_or(&self.levels[0]);
        let Signal { t0, dt, values, real } = level;
        // 実数の波（メキシカンハット）は正と負の周波数の両方に応えるので、足さなくてよい
        let twice = if *real && matches!(w, Wavelet::Morlet(_)) { 2.0 } else { 1.0 };
        let half = (Wavelet::REACH * s / dt).ceil() as i64;
        let unit = twice * dt / s / (TAU.sqrt() * w.raw(w.peak()));
        // 波の値は、真ん中から外へ掛け算だけで作る（e^{−t²/2} の比も、回転も、1 歩ごとに決まった数を掛ければよい）
        let h = dt / s;
        let bend = (-h * h).exp();
        let (turn, below) = match w {
            Wavelet::Morlet(w0) => ([(w0 * h).cos(), (w0 * h).sin()], (-0.5 * w0 * w0).exp()),
            Wavelet::Mexican => ([1.0, 0.0], 0.0),
        };
        times
            .iter()
            .map(|t| {
                let at = (t - t0) / dt;
                let middle = at.round() as i64;
                let start = (middle as f64 - at) * h;
                let mut sum = [0.0; 2];
                for side in [1i64, -1] {
                    let sign = side as f64;
                    let (mut u, mut e, mut ratio) = (start, (-0.5 * start * start).exp(), (-sign * start * h - 0.5 * h * h).exp());
                    let mut spin = match w {
                        Wavelet::Morlet(w0) => [(w0 * start).cos(), (w0 * start).sin()],
                        Wavelet::Mexican => [1.0, 0.0],
                    };
                    for step in 0..=half {
                        // 真ん中は 1 回だけ
                        if let Some(v) = usize::try_from(middle + side * step).ok().and_then(|k| values.get(k)).filter(|_| step > 0 || side > 0) {
                            let p = match w {
                                Wavelet::Morlet(_) => [(spin[0] - below) * e, spin[1] * e],
                                Wavelet::Mexican => [(1.0 - u * u) * e, 0.0],
                            };
                            // 共役を掛ける
                            sum[0] += p[0] * v[0] + p[1] * v[1];
                            sum[1] += p[0] * v[1] - p[1] * v[0];
                        }
                        u += sign * h;
                        e *= ratio;
                        ratio *= bend;
                        spin = [spin[0] * turn[0] - sign * spin[1] * turn[1], spin[1] * turn[0] + sign * spin[0] * turn[1]];
                    }
                }
                unit * sum[0].hypot(sum[1])
            })
            .collect()
    }
}

// ---------------------------------------------------------------------------
// 相関
// ---------------------------------------------------------------------------

/// ずらした積の和 $c_k = \sum_i x_i\,y_{i+k}$（$k = -L, \dots, L$ の順）。長さは同じ
pub fn products(x: &[f64], y: &[f64], most: usize) -> Vec<f64> {
    assert_eq!(x.len(), y.len());
    let n = (x.len() + most + 1).next_power_of_two();
    // 実数の列 2 本を、1 回の変換でまとめて（x + iy）
    let mut z = vec![[0.0; 2]; n];
    for (o, (a, b)) in z.iter_mut().zip(x.iter().zip(y)) {
        *o = [*a, *b];
    }
    let fft = Fft::new(n);
    fft.run(&mut z, false);
    let mut c: Vec<[f64; 2]> = (0..n)
        .map(|k| {
            let (p, q) = (z[k], z[(n - k) % n]);
            // X = (Z_k + conj Z_{-k})/2、Y = (Z_k − conj Z_{-k})/(2i)
            let a = [0.5 * (p[0] + q[0]), 0.5 * (p[1] - q[1])];
            let b = [0.5 * (p[1] + q[1]), 0.5 * (q[0] - p[0])];
            // conj(X)·Y
            [a[0] * b[0] + a[1] * b[1], a[0] * b[1] - a[1] * b[0]]
        })
        .collect();
    fft.run(&mut c, true);
    let l = most as i64;
    (-l..=l).map(|k| c[k.rem_euclid(n as i64) as usize][0] / n as f64).collect()
}

/// 相関 $r_k$（$k = -L, \dots, L$。平均を引き、$-1$〜$1$ にそろえる）。値の無い所（`NaN`）は使わない。
///
/// - `overlap` が偽: $r_k = \frac{\sum_i (x_i - \bar x)(y_{i+k} - \bar y)}{N s_x s_y}$（いつも $|r_k| \le 1$。大きくずらすと重なる組が減って小さくなる）
/// - `overlap` が真: 重なる組の数で割る（目減りしないが、組が少ない所は当てにならず、1 を超えることもある）
///
/// 揺れない列（全部同じ値）には相関が決まらないので `None`
pub fn correlation(x: &[f64], y: &[f64], most: usize, overlap: bool) -> Option<Vec<f64>> {
    let centered = |v: &[f64]| -> Option<(Vec<f64>, Vec<f64>, f64)> {
        let good: Vec<f64> = v.iter().copied().filter(|v| v.is_finite()).collect();
        let n = good.len() as f64;
        let mean = good.iter().sum::<f64>() / n;
        let big = good.iter().fold(0.0f64, |m, v| m.max(v.abs()));
        let sum = good.iter().map(|v| (v - mean).powi(2)).sum::<f64>();
        // 丸めの揺れだけの列は、揺れない列とみる
        if !((sum / n).sqrt() > 1e-12 * big) {
            return None;
        }
        Some((v.iter().map(|v| if v.is_finite() { v - mean } else { 0.0 }).collect(), v.iter().map(|v| f64::from(u8::from(v.is_finite()))).collect(), sum))
    };
    let ((a, have_a, sa), (b, have_b, sb)) = (centered(x)?, centered(y)?);
    let (na, nb) = (have_a.iter().sum::<f64>(), have_b.iter().sum::<f64>());
    let sums = products(&a, &b, most);
    let pairs = products(&have_a, &have_b, most);
    // 1 組あたりの大きさ（重なりで割るとき）と、全部の大きさ
    let (each, whole) = ((sa / na * sb / nb).sqrt(), (sa * sb).sqrt());
    Some(
        sums.iter()
            .zip(&pairs)
            .map(|(c, n)| {
                let n = n.round();
                if n < 1.0 { f64::NAN } else if overlap { c / (each * n) } else { c / whole }
            })
            .collect(),
    )
}

/// ずらした先の値もある信号の相関 $r_k = \frac{\sum_i (x_i - \bar x)(y_{i+k} - \bar y)}{\sqrt{\sum_i (x_i - \bar x)^2 \sum_i (y_i - \bar y)^2}}$
/// （$k = -L, \dots, L$）。`y` は `x` の範囲の両側に $L$ 個ずつ長い列で、$\bar y$ と分母は `x` と同じ範囲の値から。
/// どのずらしでも同じ数の組を足すので、端で目減りしない
pub fn correlation_beyond(x: &[f64], y: &[f64], most: usize) -> Option<Vec<f64>> {
    assert_eq!(y.len(), x.len() + 2 * most);
    let still = |v: &[f64]| {
        let good: Vec<f64> = v.iter().copied().filter(|v| v.is_finite()).collect();
        let n = good.len() as f64;
        let mean = good.iter().sum::<f64>() / n;
        let sum = good.iter().map(|v| (v - mean).powi(2)).sum::<f64>();
        let big = good.iter().fold(0.0f64, |m, v| m.max(v.abs()));
        ((sum / n).sqrt() > 1e-12 * big).then_some((mean, sum))
    };
    let ((mx, sx), (my, sy)) = (still(x)?, still(&y[most..most + x.len()])?);
    let less = |v: f64, m: f64| if v.is_finite() { v - m } else { 0.0 };
    let mut a = vec![0.0; y.len()];
    a[most..most + x.len()].iter_mut().zip(x).for_each(|(o, v)| *o = less(*v, mx));
    let b: Vec<f64> = y.iter().map(|v| less(*v, my)).collect();
    let unit = (sx * sy).sqrt();
    Some(products(&a, &b, most).into_iter().map(|c| c / unit).collect())
}

/// 白色の乱数の相関が、だいたい 95 % の割合で入る幅 $2/\sqrt N$
pub fn white_band(n: usize) -> f64 {
    2.0 / (n as f64).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wave(n: usize, dt: f64, f: impl Fn(f64) -> f64) -> Signal {
        Signal { t0: 0.0, dt, values: (0..n).map(|k| [f(k as f64 * dt), 0.0]).collect(), real: true }
    }

    #[test]
    fn fft_is_the_sum() {
        let x: Vec<[f64; 2]> = (0..16).map(|k| [((k * k) % 7) as f64, (k % 3) as f64 - 1.0]).collect();
        let fft = Fft::new(16);
        let mut got = x.clone();
        fft.run(&mut got, false);
        for (k, g) in got.iter().enumerate() {
            let want = x.iter().enumerate().fold([0.0; 2], |s, (j, v)| {
                let (b, a) = (-TAU * (j * k) as f64 / 16.0).sin_cos();
                [s[0] + v[0] * a - v[1] * b, s[1] + v[0] * b + v[1] * a]
            });
            assert!((g[0] - want[0]).hypot(g[1] - want[1]) < 1e-12, "{k}");
        }
        // 戻すと n 倍
        fft.run(&mut got, true);
        assert!(got.iter().zip(&x).all(|(g, x)| (g[0] / 16.0 - x[0]).hypot(g[1] / 16.0 - x[1]) < 1e-13));
        // 長さ 1
        let mut one = [[3.0, 4.0]];
        Fft::new(1).run(&mut one, false);
        assert_eq!(one, [[3.0, 4.0]]);
    }

    #[test]
    fn a_wave_has_its_height() {
        for window in [Window::Rect, Window::Hann, Window::Gauss] {
            let s = wave(4000, 0.01, |t| 3.0 * (TAU * 5.0 * t + 0.4).sin());
            let mut st = Stft::new(&s, window, 4.0, 0.01);
            st.look(&s, 20.0);
            assert!((st.amplitude(5.0) - 3.0).abs() < 0.03, "{window:?}: {}", st.amplitude(5.0));
            // 半分の高さの幅
            let edge = 5.0 + 0.5 * window.frequency_share() / 4.0;
            assert!((st.amplitude(edge) - 1.5).abs() < 0.08, "{window:?}: {}", st.amplitude(edge));
        }
        // 読み取る間隔が線より粗くても、マスの中の山は残る
        let s = wave(4000, 0.01, |t| 3.0 * (TAU * 5.0 * t).sin());
        let mut st = Stft::new(&s, Window::Hann, 20.0, 2.0);
        st.look(&s, 20.0);
        assert!(st.amplitude(4.4) < 0.01 && (st.strongest(4.4, 2.0) - 3.0).abs() < 0.03 && st.strongest(2.4, 2.0) < 0.01);
        let c = wave(1000, 0.01, |_| -2.0);
        let mut st = Stft::new(&c, Window::Hann, 1.0, 0.1);
        st.look(&c, 5.0);
        assert!((st.amplitude(0.0) - 2.0).abs() < 1e-12);
    }

    #[test]
    fn half_height_shares() {
        for w in [Window::Hann, Window::Gauss] {
            assert!((w.weight(0.5 * w.time_share()) - 0.5).abs() < 1e-12, "{w:?}");
        }
        // 四角の面積は幅に依らず、ガウスがいちばん小さい（4 ln 2/π）
        let area = |w: Window| w.time_share() * w.frequency_share();
        assert!((area(Window::Gauss) - 4.0 * LN_2 / PI).abs() < 1e-12);
        assert_eq!(area(Window::Hann), 1.0);
        let u = PI * Window::Rect.frequency_share() / 2.0;
        assert!((u.sin() / u - 0.5).abs() < 1e-9);
    }

    #[test]
    fn wavelets_answer_to_their_scale() {
        let s = wave(1 << 13, 1.0 / 64.0, |t| 2.0 * (TAU * 1.5 * t).cos());
        let cwt = Cwt::new(&s, 4.0);
        let m = Wavelet::Morlet(6.0);
        let best = m.peak() / (TAU * 1.5);
        let at = |w: Wavelet, s: f64| cwt.row(w, s, &[60.0])[0];
        assert!((at(m, best) - 2.0).abs() < 1e-3, "{}", at(m, best));
        assert!(at(m, best * 1.1) < 2.0 && at(m, best / 1.1) < 2.0);
        // 60 は cos の山（1.5 × 60 = 90 周期）
        let h = Wavelet::Mexican;
        let best = h.peak() / (TAU * 1.5);
        assert!((at(h, best) - 2.0).abs() < 0.02, "{}", at(h, best));
        assert!((m.peak() - 6.0).abs() < 1e-6);
        // 積分は 0（定数に応えない）
        let flat = Cwt::new(&wave(4096, 0.01, |_| 1.0), 1.0);
        assert!(flat.row(m, 1.0, &[20.0])[0] < 1e-6 && flat.row(h, 1.0, &[20.0])[0] < 1e-6);
    }

    #[test]
    fn wavelet_row_is_the_integral() {
        // 定義の積分を、そのまま足して確かめる
        let f = |t: f64| (-(t - 20.0f64).powi(2)).exp() * (1.0 + t.sin());
        let s = wave(4096, 0.01, f);
        let cwt = Cwt::new(&s, 2.0);
        for (t, scale) in [(20.0, 0.7), (21.3, 0.7), (19.0, 2.0)] {
            let sum: f64 = (0..4096).map(|k| k as f64 * 0.01).map(|u| f(u) * Wavelet::Mexican.value((u - t) / scale) * 0.01 / scale).sum();
            // ψ のフーリエ変換は √(2π) ω² e^{−ω²/2}、そのいちばん高い所が √(2π)·2/e
            let want = sum.abs() / (TAU.sqrt() * 2.0 / std::f64::consts::E);
            let got = cwt.row(Wavelet::Mexican, scale, &[t])[0];
            assert!((got - want).abs() < 5e-3, "{t} {scale}: {got} と {want}");
        }
    }

    #[test]
    fn coarser_signals_keep_slow_waves() {
        // 粗くしても、残した周波数は同じ値・消す周波数は 0
        let s = wave(2000, 0.01, |t| (TAU * 15.0 * t).sin());
        let h = halved(&s);
        let fast = halved(&wave(2000, 0.01, |t| (TAU * 35.0 * t).sin()));
        for k in 100..900 {
            let t = h.t0 + k as f64 * h.dt;
            assert!((h.values[k][0] - (TAU * 15.0 * t).sin()).abs() < 1e-3 && fast.values[k][0].abs() < 1e-3, "{k}");
        }
        // 端の応えも、元の細かさで足したものと同じ
        let s = wave(20000, 0.001, |t| 1.0 + (TAU * 0.5 * t).cos());
        let (one, many) = (Cwt { levels: vec![s.clone()] }, Cwt::new(&s, 2.0));
        assert!(many.levels.len() > 7);
        for w in [Wavelet::Morlet(6.0), Wavelet::Morlet(20.0), Wavelet::Mexican] {
            for scale in [0.05, 0.4, 2.0] {
                for (a, b) in one.row(w, scale, &[0.0, 0.3, 7.7, 19.9]).iter().zip(many.row(w, scale, &[0.0, 0.3, 7.7, 19.9])) {
                    assert!((a - b).abs() < 2e-3, "{w:?} {scale}: {a} と {b}");
                }
            }
        }
    }

    #[test]
    fn tiles() {
        let (wide, [lo, hi]) = Wavelet::Morlet(6.0).tile();
        assert!((wide - 2.354_82).abs() < 1e-4 && (hi - lo - 2.354_82).abs() < 1e-4);
        let (wide, [lo, hi]) = Wavelet::Mexican.tile();
        assert!((Wavelet::Mexican.value(wide / 2.0) - 0.5).abs() < 1e-12);
        for w in [lo, hi] {
            assert!((w * w * (-0.5 * w * w).exp() * std::f64::consts::E / 2.0 - 0.5).abs() < 1e-12);
        }
    }

    #[test]
    fn products_are_shifted_sums() {
        let (x, y) = ([1.0, 2.0, 0.0, -1.0, 3.0], [0.5, -1.0, 4.0, 2.0, 1.0]);
        let got = products(&x, &y, 4);
        for (j, g) in got.iter().enumerate() {
            let k = j as i64 - 4;
            let want: f64 = (0..5i64).filter(|i| (0..5).contains(&(i + k))).map(|i| x[i as usize] * y[(i + k) as usize]).sum();
            assert!((g - want).abs() < 1e-12, "{k}: {g} と {want}");
        }
    }

    #[test]
    fn correlations() {
        // +1, −1, …: r_k = (−1)^k (N − |k|)/N、重なりで割れば (−1)^k
        let x: Vec<f64> = (0..10).map(|k| if k % 2 == 0 { 1.0 } else { -1.0 }).collect();
        let r = correlation(&x, &x, 3, false).unwrap();
        let q = correlation(&x, &x, 3, true).unwrap();
        for (j, (r, q)) in r.iter().zip(&q).enumerate() {
            let k = j as i32 - 3;
            let sign = if k % 2 == 0 { 1.0 } else { -1.0 };
            assert!((r - sign * (10 - k.abs()) as f64 / 10.0).abs() < 1e-12);
            assert!((q - sign).abs() < 1e-12);
        }
        assert_eq!(correlation(&[2.0; 5], &[1.0, 2.0, 3.0, 4.0, 5.0], 2, false), None);
        // 値の無い所は組に数えない
        let gap = [1.0, -1.0, f64::NAN, -1.0, 1.0, -1.0, 1.0];
        let r = correlation(&gap, &gap, 1, true).unwrap();
        assert!((r[1] - 1.0).abs() < 1e-12 && r[2] < -0.9);
        assert_eq!(white_band(400), 0.1);
        // 先の値もあれば、波の相関は目減りしない（3 周期ちょうどの平均）
        let wave = |k: i32| (TAU * f64::from(k) / 20.0).sin();
        let (x, y): (Vec<f64>, Vec<f64>) = ((0..60).map(wave).collect(), (-25..85).map(|k| wave(k - 4)).collect());
        for (j, r) in correlation_beyond(&x, &y, 25).unwrap().iter().enumerate() {
            assert!((r - (TAU * (j as f64 - 25.0 - 4.0) / 20.0).cos()).abs() < 1e-12);
        }
        assert_eq!(correlation_beyond(&[1.0; 3], &[1.0; 5], 1), None);
    }
}
