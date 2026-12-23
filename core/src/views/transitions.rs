//! 0・1 の状態の動き（固定点・周期・更新の順番・可逆か）（文書 32 `docs/plan-boolean-algebra.md` の BA8）。
//!
//! 今は空の形だけ（BA0）。BA8 の担当が、下の関数の中身を差し替える（表の行は `views/mod.rs` にもうある）。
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

/// `{transitions}(…)` の行
pub fn transitions(_row: &Row) -> Result<Shaped, String> {
    Err(super::soon("transitions"))
}
