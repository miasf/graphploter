//! 格子の辺のビットと、出力の情報の量（文書 32 `docs/plan-boolean-algebra.md` の BA11）。
//!
//! | 行 | 絵 |
//! |---|---|
//! | $e(p,q)=\varphi(p)\oplus\varphi(q)$・$e(p,q)=\operatorname{mod}(p_1q_2,2)$ | 格子の頂点・辺・四角（[`grid`]）。辺は 1 が太い線、四角は 4 辺の ⊕ が 1 の所を塗る |
//! | $\operatorname{entropy}(f)$ だけの行 | 値と、出力ごとの割合の棒（[`amount`]） |
//! | $p(b)=2^{-2}\#\{v\in\{0,1\}^2\mid f(v)=b\}$（前は誤りの行） | b = 0, 1 での割合の 2 点 |
//!
//! - 辺の行にするのは、**引数が 2 つの点**の定義（一般の定義。`crate::generic`）で、式が 0・1 の演算（⊕・∧・mod(…, 2)）のもの。
//!   $e(p,q)=\dots$ と書いたときは、e を自然対数の底でなく、この行の名前と読む。$d(p,q)=\lvert p_1-q_1\rvert+\dots$ は今までどおり
//! - 入力は等しい割合。熱やエネルギーの話はしない（この計算だけでは決まらない）
//!
//! | ⚙ の鍵 | 中身 |
//! |---|---|
//! | `ebw`・`ebh` | 横・縦の四角の数（既定は 4） |
//! | `ebflipv`・`ebflipe` | 反転した頂点・辺の番号（空白区切り。たたくと出し入れ） |
//! | `ebx0`・`eby0`・`ebx1`・`eby1` | 1 周する長方形の角（つかめる点の場所。角から [`grid::AWAY`] だけ外） |

mod amount;
mod grid;

use super::{Claim, Known, Row, Shaped};
use crate::expand::{Expander, Val};
use crate::parser::Expr;

/// 形で見つける行
pub fn shape(row: &Row) -> Result<Shaped, String> {
    if row.source.starts_with("{entropy}") {
        return amount::row(row);
    }
    if row.source.contains("{count}") {
        return amount::shares(row);
    }
    match crate::generic::definition(row.source).filter(is_edges) {
        Some(d) => grid::row(row, &d),
        None => Ok(Shaped::No),
    }
}

/// 辺の行か（一般の定義の行の説明 `general::row` より、こちらで描く）
pub(super) fn is_edges(d: &crate::generic::Info) -> bool {
    d.edge.is_some()
}

/// ほかの行から名前で使われる行
pub fn claim(_line: &str, _known: &Known) -> Option<Claim> {
    None
}

/// 式の中の `{entropy}(…)`: 入力の組を等しい割合で選んだときの、出力の情報の量 $-\sum_vp_v\log_2p_v$（ビット）
pub(crate) fn entropy(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    // 密度行列・確率の並びのエントロピー
    if let Some(v) = super::tensor_uses::entropy::value(x, args) {
        return v;
    }
    amount::value(x, args)
}
