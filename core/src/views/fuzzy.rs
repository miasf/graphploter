//! 多値・t ノルム・随伴・α 切断・関係の合成・確率の区間（文書 32 `docs/plan-boolean-algebra.md` の BA7）。
//!
//! 今は空の形だけ（BA0）。BA7 の担当が、下の関数の中身を差し替える（表の行は `views/mod.rs` にもうある）。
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

/// $a \Rightarrow_T b$・$T^*$・$\circ_{\max,\min}$ の行の書き直し（BA7 が中身を書く）。代数の書き方のある一覧でだけ、代数の書き直しの前に呼ばれる
pub(crate) fn rewrite(_line: &str, _world: &crate::algebra::World) -> Option<String> {
    None
}

/// 式の中の `{luk}(…)`
pub(crate) fn luk(_x: &mut Expander, _args: &[Expr]) -> Result<Val, String> {
    Err(super::soon("luk"))
}
