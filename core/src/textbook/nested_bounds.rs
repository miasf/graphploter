//! 上極限・下極限の、もとの定義。$\inf_{N\ge1}\sup_{n\ge N}a_n$・$\inf\{\sup\{a_n\mid n\ge N\}\mid N\ge1\}$・$\lim_{N\to\infty}\sup_{n\ge N}a_n$ は
//! $\limsup_{n\to\infty}a_n$、sup と inf を入れ替えたものは $\liminf$。
//!
//! 後ろの番号だけの上限は $N$ について減る一方なので、下限は $N$ の始まりによらず、$N\to\infty$ の極限と同じ（だから範囲の始まりの数は見ない）。
//! 中の式が $N$ を使うときと、$n$ が番号でないときは、この読み方をしない

use super::{Read, Sheet};
use crate::generic::body::Scan;
use crate::views::set_of_sets::{bare, braced, matching, name_of, split};

/// 文の頭の `(中身)` と、その後ろ
fn group(rest: &str) -> Option<(&str, &str)> {
    let rest = rest.trim_start();
    let end = rest.starts_with('(').then(|| matching(rest))??;
    Some((&rest[1..end], &rest[end + 1..]))
}

fn uses(text: &str, name: &str) -> bool {
    Scan::new(text).map_or(true, |s| s.names().iter().any(|n| n == name))
}

/// 番号に使う文字
fn counts(n: &str) -> bool {
    n.chars().next().is_some_and(|c| ('i'..='n').contains(&c.to_ascii_lowercase()))
}

/// 外側の $N$ の範囲: $N\ge c$・$N\in\mathbb N$・$N\in\mathbb Z\cap[c,\infty)$（$c$ は数）の文字
fn unbounded(cond: &str) -> Option<String> {
    let cond = bare(cond);
    if let Some((n, c)) = cond.split_once(">=").or_else(|| cond.split_once('≥')).or_else(|| cond.split_once('>')) {
        return c.trim().parse::<f64>().ok().and_then(|_| name_of(n));
    }
    let (n, set) = cond.split_once('∈')?;
    let set = bare(set).replace(' ', "");
    let from = set.strip_prefix("ℤ∩").and_then(|s| s.strip_prefix(['[', '(']));
    let from = from.and_then(|s| s.strip_suffix(",∞)"));
    (set == "ℕ" || from.is_some_and(|c| c.parse::<f64>().is_ok())).then(|| name_of(n)).flatten()
}

/// 内側の範囲 $n\ge N$・$n\in\mathbb Z\cap[N,\infty)$ の、$n$ と $N$
fn from_letter(cond: &str) -> Option<(String, String)> {
    let cond = bare(cond);
    let (n, from) = match cond.split_once(">=").or_else(|| cond.split_once('≥')) {
        Some(sides) => sides,
        None => {
            let (n, set) = cond.split_once('∈')?;
            (n, bare(set).strip_prefix("ℤ∩")?.trim_start().strip_prefix('[')?.strip_suffix(",∞)")?)
        }
    };
    Some((name_of(n)?, name_of(from)?)).filter(|(n, from)| n != from && counts(n))
}

/// 内側 `@sup(n∈…) 中身`・`@supof(⦃中身∣n>=N⦄)` の、$n$・$N$・中身（集合の形のときだけ）・その後ろ
fn inner<'t>(rest: &'t str, op: &str) -> Option<(String, String, Option<&'t str>, &'t str)> {
    let rest = rest.trim_start().strip_prefix('@')?.strip_prefix(op)?;
    if let Some(rest) = rest.strip_prefix("of") {
        let (set, after) = group(rest)?;
        let sides = split(braced(bare(set))?, |c| c == '∣');
        let [body, cond] = sides.as_slice() else { return None };
        let (n, from) = from_letter(cond)?;
        return Some((n, from, Some(*body), after));
    }
    let (range, after) = group(rest)?;
    let (n, from) = from_letter(range)?;
    Some((n, from, None, after))
}

/// 位置 `k` から始まる、外側と内側の組を書き直したもの（書き直した文と、その後ろ）
fn at(rest: &str) -> Option<(String, &str, bool)> {
    let made = |n: &str, up: bool| format!("@lim{}({n},∞) ", if up { "sup" } else { "inf" });
    for (outer, up) in [("inf", true), ("sup", false)] {
        let op = if up { "sup" } else { "inf" };
        let Some(after) = rest.strip_prefix('@').and_then(|r| r.strip_prefix(outer)) else { continue };
        // inf{ sup{…} | N ≥ 1 }
        if let Some(after) = after.strip_prefix("of") {
            let (set, tail) = group(after)?;
            let sides = split(braced(bare(set))?, |c| c == '∣');
            let [value, cond] = sides.as_slice() else { return None };
            let (n, from, body, left) = inner(value, op)?;
            let body = body.unwrap_or(left);
            let whole = left.trim().is_empty() || body == left;
            return (whole && unbounded(cond)? == from && !uses(body, &from)).then(|| (format!("({}({}))", made(&n, up), body.trim()), tail, up));
        }
        let (range, after) = group(after)?;
        return prefixed(&unbounded(range)?, after, op).map(|(t, tail)| (made(&t.0, up) + &t.1, tail, up));
    }
    let after = rest.strip_prefix("@lim").and_then(group)?;
    let (n, to) = after.0.split_once(',')?;
    let name = name_of(n).filter(|_| to.trim() == "∞")?;
    [("sup", true), ("inf", false)].into_iter().find_map(|(op, up)| prefixed(&name, after.1, op).map(|(t, tail)| (made(&t.0, up) + &t.1, tail, up)))
}

/// 外側の文字が前に書いてある形の、内側（$n$ と中身）と、その後ろ
fn prefixed<'t>(name: &str, after: &'t str, op: &str) -> Option<((String, String), &'t str)> {
    let (n, from, body, left) = inner(after, op)?;
    if from != name {
        return None;
    }
    match body {
        Some(b) => (!uses(b, name)).then(|| ((n, format!("({})", b.trim())), left)),
        None => (!uses(left, name)).then(|| ((n, String::new()), left)),
    }
}

/// 和・差・積の中の後ろの上限・下限 $\lim_{n\to\infty}\left(\sup_{k\ge n}a_k-\inf_{k\ge n}a_k\right)$ は、それぞれの上極限・下極限の式
/// （有限の値の和・差・積は連続。$n$ がほかに残る式・割り算のある式は読まない）
fn mixed(rest: &str) -> Option<(String, &str, Vec<bool>)> {
    let after = rest.strip_prefix("@lim").and_then(group)?;
    let (n, to) = after.0.split_once(',')?;
    let name = name_of(n).filter(|_| to.trim() == "∞")?;
    let (inside, tail) = group(after.1)?;
    let (mut out, mut from, mut kinds) = (String::new(), 0, Vec::new());
    for (k, _) in inside.match_indices('@') {
        for (word, up) in [("@sup", true), ("@inf", false)] {
            let Some((range, left)) = inside[k..].strip_prefix(word).and_then(group) else { continue };
            let (v, lower) = from_letter(range)?;
            if lower != name {
                return None;
            }
            out += &inside[from..k];
            out += &format!("@lim{}({v},∞)", if up { "sup" } else { "inf" });
            from = inside.len() - left.len();
            kinds.push(up);
        }
    }
    out += &inside[from..];
    (kinds.len() > 1 && !uses(&out, &name) && !out.contains('/')).then(|| (format!("({out})"), tail, kinds))
}

/// 番号を入れて書いた式だけの $\inf_{n\ge1}\sup_{k\ge n}(-1)^k(1+\frac1k)$ は、番号を類に分けて正確に決める道がもうある。
/// 決めた数列 $a_n$ を使うものと、集合・極限の形だけを直す
fn needed(line: &str, sheet: &Sheet) -> bool {
    let sequence = |l: &String| l.split_once("_(").and_then(|(n, _)| name_of(n)).filter(|_| l.contains('='));
    ["@supof", "@infof", "@lim(", "@limsup(", "@liminf("].iter().any(|w| line.contains(w)) || sheet.lines.iter().filter(|l| l.trim() != line.trim()).filter_map(sequence).any(|n| uses(line, &n))
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !(line.contains("@sup") && (line.contains("@inf") || line.contains("@lim(")) || line.contains("@inf") && line.contains("@lim(")) {
        return Ok(None);
    }
    if !needed(line, sheet) {
        return Ok(None);
    }
    let (mut out, mut from, mut kinds) = (String::new(), 0, Vec::new());
    for (k, _) in line.match_indices('@') {
        if k < from {
            continue;
        }
        if let Some((text, tail, own)) = mixed(&line[k..]) {
            out += &line[from..k];
            out += &text;
            from = line.len() - tail.len();
            kinds.extend(own);
            continue;
        }
        if let Some((text, tail, up)) = at(&line[k..]) {
            out += &line[from..k];
            out += &text;
            from = line.len() - tail.len();
            kinds.push(up);
        }
    }
    if kinds.is_empty() {
        return Ok(None);
    }
    for (up, text) in [(true, "後ろの番号だけの上限 sup_{n≥N} の、N を大きくした極限（下限）は上極限 limsup"), (false, "後ろの番号だけの下限 inf_{n≥N} の、N を大きくした極限（上限）は下極限 liminf")] {
        if kinds.contains(&up) {
            notes.push(text.into());
        }
    }
    Ok(Some(out + &line[from..]))
}
