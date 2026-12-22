//! 反復の歩み（文書 25 の 2.5・FV4）と、関数の列（FV11 の後半。#379）。
//!
//! - 届く文: `@orbit(G,(4,1),20)`・`{descent}(f,(4,1),h,20)`・`F_(n+1)(x)=1+@int(0,x)…`・`F_0(x)=1`
//! - [`orbit`] は今ある命令と同じ名前。1 つ目の引数が自分の写像の名前のときだけ受け、ほかは [`Shaped::No`] で今までの道
//! - 初めの点は [`Row::handle`] でつかめる（引数の数に書き戻す）。1 歩ずつの ▶ は `Part::Shown`、方法ごとの色は `Layer::tone`
//! - 関数の列は [`claim`]（`Claim::indexed` を真にすると、ほかの行の `F_5(x)` が [`super::ValueFn`] に届く）と [`row`]
//! - テストは `core/tests/view_steps.rs`

use super::{soon, Claim, Known, Row, Shaped};

/// `orbit(G, 点, 歩数)` の行
pub fn orbit(_: &Row) -> Result<Shaped, String> {
    Ok(Shaped::No)
}

/// `descent(f, 点, h, 歩数)` の行
pub fn descent(_: &Row) -> Result<Shaped, String> {
    Err(soon("descent"))
}

/// 関数の列 `F_(n+1)(x) = …`・`F_0(x) = …` の行を引き受けるか
pub fn claim(_: &str, _: &Known) -> Option<Claim> {
    None
}

/// 関数の列の行を描く
pub fn row(_: &Row) -> Result<Shaped, String> {
    Ok(Shaped::No)
}
