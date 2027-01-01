//! 直積の成分への射影の像。$A$ が点の集合のとき、定義のとおりの集合にする（$k$ は 1 から）。
//!
//! | 書き方 | 読み |
//! |---|---|
//! | $\pi_1(A)$・$\pi_x[A]$・$\operatorname{pr}_1(A)$・$\operatorname{proj}_x(A)$ | $\{x\mid\exists y,(x,y)\in A\}$ |
//! | $\pi_{x,y}[A]$（$A$ は 3 成分） | $\{(x,y)\mid\exists z,(x,y,z)\in A\}$ |
//!
//! $A$ が集合と分からない $\pi_1(X)$ と、$\pi_1$ を自分で決めてある一覧は、読み替えない

use super::{Read, Sheet};
use crate::views::set_of_sets::{bare, braced, matching, name_of, outside, split};

const HEADS: [&str; 3] = ["{pi}_", "{pr}_", "{proj}_"];
const LETTERS: [&str; 4] = ["x", "y", "z", "w"];

/// 集合の文の、点の成分の数（分からなければ None）
fn components(text: &str, sheet: &Sheet, depth: usize) -> Option<usize> {
    if depth > 8 {
        return None;
    }
    let t = bare(text);
    // 和・共通部分・差は、読める 1 つから
    let parts = split(t, |c| "∩∪∖△".contains(c));
    if parts.len() > 1 {
        return parts.iter().find_map(|p| components(p, sheet, depth + 1));
    }
    let factors = split(t, |c| c == '×');
    if factors.len() > 1 {
        return factors.iter().map(|p| components(p, sheet, depth + 1)).sum();
    }
    if let Some(inner) = braced(t) {
        let head = split(inner, |c| c == '∣')[0];
        // 並べた集合は 1 つ目の元の、条件で書いた集合は縦棒の前の、組 (a, b) の成分
        let written = split(split(head, |c| c == '∈')[0], |c| c == ',')[0].trim();
        let tuple = written.strip_prefix('(').and_then(|r| r.strip_suffix(')')).filter(|_| matching(written) == Some(written.len() - 1));
        return Some(tuple.map_or(1, |r| split(r, |c| c == ',').len())).filter(|_| !written.is_empty());
    }
    if t.starts_with(['[', ']']) || matches!(t, "ℝ" | "ℤ" | "ℕ" | "ℚ") {
        return Some(1);
    }
    let name = name_of(t)?;
    let row = sheet.lines.iter().filter_map(|l| l.split_once('=')).find(|(l, _)| name_of(l).as_deref() == Some(name.as_str()))?.1;
    components(row, sheet, depth + 1)
}

/// 添字 `1`・`(x)`・`(x,y)` の、残す成分の番号と、添字の長さ
fn kept(text: &str) -> Option<(Vec<usize>, usize)> {
    let (list, len) = if text.starts_with('(') {
        let end = crate::views::set_of_sets::thin(text)?;
        (&text[1..end], end + 1)
    } else {
        let end = text.find(|c: char| !c.is_ascii_digit()).filter(|e| *e > 0)?;
        (&text[..end], end)
    };
    let of = |t: &str| LETTERS.iter().position(|l| *l == t.trim()).or_else(|| t.trim().parse::<usize>().ok()?.checked_sub(1));
    let v: Vec<usize> = split(list, |c| c == ',').into_iter().map(of).collect::<Option<_>>()?;
    let mut sorted = v.clone();
    sorted.sort_unstable();
    sorted.dedup();
    (sorted.len() == v.len()).then_some((v, len))
}

/// `text` の頭の射影の呼び出し（長さと、書き直した文と、注）
fn call(text: &str, sheet: &Sheet) -> Option<(usize, String, String)> {
    let head = HEADS.iter().find(|h| text.starts_with(**h))?;
    let (keep, len) = kept(&text[head.len()..])?;
    let rest = &text[head.len() + len..];
    let open = rest.trim_start();
    let open = open.strip_prefix("@gauss").unwrap_or(open);
    if !open.starts_with('(') {
        return None;
    }
    let from = text.len() - open.len();
    let end = matching(open).filter(|_| open.is_char_boundary(1))?;
    let inner = open[1..end].trim();
    if !outside(inner, |c| c == ',').is_empty() {
        return None;
    }
    let set = inside(inner, sheet).unwrap_or_else(|| inner.to_string());
    let n = components(&set, sheet, 0)?;
    if n < 2 || n > LETTERS.len() || keep.iter().any(|k| *k >= n) || keep.len() >= n {
        return None;
    }
    let point = |v: &[usize]| {
        let names = v.iter().map(|k| LETTERS[*k]).collect::<Vec<_>>().join(",");
        if v.len() == 1 { names } else { format!("({names})") }
    };
    let gone: String = (0..n).filter(|k| !keep.contains(k)).map(|k| format!("@exists({}) ", LETTERS[k])).collect();
    let all: Vec<usize> = (0..n).collect();
    let note = {
        let said = |v: &[usize]| point(v).replace(',', ", ");
        let some: Vec<&str> = (0..n).filter(|k| !keep.contains(k)).map(|k| LETTERS[k]).collect();
        format!("{} は、{} 成分への射影 {{{} ∣ ある {} で {} ∈ A}}", shown(head, &text[head.len()..head.len() + len]), said(&keep), said(&keep), some.join(", "), said(&all))
    };
    Some((from + end + 1, format!("⦃{}∣{gone}{}∈({set})⦄", point(&keep), point(&all)), note))
}

/// 画面に出す名前 π₁・pr₁
fn shown(head: &str, index: &str) -> String {
    let name = if head == "{pi}_" { "π" } else { head.trim_matches(['{', '}', '_']) };
    let index = index.trim_matches(['(', ')']);
    match index {
        "1" => format!("{name}₁"),
        "2" => format!("{name}₂"),
        "3" => format!("{name}₃"),
        _ => format!("{name}_{index}"),
    }
}

/// 中の射影も読んだ文（無ければ None）
fn inside(text: &str, sheet: &Sheet) -> Option<String> {
    replace(text, sheet, &mut Vec::new())
}

fn replace(text: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let (mut out, mut from, mut at) = (String::new(), 0, 0);
    while let Some(k) = HEADS.iter().filter_map(|h| text[at..].find(h)).min().map(|k| k + at) {
        let Some((len, new, note)) = call(&text[k..], sheet) else {
            at = k + 1;
            continue;
        };
        out += &text[from..k];
        out += &new;
        if !notes.contains(&note) {
            notes.push(note);
        }
        from = k + len;
        at = from;
    }
    (from > 0).then(|| out + &text[from..])
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !HEADS.iter().any(|h| line.contains(h)) {
        return Ok(None);
    }
    // 自分で決めた π_1(…)=…・π_x(…)=… がある
    let own = |l: &String| HEADS.iter().any(|h| l.trim_start().strip_prefix(h).is_some_and(|r| kept(r).is_some_and(|(_, len)| call(l.trim_start(), sheet).is_none() && r[len..].contains('='))));
    if sheet.lines.iter().any(own) {
        return Ok(None);
    }
    Ok(replace(line, sheet, notes))
}
