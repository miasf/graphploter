//! 中身を決めていない集合の特性関数の等式・不等式: $\chi_{A\cap B}=\chi_A\chi_B$・$\chi_{A\cup B}=\chi_A+\chi_B-\chi_A\chi_B$・$\chi_{A^c}=1-\chi_A$。
//!
//! 点 $x$ での値は「$x$ がどの集合に入るか」だけで決まり、特性関数の値は 0 か 1。入り方の全部（集合が $k$ 個なら $2^k$ 通り）で両辺の値を比べるので、
//! 真なら証明、偽なら反例になる。上の行の関係 $A\cap B=\emptyset$・$A\subset B$ は、その点で成り立つ入り方だけに絞る。
//!
//! 特性関数の書き方は $\chi_S$（引数 $(x)$ を付けてもよい）。四則と自然数の累乗だけの式を読む

use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::views::set_of_sets::{bare, matching, outside};

/// 集合の名前ごとに、点が入るか
struct Spot<'a> {
    names: &'a [String],
    bits: u32,
}

/// 点が集合の式に入るか。読めなければ None
fn inside(text: &str, at: &Spot) -> Option<bool> {
    let t = bare(text);
    let marks = outside(t, |c| "∪∩∖△".contains(c));
    if let Some((k, c)) = marks.last().copied() {
        // 違う演算を並べた式は、順が決まらない
        if marks.iter().any(|m| m.1 != c) {
            return None;
        }
        let (a, b) = (inside(&t[..k], at)?, inside(&t[k + c.len_utf8()..], at)?);
        return Some(match c {
            '∪' => a || b,
            '∩' => a && b,
            '∖' => a && !b,
            _ => a != b,
        });
    }
    if let Some(a) = ["^(c)", "^c", "ᶜ"].iter().find_map(|w| t.strip_suffix(w)) {
        return inside(a, at).map(|a| !a);
    }
    if let Some(a) = ["conj(", "@cl("].iter().find_map(|w| t.strip_prefix(w)).and_then(|r| r.strip_suffix(')')) {
        return inside(a, at).map(|a| !a);
    }
    match t {
        "∅" => Some(false),
        _ => at.names.iter().position(|n| n == t).map(|k| at.bits >> k & 1 == 1),
    }
}

/// 集合の式の大文字の名前
fn letters(text: &str, out: &mut Vec<String>) -> Option<()> {
    let c: Vec<char> = text.replace("conj(", "(").replace("@cl(", "(").chars().collect();
    for k in 0..c.len() {
        if c[k].is_ascii_uppercase() {
            (!c.get(k + 1).is_some_and(|d| d.is_alphanumeric() || matches!(d, '_' | '('))).then_some(())?;
            let n = c[k].to_string();
            if !out.contains(&n) {
                out.push(n);
            }
        } else if !"()∪∩∖△∅^cᶜ ".contains(c[k]) {
            return None;
        }
    }
    Some(())
}

/// 特性関数を番号の文字に替えた文と、集合の式の並び
fn opened(row: &str) -> Option<(String, Vec<String>)> {
    let (mut out, mut sets, mut rest) = (String::new(), Vec::new(), row);
    let mut argument: Option<String> = None;
    while let Some(k) = ["{chi}_(", "{chi_", "{one_"].iter().filter_map(|h| rest.find(h)).min() {
        out += &rest[..k];
        let tail = &rest[k..];
        let (set, after) = if let Some(r) = tail.strip_prefix("{chi}_") {
            let e = matching(r)?;
            (r[1..e].to_string(), &r[e + 1..])
        } else {
            let e = tail.find('}')?;
            (tail[5..e].to_string(), &tail[e + 1..])
        };
        // どれも同じ点 (x) の値なら、点は書かない
        let trimmed = after.trim_start();
        let arg = trimmed.strip_prefix('(').and_then(|r| r.split_once(')')).filter(|(a, _)| a.trim().len() == 1 && a.trim().starts_with(|c: char| c.is_ascii_lowercase()));
        rest = match arg {
            Some((a, r)) => {
                (*argument.get_or_insert_with(|| a.trim().to_string()) == a.trim()).then_some(())?;
                r
            }
            None => after,
        };
        let j = sets.iter().position(|s| *s == set).unwrap_or_else(|| {
            sets.push(set);
            sets.len() - 1
        });
        out += &format!(" (#{j}) ");
    }
    out += rest;
    (!sets.is_empty()).then_some((out, sets))
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    Ok(told(line.trim(), sheet, notes))
}

fn told(row: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    if !row.contains("{chi") || row.contains(['@', '∈', '⇒', '⇔', ';', '⦃', '[', '⟦']) {
        return None;
    }
    let (text, sets) = opened(row)?;
    let mut names = Vec::new();
    sets.iter().try_for_each(|s| letters(s, &mut names))?;
    let known = |n: &String| sheet.params.contains_key(n) || crate::expand::is_defined(n) || sheet.lines.iter().any(|l| l.trim() != row && crate::views::unnamed_sets::settles(l, n));
    // 定義の行 χ_A(x)=… と、残った文字のある式は読まない
    let marks = outside(&text, |c| "=≠<>≤≥".contains(c));
    let text = text.replace("<=", "≤").replace(">=", "≥");
    let marks = if marks.len() == outside(&text, |c| "=≠<>≤≥".contains(c)).len() { marks } else { outside(&text, |c| "=≠<>≤≥".contains(c)) };
    let [(at, sign)] = marks[..] else { return None };
    let sides = [text[..at].trim().to_string(), text[at + sign.len_utf8()..].trim().to_string()];
    let plain = |t: &str| t.chars().all(|c| c.is_ascii_digit() || "()#+-*^/ .".contains(c));
    if names.is_empty() || names.len() > 6 || names.iter().any(known) || !sides.iter().all(|s| plain(s) && !s.is_empty()) {
        return None;
    }
    // 上の行の関係
    let end = sheet.lines.iter().position(|l| l.trim() == row).unwrap_or(sheet.lines.len());
    let mut given: Vec<(String, char, String)> = Vec::new();
    for l in sheet.lines[..end].iter().map(|l| l.trim()) {
        if !crate::views::any_letters::premises::premise(l) {
            continue;
        }
        let m = outside(l, |c| "=⊂⊆⊃⊇".contains(c));
        let [(k, c)] = m[..] else { continue };
        let (a, b) = (l[..k].trim().to_string(), l[k + c.len_utf8()..].trim().to_string());
        let mut own = names.clone();
        if letters(&a, &mut own).and_then(|()| letters(&b, &mut own)).is_some() && own.len() == names.len() && !a.is_empty() && !b.is_empty() && !names.contains(&a.to_string().replace(' ', "")) | (c != '=') {
            given.push((a, c, b));
        }
    }
    let mut bad: Option<(u32, f64, f64)> = None;
    for bits in 0..1u32 << names.len() {
        let spot = Spot { names: &names, bits };
        let mut fits = true;
        for (a, c, b) in &given {
            let (a, b) = (inside(a, &spot)?, inside(b, &spot)?);
            fits &= match c {
                '=' => a == b,
                '⊂' | '⊆' => !a || b,
                _ => !b || a,
            };
        }
        if !fits {
            continue;
        }
        let values: Vec<bool> = sets.iter().map(|s| inside(s, &spot)).collect::<Option<_>>()?;
        let value = |side: &str| -> Option<f64> {
            let t = values.iter().enumerate().rev().fold(side.to_string(), |t, (j, v)| t.replace(&format!("(#{j})"), if *v { "(1)" } else { "(0)" }));
            crate::equation::eval_constant_with(&t, sheet.params).ok().map(|v| v.0)
        };
        let (l, r) = (value(&sides[0])?, value(&sides[1])?);
        let yes = match sign {
            '=' => l == r,
            '≠' => l != r,
            '<' => l < r,
            '>' => l > r,
            '≤' => l <= r,
            _ => l >= r,
        };
        if !yes && bad.is_none_or(|b| b.0.count_ones() > bits.count_ones()) {
            bad = Some((bits, l, r));
        }
    }
    if !given.is_empty() {
        notes.push(if given.len() == 1 { "上の行を条件にしました".into() } else { format!("上の {} 行を条件にしました", given.len()) });
    }
    let list = names.join(", ");
    notes.push(format!("χ_S は集合 S の特性関数（S の点で 1、ほかで 0）と読みました。点がどの集合に入るかの {} 通りの全部で、両辺の値を比べました", 1u32 << names.len()));
    let kind = match bad {
        None => format!("成り立つ（真）。どの集合 {list} でも成り立ちます"),
        Some((bits, l, r)) => {
            let place: Vec<String> = names.iter().enumerate().map(|(k, n)| if bits >> k & 1 == 1 { format!("x ∈ {n}") } else { format!("x ∉ {n}") }).collect();
            format!("成り立たない（偽）。反例: {} の点で、左辺は {l}、右辺は {r}", place.join("、"))
        }
    };
    Some(answer(Answer { kind, latex: String::new() }))
}
