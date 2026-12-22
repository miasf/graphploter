//! セルで測る: `cells(S, h)`（文書 25 の 2.11・FV13）。中に入るマス・境目のマス・外を塗り分け、面積を両側から挟む。
//!
//! - 届く文: `{cells}(S,h)`。S は集合の名前（[`crate::expand::set_def`] が条件を返す）。区間演算は `crate::interval`
//! - マスの色は `Scene::cells`（`RasterKind::Class`）、挟みの文はコマごとの `Frames::texts`、挟みの幅のグラフは `Scene::graphs`
//! - テストは `core/tests/view_cells.rs`

use super::{soon, Row, Shaped};

/// `cells(S, h)` の行
pub fn row(_: &Row) -> Result<Shaped, String> {
    Err(soon("cells"))
}
