//! 分野ごとの見方（文書 25 `docs/plan-field-features.md`）の**計算の芯**。式（`Expr`）も画面も知らない、数だけの純粋な関数を置く。
//!
//! - テストは同じファイルの `#[cfg(test)]` に書く。流すのは `cd core/fieldnum && cargo test`（core を組み立てないので数秒。
//!   重い計算なら `cargo test --release`）
//! - 使う側は `core/src/views/<機能>.rs`（`fieldnum::rng::…` と書くだけ。`core/Cargo.toml` はもうつないである）
//! - 依存は足さない。関数の値が要るときは、`&dyn Fn(&[f64], &mut [f64])`（まとめて計算する関数）を引数でもらう
//! - 長い計算は、途中の状態を構造体に持ち、1 歩ずつ進める関数にする（「時間が来たら止める・続きから進める」は使う側が
//!   `crate::timing` でやる。ここで時計は読まない）
//! - 結果は機械・`HashMap` の順番に依らないこと（同じ入力なら、いつでも同じ数）

pub mod amoeba;
pub mod bins;
pub mod bdd;
pub mod canonical;
pub mod cheb;
pub mod complex_time;
pub mod closure;
pub mod complex_zeros;
pub mod congruence;
pub mod cube;
pub mod decompose;
pub mod dist;
pub mod edge_bits;
pub mod elimination;
pub mod expansion;
pub mod exterior;
pub mod finite_algebra;
pub mod hidden;
pub mod kripke;
pub mod fredholm;
pub mod lattice;
pub mod links;
pub mod lsq;
pub mod markov;
pub mod matrices;
pub mod matrix_family;
pub mod milnor;
pub mod multilinear;
pub mod multipole;
pub mod networks;
pub mod order;
pub mod orthogonal;
pub mod ordered;
pub mod path_words;
pub mod pde1;
pub mod pde2;
pub mod plane;
pub mod plane_transform;
pub mod poset;
pub mod principal;
pub mod ray;
pub mod rng;
pub mod spline;
pub mod sorts;
pub mod spread;
pub mod subspace;
pub mod tensor_ranks;
pub mod timefreq;
pub mod tnorm;
pub mod transition;
pub mod trees;
pub mod truth_forms;
pub mod walsh;
pub mod waveform;
