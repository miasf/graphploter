//! 集合の代数・ブール環・イデアル・商・準同型・表現（文書 32 `docs/plan-boolean-algebra.md` の BA6）。
//!
//! 今は空の形だけ（BA0）。BA6 の担当が、下の関数の中身を差し替える（表の行は `views/mod.rs` にもうある）。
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

/// 代数から作る代数 $K/I$・$K\times L$（右辺の文。BA6 が中身を書く）
#[allow(dead_code)]
pub(crate) fn derived(_text: &str) -> Option<crate::algebra::Algebra> {
    None
}

/// `{ideals}(…)` の行
pub fn ideals(_row: &Row) -> Result<Shaped, String> {
    Err(super::soon("ideals"))
}

/// `{ultrafilters}(…)` の行
pub fn ultrafilters(_row: &Row) -> Result<Shaped, String> {
    Err(super::soon("ultrafilters"))
}
