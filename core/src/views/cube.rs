//! ブール関数の立方体・ブール微分・影響度・代数標準形・点を選んだ展開（文書 32 `docs/plan-boolean-algebra.md` の BA3）。
//!
//! 今は空の形だけ（BA0）。BA3 の担当が、下の関数の中身を差し替える（表の行は `views/mod.rs` にもうある）。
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

/// `{cube}(…)` の行
pub fn cube(_row: &Row) -> Result<Shaped, String> {
    Err(super::soon("cube"))
}

/// 式の中の `{Inf}(…)`
pub(crate) fn influence(_x: &mut Expander, _args: &[Expr]) -> Result<Val, String> {
    Err(super::soon("Inf"))
}

/// 式の中の `{anf}(…)`
pub(crate) fn anf(_x: &mut Expander, _args: &[Expr]) -> Result<Val, String> {
    Err(super::soon("anf"))
}

/// 式の中の `{maj}(…)`
pub(crate) fn maj(_x: &mut Expander, _args: &[Expr]) -> Result<Val, String> {
    Err(super::soon("maj"))
}
