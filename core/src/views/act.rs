//! 作用で写す: `act(S, f, g, …)`（文書 25 の 2.6・FV6）。図形 S を、写像 f, g, … とその逆で何回でも写した全部。
//!
//! - 届く文: `{act}(S,r,s)`。図形は [`super::figure`] でもらう（線・三角形・点）。写像の成分は [`Row::program`]（`"r(x, y)"`・変数 x, y）
//! - 計算の芯（語を幅優先で広げ、同じ写しを除く）は `core/fieldnum/src/closure.rs`
//! - 写し 1 枚ごとの始まりは `Layer::pieces`、たたくと出る道（「r s r」）は `Layer::tags`、語の長さごとの ▶ は `Part::Shown`
//! - テストは `core/tests/view_act.rs`

use super::{soon, Row, Shaped};

/// `act(S, f, g, …)` の行
pub fn row(_: &Row) -> Result<Shaped, String> {
    Err(soon("act"))
}
