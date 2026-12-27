//! 点を 1 文字で書いた $x\in\{0,1\}^n$ の、範囲を省いた成分の番号: $\max_ix_i$・$\sum_ix_i$・$\sum x_i$・$\prod_ix_i$・$\exists i,\ x_i=1$・$\{i\mid x_i=1\}$。
//!
//! 番号 $i$ が成分 $x_i$ の番号に使われていて、$x$ の成分の数が書いてあること（$x\in S^n$・直積・名前の集合・決めたベクトル $x=(1,2,3)$）から分かれば、
//! 範囲は $1\le i\le n$。範囲を書いた形に直すので、値・条件・個数は、範囲を書いた行と同じ道が読む。数は `n` の字のまま入れる（スライダーで動く）。
//!
//! 直積の上の最大 $\max_{x\in(-1,1)^n}\sum_ix_i$ は、選んだ元の最大 `@choicemax(x∈⦃x∣…⦄)` に（[`crate::views::choice`] が多面体の上の最大として読む）。
//!
//! 成分の数が 2 通りに読めるとき・無限のとき（$\mathbb R^{\mathbb N}$）は触らない

use super::{Read, Sheet};
use crate::views::set_of_sets::{bare, braced, matching, name_of, outside, split};

/// 名前の定義をたどる深さ
const DEEP: usize = 16;

/// 範囲を省ける記号の頭と、範囲を書いた形の頭
const HEADS: [(&str, Kind); 9] = [
    ("@sumset", Kind::Sum("@sum")),
    ("@prodset", Kind::Sum("@prod")),
    ("@choicemax", Kind::Best("@max")),
    ("@choicemin", Kind::Best("@min")),
    ("@choicesup", Kind::Best("@max")),
    ("@choiceinf", Kind::Best("@min")),
    ("@forall", Kind::Every),
    ("@exists", Kind::Every),
    ("@unique", Kind::Every),
];

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Sum(&'static str),
    Best(&'static str),
    Every,
}

/// `text` の終わりにある名前の、始まりの位置
pub(super) fn matching_name(text: &str) -> usize {
    if text.ends_with('}') {
        return text.rfind('{').unwrap_or(text.len());
    }
    text.char_indices().rev().take_while(|(_, c)| c.is_alphanumeric() || *c == '_').last().map_or(text.len(), |p| p.0)
}

/// 成分の数の文。数か、字の式
fn total(parts: Vec<String>) -> String {
    match parts.iter().map(|p| p.parse::<usize>().ok()).collect::<Option<Vec<_>>>() {
        Some(v) => v.iter().sum::<usize>().to_string(),
        None => parts.join("+"),
    }
}

/// 名前の定義の右辺（同じ名前が 2 通りに決めてあれば None）
pub(super) fn right<'a>(name: &str, sheet: &'a Sheet) -> Option<&'a str> {
    let mut found: Vec<&str> = sheet
        .lines
        .iter()
        .filter_map(|l| {
            let (at, _) = *outside(l, |c| c == '=').first()?;
            (name_of(&l[..at])? == name).then(|| l[at + 1..].trim())
        })
        .collect();
    found.sort_unstable();
    found.dedup();
    if let [one] = found.as_slice() { Some(*one) } else { None }
}

/// 集合の文 `text` の、点の成分の数
pub(super) fn size(text: &str, sheet: &Sheet, depth: usize) -> Option<String> {
    let t = bare(text);
    if depth > DEEP || t.is_empty() {
        return None;
    }
    if let Some((k, _)) = outside(t, |c| "∪∩∖△".contains(c)).first() {
        return size(&t[..*k], sheet, depth + 1);
    }
    let factors = split(t, |c| c == '×');
    if factors.len() > 1 {
        return factors.iter().map(|f| size(f, sheet, depth + 1)).collect::<Option<Vec<_>>>().map(total);
    }
    if let Some((k, _)) = outside(t, |c| c == '^').last() {
        let n = bare(&t[k + 1..]);
        if n.is_empty() || !n.chars().all(|c| c.is_ascii_alphanumeric() || "+-* _()".contains(c)) {
            return None;
        }
        let each = size(&t[..*k], sheet, depth + 1)?;
        return Some(match (each.parse::<usize>(), n.parse::<usize>()) {
            (Ok(a), Ok(b)) => (a * b).to_string(),
            (Ok(1), _) => n.to_string(),
            _ => format!("({each})*({n})"),
        });
    }
    if let Some(inner) = braced(t) {
        if let Some((k, c)) = outside(inner, |c| c == '∣').first() {
            let (head, cond) = (inner[..*k].trim(), &inner[k + c.len_utf8()..]);
            if let Some(n) = tuple(head) {
                return Some(n.to_string());
            }
            if let Some(n) = name_of(head) {
                // 所属の書いていない {x ∣ x > 0} は、数の集合
                return if cond.contains(&format!("{}∈", crate::generic::body::written(&n))) { bound(cond, &n, sheet, depth + 1) } else { Some("1".into()) };
            }
            // 式の像 {1/n ∣ n ∈ ℕ}: 動く文字がどれも数で、組が無ければ数
            let names = crate::generic::Scan::new(head)?.names();
            let point = |n: &String| cond.contains(&format!("{}∈", crate::generic::body::written(n))) && bound(cond, n, sheet, depth + 1).as_deref() != Some("1") || right(n, sheet).is_some_and(|r| tuple(r).is_some());
            return (!head.contains(',') && !names.iter().any(point)).then(|| "1".into());
        }
        let items = split(inner, |c| c == ',');
        let mut sizes: Vec<usize> = items.iter().map(|i| tuple(i).unwrap_or(1)).collect();
        sizes.dedup();
        return if let [n] = sizes.as_slice() { Some(n.to_string()) } else { None };
    }
    let ends = t.starts_with(['[', '(']) && t.ends_with([']', ')']) && matching(t) == Some(t.len() - 1);
    if ends && split(&t[1..t.len() - 1], |c| c == ',').len() == 2 || ["ℝ", "ℤ", "ℕ", "ℚ", "ℂ"].contains(&t) {
        return Some("1".into());
    }
    let name = name_of(t)?;
    size(right(&name, sheet)?, sheet, depth + 1)
}

/// 組 `(a, b, c)` の成分の数
pub(super) fn tuple(text: &str) -> Option<usize> {
    let t = text.trim();
    (t.starts_with('(') && matching(t) == Some(t.len() - 1)).then(|| split(&t[1..t.len() - 1], |c| c == ',').len()).filter(|n| *n > 1)
}

/// `at` の前が、名前の続き（`max`・`a_x`）でないか
fn starts(text: &str, at: usize) -> bool {
    !text[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_')
}

/// 文の中の所属 `x∈S` から分かる、文字 `x` の成分の数
fn bound(text: &str, x: &str, sheet: &Sheet, depth: usize) -> Option<String> {
    let name = crate::generic::body::written(x);
    let mut found = Vec::new();
    for (k, _) in text.match_indices(&format!("{name}∈")).filter(|(k, _)| starts(text, *k)) {
        let set = &text[k + name.len() + '∈'.len_utf8()..];
        // 囲む括弧の終わりか、次の条件まで
        let mut deep = 0i32;
        let end = set.char_indices().find_map(|(k, c)| {
            deep += i32::from("([{⟦⦃".contains(c));
            if deep == 0 && "∧∨⇒⇔,;∣)]}⦄=".contains(c) {
                return Some(k);
            }
            deep -= i32::from(")]}⟧⦄".contains(c));
            None
        });
        found.push(size(&set[..end.unwrap_or(set.len())], sheet, depth)?);
    }
    // 組の成分 (x,y,z)∈A×B×C の x
    for (k, _) in text.match_indices(")∈") {
        let Some(open) = text[..k].char_indices().rev().scan(1i32, |d, (j, c)| {
            *d += i32::from(")]}⟧⦄".contains(c)) - i32::from("([{⟦⦃".contains(c));
            Some((j, *d))
        }).find(|p| p.1 == 0).map(|p| p.0) else { continue };
        let names = split(&text[open + 1..k], |c| c == ',');
        let Some(at) = names.iter().position(|n| *n == name).filter(|_| names.len() > 1) else { continue };
        let set = scope(&text[k + ")∈".len()..]);
        let set = &set[..outside(set, |c| "∧∨⇒⇔,;∣=".contains(c)).first().map_or(set.len(), |p| p.0)];
        let factors = split(set, |c| c == '×');
        if factors.len() == names.len() {
            found.push(size(factors[at], sheet, depth)?);
        }
    }
    found.sort();
    found.dedup();
    if let [one] = found.as_slice() { Some(one.clone()) } else { None }
}

/// 文字 `x` の成分の数: 行の中の所属か、決めたベクトル `x=(1,2,3)`
fn components(line: &str, x: &str, sheet: &Sheet) -> Option<String> {
    bound(line, x, sheet, 0).or_else(|| tuple(right(x, sheet)?).map(|n| n.to_string())).filter(|n| n != "1")
}

/// `text` の、囲む括弧が閉じる所まで（記号の届く所）
fn scope(text: &str) -> &str {
    let mut deep = 0i32;
    let end = text.char_indices().find_map(|(k, c)| {
        deep += i32::from("([{⟦⦃".contains(c)) - i32::from(")]}⟧⦄".contains(c));
        (deep < 0).then_some(k)
    });
    &text[..end.unwrap_or(text.len())]
}

/// `text` の中で、番号 `i` の付いた成分 $x_i$ の文字
fn indexed(text: &str, i: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for (k, _) in text.match_indices(&format!("_({i})")) {
        let before = &text[..k];
        if let Some(n) = name_of(&text[matching_name(before)..k]) {
            if !out.contains(&n) {
                out.push(n);
            }
        }
    }
    out
}

/// 番号 `i` の動く範囲の終わり: 番号の付いた文字の、成分の数の分かるもの（2 通りあれば None）
fn last(line: &str, body: &str, i: &str, sheet: &Sheet) -> Option<String> {
    let mut found: Vec<String> = indexed(body, i).iter().filter_map(|x| components(line, x, sheet)).collect();
    found.sort();
    found.dedup();
    if let [one] = found.as_slice() { Some(one.clone()) } else { None }
}

/// 番号の文字か
fn letter(text: &str) -> Option<&str> {
    let t = text.trim();
    (t.len() == 1 && t.chars().all(|c| c.is_ascii_lowercase())).then_some(t)
}

/// 範囲を省いた番号 1 つを、範囲を書いた形に
fn ranged(line: &str, sheet: &Sheet) -> Option<String> {
    for (at, _) in line.match_indices('@') {
        let Some((head, kind)) = HEADS.iter().find(|(h, _)| line[at..].strip_prefix(h).is_some_and(|r| r.trim_start().starts_with('('))) else { continue };
        let open = at + head.len() + (line[at + head.len()..].len() - line[at + head.len()..].trim_start().len());
        let Some(end) = matching(&line[open..]).map(|e| open + e) else { continue };
        let inner = &line[open + 1..end];
        let i = match kind {
            Kind::Sum(_) => inner.split_once(';').filter(|(_, c)| c.trim() == "⊤").map(|p| p.0),
            Kind::Best(_) => Some(inner),
            // 範囲を書かない ∀i は、整数の全体として届く
            Kind::Every => Some(inner.split_once('∈').filter(|(_, s)| s.trim() == "ℤ").map_or(inner, |p| p.0)),
        };
        let Some(i) = i.and_then(letter) else { continue };
        let Some(n) = last(line, scope(&line[end + 1..]), i, sheet) else { continue };
        let new = match kind {
            Kind::Sum(op) => format!("{op}({i},1,{n})"),
            Kind::Best(op) => format!("{op}({i}∈ℤ∩[1,{n}])"),
            Kind::Every => format!("{head}({i}∈ℤ∩[1,{n}])"),
        };
        return Some(format!("{}{new}{}", &line[..at], &line[end + 1..]));
    }
    // {i ∣ x_i = 1}
    for (at, open) in line.match_indices('⦃') {
        let Some(end) = matching(&line[at..]).map(|e| at + e) else { continue };
        let inner = &line[at + open.len()..end];
        let Some((k, bar)) = outside(inner, |c| c == '∣').first().copied() else { continue };
        let cond = &inner[k + bar.len_utf8()..];
        let Some(i) = letter(&inner[..k]) else { continue };
        if cond.contains(&format!("{i}∈")) || outside(cond, |c| "<>≤≥".contains(c)).iter().any(|_| split(cond, |c| "<>≤≥=,∧".contains(c)).contains(&i)) {
            continue;
        }
        let Some(n) = last(line, cond, i, sheet) else { continue };
        return Some(format!("{}⦃{i}∣({i}∈ℤ∩[1,{n}])∧({cond})⦄{}", &line[..at], &line[end + '⦄'.len_utf8()..]));
    }
    None
}

/// 番号つきの数列 `a_(j)=…` に決めた名前か（番号は整数）
fn sequence(name: &str, sheet: &Sheet) -> bool {
    sheet.lines.iter().any(|l| {
        outside(l, |c| c == '=').first().is_some_and(|(k, _)| {
            let h = l[..*k].trim();
            h.split_once("_(").is_some_and(|(b, i)| name_of(b).as_deref() == Some(name) && i.strip_suffix(')').is_some_and(|i| i.trim().starts_with(|c: char| ('i'..='q').contains(&c)) && !i.contains(')')))
        })
    })
}

/// 番号の範囲 $1\le i\le3$ の中の整数（端が数かスライダーで、番号だけの条件のとき）
fn listed(cond: &str, i: &str, sheet: &Sheet) -> Option<Vec<i64>> {
    let c = cond.replace("<=", "≤").replace(">=", "≥");
    let signs = outside(bare(&c), |c| "<>≤≥=,∧".contains(c));
    let sides = split(bare(&c), |c| "<>≤≥=,∧".contains(c));
    let ([(_, p), (_, q)], [a, m, b]) = (signs.as_slice(), sides.as_slice()) else { return None };
    (m.trim() == i && "<≤".contains(*p) && "<≤".contains(*q)).then_some(())?;
    let number = |t: &str| t.parse::<f64>().ok().or_else(|| sheet.params.get(t).map(|v| v.re));
    let (a, b) = (number(a.trim())?, number(b.trim())?);
    let first = if *p == '<' { a.floor() + 1.0 } else { a.ceil() };
    let last = if *q == '<' { b.ceil() - 1.0 } else { b.floor() };
    (last - first < 1000.0 && last >= first).then(|| (first as i64..=last as i64).collect())
}

/// 数列の項を並べた集合 $\{a_j\mid1\le j\le3\}$ の番号に、整数という条件を足す（前は、間の実数 $a_{1.5}$ も入る集合と読むことがあった）
///
/// ほかの集合との比べ・所属の行だけ。集合だけの行と定義は、番号を並べる今までの道が読む（場合分け・範囲つきの数列・点の列も）
fn whole(line: &str, sheet: &Sheet) -> Option<String> {
    if outside(line, |c| "=≠⊆⊂⊇⊃⊊⊋∈∉".contains(c)).is_empty() || outside(line, |c| c == '=').first().is_some_and(|(k, _)| name_of(&line[..*k]).is_some()) {
        return None;
    }
    for (at, open) in line.match_indices('⦃') {
        let Some(end) = matching(&line[at..]).map(|e| at + e) else { continue };
        let inner = &line[at + open.len()..end];
        let Some((k, bar)) = outside(inner, |c| c == '∣').first().copied() else { continue };
        let (head, cond) = (&inner[..k], &inner[k + bar.len_utf8()..]);
        for i in ["i", "j", "k", "l", "m", "n", "p", "q"] {
            let owners = indexed(head, i);
            // 番号の範囲を不等式で書いてあり、どの数の番号かは書いていないとき
            let ranged = split(cond, |c| "<>≤≥=,∧".contains(c)).iter().any(|t| bare(t).trim_matches(['(', ')']).trim() == i);
            if owners.is_empty() || !ranged || tuple(head).is_some() || cond.contains('∈') || sheet.params.contains_key(i) || !owners.iter().all(|o| sequence(o, sheet)) {
                continue;
            }
            let out = |head: &str| format!("{}⦃{head}∣({i}∈ℤ)∧({cond})⦄{}", &line[..at], &line[end + '⦄'.len_utf8()..]);
            // 一般項の式に開く（ほかの集合との比べが、番号の式の像として読む）
            let general = owners.iter().try_fold(head.to_string(), |h, o| {
                let call = format!("{}_({i})", crate::generic::body::written(o));
                Some(h.replace(&call, &super::family_claims::term(o, i, sheet)?))
            });
            if let Some(h) = general {
                return Some(out(&h));
            }
            // 前の項から決める数列は、項を並べる
            if !owners.iter().all(|o| super::family_claims::recursive(o, sheet)) {
                continue;
            }
            return listed(cond, i, sheet).map(|ks| {
                let items: Vec<String> = ks.iter().map(|k| head.replace(&format!("_({i})"), &format!("_({k})"))).collect();
                format!("{}(⦃{}⦄){}", &line[..at], items.join(","), &line[end + '⦄'.len_utf8()..])
            });
        }
    }
    None
}

/// 区間の冪の定義 `D=⦃x∣x∈(-1,1)^(n)⦄` の n を、スライダーの値に（定義の表を作る間は、解析器がスライダーの値を引けない）
fn boxes(line: &str, sheet: &Sheet) -> Option<String> {
    let (at, _) = outside(line, |c| c == '=').first().copied()?;
    let inner = braced(line[at + 1..].trim())?;
    let (x, set) = inner.split_once('∣')?;
    let set = set.trim().strip_prefix(x.trim())?.trim_start().strip_prefix('∈')?;
    let (k, _) = outside(set, |c| c == '^').last().copied()?;
    let n = bare(&set[k + 1..]);
    let v = sheet.params.get(n).map(|v| v.re).filter(|v| v.fract() == 0.0 && *v >= 1.0)?;
    let out = format!("{}=⦃{x}∣{x}∈{}^({v})⦄", &line[..at], &set[..k]);
    super::depends(&out, vec![n.to_string()]);
    Some(out)
}

/// 直積の上の最大 `@max(x∈(-1,1)^(n)) …`・`@max(x; x∈(-1,1)×(-1,1)) …x_1…` を、選んだ元の最大に
fn chosen(line: &str, sheet: &Sheet) -> Option<String> {
    for op in ["max", "min", "sup", "inf"] {
        let head = format!("@{op}(");
        for (at, _) in line.match_indices(&head) {
            let open = at + head.len() - 1;
            let Some(end) = matching(&line[open..]).map(|e| open + e) else { continue };
            let inner = &line[open + 1..end];
            let (x, cond) = match inner.split_once(';') {
                Some((x, c)) => (x.trim(), c.trim()),
                None => (inner.split('∈').next().unwrap_or_default().trim(), inner.trim()),
            };
            if name_of(x).is_none() {
                continue;
            }
            // 所属 1 つと、ほかの条件
            let conds = split(cond, |c| c == ',');
            let own = |c: &str| c.strip_prefix(x).map(str::trim_start).and_then(|c| c.strip_prefix('∈')).map(String::from);
            let Some(k) = conds.iter().position(|c| own(c).is_some()) else { continue };
            let Some(set) = own(conds[k]) else { continue };
            if !outside(&set, |c| "∧∨⇒⇔;∣=<>≤≥".contains(c)).is_empty() || size(&set, sheet, 0).is_none_or(|n| n == "1") {
                continue;
            }
            let more: Vec<&str> = conds.iter().enumerate().filter(|(j, _)| *j != k).map(|p| *p.1).collect();
            let given = if more.is_empty() { format!("{x}∈{set}") } else { format!("({x}∈{set})∧({})", more.join(", ")) };
            let body = scope(&line[end + 1..]);
            // 成分を使わない中身（ノルム・内積）は、条件の上の最大の道が読む
            let parts = body.match_indices(&format!("{x}_")).any(|(k, _)| starts(body, k)) || !indexed(body, "i").is_empty();
            if !parts && !cond.contains('^') {
                continue;
            }
            return Some(format!("{} @choice{op}({x}∈⦃{x}∣{given}⦄){}", &line[..at], &line[end + 1..]));
        }
    }
    None
}

pub(super) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    if let Some(t) = boxes(line, sheet) {
        return Ok(Some(t));
    }
    if !line.contains('_') && !line.contains(")^(") || !line.contains(['@', '⦃']) {
        return Ok(None);
    }
    let mut now: Option<String> = None;
    // 1 度に 1 つずつ直す。直した所は範囲があるので、もう当たらない
    while let Some(next) = ranged(now.as_deref().unwrap_or(line), sheet).or_else(|| whole(now.as_deref().unwrap_or(line), sheet)).or_else(|| chosen(now.as_deref().unwrap_or(line), sheet)) {
        now = Some(next);
    }
    Ok(now)
}
