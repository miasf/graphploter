//! 代数の行 K=(B,∧,∨,¬,0,1;E)・添字の演算・妥当と帰結の行（文書 32 `docs/plan-boolean-algebra.md` の BA2）。
//!
//! 今は空の形だけ（BA0）。BA2 の担当が、下の関数の中身を差し替える（表の行は `views/mod.rs` にもうある）。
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
