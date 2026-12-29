//! 教科書の定義の式のまま書いた集合の演算を、短い書き方と同じ道に。
//!
//! | 書き方 | 直した文 |
//! |---|---|
//! | $\bigcap_{b\in B}(A-b)$・$\bigcup_{b\in B}(A+b)$ | $A\ominus B$・点の和 $A+B$ |
//! | $\bigcap_{b\in B}(A+b)$・$\bigcup_{b\in B}(A-b)$（数直線） | $\bigcap_{b\in B}\{x\mid x-b\in A\}$・$\bigcup_{b\in B}\{x\mid x+b\in A\}$ |
//! | 整数のずらし $\bigcup_{n\in\mathbb Z}(A+n)$（$A$ は区間） | $\bigcup_{n\in\mathbb Z}[a+n,b+n]$ |
//! | 集合の列の補集合 $A_n^c$ | $\mathbb R\setminus A_n$（平面の集合の列なら $\mathbb R^2\setminus A_n$） |
//! | 終わりの無い番号の $\bigcup_n(X\setminus A_n)$・$\bigcap_n(X\setminus A_n)$ | $X\setminus\bigcap_nA_n$・$X\setminus\bigcup_nA_n$（ド・モルガン） |
//! | 名前の付いていない集合の補集合 $[0,1]^c$・$(\liminf A_n)^c$・$([0,1]\times[0,1])^c$ | $\mathbb R\setminus[0,1]$ など（名前の $A^c$ は、今までの道が読む） |

use super::{factor, factor_before, name_of, placed, Page, Told};
use crate::views::set_of_sets::{bare, matching, outside, split};

/// 平行移動した集合の、共通部分と合併（直した文と、文から消えた名前）
fn shifts(line: &str, page: &Page) -> Option<(String, Vec<String>)> {
    for (head, all) in [("@bigcap(", true), ("@bigcup(", false)] {
        for (from, _) in line.match_indices(head) {
            let read = || {
                let open = from + head.len() - 1;
                let close = open + matching(&line[open..])?;
                let (b, range) = line[open + 1..close].split_once(';')?;
                let b = b.trim();
                let set = range.trim().strip_prefix(b)?.trim_start().strip_prefix('∈')?.trim();
                let end = close + 1 + factor(&line[close + 1..])?;
                let body = bare(line[close + 1..end].trim());
                let [(k, sign)] = outside(body, |c| c == '+' || c == '-')[..] else { return None };
                let (l, r) = (body[..k].trim(), body[k + 1..].trim());
                if name_of(b).as_deref() != Some(b) || !page.is_set(set) {
                    return None;
                }
                let own = if r == b { l } else if l == b && sign == '+' { r } else { return None };
                if crate::generic::uses(own, b) || !page.is_set(own) {
                    return None;
                }
                // 整数のずらしは、区間の両端に入れて、番号の合併の道へ
                if matches!(set, "ℤ" | "ℕ") {
                    let mut names = Told::default();
                    let t = page.spelled(own, &mut names);
                    let inside = super::builder(t).and_then(|(x, c)| c.strip_prefix(x)?.trim_start().strip_prefix('∈')).map_or(t, |c| bare(c.trim()));
                    let (lo, left, hi, right) = super::interval(inside)?;
                    if lo.contains('∞') || hi.contains('∞') || crate::generic::uses(inside, b) {
                        return None;
                    }
                    let new = format!("{}{}({lo}){sign}{b},({hi}){sign}{b}{}", &line[from..close + 1], if left { '[' } else { '(' }, if right { ']' } else { ')' });
                    return Some((placed(&line[..from], &new, &line[end..]), names.names));
                }
                let sized = |t: &str| if split(t, |c| "∪∩∖△+-×".contains(c)).len() > 1 { format!("({t})") } else { t.to_string() };
                let new = match (all, sign) {
                    (true, '-') => format!("({}⊖{})", sized(own), sized(set)),
                    (false, '+') => format!("({}{}{})", sized(own), super::erosion::SUM, sized(set)),
                    _ => {
                        (page.size(own, 0) == Some(1)).then_some(())?;
                        let x = page.letter(&format!("{own} {set} {b}"), &["x", "t", "s", "u"])?;
                        let back = if sign == '-' { '+' } else { '-' };
                        format!("{}⦃{x}∣{x}{back}{b}∈{own}⦄", &line[from..close + 1])
                    }
                };
                Some((placed(&line[..from], &new, &line[end..]), Vec::new()))
            };
            if let Some(t) = read() {
                return Some(t);
            }
        }
    }
    None
}

/// 列の項 `A_(n)` の、集合の元の成分の数（一覧の行 `A_(n)=…` の右辺から）
fn term_size(name: &str, page: &Page) -> Option<usize> {
    let head = format!("{name}_(");
    page.lines.iter().filter_map(|l| l.split_once('=')).filter(|(h, _)| h.trim().starts_with(&head)).find_map(|(_, r)| {
        let r = r.trim();
        // 場合分けの列は、1 つ目の場合の集合で
        let first = r.strip_prefix("@cases(").and_then(|b| b.strip_suffix(')')).map(|b| split(split(b, |c| c == ';')[0], |c| c == ',')[0]);
        let t = bare(first.unwrap_or(r));
        (page.is_set(t) || super::interval(t).is_some()).then(|| page.size(t, 0)).flatten()
    })
}

/// 式に書いた集合の、元の成分の数（中の列の項は、一覧の行で）
fn size(text: &str, page: &Page) -> Option<usize> {
    let t = bare(text);
    if let Some((name, _)) = t.split_once("_(").filter(|(n, i)| name_of(n).as_deref() == Some(*n) && matching(&format!("({i}")) == Some(i.len())) {
        return term_size(name, page);
    }
    let parts = split(t, |c| "∪∩∖△⊖⊕⨹".contains(c));
    if parts.len() > 1 {
        return parts.iter().find_map(|p| size(p, page));
    }
    if ["@limsup(", "@liminf(", "@bigcup(", "@bigcap("].iter().any(|h| t.starts_with(h)) {
        let open = t.find('(')?;
        return size(&t[open + matching(&t[open..])? + 1..], page);
    }
    if super::interval(t).is_some() || page.is_set(t) { page.size(t, 0) } else { None }
}

/// 列の項の補集合 `A_(n)^(c)` と、名前の付いていない集合の補集合
fn complements(line: &str, page: &Page) -> Option<String> {
    if page.params.contains_key("c") || page.right("c").is_some() {
        return None;
    }
    let mut out = line.to_string();
    let (mut from, mut changed) = (0, false);
    while let Some(k) = out[from..].find("^(c)").map(|k| k + from) {
        from = k + "^(c)".len();
        let Some(mut a) = factor_before(&out[..k]) else { continue };
        // 名前の無い写像の dom(x↦…)・im(x↦…) の補集合
        let map = out[a..k].contains('↦').then(|| ["{dom}", "Im"].iter().find_map(|h| out[..a].trim_end().strip_suffix(h).map(|b| (b.len(), *h)))).flatten();
        let mut own = None;
        if let Some((at, head)) = map {
            let inner = bare(out[a..k].trim());
            let (left, right) = inner.split_once('↦').unwrap_or_default();
            let left = left.split('∈').next().unwrap_or_default();
            own = Some(split(bare(if head == "Im" { right } else { left }), |c| c == ',').len());
            a = at;
        }
        let set = out[a..k].trim().to_string();
        // 名前 1 つ・波括弧の集合・行の全体の区間は、今までの道が読む
        let alone = out[..a].trim().is_empty() && out[from..].trim().is_empty() && super::interval(&set).is_some();
        if name_of(bare(&set)).is_some() || super::braced(bare(&set)).is_some_and(|i| i.contains('∣')) || alone {
            continue;
        }
        // 漸化式の段などの 1 つの項は、今までの道が読む
        if set.contains("_(") && !line.contains("@lim") && !line.contains("@big") {
            continue;
        }
        let whole = match own.or_else(|| size(&set, page)) {
            Some(1) => "ℝ".to_string(),
            Some(n) => format!("ℝ^({n})"),
            None => continue,
        };
        let rest = out[from..].to_string();
        out = placed(&out[..a], &format!("{whole}∖{set}"), &rest);
        from = out.len() - rest.len();
        changed = true;
    }
    changed.then_some(out)
}

/// 終わりの無い番号の、差 `X∖F(n)`（X は番号によらない）の合併と共通部分
fn dual(line: &str) -> Option<String> {
    for (head, other) in [("@bigcup(", "@bigcap("), ("@bigcap(", "@bigcup(")] {
        for (from, _) in line.match_indices(head) {
            let read = || {
                let open = from + head.len() - 1;
                let close = open + matching(&line[open..])?;
                let (n, range) = line[open + 1..close].split_once(';')?;
                let rest = &line[close + 1..];
                let end = factor(rest)?;
                let body = bare(rest[..end].trim());
                let [(k, _)] = outside(body, |c| "∪∩∖△".contains(c))[..] else { return None };
                let (whole, set) = (body[..k].trim(), body[k..].strip_prefix('∖')?.trim());
                let n = n.trim();
                (range.contains('∞') && !crate::generic::uses(whole, n) && crate::generic::uses(set, n)).then(|| placed(&line[..from], &format!("{whole}∖{other}{}) {set}", &line[open + 1..close]), &rest[end..]))
            };
            if let Some(t) = read() {
                return Some(t);
            }
        }
    }
    None
}

pub(super) fn read(line: &str, page: &Page, told: &mut Told) -> Result<Option<String>, String> {
    let mut out = super::erosion::summed(line, page);
    if line.contains("^(c)") {
        if let Some(t) = complements(out.as_deref().unwrap_or(line), page) {
            out = Some(t);
            told.note("補集合は、ℝ（平面の集合なら ℝ²）の中で取りました");
        }
    }
    if line.contains("@big") && line.contains(['+', '-']) {
        while let Some((t, names)) = shifts(out.as_deref().unwrap_or(line), page) {
            names.iter().for_each(|n| told.uses(n));
            out = Some(t);
        }
    }
    if line.contains("@big") {
        while let Some(t) = dual(out.as_deref().unwrap_or(line)) {
            out = Some(t);
        }
    }
    Ok(out)
}
