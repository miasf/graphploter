//! 番号を動く上限・下限・最大・最小の等式 $\sup_{n\in\mathbb N}a_n=1$・$\inf_{n\ge1}\frac1n=0$・$\sup_na_n=1$。
//!
//! 集合の形 $\sup\{a_n\mid n\in\mathbb N\}=1$ と同じ文なので、上限を正確に求める道のある集合の形に書き直す
//! （番号を先へ進めて値を見る道では、極限が数値でしか分からず「決められません」になる）。
//! 範囲を略した $\sup_n$ は、決めた数列の番号 $n$ だけ、自然数の全体と読む。

use super::{depends, Read, Sheet};
use crate::views::set_of_sets::{name_of, outside};

const HEADS: [(&str, &str); 8] = [("@choicesup(", "@supof("), ("@choiceinf(", "@infof("), ("@choicemax(", "@maxof("), ("@choicemin(", "@minof("), ("@sup(", "@supof("), ("@inf(", "@infof("), ("@max(", "@maxof("), ("@min(", "@minof(")];

fn counts(n: &str) -> bool {
    matches!(n, "i" | "j" | "k" | "l" | "m" | "n" | "N")
}

/// 整数の集合か（$\mathbb N$・$\mathbb Z\cap[a,\infty)$）
fn whole(set: &str) -> bool {
    let set = set.trim().trim_start_matches('(').trim_start();
    set.starts_with('ℕ') || set.starts_with("ℤ") && set.contains('∩')
}

/// 一般項の行 `a_(k)=式` のある数列 `a_(n)` を、その式に（漸化式と、ほかの数列を使う式はそのまま）
fn opened(body: &str, n: &str, sheet: &Sheet) -> String {
    let mut out = body.to_string();
    let mut seen: Vec<String> = Vec::new();
    for l in &sheet.others {
        let Some((head, term)) = l.split_once('=') else { continue };
        let Some((a, k)) = head.trim().strip_suffix(')').and_then(|h| h.split_once("_(")) else { continue };
        let (Some(a), Some(k)) = (name_of(a), name_of(k)) else { continue };
        if seen.contains(&a) {
            continue;
        }
        seen.push(a.clone());
        if k.starts_with(|c: char| c.is_ascii_digit()) || term.contains("_(") || !outside(term, |c| "=<>≤≥≠∈,;⦃∣".contains(c)).is_empty() || sheet.others.iter().any(|o| o != l && o.trim_start().starts_with(&format!("{a}_("))) {
            continue;
        }
        let Some(term) = (if k == n { Some(term.trim().to_string()) } else { crate::basis::replaced(term.trim(), &k, n) }) else { continue };
        out = out.replace(&format!("{a}_({n})"), &format!("({term})"));
    }
    out
}

/// 1 つの項が `@sup(n∈ℕ) 中身` のとき、集合の形と、範囲を補った番号
fn side(text: &str, sheet: &Sheet) -> Option<(String, Option<String>)> {
    let t = text.trim();
    let (head, set) = HEADS.iter().find(|h| t.starts_with(h.0))?;
    let rest = &t[head.len() - 1..];
    let end = crate::views::set_of_sets::thin(rest)?;
    let (range, body) = (rest[1..end].trim(), rest[end + 1..].trim());
    if body.is_empty() || body.contains('@') || !body.contains('(') && crate::generic::Scan::new(body)?.names().is_empty() || !outside(body, |c| ",;∣∈".contains(c)).is_empty() {
        return None;
    }
    let (n, from, told) = match range.split_once('∈') {
        Some((n, s)) if whole(s) => (name_of(n)?, s.trim().to_string(), None),
        Some(_) => return None,
        None => {
            let n = name_of(range)?;
            // 決めた数列 a_n の番号で、0 番の行が無いとき
            let named = |l: &String| l.trim_start().split_once("_(").and_then(|(a, _)| name_of(a)).filter(|a| body.contains(&format!("{a}_({n})")));
            let used: Vec<String> = sheet.others.iter().filter_map(named).collect();
            let zero = |l: &String| used.iter().any(|a| l.trim_start().starts_with(&format!("{a}_(0)")));
            // $M_j=\max_kP_kQ_{kj}$ のように、有限個の成分から作った列の番号は、自然数の全体を動かない
            let whole = |l: &String| {
                let Some((_, term)) = l.split_once('=').filter(|(h, _)| h.split_once("_(").and_then(|(a, _)| name_of(a)).is_some_and(|a| used.contains(&a))) else { return true };
                !term.contains("@choice") && term.match_indices("_(").all(|(at, _)| used.iter().any(|a| term[..at].ends_with(a.as_str())))
            };
            if used.is_empty() || !sheet.others.iter().all(whole) || sheet.others.iter().any(|l| zero(l) || l.contains(&format!("{n}∈")) || l.contains('∣')) {
                return None;
            }
            (n.clone(), "ℕ".to_string(), Some(n))
        }
    };
    if !counts(&n) || sheet.params.contains_key(&n) {
        return None;
    }
    // 座標の残る $\sup_nf_n(x)=x$ は、関数の式のまま
    if crate::generic::Scan::new(body)?.names().iter().any(|v| *v != n && crate::equation::coord_index(v).is_some()) {
        return None;
    }
    // 順序数の上限 $\sup_n\omega n=\omega^2$ は、数の集合の上限ではない
    if crate::generic::uses(body, "omega") && !sheet.params.contains_key("omega") && !sheet.others.iter().any(|l| l.split_once('=').is_some_and(|(h, _)| name_of(h).as_deref() == Some("omega"))) {
        return None;
    }
    let body = opened(body, &n, sheet);
    // 漸化式だけの数列は、番号を進めて値を見る今までの道で
    if body.contains("_(") {
        return told.is_some().then(|| (format!("{head}{n}∈{from}) {body}"), told));
    }
    Some((format!("{set}⦃{body}∣{n}∈{from}⦄)"), told))
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let signs = outside(line, |c| "=<>≤≥≠+-".contains(c));
    let relations = || signs.iter().filter(|s| !"+-".contains(s.1));
    // $s=\sup_na_n$ は、s の定義
    let named = relations().count() == 1 && relations().next().is_some_and(|(at, c)| *c == '=' && name_of(&line[..*at]).is_some_and(|n| !sheet.params.contains_key(&n)));
    // $f(x)=\max_kx^k$ は、f の定義
    let named = named || crate::parser::definition_head(line).is_some();
    if relations().next().is_none() || named || !HEADS.iter().any(|h| line.contains(h.0)) || line.contains(['∀', '∃', '⇒', '⇔', '∧', '∨']) || line.trim_start().starts_with("@forall(") || line.trim_start().starts_with("@exists(") {
        return Ok(None);
    }
    let (mut out, mut from, mut changed) = (String::new(), 0, false);
    let mut put = |piece: &str, out: &mut String| match side(piece, sheet) {
        Some((t, told)) => {
            if let Some(n) = told {
                notes.push(format!("{n} は自然数の全体を動くと読みました"));
            }
            changed = true;
            out.push_str(&t);
        }
        None => out.push_str(piece),
    };
    for (at, c) in signs {
        put(&line[from..at], &mut out);
        out.push(c);
        from = at + c.len_utf8();
    }
    put(&line[from..], &mut out);
    if !changed {
        return Ok(None);
    }
    let names = sheet.others.iter().filter_map(|l| l.split_once("_(").and_then(|(a, _)| name_of(a))).filter(|a| out.contains(&format!("{a}_("))).collect();
    depends(&out, names);
    Ok(Some(out))
}
