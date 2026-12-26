//! 格子の元を条件で選んだ集合 $\{z\in G\mid\lvert z\rvert\le2\}$（$G=\mathbb Z[i]$・$\mathbb Z+\omega\mathbb Z$ と、ほかの行で決めたもの。その場に書いた格子も）。
//!
//! $G=\{mg_1+ng_2+c\mid m,n\in\mathbb Z\}$ なので、$z$ に $mg_1+ng_2+c$ を入れて、整数の番号 $m,n$ で書いた集合
//! $\{mg_1+ng_2+c\mid m,n\in\mathbb Z,\ \lvert mg_1+ng_2+c\rvert\le2\}$ にする。後は、並べて書いた集合と同じ道（有限なら点を全部、個数も）が読む

use super::{depends, Read, Sheet};
use crate::generic::body::Scan;
use crate::parser::Tok;
use crate::views::numbers::plane_lattice;

/// 名前 `g` の定義の右辺
fn right<'a>(sheet: &'a Sheet, g: &str) -> Option<&'a str> {
    sheet.lines.iter().find_map(|l| {
        let (left, right) = l.split_once('=')?;
        (crate::expand::set_def_name(left) == g).then(|| right.trim())
    })
}

pub(super) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    if !line.contains('⦃') || !line.contains('∈') || !sheet.lines.iter().any(|l| l.contains('ℤ')) {
        return Ok(None);
    }
    let mut now: Option<String> = None;
    let mut used = Vec::new();
    // 1 回に 1 つずつ書き直す
    for _ in 0..16 {
        match one(now.as_deref().unwrap_or(line), sheet, &mut used) {
            Some(t) => now = Some(t),
            None => break,
        }
    }
    if let Some(t) = &now {
        depends(t, used);
    }
    Ok(now)
}

/// 書き直せる集合の、初めの 1 つを直した文
fn one(text: &str, sheet: &Sheet, used: &mut Vec<String>) -> Option<String> {
    let s = Scan::new(text)?;
    for open in (0..s.len_tokens()).filter(|&k| s.tok(k) == Some(&Tok::Sym('⦃'))) {
        let (Some(Tok::Var(z)), Some(Tok::Sym('∣')), Some(close)) = (s.tok(open + 1), s.tok(open + 2), s.close(open)) else { continue };
        let inside = open + 3..close;
        // 中の集合・∃ が同じ文字を使い直していたら、読まない。「かつ」だけの条件のときだけ
        let plain = inside.clone().all(|k| !matches!(s.tok(k), Some(Tok::Sym('⦃' | '∨' | '¬' | '⇒' | '⇐' | '⇔' | '⊕')) | Some(Tok::Op(_))));
        if !plain {
            continue;
        }
        let member = inside.clone().find_map(|k| {
            if s.tok(k) != Some(&Tok::Var(z.clone())) || s.tok(k + 1) != Some(&Tok::Sym('∈')) {
                return None;
            }
            // 所属の右辺: 同じ深さの ∧・カンマか、囲みの閉じる所まで
            let level = s.around(k);
            let end = (k + 2..close).find(|&j| s.around(j).len() < level.len() || s.around(j) == level && matches!(s.tok(j), Some(Tok::Sym('∧') | Tok::Comma | Tok::RParen | Tok::Rel(_)))).unwrap_or(close);
            let set = s.chars(s.start(k + 2), s.start(end)).trim().to_string();
            let name = match (s.tok(k + 2), end) {
                (Some(Tok::Var(g)), e) if e == k + 3 => Some(g.clone()),
                _ => None,
            };
            let body = match &name {
                Some(g) => right(sheet, g)?.to_string(),
                None => set,
            };
            let [a, b, c] = plane_lattice(&body, sheet.params)?;
            Some((k, end, name, body, [a, b, c]))
        });
        let Some((k, end, name, body, [a, b, c])) = member else { continue };
        // 条件が所属だけなら、格子そのもの（格子の行の道が、点の間隔に合わせて描く）
        if !inside.clone().any(|j| !(k..end).contains(&j) && s.tok(j) == Some(&Tok::Var(z.clone()))) {
            continue;
        }
        let busy = |v: &str| s.names().iter().any(|n| n == v) || sheet.params.contains_key(v) || sheet.lines.iter().any(|l| l.split_once('=').is_some_and(|p| p.0.trim() == v));
        let mut letters = ["m", "n", "p", "q", "j", "l", "h", "s", "r", "c", "d"].into_iter().filter(|v| !busy(v));
        let (m, n) = (letters.next()?, letters.next()?);
        let part = |j: usize| {
            let term = |t: &str, v: &str| (t != "0").then(|| if t == "1" { v.to_string() } else { format!("{v}*({t})") });
            let all: Vec<String> = [term(&a[j], m), term(&b[j], n), (c[j] != "0").then(|| format!("({})", c[j]))].into_iter().flatten().collect();
            all.join("+")
        };
        let (re, im) = (part(0), part(1));
        let value = match (re.is_empty(), im.is_empty()) {
            (_, true) => re,
            (true, false) => format!("({im})*i"),
            (false, false) => format!("{re}+({im})*i"),
        };
        // 名前と、格子の式の中の文字（ω のスライダーなど）
        used.extend(name);
        used.extend(Scan::new(&body).map(|b| b.names()).unwrap_or_default());
        let mut out = s.chars(0, s.start(open + 1));
        out.push_str(&format!("{value}∣({m}∈ℤ)∧({n}∈ℤ)∧"));
        // 残りの条件。所属の所は、いつも成り立つ m ∈ ℤ に
        let mut rest = String::new();
        let mut from = s.start(open + 3);
        let outer = s.around(open + 1).len();
        for j in inside.clone().filter(|j| !(k + 1..end).contains(j)) {
            let comma = s.tok(j) == Some(&Tok::Comma) && s.around(j).len() == outer;
            if j != k && !comma && s.tok(j) != Some(&Tok::Var(z.clone())) {
                continue;
            }
            rest.push_str(&s.chars(from, s.start(j)));
            if j == k {
                rest.push_str(&format!("{m}∈ℤ"));
                from = s.start(end);
            } else if comma {
                // カンマで並べた条件は「かつ」
                rest.push('∧');
                from = s.end(j);
            } else {
                rest.push_str(&format!("({value})"));
                from = s.end(j);
            }
        }
        rest.push_str(&s.chars(from, s.start(close)));
        out.push_str(&rest);
        out.push_str(&s.from(close));
        return Some(out);
    }
    None
}
