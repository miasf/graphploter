//! 部分集合を動く ∀・∃ の中の補集合。$\forall A,B\subseteq S\ (A\cup B)^c=A^c\cap B^c$ の全体は、文字の動く範囲の $S$。
//!
//! 文字がみな同じ集合の部分集合を動く行だけ、$X^c$ を $S\setminus X$ に書き直す。範囲が 2 種類ある行は、全体が決まらないので触らない

use super::{Read, Sheet};

const RANGE: &str = "∈{cal_P}";
const MARKS: [&str; 2] = ["^(c)", "ᶜ"];

/// 頭 `(A∈{cal_P} (S))` の文字と範囲
fn heads(line: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for q in ["@forall(", "@exists(", "@unique("] {
        for (at, _) in line.match_indices(q) {
            let rest = &line[at + q.len()..];
            let Some((name, rest)) = rest.split_once(RANGE) else { continue };
            let rest = rest.trim_start();
            if name.is_empty() || !name.chars().all(|c| c.is_alphanumeric() || c == '_') || !rest.starts_with('(') {
                continue;
            }
            let mut depth = 0;
            let end = rest.char_indices().find(|(_, c)| {
                depth += matches!(c, '(') as i32 - matches!(c, ')') as i32;
                depth == 0
            });
            if let Some((end, _)) = end {
                out.push((name.to_string(), rest[1..end].trim().to_string()));
            }
        }
    }
    out
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !line.contains(RANGE) || !MARKS.iter().any(|m| line.contains(m)) || sheet.params.contains_key("c") {
        return Ok(None);
    }
    let heads = heads(line);
    let Some((_, whole)) = heads.first() else { return Ok(None) };
    if heads.iter().any(|h| h.1 != *whole || h.0 == "c") {
        return Ok(None);
    }
    let word = |t: &str| heads.iter().any(|h| h.0 == t);
    let (mut out, mut rest, mut changed) = (String::new(), line, false);
    while let Some((at, mark)) = MARKS.iter().filter_map(|m| Some((rest.find(m)?, *m))).min() {
        out += &rest[..at];
        rest = &rest[at + mark.len()..];
        // 印の直前の、文字か括弧
        let from = if out.ends_with(')') {
            let mut depth = 0;
            out.char_indices().rev().find(|(_, c)| {
                depth += matches!(c, ')') as i32 - matches!(c, '(') as i32;
                depth == 0
            }).map(|p| p.0)
        } else {
            out.char_indices().rev().take_while(|(_, c)| c.is_alphanumeric() || *c == '_').last().map(|p| p.0)
        };
        let sets = |t: &str| t.split(|c: char| !c.is_alphanumeric() && c != '_').any(word);
        // 関数の引数 f(A)^c の括弧は、値の側の補集合なので触らない
        let call = |from: usize| out[from..].starts_with('(') && out[..from].ends_with(|c: char| c.is_alphanumeric() || c == '_');
        match from.filter(|&f| sets(&out[f..]) && !call(f)) {
            Some(f) => {
                let base = out.split_off(f);
                let whole = if whole.contains(['∪', '∩', '∖', '△']) { format!("({whole})") } else { whole.clone() };
                out += &format!("({whole}∖{base})");
                changed = true;
            }
            None => out += mark,
        }
    }
    if !changed {
        return Ok(None);
    }
    notes.push(format!("補集合は {} の中で取りました（文字の動く範囲を全体としました）", crate::expand::screen_name(whole).replace('⦃', "{").replace('⦄', "}")));
    Ok(Some(out + rest))
}
