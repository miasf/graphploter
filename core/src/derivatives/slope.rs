//! 微分係数 $f'(a)$ だけの行で、有限の値が無いとき（$\sqrt[3]x$ の 0・とがった点）の答え。
//!
//! 今までの道が値を出せる点では何もしない（値・厳密値・図は変えない）。値が無い点では、差の商の片側の極限を求めて
//!
//! - 両側とも $+\infty$（$-\infty$）なら、傾きを $+\infty$ と答える（有限の微分係数は無い、と添える）
//! - 左右が違えば、微分できないことと、左右の値を言う

use super::{limit_of, number, with_definitions, Answer, Edge};
use crate::generic::Scan;
use crate::parser::Tok;
use crate::textbook::{Read, Sheet};

/// `f'(a)`・`@at(@diff(x) 式,x,a)` だけの行の、式（x の式の文）・見せる名前・点の文
fn point(line: &str) -> Option<(String, String, String)> {
    if !line.contains("'(") && !line.starts_with("@at(@diff(") {
        return None;
    }
    let s = Scan::new(line)?;
    match s.tok(0)? {
        // 座標の名前（x'(1)）は、x(…) が座標との積になるので読まない（`x(t)=…` の行の関数は `generic::edges` が読む）
        Tok::Var(f) if s.tok(1) == Some(&Tok::Prime) && s.tok(2) == Some(&Tok::LParen) && crate::equation::coord_index(f).is_none() => {
            let end = s.close(2).filter(|e| e + 1 == s.len_tokens())?;
            let args = s.arguments(2, end);
            let [a] = args.as_slice() else { return None };
            Some((format!("{}(x)", crate::views::written(f)), crate::expand::screen_name(f), a.clone()))
        }
        Tok::Op(o) if o == "at" && s.tok(1) == Some(&Tok::LParen) => {
            let end = s.close(1).filter(|e| e + 1 == s.len_tokens())?;
            let args = s.arguments(1, end);
            let [body, v, a] = args.as_slice() else { return None };
            let inner = body.trim().strip_prefix("@diff(x)")?;
            (v == "x").then(|| (inner.trim().to_string(), "この式".into(), a.clone()))
        }
        _ => None,
    }
}

pub(super) fn value(e: &Edge) -> Option<String> {
    Some(match e {
        Edge::At(t) => super::show::term_text(t)?,
        Edge::Up => "+∞".into(),
        Edge::Down => "−∞".into(),
        Edge::Swing(l, h) => format!("無し（差の商が {} と {} の間で振動）", super::show::term_text(l)?, super::show::term_text(h)?),
        Edge::Missing => "無し（定義されていない）".into(),
        Edge::Open(_) => return None,
    })
}

pub(super) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    let Some((f, name, a)) = point(line.trim()) else { return Ok(None) };
    // 決めた関数か、式のとき
    let known = Scan::new(&f).is_some_and(|s| s.names().iter().all(|n| n == "x" || super::taken(sheet, n) || sheet.params.contains_key(n)));
    if !known {
        return Ok(None);
    }
    let mut why: Option<String> = None;
    with_definitions(sheet, || {
        // 今までの道で値が出る・理由を言う点は、そのまま
        match crate::equation::eval_constant_with(line, sheet.params) {
            Ok(v) if v.0.is_finite() => return Ok(None),
            Ok(_) => {}
            Err(e) if e.contains(crate::expand::NOT_HOLOMORPHIC) => return Err(e),
            Err(e) => why = Some(e).filter(|e| e.contains("導関数は存在しません")),
        }
        // 値が複素数の f′(π)（f(z) = e^{iz}）も、今までの道
        let value_of = |e: &crate::parser::Expr| crate::discrete::complex_letters::value(e, sheet.params);
        if crate::parser::parse_with(line, &crate::expand::names()).is_ok_and(|e| value_of(&e).is_some_and(|(v, _)| v.im != 0.0)) {
            return Ok(None);
        }
        let at = |t: &str| Scan::new(&f).map(|s| replaced(&s, t));
        let (Some(here), Some(fx)) = (at(&format!("({a})")), at("x")) else { return Ok(None) };
        if number(&a, sheet).is_none() || number(&here, sheet).is_none() {
            return Ok(None);
        }
        let quotient = format!("((({fx})-({here}))/(x-({a})))");
        let (l, r) = (limit_of(&quotient, &a, -1, sheet), limit_of(&quotient, &a, 1, sheet));
        let at = super::point_text(&a, sheet);
        let head = if name == "この式" { "この点での傾き".to_string() } else { format!("{name}′({at})") };
        let infinite = |sign: &str, tex: &str, note: &str| {
            Ok(Some(super::answer(Answer { kind: format!("{head} = {sign}{note}（接線が縦の点で、有限の微分係数はありません）"), latex: tex.into() })))
        };
        super::remember(names(line, sheet));
        match (&l, &r) {
            (Edge::Up, Edge::Up) => infinite("+∞", r"+\infty", ""),
            (Edge::Down, Edge::Down) => infinite("−∞", r"-\infty", ""),
            (Edge::Missing, Edge::Up) => infinite("+∞", r"+\infty", "・右からだけ"),
            (Edge::Missing, Edge::Down) => infinite("−∞", r"-\infty", "・右からだけ"),
            (Edge::Up, Edge::Missing) => infinite("+∞", r"+\infty", "・左からだけ"),
            (Edge::Down, Edge::Missing) => infinite("−∞", r"-\infty", "・左からだけ"),
            // 決めた点の値を使う場合分け（x² sin(1/x) の 0）は、定義の極限の値
            (Edge::At(x), Edge::At(y)) if x == y => Ok(Some(crate::exact::latex::to_engine(x))),
            _ => match (value(&l), value(&r)) {
                (Some(l), Some(r)) => {
                    let head = why.take().unwrap_or_else(|| format!("x = {at} では微分できないので、導関数は存在しません"));
                    Err(format!("{head}（左からの微分係数は {l}、右からは {r}）"))
                }
                _ => Ok(None),
            },
        }
    })
}

/// 式の文の x に `t` を入れたもの
fn replaced(s: &Scan, t: &str) -> String {
    let (mut out, mut from) = (String::new(), 0);
    for k in s.uses("x") {
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(t);
        out.push(' ');
        from = s.end(k);
    }
    out.push_str(&s.chars(from, s.len()));
    out
}

pub(super) fn names(line: &str, sheet: &Sheet) -> Vec<String> {
    Scan::new(line).map(|s| s.names()).unwrap_or_default().into_iter().filter(|n| super::taken(sheet, n)).collect()
}
