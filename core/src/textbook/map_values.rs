//! 写像を全部動かしたときの、値の組や式の集合。
//!
//! | 書き方 | 直した文 |
//! |---|---|
//! | $\{(f(a),f(b))\mid f:X\to Y\}$（$X=\{a,b\}$） | $\{(p,q)\mid p\in Y,\ q\in Y\}$ |
//! | $\{f(1)+2f(2)\mid f\in Y^X\}$ | $\{p+2q\mid p\in Y,\ q\in Y\}$ |
//! | $\{(f(a),f(b))\mid f:X\to Y,\ f(a)\le f(b)\}$ | 条件の中の値も同じ文字に |
//!
//! 写像は、$X$ の元ごとに $Y$ の元を自由に 1 つずつ選んだもの。使っていない元の値は、どれでもよいので文字を作らない。
//! 写像そのものを並べる $\{f\mid f:X\to Y\}$ は、集合の集合の行が読む

use super::{Read, Sheet};
use crate::generic::body::Scan;
use crate::parser::Tok;
use crate::views::set_of_sets::{bare, braced, matching, name_of, split};

/// 値の代わりに使う文字
const LETTERS: &[&str] = &["p", "q", "r", "s", "u", "v", "m", "n", "h", "k"];

fn squeezed(t: &str) -> String {
    bare(t).chars().filter(|c| !c.is_whitespace()).collect()
}

/// 条件の項 `f:X→Y`・`f∈Y^(X)` の、写像の名前・始域・終域
fn arrow(term: &str) -> Option<(String, String, String)> {
    let t = bare(term);
    if let Some((f, sides)) = t.split_once(':') {
        let (x, y) = sides.split_once('→')?;
        return Some((name_of(f)?, x.trim().into(), y.trim().into()));
    }
    let (f, power) = t.split_once('∈')?;
    let power = bare(power);
    let k = power.rfind("^(")?;
    (matching(&power[k + 1..])? + k + 2 == power.len()).then_some(())?;
    Some((name_of(f)?, power[k + 2..power.len() - 1].trim().into(), power[..k].trim().into()))
}

/// 有限集合の文（名前なら行の右辺）の、並べた元
fn listed(x: &str, sheet: &Sheet) -> Option<Vec<String>> {
    let row = name_of(x).and_then(|n| sheet.lines.iter().filter_map(|l| l.split_once('=')).find(|(l, _)| name_of(l).as_ref() == Some(&n)).map(|r| r.1));
    let inner = braced(bare(row.unwrap_or(x)))?;
    (!inner.trim().is_empty() && !inner.contains('∣')).then(|| split(inner, |c| c == ',').iter().map(|i| squeezed(i)).collect())
}

/// `text` の中の $f(元)$ を文字に替える。使った元は `used` へ
fn replaced(text: &str, f: &str, items: &[String], letters: &[&str], used: &mut Vec<usize>) -> Result<Option<String>, String> {
    let Some(s) = Scan::new(text) else { return Ok(None) };
    let (mut out, mut from, mut k) = (String::new(), 0, 0);
    while k < s.len_tokens() {
        if !matches!(s.tok(k), Some(Tok::Var(v)) if v == f) {
            k += 1;
            continue;
        }
        let Some(end) = s.close(k + 1).filter(|_| s.tok(k + 1) == Some(&Tok::LParen)) else { return Ok(None) };
        let at = squeezed(&s.chars(s.start(k + 2), s.end(end - 1)));
        let Some(j) = items.iter().position(|i| *i == at) else {
            return Err(format!("{f}({at}) の {at} が、写像の始域 {{{}}} の元ではありません", items.join(", ")));
        };
        if !used.contains(&j) {
            used.push(j);
        }
        let n = used.iter().position(|u| *u == j).unwrap_or(0);
        let Some(letter) = letters.get(n) else { return Err(format!("値を並べられるのは、元 {} 個までです", letters.len())) };
        out += &s.chars(from, s.start(k));
        out += &format!(" {letter} ");
        from = s.end(end);
        k = end + 1;
    }
    Ok(Some(out + &s.chars(from, s.len())))
}

/// 集合 `⦃式∣条件⦄` の中身を直す
fn opened(inner: &str, sheet: &Sheet) -> Result<Option<(String, String)>, String> {
    let sides = split(inner, |c| c == '∣');
    let [head, cond] = sides.as_slice() else { return Ok(None) };
    if name_of(head).is_some() {
        return Ok(None);
    }
    let terms = split(cond, |c| matches!(c, '∧' | ','));
    let Some((at, (f, x, y))) = terms.iter().enumerate().find_map(|(k, t)| arrow(t).map(|a| (k, a))) else { return Ok(None) };
    let calls = Scan::new(head).is_some_and(|s| (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Var(v)) if *v == f) && s.tok(k + 1) == Some(&Tok::LParen)));
    let Some(items) = listed(&x, sheet).filter(|_| calls) else { return Ok(None) };
    let busy = Scan::new(head).map(|s| s.names()).unwrap_or_default();
    let taken = |l: &str| busy.iter().any(|b| b == l) || sheet.params.contains_key(l) || sheet.lines.iter().any(|r| r.trim_start().starts_with(l) && r.contains('='));
    let letters: Vec<&str> = LETTERS.iter().copied().filter(|l| !taken(l)).collect();
    let mut used = Vec::new();
    let Some(head) = replaced(head, &f, &items, &letters, &mut used)? else { return Ok(None) };
    let mut rest = Vec::new();
    for (k, t) in terms.iter().enumerate().filter(|(k, _)| *k != at) {
        let _ = k;
        let Some(t) = replaced(t, &f, &items, &letters, &mut used)? else { return Ok(None) };
        rest.push(format!("({})", t.trim()));
    }
    let mut cond: Vec<String> = (0..used.len()).map(|n| format!("({}∈{y})", letters[n])).collect();
    cond.append(&mut rest);
    let said = format!("写像 {f} は、始域の元 {} 個のそれぞれに、終域の元を自由に 1 つずつ選んだもの", items.len());
    Ok(Some((format!("{}∣{}", head.trim(), cond.join("∧")), said)))
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !line.contains('∣') || !(line.contains('→') || line.contains("^(")) {
        return Ok(None);
    }
    let (mut out, mut from) = (String::new(), 0);
    for (k, _) in line.match_indices('⦃') {
        let Some(end) = matching(&line[k..]).filter(|_| k >= from) else { continue };
        let Some((new, said)) = opened(&line[k + '⦃'.len_utf8()..k + end], sheet)? else { continue };
        out += &line[from..k];
        out += &format!("⦃{new}⦄");
        from = k + end + '⦄'.len_utf8();
        notes.push(said);
    }
    Ok((from > 0).then(|| out + &line[from..]))
}
