//! 1 行にまとめた漸化式と、番号の付いた値の主張。
//!
//! | 書いた行 | 直した文 |
//! |---|---|
//! | `a_1=2, a_(n+1)=3a_(n)`（初項が先。連立の波括弧も同じ文になる） | `a_(n+1)=3a_(n),a_1=2` |
//! | `a_(n+2)=a_(n+1)+a_(n), a_1=a_2=1` | `a_(n+2)=a_(n+1)+a_(n),a_1=1,a_2=1` |
//! | `a_1=1, a_(n)=2a_(n-1),n>=2`（初項の次の番号から） | `a_(n)=2a_(n-1),a_1=1` |
//! | `T_0(x)=1, T_1(x)=x, T_(n+1)(x)=…`（関数の列。初めの段が先） | `T_(n+1)(x)=…, T_0(x)=1, T_1(x)=x` |
//! | `@fracpart(a_(n)) =(2n+1)`（$\{a_n\}=\{2n+1\}$ の波括弧。a を決める行がほかに無いとき） | `a_(n)=2n+1` |
//! | `{varepsilon}_123=1`（符号の記号 $\varepsilon_{ijk}$ の値） | `(1)={varepsilon}_123` |
//! | 点 $a=(1,2,3)$ ・$\vec a=(1,2,3)$ があるときの `a_2=2`・`{vec_a}_(2)=2`（[`component`]） | `(2)=a_2` |
//!
//! 「規則, 初項」の順の行は、解析器が 1 つの数列として読む（[`crate::expand`] の `SequenceRow`）。初項と規則の番号がつながらない行・
//! 規則が 2 つ以上ある行は、そのまま

use crate::eval::Params;
use crate::generic::Scan;
use crate::parser::{Rel, Tok};

/// 初めの項 `a_1`・`a_(1)` の名前と番号と、次の字句
fn term(s: &Scan, k: usize) -> Option<(String, i64, usize)> {
    let Tok::Var(v) = s.tok(k)? else { return None };
    if s.tok(k + 1) == Some(&Tok::Sub) && s.tok(k + 2) == Some(&Tok::LParen) && s.tok(k + 4) == Some(&Tok::RParen) {
        let Some(Tok::Num(n)) = s.tok(k + 3) else { return None };
        return (n.fract() == 0.0).then_some((v.clone(), *n as i64, k + 5));
    }
    let (name, digits) = crate::expand::split_subscript(v)?;
    Some((name.to_string(), digits.parse().ok()?, k + 1))
}

/// 初項の片 `a_1=2`・`a_1=a_2=1`
fn starts(s: &Scan) -> Option<(String, Vec<i64>, String)> {
    let (mut name, mut at, mut k) = (None, Vec::new(), 0);
    while let Some((n, i, next)) = term(s, k).filter(|t| s.tok(t.2) == Some(&Tok::Rel(Rel::Eq))) {
        if name.get_or_insert_with(|| n.clone()) != &n {
            return None;
        }
        at.push(i);
        k = next + 1;
    }
    let value = s.from(k).trim().to_string();
    let plain = !value.is_empty() && !Scan::new(&value)?.outside(|t| matches!(t, Tok::Rel(_) | Tok::Sym('≠' | '∈')));
    Some((name?, at, value)).filter(|_| plain)
}

/// 規則の片 `a_(n+1)=…` の名前・番号の文字・ずれ
fn rule(s: &Scan) -> Option<(String, String, i64)> {
    let Tok::Var(name) = s.tok(0)? else { return None };
    if s.tok(1) != Some(&Tok::Sub) || s.tok(2) != Some(&Tok::LParen) {
        return None;
    }
    let close = s.close(2)?;
    let Tok::Var(n) = s.tok(3)? else { return None };
    let shift = match (s.tok(4), s.tok(5)) {
        _ if close == 4 => 0,
        (Some(Tok::Plus), Some(Tok::Num(d))) if close == 6 && d.fract() == 0.0 => *d as i64,
        _ => return None,
    };
    let one = s.tok(close + 1) == Some(&Tok::Rel(Rel::Eq)) && !(close + 2..s.len_tokens()).any(|k| s.around(k).is_empty() && matches!(s.tok(k), Some(Tok::Rel(_))));
    one.then(|| (name.clone(), n.clone(), shift))
}

/// 番号の範囲の片 `n>=2`・`n>1`・`n=[2,3,…]`・`n∈ℕ` の、初めの番号
fn from(piece: &str, n: &str) -> Option<i64> {
    let t: String = piece.chars().filter(|c| !c.is_whitespace()).collect();
    let rest = t.strip_prefix(n)?;
    if rest == "∈ℕ" {
        return Some(1);
    }
    if let Some(r) = rest.strip_prefix(">=").or_else(|| rest.strip_prefix('≥')) {
        return r.parse().ok();
    }
    if let Some(r) = rest.strip_prefix('>') {
        return r.parse::<i64>().ok().map(|k| k + 1);
    }
    let items: Vec<&str> = rest.strip_prefix("=[")?.strip_suffix(",…]")?.split(',').collect();
    let items: Vec<i64> = items.iter().map(|i| i.parse().ok()).collect::<Option<_>>()?;
    items.windows(2).all(|w| w[1] == w[0] + 1).then(|| items[0])
}

/// 初項と規則を並べた行を、規則・初項の順に
fn ordered(line: &str, params: &Params) -> Option<String> {
    if !line.contains("_(") || !line.contains(',') || line.trim_start().starts_with('@') {
        return None;
    }
    let pieces = crate::views::split_args(line)?;
    let (mut rules, mut first, mut ranges) = (Vec::new(), Vec::new(), Vec::new());
    for p in &pieces {
        let text = p.text.trim();
        let s = Scan::new(text)?;
        if let Some(r) = rule(&s) {
            rules.push((r, text));
        } else if let Some(x) = starts(&s) {
            first.push(x);
        } else {
            ranges.push(text);
        }
    }
    let [((name, n, shift), text)] = rules.as_slice() else { return None };
    if first.is_empty() || first.iter().any(|f| f.0 != *name) || params.contains_key(name) {
        return None;
    }
    let mut terms: Vec<(i64, &str)> = first.iter().flat_map(|f| f.1.iter().map(|k| (*k, f.2.as_str()))).collect();
    terms.sort_by_key(|t| t.0);
    // 番号は続いていて、範囲があれば、規則の 1 つ目が最後の初項の次
    let last = terms.last()?.0;
    let joined = terms.windows(2).all(|w| w[1].0 == w[0].0 + 1);
    if !joined || !ranges.iter().all(|r| from(r, n).is_some_and(|k| k + shift == last + 1)) {
        return None;
    }
    let written = crate::generic::body::written(name);
    let now = std::iter::once(text.to_string()).chain(terms.iter().map(|(k, v)| format!("{written}_{k}={v}"))).collect::<Vec<_>>().join(",");
    (now != line.trim()).then_some(now)
}

/// 関数の列 $T_0(x)=1,\ T_1(x)=x,\ T_{n+1}(x)=2xT_n(x)-T_{n-1}(x)$ を、段の式・初めの段の順に（段の式が先の行は [`crate::views::steps`] が読む）
fn ordered_functions(line: &str) -> Option<String> {
    if !line.contains("_(") || !line.contains(',') || line.trim_start().starts_with('@') {
        return None;
    }
    let called = |s: &Scan, k: usize| s.tok(k) == Some(&Tok::LParen) && s.close(k).is_some_and(|e| s.tok(e + 1) == Some(&Tok::Rel(Rel::Eq)));
    let (mut rules, mut first, mut ranges) = (Vec::new(), Vec::new(), Vec::new());
    for p in &crate::views::split_args(line)? {
        let text = p.text.trim();
        let s = Scan::new(text)?;
        if let Some((name, k, next)) = term(&s, 0) {
            if !called(&s, next) {
                return None;
            }
            first.push((name, k, format!("_{k}{}", s.from(next).trim())));
            continue;
        }
        match (s.tok(0), s.tok(1), s.tok(2), s.tok(3)) {
            (Some(Tok::Var(name)), Some(Tok::Sub), Some(Tok::LParen), Some(Tok::Var(n))) => {
                let close = s.close(2)?;
                let shift = match (s.tok(4), s.tok(5)) {
                    _ if close == 4 => 0,
                    (Some(Tok::Plus), Some(Tok::Num(d))) if close == 6 && d.fract() == 0.0 => *d as i64,
                    _ => return None,
                };
                if !called(&s, close + 1) {
                    return None;
                }
                rules.push((name.clone(), n.clone(), shift, text.to_string()));
            }
            _ => ranges.push(text.to_string()),
        }
    }
    let [(name, n, shift, text)] = rules.as_slice() else { return None };
    let written = crate::generic::body::written(name);
    if first.is_empty() || first.iter().any(|f| f.0 != *name) || !text.split_once('=')?.1.contains(&format!("{written}_")) {
        return None;
    }
    first.sort_by_key(|f| f.1);
    let last = first.last()?.1;
    let joined = first.windows(2).all(|w| w[1].1 == w[0].1 + 1);
    if !joined || !ranges.iter().all(|r| from(r, n).is_some_and(|k| k + shift == last + 1)) {
        return None;
    }
    let now = std::iter::once(text.clone()).chain(first.iter().map(|f| format!("{written}{}", f.2))).collect::<Vec<_>>().join(", ");
    (now != line.trim()).then_some(now)
}

/// $\{a_n\}=\{2n+1\}$: 数列を波括弧で書いた行
fn braced(line: &str, lines: &[&str]) -> Option<String> {
    let (left, right) = line.trim().strip_prefix("@fracpart(")?.split_once('=')?;
    let left = left.trim().strip_suffix(')')?;
    let head = Scan::new(&format!("{left}=0")).and_then(|s| rule(&s)).filter(|r| r.2 == 0)?;
    let known = lines.iter().any(|l| l.trim() != line.trim() && Scan::new(l).and_then(|s| rule(&s)).is_some_and(|r| r.0 == head.0));
    let right = right.trim();
    let whole = Scan::new(right).is_some_and(|s| s.tok(0) == Some(&Tok::LParen) && s.close(0) == Some(s.len_tokens() - 1) && s.arguments(0, s.len_tokens() - 1).len() == 1);
    (!known && whole).then(|| format!("{left}={}", &right[1..right.len() - 1]))
}

/// $\varepsilon_{123}=1$: 番号が 1〜n の数字 n 個（n は 3 か 4）の ε は、符号の記号の値
fn sign(line: &str, lines: &[&str], params: &Params) -> Option<String> {
    let (left, right) = line.split_once('=')?;
    let left = left.trim();
    let digits = left.strip_prefix("{varepsilon}_").or_else(|| left.strip_prefix("{epsilon}_"))?;
    let n = digits.len();
    let fits = (3..=4).contains(&n) && digits.bytes().all(|b| (b'1'..=b'0' + n as u8).contains(&b));
    let head = &left[..left.len() - n];
    let own = lines.iter().any(|l| l.trim() != line.trim() && l.starts_with(head)) || params.keys().any(|k| crate::generic::body::written(k) == left);
    let value = Scan::new(right).is_some_and(|s| !s.outside(|t| matches!(t, Tok::Rel(_) | Tok::Comma | Tok::Sym('≠'))));
    (fits && !own && value).then(|| format!("({})={left}", right.trim()))
}

/// 式の一覧の行 `src` と、これから読む行 `rows` を直す（変わらなければ None）
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Option<String> {
    let hint = |l: &str| l.contains("_(") && l.contains([',', '@']) || l.contains("epsilon}_");
    if !src.lines().chain(rows.iter().map(String::as_str)).any(hint) {
        return None;
    }
    let lines: Vec<&str> = src.lines().collect();
    let one = |l: &str| if hint(l) { ordered(l, params).or_else(|| ordered_functions(l)).or_else(|| braced(l, &lines)).or_else(|| sign(l, &lines, params)) } else { None };
    let mut changed = false;
    let out: Vec<String> = lines.iter().map(|l| one(l).inspect(|_| changed = true).unwrap_or_else(|| l.to_string())).collect();
    for r in rows.iter_mut() {
        if let Some(t) = one(r) {
            *r = t;
        }
    }
    changed.then(|| out.join("\n"))
}

/// 組で決めた点 $a=(1,2,3)$ があるときの $a_2=2$ は、$a_2$ を決める行でなく、成分についての主張
pub(crate) fn component(source: &str, params: &Params) -> Option<String> {
    let s = Scan::new(source)?;
    let Tok::Var(v) = s.tok(0)? else { return None };
    let defs = crate::expand::current_defs();
    let point = |head: &str| matches!(defs.get(head), Some(crate::expand::Def::Value(_)));
    // 太字・矢印の名前の {vec_a}_2・{vec_a}_(2) は、名前と添字が別の字句
    let end = match s.tok(1) {
        Some(Tok::Sub) if v.starts_with("vec_") && point(v) => if s.tok(2) == Some(&Tok::LParen) { s.close(2)? + 1 } else { 3 },
        _ => {
            let (head, _) = crate::expand::split_subscript(v).filter(|_| !params.contains_key(v))?;
            (point(head) && defs.get(v).is_none()).then_some(1)?
        }
    };
    let single = s.tok(end) == Some(&Tok::Rel(Rel::Eq)) && (end + 1..s.len_tokens()).all(|k| !s.around(k).is_empty() || !matches!(s.tok(k), Some(Tok::Rel(_) | Tok::Comma)));
    single.then(|| format!("({})={}", s.from(end + 1).trim(), s.chars(0, s.start(end)).trim()))
}
