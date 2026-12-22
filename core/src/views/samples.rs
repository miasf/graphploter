//! 行の式の値をまとめて返す（画面の `askView('samples', …)`。文書 25 の FV9 の音・時間のグラフなど）。
//!
//! - 引数の文は `x0,x1,n`。1 変数の関数の行（`y = f(x)`・`f(x) = …`・`x = g(y)`）は、$x_0$ から $x_1$ までを等間隔に n 個
//!   （両端を含む）。値の無い所・実数でない所は `NaN`
//! - 数列の行（`a_n = …`）は、$x_0 \le k \le x_1$ の項を順に（初めの n 個まで）
//! - 見出しは `{"kind":"function"|"sequence","from":x0,"to":x1,"n":個数}`。数列では `from` が初めの項の番号

use super::{split_args, Answer, Row};
use crate::equation::{compile_with, others, Plot};

/// 標本の頼みに答える
pub fn answer(row: &Row, args: &str) -> Result<Answer, String> {
    let bad = || "内部エラー: 標本の範囲と数の指定が合っていません".to_string();
    let parts = split_args(args).ok_or_else(bad)?;
    let nums: Vec<f64> = parts.iter().filter_map(|a| a.text.parse().ok()).collect();
    let &[from, to, n] = nums.as_slice() else { return Err(bad()) };
    if !(from.is_finite() && to.is_finite() && from <= to && n >= 1.0) {
        return Err(bad());
    }
    let n = n as usize;
    // 数列の点は、横の表示範囲の番号だけを計算する
    crate::expand::set_view_x(from, to);
    let head = |kind: &str, from: f64, to: f64, n: usize| format!("{{\"kind\":\"{kind}\",\"from\":{from},\"to\":{to},\"n\":{n}}}");
    match compile_with(row.source, row.params, row.space)? {
        Plot::Explicit { axis, prog, rotated: false, .. } => {
            // 1 変数の関数か: 横（x = g(y) なら縦）の文字だけを使う
            let vars = others(axis);
            let free = if axis == 0 { 1 } else { 0 };
            let other = if vars.0 == free { 1 } else { 0 };
            if axis == 2 || prog.uses_var_index(other) {
                return Err("この行は 1 変数の関数ではないので、値の列にできません".into());
            }
            let step = if n > 1 { (to - from) / (n - 1) as f64 } else { 0.0 };
            // 点が多くても（44,100 × 秒）記憶を取り過ぎないように、分けて計算する
            const CHUNK: usize = 1 << 14;
            let mut data = Vec::with_capacity(n);
            let zeros = vec![0.0; CHUNK.min(n)];
            let mut out = vec![0.0; CHUNK.min(n)];
            for start in (0..n).step_by(CHUNK) {
                let len = CHUNK.min(n - start);
                let xs: Vec<f64> = (start..start + len).map(|k| from + step * k as f64).collect();
                let inputs: [&[f64]; 2] = if vars.0 == free { [&xs, &zeros[..len]] } else { [&zeros[..len], &xs] };
                prog.eval_batch_real(&inputs, &mut out[..len]);
                data.extend(out[..len].iter().map(|&v| v as f32));
            }
            Ok(Answer { head: head("function", from, to, n), data })
        }
        Plot::Points { sequence: Some(s), .. } => {
            let table = s.table(row.params);
            let terms: Vec<&[f64]> = table.chunks_exact(4).take(n).collect();
            let first = terms.first().map_or(from, |t| t[0]);
            let last = terms.last().map_or(from, |t| t[0]);
            let data: Vec<f32> = terms.iter().map(|t| if t[2].abs() <= 1e-12 * t[1].abs().max(1.0) { t[1] as f32 } else { f32::NAN }).collect();
            Ok(Answer { head: head("sequence", first, last, data.len()), data })
        }
        _ => Err("この行は 1 変数の関数でも数列でもないので、値の列にできません".into()),
    }
}
