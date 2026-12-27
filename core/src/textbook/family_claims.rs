//! 番号つきの関数 $F_n(x)=x^n$ を決めた後の、値の主張 $F_n(1)=1$・$F_n(0)\ge0$。
//!
//! 左辺が `F_(n)(1)` の行は、定義の行と同じ形の始まりなので、前は $F_n$ の 2 つ目の定義と読まれて、どの段も決まらなくなっていた。
//! 引数が文字だけで書いてある定義の行が別にあれば、数や式を引数にした行は主張。段の値を定義の式に開いて、
//!
//! - 番号のスライダーがあれば、その番号の文（$1^n=1$ の $n=3$）
//! - 無ければ、どの番号でも成り立つかの文 $\forall n\in\mathbb N\ (1^n=1)$
//! - 前の段から決める列 $F_{n+1}(x)=1+\int_0^xF_n$ は、初めの段の文と、$F_n(0)$ に主張の右辺を入れて 1 段進めた文の「かつ」（数学的帰納法）。
//!   1 段進めた式に前の段が残れば（その点だけでは決まらない列）、そのまま断る
//!
//! に直す。集合の族の 1 つ $H_3=\{1,2,3\}$（$H_n$ を決めてあるとき）も、2 つ目の定義でなく等しさの主張

use super::{Read, Sheet};
use crate::generic::body::written;
use crate::views::set_of_sets::{matching, name_of, outside, split};

/// 番号つきの呼び出し `F_(n+1)(x, y)` 1 つ
struct Call {
    name: String,
    index: String,
    args: Vec<String>,
    /// 文の中の終わり（バイト）
    end: usize,
}

/// `text` の `at`（名前の始まり）から始まる呼び出し
fn call(text: &str, at: usize) -> Option<Call> {
    let rest = &text[at..];
    let sub = rest.find("_(")?;
    let name = name_of(&rest[..sub])?;
    let close = sub + 1 + matching(&rest[sub + 1..])?;
    let index = rest[sub + 2..close].trim().to_string();
    let gap = rest[close + 1..].len() - rest[close + 1..].trim_start().len();
    let open = close + 1 + gap;
    rest[open..].starts_with('(').then_some(())?;
    let end = open + matching(&rest[open..])?;
    Some(Call { name, index, args: split(&rest[open + 1..end], |c| c == ',').into_iter().map(String::from).collect(), end: at + end + 1 })
}

/// 番号の文字 1 つと、足す数
fn step(index: &str) -> Option<(char, i64)> {
    let mut c = index.chars();
    let v = c.next().filter(|c| c.is_ascii_lowercase() && *c >= 'i' && *c <= 'q')?;
    let more = c.as_str().trim();
    let shift = if more.is_empty() { 0 } else { more.replace(' ', "").parse::<i64>().ok()? };
    Some((v, shift))
}

/// 引数が、互いに違う文字だけか（定義の行の形）
fn plain(c: &Call) -> bool {
    let names: Option<Vec<String>> = c.args.iter().map(|a| name_of(a)).collect();
    names.is_some_and(|v| v.iter().enumerate().all(|(k, n)| !v[..k].contains(n)) && !v.iter().any(|n| *n == c.index))
}

/// 定義の行 `F_(n+1)(x)=…`
struct Rule {
    call: Call,
    body: String,
}

fn rules(name: &str, sheet: &Sheet) -> Vec<Rule> {
    let mut out: Vec<Rule> = Vec::new();
    for l in &sheet.lines {
        let Some((at, _)) = outside(l, |c| c == '=').first().copied() else { continue };
        let head = l[..at].trim_end();
        let start = head.len() - head.trim_start().len();
        // 番号が数の段 F_0(x)
        let first = || {
            let open = head.find('(')?;
            let h = name_of(&head[..open])?;
            let m = h.trim_end_matches(|c: char| c.is_ascii_digit()).len();
            let (n, k) = (h[..m].trim_end_matches('_').to_string(), h[m..].to_string());
            (!k.is_empty() && matching(&head[open..]) == Some(head.len() - open - 1)).then(|| Call { name: n, index: k, args: split(&head[open + 1..head.len() - 1], |c| c == ',').into_iter().map(String::from).collect(), end: head.len() })
        };
        let Some(c) = call(head, start).filter(|c| c.end == head.len()).or_else(first) else { continue };
        let body = l[at + '='.len_utf8()..].trim().to_string();
        if c.name == name && plain(&c) && !out.iter().any(|r| r.call.index == c.index && r.body == body) {
            out.push(Rule { call: c, body });
        }
    }
    out
}

/// `text` の中の名前（文字の並びとして）を、文に替える
fn put(text: &str, from: &str, to: &str) -> Option<String> {
    let s = crate::generic::Scan::new(text)?;
    let (mut out, mut at) = (String::new(), 0);
    for k in s.uses(from) {
        out.push_str(&s.chars(at, s.start(k)));
        out.push_str(&format!("({to})"));
        at = s.end(k);
    }
    Some(out + &s.chars(at, s.len()))
}

/// `text` の中の `name` の呼び出しを、`open` の返す文に
fn replaced(text: &str, name: &str, open: &dyn Fn(&Call) -> Option<String>) -> Option<String> {
    let head = format!("{}_(", written(name));
    let (mut out, mut from) = (String::new(), 0);
    while let Some(at) = text[from..].find(&head).map(|k| k + from) {
        if text[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_') {
            out.push_str(&text[from..at + head.len()]);
            from = at + head.len();
            continue;
        }
        let c = call(text, at)?;
        out.push_str(&text[from..at]);
        out.push_str(&format!("({})", open(&c)?));
        from = c.end;
    }
    Some(out + &text[from..])
}

/// 書いてある式の決まる段の値（定義の右辺に、番号と引数を入れたもの）
fn opened(r: &Rule, c: &Call) -> Option<String> {
    let (v, shift) = step(&r.call.index)?;
    (r.call.args.len() == c.args.len()).then_some(())?;
    let mut body = r.body.clone();
    // 引数の文字を仮の名前にしてから入れる（引数どうしが混ざらない）
    for (k, a) in r.call.args.iter().enumerate() {
        body = put(&body, &name_of(a)?, &format!("{{claimarg{}}}", char::from(b'a' + k as u8)))?;
    }
    let index = match shift {
        0 => c.index.clone(),
        s if s > 0 => format!("{}-{s}", c.index),
        s => format!("{}+{}", c.index, -s),
    };
    body = put(&body, &v.to_string(), &index)?;
    for (k, a) in c.args.iter().enumerate() {
        body = put(&body, &format!("claimarg{}", char::from(b'a' + k as u8)), a)?;
    }
    Some(body)
}

/// 端の等しい積分 `@int(t,0,(0))(…)` を 0 に
fn empty_integrals(text: &str) -> String {
    let mut out = text.to_string();
    let mut from = 0;
    while let Some(at) = out[from..].find("@int(").map(|k| k + from) {
        let open = at + "@int".len();
        from = open;
        let Some(end) = matching(&out[open..]).map(|e| open + e) else { break };
        let ends: Vec<String> = split(&out[open + 1..end], |c| c == ',').iter().skip(1).map(|e| crate::views::set_of_sets::bare(e).to_string()).collect();
        let body = end + 1 + (out[end + 1..].len() - out[end + 1..].trim_start().len());
        let Some(close) = matching(&out[body..]).filter(|_| out[body..].starts_with('(')).map(|e| body + e) else { break };
        if matches!(ends.as_slice(), [a, b] if a == b) {
            out.replace_range(at..=close, "(0)");
            from = at;
        }
    }
    out
}

/// 番号の値が決まっていない主張の注
const EVERY: &str = "n は、すべての自然数と読みました";

/// ∀・∃ で終わりの無い番号を動かす文の中の、段の値 `F_(n)(1)` を開く（前は、番号ごとに段を作って比べていて、終わらなかった）
fn statement(line: &str, sheet: &Sheet) -> Option<String> {
    let line = line.trim();
    let at = ["@forall(", "@exists("].iter().find_map(|q| line.strip_prefix(q).map(|_| q.len() - 1))?;
    let end = at + matching(&line[at..])?;
    let (v, over) = line[at + 1..end].split_once('∈')?;
    let v = v.trim();
    (over.trim() == "ℕ" || over.contains("∞)")).then_some(())?;
    let mut now = line.to_string();
    let mut hit = false;
    // 中の呼び出しの名前ごとに
    for l in &sheet.lines {
        let Some(c) = call(l.trim(), 0).filter(plain) else { continue };
        let Some(r) = rules(&c.name, sheet).into_iter().find(|r| step(&r.call.index).is_some() && !r.body.contains(&format!("{}_", written(&c.name)))) else { continue };
        if !now.contains(&format!("{}_({v}", written(&c.name))) {
            continue;
        }
        now = replaced(&now, &c.name, &|c| opened(&r, c))?;
        hit = true;
    }
    hit.then_some(now)
}

/// 番号の決まっていない数列の不等式 `a_(n)>=n` を、どの番号でも、の文に
fn sequence(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let line = line.trim();
    let open = line.find("_(")?;
    let name = name_of(&line[..open])?;
    let close = open + 1 + matching(&line[open + 1..])?;
    let n = line[open + 2..close].trim();
    (n.len() == 1 && step(n).is_some() && !sheet.params.contains_key(n)).then_some(())?;
    let normal = line.replace("<=", "≤").replace(">=", "≥");
    let signs = outside(&normal, |c| "=≠<>≤≥,∧∨⇒⇔∈∣".contains(c));
    let [(_, c)] = signs.as_slice() else { return None };
    // = は、漸化式・一般項の定義とも読める
    ("≠<>≤≥".contains(*c) && line[close + 1..].trim_start().starts_with(['<', '>', '≠', '≤', '≥'])).then_some(())?;
    let defined = sheet.lines.iter().any(|l| l.trim() != line && outside(l, |c| c == '=').first().is_some_and(|(k, _)| l[..*k].split_once("_(").is_some_and(|(b, _)| name_of(b).as_deref() == Some(&name)) && !l[..*k].contains(")(")));
    let known = crate::generic::Scan::new(line)?.names().iter().all(|m| m == n || *m == name || sheet.params.contains_key(m) || right_of(m, sheet).is_some());
    (defined && known).then(|| {
        notes.push(EVERY.replace('n', n));
        format!("@forall({n}∈ℕ) ({line})")
    })
}

const SIGNS: &str = "=≠<>≤≥";

/// 主張の行 `F_(n)(1)=1` を、段の値を開いた文に
fn claim(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let line = line.trim();
    let c = call(line, 0)?;
    let (v, shift) = step(&c.index)?;
    // 項ごとの関係 `F_(n)(1)=1, F_(n)(0)=0`
    let items = split(line, |c| c == ',');
    let normal = |t: &str| t.replace("<=", "≤").replace(">=", "≥");
    if items.iter().any(|t| outside(&normal(t), |c| SIGNS.contains(c)).is_empty()) || !outside(line, |c| "∧∨⇒⇔∈∣".contains(c)).is_empty() {
        return None;
    }
    let known = rules(&c.name, sheet);
    let explicit = known.iter().find(|r| step(&r.call.index).is_some() && !r.body.contains(&format!("{}_", written(&c.name))));
    // 引数が文字だけの行は、定義か関数の等式
    if plain(&c) || known.is_empty() {
        return None;
    }
    let n = v.to_string();
    let all: Vec<&String> = c.args.iter().collect();
    let letters = |t: &str| crate::generic::Scan::new(t).map(|s| s.names());
    // 引数と右辺に、番号のほかの決まっていない文字があれば、方程式かもしれない
    let free = |t: &str| letters(t).is_none_or(|v| v.iter().any(|m| *m != n && !sheet.params.contains_key(m) && right_of(m, sheet).is_none() && m != &c.name && !matches!(m.as_str(), "e" | "i")));
    if all.iter().any(|a| free(a)) {
        return None;
    }
    let slider = sheet.params.contains_key(&n);
    if let Some(r) = explicit {
        let text = replaced(line, &c.name, &|c| opened(r, c))?;
        if letters(&text).is_none_or(|v| v.iter().any(|m| m.starts_with("claimarg"))) || free(&text) {
            return None;
        }
        let items: Vec<String> = split(&text, |c| c == ',').into_iter().map(String::from).collect();
        if slider {
            return Some(items.join(", "));
        }
        notes.push(EVERY.replace('n', &n));
        let body = if items.len() == 1 { items[0].clone() } else { items.iter().map(|t| format!("({t})")).collect::<Vec<_>>().join("∧") };
        return Some(format!("@forall({n}∈ℕ) ({body})"));
    }
    // 前の段から決める列
    if slider || shift != 0 || items.len() != 1 {
        return None;
    }
    let next = known.iter().find(|r| step(&r.call.index).is_some_and(|(_, s)| s == 1))?;
    let first = known.iter().filter_map(|r| Some((r.call.index.parse::<i64>().ok()?, r))).min_by_key(|r| r.0)?;
    (step(&next.call.index)?.0 == v).then_some(())?;
    let t = normal(line);
    let signs = outside(&t, |c| SIGNS.contains(c));
    let [(at, '=')] = signs.as_slice() else { return None };
    (t[..*at].trim_end().len() == c.end).then_some(())?;
    let value = t[at + 1..].trim();
    if free(value) || value.contains(&format!("{}_", written(&c.name))) {
        return None;
    }
    // 1 段進める: F_n(同じ点) は主張の右辺
    let ahead = Call { name: c.name.clone(), index: format!("{n}+1"), args: c.args.clone(), end: 0 };
    let same = |a: &Call| a.args.len() == c.args.len() && a.args.iter().zip(&c.args).all(|(a, b)| crate::views::set_of_sets::bare(a) == crate::views::set_of_sets::bare(b));
    let grown = empty_integrals(&opened(next, &ahead)?).replace(&format!("(({n}+1)-1)"), &n).replace(&format!("({n}+1-1)"), &n);
    let grown = replaced(&grown, &c.name, &|a| (same(a) && a.index.trim_matches(['(', ')']) == n).then(|| value.to_string()))?;
    let start = opened_first(first.1, &c)?;
    let k = first.0;
    let at_first = put(value, &n, &k.to_string())?;
    let later = put(value, &n, &format!("{n}+1"))?;
    notes.push(format!("{} = {k} の値と、{n} 段目で成り立てば次の段でも成り立つことの両方を調べました（数学的帰納法）", n));
    Some(format!("(({start})=({at_first}))∧(@forall({n}∈ℤ∩[{k},∞)) (({grown})=({later})))"))
}

/// 番号が数の段 `F_0(x)=…` の、引数を入れた値
fn opened_first(r: &Rule, c: &Call) -> Option<String> {
    (r.call.args.len() == c.args.len()).then_some(())?;
    r.call.args.iter().zip(&c.args).try_fold(r.body.clone(), |b, (a, to)| put(&b, &name_of(a)?, to))
}

fn right_of<'a>(name: &str, sheet: &'a Sheet) -> Option<&'a str> {
    super::components::right(name, sheet)
}

/// 集合の族の 1 つを左に書いた `H_3=(⦃1,2,3⦄)` を、等しさの主張に
fn member(line: &str, sheet: &Sheet) -> Option<String> {
    let (at, _) = outside(line, |c| c == '=').first().copied()?;
    let (left, right) = (line[..at].trim(), line[at + 1..].trim());
    let name = name_of(left)?;
    let base = name.trim_end_matches(|c: char| c.is_ascii_digit());
    let number = &name[base.len()..];
    if number.is_empty() || base.is_empty() || sheet.params.contains_key(&name) || !right.contains(['⦃', '∅']) && !right.starts_with("([") {
        return None;
    }
    let base = base.trim_end_matches('_');
    let family = sheet.lines.iter().any(|l| {
        outside(l, |c| c == '=').first().is_some_and(|(k, _)| {
            let h = l[..*k].trim();
            h.split_once("_(").is_some_and(|(b, i)| name_of(b).as_deref() == Some(base) && step(i.trim_end_matches(')')).is_some_and(|s| s.1 == 0)) && l[k + 1..].contains(['⦃', '['])
        })
    });
    // 左辺が名前だけだと定義に見えるので、同じ集合の A∪A と書く
    family.then(|| format!("{left}∪{left}={right}"))
}

/// 前の項から決める数列 `a_(n+1)=2a_(n)` か
pub(super) fn recursive(name: &str, sheet: &Sheet) -> bool {
    let head = format!("{}_(", written(name));
    sheet.lines.iter().any(|l| {
        outside(l, |c| c == '=').first().is_some_and(|(k, _)| {
            let (h, body) = (l[..*k].trim(), &l[k + 1..]);
            h.strip_prefix(head.as_str()).and_then(|v| v.strip_suffix(')')).and_then(step).is_some_and(|s| s.1 > 0) && body.contains(&head) && outside(body, |c| c == ',').is_empty()
        })
    })
}

/// 数列の一般項 `a_(j)=j^(2)` の、番号 `i` を入れた値の文。前の項から決める数列は None
pub(super) fn term(name: &str, i: &str, sheet: &Sheet) -> Option<String> {
    let mut found: Vec<String> = Vec::new();
    for l in &sheet.lines {
        let Some((at, _)) = outside(l, |c| c == '=').first().copied() else { continue };
        let head = l[..at].trim();
        let Some((b, v)) = head.split_once("_(").filter(|(b, _)| name_of(b).as_deref() == Some(name)) else { continue };
        let v = v.strip_suffix(')').filter(|v| step(v).is_some_and(|s| s.1 == 0))?.trim();
        let body = l[at + 1..].trim();
        // 点の列・場合分け（範囲つきの番号）は、番号を並べる道が読む
        if body.contains(&format!("{b}_")) || !outside(body, |c| "=,<>≤≥∈∣".contains(c)).is_empty() || body.contains(['@', ';', '⟦']) || super::components::tuple(body).is_some() {
            return None;
        }
        found.push(put(body, v, i)?);
    }
    found.sort();
    found.dedup();
    if let [one] = found.as_slice() { Some(format!("({one})")) } else { None }
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if line.contains("_(") {
        if let Some(t) = claim(line, sheet, notes) {
            return Ok(Some(t));
        }
        notes.clear();
        if let Some(t) = statement(line, sheet).or_else(|| sequence(line, sheet, notes)) {
            return Ok(Some(t));
        }
    }
    Ok(member(line, sheet))
}
