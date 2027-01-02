//! 宣言の無い大文字を並べたブロック行列の等式 $\begin{pmatrix}A&O\\O&B\end{pmatrix}^{\mathsf T}=\begin{pmatrix}A^{\mathsf T}&O\\O&B^{\mathsf T}\end{pmatrix}$。
//!
//! ブロックの $A,B$ は行列なので、数と読んで $AC=CA$・$A^{\mathsf T}=A$ としてはいけない（前は $\begin{pmatrix}A&O\\O&B\end{pmatrix}^{\mathsf T}=\begin{pmatrix}A&O\\O&B\end{pmatrix}$ を
//! 「どの A、B でも真」と答えていた）。$\forall A\in M_2(\mathbb R)$ を付けた文に直し、いつもの判定に渡す。宣言 $A\in M_n(\mathbb R)$ のある文字は、今までの道が読む

use super::{Read, Sheet};
use crate::generic::Scan;
use crate::parser::Tok;

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    Ok(told(line.trim(), sheet, notes))
}

fn told(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    if !t.contains('⟦') || t.matches('=').count() != 1 || t.contains(|c| "@∀∃∈∣⦃⇒⇔∧∨¬<>≤≥≠…'".contains(c)) {
        return None;
    }
    let s = Scan::new(t)?;
    let mut letters: Vec<String> = Vec::new();
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(v)) = s.tok(k) else { continue };
        // O・I は零行列と単位行列、^(T) は転置
        if v == "O" || v == "I" || v == "T" && s.tok(k + 1) == Some(&Tok::RParen) && s.tok(k.checked_sub(1)?) == Some(&Tok::LParen) {
            continue;
        }
        if v.len() != 1 || !v.starts_with(|c: char| c.is_ascii_uppercase()) {
            return None;
        }
        if !letters.contains(v) {
            letters.push(v.clone());
        }
    }
    let told = |n: &String| sheet.params.contains_key(n) || sheet.lines.iter().any(|l| l.trim() != t && crate::generic::uses(l, n));
    // どの字も、どこかの行列の中に並んでいること（C = ⟦…⟧ の C は、行列の名前）
    let mut depth = 0;
    let blocks: String = t.chars().filter(|c| {
        depth += i32::from(*c == '⟦') - i32::from(*c == '⟧');
        depth > 0
    }).collect();
    if letters.iter().any(|n| !blocks.contains(n.as_str())) {
        return None;
    }
    if letters.is_empty() || letters.len() > 6 || letters.iter().any(told) || ["O", "I"].iter().any(|n| told(&n.to_string())) {
        return None;
    }
    notes.push(format!("ブロックの {} は、どの 2 次の正方行列でもと読みました", letters.join("、")));
    Some(letters.iter().map(|n| format!("@forall({n}∈M_2(ℝ)) ")).collect::<String>() + t)
}
