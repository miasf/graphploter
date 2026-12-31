//! 集合の所属と包含をコンマで並べた文 $2\in A,\ 4\notin A$・$A\subset\mathbb R,\ 2\in A$ は「かつ」の文。
//!
//! 出てくる名前がどれも決まっているとき（値のある文字か、一覧に行のある名前）だけ。決まっていない $x$ の残る
//! $x\in A,\ y\in A$ は、今までどおり図の範囲。$a=1,\ a\in A$ のような定義を含む並びも読まない

use super::{depends, Read, Sheet};
use crate::views::set_of_sets::{name_of, outside, split};

pub(super) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    if !line.contains(',') || !line.contains(['∈', '∉', '⊆', '⊂', '⊇', '⊃', '⊊', '⊋', '⊄']) || !outside(line, |c| ";∧∨¬⇒⇔∣/→".contains(c)).is_empty() || line.trim_start().starts_with('@') {
        return Ok(None);
    }
    let items = split(line, |c| c == ',');
    if items.len() < 2 {
        return Ok(None);
    }
    let rows: Vec<String> = sheet.others.iter().filter_map(|l| name_of(l.split_once('=')?.0)).collect();
    let mut used = Vec::new();
    let mut belongs = false;
    for item in &items {
        let signs = outside(item, |c| "=<>≤≥≠∈∉⊆⊂⊇⊃⊊⊋⊄".contains(c));
        let Some((at, sign)) = signs.first() else { return Ok(None) };
        belongs |= !"=<>≤≥≠".contains(*sign);
        // 定義と、区間の範囲の行 a∈[0,1]
        if *sign == '=' && name_of(&item[..*at]).is_some_and(|n| !sheet.params.contains_key(&n)) {
            return Ok(None);
        }
        if let ('∈', Some(n)) = (*sign, name_of(&item[..*at])) {
            let set = name_of(&item[at + sign.len_utf8()..]);
            if !rows.contains(&n) || !set.is_some_and(|s| rows.contains(&s)) {
                return Ok(None);
            }
        }
        let Some(scan) = crate::generic::Scan::new(item) else { return Ok(None) };
        for n in scan.names() {
            if rows.contains(&n) {
                used.push(n);
            } else if !sheet.params.contains_key(&n) {
                return Ok(None);
            }
        }
    }
    if !belongs {
        return Ok(None);
    }
    let out = items.iter().map(|i| format!("({})", i.trim())).collect::<Vec<_>>().join("∧");
    depends(&out, used);
    Ok(Some(out))
}
