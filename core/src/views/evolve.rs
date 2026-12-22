//! 時間発展（文書 25 の 2.4・FV3 1 次元・FV15 2 次元）: 式と条件を 1 行に並べた `u_t = u_xx, u(x,0) = e^(-x^2)`。
//!
//! - 届く文: `u_(t)=u_(xx),u(x,0)=e^(-x^2)`・`@diff(t) u = @diff(x,2) u`・`u_(tt)=u_(xx)`・`i {psi}_(t)=…`・`@falling(F(u),x)`（$(F(u))_x$）。
//!   条件の区切りは [`super::split_args`]
//! - [`claim`] と [`row`] は全部の行で呼ばれる。`,` と `(` と `_(t` か `@diff(t` のどれかが無い行は、文字の並びを見ただけで返す。
//!   `u_t = 1`・`u_n = 2u_(n-1)` は数列のまま（右に空間の微分があるか、`u(…,0) = …` の条件があるときだけ受ける）
//! - 計算の芯（1 歩）は `core/fieldnum/src/pde1.rs`。コマは [`crate::scene::Frames`]（高さだけなら `Part::Axis(1)` で渡す数が 1/3）
//! - 計算する範囲は ⚙（無ければ [`Row::view`] を `Scene::keep` に入れて、行を作った時の範囲を覚えさせる）
//! - 条件が無い誤りは、`Scene::problem` と `Scene::actions`（`Act::Append`）で「足すボタン」にする
//! - テストは `core/tests/view_evolve.rs`

use super::{Claim, Known, Row, Shaped};

/// 時間発展の行 `u_t = …` を引き受けるか（数列・数の定義として読ませない）
pub fn claim(_: &str, _: &Known) -> Option<Claim> {
    None
}

/// 時間発展の行を解いて描く
pub fn row(_: &Row) -> Result<Shaped, String> {
    Ok(Shaped::No)
}
