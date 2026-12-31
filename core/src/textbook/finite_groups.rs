//! 有限の群の、名前で書いた集合を、元を並べた集合に直す: $\bigcup_{a\in G}\{\dots\}=G$（$G=\{0,1,2\}$ の行）。
//!
//! 剰余類の群の間の写像の核・像は [`super::class_maps`]

use super::{Read, Sheet};
use crate::parser::Tok;
use crate::views::set_of_sets::{bare, matching};

/// ⋃・⋂ の行の中の、元を並べて決めた集合の名前を、並べた集合に
fn unions(line: &str, sheet: &Sheet) -> Option<String> {
    // 中身をその場で書いた和だけ。番号のついた族 A_(i) の和は、族の行の段が「どの族でも」の文として読む
    let own = |h: &str| line.split(h).skip(1).any(|r| r.split_once(';').and_then(|(_, r)| r.split_once(')')).is_some_and(|(over, body)| over.contains('∈') && body.trim_start().starts_with('⦃')));
    if !(own("@bigcup(") || own("@bigcap(")) || !line.contains('=') {
        return None;
    }
    let listed = |name: &str| -> Option<String> {
        let mut hits = sheet.lines.iter().filter(|l| l.as_str() != line).filter_map(|l| l.split_once('=')).filter(|(l, _)| l.trim() == name);
        let right = bare(hits.next()?.1);
        // 2 度決めた名前は、決め方の行が断る
        (hits.next().is_none() && right.starts_with('⦃') && matching(right) == Some(right.len() - '⦄'.len_utf8()) && !right.contains(['∣', '…', '⋯'])).then(|| right.to_string())
    };
    let all: Vec<char> = line.chars().collect();
    let (mut out, mut from, mut hit) = (String::new(), 0, false);
    for t in crate::parser::tokenize(line).ok()? {
        let Tok::Var(v) = &t.tok else { continue };
        let Some(set) = listed(v) else { continue };
        out.extend(&all[from..t.pos]);
        out += &set;
        from = t.pos + v.chars().count();
        hit = true;
    }
    out.extend(&all[from..]);
    hit.then_some(out)
}

pub(super) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    Ok(unions(line, sheet))
}
