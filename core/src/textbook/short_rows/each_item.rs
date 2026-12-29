//! 数の並び $a=(1,3,7)$ の項の、番号を動く文。$\forall i\in\{1,2\}\ (a_i<a_{i+1})$・$\forall i,j\ (i<j\Rightarrow a_i<a_j)$・$a_i<a_{i+1}\ (1\le i\le2)$。
//!
//! - 番号の範囲が有限なら、1 つずつ数を入れて、両辺を式のまま比べる。反例か、成り立つ例を書く
//! - ⇒ の左が成り立たない番号では、右の項は見ない（並びの外の番号でも誤りにしない）
//! - 範囲の決まらない文・比べ（=・≠・<・≤）でない文は、触らない

use super::{answered, listed_terms, quantified, shown, spots, Edit, Quantifier};
use crate::complex_rows::{Page, Told};
use crate::exact::num;
use crate::exact::term::{sub, Term};
use crate::generic::Scan;
use crate::parser::{Rel, Tok};
use crate::views::set_of_sets::{bare, split};

/// 番号を 1 つ決めた 1 組
type Point = Vec<(String, i64)>;

/// 答えが出なかったわけ: この段の形でない・誤り
enum Halt {
    Other,
    Text(String),
}

/// 数の式の値
fn whole(text: &str, page: &Page) -> Option<i64> {
    page.term(text.trim(), &[]).ok()?.as_rat().and_then(num::as_int).and_then(|v| i64::try_from(v).ok())
}

/// 番号の範囲 `⦃1,2⦄`・`ℤ∩[1,3]` の、始まりと終わりか、値の並び
fn range(text: &str, page: &Page) -> Option<Vec<i64>> {
    let t = bare(text.trim());
    if let Some(inner) = crate::views::set_of_sets::braced(t) {
        if inner.contains(['∣', '…']) {
            return None;
        }
        return split(inner, |c| c == ',').into_iter().map(|p| whole(p, page)).collect();
    }
    let inner = t.replace(' ', "").strip_prefix("ℤ∩[")?.strip_suffix(']')?.to_string();
    let [a, b] = split(&inner, |c| c == ',')[..] else { return None };
    Some((whole(a, page)?..=whole(b, page)?).collect())
}

/// 番号の条件 `1<=i<=3`・`1<=i<4` の値
fn bounds(cond: &str, letter: &str, page: &Page) -> Option<Vec<i64>> {
    let t = bare(cond.trim());
    if let Some(list) = t.replace(' ', "").strip_prefix(&format!("{letter}=[")).and_then(|l| l.strip_suffix(']').map(String::from)) {
        return split(&list, |c| c == ',').into_iter().map(|p| whole(p, page)).collect();
    }
    let s = Scan::new(t)?;
    let rels: Vec<usize> = (0..s.len_tokens()).filter(|k| matches!(s.tok(*k), Some(Tok::Rel(Rel::Lt | Rel::Le)))).collect();
    let [p, q] = rels[..] else { return None };
    if s.chars(s.end(p), s.start(q)).trim() != letter {
        return None;
    }
    let (a, b) = (whole(&s.chars(0, s.start(p)), page)?, whole(&s.chars(s.end(q), s.len()), page)?);
    let strict = |k: usize| i64::from(s.tok(k) == Some(&Tok::Rel(Rel::Lt)));
    // 並べるだけでメモリがあふれる範囲（0 ≤ i < 2^{31}）は、1 つずつの行に開かない
    (b.saturating_sub(a) < 1 << 24).then(|| (a + strict(p)..=b - strict(q)).collect())
}

/// 番号の文字に数を入れた文
fn put(text: &str, at: &Point) -> String {
    let mut text = text.to_string();
    for (v, k) in at {
        let Some(s) = Scan::new(&text) else { return text };
        let (mut out, mut from) = (String::new(), 0);
        for x in spots(&s, v) {
            out.push_str(&s.chars(from, s.start(x)));
            let alone = x > 0 && s.tok(x - 1) == Some(&Tok::LParen) && s.tok(x + 1) == Some(&Tok::RParen);
            out.push_str(&if alone { k.to_string() } else { format!("({k})") });
            from = s.end(x);
        }
        out.push_str(&s.chars(from, s.len()));
        text = out;
    }
    text
}

/// 並びの外の番号の項があれば、その文
fn outside(text: &str, page: &Page) -> Option<String> {
    let s = Scan::new(text)?;
    (0..s.len_tokens()).filter_map(|k| listed_terms::indexed(&s, k)).find_map(|(name, at, _)| {
        let (n, k) = (listed_terms::size(&name, page)?, whole(&at, page)?);
        (k < 1 || k > n).then(|| format!("{} は {n} 個の並びなので、{k} 番目はありません（番号の範囲を見直してください）", shown(&name)))
    })
}

/// 比べの文 `a_(1)<a_(2)` の真偽
fn compare(text: &str, page: &Page) -> Result<bool, Halt> {
    let s = Scan::new(bare(text.trim())).ok_or(Halt::Other)?;
    let n = s.len_tokens();
    let (mut cuts, mut k) = (Vec::new(), 0);
    while k < n {
        match s.tok(k) {
            Some(Tok::LParen | Tok::LBracket | Tok::LMat) => k = s.close(k).ok_or(Halt::Other)?,
            Some(Tok::Rel(_) | Tok::Sym('≠')) => cuts.push(k),
            Some(Tok::Sym(_) | Tok::Comma) => return Err(Halt::Other),
            _ => {}
        }
        k += 1;
    }
    if cuts.is_empty() {
        return Err(Halt::Other);
    }
    let (mut values, mut from) = (Vec::new(), 0);
    for c in cuts.iter().copied().chain([n]) {
        if c == from {
            return Err(Halt::Other);
        }
        let side = s.chars(s.start(from), s.end(c - 1));
        let t = page.term(&side, &[]).map_err(|e| Halt::Text(outside(&side, page).unwrap_or(e)))?;
        if !t.is_number() {
            return Err(Halt::Other);
        }
        values.push(t);
        from = c + 1;
    }
    for (k, c) in cuts.iter().enumerate() {
        let d = sub(values[k].clone(), values[k + 1].clone());
        let zero = crate::exact::vanish::vanishes(&d);
        let sign = |d: &Term| if zero { Some(0) } else { crate::exact::values::real_sign(&crate::exact::commands::expand(d)) };
        let holds = match s.tok(*c) {
            // 複素数でも、差が 0 でないことは値で分かる
            Some(Tok::Rel(Rel::Eq) | Tok::Sym('≠')) => {
                if !zero && crate::complex_rows::number(&d).is_none_or(|v| v.norm() < 1e-9) {
                    return Err(Halt::Other);
                }
                zero == (s.tok(*c) == Some(&Tok::Rel(Rel::Eq)))
            }
            Some(Tok::Rel(r)) => {
                let v = sign(&d).ok_or(Halt::Other)?;
                match r {
                    Rel::Lt => v < 0,
                    Rel::Le => v <= 0,
                    Rel::Gt => v > 0,
                    _ => v >= 0,
                }
            }
            _ => return Err(Halt::Other),
        };
        if !holds {
            return Ok(false);
        }
    }
    Ok(true)
}

/// 番号を全部決めた文の真偽
fn leaf(text: &str, page: &Page) -> Result<bool, Halt> {
    let v = split(text, |c| c == '⇒');
    match v[..] {
        [a] => compare(a, page),
        [a, b] => Ok(!compare(a, page)? || compare(b, page)?),
        _ => Err(Halt::Other),
    }
}

/// 真偽と、それを決めた番号（∀ なら反例、∃ なら例）
fn walk(list: &[(bool, String, Vec<i64>)], body: &str, at: &mut Point, page: &Page) -> Result<(bool, Point), Halt> {
    let Some(((exists, letter, values), rest)) = list.split_first() else {
        crate::exact::spend(4);
        if crate::exact::exhausted() {
            return Err(Halt::Text("番号の組が多すぎて、この行の中で調べ切れません（範囲を狭くしてください）".into()));
        }
        return Ok((leaf(&put(body, at), page)?, at.clone()));
    };
    for k in values {
        at.push((letter.clone(), *k));
        let got = walk(rest, body, at, page);
        at.pop();
        let (holds, mut point) = got?;
        if holds == *exists {
            // 内側が別の種類の ∀・∃ なら、書けるのはこの番号まで
            if rest.iter().any(|r| r.0 != *exists) {
                point.truncate(at.len() + 1);
            }
            return Ok((holds, point));
        }
    }
    Ok((!exists, at.clone()))
}

/// 番号を動く文なら、∀・∃ の並びと、中の文
fn parts(line: &str, page: &Page) -> Option<(Vec<(bool, String, Vec<i64>)>, String)> {
    let (mut q, mut body) = quantified(line);
    if q.is_empty() {
        // 後ろに書いた範囲 a_i<a_{i+1} (1≤i≤2)
        let v = super::pieces(line);
        let [e, c] = v.as_slice() else { return None };
        let s = Scan::new(c)?;
        let letter = s.names().into_iter().chain(["i".to_string()]).find(|n| n.chars().count() == 1 && !page.taken(n) && !spots(&s, n).is_empty())?;
        let values = bounds(c, &letter, page)?;
        return Some((vec![(false, letter, values)], e.clone()));
    }
    // `(1<=i<3) a_(i)<…` の、括弧に入れた範囲
    if let Some(s) = Scan::new(&body).filter(|s| s.tok(0) == Some(&Tok::LParen)) {
        if let Some(end) = s.close(0).filter(|e| e + 1 < s.len_tokens() && !matches!(s.tok(e + 1), Some(Tok::Rel(_) | Tok::Sym(_) | Tok::Plus | Tok::Minus | Tok::Star | Tok::Slash | Tok::Caret))) {
            let cond = s.chars(s.end(0), s.start(end));
            if cond.contains('<') {
                body = format!("{cond}⇒{}", s.chars(s.end(end), s.len()));
            }
        }
    }
    let premise = super::implication(&body).map(|p| p.0);
    let mut out = Vec::new();
    for Quantifier { exists, letter, range: r } in q.drain(..) {
        let open = r.as_deref().is_none_or(|r| matches!(bare(r.trim()), "ℤ" | "ℕ"));
        let values = match &r {
            Some(r) if !open => range(r, page)?,
            // ℤ・範囲の無い番号は、⇒ の左の 1<=i<=2 で決まるときだけ
            _ if !exists => bounds(premise.as_deref()?, &letter, page)?,
            _ => return None,
        };
        out.push((exists, letter, values));
    }
    Some((out, body))
}

pub(super) fn read(page: &Page, rows: &[String]) -> Result<Edit, String> {
    let mut edit = Edit::default();
    for (r, row) in rows.iter().enumerate() {
        let line = row.trim();
        if !line.contains("_(") || !line.contains(['=', '<', '>', '≠']) || !(line.contains("@forall(") || line.contains("@exists(") || line.contains(',')) || line.contains('…') {
            continue;
        }
        let Some((list, body)) = parts(line, page) else { continue };
        // 並びの項の番号に、動く文字がある
        let Some(s) = Scan::new(&body) else { continue };
        let items: Vec<(String, String, usize)> = (0..s.len_tokens()).filter_map(|k| listed_terms::indexed(&s, k)).collect();
        let moves = |t: &str| Scan::new(t).is_some_and(|s| list.iter().any(|l| !spots(&s, &l.1).is_empty()));
        if !items.iter().any(|t| moves(&t.1)) || items.iter().any(|t| listed_terms::size(&t.0, page).is_none()) {
            continue;
        }
        let (holds, point) = match walk(&list, &body, &mut Vec::new(), page) {
            Ok(v) => v,
            Err(Halt::Other) => continue,
            Err(Halt::Text(e)) => return Err(e),
        };
        let at = point.iter().map(|(v, k)| format!("{} = {k}", shown(v))).collect::<Vec<_>>().join("、");
        let kind = match (holds, at.is_empty()) {
            (true, true) => "成り立つ（真）。範囲の番号をすべて調べました".to_string(),
            (true, false) => format!("成り立つ（真）。例: {at}"),
            (false, true) => "成り立たない（偽）。範囲のどの番号でも成り立ちません".to_string(),
            (false, false) => format!("成り立たない（偽）。反例: {at}"),
        };
        let mut told = Told::default();
        told.uses(items.into_iter().map(|t| t.0));
        told.uses(Scan::new(line).map(|s| s.names()).unwrap_or_default().into_iter().filter(|n| page.params.contains_key(n)));
        edit.rows.push((r, answered(kind, "", None), told));
    }
    Ok(edit)
}
