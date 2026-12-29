//! 写像の値で決めた関係 $x\sim y\iff q(x)=q(y)$ の商 $X/{\sim}$。
//!
//! 類は $q$ のファイバー $q^{-1}(y)$ なので、$X/{\sim}$ は $q$ の像 $q(X)$ と同じ集まり（$[x]\mapsto q(x)$ が 1 対 1）。
//!
//! - $X$ が並べた集合で、$q(x)=\dots$ の行があれば、今までの商の道が類を並べる
//! - $q(1)=5$ のように値を並べた行なら、値の同じ元の組を並べた関係にして、同じ道に渡す
//! - $X$ が区間・$\mathbb R$ なら、像 $q(X)$ の行にする
//! - $X$ の元か $q$ の値の行が無ければ、分かること（像と 1 対 1）と、足りない行を言う（`views/infinite_topology/quotients.rs`）

use super::{Read, Sheet};
use crate::views::quotient::FINITE;
use crate::views::set_of_sets::{bare, braced, matching, name_of, split};

/// 答えだけを出す行の頭（`@kernel(X;q;足りないもの)`）
pub(crate) const KERNEL: &str = "@kernel(";

/// 関係の行 `x∼y⇔q(x)=q(y)` の、関係の記号と q
fn kernel(line: &str) -> Option<(String, String)> {
    let line = line.replacen(":⇔", "⇔", 1);
    let (_, right) = line.split_once('⇔')?;
    let (sign, x, y, _) = crate::parser::relation_head(&line)?;
    let ([x], [y]) = (x.as_slice(), y.as_slice()) else { return None };
    let t: String = bare(right).chars().filter(|c| !c.is_whitespace()).collect();
    let (l, r) = t.split_once('=')?;
    let (q, _) = l.split_once('(')?;
    let same = |a: &str, b: &str| l == format!("{q}({a})") && r == format!("{q}({b})");
    // 決めて使う写像の名前だけ（abs・ノルムなどの決まった関数の関係は、前からあるはり合わせの道）
    let letter = q.chars().count() == 1 || q.starts_with('{') || q.contains('_');
    (letter && name_of(q).is_some() && (same(x, y) || same(y, x))).then(|| (sign, q.to_string()))
}

/// 商の文 `X/(∼)`・`X/∼` の X
fn carrier<'a>(text: &'a str, sign: &str) -> Option<&'a str> {
    let t = bare(text);
    let x = t.strip_suffix(&format!("({sign})")).or_else(|| t.strip_suffix(sign))?.trim_end().strip_suffix('/')?.trim();
    (!x.is_empty() && !x.contains(['=', '∣', '∈'])).then_some(x)
}

/// 名前か、その場の集合の、右辺
fn right<'a>(x: &'a str, sheet: &'a Sheet) -> Option<&'a str> {
    match name_of(bare(x)).filter(|n| n != "ℝ") {
        Some(n) => sheet.lines.iter().find_map(|l| l.split_once('=').filter(|(h, _)| name_of(h).as_ref() == Some(&n)).map(|p| p.1.trim())),
        None => Some(x),
    }
}

/// 元を並べた集合の元
fn items(text: &str) -> Option<Vec<String>> {
    let inner = braced(bare(text))?;
    (!inner.contains(['∣', '…', '⦃'])).then(|| split(inner, |c| c == ',').into_iter().map(|t| t.trim().to_string()).collect())
}

/// 数直線の区間・ℝ の、集合と読める文
fn interval(text: &str) -> Option<String> {
    let t = bare(text);
    let ends = t.starts_with(['[', '(']) && t.ends_with([']', ')']) && matching(t) == Some(t.len() - 1) && split(&t[1..t.len() - 1], |c| c == ',').len() == 2;
    if ends {
        return Some(format!("⦃x∣x∈({t})⦄"));
    }
    (t == "ℝ" || braced(t).is_some_and(|i| i.contains('∣'))).then(|| t.to_string())
}

/// q の値の表 `q(1)=5`
fn values(q: &str, sheet: &Sheet) -> Vec<(String, String)> {
    sheet.lines.iter().flat_map(|l| split(l, |c| c == ',')).filter_map(|l| {
        let (h, v) = l.split_once('=')?;
        let key = h.trim().strip_prefix(q)?.strip_prefix('(')?.strip_suffix(')')?;
        Some((bare(key).to_string(), v.trim().to_string()))
    }).collect()
}

fn same(a: &str, b: &str) -> bool {
    let tight = |t: &str| t.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    let of = |t: &str| super::padic::parsed(t).and_then(|e| super::padic::value(&e, &|_| None).ok()?);
    tight(a) == tight(b) || of(a).zip(of(b)).is_some_and(|(a, b)| a == b)
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !sheet.lines.iter().any(|l| l.contains('⇔')) {
        return Ok(None);
    }
    // 関係の行そのもの: q の行が無ければ、同値関係だということだけを言う
    if let Some((_, q)) = kernel(line) {
        let known = sheet.functions().contains_key(&q) || !values(&q, sheet).is_empty();
        return Ok((!known).then(|| format!("{KERNEL};{q};)")));
    }
    if !line.contains('/') {
        return Ok(None);
    }
    let Some((sign, q)) = sheet.lines.iter().find_map(|l| kernel(l).filter(|k| line.contains(&format!("/({})", k.0)) || line.contains(&format!("/{}", k.0)))) else { return Ok(None) };
    // 全体が商の行と、その個数 |X/∼|
    let (x, count) = match carrier(line, &sign) {
        Some(x) => (x, false),
        None => match line.trim().strip_prefix("abs(").and_then(|t| t.strip_suffix(')')).and_then(|t| carrier(t, &sign)) {
            Some(x) => (x, true),
            None => return Ok(None),
        },
    };
    let ruled = sheet.functions().contains_key(&q);
    let table = values(&q, sheet);
    let set = right(x, sheet);
    let declared = sheet.lines.iter().any(|l| crate::views::mappings::declaration(l).is_some_and(|d| d.name == q));
    let list = set.and_then(items);
    let used = |out: &str| {
        super::depends(out, name_of(bare(x)).into_iter().chain(name_of(&q)).collect());
    };
    // 値の表: 値の同じ元の組を並べる
    if let (Some(list), false) = (&list, ruled) {
        let of = |e: &String| table.iter().find(|t| same(&t.0, e)).map(|t| t.1.clone());
        let v: Vec<Option<String>> = list.iter().map(of).collect();
        let missing: Vec<&str> = list.iter().zip(&v).filter(|p| p.1.is_none()).map(|p| p.0.as_str()).collect();
        if missing.is_empty() {
            let v: Vec<String> = v.into_iter().flatten().collect();
            // 同じ値かが字だけで決まるのは、分数と、決めていない文字の元（√4 と 2 を違う値と言わない）
            let plain = |t: &String| super::padic::parsed(t).and_then(|e| super::padic::value(&e, &|_| None).ok()?).is_some() || t.chars().count() == 1 && t.starts_with(char::is_alphabetic) && !sheet.params.contains_key(t);
            if !v.iter().all(plain) {
                return Ok(Some(format!("{KERNEL}{};{q};{q} の値を、分数か、元の文字で書いた行)", bare(x))));
            }
            let pairs: Vec<String> = (0..list.len()).flat_map(|i| (0..list.len()).map(move |j| (i, j))).filter(|(i, j)| same(&v[*i], &v[*j])).map(|(i, j)| format!("({},{})", list[i], list[j])).collect();
            let text = format!("({FINITE}{},⦃{}⦄))", bare(x), pairs.join(","));
            notes.push(format!("類は、{q} の値が同じ元の集まり。商は、{q} の像と同じ集まりです（類の数は、値の種類の数）"));
            let out = if count { format!("abs({text})") } else { text };
            used(&out);
            return Ok(Some(out));
        }
        let lack = if missing.len() == list.len() { format!("{q}(x)=… か、元ごとの値 {q}({})=… の行", list[0]) } else { missing.iter().map(|m| format!("{q}({m})")).collect::<Vec<_>>().join("・") + " の値の行" };
        return Ok(Some(format!("{KERNEL}{};{q};{lack})", bare(x))));
    }
    if list.is_some() && ruled {
        return Ok(None);
    }
    if let (Some(t), true) = (set.and_then(interval), ruled) {
        // 前からある商（x∼−x など）の書き方のまま読めるものは、関係に q の式が無いので、ここでは像にする
        notes.push(format!("類は、{q} の値が同じ点の集まり。[x] ↦ {q}(x) が 1 対 1 なので、商は {q} の像 {q}({}) と同じ集まりです", bare(x)));
        let out = if count { format!("abs({q}({t}))") } else { format!("{q}({t})") };
        used(&out);
        return Ok(Some(out));
    }
    // 足りない行
    let mut lack = Vec::new();
    if set.is_none() {
        lack.push(format!("{} の元（{0}={{…}}）の行", bare(x)));
    }
    if !ruled && table.is_empty() {
        lack.push(format!("{q} の値（{q}(x)=…）の行"));
    }
    if lack.is_empty() && !declared {
        return Ok(None);
    }
    let lack = if lack.is_empty() { format!("{} が、並べた有限集合か区間であること", bare(x)) } else { lack.join("と、") };
    Ok(Some(format!("{KERNEL}{};{q};{lack})", bare(x))))
}
