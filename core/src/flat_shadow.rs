//! 媒介変数表示の曲面を、真上から見た 2D の投影で描くときの、縦の成分。
//!
//! 投影には縦の値は使わない。$(uv,u-v,\frac uv)$ のように縦の成分に極があると、格子の点がちょうど極に乗ったマスが抜け、
//! 幅 1〜2% の筋が塗られなかった。縦の成分が（ばらばらの点で見て）どこでも値を持つなら、値を持たないのは線の上だけなので、0 に替える。
//! $\sqrt v$ のように広い所で値の無い成分は、影の形に効くのでそのまま。

use crate::eval::{Params, Program};
use crate::parser::Expr;

/// 調べる点の数
const POINTS: usize = 4000;

/// 縦の成分（3 つ目。3 次元の点だけ）を 0 に替えた組。替えるものが無ければ None。`n` は面の格子の数
pub(crate) fn seen(sets: &[Vec<Program>], ranges: [(f64, f64); 2], n: usize) -> Option<Vec<Vec<Program>>> {
    if sets.iter().any(|s| s.len() != 3) {
        return None;
    }
    let at = |r: (f64, f64), s: f64| r.0 + (r.1 - r.0) * s;
    // 面の格子の点で値が無くなる成分だけを替える（ほかの面の図は変えない）
    let m = n.max(2);
    let grid: [Vec<f64>; 2] = [0, 1].map(|c| (0..(m + 1) * (m + 1)).map(|k| at(ranges[c], [k % (m + 1), k / (m + 1)][c] as f64 / m as f64)).collect());
    // 格子と重ならない、かたよらない点
    let loose: [Vec<f64>; 2] = [0.754_877_666_246_693, 0.569_840_290_998_053].map(|g| (0..POINTS).map(|k| (0.5 + g * (k + 1) as f64).fract()).collect());
    let loose = [0, 1].map(|c| loose[c].iter().map(|s| at(ranges[c], *s)).collect::<Vec<f64>>());
    let whole = |p: &Program, cols: &[Vec<f64>; 2]| {
        let mut out = vec![0.0; cols[0].len()];
        p.eval_batch_real(&[&cols[0], &cols[1]], &mut out);
        out.iter().all(|v| v.is_finite())
    };
    let mut changed = false;
    let out = sets
        .iter()
        .map(|set| {
            let mut set = set.clone();
            let names: Vec<String> = set[2].vars().iter().map(|v| v.to_string()).collect();
            if !whole(&set[2], &grid) && whole(&set[2], &loose) {
                let refs: Vec<&str> = names.iter().map(String::as_str).collect();
                if let Ok(zero) = Program::compile_with(&Expr::Num(0.0), &refs, &Params::default()) {
                    (set[2], changed) = (zero, true);
                }
            }
            set
        })
        .collect();
    changed.then_some(out)
}
