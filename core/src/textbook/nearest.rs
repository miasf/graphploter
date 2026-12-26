//! 整数の点の上の最小 $\min_{m\in\mathbb Z^n}\lVert p-q-m\rVert_r$（平坦トーラスの距離）を、成分ごとの和に開く。
//!
//! $\lVert v-m\rVert_r$（$1\le r<\infty$）は成分の大きさについて増えるので、最小は、どの成分も一番近い整数を選んだときにちょうど取る。
//! 整数の点を順に試さないので、成分がいくつでも値は厳密のまま。`latex.ts` は `@choicemin(m∈ℤ^(n)) @lpnorm(p-q-m,2)`・
//! `@min(m; m∈ℤ×ℤ) @norm(p-m)` の形で渡す。
//!
//! 開くのは、m が係数 ±1 の 1 つの項で、ほかの項が点の名前だけか、書いた組だけのとき

use super::{Read, Sheet};
use crate::generic::Scan;
use crate::parser::Tok;
use crate::views::set_of_sets::{matching, split};

/// 動かす文字と、成分の数の文
fn moving(args: &str) -> Option<(String, String)> {
    let (name, room) = match args.split_once(';') {
        Some((v, cond)) => {
            let (n, room) = cond.trim().split_once('∈')?;
            (n.trim() == v.trim()).then_some((n, room))?
        }
        None => args.split_once('∈')?,
    };
    let room = room.trim();
    let size = match room.strip_prefix("ℤ^(").and_then(|r| r.strip_suffix(')')) {
        Some(n) => n.to_string(),
        None => {
            let parts: Vec<&str> = room.split('×').map(str::trim).collect();
            (parts.len() > 1 && parts.iter().all(|p| *p == "ℤ")).then(|| parts.len().to_string())?
        }
    };
    let name = name.trim();
    (!name.is_empty() && name.chars().all(char::is_alphanumeric)).then(|| (name.to_string(), size))
}

/// `p-q-m` の m のほかの項（符号つき）。m が係数 ±1 で 1 回だけ出るときだけ
fn others(body: &str, m: &str) -> Option<Vec<(char, String)>> {
    let s = Scan::new(body)?;
    let count = s.len_tokens();
    let mut terms: Vec<(char, String)> = Vec::new();
    let (mut sign, mut from) = ('+', 0);
    for k in 0..=count {
        let cut = k == count || matches!(s.tok(k), Some(Tok::Plus | Tok::Minus)) && s.around(k).is_empty();
        if !cut {
            continue;
        }
        let text = s.chars(from, if k == count { s.len() } else { s.start(k) }).trim().to_string();
        if !text.is_empty() {
            terms.push((sign, text));
        } else if !terms.is_empty() {
            return None;
        }
        if k < count {
            sign = if s.tok(k) == Some(&Tok::Minus) { '-' } else { '+' };
            from = s.end(k);
        }
    }
    let mine = terms.iter().filter(|t| t.1 == m).count();
    terms.retain(|t| t.1 != m);
    (mine == 1 && !terms.is_empty()).then_some(terms)
}

/// 項を足した点の成分の文。名前だけなら番号 `k` の 1 つの文、書いた組だけなら全部の成分の文
enum Parts {
    Numbered(String),
    Listed(Vec<String>),
}

fn parts(terms: &[(char, String)], k: &str) -> Option<Parts> {
    let word = |t: &str| Scan::new(t).is_some_and(|s| s.len_tokens() == 1 && matches!(s.tok(0), Some(Tok::Var(_))));
    if terms.iter().all(|t| word(&t.1)) {
        return Some(Parts::Numbered(terms.iter().map(|(s, t)| format!("{s}{t}_({k})")).collect::<String>().trim_start_matches('+').to_string()));
    }
    let tuples: Vec<Vec<&str>> = terms.iter().map(|(_, t)| t.strip_prefix('(').and_then(|t| t.strip_suffix(')')).map(|t| split(t, |c| c == ','))).collect::<Option<_>>()?;
    let n = tuples[0].len();
    if n < 2 || tuples.iter().any(|t| t.len() != n) {
        return None;
    }
    Some(Parts::Listed((0..n).map(|j| terms.iter().zip(&tuples).map(|((s, _), t)| format!("{s}({})", t[j])).collect::<String>().trim_start_matches('+').to_string()).collect()))
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    for head in ["@choicemin(", "@min("] {
        for (at, _) in line.match_indices(head) {
            let open = at + head.len() - 1;
            let Some(close) = matching(&line[open..]).map(|e| open + e) else { continue };
            let Some((m, size)) = moving(&line[open + 1..close]) else { continue };
            let rest = line[close + 1..].trim_start();
            let from = line.len() - rest.len();
            let Some(word) = ["@lpnorm", "@norm"].into_iter().find(|w| rest.starts_with(&format!("{w}("))) else { continue };
            let inside = from + word.len();
            let Some(end) = matching(&line[inside..]).map(|e| inside + e) else { continue };
            let args = split(&line[inside + 1..end], |c| c == ',');
            let (body, r) = match args.as_slice() {
                [b] if word == "@norm" => (*b, 2.0),
                [b, r] if word == "@lpnorm" => match r.parse::<f64>() {
                    Ok(v) if v >= 1.0 && v.is_finite() => (*b, v),
                    _ => continue,
                },
                _ => continue,
            };
            let Some(terms) = others(body, &m) else { continue };
            let k = super::letter(sheet, line);
            let mut used = Vec::new();
            // 成分と、それに一番近い整数との差
            let far = |u: &str| {
                let gap = format!("abs(({u})-floor(({u})+1/2))");
                if r == 1.0 { gap } else { format!("{gap}^({r})") }
            };
            let sum = match parts(&terms, &k) {
                Some(Parts::Numbered(u)) => format!(" @sum({k},1,{size}) {}", far(&u)),
                Some(Parts::Listed(v)) if super::fills::whole(&size, sheet, &mut used) == Some(v.len() as i64) => v.iter().map(|u| far(u)).collect::<Vec<_>>().join("+"),
                _ => continue,
            };
            let value = match r {
                1.0 => format!("({sum})"),
                2.0 => format!("sqrt({sum})"),
                _ => format!("({sum})^(1/{r})"),
            };
            notes.push(format!("整数の点 {m} は、成分ごとに一番近い整数を選ぶと、ちょうど最小になります"));
            let now = format!("{}{value}{}", &line[..at], &line[end + 1..]);
            super::depends(&now, used);
            return Ok(Some(now));
        }
    }
    Ok(None)
}
