//! 上の行で決めた関数の等式のうち、文字を求める方程式: $f(t)=t^2-2$ の下の $f(t)=0$・$f(t)=g(t)$・$f'(t)=0$。
//!
//! どの $t$ でも成り立つ式ではないが、解を求める式なので「偽。反例」とは言わず、解を答える。
//! 読むのは、左辺が $f(t)$・$f'(t)$（$f$ は上の行で決めた 1 変数の関数、$t$ は値も定義も無い 1 文字）で、右辺が数か、その文字 $t$ か、同じ文字の
//! $g(t)$・$g'(t)$ の行だけ。どの $t$ でも等しい行（$f(t)=g(t)$ が恒等式）・座標の行（図になる $f(x)=0$）は読まない

use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::exact::Outcome;
use crate::generic::Scan;
use crate::parser::Tok;

/// 解の LaTeX を、画面の文の字で。書けない命令が残れば None
fn written(latex: &str) -> Option<String> {
    let mut t = latex.to_string();
    while let Some(at) = t.find("\\frac{") {
        let (a, rest) = group(&t[at + 5..])?;
        let (b, rest) = group(rest)?;
        let side = |x: &str| if x.chars().filter(|c| !c.is_whitespace()).count() == 1 || x.starts_with('\\') && x[1..].chars().all(|c| c.is_ascii_alphabetic()) { x.to_string() } else { format!("({x})") };
        t = format!("{}{}/{}{rest}", &t[..at], side(a), side(b));
    }
    while let Some(at) = t.find("\\sqrt{") {
        let (a, rest) = group(&t[at + 5..])?;
        t = if a.chars().all(|c| c.is_ascii_digit()) { format!("{}√{a}{rest}", &t[..at]) } else { format!("{}√({a}){rest}", &t[..at]) };
    }
    for (a, b) in [("\\quad", " "), ("\\left(", "（"), ("\\right)", "）"), ("\\in\\mathbb{Z}", " は整数"), ("\\pi", "π"), ("\\pm", "±"), ("\\ ", " "), ("\\,", " "), ("\\cdot", "·"), ("\\ln", "ln "), ("=", " = "), ("+", " + "), (",", "、")] {
        t = t.replace(a, b);
    }
    let t = t.split_whitespace().collect::<Vec<_>>().join(" ").replace("（ ", "（").replace(" （", "（");
    (!t.contains(['\\', '{', '}'])).then_some(t)
}

/// `{…}` の中身と、その後ろ
fn group(t: &str) -> Option<(&str, &str)> {
    let mut depth = 0;
    let end = t.char_indices().find_map(|(k, c)| {
        depth += i32::from(c == '{') - i32::from(c == '}');
        (depth == 0).then_some(k)
    })?;
    Some((t.strip_prefix('{')?.get(..end - 1)?, &t[end + 1..]))
}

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
    // q'(s)=s は微分の公式の主張。f(t)=t は、不動点の方程式
    let fixed_point = r == v && !l.contains('\'');
    if !constant && !fixed_point && other.is_none() {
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
        let name = crate::expand::screen_name(&v);
        let values = report.as_ref().filter(|_| solved).and_then(|r| crate::discrete::unknown::listed(r, &name));
        let latex = report.filter(|_| solved).map_or(String::new(), |r| r.latex);
        let found = match latex.as_str() {
            "" => "どの値でも成り立つ式ではありません。厳密な解は求められませんでした".to_string(),
            l if l.contains("実数の解はありません") => "実数の解はありません".to_string(),
            l if l.contains("\\mathbb{R}") => return None,
            // 画面のこの行には厳密な答えの欄が出ないので、無限個の解 t=π/2+πn も文で書く
            l => values.filter(|v| !v.contains("厳密な答え")).unwrap_or_else(|| written(l).map_or_else(|| "厳密な解はありますが、この欄に書ける形ではありません".to_string(), |w| format!("解は {w}"))),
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
    fn solutions_are_written_in_words() {
        for (t, want) in [("t=\\frac{\\pi}{2}+\\pi n\\quad\\left(n\\in\\mathbb{Z}\\right)", Some("t = π/2 + π n（n は整数）")), ("t=\\pm \\sqrt{2}", Some("t = ± √2")), ("t=\\frac{1+\\sqrt{5}}{2}", Some("t = (1 + √5)/2")), ("t=\\operatorname{W}(2)", None)] {
            assert_eq!(written(t).as_deref(), want, "{t}");
        }
    }

    #[test]
    fn only_a_bare_call_is_read() {
        for (t, want) in [("f(t)", Some(("f", "t"))), ("f''(s)", Some(("f", "s"))), ("2f(t)", None), ("f(2t)", None), ("f(2)", None), ("t", None)] {
            assert_eq!(call(t), want.map(|(f, v)| (f.to_string(), v.to_string())), "{t}");
        }
    }
}
