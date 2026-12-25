//! 写像の制限 $g=f|_A$・$f|_A$（文書 42 の ST3）。$f$ が数 1 つの関数 $f(x)=\dots$ なら、定義域を $A$ にした矢印の写像
//! `@arrow g=⦃(x,y)∣((x,y)∈A×ℝ)∧(y=f(x))⦄` に直す。グラフ・逆像・単射か・ほかの行での $g(2)$ は、今までの矢印の写像と同じ道が答える。
//! 行だけの $f|_A$ は、そのグラフの集合。
//!
//! 測度の制限 $\mu|_A$（測度の行の名前・ギリシャ文字の名前への定義）は、今までの読みのまま（`views/measure.rs`）

use super::{Read, Sheet};
use crate::views::set_of_sets::{bare, braced, matching, name_of, outside, split};

/// 行 `f(x)=…`・矢印の写像の名前で、数 1 つを受けるものか。宣言 `f:X→Y` があれば、その Y も
fn function(name: &str, sheet: &Sheet) -> Option<String> {
    let own = |l: &str| {
        if let Some((h, r)) = l.trim().strip_prefix("@arrow").and_then(|r| r.split_once('=')) {
            let one = braced(bare(r)).is_some_and(|i| split(split(i, |c| c == '∣')[0].trim().trim_start_matches('(').trim_end_matches(')'), |c| c == ',').len() == 2);
            return one && name_of(h).as_deref() == Some(name);
        }
        let Some((left, _)) = l.split_once('=') else { return false };
        let left = left.trim();
        let Some(open) = left.find('(') else { return false };
        name_of(&left[..open]).as_deref() == Some(name) && matching(&left[open..]) == Some(left.len() - open - 1) && name_of(&left[open + 1..left.len() - 1]).is_some()
    };
    sheet.lines.iter().any(|l| own(l)).then(|| {
        let to = sheet.lines.iter().filter_map(|l| crate::views::mappings::declaration(l)).find(|d| d.name == name).map(|d| d.to);
        to.unwrap_or_else(|| "ℝ".into())
    })
}

pub(super) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    if !line.contains("@restrict(") {
        return Ok(None);
    }
    let (left, right) = match outside(line, |c| c == '=').as_slice() {
        [] => (None, line.trim()),
        [(k, _)] => (Some(line[..*k].trim()), line[k + 1..].trim()),
        _ => return Ok(None),
    };
    let Some(inner) = right.strip_prefix("@restrict").filter(|r| matching(r) == Some(r.len() - 1)).map(|r| &r[1..r.len() - 1]) else { return Ok(None) };
    let [f, on] = split(inner, |c| c == ',')[..] else { return Ok(None) };
    let (Some(name), on) = (name_of(f), on.trim()) else { return Ok(None) };
    let Some(to) = function(&name, sheet) else { return Ok(None) };
    let own = match left {
        None => None,
        Some(l) => match name_of(l).filter(|n| n.chars().next().is_some_and(|c| c.is_ascii_lowercase()) && (n.chars().count() == 1 || n[1..].chars().all(|c| c.is_ascii_digit() || c == '_'))) {
            Some(_) => Some(l),
            None => return Ok(None),
        },
    };
    let set = if on.contains(['∪', '∩', '∖', '△']) { format!("({on})") } else { on.to_string() };
    let f = f.trim();
    let line = match own {
        Some(g) => format!("@arrow {g}=⦃(x,y)∣((x,y)∈{set}×{to})∧(y={f}(x))⦄"),
        None => format!("⦃(x,y)∣(x∈{set})∧(y={f}(x))⦄"),
    };
    Ok(Some(line))
}
