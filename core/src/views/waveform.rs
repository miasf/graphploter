//! 0・1 の波形と決定図（文書 32 `docs/plan-boolean-algebra.md` の BA9）。
//!
//! | 行 | 絵 |
//! |---|---|
//! | $h(t)=x(t)\land\lnot y(t-2)$・その右辺だけの行・$y=x(t)\oplus\dots$ | 入力の波形を上に、式の波形をいちばん下（高さ 0 と 1）に並べた段の線（[`wave`]） |
//! | $\operatorname{bdd}(f;x,y,z)$・$\operatorname{bdd}(f)$ | 変数を順に 0・1 で分け、同じ部分をまとめた決定図（[`diagram`]） |
//!
//! - 波形にするのは、式の全体が 0・1 の値の演算で、**見えている範囲の全部で値が 0 か 1** の行だけ
//!   （$f(t)=\lnot t$ のように 0・1 の点にしか値の無い関数は、今までの点の図）
//! - 計算の芯は `fieldnum::{waveform, bdd}`
//!
//! | ⚙ の鍵 | 中身 |
//! |---|---|
//! | `wavelanes` | 並べる波形: 無し = 入力と式・`all` = 途中の式も・`out` = 式だけ |
//! | `waveideal` | 遅れを 0 にしたときの波形も並べるか |
//! | `bddorder` | 変数の順（$f$ の引数の番号 0, 1, … を空白で区切って上の段から。無ければ書いた順） |
//! | `bddat` | 道を光らせる割り当ての番号（$f$ の引数の順の 2 進の数） |

mod diagram;
mod wave;

use super::{Claim, Known, Row, Shaped};

/// 形で見つける行
pub fn shape(row: &Row) -> Result<Shaped, String> {
    if row.source.contains("@b") { wave::shape(row) } else { Ok(Shaped::No) }
}

/// ほかの行から名前で使われる行
pub fn claim(_line: &str, _known: &Known) -> Option<Claim> {
    None
}

/// `{bdd}(…)` の行
pub fn bdd(row: &Row) -> Result<Shaped, String> {
    diagram::row(row)
}
