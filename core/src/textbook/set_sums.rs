//! 書き並べた集合・区間の名前どうしの計算を、等式や個数の行で使う書き方と、個数の記号 $n(A)$。
//!
//! 集合の計算 $A+B=\{a+b\mid a\in A,\ b\in B\}$ そのものは [`crate::views::setmath`]。ここは、その計算が主張の形でも同じ読みになるように、行の文をそろえる。
//!
//! | 書き方（$A$・$B$ は集合の行） | 読み |
//! |---|---|
//! | $n(A)$・$n(A\cup B)=n(A)+n(B)-n(A\cap B)$（$n$ を決めていない） | 要素の個数 $\#(A)$ |
//! | $\#(A+B)=5$ | $\lvert A+B\rvert=5$ |
//! | $3A=\{3,6,9\}$ | $\{3a\mid a\in A\}=\{3,6,9\}$（3A という名前の定義ではない） |
//! | $A+A=2A$ | 右辺も $\{2a\mid a\in A\}$ |
//! | $\operatorname{argmin}_{x\in\mathbb R}(x-2)^2=2$ | $\operatorname{argmin}_{x\in\mathbb R}(x-2)^2=\{2\}$ |
//! | $C=2A$・$C=kA+1$・$-A$（$A$ は区間などの、条件で決めた数直線の集合） | $C=\{2a\mid a\in A\}$（区間と長さを言えるように） |
//! | $A\cdot B=\{1,2,4\}$ | $\{ab\mid a\in A,\ b\in B\}=\{1,2,4\}$ |

use super::abbreviations::{is_set, say};
use super::{Read, Sheet};
use crate::generic::body::Scan;
use crate::parser::{Rel, Tok};
use crate::views::set_of_sets::{matching, name_of, outside};

/// 集合の行 `A=⦃…⦄` の右辺
fn row_of<'a>(name: &str, sheet: &'a Sheet) -> Option<&'a str> {
    let n = name_of(name)?;
    sheet.lines.iter().filter_map(|l| l.split_once('=')).find(|(h, _)| name_of(h).as_deref() == Some(n.as_str())).map(|p| p.1.trim())
}

/// 数直線の集合の行か（点を並べた平面の集合は、和を計算する側だけが読む）
fn flat(terms: &[(char, Term)], sheet: &Sheet) -> bool {
    let line = |name: &String| {
        let Some(r) = row_of(name, sheet).map(crate::views::set_of_sets::bare) else { return false };
        r.starts_with('⦃') && !outside(&r['⦃'.len_utf8()..r.len() - r.chars().next_back().map_or(0, char::len_utf8)], |c| c == '×').iter().any(|_| true) && !r['⦃'.len_utf8()..].trim_start().starts_with('(')
    };
    terms.iter().all(|t| !matches!(&t.1, Term::Set(_, n) if !line(n)))
}

/// 項 1 つ: 係数と集合の名前（集合でなければ、値の文）
enum Term {
    Set(String, String),
    Value(String),
}

fn named(text: &str, sheet: &Sheet) -> bool {
    name_of(text).is_some() && is_set(text, sheet)
}

fn term(text: &str, sheet: &Sheet) -> Term {
    let t = text.trim();
    if named(t, sheet) {
        return Term::Set(String::new(), t.into());
    }
    let digits = t.len() - t.trim_start_matches(|c: char| c.is_ascii_digit() || c == '.').len();
    let rest = t[digits..].trim_start().trim_start_matches('*').trim_start();
    if digits > 0 && named(rest, sheet) {
        return Term::Set(t[..digits].into(), rest.into());
    }
    // スライダーの倍 kA
    let by = sheet.params.keys().find(|k| t.strip_prefix(k.as_str()).is_some_and(|r| named(r.trim_start().trim_start_matches('*'), sheet)));
    if let Some(k) = by {
        return Term::Set(k.clone(), t[k.len()..].trim_start().trim_start_matches('*').trim_start().into());
    }
    Term::Value(t.into())
}

/// 集合の名前の 1 次の和 `A+2B-1`: 符号と項（集合の名前が無ければ None）
fn sum(text: &str, sheet: &Sheet) -> Option<Vec<(char, Term)>> {
    let t = text.trim();
    let signs = outside(t, |c| matches!(c, '+' | '-' | '−'));
    let (mut out, mut from, mut sign) = (Vec::new(), 0, '+');
    for (k, c) in signs {
        let before = t[from..k].trim();
        if before.is_empty() {
            if !out.is_empty() {
                return None;
            }
        } else {
            out.push((sign, term(before, sheet)));
        }
        sign = if c == '+' { '+' } else { '-' };
        from = k + c.len_utf8();
    }
    let last = t[from..].trim();
    if last.is_empty() {
        return None;
    }
    out.push((sign, term(last, sheet)));
    out.iter().any(|p| matches!(p.1, Term::Set(..))).then_some(out)
}

/// 使われていない文字
fn letters(line: &str, sheet: &Sheet, n: usize) -> Option<Vec<&'static str>> {
    let used = Scan::new(line)?.names();
    let free: Vec<&str> = ["p", "q", "r", "s", "u", "v"].into_iter().filter(|v| !used.iter().any(|u| u == v) && !super::known_names::given(sheet, v)).take(n).collect();
    (free.len() == n).then_some(free)
}

/// 和を内包で書いた集合 `⦃2p+q∣(p∈A)∧(q∈B)⦄`
fn described(terms: &[(char, Term)], line: &str, sheet: &Sheet) -> Option<String> {
    let sets = terms.iter().filter(|t| matches!(t.1, Term::Set(..))).count();
    let mut free = letters(line, sheet, sets)?.into_iter();
    let (mut point, mut within) = (String::new(), Vec::new());
    for (sign, t) in terms {
        if *sign == '-' || !point.is_empty() {
            point.push(*sign);
        }
        match t {
            Term::Set(by, name) => {
                let v = free.next()?;
                point += &if by.is_empty() { v.to_string() } else { format!("{by}*{v}") };
                within.push(format!("({v}∈{})", name));
            }
            Term::Value(v) => point += &format!("({v})"),
        }
    }
    Some(format!("⦃{point}∣{}⦄", within.join("∧")))
}

/// 積の集合 `A*B`
fn product(side: &str, line: &str, sheet: &Sheet) -> Option<String> {
    let stars = outside(side, |c| c == '*');
    let [(k, _)] = stars.as_slice() else { return None };
    let (a, b) = (side[..*k].trim(), side[k + 1..].trim());
    let set = |n: &str| Term::Set(String::new(), n.into());
    if !named(a, sheet) || !named(b, sheet) || !flat(&[('+', set(a)), ('+', set(b))], sheet) {
        return None;
    }
    let v = letters(line, sheet, 2)?;
    Some(format!("⦃{0}*{1}∣({0}∈{2})∧({1}∈{3})⦄", v[0], v[1], a, b))
}

/// 集合だけが来る右辺か
fn shown_set(text: &str, sheet: &Sheet) -> bool {
    let t = text.trim();
    t.starts_with('⦃') && matching(t) == t.len().checked_sub('⦄'.len_utf8()) || t == "∅" || t.starts_with('[') || named(t, sheet)
}

/// `n(A)` を個数の記号に
fn sizes(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let s = Scan::new(line)?;
    // n を数・関数に決めた一覧では、そのまま（`n(A)=3` は、n の定義でなく個数の主張）
    let own = |l: &String| {
        // 写像の宣言 n: X→Y
        if l.contains('→') && l.split_once(':').is_some_and(|(n, _)| n.trim() == "n") {
            return true;
        }
        let Some((head, _)) = l.split_once('=') else { return false };
        let head = head.trim();
        head == "n" || head.strip_prefix("n(").and_then(|r| r.strip_suffix(')')).is_some_and(|a| !sized(a, sheet))
    };
    if sheet.params.contains_key("n") || sheet.lines.iter().any(own) {
        return None;
    }
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        if s.tok(k) != Some(&Tok::Var("n".into())) || s.tok(k + 1) != Some(&Tok::LParen) {
            continue;
        }
        let end = s.close(k + 1)?;
        let inner = s.chars(s.end(k + 1), s.start(end));
        if !sized(&inner, sheet) {
            continue;
        }
        out += &s.chars(from, s.start(k));
        out += &format!(" {{count}} ({inner}");
        from = s.start(end);
    }
    (from > 0).then(|| {
        say(notes, "n(A) は、集合 A の要素の個数".into());
        out + &s.chars(from, s.len())
    })
}

/// 個数を数える相手か（集合の名前・集合の演算・波括弧の集合）
fn sized(text: &str, sheet: &Sheet) -> bool {
    let t = text.trim();
    let within = |head: &str| t.strip_prefix(head).and_then(|r| r.strip_suffix(')')).is_some_and(|r| sized(r, sheet));
    named(t, sheet) || t.starts_with('⦃') || !outside(t, |c| "∪∩∖△".contains(c)).is_empty() || t.strip_suffix('ᶜ').is_some_and(|r| sized(r, sheet)) || within("conj(") || within("(") || sum(t, sheet).is_some()
}

/// `{count} (A+B)` を、和の集合の大きさに
fn counted_sums(line: &str, sheet: &Sheet) -> Option<String> {
    const COUNT: &str = "{count}";
    let mut out = line.to_string();
    let mut done = false;
    for (k, _) in line.match_indices(COUNT).collect::<Vec<_>>().into_iter().rev() {
        let rest = &line[k + COUNT.len()..];
        let lead = rest.len() - rest.trim_start().len();
        let group = &rest[lead..];
        let Some(end) = group.starts_with('(').then(|| matching(group)).flatten() else { continue };
        if sum(&group[1..end], sheet).is_some_and(|t| t.len() > 1 || matches!(&t[0].1, Term::Set(by, _) if !by.is_empty())) {
            out.replace_range(k..k + COUNT.len() + lead, " abs");
            done = true;
        }
    }
    done.then_some(out)
}

/// 最小・最大を取る点の等式 `{argmin}_(x∈ℝ)f(x)=2`: 値 1 つの右辺は、要素 1 つの集合
fn places(line: &str) -> Option<String> {
    let s = Scan::new(line)?;
    let at = s.find_outside(|t| *t == Tok::Rel(Rel::Eq))?;
    let (left, right) = (s.chars(0, s.start(at)), s.chars(s.end(at), s.len()));
    let (left, right) = (left.trim(), right.trim());
    let head = ["{argmin}_(", "{argmax}_("].into_iter().find(|h| left.starts_with(h))?;
    if right.is_empty() || !outside(right, |c| "=<>≤≥≠∈∉∪∩∖∧∨⇒⇔,".contains(c)).is_empty() || right.starts_with(['∅', '[', '{']) || right.contains('⦃') || right.contains(['ℝ', 'ℤ']) {
        return None;
    }
    let value = super::braces::as_set(right).unwrap_or_else(|| format!("⦃{right}⦄"));
    // 動く範囲を略した argmin_x は、実数の全体
    let rest = &left[head.len()..];
    let end = rest.find(')')?;
    let left = if name_of(&rest[..end]).is_some() { format!("{head}{}∈ℝ{}", &rest[..end], &rest[end..]) } else { left.to_string() };
    Some(format!("{left}={value}"))
}

/// 両辺が集合の等式の、片側ずつ
fn equation(line: &str, sheet: &Sheet) -> Option<String> {
    let s = Scan::new(line)?;
    let at = s.find_outside(|t| *t == Tok::Rel(Rel::Eq))?;
    let (left, right) = (s.chars(0, s.start(at)), s.chars(s.end(at), s.len()));
    if !outside(&right, |c| "=<>≤≥≠∧∨⇒⇔,".contains(c)).is_empty() || !outside(&left, |c| "<>≤≥≠∧∨⇒⇔,".contains(c)).is_empty() {
        return None;
    }
    let (a, b) = (sum(&left, sheet), sum(&right, sheet));
    let made = |t: &Option<Vec<(char, Term)>>| t.as_ref().is_some_and(|t| t.len() > 1 || matches!(&t[0], (sign, Term::Set(by, _)) if *sign == '-' || !by.is_empty()));
    let scaled = a.as_ref().is_some_and(|t| matches!(t.as_slice(), [('+', Term::Set(by, _))] if !by.is_empty()));
    let one = |t: &Option<Vec<(char, Term)>>| t.as_ref().is_some_and(|t| matches!(t.as_slice(), [('+', Term::Set(by, _))] if !by.is_empty()));
    if scaled && named(right.trim(), sheet) {
        return Some(format!("{}={}", described(a.as_ref().filter(|t| flat(t, sheet))?, line, sheet)?, right.trim()));
    }
    if scaled && !made(&b) && shown_set(&right, sheet) {
        // 左右を入れ替えれば、定義の形でなくなる
        return Some(format!("{}={}", right.trim(), left.trim()));
    }
    if (scaled || one(&b)) && made(&a) && made(&b) && flat(a.as_ref()?, sheet) && flat(b.as_ref()?, sheet) {
        return Some(format!("{}={}", described(a.as_ref()?, line, sheet)?, described(b.as_ref()?, line, sheet)?));
    }
    let set = |t: &str| shown_set(t, sheet);
    if let Some(p) = product(&left, line, sheet).filter(|_| set(&right)) {
        return Some(format!("{p}={}", right.trim()));
    }
    product(&right, line, sheet).filter(|_| set(&left) && name_of(&left).is_none()).map(|p| format!("{}={p}", left.trim()))
}

/// 数直線の集合 1 つの 1 次式だけの行 `C=2A`・`-A+1`
fn moved(line: &str, sheet: &Sheet) -> Option<String> {
    let (head, body) = match line.split_once('=') {
        Some((h, b)) if name_of(h).is_some() && !b.contains('=') => (Some(h), b),
        Some(_) => return None,
        None => (None, line),
    };
    if !outside(body, |c| "<>≤≥≠∈∉⊆⊂∪∩∖△×∧∨⇒⇔,;∣".contains(c)).is_empty() {
        return None;
    }
    let terms = sum(body, sheet)?;
    let sets: Vec<&(char, Term)> = terms.iter().filter(|t| matches!(t.1, Term::Set(..))).collect();
    let [(sign, Term::Set(by, name))] = sets.as_slice() else { return None };
    if terms.len() == 1 && *sign == '+' && by.is_empty() {
        return None;
    }
    // 書き並べた点の集合・リスト（区間の印の無い [1,2]）は、今までの道が点を言う
    let row = crate::views::set_of_sets::bare(row_of(name, sheet)?);
    let ranged = row.starts_with('⦃') && row.contains('∣') && flat(&terms, sheet);
    let number = |t: &str| t.parse::<f64>().is_ok() || sheet.params.contains_key(t);
    if !ranged || row.contains(['ℚ', 'ℤ', 'ℕ', 'ℂ', '×']) || terms.iter().any(|t| matches!(&t.1, Term::Value(v) if !number(v))) {
        return None;
    }
    let set = described(&terms, line, sheet)?;
    Some(head.map_or(set.clone(), |h| format!("{h}={set}")))
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let mut text = line.to_string();
    if text.contains("n(") {
        if let Some(new) = sizes(&text, sheet, notes) {
            text = new;
        }
    }
    if text.contains("{count}") {
        if let Some(new) = counted_sums(&text, sheet) {
            text = new;
        }
    }
    if text.contains('=') && text.contains(['+', '-', '*', '⦃', '[']) || text.starts_with(|c: char| c.is_ascii_digit()) {
        if let Some(new) = equation(&text, sheet) {
            text = new;
        }
    }
    if text.contains("{argm") {
        if let Some(new) = places(&text) {
            text = new;
        }
    }
    if text == line {
        if let Some(new) = moved(line, sheet) {
            text = new;
        }
    }
    if text == line {
        return Ok(None);
    }
    super::carry(line, &text);
    Ok(Some(text))
}
