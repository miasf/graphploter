//! 内分・重心の位置ベクトルの等式: $\vec p=\frac{n\vec a+m\vec b}{m+n}$ の下の $\vec p-\vec a=\frac m{m+n}(\vec b-\vec a)$、
//! $\vec g=\frac{\vec a+\vec b+\vec c}3$ の下の $(\vec a-\vec g)+(\vec b-\vec g)+(\vec c-\vec g)=\vec0$。
//!
//! どの項もベクトル 1 つの実数倍の等式は、成分ごとに同じ等式なので、ベクトルを数の文字と見て [`super::coefficients::settle`] で決める
//! （数直線の上の反例は、ベクトルの反例でもある）。内積・外積・大きさのある行は [`super::above`]

use super::chance::poly::{read as fraction, Frac, Poly};
use super::coefficients::{constant, counterexample, settle, Truth};
use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::parser::parse;
use crate::views::set_of_sets::split;

fn vector(n: &str) -> bool {
    n.len() == 5 && n.starts_with("vec_") && n.ends_with(|c: char| c.is_ascii_lowercase())
}

/// 両辺の差。ベクトルの 1 次の同次式（か、ベクトルの無い数の等式）だけ
fn gap(row: &str, sheet: &Sheet) -> Option<(Frac, bool)> {
    if row.contains(['@', ';', ',', '⦃', '⟦', '[', '∈', '<', '>', '≤', '≥', '≠', '∣', '⇒', '⇔', '∧', '∨', '\'', '|', '×', '⟂', '_']) && !row.contains("vec_") || row.contains(['@', '×', '⟂', '⇒', '⇔', '∧', '∈', '<', '>', ',', '≠']) || row.contains("abs(") {
        return None;
    }
    let row = row.replace("{vec_0}", "0");
    let sides = split(&row, |c| c == '=');
    let [l, r] = sides.as_slice() else { return None };
    let leaf = |n: &str| {
        let number = n.len() == 1 && n.starts_with(|c: char| c.is_ascii_lowercase()) && !matches!(n, "x" | "y" | "z" | "e" | "i") || super::given_equations::letter(n);
        ((vector(n) || number) && !sheet.params.contains_key(n)).then(|| Frac::of(Poly::var(n)))
    };
    let read = |t: &str| fraction(&parse(t).ok()?, &leaf);
    let d = read(l)?.sub(&read(r)?)?;
    let degree = |p: &Poly| -> Option<u32> {
        let all: Vec<u32> = p.0.keys().map(|k| k.iter().filter(|(n, _)| vector(n)).map(|(_, e)| *e).sum()).collect();
        let first = *all.first()?;
        all.iter().all(|d| *d == first).then_some(first)
    };
    if d.0.is_zero() {
        return Some((d, true));
    }
    let of = degree(&d.0)?;
    (of <= 1 && degree(&d.1)? == 0).then_some((d, of == 1))
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let t = line.trim();
    if !t.contains("vec_") || !t.contains('=') {
        return Ok(None);
    }
    if let Some(found) = told(t, sheet) {
        return Ok(Some(found));
    }
    // 内積・大きさのある行: 上の行で決めた c=2a を、式に開いてから above.rs で
    let end = sheet.lines.iter().position(|l| l.trim() == t).unwrap_or(sheet.lines.len());
    let (mut own, mut lines) = (t.to_string(), sheet.lines[..end].to_vec());
    let mut opened = false;
    for _ in 0..4 {
        let found = lines.iter().enumerate().find_map(|(k, l)| {
            let (name, by) = l.split_once('=').filter(|(_, r)| !r.contains(['=', '[', '⟦']))?;
            let n = crate::views::unwritten(name.trim());
            let open = by.contains("vec_") && vector(&n) && !by.contains(name.trim()) && !by.contains(',');
            (open && crate::parser::parse(by).is_ok()).then(|| (k, name.trim().to_string(), format!("({})", by.trim())))
        });
        let Some((k, name, by)) = found else { break };
        lines.remove(k);
        opened |= own.contains(&name);
        own = own.replace(&name, &by);
        lines.iter_mut().for_each(|l| *l = l.replace(&name, &by));
    }
    if !opened {
        return Ok(None);
    }
    super::above::read(&own, &Sheet::new(sheet.params, &lines, &[]), notes)
}

fn told(t: &str, sheet: &Sheet) -> Option<String> {
    let (own, true) = gap(t, sheet)? else { return None };
    let end = sheet.lines.iter().position(|l| l.trim() == t).unwrap_or(sheet.lines.len());
    let rows: Vec<(&str, Option<(Frac, bool)>)> = sheet.lines[..end].iter().map(|l| l.trim()).filter(|l| *l != t).map(|l| (l, gap(l, sheet))).collect();
    let mut letters = own.letters();
    let mut used = vec![false; rows.len()];
    while let Some(k) = (0..rows.len()).find(|&k| !used[k] && rows[k].1.as_ref().is_some_and(|(f, _)| f.letters().iter().any(|n| letters.contains(n)))) {
        used[k] = true;
        letters.extend(rows[k].1.iter().flat_map(|r| r.0.letters()));
        letters.sort();
        letters.dedup();
    }
    let given: Vec<&Frac> = rows.iter().zip(&used).filter(|(_, u)| **u).filter_map(|(r, _)| r.1.as_ref().map(|g| &g.0)).collect();
    if given.is_empty() {
        return None;
    }
    // 成分を決めたベクトル・読めない条件があれば、ほかの道で
    let name = |n: &str| crate::views::written(n);
    if rows.iter().zip(&used).any(|((l, g), u)| !u && g.is_none() && letters.iter().any(|n| l.contains(&name(n)) && vector(n))) {
        return None;
    }
    let zero: Vec<Poly> = given.iter().map(|f| f.0.clone()).collect();
    let nonzero: Vec<Poly> = given.iter().map(|f| f.1.clone()).filter(|p| constant(p).is_none()).collect();
    let (arrows, numbers): (Vec<&String>, Vec<&String>) = letters.iter().partition(|n| vector(n));
    let list = |v: &[&String]| v.iter().map(|n| crate::expand::screen_name(n).replace("vec_", "")).collect::<Vec<_>>().join("、");
    let count = if given.len() == 1 { "上の行の等式".to_string() } else { format!("上の {} つの等式", given.len()) };
    let what = if numbers.is_empty() { format!("どのベクトル {} でも", list(&arrows)) } else { format!("どのベクトル {}・どの数 {} でも", list(&arrows), list(&numbers)) };
    let kind = match settle(&zero, &nonzero, &own)? {
        Truth::True => format!("成り立つ（真）。{count}を満たす、{what}（両辺のベクトルの係数を比べました）"),
        Truth::False => format!("成り立たない（偽）。{count}を満たすベクトルでは、決して成り立ちません"),
        Truth::Depends => {
            let at = counterexample(&zero, &nonzero, &own, &letters)?.replace("vec_", "");
            format!("一般には成り立たない（偽）。反例: 数直線の上のベクトル（数）で {at}")
        }
        Truth::Clash => return None,
    };
    Some(answer(Answer { kind, latex: String::new() }))
}
