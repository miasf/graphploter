//! 商の元としての同値類（文書 42 の ST7）: $[2]\in X/{\sim}$・$[7]_{\sim}\notin X/{\sim}$・$[2]\in Q$（$Q=X/{\sim}$）。角括弧をガウス記号と読まず、
//! `@class(2,∼)∈{quotient}(X,∼)` にそろえる。真偽は `views/quotient/members.rs`（$X/{\sim}=\{[b]\mid b\in X\}$ なので、$\sim$ が $X$ の上の同値関係なら
//! $[a]\in X/{\sim}$ は $a\in X$ と同じ）。
//!
//! 商と類を並べた等式 $X/{\sim}=\{[1],[2],[3]\}$ の $[1]$ は、$X$ の中の類 $\{r\in X\mid1\sim r\}$ にする

use super::classes::{brackets, tuple, Bracket};
use super::{Read, Sheet};
use crate::views::quotient::FINITE;
use crate::views::set_of_sets::{bare, matching, name_of, split};

/// 商の文の、台と関係
pub(super) fn sides(text: &str, sheet: &Sheet) -> Option<(String, String)> {
    let t = bare(text);
    if let Some(rest) = t.strip_prefix(FINITE.strip_suffix('(')?) {
        let end = matching(rest).filter(|e| e + 1 == rest.len())?;
        let inner = &rest[1..end];
        let rel = *split(inner, |c| c == ',').last()?;
        let set = inner[..inner.len() - rel.len()].trim_end().strip_suffix(',')?;
        return Some((set.trim().into(), rel.trim().into()));
    }
    // 有限と書いてない台 ℤ/∼ は、数の関係の記号のときだけ
    let parts = split(t, |c| c == '/');
    let [set, rel] = parts.as_slice() else { return None };
    let rel = bare(rel);
    let known = sheet.lines.iter().filter(|l| l.contains('⇔')).filter_map(|l| crate::parser::relation_head(l)).any(|h| h.0 == rel && h.1.len() == 1);
    (known && !set.is_empty() && !rel.starts_with(char::is_alphanumeric)).then(|| (bare(set).into(), rel.into()))
}

/// 商か、商に決めた名前（返すのは台・関係と、使った名前）
fn target(text: &str, sheet: &Sheet) -> Option<(String, String, Option<String>)> {
    let t = bare(text);
    if let Some(n) = name_of(t) {
        let right = sheet.lines.iter().find_map(|l| l.split_once('=').filter(|(h, _)| name_of(h).as_ref() == Some(&n)).map(|p| p.1))?;
        let (set, rel) = sides(right, sheet)?;
        return Some((set, rel, Some(n)));
    }
    sides(t, sheet).map(|(s, r)| (s, r, None))
}

/// 項の終わり（論理の記号か、括弧の終わりか、行の終わり）
pub(super) fn term_end(text: &str) -> usize {
    let mut depth = 0i32;
    for (k, c) in text.char_indices() {
        match c {
            '(' | '[' | '⦃' | '{' => depth += 1,
            ')' | ']' | '⦄' | '}' if depth == 0 => return k,
            ')' | ']' | '⦄' | '}' => depth -= 1,
            '∧' | '∨' | '⇒' | '⇔' | '⇐' | ',' | '∣' | '=' | '≠' if depth == 0 => return k,
            _ => {}
        }
    }
    text.len()
}

/// 類の点と、下付きの関係
pub(super) fn point_of(b: &Bracket) -> (String, Option<String>) {
    match b.inner.rsplit_once(',').filter(|_| b.class) {
        Some((p, r)) => (p.trim().into(), Some(r.trim().into())),
        None => (b.inner.clone(), None),
    }
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !line.contains(['∈', '∉', '=', '≠']) || !line.contains(['[', '@']) || crate::parser::relation_head(line).is_some() {
        return Ok(None);
    }
    let all = brackets(line);
    if all.is_empty() {
        return Ok(None);
    }
    let mut out = String::new();
    let mut from = 0;
    let mut used = Vec::new();
    let sign = |r: &str| crate::relation::sign_text(r);
    for b in &all {
        let rest = line[b.to..].trim_start();
        let Some(belongs) = rest.chars().next().filter(|c| "∈∉".contains(*c)) else { continue };
        let start = line.len() - rest.len() + belongs.len_utf8();
        let end = start + term_end(&line[start..]);
        let Some((set, rel, name)) = target(&line[start..end], sheet) else { continue };
        let (p, own) = point_of(b);
        if let Some(own) = own.filter(|o| *o != rel) {
            return Err(format!("[ ] の下付きの関係 {} が、商の関係 {} と違います。同じ関係の類で書いてください", sign(&own), sign(&rel)));
        }
        used.extend(name);
        out.push_str(&line[from..b.from]);
        out.push_str(&format!("@class({p},{rel}){belongs}{FINITE}{set},{rel})"));
        from = end;
        if notes.is_empty() {
            notes.push(format!("[ ] は、関係 {} の同値類と読みました", sign(&rel)));
        }
    }
    if from == 0 {
        return Ok(listed(line, &all, sheet, notes));
    }
    out.push_str(&line[from..]);
    if !used.is_empty() {
        super::depends(&out, used);
    }
    Ok(Some(out))
}

/// 商 1 つと、波括弧の中の類の等式
fn listed(line: &str, all: &[Bracket], sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let at = crate::views::set_of_sets::outside(line, |c| "=≠".contains(c));
    let [(k, c)] = at.as_slice() else { return None };
    let (left, right) = (&line[..*k], &line[k + c.len_utf8()..]);
    let list = |t: &str| bare(t).starts_with('⦃');
    let (space, _) = [(left, right), (right, left)].into_iter().find(|(s, l)| list(l) && target(s, sheet).is_some())?;
    let (set, rel, name) = target(space, sheet)?;
    let mut out = String::new();
    let mut from = 0;
    for b in all {
        let (p, own) = point_of(b);
        // 集合の元の位置（⦃ か , の後ろ）だけ
        let element = line[..b.from].trim_end().ends_with(['⦃', ',']);
        if !element || own.is_some_and(|o| o != rel) {
            return None;
        }
        out.push_str(&line[from..b.from]);
        out.push_str(&inside(&p, &set, &rel, line, sheet));
        from = b.to;
    }
    out.push_str(&line[from..]);
    notes.push(format!("[ ] は、関係 {} の同値類と読みました", crate::relation::sign_text(&rel)));
    if let Some(n) = name {
        super::depends(&out, vec![n]);
    }
    Some(out)
}

/// 台の中の類 $\{r\in X\mid p\sim r\}$ の文
pub(super) fn inside(p: &str, set: &str, rel: &str, line: &str, sheet: &Sheet) -> String {
    let k = super::letter(sheet, line);
    let v = match tuple(p) {
        Some(n) => {
            let more = super::letter(sheet, &format!("{line}{k}"));
            let last = super::letter(sheet, &format!("{line}{k}{more}"));
            format!("({})", [k, more, last][..n.min(3)].join(","))
        }
        None => k,
    };
    let holds = if rel.chars().count() == 1 && !rel.starts_with(char::is_alphanumeric) { format!("(({p}){rel}{v})") } else { format!("(({p},{v})∈{rel})") };
    format!("⦃{v}∣({v}∈({set}))∧{holds}⦄")
}
