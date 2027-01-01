//! 対称・反対称の条件 $a_{ij}=a_{ji}$・$a_{ij}=-a_{ji}$ の行の下の、成分の和の等式
//! $\sum_{i=1}^n\sum_{j=1}^na_{ij}=2\sum_{1\le i<j\le n}a_{ij}+\sum_{i=1}^na_{ii}$。
//!
//! 前は条件の行を見ずに、対称でない成分の反例を出して「偽」と答えていた。
//! 対称な成分は、どれも $a_{ij}=b_{ij}+b_{ji}$（$b$ は何でもよい）と書けるので、これを入れた等式が、どの $b$ でも成り立つかと同じ

use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::views::set_of_sets::matching;

fn tight(t: &str) -> String {
    t.chars().filter(|c| !c.is_whitespace()).collect()
}

/// 行 `a_(ij)=a_(ji)` の、名前と符号
fn condition(l: &str) -> Option<(String, bool)> {
    let t = tight(l);
    let (a, b) = t.split_once('=')?;
    let (minus, b) = b.strip_prefix('-').map_or((false, b), |r| (true, r));
    let part = |s: &str| -> Option<(String, char, char)> {
        let (n, i) = s.split_once("_(")?;
        let i: Vec<char> = i.strip_suffix(')')?.chars().filter(|c| *c != ',').collect();
        let [i, j] = i.as_slice() else { return None };
        (n.chars().count() == 1 && i != j && i.is_ascii_lowercase() && j.is_ascii_lowercase()).then(|| (n.to_string(), *i, *j))
    };
    let ((m, i, j), (n, k, l)) = (part(a)?, part(b)?);
    (m == n && i == l && j == k).then_some((n, minus))
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let t = line.trim();
    if !t.contains("@sum") || !t.contains('=') {
        return Ok(None);
    }
    let Some((name, minus)) = sheet.others.iter().filter(|l| l.trim() != t).find_map(|l| condition(l)) else { return Ok(None) };
    Ok(told(t, &name, minus, sheet, notes))
}

fn told(t: &str, name: &str, minus: bool, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    if sheet.params.contains_key(name) || crate::expand::is_defined(name) {
        return None;
    }
    let fresh = ["b", "c", "s", "r"].into_iter().find(|f| *f != name && !t.contains(&format!("{f}_(")) && !crate::derivatives::taken(sheet, f))?;
    let head = format!("{name}_(");
    let (mut out, mut rest, mut hit) = (String::new(), t, false);
    while let Some(k) = rest.find(&head) {
        let whole = !rest[..k].ends_with(|c: char| c.is_alphanumeric() || c == '_' || c == '{');
        let open = k + head.len() - 1;
        let end = open + matching(&rest[open..])?;
        let inner = tight(&rest[open + 1..end]);
        let parts: Vec<String> = if inner.contains(',') {
            inner.split(',').map(String::from).collect()
        } else {
            inner.chars().map(String::from).collect()
        };
        out += &rest[..k];
        if let ([i, j], true) = (parts.as_slice(), whole) {
            // 1 つの番号の積 i·j と読まれないように、いつも組で
            let comma = ",";
            out += &format!("({fresh}_({i}{comma}{j}){}{fresh}_({j}{comma}{i}))", if minus { "-" } else { "+" });
            hit = true;
        } else if whole {
            return None;
        } else {
            out += &rest[k..=end];
        }
        rest = &rest[end + 1..];
    }
    hit.then_some(())?;
    out += rest;
    let kind = crate::expand::isolated(|| crate::views::look(&out, sheet.params, &crate::equation::Space::standard(), [-10.0, 10.0, -10.0, 10.0, -10.0, 10.0], true, "").map(|l| l.kind)).ok()?;
    let word = if minus { "反対称" } else { "対称" };
    notes.push(format!("上の行から、{name} の成分は{word}です"));
    let kind = if kind.contains("（真）") {
        format!("成り立つ（真）。{word}などの {name}ᵢⱼ でも（{name}ᵢⱼ = {fresh}ᵢⱼ {} {fresh}ⱼᵢ と書いて、どの {fresh} でも成り立つことを確かめました）", if minus { "−" } else { "+" })
    } else if let Some((_, why)) = kind.split_once("（偽）。反例: ") {
        format!("成り立たない（偽）。反例: {name}ᵢⱼ = {fresh}ᵢⱼ {} {fresh}ⱼᵢ、{why}", if minus { "−" } else { "+" })
    } else {
        "真か偽か、この方法では決められません".into()
    };
    Some(answer(Answer { kind, latex: String::new() }))
}
