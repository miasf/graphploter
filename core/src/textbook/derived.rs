//! 集合の導集合 $E'$（集積点の全体。文書 26 の SN22 の続き）と、その定義の式。
//!
//! | 書き方 | 直した文 |
//! |---|---|
//! | $E'$・$E''$（E は集合に決めた名前） | `@derived(E)`・`@derived(@derived(E))` |
//! | $\{x\mid\forall\varepsilon>0\ \exists y\in E,\ 0<\lvert x-y\rvert<\varepsilon\}$ | $x\in E'$ の内包 |
//! | $\{x\mid\forall\varepsilon>0\ \exists y\in E\setminus\{x\},\ \lvert x-y\rvert<\varepsilon\}$・$y\ne x$ を並べたもの | 同じ |
//! | $\{x\mid x\in\overline{E\setminus\{x\}}\}$ | 同じ |
//! | $\{x\mid\forall\varepsilon>0\ \exists y\in E,\ \lvert x-y\rvert<\varepsilon\}$ | 閉包 $x\in\overline E$ の内包 |
//! | 数直線の集合 E の行の $\overline E=E$ | `@cl(E)`（実数の共役と読むと、いつも真になっていた） |
//! | $(A\cup B)^\circ=A^\circ\cup B^\circ$（`A=(0,1)` の行） | A を区間に |
//!
//! 値は [`crate::views::topology`] が、区間・点・点の列の集まる先から決める。関数の $f'$ と、$E'(x)$ の形には触らない

use super::components::{matching_name, right, size};
use super::{Read, Sheet};
use crate::views::set_of_sets::{bare, braced, matching, name_of, outside, split};

/// 集合に決めた名前で、点の成分の数が分かるか
fn is_set(name: &str, sheet: &Sheet) -> bool {
    !sheet.params.contains_key(name) && right(name, sheet).is_some_and(|r| r.contains(['⦃', '[', '∪', '∩', '∖', '×', 'ℝ', 'ℤ', 'ℕ', 'ℚ', '∅']) && size(r, sheet, 0).is_some())
}

/// 数直線の集合（複素数の集合でない）に決めた名前か
fn on_line(name: &str, sheet: &Sheet) -> bool {
    // 保存した行の `E=[0,1]` は、数の並び
    let listed = |r: &str| r.starts_with('[') && matching(r) == Some(r.len() - 1);
    is_set(name, sheet) && right(name, sheet).is_some_and(|r| !listed(r) && size(r, sheet, 0).as_deref() == Some("1") && !complex(r, sheet, 0))
}

/// 複素数の入る集合かもしれないか
fn complex(text: &str, sheet: &Sheet, depth: usize) -> bool {
    let i = text.char_indices().any(|(k, c)| c == 'i' && !text[..k].ends_with(char::is_alphanumeric) && !text[k + 1..].starts_with(char::is_alphabetic));
    let below = || crate::generic::Scan::new(text).is_none_or(|s| s.names().iter().any(|n| right(n, sheet).is_some_and(|r| depth < 8 && complex(r, sheet, depth + 1))));
    text.contains('ℂ') || i || below()
}

/// 名前の後ろの `'` を、導集合に
fn primes(line: &str, sheet: &Sheet) -> Option<String> {
    let (mut out, mut from, mut hit) = (String::new(), 0, false);
    let mut k = 0;
    while let Some(at) = line[k..].find('\'').map(|p| p + k) {
        let count = line[at..].chars().take_while(|c| *c == '\'').count();
        k = at + count;
        let start = matching_name(&line[..at]);
        let Some(name) = name_of(&line[start..at]).filter(|_| start >= from && !line[k..].trim_start().starts_with('(')) else { continue };
        if !is_set(&name, sheet) {
            continue;
        }
        let set = (0..count).fold(line[start..at].to_string(), |s, _| format!("@derived({s})"));
        out.push_str(&line[from..start]);
        out.push_str(&format!(" {set} "));
        from = k;
        hit = true;
    }
    hit.then(|| out + &line[from..])
}

/// 導集合との等式の、保存した行の 1 要素の集合 `@fracpart(0)` を `⦃0⦄` に
fn single(line: &str) -> Option<String> {
    let at = line.find("@fracpart(")?;
    let open = at + "@fracpart".len();
    let end = open + matching(&line[open..])?;
    let alone = line[..at].trim_end().ends_with(['=', '≠']) && line[end + 1..].trim().is_empty();
    alone.then(|| format!("{}⦃{}⦄", &line[..at], &line[open + 1..end]))
}

/// 距離 $\lvert x-y\rvert$ の文か
fn distance(text: &str, x: &str, y: &str) -> bool {
    let t: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    [format!("abs({x}-{y})"), format!("abs({y}-{x})")].contains(&t)
}

/// 近傍の条件 `@forall({varepsilon}∈(0,∞)) @exists(y∈E) …` が言う、`x` の集合
fn neighborhoods(cond: &str, x: &str) -> Option<String> {
    let head = |t: &str, q: &str| -> Option<(String, String, String)> {
        let t = t.trim_start_matches([' ', ',']);
        let rest = t.strip_prefix(q)?.trim_start();
        let end = matching(rest).filter(|_| rest.starts_with('('))?;
        let (v, set) = rest[1..end].split_once('∈')?;
        Some((v.trim().to_string(), set.trim().to_string(), rest[end + 1..].trim_start_matches([' ', ',']).to_string()))
    };
    let (eps, range, rest) = head(bare(cond), "@forall")?;
    (range.replace(' ', "") == "(0,∞)").then_some(())?;
    // ((x-ε,x+ε)∖{x})∩E ≠ ∅ の形
    if let [(k, '≠')] = outside(bare(&rest), |c| "≠=<>≤≥∈∧∨⇒,".contains(c)).as_slice() {
        let t = bare(&rest);
        let (l, r) = (t[..*k].trim(), t[k + '≠'.len_utf8()..].trim());
        return (r == "∅").then(|| meeting(l, x, &eps)).flatten();
    }
    let (y, set, body) = head(&rest, "@exists")?;
    let mut set = set;
    let mut apart = false;
    // E∖{x}
    if let Some((k, c)) = outside(&set, |c| c == '∖').last().copied() {
        if braced(bare(&set[k + c.len_utf8()..])).is_some_and(|i| i.trim() == x) {
            set.truncate(k);
            apart = true;
        }
    }
    let mut near = false;
    for p in split(bare(&body), |c| c == ',' || c == '∧') {
        let p = bare(p);
        let sides = split(p, |c| c == '<');
        let differ = split(p, |c| c == '≠');
        if let [a, b] = differ.as_slice() {
            ([(*a, *b), (*b, *a)].contains(&(x, y.as_str()))).then_some(())?;
            apart = true;
            continue;
        }
        match sides.as_slice() {
            [d, e] if distance(d, x, &y) && e.trim() == eps => near = true,
            [z, d, e] if z.trim() == "0" && distance(d, x, &y) && e.trim() == eps => (near, apart) = (true, true),
            [z, d] if z.trim() == "0" && distance(d, x, &y) => apart = true,
            _ => return None,
        }
    }
    let uses = crate::generic::Scan::new(&set).is_none_or(|s| s.names().iter().any(|n| n == x || n == &y));
    (near && !uses).then(|| format!("{}({})", if apart { "@derived" } else { "@cl" }, set.trim()))
}

/// $((x-\varepsilon,x+\varepsilon)\setminus\{x\})\cap E$ が空でない、の言う集合
fn meeting(text: &str, x: &str, eps: &str) -> Option<String> {
    let parts = split(text, |c| c == '∩');
    let [a, b] = parts.as_slice() else { return None };
    let ball = format!("({x}-{eps},{x}+{eps})");
    let flat = |t: &str| t.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    let read = |t: &str| -> Option<bool> {
        let t = flat(bare(t));
        if t == ball {
            return Some(false);
        }
        (t == format!("{ball}∖⦃{x}⦄")).then_some(true)
    };
    let (apart, set) = read(a).map(|p| (p, *b)).or_else(|| read(b).map(|p| (p, *a)))?;
    let set = bare(set);
    // 点を除くのが、集合の側でもよい
    let (set, apart) = match outside(set, |c| c == '∖').last().copied() {
        Some((k, c)) if braced(bare(&set[k + c.len_utf8()..])).is_some_and(|i| i.trim() == x) => (set[..k].trim(), true),
        _ => (set, apart),
    };
    let uses = crate::generic::Scan::new(set).is_none_or(|s| s.names().iter().any(|n| n == x));
    (!uses).then(|| format!("{}({set})", if apart { "@derived" } else { "@cl" }))
}

/// `x∈ @cl(E∖⦃x⦄)` の E
fn punctured(cond: &str, x: &str) -> Option<String> {
    let t = cond.trim().strip_prefix(x)?.trim_start().strip_prefix('∈')?.trim();
    let inner = t.strip_prefix("@cl").or_else(|| t.strip_prefix("conj"))?.trim();
    (inner.starts_with('(') && matching(inner) == Some(inner.len() - 1)).then_some(())?;
    let inner = bare(inner);
    let (k, c) = outside(inner, |c| c == '∖').last().copied()?;
    (braced(bare(&inner[k + c.len_utf8()..]))?.trim() == x).then(|| format!("@derived({})", inner[..k].trim()))
}

/// 内包 $\{x\mid\dots\}$ の条件が集積点・閉包の定義の式なら、その集合の内包に
fn defined(line: &str, sheet: &Sheet) -> Option<String> {
    for (at, open) in line.match_indices('⦃') {
        let Some(end) = matching(&line[at..]).map(|e| at + e) else { continue };
        let inner = &line[at + open.len()..end];
        let Some((k, bar)) = outside(inner, |c| c == '∣').first().copied() else { continue };
        let x = inner[..k].trim();
        if name_of(x).is_none() {
            continue;
        }
        let cond = inner[k + bar.len_utf8()..].trim();
        // (x∈ℝ)∧(…)
        let real = format!("({x}∈ℝ)∧");
        let body = cond.strip_prefix(real.as_str()).unwrap_or(cond).trim();
        let Some(set) = neighborhoods(body, x).or_else(|| punctured(bare(body), x)) else { continue };
        // 数直線の集合だけ（平面の点の距離は、別の道）
        let of = set.split_once('(').map_or("", |p| p.1).trim_end_matches(')').trim();
        if size(of, sheet, 0).as_deref() != Some("1") {
            continue;
        }
        return Some(format!("{}⦃{x}∣{x}∈{set}⦄{}", &line[..at], &line[end + '⦄'.len_utf8()..]));
    }
    None
}

/// 数直線の集合の、主張の行の `conj(E)` を閉包に
fn closures(line: &str, sheet: &Sheet) -> Option<String> {
    let claim = outside(line, |c| "=≠".contains(c));
    if claim.len() != 1 || line.contains(['∣', '@']) {
        return None;
    }
    let (mut out, mut from) = (String::new(), 0);
    for (at, _) in line.match_indices("conj(") {
        let open = at + "conj".len();
        let Some(end) = matching(&line[open..]).map(|e| open + e) else { continue };
        if name_of(&line[open + 1..end]).is_some_and(|n| on_line(&n, sheet)) {
            out.push_str(&line[from..at]);
            out.push_str(" @cl");
            from = open;
        }
    }
    (from > 0).then(|| out + &line[from..])
}

/// 内部の主張 $(A\cup B)^\circ=A^\circ\cup B^\circ$ の中の、`A=(0,1)`・`A=[0,1]` と決めた名前を、点や数の並びでなく区間に
fn interiors(line: &str, sheet: &Sheet) -> Option<String> {
    if outside(line, |c| "=≠⊆⊂⊇⊃".contains(c)).len() != 1 || line.contains(['∣', '⇔', '↦']) {
        return None;
    }
    // 名前を決める行 W=(A∪B)^(°)・K=(…) は、主張でない（左の名前を、ほかの行がもう決めていれば主張）
    if let Some(n) = line.split_once('=').and_then(|(h, _)| name_of(h)) {
        if !sheet.lines.iter().any(|l| l.trim() != line.trim() && l.split_once('=').and_then(|(h, _)| name_of(h)).as_ref() == Some(&n)) {
            return None;
        }
    }
    let (mut out, used) = super::named_intervals::opened(line, &sheet.lines).unwrap_or((line.to_string(), Vec::new()));
    // 相手の側の (0,1) も、点でなく区間（集合の内部は、点と等しくならない）
    if let [(k, c)] = outside(&out, |c| "=≠⊆⊂⊇⊃".contains(c))[..] {
        let (l, r) = (out[..k].trim().to_string(), out[k + c.len_utf8()..].trim().to_string());
        let open = |t: &str| t.starts_with('(').then(|| super::named_intervals::as_set(t)).flatten();
        if open(&l).is_some() || open(&r).is_some() {
            out = format!("{}{c}{}", open(&l).unwrap_or(l), open(&r).unwrap_or(r));
        }
    }
    if used.is_empty() && out == line {
        return None;
    }
    // 中の横線は閉包（実数の共役でなく）
    out = out.replace("conj(", "@cl(");
    // 集合のかたまりの肩の ° は、読める書き方の @interior に
    while let Some(k) = out.find(")^(°)") {
        let open = out[..k].char_indices().rev().map(|p| p.0).find(|&j| out[j..].starts_with('(') && matching(&out[j..]) == Some(k - j))?;
        let inner = out[open..=k].to_string();
        out.replace_range(open..k + ")^(°)".len(), &format!(" @interior {inner}"));
    }
    super::depends(&out, used);
    Some(out)
}

/// 内部の印があるか（$90^\circ$ のように数に付いた ° は、度）
fn interior(line: &str) -> bool {
    line.contains("@interior") || line.match_indices("^(°)").any(|(k, _)| !line[..k].trim_end().ends_with(|c: char| c.is_ascii_digit()))
}

/// 平面の点の集合 `S=⦃(x,y)∣…⦄` の $\overline S=S$・$S^\circ=S$ は、閉集合・開集合だという文（横線を複素共役と読むと、対称な集合でいつも真になっていた）
fn stable(line: &str, sheet: &Sheet) -> Option<String> {
    let [(k, c @ ('=' | '≠'))] = outside(line, |c| "=≠⊆⊂⊇⊃⇒⇔∧∨<>".contains(c))[..] else { return None };
    let (l, r) = (line[..k].trim(), line[k + c.len_utf8()..].trim());
    let one = |a: &str, b: &str| -> Option<String> {
        let n = name_of(b)?;
        let word = if a == format!("conj({b})") {
            "閉集合"
        } else if [format!("{b}^(°)"), format!("@interior({b})"), format!("@interior ({b})")].iter().any(|t| t == a) {
            "開集合"
        } else {
            return None;
        };
        let set = right(&n, sheet).map(bare).and_then(braced)?;
        let head = set.split('∣').next()?.trim();
        (head.starts_with('(') && split(&head[1..head.len() - 1], |c| c == ',').len() >= 2 && set.contains('∣')).then(|| format!("{b} は{word}{}", if c == '=' { "" } else { "でない" }))
    };
    one(l, r).or_else(|| one(r, l))
}

/// 点とも区間とも（保存した行では $\{0,1\}$ とも）読める `E=(0,1)` の $E'$ は、どれかを聞く
fn unclear(line: &str, sheet: &Sheet) -> Option<String> {
    for (k, _) in line.match_indices('\'').filter(|(k, _)| !line[k + 1..].trim_start().starts_with(['(', '\''])) {
        let text = &line[matching_name(line[..k].trim_end_matches('\''))..];
        let name = name_of(text.split('\'').next()?).filter(|n| n.starts_with(|c: char| c.is_ascii_uppercase()))?;
        let r = right(&name, sheet)?;
        if r.starts_with('(') && matching(r) == Some(r.len() - 1) && split(&r[1..r.len() - 1], |c| c == ',').len() == 2 {
            let n = crate::expand::screen_name(&name);
            return Some(format!("{n} = {r} は、点とも区間とも読めるので、導集合 {n}′ が決まりません（区間なら {n} = {{x | 0 < x < 1}} のように書いてください）"));
        }
    }
    None
}

pub(super) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    // 有限の位相 (X,T) の行があれば、A′・Ā はその中の意味（[`crate::views::finite_topology`]）
    if crate::views::finite_topology::spoken(&sheet.lines) {
        return Ok(None);
    }
    let inside = interior(line);
    if line.contains("conj(") || inside {
        if let Some(t) = stable(line, sheet) {
            return Ok(Some(t));
        }
    }
    if let Some(why) = unclear(line, sheet) {
        return Err(why);
    }
    let mut now: Option<String> = None;
    if line.contains('\'') {
        now = primes(line, sheet).map(|t| single(&t).unwrap_or(t));
    }
    if line.contains('⦃') && (line.contains("@forall") || line.contains("∖⦃")) {
        while let Some(next) = defined(now.as_deref().unwrap_or(line), sheet) {
            now = Some(next);
        }
    }
    if line.contains("conj(") {
        now = closures(now.as_deref().unwrap_or(line), sheet).or(now);
    }
    if inside {
        now = interiors(now.as_deref().unwrap_or(line), sheet).or(now);
    }
    Ok(now)
}
