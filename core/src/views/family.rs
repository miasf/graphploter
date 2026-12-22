//! 番号で並べる族（文書 25 の 2.14・FV21）: `{(… k … t …) | 0 ≤ t ≤ 1, k ∈ {0,…,12}}` の曲線・点・面を、番号ごとに 1 つずつ描く。
//!
//! - 届く文: `⦃(cos({k}t),…)∣(0≤t≤1)∧(k∈⦃0,…,12⦄)⦄`・`@bigcup(k=0,7)…` の形（手順 3 の 1 行で、自分の式の文を必ず確かめる）
//! - [`row`] は全部の行で呼ばれる。`⦃` で始まらず `∣` が無い行は、文字の並びを見ただけで [`Shaped::No`]
//! - 番号に数を入れるのは `Expr::substitute`、計算は [`Row::compile`]・`eval_batch_real`。番号は `Layer::values`（`Palette::Class`）
//! - 番号 1 つずつの ▶ は `Part::Shown`（頂点の範囲）
//! - テストは `core/tests/view_family.rs`

use super::{Row, Shaped};

/// 番号の条件のある集合の行
pub fn row(_: &Row) -> Result<Shaped, String> {
    Ok(Shaped::No)
}
