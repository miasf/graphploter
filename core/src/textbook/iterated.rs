//! 順序と履歴の展開の、教科書の書き方。
//!
//! | 書き方 | 直した文 |
//! |---|---|
//! | $S^{12}(X)$・$S^{1}(X*Y)$（S を決めていなくて、X・Y が道のとき） | `@iterint(X,1,X,2)`・`@iterint({concat}(X,Y),1)` |
//! | $S^{12}$（$S^{12}=\int_{s<t}dX^1dX^2$ の行があるとき） | `S_12`（その行は、画面が `S_12=…` にして渡す） |
//! | $y_t=\sum_ih_iu_{t-i}+\cdots$（u が並び `u=[…]` のとき） | `u_(t-i)` を `@pastof(u,t-i)` に（1 番目より前は 0） |
//! | $I+\int_0^tA(s)\,ds+\int_0^t\!\int_0^sA(s)A(r)\,dr\,ds+\cdots$ | `(@pexp(s,0,t)(A(s)))`（[`crate::views::histories::orders::read`]） |
//!
//! 道は、点の並び `X=[(0,0),…]` か、値が点の 1 変数の関数 `X(t)=(…)`。成分の番号は 1 桁ずつ読む（$S^{12}$ は 1 番目と 2 番目）。

use super::{known_names::given, Read, Sheet};

/// 道を決めた行か（点の並びなら真、関数なら偽）
fn path(sheet: &Sheet, name: &str) -> Option<bool> {
    sheet.lines.iter().find_map(|l| {
        let (left, right) = l.split_once('=')?;
        let (left, right) = (left.trim(), right.trim_start());
        let head = left.split('(').next()?.trim();
        if crate::views::unwritten(head) != name && head != name {
            return None;
        }
        let point = |t: &str| crate::views::split_args(t.trim().strip_prefix('(')?.strip_suffix(')')?).filter(|v| v.len() >= 2);
        if head == left {
            let inner = right.trim_end().strip_prefix('[')?.strip_suffix(']')?;
            let first = crate::views::split_args(inner)?.into_iter().next()?;
            return point(&first.text).map(|_| true);
        }
        let args = left.strip_prefix(head)?.trim().strip_prefix('(')?.strip_suffix(')')?;
        if args.contains(',') {
            return None;
        }
        point(&crate::views::split_args(right)?.into_iter().next()?.text).map(|_| false)
    })
}

/// 括弧の中の道の式: `X`・`X*Y`（`∗`・`·` も）
fn path_text(text: &str, sheet: &Sheet) -> Option<String> {
    let names: Vec<&str> = text.split(['*', '∗', '⋆', '·']).map(str::trim).collect();
    let kinds = names.iter().map(|n| path(sheet, n)).collect::<Option<Vec<bool>>>()?;
    match names.as_slice() {
        [one] => Some(one.to_string()),
        many if kinds.iter().all(|k| *k) => Some(format!("{{concat}}({})", many.join(","))),
        _ => None,
    }
}

fn words(line: &str, sheet: &Sheet) -> Option<String> {
    let chars: Vec<char> = line.chars().collect();
    let (mut out, mut from, mut k) = (String::new(), 0, 0);
    while k < chars.len() {
        // 前の数は倍率（2S^(12)）。名前の途中の S だけを除く
        let alone = chars[k] == 'S' && (k == 0 || !(chars[k - 1].is_alphabetic() || matches!(chars[k - 1], '_' | '{')));
        let found = alone.then(|| {
            // S^(12)(X)・S^1(X)
            let at = k + 1;
            if chars.get(at) != Some(&'^') {
                return None;
            }
            let (digits, next): (String, usize) = if chars.get(at + 1) == Some(&'(') {
                let end = crate::views::matching(&chars, at + 1)?;
                (chars[at + 2..end].iter().collect(), end + 1)
            } else {
                (chars.get(at + 1)?.to_string(), at + 2)
            };
            let digits = digits.replace([',', ' '], "");
            if digits.is_empty() || !digits.chars().all(|c| ('1'..='9').contains(&c)) {
                return None;
            }
            // 名前を付けた反復積分
            let named = format!("S_{digits}=");
            if sheet.lines.iter().any(|l| l.replace(' ', "").starts_with(&named) && l.contains("@iterint")) {
                return Some((format!("(S_{digits})"), next));
            }
            let open = (next..chars.len()).find(|j| chars[*j] != ' ')?;
            if chars[open] != '(' {
                return None;
            }
            let end = crate::views::matching(&chars, open)?;
            let inner: String = chars[open + 1..end].iter().collect();
            let p = path_text(&inner, sheet)?;
            Some((format!("(@iterint({}))", digits.chars().map(|d| format!("{p},{d}")).collect::<Vec<_>>().join(",")), end + 1))
        });
        match found.flatten() {
            Some((text, next)) => {
                out.extend(&chars[from..k]);
                out += &text;
                (from, k) = (next, next);
            }
            None => k += 1,
        }
    }
    (from > 0).then(|| {
        out.extend(&chars[from..]);
        out
    })
}

/// 過去の入力の和で決まる行 `y_(t)=…u_(t-i)…` の、並び u の項に、始めより前を 0 とする印を付ける
fn past(line: &str, sheet: &Sheet) -> Option<String> {
    let (left, right) = line.split_once('=')?;
    let (name, letter) = left.trim().strip_suffix(')')?.split_once("_(")?;
    let mark = format!("_({letter}-");
    if letter.is_empty() || !letter.chars().all(char::is_alphabetic) || !right.contains("@sum") || !right.contains(&mark) || right.contains(&format!("{name}_(")) {
        return None;
    }
    // 並びの右辺。座標・媒介変数と同じ字の並び x=[1,2,3] は名前で使えないので、並びのまま写す
    let list = |n: &str| {
        let found = sheet.lines.iter().find_map(|l| l.split_once('=').filter(|(a, b)| a.trim() == n && b.trim_start().starts_with('[') && b.trim_end().ends_with(']')).map(|p| p.1.trim().to_string()))?;
        Some(if matches!(n, "x" | "y" | "z" | "w" | "r" | "s" | "t" | "u" | "v") { (found, true) } else { (n.to_string(), false) })
    };
    let chars: Vec<char> = right.chars().collect();
    let (mut out, mut from, mut k) = (String::new(), 0, 0);
    let head: Vec<char> = mark.chars().collect();
    let mut used = Vec::new();
    while k < chars.len() {
        // 名前 1 文字（か波括弧の名前）の後ろの `_(t-`
        let start = if chars[k] == '}' { (0..k).rev().find(|j| chars[*j] == '{') } else { chars[k].is_alphabetic().then_some(k) };
        let name: Option<String> = start.filter(|_| chars[k + 1..].starts_with(&head)).map(|s| chars[s..=k].iter().collect());
        match (start, name.as_deref().and_then(list), crate::views::matching(&chars, k + 2)) {
            (Some(s), Some((n, copied)), Some(end)) => {
                if copied {
                    used.push(crate::views::unwritten(name.as_deref().unwrap_or_default()));
                }
                out.extend(&chars[from..s]);
                out += &format!("@pastof({n},{})", chars[k + 3..end].iter().collect::<String>());
                (from, k) = (end + 1, end + 1);
            }
            _ => k += 1,
        }
    }
    (from > 0).then(|| {
        out.extend(&chars[from..]);
        let made = format!("{left}={out}");
        if !used.is_empty() {
            super::depends(&made, used);
        }
        made
    })
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if line.contains("S^") && !given(sheet, "S") && !sheet.functions().contains_key("S") && !sheet.params.contains_key("S") {
        if let Some(t) = words(line, sheet) {
            notes.push("S の肩の番号は、道の反復積分（S¹² は ∫_{s<t} dX¹ dX²。早い時刻から）と読みました".into());
            return Ok(Some(t));
        }
    }
    if let Some(t) = past(line, sheet) {
        notes.push("入力の並びの 1 番目より前は 0 としました（過去が無い所の決め方）".into());
        return Ok(Some(t));
    }
    if let Some(t) = crate::views::histories::orders::read(line) {
        notes.push("… の先は、積分を 1 回ずつ増やした A(s₁)A(s₂)⋯（後の時刻が左）の級数です。A が範囲で有界なら必ず 1 つの値に近づき、その値は積の積分と同じです".into());
        return Ok(Some(t));
    }
    Ok(None)
}
