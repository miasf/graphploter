//! 図を描く行に添える、「どの点でも成り立つか」の答え。図と種類の文は変えず、注だけを足す。
//!
//! | 行 | 図 | 注 |
//! |---|---|---|
//! | `x>2⇒x^(2)>4`（∀ を書かない ⇒・⇔） | 文が成り立つ点の領域 | どの x でも成り立つ（真） |
//! | `x^(2)>4⇒x>2` | 同じ | いつでも成り立つ文ではない（偽）。反例: x = -17 |
//! | `y'=2y`（ほかの行に `y(x)=e^(2x)`） | 解曲線 | y(x) = e^(2x) は、この方程式の解（真） |
//!
//! 答えは、∀ を付けた文 [`crate::judge::statement_row`] を今までの道で読んだもの。決められないときは、何も足さない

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

/// ∀ を書かない含意・同値
fn implication(source: &str, params: &Params) -> Option<String> {
    if !source.contains(['⇒', '⇔']) || source.contains(['@', '⦃', ';', '∈']) {
        return None;
    }
    let s = Scan::new(source)?;
    s.find_outside(|t| matches!(t, Tok::Sym('⇒' | '⇔')))?;
    if s.outside(|t| *t == Tok::Comma) {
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

/// 微分方程式の行の y を、ほかの行で決めた y(x) に
fn solution(source: &str, params: &Params) -> Option<String> {
    if !source.contains("y'") || source.contains([',', '@', ';']) || !source.contains('=') {
        return None;
    }
    let lines = super::others(source);
    let given: Vec<&str> = lines.iter().filter_map(|l| l.strip_prefix("y(x)")).filter_map(|r| r.trim_start().strip_prefix('=')).collect();
    let [body] = given.as_slice() else { return None };
    let body = body.trim();
    if body.contains(['=', ',', '\'']) || Scan::new(body)?.names().iter().any(|n| n == "y") {
        return None;
    }
    let chars: Vec<char> = source.chars().collect();
    let (mut text, mut k) = (String::new(), 0);
    while k < chars.len() {
        let near = |c: Option<&char>| c.is_some_and(|c| c.is_ascii_alphabetic() && *c != 'x' || matches!(c, '_' | '{' | '}'));
        if chars[k] != 'y' || k > 0 && near(chars.get(k - 1)) || chars.get(k + 1) == Some(&'_') {
            text.push(chars[k]);
            k += 1;
            continue;
        }
        let order = chars[k + 1..].iter().take_while(|c| **c == '\'').count();
        k += 1 + order;
        // y(x) と書いた引数
        if chars[k..].starts_with(&['(', 'x', ')']) {
            k += 3;
        }
        text += &match order {
            0 => format!("({body})"),
            1 => format!("(@diff(x) ({body}))"),
            n => format!("(@diff(x,{n}) ({body}))"),
        };
    }
    let s = Scan::new(&text)?;
    if coordinates(&s, params)? != ["x"] {
        return None;
    }
    let kind = asked(&format!("@forall(x∈ℝ) {text}"), params)?;
    let shown = super::shown(body);
    if kind.starts_with("成り立つ（真）") {
        return Some(format!("y(x) = {shown} は、この方程式の解（真）"));
    }
    kind.strip_prefix("成り立たない（偽）").map(|rest| format!("y(x) = {shown} は、この方程式の解ではない（偽）{rest}"))
}

/// 図のある行の答えに、注を足す
pub(super) fn note(source: &str, params: &Params) {
    if let Some(n) = implication(source, params).or_else(|| solution(source, params)) {
        crate::expand::add_note(&n);
    }
}
