//! 3 つの断面の十字の点（文書 30 の DF12）: 表示中の座標の点 1 つで、行の図形が持つ値を答える。
//!
//! 絵は作らない（断面は、画面が今までの 2D の切り口の依頼で頼む）。画面が `askView('slicepoint', …)` で頼む口（[`answer`]）だけがある。
//! 引数の文は `点;次元;軸;断面の値;回転（ラジアン）;回転の中心` で、どれもカンマ区切りの数。点は表示中の座標（横, 奥, 縦）の値なので、
//! 回転・4 次元以上の断面は図と同じ空間で読む（格子の補間ではなく、式をその点で 1 回計算する）。
//!
//! 答えは見出し（JSON）の `what`・`value`・`inside`・`edge`:
//!
//! | 行 | `what` | `value` | `inside` |
//! |---|---|---|---|
//! | 3 変数の関数 | `value` | $f$ の値 | — |
//! | 陰関数の曲面 $F = G$ | `sides` | $F - G$（0 なら面の上） | — |
//! | 立体の集合・不等式 | `region` | — | 中か（境目の近くは `edge` で、中・外を言わない） |
//! | $z = f(x,y)$ | `height` | $z - f$（正なら面より上） | — |

use super::{Answer, Row};
use crate::equation::{self, Plot, Space};
use crate::eval::Program;

/// 境目の上とみなす、不等式の両辺の差の大きさ（丸めの誤差で中・外を取り違えないように）
const EDGE: f64 = 1e-9;

/// 十字の点での値
#[derive(Debug, Clone, PartialEq)]
struct Reading {
    what: &'static str,
    /// 値（定義されない点は None）
    value: Option<f64>,
    /// 中か（条件の無い図形・境目の上の点は None）
    inside: Option<bool>,
    /// 境目の上か
    edge: bool,
}

/// 頼みに答える
pub fn answer(row: &Row, args: &str) -> Result<Answer, String> {
    let (at, space) = read(args).ok_or("内部エラー: 断面の点の頼みの形が合っていません")?;
    // 3 次元の式として読む（2D の切り口の道に入れない。slice_area と同じ）
    let before = equation::flat_view();
    equation::set_flat_view(false);
    let out = crate::with_plot_in(row.source, row.params, &space, |plot| reading(plot, at));
    equation::set_flat_view(before);
    let r = out?;
    let flag = |b: Option<bool>| b.map_or("null".to_string(), |b| b.to_string());
    let value = r.value.map_or("null".to_string(), |v| v.to_string());
    Ok(Answer { head: format!("{{\"what\":\"{}\",\"value\":{value},\"inside\":{},\"edge\":{}}}", r.what, flag(r.inside), r.edge), data: Vec::new() })
}

/// 引数の文 → 点と空間
fn read(args: &str) -> Option<([f64; 3], Space)> {
    let numbers = |p: &str| -> Option<Vec<f64>> { p.split(',').filter(|s| !s.trim().is_empty()).map(|s| s.trim().parse().ok()).collect() };
    let parts: Vec<Vec<f64>> = args.split(';').map(numbers).collect::<Option<_>>()?;
    let [at, dims, axes, slice, rotation, center] = <[Vec<f64>; 6]>::try_from(parts).ok()?;
    let dims = *dims.first().filter(|d| **d >= 3.0)? as usize;
    let axes: [usize; 3] = axes.iter().map(|a| *a as usize).collect::<Vec<_>>().try_into().ok()?;
    let mut space = Space::basic(dims, axes, slice);
    let shaped = rotation.len() == space.rotation.len() && center.len() == space.center.len() && space.slice.len() == dims;
    if !shaped || axes.iter().any(|a| *a >= dims) {
        return None;
    }
    space.rotation = rotation;
    space.center = center;
    let at = <[f64; 3]>::try_from(at).ok().filter(|p| p.iter().all(|v| v.is_finite()))?;
    Some((at, space))
}

/// 式の点での実数の値（変数は表示中の座標）。虚数・定義されない点は NaN
fn raw(p: &Program, at: &[f64]) -> f64 {
    let columns: Vec<&[f64]> = at.iter().map(std::slice::from_ref).collect();
    let mut out = [f64::NAN];
    p.eval_batch_real(&columns, &mut out);
    out[0]
}

fn value(p: &Program, at: &[f64]) -> Option<f64> {
    Some(raw(p, at)).filter(|v| v.is_finite())
}

/// 条件 G ≤ 0 の全部を満たすか・境目の上か。値の無い条件（√(−1) など）は成り立たない
fn within(cuts: &[Program], at: &[f64]) -> (Option<bool>, bool) {
    let gs: Vec<f64> = cuts.iter().map(|g| raw(g, at)).collect();
    if gs.iter().any(|g| g.is_nan() || *g > EDGE) {
        (Some(false), false)
    } else if gs.iter().any(|g| g.abs() <= EDGE) {
        (None, true)
    } else {
        (Some(true), false)
    }
}

fn reading(plot: &Plot, at: [f64; 3]) -> Result<Reading, String> {
    let plain = |what, value| Reading { what, value, inside: None, edge: false };
    Ok(match plot {
        Plot::Scalar { prog, .. } => plain("value", value(prog, &at)),
        Plot::Implicit { prog, .. } => plain("sides", value(prog, &at)),
        Plot::Explicit { axis, prog, rotated: false, .. } => {
            let others: Vec<f64> = (0..3).filter(|k| k != axis).map(|k| at[k]).collect();
            plain("height", value(prog, &others).map(|f| at[*axis] - f))
        }
        Plot::System { base: None, eqs, cuts, .. } if eqs.is_empty() && !cuts.is_empty() => {
            let (inside, edge) = within(cuts, &at);
            Reading { what: "region", value: None, inside, edge }
        }
        _ => return Err("この行は、点での値を出せません".into()),
    })
}
