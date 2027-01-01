//! 文字を並べた有限集合の等式のある文: $\{a,b\}=\{c,d\}\Rightarrow a=c\land b=d$・$\{a,b\}=\{a,c\}\Rightarrow b=c$。
//!
//! 集合の等式を、互いに含まれること $(a=c\lor a=d)\land(b=c\lor b=d)\land(c=a\lor c=b)\land(d=a\lor d=b)$ に開いて、「どの $a,b,c,d$ でも」の文にする。
//! 「ならば」「同値」のある文だけ（$\{a,b\}=\{b,a\}$ だけの行は、今までの道）

use super::{Read, Sheet};
use crate::views::set_of_sets::{braced, matching, outside, split};

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    Ok(told(line.trim(), sheet, notes))
}

/// 並べた文字（数も）
fn letters(text: &str, sheet: &Sheet) -> Option<Vec<String>> {
    let items: Vec<String> = split(braced(text.trim())?, |c| c == ',').iter().map(|t| t.trim().to_string()).collect();
    let fits = |t: &String| t.parse::<f64>().is_ok() || t.len() == 1 && t.starts_with(|c: char| c.is_ascii_lowercase()) && !matches!(t.as_str(), "e" | "i") && !sheet.params.contains_key(t) && !crate::expand::is_defined(t);
    (items.len() <= 4 && items.iter().all(fits)).then_some(items)
}

/// 集合の等式・所属 1 つを、文字の等式に
fn opened(text: &str, sheet: &Sheet) -> Option<String> {
    let t = text.trim();
    // 括弧・否定・「かつ」「または」の中へ
    if t.starts_with('(') && matching(t) == Some(t.len() - 1) {
        return Some(format!("({})", opened(&t[1..t.len() - 1], sheet)?));
    }
    for c in ['⇔', '⇒', '∨', '∧'] {
        let parts = split(t, |x| x == c);
        if parts.len() > 1 {
            return Some(parts.iter().map(|p| opened(p, sheet)).collect::<Option<Vec<_>>>()?.join(&c.to_string()));
        }
    }
    if !t.contains('⦃') {
        return Some(t.to_string());
    }
    let marks = outside(t, |c| "=≠∈∉⊂⊆".contains(c));
    let [(at, c)] = marks[..] else { return None };
    let (l, r) = (t[..at].trim(), letters(&t[at + c.len_utf8()..], sheet)?);
    let among = |x: &str, v: &[String]| format!("({})", v.iter().map(|y| format!("{x}={y}")).collect::<Vec<_>>().join("∨"));
    let within = |a: &[String], b: &[String]| a.iter().map(|x| among(x, b)).collect::<Vec<_>>().join("∧");
    let body = match c {
        '∈' | '∉' => among(l, &r),
        _ => {
            let l = letters(l, sheet)?;
            if matches!(c, '⊂' | '⊆') { within(&l, &r) } else { format!("{}∧{}", within(&l, &r), within(&r, &l)) }
        }
    };
    Some(if matches!(c, '≠' | '∉') { format!("¬({body})") } else { format!("({body})") })
}

fn told(row: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    // 1 文字だけの波括弧 {a} は、小数部分の記号で届く
    let mut own = row.to_string();
    while let Some(k) = own.find("@fracpart(") {
        let e = k + "@fracpart".len();
        let end = e + matching(&own[e..])?;
        own = format!("{}⦃{}⦄{}", &own[..k], own[e + 1..end].trim(), &own[end + 1..]);
    }
    if !row.contains('⦃') || !row.contains(['⇒', '⇔']) || own.contains(['@', '∣', ';', '…', '[', '×']) {
        return None;
    }
    let text = opened(&own, sheet)?;
    let names = crate::generic::Scan::new(&text)?.names();
    let fits = |n: &String| n.len() == 1 && n.starts_with(|c: char| c.is_ascii_lowercase()) && !sheet.params.contains_key(n) && !crate::expand::is_defined(n) && !sheet.lines.iter().any(|l| l.trim() != row && crate::views::unnamed_sets::settles(l, n));
    if names.is_empty() || names.len() > 6 || !names.iter().all(fits) {
        return None;
    }
    notes.push(format!("∀ が省かれていると読みました（どの数 {} でも）。集合の等式は、互いに含まれることです", names.iter().cloned().collect::<Vec<_>>().join("、")));
    Some(format!("{}({text})", names.iter().map(|n| format!("@forall({n}) ")).collect::<String>()))
}
