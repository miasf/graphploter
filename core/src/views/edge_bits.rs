//! 格子の辺のビットと、出力の情報の量（文書 32 `docs/plan-boolean-algebra.md` の BA11）。
//!
//! 今は空の形だけ（BA0）。BA11 の担当が、下の関数の中身を差し替える（表の行は `views/mod.rs` にもうある）。
//! `shape`・`claim` は全部の行で呼ばれるので、文字の並びを見ただけで早く `No`・`None` を返すこと

use super::{Claim, Known, Row, Shaped};
use crate::expand::{Expander, Val};
use crate::parser::Expr;

/// 形で見つける行
pub fn shape(_row: &Row) -> Result<Shaped, String> {
    Ok(Shaped::No)
}

/// ほかの行から名前で使われる行
pub fn claim(_line: &str, _known: &Known) -> Option<Claim> {
    None
}

/// 式の中の `{entropy}(…)`
pub(crate) fn entropy(_x: &mut Expander, _args: &[Expr]) -> Result<Val, String> {
    Err(super::soon("entropy"))
}
