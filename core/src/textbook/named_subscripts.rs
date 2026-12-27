//! 行列を添字に付けた写像の名前 $T_A(x)=Ax$: 添字の $A$ は番号ではなく、名前の一部（計算の名前 `{T_A}`）。
//!
//! 添字が、別の行で行列と決めた名前で、`T_(A)(…)=…` の行があるときだけ。番号の族 $f_n(x)$ はそのまま。

use crate::generic::body::Scan;
use crate::parser::{Rel, Tok};

fn var(t: Option<&Tok>) -> Option<&str> {
    match t {
        Some(Tok::Var(v)) => Some(v),
        _ => None,
    }
}

/// 行の頭（か `k` 番目）が `T_(A)` なら、T と A
fn subscripted(s: &Scan, k: usize) -> Option<(&str, &str)> {
    let (name, sub) = (var(s.tok(k))?, var(s.tok(k + 3))?);
    (s.tok(k + 1) == Some(&Tok::Sub) && s.tok(k + 2) == Some(&Tok::LParen) && s.tok(k + 4) == Some(&Tok::RParen)).then_some((name, sub))
}

/// 行 `A=⟦…⟧`・`A={diag}(…)` の名前
fn matrix_name(line: &str) -> Option<String> {
    let s = Scan::new(line)?;
    let v = var(s.tok(0))?;
    (s.tok(1) == Some(&Tok::Rel(Rel::Eq)) && (s.tok(2) == Some(&Tok::LMat) || var(s.tok(2)) == Some("diag"))).then(|| v.to_string())
}

/// 行 `T_(A)(x)=…` の T と A
fn head(line: &str) -> Option<(String, String)> {
    let s = Scan::new(line)?;
    let (name, sub) = subscripted(&s, 0)?;
    let end = s.close(5).filter(|_| s.tok(5) == Some(&Tok::LParen))?;
    // 右辺がその行列を使うもの（最小多項式 m_A(λ)=… の主張は、名前を決める行ではない）
    let used = (end + 2..s.len_tokens()).any(|k| var(s.tok(k)) == Some(sub));
    (s.tok(end + 1) == Some(&Tok::Rel(Rel::Eq)) && used).then(|| (name.to_string(), sub.to_string()))
}

/// 一覧と、これから読む行を書き直す（変わらなければ None）
pub(crate) fn open(src: &str, rows: &mut [String]) -> Option<String> {
    let heads: Vec<(String, String)> = src.lines().chain(rows.iter().map(String::as_str)).filter(|l| l.contains("_(")).filter_map(|l| head(l)).collect();
    if heads.is_empty() {
        return None;
    }
    let matrices: Vec<String> = src.lines().filter_map(matrix_name).collect();
    let names: Vec<(String, String)> = heads.into_iter().filter(|(_, a)| matrices.contains(a)).collect();
    if names.is_empty() {
        return None;
    }
    for r in rows.iter_mut() {
        if let Some(new) = renamed(r, &names) {
            *r = new;
        }
    }
    let lines: Vec<Option<String>> = src.lines().map(|l| renamed(l, &names)).collect();
    lines.iter().any(Option::is_some).then(|| src.lines().zip(lines).map(|(old, new)| new.unwrap_or(old.into())).collect::<Vec<String>>().join("\n"))
}

fn renamed(line: &str, names: &[(String, String)]) -> Option<String> {
    let s = Scan::new(line).filter(|_| line.contains("_("))?;
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let Some((name, sub)) = subscripted(&s, k) else { continue };
        if names.iter().any(|(n, a)| n == name && a == sub) {
            out += &s.chars(from, s.start(k));
            out += &format!("{{{name}_{sub}}}");
            from = s.end(k + 4);
        }
    }
    (from > 0).then(|| out + &s.chars(from, s.len()))
}
