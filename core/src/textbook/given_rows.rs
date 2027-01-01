//! 片方だけ決めた文字の混ざった文・集合の等式の行: $A=\{1,2\}$ と $A\subset B$ の下の $A\cap B=A$、$A=\begin{pmatrix}2&0\\0&3\end{pmatrix}$ と $AB=I$ の下の
//! $\det B=\frac16$、$A\subset B,\ B\subset A$ の下の $A=B$。
//!
//! 中身を決めた文字には値を入れ、決めていない文字は「上の行を満たす、どの値でも」と読む。
//!
//! | 段 | 決め方 |
//! |---|---|
//! | [`sets`] | 書いてある要素と、ほかの要素が、決めていない集合に入る・入らないの場合を全部調べる |
//! | [`grids`] | 行列・ベクトルの成分を文字にして、上の行の方程式を解く |
//! | [`super::chance::first`] | $Y=X^2$ の密度と、$E[g(Y)E[X\mid Y]]$ |
//!
//! 字句を全部読めた行だけに答える。どの段も、自分の形でなければ何もしない（`early_laws.rs` が、ほかの段より先に呼ぶ）

use super::{Read, Sheet};

mod grids;
mod sets;

/// 読む段があるかもしれない行か（字の並びだけで見る）
pub(crate) fn maybe(row: &str, src: &str) -> bool {
    (src.contains('⟦') || src.contains("{vec_")) && src.lines().any(|l| grids::known(l)) || sets::maybe(row, src) || super::chance::early(row, src)
}

pub(crate) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    let t = line.trim();
    if t.starts_with("@derived") || t.contains(['∀', '…', ';']) && !t.contains('⟦') && !t.starts_with("@prob(") && !t.starts_with("f_(") && !t.starts_with("F_(") || t.contains(":=") || t.contains('≔') {
        return Ok(None);
    }
    // スライダーの行 k=2 は、上の行と合わなくても、値を決める行
    let slider = !t.starts_with("{vec_") && t.split_once('=').is_some_and(|(h, v)| v.trim().parse::<f64>().is_ok() && crate::generic::Scan::new(h).is_some_and(|s| s.len_tokens() == 1));
    if contents(t) && !redefined(t, sheet) || slider {
        return Ok(None);
    }
    Ok(sets::told(t, sheet).or_else(|| grids::told(t, sheet)).or_else(|| super::chance::first(t, sheet)))
}

/// 中身を書いて名前を決める行 $B=\{3,4\}$・$B=\begin{pmatrix}\dots\end{pmatrix}$ か
fn contents(t: &str) -> bool {
    sets::listed(t).is_some() || grids::known(t)
}

/// 上の行 $L=D-A$ で、もう決めた名前か
fn redefined(t: &str, sheet: &Sheet) -> bool {
    let Some(name) = crate::generic::left_name(t) else { return false };
    above(t, sheet).iter().any(|l| crate::generic::left_name(l).as_ref() == Some(&name) && !contents(l))
}

/// 中身を書いた行は、決める行のまま、上の行から出るかを注に書く
pub(super) fn defining(t: &str, sheet: &Sheet, notes: &mut Vec<String>) {
    if !contents(t) || redefined(t, sheet) {
        return;
    }
    if let Some(a) = sets::told(t, sheet).or_else(|| grids::told(t, sheet)).and_then(|out| crate::derivatives::answered(&out)) {
        notes.push(format!("上の行だけから見ると: {}", a.kind));
    }
}

/// 行 `t` より上の行
fn above<'a>(t: &str, sheet: &'a Sheet) -> &'a [String] {
    let end = sheet.lines.iter().position(|l| l.trim() == t).unwrap_or(sheet.lines.len());
    &sheet.lines[..end]
}

/// 「上の行」「上の 3 行」
fn rows(n: usize) -> String {
    if n == 1 { "上の行".into() } else { format!("上の {n} 行") }
}
