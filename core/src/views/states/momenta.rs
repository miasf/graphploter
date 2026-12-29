//! 座標の文字を添字に持つ成分 $p_x$・$v_y$ の微分方程式 `\dot x = p_x`・`\dot p_x = -x`（解析力学の運動量・速度の成分）。
//!
//! 添字 $x$・$y$・$\theta$ は番号ではなく名前の一部なので、計算の名前 `{p_x}` にする。番号つきの連立 `\dot x_i = …` は [`super::numbered`]。
//! 読み替えるのは、その名前の時間の微分が書いてあって（`p_(x)'`・`@diff(t) p_(x)`）、添字の文字の番号の範囲（`x=1,…,n`）も `p_(x+1)` も無いときだけ

use crate::generic::body::Scan;
use crate::parser::Tok;

/// 番号には使わない、座標の文字
const COORDINATES: [&str; 11] = ["x", "y", "z", "r", "q", "rho", "theta", "vartheta", "phi", "varphi", "psi"];

fn var(t: Option<&Tok>) -> Option<&str> {
    match t {
        Some(Tok::Var(v)) => Some(v),
        _ => None,
    }
}

/// `k` 番目からの `p_(x)` の p と x
fn component(s: &Scan, k: usize) -> Option<(&str, &str)> {
    let (name, sub) = (var(s.tok(k))?, var(s.tok(k + 3))?);
    (s.tok(k + 1) == Some(&Tok::Sub) && s.tok(k + 2) == Some(&Tok::LParen) && s.tok(k + 4) == Some(&Tok::RParen) && name != sub && COORDINATES.contains(&sub)).then_some((name, sub))
}

/// `k` 番目の直前が時間の微分 `@diff(t)`・`@diff(t,2)`
fn after_time_derivative(s: &Scan, k: usize) -> bool {
    let Some(open) = (0..k).rev().find(|j| matches!(s.tok(*j), Some(Tok::Op(o)) if o == "diff")) else { return false };
    s.close(open + 1) == Some(k - 1) && var(s.tok(open + 2)) == Some("t")
}

/// 行が時間の微分を書いている成分
fn moving(line: &str) -> Vec<(String, String)> {
    let Some(s) = Scan::new(line) else { return Vec::new() };
    let n = s.len_tokens();
    let packed: String = line.chars().filter(|c| !c.is_whitespace()).collect();
    (0..n)
        .filter_map(|k| {
            // もう 1 つの名前になっている `{p_theta}'`（ほかの行の `p_(theta)(0)` をそろえる）
            if let Some((name, sub)) = var(s.tok(k)).and_then(|v| v.split_once('_')).filter(|(_, sub)| COORDINATES.contains(sub) && s.tok(k + 1) == Some(&Tok::Prime)) {
                return Some((name.to_string(), sub.to_string()));
            }
            let (name, sub) = component(&s, k)?;
            if s.tok(k + 5) != Some(&Tok::Prime) && !(k > 0 && after_time_derivative(&s, k)) {
                return None;
            }
            // 番号の範囲 x=[1,…,5]・1<=x<=n・x∈{1,2} か、番号の式 p_(x+1)
            let ranged = packed.contains(&format!("{sub}=[")) || packed.contains(&format!("<={sub}<=")) || packed.contains(&format!("{sub}∈"));
            let numbered = (0..n).any(|j| s.tok(j) == Some(&Tok::Sub) && s.tok(j + 1) == Some(&Tok::LParen) && s.close(j + 1).is_some_and(|e| e > j + 3 && (j + 2..e).any(|i| var(s.tok(i)) == Some(sub))));
            (!ranged && !numbered).then(|| (name.to_string(), sub.to_string()))
        })
        .collect()
}

fn renamed(line: &str, names: &[(String, String)]) -> Option<String> {
    let s = Scan::new(line).filter(|_| line.contains("_("))?;
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let Some((name, sub)) = component(&s, k) else { continue };
        if names.iter().any(|(n, a)| n == name && a == sub) {
            out += &s.chars(from, s.start(k));
            out += &format!("{{{name}_{sub}}}");
            from = s.end(k + 4);
        }
    }
    (from > 0).then(|| out + &s.chars(from, s.len()))
}

/// 一覧と、これから読む行を書き直す（変わらなければ None）
pub(crate) fn open(src: &str, rows: &mut [String]) -> Option<String> {
    let lines = || src.lines().chain(rows.iter().map(String::as_str));
    let names: Vec<(String, String)> = lines().filter(|l| l.contains('_') && l.contains('=')).flat_map(moving).collect();
    if names.is_empty() {
        return None;
    }
    for r in rows.iter_mut() {
        if let Some(new) = renamed(r, &names) {
            *r = new;
        }
    }
    let new: Vec<Option<String>> = src.lines().map(|l| renamed(l, &names)).collect();
    new.iter().any(Option::is_some).then(|| src.lines().zip(new).map(|(old, new)| new.unwrap_or(old.into())).collect::<Vec<_>>().join("\n"))
}
