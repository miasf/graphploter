//! 時刻を省いた・関数の形で書いた確率微分方程式を、時刻の付いた書き方に。
//!
//! | 書き方（届く文） | 直した文 |
//! |---|---|
//! | `dX=-2X dt+0.3dW` | `dX_(t)=-2X_(t) dt+0.3dW_(t)` |
//! | `dX(t)=-X(t)dt+dW(t)` と、ほかの行の `X(0)=1`・`@mean(X(1))` | `dX_(t)=…`・`X_0=1`・`@mean(X_1)` |
//!
//! 右辺に $dW$（宣言したブラウン運動なら、その名前も）のある行だけ。連立のほかの行 $dY=X\,dt$ も一緒に。
//! $W$・$d$・左辺の名前を、ほかの行・スライダーで決めていれば触らない（微分形式の等式 $dF=G\,dW$ など）

use super::{decided, sde};
use crate::eval::Params;
use crate::generic::Scan;
use crate::parser::{Rel, Tok};
use crate::views::written;

/// 字句 `k` の文字の名前
fn name(s: &Scan, k: usize) -> Option<&str> {
    match s.tok(k)? {
        Tok::Var(v) => Some(v),
        _ => None,
    }
}

/// 字句 `k` から `(t)`・`(1)`・`(0.5)` なら、その中の文と、次の字句の番号
fn at(s: &Scan, k: usize) -> Option<(String, usize)> {
    let end = (s.tok(k) == Some(&Tok::LParen) && s.close(k) == Some(k + 2)).then_some(k + 2)?;
    let time = s.chars(s.start(k + 1), s.end(k + 1));
    (time == "t" || time.parse::<f64>().is_ok()).then_some((time, end + 1))
}

/// 方程式の行 `dX=…`・`dX(t)=…`・`dX_(t)=…` の左辺の名前と、右辺の始まりの字句
fn head(s: &Scan) -> Option<(String, usize)> {
    let x = name(s, 1).filter(|x| name(s, 0) == Some("d") && *x != "t")?;
    let next = match s.tok(2) {
        Some(Tok::Sub) => at(s, 3)?.1,
        Some(Tok::LParen) => at(s, 2)?.1,
        _ => 2,
    };
    (s.tok(next) == Some(&Tok::Rel(Rel::Eq))).then(|| (x.to_string(), next + 1))
}

/// 右辺の微分 `d` の後ろの名前
fn differentials(s: &Scan, from: usize) -> Vec<&str> {
    (from..s.len_tokens()).filter(|&k| name(s, k) == Some("d")).filter_map(|k| name(s, k + 1)).collect()
}

pub(super) fn open(src: &str, rows: &mut [String], params: &Params) -> Option<String> {
    let own: Vec<String> = rows.to_vec();
    let lines: Vec<&str> = src.lines().chain(own.iter().map(String::as_str)).map(str::trim).filter(|l| !l.is_empty()).collect();
    if !lines.iter().any(|l| l.starts_with('d') && l.contains('=')) {
        return None;
    }
    let declared: Vec<String> = lines.iter().filter_map(|l| sde::wieners(l)).flatten().collect();
    let noise = |n: &str| declared.iter().any(|d| d == n) || n.strip_prefix('W').is_some_and(|r| r.trim_start_matches('_').bytes().all(|b| b.is_ascii_digit())) && !decided(n, &lines, params);
    let plain = |n: &str| !params.contains_key(n) && !lines.iter().any(|l| l.split_once('=').is_some_and(|(a, _)| crate::views::unwritten(a.trim()) == n));
    if !plain("d") {
        return None;
    }
    let scans: Vec<(Scan, String, usize)> = lines.iter().filter(|l| l.starts_with('d')).filter_map(|l| {
        let s = Scan::new(l)?;
        let (x, from) = head(&s).filter(|(x, _)| plain(x))?;
        Some((s, x, from))
    }).collect();
    if !scans.iter().any(|(s, _, from)| differentials(s, *from).iter().any(|n| noise(n))) {
        return None;
    }
    let names: Vec<String> = scans.iter().filter(|(s, _, from)| differentials(s, *from).iter().any(|n| *n == "t" || noise(n))).map(|r| r.1.clone()).collect();
    // 初期値だけを関数の形 X(0)=1 で書いた行も
    let start = |l: &&str| Scan::new(l).is_some_and(|s| {
        name(&s, 0).is_some_and(|n| names.iter().any(|x| x == n)) && at(&s, 1).is_some_and(|(t, next)| t != "t" && s.tok(next) == Some(&Tok::Rel(Rel::Eq)))
    });
    let called = scans.iter().any(|(s, x, _)| names.contains(x) && s.tok(2) == Some(&Tok::LParen)) || lines.iter().any(start);
    let changed = |l: &str| -> Option<String> {
        let s = Scan::new(l.trim())?;
        let equation = head(&s).is_some_and(|(x, _)| names.contains(&x));
        let (mut out, mut from) = (String::new(), 0);
        for k in 0..s.len_tokens() {
            let Some(n) = name(&s, k) else { continue };
            let moved = equation && k > 0 && name(&s, k - 1) == Some("d") && noise(n);
            if !(moved || names.iter().any(|x| x == n)) || s.tok(k + 1) == Some(&Tok::Sub) {
                continue;
            }
            // 方程式の外の X(1) は、初めの値がスライダー X_0 で届いても（関数の形だと分からなくても）時刻 1 の値
            let (time, next) = match at(&s, k + 1).filter(|(t, _)| if equation { called } else { t != "t" || called && !params.contains_key("t") }) {
                Some(found) => found,
                None if equation => ("t".to_string(), k + 1),
                None => continue,
            };
            out += &s.chars(from, s.start(k));
            let shown = if n.contains('_') && moved { format!("{{{}}}", n.replace('_', "")) } else { written(n) };
            out += &if time.bytes().all(|b| b.is_ascii_digit()) { format!("{shown}_{time}") } else { format!("{shown}_({time})") };
            from = s.end(next - 1);
        }
        (from > 0).then(|| out + &s.chars(from, s.len()))
    };
    let read: Vec<Option<String>> = src.lines().map(changed).collect();
    let new: Vec<Option<String>> = rows.iter().map(|r| changed(r)).collect();
    if read.iter().chain(&new).all(Option::is_none) {
        return None;
    }
    for (r, t) in rows.iter_mut().zip(new) {
        if let Some(t) = t {
            *r = t;
        }
    }
    Some(src.lines().zip(read).map(|(l, t)| t.unwrap_or_else(|| l.to_string())).collect::<Vec<_>>().join("\n"))
}
