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

/// 図のある行の答えに、注を足す
pub(super) fn note(source: &str, params: &Params) {
    if let Some(n) = implication(source, params) {
        crate::expand::add_note(&n);
    }
}
