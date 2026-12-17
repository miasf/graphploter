//! 中身を命令列にできない極限（標本 1 つごとに積分・Σ・内側の極限を計算する。文書 2 `docs/plan-analysis.md` の X4）の、
//! 標本の配り方。
//!
//! 標本 1 つが重い（積分 1 回。内側の極限なら、その中で積分が数十回）ので、
//! - 近づく先へ向かう 2 つの列（[`limit::STEPS`] 個ずつ。[`limit::side_inputs`] と同じ位置）を浅い所から少しずつ求め、
//!   続く 2 回の確かめ（[`CHECKS`]）で同じ値と判定できたら、残りの深い所を計算しない（[`deepen`]）
//! - 図の標本（学習表示 128 点・曲線 129 点）は、近づく所を調べた後に残った計算量で足りる数に間引く（[`analyze`]）
//!
//! 計算量は「標本の数」で数える（入れ子の極限では、内側の標本も数える）。上限に届いたら、標本の求め方は None を返す。

use crate::limit::{self, Behavior, Report, STEPS};

/// 確かめる深さ（列ごとの標本の数）
const CHECKS: [usize; 7] = [12, 16, 20, 24, 32, 40, 48];

/// 1 変数の極限の行の計算量の上限（標本の数。今までと同じ）
pub(crate) const ONE_VARIABLE_BUDGET: usize = 12_000;
/// 多変数の極限の行の計算量の上限（標本の数）と、時間の上限（ミリ秒）
pub(crate) const MULTI_BUDGET: usize = 24_000;
pub(crate) const MULTI_DEADLINE_MS: f64 = 2_000.0;

/// 標本の求め方。`cols` は変数ごとの位置の列（1 変数なら 1 本）
pub(crate) trait Sampler {
    /// 標本（実数にならない所は NaN）。計算量の上限に届いたら None
    fn sample(&mut self, cols: &[Vec<f64>]) -> Result<Option<Vec<f64>>, String>;
    /// 残りの計算量
    fn left(&self) -> usize;
    /// 残りの計算量を決め直す（経路ごとに等分して配るため）
    fn set_left(&mut self, left: usize);
}

/// 2 つの列の値が同じと言えるか（同じ符号の ∞ どうしも）
fn agree(v: f64, w: f64) -> bool {
    (v.is_infinite() && v == w) || limit::same_value(v, w)
}

/// 2 つの列の標本を浅い所から求める。`eval(from, to)` は深さ `from..to` の標本（列 a の分に続けて列 b の分。上限に届いたら None）。
/// 返すのは 2 つの列（値が決まった深さより先は NaN）と、計算量の上限で止めたか
pub(crate) fn deepen(
    eval: &mut impl FnMut(usize, usize) -> Result<Option<Vec<f64>>, String>,
) -> Result<([Vec<f64>; 2], bool), String> {
    let (mut a, mut b) = (Vec::with_capacity(STEPS), Vec::with_capacity(STEPS));
    let mut last: Option<f64> = None;
    let mut from = 0;
    for to in CHECKS {
        let Some(values) = eval(from, to)? else { return Ok(([padded(&a), padded(&b)], true)) };
        let n = to - from;
        a.extend_from_slice(&values[..n]);
        b.extend_from_slice(&values[n..2 * n]);
        from = to;
        let now = limit::behavior_of(&padded(&a), &padded(&b)).value();
        if let (Some(v), Some(w)) = (now, last) {
            if agree(v, w) {
                break;
            }
        }
        last = now;
    }
    Ok(([padded(&a), padded(&b)], false))
}

/// 求めていない深い所を NaN で埋めた [`STEPS`] 個の列（1 変数の極限の判定は、列の長さが [`STEPS`] の前提で後ろの 24 個を見るので、
/// 浅い所までの列はそのまま渡せない。NaN の所は、値の外挿・振動・発散のどの判定にも使われない）
fn padded(v: &[f64]) -> Vec<f64> {
    let mut out = v.to_vec();
    out.resize(STEPS, f64::NAN);
    out
}

/// 片側の極限（[`limit::analyze`] の片側と同じ位置・同じ判定。浅い所で決まれば残りを求めない）。上限に届いたら None。
/// `asked` に、求めた標本の数（外側の数。入れ子の内側の分は数えない）を足す
/// 有限の値なら、その誤差の見積もり（[`limit::error_of`]。無ければ NaN）も返す（#357）
fn side(sampler: &mut impl Sampler, point: f64, dir: f64, asked: &mut usize) -> Result<Option<(Behavior, f64)>, String> {
    let inputs = limit::side_inputs(point, dir);
    let mut eval = |from: usize, to: usize| -> Result<Option<Vec<f64>>, String> {
        let xs: Vec<f64> = inputs[0][from..to].iter().chain(&inputs[1][from..to]).copied().collect();
        *asked += xs.len();
        let Some(ys) = sampler.sample(&[xs.clone()])? else { return Ok(None) };
        Ok(Some(ys.into_iter().zip(&xs).map(|(y, &x)| if x != point && x.is_finite() { y } else { f64::NAN }).collect()))
    };
    let ([a, b], cut) = deepen(&mut eval)?;
    Ok((!cut).then(|| {
        let behavior = limit::behavior_of(&a, &b);
        let error = match behavior {
            Behavior::Value(v) if v.is_finite() => limit::error_of(&a, &b, v),
            _ => f64::NAN,
        };
        (behavior, error)
    }))
}

/// 計算量の上限の誤り（今までと同じ文）
pub(crate) const BUDGET: &str = "極限の標本の計算量が上限に達しました";

/// 1 変数の極限（[`limit::analyze`] の、標本が重いときの形。`removable` は使わない）。`graph` なら、学習表示の標本と、
/// 表示範囲 `view` の曲線の標本（129 点）も返す。図の標本は、近づく所を調べた後の残りの計算量に合わせて間引く
/// （入れ子の極限では、標本 1 つが内側の極限まるごとになるため）。近づく所の途中で上限に届いたら誤り（[`BUDGET`]）
pub(crate) fn analyze(
    sampler: &mut impl Sampler,
    variable: &str,
    target: f64,
    side_: i8,
    graph: bool,
    view: (f64, f64),
) -> Result<(Report, Option<Vec<[f64; 2]>>), String> {
    let start = sampler.left();
    let mut asked = 0usize;
    let finite = target.is_finite();
    let mut approach = |sampler: &mut _, dir: f64| side(sampler, target, dir, &mut asked)?.ok_or_else(|| BUDGET.to_string());
    let unknown = (Behavior::Unknown, f64::NAN);
    let (left, el) = if (finite && (graph || side_ <= 0)) || target == f64::NEG_INFINITY { approach(sampler, -1.0)? } else { unknown };
    let (right, er) = if (finite && (graph || side_ >= 0)) || target == f64::INFINITY { approach(sampler, 1.0)? } else { unknown };
    let mut report = Report {
        variable: variable.to_string(), target, side: side_, left, right, defined: None, sequence: false, lesson: Vec::new(), convergence: None, cycle: Vec::new(),
        errors: [el, er], decay: None,
    };
    if !graph {
        return Ok((report, None));
    }
    // 図の標本: 外側の標本 1 つあたりの計算量から、残りで足りる間引き方（1, 2, 4, 8, 16 個に 1 つ）を決める
    let each = (start.saturating_sub(sampler.left()) as f64 / asked.max(1) as f64).max(1.0);
    let stride = [1usize, 2, 4, 8, 16]
        .into_iter()
        .find(|s| (2.0 * 128.0 / *s as f64 + 3.0) * each <= sampler.left() as f64)
        .unwrap_or(16);
    let mut values = |xs: &[f64]| -> Result<Vec<f64>, String> {
        Ok(sampler.sample(&[xs.to_vec()])?.unwrap_or_else(|| vec![f64::NAN; xs.len()]))
    };
    if finite {
        let at = values(&[target])?[0];
        report.defined = at.is_finite().then_some(at);
        let radius = (target.abs() / 8.0).max(1.0);
        let xs: Vec<f64> = (-64i32..=64)
            .filter(|&i| i != 0 && i.unsigned_abs() as usize % stride == 0)
            .map(|i| target + radius * (f64::from(i) / 64.0).powi(3))
            .filter(|&x| x.is_finite() && x != target)
            .collect();
        report.lesson = values(&xs)?.into_iter().zip(xs).map(|(y, x)| [x, y]).collect();
    }
    let (lo, hi) = view;
    let xs: Vec<f64> = (0..=128u32).step_by(stride).map(|i| lo + (hi - lo) * f64::from(i) / 128.0).collect();
    let curve = values(&xs)?.into_iter().zip(xs).map(|(y, x)| [x, y]).collect();
    Ok((report, Some(curve)))
}
