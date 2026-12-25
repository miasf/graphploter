//! 点の同値類（文書 42 の ST7）: 1 つの文字で決めた関係 $x\sim y\iff(x=y\lor x=-y)$ を、2・3 成分の点に使った $[(1,0,0)]=[(-1,0,0)]$。
//!
//! $\mathbb R^n$ の点の上でも同値関係だと、条件の形から言えるとき（[`crate::relation::forms`]）だけ、$[p]=[q]$ を $p\sim q$ に直す。
//! 点どうしの $p\sim q$ は、条件に点を入れた文として `generic/related.rs` が読む。数で同値関係でも、点の上では壊れることがあるので、
//! 言えなければ断る。$q\in[p]$ は定義のまま $p\sim q$ なので、いつも直す

use super::classes::{brackets, tuple, Bracket};
use super::memberships::point_of;
use super::{Read, Sheet};
use crate::parser::Tok;
use crate::relation::forms::{self, Form};
use crate::views::quotient::FINITE;
use crate::views::set_of_sets::{bare, name_of};

/// 1 つの文字で決めた、記号の関係
struct Single {
    sign: String,
    x: String,
    y: String,
    body: String,
}

fn singles(sheet: &Sheet) -> Vec<Single> {
    let mut out: Vec<Single> = Vec::new();
    for l in sheet.lines.iter().filter(|l| l.contains('⇔')) {
        if let Some((sign, l, r, body)) = crate::parser::relation_head(l) {
            if l.len() == 1 && !"≼≺≽≻".contains(sign.as_str()) && !out.iter().any(|s| s.sign == sign) {
                out.push(Single { sign, x: l[0].clone(), y: r[0].clone(), body });
            }
        }
    }
    out
}

/// `x=±y` を `(x=y∨x=-(y))` に
pub(super) fn both_signs(body: &str) -> String {
    let Some(k) = body.find("=±") else { return body.into() };
    let edge = |c: char| "∧∨¬⇒⇔,".contains(c);
    let mut depth = 0i32;
    let from = body[..k].char_indices().rev().find(|(_, c)| {
        depth += i32::from(")]".contains(*c)) - i32::from("([".contains(*c));
        depth < 0 || depth == 0 && edge(*c)
    });
    let from = from.map_or(0, |(j, c)| j + c.len_utf8());
    let rest = &body[k + "=±".len()..];
    depth = 0;
    let len = rest.char_indices().find(|(_, c)| {
        depth += i32::from("([".contains(*c)) - i32::from(")]".contains(*c));
        depth < 0 || depth == 0 && edge(*c)
    });
    let len = len.map_or(rest.len(), |p| p.0);
    let (a, b) = (&body[from..k], rest[..len].trim());
    both_signs(&format!("{}({a}={b}∨{a}=-({b})){}", &body[..from], &rest[len..]))
}

/// 関係の条件の形から言えること
pub(super) fn form(body: &str, x: &str, y: &str) -> Option<Form> {
    forms::of(&crate::parser::parse_formula(&both_signs(body), &[]).ok()?, x, y)
}

/// 点（組・点の名前・∀ で ℝ^n を動く文字と、それらの式）か
fn is_point(text: &str, line: &str, sheet: &Sheet) -> bool {
    if tuple(text).is_some() || text.contains('⟦') {
        return true;
    }
    let Ok(toks) = crate::parser::tokenize(text) else { return false };
    let compact: String = line.split_whitespace().collect();
    toks.iter().any(|t| {
        let Tok::Var(v) = &t.tok else { return false };
        let named = || {
            sheet.lines.iter().any(|l| {
                let Some((h, r)) = l.split_once('=') else { return false };
                name_of(h).as_ref() == Some(v) && (tuple(r.trim()).is_some() || r.trim().starts_with('⟦') || r.trim().starts_with("(⟦"))
            })
        };
        // ∀(u∈ℝ^(3)) の u
        let moving = || ["forall", "exists", "unique"].iter().any(|q| compact.contains(&format!("@{q}({v}∈ℝ^(")) || compact.contains(&format!("@{q}({v}∈S^(")) || compact.split(&format!("@{q}({v}∈")).nth(1).is_some_and(|r| r.split("@").next().is_some_and(|r| r.split(')').next().is_some_and(|r| r.contains('×')))));
        !sheet.params.contains_key(v) && (moving() || named())
    })
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    // 関係の定義の x = ±y は、x = y か x = −y
    if line.contains("=±") && crate::parser::relation_head(line).is_some() {
        return Ok(Some(both_signs(line)));
    }
    if !line.contains(['[', '@']) || !line.contains(['=', '≠', '∈', '∉']) || crate::parser::relation_head(line).is_some() {
        return Ok(None);
    }
    let known = singles(sheet);
    if known.is_empty() {
        return Ok(None);
    }
    let all = brackets(line);
    if !all.iter().any(|b| is_point(&point_of(b).0, line, sheet)) {
        return Ok(None);
    }
    // 点の組で決めた関係 (a,b)∼(c,d) があれば、そちらの類
    let width = |n: usize| sheet.lines.iter().filter(|l| l.contains('⇔')).filter_map(|l| crate::parser::relation_head(l)).any(|h| h.1.len() == n);
    let which = |b: &[&Bracket]| -> Result<Option<&Single>, String> {
        let own: Vec<String> = b.iter().filter_map(|b| point_of(b).1).collect();
        if let Some(first) = own.first() {
            return Ok(known.iter().find(|s| own.iter().all(|o| o == first) && s.sign == *first));
        }
        if width(2) {
            return Ok(None);
        }
        match known.as_slice() {
            [one] => Ok(Some(one)),
            many => Err(format!("関係が 2 つ以上定義してあるので、どれの同値類か決められません（{0}）。[…]_{{{1}}} のように、下付きで書いてください", many.iter().map(|s| crate::relation::sign_text(&s.sign)).collect::<Vec<_>>().join("・"), crate::relation::sign_text(&many[0].sign))),
        }
    };
    let mut out = String::new();
    let mut from = 0;
    let mut told: Option<&Single> = None;
    for (k, b) in all.iter().enumerate() {
        let (p, _) = point_of(b);
        // [p] = [q]・[p] ∩ [q] = ∅
        if let Some(c) = all.get(k + 1) {
            let (q, between) = (point_of(c).0, line[b.to..c.from].trim());
            let after = line[c.to..].trim_start();
            let apart = (between == "∩").then(|| ["=∅", "≠∅"].into_iter().find(|t| after.starts_with(t))).flatten();
            if (matches!(between, "=" | "≠") || apart.is_some()) && is_point(&p, line, sheet) && is_point(&q, line, sheet) {
                let Some(r) = which(&[b, c])? else { continue };
                let sign = crate::relation::sign_text(&r.sign);
                match form(&r.body, &r.x, &r.y) {
                    Some(f) if f.holds => {
                        if notes.is_empty() {
                            notes.push(format!("{}[ ] は、関係 {sign} の同値類と読みました。{}", super::OWN, f.why));
                        }
                    }
                    Some(_) => return Err(format!("{sign} は点の上の同値関係ではないので、[ ] は類になりません。{{r ∣ p {sign} r}} のように、集合として書いてください")),
                    None => return Err(format!("{sign} が点（ℝⁿ）の上でも同値関係かを、条件の形から確かめられません。[p] = [q] の代わりに p {sign} q と書けば、関係があるかを答えます")),
                }
                // 鎖 [a]=[b]=[c] の 2 つ目からは、∧ でつなぐ
                let chained = from > b.from;
                let not = between == "≠" || apart == Some("=∅");
                let holds = if not { format!("(¬(({p}){}({q})))", r.sign) } else { format!("({p}){}({q})", r.sign) };
                let end = c.to + apart.map_or(0, |t| line[c.to..].len() - after.len() + t.len());
                if chained {
                    out.push_str(&format!("∧{holds}"));
                } else {
                    out.push_str(&line[from..b.from]);
                    // 行の全部が関係 1 つなら、括弧を付けない
                    let alone = line[..b.from].trim().is_empty() && line[end..].trim().is_empty();
                    out.push_str(&if alone || not { holds } else { format!("({holds})") });
                }
                from = end;
                told = Some(r);
                continue;
            }
        }
        // q ∈ [p]: 左が点の項
        let before = line[..b.from].trim_end();
        let Some((sign, before)) = ['∈', '∉'].into_iter().find_map(|s| before.strip_suffix(s).map(|b| (s, b))) else { continue };
        let start = super::pair_classes::left_term(before);
        let q = before[start..].trim();
        if b.from < from || start < from || q.is_empty() || line[b.to..].trim_start().starts_with(['∪', '∩', '∖']) || !is_point(&p, line, sheet) || !is_point(q, line, sheet) || line[b.to..].contains(FINITE) {
            continue;
        }
        let Some(r) = which(&[b])? else { continue };
        out.push_str(&line[from..start]);
        out.push_str(&if sign == '∉' { format!("(¬(({p}){}({q})))", r.sign) } else { format!("({p}){}({q})", r.sign) });
        from = b.to;
        told = Some(r);
        if notes.is_empty() {
            notes.push(format!("{}[p] は、p {} r となる点 r の集合です", super::OWN, crate::relation::sign_text(&r.sign)));
        }
    }
    let Some(r) = told else { return Ok(None) };
    out.push_str(&line[from..]);
    super::depends(&out, vec![bare(&r.sign).to_string()]);
    Ok(Some(out))
}
