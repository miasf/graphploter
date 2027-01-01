//! 実数の 1 変数の極限の数値近似。有限個の標本から収束を判定できないときは誤りを返す。

pub(crate) mod late;
pub(crate) mod settled;
pub(crate) mod steps;

use crate::eval::{Params, Program};
use crate::parser::{BinOp, Expr};
use num_complex::Complex64;

pub(crate) const STEPS: usize = 48;
const WINDOW: usize = 6;

#[derive(Clone, Copy)]
pub(crate) enum Behavior {
    Value(f64),
    Oscillates,
    Unknown,
}

impl Behavior {
    pub(crate) fn value(self) -> Option<f64> {
        match self {
            Self::Value(v) => Some(v),
            _ => None,
        }
    }

    pub(crate) fn pair(self) -> [f64; 2] {
        match self {
            Self::Value(v) => [if v.is_finite() { 1.0 } else { 2.0 }, v],
            Self::Oscillates => [3.0, f64::NAN],
            Self::Unknown => [0.0, f64::NAN],
        }
    }
}

/// 極限の結果の分類（[`Report::outcome`]）
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Outcome {
    /// 有限の値に近づく
    Finite(f64),
    /// 有限の極限が無い（±∞・振動・左右の極限が違う）
    NoLimit,
    /// 判定できない
    Unknown,
}

#[derive(Clone)]
pub struct Report {
    pub(crate) variable: String,
    pub(crate) target: f64,
    pub(crate) side: i8,
    pub(crate) left: Behavior,
    pub(crate) right: Behavior,
    pub(crate) defined: Option<f64>,
    pub(crate) sequence: bool,
    pub(crate) lesson: Vec<[f64; 2]>,
    /// 1 行に Σ^∞・広義積分だけを書いた行で、値が出なかったときの判定の目安（文書 2 の X3）。ほかの極限では None
    pub(crate) convergence: Option<Box<crate::convergence::Convergence>>,
    /// 振動する数列が周期 p（2〜4）の値をくり返すなら、その値（添字を p で割った余り 0, 1, … の順。文書 19 の EL3）。ほかは空
    pub(crate) cycle: Vec<f64>,
    /// 左右の有限の値の誤差の見積もり（[`error_of`]。左・右の順。見積もりが無ければ NaN）。両側の値を比べるのに使う（#357）
    pub(crate) errors: [f64; 2],
    /// 振れ幅がゆっくり縮むので振れの中心を値にしたとき（[`slow_decay`]。D8・#362）: `[p, 最後の区間に残る振れ幅の半分]`。ほかは None
    pub(crate) decay: Option<[f64; 2]>,
}

#[derive(Clone)]
pub enum Graph {
    Function(Program),
    Sampled(Vec<[f64; 2]>),
    Sequence(Vec<[f64; 2]>),
}

impl Report {
    pub(crate) fn finite_value(&self) -> Option<f64> {
        self.value().ok().filter(|v| v.is_finite() && (*v as f32).is_finite())
    }

    pub(crate) fn value(&self) -> Result<f64, String> {
        let value = match self.side {
            -1 => self.left,
            1 => self.right,
            _ if self.target.is_infinite() => if self.target.is_sign_negative() { self.left } else { self.right },
            _ => match (self.left.value(), self.right.value()) {
                (Some(left), Some(right)) if left == right => return Ok(left),
                (Some(left), Some(right)) if self.sides_agree(left, right) => return Ok(0.5 * left + 0.5 * right),
                (Some(_), Some(_)) => return Err("左極限と右極限が一致しません".into()),
                _ if matches!(self.left, Behavior::Oscillates) || matches!(self.right, Behavior::Oscillates) => Behavior::Oscillates,
                _ => Behavior::Unknown,
            },
        };
        match value {
            Behavior::Value(v) => Ok(v),
            Behavior::Oscillates if !self.cycle.is_empty() => Err(format!("振動のため、極限値を求められません（{}）", cycle_text(&self.cycle))),
            Behavior::Oscillates => Err("振動のため、極限値を求められません".into()),
            Behavior::Unknown => Err("極限の収束を数値計算で確認できません".into()),
        }
    }

    /// 振れ幅がゆっくり縮む極限（D8・#362）の説明の文（「振れ幅は n^(−0.5) ほどで縮みます。n = 2^47 で ±7.8×10⁻⁸ ほど残るので、値はその桁まで」）。
    /// 振れの中心を値にしなかった極限では None
    pub(crate) fn decay_note(&self) -> Option<String> {
        let [p, residual] = self.decay?;
        let var = if self.variable.is_empty() { "n" } else { self.variable.as_str() };
        let far = if self.target == f64::NEG_INFINITY { "−2^47" } else { "2^47" };
        Some(format!(
            "振れ幅は {var}^(−{}) ほどで縮みます。{var} = {far} で ±{} ほど残るので、値はその桁まで",
            number_text((p * 20.0).round() / 20.0),
            crate::sci2(residual),
        ))
    }

    /// 極限の結果の分類（[`Report::value`] と同じ判定。点ごとの極限が、穴の理由を数えるのに使う。文書 2 の X7）
    pub(crate) fn outcome(&self) -> Outcome {
        let finite = |v: f64| if v.is_finite() { Outcome::Finite(v) } else { Outcome::NoLimit };
        let behavior = match self.side {
            -1 => self.left,
            1 => self.right,
            _ if self.target.is_infinite() => if self.target.is_sign_negative() { self.left } else { self.right },
            _ => match (self.left.value(), self.right.value()) {
                (Some(left), Some(right)) if left == right => return finite(left),
                (Some(left), Some(right)) if self.sides_agree(left, right) => return Outcome::Finite(0.5 * left + 0.5 * right),
                (Some(_), Some(_)) => return Outcome::NoLimit,
                _ if matches!(self.left, Behavior::Oscillates) || matches!(self.right, Behavior::Oscillates) => Behavior::Oscillates,
                _ => Behavior::Unknown,
            },
        };
        match behavior {
            Behavior::Value(v) => finite(v),
            Behavior::Oscillates => Outcome::NoLimit,
            Behavior::Unknown => Outcome::Unknown,
        }
    }

    /// 左右の有限の値が同じとみなせるか（#357）: [`close`] の幅（相対 10⁻⁹。0 の近くは絶対 10⁻⁹）を超えれば違う。
    /// 幅の中でも、左右の誤差の見積もりがあれば、差がその和の [`crate::directional::MARGIN`] 倍と値の丸めの程度（相対 10⁻¹²）の和を超えれば違う
    /// （方向微分の左右と同じ考え。`directional::agree`）。$10^{-10}\operatorname{sign}(x)$ の左右 $\mp 10^{-10}$ は、標本がちょうど一定で見積もりが 0 なので違う
    fn sides_agree(&self, left: f64, right: f64) -> bool {
        if !close(left, right) {
            return false;
        }
        let [el, er] = self.errors;
        !(el.is_finite() && er.is_finite())
            || (left - right).abs() <= crate::directional::MARGIN * (el + er) + 1e-12 * left.abs().max(right.abs())
    }

    pub(crate) fn marks(&self) -> (Vec<f32>, Vec<f32>) {
        let mut holes = Vec::new();
        let mut filled = Vec::new();
        if !self.target.is_finite() {
            return (holes, filled);
        }
        let left = self.left.value();
        let right = self.right.value();
        let point = |y: f64| crate::origin::xy32(self.target, y);
        for v in [left, right].into_iter().flatten().filter(|v| v.is_finite()) {
            if self.defined.is_none_or(|at| !close(at, v)) && !holes.chunks_exact(3).any(|p| p == point(v)) {
                holes.extend(point(v));
            }
        }
        if let Some(at) = self.defined {
            if ![left, right].into_iter().all(|v| v.is_some_and(|v| close(at, v))) {
                filled.extend(point(at));
            }
        }
        (holes, filled)
    }
}

/// 分母の先頭の Taylor 係数まで分子にも零点があれば、同じ次数の係数の商を取る。
/// (1−cos x)/x² のように、近い点を直接計算すると桁落ちする式にも使える。
pub(crate) fn removable_quotient(body: &Expr, var: &str, point: f64, params: &Params) -> Option<f64> {
    let Expr::Bin(BinOp::Div, numerator, denominator) = body else { return None };
    if !point.is_finite() {
        return None;
    }
    let value = |expr: &Expr| {
        let prog = Program::compile_with(expr, &[], params).ok()?;
        let mut out = [Complex64::default()];
        prog.eval_batch(&[], &mut out);
        Some(out[0])
    };
    let center = Complex64::new(point, 0.0);
    let d = crate::series::taylor(denominator, var, center, 4, &value)?;
    let order = d.iter().position(|c| *c != Complex64::default())?;
    if order == 0 || d.iter().any(|c| c.im != 0.0) {
        return None;
    }
    let n = crate::series::taylor(numerator, var, center, order, &value)?;
    if n.iter().any(|c| c.im != 0.0) || n[..order].iter().any(|c| c.re != 0.0) {
        return None;
    }
    let result = n[order].re / d[order].re;
    result.is_finite().then_some(result)
}

fn close(a: f64, b: f64) -> bool {
    a.is_finite() && b.is_finite() && (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1.0)
}

/// 文に入れる数（有効数字 5 桁。±∞ はそのまま）
pub(crate) fn number_text(v: f64) -> String {
    if let Some(name) = crate::generic::atoms::name_of(v) {
        return name;
    }
    if v.is_infinite() {
        return if v > 0.0 { "+∞".into() } else { "−∞".into() };
    }
    if v == 0.0 {
        return "0".into();
    }
    let digits = (4 - v.abs().log10().floor() as i32).clamp(0, 12) as usize;
    let text = format!("{v:.digits$}");
    let text = if text.contains('.') { text.trim_end_matches('0').trim_end_matches('.').to_string() } else { text };
    text.replace('-', "−")
}

/// くり返す値の文（「周期 2: 0.66266 と 0.13736 を交互に」「周期 3: 1, 2, 3 をくり返す」。有効数字 5 桁）
pub(crate) fn cycle_text(values: &[f64]) -> String {
    let items: Vec<String> = values.iter().map(|&v| number_text(v)).collect();
    match items.as_slice() {
        [a, b] => format!("周期 2: {a} と {b} を交互に"),
        _ => format!("周期 {}: {} をくり返す", items.len(), items.join(", ")),
    }
}

/// 数列が周期 p（2〜4）の値をくり返すか（文書 19 の EL3 の (b)）: 最後の続く 24 個で $\lvert a_{n+p} - a_n\rvert$ が丸めの程度（相対 10⁻⁹）で、
/// その 1/4 の所の続く 24 個も同じ値なら、くり返す値（添字を p で割った余り 0, 1, … の順）。いちばん短い周期。無ければ空
fn cycle(near_at: &[f64], near: &[f64], earlier_at: &[f64], earlier: &[f64]) -> Vec<f64> {
    if near.iter().chain(earlier).any(|v| !v.is_finite()) {
        return Vec::new();
    }
    let scale = near.iter().fold(1.0_f64, |m, v| m.max(v.abs()));
    let same = |a: f64, b: f64| (a - b).abs() <= 1e-9 * scale;
    for p in 2..=4usize {
        if !near.windows(p + 1).all(|w| same(w[0], w[p])) {
            continue;
        }
        let residue = |x: f64| (x as i64).rem_euclid(p as i64) as usize;
        let mut values = vec![f64::NAN; p];
        for (&x, &v) in near_at.iter().zip(near) {
            values[residue(x)] = v;
        }
        // 1 つ前の周期でそろわない（周期 1 = 収束）ものは周期ではない
        if values.windows(2).all(|w| same(w[0], w[1])) {
            return Vec::new();
        }
        if earlier_at.iter().zip(earlier).all(|(&x, &v)| same(values[residue(x)], v)) {
            return values;
        }
        return Vec::new();
    }
    Vec::new()
}

/// 増え続けて f64 があふれた数列（文書 19 の EL3 の (a)）: 最後の続く 24 個がどれも同じ符号の ∞ で、倍々の添字の列が一度 ∞ になったら
/// そのまま ∞ のとき、初めて ∞ になる添字を 2 分法で探し、その前の（6 個までの）項が同じ符号で大きさが増え続けていれば ±∞。
/// （`growing` は ∞ の前に有限の項が 6 個要るので、$1.5^{1.5^{\cdots}}$ や $a_{n+1} = \sqrt2^{\,a_n}$（$a_0 = 5$）のように
/// 急にあふれる列を「判定できない」にしていた）
fn overflowed(
    sample: &mut dyn FnMut(&[f64]) -> Result<Vec<f64>, String>,
    start: f64,
    (indices, a): (&[f64], &[f64]),
    b: &[f64],
    near: &[f64],
) -> Result<Option<f64>, String> {
    let Some(&inf) = near.last() else { return Ok(None) };
    if !inf.is_infinite() || near.iter().any(|&v| v != inf) {
        return Ok(None);
    }
    // 一度 ∞ になったら、その後も ∞（3/4 倍の添字の列は、最後まで有限でもよい）
    let stays = |ys: &[f64]| ys.iter().position(|&v| v == inf).map(|i| ys[i..].iter().all(|&v| v == inf));
    if stays(a) != Some(true) || stays(b) == Some(false) {
        return Ok(None);
    }
    let first = a.iter().position(|&v| v == inf).unwrap_or(0);
    let (mut lo, mut hi) = (if first == 0 { start } else { indices[first - 1] }, indices[first]);
    if !sample(&[lo])?[0].is_finite() {
        return Ok(None);
    }
    while hi - lo > 1.0 {
        let mid = (0.5 * (lo + hi)).floor();
        let v = sample(&[mid])?[0];
        if v == inf {
            hi = mid;
        } else if v.is_finite() {
            lo = mid;
        } else {
            return Ok(None);
        }
    }
    let from = (hi - 6.0).max(start);
    let xs: Vec<f64> = (0..(hi - from) as usize).map(|i| from + i as f64).collect();
    let ys = sample(&xs)?;
    let increasing = ys.len() >= 2
        && ys.iter().all(|y| y.is_finite() && y.signum() == inf.signum())
        && ys.windows(2).all(|w| w[1].abs() > w[0].abs());
    Ok(increasing.then_some(inf))
}

/// 差がほぼ等比で縮むときだけ、Aitken の Δ² で残りの変化を外挿する。
fn extrapolate([a, b, c]: [f64; 3]) -> Option<f64> {
    let first = b - a;
    let second = c - b;
    let ratio = second / first;
    if (0.0..0.999).contains(&ratio) {
        Some(c + second * ratio / (1.0 - ratio))
    } else {
        None
    }
}

/// 値の範囲（最大 − 最小）。値が無い（∞・NaN）ものがあれば NaN
fn spread(values: impl Iterator<Item = f64>) -> f64 {
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for v in values {
        if !v.is_finite() {
            return f64::NAN;
        }
        (lo, hi) = (lo.min(v), hi.max(v));
    }
    hi - lo
}

fn finite_estimate(a: &[f64], b: &[f64]) -> Option<f64> {
    let windows = a.len().min(b.len()).saturating_sub(WINDOW - 1);
    let span = |i: usize| spread(a[i..i + WINDOW].iter().chain(&b[i..i + WINDOW]).copied());
    let mut stable = None;
    for i in (0..windows).rev() {
        let (a, b) = (&a[i..i + WINDOW], &b[i..i + WINDOW]);
        if a.iter().chain(b).any(|x| !x.is_finite()) {
            continue;
        }
        let last = a[WINDOW - 1];
        if a.iter().chain(b).all(|&x| close(x, last)) {
            // 値がそろって見えても、ばらつきが外側の窓より縮んでいなければ（丸め誤差の程度でもなければ）、
            // 小さい振幅で振動が続いているだけ（10⁻⁹ sin(1/x) は close の 10⁻⁹ の中に入る。#115）
            let width = span(i);
            let settled = width <= 1e-12 * last.abs();
            if settled || (i >= WINDOW && width <= 0.25 * span(i - WINDOW)) {
                // まだ縮んでいる窓（close の 0 の近くの下限 10⁻⁹ の中で動いている）の最後の標本は、極限ではない。
                // 1/t（t → ∞）の最後の標本 2⁻⁴⁷ ≈ 7.1 × 10⁻¹⁵ をそのまま出していた（docs/debug-log.md）。
                // 窓が等比で縮むなら外挿の値にし（10⁻¹² + 1/t も 1.007 × 10⁻¹² でなく 10⁻¹²）、外挿できなくても、
                // 最後の標本が窓のばらつき（この値の誤差の見積もり）より小さければ 0 と区別できないので 0 にする（x sin(1/x)）。
                // 本当に小さい極限（10⁻²⁰ sin x / x）は、ばらつきが値よりずっと小さい（settled）ので、そのまま
                stable.get_or_insert_with(|| {
                    if settled {
                        last
                    } else {
                        geometric_estimate(a, b).unwrap_or(if last.abs() <= width { 0.0 } else { last })
                    }
                });
            }
            continue;
        }
        let Some(estimate) = geometric_estimate(a, b) else { continue };
        // 近い点が桁落ちで同じ値に丸められたときは、外挿と一致しない。
        return match stable {
            Some(last) => close(last, estimate).then_some(last),
            None => Some(estimate),
        };
    }
    stable
}

/// 窓（2 つの列の同じ位置の [`WINDOW`] 個ずつ）の差がほぼ等比で縮むときの、Aitken の Δ² の外挿の値（[`extrapolate`]）。
/// 複数の距離・異なる間隔の列から、同じ値が得られる場合に限る。丸めの程度より小さい値は 0
fn geometric_estimate(a: &[f64], b: &[f64]) -> Option<f64> {
    let estimate = extrapolate([a[0], a[1], a[2]])?;
    // 0 に近い値は、標本のばらつきに対して一致を見る（close の 10⁻⁹ の下限だと、振幅 10⁻⁹ の振動の外挿がどれも一致してしまう）
    let scale = spread(a.iter().chain(b).copied()).max(estimate.abs());
    let agrees = |v: f64| v.is_finite() && (v - estimate).abs() <= 1e-9 * scale.max(v.abs());
    if !a.windows(3).chain(b.windows(3)).all(|w| extrapolate([w[0], w[1], w[2]]).is_some_and(agrees)) {
        return None;
    }
    // 等比 r の収束の外挿は、標本の丸め誤差を (1 − r)⁻² 倍ほどに広げる（ゆっくりのべき x^(−0.01) では r ≈ 0.993。#205）。
    // その程度より小さい値は 0 と区別できないので、0 にする
    let r = (a[2] - a[1]) / (a[1] - a[0]);
    let largest = a.iter().chain(b).fold(0.0_f64, |m, v| m.max(v.abs()));
    Some(if estimate.abs() <= 8.0 * f64::EPSILON * largest / (1.0 - r).powi(2) { 0.0 } else { estimate })
}

/// Finite limit along a ray starting at an undefined point. A ray with no
/// defined samples close to its start contributes no marker.
pub(crate) fn finite_ray(radius: f64, sample: impl Fn(&[f64]) -> Vec<f64>) -> Option<f64> {
    let estimates = [1.0, std::f64::consts::SQRT_2].map(|scale| {
        let distances = std::array::from_fn::<_, STEPS, _>(|k| radius * scale * 0.5_f64.powi(k as i32));
        sample(&distances)
    });
    finite_estimate(&estimates[0], &estimates[1])
}

fn growing(samples: &[f64], growth: f64) -> Option<f64> {
    // オーバーフローの前までに、同じ符号で大きさが増え続けているか確かめる。
    let end = samples.iter().rposition(|x| x.is_finite())? + 1;
    let start = samples[..end].iter().rposition(|x| !x.is_finite()).map_or(0, |i| i + 1);
    let run = &samples[start..end];
    let tail = run.get(run.len().checked_sub(WINDOW)?..)?;
    let last = tail[WINDOW - 1];
    let geometric = last.abs() >= growth * run[0].abs().max(1.0)
        && samples[end..].iter().all(|x| *x == last.signum() * f64::INFINITY)
        && tail.windows(2).all(|w| w[0].signum() == last.signum() && w[1].abs() > 1.25 * w[0].abs());
    // 対数の発散では、距離を倍にするごとの増分が一定になる。
    let delta = last - tail[WINDOW - 2];
    let logarithmic = end == samples.len()
        && run.len() >= 2 * WINDOW
        && last.abs() >= 8.0 * run[0].abs().max(1.0)
        && delta.signum() == last.signum()
        && delta.abs() > 0.0
        && run[run.len() - 2 * WINDOW..].windows(2).all(|w| ((w[1] - w[0]) / delta - 1.0).abs() < 1e-6);
    (geometric || logarithmic).then_some(last.signum() * f64::INFINITY)
}

/// 有限の標本の続きが少ないまま f64 をあふれる発散（#319）: [`growing`] は ∞ の前に有限の標本が [`WINDOW`] 個要るので、
/// $e^{x^2}$（$t = 2^k$ の 6 個目であふれる）や $e^{1/(x^2+y^2)}$（半径 0.25 からの直線で 3 個）を判定できなかった。
/// 有限の標本の続きが 3 個以上あり、その（最後の [`WINDOW`] 個までの）大きさが同じ符号で 1.25 倍より速く増え、最初の `growth` 倍以上になり、
/// その後の標本が最後まで全部同じ符号の ∞ なら ±∞。途中で NaN になる（$\infty \cdot 0$ のような丸めの途中のあふれ）列は使わない
fn overflowing(samples: &[f64], growth: f64) -> Option<f64> {
    let end = samples.iter().rposition(|x| x.is_finite())? + 1;
    if end == samples.len() {
        return None;
    }
    let start = samples[..end].iter().rposition(|x| !x.is_finite()).map_or(0, |i| i + 1);
    let run = &samples[start..end];
    if run.len() < 3 {
        return None;
    }
    let tail = &run[run.len().saturating_sub(WINDOW)..];
    let last = tail[tail.len() - 1];
    let inf = last.signum() * f64::INFINITY;
    (samples[end..].iter().all(|&x| x == inf)
        && last.abs() >= growth * run[0].abs().max(1.0)
        && tail.windows(2).all(|w| w[0].signum() == last.signum() && w[1].abs() > 1.25 * w[0].abs()))
    .then_some(inf)
}

/// ゆっくりしたべきの発散（#320。$x^{-1/3}$ の $0^+$・$n^{0.45}$・$(x^2+y^2)^{-1/6}$）: [`growing`] は標本 48 個で大きさが $10^6$ 倍
/// （数列は 32 倍）になることを求めるので、べき $p < 0.43$（数列は $p < 0.5$）を判定できなかった。
/// 標本が初めから最後まで同じ符号で大きさが増え続け、最後の 20 段（数列は 10 段）の 5 段ずつの窓の両対数の傾き
/// （距離を半分・添字を倍にするごとの $\log_2$ の増え方）がどれも 0.1 以上で、窓どうしでそろう（最小が最大の 0.8 倍以上）なら ±∞。
/// 傾きが深い所ほど小さくなる列（対数の発散 $\ln n$・ゆっくり収束する $L - c\,n^{-q}$）はそろわないので、今のまま判定しない。
/// 初めから増え続けることを求めるのは、0 に近づく式の桁落ちの雑音（全微分の定義の式で、近づく先のすぐそばの標本が丸めの残り $c/r$ になる）が、
/// 深い所だけ見るときれいなべき $r^{-1}$ で増えるため
fn power_growth(samples: &[f64]) -> Option<f64> {
    const SPAN: usize = 5;
    let steps = (samples.len().saturating_sub(1)).min(4 * SPAN) / SPAN * SPAN;
    if steps < 2 * SPAN {
        return None;
    }
    let sign = samples[samples.len() - 1].signum();
    if samples.iter().any(|v| !v.is_finite() || *v == 0.0 || v.signum() != sign) || !samples.windows(2).all(|w| w[1].abs() > w[0].abs()) {
        return None;
    }
    let tail = &samples[samples.len() - steps - 1..];
    let slopes: Vec<f64> = (0..steps / SPAN).map(|w| (tail[(w + 1) * SPAN].abs() / tail[w * SPAN].abs()).log2() / SPAN as f64).collect();
    let lo = slopes.iter().copied().fold(f64::INFINITY, f64::min);
    let hi = slopes.iter().copied().fold(0.0_f64, f64::max);
    (lo >= 0.1 && lo >= 0.8 * hi).then_some(sign * f64::INFINITY)
}

/// 近づく先から遠ざかる向きの標本の位置（[`side_inputs`] の続きを外へ `count` 段。遠い順）。
/// 近づく所の標本が初めから（か、3 個に足りないうちに）あふれる $e^{1000/x}$ で、あふれる前の増え方を見るのに使う（#319）
fn outward_inputs(point: f64, dir: f64, count: usize) -> [Vec<f64>; 2] {
    let base = 2.0_f64.powi((0.25 * point.abs().max(1.0)).log2().floor() as i32);
    [1.0, 181.0 / 128.0].map(|scale| {
        (1..=count as i32)
            .rev()
            .map(|j| {
                let step = 2.0_f64.powi(j);
                if point.is_infinite() { dir * scale / step } else { point + dir * (base * scale * step) }
            })
            .collect()
    })
}

/// 有限の値 `v` の誤差の見積もり（#317・#318）: 2 つの列の同じ位置の [`WINDOW`] 個ずつ（全部有限）の窓のうち、`v` からの離れ方の最大が
/// いちばん小さい窓の、その離れ方（窓が無ければ ∞）。値は標本がそろった窓（か、その外挿）から取るので、近づく先の近くで丸めの雑音が出る前の窓の
/// 離れ方が、値の確かさの目安になる（丸めの雑音のある列では雑音の大きさ、なめらかに近づく列では残りの大きさ）
pub(crate) fn error_of(a: &[f64], b: &[f64], v: f64) -> f64 {
    let n = a.len().min(b.len());
    (0..n.saturating_sub(WINDOW - 1))
        .map(|i| a[i..i + WINDOW].iter().chain(&b[i..i + WINDOW]).fold(0.0_f64, |m, &s| if s.is_finite() { m.max((s - v).abs()) } else { f64::INFINITY }))
        .fold(f64::INFINITY, f64::min)
}

fn oscillates(samples: &[f64]) -> bool {
    // 幅と、値の大きさ。小さい振幅（10⁻⁹ sin(1/x)・1 + 10⁻⁹ sin(1/x)）も、丸め誤差より十分大きければ振動（#115）
    let span = |values: &[f64]| {
        let min = values.iter().copied().fold(f64::INFINITY, f64::min);
        let max = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        (max - min, max.abs().max(min.abs()).max(f64::MIN_POSITIVE))
    };
    let tail = &samples[samples.len() - 4 * WINDOW..];
    if tail.iter().any(|v| !v.is_finite()) {
        return false;
    }
    let (before, after) = tail.split_at(tail.len() / 2);
    let (width, scale) = span(after);
    if !width.is_finite() || width < 1e-12 * scale || width < 0.5 * span(before).0 {
        return false;
    }
    let directions = after.windows(2).filter_map(|w| {
        let diff = w[1] - w[0];
        (diff.abs() >= 0.05 * width).then_some(diff.is_sign_positive())
    });
    directions.clone().zip(directions.skip(1)).filter(|(a, b)| a != b).count() >= 3
}

/// 対数の速さの発散（調和級数の部分和 $S_N = \ln N + \gamma + O(1/N)$ など）。添字を倍にするごとの増分
/// $d_j = S_{2N} - S_N$ の列を [`finite_estimate`] で外挿し、正の定数 $c > 10^{-3} \max(1, |S|)$ に近づけば $+\infty$（負なら $-\infty$）。
/// `a`・`b` は、添字を倍々にした 2 つの列（[`growing`] の `logarithmic` は増分が相対 10⁻⁶ で一定であることを求めるので、
/// $O(1/N)$ の残りがある調和級数は $N = 4096$ では通らなかった。計画の X2）
fn logarithmic(a: &[f64], b: &[f64]) -> Option<f64> {
    let increments = |s: &[f64]| -> Vec<f64> { s.windows(2).map(|w| w[1] - w[0]).collect() };
    let c = finite_estimate(&increments(a), &increments(b))?;
    let last = *a.last()?;
    (last.is_finite() && c.signum() == last.signum() && c.abs() > 1e-3 * last.abs().max(1.0))
        .then_some(last.signum() * f64::INFINITY)
}

/// 部分和の列（添字を倍々にした $S_N$）の外挿。項が $C k^{-p}$ のようにふるまうと $S_N = L + c_1 N^{1-p} + c_2 N^{-p} + \cdots$ で、
/// 添字を倍にするごとに比 $2^{1-p}, 2^{-p}, \ldots$ の等比の和になる。Aitken の Δ² を 2 回重ねて初めの 2 つを消し
/// （$p$ が整数でない $\sum k^{-1.5}$ は、1/n の整数べきの外挿でも、1 回の Δ² でも合わない）、
/// 最後の 8 個から作った 4 個ずつの値が 2 つの列でそろうときだけ返す
fn series_extrapolate(a: &[f64], b: &[f64]) -> Option<f64> {
    let level = |ys: &[f64]| -> Option<Vec<f64>> { ys.windows(3).map(|w| extrapolate([w[0], w[1], w[2]])).collect() };
    let twice = |ys: &[f64]| level(&level(ys.get(ys.len().checked_sub(8)?..)?)?);
    let (a, b) = (twice(a)?, twice(b)?);
    let estimate = *a.last()?;
    a.iter().chain(&b).all(|&v| v.is_finite() && (v - estimate).abs() <= 1e-9 * estimate.abs().max(1.0)).then_some(estimate)
}

/// 1/n の整数べきで近づく列を外挿する。各列の添字は倍々なので、補正の係数は 2^k になる。
fn sequence_extrapolate(a: &[f64], b: &[f64]) -> Option<f64> {
    let extrapolate_tail = |ys: &[f64]| {
        let mut values = ys[ys.len() - 6..].to_vec();
        for order in 1..=3 {
            let factor = f64::from((1 << order) - 1);
            values = values.windows(2).map(|w| w[1] + (w[1] - w[0]) / factor).collect();
        }
        values
    };
    let (a, b) = (extrapolate_tail(a), extrapolate_tail(b));
    let estimate = *a.last()?;
    a.iter().chain(&b).all(|&v| close(v, estimate)).then_some(estimate)
}

/// 片側の極限（[`side_judged`]）が調べる 2 つの標本の位置の列（近づく先 `point`、向き `dir`）。
/// 点ごとの極限（[`crate::pointwise`]。文書 2 の X7）が、すべての点の標本を先にまとめて計算するのにも使う
///
/// 行き先が ∞ なら、2 列目の倍率は √2（の f64）: 181/128 では $k \ge 7$ で両方の列が整数になり、$\sin\pi x$ が 0・$x - \lfloor x\rfloor$ が 0 に見えた
pub(crate) fn side_inputs(point: f64, dir: f64) -> [[f64; STEPS]; 2] {
    // 有限の点 a では、a ± h が丸めなしで表せる h を使う（#205）: 2 のべき H と、その 181/128 倍（√2 に近い、短い仮数の数）。
    // a = 10¹⁶ のような点で a ± h が丸められると、標本の間隔が等比でなくなり、丸めの雑音を極限として外挿していた
    let base = 2.0_f64.powi((0.25 * point.abs().max(1.0)).log2().floor() as i32);
    [1.0, 181.0 / 128.0].map(|scale| {
        std::array::from_fn::<_, STEPS, _>(|k| {
            let step = 2.0_f64.powi(k as i32);
            if point.is_infinite() {
                dir * (if scale == 1.0 { 1.0 } else { std::f64::consts::SQRT_2 }) * step
            } else {
                point + dir * (base * (scale / step))
            }
        })
    })
}

/// 片側の 2 つの標本の列（[`side_inputs`] の位置。近づく先そのもの・有限でない位置は NaN）
fn side_samples(
    sample: &mut dyn FnMut(&[f64]) -> Result<Vec<f64>, String>,
    point: f64,
    dir: f64,
) -> Result<[[f64; STEPS]; 2], String> {
    let mut samples = [[0.0; STEPS]; 2];
    for (values, inputs) in samples.iter_mut().zip(side_inputs(point, dir)) {
        for ((v, x), y) in values.iter_mut().zip(inputs).zip(sample(&inputs)?) {
            *v = if x != point && x.is_finite() { y } else { f64::NAN };
        }
    }
    Ok(samples)
}

/// 片側の極限の判定と、有限の値ならその誤差の見積もり（[`error_of`]。値が有限でなければ NaN）。
/// 近づく所の標本があふれる前に有限の標本が 3 個に足りなければ、遠ざかる向きに 16 段まで標本を足して、あふれる前の増え方を見る（#319。$e^{1000/x}$ の $0^+$）
pub(crate) fn side_judged(
    sample: &mut dyn FnMut(&[f64]) -> Result<Vec<f64>, String>,
    point: f64,
    dir: f64,
) -> Result<(Behavior, f64), String> {
    const OUTWARD: usize = 16;
    let [a, b] = side_samples(sample, point, dir)?;
    let mut behavior = behavior_of(&a, &b);
    let early = |s: &[f64]| s.iter().position(|v| v.is_infinite()).is_some_and(|i| i < 3);
    if matches!(behavior, Behavior::Unknown) && early(&a) && early(&b) {
        let mut extended = Vec::with_capacity(2);
        for (inputs, near) in outward_inputs(point, dir, OUTWARD).into_iter().zip([&a, &b]) {
            let far: Vec<f64> = sample(&inputs)?.into_iter().zip(&inputs).map(|(y, &x)| if x != point && x.is_finite() { y } else { f64::NAN }).collect();
            extended.push(far.into_iter().chain(near.iter().copied()).collect::<Vec<f64>>());
        }
        if let (Some(u), Some(v)) = (overflowing(&extended[0], 1e6), overflowing(&extended[1], 1e6)) {
            if u == v {
                behavior = Behavior::Value(u);
            }
        }
    }
    let error = match behavior {
        Behavior::Value(v) if v.is_finite() => error_of(&a, &b, v),
        _ => f64::NAN,
    };
    Ok((behavior, error))
}

/// [`behind_noise`] の、落ち着く前の様子
#[derive(Clone, Copy, PartialEq)]
enum Jump {
    /// 雑音が見えてから変わった
    Noise,
    /// 近づいていた値から、雑音なしに急に変わった
    Bare,
}

/// 判定した値 `v` が、桁落ちの雑音の先のものか。$\frac1x - \frac1{e^x-1}$ は $x$ が小さくなると、極限 $\frac12$ へ近づく → 雑音（$\varepsilon/x$）が
/// 大きくなる → 2 つの項が同じ f64 に丸まってちょうど 0、と進むので、最後の 0 だけを見ると極限を 0 と読む。
/// $\frac{\sin x - x + x^3/6}{x^5}$ は、雑音の先で $\sin x = x$ になり、$\frac{1}{6x^2}\to\infty$ に見える。
///
/// 手前に値のほぼそろった（幅が相対 5 % 以下の。ちょうど一定ではない）続く [`WINDOW`] 個があり、その値が `v` と違って、さらに
/// - `v` が有限なら: 離れた所から急に `v` に落ち着く。標本ごとの動きが、いちばん小さくなった後にまた 2 回以上（3 倍より）大きくなれば
///   雑音が見える（[`Jump::Noise`]）。見えなければ、本物の段かもしれない（[`Jump::Bare`]。$\frac1x + H(x - 10^4)$）
/// - `v` が ±∞ なら: 増え続け始める前に、増減の向きが 3 回以上入れ替わる（$1 + 10^{-9}/x$ のような本物の発散は、入れ替わらない）
fn behind_noise(s: &[f64], v: f64) -> Option<Jump> {
    let n = s.len();
    // `v` に落ち着いた（∞ なら、同じ符号で大きさが増え続ける）所の始まり
    let settled = if v.is_finite() {
        if (s[n - 1] - v).abs() > 1e-9 * v.abs().max(1.0) {
            return None;
        }
        s.iter().rposition(|y| *y != s[n - 1]).map_or(0, |i| i + 1)
    } else {
        let grows = |i: usize| s[i + 1].signum() == v.signum() && (s[i + 1].abs() > s[i].abs() || s[i + 1].is_infinite());
        (0..n - 1).rev().find(|&i| !grows(i)).map_or(0, |i| i + 1)
    };
    if settled < WINDOW + 2 {
        return None;
    }
    let Some(start) = (0..settled - WINDOW).find(|&i| {
        let w = &s[i..i + WINDOW];
        let width = spread(w.iter().copied());
        width > 0.0 && width <= 0.05 * w[WINDOW - 1].abs()
    }) else {
        return None;
    };
    let level = s[start + WINDOW - 1];
    if v.is_finite() && (level - v).abs() <= 0.05 * level.abs() {
        return None;
    }
    let before = &s[start..settled];
    if before.iter().any(|y| !y.is_finite()) {
        return None;
    }
    let moves: Vec<f64> = before.windows(2).map(|w| w[1] - w[0]).collect();
    if v.is_infinite() {
        let large: Vec<f64> = moves.into_iter().filter(|d| d.abs() > 1e-4 * level.abs()).collect();
        return (large.windows(2).filter(|w| (w[0] > 0.0) != (w[1] > 0.0)).count() >= 3).then_some(Jump::Noise);
    }
    let Some((at, least)) = moves.iter().map(|d| d.abs()).enumerate().filter(|m| m.1 > 0.0).min_by(|a, b| a.1.total_cmp(&b.1)) else { return None };
    let again = moves[at + 1..].iter().filter(|d| d.abs() > 3.0 * least).count();
    if (before[before.len() - 1] - v).abs() <= 1e-3 * level.abs() {
        return None;
    }
    if again >= 2 { Some(Jump::Noise) } else { (before.len() >= 2 * WINDOW).then_some(Jump::Bare) }
}

/// 発散する式が、桁落ちでちょうど一定の値 `v` に落ちたものか。$\frac{\sin x-x}{x^4}$（$0^+$ で $-\infty$）は、$x<10^{-8}$ で $\sin x=x$ になって
/// 0 が続く。落ちる前に、大きさが同じ比（1.1 倍以上）で増える続きがあれば、その符号の ±∞ と、丸めの雑音が見えたか（落ちる直前に比が
/// 乱れる・落ちた後でまた動く）。雑音が見えなければ、本物の段かもしれない（$x<10^{-5}$ で 0 と決めた場合分け）
fn lost_growth(s: &[f64], v: f64) -> Option<(f64, bool)> {
    if !v.is_finite() {
        return None;
    }
    let at = |y: f64| (y - v).abs() <= 1e-9 * v.abs().max(1.0);
    let settled = (0..s.len().saturating_sub(WINDOW)).find(|&i| s[i..i + WINDOW].iter().all(|&y| y == s[i] && at(y)))?;
    // 遠くの標本は、定義域の外のことがある（√(1 + 4x) の x = −0.35）
    let first = s[..settled].iter().rposition(|y| !y.is_finite()).map_or(0, |i| i + 1);
    let (s, settled) = (&s[first..], settled - first);
    if settled < 2 * WINDOW {
        return None;
    }
    let ratio: Vec<f64> = s[..settled].windows(2).map(|w| w[1] / w[0]).collect();
    // 比のそろった続き（初めの方は、まだ落ち着いていないことがある）のいちばん後ろ
    let even = |w: &[f64]| w[0] >= 1.1 && spread(w.iter().copied()) <= 1e-3 * w[0];
    let end = (0..=ratio.len() - (WINDOW - 1)).rev().find(|&i| even(&ratio[i..i + WINDOW - 1]))? + WINDOW - 1;
    let level = s[end];
    let noisy = ratio[end..].iter().any(|r| (r / ratio[end - 1] - 1.0).abs() > 2e-3) || s[settled..].iter().any(|y| *y != s[settled]);
    (level.abs() >= 100.0 * (1.0 + v.abs())).then_some((level.signum() * f64::INFINITY, noisy))
}

/// 片側の極限の判定（[`side_judged`] と同じ）を、近づく先へ向かう 2 つの標本の列（距離を半分ずつにした列と、それをずらした列）から行う。
/// 多変数の極限の経路（[`crate::multilimit`]。文書 2 の X0）も、経路の上の標本でこの判定を使う
pub(crate) fn behavior_of(a: &[f64], b: &[f64]) -> Behavior {
    // 両方の列が同じ ±∞ と言えるとき
    let both = |judge: fn(&[f64]) -> Option<f64>| {
        let inf = judge(a)?;
        (judge(b)? == inf).then_some(inf)
    };
    let value = finite_estimate(a, b)
        .or_else(|| both(|s| growing(s, 1e6)))
        .or_else(|| both(|s| overflowing(s, 1e6)))
        .or_else(|| both(power_growth));
    // 桁落ちの雑音の先で作られた値なら、雑音の手前の外挿の値か、「判定できない」
    if let Some(v) = value {
        match (lost_growth(a, v), lost_growth(b, v)) {
            (None, None) => {}
            (Some(p), Some(q)) if p.0 == q.0 && (p.1 || q.1) => return Behavior::Value(p.0),
            (Some((_, true)), _) | (_, Some((_, true))) => return Behavior::Unknown,
            _ => {}
        }
        match (behind_noise(a, v), behind_noise(b, v)) {
            (None, None) => {}
            (p, q) if [p, q].contains(&Some(Jump::Noise)) => return smooth_estimate(a, b).map_or(Behavior::Unknown, Behavior::Value),
            _ => return Behavior::Unknown,
        }
    }
    if let Some(value) = value {
        Behavior::Value(value)
    } else if oscillates(a) && oscillates(b) {
        Behavior::Oscillates
    } else {
        Behavior::Unknown
    }
}

/// 2 つの数が、極限の判定で同じとみなせるか（相対 10⁻⁹。0 の近くは絶対 10⁻⁹）
pub(crate) fn same_value(a: f64, b: f64) -> bool {
    close(a, b)
}

pub(crate) fn real_sample(y: Complex64) -> f64 {
    // 実数の指数関数でも、桁あふれで複素数側の計算になると虚部が NaN になる。
    if y.im == 0.0 || (y.re.is_infinite() && y.im.is_nan()) { y.re } else { f64::NAN }
}

pub(crate) fn program_samples(prog: &Program, xs: &[f64]) -> Vec<f64> {
    let mut values = vec![Complex64::default(); xs.len()];
    prog.eval_batch(&[xs], &mut values);
    values.into_iter().map(real_sample).collect()
}

pub(crate) fn analyze(
    sample: &mut dyn FnMut(&[f64]) -> Result<Vec<f64>, String>,
    variable: &str,
    target: f64,
    side: i8,
    removable: Option<f64>,
    graph: bool,
) -> Result<Report, String> {
    let finite = target.is_finite();
    let mut approach = |dir| removable.map_or_else(|| side_judged(sample, target, dir), |v| Ok((Behavior::Value(v), f64::NAN)));
    let unknown = (Behavior::Unknown, f64::NAN);
    let (left, el) = if (finite && (graph || side <= 0)) || target == f64::NEG_INFINITY { approach(-1.0)? } else { unknown };
    let (right, er) = if (finite && (graph || side >= 0)) || target == f64::INFINITY { approach(1.0)? } else { unknown };
    let defined = if graph && finite {
        let v = sample(&[target])?[0];
        v.is_finite().then_some(v)
    } else {
        None
    };
    let mut report = Report {
        variable: variable.to_string(), target, side, left, right, defined, sequence: false, lesson: Vec::new(), convergence: None,
        cycle: Vec::new(), errors: [el, er], decay: None,
    };
    if graph && finite {
        let radius = (target.abs() / 8.0).max(1.0);
        let xs: Vec<_> = (-64i32..=64).filter(|&i| i != 0)
            .map(|i| target + radius * (f64::from(i) / 64.0).powi(3))
            .filter(|&x| x.is_finite() && x != target)
            .collect();
        report.lesson = sample(&xs)?.into_iter().zip(xs).map(|(y, x)| [x, y]).collect();
    }
    Ok(report)
}

/// 値の決まらなかった数列の極限を、$n=2^j$ の値の加速（ε 算法）で決める（文書 33 の TI10）。区分求積 $\sum_{k=1}^{n}\sqrt{k/n}\,\frac1n$ や折れ線の長さは、
/// 誤差が $c_1n^{-p_1}+c_2n^{-p_2}+\cdots$ の形で、$n=2^j$ では等比数列の和になるので、ε 算法でちょうど消える。
/// 差が縮んでいて、使う項の数を変えた 2 つの答えがそろうときだけ、値にする
pub(crate) fn accelerate(sample: &mut dyn FnMut(&[f64]) -> Result<Vec<f64>, String>, report: &mut Report) {
    if !matches!(report.outcome(), Outcome::Unknown) || report.target != f64::INFINITY {
        return;
    }
    let ns: Vec<f64> = (3..=12).map(|j| 2f64.powi(j)).collect();
    let Ok(s) = sample(&ns) else { return };
    if s.len() != ns.len() || s.iter().any(|v| !v.is_finite()) {
        return;
    }
    let steps: Vec<f64> = s.windows(2).map(|w| (w[1] - w[0]).abs()).collect();
    if !steps[3..].windows(2).all(|w| w[1] < 0.9 * w[0]) {
        return;
    }
    let (a, b) = (epsilon(&s[1..]), epsilon(&s[3..]));
    let (Some(a), Some(b)) = (a, b) else { return };
    let last = steps[steps.len() - 1];
    if (a - b).abs() <= 1e-9 * (1.0 + a.abs()) && (a - s[s.len() - 1]).abs() <= 20.0 * last {
        report.right = Behavior::Value(a);
        report.errors[1] = (a - b).abs();
    }
}

/// ウィンの ε 算法（奇数個の値から、最後の偶数番目の列の値）
fn epsilon(s: &[f64]) -> Option<f64> {
    let (mut before, mut now) = (vec![0.0; s.len() + 1], s.to_vec());
    let scale = s.iter().fold(0.0f64, |m, v| m.max(v.abs())).max(1e-300);
    let mut best = *s.last()?;
    let mut column = 0;
    while now.len() > 1 {
        let mut next = Vec::with_capacity(now.len() - 1);
        for k in 0..now.len() - 1 {
            let d = now[k + 1] - now[k];
            // 差が丸めの程度まで縮んだら、そこまでの値
            if column % 2 == 0 && d.abs() <= 4e-16 * scale {
                return Some(now[k + 1]);
            }
            next.push(before[k + 1] + 1.0 / d);
        }
        (before, now) = (now, next);
        column += 1;
        if column % 2 == 0 {
            best = *now.last()?;
        }
    }
    best.is_finite().then_some(best)
}

/// 番号 `n`（整数）の式の中の $\sin(\frac pq\pi n + \frac rs\pi)$・$\cos$・$\tan$ を、角を半回転ごとに折り返してから計算する式に書き直す。
/// f64 の $\pi n$ の正弦は $10^{-16}n$ ほどの雑音になり、ちょうど 0 の $\sin\pi n$ が「振動」、$\lvert\sin\frac{n\pi}2\rvert^{1/n}$ が 1 に見えた。
/// $u$（角 ÷ π）を先に求めれば、整数のとき（番号 × 分子 ÷ 分母は正しく丸まる）ちょうど 0 になる
pub(crate) fn whole_turns(body: &Expr, n: &str) -> Expr {
    use crate::functions::Func;
    let num = |v: f64| Expr::Num(v);
    let bin = |op, a: Expr, b: Expr| Expr::Bin(op, Box::new(a), Box::new(b));
    // 角を π (p n + r)/q と読む: (p, r, q)
    fn turns(e: &Expr, n: &str) -> Option<(f64, f64, f64)> {
        /// $\pi^i n^j$ の係数（分数 p/q）の和
        fn read(e: &Expr, n: &str) -> Option<Vec<(u32, u32, f64, f64)>> {
            let whole = |v: f64| v.fract() == 0.0 && v.abs() <= 1e6;
            Some(match e {
                Expr::Num(v) => {
                    let q = [1.0, 10.0, 100.0, 1000.0].into_iter().find(|q| whole(v * q) && v * q / q == *v)?;
                    vec![(0, 0, v * q, q)]
                }
                Expr::Const(crate::parser::Constant::Pi) => vec![(1, 0, 1.0, 1.0)],
                Expr::Var(v) if v == n => vec![(0, 1, 1.0, 1.0)],
                Expr::Neg(a) => read(a, n)?.into_iter().map(|(i, j, p, q)| (i, j, -p, q)).collect(),
                Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => {
                    let s = if matches!(e, Expr::Bin(BinOp::Sub, ..)) { -1.0 } else { 1.0 };
                    let mut v = read(a, n)?;
                    v.extend(read(b, n)?.into_iter().map(|(i, j, p, q)| (i, j, s * p, q)));
                    v
                }
                Expr::Bin(BinOp::Mul, a, b) => {
                    let (a, b) = (read(a, n)?, read(b, n)?);
                    a.iter().flat_map(|x| b.iter().map(move |y| (x.0 + y.0, x.1 + y.1, x.2 * y.2, x.3 * y.3))).collect()
                }
                Expr::Bin(BinOp::Div, a, b) => {
                    let below = read(b, n)?;
                    let &[(0, 0, p, q)] = below.as_slice() else { return None };
                    if p == 0.0 {
                        return None;
                    }
                    let s = p.signum();
                    read(a, n)?.into_iter().map(|(i, j, x, y)| (i, j, x * q * s, y * p.abs())).collect()
                }
                _ => return None,
            })
        }
        let parts = read(e, n)?;
        if parts.is_empty() || parts.iter().any(|t| t.0 != 1 || t.1 > 1 || t.3 > 1e6) {
            return None;
        }
        let q = parts.iter().map(|t| t.3).product::<f64>();
        let sum = |j: u32| parts.iter().filter(|t| t.1 == j).map(|t| t.2 * (q / t.3)).sum::<f64>();
        let (p, r) = (sum(1), sum(0));
        (q <= 1e6 && p.abs() <= 1e6 && r.abs() <= 1e6 && p != 0.0 && p.fract() == 0.0 && r.fract() == 0.0).then_some((p, r, q))
    }
    // sin π(t/q)、t = p n + r（整数）: t を 2q で割った余りから、q/2 で折り返す
    let sine = |p: f64, r: f64, q: f64| {
        let t = bin(BinOp::Add, bin(BinOp::Mul, num(p), Expr::Var(n.into())), num(r));
        let m = Expr::Call(Func::Mod, vec![t, num(2.0 * q)]);
        // m ∈ [0, 2q): 後ろ半分（m ≥ q）は −sin π(m − q)/q。前半は m と q − m の小さいほう
        let half = Expr::Call(Func::Mod, vec![m.clone(), num(q)]);
        let small = Expr::Call(Func::Min, vec![half.clone(), bin(BinOp::Sub, num(q), half)]);
        let sign = bin(BinOp::Sub, num(1.0), bin(BinOp::Mul, num(2.0), Expr::Call(Func::Floor, vec![bin(BinOp::Div, m, num(q))])));
        bin(BinOp::Mul, sign, Expr::Call(Func::Sin, vec![bin(BinOp::Div, bin(BinOp::Mul, Expr::Const(crate::parser::Constant::Pi), small), num(q))]))
    };
    body.rewrite(&|e| {
        let Expr::Call(f @ (Func::Sin | Func::Cos | Func::Tan), a) = e else { return None };
        let (p, r, q) = turns(a.first()?, n)?;
        // cos πu = sin π(u + 1/2)
        let sin = || sine(p, r, q);
        let cos = || sine(2.0 * p, 2.0 * r + q, 2.0 * q);
        Some(match f {
            Func::Sin => sin(),
            Func::Cos => cos(),
            _ => bin(BinOp::Div, sin(), cos()),
        })
    })
}

/// 数列は整数の位置だけで調べる。標本を連続して取る区間も設け、等比に増やした添字が周期と重なる場合を検出する。
pub(crate) fn sequence(
    sample: &mut dyn FnMut(&[f64]) -> Result<Vec<f64>, String>,
    variable: &str,
    graph: bool,
    start: f64,
) -> Result<(Option<Graph>, Report), String> {
    sequence_with(sample, variable, graph, start, false)
}

/// [`sequence`] の、項を添字によらず同じ手間で出せる式（1 つのプログラムに組めた `@lim` の本体）用。
/// 添字 4,096 までで決まらなければ遠くの添字も見る（[`far_value`]。#361）
pub(crate) fn sequence_closed_form(
    sample: &mut dyn FnMut(&[f64]) -> Result<Vec<f64>, String>,
    variable: &str,
    graph: bool,
    start: f64,
) -> Result<(Option<Graph>, Report), String> {
    sequence_with(sample, variable, graph, start, true)
}

fn sequence_with(
    sample: &mut dyn FnMut(&[f64]) -> Result<Vec<f64>, String>,
    variable: &str,
    graph: bool,
    start: f64,
    far: bool,
) -> Result<(Option<Graph>, Report), String> {
    match sequence_through(sample, variable, graph, start, 4_096, false, far) {
        Err(e) if e.contains("項が多すぎます") || e.contains("項の数を減らしてください") => {
            sequence_through(sample, variable, graph, start, 512, false, far)
        }
        result => result,
    }
}

/// 部分和の列 $S_n$（[`crate::convergence::PartialSums`] で累積したもの）の極限。添字は $2^{20}$ まで調べ、
/// 部分和の外挿（[`series_extrapolate`]）も使う。判定の言葉は数列と同じ
pub(crate) fn partial_sums(
    sample: &mut dyn FnMut(&[f64]) -> Result<Vec<f64>, String>,
    variable: &str,
    graph: bool,
    start: f64,
) -> Result<(Option<Graph>, Report), String> {
    sequence_through(sample, variable, graph, start, crate::convergence::MAX_TERMS as usize, true, false)
}

/// 部分和と同じ形で近づく列（広義積分の $F(R)$ を、$R$ を添字 $n$ の関数として並べたもの。文書 2 の X3）の極限。
/// 添字は `last` まで調べ、部分和の外挿も使う。判定の言葉は数列と同じ
pub(crate) fn accumulated(
    sample: &mut dyn FnMut(&[f64]) -> Result<Vec<f64>, String>,
    variable: &str,
    last: usize,
) -> Result<(Option<Graph>, Report), String> {
    sequence_through(sample, variable, true, 1.0, last, true, false)
}

/// 点ごとの数列の極限（[`crate::pointwise`]。文書 2 の X7）が、ほかの数列と同じ添字 4,096 までで有限の値が出なかったときに調べる添字の上限。
/// 部分和（X2）と同じ $2^{20}$（$\lim_{n\to\infty} x^n$ の $x = 0.999$ は、添字 4,096 では $0.999^{4096} \approx 0.017$ で、0 に近づくと言えない）。
/// 初めから $2^{20}$ にしないのは、$\left(1 + \frac{x}{n}\right)^n$ の $x = 0.015$ のように、$n$ を大きくすると丸めの雑音（$n$ に比例）が
/// 近づく量（$\frac{x^2}{2n}$）を上回り、振動と判定される列があるため
pub(crate) const POINTWISE_LAST: usize = 1 << 20;

/// 数列の極限（[`sequence_through`]）が調べる添字の 4 つの列: 倍々の添字、その 3/4 倍の添字、最後の続く 24 個、その 1/4 の所の続く 24 個。
/// 点ごとの極限（[`crate::pointwise`]）が、すべての点の標本を先にまとめて計算するのにも使う
pub(crate) fn sequence_inputs(start: f64, last: usize) -> [Vec<f64>; 4] {
    const BLOCK: usize = 24;
    let offset = start - 1.0;
    let indices: Vec<f64> = (2..=last.ilog2()).map(|k| offset + f64::from(1 << k)).collect();
    let shifted: Vec<f64> = (2..=last.ilog2()).map(|k| offset + f64::from(3 << (k - 2))).collect();
    let tail = |end: usize| -> Vec<f64> { (end - BLOCK + 1..=end).map(|n| offset + n as f64).collect() };
    [indices, shifted, tail(last), tail(last / 4)]
}

/// なめらかな式の片側の極限の外挿（点ごとの極限が、[`analyze`] の判定を調べ直すのに使う。文書 2 の X7）。
/// 標本 $s_k = f(a \pm H 2^{-k})$ が $L + c_1 h + c_2 h^2 + c_3 h^3 + \cdots$ のように $h$ の整数べきで近づくとき、
/// Richardson の外挿を 3 回重ねて $h, h^2, h^3$ の項を消し、続けて 6 個の値が 2 つの列でそろう所を探す。
/// 近づく先が ∞ の列（$t = 2^k$）も、$1/t$ の整数べきなら同じ形になる。
///
/// [`finite_estimate`] は一致を、窓の中のばらつき（$h$ に比例して縮む）に対して見る。極限が 0 に近い所
/// （$x \approx \pi/2$ での $\frac{\sin t - \sin x}{t - x}$）では、桁落ちの雑音と $h^2$ の残りのどちらかが必ず許す幅を超え、
/// 判定できない点が曲線の途中に穴として並んだ。ここでは一致を、**窓までの列（浅い所から窓の終わりまで）のばらつき**に対して見る
/// （小さい振幅の振動 $10^{-9} \sin(1/x)$ は、外挿の値がそろわないので通らない）。列全体のばらつきにしないのは、
/// 深い所で限りなく大きくなる振動（$\frac{1}{h} \sin \frac{1}{h}$）では、全体のばらつきが大きすぎて、浅い窓のずれが許す幅に入るため
pub(crate) fn smooth_estimate(a: &[f64], b: &[f64]) -> Option<f64> {
    smooth_estimate_within(a, b, 1e-9, false)
}

/// [`smooth_estimate`] の、窓のずれを許す幅（窓までの列のばらつきに対する比）を `rel` にしたもの。`shallowest` なら、
/// いちばんそろった窓でなく、許す幅に入ったいちばん浅い窓を使う。
///
/// 多変数の極限の経路（文書 2 の X0）は、浅い窓を 1e-9 で、出なければ 1e-7 で探す:
/// - 経路の上の値は小さい（$\frac12 f_{xx} s$ の係数が 0.06 ほど）のに、桁落ちの雑音は消し合う項（大きさ 1 ほど）の丸めで決まるので、
///   全微分の定義の式で、いちばんそろった窓が許す幅の 1.5 倍に留まった
/// - 近づく先のすぐそば（$s \approx 10^{-12}$ より深い所）で、標本が $1.76 \times 10^{-5} + a s$ のような偽の値にそろうことがある
///   （同じ値は並ばないので `repeats` で外れない）。いちばんそろった窓はそこになり、経路の両側（$h > 0$ と $h < 0$）で符号の違う値を選んで、
///   0 に近づく式を「存在しない」と言っていた。浅い窓は、式そのものの $h$ のべきの形を見ている
pub(crate) fn smooth_estimate_within(a: &[f64], b: &[f64], rel: f64, shallowest: bool) -> Option<f64> {
    let richardson = |s: &[f64]| -> Vec<f64> {
        let mut values = s.to_vec();
        for order in 1..=3 {
            let factor = f64::from((1u32 << order) - 1);
            values = values.windows(2).map(|w| w[1] + (w[1] - w[0]) / factor).collect();
        }
        values
    };
    let (ra, rb) = (richardson(a), richardson(b));
    // spread[k]: 浅い所から元の標本 k + 1 個までのばらつき（有限の値が無ければ −∞）
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    let spread: Vec<f64> = a
        .iter()
        .zip(b)
        .map(|(&u, &v)| {
            for w in [u, v].into_iter().filter(|w| w.is_finite()) {
                (lo, hi) = (lo.min(w), hi.max(w));
            }
            hi - lo
        })
        .collect();
    // 窓を深い所から浅い所まで全部見て、12 個の値のずれがいちばん小さい窓を使う（深い窓は丸めの雑音、浅い窓は消し残した
    // 高いべきの項でずれる。最初に許す幅に入った窓を使うと、雑音が許す幅いっぱいの値になり、左右の値が 10⁻⁹ の差で一致しなかった）
    // 近づく先のすぐそばの窓は、丸めで値が刻みに乗り（差の商は 2^{-16} などの刻みになる）、同じ値が並ぶ。刻みの上の値
    // （2xy ≈ 17.99999 の近くの 18）がそろうと、ずれ 0 の窓に見えて、偽の値を選んでいた。窓の元の標本に同じ値が 2 つあれば使わない
    let repeats = |s: &[f64], i: usize| {
        let raw = &s[i..(i + WINDOW + 3).min(s.len())];
        raw.iter().enumerate().any(|(k, v)| raw[k + 1..].contains(v))
    };
    let mut best: Option<(f64, f64)> = None;
    for i in 0..ra.len().min(rb.len()).saturating_sub(WINDOW - 1) {
        let window = || ra[i..i + WINDOW].iter().chain(&rb[i..i + WINDOW]);
        if window().any(|v| !v.is_finite()) || repeats(a, i) || repeats(b, i) {
            continue;
        }
        let estimate = window().sum::<f64>() / (2 * WINDOW) as f64;
        let deviation = window().fold(0.0_f64, |m, v| m.max((v - estimate).abs()));
        let scale = spread[(i + WINDOW + 2).min(spread.len() - 1)];
        if scale.is_finite() && deviation <= rel * scale.max(estimate.abs()) && best.is_none_or(|(d, _)| deviation < d) {
            best = Some((deviation, estimate));
            if shallowest {
                break;
            }
        }
    }
    best.map(|(_, estimate)| estimate)
}

/// 点ごとの極限の 1 点（文書 2 の X7）: [`analyze`] の判定を、なめらかな式の外挿（[`smooth_estimate`]）で調べ直す。
/// - 判定できなかった側・振動と判定した側・左右が一致しなかった両側は、外挿の値が出ればそれにする
///   （極限が 0 に近い所では、丸めの雑音が [`finite_estimate`] の許す幅を超えて、片側が振動と出ることがある。x ≈ π/2 での (sin t − sin x)/(t − x)）
/// - 有限の値が出た側は、外挿の値がそれと一致する（[`close`]）ときだけ置き換える（精度を上げるだけ）。[`analyze`] の値は、
///   値がそろった所の標本そのものなので、$h$ の項が 10⁻⁹ ほど残る（$x = -0.105$ での $\frac{(x+h)^3 - x^3}{h}$ が相対 1.2 × 10⁻⁸ ずれた）
/// - ±∞ と判定した側は調べ直さない。外挿の値が出なければ、[`analyze`] の判定のまま
pub(crate) fn pointwise_analyze(
    sample: &mut dyn FnMut(&[f64]) -> Result<Vec<f64>, String>,
    target: f64,
    side: i8,
) -> Result<Report, String> {
    let mut report = analyze(sample, "", target, side, None, false)?;
    let disagree = side == 0
        && target.is_finite()
        && matches!((report.left, report.right), (Behavior::Value(l), Behavior::Value(r)) if l.is_finite() && r.is_finite() && !close(l, r));
    let before = (report.left, report.right, matches!(report.outcome(), Outcome::Finite(_)), report.errors);
    for dir in [-1.0, 1.0] {
        // analyze が調べた側だけ（近づく先が ∞ なら、その向きの 1 本）
        let looked = if target.is_finite() { side == 0 || f64::from(side) == dir } else { target == dir * f64::INFINITY };
        let behavior = if dir < 0.0 { &mut report.left } else { &mut report.right };
        if !looked || matches!(*behavior, Behavior::Value(v) if !v.is_finite()) {
            continue;
        }
        let [a, b] = side_samples(sample, target, dir)?;
        let Some(v) = smooth_estimate(&a, &b) else { continue };
        match *behavior {
            Behavior::Value(old) if !disagree && !close(old, v) => {}
            _ => {
                *behavior = Behavior::Value(v);
                // 誤差の見積もりも、置き換えた値に対して（#357）
                report.errors[usize::from(dir > 0.0)] = error_of(&a, &b, v);
            }
        }
    }
    // 片側だけ置き換えると、左右がそれぞれ 10⁻⁹ ずれて一致しなくなることがある（x = −0.945 での (t² − x²)/(t − x)）。
    // 有限の極限だった点は、有限の極限のままにする
    if before.2 && !matches!(report.outcome(), Outcome::Finite(_)) {
        (report.left, report.right, report.errors) = (before.0, before.1, before.3);
    }
    Ok(report)
}

/// 点ごとの数列の極限で、先に調べる添字の上限（ほかの数列の極限 [`sequence`] と同じ）
pub(crate) const POINTWISE_FIRST: usize = 4_096;

/// 点ごとの数列の極限（文書 2 の X7）: 添字 [`POINTWISE_FIRST`] までで有限の値が出れば、それ（ほかの数列の極限と同じ判定）。
/// 出なければ [`POINTWISE_LAST`] まで調べ直す。それでも判定できず、$\lvert a_n\rvert$ が限りなく大きくなる（符号が入れ替わる
/// $(-2)^n$。同じ符号の $2^n$ は ∞ と判定される）なら、有限の極限は無い（振動）
pub(crate) fn pointwise_sequence(sample: &mut dyn FnMut(&[f64]) -> Result<Vec<f64>, String>, start: f64) -> Result<Report, String> {
    pointwise_sequence_to(sample, start, POINTWISE_LAST)
}

/// [`pointwise_sequence`] の、調べ直す添字の上限を `last` にしたもの（入れ子の … の点。文書 19 の EL4）
pub(crate) fn pointwise_sequence_to(
    sample: &mut dyn FnMut(&[f64]) -> Result<Vec<f64>, String>, start: f64, last: usize,
) -> Result<Report, String> {
    let (_, first) = sequence_through(sample, "", false, start, POINTWISE_FIRST, false, false)?;
    if matches!(first.outcome(), Outcome::Finite(_)) {
        return Ok(first);
    }
    let (_, mut report) = sequence_through(sample, "", false, start, last, false, false)?;
    if report.outcome() == Outcome::Unknown {
        let [indices, shifted, ..] = sequence_inputs(start, last);
        let mut size = |xs: &[f64]| -> Result<Vec<f64>, String> { Ok(sample(xs)?.into_iter().map(f64::abs).collect()) };
        if growing(&size(&indices)?, 1e6).is_some() && growing(&size(&shifted)?, 1e6).is_some() {
            report.right = Behavior::Oscillates;
        }
    }
    Ok(report)
}

/// 点ごとの数列の極限の、添字 `last` までだけの判定（調べ直さない。入れ子の … の点。文書 19 の EL4）
pub(crate) fn pointwise_sequence_upto(
    sample: &mut dyn FnMut(&[f64]) -> Result<Vec<f64>, String>, start: f64, last: usize,
) -> Result<Report, String> {
    Ok(sequence_through(sample, "", false, start, last, false, false)?.1)
}

/// 振れながらゆっくり近づく数列（$\frac{\sin n}{n}$・$\frac{\cos n}{n^2}$。#361）の極限: 添字 4,096 までの続いた項は $\pm 2 \times 10^{-4}$ ほど振れて
/// 値が決まらない（$\frac{\sin n}{\sqrt n}$ は「振動」と読んでいた）が、連続の $x \to \infty$（[`side_inputs`]）と同じく遠くの添字（整数の $2^k$ とその $\frac{181}{128}$ 倍。$k = 13, \dots, 47$）では値がそろう。
/// 遠くの項だけでは $(-1)^n$ を 1 と読む（$2^k$ はどれも偶数）ので、**続いた項の区間（`near`・添字 4,096 の手前）の値からの離れ方が、
/// その 1/4 の所の区間（`earlier`）の 0.8 倍より縮んでいるときだけ**その値を採る（$(-1)^n$ は 2 のまま縮まない）。
/// 遠くの項を計算できない式（和・漸化式の項の上限の誤り）は None（今までどおり）。
/// 見るのは 1 つのプログラムに組めた `@lim` の数列（[`sequence_closed_form`]）だけ: 入れ子の … ・点ごとの数列は、項を 1 つ出すのに添字の回数だけ反復するので、
/// $2^{47}$ 番目は終わらない（2026-12-17 に `ellipsis` のテストが止まった）。本体に積分などを含む標本も重いので見ない
fn far_value(sample: &mut dyn FnMut(&[f64]) -> Result<Vec<f64>, String>, start: f64, near: &[f64], earlier: &[f64]) -> Option<f64> {
    const FIRST: i32 = 13;
    const LAST: i32 = 47;
    let offset = start - 1.0;
    let at = |scale: f64| -> Vec<f64> { (FIRST..=LAST).map(|k| offset + scale * 2.0_f64.powi(k)).collect() };
    let a = sample(&at(1.0)).ok()?;
    let b = sample(&at(181.0 / 128.0)).ok()?;
    let Behavior::Value(v) = behavior_of(&a, &b) else { return None };
    if !v.is_finite() {
        return None;
    }
    let off = |ys: &[f64]| ys.iter().map(|y| if y.is_finite() { (y - v).abs() } else { f64::INFINITY }).fold(0.0, f64::max);
    let (last, previous) = (off(near), off(earlier));
    (last.is_finite() && previous.is_finite() && last < 0.8 * previous).then_some(v)
}

/// 振れ幅を見る遠くの区間 $[2^k, 2^{k+1}]$ の $k$（[`far_value`] と同じ 13〜47）と、区間ごとに見る所の数
const DECAY_FIRST: i32 = 13;
const DECAY_LAST: i32 = 47;
/// 区間を 12 等分した所ごとに、続いた 2 つの添字（$m$・$m + 1$）を見る（$(-1)^n$ の偶奇・$\sin n$ の位相を区間ごとにそろえて拾う）
const DECAY_PAIRS: usize = 12;
/// 振れ幅が「そろって縮む」と言う下限（D8）。$n^{-0.25}$ でも $n = 2^{47}$ で $\pm 3 \times 10^{-4}$ ほど残る
const DECAY_MIN_P: f64 = 0.25;

/// [`slow_decay`] が見る位置: $k = 13, \dots, 47$ の区間ごとに $2 \cdot 12$ 個（$m_j = 2^k + \lfloor j 2^k / 12 \rfloor$ と $m_j + 1$）を
/// `dir · (offset + scale · m)` にしたもの。数列は `offset` = 初めの添字 − 1・`scale` = 1、連続の $x \to \pm\infty$ は
/// `scale` = 181/128（[`side_inputs`] のずらした列と同じ。整数だけを見ると $\sin(2\pi x)$ が 0 に見える）
fn decay_inputs(offset: f64, scale: f64, dir: f64) -> Vec<f64> {
    let mut xs = Vec::with_capacity((DECAY_LAST - DECAY_FIRST + 1) as usize * 2 * DECAY_PAIRS);
    for k in DECAY_FIRST..=DECAY_LAST {
        let base = 2.0_f64.powi(k);
        for j in 0..DECAY_PAIRS {
            let m = base + (j as f64 * base / DECAY_PAIRS as f64).floor();
            xs.extend([m, m + 1.0].map(|m| dir * (offset + scale * m)));
        }
    }
    xs
}

/// 振れ幅のゆっくり縮む極限の判定（[`slow_decay`]）
#[derive(Debug, PartialEq)]
enum SlowDecay {
    /// 振れの中心の値と `[p, 最後の区間に残る振れ幅の半分]`
    Converges(f64, [f64; 2]),
    /// 振れ幅は縮んでいる（3 つの区間とも $p \ge 0.05$）が、値を言えるほどではない: 「振動」とは言わない
    Shrinking,
    /// 振れ幅が縮まない（$(-1)^n$・$\sin n$・$\sin(\ln n)$）か、値が有限でない
    No,
}

/// 振れ幅のゆっくり縮む極限（D8・#362。$\frac{\sin n}{\sqrt n}$）: [`decay_inputs`] の位置の値 `values` を区間ごとに分け、
/// 区間の振れ幅 $w_k$（最大 − 最小）と振れの中心 $c_k$（最大と最小の中央）を求める。$\log_2 w_k$ の $k$ への傾き $-p$ を、
/// $k$ を 3 つに分けた所（13〜24・25〜36・37〜47）ごとに最小 2 乗で求め、
/// - 3 つとも $p \ge 0.25$ で、そろい（最小が最大の 0.7 倍以上）、最後の区間の中心 $v$ がどの区間の [最小, 最大] にも
///   最後の振れ幅の半分 $r$ の余裕で入れば、$v$ に収束（$\lvert v\rvert \le r$ なら 0、ほかは $r$ の桁に丸める）。
///   中心が区間の外へ動き続ける列（$\sin(\ln n)$ は区間の中の振れ幅だけなら $n^{-1}$ で縮む・ゆっくり 0 へ減る $n^{-0.3}$）は、ここで外れる
/// - 3 つとも $p \ge 0.05$ なら [`SlowDecay::Shrinking`]（$(-1)^n n^{-0.1}$）
fn slow_decay(values: &[f64]) -> SlowDecay {
    let block = 2 * DECAY_PAIRS;
    let count = (DECAY_LAST - DECAY_FIRST + 1) as usize;
    if values.len() != count * block || values.iter().any(|v| !v.is_finite()) {
        return SlowDecay::No;
    }
    let ranges: Vec<(f64, f64)> = values
        .chunks_exact(block)
        .map(|c| c.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), &v| (lo.min(v), hi.max(v))))
        .collect();
    if ranges.iter().any(|&(lo, hi)| hi <= lo) {
        return SlowDecay::No;
    }
    let logs: Vec<f64> = ranges.iter().map(|&(lo, hi)| (hi - lo).log2()).collect();
    // 傾き（最小 2 乗）の符号を変えたもの = p
    let rate = |ys: &[f64]| {
        let n = ys.len() as f64;
        let mean_x = (n - 1.0) / 2.0;
        let mean_y = ys.iter().sum::<f64>() / n;
        let (sxy, sxx) = ys.iter().enumerate().fold((0.0, 0.0), |(sxy, sxx), (i, &y)| {
            let dx = i as f64 - mean_x;
            (sxy + dx * (y - mean_y), sxx + dx * dx)
        });
        -sxy / sxx
    };
    let third = count.div_ceil(3);
    let rates: Vec<f64> = logs.chunks(third).map(rate).collect();
    let lo = rates.iter().copied().fold(f64::INFINITY, f64::min);
    let hi = rates.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    if lo >= DECAY_MIN_P && lo >= 0.7 * hi {
        let (last_lo, last_hi) = ranges[count - 1];
        let residual = 0.5 * (last_hi - last_lo);
        let center = 0.5 * (last_lo + last_hi);
        if ranges.iter().all(|&(lo, hi)| lo - residual <= center && center <= hi + residual) {
            let value = if center.abs() <= residual {
                0.0
            } else {
                // r の桁（10^⌈log₁₀ r⌉）に丸める（1 + sin n / √n の 1.000000003 を 1 に）
                let digits = -residual.log10().ceil() as i32;
                let unit = 10f64.powi(digits.abs());
                if digits >= 0 { (center * unit).round() / unit } else { (center / unit).round() * unit }
            };
            return SlowDecay::Converges(value, [rate(&logs), residual]);
        }
    }
    if lo >= 0.05 { SlowDecay::Shrinking } else { SlowDecay::No }
}

/// 連続の $x \to \pm\infty$ の極限で、判定できない・振動と言った側を、振れ幅のゆっくり縮む極限（[`slow_decay`]。D8・#362）として調べ直す。
/// $\frac{\sin x}{\sqrt x}$ は振れの中心 0 に収束、振れ幅が縮むだけ（$x^{-0.1}\sin x$）なら「振動」と言わずに判定できない。
/// 1 つのプログラムに組めた `@lim` の本体（`expand.rs` の `limit_form`）だけが使う（標本が重い本体・点ごとの極限では見ない）
pub(crate) fn settle_slow_decay(sample: &mut dyn FnMut(&[f64]) -> Result<Vec<f64>, String>, report: &mut Report) -> Result<(), String> {
    if !report.target.is_infinite() {
        return Ok(());
    }
    let dir = report.target.signum();
    let side = if dir > 0.0 { &mut report.right } else { &mut report.left };
    if !matches!(side, Behavior::Unknown | Behavior::Oscillates) {
        return Ok(());
    }
    match slow_decay(&sample(&decay_inputs(0.0, 181.0 / 128.0, dir))?) {
        SlowDecay::Converges(v, d) => {
            *side = Behavior::Value(v);
            report.decay = Some(d);
        }
        SlowDecay::Shrinking => *side = Behavior::Unknown,
        SlowDecay::No => {}
    }
    Ok(())
}

fn sequence_through(
    sample: &mut dyn FnMut(&[f64]) -> Result<Vec<f64>, String>, variable: &str, graph: bool, start: f64, last: usize,
    series: bool, far: bool,
) -> Result<(Option<Graph>, Report), String> {
    let [indices, shifted, near_at, earlier_at] = sequence_inputs(start, last);
    let a = sample(&indices)?;
    let b = sample(&shifted)?;
    let near = sample(&near_at)?;
    let earlier = sample(&earlier_at)?;
    let max_error = |ys: &[f64], value: f64| {
        ys.iter().map(|y| if y.is_finite() { (y - value).abs() } else { f64::INFINITY }).fold(0.0, f64::max)
    };
    // 急に収束する列では、初期の外挿より十分離れた 2 つの連続区間の一致を優先する。
    let plateau = a.last().copied().filter(|&v| {
        a.iter().rev().take(3).chain(b.iter().rev().take(3)).chain(&earlier).chain(&near).all(|&y| close(y, v))
    });
    let finite = plateau.or_else(|| finite_estimate(&a, &b))
        .or_else(|| sequence_extrapolate(&a, &b))
        .or_else(|| series.then(|| series_extrapolate(&a, &b)).flatten())
        .filter(|&v| {
            let previous = max_error(&earlier, v);
            let last = max_error(&near, v);
            // 最後の項の区間の誤差が、丸め誤差の程度か、前の区間より縮んでいること（10⁻⁸ 以下ならよい、としていたので、
            // 1 + 10⁻⁹ (−1)ⁿ が 1.000000001 に収束と出ていた。#115）
            last.is_finite() && (last <= 1e-11 * v.abs() || (previous.is_finite() && last < 0.8 * previous))
        });
    let width = |v: &[f64]| max_error(v, v[0]);
    let divergent = || {
        let fast = || growing(&a, 32.0).filter(|&sign| growing(&b, 32.0) == Some(sign));
        // ゆっくりしたべき（n^{1/3}・n^{0.45}。#320）。部分和・広義積分の列（`series`）は収束の目安（convergence.rs）が別に調べるので、ここでは見ない
        let slow = || power_growth(&a).filter(|&sign| !series && power_growth(&b) == Some(sign));
        let sign = fast().or_else(|| logarithmic(&a, &b)).or_else(slow)?;
        let bound = a.iter().rev().find(|y| y.is_finite())?.abs() / 4.0;
        near.iter().all(|v| v.signum() == sign.signum() && v.abs() > bound).then_some(sign)
    };
    let mut right = if let Some(v) = finite.or_else(divergent) {
        Behavior::Value(v)
    } else if oscillates(&near) && width(&near) >= 0.5 * width(&earlier) {
        Behavior::Oscillates
    } else {
        Behavior::Unknown
    };
    if matches!(right, Behavior::Unknown) {
        if let Some(inf) = overflowed(sample, start, (&indices, &a), &b, &near)? {
            right = Behavior::Value(inf);
        }
    }
    let mut decay = None;
    if matches!(right, Behavior::Unknown | Behavior::Oscillates) && far {
        if let Some(v) = far_value(sample, start, &near, &earlier) {
            right = Behavior::Value(v);
        } else if let Ok(values) = sample(&decay_inputs(start - 1.0, 1.0, 1.0)) {
            // 振れ幅のゆっくり縮む列（D8・#362）。続いた項の区間（添字 4,096 の手前）の離れ方も、その 1/4 の所より縮んでいること（far_value と同じ）
            match slow_decay(&values) {
                SlowDecay::Converges(v, d) if {
                    let off = |ys: &[f64]| ys.iter().map(|y| if y.is_finite() { (y - v).abs() } else { f64::INFINITY }).fold(0.0, f64::max);
                    let (last, previous) = (off(&near), off(&earlier));
                    last.is_finite() && previous.is_finite() && last < 0.8 * previous
                } => {
                    right = Behavior::Value(v);
                    decay = Some(d);
                }
                SlowDecay::Converges(..) | SlowDecay::Shrinking => right = Behavior::Unknown,
                SlowDecay::No => {}
            }
        }
    }
    let cycle = if matches!(right, Behavior::Oscillates) { cycle(&near_at, &near, &earlier_at, &earlier) } else { Vec::new() };
    let mut report = Report {
        variable: variable.to_string(), target: f64::INFINITY, side: 0, left: Behavior::Unknown, right, defined: None,
        sequence: true, lesson: Vec::new(), convergence: None, cycle, errors: [f64::NAN; 2], decay,
    };
    if !graph {
        return Ok((None, report));
    }
    let xs: Vec<_> = (0..256).map(|i| start + f64::from(i)).collect();
    let mut shown: Vec<_> = sample(&xs)?.into_iter().zip(xs).map(|(y, x)| [x, y]).collect();
    for (xs, ys) in [(indices, a), (shifted, b), (earlier_at, earlier), (near_at, near)] {
        shown.extend(xs.into_iter().zip(ys).map(|(x, y)| [x, y]));
    }
    shown.sort_by(|a, b| a[0].total_cmp(&b[0]));
    shown.dedup_by(|a, b| a[0] == b[0]);
    report.lesson = shown.clone();
    Ok((Some(Graph::Sequence(shown)), report))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 片側の標本の列（[`side_inputs`] の位置での `f` の値）からの判定
    fn side(f: impl Fn(f64) -> f64, point: f64, dir: f64) -> Option<f64> {
        let [a, b] = side_inputs(point, dir).map(|xs| xs.map(&f));
        behavior_of(&a, &b).value()
    }

    #[test]
    fn values_that_still_shrink_are_not_the_limit() {
        // 1/t（t → ∞）の最後の標本は 2⁻⁴⁷ ≈ 7.1 × 10⁻¹⁵。画面（WASM）でも同じ列なので、これを値として出していた
        assert_eq!(side(|t| 1.0 / t, f64::INFINITY, 1.0), Some(0.0));
        assert_eq!(side(|t| 1.0 / t, f64::NEG_INFINITY, -1.0), Some(0.0));
        assert_eq!(side(|x| x * x, 0.0, 1.0), Some(0.0));
        assert_eq!(side(|x| x * (1.0 / x).sin(), 0.0, -1.0), Some(0.0));
        // 外挿が効くと、0 に近い本当の値も出る（最後の標本の 1.007 × 10⁻¹² ではない）
        let v = side(|t| 1e-12 + 1.0 / t, f64::INFINITY, 1.0).unwrap();
        assert!((v - 1e-12).abs() <= 1e-24, "{v:e}");
        // 値がそろった（ばらつきが値よりずっと小さい）小さい極限は 0 にしない
        assert_eq!(side(|x| 1e-20 * x.sin() / x, 0.0, 1.0), Some(1e-20));
        let v = side(|x| 1.0 + x, 0.0, 1.0).unwrap();
        assert!((v - 1.0).abs() <= 1e-14, "{v}");
    }

    /// 浅い所であふれる発散（#319）とゆっくりしたべきの発散（#320）
    #[test]
    fn overflowing_and_slow_powers() {
        let near = |f: &dyn Fn(f64) -> f64| -> Vec<f64> { (0..STEPS).map(|k| f(0.25 * 0.5_f64.powi(k as i32))).collect() };
        // e^{1/s²}（s = 0.25 · 2^{−k}）: 有限の 3 個の後、最後まで +∞
        assert_eq!(overflowing(&near(&|s| (1.0 / (s * s)).exp()), 1e6), Some(f64::INFINITY));
        // あふれる前が 2 個だけ・増え方が遅い（10^{308}(2 − x)）・途中で NaN（∞ · 0）になる列は言わない
        assert_eq!(overflowing(&[1e300, 1e306, f64::INFINITY, f64::INFINITY], 1e6), None);
        assert_eq!(overflowing(&[1.6e308, 1.7e308, 1.75e308, f64::INFINITY], 1e6), None);
        assert_eq!(overflowing(&[1e10, 1e100, 1e200, f64::INFINITY, f64::NAN], 1e6), None);
        // べき x^{−1/3}・−x^{−0.2}・数列 n^{0.45}
        assert_eq!(power_growth(&near(&|x| x.powf(-1.0 / 3.0))), Some(f64::INFINITY));
        assert_eq!(power_growth(&near(&|x| -x.powf(-0.2))), Some(f64::NEG_INFINITY));
        let seq = |f: &dyn Fn(f64) -> f64| -> Vec<f64> { (2..=12).map(|k| f(f64::from(1 << k))).collect() };
        assert_eq!(power_growth(&seq(&|n| n.powf(0.45))), Some(f64::INFINITY));
        // 対数の発散・ゆっくり収束する列・傾きが 0.1 より小さいべきは言わない
        assert_eq!(power_growth(&seq(&|n| n.ln().powi(2))), None);
        assert_eq!(power_growth(&seq(&|n| 1000.0 * (1.0 - n.powf(-0.001)))), None);
        assert_eq!(power_growth(&near(&|x| x.powf(-0.05))), None);
        // 浅い所で減ってから、深い所だけ c/r で増える（桁落ちの雑音の形）列は言わない
        assert_eq!(power_growth(&near(&|x| x + 1e-16 / x)), None);
    }

    /// 振れ幅のゆっくり縮む極限（D8・#362）: 縮み方がそろい、振れの中心が動かない列だけ値にする
    #[test]
    fn slow_decay_needs_steady_shrinking_and_center() {
        let judge = |f: fn(f64) -> f64| slow_decay(&decay_inputs(0.0, 1.0, 1.0).into_iter().map(f).collect::<Vec<_>>());
        let SlowDecay::Converges(v, [p, r]) = judge(|n| n.sin() / n.sqrt()) else { panic!("sin n / √n") };
        assert!(v == 0.0 && (p - 0.5).abs() < 0.02 && (2e-8..2e-7).contains(&r), "{v} {p} {r:e}");
        let SlowDecay::Converges(v, _) = judge(|n| 1.0 + n.sin() / n.sqrt()) else { panic!("1 + sin n / √n") };
        assert_eq!(v, 1.0);
        // 縮まない（sin n）・区間ごとの振れ幅がそろわない（sin(ln n)）
        assert_eq!(judge(f64::sin), SlowDecay::No);
        assert_eq!(judge(|n| n.ln().sin()), SlowDecay::No);
        // p = 0.1 は縮むだけ、振れの中心が 1/ln n で動く列は値にしない
        assert_eq!(judge(|n| if n % 2.0 == 0.0 { 1.0 } else { -1.0 } * n.powf(-0.1)), SlowDecay::Shrinking);
        assert!(!matches!(judge(|n| 1.0 / n.ln() + n.sin() / n.sqrt()), SlowDecay::Converges(..)));
        // ゆっくり 0 へ減るだけの n^(−0.3) は、最後の区間の中心（5 × 10⁻⁵）を値にしない
        assert!(!matches!(judge(|n| n.powf(-0.3)), SlowDecay::Converges(..)));
    }

    /// 有限の値の誤差の見積もり（#317・#318）: いちばん寄った窓の離れ方
    #[test]
    fn error_of_the_closest_window() {
        let a: Vec<f64> = (0..STEPS).map(|k| 2.0 + 0.5_f64.powi(k as i32)).collect();
        let b: Vec<f64> = (0..STEPS).map(|k| 2.0 + 1.5 * 0.5_f64.powi(k as i32)).collect();
        assert_eq!(error_of(&a, &b, 2.0), 1.5 * 0.5_f64.powi((STEPS - WINDOW) as i32));
        assert_eq!(error_of(&[1.0; STEPS], &[1.0; STEPS], 1.0), 0.0);
        assert_eq!(error_of(&[f64::NAN; STEPS], &[1.0; STEPS], 1.0), f64::INFINITY);
    }
}
