//! 置換の 2 行の書き方 $\sigma=\begin{pmatrix}1&2\\2&1\end{pmatrix}$ と、同じ形の行列を、使い方で見分ける。
//!
//! 行列として使っている（$v\cdot\sigma v$・$x^\top\sigma x$・$\det\sigma$・$\sigma^\top$・$\sigma+I$・$2\sigma$）名前は、置換と読まない。
//! 置換は辞書順の番号で持つので、置換のままベクトルに掛けると、番号の倍という違う値になる

use std::collections::BTreeSet;

use super::{head, two_rows, LETTERS};
use crate::generic::Scan;
use crate::parser::Tok;

/// 組 $(1,3)$・$(a,b,c)$ の開き括弧か（関数の引数は除く）
fn tuple(s: &Scan, at: usize) -> bool {
    let call = at.checked_sub(1).is_some_and(|j| matches!(s.tok(j), Some(Tok::Func(_) | Tok::Op(_) | Tok::Sub)));
    if call || s.tok(at) != Some(&Tok::LParen) {
        return false;
    }
    let Some(end) = s.close(at) else { return false };
    (at + 1..end).any(|k| s.tok(k) == Some(&Tok::Comma) && s.around(k).first() == Some(&at))
}

/// 転置の肩 `^(T)`（`at` は ^）
fn transposed(s: &Scan, at: usize) -> bool {
    s.tok(at) == Some(&Tok::Caret)
        && s.tok(at + 1) == Some(&Tok::LParen)
        && s.tok(at + 3) == Some(&Tok::RParen)
        && (matches!(s.tok(at + 2), Some(Tok::Var(t)) if t == "T") || s.tok(at + 2) == Some(&Tok::Sym('⊤')))
}

/// この行で、ベクトルの範囲 $v\in\mathbb R^2$ を動く文字
fn moving(s: &Scan, v: &str) -> bool {
    s.uses(v).any(|k| {
        s.tok(k + 1) == Some(&Tok::Sym('∈'))
            && (s.tok(k + 3) == Some(&Tok::Caret) || s.tok(k + 2) == Some(&Tok::LBracket) && (k + 3..k + 10).find(|&j| s.tok(j) == Some(&Tok::RBracket)).is_some_and(|j| s.tok(j + 1) == Some(&Tok::Cross)))
    })
}

/// ベクトル・行列の値を決めた名前（それを使って決めた名前も）
pub(super) fn things(scans: &[&Scan], used: &dyn Fn(&str) -> bool) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    loop {
        let before = out.len();
        for s in scans {
            let Some((name, false)) = head(s) else { continue };
            let table = two_rows(s, 2).filter(|t| t.1 + 1 == s.len_tokens());
            let swaps = table.is_some_and(|t| t.0.len() > 2 || used(&name) || LETTERS.contains(&name.as_str()));
            if out.contains(&name) || swaps {
                continue;
            }
            let hit = (2..s.len_tokens()).any(|k| match s.tok(k) {
                Some(Tok::LMat) => two_rows(s, k).is_none_or(|t| t.0.len() == 2),
                Some(Tok::LParen) => tuple(s, k),
                Some(Tok::Var(v)) => out.contains(v),
                _ => false,
            });
            if hit {
                out.insert(name);
            }
        }
        if out.len() == before {
            return out;
        }
    }
}

/// 名前が、行の中で行列として使われているか。`sure` なら、置換の式には無い使い方（ベクトル・行列との積・転置・行列式）だけ
pub(super) fn used_as_matrix(s: &Scan, name: &str, things: &BTreeSet<String>, sure: bool) -> bool {
    let thing = |k: usize| match s.tok(k) {
        Some(Tok::Var(v)) => things.contains(v) || moving(s, v),
        Some(Tok::LMat) => two_rows(s, k).is_none(),
        Some(Tok::LParen) => tuple(s, k),
        _ => false,
    };
    let result = s.uses(name).any(|k| {
        let before = |d: usize| k.checked_sub(d).and_then(|j| s.tok(j));
        // 右どなり（掛け算の記号は飛ばす）
        let right = if s.tok(k + 1) == Some(&Tok::Star) { k + 2 } else { k + 1 };
        // 左どなり
        let left = k.checked_sub(if before(1) == Some(&Tok::Star) { 2 } else { 1 });
        let left_thing = left.is_some_and(|j| match s.tok(j) {
            Some(Tok::Var(_)) => thing(j),
            // x^(T) σ
            Some(Tok::RParen) => j >= 3 && transposed(s, j - 3),
            _ => false,
        });
        let asked = |t: Option<&Tok>| matches!(t, Some(Tok::Op(o)) if matches!(o.as_str(), "det" | "tr" | "eig" | "norm" | "rank"));
        if thing(right) || left_thing || transposed(s, k + 1) || asked(before(1)) || before(1) == Some(&Tok::LParen) && s.tok(k + 1) == Some(&Tok::RParen) && asked(before(2)) {
            return true;
        }
        if sure {
            return false;
        }
        let edge = |t: Option<&Tok>| matches!(t, None | Some(Tok::Rel(_) | Tok::Plus | Tok::Minus | Tok::RParen | Tok::Comma));
        let sum = |t: Option<&Tok>| matches!(t, Some(Tok::Plus | Tok::Minus));
        edge(s.tok(k + 1)) && (sum(before(1)) || matches!(before(1), Some(Tok::Num(_)))) || sum(s.tok(k + 1)) && matches!(before(1), None | Some(Tok::Rel(_)))
    });
    result
}
