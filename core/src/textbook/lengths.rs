//! 関数の定義の中の長さ $\lambda(A)$（文書 33 の残りの組 2）: $S(a,b)=a\,\lambda(A)+b\,\lambda(B)$・$m(S)=\frac1{\lambda(S)}\int_Sf(x)\,dx$。
//!
//! 行に直に書いた $\lambda(A)$ は、行の文のまま測度の道が読む。定義の中の $\lambda$ は、数の引数や積分と混ざると、その道に届かず
//! 「変数 lambda は使えません」になっていた。長さは定義どおり $\lambda(A)=\int_A1\,dx$ なので、定義の行の中だけ、この積分に直す。
//!
//! 直すのは、数直線の集合と分かるもの（一覧にある数直線の集合の名前か、本体の積分が $dx$ だけの集合の引数）だけ

use super::{Read, Sheet};
use crate::generic::Scan;
use crate::parser::Tok;
use crate::views::set_of_sets::{bare, name_of};

const LENGTH: &str = "lambda";

/// 一覧にある、数直線の集合の名前か
fn on_line(name: &str, sheet: &Sheet) -> bool {
    sheet.lines.iter().filter_map(|l| l.split_once('=')).filter(|(h, _)| name_of(h).as_deref() == Some(name)).any(|(_, r)| {
        let r = bare(r);
        // ⦃x∣…⦄（要素が文字 1 つ）か、区間
        let built = r.strip_prefix('⦃').and_then(|r| r.split_once('∣')).is_some_and(|(p, _)| !p.trim().is_empty() && p.trim().chars().all(char::is_alphanumeric));
        let ended = r.starts_with('[') || r.starts_with('(') && r.ends_with(']');
        built || ended && !r.contains('×')
    })
}

pub(super) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    if !line.contains("{lambda}") || sheet.params.contains_key(LENGTH) {
        return Ok(None);
    }
    let Some((head, body)) = line.split_once('=') else { return Ok(None) };
    let Some((name, params)) = head.trim().strip_suffix(')').and_then(|h| h.split_once('(')) else { return Ok(None) };
    if name.ends_with('_') || name_of(name).is_none_or(|n| n == LENGTH) || sheet.lines.iter().any(|l| l.split(['=', '(']).next().and_then(name_of).as_deref() == Some(LENGTH)) {
        return Ok(None);
    }
    let params: Vec<String> = params.split(',').filter_map(name_of).collect();
    let Some(s) = Scan::new(body) else { return Ok(None) };
    // λ(S) の S
    let mut found = Vec::new();
    for k in s.uses(LENGTH) {
        let (Some(Tok::LParen), Some(Tok::Var(v)), Some(Tok::RParen)) = (s.tok(k + 1), s.tok(k + 2), s.tok(k + 3)) else { return Ok(None) };
        found.push((k, v.clone()));
    }
    // 集合だけを受けて λ だけで書いた P(A) = λ(A)/λ(Ω) は、行に開いて今までの道が読む
    let measured = body.contains("@int") || body.contains("@lebint");
    if found.is_empty() || !measured && params.iter().all(|p| found.iter().any(|f| f.1 == *p)) {
        return Ok(None);
    }
    let flat = body.contains("{d_x}") && !["{d_y}", "{d_z}", "{d_A}"].iter().any(|d| body.contains(d));
    if !found.iter().all(|(_, v)| if params.contains(v) { flat } else { on_line(v, sheet) }) {
        return Ok(None);
    }
    let (mut out, mut from) = (String::new(), 0);
    for (k, v) in &found {
        let set = if v.chars().count() > 1 { format!("{{{v}}}") } else { v.clone() };
        out.push_str(&s.chars(from, s.start(*k)));
        out.push_str(&format!("(@intset((x,y),(x,y)∈{set}; {{d_x}})(1))"));
        from = s.end(k + 3);
    }
    out.push_str(&s.chars(from, s.len()));
    Ok(Some(format!("{head}={out}")))
}
