//! 下付きの無い同値類 $[(1,3)]=[(2,4)]$（文書 34 の NS6 の B）。`x∼y⇔…` の関係がほかの行で定義してあれば、角括弧をガウス記号 `@gauss(…)`・
//! 点の並び `[(1,3)]` でなく、その関係の類 `@class((1,3),∼)` と読む。等しいかの答えは `views/quotient/classes.rs`。
//!
//! - 類と読む所: 角括弧どうしの `=`・`≠`、`∈` の右、集合の演算の中、組 1 つだけの行と定義 `C=[(1,3)]`
//! - 数の角括弧 `[0.5]=[1.5]` は、数の関係 `a∼b⇔…` があり、座標（x, y, z）を使わないときだけ。$[x]=[y]$ のグラフは床関数のまま
//! - 関係が 2 つ以上当てはまれば、下付きで書いてもらう
//!
//! `≈` は近似の記号でもあるので、`x≈y⇔…` の行があるシートでだけ、関係の記号 [`crate::parser::DEFINED_APPROX`] に替える

use super::{Read, Sheet};
use crate::parser::DEFINED_APPROX;
use crate::views::set_of_sets::{matching, split};

/// 関係 1 つ: 記号と、点の成分の数
struct Relation {
    sign: String,
    parts: usize,
}

/// 順序でない関係の定義の行の全部
fn relations(sheet: &Sheet) -> Vec<Relation> {
    let mut out: Vec<Relation> = Vec::new();
    for l in sheet.lines.iter().filter(|l| l.contains('⇔')) {
        if let Some((sign, left, ..)) = crate::parser::relation_head(l) {
            if !["≼", "≺", "≽", "≻"].contains(&sign.as_str()) && !out.iter().any(|r| r.sign == sign) {
                out.push(Relation { sign, parts: left.len() });
            }
        }
    }
    out
}

/// `x≈y⇔…` が定義してあるシートの `≈`
pub(super) fn approx(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    if !line.contains('≈') {
        return Ok(None);
    }
    let new = |l: &str| l.replace('≈', &DEFINED_APPROX.to_string());
    let defined = sheet.lines.iter().any(|l| l.contains('≈') && l.contains('⇔') && (crate::parser::relation_head(&new(l)).is_some_and(|h| h.0 == DEFINED_APPROX.to_string()) || super::sequences::defines(&new(l))));
    Ok(defined.then(|| new(line)))
}

/// 行の中の角括弧 1 つ（始まりと終わりの位置・中身・もう類か）
struct Bracket {
    from: usize,
    to: usize,
    inner: String,
    class: bool,
}

/// 要素が 1 つの角括弧の全部（入れ子の中は見ない）
fn brackets(line: &str) -> Vec<Bracket> {
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(k) = line[at..].find(['[', '@']).map(|k| k + at) {
        let rest = &line[k..];
        let head = ["@gauss(", "@class(", "["].into_iter().find(|h| rest.starts_with(h));
        let Some(end) = head.and_then(|h| matching(&rest[h.len() - 1..]).map(|e| h.len() - 1 + e)) else {
            at = k + 1;
            continue;
        };
        let head = head.unwrap_or_default();
        let inner = rest[head.len()..end].trim();
        // 像 f[A]・添字の付いた類・区間・並びは、ちがう
        let image = head == "[" && line[..k].trim_end().ends_with(|c: char| c.is_alphanumeric() || c == '}' || c == ')');
        let closed = head != "[" || rest[end..].starts_with(']');
        if !image && closed && (head == "@class(" || split(inner, |c| ",;∣…".contains(c)).len() == 1) && !inner.is_empty() {
            let to = k + end + 1;
            out.push(Bracket { from: k, to, inner: inner.into(), class: head == "@class(" });
            at = to;
        } else {
            at = k + head.len();
        }
    }
    out
}

/// 中身が、書いた形で組と分かれば、成分の数
pub(super) fn tuple(inner: &str) -> Option<usize> {
    // (a,b] は区間
    let whole = inner.starts_with('(') && inner.ends_with(')') && matching(inner) == Some(inner.len() - 1);
    whole.then(|| split(&inner[1..inner.len() - 1], |c| c == ',').len()).filter(|n| *n > 1)
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !line.contains("@gauss(") && !line.contains('[') {
        return Ok(None);
    }
    let known = relations(sheet);
    if known.is_empty() || crate::parser::relation_head(line).is_some() {
        return Ok(None);
    }
    let all = brackets(line);
    if all.is_empty() {
        return Ok(None);
    }
    let before = |b: &Bracket| line[..b.from].trim_end().chars().last();
    let after = |b: &Bracket| line[b.to..].trim_start().chars().next();
    // 等式の両側が角括弧のもの
    let equal = |a: &Bracket, b: &Bracket| matches!(line[a.to..b.from].trim(), "=" | "≠") && before(a).is_none_or(edge) && after(b).is_none_or(edge);
    let mut hit = vec![false; all.len()];
    for k in 1..all.len() {
        if equal(&all[k - 1], &all[k]) {
            (hit[k - 1], hit[k]) = (true, true);
        }
    }
    let definition = line.split_once('=').is_some_and(|(l, _)| crate::views::set_of_sets::name_of(l).is_some());
    let point = |b: &Bracket| tuple(&b.inner).is_some_and(|n| known.iter().any(|r| r.parts == n));
    for (k, b) in all.iter().enumerate() {
        let (l, r) = (before(b), after(b));
        let set = |c: Option<char>| c.is_some_and(|c| "∪∩∖△⊆⊂⊇⊃".contains(c));
        let alone = r.is_none() && (l.is_none() || l == Some('=') && definition);
        hit[k] |= l.is_some_and(|c| "∈∉".contains(c)) || (set(l) || set(r) || alone) && point(b);
    }
    // 数の床関数の行: 座標を使うもの
    let bound = |n: &str| ["forall", "exists", "unique"].iter().any(|q| line.contains(&format!("@{q}({n}")));
    let floats = |b: &Bracket| ["x", "y", "z"].iter().any(|n| crate::generic::uses(&b.inner, n) && !bound(n));
    if !hit.contains(&true) || all.iter().zip(&hit).any(|(b, h)| *h && !b.class && floats(b)) {
        return Ok(None);
    }
    // 成分の数は、書いてある組から（名前だけ・関数の値なら、相手の角括弧から）
    let sizes: Vec<usize> = all.iter().zip(&hit).filter(|(b, h)| **h && !b.class).filter_map(|(b, _)| tuple(&b.inner)).collect();
    let fits: Vec<&Relation> = known.iter().filter(|r| sizes.iter().all(|n| *n == r.parts)).collect();
    let sign = match fits.as_slice() {
        _ if all.iter().zip(&hit).all(|(b, h)| b.class || !h) => return Ok(None),
        [] => return Ok(None),
        [r] => &r.sign,
        _ => {
            let list = fits.iter().map(|r| crate::relation::sign_text(&r.sign)).collect::<Vec<_>>().join("・");
            return Err(format!("関係が 2 つ以上定義してあるので、どれの同値類か決められません（{list}）。[…]_{{{}}} のように、下付きで書いてください", crate::relation::sign_text(&fits[0].sign)));
        }
    };
    // 数の角括弧は、数の関係のときだけ
    if sizes.is_empty() && fits[0].parts == 1 && all.iter().zip(&hit).any(|(b, h)| *h && b.inner.contains("abs(")) {
        return Ok(None);
    }
    let mut out = String::new();
    let mut from = 0;
    for (b, _) in all.iter().zip(&hit).filter(|(b, h)| **h && !b.class) {
        out.push_str(&line[from..b.from]);
        out.push_str(&format!("@class({},{sign})", b.inner));
        from = b.to;
    }
    out.push_str(&line[from..]);
    notes.push(format!("[ ] は、関係 {} の同値類と読みました", crate::relation::sign_text(sign)));
    Ok(Some(out))
}

/// 等式の外側に来てよい字
fn edge(c: char) -> bool {
    "=≠∧∨¬⇒⇔,()⊕∪∩∖".contains(c)
}
