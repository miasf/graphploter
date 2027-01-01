//! 成分を決めていないテンソル・場・形式の公式の行を、答えに替える（計算は [`crate::any_tensor`]）。
//!
//! ほかの段は、番号の文字を数・虚数単位と、`R_(ijkl)` を数列と読むので、いちばん先に読む（`generic::install` の頭）。自分の行でなければ何もしない

use crate::any_tensor::judge;
use crate::derivatives::{answer, answered, Answer};
use crate::eval::Params;

/// 読む行の長さの上限（長い並びの行は、字句に分けずに帰る）
const LONGEST: usize = 2_000;

/// これから読む行 `rows` を直す。`src` は式の一覧（読む行の自分も入っていることがある）。全部の行に答えたかを返す
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> bool {
    let lines: Vec<&str> = src.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    let mut whole = !rows.is_empty();
    for row in rows.iter_mut() {
        let own = row.trim().to_string();
        if own.len() > LONGEST || !own.contains(['=', '∈']) || answered(&own).is_some() {
            whole = false;
            continue;
        }
        // 上の行だけが条件になる
        let above = lines.iter().position(|l| *l == own).map_or(&lines[..], |k| &lines[..k]);
        let Some(told) = judge(&own, above, &|n| params.contains_key(n)) else {
            whole = false;
            continue;
        };
        *row = answer(Answer { kind: told.kind, latex: String::new() });
        told.notes.iter().for_each(|n| super::tell(row, n));
        super::depends(row, told.names);
    }
    whole
}
