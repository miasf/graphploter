//! 包含写像 $\iota:\partial M\hookrightarrow M$（画面は `@inclusion({iota};∂M;M)` と書く）。
//!
//! 宣言の行は、縁なら縁を描き、ほかは包含 $A\subseteq B$ の主張として確かめる。引き戻し $\iota^*\omega$ は、範囲に制限した $\omega$ なので、
//! 積分の中では $\omega$ と同じ（制限した形式の値は、範囲の上の点と接ベクトルでしか使わない）。

use super::{Read, Sheet};
use crate::generic::body::Scan;
use crate::parser::Tok;

const OP: &str = "@inclusion(";

/// 宣言の行の、名前・元の集合・行き先
fn declared(line: &str) -> Option<[String; 3]> {
    let inside = line.trim().strip_prefix(OP)?.strip_suffix(')')?;
    let parts: Vec<&str> = inside.split(';').map(str::trim).collect();
    let [name, from, to] = parts.as_slice() else { return None };
    Some([name.trim_matches(['{', '}']).to_string(), from.to_string(), to.to_string()])
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if let Some([name, from, to]) = declared(line) {
        let i = crate::expand::screen_name(&name);
        // 縁 ∂M ↪ M は、縁を描く。ほかは、入っているかを確かめる
        return Ok(Some(if from.strip_prefix('∂').is_some_and(|m| m.trim_matches(['(', ')', ' ']) == to) {
            notes.push(format!("包含写像 {i}。引き戻し {i}^*ω は、ω をこの縁に制限した形式"));
            from
        } else {
            notes.push(format!("包含写像 {i} の宣言（{from} が {to} に入るか）"));
            format!("{from}⊆{to}")
        }));
    }
    if !line.contains('∗') {
        return Ok(None);
    }
    let names: Vec<String> = sheet.lines.iter().filter_map(|l| declared(l)).map(|d| d[0].clone()).collect();
    if names.is_empty() {
        return Ok(None);
    }
    let Some(s) = Scan::new(line) else { return Ok(None) };
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let known = matches!(s.tok(k), Some(Tok::Var(v)) if names.iter().any(|n| n == v));
        if known && s.tok(k + 1) == Some(&Tok::Caret) && s.close(k + 2) == Some(k + 4) && s.chars(s.end(k + 2), s.start(k + 4)).trim() == "∗" {
            out += &s.chars(from, s.start(k));
            from = s.end(k + 4);
        }
    }
    Ok((from > 0).then(|| out + &s.chars(from, s.len())))
}
