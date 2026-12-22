//! 動く標構: `frame(γ, a)`・面は `frame(S, (a, b))`（文書 25 の 2.7・FV10）。接線・法線・従法線の矢印と接触円、κ・τ のグラフ。
//!
//! - 届く文: `{frame}({gamma},a)`。名前は [`super::unwritten`] で `gamma` に。式は [`Row::exprs`]（`"{gamma}(t)"`）、微分は `crate::diff`
//! - 矢印は `Scene::arrows`（`tag` に T・N・B）、グラフの今の位置は `Follow::At(a)`
//! - テストは `core/tests/view_frame.rs`

use super::{soon, Row, Shaped};

/// `frame(γ, a)` の行
pub fn row(_: &Row) -> Result<Shaped, String> {
    Err(soon("frame"))
}
