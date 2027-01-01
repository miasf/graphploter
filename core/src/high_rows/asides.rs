//! 図を描く行に添える、「どの点でも成り立つか」の答え。図と種類の文は変えず、注だけを足す。
//!
//! | 行 | 図 | 注 |
//! |---|---|---|
//! | `x>2⇒x^(2)>4`（∀ を書かない ⇒・⇔） | 文が成り立つ点の領域 | どの x でも成り立つ（真） |
//! | `x^(2)>4⇒x>2` | 同じ | いつでも成り立つ文ではない（偽）。反例: x = -17 |
//!
//! 答えは、∀ を付けた文 [`crate::judge::statement_row`] を今までの道で読んだもの。決められないときは、何も足さない。微分方程式の行の「ほかの行の y は、この方程式の解です」は `generic/dependent.rs`

use crate::eval::Params;
use crate::generic::Scan;
use crate::parser::Tok;

/// ∀ を付けた文の答え（種類の文）。行の注と種類の文は、元のまま
fn asked(text: &str, params: &Params) -> Option<String> {
    let before = crate::expand::kind_label();
    let mut out = None;
    crate::expand::trial(|| {
        crate::expand::clear_kind();
        if let Some(Ok(_)) = crate::judge::statement_row(text, params) {
            out = crate::expand::kind_label();
        }
        None::<()>
    });
    match before {
        Some(k) => crate::expand::set_kind(k),
        None => crate::expand::clear_kind(),
    }
    out
}

/// 使っている座標（スライダーと、ほかの行で決めた名前のほか）
fn coordinates(s: &Scan, params: &Params) -> Option<Vec<String>> {
    let names = s.names();
    let free: Vec<String> = names.into_iter().filter(|n| !params.contains_key(n) && !crate::expand::is_defined(n)).collect();
    let mut out: Vec<String> = free.iter().filter(|n| matches!(n.as_str(), "x" | "y" | "z")).cloned().collect();
    out.sort();
    (out.len() == free.len() && !out.is_empty()).then_some(out)
}

/// 括弧の外のカンマで分けた部分
fn outer(source: &str) -> Vec<&str> {
    let mut depth = 0i32;
    source
        .split(|c: char| {
            depth += i32::from(matches!(c, '(' | '[' | '⟦')) - i32::from(matches!(c, ')' | ']' | '⟧'));
            c == ',' && depth == 0
        })
        .collect()
}

/// ∀ を書かない含意・同値
fn implication(source: &str, params: &Params) -> Option<String> {
    if !source.contains(['⇒', '⇔']) || source.contains(['@', '⦃', ';', '∈']) {
        return None;
    }
    let s = Scan::new(source)?;
    s.find_outside(|t| matches!(t, Tok::Sym('⇒' | '⇔')))?;
    // カンマは、解の並び x = 1, 2 のものだけ（x = 1, y = 2 は、行の条件の並び）
    if s.outside(|t| *t == Tok::Comma) && outer(source).iter().skip(1).any(|p| p.split(['⇒', '⇔', '∧', '∨']).next().is_some_and(|v| v.contains(['=', '<', '>', '≤', '≥', '≠', '∣']))) {
        return None;
    }
    let at = coordinates(&s, params)?;
    let heads: String = at.iter().map(|v| format!("@forall({v}∈ℝ) ")).collect();
    let kind = asked(&format!("{heads}({source})"), params)?;
    if kind.starts_with("成り立つ（真）") {
        return Some(format!("どの {} でも成り立つ（真）", at.join(", ")));
    }
    kind.strip_prefix("成り立たない（偽）").map(|rest| format!("いつでも成り立つ文ではない（偽）{rest}"))
}

/// 座標の無い、文字だけの含意・同値に、省いた ∀ を補った文と、その注。i〜n は整数、ほかは実数
pub(super) fn letters_only(source: &str, params: &Params) -> Option<(String, String)> {
    if !source.contains(['⇒', '⇔']) || source.contains(['@', '⦃', ';', '∈']) {
        return None;
    }
    let s = Scan::new(source)?;
    s.find_outside(|t| matches!(t, Tok::Sym('⇒' | '⇔')))?;
    if s.outside(|t| *t == Tok::Comma) {
        return None;
    }
    let mut free: Vec<String> = s.names().into_iter().filter(|n| !params.contains_key(n) && !crate::expand::is_defined(n)).collect();
    free.sort();
    free.dedup();
    // 約数・合同式の文は整数の文として読む（judge/unsaid.rs）。括弧の前の f・φ は決めていない関数
    let called = |n: &String| (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Var(v)) if v == n) && s.tok(k + 1) == Some(&Tok::LParen));
    if source.contains('∣') || ["gcd", "lcm", "mod(", "%%"].iter().any(|w| source.contains(w)) || free.iter().any(|n| !matches!(n.as_str(), "a" | "b" | "c" | "k" | "m" | "n") && called(n)) {
        return None;
    }
    // 座標・時刻・点の名前（大文字）があれば、図の行か、ほかの読み
    let letter = |n: &String| n.starts_with(|c: char| c.is_ascii_lowercase()) && !matches!(n.as_str(), "x" | "y" | "z" | "t" | "r" | "e" | "d") && !n.contains('_');
    if free.is_empty() || free.len() > 6 || !free.iter().all(letter) {
        return None;
    }
    let whole = |n: &String| matches!(n.as_str(), "i" | "j" | "k" | "l" | "m" | "n");
    // ギリシャ文字は {alpha} と書く
    let written = |n: &String| if n.len() > 1 && !n.starts_with('{') && n.bytes().all(|b| b.is_ascii_alphabetic()) { format!("{{{n}}}") } else { n.clone() };
    // $\varepsilon$ は正の数
    let small = |n: &String| matches!(n.as_str(), "varepsilon" | "epsilon");
    let heads: String = free.iter().map(|n| format!("@forall({}∈{}) ", written(n), if whole(n) { "ℤ" } else if small(n) { "(0,∞)" } else { "ℝ" })).collect();
    let said = |of: &dyn Fn(&&String) -> bool| free.iter().filter(of).map(|n| crate::views::choice::greek(n)).collect::<Vec<_>>().join("、");
    let (real, integer) = (said(&|n| !whole(n) && !small(n)), said(&|n| whole(n)));
    let what = [(real, "実数"), (said(&|n| small(n)), "正の数"), (integer, "整数")].into_iter().filter(|(n, _)| !n.is_empty()).map(|(n, k)| format!("どの{k} {n} でも")).collect::<Vec<_>>().join("、");
    Some((format!("{heads}({source})"), format!("∀ が省かれていると読みました（{what}）")))
}

/// 図のある行の答えに、注を足す
pub(super) fn note(source: &str, params: &Params) {
    crate::angle_products::note();
    crate::generic::edges::note();
    if let Some(n) = implication(source, params) {
        crate::expand::add_note(&n);
    }
}
