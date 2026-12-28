//! 有限個（空も）の添字を動く書き方のうち、`index_sets` の前に開くもの。
//!
//! | 書き方 | 直した文 |
//! |---|---|
//! | $\prod_{i\in\varnothing}A_i$（$A_i$ は集合） | 空の組 $()$ だけの 1 点 [`EMPTY_PRODUCT`]。個数 $\lvert\prod\rvert$ は 1 |
//! | $\prod_{i\in I}A_i$（$I=\{1,2\}$） | $A_1\times A_2$ |
//! | $\{x\in X\mid\forall i\in I,\ x\in A_i\}$・$\exists i\in I$ | 添字を 1 つずつ入れた「かつ」「または」。空なら、いつも真・いつも偽 |
//! | $\bigcap_{i\in I}A_i\ (X\text{ の中で})$・$\text{in }X$（$I$ が空） | $X$ |
//!
//! 空の $\bigcup$・$\bigcap$ と、数の積 $\prod_{i\in\varnothing}a_i=1$ は、今までの道

use super::index_sets::{first, listed, put};
use super::{Read, Sheet};
use crate::views::set_of_sets::{bare, matching, name_of, outside};

/// 空の添字の直積の行の文（`views/infinite_topology.rs` が答える）
pub(crate) const EMPTY_PRODUCT: &str = "@emptyproduct()";

/// 書き並べる、いちばん多い添字の数（空間の次元の都合で、直積は 3 つまで）
const FACTORS: usize = 3;

/// 添字の範囲 `i∈I` の、文字と元（並べた集合のときだけ）
fn range(text: &str, sheet: &Sheet) -> Option<(String, Vec<String>)> {
    let (i, set) = bare(text).split_once('∈')?;
    Some((i.trim().to_string(), listed(set, sheet, 0)?))
}

/// 集合の族か: 大文字の名前の `A_(i)`・集合と分かる書き方（数の族 `a_(i)`・式 `i^2` は、数の積）
fn sets(body: &str, sheet: &Sheet) -> bool {
    let t = bare(body);
    if t.starts_with(['⦃', '[', 'ℝ', 'ℤ', 'ℕ', 'ℚ', '∅']) {
        return true;
    }
    let Some(name) = t.split_once("_(").and_then(|(n, _)| name_of(n)) else { return false };
    let right = sheet.lines.iter().find_map(|l| l.split_once('=').filter(|(h, _)| h.trim().split_once("_(").and_then(|(n, _)| name_of(n)).as_ref() == Some(&name)).map(|p| bare(p.1).to_string()));
    match right {
        // 数の族 A_(i)=i^2 は、数の積
        Some(r) => r.contains(['⦃', '[', ']', '∪', '∩', '×', '∅']) || r.starts_with(['ℝ', 'ℤ', 'ℕ', 'ℚ']) || r.starts_with('(') && !outside(&r[1..r.len() - 1], |c| c == ',').is_empty(),
        None => name.starts_with(|c: char| c.is_uppercase()),
    }
}

/// 直積 `@prodset(i; i∈I) A_(i)`
fn products(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    const HEAD: &str = "@prodset(";
    let Some(from) = line.find(HEAD) else { return Ok(None) };
    let open = from + HEAD.len() - 1;
    let Some(end) = matching(&line[open..]).map(|e| open + e) else { return Ok(None) };
    let Some((letter, cond)) = line[open + 1..end].split_once(';') else { return Ok(None) };
    let Some((i, items)) = range(cond, sheet).filter(|r| r.0 == letter.trim()) else { return Ok(None) };
    let rest = &line[end + 1..];
    // 中身: 集合 1 つ分（番号の付いた名前か、括弧のかたまり）
    let stop = outside(rest, |c| "=≠⊆⊇∈∉∪∩∖×)".contains(c)).first().map_or(rest.len(), |p| p.0);
    let mut depth = 0i32;
    let close = rest.char_indices().find(|(_, c)| {
        depth += i32::from("([⦃{".contains(*c)) - i32::from(")]⦄}".contains(*c));
        depth < 0
    });
    let stop = close.map_or(stop, |p| stop.min(p.0));
    let body = rest[..stop].trim();
    if body.is_empty() || !sets(body, sheet) {
        return Ok(None);
    }
    let (before, after) = (line[..from].trim(), rest[stop..].trim());
    if items.is_empty() {
        let note = "添字の集合が空なので、∏ の元は、何も選ばない空の組 () の 1 つだけ";
        return match (before, after) {
            ("", "") => Ok(Some(EMPTY_PRODUCT.into())),
            // 個数
            (b, a) if b.ends_with("abs(") && a.starts_with(')') => {
                notes.push(note.into());
                Ok(Some(format!("{}1{}", &b[..b.len() - "abs(".len()], &a[1..])))
            }
            ("", "≠∅") | ("∅≠", "") => {
                notes.push(note.into());
                Ok(Some("1=1".into()))
            }
            ("", "=∅") | ("∅=", "") => {
                notes.push(note.into());
                Ok(Some("1=0".into()))
            }
            _ => Err("空の添字の直積は、空の組 () だけの 1 点の集合です。この行の中での計算は、まだ決められません".into()),
        };
    }
    if items.len() > FACTORS {
        return Ok(None);
    }
    // 区間の族 A_(i)=[0,i] は、保存した行では数の並びなので、区間の集合を直に入れる
    let family = sheet.lines.iter().find_map(|l| {
        let (h, r) = l.split_once('=')?;
        let (name, letter) = h.trim().split_once("_(")?;
        let letter = letter.strip_suffix(')')?;
        (bare(body) == format!("{name}_({i})")).then(|| (letter.to_string(), bare(r).to_string()))
    });
    let interval = family.as_ref().and_then(|(l, r)| super::named_intervals::as_set(r).map(|_| (l, r.clone(), r.starts_with('('))));
    // 保存した行の (1,i) は、{1,i} とも開いた区間とも読めるので、今までの道
    if interval.as_ref().is_some_and(|p| p.2 && !sheet.lines.iter().any(|l| l.ends_with(&format!("=({})", family.as_ref().map_or("", |f| f.1.as_str()))))) {
        return Ok(None);
    }
    let parts: Option<Vec<String>> = items.iter().map(|x| interval.as_ref().map_or_else(|| put(body, &i, x), |(l, r, _)| put(r, l, x))).collect();
    let Some(parts) = parts else { return Ok(None) };
    let text = parts.iter().map(|p| if name_of(p).is_some() || p.ends_with(')') && !p.starts_with('(') || p.starts_with(['⦃', '[']) || super::named_intervals::as_set(p).is_some() { p.clone() } else { format!("({p})") }).collect::<Vec<_>>().join("×");
    // 区間どうしの直積だけの行は、画面が \prod_{i=1}^{2} を開いた形と同じに
    if interval.is_some() && before.is_empty() && after.is_empty() && parts.len() > 1 {
        let point = if parts.len() == 2 { "(x,y)" } else { "(x,y,z)" };
        return Ok(Some(format!("⦃{point}∣{point}∈{text}⦄")));
    }
    Ok(Some(format!("{}{text}{}", &line[..from], &rest[stop..])))
}

/// 集合の条件の中の、並べた添字を動く ∀・∃
fn conditions(line: &str, sheet: &Sheet) -> Option<String> {
    let mut out = line.to_string();
    let mut at = 0;
    let mut hit = false;
    while let Some((from, all)) = [("@forall(", true), ("@exists(", false)].iter().filter_map(|(h, a)| Some((out[at..].find(h)? + at, *a))).min() {
        let open = from + "@forall".len();
        at = open;
        // 集合の中だけ（文の行の ∀ は、今までの道）
        let inside = out[..from].matches('⦃').count() > out[..from].matches('⦄').count();
        let Some(end) = matching(&out[open..]).map(|e| open + e).filter(|_| inside) else { continue };
        let Some((i, items)) = out[open + 1..end].split_once('∈').filter(|(_, s)| name_of(bare(s)).is_some() || bare(s) == "∅").and_then(|_| range(&out[open + 1..end], sheet)) else { continue };
        // 量化の中身は、囲む括弧の終わりまで
        let rest = &out[end + 1..];
        let mut depth = 0i32;
        let stop = rest.char_indices().find(|(_, c)| {
            depth += i32::from("([⦃{".contains(*c)) - i32::from(")]⦄}".contains(*c));
            depth < 0
        });
        let stop = stop.map_or(rest.len(), |p| p.0);
        let body = rest[..stop].trim();
        // 族の番号 A_(i)・A_(1,i) に使う文字だけ（開集合を動く ∀U∈T・元を動く ∀y∈S は、今までの道）
        let index = body.match_indices("_(").any(|(k, _)| matching(&body[k + 1..]).is_some_and(|e| crate::views::set_of_sets::split(&body[k + 2..k + 1 + e], |c| c == ',').iter().any(|t| t.trim() == i.trim())));
        if !index || items.iter().any(|t| t.contains(['⦃', '∅'])) {
            continue;
        }
        let Some(parts) = items.iter().map(|x| put(body, &i, x).map(|t| format!("({t})"))).collect::<Option<Vec<_>>>() else { continue };
        let new = if parts.is_empty() { if all { "0=0".to_string() } else { "0=1".into() } } else { parts.join(if all { "∧" } else { "∨" }) };
        let new = format!("({new})");
        out.replace_range(from..end + 1 + stop, &new);
        hit = true;
        at = from;
    }
    hit.then_some(out)
}

/// 後ろに書いた外の集合 `⋂… (X の中で )`・`⋂… in X`
fn within(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let b = first(line, 0).filter(|b| b.from == 0 && !b.union)?;
    let after: String = line[b.to..].chars().filter(|c| !c.is_whitespace()).collect();
    let set = after
        .strip_prefix(['(', '（'])
        .and_then(|t| t.strip_suffix([')', '）']))
        .and_then(|t| t.strip_suffix("の中で").or_else(|| t.strip_suffix("の部分集合として")).or_else(|| t.strip_prefix("in")))
        .or_else(|| after.strip_prefix("in"))?;
    let set = set.trim();
    if set.is_empty() || name_of(set).is_none() && !set.starts_with(['⦃', '[', 'ℝ', '(']) {
        return None;
    }
    // 添字が並べた集合のときだけ
    let parts = b.range.split("<=").collect::<Vec<_>>();
    let empty = match parts[..] {
        [a, _, z] => a.trim().parse::<i64>().ok()? > z.trim().parse::<i64>().ok()?,
        _ => range(b.range, sheet)?.1.is_empty(),
    };
    if empty {
        notes.push(format!("添字の集合が空なので、{} の中の ⋂ は {0} の全体（どの Aᵢ にも入る、という条件が 1 つもありません）", crate::views::set_of_sets::quoted(set)));
        return Some(set.to_string());
    }
    Some(format!("{set}∩ {}", &line[..b.to]))
}

/// 外の集合だけが残った行 `X`・`X∩ X` を、数直線の集合の内包 `⦃x∣x∈X⦄` に（名前だけの行は、点や縦の線の図になる）
fn alone(text: &str, sheet: &Sheet) -> Option<String> {
    let parts = crate::views::set_of_sets::split(bare(text), |c| c == '∩');
    let n = name_of(parts.first()?.trim()).filter(|n| parts.iter().all(|p| name_of(p.trim()).as_ref() == Some(n)))?;
    let right = sheet.lines.iter().find_map(|l| l.split_once('=').filter(|(h, _)| name_of(h).as_ref() == Some(&n)).map(|p| p.1.trim()))?;
    // 数直線の集合だけ（平面の点の集合は、今までの道）
    let t = bare(right);
    let line = match crate::views::set_of_sets::braced(t) {
        Some(i) => !i.trim_start().starts_with('('),
        None => super::named_intervals::as_set(t).is_some(),
    };
    line.then(|| format!("⦃x∣x∈{n}⦄"))
}

/// 区間に決めた名前 `X=[0,1]` を集合に（保存した行では、数の並びと読まれる）
pub(super) fn sets_named(text: String, sheet: &Sheet) -> String {
    let text = alone(&text, sheet).unwrap_or(text);
    let Some((t, used)) = super::named_intervals::opened(&text, &sheet.lines) else { return text };
    super::depends(&t, used);
    t
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if line.contains("@prodset(") {
        if let Some(t) = products(line, sheet, notes)? {
            return Ok(Some(t));
        }
    }
    if line.contains('⦃') && (line.contains("@forall(") || line.contains("@exists(")) {
        if let Some(t) = conditions(line, sheet) {
            return Ok(Some(sets_named(t, sheet)));
        }
    }
    if line.starts_with("@bigcap(") && (line.contains('中') || line.contains("in")) {
        return Ok(within(line, sheet, notes).map(|t| sets_named(t, sheet)));
    }
    Ok(None)
}
