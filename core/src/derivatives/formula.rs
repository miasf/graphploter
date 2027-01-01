//! 開いた行の全体を、式の決まっていない関数を文字のまま残して計算する（[`super::calc`]）: 式だけの行は式、等式は真偽を答える

use std::collections::BTreeSet;

use super::calc::{Calc, Verdict};
use super::{answer, with_definitions, Answer};
use crate::exact::term::{sub, Term};
use crate::generic::Scan;
use crate::parser::Tok;
use crate::textbook::Sheet;

/// 式 1 つの文の値（[`with_definitions`] の中で使う）
pub(super) fn read(text: &str, calc: &Calc) -> Result<Term, String> {
    let mut names = crate::expand::names();
    names.extend(calc.opaque.iter().cloned());
    let e = crate::parser::parse_with(text, &names).map_err(|e| e.to_string())?;
    crate::exact::with_work_limit(crate::exact::DEFAULT_WORK, || calc.term(&e, &[])).0
}

/// 等式の両辺を別々に計算して、差で決めた答えの文
pub(super) fn verdict(calc: &Calc, sides: &[Term], letters: &[String]) -> String {
    let mut open = false;
    for p in sides.windows(2) {
        let d = sub(p[0].clone(), p[1].clone());
        match crate::exact::with_work_limit(crate::exact::DEFAULT_WORK, || calc.decide(&d)).0 {
            Verdict::True => {}
            Verdict::False(why) => return format!("成り立たない（偽）。{why}"),
            Verdict::Unknown => open = true,
        }
    }
    if open {
        return "真か偽か、この方法では決められません".into();
    }
    let everywhere = if letters.is_empty() { String::new() } else { format!("どの {} でも等しい", letters.join(", ")) };
    let left = super::show::words(&calc.latex(&calc.neat(&sides[0]))).map(|l| format!("（左辺を計算すると {l}）")).unwrap_or_default();
    let real = if calc.positive.get() { "（対数の中が正の所で）" } else { "" };
    format!("成り立つ（真）。{everywhere}{real}{left}")
}

/// 行の文を計算して、答えの印の文にする。`opaque` は式の決まっていない関数、`what` は式だけの行の説明の頭
pub(super) fn row(line: &str, opaque: BTreeSet<String>, sheet: &Sheet, what: &str, notes: &mut Vec<String>) -> Result<String, String> {
    for n in &opaque {
        notes.push(format!("{} は、何回でも微分できる関数として、文字のまま計算しました", crate::expand::screen_name(n)));
    }
    with_definitions(sheet, || {
        let functions = opaque.clone();
        let calc = Calc::new(sheet.params, opaque);
        let sides = line.split('=').map(|t| read(t.trim(), &calc)).collect::<Result<Vec<_>, _>>()?;
        if let [t] = sides.as_slice() {
            let latex = calc.latex(&calc.neat(t));
            let kind = format!("{what}: {}", super::show::words(&latex).unwrap_or_else(|| "右下の式".into()));
            return Ok(answer(Answer { kind, latex }));
        }
        // 約分で消えた文字も、どの値でも等しいと言う
        const COORDINATES: [&str; 4] = ["x", "y", "z", "t"];
        let mut letters: Vec<String> = Scan::new(line).map(|s| s.names()).unwrap_or_default().into_iter().filter(|n| COORDINATES.contains(&n.as_str())).collect();
        letters.extend(sides.iter().flat_map(|t| calc.letters(t)));
        // 式の決まっていない関数 y は、動く文字でない
        letters.retain(|v| !sheet.params.contains_key(v) && !functions.contains(v));
        letters.sort_by_key(|v| (COORDINATES.iter().position(|c| c == v).unwrap_or(9), v.clone()));
        letters.dedup();
        Ok(answer(Answer { kind: verdict(&calc, &sides, &letters.iter().map(|l| crate::expand::screen_name(l)).collect::<Vec<_>>()), latex: String::new() }))
    })
}

/// 値を決めていない文字 $a, b$ の入った極限・微分の等式が、どの値でも成り立つか。成り立たないときだけ答える
/// （成り立つものは、今までの恒等式の道が答える）
pub(super) fn undecided(line: &str, sheet: &Sheet) -> Option<String> {
    if !(line.contains("@lim(") || line.contains("@at(@diff(")) || line.contains(['∈', '⦃', '⇔', '⇒', '<', '>', '≤', '≥', '∧']) || line.matches('=').count() != 1 {
        return None;
    }
    let s = Scan::new(line)?;
    let n = s.len_tokens();
    let bound: BTreeSet<String> = (0..n).filter(|k| matches!(s.tok(*k), Some(Tok::Op(o)) if matches!(o.as_str(), "lim" | "diff"))).filter_map(|k| if let Some(Tok::Var(v)) = s.tok(k + 2) { Some(v.clone()) } else { None }).collect();
    let free: BTreeSet<String> = s.names().into_iter().filter(|v| !bound.contains(v)).collect();
    // 名前は全部、決めていない 1 文字
    let letter = |v: &String| v.chars().count() == 1 && crate::equation::coord_index(v).is_none() && !sheet.params.contains_key(v) && !super::taken(sheet, v);
    let called = (0..n).any(|k| matches!(s.tok(k), Some(Tok::Var(v)) if !bound.contains(v)) && matches!(s.tok(k + 1), Some(Tok::LParen | Tok::Prime | Tok::Sub)));
    // 両辺に決めていない文字がある等式だけ（片側が数なら、文字の値を聞く）
    let both = line.split('=').all(|t| free.iter().any(|v| crate::generic::uses(t, v)));
    if free.is_empty() || !both || !free.iter().all(letter) || called {
        return None;
    }
    // 片側が、もう片側に無い文字 1 つだけの等式 lim az/z = b も、文字の値を聞いている（「a = b のときだけ」は crate::complex_rows の letters）
    if let Some((l, r)) = line.split_once('=') {
        let asked = |side: &str, other: &str| free.iter().any(|v| crate::views::unwritten(side.trim()) == *v && !crate::generic::uses(other, v));
        if line.contains("@lim(") && (asked(l, r) || asked(r, l)) {
            return None;
        }
    }
    let judged = |line: &str| with_definitions(sheet, || {
        let calc = Calc::new(sheet.params, BTreeSet::new());
        let sides = line.split('=').map(|t| read(t.trim(), &calc).ok()).collect::<Option<Vec<_>>>()?;
        Some(verdict(&calc, &sides, &[]))
    });
    let said = judged(line)?;
    // 動く指数 a^x の a は正の数（負の数の a^x は実数でない）。正の値だけで偽でなければ、答えない
    let bases: BTreeSet<String> = (0..n).filter(|k| s.tok(*k) == Some(&Tok::Caret) && *k > 0).filter_map(|k| {
        let Some(Tok::Var(v)) = s.tok(k - 1) else { return None };
        let moving = match s.close(k + 1).filter(|_| s.tok(k + 1) == Some(&Tok::LParen)) {
            Some(end) => (k + 2..end).any(|j| matches!(s.tok(j), Some(Tok::Var(v)) if bound.contains(v))),
            None => matches!(s.tok(k + 1), Some(Tok::Var(v)) if bound.contains(v)),
        };
        (moving && free.contains(v)).then(|| v.clone())
    }).collect();
    if said.starts_with("成り立たない（偽）") && !bases.is_empty() {
        let positive = bases.iter().try_fold(line.to_string(), |t, v| crate::basis::replaced(&t, v, &format!("({v}^(2))")))?;
        if !judged(&positive)?.starts_with("成り立たない（偽）") {
            return None;
        }
    }
    said.starts_with("成り立たない（偽）").then(|| answer(Answer { kind: format!("{said}（値を決めていない文字 {} は、どの実数でもよいと見ました）", free.into_iter().collect::<Vec<_>>().join(", ")), latex: String::new() }))
}

/// 文の中の、括弧の無い関数の名前 `f` と添字の微分 `f_(xy)` を、引数を書いた形に
pub(super) fn called(text: &str, f: &str, letters: &[String]) -> String {
    let Some(s) = Scan::new(text) else { return text.into() };
    let call = format!("{}({})", crate::views::written(f), letters.join(","));
    let (mut out, mut from) = (String::new(), 0);
    for k in s.uses(f).collect::<Vec<_>>() {
        let next = s.tok(k + 1);
        if matches!(next, Some(Tok::LParen | Tok::Prime)) {
            continue;
        }
        out.push_str(&s.chars(from, s.start(k)));
        from = s.end(k);
        let end = (next == Some(&Tok::Sub)).then(|| s.close(k + 2)).flatten();
        let by: Option<Vec<String>> = end.and_then(|e| (k + 3..e).map(|j| if let Some(Tok::Var(v)) = s.tok(j) { letters.contains(v).then(|| v.clone()) } else { None }).collect());
        match (end, by) {
            // 引数を書いた f_(x)(a,b) は、ratio::subscripts が読む
            (Some(e), _) if s.tok(e + 1) == Some(&Tok::LParen) => {
                out.push_str(&s.chars(s.start(k), s.end(e)));
                from = s.end(e);
            }
            (Some(e), Some(by)) if !by.is_empty() => {
                out.push_str(&format!("({}{call})", by.iter().rev().map(|v| format!("@diff({v}) ")).collect::<String>()));
                from = s.end(e);
            }
            _ => out.push_str(&call),
        }
        out.push(' ');
    }
    out.push_str(&s.chars(from, s.len()));
    out
}
