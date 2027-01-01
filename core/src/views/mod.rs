//! 分野ごとの見方ができる汎用の機能（文書 25 `docs/plan-field-features.md`）の、共通のつなぎ。
//!
//! # 機能を 1 つ足す手順（ここと、文書 25 の 2 章・5 章の自分の節だけを読めば始められる）
//!
//! 1. **触るファイル**は文書 25 の 5 章 FV0 の表 (2) の自分の行だけ。計算エンジンは `core/src/views/<機能>.rs`・`core/fieldnum/src/<計算>.rs`・
//!    `core/tests/view_<機能>.rs`、画面は `web/src/lib/views/<機能>Settings.svelte`・`web/src/lib/samples/views/<機能>.ts`。
//!    どれも空の形がもうある。**`parser.rs`・`equation.rs`・`expand.rs`・`lib.rs`・`latex.ts`・Worker・`App.svelte` は触らない**。
//!    下の表（[`VIEWS`]・[`SHAPES`]・[`CLAIMS`]・[`CALLS`]・[`ASKS`]）の自分の行ももうある。中身の関数を差し替えるだけで動く
//! 2. **行の見分け**は 4 通り。名前で始まる行 `act(S, f)` は [`VIEWS`]、形で見つける行 `X ∼ N(0,1)` は [`SHAPES`]、
//!    ほかの行から名前で使われる行（乱数の宣言・番号つきの集合）は [`CLAIMS`] にも、式の中の関数 `fit(P, ax+b)` は [`CALLS`]。
//!    `SHAPES`・`CLAIMS` は**全部の行で呼ばれる**ので、文字の並びを見ただけで早く [`Shaped::No`]・`None` を返す（先に解析しない）
//! 3. 行は**計算エンジンの文**で届く（LaTeX ではない）。どんな文かは
//!    `cd web && node --experimental-strip-types -e "import('./src/lib/latex.ts').then(m => console.log(m.latexToText(String.raw\`式\`)))"`。
//!    `\operatorname{act}(S,f)` は `{act}(S,f)`、`X\sim N(0,1)` は `X∼N(0,1)`、$X_k$ は `X_(k)`、$X_1$ は `X_1`、集合は `⦃(x,y)∣…⦄`
//! 4. 関数は [`Row`] を受けて [`Shaped`] を返す。引数は [`Row::args`]、数は [`Row::number`]、式は [`Row::program`]（まとめて計算する
//!    `eval_batch_real`）、微分などの記号の計算は [`Row::exprs`]（展開した `Expr`。`crate::diff`）、名前の行の図形は [`figure`]、
//!    ⚙ の値は [`Row::settings`]。使ったスライダーと定義は、これらを通せば自動で数える（値が変わると計算し直される）
//! 5. 絵は [`crate::scene::Scene`] に入れる（線・点・三角形・矢印・マス目・札・▶ のコマ・小さなグラフ・つかめる点・ボタン）。
//!    全部の部品を使う見本は `views/probe.rs`（行 `@viewprobe(…)`）。色と太さは書かず、役目と番号だけ
//! 6. **計算の芯**（式を知らない純粋な関数）は `core/fieldnum/` に置く。テストは `cd core/fieldnum && cargo test` だけで数秒
//! 7. 止まらない守り: 数に上限を付けない。長い計算は小分けにし、`let job = crate::timing::job();` の `job.out_of_time()` で止めて
//!    `crate::timing::note_unfinished("標本 38,000 個まで")` と知らせ、途中の状態は `timing::save`・`timing::resume`（鍵は
//!    [`Row::key`]）に覚える（画面が同じ頼みを続けて出すので、最後まで進む）。[`Row::coarse`]（動かしている間）は 1/8 ほどに粗く
//! 8. [`Row::draw`] が偽（絵の要らない頼み）なら、重い計算をせずに `Shaped::Scene(Scene::new("種類の文"))` を返す
//! 9. テストは `core/tests/view_<機能>.rs`（見本 `core/tests/view_probe.rs`。図を文の並びで書く `Sheet` は `core/tests/common/view.rs`）。流すのは
//!    `cd core && cargo nextest run --cargo-profile fasttest -E 'binary(view_<機能>)' < /dev/null`。画面の側は `web/src/lib/*.test.ts` を置くだけで `npm test` が拾う
//! 10. 手元で見る: `cd web && npm run wasm -- --fast && npx vite`、式を貼って ⚙ と図を見る
//! 11. ⚙ の項目は `web/src/lib/views/<機能>Settings.svelte` に書く（値は `onView({ 鍵: 値 })` で `item.view` に入り、[`Row::settings`] に届く）。
//!     どの行に出すかは、表の機能の名前（[`Scene::feature`]）で決まる。名前のキー・説明は `viewNames.ts`、部品の表は `panels.ts`（自分の行はもうある）
//! 12. **上のファイルで足りなくなったら、口が足りない合図**。自分の枝では共有のファイルを直さず、文書 25 の 0 章「記録」の自分の見出しの下に「足りない口」を 1 行書いて知らせる
//!
//! # 行が通る順（`equation.rs` の `compile_row` から [`row`] だけが呼ばれる）
//!
//! 利用者の定義と同じ名前なら今までの道 → `VIEWS` → `SHAPES`（上から順）→ どれも `No` なら今までの道。
//! 形が決まった後、⚙ で「時間と周波数」「自己相関」を入れた行だけ、[`time_frequency`] がその絵に重ねる（文書 30 の DF8）。「誤差の図」は [`convergence`]（DF5）が同じ道で重ねる。
//! [`Shaped::Rewrite`] は書き直した文を、[`Shaped::Over`] は元の文を、今までの道で描く（`Over` の絵は後から重ねる）。
//! [`CLAIMS`] が引き受けた行は、描いたときに自動で「X の定義」の行になり、ほかの行から名前で使える（その行が変わると、使う行も計算し直される）

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::equation::{Plot, Space};
use crate::eval::{Params, Program};
use crate::expand::{Expander, Val};
use crate::parser::{BinOp, Expr, INDEXED};
use crate::scene::{InputPoint, Scene, Write, P3};

pub mod act;
pub(crate) mod amoebas;
pub(crate) mod axioms;
pub(crate) mod bands;
pub(crate) mod braids;
pub mod canonical;
pub mod cells;
pub mod chain;
pub(crate) mod conditions;
pub mod choice;
pub(crate) mod complex_cuts;
pub(crate) mod complex_sets;
pub(crate) mod construct;
pub(crate) mod coordinate_functions;
pub(crate) mod function_spaces;
pub(crate) mod columns;
pub(crate) mod condition_maps;
pub(crate) mod convergence;
pub(crate) mod convexity;
pub mod darboux;
pub mod data;
pub(crate) mod decompose;
pub mod elimination;
pub(crate) mod disc;
pub(crate) mod evidence;
mod partial_sums;
// 論理式の 4 つの展開を並べて見る図（⚙ で入れた行だけ）
mod truth_forms;
mod ranged_points;
pub(crate) mod exterior;
pub(crate) mod fibres;
pub mod evolve;
pub(crate) mod expansion;
pub mod families;
pub(crate) mod form_pictures;
pub(crate) mod forms;
pub(crate) mod lagrange;
mod ranged_claims;
pub(crate) mod identities;
pub(crate) mod leibniz;
mod nth_derivatives;
pub(crate) mod vector_claims;
mod partials;
pub(crate) mod integral_sets;
pub(crate) mod picked;
pub mod family;
pub(crate) mod finite_topology;
mod infinite_topology;
pub mod frame;
pub(crate) mod general;
pub mod grid;
pub(crate) mod groups;
pub(crate) mod grips;
pub(crate) mod complex_map;
pub mod complex_row;
mod complex_zeros;
pub mod image_pane;
pub(crate) mod limits;
pub(crate) mod limit_steps;
pub mod jacobian;
pub(crate) mod joint;
pub mod lines;
pub(crate) mod matrix_claims;
pub(crate) mod matrix_field;
pub(crate) mod matrix_functions;
pub(crate) mod matrix_language;
pub(crate) mod matrix_open;
pub(crate) mod matrix_order;
pub(crate) mod matrix_series;
pub(crate) mod matrix_values;
pub(crate) mod matrix_rows;
pub(crate) mod block_powers;
pub(crate) mod block_quantified;
pub(crate) mod block_rows;
pub(crate) mod principal;
mod scatter;
pub(crate) mod product_integral;
pub(crate) mod products;
pub(crate) mod matrix_sets;
pub(crate) mod matrix_words;
pub(crate) mod map_checks;
pub(crate) mod mappings;
pub mod measure;
pub(crate) mod histories;
pub(crate) mod hulls;
pub(crate) mod index_rows;
mod integer_rows;
pub(crate) mod kernel;
// 複素の時間と経路を動かして見る図（⚙ で入れた行だけ）
mod motion;
// 教材の図（上端を動かす積分・両辺を並べる積分定理）
mod both_sides;
mod upper_end;
mod term_arrows;
pub(crate) mod root_shadow;
pub(crate) mod landau;
pub(crate) mod approach;
pub(crate) mod neighborhood;
pub(crate) mod nets;
pub(crate) mod networks;
pub mod numbers;
mod vector_values;
pub(crate) mod operators;
pub(crate) mod onesided;
pub(crate) mod opened;
pub(crate) mod pairwise;
pub mod partition;
pub mod permutation;
pub(crate) mod rings;
pub(crate) mod plane_transform;
pub mod probe;
pub mod quotient;
pub mod random;
pub(crate) mod recursion;
pub mod riemann;
pub mod samples;
pub(crate) mod scale_steps;
pub mod arrivals;
pub mod sde;
pub(crate) mod product_sets;
pub(crate) mod set_of_sets;
pub(crate) mod set_size;
pub(crate) use set_of_sets::exact_points as relation_points;
pub(crate) use setmath::Num as SetNum;

/// 点の文 `(1, 3)`（数 1 つなら数）
pub(crate) fn point_words(p: &[SetNum]) -> String {
    set_size::point_text(p)
}

/// 数の有限集合の式 `@cupof ⦃V∣…⦄`・`⦃x∣…⦄` の要素の、分数の文（並べられなければ None）
pub(crate) fn set_items(text: &str, params: &Params) -> Option<Vec<String>> {
    if let Some(v) = crate::value_logic::finite::points(text, params) {
        return v.into_iter().map(|p| (p.len() == 1).then(|| p[0].to_string())).collect();
    }
    set_of_sets::number_items(text)
}

/// 集合の集合の要素を、計算エンジンの集合の文で並べる（代数の台。文書 32 の BA10）
pub(crate) fn family_texts(text: &str) -> Result<Vec<String>, String> {
    set_of_sets::member_texts(text)
}

/// 区間の端 1 つ: 値・式・含まないか
type LineEnd = (f64, crate::parser::Expr, bool);

/// 数直線の集合の、点と区間の両端（端が全部、有限か ±∞ の式に直せるときだけ）
pub(crate) fn line_ends(s: &crate::parser::SetE, params: &crate::eval::Params) -> Option<Vec<(LineEnd, LineEnd)>> {
    let whole = crate::line_set::Span::new(f64::NEG_INFINITY, f64::INFINITY, true, true);
    let [a, b, c] = measure::classes(s, whole, params).ok()?;
    let end = |e: &Option<(SetNum, bool)>, inf: f64| e.as_ref().map_or((inf, crate::parser::Expr::Num(inf), true), |(n, open)| (n.v, n.expr(), *open));
    // 有理数・無理数・整数で違う集合（ℚ ∩ [0, 1]）は、端だけでは比べない
    let same = |p: &[measure::Ends], q: &[measure::Ends]| p.len() == q.len() && p.iter().zip(q).all(|(x, y)| format!("{x:?}") == format!("{y:?}"));
    // 数値で求めた根の端は、丸めた小数のまま（√3 や π/6 と厳密に比べると、丸めの差で「違う」になる）
    let rounded = |e: &Option<(SetNum, bool)>| e.as_ref().is_some_and(|(n, _)| n.q.is_none() && matches!(n.expr(), crate::parser::Expr::Num(_)));
    if c.iter().any(|(l, h)| rounded(l) || rounded(h)) {
        return None;
    }
    (same(&a, &b) && same(&b, &c)).then(|| c.iter().map(|(l, h)| (end(l, f64::NEG_INFINITY), end(h, f64::INFINITY))).collect())
}
pub(crate) mod setmath;
pub(crate) mod shared_index;
pub mod signal;
pub(crate) mod ray_depth;
pub mod slice_point;
pub mod spread;
pub mod states;
pub mod steps;
pub(crate) mod stochastic;
pub mod subspaces;
pub(crate) mod singular;
pub(crate) mod support;
pub(crate) mod tensors;
pub(crate) mod supremum;
mod function_identities;
pub(crate) mod symmetry;
mod floor_identities;
pub mod surface_geometry;
pub mod table;
pub mod tensor_uses;
pub(crate) mod tensor_picture;
pub(crate) mod point_letters;
pub(crate) mod terms;
pub(crate) mod time_frequency;
pub(crate) mod topology;
pub mod transport;
pub(crate) mod unbounded;
// ブール代数とその拡張（文書 32 の BA0 が先に全部の行を足した。中身は各ステップの担当が書く）
pub mod algebra;
pub mod cube;
pub mod edge_bits;
pub mod fuzzy;
pub(crate) mod closed_forms;
pub(crate) mod matrix_forms;
pub mod modal;
pub mod order;
pub mod set_algebra;
pub(crate) mod unnamed_sets;
pub(crate) mod any_letters;
pub mod transitions;
pub mod walsh;
pub mod waveform;
// 平行四辺形・平行六面体を分けて、つぶして、まとめる図（文書 35 の DT3・文書 40）
mod unfold;

// ---------------------------------------------------------------------------
// 機能の表（自分の行の関数の中身を書く。行を足すのは FV0a だけ）
// ---------------------------------------------------------------------------

/// 名前で始まる行 `act(S, f)`（行の全体がこの形のとき）: 名前, 機能（ファイルの名前。[`Scene::feature`]）, 関数。`No` なら今までの道
pub const VIEWS: &[(&str, &str, ViewFn)] = &[
    ("viewprobe", "probe", probe::row),
    // 複素数の等式の、対数・偏角の平面での像（`amoebas::open` が先に `@amoeba(番号)` に替える。利用者が同じ名前を決めた行だけがここへ来る）
    ("amoeba", "amoebas", amoebas::row),
    ("coamoeba", "amoebas", amoebas::row),
    ("dominant", "amoebas", amoebas::row),
    ("termpolygon", "amoebas", amoebas::row),
    ("orbit", "steps", steps::orbit),
    ("descent", "steps", steps::descent),
    ("act", "act", act::row),
    ("frame", "frame", frame::row),
    ("cells", "cells", cells::row),
    ("table", "table", table::row),
    ("spectrum", "signal", signal::spectrum),
    ("hull", "data", data::hull),
    // 平面の点が共有する添字（`shared_index::open` が先に印に替える。ここに来るのは、読めなかった行だけ）
    ("share", "shared_index", shared_index::command_row),
    ("cuts", "shared_index", shared_index::command_row),
    ("detour", "shared_index", shared_index::command_row),
    ("twoerrors", "shared_index", shared_index::command_row),
    ("places", "shared_index", shared_index::command_row),
    ("embeddings", "shared_index", shared_index::command_row),
    // 分解 plu(A)・ldl(A)（文書 37 の LN3）
    ("plu", "elimination", elimination::command),
    ("ldl", "elimination", elimination::command),
    // A は可逆・同値な条件の表（文書 37 の LN8）
    ("invertible", "conditions", conditions::row),
    ("voronoi", "data", data::voronoi),
    ("delaunay", "data", data::delaunay),
    // 名前の無い写像 (x,y)↦(…)（文書 25 の FV14b。latex.ts が作る）
    ("mapping", "imagepane", image_pane::row),
    // 行列の標準形（文書 37 の LN4）
    ("charpoly", "canonical", canonical::row),
    ("minpoly", "canonical", canonical::row),
    ("rcf", "canonical", canonical::row),
    ("smith", "canonical", canonical::row),
    ("hermite", "canonical", canonical::row),
    // 空間と写像（文書 37 の LN5。行は `space::open` が先に `@space(番号)` に替える）
    ("relations", "subspaces", subspaces::spaces::row),
    ("extend", "subspaces", subspaces::spaces::row),
    ("triangularize", "canonical", canonical::row),
    ("simdiag", "canonical", canonical::row),
    ("schur", "canonical", canonical::row),
    ("realschur", "canonical", canonical::row),
    ("matpow", "canonical", canonical::row),
    ("jordanblocks", "canonical", canonical::row),
    ("gershgorin", "canonical", canonical::row),
    ("neumann", "canonical", canonical::row),
    // 対称性での分け方
    ("parts", "symmetry", symmetry::row),
    ("pauli", "symmetry", symmetry::row),
    ("powersum", "symmetry", symmetry::row),
    // ブール代数とその拡張（文書 32）
    ("cube", "cube", cube::cube),
    ("walsh", "walsh", walsh::walsh),
    ("hasse", "order", order::hasse),
    ("atoms", "order", order::atoms),
    ("gen", "order", order::generated),
    ("ideals", "set_algebra", set_algebra::ideals),
    ("filters", "set_algebra", set_algebra::filters),
    ("ultrafilters", "set_algebra", set_algebra::ultrafilters),
    ("transitions", "transitions", transitions::transitions),
    ("bdd", "waveform", waveform::bdd),
    // 置換だけの行（文書 35 の DT1。`textbook/permutations.rs` が作る）
    ("permutation", "permutation", permutation::single),
    // 縮約の順とテンソルネットワークの図（行は `tensors::networks::open` が先に `@tensornet(番号)` に替える）
    ("network", "networks", networks::row),
    ("contractionorder", "networks", networks::row),
    // テンソルを使う図: モールの円・状態の分割・注意の重み
    ("mohr", "tensor_uses", tensor_uses::stress::row),
    ("schmidt", "tensor_uses", tensor_uses::states::row),
    ("attention", "tensor_uses", tensor_uses::attention::row),
    // ルンゲ・クッタの表の次数・三角形の網の上の流れの残りの次元（`expansion.rs`）
    ("rkorder", "expansion", expansion::order_row),
    ("hodge", "expansion", expansion::mesh_row),
];

/// 今までの道にも同じ名前の命令があるもの（[`VIEWS`] の関数が先に見て、`No` なら今までの道が読む）
const SHARED: &[&str] = &["orbit"];

/// 形で見つける行。ブール関数の行（文書 32）は cube → walsh → transitions の順に見る: 値が 1 つの関数の定義は cube、値が組の写像
/// $G(x,y)=(\dots)$ は transitions が受け持ち、walsh は命令 `walsh(f)` だけ（`shape` は、いつも `No`）
///
/// ほかの行（X ∼ N(0,1)・u_t = u_xx・q′ = p・ℤ² の等式・番号で並べた曲線・f(x) = fit(…)）。上から順に試す
pub const SHAPES: &[(&str, ViewFn)] = &[
    // 中身を決めていない集合・写像・述語・関係の文（閉包・像・∀∃・∘・上限。決めた名前があればすぐ帰る）。A を数や行列と読む道より先に
    ("any_letters", any_letters::row),
    ("antiderivatives", crate::antiderivatives::row),
    // テイラー展開の行の見せ方（⚙ で選んだときだけ。元の式・1 項・足した所まで・差）
    ("taylor_terms", crate::expansion::view::row),
    // スライダー 2 つの平面で、数の等式・不等式が成り立つ所（⚙ で入れた行だけ）
    ("tensor_picture", tensor_picture::row),
    // 基本群・ホモロジー群・同相の行 `@homotopy(番号)`（`homotopy::open` が作る。無ければすぐ帰る）
    ("homotopy", crate::homotopy::row),
    // 有限の位相空間の言葉の行「(X,T) はハウスドルフ」（数直線の意味の「連結」「コンパクト」より先に）
    ("finite_topology", finite_topology::words::row),
    // 無限の直積・逆極限・「コンパクト」の言葉の行。言葉か直積・列の記号が無ければすぐ帰る
    ("infinite_topology", infinite_topology::row),
    // 複素数の等式の、対数・偏角の平面での像の行 `@amoeba(番号)`（`amoebas::open` が作る。無ければすぐ帰る）
    ("amoebas", amoebas::row),
    // 零点の集合を回した平面で切った図・閉路の置換・測地線の行 `@complexcut(番号)`（`complex_rows` の段が作る。無ければすぐ帰る）
    ("complex_cuts", complex_cuts::row),
    // 解の行にできない積分方程式・積分核の固有値の行 `@inteq(番号)`（`textbook/fredholm.rs` が作る。無ければすぐ帰る）
    ("kernel", kernel::row),
    // 番号 2 つの関数の定義 ψ_{j,k}(x)=…（`textbook/two_indices.rs`。形が違えばすぐ帰る）
    ("two_indices", crate::textbook::two_indices::row),
    // ⚙ で足した番号を開いた行（切ってあれば何も見ない）
    ("opened", opened::row),
    // 番号と範囲を付けた定義の族 x_i=…, 1≤i≤n（`textbook/index_rows.rs` が作る。印が無ければすぐ帰る）
    ("index_rows", index_rows::row),
    // 平面の点が共有する添字・素数ごとの大きさ・体の埋め込み（`shared_index::open` が印に替える。無ければすぐ帰る）
    ("shared_index", shared_index::row),
    // 折れ線・有限個の点の凸包とその合併（`textbook/hulls.rs` が作る。印が無ければすぐ帰る）
    ("hulls", hulls::row),
    // 縮約の順とテンソルネットワークの図 `@tensornet(番号)`（`tensors/networks.rs` が作る。無ければすぐ帰る）
    ("networks", networks::row),
    // 対称行列の場 S(x,y)=⟦a,b;b,c⟧ の主軸と楕円。成分に座標のある 2×2 の対称な行列だけ
    ("forms", matrix_field::row),
    // 道の反復積分（`@iterint(…)`・`sig(X)`）と、入力が並びの遅れの積（`@pastof(…)`）。命令が無ければすぐ帰る
    ("histories", histories::row),
    // 確率積分（文書 41 の CG5）。過程の行が 1 つも無ければすぐ帰る
    ("sde", stochastic::row),
    // U′ = A(t)U・決めていない f の y″ = f′f・関数の名前だけの流れの等式など（`expansion.rs`。記号が無ければすぐ帰る）
    ("expansion", expansion::row),
    // 係数を道に沿って動かした方程式の根（`generic::install` が印に替える。無ければすぐ帰る）
    ("braids", braids::row),
    // 宣言 z ∈ ℂ の下の xz²+yz+1=0 の、重根をもつ所（`root_shadow::declared` が印に替える。無ければすぐ帰る）
    ("root_shadow", root_shadow::row),
    // 性質だけで決めた写像の行 `@axiom(番号)`（文書 35 の DT3。`axioms::open` が作る。無ければすぐ帰る）
    ("axioms", axioms::row),
    // 大きさが文字の行列の行 `@family(番号)`（文書 37 の LN2。`family::open` が作る。無ければすぐ帰る）
    ("matrix_family", crate::family::row),
    // 空間と写像の行 `@space(番号)`（文書 37 の LN5。`space::open` が作る。無ければすぐ帰る）
    ("spaces", subspaces::spaces::row),
    // 環・イデアル・剰余の元の行 `@ring(番号)`（文書 42 の ST8。`rings::open` が作る。無ければすぐ帰る）
    ("rings", rings::row),
    // 有限の群の行 `@group(番号)`（文書 42 の ST5。`groups::open` が作る。無ければすぐ帰る）
    ("groups", groups::row),
    // 数列・多項式の作用素の行 `@operator(番号)`（文書 37 の LN7。`operators::open` が作る。無ければすぐ帰る）
    ("operators", operators::row),
    // ベクトルで書いた連立の微分方程式・決めていない文字の固有多項式 χ_A(λ)
    ("matrix_values", matrix_values::row),
    // 数の空間を動くベクトルの恒等式 ∀u,v∈ℝ^4 …=…。∀ で始まらなければすぐ帰る
    ("vector_claims", vector_claims::row),
    // 階数が文字の導関数の公式 f^{(n)}(x)=…
    ("nth_derivatives", nth_derivatives::row),
    // 自分で決めた微分・積分・式のまま計算した微分の行（文書 41 の CG2）
    ("derivatives", crate::derivatives::row),
    // テンソルの階数と分解の行 `@tensorrank(番号)`（`tensor_ranks::rows::open` が作る。無ければすぐ帰る）
    ("tensor_ranks", crate::tensor_ranks::rows::row),
    // 添字つきのテンソルの行 `@tensor(番号)`（`tensors::open` が作る。無ければすぐ帰る）
    ("tensors", tensors::row),
    // 回数が文字の行列の累乗 A^n と、その等式。大文字か括弧で始まる「…^(n)」でなければすぐ帰る
    ("symmetry", symmetry::shear::row),
    // 括弧の累乗のある多項式の等式が恒等式なら、注を足すだけ（いつも今までの道へ）
    ("symmetry", symmetry::identity),
    // 床・天井の等式が恒等式なら、注を足すだけ
    ("floor_identities", floor_identities::row),
    ("function_identities", function_identities::row),
    // 構造定数で決めた積の行 `@products(番号)`（`products::open` が作る。無ければすぐ帰る）
    ("products", products::row),
    // 外積代数の行 `@exterior(番号)`（文書 40 の EA1・EA2。`exterior::open` が作る。無ければすぐ帰る）
    ("exterior", exterior::row),
    // 値が複素数の分布・確率で決めた分布の行（`generic::laws` が見つける。無ければすぐ帰る）
    ("laws", crate::generic::laws::row),
    // 与えた確率で決まる事象の条件の行 `@eventrow(番号)`（`random/events.rs` が作る。無ければすぐ帰る）
    ("events", random::events::row),
    // 斉次座標で書いた射影空間の点（`generic::projective` が見つける。無ければすぐ帰る）
    ("projective", crate::generic::projective::row),
    // 点の並びの共分散行列の固有値 eig(Cov(D)) は、散らばりの向きと楕円を重ねる
    ("principal", scatter::row),
    // 両辺が乱数の平均・分散の値の等式 Var(X) = E[X²] − E[X]²（文書 36 の RG1）。関数の定義の形なので先に
    ("random", random::equality),
    // 関数の空間に入るか f ∈ C^1([0,1])・f ∈ L^2(ℝ)。∈ と C・L の無い行はすぐ帰る
    ("function_spaces", function_spaces::row),
    // 関数の間の関係の定義 f ∼ g ⇔ λ({x ∣ f(x) ≠ g(x)}) = 0。⇔ の無い行はすぐ帰る
    ("related_things", crate::textbook::related_things::row),
    // 条件で決めた写像の行 `@condmap(番号)`（文書 36 の RG5。`implicit_maps::open` が作る。無ければすぐ帰る）
    ("condition_maps", condition_maps::row),
    // 閉じた形式・完全な形式・H^k_dR（文書 39 の WF8）。言葉か ∃・ker・im の無い行はすぐ帰る
    ("closed_forms", closed_forms::row),
    // 引数に関数・集合などを取る定義の行（文書 29）。描く図形が無いので、ほかの機能に渡さない
    ("general", general::row),
    // 商の元としての同値類 [a] ∈ X/∼（文書 42 の ST7）。記号が無ければすぐ帰る
    ("quotient_members", quotient::members::row),
    ("quotient_maps", quotient::descents::row),
    // 商の間の写像・位数・ℂ の商など `@quot(番号)`（`quotient::sheet::open` が作る。無ければすぐ帰る）
    ("quotient_sheet", quotient::sheet::row),
    // 積の積分 ∏_a^b (I + A(s) ds)（文書 41 の CG6）。記号が無ければすぐ帰る
    ("product_integral", product_integral::row),
    // 値がベクトル・行列の積分の、文字の等式
    ("matrix_claims", matrix_claims::row),
    // 差分・q 解析・分数階の、文字の入った等式（文書 41 の CG4。今までは「変数 a は使えません」の行だけ）
    ("discrete", crate::discrete::letters::row),
    // 微分形式・未定乗数の条件・偏微分の文（文書 36 の RG2）
    // 成分が微分形式の行列（文書 39 の WF7）。1 つの形式の行より先に
    ("matrix_forms", matrix_forms::row),
    ("forms", forms::row),
    // 範囲を後ろに書いた、値が点の和・関数 Σ P_i B_i(t) (0≤t≤1)
    ("ranged_points", ranged_points::row),
    // 媒介変数だけの、点どうしの等式の反例
    ("parameter_points", crate::discrete::parameter_points::row),
    ("lagrange", lagrange::row),
    ("partials", partials::row),
    // 置換・置換の集合・行列式の項の図（文書 35 の DT1）
    ("permutation", permutation::shape),
    // 有限の位相 (X,T)・連続な写像・すべての位相（文書 42 の ST6）。(X,T) は開区間とも読めるので、写像の宣言より先に見る（空間の行の無い f:(0,1)→(0,1) は、すぐ帰る）
    ("finite_topology", finite_topology::shape),
    // 写像の宣言 f:X→Y と合成 g∘f（文書 42 の ST3）。代数の準同型の行は、もう `algebra::rewrite` が番号に替えている
    ("mappings", mappings::row),
    // 無限の側: 段の共通部分・p 進・直積・濃度・順序数・逆極限（文書 42 の ST9）
    ("unbounded", unbounded::row),
    // 添字の付いた集合の族の文 i≠j⇒A_i∩A_j=∅（文書 42 の ST2）
    ("pairwise", pairwise::row),
    // 中身を決めていない集合の文 A ∪ B = B ∪ A（ベン図の区画で判定する。定義のある名前があれば今までの道へ）
    ("unnamed_sets", unnamed_sets::row),
    // ブール代数とその拡張（文書 32）
    ("algebra", algebra::shape),
    ("cube", cube::shape),
    ("walsh", walsh::shape),
    ("order", order::shape),
    ("set_algebra", set_algebra::shape),
    ("fuzzy", fuzzy::shape),
    ("transitions", transitions::shape),
    ("waveform", waveform::shape),
    ("modal", modal::shape),
    ("edge_bits", edge_bits::shape),
    // 分布の見せ方（文書 30 の DF1）: 数の並び・有限集合・数列の行を、⚙ で見せ方を選んだときだけ
    ("spread", spread::row),
    // 漸近の主張 f = O(g)・f = h + o(g)・f = Θ(g)（文書 36 の RG3）
    ("landau", landau::row),
    // 整数の文字の等式 gcd(n, 12) = n（文書 36 の RG9）
    ("integer_rows", integer_rows::row),
    // ⚙「ε と δ」を入れた極限・関数・数列の行（文書 30 の DF3）。⚙ が切ってあれば何も見ない
    ("neighborhood", neighborhood::row),
    // ⚙「証拠・反例」を入れた ∀・∃ の文の行（文書 33 の TS2・文書 31 の LF5）。⚙ が切ってあれば何も見ない
    ("evidence", evidence::row),
    // 途中の点と補助線（文書 33 の TS5）: ⚙「作図の途中」を入れた点の行・軌跡の行だけ
    ("construct", construct::row),
    // ⚙「上限の証拠」を入れた sup・inf・max・min の行（文書 33 の TS1）。⚙ が切ってあれば何も見ない
    ("supremum", supremum::row),
    // 推移の図（文書 30 の DF11。⚙ で選んだ正方行列の行だけ）
    ("chain", chain::row),
    // 掃き出し [A∣b]・PA=LU と、⚙ で手順を選んだ行列・Ax=b・1 次式の連立（文書 37 の LN3）
    ("elimination", elimination::row),
    // 同値な条件の表（⚙ で選んだ行列）・成分が整数の行列（文書 37 の LN8）
    ("conditions", conditions::row),
    // 点の集まりを、広がりの大きい向きから見る図（⚙ で選んだ行だけ）
    ("principal", principal::row),
    // 4 つの部分空間・Ax=b の最小二乗・直交化（文書 30 の DF4。⚙ で選んだ行と、今までは誤りの Ax=b だけ）
    ("subspaces", subspaces::row),
    // 分解の行 (Q,R)=qr(A)・svd(A)・polar(A)（文書 37 の LN6）
    ("decompose", decompose::row),
    // 冪集合・集合の集合と、その ∈・⊆・= の主張（文書 26 の SN21）
    // とびとびの成分を持つ直積の部分集合 {x ∈ {0,1}^n ∣ …}・{(x, y) ∈ {0,1}^4×[0,1] ∣ …}
    ("product_sets", product_sets::row),
    ("set_of_sets", set_of_sets::row),
    // 行列の集合・成分が 4 つ以上の点の集合（文書 26 の SN21・SN20）
    ("matrix_sets", matrix_sets::row),
    // 体を書いた対角化・一般化固有値・x' = Ax・e^{tA} だけの行（文書 37 の LN4）
    ("canonical", canonical::shape),
    // 番号・点ごとの集合の定義と、その 1 つの行（文書 26 の SN16）
    ("families", families::row),
    // 文「Σ 1/n² が収束」（文書 33 の TS4）
    ("disc", disc::statement),
    // 集合の計算 A+B・dom f・argmin と、距離 d(p,A)（文書 26 の SN18）。集合の行の道へ書き直す
    ("setmath", setmath::row),
    ("numbers", numbers::row),
    ("quotient", quotient::row),
    ("lines", lines::row),
    ("table", table::lattice_row),
    ("family", family::row),
    ("grid", grid::row),
    // 確率微分方程式と、その過程だけの式（文書 36 の RG1）
    // ポアソン過程（文書 36 の RG9）。⚙ は確率微分方程式と同じ
    ("sde", arrivals::row),
    ("sde", sde::row),
    ("evolve", evolve::row),
    ("states", states::row),
    // 分割の幅が 0 に近づく極限（文書 28 の RL6）。任意の代表点でも、極限の行として先に見る
    ("netlimit", crate::netlimit::partitions::row),
    // リーマン和（文書 28）。任意の代表点の和 R(f,Δ,ζ) も、choice の「任意の選び方で動く値」より先に見る
    ("riemann", riemann::row),
    // 選んだ元・余った番号 k を並べる行（文書 28）。点の並びを受け取る命令 interp((ζ_k, f(ζ_k))) の k を、data より先に並べる
    ("choice", choice::row),
    ("data", data::row),
    ("signal", signal::row),
    ("steps", steps::row),
    ("random", random::row),
    // 分割・選んだ元・リーマン和・測度・量が近づく極限（文書 28）
    ("partition", partition::row),
    ("darboux", darboux::row),
    ("measure", measure::row),
    // 時間尺度の積分 ∫ f Δt の柱・極限と積分の順番（文書 41 の CG7）。記法が無ければすぐ帰る
    ("scale_steps", scale_steps::row),
    ("limit_steps", limit_steps::row),
    ("netlimit", crate::netlimit::row),
    // 時間で変わる流れと、運ばれる領域（文書 30 の DF7）: 今までは誤りの組 (y,-x+cos t) と、⚙ を入れたベクトル場・微分方程式の行だけ
    ("transport", transport::row),
    ("probe", probe::shape),
    // 点の内積・長さの式だけの行 p(t)·v・‖p(t)‖ は、横が t のグラフ
    ("vector_values", vector_values::row),
    // Δ・∇・Σ だけの、文字の入った等式（文書 41 の CG4）。ほかの機能の後で
    ("discrete_late", crate::derivatives::moving::late),
    // 3 つ以上の行列・テンソルの積の行に、図へ進むボタンだけを足す（ほかの機能の後で）
    ("networks", networks::button),
];

/// 数・関数の定義として読ませない行（乱数の宣言・時間発展・系・格子の漸化式・関数の列・番号つきの集合）。上から順に試す。
/// ほかの行が引き受けられるのを見て決めてもよい（`Y = X² + 1` は X が乱数なら乱数。[`Known::claims`]。増えなくなるまで何度も試す）
pub const CLAIMS: &[(&str, ClaimFn)] = &[
    ("index_rows", index_rows::claim),
    ("hulls", hulls::claim),
    // 微分形式の定義（文書 36 の RG2）
    ("matrix_forms", matrix_forms::claim),
    ("forms", forms::claim),
    ("permutation", permutation::claim),
    ("landau", landau::claim),
    // ブール代数とその拡張（文書 32）
    ("algebra", algebra::claim),
    ("cube", cube::claim),
    ("walsh", walsh::claim),
    ("order", order::claim),
    ("set_algebra", set_algebra::claim),
    ("fuzzy", fuzzy::claim),
    ("transitions", transitions::claim),
    ("waveform", waveform::claim),
    ("modal", modal::claim),
    ("edge_bits", edge_bits::claim),
    ("mappings", mappings::functions::claim),
    ("set_of_sets", set_of_sets::claim),
    ("finite_topology", finite_topology::claim),
    ("matrix_sets", matrix_sets::claim),
    ("numbers", numbers::claim),
    ("elimination", elimination::claim),
    ("quotient", quotient::claim),
    ("lines", lines::claim),
    // 乱数から作った量 Y = X_1² が見るので、乱数より先に
    ("sde", arrivals::claim),
    ("sde", sde::claim),
    ("random", random::claim),
    ("evolve", evolve::claim),
    // 行列の微分方程式 U′ = A(t)U の U(t)（連立の系の状態より先に）
    ("expansion", expansion::claim),
    ("states", states::claim),
    ("grid", grid::claim),
    ("steps", steps::claim),
    ("families", families::claim),
    ("table", table::claim),
    ("partition", partition::claim),
    ("decompose", decompose::claim),
    ("choice", choice::claim),
    ("measure", measure::claim),
    ("probe", probe::claim),
];

/// 式の中で値か関数になる名前（`fit(P, ax + b)`・`f ⊛ g`・`@prob(…)`）
pub(crate) const CALLS: &[(&str, CallFn)] = &[
    ("fit", data::fit),
    ("interp", data::interp),
    ("spline", data::spline),
    ("bezier", data::bezier),
    (crate::parser::CONVOLVE, signal::convolve),
    ("prob", random::prob),
    ("mean", random::mean),
    ("var", random::var),
    ("quantile", spread::quantile),
    ("median", spread::median),
    ("ecdf", spread::ecdf),
    ("std", spread::std),
    // 点の並びの共分散行列 cov(P) と、並び 2 つの共分散 cov(L, M)
    ("cov", random::cov),
    // 定義の行 C = Cov(P)（数の行では、先に random/words.rs が @cov に書き直す）
    ("Cov", random::cov),
    ("iqr", spread::iqr),
    ("partition", partition::partition),
    ("mesh", partition::mesh),
    ("viewprobe", probe::call),
    // 擬似逆行列・条件数（文書 30 の DF4）
    ("pinv", subspaces::values::pinv),
    ("cond", subspaces::values::cond),
    // 余因子行列・対角行列（文書 35 の DT2）
    ("adj", matrix_words::adj),
    ("diag", matrix_words::diag),
    // 掃き出し（文書 37 の LN3）
    ("rref", elimination::values::rref),
    ("echelon", elimination::values::echelon),
    ("linv", elimination::values::linv),
    ("rinv", elimination::values::rinv),
    // 直交化・分解・最小二乗（文書 37 の LN6）
    ("gramschmidt", decompose::values::gramschmidt),
    ("orthogonalize", decompose::values::orthogonalize),
    ("qr", decompose::values::qr),
    ("svd", decompose::values::svd),
    ("chol", decompose::values::chol),
    ("proj", decompose::values::proj),
    ("lstsq", decompose::values::lstsq),
    ("lowrank", decompose::values::lowrank),
    ("inertia", decompose::values::inertia),
    ("roundsolve", decompose::values::roundsolve),
    ("pivotsolve", decompose::values::pivotsolve),
    // 列を積んだベクトル（文書 37 の LN1）
    ("vec", matrix_language::vec),
    // 確率の行列の定常分布・吸収確率・平均の歩数（文書 30 の DF11）
    ("stationary", chain::values::still),
    ("absorb", chain::values::absorb),
    ("absorbtime", chain::values::absorb_time),
    // 見えない状態の列: 前向きの和・すべての観測を使った確率・一番起きやすい道
    ("forward", chain::hidden::forward),
    ("posterior", chain::hidden::posterior),
    ("viterbi", chain::hidden::viterbi),
    // ブール代数とその拡張（文書 32）
    ("Inf", cube::influence),
    ("anf", cube::anf),
    ("maj", cube::maj),
    ("walsh", walsh::value),
    ("mle", walsh::mle),
    ("Stab", walsh::stability),
    ("luk", fuzzy::luk),
    ("entropy", edge_bits::entropy),
    // 三角形の網の接続行列（`expansion/mesh.rs`）
    ("incidence", expansion::incidence),
    ("hodge", expansion::left_over),
    // ルンゲ・クッタの表の次数（`expansion/trees.rs`）
    ("rkorder", expansion::order_value),
    // パーマネント（文書 35 の DT1）
    ("perm", permutation::permanent),
    // 指数の和で割った重み（行ごと）
    ("softmax", tensor_uses::weights::softmax),
    // 道の反復積分・道のつなぎ・逆向き（`histories/paths.rs`）
    ("sig", histories::paths::sig),
    ("concat", histories::paths::concat),
    ("reverse", histories::paths::reverse),
];

/// 記号で書く命令（文書 28）。`\operatorname` の名前ではなく、`latex.ts` か解析器（`parser/notation.rs`）が作る。引数の形は
/// docs/plan-integration-theory.md の記録「RL0」の表。変数を束縛するもの（[`BINDERS`]）の引数は [変数, 頭の引数…, 中身]
pub(crate) const SIGNS: &[(&str, CallFn)] = &[
    // 番号が式の単位ベクトル e_i と、全部 1 のベクトル（`textbook/index_rows.rs` が次元を決めて作る）
    // ベッセル関数の零点 j_{m,k}（`textbook/two_indices.rs` が作る）
    ("jzero", crate::textbook::two_indices::zero),
    ("unitvec", index_rows::unit_vector),
    ("onesvec", index_rows::ones_vector),
    // 番号の最大・最小 max_k P_k Q_{kj}（`textbook/contracted.rs` が、範囲を決めて作る）
    (opened::values::MOST, opened::values::indexmax),
    (opened::values::LEAST, opened::values::indexmin),
    // p 進の絶対値と付値（文書 42 の ST9）
    ("padicabs", unbounded::padic::norm),
    ("valuation", unbounded::padic::count),
    // 積分方程式の近似の解の値（`textbook/fredholm.rs` が作る）
    ("nearsol", crate::textbook::fredholm::near),
    // 式で書けない微分方程式の解の値（`textbook/solutions.rs` が作る）
    ("odeat", crate::textbook::solutions::numeric::at),
    // 共分散・相関係数・値ごとの条件つきの平均と分散（文書 36 の RG1。`random/words.rs` が書き直す）
    ("cov", random::cov),
    ("corr", random::corr),
    // キュムラント κ_3(X)・κ(X,Y,Z)（`random/cumulant.rs`）と、0・1 の乱数の ⊕（`random/exclusive.rs`）
    ("cumulant", random::cumulant),
    ("cumulantof", random::cumulant_of),
    ("xorof", random::xor),
    ("meangiven", random::given_mean),
    // 順序統計量 X_{(k)}（`random/sheet.rs` が書き直す）
    ("ranked", random::ranked),
    ("vargiven", random::given_var),
    // 密度 f_X(x)・f_{X,Y}(x,y)・f_{Y∣X}(y∣x)・f_{X∣X>1}(x)（`random/shorthand.rs` が書き直す）
    ("pdf", random::pdf),
    ("pdfgiven", random::pdf_given),
    ("pdfwithin", random::pdf_within),
    // 分割
    ("nodes", partition::nodes),
    ("nodewidth", partition::nodewidth),
    // リーマン和・上の和・下の和（riemann）、上積分・下積分・スティルチェス・全変動・振れ幅（darboux）
    ("rsum", riemann::rsum),
    ("upsum", riemann::upsum),
    ("downsum", riemann::downsum),
    ("upint", darboux::upint),
    ("lowint", darboux::lowint),
    ("infpart", darboux::infpart),
    ("suppart", darboux::suppart),
    ("stieltjes", darboux::stieltjes),
    ("variation", darboux::variation),
    ("posvar", darboux::posvar),
    ("negvar", darboux::negvar),
    ("oscillation", darboux::oscillation),
    // 測度・外測度・容積・測度の式・ルベーグ積分・ノルム
    ("measure", measure::measure),
    ("outermeasure", measure::outermeasure),
    ("innermeasure", measure::innermeasure),
    ("outercontent", measure::outercontent),
    ("innercontent", measure::innercontent),
    ("size", measure::size),
    ("length", measure::length),
    ("area", measure::area),
    ("volume", measure::volume),
    ("pushforward", measure::pushforward),
    ("restrict", measure::restrict),
    ("pointmass", measure::pointmass),
    ("increment", measure::increment),
    ("rnd", measure::rnd),
    ("absmeasure", measure::jordan),
    ("posmeasure", measure::jordan),
    ("negmeasure", measure::jordan),
    ("lebint", measure::lebint),
    ("lpnorm", measure::lpnorm),
    ("lpnormon", measure::lpnormon),
    // 「〜が収束」の条件を、決められなかったとき（文書 33 の TS4）
    (disc::condition::CONVERGES, disc::undecided),
    ("esssup", measure::esssup),
    ("essinf", measure::essinf),
    // 選んだ元の上限・下限・最大・最小 sup_ζ（引数は [名前, 集合か空の文, 中身]。解析器の `notation_op` が作る）
    ("choicesup", choice::choicesup),
    ("choiceinf", choice::choiceinf),
    ("choicemax", choice::choicemax),
    ("choicemin", choice::choicemin),
    // 点と集合の距離（`setmath` が d(p,A) を書き直す。文書 26 の SN18）
    ("setdist", setmath::distance),
    // 集合の直径（`setmath/words.rs` が diam(A) を書き直す。文書 36 の RG4）
    ("setdiam", setmath::diameter),
    // 支持関数 h_A(θ) と幅（`setmath` が書き直す。文書 30 の DF10）
    ("supportof", convexity::support),
    ("widthof", convexity::width),
    // 集合の集合の個数（`set_of_sets::counted` が字句の頭で替える。文書 26 の SN21）
    ("setcount", set_of_sets::count),
    // 集合の階数 rank(V_3)（文書 31 の LF7）
    ("setrank", set_of_sets::rank),
    // σ_min(M)・σ_max(M)・ρ(M)（文書 30 の DF4）
    ("sigmamin", subspaces::values::sigma_min),
    ("sigmamax", subspaces::values::sigma_max),
    (matrix_values::SINGULAR, matrix_values::singular),
    ("specrad", subspaces::values::radius),
    // 右に並べた行列 [A∣b] と、分解の部品（文書 37 の LN3。`elimination/claims.rs` が PA=LU を書き直す）
    ("beside", elimination::values::beside),
    ("elimpart", elimination::values::part),
    // 大きい順の固有値 λ_k(H)（文書 37 の LN8。`conditions::open` が作る）
    (conditions::EIGEN, conditions::eigenvalue),
    // 極分解の Q・S（名前 polar は極集合なので、解析器が polar_Q(A)・(Q,S)=polar(A) から作る）
    ("polardec", decompose::values::polar),
    (decompose::values::TABLE, decompose::values::gram_table),
    (decompose::values::FUNCTIONS, decompose::values::on_functions),
    // ヤコビ行列 J_F(u,v)・∂(X,Y)/∂(u,v)（文書 30 の DF14）
    ("jacobian", jacobian::jacobian),
    ("hessian", jacobian::hessian),
    ("jacobianof", jacobian::jacobianof),
    // 小行列 A_{\hat i\hat j}（文書 35 の DT1）
    ("minor", permutation::minor),
    // 平行体の大きさ・座標面への影（`areas/read.rs` が |u∧v| などから作る）
    (crate::areas::blade::NAME, crate::areas::blade::value),
    // 行列の部分 (A)_{:,2}・後ろの添字 (A^3)_{12}・成分ごとのべき（文書 37 の LN1）
    ("submat", matrix_language::submat),
    ("falling", matrix_language::suffix),
    ("hadamardpow", matrix_language::entrywise_power),
    // 関係の合成 R ∘_(max,min) S（文書 32 の BA7。`fuzzy/notation.rs` が書き直す）
    ("relcomp", fuzzy::relcomp),
    // とびとびの微積分・q 解析・分数階（文書 41 の CG4。`discrete.rs`）
    ("fracd", crate::discrete::fracd),
    ("capd", crate::discrete::capd),
    ("glfd", crate::discrete::glfd),
    ("fraci", crate::discrete::fraci),
    ("qdiff", crate::discrete::qdiff),
    ("qint", crate::discrete::qint),
    ("qnum", crate::discrete::qnum),
    ("qfact", crate::discrete::qfact),
    ("qbinom", crate::discrete::qbinom),
    ("tsdiff", crate::discrete::tsdiff),
    ("tsint", crate::discrete::tsint),
    ("tsnext", crate::discrete::tsnext),
    ("tsprev", crate::discrete::tsprev),
    ("tsgrain", crate::discrete::tsgrain),
    // 積の積分・順序のある指数関数（文書 41 の CG6）
    (product_integral::PRODUCT, product_integral::product),
    (product_integral::ORDERED, product_integral::ordered),
    // 確率積分 ∫ f dW・∫ f∘dW、道に沿った ∫ f dt、2 次変分（文書 41 の CG5。`stochastic.rs`）
    ("ito", stochastic::ito),
    ("strat", stochastic::strat),
    ("dtint", stochastic::dtint),
    ("qvar", stochastic::qvar),
    // 値がベクトルの関数 u の ∂u_i/∂x_j（`tensor_uses::open` が作る）
    (tensor_uses::strain::SLOPE, tensor_uses::strain::slope),
    // Σ の中の p log p（0 log 0 = 0）
    (tensor_uses::entropy::PLOGP, tensor_uses::entropy::plogp),
    // ∫_{s<t} dX¹ dX²（`iteratedText.ts` が作る）
    (histories::paths::WHOLE, histories::paths::whole),
    (histories::paths::BETWEEN, histories::paths::between),
    // 並びの 1 番目より前を 0 とした項 u_(t-i)（`textbook/iterated.rs` が作る）
    (histories::lags::PAST, histories::lags::past),
];

/// 変数を束縛する命令: `@upint(x,a,b)(f)`・`@stieltjes(x,a,b)(f,g(x))`・`@lebint(集合; 測度; x)(f)`（[`SIGNS`] の関数が受ける）
pub const BINDERS: &[&str] = &["upint", "lowint", "stieltjes", "lebint", "increment", product_integral::PRODUCT, product_integral::ORDERED, "ito", "strat", "dtint", opened::values::MOST, opened::values::LEAST];

/// 直後の項に掛かる命令: `@infpart U(f,Δ)`・`@suppart L(f,Δ)`
pub const PREFIXES: &[&str] = &["infpart", "suppart"];

/// 絵でなく数だけを頼む口（画面の `askView(…)`。名前, 関数）。音の標本など、行の式の値をまとめて欲しいとき
pub const ASKS: &[(&str, AskFn)] = &[("elimination", elimination::answer), ("conditions", conditions::answer), ("samples", samples::answer), ("quotient", quotient::answer), ("sumrows", riemann::pieces::rows::answer), ("imagepane", image_pane::answer), ("complexrow", complex_row::answer), ("complexshadow", crate::complex_shadow::answer), ("convexity", convexity::answer), ("convergence", convergence::answer), ("transport", transport::answer), ("slicepoint", slice_point::answer), ("raydepth", ray_depth::answer), ("sightmask", ray_depth::mask)];

/// 行を見て答える関数
pub type ViewFn = fn(&Row) -> Result<Shaped, String>;
/// 行を引き受けるかを決める関数
pub type ClaimFn = fn(line: &str, known: &Known) -> Option<Claim>;
/// 式の中の命令の値を作る関数。引数は展開する前の式（`x.val(…)`・`x.scalar(…)` で展開する）
pub(crate) type CallFn = fn(&mut Expander, &[Expr]) -> Result<Val, String>;
/// 引き受けた名前の、式の中での値を作る関数。`None` なら、ふつうの文字のまま
pub(crate) type ValueFn = fn(&mut Expander, &Claim, &Use) -> Result<Option<Val>, String>;
/// `p log p` の命令の名前
pub(crate) fn plogp_name() -> &'static str {
    tensor_uses::entropy::PLOGP
}

/// 数だけの頼みに答える関数（2 つ目は頼みの引数の文）
pub type AskFn = fn(&Row, &str) -> Result<Answer, String>;

/// 行を見た機能の答え
#[derive(Debug)]
pub enum Shaped {
    /// 自分の行でない。今までの道へ
    No,
    /// 自分が描く
    Scene(Scene),
    /// 今までの道で描いて、その上に重ねる（当てはめの残差・畳み込みの窓）。`Scene::kind` は使わない
    Over(Scene),
    /// 書き直した文の全部を今までの道へ渡し、重ねて描く（番号 k ごとの線 `x=ζ_k`。文書 28 の 2.3）
    Each(Vec<String>),
    /// 書き直した文を今までの道へ（引数を省いた ∂H/∂p を補った常微分方程式・乱数を番号の値にした漸化式）。知らせは [`crate::expand::add_note`]
    Rewrite(String),
    /// 書き直した文を今までの道で描いて、その上に重ねる（代表点を省いた面積分の和。文書 28 の RL9）
    Recast(String, Scene),
}

/// 機能の名前の命令で、まだ中身が無いときの誤り
pub fn soon(name: &str) -> String {
    format!("{name} は準備中です")
}

/// 今度の機能の命令か（記号で書く命令 [`SIGNS`] も）。解析器が `@名前(…)` を、展開の段が節を命令と読むのに使う
pub fn has(name: &str) -> bool {
    named(name) || SIGNS.iter().any(|s| s.0 == name)
}

/// 今度の機能の名前か（今までの命令と同じ名前は入れない）。解析器が `{名前}(…)` を命令と読むのに使う
pub fn named(name: &str) -> bool {
    (name.len() >= 3 || name == "qr") && !SHARED.contains(&name) && (VIEWS.iter().any(|v| v.0 == name) || CALLS.iter().any(|c| c.0 == name))
}

/// 添字を取る命令 $\operatorname{Inf}_x(f)$・$\operatorname{Stab}_{1/2}(f)$（[`CALLS`] の名前）。添字は、関数の引数の頭に入る:
/// `Inf_x(f)` は `[x, f]`、`Inf(f)` は `[f]`
const SUBSCRIPTED: &[&str] = &["Inf", "Stab", "gramschmidt", "orthogonalize", "qr", "svd", "polardec", "polar", "proj", "sig"];

/// 字句の名前が添字を取る命令なら、その命令と、名前に付いて届いた添字（`Inf1` → `1`・`Stab_rho` → `rho`。`{Inf}_(x)` の `Inf` なら無し）
pub fn subscripted(name: &str) -> Option<(&'static str, Option<&str>)> {
    SUBSCRIPTED.iter().find_map(|op| {
        let rest = name.strip_prefix(op)?;
        if rest.is_empty() {
            return Some((*op, None));
        }
        let sub = rest.strip_prefix('_').unwrap_or(rest);
        let number = !sub.is_empty() && sub.len() < 9 && sub.bytes().all(|b| b.is_ascii_digit());
        let word = rest.starts_with('_') && !sub.is_empty() && sub.chars().all(char::is_alphanumeric);
        (number || word).then_some((*op, Some(sub)))
    })
}

// ---------------------------------------------------------------------------
// 行（機能の関数が受け取るもの）
// ---------------------------------------------------------------------------

/// 機能に渡す、行 1 つ
pub struct Row<'a> {
    /// 行の文（計算エンジンの式。前後の空白は無い）
    pub source: &'a str,
    /// スライダーの値（機能が使った名前は [`Row::program`] などが数える）
    pub params: &'a Params,
    pub space: &'a Space,
    /// 表示範囲（横・奥（2D は縦）・縦の順に下端・上端。2D は初めの 4 つだけ使う）
    pub view: [f64; 6],
    /// 2D 表示か
    pub flat: bool,
    /// 動かしている間・再生中か（粗くてよい）
    pub coarse: bool,
    /// 絵が要るか。偽（関係の判定・交点の相手の行など）なら種類の文だけでよい
    pub draw: bool,
    /// ⚙ の値（画面の `item.view`）
    pub settings: &'a Settings,
}

/// 引数 1 つ（[`Row::args`]）
#[derive(Debug, Clone, PartialEq)]
pub struct Arg {
    pub text: String,
    /// 行の文の中の始まり（文字単位）
    pub at: usize,
}

impl Row<'_> {
    /// `名前(引数, …)` の行の引数の文（いちばん外のカンマで分ける）。行の全体がこの形でなければ空
    pub fn args(&self) -> Vec<Arg> {
        head(self.source).and_then(|h| h.args).unwrap_or_default()
    }

    /// 式の文を読んで展開した式（組 $(a, b)$ なら成分ごと）。変数は残る。定義の名前・引き受けた名前も使える
    pub fn exprs(&self, text: &str) -> Result<Vec<Expr>, String> {
        let e = crate::parser::parse_with(text, &crate::expand::names()).map_err(|e| e.to_string())?;
        self.expanded(&e)
    }

    /// 解析した式を展開した式（組なら成分ごと）
    pub fn expanded(&self, e: &Expr) -> Result<Vec<Expr>, String> {
        Ok(match crate::expand::expand(e, self.params)? {
            Expr::Tuple(items) => items,
            e => vec![e],
        })
    }

    /// 式の文（組なら成分ごと）を、変数 `vars` の計算する命令にする。ほかの文字はスライダー（使ったものは数える）
    pub fn program(&self, text: &str, vars: &[&str]) -> Result<Vec<Program>, String> {
        self.exprs(text)?.iter().map(|e| self.compile(e, vars)).collect()
    }

    /// 展開した式を、変数 `vars` の計算する命令にする
    pub fn compile(&self, e: &Expr, vars: &[&str]) -> Result<Program, String> {
        let p = Program::compile_with(e, vars, self.params)?;
        crate::expand::note_params(p.used_params());
        Ok(p)
    }

    /// 数とスライダーだけの式の文の値（組なら成分ごと）。`what` は誤りの文の頭（「反復の初期点」）
    pub fn numbers(&self, text: &str, what: &str) -> Result<Vec<f64>, String> {
        self.exprs(text)?
            .iter()
            .map(|e| {
                let p = self.compile(e, &[]).map_err(|err| crate::eval::param_error(err, || format!("{what}は、数とスライダーだけで書いてください")))?;
                let mut out = [num_complex::Complex64::new(0.0, 0.0)];
                p.eval_batch(&[], &mut out);
                let v = crate::eval::as_real(out[0]);
                if v.is_finite() { Ok(v) } else { Err(format!("{what}は、有限の実数にしてください")) }
            })
            .collect()
    }

    /// [`Row::numbers`] で、数 1 つ
    pub fn number(&self, text: &str, what: &str) -> Result<f64, String> {
        match self.numbers(text, what)?.as_slice() {
            [v] => Ok(*v),
            _ => Err(format!("{what}は、数 1 つにしてください")),
        }
    }

    /// 画面の軸に合わせた点（表示の設定の回転・表示する座標。2D では $z = 0$）。`p` は元の座標（x, y, z, …。足りない成分は 0）
    pub fn place(&self, p: &[f64]) -> P3 {
        let mut out = self.space.place(p);
        if self.flat {
            out[2] = 0.0;
        }
        out
    }

    /// 行の文に出る数（値, 文字の位置）。並びの番号が、つかめる点の書き戻し先 [`Write::Number`]
    pub fn numbers_in(&self) -> Vec<(f64, usize)> {
        let Ok(toks) = crate::parser::tokenize(self.source) else { return Vec::new() };
        toks.iter().filter_map(|t| if let crate::parser::Tok::Num(v) = t.tok { Some((v, t.pos)) } else { None }).collect()
    }

    /// 引数 `arg`（`(4, 1)`・`a`・`(a, 2)`）の点を、つかめる点にする。数で書いた成分はその数に、スライダー 1 つの成分はそのスライダーに書き戻す。
    /// どの成分も式（`2a + 1`）なら `None`
    pub fn handle(&self, arg: &Arg, at: P3) -> Option<InputPoint> {
        let chars: Vec<char> = arg.text.chars().collect();
        let inner = if chars.first() == Some(&'(') && chars.last() == Some(&')') { 1..chars.len() - 1 } else { 0..chars.len() };
        let start = inner.start;
        let text: String = chars[inner].iter().collect();
        let numbers = self.numbers_in();
        let mut write = [Write::None, Write::None, Write::None];
        for (k, part) in split_args(&text)?.into_iter().enumerate().take(3) {
            let (from, len) = (arg.at + start + part.at, part.text.chars().count());
            let word = part.text.trim().trim_start_matches(['-', '−']).trim();
            write[k] = if word.parse::<f64>().is_ok() {
                numbers.iter().position(|(_, p)| (from..from + len).contains(p)).map_or(Write::None, Write::Number)
            } else {
                let name = unwritten(part.text.trim());
                if self.params.contains_key(&name) { Write::Param(name) } else { Write::None }
            };
        }
        write.iter().any(|w| *w != Write::None).then_some(InputPoint { at, write, within: None })
    }

    /// ほかの行が引き受けられた名前（乱数の宣言など。[`CLAIMS`]）。使ったと数えるので、その行が変わると計算し直される
    pub fn claim(&self, name: &str) -> Option<Claim> {
        crate::expand::current_defs().views.used(name, self.params)
    }

    /// 名前の、ほかの行の ⚙ の値（X の行の種など。[`Settings::of`]）
    pub fn settings_of(&self, name: &str) -> Settings {
        self.settings.of(name)
    }

    /// この行の計算の途中を覚える鍵（`timing::save`・`resume`）。`what` は機能の中の仕事の名前。
    /// 行の文・表示範囲・設定に加えて、頼みの全部の入力（定義・スライダー）が入る
    pub fn key(&self, what: &str) -> String {
        crate::timing::digest(&[&what, &self.source, &self.view, &self.flat, &self.coarse, &self.settings.text, &self.params, &crate::expand::current_defs(), &crate::log_axes::now()])
    }
}

/// ⚙ の値（画面が「鍵=値」の行で送る。[`crate::view_settings`]）。真偽は `true`・`false`
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Settings {
    /// 送られたままの文
    text: String,
    own: Vec<(String, String)>,
    /// ほかの定義の行の値（名前, 鍵, 値）
    others: Vec<(String, String, String)>,
}

impl Settings {
    /// 「鍵=値」の行を読む。ほかの行の値は「@名前 鍵=値」
    pub fn parse(text: &str) -> Settings {
        let mut out = Settings { text: text.into(), ..Default::default() };
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else { continue };
            match key.strip_prefix('@').and_then(|k| k.split_once(' ')) {
                Some((name, key)) => out.others.push((name.into(), key.trim().into(), value.into())),
                None => out.own.push((key.trim().into(), value.into())),
            }
        }
        out
    }

    /// 値の文（無ければ `None`）
    pub fn text(&self, key: &str) -> Option<&str> {
        self.own.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
    }

    /// 数の値（無いか、数でなければ `default`）
    pub fn number(&self, key: &str, default: f64) -> f64 {
        self.text(key).and_then(|v| v.trim().parse::<f64>().ok()).filter(|v| v.is_finite()).unwrap_or(default)
    }

    /// 入り切りの値（無ければ `default`）
    pub fn on(&self, key: &str, default: bool) -> bool {
        self.text(key).map_or(default, |v| matches!(v.trim(), "true" | "1"))
    }

    /// ほかの定義の行 `name` の値
    pub fn of(&self, name: &str) -> Settings {
        let own: Vec<(String, String)> = self.others.iter().filter(|(n, _, _)| n == name).map(|(_, k, v)| (k.clone(), v.clone())).collect();
        let text = own.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join("\n");
        Settings { text, own, others: Vec::new() }
    }
}

// ---------------------------------------------------------------------------
// 引き受けた行（CLAIMS）
// ---------------------------------------------------------------------------

/// 行を引き受けるかを決めるときに、もう分かっていること
pub struct Known<'a> {
    /// 今までに引き受けた行
    pub claims: &'a Claims,
    /// スライダーの値
    pub params: &'a Params,
    /// 式の一覧の行の全部（同じ名前をほかの行が決めているかを見る）
    pub lines: &'a [&'a str],
}

/// 機能が引き受けた行 1 つ。この行は数・関数の定義として読まれず、名前は [`Claim::value`] が値にする
#[derive(Clone)]
pub struct Claim {
    /// 行が決める名前（1 つ目が行の代表。`X_1` は `X1`、`{alpha}` は `alpha`、`X_(k)` は `X`。[`unwritten`]）。
    /// 2 行以上で 1 つのもの（格子・関数の列）は、段の行 `a_(n+1)(i,j) = …` が `a`、初めの行 `a_0(i,j) = …` が `a0`、端の行 `D(i,0) = …` が
    /// `D(i,0)`（同じ代表の行は上の 1 行しか引き受けないため）。**画面の `viewNames.ts` の `viewDefinitionName` と同じ名前にする**
    /// （食い違うと、その行を直しても、使う行が計算し直されない）。段の行の値を作るときは、初めの行も [`crate::expand::note_used`] で数える
    pub names: Vec<String>,
    /// 何の行か（「乱数」「時間発展」。値にできない所で使ったときの誤りの文と、描く関数の無い行の種類の文に出す）
    pub label: &'static str,
    /// 引き受けた機能の名前（[`CLAIMS`]。入口が入れる）
    feature: &'static str,
    /// 行の文
    pub line: String,
    /// 式の中での値（`X_(k)` を番号の乱数に、`F_(5)(x)` を 5 段目の値に）。`None` なら、式の中で使うと誤り
    pub(crate) value: Option<ValueFn>,
    /// 代わりに数・関数の定義として読ませる文（漸化式の乱数を番号の値に置き換えたもの。行を分けて 2 つ以上でもよい）。`None` なら読ませない
    pub instead: Option<String>,
    /// 解析器に知らせる印（分割の名前 `Delta%partition`・点の文字 `x%node`・測度の名前 `mu%measure`。`parser/notation.rs`）
    pub marks: Vec<String>,
    /// 名前の後ろの括弧を呼び出しと読むか: 引数だけの `D(2, 3)`
    pub callable: bool,
    /// 番号と引数の `F_(n)(x)`・`a_(5)(2, 3)` を呼び出しと読むか
    pub indexed: bool,
    /// 読んだ中身（機能が自分で使う。読み直さないため）
    pub data: Option<Rc<dyn std::any::Any>>,
}

impl std::fmt::Debug for Claim {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}", self.label, self.line)
    }
}

impl Claim {
    pub fn new(label: &'static str, line: &str, names: &[&str]) -> Claim {
        Claim {
            names: names.iter().map(|n| n.to_string()).collect(),
            label,
            feature: "",
            line: line.into(),
            value: None,
            instead: None,
            marks: Vec::new(),
            callable: false,
            indexed: false,
            data: None,
        }
    }

    /// 行の代表の名前
    pub fn name(&self) -> &str {
        self.names.first().map_or("", String::as_str)
    }
}

/// 引き受けた名前の使い方（[`ValueFn`]）
pub struct Use<'a> {
    pub name: &'a str,
    /// 番号（`X_(k)` の k・`X_1` の 1）
    pub index: Option<&'a Expr>,
    /// 括弧の引数（`F_(5)(x)` の x）
    pub args: &'a [Expr],
}

/// 引き受けた行の表（[`crate::expand::Defs::views`]）
#[derive(Debug, Clone, Default)]
pub struct Claims {
    list: Vec<Claim>,
    /// 式の一覧の行の全部（引き受けていない行も。[`Known::lines`]）
    lines: Lines,
}

/// 式の一覧の行。計算の途中を覚える鍵（`timing::digest`。`Debug` の文から作る）には入れない（関係の無い行を直しても、続きから進めるように）
#[derive(Clone, Default)]
struct Lines(Vec<String>);

impl std::fmt::Debug for Lines {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("…")
    }
}

impl Claims {
    /// 式の一覧の行の全部
    pub fn lines(&self) -> Vec<&str> {
        self.lines.0.iter().map(String::as_str).collect()
    }
}

impl Claims {
    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = &Claim> {
        self.list.iter()
    }

    /// 名前を決めた行
    pub fn get(&self, name: &str) -> Option<&Claim> {
        self.list.iter().find(|c| c.names.iter().any(|n| n == name))
    }

    /// 名前を決めた行（使った定義・スライダーに数える）
    fn used(&self, name: &str, params: &Params) -> Option<Claim> {
        let c = self.get(name)?;
        crate::expand::note_used(c.name());
        note_sliders(&c.line, params);
        Some(c.clone())
    }

    /// 微分形式の行の名前か
    pub(crate) fn is_form(&self, name: &str) -> bool {
        self.get(name).is_some_and(|c| c.label.contains("微分形式"))
    }

    /// 変数の名前 `X`・`X1`（X の 1 番）が、引き受けた名前か
    pub(crate) fn mentions(&self, var: &str) -> bool {
        // 分割の点 x_2（文書 28。文字 x は引き受けた名前ではなく、印 `x%node`）
        let node = |h: &str| self.list.iter().any(|c| c.marks.iter().any(|m| m.strip_suffix(crate::parser::NODE) == Some(h)));
        !self.list.is_empty() && (self.get(var).is_some() || crate::expand::split_subscript(var).is_some_and(|(h, _)| self.get(h).is_some() || node(h)))
    }

    /// 解析器に知らせる名前: 呼び出しの名前 `D` と、番号つきの呼び出しの印 `F_`
    pub(crate) fn parser_names(&self) -> Vec<String> {
        let called = self.list.iter().filter(|c| c.callable).flat_map(|c| c.names.iter().cloned());
        let indexed = self.list.iter().filter(|c| c.indexed).flat_map(|c| c.names.iter().map(|n| format!("{n}_")));
        called.chain(indexed).chain(self.list.iter().flat_map(|c| c.marks.iter().cloned())).collect()
    }

    /// 定義の行から、引き受けた行を外したもの（[`Claim::instead`] があれば、その文に替える）
    pub(crate) fn leave(&self, lines: &[&str]) -> Vec<String> {
        lines
            .iter()
            .flat_map(|l| match self.list.iter().find(|c| c.line == *l) {
                // 1 行で名前を 2 つ以上決める行（PA=LU）は、名前ごとの行に分かれる
                Some(c) => c.instead.iter().flat_map(|t| t.lines()).map(String::from).collect(),
                None => vec![l.to_string()],
            })
            // 1 行で名前をいくつも決めるもの（(Q,R)=qr(A)）は、名前ごとの行に
            .flat_map(|l| l.split('\n').map(str::to_string).collect::<Vec<_>>())
            .collect()
    }
}

/// 行を機能に順に見せて、引き受けた機能の答え
fn claimed_by(line: &str, known: &Known) -> Option<Claim> {
    // m_A(B) = O は、最小多項式に行列を入れた等式（文書 37 の LN4）
    // d(W_t³) = 3W_t² dW_t + … は、関数 d の定義でなく、微分の等式（文書 41 の CG5）
    if matrix_functions::is_claim(line, known.lines.iter().copied()) || matrix_values::is_claim(line, known.lines.iter().copied()) || stochastic::is_differential(line) || unbounded::owns(line, known.params, known.lines) {
        return None;
    }
    CLAIMS.iter().find_map(|(feature, f)| f(line, known).map(|c| Claim { feature, ..c }))
}

/// 定義の行を機能に見せて、引き受けた行を集める（[`crate::expand::Defs::parse`]）
pub(crate) fn claims(lines: &[&str], params: &Params) -> Claims {
    let mut out = Claims { lines: Lines(lines.iter().map(|l| l.to_string()).collect()), ..Default::default() };
    let mut rest: Vec<&str> = lines.to_vec();
    // 引き受けた行を見て決まる行（Y = X² + 1）があるので、増えなくなるまで繰り返す
    loop {
        let before = rest.len();
        rest.retain(|line| {
            let found = claimed_by(line, &Known { claims: &out, params, lines });
            // 同じ名前の行が 2 つあれば、上の行だけ
            let fresh = found.filter(|c| !c.names.iter().any(|n| out.get(n).is_some()) && !choice::elsewhere(c, lines));
            let taken = fresh.is_some();
            out.list.extend(fresh);
            !taken
        });
        if rest.len() == before || out.list.is_empty() {
            return out;
        }
    }
}

/// 番号つきの関数の値 $f_n(x)$ を、全部その式に開いたもの（開けないもの・数値で計算した係数の混ざるものはそのまま）
pub(crate) fn with_members(defs: &crate::expand::Defs, params: &Params, e: &Expr) -> Expr {
    e.rewrite(&|e| match e {
        Expr::Op { op, .. } if op == INDEXED => match claimed_value(&mut Expander::new(defs, params), e) {
            Ok(Some(Val::S(v))) if v != *e && !crate::exact::convert::rounded_numbers(&v) => Some(v),
            _ => None,
        },
        _ => None,
    })
}

/// 式の節が、引き受けた名前（`X`・`X_1`・`X_(k)`・`D(2, 3)`・`F_(5)(x)`）なら、その値。スライダーに同じ名前があれば、そちらが勝つ
pub(crate) fn claimed_value(x: &mut Expander, e: &Expr) -> Result<Option<Val>, String> {
    // ∫ c² dc・Σ_c などが束縛する文字は、選んだ元 c とは別のもの
    if let Expr::Binder { op, var, args, body } = e {
        if x.defs.views.get(var).is_some_and(choice::is_choice) {
            let own = format!("choicebound{}", var);
            let body = body.substitute(&|v| (v == var).then(|| Expr::Var(own.clone())));
            return x.val(&Expr::Binder { op: op.clone(), var: own, args: args.clone(), body: Box::new(body) }).map(Some);
        }
        return Ok(None);
    }
    let digits;
    let (name, index, args): (&str, Option<&Expr>, &[Expr]) = match e {
        Expr::Var(v) if x.defs.views.get(v).is_some() => (v, None, &[]),
        Expr::Var(v) => match crate::expand::split_subscript(v) {
            Some((head, d)) => {
                digits = Expr::Num(d.parse().unwrap_or(f64::NAN));
                (head, Some(&digits), &[])
            }
            None => return Ok(None),
        },
        Expr::Index { name, index } => (name, Some(index), &[]),
        Expr::Apply { name, primes: 0, args } => (name, None, args),
        Expr::Op { op, args } if op == INDEXED => match args.as_slice() {
            [Expr::Var(n), index, rest @ ..] => (n, Some(index), rest),
            _ => return Err("内部エラー: 番号つきの呼び出しの形".into()),
        },
        _ => return Ok(None),
    };
    if matches!(e, Expr::Var(v) if x.params.contains_key(v)) {
        return Ok(None);
    }
    // 分割の点 x_k（文書 28。点の文字 x そのものは、引き受けた名前ではない）
    let Some(claim) = x.defs.views.used(name, x.params) else { return partition::node(x, e) };
    // 関数の列 f_n と、番号の無い関数 f（極限の関数など）は別のもの
    if index.is_none() && claim.indexed && x.defs.get(name).is_some() {
        return Ok(None);
    }
    match claim.value {
        Some(f) => f(x, &claim, &Use { name, index, args }),
        // 書き直した文が、ふつうの定義になっている
        None if claim.instead.is_some() => Ok(None),
        None => Err(format!("{name}（{}の行の名前）は、この式の中ではまだ使えません", claim.label)),
    }
}

/// 時間の守りで切れて別の道へ落ちた行の誤りが、束縛された文字の名前の誤り（変数 'j' は…使えません）なら、本当のわけに。
/// `cuts` は、行を読み始める前の [`crate::timing::cuts`]。行のどこかで束縛なしに使う文字（決め忘れたパラメータ）なら、そのまま
pub(crate) fn hurried(source: &str, err: String, cuts: u64) -> String {
    let Some((name, _)) = err.strip_prefix("変数 '").and_then(|r| r.split_once('\'')).filter(|(_, r)| r.contains("使えません")) else { return err };
    let known = crate::expand::names();
    let uses = |t: &str| crate::parser::tokenize(t).is_ok_and(|v| v.iter().any(|t| matches!(&t.tok, crate::parser::Tok::Var(v) if v == name)));
    // その文字を使う行の全部で、束縛された文字か、左辺の引数・番号
    let bound = |t: &str| {
        let Ok(chains) = crate::parser::parse_system_with(t, &known) else {
            // 集合の定義の行 B = {…}
            let Some(Ok(f)) = t.split_once('=').map(|(_, set)| crate::parser::parse_formula(&format!("0∈{set}"), &known)) else { return false };
            let mut free = Vec::new();
            f.collect_vars(&mut free);
            return !free.iter().any(|v| v == name);
        };
        chains.iter().all(|c| {
            let (mut free, mut own) = (Vec::new(), Vec::new());
            c.exprs.iter().for_each(|e| e.collect_vars(&mut free));
            match c.exprs.as_slice() {
                [Expr::Index { index, .. }, _, ..] => index.collect_vars(&mut own),
                [Expr::Apply { args, .. }, _, ..] => args.iter().for_each(|a| a.collect_vars(&mut own)),
                _ => {}
            }
            own.iter().any(|v| v == name) || !free.iter().any(|v| v == name)
        })
    };
    let defs = crate::expand::current_defs();
    let lines = defs.views.lines();
    // 内部の名前（k′・#1）は、行の文には出てこない
    let hidden = name.contains(['′', '″', '#']);
    let rows: Vec<&str> = std::iter::once(source).chain(lines).filter(|t| uses(t)).collect();
    if hidden || !rows.is_empty() && rows.iter().all(|t| bound(t)) {
        // 本当に決めていない名前が行にあれば、その名前を言う
        let mut free = Vec::new();
        if let Ok(chains) = crate::parser::parse_system_with(source, &known) {
            chains.iter().flat_map(|c| &c.exprs).for_each(|e| e.collect_vars(&mut free));
        }
        let params = crate::expand::sliders();
        let missing = |v: &&String| *v != name && v.chars().count() == 1 && crate::expand::definable(v) && crate::equation::coord_index(v).is_none() && !matches!(v.as_str(), "t" | "u" | "v" | "theta" | "phi") && !params.contains_key(*v) && !known.contains(*v);
        if let Some(v) = free.iter().find(missing) {
            return format!("変数 '{v}' はここでは使えません（パラメータとして定義してください）");
        }
        if crate::timing::cuts() == cuts {
            return err;
        }
        return "時間の中で決められませんでした（計算機が混んでいるときは、少し後でもう一度試してください）".into();
    }
    err
}

/// 式の中の命令の値（[`CALLS`]）
pub(crate) fn call(x: &mut Expander, op: &str, args: &[Expr]) -> Result<Val, String> {
    // 同じ名前のスライダーがあれば、今までどおり掛け算（`table (x + 1)`）
    if x.params.contains_key(op) {
        let arg = if let [a] = args { a.clone() } else { Expr::Tuple(args.to_vec()) };
        return x.val(&Expr::Bin(BinOp::Mul, Box::new(Expr::Var(op.into())), Box::new(arg)));
    }
    // 添字の付いた同じ名前のスライダー Inf_1・Stab_ρ も
    if let (true, [sub, rest @ ..]) = (SUBSCRIPTED.contains(&op) && args.len() > 1, args) {
        let own = match sub {
            Expr::Num(k) => format!("{op}{k}"),
            Expr::Var(v) => format!("{op}_{v}"),
            _ => String::new(),
        };
        if x.params.contains_key(&own) {
            let arg = if let [a] = rest { a.clone() } else { Expr::Tuple(rest.to_vec()) };
            return x.val(&Expr::Bin(BinOp::Mul, Box::new(Expr::Var(own)), Box::new(arg)));
        }
    }
    match CALLS.iter().chain(SIGNS).find(|c| c.0 == op) {
        Some((_, f)) => f(x, args),
        None => Err(format!("{op}(…) は、1 行にそれだけを書いてください")),
    }
}

// ---------------------------------------------------------------------------
// 行の入口（equation.rs の compile_row から）
// ---------------------------------------------------------------------------

/// 今の頼みの、行に渡すもの（`lib.rs` の `plot` が、行を読む間だけ置く）
struct Context {
    view: [f64; 6],
    flat: bool,
    coarse: bool,
    draw: bool,
    settings: Settings,
    /// 今までの道の絵に重ねる絵（[`Shaped::Over`]）
    over: Option<Scene>,
}

thread_local! {
    static CONTEXT: RefCell<Option<Context>> = const { RefCell::new(None) };
    /// 画面の欄の、媒介変数の範囲（[`param_range`]）
    static PARAM_BOX: RefCell<Vec<(String, f64, f64)>> = const { RefCell::new(Vec::new()) };
    /// 書き直した文・重ねる行の元の文を、今までの道で読んでいる間（機能に二度見せない）
    static PASSED: Cell<bool> = const { Cell::new(false) };
    /// 今読んでいる行の、= の左の文（[`indexed_by`]）
    static LEFT: RefCell<String> = const { RefCell::new(String::new()) };
    /// [`figure`] の入れ子の深さ
    static DEPTH: Cell<u32> = const { Cell::new(0) };
}

/// [`enter`] の戻り値。捨てると片付ける
pub(crate) struct Entered(());

impl Drop for Entered {
    fn drop(&mut self) {
        CONTEXT.with(|c| *c.borrow_mut() = None);
        PASSED.with(|p| p.set(false));
    }
}

/// 画面の欄の、媒介変数の範囲を覚える（`lib.rs` の `plot`。次に呼ぶまで効く）
pub(crate) fn set_param_box(ranges: &[(String, f64, f64)]) {
    PARAM_BOX.with(|b| *b.borrow_mut() = ranges.to_vec());
}

/// 媒介変数 `name` の範囲: 行に書いた範囲、無ければ画面の欄
pub(super) fn param_range(name: &str) -> Option<(f64, f64)> {
    crate::expand::param_range(name).or_else(|| PARAM_BOX.with(|b| b.borrow().iter().find(|r| r.0 == name).map(|r| (r.1, r.2)))).filter(|(a, b)| a < b && a.is_finite() && b.is_finite())
}

/// 行を読む前に、表示範囲・⚙ の値などを置く
pub(crate) fn enter(view: [f64; 6], flat: bool, coarse: bool, draw: bool, settings: &str) -> Entered {
    choice::forget();
    disc::condition::forget();
    topology::forget();
    CONTEXT.with(|c| *c.borrow_mut() = Some(Context { view, flat, coarse, draw, settings: Settings::parse(settings), over: None }));
    PASSED.with(|p| p.set(false));
    Entered(())
}

/// 今までの道で描いた図の上に重ねる絵（[`Shaped::Over`]。無ければ `None`）
pub(crate) fn take_overlay() -> Option<Scene> {
    CONTEXT.with(|c| c.borrow_mut().as_mut().and_then(|c| c.over.take())).map(|mut s| {
        crate::generic::atoms::dress(&mut s);
        s
    })
}

/// 今の行に重ねる絵が、値の図（高さが値の平面・数直線の点）の代わりをするか（[`Scene::value_only`]）
pub(crate) fn overlay_replaces_value() -> bool {
    CONTEXT.with(|c| c.borrow().as_ref().and_then(|c| c.over.as_ref()).is_some_and(|s| s.value_only))
}

/// 今の行の ⚙ の値（`holes.rs` など、`views/` の外の道が自分の項目を読むとき）
pub fn settings() -> Settings {
    CONTEXT.with(|c| c.borrow().as_ref().map(|c| c.settings.clone())).unwrap_or_default()
}

/// [`row`] の答え
pub(crate) enum Next {
    /// 今までの道へ
    No,
    /// 描けた
    Done(Plot),
    /// この文を今までの道へ（引き受けた行なら、その名前の定義の行にする）
    Pass { text: String, defines: Option<String>, _passed: Passed },
    /// この文の全部を今までの道へ（[`Shaped::Each`]）
    Each { texts: Vec<String>, _passed: Passed },
}

/// 今までの道へ渡している印（捨てると外れる）
pub(crate) struct Passed(bool);

impl Drop for Passed {
    fn drop(&mut self) {
        PASSED.with(|p| p.set(self.0));
    }
}

fn pass(text: String, defines: Option<String>) -> Next {
    Next::Pass { text, defines, _passed: Passed(PASSED.with(|p| p.replace(true))) }
}

/// 今読んでいる行が、番号・引数 `v` で決める定義の行か（`S_(n)=…`・`F(n)=…`。その中の `v` は、行が動かす文字）
pub(crate) fn indexed_by(v: &str) -> bool {
    LEFT.with(|l| l.borrow().contains(&format!("({v})")))
}

/// 行を機能に見せる（**`equation.rs` の `compile_row` だけが呼ぶ、唯一の入口**）
pub(crate) fn row(source: &str, params: &Params, space: &Space) -> Result<Next, String> {
    if PASSED.with(|p| p.get()) {
        return Ok(Next::No);
    }
    let text = source.trim();
    LEFT.with(|l| *l.borrow_mut() = text.split_once('=').map_or(String::new(), |(left, _)| left.into()));
    // ∗ をどう読んだか（積か畳み込みか。文書 25 の D6）の 1 行
    if let Some(note) = signal::star_note(text) {
        crate::expand::add_note(&note);
    }
    let defs = crate::expand::current_defs();
    // 引き受けた行（定義に自分の行が入っていない頼みでは、ここで調べる）
    let own = defs.views.iter().find(|c| c.line.trim() == text).cloned().or_else(|| {
        let known = Known { claims: &defs.views, params, lines: &defs.views.lines() };
        claimed_by(text, &known).filter(|c| !c.names.iter().any(|n| defs.views.get(n).is_some()) && !choice::decided(c, &defs))
    });
    let (view, flat, coarse, draw, settings) = CONTEXT.with(|c| match &*c.borrow() {
        Some(c) => (c.view, c.flat, c.coarse, c.draw, c.settings.clone()),
        None => (crate::expand::view_box(), space.flat_slice, false, false, Settings::default()),
    });
    let undeclared = motion::plain(text, &settings);
    let (source, text) = undeclared.as_deref().map_or((source, text), |t| (t, t));
    let row = Row { source: text, params, space, view, flat, coarse, draw, settings: &settings };
    let named = head(text).filter(|h| h.args.is_some()).and_then(|h| {
        // 利用者が同じ名前の関数・スライダーを持っていれば、いつもそちらが勝つ
        let mine = defs.get(&h.name).is_some() || params.contains_key(&h.name);
        VIEWS.iter().find(|v| v.0 == h.name && !mine)
    });
    let (mut feature, mut shaped) = match named {
        Some((_, feature, f)) => (*feature, f(&row)?),
        None => motion::first(&row),
    };
    if matches!(shaped, Shaped::No) {
        // 集合どうしの等しさ ⦃0⦄=[0,0] は主張の行（`claim/sets.rs`。文書 26 の SN12）
        let equality = crate::claim::is_set_equality(text, params);
        // 集合を取る命令 λ(ℚ)・μ([0,1]∪[2,3]) は、λ 倍の集合・集合だけの行と読まない（文書 28 の 2.6）
        let sized = measure::value_row(text);
        for (name, f) in SHAPES.iter().filter(|s| !(equality && s.0 == "lines" || sized && (matches!(s.0, "numbers" | "quotient" | "lines") || s.0 == "random" && text.starts_with("P_(")))) {
            (feature, shaped) = (*name, f(&row)?);
            if !matches!(shaped, Shaped::No) {
                break;
            }
        }
    }
    // 平面の集合の行の ⚙「支持線」「極集合を並べる」「分ける直線」（文書 30 の DF10）
    (feature, shaped) = convexity::decorate(&row, feature, shaped)?;
    // 劣微分だけの行 ∂f(a)（文書 41 の CG7）: 集合の図に、支える直線・平面を足す
    (feature, shaped) = support::decorate(&row, feature, shaped)?;
    // 2 つの量の点の図の ⚙（周りの分布・マス目・範囲）と、ばらつく曲線の ⚙「分位の帯」（文書 30 の DF2）
    (feature, shaped) = joint::decorate(&row, feature, shaped)?;
    shaped = bands::decorate(&row, feature, shaped);
    // ◇P・□P の定義の行（文書 32 の BA10）に、矢印の図にするボタンを付ける
    (feature, shaped) = modal::decorate(&row, feature, shaped);
    // 時間と周波数の図・自己相関（文書 30 の DF8）: ⚙ で入れた行だけ、どの機能の行にも重ねる
    if time_frequency::wanted(&row) {
        if matches!(shaped, Shaped::No) {
            feature = "timefreq";
        }
        shaped = time_frequency::attach(&row, shaped);
    }
    // 誤差の図と傾き（文書 30 の DF5）: ⚙ で入れた行だけ、どの機能の行にも重ねる
    if convergence::wanted(&row) {
        if matches!(shaped, Shaped::No) {
            feature = "convergence";
        }
        shaped = convergence::attach(&row, shaped);
    }
    // 多変数の極限の、自分で決めた経路（issue 127）: ⚙ に経路を書いた行だけ
    if approach::wanted(&row) {
        if matches!(shaped, Shaped::No) {
            feature = "approach";
        }
        shaped = approach::attach(&row, shaped);
    }
    // べき級数の収束円と部分和（文書 33 の TS4）: ⚙ で入れた行だけ
    if disc::wanted(&row) {
        if matches!(shaped, Shaped::No) {
            feature = "disc";
        }
        shaped = disc::attach(&row, shaped);
    }
    // 2 変数のフーリエ変換・ラドン変換（文書 30 の DF9）: ⚙ で入れた、2 変数の関数・平面の集合の行に重ねる
    if plane_transform::wanted(&row) {
        if matches!(shaped, Shaped::No) {
            feature = "plane_transform";
        }
        shaped = plane_transform::attach(&row, shaped);
    }
    // 教材の図: 上端を動かす積分・両辺を並べる積分定理（⚙ で入れた行だけ）
    for (name, on, draw) in [("upper_end", upper_end::wanted(&row), upper_end::attach as fn(&Row, Shaped) -> Shaped), ("both_sides", both_sides::wanted(&row), both_sides::attach)] {
        if on {
            if !matches!(shaped, Shaped::Scene(_) | Shaped::Over(_)) || name == "both_sides" {
                feature = name;
            }
            shaped = draw(&row, shaped);
        }
    }
    // 多項式の項の矢印・重根をもつ所（⚙ で入れた行だけ）
    for (name, on, draw) in [("term_arrows", term_arrows::wanted(&row), term_arrows::attach as fn(&Row, Shaped) -> Shaped), ("root_shadow", root_shadow::wanted(&row), root_shadow::attach)] {
        if on {
            if !matches!(shaped, Shaped::Scene(_) | Shaped::Over(_)) || name == "root_shadow" {
                feature = name;
            }
            shaped = draw(&row, shaped);
        }
    }
    // 解いた積分方程式の行（核・くり返しの図は ⚙）
    (feature, shaped) = kernel::decorate(&row, feature, shaped)?;
    // 行列と流れの展開（views/expansion.rs）: ⚙ で入れた行だけ、その行の絵に替える
    if expansion::wanted(&row) {
        (feature, shaped) = expansion::attach(&row, feature, shaped)?;
    }
    // 論理式の 4 つの展開を並べる（views/truth_forms.rs）: ⚙ で入れた行だけ、その行の絵に替える
    if truth_forms::wanted(&row) {
        (feature, shaped) = truth_forms::attach(&row, feature, shaped);
    }
    // 有限和の展開を 1 項ずつ見る（views/partial_sums.rs）: ⚙ で入れた行だけ
    if partial_sums::wanted(&row) {
        if matches!(shaped, Shaped::No) {
            feature = "partial_sums";
        }
        shaped = partial_sums::attach(&row, shaped);
    }
    // 複素関数の写し方を見る（views/complex_map.rs）: ⚙ で入れた行だけ、その行の絵に替える
    if complex_map::wanted(&row) {
        (feature, shaped) = complex_map::attach(&row, feature, shaped);
    }
    // 像の 1 点に来る元の点（views/fibres.rs）: ボタンと、⚙ で入れた行の矢印の図
    (feature, shaped) = fibres::attach(&row, feature, shaped);
    // 特異点・判別式・ほどき・絡み目の文と図（views/singular.rs）
    (feature, shaped) = singular::attach(&row, feature, shaped);
    // 複素の零点の集合を、実部と虚部に分けて見る（views/complex_zeros.rs）
    (feature, shaped) = complex_zeros::attach(&row, feature, shaped);
    // 順序と履歴の展開（項ごとに開く図）のボタンと図（views/histories.rs）
    (feature, shaped) = histories::decorate(&row, feature, shaped)?;
    // 複素の時間・随伴族の曲面・経路の変形・複素ベクトルの回転の図（views/motion.rs）: ⚙ で入れた行だけ
    (feature, shaped) = motion::attach(&row, feature, shaped);
    // 今までの道の絵に重ねる絵を置く（書き直した行は、機能の名前だけの絵。画面が ⚙ の項目を選べるように）
    let overlay = |scene: Scene| {
        CONTEXT.with(|c| {
            if let Some(c) = c.borrow_mut().as_mut() {
                c.over = Some(Scene { feature, ..scene });
            }
        });
    };
    // # で始まる名前は、行を定義として読ませないためだけの名前（漸近の主張 `views/landau.rs`）
    let defines = own.as_ref().map(|c| c.name().to_string()).filter(|n| !n.starts_with('#'));
    if !matches!(shaped, Shaped::No) || own.is_some() {
        note_sliders(text, params);
    }
    match shaped {
        Shaped::Scene(scene) => {
            scene.check()?;
            // 名前の無い行（確かめる等式 A=LU）は、定義の行にしない
            if let Some(name) = defines.filter(|n| !n.is_empty()) {
                crate::expand::mark_def_line(&name, (!scene.kind.is_empty()).then(|| scene.kind.clone()));
            }
            Ok(Next::Done(Plot::Scene(Box::new(Scene { feature, ..scene }))))
        }
        Shaped::Over(scene) => {
            scene.check()?;
            overlay(scene);
            Ok(pass(source.to_string(), defines))
        }
        Shaped::Each(texts) => {
            overlay(Scene::default());
            Ok(Next::Each { texts, _passed: Passed(PASSED.with(|p| p.replace(true))) })
        }
        Shaped::Recast(text, scene) => {
            scene.check()?;
            overlay(scene);
            Ok(pass(text, defines))
        }
        Shaped::Rewrite(text) => {
            // ∀n∈{1,2} n∈4ℤ を並べた文などに残った 4ℤ は、今までの道の読める形に
            let text = numbers::opened(&text, params).unwrap_or(text);
            overlay(Scene::default());
            Ok(pass(text, defines))
        }
        // 引き受けたのに誰も描かない行（番号つきの集合の定義など）: 種類の文だけの定義の行
        Shaped::No => match own {
            Some(c) if c.instead.is_none() => {
                crate::expand::mark_def_line(c.name(), Some(c.label.into()));
                Ok(Next::Done(Plot::Scene(Box::new(Scene { feature: c.feature, ..Scene::new(c.label) }))))
            }
            Some(_) => Ok(pass(source.to_string(), defines)),
            None => Ok(Next::No),
        },
    }
}

/// 行の文に出るスライダーを「使った」に数える（値が変わったら計算し直すため）
pub(crate) fn note_sliders(text: &str, params: &Params) {
    let Ok(toks) = crate::parser::tokenize(text) else { return };
    let used: Vec<String> = toks.into_iter().filter_map(|t| if let crate::parser::Tok::Var(v) = t.tok { Some(v) } else { None }).filter(|v| params.contains_key(v)).collect();
    crate::expand::note_params(&used);
}

// ---------------------------------------------------------------------------
// 文字の並びを見る道具（SHAPES・CLAIMS が早く No を返すため）
// ---------------------------------------------------------------------------

/// 行の頭の `名前(`
pub struct Head {
    pub name: String,
    /// 括弧が行の終わりで閉じていれば、引数の文
    pub args: Option<Vec<Arg>>,
}

/// 行が `@名前(…)`・`{名前}(…)` で始まれば、その名前と引数
pub fn head(source: &str) -> Option<Head> {
    let chars: Vec<char> = source.chars().collect();
    let close = match chars.first()? {
        '@' => None,
        '{' => Some('}'),
        _ => return None,
    };
    let mut k = 1;
    while chars.get(k).is_some_and(|c| c.is_ascii_alphanumeric() || *c == '_') {
        k += 1;
    }
    let name: String = chars[1..k].iter().collect();
    if let Some(c) = close {
        if chars.get(k) != Some(&c) {
            return None;
        }
        k += 1;
    }
    while chars.get(k) == Some(&' ') {
        k += 1;
    }
    if name.is_empty() || chars.get(k) != Some(&'(') {
        return None;
    }
    // 行の終わりが、この括弧の閉じる所か
    let end = matching(&chars, k)?;
    let args = chars[end + 1..].iter().all(|c| c.is_whitespace()).then(|| {
        let inner: String = chars[k + 1..end].iter().collect();
        split_args(&inner).map(|v| v.into_iter().map(|a| Arg { at: a.at + k + 1, ..a }).collect::<Vec<_>>())
    });
    Some(Head { name, args: args.flatten() })
}

/// `(` の位置 `open` に合う閉じ括弧の位置
pub(crate) fn matching(chars: &[char], open: usize) -> Option<usize> {
    let mut depth = 0i32;
    for (k, c) in chars.iter().enumerate().skip(open) {
        match c {
            '(' | '[' | '⟦' | '⦃' => depth += 1,
            ')' | ']' | '⟧' | '⦄' => {
                depth -= 1;
                if depth == 0 {
                    return paired(chars[open], *c).then_some(k);
                }
            }
            _ => {}
        }
    }
    None
}

/// 開き括弧と閉じ括弧が組か。丸と角は、半開区間 `(0,1]` で混ざる。`(…⦄` は組でない（「全体を包む丸括弧」と読んで中身 `[1..len - 1]` を取り出すと、
/// `⦄` の途中で切れて落ちる）
pub(crate) fn paired(open: char, close: char) -> bool {
    match open {
        '(' | '[' => matches!(close, ')' | ']'),
        '⟦' => close == '⟧',
        '⦃' => close == '⦄',
        // 括弧でない字から数え始める呼び方は、今までどおり
        _ => true,
    }
}

/// 括弧の外の区切り `,` で分けた文と位置（前後の空白は除く。括弧が合わなければ `None`、空の文なら空の並び）
pub fn split_args(text: &str) -> Option<Vec<Arg>> {
    split_outside(text, ',')
}

/// 括弧の外の文字 `by` で分ける（条件の並び・`∣` の左右など）
pub fn split_outside(text: &str, by: char) -> Option<Vec<Arg>> {
    if text.trim().is_empty() {
        return Some(Vec::new());
    }
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let (mut depth, mut from) = (0i32, 0usize);
    let mut push = |a: usize, b: usize| {
        let lead = chars[a..b].iter().take_while(|c| c.is_whitespace()).count();
        let s: String = chars[a..b].iter().collect();
        out.push(Arg { text: s.trim().into(), at: a + lead });
    };
    for (k, c) in chars.iter().enumerate() {
        match c {
            _ if *c == by && depth == 0 => {
                push(from, k);
                from = k + 1;
            }
            '(' | '[' | '⟦' | '⦃' => depth += 1,
            ')' | ']' | '⟧' | '⦄' => depth -= 1,
            _ => {}
        }
        if depth < 0 {
            return None;
        }
    }
    if depth != 0 {
        return None;
    }
    push(from, chars.len());
    Some(out)
}

/// 計算エンジンの文での名前の書き方: `X` → `X`、`X1` → `X_1`、`alpha` → `{alpha}`、`omega0` → `{omega}_0`、`theta` → `theta`
pub fn written(name: &str) -> String {
    let base = |n: &str| {
        let plain = n.chars().count() == 1 || matches!(n, "theta" | "phi" | "rho" | "sigma" | "tau" | "mu" | "nu" | "psi");
        if plain { n.to_string() } else { format!("{{{n}}}") }
    };
    match crate::expand::split_subscript(name) {
        Some((h, d)) => format!("{}_{d}", base(h)),
        None => base(name),
    }
}

/// [`written`] の逆（名前でなければ、文のまま）: `X_1` → `X1`、`{alpha}` → `alpha`。`X_(k)` は番号を外して `X`
pub fn unwritten(text: &str) -> String {
    let t = text.trim();
    let (base, sub) = match t.split_once('_') {
        Some((b, s)) if !t.starts_with('{') => (b, s),
        _ => match t.split_once("}_") {
            Some((b, s)) => (b, s),
            None => (t, ""),
        },
    };
    let base = base.trim_start_matches('{').trim_end_matches('}');
    if sub.is_empty() || sub.starts_with('(') {
        base.to_string()
    } else {
        format!("{base}{sub}")
    }
}

// ---------------------------------------------------------------------------
// 名前の行の形・数だけの頼み
// ---------------------------------------------------------------------------

/// 名前の行を描いた形（元の座標を 3 つずつ。2D では z = 0）
#[derive(Debug, Clone, Default)]
pub struct Figure {
    /// 線（`NaN` 3 つで切る）
    pub lines: Vec<f64>,
    /// 三角形（頂点 3 つずつ）
    pub fills: Vec<f64>,
    pub points: Vec<P3>,
    /// 行の種類の文
    pub kind: String,
}

/// 名前の行（集合 `S`・曲線 `γ(t)`・面 `S(u, v)`・関数のグラフ・点の並び `P`）を描いた形。写す・測る機能が使う。
/// 座標は元の座標 $(x, y, z)$（画面の軸には [`Row::place`] で移す）。無限に広がる図形・関数のグラフは表示範囲の中だけ
/// （範囲を自分で決めるときは [`figure_in`]）。媒介変数の範囲は、その行の範囲の欄（画面が送ったもの）、無ければ $0 \le t \le 2\pi$
pub fn figure(name: &str, row: &Row) -> Result<Figure, String> {
    figure_in(name, row, &row.view)
}

/// 今の行の ⚙・重ねる絵を置いておいて、ほかの行を 1 つ読む（[`figure_in`] と同じ片付け方。⚙ は空）
pub(crate) fn plainly<T>(f: impl FnOnce() -> T) -> T {
    let saved = CONTEXT.with(|c| c.borrow_mut().as_mut().map(|c| (std::mem::take(&mut c.settings), c.over.take())));
    let passed = PASSED.with(|p| p.replace(false));
    DEPTH.with(|d| d.set(d.get() + 1));
    let out = crate::expand::isolated(f);
    DEPTH.with(|d| d.set(d.get() - 1));
    PASSED.with(|p| p.set(passed));
    CONTEXT.with(|c| {
        if let (Some(c), Some((settings, over))) = (c.borrow_mut().as_mut(), saved) {
            c.settings = settings;
            c.over = over;
        }
    });
    out
}

/// [`figure`] を、範囲 `area`（横・奥・縦の下端・上端）で作る。写した先に合わせて画面を動かしても、もとの図形が欠けないようにするときなど
pub fn figure_in(name: &str, row: &Row, area: &[f64; 6]) -> Result<Figure, String> {
    if DEPTH.with(|d| d.get()) >= 8 {
        return Err(format!("{name} の図形が、自分自身を使っています"));
    }
    let text = written(name);
    let source = match crate::expand::function_sides(name) {
        Some((1, 1)) => format!("y = {text}(x)"),
        Some((1, _)) => format!("{text}(t)"),
        Some((2, 1)) => format!("z = {text}(x, y)"),
        Some((2, _)) => format!("{text}(u, v)"),
        Some((n, _)) => return Err(format!("{name} は引数が {n} 個の関数なので、図形として使えません")),
        None if crate::expand::is_set_name(name) || crate::expand::current_defs().get(name).is_some() || row.claim(name).is_some() => text,
        None => return Err(format!("図形 {name} がありません（{name} = … の行を足してください）")),
    };
    // 引数の無い定義は、曲線・点・集合の行として描く。使ったと数える
    crate::expand::note_used(name);
    let own = row.settings.of(name);
    // 端が別の媒介変数の範囲の行（画面の spanRows.ts）は、長方形の範囲の欄では渡せない
    if own.text("range.bent").is_some() {
        return Err(format!("{name} の範囲の行は、端がほかの媒介変数なので（0 ≤ v ≤ u など）、図形として使う命令ではまだ使えません。端を数にしてください"));
    }
    let range = |v: &str| {
        own.text(&format!("range.{v}"))
            .and_then(split_args)
            .and_then(|ends| match ends.as_slice() {
                [a, b] => Some((row.number(&a.text, "範囲").ok()?, row.number(&b.text, "範囲").ok()?)),
                _ => None,
            })
            .filter(|(a, b)| a < b)
    };
    let ranges = ["t", "u", "v"].map(|v| range(v).unwrap_or((0.0, std::f64::consts::TAU)));
    figure_source(&source, row, area, &own, &ranges)
}

/// 式の文で書いた集合（`D`・`∂(D)`・`⦃(x,y)∣…⦄`）の図形を、範囲 `area` で作る
pub(crate) fn figure_text(source: &str, row: &Row, area: &[f64; 6]) -> Result<Figure, String> {
    figure_source(source, row, area, &Settings::default(), &[(0.0, std::f64::consts::TAU); 3])
}

fn figure_source(source: &str, row: &Row, area: &[f64; 6], own: &Settings, ranges: &[(f64, f64); 3]) -> Result<Figure, String> {
    // 名前の行の中では、機能をもう一度見る（写したものをさらに写せる）。⚙ の値はその行のもの
    let saved = CONTEXT.with(|c| {
        let mut c = c.borrow_mut();
        c.as_mut().map(|c| (std::mem::replace(&mut c.settings, own.clone()), c.over.take()))
    });
    let passed = PASSED.with(|p| p.replace(false));
    DEPTH.with(|d| d.set(d.get() + 1));
    let out = crate::expand::isolated(|| crate::figure_of(source, row, area, ranges));
    DEPTH.with(|d| d.set(d.get() - 1));
    PASSED.with(|p| p.set(passed));
    CONTEXT.with(|c| {
        if let (Some(c), Some((settings, over))) = (c.borrow_mut().as_mut(), saved) {
            c.settings = settings;
            c.over = over;
        }
    });
    out
}

/// 行を 1 つ読んだ結果（[`look`]）
pub struct Look {
    /// 機能が描いた行なら [`Plot::Scene`]
    pub plot: Plot,
    /// 今までの道の絵に重ねる絵（[`Shaped::Over`]）
    pub over: Option<Scene>,
    /// 種類の文（注記つき）
    pub kind: String,
    /// 定義の行なら、その名前
    pub def: Option<String>,
    /// 使った定義とスライダーの名前（ここに無いと、その値が変わっても計算し直されない）
    pub used: Vec<String>,
    pub used_params: Vec<String>,
}

/// 行を 1 つ読む（**テスト用**。`core/tests/common/view.rs` の `Sheet` から使う。画面は `lib.rs` の `plot` を通る）。
/// 定義は先に [`crate::expand::install`] で入れておく
pub fn look(source: &str, params: &Params, space: &Space, view: [f64; 6], flat: bool, settings: &str) -> Result<Look, String> {
    let params = &*crate::unrelated_rows::seen(source, params);
    crate::equation::set_flat_view(flat);
    crate::equation::reset_row_marks();
    crate::expand::set_view_x(view[0], view[1]);
    crate::expand::set_view_box(view);
    let _entered = enter(view, flat, false, true, settings);
    let plot = crate::equation::compile_with(source, params, space)?;
    let plot = set_size::name(source, plot, params, space);
    let mut kind = crate::expand::kind_label().or_else(crate::expand::def_line_label).unwrap_or_else(|| crate::generic::atoms::text(plot.kind_label()));
    for n in crate::expand::notes() {
        kind.push_str(&format!("（{n}）"));
    }
    let mut used_params = plot.used_params();
    used_params.extend(crate::expand::used_params());
    used_params.sort_unstable();
    used_params.dedup();
    Ok(Look { plot, over: take_overlay(), kind, def: crate::expand::def_line(), used: crate::expand::used(), used_params })
}

/// 数だけの頼みの答え
#[derive(Debug, Clone, Default)]
pub struct Answer {
    /// 見出し（JSON の 1 つ）
    pub head: String,
    pub data: Vec<f32>,
}

/// 数だけの頼み（[`ASKS`]）に答える。`source` は行の文
pub(crate) fn ask(what: &str, args: &str, source: &str, params: &Params, space: &Space) -> Result<Answer, String> {
    let Some((_, f)) = ASKS.iter().find(|a| a.0 == what) else { return Err(format!("内部エラー: 頼み {what} がありません")) };
    // 数だけの頼みでは、時間と周波数の図（文書 30 の DF8）は作らない
    CONTEXT.with(|c| {
        if let Some(c) = c.borrow_mut().as_mut() {
            c.settings.own.retain(|(k, _)| !k.starts_with("tf"));
        }
    });
    let settings = settings();
    f(&Row { source: source.trim(), params, space, view: crate::expand::view_box(), flat: true, coarse: false, draw: true, settings: &settings }, args)
}

/// `∼` の右の分布の、代表の名前と引数の文（母数が文字でも）
pub(crate) fn random_law(right: &str) -> Option<(&'static str, Vec<String>)> {
    let right = right.trim();
    // B(n,p) は二項分布
    let right = right.strip_prefix("B(").map_or_else(|| right.to_string(), |r| format!("{{Bin}}({r}"));
    random::laws::read(&right).map(|(k, a)| (random::laws::name(k), a))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heads_and_arguments() {
        let h = head("{orbit}(G, (4, 1), 20)").unwrap();
        assert_eq!(h.name, "orbit");
        let args = h.args.unwrap();
        assert_eq!(args.iter().map(|a| a.text.as_str()).collect::<Vec<_>>(), ["G", "(4, 1)", "20"]);
        assert_eq!(args.iter().map(|a| a.at).collect::<Vec<_>>(), [8, 11, 19]);
        assert_eq!(head("@table(c,3,3)").unwrap().name, "table");
        // 後ろに続きがあれば、行の全体の命令ではない
        assert!(head("{fit}(P)+1").unwrap().args.is_none());
        assert!(head("f(x)=x").is_none());
        assert!(head("{alpha}=1").is_none());
        assert_eq!(head("@viewprobe()").unwrap().args.unwrap(), []);
    }

    #[test]
    fn names_are_written_and_read_back() {
        for (name, text) in [("X", "X"), ("X1", "X_1"), ("alpha", "{alpha}"), ("omega0", "{omega}_0"), ("theta", "theta"), ("cal_A", "{cal_A}")] {
            assert_eq!(written(name), text);
            assert_eq!(unwritten(text), name);
        }
        assert_eq!(unwritten("X_(k)"), "X");
        assert_eq!(unwritten("{varepsilon}_(n)"), "varepsilon");
    }

    #[test]
    fn settings_are_read() {
        let s = Settings::parse("n=100\nshow=true\nkind=上側\n@X seed=7\n@X n=5");
        assert_eq!(s.number("n", 1.0), 100.0);
        assert_eq!(s.number("m", 1.5), 1.5);
        assert!(s.on("show", false) && s.on("other", true));
        assert_eq!(s.text("kind"), Some("上側"));
        assert_eq!(s.of("X").number("seed", 0.0), 7.0);
        assert_eq!(s.of("Y"), Settings::default());
    }

    #[test]
    fn names_are_not_repeated() {
        let views: Vec<&str> = VIEWS.iter().map(|v| v.0).collect();
        let calls: Vec<&str> = CALLS.iter().map(|c| c.0).collect();
        for list in [&views, &calls] {
            let mut once = list.clone();
            once.sort_unstable();
            once.dedup();
            assert_eq!(once.len(), list.len());
        }
        for name in views.into_iter().chain(calls).filter(|n| !SHARED.contains(n)) {
            assert!(has(name), "{name}");
        }
        assert!(!has("orbit") && !has("ab"));
    }
}
