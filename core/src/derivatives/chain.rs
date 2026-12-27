//! 引数を省いた合成の全微分 $\frac d{dt}f(x,y)=f_x(x,y)\,x'+f_y(x,y)\,y'$（ほかの行に $x(t)$・$y(t)$ があるとき）。
//!
//! 画面は、$\partial$ でない微分に空白の印を付けて `@diff( t) …` と渡す（[`super::total`]）。この行の中の、裸の $x$・$x'$ は $x(t)$・$x'(t)$。
//! 偏微分 $\frac{\partial}{\partial t}f(t,x)$・$f_t(t,x)$ は、$x$ を止めて微分してから $x(t)$ を入れる

use std::collections::BTreeSet;

use super::{formula, function, ratio, spelled::tell};
use crate::generic::Scan;
use crate::parser::Tok;
use crate::textbook::{Read, Sheet};

/// 字句 `k` が、空白の印の付いた微分なら、その文字
fn marked(s: &Scan, k: usize) -> Option<String> {
    (s.tok(k) == Some(&Tok::Op("diff".into())) && s.tok(k + 1) == Some(&Tok::LParen)).then_some(())?;
    let Some(Tok::Var(v)) = s.tok(k + 2) else { return None };
    s.chars(s.start(k + 1), s.start(k + 2)).contains(' ').then(|| v.clone())
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !line.contains("@diff( ") || line.matches('=').count() > 1 || line.contains(|c| "∈⦃⇔⇒∧∨¬∀∃≠<>≤≥".contains(c)) || matches!(line.split_once('=').map(|p| p.0.trim()), Some("x" | "y" | "z")) {
        return Ok(None);
    }
    let Some(s) = Scan::new(line) else { return Ok(None) };
    let Some(v) = (0..s.len_tokens()).find_map(|k| marked(&s, k)) else { return Ok(None) };
    // 動くもの: v だけの関数と決めた座標の文字
    let path = |n: &str| function(sheet, n).filter(|(a, _)| crate::equation::coord_index(n).is_some() && n != v && a.len() == 1 && a[0] == v).map(|f| f.1);
    if !s.names().iter().any(|n| path(n).is_some()) {
        return Ok(None);
    }
    // 点を書かない f・f_x に、引数を付ける
    let mut text = line.to_string();
    for n in s.names() {
        if let Some((letters, _)) = function(sheet, &n).filter(|f| f.0.len() > 1) {
            text = formula::called(&text, &n, &letters);
        }
    }
    let Some(new) = replaced(&text, &v, &path) else { return Ok(None) };
    let new = ratio::subscripts(&new, sheet, &mut Vec::new())?.unwrap_or(new).replace("@diff( ", "@diff(");
    super::remember(super::slope::names(line, sheet));
    let row = formula::row(&new, BTreeSet::new(), sheet, "式のまま計算すると", notes)?;
    let shown = |n: &String| crate::expand::screen_name(n);
    let list = s.names().iter().filter(|n| path(n).is_some()).map(|n| format!("{} は {}({v})", shown(n), shown(n))).collect::<Vec<_>>().join("、");
    tell(notes, format!("{list} と読みました（ほかの行の式を入れて、{v} で微分）"));
    Ok(Some(row))
}

/// 裸の $x$・$x'$ を、$t$ の式に。裸のものが 1 つも無ければ None
fn replaced(text: &str, v: &str, path: &dyn Fn(&str) -> Option<String>) -> Option<String> {
    let s = Scan::new(text)?;
    let (mut out, mut from, mut any, mut k) = (String::new(), 0, false, 0);
    let mut put = |out: &mut String, a: usize, new: &str, b: usize| {
        out.push_str(&s.chars(from, s.start(a)));
        out.push_str(new);
        from = s.end(b);
    };
    while k < s.len_tokens() {
        // 添字の文字は、微分する引数の名前
        if s.tok(k) == Some(&Tok::Sub) {
            k = s.close(k + 1)? + 1;
            continue;
        }
        // dx/dt は x'
        if let Some(e) = (s.tok(k) == Some(&Tok::Op("diff".into())) && s.tok(k + 2) == Some(&Tok::Var(v.into()))).then(|| s.close(k + 1)).flatten().filter(|e| *e == k + 3) {
            if let Some(body) = if let Some(Tok::Var(n)) = s.tok(e + 1) { path(n) } else { None } {
                let own = s.tok(e + 2) == Some(&Tok::LParen) && s.tok(e + 3) == Some(&Tok::Var(v.into())) && s.tok(e + 4) == Some(&Tok::RParen);
                any |= !own;
                let to = if own { e + 4 } else { e + 1 };
                put(&mut out, k, &format!("(@diff({v}) ({body}))"), to);
                k = to + 1;
                continue;
            }
        }
        // 偏微分 @diff(t) f(t,x)
        if matches!(s.tok(k), Some(Tok::Op(o)) if o == "diff") && marked(&s, k).is_none() {
            let mut j = k;
            while matches!(s.tok(j), Some(Tok::Op(o)) if o == "diff") {
                j = s.close(j + 1)? + 1;
            }
            let end = match (s.tok(j), s.tok(j + 1)) {
                (Some(Tok::Var(_)), Some(Tok::LParen)) => s.close(j + 1)?,
                (Some(Tok::LParen), _) => s.close(j)?,
                _ => return None,
            };
            let mut seen: Vec<String> = Vec::new();
            for i in j..end {
                if let Some(Tok::Var(n)) = s.tok(i) {
                    if path(n).is_some() && s.tok(i + 1) != Some(&Tok::LParen) && !seen.contains(n) {
                        seen.push(n.clone());
                    }
                }
            }
            if !seen.is_empty() {
                any = true;
                let puts: String = seen.iter().map(|n| format!(",{n},({})", path(n).unwrap_or_default())).collect();
                put(&mut out, k, &format!("@at({}{puts})", s.chars(s.start(k), s.end(end))), end);
            }
            k = end + 1;
            continue;
        }
        let Some(body) = (if let Some(Tok::Var(n)) = s.tok(k) { path(n) } else { None }) else {
            k += 1;
            continue;
        };
        let next = s.after_primes(k);
        let primes = next - k - 1;
        let slope = if primes == 0 { format!("({body})") } else { format!("(@diff({v},{primes}) ({body}))") };
        if s.tok(next) == Some(&Tok::LParen) {
            let e = s.close(next)?;
            let at = s.arguments(next, e).join(",");
            let new = if at.trim() == v { slope } else { format!("@at({slope},{v},({at}))") };
            any |= primes > 0;
            put(&mut out, k, &new, e);
            k = e + 1;
        } else {
            any = true;
            put(&mut out, k, &slope, next - 1);
            k = next;
        }
    }
    any.then(|| out + &s.chars(from, s.len()))
}
