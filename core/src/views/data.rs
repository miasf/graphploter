//! データの点（文書 25 の 2.3・FV2 当てはめと補間・FV12 平面の図形）。
//!
//! - 届く文: `f(x)={fit}(P,ax+b)`・`g(x)={spline}(P)`・`{hull}(P)`。`P=((0,1),(1,2))`・`P=[(0,1),(1,2)]` は今ある点の並びの定義
//! - `fit`・`interp`・`spline`・`bezier` は [`super::CALLS`]: 1 変数の関数 `Val::Fn { arity: 1, body }`（仮引数は `crate::expand::arg_name(0)`）を返せば、
//!   `f(3)`・`f'(x)`・∫f にそのまま使える（手本は `expand.rs` の `fourier`）。引数は展開する前の式なので、決める文字（スライダーでも定義でもない文字）は
//!   `x.val` に渡す前に拾う
//! - 残差の線は [`row`]（`SHAPES`）が [`Shaped::Over`] で重ねる。式の行そのものは今までの道が描く
//! - 計算の芯は `core/fieldnum/src/lsq.rs`・`spline.rs`。貼った表 → 並びは `web/src/lib/pointInput.ts`
//! - テストは `core/tests/view_data.rs`

use super::{soon, Row, Shaped};
use crate::expand::{Expander, Val};
use crate::parser::Expr;

/// 当てはめの行 `f(x) = fit(P, …)`: 残差の線と値を、今までの道の曲線に重ねる
pub fn row(_: &Row) -> Result<Shaped, String> {
    Ok(Shaped::No)
}

/// `fit(P, ax + b)`: 右の式の、スライダーでも定義でもない文字を決めた関数
pub(crate) fn fit(_: &mut Expander, _: &[Expr]) -> Result<Val, String> {
    Err(soon("fit"))
}

/// `interp(P)`: 全部の点を通る多項式
pub(crate) fn interp(_: &mut Expander, _: &[Expr]) -> Result<Val, String> {
    Err(soon("interp"))
}

/// `spline(P)`: 3 次のスプライン
pub(crate) fn spline(_: &mut Expander, _: &[Expr]) -> Result<Val, String> {
    Err(soon("spline"))
}

/// `bezier(P)`: ベジエ曲線（媒介変数 t の組）
pub(crate) fn bezier(_: &mut Expander, _: &[Expr]) -> Result<Val, String> {
    Err(soon("bezier"))
}

/// `hull(P)`: 凸包（FV12）
pub fn hull(_: &Row) -> Result<Shaped, String> {
    Err(soon("hull"))
}

/// `voronoi(P)`: いちばん近い点ごとの領分（FV12）
pub fn voronoi(_: &Row) -> Result<Shaped, String> {
    Err(soon("voronoi"))
}

/// `delaunay(P)`: 三角形分割（FV12）
pub fn delaunay(_: &Row) -> Result<Shaped, String> {
    Err(soon("delaunay"))
}
