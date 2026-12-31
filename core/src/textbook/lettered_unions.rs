//! 端に決めていない文字のある区間の和・共通部分 $\bigcap_{\varepsilon>0}(a-\varepsilon,a+\varepsilon)=\{a\}$・$\bigcup_{n\in\mathbb N}[a+\frac1n,b-\frac1n]=(a,b)$ を、
//! 「どの $a,b$ でも」の文に。
//!
//! $x\in\bigcap_{n}I_n$ は $\forall n\ (x\in I_n)$、$\bigcup$ は $\exists n$。相手は区間・1 点・$\emptyset$

use super::{Read, Sheet};
use crate::views::set_of_sets::{bare, braced, matching, outside, round, split};

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !line.contains("@bigcap(") && !line.contains("@bigcup(") {
        return Ok(None);
    }
    let marks = outside(line, |c| "=≠⊆⊂⊇⊃∪∩∖△∧∨⇒⇔∈".contains(c));
    let [(at, sign @ ('=' | '⊆' | '⊂' | '⊇' | '⊃'))] = marks[..] else { return Ok(None) };
    let (l, r) = (line[..at].trim(), line[at + sign.len_utf8()..].trim());
    let flip = |c: char| match c { '⊆' | '⊂' => '⊇', '⊇' | '⊃' => '⊆', c => c };
    let Some((t, letters)) = statement(l, r, sign, sheet).or_else(|| statement(r, l, flip(sign), sheet)) else { return Ok(None) };
    if letters.is_empty() {
        notes.push("どの x でも、x が入る番号があるかを調べました".into());
        return Ok(Some(t));
    }
    notes.push(format!("{} は、どの実数でもよい文字と読みました（値を決めるなら、a = 1 のような行を足してください）", letters.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("・")));
    Ok(Some(t))
}

/// 点 `x` が区間・1 点・空集合に入る条件
fn inside(set: &str, x: &str) -> Option<String> {
    let t = set.trim();
    if t == "∅" {
        return Some("0=1".into());
    }
    let one = super::braces::as_set(t);
    if let Some(inner) = braced(one.as_deref().unwrap_or(t)) {
        return (!inner.contains(['∣', ',', '…'])).then(|| format!("{x}=({inner})"));
    }
    let end = round(t).filter(|e| *e == t.len() - 1)?;
    let [a, b] = split(&t[1..end], |c| c == ',')[..] else { return None };
    let mut out = Vec::new();
    if a != "-∞" {
        out.push(format!("({a}){}{x}", if t.starts_with('[') { "<=" } else { "<" }));
    }
    if b != "∞" {
        out.push(format!("{x}{}({b})", if t.ends_with(']') { "<=" } else { "<" }));
    }
    Some(if out.is_empty() { "0=0".into() } else { out.join("∧") })
}

fn statement(big: &str, other: &str, sign: char, sheet: &Sheet) -> Option<(String, Vec<String>)> {
    let all = big.starts_with("@bigcap(");
    if !all && !big.starts_with("@bigcup(") {
        return None;
    }
    let open = "@bigcap".len();
    let close = open + matching(&big[open..])?;
    let (n, cond) = big[open + 1..close].split_once(';')?;
    let (n, cond) = (n.trim(), cond.trim());
    let name = crate::views::set_of_sets::name_of(n)?;
    // 番号の範囲
    let rest = cond.strip_prefix(n).unwrap_or_default().trim_start();
    let room = if let Some(k) = super::periodic_unions::first(n, cond) {
        match k {
            None => "ℤ".to_string(),
            Some(1) => "ℕ".into(),
            Some(k) => format!("ℤ∩[{k},∞)"),
        }
    } else if let Some(s) = rest.strip_prefix('∈') {
        let s = s.trim();
        (matches!(s, "ℕ" | "ℤ" | "ℝ") || s.starts_with(['(', '['])).then(|| s.to_string())?
    } else if rest.replace(' ', "") == ">0" {
        "(0,∞)".into()
    } else {
        return None;
    };
    let body = big[close + 1..].trim();
    let body = bare(body);
    // 決めていない小文字
    let taken = |v: &str| sheet.params.contains_key(v) || sheet.functions().contains_key(v) || sheet.lines.iter().any(|l| super::laws::left_name(l).as_deref() == Some(v));
    let mut letters: Vec<String> = Vec::new();
    for t in [body, other] {
        for v in crate::generic::Scan::new(t).map(|s| s.names()).unwrap_or_default() {
            if v == name || letters.contains(&v) {
                continue;
            }
            if taken(&v) || !v.starts_with(|c: char| c.is_ascii_lowercase()) || matches!(v.as_str(), "x" | "y" | "z") {
                return None;
            }
            letters.push(v);
        }
    }
    // 文字が無くても、両端が 1/n のように動く開いた区間は、番号を消す道が読めない
    let moving = || {
        let end = round(body).filter(|e| *e == body.len() - 1)?;
        let v = split(&body[1..end], |c| c == ',');
        let both = v.len() == 2 && v.iter().all(|t| t.contains('/') && crate::generic::uses(t, &name));
        (both && !all && body.starts_with('(') && body.ends_with(')')).then_some(())
    };
    if letters.is_empty() && moving().is_none() || letters.len() > 2 {
        return None;
    }
    let x = ["x", "t", "u", "s", "v"].into_iter().find(|v| *v != name && !letters.iter().any(|l| l == v) && !taken(v))?;
    let (each, there) = (inside(body, x)?, inside(other, x)?);
    let heads: String = letters.iter().map(|v| format!("@forall({}) ", crate::views::written(v))).collect();
    let through = format!("({}({n}∈{room}) ({each}))", if all { "@forall" } else { "@exists" });
    let link = match sign { '=' => '⇔', '⊆' | '⊂' => '⇒', _ => '⇐' };
    // 区間 (a, b) は a < b のときだけ書く
    let ordered = [body, other].iter().filter_map(|t| {
        let t = t.trim();
        let end = round(t).filter(|e| *e == t.len() - 1)?;
        let [a, b] = split(&t[1..end], |c| c == ',')[..] else { return None };
        (letters.len() == 2 && letters.iter().any(|v| crate::views::written(v) == a) && letters.iter().any(|v| crate::views::written(v) == b)).then(|| format!("{a}<{b}⇒"))
    }).next().unwrap_or_default();
    Some((format!("{heads}@forall({x}) ({ordered}({through}{link}({there})))"), letters))
}
