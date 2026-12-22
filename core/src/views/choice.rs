//! 選んだ元（代表点）: `c∈[0,1]`・`{zeta}_(k)∈[x_(k-1),x_(k)]`（文書 28 の 2.3・RL1）。
//!
//! - 届く文: `c∈[0,1]`・`c∈A`・`P∈⦃(x,y)∣x^(2)+y^(2)=1⦄`・`{zeta}_(k)∈[x_(k-1),x_(k)]`（∈ の左が、決めていない名前）
//! - 引き受けた名前は [`claim`]（値は [`super::Claim::value`]。番号つきなら `Use::index` に k が入る）。余った番号を並べる行
//!   `f({zeta}_(k))`・`({zeta}_(k),f({zeta}_(k)))`・`[x_(k-1),x_(k)]` は [`row`] が見つける
//! - 分割の点・幅・区間の数は [`super::partition::nodes_of`]。Σ_{k=1}^{n} の決めていない n は、もう区間の数になる（機能の名前が
//!   `choice` の番号つきの名前を使う Σ でも。[`super::partition::bounds`]）
//! - 行 `ζ=[0.1,0.4,0.9]` は、今までどおり数の並び（番号は 1 から）
//! - テストは `core/tests/view_choice.rs`

use super::{soon, Claim, Known, Row, Shaped};

/// 番号つきの選んだ元の行 `名前_(k)∈…`（分割のある図だけ）。中身は RL1
pub fn row(row: &Row) -> Result<Shaped, String> {
    let Some((left, _)) = row.source.split_once('∈') else { return Ok(Shaped::No) };
    let left = left.trim();
    let numbered = left.ends_with(')') && left.contains("_(") && !left.contains([' ', ',', '=']);
    let partitioned = crate::expand::current_defs().views.iter().any(|c| c.label == "分割");
    if numbered && partitioned { Err(soon("番号つきの代表点")) } else { Ok(Shaped::No) }
}

/// 選んだ元の行を引き受ける。中身は RL1（今は、どの行も今までどおり）
pub fn claim(_: &str, _: &Known) -> Option<Claim> {
    None
}
