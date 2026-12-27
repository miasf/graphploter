//! 横に並べて転置で書いた縦のベクトル $u=\frac1{\sqrt2}(1,i)^{\mathsf T}$ の定義（文書 44）。
//!
//! 組 (1, i) はもともと縦のベクトルなので、転置の印のまま計算すると 1 行の行列になり、$u^*u$ が 2×2 の行列になる。
//! 定義の右辺で、組の後ろに何も掛けていない $(\dots)^{\mathsf T}$ の印を外す。数だけの $u=(1,2)^{\mathsf T}$ は、外積代数の道（[`crate::exterior`]）が前から縦と読む

use super::body::Scan;
use crate::parser::{Constant, Tok};

/// 印を外した行・成分で書き出した対角行列（変わらなければ None）
pub(super) fn upright(line: &str) -> Option<String> {
    diagonal(line).or_else(|| cut(line, false))
}

/// $C=\operatorname{diag}(2,3,5)$ と名前を付けた行を、成分で書いた行列 `C=⟦2,0,0;0,3,0;0,0,5⟧` に（行列を行の文で探す所が、
/// どちらの書き方でも同じに読むように）。成分に大文字の名前（行列かもしれない）があるもの・4 次以上は、そのまま
fn diagonal(line: &str) -> Option<String> {
    if !line.contains("{diag}") {
        return None;
    }
    let s = Scan::new(line)?;
    let var = |k: usize| match s.tok(k) {
        Some(Tok::Var(v)) => Some(v.as_str()),
        _ => None,
    };
    var(0)?;
    let whole = s.tok(1) == Some(&Tok::Rel(crate::parser::Rel::Eq)) && var(2) == Some("diag") && s.tok(3) == Some(&Tok::LParen) && s.close(3) == s.len_tokens().checked_sub(1);
    let args = if whole { s.arguments(3, s.close(3)?) } else { return None };
    let scalar = (4..s.len_tokens()).all(|k| s.tok(k) != Some(&Tok::LMat) && var(k).is_none_or(|v| v.starts_with(char::is_lowercase)));
    if !(2..=3).contains(&args.len()) || !scalar {
        return None;
    }
    let row = |i: usize| (0..args.len()).map(|j| if i == j { args[i].trim() } else { "0" }).collect::<Vec<_>>().join(",");
    Some(format!("{}⟦{}⟧", s.chars(0, s.end(1)), (0..args.len()).map(row).collect::<Vec<_>>().join(";")))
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

/// 数列の行 `e=(1,0,0,…)` があれば、e（後ろに肩の無いもの）を数の $e$ でなく、その数列の名前 `{e}` に
pub(super) fn sequence_e(src: &str, rows: &mut [String]) -> Option<String> {
    let own = |l: &str| l.replace(' ', "").strip_prefix("e=(").is_some_and(|r| r.ends_with(",…)"));
    if !src.lines().any(own) {
        return None;
    }
    let named = |l: &str| -> Option<String> {
        let s = Scan::new(l)?;
        let (mut out, mut from) = (String::new(), 0);
        for k in 0..s.len_tokens() {
            if s.tok(k) == Some(&Tok::Const(Constant::E)) && s.tok(k + 1) != Some(&Tok::Caret) {
                out += &s.chars(from, s.start(k));
                out += "{e}";
                from = s.end(k);
            }
        }
        (from > 0).then(|| out + &s.chars(from, s.len()))
    };
    for r in rows.iter_mut() {
        if let Some(new) = named(r) {
            *r = new;
        }
    }
    Some(src.lines().map(|l| named(l).unwrap_or(l.into())).collect::<Vec<String>>().join("\n"))
}
