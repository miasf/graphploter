//! 名前の自由な系と見張る量（文書 25 の 2.10・FV7）: `q' = p, p' = −sin q`・`S' = −βSI, I' = βSI − γI`。
//!
//! - 届く文: `q'=p,p'=-sin(q)`・`@diff(t) q =p,…`（$\frac{dq}{dt}$）・`q''=-q`・`S(0)=0.99`。区切りは [`super::split_args`]
//! - [`claim`] と [`row`] は全部の行で呼ばれる。`'` も `@diff(t` も無い行は、文字の並びを見ただけで返す
//! - 座標だけの系（x' = y, y' = −x）は [`Shaped::No`] で今までの道。引数を省いた $\frac{\partial H}{\partial y}$ があれば、補った文を [`Shaped::Rewrite`]
//! - [`claim`] の `Claim::names` に状態の文字を入れると、その文字はスライダーにならない（[`super::ValueFn`] を付けなければ、ほかの行で使うと誤り）
//! - 解くのは `crate::ode`（`solve_with_tol`）。初めの点は [`Row::handle`] か `Write::Setting` でつかめる
//! - テストは `core/tests/view_states.rs`

use super::{Claim, Known, Row, Shaped};

/// 系の行を引き受けるか
pub fn claim(_: &str, _: &Known) -> Option<Claim> {
    None
}

/// 系の行を解いて描く
pub fn row(_: &Row) -> Result<Shaped, String> {
    Ok(Shaped::No)
}
