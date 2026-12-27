//! 教科書で意味の決まっている名前。行で決めていないときだけ、定義のとおりの式にする。
//!
//! | 書き方 | 読み |
//! |---|---|
//! | $f(\mathbb H)$・$z\in\mathbb H$・$f(\mathbb D)$（$f(z)$ は複素数の関数） | 上半平面 $\{z\mid\operatorname{Im}z>0\}$・開円板 $\{z\mid\lvert z\rvert<1\}$ |
//! | $B_d(p,r)$（$d(x,y)=\dots$ の行がある） | 球 $\{q\mid d(q,p)<r\}$ |
//! | $\operatorname{proj}_uv$（$u$ がベクトルの行） | $\frac{u\cdot v}{u\cdot u}u$ |

use super::{Read, Sheet};
use crate::generic::body::Scan;
use crate::parser::{Rel, Tok};

fn var(t: Option<&Tok>) -> Option<&str> {
    match t {
        Some(Tok::Var(v)) => Some(v),
        _ => None,
    }
}

/// 名前 `n` で始まる行 `n=…`・`n(…)=…`・`n_(…)…=…` があるか
fn given(sheet: &Sheet, n: &str) -> bool {
    let head = |l: &str| -> Option<bool> {
        let s = Scan::new(l)?;
        let mut k = 1;
        if s.tok(k) == Some(&Tok::Sub) {
            k = s.close(k + 1)? + 1;
        }
        // proj_u v=(1,1) は、値の主張
        if s.tok(k) == Some(&Tok::LParen) {
            k = s.close(k)? + 1;
        }
        Some(var(s.tok(0)) == Some(n) && s.tok(k) == Some(&Tok::Rel(Rel::Eq)))
    };
    sheet.params.contains_key(n) || sheet.lines.iter().any(|l| l.contains('=') && head(l) == Some(true))
}

/// 組で決めたベクトルの行 `u=(1,1)` の、成分の数
fn size(sheet: &Sheet, n: &str) -> Option<usize> {
    sheet.lines.iter().find_map(|l| {
        let s = Scan::new(l)?;
        (var(s.tok(0)) == Some(n) && s.tok(1) == Some(&Tok::Rel(Rel::Eq)) && s.tok(2) == Some(&Tok::LParen) && s.close(2)? + 1 == s.len_tokens()).then(|| s.arguments(2, s.len_tokens() - 1).len()).filter(|n| (2..=3).contains(n))
    })
}

fn function<'a>(sheet: &'a Sheet, n: &str) -> Option<&'a (Vec<String>, String)> {
    sheet.functions().get(n)
}

fn complex(v: &str) -> bool {
    matches!(v, "z" | "w" | "zeta")
}

/// 字句 `k` からの、名前か括弧の組（終わりの字句の次と、文）
fn operand(s: &Scan, k: usize) -> Option<(usize, String)> {
    let end = if s.tok(k) == Some(&Tok::LParen) { s.close(k)? } else { var(s.tok(k)).map(|_| k)? };
    Some((end + 1, s.chars(s.start(k), s.end(end))))
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let marks = ["{vec_H}", "{vec_D}", "B_(", "{proj}_"];
    if !marks.iter().any(|m| line.contains(m)) {
        return Ok(None);
    }
    let Some(s) = Scan::new(line) else { return Ok(None) };
    let (mut out, mut from, mut k) = (String::new(), 0, 0);
    while k < s.len_tokens() {
        let new = plane(&s, k, sheet, notes).or_else(|| ball(&s, k, sheet, notes)).or_else(|| projection(&s, k, sheet));
        let Some((end, text)) = new else {
            k += 1;
            continue;
        };
        out += &s.chars(from, s.start(k));
        out += &text;
        from = s.end(end - 1);
        k = end;
    }
    Ok((from > 0).then(|| out + &s.chars(from, s.len())))
}

/// $\mathbb H$・$\mathbb D$: 複素数の関数の引数か、$z\in$ の右
fn plane(s: &Scan, k: usize, sheet: &Sheet, notes: &mut Vec<String>) -> Option<(usize, String)> {
    let name = var(s.tok(k)).filter(|n| matches!(*n, "vec_H" | "vec_D") && !given(sheet, n))?;
    let before = |j: usize| k.checked_sub(j).and_then(|i| s.tok(i));
    let image = before(1) == Some(&Tok::LParen) && s.tok(k + 1) == Some(&Tok::RParen) && var(before(2)).and_then(|f| function(sheet, f)).is_some_and(|(args, _)| matches!(args.as_slice(), [v] if complex(v)));
    let member = before(1) == Some(&Tok::Sym('∈')) && var(before(2)).is_some_and(complex);
    if !image && !member {
        return None;
    }
    let (text, said) = if name == "vec_H" { ("⦃z∣(z∈ℂ)∧( Im (z)>0)⦄", "ℍ は上半平面 {z ∣ Im z > 0}") } else { ("⦃z∣(z∈ℂ)∧(abs(z)<1)⦄", "𝔻 は開円板 {z ∣ |z| < 1}") };
    if !notes.iter().any(|n| n == said) {
        notes.push(said.into());
    }
    Some((k + 1, text.into()))
}

/// 距離 $d$ の開いた球 $B_d(p,r)$
fn ball(s: &Scan, k: usize, sheet: &Sheet, notes: &mut Vec<String>) -> Option<(usize, String)> {
    if var(s.tok(k)) != Some("B") || s.tok(k + 1) != Some(&Tok::Sub) || s.close(k + 2) != Some(k + 4) || given(sheet, "B") {
        return None;
    }
    let d = var(s.tok(k + 3))?;
    function(sheet, d).filter(|f| f.0.len() == 2)?;
    let end = s.close(k + 5).filter(|_| s.tok(k + 5) == Some(&Tok::LParen))?;
    let parts = s.arguments(k + 5, end);
    let [center, radius] = parts.as_slice() else { return None };
    // 中心の成分の数だけの座標で
    let dims = Scan::new(center).and_then(|c| match c.tok(0) {
        Some(Tok::LParen) if c.close(0)? + 1 == c.len_tokens() => Some(c.arguments(0, c.len_tokens() - 1).len()),
        Some(Tok::Var(v)) if c.len_tokens() == 1 => size(sheet, v),
        _ => None,
    });
    let point = match dims {
        Some(2) => "(x,y)",
        Some(3) => "(x,y,z)",
        Some(_) => return None,
        None => "x",
    };
    let said = format!("B_{0}(p, r) は、距離 {0} の開いた球 {{q ∣ {0}(q, p) < r}}", crate::expand::screen_name(d));
    if !notes.contains(&said) {
        notes.push(said);
    }
    Some((end + 1, format!("⦃{point}∣{}({point},{})<{}⦄", s.chars(s.start(k + 3), s.end(k + 3)).trim(), center.trim(), radius.trim())))
}

/// 正射影 $\operatorname{proj}_uv$
fn projection(s: &Scan, k: usize, sheet: &Sheet) -> Option<(usize, String)> {
    if var(s.tok(k)) != Some("proj") || s.tok(k + 1) != Some(&Tok::Sub) || s.close(k + 2) != Some(k + 4) || given(sheet, "proj") {
        return None;
    }
    let u = var(s.tok(k + 3)).filter(|u| size(sheet, u).is_some())?;
    let (end, v) = operand(s, k + 5)?;
    let u = crate::views::written(u);
    Some((end, format!("((({u}·{v})/({u}·{u})){u})")))
}
