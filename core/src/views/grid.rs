//! 格子の漸化式（文書 25 の 2.9・FV22）: `a_(n+1)(i,j) = … a_n(i−1,j) …` と `a_0(i,j) = …`、端から埋める表 `D(i,j) = min(D(i−1,j), D(i,j−1)) + c(i,j)`。
//!
//! - 届く文: `a_(n+1)(i,j)=…`・`a_0(i,j)=…`・`D(i,0)=i`。番号の i は虚数単位と同じ字なので、[`crate::parser::parse_system_indexed`] で読む
//! - [`claim`] は 1 行ずつ呼ばれる。段の行と初めの行の 2 行とも引き受け、代表の名前（`Claim::names`）は行ごとに別にする
//!   （同じ名前の行は上の 1 行だけが残るので、初めの行は `a0`、端の行は `D(i,0)` のような、文のままの名前に）
//! - ほかの行の `a_5(2,3)`・`D(2,3)` は、`Claim::indexed`・`Claim::callable` を真にすると [`Claim::value`] に届く
//! - 升の絵は `views/table.rs` の関数を使う。段の ▶ は `Part::Values`
//! - テストは `core/tests/view_grid.rs`

use super::{Claim, Known, Row, Shaped};

/// 格子の漸化式の行を引き受けるか
pub fn claim(_: &str, _: &Known) -> Option<Claim> {
    None
}

/// 格子の漸化式の行を描く
pub fn row(_: &Row) -> Result<Shaped, String> {
    Ok(Shaped::No)
}
