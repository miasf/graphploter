//! 決めた測度の密度の書き方（文書 41 の CG4）。
//!
//! | 行 | 読み |
//! |---|---|
//! | $\frac{d\nu}{d\lambda}(2)$ | $\nu$ の $\lambda$ に対する密度の、点 2 での値 `@rnd(nu,{lambda},2)` |
//! | ほかの行で $\nu$ を決めてあるときの $d\nu=2x\,d\mu$・$d\nu=2x\,dx$ | $\nu(A)=\int_A2x\,d\mu$ という主張。密度の等式 `@rnd(nu,mu,x)=2x` |
//! | $\frac{d\nu}{d\mu}=2x$（`@rnd(nu,mu) =2x`） | 同じ |
//!
//! 前は、$d\nu$ を数の微分（0）と読んで、どんな密度を書いても「真」になった

use super::{Read, Sheet};
use crate::generic::Scan;
use crate::parser::Tok;

/// 測度の名前（`{lambda}` と、測度か集合の関数に決めた名前）か
fn measure(name: &str, sheet: &Sheet) -> bool {
    if name == "lambda" {
        return !sheet.params.contains_key(name);
    }
    !sheet.params.contains_key(name)
        && sheet.lines.iter().any(|l| {
            let Some((h, r)) = l.split_once('=') else { return false };
            let h = h.trim();
            let (density, h) = h.strip_prefix("d ").map_or((false, h), |h| (true, h.trim()));
            let own = h.split('(').next().is_some_and(|h| crate::views::unwritten(h.trim()) == name);
            let set = h.contains('(') && r.contains("@intset(") && Scan::new(h).is_some_and(|s| s.len_tokens() == 4 && matches!(s.tok(2), Some(Tok::Var(a)) if a.chars().next().is_some_and(char::is_uppercase)));
            own && (density || set || !h.contains('(') && ["{lambda}", "{delta}", "{count}", "@restrict", "@pointmass"].iter().any(|w| r.contains(w)))
        })
}

/// 字句 `k` からの `d nu`・`dm` の測度の名前と、終わりの次の字句。`dx` は長さの測度
fn differential(s: &Scan, k: usize, sheet: &Sheet) -> Option<(String, usize)> {
    let Tok::Var(v) = s.tok(k)? else { return None };
    if v == "d" {
        let Tok::Var(n) = s.tok(k + 1)? else { return None };
        if n == "x" {
            return Some(("lambda".into(), k + 2));
        }
        if !measure(n, sheet) {
            return None;
        }
        // ルベーグ分解の部分の名前 ν_ac・ν_s
        if s.tok(k + 2) == Some(&Tok::Sub) {
            let to = s.close(k + 3)?;
            let part = s.chars(s.end(k + 3), s.start(to));
            return matches!(part.trim(), "ac" | "s" | "pp" | "sc").then(|| (format!("{n}_({})", part.trim()), to + 1));
        }
        return Some((n.clone(), k + 2));
    }
    let n = v.strip_prefix('d')?;
    if n == "x" {
        return Some(("lambda".into(), k + 1));
    }
    measure(n, sheet).then(|| (n.to_string(), k + 1))
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let density = line.contains("d ") || line.contains("(d") || line.contains("@rnd(");
    if !density || line.contains(['∈', '⦃', '⇔', '⇒', '∧', '∨']) || line.contains("@int") {
        return Ok(None);
    }
    let Some(s) = Scan::new(line) else { return Ok(None) };
    let n = s.len_tokens();
    let name = |n: &str| n.split_once('_').map_or_else(|| crate::views::written(n), |(n, part)| format!("{}_{part}", crate::views::written(n)));
    let letter = |text: &str| if crate::generic::uses(text, "t") && !crate::generic::uses(text, "x") { "t" } else { "x" };
    let eq = (0..n).find(|k| s.tok(*k) == Some(&Tok::Rel(crate::parser::Rel::Eq)));
    // dν = f dμ
    if let (Some((nu, to)), Some(eq)) = (differential(&s, 0, sheet), eq) {
        let last = (eq + 1..n).rev().take(2).find_map(|k| differential(&s, k, sheet).filter(|d| d.1 == n).map(|d| (d.0, k)));
        let elsewhere = sheet.lines.iter().any(|l| l.trim() != line.trim() && l.split_once('=').is_some_and(|(h, _)| {
            let h = h.trim();
            crate::views::unwritten(h.strip_prefix("d ").unwrap_or(h).split('(').next().unwrap_or_default().trim()) == nu
        }));
        if let (true, true, Some((mu, at))) = (to == eq, elsewhere, last) {
            if nu != mu || mu == "lambda" {
                let f = s.chars(s.end(eq), s.start(at));
                let f = if f.trim().is_empty() { "1".to_string() } else { f.trim().to_string() };
                notes.push(format!("d{} = f d{} は、密度の等式と読みました", crate::expand::screen_name(&nu), crate::expand::screen_name(&mu)));
                return Ok(Some(format!("@rnd({},{},{})={f}", name(&nu), name(&mu), letter(&f))));
            }
        }
    }
    let (mut out, mut from, mut k) = (String::new(), 0, 0);
    while k < n {
        // ((d ν)/(d μ))(p)
        let ratio = || -> Option<(String, usize)> {
            (s.tok(k) == Some(&Tok::LParen) && s.tok(k + 1) == Some(&Tok::LParen)).then_some(())?;
            let end = s.close(k)?;
            let (nu, a) = differential(&s, k + 2, sheet)?;
            (s.tok(a) == Some(&Tok::RParen) && s.tok(a + 1) == Some(&Tok::Slash) && s.tok(a + 2) == Some(&Tok::LParen)).then_some(())?;
            let (mu, b) = differential(&s, a + 3, sheet)?;
            (b + 1 == end && s.tok(end + 1) == Some(&Tok::LParen)).then_some(())?;
            let to = s.close(end + 1)?;
            Some((format!("@rnd({},{},{})", name(&nu), name(&mu), s.arguments(end + 1, to).join(",")), to))
        };
        // 点を書かない密度の等式
        let bare = || -> Option<(String, usize)> {
            (s.tok(k) == Some(&Tok::Op("rnd".into())) && eq.is_some()).then_some(())?;
            let to = s.close(k + 1)?;
            let args = s.arguments(k + 1, to);
            (args.len() == 2 && s.tok(to + 1) != Some(&Tok::LParen)).then(|| (format!("@rnd({},{},{})", args[0], args[1], letter(line)), to))
        };
        let Some((text, to)) = ratio().or_else(bare) else {
            k += 1;
            continue;
        };
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&text);
        from = s.end(to);
        k = to + 1;
    }
    Ok((from > 0).then(|| out + &s.chars(from, s.len())))
}
