//! 番号で書いた偏微分 $\partial_1f(1,2)$・$\partial_1\partial_2f$・$\partial_1^2f$・$D_1f$ を、引数の名前の添字 $f_x(1,2)$ に。
//!
//! 番号 $k$ は、$f$ を決めた行の $k$ 番目の引数。$\partial_1f(y,x)$ は、微分してから $(y,x)$ を入れたもの（$f_x(y,x)$）なので、
//! $\frac{\partial}{\partial x}\bigl(f(y,x)\bigr)$ とは読まない

use super::{function, taken};
use crate::generic::Scan;
use crate::parser::Tok;
use crate::textbook::{Read, Sheet};

/// 微分の回数の上限
const ORDER: usize = 8;

/// `k` から始まる番号つきの偏微分の並び `@diff(1) @diff(2)`・`@diff(1)^(2)`・`D_(1)`: 番号と、その後ろの位置
fn numbers(s: &Scan, mut k: usize, by_d: bool) -> Option<(Vec<usize>, usize)> {
    let whole = |k: usize| match s.tok(k) {
        Some(Tok::Num(v)) if v.fract() == 0.0 && (1.0..=9.0).contains(v) => Some(*v as usize),
        _ => None,
    };
    let mut out = Vec::new();
    loop {
        let open = match s.tok(k) {
            Some(Tok::Op(o)) if o == "diff" => k + 1,
            Some(Tok::Var(d)) if by_d && d == "D" && s.tok(k + 1) == Some(&Tok::Sub) => k + 2,
            _ => break,
        };
        if s.tok(open) != Some(&Tok::LParen) || s.close(open) != Some(open + 2) {
            break;
        }
        let n = whole(open + 1)?;
        k = open + 3;
        let mut times = 1;
        if s.tok(k) == Some(&Tok::Caret) {
            (times, k) = match s.tok(k + 1)? {
                Tok::LParen if s.close(k + 1) == Some(k + 3) => (whole(k + 2)?, k + 4),
                _ => (whole(k + 1)?, k + 2),
            };
        }
        out.extend(std::iter::repeat_n(n, times));
    }
    // ∂_1∂_2f = ∂_1(∂_2f) は、2 番目で先に微分する（f_{yx}）
    out.reverse();
    (!out.is_empty() && out.len() <= ORDER).then_some((out, k))
}

pub(crate) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    let by_d = line.contains("D_(");
    if !line.contains("@diff(") && !by_d {
        return Ok(None);
    }
    let Some(s) = Scan::new(line) else { return Ok(None) };
    let by_d = by_d && !taken(sheet, "D");
    let (mut out, mut from) = (String::new(), 0);
    let mut k = 0;
    while k < s.len_tokens() {
        let at = k;
        k += 1;
        let Some((list, f)) = numbers(&s, at, by_d) else { continue };
        let Some(Tok::Var(name)) = s.tok(f) else { continue };
        let Some((args, _)) = function(sheet, name).filter(|d| d.0.len() > 1) else { continue };
        if let Some(n) = list.iter().find(|n| **n > args.len()) {
            return Err(format!("{0} の引数は {1} 個なので、{n} 番目の引数では微分できません", crate::expand::pretty_name(name), args.len()));
        }
        // 番号や ' の付いた名前は、別の書き方
        if matches!(s.tok(f + 1), Some(Tok::Sub | Tok::Prime | Tok::Caret)) {
            continue;
        }
        let letters: Vec<String> = list.iter().map(|n| if args[n - 1].chars().count() > 1 { format!(" {} ", args[n - 1]) } else { args[n - 1].clone() }).collect();
        out += &s.chars(from, s.start(at));
        // 番号つきの名前 x_4 は添字に書けないので、微分の並びで
        if list.iter().any(|n| args[n - 1].contains(|c: char| c.is_ascii_digit())) {
            let by: String = list.iter().rev().map(|n| format!("@diff({}) ", crate::views::written(&args[n - 1]))).collect();
            let end = (s.tok(f + 1) == Some(&Tok::LParen)).then(|| s.close(f + 1)).flatten();
            match end {
                Some(e) => out += &format!(" {}{by}{},{}) ", super::named::NAME, crate::views::written(name), s.arguments(f + 1, e).join(",")),
                None => out += &format!(" {by}{}({}) ", crate::views::written(name), args.iter().map(|a| crate::views::written(a)).collect::<Vec<_>>().join(",")),
            }
            k = end.unwrap_or(f) + 1;
            from = s.end(k - 1);
            continue;
        }
        out += &format!(" {name}_({})", letters.concat().trim());
        if s.tok(f + 1) != Some(&Tok::LParen) {
            out += &format!("({})", args.join(","));
        }
        from = s.end(f);
        k = f + 1;
    }
    Ok((from > 0).then(|| out + &s.chars(from, s.len())))
}
