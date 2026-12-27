//! 微分・極限の行に、値の決まっていない文字が残るとき（$f_x(a,b)$・$\frac{\partial}{\partial s}g(s,t)$・$\nabla f(1,1)\cdot(a,b)$・
//! $\lim_{t\to0}\frac{f(ta,tb)-f(0,0)}t$）は、文字のまま計算した式で答え、等式はその式どうしを比べる。
//!
//! 今までの道が読める行（図・値）には何もしない。場合分けのある関数は、入れた引数が**一般の値のとき**の枝を使い、そう読んだことを注に書く

use std::collections::BTreeSet;

use super::calc::Calc;
use super::{formula, point, spelled::tell, taken, with_definitions};
use crate::exact::term::Term;
use crate::generic::Scan;
use crate::parser::Tok;
use crate::textbook::{Read, Sheet};

thread_local! {
    /// 定義の行の右辺を開いている間
    static DEFINING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// 定義の行の右辺を開く。引数の文字が残るのは当たり前なので、この段は何もしない
pub(super) fn quiet<T>(f: impl FnOnce() -> T) -> T {
    let before = DEFINING.replace(true);
    let out = f();
    DEFINING.set(before);
    out
}

/// 座標でもスライダーでもない、決まっていない文字
fn undecided(s: &Scan, sheet: &Sheet) -> bool {
    // 極限・和・積分の動く文字は、決まっていなくてよい
    let bound: Vec<&String> = (0..s.len_tokens())
        .filter_map(|k| match (s.tok(k), s.tok(k + 1), s.tok(k + 2)) {
            (Some(Tok::Op(o)), Some(Tok::LParen), Some(Tok::Var(v))) if !matches!(o.as_str(), "at" | "diff" | "dirv" | "ddir") => Some(v),
            _ => None,
        })
        .collect();
    s.names().iter().any(|n| !matches!(n.as_str(), "x" | "y" | "z") && !bound.contains(&n) && !taken(sheet, n))
}

/// 決まっていない文字そのものを微分しているか（∂u/∂x・u'）。u は決めていない関数で、動かない文字ではない
fn differentiated(s: &Scan, sheet: &Sheet) -> bool {
    let open = |k: usize| matches!(s.tok(k), Some(Tok::Var(v)) if crate::equation::coord_index(v).is_none() && !taken(sheet, v));
    (0..s.len_tokens()).any(|k| match s.tok(k) {
        Some(Tok::Op(o)) if matches!(o.as_str(), "diff" | "pdiff" | "bdiff" | "dirv" | "ddir") => s.close(k + 1).is_some_and(|e| open(e + 1)),
        Some(Tok::Op(o)) if matches!(o.as_str(), "grad" | "lap" | "div" | "curl") => open(k + 1),
        Some(Tok::Var(_)) => open(k) && s.tok(k + 1) == Some(&Tok::Prime),
        _ => false,
    })
}

/// ほかの行が、引数でない文字として使っているか（二重数の行 ε²=0・群の元 a∈G など。意味は、その行を読む段が知っている）
fn told(name: &str, sheet: &Sheet) -> bool {
    let coordinate = crate::equation::coord_index(name).is_some();
    !coordinate && sheet.others.iter().any(|l| {
        let own = l.split_once('=').and_then(|(h, _)| crate::parser::definition_head(&format!("{h}=0"))).is_some_and(|(_, args)| args.iter().any(|a| a == name));
        !own && crate::generic::uses(l, name)
    })
}

/// 向きに文字の入った方向微分 `@at(@dirv((a,b)) f,x,1,y,1)` を、定義の極限に
fn directions(line: &str, sheet: &Sheet) -> Option<String> {
    let s = Scan::new(line)?;
    let (mut out, mut from) = (String::new(), 0);
    for k in (0..s.len_tokens()).filter(|&k| s.tok(k) == Some(&Tok::Op("at".into())) && s.tok(k + 2) == Some(&Tok::Op("dirv".into()))) {
        let end = s.close(k + 1)?;
        let e = s.close(k + 3)?;
        let Some(Tok::Var(f)) = s.tok(e + 1).filter(|_| s.tok(e + 2) == Some(&Tok::Comma) && s.start(k) >= from) else { continue };
        let args = s.arguments(k + 1, end);
        let at: Vec<String> = args[1..].chunks(2).filter_map(|p| p.get(1).cloned()).collect();
        let Some(v) = super::direction::listed(s.arguments(k + 3, e).first()?, at.len()) else { continue };
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&super::spelled::along(f, &at, &v, 0, sheet));
        from = s.end(end);
    }
    (from > 0).then(|| out + &s.chars(from, s.len()))
}

/// 場合分けのある関数の呼び出しを、引数が一般の値のときの枝の式に。替えなければ None
fn generic(line: &str, calc: &Calc, sheet: &Sheet) -> Option<String> {
    let s = Scan::new(line)?;
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(f)) = s.tok(k).filter(|_| s.start(k) >= from && s.tok(k + 1) == Some(&Tok::LParen)) else { continue };
        let Some((letters, body)) = point::body(sheet, f) else { continue };
        let end = s.close(k + 1)?;
        let args = s.arguments(k + 1, end);
        if args.len() != letters.len() {
            return None;
        }
        let args = args.iter().map(|a| formula::read(a, calc).ok()).collect::<Option<Vec<_>>>()?;
        let t = point::branch(&body, &args, calc)?;
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&format!("({})", calc.engine(&t)?));
        from = s.end(end);
    }
    (from > 0).then(|| out + &s.chars(from, s.len()))
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let used = ["@diff(", "@lim(", "@dirv(", "@ddir(", "@grad", "@at("].iter().any(|w| line.contains(w)) || line.contains('\'');
    if DEFINING.get() || !used || line.contains(|c| "∈∉⦃⇔⇒∧∨¬∀∃≠<>≤≥;⟦".contains(c)) || line.matches('=').count() > 1 {
        return Ok(None);
    }
    // 座標で書いた左辺は、図の行
    let left = line.split_once('=').map(|p| p.0.trim());
    if matches!(left, Some("x" | "y" | "z" | "r")) {
        return Ok(None);
    }
    let Some(s) = Scan::new(line) else { return Ok(None) };
    let known = s.names().iter().any(|n| super::function(sheet, n).is_some());
    // 場合分けのある関数の、極限の極限（外の極限の文字は、内の極限では 0 でない一般の値）
    let nested = line.matches("@lim(").count() > 1 && s.names().iter().any(|n| super::function(sheet, n).is_some_and(|f| f.1.contains("@cases")));
    if !known || !(nested || undecided(&s, sheet)) || s.outside(|t| *t == Tok::Comma) {
        return Ok(None);
    }
    if differentiated(&s, sheet) || s.names().iter().any(|n| !taken(sheet, n) && told(n, sheet)) {
        return Ok(None);
    }
    let answer = with_definitions(sheet, || {
        let read = crate::expand::isolated(|| crate::views::look(line, sheet.params, &crate::equation::Space::standard(), [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0], true, ""));
        // 数値で調べただけの等式は、式のまま比べる
        let open = left.is_some() && read.as_ref().is_ok_and(|l| l.kind.contains("決められません"));
        if read.is_ok() && !nested && !open {
            return None;
        }
        let calc = Calc::new(sheet.params, BTreeSet::new());
        let line = directions(line, sheet).unwrap_or_else(|| line.to_string());
        let picked = generic(&line, &calc, sheet);
        if nested && picked.is_none() {
            return None;
        }
        let text = picked.clone().unwrap_or(line);
        let sides = text.split('=').map(|t| formula::read(t.trim(), &calc).ok()).collect::<Option<Vec<Term>>>()?;
        if sides.iter().any(Term::has_division_by_zero) {
            return None;
        }
        Some((text, picked.is_some(), sides.iter().map(|t| calc.neat(t)).collect::<Vec<_>>(), sides.iter().map(|t| calc.engine(&calc.neat(t))).collect::<Vec<_>>()))
    });
    let Some((text, picked, sides, engine)) = answer else { return Ok(None) };
    super::remember(super::slope::names(line, sheet));
    // 文字が残らなければ、数の行
    if let ([t], [Some(e)]) = (sides.as_slice(), engine.as_slice()) {
        if t.is_number() {
            return Ok(Some(e.clone()));
        }
    }
    let row = formula::row(&text, BTreeSet::new(), sheet, "式のまま計算すると", notes)?;
    let free: Vec<String> = s.names().into_iter().filter(|n| crate::equation::coord_index(n).is_none() && n != "t" && !taken(sheet, n) && engine.iter().flatten().any(|e| crate::generic::uses(e, n))).map(|n| crate::expand::screen_name(&n)).collect();
    if let Some(first) = free.first() {
        tell(notes, format!("{} は、値の決まっていない文字のまま計算しました（{first} = 1 のような行を足すと、その値で計算します）", free.join(", ")));
    }
    if picked && !nested {
        tell(notes, "場合分けは、入れた文字が一般の値のときの枝で計算しました（文字が 0 など、特別な値のときは別）".into());
    }
    if engine.iter().flatten().any(|e| e.contains('/') || e.contains("^(-") || e.contains("^((-")) {
        tell(notes, "分母が 0 になる値は除きます".into());
    }
    Ok(Some(row))
}
