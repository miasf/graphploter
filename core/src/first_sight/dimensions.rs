//! 中身を決めていない線型写像・行列・群の、次元と位数の規則:
//!
//! - $f:\mathbb R^5\to\mathbb R^3$ の宣言の下の $\dim\ker f+\dim\operatorname{Im}f=5$・$\dim\ker f\ge2$。
//!   階数 $r$ は $0\le r\le\min(5,3)$ のどれにもなるので、全部の $r$ で確かめる
//! - 交代群の指数 $[S_n:A_n]=2\ (n\ge2)$
//! - べき零の $A^k=O\Rightarrow\det A=0$（$k$ は自然数の文字）

use super::told;
use crate::textbook::Sheet;
use crate::views::set_of_sets::split;

fn squeezed(t: &str) -> String {
    t.chars().filter(|c| !c.is_whitespace()).collect()
}

/// `@mapdecl(f;5;3)` の名前・元の次元・先の次元
fn declared(line: &str) -> Option<(String, i64, i64)> {
    let t = squeezed(line);
    let parts: Vec<&str> = t.strip_prefix("@mapdecl(")?.strip_suffix(')')?.split(';').collect();
    let [f, m, n] = parts.as_slice() else { return None };
    Some((f.to_string(), m.parse().ok()?, n.parse().ok()?))
}

/// 階数が `r` のときの、次元だけの文の真偽。次元のほかに写像の名前があれば None
fn at_rank(text: &str, f: &str, from: i64, r: i64, sheet: &Sheet) -> Option<bool> {
    let mut t = squeezed(text);
    let kernel = [format!("@dim@ker{f}"), format!("@dim(@ker{f})"), format!("@dim@ker({f})"), format!("@nullity{f}")];
    let image = [format!("@dimIm{f}"), format!("@dim(Im{f})"), format!("@dimIm({f})"), format!("@dim@im{f}"), format!("@rank{f}"), format!("@rank({f})")];
    for w in &kernel {
        t = t.replace(w.as_str(), &format!("({})", from - r));
    }
    for w in &image {
        t = t.replace(w.as_str(), &format!("({r})"));
    }
    if t.contains(['@', ';', '∈', '⇒', '⇔', ',']) || super::names(&t).iter().any(|n| !sheet.params.contains_key(n)) {
        return None;
    }
    for (sign, holds) in [("<=", (|a, b| a <= b) as fn(f64, f64) -> bool), (">=", |a, b| a >= b), ("≤", |a, b| a <= b), ("≥", |a, b| a >= b), ("≠", |a, b| a != b), ("=", |a, b| a == b), ("<", |a, b| a < b), (">", |a, b| a > b)] {
        if let Some((a, b)) = t.split_once(sign) {
            if b.contains(['=', '<', '>', '≤', '≥', '≠']) {
                return None;
            }
            let value = |t: &str| crate::equation::eval_constant_with(t, sheet.params).ok().map(|v| v.0);
            return Some(holds(value(a)?, value(b)?));
        }
    }
    None
}

fn linear_map(line: &str, others: &[&str], sheet: &Sheet) -> Option<String> {
    if !line.contains("@dim") && !line.contains("@rank") {
        return None;
    }
    let (f, m, n) = others.iter().find_map(|l| declared(l).filter(|d| super::names(line).contains(&d.0)))?;
    // 写像のほかの行は、階数の条件だけ
    let given: Vec<&&str> = others.iter().filter(|l| declared(l).is_none() && super::names(l).contains(&f)).collect();
    let mut ranks = Vec::new();
    for r in 0..=m.min(n) {
        let fits = given.iter().map(|l| at_rank(l, &f, m, r, sheet)).collect::<Option<Vec<_>>>()?;
        if fits.iter().all(|x| *x) {
            ranks.push((r, at_rank(line, &f, m, r, sheet)?));
        }
    }
    if ranks.is_empty() {
        return None;
    }
    told(match ranks.iter().find(|r| !r.1) {
        None => format!("成り立つ（真）。{}どの線型写像 {f}: ℝ^{m} → ℝ^{n} でも（dim ker {f} = {m} − rank {f}、0 ≦ rank {f} ≦ {}）", if given.is_empty() { "" } else { "上の行の条件を満たす、" }, m.min(n)),
        Some((r, _)) => format!("成り立たない（偽）。反例: rank {f} = {r} のとき（dim ker {f} = {}）", m - r),
    })
}

/// 下の端 `n>=2`・`n>1` の、いちばん小さい整数
fn least(l: &str, n: &str) -> Option<i64> {
    let t = squeezed(l);
    let r = t.strip_prefix(n)?;
    r.strip_prefix(">=").or_else(|| r.strip_prefix('≥')).map(|v| (v, 0)).or_else(|| r.strip_prefix('>').map(|v| (v, 1))).and_then(|(v, k)| v.parse::<i64>().ok().map(|v| v + k))
}

fn alternating(line: &str, others: &[&str]) -> Option<String> {
    let t = squeezed(line);
    let (left, right) = t.split_once('=')?;
    let (s, a) = left.strip_prefix('[')?.strip_suffix(']')?.split_once(':')?;
    let index = |g: &str, h: &str| g.strip_prefix(h).map(|r| r.trim_start_matches('(').trim_end_matches(')').to_string());
    let (n, k) = (index(s, "S_")?, index(a, "A_")?);
    let right: i64 = right.parse().ok()?;
    if n != k || n.is_empty() {
        return None;
    }
    let from = match n.parse::<i64>() {
        Ok(v) => v,
        Err(_) if n.len() == 1 && n.chars().all(|c| c.is_ascii_lowercase()) => others.iter().find_map(|l| least(l, &n)).unwrap_or(1),
        Err(_) => return None,
    };
    if from < 1 {
        return None;
    }
    let single = n.parse::<i64>().is_ok();
    told(match (right, from) {
        (2, f) if f >= 2 => "成り立つ（真）。A_n は符号 sgn: S_n → {1, −1} の核で、n ≧ 2 なら互換があるので、指数は 2".into(),
        (1, 1) if single => "成り立つ（真）。S₁ = A₁".into(),
        (2, _) if !single => "成り立たない（偽）。反例: n = 1 のとき、S₁ = A₁ なので指数は 1（n ≧ 2 なら 2）".into(),
        (v, f) => format!("成り立たない（偽）。指数は {}（右辺 {v}）", if single && f == 1 { 1 } else { 2 }),
    })
}

/// $A^k=O\Rightarrow\det A=0$（$k$ は値を決めていない文字。数の $k$ は今までの道）
pub(super) fn nilpotent(line: &str, others: &[&str], sheet: &Sheet) -> Option<String> {
    let t = squeezed(line);
    let parts = split(&t, |c| c == '⇒');
    let [given, claim] = parts.as_slice() else { return None };
    let (base, k) = given.strip_suffix("=O")?.split_once("^(")?;
    let k = k.strip_suffix(')')?;
    let letter = |s: &str, upper: bool| s.len() == 1 && s.chars().all(|c| if upper { c.is_ascii_uppercase() } else { matches!(c, 'k' | 'm' | 'n' | 'p') });
    if !letter(base, true) || !letter(k, false) || base == "O" || sheet.params.contains_key(k) || sheet.names(base) {
        return None;
    }
    // k の条件は、自然数だけ
    if others.iter().any(|l| {
        let l = squeezed(l);
        super::names(&l).iter().any(|n| n == k) && !["∈ℕ", ">=1", "≥1", ">0"].iter().any(|w| l == format!("{k}{w}"))
    }) {
        return None;
    }
    let (left, zero) = claim.split_once('=')?;
    (zero == "0" && [format!("@det{base}"), format!("@det({base})"), format!("abs({base})")].iter().any(|w| w == left)).then_some(())?;
    told(format!("成り立つ（真）。どの大きさの正方行列 {base}・どの自然数 {k} でも（両辺の行列式を取ると (det {base})^{k} = 0）"))
}

pub(super) fn read(line: &str, others: &[&str], sheet: &Sheet) -> Option<String> {
    linear_map(line, others, sheet).or_else(|| alternating(line, others)).or_else(|| nilpotent(line, others, sheet))
}
