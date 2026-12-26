//! 横に並べて転置で書いた縦のベクトル $u=\frac1{\sqrt2}(1,i)^{\mathsf T}$ の定義（文書 44）。
//!
//! 組 (1, i) はもともと縦のベクトルなので、転置の印のまま計算すると 1 行の行列になり、$u^*u$ が 2×2 の行列になる。
//! 定義の右辺で、組の後ろに何も掛けていない $(\dots)^{\mathsf T}$ の印を外す。数だけの $u=(1,2)^{\mathsf T}$ は、外積代数の道（[`crate::exterior`]）が前から縦と読む

use super::body::Scan;
use crate::parser::{Constant, Tok};

/// 印を外した行（変わらなければ None）
pub(super) fn upright(line: &str) -> Option<String> {
    cut(line, false)
}

/// 数だけの `ψ=(1,0,0,1)^(T)` の印も外した行（行列の積 ψψ^* を、ここで計算するとき）
pub(super) fn plain(line: &str) -> Option<String> {
    cut(line, true)
}

fn cut(line: &str, numbers: bool) -> Option<String> {
    if !line.contains(")^(T)") {
        return None;
    }
    let s = Scan::new(line)?;
    if !matches!(s.tok(0), Some(Tok::Var(_))) || s.tok(1) != Some(&Tok::Rel(crate::parser::Rel::Eq)) || (2..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Rel(_)))) {
        return None;
    }
    // ほかの定義の値を掛ける式（uv^T・A(1,2)^T）は、行の意味が変わりうるので触らない
    let mut cuts = Vec::new();
    let mut first = None;
    let mut k = 2;
    while k < s.len_tokens() {
        let close = if s.tok(k) == Some(&Tok::LParen) { s.close(k) } else { None };
        let Some(close) = close else {
            k += 1;
            continue;
        };
        let transposed = s.tok(close + 1) == Some(&Tok::Caret) && s.tok(close + 2) == Some(&Tok::LParen) && matches!(s.tok(close + 3), Some(Tok::Var(n)) if n == "T") && s.tok(close + 4) == Some(&Tok::RParen);
        if transposed && s.arguments(k, close).len() > 1 {
            let last = matches!(s.tok(close + 5), None | Some(Tok::Eof | Tok::Plus | Tok::Minus | Tok::Slash));
            let scaled = !matches!(s.tok(k - 1), Some(Tok::Var(_) | Tok::RMat));
            if !last || !scaled {
                return None;
            }
            first.get_or_insert(k);
            cuts.push((s.end(close), s.end(close + 4)));
            k = close + 5;
        } else {
            k += 1;
        }
    }
    let imaginary = (2..s.len_tokens()).any(|k| s.tok(k) == Some(&Tok::Const(Constant::I)));
    let whole = matches!(cuts.as_slice(), [(_, end)] if first == Some(2) && line.trim_end().chars().count() == *end);
    if cuts.is_empty() || whole && !imaginary && !numbers {
        return None;
    }
    let mut out = String::new();
    let mut from = 0;
    for (a, b) in cuts {
        out.push_str(&s.chars(from, a));
        from = b;
    }
    out.push_str(&s.chars(from, s.len()));
    Some(out)
}
