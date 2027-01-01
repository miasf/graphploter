//! 上の行で決めた関数の等式のうち、文字を求める方程式: $f(t)=t^2-2$ の下の $f(t)=0$・$f(t)=g(t)$・$f'(t)=0$。
//!
//! どの $t$ でも成り立つ式ではないが、解を求める式なので「偽。反例」とは言わず、解を答える。
//! 読むのは、左辺が $f(t)$・$f'(t)$（$f$ は上の行で決めた 1 変数の関数、$t$ は値も定義も無い 1 文字）で、右辺が数か、同じ文字の
//! $g(t)$・$g'(t)$ の行だけ。どの $t$ でも等しい行（$f(t)=g(t)$ が恒等式）・座標の行（図になる $f(x)=0$）は読まない

use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::exact::Outcome;
use crate::generic::Scan;
use crate::parser::Tok;

/// `f(t)`・`f''(t)` の形なら、関数の名前と文字
fn call(text: &str) -> Option<(String, String)> {
    let s = Scan::new(text.trim())?;
    let Tok::Var(f) = s.tok(0)? else { return None };
    let open = s.after_primes(0);
    let Tok::Var(v) = s.tok(open + 1)? else { return None };
    (!f.starts_with("vec_") && s.tok(open) == Some(&Tok::LParen) && s.tok(open + 2) == Some(&Tok::RParen) && s.len_tokens() == open + 3).then(|| (f.clone(), v.clone()))
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    Ok(told(line.trim(), sheet, notes))
}

fn told(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let (l, r) = t.split_once('=')?;
    let (l, r) = (l.trim(), r.trim());
    let (f, v) = call(l)?;
    let constant = r.strip_prefix('-').unwrap_or(r).trim().parse::<f64>().is_ok();
    let other = call(r).filter(|(_, w)| *w == v);
    if !constant && other.is_none() {
        return None;
    }
    let end = sheet.lines.iter().position(|x| x.trim() == t).unwrap_or(sheet.lines.len());
    // ただ 1 つの行で、四則などの式に決めた関数だけ
    let fixed = |f: &str| {
        let mut heads = sheet.lines[..end].iter().filter_map(|x| crate::parser::definition_head(x.trim()).filter(|h| h.0 == f));
        let one = heads.next().is_some_and(|h| h.1.len() == 1);
        // 曲線 c(t)=(cos t,sin t)・行列の値の関数は、数の方程式でない
        let number = |x: &String| x.split_once('=').is_some_and(|(_, r)| !r.contains([',', '⟦', '[']));
        let one = one && sheet.lines[..end].iter().filter(|x| crate::parser::definition_head(x.trim()).is_some_and(|h| h.0 == f)).all(number);
        one && heads.next().is_none()
    };
    if !fixed(&f) || other.as_ref().is_some_and(|(g, _)| !fixed(g)) {
        return None;
    }
    let plain = v.chars().count() == 1 && !matches!(v.as_str(), "x" | "y" | "z" | "w" | "r" | "e" | "i");
    if !plain || sheet.params.contains_key(&v) || crate::derivatives::taken(sheet, &v) {
        return None;
    }
    // 文字の範囲の行があれば、その範囲での主張かもしれない
    let about = |x: &String| x.trim() != t && crate::parser::definition_head(x.trim()).is_none() && crate::generic::uses(x, &v);
    if sheet.lines.iter().any(about) {
        return None;
    }
    let text = format!("{l}-({r})=0");
    // この行そのものを、f の 2 つ目の定義と読まない
    let lines: Vec<String> = sheet.lines.iter().filter(|x| x.trim() != t).cloned().collect();
    let (kind, latex) = crate::derivatives::with_definitions(&Sheet::new(sheet.params, &lines, &[]), || {
        let always = crate::views::look(&text, sheet.params, &crate::equation::Space::standard(), [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0], true, "").ok()?.kind;
        if always.starts_with("成り立つ（真）") || always.contains("成分") {
            return None;
        }
        let report = crate::exact::solve::equation_report(&text, sheet.params, crate::exact::DEFAULT_WORK / 5);
        let solved = report.as_ref().is_some_and(|r| matches!(r.outcome, Outcome::Found(_)) && !r.latex.is_empty());
        if !solved && !always.starts_with("成り立たない（偽）") {
            return None;
        }
        let latex = report.filter(|_| solved).map_or(String::new(), |r| r.latex);
        let name = crate::expand::screen_name(&v);
        let found = match latex.as_str() {
            "" => "どの値でも成り立つ式ではありません。厳密な解は求められませんでした",
            l if l.contains("実数の解はありません") => "実数の解はありません",
            l if l.contains("\\mathbb{R}") => return None,
            _ => "解は下の厳密な答えに",
        };
        Some((format!("{name} の方程式（上の行の関数の式で解きました）。{found}"), latex))
    })?;
    notes.push(format!("{} を求める式と読みました", crate::expand::screen_name(&v)));
    Some(answer(Answer { kind, latex }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_bare_call_is_read() {
        for (t, want) in [("f(t)", Some(("f", "t"))), ("f''(s)", Some(("f", "s"))), ("2f(t)", None), ("f(2t)", None), ("f(2)", None), ("t", None)] {
            assert_eq!(call(t), want.map(|(f, v)| (f.to_string(), v.to_string())), "{t}");
        }
    }
}
