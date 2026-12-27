//! 前向きの微分で、途中の値に付ける名前のうち、ほかの意味にも読める名前を、ふつうの名前に替える。
//!
//! - $w_1=1,\ w_2=0,\ w_3=w_1v_2+v_1w_2,\dots$: $w_5$ は座標の番号とも読める。$w$ の行どうしが使い合って値を決めているときは、途中の値
//! - $\dot v_1=1,\ \dot v_3=\dot v_1v_2+v_1\dot v_2,\dots$: $\dot v_3$ の行があり、$v_3$ が関数でないなら、$\dot v_3$ は導関数でなく 1 つの名前

use crate::eval::Params;
use crate::generic::Scan;
use crate::parser::{Rel, Tok};

/// 行 `名前 = 式` の、左辺の名前（プライムの数つき）と、右辺の始まりの字句
fn head(s: &Scan) -> Option<(String, usize, usize)> {
    let Tok::Var(v) = s.tok(0)? else { return None };
    let next = s.after_primes(0);
    (s.tok(next) == Some(&Tok::Rel(Rel::Eq)) && s.tok(next + 1).is_some()).then(|| (v.clone(), next - 1, next + 1))
}

/// 添字の番号つきの w か（`w_5` は 1 つの名前 `w5`）
fn coordinate(v: &str) -> bool {
    v.strip_prefix('w').is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))
}

/// 一覧の行と、読む行を書き換える。替える名前が無ければ None
pub(super) fn open(src: &str, rows: &mut [String], params: &Params) -> Option<String> {
    if !src.contains("w_") && !src.contains('\'') {
        return None;
    }
    let scans: Vec<Scan> = src.lines().filter_map(|l| Scan::new(l.trim())).collect();
    let heads: Vec<(String, usize, usize, &Scan)> = scans.iter().filter_map(|s| head(s).map(|(v, n, k)| (v, n, k, s))).collect();
    let decided = |v: &str, n: usize| heads.iter().any(|h| h.0 == v && h.1 == n);
    // 右辺に x・y・z があれば、図形の行
    let plain = |s: &Scan, from: usize| (from..s.len_tokens()).all(|k| !matches!(s.tok(k), Some(Tok::Var(v)) if matches!(v.as_str(), "x" | "y" | "z" | "t")) && !matches!(s.tok(k), Some(Tok::Rel(_) | Tok::Comma)));
    // 決めた名前の式で決まる名前
    let chained = |v: &str, n: usize| {
        let uses = |s: &Scan, from: usize| (from..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Var(u)) if (u != v) && s.after_primes(k) - k - 1 == n && decided(u, n) && (n > 0 || coordinate(u))));
        heads.iter().any(|h| h.1 == n && plain(h.3, h.2) && uses(h.3, h.2) && (h.0 == v || (h.2..h.3.len_tokens()).any(|k| matches!(h.3.tok(k), Some(Tok::Var(u)) if u == v) && h.3.after_primes(k) - k - 1 == n)))
    };
    let function = |v: &str| src.lines().any(|l| l.split_once('=').and_then(|(h, _)| crate::parser::definition_head(&format!("{h}=0"))).is_some_and(|d| d.0 == v));
    let mut change: Vec<(String, usize, String)> = Vec::new();
    for (v, n, from, s) in &heads {
        let fits = if *n == 0 { coordinate(v) && !params.contains_key(v) } else { *n <= 2 && !function(v) && !matches!(v.as_str(), "x" | "y" | "z") };
        // どの行も、名前の全部が決まっている（微分方程式の y'=y や、x'=... の行を取らない）
        if !fits || !plain(s, *from) || !heads.iter().filter(|h| h.0 == *v && h.1 == *n).all(|h| plain(h.3, h.2)) || !chained(v, *n) || change.iter().any(|c| c.0 == *v && c.1 == *n) {
            continue;
        }
        let (base, digits) = crate::expand::split_subscript(v).unwrap_or((v.as_str(), ""));
        let base = crate::expand::screen_name(base);
        if !base.chars().all(|c| c.is_ascii_alphabetic()) {
            continue;
        }
        let name = format!("{}{base}", if *n == 0 { "value".to_string() } else { "dot".repeat(*n) });
        change.push((v.clone(), *n, if digits.is_empty() { format!("{{{name}}}") } else { format!("{{{name}}}_{digits}") }));
    }
    if change.is_empty() {
        return None;
    }
    let to = |l: &str| {
        let Some(s) = Scan::new(l) else { return l.to_string() };
        let (mut out, mut from) = (String::new(), 0);
        for k in 0..s.len_tokens() {
            let Some(Tok::Var(v)) = s.tok(k) else { continue };
            let next = s.after_primes(k);
            let Some(c) = change.iter().find(|c| c.0 == *v && c.1 == next - k - 1 && s.tok(next) != Some(&Tok::LParen)) else { continue };
            out.push_str(&s.chars(from, s.start(k)));
            out.push_str(&format!(" {} ", c.2));
            from = s.end(next - 1);
        }
        out + &s.chars(from, s.len())
    };
    // 名前を決める行そのものは、書いてあるとおりに見せる
    for r in rows.iter_mut() {
        if Scan::new(r.trim()).and_then(|s| head(&s)).is_none_or(|h| !change.iter().any(|c| c.0 == h.0 && c.1 == h.1)) || !src.lines().any(|l| l.trim() == r.trim()) {
            *r = to(r).trim().to_string();
        }
    }
    Some(src.lines().map(|l| to(l).trim().to_string()).collect::<Vec<_>>().join("\n"))
}
