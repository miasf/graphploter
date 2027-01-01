//! 微分の演算子の和と積（文書 41 の CG2）: $(\partial_t+c\,\partial_x)f$・$(\partial_x+y)(\partial_x-y)f$。
//!
//! 右の演算子から順に掛ける: $(\partial_x+y)(\partial_x-y)f=\partial_x(g)+y\,g$（$g=\partial_xf-yf$）。だから、順を入れ替えると
//! 違う式になる（$(\partial_x+x)(\partial_x-x)f$ は $f''-f-x^2f$、逆の順は $f''+f-x^2f$）。
//!
//! 演算子と読むのは、括弧の中の項のどれかが**裸の微分** $\partial_x$（後ろに何も無い）で終わるときだけ。計量つきの勾配
//! $\nabla_gf=g^{-1}\nabla f$（$g$ は行列と決めた名前）も、ここで開く

use std::collections::BTreeSet;

use super::{formula, function, taken};
use crate::generic::Scan;
use crate::parser::Tok;
use crate::textbook::{Read, Sheet};

/// 微分 `@diff(x)`・`@diff(x,2)`・`@diff(x)^(2)` の、終わりの字句と文字と回数
fn bare(s: &Scan, k: usize) -> Option<(usize, String, usize)> {
    if !matches!(s.tok(k), Some(Tok::Op(o)) if o == "diff") || s.tok(k + 1) != Some(&Tok::LParen) {
        return None;
    }
    let end = s.close(k + 1)?;
    let Tok::Var(v) = s.tok(k + 2)? else { return None };
    let mut n = match (s.tok(k + 3), s.tok(k + 4)) {
        (Some(Tok::Comma), Some(Tok::Num(n))) if end == k + 5 => *n as usize,
        (Some(Tok::RParen), _) => 1,
        _ => return None,
    };
    let (next, m) = power(s, end + 1);
    n *= m;
    (1..=8).contains(&n).then(|| (next - 1, v.clone(), n))
}

/// 字句 `k` からの正の整数乗 `^(2)`・`^2` の、次の字句と回数（無ければ 1）
fn power(s: &Scan, k: usize) -> (usize, usize) {
    if s.tok(k) != Some(&Tok::Caret) {
        return (k, 1);
    }
    let ok = |n: &f64| n.fract() == 0.0 && (1.0..=8.0).contains(n);
    match (s.tok(k + 1), s.tok(k + 2), s.tok(k + 3)) {
        (Some(Tok::Num(n)), _, _) if ok(n) => (k + 2, *n as usize),
        (Some(Tok::LParen), Some(Tok::Num(n)), Some(Tok::RParen)) if ok(n) => (k + 4, *n as usize),
        _ => (k, 1),
    }
}

/// 括弧の中の項（符号と、字句の範囲）
fn terms(s: &Scan, open: usize, close: usize) -> Vec<(bool, usize, usize)> {
    let mut out = Vec::new();
    let (mut depth, mut from, mut minus) = (0i32, open + 1, false);
    for k in open + 1..=close {
        match s.tok(k) {
            Some(Tok::LParen | Tok::LBracket | Tok::LMat) => depth += 1,
            Some(Tok::RParen | Tok::RBracket | Tok::RMat) if k < close => depth -= 1,
            Some(t @ (Tok::Plus | Tok::Minus)) if depth == 0 => {
                if k > from {
                    out.push((minus, from, k));
                }
                (from, minus) = (k + 1, *t == Tok::Minus);
            }
            _ => {}
        }
    }
    if close > from {
        out.push((minus, from, close));
    }
    out
}

/// 項の終わりが、裸の微分か、演算子の括弧なら、その始まりの字句
fn tail(s: &Scan, from: usize, to: usize) -> Option<usize> {
    let ends = |k: usize| s.tok(k) == Some(&Tok::LParen) && s.close(k).is_some_and(|c| power(s, c + 1).0 == to);
    // 中を調べるのは、終わりの合う括弧だけ（合わない括弧の中まで調べると、入れ子 1 段ごとに時間が倍になる）
    (from..to).rev().find(|&k| bare(s, k).is_some_and(|b| b.0 + 1 == to) || ends(k) && operator(s, k).is_some())
}

/// 開く括弧 `k` が演算子の括弧 `(∂_x + y)`・`(∂_x + y)²` なら、次の字句
fn operator(s: &Scan, k: usize) -> Option<usize> {
    if s.tok(k) != Some(&Tok::LParen) {
        return None;
    }
    let close = s.close(k)?;
    // 括弧をくくり直しただけの ((∂_x + y)) は、中の括弧だけを見る（1 段ごとに中を 2 回ずつ調べると、30 段で終わらない）
    if s.tok(k + 1) == Some(&Tok::LParen) && s.close(k + 1) == Some(close.wrapping_sub(1)) {
        return operator(s, k + 1).map(|_| power(s, close + 1).0);
    }
    terms(s, k, close).iter().any(|t| tail(s, t.1, t.2).is_some()).then(|| power(s, close + 1).0)
}

/// 演算子の括弧（`k` から）を、式 `on` に掛けた文
fn apply(s: &Scan, k: usize, on: &str) -> String {
    let close = s.close(k).unwrap_or(k);
    let n = power(s, close + 1).1;
    let mut on = on.to_string();
    for _ in 0..n {
        let sum: String = terms(s, k, close).iter().map(|(minus, a, b)| format!("{}{}", if *minus { "-" } else { "+" }, term(s, *a, *b, &on))).collect();
        on = format!("({})", sum.trim_start_matches('+'));
    }
    on
}

/// 項 `[a, b)` を式 `on` に掛けた文。右の因子から
fn term(s: &Scan, a: usize, b: usize, on: &str) -> String {
    if a >= b {
        return on.into();
    }
    match tail(s, a, b) {
        Some(k) => {
            let inner = match bare(s, k) {
                Some((_, v, n)) => format!("(@diff({v}{}) ({on}))", if n > 1 { format!(",{n}") } else { String::new() }),
                None => apply(s, k, on),
            };
            term(s, a, k, &inner)
        }
        None => format!("(({})*{on})", s.chars(s.start(a), s.end(b - 1))),
    }
}

/// 演算子を掛ける相手: 終わりの字句・文・（括弧の無い関数の名前）
fn operand(s: &Scan, k: usize) -> Option<(usize, String, Option<String>)> {
    match s.tok(k)? {
        Tok::Var(f) => {
            let next = s.after_primes(k);
            if s.tok(next) == Some(&Tok::LParen) {
                let end = s.close(next)?;
                return Some((end, s.chars(s.start(k), s.end(end)), None));
            }
            (next == k + 1).then(|| (k, crate::views::written(f), Some(f.clone())))
        }
        Tok::LParen => {
            let end = s.close(k)?;
            Some((end, s.chars(s.start(k), s.end(end)), None))
        }
        Tok::Func(_) if s.tok(k + 1) == Some(&Tok::LParen) => {
            let end = s.close(k + 1)?;
            Some((end, s.chars(s.start(k), s.end(end)), None))
        }
        Tok::Func(_) if matches!(s.tok(k + 1), Some(Tok::Var(_))) => Some((k + 1, format!("({})", s.chars(s.start(k), s.end(k + 1))), None)),
        _ => None,
    }
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if let Some(t) = metric(line, sheet, notes) {
        return Ok(Some(t));
    }
    if !line.contains("@diff(") || !line.contains(')') {
        return Ok(None);
    }
    let Some(s) = Scan::new(line) else { return Ok(None) };
    // 相手の関数と、式の決まっていないもの
    let mut opaque = BTreeSet::new();
    let mut letters: Vec<String> = Vec::new();
    for v in ["x", "y", "z", "t"].into_iter().map(String::from).chain((0..s.len_tokens()).filter_map(|k| bare(&s, k).map(|b| b.1))) {
        if s.uses(&v).next().is_some() && !letters.contains(&v) {
            letters.push(v);
        }
    }
    let (mut out, mut from, mut k) = (String::new(), 0, 0);
    let mut named: Vec<(String, Vec<String>)> = Vec::new();
    while k < s.len_tokens() {
        let Some(next) = operator(&s, k) else {
            k += 1;
            continue;
        };
        // 続く演算子の括弧・裸の微分
        let mut chain = vec![k];
        let mut at = next;
        loop {
            if let Some(n) = operator(&s, at) {
                chain.push(at);
                at = n;
            } else if let Some(b) = bare(&s, at) {
                chain.push(at);
                at = b.0 + 1;
            } else {
                break;
            }
        }
        let Some((end, text, bare_name)) = operand(&s, at) else {
            return Err("微分の演算子の括弧の後ろに、掛ける関数を書いてください（例: (∂_t + c ∂_x) f）".into());
        };
        let mut on = text;
        let name = bare_name.or_else(|| if let (Some(Tok::Var(f)), true) = (s.tok(at), s.tok(at + 1) == Some(&Tok::LParen)) { Some(f.clone()) } else { None });
        if let Some(f) = name {
            match function(sheet, &f) {
                Some((args, _)) => {
                    if !on.ends_with(')') {
                        on = format!("{on}({})", args.join(","));
                    }
                }
                None if !taken(sheet, &f) && !sheet.params.contains_key(&f) && crate::equation::coord_index(&f).is_none() => {
                    let own = if on.ends_with(')') { s.arguments(at + 1, end) } else { letters.iter().filter(|l| **l != f).cloned().collect() };
                    on = format!("{}({})", crate::views::written(&f), own.join(","));
                    opaque.insert(f.clone());
                    named.push((f, own));
                }
                None => {}
            }
        }
        for c in chain.into_iter().rev() {
            on = if operator(&s, c).is_some() { apply(&s, c, &on) } else { term(&s, c, bare(&s, c).map_or(c, |b| b.0 + 1), &on) };
        }
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&on);
        out.push(' ');
        from = s.end(end);
        k = end + 1;
    }
    if from == 0 {
        return Ok(None);
    }
    out.push_str(&s.chars(from, s.len()));
    // 決めた関数の、括弧の無い名前も
    for f in s.names() {
        if let Some((args, _)) = function(sheet, &f).filter(|a| a.0.len() > 1) {
            out = formula::called(&out, &f, &args);
        }
    }
    for (f, own) in &named {
        out = formula::called(&out, f, own);
    }
    notes.push("微分の演算子は、右から順に掛けました".into());
    // 決めた関数の式だけの行は、図・値の道へ
    let equality = out.contains('=') && !out.trim_start().starts_with(['y', 'z']);
    // 初めの値のある行 (∂_t + c∂_x)u = 0, u(x,0) = … は、時間発展の行として読ませる
    if s.outside(|t| *t == Tok::Comma) {
        return Ok(Some(out));
    }
    // 時刻 t などの残る式は、図にできないので、式のまま答える
    let drawn = |v: &String| matches!(v.as_str(), "x" | "y" | "z") || sheet.params.contains_key(v);
    if opaque.is_empty() && !equality && letters.iter().all(drawn) {
        return Ok(Some(out));
    }
    super::remember(super::slope::names(line, sheet));
    formula::row(&out, opaque, sheet, "式のまま計算すると", notes).map(Some)
}

/// 計量つきの勾配 `@bdiff(g) f`（$\nabla_gf$。後退差分と同じ文で届く）: g を行列と決めた行があるときだけ
fn metric(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let at = line.find("@bdiff(")?;
    let s = Scan::new(line)?;
    let k = (0..s.len_tokens()).find(|k| matches!(s.tok(*k), Some(Tok::Op(o)) if o == "bdiff"))?;
    let Some(Tok::Var(g)) = s.tok(k + 2) else { return None };
    let matrix = sheet.lines.iter().any(|l| l.split_once('=').is_some_and(|(h, r)| crate::views::unwritten(h.split('(').next().unwrap_or_default().trim()) == *g && r.contains('⟦')));
    if !matrix || s.tok(k + 3) != Some(&Tok::RParen) {
        return None;
    }
    notes.push(format!("計量 {0} の勾配 {0}⁻¹∇f で計算しました", crate::expand::screen_name(g)));
    let rest = s.from(k + 4);
    let head: String = line[..at].to_string();
    Some(format!("{head}({})^(-1) @grad {rest}", crate::views::written(g)))
}
