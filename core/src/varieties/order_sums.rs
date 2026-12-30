//! 位数 $\operatorname{ord}_af$ の点や番号が動く和・積・∀・∃ を、項に開く。
//!
//! | 書き方 | 開き方 |
//! |---|---|
//! | $\sum_{k=1}^n\operatorname{ord}_{z_k}f$・$\prod$ | 番号の整数を 1 つずつ入れる |
//! | $\sum_{a\in\{0,1\}}\operatorname{ord}_af$・$\sum_{a\in Z}$（$Z$ は数を並べた集合の行） | 並べた数を 1 つずつ |
//! | $\sum_{f(a)=0}\operatorname{ord}_af$・$\sum_{\lvert a\rvert<r,\ f(a)=0}$ | 零点の全部（多項式は違う根の全部、ほかは偏角の原理で数えた個数と合うときだけ。[`winding::complete`]） |
//! | $\forall k\in\{1,2,3\}$・$\forall k\in\{0,\dots,m\}$（$\exists$ も） | 1 つずつ入れた文を ∧（∨）でつなぐ |
//!
//! 開くのは、中身に ord があって、その点か番号が動く文字のときだけ。ほかの和・∀ は今までの道のまま

use crate::complex_rows::{number, sym, Page};
use crate::exact::assume::Props;
use crate::exact::term::{add, mul, Atom, Term};
use crate::exact::{commands, num, winding};
use crate::generic::Scan;
use crate::parser::Tok;
use crate::views::set_of_sets::{bare, braced, matching, name_of, split};

/// 1 度に開く項の数。これより多い和は、文が長くなりすぎるので開かない
const TERMS: i64 = 2_000;

/// 字の並びの中の、字の番号 → バイトの位置
fn byte(t: &str, k: usize) -> usize {
    t.char_indices().nth(k).map_or(t.len(), |c| c.0)
}

/// `text` の中の文字 `v` を、値の文に
pub(crate) fn put(text: &str, v: &str, value: &str) -> Option<String> {
    let s = Scan::new(text)?;
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        if s.chars(s.start(k), s.end(k)).trim_matches(['{', '}']) != v {
            continue;
        }
        out.push_str(&s.chars(from, s.start(k)));
        let alone = k > 0 && s.tok(k - 1) == Some(&Tok::LParen) && s.tok(k + 1) == Some(&Tok::RParen);
        out.push_str(&if alone { value.to_string() } else { format!("({value})") });
        from = s.end(k);
    }
    out.push_str(&s.chars(from, s.len()));
    Some(out)
}

/// 文が文字 `v` を使うか
pub(crate) fn mentions(text: &str, v: &str) -> bool {
    Scan::new(text).is_some_and(|s| (0..s.len_tokens()).any(|k| s.chars(s.start(k), s.end(k)).trim_matches(['{', '}']) == v))
}

/// 和・積の項の終わり（`text` の頭から。同じ深さの + − ・関係・区切りまで）
pub(crate) fn term_end(text: &str) -> Option<usize> {
    let s = Scan::new(text)?;
    let mut k = 0;
    while k < s.len_tokens() {
        match s.tok(k)? {
            Tok::LParen => k = s.close(k)?,
            Tok::Plus | Tok::Minus if k == 0 => {}
            Tok::Plus | Tok::Minus | Tok::Rel(_) | Tok::Comma | Tok::RParen | Tok::Sym(_) => break,
            _ => {}
        }
        k += 1;
    }
    (k > 0).then(|| byte(text, s.end(k - 1)))
}

/// ∀・∃ の作用域の終わり（囲む括弧の終わりか、文の終わり）
pub(crate) fn scope_end(text: &str) -> usize {
    let mut depth = 0i32;
    text.char_indices().find_map(|(k, c)| {
        depth += i32::from(matches!(c, '(' | '[' | '⦃' | '{')) - i32::from(matches!(c, ')' | ']' | '⦄' | '}'));
        (depth < 0).then_some(k)
    }).unwrap_or(text.len())
}

pub(crate) fn whole(page: &Page, t: &str) -> Option<i64> {
    i64::try_from(&num::as_int(commands::expand(&page.term(t, &[]).ok()?).as_rat()?)?).ok()
}

/// 数を並べた集合・整数の範囲の、要素の文
pub(crate) fn members(page: &Page, set: &str) -> Option<Vec<String>> {
    let t = bare(set.trim());
    if let Some(inner) = braced(t) {
        if inner.contains(['∣', '…']) {
            return None;
        }
        // 同じ数は 1 度だけ
        let mut out: Vec<(String, num_complex::Complex64)> = Vec::new();
        for x in split(inner, |c| c == ',') {
            let v = number(&page.term(x, &[]).ok()?)?;
            if !out.iter().any(|y| (y.1 - v).norm() < 1e-12 * (1.0 + v.norm())) {
                out.push((x.to_string(), v));
            }
        }
        return Some(out.into_iter().map(|x| x.0).collect());
    }
    if let Some(r) = t.strip_prefix("ℤ∩").map(|r| bare(r.trim())) {
        let (open, close) = (r.starts_with('('), r.ends_with(')'));
        let [lo, hi] = split(r.strip_prefix(['[', '('])?.strip_suffix([']', ')'])?, |c| c == ',')[..] else { return None };
        return run(whole(page, lo)? + i64::from(open), whole(page, hi)? - i64::from(close));
    }
    let own = page.value(&name_of(t)?)?;
    (bare(&own) != t).then(|| members(page, &own)).flatten()
}

pub(crate) fn run(lo: i64, hi: i64) -> Option<Vec<String>> {
    (hi - lo < TERMS).then(|| (lo..=hi).map(|k| k.to_string()).collect())
}

/// 条件 `f(a)=0`（と $\lvert a\rvert<r$）を満たす点の全部の文
fn zeros(page: &Page, v: &str, cond: &str) -> Option<Result<Vec<String>, String>> {
    let (mut equation, mut bounds): (Option<String>, Vec<(String, bool)>) = (None, Vec::new());
    for part in split(cond, |c| matches!(c, ',' | '∧')) {
        let part = bare(part);
        let tight: String = part.chars().filter(|c| !c.is_whitespace()).collect();
        // |a|<r は、変換の後では −(r)<a<r
        let ends = split(part, |c| c == '<');
        let mut disc = |r: &str| { let closed = r.starts_with('='); bounds.push((r.trim_start_matches('=').to_string(), closed)) };
        if tight == format!("{v}∈ℂ") {
            continue;
        } else if let Some(r) = tight.strip_prefix(&format!("abs({v})<")) {
            disc(r);
        } else if let [lo, _, hi] = ends[..] {
            let clean = |t: &str| t.trim_start_matches('=').chars().filter(|c| !c.is_whitespace() && !matches!(c, '(' | ')')).collect::<String>();
            if clean(lo) != format!("-{}", clean(hi)) || clean(ends[1]) != v {
                return None;
            }
            disc(hi);
        } else if let [l, r] = split(part, |c| c == '=')[..] {
            if part.contains(['<', '>', '≠']) || equation.is_some() {
                return None;
            }
            equation = Some(format!("({l})-({r})"));
        } else {
            return None;
        }
    }
    let equation = equation?;
    let f = page.term(&equation, &[(v, sym(v), Props::NONE)]).ok()?;
    let mut radius: Option<(Term, f64, bool)> = None;
    for (r, closed) in bounds {
        let t = page.term(&r, &[]).ok()?;
        let x = number(&t).filter(|x| x.im.abs() < 1e-14)?.re;
        if radius.as_ref().is_none_or(|o| x < o.1) {
            radius = Some((t, x, closed));
        }
    }
    // 多項式なら、違う根の全部を平方根の数で
    let roots = || page.with(&equation, |t| {
        let e = crate::parser::parse_with(t, &crate::expand::names()).map_err(|e| e.to_string())?;
        let e = crate::expand::expand(&e, page.params)?;
        Ok(super::pieces::fraction(&e, &[v.to_string()], page.params).and_then(|f| f.poly()).and_then(|p| {
            let mut line = vec![super::pieces::zero(); p.degree() as usize + 1];
            p.t.iter().for_each(|(k, c)| line[k[0] as usize] = c.clone());
            crate::views::singular::numbers::all_roots(&line)
        }))
    }).ok().flatten().map(|v| v.iter().map(|c| add(vec![c.re.to_term(), mul(vec![c.im.to_term(), Term::Atom(Atom::I)])])).collect::<Vec<_>>());
    let Some(all) = roots().or_else(|| winding::complete(&f, v, &Term::zero(), &radius.as_ref()?.0)) else {
        return Some(Err("条件の式の零点の全部を正確な数で求められないので、零点の上の和を決められません。零点が分かっていれば、a∈{0, 1} のように並べてください".into()));
    };
    let mut out = Vec::new();
    for z in all {
        if let Some((_, r, closed)) = &radius {
            let d = number(&z)?.norm() - r;
            if d.abs() < 1e-9 * (1.0 + r) && !closed {
                continue;
            }
            if d > 1e-9 * (1.0 + r) {
                continue;
            }
        }
        out.push(crate::complex_rows::text(&z));
    }
    Some(Ok(out))
}

/// 頭 1 つを開いた文
fn one(page: &Page, line: &str) -> Option<Result<String, String>> {
    for (at, _) in line.match_indices('@') {
        let Some((head, kind)) = [("@sum(", '+'), ("@prod(", '*'), ("@sumset(", '+'), ("@prodset(", '*'), ("@forall(", '∧'), ("@exists(", '∨')].into_iter().find(|h| line[at..].starts_with(h.0)) else { continue };
        let open = at + head.len() - 1;
        let Some(close) = matching(&line[open..]).map(|k| open + k) else { continue };
        let inner = &line[open + 1..close];
        let rest = &line[close + 1..];
        let end = if matches!(kind, '∧' | '∨') { Some(scope_end(rest)) } else { term_end(rest) };
        let Some(body) = end.map(|e| &rest[..e]).filter(|b| b.contains("{ord}") || b.contains("{mult}")) else { continue };
        let read = || -> Option<Result<(String, Vec<String>), String>> {
            Some(Ok(match head {
                "@sum(" | "@prod(" => {
                    let [v, lo, hi] = split(inner, |c| c == ',')[..] else { return None };
                    (name_of(v).or_else(|| (v.trim() == "i").then(|| "i".to_string()))?, run(whole(page, lo)?, whole(page, hi)?)?)
                }
                "@forall(" | "@exists(" => {
                    let (v, set) = inner.split_once('∈')?;
                    (name_of(v)?, members(page, set)?)
                }
                _ => {
                    let (letters, cond) = inner.split_once(';')?;
                    // 条件の中の関数の名前は、動く文字でない
                    let letters: Vec<String> = split(letters.trim().trim_start_matches('(').trim_end_matches(')'), |c| c == ',').into_iter().filter_map(name_of).filter(|n| page.function(n).is_none()).collect();
                    let [v] = &letters[..] else { return None };
                    let listed = cond.split_once('∈').filter(|(l, r)| name_of(l).as_deref() == Some(v) && split(r, |c| matches!(c, ',' | '∧' | '=' | '<')).len() == 1).and_then(|(_, set)| members(page, set));
                    match listed {
                        Some(m) => (v.clone(), m),
                        None => match zeros(page, v, cond)? { Ok(z) => (v.clone(), z), Err(e) => return Some(Err(e)) },
                    }
                }
            }))
        };
        let (v, values) = match read() { Some(Ok(x)) => x, Some(Err(e)) => return Some(Err(e)), None => continue };
        if !mentions(body, &v) {
            continue;
        }
        let Some(parts) = values.iter().map(|x| put(body, &v, x).map(|t| format!("({})", t.trim()))).collect::<Option<Vec<_>>>() else { continue };
        let empty = match kind { '+' => "0", '*' => "1", '∧' => "(0=0)", _ => "(0=1)" };
        let whole = if parts.is_empty() { empty.to_string() } else { format!("({})", parts.join(&kind.to_string())) };
        return Some(Ok(format!("{}{whole}{}", &line[..at], &rest[body.len()..])));
    }
    None
}

/// 位数の点・番号の動く和と ∀ を、全部開いた文（無ければ None）
pub(super) fn opened(page: &Page, line: &str) -> Option<Result<String, String>> {
    let mut now: Option<String> = None;
    // 入れ子は外から 1 つずつ
    while let Some(next) = one(page, now.as_deref().unwrap_or(line)) {
        match next { Ok(t) => now = Some(t), Err(e) => return Some(Err(e)) }
    }
    now.map(Ok)
}
