//! 前向きの微分で、途中の値に付ける名前のうち、ほかの意味にも読める名前を、その値に替える。
//!
//! - $w_1=1,\ w_2=0,\ w_3=w_1v_2+v_1w_2,\dots$: $w_5$ は座標の番号とも読める。$w$ の行どうしが使い合って値を決めているときは、途中の値
//! - $\dot v_1=1,\ \dot v_3=\dot v_1v_2+v_1\dot v_2,\dots$: $v_3$ を数の式で決めた行と $\dot v_3$ の行があるなら、$\dot v_3$ は導関数でなく 1 つの名前

use crate::eval::Params;
use crate::generic::Scan;
use crate::parser::{Rel, Tok};

/// 行 `名前 = 式` の、左辺の名前（プライムの数つき）と、右辺の始まりの字句
fn head(s: &Scan) -> Option<(String, usize, usize)> {
    let Tok::Var(v) = s.tok(0)? else { return None };
    let next = s.after_primes(0);
    (s.tok(next) == Some(&Tok::Rel(Rel::Eq)) && s.tok(next + 1).is_some()).then(|| (v.clone(), next - 1, next + 1))
}

/// 添字の番号つきの w か（字句では、`w_5` は `w5`、`w_1` は 4 番目の座標と同じ `w`）
fn coordinate(v: &str) -> bool {
    v.strip_prefix('w').is_some_and(|d| d.bytes().all(|b| b.is_ascii_digit()))
}

/// 一覧の行と、読む行を書き換える。替える名前が無ければ None
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Option<String> {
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
        let uses = |s: &Scan, from: usize| (from..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Var(u)) if s.after_primes(k) - k - 1 == n && decided(u, n) && (n > 0 || coordinate(u))));
        heads.iter().any(|h| h.1 == n && plain(h.3, h.2) && !(h.2..h.3.len_tokens()).any(|k| matches!(h.3.tok(k), Some(Tok::Var(u)) if *u == h.0) && h.3.after_primes(k) - k - 1 == n) && uses(h.3, h.2) && (h.0 == v || (h.2..h.3.len_tokens()).any(|k| matches!(h.3.tok(k), Some(Tok::Var(u)) if u == v) && h.3.after_primes(k) - k - 1 == n)))
    };
    let function = |v: &str| src.lines().any(|l| l.split_once('=').and_then(|(h, _)| crate::parser::definition_head(&format!("{h}=0"))).is_some_and(|d| d.0 == v));
    let mut change: Vec<(String, usize, String)> = Vec::new();
    for (v, n, from, s) in &heads {
        let fits = if *n == 0 { coordinate(v) && !params.contains_key(v) } else { *n <= 2 && decided(v, 0) && !function(v) && !matches!(v.as_str(), "x" | "y" | "z") };
        // どの行も、名前の全部が決まっている（微分方程式の y'=y や、x'=... の行を取らない）
        if !fits || !plain(s, *from) || !heads.iter().filter(|h| h.0 == *v && h.1 == *n).all(|h| plain(h.3, h.2)) || !chained(v, *n) || change.iter().any(|c| c.0 == *v && c.1 == *n) {
            continue;
        }
        change.push((v.clone(), *n, String::new()));
    }
    if change.is_empty() {
        return None;
    }
    // 名前の値を、使う名前から順に計算する（一覧の表は、数だけの行をスライダーと見て入れないため、値の式を直に入れる）
    let lines: Vec<String> = src.lines().map(|l| l.trim().to_string()).collect();
    let sheet = crate::textbook::Sheet::new(params, &lines, &[]);
    // 式で使う、ほかの数の名前（v_2=v_1^2）の値も
    let mut wanted = change.clone();
    for (v, n, from, s) in &heads {
        if *n == 0 && plain(s, *from) && !params.contains_key(v) && !wanted.iter().any(|w| w.0 == *v && w.1 == 0) {
            wanted.push((v.clone(), 0, String::new()));
        }
    }
    let mut known: Vec<(String, usize, String)> = Vec::new();
    for _ in 0..wanted.len() {
        let before = known.len();
        for (v, n, _) in &wanted {
            if known.iter().any(|k| k.0 == *v && k.1 == *n) {
                continue;
            }
            let Some(h) = heads.iter().find(|h| h.0 == *v && h.1 == *n) else { continue };
            let right = put(&h.3.from(h.2), &known);
            // まだ値の出ていない名前が残る
            let left = Scan::new(&right).is_none_or(|s| (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Var(u)) if wanted.iter().any(|c| c.0 == *u && c.1 == s.after_primes(k) - k - 1))));
            if left {
                continue;
            }
            if let Some(t) = super::with_definitions(&sheet, || super::number(&right, &sheet)) {
                known.push((v.clone(), *n, format!("({})", crate::exact::latex::to_engine(&t))));
            }
        }
        if known.len() == before {
            break;
        }
    }
    known.retain(|k| change.iter().any(|c| c.0 == k.0 && c.1 == k.1));
    if known.is_empty() {
        return None;
    }
    let sources: Vec<String> = heads.iter().filter(|h| known.iter().any(|k| k.0 == h.0 && k.1 == h.1)).flat_map(|h| h.3.names()).filter(|v| params.contains_key(v) || decided(v, 0)).collect();
    let mut changed = false;
    for r in rows.iter_mut() {
        let Some(s) = Scan::new(r.trim()) else { continue };
        let own = head(&s).and_then(|h| known.iter().find(|k| k.0 == h.0 && k.1 == h.1).map(|k| (h, k)));
        let new = match own {
            None => put(r.trim(), &known),
            // 名前を決める行: 値を見せる（スライダー・微分方程式にしない）
            Some((h, k)) if heads.iter().find(|x| x.0 == h.0 && x.1 == h.1).is_some_and(|x| x.3.from(0).trim() == r.trim()) => {
                let value = super::with_definitions(&sheet, || super::number(&k.2, &sheet)).and_then(|t| super::show::term_text(&t));
                let name = format!("{}{}", s.chars(0, s.end(0)).trim_matches(['{', '}']), "′".repeat(h.1));
                super::answer(super::Answer { kind: format!("{name} = {}（途中の値の名前と読みました）", value.unwrap_or_else(|| "…".into())), latex: String::new() })
            }
            // もう決まっている名前: 主張
            Some((h, k)) => format!("{}={}", k.2, put(&s.from(h.2), &known)),
        };
        if new != r.trim() {
            changed = true;
            super::ahead::tell(&new, sources.clone());
            *r = new;
        }
    }
    // 一覧のほかの行（名前を決める行は残す）
    let new: Vec<String> = lines.iter().map(|l| if Scan::new(l).and_then(|s| head(&s)).is_some_and(|h| known.iter().any(|k| k.0 == h.0 && k.1 == h.1)) { l.clone() } else { put(l, &known) }).collect();
    // 微分方程式と読まれる行は、もう使わない
    let new: Vec<String> = if changed { new.into_iter().filter(|l| Scan::new(l).and_then(|s| head(&s)).is_none_or(|h| !known.iter().any(|k| k.0 == h.0 && k.1 == h.1))).collect() } else { new };
    (new != lines).then(|| new.join("\n"))
}

/// 文の中の名前を、値の式に（関数の呼び出し $w_1(x)$ は触らない）
fn put(l: &str, known: &[(String, usize, String)]) -> String {
    let Some(s) = Scan::new(l) else { return l.to_string() };
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(v)) = s.tok(k) else { continue };
        let next = s.after_primes(k);
        let Some(c) = known.iter().find(|c| c.0 == *v && c.1 == next - k - 1 && s.tok(next) != Some(&Tok::LParen)) else { continue };
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&c.2);
        from = s.end(next - 1);
    }
    out + &s.chars(from, s.len())
}
