//! 束のハッセ図・補元・含意・演算の組から作れる関数（文書 32 `docs/plan-boolean-algebra.md` の BA5）。
//!
//! 今は空の形だけ（BA0）。BA5 の担当が、下の関数の中身を差し替える（表の行は `views/mod.rs` にもうある）。
//! `shape`・`claim` は全部の行で呼ばれるので、文字の並びを見ただけで早く `No`・`None` を返すこと

use super::{Claim, Known, Row, Shaped};

/// 形で見つける行
pub fn shape(_row: &Row) -> Result<Shaped, String> {
    Ok(Shaped::No)
}

/// ほかの行から名前で使われる行
pub fn claim(_line: &str, _known: &Known) -> Option<Claim> {
    None
}

/// ハッセ図など、代数の行の絵（⚙ の `draw`）。None なら演算表（BA5 が中身を書く）
pub(crate) fn picture(_row: &Row, _a: &crate::algebra::Algebra) -> Result<Option<crate::scene::Scene>, String> {
    Ok(None)
}

/// 決めていない含意 $a \Rightarrow b$ の値（`a * n + b` 番目）。BA2 では、2 つの定義 $\lnot a \lor b$ と
/// $\max\{z \mid a \land z \le b\}$ が同じ値の組だけ（文書 32 の D4）
pub(crate) fn implication(f: &fieldnum::finite_algebra::Finite) -> Vec<Option<u32>> {
    let n = f.n as u32;
    let pairs = (0..n).flat_map(|a| (0..n).map(move |b| (a, b)));
    pairs.map(|(a, b)| f.not.as_ref().map(|not| f.join(not[a as usize], b)).filter(|v| f.residual(a, b) == Some(*v))).collect()
}

/// `{hasse}(…)` の行
pub fn hasse(_row: &Row) -> Result<Shaped, String> {
    Err(super::soon("hasse"))
}

/// `{atoms}(…)` の行
pub fn atoms(_row: &Row) -> Result<Shaped, String> {
    Err(super::soon("atoms"))
}

/// `{gen}(…)` の行
pub fn generated(_row: &Row) -> Result<Shaped, String> {
    Err(super::soon("gen"))
}
