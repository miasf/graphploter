//! 特異点の種類と、級数の収束の種類を言葉で書いた行（検算 q11）。
//!
//! | 書き方 | 読み |
//! |---|---|
//! | $z=a\text{ は }f\text{ の }k\text{ 位の極}$（零点・除去可能特異点・真性特異点・極・正則点も。$a$ だけでも） | $a$ のまわりのローラン展開の先頭の指数で真偽 |
//! | $\sum a_n\text{ が絶対収束}$ | $\sum\lvert a_n\rvert$ が収束 |
//! | $\sum a_n\text{ が条件収束}$ | $\sum a_n$ が収束し、$\sum\lvert a_n\rvert$ が発散 |
//! | $B(2,3)$・$B(x,y)=\dots$（$B$ を決めていない数の行で、引数が正の数 2 つ） | ベータ関数 |

use super::*;
use crate::exact::laurent_value::{at, essential, At};
use crate::views::set_of_sets::{matching, outside, split};

/// 点の種類
#[derive(Debug, Clone, Copy, PartialEq)]
enum Kind {
    /// 極（位数を書いてあれば、その位数）
    Pole(Option<i64>),
    Zero(Option<i64>),
    Removable,
    Essential,
}

/// 「…は f の k 位の極」の終わりの言葉
fn kind(tail: &str) -> Option<(Kind, &str)> {
    let t = tail.trim().trim_end_matches("である").trim_end_matches("です").trim();
    for (w, k) in [("除去可能特異点", Kind::Removable), ("除去可能な特異点", Kind::Removable), ("真性特異点", Kind::Essential), ("本質的特異点", Kind::Essential)] {
        if let Some(rest) = t.strip_suffix(w) {
            return Some((k, rest));
        }
    }
    let (rest, pole) = t.strip_suffix('極').map(|r| (r, true)).or_else(|| t.strip_suffix("零点").map(|r| (r, false)))?;
    let of = |k| if pole { Kind::Pole(k) } else { Kind::Zero(k) };
    let rest = rest.trim_end();
    let Some(before) = rest.strip_suffix("位の").or_else(|| rest.strip_suffix("次の")).or_else(|| rest.strip_suffix("重の")).or_else(|| rest.strip_suffix("重")) else {
        return Some((of(None), rest));
    };
    let before = before.trim_end();
    let digits = before.chars().rev().take_while(char::is_ascii_digit).count();
    let (rest, n) = before.split_at(before.len() - digits);
    Some((of(Some(n.parse().ok()?)), rest))
}

/// 行 `z=a は f の k 位の極` の（文字, 点, 関数の文, 種類）
fn point_row(line: &str) -> Option<(Option<String>, &str, &str, Kind)> {
    let (head, tail) = line.split_once('は')?;
    let (kind, rest) = kind(tail)?;
    // 「f の」。関数を書かない「z=0 は f(z) … 」の形は受けない
    let f = rest.trim().strip_suffix('の')?.trim();
    if f.is_empty() || line.contains(['∀', '∃', '⇒', '⇔', '∈']) {
        return None;
    }
    let (letter, a) = match head.split_once('=') {
        Some((l, a)) => (Some(crate::views::set_of_sets::name_of(l)?), a.trim()),
        None => (None, head.trim()),
    };
    (!a.is_empty()).then_some((letter, a, f, kind))
}

fn said_point(page: &Page, letter: Option<String>, a: &str, f: &str, kind: Kind) -> Result<(String, Vec<String>), String> {
    let name = crate::views::set_of_sets::name_of(f);
    // 関数の名前なら、その引数の文字で
    let (text, z) = match name.as_deref().and_then(|n| page.function(n).map(|x| (n.to_string(), x.0))) {
        Some((n, args)) if args.len() == 1 => (format!("{}({})", crate::views::written(&n), args[0]), args[0].clone()),
        _ => (f.to_string(), letter.clone().or_else(|| names(f).into_iter().find(|n| matches!(n.as_str(), "z" | "w" | "zeta"))).ok_or("関数の変数が分かりません（f(z) = … の行を足してください）")?),
    };
    let shown = if name.is_some() { format!("{}({})", crate::expand::screen_name(f.trim()), crate::expand::screen_name(&z)) } else { "この関数".into() };
    // この行（z=i は …）自身は、z の定義の行ではない
    let page = &Page { lines: page.lines.iter().filter(|l| point_row(l).is_none()).cloned().collect(), params: page.params };
    let term = page.term(&text, &[(&z, sym(&z), Props::NONE)])?;
    let point = page.term(a, &[])?;
    if !point.is_number() {
        return Err("点の値が数になりません".into());
    }
    let place = format!("{} = {}", crate::expand::screen_name(&z), words(&point));
    let (found, why) = match at(&term, &z, &point) {
        Some(At::Pole(k)) => (matches!(kind, Kind::Pole(n) if n.is_none_or(|n| n == k)), format!("{shown} の {place} は {k} 位の極です")),
        Some(At::Regular(v, k)) => {
            // 式のままで値があれば、特異点でない
            let whole = crate::exact::diff::subst_checked(&term, &z, &point).is_ok_and(|t| !t.has_division_by_zero() && number(&t).is_some());
            let zero = k > 0 && matches!(kind, Kind::Zero(n) if n.is_none_or(|n| n == k));
            let why = match (whole, k) {
                (true, 0) => format!("{shown} は {place} で正則で、値は {} です", words(&neat(&v))),
                (false, 0) => format!("{shown} の {place} は除去可能特異点です（値を {} と決めれば正則）", words(&neat(&v))),
                (_, k) => format!("{shown} の {place} は {k} 位の零点です"),
            };
            (zero || kind == Kind::Removable && !whole, why)
        }
        None if essential(&term, &z, &point) => (kind == Kind::Essential, format!("{shown} の {place} は真性特異点です（主要部の項が無限に続く）")),
        None => return Err(format!("{shown} の {place} での様子を決められません（まわりで展開できない形です）")),
    };
    let head = if found { "成り立つ（真）" } else { "成り立たない（偽）" };
    let used = names(&format!("{text} {a}")).into_iter().filter(|n| page.taken(n)).collect();
    Ok((said(format!("{head}（{why}）"), String::new()), used))
}

/// 「Σ… が絶対収束」「Σ… が条件収束」を、「が収束」「が発散」の文に
fn kinds_of_convergence(line: &str) -> Option<String> {
    const WORDS: [(&str, bool); 8] = [
        ("が絶対収束する", true), ("が絶対収束", true), ("は絶対収束する", true), ("は絶対収束", true),
        ("が条件収束する", false), ("が条件収束", false), ("は条件収束する", false), ("は条件収束", false),
    ];
    let mut out = line.to_string();
    let mut changed = false;
    for _ in 0..8 {
        let Some((at, w, absolute)) = WORDS.iter().filter_map(|(w, a)| out.find(w).map(|k| (k, *w, *a))).min_by_key(|x| (x.0, usize::MAX - x.1.len())) else { break };
        // その言葉の前の、同じ括弧の中の級数
        let from = out[..at].rfind("@sum(")?;
        let open = from + "@sum".len();
        let end = open + matching(&out[open..])?;
        let (head, body) = (&out[from..=end], out[end + 1..at].trim());
        // 途中で括弧が閉じている級数（別の文の中）は受けない
        if body.is_empty() || !outside(body, |c| matches!(c, '∧' | '∨' | '⇒' | '⇔' | '=' | '<' | '>')).is_empty() {
            return None;
        }
        let sizes = format!("{head} abs({body})");
        let alone = from == 0 && out[at + w.len()..].trim().is_empty();
        let new = match (absolute, alone) {
            (true, _) => format!("{sizes} が収束"),
            (_, true) => format!("{head} ({body}) が収束∧{sizes} が発散"),
            _ => format!("({head} ({body}) が収束)∧({sizes} が発散)"),
        };
        out = format!("{}{new}{}", &out[..from], &out[at + w.len()..]);
        changed = true;
    }
    changed.then_some(out)
}

/// 決めていない `B(p,q)`（p・q は正の数）を、ベータ関数 `beta(p,q)` に
fn beta(line: &str, page: &Page) -> Option<String> {
    // この行の B(2,3)=1/12 は、B の定義ではない
    let owned = |page: &Page| page.params.contains_key("B") || page.lines.iter().any(|l| l != line && l.split_once('=').is_some_and(|(h, _)| head_name(h).as_deref() == Some("B")));
    if !line.contains("B(") || owned(page) || line.contains(['∈', '∉', '⊂', '⊆', '∪', '∩', '∖', '⦃', '∼', '⟦', '∧', '∨', '⇒', '⇔', ';']) {
        return None;
    }
    let positive = |t: &str| {
        let t = t.trim();
        !t.is_empty() && crate::expand::isolated(|| crate::equation::eval_constant_with(t, page.params)).is_ok_and(|v| v.0 > 0.0)
    };
    let (mut out, mut from) = (String::new(), 0);
    for (k, _) in line.match_indices("B(") {
        if k < from || line[..k].ends_with(|c: char| c.is_alphanumeric() || matches!(c, '_' | '{' | ')')) && !line[..k].ends_with(|c: char| c.is_ascii_digit()) {
            continue;
        }
        let end = k + 1 + matching(&line[k + 1..])?;
        let args = split(&line[k + 2..end], |c| c == ',');
        if args.len() != 2 || !args.iter().all(|a| positive(a)) {
            return None;
        }
        out += &line[from..k];
        out += " beta";
        from = k + 1;
    }
    (from > 0).then(|| out + &line[from..])
}

pub(super) fn read(page: &Page, rows: &[String]) -> Result<Edit, String> {
    let mut edit = Edit::default();
    for (r, row) in rows.iter().enumerate() {
        let line = row.trim();
        if line.contains('は') && line.contains(['極', '点']) {
            if let Some((letter, a, f, kind)) = point_row(line) {
                let (text, used) = said_point(page, letter, a, f, kind)?;
                edit.rows.push((r, text, Told { names: used, ..Told::default() }));
                continue;
            }
        }
        if line.contains("収束") && line.contains("@sum(") {
            if let Some(text) = kinds_of_convergence(line) {
                edit.rows.push((r, text, Told::default()));
                continue;
            }
        }
        if let Some(text) = beta(line, page) {
            let mut told = Told::default();
            told.note("B はベータ関数 B(p, q) = ∫₀¹ tᵖ⁻¹(1−t)^(q−1) dt と読みました（B を決めた行が無いので）");
            edit.rows.push((r, text, told));
        }
    }
    Ok(edit)
}
