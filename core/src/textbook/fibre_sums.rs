//! 逆像を、和・積の番号と、個数の関数の定義の中で書いた行:
//!
//! | 書き方 | 直した文 |
//! |---|---|
//! | $\sum_{x\in g^{-1}(\{3\})}w(x)$・$\sum_{(x,y)\in F^{-1}(\{(3,4)\})}\frac1{\lvert\det DF(x,y)\rvert}$ | 番号の集合を $\{x\mid g(x)=3\}$ に |
//! | $n(y)=\lvert g^{-1}(\{y\})\rvert$ | $n(y)=\lvert\{x\mid g(x)=y\}\rvert$（引数を入れた所で数える） |
//! | $\lvert S\circ R\rvert$（S・R は関係の行） | $\lvert\{(x,y)\mid(x,y)\in S\circ R\}\rvert$ |
//! | $X\sim U(\{1,2,3\})$・$X\sim U(A)$ | 計算エンジンの `X∼U⦃1,2,3⦄` |
//! | $g:X\to\mathbb R,\ x\mapsto x^2-1$ と $g^{-1}(\{3\})$ | $\{x\mid x\in X,\ x^2-1=3\}$（矢印で決めた写像の逆像は、定義域の中だけ） |
//!
//! 定義域を宣言した写像（$g:X\to Y$）の逆像は、X の中だけ。実数の番号の和は `discrete/real_index.rs`

use super::{Read, Sheet};
use crate::functions::Func;
use crate::generic::body::written;
use crate::generic::Scan;
use crate::parser::Tok;
use crate::views::mappings;
use crate::views::set_of_sets::{bare, braced, outside, split};

/// 写像 1 つ: 引数の文字と、その点での値の文を作る式
struct Map {
    args: Vec<String>,
    /// 引数の文字で書いた値の文（`g(x)`・`x^(2)-1`）
    value: String,
    /// 定義域の文（ℝ の全体なら None）
    domain: Option<String>,
    /// 矢印で決めた写像か
    arrow: bool,
}

/// 名前 `name` の写像
fn map_of(name: &str, sheet: &Sheet) -> Option<Map> {
    let lines = || sheet.lines.iter().map(String::as_str);
    if let Some((from, letter, rule)) = lines().find_map(|l| mappings::arrow_rule(l, name)) {
        return Some(Map { args: vec![letter], value: rule, domain: (from != "ℝ").then_some(from), arrow: true });
    }
    let (args, _) = sheet.functions().get(name)?;
    let value = format!("{}({})", written(name), args.iter().map(|a| written(a)).collect::<Vec<_>>().join(","));
    Some(Map { args: args.clone(), value, domain: mappings::domain(name, lines()), arrow: false })
}

/// 文の名前を替えた文（字句ごと）
fn renamed(text: &str, put: &[(String, String)]) -> Option<String> {
    let s = Scan::new(text)?;
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(n)) = s.tok(k) else { continue };
        let Some((_, to)) = put.iter().find(|p| p.0 == *n) else { continue };
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&written(to));
        from = s.end(k);
    }
    Some(out + &s.chars(from, s.len()))
}

/// 逆像の集合の文。`target` は括弧の中（集合の文）
fn fibre(map: &Map, target: &str, sheet: &Sheet) -> Option<String> {
    let target = bare(target.trim());
    // 相手の文字とぶつかる引数は、ほかの文字に
    let busy: Vec<String> = Scan::new(target)?.names();
    let mut put: Vec<(String, String)> = Vec::new();
    for a in &map.args {
        let fine = |n: &str| !busy.iter().any(|b| b == n) && !put.iter().any(|p| p.1 == n) && (n == a || !map.args.iter().any(|b| b == n) && !sheet.params.contains_key(n) && !sheet.functions().contains_key(n));
        let own = std::iter::once(a.as_str()).chain(["t", "s", "u", "v", "p", "q", "a", "b"]).find(|n| fine(n))?.to_string();
        put.push((a.clone(), own));
    }
    let value = renamed(&map.value, &put)?;
    let names: Vec<String> = put.iter().map(|p| written(&p.1)).collect();
    let point = if names.len() == 1 { names[0].clone() } else { format!("({})", names.join(",")) };
    let single = braced(target).filter(|i| !i.trim().is_empty() && outside(i, |c| c == '∣').is_empty()).filter(|i| split(i, |c| c == ',').len() == 1);
    let cond = match single {
        Some(e) if map.args.len() == 1 || e.trim_start().starts_with('(') => format!("{value}=({})", bare(e.trim())),
        _ => format!("{value}∈{target}"),
    };
    Some(match &map.domain {
        Some(d) => format!("⦃{point}∣({point}∈{d})∧({cond})⦄"),
        None => format!("⦃{point}∣{cond}⦄"),
    })
}

/// 字句 `k` の逆像 `g^(-1)(S)`・`g^(-1)[S]` の、括弧の始まりと終わり
fn inverse_at(s: &Scan, k: usize) -> Option<(usize, usize)> {
    let one = matches!(s.tok(k + 4), Some(Tok::Num(n)) if *n == 1.0);
    let head = s.tok(k + 1) == Some(&Tok::Caret) && s.tok(k + 2) == Some(&Tok::LParen) && s.tok(k + 3) == Some(&Tok::Minus) && one && s.tok(k + 5) == Some(&Tok::RParen);
    (head && matches!(s.tok(k + 6), Some(Tok::LParen | Tok::LBracket))).then_some(())?;
    Some((k + 6, s.close(k + 6)?))
}

/// 集合と分かる文か（`⦃…⦄` か、`[1,4)` のように区間としか読めないもの）
fn set_like(text: &str) -> bool {
    let t = bare(text.trim());
    braced(t).is_some() || t.starts_with('[') && t.contains(',') && t.ends_with([')', ']'])
}

/// 有限集合の上の一様分布 $X\sim U(\{-3,\dots,3\})$・$X\sim U(A)$（A は並べた集合の行）を、計算エンジンの `U⦃…⦄` に
fn even_draw(line: &str, sheet: &Sheet) -> Option<String> {
    let (left, right) = line.split_once('∼')?;
    let inner = right.trim().strip_prefix('U')?.trim_start();
    let inner = inner.strip_prefix('(')?.strip_suffix(')')?.trim();
    let listed = |t: &str| braced(bare(t)).filter(|i| !i.trim().is_empty() && outside(i, |c| c == '∣').is_empty()).map(String::from);
    if let Some(items) = listed(inner) {
        return Some(format!("{left}∼U⦃{items}⦄"));
    }
    let name = crate::views::set_of_sets::name_of(inner)?;
    if sheet.params.contains_key(&name) {
        return None;
    }
    let row = sheet.lines.iter().filter_map(|l| l.split_once('=')).find(|(l, _)| crate::views::set_of_sets::name_of(l).as_deref() == Some(name.as_str()))?.1;
    let items = listed(row)?;
    let new = format!("{left}∼U⦃{items}⦄");
    super::carry(line, &new);
    super::depends(&new, vec![name]);
    Some(new)
}

/// 関係の合成の組の個数 $\lvert S\circ R\rvert$・$\#(S\circ R)$（S・R は集合の行）: 絶対値の中を、点の集合の形に
fn composed_count(line: &str, sheet: &Sheet) -> Option<String> {
    let s = Scan::new(line)?;
    let relation = |n: &str| {
        sheet.lines.iter().filter_map(|l| l.split_once('=')).any(|(l, r)| crate::views::set_of_sets::name_of(l).as_deref() == Some(n) && (braced(bare(r)).is_some() || r.contains('∘')))
    };
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let counted = matches!(s.tok(k), Some(Tok::Func(Func::Abs))) || matches!(s.tok(k), Some(Tok::Var(n)) if n == "count");
        if !counted || s.tok(k + 1) != Some(&Tok::LParen) || s.start(k) < from {
            continue;
        }
        let end = s.close(k + 1)?;
        let inner = (k + 2..end).map(|j| s.tok(j)).collect::<Option<Vec<_>>>()?;
        let names = inner.iter().step_by(2).all(|t| matches!(t, Tok::Var(n) if relation(n)));
        if inner.len() < 3 || inner.len() % 2 == 0 || !names || !inner.iter().skip(1).step_by(2).all(|t| **t == Tok::Compose) {
            continue;
        }
        out.push_str(&s.chars(from, s.end(k + 1)));
        out.push_str(&format!("⦃(x,y)∣(x,y)∈{}⦄", s.chars(s.start(k + 2), s.end(end - 1)).trim()));
        from = s.start(end);
    }
    (from > 0).then(|| out + &s.chars(from, s.len()))
}

pub(super) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    if line.contains('∘') && (line.contains("abs") || line.contains("count")) {
        return Ok(composed_count(line, sheet).inspect(|new| super::carry(line, new)));
    }
    if line.contains('∼') {
        return Ok(even_draw(line, sheet));
    }
    if !line.contains("^(-1)") && !line.contains("^( -1)") {
        return Ok(None);
    }
    let Some(s) = Scan::new(line) else { return Ok(None) };
    // 引数のある定義の行か（その中の個数は、引数を入れてから数える）
    let defines = crate::parser::definition_head(line).is_some_and(|h| !h.1.is_empty());
    let (mut out, mut from, mut used) = (String::new(), 0, Vec::new());
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(name)) = s.tok(k) else { continue };
        if s.start(k) < from {
            continue;
        }
        let Some((open, end)) = inverse_at(&s, k) else { continue };
        let inside = s.chars(s.end(open), s.start(end));
        let Some(map) = map_of(name, sheet).filter(|_| set_like(&inside)) else { continue };
        let around = s.around(k);
        let before = |j: usize| j.checked_sub(1).and_then(|j| s.tok(j));
        let summed = before(k) == Some(&Tok::Sym('∈')) && around.first().is_some_and(|o| matches!(before(*o), Some(Tok::Op(o)) if o == "sumset" || o == "prodset"));
        let counted = defines && around.first().is_some_and(|o| matches!(before(*o), Some(Tok::Func(Func::Abs))) || matches!(before(*o), Some(Tok::Var(n)) if n == "count"));
        if !(summed || counted || map.arrow && s.tok(open) == Some(&Tok::LParen)) {
            continue;
        }
        let Some(set) = fibre(&map, &inside, sheet) else { continue };
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&set);
        from = s.end(end);
        used.push(name.clone());
    }
    if used.is_empty() {
        return Ok(None);
    }
    out.push_str(&s.chars(from, s.len()));
    super::carry(line, &out);
    super::depends(&out, used);
    Ok(Some(out))
}
