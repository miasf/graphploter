//! 格子の絵と表（文書 25 の 2.9・FV5）: `table(c, m, n)`・`table(f, N)`・整数の点の集合 `{(x,y) ∈ ℤ² | gcd(x,y) = 1}`・番号つきの集合の段。
//!
//! - 届く文: `@table(c,12,12)` か `{table}(c,12,12)`（[`Row::args`] はどちらも同じに読む）・`⦃(x,y)∣((x,y)∈ℤ×ℤ)∧(gcd(x,y)=1)⦄`・
//!   `C_(n)=⦃x∣mod(x,n)<(1)/(2)⦄`
//! - `c(i, j)` の値は [`Row::program`]（`"c(i, j)"` の i は虚数単位なので、`"c(u, v)"` と書いて変数 u, v で受ける）
//! - [`lattice_row`] は全部の行で呼ばれる。`⦃` で始まらず `ℤ` が無い行は、文字の並びを見ただけで [`Shaped::No`]
//! - 番号つきの集合の定義は [`claim`]（`Claim::name` は `C`。中身は `Claim::data` に入れて、`table(C, N)` が [`Row::claim`] で取り出す）
//! - 升の絵は `Scene::cells`（値は `RasterKind::Class`・`Value`、字は `texts`、カーソルの番号は `index`）。FV22 も使うので `pub` の関数に分ける
//! - テストは `core/tests/view_table.rs`

use super::{soon, Claim, Known, Row, Shaped};

/// `table(…)` の行
pub fn row(_: &Row) -> Result<Shaped, String> {
    Err(soon("table"))
}

/// 等式・合同などの条件のある、整数の点の集合の行
pub fn lattice_row(_: &Row) -> Result<Shaped, String> {
    Ok(Shaped::No)
}

/// 番号つきの集合の定義 `C_n = {x | …}` を引き受けるか
pub fn claim(_: &str, _: &Known) -> Option<Claim> {
    None
}
