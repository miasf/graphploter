//! 文字が実数・ベクトルでないことを、ほかの行が決めているか（四元数の $i,j,k$・クリフォード代数・微分形式 $ds^2=dr^2+\dots$・
//! 二重数 $\varepsilon^2=0$・自分で決めた演算 $a\star b$・数列の項 $X_3$・関数 $\sigma(a+b\sqrt2)$）。
//!
//! 上の行を条件にする段（[`super::above`]・[`super::vector_rules`]・[`super::matrix_rules`]）は、そういう行の文字の文を読まない

use super::Sheet;
use crate::generic::Scan;
use crate::parser::{Constant, Tok};

/// 名前から番号を除いたもの
fn head(n: &str) -> &str {
    n.trim_end_matches(|c: char| c.is_ascii_digit())
}

/// 実数・ベクトル・行列の文でない行か
fn strange(line: &str) -> bool {
    if line.contains(['⋆', '⊛', '∗', '∘', '◦', '†', '↷', '∼', '⊕', '⊙', 'ℂ', '↦', '→']) || line.contains("{vec_H}") || line.contains("@gauss") || line.contains("ℍ") {
        return true;
    }
    let tight: String = line.chars().filter(|c| !matches!(c, ' ' | '{' | '}')).collect();
    if (tight.starts_with("varepsilon") || tight.starts_with("epsilon")) && tight.ends_with("=0") && tight.contains("^(") {
        return true;
    }
    let Some(s) = Scan::new(line) else { return false };
    (0..s.len_tokens()).any(|k| match s.tok(k) {
        // 虚数単位
        Some(Tok::Const(Constant::I)) => true,
        // 標準の基底・クリフォード代数の生成元 e_1
        Some(Tok::Const(Constant::E)) => s.tok(k + 1) == Some(&Tok::Sub),
        Some(Tok::Var(v)) if v == "d" || v == "dirac" => matches!(s.tok(k + 1), Some(Tok::Var(_))) && (k == 0 || !matches!(s.tok(k - 1), Some(Tok::Var(_)))),
        Some(Tok::Var(v)) => v.len() > 1 && head(v) == "e",
        _ => false,
    })
}

/// 行 `line` が、名前 n の関数・数列・族を決めるか
fn family(line: &str, n: &str) -> bool {
    let tight: String = line.chars().filter(|c| !matches!(c, ' ' | '{' | '}')).collect();
    let Some(rest) = tight.strip_prefix(n) else { return false };
    rest.starts_with("_(") || rest.starts_with('(') && crate::views::set_of_sets::matching(rest).is_some_and(|k| rest[k + 1..].starts_with('='))
}

/// 文 `own` が使う文字 `letters` を、ほかの行が実数・ベクトル・行列でないものに決めているか
pub(super) fn foreign(own: &str, letters: &[String], sheet: &Sheet) -> bool {
    if strange(own) {
        return true;
    }
    sheet.lines.iter().map(|l| l.trim()).filter(|l| *l != own.trim()).any(|l| {
        letters.iter().any(|n| {
            let h = head(n);
            let numbered = h.len() < n.len() && !matches!(h, "x" | "y" | "z");
            // 数列 X_(n) の項 X_3
            family(l, n) || h.len() < n.len() && family(l, h) || numbered && !h.starts_with("vec_") && crate::generic::uses(l, h) || strange(l) && (crate::generic::uses(l, n) || crate::generic::uses(l, h))
        })
    })
}
