//! 高い次元の平行体の大きさ（平行四辺形の面積・平行六面体の体積）と、座標面への影。
//!
//! $\mathbb R^n$ のベクトル $v_1,\dots,v_k$ を列に並べた行列 $A$ の、行 $I$ を選んだ小行列式 $\det A_I$ は、張る平行体の、座標面 $I$ への影の
//! 符号つきの大きさ。大きさは $\sqrt{\sum_I(\det A_I)^2}$（$=\sqrt{\det(A^{\mathsf T}A)}$。コーシー・ビネの式）。
//!
//! | ファイル | 中身 |
//! |---|---|
//! | [`blade`] | 式の中の値 $\sum_I\det A_I\det B_I$（命令 `@blade(a_1,…,a_k,b_1,…,b_k)`）。描く道と厳密値の道の両方 |
//! | [`read`] | $\lvert u\wedge v\rvert$・$\lVert\sigma_s\wedge\sigma_t\rVert$・$\langle u\wedge v,a\wedge b\rangle$・$\operatorname{area}(\{su+tv\mid0\le s,t\le1\})$ と、$E=\sigma_s\cdot\sigma_s$ を、今までの道が読める文に |
//! | [`chart`] | 図の中に立てる棒の表 |
//! | [`surface`] | 媒介変数の面の面積 $\iint\lvert\sigma_s\wedge\sigma_t\rvert\,ds\,dt$ を、座標面ごとの寄与に分けて塗る（⚙） |
//!
//! どの書き方も同じ値の命令に直すので、∫・∀・スライダー・名前を付ける行の中でも同じ答えになる。テストは `core/tests/areas.rs`

pub(crate) mod blade;
pub(crate) mod chart;
mod read;
pub(crate) mod surface;

pub(crate) use read::open;
