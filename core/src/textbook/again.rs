//! もう決めた集合の名前を左に書いた行 `A=ℕ`（$A=\{1,2,3,\dots\}$ の下の行）は、2 つ目の定義でなく、等しいかを聞く文（文書 34 の NS7）。
//!
//! 画面は、同じ名前の 2 つ目の行を、ほかの行の定義に入れない（`App.svelte` の `currentDefinitions`）。だから、ほかの行に同じ名前の
//! 定義があるのは、2 つ目の行を読むときだけ。両辺が集合のときだけ直す（数・関数の 2 つ目の行は、今までどおり方程式）

use super::{Read, Sheet};
use crate::views::set_of_sets::{name_of, outside};

/// 定義の行 `名前=右辺`（右辺に関係の記号が無いもの）
fn definition(line: &str) -> Option<(String, &str)> {
    let (left, right) = line.split_once('=')?;
    let name = name_of(left).filter(|n| crate::expand::definable(n))?;
    outside(right, |c| "=<>≤≥≠∈∉⊆⊂⊇⊃⊊⊋∧∨¬⇒⇔∼".contains(c)).is_empty().then(|| (name, right.trim()))
}

/// 集合の記号で書いてある右辺か
fn set(right: &str) -> bool {
    right.contains(['⦃', '∅']) || right.starts_with(['ℕ', 'ℤ', 'ℚ', 'ℝ', 'ℂ']) || right.starts_with("([") || right.starts_with("(ℤ") || right.starts_with("@cap") || right.starts_with("@cup")
}

pub(super) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    let Some((name, right)) = definition(line).filter(|d| set(d.1)) else { return Ok(None) };
    let first = sheet.others.iter().find_map(|l| definition(l).filter(|d| d.0 == name).map(|d| (l, d.1)));
    let Some((_, before)) = first.filter(|(l, right)| *l != line && set(right)) else { return Ok(None) };
    // 点の並び {1, 2} の定義は、式の中ではベクトルなので、そのまま
    if before.starts_with('⦃') && !before.contains('∣') && !before.contains('∅') {
        return Ok(None);
    }
    let left = line.split('=').next().unwrap_or_default().trim();
    // 左辺が名前だけだと定義に見えるので、同じ集合の A∪A と書く
    Ok(Some(format!("{left}∪{left}={right}")))
}
