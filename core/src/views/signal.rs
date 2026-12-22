//! 信号（文書 25 の 2.8・FV8 畳み込みとスペクトル）。
//!
//! - `f ∗ g`: `latex.ts` は `\ast` を `⊛` にして渡し、解析器は**両側が関数の名前のときだけ** [`crate::parser::CONVOLVE`] の節にする
//!   （数・スライダー・`f(x)` は積のまま。D6）。ここの [`convolve`] が値を作る: `x.val(…)` で両側を展開し、どちらかが 1 変数の関数
//!   （`Val::Fn { arity: 1, .. }`）でなければ積に戻す
//! - `spectrum(f)` は [`super::VIEWS`]（届く文は `{spectrum}(f)`）。FFT は `crate::fourier::fft`
//! - 動く窓は [`row`]（`SHAPES`）が [`Shaped::Over`] で重ねる
//! - テストは `core/tests/view_signal.rs`

use super::{soon, Row, Shaped};
use crate::expand::{Expander, Val};
use crate::parser::{BinOp, Expr};

/// 畳み込みの行 `y = (f ∗ g)(x)` に、動く窓を重ねる
pub fn row(_: &Row) -> Result<Shaped, String> {
    Ok(Shaped::No)
}

/// `spectrum(f)` の行
pub fn spectrum(_: &Row) -> Result<Shaped, String> {
    Err(soon("spectrum"))
}

/// `f ⊛ g` の値。FV8 までは、今までどおり積
pub(crate) fn convolve(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let [f, g] = args else { return Err("内部エラー: 畳み込みの引数の数".into()) };
    x.val(&Expr::Bin(BinOp::Mul, Box::new(f.clone()), Box::new(g.clone())))
}

/// `⊛` のある行の、どちらに読んだかの 1 行（種類の文の後ろに付く）。FV8 は、畳み込みと読んだ行の文もここで決める
pub fn star_note(source: &str) -> Option<String> {
    source.contains('⊛').then(|| "∗ は積と読みました。畳み込みは (f ∗ g)(x) と書きます".into())
}
