//! 分布（文書 25 の FV1）: [`crate::rng`] の一様な数から、正規・一様・指数・ガンマ・ベータ・二項・ポアソンの値を作る。
//! 自分の密度は [`Density`]（累積の表を作って逆に引く）。
//!
//! 棄却法は `draw` を増やして引き直す（番号で引けることを保つ）。母数の範囲は [`Dist::check`] が調べる（範囲の外なら [`Dist::sample`] は `NaN`）

use crate::rng::unit;
use std::f64::consts::{PI, TAU};

/// 名前のある分布
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Dist {
    /// 平均と分散
    Normal { mean: f64, var: f64 },
    Uniform { a: f64, b: f64 },
    Exp { rate: f64 },
    /// 形と尺度（平均は kθ）
    Gamma { k: f64, theta: f64 },
    Beta { a: f64, b: f64 },
    Binomial { n: f64, p: f64 },
    Poisson { rate: f64 },
}

/// 乱数を引く場所（種・名前・番号・標本の番号）。`next` を呼ぶたびに次の一様な数
pub struct Draws {
    pub seed: u64,
    pub name: u64,
    pub index: i64,
    pub sample: u64,
    draw: u32,
}

impl Draws {
    pub fn new(seed: u64, name: u64, index: i64, sample: u64) -> Draws {
        Draws { seed, name, index, sample, draw: 0 }
    }

    pub fn next(&mut self) -> f64 {
        let u = unit(self.seed, self.name, self.index, self.sample, self.draw);
        self.draw += 1;
        u
    }

    /// 標準正規（ボックス・ミュラー。1 つにつき一様な数を 2 つ使う）
    pub fn normal(&mut self) -> f64 {
        let (u, v) = (self.next(), self.next());
        (-2.0 * u.ln()).sqrt() * (TAU * v).cos()
    }

    /// 尺度 1 のガンマの対数（マルサグリア・ツァン。形が 1 より小さいときは、形 k + 1 の値に $u^{1/k}$ を掛ける。
    /// 形がとても小さいと値が 0 に落ちるので、対数で返す）
    fn ln_gamma_value(&mut self, k: f64) -> f64 {
        if k < 1.0 {
            let boost = self.next().ln() / k;
            return self.ln_gamma_value(k + 1.0) + boost;
        }
        let d = k - 1.0 / 3.0;
        let c = 1.0 / (9.0 * d).sqrt();
        loop {
            let x = self.normal();
            let t = 1.0 + c * x;
            let u = self.next();
            if t > 0.0 {
                let v = t * t * t;
                if u.ln() < 0.5 * x * x + d - d * v + d * v.ln() {
                    return d.ln() + v.ln();
                }
            }
        }
    }
}

/// $\ln\Gamma(x)$（x > 0。10 以上まで上げてからスターリングの級数。相対誤差 $10^{-15}$ ほど）
pub fn ln_gamma(x: f64) -> f64 {
    let (mut x, mut shift) = (x, 0.0);
    while x < 10.0 {
        shift += x.ln();
        x += 1.0;
    }
    let r = 1.0 / (x * x);
    let series = (1.0 / 12.0 - r * (1.0 / 360.0 - r * (1.0 / 1260.0 - r * (1.0 / 1680.0 - r * (1.0 / 1188.0 - r * 691.0 / 360360.0))))) / x;
    (x - 0.5) * x.ln() - x + 0.5 * TAU.ln() + series - shift
}

impl Dist {
    /// 母数が範囲の中か。外なら、直し方の分かる誤りの文
    pub fn check(&self) -> Result<(), String> {
        let ok = |good: bool, text: String| if good { Ok(()) } else { Err(text) };
        match *self {
            Dist::Normal { mean, var } => ok(mean.is_finite() && var.is_finite() && var >= 0.0, format!("正規分布 N(平均, 分散) の分散は 0 以上にしてください（今は {var}）")),
            Dist::Uniform { a, b } => ok(a.is_finite() && b.is_finite() && a < b, format!("一様分布 U(a, b) は a < b にしてください（今は {a} と {b}）")),
            Dist::Exp { rate } => ok(rate.is_finite() && rate > 0.0, format!("指数分布 Exp(λ) の λ は正の数にしてください（今は {rate}。平均は 1/λ）")),
            Dist::Gamma { k, theta } => {
                ok(k.is_finite() && theta.is_finite() && k > 0.0 && theta > 0.0, format!("ガンマ分布 Gamma(k, θ) の k と θ は正の数にしてください（今は {k} と {theta}。平均は kθ）"))
            }
            Dist::Beta { a, b } => ok(a.is_finite() && b.is_finite() && a > 0.0 && b > 0.0, format!("ベータ分布 Beta(a, b) の a と b は正の数にしてください（今は {a} と {b}）")),
            Dist::Binomial { n, p } => {
                ok(n.is_finite() && n >= 0.0 && n.fract() == 0.0, format!("二項分布 Bin(n, p) の n は 0 以上の整数にしてください（今は {n}）"))?;
                ok((0.0..=1.0).contains(&p), format!("二項分布 Bin(n, p) の p は 0 から 1 の間にしてください（今は {p}）"))
            }
            Dist::Poisson { rate } => ok(rate.is_finite() && rate >= 0.0, format!("ポアソン分布 Poisson(λ) の λ は 0 以上にしてください（今は {rate}）")),
        }
    }

    /// 整数の値だけを取る分布か
    pub fn discrete(&self) -> bool {
        matches!(self, Dist::Binomial { .. } | Dist::Poisson { .. })
    }

    pub fn mean(&self) -> f64 {
        match *self {
            Dist::Normal { mean, .. } => mean,
            Dist::Uniform { a, b } => 0.5 * (a + b),
            Dist::Exp { rate } => 1.0 / rate,
            Dist::Gamma { k, theta } => k * theta,
            Dist::Beta { a, b } => a / (a + b),
            Dist::Binomial { n, p } => n * p,
            Dist::Poisson { rate } => rate,
        }
    }

    pub fn var(&self) -> f64 {
        match *self {
            Dist::Normal { var, .. } => var,
            Dist::Uniform { a, b } => (b - a) * (b - a) / 12.0,
            Dist::Exp { rate } => 1.0 / (rate * rate),
            Dist::Gamma { k, theta } => k * theta * theta,
            Dist::Beta { a, b } => a * b / ((a + b) * (a + b) * (a + b + 1.0)),
            Dist::Binomial { n, p } => n * p * (1.0 - p),
            Dist::Poisson { rate } => rate,
        }
    }

    /// 密度（整数の値だけの分布では、その値になる確率）
    pub fn pdf(&self, x: f64) -> f64 {
        match *self {
            Dist::Normal { mean, var } => (-(x - mean) * (x - mean) / (2.0 * var)).exp() / (TAU * var).sqrt(),
            Dist::Uniform { a, b } => if (a..=b).contains(&x) { 1.0 / (b - a) } else { 0.0 },
            Dist::Exp { rate } => if x >= 0.0 { rate * (-rate * x).exp() } else { 0.0 },
            Dist::Gamma { k, theta } => match x {
                x if x > 0.0 => ((k - 1.0) * (x / theta).ln() - x / theta - ln_gamma(k)).exp() / theta,
                x if x < 0.0 || k > 1.0 => 0.0,
                _ if k == 1.0 => 1.0 / theta,
                _ => f64::INFINITY,
            },
            Dist::Beta { a, b } => {
                if !(0.0..=1.0).contains(&x) {
                    return 0.0;
                }
                // 端では 0·ln 0 を 0 とみる（a = 1 なら端の値は有限）
                let part = |c: f64, v: f64| if c == 1.0 { 0.0 } else { (c - 1.0) * v.ln() };
                (part(a, x) + part(b, 1.0 - x) + ln_gamma(a + b) - ln_gamma(a) - ln_gamma(b)).exp()
            }
            Dist::Binomial { n, p } => {
                if x < 0.0 || x > n || x.fract() != 0.0 {
                    return 0.0;
                }
                let part = |c: f64, v: f64| if c == 0.0 { 0.0 } else { c * v.ln() };
                (ln_gamma(n + 1.0) - ln_gamma(x + 1.0) - ln_gamma(n - x + 1.0) + part(x, p) + part(n - x, 1.0 - p)).exp()
            }
            Dist::Poisson { rate } => {
                if x < 0.0 || x.fract() != 0.0 {
                    return 0.0;
                }
                let part = if x == 0.0 { 0.0 } else { x * rate.ln() };
                (part - rate - ln_gamma(x + 1.0)).exp()
            }
        }
    }

    /// 標本 1 つ
    pub fn sample(&self, d: &mut Draws) -> f64 {
        if self.check().is_err() {
            return f64::NAN;
        }
        match *self {
            Dist::Normal { mean, var } => mean + var.sqrt() * d.normal(),
            Dist::Uniform { a, b } => a + (b - a) * d.next(),
            Dist::Exp { rate } => -d.next().ln() / rate,
            Dist::Gamma { k, theta } => theta * d.ln_gamma_value(k).exp(),
            // G₁/(G₁ + G₂) を対数で（a, b がとても小さいと、両方が 0 に落ちて 0/0 になる）
            Dist::Beta { a, b } => {
                let (g, h) = (d.ln_gamma_value(a), d.ln_gamma_value(b));
                1.0 / (1.0 + (h - g).exp())
            }
            Dist::Binomial { .. } | Dist::Poisson { .. } => self.whole(d),
        }
    }

    /// 整数の値の標本: いちばん出やすい値から外側へ、確率を足していって、一様な数を超えた所の値（歩数は標準偏差ほど）
    fn whole(&self, d: &mut Draws) -> f64 {
        let (sd, last) = (self.var().sqrt(), if let Dist::Binomial { n, .. } = *self { n } else { f64::INFINITY });
        if sd == 0.0 {
            return self.mean();
        }
        // 標準偏差が 1 万を超えたら、ゆがみまで直した正規分布を丸める（累積の誤差は 1/σ² = 10⁻⁸ ほどで、標本では見分けられない）
        if sd > 1e4 {
            let z = d.normal();
            let skew = if let Dist::Binomial { p, .. } = *self { (1.0 - 2.0 * p) / sd } else { 1.0 / sd };
            return (self.mean() + sd * (z + skew * (z * z - 1.0) / 6.0)).round().clamp(0.0, last);
        }
        // 隣の値の確率との比 P(k + 1)/P(k)
        let ratio = |k: f64| match *self {
            Dist::Binomial { n, p } => (n - k) / (k + 1.0) * p / (1.0 - p),
            Dist::Poisson { rate } => rate / (k + 1.0),
            _ => 0.0,
        };
        let mode = self.mean().floor().min(last);
        let top = self.pdf(mode);
        let mut rest = d.next() - top;
        let (mut lo, mut hi, mut below, mut above) = (mode, mode, top, top);
        while rest > 0.0 {
            above = if hi < last { above * ratio(hi) } else { 0.0 };
            below = if lo > 0.0 { below / ratio(lo - 1.0) } else { 0.0 };
            if above == 0.0 && below == 0.0 {
                // 足し算の丸めで 1 に届かなかった
                return mode;
            }
            hi += 1.0;
            rest -= above;
            if rest <= 0.0 {
                return hi;
            }
            lo -= 1.0;
            rest -= below;
            if rest <= 0.0 {
                return lo;
            }
        }
        mode
    }
}

/// 自分の密度の、累積の表（合計を 1 に直したもの）
#[derive(Debug, Clone)]
pub struct Density {
    /// 重さのある小さな区間（左から順）
    cells: Vec<Cell>,
    /// 直す前の合計（「割った数」）
    pub total: f64,
    /// 平均・分散（有限にならなければ `NaN`）
    pub mean: f64,
    pub var: f64,
}

#[derive(Debug, Clone, Copy)]
struct Cell {
    a: f64,
    b: f64,
    /// 左端までの累積と、右端までの累積
    from: f64,
    to: f64,
    /// 中の密度の傾き（$-1$〜$1$。左半分の重さに合わせた 1 次式）
    slope: f64,
}

/// 自分の密度を読めなかったわけ
#[derive(Debug, Clone, PartialEq)]
pub enum DensityError {
    /// x での値が負
    Negative(f64),
    /// 合計が有限にならない
    Infinite,
    /// どこでも 0
    Zero,
}

/// 15 点のガウス・クロンロッド（節点・重み・中の 7 点のガウスの重み）
const NODES: [f64; 8] = [0.991455371120812639206854697526329, 0.949107912342758524526189684047851, 0.864864423359769072789712788640926, 0.741531185599394439863864773280788, 0.586087235467691130294144838258730, 0.405845151377397166906606412076961, 0.207784955007898467600689403773245, 0.0];
const KRONROD: [f64; 8] = [0.022935322010529224963732008058970, 0.063092092629978553290700663189204, 0.104790010322250183839876322541518, 0.140653259715525918745189590510238, 0.169004726639267902826583426598550, 0.190350578064785409913256402421014, 0.204432940075298892414161999234649, 0.209482141084727828012999174891714];
const GAUSS: [f64; 4] = [0.129484966168869693270611432679082, 0.279705391489276667901467771423780, 0.381830050505118944950369775488975, 0.417959183673469387755102040816327];

/// 区間 1 つの積分: 重さ・誤差・$xf$・$x^2f$ の積分・無限大になった節点の数
#[derive(Clone, Copy)]
struct Piece {
    a: f64,
    b: f64,
    mass: f64,
    error: f64,
    first: f64,
    second: f64,
    infinite: usize,
}

/// 区間ごとの積分をまとめて。値の無い所（`NaN`）は 0 とみる
fn integrate(spans: &[(f64, f64)], f: &dyn Fn(&[f64], &mut [f64])) -> Result<Vec<Piece>, DensityError> {
    let mut xs = Vec::with_capacity(15 * spans.len());
    for &(a, b) in spans {
        let (c, h) = (0.5 * a + 0.5 * b, 0.5 * b - 0.5 * a);
        xs.extend((0..15).map(|k| if k < 8 { c - h * NODES[k] } else { c + h * NODES[14 - k] }));
    }
    let mut ys = vec![0.0; xs.len()];
    f(&xs, &mut ys);
    let peak = ys.iter().copied().filter(|y| y.is_finite()).fold(0.0f64, |m, y| m.max(y.abs()));
    let mut out = Vec::with_capacity(spans.len());
    for (k, &(a, b)) in spans.iter().enumerate() {
        let h = 0.5 * b - 0.5 * a;
        let mut p = Piece { a, b, mass: 0.0, error: 0.0, first: 0.0, second: 0.0, infinite: 0 };
        let mut gauss = 0.0;
        for j in 0..15 {
            let (x, y) = (xs[15 * k + j], ys[15 * k + j]);
            if y < -1e-12 * peak {
                return Err(DensityError::Negative(x));
            }
            if y.is_nan() || y <= 0.0 {
                continue;
            }
            if y.is_infinite() {
                p.infinite += 1;
                continue;
            }
            let i = j.min(14 - j);
            let w = KRONROD[i] * h * y;
            p.mass += w;
            p.first += w * x;
            p.second += w * x * x;
            if i % 2 == 1 {
                gauss += GAUSS[i / 2] * h * y;
            }
        }
        p.error = (p.mass - gauss).abs();
        out.push(p);
    }
    Ok(out)
}

impl Density {
    /// 密度 `f`（まとめて計算する関数。0 以上。値の無い所は 0 とみる）から表を作る。
    /// 実数の全部を、2 倍ずつの区間から始めて、誤差の大きい所・重い所を半分にしていく（表示範囲には依らない）
    pub fn new(f: &dyn Fn(&[f64], &mut [f64])) -> Result<Density, DensityError> {
        // 0 から離れるほど広い区間。よく使う大きさ（1/16〜2²⁰）の所は 64 等分して、狭い山も見つける
        let mut edges = vec![0.0];
        for e in -1000..1022 {
            let parts = if (-4..20).contains(&e) { 64 } else { 1 };
            let base = 2f64.powi(e);
            edges.extend((0..parts).map(|k| base * (1.0 + k as f64 / parts as f64)));
        }
        edges.push(2f64.powi(1022));
        let mut spans: Vec<(f64, f64)> = edges.windows(2).rev().map(|w| (-w[1], -w[0])).collect();
        spans.extend(edges.windows(2).map(|w| (w[0], w[1])));
        let mut done: Vec<Piece> = Vec::new();
        let mut work = integrate(&spans, f)?;
        let narrow = |p: &Piece| p.b - p.a <= 1e-15 * p.a.abs().max(p.b.abs()) || p.b - p.a < 1e-300;
        let sum = |a: &[Piece], b: &[Piece]| a.iter().chain(b).map(|p| p.mass).sum::<f64>();
        for _ in 0..64 {
            // 全部の節点で無限大の区間があれば、合計は有限でない
            if work.iter().any(|p| p.infinite == 15) {
                return Err(DensityError::Infinite);
            }
            let total = sum(&done, &work);
            if !total.is_finite() {
                return Err(DensityError::Infinite);
            }
            let heavy = total / 4096.0;
            let split: Vec<(f64, f64)> = work
                .iter()
                .filter(|p| !narrow(p) && (p.infinite > 0 || p.error > 1e-13 * total || p.mass > heavy))
                .flat_map(|p| {
                    let c = 0.5 * p.a + 0.5 * p.b;
                    [(p.a, c), (c, p.b)]
                })
                .collect();
            done.extend(work.iter().filter(|p| narrow(p) || !(p.infinite > 0 || p.error > 1e-13 * total || p.mass > heavy)));
            if split.is_empty() {
                work.clear();
                break;
            }
            work = integrate(&split, f)?;
        }
        done.append(&mut work);
        done.sort_by(|p, q| p.a.total_cmp(&q.a));
        done.retain(|p| p.mass > 0.0 || p.infinite > 0);
        let total: f64 = done.iter().map(|p| p.mass).sum();
        if total <= 0.0 {
            return Err(DensityError::Zero);
        }
        // 限りなく遠く・0 のすぐそばの、いちばん外の 12 % の桁にまだ 1 % 残っていれば（1/x など）、合計は有限でない。桁は、密度が 0 でない所で数える
        // （1/(1 + x²) は x² があふれる 2⁵¹² で 0 になるので、決まった桁で見ると見落とす）。
        // ほかの所の発散（1/|x − 1| など）は、半分にし続けても誤差が減らない
        let size = |p: &Piece| p.a.abs().max(p.b.abs()).log2();
        let (low, high) = done.iter().map(size).fold((0.0f64, 0.0f64), |(l, h), e| (l.min(e), h.max(e)));
        let edge = |weight: &dyn Fn(&Piece) -> f64| {
            let all: f64 = done.iter().map(weight).sum();
            let outside = |e: f64| (high > 200.0 && e > 0.88 * high) || (low < -200.0 && e < 0.88 * low);
            let far: f64 = done.iter().filter(|p| outside(size(p))).map(weight).sum();
            !all.is_finite() || far > 0.01 * all
        };
        if !total.is_finite() || edge(&|p| p.mass) || done.iter().map(|p| p.error).sum::<f64>() > 1e-3 * total {
            return Err(DensityError::Infinite);
        }
        let mean = if edge(&|p| p.first.abs()) { f64::NAN } else { done.iter().map(|p| p.first).sum::<f64>() / total };
        let second = done.iter().map(|p| p.second).sum::<f64>() / total;
        // 分散は、平均のまわりで足し直す（平均が大きいときの桁落ちを防ぐ）
        let var = if mean.is_nan() || !second.is_finite() || edge(&|p| p.second) {
            f64::NAN
        } else {
            done.iter().map(|p| p.second - 2.0 * mean * p.first + mean * mean * p.mass).sum::<f64>().max(0.0) / total
        };
        // 区間の中は 1 次式: 左半分の重さに合わせる
        let halves: Vec<(f64, f64)> = done.iter().map(|p| (p.a, 0.5 * p.a + 0.5 * p.b)).collect();
        let left = integrate(&halves, f)?;
        let mut from = 0.0;
        let last = done.len();
        let cells = done
            .iter()
            .zip(left)
            .enumerate()
            .map(|(k, (p, l))| {
                let to = if k + 1 == last { 1.0 } else { from + p.mass / total };
                let q = if p.mass > 0.0 { l.mass / p.mass } else { 0.5 };
                let c = Cell { a: p.a, b: p.b, from, to, slope: (2.0 - 4.0 * q).clamp(-1.0, 1.0) };
                from = to;
                c
            })
            .collect();
        Ok(Density { cells, total, mean, var })
    }

    /// 累積 $P(X \le x)$
    pub fn cdf(&self, x: f64) -> f64 {
        if x.is_nan() {
            return f64::NAN;
        }
        let k = self.cells.partition_point(|c| c.b <= x);
        match self.cells.get(k) {
            None => 1.0,
            Some(c) if x <= c.a => c.from,
            Some(c) => {
                let t = (x - c.a) / (c.b - c.a);
                c.from + (c.to - c.from) * (t + c.slope * (t * t - t))
            }
        }
    }

    /// 累積が u になる値（累積の逆）
    pub fn quantile(&self, u: f64) -> f64 {
        let k = self.cells.partition_point(|c| c.to < u).min(self.cells.len() - 1);
        let c = &self.cells[k];
        let r = if c.to > c.from { ((u - c.from) / (c.to - c.from)).clamp(0.0, 1.0) } else { 0.5 };
        // s t² + (1 − s) t = r を桁の落ちない形で解く
        let (s, m) = (c.slope, 1.0 - c.slope);
        let root = (m * m + 4.0 * s * r).max(0.0).sqrt();
        let t = if m + root > 0.0 { 2.0 * r / (m + root) } else { 0.0 };
        (c.a + (c.b - c.a) * t.clamp(0.0, 1.0)).clamp(c.a, c.b)
    }

    /// 標本 1 つ
    pub fn sample(&self, d: &mut Draws) -> f64 {
        self.quantile(d.next())
    }
}

/// 有限個の値（等しい確率）か、並べ替えた標本: `v` 以下（`strict` なら `v` より小さい）の割合。`sorted` は小さい順
pub fn share_below(sorted: &[f64], v: f64, strict: bool) -> f64 {
    if v.is_nan() || sorted.is_empty() {
        return f64::NAN;
    }
    sorted.partition_point(|s| if strict { *s < v } else { *s <= v }) as f64 / sorted.len() as f64
}

/// 標準正規の密度（テストと、束の幅の目安に使う）
pub fn normal_density(z: f64) -> f64 {
    (-0.5 * z * z).exp() / (2.0 * PI).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Dist; 16] = [
        Dist::Normal { mean: 0.0, var: 1.0 },
        Dist::Normal { mean: -3.0, var: 6.25 },
        Dist::Uniform { a: -2.0, b: 5.0 },
        Dist::Exp { rate: 2.5 },
        Dist::Gamma { k: 4.5, theta: 2.0 },
        Dist::Gamma { k: 0.3, theta: 1.0 },
        Dist::Beta { a: 2.0, b: 5.0 },
        Dist::Beta { a: 0.5, b: 0.5 },
        Dist::Binomial { n: 10.0, p: 0.3 },
        Dist::Binomial { n: 1000.0, p: 0.97 },
        Dist::Binomial { n: 1.0, p: 0.5 },
        Dist::Poisson { rate: 0.7 },
        Dist::Poisson { rate: 40.0 },
        Dist::Poisson { rate: 1e9 },
        Dist::Binomial { n: 1e10, p: 0.2 },
        Dist::Beta { a: 0.01, b: 0.02 },
    ];

    fn column(d: &Dist, seed: u64, n: u64) -> Vec<f64> {
        (0..n).map(|s| d.sample(&mut Draws::new(seed, 7, 1, s))).collect()
    }

    /// 標本の平均・分散が、標準誤差の 4 倍以内（分布ごと・種 5 通り）
    #[test]
    fn means_and_variances() {
        let n = 20_000u64;
        for d in ALL {
            for seed in 1..=5 {
                let v = column(&d, seed, n);
                assert!(v.iter().all(|x| x.is_finite()), "{d:?}");
                let mean = v.iter().sum::<f64>() / n as f64;
                assert!((mean - d.mean()).abs() < 4.0 * (d.var() / n as f64).sqrt(), "{d:?} 種 {seed}: 平均 {mean}");
                let dev: Vec<f64> = v.iter().map(|x| (x - d.mean()).powi(2)).collect();
                let var = dev.iter().sum::<f64>() / n as f64;
                let se = (dev.iter().map(|q| (q - var).powi(2)).sum::<f64>() / n as f64 / n as f64).sqrt();
                assert!((var - d.var()).abs() < 4.0 * se + 1e-9 * d.var(), "{d:?} 種 {seed}: 分散 {var}（{}）", d.var());
            }
        }
    }

    #[test]
    fn densities_add_up_and_match_known_values() {
        // 手計算: N(0,1) の 0 は 1/√(2π)、Gamma(3, 2) の 4 は 4²e⁻²/(2³·2!) = e⁻²、Beta(2, 3) の 1/2 は 12·(1/2)(1/4) = 1.5
        assert!((Dist::Normal { mean: 0.0, var: 1.0 }.pdf(0.0) - 0.3989422804014327).abs() < 1e-15);
        assert!((Dist::Gamma { k: 3.0, theta: 2.0 }.pdf(4.0) - (-2f64).exp()).abs() < 1e-14);
        assert!((Dist::Beta { a: 2.0, b: 3.0 }.pdf(0.5) - 1.5).abs() < 1e-13);
        // Bin(10, 0.3) の 3 は 120·0.027·0.7⁷、Poisson(2) の 3 は 8/6·e⁻²
        assert!((Dist::Binomial { n: 10.0, p: 0.3 }.pdf(3.0) - 120.0 * 0.027 * 0.7f64.powi(7)).abs() < 1e-14);
        assert!((Dist::Poisson { rate: 2.0 }.pdf(3.0) - 8.0 / 6.0 * (-2f64).exp()).abs() < 1e-14);
        for d in [Dist::Binomial { n: 1000.0, p: 0.97 }, Dist::Poisson { rate: 40.0 }] {
            let s: f64 = (0..=1000).map(|k| d.pdf(k as f64)).sum();
            assert!((s - 1.0).abs() < 1e-11, "{d:?} {s}");
        }
        assert!((ln_gamma(0.5) - PI.sqrt().ln()).abs() < 1e-14 && ln_gamma(1.0).abs() < 1e-14 && (ln_gamma(11.0) - 3628800f64.ln()).abs() < 1e-13);
    }

    /// 整数の値の分布は、値ごとの割合も合う（いちばん出やすい値から外へ探す道の取り違えを見つける）
    #[test]
    fn whole_numbers_have_the_right_shares() {
        let n = 50_000u64;
        for d in [Dist::Binomial { n: 10.0, p: 0.3 }, Dist::Poisson { rate: 3.7 }, Dist::Binomial { n: 5.0, p: 0.9 }] {
            let v = column(&d, 11, n);
            for k in 0..=10 {
                let (p, share) = (d.pdf(k as f64), v.iter().filter(|x| **x == k as f64).count() as f64 / n as f64);
                assert!((share - p).abs() < 4.5 * (p * (1.0 - p) / n as f64).sqrt() + 1e-12, "{d:?} {k}: {share} と {p}");
            }
        }
    }

    #[test]
    fn wrong_parameters_are_errors() {
        for (d, word) in [
            (Dist::Normal { mean: 0.0, var: -1.0 }, "分散"),
            (Dist::Uniform { a: 1.0, b: 0.0 }, "a < b"),
            (Dist::Exp { rate: 0.0 }, "正の数"),
            (Dist::Gamma { k: -1.0, theta: 1.0 }, "正の数"),
            (Dist::Beta { a: 1.0, b: 0.0 }, "正の数"),
            (Dist::Binomial { n: 2.5, p: 0.5 }, "整数"),
            (Dist::Binomial { n: 3.0, p: 1.5 }, "0 から 1"),
            (Dist::Poisson { rate: -1.0 }, "0 以上"),
        ] {
            assert!(d.check().unwrap_err().contains(word), "{d:?}");
            assert!(d.sample(&mut Draws::new(1, 1, 1, 1)).is_nan());
        }
        // 端の値
        assert_eq!(Dist::Normal { mean: 2.0, var: 0.0 }.sample(&mut Draws::new(1, 1, 1, 1)), 2.0);
        assert_eq!(Dist::Binomial { n: 4.0, p: 1.0 }.sample(&mut Draws::new(1, 1, 1, 1)), 4.0);
        assert_eq!(Dist::Poisson { rate: 0.0 }.sample(&mut Draws::new(1, 1, 1, 1)), 0.0);
    }

    fn table(f: impl Fn(f64) -> f64) -> Result<Density, DensityError> {
        Density::new(&|xs, ys| xs.iter().zip(ys).for_each(|(x, y)| *y = f(*x)))
    }

    #[test]
    fn a_density_of_ones_own() {
        // x²e⁻ˣ（x ≥ 0）: 合計 Γ(3) = 2、平均 3、分散 3、累積 1 − e⁻ˣ(1 + x + x²/2)
        let d = table(|x| if x >= 0.0 { x * x * (-x).exp() } else { 0.0 }).unwrap();
        assert!((d.total - 2.0).abs() < 1e-10 && (d.mean - 3.0).abs() < 1e-9 && (d.var - 3.0).abs() < 1e-8, "{} {} {}", d.total, d.mean, d.var);
        for x in [0.1, 1.0, 2.0, 5.5, 12.0] {
            let want = 1.0 - (-x as f64).exp() * (1.0 + x + x * x / 2.0);
            assert!((d.cdf(x) - want).abs() < 1e-7, "{x}");
            assert!((d.quantile(want) - x).abs() < 1e-3, "{x}: {}", d.quantile(want));
        }
        assert_eq!((d.cdf(-1.0), d.cdf(1e9)), (0.0, 1.0));
    }

    #[test]
    fn densities_with_jumps_poles_and_long_tails() {
        // 跳び: 区間 [1/3, 2] の上の 5 → 合計 25/3、平均 7/6
        let d = table(|x| if (1.0 / 3.0..=2.0).contains(&x) { 5.0 } else { 0.0 }).unwrap();
        assert!((d.total - 25.0 / 3.0).abs() < 1e-9 && (d.mean - 7.0 / 6.0).abs() < 1e-9 && (d.cdf(1.0) - 0.4).abs() < 1e-9);
        // 端が無限大: 1/(π√(x(1−x)))。累積は (2/π)arcsin √x
        let d = table(|x| 1.0 / (PI * (x * (1.0 - x)).sqrt())).unwrap();
        assert!((d.total - 1.0).abs() < 1e-6 && (d.cdf(0.2) - 2.0 / PI * 0.2f64.sqrt().asin()).abs() < 1e-6, "{}", d.total);
        // 裾の長い 1/(1 + x²): 合計 π。平均は無い
        let d = table(|x| 1.0 / (1.0 + x * x)).unwrap();
        assert!((d.total - PI).abs() < 1e-9 && d.mean.is_nan() && d.var.is_nan() && (d.cdf(1.0) - 0.75).abs() < 1e-7);
        // 平均はあるが分散は無い: 2/x³（x ≥ 1）、平均 2
        let d = table(|x| if x >= 1.0 { 2.0 / (x * x * x) } else { 0.0 }).unwrap();
        assert!((d.mean - 2.0).abs() < 1e-8 && d.var.is_nan(), "{} {}", d.mean, d.var);
        // 離れた所の狭い山: 平均 1000
        let d = table(|x| (-(x - 1000.0) * (x - 1000.0) / 2.0).exp()).unwrap();
        assert!((d.mean - 1000.0).abs() < 1e-6 && (d.var - 1.0).abs() < 1e-5, "{} {}", d.mean, d.var);
    }

    #[test]
    fn densities_that_are_not() {
        assert!(matches!(table(|x| x.sin()), Err(DensityError::Negative(_))));
        assert_eq!(table(|x| x * x).unwrap_err(), DensityError::Infinite);
        assert_eq!(table(|_| 1.0).unwrap_err(), DensityError::Infinite);
        assert_eq!(table(|x| if x >= 1.0 { 1.0 / x } else { 0.0 }).unwrap_err(), DensityError::Infinite);
        assert_eq!(table(|x| if x.abs() < 1.0 { 1.0 / x.abs() } else { 0.0 }).unwrap_err(), DensityError::Infinite);
        assert_eq!(table(|x| if (x - 1.0).abs() < 1.0 { 1.0 / (x - 1.0).abs() } else { 0.0 }).unwrap_err(), DensityError::Infinite);
        assert_eq!(table(|x| x.exp()).unwrap_err(), DensityError::Infinite);
        assert_eq!(table(|_| 0.0).unwrap_err(), DensityError::Zero);
    }

    #[test]
    fn shares_of_sorted_values() {
        let v = [1.0, 2.0, 2.0, 5.0];
        assert_eq!([share_below(&v, 2.0, false), share_below(&v, 2.0, true), share_below(&v, 0.0, false), share_below(&v, 9.0, true)], [0.75, 0.25, 0.0, 1.0]);
    }
}
