//! 中身を決めていない有限集合の、直積・冪集合の要素の数: $|A\times B|=|A||B|$・$|\mathcal P(A)|=2^{|A|}$・$|B^A|=|B|^{|A|}$。
//!
//! $|A|,|B|,\dots$ を 0 以上の整数の文字に置き換えた等式・不等式が、どの個数でも成り立つかを調べる
//! （どの個数にも、その個数の有限集合がある）。∪・∩ のある式は、区画で決める `views/unnamed_sets.rs` が答える

use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::views::set_of_sets::{matching, split};

/// 個数の文字（$|A|$ ほか）
const COUNTS: &str = "pqrstu";

/// 集合の式の個数。`names` に使った集合の名前を足す
fn size(s: &str, names: &mut Vec<String>) -> Option<String> {
    let t = crate::views::set_of_sets::bare(s);
    let parts = split(t, |c| c == '×');
    if parts.len() > 1 {
        return Some(format!("({})", parts.iter().map(|p| size(p, names)).collect::<Option<Vec<_>>>()?.join("*")));
    }
    if let Some(inner) = t.strip_prefix("{cal_P}").map(str::trim).filter(|r| r.starts_with('(') && matching(r) == Some(r.len() - 1)) {
        return Some(format!("(2^{})", size(inner, names)?));
    }
    if let Some((base, top)) = t.split_once("^(").filter(|(_, r)| r.ends_with(')')) {
        let to = if base.trim() == "2" { "2".to_string() } else { size(base, names)? };
        return Some(format!("({to}^{})", size(&top[..top.len() - 1], names)?));
    }
    let letter = t.len() == 1 && t.starts_with(|c: char| c.is_ascii_uppercase());
    letter.then_some(())?;
    let k = names.iter().position(|n| n == t).unwrap_or_else(|| {
        names.push(t.to_string());
        names.len() - 1
    });
    COUNTS.chars().nth(k).map(|c| format!("({c})"))
}

pub(crate) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    Ok(told(line.trim(), sheet))
}

fn told(t: &str, sheet: &Sheet) -> Option<String> {
    if !t.contains(['×', '^']) && !t.contains("{cal_P}") || t.contains(['@', '∪', '∩', '∖', '△', ';', '∈', '⇒', '⇔', '⦃', '⟦', '[']) {
        return None;
    }
    // 数の絶対値 $|B^A|$ と分けるため、累乗の形は肩にも要素の数があるときだけ
    let powers = t.contains("^(abs(") || t.contains("^( {count}") || t.contains("^({count}");
    // 括弧の無い #𝒫(A) は #(𝒫(A))
    let mut whole = t.to_string();
    while let Some(k) = ["{count} {cal_P} (", "{count}{cal_P} ("].iter().filter_map(|h| whole.find(h)).min() {
        let from = k + "{count}".len();
        let open = from + whole[from..].find('(')?;
        let end = open + matching(&whole[open..])?;
        whole = format!("{} ({}){}", &whole[..from], whole.get(from..=end)?.trim(), whole.get(end + 1..)?);
    }
    let t = whole.as_str();
    let (mut out, mut names, mut rest, mut built) = (String::new(), Vec::new(), t, false);
    while let Some((at, head)) = ["abs(", "{count} (", "{count}("].iter().filter_map(|h| rest.find(h).map(|k| (k, h.len()))).min() {
        let body = &rest[at + head - 1..];
        let end = crate::views::set_of_sets::thin(body)?;
        let inside = &body[1..end];
        built |= inside.contains('×') || inside.contains("{cal_P}") || powers && inside.contains('^');
        out += &rest[..at];
        out += &size(inside, &mut names)?;
        rest = body.get(end + 1..)?;
    }
    out += rest;
    if !built || names.is_empty() || names.iter().any(|n| sheet.params.contains_key(n) || crate::expand::is_defined(n) || crate::views::set_of_sets::name_of(n).is_none() || sheet.others.iter().any(|l| l.trim_start().starts_with(n.as_str()) && l.contains('='))) {
        return None;
    }
    // 残りは、数と四則と 1 つの関係だけ
    let plain = out.chars().all(|c| c.is_ascii_digit() || COUNTS.contains(c) || " ()*+-^=<>≤≥≠/".contains(c));
    if !plain || split(&out, |c| "=<>≤≥≠".contains(c)).len() < 2 {
        return None;
    }
    let heads: String = names.iter().enumerate().filter_map(|(k, _)| COUNTS.chars().nth(k)).map(|c| format!("@forall({c}∈ℤ∩[0,∞)) ")).collect();
    let f = crate::parser::parse_formula(&format!("{heads}({out})"), &[]).ok()?;
    let (told, at) = crate::expand::isolated(|| crate::judge::known(&f, sheet.params))?;
    let list = names.join(", ");
    let kind = if told {
        format!("成り立つ（真）。どの有限集合 {list} でも（要素の数を文字にして確かめました）")
    } else {
        let sizes: Vec<String> = at.iter().filter_map(|(v, x)| Some(format!("|{}| {x}", names.get(COUNTS.find(v.as_str())?)?))).collect();
        format!("成り立たない（偽）{}", if sizes.is_empty() { String::new() } else { format!("。反例: {}", sizes.join("、")) })
    };
    Some(answer(Answer { kind, latex: String::new() }))
}
