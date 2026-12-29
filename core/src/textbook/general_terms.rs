//! 定数係数の線形の漸化式で決まる数列の、∞ までの和 $\sum_{n=0}^\infty(a_n-6)$ と、極限の等式・不等式
//! $\lim_{n\to\infty}\frac{a_{n+1}}{a_n}=\frac{1+\sqrt5}2$ を、一般項を入れた式に直す。
//!
//! 一般項は厳密値の道（[`crate::exact::recurrence`]）が出したもの（漸化式から計算した 30 項と照らし合わせてある）。項を 1 つずつ足す・
//! 近づき方を見る数値の道では、近いことは分かっても、等しいことは言えない。極限だけの行は、今までどおり

use super::{Read, Sheet};
use crate::views::{matching, unwritten};

/// 一般項を求めるのに使う仕事の量
const WORK: u64 = 1_000_000;

/// 動く文字: `@sum(n,0,∞)` か、等式・不等式の側の `@lim(n,∞)`
fn moving(line: &str, c: &[char]) -> Vec<String> {
    let mut out = Vec::new();
    for head in ["@sum(", "@lim("] {
        let h: Vec<char> = head.chars().collect();
        for k in 0..c.len() {
            if !c[k..].starts_with(&h) {
                continue;
            }
            let Some(end) = matching(c, k + h.len() - 1) else { continue };
            let inner: String = c[k + h.len()..end].iter().collect();
            let args: Vec<&str> = inner.split(',').map(str::trim).collect();
            if !matches!(args.last(), Some(&("∞" | "+∞"))) || args.len() != if head == "@sum(" { 3 } else { 2 } {
                continue;
            }
            // 極限は、比べる相手があるときだけ
            let compared = || {
                let mut depth = 0;
                line.chars().any(|c| {
                    depth += i32::from("([⟦⦃".contains(c)) - i32::from(")]⟧⦄".contains(c));
                    depth == 0 && matches!(c, '=' | '<' | '>' | '≤' | '≥' | '≠')
                })
            };
            if head == "@sum(" || compared() {
                out.push(args[0].to_string());
            }
        }
    }
    out
}

/// 文の中の番号の文字 `var` を `(at)` に
fn put(text: &str, var: &str, at: &str) -> Option<String> {
    let all: Vec<char> = text.chars().collect();
    let (mut out, mut from) = (String::from("("), 0);
    for t in crate::parser::tokenize(text).ok()? {
        if matches!(&t.tok, crate::parser::Tok::Var(v) if v == var) {
            out.extend(&all[from..t.pos]);
            out += &format!("({at})");
            from = t.pos + var.chars().count();
        }
    }
    out.extend(&all[from..]);
    out.push(')');
    Some(out)
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !line.contains('∞') || !line.contains("_(") || !(line.contains("@sum(") || line.contains("@lim(")) {
        return Ok(None);
    }
    let c: Vec<char> = line.chars().collect();
    let letters = moving(line, &c);
    if letters.is_empty() {
        return Ok(None);
    }
    let mut known: Vec<(String, Option<(String, String)>)> = Vec::new();
    let mut term = |name: &str| -> Option<(String, String)> {
        if let Some(k) = known.iter().find(|k| k.0 == name) {
            return k.1.clone();
        }
        let rules: Vec<&String> = sheet.lines.iter().filter(|l| l.as_str() != line && l.starts_with(&format!("{name}_(")) && l.contains('=')).collect();
        let found = match rules.as_slice() {
            // 番号の文字と、一般項の文
            [rule] => crate::expand::isolated(|| crate::exact::recurrence::report(rule, sheet.params, WORK)).filter(|r| !r.engine.is_empty() && matches!(r.outcome, crate::exact::Outcome::Found(_))).and_then(|r| {
                let var = rule.split_once("_(")?.1.chars().take_while(|c| c.is_alphabetic()).collect::<String>();
                Some((var, r.engine))
            }),
            _ => None,
        };
        known.push((name.to_string(), found.clone()));
        found
    };
    let (mut out, mut k, mut used) = (String::new(), 0, Vec::new());
    while k < c.len() {
        let hit = (|| {
            if !c[k].is_ascii_alphabetic() || !c[k + 1..].starts_with(&['_', '(']) || k > 0 && (c[k - 1].is_ascii_lowercase() && k > 1 && c[k - 2].is_ascii_lowercase() || matches!(c[k - 1], '@' | '_' | '{')) {
                return None;
            }
            let end = matching(&c, k + 2)?;
            let at: String = c[k + 3..end].iter().collect();
            if !letters.iter().any(|l| crate::textbook::index_rows::has_letter(&at, l)) {
                return None;
            }
            let name = c[k].to_string();
            let (var, formula) = term(&name)?;
            Some((put(&formula, &var, &at)?, end + 1, name))
        })();
        match hit {
            Some((new, next, name)) => {
                out.push_str(&new);
                k = next;
                if !used.contains(&name) {
                    used.push(name);
                }
            }
            None => {
                out.push(c[k]);
                k += 1;
            }
        }
    }
    if used.is_empty() {
        return Ok(None);
    }
    notes.push(format!("{} の一般項（漸化式から求めた式）を入れて計算しました", used.join(", ")));
    // 初めの項のスライダーが変われば、計算し直す
    let sliders = sheet.params.keys().filter(|p| crate::expand::split_subscript(p).is_some_and(|(h, _)| used.iter().any(|u| unwritten(u) == h))).cloned();
    let names = sliders.chain(used.clone()).collect();
    super::depends(&out, names);
    Ok(Some(out))
}
