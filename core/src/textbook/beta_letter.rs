//! ベータ関数の公式 $B(p,q)=\frac{\Gamma(p)\Gamma(q)}{\Gamma(p+q)}$・$B(p,q)=\int_0^1x^{p-1}(1-x)^{q-1}dx$。
//!
//! 大文字の $B(p,q)$ は点 $B$ と組の積にも読めるので、$B$ を決めていない一覧の、両方の引数に決めていない文字のある等式で、
//! Γ か積分があるときだけベータ関数と読む（$B(p,q)=B(q,p)$ は、決めていない写像の性質）。`beta(p,q)` と書いた等式も、同じ式に開く

use super::{Read, Sheet};
use crate::generic::Scan;
use crate::parser::{Rel, Tok};

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    Ok(opened(line.trim(), sheet, notes))
}

fn opened(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let capital = t.contains("B(") || t.contains("B (");
    if !capital && !t.contains("beta") || t.contains(['⦃', '⟦', ';', '∈', '⇔']) {
        return None;
    }
    let s = Scan::new(t)?;
    s.find_outside(|k| matches!(k, Tok::Rel(Rel::Eq)))?;
    let taken = sheet.params.contains_key("B") || crate::expand::is_defined("B") || super::letter_rows::has_row("B");
    let known = |n: &String| sheet.params.contains_key(n) || crate::expand::is_defined(n);
    // 呼び出しの場所: 始め・終わりの字の番号と、2 つの引数
    let mut calls: Vec<(usize, usize, String, String)> = Vec::new();
    let mut letter = false;
    for k in 0..s.len_tokens() {
        let own = matches!(s.tok(k), Some(Tok::Var(n)) if n == "B") && !taken;
        if !(own || matches!(s.tok(k), Some(Tok::Func(crate::functions::Func::Beta)))) || s.tok(k + 1) != Some(&Tok::LParen) {
            continue;
        }
        let close = s.close(k + 1)?;
        let inner = s.chars(s.end(k + 1), s.start(close));
        let parts = crate::views::set_of_sets::split(&inner, |c| c == ',');
        let [p, q] = parts.as_slice() else { return None };
        if ![p, q].iter().all(|a| Scan::new(a).is_some_and(|a| a.names().iter().any(|n| !known(n) && !matches!(n.as_str(), "x" | "y" | "z")))) {
            return None;
        }
        letter |= own;
        calls.push((s.start(k), s.end(close), p.trim().to_string(), q.trim().to_string()));
    }
    if calls.is_empty() || letter && !t.contains("gamma") && !t.contains("@int(") {
        return None;
    }
    let mut out = String::new();
    let mut at = 0;
    for (from, to, p, q) in calls {
        out += &s.chars(at, from);
        out += &format!("((gamma({p})gamma({q}))/(gamma({p}+{q})))");
        at = to;
    }
    out += &s.chars(at, s.len());
    notes.push("B(p, q) は、ベータ関数 Γ(p)Γ(q)/Γ(p + q) と読みました".into());
    Some(out)
}
