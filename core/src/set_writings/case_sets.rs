//! 場合分けで決めた集合の列 $A_n=\begin{cases}[0,2]&n\text{ が偶数}\\ [1,3]&n\text{ が奇数}\end{cases}$。
//!
//! 場合の条件は「先のほうで周期がある」もの: 偶数・奇数・$n\equiv r\pmod m$・$n=2m$・$n=3k+1$・$(-1)^n=1$・$n\le5$ と、その $\land$・$\lor$・$\lnot$。
//! 番号を周期 $M$ で分けると、$n=Mm+r$ の上ではどの場合かが 1 つに決まるので
//!
//! - $\limsup_nF(n)=\bigcup_r\limsup_mF(Mm+r)$、$\liminf_nF(n)=\bigcap_r\liminf_mF(Mm+r)$
//! - $\bigcup_{n\ge a}F(n)=F(a)\cup\dots\cup\bigcup_r\bigcup_mF(Mm+r)$、$\bigcap$ も同じ
//!
//! と、場合分けの無い式になる（$F$ は $A_n\cap B$ のような式でもよい）。番号によらなければ、その集合そのもの。$\lim$ は、上極限と下極限が同じ集合に
//! なる書き方のときだけその集合で、ほかは今までの道。$A_4$ は、その場合の集合。定義の行は条件で書いた集合 $\{x\mid(x\in[0,2]\land\dots)\lor\dots\}$

use super::{braced, conditions, factor, interval, name_of, placed, tuple, Page, Told};
use crate::eval::Params;
use crate::generic::Scan;
use crate::textbook::index_sets::put;
use crate::views::set_of_sets::{bare, matching, outside, split};

/// 書き並べる番号・周期の、いちばん多い数（超えたら、今までの道）
const MOST: i64 = 512;

/// 場合分けの列
struct Cased {
    name: String,
    letter: String,
    /// 集合と条件（「ほか」は None）
    pieces: Vec<(String, Option<String>)>,
    period: i64,
    /// この番号から先は、周期のとおり
    start: i64,
}

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

fn lcm(a: i64, b: i64) -> i64 {
    a / gcd(a, b).max(1) * b
}

fn number(text: &str, params: &Params) -> Option<f64> {
    crate::equation::eval_constant_with(text, params).ok().map(|v| v.0).filter(|v| v.is_finite())
}

/// 比べ 1 つ `左 記号 右`
fn relation(text: &str) -> Option<(&str, &'static str, &str)> {
    ["<=", ">=", "≤", "≥", "≠", "<", ">", "="].iter().find_map(|m| {
        let (k, _) = *outside(text, |c| m.starts_with(c)).iter().find(|(k, _)| text[*k..].starts_with(m))?;
        Some((text[..k].trim(), *m, text[k + m.len()..].trim()))
    })
}

/// `n=2m+1` の、文字の係数と定数（m はほかで決めていない 1 文字）
fn stepped(text: &str, letter: &str, page: &Page) -> Option<(i64, i64)> {
    let (a, "=", b) = relation(text)? else { return None };
    let right = if bare(a) == letter { b } else if bare(b) == letter { a } else { return None };
    let names = Scan::new(right)?.names();
    let [m] = names.as_slice() else { return None };
    if m == letter || m.chars().count() != 1 || page.params.contains_key(m) || page.right(m).is_some() {
        return None;
    }
    let at = |v: i64| number(&put(right, m, &v.to_string())?, page.params).filter(|v| v.fract() == 0.0 && v.abs() < 1e9).map(|v| v as i64);
    let (c, d, e) = (at(0)?, at(1)?, at(2)?);
    (d != c && e - d == d - c).then_some(((d - c).abs(), c))
}

/// 周期の条件か、番号の大小か
fn shape(cond: &str, letter: &str, page: &Page) -> Option<(i64, i64)> {
    let t = bare(cond);
    if let Some(r) = t.strip_prefix('¬') {
        return shape(r, letter, page);
    }
    let parts = split(t, |c| c == '∨' || c == '∧' || c == ',');
    if parts.len() > 1 {
        return parts.iter().try_fold((1, 0), |(m, s), p| shape(p, letter, page).map(|(a, b)| (lcm(m, a), s.max(b)))).filter(|p| p.0 <= MOST);
    }
    if let Some((step, _)) = stepped(t, letter, page) {
        return Some((step, 0));
    }
    let (a, _, b) = relation(t)?;
    let plain = |t: &str| t.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    let free = |t: &str| Scan::new(t).is_some_and(|s| !s.names().iter().any(|n| n == letter));
    for (own, other) in [(a, b), (b, a)] {
        if !free(other) {
            continue;
        }
        let p = plain(own);
        if p == format!("(-1)^({letter})") {
            return Some((2, 0));
        }
        if bare(own) == letter {
            // その数から先は、どちらかに決まる
            return Some((1, number(other, page.params)?.floor() as i64 + 1));
        }
        if let Some(rest) = p.strip_prefix("mod(").filter(|r| r.ends_with(')')) {
            let [e, m] = split(&rest[..rest.len() - 1], |c| c == ',')[..] else { return None };
            let m = number(m, page.params).filter(|v| v.fract() == 0.0 && *v >= 1.0)? as i64;
            // 中は番号の 1 次式（係数は整数）
            let at = |v: i64| number(&put(e, letter, &v.to_string())?, page.params);
            let (c, d, f) = (at(0)?, at(1)?, at(2)?);
            return ((d - c).fract() == 0.0 && f - d == d - c).then_some((m, 0));
        }
    }
    None
}

/// 番号 n での真偽
fn truth(cond: &str, letter: &str, n: i64, page: &Page) -> Option<bool> {
    let t = bare(cond);
    let ors = split(t, |c| c == '∨');
    if ors.len() > 1 {
        return ors.iter().try_fold(false, |a, p| truth(p, letter, n, page).map(|b| a || b));
    }
    let ands = split(t, |c| c == '∧' || c == ',');
    if ands.len() > 1 {
        return ands.iter().try_fold(true, |a, p| truth(p, letter, n, page).map(|b| a && b));
    }
    if let Some(r) = t.strip_prefix('¬') {
        return truth(r, letter, n, page).map(|b| !b);
    }
    if let Some((step, from)) = stepped(t, letter, page) {
        return Some((n - from).rem_euclid(step) == 0);
    }
    let (a, mark, b) = relation(t)?;
    let at = |t: &str| number(&put(t, letter, &format!("({n})"))?, page.params);
    let (a, b) = (at(a)?, at(b)?);
    Some(match mark {
        "=" => a == b,
        "≠" => a != b,
        "<" => a < b,
        ">" => a > b,
        "<=" | "≤" => a <= b,
        _ => a >= b,
    })
}

/// 条件 `n=2k+1, k∈ℕ` の k の範囲を、番号の条件に（k∈ℤ なら要らない。ℕ は 1 から）
fn ranged(mut parts: Vec<String>, letter: &str, page: &Page) -> Vec<String> {
    while let Some(at) = parts.iter().position(|p| p.split_once('∈').is_some_and(|(k, s)| bare(k) != letter && k.trim().chars().count() == 1 && matches!(s.trim(), "ℤ" | "ℕ"))) {
        let own = parts[at].clone();
        let Some((k, set)) = own.split_once('∈') else { break };
        let first = parts.iter().filter(|p| crate::generic::uses(p, k.trim())).find_map(|p| {
            let (a, _, b) = relation(p).filter(|r| r.1 == "=")?;
            let right = if bare(a) == letter { b } else { a };
            stepped(p, letter, page)?;
            number(&put(right, k.trim(), "1")?, page.params)
        });
        let Some(first) = first else { break };
        if set.trim() == "ℕ" {
            parts[at] = format!("{letter}>={first}");
        } else {
            parts.remove(at);
        }
    }
    parts
}

/// 割り切る条件 `4∣n`・`2∤n`・「n が 4 の倍数」を、余りの条件に
fn divides(cond: &str) -> String {
    let t = bare(cond);
    for (mark, rel) in [('∣', "="), ('∤', "≠")] {
        if let Some((d, n)) = t.split_once(mark) {
            return format!("mod({},{}){rel}0", n.trim(), d.trim());
        }
    }
    let plain: String = t.chars().filter(|c| !c.is_whitespace()).collect();
    let (own, rel) = match plain.strip_suffix("でない").or_else(|| plain.strip_suffix("ではない")) {
        Some(p) => (p, "≠"),
        None => (plain.as_str(), "="),
    };
    let own = own.strip_suffix("の倍数").and_then(|p| p.split_once('が').or_else(|| p.split_once('は')));
    match own.filter(|(n, d)| !n.is_empty() && !d.is_empty() && d.chars().all(|c| c.is_ascii_digit())) {
        Some((n, d)) => format!("mod({n},{d}){rel}0"),
        None => cond.trim().to_string(),
    }
}

/// 定義の式で書いた上極限 $\bigcap_{n\ge a}\bigcup_{k\ge n}A_k$・下極限 $\bigcup_{n\ge a}\bigcap_{k\ge n}A_k$ を、limsup・liminf に
fn tails(text: &str) -> Option<String> {
    for (outer, inner, name) in [("@bigcap(", "@bigcup(", "@limsup("), ("@bigcup(", "@bigcap(", "@liminf(")] {
        for (from, _) in text.match_indices(outer) {
            let read = || {
                let open = from + outer.len() - 1;
                let close = open + matching(&text[open..])?;
                let (n, range) = text[open + 1..close].split_once(';')?;
                let n = n.trim();
                let endless = range.trim().strip_prefix(n).is_some_and(|r| r.trim() == "∈ℕ") || matches!(split_all(range, "<=")[..], [_, m, e] if m.trim() == n && e.trim() == "∞");
                let rest = text[close + 1..].trim_start();
                let at = text.len() - rest.len();
                let end = inner.len() - 1 + matching(rest.strip_prefix(inner).map(|_| &rest[inner.len() - 1..])?)?;
                let (k, within) = rest[inner.len()..end].split_once(';')?;
                let k = k.trim();
                let [a, m, e] = split_all(within, "<=")[..] else { return None };
                // 始まりは n か、n から決まった数だけ先
                let start: String = a.chars().filter(|c| !c.is_whitespace()).collect();
                let shifted = start == n || start.strip_prefix(&format!("{n}+")).is_some_and(|r| r.parse::<u32>().is_ok());
                let len = extent(&rest[end + 1..])?;
                let body = &rest[end + 1..end + 1 + len];
                (endless && shifted && m.trim() == k && e.trim() == "∞" && !crate::generic::uses(body, n)).then(|| format!("{}{name}{k},∞) {}{}", &text[..from], body.trim(), &text[at + end + 1 + len..]))
            };
            if let Some(t) = read() {
                return Some(t);
            }
        }
    }
    None
}

impl Cased {
    /// 定義の行 `A_(n)= @cases(…)`（右辺の全体が場合分けで、どの場合も集合）
    fn of(line: &str, page: &Page) -> Option<Result<Cased, String>> {
        let (left, right) = line.split_once('=')?;
        let (name, index) = left.trim().split_once("_(")?;
        let letter = index.strip_suffix(')')?.trim();
        let body = right.trim().strip_prefix("@cases(")?.strip_suffix(')')?;
        let own = name_of(name).filter(|n| n == name && n.starts_with(|c: char| c.is_ascii_uppercase()))?;
        if name_of(letter).as_deref() != Some(letter) {
            return None;
        }
        let mut pieces = Vec::new();
        for p in split(body, |c| c == ';') {
            // 集合の後ろの「,」は区切りだけ。k∈ℕ は、n=2k+1 の k の範囲
            let parts = ranged(split(p, |c| c == ',').into_iter().filter(|t| !t.is_empty()).map(String::from).collect(), letter, page);
            let parts: Vec<&str> = parts.iter().map(String::as_str).collect();
            let set = crate::textbook::braces::as_set(parts[0]).unwrap_or_else(|| parts[0].to_string());
            pieces.push((set, (parts.len() > 1).then(|| parts[1..].iter().map(|c| divides(c)).collect::<Vec<_>>().join("∧"))));
        }
        // 組とも読める (1,2) だけの列は、点の列
        let set = |t: &str| page.is_set(t) || interval(t).is_some();
        if !pieces.iter().all(|p| set(&p.0)) || pieces.iter().all(|p| tuple(&p.0).is_some()) {
            return None;
        }
        let mut whole = (1, 0);
        for (_, c) in &pieces {
            let Some(c) = c else { continue };
            let Some((m, s)) = shape(c, letter, page).filter(|s| lcm(whole.0, s.0) <= MOST) else {
                return Some(Err(format!("場合の条件「{}」が、番号のくり返し（偶数・奇数・n ≡ r (mod m)・n = 2m など）か番号の大小として読めません", c.replace('∧', "、"))));
            };
            whole = (lcm(whole.0, m), whole.1.max(s));
        }
        Some(Ok(Cased { name: own, letter: letter.into(), pieces, period: whole.0, start: whole.1 }))
    }

    /// 番号 n の場合の集合の文（番号の文字のまま）
    fn piece(&self, n: i64, page: &Page) -> Option<&str> {
        for (set, cond) in &self.pieces {
            if cond.as_ref().map_or(Some(true), |c| truth(c, &self.letter, n, page))? {
                return Some(set);
            }
        }
        None
    }

    /// 定義の行: 条件で書いた集合の族
    fn definition(&self, page: &Page) -> Option<String> {
        let first = self.pieces.first()?;
        let size = page.size(&first.0, 0)?;
        let names: Vec<&str> = ["x", "y", "z"].into_iter().take(size).filter(|l| *l != self.letter).collect();
        if names.len() != size {
            return None;
        }
        let point = if size == 1 { names[0].to_string() } else { format!("({})", names.join(",")) };
        // 前の場合と重ならないなら、否定は要らない
        let span = 0..=self.start + 2 * self.period;
        let mut parts = Vec::new();
        for (k, (set, cond)) in self.pieces.iter().enumerate() {
            let plain = |c: &str| {
                conditions(c).iter().map(|c| match stepped(c, &self.letter, page) {
                    Some((m, r)) => format!("(mod(({})-({}),{m})=0)", self.letter, r.rem_euclid(m)),
                    None => format!("({c})"),
                }).collect::<Vec<_>>().join("∧")
            };
            let own = cond.as_ref().map(|c| if split(c, |c| c == '∨').len() > 1 { format!("({c})") } else { plain(c) });
            let mut all = vec![format!("({point}∈{set})")];
            all.extend(own);
            for (_, before) in &self.pieces[..k] {
                let before = before.as_ref()?;
                let meets = span.clone().any(|n| truth(before, &self.letter, n, page) == Some(true) && cond.as_ref().is_none_or(|c| truth(c, &self.letter, n, page) == Some(true)));
                if meets {
                    all.push(format!("(¬({}))", if split(before, |c| c == '∨').len() > 1 { before.clone() } else { plain(before) }));
                }
            }
            parts.push(format!("({})", all.join("∧")));
        }
        Some(format!("{}_({})=⦃{point}∣{}⦄", self.name, self.letter, parts.join("∨")))
    }
}

/// 中の列の名前が出てくる所: （始まり・終わり・何番目の列か・番号の文）
fn uses(text: &str, all: &[Cased]) -> Vec<(usize, usize, usize, String)> {
    let mut out = Vec::new();
    for (j, c) in all.iter().enumerate() {
        let head = format!("{}_", c.name);
        let mut from = 0;
        while let Some(k) = text[from..].find(&head).map(|k| k + from) {
            let at = k + head.len();
            from = at;
            if text[..k].chars().last().is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '{') {
                continue;
            }
            let rest = &text[at..];
            let (index, end) = if rest.starts_with('(') {
                let Some(e) = matching(rest) else { continue };
                (rest[1..e].trim().to_string(), at + e + 1)
            } else {
                let e = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
                if e == 0 {
                    continue;
                }
                (rest[..e].to_string(), at + e)
            };
            out.push((k, end, j, index));
            from = end;
        }
    }
    out.sort();
    out
}

/// ⋃・⋂・limsup・liminf 1 つ
struct Big {
    from: usize,
    to: usize,
    head: &'static str,
    letter: String,
    /// 番号の範囲（終わりが無ければ None）
    range: (i64, Option<i64>),
    body: String,
}

const HEADS: [&str; 5] = ["@limsup(", "@liminf(", "@bigcup(", "@bigcap(", "@lim("];

/// 中身の集合の長さ（中の ⋃ なども含めて）
fn extent(text: &str) -> Option<usize> {
    let lead = text.len() - text.trim_start().len();
    let t = &text[lead..];
    if let Some(h) = HEADS.iter().find(|h| t.starts_with(**h)) {
        let end = h.len() - 1 + matching(&t[h.len() - 1..])? + 1;
        return Some(lead + end + extent(&t[end..])?);
    }
    factor(text)
}

fn whole(t: &str, page: &Page) -> Option<i64> {
    number(t, page.params).filter(|v| v.fract() == 0.0 && v.abs() < 1e9).map(|v| v as i64)
}

/// いちばん後ろの ⋃ など（中から開く）。`before` より前のもの
fn last(text: &str, before: usize, page: &Page) -> Option<Result<Big, usize>> {
    let (from, head) = HEADS.iter().filter_map(|h| text[..before].rfind(h).map(|k| (k, *h))).max()?;
    let read = || {
        let open = from + head.len() - 1;
        let close = open + matching(&text[open..])?;
        let inner = &text[open + 1..close];
        let to = close + 1 + extent(&text[close + 1..])?;
        let (letter, range) = if head.starts_with("@lim") {
            let [l, e] = split(inner, |c| c == ',')[..] else { return None };
            (e.trim() == "∞").then_some((l.trim(), (0, None)))?
        } else {
            let (l, r) = inner.split_once(';')?;
            let (l, r) = (l.trim(), bare(r));
            let range = if r.is_empty() || r == "⊤" || r.strip_prefix(l).is_some_and(|r| r.trim_start().strip_prefix('∈').is_some_and(|s| s.trim() == "ℕ")) {
                (1, None)
            } else {
                let [a, m, b] = split_all(r, "<=")[..] else { return None };
                (m.trim() == l).then_some(())?;
                (whole(a, page)?, if b.trim() == "∞" { None } else { Some(whole(b, page)?) })
            };
            (l, range)
        };
        Some(Big { from, to, head, letter: letter.into(), range, body: text[close + 1..to].trim().to_string() })
    };
    Some(read().ok_or(from))
}

fn split_all<'a>(text: &'a str, by: &str) -> Vec<&'a str> {
    text.split(by).collect()
}

/// 式 F(n) の n を `value`（文字 n の式か数）にした文。どの場合かは、番号 `sample` で決める
fn at(b: &Big, value: &str, sample: i64, all: &[Cased], page: &Page) -> Option<String> {
    let mut out = String::new();
    let mut from = 0;
    for (a, z, j, index) in uses(&b.body, all) {
        let n = number(&put(&index, &b.letter, &format!("({sample})"))?, page.params).filter(|v| v.fract() == 0.0)? as i64;
        let set = all[j].piece(n, page)?;
        let own = format!("({})", put(&index, &b.letter, value)?);
        let own = if index == b.letter { value.to_string() } else { own };
        out += &put(&b.body[from..a], &b.letter, value)?;
        let set = put(set, &all[j].letter, &own)?;
        out += &if a == 0 && z == b.body.len() || braced(&set).is_some() || interval(&set).is_some() { set } else { format!("({set})") };
        from = z;
    }
    out += &put(&b.body[from..], &b.letter, value)?;
    Some(out)
}

/// 番号の動き方が周期で決まるように分けて、場合分けの無い文に
fn expanded(b: &Big, all: &[Cased], page: &Page) -> Option<Result<String, String>> {
    let used = uses(&b.body, all);
    let (mut period, mut start) = (1, b.range.0);
    for (_, _, j, index) in &used {
        // 番号の式 n+1・2n は、係数が 1 以上の整数の 1 次式
        let v = |n: i64| number(&put(index, &b.letter, &format!("({n})"))?, page.params);
        let (c, d, e) = (v(0)?, v(1)?, v(2)?);
        if d - c < 1.0 || (d - c).fract() != 0.0 || c.fract() != 0.0 || e - d != d - c {
            return None;
        }
        period = lcm(period, all[*j].period);
        start = start.max(((all[*j].start as f64 - c) / (d - c)).ceil() as i64);
    }
    if period > MOST {
        return None;
    }
    // 先のほうに、どの場合にも当てはまらない番号がある
    for n in start..start + period {
        for (_, _, j, index) in &used {
            let k = number(&put(index, &b.letter, &format!("({n})"))?, page.params)? as i64;
            if all[*j].piece(k, page).is_none() {
                return Some(Err(format!("{}_{k} が、どの場合にも当てはまりません（「それ以外」の場合を足してください）", all[*j].name)));
            }
        }
    }
    let union = matches!(b.head, "@limsup(" | "@bigcup(");
    let mut parts: Vec<String> = Vec::new();
    let mut add = |t: String| {
        if !parts.contains(&t) {
            parts.push(t);
        }
    };
    let steps = b.head.starts_with("@big");
    if let Some(end) = b.range.1 {
        if end < b.range.0 || end - b.range.0 >= MOST {
            return None;
        }
        for n in b.range.0..=end {
            add(at(b, &n.to_string(), n, all, page)?);
        }
    } else {
        if steps {
            if start - b.range.0 > MOST {
                return None;
            }
            for n in b.range.0..start {
                add(at(b, &n.to_string(), n, all, page)?);
            }
        }
        for n in start..start + period {
            // n = M m + r。もとの文字を m に使う
            let (m, r) = (n.div_euclid(period), n.rem_euclid(period));
            let value = match (period, r) {
                (1, _) => b.letter.clone(),
                (p, 0) => format!("{p}{}", b.letter),
                (p, r) => format!("{p}{}+{r}", b.letter),
            };
            let set = at(b, &value, n, all, page)?;
            if !Scan::new(&set)?.names().contains(&b.letter) {
                add(set);
            } else if steps {
                add(format!("{}{}; {m}<={}<=∞) ({set})", b.head, b.letter, b.letter));
            } else {
                add(format!("{}{},∞) ({set})", b.head, b.letter));
            }
        }
    }
    if b.head == "@lim(" && parts.len() > 1 {
        return Some(Err(limitless(&parts, b, page)?));
    }
    let sign = if union { "∪" } else { "∩" };
    let one = parts.len() == 1;
    let own = |t: &String| if one || braced(t).is_some() || interval(t).is_some() { t.clone() } else { format!("({t})") };
    Some(Ok(parts.iter().map(own).collect::<Vec<_>>().join(sign)))
}

/// 数直線の、場合ごとの集合が違うときの、極限が無い理由（上極限と下極限が同じ・分からないなら None）
fn limitless(parts: &[String], b: &Big, page: &Page) -> Option<String> {
    use crate::textbook::root_counts::{meet, pieces, sorted, whole};
    if parts.iter().any(|p| crate::generic::uses(p, &b.letter)) {
        return None;
    }
    let each: Vec<_> = parts.iter().map(|p| pieces(p, &page.lines, page.params)).collect::<Option<_>>()?;
    let mut most: Vec<_> = each.iter().flatten().cloned().collect();
    sorted(&mut most)?;
    let mut least = whole();
    for v in &each {
        least = meet(&least, v)?;
    }
    sorted(&mut least)?;
    let [most, least] = [most, least].map(|v| super::erosion::line_text(&v));
    (most != least).then(|| format!("極限はありません（上極限 {most} と下極限 {least} が違います）"))
}

pub(super) fn read(line: &str, page: &Page, told: &mut Told) -> Result<Option<String>, String> {
    if !page.lines.iter().any(|l| l.contains("@cases(") && l.contains("_(")) {
        return Ok(None);
    }
    // 自分が定義の行なら、条件で書いた集合に
    if let Some(c) = Cased::of(line, page) {
        return Ok(c?.definition(page));
    }
    let mut all = Vec::new();
    for l in &page.lines {
        match Cased::of(l, page) {
            Some(Ok(c)) if !all.iter().any(|a: &Cased| a.name == c.name) => all.push(c),
            // 読めない条件の列は、それを使う行で断る
            Some(Err(e)) => {
                let name = l.split_once("_(").map_or("", |p| p.0.trim());
                if HEADS.iter().any(|h| line.contains(h)) && line.contains(&format!("{name}_(")) {
                    return Err(e);
                }
            }
            _ => {}
        }
    }
    if all.is_empty() || uses(line, &all).is_empty() {
        return Ok(None);
    }
    let mut out = line.to_string();
    let mut changed = false;
    while let Some(t) = tails(&out) {
        out = t;
        changed = true;
    }
    let mut before = out.len();
    while let Some(b) = last(&out, before, page) {
        let b = match b {
            Ok(b) => b,
            Err(k) => {
                before = k;
                continue;
            }
        };
        before = b.from;
        if uses(&b.body, &all).is_empty() {
            continue;
        }
        let Some(new) = expanded(&b, &all, page) else { continue };
        let new = new?;
        for (_, _, j, _) in uses(&b.body, &all) {
            told.uses(&all[j].name);
        }
        out = placed(&out[..b.from], &new, &out[b.to..]);
        changed = true;
        told.note("番号を、場合分けの条件がくり返す周期で分けて、場合ごとの集合から計算しました");
    }
    // 番号が数の 1 つ A_4
    let mut end = usize::MAX;
    while let Some((a, z, j, index)) = uses(&out, &all).into_iter().rev().find(|u| u.0 < end) {
        end = a;
        let c = &all[j];
        // スライダーの番号は、その値で
        let slider = page.params.get(&index).filter(|v| v.im == 0.0 && v.re.fract() == 0.0 && v.re.abs() < 1e9).map(|v| v.re as i64);
        let Some(n) = index.parse::<i64>().ok().or(slider) else { continue };
        if slider.is_some() {
            told.uses(&index);
        }
        let Some(set) = c.piece(n, page).and_then(|s| put(s, &c.letter, &n.to_string())) else {
            return Err(format!("{}_{n} は、どの場合にも当てはまりません", c.name));
        };
        // 行の全体の [0,2] は、並びでなく区間
        let set = if a == 0 && interval(&set).is_some() { format!("⦃x∣x∈({set})⦄") } else { set };
        told.uses(&c.name);
        out = placed(&out[..a], &set, &out[z..]);
        changed = true;
    }
    Ok(changed.then_some(out))
}
