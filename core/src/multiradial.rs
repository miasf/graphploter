//! 多変数の極限の、極座標の円の上の差の最大と、山の頂上の追跡（文書 2 `docs/plan-analysis.md` の X1。2 変数だけ）。
//!
//! 点 $(a, b)$ を中心に半径 $r$ の円を描き、円の上での $g(r, \theta) = f(a + r\cos\theta,\ b + r\sin\theta)$ と $L$ の差の最大
//! $M(r) = \max_\theta \lvert g(r, \theta) - L\rvert$ を見る。極限が $L$ であることは、$r \to 0$ で $M(r) \to 0$ になることと同じ。
//! $M(r)$ が縮まなければ、円の上に必ず $L$ から離れた点があり、それをつなぐと「違う値に近づく経路」ができる。
//!
//! - 半径は $r_j = R \cdot 2^{-j}$（$R$ は経路の標本と同じ [`multilimit::radius`]、$j = 0, \dots, 47$。経路の標本と同じ段の数にして、
//!   追った経路を経路と同じ 1 変数の判定 [`multilimit::judge_path`] にかける）
//! - 各段で、$\theta$ を 720 等分した格子の極大と、**前の段で見つけた山**の両方から、黄金分割で山の頂上を詰める。
//!   $y = x^5$ の上だけ大きい $\frac{x^5 y}{x^{10} + y^2}$ の山の幅は $r^4$ で、2 段目からは格子の間に隠れる。
//!   山は軸に（べきの形で）近づくので、向きを「いちばん近い軸の番号 $k$ と、軸からのずれ $\delta$」で表し（$\theta = k\pi/2 + \delta$。
//!   軸の近くの $\delta \approx 10^{-59}$ も丸めずに表せる）、前の段の山からは $\ln\lvert\delta\rvert$ の上で探す（山の幅は $\delta$ に比例するので、
//!   $\ln\lvert\delta\rvert$ の上では幅が変わらない）
//! - 丸めの雑音: 桁落ちのある式（$\frac{e^{x+y} - 1 - x - y}{\sqrt{x^2+y^2}}$）は、点の近くで雑音が $1/r$ で大きくなる。
//!   半径を相対 $2^{-20}$ だけずらした格子・向きを $2^{-20}$ だけずらした格子の値との差（の中央値の小さいほう）を雑音の大きさとし、
//!   それが $M(r)$ の $10^{-3}$ 倍を超えた段から先は使わない（丸めの雑音はどちらにずらしても出る。$r^2 \sin\frac{1}{r^2}$ のように半径の向きにだけ
//!   速く振動する式は、向きをずらしても値が変わらない）。
//!   $M(r) \le 10^{-13} \lvert L\rvert$（精度の下限）になった段から先も使わない（縮んだ証拠にはする）
//! - 判定: 使えた段の最後の 10 段で、$M$ の両対数の傾き $p > 0.05$ なら縮む（$M(r) \approx C r^p$）。$M(r_{j+1})/M(r_j) > 0.9$ が続けば縮まない:
//!   最後の段のいちばん高い山から、前の段の山をたどった頂上の点の列を経路として、経路と同じ 1 変数の極限を求める。
//!   2 つの条件が両方当てはまる（ゆっくり縮む $\lvert x\rvert^{0.1} \operatorname{sgn} y$ の $M \propto r^{0.1}$）ときは、追った経路の値が $L$ と違うときだけ縮まない
//! - 中身を標本ごとに計算する極限（積分・Σ。文書 2 の X4）は、同じ考えを間引いて回す（[`coarse_radial`]。48 点 × 48 段まで、
//!   山は 2 個ずつを 14 回の黄金分割で。2026-12-09）。縮んで見えても「粗く調べた」と添える。
//!   精度の下限に届くか、縮まないことがはっきりするまで段を進める（なめらかな項が速く縮む下に、縮まない細い山が隠れていることがある。#321）

use crate::eval::Program;
use crate::limit::{self, STEPS};
use crate::multilimit::{self, MultiReport, PathKind, PathResult, PathState, Verdict};
use crate::sampled::Sampler;
use num_complex::Complex64 as C;
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, LN_2, PI, TAU};

/// 半径の段の数（経路の標本と同じ）
pub const LEVELS: usize = STEPS;
/// 円の上の格子の点の数（θ を 720 等分）
pub const ANGLES: usize = 720;
/// 段ごとに残して次の段で追う山の数
const PEAKS: usize = 8;
/// 段ごとに黄金分割で詰める格子の極大の数（値の大きい順）
const GRID_PEAKS: usize = 12;
/// 黄金分割の回数（格子の間の区間 2π/360 を 5 × 10⁻¹⁵ まで、ln|δ| の区間を相対 3 × 10⁻¹² まで詰める）
const GOLDEN_STEPS: usize = 60;
/// 判定に使う、使えた段の最後の段の数
const WINDOW: usize = 10;
/// 標本ごとに計算する中身（文書 2 の X4）の、間引いた確かめ（[`coarse_radial`]）の格子の点の数と段の数の上限
pub const COARSE_ANGLES: usize = 48;
pub const COARSE_LEVELS: usize = LEVELS;
/// 間引いた確かめで、段ごとに残して次の段で追う山の数・詰める格子の極大の数・黄金分割の回数
const COARSE_PEAKS: usize = 2;
const COARSE_GRID_PEAKS: usize = 2;
const COARSE_STEPS: usize = 14;
/// 間引いた確かめで、同じ高さとみなす山の高さの違い（相対。[`highest`]）
const COARSE_TIE: f64 = 1e-6;
/// 雑音を見るための半径のずらし（相対 2⁻²⁰。点が原点でなくても、点の近くの数の刻みより大きくずらせる）と、向きのずらし（2⁻²⁰）
const WIGGLE: f64 = 1.0 / 1_048_576.0;

/// 円の上の差の最大の見え方
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RadialState {
    /// $M(r)$ が縮んで見える（$M(r) \approx C r^p$。段が少なく精度の下限に届いたときは p なし）
    Shrinks,
    /// $M(r)$ が縮まない（山の頂上を追った経路を足す）
    Stays,
    /// どちらとも言えない（使えた段が少ない・縮み方がはっきりしない）
    Unclear,
}

/// 極座標の円の上の差の最大（2 変数の極限だけ）
#[derive(Clone, Debug, PartialEq)]
pub struct Radial {
    pub state: RadialState,
    /// 比べる値 $L$（経路の値）
    pub limit: f64,
    /// $M(r) \approx C r^p$ の (C, p)（縮むときだけ。段が少なければ None）
    pub power: Option<(f64, f64)>,
    /// 段ごとの半径 $r_j$
    pub radii: Vec<f64>,
    /// 段ごとの $M(r_j)$（使えない段は格子の最大だけ）
    pub sup: Vec<f64>,
    /// 段ごとのいちばん高い山の頂上の θ（0〜2π。使えない段は NaN）
    pub tops: Vec<f64>,
    /// 初めから続く、使えた段の数
    pub usable: usize,
    /// 円の上の格子の点の数（[`ANGLES`]。標本ごとに計算する中身では [`COARSE_ANGLES`]）
    pub angles: usize,
    /// 極座標の図: 段 × [`Self::angles`] の $g - L$（段ごとに θ = 0 から。f32）
    pub grid: Vec<f32>,
    /// 追った経路の、経路の一覧の中の番号（縮まないときだけ）
    pub traced: Option<usize>,
}

impl Radial {
    /// 画面に渡す並び: `[状態 (1 縮む, 2 縮まない, 3 はっきりしない), L, p, C, 追った経路の番号 (無ければ −1), 段の数 J, 使えた段の数 U,
    /// 角の数 K, (r, M(r), 頂上の θ) × J]`（格子は [`Self::grid`] を別に渡す）
    pub fn flatten(&self) -> Vec<f64> {
        let (c, p) = self.power.unwrap_or((f64::NAN, f64::NAN));
        let code = match self.state {
            RadialState::Shrinks => 1.0,
            RadialState::Stays => 2.0,
            RadialState::Unclear => 3.0,
        };
        let mut out =
            vec![code, self.limit, p, c, self.traced.map_or(-1.0, |i| i as f64), self.radii.len() as f64, self.usable as f64, self.angles as f64];
        for j in 0..self.radii.len() {
            out.extend([self.radii[j], self.sup[j], self.tops[j]]);
        }
        out
    }

    /// 円の上の差の最大を調べていない多変数の極限（3 変数・値の無い極限）の並び
    pub fn empty_flat() -> Vec<f64> {
        vec![0.0, f64::NAN, f64::NAN, f64::NAN, -1.0, 0.0, 0.0, ANGLES as f64]
    }
}

/// 円の上の向き $\theta = k\pi/2 + \delta$（`axis` は 0〜3、$\lvert\delta\rvert \le \pi/4$ ほど）
#[derive(Clone, Copy, Debug, PartialEq)]
struct Angle {
    axis: u8,
    delta: f64,
}

impl Angle {
    /// 格子の i 番目（$\theta_i = i\pi/360$）。軸の上の向きは δ = 0 ちょうど
    fn grid(i: usize) -> Angle {
        Angle::grid_of(i, ANGLES)
    }

    /// `n` 点（4 の倍数）の格子の i 番目（$\theta_i = 2\pi i/n$）
    fn grid_of(i: usize, n: usize) -> Angle {
        let quarter = n / 4;
        let raw = (i + quarter / 2 - 1) / quarter;
        let offset = i as f64 - (quarter * raw) as f64;
        Angle { axis: (raw % 4) as u8, delta: offset * (TAU / n as f64) }
    }

    /// 単位ベクトル $(\cos\theta, \sin\theta)$（軸の回転は丸めなし）
    fn unit(self) -> [f64; 2] {
        let (s, c) = self.delta.sin_cos();
        match self.axis & 3 {
            0 => [c, s],
            1 => [-s, c],
            2 => [-c, -s],
            _ => [s, -c],
        }
    }

    /// θ（0〜2π）
    fn theta(self) -> f64 {
        (f64::from(self.axis) * FRAC_PI_2 + self.delta).rem_euclid(TAU)
    }

    /// ずれが π/4 を超えたら、近い軸で表し直す（次の段で軸の近くを細かく探せるように）
    fn normalized(self) -> Angle {
        let limit = FRAC_PI_4 * (1.0 + 1e-9);
        if self.delta > limit {
            Angle { axis: (self.axis + 1) % 4, delta: self.delta - FRAC_PI_2 }
        } else if self.delta < -limit {
            Angle { axis: (self.axis + 3) % 4, delta: self.delta + FRAC_PI_2 }
        } else {
            self
        }
    }

    /// 同じ山の頂上とみなせる向きか（同じ軸・同じ側で、ずれが相対 10⁻⁶ 以内）
    fn same_spot(self, other: Angle) -> bool {
        self.axis == other.axis
            && (self.delta == 0.0) == (other.delta == 0.0)
            && self.delta.is_sign_negative() == other.delta.is_sign_negative()
            && (self.delta - other.delta).abs() <= 1e-6 * self.delta.abs().max(other.delta.abs())
    }

}

/// 円の上の中身（$g - L$）の求め方（命令列 [`Circle`] と、標本ごと [`SampledCircle`]）
trait Probe {
    /// 比べる値 $L$
    fn limit(&self) -> f64;
    /// 位置 (r, 向き) ごとの $g - L$（実数にならない所は NaN）と、点 + ずれを丸めなしに（相対 10⁻⁶ 以内で）表せなかったか
    /// （表せない点は NaN。丸めた点は別の向きの上にあり、細い山を見失ったことに気づけないため）
    fn eval(&mut self, at: &[(f64, Angle)]) -> (Vec<f64>, Vec<bool>);
}

/// 円の上の位置の、変数ごとの列と、点 + ずれを丸めなしに表せなかったか（[`Probe::eval`]）。
/// `used`: 中身が使う変数。使わない変数の丸めは値に効かないので数えない（x² の (2, 1) で、y の 1 + r sin θ の丸めを
/// 「山を見失った」としない。#276）。どちらも使わなければ両方を見る
fn circle_points(point: [f64; 2], at: &[(f64, Angle)], used: [bool; 2]) -> ([Vec<f64>; 2], Vec<bool>) {
    let used = if used == [false, false] { [true, true] } else { used };
    let mut cols = [Vec::with_capacity(at.len()), Vec::with_capacity(at.len())];
    let mut rounded = Vec::with_capacity(at.len());
    for &(r, angle) in at {
        let u = angle.unit();
        let mut bad = false;
        let mut moved = false;
        for i in 0..2 {
            let o = r * u[i];
            let x = point[i] + o;
            let d = x - point[i];
            if used[i] {
                bad |= !x.is_finite() || (d != o && (d - o).abs() > 1e-6 * o.abs());
                moved |= d != 0.0;
            }
            cols[i].push(x);
        }
        rounded.push(bad || !moved);
    }
    (cols, rounded)
}

/// 中身を命令列にした円の上の中身
struct Circle<'a> {
    body: &'a Program,
    point: [f64; 2],
    limit: f64,
}

impl Probe for Circle<'_> {
    fn limit(&self) -> f64 {
        self.limit
    }

    fn eval(&mut self, at: &[(f64, Angle)]) -> (Vec<f64>, Vec<bool>) {
        let used = [self.body.uses_var_index(0), self.body.uses_var_index(1)];
        let (cols, rounded) = circle_points(self.point, at, used);
        let mut out = vec![C::default(); at.len()];
        self.body.eval_batch(&[&cols[0], &cols[1]], &mut out);
        let values = out.into_iter().zip(&rounded).map(|(z, &bad)| if bad { f64::NAN } else { limit::real_sample(z) - self.limit }).collect();
        (values, rounded)
    }
}

/// 黄金分割の 1 つの区間 [lo, hi]（位置 t を円の上の向きに直す方法と、比べる値）
#[derive(Clone, Copy)]
struct Search {
    r: f64,
    axis: u8,
    /// None: t が δ そのもの。Some(符号): δ = 符号 × e^t（軸の近くの山を ln|δ| の上で探す）
    log: Option<f64>,
    lo: f64,
    hi: f64,
    /// None: |g − L| の山。Some(σ): σ (g − L) の山（追った経路の符号の側に留まる）
    sign: Option<f64>,
}

impl Search {
    fn at(&self, t: f64) -> (f64, Angle) {
        let delta = self.log.map_or(t, |s| s * t.exp());
        (self.r, Angle { axis: self.axis, delta })
    }

    fn score(&self, d: f64) -> f64 {
        let s = self.sign.map_or(d.abs(), |sg| sg * d);
        if s.is_nan() { f64::NEG_INFINITY } else { s }
    }
}

/// 詰めた山の頂上
#[derive(Clone, Copy)]
struct Found {
    angle: Angle,
    value: f64,
    /// 区間の中に、点 + ずれを丸めなしに表せない所があった
    rounded: bool,
}

/// 黄金分割で、区間ごとに山の頂上を詰める（全部の区間を同じ回数ずつ進め、1 回ごとの計算を 1 つの `eval_batch` にまとめる）
fn golden(circle: &mut impl Probe, searches: &[Search], steps: usize) -> Vec<Found> {
    const G: f64 = 0.618_033_988_749_894_8;
    let n = searches.len();
    if n == 0 {
        return Vec::new();
    }
    let (mut a, mut b): (Vec<f64>, Vec<f64>) = searches.iter().map(|s| (s.lo, s.hi)).unzip();
    let mut c: Vec<f64> = (0..n).map(|i| b[i] - G * (b[i] - a[i])).collect();
    let mut d: Vec<f64> = (0..n).map(|i| a[i] + G * (b[i] - a[i])).collect();
    let first: Vec<(f64, Angle)> = (0..n).map(|i| searches[i].at(c[i])).chain((0..n).map(|i| searches[i].at(d[i]))).collect();
    let (values, rounded) = circle.eval(&first);
    let (mut fc, mut fd) = (values[..n].to_vec(), values[n..].to_vec());
    let mut lost: Vec<bool> = (0..n).map(|i| rounded[i] || rounded[n + i]).collect();
    let mut left = vec![false; n];
    for _ in 0..steps {
        let next: Vec<(f64, Angle)> = (0..n)
            .map(|i| {
                let s = &searches[i];
                left[i] = s.score(fc[i]) >= s.score(fd[i]);
                if left[i] {
                    b[i] = d[i];
                    d[i] = c[i];
                    fd[i] = fc[i];
                    c[i] = b[i] - G * (b[i] - a[i]);
                    s.at(c[i])
                } else {
                    a[i] = c[i];
                    c[i] = d[i];
                    fc[i] = fd[i];
                    d[i] = a[i] + G * (b[i] - a[i]);
                    s.at(d[i])
                }
            })
            .collect();
        let (values, rounded) = circle.eval(&next);
        for i in 0..n {
            if left[i] {
                fc[i] = values[i];
            } else {
                fd[i] = values[i];
            }
            lost[i] |= rounded[i];
        }
    }
    (0..n)
        .map(|i| {
            let s = &searches[i];
            let (t, v) = if s.score(fc[i]) >= s.score(fd[i]) { (c[i], fc[i]) } else { (d[i], fd[i]) };
            Found { angle: s.at(t).1.normalized(), value: v, rounded: lost[i] }
        })
        .collect()
}

/// 1 つの段で残した山
#[derive(Clone, Copy, Debug)]
struct Peak {
    angle: Angle,
    /// $g - L$（符号つき）
    value: f64,
    /// 前の段の山（そこから追って見つけた山。格子だけから見つけた山は None）
    parent: Option<usize>,
}
/// いちばん高い山。高さが相対 `tie`（10⁻⁹。間引いた確かめは粗く詰めるので 10⁻⁶）以内で並べば、x 軸の正の向きに近い軸・値が正・軸の正の側・前の段から追った山の順
/// いちばん高い山。高さが相対 10⁻⁹ 以内で並べば、x 軸の正の向きに近い軸・値が正・軸の正の側・前の段から追った山の順
/// （根拠の経路が「y ≈ 1.00 x^5.00（x > 0） に沿うと 0.5」のような読みやすい形になるように。追った山なら、たどれる点の列が長い）
fn highest(peaks: &[Peak], tie: f64) -> Option<usize> {
    let top = peaks.iter().map(|p| p.value.abs()).fold(f64::NEG_INFINITY, f64::max);
    (0..peaks.len())
        .filter(|&i| peaks[i].value.abs() >= top * (1.0 - tie))
        .min_by_key(|&i| (peaks[i].angle.axis, peaks[i].value < 0.0, peaks[i].angle.delta < 0.0, peaks[i].parent.is_none()))
}

/// 中央値（空なら 0）
fn median(mut v: Vec<f64>) -> f64 {
    if v.is_empty() {
        return 0.0;
    }
    v.sort_by(f64::total_cmp);
    v[v.len() / 2]
}

/// 最小二乗の直線 y ≈ a + b x の (a, b) と、残差の最大
fn line_fit(xs: &[f64], ys: &[f64]) -> (f64, f64, f64) {
    let n = xs.len() as f64;
    let (mx, my) = (xs.iter().sum::<f64>() / n, ys.iter().sum::<f64>() / n);
    let sxx: f64 = xs.iter().map(|x| (x - mx) * (x - mx)).sum();
    let sxy: f64 = xs.iter().zip(ys).map(|(x, y)| (x - mx) * (y - my)).sum();
    let b = if sxx > 0.0 { sxy / sxx } else { 0.0 };
    let a = my - b * mx;
    let worst = xs.iter().zip(ys).map(|(x, y)| (y - a - b * x).abs()).fold(0.0, f64::max);
    (a, b, worst)
}

/// 円の上の差の最大 $M(r)$ と山の追跡。`point` は近づく先、`limit` は比べる値 $L$。
/// 縮まないときは、山の頂上を追った経路（形と、経路に沿った極限）も返す
pub fn radial(body: &Program, point: [f64; 2], limit: f64) -> (Radial, Option<(PathKind, PathState)>) {
    let mut circle = Circle { body, point, limit };
    let circle = &mut circle;
    let base = multilimit::radius(&point);
    let angles: Vec<Angle> = (0..ANGLES).map(Angle::grid).collect();
    let spacing = PI / 360.0;
    let mut radii = Vec::with_capacity(LEVELS);
    let mut sup = Vec::with_capacity(LEVELS);
    let mut tops = Vec::with_capacity(LEVELS);
    let mut grid = Vec::with_capacity(LEVELS * ANGLES);
    let mut kept: Vec<Vec<Peak>> = Vec::with_capacity(LEVELS);
    let mut usable: Option<usize> = None;
    let mut reached = false;
    let mut first_count = 0;
    for j in 0..LEVELS {
        let r = base * 0.5_f64.powi(j as i32);
        let wiggled = r * (1.0 + WIGGLE);
        let turned = |a: Angle| Angle { axis: a.axis, delta: a.delta + WIGGLE };
        let at: Vec<(f64, Angle)> = angles
            .iter()
            .map(|&a| (r, a))
            .chain(angles.iter().map(|&a| (wiggled, a)))
            .chain(angles.iter().map(|&a| (r, turned(a))))
            .collect();
        let (values, _) = circle.eval(&at);
        let (d, rest) = values.split_at(ANGLES);
        let (moved, turned) = rest.split_at(ANGLES);
        grid.extend(d.iter().map(|&v| v as f32));
        let count = d.iter().filter(|v| v.is_finite()).count();
        if j == 0 {
            first_count = count;
        }
        let grid_max = d.iter().filter(|v| v.is_finite()).fold(0.0_f64, |m, v| m.max(v.abs()));
        let mut peaks: Vec<Peak> = Vec::new();
        let mut lost = false;
        if usable.is_none() {
            // 候補: 格子の |g − L| の極大（値の大きい順に GRID_PEAKS 個。前後の格子の間で詰める）と、前の段の山（ln|δ| の上で詰める）
            let mag = |i: usize| {
                let v = d[i % ANGLES];
                if v.is_finite() { v.abs() } else { -1.0 }
            };
            let mut local: Vec<usize> =
                (0..ANGLES).filter(|&i| mag(i) > 0.0 && mag(i) >= mag(i + ANGLES - 1) && mag(i) >= mag(i + 1)).collect();
            local.sort_by(|&p, &q| mag(q).total_cmp(&mag(p)));
            local.truncate(GRID_PEAKS);
            let mut searches: Vec<Search> = local
                .iter()
                .map(|&i| {
                    let a = angles[i];
                    Search { r, axis: a.axis, log: None, lo: a.delta - spacing, hi: a.delta + spacing, sign: None }
                })
                .collect();
            let mut parents: Vec<Option<usize>> = vec![None; searches.len()];
            let mut fixed: Vec<(usize, Angle)> = Vec::new();
            let prev: &[Peak] = kept.last().map_or(&[], Vec::as_slice);
            for (pi, p) in prev.iter().enumerate() {
                if p.angle.delta == 0.0 {
                    fixed.push((pi, p.angle));
                } else {
                    let ln = p.angle.delta.abs().ln();
                    searches.push(Search {
                        r,
                        axis: p.angle.axis,
                        log: Some(p.angle.delta.signum()),
                        lo: ln - 12.0 * LN_2,
                        hi: (ln + 2.0 * LN_2).min(FRAC_PI_2.ln()),
                        sign: None,
                    });
                    parents.push(Some(pi));
                }
            }
            let mut found: Vec<(Found, Option<usize>)> = golden(circle, &searches, GOLDEN_STEPS).into_iter().zip(parents).collect();
            if !fixed.is_empty() {
                let (values, rounded) = circle.eval(&fixed.iter().map(|&(_, a)| (r, a)).collect::<Vec<_>>());
                for (k, &(pi, angle)) in fixed.iter().enumerate() {
                    found.push((Found { angle, value: values[k], rounded: rounded[k] }, Some(pi)));
                }
            }
            let prev_max = if j > 0 { sup[j - 1] } else { 0.0 };
            for (f, parent) in found {
                // 前の段の目立つ山を、丸めで表せずに見失った
                if let Some(pi) = parent {
                    if f.rounded && prev[pi].value.abs() >= 0.1 * prev_max {
                        lost = true;
                    }
                }
                if !f.value.is_finite() {
                    continue;
                }
                match peaks.iter_mut().find(|p| p.angle.same_spot(f.angle)) {
                    Some(p) => {
                        if f.value.abs() > p.value.abs() {
                            p.angle = f.angle;
                            p.value = f.value;
                        }
                        if p.parent.is_none() {
                            p.parent = parent;
                        }
                    }
                    None => peaks.push(Peak { angle: f.angle, value: f.value, parent }),
                }
            }
            peaks.sort_by(|p, q| q.value.abs().total_cmp(&p.value.abs()));
            peaks.truncate(PEAKS);
        }
        let m = peaks.iter().fold(grid_max, |m, p| m.max(p.value.abs()));
        if usable.is_none() {
            let differ = |other: &[f64]| median(d.iter().zip(other).filter(|(u, v)| u.is_finite() && v.is_finite()).map(|(u, v)| (u - v).abs()).collect());
            let noise = differ(moved).min(differ(turned));
            if m.is_finite() && m <= 1e-13 * limit.abs() {
                reached = true;
                usable = Some(j);
            } else if !m.is_finite() || noise > 1e-3 * m || count < (first_count / 2).max(1) || lost {
                usable = Some(j);
            }
        }
        let good = usable.is_none();
        radii.push(r);
        sup.push(m);
        tops.push(if good { highest(&peaks, 1e-9).map_or(f64::NAN, |i| peaks[i].angle.theta()) } else { f64::NAN });
        kept.push(if good { peaks } else { Vec::new() });
    }
    let usable = usable.unwrap_or(LEVELS);
    decide(circle, Levels { radii, sup, tops, grid, kept }, usable, reached, ANGLES, false)
}

/// 段ごとに調べた結果
struct Levels {
    radii: Vec<f64>,
    sup: Vec<f64>,
    tops: Vec<f64>,
    grid: Vec<f32>,
    kept: Vec<Vec<Peak>>,
}

/// 使えた段（`usable` 段）の最後の [`WINDOW`] 段から判定し、縮まなければ山の頂上を追う。
/// `reached` は精度の下限に届いたか、`angles` は格子の点の数、`refine` は追った山を詰め直すか（間引いた確かめ。[`trace`]）
fn decide(
    circle: &mut impl Probe,
    levels: Levels,
    usable: usize,
    reached: bool,
    angles: usize,
    refine: bool,
) -> (Radial, Option<(PathKind, PathState)>) {
    let Levels { radii, sup, tops, grid, kept } = levels;
    let limit = circle.limit();
    let n = usable.min(WINDOW);
    let tail = usable - n..usable;
    let power = (n >= 4).then(|| {
        let xs: Vec<f64> = tail.clone().map(|j| radii[j].log2()).collect();
        let ys: Vec<f64> = tail.clone().map(|j| sup[j].log2()).collect();
        let (a, p, _) = line_fit(&xs, &ys);
        (a.exp2(), p)
    });
    // 比が 0.9 を超え続けても、ゆっくり縮む式（|x|^0.1 sgn y の M ∝ r^0.1。比 0.93）は p > 0.05 でもある。
    // そのときは追った経路で決める: 違う値なら縮まない（存在しない）、そうでなければ縮む
    let stays = n >= 8 && tail.clone().skip(1).all(|j| sup[j] > 0.9 * sup[j - 1]);
    let shrinking = power.is_some_and(|(_, p)| p > 0.05);
    let ridge = if stays { trace(circle, &kept, &radii, usable, refine) } else { None };
    let differs = ridge.as_ref().is_some_and(|(_, s)| matches!(*s, PathState::Value(v) if !multilimit::same(v, limit)));
    let state = if stays && (differs || !shrinking) {
        RadialState::Stays
    } else if shrinking || (reached && n < 4) {
        RadialState::Shrinks
    } else {
        RadialState::Unclear
    };
    let ridge = ridge.filter(|_| state == RadialState::Stays);
    let radial = Radial {
        state,
        limit,
        power: power.filter(|_| state == RadialState::Shrinks),
        radii,
        sup,
        tops,
        usable,
        angles,
        grid,
        traced: None,
    };
    (radial, ridge)
}

/// 山の頂上を追った経路: 最後の使えた段のいちばん高い山から、前の段の山（`parent`）をたどった点の列。
/// 半径 $r_j$ の列はたどった山の値、$1.5 r_j$ の列は前後の段の山の間を探した値で、経路と同じ 1 変数の判定にかける。
/// 形は、最後の 10 段の頂上の点 $(u, v)$（軸の向きと、それに直交する向きの成分）を $v = c\,u^m$ に合わせる
fn trace(circle: &mut impl Probe, kept: &[Vec<Peak>], radii: &[f64], usable: usize, refine: bool) -> Option<(PathKind, PathState)> {
    let last = usable.checked_sub(1)?;
    let mut index = highest(&kept[last], if refine { COARSE_TIE } else { 1e-9 })?;
    let mut chain: Vec<(usize, Peak)> = vec![(last, kept[last][index])];
    let mut j = last;
    while let Some(pi) = kept[j][index].parent {
        j -= 1;
        index = pi;
        chain.push((j, kept[j][index]));
    }
    chain.reverse();
    if chain.len() < 8 {
        return None;
    }
    if refine {
        // 間引いた確かめの山は粗く詰めただけなので、経路の値と形のために、山の周り（ln|δ| の ±ln 2）を同じ符号の側で詰め直す
        let (searches, at): (Vec<Search>, Vec<usize>) = chain
            .iter()
            .enumerate()
            .filter(|(_, (_, p))| p.angle.delta != 0.0)
            .map(|(k, &(j, p))| {
                let ln = p.angle.delta.abs().ln();
                let s = Search {
                    r: radii[j],
                    axis: p.angle.axis,
                    log: Some(p.angle.delta.signum()),
                    lo: ln - LN_2,
                    hi: (ln + LN_2).min(FRAC_PI_2.ln()),
                    sign: Some(p.value.signum()),
                };
                (s, k)
            })
            .unzip();
        for (f, k) in golden(circle, &searches, GOLDEN_STEPS).into_iter().zip(at) {
            let p = &mut chain[k].1;
            if f.rounded || !f.value.is_finite() {
                p.value = f64::NAN;
            } else if p.value.signum() * f.value >= p.value.signum() * p.value {
                p.angle = f.angle;
                p.value = f.value;
            }
        }
    }
    let mut a = vec![f64::NAN; LEVELS];
    for &(j, p) in &chain {
        a[j] = p.value + circle.limit();
    }
    // 1.5 r_j の列: r_j と r_{j−1} の山の間（無ければ r_j の山の周り）を、同じ符号の側で探す
    let top = FRAC_PI_2.ln();
    let mut searches = Vec::new();
    let mut fixed = Vec::new();
    let mut levels = Vec::new();
    for (k, &(j, p)) in chain.iter().enumerate() {
        let r = 1.5 * radii[j];
        if p.angle.delta == 0.0 {
            fixed.push((j, (r, p.angle)));
            continue;
        }
        let ln = p.angle.delta.abs().ln();
        let (lo, hi) = match chain.get(k.wrapping_sub(1)) {
            Some(&(_, q)) if k > 0 && q.angle.axis == p.angle.axis && q.angle.delta != 0.0 && q.angle.delta.signum() == p.angle.delta.signum() => {
                let lq = q.angle.delta.abs().ln();
                (ln.min(lq) - LN_2, (ln.max(lq) + LN_2).min(top))
            }
            _ => (ln - LN_2, (ln + 5.0).min(top)),
        };
        searches.push(Search { r, axis: p.angle.axis, log: Some(p.angle.delta.signum()), lo, hi, sign: Some(p.value.signum()) });
        levels.push(j);
    }
    let mut b = vec![f64::NAN; LEVELS];
    for (f, &j) in golden(circle, &searches, GOLDEN_STEPS).iter().zip(&levels) {
        if !f.rounded {
            b[j] = f.value + circle.limit();
        }
    }
    if !fixed.is_empty() {
        let (values, rounded) = circle.eval(&fixed.iter().map(|f| f.1).collect::<Vec<_>>());
        for (k, &(j, _)) in fixed.iter().enumerate() {
            if !rounded[k] {
                b[j] = values[k] + circle.limit();
            }
        }
    }
    let state = multilimit::judge_path(&a, &b).state;
    Some((shape(&chain[chain.len().saturating_sub(WINDOW)..], radii), state))
}

/// 頂上の点の列の形（[`PathKind::Traced`]）。軸と側がそろわない・べきの形に合わない（両対数の残差 > 0.05）なら c, m は NaN
fn shape(chain: &[(usize, Peak)], radii: &[f64]) -> PathKind {
    let (_, end) = chain[chain.len() - 1];
    let axis = end.angle.axis;
    let sign = if end.angle.delta < 0.0 { -1.0 } else { 1.0 };
    let unknown = PathKind::Traced { axis, sign, c: f64::NAN, m: f64::NAN };
    if chain.iter().all(|(_, p)| p.angle.axis == axis && p.angle.delta == 0.0) {
        return PathKind::Traced { axis, sign: 1.0, c: 0.0, m: 1.0 };
    }
    if chain.iter().any(|(_, p)| p.angle.axis != axis || p.angle.delta == 0.0 || (p.angle.delta < 0.0) != (sign < 0.0)) {
        return unknown;
    }
    let (us, vs): (Vec<f64>, Vec<f64>) = chain
        .iter()
        .map(|&(j, p)| {
            let (s, c) = p.angle.delta.sin_cos();
            ((radii[j] * c).ln(), (radii[j] * s.abs()).ln())
        })
        .unzip();
    let (ln_c, m, worst) = line_fit(&us, &vs);
    if worst > 0.05 || !m.is_finite() {
        return unknown;
    }
    PathKind::Traced { axis, sign, c: ln_c.exp(), m }
}

/// 比べる値 $L$: 近づいて見えるならその値、違う値なら最初に値が出た経路の値、判定できないなら判定できた経路の共通の値（どれも有限のときだけ）
fn compared(report: &MultiReport) -> Option<f64> {
    let v = match report.verdict {
        Verdict::LooksLike(v) => v,
        Verdict::Differ { a, .. } => match report.paths[a].state {
            PathState::Value(v) => v,
            _ => return None,
        },
        Verdict::Unknown => report.common()?,
        Verdict::Oscillates { .. } | Verdict::Infinite(_) => return None,
    };
    v.is_finite().then_some(v)
}

/// 2 変数の極限に円の上の差の最大を足し、判定を見直す（2.3: 「どの経路でも L に近づいて見えます」は、円の上の差の最大も縮むときだけ）:
/// - 縮まない: 山の頂上を追った経路を経路の一覧の最後に足す。その経路の値が L と違えば「存在しない」（根拠は L の経路と追った経路）。
///   違うと言えなければ、近づいて見えるとは言わない（判定できない）
/// - はっきりしない: 近づいて見えるとは言わない（判定できない）
/// - 経路で違う値が見つかっている（存在しない）ときは、判定は変えない（図と、追った経路を足すだけ）
pub(crate) fn add_radial(report: &mut MultiReport, body: &Program) {
    let Some(limit) = compared(report) else { return };
    let (radial, ridge) = radial(body, [report.point[0], report.point[1]], limit);
    apply_radial(report, radial, ridge, limit);
}

/// 標本ごとに中身を計算する円の上の中身（文書 2 の X4 の、間引いた確かめ）。計算量・時間の上限に届いたら `stopped` にし、
/// それからの値は NaN
struct SampledCircle<'s, S: Sampler> {
    sampler: &'s mut S,
    point: [f64; 2],
    limit: f64,
    deadline: f64,
    stopped: bool,
}

impl<S: Sampler> Probe for SampledCircle<'_, S> {
    fn limit(&self) -> f64 {
        self.limit
    }

    fn eval(&mut self, at: &[(f64, Angle)]) -> (Vec<f64>, Vec<bool>) {
        // 標本ごとの中身は、どの変数を使うか分からないので両方を見る
        let (cols, rounded) = circle_points(self.point, at, [true, true]);
        let mut values = vec![f64::NAN; at.len()];
        if self.stopped || crate::timing::now_ms() > self.deadline {
            self.stopped = true;
            return (values, rounded);
        }
        // 使えない位置（丸められる点・点そのもの）は計算しない
        let keep: Vec<Vec<f64>> = cols.iter().map(|c| c.iter().zip(&rounded).filter(|p| !*p.1).map(|p| *p.0).collect()).collect();
        if keep[0].is_empty() {
            return (values, rounded);
        }
        match self.sampler.sample(&keep) {
            Ok(Some(ys)) => {
                let mut ys = ys.into_iter();
                for (v, &bad) in values.iter_mut().zip(&rounded) {
                    if !bad {
                        *v = ys.next().unwrap_or(f64::NAN) - self.limit;
                    }
                }
            }
            // 計算量の上限・経路では出なかった誤り: 円の上の確かめをやめる（調べた段だけで判定する）
            _ => self.stopped = true,
        }
        (values, rounded)
    }
}

/// 2 つの山が同じとみなせるか（間引いた確かめの粗い詰め方の幅: 同じ軸・同じ側で、ln|δ| の差が 0.02 以内）
fn near(a: Angle, b: Angle) -> bool {
    a.axis == b.axis
        && (a.delta == 0.0) == (b.delta == 0.0)
        && (a.delta == 0.0 || (a.delta.is_sign_negative() == b.delta.is_sign_negative() && (a.delta.abs().ln() - b.delta.abs().ln()).abs() <= 0.02))
}

/// 間引いた円の上の確かめ（標本ごとに計算する中身。文書 2 の X4）: 格子 [`COARSE_ANGLES`] 点 × 段 [`COARSE_LEVELS`] まで、
/// 段ごとに格子の極大 2 個と前の段の山 2 個だけを [`COARSE_STEPS`] 回の黄金分割で詰める（[`radial`] は 720 点 × 48 段、山 8 個を 60 回）。
/// 前の段の山は、その前の段からの ln|δ| の動きで次の位置を見込み、その周り ±1.5 ln 2 を探す。
/// 丸めの雑音（半径・向きをずらした格子）は見ない代わりに、$M(r)$ が最初の段の $10^{-11}$ 倍・$10^{-13}\lvert L\rvert$ 以下になったら
/// 精度の下限とする。段は、精度の下限に届く・縮まないことがはっきりする（最後の [`WINDOW`] 段が続けて 0.9 倍より遅くしか縮まない）・
/// 使えない段になる・[`COARSE_LEVELS`] 段を調べ終えるまで進める（#321: 速く縮んだら 4 段でやめていたので、$10(x^2+y^2)$ が縮む下の
/// 高さ $5 \times 10^{-4}$ の細い山（$y = x^4$）を見落とし、「0 に近づいて見えます」と言っていた）。
/// 計算量・時間の上限でその前に止まったら、縮むとは言わない（はっきりしない）
fn coarse_radial(circle: &mut SampledCircle<impl Sampler>) -> (Radial, Option<(PathKind, PathState)>) {
    let point = circle.point;
    let limit = circle.limit;
    let base = multilimit::radius(&point);
    let angles: Vec<Angle> = (0..COARSE_ANGLES).map(|i| Angle::grid_of(i, COARSE_ANGLES)).collect();
    let spacing = TAU / COARSE_ANGLES as f64;
    let top = FRAC_PI_2.ln();
    let mut levels = Levels { radii: Vec::new(), sup: Vec::new(), tops: Vec::new(), grid: Vec::new(), kept: Vec::new() };
    let mut usable: Option<usize> = None;
    let mut reached = false;
    let mut first_count = 0;
    // 精度の下限に届いた・縮まないことがはっきりした・使えない段になった・全部の段を調べた（計算量・時間の上限で止まっていない）
    let mut complete = false;
    for j in 0..COARSE_LEVELS {
        let r = base * 0.5_f64.powi(j as i32);
        let (d, _) = circle.eval(&angles.iter().map(|&a| (r, a)).collect::<Vec<_>>());
        if circle.stopped {
            break;
        }
        let count = d.iter().filter(|v| v.is_finite()).count();
        if j == 0 {
            first_count = count;
        }
        let grid_max = d.iter().filter(|v| v.is_finite()).fold(0.0_f64, |m, v| m.max(v.abs()));
        // 候補: 格子の |g − L| の極大（大きい順に 2 個）と、前の段の山
        let mag = |i: usize| {
            let v = d[i % COARSE_ANGLES];
            if v.is_finite() { v.abs() } else { -1.0 }
        };
        let mut local: Vec<usize> = (0..COARSE_ANGLES)
            .filter(|&i| mag(i) > 0.0 && mag(i) >= mag(i + COARSE_ANGLES - 1) && mag(i) >= mag(i + 1))
            .collect();
        local.sort_by(|&p, &q| mag(q).total_cmp(&mag(p)));
        local.truncate(COARSE_GRID_PEAKS);
        let mut searches: Vec<Search> = local
            .iter()
            .map(|&i| {
                let a = angles[i];
                Search { r, axis: a.axis, log: None, lo: a.delta - spacing, hi: a.delta + spacing, sign: None }
            })
            .collect();
        let mut parents: Vec<Option<usize>> = vec![None; searches.len()];
        let mut fixed: Vec<(usize, Angle)> = Vec::new();
        let prev: &[Peak] = levels.kept.last().map_or(&[], Vec::as_slice);
        for (pi, p) in prev.iter().enumerate() {
            if p.angle.delta == 0.0 {
                fixed.push((pi, p.angle));
                continue;
            }
            let ln = p.angle.delta.abs().ln();
            // その前の段の山から同じ軸・同じ側で来ていれば、同じだけ動くと見込む
            let before = p.parent.and_then(|q| levels.kept.get(j.wrapping_sub(2)).and_then(|k| k.get(q))).filter(|q| {
                q.angle.axis == p.angle.axis && q.angle.delta != 0.0 && q.angle.delta.is_sign_negative() == p.angle.delta.is_sign_negative()
            });
            let (lo, hi) = match before {
                Some(q) => {
                    let next = 2.0 * ln - q.angle.delta.abs().ln();
                    (next - 1.5 * LN_2, next + 1.5 * LN_2)
                }
                None => (ln - 6.0 * LN_2, ln + 2.0 * LN_2),
            };
            searches.push(Search { r, axis: p.angle.axis, log: Some(p.angle.delta.signum()), lo, hi: hi.min(top), sign: None });
            parents.push(Some(pi));
        }
        let mut found: Vec<(Found, Option<usize>)> = golden(circle, &searches, COARSE_STEPS).into_iter().zip(parents).collect();
        if !fixed.is_empty() {
            let (values, rounded) = circle.eval(&fixed.iter().map(|&(_, a)| (r, a)).collect::<Vec<_>>());
            for (k, &(pi, angle)) in fixed.iter().enumerate() {
                found.push((Found { angle, value: values[k], rounded: rounded[k] }, Some(pi)));
            }
        }
        if circle.stopped {
            break;
        }
        let prev_max = levels.sup.last().copied().unwrap_or(0.0);
        let mut lost = false;
        let mut peaks: Vec<Peak> = Vec::new();
        for (f, parent) in found {
            if let Some(pi) = parent {
                if f.rounded && prev[pi].value.abs() >= 0.1 * prev_max {
                    lost = true;
                }
            }
            if !f.value.is_finite() {
                continue;
            }
            match peaks.iter_mut().find(|p| near(p.angle, f.angle)) {
                Some(p) => {
                    if f.value.abs() > p.value.abs() {
                        p.angle = f.angle;
                        p.value = f.value;
                    }
                    if p.parent.is_none() {
                        p.parent = parent;
                    }
                }
                None => peaks.push(Peak { angle: f.angle, value: f.value, parent }),
            }
        }
        peaks.sort_by(|p, q| q.value.abs().total_cmp(&p.value.abs()));
        peaks.truncate(COARSE_PEAKS);
        let m = peaks.iter().fold(grid_max, |m, p| m.max(p.value.abs()));
        let first = levels.sup.first().copied().unwrap_or(m);
        if m.is_finite() && (m <= 1e-13 * limit.abs() || m <= 1e-11 * first) {
            reached = true;
            usable = Some(j);
        } else if !m.is_finite() || count < (first_count / 2).max(1) || lost {
            usable = Some(j);
        }
        let good = usable.is_none();
        levels.radii.push(r);
        levels.sup.push(m);
        levels.tops.push(if good { highest(&peaks, COARSE_TIE).map_or(f64::NAN, |i| peaks[i].angle.theta()) } else { f64::NAN });
        levels.grid.extend(d.iter().map(|&v| v as f32));
        levels.kept.push(if good { peaks } else { Vec::new() });
        let sup = &levels.sup;
        let flat = j + 1 >= WINDOW && (j + 2 - WINDOW..=j).all(|k| sup[k] > 0.9 * sup[k - 1]);
        if !good || flat || j + 1 == COARSE_LEVELS {
            complete = true;
            break;
        }
    }
    let usable = usable.unwrap_or(levels.radii.len());
    let (mut radial, ridge) = decide(circle, levels, usable, reached, COARSE_ANGLES, true);
    if !complete && radial.state == RadialState::Shrinks {
        radial.state = RadialState::Unclear;
        radial.power = None;
    }
    (radial, ridge)
}

/// 標本ごとに計算する 2 変数の極限（文書 2 の X4）に、間引いた円の上の確かめ（[`coarse_radial`]）を足し、判定を見直す。
/// 調べるのは経路で「近づいて見える」ときだけ（違う値・振動が見つかった・打ち切った判定は変わらないので、計算を足さない）。
/// 計算量は経路の残り（`sampler`）、時間は `deadline` まで。見直し方は [`add_radial`] と同じ
pub(crate) fn add_coarse_radial(report: &mut MultiReport, sampler: &mut impl Sampler, deadline: f64) {
    let Verdict::LooksLike(limit) = report.verdict else { return };
    if report.point.len() != 2 || !limit.is_finite() {
        return;
    }
    let mut circle = SampledCircle { sampler, point: [report.point[0], report.point[1]], limit, deadline, stopped: false };
    let (radial, ridge) = coarse_radial(&mut circle);
    apply_radial(report, radial, ridge, limit);
}

/// 円の上の確かめの結果で判定を見直す（[`add_radial`]）
fn apply_radial(report: &mut MultiReport, mut radial: Radial, ridge: Option<(PathKind, PathState)>, limit: f64) {
    if let Some((kind, state)) = ridge {
        report.paths.push(PathResult { kind, state });
        let b = report.paths.len() - 1;
        radial.traced = Some(b);
        let differs = matches!(state, PathState::Value(v) if !multilimit::same(v, limit));
        let a = report.paths.iter().position(|p| matches!(p.state, PathState::Value(v) if multilimit::same(v, limit)));
        if let (true, Some(a), Verdict::LooksLike(_) | Verdict::Unknown) = (differs, a, report.verdict) {
            report.verdict = Verdict::Differ { a, b };
        }
    }
    if matches!(report.verdict, Verdict::LooksLike(_)) && radial.state != RadialState::Shrinks {
        report.verdict = Verdict::Unknown;
    }
    report.radial = Some(Box::new(radial));
}

/// 追った経路の上の点のずれ: 軸の向きに s、直交する向きに $\sigma c\, s^m$（[`Angle::unit`] と同じ回し方）
pub(crate) fn traced_offsets(axis: u8, sign: f64, c: f64, m: f64, s: f64) -> [f64; 3] {
    let (u, v) = (s, sign * c * s.powf(m));
    match axis & 3 {
        0 => [u, v, 0.0],
        1 => [-v, u, 0.0],
        2 => [-u, -v, 0.0],
        _ => [v, -u, 0.0],
    }
}

/// 有効 3 桁（「1.00」「0.500」「12.3」）
fn digits3(v: f64) -> String {
    if v == 0.0 || !v.is_finite() {
        return format!("{v}");
    }
    // 先に有効 3 桁に丸めてから桁の位置を決める（0.99999… が「1.000」にならないように）
    let rounded: f64 = format!("{v:.2e}").parse().unwrap_or(v);
    let places = (2 - rounded.abs().log10().floor() as i32).clamp(0, 12) as usize;
    format!("{v:.places$}")
}

/// 追った経路の式（「y ≈ 1.00 x^5.00（x > 0）」「y − 2 ≈ −0.500 (1 − x)^3.00（x < 1）」「x ≈ 1.00 y^2.00（y > 0）」）
pub(crate) fn describe_traced(axis: u8, sign: f64, c: f64, m: f64, vars: &[String], point: &[f64]) -> String {
    let (drv, dep) = if axis % 2 == 0 { (0, 1) } else { (1, 0) };
    // 軸の向き（正の向きなら x − a、負の向きなら a − x）と、従う変数のずれ
    let forward = axis < 2;
    let shift = |i: usize| -> String {
        match point[i] {
            a if a == 0.0 => vars[i].clone(),
            a if a < 0.0 => format!("{} + {}", vars[i], multilimit::num(-a)),
            a => format!("{} − {}", vars[i], multilimit::num(a)),
        }
    };
    let side = format!("（{} {} {}）", vars[drv], if forward { ">" } else { "<" }, multilimit::num(point[drv]));
    if !(c.is_finite() && m.is_finite()) {
        return format!("円の上の最大を追った点の列{side}");
    }
    if c == 0.0 {
        return format!("{} = {}{side}", vars[dep], multilimit::num(point[dep]));
    }
    let base = match (forward, point[drv]) {
        (true, a) if a == 0.0 => vars[drv].clone(),
        (true, _) => format!("({})", shift(drv)),
        (false, a) if a == 0.0 => format!("(−{})", vars[drv]),
        (false, a) => format!("({} − {})", multilimit::num(a), vars[drv]),
    };
    // 従う変数のずれ = ±c u^m（軸 0・3 は +σ、軸 1・2 は −σ。traced_offsets と同じ）
    let s = if axis == 0 || axis == 3 { sign } else { -sign };
    let power = if (m - 1.0).abs() < 0.005 { String::new() } else { format!("^{m:.2}") };
    format!("{} ≈ {}{} {base}{power}{side}", shift(dep), if s < 0.0 { "−" } else { "" }, digits3(c))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_angles() {
        assert_eq!(Angle::grid(0), Angle { axis: 0, delta: 0.0 });
        assert_eq!(Angle::grid(180), Angle { axis: 1, delta: 0.0 });
        assert_eq!(Angle::grid(90), Angle { axis: 0, delta: FRAC_PI_4 });
        assert_eq!(Angle::grid(719).axis, 0);
        assert!(Angle::grid(719).delta < 0.0);
        for i in 0..ANGLES {
            let a = Angle::grid(i);
            assert!((a.theta() - i as f64 * PI / 360.0).abs() < 1e-12, "{i}");
            let [c, s] = a.unit();
            let t = i as f64 * PI / 360.0;
            // 比べる側（i π/360 を丸めた角の cos・sin）の誤差が 2π の近くで 10⁻¹⁵ ほどある
            assert!((c - t.cos()).abs() < 1e-14 && (s - t.sin()).abs() < 1e-14, "{i}");
        }
        // 軸の上の向きはちょうど
        assert_eq!(Angle::grid(360).unit(), [-1.0, -0.0]);
        // 間引いた確かめの格子（48 点）も同じ並び
        for i in 0..COARSE_ANGLES {
            let a = Angle::grid_of(i, COARSE_ANGLES);
            assert!((a.theta() - i as f64 * TAU / COARSE_ANGLES as f64).abs() < 1e-12, "{i}");
            assert!(a.delta.abs() <= FRAC_PI_4 * (1.0 + 1e-12), "{i}");
        }
        assert_eq!(Angle::grid_of(12, COARSE_ANGLES), Angle { axis: 1, delta: 0.0 });
    }

    #[test]
    fn traced_texts() {
        let v = |s: &[&str]| s.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        let xy = v(&["x", "y"]);
        assert_eq!(describe_traced(0, 1.0, 1.0, 5.0, &xy, &[0.0, 0.0]), "y ≈ 1.00 x^5.00（x > 0）");
        assert_eq!(describe_traced(2, 1.0, 0.5, 3.0, &xy, &[1.0, 2.0]), "y − 2 ≈ −0.500 (1 − x)^3.00（x < 1）");
        assert_eq!(describe_traced(1, -1.0, 1.0, 2.0, &xy, &[0.0, 0.0]), "x ≈ 1.00 y^2.00（y > 0）");
        assert_eq!(describe_traced(0, 1.0, 1.0, 1.0, &xy, &[0.0, 0.0]), "y ≈ 1.00 x（x > 0）");
        assert_eq!(describe_traced(0, 1.0, 0.0, 1.0, &xy, &[0.0, 0.0]), "y = 0（x > 0）");
        // 式と同じ向き: 軸 1（θ ≈ π/2）の δ < 0 は x > 0 の側
        let o = traced_offsets(1, -1.0, 1.0, 2.0, 0.5);
        assert!(o[0] > 0.0 && o[1] == 0.5);
    }
}
