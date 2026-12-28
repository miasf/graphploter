//! 順序と履歴の展開の、教科書の書き方。
//!
//! | 書き方 | 直した文 |
//! |---|---|
//! | $S^{12}(X)$・$S^{1}(X*Y)$（S を決めていなくて、X・Y が道のとき） | `@iterint(X,1,X,2)`・`@iterint({concat}(X,Y),1)` |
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
        let alone = chars[k] == 'S' && (k == 0 || !(chars[k - 1].is_alphanumeric() || matches!(chars[k - 1], '_' | '{')));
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

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if line.contains("S^") && !given(sheet, "S") && !sheet.functions().contains_key("S") && !sheet.params.contains_key("S") {
        if let Some(t) = words(line, sheet) {
            notes.push("S の肩の番号は、道の反復積分（S¹² は ∫_{s<t} dX¹ dX²。早い時刻から）と読みました".into());
            return Ok(Some(t));
        }
    }
    if let Some(t) = crate::views::histories::orders::read(line) {
        notes.push("… の先は、積分を 1 回ずつ増やした A(s₁)A(s₂)⋯（後の時刻が左）の級数です。A が範囲で有界なら必ず 1 つの値に近づき、その値は積の積分と同じです".into());
        return Ok(Some(t));
    }
    Ok(None)
}
