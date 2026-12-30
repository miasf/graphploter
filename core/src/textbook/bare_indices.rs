//! 範囲を書いていない番号 $\forall n\ (a_n>0)$・$\exists n\ (a_n=4)$ に、範囲を補う。
//!
//! - $a_n=\dots$・$a_{n+1}=\dots$・$f_n(x)=\dots$ の行がある名前の下付きに出る文字は、数列の番号: 初めの番号（$a_0$ があれば 0、無ければ 1）から。
//!   負の番号・分数を動くと読むと、$a_n=\frac1n$ の $\forall n\ (a_n>0)$ に $n=-1$ の反例が出る。読んだ範囲は行の注に書く
//! - ほかの下付き（行列・ベクトルの成分など）の文字は整数。画面の変換は、下付きに出る番号だけを範囲無しで渡す

use super::{Read, Sheet};
use crate::views::set_of_sets::matching;

/// 番号の文字として書く習慣のある文字か
fn is_index(v: &str) -> bool {
    v.len() == 1 && v.chars().all(|c| ('i'..='n').contains(&c) || c == 'N')
}

/// 下付き `名前_(…v…)` の名前
fn owner(line: &str, v: &str) -> Vec<String> {
    let mut out = Vec::new();
    for (k, _) in line.match_indices("_(") {
        let Some(end) = matching(&line[k + 1..]) else { continue };
        let inside: Vec<char> = line[k + 2..k + 1 + end].chars().collect();
        let own = v.chars().next();
        let alone = |i: usize| Some(inside[i]) == own && !(i > 0 && inside[i - 1].is_alphabetic()) && !inside.get(i + 1).is_some_and(|c| c.is_alphabetic());
        if !(0..inside.len()).any(alone) {
            continue;
        }
        let head: String = line[..k].chars().rev().take_while(|c| c.is_alphanumeric()).collect::<Vec<_>>().into_iter().rev().collect();
        if let Some(name) = head.chars().last().filter(|c| c.is_alphabetic()) {
            out.push(name.to_string());
        }
    }
    out
}

/// 数列（番号つきの関数）`name` を決める行があれば、初めの番号
fn start(name: &str, line: &str, sheet: &Sheet) -> Option<i64> {
    let squeezed = |l: &str| l.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    let heads: Vec<String> = sheet.lines.iter().filter(|l| l.as_str() != line).filter_map(|l| l.split_once('=')).map(|(h, _)| squeezed(h)).collect();
    // `a_(n)`・`a_(n+1)`・`f_(n)(x)`
    let rule = heads.iter().any(|h| {
        h.strip_prefix(&format!("{name}_(")).is_some_and(|rest| {
            let letter = rest.chars().next().is_some_and(|c| is_index(&c.to_string()));
            let at = rest.find(')').unwrap_or(0);
            letter && rest[1..at.max(1)].chars().all(|c| c.is_ascii_digit() || matches!(c, '+' | '-'))
        })
    });
    if !rule {
        return None;
    }
    let zero = sheet.params.contains_key(&format!("{name}0")) || heads.iter().any(|h| *h == format!("{name}_(0)") || *h == format!("{name}0"));
    Some(i64::from(!zero))
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !line.contains("_(") || !(line.contains("@forall(") || line.contains("@exists(")) {
        return Ok(None);
    }
    let (mut out, mut told) = (line.to_string(), Vec::new());
    for v in ["i", "j", "k", "l", "m", "n", "N"] {
        let bare = |q: &str| format!("@{q}({v})");
        if !["forall", "exists"].iter().any(|q| out.contains(&bare(q))) {
            continue;
        }
        let owners = owner(line, v);
        if owners.is_empty() {
            continue;
        }
        let first = owners.iter().filter_map(|a| start(a, line, sheet)).max();
        let range = match first {
            Some(0) => "ℤ∩[0,∞)",
            Some(_) => "ℕ",
            None => "ℤ",
        };
        for q in ["forall", "exists"] {
            out = out.replace(&bare(q), &format!("@{q}({v}∈{range})"));
        }
        if let Some(k) = first {
            told.push(format!("{v} は {k} から"));
        }
    }
    if out == line {
        return Ok(None);
    }
    if !told.is_empty() {
        notes.push(format!("数列の番号の範囲: {}（書いていないので、初めの番号から）", told.join("、")));
    }
    Ok(Some(out))
}
