//! 有限集合の商 $A/R$・$A/{\sim}$（文書 36 の RG4）を `{quotient}(A,R)` に直す。割り算と読まないのは、左が集合・右が関係と、一覧から分かる
//! ときだけ: 右は、`x∼y:⇔…`・`R(x,y):⇔…` で決めた関係か、2 つ組の集合に決めた名前、その場に書いた 2 つ組の集合。
//! 類の計算・同値関係かの確かめ・図は `views/quotient/finite.rs`。集合の集合としても読める（個数 $\lvert A/R\rvert$・$\{1,4\}\in A/R$・$Q=A/R$）。
//!
//! 商の行があって、その関係がただ 1 つなら、下付きの無い $[2]$ だけの行も、その関係の類と読む

use super::{Read, Sheet};
use crate::views::quotient::FINITE;
use crate::views::set_of_sets::{bare, braced, matching, name_of, split};

/// 右辺が、2 つ組（平面の点なら 4 つ組か、点の組）の集合か
fn pairs(right: &str) -> bool {
    let Some(inner) = braced(bare(right)) else { return false };
    let head = split(inner, |c| c == '∣' || c == ',')[0].trim();
    let point = split(inner, |c| c == '∣')[0].trim();
    let two = |t: &str| super::classes::tuple(t).is_some_and(|n| n == 2 || n == 4);
    two(head) || two(point)
}

/// 関係の記号か名前
fn is_relation(text: &str, sheet: &Sheet) -> bool {
    let t = bare(text);
    if pairs(t) {
        return true;
    }
    let own = |n: &str| crate::expand::set_def_name(n);
    sheet.lines.iter().any(|l| {
        if l.contains('⇔') {
            let l = &defining(l).unwrap_or_else(|| l.clone());
            return crate::parser::relation_head(l).is_some_and(|h| h.0 == t || !t.is_empty() && h.0 == own(t)) || predicate(l).is_some_and(|n| n == own(t));
        }
        l.split_once('=').is_some_and(|(h, r)| name_of(h).is_some_and(|n| n == own(t)) && pairs(r))
    }) && !sheet.params.contains_key(&own(t))
}

/// 2 変数の文の定義 `R(x,y):⇔…` の名前
fn predicate(line: &str) -> Option<String> {
    let head = line.split_once(":⇔")?.0.trim();
    let (name, args) = head.split_once('(')?;
    (split(args.strip_suffix(')')?, |c| c == ',').len() == 2).then(|| name_of(name))?
}

/// 有限集合かもしれない、集合に決めた名前か、書き並べた集合
fn is_carrier(text: &str, sheet: &Sheet) -> bool {
    let t = bare(text);
    // 集合の集合（𝒫(…)・{A ∣ A ⊆ …}・{{1}, {2}}）の商は、類を集合の文にする `cosets` が読む
    let set = |r: &str| braced(bare(r)).is_some_and(|t| !t.contains(['⦃', '∅', '⊆']) && !t.contains("_P}"));
    match name_of(t) {
        // 代数の台の集合の商は、代数の元の並びのまま図にする `cosets` が読む
        Some(n) if is_base(&n, sheet) => false,
        Some(n) => !sheet.params.contains_key(&n) && sheet.lines.iter().any(|l| l.split_once('=').is_some_and(|(h, r)| name_of(h).as_ref() == Some(&n) && set(r))),
        None => set(t),
    }
}

/// ブール代数・束 $K=(D,\wedge,\vee,{}',0,1)$ の台の集合の名前か
fn is_base(name: &str, sheet: &Sheet) -> bool {
    sheet.lines.iter().any(|l| {
        let Some((_, r)) = l.split_once('=') else { return false };
        let Some(inner) = r.trim().strip_prefix('(').and_then(|r| r.strip_suffix(')')) else { return false };
        let parts = split(inner, |c| c == ',');
        parts.len() >= 5 && name_of(parts[0].trim()).as_deref() == Some(name)
    })
}

/// 文の終わりの、名前か括弧のかたまりの始まり
fn left_operand(text: &str) -> Option<usize> {
    let t = text.trim_end();
    let last = t.chars().last()?;
    if matches!(last, ')' | '⦄') {
        // 合う開き括弧まで戻る
        let open = t.char_indices().rev().map(|(k, _)| k).find(|&k| t[k..].starts_with(['(', '⦃']) && matching(&t[k..]) == Some(t.len() - k - last.len_utf8()))?;
        // `𝒫({a,b})/∼`・`f(A)/∼` の括弧は、命令の引数
        let word = t[..open].trim_end().ends_with(|c: char| c.is_alphanumeric() || matches!(c, '_' | '}'));
        return (!(word && last == ')')).then_some(open);
    }
    if last == '}' {
        return t.rfind('{');
    }
    let from = t.char_indices().rev().take_while(|(_, c)| c.is_alphanumeric() || *c == '_').last()?.0;
    // 数の付いた名前 A_1・2A の A
    t[from..].char_indices().find(|(_, c)| c.is_alphabetic()).map(|(k, _)| from + k)
}

/// 文の頭の、関係の記号・名前・括弧のかたまりの長さ
fn right_operand(text: &str) -> Option<usize> {
    let t = text.trim_start();
    let skip = text.len() - t.len();
    let first = t.chars().next()?;
    Some(skip + match first {
        '(' | '⦃' | '{' => matching(t).map(|e| e + t[e..].chars().next().map_or(1, char::len_utf8))?,
        c if c.is_alphabetic() => t.char_indices().take_while(|(_, c)| c.is_alphanumeric() || *c == '_').last().map(|(k, c)| k + c.len_utf8())?,
        c => c.len_utf8(),
    })
}

pub(super) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    if let Some(t) = defining(line) {
        return Ok(Some(t));
    }
    if let Some(t) = alone(line, sheet) {
        return Ok(Some(t));
    }
    Ok(opened(line, sheet))
}

/// 記号の関係を定義の記号で決めた行 `x∼y:⇔…` は、`x∼y⇔…` と同じ
fn defining(line: &str) -> Option<String> {
    let (left, right) = line.split_once(":⇔")?;
    let plain = format!("{left}⇔{right}");
    crate::parser::relation_head(&plain).filter(|h| !h.0.starts_with(char::is_alphanumeric)).map(|_| plain)
}

fn opened(line: &str, sheet: &Sheet) -> Option<String> {
    if !line.contains('/') {
        return None;
    }
    let mut out = line.to_string();
    let mut at = 0;
    while let Some(k) = out[at..].find('/').map(|k| k + at) {
        at = k + 1;
        let (Some(from), Some(len)) = (left_operand(&out[..k]), right_operand(&out[k + 1..])) else { continue };
        let (a, r) = (out[from..k].trim().to_string(), out[k + 1..k + 1 + len].trim().to_string());
        // 2ℤ の ℤ ではない
        let integers = crate::views::quotient::integer_carrier(&a).is_some() && !out[..from].trim_end().ends_with(|c: char| c.is_alphanumeric());
        if !integers && !is_carrier(&a, sheet) {
            continue;
        }
        // その場に書いた条件 (a≡b)・(n∼−n)
        let made = if is_relation(&r, sheet) {
            None
        } else if let Some(t) = crate::views::quotient::inline_relation(&r).filter(|_| integers && r.starts_with('(')) {
            Some(t)
        } else {
            continue;
        };
        let r = made.unwrap_or(r);
        // 2 変数の文 R(x,y) は、2 つ組の集合に
        let rel = bare(&r);
        let stated = sheet.lines.iter().any(|l| predicate(l).is_some_and(|n| Some(n) == name_of(rel)) && crate::parser::relation_head(l).is_none());
        let rel = if stated { format!("⦃(x,y)∣{rel}(x,y)⦄") } else { rel.to_string() };
        let new = format!("({FINITE}{},{rel}))", bare(&a));
        out.replace_range(from..k + 1 + len, &new);
        at = from + new.len();
    }
    (out != line).then_some(out)
}

/// `[2]` だけの行を、商の関係の類に
fn alone(line: &str, sheet: &Sheet) -> Option<String> {
    let inner = line.trim().strip_prefix('[')?.strip_suffix(']')?;
    if inner.trim().is_empty() || !inner.chars().all(|c| c.is_ascii_digit() || matches!(c, '-' | '.' | '(' | ')' | '/')) || split(inner, |c| c == ',').len() > 1 {
        return None;
    }
    // 名前のある関係だけ（1 つに決まるとき）
    let mut used: Vec<String> = Vec::new();
    for l in &sheet.lines {
        let t = if l.contains(FINITE) { Some(l.clone()) } else { opened(l, sheet) };
        let Some(t) = t else { continue };
        for (k, _) in t.match_indices(FINITE) {
            let open = k + FINITE.len() - 1;
            let end = matching(&t[open..])? + open;
            let rel = split(&t[open + 1..end], |c| c == ',').last()?.trim().to_string();
            if !used.contains(&rel) {
                used.push(rel);
            }
        }
    }
    match used.as_slice() {
        [r] if !r.contains('⦃') => Some(format!("@class({inner},{r})")),
        _ => None,
    }
}
