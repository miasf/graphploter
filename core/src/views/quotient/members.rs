//! 商の元としての同値類 `@class(p,∼)∈{quotient}(X,∼)`（文書 42 の ST7。文は `textbook/memberships.rs` が作る）。
//!
//! 定義 $X/{\sim}=\{[b]\mid b\in X\}$ のとおり、$\sim$ が $X$ の上の同値関係なら、$[p]\in X/{\sim}$ は $p\in X$ と同じ（$p\in X$ なら $[p]$ は類の 1 つ。
//! $p\notin X$ なら、$X$ の元の類 $[b]$ はどれも $b$ を含むが $p$ を含まない）。同値関係と確かめられないときは、理由を言って断る

use super::super::set_of_sets::{matching, split};
use super::super::{Row, Shaped};
use super::finite::{self, FINITE};
use crate::parser::Formula;
use crate::relation::class::{relation_of, settled};
use crate::scene::Scene;

const HEAD: &str = "@class(";

/// 所属 1 つ
struct Member<'a> {
    from: usize,
    to: usize,
    point: &'a str,
    not: bool,
    set: &'a str,
    rel: &'a str,
}

fn members(text: &str) -> Vec<Member<'_>> {
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(from) = text[at..].find(HEAD).map(|k| k + at) {
        at = from + HEAD.len();
        let one = || {
            let end = at - 1 + matching(&text[at - 1..])?;
            let (point, rel) = text[at..end].rsplit_once(',')?;
            let rest = text[end + 1..].trim_start();
            let sign = rest.chars().next().filter(|c| "∈∉".contains(*c))?;
            let body = rest[sign.len_utf8()..].trim_start().strip_prefix(FINITE)?;
            let open = text.len() - body.len() - 1;
            let close = open + matching(&text[open..])?;
            let inner = &text[open + 1..close];
            let last = split(inner, |c| c == ',').last()?.len();
            let set = inner[..inner.trim_end().len() - last].trim_end().strip_suffix(',')?;
            Some(Member { from, to: close + 1, point: point.trim(), not: sign == '∉', set: set.trim(), rel: rel.trim() })
        };
        if let Some(m) = one() {
            at = m.to;
            out.push(m);
        }
    }
    out
}

/// ∼ が X の上の同値関係か確かめる
fn verified(row: &Row, m: &Member) -> Result<(), String> {
    if let Some(done) = finite::verified(m.set, m.rel) {
        return done;
    }
    let r = relation_of(m.rel)?;
    crate::expand::note_used(m.rel);
    // 台の中だけの同値関係か（$x+y$ が偶数、は整数の上で同値関係）
    let within = finite::parse(m.set).ok().filter(|_| r.left.vars.len() == 1 && r.left.set.is_none() && r.right.set.is_none());
    let r = match within {
        Some(s) => crate::relation::Relation { left: crate::relation::Side { set: Some(s.clone()), ..r.left.clone() }, right: crate::relation::Side { set: Some(s), ..r.right.clone() }, ..r },
        None => r,
    };
    match super::classes::equivalence(&r, row.params) {
        Some(true) => Ok(()),
        Some(false) => Err(format!("{} は同値関係でないので、類に分けた商 {}/{} が決まりません", crate::relation::sign_text(m.rel), super::pretty(m.set), crate::relation::sign_text(m.rel))),
        None => Err(format!("{0} が {1} の上の同値関係だと確かめられないので、[ ] が {1}/{0} の元かを決められません", crate::relation::sign_text(m.rel), super::pretty(m.set))),
    }
}

pub(crate) fn row(row: &Row) -> Result<Shaped, String> {
    if let Some(s) = super::gluing(row) {
        return s;
    }
    if row.source.contains("]_(") {
        if let Some(t) = super::compared(row)? {
            return Ok(Shaped::Rewrite(t));
        }
    }
    if !row.source.contains(HEAD) || !row.source.contains(FINITE) {
        return Ok(Shaped::No);
    }
    let all = members(row.source);
    if all.is_empty() {
        return Ok(Shaped::No);
    }
    super::super::note_sliders(row.source, row.params);
    let mut out = String::new();
    let mut from = 0;
    for m in &all {
        verified(row, m)?;
        let whole = row.source[..m.from].trim().is_empty() && row.source[m.to..].trim().is_empty();
        let held = || match crate::parser::parse_formula(&format!("({})∈({})", m.point, m.set), &crate::expand::names()).ok()? {
            f @ Formula::In(..) => settled(&f, row.params),
            _ => None,
        };
        if let Some(held) = whole.then(held).flatten() {
            let (p, set, sign) = (super::pretty(m.point), super::pretty(m.set), crate::relation::sign_text(m.rel));
            let why = if held { format!("{p} は {set} の元なので、[{p}] は {set}/{sign} の類の 1 つです") } else { format!("{p} は {set} の元でないので、[{p}] は {set}/{sign} の元ではありません") };
            let verdict = if held != m.not { "成り立つ（真）" } else { "成り立たない（偽）" };
            return Ok(Shaped::Scene(Scene::new(format!("{verdict}: {why}"))));
        }
        out.push_str(&row.source[from..m.from]);
        out.push_str(&format!("(({}){}({}))", m.point, if m.not { '∉' } else { '∈' }, m.set));
        from = m.to;
    }
    out.push_str(&row.source[from..]);
    Ok(Shaped::Rewrite(out))
}
