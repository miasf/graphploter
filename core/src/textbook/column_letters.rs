//! 列ベクトルの、教科書の書き方 2 つ。
//!
//! | 行 | 読み |
//! |---|---|
//! | $x=\begin{pmatrix}1\\0\end{pmatrix}$ と $x^TGy=1$・$A^T(Ax-b)=0$ | 座標でなく、決めた列ベクトルの $x$（計算の名前 [`name`]） |
//! | $C=[b,Ab]$・$\operatorname{rank}[b,Ab,A^2b]$（$b$ は列ベクトル） | 列を並べた行列 `⟦b,Ab⟧`（区間・リストではない） |
//!
//! 文字 $x$ は、ふつうは座標のまま。同じ行の座標の文字が全部、列ベクトルと決めた文字で、行列・転置・長さと一緒に使っている
//! （または 2 つ以上の列ベクトルが出る）ときだけ、列ベクトルと読む。

use super::{Read, Sheet};
use crate::generic::body::Scan;
use crate::parser::{Rel, Tok};

/// 座標と同じ文字の列ベクトルの、計算の名前（画面には文字だけを出す。[`shown`]）
fn name(letter: &str) -> String {
    format!("{{vec{letter}}}")
}

/// [`name`] の付けた名前なら、画面の文字
pub(crate) fn shown(name: &str) -> Option<&str> {
    name.strip_prefix("vec").filter(|l| matches!(*l, "x" | "y" | "z"))
}

fn var(t: Option<&Tok>) -> Option<&str> {
    match t {
        Some(Tok::Var(v)) => Some(v),
        _ => None,
    }
}

/// 行 `名前=⟦…⟧` の名前と、列が 1 つか
fn matrix_row(line: &str) -> Option<(String, bool)> {
    let s = Scan::new(line)?;
    let v = var(s.tok(0))?;
    if s.tok(1) != Some(&Tok::Rel(Rel::Eq)) || s.tok(2) != Some(&Tok::LMat) || s.close(2) != s.len_tokens().checked_sub(1) {
        return None;
    }
    let mut depth = 0;
    let mut commas = false;
    for k in 3..s.len_tokens() - 1 {
        match s.tok(k) {
            Some(Tok::LParen | Tok::LMat | Tok::LBracket) => depth += 1,
            Some(Tok::RParen | Tok::RMat | Tok::RBracket) => depth -= 1,
            Some(Tok::Comma) if depth == 0 => commas = true,
            _ => {}
        }
    }
    Some((v.to_string(), !commas))
}

/// 列ベクトルを並べた角括弧を、行列の括弧に
fn side_by_side(line: &str, columns: &[String]) -> Option<String> {
    let s = Scan::new(line)?;
    let mut out = String::new();
    let mut at = 0;
    for k in 0..s.len_tokens() {
        if s.tok(k) != Some(&Tok::LBracket) || s.start(k) < at {
            continue;
        }
        let Some(end) = s.close(k).filter(|e| s.tok(*e) == Some(&Tok::RBracket)) else { continue };
        let mut depth = 0;
        let mut ends = Vec::new();
        for j in k + 1..end {
            match s.tok(j) {
                Some(Tok::LParen | Tok::LMat | Tok::LBracket) => depth += 1,
                Some(Tok::RParen | Tok::RMat | Tok::RBracket) => depth -= 1,
                Some(Tok::Comma) if depth == 0 => ends.push(j),
                _ => {}
            }
        }
        if ends.is_empty() {
            continue;
        }
        ends.push(end);
        // どの列も、列ベクトルか、行列 × 列ベクトル
        if !ends.iter().all(|&j| var(s.tok(j - 1)).is_some_and(|v| columns.iter().any(|c| c == v))) {
            continue;
        }
        out += &s.chars(at, s.start(k));
        out += &format!("⟦{}⟧", s.chars(s.end(k), s.start(end)));
        at = s.end(end);
    }
    if at == 0 {
        return None;
    }
    let out = out + &s.chars(at, s.len());
    // 大文字の名前の行 C=[b,Ab] は、画面が区間の集合にしている
    let squeezed = out.replace(' ', "");
    match squeezed.split_once("=⦃x∣x∈(⟦") {
        Some((head, rest)) if rest.ends_with("⟧)⦄") => Some(format!("{head}=⟦{}⟧", rest.trim_end_matches("⟧)⦄"))),
        _ => Some(out),
    }
}

/// 文字が、列ベクトルと決めた `letters` の座標の文字だけなら、その文字を計算の名前に
fn letters_read(line: &str, letters: &[String], matrices: &[String]) -> Option<String> {
    let s = Scan::new(line)?;
    let coordinate = |k: usize| var(s.tok(k)).filter(|v| matches!(*v, "x" | "y" | "z"));
    let places: Vec<usize> = (0..s.len_tokens()).filter(|&k| coordinate(k).is_some()).collect();
    let known = |v: &str| letters.iter().any(|l| l == v);
    if places.is_empty() || !places.iter().all(|&k| coordinate(k).is_some_and(known)) {
        return None;
    }
    // 束縛する文字（∫ … dx・⦃x∣…⦄・f(x)=…）は、列ベクトルではない
    let bound = places.iter().any(|&k| {
        k > 1 && s.tok(k - 1) == Some(&Tok::LParen) && matches!(s.tok(k - 2), Some(Tok::Op(o)) if crate::generic::body::binds(o) || o == "at" || o == "diff")
            || k > 0 && s.tok(k - 1) == Some(&Tok::Sym('⦃'))
    });
    let head = var(s.tok(0)).is_some() && s.tok(1) == Some(&Tok::LParen) && s.close(1).is_some_and(|e| s.tok(e + 1) == Some(&Tok::Rel(Rel::Eq)) && places.iter().any(|&k| k < e));
    if bound || head {
        return None;
    }
    let transposed = |k: usize| s.tok(k) == Some(&Tok::Caret) && s.tok(k + 1) == Some(&Tok::LParen) && var(s.tok(k + 2)) == Some("T");
    let vectorial = (0..s.len_tokens()).any(|k| {
        transposed(k)
            || s.tok(k) == Some(&Tok::LMat)
            || matches!(s.tok(k), Some(Tok::Op(o)) if matches!(o.as_str(), "norm" | "lpnorm" | "dot" | "cross" | "rank" | "det" | "tr" | "transpose" | "angle"))
            || var(s.tok(k)).is_some_and(|v| matrices.iter().any(|m| m == v))
    });
    let several = places.iter().any(|&k| coordinate(k) != coordinate(places[0]));
    // 列ベクトルを決める行そのもの
    let own = matrix_row(line).is_some_and(|(v, _)| known(&v));
    if !own && !vectorial && !several {
        return None;
    }
    let mut out = String::new();
    let mut at = 0;
    for k in places {
        out += &s.chars(at, s.start(k));
        out += &name(coordinate(k)?);
        at = s.end(k);
    }
    Some(out + &s.chars(at, s.len()))
}

pub(super) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    if !line.contains(['x', 'y', 'z', '[']) {
        return Ok(None);
    }
    let rows: Vec<(String, bool)> = sheet.lines.iter().filter(|l| l.contains("=⟦") || l.contains("= ⟦")).filter_map(|l| matrix_row(l)).collect();
    let columns: Vec<String> = rows.iter().filter(|r| r.1).map(|r| r.0.clone()).collect();
    if columns.is_empty() {
        return Ok(None);
    }
    let letters: Vec<String> = columns.iter().filter(|c| matches!(c.as_str(), "x" | "y" | "z")).cloned().collect();
    let matrices: Vec<String> = rows.into_iter().map(|r| r.0).filter(|m| !letters.contains(m)).collect();
    let joined = side_by_side(line, &columns);
    let now = joined.as_deref().unwrap_or(line);
    Ok(if letters.is_empty() { None } else { letters_read(now, &letters, &matrices) }.or(joined))
}
