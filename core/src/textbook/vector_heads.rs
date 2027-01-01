//! 成分の決まった行列 A と、決めていないベクトル・数の文の、省いた範囲: $\forall\vec x\ne\vec0\ \vec x^\top A\vec x>0$・
//! $\vec x\ne\vec0\Rightarrow\vec x^\top A\vec x>0$・$\det(A-\lambda E)=0\iff\lambda=1\lor\lambda=3$。
//!
//! ベクトルの成分の数は、左から掛かる行列の列の数（転置 $\vec x^\top A$ なら行の数）。$\vec x\ne\vec0$ は条件（∃ なら「かつ」）にする。
//! 頭の無い文に ∀ を補うのは、⇒・⇔ のある文と、文字が両辺にある等式だけ

use super::{Read, Sheet};
use crate::generic::Scan;
use crate::parser::{Rel, Tok};
use crate::views::set_of_sets::matching;

/// 一覧の行列の行 `A=⟦…⟧` の大きさ
fn size(name: &str, sheet: &Sheet) -> Option<(usize, usize)> {
    let line = sheet.lines.iter().find(|l| crate::generic::left_name(l).as_deref() == Some(name))?;
    let inner = line.split_once('=')?.1.trim().strip_prefix('⟦')?.strip_suffix('⟧')?;
    if inner.contains('⟦') {
        return None;
    }
    let rows = crate::views::set_of_sets::split(inner, |c| c == ';');
    Some((rows.len(), crate::views::set_of_sets::split(rows[0], |c| c == ',').len()))
}

fn var(t: Option<&Tok>) -> Option<&str> {
    match t {
        Some(Tok::Var(v)) => Some(v),
        _ => None,
    }
}

fn vector(n: &str) -> bool {
    n.len() == 5 && n.starts_with("vec_") && n.ends_with(|c: char| c.is_ascii_lowercase())
}

/// 文の中の行列の隣から決まる、ベクトル v の成分の数
fn components(text: &str, v: &str, sheet: &Sheet) -> Option<usize> {
    let s = Scan::new(text)?;
    let mut found: Option<usize> = None;
    let mut any: Vec<(usize, usize)> = Vec::new();
    for k in 0..s.len_tokens() {
        let Some(m) = var(s.tok(k)).and_then(|n| size(n, sheet)) else { continue };
        any.push(m);
        if var(s.tok(k + 1)) == Some(v) {
            found = Some(m.1);
        }
        // v^(T)A
        if k >= 5 && s.tok(k - 1) == Some(&Tok::RParen) && var(s.tok(k - 2)) == Some("T") && var(s.tok(k - 5)) == Some(v) {
            found = found.or(Some(m.0));
        }
    }
    // 隣に無くても、どの行列も同じ大きさの正方行列なら
    found.or_else(|| any.first().filter(|m| m.0 == m.1 && any.iter().all(|n| n == *m)).map(|m| m.0))
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let t = line.trim();
    if let Some(text) = headed(t, sheet) {
        return Ok(Some(text));
    }
    // 範囲の無いベクトルを、数として読ませない
    if let Some(v) = unsized_head(t) {
        return Err(format!("ベクトル {v} の成分の数が決まりません。{v} ∈ ℝ^2 のように、範囲を書いてください"));
    }
    Ok(bare(t, sheet, notes))
}

/// 範囲に成分の数を書いていない ∀・∃ のベクトル
fn unsized_head(t: &str) -> Option<String> {
    ["@forall({vec_", "@exists({vec_"].iter().find_map(|h| t.match_indices(h).find_map(|(k, _)| {
        let rest = &t[k + h.len()..];
        let (name, after) = rest.split_once('}')?;
        (name.len() == 1 && (after.starts_with(')') || after.starts_with("∈ℝ)") || after.starts_with("∈ℝ∖⦃0⦄)"))).then(|| name.to_string())
    }))
}

/// `@forall({vec_x}∈ℝ∖⦃0⦄) 文`
fn headed(t: &str, sheet: &Sheet) -> Option<String> {
    let (mut heads, mut rest, mut changed) = (String::new(), t, false);
    let mut given: Vec<(String, bool)> = Vec::new();
    while let Some((head, all)) = [("@forall", true), ("@exists", false)].into_iter().find(|h| rest.starts_with(h.0)) {
        let open = &rest[head.len()..];
        let close = matching(open).filter(|k| open.starts_with('(') && open.as_bytes()[*k] == b')')?;
        let inner = &open[1..close];
        let body = open[close + 1..].trim_start();
        let name = inner.split(['∈', ',']).next()?.trim().trim_matches(['{', '}']).to_string();
        let range: String = inner.split_once('∈').map_or("", |r| r.1).chars().filter(|c| !c.is_whitespace()).collect();
        if vector(&name) && matches!(range.as_str(), "" | "ℝ" | "ℝ∖⦃0⦄") {
            // 掛かる行列が無ければ、どの次元でも（外積のある文は 3 次元）。中の行列の大きさが決まらない文は読まない
            let n = match components(body, &name, sheet) {
                Some(n) => n.to_string(),
                None if body.contains(|c: char| c.is_ascii_uppercase()) => return None,
                None if body.contains('×') => "3".into(),
                // 3 つまでのベクトルは 3 次元の空間に入るので、内積と大きさだけの文は 3 次元で調べれば足りる
                None if all && t.matches("@forall(").count() <= 3 => "3".into(),
                None => return None,
            };
            heads += &format!("{head}({{{name}}}∈ℝ^({n})) ");
            if range.contains('∖') {
                // 違う種類の量化が後に続けば、条件の位置が変わるので読まない
                if body.starts_with("@forall") && !all || body.starts_with("@exists") && all {
                    return None;
                }
                given.push((name, all));
            }
            changed = true;
        } else {
            heads += &format!("{head}({inner}) ");
        }
        rest = body;
    }
    if !changed || given.iter().any(|g| g.1 != given[0].1) {
        return None;
    }
    let conditions = given.iter().map(|g| format!("{{{}}}≠0", g.0)).collect::<Vec<_>>().join("∧");
    Some(match given.first() {
        None => format!("{heads}{rest}"),
        Some((_, true)) => format!("{heads}(({conditions})⇒({rest}))"),
        Some((_, false)) => format!("{heads}(({conditions})∧({rest}))"),
    })
}

/// 頭の無い文
fn bare(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    if t.contains(['⦃', '⟦', '∈', '∣', '…', ';', '\'']) || ["@forall", "@exists", "@int", "@sum", "@lim", "@diff", "@max", "@min"].iter().any(|w| t.contains(w)) {
        return None;
    }
    let s = Scan::new(t)?;
    let names = s.names();
    if !names.iter().any(|n| size(n, sheet).is_some()) {
        return None;
    }
    let turned = t.contains("^(T)");
    let free: Vec<String> = names.into_iter().filter(|n| !sheet.params.contains_key(n) && !crate::expand::is_defined(n) && sheet.lines.iter().all(|l| crate::generic::left_name(l).as_deref() != Some(n)) && !matches!(n.as_str(), "I" | "E" | "O") && !(turned && n == "T")).collect();
    let greek = |n: &String| crate::parser::is_greek_letter(n) && n.starts_with(|c: char| c.is_ascii_lowercase());
    if free.is_empty() || !free.iter().all(|n| vector(n) || greek(n)) {
        return None;
    }
    let arrow = s.find_outside(|t| matches!(t, Tok::Sym('⇒' | '⇔')));
    let equal = s.find_outside(|t| matches!(t, Tok::Rel(Rel::Eq)));
    let both = |at: usize| free.iter().all(|n| s.uses(n).any(|k| k < at) && s.uses(n).any(|k| k > at));
    // 固有方程式の等式 det(A−λE)=λ²−4λ+3 は、今までの道が読む
    // $A\vec x=\vec x$ は、x を求める方程式
    if arrow.is_none() && !["*", "abs(", "^(T)", "@norm(", "@dot("].iter().any(|w| t.contains(w)) {
        return None;
    }
    let order = s.find_outside(|t| matches!(t, Tok::Rel(r) if *r != Rel::Eq));
    if arrow.is_none() && !(equal.or(order).is_some_and(both) && free.iter().any(|n| vector(n))) {
        return None;
    }
    let heads: String = free.iter().map(|n| if vector(n) { components(t, n, sheet).map(|d| format!("@forall({{{n}}}∈ℝ^({d})) ")) } else { Some(format!("@forall({}∈ℝ) ", crate::generic::body::written(n))) }).collect::<Option<_>>()?;
    notes.push(format!("∀ が省かれていると読みました（どの {} でも）", free.iter().map(|n| crate::views::choice::greek(n.trim_start_matches("vec_"))).collect::<Vec<_>>().join("、")));
    Some(format!("{heads}({t})"))
}
