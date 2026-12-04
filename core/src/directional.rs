//! 点での方向微分を、定義の極限でも求める（文書 2 `docs/plan-analysis.md` の W1。2.3・2.4）。
//!
//! $D_{\mathbf u} f(\mathbf a) = \lim_{h \to 0} \frac{f(\mathbf a + h\hat{\mathbf u}) - f(\mathbf a)}{h}$ を 1 変数の極限
//! （`limit.rs` の `analyze`。両側）で求め、記号微分の値 $S = \nabla f \cdot \hat{\mathbf u}$（W0）とくらべる。
//! 一致すれば $S$、食い違えば極限の値、両側の極限が無ければ値なし。
//!
//! 「この点で f は微分可能ではありません」は、数値の誤差を見込んでも言える理由があるときだけ言う（2.3）:
//! 方向微分が有限でない・偏微分（これも定義の極限）から作った $\nabla f \cdot \hat{\mathbf u}$ と定義の極限が違う・
//! 向きについて 1 次でない（2 変数）・ほかの向きで両側の方向微分が無い。
//! **$S$ と極限が食い違うだけでは言わない**: 場合分けの式の境目の点では、記号微分は点の側の式の導関数を使うので、
//! 微分可能な点でも $S$ が本当の $\nabla f \cdot \hat{\mathbf u}$ と違うことがある（原点だけ 0 と書いた $x + y$）。
//! $\sqrt[3]{x^3}$ の原点のように、微分可能でも $S$ が計算できない（0 割り）こともある。
//!
//! 極限の標本には、`removable_quotient`（Taylor 係数の商）を使わない。Taylor 係数は記号微分と同じ計算なので、
//! 微分可能でない点で $S$ と同じ（間違った）値を返し、食い違いを隠してしまう。

use crate::eval::{Params, Program};
use crate::limit::{self, Behavior};
use crate::parser::{BinOp, Expr};
use num_complex::Complex64 as C;
use std::f64::consts::FRAC_1_SQRT_2;

/// 2 つの値を同じとみなす幅（相対。小さい値では絶対の 10⁻⁶）。極限の外挿の確かさ（`limit.rs` の close の 10⁻⁹）の 1000 倍で、
/// 2.3 の「誤差の見積もりの 100 倍以上違うときだけ言う」に余裕を持たせた
pub const AGREE: f64 = 1e-6;

/// 1 つの向きの、両側の極限の様子
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Along {
    /// 数値で判定できない
    Unknown,
    /// 両側の極限（±∞ も）
    Value(f64),
    /// 振動する（極限は無い）
    Oscillates,
    /// 左右の極限が違う（両側の極限は無い）
    Split { left: f64, right: f64 },
}

/// 片側の極限の様子
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Side {
    Unknown,
    Value(f64),
    Oscillates,
}

impl From<Behavior> for Side {
    fn from(b: Behavior) -> Self {
        match b {
            Behavior::Value(v) => Self::Value(v),
            Behavior::Oscillates => Self::Oscillates,
            Behavior::Unknown => Self::Unknown,
        }
    }
}

/// 画面に出す値
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shown {
    /// 方向微分は無い（f(a) が定義されない・両側の極限が無い・振動する）。値は NaN
    Nothing,
    /// 記号の値 S（定義の極限と一致）
    Symbolic,
    /// 定義の極限（S と食い違う）
    Limit,
    /// 定義の極限が数値で判定できないので、S を出す（確かめていないことを添える）
    Unchecked,
    /// 判定できない（S も無いか、微分可能でないと分かっていて S を使えない）。値は出さない（NaN）
    Undecided,
}

/// 「この点で f は微分可能ではありません」と言える理由（2.3。違いが [`AGREE`] を超えるときだけ）
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Broken {
    /// この向きの方向微分が有限でない（±∞）
    Infinite,
    /// 偏微分（定義の極限）から作った ∇f·û と、この向きの定義の極限が違う
    Gradient,
    /// 方向微分が向きについて 1 次でない（2 変数だけ。8 方向の値が A cos θ + B sin θ の形でない）
    Nonlinear,
    /// ほかの向きで、両側の有限の方向微分が無い。2 変数は θ = kπ/4 の k（0〜3）、3 変数は座標の軸の番号
    OtherDirection(usize),
}

/// 点での方向微分の確かめの結果
#[derive(Clone, Debug, PartialEq)]
pub struct DirReport {
    /// 変数の数（2 か 3）
    pub dims: usize,
    /// 中身の関数の名前（説明の文に使う。`D_u g(1, 2)` なら `g`、式に掛けたなら `f`）
    pub name: String,
    /// 記号微分の値 S = ∇f·û（計算できなければ NaN）
    pub symbolic: f64,
    /// f(a) が有限の実数か
    pub defined: bool,
    /// この向きの、両側の定義の極限
    pub along: Along,
    /// この向きの、右（h → 0⁺）の極限
    pub right: Side,
    /// 偏微分（定義の極限）から作った ∇f·û。偏微分のどれかが有限の値でなければ None
    pub gradient: Option<f64>,
    /// 方向微分が向きについて 1 次か（2 変数で、8 方向の両側の極限が全部有限のときだけ）
    pub linear: Option<bool>,
    /// 微分可能でないと言える理由
    pub broken: Option<Broken>,
    pub shown: Shown,
}

impl DirReport {
    /// 式の値として出す数（値が無い・出さないなら NaN）
    pub fn value(&self) -> f64 {
        match (self.shown, self.along) {
            (Shown::Symbolic | Shown::Unchecked, _) => self.symbolic,
            (Shown::Limit, Along::Value(l)) => l,
            _ => f64::NAN,
        }
    }

    /// 画面に渡す並び（`MeshResult::ddir_report`）:
    /// `[S, 両側の状態, 両側の値, 右の状態, 右の値, 1 次か, 出した値, 理由, 偏微分からの ∇f·û, 理由の向き, 変数の数]`。
    /// - 両側の状態: 0 判定できない、1 有限、2 無限、3 振動、4 左右が違う、5 f(a) が定義されない
    /// - 右の状態: 0 判定できない、1 有限、2 無限、3 振動
    /// - 1 次か: 0 いいえ、1 はい、2 分からない（3 変数・両側の極限が無い向きがある）
    /// - 出した値: 0 無い、1 記号の値、2 定義の極限、3 記号の値（極限で確かめられない）、4 判定できない（値なし）
    /// - 理由（微分可能でない）: 0 言えない、1 方向微分が有限でない、2 偏微分からの ∇f·û と違う、3 1 次でない、4 ほかの向き
    /// - 理由の向き: 理由 4 のとき、2 変数は θ = kπ/4 の k、3 変数は座標の番号（ほかは NaN）
    pub fn flatten(&self) -> Vec<f64> {
        let (state, value) = match (self.defined, self.along) {
            (false, _) => (5.0, f64::NAN),
            (_, Along::Unknown) => (0.0, f64::NAN),
            (_, Along::Value(v)) => (if v.is_finite() { 1.0 } else { 2.0 }, v),
            (_, Along::Oscillates) => (3.0, f64::NAN),
            (_, Along::Split { .. }) => (4.0, f64::NAN),
        };
        let (right_state, right) = match self.right {
            Side::Unknown => (0.0, f64::NAN),
            Side::Value(v) => (if v.is_finite() { 1.0 } else { 2.0 }, v),
            Side::Oscillates => (3.0, f64::NAN),
        };
        let linear = match self.linear {
            Some(false) => 0.0,
            Some(true) => 1.0,
            None => 2.0,
        };
        let shown = match self.shown {
            Shown::Nothing => 0.0,
            Shown::Symbolic => 1.0,
            Shown::Limit => 2.0,
            Shown::Unchecked => 3.0,
            Shown::Undecided => 4.0,
        };
        let (reason, direction) = match self.broken {
            None => (0.0, f64::NAN),
            Some(Broken::Infinite) => (1.0, f64::NAN),
            Some(Broken::Gradient) => (2.0, f64::NAN),
            Some(Broken::Nonlinear) => (3.0, f64::NAN),
            Some(Broken::OtherDirection(k)) => (4.0, k as f64),
        };
        vec![
            self.symbolic,
            state,
            value,
            right_state,
            right,
            linear,
            shown,
            reason,
            self.gradient.unwrap_or(f64::NAN),
            direction,
            self.dims as f64,
        ]
    }
}

/// 2 つの値が、数値の誤差を見込んで同じか（±∞ は同じ符号どうしだけ）
pub fn same(a: f64, b: f64) -> bool {
    a == b || (a.is_finite() && b.is_finite() && (a - b).abs() <= AGREE * a.abs().max(b.abs()).max(1.0))
}

fn along(left: Behavior, right: Behavior) -> Along {
    match (left, right) {
        (Behavior::Value(l), Behavior::Value(r)) if same(l, r) => Along::Value(if l == r { l } else { 0.5 * l + 0.5 * r }),
        (Behavior::Value(l), Behavior::Value(r)) => Along::Split { left: l, right: r },
        (Behavior::Oscillates, _) | (_, Behavior::Oscillates) => Along::Oscillates,
        _ => Along::Unknown,
    }
}

/// 両側の有限の値
fn finite(a: Along) -> Option<f64> {
    match a {
        Along::Value(v) if v.is_finite() => Some(v),
        _ => None,
    }
}

/// 両側の有限の方向微分が無いと言える（左右が違う・±∞）
fn missing(a: Along) -> bool {
    matches!(a, Along::Split { .. }) || matches!(a, Along::Value(v) if !v.is_finite())
}

/// 変数の名前（利用者が打てない名前）: h と、向きの成分
const H: &str = "#h";
const DIR: [&str; 3] = ["#c0", "#c1", "#c2"];

/// 点 `a`・単位ベクトル `u_hat` での方向微分を確かめる。`f` は座標 `vars`（x, y か x, y, z）の式、`symbolic` は記号の値 S。
/// 使ったパラメータの名前も返す（定義の極限の値を数にして式に入れるので、パラメータが変わったら計算し直すため）。
/// `f` がコンパイルできない（座標とパラメータのほかの名前を含む）なら誤り
pub fn check(f: &Expr, vars: &[&str], a: &[f64], u_hat: &[f64], symbolic: f64, params: &Params) -> Result<(DirReport, Vec<String>), String> {
    let n = vars.len();
    assert!((2..=3).contains(&n) && a.len() == n && u_hat.len() == n);
    // f(a)
    let at = Program::compile_with(f, vars, params)?;
    let mut used = at.used_params().to_vec();
    let cols: Vec<[f64; 1]> = a.iter().map(|v| [*v]).collect();
    let refs: Vec<&[f64]> = cols.iter().map(|c| c.as_slice()).collect();
    let mut out = [C::default()];
    at.eval_batch(&refs, &mut out);
    let fa = limit::real_sample(out[0]);
    let mut report = DirReport {
        dims: n,
        name: "f".into(),
        symbolic,
        defined: fa.is_finite(),
        along: Along::Unknown,
        right: Side::Unknown,
        gradient: None,
        linear: None,
        broken: None,
        shown: Shown::Nothing,
    };
    if !report.defined {
        return Ok((report, used));
    }
    // q(h) = (f(a + h c) − f(a)) / h（c は向き。変数は h と c の成分）
    let h = Expr::Var(H.into());
    let shifted = f.substitute(&|v: &str| {
        let i = vars.iter().position(|x| *x == v)?;
        let step = Expr::Bin(BinOp::Mul, Box::new(h.clone()), Box::new(Expr::Var(DIR[i].into())));
        Some(Expr::Bin(BinOp::Add, Box::new(Expr::Num(a[i])), Box::new(step)))
    });
    let q = Expr::Bin(BinOp::Div, Box::new(Expr::Bin(BinOp::Sub, Box::new(shifted), Box::new(Expr::Num(fa)))), Box::new(h));
    let names: Vec<&str> = std::iter::once(H).chain(DIR[..n].iter().copied()).collect();
    let q = Program::compile_with(&q, &names, params)?;
    for p in q.used_params() {
        if !used.contains(p) {
            used.push(p.clone());
        }
    }
    let limit_along = |c: &[f64]| -> Result<(Along, Side), String> {
        let mut sample = |hs: &[f64]| -> Result<Vec<f64>, String> {
            let fixed: Vec<Vec<f64>> = c.iter().map(|ci| vec![*ci; hs.len()]).collect();
            let inputs: Vec<&[f64]> = std::iter::once(hs).chain(fixed.iter().map(Vec::as_slice)).collect();
            let mut out = vec![C::default(); hs.len()];
            q.eval_batch(&inputs, &mut out);
            Ok(out.into_iter().map(limit::real_sample).collect())
        };
        let r = limit::analyze(&mut sample, H, 0.0, 0, None, false)?;
        Ok((along(r.left, r.right), r.right.into()))
    };
    let (main, right) = limit_along(u_hat)?;
    report.along = main;
    report.right = right;
    if !matches!(main, Along::Split { .. } | Along::Oscillates) {
        // ほかの向き: 2 変数は θ = kπ/4（k = 0〜3。k + 4 の向きの両側の極限は −1 倍なので、8 方向を 4 回で求める）、3 変数は座標の軸
        let directions: Vec<Vec<f64>> = if n == 2 {
            vec![vec![1.0, 0.0], vec![FRAC_1_SQRT_2, FRAC_1_SQRT_2], vec![0.0, 1.0], vec![-FRAC_1_SQRT_2, FRAC_1_SQRT_2]]
        } else {
            (0..3).map(|i| (0..3).map(|j| if i == j { 1.0 } else { 0.0 }).collect()).collect()
        };
        let others = directions.iter().map(|c| limit_along(c).map(|r| r.0)).collect::<Result<Vec<_>, _>>()?;
        // 偏微分（x・y・z の向きの定義の極限）
        let partials: Vec<Along> = if n == 2 { vec![others[0], others[2]] } else { others.clone() };
        report.gradient = partials.iter().map(|p| finite(*p)).collect::<Option<Vec<f64>>>().map(|p| crate::accurate::dot(&p, u_hat));
        if n == 2 {
            report.linear = others.iter().map(|o| finite(*o)).collect::<Option<Vec<f64>>>().map(|l| linear(&l));
        }
        report.broken = match main {
            Along::Value(l) if !l.is_finite() => Some(Broken::Infinite),
            Along::Value(l) if report.gradient.is_some_and(|g| !same(l, g)) => Some(Broken::Gradient),
            _ if report.linear == Some(false) => Some(Broken::Nonlinear),
            _ => others.iter().position(|o| missing(*o)).map(Broken::OtherDirection),
        };
    }
    report.shown = match main {
        Along::Split { .. } | Along::Oscillates => Shown::Nothing,
        Along::Unknown if report.broken.is_none() && symbolic.is_finite() => Shown::Unchecked,
        Along::Unknown => Shown::Undecided,
        Along::Value(l) if same(symbolic, l) => Shown::Symbolic,
        Along::Value(_) => Shown::Limit,
    };
    Ok((report, used))
}

/// θ_k = kπ/4（k = 0〜3）の方向微分 `l` と、その反対の向き（−1 倍）の 8 つを、A cos θ + B sin θ に最小二乗で合わせ、
/// 残りの最大が [`AGREE`]・max(1, max |L|) 以下か
fn linear(l: &[f64]) -> bool {
    let angles = [0.0, std::f64::consts::FRAC_PI_4, std::f64::consts::FRAC_PI_2, 3.0 * std::f64::consts::FRAC_PI_4];
    // 8 つの等間隔の角では cos と sin が直交し、Σcos² = Σsin² = 4。反対の向きの項は同じ値なので、4 つの和の 2 倍
    let a = 0.5 * l.iter().zip(angles).map(|(v, t)| v * t.cos()).sum::<f64>();
    let b = 0.5 * l.iter().zip(angles).map(|(v, t)| v * t.sin()).sum::<f64>();
    let residual = l.iter().zip(angles).map(|(v, t)| (v - (a * t.cos() + b * t.sin())).abs()).fold(0.0, f64::max);
    let scale = l.iter().fold(1.0_f64, |m, v| m.max(v.abs()));
    residual <= AGREE * scale
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linear_fit() {
        // L(θ) = 2cos θ − 3sin θ は 1 次
        let angles = [0.0, std::f64::consts::FRAC_PI_4, std::f64::consts::FRAC_PI_2, 3.0 * std::f64::consts::FRAC_PI_4];
        let l: Vec<f64> = angles.iter().map(|t| 2.0 * t.cos() - 3.0 * t.sin()).collect();
        assert!(linear(&l));
        // cos²θ sin θ は 1 次でない
        let l: Vec<f64> = angles.iter().map(|t| t.cos().powi(2) * t.sin()).collect();
        assert!(!linear(&l));
        // 0 に近い値の丸め誤差（10⁻¹⁵）では 1 次でないと言わない
        assert!(linear(&[1e-15, -2e-15, 3e-16, 0.0]));
    }

    #[test]
    fn same_values() {
        assert!(same(1.0, 1.0 + 1e-9));
        assert!(!same(1.0, 1.0 + 1e-5));
        assert!(same(f64::INFINITY, f64::INFINITY));
        assert!(!same(f64::INFINITY, f64::NEG_INFINITY));
        assert!(!same(f64::NAN, 0.0));
        assert!(same(0.0, 1e-9));
    }
}
