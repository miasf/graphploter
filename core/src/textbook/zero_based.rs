//! 番号を 0 から数える並び: $w=(0,1,0,2)$ と $\sum_{i=0}^{2}w_i(w_{i+1}-w_i)$。
//!
//! 組の成分は 1 から数えるので、前は「0 番目の成分はありません」だった。和・積の番号の範囲で、その組の番号が 0 から始まり、
//! 個数を超えないときだけ、その行の番号を 1 つずらす（注に書く）。

use super::{Read, Sheet};
use crate::generic::body::Scan;
use crate::parser::{Rel, Tok};

/// 行 `w=(0,1,0,2)` の名前と個数
fn tuple(line: &str) -> Option<(String, i64)> {
    let s = Scan::new(line)?;
    let Some(Tok::Var(v)) = s.tok(0) else { return None };
    let end = s.close(2).filter(|e| s.tok(1) == Some(&Tok::Rel(Rel::Eq)) && s.tok(2) == Some(&Tok::LParen) && *e + 1 == s.len_tokens())?;
    let n = s.arguments(2, end).len() as i64;
    (n > 1 && !line.contains('…')).then(|| (v.clone(), n))
}

/// 番号の文 `i`・`i+1`・`3`・`i-1` の、動く文字とずれ
fn index(text: &str) -> Option<(Option<String>, i64)> {
    let t = text.replace(' ', "");
    if let Ok(k) = t.parse() {
        return Some((None, k));
    }
    let cut = t.find(['+', '-']).unwrap_or(t.len());
    let (v, rest) = t.split_at(cut);
    let shift = if rest.is_empty() { 0 } else { rest.parse().ok()? };
    (!v.is_empty() && v.chars().all(char::is_alphabetic)).then(|| (Some(v.into()), shift))
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !line.contains("_(") || !["@sum(", "@prod("].iter().any(|w| line.contains(w)) {
        return Ok(None);
    }
    let Some(s) = Scan::new(line) else { return Ok(None) };
    // 番号の範囲（端が数のものだけ）
    let mut ranges: Vec<(String, i64, i64)> = Vec::new();
    for k in 0..s.len_tokens() {
        if !matches!(s.tok(k), Some(Tok::Op(o)) if o == "sum" || o == "prod") {
            continue;
        }
        let Some(end) = s.close(k + 1) else { continue };
        if let [v, lo, hi] = s.arguments(k + 1, end).as_slice() {
            let end_of = |t: &str| t.trim().parse::<i64>().ok().or_else(|| sheet.params.get(t.trim()).map(|c| c.re).filter(|v| v.fract() == 0.0).map(|v| v as i64));
            let (Some(lo), Some(hi)) = (end_of(lo), end_of(hi)) else { return Ok(None) };
            ranges.push((v.trim().into(), lo, hi));
        }
    }
    let mut out = String::new();
    let mut from = 0;
    for (name, n) in sheet.lines.iter().filter(|l| l.contains("=(")).filter_map(|l| tuple(l)) {
        // この行の、w_(…) の番号
        let mut uses = Vec::new();
        let (mut low, mut high) = (i64::MAX, i64::MIN);
        for k in 0..s.len_tokens() {
            if !matches!(s.tok(k), Some(Tok::Var(v)) if *v == name) || s.tok(k + 1) != Some(&Tok::Sub) || s.tok(k + 2) != Some(&Tok::LParen) {
                continue;
            }
            let Some(end) = s.close(k + 2) else { return Ok(None) };
            let Some((v, shift)) = index(&s.chars(s.end(k + 2), s.start(end))) else { return Ok(None) };
            let (a, b) = match v {
                None => (shift, shift),
                Some(v) => match ranges.iter().find(|r| r.0 == v) {
                    Some(r) => (r.1 + shift, r.2 + shift),
                    None => return Ok(None),
                },
            };
            (low, high) = (low.min(a), high.max(b));
            uses.push(s.start(end));
        }
        if uses.is_empty() || low != 0 || high >= n {
            continue;
        }
        if from > 0 {
            // 2 つ目の組は、ずらした行をもう 1 度読む
            break;
        }
        for at in uses {
            out += &s.chars(from, at);
            out += "+1";
            from = at;
        }
        let shown = crate::expand::screen_name(&name);
        notes.push(format!("{shown} の番号は、この行では 0 から数えました（{shown}₀ が 1 番目の成分）"));
    }
    if from == 0 {
        return Ok(None);
    }
    let out = out + &s.chars(from, s.len());
    Ok(Some(read(&out, sheet, notes)?.unwrap_or(out)))
}
