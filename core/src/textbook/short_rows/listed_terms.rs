//! 教科書の並べ書き $a_1+a_2+\cdots+a_n$・$a_1a_2\cdots a_n$・$x_1<x_2<\cdots<x_n$。
//!
//! - 和・積の規則は [`crate::ellipsis`] が読む。ここは、決めていない $n$ を、使っている並びの個数にする（個数の違う並びが混ざれば、決めない）
//! - つながりの比べは、$n$ が決まれば書き並べる。一般項で決めた数列で $n$ が決まっていなければ、「どの $n$ でも」の文にする

use super::{shown, Edit};
use crate::complex_rows::{Page, Told};
use crate::exact::term::{sub, Term};
use crate::generic::body::written;
use crate::generic::Scan;
use crate::parser::{Rel, Tok};

/// 書き並べる項の数の限り（これより長ければ、番号の ∀ に）
const LONG: i64 = 40;

/// 1 行に並べる項の数の上限（文が大きくなりすぎないための守り）
const MOST: i64 = 100_000;

/// 名前 `x` の並び `x=(1,2,3)` の個数
pub(super) fn size(name: &str, page: &Page) -> Option<i64> {
    let right = page.value(name)?;
    let s = Scan::new(right.trim())?;
    let end = s.close(0).filter(|e| s.tok(0) == Some(&Tok::LParen) && *e + 1 == s.len_tokens())?;
    let n = s.arguments(0, end).len() as i64;
    (n > 1 && !right.contains('…')).then_some(n)
}

/// 一般項か漸化式で決めた数列か
fn sequence(name: &str, page: &Page) -> bool {
    let head = format!("{}_(", written(name));
    page.lines.iter().any(|l| l.split_once('=').is_some_and(|(a, b)| a.trim_start().starts_with(&head) && !b.contains(['<', '>'])))
}

/// 番号の付いた項 `x_1`・`x_(n)`: 名前・番号の文・終わりの字句
pub(super) fn indexed(s: &Scan, k: usize) -> Option<(String, String, usize)> {
    let Some(Tok::Var(v)) = s.tok(k) else { return None };
    if s.tok(k + 1) == Some(&Tok::Sub) {
        let end = s.close(k + 2)?;
        return Some((v.clone(), s.chars(s.end(k + 2), s.start(end)).trim().to_string(), end));
    }
    let base = v.trim_end_matches(|c: char| c.is_ascii_digit());
    (base.len() < v.len() && !base.is_empty()).then(|| (base.trim_end_matches('_').to_string(), v[base.len()..].to_string(), k))
}

/// 番号 `k` の項の文
fn item(name: &str, k: i64) -> String {
    if (0..10).contains(&k) { format!("{}_{k}", written(name)) } else { format!("{}_({k})", written(name)) }
}

/// 座標と同じ字で名付けた並び `x=(1,2,3)` の番号の付いた項 $x_2$・$x_n$ を使う行: 座標でない字に替えて、その名前の行を足す
pub(super) fn named(page: &Page, rows: &[String]) -> Result<Edit, String> {
    let mut edit = Edit::default();
    let lists: Vec<(&str, String)> = ["x", "y", "z"].into_iter().filter(|v| size(v, page).is_some()).filter_map(|v| page.value(v).map(|r| (v, r))).filter(|(_, r)| {
        // 数の並びだけ（点 (x, y) や、曲線の成分は違う）
        Scan::new(r).is_some_and(|s| s.names().iter().all(|n| page.params.contains_key(n)))
    }).collect();
    if lists.is_empty() {
        return Ok(edit);
    }
    // 並びを決める行そのもの: 点や曲線として読めないときだけ、並びと答える
    for (r, row) in rows.iter().enumerate() {
        let Some((v, right)) = lists.iter().find(|(v, right)| row.trim().split_once('=').is_some_and(|(a, b)| a.trim() == *v && b.trim() == right.trim())) else { continue };
        let space = crate::equation::Space::standard();
        let read = page.with(row.trim(), |t| crate::views::look(t, page.params, &space, [-10.0, 10.0, -10.0, 10.0, -10.0, 10.0], true, ""));
        if read.is_err() {
            let n = size(v, page).unwrap_or(0);
            edit.rows.push((r, super::answered(format!("数の並び {v}（{n} 個。{v}_1 のように番号を付けて使います。座標の {v} とは別）"), "", None), Told::default()));
            let _ = right;
        }
    }
    // もとの字と、替えた字（x と y を同じ字にしない）
    let mut chosen: Vec<(&str, &str)> = Vec::new();
    for (r, row) in rows.iter().enumerate() {
        if edit.rows.iter().any(|e| e.0 == r) {
            continue;
        }
        let mut line = row.trim().to_string();
        let mut told = Told::default();
        for (v, right) in &lists {
            let Some(s) = Scan::new(&line) else { continue };
            let spots: Vec<usize> = (0..s.len_tokens()).filter(|k| indexed(&s, *k).is_some_and(|t| t.0 == *v)).collect();
            if spots.is_empty() || page.value(v).is_some_and(|_| line.split_once('=').is_some_and(|(a, _)| crate::views::set_of_sets::name_of(a).as_deref() == Some(v))) {
                continue;
            }
            // 使っていない字
            let before = chosen.iter().find(|c| c.0 == *v).map(|c| c.1);
            let Some(new) = before.or_else(|| ["a", "b", "c", "q", "s", "g", "h", "l"].into_iter().find(|l| !chosen.iter().any(|c| c.1 == *l) && !page.taken(l) && !page.lines.iter().any(|m| Scan::new(m).is_some_and(|s| s.names().iter().any(|n| n.trim_end_matches(|c: char| c.is_ascii_digit()) == *l))))) else { continue };
            if before.is_none() {
                chosen.push((v, new));
                edit.more.push(format!("{new}={right}"));
            }
            let (mut out, mut from) = (String::new(), 0);
            for k in spots {
                let (_, at, end) = indexed(&s, k).expect("番号の付いた項");
                out.push_str(&s.chars(from, s.start(k)));
                out.push_str(&if at.len() == 1 && at.bytes().all(|b| b.is_ascii_digit()) { format!("{new}_{at}") } else { format!("{new}_({at})") });
                from = s.end(end);
            }
            out.push_str(&s.chars(from, s.len()));
            line = out;
            told.uses([v.to_string()]);
            RENAMED.with(|n| n.borrow_mut().push((new.to_string(), v.to_string())));
        }
        if line != row.trim() {
            edit.rows.push((r, line, told));
        }
    }
    Ok(edit)
}

thread_local! {
    /// 座標と同じ字の名前を替えた字と、もとの字（注に書くため）
    static RENAMED: std::cell::RefCell<Vec<(String, String)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// 注に書く名前
fn written_name(name: &str, page: &Page) -> String {
    let same = |new: &str, old: &str| page.value(new).is_some() && page.value(new) == page.value(old);
    RENAMED.with(|n| n.borrow().iter().rev().find(|x| x.0 == name && same(&x.0, &x.1)).map_or_else(|| shown(name), |x| x.1.clone()))
}

pub(super) fn read(page: &Page, rows: &[String]) -> Result<Edit, String> {
    let mut edit = Edit::default();
    for (r, row) in rows.iter().enumerate() {
        let line = row.trim();
        if !line.contains('…') || line.contains(['⦃', '∣', '⇒', '⇔', '∧', '∨', '∈']) || line.contains("@forall") {
            continue;
        }
        let mut told = Told::default();
        let sized = counted(line, page, &mut told);
        let now = sized.as_deref().unwrap_or(line);
        let new = chain(now, page, &mut told)?.or_else(|| sized.clone()).map(|t| judged(&t, page).unwrap_or(t));
        if let Some(t) = new {
            edit.rows.push((r, t, told));
        }
    }
    Ok(edit)
}

/// 書き並べた数の比べ $1<3<2$ の真偽（どれも数のときだけ。= だけの連なりは、連立方程式と読まれないように）
fn judged(line: &str, page: &Page) -> Option<String> {
    let s = Scan::new(line)?;
    let n = s.len_tokens();
    let rels: Vec<usize> = (0..n).filter(|k| matches!(s.tok(*k), Some(Tok::Rel(_)))).collect();
    if rels.len() < 2 || line.contains(['@', '…']) || rels.iter().any(|k| !s.around(*k).is_empty()) {
        return None;
    }
    let mut parts = Vec::new();
    let mut from = 0;
    for k in rels.iter().copied().chain([n]) {
        if k == from {
            return None;
        }
        parts.push(s.chars(s.start(from), s.end(k - 1)));
        from = k + 1;
    }
    let values: Vec<Term> = parts.iter().map(|p| page.term(p, &[]).ok().filter(Term::is_number)).collect::<Option<_>>()?;
    for (k, at) in rels.iter().enumerate() {
        let Some(Tok::Rel(r)) = s.tok(*at) else { return None };
        let d = sub(values[k].clone(), values[k + 1].clone());
        let sign = if crate::exact::vanish::vanishes(&d) { 0 } else { crate::exact::values::real_sign(&crate::exact::commands::expand(&d))? };
        let holds = match r {
            Rel::Eq => sign == 0,
            Rel::Lt => sign < 0,
            Rel::Le => sign <= 0,
            Rel::Gt => sign > 0,
            Rel::Ge => sign >= 0,
        };
        if !holds {
            return Some(super::answered(format!("成り立たない（偽）。{} 番目と {} 番目で外れます（{} と {}）", k + 1, k + 2, super::words(&values[k]), super::words(&values[k + 1])), "", None));
        }
    }
    Some(super::answered("成り立つ（真）", "", None))
}

/// 決めていない終わりの番号 `n` を、並びの個数にした文
fn counted(line: &str, page: &Page, told: &mut Told) -> Option<String> {
    let s = Scan::new(line)?;
    let n = s.len_tokens();
    let dots = (0..n).find(|k| s.tok(*k) == Some(&Tok::Ellipsis))?;
    // … の後ろの項の番号の文字
    let mut letter: Option<String> = None;
    let mut sizes: Vec<(String, i64)> = Vec::new();
    for k in 0..n {
        let Some((name, at, _)) = indexed(&s, k) else { continue };
        // Σ_{i=1}^{2}a_i の i は、… の終わりの番号でない
        let bound = ["@sum(", "@prod("].iter().any(|b| line.contains(&format!("{b}{at},")));
        if k > dots && !bound && at.chars().count() == 1 && at.chars().all(char::is_alphabetic) && !page.taken(&at) {
            if letter.as_ref().is_some_and(|l| *l != at) {
                return None;
            }
            letter = Some(at);
        }
        match size(&name, page) {
            Some(c) if !sizes.iter().any(|x| x.0 == name) => sizes.push((name, c)),
            Some(_) => {}
            None => return None,
        }
    }
    let l = letter?;
    let count = sizes.first()?.1;
    if sizes.iter().any(|x| x.1 != count) {
        return None;
    }
    let (mut out, mut from) = (String::new(), 0);
    for k in s.uses(&l) {
        out.push_str(&s.chars(from, s.start(k)));
        // 3n のような積の中でも、数がくっつかないように
        let inside = k > 0 && s.tok(k - 1) == Some(&Tok::LParen) && s.tok(k + 1) == Some(&Tok::RParen);
        out.push_str(&if inside { count.to_string() } else { format!("({count})") });
        from = s.end(k);
    }
    out.push_str(&s.chars(from, s.len()));
    told.note(format!("{l} は {} の個数 {count} と読みました", sizes.iter().map(|x| written_name(&x.0, page)).collect::<Vec<_>>().join("・")));
    told.uses(sizes.into_iter().map(|x| x.0));
    Some(out)
}

/// $x_1<x_2<\cdots<x_n$ を書き並べた文
fn chain(line: &str, page: &Page, told: &mut Told) -> Result<Option<String>, String> {
    let Some(s) = Scan::new(line) else { return Ok(None) };
    let n = s.len_tokens();
    // 括弧の外の関係で分ける
    let (mut items, mut rels): (Vec<(usize, usize)>, Vec<Rel>) = (Vec::new(), Vec::new());
    let (mut from, mut k) = (0, 0);
    while k < n {
        match s.tok(k) {
            Some(Tok::LParen | Tok::LBracket | Tok::LMat) => match s.close(k) {
                Some(e) => k = e,
                None => return Ok(None),
            },
            Some(Tok::Rel(r)) => {
                items.push((from, k));
                rels.push(*r);
                from = k + 1;
            }
            Some(Tok::Comma) => return Ok(None),
            _ => {}
        }
        k += 1;
    }
    items.push((from, n));
    if items.iter().any(|i| i.0 >= i.1) {
        return Ok(None);
    }
    let Some(dots) = items.iter().position(|i| i.1 == i.0 + 1 && s.tok(i.0) == Some(&Tok::Ellipsis)) else { return Ok(None) };
    // 前の 2 つと、後ろの 1 つ
    if dots < 2 || dots + 1 >= items.len() {
        return Ok(None);
    }
    let term = |i: usize| indexed(&s, items[i].0).filter(|t| t.2 + 1 == items[i].1);
    let (Some(a), Some(b), Some(z)) = (term(dots - 2), term(dots - 1), term(dots + 1)) else { return Ok(None) };
    let (Ok(p), Ok(q)) = (a.1.parse::<i64>(), b.1.parse::<i64>()) else { return Ok(None) };
    let rel = rels[dots];
    if a.0 != b.0 || a.0 != z.0 || q != p + 1 || rels[dots - 2] != rel || rels[dots - 1] != rel {
        return Ok(None);
    }
    let name = &a.0;
    let sign = |r: Rel| match r {
        Rel::Eq => "=",
        Rel::Lt => "<",
        Rel::Le => "<=",
        Rel::Gt => ">",
        Rel::Ge => ">=",
    };
    let head = s.chars(0, s.start(items[dots - 2].0));
    let tail = s.chars(s.end(items[dots + 1].1 - 1), s.len());
    let known = page.taken(name) || sequence(name, page);
    if !known {
        return Err(format!("{0}_1, {0}_2, … の値が決まっていません（{0} = (…) か {0}_n = … の行を足してください）", shown(name)));
    }
    let last = page.term(&z.1, &[]).ok().and_then(|t| t.as_rat().and_then(crate::exact::num::as_int)).and_then(|v| i64::try_from(v).ok());
    match last {
        Some(l) if l < q => Err(format!("終わりの番号 {l} が、書いてある番号 {q} より前です")),
        Some(l) if l - p > MOST && !sequence(name, page) => Err(match size(name, page) {
            Some(m) => format!("{} の成分は {m} 個なので、{l} 番目の成分はありません", shown(name)),
            None => format!("並べる項が多すぎます（{} 個）", crate::timing::count_text((l - p + 1) as f64)),
        }),
        Some(l) => {
            told.uses(Scan::new(&z.1).map(|s| s.names()).unwrap_or_default().into_iter().filter(|v| page.params.contains_key(v)));
            if l - p <= LONG || !sequence(name, page) {
                let all = (p..=l).map(|k| item(name, k)).collect::<Vec<_>>().join(sign(rel));
                return Ok(Some(format!("{head}{all}{tail}")));
            }
            if head.trim().is_empty() && tail.trim().is_empty() {
                let w = written(name);
                return Ok(Some(format!("@forall(k∈(ℤ∩[{p},{}])) {w}_(k){}{w}_(k+1)", l - 1, sign(rel))));
            }
            let all = (p..=l).map(|k| item(name, k)).collect::<Vec<_>>().join(sign(rel));
            Ok(Some(format!("{head}{all}{tail}")))
        }
        None => {
            let letter = z.1.chars().count() == 1 && !page.taken(&z.1);
            if !letter || !sequence(name, page) || !head.trim().is_empty() || !tail.trim().is_empty() {
                return Ok(None);
            }
            let w = written(name);
            told.note(format!("{} は決まっていないので、どこまで並べても成り立つか（どの番号 k ≥ {p} でも {1}ₖ {2} {1}ₖ₊₁ か）を見ます", z.1, shown(name), sign(rel).replace("<=", "≤").replace(">=", "≥")));
            let from = if p == 1 { "ℕ".to_string() } else { format!("(ℤ∩[{p},∞))") };
            Ok(Some(format!("@forall(k∈{from}) {w}_(k){}{w}_(k+1)", sign(rel))))
        }
    }
}
