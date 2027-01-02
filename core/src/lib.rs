//! グラフソフトの計算エンジン。
//!
//! - `parser`    : 数式の文字列 → 構文木
//! - `eval`      : 構文木 → 命令列、多数の点でまとめて計算（複素数）
//! - `interval`  : 区間演算（箱の上で式の値が入る範囲。曲面の無い所を飛ばすのに使う）
//! - `functions` : 組み込み関数の一覧
//! - `special`   : 特殊関数の実装
//! - `expand`    : 数学の記法（関数の定義・Σ・微分・行列など）を今までの式に直す（展開の段）
//! - `equation`  : 式の種類（陽関数・陰関数）の判定
//! - `mesh`      : 曲面のメッシュ生成
//!
//! このファイルは、JavaScript から呼び出す関数（WASM の入口）だけを置く。

pub mod adaptive;
/// 計算が途中で止まったかの印（画面の計算担当が見る）
pub mod alive;
/// 行の入れ子の深さ（スタックの守り）
pub mod definition_order;
mod depth;
pub mod affine;
pub(crate) mod algebra;
pub(crate) mod any_tensor;
mod angle_products;
pub(crate) mod antiderivatives;
pub(crate) mod structure;
pub(crate) mod rings;
mod row_hints;
pub mod unfinished;
pub mod missing_rows;
pub mod apollonius;
pub mod apparent;
pub mod aspect;
mod areas;
mod arith;
mod axioms;
mod basis;
pub mod basin;
pub(crate) mod belongs;
pub mod bound;
pub mod boundary;
pub mod branch;
pub mod claim;
/// ほかの段が決められなかった行だけに掛ける証明の段
mod late;
/// 初めて見る式の書き方を読む段
mod first_sight;
mod second_reading;
/// 書き直して読み直す段
mod rephrased;
/// いつもの道の真偽を、条件・文字の種類と照らす段
mod unchecked;
/// 複素解析の、行どうしで決まる書き方（級数の係数・調和共役・リーマン球面・℘）
mod complex_given;
mod complex_rows;
pub mod coords;
pub mod convergence;
mod complex_shadow;
pub mod accurate;
pub mod critical;
pub(crate) mod extrema;
pub(crate) mod expansion;
pub mod curvature;
pub mod geodesic;
pub mod hyperbolic;
pub(crate) mod derivatives;
/// 段どうしの食い違いと、段ごとの時間を調べる道具（開発用。`core/examples/step_conflicts.rs`・`step_times.rs`）
pub mod step_answers {
    pub use crate::derivatives::{timed, watch, without, StepAnswer, StepTime};
}
pub mod diff;
pub mod equation;
pub mod eval;
pub mod exact;
mod exact_zero;
mod piecewise;
pub mod expand;
mod exterior;
pub(crate) mod family;
pub mod field;
mod forms;
pub mod flowmap;
pub mod fractal;
pub mod fractal3d;
pub mod boxdim;
pub mod integrate;
pub mod logic;
pub mod lsystem;
pub mod ifs;
pub mod functions;
pub mod generic;
mod groups;
/// テンソルの階数と分解（CP 階数・展開・超行列式・HOSVD・TT）
#[path = "tensors/ranks/mod.rs"]
mod tensor_ranks;
/// 教科書の定義の書き方（終わりの無い列挙・商の構成など。文書 34 の NS6・NS7）
mod textbook;
pub mod tensors;
pub mod gpu2d;
pub mod interval;
mod judge;
pub mod linalg;
pub mod line_set;
pub mod linear_kind;
pub mod linear_map;
pub mod log_axes;
pub mod quadratic_form;
pub mod relation;
/// 有限集合の関係の図（文書 13 の FN1）
pub mod diagram;
mod matrix_letters;
pub mod mesh;
pub mod nd_fiber;
mod missing;
pub mod nest;
mod declare;
mod declaration_rows;
mod high_rows;
mod numbered;
pub mod origin;
pub mod ode;
mod ode_edges;
pub mod bvp;
pub mod pixel;
pub mod poi;
pub mod groebner;
pub mod quad;
mod quad_tail;
pub mod breakpoints;
pub mod jets;
pub mod selfsimilar;
pub mod series;
mod cut_curve;
mod hidden_cuts;
mod holes;
mod homotopy;
mod limit;
mod limits_state;
pub mod solve;
mod region;
mod region_polar;
pub mod implicit;
pub mod level_curve;
mod implicit_maps;
mod cardinals;
mod ordinals;
mod padic;
pub mod parser;
mod periods;
pub mod ellipsis;
pub mod proxy;
pub mod special;
pub mod system;
mod set_image;
mod set_limit;
mod set_power;
mod set_writings;
pub mod timing;
pub mod topology;
pub mod tube;
pub mod weierstrass;
pub mod complex_sheet;
pub mod conformal;
pub mod fourier;
pub mod section;
mod modular;
pub mod slice_area;
mod integer_bounds;
mod integer_ranges;
mod step_equations;
pub mod surface;
pub mod lic;
pub mod ftle;
pub mod raster;
pub mod multiplicity;
pub mod value;
pub(crate) mod value_logic;
pub mod pointwise;
pub mod polytope;
mod near;
pub mod needed_rows;
pub mod product;
mod products;
mod property_words;
pub mod primes;
pub mod directional;
mod discrete;
pub mod locus;
mod log_eval;
mod case_check;
mod consistent;
pub mod contour;
pub mod clip_cap;
pub mod clip_region;
mod clip_volume;
pub mod residue;
pub mod eliminate;
pub mod pick;
mod plain_numbers;
mod large_angles;
mod layer_scan;
pub mod multilimit;
/// 量が近づく極限（文書 28 の 2.4）
pub mod netlimit;
pub mod vectorlimit;
pub mod preimage;
pub mod multiradial;
mod sampled;
mod section_exact;
mod section_point;
mod shadow;
/// 範囲で重ねる・∃・∀ の、動かす文字についての最小・最大の式
pub(crate) mod space;
mod sweep;
mod sweep_poles;
mod sweep_steps;
mod phase_cells;
mod flat_shadow;
/// 漸化式の番号を進めて、番号ごとの条件の全部・どれかを調べる命令
mod many_definitions;
mod one_line_rules;
mod vector_ode;
mod vector_parts;
pub mod many_axes;
mod operations;
mod own_constants;
mod own_parameter;
mod own_letters;
mod orbit;
mod recurrence_rule;
/// 高い精度の数（文書 3 の K1。深い拡大の中心）
pub mod bigfloat;
mod oscillation;
mod separable;
mod crease_regions;
mod injective;
mod saturated;
mod specks;
mod touching;
mod varieties;
mod unit_roots;
mod unresolved;
mod perfect_square;
mod permutation;
pub mod perturb;
/// 分野ごとの見方ができる機能（文書 25）: 絵の共通の形と、機能の表（足し方は `views/mod.rs` の頭）
pub mod scene;
pub mod views;

use fieldnum::trees::CollectTree as _;
use wasm_bindgen::prelude::*;

/// JavaScript に返すメッシュ
#[wasm_bindgen]
pub struct MeshResult {
    inner: mesh::Mesh,
    /// 複素数の媒介変数との対応（[`MeshResult::source_values`]）
    source: Option<Box<declare::source::Source>>,
    /// f32 の座標の配列（頂点・線・点）が引いた基準点（画面の横・奥・縦。文書 3 の K0・[`origin`]）。ふつうの表示範囲では 0
    origin: [f64; 3],
    kind: String,
    /// 陽関数の値がどこでも定義されないときの理由の文（a = 0 の y = 1/a。#263）。画面は「値が実数になりません」の代わりに出す。無ければ空
    undefined_note: String,
    /// 「…」の略記の読み方の文（LaTeX。文書 19 の EL1。[`ellipsis::take_readings`]）。無ければ空
    ellipsis_reading: String,
    /// 時間で区切って途中で返した仕事の知らせ（「k ≤ 3.2×10⁹ まで」。`docs/plan-bugfix.md` の 2.3）。空なら全部終わった
    unfinished: String,
    /// 小さすぎて見えない・表示範囲から遠い図形の、文と寄る先 [x, y, z, 半分の幅]（[`near`]）
    near: Option<Box<(String, [f64; 4])>>,
    params: Vec<String>,
    curve: bool,
    /// 射影する前の形が曲線か（2D の切り口では、曲面も射影した後で線になるので `curve` は true になる。
    /// 射影し直すときは、元の種類で切り口の線にするか決める）
    shape_curve: bool,
    used_params: Vec<String>,
    /// パラメータの定義なら (名前, 値)
    param: Option<(String, num_complex::Complex64)>,
    /// 媒介変数表示なら、回転・射影する前の n 次元の点（回転だけ変わったときに使い回す）
    shape: Option<mesh::NdShape>,
    /// 回転した陽関数なら、式が使っている名前（回転が条件を満たすか確かめるため）
    explicit_used: Option<Vec<String>>,
    /// 回す前の形で作った陰関数（回転だけ変わったときに使い回す）と、式が使っている名前
    local: Option<(mesh::LocalMesh, Vec<String>)>,
    /// 回す前の形を作れる陰関数か（[`plot`] の `flags` のビット 3 で作れる）
    local_available: bool,
    /// 頂点に掛ける 1 次式 q = M p + t（[M の 1 行目, t₀, 2 行目, t₁, 3 行目, t₂] の 12 個）。
    /// 回す前の形のメッシュを返したときだけ（[`Shape::local_mesh`]・[`Shape::transform`]）。描画側で 3D オブジェクトに掛ける
    transform: Option<[f64; 12]>,
    /// 陰関数・範囲で重ねた立体なら、その中身（切り口のふたを作るため。リストなら複数）
    field: Option<(Vec<mesh::Field>, mesh::Domain)>,
    /// 媒介変数表示の立体（閉じた面）なら true。切り口のふたは描画側で作る
    solid: bool,
    /// 2D 表示で作ったもの（射影し直すときも平らにする）
    flat: bool,
    /// 2D 表示の切り口（射影し直すときも、平面との交わりの線にする）
    flat_slice: bool,
    /// 2D の切り口で、形が切り口の位置（縦の座標）による（媒介変数表示の曲面・縦の座標を使う式は真。曲線・点・ベクトル場は偽。文書 10 の SL1）。
    /// 偽なら、位置を変えても頼み直さなくてよい
    uses_vertical: bool,
    /// 2D 表示の不等式の領域の境目の線（実線・点線。線分ごとに 2 点と NaN、または点の列）。ふつうは空
    outline: (Vec<f32>, Vec<f32>),
    /// 実線の点ごとの値（ベクトル場の流線の大きさ）。ふつうは空
    outline_values: Vec<f32>,
    /// 行列の列ベクトルや固有ベクトル。実線は矢印の軸。
    vector_arrows: bool,
    /// ベクトル場なら true（描画側で鮮やかな色の対応表を使う）
    vivid: bool,
    /// 曲率で色分けしたなら true（描画側で 0 を中心にした発散型の色の対応表を使う。計画 N2）
    diverging: bool,
    /// 曲率の色分け（`flags` のビット 6・7）を使える図形か（画面の ⚙ に選ぶ欄を出す）。測地線（計画 N3）も同じ図形で使える
    curvature_available: bool,
    /// 測地線の線（点の列。線の切れ目は NaN。面の両側に少し浮かせた 2 本ずつ）。描画側は式の色を暗くした色で描く
    geodesic: Vec<f32>,
    /// 測地線の始点の欄の名前（`u,v`・`x,y`・`x,y,z`。使えない図形なら空）
    geodesic_vars: String,
    /// 表示していない座標の値で色を付けるなら、その値の範囲（[`hidden_style`]）。値は頂点ごとの complex の 1 つ目
    value_range: Option<(f64, f64)>,
    /// 値の塗り（文書 10 の SL3）: 3 変数の関数・2D の断面の値の塗り（`w = f` の値・陰関数の F の値・3 重積分の図）。
    /// 色の範囲は設定の箱の全体で決めた `value_range`（断面の位置・画面の範囲によらない）。2D の格子用の座標の 3 つ目も値（等値線）
    value_paint: bool,
    /// 3 変数の関数の伝達関数（文書 22 の RC9・D9）: `value_range` を決めた格子の定義される値の 99 % 以上が正なら 1、負なら −1、ほかは 0。
    /// 画面は 0 でなければ、不透明度の形の既定を「|値| が大きいほど濃い」にする
    value_sign: i8,
    /// 断面の積分 A(c)（文書 10 の SL6。[`slice_area_spec`] を呼んだ plot だけ）: [範囲の下, 上, 合計, 近似か, 点の数, c…, A…]
    slice_area: Vec<f64>,
    /// 伝達関数で描くなら、格子（1 辺 n 点。x が最も速く変わる順）での値と n（[`hidden_style`]）。
    /// value_range が無ければ、不等式の領域の霧（値は G = max G_i。G ≤ 0 が中身）
    volume: Option<(Vec<f32>, usize)>,
    /// 値のある所の境目までの距離（[`edge_distance`]。どこでも値があれば空）
    volume_edge: Vec<f32>,
    /// 格子の箱 [x の下・上, y, z]（表示範囲と違うときだけ。[`field_grid`]）
    volume_box: Vec<f64>,
    /// 2D の値の塗りのためた格子（文書 10 の SL5。[`slice_volume`] を呼んだ plot だけ）
    slice_volume: Option<SliceVolume>,
    /// 座標系（[`coord_system`]）。回転だけ変わったときの射影し直し（[`Shape::project`]）でも同じ写像をかける
    coord: Option<coords::CoordMap>,
    /// 座標系があるとき、`outline` の 2 本の線を移した先
    outline_target: (Vec<f32>, Vec<f32>),
    /// 添えの線・点（面・領域・曲線と一緒に描く、次元の低い部分。#120 #121 #175）。線分ごとに 2 点と NaN、点は同じ点 2 つと NaN。
    /// GPU で画素ごとに描くときも、メッシュで重ねて描く
    extra: Vec<f32>,
    extra_target: Vec<f32>,
    /// 展開で使った定義の名前と、この行が定義の行ならその名前（[`definitions`]）
    defs: (Vec<String>, Option<String>),
    /// 2D 表示の曲線・不等式の領域を、画素ごとに描くための GLSL（計画 12 章の G4。GPU に移せない式・座標系を使う式では None）
    gpu2d: Option<gpu2d::Scene2d>,
    /// 3D の陰関数を光線で描くためのもの（計画 12 章の G5・G7）。GPU に移せない式では None
    gpu3d: Option<Gpu3d>,
    /// 画素ごとの値の画像（文書 4 の B0。吸引域・FTLE・LIC。[`flow_style`] で頼んだときだけ）
    /// 同値類の行（文書 13 の QT0。[`relation::class::ClassInfo::flatten`]）。無ければ空
    class_info: Vec<f64>,
    raster: Option<raster::Raster>,
    /// 2D 表示の脱出時間の図（文書 3 の F2。`@escape` の行だけ）
    fractal: Option<Box<FractalOut>>,
    /// 3D のフラクタル（文書 3 の I3。[`fractal3d::Shape3::info`]）。無ければ空
    fractal3d: Vec<f64>,
    /// 2D 表示の敷き詰めの図（文書 3 の Y1。`@tiling` の行だけ）
    tiling: Option<Box<hyperbolic::TilingScene>>,
    /// 線形写像の行（文書 14 の LX1）の鍵・部品・文。ほかの行では None
    linear: Option<Box<LinearOut>>,
    /// 2 次形式の行（文書 14 の LX10）の主軸の部品（[`linear_map::pack_parts`] の形: 部品ごとの 5 個と点）。ほかの行では空
    quadratic_axes: (Vec<u32>, Vec<f32>),
    /// 定数の式の値（文書 2 の V0。[`value::flatten`] の並び）。座標を使う式では空
    values: Vec<f64>,
    /// 点での方向微分の確かめ（文書 2 の W1）。点での方向微分を使わない式では None
    ddir: Option<directional::DirReport>,
    /// 複素積分の図と留数定理の表（文書 6 の Z4）。値の出た複素積分を使わない式では None
    contour: Option<contour::Report>,
    /// 位相（文書 1 の U0。[`topology::Topology::flatten`] の並び）。ビット 13 が無い・測れない図形では空
    topology: Vec<f64>,
    /// 位相を測れる図形か（画面の ⚙ に「位相を調べる」を出す）
    topology_available: bool,
    /// 次元（文書 3 の I4。ボックス計数・相似次元）
    dimension: Dimension,
    /// 2D 表示で結び目の図にできる行か（文書 1 の U4。画面の ⚙ に「結び目の図」を出す）
    knot_available: bool,
    /// 結び目の図の切れ目の長さ（[`knot_diagram`]。0 なら切らない）。射影し直す形（[`Shape`]）に渡す
    knot_gap: f64,
    /// 結び目の図で切る前の、射影した曲線の点（表示の座標で 3 つずつ・NaN で切れ目・縦の座標は高さのまま）。
    /// 行をまたぐ交わりを画面側でまとめて切る（#369。[`knot_cut_rows`]）。切っていなければ空
    knot_lines: Vec<f32>,
    /// リーマン面にできる行か（文書 1 の R2。複素数の色分けの、多価の陽関数。画面の ⚙ に「全部の枝をつなげて描く」を出す）。
    /// 0: できない、1: できる、2: できて、$\log$ のように枚数を打ち切る関数（⚙ に枚数の欄を出す）
    riemann_available: u8,
    /// リーマン面で描いたなら [`MeshResult::riemann_info`] の並び。描いていなければ空
    riemann: Vec<f64>,
    /// GPU の描き方を使えない理由（画面の ⚙ に出す）。使えるなら空
    gpu_reason: String,
    /// 常微分方程式なら、状態の成分の名前（`x`・`y'`。初期値の欄の見出し）
    ode_states: Vec<String>,
    /// 常微分方程式なら、独立変数の名前と、解いた初期時刻（#131。初期時刻の欄の見出し・前の保存データの読み込み）
    ode_var: String,
    ode_t0: f64,
    /// 除外点と有限の極限の位置（点ごとに 3 つ）。描画側で白丸を描く。
    holes: Vec<f32>,
    holes_target: Vec<f32>,
    /// 塗った丸の印（写像の行の等角でない点。文書 4 の C1）と、その移した先（点ごとに 3 つ）
    marks: Vec<f32>,
    marks_target: Vec<f32>,
    /// `marks` の初めの何個が、跳びの端の ●（文書 25 の FV20）か。描画側は行の色で塗る（ほかの印は文字の色）
    jump_marks: u32,
    /// 回転前の白丸。再射影時に図形と一緒に動かす。
    source_holes: Vec<f64>,
    source_dashed: Vec<f64>,
    /// 極限の行の数値結果と、近づく点での定義値を示す点の座標
    limit: Option<LimitMesh>,
    /// 集合の境界の数（文書 11 の BD2。2D の領域の線を所属の式で作ったとき。[開閉, 境界の長さ, V に入る分, 薄い部分, 切れ目, 白丸, 黒丸, 端で切れたか]）。無ければ空
    set_info: Vec<f64>,
    /// 軌跡の行の今の点・作図の線（文書 6 の L2）。軌跡の行でなければ空
    locus: LocusMesh,
    /// 外部の塗り（文書 11 の PT0。[`boundary_style`] の `paint` のときだけ）: 領域の外（表示範囲の中）の三角形を 3 頂点ずつ並べたもの
    set_outside: Vec<f32>,
    /// 点を調べた結果（文書 11 の PT1。[`MeshResult::set_probe`]）
    set_probe: Vec<f64>,
    /// 球と集合の重なり B(p, ε) ∩ V の三角形（PT1。2D だけ）
    set_probe_fill: Vec<f32>,
    /// 「点を調べる」を使える行か（2D・3D の不等式の領域）
    probe_available: bool,
    /// 連結成分の数（文書 11 の PT2。[`MeshResult::set_components`]）
    set_components: Vec<f64>,
    /// 像集合の重なりの回数（文書 13 の MP0。[`MeshResult::multiplicity`]）
    multiplicity: Vec<f64>,
    /// 重なりの回数を数えられる行か（[`MeshResult::multiplicity_available`]）
    multiplicity_available: bool,
    /// 逆関数の枝（文書 13 の MP1。[`branch_style`]）。無ければ既定（空・使えない）
    inverse_branches: Box<InverseBranches>,
    /// 関係の判定（文書 13 の RL7。[`relation_style`]）。無ければ既定（空・関係の行でない）
    relation: Box<relation::judge::screen::Shown>,
    /// 「連結成分を数える」を使える行か（2D の不等式の領域で、曲線・境界だけの行でないもの）
    components_available: bool,
    /// 点ごとの極限（文書 2 の X7）の、最初の格子の点の数と描かない点の数。点ごとの極限を使わない式では None
    pointwise: Option<pointwise::Counts>,
    /// 座標を含む ∞ の Σ・Π の行（文書 19 の D28。⚙ に段 m を出し、m 項の部分和・部分積を描ける。[`MeshResult::stage_series`]）
    stage_series: bool,
    /// 集積点・孤立点と、曲線の閉包（文書 11 の PT3。[`MeshResult::set_accumulation`]）
    set_accumulation: Vec<f64>,
    /// 多変数の極限だけの行（文書 2 の X0）の結果と、経路の線。ほかの行では None
    multi: Option<MultiMesh>,
    /// 中身がベクトルの極限だけの行（文書 2 の X6）の結果。ほかの行では None
    vector: Option<vectorlimit::VectorLimit>,
    /// ベクトルの極限の曲線・→ の左が式の極限の元の関数（点線。[`MeshResult::take_limit_source`]）
    vector_source: Vec<f32>,
    /// → の左が式の極限だけの行（文書 2 の X5）の結果: [`preimage::PreimageLimit::flatten`]、変数の名前、[`preimage::PreimageLimit::texts`]。
    /// ほかの行では None
    preimage: Option<(Vec<f64>, String, String)>,
    /// 外側の境界（文書 16）で、射影のときに説明に足した文（三角形の数など）。[`Shape::project`] が、射影し直した文に置き換える
    apparent_note: String,
    /// 分野ごとの見方の機能の絵（文書 25。[`scene::Scene::pack`]）。機能の行・機能が絵を重ねた行でなければ None
    scene: Option<scene::Packed>,
}

/// 軌跡の行（文書 6 の L2）の、曲線のほかに描くもの。座標は表示中の 3 つの座標（2D は縦 0）
#[derive(Default, Clone)]
struct LocusMesh {
    /// 今の点 [x, y, z, 媒介変数の値]。媒介変数と同じ名前のスライダーが無ければ空
    now: Vec<f64>,
    /// 作図の点（3 つずつ。`names` の順）と名前
    named: Vec<f32>,
    names: Vec<String>,
    /// 作図の線分（`named` の番号の組）と、その端の座標（線分ごとに 6 個）
    segments: Vec<u32>,
    construction: Vec<f32>,
    /// 曲線の頂点ごとの媒介変数の値（頂点と同じ順。線の切れ目は NaN。N4 のドラッグで使う）
    ts: Vec<f32>,
    /// 軌跡の方程式（L4。[`FLAG_LOCUS_EQUATION`] を付けたときだけ）
    equation: LocusEquation,
    /// 除く所の点線（L5。表示中の座標の点の列。NaN で切る）
    excluded_lines: Vec<f32>,
}

/// 軌跡の方程式（文書 6 の L4）の答え
#[derive(Default, Clone)]
struct LocusEquation {
    /// 0: 頼まれていない、1: 求めた、2: 求められない（`note` に理由）、3: 動かしている間で、まだ求めていない
    state: u32,
    /// LaTeX（「… = 0」の式と、あれば読みやすい形。改行で区切る）
    latex: String,
    /// 計算エンジンの文字列（多項式。連立は改行で区切る）
    text: String,
    note: String,
    /// 除く所（L5）の文章（`$…$` の中は LaTeX。除く所が無ければ空）
    excluded_text: String,
    /// 除く所（L5）を調べられなかった理由（調べられたら空）
    excluded_note: String,
    /// 動かしている間で、除く所をまだ調べていない（方程式は覚えていたが、この範囲の除く所は覚えていない）
    excluded_pending: bool,
    /// 除く所（L5）の点（座標 x, y）: [種類, 点の数 n, x₀, y₀, …] を続けて。種類 0: 孤立した点、1: 部分（点線の点の列）、2: 白抜きの丸
    excluded: Vec<f64>,
}

impl From<Result<eliminate::Equation, String>> for LocusEquation {
    fn from(r: Result<eliminate::Equation, String>) -> Self {
        match r {
            Ok(e) => LocusEquation {
                state: 1,
                latex: std::iter::once(e.latex).chain(e.alt).collect::<Vec<_>>().join("\n"),
                text: e.text,
                ..Default::default()
            },
            Err(note) => LocusEquation { state: 2, note, ..Default::default() },
        }
    }
}

/// 多変数の極限の行の結果と、図に描く経路の線（[`multilimit::MultiLimit::path_lines`]）
struct MultiMesh {
    report: multilimit::MultiReport,
    paths: Vec<f32>,
    values: Vec<f32>,
}

struct LimitMesh {
    report: limit::Report,
    source: Vec<f32>,
    source_target: Vec<f32>,
    point: Vec<f32>,
    point_target: Vec<f32>,
}

/// 3D の陰関数を光線で描くための GLSL と、uniform の値
#[derive(Clone)]
struct Gpu3d {
    /// gR・gRd・gRi と下請けの関数。スライダーのパラメータは uniform の配列 uParam
    glsl: String,
    /// uParam の順のパラメータの名前と、今の値
    params: Vec<String>,
    values: Vec<f64>,
    /// 表示中の座標 q から F の座標（元の座標 x, y, z, w, …）P への 1 次式 P = A q + b（座標ごとに [A_k0, A_k1, A_k2, b_k]）
    affine: Vec<f64>,
    /// 表示中の 3 つの座標の番号（回転だけが変わった結果の 1 次式 q = M p + t で、その行を書き換えるため）
    axes: [usize; 3],
    /// 表示していない座標の速い道（[`MeshResult::gpu3d_hidden`]。[`equation::Space::gpu_hidden`]）
    hidden: Vec<f64>,
}

/// 2D の値の塗りのためた格子（文書 10 の SL5。道 3）。設定の箱（[`home_box`]）を各軸 n 点に分けた格子の、z0 ≤ z < z1 の層の値
struct SliceVolume {
    data: Vec<f32>,
    n: usize,
    /// 1: 値だけ、2: 値と領域の G（3 重積分の図など。G ≤ 0 の所だけ塗る）
    channels: usize,
    z0: usize,
    z1: usize,
}

impl MeshResult {
    /// 何も無い結果（注目する点だけの頼み。文書 15 の PI2）
    fn blank(flat: bool) -> MeshResult {
        MeshResult {
            source: None,
            locus: LocusMesh::default(),
            unfinished: String::new(),
            near: None,
            inner: mesh::Mesh::default(),
            origin: origin::origin(),
            kind: String::new(),
            undefined_note: String::new(),
            ellipsis_reading: String::new(),
            params: Vec::new(),
            curve: false,
            shape_curve: false,
            used_params: Vec::new(),
            param: None,
            local_available: false,
            shape: None,
            explicit_used: None,
            local: None,
            transform: None,
            field: None,
            solid: false,
            flat,
            flat_slice: false,
            uses_vertical: last_uses_vertical(),
            set_info: Vec::new(),
            set_outside: Vec::new(),
            set_probe: Vec::new(),
            set_probe_fill: Vec::new(),
            probe_available: false,
            set_components: Vec::new(),
            multiplicity: Vec::new(),
            multiplicity_available: false,
            inverse_branches: Box::default(),
            relation: Box::default(),
            components_available: false,
            pointwise: None,
            stage_series: false,
            set_accumulation: Vec::new(),
            multi: None,
            vector: None,
            vector_source: Vec::new(),
            preimage: None,
            apparent_note: String::new(),
            outline: Default::default(),
            outline_values: Vec::new(),
            vector_arrows: false,
            vivid: false,
            diverging: false,
            curvature_available: false,
            geodesic: Vec::new(),
            geodesic_vars: String::new(),
            outline_target: Default::default(),
            extra: Vec::new(),
            extra_target: Vec::new(),
            coord: None,
            value_range: None,
            value_paint: false,
            value_sign: 0,
            slice_area: Vec::new(),
            slice_volume: None,
            volume: None,
            volume_edge: Vec::new(),
            volume_box: Vec::new(),
            defs: Default::default(),
            gpu2d: None,
            gpu3d: None,
            class_info: Vec::new(),
            raster: None,
            fractal: None,
            fractal3d: Vec::new(),
            tiling: None,
            linear: None,
            quadratic_axes: Default::default(),
            values: Vec::new(),
            ddir: None,
            contour: None,
            topology: Vec::new(),
            topology_available: false,
            dimension: Dimension::default(),
            knot_available: false,
            knot_gap: 0.0,
            knot_lines: Vec::new(),
            riemann_available: 0,
            riemann: Vec::new(),
            gpu_reason: String::new(),
            ode_states: Vec::new(),
            ode_var: String::new(),
            ode_t0: f64::NAN,
            holes: Vec::new(),
            holes_target: Vec::new(),
            marks: Vec::new(),
            marks_target: Vec::new(),
            jump_marks: 0,
            source_holes: Vec::new(),
            source_dashed: Vec::new(),
            limit: None,
            scene: None,
        }
    }
}

#[wasm_bindgen]
impl MeshResult {
    /// 軌跡の行（文書 6 の L2）の今の点 [x, y, z, 媒介変数の値]（表示中の座標。2D は縦 0）。
    /// 媒介変数と同じ名前のスライダーが無い・軌跡の行でなければ空
    pub fn locus_now(&self) -> Vec<f64> {
        self.locus.now.clone()
    }
    /// 同じく、作図の点（3 つずつ。[`Self::locus_names`] の順）
    pub fn locus_named(&self) -> Vec<f32> {
        self.locus.named.clone()
    }
    /// 同じく、作図の点の名前（カンマ区切り）
    pub fn locus_names(&self) -> String {
        self.locus.names.join(",")
    }
    /// 同じく、作図の線分（作図の点の番号の組。2 つずつ）
    pub fn locus_segments(&self) -> Vec<u32> {
        self.locus.segments.clone()
    }
    /// 同じく、作図の線分の端の座標（線分ごとに 6 個）
    pub fn construction(&self) -> Vec<f32> {
        self.locus.construction.clone()
    }
    /// 同じく、曲線の頂点ごとの媒介変数の値（`positions` の頂点と同じ順。線の切れ目は NaN）
    pub fn locus_ts(&self) -> Vec<f32> {
        self.locus.ts.clone()
    }
    /// 軌跡の方程式（文書 6 の L4。[`plot`] の `flags` のビット 12）の状態。0: 頼まれていない・軌跡の行でない、1: 求めた、
    /// 2: 求められない（[`Self::locus_equation_note`] に理由）、3: 動かしている間で、まだ求めていない（止まったら求める）
    pub fn locus_equation_state(&self) -> u32 {
        self.locus.equation.state
    }
    /// 同じく、LaTeX（「4x^2+4y^2-8x+3=0」と、あれば読みやすい形「(x-1)^2+y^2=1/4」の LaTeX を改行で区切る）
    pub fn locus_equation(&self) -> String {
        self.locus.equation.latex.clone()
    }
    /// 同じく、計算エンジンの文字列の多項式（「4*x^2+4*y^2-8*x+3」。空間の曲線の連立は改行で区切る）
    pub fn locus_equation_text(&self) -> String {
        self.locus.equation.text.clone()
    }
    /// 同じく、求められない理由
    pub fn locus_equation_note(&self) -> String {
        self.locus.equation.note.clone()
    }
    /// 軌跡の除く所（文書 6 の L5。方程式と一緒に求める）の文章（「ただし点 $(-1, 0)$ を除く」。`$…$` の中は LaTeX）。無ければ空
    pub fn locus_excluded_text(&self) -> String {
        self.locus.equation.excluded_text.clone()
    }
    /// 同じく、除く所を調べられなかった理由（計算が大きすぎるなど）。調べられたら空
    pub fn locus_excluded_note(&self) -> String {
        self.locus.equation.excluded_note.clone()
    }
    /// 同じく、動かしている間で除く所をまだ調べていない（止まったら調べる）
    pub fn locus_excluded_pending(&self) -> bool {
        self.locus.equation.excluded_pending
    }
    /// 同じく、除く所の点（座標 x, y。表示中の座標ではない）: [種類, 点の数 n, x₀, y₀, …] を続けて。
    /// 種類 0: 孤立した点、1: 部分（点線の点の列）、2: 白抜きの丸（孤立した点と、部分の端で届く所の境目の点）
    pub fn locus_excluded(&self) -> Vec<f64> {
        self.locus.equation.excluded.clone()
    }
    /// 同じく、点線（表示中の座標の点の列。NaN で線を切る）
    pub fn locus_excluded_lines(&self) -> Vec<f32> {
        self.locus.excluded_lines.clone()
    }
    /// 3D の陰関数を光線で描くための GLSL（[`MeshResult`] の `gpu3d`）。無ければ空
    pub fn gpu3d_glsl(&self) -> String {
        self.gpu3d.as_ref().map_or(String::new(), |g| g.glsl.clone())
    }
    /// 同じく、uniform の配列 uParam の順のパラメータの名前（カンマ区切り）
    pub fn gpu3d_params(&self) -> String {
        self.gpu3d.as_ref().map_or(String::new(), |g| g.params.join(","))
    }
    /// 同じく、パラメータの今の値
    pub fn gpu3d_values(&self) -> Vec<f64> {
        self.gpu3d.as_ref().map_or(Vec::new(), |g| g.values.clone())
    }
    /// 同じく、表示中の座標から F の座標への 1 次式（座標ごとに [A_k0, A_k1, A_k2, b_k]。座標の数 × 4 個）
    pub fn gpu3d_affine(&self) -> Vec<f64> {
        self.gpu3d.as_ref().map_or(Vec::new(), |g| g.affine.clone())
    }
    /// 同じく、表示中の 3 つの座標の番号
    pub fn gpu3d_axes(&self) -> Vec<u32> {
        self.gpu3d.as_ref().map_or(Vec::new(), |g| g.axes.map(|a| a as u32).to_vec())
    }
    /// 2D の切り口で、形が切り口の位置（[`flat_position`]）によるか。偽なら、位置を変えても同じ形
    #[wasm_bindgen(getter)]
    pub fn uses_vertical(&self) -> bool {
        self.uses_vertical
    }
    /// GPU の描き方を使えない理由。使えるなら空
    #[wasm_bindgen(getter)]
    pub fn gpu_reason(&self) -> String {
        self.gpu_reason.clone()
    }
    /// 画素ごとに描く 2D の図形の GLSL（[`gpu2d`]）。無ければ空
    pub fn gpu2d_glsl(&self) -> String {
        self.gpu2d.as_ref().map_or(String::new(), |g| g.glsl.clone())
    }
    /// 同じく、画素の座標から式の座標への 1 次式（座標ごとに [A_k0, A_k1, A_k2, b_k]。パラメータを畳み込んだ式なら空）
    pub fn gpu2d_affine(&self) -> Vec<f64> {
        self.gpu2d.as_ref().map_or(Vec::new(), |g| g.affine.clone())
    }
    /// 同じく、uniform にしたパラメータの名前（カンマ区切り）と、今の値
    pub fn gpu2d_params(&self) -> String {
        self.gpu2d.as_ref().map_or(String::new(), |g| g.params.join(","))
    }
    pub fn gpu2d_values(&self) -> Vec<f64> {
        self.gpu2d.as_ref().map_or(Vec::new(), |g| g.values.clone())
    }
    /// 同じく [等式の数, 不等式の数, 実線を引く不等式のビット, 値の塗りか（1 なら関数 0 を値の色で塗る。文書 10 の SL4）]。無ければ空
    pub fn gpu2d_info(&self) -> Vec<u32> {
        self.gpu2d.as_ref().map_or(Vec::new(), |g| vec![g.eq as u32, g.cuts as u32, g.lines, g.value as u32])
    }
    /// 線形写像の行（文書 14 の LX1）の鍵: [n（2 か 3）, k, K₁ の 9 個, …, K_k の 9 個]（行ごと）。線形写像の行でなければ空
    pub fn linear_keys(&self) -> Vec<f64> {
        self.linear.as_ref().map_or(Vec::new(), |l| l.keys.clone())
    }
    /// 同じく、まっすぐの道で途中で潰れる s（小さい順。LX2 で使う）
    pub fn linear_collapse(&self) -> Vec<f64> {
        self.linear.as_ref().map_or(Vec::new(), |l| l.collapse.clone())
    }
    /// 同じく、段ごとに 15 個 [有無, 自動, 角, 軸 3 個, S の 9 個]（回転として動かす道。極分解 $M = QS$。文書 14 の LX9）
    pub fn linear_turns(&self) -> Vec<f64> {
        self.linear.as_ref().map_or(Vec::new(), |l| l.turns.clone())
    }
    /// 同じく、部品ごとに [役, 形, 動かさないか, 始まり（点の番号）, 点の数]（`linear_map::Role`・`Shape`）
    pub fn linear_part_index(&self) -> Vec<u32> {
        self.linear.as_ref().map_or(Vec::new(), |l| l.index.clone())
    }
    /// 同じく、全部の部品の動かす前の点（3 つずつ）。取り出す（2 回目は空）
    pub fn take_linear_points(&mut self) -> Vec<f32> {
        self.linear.as_mut().map_or(Vec::new(), |l| std::mem::take(&mut l.points))
    }
    /// 同じく、止まった文（種類／行列式と階数／固有値／特異値）を改行で区切ったもの。無い文は空の行
    pub fn linear_texts(&self) -> String {
        self.linear.as_ref().map_or(String::new(), |l| l.texts.clone())
    }
    /// 同じく、元の行列の大きさ [行, 列]（文書 14 の LX6。3×2・2×3 は正方でない）
    pub fn linear_size(&self) -> Vec<u32> {
        self.linear.as_ref().map_or(Vec::new(), |l| l.size.clone())
    }
    /// 同じく、積・べきの因子の名前（写す順。\n 区切り。分けられなければ空。文書 14 の LX7）。「順に写す」を外していても返す
    pub fn linear_stages(&self) -> String {
        self.linear.as_ref().map_or(String::new(), |l| l.stages.clone())
    }
    /// 2 次形式の行（文書 14 の LX10）の主軸の部品ごとに [役, 形, 動かさないか, 始まり（点の番号）, 点の数]（`linear_part_index` と同じ形。役は 15）。
    /// 2 次形式の行でない・主軸を描けない（x, y, z をそのまま表示していない・2D 表示の 3×3）なら空
    pub fn quadratic_axes_index(&self) -> Vec<u32> {
        self.quadratic_axes.0.clone()
    }
    /// 同じく、全部の部品の点（3 つずつ）。取り出す（2 回目は空）
    pub fn take_quadratic_axes_points(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.quadratic_axes.1)
    }
    /// 画素ごとの値の画像（文書 4 の B0）の [種類, w, h, x0, x1, y0, y1, channels]。種類は 0 分類・1 値・2 筋。無ければ空
    pub fn raster_info(&self) -> Vec<f64> {
        self.raster.as_ref().map_or(Vec::new(), |r| r.info())
    }
    /// 同じく、画素ごとの数（画素ごとに channels 個。行ごと、下の行から）。取り出す（2 回目は空）
    pub fn take_raster(&mut self) -> Vec<f32> {
        self.raster.as_mut().map_or(Vec::new(), |r| std::mem::take(&mut r.data))
    }
    /// 同じく、分類の番号ごとの説明（改行区切り）。無ければ空
    pub fn raster_labels(&self) -> String {
        self.raster.as_ref().map_or(String::new(), |r| r.labels.join("\n"))
    }
    /// 同じく、流した点のかたまり（文書 4 の B4。コマ × 点 × 2。コマの数は [`ftle::BLOB_FRAMES`]）。取り出す（2 回目は空）
    pub fn take_raster_blobs(&mut self) -> Vec<f32> {
        self.raster.as_mut().map_or(Vec::new(), |r| std::mem::take(&mut r.blobs))
    }
    /// 同じく、点ごとの市松の組（0・1。B9 の「一面に」。点の数だけ）。かたまりなら空。取り出す（2 回目は空）
    pub fn take_raster_blob_class(&mut self) -> Vec<u8> {
        self.raster.as_mut().map_or(Vec::new(), |r| std::mem::take(&mut r.blob_class))
    }
    /// 表示していない座標の値で色を付けるなら [最小, 最大]（値は complex_values の 1 つ目）。付けないなら空
    pub fn value_range(&self) -> Vec<f64> {
        self.value_range.map_or(Vec::new(), |(a, b)| vec![a, b])
    }
    /// 値の塗り（3 変数の関数・2D の断面の値の塗り。文書 10 の SL3）か。真なら value_range は設定の箱の全体で決めた色の範囲
    #[wasm_bindgen(getter)]
    pub fn value_paint(&self) -> bool {
        self.value_paint
    }
    /// 3 変数の関数の伝達関数の値の符号（文書 22 の RC9）: 色の範囲を決めた格子の定義される値の 99 % 以上が正なら 1、負なら −1、ほかは 0
    #[wasm_bindgen(getter)]
    pub fn value_sign(&self) -> i32 {
        self.value_sign as i32
    }
    /// 断面の積分 A(c)（文書 10 の SL6。[`slice_area_spec`] を呼んだ plot だけ。無ければ空）:
    /// [範囲の下, 上, 合計, 近似か（1/0）, 点の数 n, c が n 個, A が n 個]。範囲が空（A ≡ 0）なら下・上は NaN で n = 0
    pub fn take_slice_area(&mut self) -> Vec<f64> {
        std::mem::take(&mut self.slice_area)
    }
    /// 伝達関数の格子の 1 辺の点の数（伝達関数でなければ 0）
    pub fn volume_n(&self) -> u32 {
        self.volume.as_ref().map_or(0, |v| v.1 as u32)
    }
    /// 伝達関数の格子での値（Float32Array。x が最も速く変わり、次に y、z。定義されない所は NaN）
    pub fn take_volume(&mut self) -> Vec<f32> {
        self.volume.as_mut().map_or(Vec::new(), |v| std::mem::take(&mut v.0))
    }
    /// 同じ格子の、値のある所の境目までの距離（Float32Array。負なら値がある側。格子の 1.5 マスまで。どこでも値があれば空）
    pub fn take_volume_edge(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.volume_edge)
    }
    /// 格子の箱 [x の下・上, y の下・上, z の下・上]。表示範囲と同じなら空（値のある所が一部だけの式では、そこを囲む箱）
    pub fn volume_box(&self) -> Vec<f64> {
        self.volume_box.clone()
    }
    /// 2D の値の塗りのためた格子（文書 10 の SL5。[`slice_volume`] を呼んだ plot だけ）の [1 辺の点の数 n, チャンネルの数, 作った層の始め z0, 終わり z1]。
    /// 値の塗りでなかった・頼んでいなければ空
    pub fn slice_volume_info(&self) -> Vec<u32> {
        self.slice_volume.as_ref().map_or(Vec::new(), |v| vec![v.n as u32, v.channels as u32, v.z0 as u32, v.z1 as u32])
    }
    /// 同じく、格子の値（Float32Array。点ごとにチャンネルの数だけ並べ、x が最も速く変わり、次に y、z（z0 の層から）。
    /// チャンネル 0 は塗る値、2 つあれば 1 は領域の G = max G_i（G ≤ 0 が中身）。定義されない所は NaN）。取り出す（2 回目は空）
    pub fn take_slice_volume(&mut self) -> Vec<f32> {
        self.slice_volume.as_mut().map_or(Vec::new(), |v| std::mem::take(&mut v.data))
    }
    /// 画素ごとの 2D の描き方の、表示していない座標の速い道（文書 10 の SL5 の 5）: 座標ごとに [番号 j, 作ったときの断面の値 σ_j, m_j0, …, m_j(n−1)]
    /// （n は次元。1 つの座標につき n + 2 個）。断面の値を σ′_j にしたときの 1 次式の定数項は b_k + Σ_j (σ′_j − σ_j) m_jk。
    /// 1 次式が無い（畳み込んだ式）・表示していない座標が無ければ空
    pub fn gpu2d_hidden(&self) -> Vec<f64> {
        self.gpu2d.as_ref().map_or(Vec::new(), |g| g.hidden.clone())
    }
    /// 脱出時間の図（文書 3 の F2）: [種類（0 = 脱出時間）, 回数の上限 N, 脱出半径 R, 次数 d]。無ければ空。
    /// ニュートン法の図（F3）は [1, N, 根に着いたとみなす距離 ε, 0, 根の数 m, 根₁ の Re, Im, …, 根ₘ の Re, Im]。
    /// 収束の図（F6 の 3）は [3, N, ε, 点ごとの収束か（0・1）, 収束先の点の数 m, 点₁ の Re, Im, …, 点ₘ の Re, Im, 点₁ の軌道の番号, …, 点ₘ の軌道の番号]
    pub fn fractal_info(&self) -> Vec<f64> {
        self.fractal.as_ref().map_or(Vec::new(), |f| match &f.roots {
            Some(roots) if f.converge.is_some() => {
                let c = f.converge.as_ref().expect("収束の図");
                let mut v = vec![3.0, f64::from(f.max_iter), fractal::NEWTON_EPS, if c.own { 1.0 } else { 0.0 }, roots.len() as f64];
                v.extend(roots.iter().flat_map(|z| [z.re, z.im]));
                v.extend(c.group.iter().map(|&g| f64::from(g)));
                v
            }
            // 反復の写像の行（F5）は [2, N, 0, 0]
            None if f.iterate => vec![2.0, f64::from(f.max_iter), 0.0, 0.0],
            None => vec![0.0, f64::from(f.max_iter), f.radius, f64::from(f.degree)],
            Some(roots) => {
                let mut v = vec![1.0, f64::from(f.max_iter), fractal::NEWTON_EPS, 0.0, roots.len() as f64];
                v.extend(roots.iter().flat_map(|z| [z.re, z.im]));
                v
            }
        })
    }
    /// 敷き詰めの図（文書 3 の Y1）の材質の値（[`hyperbolic::TilingScene::info`] の並び）。無ければ空
    pub fn tiling_info(&self) -> Vec<f64> {
        self.tiling.as_ref().map_or(Vec::new(), |t| t.info())
    }
    /// 脱出時間の図が、ジュリア集合の小窓（文書 3 の F4）に使える行か（初項が座標を使わず規則が座標を使う・GPU で描ける）
    pub fn fractal_julia(&self) -> bool {
        self.fractal.as_ref().is_some_and(|f| f.julia)
    }
    /// 脱出時間の図が、深い拡大（文書 3 の K2 の摂動法）に入れる行か（規則が z と c = x + iy の多項式）
    pub fn fractal_deep(&self) -> bool {
        self.fractal.as_ref().is_some_and(|f| f.deep_ok)
    }
    /// 深い拡大を GPU で描く材料（文書 3 の K3。[`deep_gpu`] で頼んだときだけ）: 差の式の GLSL（`fDelta`・`xDelta`）。無ければ空
    pub fn fractal_deep_glsl(&self) -> String {
        self.fractal.as_ref().and_then(|f| f.deep_gpu.as_ref()).map_or(String::new(), |g| g.glsl.clone())
    }
    /// 同じく [軌道の点の数 M + 1, 基準の点が脱出したか（0・1）, 10^k の仮数 s_m, 指数 s_e（10^k = s_m · 2^{s_e}）, uBeta の数, uSigma の数, 軌道を打ち切ったか（0・1。文書 3 の K4）]。無ければ空
    pub fn fractal_deep_info(&self) -> Vec<f64> {
        self.fractal.as_ref().and_then(|f| f.deep_gpu.as_ref()).map_or(Vec::new(), |g| {
            vec![g.len as f64, if g.escaped { 1.0 } else { 0.0 }, g.scale.0, g.scale.1 as f64, g.beta.len() as f64, g.sigma.len() as f64, if g.cut { 1.0 } else { 0.0 }]
        })
    }
    /// 同じく uniform の値（uBeta の Re, Im の並び、続けて uSigma の Re, Im の並び）
    pub fn fractal_deep_coefs(&self) -> Vec<f32> {
        self.fractal.as_ref().and_then(|f| f.deep_gpu.as_ref()).map_or(Vec::new(), |g| g.coefs_f32())
    }
    /// 基準軌道だけの生成時間（ミリ秒）
    pub fn fractal_orbit_ms(&self) -> f64 {
        self.fractal.as_ref().and_then(|f| f.deep_gpu.as_ref()).map_or(0.0, |g| g.orbit_ms)
    }
    /// 同じく基準の軌道のテクスチャ（RGBA32F、横 4096。[`perturb::gpu_orbit`]）を取り出す
    pub fn take_fractal_orbit(&mut self) -> Vec<f32> {
        self.fractal.as_mut().and_then(|f| f.deep_gpu.as_mut()).map_or(Vec::new(), |g| std::mem::take(&mut g.orbit))
    }

    /// 3D のフラクタル（文書 3 の I3）: [種類（0: メンガーのスポンジ, 1: マンデルバルブ）, n か p, 0 か N, 図形が収まる箱 [-h, h]³ の h]。
    /// 3D 表示の `@menger`・`@mandelbulb` の行だけ。無ければ空
    pub fn fractal3d_info(&self) -> Vec<f64> {
        self.fractal3d.clone()
    }

    /// 軌道の罠の点の既定（文書 3 の F8 の 3）[Re, Im]。規則が座標を使う形・ニュートン法などでは空（画面は 0 を使う）
    pub fn fractal_trap(&self) -> Vec<f64> {
        self.fractal.as_ref().and_then(|f| f.trap).map_or(Vec::new(), |z| vec![z.re, z.im])
    }

    /// 臨界点の案内（文書 3 の F7 の 3）。初項がどの臨界点とも違うマンデルブロ集合の形の行だけ。
    /// 1 行目は初項の数列の名前と添字（タブ区切り）、2 行目から候補ごとに [初項の行の右辺の LaTeX, 文, 重なりの度数, 中心の c での値なら 1]（タブ区切り）。案内が無ければ空
    pub fn fractal_critical(&self) -> String {
        let Some(h) = self.fractal.as_ref().and_then(|f| f.critical.as_ref()).filter(|h| !h.points.is_empty()) else { return String::new() };
        let mut out = format!("{}\t{}", h.name, h.first);
        for c in &h.points {
            out.push_str(&format!("\n{}\t{}\t{}\t{}", c.latex, c.text, c.mult, u8::from(c.at_center)));
        }
        out
    }
    /// 同じく、`fStart`・`fStep` の GLSL（GPU に移せない式では空。そのときは予備の画像 [`MeshResult::take_fractal_raster`]）
    pub fn fractal_glsl(&self) -> String {
        self.fractal.as_ref().map_or(String::new(), |f| f.glsl.clone())
    }
    /// 同じく、uniform の `uParam` の名前（カンマ区切り。複素数のスライダー c は c,c.im）と値
    pub fn fractal_params(&self) -> String {
        self.fractal.as_ref().map_or(String::new(), |f| f.params.join(","))
    }
    pub fn fractal_values(&self) -> Vec<f64> {
        self.fractal.as_ref().map_or(Vec::new(), |f| f.values.clone())
    }
    /// 動きの見せ方（文書 3 の F5）で GLSL に移せない式の、前もって計算した軌道の形 [横の数 nx, 縦の数 ny, 回数 N, x₀, x₁, y₀, y₁, 根の番号が付いているか]（無ければ空）
    pub fn fractal_motion_info(&self) -> Vec<f64> {
        self.fractal.as_ref().and_then(|f| f.motion.as_ref()).map_or(Vec::new(), |m| {
            vec![m.nx as f64, m.ny as f64, f64::from(m.steps), m.rect[0], m.rect[1], m.rect[2], m.rect[3], if m.roots { 1.0 } else { 0.0 }]
        })
    }
    /// 同じく、軌道（回 k の点 i の位置が [2 (k n + i)]・[2 (k n + i) + 1]。n = nx·ny、0 ≤ k ≤ N。有限でなくなった点は NaN）。
    /// ニュートン法の図はその後ろに点ごとの行き着く根の番号（着かなければ −1）
    pub fn take_fractal_motion(&mut self) -> Vec<f32> {
        self.fractal.as_mut().and_then(|f| f.motion.as_mut()).map_or(Vec::new(), |m| std::mem::take(&mut m.data))
    }
    /// 予備の画像の大きさと範囲 [w, h, x₀, x₁, y₀, y₁]（無ければ空）
    pub fn fractal_raster_info(&self) -> Vec<f64> {
        self.fractal.as_ref().and_then(|f| f.raster.as_ref()).map_or(Vec::new(), |r| {
            vec![r.w as f64, r.h as f64, r.rect[0], r.rect[1], r.rect[2], r.rect[3]]
        })
    }
    /// 予備の画像の ν（画素 (i, j) は j·w + i、j = 0 が下端。脱出しなければ −1）。
    /// ニュートン法の図（F3）は画素ごとに [根の番号, ν] の 2 つ（着かなければ両方 −1）
    pub fn take_fractal_raster(&mut self) -> Vec<f32> {
        self.fractal.as_mut().and_then(|f| f.raster.as_mut()).map_or(Vec::new(), |r| std::mem::take(&mut r.nu))
    }
    /// 同じく、3D の光線の描き方（[`MeshResult::gpu3d_affine`]）の分
    pub fn gpu3d_hidden(&self) -> Vec<f64> {
        self.gpu3d.as_ref().map_or(Vec::new(), |g| g.hidden.clone())
    }
    /// 2D 表示の不等式の領域の境目の線のうち、実線（`≤`・`≥`）の分を取り出す（Float32Array。無ければ空）
    pub fn take_outline(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.outline.0)
    }
    /// 同じく、点線（`<`・`>`）の分
    /// 座標系で移した先 T(q)（頂点ごとに 3 つ。Float32Array）を取り出す。座標系が無ければ空
    pub fn take_target(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.inner.target)
    }
    /// 自分の頂点を持つ粗い版の、座標系で移した先を取り出す（無ければ空）
    pub fn take_lod_target(&mut self) -> Vec<f32> {
        self.inner.lod_mesh.as_mut().map(|m| std::mem::take(&mut m.target)).unwrap_or_default()
    }
    /// 2D 表示の不等式の領域の境目の線（実線）を、座標系で移した先（座標系が無ければ空）
    pub fn take_outline_target(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.outline_target.0)
    }
    /// 同じく点線の分
    pub fn take_outline_dashed_target(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.outline_target.1)
    }
    /// 添えの線・点（Float32Array。無ければ空）。面・曲線と同じ色で、GPU で描くときも重ねて描く
    pub fn take_extra(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.extra)
    }
    /// 同じく、座標系で移した先（座標系が無ければ空）
    pub fn take_extra_target(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.extra_target)
    }
    /// 実線の点ごとの値（Float32Array。ベクトル場の流線の大きさ。無ければ空）
    pub fn take_outline_values(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.outline_values)
    }
    #[wasm_bindgen(getter)]
    pub fn vector_arrows(&self) -> bool {
        self.vector_arrows
    }
    /// ≠ で除いた点（Float32Array。点ごとに 3 つ。無ければ空）。描画側で白丸を描く
    pub fn take_holes(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.holes)
    }

    pub fn limit_variable(&self) -> String {
        self.limit.as_ref().map_or_else(String::new, |m| m.report.variable.clone())
    }

    pub fn limit_sequence(&self) -> bool {
        self.limit.as_ref().is_some_and(|m| m.report.sequence)
    }

    pub fn take_limit_samples(&mut self) -> Vec<f64> {
        self.limit.as_mut().map_or_else(Vec::new, |m| std::mem::take(&mut m.report.lesson).into_iter().flatten().collect())
    }

    /// 定数の式の値（文書 2 の V0）: `[形 (1 数, 2 組, 3 リスト, 4 組のリスト), 個数, 1 個の長さ, numeric (0/1), 全部の個数, (re, im) × 個数 × 長さ]`。
    /// 座標・媒介変数を使う式では空
    pub fn values(&self) -> Vec<f64> {
        self.values.clone()
    }

    /// 点での方向微分の確かめ（文書 2 の W1）: `[S, 両側の状態, 両側の値, 右の状態, 右の値, 1 次か, 出した値, 理由, 偏微分からの ∇f·û, 理由の向き, 変数の数]`
    /// （[`directional::DirReport::flatten`]）。点での方向微分 $D_{\mathbf u} f(\mathbf a)$ を使わない式では空
    pub fn ddir_report(&self) -> Vec<f64> {
        self.ddir.as_ref().map_or_else(Vec::new, |r| r.flatten())
    }

    /// 複素積分の図（文書 6 の Z4。[`contour::Report::flatten`]）: 経路の点の列・途中までの積分の値の列・特異点と留数・回転数。
    /// 値の出た複素積分を使わない式では空
    pub fn contour(&self) -> Vec<f64> {
        self.contour.as_ref().map_or_else(Vec::new, |r| r.flatten())
    }

    /// 留数定理の内訳 `[Re a, Im a, Re Res, Im Res, ind, …]`（文書 6 の Z3・Z4。[`residue::Theorem::flat`]。回転数 0 の点は入れない）。
    /// 閉じた経路の複素積分で、内訳の和が積分の値と合うときだけ（合わなければ説明に書いて、空）
    pub fn residues(&self) -> Vec<f64> {
        self.contour.as_ref().and_then(|r| r.theorem.as_ref()).map_or_else(Vec::new, |t| t.flat())
    }

    /// 留数定理の式の LaTeX（[`residue::Theorem::latex`]）。[`MeshResult::residues`] と同じときだけ（無ければ空）
    pub fn residue_theorem(&self) -> String {
        self.contour.as_ref().and_then(|r| r.theorem.as_ref()).map_or_else(String::new, |t| t.latex())
    }

    /// 方向微分の学習表示の標本（文書 2 の W2。ビット 1024 を立てた 2 変数の点での方向微分だけ。[`directional::Lesson::flatten`]）:
    /// `[R, a₁, a₂, f(a), û₁, û₂, 形 (1: A cos θ + B sin θ / 0: 標本), A, B, 72, 65, 72 × 65 の f の値, 72 の両側の傾き, 72 の片側の傾き]`。無ければ空
    pub fn ddir_lesson(&self) -> Vec<f64> {
        self.ddir.as_ref().and_then(|r| r.lesson.as_ref()).map_or_else(Vec::new, |l| l.flatten())
    }

    /// 点での方向微分の中身の関数の名前（`D_u g(1, 2)` の `g`。式に掛けたときは `f`）。点での方向微分を使わない式では空
    pub fn ddir_name(&self) -> String {
        self.ddir.as_ref().map_or_else(String::new, |r| r.name.clone())
    }

    /// 位相（文書 1 の U0）: 連結成分ごとに `[V, E, F, χ, 縁の輪, 向き付け可能 (0/1), 3 枚以上が使う辺, 箱で切れた (0/1)]` の 8 個ずつ。
    /// `flags` のビット 13 が無い・測れない図形では空
    pub fn topology(&self) -> Vec<f64> {
        self.topology.clone()
    }

    /// 位相を測れる図形か（媒介変数の曲面・3D の陰関数）
    #[wasm_bindgen(getter)]
    pub fn topology_available(&self) -> bool {
        self.topology_available
    }

    /// 次元（文書 3 の I4）: `[D, 段の数, R², 箱の小さい方, 大きい方, 相似次元, 境目の画像の一辺の画素数]`。
    /// D はボックス計数の傾き（測れなければ NaN。理由は [`MeshResult::dimension_note`]）、相似次元は相似変換だけの IFS のときだけ（ほかは NaN）、
    /// 画素数は脱出時間の境目のときだけ（ほかは 0）。`flags` のビット 11 が無い・測れない図形では空
    pub fn dimension(&self) -> Vec<f64> {
        self.dimension.values.clone()
    }

    /// 次元を測れなかった理由（「細かさが足りません」など）。測れたら空
    #[wasm_bindgen(getter)]
    pub fn dimension_note(&self) -> String {
        self.dimension.note.clone()
    }

    /// 次元を測れる図形か（点・線（L システム・IFS・アポロニウスのガスケット・軌道の点）・2D の曲線・2D の脱出時間の図。画面の ⚙ に「次元を測る」を出す）
    #[wasm_bindgen(getter)]
    pub fn dimension_available(&self) -> bool {
        self.dimension.available
    }

    /// 2D 表示で結び目の図（下を通る線を交わる所で切る）にできる行か（文書 1 の U4。3 成分以上の媒介変数の曲線・管・絡み数の行）
    #[wasm_bindgen(getter)]
    pub fn knot_available(&self) -> bool {
        self.knot_available
    }

    /// 結び目の図で切る前の、射影した曲線の点（#369。表示の座標で 3 つずつ・NaN で切れ目・縦の座標は高さのまま）。
    /// 画面は ⚙「結び目の図」の行をまとめて [`knot_cut_rows`] で切り直す（行をまたぐ交わり）。切っていない行では空。取り出せるのは 1 回だけ
    pub fn take_knot_lines(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.knot_lines)
    }

    /// リーマン面にできる行か（文書 1 の R2。複素数の色分けの陽関数で、値が 2 つ以上あるか、$\log$ のように枚数を打ち切る関数）。
    /// 0: できない、1: できる、2: できて、枚数を打ち切る関数（⚙ に枚数の欄を出す）
    #[wasm_bindgen(getter)]
    pub fn riemann_available(&self) -> u8 {
        self.riemann_available
    }

    /// リーマン面で描いたなら [枚数, 打ち切ったか (0/1), つなげなかった三角形の数, 端で描かなかった三角形の数,
    /// 値が発散する所として描かなかった三角形の数, 分岐点の数 k, 分岐点の (Re z, Im z) × k]。描いていなければ空
    #[wasm_bindgen(getter)]
    pub fn riemann_info(&self) -> Vec<f64> {
        self.riemann.clone()
    }

    /// [近づく先, 向き, 左の状態と値, 右の状態と値, 点での値, 指定した向きの極限値]
    pub fn limit_values(&self) -> Vec<f64> {
        let Some(LimitMesh { report: r, .. }) = &self.limit else { return Vec::new() };
        let [ls, lv] = r.left.pair();
        let [rs, rv] = r.right.pair();
        vec![r.target, f64::from(r.side), ls, lv, rs, rv, r.defined.unwrap_or(f64::NAN), r.value().unwrap_or(f64::NAN)]
    }

    /// 振動する数列の極限で、周期 p（2〜4）の値をくり返すなら、その値（添字を p で割った余り 0, 1, … の順。文書 19 の EL3）。ほかは空
    pub fn limit_cycle(&self) -> Vec<f64> {
        self.limit.as_ref().map_or_else(Vec::new, |m| m.report.cycle.clone())
    }

    /// 多変数の極限だけの行（文書 2 の X0。[`multilimit::MultiReport::flatten`]）: `[変数の数 n, 点 × n, 判定 (0 判定できない,
    /// 1 近づいて見える, 2 違う値, 3 振動, 4 発散), 値, 経路 a, 経路 b, 経路の数 P, (経路の形 6 個, 状態, 値) × P]`。ほかの行では空
    pub fn multi_limit(&self) -> Vec<f64> {
        self.multi.as_ref().map_or_else(Vec::new, |m| m.report.flatten())
    }

    /// 多変数の極限の変数の名前（カンマ区切り）。ほかの行では空
    pub fn multi_limit_vars(&self) -> String {
        self.multi.as_ref().map_or_else(String::new, |m| m.report.vars.join(","))
    }

    /// 多変数の極限の経路の式（改行区切り。[`Self::multi_limit`] の経路の順）。ほかの行では空
    pub fn multi_limit_paths(&self) -> String {
        self.multi.as_ref().map_or_else(String::new, |m| m.report.texts())
    }

    /// 多変数の極限の経路の線（点ごとに 3 つ。経路の間は NaN）。2 変数の 3D は元の関数の曲面の上、2D は平面の上
    pub fn take_multi_paths(&mut self) -> Vec<f32> {
        self.multi.as_mut().map_or_else(Vec::new, |m| std::mem::take(&mut m.paths))
    }

    /// 経路の線の点ごとの値（その経路の極限の値。有限でなければ NaN。色分けに使う）
    pub fn take_multi_path_values(&mut self) -> Vec<f32> {
        self.multi.as_mut().map_or_else(Vec::new, |m| std::mem::take(&mut m.values))
    }

    /// 多変数の極限の、極座標の円の上の差の最大（文書 2 の X1。[`multiradial::Radial::flatten`]）: `[状態 (0 調べていない, 1 縮む,
    /// 2 縮まない, 3 はっきりしない), L, p, C, 追った経路の番号 (無ければ −1), 段の数 J, 使えた段の数 U, 角の数 K, (r, M(r), 頂上の θ) × J]`。
    /// 多変数の極限の行でなければ空
    pub fn multi_limit_radial(&self) -> Vec<f64> {
        self.multi.as_ref().map_or_else(Vec::new, |m| {
            m.report.radial.as_ref().map_or_else(multiradial::Radial::empty_flat, |r| r.flatten())
        })
    }

    /// 極座標の図の格子（段 × 角の数の g − L。段ごとに θ = 0 から）。円の上の差の最大を調べていなければ空
    pub fn take_multi_radial_grid(&mut self) -> Vec<f32> {
        self.multi.as_mut().and_then(|m| m.report.radial.as_mut()).map_or_else(Vec::new, |r| std::mem::take(&mut r.grid))
    }

    /// 1 行に Σ^∞・広義積分だけを書いて値が出なかった行の、判定の目安（文書 2 の X3。[`convergence::Convergence::flatten`]）:
    /// `[種類 (1 級数・2 積分), R にした端 (−1 下・1 上), 分けた点 (無ければ NaN), 目安の数, (種類, 値, 値 2, 安定, 向き, 端) × 目安の数]`。
    /// ほかの行では空
    pub fn convergence(&self) -> Vec<f64> {
        self.limit.as_ref().and_then(|m| m.report.convergence.as_ref()).map_or_else(Vec::new, |c| c.flatten())
    }

    /// [`Self::convergence`] の行の、和の添字・積分の変数の名前（目安の文に使う）。ほかの行では空
    pub fn convergence_index(&self) -> String {
        self.limit.as_ref().and_then(|m| m.report.convergence.as_ref()).map_or_else(String::new, |c| c.index.clone())
    }

    pub fn take_limit_point(&mut self) -> Vec<f32> {
        self.limit.as_mut().map_or_else(Vec::new, |m| std::mem::take(&mut m.point))
    }

    /// 極限の元の関数・数列の点線。ベクトルの極限（文書 2 の X6）では曲線 $t \mapsto \mathbf F(t)$
    pub fn take_limit_source(&mut self) -> Vec<f32> {
        match self.limit.as_mut() {
            Some(m) => std::mem::take(&mut m.source),
            None => std::mem::take(&mut self.vector_source),
        }
    }

    /// ベクトルの極限だけの行（文書 2 の X6。[`vectorlimit::VectorLimit::flatten`]）: `[変数の数 n, 近づく先 × n, 向き, 数列 (0/1), 成分の数 m,
    /// 名指しする成分（無ければ −1）, (状態, 値, 左の状態, 左の値, 右の状態, 右の値) × m]`。ほかの行では空
    pub fn vector_limit(&self) -> Vec<f64> {
        self.vector.as_ref().map_or_else(Vec::new, vectorlimit::VectorLimit::flatten)
    }

    /// ベクトルの極限の変数の名前（カンマ区切り）。ほかの行では空
    pub fn vector_limit_vars(&self) -> String {
        self.vector.as_ref().map_or_else(String::new, |v| v.vars.join(","))
    }

    /// ベクトルの極限の結論の文（全部の成分が有限の値に近づけば空）と、成分ごとの理由の文（改行区切り）。ほかの行では空
    pub fn vector_limit_texts(&self) -> String {
        self.vector.as_ref().map_or_else(String::new, vectorlimit::VectorLimit::texts)
    }

    /// → の左が式の極限だけの行（文書 2 の X5。[`preimage::PreimageLimit::flatten`]）: `[変数の数 n, 近づく先 × n, 向き, 判定, 値,
    /// 根拠の行き先 a, b, 行き先の数 B, (種類, 点 × n, 使う側, 状態, 値, 左の状態, 左の値, 右の状態, 右の値) × B]`。ほかの行では空
    pub fn preimage_limit(&self) -> Vec<f64> {
        self.preimage.as_ref().map_or_else(Vec::new, |p| p.0.clone())
    }

    /// → の左が式の極限の変数の名前（カンマ区切り）。ほかの行では空
    pub fn preimage_limit_vars(&self) -> String {
        self.preimage.as_ref().map_or_else(String::new, |p| p.1.clone())
    }

    /// → の左が式の極限の文（改行区切り。結論、打ち切りの知らせ、行き先ごとの文と理由）。ほかの行では空
    pub fn preimage_limit_texts(&self) -> String {
        self.preimage.as_ref().map_or_else(String::new, |p| p.2.clone())
    }

    pub fn take_limit_source_target(&mut self) -> Vec<f32> {
        self.limit.as_mut().map_or_else(Vec::new, |m| std::mem::take(&mut m.source_target))
    }

    /// 塗った丸の印（写像の行の等角でない点。文書 4 の C1）
    pub fn take_marks(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.marks)
    }
    /// 塗った丸の印のうち、初めの何個が跳びの端の ●（行の色で塗る）か
    #[wasm_bindgen(getter)]
    pub fn jump_marks(&self) -> u32 {
        self.jump_marks
    }
    /// 塗った丸の印の移した先
    pub fn take_marks_target(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.marks_target)
    }
    /// 集合の境界の数（文書 11 の BD2）: [開閉 (0 開かつ閉 / 1 開 / 2 閉 / 3 どちらでもない), 境界の長さ, そのうち V に入る分,
    /// 薄い部分の長さ, 切れ目の長さ, 白丸の数, 黒丸の数, 表示範囲の端で切れたか 0/1]。2D の領域でなければ空
    pub fn set_info(&self) -> Vec<f64> {
        self.set_info.clone()
    }
    /// 外部の塗り（文書 11 の PT0）: 領域の外（表示範囲の中）の三角形の頂点 (x, y, 0) を 3 つずつ。[`boundary_style`] の `paint` でなければ空
    pub fn take_set_outside(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.set_outside)
    }
    /// 点を調べた結果（文書 11 の PT1。[`boundary_style`] の `probe` のときだけ。無ければ空）:
    /// [p の x, y, z, 半径 ε, 距離の種類 (2 / 1 / 0), 位置 (0 内点 / 1 境界点 / 2 外点), 境界までの距離（無ければ Infinity）,
    /// p が V に入るか 0/1, 次元 2/3, 距離が近似か 0/1]
    pub fn set_probe(&self) -> Vec<f64> {
        self.set_probe.clone()
    }
    /// 球と集合の重なり B(p, ε) ∩ V（PT1。2D の不等式の領域で、点を調べるときだけ）: 三角形の頂点 (x, y, 0) を 3 つずつ
    pub fn take_set_probe_fill(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.set_probe_fill)
    }
    /// 「点を調べる」（PT1）を使える行か（2D・3D の不等式の領域）
    #[wasm_bindgen(getter)]
    pub fn probe_available(&self) -> bool {
        self.probe_available
    }
    /// 連結成分を数えた結果（文書 11 の PT2。[`boundary_style`] の `components` のときだけ。無ければ空）:
    /// [成分の数, 穴の数, 表示範囲の端で切れている成分の数, 小さすぎて数えていない部分の数, 横の升の数, 縦の升の数]。
    /// 成分ごとの色の画像は [`MeshResult::raster_info`]・[`MeshResult::take_raster`]（分類の画像。番号 0〜7 は成分、−3 はその他、NaN は集合の外）
    pub fn set_components(&self) -> Vec<f64> {
        self.set_components.clone()
    }
    /// 像集合の重なりの回数（文書 13 の MP0。[`multiplicity_style`] で頼んだ 2D の像集合だけ。無ければ空）:
    /// [最大, 像の面積, 重なりを数えた面積, 向きを付けた面積, 1 重, 2 重, 3 重, 4 重以上の面積, 重なりか（0・1）]。
    /// 個数の画像は [`MeshResult::raster_info`]・[`MeshResult::take_raster`]（種類 3。チャンネル 1 は個数、2 は写像度）。
    /// 自動のときは、重なりがあるときだけ画像を返す
    pub fn multiplicity(&self) -> Vec<f64> {
        self.multiplicity.clone()
    }
    /// 重なりの回数（MP0）を数えられる行か（2D 表示の、入力 2 つ・出力 2 つの像集合。[`multiplicity_style`] を呼んだときだけ。⚙ を出すか）
    #[wasm_bindgen(getter)]
    pub fn multiplicity_available(&self) -> bool {
        self.multiplicity_available
    }
    /// 同値類の行（文書 13 の QT0。無ければ空）: [状態（1 類・2 同値関係でない・3 反例なし（証明はできていない）・4 調べ切れていない）, 成分の数 k, a × k, 範囲の下, 上, 点の数 n, 点 × n,
    /// 区間の数 m, (下, 上) × m, 塗り分け（0 できない・1 値・2 周期）]。点・区間は実数の台だけで、範囲（画面 V の横）の中のもの
    pub fn class_info(&self) -> Vec<f64> {
        self.class_info.clone()
    }
    /// 逆関数の枝（文書 13 の MP1。[`branch_style`] で頼んだときだけ。無ければ空）:
    /// [状態, 範囲の下, 範囲の上, 行の種類, 区間の数 n, (下の端, 上の端, 向き, 端の印) × n]。範囲は画面 V（[`branch_style`]）の横か縦で、
    /// 区間はその中の部分（画面で切った端は範囲の端）。
    /// 状態は 1 求めた、2 区間が多すぎる（n は見つけた数。区間の並びは無い）、3 求められない。
    /// 行の種類は 0 関数の定義の行（範囲は横の座標）、1 `y = f⁻¹(x)` の行（範囲は縦の座標）。
    /// 向きは 1 増える・−1 減る・0 一定。端の印はビット 0 下の端を含まない・1 上の端を含まない・2 下の端が範囲の端・3 上の端が範囲の端・
    /// 4 線の明暗（0 式の色・1 暗い色。[`MeshResult::branch_parts`] と同じ）
    pub fn inverse_branches(&self) -> Vec<f64> {
        self.inverse_branches.info.clone()
    }
    /// 逆関数の枝の線（点ごとに 3 つ。線の切れ目は NaN。[`MeshResult::branch_parts`] の線を順に並べたもの）
    pub fn take_branch_lines(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.inverse_branches.lines)
    }
    /// 逆関数の枝の線の分け方: 線ごとに [最初の点の番号, 点の数, 明暗（0 式の色・1 暗い色）, 破線か（0・1）]
    pub fn branch_parts(&self) -> Vec<u32> {
        self.inverse_branches.parts.clone()
    }
    /// 逆関数の枝（MP1）を使える行か（2D 表示の、1 変数の関数の定義の行と `y = f⁻¹(x)` の行。⚙ を出すか）
    #[wasm_bindgen(getter)]
    pub fn branches_available(&self) -> bool {
        self.inverse_branches.available
    }
    /// 関係の判定（文書 13 の RL7。[`relation_style`] で頼んだ関係の定義の行だけ。判定しなければ空）:
    /// [`relation::judge::Report::flatten`] の 90 個（[台, lo, hi, 調べ終えた点の数, 組の数, (格, 理由, 証拠 6 個) × 10, 右の lo, 右の hi, 予定の点の数, 左の次元, 右の次元]）と、
    /// [左右の台が同じか（0・1）, 判定にかかった時間 ms, 前の判定を使ったか（0・1）]
    pub fn relation(&self) -> Vec<f64> {
        self.relation.info.clone()
    }
    /// 関係の定義の行か（[`relation_style`] を呼んだときだけ。⚙「関係の判定」を出すか）
    #[wasm_bindgen(getter)]
    pub fn relation_available(&self) -> bool {
        self.relation.available
    }
    /// 照らし合わせ（文書 13 の 2.3）で取り消した式の形の ✓ の記録（改行区切り。開発者向けで、画面は console に出す）。無ければ空
    pub fn relation_rejected(&self) -> String {
        self.relation.rejected.clone()
    }
    /// 有向グラフ（文書 13 の FN1）にできる行か（[`diagram_style`] を呼んだときだけ。⚙「見せ方」を出すか）
    #[wasm_bindgen(getter)]
    pub fn diagram_available(&self) -> bool {
        self.relation.diagram_available
    }
    /// 矢印図（文書 13 の FN3）にできる行か（[`diagram_style`] を呼んだときだけ。⚙「見せ方」に矢印図を出すか）:
    /// 0 できない・1 関係（2 列）・2 合成 S ∘ R（3 列）・3 像・逆像（既定の見せ方は数直線の点）
    #[wasm_bindgen(getter)]
    pub fn diagram_arrows(&self) -> u32 {
        self.relation.diagram_arrows as u32
    }
    /// 図の点の色分け（FN3。2D 表示の矢印図だけ）: 色の付いた点ごとに [横, 縦, 色分け]（1 灰色（矢印が出ない・来ない）・2 赤（2 本以上）・
    /// 3 塗った丸（像・逆像の部分集合と像））。座標は基準点を引かない値。無ければ空
    pub fn diagram_nodes(&self) -> Vec<f64> {
        self.relation.diagram_nodes.clone()
    }
    /// 図の中の札（FN1。2D 表示の有向グラフだけ）: 札ごとに [横, 縦, 外向きの横, 外向きの縦]（座標は基準点を引かない値）。無ければ空
    pub fn labels(&self) -> Vec<f64> {
        self.relation.labels.clone()
    }
    /// 札の文字（改行区切り。[`MeshResult::labels`] の 4 つずつと同じ順）
    pub fn label_texts(&self) -> String {
        self.relation.label_texts.clone()
    }
    /// 凸性（文書 13 の PO1。[`convex_style`] で頼んだ行だけ。調べなければ空）: [`relation::order::convex::Convexity::flatten`] の 17 個
    /// [種類（0 関数・1 集合）, 格, 横の最小, 最大, 縦の最小, 最大, 標本の点の数, 組の数, 端 a の横, 縦, 端 b の横, 縦, はみ出た点の横, 縦,
    /// f(はみ出た点の横), 理由（0 はみ出た・1 定義されない・2 中の点が無い）, 時間 ms]
    pub fn convex(&self) -> Vec<f64> {
        self.relation.convex.info.clone()
    }
    /// 凸か調べられる行か（2D 表示の、1 変数の関数の定義の行・2D の集合の定義の行。⚙「凸か調べる」を出すか）
    #[wasm_bindgen(getter)]
    pub fn convex_available(&self) -> bool {
        self.relation.convex.available
    }
    /// 「写像か」の色分け（文書 13 の RL8。[`relation_counts`] で頼んだ関係の行だけ。帯を出さなければ空）:
    /// [向き（0 x ごと・1 y ごと）, 下, 上, 列の数, 帯を出したか, 続きの数 m, (始め, 終わり, 個数, 確か) × m]（[`relation::judge::fibres::Counted::info`]）。
    /// 帯の画像は [`MeshResult::raster_info`]・[`MeshResult::take_raster`]（種類 3。チャンネル 1 は個数（無限 −1）、2 は確かさ）
    pub fn relation_counts(&self) -> Vec<f64> {
        self.relation.counts.info.clone()
    }
    /// 「写像か」を数えられる行か（2 つ組の関係の定義の行。[`relation_counts`] を呼んだときだけ。⚙ を出すか）
    #[wasm_bindgen(getter)]
    pub fn relation_counts_available(&self) -> bool {
        self.relation.counts.available
    }
    /// 「連結成分を数える」（PT2）を使える行か（2D の不等式の領域）
    #[wasm_bindgen(getter)]
    pub fn components_available(&self) -> bool {
        self.components_available
    }
    /// 点ごとの極限（文書 2 の X7。座標を使う極限）: [格子の点の数, 極限が無い点, 判定できない点, 近づく先が実数にならない点]
    /// （[`pointwise::Counts::flatten`]）。点ごとの極限を使わない式では空
    pub fn pointwise(&self) -> Vec<f64> {
        self.pointwise.as_ref().map_or_else(Vec::new, |c| c.flatten())
    }

    /// 座標を使う入れ子の … の行か、座標を含む ∞ の Σ・Π の行か（文書 19 の EL4・D28。画面の ⚙ に段 m（D13。[`ellipsis_style`]）を出す）
    #[wasm_bindgen(getter)]
    pub fn nest_stage_available(&self) -> bool {
        self.pointwise.as_ref().is_some_and(|c| c.nest) || self.stage_series
    }

    /// 段 m が、座標を含む ∞ の Σ・Π の m 項の部分和・部分積か（文書 19 の D28。⚙ の説明を変える。入れ子の … だけの行では偽）
    #[wasm_bindgen(getter)]
    pub fn stage_series(&self) -> bool {
        self.stage_series
    }

    /// 点の列の集積点・孤立点と、曲線の閉包（文書 11 の PT3。像集合の点の列・その閉包・曲線の閉包の行だけ。無ければ空）。
    /// 点の列（種類 1: 集合の行、2: 閉包の行）: [種類, 様子, 描いた項の数, 項の数を打ち切ったか 0/1, 次元, 集積点の数 k, (x, y, z, 集合に入るか 0/1) × k]。
    /// 様子は 0 有限集合（集積点なし）/ 1 集積点を見つけた / 2 項は遠くへ行く（集積点なし）/ 3 有限個の点を繰り返す（集積点なし）/
    /// 4 求められない / 5 見つけたほかにもあるかは求められない / 6 集積点なし。
    /// 曲線の閉包（種類 3）: [3, 0, 0, 0, 次元, 端の数 e, (加わるもの, 点 1 の x, y, z, 点 2 の x, y, z) × e]。加わるものは
    /// 1 点 / 2 線分 / 3 求められない / 4 遠くへ行く（何も足さない）/ 5 途中（≠ で抜いた所・式が連続と言えない所）に加わるものは求められない
    pub fn set_accumulation(&self) -> Vec<f64> {
        self.set_accumulation.clone()
    }
    pub fn take_holes_target(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.holes_target)
    }

    pub fn take_limit_holes_target(&mut self) -> Vec<f32> {
        if self.limit.is_some() { self.take_holes_target() } else { Vec::new() }
    }

    pub fn take_limit_point_target(&mut self) -> Vec<f32> {
        self.limit.as_mut().map_or_else(Vec::new, |m| std::mem::take(&mut m.point_target))
    }
    /// ベクトル場か（矢印・流線を鮮やかな色の対応表で塗る）
    #[wasm_bindgen(getter)]
    pub fn vivid(&self) -> bool {
        self.vivid
    }

    /// 曲率で色分けしたか（0 を中心にした発散型の色の対応表で塗る。計画 N2）
    #[wasm_bindgen(getter)]
    pub fn diverging(&self) -> bool {
        self.diverging
    }

    /// 分野ごとの見方の機能の絵（文書 25）の見出し（JSON。どの層が [`MeshResult::take_scene_data`] のどこから何個か・文・小さなグラフ・
    /// つかめる点。形は `scene.rs` の `Scene::pack`、読む側は `web/src/lib/views/scene.ts`）。絵が無ければ空
    pub fn scene_head(&self) -> String {
        self.scene.as_ref().map_or(String::new(), |s| s.head.clone())
    }

    /// 同じく、全部の数を並べた 1 本の列
    pub fn take_scene_data(&mut self) -> Vec<f32> {
        self.scene.as_mut().map_or(Vec::new(), |s| std::mem::take(&mut s.data))
    }

    /// 測地線の線（計画 N3）
    pub fn take_geodesic(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.geodesic)
    }

    /// 測地線の始点の欄の名前（カンマ区切り。使えない図形なら空）
    #[wasm_bindgen(getter)]
    pub fn geodesic_vars(&self) -> String {
        self.geodesic_vars.clone()
    }

    /// 曲率の色分けを使える図形か（画面の ⚙ に選ぶ欄を出す）
    #[wasm_bindgen(getter)]
    pub fn curvature_available(&self) -> bool {
        self.curvature_available
    }
    pub fn take_outline_dashed(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.outline.1)
    }
    /// 頂点座標（Float32Array）
    #[wasm_bindgen(getter)]
    pub fn positions(&self) -> Vec<f32> {
        self.inner.positions.clone()
    }
    /// 頂点の法線（Float32Array）
    #[wasm_bindgen(getter)]
    pub fn normals(&self) -> Vec<f32> {
        self.inner.normals.clone()
    }
    /// グラフの種類の説明（例: "z = f(x, y)", "陰関数"）
    #[wasm_bindgen(getter)]
    pub fn kind(&self) -> String {
        self.kind.clone()
    }
    /// 陽関数の値がどこでも定義されないときの理由の文（「a = 0 では、値がどこでも定義されません（…）」。#263）。
    /// 画面は「値が実数になりません」の代わりに出す。無ければ空
    #[wasm_bindgen(getter)]
    pub fn undefined_note(&self) -> String {
        self.undefined_note.clone()
    }
    /// 「…」の略記の読み方の文（LaTeX。「a_k = \frac{1}{2^{k}}\ (k = 0, 1, 2, \dots)」。文書 19 の D7）。
    /// 画面は説明の行に「読み方: …」と出す。… の無い行・読み方の無い行は空
    #[wasm_bindgen(getter)]
    pub fn ellipsis_reading(&self) -> String {
        self.ellipsis_reading.clone()
    }
    /// 時間で区切って途中で返した仕事の知らせ（「k ≤ 3.2×10⁹ まで」。`docs/plan-bugfix.md` の 2.3）。空なら全部終わった。
    /// 空でなければ値・説明は途中のもの（説明に「途中の値（k ≤ 3.2×10⁹ まで）」）。画面は「· 計算中」を出し、同じ頼みをすぐもう一度出す（覚えた所から続く）
    #[wasm_bindgen(getter)]
    pub fn unfinished(&self) -> String {
        self.unfinished.clone()
    }

    /// 図形が小さすぎて見えない・表示範囲から遠いときの文（無ければ空）
    #[wasm_bindgen(getter)]
    pub fn near_text(&self) -> String {
        self.near.as_ref().map_or_else(String::new, |n| n.0.clone())
    }

    /// 寄る先 [x, y, z, 半分の幅]（[`MeshResult::near_text`] が空なら空）
    pub fn near(&self) -> Vec<f64> {
        self.near.as_ref().map_or_else(Vec::new, |n| n.1.to_vec())
    }
    /// 頂点に掛ける 1 次式（12 個。[`MeshResult`] の transform を参照）。無ければ空
    #[wasm_bindgen(getter)]
    pub fn transform(&self) -> Vec<f64> {
        self.transform.map_or_else(Vec::new, |t| t.to_vec())
    }
    /// 媒介変数の名前（カンマ区切り）。例: "t"（曲線）, "u,v"（曲面）, ""（媒介変数表示でない）
    #[wasm_bindgen(getter)]
    pub fn params(&self) -> String {
        self.params.join(",")
    }
    /// 曲線なら true。このとき positions は線の点の列（途切れる所に NaN）で、indices は空。
    #[wasm_bindgen(getter)]
    pub fn curve(&self) -> bool {
        self.curve
    }
    /// 格子線用の座標（Float32Array、空なら頂点座標を使う）
    #[wasm_bindgen(getter)]
    pub fn grid_coords(&self) -> Vec<f32> {
        self.inner.grid_coords.clone()
    }
    /// 複素数を媒介変数にした曲面の、頂点ごとの元の値 (Re σ, Im σ)（Float32Array。ほかの図では空）。
    /// 像の同じ点に来る 2 つの頂点も、元の値で見分けられる
    #[wasm_bindgen(getter)]
    pub fn source_values(&self) -> Vec<f32> {
        self.source.as_ref().map(|s| s.vertices(&self.inner.grid_coords, 3)).unwrap_or_default()
    }
    /// この式で使われたパラメータの名前（カンマ区切り）
    #[wasm_bindgen(getter)]
    pub fn used_params(&self) -> String {
        self.used_params.join(",")
    }
    /// この式が使った定義（関数 f など。[`definitions`]）の名前（カンマ区切り）
    /// 常微分方程式の状態の成分の名前（カンマ区切り。常微分方程式でなければ空）
    #[wasm_bindgen(getter)]
    pub fn ode_states(&self) -> String {
        self.ode_states.join(",")
    }

    /// 常微分方程式の独立変数の名前（常微分方程式でなければ空）
    #[wasm_bindgen(getter)]
    pub fn ode_var(&self) -> String {
        self.ode_var.clone()
    }

    /// 常微分方程式を解いた初期時刻（常微分方程式でなければ NaN）
    #[wasm_bindgen(getter)]
    pub fn ode_t0(&self) -> f64 {
        self.ode_t0
    }

    #[wasm_bindgen(getter)]
    pub fn used_defs(&self) -> String {
        self.defs.0.join(",")
    }
    /// 定義の行（`f(x) = …`）なら、その名前（そうでなければ空）
    #[wasm_bindgen(getter)]
    pub fn def_name(&self) -> String {
        self.defs.1.clone().unwrap_or_default()
    }
    /// パラメータの定義なら、その名前（そうでなければ空）
    #[wasm_bindgen(getter)]
    pub fn param_name(&self) -> String {
        self.param.as_ref().map(|p| p.0.clone()).unwrap_or_default()
    }
    /// パラメータの値 [実部, 虚部]
    #[wasm_bindgen(getter)]
    pub fn param_value(&self) -> Vec<f64> {
        self.param.as_ref().map(|p| vec![p.1.re, p.1.im]).unwrap_or_default()
    }
    /// 回す前の形を作れる陰関数か（回転が表示中の座標どうしだけで、2D 表示でない）。そうなら、`flags` のビット 3 を付けて
    /// もう一度 [`plot`] を呼ぶと、回す前の形だけを作る（`take_shape`）
    #[wasm_bindgen(getter)]
    pub fn local_available(&self) -> bool {
        self.local_available
    }
    /// 媒介変数表示なら、回転・射影する前の形を取り出す（取り出せるのは1回だけ）。
    /// 回転・表示する軸・表示範囲だけが変わったときは、これの `project` で描き直せる
    pub fn take_shape(&mut self) -> Option<Shape> {
        let (inner, local) = match (self.shape.take(), self.local.take()) {
            (Some(sh), _) => (Some(sh), None),
            (None, Some(l)) => (None, Some(l)),
            (None, None) => return None,
        };
        let explicit_used = match &local {
            Some((_, used)) => Some(used.clone()),
            None => self.explicit_used.clone(),
        };
        Some(Shape {
            source: self.source.clone(),
            inner: std::cell::RefCell::new(inner),
            source_holes: std::mem::take(&mut self.source_holes),
            source_dashed: std::mem::take(&mut self.source_dashed),
            local: local.map(|l| l.0),
            flat: self.flat,
            flat_slice: self.flat_slice,
            explicit_used,
            kind: self.kind.clone(),
            undefined_note: self.undefined_note.clone(),
            ellipsis_reading: self.ellipsis_reading.clone(),
            params: self.params.clone(),
            curve: self.shape_curve,
            used_params: self.used_params.clone(),
            coord: self.coord.clone(),
            gpu3d: self.gpu3d.clone(),
            values: self.values.clone(),
            ddir: self.ddir.clone(),
            contour: self.contour.clone(),
            topology: self.topology.clone(),
            topology_available: self.topology_available,
            dimension: self.dimension.clone(),
            knot_available: self.knot_available,
            knot_gap: self.knot_gap,
            riemann_available: self.riemann_available,
            riemann: self.riemann.clone(),
            apparent_note: self.apparent_note.clone(),
            value_range: self.value_range,
        })
    }
    /// 媒介変数表示の立体（閉じた面で、外向きにそろっている）なら true
    #[wasm_bindgen(getter)]
    pub fn solid(&self) -> bool {
        self.solid
    }
    /// 陰関数・範囲で重ねた立体なら、切り口のふたを作るための中身を取り出す（取り出せるのは1回だけ）
    pub fn take_field(&mut self) -> Option<CapSource> {
        let origin = self.origin;
        self.field.take().map(|(inner, dom)| CapSource { inner, solids: Vec::new(), dom, origin })
    }
    /// f32 の座標の配列（頂点・線・点）が引いた基準点 [横, 奥, 縦]（文書 3 の K0）。描画側は、この分だけずらして置く。
    /// f64 の配列（注目する点・画像の範囲・GPU の 1 次式）は引いていない。ふつうの表示範囲では [0, 0, 0]
    pub fn origin(&self) -> Vec<f64> {
        self.origin.to_vec()
    }
    /// 複素数の色分け: 頂点ごとの (Re w / |w|, Im w / |w|, log₂|w|)（Float32Array、空なら単色）
    #[wasm_bindgen(getter)]
    pub fn complex_values(&self) -> Vec<f32> {
        self.inner.complex.clone()
    }
    /// 三角形の頂点番号（Uint32Array）
    #[wasm_bindgen(getter)]
    pub fn indices(&self) -> Vec<u32> {
        self.inner.indices.clone()
    }
    /// 粗い版の三角形の頂点番号（Uint32Array）。視点を動かしている間に描く。空なら、そのまま描く
    #[wasm_bindgen(getter)]
    pub fn lod_indices(&self) -> Vec<u32> {
        self.inner.lod.clone()
    }
    // ---- 配列を取り出す（取り出せるのは1回だけ。取り出した後の getter は空を返す）----
    // getter は Rust 側で clone() してから JavaScript の配列に写すのでコピーが2回になる。
    // こちらは Rust 側の配列をそのまま渡すので、コピーは JavaScript の配列に写す1回だけ

    /// 自分の頂点を持つ粗い版（陰関数）があるか
    #[wasm_bindgen(getter)]
    pub fn has_lod_mesh(&self) -> bool {
        self.inner.lod_mesh.is_some()
    }
    /// 自分の頂点を持つ粗い版の、頂点ごとの色分けの値（complex）を取り出す（無い・色分けしないなら空）
    pub fn take_lod_complex_values(&mut self) -> Vec<f32> {
        self.inner.lod_mesh.as_mut().map(|m| std::mem::take(&mut m.complex)).unwrap_or_default()
    }
    /// 自分の頂点を持つ粗い版の頂点座標を取り出す（無ければ空）
    pub fn take_lod_positions(&mut self) -> Vec<f32> {
        self.inner.lod_mesh.as_mut().map(|m| std::mem::take(&mut m.positions)).unwrap_or_default()
    }
    /// 自分の頂点を持つ粗い版の法線を取り出す（無ければ空）
    pub fn take_lod_normals(&mut self) -> Vec<f32> {
        self.inner.lod_mesh.as_mut().map(|m| std::mem::take(&mut m.normals)).unwrap_or_default()
    }
    /// 自分の頂点を持つ粗い版の三角形を取り出す（無ければ空）
    pub fn take_lod_mesh_indices(&mut self) -> Vec<u32> {
        self.inner.lod_mesh.as_mut().map(|m| std::mem::take(&mut m.indices)).unwrap_or_default()
    }

    /// 頂点座標を取り出す（Float32Array）
    pub fn take_positions(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.inner.positions)
    }
    /// 頂点の法線を取り出す（Float32Array）
    pub fn take_normals(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.inner.normals)
    }
    /// 三角形の頂点番号を取り出す（Uint32Array）
    pub fn take_indices(&mut self) -> Vec<u32> {
        std::mem::take(&mut self.inner.indices)
    }
    /// 粗い版の三角形の頂点番号を取り出す（Uint32Array）
    pub fn take_lod_indices(&mut self) -> Vec<u32> {
        std::mem::take(&mut self.inner.lod)
    }
    /// 格子線用の座標を取り出す（Float32Array）
    pub fn take_grid_coords(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.inner.grid_coords)
    }
    /// 複素数の色分けの値を取り出す（Float32Array）
    pub fn take_complex_values(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.inner.complex)
    }
    /// かかった時間の内訳 [式の計算 ms, メッシュ ms, 粗い版 ms, 計算した点の数,
    /// 陰関数なら部分ごとの時間 × 4]（`mesh::Stats` を参照）
    #[wasm_bindgen(getter)]
    pub fn stats(&self) -> Vec<f64> {
        let s = self.inner.stats;
        let mut v = vec![s.eval_ms, s.mesh_ms, s.lod_ms, s.points];
        v.extend_from_slice(&s.phases);
        v
    }
}

/// `start` から計った時間の内訳を `mesh.stats` に入れる。`lod_start` 〜 `end` が粗い版を作った時間。
/// 式の計算の時間は、`start` の時点で `timing::reset` してから集めたもの
fn record_stats(mesh: &mut mesh::Mesh, start: f64, lod_start: f64, end: f64) {
    let (eval_ms, points) = timing::take();
    let phases = mesh.stats.phases;
    mesh.stats = mesh::Stats { eval_ms, mesh_ms: (lod_start - start - eval_ms).max(0.0), lod_ms: end - lod_start, points, phases };
}

/// 座標系の格子（座標曲線。計画 9 章の S39）。`map`・`names` は [`coord_system`] と同じ、`ranges` は作る範囲
/// [x の最小, 最大, y …, z …]、`param_names`・`param_values` は [`plot`] と同じパラメータ。`lines` は範囲を何等分した所に線を引くか、
/// `faces` は線を引く面（ビット a: 座標 a が範囲の最小の面）、`flat` は 2D 表示（縦の座標 0 の平面に引く）。
/// 結果は曲線: `take_positions` が元の位置（座標の値）、`take_target` が座標系で移した先。描画側が移行の値で混ぜる
#[wasm_bindgen]
#[allow(clippy::too_many_arguments)]
pub fn coord_grid(
    map: &str,
    names: &str,
    ranges: &[f64],
    param_names: &str,
    param_values: &[f64],
    lines: u32,
    faces: u32,
    flat: bool,
) -> Result<MeshResult, JsError> {
    let names_v: Vec<String> = names.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
    let pn: Vec<&str> = param_names.split(',').filter(|s| !s.is_empty()).collect();
    if ranges.len() != 6 || param_values.len() != 2 * pn.len() {
        return Err(JsError::new("内部エラー: 座標系の格子の指定が合っていません"));
    }
    let consts: eval::Params =
        pn.iter().enumerate().map(|(k, n)| (n.to_string(), num_complex::Complex64::new(param_values[2 * k], param_values[2 * k + 1]))).collect_tree();
    let mut space = equation::Space::standard();
    space.coord_names = <[String; 3]>::try_from(names_v).ok();
    // 座標系の式は、定義した行列・関数を使える（[`definitions`]）
    let _defs = take_definitions(&consts);
    let c = equation::compile_coord_map(map, &consts, &space).map_err(|e| JsError::new(&e))?;
    let dom = mesh::Domain { lo: [ranges[0], ranges[2], ranges[4]], hi: [ranges[1], ranges[3], ranges[5]] };
    let mut positions = coords::grid_lines(dom, lines as usize, faces, flat);
    let target = c.apply_line(&mut positions, flat);
    let inner = mesh::Mesh { positions, target, ..Default::default() };
    Ok(MeshResult {
        source: None,
        scene: None,
        locus: LocusMesh::default(),
        unfinished: String::new(),
        near: None,
        inner,
        origin: [0.0; 3],
        kind: String::new(),
        undefined_note: String::new(),
        ellipsis_reading: String::new(),
        params: Vec::new(),
        curve: true,
        shape_curve: true,
        used_params: Vec::new(),
        param: None,
        local_available: false,
        shape: None,
        explicit_used: None,
        local: None,
        transform: None,
        field: None,
        solid: false,
        flat,
        flat_slice: false,
        uses_vertical: false,
        outline: Default::default(),
        outline_values: Vec::new(),
        vector_arrows: false,
        vivid: false,
        diverging: false,
        curvature_available: false,
        geodesic: Vec::new(),
        geodesic_vars: String::new(),
        outline_target: Default::default(),
        extra: Vec::new(),
        extra_target: Vec::new(),
        coord: None,
        value_range: None,
        value_paint: false,
        value_sign: 0,
        slice_area: Vec::new(),
        slice_volume: None,
        volume: None,
        volume_edge: Vec::new(),
        volume_box: Vec::new(),
        defs: Default::default(),
        gpu2d: None,
        gpu3d: None,
        class_info: Vec::new(),
        raster: None,
        fractal: None,
        fractal3d: Vec::new(),
        tiling: None,
        linear: None,
        quadratic_axes: Default::default(),
        values: Vec::new(),
        ddir: None,
        contour: None,
        topology: Vec::new(),
        topology_available: false,
        dimension: Dimension::default(),
        knot_available: false,
        knot_gap: 0.0,
        knot_lines: Vec::new(),
        riemann_available: 0,
        riemann: Vec::new(),
        gpu_reason: String::new(),
        ode_states: Vec::new(),
        ode_var: String::new(),
        ode_t0: f64::NAN,
        holes: Vec::new(),
        holes_target: Vec::new(),
        marks: Vec::new(),
        marks_target: Vec::new(),
        jump_marks: 0,
        source_holes: Vec::new(),
        source_dashed: Vec::new(),
        limit: None,
        set_info: Vec::new(),
        set_outside: Vec::new(),
        set_probe: Vec::new(),
        set_probe_fill: Vec::new(),
        probe_available: false,
        set_components: Vec::new(),
        multiplicity: Vec::new(),
        multiplicity_available: false,
        inverse_branches: Box::default(),
        relation: Box::default(),
        components_available: false,
        pointwise: None,
        stage_series: false,
        set_accumulation: Vec::new(),
        multi: None,
        vector: None,
        vector_source: Vec::new(),
        preimage: None,
        apparent_note: String::new(),
    })
}

/// 式に誤りがないかだけを調べる。誤りがあればその説明を投げる。
#[wasm_bindgen]
pub fn check_expression(source: &str) -> Result<(), JsError> {
    let (_defs, source) = take_definitions_of(&eval::Params::new(), source).map_err(|e| JsError::new(&e))?;
    equation::compile(&source).map(|_| ()).map_err(|e| JsError::new(&e))
}

/// 変数を含まない式の値を計算する（媒介変数の範囲の入力用）。例: "2pi" → 6.283...
#[wasm_bindgen]
pub fn eval_constant(source: &str) -> Result<f64, JsError> {
    equation::eval_constant(source).map_err(|e| JsError::new(&e))
}

/// 面の式の欄（文書 10 の SL10・D17）: 1 次式の面 a·p = d の係数 [a_1, a_2, a_3, d]。`names` は表示中の 3 つの座標の名前
/// （カンマ区切り。設定の軸の順で、巡回させる前）。1 次式でない・係数がすべて 0・パラメータを使う式は Err（文は欄の下に出す）
#[wasm_bindgen]
pub fn plane_of(source: &str, names: &str) -> Result<Vec<f64>, JsError> {
    let ns: Vec<String> = names.split(',').map(|s| s.trim().to_string()).collect();
    let [a, b, c] = ns.as_slice() else { return Err(JsError::new("内部エラー: 座標の名前は 3 つです")) };
    equation::plane_of(source, &[a.clone(), b.clone(), c.clone()]).map(|v| v.to_vec()).map_err(|e| JsError::new(&e))
}

/// 画面のスレッドで使う [`eval_range`]: 項の多い Σ などは、持ち時間で止めて誤りを返す（ページが止まらないように）
#[wasm_bindgen]
pub fn eval_range_now(source: &str, param_names: &str, param_values: &[f64]) -> Result<f64, JsError> {
    let _slice = timing::begin_slice();
    eval_range(source, param_names, param_values)
}

/// パラメータを使ってよい式の値（媒介変数の範囲 0 ≤ t ≤ b など）。
/// 戻り値は [値]。使ったパラメータの名前は `last_used_params` で取り出す
#[wasm_bindgen]
pub fn eval_range(source: &str, param_names: &str, param_values: &[f64]) -> Result<f64, JsError> {
    let names: Vec<&str> = param_names.split(',').filter(|s| !s.is_empty()).collect();
    if param_values.len() != names.len() * 2 {
        return Err(JsError::new("内部エラー: パラメータの数が違います"));
    }
    let consts: eval::Params = names
        .iter()
        .enumerate()
        .map(|(k, n)| (n.to_string(), num_complex::Complex64::new(param_values[2 * k], param_values[2 * k + 1])))
        .collect_tree();
    // 0・2π のような数だけの端は、定義を読まずに決まる（描く行ごとに何度も呼ばれる）
    if let Some(v) = DEFINITIONS.with(|d| plain_numbers::value(source, &d.borrow())) {
        DEFINITIONS.with(|d| d.borrow_mut().clear());
        LAST_USED.with(|u| u.borrow_mut().clear());
        LAST_USED_DEFS.with(|u| u.borrow_mut().clear());
        return Ok(v);
    }
    let (_defs, source) = take_definitions_of(&consts, source).map_err(|e| JsError::new(&e))?;
    let (v, mut used) = equation::eval_constant_with(&source, &consts).map_err(|e| JsError::new(&e))?;
    for p in expand::used_params() {
        if !used.contains(&p) {
            used.push(p);
        }
    }
    LAST_USED.with(|u| *u.borrow_mut() = used.join(","));
    LAST_USED_DEFS.with(|u| *u.borrow_mut() = expand::used().join(","));
    Ok(v)
}

/// 線形写像の行 `@linear(…)` の鍵だけを今のパラメータで作り直す（文書 18 の PP8）。小窓の点を追従・ドラッグで動かしている間、
/// 画面のスレッドで呼び、部品は前の返事のまま鍵だけを替える（行の計算を頼まない）。定義は [`definitions`] で先に渡す。
/// 戻り値は [鍵の数 m, 鍵（[`MeshResult::linear_keys`] と同じ並び）の m 個, 道の数 t, 回転として動かす道の数（`linear_turns`）の t 個,
/// 潰れる s の数 c, 潰れる s（`linear_collapse`）の c 個]
#[wasm_bindgen]
pub fn linear_keys_now(source: &str, param_names: &str, param_values: &[f64], staged: bool) -> Result<Vec<f64>, JsError> {
    let names: Vec<&str> = param_names.split(',').filter(|s| !s.is_empty()).collect();
    if param_values.len() != names.len() * 2 {
        return Err(JsError::new("内部エラー: パラメータの数が違います"));
    }
    let consts: eval::Params = names
        .iter()
        .enumerate()
        .map(|(k, n)| (n.to_string(), num_complex::Complex64::new(param_values[2 * k], param_values[2 * k + 1])))
        .collect_tree();
    let _slice = timing::begin_slice();
    let (_defs, source) = take_definitions_of(&consts, source).map_err(|e| JsError::new(&e))?;
    linear_keys_of(&source, &consts, staged).map_err(|e| JsError::new(&e))
}

/// [`linear_keys_now`] の中身（テストから呼ぶ。定義は入れてあるものを使う）
#[doc(hidden)]
pub fn linear_keys_of(source: &str, params: &eval::Params, staged: bool) -> Result<Vec<f64>, String> {
    let map = equation::linear_map_of(source, params, staged)?;
    let a = linear_map::analyze(&linear_map::product(&map));
    let keys = linear_map::flat_keys(&map);
    let turns = linear_map::flat_turns(&map);
    let collapse = linear_map::collapse_for(&map, &a);
    let mut out = Vec::with_capacity(3 + keys.len() + turns.len() + collapse.len());
    for part in [keys, turns, collapse] {
        out.push(part.len() as f64);
        out.extend(part);
    }
    Ok(out)
}

// ---- 押した点を式の上へ戻す・ドラッグの取っ手（文書 6 の N4）----

thread_local! {
    /// 直前の [`pick_onto`] で戻した点の媒介変数の名前（カンマ区切り）
    static PICK_VARS: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

/// [`pick_onto`]・[`drag_handles`] の表示の設定を作って `f` に渡す（定義は [`definitions`] で先に渡す）
#[allow(clippy::too_many_arguments)]
fn with_pick_setting<R>(
    param_names: &str,
    param_values: &[f64],
    range_names: &str,
    ranges: &[f64],
    dims: u32,
    axes: &[u32],
    slice: &[f64],
    rotation: &[f64],
    center: &[f64],
    perspective: f64,
    flat: bool,
    size: f64,
    source: &str,
    f: impl FnOnce(&pick::Setting, &str) -> R,
) -> Option<R> {
    let n = dims as usize;
    let split = |s: &str| -> Vec<String> { s.split(',').filter(|s| !s.is_empty()).map(String::from).collect() };
    let names = split(param_names);
    let rnames = split(range_names);
    if n < 3
        || axes.len() != 3
        || axes.iter().any(|&a| a as usize >= n)
        || slice.len() != n
        || param_values.len() != 2 * names.len()
        || ranges.len() != 2 * rnames.len()
        || !many_axes::rotation_fits(n, rotation)
        || center.len() != equation::rot_dims(n)
    {
        return None;
    }
    let consts: eval::Params = names
        .iter()
        .enumerate()
        .map(|(k, name)| (name.clone(), num_complex::Complex64::new(param_values[2 * k], param_values[2 * k + 1])))
        .collect_tree();
    let mut space = equation::Space::basic(n, [axes[0] as usize, axes[1] as usize, axes[2] as usize], slice.to_vec());
    space.rotation = rotation.to_vec();
    space.center = center.to_vec();
    equation::set_flat_view(flat);
    // 画面のスレッドで呼ぶので、項の多い Σ などは持ち時間で止める（ページが止まらないように）
    let _slice = timing::begin_slice();
    let (_defs, source) = take_definitions_of(&consts, source).ok()?;
    let range = |name: &str| {
        if let Some(r) = expand::param_range(name) {
            return r;
        }
        rnames.iter().position(|m| m == name).map_or((0.0, std::f64::consts::TAU), |k| (ranges[2 * k], ranges[2 * k + 1]))
    };
    let setting = pick::Setting { params: &consts, space: &space, view: space.view(perspective), flat, size, range: &range };
    Some(f(&setting, &source))
}

/// 押した点 p（表示中の座標）を、`source` の図形（陰関数・媒介変数の曲線と曲面・軌跡）の上の正確な点に戻す（文書 6 の N4）。
/// 戻り値は [x, y, z, 種類, 媒介変数の値…]（種類 0: 陰関数、1: 曲線（t）、2: 曲面（u, v））。戻せなければ空。
/// 媒介変数の名前は [`pick_vars`]。`tol` は寄せた点を使う、押した点からの距離の上限（画面の 3 画素ほど）。
/// 定義は先に [`definitions`] で渡す。1 点だけの計算なので、画面のスレッドの WASM から呼ぶ
#[wasm_bindgen]
#[allow(clippy::too_many_arguments)]
pub fn pick_onto(
    source: &str,
    param_names: &str,
    param_values: &[f64],
    range_names: &str,
    ranges: &[f64],
    dims: u32,
    axes: &[u32],
    slice: &[f64],
    rotation: &[f64],
    center: &[f64],
    perspective: f64,
    flat: bool,
    size: f64,
    p: &[f64],
    tol: f64,
) -> Vec<f64> {
    PICK_VARS.with(|v| v.borrow_mut().clear());
    let Ok(p) = <[f64; 3]>::try_from(p) else { return Vec::new() };
    let found = with_pick_setting(param_names, param_values, range_names, ranges, dims, axes, slice, rotation, center, perspective, flat, size, source, |s, source| {
        pick::onto(source, s, p, tol)
    });
    let Some(Ok(Some((q, kind, vars)))) = found else { return Vec::new() };
    // 複素数の媒介変数（declare/source.rs）は、元の文字の値で返す
    let given = match kind {
        pick::Onto::Implicit => Vec::new(),
        pick::Onto::Curve { t } => vec![t],
        pick::Onto::Surface { u, v } => vec![u, v],
    };
    if let Some((names, values)) = declare::source::original(&vars, &given) {
        PICK_VARS.with(|v| *v.borrow_mut() = names.join(","));
        return q.into_iter().chain([given.len() as f64]).chain(values).collect();
    }
    PICK_VARS.with(|v| *v.borrow_mut() = vars.join(","));
    let mut out = q.to_vec();
    match kind {
        pick::Onto::Implicit => out.push(0.0),
        pick::Onto::Curve { t } => out.extend([1.0, t]),
        pick::Onto::Surface { u, v } => out.extend([2.0, u, v]),
    }
    out
}

/// 4 次元以上の空間から見た図の、押した画面の点 `p` に重なっている元の点（[`nd_fiber`]。JSON）。引数は [`pick_onto`] と同じで、
/// 世界の見方は先に [`nd_world`] で渡す。調べられない図形なら空
#[wasm_bindgen]
#[allow(clippy::too_many_arguments)]
pub fn nd_origins(
    source: &str,
    param_names: &str,
    param_values: &[f64],
    range_names: &str,
    ranges: &[f64],
    dims: u32,
    axes: &[u32],
    slice: &[f64],
    rotation: &[f64],
    center: &[f64],
    perspective: f64,
    flat: bool,
    size: f64,
    p: &[f64],
    tol: f64,
) -> String {
    let Ok(p) = <[f64; 3]>::try_from(p) else { return String::new() };
    with_pick_setting(param_names, param_values, range_names, ranges, dims, axes, slice, rotation, center, perspective, flat, size, source, |s, source| {
        nd_fiber::origins(source, s, p, tol).map(|o| nd_fiber::json(&o, s)).ok()
    })
    .flatten()
    .unwrap_or_default()
}

/// 直前の [`nd_origins`] の答え（番号 `id`）の式の値を、元の点の全体の上の点（`free` の座標の値の組）で。番号が古ければ空
#[wasm_bindgen]
pub fn nd_fiber_values(id: u32, ts: &[f64]) -> Vec<f64> {
    nd_fiber::values(id, ts)
}

/// 直前の [`pick_onto`] で戻した点の媒介変数の名前（カンマ区切り。陰関数なら空）
#[wasm_bindgen]
pub fn pick_vars() -> String {
    PICK_VARS.with(|v| v.borrow().clone())
}

/// 行のドラッグの取っ手（文書 6 の N4・D5。点の行・点の定義の行・軌跡の今の点）。形は [`locus::encode_handles`]。
/// `slider_names`・`slider_ranges` はスライダーの名前と [最小, 最大]。定義は先に [`definitions`] で渡す
#[wasm_bindgen]
#[allow(clippy::too_many_arguments)]
pub fn drag_handles(
    source: &str,
    param_names: &str,
    param_values: &[f64],
    slider_names: &str,
    slider_ranges: &[f64],
    range_names: &str,
    ranges: &[f64],
    dims: u32,
    axes: &[u32],
    slice: &[f64],
    rotation: &[f64],
    center: &[f64],
    perspective: f64,
    flat: bool,
    size: f64,
) -> Vec<f64> {
    let names: Vec<&str> = slider_names.split(',').filter(|s| !s.is_empty()).collect();
    if slider_ranges.len() != 2 * names.len() {
        return Vec::new();
    }
    let sliders: Vec<(String, f64, f64)> = names.iter().enumerate().map(|(k, n)| (n.to_string(), slider_ranges[2 * k], slider_ranges[2 * k + 1])).collect();
    let found = with_pick_setting(param_names, param_values, range_names, ranges, dims, axes, slice, rotation, center, perspective, flat, size, source, |s, source| {
        locus::handles_of(source, s, &sliders)
    });
    match found {
        Some(Ok(h)) => locus::encode_handles(&h, &sliders),
        _ => Vec::new(),
    }
}

thread_local! {
    static LAST_USED: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
    /// 直前の [`eval_range`] で使った定義の名前（[`last_used_defs`]）
    static LAST_USED_DEFS: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
    /// 次の [`plot`]・[`check_expression`]・[`eval_range`] だけに効く、定義の行（[`definitions`]）
    static DEFINITIONS: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

/// 次の [`plot`]・[`check_expression`]・[`eval_range`] で使う定義（その 1 回だけ。計画 `docs/plan-math-notation.md` の M0）。
/// `src` は式の一覧の行（計算エンジン用の文字列）を `\n` でつないだもの。定義の行（`f(x) = …`・`h = f + g`）だけが使われ、
/// ほかの行は無視される。呼ばなければ定義なし
#[wasm_bindgen]
pub fn definitions(src: &str) {
    DEFINITIONS.with(|d| *d.borrow_mut() = src.to_string());
}

/// 式で書いたままのスライダーの行（`a=sqrt(2)`。改行区切り）。次に呼ぶまで効く。文の真偽・所属は、小数の値でなくこの式から決める（文書 33 の TI6）
#[wasm_bindgen]
pub fn written_sliders(rows: &str) {
    exact::convert::set_written(rows);
}

/// [`definitions`] で渡された定義を取り出して入れる（戻り値を捨てるまで）
fn take_definitions(params: &eval::Params) -> expand::Installed {
    take_definitions_for(params, &mut []).unwrap_or_else(|_| expand::install(expand::Defs::default()))
}

/// [`take_definitions`] と同じで、これから読む行の文 `rows` の、一般の定義の呼び出しも書き換える（文書 29。[`generic::open`]）
fn take_definitions_for(params: &eval::Params, rows: &mut [String]) -> Result<expand::Installed, String> {
    let src = DEFINITIONS.with(|d| std::mem::take(&mut *d.borrow_mut()));
    // ⚙「ブール代数として読む」の定義の行（`@boolean(F(A,B) = …)`。文書 9 の BL6）
    exact::bool_notation::set_defs(&src);
    generic::install(&src, rows, params)
}

/// 行の文 1 つの [`take_definitions_for`]
fn take_definitions_of(params: &eval::Params, source: &str) -> Result<(expand::Installed, String), String> {
    let mut rows = [source.to_string()];
    let defs = take_definitions_for(params, &mut rows)?;
    let [source] = rows;
    Ok((defs, source))
}

/// 直前の `eval_range` で使った定義の名前（カンマ区切り。範囲の式 [0, f(2)] の f。定義が変わったら描き直すため。#191 #208）
#[wasm_bindgen]
pub fn last_used_defs() -> String {
    LAST_USED_DEFS.with(|u| u.borrow().clone())
}

/// 厳密値の道の結果（計画 `docs/plan-exact-core.md` の EX5。画面では厳密値の Worker が呼ぶ）
#[wasm_bindgen]
#[derive(Default)]
pub struct ExactResult {
    status: u8,
    latex: String,
    input_latex: String,
    engine: String,
    approx: Vec<f64>,
    digits: String,
    reason: String,
    decimal: bool,
    work: f64,
    equation: bool,
    add_row: bool,
    ode_plot: String,
    logic: String,
    polar: String,
    notes: String,
}

#[wasm_bindgen]
impl ExactResult {
    /// 答えの極形式（LaTeX。$\sqrt{2}e^{\frac{\pi}{4}i}$。値が実数でなく、偏角が π の有理数倍のときだけ。無ければ空。
    /// 画面は近似値の横に出す。文書 8 の区切りで利用者が決めた 8）
    pub fn polar(&self) -> String {
        self.polar.clone()
    }
    /// 示した理由の文（[`exact::Report::notes`] を改行でつないだもの。`$…$` の中は LaTeX。極限のはさみうち。
    /// 画面は厳密値の下に 1 行で出す。文書 8 の区切りで利用者が決めた 12）
    pub fn notes(&self) -> String {
        self.notes.clone()
    }
    /// 方程式の行の解（`latex` は `x = …` の形）
    pub fn equation(&self) -> bool {
        self.equation
    }
    /// 方程式の行の答えでも「行に追加」を出す（常微分方程式の解。文書 8 の OD0）
    pub fn add_row(&self) -> bool {
        self.add_row
    }
    /// 常微分方程式の行の、描き替えに使う陽の形の特殊解（[`exact::ode::plot_spec`] の形。無ければ空。文書 8 の OD2）。
    /// 画面は描く頼みにそのまま付ける（[`ode_exact`]）
    pub fn ode_plot(&self) -> String {
        self.ode_plot.clone()
    }
    /// 0: 見つからない、1: 見つかった、2: 推定、3: 存在しない、4: 照らし合わせで捨てた
    pub fn status(&self) -> u8 {
        self.status
    }
    /// 画面に出す LaTeX
    pub fn latex(&self) -> String {
        self.latex.clone()
    }
    /// 行として読める LaTeX（「行に追加」）
    pub fn input_latex(&self) -> String {
        self.input_latex.clone()
    }
    pub fn engine(&self) -> String {
        self.engine.clone()
    }
    /// 答えの値（実部, 虚部）。無ければ空
    pub fn approx(&self) -> Vec<f64> {
        self.approx.clone()
    }
    /// 答えの値の 10 進 50 桁（無ければ空）
    pub fn digits(&self) -> String {
        self.digits.clone()
    }
    /// 見つからない・存在しない理由
    pub fn reason(&self) -> String {
        self.reason.clone()
    }
    /// 入力に小数があった
    pub fn decimal(&self) -> bool {
        self.decimal
    }
    /// 使った仕事の量
    pub fn work(&self) -> f64 {
        self.work
    }
    /// 論理式の行の「詳しく」の欄（真理値表と形の一覧の JSON。[`exact::logic_json::encode`]。無ければ空。文書 9 の BL2）
    pub fn logic(&self) -> String {
        self.logic.clone()
    }
}

/// 式の厳密値を求める（計画 `docs/plan-exact-core.md` の EX5）。`defs` は [`definitions`] と同じ行の一覧、
/// `names` はスライダーの名前（カンマ区切り）、`values` はその値（実部と虚部の組を順に）、`written` は式で書いたスライダーの行
/// （`a=pi/3`。改行区切り。文書 33 の TI6）。`budget` は仕事の量の上限（0 なら既定）
#[wasm_bindgen]
pub fn exact_eval(source: &str, defs: &str, names: &str, values: &[f64], written: &str, budget: f64) -> ExactResult {
    let mut params = eval::Params::new();
    for (k, name) in names.split(',').filter(|n| !n.is_empty()).enumerate() {
        let (re, im) = (values.get(2 * k).copied().unwrap_or(0.0), values.get(2 * k + 1).copied().unwrap_or(0.0));
        params.insert(name.to_string(), num_complex::Complex64::new(re, im));
    }
    let mut rows = [source.to_string()];
    needed_rows::mention(written);
    let installed = generic::install(defs, &mut rows, &params);
    exact::bool_notation::set_defs(defs);
    exact::convert::set_written(written);
    let limit = if budget > 0.0 { budget as u64 } else { exact::DEFAULT_WORK };
    let r = match &installed {
        // x ∈ ℝ^n のある一覧の |x| = 1 は、球面の式。数の方程式として解かない（前は「x = ±1」と出た）
        Ok(_) if numbered::reads(&rows[0], &params) => return ExactResult { status: 0, reason: "x は座標のベクトルです".into(), ..Default::default() },
        // 宣言 (z,w)∈ℂ² の行と、それで実の座標に書き直した行
        Ok(_) if declare::reads(&rows[0]) => return ExactResult { status: 0, reason: "変数の宣言を使う行です".into(), ..Default::default() },
        Ok(_) => exact::evaluate_with(&rows[0], &params, limit),
        Err(e) => return ExactResult { status: 4, reason: e.clone(), ..Default::default() },
    };
    let (status, reason) = match &r.outcome {
        exact::Outcome::NotFound(s) => (0, s.clone()),
        exact::Outcome::Found(_) => (1, String::new()),
        exact::Outcome::Guess(_) => (2, String::new()),
        exact::Outcome::NotExist(s) => (3, s.clone()),
        exact::Outcome::Rejected(s) => (4, s.clone()),
    };
    let polar = match &r.outcome {
        exact::Outcome::Found(t) if !r.equation => {
            exact::complex::polar_latex(t, &exact::latex::Style { decimal: r.decimal, input: false }).unwrap_or_default()
        }
        _ => String::new(),
    };
    ExactResult {
        status,
        latex: r.latex,
        input_latex: r.input_latex,
        engine: r.engine,
        approx: r.approx.map(|(a, b)| vec![a, b]).unwrap_or_default(),
        digits: r.digits.unwrap_or_default(),
        reason,
        decimal: r.decimal,
        work: r.work as f64,
        equation: r.equation,
        add_row: r.add_row,
        ode_plot: r.ode_plot.clone(),
        logic: r.logic.clone().unwrap_or_default(),
        polar,
        notes: r.notes.join("\n"),
    }
}

/// 直前の `eval_range` で使ったパラメータの名前（カンマ区切り）
#[wasm_bindgen]
pub fn last_used_params() -> String {
    LAST_USED.with(|u| u.borrow().clone())
}

/// 誤り「変数 'first' はここでは使えません」の式で、決めていない名前の全部（カンマ区切り。最初は `first`。BF23）。
/// 画面は、誤りの文から最初の名前を読み、この関数でほかの名前も知って、名前ごとに「a のスライダーを追加」を出す。
/// 同じスレッドの、新しいコンパイルの分から探す（[`plot`]・[`eval_range`] の誤りを受け取った直後に呼ぶ）
#[wasm_bindgen]
pub fn missing_names(first: &str) -> String {
    eval::unknown_names(first).join(",")
}

/// [`plot`] の `flags` のビット 0: 形が急に変わる所を細かくしない
const FLAG_NO_REFINE: u32 = 1;
/// [`plot`] の `flags` のビット 3: 陰関数の、回す前の形だけを作る
const FLAG_LOCAL: u32 = 8;
/// [`plot`] の `flags` のビット 1: 陰関数で、格子より小さい図形を念入りに探す（遅くなる）
const FLAG_THOROUGH: u32 = 2;
/// [`plot`] の `flags` のビット 2: 媒介変数が 3 つ以上の図形を、辺だけで描く
const FLAG_EDGES: u32 = 4;
/// [`plot`] の `flags` のビット 15: 媒介変数が 4 つの図形を、像の外側の境界だけで描く（文書 16 の AC1。辺だけ（ビット 2）が優先）
const FLAG_OUTLINE: u32 = 1 << 15;
/// [`plot`] の `flags` のビット 16: 次元 4・媒介変数 3 つか 4 つの図形を、隠れた座標（w）のスライダーの値で切った断面で描く
/// （文書 16 の AC4。ビット 15 と両方なら断面。次元が 4 でなければ外側の境界）
const FLAG_SECTION: u32 = 1 << 16;
const FLAG_SEQUENCE_TABLE: u32 = 32;
/// ビット 13: 曲面の位相（χ・縁・向き付け）を測る（文書 1 の U0。計画のビット 8 は、計画を書く前から 2 段階の表示の粗い版が使っていた）
const FLAG_TOPOLOGY: u32 = 8192;
/// ビット 9: 像集合 {(x, y, z, f) | 条件} の最後の成分 f を、座標ではなく点の色の値にする（積分の図。[`set_image::set_value_color`]）
const FLAG_VALUE_COLOR: u32 = 512;
/// ビット 10: 点での方向微分の学習表示の標本を作る（文書 2 の W2。[`MeshResult::ddir_lesson`]）
const FLAG_DIRECTIONAL: u32 = 1024;
/// ビット 12: 軌跡の行の方程式（媒介変数を消した多項式。文書 6 の L4）を求める。ビット 0（動かしている間）と一緒なら、
/// 覚えている答え（同じ式・同じパラメータの値）だけを使い、無ければ「まだ」（状態 3）にする
const FLAG_LOCUS_EQUATION: u32 = 4096;
/// ビット 14: 複素数の色分けの陽関数を、全部の枝をつなげた面（リーマン面）で描く（文書 1 の R2。D1）。枚数を打ち切る関数の枚数は [`riemann_sheets`]
const FLAG_RIEMANN: u32 = 16384;
/// ビット 11: 次元を測る（文書 3 の I4。点・線・2D の曲線のボックス計数、2D の脱出時間の図の境目、相似変換だけの IFS の相似次元）
const FLAG_DIMENSION: u32 = 2048;

thread_local! {
    /// 最後の [`plot`] で求めた注目する点（[`last_poi`]）
    static LAST_POI: std::cell::RefCell<Vec<f64>> = const { std::cell::RefCell::new(Vec::new()) };
    /// 最後の [`plot`] の注目する点の付けたし（[`last_poi_info`]）
    static LAST_POI_INFO: std::cell::RefCell<Vec<f64>> = const { std::cell::RefCell::new(Vec::new()) };
    static LAST_SEQUENCE_TABLE: std::cell::RefCell<Vec<f64>> = const { std::cell::RefCell::new(Vec::new()) };
    /// 次の [`plot`] だけに効く、注目する点の頼み方（[`poi_spec`]）
    static POI_SPEC: std::cell::RefCell<Option<PoiSpec>> = const { std::cell::RefCell::new(None) };
    /// 最後の 2D の [`plot`] の行が縦の座標を使ったか（[`last_uses_vertical`]）
    static LAST_USES_VERTICAL: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// 注目する点の頼み方（文書 15 の PI2）。`view` は画面 V [横の最小, 最大, 奥の最小, 最大]（PI3 の上限で使う）、
/// `partners` は交点の相手の行（PI4。[`parse_partners`]）。`only` なら注目する点だけを求め、図形は作らない
struct PoiSpec {
    partners: String,
    view: Vec<f64>,
    only: bool,
}

/// 次の [`plot`] 1 回だけの、注目する点の頼み方（文書 15 の PI2・2.7）。
/// `only` が真なら、`flags` のビット 4 で注目する点を求めた直後に、空の結果（メッシュなし）を返す（2D で選んだ行だけを別に頼む道。D11）。
/// `view` は画面 V [横の最小, 最大, 奥の最小, 最大]（V の中の点だけを返し、上限で切る。PI3）、
/// `partners` は交点の相手の行（PI4。1 行 1 つを `\u{1e}` で、欄を `\u{1f}` で区切る: id・座標系の式・座標の名前・式・作る範囲（6 つの数）・
/// 媒介変数の名前・その範囲。[`parse_partners`]）。相手は 2D の `only` の頼みのときだけ読む（相手の行を読むと、この行の式の覚えが変わるため）
#[wasm_bindgen]
pub fn poi_spec(partners: &str, view: &[f64], only: bool) {
    POI_SPEC.with(|p| *p.borrow_mut() = Some(PoiSpec { partners: partners.to_string(), view: view.to_vec(), only }));
}

/// 交点の相手の行（文書 15 の PI4。[`poi_spec`] の `partners` の 1 行）
struct PartnerSpec {
    id: i32,
    /// 座標系の式（無ければ空）と座標の名前（カンマ区切り）
    coord_map: String,
    coord_names: String,
    src: String,
    /// その行の作る範囲（座標系の行は座標の値の範囲。陽関数の横の範囲もこれ）
    domain: Option<[f64; 6]>,
    /// 媒介変数の範囲（その行の範囲の設定）
    ranges: Vec<(String, f64, f64)>,
}

/// `partners`: 1 行 1 つの相手を `\u{1e}` で区切り、欄を `\u{1f}` で区切る:
/// id・座標系の式・座標の名前・式・作る範囲（6 つの数をカンマで。無ければ空）・媒介変数の名前（カンマ）・その範囲（2 つずつの数をカンマで）
fn parse_partners(text: &str) -> Vec<PartnerSpec> {
    let nums = |s: &str| -> Vec<f64> { s.split(',').filter(|v| !v.trim().is_empty()).map(|v| v.trim().parse::<f64>().unwrap_or(f64::NAN)).collect() };
    text.split('\u{1e}')
        .filter_map(|row| {
            let f: Vec<&str> = row.split('\u{1f}').collect();
            if f.len() < 4 {
                return None;
            }
            let id = f[0].trim().parse::<i32>().ok()?;
            let domain = f.get(4).and_then(|d| <[f64; 6]>::try_from(nums(d)).ok()).filter(|d| d.iter().all(|v| v.is_finite()));
            let names: Vec<String> = f.get(5).map_or(Vec::new(), |s| s.split(',').map(|v| v.trim().to_string()).filter(|v| !v.is_empty()).collect());
            let vals = f.get(6).map_or(Vec::new(), |s| nums(s));
            let ranges = names.into_iter().enumerate().filter_map(|(k, n)| Some((n, *vals.get(2 * k)?, *vals.get(2 * k + 1)?))).collect();
            Some(PartnerSpec { id, coord_map: f[1].to_string(), coord_names: f[2].to_string(), src: f[3].to_string(), domain, ranges })
        })
        .collect()
}

/// 相手の行の文（[`parse_partners`] が読む行だけ、上から順）を `rows` に替える
fn with_partner_rows(text: &str, rows: &[String]) -> String {
    let mut next = rows.iter();
    let row = |row: &str| -> String {
        let mut f: Vec<&str> = row.split('\u{1f}').collect();
        if f.len() >= 4 && f[0].trim().parse::<i32>().is_ok() {
            if let Some(r) = next.next() {
                f[3] = r;
            }
        }
        f.join("\u{1f}")
    };
    text.split('\u{1e}').map(row).collect::<Vec<_>>().join("\u{1e}")
}

/// 座標系の行の陽関数 shown[axis] = e(…) の媒介変数にする座標（D30）: e が使う表示中の座標が 1 つならそれ、
/// 何も使わない（`r = 2`）なら平面のもう 1 つの座標
fn coord_param_axis(axis: usize, e: &parser::Expr, shown: &[String; 3]) -> Option<usize> {
    let used: Vec<usize> = (0..3).filter(|&k| k != axis && e.uses_var(&shown[k])).collect();
    match used.as_slice() {
        [k] if *k != 2 || axis == 2 => Some(*k),
        [] if axis < 2 => Some(1 - axis),
        _ => None,
    }
}

/// 行の形から、交点を求めるための曲線（[`poi::Curve`]）。2D の曲線の行（陽関数・陰関数・媒介変数の 1 本の曲線・座標系の陽関数）だけ。
/// 2D の塗り分け（z = f(x, y)）・点の行・連立・不等式の行などは None（D12。範囲つきの行・領域の境界は PI5）。
/// 切り口（`slice`。文書 10 の SL1）の `縦 = f` は塗り分けでなく等高線 $f = c$ の曲線（式はもう「縦 = f − c」にずらしてあるので、$F = f - c$。PI6）
fn poi_curve(
    plot: &equation::Plot, explicit: Option<(usize, parser::Expr, [String; 3])>, shape: Option<equation::ShapeExpr>, map: Option<[parser::Expr; 3]>,
    d: &[f64; 6], range: &dyn Fn(&str) -> (f64, f64), slice: bool,
) -> Option<poi::Curve> {
    use equation::{Plot as P, ShapeExpr};
    use parser::Expr;
    let zero = |e: &Expr, name: &str| e.substitute(&|v: &str| (v == name).then_some(Expr::Num(0.0)));
    if let Some(map) = map {
        // 座標系の行: 座標の値の空間の陽関数を、座標系の式で写した媒介変数の曲線（poi::coord_points と同じ）
        let (P::Explicit { rotated: false, .. }, Some((axis, e, shown))) = (plot, explicit) else { return None };
        let k = coord_param_axis(axis, &e, &shown)?;
        let rest = 3 - axis - k;
        let e0 = zero(&e, &shown[rest]);
        let comp = |m: &Expr| {
            m.substitute(&|v: &str| {
                if v == shown[axis] {
                    Some(e0.clone())
                } else if v == shown[rest] {
                    Some(Expr::Num(0.0))
                } else {
                    None
                }
            })
        };
        let range = (d[2 * k].min(d[2 * k + 1]), d[2 * k].max(d[2 * k + 1]));
        return Some(poi::Curve { implicit: None, param: Some(poi::ParamCurve { comps: [comp(&map[0]), comp(&map[1])], var: shown[k].clone(), range }) });
    }
    match plot {
        P::Explicit { rotated: false, .. } => {
            let (axis, e, shown) = explicit?;
            if axis == 2 {
                // 切り口なら等高線 e = 0（縦 = 0 の平面の上。e は c でずらした式）、投影なら 2D の塗り分け
                return slice.then(|| poi::Curve { implicit: Some((zero(&e, &shown[2]), [shown[0].clone(), shown[1].clone()])), param: None });
            }
            let e = zero(&e, &shown[2]);
            let f = Expr::Bin(parser::BinOp::Sub, Box::new(Expr::Var(shown[axis].clone())), Box::new(e.clone()));
            let other = 1 - axis;
            let t = Expr::Var(shown[other].clone());
            let comps = if axis == 1 { [t, e] } else { [e, t] };
            Some(poi::Curve {
                implicit: Some((f, [shown[0].clone(), shown[1].clone()])),
                param: Some(poi::ParamCurve { comps, var: shown[other].clone(), range: (d[2 * other], d[2 * other + 1]) }),
            })
        }
        P::Implicit { .. } => match shape? {
            ShapeExpr::Implicit(f, shown) => Some(poi::Curve { implicit: Some((zero(&f, &shown[2]), [shown[0].clone(), shown[1].clone()])), param: None }),
            _ => None,
        },
        P::Curve { .. } => match shape? {
            ShapeExpr::Curve(items, var) if items.len() >= 2 && (items[0].uses_var(&var) || items[1].uses_var(&var)) => {
                let range = range(&var);
                Some(poi::Curve { implicit: None, param: Some(poi::ParamCurve { comps: [items[0].clone(), items[1].clone()], var, range }) })
            }
            _ => None,
        },
        _ => None,
    }
}

/// 交点の相手の行の形（[`partner_pieces`]）: 曲線（領域の行は境界の原子ごと）と、範囲つきの行・領域の行の判定（PI5）
struct Pieces {
    curves: Vec<poi::Curve>,
    judge: Option<poi::Judge>,
}

/// 交点の相手の行を、`plot` と同じ道（同じパラメータ・定義・空間）で読み、曲線にする。座標系・媒介変数の範囲はその行のもの。
/// 範囲つきの行は範囲の無い曲線と判定、領域の行は境界の原子ごとの曲線と判定（PI5。相手の範囲の外・領域の境界でない所の交点は出さない）
fn partner_pieces(spec: &PartnerSpec, consts: &eval::Params, space: &equation::Space, d: &[f64; 6]) -> Option<Pieces> {
    let mut sp = space.clone();
    let names: Vec<String> = spec.coord_names.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
    let coord = !spec.coord_map.trim().is_empty();
    sp.coord_names = if coord { <[String; 3]>::try_from(names).ok() } else { None };
    let _ = equation::take_last_explicit();
    let _ = equation::take_last_shape();
    let _ = equation::take_last_system();
    expand::clear_param_ranges();
    let plot = equation::compile_with(&spec.src, consts, &sp).ok()?;
    let explicit = equation::take_last_explicit();
    let shape = equation::take_last_shape();
    let system = equation::take_last_system();
    let map = if coord { Some(equation::coord_map_exprs(&spec.coord_map, consts, &sp)?) } else { None };
    let d = spec.domain.unwrap_or(*d);
    let range = |name: &str| {
        expand::param_range(name)
            .or_else(|| spec.ranges.iter().find(|(n, _, _)| n == name).map(|(_, a, b)| (*a, *b)))
            .unwrap_or((0.0, std::f64::consts::TAU))
    };
    let hidden = sp.with_hidden(consts);
    let dom = mesh::Domain { lo: [d[0], d[2], d[4]], hi: [d[1], d[3], d[5]] };
    let r4 = [d[0], d[1], d[2], d[3]];
    if map.is_none() {
        if let Some((atoms, judge)) = region_atoms(&plot, system.as_ref(), &hidden, &dom, &d) {
            return Some(Pieces { curves: atoms.into_iter().map(|(c, _)| c).collect(), judge: Some(judge) });
        }
    }
    let inner = match &plot {
        equation::Plot::System { base: Some(b), .. } if map.is_none() => &**b,
        p => p,
    };
    let curve = poi_curve(inner, explicit.clone(), shape.clone(), map, &d, &range, sp.flat_slice)?;
    let judge = match &plot {
        equation::Plot::System { .. } => curve_judge(&plot, inner, explicit.as_ref(), shape.as_ref(), Some(&curve), &hidden, &dom, r4, sp.flat_slice),
        _ => None,
    };
    Some(Pieces { curves: vec![curve], judge })
}

/// 不等式の領域の行（`Plot::System` の等式なし）なら、境界の原子ごとの曲線（陽関数にできれば、その式も）と、領域の判定（PI5）。
/// 所属の式は BD2 の線と同じもの（論理式・集合の書き方の行は `scene`、ふつうの不等式の行は `cuts`・`strict` の「かつ」）
#[allow(clippy::type_complexity)]
fn region_atoms(
    plot: &equation::Plot, system: Option<&equation::SystemExpr>, hidden: &eval::Params, dom: &mesh::Domain, d: &[f64; 6],
) -> Option<(Vec<(poi::Curve, Option<parser::Expr>)>, poi::Judge)> {
    let equation::Plot::System { base: None, eqs, cuts, strict, scene, .. } = plot else { return None };
    if !eqs.is_empty() {
        return None;
    }
    let system = system?;
    let mut set = match scene {
        Some(s) => (**s).clone(),
        None => boundary::SetScene::from_cuts(cuts, strict),
    };
    let exprs: Vec<Option<parser::Expr>> = match scene {
        Some(s) => s.atoms.iter().map(|a| a.expr.clone()).collect(),
        None if system.cuts.len() == cuts.len() => system.cuts.iter().cloned().map(Some).collect(),
        None => return None,
    };
    set.dims = 2;
    set.set_view(dom);
    let atoms = exprs.iter().flatten().map(|g| poi::boundary_curve(g, &system.shown, d, hidden)).collect();
    Some((atoms, poi::Judge::region(set)))
}

/// 曲線の行（範囲つきの行も）の判定（PI5）: 等式 1 本（陽関数は y − f(x)、陰関数は F）と範囲の不等式の [`boundary::SetScene::from_system`]。
/// `inner` は範囲つきの行なら範囲の無い曲線の形（`plot` の `base`）、そうでなければ `plot`。判定できない行は None。
/// 切り口（`slice`）の `縦 = f` は等高線（縦 = 0 の平面の上で 縦 − f = 0。PI6）
#[allow(clippy::too_many_arguments)]
fn curve_judge(
    plot: &equation::Plot, inner: &equation::Plot, explicit: Option<&(usize, parser::Expr, [String; 3])>, shape: Option<&equation::ShapeExpr>,
    curve: Option<&poi::Curve>, hidden: &eval::Params, dom: &mesh::Domain, r4: [f64; 4], slice: bool,
) -> Option<poi::Judge> {
    use equation::{Plot as P, ShapeExpr};
    use parser::Expr;
    let compile = |e: &Expr, shown: &[String; 3]| eval::Program::compile_with(e, &[&shown[0], &shown[1], &shown[2]], hidden).ok();
    let (mut scene, n_eqs) = match plot {
        P::System { base: Some(_), eqs, cuts, strict, .. } if eqs.len() <= 1 => (boundary::SetScene::from_system(eqs, cuts, strict), eqs.len()),
        P::System { .. } => return None,
        P::Explicit { rotated: false, .. } => {
            let (axis, e, shown) = explicit?;
            if *axis == 2 && !slice {
                return None;
            }
            let g = compile(&Expr::Bin(parser::BinOp::Sub, Box::new(Expr::Var(shown[*axis].clone())), Box::new(e.clone())), shown)?;
            (boundary::SetScene::from_system(&[g], &[], &[]), 1)
        }
        P::Implicit { .. } => match shape? {
            ShapeExpr::Implicit(f, shown) => (boundary::SetScene::from_system(&[compile(f, shown)?], &[], &[]), 1),
            _ => return None,
        },
        P::Curve { .. } => (boundary::SetScene::from_cuts(&[], &[]), 0),
        _ => return None,
    };
    scene.dims = 2;
    scene.set_view(dom);
    let probe = curve.map_or(poi::Probe::None, |c| poi::Probe::of(c, hidden, r4));
    let axis = match inner {
        P::Explicit { rotated: false, .. } => explicit.map(|(a, _, _)| *a).filter(|&a| a < 2),
        _ => None,
    };
    Some(poi::Judge::curve(scene, n_eqs, probe, axis))
}

/// 行を読んだときの式（陽関数・陰関数か媒介変数・連立）。注目する点を求める所が、記号微分に使う
type Read = (Option<(usize, parser::Expr, [String; 3])>, Option<equation::ShapeExpr>, Option<equation::SystemExpr>);

/// [`flat_points_of_interest`]。対数の軸（文書 25 の FV23b）では、本当の値の範囲を 10 倍ごとに区切って求める
/// （全体を等間隔に調べると、小さい側の点を飛ばすため）。点は本当の値のまま返す
#[allow(clippy::too_many_arguments)]
fn log_points_of_interest(
    plot: &equation::Plot, coord_src: &str, d: &[f64; 6], logs: log_axes::Logs, view: Option<[f64; 4]>, consts: &eval::Params, space: &equation::Space, proxy: bool,
    range: &dyn Fn(&str) -> (f64, f64), partners: &str,
) -> (Vec<f64>, Vec<f64>) {
    let read = (equation::take_last_explicit(), equation::take_last_shape(), equation::take_last_system());
    if !logs.any() || !coord_src.trim().is_empty() {
        return flat_points_of_interest(plot, read, coord_src, d, view, consts, space, proxy, range, partners);
    }
    let v = view.unwrap_or([d[0], d[1], d[2], d[3]]);
    let tiles = log_axes::tiles(logs, v, matches!(plot, equation::Plot::Explicit { axis: 1, .. }));
    let (mut pts, mut info): (Vec<f64>, Vec<f64>) = (Vec::new(), vec![0.0, 0.0]);
    for t in tiles {
        let (p, i) = flat_points_of_interest(plot, read.clone(), coord_src, &[t[0], t[1], t[2], t[3], d[4], d[5]], Some(t), consts, space, proxy, range, partners);
        log_axes::join_points(&mut pts, &p);
        log_axes::join_info(&mut info, &i);
    }
    (pts, info)
}

/// 2D の注目する点（文書 15 の PI3・PI4・PI5）: 選んだ行の曲線の種類ごとに求め、同じ場所をまとめ、画面 V（あれば）の中の 100 個まで。
/// `partners`（[`parse_partners`] の形。空でなければ）の行との交点も、相手ごとに V の中の 100 個まで足す。
/// 範囲つきの行は範囲の無い曲線の点に端点の候補を足し、領域の行は境界の線の点と角を求めて、BD1 の所属で出すかと ● ・○ を決める（PI5）。
/// 戻り値は（[`last_poi`] の形, [`last_poi_info`] の形）
#[allow(clippy::too_many_arguments)]
fn flat_points_of_interest(
    plot: &equation::Plot, (explicit, shape, system): Read, coord_src: &str, d: &[f64; 6], view: Option<[f64; 4]>, consts: &eval::Params, space: &equation::Space, proxy: bool,
    range: &dyn Fn(&str) -> (f64, f64), partners: &str,
) -> (Vec<f64>, Vec<f64>) {
    use equation::{Plot as P, ShapeExpr};
    let opts = critical::PoiOpts { limit: 2000, proxy };
    let r4 = [d[0], d[1], d[2], d[3]];
    let size = view.map_or((d[1] - d[0]).max(d[3] - d[2]), |v| (v[1] - v[0]).max(v[3] - v[2]));
    let rsize = (d[1] - d[0]).max(d[3] - d[2]);
    let coord = !coord_src.trim().is_empty();
    let map = if coord { equation::coord_map_exprs(coord_src, consts, space) } else { None };
    if coord && map.is_none() {
        return (Vec::new(), vec![0.0, 0.0]);
    }
    let hidden = space.with_hidden(consts);
    let dom = mesh::Domain { lo: [d[0], d[2], d[4]], hi: [d[1], d[3], d[5]] };
    // 不等式の領域の行（PI5）
    if map.is_none() {
        if let Some((atoms, judge)) = region_atoms(plot, system.as_ref(), &hidden, &dom, d) {
            let shown = system.as_ref().map_or_else(|| space.shown(), |s| s.shown.clone());
            return region_points_of_interest(&atoms, &judge, &shown, d, view, consts, space, opts, partners, size);
        }
    }
    // 範囲つきの行（PI5）: 範囲の無い曲線の形で点を求め、後で範囲の判定をかける
    let inner = match plot {
        P::System { base: Some(b), .. } if map.is_none() => &**b,
        p => p,
    };
    let mut pts = if let Some(map) = &map {
        // 座標系の行（D30）: 座標の値の空間の陽関数 shown[axis] = e(shown[k]) を、座標系の式で写した曲線
        match (plot, &explicit) {
            (P::Explicit { rotated: false, .. }, Some((axis, e, shown))) => match coord_param_axis(*axis, e, shown) {
                Some(k) => poi::coord_points(*axis, k, e, shown, map, d, consts, opts),
                None => Vec::new(),
            },
            _ => Vec::new(),
        }
    } else {
        match inner {
            P::Explicit { rotated: false, .. } => match &explicit {
                // 切り口の `縦 = f` は等高線 f = c の曲線（式は c でずらしてあるので e = 0。PI6）
                Some((2, e, shown)) if space.flat_slice => poi::implicit_points(e, shown, r4, consts),
                Some((axis, e, shown)) => poi::from_raw(&critical::points_of_interest_with(*axis, e, shown, d, consts, true, opts)),
                None => Vec::new(),
            },
            P::Implicit { .. } => match &shape {
                Some(ShapeExpr::Implicit(f, shown)) => poi::implicit_points(f, shown, r4, consts),
                _ => Vec::new(),
            },
            P::Curve { .. } => match &shape {
                Some(ShapeExpr::Curve(items, var)) if items.len() >= 2 => {
                    // 縦の成分を使う曲線は、2D では縦の成分を捨てて描く（切り口でない投影）。注目する点も横・奥の成分で求める
                    poi::param_points([&items[0], &items[1]], var, range(var), consts)
                }
                _ => Vec::new(),
            },
            _ => Vec::new(),
        }
    };
    let curve = poi_curve(inner, explicit.clone(), shape.clone(), map.clone(), d, range, space.flat_slice);
    // 範囲と ● ・○（PI5。座標系の行はまだ）: 端点の候補を足し、BD1 の所属で出すかと塗りを決める
    let judge = if map.is_none() { curve_judge(plot, inner, explicit.as_ref(), shape.as_ref(), curve.as_ref(), &hidden, &dom, r4, space.flat_slice) } else { None };
    if let Some(judge) = &judge {
        // (a) 範囲の不等式の原子の符号の変わり目（曲線と、原子の 0 の線の交点）
        if let (P::System { .. }, Some(sys), Some(c)) = (plot, &system, &curve) {
            for g in &sys.cuts {
                let (b, _) = poi::boundary_curve(g, &sys.shown, d, &hidden);
                let cross = poi::cross_points(c, &b, -1, r4, None, &hidden);
                pts.extend(cross.points.into_iter().map(|mut q| {
                    q.kinds = vec![poi::END];
                    q.partners.clear();
                    q
                }));
            }
        }
        // (b) 定義域の縁・跳び（D25）
        if let Some(pc) = curve.as_ref().and_then(|c| c.param.as_ref()) {
            pts.extend(poi::domain_ends(pc, &hidden, r4));
        }
        // 陽関数の抜けた点（白丸と同じ `holes`。0/0 の約せる点など、標本の間に落ちる 1 点）と、1 点だけ定義された値（黒丸）
        if let P::Explicit { axis, prog, names, expr, rotated: false } = inner {
            if *axis < 2 {
                let at = |v: f64, x: f64| if *axis == 1 { [x, v, 0.0] } else { [v, x, 0.0] };
                let (cx, cy) = ((d[0] + d[1]) / 2.0, (d[2] + d[3]) / 2.0);
                let far = |p: &[f64; 3]| (p[0] - cx).abs().max((p[1] - cy).abs()) > 10.0 * rsize;
                for b in explicit_curve_breaks(expr, prog, names, *axis, &hidden, dom) {
                    for v in b.sides.into_iter().flatten() {
                        let p = at(v, b.x);
                        if !far(&p) {
                            pts.push(poi::Poi { p, kinds: vec![poi::END], filled: false, partners: Vec::new(), edge: true });
                        }
                    }
                    if let Some(v) = b.value {
                        pts.push(poi::Poi { p: at(v, b.x), kinds: vec![poi::ISOLATED], filled: true, partners: Vec::new(), edge: false });
                    }
                }
            }
        }
        // 同じ場所の候補をまとめてから（R の大きさの 10⁻⁷）、種類ごとに判定する
        pts = judge.keep(poi::finish(pts, None, 1e-7 * rsize).points, rsize);
    }
    let mut found = poi::finish(pts, view, 1e-7 * size);
    let mut info = vec![if found.cut { 1.0 } else { 0.0 }, 0.0];
    if partners.trim().is_empty() {
        return (found.flatten(), info);
    }
    // 別の行との交点（PI4）。計算する範囲 R（座標系の行は d が座標の値の範囲なので、画面 V の 1.5 倍）
    let rbox = match view {
        Some([x0, x1, y0, y1]) if coord => {
            let (cx, cy, hx, hy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0, 0.75 * (x1 - x0), 0.75 * (y1 - y0));
            [cx - hx, cx + hx, cy - hy, cy + hy]
        }
        _ if coord => return (found.flatten(), info),
        _ => r4,
    };
    let Some(curve) = curve else { return (found.flatten(), info) };
    let mut m = 0;
    for spec in parse_partners(partners) {
        let Some(other) = partner_pieces(&spec, consts, space, d) else { continue };
        let (mut cut, mut overlap) = (false, 0u8);
        let mut points = Vec::new();
        for oc in &other.curves {
            let cross = poi::cross_points(&curve, oc, spec.id, rbox, view, consts);
            cut |= cross.cut;
            overlap = overlap.max(cross.overlap);
            points.extend(cross.points.into_iter().filter_map(|mut q| {
                // 選んだ行の範囲・相手の行の範囲（領域なら境界）の外の交点は出さない。塗りは選んだ行に入るか（PI5）
                if let Some(j) = &other.judge {
                    j.admit(q.p)?;
                }
                if let Some(j) = &judge {
                    q.filled = j.admit(q.p)?;
                }
                Some(q)
            }));
        }
        if other.curves.len() > 1 {
            overlap = overlap.min(1); // 領域の境界の一部の原子との重なりは、境界全体との重なりではない
        }
        info.extend_from_slice(&[spec.id as f64, if cut { 1.0 } else { 0.0 }, overlap as f64]);
        m += 1;
        found.add_crossings(points, 1e-7 * size);
    }
    info[1] = m as f64;
    (found.flatten(), info)
}

/// 不等式の領域の行の注目する点（PI5）: 境界の原子ごとの線の点（陽関数にできる線は陽関数の点と定義域の縁、ほかは陰関数の点。D27）、
/// 同じ行の 2 つの原子の線の交点（角。D28）を、境界点（`place` が `Boundary`）だけ残し、集合に入れば ●。
/// 別の行との交点は、境界の原子ごとの線との交点のうち境界点のもの
#[allow(clippy::too_many_arguments)]
fn region_points_of_interest(
    atoms: &[(poi::Curve, Option<parser::Expr>)], judge: &poi::Judge, shown: &[String; 3], d: &[f64; 6], view: Option<[f64; 4]>, consts: &eval::Params,
    space: &equation::Space, opts: critical::PoiOpts, partners: &str, size: f64,
) -> (Vec<f64>, Vec<f64>) {
    let hidden = &space.with_hidden(consts);
    let r4 = [d[0], d[1], d[2], d[3]];
    let rsize = (d[1] - d[0]).max(d[3] - d[2]);
    let mut pts = Vec::new();
    for (c, f) in atoms {
        match f {
            Some(f) => {
                pts.extend(poi::from_raw(&critical::points_of_interest_with(1, f, shown, d, hidden, true, opts)));
                if let Some(pc) = &c.param {
                    pts.extend(poi::domain_ends(pc, hidden, r4));
                }
            }
            None => {
                if let Some((g, _)) = &c.implicit {
                    pts.extend(poi::implicit_points(g, shown, r4, hidden));
                }
            }
        }
    }
    for i in 0..atoms.len() {
        for j in i + 1..atoms.len() {
            let cross = poi::cross_points(&atoms[i].0, &atoms[j].0, -1, r4, None, hidden);
            pts.extend(cross.points.into_iter().map(|mut q| {
                q.kinds = vec![poi::CORNER];
                q.partners.clear();
                q
            }));
        }
    }
    let pts = judge.keep(poi::finish(pts, None, 1e-7 * rsize).points, rsize);
    let mut found = poi::finish(pts, view, 1e-7 * size);
    let mut info = vec![if found.cut { 1.0 } else { 0.0 }, 0.0];
    if partners.trim().is_empty() {
        return (found.flatten(), info);
    }
    let mut m = 0;
    for spec in parse_partners(partners) {
        let Some(other) = partner_pieces(&spec, consts, space, d) else { continue };
        let (mut cut, mut overlap) = (false, 0u8);
        let mut points = Vec::new();
        for (c, _) in atoms {
            for oc in &other.curves {
                let cross = poi::cross_points(c, oc, spec.id, r4, view, hidden);
                cut |= cross.cut;
                overlap = overlap.max(cross.overlap);
                points.extend(cross.points.into_iter().filter_map(|mut q| {
                    if let Some(j) = &other.judge {
                        j.admit(q.p)?;
                    }
                    q.filled = judge.admit(q.p)?;
                    Some(q)
                }));
            }
        }
        if atoms.len() > 1 || other.curves.len() > 1 {
            overlap = overlap.min(1);
        }
        info.extend_from_slice(&[spec.id as f64, if cut { 1.0 } else { 0.0 }, overlap as f64]);
        m += 1;
        found.add_crossings(points, 1e-7 * size);
    }
    info[1] = m as f64;
    (found.flatten(), info)
}

/// 最後の 2D の [`plot`] の行が、縦の座標を使ったか（`y = x^2 + z` など。札の座標を (x, y, 0) にする。文書 15 の D5）。
/// 文書 10 の SL1 の `MeshResult::uses_vertical` と同じ意味（SL1 がマージされたらそちらに寄せる）
#[wasm_bindgen]
pub fn last_uses_vertical() -> bool {
    LAST_USES_VERTICAL.with(|c| c.get())
}

/// 最後の [`plot`] で求めた注目する点。1 点 6 個 [x, y, z, 種類, 塗り(1 = ●, 0 = ○), 相手の行の id（無ければ −1)] の並び（文書 15 の 2.7）。
/// 同じ場所に種類がいくつもある点は、種類ごとに同じ座標で並べる。種類の番号は文書 15 の 2.6（0: 極大, 1: 極小, 2: 鞍点, 3: 零点,
/// 4: 縦軸との交点, 5: そのほかの停留点, 6: x 切片, 7・8: x の極大・極小, 9・10: y の極大・極小, 11・12: r の極大・極小, 14: 端点,
/// 16: 自分と交わる点, 17: 孤立した点 ほか）。
/// `plot` の `flags` のビット 4 を立てたときだけ求める（無ければ空）。3D は陽関数だけ、2D は陽関数・陰関数・媒介変数の曲線・極座標などの曲線（PI3）。
/// 2D で [`poi_spec`] の画面 V を渡したときは、V の中の点だけ（100 個まで。D13）
#[wasm_bindgen]
pub fn last_poi() -> Vec<f64> {
    LAST_POI.with(|p| p.borrow().clone())
}

/// 最後の [`plot`] の注目する点の付けたし: [自分の点を上限で切った(0/1), 相手の数 m, (相手の id, 切った(0/1), 重なり(0 なし・1 一部・2 全体)) × m]
/// （文書 15 の 2.7・PI4。m は曲線として読めた相手の数）
#[wasm_bindgen]
pub fn last_poi_info() -> Vec<f64> {
    LAST_POI_INFO.with(|p| p.borrow().clone())
}

/// 最後の描画で要求した数列表を、項ごとの [添字, 実部, 虚部, 規則へ渡した添字] として返す。
#[wasm_bindgen]
pub fn take_sequence_table() -> Vec<f64> {
    LAST_SEQUENCE_TABLE.with(|p| std::mem::take(&mut *p.borrow_mut()))
}

/// 式を解析して、曲面（または曲線）を作る。
///
/// - `domain`: 表示範囲 [横の最小, 横の最大, 奥の最小, 奥の最大, 縦の最小, 縦の最大]
/// - `resolution`: 陽関数・媒介変数表示の曲面の格子の細かさ（1辺のマス数）
/// - `implicit_resolution`: 陰関数の格子の細かさ（立方体の1辺のマス数。計算量はこの3乗）
/// - `range_names`, `ranges`: 媒介変数の範囲。例: "t,u,v" と [t0, t1, u0, u1, v0, v1]。
///   無い媒介変数は 0〜2π
/// - `param_names`, `param_values`: パラメータ（スライダー）。例: "a,b" と [a の実部, a の虚部, b の実部, …]
/// - `complex_params`: 複素数のスライダーにしたパラメータの名前（カンマ区切り）。これを使った定数の式は複素平面の点になる
/// - `dims`: 次元、`axes`: 画面の横・奥・縦に表示する座標の番号、`slice`: 各座標の断面の値
/// - `coord_ranges`: 各座標の「範囲で重ねる」範囲 [x の最小, x の最大, y の最小, …]（重ねない座標は NaN）
/// - `stack_names`, `stack_ranges`: 範囲で重ねるパラメータの名前（カンマ区切り）と [最小, 最大, …]
/// - `samples`: 範囲を何等分して重ねるか
/// - `rotation`: 回転角（ラジアン、座標の組 (0,1), (0,2), …, (1,2), … の順）、`center`: 回転の中心
/// - `perspective`: 4次元の遠近法の視点までの距離（0 なら遠近法なし）。射影で描く図形（媒介変数表示・回した陽関数）だけに効く
/// - `complex_mode`: 陽関数の複素数の色分け（0: しない, 1: 高さ |f|, 2: 高さ Re f, 3: 高さ Im f, 4: 高さ arg f。色は偏角）。
///   複素平面の図形では縦の軸に描くもの（0: 0, 1: |f|, 2: Re f, 3: Im f, 4: arg f, 5: 媒介変数）
/// - `walls`: 陽関数の値が飛ぶ所（floor の段差など）に縦の壁を描くか
/// - `flat`: 2D 表示。縦の軸の座標を 0 にして、横・奥の平面に描く。
///   縦の座標 = f(横, 奥) は平面の塗り分け、陰関数・ほかの陽関数は曲線、範囲で重ねた立体は塗った領域になる
/// - `flat_slice`: 2D 表示の描き方。true なら「切り口」（縦の座標 = 0 の平面との交わり）、
///   false なら「投影」（3次元の図形を真上から平面に押しつぶした形）
/// - `layers`: 媒介変数が4つ以上の図形で、固定する媒介変数の範囲を何等分した所に面を描くか（1 なら両端だけ）
/// - `flags`: そのほかの設定（ビットごと）。ビット 0: 形が急に変わる所を細かくしない（再生・ドラッグ中。速さを優先する。
///   陰関数の、格子より小さい図形を細かく作り直すこともしない）。
///   ビット 1: 陰関数で、格子より小さい図形を念入りに探す（遅くなる）。
///   ビット 2: 媒介変数が 3 つ以上の図形を、面ではなく辺だけで描く。
///   ビット 3: 回転が表示中の座標どうしだけの陰関数（結果の `local_available`）を、回す前の形で（表示範囲より広く）作る。
///   表示する面は作らない（結果のメッシュは空）。結果の `take_shape` を回せば、回転が変わっても F を計算し直さない。
///   表示する面とは別の呼び出しにしてあるのは、止まったときに表示する面を先に返し、回す前の形は後から作るため
#[wasm_bindgen]
#[allow(clippy::too_many_arguments)]
pub fn plot(
    source: &str,
    domain: &[f64],
    resolution: u32,
    implicit_resolution: u32,
    range_names: &str,
    ranges: &[f64],
    param_names: &str,
    param_values: &[f64],
    complex_params: &str,
    dims: u32,
    axes: &[u32],
    slice: &[f64],
    coord_ranges: &[f64],
    stack_names: &str,
    stack_ranges: &[f64],
    samples: u32,
    rotation: &[f64],
    center: &[f64],
    perspective: f64,
    complex_mode: u32,
    walls: bool,
    flat: bool,
    layers: u32,
    flat_slice: bool,
    flags: u32,
) -> Result<MeshResult, JsError> {
    // 頂点を送る基準点（文書 3 の K0）。ふつうの表示範囲では 0。どの返り方でも、結果の origin はこの値
    // （対数の軸では 0。本当の値で作った図形も同じ基準で読むため。[`log_axes`]）
    let log = log_axes::peek();
    let o = if domain.len() == 6 && log == [false; 2] { origin::choose(domain, flat) } else { [0.0; 3] };
    let _origin = origin::Scope::enter(o);
    // 止まらない守り（`docs/plan-bugfix.md` の 2.3）: 終わりの無い仕事は、この頼みの持ち時間で区切る
    let _slice = timing::begin_slice();
    // 図を作る途中の状態（リストの要素ごとの図形）の鍵: 頼みの全部の入力（画面は続きの頼みを同じ入力で出す）
    let defs = DEFINITIONS.with(|d| d.borrow().clone());
    let view_settings = VIEW_SETTINGS.with(|s| s.borrow().clone());
    let key = timing::digest(&[
        &source, &defs, &view_settings, &domain, &resolution, &implicit_resolution, &range_names, &ranges, &param_names, &param_values, &complex_params, &dims, &axes, &slice,
        &coord_ranges, &stack_names, &stack_ranges, &samples, &rotation, &center, &perspective, &complex_mode, &walls, &flat, &layers, &flat_slice, &flags, &log, &clip_region::stamp(),
    ]);
    let outer_key = timing::set_request_key(Some(key));
    let out = plot_body(source, domain, resolution, implicit_resolution, range_names, ranges, param_names, param_values, complex_params, dims, axes, slice, coord_ranges, stack_names, stack_ranges, samples, rotation, center, perspective, complex_mode, walls, flat, layers, flat_slice, flags);
    timing::set_request_key(outer_key);
    let paused = timing::take_paused();
    let unfinished = timing::take_unfinished();
    // 値の決まっていない計算を使った図・文・誤りは、答えでない（timing::pause）
    let out = if paused { Ok(MeshResult { kind: format!("計算中（{unfinished}）"), ..MeshResult::blank(flat) }) } else { out };
    out.map(|mut r| {
        r.unfinished = unfinished;
        r
    })
}

/// [`plot`] の中身（基準点を入れた後）
#[allow(clippy::too_many_arguments)]
fn plot_body(
    source: &str,
    domain: &[f64],
    resolution: u32,
    implicit_resolution: u32,
    range_names: &str,
    ranges: &[f64],
    param_names: &str,
    param_values: &[f64],
    complex_params: &str,
    dims: u32,
    axes: &[u32],
    slice: &[f64],
    coord_ranges: &[f64],
    stack_names: &str,
    stack_ranges: &[f64],
    samples: u32,
    rotation: &[f64],
    center: &[f64],
    perspective: f64,
    complex_mode: u32,
    walls: bool,
    flat: bool,
    layers: u32,
    flat_slice: bool,
    flags: u32,
) -> Result<MeshResult, JsError> {
    let start = timing::now_ms();
    timing::reset();
    // 対数の軸（文書 25 の FV23b。その 1 回だけ効く）。`domain` は画面の座標（対数の軸では log₁₀ の値）、`real` は本当の値の範囲
    let logs = log_axes::take(flat);
    let real = <[f64; 6]>::try_from(domain).map_or([0.0; 6], |d| logs.real(d));
    // 注目する点の頼み方（その 1 回だけ効く。途中で誤りになっても次の呼び出しに残らないよう、最初に取り出す）
    let poi_spec = POI_SPEC.with(|p| p.borrow_mut().take());
    let poi_only = poi_spec.as_ref().is_some_and(|s| s.only);
    let poi_view: Option<[f64; 4]> = poi_spec.as_ref().and_then(|s| <[f64; 4]>::try_from(s.view.as_slice()).ok()).filter(|v| v.iter().all(|x| x.is_finite())).map(|v| logs.real(v));
    let poi_partners = poi_spec.as_ref().filter(|s| s.only).map_or(String::new(), |s| s.partners.clone());
    LAST_USES_VERTICAL.with(|c| c.set(false));
    let hidden = HIDDEN_STYLE.with(|h| std::mem::take(&mut *h.borrow_mut()));
    // 分野ごとの見方の ⚙ の値（文書 25）。誤りで途中で返っても次の呼び出しに残らないよう、最初に取り出す
    let view_settings = VIEW_SETTINGS.with(|s| std::mem::take(&mut *s.borrow_mut()));
    // 設定の箱（文書 10 の VW3。その 1 回だけ効く）
    let home = HOME_BOX.with(|h| h.take());
    // 持ち上げの高さの切り詰めの幅（IV3）。誤りで途中で返っても次の呼び出しに残らないよう、最初に取り出す
    let tall = INTEGRAL_TALL.with(|s| s.replace(0.0));
    // 像集合の曲面の入力側の位置を返すか（IV8）。同じく最初に取り出す
    let keep_source = INTEGRAL_KEEP_SOURCE.with(|s| s.replace(false));
    // 内部・境界・外部の塗り分け（文書 11 の PT0）。同じく最初に取り出す
    let set_paint = BOUNDARY_PAINT.with(|s| s.replace(false));
    // 点を調べる（文書 11 の PT1）。同じく最初に取り出す
    let probe_src = BOUNDARY_PROBE.with(|s| std::mem::take(&mut *s.borrow_mut()));
    // 連結成分を数える（文書 11 の PT2）。同じく最初に取り出す
    let set_components = BOUNDARY_COMPONENTS.with(|s| s.replace(false));
    // 重なりの回数（文書 13 の MP0）。同じく最初に取り出す
    let multiplicity_spec = MULTIPLICITY_STYLE.with(|s| s.take());
    // 逆関数の枝（文書 13 の MP1）。同じく最初に取り出す
    let branch_on = BRANCH_STYLE.with(|s| s.take());
    // 関係の判定（文書 13 の RL7）。同じく最初に取り出す。前の判定を使う鍵に、行の文字列と定義（この後で取り出される）を入れる
    let relation_spec = RELATION_STYLE.with(|s| s.take());
    // 有限集合の関係の図（文書 13 の FN1）。同じく最初に取り出す
    let diagram_spec = DIAGRAM_STYLE.with(|s| s.take());
    let relation_key = relation_spec.map(|_| format!("{source}\u{1}{}", DEFINITIONS.with(|d| d.borrow().clone())));
    // 同値類の行の頼み（文書 13 の QT0）。同じく最初に取り出し、画面 V を計算の間だけ置く
    let class_spec = relation::class::take_style();
    relation::class::set_view(class_spec.map(|c| c.view));
    // 「写像か」の色分け（文書 13 の RL8）。同じく最初に取り出す
    let counts_spec = RELATION_COUNTS.with(|s| s.take());
    // 凸性（文書 13 の PO1）。同じく最初に取り出す。前の判定を使う鍵は関係の判定と同じ
    let convex_spec = relation::order::convex::take_style();
    let convex_key = convex_spec.filter(|c| c.on).map(|_| format!("{source}\u{1}{}", DEFINITIONS.with(|d| d.borrow().clone()))).unwrap_or_default();
    // 点の列の項の数（文書 11 の PT3）。同じく最初に取り出す
    let set_terms = BOUNDARY_TERMS.with(|s| s.replace(0));
    let set_terms = if set_terms == 0 { DEFAULT_TERMS } else { set_terms as usize };
    let flat_pos = take_flat_pos();
    let knot_gap = take_knot_gap();
    // リーマン面の打ち切りの枚数（文書 1 の R2。同じく最初に取り出す）
    let riemann_sheets = take_riemann_sheets();
    // 断面の積分だけの頼み（SL6。その 1 回だけ効く）
    let slice_spec = SLICE_AREA_SPEC.with(|s| s.take());
    // ためた格子だけの頼み（SL5。その 1 回だけ効く）
    let volume_spec = SLICE_VOLUME.with(|s| s.take());
    // 流れの絵を帯に分けて計算する段階（B8）。途中で誤りになっても次の呼び出しに残らないよう、最初に取り出す
    let raster_mode = RASTER_MODE.with(|m| std::mem::replace(&mut *m.borrow_mut(), RasterMode::Normal));
    RASTER_OUT.with(|o| o.borrow_mut().clear());
    let _field_style = FieldStyleReset;
    let fractal_radius = FRACTAL_RADIUS.with(|r| r.replace(fractal::DEFAULT_RADIUS));
    // 深い拡大の表示（文書 3 の K1。[`deep_view`]）。あれば domain は「中心からのずれ ÷ 10^k」の座標
    let deep = DEEP_VIEW.with(|d| d.take());
    // 深い拡大を GPU で描くか（文書 3 の K3。[`deep_gpu`]。この plot の 1 回だけ）
    let deep_on_gpu = DEEP_GPU.with(|c| c.replace(false));
    // 深い拡大で回数を深さに合わせて増やすか（文書 3 の K4・D9。[`deep_auto_iter`]。この plot の 1 回だけ。既定オン）
    let deep_auto = DEEP_AUTO_ITER.with(|c| c.replace(true));
    // 点の群を動かす見せ方（文書 3 の F5。[`iterate_style`]）
    let motion_style = MOTION_STYLE.with(|r| r.replace(fractal::MotionStyle::default()));
    // 2 変数のニュートン法の X = 0・Y = 0 の曲線を重ねるか（文書 3 の F6 の 2。[`newton_style`]。この plot の 1 回だけ効く）
    fractal::set_newton_curves(NEWTON_CURVES.with(|c| c.replace(true)));
    // フラクタルの行だけが使う定義の名前（文書 3 の F7 の 2。[`fractal_defs`]。この plot の 1 回だけ効く）
    fractal::set_fractal_defs(FRACTAL_DEFS.with(|c| c.take()));
    let _ = fractal::take_scene();
    let _ = hyperbolic::take_tiling();
    let _ = ifs::take_last();
    let _ = ifs::take_shades();
    // 双曲平面の模型（文書 3 の Y0。[`hyperbolic_style`]）。定義の展開より前に決める
    hyperbolic::set_model(HYPERBOLIC_MODEL.with(|s| s.replace(0)));
    set_image::set_value_color(flags & FLAG_VALUE_COLOR != 0);
    let _value_color = ValueColorReset;
    let complex_coords = COMPLEX_COORDS.with(|c| c.replace(false));
    let (coord_src, coord_names) = COORD_MAP.with(|c| std::mem::take(&mut *c.borrow_mut()));
    // 座標面の断面（文書 10 の SL12。その 1 回だけ効く）
    let surface_spec = FLAT_SURFACE.with(|s| s.borrow_mut().take());
    SURFACE_RANGE.with(|r| *r.borrow_mut() = None);
    let _ = equation::take_surface();
    let _ = equation::take_quadratic_form();
    let err = |m: &str| JsError::new(m);
    let mut complex_mode = mesh::ComplexMode::from_u32(complex_mode);
    let n = dims as usize;
    if domain.len() != 6
        || axes.len() != 3
        || dims < 3
        || slice.len() != n
        || coord_ranges.len() != 2 * n
        || !many_axes::rotation_fits(n, rotation)
        || center.len() != equation::rot_dims(n)
    {
        return Err(err("内部エラー: 範囲や次元の指定が合っていません"));
    }
    let split = |s: &str| -> Vec<String> { s.split(',').filter(|s| !s.is_empty()).map(String::from).collect() };
    let pairs = |names: Vec<String>, vals: &[f64]| -> Result<Vec<(String, f64, f64)>, JsError> {
        if vals.len() != names.len() * 2 {
            return Err(err("内部エラー: 名前と値の数が合っていません"));
        }
        Ok(names.into_iter().enumerate().map(|(k, n)| (n, vals[2 * k], vals[2 * k + 1])).collect())
    };
    let range_of = pairs(split(range_names), ranges)?;
    RANGE_SENT.with(|r| *r.borrow_mut() = range_of.iter().map(|(n, _, _)| n.clone()).collect());
    let consts: eval::Params = pairs(split(param_names), param_values)?
        .into_iter()
        .map(|(n, re, im)| (n, num_complex::Complex64::new(re, im)))
        .collect_tree();
    let space = equation::Space {
        dims: n,
        axes: [axes[0] as usize, axes[1] as usize, axes[2] as usize],
        slice: slice.to_vec(),
        ranges: coord_ranges
            .chunks_exact(2)
            .map(|r| (r[0].is_finite() && r[1].is_finite()).then_some((r[0], r[1])))
            .collect(),
        param_ranges: pairs(split(stack_names), stack_ranges)?,
        // 上限は付けない（速さは利用者の機械に任せる）
        samples: samples.max(2) as usize,
        rotation: rotation.to_vec(),
        center: center.to_vec(),
        complex_height: match complex_mode {
            mesh::ComplexMode::Off | mesh::ComplexMode::Param => None,
            mesh::ComplexMode::Abs => Some(functions::Func::Abs),
            mesh::ComplexMode::Re => Some(functions::Func::Re),
            mesh::ComplexMode::Im => Some(functions::Func::Im),
            mesh::ComplexMode::Arg => Some(functions::Func::Arg),
        },
        lift_param: complex_mode == mesh::ComplexMode::Param,
        complex_params: split(complex_params),
        flat_slice: flat && flat_slice,
        flat_pos: if flat && flat_slice { flat_pos } else { 0.0 },
        complex_coords,
        coord_names: None,
        surface: None,
        shade: None,
    };
    if space.axes.iter().any(|&a| a >= space.dims) {
        return Err(err("内部エラー: 表示する座標の番号が次元を超えています"));
    }
    let mut space = space;
    let names: Vec<String> = coord_names.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
    if let Ok(names) = <[String; 3]>::try_from(names) {
        space.coord_names = Some(names);
    }
    // 複素数のスライダー: 今の値の虚部が 0 でも、それを使う式は実数の式（文書 22 の D11）でない（この呼び出しの間だけ）
    eval::set_complex_params(&space.complex_params);
    let _complex_params = ComplexParamsReset;
    // 複素数の色分けの行（高さ |f|・Re f・Im f・arg f）は値を複素数として見る行なので、実数の式の約束（D11）を切る
    let _real_strict = space.complex_height.is_some().then(|| eval::real_strict_scope(false));

    // 定義の行の式の族の座標の数は、表示の次元で決まるので、定義より先に入れる（文書 26 の SN10）
    equation::set_flat_view(flat);
    generic::letters::set_dims(space.dims);
    // 交点の相手の行の文も、この行と一緒に書き換える
    let mut rows: Vec<String> = std::iter::once(source.to_string()).chain(parse_partners(&poi_partners).into_iter().map(|p| p.src)).collect();
    // 書いた桁を残した文字（丸めなしで確かめる所が読む。[`section_exact`]）
    let written_text = format!("{source}\n{}", DEFINITIONS.with(|d| d.borrow().clone()));
    let _defs = take_definitions_for(&consts, &mut rows).map_err(|e| err(&e))?;
    let poi_partners = if poi_partners.is_empty() { poi_partners } else { with_partner_rows(&poi_partners, &rows[1..]) };
    let source: &str = &rows[0];
    // 「…」の読み方の文は、この行の式を読んだ分だけ（定義の行の分は、その行を描くときに出す。文書 19 の EL1）
    let _ = ellipsis::take_readings();
    LAST_POI.with(|p| p.borrow_mut().clear());
    LAST_POI_INFO.with(|p| p.borrow_mut().clear());
    let _ = equation::take_last_shape();
    let _ = equation::take_last_system();
    let _ = section_exact::take();
    LAST_SEQUENCE_TABLE.with(|p| p.borrow_mut().clear());
    let _ = equation::take_last_explicit();
    let _ = value::take();
    equation::reset_row_marks();
    expand::set_ode_init(ODE_INIT_SRC.with(|s| std::mem::take(&mut *s.borrow_mut())).split('\n').map(String::from).collect());
    expand::set_ode_start_from(ODE_START_SRC.with(|s| std::mem::take(&mut *s.borrow_mut())));
    expand::set_ode_section(ODE_SECTION_SRC.with(|s| s.borrow_mut().take()));
    ODE_EXACT.with(|x| *x.borrow_mut() = ode_exact_parse(&ODE_EXACT_SRC.with(|s| std::mem::take(&mut *s.borrow_mut()))));
    let geodesic_src = GEODESIC_SRC.with(|s| std::mem::take(&mut *s.borrow_mut()));
    // 原点を通る直線・平面（ker・Im）を、表示範囲の箱を覆う長さで作るための、原点から箱の最も遠い角までの距離
    expand::set_view_x(real[0], real[1]);
    expand::set_view_box(real);
    expand::set_reach((0..3).map(|a| real[2 * a].abs().max(real[2 * a + 1].abs()).powi(2)).sum::<f64>().sqrt());
    equation::set_weierstrass_polar(WEIERSTRASS_STYLE.with(|s| s.replace(false)));
    {
        let (polar, lines) = CONFORMAL_STYLE.with(|s| s.replace((false, 16)));
        equation::set_conformal_style(polar, lines);
        let (step, staged) = LINEAR_STYLE.with(|s| s.replace((0.0, false)));
        equation::set_linear_style(step, staged);
    }
    equation::set_epicycles_order(!EPICYCLES_BY_K.with(|s| s.replace(false)));
    // 入れ子の … を描く段（文書 19 の D13。[`ellipsis_style`]）
    let _stage = nest::set_stage(Some(ELLIPSIS_STAGE.with(|s| s.replace(f64::NAN))));
    // IFS のカオス・ゲームの点の数（文書 3 の I1。[`ifs_style`]）
    ifs::set_points(IFS_POINTS.with(|s| s.replace(0)) as usize);
    // 流れの絵（B0）。build の後にこれを見て画像を作る（LIC は B3、吸引域は B5）
    let flow = FLOW_STYLE.with(|s| s.borrow_mut().take());
    let ftle_opt = FTLE_STYLE.with(|s| s.replace(FtleStyle::default()));
    let _ = equation::take_flat_gpu();
    // 断面の積分 A(c)（文書 10 の SL6）: 図形は作らず、3 次元の式として読んで（2D の切り口・位置を入れない）縦の座標ごとの 2 重積分だけ
    if let Some((lo, hi, count)) = slice_spec {
        let mut own = space.clone();
        own.flat_slice = false;
        own.flat_pos = 0.0;
        equation::set_flat_view(false);
        // 座標系の座標面（SL13・D24）: 式に座標面の写像を代入し、横・奥・縦 = 座標系の座標の値の 3 変数の式にする。
        // 範囲は座標の作る範囲（plot の範囲 = 横, 奥, 縦）。面積要素を掛けた本当の面積の積分
        let surf = match surface_spec.as_ref().filter(|_| space.flat_slice) {
            Some((map, names, order)) => {
                if !coord_src.trim().is_empty() {
                    return Err(err("座標系を選んだ式の、座標面の断面の積分は計算できません"));
                }
                let mut m = equation::compile_surface_map(map, names, order, &consts).map_err(|e| JsError::new(&e))?;
                m.volume = true;
                Some(std::rc::Rc::new(m))
            }
            None => None,
        };
        own.surface = surf.clone();
        let compiled = equation::compile_with(source, &consts, &own).map_err(|e| JsError::new(&e))?;
        let done = equation::take_surface();
        if surf.is_some() && done.count == 0 {
            return Err(err("この式は、座標面の断面の積分を計算できません"));
        }
        let target = slice_area::target(&compiled).map_err(|e| JsError::new(&e))?;
        let plot_dom = mesh::Domain { lo: [domain[0], domain[2], domain[4]], hi: [domain[1], domain[3], domain[5]] };
        let home_dom = match home {
            Some(h) if surf.is_none() => mesh::Domain { lo: [h[0], h[2], h[4]], hi: [h[1], h[3], h[5]] },
            _ => plot_dom,
        };
        let r = match &surf {
            Some(m) => {
                let ranges = [(domain[0], domain[1]), (domain[2], domain[3]), (domain[4], domain[5])];
                let jac = surface::Jacobian::new(m, &consts, ranges).map_err(|e| JsError::new(&e))?;
                slice_area::slice_area_on_surface(&target, jac, home_dom, lo, hi, count as usize)
            }
            None => slice_area::slice_area(&target, home_dom, lo, hi, count as usize),
        }
        .map_err(|e| JsError::new(&e))?;
        let mut m = MeshResult::blank(flat);
        m.kind = format!("断面の積分（{}）", target.what);
        m.slice_area = r.pack();
        m.used_params = compiled.used_params();
        return Ok(m);
    }
    equation::set_flat_view(flat);
    // ニュートン法の根を探す範囲（文書 3 の F3）
    // 脱出時間・ニュートン法の図の平面の範囲（深い拡大なら f64 の絶対の座標に直す。文書 3 の K1）
    let local_rect = [domain[0], domain[1], domain[2], domain[3]];
    let fractal_rect = deep.as_ref().map_or(local_rect, |d| d.abs_rect(local_rect));
    fractal::set_view_rect(fractal_rect);
    // 座標系の座標面で切る（SL12）: 座標系の式を作っておく（式は compile_chains が座標面の上の式にする）
    if let Some((map, names, order)) = surface_spec.as_ref().filter(|_| space.flat_slice) {
        // 座標系を選んだ式（自動の座標系・写像の行・ほかの座標系）は描かない。同じ座標系の式は、画面が座標系の式を送らずに名前だけを送る
        if !coord_src.trim().is_empty() {
            let mut m = MeshResult::blank(flat);
            m.kind = "座標系を選んだ式（座標面の断面では描きません）".into();
            return Ok(m);
        }
        let m = equation::compile_surface_map(map, names, order, &consts).map_err(|e| JsError::new(&e))?;
        space.surface = Some(std::rc::Rc::new(m));
    }
    // 方向微分の学習表示（文書 2 の W2）: 切り口の曲線の半径は表示範囲の横の幅の 1/4。この compile の間だけ効く
    directional::set_lesson((flags & FLAG_DIRECTIONAL != 0).then(|| (real[1] - real[0]) / 4.0));
    diagram::set_request(diagram_spec.map(|s| s.0));
    diagram::set_pixels(diagram_spec.and_then(|s| s.1));
    expand::take_series_stage();
    // 分野ごとの見方の機能（文書 25）に渡すもの。注目する点だけの頼みでは、絵は要らない
    views::set_param_box(&range_of);
    let views_entered = views::enter(real, flat, flags & FLAG_NO_REFINE != 0, !poi_only, &view_settings);
    let reading = log_axes::reading(logs);
    // 要素の全部が分かる集合は、「像集合（近似）」でなく有限集合と言う（文書 33 の TI13）
    let compiled = equation::compile_with(source, &consts, &space).map(|p| views::set_size::name(source, p, &consts, &space));
    drop(reading);
    // 今までの道で描いた絵の上に重ねる絵
    let mut overlay = views::take_overlay();
    equation::mark_value_scene(overlay.as_ref().is_some_and(|s| s.value_only) || exterior::only_value(source));
    // 跳びの端に ○● を描くか（文書 25 の FV20。⚙ の 1 項目）
    let jump_ends = views::settings().on("jumps", holes::JUMP_ENDS);
    // 曲面の法線・主方向・平行移動（文書 30 の DF6。面を作った後に重ねる）
    let surface_view = Some(views::settings()).filter(|s| !poi_only && views::surface_geometry::wanted(s));
    // 面積を座標面ごとの寄与に分けて塗る（⚙。[`areas::surface`]）
    let area_view = Some(views::settings()).filter(|s| !poi_only && areas::surface::wanted(s));
    // 影の色分け（⚙「隠れた成分の値で色を付ける」）
    let hidden_color = views::settings().on("hiddenColor", false);
    // 色にする座標の番号と、色の範囲の半幅（軸の多い空間。無ければ、隠れた座標の 1 つ目・値のある範囲）
    let color_axis = views::settings().text("hiddenColorAxis").and_then(|v| v.trim().parse::<usize>().ok()).filter(|k| *k < space.dims);
    let color_half = views::settings().number("hiddenColorHalf", 0.0);
    let steady_color = space.dims > many_axes::DENSE && color_half > 0.0;
    drop(views_entered);
    // 座標を含む ∞ の Σ・Π を展開したか（文書 19 の D28。⚙ の段 m は、曲線・曲面の陽関数の行だけ。入れ子の … の段 m と同じ）
    let series_used = expand::take_series_stage();
    diagram::set_request(None);
    diagram::set_pixels(None);
    let drawn = diagram::take_drawn();
    directional::set_lesson(None);
    let mut plot = compiled.map_err(|e| JsError::new(&e))?;
    let written = section_exact::take();
    // 脱出時間の図（文書 3 の F2。2D 表示の `@escape` の行だけ。GPU に移せない式は、表示範囲の予備の画像を CPU で作る）
    let scene = fractal::take_scene().filter(|_| flat);
    // 敷き詰めの図（文書 3 の Y1。2D 表示の `@tiling` の行だけ）
    let tiling_out = hyperbolic::take_tiling().filter(|_| flat).map(Box::new);
    // 次元を測る（文書 3 の I4）: 脱出時間の図は、表示範囲を覆う正方形の基準の実装の画像で境目を探す
    let escape_dimension = scene.as_ref().filter(|_| flags & FLAG_DIMENSION != 0).map(|sc| {
        let n = boxdim::escape_size(sc.rule.max_iter);
        (boxdim::escape_dimension(&sc.rule, fractal_rect, n, sc.rule.max_iter, fractal_radius), n)
    });
    let escape_drawn = scene.is_some();
    let last_ifs = ifs::take_last();
    let fractal_out = scene
        .map(|sc| {
            // 深い拡大の回数（文書 3 の K4・D9）: ⚙ の「深さに合わせて増やす」（既定オン）なら、画面の幅から決めた回数まで増やす（脱出時間の行だけ）
            let max_iter = match deep.as_ref() {
                Some(d) if deep_auto && sc.roots.is_none() => perturb::deep_iterations(sc.rule.max_iter, local_rect[1] - local_rect[0], d.k),
                _ => sc.rule.max_iter,
            };
            let rect = fractal_rect;
            // 点の群を動かす見せ方（文書 3 の F5）: `@iterate` の行はいつも、脱出時間・ニュートン法の行は ⚙ で選んだとき
            let moving = sc.iterate.is_some() || motion_style.motion;
            // GPU（32 ビット）では画素の座標が見分けられない表示範囲（K0 の基準点が 0 でない・深い拡大）: f64 の予備の画像で描く（文書 3 の K1）。
            // GLSL はジュリア集合の小窓のために残す（画面は予備の画像があればそれを塗る）
            let cpu = !moving && (deep.is_some() || (origin::active() && !origin::forced()));
            let fallback = |roots: &Option<Vec<num_complex::Complex64>>| match roots {
                // 収束の図（文書 3 の F6 の 3）
                Some(roots) if sc.converge.is_some() => {
                    fractal::converge_fallback(&sc.rule, roots, sc.converge.as_ref().is_some_and(|c| c.own), rect, max_iter)
                }
                // ニュートン法の図（文書 3 の F3）
                Some(roots) => fractal::newton_fallback(&sc.rule, roots, rect, max_iter),
                // 深い拡大: 摂動法の CPU の画像（文書 3 の K2。範囲は画面の座標のまま）。多項式でない規則は f64 の画像と説明
                None if deep.is_some() => {
                    let d = deep.as_ref().expect("深い拡大");
                    perturb::deep_fallback(&sc.rule, &d.re, &d.im, d.k, local_rect, max_iter, fractal_radius, sc.degree).unwrap_or_else(|e| {
                        expand::add_note(&e);
                        fractal::escape_fallback(&sc.rule, rect, max_iter, fractal_radius, sc.degree)
                    })
                }
                // 脱出時間の画素の数も時間で決める（F4 で直した。約 1 秒）
                None => fractal::escape_fallback(&sc.rule, rect, max_iter, fractal_radius, sc.degree),
            };
            // 深い拡大を GPU で描く（文書 3 の K3）: 基準の軌道と差の式を作り、予備の画像（K2 の CPU の摂動法）は作らない。
            // 多項式でない規則は作れないので、今までどおり予備の画像と説明
            let deep_gpu = match deep.as_ref() {
                Some(d) if deep_on_gpu && !moving && sc.roots.is_none() => perturb::deep_gpu(&sc.rule, &d.re, &d.im, d.k, local_rect, max_iter, fractal_radius).ok(),
                _ => None,
            };
            let (glsl, params, values, raster, motion) = match sc.gpu {
                Ok(g) if deep_gpu.is_some() => (g.glsl, g.params, g.values, None, None),
                Err(_) if deep_gpu.is_some() => (String::new(), Vec::new(), Vec::new(), None, None),
                Ok(g) if cpu => {
                    let raster = fallback(&sc.roots);
                    (g.glsl, g.params, g.values, Some(raster), None)
                }
                Ok(g) => (g.glsl, g.params, g.values, None, None),
                Err(_) if moving => {
                    let shape = sc.iterate.unwrap_or(fractal::IterShape::Complex);
                    let path = fractal::motion_path(&sc.rule, shape, sc.roots.as_deref(), &motion_style, rect)?;
                    (String::new(), Vec::new(), Vec::new(), None, Some(path))
                }
                Err(_) => (String::new(), Vec::new(), Vec::new(), Some(fallback(&sc.roots)), None),
            };
            // 深い拡大では、予備の画像の範囲を画面の座標（中心からのずれ ÷ 10^k）に戻す。ジュリア集合の小窓は出さない（押した点の座標が画面の座標のため）
            let raster = raster.map(|mut r| {
                if deep.is_some() {
                    r.rect = local_rect;
                }
                r
            });
            let julia = sc.julia && deep.is_none();
            // 深い拡大に入れるか（文書 3 の K2: 規則が多項式なら摂動法で描ける）
            let deep_ok = sc.roots.is_none() && perturb::poly_rule(&sc.rule).is_ok();
            // 軌道の罠の点の既定（文書 3 の F8 の 3）。脱出時間の行だけ
            let trap = if sc.roots.is_none() && sc.iterate.is_none() { fractal::trap_seed(&sc.rule) } else { None };
            Ok::<_, String>(Box::new(FractalOut { glsl, params, values, max_iter, radius: fractal_radius, degree: sc.degree, raster, roots: sc.roots, julia, iterate: sc.iterate.is_some(), motion, converge: sc.converge, deep_ok, deep_gpu, critical: sc.critical, trap }))
        })
        .transpose()
        .map_err(|e| JsError::new(&e))?;
    // 2D の切り口の位置でずらした式の、ずらす前の式（画素ごとの描き方の式を作る。文書 10 の SL1）
    let flat_gpu = equation::take_flat_gpu();
    // 座標面の断面で描いた行の記録（SL12）
    let surface_done = space.surface.as_ref().map(|_| equation::take_surface());
    // 定数の式の値（文書 2 の V0）。範囲で重ねるパラメータは値が 1 つに決まらないので、使えば値なし
    let values = {
        let mut ps = consts.clone();
        for (n, _, _) in &space.param_ranges {
            ps.remove(n);
        }
        let v = match &plot {
            equation::Plot::Limit { report, .. } => report.value().ok().map(|v| value::real(v, true)),
            // 多変数の極限: どの経路でも近づいて見えるときだけ、その値（存在しないときは値なし。文書 2 の X0）
            equation::Plot::MultiLimit(m) => m.report.value().ok().map(|v| value::real(v, true)),
            // ベクトルの極限: 全部の成分が有限の値に近づくときだけ、その組（文書 2 の X6）
            equation::Plot::VectorLimit(v) => v.values(),
            // → の左が式の極限: 全部の行き先で同じ値に近づくときだけ、その値（文書 2 の X5）
            equation::Plot::PreimageLimit(p) => p.value().ok().map(|v| value::real(v, true)),
            _ => value::of_exprs(&value::take(), &ps, expand::numeric_used()),
        };
        value::flatten(v.as_ref())
    };
    // 点での方向微分の確かめ（文書 2 の W1）
    let ddir = expand::directional_report();
    // 複素積分の図と留数定理の表（文書 6 の Z4）
    let contour = expand::contour_report();
    // 座標面の断面（SL12）で、描く種類の行が無かった: 図形なし（値・パラメータの定義はそのまま）
    if let Some(done) = surface_done.as_ref().filter(|d| d.count == 0) {
        if !matches!(plot, equation::Plot::Param { .. }) {
            let mut m = MeshResult::blank(flat);
            m.kind = if values.is_empty() {
                format!("{}（座標面の断面では描きません）", done.skipped.clone().unwrap_or_else(|| plot.kind_label()))
            } else {
                plot.kind_label()
            };
            m.values = values;
            m.contour = contour;
            m.used_params = plot.used_params();
            m.defs = (expand::used(), expand::def_line());
            return Ok(m);
        }
    }
    // 座標面の断面の式は、画面の位置に置いた座標系の座標の平面の式（回転・断面の値は代入済み）。描くのはその平面の上で
    let orig_space = space.clone();
    let surface_drawn = surface_done.as_ref().is_some_and(|d| d.count > 0);
    let space = if surface_drawn { equation::surface_plane(&orig_space) } else { space };
    if let Some(done) = surface_done.as_ref().filter(|_| surface_drawn) {
        SURFACE_RANGE.with(|r| *r.borrow_mut() = done.range.clone());
        if hidden.first().is_some_and(|&m| m == 2.0 || m == 3.0 || m == 5.0) {
            expand::add_note("座標面の断面では、表示していない座標の値の見せ方は使いません");
        }
    }
    if flags & FLAG_SEQUENCE_TABLE != 0 {
        if let equation::Plot::Points { sequence: Some(sequence), .. } = &plot {
            LAST_SEQUENCE_TABLE.with(|p| *p.borrow_mut() = sequence.table(&consts));
        }
    }
    // 注目する点（点を押すと値が出る機能）: 画面側が頼んだとき（ビット 4。動かしている間は頼まない）。
    // 3D は陽関数だけ（前からの道）、2D は陰関数・媒介変数の曲線・座標系の行も（文書 15 の PI3）
    if flags & 16 != 0 && !surface_drawn {
        let d = real;
        let (poi, info) = if flat {
            let proxy = PERF_PROXY.with(|p| p.get()) && !expand::numeric_used();
            let range = |name: &str| {
                expand::param_range(name)
                    .or_else(|| space.param_ranges.iter().chain(range_of.iter()).find(|(n, _, _)| n == name).map(|(_, a, b)| (*a, *b)))
                    .unwrap_or((0.0, std::f64::consts::TAU))
            };
            log_points_of_interest(&plot, &coord_src, &d, logs, poi_view, &consts, &space, proxy, &range, &poi_partners)
        } else if coord_src.trim().is_empty() {
            match (&plot, equation::take_last_explicit()) {
                (equation::Plot::Explicit { rotated: false, .. }, Some((axis, e, shown))) => (poi::widen(&critical::points_of_interest(axis, &e, &shown, &d, &consts, flat)), vec![0.0, 0.0]),
                _ => (Vec::new(), vec![0.0, 0.0]),
            }
        } else {
            (Vec::new(), vec![0.0, 0.0])
        };
        LAST_POI.with(|p| *p.borrow_mut() = poi);
        LAST_POI_INFO.with(|p| *p.borrow_mut() = info);
    }
    // 注目する点だけの頼み（PI2）: 図形は作らずに返す
    if poi_only {
        return Ok(MeshResult::blank(flat));
    }
    if !coord_src.trim().is_empty() && matches!(plot, equation::Plot::Conformal(_)) {
        return Err(err("写像の行には座標系を選べません（写像の行がそれ自身の移行を持つため）"));
    }
    if !coord_src.trim().is_empty() && matches!(plot, equation::Plot::Field { .. }) {
        return Err(err("座標系を選んだ式では、ベクトル場は描けません（成分をどの向きで読むかが決まらないため）"));
    }
    // 真か偽かを答える行の証拠の図は、直交座標だけ。答えの文は座標系によらないので、誤りにせず図だけを外す（文書 33 の TS2）
    if !coord_src.trim().is_empty() && overlay.as_ref().is_some_and(|s| s.feature == "evidence") {
        overlay = None;
    }
    // 真偽の文だけで、描くもの（面・線・点）の無い行も
    if let equation::Plot::Scene(s) = &plot {
        if !coord_src.trim().is_empty() && s.problem.is_none() && s.only_says_truth() {
            expand::set_kind(s.kind.clone());
            s.notes.iter().for_each(|n| expand::add_note(n));
            plot = equation::Plot::Multi(Vec::new());
        }
    }
    if !coord_src.trim().is_empty() && (overlay.is_some() || matches!(plot, equation::Plot::Scene(_))) {
        return Err(err("この行には座標系を選べません（⚙ の座標系を直交座標に戻してください）"));
    }
    let dom = mesh::Domain { lo: [domain[0], domain[2], domain[4]], hi: [domain[1], domain[3], domain[5]] };
    // 対数の軸（文書 25 の FV23b）で描かない種類・設定の行: 図形なしで、説明だけ（値・パラメータの定義はそのまま）
    let log_drawn = if logs.any() { log_axes::rewrite(&plot, logs, &space, dom) } else { log_axes::Drawn::Keep };
    if logs.any() {
        let settings = space.rotation_matrix().is_some() || !coord_src.trim().is_empty() || surface_drawn || hidden.first().is_some_and(|&m| m == 2.0 || m == 3.0 || m == 5.0);
        let colored = !matches!(complex_mode, mesh::ComplexMode::Off | mesh::ComplexMode::Param) && !matches!(plot, equation::Plot::Param { .. } | equation::Plot::Scene(_));
        if settings || colored || escape_drawn || tiling_out.is_some() || flow.is_some() || matches!(log_drawn, log_axes::Drawn::Refuse) {
            let mut m = MeshResult::blank(flat);
            let label = if colored { "複素数の色分け".into() } else if escape_drawn || tiling_out.is_some() { "フラクタル・敷き詰めの図".into() } else { expand::kind_label().unwrap_or_else(|| plot.kind_label()) };
            m.kind = format!("{label}（{}）", log_axes::REFUSED);
            m.values = values;
            m.contour = contour;
            m.used_params = plot.used_params();
            for n in expand::used_params() {
                if !m.used_params.contains(&n) {
                    m.used_params.push(n);
                }
            }
            m.params = plot.param_vars();
            m.defs = (expand::used(), expand::def_line());
            return Ok(m);
        }
        if let equation::Plot::Scene(s) = &mut plot {
            log_axes::scene(s, logs, dom);
        }
        if let Some(s) = &mut overlay {
            log_axes::scene(s, logs, dom);
        }
    }
    // 分野ごとの見方の機能の絵（文書 25）
    let mut scene_out = match &plot {
        equation::Plot::Scene(s) => Some(s.pack(false)),
        _ => overlay.map(|s| s.pack(true)),
    };
    let coord = if coord_src.trim().is_empty() {
        None
    } else {
        Some(equation::compile_coord_map(&coord_src, &consts, &space).map_err(|e| JsError::new(&e))?)
    };
    // 「縦を媒介変数にする」は複素平面の図形だけの設定。陽関数では色分けしない
    if complex_mode == mesh::ComplexMode::Param {
        complex_mode = mesh::ComplexMode::Off;
    }
    let size = (0..3).map(|a| (dom.hi[a] - dom.lo[a]).powi(2)).sum::<f64>().sqrt();
    let stop_reach = (0..3)
        .map(|a| {
            let (lo, hi) = match home {
                Some(h) => (dom.lo[a].min(h[2 * a]), dom.hi[a].max(h[2 * a + 1])),
                None => (dom.lo[a], dom.hi[a]),
            };
            lo.abs().max(hi.abs())
        })
        .fold(0.0, f64::max);
    // 媒介変数の範囲（範囲で重ねるパラメータならスライダーの範囲。指定が無ければ 0〜2π）
    let range = |name: &str| {
        // 集合の条件で決めた媒介変数の範囲（{(cos t, sin t) | 0 ≤ t ≤ π}）が最優先
        if let Some(r) = expand::param_range(name) {
            return r;
        }
        space
            .param_ranges
            .iter()
            .chain(range_of.iter())
            .find(|(n, _, _)| n == name)
            .map(|(_, a, b)| (*a, *b))
            .unwrap_or((0.0, std::f64::consts::TAU))
    };
    // 点を調べる（PT1）の欄: 欄の誤りは説明に出して、図形は描く
    let probe = if probe_src.is_empty() {
        None
    } else if logs.any() {
        expand::add_note("対数の軸では、点を調べる は使えません");
        None
    } else {
        probe_spec(&probe_src, &consts, if flat { 2 } else { 3 }).map_err(|e| expand::add_note(&format!("点を調べる: {e}"))).ok()
    };
    let ctx = Ctx {
        params: &consts,
        space: &space,
        dom,
        size,
        stop_reach,
        resolution: resolution.clamp(2, 1000) as usize,
        implicit_resolution: implicit_resolution.clamp(2, 300) as usize,
        complex_mode,
        walls,
        flat,
        flat_slice: flat && flat_slice,
        layers: layers.clamp(1, 12) as usize,
        refine: flags & FLAG_NO_REFINE == 0,
        implicit_refine: if flags & FLAG_NO_REFINE != 0 {
            mesh::Refine::Light
        } else if flags & FLAG_THOROUGH != 0 {
            mesh::Refine::Thorough
        } else {
            mesh::Refine::Normal
        },
        edges: flags & FLAG_EDGES != 0,
        outline: flags & FLAG_OUTLINE != 0,
        section: flags & FLAG_SECTION != 0,
        local: flags & FLAG_LOCAL != 0,
        range: &range,
        view: space.view(perspective),
        region_fog: !flat && hidden.first().is_some_and(|&m| m == 6.0),
        tall,
        keep_source,
        set_paint: flat && set_paint,
        set_components: flat && set_components,
        probe,
        set_terms,
        paint_pos: if flat { flat_pos } else { 0.0 },
        // ためた格子（SL5）は座標面の断面では作らない（画素ごとの描き方が位置 c によらないので、位置を動かしても頼み直さない）
        volume: if flat && !surface_drawn { volume_spec.map(|(n, z0, z1)| (n as usize, z0 as usize, z1 as usize)) } else { None },
        home: match home {
            Some(h) => mesh::Domain { lo: [h[0], h[2], h[4]], hi: [h[1], h[3], h[5]] },
            None => dom,
        },
        home_set: home.is_some(),
        knot_gap: if flat { knot_gap } else { 0.0 },
        multiplicity: multiplicity_spec.filter(|_| flat && !logs.any()),
        jump_ends,
        logs: log_axes::Logs::default(),
    };
    // 対数の軸（文書 25 の FV23b）: 本当の値の範囲で作る図形（解曲線・像集合など）の範囲。式を置き換えた行は `plot` を置き換えた式にして、
    // 元の式（関係・凸性・逆関数の枝など、本当の値で調べるもの）は `original` に残す
    let real_ctx = logs.any().then(|| {
        let real_dom = logs.real_domain(dom);
        let real_home = logs.real_domain(ctx.home);
        let far = |d: &mesh::Domain| (0..3).map(|a| d.lo[a].abs().max(d.hi[a].abs())).fold(0.0, f64::max);
        Ctx { dom: real_dom, home: real_home, size: (0..3).map(|a| (real_dom.hi[a] - real_dom.lo[a]).powi(2)).sum::<f64>().sqrt(), stop_reach: far(&real_dom).max(far(&real_home)), logs, ..ctx.clone() }
    });
    let map_real = matches!(log_drawn, log_axes::Drawn::Real);
    let mut original = None;
    if let (log_axes::Drawn::Plot(p), Some(c)) = (log_drawn, &real_ctx) {
        if log_axes::loses(&plot, logs, c.dom, &space, &range) {
            log_axes::note_lost();
        }
        original = Some(std::mem::replace(&mut plot, p));
    }
    // 表示していない座標の見せ方（2D 表示では今までどおり断面。ただし値の見せ方（断面の塗り分け・伝達関数・F の値）は、
    // 2D では断面の値の塗り。文書 10 の SL3）。3 変数の関数は見せ方によらず自分の描き方
    let hidden_on = hidden.first().is_some_and(|&m| m >= 1.0 && (!flat || m == 2.0 || m == 3.0 || m == 5.0))
        && !matches!(plot, equation::Plot::Scalar { .. } | equation::Plot::Scene(_))
        && !surface_drawn;
    if coord.is_some() && hidden_on && hidden.first().is_some_and(|&m| m == 3.0 || m == 5.0 || m == 6.0) {
        return Err(err("座標系を使う式では、伝達関数・霧の見せ方は使えません"));
    }
    // 流れの絵を帯に分けて計算する途中の段階（計画・帯の行）では、図形は作らない（返す結果は捨てられる。B8）
    let quick = flow.is_some() && matches!(raster_mode, RasterMode::Plan { .. } | RasterMode::Rows { .. } | RasterMode::Slice { .. });
    // リーマン面（文書 1 の R2）: 複素数の色分けの陽関数を、全部の枝をつなげた面で描く（⚙ のビット 14）。
    // ⚙ に出すか（多価の関数か）は、⚙ を切っていても調べる（値の集合の式を作るだけ。描き方は変えない）
    let riemann_on = flags & FLAG_RIEMANN != 0;
    let riemann_src = if !quick
        && !flat
        && !hidden_on
        && coord.is_none()
        && flags & FLAG_LOCAL == 0
        && !matches!(ctx.complex_mode, mesh::ComplexMode::Off | mesh::ComplexMode::Param)
    {
        // 回した陽関数（Tilted）は、⚙ を切っていても回転を 0 にした式で多価かを調べる（調べないと ⚙ のチェックが消え、
        // 4 次元で回した表示で一度外すと二度と付けられなかった。2026-12-10 の文書 1 の区切り）
        riemann_source(&plot, source, &consts, &space)
    } else {
        None
    };
    let riemann_branches = riemann_src.as_ref().and_then(|r| riemann_branches(r, &ctx, riemann_sheets));
    // 方程式で書くリーマン面（文書 1 の R4。D5）: 行が ⦃(z, w) ∣ P(z, w) = 0⦄（P は w の 2 次以上の多項式）。
    // 色分けの選択によらず調べる（⚙ を切っていれば今の描き方（像集合）のまま）
    let riemann_eq = if riemann_src.is_none()
        && !quick
        && !flat
        && !hidden_on
        && coord.is_none()
        && flags & FLAG_LOCAL == 0
        && matches!(plot, equation::Plot::SetImage(_))
    {
        riemann_equation(source, &ctx)
    } else {
        None
    };
    let riemann_available = match riemann_branches.as_ref() {
        Some(b) if b.truncated => 2,
        Some(b) if b.len() > 1 => 1,
        _ if riemann_eq.is_some() => 3,
        _ => 0,
    };
    let mut riemann_info = Vec::new();
    let riemann_built = match (riemann_src.as_ref(), riemann_branches.as_ref()) {
        (Some(r), Some(br)) if riemann_on && br.len() > 1 => match build_riemann(r, br, &ctx) {
            Ok((b, info)) => {
                riemann_info = info;
                Some(b)
            }
            Err(e) => {
                expand::add_note(&e);
                None
            }
        },
        // 枚数の欄を 1 にした log: 値の集合が 1 つなので、今の描き方（主値）で描く
        (Some(_), Some(br)) if riemann_on && br.truncated => {
            expand::add_note("1 枚なので、主値だけを今の描き方で描く");
            None
        }
        _ => match riemann_eq.as_ref() {
            Some((r, roots)) if riemann_on => match build_riemann(r, roots, &ctx) {
                Ok((b, info)) => {
                    riemann_info = info;
                    Some(b)
                }
                Err(e) => {
                    expand::add_note(&e);
                    None
                }
            },
            _ => None,
        },
    };
    let riemann_drawn = riemann_built.is_some();
    // 特殊関数の代理（Q1）: 形を作る式だけを差し替えて作る。ほかの所（区間演算・GLSL・除外の印・曲率・定数の値）は元の式。
    // 数値の手続き（定積分・極限・∞ までの和・差分の導関数）を通った式は使わない（D7。積分は和に展開されて命令に混ざり、
    // 差分の導関数は代理の誤差を 1/h 倍に広げる）
    let proxied = if quick || hidden_on || riemann_drawn || !PERF_PROXY.with(|p| p.get()) || expand::numeric_used() {
        None
    } else {
        proxied_plot(&plot, &ctx)
    };
    let mut built = if quick {
        Ok(Built::default())
    } else if let Some(b) = riemann_built {
        Ok(b)
    } else if hidden_on {
        build_hidden(&hidden, source, &consts, &plot, &ctx)
    } else {
        build(proxied.as_ref().unwrap_or(&plot), real_ctx.as_ref().filter(|_| map_real).unwrap_or(&ctx))
    }
    .map_err(|e| JsError::new(&e))?;
    if let Some(c) = real_ctx.as_ref().filter(|_| map_real) {
        log_axes::map_built(&mut built, logs, &ctx, c.dom);
    }
    if proxied.is_some() {
        expand::add_note(PROXY_NOTE);
    }
    // 2D の切り口の位置 c で式をずらしたとき: 画素ごとの描き方の式は、ずらす前の式から作る（c は uniform の uPos で渡すので、
    // GLSL は c によらない）。ずらした式から作った GLSL は c を畳み込んであり uPos と合わないので、作れなければ使わない（メッシュで描く）
    // 値の塗り（SL4）の式は、はじめからずらす前の式で作ってある（位置 c は uPos）
    if ctx.flat_pos() != 0.0 && built.gpu2d.is_some() && !built.value_paint {
        if let (true, source) = &flat_gpu {
            built.gpu2d = source.as_ref().and_then(|s| match if logs.any() { log_axes::rewrite(s, logs, &space, dom) } else { log_axes::Drawn::Keep } {
                log_axes::Drawn::Plot(s) => unshifted_gpu2d(&s, &plot, &ctx),
                _ => unshifted_gpu2d(s, &plot, &ctx),
            });
        }
    }
    // 座標面の断面（SL12 の道 1）: 画素ごとの描き方は、代入する前の式と座標系の写像の GLSL にする（座標系・画面に置く座標の並び・
    // 式だけで決まり、位置 c・回転・断面の値・スライダーは uniform）。恒等式（座標面がちょうど式の面）は、領域の塗りのまま。
    // 代入した式が陽関数の曲線（円柱の r 一定で z = x → z = c cos θ）になって平面の道では GLSL が無いときも、代入する前の関係の行から作る
    if let Some(done) = surface_done.as_ref().filter(|_| surface_drawn) {
        let drawn = built.gpu2d.is_some() || built.value_paint || built.curve;
        if let Some(g) = done.gpu.as_ref().filter(|g| drawn && (g.value == built.value_paint) && !built.kind.contains("恒等式")) {
            if let Ok(s) = gpu2d::scene_mapped(g) {
                built.gpu2d = Some(with_affine(s, &orig_space, &g.params));
            }
        }
        if let Some(sm) = &orig_space.surface {
            let mut label = space.clone();
            label.coord_names = Some(sm.placed_names());
            built.kind = equation::rename_kind(&built.kind, &label);
        }
    }
    // 流れの絵（文書 4 の B3 LIC・B4 FTLE・B5 吸引域）: 画素ごとの値の画像。2D 表示だけ。
    // 帯に分けて計算するとき（B8）は、計画・帯の行の段階では画像を作らず、数の配列を RASTER_OUT に置く
    let mut raster_out = None;
    if let Some(style) = flow.as_ref() {
        match flow_target(&plot, &ctx, style) {
            None => {}
            Some(Err(e)) => expand::add_note(&e),
            Some(Ok(target)) => match flow_picture(&target, &ctx, style, &ftle_opt, &consts, flags & FLAG_NO_REFINE != 0, raster_mode) {
                Ok(Some((r, text, marks))) => {
                    match target {
                        // time は「矢印も描くか」（1 なら LIC と矢印、0 なら LIC だけ。D8）
                        FlowTarget::Lic(..) if style.time <= 0.5 => {
                            built.inner = mesh::Mesh::default();
                            built.kind = if built.outline.0.is_empty() { format!("{text}とベクトル場") } else { format!("{text}とベクトル場・流線") };
                        }
                        FlowTarget::Basin(..) | FlowTarget::Basin3(..) => {
                            built.kind = format!("{text}と{}", built.kind);
                            built.marks = (marks.clone(), marks);
                        }
                        _ => built.kind = format!("{text}と{}", built.kind),
                    }
                    raster_out = Some(r);
                }
                Ok(None) => {}
                Err(e) => expand::add_note(&e),
            },
        }
        // 3 次元の場・3 つの状態の式の断面は、断面の位置で絵が変わる（画面は位置を変えたら頼み直す。SL9）
        if let Some(Ok(target)) = flow_target(&plot, &ctx, style) {
            if target.sliced() {
                built.uses_vertical = true;
                LAST_USES_VERTICAL.with(|c| c.set(true));
            }
        }
    }
    // 同値類の行（文書 13 の QT0）: 情報の行の数と、⚙「類ごとに塗る」の画像（2D 表示で、核の形のときだけ）
    let class_out = relation::class::take();
    if let (Some(c), Some(spec)) = (&class_out, class_spec) {
        if spec.paint && flat && logs.any() {
            expand::add_note("対数の軸では、類ごとの塗りは描きません");
        } else if spec.paint && flat && raster_out.is_none() {
            let view = if spec.view.iter().all(|v| v.is_finite()) { spec.view } else { [domain[0], domain[1], domain[2], domain[3]] };
            raster_out = relation::class::paint(c, &consts, view, spec.px);
        }
    }
    // 線形の系の平衡点の種類（文書 18 の PP6）: 状態 2 つの常微分方程式・2D のベクトル場の行が 1 次式なら、説明の後ろに足す
    if let Some(text) = linear_kind::note(&plot, flat) {
        built.kind = format!("{} · {text}", built.kind);
    }
    // 曲率の色分け（計画 N2）: 3D の曲面（陽関数・陰関数・媒介変数の曲面）の頂点に、ガウス曲率・平均曲率を付ける
    let curvature_available = !flat
        && !hidden_on
        && coord.is_none()
        && n == 3
        && flags & FLAG_LOCAL == 0
        && !riemann_drawn
        && curvature_target(&plot, ctx.complex_mode, dom);
    let mut curvature_on = false;
    if let Some(which) = curvature::Which::from_flags(flags) {
        if curvature_available {
            curvature_on = apply_curvature(&plot, &mut built, which, &ctx);
        } else if !flat {
            expand::add_note("曲率の色分けは、この式では使えません");
        }
    }
    // 影の色分け: 4 成分以上の点の曲線・曲面・立体を、表示していない座標（1 つ目）の値の色で塗る（⚙「隠れた成分の値で色を付ける」）
    let hidden_colored = !flat && coord.is_none() && flags & FLAG_LOCAL == 0 && hidden_color && color_by_hidden(&plot, &mut built, &space, color_axis, color_half);
    if let Some(settings) = area_view.filter(|_| !flat && coord.is_none() && flags & FLAG_LOCAL == 0 && scene_out.is_none()) {
        match paint_areas(&plot, &mut built, source, &settings, &ctx) {
            Some(s) => scene_out = Some(s.pack(true)),
            None => expand::add_note("座標面ごとの面積は、成分が 3 つ以上の、媒介変数 2 つの曲面で使えます"),
        }
    }
    // 範囲を決めた色は、写し直しても同じなので、形を覚えてよい（行の回転が変われば、画面が作り直す）
    let hidden_colored = hidden_colored && !steady_color;
    // 位相を調べる（文書 1 の U0）: 媒介変数の曲面は射影する前の形で、陰関数はメッシュで測る。描くものは変えない
    // リーマン面の位相は R3 で出す（今は測らない）
    let topology_source = if flat || hidden_on || coord.is_some() || flags & FLAG_LOCAL != 0 || riemann_drawn {
        None
    } else {
        topology_source(&plot, &built)
    };
    let topology_available = topology_source.is_some();
    // 結び目の図（文書 1 の U4）: 2D 表示の、3 成分以上の媒介変数の曲線・管・絡み数の行
    let knot_available = flat && !hidden_on && coord.is_none() && knot_target(&plot);
    let topology = match topology_source {
        Some(src) if flags & FLAG_TOPOLOGY != 0 => match src {
            TopologySource::Shape => built.shape.as_ref().and_then(topology::measure_shape).map(|t| t.flatten()).unwrap_or_default(),
            TopologySource::Mesh => topology::measure_mesh(&built.inner, dom).flatten(),
        },
        _ => Vec::new(),
    };
    // 次元を測る（文書 3 の I4）: 描くものは変えない
    let dimension = measure_dimension(&plot, &built, flat, [domain[0], domain[1], domain[2], domain[3]], escape_drawn, escape_dimension, last_ifs.as_ref(), flags & FLAG_DIMENSION != 0 && !logs.any());
    // 測地線（計画 N3）: 曲率の色分けと同じ図形で使える。欄の誤りは説明に出して、図形は描く
    let geodesic_vars = if curvature_available { geodesic_names(&plot, &space, &ctx) } else { String::new() };
    let geodesic_on = curvature_available && !geodesic_src.is_empty();
    let geodesic = if geodesic_on {
        trace_geodesics(&plot, &built, &geodesic_src, &consts, &ctx).unwrap_or_else(|e| {
            expand::add_note(&e);
            Vec::new()
        })
    } else {
        Vec::new()
    };
    // 曲面の法線・主方向・平行移動（文書 30 の DF6）: 測地線と同じ図形に、⚙ を入れたときだけ重ねる
    if let Some(settings) = surface_view.filter(|_| scene_out.is_none() && !geodesic_vars.is_empty()) {
        match surface_scene(&plot, &built, source, &settings, &geodesic_vars, &ctx) {
            Ok(s) => scene_out = Some(s.pack(true)),
            Err(e) => expand::add_note(&e),
        }
    }
    // 断面（文書 16 の AC4）は、隠れた座標のスライダーの値で形が変わる（used_params に足して、画面が頼み直すようにする）
    let section_name = built.shape.as_ref().and_then(|s| s.apparent.as_ref()).and_then(|a| match &a.mode {
        apparent::Mode::Section { name, .. } => Some(name.clone()),
        apparent::Mode::Outline => None,
    });
    // 外側の境界で、説明に足した文（射影し直すときに置き換える）と、閉じた面か（切り口のふたを作れる）
    let mut apparent_note = String::new();
    let mut apparent_closed = false;
    // 結び目の図で切る前の線（#369。画面が行をまたいで切り直す）
    let mut knot_lines = Vec::new();
    let mut inner = match &built.shape {
        Some(sh) => {
            let mut m = match &sh.apparent {
                Some(a) => {
                    let (mut m, closed) = apparent::project_closed(a, &ctx.view, dom);
                    // 外側の境界は、作った三角形の数（または標本の面に戻したこと）を説明に足す
                    apparent_note = std::mem::take(&mut m.note);
                    built.kind.push_str(&apparent_note);
                    apparent_closed = closed;
                    // 断面が点・線だけ: 添えの線・点で描く
                    if !flat {
                        built.extra.append(&mut m.edge_lines);
                    }
                    m
                }
                None => mesh::project(sh, &ctx.view, dom),
            };
            if flat {
                // 結び目の図（文書 1 の U4）: 射影した曲線の、下を通る線を交わる所で切る（縦の座標を 0 にする前に、高さで上下を決める）
                if knot_available && ctx.knot_gap > 0.0 && built.curve && sh.grid.is_none() {
                    knot_lines = m.positions.clone();
                    m.positions = tube::diagram_cut(&m.positions, ctx.knot_gap).0;
                }
                m = flat_finish(m, built.curve, ctx.flat_slice, ctx.flat_pos());
            }
            m
        }
        None => built.inner,
    };
    // 対数の軸で、成分がちょうど 0 の点は −∞ になる。線の切れ目にする（描画の側は有限の数か NaN だけを受け取る）
    if logs.any() {
        for p in inner.positions.chunks_exact_mut(3).filter(|p| p.iter().any(|v| v.is_infinite())) {
            p.fill(f32::NAN);
        }
    }
    // 2D の切り口で、射影してから線にした媒介変数表示の曲面
    let curve = built.curve || (ctx.flat_slice && built.shape.is_some());
    // 2D の切り口で、形が切り口の位置によるか（点を作ってから切る曲面・縦の座標を使う式）
    // 値の塗り（3 変数の関数など）は投影でも断面の位置で塗る（文書 10 の 2.4）
    let uses_vertical = (ctx.flat_slice && (built.uses_vertical || (built.shape.is_some() && !built.curve))) || (flat && built.value_paint);
    if flat && built.value_paint {
        // 見せ方で作った 2D の値の塗りは build_2d を通らないので、ここで立てる（画面は位置を変えたら頼み直す）
        LAST_USES_VERTICAL.with(|c| c.set(true));
    }
    // 表示範囲の箱の中だけを残す図形（ker・Im の直線・平面。計画 M7）。回転が変わったら作り直すので、射影する前の形は返さない
    let trimmed = expand::trim_requested();
    if trimmed && coord.is_none() {
        coords::trim_to_domain(&mut inner, dom, curve, flat);
    }
    let mut outline = built.outline;
    let vector_arrows = matches!(plot, equation::Plot::Arrows { .. });
    // 2D の投影で、縦に立った面の代わりに引く線（mesh::flatten）
    outline.0.append(&mut inner.edge_lines);
    // ≠ で除いた所: 曲線なら白丸の点、面・領域なら点線（mark_excluded）
    let mut excluded = expand::take_excluded();
    if logs.any() {
        for (e, p) in &mut excluded {
            (*e, *p) = (logs.expr(e, &space.shown()), logs.field(p));
        }
    }
    let mut holes = built.holes;
    let mut source_holes = built.source_holes;
    let mut source_dashed = built.source_dashed;
    let explicit_surface = match (&plot, &built.shape) {
        (equation::Plot::Explicit { names, rotated: true, .. }, Some(shape)) if !curve && !riemann_drawn => Some((names, shape)),
        _ => None,
    };
    let mut fully_excluded = false;
    if !excluded.is_empty() && coord.is_none() {
        if let Some((names, shape)) = explicit_surface {
            // 回転前の曲面で除外線を求め、再射影でも同じ線を使う。
            let params = space.with_hidden(&consts);
            let names = names.each_ref().map(String::as_str);
            let guards: Vec<_> = excluded.iter()
                .filter_map(|(expr, _)| eval::Program::compile_with(expr, &names, &params).ok()).collect();
            let local = mesh::Mesh {
                positions: shape.points.chunks_exact(n).flat_map(|p| origin::p32(space.axes.map(|a| p[a]))).collect(),
                indices: shape.tris.as_ref().map_or_else(Vec::new, |(_, tris)| tris.clone()),
                ..Default::default()
            };
            let (_, dashed, _) = mark_excluded(&local, false, guards.iter());
            source_dashed.extend(line_in_axes(&dashed, &space));
        } else {
            // 投影後の点に、投影前の高さを使う条件は適用しない。
            let direct = excluded.iter().map(|(_, p)| p).filter(|p| {
                !flat || ctx.flat_slice || (curve && !p.uses_var_index(2))
            });
            let (h, dashed, all) = mark_excluded(&inner, curve, direct);
            holes.extend(h);
            outline.1.extend(dashed);
            if all {
                // 曲線全体が除かれた（y = x, z ≠ 0 の 2D の切り口 z = 0）: 何も描かない
                inner = mesh::Mesh::default();
                holes.clear();
                fully_excluded = true;
                expand::add_note("≠ ですべて除かれる");
            }
        }
    }
    if let equation::Plot::Explicit { axis, names, prog, expr, rotated } = &plot {
        // リーマン面は、白丸（除いた点・定義されない点）の印を付けない（枝ごとに違う所が除かれる）
        if !hidden_on && !riemann_drawn {
            let params = space.with_hidden(&consts);
            let marks = if *rotated && built.curve {
                let ext = rotated_domain(&space, dom);
                rotated_curve_exclusions(expr, prog, names, *axis, &params, ext, &excluded, built.shape.as_ref(), &space, ctx.flat_slice)
            } else if *rotated {
                holes::surface(expr, prog, names, *axis, &params, rotated_domain(&space, dom), &excluded)
            } else if !built.curve || *axis == 2 {
                holes::surface(expr, prog, names, *axis, &params, dom, &excluded)
            } else if !fully_excluded && (ctx.flat_slice || !prog.uses_var_index(1)) {
                holes::curve_exclusions(expr, prog, names, *axis, &params, dom, &excluded, ctx.flat_slice)
            } else {
                Vec::new()
            };
            if *rotated {
                source_holes.extend(mesh::points_in_axes(marks, space.axes, &space.slice));
            } else {
                append_visible_holes(&mut holes, marks, dom, flat, ctx.flat_slice, 0.0, ctx.size);
            }
        }
    } else if let equation::Plot::Implicit { slice_source: Some(source), .. } = &plot {
        if let equation::Plot::Explicit { axis, names, prog, expr, .. } = source.as_ref() {
            let params = space.with_hidden(&consts);
            let ext = rotated_domain(&space, dom);
            let marks = holes::surface(expr, prog, names, *axis, &params, ext, &excluded);
            let local = mesh::points_in_axes(marks, space.axes, &space.slice);
            let mut exact = Vec::new();
            append_visible_holes(&mut exact, local.chunks_exact(n).map(|p| ctx.view.apply(p)), dom, flat, true, 0.0, ctx.size);
            if ctx.complex_mode == mesh::ComplexMode::Off {
                let lines = holes::extruded_lines(expr, prog, names, *axis, &params, ext, false);
                let positions = line_in_axes(&lines, &space);
                let projected: Vec<_> = positions.chunks_exact(n).map(|p| ctx.view.apply(p)).collect();
                let intersections = projected.windows(2).filter_map(|p| {
                    let [a, b] = [p[0], p[1]];
                    if !a.iter().chain(&b).all(|v| v.is_finite())
                        || a[2].abs().max(b[2].abs()) <= ctx.size * 1e-9
                        || (a[2] < 0.0 && b[2] < 0.0) || (a[2] > 0.0 && b[2] > 0.0)
                    {
                        return None;
                    }
                    let t = a[2] / (a[2] - b[2]);
                    Some([a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1]), 0.0])
                });
                append_visible_holes(&mut exact, intersections, dom, flat, true, 0.0, ctx.size);
            }
            if !exact.is_empty() {
                // A tessellated slice can have crossings on both sides of the same tangent point.
                let tolerance = (ctx.size * 1e-6) as f32;
                for p in holes.chunks_exact(3) {
                    if !exact.chunks_exact(3).any(|q| (0..3).all(|i| (p[i] - q[i]).abs() <= tolerance)) {
                        exact.extend_from_slice(p);
                    }
                }
                holes = exact;
            }
        }
    }
    if !fully_excluded {
        let marks = source_holes.chunks_exact(n).map(|p| ctx.view.apply(p));
        append_visible_holes(&mut holes, marks, dom, flat, ctx.flat_slice && !built.curve, ctx.flat_pos(), ctx.size);
        if !curve {
            outline.1.extend(project_dashed(&source_dashed, n, &ctx.view, dom, flat));
        }
    }
    // 陽関数の値がどこでも定義されない（a = 0 の y = 1/a。#263）: 面が無いのは値が複素数だからではないので、理由の文を渡す
    // （画面は「値が実数になりません。⚙ の複素数の色分けで…」の代わりに出す）。描いた頂点が 1 つも無い行だけ、最初の格子（面は 9 × 9 点、
    // 曲線は 401 点）で値が有限の複素数にならない所だけか確かめる
    let undefined_note = match &plot {
        equation::Plot::Explicit { axis, prog, expr, names, rotated: false }
            if !hidden_on && !riemann_drawn && inner.indices.is_empty() && !inner.positions.iter().any(|v| v.is_finite()) =>
        {
            // 実数の式（文書 22 の D11）は値が実数でない所も NaN になる。値が複素数の行（z = √(−1 − x²)）を
            // 「どこでも定義されない」と言わないよう、約束を切ってコンパイルし直した式で確かめる
            let (a, b) = equation::others(*axis);
            let loose = prog
                .is_real_expression()
                .then(|| eval::with_real_strict(false, || eval::Program::compile_with(expr, &[&names[a], &names[b]], &consts).ok()))
                .flatten();
            let prog = loose.as_ref().unwrap_or(prog);
            let (us, vs) = if built.curve {
                let ts = mesh::explicit_curve_grid(dom, *axis);
                let zeros = vec![0.0; ts.len()];
                (ts, zeros)
            } else {
                mesh::explicit_base_grid(dom, 8, *axis)
            };
            let mut out = vec![num_complex::Complex64::new(0.0, 0.0); us.len()];
            prog.eval_batch(&[&us, &vs], &mut out);
            if out.iter().all(|z| !(z.re.is_finite() && z.im.is_finite())) {
                undefined_text(&plot.used_params(), &consts)
            } else {
                String::new()
            }
        }
        _ => String::new(),
    };
    // 点ごとの極限（文書 2 の X7）: 描かない点を、最初の格子の点で理由ごとに数えて説明に出す（形を作るときに計算して覚えてあるので軽い）
    // 座標を使う入れ子の …（文書 19 の EL4）の曲線は、説明が収束する範囲の文（D12）で、周期でくり返す点は点線の枝（nest_lines）
    let mut nest_lines: Vec<f32> = Vec::new();
    let pointwise = match &plot {
        equation::Plot::Explicit { axis, prog, rotated: false, names, .. } if !hidden_on && !riemann_drawn && prog.has_pointwise() => {
            let counts = if built.curve {
                let ts = mesh::explicit_curve_grid(dom, *axis);
                let zeros = vec![0.0; ts.len()];
                let counts = pointwise::count(prog, &[&ts, &zeros]);
                if let (true, Some(m)) = (prog.pointwise_nest(), nest::stage()) {
                    expand::add_note(&format!("入れ子の … を {m} 段で打ち切った値（⚙ の段 m）"));
                } else if prog.pointwise_nest() {
                    let free = if *axis == 0 { 1 } else { 0 };
                    let summary = pointwise::nest_summary(prog, &ts, &names[free], ctx.refine);
                    expand::add_note(&summary.note);
                    for line in &summary.branches {
                        if !nest_lines.is_empty() {
                            nest_lines.extend([f32::NAN; 3]);
                        }
                        for &[t, v] in line {
                            let mut p = [0.0; 3];
                            (p[free], p[*axis]) = (t, v);
                            nest_lines.extend(origin::p32(p));
                        }
                    }
                } else if prog.pointwise_product() {
                    // 座標を含む ∞ の積（文書 19 の EL11・D20）: 収束しない理由ごとの範囲と数
                    let free = if *axis == 0 { 1 } else { 0 };
                    expand::add_note(&pointwise::product_note(prog, &[&ts, &zeros], Some(&names[free]), ctx.refine));
                } else if !prog.pointwise_series() {
                    // 項の多い有限の Σ・Π（BF17）だけの行は極限でないので、点ごとの極限の説明を出さない
                    expand::add_note(&counts.note());
                }
                counts
            } else {
                let (us, vs) = mesh::explicit_base_grid(dom, pointwise::surface_resolution(prog, ctx.resolution), *axis);
                let counts = pointwise::count(prog, &[&us, &vs]);
                if prog.pointwise_product() {
                    expand::add_note(&pointwise::product_note(prog, &[&us, &vs], None, false));
                } else if !prog.pointwise_series() {
                    expand::add_note(&counts.note());
                }
                counts
            };
            Some(pointwise::Counts { nest: prog.pointwise_nest(), ..counts })
        }
        _ => None,
    };
    // 座標を含む ∞ の Σ・Π の行（文書 19 の D28）: ⚙ の段 m（陽関数の曲線・曲面だけ。入れ子の … の段 m と同じ）
    let stage_series = series_used && matches!(plot, equation::Plot::Explicit { .. });
    let multi = if let equation::Plot::MultiLimit(m) = &plot {
        let (paths, values) = std::mem::take(&mut built.multi_paths);
        Some(MultiMesh { report: m.report.clone(), paths, values })
    } else {
        None
    };
    let (vector, vector_source) = if let equation::Plot::VectorLimit(v) = &plot {
        (Some((**v).clone()), std::mem::take(&mut built.limit_source))
    } else {
        (None, Vec::new())
    };
    // → の左が式の極限（文書 2 の X5）: 元の関数の点線は、ベクトルの極限の曲線と同じ欄で渡す
    let (preimage, vector_source) = if let equation::Plot::PreimageLimit(p) = &plot {
        (Some((p.flatten(), p.vars.join(","), p.texts())), std::mem::take(&mut built.limit_source))
    } else {
        (None, vector_source)
    };
    let limit = if let equation::Plot::Limit { report, .. } = &plot {
        let (mut open, mut point) = report.marks();
        let mut source = built.limit_source;
        if logs.any() {
            log_axes::map_line(&mut source, logs, dom);
            log_axes::map_dots(&mut open, logs);
            log_axes::map_dots(&mut point, logs);
        }
        let source_target = coord.as_ref().map_or_else(Vec::new, |c| c.apply_line(&mut source, flat));
        let point_target = coord.as_ref().map_or_else(Vec::new, |c| c.apply_line(&mut point, flat));
        holes.extend(open);
        Some(LimitMesh { report: report.clone(), source, source_target, point, point_target })
    } else {
        None
    };
    // 3D の面: 表示範囲の箱で切れた縁を線にする（真横を向いた面も見える。mesh::box_edge_lines）。
    // 流線（点ごとの値つきの線）・座標系があるときは足さない
    if !flat && !curve && !vector_arrows && coord.is_none() && built.outline_values.is_empty() {
        outline.0.extend(mesh::box_edge_lines(&inner, dom));
    }
    let mut outline_target = (Vec::new(), Vec::new());
    let mut holes_target = std::mem::take(&mut built.holes_target);
    let (mut marks, mut marks_target) = std::mem::take(&mut built.marks);
    let mut extra = built.extra;
    // 小さすぎて見えない・表示範囲から遠い図形: 場所と大きさを言い、寄るボタンに渡す。小さい図形の所には点を打つ
    let mut near = Some(())
        .filter(|_| !flat && coord.is_none() && !hidden_on && !logs.any() && !vector_arrows && scene_out.is_none() && extra.is_empty())
        .and_then(|_| near::look(&plot, inner.positions.chunks_exact(3).filter(|p| p[0].is_finite()).map(origin::abs3), dom));
    // 点につぶれた面・見えない大きさの図形・何も描けなかった行は、空・全部・1 点のどれかを、丸めなしで確かめる。
    // 代数の証明は 1 秒を超えることがあるので、スライダーを動かしている間の下書きでは確かめない（止めた後の本計算で言う）
    let settled = Some(())
        .filter(|_| flags & FLAG_NO_REFINE == 0)
        .filter(|_| !flat && coord.is_none() && !hidden_on && !logs.any() && !vector_arrows && scene_out.is_none() && extra.is_empty() && !origin::active())
        // 連立方程式を解いて点を描いた行は、そのまま
        .filter(|_| inner.positions.is_empty() || !inner.indices.is_empty())
        .and_then(|_| {
            let drawn = inner.positions.chunks_exact(3).chain(outline.0.chunks_exact(3)).map(|p| [p[0], p[1], p[2]].map(f64::from));
            section_point::prove(&plot, &space, dom, drawn, near.as_ref(), written.as_ref(), &written_text)
        });
    if settled.is_some() {
        near = None;
        inner = mesh::Mesh::default();
        outline = Default::default();
    }
    if let Some(n) = near.as_ref().filter(|n| !n.far) {
        let p = origin::p32(n.center);
        extra.extend([p, p, [f32::NAN; 3]].concat());
    }
    // 面も線も描けなかったとき: 空か、1 点か、見つからないだけか。3 次元の行は、何も描いていないときだけ（空間の全体の恒等式は、塗らないと書いてある）
    let bare = inner.positions.is_empty() && extra.is_empty() && outline.0.is_empty();
    let mut section_note = String::new();
    if coord.is_none() && !hidden_on && inner.indices.is_empty() && inner.positions.len() <= 9 && (section_point::cuts(&space) || bare || built.kind.contains("点だけの解")) && extra.is_empty() && !built.kind.contains("恒等式") {
        // もう点を描いた行（連立方程式の点）に「見つかりません」とは言わない
        let found = settled.flatten().or_else(|| section_point::settle(&plot, &space, dom, flat));
        if let Some((note, point)) = found.filter(|f| f.1.is_some() || inner.positions.is_empty()) {
            section_note = note;
            // 断面だけが空なのか、どこにも点が無いのか
            if section_note.contains("空です") && section_point::cuts(&space) {
                if let Some(some) = complex_shadow::swept::anywhere(&source, &consts) {
                    section_note.push_str(if some { "）（ほかの断面には点があります" } else { "）（どの断面も空です" });
                }
            }
            if let Some(p) = point.filter(|_| inner.positions.is_empty() && extra.is_empty()) {
                let p = p.map(|c| c as f32);
                extra.extend([p, p, [f32::NAN; 3]].concat());
            }
        }
    }
    // 関係の判定（文書 13 の RL7）: 関係の定義の行なら、頼みに従って判定し、反例の印（2D 表示の、座標系を使わない行）を足す
    let shown_diagram = drawn.as_ref().and_then(|d| d.diagram.as_ref()).filter(|_| coord.is_none());
    let mut relation: relation::judge::screen::Shown = match &relation_key {
        Some(key) => relation::judge::screen::show_on(expand::def_line().as_deref(), relation_spec, key, &space.with_hidden(&consts), flat && coord.is_none(), shown_diagram),
        None => Default::default(),
    };
    // 有向グラフ（文書 13 の FN1）: ⚙「見せ方」を出すか、図の中の札（2D 表示だけ）
    relation.diagram_available = drawn.as_ref().is_some_and(|d| d.available);
    // 矢印図（文書 13 の FN3）にできる行か・点の色分け（2D 表示だけ）
    relation.diagram_arrows = drawn.as_ref().map_or(0, |d| d.arrows);
    if let Some(d) = shown_diagram.filter(|_| flat && !logs.any()) {
        relation.labels = d.label_anchors();
        relation.label_texts = d.labels.join("\n");
        relation.diagram_nodes = d.node_marks();
    }
    if logs.any() {
        log_axes::map_dots(&mut relation.marks, logs);
        log_axes::map_dots(&mut relation.holes, logs);
        log_axes::map_line(&mut relation.lines, logs, dom);
    }
    marks.append(&mut relation.marks);
    holes.append(&mut relation.holes);
    extra.append(&mut relation.lines);
    // 凸性（文書 13 の PO1）: 2D 表示の、座標系を使わない 1 変数の関数の定義の行・2D の集合の定義の行。✗ の語を押したら弦の印
    if flat && coord.is_none() && domain.len() >= 4 {
        let c = relation::order::convex::show(original.as_ref().unwrap_or(&plot), convex_spec, &convex_key, &space.with_hidden(&consts), [real[0], real[1], real[2], real[3]]);
        relation.convex = c;
        if logs.any() {
            log_axes::map_dots(&mut relation.convex.marks, logs);
            log_axes::map_dots(&mut relation.convex.holes, logs);
            log_axes::map_line(&mut relation.convex.lines, logs, dom);
        }
        marks.append(&mut relation.convex.marks);
        holes.append(&mut relation.convex.holes);
        extra.append(&mut relation.convex.lines);
    }
    // 「写像か」の色分け（文書 13 の RL8）: 2D 表示の、座標系を使わない関係の行だけ。範囲は判定と同じ画面 V
    if let (Some(spec), true) = (&relation_spec, flat && coord.is_none() && !logs.any()) {
        relation.counts = relation::judge::fibres::show(expand::def_line().as_deref(), counts_spec, &space.with_hidden(&consts), spec.view);
    }
    let counts_raster = relation.counts.raster.take();
    let has_extra = !extra.is_empty();
    if flat {
        for p in extra.chunks_exact_mut(3).filter(|p| p[0].is_finite()) {
            p[2] = 0.0;
        }
    }
    // 写像の行（文書 4 の C0）は、添えの線（族 1）の移した先を作るときに求めてある
    let mut extra_target = std::mem::take(&mut built.extra_target);
    if let Some(c) = &coord {
        // 2D の切り口の位置 c: 座標の値の空間の点は、縦 = c の平面の上にある（2D の頂点は縦 = 0 に置いてある）
        lift_to_slice(&mut [&mut inner.positions, &mut outline.0, &mut outline.1, &mut holes, &mut extra], ctx.flat_pos());
        extra_target = c.apply_line(&mut extra, flat);
        // 作る範囲からはみ出した所を落とす（媒介変数表示は、範囲が媒介変数で決まるので切らない）
        let parametric = built.shape.is_some() && !built.rotated_explicit;
        if !parametric {
            coords::trim_to_domain(&mut inner, dom, curve, flat);
        }
        c.apply(&mut inner, curve, flat);
        outline_target = (c.apply_line(&mut outline.0, flat), c.apply_line(&mut outline.1, flat));
        holes_target = c.apply_line(&mut holes, flat);
        // 跳びの端の ●（ほかの塗った丸の印は、座標系を使う行には無い）
        if built.jump_marks > 0 {
            lift_to_slice(&mut [&mut marks], ctx.flat_pos());
            marks_target = c.apply_line(&mut marks, flat);
        }
    }
    // 3D の陰関数（回した陽関数を陰関数にしたものも）を光線で描くための GLSL と、使えないならその理由
    let mut gpu3d = match &built.gpu3d_off {
        Some(reason) => (None, reason.clone()),
        None => gpu3d_of(&plot, &consts, &space, flat, hidden_on, coord.is_some(), built.gpu2d.is_some()),
    };
    // 基準点をずらした表示範囲（文書 3 の K0）: GPU の描き方は式の座標そのものを f32 で計算するので描けない。メッシュに回す
    if origin::active() && !origin::forced() && (gpu3d.0.is_some() || built.gpu2d.is_some()) {
        gpu3d = (None, origin::GPU_REASON.into());
        built.gpu2d = None;
    }
    // f32 で桁が足りない式（10¹⁰ + y = 10¹⁰ + x² は f32 では y・x² が消えて、どこでも 0 になり画面いっぱいを塗る）:
    // GPU を使わずメッシュ（f64）で描く（文書 22 の RC3・D3）。GPU で描く式があるときだけ確かめる
    if (gpu3d.0.is_some() || built.gpu2d.is_some()) && gpu_f32_unreliable(&plot, dom, flat, ctx.paint_pos) {
        gpu3d = (None, F32_REASON.into());
        built.gpu2d = None;
    }
    let lod_start = timing::now_ms();
    if !curve {
        mesh::add_cluster_lod(&mut inner);
    }
    record_stats(&mut inner, start, lod_start, timing::now_ms());
    // 回転した陽関数は、表示する軸・断面・中心が変わると形が変わる。回転がその条件を満たすかも確かめる
    let explicit_used = (built.shape.is_some() && built.rotated_explicit).then(|| plot.used_params());
    // 表示中の形だけから求めた除外印は、元の形を使い回すときも計算し直す。
    let uncached_exclusion = coord.is_none() && !excluded.is_empty()
        && !matches!(plot, equation::Plot::Explicit { rotated: true, .. });
    // 軌跡の行（L2）の今の点・作図の線。座標系で移す形には合わせないので、座標系を選んだら出さない
    let mut locus = match built.locus.take() {
        Some(l) if coord.is_none() => l,
        _ => LocusMesh::default(),
    };
    // 軌跡の方程式（L4）と除く所（L5）。止まっているときだけ求める（動かしている間は覚えている答えだけ）
    if flags & FLAG_LOCUS_EQUATION != 0 && coord.is_none() {
        // 直線でない族の包絡線（L6）: 描くときに求めた方程式
        if let equation::Plot::Envelope { equation, .. } = &plot {
            locus.equation = Ok(equation.clone()).into();
        }
        if let equation::Plot::Locus(l) = original.as_ref().unwrap_or(&plot) {
            let (eq, ex) = locus_equation(l, real_ctx.as_ref().unwrap_or(&ctx), flags & FLAG_NO_REFINE != 0);
            locus.equation = eq;
            if let Some(ex) = ex.filter(|_| !logs.any()) {
                draw_excluded(&ex, l, &ctx, &mut locus, &mut holes);
            }
        }
    }
    let has_locus = !locus.now.is_empty() || !locus.named.is_empty() || locus.equation.state != 0;
    // 2 次形式の行（文書 14 の LX10）の主軸: 原点を通る直線は表示範囲の箱の角まで。2D 表示の 3×3（切り口）と座標系を選んだ式には描かない
    let quadratic = equation::take_quadratic_form();
    let quadratic_axes = match &quadratic {
        Some((q, true)) if coord.is_none() && !logs.any() && !(flat && q.n == 3) => {
            let axes = if flat { 2 } else { 3 };
            let reach = (0..axes).map(|i| dom.lo[i].abs().max(dom.hi[i].abs()).powi(2)).sum::<f64>().sqrt();
            linear_map::pack_parts(&q.parts(reach))
        }
        _ => Default::default(),
    };
    let has_quadratic = quadratic.is_some();
    // 逆関数の枝（文書 13 の MP1）: 2D 表示の、1 変数の関数の定義の行と y = f⁻¹(x) の行。⚙ に出すか（使える行か）は、切っていても返す
    let mut inverse_branches = if flat && coord.is_none() && !surface_drawn && domain.len() == 6 {
        Box::new(inverse_branches_of(source, original.as_ref().unwrap_or(&plot), &real, &space.shown(), &space.with_hidden(&consts), branch_on))
    } else {
        Box::default()
    };
    if logs.any() {
        inverse_branches.to_log(logs, dom);
    }
    // 入れ子の … の周期でくり返す点の点線の枝（文書 19 の EL4・D12）は、逆関数の枝と同じ欄（式の色の点線）で渡す
    if !nest_lines.is_empty() {
        let lines = &mut inverse_branches.lines;
        if !lines.is_empty() {
            lines.extend([f32::NAN; 3]);
        }
        let first = lines.len() / 3;
        lines.extend(nest_lines);
        inverse_branches.parts.extend([first as u32, (lines.len() / 3 - first) as u32, 0, 1]);
    }
    Ok(MeshResult {
        source: declare::source::current(),
        locus,
        unfinished: String::new(),
        near: near.map(|n| { let side = (0..3).map(|c| dom.hi[c] - dom.lo[c]).fold(0.0, f64::max); Box::new((n.text(side), n.view())) }),
        inner,
        origin: origin::origin(),
        flat,
        flat_slice: ctx.flat_slice,
        uses_vertical,
        outline,
        outline_target,
        extra,
        extra_target,
        outline_values: built.outline_values,
        vector_arrows,
        vivid: built.vivid,
        diverging: built.diverging,
        curvature_available,
        geodesic,
        geodesic_vars,
        value_range: built.value_range,
        value_paint: built.value_paint,
        value_sign: built.value_sign,
        slice_area: Vec::new(),
        slice_volume: built.slice_volume,
        volume: built.volume,
        volume_edge: built.volume_edge,
        volume_box: built.volume_box,
        // 座標系を使う式では、切り口のふたの元と立体の印を返さない（座標の値の空間の平らなふたは、移した後の切り口に合わない）
        solid: (built.shape.as_ref().is_some_and(|s| s.solid) || apparent_closed) && !flat && coord.is_none(),
        // 添えの線・点のある式は、回転だけ変わったときも作り直す（射影し直す形を返さない）
        // 曲率で色分けした式も（射影し直すと、頂点の値と色の範囲が付かない）
        // 軌跡の今の点・作図の線も、射影した後の点なので同じ
        // 2 次形式の主軸（LX10）も、作り直した結果にだけ付くので同じ
        // 分野ごとの見方の絵（文書 25）も、作り直した結果にだけ付くので同じ
        shape: if trimmed || uncached_exclusion || fully_excluded || has_extra || has_locus || has_quadratic || curvature_on || hidden_colored || geodesic_on || multi.is_some() || scene_out.is_some() {
            None
        } else {
            built.shape
        },
        local: if coord.is_some() || uncached_exclusion || curvature_on || hidden_colored || geodesic_on || has_quadratic || scene_out.is_some() { None } else { built.local },
        transform: None,
        field: (!built.fields.is_empty() && coord.is_none()).then_some((built.fields, dom)),
        explicit_used,
        kind: {
            let mut k = expand::kind_label()
                .or_else(expand::def_line_label)
                .unwrap_or_else(|| generic::atoms::text(equation::rename_kind(&built.kind, &space)));
            if expand::approximate() {
                k.push_str("（積分は近似）");
            }
            // 図の種類が「恒等式」と言う行に、同じことの注を重ねない
            let told = k.contains("恒等式:");
            for n in expand::notes().into_iter().filter(|n| !told || !n.ends_with("恒等式です")) {
                k.push_str(&format!("（{n}）"));
            }
            if !section_note.is_empty() {
                k.push_str(&format!("（{section_note}）"));
            }
            // 2 次形式（LX10）: 2D 表示の 3×3 は切り口、3D 表示の 2×2 は z の向きに伸びた柱
            match &quadratic {
                Some((q, _)) if flat && q.n == 3 => k.push_str("（2D 表示はその切り口）"),
                Some((q, _)) if !flat && q.n == 2 => k.push_str("（空間では z の向きに伸びた柱）"),
                _ => {}
            }
            k
        },
        undefined_note,
        ellipsis_reading: {
            // 時間発展の行の (F(u))_x は微分。下降階乗の読み方の行は出さない
            if matches!(&plot, equation::Plot::Scene(s) if s.feature == "evolve") {
                ellipsis::forget_readings("下降階乗");
            }
            // 商・剰余環の行の [X] は類。ガウス記号の読み方の行は出さない
            if matches!(&plot, equation::Plot::Scene(s) if s.feature == "quotient") {
                ellipsis::forget_readings("ガウス記号");
            }
            // 道に沿って続けた根 W(t) の行の W は、ランベルトの W 関数でない
            if views::braids::lifts::names_root(&written_text, "W") {
                ellipsis::forget_readings("ランベルト");
            }
            ellipsis::reading_line(&ellipsis::take_readings())
        },
        // 範囲を式の側で決めた媒介変数（集合の条件・ker・行列式の立体）・媒介変数を使わない点 (p, q) は、範囲の欄を出さない
        params: if plot.is_point() { Vec::new() } else { plot.param_vars().into_iter().filter(|n| expand::param_range(n).is_none()).collect() },
        curve,
        shape_curve: built.curve,
        // Σ の範囲などで使ったパラメータは、展開した式に残らないので足す（値が変わったら計算し直すため）
        used_params: {
            let mut u = plot.used_params();
            // 座標系の式が使うパラメータ（行列を座標系にしたときの、成分のスライダーなど）
            let exclusion_params = excluded.iter().flat_map(|(_, p)| p.used_params().iter().cloned());
            for p in expand::used_params().into_iter().chain(coord.iter().flat_map(|c| c.used_params())).chain(exclusion_params).chain(section_name) {
                if !u.contains(&p) {
                    u.push(p);
                }
            }
            u
        },
        param: match &plot {
            equation::Plot::Param { name, value, .. } => Some((name.clone(), *value)),
            _ => None,
        },
        local_available: !flat
            && !hidden_on
            && !riemann_drawn
            && !curvature_on
            && !geodesic_on
            && !uncached_exclusion
            && coord.is_none()
            && scene_out.is_none()
            && (matches!(&plot, equation::Plot::Implicit { local: Some(_), .. }) || matches!(&plot, equation::Plot::System { eqs, local: Some(_), .. } if eqs.is_empty() || !has_extra && !curve)),
        gpu2d: if coord.is_some() || fully_excluded {
            None
        } else {
            // uniform にしたパラメータの今の値
            built.gpu2d.map(|mut s| {
                s.values = s.params.iter().map(|n| equation::loose_value(n).unwrap_or_else(|| consts.get(n).map_or(0.0, |c| c.re))).collect();
                s
            })
        },
        gpu3d: gpu3d.0,
        // 画素ごとの値の画像（LIC・FTLE・吸引域）
        // 同値類の行（文書 13 の QT0）
        class_info: class_out.as_ref().map_or_else(Vec::new, |c| c.flatten()),
        raster: raster_out.or(built.set_raster).or(counts_raster),
        fractal: fractal_out,
        fractal3d: match &plot {
            equation::Plot::Distance(d) if !flat => d.shape.info(),
            _ => Vec::new(),
        },
        tiling: tiling_out,
        linear: built.linear,
        quadratic_axes,
        values,
        ddir,
        contour,
        topology,
        topology_available,
        dimension,
        knot_available,
        knot_gap: ctx.knot_gap,
        knot_lines,
        riemann_available,
        riemann: riemann_info,
        gpu_reason: gpu3d.1,
        coord,
        defs: (expand::used(), expand::def_line()),
        ode_states: expand::ode_states(),
        ode_var: expand::ode_solved().0,
        ode_t0: expand::ode_solved().1,
        holes,
        holes_target,
        marks: std::mem::take(&mut marks),
        marks_target: std::mem::take(&mut marks_target),
        jump_marks: built.jump_marks as u32,
        source_holes,
        source_dashed,
        limit,
        set_info: built.set_info,
        set_outside: built.set_outside,
        set_probe: built.set_probe,
        set_probe_fill: built.set_probe_fill,
        probe_available: built.probe_available,
        set_components: built.set_components,
        multiplicity: built.multiplicity,
        multiplicity_available: built.multiplicity_available,
        inverse_branches,
        relation: Box::new(relation),
        components_available: built.components_available,
        pointwise,
        stage_series,
        set_accumulation: built.set_accumulation,
        multi,
        vector,
        vector_source,
        preimage,
        apparent_note,
        scene: scene_out,
    })
}

thread_local! {
    /// 次の [`plot`] だけに効く、座標系の座標面で切る設定（[`flat_surface`]）
    static FLAT_SURFACE: std::cell::RefCell<Option<(String, String, Vec<u32>)>> = const { std::cell::RefCell::new(None) };
    /// 今の [`plot`] の座標面の断面で、3 変数の関数の代入する前の式（色の範囲を直交座標の設定の箱で決める。文書 10 の 6 章 22）
    static SURFACE_RANGE: std::cell::RefCell<Option<eval::Program>> = const { std::cell::RefCell::new(None) };
}

/// 次の [`plot`] だけに効く、座標系の座標面で切る設定（文書 10 の SL12）。2D の切り口（`flat_slice`）のときだけ効く。
/// `map` は座標系の写像の組 `(X, Y, Z)`（計算エンジンの式。座標の名前 `names` の式）、`names` はカンマ区切りの座標の名前（空なら x, y, z）、
/// `order` は画面の横・奥・縦に置く座標の番号（縦が固定した座標で、切り口の位置 c はその座標の値）。`map` が空なら切らない（平面の切り口）。
/// 関係の行と 3 変数の関数を、座標面の上の図形として描く（横・奥の座標は座標系の座標の値）。媒介変数表示・点・数列・常微分方程式・
/// ベクトル場・写像の行・ほかの座標系の式は描かない（図形なしで、説明に「座標面の断面では描きません」）
#[wasm_bindgen]
pub fn flat_surface(map: &str, names: &str, order: &[u32]) {
    needed_rows::mention(map);
    let v = (!map.trim().is_empty()).then(|| (map.to_string(), names.to_string(), order.to_vec()));
    FLAT_SURFACE.with(|s| *s.borrow_mut() = v);
}

/// 座標面の写像と範囲・パラメータを読む（[`surface_info_at`]・[`surface_layers_of`]）。`ranges` は (横, 奥, 縦) の 6 つの数、
/// パラメータは [`plot`] と同じ形（名前のカンマ区切りと、実部・虚部の組。虚部は捨てる）
fn surface_jacobian(map: &str, names: &str, order: &[u32], ranges: &[f64], param_names: &str, param_values: &[f64]) -> Result<(surface::Jacobian, [(f64, f64); 3]), JsError> {
    if ranges.len() != 6 {
        return Err(JsError::new("内部エラー: 座標面の範囲は 6 つの数にしてください"));
    }
    let names_p: Vec<&str> = param_names.split(',').filter(|s| !s.is_empty()).collect();
    if param_values.len() != 2 * names_p.len() {
        return Err(JsError::new("内部エラー: 名前と値の数が合っていません"));
    }
    let params: eval::Params = names_p.iter().enumerate().map(|(k, n)| (n.to_string(), num_complex::Complex64::new(param_values[2 * k], 0.0))).collect_tree();
    let m = equation::compile_surface_map(map, names, order, &params).map_err(|e| JsError::new(&e))?;
    let r = [(ranges[0], ranges[1]), (ranges[2], ranges[3]), (ranges[4], ranges[5])];
    let jac = surface::Jacobian::new(&m, &params, r).map_err(|e| JsError::new(&e))?;
    Ok((jac, r))
}

/// 座標面のゆがみの種類（文書 10 の SL13・D21・D24）を、縦（固定した座標）の値 `cs` ごとに求める。名前・並びは [`flat_surface`] と同じ、
/// `ranges` は (横, 奥, 縦) の作る範囲。返すのは c ごとに [`surface::INFO_LEN`] 個の数（[`surface::SurfaceInfo::pack`]）
#[wasm_bindgen]
pub fn surface_info_at(map: &str, names: &str, order: &[u32], ranges: &[f64], param_names: &str, param_values: &[f64], cs: &[f64]) -> Result<Vec<f64>, JsError> {
    let (jac, r) = surface_jacobian(map, names, order, ranges, param_names, param_values)?;
    Ok(cs.iter().flat_map(|&c| surface::surface_info(&jac, r, c).pack()).collect())
}

/// 隅の小さな 3D の図の曲面（文書 10 の SL13・D25）: 縦の範囲を 16 等分した 17 枚 × 33 × 33 点の T（3D の表示の座標）。[`surface::surface_layers`]
#[wasm_bindgen]
pub fn surface_layers_of(map: &str, names: &str, order: &[u32], ranges: &[f64], param_names: &str, param_values: &[f64]) -> Result<Vec<f32>, JsError> {
    let (jac, r) = surface_jacobian(map, names, order, ranges, param_names, param_values)?;
    Ok(surface::surface_layers(&jac, r))
}

thread_local! {
    /// 次の [`plot`] だけに効く、座標系の式（[`coord_system`]）
    static COORD_MAP: std::cell::RefCell<(String, String)> = const { std::cell::RefCell::new((String::new(), String::new())) };
    /// 性能の設定（[`perf_options`]）: 特殊関数の代理（Q1）を使うか
    static PERF_PROXY: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
}

/// 確かめる用（文書 3 の K0。画面の `?k0origin=x,y,z`）: 表示範囲によらず、頂点を送る基準点をこの点にする（長さ 3 でなければ戻す）。
/// 画面の側で基準点を足し忘れた所があれば、ずらさないときと絵が変わる
#[wasm_bindgen]
pub fn debug_force_origin(o: &[f64]) {
    origin::force((o.len() == 3).then(|| [o[0], o[1], o[2]]));
}

/// 性能の設定（`docs/plan-performance.md` の 2.3）。[`plot`] の前に呼ぶ。1 回の [`plot`] だけでなく、次に呼ぶまで続く（既定はどちらも入）。
/// - `proxy`: 特殊関数の代理（Q1。区間ごとのチェビシェフ補間で、形を作る点の計算を速くする）を使うか。画面の `?proxy=0` で切る
/// - `jit`: 式の JIT（Q5・O3）。今は使わない（受け取るだけ）
#[wasm_bindgen]
pub fn perf_options(proxy: bool, jit: bool) {
    PERF_PROXY.with(|p| p.set(proxy));
    let _ = jit;
}

/// 特殊関数の代理を使ったときに、式の説明に足す 1 行（D8）
pub const PROXY_NOTE: &str = "特殊関数は速い近似で描いています。ずれは値の大きさの 10⁻¹² 以下の見込み";

/// 2D の曲線（陽関数の曲線・媒介変数表示の曲線）で、代理を作る価値の見積もりに使う点の数（最初の 400 点を、曲がっている所で細かくする分を見込む）
const CURVE_POINTS: usize = 4000;

/// 形を作る式の特殊関数を代理（`docs/plan-performance.md` の Q1）にした図形。D7 のとおり、陽関数・陰関数・媒介変数表示の
/// 点の計算（格子の値・二分法の詰め・色の値）だけに使う。区間演算・定数の値・近似値の表示・GLSL は元の式のまま
/// （代理は命令を変えないので、図形の中の式を調べる所も元のまま）。代理を 1 つも作らなければ None
fn proxied_plot(plot: &equation::Plot, ctx: &Ctx) -> Option<equation::Plot> {
    use equation::Plot as P;
    use interval::Interval;
    let dom = ctx.dom;
    let boxes_of = |d: mesh::Domain, axes: &[usize]| -> Vec<Interval> { axes.iter().map(|&a| Interval::new(d.lo[a], d.hi[a])).collect() };
    let grid2 = (ctx.resolution + 1).pow(2);
    let proxied = |p: &eval::Program, boxes: &[Interval], points: usize| -> Option<eval::Program> {
        let q = p.with_proxies(boxes, points);
        (q.proxy_count() > 0).then_some(q)
    };
    match plot {
        P::Explicit { axis, names, prog, expr, rotated } => {
            let d = if *rotated { rotated_domain(ctx.space, dom) } else { dom };
            let (ua, va) = equation::others(*axis);
            // 2D の曲線（縦の座標を使わない y = f(x) など）は曲線の点の数。3D の曲面は、形が急に変わる所を細かくする分
            // （測ると、計算する点は最初の格子の 3〜6 倍）を見込んで格子の 3 倍。2D の塗り分けは格子
            let curve = ctx.flat && *axis != 2 && !prog.uses_var_index(1);
            let points = if curve {
                CURVE_POINTS
            } else if !ctx.flat && ctx.refine {
                3 * grid2
            } else {
                grid2
            };
            let q = proxied(prog, &boxes_of(d, &[ua, va]), points)?;
            Some(P::Explicit { axis: *axis, names: names.clone(), prog: q, expr: expr.clone(), rotated: *rotated })
        }
        P::Implicit { prog, from, local, gpu, sides, .. } => {
            let points = if ctx.flat {
                ((ctx.implicit_resolution * 4).clamp(8, 1200) + 1).pow(2)
            } else {
                (ctx.implicit_resolution + 1).pow(3)
            };
            let q = proxied(prog, &boxes_of(dom, &[0, 1, 2]), points);
            // 回す前の形（回転の再生・ドラッグ中に回す面。FLAG_LOCAL のときだけ作る）は、回転の中心から角までの立方体で
            let lq = local.as_ref().filter(|_| ctx.local).and_then(|l| proxied(l, &boxes_of(rotated_domain(ctx.space, dom), &[0, 1, 2]), (ctx.implicit_resolution + 1).pow(3)));
            if q.is_none() && lq.is_none() {
                return None;
            }
            Some(P::Implicit {
                prog: q.unwrap_or_else(|| prog.clone()),
                from: from.clone(),
                local: lq.or_else(|| local.clone()),
                gpu: gpu.clone(),
                slice_source: None,
                sides: sides.clone(),
            })
        }
        P::Curve { sets, vars } | P::Surface { sets, vars } | P::Volume { sets, vars } | P::Sheets { sets, vars } => {
            let boxes: Vec<Interval> = vars.iter().map(|v| (ctx.range)(v)).map(|(a, b)| Interval::new(a.min(b), a.max(b))).collect();
            let points = match plot {
                P::Curve { .. } => CURVE_POINTS,
                P::Volume { .. } => 6 * ((ctx.resolution * 2 / 3).max(2) + 1).pow(2),
                _ => grid2,
            };
            let mut count = 0;
            let new: Vec<Vec<eval::Program>> = sets
                .iter()
                .map(|set| {
                    set.iter()
                        .map(|p| {
                            let q = p.with_proxies(&boxes, points);
                            count += q.proxy_count();
                            q
                        })
                        .collect()
                })
                .collect();
            if count == 0 {
                return None;
            }
            let vars = vars.clone();
            Some(match plot {
                P::Curve { .. } => P::Curve { sets: new, vars },
                P::Surface { .. } => P::Surface { sets: new, vars },
                P::Volume { .. } => P::Volume { sets: new, vars },
                _ => P::Sheets { sets: new, vars },
            })
        }
        _ => None,
    }
}

/// 次の [`plot`] で使う座標系（計画 9 章の S36。その 1 回だけ。呼ばなければ直交座標）。
/// `map` は組 `(X, Y, Z)` の形の式で、変数は表示中の 3 つの座標（例: 球座標 `(x sin(y) cos(z), x sin(y) sin(z), x cos(y))`）、
/// 定数は [`plot`] のパラメータ。空なら座標系なし。
/// 座標系があると、`plot` の `domain` は「作る範囲」（座標の値の範囲）として使い、結果の `take_target` に頂点ごとの T(q) が入る。
/// 陽関数・陰関数・連立の図形は作る範囲の箱で切る（媒介変数表示は切らない）。切り口のふたの元・立体の印は返さない
/// `names` は座標の名前 3 つ（カンマ区切り。例 `r,theta,phi`。計画 S38）。式と座標系の式の中のこの名前を、表示中の 3 つの座標として読む
/// （同じ名前のパラメータより優先する）。空なら名前なし。ギリシャ文字は解析器が `theta`・`phi`・`rho` と読む
#[wasm_bindgen]
pub fn coord_system(map: &str, names: &str) {
    needed_rows::mention(map);
    COORD_MAP.with(|c| *c.borrow_mut() = (map.to_string(), names.to_string()));
}

// ---- 測地線（計画 N3） ----

thread_local! {
    static GEODESIC_SRC: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

/// 次の [`plot`] だけに効く、測地線の欄（始点の座標の式（`geodesic_vars` の数）・向き θ・長さ L を `\n` でつないだもの。
/// 空の行は既定の値。空の文字列なら描かない）。どの欄もリスト `[a, b, …]` にでき、組み合わせの数だけ描く（64 本まで）
#[wasm_bindgen]
pub fn geodesic_spec(src: &str) {
    needed_rows::mention(src);
    GEODESIC_SRC.with(|s| *s.borrow_mut() = src.to_string());
}

// ---- 分野ごとの見方の機能（文書 25。中身は views/・絵の形は scene.rs） ----

thread_local! {
    static VIEW_SETTINGS: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

/// 次の [`plot`]・[`view_ask`] だけに効く、分野ごとの見方の ⚙ の値（「鍵=値」の行。ほかの定義の行の値は「@名前 鍵=値」）。
/// 機能が増えても、この関数の形は変わらない（読む側は [`views::Settings`]）
#[wasm_bindgen]
pub fn view_settings(text: &str) {
    needed_rows::mention(text);
    VIEW_SETTINGS.with(|s| *s.borrow_mut() = text.to_string());
}

/// 4 次元以上の空間から見るときの世界の回転（n × n を行ごとに並べたもの。空なら今までの射影）・奥行きの座標・視点までの距離と、
/// 世界と一緒に回る箱の範囲（座標ごと。空なら箱なし）、投影の基準点（視点の移動。[`equation::World`]）。依頼ごとに呼ぶ
#[wasm_bindgen]
pub fn nd_world(turn: &[f64], depth: u32, dist: f64, lo: &[f64], hi: &[f64], at: &[f64]) {
    let n = turn.len().isqrt();
    equation::set_world((n > 0 && n * n == turn.len()).then(|| equation::World {
        turn: turn.chunks_exact(n).map(|r| r.to_vec()).collect(),
        depth: depth as usize,
        dist,
        range: lo.iter().copied().zip(hi.iter().copied()).collect(),
        at: at.to_vec(),
        second: None,
    }));
}

/// 直前の [`nd_world`] の見方に、2 段目の透視（奥行きの座標と視点までの距離。[`equation::World::second`]）を足す
#[wasm_bindgen]
pub fn nd_second(depth: u32, dist: f64) {
    equation::set_second(depth as usize, dist);
}

/// [`nd_world`] の、軸が多いとき: 世界の回転は、使う行 `rows`（画面の 3 本と奥行き）だけを、`dims` 個ずつ並べて渡す
#[wasm_bindgen]
pub fn nd_world_rows(dims: u32, rows: &[u32], turn: &[f64], depth: u32, dist: f64, lo: &[f64], hi: &[f64]) {
    let n = dims as usize;
    let mut full = vec![Vec::new(); n];
    for (k, r) in rows.iter().zip(turn.chunks_exact(n.max(1))) {
        if let Some(row) = full.get_mut(*k as usize) {
            *row = r.to_vec();
        }
    }
    equation::set_world(Some(equation::World { turn: full, depth: depth as usize, dist, range: lo.iter().copied().zip(hi.iter().copied()).collect(), at: Vec::new(), second: None }));
}

/// 前に [`nd_world`] を呼んでから、図形の点を世界の見方で写したか。false なら、断面として計算した図（元の 3 座標のまま。画面側が写す）
#[wasm_bindgen]
pub fn nd_placed() -> bool {
    mesh::take_placed()
}

/// [`view_ask`] の答え
#[wasm_bindgen]
pub struct ViewAnswer {
    inner: views::Answer,
}

#[wasm_bindgen]
impl ViewAnswer {
    /// 見出し（JSON）
    pub fn head(&self) -> String {
        self.inner.head.clone()
    }

    /// 数の列
    pub fn take_data(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.inner.data)
    }
}

/// 絵でなく数だけの頼み（音の標本など。文書 25 の [`views::ASKS`]）。`what` は頼みの名前、`args` は頼みの引数の文、`source` は行の文、
/// パラメータは [`plot`] と同じ形。先に [`definitions`]・[`view_settings`] を呼ぶ
#[wasm_bindgen]
pub fn view_ask(what: &str, args: &str, source: &str, param_names: &str, param_values: &[f64]) -> Result<ViewAnswer, JsError> {
    view_answer(what, args, source, param_names, param_values).map(|inner| ViewAnswer { inner }).map_err(|e| JsError::new(&e))
}

/// [`view_ask`] の中身（テストからも呼ぶ）
pub fn view_answer(what: &str, args: &str, source: &str, param_names: &str, param_values: &[f64]) -> Result<views::Answer, String> {
    let settings = VIEW_SETTINGS.with(|s| std::mem::take(&mut *s.borrow_mut()));
    let names: Vec<&str> = param_names.split(',').filter(|s| !s.is_empty()).collect();
    if param_values.len() != 2 * names.len() {
        return Err("内部エラー: 名前と値の数が合っていません".into());
    }
    let params: eval::Params = names.iter().enumerate().map(|(k, n)| (n.to_string(), num_complex::Complex64::new(param_values[2 * k], param_values[2 * k + 1]))).collect_tree();
    let _slice = timing::begin_slice();
    equation::set_flat_view(true);
    let (_defs, source) = take_definitions_of(&params, source)?;
    equation::reset_row_marks();
    let _entered = views::enter(expand::view_box(), true, false, true, &settings);
    views::ask(what, args, &source, &params, &equation::Space::standard())
}

/// 行の文 `source` を描いた形（元の座標 $(x, y, z)$。文書 25 の [`views::figure`]）。範囲・細かさは `row` の表示範囲 `area` と既定の値、
/// 媒介変数 $t, u, v$ の範囲は `ranges`
pub(crate) fn figure_of(source: &str, row: &views::Row, area: &[f64; 6], ranges: &[(f64, f64); 3]) -> Result<views::Figure, String> {
    with_plot(source, row, |plot, space| figure_built(plot, row, space, area, ranges))
}

/// 行の文 `source` を読んで `use_plot` に渡す（[`figure_of`] と、写した先の小窓 `views/image_pane.rs`）
pub(crate) fn with_plot<T>(source: &str, row: &views::Row, use_plot: impl FnOnce(&equation::Plot, &equation::Space) -> Result<T, String>) -> Result<T, String> {
    let space = equation::Space::basic(row.space.dims, [0, 1, 2], row.space.slice.clone());
    with_plot_in(source, row.params, &space, |plot| use_plot(plot, &space))
}

/// [`with_plot`] を、回転・断面のある空間 `space` で（文書 30 の DF12 の十字の点の値 `views/slice_point.rs`）
pub(crate) fn with_plot_in<T>(source: &str, params: &eval::Params, space: &equation::Space, use_plot: impl FnOnce(&equation::Plot) -> Result<T, String>) -> Result<T, String> {
    let out = equation::compile_with(source, params, space).and_then(|plot| {
        expand::note_params(&plot.used_params());
        use_plot(&plot)
    });
    // この行のための置き物（定数の値・画素ごとの式・フラクタルの絵など）は、外の行の結果に混ざらないように捨てる
    let _ = (value::take(), fractal::take_scene(), hyperbolic::take_tiling(), ifs::take_last(), ifs::take_shades());
    let _ = (equation::take_flat_gpu(), equation::take_last_shape(), equation::take_last_system(), equation::take_last_explicit());
    let _ = (equation::take_quadratic_form(), relation::class::take(), diagram::take_drawn());
    equation::reset_row_marks();
    out
}

pub(crate) fn figure_built(plot: &equation::Plot, row: &views::Row, space: &equation::Space, area: &[f64; 6], ranges: &[(f64, f64); 3]) -> Result<views::Figure, String> {
    let mut out = views::Figure { kind: plot.kind_label(), ..Default::default() };
    if let equation::Plot::Scene(s) = plot {
        // 機能の行（写したものなど）の形: 本体の層だけ
        let main = |list: &[scene::Layer]| -> Vec<f64> { list.iter().filter(|l| l.role == scene::Role::Main).flat_map(|l| l.points.iter().copied()).collect() };
        out.lines = main(&s.lines);
        out.fills = main(&s.fills);
        out.points = main(&s.points).chunks_exact(3).map(|p| [p[0], p[1], p[2]]).collect();
        return Ok(out);
    }
    let dom = mesh::Domain { lo: [area[0], area[2], area[4]], hi: [area[1], area[3], area[5]] };
    let size = (0..3).map(|a| (dom.hi[a] - dom.lo[a]).powi(2)).sum::<f64>().sqrt();
    let range = |name: &str| {
        expand::param_range(name).unwrap_or(match name {
            "u" => ranges[1],
            "v" => ranges[2],
            _ => ranges[0],
        })
    };
    let ctx = Ctx {
        params: row.params,
        space,
        dom,
        size,
        stop_reach: (0..3).map(|a| dom.lo[a].abs().max(dom.hi[a].abs())).fold(0.0, f64::max),
        resolution: if row.coarse { 40 } else { 120 },
        implicit_resolution: if row.coarse { 40 } else { 100 },
        complex_mode: mesh::ComplexMode::Off,
        walls: false,
        flat: row.flat,
        flat_slice: false,
        layers: 1,
        refine: !row.coarse,
        implicit_refine: if row.coarse { mesh::Refine::Light } else { mesh::Refine::Normal },
        edges: false,
        outline: false,
        section: false,
        local: false,
        range: &range,
        view: space.view(0.0),
        region_fog: false,
        tall: 0.0,
        keep_source: false,
        set_paint: false,
        set_components: false,
        probe: None,
        set_terms: DEFAULT_TERMS,
        paint_pos: 0.0,
        volume: None,
        home: dom,
        home_set: false,
        knot_gap: 0.0,
        multiplicity: None,
        jump_ends: false,
        logs: log_axes::Logs::default(),
    };
    let built = build(plot, &ctx)?;
    let mesh = match &built.shape {
        Some(sh) => MultiAcc::project(sh, built.curve, &ctx),
        None => built.inner,
    };
    // 線の点の列（NaN で切れる）を、線と点（全部同じ所の線）に分ける
    let mut add_lines = |list: &[f32]| {
        for run in list.chunks_exact(3).collect::<Vec<_>>().split(|p| !p.iter().all(|v| v.is_finite())).filter(|r| !r.is_empty()) {
            let points: Vec<[f64; 3]> = run.iter().map(|p| origin::abs3(p)).collect();
            if points.iter().all(|p| *p == points[0]) {
                out.points.push(points[0]);
            } else {
                if !out.lines.is_empty() {
                    out.lines.extend(scene::BREAK);
                }
                out.lines.extend(points.iter().flatten());
            }
        }
    };
    if built.curve {
        add_lines(&mesh.positions);
    }
    add_lines(&mesh.edge_lines);
    add_lines(&built.outline.0);
    add_lines(&built.outline.1);
    add_lines(&built.extra);
    if !built.curve {
        out.fills = mesh.indices.iter().flat_map(|&k| origin::abs3(&mesh.positions[3 * k as usize..3 * k as usize + 3])).collect();
    }
    if out.lines.is_empty() && out.fills.is_empty() && out.points.is_empty() {
        return Err(format!("図形がありません（{}）", out.kind));
    }
    Ok(out)
}

thread_local! {
    /// 次の [`plot`] の極小曲面の格子を極にするか（[`weierstrass_style`]）
    static WEIERSTRASS_STYLE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// 今の [`plot`] で画面が送った媒介変数の範囲の名前（写像の行は、送られていない範囲に自分の既定を使う）
    static RANGE_SENT: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
    /// 次の [`plot`] の写像の行の格子（[`conformal_style`]）
    static CONFORMAL_STYLE: std::cell::Cell<(bool, u32)> = const { std::cell::Cell::new((false, 16)) };
    /// 次の [`plot`] の線形写像の行の格子の間隔と「順に写す」（[`linear_style`]）
    static LINEAR_STYLE: std::cell::Cell<(f64, bool)> = const { std::cell::Cell::new((0.0, false)) };
    /// 次の [`plot`] の周転円を k の順に並べるか（[`epicycles_style`]）
    static EPICYCLES_BY_K: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

thread_local! {
    /// 次の [`plot`] の、陽関数の曲面の高さの切り詰めの幅（[`integral_view_style`]。0 なら今のまま）
    static INTEGRAL_TALL: std::cell::Cell<f64> = const { std::cell::Cell::new(0.0) };
    /// 次の [`plot`] で、像集合の曲面の入力側の位置を `Mesh::target` に入れるか（[`integral_view_style`]）
    static INTEGRAL_KEEP_SOURCE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// 1 回の [`plot`] で、終わりの無い仕事（項の多い Σ・Π・素数の篩・リストの組み合わせ）に使ってよい時間 [ms]（作業の切れ目。既定 250 ms。
/// `docs/plan-bugfix.md` の 2.3）。過ぎたら途中で返し、[`MeshResult::unfinished`] で知らせる。正でない値は既定に戻す。次からの頼み全部に効く
#[wasm_bindgen]
pub fn set_work_slice(ms: f64) {
    timing::set_work_slice(ms);
}

/// 次の [`plot`] だけに効く、積分の見せ方（文書 12）の設定。
/// `tall`: 陽関数の曲面 z = f(x, y)（3D 表示）の高さの切り詰めを、箱の高さの何倍まで広げるか（IV3 の持ち上げ。1 以下なら今のまま = 1 倍）。
/// 縦の表示範囲 [lo, hi] を、基準の高さ z₀（0 を範囲に収めた値。画面の持ち上げの基準と同じ）を中心に `tall` 倍した範囲までを描く。
/// `keep_source`: 媒介変数 2 つの像集合の曲面 {r(u, v) | …} で、頂点ごとの入力側の位置 (u, v, 0) を `Mesh::target`
/// （[`MeshResult::take_target`]）に入れる（IV8 の「曲面を (u, v) の平面へ広げる」。画面は位置と混ぜて描く）
#[wasm_bindgen]
pub fn integral_view_style(tall: f64, keep_source: bool) {
    INTEGRAL_TALL.with(|s| s.set(if tall.is_finite() { tall.clamp(0.0, 64.0) } else { 0.0 }));
    INTEGRAL_KEEP_SOURCE.with(|s| s.set(keep_source));
}

thread_local! {
    /// 次の [`plot`] の流れの絵（[`flow_style`]）
    static FLOW_STYLE: std::cell::RefCell<Option<raster::FlowStyle>> = const { std::cell::RefCell::new(None) };
}

/// 次の [`plot`] だけに効く、流れの絵の画像（文書 4 の B0・2.4）。`kind` は 0 なし、1 LIC、2 FTLE、3 吸引域。
/// `time` は FTLE・吸引域の時間 $T$（LIC では矢印も描くか: 1 なら LIC と矢印、0 なら LIC だけ）、`length` は LIC のたどる歩数（片側。5〜60、既定 20）、
/// `targets` は吸引域の収束先の点のリスト（式。空なら自動）、`px_w`・`px_h` は画面の大きさ（CSS の画素。画像の画素の数を決める）。
/// LIC（B3）・FTLE（B4。向きと点のかたまりは [`ftle_style`]）・吸引域（B5）を作る
#[wasm_bindgen]
pub fn flow_style(kind: u32, time: f64, length: f64, targets: &str, px_w: u32, px_h: u32) {
    needed_rows::mention(targets);
    let v = (1..=3).contains(&kind).then(|| raster::FlowStyle { kind, time, length, targets: targets.to_string(), px: (px_w, px_h) });
    FLOW_STYLE.with(|s| *s.borrow_mut() = v);
}

/// FTLE の設定（[`ftle_style`]）
#[derive(Clone, Debug)]
struct FtleStyle {
    /// 1 前向き、2 後ろ向き、3 両方
    dir: u32,
    /// 点のかたまりを流すか
    blobs: bool,
    /// かたまりの中心の点のリスト（式。空なら自動）
    centers: String,
    /// 点の置き方（B9）: 0 ならかたまり、そうでなければ「一面に」の点の数の目安（64〜4096）
    sheet: u32,
}

impl Default for FtleStyle {
    fn default() -> Self {
        FtleStyle { dir: 1, blobs: true, centers: String::new(), sheet: 0 }
    }
}

thread_local! {
    static FTLE_STYLE: std::cell::RefCell<FtleStyle> = std::cell::RefCell::new(FtleStyle::default());
}

/// 次の [`plot`] だけに効く、FTLE の設定（文書 4 の B4。[`flow_style`] の `kind = 2` と一緒に使う）。
/// `dir` は 1 前向き・2 後ろ向き・3 両方。`blobs` なら点のかたまりを流す（FTLE の見方を伝える絵）。
/// `centers` はかたまりの中心の点のリスト（式。空なら自動: FTLE のいちばん大きい所と小さい所）。
/// `sheet` は点の置き方（B9・D18）: 0 なら「かたまり 2 つ」、そうでなければ「一面に」で、点の数の目安（64〜4096 に収める。
/// 画面は 1,024〜4,096 を渡す。小さい数はテスト用）。`blobs` が偽なら `sheet` は見ない
#[wasm_bindgen]
pub fn ftle_style(dir: u32, blobs: bool, centers: &str, sheet: u32) {
    needed_rows::mention(centers);
    let sheet = if sheet == 0 { 0 } else { sheet.clamp(64, 4096) };
    FTLE_STYLE.with(|s| *s.borrow_mut() = FtleStyle { dir: if (1..=3).contains(&dir) { dir } else { 1 }, blobs, centers: centers.to_string(), sheet });
}

thread_local! {
    /// 次の [`plot`] の、集合の内部・境界・外部の塗り分け（[`boundary_style`]）
    static BOUNDARY_PAINT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// 次の [`plot`] の、点を調べる欄（[`boundary_style`]。空なら調べない）
    /// 次の [`plot`] の、連結成分を数えるか（[`boundary_style`]）
    static BOUNDARY_COMPONENTS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static BOUNDARY_PROBE: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
    /// 次の [`plot`] の、点の列の項の数（[`boundary_style`]。0 なら既定の [`DEFAULT_TERMS`]）
    static BOUNDARY_TERMS: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

thread_local! {
    /// 次の [`plot`] の、像集合の重なりの回数の頼み方（[`multiplicity_style`]）
    static MULTIPLICITY_STYLE: std::cell::Cell<Option<multiplicity::Style>> = const { std::cell::Cell::new(None) };
}

/// 次の [`plot`] だけに効く、像集合の重なりの回数（文書 13 の MP0・D9）。`mode` は 0 数えない（数えられる行かだけ返す）、
/// 1 自動（重なりがあるときだけ個数の画像を返す）、2 いつも（画像を返す）。`px_w`・`px_h` は画面の大きさ（CSS の画素。画像の画素の数を決める）。
/// 2D 表示で、入力 2 つ・出力 2 つの像集合だけが数える。結果は [`MeshResult::multiplicity`] と個数の画像（[`MeshResult::raster_info`]）
#[wasm_bindgen]
pub fn multiplicity_style(mode: u32, px_w: u32, px_h: u32) {
    let v = Some(multiplicity::Style { mode: mode.min(2), px: (px_w, px_h) });
    MULTIPLICITY_STYLE.with(|s| s.set(v));
}

thread_local! {
    /// 次の [`plot`] で、逆関数の枝を求めるか（[`branch_style`]）。求めるなら画面 V
    static BRANCH_STYLE: std::cell::Cell<Option<[f64; 4]>> = const { std::cell::Cell::new(None) };
}

/// 次の [`plot`] だけに効く、逆関数の枝（文書 13 の MP1）。`on` なら、2D 表示の 1 変数の関数の定義の行（`f(x) = …`）と
/// `y = f⁻¹(x)` の行で、f を単調な区間に分け（[`relation::branches::monotone`]）、区間ごとの線を返す。
/// 定義の行はグラフ (t, f(t)) を区間ごとに式の色と暗い色の交互の実線で、鏡映 (f(t), t) を同じ色の破線で。
/// `y = f⁻¹(x)` の行は、鏡映を区間ごとの色の実線で（今の陰関数の線の上に重ねる）。
/// 結果は [`MeshResult::inverse_branches`]・[`MeshResult::take_branch_lines`]・[`MeshResult::branch_parts`]。
/// 区間は計算する範囲で求めて線を描き、情報の行の区間と「12 区間まで」は画面 `view`（[横の最小, 最大, 縦の最小, 最大]。
/// 空・正しくなければ計算する範囲）の中で数える。呼ばなくても、使える行か（[`MeshResult::branches_available`]）は返す
#[wasm_bindgen]
pub fn branch_style(on: bool, view: &[f64]) {
    let v = <[f64; 4]>::try_from(view).unwrap_or([f64::NAN; 4]);
    BRANCH_STYLE.with(|s| s.set(on.then_some(v)));
}

thread_local! {
    /// 次の [`plot`] の、関係の判定の頼み（[`relation_style`]）
    static RELATION_STYLE: std::cell::Cell<Option<relation::judge::screen::Spec>> = const { std::cell::Cell::new(None) };
}

/// 次の [`plot`] だけに効く、関係の判定（文書 13 の RL7）。定義の行が関係（2 つ組・4 つ組の集合・⇔ の定義・矢印の書き方）なら、
/// `judge` に従って判定する: 0 判定しない（関係の行かだけ返す。動かしている間）・1 自動（⇔・矢印・台つき・記号の名前。D3）・2 いつも
/// （⚙「する」か、ほかの行で `x R y` として使われた名前）。`witness` は反例の印を出す性質の番号（0〜9。−1 は出さない）。
/// `view` は表示範囲 [横の最小, 最大, 縦の最小, 最大]（台が全体なら調べる範囲。D5）。
/// 印の番号だけが変わったときは、前の判定（行の文字列・定義・パラメータ・範囲が同じ）を使う。
/// 結果は [`MeshResult::relation`]・[`MeshResult::relation_available`]・[`MeshResult::relation_rejected`]。印は塗った丸（[`MeshResult::take_marks`]）・
/// 白丸（[`MeshResult::take_holes`]）・添えの線（[`MeshResult::take_extra`]）
#[wasm_bindgen]
pub fn relation_style(judge: u32, witness: i32, view: &[f64]) {
    let view = <[f64; 4]>::try_from(view).unwrap_or([f64::NAN; 4]);
    RELATION_STYLE.with(|s| s.set(Some(relation::judge::screen::Spec { mode: judge.min(2), witness, view })));
}

thread_local! {
    /// 次の [`plot`] の、有限集合の関係の図の頼み（[`diagram_style`]）
    static DIAGRAM_STYLE: std::cell::Cell<Option<(diagram::Request, Option<[f64; 2]>)>> = const { std::cell::Cell::new(None) };
}

/// 次の [`plot`] だけに効く、有限集合の関係の見せ方（文書 13 の FN1。⚙「見せ方」）。`view` は 0 格子の点（既定）・1 有向グラフ・2 ハッセ図・3 有向グラフ＋推移閉包（FN2）・
/// 4 矢印図（FN3。`diagram::DOTS` ほか）、`frame` は要素を並べる枠 [横の最小, 最大, 縦の最小, 最大]（画面が見せ方を選んだときの表示範囲を覚えて渡す。
/// 拡大・移動で並べ直さない）。6 個なら後ろの 2 つはその枠の画面の画素の大きさ [横, 縦]（矢印図の枠が札を囲む寸法に使う）。
/// 有向グラフにできる行かは [`MeshResult::diagram_available`]、矢印図は [`MeshResult::diagram_arrows`]、札は [`MeshResult::labels`]・[`MeshResult::label_texts`]
#[wasm_bindgen]
pub fn diagram_style(view: u32, frame: &[f64]) {
    let px = (frame.len() == 6).then(|| [frame[4], frame[5]]);
    let frame = <[f64; 4]>::try_from(frame.get(..4).unwrap_or(&[])).unwrap_or([f64::NAN; 4]);
    DIAGRAM_STYLE.with(|s| s.set(Some((diagram::Request { view, frame }, px))));
}

/// 次の [`plot`] だけに効く、同値類の行 `[a]_R`（文書 13 の QT0）の頼み。`paint` なら、核の形 u(x) = u(y)・u(x) − u(y) ∈ ℤ の関係の類を
/// u の値で塗り分けた画像を返す（2D 表示だけ。実数の台は横軸の下の帯、平面は画面全体。[`MeshResult::raster_info`] の種類 4）。
/// `view` は画面 V [x0, x1, y0, y1]（情報の行の類の点を数える範囲・判定の範囲・塗る範囲。空なら計算する範囲）、
/// `px_w`・`px_h` は画面の大きさ（CSS の画素）。呼ばなくても、類の点と塗れるかは [`MeshResult::class_info`] に返す
#[wasm_bindgen]
pub fn class_style(paint: bool, view: &[f64], px_w: u32, px_h: u32) {
    let view = <[f64; 4]>::try_from(view).unwrap_or([f64::NAN; 4]);
    relation::class::set_style(Some(relation::class::Style { paint, view, px: (px_w, px_h) }));
}

thread_local! {
    /// 次の [`plot`] の、「写像か」の色分けの頼み（[`relation_counts`]）
    static RELATION_COUNTS: std::cell::Cell<Option<relation::judge::fibres::Spec>> = const { std::cell::Cell::new(None) };
}

/// 次の [`plot`] だけに効く、「写像か」の色分け（文書 13 の RL8・D7）。[`relation_style`] と一緒に呼ぶ（範囲は同じ画面 V）。
/// `mode` は 0 出さない（数えられる行かだけ返す）・1 自動（矢印・台つきの定義で、y が 0 個か 2 個以上の列があるときだけ）・
/// 2 x ごと（縦線）・3 y ごと（横線。単射・全射）。`px_w`・`px_h` は画面の大きさ（CSS の画素。列の数は半分で 800 まで）。
/// 2D 表示の、座標系を使わない 2 つ組の関係の行だけ。結果は [`MeshResult::relation_counts`]・[`MeshResult::relation_counts_available`] と
/// 個数の画像（[`MeshResult::raster_info`]）
#[wasm_bindgen]
pub fn relation_counts(mode: u32, px_w: u32, px_h: u32) {
    let v = Some(relation::judge::fibres::Spec { mode: mode.min(3), px: (px_w, px_h) });
    RELATION_COUNTS.with(|s| s.set(v));
}

/// 次の [`plot`] だけに効く、凸性の判定（文書 13 の PO1・D16。⚙「凸か調べる」）。`on` でなければ、調べられる行か（[`MeshResult::convex_available`]）だけ返す。
/// `witness` なら反例の弦の印（端の 2 点を塗った丸、はみ出た点を白丸、弦の線）。`view` は画面 V [横の最小, 最大, 縦の最小, 最大]（調べる範囲。空なら計算する範囲）。
/// 印だけが変わったときは前の判定（行の文字列・定義・パラメータ・範囲が同じ）を使う。結果は [`MeshResult::convex`]
#[wasm_bindgen]
pub fn convex_style(on: bool, witness: bool, view: &[f64]) {
    let view = <[f64; 4]>::try_from(view).unwrap_or([f64::NAN; 4]);
    relation::order::convex::set_style(Some(relation::order::convex::Spec { on, witness, view }));
}

/// 逆関数の枝（文書 13 の MP1）の結果（[`MeshResult::inverse_branches`] ほか）
#[derive(Default)]
struct InverseBranches {
    info: Vec<f64>,
    lines: Vec<f32>,
    parts: Vec<u32>,
    available: bool,
}

/// 行が `縦 = f⁻¹(横)`（f は定義した 1 変数の関数）なら f の名前（`shown` は表示中の座標の名前）
fn inverse_row(source: &str, shown: &[String; 3]) -> Option<String> {
    use parser::{BinOp, Expr, Rel};
    let chains = parser::parse_system_with(source, &expand::names()).ok()?;
    let [c] = chains.as_slice() else { return None };
    if c.rels != [Rel::Eq] {
        return None;
    }
    let inv = |e: &Expr| -> Option<String> {
        let Expr::Bin(BinOp::Mul, a, arg) = e else { return None };
        let Expr::Bin(BinOp::Pow, f, k) = &**a else { return None };
        let Expr::Var(name) = &**f else { return None };
        let ok = k.is_minus_one() && matches!(&**arg, Expr::Var(v) if *v == shown[0]) && expand::function_arity(name) == Some(1);
        ok.then(|| name.clone())
    };
    let is_y = |e: &Expr| matches!(e, Expr::Var(v) if *v == shown[1]);
    match (&c.exprs[0], &c.exprs[1]) {
        (y, e) if is_y(y) => inv(e),
        (e, y) if is_y(y) => inv(e),
        _ => None,
    }
}

/// 逆関数の枝（[`branch_style`]）。使える行でなければ既定（使えない）。`on` でなければ、使える行かだけ
fn inverse_branches_of(source: &str, plot: &equation::Plot, domain: &[f64], shown: &[String; 3], params: &eval::Params, spec: Option<[f64; 4]>) -> InverseBranches {
    use relation::branches::{monotone_upto, trace, BranchError, MAX_MONOTONE};
    // 行の種類（0 定義の行・1 逆関数の行）・f・変数・範囲
    let def_row = match plot {
        equation::Plot::Explicit { axis: 1, names, expr, rotated: false, .. }
            if expand::def_line().and_then(|n| expand::function_arity(&n)) == Some(1) =>
        {
            Some(((**expr).clone(), names[0].clone()))
        }
        _ => None,
    };
    // 画面 V（無ければ計算する範囲）
    let view = spec.filter(|v| v.iter().all(|x| x.is_finite()) && v[0] < v[1] && v[2] < v[3]).unwrap_or([domain[0], domain[1], domain[2], domain[3]]);
    let (kind, f, var, range, shown_range) = match def_row {
        Some((e, v)) => (0u32, e, v, (domain[0], domain[1]), (view[0], view[1])),
        None => {
            let Some(name) = inverse_row(source, shown) else { return InverseBranches::default() };
            let call = parser::Expr::Apply { name, primes: 0, args: vec![parser::Expr::Var(shown[1].clone())] };
            let Ok(e) = expand::expand(&call, params) else { return InverseBranches::default() };
            (1, e, shown[1].clone(), (domain[2], domain[3]), (view[2], view[3]))
        }
    };
    let mut out = InverseBranches { available: true, ..Default::default() };
    if spec.is_none() {
        return out;
    }
    // 区間は計算する範囲で求めて線を描き（画面を少し動かしても線が切れない）、文と「12 区間まで」は画面の中の区間で決める。
    // 計算する範囲は画面の 1.5 倍なので、画面の 3 倍 + 2 個まで求める（超えたら画面の中も多すぎるとみなす）
    let (vlo, vhi) = shown_range;
    let head = |state: f64, n: usize| vec![state, vlo, vhi, kind as f64, n as f64];
    let ms = match monotone_upto(&f, &var, range, params, 3 * MAX_MONOTONE + 2) {
        Ok(ms) => ms,
        Err(BranchError::TooMany(n)) => {
            out.info = head(2.0, n.min(MAX_MONOTONE + 1));
            return out;
        }
        Err(BranchError::Failed(_)) => {
            out.info = head(3.0, 0);
            return out;
        }
    };
    // 画面の中の区間（端は画面で切る。切った端は範囲の端）と、その明暗（計算する範囲の中の番号の偶奇。線の色と同じ）
    let inside: Vec<(usize, relation::branches::Monotone)> = ms
        .iter()
        .enumerate()
        .filter(|(_, m)| m.hi > vlo && m.lo < vhi)
        .map(|(k, m)| {
            let mut c = *m;
            if c.lo < vlo {
                (c.lo, c.lo_open, c.lo_edge) = (vlo, false, true);
            }
            if c.hi > vhi {
                (c.hi, c.hi_open, c.hi_edge) = (vhi, false, true);
            }
            (k, c)
        })
        .filter(|(_, m)| m.hi - m.lo > 1e-9 * (vhi - vlo))
        .collect();
    if inside.len() > MAX_MONOTONE {
        out.info = head(2.0, inside.len());
        return out;
    }
    if inside.is_empty() {
        out.info = head(3.0, 0);
        return out;
    }
    out.info = head(1.0, inside.len());
    for (k, m) in &inside {
        let flags = m.lo_open as u32 | (m.hi_open as u32) << 1 | (m.lo_edge as u32) << 2 | (m.hi_edge as u32) << 3 | ((k % 2) as u32) << 4;
        out.info.extend([m.lo, m.hi, m.dir as f64, flags as f64]);
    }
    // 線: 表示範囲の短いほうの辺の 1/250 より長い線分を分ける。表示範囲から大きく離れた値（極の近く）は描かない
    let (wx, wy) = (domain[1] - domain[0], domain[3] - domain[2]);
    let scale = 1.0 / wx.min(wy).max(1e-300);
    let far = 1e3 * (wx.max(wy) + domain[..4].iter().fold(0.0f64, |a, v| a.max(v.abs())));
    let mut push = |pts: &[(f64, f64)], swap: bool, shade: u32, dashed: bool| {
        if pts.is_empty() {
            return;
        }
        let start = out.lines.len() / 3;
        if start > 0 {
            out.lines.extend([f32::NAN; 3]);
        }
        let first = out.lines.len() / 3;
        for &(t, v) in pts {
            let (x, y) = if swap { (v, t) } else { (t, v) };
            if x.is_nan() {
                out.lines.extend([f32::NAN; 3]);
            } else {
                out.lines.extend([origin::pos32(x, 0), origin::pos32(y, 1), 0.0]);
            }
        }
        out.parts.extend([first as u32, (out.lines.len() / 3 - first) as u32, shade, dashed as u32]);
    };
    for (k, m) in ms.iter().enumerate() {
        let Ok(pts) = trace(&f, &var, m, params, 400, scale, far) else { continue };
        let shade = (k % 2) as u32;
        if kind == 0 {
            push(&pts, false, shade, false);
            push(&pts, true, shade, true);
        } else {
            push(&pts, true, shade, false);
        }
    }
    out
}

/// 点の列（像集合 ⦃a_n∣n∈ℕ⦄）の項の数の既定（文書 11 の PT3。範囲に上の端が無いとき）
pub const DEFAULT_TERMS: usize = 2000;

/// 次の [`plot`] だけに効く、集合の見せ方（文書 11 の PT0・D11・PT1・D12）。`paint` なら、2D 表示の不等式の領域で、
/// 領域の外（表示範囲の中）の三角形も作る（[`MeshResult::take_set_outside`]。画面が灰色の薄い塗りにする。
/// 画素ごとの描き方では画面が uniform の uOutside で塗るので、使わない）。
/// `probe` は「点を調べる」の欄（点の式・半径 ε の式・距離の種類 2|1|0 を `\n` でつないだもの。空なら調べない。
/// 点の欄が空なら原点、半径の欄が空なら 0.5）。結果は [`MeshResult::set_probe`]・[`MeshResult::take_set_probe_fill`]
/// `components` なら、2D 表示の不等式の領域の連結成分を升で数え、成分ごとの色の画像を作る（PT2・D13。[`MeshResult::set_components`]）
/// `terms` は点の列（像集合 ⦃(1/n, 0)∣n∈ℕ⦄）の、範囲に上の端が無いときの項の数（10〜100,000。0 なら既定の 2,000。PT3。[`MeshResult::set_accumulation`]）
#[wasm_bindgen]
pub fn boundary_style(paint: bool, components: bool, probe: &str, terms: u32) {
    BOUNDARY_PAINT.with(|s| s.set(paint));
    BOUNDARY_COMPONENTS.with(|s| s.set(components));
    BOUNDARY_TERMS.with(|s| s.set(terms));
    needed_rows::mention(probe);
    BOUNDARY_PROBE.with(|s| *s.borrow_mut() = probe.to_string());
}

/// 点を調べる（PT1）の欄を読んだもの
#[derive(Clone, Copy, Debug)]
struct ProbeSpec {
    p: [f64; 3],
    eps: f64,
    metric: u32,
}

/// 点を調べる欄（[`boundary_style`] の `probe`）を読む。点は組 `(a, b)`（3D は 3 成分）か、定義した点の名前。
/// 使ったパラメータは `used_params` に足す（スライダーで描き直される）
fn probe_spec(src: &str, params: &eval::Params, dims: usize) -> Result<ProbeSpec, String> {
    let mut parts = src.split('\n');
    let (point, eps, metric) = (parts.next().unwrap_or("").trim(), parts.next().unwrap_or("").trim(), parts.next().unwrap_or("").trim());
    let mut p = [0.0; 3];
    if !point.is_empty() {
        let (v, used) = equation::eval_point_with(point, params).map_err(|e| format!("点 p: {e}"))?;
        expand::note_params(&used);
        if v.len() != dims && !(dims == 2 && v.len() == 3) {
            return Err(format!("点 p は {dims} 成分の組 (…) で書いてください（{} 成分）", v.len()));
        }
        for (a, x) in p.iter_mut().zip(&v).take(dims) {
            *a = *x;
        }
    }
    let eps = if eps.is_empty() {
        0.5
    } else {
        let (v, used) = equation::eval_values_with(eps, params).map_err(|e| format!("半径 ε: {e}"))?;
        expand::note_params(&used);
        match v.as_slice() {
            [e] if *e > 0.0 => *e,
            [_] => return Err("半径 ε は正の数にしてください".into()),
            _ => return Err("半径 ε は数 1 つにしてください".into()),
        }
    };
    let metric = match metric {
        "1" => boundary::probe::METRIC_TAXI,
        "0" => boundary::probe::METRIC_MAX,
        _ => boundary::probe::METRIC_EUCLID,
    };
    Ok(ProbeSpec { p, eps, metric })
}

/// 球 B(p, ε) の中が負になる式（d₂: |q − p|² − ε²、d₁: Σ|q_i − p_i| − ε、d∞: max|q_i − p_i| − ε）。変数は `vars` の初めの `dims` 個
fn ball_program(pr: &ProbeSpec, vars: &[String], dims: usize) -> Option<eval::Program> {
    use parser::{BinOp, Expr};
    let bin = |op, a: Expr, b: Expr| Expr::Bin(op, Box::new(a), Box::new(b));
    let comps: Vec<Expr> = (0..dims).map(|a| Some(bin(BinOp::Sub, Expr::Var(vars.get(a)?.clone()), Expr::Num(pr.p[a])))).collect::<Option<_>>()?;
    let abs = |e: Expr| Expr::Call(functions::Func::Abs, vec![e]);
    let sum = |es: Vec<Expr>| es.into_iter().reduce(|a, b| bin(BinOp::Add, a, b)).unwrap_or(Expr::Num(0.0));
    let body = match pr.metric {
        boundary::probe::METRIC_TAXI => bin(BinOp::Sub, sum(comps.into_iter().map(abs).collect()), Expr::Num(pr.eps)),
        boundary::probe::METRIC_MAX => bin(BinOp::Sub, Expr::Call(functions::Func::Max, comps.into_iter().map(abs).collect()), Expr::Num(pr.eps)),
        _ => bin(BinOp::Sub, sum(comps.into_iter().map(|c| bin(BinOp::Pow, c, Expr::Num(2.0))).collect()), Expr::Num(pr.eps * pr.eps)),
    };
    let names: Vec<&str> = vars.iter().map(String::as_str).collect();
    eval::Program::compile_with(&body, &names, &eval::Params::new()).ok()
}

/// 球と集合の重なり B(p, ε) ∩ V の三角形（PT1 の 4。2D）: 塗りの不等式に「球の中」を足した領域を、球を囲む箱の中で作る
fn probe_fill(cuts: &[eval::Program], strict: &[bool], pr: &ProbeSpec, dom: mesh::Domain) -> Vec<f32> {
    let Some(ball) = cuts.first().and_then(|g| ball_program(pr, g.vars(), 2)) else { return Vec::new() };
    let mut lo = dom.lo;
    let mut hi = dom.hi;
    for a in 0..2 {
        lo[a] = lo[a].max(pr.p[a] - pr.eps);
        hi[a] = hi[a].min(pr.p[a] + pr.eps);
        if lo[a] >= hi[a] {
            return Vec::new();
        }
    }
    let mut cs = cuts.to_vec();
    cs.push(ball);
    let mut st = strict.to_vec();
    st.resize(cuts.len(), false);
    st.push(true);
    let m = mesh::Field::region_strict(&cs, &st).cap(mesh::Domain { lo, hi }, 2, 0.0, true, 96);
    let mut out = Vec::with_capacity(m.indices.len() * 3);
    for &k in &m.indices {
        let k = k as usize * 3;
        out.extend_from_slice(&[m.positions[k], m.positions[k + 1], 0.0]);
    }
    out
}

/// 連結成分の升の数（PT2 の 1・5）: 512 × 512、動かしている間は 128 × 128。偶数にする（升の中心が対称な表示範囲の真ん中に乗らない）
const COMPONENTS_GRID: usize = 512;
const COMPONENTS_GRID_COARSE: usize = 128;

/// 連結成分を数えて、[`MeshResult::set_components`] の並びと、成分ごとの色の画像（分類。番号 0〜7 は成分、8 個目からと
/// 小さすぎる部分は −3（その他の色）、集合の外は NaN）を作る（文書 11 の PT2）
fn components_picture(set: &boundary::SetScene, dom: mesh::Domain, cracks: &[f32], refine: bool) -> (Vec<f64>, Option<raster::Raster>) {
    let n = if refine { COMPONENTS_GRID } else { COMPONENTS_GRID_COARSE };
    let rect = [dom.lo[0], dom.hi[0], dom.lo[1], dom.hi[1]];
    let c = boundary::components_2d(set, rect, n, n, cracks);
    let mut r = raster::Raster::new(raster::RasterKind::Class, rect, n, n, 1);
    for (d, &l) in r.data.iter_mut().zip(&c.labels) {
        *d = match l {
            -1 => f32::NAN,
            0..=7 => l as f32,
            _ => -3.0,
        };
    }
    let info = vec![c.count as f64, c.holes as f64, c.cut_by_box as f64, c.tiny as f64, n as f64, n as f64];
    (info, Some(r))
}

/// 点を調べた結果を [`MeshResult::set_probe`] の並びにする
fn probe_info(pr: &ProbeSpec, r: &boundary::Probe, dims: usize, approx: bool) -> Vec<f64> {
    vec![pr.p[0], pr.p[1], pr.p[2], pr.eps, f64::from(pr.metric), r.place.code(), r.dist, f64::from(u8::from(r.member)), dims as f64, f64::from(u8::from(approx))]
}

/// 次の [`plot`] だけに効く、周転円 `epicycles(γ, N, τ)` の並べ方（文書 4 の E1・D14）。
/// false なら $c_0$ の後を半径 $\lvert c_k\rvert$ の大きい順（既定）、true なら $k = 1, -1, 2, -2, \dots$ の順
#[wasm_bindgen]
pub fn epicycles_style(by_k: bool) {
    EPICYCLES_BY_K.with(|s| s.set(by_k));
}

thread_local! {
    /// 次の [`plot`] の IFS のカオス・ゲームの点の数（[`ifs_style`]。0 なら既定）
    static IFS_POINTS: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// 次の [`plot`] だけに効く、IFS `ifs(f, g, h)` のカオス・ゲームの点の数（文書 3 の I1）。0 なら既定の 10 万。上限は置かない（入れる場所が取れなければ誤り）
#[wasm_bindgen]
pub fn ifs_style(points: u32) {
    IFS_POINTS.with(|s| s.set(points));
}

/// 直前の [`plot`] が描いた IFS の行の、点ごとの色の位置（0〜1。点の並びと同じ順。文書 3 の F8。画面が配色で塗る）。
/// 写像の番号の並びから決める（[`ifs::take_shades`]）。IFS の行でなければ空。取り出すのは 1 回だけ
#[wasm_bindgen]
pub fn ifs_shades() -> Vec<f32> {
    ifs::take_shades()
}

thread_local! {
    /// 次の [`plot`] の双曲平面の模型（[`hyperbolic_style`]。0: 円板、1: 上半平面）
    static HYPERBOLIC_MODEL: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// 次の [`plot`] だけに効く、双曲平面の模型（文書 3 の Y0・D10）。0 ならポアンカレ円板（既定）、1 なら上半平面
#[wasm_bindgen]
pub fn hyperbolic_style(model: u32) {
    HYPERBOLIC_MODEL.with(|s| s.set(model));
}

/// 次の [`plot`] だけに効く、写像の行 `z ↦ f(z)` の格子（文書 4 の C0・D2）。`polar` なら極の格子 $z = r e^{i\theta}$、
/// `lines` は範囲を何等分した所に線を引くか（族ごとに lines + 1 本。1〜64、既定 16）
#[wasm_bindgen]
pub fn conformal_style(polar: bool, lines: u32) {
    CONFORMAL_STYLE.with(|s| s.set((polar, if lines == 0 { 16 } else { lines.clamp(1, 64) })));
}

thread_local! {
    /// 次の [`plot`] の、座標を使う入れ子の … を描く段（[`ellipsis_style`]。NaN なら極限）
    static ELLIPSIS_STAGE: std::cell::Cell<f64> = const { std::cell::Cell::new(f64::NAN) };
}

/// 次の [`plot`] だけに効く、「…」の略記の見せ方（文書 19 の D13）。`stage` は座標を使う入れ子の行（$x^{x^{\cdots}}$）を描く段 $m$
/// （0 以上の整数。極限でなく $m$ 段で打ち切った値の曲線）。NaN・負の数なら極限。上限は付けない（D15）
#[wasm_bindgen]
pub fn ellipsis_style(stage: f64) {
    ELLIPSIS_STAGE.with(|s| s.set(stage));
}

/// 直前の [`plot`] の「…」の読み方を、行をまるごと置き換える明示の書き方（LaTeX。複数行は改行で区切る。文書 19 の D7）にしたもの。無ければ空
#[wasm_bindgen]
pub fn ellipsis_rewritten() -> String {
    ellipsis::last_rewritten()
}

/// 直前の [`plot`] が「規則が 1 つに決まりません」になったときの読み方の候補（D6）。ボタンの文と明示の書き方を交互に並べる。読み出すと空になる
#[wasm_bindgen]
pub fn ellipsis_candidates() -> Vec<String> {
    ellipsis::take_candidates().into_iter().flat_map(|(label, rewritten)| [label, rewritten]).collect()
}

/// 次の [`plot`] だけに効く、線形写像の行 `x ↦ A x` の格子の間隔 `step`（画面の 2D の方眼の間隔。0 なら 1）と
/// 「順に写す」`staged`（積の因子ごとに段に分ける。LX7。文書 14 の LX1）
#[wasm_bindgen]
pub fn linear_style(step: f64, staged: bool) {
    LINEAR_STYLE.with(|s| s.set((if step.is_finite() && step > 0.0 { step } else { 0.0 }, staged)));
}

/// 次の [`plot`] だけに効く、極小曲面 `weierstrass(f, g)` の格子（文書 4 の J0・D10）。
/// false なら長方形 $z = u + iv$、true なら極 $z = u e^{iv}$（カテノイド・ヘリコイドのように原点に極があるもの）
#[wasm_bindgen]
pub fn weierstrass_style(polar: bool) {
    WEIERSTRASS_STYLE.with(|s| s.set(polar));
}

// ---- 常微分方程式の初期値（計画 M9） ----

thread_local! {
    static ODE_INIT_SRC: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
    static ODE_START_SRC: std::cell::RefCell<(String, bool)> = const { std::cell::RefCell::new((String::new(), false)) };
    static ODE_SECTION_SRC: std::cell::RefCell<Option<section::SectionSrc>> = const { std::cell::RefCell::new(None) };
    /// 次の [`plot`] だけに効く、厳密解の一覧（[`ode_exact`]）。`plot` の始めに [`ODE_EXACT`] へ移す
    static ODE_EXACT_SRC: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
    /// 今の [`plot`] の厳密解の一覧（[`ode_built`] が読む）
    static ODE_EXACT: std::cell::RefCell<Vec<OdeExact>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// 次の [`plot`] だけに効く、常微分方程式の厳密解（文書 8 の OD2・OD1）。厳密値の道の [`ExactResult::ode_plot`] をそのまま渡す。
/// 初期値（初期時刻と状態の全部の成分の値）が一覧の行と同じ解曲線は、数値解の代わりに厳密解の式の値で描く
/// （1 階・2 階以上の 1 本の行と、連立の行。描く成分の全部に式があるときだけ）。
/// 数値解と表示範囲の中で合わない・式が途中で定義されない解曲線は、数値解のまま（偽の線を描かない）
#[wasm_bindgen]
pub fn ode_exact(src: &str) {
    needed_rows::mention(src);
    ODE_EXACT_SRC.with(|s| *s.borrow_mut() = src.to_string());
}

/// 厳密解の一覧の 1 本（`exact::ode::plot_spec`・`exact::ode_linear::plot_spec` の 1 行。タブ区切りの
/// 「成分の名前（, 区切り）, 独立変数, 初期時刻, 状態の初期値（, 区切り）, 最初の成分の式, LaTeX, 2 つ目からの成分の式…」）
#[derive(Debug, Clone)]
struct OdeExact {
    /// 式のある成分の名前（状態の名前。1 本の行なら未知関数 1 つ、連立なら 0 階の成分）と、独立変数の名前
    names: Vec<String>,
    var: String,
    t0: f64,
    /// 状態の全部の成分の初期値（導関数の成分も）
    init: Vec<f64>,
    /// 成分ごとの解 φ（エンジンの文字列）
    engines: Vec<String>,
}

/// [`ode_exact`] の文字列を読む（読めない行は飛ばす）
fn ode_exact_parse(src: &str) -> Vec<OdeExact> {
    src.lines()
        .filter_map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            let [names, var, t0, init, engine, _latex, rest @ ..] = f.as_slice() else { return None };
            let t0 = t0.trim().parse::<f64>().ok().filter(|v| v.is_finite())?;
            let init: Vec<f64> = init.split(',').map(|v| v.trim().parse::<f64>().ok().filter(|v| v.is_finite())).collect::<Option<_>>()?;
            let names: Vec<String> = names.split(',').map(|n| n.trim().to_string()).collect();
            let engines: Vec<String> = std::iter::once(*engine).chain(rest.iter().copied()).map(|e| e.trim().to_string()).collect();
            (names.len() == engines.len() && engines.iter().all(|e| !e.is_empty()) && names.iter().all(|n| !n.is_empty()))
                .then(|| OdeExact { names, var: var.trim().to_string(), t0, init, engines })
        })
        .collect()
}

/// 数値解の点の列 `seq`（時刻と、描く成分の値の並び。時刻の順）を、厳密解の成分 φ_j（`progs[j]`）の値に置き換える（文書 8 の OD2・OD1）。
/// 置き換えられなければ None（数値解のまま描く）。`axes[j]` は成分 j を入れる表示の軸（食い違いの大きさを測る範囲）。
/// - どれかの φ_j が数値解と合わない点（表示範囲の中、または近く）が 1 つでもあれば None（違う枝・違う解の式で偽の線を描かない）
/// - 初期時刻から外へ向かって、φ のどれかが定義されない点（解の定義域の端・極の向こう）に来たら、そこで切る。
///   ただし切った先に数値解の点が 4 つ以上残るなら None（途中の穴かもしれない）
/// 数値解は、解の爆発（止める箱を出た）・定義域の端で止まっているので、厳密解もそこまでしか描かない（計画の OD2 の 4）
fn ode_exact_points(progs: &[eval::Program], seq: &[(f64, Vec<f64>)], t0: f64, dom: &mesh::Domain, axes: &[usize]) -> Option<Vec<(f64, Vec<f64>)>> {
    if seq.is_empty() || progs.is_empty() || progs.len() != axes.len() {
        return None;
    }
    let mut out = [num_complex::Complex64::new(0.0, 0.0)];
    let ts: Vec<f64> = seq.iter().map(|p| p.0).collect();
    let mut ys = vec![vec![f64::NAN; progs.len()]; ts.len()];
    for (k, t) in ts.iter().enumerate() {
        for (j, prog) in progs.iter().enumerate() {
            prog.eval_batch(&[&[*t][..]], &mut out);
            let v = eval::as_real(out[0]);
            // 虚部の残る値（実数で定義されない所）は定義されないとみなす
            ys[k][j] = if out[0].im.abs() <= 1e-9 * out[0].re.abs().max(1.0) { v } else { f64::NAN };
        }
    }
    let defined = |k: usize| ys[k].iter().all(|v| v.is_finite());
    // 軸ごとの大きさ: 表示範囲の幅。食い違いの許し: 画面の 1/2000 か、値の 1e-4 倍
    let ranges: Vec<(f64, f64)> = axes.iter().map(|&iu| (dom.lo[iu].min(dom.hi[iu]), dom.lo[iu].max(dom.hi[iu]))).collect();
    let start = ts.iter().position(|t| *t >= t0).unwrap_or(ts.len() - 1);
    // 初期時刻から外へ: 前へ・後ろへ、それぞれ φ が定義される所まで
    let mut first = start;
    let mut last = start;
    if !defined(start) {
        return None;
    }
    while last + 1 < ts.len() && defined(last + 1) {
        last += 1;
    }
    while first > 0 && defined(first - 1) {
        first -= 1;
    }
    if ts.len() - 1 - last > 3 || first > 3 {
        return None;
    }
    for k in first..=last {
        for (j, &(lo, hi)) in ranges.iter().enumerate() {
            let height = (hi - lo).abs().max(1e-12);
            let near = |y: f64| y >= lo - height && y <= hi + height;
            let (yn, ye) = (seq[k].1[j], ys[k][j]);
            if !yn.is_finite() {
                return None;
            }
            if !(near(yn) || near(ye)) {
                continue;
            }
            if (ye - yn).abs() > 5e-4 * height + 1e-4 * yn.abs() {
                return None;
            }
        }
    }
    Some((first..=last).map(|k| (ts[k], ys[k].clone())).collect())
}

/// 次の [`plot`] だけに効く、常微分方程式のポアンカレ断面（文書 4 の B6・D7）。`kind` は 0 = 断面なし、1 = 平面「`coord` = `value`」
/// （`both` なら両方の向き、でなければ増える向きに横切った所）、2 = 周期 `period` ごと（空なら 2π）。`skip` は描かない過渡時間（空なら 0）、
/// `curves` なら解曲線も一緒に描く。式の欄はスライダーの文字を使ってよい
#[wasm_bindgen]
pub fn section_style(kind: u32, coord: &str, value: &str, both: bool, period: &str, skip: &str, curves: bool) {
    [coord, value, period, skip].into_iter().for_each(needed_rows::mention);
    let v = (kind == 1 || kind == 2).then(|| section::SectionSrc {
        kind,
        coord: coord.to_string(),
        value: value.to_string(),
        both,
        period: period.to_string(),
        skip: skip.to_string(),
        curves,
    });
    ODE_SECTION_SRC.with(|s| *s.borrow_mut() = v);
}

/// 次の [`plot`] だけに効く、常微分方程式の初期時刻の欄（式。空なら 0）。`legacy` は初期時刻の欄が無かった前の保存データで、
/// 欄が空なら前の規則（範囲に 0 があれば 0、無ければ範囲の始まり）で決める（#131）
#[wasm_bindgen]
pub fn ode_start(src: &str, legacy: bool) {
    needed_rows::mention(src);
    ODE_START_SRC.with(|s| *s.borrow_mut() = (src.to_string(), legacy));
}

/// 次の [`plot`] だけに効く、常微分方程式の初期値の欄（状態の成分ごとの式を `\n` でつないだもの。空の行は既定の値）
#[wasm_bindgen]
pub fn ode_init(src: &str) {
    needed_rows::mention(src);
    ODE_INIT_SRC.with(|s| *s.borrow_mut() = src.to_string());
}

// ---- ベクトル場の矢印（計画 M8） ----

/// 2D 表示の脱出時間の図（文書 3 の F2。[`MeshResult::fractal_info`] など）
#[derive(Debug, Clone)]
struct FractalOut {
    glsl: String,
    params: Vec<String>,
    values: Vec<f64>,
    max_iter: u32,
    radius: f64,
    degree: u32,
    /// GPU に移せない式の予備の画像（CPU の基準の実装）
    raster: Option<fractal::EscapeRaster>,
    /// ニュートン法の図（文書 3 の F3）なら、色を分ける根
    roots: Option<Vec<num_complex::Complex64>>,
    /// ジュリア集合の小窓（文書 3 の F4）に使える行か
    julia: bool,
    /// 反復の写像の行 `@iterate`（文書 3 の F5）か（固定の見せ方が無く、いつも点の群を動かす）
    iterate: bool,
    /// 動きの見せ方（F5）で GLSL に移せない式の、前もって計算した点の群の軌道
    motion: Option<fractal::MotionPath>,
    /// 収束の図（文書 3 の F6 の 3）なら、収束先の点（`roots`）ごとの軌道の番号など
    converge: Option<fractal::ConvergeInfo>,
    /// 脱出時間の規則が多項式で、深い拡大（摂動法。文書 3 の K2）に入れるか
    deep_ok: bool,
    /// 深い拡大を GPU で描く材料（文書 3 の K3。画面が [`deep_gpu`] で頼んだとき。あれば予備の画像は作らない）
    deep_gpu: Option<perturb::DeepGpu>,
    /// 臨界点の案内（文書 3 の F7 の 3。マンデルブロ集合の形の脱出時間の行）
    critical: Option<fractal::CriticalHint>,
    /// 軌道の罠の点の既定（文書 3 の F8 の 3。ジュリア集合の形の脱出時間の行で、z = 0 から十分回した点。[`fractal::trap_seed`]）
    trap: Option<num_complex::Complex64>,
}

thread_local! {
    /// 次の [`plot`] だけに効く、脱出時間の図の脱出半径（[`fractal_style`]）
    static FRACTAL_RADIUS: std::cell::Cell<f64> = const { std::cell::Cell::new(fractal::DEFAULT_RADIUS) };
}

/// 次の [`plot`] で、脱出時間の図（`@escape`。文書 3 の F2・D3）の脱出半径を決める（その 1 回だけ。2 以下・有限でなければ既定の 256）
#[wasm_bindgen]
pub fn fractal_style(radius: f64) {
    FRACTAL_RADIUS.with(|r| r.set(if radius.is_finite() && radius >= 2.0 { radius } else { fractal::DEFAULT_RADIUS }));
}

thread_local! {
    /// 次の [`plot`] だけに効く、点の群を動かす見せ方（[`iterate_style`]。文書 3 の F5）
    static MOTION_STYLE: std::cell::Cell<fractal::MotionStyle> = std::cell::Cell::new(fractal::MotionStyle::default());
}

/// 次の [`plot`] で、脱出時間・ニュートン法の行を点の群を動かす見せ方（文書 3 の F5）にする（その 1 回だけ。`@iterate` の行はいつも動き）。
/// `rect` は始めの点の範囲 [x₀, x₁, y₀, y₁]（空なら表示範囲に入る最大の正方形）、`nx`・`ny` は横・縦の数（0 なら既定の 256。上限は置かない）。
/// GPU の描き方では計算エンジンは何もせず（点の位置は材質が計算する）、GLSL に移せない式だけ、点の群の軌道を前もって計算する
#[wasm_bindgen]
pub fn iterate_style(motion: bool, rect: &[f64], nx: u32, ny: u32) {
    let rect = (rect.len() == 4 && rect.iter().all(|v| v.is_finite()) && rect[1] > rect[0] && rect[3] > rect[2]).then(|| [rect[0], rect[1], rect[2], rect[3]]);
    let n = |k: u32| if k == 0 { fractal::ITERATE_DEFAULT_GRID } else { k as usize };
    MOTION_STYLE.with(|s| s.set(fractal::MotionStyle { motion, rect, nx: n(nx), ny: n(ny) }));
}

// ---- 深い拡大の表示の状態（文書 3 の K1）----
//
// 深い拡大の間、画面（Viewer）の 2D の座標は「中心の 10 進の文字列 (re, im) からのずれ ÷ 10^k」（k は幅の位）。
// 中心は止まるたびに deep_move で作り直し、画面の座標をその中心に置き直す（web/src/lib/deepView.ts）。
// K0 の基準点（f64 の中心を 32 ビットの頂点から引く）とは別の層で、深い拡大の間の画面の座標は 0 の近くなので、K0 の基準点はいつも 0。

/// 深い拡大の表示（次の 1 回の [`plot`] だけに効く）。K1 では f64 の基準点 + ずれで描く（摂動法は K2・K3）
#[derive(Clone, Debug)]
pub struct DeepView {
    /// 中心の 10 進の文字列（K2 の基準の軌道に使う）
    pub re: String,
    pub im: String,
    /// 中心の f64 の近似
    pub c: [f64; 2],
    /// 画面の座標の単位 10^k の k
    pub k: i32,
}

impl DeepView {
    /// 画面の座標の範囲 [x₀, x₁, y₀, y₁] → f64 の絶対の座標（中心 + 10^k × 画面の座標。幅 10^{-13} ほどより細かいと f64 の刻みで粗くなる）
    pub fn abs_rect(&self, r: [f64; 4]) -> [f64; 4] {
        let s = 10f64.powi(self.k);
        [self.c[0] + s * r[0], self.c[0] + s * r[1], self.c[1] + s * r[2], self.c[1] + s * r[3]]
    }
}

thread_local! {
    static DEEP_VIEW: std::cell::RefCell<Option<DeepView>> = const { std::cell::RefCell::new(None) };
    /// 次の [`plot`] の深い拡大を GPU で描くか（[`deep_gpu`]）
    static DEEP_GPU: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// 次の [`plot`] の深い拡大で回数を深さに合わせて増やすか（[`deep_auto_iter`]。既定オン）
    static DEEP_AUTO_ITER: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
}

/// 次の [`plot`] の深い拡大で、脱出時間の回数を深さに合わせて増やすか（文書 3 の K4・D9。その 1 回だけ。呼ばなければオン）。
/// オンなら回数は $\max\!\left(N,\ \left\lceil 64\left(1 + \log_2 \frac{3}{\text{幅}}\right)\right\rceil\right)$（[`perturb::deep_iterations`]。幅 $10^{-100}$ で 21,426 回）。
/// 増やした回数は `fractal_info` の回数（画面の GPU のループ・色）にも入る
#[wasm_bindgen]
pub fn deep_auto_iter(on: bool) {
    DEEP_AUTO_ITER.with(|c| c.set(on));
}

/// 次の [`plot`] の深い拡大（[`deep_view`]）を GPU の摂動法で描く（文書 3 の K3。その 1 回だけ）。画面が浮動小数点のテクスチャに描けるときに頼む。
/// 頼むと、予備の画像（K2 の CPU の摂動法。約 1 秒）の代わりに、基準の軌道と差の式の GLSL を返す（`fractal_deep_glsl` など）
#[wasm_bindgen]
pub fn deep_gpu(on: bool) {
    DEEP_GPU.with(|c| c.set(on));
}

/// 次の [`plot`] を深い拡大の表示で描く（その 1 回だけ。`re` が空なら深い拡大でない）。表示範囲は中心 (re, im) からのずれ ÷ 10^k の座標で渡す
#[wasm_bindgen]
pub fn deep_view(re: &str, im: &str, k: i32) {
    let parse = |s: &str| bigfloat::BigFloat::parse(s, 128).map(|b| b.to_f64()).ok();
    let v = match (re.is_empty(), parse(re), parse(im)) {
        (false, Some(x), Some(y)) => Some(DeepView { re: re.into(), im: im.into(), c: [x, y], k }),
        _ => None,
    };
    DEEP_VIEW.with(|d| *d.borrow_mut() = v);
}

/// 深い拡大の中心 (re, im) を (dx, dy)（幅 = width_mant · 10^width_exp を 1 とした量。f64）だけ動かした中心の文字列 [re, im]。
/// 小数点以下の桁数は幅の位 + 6（丸めの差は幅の 5 × 10⁻⁷ 倍以下）。読めなければ空
#[wasm_bindgen]
pub fn deep_move(re: &str, im: &str, width_mant: f64, width_exp: i32, dx: f64, dy: f64) -> Vec<String> {
    bigfloat::move_center(re, im, width_mant, width_exp, dx, dy).map_or(Vec::new(), |(a, b)| vec![a, b])
}

/// 中心の文字列を、幅 width_mant · 10^width_exp の画面に出す桁数（小数点以下 = 幅の位 + extra）に四捨五入した文字列。読めなければ空
#[wasm_bindgen]
pub fn deep_format(s: &str, width_mant: f64, width_exp: i32, extra: i32) -> String {
    bigfloat::format_center(s, width_mant, width_exp, i64::from(extra)).unwrap_or_default()
}

/// 3D のフラクタルの光線 1 本（文書 3 の I3。押した点。画面のスレッドの WASM）。`info` は [`MeshResult::fractal3d_info`]、
/// 光線は o + t d（d は長さ 1 にする）の t ∈ [t₀, t₁]、`pixel` は距離 1 での 1 画素の大きさ（GPU の材質の uPixel と同じ）。
/// 結果は [t, 歩数, x, y, z, 法線 3 つ, マンデルバルブの脱出までの回数（メンガーは 0）]。当たらなければ空
#[wasm_bindgen]
pub fn de_ray(info: &[f64], o: &[f64], d: &[f64], t0: f64, t1: f64, pixel: f64) -> Vec<f64> {
    let (Some(shape), [ox, oy, oz], [dx, dy, dz]) = (fractal3d::Shape3::from_info(info), o, d) else { return Vec::new() };
    let len = (dx * dx + dy * dy + dz * dz).sqrt();
    if !(len > 0.0) || !t0.is_finite() || !t1.is_finite() {
        return Vec::new();
    }
    let d = [dx / len, dy / len, dz / len];
    let o = [*ox, *oy, *oz];
    let Some(h) = fractal3d::march(&shape, o, d, t0 * len, t1 * len, pixel, fractal3d::MAX_STEPS) else { return Vec::new() };
    let n = match shape {
        fractal3d::Shape3::Mandelbulb { power, iters } => fractal3d::mandelbulb_distance(h.point, power, iters).1,
        fractal3d::Shape3::Menger { .. } => 0,
    };
    let mut out = vec![h.t / len, f64::from(h.steps)];
    out.extend(h.point);
    out.extend(h.normal);
    out.push(f64::from(n));
    out
}

/// 脱出時間の図の 1 点の値（文書 3 の F2。カーソルの下の点。画面のスレッドの WASM で 1 点だけ）。定義は先に [`definitions`] で渡す。
/// 結果は [n, ν, N]（脱出しなければ n = ν = −1）。`@escape` の行でない・誤りなら空
#[wasm_bindgen]
pub fn escape_pick(source: &str, param_names: &str, param_values: &[f64], x: f64, y: f64, radius: f64) -> Vec<f64> {
    let names: Vec<&str> = param_names.split(',').filter(|s| !s.is_empty()).collect();
    if param_values.len() != 2 * names.len() {
        return Vec::new();
    }
    let consts: eval::Params =
        names.iter().enumerate().map(|(k, n)| (n.to_string(), num_complex::Complex64::new(param_values[2 * k], param_values[2 * k + 1]))).collect_tree();
    let Ok((_defs, source)) = take_definitions_of(&consts, source) else { return Vec::new() };
    let Ok(rule) = fractal::escape_rule_of_line(&source, &consts) else { return Vec::new() };
    let radius = if radius.is_finite() && radius >= 2.0 { radius } else { fractal::DEFAULT_RADIUS };
    let d = fractal::rule_degree(&rule);
    match fractal::escape_count_at(&rule, x, y, rule.max_iter, radius, d) {
        Some((n, nu)) => vec![f64::from(n), nu, f64::from(rule.max_iter)],
        None => vec![-1.0, -1.0, f64::from(rule.max_iter)],
    }
}

/// 敷き詰めの図の 1 点の値（文書 3 の Y1。押した点。画面のスレッドの WASM で 1 点だけ）。定義は先に [`definitions`] で渡す。
/// 模型は 0 円板・1 上半平面。結果は [基本の三角形に入ったか（0・1）, 鏡映の偶奇, 多角形の中心と原点の多角形の中心の距離, 内接円の半径,
/// 幾何（−1 双曲・0 平面・1 球）, 折り返しの組の数]。双曲で円板（上半平面）の外なら [−1]。`@tiling` の行でない・誤りなら空
#[wasm_bindgen]
pub fn tiling_pick(source: &str, param_names: &str, param_values: &[f64], x: f64, y: f64, model: u32) -> Vec<f64> {
    let names: Vec<&str> = param_names.split(',').filter(|s| !s.is_empty()).collect();
    if param_values.len() != 2 * names.len() {
        return Vec::new();
    }
    let consts: eval::Params =
        names.iter().enumerate().map(|(k, n)| (n.to_string(), num_complex::Complex64::new(param_values[2 * k], param_values[2 * k + 1]))).collect_tree();
    let Ok((_defs, source)) = take_definitions_of(&consts, source) else { return Vec::new() };
    hyperbolic::set_model(model);
    let scene = hyperbolic::tiling_scene(&source, &consts);
    hyperbolic::set_model(0);
    let Ok(scene) = scene else { return Vec::new() };
    let t = &scene.tiling;
    match scene.pixel(num_complex::Complex64::new(x, y), hyperbolic::FOLD_LIMIT) {
        None => vec![-1.0],
        Some(f) => vec![if f.done { 1.0 } else { 0.0 }, f64::from(f.parity), t.dist0(f.center), t.inradius(), t.curvature.g(), f64::from(f.steps)],
    }
}

/// ニュートン法の図の 1 点の値（文書 3 の F3。押した点。画面のスレッドの WASM で 1 点だけ）。定義は先に [`definitions`] で渡す。
/// 結果は [着いた回数 k, ν, N, 根の Re, Im]（N 回までに根に着かなければ [−1, −1, N]）。`@newton` の行でない・誤りなら空
#[wasm_bindgen]
pub fn newton_pick(source: &str, param_names: &str, param_values: &[f64], x: f64, y: f64) -> Vec<f64> {
    let names: Vec<&str> = param_names.split(',').filter(|s| !s.is_empty()).collect();
    if param_values.len() != 2 * names.len() {
        return Vec::new();
    }
    let consts: eval::Params =
        names.iter().enumerate().map(|(k, n)| (n.to_string(), num_complex::Complex64::new(param_values[2 * k], param_values[2 * k + 1]))).collect_tree();
    let Ok((_defs, source)) = take_definitions_of(&consts, source) else { return Vec::new() };
    let Ok(nr) = fractal::newton_rule_of_line(&source, &consts) else { return Vec::new() };
    let max = f64::from(nr.rule.max_iter);
    match fractal::newton_at(&nr, x, y) {
        Some((root, k, nu)) => vec![f64::from(k), nu, max, root.re, root.im],
        None => vec![-1.0, -1.0, max],
    }
}

thread_local! {
    /// 次の [`plot`] だけに効く、2 変数のニュートン法の曲線を重ねるか（[`newton_style`]）
    static NEWTON_CURVES: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
}

/// 次の [`plot`] で、2 変数のニュートン法 `@newton((X, Y), N)`（文書 3 の F6 の 2）に X = 0・Y = 0 の曲線と根（交点）を重ねるか（その 1 回だけ。呼ばなければ重ねる）
#[wasm_bindgen]
pub fn newton_style(curves: bool) {
    NEWTON_CURVES.with(|c| c.set(curves));
}

thread_local! {
    /// 次の [`plot`] だけに効く、フラクタルの行だけが使う定義の名前（[`fractal_defs`]）
    static FRACTAL_DEFS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// 次の [`plot`] で図を描かない定義の名前（カンマ区切り。文書 3 の F7 の 2。その 1 回だけ）。
/// 脱出時間・ニュートン法・収束・iterate の行だけが使う定義（`f(z) = z^3 - 1`・`X(x, y) = …`）は、
/// 曲線・面がフラクタルの図を覆うので描かない。どの行が使うかは画面が知っている（定義の一覧には定義の行しか来ない）ので、画面が決めて渡す
#[wasm_bindgen]
pub fn fractal_defs(names: &str) {
    needed_rows::mention(names);
    FRACTAL_DEFS.with(|c| *c.borrow_mut() = names.split(',').map(str::trim).filter(|n| !n.is_empty()).map(String::from).collect());
}

/// 収束の図の 1 点の値（文書 3 の F6 の 3。押した点。画面のスレッドの WASM で 1 点だけ）。定義は先に [`definitions`] で渡す。
/// 結果は [着いた回数 k, ν, N, 周期 p, 収束先の Re, Im]（N 回までに着かなければ [−1, −1, N]）。`@converge` の行でない・誤りなら空
#[wasm_bindgen]
pub fn converge_pick(source: &str, param_names: &str, param_values: &[f64], x: f64, y: f64) -> Vec<f64> {
    let names: Vec<&str> = param_names.split(',').filter(|s| !s.is_empty()).collect();
    if param_values.len() != 2 * names.len() {
        return Vec::new();
    }
    let consts: eval::Params =
        names.iter().enumerate().map(|(k, n)| (n.to_string(), num_complex::Complex64::new(param_values[2 * k], param_values[2 * k + 1]))).collect_tree();
    let Ok((_defs, source)) = take_definitions_of(&consts, source) else { return Vec::new() };
    let Ok(cr) = fractal::converge_rule_of_line(&source, &consts) else { return Vec::new() };
    let max = f64::from(cr.rule.max_iter);
    match fractal::converge_at(&cr, x, y) {
        Some(a) => vec![f64::from(a.count), a.nu, max, f64::from(a.period), a.point.re, a.point.im],
        None => vec![-1.0, -1.0, max],
    }
}

thread_local! {
    /// 次の [`plot`] だけに効く、ベクトル場の矢印の数と、長さをそろえるか（[`field_style`]）
    static FIELD_STYLE: std::cell::Cell<(u32, bool, u32, f64, bool)> = const { std::cell::Cell::new((0, false, 0, 0.0, true)) };
}

/// 次の [`plot`] で、ベクトル場の矢印をどう描くかを決める（その 1 回だけ）。`count` は各軸の矢印の数（0 なら既定: 3D で 9、2D で 18）、
/// `unit` なら長さをそろえる。`stream` は流線の始点の各軸の数（0 なら流線なし。計画 M9）。
/// `view` は 2D の画面の横の幅（文書 10 の VW3。矢印・流線の始点の格子の間隔を「幅 / 本数」から決める。0 なら表示範囲の横の幅）。
/// `normal` は、2D で面に垂直な成分を色にするか（文書 10 の SL8。既定は入。垂直な成分がどこも 0 の場は、入でも大きさの色）
#[wasm_bindgen]
pub fn field_style(count: u32, unit: bool, stream: u32, view: f64, normal: bool) {
    FIELD_STYLE.with(|f| f.set((count, unit, stream, view, normal)));
}

/// 1 つの点での右辺（状態と独立変数 → 状態の導関数）
pub(crate) fn ode_rhs(rhs: &[eval::Program]) -> impl FnMut(f64, &[f64], &mut [f64]) + '_ {
    let mut out = [num_complex::Complex64::new(0.0, 0.0)];
    move |t, y, dy| {
        let mut cols: Vec<[f64; 1]> = y.iter().map(|v| [*v]).collect();
        cols.push([t]);
        let inputs: Vec<&[f64]> = cols.iter().map(|c| &c[..]).collect();
        for (k, p) in rhs.iter().enumerate() {
            let used: Vec<&[f64]> = inputs[..p.vars().len()].to_vec();
            p.eval_batch(&used, &mut out);
            dy[k] = eval::as_real(out[0]);
        }
    }
}

/// 常微分方程式の行が、状態が 2 つで横・縦の座標のものなら、状態の順が（縦, 横）か（吸引域・FTLE の画像を作れる行）
fn ode_plane(o: &equation::Ode, ctx: &Ctx, what: &str) -> Result<bool, String> {
    let mut which = format!("{what}は、状態が 2 つで、どちらも横・縦の座標の常微分方程式（x' = …, y' = …）で描けます");
    if o.rhs.len() == 3 && o.one.is_none() {
        which.push_str("（状態が 3 つで、どれも表示中の座標の式は、2D の切り口で断面を描きます）");
    }
    if o.rhs.len() != 2 || o.one.is_some() {
        return Err(which);
    }
    let ax = |c: usize| ctx.space.axes.iter().position(|&a| a == c);
    let (Some(a), Some(b)) = (o.coords[0], o.coords[1]) else { return Err(which) };
    match (ax(a), ax(b)) {
        (Some(0), Some(1)) => Ok(false),
        (Some(1), Some(0)) => Ok(true),
        _ => Err(which),
    }
}

/// 常微分方程式の行が、状態が 3 つで、どれも表示中の 3 つの座標（横・奥・縦）のものなら、状態の成分 k を置く画面の軸
/// （3 次元の流れの絵の断面を作れる行。文書 10 の SL9）
fn ode_space(o: &equation::Ode, ctx: &Ctx) -> Option<[usize; 3]> {
    if o.rhs.len() != 3 || o.one.is_some() {
        return None;
    }
    let ax = |k: usize| o.coords.get(k).copied().flatten().and_then(|c| ctx.space.axes.iter().position(|&a| a == c));
    let order = [ax(0)?, ax(1)?, ax(2)?];
    let mut sorted = order;
    sorted.sort_unstable();
    (sorted == [0, 1, 2]).then_some(order)
}

/// 常微分方程式の行の初期時刻: 欄の値（空なら 0）。範囲によらない（#131）。
/// 初期時刻の欄が無かった前の保存データで欄が空なら、前の規則（範囲に 0 があれば 0、無ければ範囲の始まり）
fn ode_start_time(o: &equation::Ode, ctx: &Ctx) -> f64 {
    let (lo, hi) = match o.one {
        Some(_) => (ctx.dom.lo[0], ctx.dom.hi[0]),
        None => (ctx.range)("t"),
    };
    let (lo, hi) = (lo.min(hi), lo.max(hi));
    match o.t0 {
        Some(v) => v,
        // 範囲を書いた行で、範囲に 0 が無ければ、範囲の始まり（無ければ終わり）から
        None if o.span.is_some_and(|(a, b)| !(a <= 0.0 && 0.0 <= b)) => o.span.map_or(0.0, |(a, b)| if a.is_finite() { a } else { b }),
        None if o.legacy && !(lo <= 0.0 && 0.0 <= hi) => lo,
        None => 0.0,
    }
}

/// FTLE の画像の長いほうの画素の数の上限（画素ごとに T まで流すので、吸引域・LIC の 512 より小さくする）
const FTLE_SIDE: usize = 256;

// ---- 流れの絵（LIC・FTLE・吸引域）の画像。帯に分けて計算できる形（文書 4 の B8） ----
//
// どれも 計画（flow_plan）→ 画像の行の範囲ごとの答え（flow_rows）→ 仕上げ（flow_finish）の 3 つに分ける。
// ふつうの plot は 3 つを順に呼ぶ（行は全部）。画面は、計画を 1 つの Worker で作り、行を横の帯に切って空いている Worker に配り、
// 帯の答えをつないで仕上げを頼む（`web/src/lib/plotClient.ts`）。行の答えは画素の位置と計画だけで決まるので、
// 帯に分けても分けなくても、全部の画素で同じ画像になる（core/tests/flow_pictures.rs）

/// 流れの絵の画像を作る相手（式の右辺と、状態の順）
enum FlowTarget<'a> {
    /// LIC（B3）: ベクトル場の成分の式（変数は表示中の横・奥・縦）と、断面の場か（2D の切り口で、成分が 3 つか縦の座標を使う場。
    /// 縦の座標に切り口の位置を入れて読む。文書 10 の SL9。偽なら今までどおり縦 0）
    Lic(&'a [eval::Program], bool),
    /// FTLE（B4）: 右辺・状態の順が（縦, 横）か・初期時刻
    Ftle(&'a [eval::Program], bool, f64),
    /// 3 次元の FTLE の断面（SL9）: 右辺（3 つの状態）・状態の成分 k を置く画面の軸・初期時刻
    Ftle3(&'a [eval::Program], [usize; 3], f64),
    /// 吸引域（B5）: 常微分方程式の行・状態の順が（縦, 横）か・初期時刻
    Basin(&'a equation::Ode, bool, f64),
    /// 3 つの状態の吸引域の断面（SL9）: 常微分方程式の行・状態の成分 k を置く画面の軸・初期時刻
    Basin3(&'a equation::Ode, [usize; 3], f64),
}

impl FlowTarget<'_> {
    /// 断面の位置で絵が変わるか（3 次元の断面。SL9）
    fn sliced(&self) -> bool {
        matches!(self, FlowTarget::Lic(_, true) | FlowTarget::Ftle3(..) | FlowTarget::Basin3(..))
    }
}

/// 流れの絵の計画。帯に分けて計算するときは、数の配列（[`FlowPlan::encode`]）にして Worker の間で受け渡す
#[derive(Debug, Clone, PartialEq)]
enum FlowPlan {
    /// `pos`: 断面の場の縦の座標（断面の場でなければ 0。SL9）
    Lic { rect: [f64; 4], w: usize, h: usize, length: usize, pad: usize, pos: f64 },
    Ftle { rect: [f64; 4], w: usize, h: usize, t0: f64, time: f64, limit: f64, swap: bool, fwd: bool, bwd: bool },
    /// 3 次元の FTLE の断面（SL9）: 状態の成分 k は画面の軸 `order[k]`、断面の縦の座標 `pos`
    Ftle3 { rect: [f64; 4], w: usize, h: usize, t0: f64, time: f64, limit: f64, order: [usize; 3], fwd: bool, bwd: bool, pos: f64 },
    Basin(basin::BasinPlan),
    /// 3 つの状態の吸引域の断面（SL9。断面の縦の座標は計画の `pos`）と、右辺の指紋（[`system_print`]。前の計画の行き先を
    /// そのまま使えるか: 式・パラメータが同じか）
    Basin3(basin::BasinPlan<3>, f64),
}

/// 流れの絵の計画の数の配列の、断面の縦の座標の場所（画面は積み重ねの断面ごとに、ここだけを書き換えて頼む。SL9）
const FLOW_PLAN_POS: usize = 4;

impl FlowPlan {
    /// 画像の画素の数
    fn size(&self) -> (usize, usize) {
        match self {
            FlowPlan::Lic { w, h, .. } | FlowPlan::Ftle { w, h, .. } | FlowPlan::Ftle3 { w, h, .. } => (*w, *h),
            FlowPlan::Basin(p) => (p.w, p.h),
            FlowPlan::Basin3(p, _) => (p.w, p.h),
        }
    }

    /// 帯の答えの、1 画素の数の個数
    fn width(&self) -> usize {
        match self {
            FlowPlan::Lic { .. } | FlowPlan::Ftle { .. } | FlowPlan::Ftle3 { .. } => 2,
            FlowPlan::Basin(_) | FlowPlan::Basin3(..) => basin::PixelEnd::WIDTH,
        }
    }

    /// 断面の縦の座標（2 次元の絵は 0）
    fn pos(&self) -> f64 {
        match self {
            FlowPlan::Lic { pos, .. } | FlowPlan::Ftle3 { pos, .. } => *pos,
            FlowPlan::Ftle { .. } | FlowPlan::Basin(_) => 0.0,
            FlowPlan::Basin3(p, _) => p.pos,
        }
    }

    /// [種類（1 LIC・2 FTLE・3 吸引域）, 横の画素の数, 縦の画素の数, 1 画素の答えの数の個数, 断面の縦の座標, 状態の数（2・3）, …]
    /// （画面は最初の 4 つを読み、積み重ね（SL9）では 5 つ目を書き換える）
    fn encode(&self) -> Vec<f64> {
        let (w, h) = self.size();
        let kind = match self {
            FlowPlan::Lic { .. } => 1.0,
            FlowPlan::Ftle { .. } | FlowPlan::Ftle3 { .. } => 2.0,
            FlowPlan::Basin(_) | FlowPlan::Basin3(..) => 3.0,
        };
        let dims = if matches!(self, FlowPlan::Ftle3 { .. } | FlowPlan::Basin3(..)) { 3.0 } else { 2.0 };
        let mut v = vec![kind, w as f64, h as f64, self.width() as f64, self.pos(), dims];
        match self {
            FlowPlan::Lic { rect, length, pad, .. } => {
                v.extend(rect);
                v.extend([*length as f64, *pad as f64]);
            }
            FlowPlan::Ftle { rect, t0, time, limit, swap, fwd, bwd, .. } => {
                v.extend(rect);
                v.extend([*t0, *time, *limit, *swap as u8 as f64, *fwd as u8 as f64, *bwd as u8 as f64]);
            }
            FlowPlan::Ftle3 { rect, t0, time, limit, order, fwd, bwd, .. } => {
                v.extend(rect);
                v.extend([*t0, *time, *limit]);
                v.extend(order.map(|a| a as f64));
                v.extend([*fwd as u8 as f64, *bwd as u8 as f64]);
            }
            FlowPlan::Basin(p) => v.extend(p.encode()),
            FlowPlan::Basin3(p, print) => {
                v.push(*print);
                v.extend(p.encode());
            }
        }
        v
    }

    fn decode(v: &[f64]) -> Option<FlowPlan> {
        let count = |x: f64| (x >= 0.0 && x.fract() == 0.0 && x < 1e9).then_some(x as usize);
        let head = v.get(..6)?;
        let (w, h) = (count(head[1])?, count(head[2])?);
        let (pos, dims) = (head[FLOW_PLAN_POS], count(head[5])?);
        if !pos.is_finite() {
            return None;
        }
        let rest = &v[6..];
        let rect = |r: &[f64]| -> Option<[f64; 4]> { Some([*r.first()?, *r.get(1)?, *r.get(2)?, *r.get(3)?]) };
        let axis = |x: f64| count(x).filter(|&a| a < 3);
        let plan = match (head[0], dims) {
            (k, 2) if k == 1.0 && rest.len() == 6 => FlowPlan::Lic { rect: rect(rest)?, w, h, length: count(rest[4])?, pad: count(rest[5])?, pos },
            (k, 2) if k == 2.0 && rest.len() == 10 => FlowPlan::Ftle {
                rect: rect(rest)?,
                w,
                h,
                t0: rest[4],
                time: rest[5],
                limit: rest[6],
                swap: rest[7] != 0.0,
                fwd: rest[8] != 0.0,
                bwd: rest[9] != 0.0,
            },
            (k, 3) if k == 2.0 && rest.len() == 12 => FlowPlan::Ftle3 {
                rect: rect(rest)?,
                w,
                h,
                t0: rest[4],
                time: rest[5],
                limit: rest[6],
                order: [axis(rest[7])?, axis(rest[8])?, axis(rest[9])?],
                fwd: rest[10] != 0.0,
                bwd: rest[11] != 0.0,
                pos,
            },
            (k, 2) if k == 3.0 => FlowPlan::Basin(basin::BasinPlan::decode(rest)?),
            (k, 3) if k == 3.0 && !rest.is_empty() => {
                let mut p = basin::BasinPlan::<3>::decode_dims(&rest[1..])?;
                p.pos = pos;
                FlowPlan::Basin3(p, rest[0])
            }
            _ => return None,
        };
        (plan.size() == (w, h) && w > 0 && h > 0 && count(head[3]) == Some(plan.width())).then_some(plan)
    }
}

/// 流れの絵を作る相手を、式と設定から決める。作らない式なら None、作れない（説明に出す）なら Err
fn flow_target<'a>(plot: &'a equation::Plot, ctx: &Ctx, style: &raster::FlowStyle) -> Option<Result<FlowTarget<'a>, String>> {
    let flat = ctx.flat;
    // 3 次元の場・3 つの状態の式は、2D の切り口でだけ断面にする（投影・成分が 2 つで縦の座標を使わない場は、今までどおり縦 0 の平面。SL9）
    let slice = ctx.flat_slice;
    match (style.kind, plot) {
        (1, equation::Plot::Field { progs, rot, vertical, .. }) => Some(if !flat || rot.is_some() {
            Err("LIC は 2D 表示で、回転・座標系を使わない場だけ描きます".into())
        } else {
            Ok(FlowTarget::Lic(progs, slice && *vertical))
        }),
        (3, equation::Plot::Ode(o)) => Some(if !flat {
            Err("吸引域は 2D 表示で描きます".into())
        } else if let Some(order) = ode_space(o, ctx).filter(|_| slice) {
            Ok(FlowTarget::Basin3(o, order, ode_start_time(o, ctx)))
        } else {
            ode_plane(o, ctx, "吸引域").map(|swap| FlowTarget::Basin(o, swap, ode_start_time(o, ctx)))
        }),
        // FTLE: ベクトル場（回転していないもの）と、状態が 2 つの常微分方程式の行（2D の切り口では、3 次元の場・3 つの状態の式の断面も）
        (2, _) => {
            let found = match plot {
                equation::Plot::Field { progs, rot: None, vertical: true, .. } if slice => Some(Ok(FlowTarget::Ftle3(&progs[..], [0, 1, 2], 0.0))),
                equation::Plot::Field { flat: f, .. } if !f.is_empty() => Some(Ok(FlowTarget::Ftle(&f[..], false, 0.0))),
                equation::Plot::Field { .. } => Some(Err("回転した場では、FTLE は描きません".to_string())),
                equation::Plot::Ode(o) => Some(match ode_space(o, ctx).filter(|_| slice) {
                    Some(order) => Ok(FlowTarget::Ftle3(&o.rhs[..], order, ode_start_time(o, ctx))),
                    None => ode_plane(o, ctx, "FTLE").map(|swap| FlowTarget::Ftle(&o.rhs[..], swap, ode_start_time(o, ctx))),
                }),
                _ => None,
            };
            match found {
                Some(_) if !flat => Some(Err("FTLE は 2D 表示で描きます".into())),
                f => f,
            }
        }
        _ => None,
    }
}

/// 流れの絵の計画。画素の数は画面の大きさから（[`raster::raster_size`]。動かしている間 `coarse` は粗く）。
/// 吸引域は行き先を決める（自動なら 1 段目）。動かしている間で前の計画 `prev` があれば、行き先を使い回す（B8 の 3）
#[allow(clippy::too_many_arguments)]
fn flow_plan(target: &FlowTarget, ctx: &Ctx, style: &raster::FlowStyle, ftle_opt: &FtleStyle, consts: &eval::Params, coarse: bool, prev: &[f64]) -> Result<FlowPlan, String> {
    let dom = ctx.dom;
    let rect = [dom.lo[0], dom.hi[0], dom.lo[1], dom.hi[1]];
    let (w, h) = raster::raster_size(rect, style.px, coarse);
    // 止める箱は、設定の箱と表示範囲を合わせた箱の 8 倍（文書 10 の VW3）
    let limit = 8.0 * ctx.stop_reach.max(1.0);
    // 断面の縦の座標（3 次元の断面だけ。2D の絵は 0。SL9）
    let pos = if target.sliced() { ctx.flat_pos() } else { 0.0 };
    // FTLE の画素の数（画素ごとに T まで流すので、長いほうを FTLE_SIDE まで）
    let ftle_size = || {
        let (mut w, mut h) = (w, h);
        let side = if coarse { FTLE_SIDE / 2 } else { FTLE_SIDE };
        let long = w.max(h);
        if long > side {
            w = (w * side / long).max(1);
            h = (h * side / long).max(1);
        }
        (w, h)
    };
    let ftle_time = if style.time.is_finite() && style.time > 0.0 { style.time } else { 10.0 };
    let basin_time = if style.time.is_finite() && style.time > 0.0 { style.time } else { 50.0 };
    // 吸引域の止める箱: 設定の箱を渡されたら、塗る所（設定の箱を画面の横・縦（奥）に HOME_REACH 倍にした所）と設定の箱を合わせた箱の 8 倍
    // （画面によらない。VW3 の決まりの「表示範囲」を、塗る所で切ったもの。画面に従うと、同じ点が拡大・移動で黒になったりならなかったりする）
    let basin_limit = if ctx.home_set {
        let b = ctx.home;
        let far = (0..2)
            .map(|a| {
                let (c, r) = (0.5 * (b.lo[a] + b.hi[a]), 0.5 * basin::HOME_REACH * (b.hi[a] - b.lo[a]));
                (c - r).abs().max((c + r).abs())
            })
            .fold(0.0, f64::max);
        let all = (0..3).map(|a| b.lo[a].abs().max(b.hi[a].abs())).fold(far, f64::max);
        8.0 * all.max(1.0)
    } else {
        limit
    };
    Ok(match *target {
        FlowTarget::Lic(..) => {
            let length = if style.length.is_finite() && style.length > 0.0 { (style.length.round() as usize).clamp(5, 60) } else { 20 };
            FlowPlan::Lic { rect, w, h, length, pad: lic::pad_for(length), pos }
        }
        FlowTarget::Ftle(_, swap, t0) => {
            let (w, h) = ftle_size();
            FlowPlan::Ftle { rect, w, h, t0, time: ftle_time, limit, swap, fwd: ftle_opt.dir & 1 != 0, bwd: ftle_opt.dir & 2 != 0 }
        }
        FlowTarget::Ftle3(_, order, t0) => {
            let (w, h) = ftle_size();
            FlowPlan::Ftle3 { rect, w, h, t0, time: ftle_time, limit, order, fwd: ftle_opt.dir & 1 != 0, bwd: ftle_opt.dir & 2 != 0, pos }
        }
        FlowTarget::Basin3(o, order, t0) => {
            let targets = if style.targets.trim().is_empty() { None } else { Some(point_list_n::<3>(&style.targets, consts, "吸引域の収束先")?) };
            let opt = basin::BasinOptions { t0, time: basin_time, limit: basin_limit, swap: false, targets };
            let sys = flowmap::FlowSystem { rhs: &o.rhs, dims: 3 };
            let home = ctx.home;
            let home = [home.lo[0], home.hi[0], home.lo[1], home.hi[1], home.lo[2], home.hi[2]];
            // 行き先は設定の箱だけで決まる（画面・断面の位置によらない）。前の計画と式・パラメータが同じ（右辺の値の指紋が同じ）なら
            // そのまま、動かしている間なら平衡点を直して使い回す
            let print = system_print(&sys, &home, t0, basin_time);
            let reused = match FlowPlan::decode(prev) {
                Some(FlowPlan::Basin3(p, was)) if was == print || coarse => basin::basin_plan_3d_reuse(&sys, &p, home, order, rect, w, h, pos, &opt, was == print),
                _ => None,
            };
            FlowPlan::Basin3(reused.unwrap_or_else(|| basin::basin_plan_3d(&sys, home, order, rect, w, h, pos, &opt)), print)
        }
        FlowTarget::Basin(o, swap, t0) => {
            let targets = if style.targets.trim().is_empty() { None } else { Some(basin_targets(&style.targets, consts)?) };
            let opt = basin::BasinOptions { t0, time: basin_time, limit: basin_limit, swap, targets };
            let sys = flowmap::FlowSystem { rhs: &o.rhs, dims: 2 };
            // 設定の箱を渡されたら（2D 表示の画面）、行き先・番号・まとめる距離は設定の箱で決め、設定の箱の 4 倍より外は塗らない
            // （画面の拡大・移動で答えが変わらない。文書 10 の VW5 の後の直し）。渡されなければ表示範囲で（今までどおり）
            let home = ctx.home;
            let home = ctx.home_set.then_some([home.lo[0], home.hi[0], home.lo[1], home.hi[1]]);
            let reused = match (FlowPlan::decode(prev), home) {
                (Some(FlowPlan::Basin(p)), Some(b)) if coarse => basin::basin_plan_home_reuse(&sys, &p, b, rect, w, h, &opt),
                (Some(FlowPlan::Basin(p)), None) if coarse => basin::basin_plan_reuse(&sys, &p, rect, w, h, &opt),
                _ => None,
            };
            FlowPlan::Basin(reused.unwrap_or_else(|| match home {
                Some(b) => basin::basin_plan_home(&sys, b, rect, w, h, &opt),
                None => basin::basin_plan(&sys, rect, w, h, &opt),
            }))
        }
    })
}

/// 計画 `plan` の、画像の行 `rows` の答え（画素ごとに [`FlowPlan::width`] 個の数。行ごと、下の行から）
fn flow_rows(target: &FlowTarget, plan: &FlowPlan, rows: std::ops::Range<usize>) -> Result<Vec<f64>, String> {
    match (target, plan) {
        (FlowTarget::Lic(progs, _), FlowPlan::Lic { rect, w, h, length, pad, pos }) => {
            // 縦の成分は捨てる（2D の矢印と同じ）。縦の座標は 0（3 次元の場の断面は、断面の位置 c。SL9）。チャンネル 2 は画素の中心の |F|（角の 4 点の平均の大きさ）
            let grid = lic::sample_field_rows(&progs[..2], *rect, *w, *h, *pos, *pad, rows);
            let img = lic::lic(&grid, *length);
            let band = grid.image_rows();
            Ok(img.iter().enumerate().flat_map(|(k, &v)| [v as f64, grid.magnitude(k % w, band.start + k / w) as f64]).collect())
        }
        (FlowTarget::Ftle(rhs, ..), FlowPlan::Ftle { rect, w, h, t0, time, limit, swap, fwd, bwd }) => {
            let sys = flowmap::FlowSystem { rhs, dims: 2 };
            let n = w * (rows.end.min(*h) - rows.start.min(*h).min(rows.end.min(*h)));
            // 求めない向きは NaN
            let dir = |on: bool, t: f64| if on { ftle::ftle_rows(&sys, *rect, *w, *h, rows.clone(), *t0, t, *limit, *swap) } else { vec![f32::NAN; n] };
            let (f, b) = (dir(*fwd, *time), dir(*bwd, -*time));
            Ok(f.iter().zip(&b).flat_map(|(a, b)| [*a as f64, *b as f64]).collect())
        }
        (FlowTarget::Ftle3(rhs, ..), FlowPlan::Ftle3 { rect, w, h, t0, time, limit, order, fwd, bwd, pos }) => {
            let sys = flowmap::FlowSystem { rhs, dims: 3 };
            let n = w * (rows.end.min(*h) - rows.start.min(*h).min(rows.end.min(*h)));
            let dir = |on: bool, t: f64| if on { ftle::ftle_rows_3d(&sys, *rect, *w, *h, rows.clone(), *pos, *t0, t, *limit, *order) } else { vec![f32::NAN; n] };
            let (f, b) = (dir(*fwd, *time), dir(*bwd, -*time));
            Ok(f.iter().zip(&b).flat_map(|(a, b)| [*a as f64, *b as f64]).collect())
        }
        (FlowTarget::Basin(o, ..), FlowPlan::Basin(p)) => {
            let ends = basin::basin_rows(&flowmap::FlowSystem { rhs: &o.rhs, dims: 2 }, p, rows);
            let mut out = Vec::with_capacity(ends.len() * basin::PixelEnd::WIDTH);
            for e in &ends {
                e.encode(&mut out);
            }
            Ok(out)
        }
        (FlowTarget::Basin3(o, ..), FlowPlan::Basin3(p, _)) => {
            let ends = basin::basin_rows(&flowmap::FlowSystem { rhs: &o.rhs, dims: 3 }, p, rows);
            let mut out = Vec::with_capacity(ends.len() * basin::PixelEnd::WIDTH);
            for e in &ends {
                e.encode(&mut out);
            }
            Ok(out)
        }
        _ => Err("内部エラー: 流れの絵の計画が式と合いません".into()),
    }
}

/// 整数を 3 桁ごとにコンマで区切った文字（4050 → "4,050"）
fn grouped(n: usize) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (k, ch) in s.chars().enumerate() {
        if k > 0 && (s.len() - k) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

/// 全部の行の答え `parts`（帯の答えを、行の順につないだもの）から、画像・説明の文（「LIC（筋の長さ 20）」など）・吸引域の収束先の印を作る
fn flow_finish(target: &FlowTarget, plan: &FlowPlan, parts: &[f64], ftle_opt: &FtleStyle, consts: &eval::Params, coarse: bool) -> Result<(raster::Raster, String, Vec<f32>), String> {
    let (w, h) = plan.size();
    if parts.len() != w * h * plan.width() {
        return Err("内部エラー: 流れの絵の答えの数が合いません".into());
    }
    match (target, plan) {
        (FlowTarget::Lic(_, sliced), FlowPlan::Lic { rect, length, .. }) => {
            let mut r = raster::Raster::new(raster::RasterKind::Streak, *rect, w, h, 2);
            for (d, &v) in r.data.iter_mut().zip(parts) {
                *d = v as f32;
            }
            Ok((r, if *sliced { format!("LIC（3 次元の場の断面。筋の長さ {length}）") } else { format!("LIC（筋の長さ {length}）") }, Vec::new()))
        }
        (FlowTarget::Ftle3(..), FlowPlan::Ftle3 { rect, time, fwd, bwd, .. }) => {
            let (r, maxes) = ftle_raster(*rect, w, h, parts, *fwd, *bwd);
            let mut text = format!("FTLE（3 次元の断面。近似。格子の幅で差分。T = {}・{}", crate::critical::num_text(*time), maxes.join("・"));
            if ftle_opt.blobs {
                text.push_str("。点は断面では流しません");
            }
            text.push('）');
            Ok((r, text, Vec::new()))
        }
        (FlowTarget::Ftle(rhs, ..), FlowPlan::Ftle { rect, t0, time, limit, swap, fwd, bwd, .. }) => {
            let (rect, time, fwd) = (*rect, *time, *fwd);
            let (mut r, maxes) = ftle_raster(rect, w, h, parts, fwd, *bwd);
            let mut text = format!("FTLE（近似。格子の幅で差分。T = {}・{}", crate::critical::num_text(time), maxes.join("・"));
            if ftle_opt.blobs && ftle_opt.sheet > 0 {
                // 「一面に」（B9）: 表示範囲に格子に並べた点を、初めの位置の市松の組と一緒に、かたまりと同じ向き・時間・箱で流す
                let (points, nx, ny) = ftle::sheet_points(rect, ftle_opt.sheet as usize);
                let class = ftle::sheet_classes(nx, ny);
                // 動かしている間は、行・列とも 1 つおき（点は 1/4。市松の組は全部の格子のまま取るので、マスの大きさは変わらない）
                let (points, class): (Vec<[f64; 2]>, Vec<u8>) = if coarse {
                    points.iter().zip(&class).enumerate().filter(|(k, _)| (k % nx) % 2 == 0 && (k / nx) % 2 == 0).map(|(_, (p, c))| (*p, *c)).unzip()
                } else {
                    (points, class)
                };
                let sys = flowmap::FlowSystem { rhs, dims: 2 };
                r.blobs = ftle::flow_frames(&sys, &points, *t0, if fwd { time } else { -time }, *limit, *swap);
                r.blob_class = class;
                // 文の長さは「かたまり 2 つ（自動）」の文とほぼ同じにする（⚙ を開いたまま置き方を切り替えたとき、上の説明の行が増えて ⚙ の欄がずれないように）
                text.push_str(&format!("。点 {} 個を一面に並べ、初めの位置で白と橙の市松に塗って{}へ流す", grouped(points.len()), if fwd { "前" } else { "過去" }));
            } else if ftle_opt.blobs {
                let (centers, auto) = if ftle_opt.centers.trim().is_empty() {
                    let c = if fwd { 0 } else { 1 };
                    let v: Vec<f32> = (0..w * h).map(|k| r.data[2 * k + c]).collect();
                    (ftle::auto_centers(&v, rect, w, h), true)
                } else {
                    (point_list(&ftle_opt.centers, consts, "円板の中心")?, false)
                };
                if !centers.is_empty() {
                    let radius = 0.025 * (rect[1] - rect[0]).hypot(rect[3] - rect[2]);
                    let points: Vec<[f64; 2]> = centers.iter().flat_map(|&c| ftle::blob_points(c, radius)).collect();
                    let sys = flowmap::FlowSystem { rhs, dims: 2 };
                    r.blobs = ftle::flow_blobs(&sys, &points, *t0, if fwd { time } else { -time }, *limit, *swap);
                    text.push_str(&format!(
                        "。円板状の点の集まり {} つ{}を{}へ流す",
                        centers.len(),
                        if auto { "（自動: 値が最大の点と最小の点）" } else { "" },
                        if fwd { "前" } else { "過去" }
                    ));
                }
            }
            text.push('）');
            Ok((r, text, Vec::new()))
        }
        (FlowTarget::Basin(o, swap, _), FlowPlan::Basin(p)) => {
            let swap = *swap;
            let ends = parts.chunks_exact(basin::PixelEnd::WIDTH).map(basin::PixelEnd::decode).collect::<Option<Vec<_>>>().ok_or("内部エラー: 吸引域の答えが読めません")?;
            // 設定の箱で決めた計画は、計画に無い行き先を式で確かめる（T までに着かない点を偽の行き先にしない。VW5 の後の直し）
            let res = basin::basin_finish_checked(Some(&flowmap::FlowSystem { rhs: &o.rhs, dims: 2 }), p, &ends);
            // 行き先の印（画像で色を付けた平衡点。位置で決めた色の 9 つ目からも。文書 10 の (7)）。名前で 0 とみなす大きさは ε₂ と同じ対角線から
            // （設定の箱。渡されなければ表示範囲）
            let tiny = 1e-3 * p.diag;
            let mut marks = Vec::new();
            for (d, _) in res.dests.iter().zip(&res.class_of).filter(|(d, &c)| d.equilibrium && c >= 0.0) {
                let (x, y) = if swap { (d.center[1], d.center[0]) } else { (d.center[0], d.center[1]) };
                marks.extend(origin::xy32(x, y));
            }
            let eq: Vec<String> = res.dests.iter().take(basin::MAX_CLASSES).filter(|d| d.equilibrium).map(|d| basin::point_text(d.center, swap, tiny)).collect();
            let cycles = res.dests.iter().take(basin::MAX_CLASSES).filter(|d| !d.equilibrium).count();
            let text = basin_text(&eq, cycles, res.dests.len(), res.cycled, res.other, p.opt.targets.is_some(), res.escaped, res.truncated, (res.outside, p.reach), res.late, p.opt.time, "");
            Ok((res.raster, text, marks))
        }
        (FlowTarget::Basin3(o, ..), FlowPlan::Basin3(p, _)) => {
            let ends = parts.chunks_exact(basin::PixelEnd::WIDTH).map(basin::PixelEnd::decode).collect::<Option<Vec<_>>>().ok_or("内部エラー: 吸引域の答えが読めません")?;
            let mut res = basin::basin_finish(p, &ends);
            // 名前は座標の順（x, y, z）。行き先の印は、断面の平面へ真っすぐ落とした所（画面の横・奥）
            let mut show: Vec<usize> = (0..3).collect();
            show.sort_by_key(|&k| o.coords[k]);
            let tiny = 1e-3 * p.diag;
            let mut marks = Vec::new();
            for d in res.dests.iter().take(basin::MAX_CLASSES).filter(|d| d.equilibrium) {
                let mut s = [0.0; 3];
                for k in 0..3 {
                    s[p.order[k]] = d.center[k];
                }
                marks.extend(origin::xy32(s[0], s[1]));
            }
            let name = |d: &basin::Destination<3>| if d.equilibrium { format!("{} の近く", basin::point_text_in(&d.center, &show, tiny)) } else { "周期的な動き".to_string() };
            res.raster.labels = res.dests.iter().take(basin::MAX_CLASSES).map(name).collect();
            let eq: Vec<String> = res.dests.iter().take(basin::MAX_CLASSES).filter(|d| d.equilibrium).map(|d| basin::point_text_in(&d.center, &show, tiny)).collect();
            let cycles = res.dests.iter().take(basin::MAX_CLASSES).filter(|d| !d.equilibrium).count();
            let text = basin_text(&eq, cycles, res.dests.len(), res.cycled, res.other, p.opt.targets.is_some(), res.escaped, res.truncated, (res.outside, p.reach), res.late, p.opt.time, "3 次元の断面。");
            Ok((res.raster, text, marks))
        }
        _ => Err("内部エラー: 流れの絵の計画が式と合いません".into()),
    }
}

/// FTLE の答え（1 画素 2 つ: 前向き・後ろ向き）の画像と、求めた向きの最大の文（「前向き 最大 0.52」）
fn ftle_raster(rect: [f64; 4], w: usize, h: usize, parts: &[f64], fwd: bool, bwd: bool) -> (raster::Raster, Vec<String>) {
    let mut r = raster::Raster::new(raster::RasterKind::Value, rect, w, h, 2);
    for (d, &v) in r.data.iter_mut().zip(parts) {
        *d = v as f32;
    }
    let mut maxes = Vec::new();
    for (c, on) in [(0, fwd), (1, bwd)] {
        if !on {
            continue;
        }
        let mx = (0..w * h).map(|k| r.data[2 * k + c]).filter(|x| x.is_finite()).fold(f32::NEG_INFINITY, f32::max);
        maxes.push(format!("{}{}", if c == 0 { "前向き" } else { "後ろ向き" }, if mx.is_finite() { format!(" 最大 {}", sig3(mx as f64)) } else { String::new() }));
    }
    (r, maxes)
}

/// 吸引域の説明の文（「吸引域（2 つの収束先: (1, 0)・(−1, 0) の近く。T = 50）」）。`eq` は平衡点の名前、`cycles` は周期的な動きの数、
/// `count` は行き先の数（8 色を超えた分は、`cycled` 個は位置で決めた色（文書 10 の (7)）、残りは薄い灰）、`outside` は（設定の箱の
/// 倍率（[`basin::BasinPlan::reach`]）より外で塗らなかった画素の数, 倍率）、`late` は T までに着かない画素の数
/// （[`basin::BasinResult::late`]）、`head` は括弧の初めに足す文（3 次元の断面）
#[allow(clippy::too_many_arguments)]
fn basin_text(eq: &[String], cycles: usize, count: usize, cycled: usize, other: usize, targets: bool, escaped: usize, truncated: usize, outside: (usize, f64), late: usize, time: f64, head: &str) -> String {
    let mut parts = Vec::new();
    if !eq.is_empty() {
        parts.push(format!("{} の近く", eq.join("・")));
    }
    if cycles > 0 {
        parts.push(if cycles == 1 { "周期的な動き".to_string() } else { format!("周期的な動き {cycles} つ") });
    }
    let shown = count.min(basin::MAX_CLASSES);
    let mut text = if shown == 0 { format!("吸引域（{head}収束先なし") } else { format!("吸引域（{head}{shown} つの収束先: {}", parts.join("・")) };
    if count > basin::MAX_CLASSES {
        let gray = count - basin::MAX_CLASSES - cycled;
        text.push_str(&match (cycled, gray) {
            (0, g) => format!("・ほか {g} つは薄い灰"),
            (c, 0) => format!("・ほか {c} つ（色は 8 色のくり返し）"),
            (c, g) => format!("・ほか {} つ（{c} つは 8 色のくり返し、{g} つは薄い灰）", c + g),
        });
    }
    if other > 0 && targets {
        text.push_str(&format!("・どこにも着かない {} 画素（薄い灰）", fourier::grouped(other)));
    }
    if escaped > 0 {
        text.push_str(&format!("・無限へ {} 画素（黒）", fourier::grouped(escaped)));
    }
    if truncated > 0 {
        text.push_str(&format!("・打ち切り {} 画素（灰）", fourier::grouped(truncated)));
    }
    if late > 0 {
        text.push_str(&format!("・T までに着かない {} 画素（薄い灰）", fourier::grouped(late)));
    }
    if outside.0 > 0 {
        text.push_str(&format!("・設定の表示範囲の {} 倍より外は塗りません", crate::critical::num_text(outside.1)));
    }
    text.push_str(&format!("。T = {}）", crate::critical::num_text(time)));
    text
}

/// 流れの絵を、plot の段階（[`RasterMode`]）に合わせて作る。画像を仕上げたら Some（画像・説明の文・行き先の印）。
/// 計画・帯の行の段階は、数の配列を [`take_raster_out`] に置いて None
#[allow(clippy::too_many_arguments)]
fn flow_picture(
    target: &FlowTarget,
    ctx: &Ctx,
    style: &raster::FlowStyle,
    ftle_opt: &FtleStyle,
    consts: &eval::Params,
    coarse: bool,
    mode: RasterMode,
) -> Result<Option<(raster::Raster, String, Vec<f32>)>, String> {
    let given = |plan: &[f64]| FlowPlan::decode(plan).ok_or_else(|| "内部エラー: 流れの絵の計画が読めません".to_string());
    match mode {
        RasterMode::Normal => {
            let plan = flow_plan(target, ctx, style, ftle_opt, consts, coarse, &[])?;
            let parts = flow_rows(target, &plan, 0..plan.size().1)?;
            flow_finish(target, &plan, &parts, ftle_opt, consts, coarse).map(|f| Some(mark_slice(target, &plan, f)))
        }
        RasterMode::Plan { prev } => {
            let plan = flow_plan(target, ctx, style, ftle_opt, consts, coarse, &prev)?;
            RASTER_OUT.with(|o| *o.borrow_mut() = plan.encode());
            Ok(None)
        }
        RasterMode::Rows { from, to, plan } => {
            let part = flow_rows(target, &given(&plan)?, from..to)?;
            RASTER_OUT.with(|o| *o.borrow_mut() = part);
            Ok(None)
        }
        RasterMode::Given { plan, parts } => {
            let plan = given(&plan)?;
            flow_finish(target, &plan, &parts, ftle_opt, consts, coarse).map(|f| Some(mark_slice(target, &plan, f)))
        }
        RasterMode::Slice { plan } => {
            let plan = given(&plan)?;
            let parts = flow_rows(target, &plan, 0..plan.size().1)?;
            // 積み重ねの 1 枚は画素の値だけ（かたまりは流さない）
            let quiet = FtleStyle { blobs: false, ..ftle_opt.clone() };
            let (r, _, _) = flow_finish(target, &plan, &parts, &quiet, consts, coarse)?;
            RASTER_OUT.with(|o| *o.borrow_mut() = r.data.iter().map(|&v| v as f64).collect());
            Ok(None)
        }
    }
}

/// 3 次元の断面の画像に、断面の縦の座標を付ける（[`raster::Raster::slice`]）
fn mark_slice(target: &FlowTarget, plan: &FlowPlan, mut f: (raster::Raster, String, Vec<f32>)) -> (raster::Raster, String, Vec<f32>) {
    if target.sliced() {
        f.0.slice = Some(plan.pos());
    }
    f
}

/// 流れの式の右辺の指紋（SL9）: 設定の箱 `home` の中の決まった 16 点・時刻での右辺の値と、箱・時刻のビットを混ぜたもの
/// （52 ビットの整数。式・パラメータ・箱が変われば、まず変わる）。前の計画の行き先をそのまま使えるかを決める
fn system_print(sys: &flowmap::FlowSystem, home: &[f64; 6], t0: f64, time: f64) -> f64 {
    const N: usize = 16;
    let frac = |k: usize, a: usize| ((k * 7 + a * 13 + 1) as f64 * 0.618_033_988_749_894_9).fract();
    let mut cols: Vec<Vec<f64>> = (0..sys.dims).map(|a| (0..N).map(|k| home[2 * a] + frac(k, a) * (home[2 * a + 1] - home[2 * a])).collect()).collect();
    cols.push((0..N).map(|k| t0 + frac(k, 7) * time).collect());
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    let mut mix = |v: f64| {
        for b in v.to_bits().to_le_bytes() {
            hash = (hash ^ b as u64).wrapping_mul(0x0100_0000_01b3);
        }
    };
    home.iter().chain([t0, time].iter()).for_each(|&v| mix(v));
    let all: Vec<&[f64]> = cols.iter().map(|c| &c[..]).collect();
    for p in sys.rhs {
        let mut out = vec![0.0; N];
        p.eval_batch_real(&all[..p.vars().len().min(all.len())], &mut out);
        out.iter().for_each(|&v| mix(v));
    }
    (hash >> 12) as f64
}

/// 吸引域の収束先の点のリスト「(1, 0), (−1, 0)」（式の文字列）を、点にする
fn basin_targets(text: &str, consts: &eval::Params) -> Result<Vec<[f64; 2]>, String> {
    point_list(text, consts, "吸引域の収束先")
}

/// 3 つの成分の点のリスト「(1, 0, 0), (−1, 0, 0)」（式の文字列）を、点にする（3 つの状態の吸引域の収束先。SL9）
fn point_list_n<const D: usize>(text: &str, consts: &eval::Params, what: &str) -> Result<Vec<[f64; D]>, String> {
    let zeros = vec!["0"; D - 1].join(", ");
    let form = format!("{what}は (1, {zeros}), (−1, {zeros}) のように、成分が {D} つの点を並べて書いてください");
    let mut items = Vec::new();
    let (mut depth, mut start) = (0i32, None);
    for (i, ch) in text.char_indices() {
        match ch {
            '(' | '[' => {
                if depth == 0 {
                    start = Some(i + ch.len_utf8());
                }
                depth += 1;
            }
            ')' | ']' => {
                depth -= 1;
                if depth == 0 {
                    items.push(&text[start.take().ok_or(form.clone())?..i]);
                } else if depth < 0 {
                    return Err(form);
                }
            }
            ',' | ' ' if depth == 0 => {}
            _ if depth == 0 => return Err(form),
            _ => {}
        }
    }
    if depth != 0 || items.is_empty() {
        return Err(form);
    }
    items
        .iter()
        .map(|item| {
            // 中の一番外のコンマで分ける
            let mut d = 0i32;
            let mut pieces = Vec::new();
            let mut from = 0;
            for (i, c) in item.char_indices() {
                match c {
                    '(' | '[' | '{' => d += 1,
                    ')' | ']' | '}' => d -= 1,
                    ',' if d == 0 => {
                        pieces.push(&item[from..i]);
                        from = i + 1;
                    }
                    _ => {}
                }
            }
            pieces.push(&item[from..]);
            if pieces.len() != D {
                return Err(form.clone());
            }
            let mut p = [0.0; D];
            for (x, src) in p.iter_mut().zip(&pieces) {
                let prog = equation::compile_vars(src, &[], consts).map_err(|e| format!("{what}: {e}"))?;
                let mut out = [num_complex::Complex64::new(0.0, 0.0)];
                prog.eval_batch(&[], &mut out);
                let v = eval::as_real(out[0]);
                if !v.is_finite() {
                    return Err(format!("{what}が実数になりません"));
                }
                *x = v;
            }
            Ok(p)
        })
        .collect()
}

/// 点のリスト「(1, 0), (−1, 0)」（式の文字列）を、点にする。`what` は誤りの文の主語（「吸引域の収束先」・「かたまりの中心」）
fn point_list(text: &str, consts: &eval::Params, what: &str) -> Result<Vec<[f64; 2]>, String> {
    let form = format!("{what}は (1, 0), (−1, 0) のように点を並べて書いてください");
    let form = form.as_str();
    // 一番外の括弧ごとに分ける
    let mut items = Vec::new();
    let (mut depth, mut start) = (0i32, None);
    for (i, ch) in text.char_indices() {
        match ch {
            '(' | '[' => {
                if depth == 0 {
                    start = Some(i + ch.len_utf8());
                }
                depth += 1;
            }
            ')' | ']' => {
                depth -= 1;
                if depth == 0 {
                    items.push(&text[start.take().ok_or(form)?..i]);
                } else if depth < 0 {
                    return Err(form.into());
                }
            }
            ',' | ' ' if depth == 0 => {}
            _ if depth == 0 => return Err(form.into()),
            _ => {}
        }
    }
    if depth != 0 || items.is_empty() {
        return Err(form.into());
    }
    let value = |src: &str| -> Result<f64, String> {
        let p = equation::compile_vars(src, &[], consts).map_err(|e| format!("{what}: {e}"))?;
        let mut out = [num_complex::Complex64::new(0.0, 0.0)];
        p.eval_batch(&[], &mut out);
        let v = eval::as_real(out[0]);
        if v.is_finite() { Ok(v) } else { Err(format!("{what}が実数になりません")) }
    };
    items
        .iter()
        .map(|item| {
            // 中の一番外のコンマで 2 つに分ける
            let mut d = 0i32;
            let cut = item.char_indices().find(|&(_, c)| {
                match c {
                    '(' | '[' | '{' => d += 1,
                    ')' | ']' | '}' => d -= 1,
                    _ => {}
                }
                c == ',' && d == 0
            });
            let (i, _) = cut.ok_or(form)?;
            let (a, b) = (&item[..i], &item[i + 1..]);
            if b.contains(',') && !b.contains('(') {
                return Err(form.to_string());
            }
            Ok([value(a)?, value(b)?])
        })
        .collect()
}

/// 常微分方程式の解曲線（計画 M9）。初期値の組ごとに、初期時刻から前と後ろへ解いて、点の列（n 次元の曲線）にする。
/// 1 本の 1 階なら、傾きの場（同じ長さの短い線分）も足す
fn ode_built(o: &equation::Ode, ctx: &Ctx) -> Built {
    const TOTAL_STEPS: usize = 1_000_000;
    let space = ctx.space;
    let dims = space.dims;
    let dom = ctx.dom;
    // 止める箱（この 8 倍を出たら止める）は、設定の箱と表示範囲を合わせた箱（文書 10 の VW3。2D で拡大しても解曲線が途中で切れない）
    let reach = ctx.stop_reach;
    // 独立変数の範囲と初期時刻。初期時刻は欄の値（空なら 0）で、範囲によらない（#131。範囲を動かしても同じ解の切り取り）。
    // 初期時刻の欄が無かった前の保存データで欄が空なら、前の規則（範囲に 0 があれば 0、無ければ範囲の始まり）
    let (lo, hi) = match o.one {
        Some(_) => (dom.lo[0], dom.hi[0]),
        None => (ctx.range)("t"),
    };
    let (lo, hi) = (lo.min(hi), lo.max(hi));
    let t0 = ode_start_time(o, ctx);
    // 行に書いた範囲（文書 33 の残りの組 2）。見えている所に無ければ、解曲線は無い
    let (lo, hi) = o.span.map_or((lo, hi), |(a, b)| (lo.max(a), hi.min(b)));
    let hidden = lo > hi;
    let var = match o.one {
        Some((x, _)) => crate::equation::coord_name(x),
        None => "t".to_string(),
    };
    expand::set_ode_solved(var.clone(), t0);
    let opt = ode::Options { limit: 8.0 * reach.max(1.0), chord: ctx.size / 400.0, max_arc: f64::INFINITY, arc_dims: o.rhs.len(), max_steps: ode::MAX_STEPS };
    let base: Vec<f64> = (0..dims).map(|k| space.slice.get(k).copied().unwrap_or(0.0)).collect();
    let mut points: Vec<f64> = Vec::new();
    let mut steps = 0;
    let mut truncated = false;
    // 初期時刻に右辺が定義されない初期値（y′ = 1/x の x = 0。#132）は、解き始められないので描かない
    let mut undefined = 0;
    // 範囲の外の初期時刻から解いて、範囲に届く前に止まった（発散・歩数の上限）解曲線の数と、止まった時刻
    let mut unreached = 0;
    let mut stopped = f64::NAN;
    // ポアンカレ断面（文書 4 の B6）だけを描くなら、解曲線は描かない
    let draw_curves = o.section.as_ref().is_none_or(|s| s.curves);
    // 厳密解（文書 8 の OD2・OD1）: 独立変数の名前と状態の数が同じで、描く成分（点の座標に入れる成分）の全部に式があるもの。
    // 式は解曲線ごとに初期値（初期時刻と状態の全部の成分）で突き合わせる
    let nstates = o.rhs.len();
    let drawn_states: Vec<(usize, usize)> = o.coords.iter().enumerate().filter_map(|(k, c)| c.map(|c| (k, c))).collect();
    let exact_list: Vec<OdeExact> = if o.section.is_none() && o.boundary.is_none() && !drawn_states.is_empty() {
        ODE_EXACT.with(|x| {
            x.borrow()
                .iter()
                .filter(|e| e.var == var && e.init.len() == nstates && drawn_states.iter().all(|(k, _)| o.vars.get(*k).is_some_and(|n| e.names.contains(n))))
                .cloned()
                .collect()
        })
    } else {
        Vec::new()
    };
    // 描く成分ごとの (状態の番号, 点の座標, 表示の軸, 式)
    let exact_progs = |e: &OdeExact| -> Option<Vec<(usize, usize, usize, eval::Program)>> {
        drawn_states
            .iter()
            .map(|&(k, c)| {
                let j = e.names.iter().position(|n| Some(n) == o.vars.get(k))?;
                let ex = crate::parser::parse_with(&e.engines[j], &expand::names()).ok()?;
                let ex = expand::expand(&ex, ctx.params).ok()?;
                let prog = eval::Program::compile_with(&ex, &[var.as_str()], ctx.params).ok()?;
                let iu = space.axes.iter().position(|&a| a == c)?;
                Some((k, c, iu, prog))
            })
            .collect()
    };
    let close = |a: f64, b: f64| (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1.0);
    // 厳密解で描いた解曲線の数
    let mut exact_drawn = 0usize;
    // 右辺の分母が 0 になって、解の終わる時刻
    let mut edges: Vec<f64> = Vec::new();
    for init in o.inits.iter().filter(|_| draw_curves && !hidden) {
        if steps >= TOTAL_STEPS {
            truncated = true;
            break;
        }
        let mut f = ode_rhs(&o.rhs);
        let mut d0 = vec![0.0; init.len()];
        f(t0, init, &mut d0);
        if init.iter().chain(&d0).any(|v| !v.is_finite()) {
            undefined += 1;
            continue;
        }
        let left = TOTAL_STEPS - steps;
        let mut solve_to = |t1: f64| {
            if (t1 - t0).abs() > 0.0 && ctx.logs.any() {
                // 対数の軸（文書 25 の FV23b）: 小さい側でも点が足りるように、写した先で等間隔に近い時刻ごとに区切って解く
                let tol = (log_axes::least(ctx.logs, &dom).min(ode::TOL.0), ode::TOL.1);
                let mut pts = vec![(t0, init.clone())];
                for t in log_axes::times(ctx.logs, o.one.and_then(|(x, _)| space.axes.iter().position(|&a| a == x)), (lo, hi), t0, t1) {
                    let (from, y) = pts.last().cloned().expect("始めの点");
                    let s = ode::solve_tol(&mut f, from, &y, t, ode::Options { max_steps: opt.max_steps.min(left), ..opt }, tol);
                    pts.extend(s.points.into_iter().skip(1));
                    truncated |= s.truncated;
                    if pts.last().is_none_or(|p| p.0 != t) {
                        break;
                    }
                }
                pts
            } else if (t1 - t0).abs() > 0.0 {
                let s = ode::solve_tol(&mut f, t0, init, t1, ode::Options { max_steps: opt.max_steps.min(left), ..opt }, ode::DRAWN);
                truncated |= s.truncated;
                s.points
            } else {
                vec![(t0, init.clone())]
            }
        };
        // 初期時刻から範囲の両端へ（初期時刻が範囲の外なら、範囲を通って遠い端まで）
        let mut back = if t0 > lo { solve_to(lo) } else { vec![(t0, init.clone())] };
        let mut fwd = if t0 < hi { solve_to(hi) } else { vec![(t0, init.clone())] };
        // 右辺の分母が 0 になる所を、飛びこえない（y′ = y/x の x = 0）
        for t in [&mut back, &mut fwd].into_iter().filter_map(|p| ode_edges::stop(p, &o.barriers)) {
            if !edges.iter().any(|e: &f64| close(*e, t)) {
                edges.push(t);
            }
        }
        if o.span.is_some() {
            // 範囲の外から解いたら、範囲の端ちょうどから描く
            if t0 < lo {
                ode::cut_before(&mut fwd, solve_to(lo).pop().filter(|p| p.0 == lo));
                back = vec![fwd[0].clone()];
            }
            if t0 > hi {
                ode::cut_before(&mut back, solve_to(hi).pop().filter(|p| p.0 == hi));
                fwd = vec![back[0].clone()];
            }
        }
        steps += back.len() + fwd.len();
        let seq: Vec<&(f64, Vec<f64>)> = back.iter().rev().chain(fwd.iter().skip(1)).collect();
        // 範囲の中の点と、その外側の 1 点ずつ（曲線が範囲の端まで届くように）だけを描く
        let first = seq.iter().position(|(t, _)| *t >= lo);
        let last = seq.iter().rposition(|(t, _)| *t <= hi);
        let (Some(first), Some(last)) = (first, last) else {
            unreached += 1;
            let end = if t0 < lo { seq.last() } else { seq.first() };
            stopped = end.map_or(f64::NAN, |(t, _)| *t);
            continue;
        };
        if first > last {
            unreached += 1;
            continue;
        }
        if !points.is_empty() {
            points.extend(std::iter::repeat_n(f64::NAN, dims));
        }
        // 対数の軸では、始まりの外の点が 0 以下なら入れない（描けない点なので）
        let before = if o.span.is_some() { first } else { first.saturating_sub(1) };
        let axis = o.one.and_then(|(x, _)| space.axes.iter().position(|&a| a == x));
        let first = if axis.is_some_and(|a| ctx.logs.on(a)) && seq[before].0 <= 0.0 { first } else { before };
        let drawn = &seq[first..(last + 2).min(seq.len())];
        // 厳密解があれば、同じ時刻の点を式の値に置き換える（数値解と合わなければ数値解のまま）
        if !exact_list.is_empty() {
            let found = exact_list.iter().find(|e| close(e.t0, t0) && e.init.iter().zip(init).all(|(a, b)| close(*a, *b))).and_then(|e| {
                let comps = exact_progs(e)?;
                let numeric: Vec<(f64, Vec<f64>)> = drawn.iter().map(|p| (p.0, comps.iter().map(|c| p.1[c.0]).collect())).collect();
                let progs: Vec<eval::Program> = comps.iter().map(|c| c.3.clone()).collect();
                let axes: Vec<usize> = comps.iter().map(|c| c.2).collect();
                let pts = ode_exact_points(&progs, &numeric, t0, &dom, &axes)?;
                Some((comps.iter().map(|c| c.1).collect::<Vec<usize>>(), pts))
            });
            if let Some((cs, pts)) = found {
                exact_drawn += 1;
                for (t, ys) in pts {
                    let mut p = base.clone();
                    for (c, y) in cs.iter().zip(&ys) {
                        p[*c] = *y;
                    }
                    if let Some((x, _)) = o.one {
                        p[x] = t;
                    }
                    points.extend(p);
                }
                continue;
            }
        }
        for (t, y) in drawn.iter().map(|p| (&p.0, &p.1)) {
            let mut p = base.clone();
            for (k, c) in o.coords.iter().enumerate() {
                if let Some(c) = c {
                    p[*c] = y[k];
                }
            }
            if let Some((x, _)) = o.one {
                p[x] = *t;
            }
            points.extend(p);
        }
    }
    // ポアンカレ断面: 初期時刻から範囲の終わりまで解き、横切った所（周期ごとの所）を、線でつながない点として足す
    let section_text = o.section.as_ref().map(|spec| {
        /// 断面を求める歩数の、全部の初期値の合計の上限
        const SECTION_STEPS: usize = 4_000_000;
        let end = if hi > t0 { hi } else { lo };
        let kind = match spec.kind {
            section::SectionKind::Period { period, .. } => section::SectionKind::Period { t0, period },
            k => k,
        };
        let sopt = section::options(1e6 * reach.max(1.0));
        let (mut total, mut lines, mut full, mut cut, mut left) = (0usize, 0usize, false, false, SECTION_STEPS);
        let mut undefined_here = 0;
        for init in &o.inits {
            let mut f = section::rhs_fn(&o.rhs);
            let mut d0 = vec![0.0; init.len()];
            f(t0, init, &mut d0);
            if init.iter().chain(&d0).any(|v| !v.is_finite()) {
                undefined_here += 1;
                continue;
            }
            if left == 0 {
                cut = true;
                break;
            }
            let s = section::collect(&mut f, init, t0, end, kind, spec.skip, section::MAX_MARKS, ode::Options { max_steps: sopt.max_steps.min(left), ..sopt });
            left -= s.steps.min(left);
            full |= s.full;
            cut |= s.truncated;
            lines += 1;
            total += s.marks.len();
            for (t, y) in &s.marks {
                if !points.is_empty() {
                    points.extend(std::iter::repeat_n(f64::NAN, dims));
                }
                let mut p = base.clone();
                for (k, c) in o.coords.iter().enumerate() {
                    if let Some(c) = c {
                        p[*c] = y[k];
                    }
                }
                if let Some((x, _)) = o.one {
                    p[x] = *t;
                }
                points.extend(p);
            }
        }
        let count = if lines > 1 { format!("{lines} 本で {} 点", fourier::grouped(total)) } else { format!("{} 点", fourier::grouped(total)) };
        let mut text = format!("ポアンカレ断面（{}、{count}）", spec.label);
        if lines == 0 && undefined_here > 0 {
            text.push_str(&format!("（初期時刻 {var} = {} で右辺が定義されないので、解けません）", crate::critical::num_text(t0)));
        } else if total == 0 && end == t0 {
            text.push_str(&format!("（初期時刻 {var} = {} の後の範囲がありません。{var} の範囲を初期時刻より先まで広げてください）", crate::critical::num_text(t0)));
        } else if total == 0 {
            text.push_str(&format!("（{var} の範囲の終わりまでに、断面を横切りませんでした）"));
        }
        if full {
            text.push_str(&format!("（1 本 {} 点で止めました）", fourier::grouped(section::MAX_MARKS)));
        }
        if cut {
            text.push_str("（途中で打ち切り）");
        }
        text
    });
    // 傾きの場（1 本の 1 階）: 格子の点に、向き (1, f) の同じ長さの線分
    if let (Some((x, u)), 1, false) = (o.one, o.rhs.len(), ctx.logs.any()) {
        let ax = |c: usize| space.axes.iter().position(|&a| a == c).unwrap_or(0);
        let (ix, iu) = (ax(x), ax(u));
        let m = 20;
        let (wx, wu) = ((dom.hi[ix] - dom.lo[ix]) / m as f64, (dom.hi[iu] - dom.lo[iu]) / m as f64);
        let half = 0.35 * wx.min(wu);
        let mut f = ode_rhs(&o.rhs);
        let mut d = [0.0];
        for i in 0..m {
            for j in 0..m {
                let (px, pu) = (dom.lo[ix] + (i as f64 + 0.5) * wx, dom.lo[iu] + (j as f64 + 0.5) * wu);
                if o.span.is_some_and(|(a, b)| px < a || px > b) {
                    continue;
                }
                f(px, &[pu], &mut d);
                let slope = d[0];
                if !slope.is_finite() {
                    continue;
                }
                // 画面の上の長さをそろえる（縦横の目盛りの比は気にしない）
                let l = (1.0 + slope * slope).sqrt();
                let (dx, du) = (half / l, half * slope / l);
                if !points.is_empty() {
                    points.extend(std::iter::repeat_n(f64::NAN, dims));
                }
                for sgn in [-1.0, 1.0] {
                    let mut p = base.clone();
                    p[x] = px + sgn * dx;
                    p[u] = pu + sgn * du;
                    points.extend(p);
                }
            }
        }
    }
    let n = if hidden { 0 } else { o.inits.len() - undefined - unreached };
    if hidden {
        expand::add_note(&format!("書いた {var} の範囲は、見えている所にありません"));
    }
    // ほかの行の y=e^(2x)・x(t)=cos t が、この方程式の解か
    if let Some(note) = generic::dependent::solution_note(ctx.params) {
        expand::add_note(&note);
    }
    let slope_field = o.one.is_some() && o.rhs.len() == 1 && !ctx.logs.any();
    if o.one.is_some() && o.rhs.len() == 1 && ctx.logs.any() {
        expand::add_note(&format!("傾きの場は、{}", log_axes::REFUSED));
    }
    let mut kind = match (n, slope_field, o.boundary.is_some()) {
        (0, _, true) => "常微分方程式の境界値問題".to_string(),
        (_, _, true) => "常微分方程式の境界値問題の解曲線".to_string(),
        (0, true, _) => "常微分方程式の傾きの場".to_string(),
        (0, false, _) => "常微分方程式".to_string(),
        (_, true, _) => "常微分方程式の解曲線と傾きの場".to_string(),
        (_, false, _) => "常微分方程式の解曲線".to_string(),
    };
    if n > 1 {
        kind.push_str(&format!("（{n} 本）"));
    }
    // 厳密解で描いた（文書 8 の OD2・D8。画面はこの言葉で、数値解から薄くしながら切り替える）
    if exact_drawn > 0 {
        kind.push_str(&if exact_drawn == n { "（厳密解で描いています）".to_string() } else { format!("（{n} 本のうち {exact_drawn} 本を厳密解で描いています）") });
    }
    // 境界値問題（#168）: 撃ち込み法の答え（解は 1 つ・無数・無し、見つからなかった）
    if let Some(note) = &o.boundary {
        kind.push_str(note);
    }
    if unreached > 0 {
        let t0_text = crate::critical::num_text(t0);
        let at = if stopped.is_finite() { format!("{var} = {} で止まり", crate::critical::num_text(stopped)) } else { "止まり".to_string() };
        kind.push_str(&if n == 0 && undefined == 0 {
            format!("（初期時刻 {var} = {t0_text} から解く途中、{at}、表示範囲に届かないので、解曲線は描けません）")
        } else {
            format!("（初期時刻 {var} = {t0_text} から解く途中、{at}、表示範囲に届かない解曲線が {unreached} 本あります）")
        });
    }
    if undefined > 0 {
        let t0_text = crate::critical::num_text(t0);
        kind.push_str(&if n == 0 {
            format!("（初期時刻 {var} = {t0_text} で右辺が定義されないので、解曲線は描けません）")
        } else {
            format!("（初期時刻 {var} = {t0_text} で右辺が定義されない初期値が {undefined} 本あり、その解曲線は描きません）")
        });
    }
    edges.retain(|t| *t >= lo && *t <= hi);
    if let ([t], true) = (edges.as_slice(), o.inits.len() == 1) {
        kind.push_str(&format!("（{var} = {} で右辺の分母が 0 になるので、解はそこまで）", crate::critical::num_text(*t)));
    } else if !edges.is_empty() {
        kind.push_str("（右辺の分母が 0 になる所で、解は終わり）");
    }
    if truncated {
        kind.push_str("（途中で打ち切り）");
    }
    if let Some(text) = section_text {
        kind = if draw_curves { format!("{text}と{kind}") } else { text };
    }
    let shape = mesh::NdShape { dims, points, grid: None, solid: false, complex: Vec::new(), tris: None, keep_full: false, keep_far: true, apparent: None };
    Built { shape: Some(shape), curve: true, kind, ..Default::default() }
}

/// [`plot`] の終わりに、矢印の設定を既定に戻す（その 1 回だけ効くように）
/// [`plot`] が終わったら、像集合の色の値（[`FLAG_VALUE_COLOR`]）を戻す（ほかの呼び出しの集合に効かないように）
struct ValueColorReset;
impl Drop for ValueColorReset {
    fn drop(&mut self) {
        set_image::set_value_color(false);
    }
}

/// [`plot`] が終わったら、複素数のスライダーの名前（実数の式の約束 D11 で見る。[`eval::set_complex_params`]）を空に戻す
struct ComplexParamsReset;
impl Drop for ComplexParamsReset {
    fn drop(&mut self) {
        eval::set_complex_params(&[]);
    }
}

struct FieldStyleReset;
impl Drop for FieldStyleReset {
    fn drop(&mut self) {
        FIELD_STYLE.with(|f| f.set((0, false, 0, 0.0, true)));
        aspect::set(1.0);
    }
}

/// 次の [`plot`] だけに効く、2D 表示の縦の倍率（文書 25 の FV23a。縦 1 目盛りが横の何倍の長さに映るか。[`aspect`]）
#[wasm_bindgen]
pub fn flat_aspect(a: f64) {
    aspect::set(a);
}

/// 次の [`plot`] だけに効く、2D 表示の対数の軸（文書 25 の FV23b。[`log_axes`]）。対数にした軸の表示範囲は log₁₀ の値で渡す
#[wasm_bindgen]
pub fn flat_log(x: bool, y: bool) {
    log_axes::set(x, y);
}

/// 表示範囲の幅（2D は横と縦、3D は 3 つの軸の長いほう）。2D の縦は、縦の倍率（[`aspect`]）を掛けた長さ
fn view_width(dom: mesh::Domain, flat: bool) -> f64 {
    let up = |a: usize| if flat && a == 1 { aspect::get() } else { 1.0 };
    (0..if flat { 2 } else { 3 }).map(|a| (dom.hi[a] - dom.lo[a]) * up(a)).fold(0.0, f64::max)
}

/// 向きの矢印（文書 11 の BD7）の (尾, 先, 太さの基準) を選ぶ。曲線の接線は線の上の矢じり（長さは表示範囲の幅の約 1/30）、
/// 曲面の法線は面から立てた矢印（長さは幅の 1/8）。点は [`boundary::integral::pick_arrows`] で選ぶ
pub fn orientation_arrows(samples: &[expand::Oriented], dom: mesh::Domain, flat: bool) -> Vec<([f64; 3], [f64; 3], f64)> {
    let width = view_width(dom, flat);
    if !(width > 0.0 && width.is_finite()) {
        return Vec::new();
    }
    let head = width / 30.0;
    let normal = width / 8.0;
    boundary::integral::pick_arrows(samples, width)
        .into_iter()
        .map(|s| {
            let (p, d) = if flat { ([s.p[0], s.p[1], 0.0], [s.d[0], s.d[1], 0.0]) } else { (s.p, s.d) };
            if s.surface && s.into {
                // 立体の中へ向く法線: 外から面へ刺さる形（先が点の上）
                (std::array::from_fn(|c| p[c] - normal * d[c]), p, 0.45 * normal)
            } else if s.surface {
                (p, std::array::from_fn(|c| p[c] + normal * d[c]), 0.45 * normal)
            } else {
                // 矢じりだけ（軸は矢じりの長さの 2/3）。矢じりの真ん中が点の上
                let l = head / 0.6;
                (std::array::from_fn(|c| p[c] - 0.5 * l * d[c]), std::array::from_fn(|c| p[c] + 0.5 * l * d[c]), head / 0.34)
            }
        })
        .collect()
}

/// 向きの矢印のメッシュと本数
fn oriented_mesh(samples: &[expand::Oriented], dom: mesh::Domain, flat: bool) -> (field::Arrows, usize) {
    let arrows = orientation_arrows(samples, dom, flat);
    let n = arrows.len();
    (field::oriented(&arrows, flat), n)
}

/// 境界・縁の上の積分の向きの矢印（`@orient(…)(…)` の行。文書 11 の BD7）を、定義 `defs` と表示範囲 `dom` で求める（テスト用。
/// 画面は [`plot`] の同じ道で、矢じりのメッシュにする）。(尾, 先, 太さ)
pub fn orientation_of(src: &str, defs: &str, dom: &[f64; 6], flat: bool) -> Result<Vec<([f64; 3], [f64; 3], f64)>, String> {
    let params = eval::Params::new();
    let _installed = expand::install(expand::Defs::parse(defs, &params));
    let plot = equation::compile_with(src, &params, &equation::Space::standard())?;
    let equation::Plot::Oriented { samples } = plot else { return Err("向きの矢印の行ではありません".into()) };
    let dom = mesh::Domain { lo: [dom[0], dom[2], dom[4]], hi: [dom[1], dom[3], dom[5]] };
    Ok(orientation_arrows(&samples, dom, flat))
}

/// 矢印を作り、`Built` にする（矢じりはメッシュ、軸は境目の線と同じ道で返す）
fn arrows_built(a: field::Arrows, kind: String) -> Built {
    Built { inner: a.mesh, value_range: a.range, kind, ..Default::default() }
}

/// 写像の行（文書 4 の C0）: 族 0（v 一定）を本体の線、族 1（u 一定）を添えの線にし、どちらも移した先を持たせる。
/// 2D でも 3D でも、縦 0 の平面に置く
fn conformal_built(c: &conformal::Conformal, ctx: &Ctx) -> Built {
    let names = conformal::range_names(c.polar);
    let defaults = conformal::default_ranges(c.polar);
    let range = |k: usize| {
        // 欄が無いとき（範囲の既定 0〜2π が返る）ではなく、画面が送った範囲だけを使う
        let r = (ctx.range)(names[k]);
        if expand::param_range(names[k]).is_none() && !RANGE_SENT.with(|s| s.borrow().iter().any(|n| n == names[k])) {
            defaults[k]
        } else {
            r
        }
    };
    let ([u0, u1], [v0, v1]) = (range(0).into(), range(1).into());
    let span = (ctx.dom.hi[0] - ctx.dom.lo[0]).max(ctx.dom.hi[1] - ctx.dom.lo[1]);
    let g = conformal::grid(c, [u0, u1, v0, v1], span);
    let [s0, s1] = g.source;
    let [t0, t1] = g.target;
    let mut inner = mesh::Mesh { positions: s0, ..Default::default() };
    inner.target = t0;
    // 等角でない点（f′ = 0。塗った丸で、移行に合わせて f(z₀) へ動く）と極（白丸。像は無限遠）。C1
    let m = conformal::marks(c, [u0, u1, v0, v1]);
    for note in conformal::notes(&m) {
        expand::add_note(&note);
    }
    let zs: Vec<num_complex::Complex64> = m.critical.iter().map(|&(z, _)| z).collect();
    let ws = conformal::map_points(c, &zs);
    let point = |z: num_complex::Complex64| origin::xy32(z.re, z.im);
    let marks = (zs.iter().flat_map(|&z| point(z)).collect(), ws.iter().flat_map(|&w| if w.re.is_finite() && w.im.is_finite() { point(w) } else { [f32::NAN; 3] }).collect());
    let holes: Vec<f32> = m.poles.iter().flat_map(|&z| point(z)).collect();
    let holes_target = vec![f32::NAN; holes.len()];
    Built { inner, curve: true, kind: c_kind(c, ctx), extra: s1, extra_target: t1, holes, holes_target, marks, ..Default::default() }
}

/// 線形写像の行（文書 14 の LX1）を、画面へ渡す形にしたもの（[`MeshResult::linear_keys`] など）
#[derive(Debug, Clone, Default)]
struct LinearOut {
    keys: Vec<f64>,
    collapse: Vec<f64>,
    /// 段ごとの回転として動かす道の数（15 個ずつ。LX9 の `linear_map::flat_turns`）
    turns: Vec<f64>,
    index: Vec<u32>,
    points: Vec<f32>,
    texts: String,
    /// 元の行列の大きさ [行, 列]（LX6。正方でない行列は回転として動かせない理由を画面が出す）
    size: Vec<u32>,
    /// 積・べきの因子の名前（写す順。\n 区切り。LX7）
    stages: String,
}

/// 線形写像の行（文書 14 の LX1）: 本体のメッシュは空で、部品（動かす前の位置）と鍵を返す。画面が $K(s)$ を掛けて動かす（2.2）
fn linear_built(map: &linear_map::LinearMap, step: f64, ctx: &Ctx) -> Built {
    let kind = equation::Plot::Linear { map: Box::new(map.clone()), step }.kind_label();
    // 3 次元の行列（3×3・3×2・2×3）は 3D 表示で描く（2D 表示では図形なしで説明だけ。2.5・LX6）
    if ctx.flat && (map.rows == 3 || map.cols == 3) {
        return Built { curve: true, kind: format!("{kind}（{}×{} の線形写像は 3D 表示で描きます）", map.rows, map.cols), ..Default::default() };
    }
    let a = linear_map::analyze(&linear_map::product(map));
    let parts = linear_map::parts(map, &a, ctx.dom, step, ctx.flat);
    // 段が 2 つ以上（合成。LX7）なら、固有・特異値・核と像の部品と文は出さず、行列式を因子ごとの積で書く
    let parts = linear_map::staged_parts(map, parts);
    let (index, points) = linear_map::pack_parts(&parts);
    let mut t = linear_map::texts(map, &a);
    linear_map::staged_texts(map, &a, &mut t);
    let texts = [t.kind, t.det_rank, t.eigen, t.singular].join("\n");
    let kind = if ctx.flat || map.rows == 3 || map.cols == 3 { kind } else { format!("{kind}（縦 0 の平面）") };
    let out = LinearOut {
        keys: linear_map::flat_keys(map),
        collapse: linear_map::collapse_for(map, &a),
        turns: linear_map::flat_turns(map),
        index,
        points,
        texts,
        size: vec![map.rows as u32, map.cols as u32],
        stages: map.stages.join("\n"),
    };
    Built { curve: true, kind, linear: Some(Box::new(out)), ..Default::default() }
}

/// 軌跡の行（文書 6 の L2）を作る。曲線は媒介変数表示の曲線と同じ道（範囲は引数か、範囲の欄）。
/// 今の点と作図の点は、スライダーの値（無ければ範囲の始め）で計算して、表示中の座標に移す
fn locus_built(l: &locus::Locus, ctx: &Ctx) -> Built {
    let range = l.range.unwrap_or_else(|| (ctx.range)(&l.var));
    let tol = ctx.size * if ctx.flat { 1e-4 } else { 2e-4 };
    let (shape, ts) = l.curve(range, 400, tol);
    let t = l.t_now(range);
    let at = |progs: &[eval::Program]| -> [f64; 3] {
        let mut p = ctx.view.apply(&locus::Locus::eval(progs, t));
        if ctx.flat {
            p[2] = 0.0;
        }
        p
    };
    let mut out = LocusMesh { ts: ts.iter().map(|&v| v as f32).collect(), ..Default::default() };
    if l.now.is_some() {
        // 交点が 2 つある点（L7）は、値のある最初の枝
        let pick = l.sets.iter().map(|s| at(s)).find(|p| p.iter().all(|v| v.is_finite()));
        if let Some(p) = pick.or_else(|| l.sets.first().map(|s| at(s))) {
            out.now = vec![p[0], p[1], p[2], t];
        }
    }
    let named: Vec<[f64; 3]> = l.named.iter().map(|(_, progs)| at(progs)).collect();
    out.named = named.iter().flat_map(|&p| origin::p32(p)).collect();
    out.names = l.named.iter().map(|(n, _)| n.clone()).collect();
    for &(a, b) in &l.segments {
        out.segments.extend([a as u32, b as u32]);
        out.construction.extend(origin::p32(named[a]));
        out.construction.extend(origin::p32(named[b]));
    }
    Built { shape: Some(shape), curve: true, kind: l.kind_label(), locus: Some(out), ..Default::default() }
}

/// 管・絡み数の行（文書 1 の U3。[`tube`]）。管は曲線ごとに m × m の格子（m は細かさ + 1）の曲面、
/// 絡み数は 2 本の曲線を線で描き、説明に値を出す（曲線ごとに [`LINK_POINTS`] 点の折れ線で数える）
fn knot_built(k: &tube::Knot, ctx: &Ctx) -> Result<Built, String> {
    let range = (ctx.range)(&k.var);
    match k.kind {
        tube::KnotKind::Tube { radius } => {
            let r = sig3(radius);
            // 説明は管の面でも結び目の図（芯の線）でも同じ文（⚙ で切り替えても、式の下の行の長さが変わらないように。U4）
            let kind = |open: usize| match (k.sets.len(), open) {
                (1, 0) => format!("管（閉じた曲線の周りの半径 {r} の曲面）"),
                (1, _) => format!("管（半径 {r}。曲線が閉じていないので、両端は開いたまま）"),
                (n, 0) => format!("管 × {n}（閉じた曲線の周りの半径 {r} の曲面）"),
                (n, o) => format!("管 × {n}（半径 {r}。{o} 本の曲線が閉じていないので、その両端は開いたまま）"),
            };
            if ctx.knot_gap > 0.0 {
                // 2D の結び目の図（文書 1 の U4）: 管の代わりに芯の曲線を線で描く（交わる所は plot で切る）
                let mut open = 0;
                for progs in &k.sets {
                    if !tube::is_closed(&tube::first3(&tube::sample(progs, range, 64)?, progs.len())) {
                        open += 1;
                    }
                }
                let shape = mesh::parametric_curve_nd(&k.sets, range, 400, ctx.size * 1e-4);
                return Ok(Built { shape: Some(shape), curve: true, kind: kind(open), ..Default::default() });
            }
            let m = ctx.resolution.clamp(8, 400) + 1;
            let (shape, open) = tube::tube_shape(&k.sets, range, radius, m)?;
            Ok(Built { shape: Some(shape), kind: kind(open), ..Default::default() })
        }
        tube::KnotKind::Link => {
            let mut curves = Vec::with_capacity(2);
            for progs in &k.sets {
                let p = tube::first3(&tube::sample(progs, range, tube::LINK_POINTS)?, progs.len());
                if !tube::is_closed(&p) {
                    return Err("絡み数は閉じた曲線どうしで数えます（t の範囲の始めと終わりで、曲線が同じ点に戻るようにしてください）".into());
                }
                curves.push(p);
            }
            let lk = topology::linking_number(&curves[0], &curves[1])?;
            let tol = ctx.size * if ctx.flat { 1e-4 } else { 2e-4 };
            let shape = mesh::parametric_curve_nd(&k.sets, range, 400, tol);
            let kind = format!("絡み数 lk(γ₁, γ₂) = {}", lk.to_string().replace('-', "−"));
            Ok(Built { shape: Some(shape), curve: true, kind, ..Default::default() })
        }
    }
}

/// 軌跡の方程式（文書 6 の L4）と除く所（L5）。`only_memo` なら（動かしている間）覚えている答えだけ。
/// 数値の確かめには、元の式（三角関数のまま）で計算した曲線の 48 点を使う
fn locus_equation(l: &locus::Locus, ctx: &Ctx, only_memo: bool) -> (LocusEquation, Option<eliminate::excluded::Excluded>) {
    let Some(items) = &l.exprs else {
        let note = if l.branches { "交点が 2 つある点（円・2 次曲線との交点）なので、方程式は求めません" } else { "リストで点が 2 つ以上あるので、方程式は求めません" };
        return (LocusEquation { state: 2, note: note.into(), ..Default::default() }, None);
    };
    let range = l.range.unwrap_or_else(|| (ctx.range)(&l.var));
    let key = eliminate::memo_key(items, &l.var, &l.consts);
    let r = match eliminate::recall(&key) {
        Some(r) => r,
        None if only_memo => return (LocusEquation { state: 3, ..Default::default() }, None),
        None => {
            let Some(first) = l.sets.first() else { return (LocusEquation::default(), None) };
            let given = &first[..items.len().min(first.len())];
            let samples: Vec<Vec<f64>> = (0..48).map(|k| locus::Locus::eval(given, locus::Locus::t_at(range, (k as f64 + 0.5) / 48.0))).collect();
            let r = eliminate::eliminate(items, &l.var, &l.consts, &samples, timing::now_ms() + 1000.0);
            eliminate::remember(key.clone(), r.clone());
            r
        }
    };
    // 除く所（L5）: 方程式と範囲（端を含むか）で決まる。覚えた答えを、範囲の分だけ別に覚える
    let mut pending = false;
    let ex = match &r {
        Ok(eq) => {
            let ekey = format!("{key}|{range:?}|{:?}", l.open);
            match eliminate::recall_excluded(&ekey) {
                Some(x) => x,
                None if only_memo => {
                    pending = true;
                    None
                }
                None => {
                    let x = eliminate::excluded::excluded(eq, range, l.open, timing::now_ms() + 500.0);
                    eliminate::remember_excluded(ekey, x.clone());
                    x
                }
            }
        }
        Err(_) => None,
    };
    let mut out: LocusEquation = r.into();
    out.excluded_pending = pending;
    match ex {
        Some(Ok(x)) => {
            out.excluded_text = x.text.clone();
            return (out, Some(x));
        }
        Some(Err(note)) => out.excluded_note = note,
        None => {}
    }
    (out, None)
}

/// 除く所（L5）を描く: 部分は点線（式の色）、孤立した点と部分の端は白抜きの丸（`holes`）。座標は表示中の座標に移す
fn draw_excluded(ex: &eliminate::excluded::Excluded, l: &locus::Locus, ctx: &Ctx, locus: &mut LocusMesh, holes: &mut Vec<f32>) {
    let dims = l.sets.first().map_or(2, |p| p.len());
    let show = |q: [f64; 2]| -> [f64; 3] {
        let mut v = vec![0.0; dims.max(2)];
        v[0] = q[0];
        v[1] = q[1];
        let mut p = ctx.view.apply(&v);
        if ctx.flat {
            p[2] = 0.0;
        }
        p
    };
    let tol = ctx.size * if ctx.flat { 1e-4 } else { 2e-4 };
    let parts = ex.parts(tol, ctx.size * 100.0);
    let data = &mut locus.equation.excluded;
    for q in &ex.points {
        data.extend([0.0, 1.0, q[0], q[1]]);
    }
    for part in &parts {
        data.extend([1.0, part.len() as f64]);
        data.extend(part.iter().flatten());
        if !locus.excluded_lines.is_empty() {
            locus.excluded_lines.extend([f32::NAN; 3]);
        }
        locus.excluded_lines.extend(part.iter().flat_map(|q| origin::p32(show(*q))));
    }
    for q in &ex.holes {
        data.extend([2.0, 1.0, q[0], q[1]]);
        holes.extend(origin::p32(show(*q)));
    }
}

fn c_kind(c: &conformal::Conformal, ctx: &Ctx) -> String {
    let kind = equation::Plot::Conformal(Box::new(c.clone())).kind_label();
    if ctx.flat { kind } else { format!("{kind}（縦 0 の平面）") }
}

fn field_built(plot: &equation::Plot, ctx: &Ctx) -> Option<Built> {
    match plot {
        equation::Plot::Field { progs, rot, vertical, .. } => {
            let (count, unit, stream, view, normal) = FIELD_STYLE.with(|f| f.get());
            let count = if count == 0 { if ctx.flat { 18 } else { 9 } } else { count.clamp(4, 24) as usize };
            // 2D の切り口では、点は平面 縦 = c の上（文書 10 の SL8。投影・3D は 0）。垂直な成分の色の範囲は設定の箱から
            let pos = if ctx.flat { ctx.flat_pos() } else { 0.0 };
            let style = field::Style { count, unit, flat: ctx.flat, view, plane_pos: pos, normal_color: normal, home: ctx.home };
            let a = field::field(progs, *rot, ctx.dom, style);
            let (n, dots, normal_max) = (a.count, a.dots, a.normal_max);
            let mut b = arrows_built(a, if dots > 0 { format!("ベクトル場 · {n} 本の矢印・{dots} 個の点") } else { format!("ベクトル場 · {n} 本の矢印") });
            b.vivid = true;
            // 面に垂直な成分の色（手前 + が赤・奥 − が青）。画面は発散型の色の対応表で塗る
            b.diverging = normal_max > 0.0;
            if normal_max > 0.0 {
                b.kind.push_str("（色は面に垂直な成分）");
            }
            // 2D の切り口で、形が位置 c によるか（成分が縦の座標を使うか、成分が 3 つ）。投影では位置を使わない
            b.uses_vertical = ctx.flat && ctx.flat_slice && *vertical;
            // 画面（plot.worker.ts）は last_uses_vertical で位置を変えたら頼み直すかを決める。矢印は build_2d を通らないので、ここで立てる
            if b.uses_vertical {
                LAST_USES_VERTICAL.with(|c| c.set(true));
            }
            if stream > 0 {
                let (lines, mags) = field::streamlines(progs, *rot, ctx.dom, stream as usize, ctx.flat, view, pos, normal_max > 0.0);
                if !lines.is_empty() {
                    b.outline.0 = lines;
                    b.outline_values = mags;
                    b.kind.push_str("・流線");
                }
            }
            Some(b)
        }
        equation::Plot::Arrows { vectors } => {
            let axes = if ctx.flat { 2 } else { 3 };
            let span = if axes == 2 { view_width(ctx.dom, true) } else { (0..axes).map(|i| ctx.dom.hi[i] - ctx.dom.lo[i]).fold(0.0, f64::max) };
            Some(Built { inner: field::vectors(vectors, ctx.flat, span), kind: plot.kind_label(), ..Default::default() })
        }
        equation::Plot::Oriented { samples } => {
            let (heads, n) = oriented_mesh(samples, ctx.dom, ctx.flat);
            let kind = expand::kind_label().unwrap_or_else(|| plot.kind_label());
            Some(Built { inner: heads.mesh, kind: format!("{kind} · {n} 本"), ..Default::default() })
        }
        equation::Plot::Ode(o) => Some(ode_built(o, ctx)),
        equation::Plot::Conformal(c) => Some(conformal_built(c, ctx)),
        equation::Plot::Linear { map, step } => Some(linear_built(map, *step, ctx)),
        // 周転円（文書 4 の E1）: t ∈ [0, τ] の曲線が本体、全体の曲線・円・腕・ペン先は添えの線（薄い色）
        // 3D のフラクタル（文書 3 の I3）: GPU の光線で描く。メッシュは GPU が使えないときの面で、メンガーのスポンジの三角形が目安以下の深さだけ
        equation::Plot::Distance(d) => Some(Built {
            inner: match d.shape {
                fractal3d::Shape3::Menger { depth } if fractal3d::menger_triangles(depth) <= fractal3d::MESH_TRIANGLES => fractal3d::menger_mesh(depth),
                _ => mesh::Mesh::default(),
            },
            kind: plot.kind_label(),
            gpu3d_off: Some(String::new()),
            ..Default::default()
        }),
        equation::Plot::Epicycles { curve, extra, .. } => Some(Built {
            inner: mesh::Mesh { positions: curve.clone(), ..Default::default() },
            curve: true,
            kind: plot.kind_label(),
            extra: extra.clone(),
            ..Default::default()
        }),
        // 分野ごとの見方の機能の絵（文書 25）: メッシュは空で、絵は結果の scene に入れて渡す
        equation::Plot::Scene(_) => Some(Built { curve: true, kind: plot.kind_label(), ..Default::default() }),
        equation::Plot::Limit { graph, report } => Some(Built {
            inner: match graph {
                limit::Graph::Function(prog) => mesh::limit_curve(prog, report, ctx.dom, ctx.size * 1e-4),
                limit::Graph::Sampled(points) => mesh::sampled_limit_curve(points, report),
                limit::Graph::Sequence(points) => {
                    let visible: Vec<_> = points.iter().filter(|p| p[1].is_finite() && (ctx.dom.lo[0]..=ctx.dom.hi[0]).contains(&p[0]))
                        .map(|p| [p[0], p[1], 0.0]).collect();
                    system::points_mesh(&visible)
                }
            },
            kind: plot.kind_label(),
            curve: true,
            ..Default::default()
        }),
        equation::Plot::Points { points, line, .. } => {
            let pts: Vec<[f64; 3]> = points.iter().map(|p| if ctx.flat { [p[0], p[1], 0.0] } else { *p }).collect();
            let inner = if *line {
                mesh::Mesh { positions: pts.iter().flat_map(|&p| origin::p32(p)).collect(), ..Default::default() }
            } else {
                system::points_mesh(&pts)
            };
            Some(Built { inner, curve: true, kind: plot.kind_label(), ..Default::default() })
        }
        _ => None,
    }
}

// ---- 表示していない座標（w 以降）の見せ方 ----

thread_local! {
    /// 次の [`plot`] だけに効く、表示していない座標の見せ方（[`hidden_style`]）
    static HIDDEN_STYLE: std::cell::RefCell<Vec<f64>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// 次の [`plot`] で、表示していない座標（w 以降）を使う式をどう見せるかを決める（その 1 回だけ。呼ばなければ断面）。
/// `values` = [見せ方, 枚数, 座標 0 の範囲の最小, 最大, 座標 1 の …]（範囲は全部の座標の分。表示していない座標の分だけ使う。
/// NaN なら断面の値だけ）。見せ方は 0: 断面（今まで）、1: 等値面を何枚も（範囲を `枚数` 等分した値ごとの図形を重ね、値で色を付ける）、
/// 2: 断面の塗り分け（各軸に `枚数` 枚の平面を、値で塗る）、3: 伝達関数（格子での値を返す。描画側で光線を進めて塗る）。
/// 4: 範囲で重ねる（式ごとの範囲で、通る領域を描く）。7: 影（[`nd_world`] の世界の見方で、奥行きを範囲で動かした通過範囲を、画面の座標で描く）。2・3 は「表示していない座標 = 式」の形のときだけ。
/// 6: 霧（不等式の領域の中身を霧で塗る。境目までの距離の格子を返す。ほかの式は断面と同じ）。
/// 5: 陰関数の F の値の伝達関数（陰関数 F(x, y, z) = 0 の F の値を格子で返す。表示していない座標を使わない式にも使える）。
/// 断面以外では、式が使っている表示していない座標について、次元の設定の「範囲で重ねる」より、この見せ方を優先する
#[wasm_bindgen]
pub fn hidden_style(values: Vec<f64>) {
    HIDDEN_STYLE.with(|h| *h.borrow_mut() = values);
}

thread_local! {
    /// 次の [`plot`] だけに効く設定の箱（[`home_box`]）
    static HOME_BOX: std::cell::Cell<Option<[f64; 6]>> = const { std::cell::Cell::new(None) };
    /// 次の [`plot`]（か [`Shape::project`]）だけに効く、2D の切り口の平面の位置（[`flat_position`]）
    static FLAT_POS: std::cell::Cell<f64> = const { std::cell::Cell::new(0.0) };
}

/// 次の [`plot`] で使う「設定の箱」（表示範囲の設定の 6 つの数。文書 10 の VW3。その 1 回だけ効く）。
/// 2D では [`plot`] の表示範囲は画面に合わせた計算する範囲なので、画面で変えてはいけない所（常微分方程式の解・流れの絵の
/// 「止める箱」）はこの箱と表示範囲を合わせた箱から決める。呼ばなければ表示範囲だけ（今までと同じ）。長さが 6 でない・有限でなければ無視する
#[wasm_bindgen]
pub fn home_box(domain: &[f64]) {
    let b = <[f64; 6]>::try_from(domain).ok().filter(|b| b.iter().all(|v| v.is_finite()));
    HOME_BOX.with(|h| h.set(b));
}

/// 次の [`plot`]（か [`Shape::project`]）で、2D の切り口の平面を「縦の座標 = `pos`」にする（その 1 回だけ。呼ばなければ 0 で、今までと同じ。
/// 文書 10 の SL1）。2D 表示の切り口（`flat`・`flat_slice`）のときだけ効く。数でなければ 0。
/// 関係の行（陰関数・陽関数・連立・不等式・集合）は式の縦の座標をずらしてから「縦 = 0」の道を通し、媒介変数表示などは点を作ってから平面で切る。
/// 画素ごとの描き方（`gpu2d_glsl`）の式には位置を入れない（uniform の `uPos` で渡す）
#[wasm_bindgen]
pub fn flat_position(pos: f64) {
    FLAT_POS.with(|p| p.set(if pos.is_finite() { pos } else { 0.0 }));
}

fn take_flat_pos() -> f64 {
    FLAT_POS.with(|p| p.replace(0.0))
}

thread_local! {
    /// 次の [`plot`] だけに効く、結び目の図の切れ目の長さ（[`knot_diagram`]）
    static KNOT_GAP: std::cell::Cell<f64> = const { std::cell::Cell::new(0.0) };
}

/// 次の [`plot`] で、2D 表示の空間の曲線（3 成分以上の媒介変数の曲線・管・絡み数の行）を結び目の図にする（文書 1 の U4。その 1 回だけ効く）。
/// 射影で交わる所ごとに、下を通る線を長さ `gap`（表示の座標。画面は線の太さの 3 倍の画素の長さを渡す）だけ切る。
/// 管の行は、管の代わりに芯の曲線を描く。0（呼ばない）なら今までどおり
#[wasm_bindgen]
pub fn knot_diagram(gap: f64) {
    KNOT_GAP.with(|g| g.set(if gap.is_finite() && gap > 0.0 { gap } else { 0.0 }));
}

fn take_knot_gap() -> f64 {
    KNOT_GAP.with(|g| g.replace(0.0))
}

/// 行をまたいで切った結び目の図（#369。[`knot_cut_rows`] の答え）
#[wasm_bindgen]
pub struct KnotCut {
    positions: Vec<f32>,
    lens: Vec<u32>,
    cuts: Vec<u32>,
}

#[wasm_bindgen]
impl KnotCut {
    /// 行の線をつないだもの（行ごとの f32 の数は [`KnotCut::lens`]。縦の座標は高さのまま。画面が平面に置く）。取り出せるのは 1 回だけ
    pub fn take_positions(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.positions)
    }
    /// 行ごとの線の f32 の数
    #[wasm_bindgen(getter)]
    pub fn lens(&self) -> Vec<u32> {
        self.lens.clone()
    }
    /// 行ごとの切れ目の数
    #[wasm_bindgen(getter)]
    pub fn cuts(&self) -> Vec<u32> {
        self.cuts.clone()
    }
}

/// 行をまたぐ結び目の図（#369）: 2D 表示の ⚙「結び目の図」の行の、切る前の線（[`MeshResult::take_knot_lines`]。
/// 同じ表示・同じ基準点で作ったもの）をつないだ `lines` と、行ごとの f32 の数 `lens`・切れ目の長さ `gaps` から、
/// 行ごとに切った線を作る（[`tube::diagram_cut_rows`]。同じ行の中の交わりは [`plot`] と同じに切り、別の行との交わりも切る）
#[wasm_bindgen]
pub fn knot_cut_rows(lines: &[f32], lens: &[u32], gaps: &[f64]) -> KnotCut {
    let mut rows = Vec::with_capacity(lens.len());
    let mut at = 0usize;
    for (k, &n) in lens.iter().enumerate() {
        let end = (at + n as usize).min(lines.len());
        rows.push((&lines[at..end], gaps.get(k).copied().unwrap_or(0.0)));
        at = end;
    }
    let cut = tube::diagram_cut_rows(&rows);
    let mut out = KnotCut { positions: Vec::with_capacity(lines.len()), lens: Vec::with_capacity(cut.len()), cuts: Vec::with_capacity(cut.len()) };
    for (p, n) in cut {
        out.lens.push(p.len() as u32);
        out.cuts.push(n as u32);
        out.positions.extend(p);
    }
    out
}

thread_local! {
    /// 次の [`plot`] だけに効く、リーマン面の打ち切りの枚数（[`riemann_sheets`]。0 なら既定）
    static RIEMANN_SHEETS: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// 次の [`plot`] で、$\log$ のように枚数が無限の関数をリーマン面（`flags` のビット 14）で描くときの枚数（文書 1 の D2。1〜9。
/// その 1 回だけ効く。呼ばなければ既定の 3 枚）
#[wasm_bindgen]
pub fn riemann_sheets(n: u32) {
    RIEMANN_SHEETS.with(|s| s.set(n));
}

fn take_riemann_sheets() -> usize {
    match RIEMANN_SHEETS.with(|s| s.replace(0)) {
        0 => branch::DEFAULT_LOG_SHEETS,
        k => (k as usize).clamp(1, branch::MAX_LOG_SHEETS),
    }
}

thread_local! {
    /// 次の [`Shape::project`] だけに効く、外側の境界・断面の設定（[`apparent_view`]）。(次元の設定のスライダーの値, 寄せる段までするか)
    static APPARENT_VIEW: std::cell::RefCell<Option<(Vec<f64>, bool)>> = const { std::cell::RefCell::new(None) };
}

/// 次の [`Shape::project`] で、外側の境界（文書 16 の AC3）を `fine`（止まったとき: 縁を式の上へ寄せる）か、粗い版（動かしている間）で作る
/// （その 1 回だけ。[`flat_position`] と同じ形）。呼ばなければ寄せる段までする。`slice` は次元の設定のスライダーの値で、断面（AC4）の位置に使う。
/// 外側の境界でない形には効かない
#[wasm_bindgen]
pub fn apparent_view(slice: &[f64], fine: bool) {
    APPARENT_VIEW.with(|a| *a.borrow_mut() = Some((slice.to_vec(), fine)));
}

fn take_apparent_view() -> Option<(Vec<f64>, bool)> {
    APPARENT_VIEW.with(|a| a.borrow_mut().take())
}

thread_local! {
    /// 次の [`plot`] だけに効く、断面の積分の頼み（[`slice_area_spec`]）
    static SLICE_AREA_SPEC: std::cell::Cell<Option<(f64, f64, u32)>> = const { std::cell::Cell::new(None) };
}

/// 次の [`plot`] で、図形を作らずに断面の積分 A(c)（文書 10 の SL6）だけを求める。縦の座標（`axes[2]`。2D の断面の平面に垂直な座標）を
/// c ∈ [lo, hi] のチェビシェフ・ロバットの点 n 個に固定した 2 重積分。式・定義・パラメータ・次元・回転は plot と同じ道で渡す。
/// 設定の箱は [`home_box`]（無ければ plot の範囲）。結果は [`MeshResult::take_slice_area`]。
/// 点を 9 → 17 → 33 → 65 と増やして呼ぶと、前の点は覚えた値を使う（同じ式・箱・範囲の間）
#[wasm_bindgen]
pub fn slice_area_spec(lo: f64, hi: f64, n: u32) {
    SLICE_AREA_SPEC.with(|s| s.set(Some((lo, hi, n))));
}

thread_local! {
    /// 次の [`plot`] だけに効く、ためた格子の頼み（[`slice_volume`]）
    static SLICE_VOLUME: std::cell::Cell<Option<(u32, u32, u32)>> = const { std::cell::Cell::new(None) };
}

/// 次の [`plot`] で、2D の値の塗り（3 変数の関数・`w = f` の値・陰関数の F の値・3 重積分の図）の代わりに、
/// 設定の箱（[`home_box`]。無ければ plot の範囲）を各軸 `n` 点に分けた格子の値を返す（文書 10 の SL5。道 3。その 1 回だけ効く）。
/// 作るのは z0 ≤ z < z1 の層だけ（いくつかの Worker で分けて作る。z1 は n で切る）。格子は表示中の座標（plot の axes の順）で、
/// 断面の位置・画面の範囲によらない。値の塗りでない式なら何も足さない（[`MeshResult::slice_volume_info`] が空）。2D 表示のときだけ効く
#[wasm_bindgen]
pub fn slice_volume(n: u32, z0: u32, z1: u32) {
    SLICE_VOLUME.with(|s| s.set(Some((n, z0, z1))));
}

/// ためた格子の 1 辺の点の数の上限（96³ の 2 チャンネルで 7 MB）
const SLICE_VOLUME_MAX: usize = 128;

/// 値の塗りの式 `f`（変数は表示中の 3 座標）の、箱 `home` の格子（1 辺 n 点）の z0 ≤ z < z1 の層の値（文書 10 の SL5）。
/// 場合分けが 1 つだけの式（3 重積分の図 `cases(値, 領域)`）は、値と領域を分けて、チャンネル 0 に値（領域の外でも）、
/// チャンネル 1 に G = max G_i（G ≤ 0 が中身）を入れる（画面は G を補間して、境目を格子の階段にせずに切る）。
/// 定義されない・実数でない所は NaN（画面は、その点を除いた重みで補間する）
fn slice_volume_grid(f: &eval::Program, home: mesh::Domain, n: usize, z0: usize, z1: usize) -> SliceVolume {
    let n = n.clamp(2, SLICE_VOLUME_MAX);
    let z1 = z1.min(n);
    let z0 = z0.min(z1);
    let (value, cuts, _) = f.single_case().unwrap_or_else(|| (f.clone(), Vec::new(), Vec::new()));
    let channels = if cuts.is_empty() { 1 } else { 2 };
    let at = |a: usize, i: usize| home.lo[a] + (home.hi[a] - home.lo[a]) * i as f64 / (n - 1) as f64;
    let real = |z: num_complex::Complex64| if z.re.is_finite() && z.im.is_finite() { eval::as_real(z) as f32 } else { f32::NAN };
    let layer = n * n;
    let mut data = vec![f32::NAN; layer * (z1 - z0) * channels];
    let xs: Vec<f64> = (0..layer).map(|k| at(0, k % n)).collect();
    let ys: Vec<f64> = (0..layer).map(|k| at(1, k / n)).collect();
    let mut out = vec![num_complex::Complex64::new(0.0, 0.0); layer];
    for z in z0..z1 {
        let zs = vec![at(2, z); layer];
        let base = (z - z0) * layer * channels;
        value.eval_batch(&[&xs, &ys, &zs], &mut out);
        for k in 0..layer {
            data[base + k * channels] = real(out[k]);
        }
        if channels == 2 {
            let mut g = vec![f32::NEG_INFINITY; layer];
            for c in &cuts {
                c.eval_batch(&[&xs, &ys, &zs], &mut out);
                for k in 0..layer {
                    let v = real(out[k]);
                    // 条件が決まらない所（NaN）は中身に入れない
                    g[k] = if v.is_nan() || g[k].is_nan() { f32::NAN } else { g[k].max(v) };
                }
            }
            for k in 0..layer {
                data[base + k * channels + 1] = g[k];
            }
        }
    }
    SliceVolume { data, n, channels, z0, z1 }
}

thread_local! {
    /// 次の [`plot`] だけに効く「座標を複素数にする」（[`complex_coords`]）
    static COMPLEX_COORDS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// 次の [`plot`] で、座標を複素数にする（その 1 回だけ）: 式の x, y, z を x + i w, y + i w₂, z + i w₃ に置き換えて描く。
/// 6 次元以上で使う。実数の座標 x, y, z と虚部 w, w₂, w₃ の 6 つから 3 つを表示し、残りは断面（や w の見せ方）で決める
#[wasm_bindgen]
pub fn complex_coords(on: bool) {
    COMPLEX_COORDS.with(|c| c.set(on));
}

/// 等値面を何枚も重ねるときの、図形の数の上限
const MAX_HIDDEN_LAYERS: usize = 64;

/// 等値面を何枚も重ねるとき、座標 k の範囲のうち、切り口が空でない所と、範囲を狭めたか・0 からの片側だけにしたか
/// （k の符号を変えても同じ図形なら、同じ面が 2 枚ぴったり重なって色が混ざるので）。
/// 範囲を細かく分けた値ごとに、粗い格子で F の符号が変わるか（等式）を見る。端の無い範囲は、箱の大きさの 4 倍まで。読めない式なら範囲のまま
fn filled_layers(source: &str, params: &eval::Params, space: &equation::Space, k: usize, (a, b): (f64, f64), dom: mesh::Domain) -> ((f64, f64), bool, bool) {
    const STEPS: usize = 160;
    const N: usize = 18;
    let far = 4.0 * (0..3).map(|i| (dom.hi[i] - dom.lo[i]) / 2.0).fold(1.0, f64::max);
    let (a, b) = (if a.is_finite() { a } else { -far }, if b.is_finite() { b } else { far });
    if a >= b {
        return ((a, b), false, false);
    }
    let grid = |i: usize, axis: usize| dom.lo[axis] + (dom.hi[axis] - dom.lo[axis]) * (i as f64 + 0.41) / N as f64;
    let cols: [Vec<f64>; 3] = [
        (0..N * N * N).map(|q| grid(q % N, 0)).collect(),
        (0..N * N * N).map(|q| grid(q / N % N, 1)).collect(),
        (0..N * N * N).map(|q| grid(q / N / N, 2)).collect(),
    ];
    let mut layers = layer_scan::Layers::new(source, params, space, k);
    let mut values = |w: f64| layers.values(w, cols.each_ref().map(Vec::as_slice));
    // 符号を変えても同じか（範囲も 0 をはさんで左右同じとき）
    let even = a == -b && [0.31, 0.77].iter().all(|t| values(t * b).zip(values(-t * b)).is_some_and(|(p, q)| p.iter().zip(&q).all(|(p, q)| (p - q).abs() <= 1e-9 * (1.0 + p.abs()) || p.is_nan() && q.is_nan())));
    let mut there = |w: f64| values(w).map(|v| v.iter().any(|v| *v <= 0.0) && v.iter().any(|v| *v >= 0.0));
    let at = |i: usize| a + (b - a) * i as f64 / STEPS as f64;
    let Some(Some((lo, hi))) = layer_scan::span(STEPS, |i| there(at(i))) else { return ((a, b), false, false) };
    if even {
        return ((0.0, at((hi + 1).min(STEPS))), true, true);
    }
    if lo == 0 && hi == STEPS {
        return ((a, b), false, false);
    }
    // 格子の間に隠れた小さな切り口の分、両側へ 1 刻み広げる
    ((at(lo.saturating_sub(1)), at((hi + 1).min(STEPS))), true, false)
}

/// [`hidden_style`] の見せ方で図形を作る
fn build_hidden(h: &[f64], source: &str, params: &eval::Params, plot: &equation::Plot, ctx: &Ctx) -> Result<Built, String> {
    let space = ctx.space;
    let mode = h[0] as u32;
    let count = (h.get(1).copied().unwrap_or(5.0) as usize).clamp(1, 16);
    // 座標 k の範囲（指定が無ければ断面の値だけ）
    let range_of = |k: usize| match (h.get(2 + 2 * k), h.get(3 + 2 * k)) {
        (Some(&a), Some(&b)) if !a.is_nan() && !b.is_nan() => (a.min(b), a.max(b)),
        _ => {
            let v = space.slice.get(k).copied().unwrap_or(0.0);
            (v, v)
        }
    };
    let dom = ctx.dom;
    // 式が使っている、表示していない座標
    let used = plot.used_params();
    let hidden: Vec<usize> =
        (0..space.dims).filter(|k| !space.axes.contains(k) && used.contains(&equation::coord_name(*k))).collect();
    // 式ごとの見せ方を、次元の設定の「範囲で重ねる」より優先する（その座標は断面の値として扱う。重ねると、値を変えても同じ立体になる）
    let mut own = space.clone();
    for &k in &hidden {
        if let Some(r) = own.ranges.get_mut(k) {
            *r = None;
        }
    }
    match mode {
        // 影: 世界の見方で、奥行きの座標を消去する。世界の見方が無ければ、範囲で重ねる
        7 => {
            let Some(shaded) = own.shaded(&range_of) else {
                return Err("この見方では射影を描けません".into());
            };
            let p = equation::compile_with(source, params, &shaded)?;
            build(&p, &Ctx { space: &shaded, ..ctx.clone() })
        }
        // 範囲で重ねる: 式ごとの範囲で、通る領域（立体）を描く。範囲が 1 点の座標は断面
        4 => {
            for &k in &hidden {
                let (a, b) = range_of(k);
                if a < b {
                    own.ranges[k] = Some((a, b));
                } else {
                    own.slice[k] = a;
                }
            }
            let p = equation::compile_with(source, params, &own)?;
            build(&p, &Ctx { space: &own, ..ctx.clone() })
        }
        1 => {
            if hidden.is_empty() {
                return build(plot, ctx);
            }
            // 1 つ目の座標は、図形のある範囲だけを等分する（球 x² + y² + z² + w² = 4 を −5 ≤ w ≤ 5 で等分すると、w = 0 の 1 枚しか残らない）
            let filled = filled_layers(source, params, &own, hidden[0], range_of(hidden[0]), dom);
            // 座標ごとの値の数（全部の組み合わせが上限を超えないように減らす。範囲が 1 点の座標は動かないので数えない）
            let moving = hidden.iter().filter(|&&k| range_of(k).0 < range_of(k).1).count().max(1);
            let mut per = count.max(2);
            while per > 2 && per.pow(moving as u32) > MAX_HIDDEN_LAYERS {
                per -= 1;
            }
            let values: Vec<Vec<f64>> = hidden
                .iter()
                .map(|&k| {
                    let (a, b) = if k == hidden[0] { filled.0 } else { range_of(k) };
                    if a == b {
                        vec![a]
                    } else if k == hidden[0] && filled.1 {
                        // 端では点につぶれるので、等分した区間の真ん中で（0 からの片側だけなら、0 から）
                        let from = if filled.2 { 0.0 } else { 0.5 };
                        (0..per).map(|i| a + (b - a) * (i as f64 + from) / per as f64).collect()
                    } else {
                        (0..per).map(|i| a + (b - a) * i as f64 / (per - 1) as f64).collect()
                    }
                })
                .collect();
            let total: usize = values.iter().map(Vec::len).product();
            if total > MAX_HIDDEN_LAYERS {
                return Err(format!("等値面が多すぎます（{MAX_HIDDEN_LAYERS} 枚まで）"));
            }
            let mut meshes = Vec::with_capacity(total);
            let mut curve = None;
            let mut kind = String::new();
            for idx in 0..total {
                let mut sp = own.clone();
                let mut rest = idx;
                for (j, &k) in hidden.iter().enumerate() {
                    sp.slice[k] = values[j][rest % values[j].len()];
                    rest /= values[j].len();
                }
                let first = sp.slice[hidden[0]];
                let p = equation::compile_with(source, params, &sp)?;
                let ctx2 = Ctx { space: &sp, ..ctx.clone() };
                let b = build(&p, &ctx2)?.settle();
                // 点・線につぶれた切り口（w = x² + y² + z² の w = 0）は、面の切り口があれば描かない
                match curve {
                    Some(false) if b.curve => continue,
                    Some(true) if !b.curve => meshes.clear(),
                    _ => {}
                }
                curve = Some(b.curve);
                kind = b.kind.clone();
                let mut m = match &b.shape {
                    Some(sh) => mesh::project(sh, &ctx.view, dom),
                    None => b.inner,
                };
                let verts = m.positions.len() / 3;
                m.complex = (0..verts).flat_map(|_| [first as f32, 0.0, 0.0]).collect();
                // 自分の頂点を持つ粗い版（陰関数。動かしている間に描く）にも同じ値を付ける（付けないと、動かすと色が変わる）
                if let Some(l) = m.lod_mesh.as_deref_mut() {
                    l.complex = (0..l.positions.len() / 3).flat_map(|_| [first as f32, 0.0, 0.0]).collect();
                }
                meshes.push(m);
            }
            let curve = curve.unwrap_or(false);
            let drawn = meshes.len();
            let name = equation::coord_name(hidden[0]);
            Ok(Built {
                inner: mesh::merge(meshes, curve),
                curve,
                kind: format!("{kind}（{}{name} で {drawn} 枚）", if filled.2 { "±" } else { "" }),
                value_range: Some(filled.0),
                ..Default::default()
            })
        }
        2 | 3 => {
            let (f, k) = equation::hidden_field(source, params, space)?;
            let name = numbered::shown(k);
            // 色の範囲: 式の範囲の欄。欄が 1 点（書いていない）・無限（制限なし）なら、設定の箱の全体の値の 1 %〜99 %（2.6）
            let paint = |f: &eval::Program| match range_of(k) {
                (a, b) if a < b && a.is_finite() && b.is_finite() => (a, b),
                _ => scalar_range(f, ctx.home),
            };
            // 2D: 断面（縦の座標 = 位置 c）の上の値の塗り（文書 10 の SL3）。色の範囲は 3D と同じ
            if ctx.flat {
                return Ok(value_paint(&f, ctx, || paint(&f), format!("{name} の値の断面の塗り"), || value_gpu(&f, None, space)));
            }
            if mode == 2 {
                // 平面は平らなので、陽関数の細かさの半分で足りる（色は頂点の間でなめらかに補間される）。
                // 陽関数の細かさ（既定 150）のままだと、各軸 3 枚で三角形が 40 万個を超えて重かった
                let n = (ctx.resolution / 2).clamp(16, 100);
                let mut m = mesh::Mesh::default();
                for axis in 0..3 {
                    let (ua, va) = equation::others(axis);
                    for i in 0..count {
                        let pos = dom.lo[axis] + (dom.hi[axis] - dom.lo[axis]) * (i + 1) as f64 / (count + 1) as f64;
                        plane_by_value(&mut m, &f, dom, axis, ua, va, pos, n);
                    }
                }
                Ok(Built {
                    inner: m,
                    kind: format!("{name} の値で断面を塗り分け（{} 枚）", 3 * count),
                    value_range: Some(paint(&f)),
                    ..Default::default()
                })
            } else {
                let n = ctx.implicit_resolution.clamp(24, 96);
                // 値が複素数になる式（w = (x + i y)² + z など）は、実部・虚部の組で返し、色を偏角にする
                if system::is_complex_valued(&f, dom) {
                    let (vals, q) = complex_volume(&f, dom, n, clip_volume::Mask::of(ctx.space).as_ref());
                    return Ok(Built {
                        kind: format!("{name} の値の伝達関数（複素数。色は偏角、{n}³）"),
                        value_range: Some((0.0, q)),
                        volume: Some((vals, n)),
                        ..Default::default()
                    });
                }
                let (vals, volume_edge, volume_box) = field_grid(&f, dom, n, clip_volume::Mask::of(ctx.space).as_ref());
                Ok(Built {
                    kind: format!("{name} の値の伝達関数（{n}³）"),
                    value_range: Some(paint(&f)),
                    volume: Some((vals, n)),
                    volume_edge,
                    volume_box,
                    ..Default::default()
                })
            }
        }
        // 陰関数の F の値の伝達関数: F(x, y, z) = 0 の F（左辺 − 右辺）の値を格子で返す。表示していない座標は断面の値。
        // 色の範囲は |F| の 9 割の点が入る値 q での [−q, q]（F の大きさは式によって桁が違うので、表示範囲の中の分布から決める。
        // 最大にすると、遠くの大きな値に引っぱられて 0 の近くが 1 色になる）
        5 => {
            // 表示していない座標は断面の値（次元の設定の「範囲で重ねる」より優先。重ねた立体の G ではなく F を見たいので）。
            // 2D は切り口にせず 3 次元の F のまま作り、断面の位置で値を計算する（下）
            let mut own = own;
            own.flat_slice = false;
            own.flat_pos = 0.0;
            let compiled = equation::compile_with(source, params, &own)?;
            let equation::Plot::Implicit { prog, gpu, .. } = &compiled else {
                return Err("F の値の伝達関数は、陰関数 F(x, y, z) = 0 のときだけ使えます".into());
            };
            // 2D: 断面の上の F の値の塗り（文書 10 の SL3。3 重積分の図も。領域の外は F が定義されないので塗らない）。
            // 色の範囲は 3D と同じ決め方（|F| の 9 割の値 q で [−q, q]）を、設定の箱の全体の粗い格子で
            if ctx.flat {
                let range = || {
                    let q = abs_quantile(prog, ctx.home);
                    (-q, q)
                };
                return Ok(value_paint(prog, ctx, range, "陰関数の F の値の断面の塗り".into(), || value_gpu(prog, gpu.as_deref(), &own)));
            }
            let n = ctx.implicit_resolution.clamp(24, 128);
            // 値が複素数の陰関数: 実部・虚部の組で返し、色を偏角、不透明度を |F| で決める（|F| の範囲は [0, q]）
            if system::is_complex_valued(prog, dom) {
                let (vals, q) = complex_volume(prog, dom, n, clip_volume::Mask::of(ctx.space).as_ref());
                return Ok(Built {
                    kind: format!("複素数の陰関数の F の値の伝達関数（色は偏角、{n}³）"),
                    value_range: Some((0.0, q)),
                    volume: Some((vals, n)),
                    ..Default::default()
                });
            }
            let (vals, volume_edge, volume_box) = field_grid(prog, dom, n, clip_volume::Mask::of(ctx.space).as_ref());
            let mut mags: Vec<f32> = vals.iter().filter(|v| v.is_finite()).map(|v| v.abs()).collect();
            let q = if mags.is_empty() {
                1.0
            } else {
                let i = (mags.len() * 9 / 10).min(mags.len() - 1);
                let (_, q, _) = mags.select_nth_unstable_by(i, |a, b| a.total_cmp(b));
                if *q > 0.0 { *q as f64 } else { 1.0 }
            };
            // 値の符号がどこでも同じなら、使わない側の色を取っておかない
            let (neg, pos) = (vals.iter().any(|v| *v < 0.0), vals.iter().any(|v| *v > 0.0));
            Ok(Built {
                kind: format!("陰関数の F の値の伝達関数（{n}³）"),
                value_range: Some((if neg || !pos { -q } else { 0.0 }, if pos || !neg { q } else { 0.0 })),
                volume: Some((vals, n)),
                volume_edge,
                volume_box,
                ..Default::default()
            })
        }
        _ => build(plot, ctx),
    }
}

/// 表示範囲の格子での `f` の値を、実部・虚部の組（長さ 2n³。描画側はこの長さで複素数と見分ける）と、
/// |f| の 9 割の点が入る値 q（不透明度の目安。値の大きさは式によって桁が違うので、分布から決める）にする
fn complex_volume(f: &eval::Program, dom: mesh::Domain, n: usize, mask: Option<&clip_volume::Mask>) -> (Vec<f32>, f64) {
    let vals = grid_masked(f, dom, n, mask);
    let mut mags: Vec<f64> = vals.iter().filter(|v| v.re.is_finite() && v.im.is_finite()).map(|v| v.norm()).collect();
    let q = if mags.is_empty() {
        1.0
    } else {
        let i = (mags.len() * 9 / 10).min(mags.len() - 1);
        let (_, q, _) = mags.select_nth_unstable_by(i, |a, b| a.total_cmp(b));
        if *q > 0.0 { *q } else { 1.0 }
    };
    (vals.into_iter().flat_map(|v| [v.re as f32, v.im as f32]).collect(), q)
}

/// 不等式の領域の霧の格子の値: G を、境目 G = 0 までの距離の見積もり G / |∇G|（表示範囲の座標の長さ）にする。
/// 描画側は、この値の符号で中身か外か、大きさで境目に近いかが分かる（G の大きさは式によって桁が違うので、そのままでは境目の幅を決められない。
/// 描画側で勾配を求めると、歩くたびにテクスチャを 6 回多く読むので重い）。勾配は中心差分（端では片側）。
/// 勾配が 0 の所は、境目から遠いとみなす（符号だけ残す）
fn region_distance(g: &[f32], dom: mesh::Domain, n: usize) -> Vec<f32> {
    let h: Vec<f64> = (0..3).map(|a| (dom.hi[a] - dom.lo[a]) / (n - 1) as f64).collect();
    let idx = |x: usize, y: usize, z: usize| (z * n + y) * n + x;
    let mut out = vec![f32::NAN; g.len()];
    for z in 0..n {
        for y in 0..n {
            for x in 0..n {
                let v = g[idx(x, y, z)];
                if v.is_nan() {
                    continue;
                }
                let p = [x, y, z];
                let mut grad2 = 0.0f64;
                for a in 0..3 {
                    let (mut lo, mut hi) = (p, p);
                    lo[a] = p[a].saturating_sub(1);
                    hi[a] = (p[a] + 1).min(n - 1);
                    let (gl, gh) = (g[idx(lo[0], lo[1], lo[2])], g[idx(hi[0], hi[1], hi[2])]);
                    // 隣が定義されない所は、自分の値で代える（片側の差分）
                    let gl = if gl.is_nan() { v } else { gl } as f64;
                    let gh = if gh.is_nan() { v } else { gh } as f64;
                    let d = (gh - gl) / (h[a] * (hi[a] - lo[a]).max(1) as f64);
                    grad2 += d * d;
                }
                let gl = grad2.sqrt();
                out[idx(x, y, z)] = if gl > 0.0 && gl.is_finite() {
                    (v as f64 / gl) as f32
                } else if v <= 0.0 {
                    -1e4
                } else {
                    1e4
                };
            }
        }
    }
    out
}

/// 値の格子・縁までの距離（[`edge_distance`]）・格子の箱。値のある所が箱の一部だけ（積分する領域など）なら、そこを囲む箱で
/// 格子を取り直す（同じ点の数で、領域の大きさに合った細かさになる）。箱が表示範囲のままなら空
/// `mask`（式で決めた表示範囲）があれば、その形の外は値の無い所にする
fn field_grid(f: &eval::Program, dom: mesh::Domain, n: usize, mask: Option<&clip_volume::Mask>) -> (Vec<f32>, Vec<f32>, Vec<f64>) {
    let whole = dom;
    let dom = mask.map_or(dom, |m| m.bounds(dom, n));
    let ends = |d: mesh::Domain| -> Vec<f64> { if d.lo == whole.lo && d.hi == whole.hi { Vec::new() } else { (0..3).flat_map(|a| [d.lo[a], d.hi[a]]).collect() } };
    let vals = grid_real(f, dom, n, mask);
    let edge = edge_distance(f, dom, n, &vals, mask);
    if edge.is_empty() {
        return (vals, edge, ends(dom));
    }
    let (mut lo, mut hi) = ([n; 3], [0usize; 3]);
    for (i, v) in vals.iter().enumerate() {
        if v.is_finite() {
            for (a, k) in [i % n, i / n % n, i / n / n].into_iter().enumerate() {
                lo[a] = lo[a].min(k);
                hi[a] = hi[a].max(k);
            }
        }
    }
    let mut sub = dom;
    for a in 0..3 {
        let at = |k: usize| dom.lo[a] + (dom.hi[a] - dom.lo[a]) * k as f64 / (n - 1) as f64;
        sub.lo[a] = at(lo[a].saturating_sub(1));
        sub.hi[a] = at((hi[a] + 1).min(n - 1));
    }
    // ほとんど同じ箱なら、取り直さない
    let share: f64 = (0..3).map(|a| (sub.hi[a] - sub.lo[a]) / (dom.hi[a] - dom.lo[a])).product();
    if share > 0.7 {
        return (vals, edge, ends(dom));
    }
    let vals = grid_real(f, sub, n, mask);
    let edge = edge_distance(f, sub, n, &vals, mask);
    (vals, edge, ends(sub))
}

/// 格子の点から、`f` の値がある所とない所の境目までの、符号つきの距離（負なら値がある側。格子の 1.5 マスで頭打ち）。
/// 積分する領域・根号の中が負の所などの縁を、格子の段々でなく本当の位置に描くためのもの。どこでも値がある・どこにも無いなら空。
///
/// 値の有無が入れ替わる格子の辺ごとに、入れ替わる位置を二分法で求める。点から 3 つの軸の向きに測った、境目までの長さ
/// a, b, c から、その 3 点を通る平面までの距離 1/√(1/a² + 1/b² + 1/c²) にする（境目が平面なら正確）
fn edge_distance(f: &eval::Program, dom: mesh::Domain, n: usize, vals: &[f32], mask: Option<&clip_volume::Mask>) -> Vec<f32> {
    let there = |i: usize| vals[i].is_finite();
    let first = there(0);
    if (0..vals.len()).all(|i| there(i) == first) {
        return Vec::new();
    }
    let h: [f64; 3] = std::array::from_fn(|a| (dom.hi[a] - dom.lo[a]) / (n - 1) as f64);
    let step = [1, n, n * n];
    let at = |i: usize| [i % n, i / n % n, i / n / n];
    // 入れ替わる辺（値がある側の点・軸・向き）
    let mut edges: Vec<(usize, usize, bool)> = Vec::new();
    for i in 0..vals.len() {
        let q = at(i);
        for a in 0..3 {
            if q[a] + 1 < n && there(i) != there(i + step[a]) {
                edges.push(if there(i) { (i, a, true) } else { (i + step[a], a, false) });
            }
        }
    }
    let mut range = vec![(0.0f64, 1.0f64); edges.len()];
    let mut cols: [Vec<f64>; 3] = std::array::from_fn(|_| vec![0.0; edges.len()]);
    let mut out = vec![num_complex::Complex64::new(0.0, 0.0); edges.len()];
    for _ in 0..12 {
        for (k, &(i, a, up)) in edges.iter().enumerate() {
            let q = at(i);
            for b in 0..3 {
                cols[b][k] = dom.lo[b] + (dom.hi[b] - dom.lo[b]) * q[b] as f64 / (n - 1) as f64;
            }
            let t = (range[k].0 + range[k].1) / 2.0;
            cols[a][k] += if up { t * h[a] } else { -t * h[a] };
        }
        match mask {
            Some(m) => out = m.eval(f, &cols),
            None => f.eval_batch(&[&cols[0], &cols[1], &cols[2]], &mut out),
        }
        for (r, v) in range.iter_mut().zip(&out) {
            let t = (r.0 + r.1) / 2.0;
            if eval::as_real(*v).is_finite() { r.0 = t } else { r.1 = t }
        }
    }
    // 点ごと・軸ごとの、最も近い入れ替わりまでの長さ
    let mut near = vec![[f64::INFINITY; 3]; vals.len()];
    for (&(i, a, up), r) in edges.iter().zip(&range) {
        let t = (r.0 + r.1) / 2.0;
        let j = if up { i + step[a] } else { i - step[a] };
        near[i][a] = near[i][a].min(t * h[a]);
        near[j][a] = near[j][a].min((1.0 - t) * h[a]);
    }
    let far = 1.5 * h.iter().fold(0.0f64, |m, v| m.max(*v));
    near.iter()
        .enumerate()
        .map(|(i, d)| {
            let s: f64 = d.iter().map(|v| 1.0 / (v * v).max(1e-300)).sum();
            let v = if s > 0.0 { (1.0 / s.sqrt()).min(far) } else { far };
            (if there(i) { -v } else { v }) as f32
        })
        .collect()
}

/// 表示範囲の格子（1 辺 `n` 点。x が最も速く変わる）での `f` の値（実部）
fn grid_values(f: &eval::Program, dom: mesh::Domain, n: usize) -> Vec<f32> {
    grid_complex(f, dom, n).into_iter().map(|v| eval::as_real(v) as f32).collect()
}

/// 値の塗りの色の範囲を決める格子の 1 辺の点の数（文書 10 の 2.6）
const VALUE_RANGE_N: usize = 32;

/// 値の塗りの色の範囲（文書 10 の 2.6・D3）: 箱 `home`（設定の箱）の 32³ の格子の、定義される値の 1 %・99 % の所。
/// 断面の位置・画面の範囲によらない。全部同じ値なら ±1 広げる。定義される所が無ければ [0, 1]
fn scalar_range(f: &eval::Program, home: mesh::Domain) -> (f64, f64) {
    scalar_stats(f, home).0
}

/// [`scalar_range`] と、同じ格子の定義される値の符号（文書 22 の RC9・D9）: 99 % 以上が正（> 0）なら 1、負（< 0）なら −1、ほかは 0。
/// 符号がどこでも同じ 3 変数の関数は、画面が不透明度の形の既定を「|値| が大きいほど濃い」にする（範囲の外の塊が端の色で濃く見えるように）
fn scalar_stats(f: &eval::Program, home: mesh::Domain) -> ((f64, f64), i8) {
    let key = range_key("range", f, home);
    let skey = range_key("sign", f, home);
    if let (Some(r), Some((s, _))) = (range_cached(&key), range_cached(&skey)) {
        return (r, s as i8);
    }
    let (r, s) = scalar_stats_uncached(f, home);
    range_store(key, r);
    range_store(skey, (s as f64, s as f64));
    (r, s)
}

thread_local! {
    /// 値の塗りの色の範囲の覚え（文書 10 の SL3）。範囲は c によらないので、断面を動かすたびに 32³ を計算し直さない。
    /// 鍵は式（コンパイル済みの命令列。パラメータの値を含む）と設定の箱。新しい順に 8 個まで
    static VALUE_RANGES: std::cell::RefCell<Vec<(String, (f64, f64))>> = const { std::cell::RefCell::new(Vec::new()) };
}

fn range_key(what: &str, f: &eval::Program, home: mesh::Domain) -> String {
    format!("{what}|{:?}|{:?}|{f:?}", home.lo, home.hi)
}

fn range_cached(key: &str) -> Option<(f64, f64)> {
    VALUE_RANGES.with(|c| c.borrow().iter().find(|(k, _)| k == key).map(|&(_, r)| r))
}

fn range_store(key: String, r: (f64, f64)) {
    VALUE_RANGES.with(|c| {
        let mut c = c.borrow_mut();
        c.retain(|(k, _)| *k != key);
        c.insert(0, (key, r));
        c.truncate(8);
    });
}

fn scalar_stats_uncached(f: &eval::Program, home: mesh::Domain) -> ((f64, f64), i8) {
    let grid: Vec<f64> = grid_complex(f, home, VALUE_RANGE_N).into_iter().map(eval::as_real).collect();
    let mut v: Vec<f64> = grid.iter().copied().filter(|v| v.is_finite()).collect();
    if v.is_empty() {
        return ((0.0, 1.0), 0);
    }
    v.sort_by(f64::total_cmp);
    let at = |q: f64| v[((v.len() - 1) as f64 * q).round() as usize];
    let (lo, hi) = (at(0.01), at(0.99));
    let (lo, hi) = lone_peaks(f, home, &grid, at(0.5), (lo, hi));
    let range = if lo < hi { (lo, hi) } else { (lo - 1.0, hi + 1.0) };
    (range, one_sign(&v))
}

/// ほとんどの所で値が変わらず、狭い所にだけ山・谷がある式（$e^{-(x^2+y^2+z^2)}$ など）は、1 %〜99 % の範囲に山の頂上が入らない
/// （上の端が 0.004 になり、山の中が 1 色に見える）。そのときは、範囲を頂上・底まで広げる。
/// 近づくほど大きくなる所（極）・箱の縁で一番大きい式は、1 色の帯に値が詰まって読めなくなるので、広げない
fn lone_peaks(f: &eval::Program, home: mesh::Domain, grid: &[f64], base: f64, (lo, hi): (f64, f64)) -> (f64, f64) {
    let n = VALUE_RANGE_N;
    let step: [f64; 3] = std::array::from_fn(|a| (home.hi[a] - home.lo[a]) / (n - 1) as f64);
    // 格子の一番の点から、歩幅を半分ずつにして登る。頂上に着かずに伸び続けるなら None
    let climb = |sign: f64| -> Option<f64> {
        let (k, mut best) = grid.iter().enumerate().filter(|(_, v)| v.is_finite()).map(|(k, v)| (k, sign * v)).max_by(|a, b| a.1.total_cmp(&b.1))?;
        let at = [k % n, k / n % n, k / n / n];
        if at.iter().any(|&i| i == 0 || i == n - 1) {
            return None;
        }
        let mut p: [f64; 3] = std::array::from_fn(|a| home.lo[a] + step[a] * at[a] as f64);
        for round in 1..=16 {
            let h = 0.5f64.powi(round);
            for _ in 0..4 {
                let mut cols: [Vec<f64>; 3] = Default::default();
                for k in 0..27 {
                    for (a, c) in cols.iter_mut().enumerate() {
                        c.push(p[a] + h * step[a] * (k / [1, 3, 9][a] % 3) as f64 - h * step[a]);
                    }
                }
                let mut out = vec![num_complex::Complex64::new(0.0, 0.0); 27];
                f.eval_batch(&[&cols[0], &cols[1], &cols[2]], &mut out);
                let Some((k, v)) = out.into_iter().map(|v| sign * eval::as_real(v)).enumerate().filter(|(_, v)| !v.is_nan()).max_by(|a, b| a.1.total_cmp(&b.1)) else { return None };
                if !(v > best) {
                    break;
                }
                best = v;
                p = std::array::from_fn(|a| cols[a][k]);
            }
        }
        // 頂上のごく近く（歩幅の 256 分の 1）でも、ほとんど同じ値か（極なら、桁違いに小さい）
        let mut near: [Vec<f64>; 3] = Default::default();
        for k in 0..6 {
            for (a, c) in near.iter_mut().enumerate() {
                let d = if k / 2 == a { step[a] / 256.0 } else { 0.0 };
                c.push(p[a] + if k % 2 == 0 { d } else { -d });
            }
        }
        let mut out = vec![num_complex::Complex64::new(0.0, 0.0); 6];
        f.eval_batch(&[&near[0], &near[1], &near[2]], &mut out);
        let round = out.into_iter().map(|v| sign * eval::as_real(v)).filter(|v| v.is_finite()).all(|v| best - v <= 0.02 * (best - sign * base).abs());
        (best.is_finite() && round).then_some(sign * best)
    };
    let (top, bottom) = (climb(1.0), climb(-1.0));
    let whole = top.unwrap_or(hi).max(hi) - bottom.unwrap_or(lo).min(lo);
    let flat = grid.iter().filter(|v| (**v - base).abs() <= 1e-3 * whole).count();
    if whole <= 2.0 * (hi - lo) || 2 * flat < grid.len() {
        return (lo, hi);
    }
    // 山だけの式の低いほうの端は、まわりの値（ほとんどの所の値）のまま
    let seen = |v: Option<f64>, end: f64| v.filter(|v| (v - base).abs() > 1e-3 * whole).unwrap_or(end);
    (seen(bottom, lo).min(lo), seen(top, hi).max(hi))
}

/// 値の 99 % 以上が正なら 1、負なら −1、ほかは 0（文書 22 の RC9）
fn one_sign(v: &[f64]) -> i8 {
    let pos = v.iter().filter(|&&x| x > 0.0).count();
    let neg = v.iter().filter(|&&x| x < 0.0).count();
    let need = v.len() as f64 * 0.99;
    if pos as f64 >= need {
        1
    } else if neg as f64 >= need {
        -1
    } else {
        0
    }
}

/// 陰関数の F の値の色の範囲の q（[−q, q]）: 箱 `home` の 32³ の格子の |F| の 9 割の点が入る値（見せ方 5 の 3D と同じ決め方）。無ければ 1
fn abs_quantile(f: &eval::Program, home: mesh::Domain) -> f64 {
    let key = range_key("abs", f, home);
    if let Some((q, _)) = range_cached(&key) {
        return q;
    }
    let q = abs_quantile_uncached(f, home);
    range_store(key, (q, q));
    q
}

fn abs_quantile_uncached(f: &eval::Program, home: mesh::Domain) -> f64 {
    let mut mags: Vec<f64> = grid_complex(f, home, VALUE_RANGE_N).into_iter().map(eval::as_real).filter(|v| v.is_finite()).map(f64::abs).collect();
    if mags.is_empty() {
        return 1.0;
    }
    let i = (mags.len() * 9 / 10).min(mags.len() - 1);
    let (_, q, _) = mags.select_nth_unstable_by(i, |a, b| a.total_cmp(b));
    if *q > 0.0 { *q } else { 1.0 }
}

/// 2D の値の塗り（文書 10 の SL3）: 断面「縦の座標 = 位置 c」の上の `f`（変数は表示中の 3 つの座標）の値で、計算する範囲を塗る。
/// 色の範囲 `range` は設定の箱の全体で決めたもの（c・画面の範囲によらない）。
/// `gpu` は同じ値を画素ごとに塗る式（SL4。[`value_gpu`]。c は uniform の uPos で渡すので、GLSL は c によらない）。無ければメッシュだけ。
/// ためた格子の頼み（SL5。[`slice_volume`]）なら、メッシュ・色の範囲・GLSL は作らず、設定の箱の格子の値だけを返す
fn value_paint(f: &eval::Program, ctx: &Ctx, range: impl FnOnce() -> (f64, f64), kind: String, gpu: impl FnOnce() -> Result<gpu2d::Scene2d, String>) -> Built {
    if let Some((n, z0, z1)) = ctx.volume {
        return Built { slice_volume: Some(slice_volume_grid(f, ctx.home, n, z0, z1)), value_paint: true, uses_vertical: true, kind, ..Default::default() };
    }
    let (gpu2d, gpu3d_off) = match gpu() {
        Ok(g) => (Some(g), None),
        Err(e) => (None, Some(e)),
    };
    Built {
        inner: mesh::value_plane(f, ctx.dom, ctx.resolution, ctx.paint_pos),
        value_range: Some(range()),
        value_paint: true,
        uses_vertical: true,
        kind,
        gpu2d,
        gpu3d_off,
        ..Default::default()
    }
}

/// 値の塗りを画素ごとに描く式（文書 10 の SL4）。`gpu` があれば元の座標の式（回転・断面・パラメータを uniform で渡す）、
/// 無ければ表示中の座標の式 `prog`（パラメータは畳み込み。縦の座標は uniform の uPos）。
/// 場合分けが 1 つだけの式（3 重積分の図 `cases(f, 領域)`）は、値 f と領域の不等式に分ける（不等式の中だけ塗る）。
/// GLSL に移せなければ、その理由
fn value_gpu(prog: &eval::Program, gpu: Option<&equation::GpuImplicit>, space: &equation::Space) -> Result<gpu2d::Scene2d, String> {
    let split = |p: &eval::Program| p.single_case().unwrap_or_else(|| (p.clone(), Vec::new(), Vec::new()));
    let folded = || {
        let (v, cuts, strict) = split(prog);
        gpu2d::value_scene(&v, &cuts, &strict)
    };
    match gpu {
        Some(g) => {
            let (v, cuts, strict) = split(&g.prog);
            gpu2d::value_scene_affine(&v, &cuts, &strict, g.dims, g.params.len()).map(|s| with_affine(s, space, &g.params)).or_else(|_| folded())
        }
        None => folded(),
    }
}

/// 表示範囲の格子（1 辺 `n` 点。x が最も速く変わる）での `f` の値
fn grid_complex(f: &eval::Program, dom: mesh::Domain, n: usize) -> Vec<num_complex::Complex64> {
    let cols = grid_points(dom, n);
    let mut out = vec![num_complex::Complex64::new(0.0, 0.0); n * n * n];
    f.eval_batch(&[&cols[0], &cols[1], &cols[2]], &mut out);
    out
}

/// 表示範囲の格子の点（座標ごとの列。x が最も速く変わる）
fn grid_points(dom: mesh::Domain, n: usize) -> [Vec<f64>; 3] {
    let at = |a: usize, i: usize| dom.lo[a] + (dom.hi[a] - dom.lo[a]) * i as f64 / (n - 1) as f64;
    let mut cols: [Vec<f64>; 3] = Default::default();
    for z in 0..n {
        for y in 0..n {
            for x in 0..n {
                cols[0].push(at(0, x));
                cols[1].push(at(1, y));
                cols[2].push(at(2, z));
            }
        }
    }
    cols
}

/// [`grid_complex`] の、式で決めた表示範囲の外を値の無い所（NaN）にしたもの（外の点では計算しない）
fn grid_masked(f: &eval::Program, dom: mesh::Domain, n: usize, mask: Option<&clip_volume::Mask>) -> Vec<num_complex::Complex64> {
    match mask {
        Some(m) => m.eval(f, &grid_points(dom, n)),
        None => grid_complex(f, dom, n),
    }
}

/// [`grid_masked`] の実部
fn grid_real(f: &eval::Program, dom: mesh::Domain, n: usize, mask: Option<&clip_volume::Mask>) -> Vec<f32> {
    grid_masked(f, dom, n, mask).into_iter().map(|v| eval::as_real(v) as f32).collect()
}

/// 平面「`axis` 番目の座標 = `pos`」を `n × n` マスに分け、頂点ごとの式 `f` の値を complex の 1 つ目に入れて `m` に足す。
/// 値が有限でない頂点のあるマスは描かない
#[allow(clippy::too_many_arguments)]
fn plane_by_value(m: &mut mesh::Mesh, f: &eval::Program, dom: mesh::Domain, axis: usize, ua: usize, va: usize, pos: f64, n: usize) {
    let w = n + 1;
    let mut cols: [Vec<f64>; 3] = [vec![pos; w * w], vec![pos; w * w], vec![pos; w * w]];
    for j in 0..w {
        for i in 0..w {
            cols[ua][j * w + i] = dom.lo[ua] + (dom.hi[ua] - dom.lo[ua]) * i as f64 / n as f64;
            cols[va][j * w + i] = dom.lo[va] + (dom.hi[va] - dom.lo[va]) * j as f64 / n as f64;
        }
    }
    let mut out = vec![num_complex::Complex64::new(0.0, 0.0); w * w];
    f.eval_batch(&[&cols[0], &cols[1], &cols[2]], &mut out);
    let vals: Vec<f64> = out.into_iter().map(eval::as_real).collect();
    let base = (m.positions.len() / 3) as u32;
    let mut nrm = [0.0f32; 3];
    nrm[axis] = 1.0;
    for k in 0..w * w {
        m.positions.extend(origin::p32([cols[0][k], cols[1][k], cols[2][k]]));
        // 平面に垂直な向きの格子線は引かない（平面が格子線の位置にあると、面全体が点々の線になる）
        let mut g = origin::p32([cols[0][k], cols[1][k], cols[2][k]]);
        g[axis] = mesh::NO_GRID;
        m.grid_coords.extend(g);
        m.normals.extend(nrm);
        m.complex.extend([vals[k] as f32, 0.0, 0.0]);
    }
    for j in 0..n {
        for i in 0..n {
            let (a, b, c, d) = (j * w + i, j * w + i + 1, (j + 1) * w + i, (j + 1) * w + i + 1);
            if [a, b, c, d].iter().all(|&q| vals[q].is_finite()) {
                let id = |q: usize| base + q as u32;
                m.indices.extend([id(a), id(b), id(d), id(a), id(d), id(c)]);
            }
        }
    }
}

// ---- 流れの絵（LIC・FTLE・吸引域）の画像を、横の帯に分けていくつかの Worker で計算する（文書 4 の B8） ----
// 使い方（Worker 側。どれも flow_style などをいつもどおり呼んでから plot(…)）:
// 担当の Worker は raster_mode_plan(前の計画) → plot(…) → take_raster_out() で計画を受け取る（空なら、帯に分けられない: ふつうに計算する）。
// 計画の最初の 6 つは [種類, 横の画素の数, 縦の画素の数, 1 画素の答えの数の個数, 断面の縦の座標, 状態の数]。
// 帯を計算する Worker は raster_mode_rows(行の始め, 行の終わり, 計画) → plot(…) → take_raster_out()。
// 担当の Worker は全部の帯の答えを行の順につないで raster_mode_given(計画, 答え) → plot(…) で画像を仕上げる。
// 計画・帯の行の段階の plot は図形を作らず、その結果（空のメッシュ）は捨てる

/// plot の流れの絵の段階（[`raster_mode_plan`] など。次の [`plot`] だけに効く）
enum RasterMode {
    /// ふつう: 画像を全部作る
    Normal,
    /// 計画だけを作る。`prev` は同じ式の前の計画（動かしている間は、吸引域の収束先を使い回す。空なら無し）
    Plan { prev: Vec<f64> },
    /// 計画 `plan` の、画像の行 from..to の答えだけを計算する
    Rows { from: usize, to: usize, plan: Vec<f64> },
    /// 全部の行の答え `parts`（帯の答えを行の順につないだもの）で、画像を仕上げる
    Given { plan: Vec<f64>, parts: Vec<f64> },
    /// 計画 `plan`（断面の縦の座標を書き換えたもの）の画像を全部の行で作って仕上げ、画素の値（[`raster::Raster`] の `data`）だけを返す
    /// （断面の積み重ねの 1 枚。文書 10 の SL9）
    Slice { plan: Vec<f64> },
}

thread_local! {
    static RASTER_MODE: std::cell::RefCell<RasterMode> = const { std::cell::RefCell::new(RasterMode::Normal) };
    /// 計画・帯の行の段階の結果（[`take_raster_out`]）
    static RASTER_OUT: std::cell::RefCell<Vec<f64>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// 次の [`plot`] では、流れの絵の計画だけを作る（[`take_raster_out`] で受け取る）。`prev` は同じ式の前の計画（無ければ空）。
/// 動かしている間（`PLOT_NO_REFINE`）の吸引域は、前の計画の行き先を今の式の平衡点へ直して使い回す（1 段目を飛ばす。B8 の 3）
#[wasm_bindgen]
pub fn raster_mode_plan(prev: Vec<f64>) {
    RASTER_MODE.with(|m| *m.borrow_mut() = RasterMode::Plan { prev });
}

/// 次の [`plot`] では、計画 `plan` の画像を全部の行で作って仕上げ、画素の値（1 画素 2 つ）だけを [`take_raster_out`] に置く。
/// 断面の積み重ね（文書 10 の SL9）の 1 枚: 画面は計画の 5 つ目（断面の縦の座標）を書き換えて、断面ごとに頼む
#[wasm_bindgen]
pub fn raster_mode_slice(plan: Vec<f64>) {
    RASTER_MODE.with(|m| *m.borrow_mut() = RasterMode::Slice { plan });
}

/// 次の [`plot`] では、計画 `plan` の画像の行 `from..to` の答えだけを計算する（[`take_raster_out`] で受け取る）
#[wasm_bindgen]
pub fn raster_mode_rows(from: u32, to: u32, plan: Vec<f64>) {
    RASTER_MODE.with(|m| *m.borrow_mut() = RasterMode::Rows { from: from as usize, to: to as usize, plan });
}

/// 次の [`plot`] では、全部の行の答え `parts`（帯の答えを行の順につないだもの）で画像を仕上げる
#[wasm_bindgen]
pub fn raster_mode_given(plan: Vec<f64>, parts: Vec<f64>) {
    RASTER_MODE.with(|m| *m.borrow_mut() = RasterMode::Given { plan, parts });
}

/// 流れの絵の段階をふつうに戻す（途中で失敗したとき）
#[wasm_bindgen]
pub fn raster_mode_reset() {
    RASTER_MODE.with(|m| *m.borrow_mut() = RasterMode::Normal);
    RASTER_OUT.with(|o| o.borrow_mut().clear());
}

/// 計画・帯の行の段階の結果（Float64Array）を取り出す。流れの絵を作らない式・作れない式なら空
#[wasm_bindgen]
pub fn take_raster_out() -> Vec<f64> {
    RASTER_OUT.with(|o| std::mem::take(&mut *o.borrow_mut()))
}

// ---- 重い陰関数の F の計算を、いくつかの Worker に分ける ----
// 使い方（Worker 側）: field_mode_plan() → plot(…) → field_chunks() でかたまりの数を知る。
// 手伝う Worker は field_mode_chunks(a, b) → plot(…) → take_field_values()。
// 担当の Worker は全部の値をつなげて field_mode_given(値) → plot(…) でメッシュを作る。
// 計画・一部の計算のときの plot の結果（空のメッシュ）は捨てる

/// 次の [`plot`] では、F の計算の計画（かたまりの数）だけを作る
#[wasm_bindgen]
pub fn field_mode_plan() {
    mesh::set_field_mode(mesh::FieldMode::Plan);
}

/// 次の [`plot`] では、F のかたまり `from..to` の値だけを計算する
#[wasm_bindgen]
pub fn field_mode_chunks(from: u32, to: u32) {
    mesh::set_field_mode(mesh::FieldMode::Chunks(from as usize, to as usize));
}

/// 次の [`plot`] では、F の値 `values`（全部のかたまりをつなげたもの）を使ってメッシュを作る
#[wasm_bindgen]
pub fn field_mode_given(values: Vec<f32>) {
    mesh::set_field_mode(mesh::FieldMode::Given(values));
}

/// 計画の結果: かたまりの数。分けられない式（陰関数でない・陰関数が 2 つ以上）なら 0。F の計算の仕方はふつうに戻す
#[wasm_bindgen]
pub fn field_chunks() -> u32 {
    let out = mesh::take_field_out();
    if out.calls == 1 { out.chunks as u32 } else { 0 }
}

/// 一部の計算の結果（Float32Array）。F の計算の仕方はふつうに戻す
#[wasm_bindgen]
pub fn take_field_values() -> Vec<f32> {
    mesh::take_field_out().values
}

/// F の計算の仕方をふつうに戻す（途中で失敗したとき）
#[wasm_bindgen]
pub fn field_mode_reset() {
    mesh::take_field_out();
}

/// 2D 表示で、3次元に射影した形を平面に描く形にする。
/// 「切り口」なら曲面と平面（縦の座標 = `pos`）の交わりの線、「投影」なら縦の座標を 0 にした形。
/// 切り口の線の縦の座標も 0 にする（2D の頂点は、どれも縦 = 0 の平面に置く）
fn flat_finish(mut m: mesh::Mesh, curve: bool, slice: bool, pos: f64) -> mesh::Mesh {
    if slice && !curve {
        let mut s = mesh::slice_mesh(&m, origin::pos32(pos, 2));
        if pos != 0.0 {
            for z in s.positions.iter_mut().skip(2).step_by(3).filter(|z| z.is_finite()) {
                *z = 0.0;
            }
        }
        return s;
    }
    mesh::flatten(&mut m, curve);
    m
}

/// 2D の切り口の位置 `pos` が 0 でなければ、点（3 つずつ）の縦の座標を `pos` にする（座標系で移す前。座標の値の空間の切り口の平面）
fn lift_to_slice(lists: &mut [&mut Vec<f32>], pos: f64) {
    if pos == 0.0 {
        return;
    }
    for v in lists.iter_mut() {
        for z in v.iter_mut().skip(2).step_by(3).filter(|z| z.is_finite()) {
            *z = origin::pos32(pos, 2);
        }
    }
}

/// 白丸の印 `marks` のうち、表示範囲の中のものを足す。`slice` なら、縦の座標が `level`（切り口の平面）の上のものだけ
fn append_visible_holes(
    holes: &mut Vec<f32>, marks: impl IntoIterator<Item = [f64; 3]>,
    dom: mesh::Domain, flat: bool, slice: bool, level: f64, size: f64,
) {
    for mut p in marks {
        if !p.iter().all(|v| v.is_finite()) || (slice && (p[2] - level).abs() > size * 1e-9) {
            continue;
        }
        if flat {
            p[2] = 0.0;
        }
        if (0..3).all(|i| (flat && i == 2) || (dom.lo[i]..=dom.hi[i]).contains(&p[i])) {
            let p = origin::p32(p);
            if !holes.chunks_exact(3).any(|q| (0..3).all(|i| (p[i] - q[i]).abs() <= (size * 1e-7) as f32)) {
                holes.extend(p);
            }
        }
    }
}

fn line_in_axes(positions: &[f32], space: &equation::Space) -> Vec<f64> {
    let points = positions.chunks_exact(3).map(origin::abs3);
    mesh::points_in_axes(points, space.axes, &space.slice)
}

fn project_dashed(
    positions: &[f64], dims: usize, view: &mesh::View, dom: mesh::Domain, flat: bool,
) -> Vec<f32> {
    if positions.is_empty() {
        return Vec::new();
    }
    let points = positions.chunks_exact(dims).flat_map(|p| {
        let mut q = origin::p32(view.apply(p));
        if flat && q.iter().all(|v| v.is_finite()) {
            q[2] = 0.0;
        }
        q
    }).collect();
    let mut line = mesh::Mesh { positions: points, ..Default::default() };
    coords::trim_to_domain(&mut line, dom, true, flat);
    line.positions
}

fn explicit_curve_breaks(
    expr: &parser::Expr, prog: &eval::Program, names: &[String; 3], axis: usize, params: &eval::Params, dom: mesh::Domain,
) -> Vec<holes::Break> {
    let free = usize::from(axis == 0);
    let section = expr.substitute(&|name| (name == names[2]).then_some(parser::Expr::Num(0.0)));
    holes::curve(&section, &names[free], params, (dom.lo[free], dom.hi[free]), |xs| holes::curve_samples(prog, xs))
}

/// [`explicit_curve_breaks`] に、跳びの端（文書 25 の FV20。[`holes::jumps`]）を足したもの。⚙「跳びの端に ○ と ● を描く」を外した行と、
/// 点ごとの極限の曲線（1 点の値が重い）では足さない
fn explicit_curve_ends(expr: &parser::Expr, prog: &eval::Program, names: &[String; 3], axis: usize, ctx: &Ctx) -> Vec<holes::Break> {
    let (params, dom) = (&ctx.space.with_hidden(ctx.params), ctx.dom);
    let breaks = explicit_curve_breaks(expr, prog, names, axis, params, dom);
    if !ctx.jump_ends || prog.has_slow_pointwise() {
        return breaks;
    }
    let free = usize::from(axis == 0);
    let section = expr.substitute(&|name| (name == names[2]).then_some(parser::Expr::Num(0.0)));
    holes::jumps(&section, &names[free], params, (dom.lo[free], dom.hi[free]), breaks, |xs| holes::curve_samples(prog, xs))
}

/// 跳びの端の丸を、図形の ○ と ● に足す（表示範囲の中だけ）。`keep` は、条件つきの行で [左のすぐ隣, その点, 右のすぐ隣] が条件の中か
fn curve_ends(b: &mut Built, breaks: &[holes::Break], axis: usize, ctx: &Ctx, keep: impl Fn(&holes::Break) -> [bool; 3]) {
    let point = |x: f64, y: f64| if axis == 1 { [x, y, 0.0] } else { [y, x, 0.0] };
    let (mut open, mut closed) = (Vec::new(), Vec::new());
    for br in breaks.iter().filter(|br| br.ends.is_some() || br.dot) {
        let side = match keep(br) {
            [true, true, true] => None,
            [true, true, false] => Some(0),
            [false, true, true] => Some(1),
            _ => continue,
        };
        // 閉じた定義域の端にある跳び（y = 2x mod 1, 0 ≤ x ≤ 1 の x = 1）: 曲線の端は ○、離れて残るその点の値が ●
        if let Some(k) = side {
            if let (Some(ends), Some(y)) = (br.ends.filter(|e| !e[k]), br.sides[k]) {
                open.push(point(br.x, y));
                closed.extend(if ends[1 - k] { br.sides[1 - k] } else { br.value }.map(|y| point(br.x, y)));
            }
            continue;
        }
        for (y, filled) in br.sides.into_iter().flatten().zip(br.ends.into_iter().flatten()) {
            if filled { &mut closed } else { &mut open }.push(point(br.x, y));
        }
        closed.extend(br.value.filter(|_| br.dot).map(|y| point(br.x, y)));
    }
    append_visible_holes(&mut b.holes, open, ctx.dom, true, false, 0.0, ctx.size);
    append_visible_holes(&mut b.marks.0, closed, ctx.dom, true, false, 0.0, ctx.size);
    b.marks.1 = b.marks.0.clone();
    b.jump_marks = b.marks.0.len() / 3;
}

fn rotated_curve_exclusions(
    expr: &parser::Expr, prog: &eval::Program, names: &[String; 3], axis: usize, params: &eval::Params,
    dom: mesh::Domain, exclusions: &[(parser::Expr, eval::Program)], shape: Option<&mesh::NdShape>,
    space: &equation::Space, slice: bool,
) -> Vec<[f64; 3]> {
    let Some(shape) = shape.filter(|_| !exclusions.is_empty()) else { return Vec::new() };
    let names_ref = names.each_ref().map(String::as_str);
    let local: Vec<_> = exclusions.iter().filter_map(|(e, _)| {
        let p = eval::Program::compile_with(e, &names_ref, params).ok()?;
        (slice || !p.uses_var_index(2)).then(|| (e.clone(), p))
    }).collect();
    let positions = shape.points.chunks_exact(shape.dims)
        .flat_map(|p| origin::p32(space.axes.map(|a| p[a]))).collect();
    let local_mesh = mesh::Mesh { positions, ..Default::default() };
    let (crossings, _, all) = mark_excluded(&local_mesh, true, local.iter().map(|(_, p)| p));
    if all {
        return Vec::new();
    }
    let mut marks = holes::curve_exclusions(expr, prog, names, axis, params, dom, &local, slice);
    marks.extend(crossings.chunks_exact(3).map(origin::abs3));
    marks
}

/// 図形を作るのに使う設定
#[derive(Clone)]
struct Ctx<'a> {
    params: &'a eval::Params,
    space: &'a equation::Space,
    dom: mesh::Domain,
    /// 表示範囲の対角線の長さ
    size: f64,
    /// 常微分方程式の解・流れの絵の「止める箱」の大きさ（原点から、設定の箱と表示範囲を合わせた箱の一番遠い座標。
    /// 8 倍を出たら止める。文書 10 の VW3。[`home_box`] を呼ばなければ表示範囲だけ）
    stop_reach: f64,
    resolution: usize,
    implicit_resolution: usize,
    complex_mode: mesh::ComplexMode,
    walls: bool,
    /// 2D 表示（[`plot`] の `flat` を参照）
    flat: bool,
    /// 2D 表示で「切り口」を描くか（[`plot`] の `flat_slice` を参照）
    flat_slice: bool,
    /// 媒介変数が4つ以上の図形の、面を描く所の分割数（[`plot`] の `layers` を参照）
    layers: usize,
    /// 形が急に変わる所を細かくするか（[`plot`] の `flags` を参照）
    refine: bool,
    /// 陰関数で、格子より小さい図形を細かく作り直すか（[`plot`] の `flags` を参照）
    implicit_refine: mesh::Refine,
    /// 媒介変数が 3 つ以上の図形を、辺だけで描くか（[`plot`] の `flags` を参照）
    edges: bool,
    /// 媒介変数が 4 つの図形を、像の外側の境界だけで描くか（[`plot`] の `flags` を参照。文書 16）
    outline: bool,
    /// 次元 4・媒介変数 4 つの図形を、断面で描くか（[`plot`] の `flags` を参照。文書 16 の AC4）
    section: bool,
    /// 回転が表示中の座標どうしだけの陰関数の、回す前の形だけを作るか（[`plot`] の `flags` を参照）
    local: bool,
    range: &'a dyn Fn(&str) -> (f64, f64),
    /// 回転・射影（4次元の遠近法を含む）
    view: mesh::View,
    /// 不等式の領域を霧（G = max G_i の格子。描画側で G ≤ 0 の中身を塗る）で描くか。3D で、見せ方が霧（6）のときだけ。
    /// 標準は今までどおり境目の面とふた（霧は光線を箱の中で何百歩も進めるので、回している間が十数倍重い）
    region_fog: bool,
    /// 陽関数の曲面 z = f の高さの切り詰めを、箱の高さの何倍まで広げるか（[`integral_view_style`]。1 以下なら今のまま）
    tall: f64,
    /// 像集合の曲面（入力 2 つ）の入力側の位置 (u, v, 0) を `Mesh::target` に入れるか（[`integral_view_style`]。IV8）
    keep_source: bool,
    /// 2D 表示の不等式の領域で、外部の塗りの三角形も作るか（[`boundary_style`]。文書 11 の PT0）
    set_paint: bool,
    /// 点を調べる（[`boundary_style`] の `probe`。文書 11 の PT1）。無ければ調べない
    /// 2D 表示の不等式の領域で、連結成分を数えるか（[`boundary_style`] の `components`。文書 11 の PT2）
    set_components: bool,
    probe: Option<ProbeSpec>,
    /// 点の列（像集合 ⦃a_n∣n∈ℕ⦄）の、範囲に上の端が無いときの項の数（[`boundary_style`] の `terms`。文書 11 の PT3）
    set_terms: usize,
    /// 2D の値の塗り（3 変数の関数など。文書 10 の SL3）の断面の位置 c（縦の座標 = c）。投影・切り口によらない（2.4）。3D では 0
    paint_pos: f64,
    /// 2D の値の塗りの代わりに、ためた格子を返す（文書 10 の SL5。[`slice_volume`]。1 辺の点の数・作る層の始め・終わり）。2D でなければ None
    volume: Option<(usize, usize, usize)>,
    /// 値の塗りの色の範囲を決める箱（設定の箱 [`home_box`]。無ければ表示範囲。2.6）
    home: mesh::Domain,
    /// [`home_box`] で設定の箱を渡されたか（2 つの状態の吸引域は、渡されたときだけ設定の箱で行き先・番号を決める。VW5 の後の直し）
    home_set: bool,
    /// 結び目の図の切れ目の長さ（文書 1 の U4。[`knot_diagram`]。2D 表示でなければ 0）
    knot_gap: f64,
    /// 像集合の重なりの回数を数えるか（[`multiplicity_style`]。文書 13 の MP0）。2D 表示でなければ None
    multiplicity: Option<multiplicity::Style>,
    /// 2D の陽関数の曲線の、跳びの端に ○● を描くか（⚙ の値。既定は [`holes::JUMP_ENDS`]。文書 25 の FV20）
    jump_ends: bool,
    /// 対数の軸の図を、本当の値の範囲で作っているか（文書 25 の FV23b。式を置き換えて描く行では、どちらも偽）
    logs: log_axes::Logs,
}

impl Ctx<'_> {
    /// 2D の曲線を細かくするときの窓。3D と対数の軸（画面の長さが値の差で決まらない）では無し
    fn window(&self, view: Option<mesh::View>) -> Option<mesh::Window> {
        (self.flat && !self.logs.any()).then(|| mesh::Window::new(self.dom, view))
    }

    /// 2D の切り口の平面の位置 c（切り口でなければ 0）。点を作ってから切る図形（媒介変数表示など）は、この平面で切る。
    /// 関係の行は式の段でずらしてある（[`equation::Space::flat_shift`]）ので、その図形の点・白丸は縦 = 0 の平面で見る
    fn flat_pos(&self) -> f64 {
        if self.flat_slice {
            self.space.flat_pos
        } else {
            0.0
        }
    }
}

/// 多変数の極限だけの行（文書 2 の X0。D9）: 3D の 2 変数は元の関数の曲面（[`multilimit::MultiLimit::surface`]）、
/// それ以外は形なし。回転・座標系・座標の複素数化をしていない表示では、経路の線と白丸（経路の行き先・近づく点）も添える
fn multi_limit_built(m: &multilimit::MultiLimit, ctx: &Ctx) -> Built {
    // 中身を標本ごとに計算した極限（文書 2 の X4）の曲面は、積分を決まった点の和にした重い式なので、最初の格子を 1 辺 40 点までにする
    // （画面の既定の細かさ 150 のままでは、(1/(xy))∫₀^{xy} cos t dt の曲面だけで WASM で 3.7 秒かかった）
    let mut coarse = ctx.clone();
    if m.report.sampling != multilimit::Sampling::Program {
        coarse.resolution = coarse.resolution.min(pointwise::SURFACE_N);
    }
    let mut b = match &m.surface {
        // 曲面が描けなくても（表示範囲の全部で定義されないなど）、結果のパネルは出す
        Some(surface) => build(surface, &coarse).unwrap_or_else(|_| Built { curve: true, ..Default::default() }),
        None => Built { curve: true, ..Default::default() },
    };
    b.kind = "多変数の極限".into();
    let space = ctx.space;
    // 自分の経路（⚙。issue 127）を置いた行では、決まった経路の線と丸を描かない（重なって見分けられないため）
    if !m.own_paths && space.rotation_matrix().is_none() && !space.complex_coords && space.coord_names.is_none() {
        let (lo, hi) = (ctx.dom.lo, ctx.dom.hi);
        let radius = 0.45 * (hi[0] - lo[0]).min(hi[1] - lo[1]);
        b.multi_paths = m.path_lines(radius, lo, hi, ctx.flat);
        let marks: Vec<f32> = m.marks(ctx.flat);
        let axes = if ctx.flat { 2 } else { 3 };
        for p in marks.chunks_exact(3) {
            if (0..axes).all(|i| (lo[i]..=hi[i]).contains(&origin::abs64(p[i], i))) {
                b.holes.extend_from_slice(p);
            }
        }
    }
    b
}

/// 作った図形。媒介変数表示などは、回転・射影する前の n 次元の点（`shape`）で持つ
#[derive(Default)]
struct Built {
    inner: mesh::Mesh,
    holes: Vec<f32>,
    source_holes: Vec<f64>,
    source_dashed: Vec<f64>,
    /// 極限値から独立して表示する、元の曲線・数列の点。
    limit_source: Vec<f32>,
    shape: Option<mesh::NdShape>,
    /// 陰関数・範囲で重ねた立体の中身（切り口のふた用）
    fields: Vec<mesh::Field>,
    curve: bool,
    kind: String,
    /// 回転した陽関数を点で計算したもの（表示する軸などが変わると使い回せない）
    rotated_explicit: bool,
    /// 回す前の形で作った陰関数と、式が使っている名前（[`mesh::LocalMesh`]）
    local: Option<(mesh::LocalMesh, Vec<String>)>,
    /// 2D 表示の不等式の領域の境目の線（実線, 点線）
    outline: (Vec<f32>, Vec<f32>),
    /// 添えの線・点（[`MeshResult`] の `extra`）
    extra: Vec<f32>,
    /// 添えの線の移した先（写像の行の族 1。ふつうは空。座標系があれば、座標系で移した先に置き換える）
    extra_target: Vec<f32>,
    /// 白丸の移した先（写像の行の極。像は無限遠なので NaN: 移行 s = 0 のときだけ見える）
    holes_target: Vec<f32>,
    /// 塗った丸の印と移した先（写像の行の等角でない点）
    marks: (Vec<f32>, Vec<f32>),
    /// `marks` の初めの何個が跳びの端の ● か（[`MeshResult`] の同じ名前）
    jump_marks: usize,
    /// 光線（GPU）で描けない理由（あれば、GPU の描き方を使わない）
    gpu3d_off: Option<String>,
    /// 実線の点ごとの値（流線の大きさ ‖F‖。value_range の色の対応表で塗る）。ふつうは空
    outline_values: Vec<f32>,
    /// 多変数の極限の経路の線と、点ごとの値（文書 2 の X0。[`multilimit::MultiLimit::path_lines`]）。ふつうは空
    multi_paths: (Vec<f32>, Vec<f32>),
    /// ベクトル場（矢印・流線を、鮮やかな色の対応表で塗る）
    vivid: bool,
    /// 0 を中心にした発散型の色の対応表で塗る（曲率の色分け。計画 N2）
    diverging: bool,
    /// 表示していない座標の値で色を付けるなら、その範囲
    value_range: Option<(f64, f64)>,
    /// 値の塗り（[`MeshResult`] の `value_paint`。文書 10 の SL3）。2D では断面の位置で形が変わる
    value_paint: bool,
    /// 3 変数の関数の伝達関数の値の符号（[`MeshResult`] の `value_sign`。文書 22 の RC9）
    value_sign: i8,
    /// 伝達関数の格子の値と、1 辺の点の数
    volume: Option<(Vec<f32>, usize)>,
    /// 値のある所の境目までの距離（[`edge_distance`]。どこでも値があれば空）
    volume_edge: Vec<f32>,
    /// 格子の箱 [x の下・上, y, z]（表示範囲と違うときだけ。[`field_grid`]）
    volume_box: Vec<f64>,
    /// 2D の値の塗りのためた格子（文書 10 の SL5）
    slice_volume: Option<SliceVolume>,
    /// 2D 表示で、画素ごとに描くための GLSL
    gpu2d: Option<gpu2d::Scene2d>,
    /// 2D の切り口で、形が縦の座標（切り口の位置）による（[`MeshResult`] の `uses_vertical`。文書 10 の SL1）
    uses_vertical: bool,
    /// 集合の境界の数（文書 11 の BD2。`boundary::Outline2d::info`）。無ければ空
    set_info: Vec<f64>,
    /// 軌跡の行の今の点・作図の線（文書 6 の L2）
    locus: Option<LocusMesh>,
    /// 外部の塗りの三角形（文書 11 の PT0。[`MeshResult`] の `set_outside`）
    set_outside: Vec<f32>,
    /// 点を調べた結果・球と集合の重なり・使えるか（文書 11 の PT1。[`MeshResult`] の同じ名前）
    set_probe: Vec<f64>,
    set_probe_fill: Vec<f32>,
    probe_available: bool,
    /// 連結成分の数・成分ごとの色の画像・使えるか（文書 11 の PT2。[`MeshResult`] の `set_components`・`raster`・`components_available`）
    set_components: Vec<f64>,
    set_raster: Option<raster::Raster>,
    components_available: bool,
    /// 像集合の重なりの回数（文書 13 の MP0。[`MeshResult::multiplicity`]）。数えなければ空
    multiplicity: Vec<f64>,
    /// 重なりの回数を数えられる行か（[`MeshResult::multiplicity_available`]）
    multiplicity_available: bool,
    /// 集積点・孤立点と、曲線の閉包（文書 11 の PT3。[`MeshResult::set_accumulation`]）
    set_accumulation: Vec<f64>,
    /// 線形写像の行の鍵・部品・文（文書 14 の LX1。[`MeshResult`] の `linear`）
    linear: Option<Box<LinearOut>>,
}

impl InverseBranches {
    /// 線を対数の軸に写す（部分ごとに。線の頂点の数が変わる。文書 25 の FV23b）
    fn to_log(&mut self, logs: log_axes::Logs, dom: mesh::Domain) {
        let old = std::mem::take(&mut self.lines);
        for p in self.parts.chunks_exact_mut(4) {
            let (a, n) = (p[0] as usize, p[1] as usize);
            let mut line = old[3 * a..3 * (a + n)].to_vec();
            log_axes::map_line(&mut line, logs, dom);
            if !self.lines.is_empty() {
                self.lines.extend([f32::NAN; 3]);
            }
            (p[0], p[1]) = ((self.lines.len() / 3) as u32, (line.len() / 3) as u32);
            self.lines.extend(line);
        }
    }
}

impl Built {
    /// 回す前の形を捨てる（リスト・2D 表示では使い回さない。表示するメッシュは別に作ってある）
    fn settle(mut self) -> Built {
        self.local = None;
        self
    }
}

/// リストの要素ごとの図形（[`equation::Plot::Multi`]）を 1 つずつ足してまとめたもの（[`build`] の `P::Multi`）。
/// 足した図形のメッシュはすぐ 1 枚にまとめて捨てる（#359: 曲面 1,600 個の要素ごとのメッシュを全部持ってからまとめると、
/// WASM の記憶（4 GB まで）を超えて止まった）。n 次元の点の形（媒介変数表示）は、全部が点の形の間だけ点のまま持つ（点のままつなげる）。
/// 時間で区切って続けるときは、これを覚えておく（[`multi_parts`]）
#[derive(Clone, Default)]
struct MultiAcc {
    count: usize,
    /// 最初の図形の (説明, 線か, 元の種類が曲線か)
    first: Option<(String, bool, bool)>,
    rotated_explicit: bool,
    uses_vertical: bool,
    fields: Vec<mesh::Field>,
    outline: (Vec<f32>, Vec<f32>),
    extra: Vec<f32>,
    holes: Vec<f32>,
    /// 跳びの端の ●（ほかの塗った丸の印は、リストでは今までどおり持たない）
    jump_marks: Vec<f32>,
    source_holes: Vec<f64>,
    source_dashed: Vec<f64>,
    /// 全部の図形が n 次元の点の形の間だけ Some（点のままつなげる）
    shapes: Option<Vec<mesh::NdShape>>,
    /// まとめたメッシュ（最初の図形を足したときに作る）
    meshes: Option<mesh::MeshAcc>,
}

/// 曲線と曲面（領域）が混ざるリストの誤り
const MIXED_LIST: &str = "曲線と曲面（領域）が混ざる式は、1 つの行ではまとめて描けません（リスト・∪ の部分ごとに行を分けてください）";

impl MultiAcc {
    fn new() -> MultiAcc {
        MultiAcc { shapes: Some(Vec::new()), ..Default::default() }
    }

    /// 2D の切り口では、媒介変数表示の曲面も（射影した後で）線になる
    fn line(b: &Built, ctx: &Ctx) -> bool {
        b.curve || (ctx.flat_slice && b.shape.is_some())
    }

    /// 点の形を射影したメッシュ（2D 表示なら平らにする）
    fn project(sh: &mesh::NdShape, curve: bool, ctx: &Ctx) -> mesh::Mesh {
        let m = mesh::project(sh, &ctx.view, ctx.dom);
        if ctx.flat {
            flat_finish(m, curve, ctx.flat_slice, ctx.flat_pos())
        } else {
            m
        }
    }

    /// まとめた形の記憶の大きさ [バイト] の目安
    fn bytes(&self) -> usize {
        let shapes = self.shapes.iter().flatten().map(|s| 8 * s.points.len() + 4 * (s.complex.len() + s.grid.as_ref().map_or(0, |g| g.1.len()))).sum::<usize>();
        shapes + self.meshes.as_ref().map_or(0, mesh::MeshAcc::bytes) + 4 * (self.holes.len() + self.extra.len() + self.outline.0.len() + self.outline.1.len())
    }

    /// 図形を 1 つ足す（曲線と曲面が混ざれば誤り）
    fn push(&mut self, b: Built, ctx: &Ctx) -> Result<(), String> {
        let line = Self::line(&b, ctx);
        let curve = match &self.first {
            None => {
                self.first = Some((b.kind.clone(), line, b.curve));
                line
            }
            Some((_, l, _)) if *l != line => return Err(MIXED_LIST.into()),
            Some((_, l, _)) => *l,
        };
        self.count += 1;
        self.rotated_explicit |= b.rotated_explicit;
        self.uses_vertical |= b.uses_vertical || (ctx.flat_slice && b.shape.is_some() && !b.curve);
        self.jump_marks.extend(&b.marks.0[..3 * b.jump_marks]);
        let Built { inner, holes, source_holes, source_dashed, shape, fields, outline, extra, .. } = b;
        self.fields.extend(fields);
        self.outline.0.extend(outline.0);
        self.outline.1.extend(outline.1);
        self.extra.extend(extra);
        self.holes.extend(holes);
        self.source_holes.extend(source_holes);
        self.source_dashed.extend(source_dashed);
        let meshes = self.meshes.get_or_insert_with(|| mesh::MeshAcc::new(curve));
        match (shape, &mut self.shapes) {
            (Some(sh), Some(shapes)) => shapes.push(sh),
            (shape, held) => {
                // 点の形でない図形が来た: それまで点のまま持っていた形を射影してまとめる
                for sh in held.take().into_iter().flatten() {
                    meshes.push(Self::project(&sh, curve, ctx));
                }
                meshes.push(match shape {
                    Some(sh) => Self::project(&sh, curve, ctx),
                    None => inner,
                });
            }
        }
        Ok(())
    }

    /// まとめた図形
    fn finish(self, ctx: &Ctx) -> Built {
        let MultiAcc { count, first, rotated_explicit, uses_vertical, fields, outline, extra, mut holes, jump_marks, source_holes, source_dashed, shapes, meshes } = self;
        // 描く図形の無い行（空集合など）は「図形なし」（Plot::kind_label と同じ）。注記はこの後に続く
        let Some((kind, curve, parts_curve_raw)) = first else {
            return Built { kind: "図形なし".into(), ..Default::default() };
        };
        let kind = format!("{kind} × {count}");
        let mut meshes = meshes.unwrap_or_else(|| mesh::MeshAcc::new(curve));
        // 全部が n 次元の点なら、点のままつなげる（回転だけ変わったとき使い回せる）
        if let Some(shapes) = shapes {
            if let Some(shape) = mesh::merge_shapes(shapes.clone()) {
                // 切り口の線にするのは射影した後（plot・Shape::project）なので、ここでは元の種類のままにする
                let curve = parts_curve_raw;
                return Built { shape: Some(shape), source_holes, source_dashed, fields, curve, kind, rotated_explicit, outline, extra, uses_vertical, ..Default::default() };
            }
            // つなげられない（点の並べ方が違う）ときは、射影してからつなげる
            for sh in &shapes {
                meshes.push(Self::project(sh, curve, ctx));
            }
        }
        let marks = source_holes.chunks_exact(ctx.space.dims).map(|p| ctx.view.apply(p));
        append_visible_holes(&mut holes, marks, ctx.dom, ctx.flat, ctx.flat_slice && !parts_curve_raw, ctx.flat_pos(), ctx.size);
        let (jump_marks, marks) = (jump_marks.len() / 3, (jump_marks.clone(), jump_marks));
        Built { inner: meshes.finish(), holes, marks, jump_marks, source_dashed, fields, curve, kind, outline, extra, uses_vertical, ..Default::default() }
    }
}

thread_local! {
    /// リストの図形をまとめた形の記憶の上限 [バイト]（[`set_list_memory_limit`]。None なら [`LIST_MEMORY`]）
    static LIST_MEMORY_LIMIT: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
}

/// リストの図形をまとめた形の記憶の上限 [バイト]（#359）。WASM の記憶は 4 GB までで、まとめた形は画面へ送るときにもう一度写すので、
/// その半分より少なくする。ネイティブには付けない
#[cfg(target_arch = "wasm32")]
const LIST_MEMORY: usize = 1280 << 20;
#[cfg(not(target_arch = "wasm32"))]
const LIST_MEMORY: usize = usize::MAX;

/// まとめた形がこれより大きくなったら、時間で区切らずに最後まで作る（区切ると、続きのために写しを 1 つ覚えるので記憶を 2 倍使う。#359）
const LIST_SLICE_BYTES: usize = 256 << 20;

/// リストの図形をまとめた形の記憶の上限を決める（テスト用。None で既定に戻す）
#[doc(hidden)]
pub fn set_list_memory_limit(bytes: Option<usize>) {
    LIST_MEMORY_LIMIT.with(|l| l.set(bytes));
}

/// リストの要素ごとの図形を作ってまとめる（[`build`] の `P::Multi`）。要素の数に上限は無いので、時間で区切る（止まらない守り。`docs/plan-bugfix.md` の 2.3）:
/// 頼みの持ち時間を過ぎたら（作ってある数の半分以上は作る）、まとめた所までを頼みの全部の入力の鍵（[`timing::request_key`]）で覚えて、
/// まとめた分だけを返し、説明に「図形 10,000 個のうち 1,234 個まで描きました」と知らせる。同じ頼みをもう一度出すと続きから作る
/// （要素ごとの図形は 1 回で作るときと同じなので、最後まで作った図はビットまで同じ）。最後まで作ったものは覚えない（図が大きいので）。
/// まとめた形が記憶の上限（[`LIST_MEMORY`]）を超えたら、そこで止めて「記憶が足りないので図形 1,600 個のうち 1,234 個まで描きました」（#359。WASM を止めない）
fn multi_parts(ps: &[equation::Plot], ctx: &Ctx) -> Result<Built, String> {
    use timing::Resumed;
    let key = timing::request_key().map(|k| format!("multi\u{1}{k}\u{1}{}", ps.len()));
    // 覚えた所: この頼みでもう作った（同じ頼みで 2 回目）なら、増やさずにそのまま使う
    let (mut acc, keep) = match key.as_deref().map(timing::resume::<MultiAcc>) {
        Some(Resumed::Paused(d) | Resumed::Done(d)) => (d, true),
        Some(Resumed::Continue(Some(d))) if d.count < ps.len() => (d, false),
        _ => (MultiAcc::new(), false),
    };
    let limit = LIST_MEMORY_LIMIT.with(std::cell::Cell::get).unwrap_or(LIST_MEMORY);
    let before = acc.count;
    let mut full = false;
    if !keep {
        let job = timing::job();
        // 続きの頼みはまとめた図形を全部送り直すので、1 回に作る数は作ってある数の半分以上にする
        // （送り直す手間が作る数に比例して、全体の手間が図形の数の 2 乗にならないように）
        let least = (before / 2).max(1);
        for p in &ps[before..] {
            acc.push(build(p, ctx)?.settle(), ctx)?;
            if acc.count == ps.len() {
                break;
            }
            let bytes = acc.bytes();
            if bytes > limit {
                full = true;
                break;
            }
            if acc.count - before >= least && bytes <= LIST_SLICE_BYTES && job.out_of_time() {
                break;
            }
        }
    }
    let count = acc.count;
    let (n, total) = (timing::count_text(count as f64), timing::count_text(ps.len() as f64));
    if full {
        expand::add_note(&format!("記憶が足りないので図形 {total} 個のうち {n} 個まで描きました"));
    } else if count < ps.len() {
        if let Some(k) = &key {
            timing::save(k, acc.clone(), false);
        }
        timing::note_unfinished(&format!("図形 {total} 個のうち {n} 個まで"));
        expand::add_note(&format!("図形 {total} 個のうち {n} 個まで描きました"));
    }
    Ok(acc.finish(ctx))
}

/// 測地線の始点の欄の名前（カンマ区切り）
fn geodesic_names(plot: &equation::Plot, space: &equation::Space, ctx: &Ctx) -> String {
    use equation::Plot as P;
    let _ = ctx;
    match plot {
        P::Surface { vars, .. } => vars.join(","),
        P::Explicit { axis, names, .. } => {
            let (ua, va) = equation::others(*axis);
            format!("{},{}", names[ua], names[va])
        }
        P::Implicit { .. } => (0..3).map(|k| equation::coord_name(space.axes[k])).collect::<Vec<_>>().join(","),
        _ => String::new(),
    }
}

/// 曲面の上に重ねる、法線の写す先・主方向の線・運ぶ矢印（文書 30 の DF6。[`views::surface_geometry`]）
fn surface_scene(plot: &equation::Plot, b: &Built, source: &str, settings: &views::Settings, names: &str, ctx: &Ctx) -> Result<scene::Scene, String> {
    use equation::Plot as P;
    use geodesic::V3;
    use views::surface_geometry::{draw, Input, Kind, Shape};
    let dom = ctx.dom;
    let coarse = !ctx.refine;
    let used: Vec<(String, String)> = plot.used_params().iter().map(|n| (n.clone(), format!("{:?}", ctx.params.get(n)))).collect();
    let real = [dom.lo[0], dom.hi[0], dom.lo[1], dom.hi[1], dom.lo[2], dom.hi[2]];
    let row = views::Row { source, params: ctx.params, space: ctx.space, view: real, flat: false, coarse, draw: true, settings };
    let names: Vec<String> = names.split(',').map(String::from).collect();
    let plain = ctx.space.axes == [0, 1, 2] && ctx.space.rotation.iter().all(|a| *a == 0.0);
    let key = |ranges: &[(f64, f64)]| timing::digest(&[&"surface", &source, &expand::current_defs(), &used, &ranges, &real, &ctx.space.axes]);
    let run = |shape: Shape, ranges: Vec<(f64, f64)>, mesh: (Vec<V3>, Vec<[usize; 3]>), place: &dyn Fn(V3) -> V3| {
        let key = key(&ranges);
        let mut s = draw(&row, &Input { shape, names: names.clone(), ranges, mesh, place, key, plain })?;
        s.feature = "surface_geometry";
        Ok(s)
    };
    let columns = |uv: &[[f64; 2]]| -> [Vec<f64>; 2] { [uv.iter().map(|p| p[0]).collect(), uv.iter().map(|p| p[1]).collect()] };
    match plot {
        P::Surface { sets, vars } if sets.len() == 1 && sets[0].len() == 3 => {
            let set = eval::ProgramSet::new(&sets[0]);
            let r = |uv: &[[f64; 2]]| -> Vec<V3> {
                let [us, vs] = columns(uv);
                let mut out = Vec::new();
                set.eval_points(&[&us, &vs], uv.len(), &mut out);
                out.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect()
            };
            let range = [(ctx.range)(&vars[0]), (ctx.range)(&vars[1])];
            let periodic = geodesic::periodic_dirs(&r, range, 1e-7 * ctx.size);
            run(Shape { kind: Kind::Param { r: &r, range, periodic }, size: ctx.size, within: None }, range.to_vec(), Default::default(), &|p| ctx.view.apply(&p))
        }
        P::Explicit { axis, prog, rotated, .. } => {
            let (ua, va) = equation::others(*axis);
            let ax = if *rotated { ctx.space.axes } else { [0, 1, 2] };
            let ext = if *rotated { rotated_domain(ctx.space, dom) } else { dom };
            let r = |uv: &[[f64; 2]]| -> Vec<V3> {
                let [us, vs] = columns(uv);
                let z = curvature::eval_real(prog, &[us.clone(), vs.clone()]);
                (0..uv.len())
                    .map(|k| {
                        let mut p = [0.0; 3];
                        (p[ax[ua]], p[ax[va]], p[ax[*axis]]) = (us[k], vs[k], z[k]);
                        p
                    })
                    .collect()
            };
            let range = [(ext.lo[ua], ext.hi[ua]), (ext.lo[va], ext.hi[va])];
            let kind = Kind::Param { r: &r, range, periodic: [false, false] };
            // 回した面は、表示範囲の箱が元の座標の箱ではないので、箱では切らない
            let shape = Shape { kind, size: ctx.size, within: (!*rotated).then_some(dom) };
            if *rotated { run(shape, range.to_vec(), Default::default(), &|p| ctx.view.apply(&p)) } else { run(shape, range.to_vec(), Default::default(), &|p| p) }
        }
        P::Implicit { prog, .. } => {
            let mesh = b.inner.lod_mesh.as_deref().unwrap_or(&b.inner);
            let list = if mesh.lod.is_empty() { &mesh.indices } else { &mesh.lod };
            // 使う頂点だけに番号を付け直す（粗い版の三角形は、頂点の一部だけを使う）
            let mut number = vec![usize::MAX; mesh.positions.len() / 3];
            let mut points: Vec<V3> = Vec::new();
            let mut id = |k: &u32| {
                let k = *k as usize;
                if number[k] == usize::MAX {
                    number[k] = points.len();
                    points.push(origin::abs3(&mesh.positions[3 * k..3 * k + 3]));
                }
                number[k]
            };
            let tris: Vec<[usize; 3]> = list.chunks_exact(3).map(|t| [id(&t[0]), id(&t[1]), id(&t[2])]).collect();
            let ranges = (0..3).map(|a| (dom.lo[a], dom.hi[a])).collect();
            run(Shape { kind: Kind::Implicit { prog }, size: ctx.size, within: Some(dom) }, ranges, (points, tris), &|p| p)
        }
        _ => Err("この式では、法線・主方向の見方は使えません".into()),
    }
}

/// 測地線を描く（計画 N3。[`geodesic`]）。線は面の両側に、表示範囲の 1.5 × 10⁻³ 倍だけ浮かせた 2 本ずつ（面に埋もれないように）
fn trace_geodesics(plot: &equation::Plot, b: &Built, src: &str, params: &eval::Params, ctx: &Ctx) -> Result<Vec<f32>, String> {
    use equation::Plot as P;
    use geodesic::{Path, Stop, V3};
    let lines: Vec<&str> = src.split('\n').collect();
    if lines.len() < 2 {
        return Ok(Vec::new());
    }
    let (start_src, rest) = lines.split_at(lines.len() - 2);
    let field = |s: &str, what: &str| -> Result<Option<Vec<f64>>, String> {
        if s.trim().is_empty() {
            return Ok(None);
        }
        let (v, used) = equation::eval_values_with(s, params).map_err(|e| format!("測地線の{what}: {e}"))?;
        expand::note_params(&used);
        Ok(Some(v))
    };
    let thetas = field(rest[0], "向き θ")?.unwrap_or_else(|| vec![0.0]);
    let lengths = field(rest[1], "長さ L")?.unwrap_or_else(|| vec![ctx.size]);
    if lengths.iter().any(|l| *l <= 0.0) {
        return Err("測地線の長さ L は正の数にしてください".into());
    }
    let starts: Vec<Option<Vec<f64>>> =
        start_src.iter().enumerate().map(|(k, s)| field(s, &format!("始点の {} 番目の座標", k + 1))).collect::<Result<_, _>>()?;
    let chord = ctx.size / 400.0;
    let dom = ctx.dom;
    // 始点の欄の組み合わせ（空の欄は既定の値 def[k]）
    let combos = |def: &[f64]| -> Vec<Vec<f64>> {
        let mut out: Vec<Vec<f64>> = vec![Vec::new()];
        for (k, d) in def.iter().enumerate() {
            let choices = starts.get(k).cloned().flatten().unwrap_or_else(|| vec![*d]);
            out = out.iter().flat_map(|p| choices.iter().map(move |c| [p.clone(), vec![*c]].concat())).collect();
        }
        out
    };
    let mut paths: Vec<Path> = Vec::new();
    let to_display: Box<dyn Fn(V3) -> V3> = match plot {
        P::Surface { sets, vars } if sets.len() == 1 && sets[0].len() == 3 => {
            let set = eval::ProgramSet::new(&sets[0]);
            let r = |uv: &[[f64; 2]]| -> Vec<V3> {
                let us: Vec<f64> = uv.iter().map(|p| p[0]).collect();
                let vs: Vec<f64> = uv.iter().map(|p| p[1]).collect();
                let mut out = Vec::new();
                set.eval_points(&[&us, &vs], uv.len(), &mut out);
                out.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect()
            };
            let range = [(ctx.range)(&vars[0]), (ctx.range)(&vars[1])];
            let pd = geodesic::ParamDomain { range, periodic: geodesic::periodic_dirs(&r, range, 1e-7 * ctx.size) };
            let def = [(range[0].0 + range[0].1) / 2.0, (range[1].0 + range[1].1) / 2.0];
            for s in combos(&def) {
                for &th in &thetas {
                    for &len in &lengths {
                        paths.push(geodesic::on_parametric(&r, [s[0], s[1]], th, len, &pd, chord));
                    }
                }
            }
            let view = ctx.view.clone();
            Box::new(move |p: V3| view.apply(&p))
        }
        P::Explicit { axis, prog, rotated, .. } => {
            let (ua, va) = equation::others(*axis);
            let ax = if *rotated { ctx.space.axes } else { [0, 1, 2] };
            let ext = if *rotated { rotated_domain(ctx.space, dom) } else { dom };
            let r = |uv: &[[f64; 2]]| -> Vec<V3> {
                let us: Vec<f64> = uv.iter().map(|p| p[0]).collect();
                let vs: Vec<f64> = uv.iter().map(|p| p[1]).collect();
                let z = curvature::eval_real(prog, &[us.clone(), vs.clone()]);
                (0..uv.len())
                    .map(|k| {
                        let mut p = [0.0; 3];
                        p[ax[ua]] = us[k];
                        p[ax[va]] = vs[k];
                        p[ax[*axis]] = z[k];
                        p
                    })
                    .collect()
            };
            let range = [(ext.lo[ua], ext.hi[ua]), (ext.lo[va], ext.hi[va])];
            let pd = geodesic::ParamDomain { range, periodic: [false, false] };
            let def = [(range[0].0 + range[0].1) / 2.0, (range[1].0 + range[1].1) / 2.0];
            for s in combos(&def) {
                for &th in &thetas {
                    for &len in &lengths {
                        paths.push(geodesic::on_parametric(&r, [s[0], s[1]], th, len, &pd, chord));
                    }
                }
            }
            if *rotated {
                let view = ctx.view.clone();
                Box::new(move |p: V3| view.apply(&p))
            } else {
                Box::new(|p: V3| p)
            }
        }
        P::Implicit { prog, .. } => {
            // 始点の既定: 表示範囲の中心に一番近い頂点
            let c = [0, 1, 2].map(|a| (dom.lo[a] + dom.hi[a]) / 2.0);
            let nearest = b.inner.positions.chunks_exact(3).filter(|p| p[0].is_finite()).min_by(|p, q| {
                let d = |v: &[f32]| (0..3).map(|a| (origin::abs64(v[a], a) - c[a]).powi(2)).sum::<f64>();
                d(p).total_cmp(&d(q))
            });
            let Some(def) = nearest.map(origin::abs3) else { return Ok(Vec::new()) };
            for s in combos(&def) {
                for &th in &thetas {
                    for &len in &lengths {
                        paths.push(geodesic::on_implicit(prog, [s[0], s[1], s[2]], th, len, dom, ctx.size, chord));
                    }
                }
            }
            Box::new(|p: V3| p)
        }
        _ => return Ok(Vec::new()),
    };
    if paths.len() > 64 {
        return Err("測地線は 64 本までにしてください（欄のリストの組み合わせの数）".into());
    }
    let eps = 1.5e-3 * ctx.size;
    let mut out: Vec<f32> = Vec::new();
    for p in &paths {
        match p.stop {
            Stop::Singular => expand::add_note("測地線が座標の特異点（法線が求まらない所）で止まりました"),
            Stop::NoSurface => expand::add_note("測地線の始点の近くに面がありません"),
            Stop::Undefined => expand::add_note("測地線が、曲面の定義されない所で止まりました"),
            Stop::Steps => expand::add_note("測地線の計算を、歩数の上限で打ち切りました"),
            Stop::Length | Stop::Edge => {}
        }
        if p.points.len() < 2 {
            continue;
        }
        for side in [1.0, -1.0] {
            if !out.is_empty() {
                out.extend_from_slice(&[f32::NAN; 3]);
            }
            for (q, n) in p.points.iter().zip(&p.normals) {
                let d = to_display([0, 1, 2].map(|a| q[a] + side * eps * n[a]));
                out.extend(origin::p32(d));
            }
        }
    }
    Ok(out)
}

/// 曲率の色分けを使える図形か: 3D の陽関数（複素数の色分けをしないもの）・ふつうの陰関数（値が実数で、面になる式）・
/// 成分が 3 つの媒介変数の曲面 1 枚
/// 極小曲面の点（文書 4 の J0）。周期で閉じない・極で穴が空いたら説明に出す
fn weierstrass_shape(w: &weierstrass::Weierstrass, ctx: &Ctx) -> mesh::NdShape {
    let (u, v) = ((ctx.range)(weierstrass::VARS[0]), (ctx.range)(weierstrass::VARS[1]));
    let made = weierstrass::surface(w, u, v, ctx.resolution as usize);
    if let Some(p) = made.period {
        let size = made.shape.points.chunks_exact(3).filter(|q| q.iter().all(|c| c.is_finite())).fold(0.0f64, |a, q| a.max(q[0].abs()).max(q[1].abs()).max(q[2].abs()));
        if p.iter().map(|c| c * c).sum::<f64>().sqrt() > 1e-6 * size.max(1e-300) {
            // 誤差だけの成分（最大の 10⁻⁹ 倍より小さい）は 0 と書く
            let big = p.iter().fold(0.0f64, |a, c| a.max(c.abs()));
            let c = p.map(|c| if c.abs() < 1e-9 * big { 0.0 } else { c });
            expand::add_note(&format!("θ の両端で面がつながりません（周期 ({}, {}, {})）", sig3(c[0]), sig3(c[1]), sig3(c[2])));
        }
    }
    if made.holes {
        expand::add_note(if w.polar { "範囲の中に f・g の極があります（その先は描きません）" } else { "範囲の中に f・g の極があります（極の格子を使ってください）" });
    }
    made.shape
}

/// 位相をどれで測るか（文書 1 の U0）
#[derive(Clone, Copy)]
enum TopologySource {
    /// 射影する前の n 次元の形（媒介変数の曲面。リストで何枚あってもよい）
    Shape,
    /// 陰関数のメッシュ
    Mesh,
}

/// 位相を測れる図形か。媒介変数の曲面（複素平面の曲面も）と、3D の陰関数。陽関数（縁があり、ほぼ円板）・立体・曲線は測らない
fn topology_source(plot: &equation::Plot, built: &Built) -> Option<TopologySource> {
    use equation::Plot as P;
    let surface = |p: &P| match p {
        P::Surface { .. } | P::Weierstrass(_) => true,
        // 管（文書 1 の U3）。閉じた曲線の管はトーラス（χ = 0・縁 0 本）
        P::Knot(k) => matches!(k.kind, tube::KnotKind::Tube { .. }),
        P::ComplexPlane { inner, .. } => matches!(**inner, P::Surface { .. }),
        _ => false,
    };
    let parametric = match plot {
        P::Multi(ps) => !ps.is_empty() && ps.iter().all(surface),
        p => surface(p),
    };
    if parametric {
        return built.shape.as_ref().is_some_and(|s| s.grid.is_some() && !s.solid).then_some(TopologySource::Shape);
    }
    // 3D の ∂V の行（文書 11 の BD4）: 面のメッシュで測る（面の成分・χ）
    if let P::System { eqs, scene: Some(s), .. } = plot {
        if eqs.is_empty() && s.relative.is_empty() && matches!(s.root, boundary::Node::Boundary(_)) {
            return Some(TopologySource::Mesh);
        }
    }
    let implicit = match plot {
        P::Multi(ps) => !ps.is_empty() && ps.iter().all(|p| matches!(p, P::Implicit { .. })),
        p => matches!(p, P::Implicit { .. }),
    };
    implicit.then_some(TopologySource::Mesh)
}

/// 結び目の図（文書 1 の U4）にできる行か: 3 成分以上の媒介変数の曲線（空間の曲線）と、管・絡み数の行（[`tube`]）
fn knot_target(plot: &equation::Plot) -> bool {
    use equation::Plot as P;
    match plot {
        P::Knot(_) => true,
        P::Curve { sets, .. } => sets.first().is_some_and(|s| s.len() >= 3),
        _ => false,
    }
}

fn curvature_target(plot: &equation::Plot, complex_mode: mesh::ComplexMode, dom: mesh::Domain) -> bool {
    use equation::Plot as P;
    match plot {
        P::Explicit { .. } => complex_mode == mesh::ComplexMode::Off,
        P::Implicit { prog, .. } => !system::is_complex_valued(prog, dom) && prog.common_zero_sets().is_none(),
        P::Surface { sets, .. } => sets.len() == 1 && sets[0].len() == 3,
        P::Weierstrass(_) => true,
        _ => false,
    }
}

/// 媒介変数の曲面の頂点に、選んだ座標面の、面積への寄与の割合の色を付け、棒の表を返す（[`areas::surface`]）
fn paint_areas(plot: &equation::Plot, b: &mut Built, source: &str, settings: &views::Settings, ctx: &Ctx) -> Option<scene::Scene> {
    let equation::Plot::Surface { sets, vars } = plot else { return None };
    let ([set], Some(shape)) = (&sets[..], b.shape.as_mut()) else { return None };
    let (_, grid) = shape.grid.as_ref()?;
    if grid.len() != 2 * (shape.points.len() / shape.dims.max(1)) {
        return None;
    }
    let range = [(ctx.range)(&vars[0]), (ctx.range)(&vars[1])];
    let uv: Vec<[f64; 2]> = grid.chunks_exact(2).map(|g| [f64::from(g[0]) + range[0].0, f64::from(g[1]) + range[1].0]).collect();
    let dom = ctx.dom;
    let view = [dom.lo[0], dom.hi[0], dom.lo[1], dom.hi[1], dom.lo[2], dom.hi[2]];
    let row = views::Row { source, params: ctx.params, space: ctx.space, view, flat: false, coarse: !ctx.refine, draw: true, settings };
    let set = eval::ProgramSet::new(set);
    let (values, scene) = areas::surface::paint(&areas::surface::Sheet { set: &set, range, vars: [vars[0].clone(), vars[1].clone()] }, &uv, &row)?;
    shape.complex = values.iter().flat_map(|v| [if v.is_finite() { *v as f32 } else { 0.0 }, 0.0, 0.0]).collect();
    b.value_range = Some((-1.0, 1.0));
    scene.check().ok()?;
    Some(scene)
}

/// 点の座標で決まる図形（影）の頂点に、表示していない座標（1 つ目）の回した後の値を付ける。付けられたら true
fn color_by_hidden(plot: &equation::Plot, b: &mut Built, space: &equation::Space, chosen: Option<usize>, half: f64) -> bool {
    use equation::Plot as P;
    if !matches!(plot, P::Curve { .. } | P::Surface { .. } | P::Volume { .. } | P::Sheets { .. }) || space.dims < 4 {
        return false;
    }
    // 番号の座標は、画面に出している座標でもよい。無ければ、隠れた座標の 1 つ目
    let Some(h) = chosen.or_else(|| (0..space.dims).find(|k| !space.axes.contains(k))) else { return false };
    let Some(shape) = b.shape.as_mut().filter(|s| s.dims == space.dims) else { return false };
    let (c, row) = space.view_row(h, &space.rotation_matrix());
    let values: Vec<f64> = shape.points.chunks_exact(shape.dims).map(|p| c + row.iter().zip(p).map(|(k, v)| if *k == 0.0 { 0.0 } else { k * v }).sum::<f64>()).collect();
    let (lo, hi) = values.iter().filter(|v| v.is_finite()).fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(*v), b.max(*v)));
    if lo > hi {
        return false;
    }
    shape.complex = values.iter().flat_map(|v| [if v.is_finite() { *v as f32 } else { 0.0 }, 0.0, 0.0]).collect();
    // いつも同じ値なら、色の範囲に幅を持たせる
    let (lo, hi) = if hi - lo < 1e-9 * (1.0 + hi.abs()) { (lo - 1.0, hi + 1.0) } else { (lo, hi) };
    // 半幅があれば、決めた範囲（座標を動かすと色が変わる）
    let (lo, hi) = if half > 0.0 { (-half, half) } else { (lo, hi) };
    b.value_range = Some((lo, hi));
    let name = if space.dims > many_axes::DENSE { many_axes::numbered_name(h) } else { numbered::shown(h) };
    let end = |v: f64| equation::format_number((v * 1000.0).round() / 1000.0);
    expand::add_note(&format!("色は {name} の値: 紫 {} 〜 黄 {}", end(lo), end(hi)));
    true
}

/// 頂点（媒介変数の曲面・回した陽関数は、射影する前の点）に曲率を付けて、色の範囲を [−q, q]（[`curvature::color_range`]）にする。
/// 付けられたら true。GPU の光線は曲率を求めないので、この式はメッシュで描く
fn apply_curvature(plot: &equation::Plot, b: &mut Built, which: curvature::Which, ctx: &Ctx) -> bool {
    use equation::Plot as P;
    let scale = ctx.size;
    let values = match plot {
        P::Explicit { axis, prog, rotated: false, .. } => {
            let (ua, va) = equation::others(*axis);
            let uv: Vec<[f64; 2]> = b.inner.positions.chunks_exact(3).map(|p| [origin::abs64(p[ua], ua), origin::abs64(p[va], va)]).collect();
            let v = curvature::graph(prog, &uv, scale, which);
            b.inner.complex = curvature::as_vertex_values(&v);
            v
        }
        P::Explicit { axis, prog, rotated: true, .. } => {
            let Some(shape) = b.shape.as_mut() else { return false };
            let (ua, va) = equation::others(*axis);
            let ax = ctx.space.axes;
            let d = shape.dims;
            let uv: Vec<[f64; 2]> = shape.points.chunks_exact(d).map(|p| [p[ax[ua]], p[ax[va]]]).collect();
            let v = curvature::graph(prog, &uv, scale, which);
            shape.complex = curvature::as_vertex_values(&v);
            v
        }
        P::Implicit { prog, .. } => {
            let of = |m: &mesh::Mesh| -> Vec<f64> {
                let pts: Vec<[f64; 3]> = m.positions.chunks_exact(3).map(origin::abs3).collect();
                curvature::implicit(prog, &pts, scale, which)
            };
            let v = of(&b.inner);
            b.inner.complex = curvature::as_vertex_values(&v);
            if let Some(l) = b.inner.lod_mesh.as_deref_mut() {
                let lv = of(l);
                l.complex = curvature::as_vertex_values(&lv);
            }
            v
        }
        P::Surface { sets, vars } if sets.len() == 1 && sets[0].len() == 3 => {
            let Some(shape) = b.shape.as_mut() else { return false };
            let Some((_, grid)) = &shape.grid else { return false };
            let count = shape.points.len() / shape.dims.max(1);
            if grid.len() != 2 * count {
                return false;
            }
            let (u, v) = ((ctx.range)(&vars[0]), (ctx.range)(&vars[1]));
            let uv: Vec<[f64; 2]> = grid.chunks_exact(2).map(|g| [g[0] as f64 + u.0, g[1] as f64 + v.0]).collect();
            let vals = curvature::parametric(&eval::ProgramSet::new(&sets[0]), &uv, [u.1 - u.0, v.1 - v.0], which);
            shape.complex = curvature::as_vertex_values(&vals);
            vals
        }
        // 極小曲面（文書 4 の J0）: 差分ではなく、φ・φ′ から式で求めた微分で
        P::Weierstrass(w) => {
            let Some(shape) = b.shape.as_mut() else { return false };
            let Some((_, grid)) = &shape.grid else { return false };
            let (u, v) = ((ctx.range)(weierstrass::VARS[0]), (ctx.range)(weierstrass::VARS[1]));
            let uv: Vec<[f64; 2]> = grid.chunks_exact(2).map(|g| [g[0] as f64 + u.0, g[1] as f64 + v.0]).collect();
            let mut vals = weierstrass::curvature(w, &uv, which);
            // 穴（積分が有限でない所）の点は色を付けない
            for (k, val) in vals.iter_mut().enumerate() {
                if !shape.points[3 * k].is_finite() {
                    *val = f64::NAN;
                }
            }
            shape.complex = curvature::as_vertex_values(&vals);
            vals
        }
        _ => return false,
    };
    let (q, zero) = curvature::curvature_range(&values, which, ctx.size);
    b.value_range = Some((-q, q));
    b.diverging = true;
    b.gpu3d_off = Some("曲率の色分けはメッシュで描きます".into());
    match zero {
        // 極小曲面の H・平面の K など（J1）: 数値の誤差だけなので「≈ 0」と書く
        Some(small) => {
            let sym = match which {
                curvature::Which::Mean => "H",
                curvature::Which::Gauss => "K",
            };
            expand::add_note(&format!("色は{}: {sym} ≈ 0（95 % の点で |{sym}| ≤ {}）", which.label(), sci2(small)))
        }
        None => expand::add_note(&format!("色は{}: 青 −{} 〜 白 0 〜 赤 {}", which.label(), sig3(q), sig3(q))),
    }
    true
}

/// 有効数字 2 桁の指数の形（1.2×10⁻⁷。0 は「0」）
pub(crate) fn sci2(x: f64) -> String {
    if x == 0.0 || !x.is_finite() {
        return "0".into();
    }
    let e = x.abs().log10().floor() as i32;
    let mut m = x / 10f64.powi(e);
    let mut e = e;
    if (m * 10.0).round() / 10.0 >= 10.0 {
        m /= 10.0;
        e += 1;
    }
    let sup = |c: char| match c {
        '-' => '⁻',
        d => ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'][d.to_digit(10).unwrap_or(0) as usize],
    };
    format!("{m:.1}×10{}", e.to_string().chars().map(sup).collect::<String>())
}

/// 有効数字 3 桁の文字列（色の範囲の説明）
pub(crate) fn sig3(x: f64) -> String {
    if x == 0.0 || !x.is_finite() {
        return format!("{x}");
    }
    let e = x.abs().log10().floor() as i32;
    if (-3..4).contains(&e) {
        let digits = (2 - e).max(0) as usize;
        let s = format!("{x:.digits$}");
        if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s }
    } else {
        format!("{x:.2e}")
    }
}

/// → の左が式の極限だけの行（文書 2 の X5）: 3D の 2 変数は中身の曲面（[`preimage::PreimageLimit::surface`]）、それ以外は形なし。
/// 回転・座標系・座標の複素数化をしていない表示では、1 変数は元の関数 y = f(x) の点線と行き先ごとの極限の白丸、
/// 多変数は行き先の白丸（2 変数の 3D は (p, 値)）を添える
fn preimage_built(p: &preimage::PreimageLimit, ctx: &Ctx) -> Built {
    let mut b = match &p.surface {
        Some(surface) => build(surface, ctx).unwrap_or_else(|_| Built { curve: true, ..Default::default() }),
        None => Built { curve: true, ..Default::default() },
    };
    b.kind = "極限（→ の左が式）".into();
    let space = ctx.space;
    if space.rotation_matrix().is_none() && !space.complex_coords && space.coord_names.is_none() {
        let (lo, hi) = (ctx.dom.lo, ctx.dom.hi);
        b.limit_source = p.curve_points(lo[0], hi[0], ctx.size);
        b.holes.extend(p.marks(ctx.flat, lo, hi));
    }
    b
}

/// リーマン面にする陽関数（文書 1 の R2）: 回す前の式・表示中の 3 つの座標の名前・値になる座標
struct RiemannSource {
    expr: parser::Expr,
    names: [String; 3],
    axis: usize,
    /// 説明の頭（方程式の行（R4）。None なら「縦 = f(横, 奥)」）
    label: Option<String>,
}

/// 陽関数の行なら、リーマン面にする式。表示していない座標が絡む回転で陽関数が傾いた陽関数・陰関数になったときは、
/// `recompile` なら回転を 0 にして読み直す（リーマン面は n 次元の点で作って回すので、回す前の式でよい）
fn riemann_source(plot: &equation::Plot, source: &str, consts: &eval::Params, space: &equation::Space) -> Option<RiemannSource> {
    use equation::Plot as P;
    let of = |p: &P| match p {
        P::Explicit { axis, names, expr, .. } => Some(RiemannSource { expr: (**expr).clone(), names: names.clone(), axis: *axis, label: None }),
        _ => None,
    };
    match plot {
        P::Explicit { .. } => of(plot),
        P::Tilted { .. } | P::Implicit { from: Some(_), .. } => {
            let mut s = space.clone();
            s.rotation.iter_mut().for_each(|a| *a = 0.0);
            equation::compile_with(source, consts, &s).ok().as_ref().and_then(of)
        }
        _ => None,
    }
}

/// リーマン面の 2 つの変数の範囲（表示範囲。回したときも広げない: 作った形を回して使い回すので、回転によらない範囲にする）
fn riemann_domain(r: &RiemannSource, dom: mesh::Domain) -> [(f64, f64); 2] {
    let (ua, va) = equation::others(r.axis);
    [(dom.lo[ua], dom.hi[ua]), (dom.lo[va], dom.hi[va])]
}

/// 値の集合の式（[`branch::enumerate`]）。枝の規則の無い関数などで作れなければ None
fn riemann_branches(r: &RiemannSource, ctx: &Ctx, sheets: usize) -> Option<branch::Branches> {
    let (ua, va) = equation::others(r.axis);
    let params = ctx.space.with_hidden(ctx.params);
    branch::enumerate(&r.expr, &[&r.names[ua], &r.names[va]], &params, sheets, &riemann_domain(r, ctx.dom)).ok()
}

/// 方程式で書くリーマン面（文書 1 の R4。D5）: 行が ⦃(z, w) ∣ P(z, w) = 0⦄ で、P が w の 2 次以上の多項式なら、
/// リーマン面にする形（z は表示中の横・奥、値の高さは縦）と根の集合。当てはまらなければ None
fn riemann_equation(source: &str, ctx: &Ctx) -> Option<(RiemannSource, branch::Algebraic)> {
    let (z, w, p) = branch::algebraic::equation(source)?;
    let params = ctx.space.with_hidden(ctx.params);
    let dom = [(ctx.dom.lo[0], ctx.dom.hi[0]), (ctx.dom.lo[1], ctx.dom.hi[1])];
    let roots = branch::Algebraic::new(&p, &z, &w, &params, &dom).ok()?;
    if roots.degree() < 2 {
        return None;
    }
    let src = RiemannSource { expr: roots.poly.clone(), names: ctx.space.shown(), axis: 2, label: Some(format!("P({z}, {w}) = 0")) };
    Some((src, roots))
}

/// リーマン面の形（文書 1 の R2）。頂点は (z, その点の値 w) の組で、n 次元の点 (変数の 2 つの座標 = Re z・Im z, 値の座標 = 高さ) にする。
/// 高さは複素数の色分けの選択のとおり（|w|・Re w・Im w・arg w）、色は偏角（今の色分けと同じ）。
/// 4 次元以上で高さが Re w（Im w）なら、式が使っていない最初の表示していない座標に Im w（Re w）を入れる（回すと 4 次元で交わらない面が見える）。
/// 返すのは形と [`MeshResult::riemann_info`] の並び
fn build_riemann(r: &RiemannSource, br: &dyn branch::ValueSet, ctx: &Ctx) -> Result<(Built, Vec<f64>), String> {
    use mesh::ComplexMode as M;
    let (space, dom) = (ctx.space, ctx.dom);
    // 方程式の行（R4）は色分けを選べないことがある: 選んでいなければ高さは Re w（D3）
    let mode = match ctx.complex_mode {
        M::Off | M::Param => M::Re,
        m => m,
    };
    let rm = branch::riemann_mesh(br, riemann_domain(r, dom), ctx.resolution, ctx.refine)?;
    let (ua, va) = equation::others(r.axis);
    let (d, ax) = (space.dims, space.axes);
    let extra = match mode {
        M::Re | M::Im => (0..d).find(|k| !ax.contains(k)).filter(|&k| {
            !r.expr.uses_var(&equation::coord_name(k)) && space.ranges.get(k).copied().flatten().is_none()
        }),
        _ => None,
    };
    // 極の近くの大きな値は、表示範囲の高さ 1 つ分の外にそろえる（f32 で無限大にならないように。はみ出た所は描画側で切る）
    let (lo, hi) = (dom.lo[r.axis], dom.hi[r.axis]);
    let span = hi - lo;
    let clamp = |v: f64| v.clamp(lo - span, hi + span);
    let mut base = space.slice.clone();
    base.resize(d, 0.0);
    let nv = rm.w.len();
    let mut points = Vec::with_capacity(nv * d);
    let mut complex = Vec::with_capacity(nv * 3);
    let mut grid = Vec::with_capacity(nv * 2);
    let mut heights = Vec::with_capacity(nv);
    for (v, w) in rm.w.iter().enumerate() {
        let z = rm.node_z[rm.vnode[v] as usize];
        let h = mesh::height(*w, mode);
        heights.push(h);
        let mut p = base.clone();
        p[ax[ua]] = z.re;
        p[ax[va]] = z.im;
        p[ax[r.axis]] = clamp(h);
        if let Some(k) = extra {
            p[k] = clamp(if mode == M::Re { w.im } else { w.re });
        }
        points.extend_from_slice(&p);
        complex.extend(mesh::complex_attr(*w));
        grid.extend([z.re as f32, z.im as f32]);
    }
    // 高さが arg w のときは、同じ枚の中でも偏角の主値が −π と π の間で飛ぶ所の三角形を描かない
    let tris: Vec<u32> = rm
        .tris
        .chunks_exact(3)
        .filter(|t| {
            let h = [heights[t[0] as usize], heights[t[1] as usize], heights[t[2] as usize]];
            h.iter().all(|v| v.is_finite()) && (mode != M::Arg || h[0].max(h[1]).max(h[2]) - h[0].min(h[1]).min(h[2]) <= std::f64::consts::PI)
        })
        .flatten()
        .copied()
        .collect();
    let s = &rm.stats;
    let label = r.label.clone().unwrap_or_else(|| format!("{} = f({}, {})", r.names[r.axis], r.names[ua], r.names[va]));
    let mut kind = if s.truncated {
        format!("{label} のリーマン面（{} 枚で打ち切り）", s.sheets)
    } else {
        format!("{label} のリーマン面（{} 枚）", s.sheets)
    };
    if s.failed() > 0 {
        kind.push_str(&format!("（つなげなかった三角形 {} 個）", s.failed()));
    }
    let mut info = vec![s.sheets as f64, s.truncated as u8 as f64, s.failed() as f64, s.edges as f64, s.singular as f64, rm.branch_points.len() as f64];
    info.extend(rm.branch_points.iter().flat_map(|b| [b.re, b.im]));
    // 分岐点・分岐指数・種数・描いた面の位相（文書 1 の R3）と、分岐点の印（n 次元の点。射影し直すときも [`riemann_marks`] で読む）
    let an = branch::monodromy::analyze(br, &rm, riemann_domain(r, dom));
    info.extend(an.flatten());
    let mark_points: Vec<f64> = an
        .points
        .iter()
        .flat_map(|p| p.values.iter().map(move |w| (p.z, *w)))
        .flat_map(|(z, w)| {
            let mut p = base.clone();
            p[ax[ua]] = z.re;
            p[ax[va]] = z.im;
            p[ax[r.axis]] = clamp(mesh::height(w, mode));
            if let Some(k) = extra {
                p[k] = clamp(if mode == M::Re { w.im } else { w.re });
            }
            p
        })
        .collect();
    info.push((mark_points.len() / d) as f64);
    info.extend_from_slice(&mark_points);
    let mut marks = Vec::new();
    append_visible_holes(&mut marks, mark_points.chunks_exact(d).map(|p| ctx.view.apply(p)), dom, false, false, 0.0, ctx.size);
    let shape = mesh::NdShape {
        dims: d,
        points,
        // 一様な格子の点は無い（回した陽関数の形と同じく m = 2・基の点 0 個）。格子線用の座標は Re z・Im z
        grid: Some((2, grid)),
        complex,
        tris: Some((0, tris)),
        keep_far: true,
        ..Default::default()
    };
    // 光線（GPU）の描き方は使わない（傾いた陰関数として読んだ式でも、描くのはこの形）
    let built = Built { shape: Some(shape), kind, gpu3d_off: Some(String::new()), marks: (marks.clone(), marks), ..Default::default() };
    Ok((built, info))
}

/// [`MeshResult::riemann_info`] の最後の、分岐点の印の n 次元の点（次元 `dims`）。並びが合わなければ空
fn riemann_marks(info: &[f64], dims: usize) -> &[f64] {
    let at = |k: usize| info.get(k).copied().filter(|v| v.is_finite() && *v >= 0.0).map(|v| v as usize);
    let parse = || -> Option<&[f64]> {
        // R2: [枚数, 打ち切り, つなげなかった, 端, 発散, k, (Re, Im) × k]
        let mut k = 6 + 2 * at(5)?;
        // R3: [種数, 理由, 成分, 和, 行の数 m, 行 × m（Re, Im, 場所, 印, 巡回の数 c, 長さ × c）, 位相の成分の数 q, 8 × q]
        let rows = at(k + 4)?;
        k += 5;
        for _ in 0..rows {
            k += 5 + at(k + 4)?;
        }
        k += 1 + 8 * at(k)?;
        let count = at(k)?;
        info.get(k + 1..k + 1 + count * dims)
    };
    parse().unwrap_or(&[])
}

/// 式の種類ごとに図形を作る。リストで複数の図形になったもの（[`equation::Plot::Multi`]）は、まとめて1つにする
/// 次元を測った結果（文書 3 の I4。[`MeshResult::dimension`]）
#[derive(Debug, Clone, Default)]
struct Dimension {
    /// 次元を測れる図形か（画面の ⚙ に「次元を測る」を出す）
    available: bool,
    /// [`MeshResult::dimension`] の並び（測っていなければ空）
    values: Vec<f64>,
    /// 測れなかった理由
    note: String,
}

/// 次元を測る（文書 3 の I4）。点・線（`Plot::Points`。数列の点 (n, aₙ) は除く）はそのまま、2D の曲線は作ったメッシュの折れ線で
/// （`view` は表示範囲。これを覆う正方形を枠にして、その 1/512 の箱まで）、
/// 2D の脱出時間の図は境目の画素（`escape`。`plot` が作る）で。相似変換だけの IFS なら相似次元も
fn measure_dimension(
    plot: &equation::Plot,
    built: &Built,
    flat: bool,
    view: [f64; 4],
    escape_drawn: bool,
    escape: Option<(Result<boxdim::BoxDim, String>, usize)>,
    ifs: Option<&ifs::Ifs>,
    on: bool,
) -> Dimension {
    let points = match plot {
        equation::Plot::Points { points, line, sequence: None } => Some((points, *line)),
        _ => None,
    };
    let mesh = &built.inner;
    let mesh_curve = flat && built.curve && !matches!(plot, equation::Plot::Points { .. }) && mesh.indices.is_empty() && mesh.positions.len() >= 6;
    let available = escape_drawn || points.is_some() || mesh_curve;
    if !available || !on {
        return Dimension { available, ..Default::default() };
    }
    let dims = if flat { 2 } else { 3 };
    let (measured, pixels) = match (escape, points) {
        (Some((r, n)), _) => (r, n as f64),
        (None, Some((pts, true))) => (boxdim::box_dimension_segments(pts, dims), 0.0),
        (None, Some((pts, false))) => (boxdim::box_dimension_points(pts, dims), 0.0),
        (None, None) if escape_drawn => (Err("次元を測れません".to_string()), 0.0),
        (None, None) => {
            let pts: Vec<[f64; 3]> = mesh.positions.chunks_exact(3).map(|c| [origin::abs64(c[0], 0), origin::abs64(c[1], 1), 0.0]).collect();
            (boxdim::box_dimension_mesh_curve(&pts, view), 0.0)
        }
    };
    let similarity = ifs.and_then(ifs::similarity_ratios).and_then(|r| boxdim::moran(&r)).unwrap_or(f64::NAN);
    match measured {
        Ok(b) => Dimension { available, values: vec![b.d, b.levels as f64, b.r2, b.eps.0, b.eps.1, similarity, pixels], note: String::new() },
        Err(e) => Dimension { available, values: vec![f64::NAN, 0.0, f64::NAN, f64::NAN, f64::NAN, similarity, pixels], note: e },
    }
}

fn build(plot: &equation::Plot, ctx: &Ctx) -> Result<Built, String> {
    use equation::Plot as P;
    // 積分で始まる値だけの行（文書 21 の D11）: 高さがその値の平面を描かない（画面が「∫ 積分を描く」の図を出して始める。値は行に出す）
    if let P::Explicit { axis: 2, prog, names, .. } = plot {
        if equation::integral_value_row() && !prog.uses_var_index(0) && !prog.uses_var_index(1) {
            return Ok(Built { kind: "積分の値".into(), ..Default::default() });
        }
        // 柱・小片で描く和の行も、値の平面は描かない（文書 28 の RL9）
        if equation::value_scene_row() && !prog.uses_var_index(0) && !prog.uses_var_index(1) {
            // 2D の種類の文は、絵を重ねないときと同じに（画面の ⚙ の項目が、絵の入り切りで増えたり減ったりしない。文書 33 の TS3）
            let kind = if ctx.flat && !ctx.flat_slice { format!("{} = 定数（2D では塗らない）", names[2]) } else { plot.kind_label() };
            return Ok(Built { kind, ..Default::default() });
        }
    }
    if let P::SetImage(image) = plot {
        return set_image::build(image, ctx);
    }
    // 軌跡の行（L2）: 曲線と、今の点・作図の線
    if let P::Locus(l) = plot {
        return Ok(locus_built(l, ctx));
    }
    // 管・絡み数の行（文書 1 の U3）
    if let P::Knot(k) = plot {
        return knot_built(k, ctx);
    }
    // 直線でない族の包絡線（L6）は、方程式の陰関数として作る（説明だけ差し替える）
    if let P::Envelope { inner, label, .. } = plot {
        let mut b = build(inner, ctx)?;
        b.kind = label.clone();
        return Ok(b);
    }
    if let P::MultiLimit(m) = plot {
        return Ok(multi_limit_built(m, ctx));
    }
    // ベクトルの極限（文書 2 の X6）: 1 変数で 2〜3 成分なら、曲線 t ↦ F(t)（点線）と極限の点（白丸）。多変数は図なし（パネルだけ）
    if let P::VectorLimit(v) = plot {
        let space = ctx.space;
        let mut b = Built { curve: true, kind: plot.kind_label(), ..Default::default() };
        if space.rotation_matrix().is_none() && !space.complex_coords && space.coord_names.is_none() {
            b.limit_source = v.curve_points(ctx.flat, ctx.size);
            b.holes = v.mark(ctx.flat);
        }
        return Ok(b);
    }
    if let P::PreimageLimit(p) = plot {
        return Ok(preimage_built(p, ctx));
    }
    // 複素平面の図形は、中身の媒介変数表示として作る（説明だけ差し替える）
    if let P::ComplexPlane { inner, label } = plot {
        let mut b = build(inner, ctx)?;
        b.kind = if ctx.flat { format!("{label}（2D）") } else { label.clone() };
        return Ok(b);
    }
    if let P::Multi(ps) = plot {
        // 回す前の形で作った陰関数は、リストでは使い回さない（今の回転で回したメッシュにする）。
        // 要素の数に上限は無いので、時間で区切る（[`multi_parts`]）。像集合を含むもの（∪ の部分）は区切らない
        if !ps.iter().any(|p| matches!(p, P::SetImage(_))) {
            return multi_parts(ps, ctx);
        }
        let parts = ps.iter().map(|p| build(p, ctx).map(Built::settle)).collect::<Result<Vec<_>, _>>()?;
        let curve = parts.first().is_some_and(|b| MultiAcc::line(b, ctx));
        if parts.iter().any(|b| MultiAcc::line(b, ctx) != curve) {
            // 領域の縁の開いた所に乗る点の印（文書 26 の SN8）
            let marks: Vec<f32> = parts.iter().flat_map(|b| b.marks.1.iter().copied()).collect();
            let mut b = set_image::merge_union(parts, ctx);
            b.marks = (marks.clone(), marks);
            return Ok(b);
        }
        let mut acc = MultiAcc::new();
        for b in parts {
            acc.push(b, ctx)?;
        }
        return Ok(acc.finish(ctx));
    }
    if let Some(mut b) = field_built(plot, ctx) {
        if let P::Limit { report, .. } = plot {
            let source = std::mem::take(&mut b.inner.positions);
            if let Some(value) = report.finite_value() {
                if ctx.flat {
                    b.inner.positions.extend(origin::xy32(ctx.dom.lo[0], value));
                    b.inner.positions.extend(origin::xy32(ctx.dom.hi[0], value));
                } else {
                    let mut level = build(&equation::constant_plot(value, ctx.space)?, ctx)?;
                    level.kind = b.kind;
                    b = level;
                }
            }
            b.limit_source = source;
        }
        return Ok(b);
    }
    if ctx.flat {
        return build_2d(plot, ctx);
    }
    let (space, dom) = (ctx.space, ctx.dom);
    let mut b = Built { kind: plot.kind_label(), curve: matches!(plot, P::Curve { .. }), ..Default::default() };
    match plot {
        // 回転した陽関数: 回転の中心から表示範囲の角までの距離 ρ の範囲で計算しておく。
        // こうすると、どの角度に回しても表示範囲が欠けない（角度が変わっても計算し直さなくてよい）。
        // 複素数の色分けをするときは、高さを |f|・Re f・Im f にして回す（色は偏角）
        P::Explicit { axis, prog, names, expr, rotated: true } => {
            let ext = rotated_domain(space, dom);
            // 広げた範囲でも、表示範囲と同じくらいの格子の間隔にする（同じ分割数のままだと粗くなり、段差の縁が崩れる）。
            // 重くなりすぎないよう、2 倍までにする
            let (ua, va) = equation::others(*axis);
            let width = (dom.hi[ua] - dom.lo[ua]).max(dom.hi[va] - dom.lo[va]);
            let k = ((ext.hi[ua] - ext.lo[ua]) / width).clamp(1.0, 2.0);
            b.shape = Some(mesh::explicit_nd(
                prog,
                *axis,
                space.axes,
                &space.slice,
                ext,
                (ctx.resolution as f64 * k).round() as usize,
                ctx.complex_mode,
                ctx.walls,
                ctx.refine,
                dom.hi[*axis] - dom.lo[*axis],
            ));
            if ctx.complex_mode == mesh::ComplexMode::Off {
                let dashed = holes::extruded_lines(expr, prog, names, *axis, &space.with_hidden(ctx.params), ext, false);
                b.source_dashed = line_in_axes(&dashed, space);
            }
            b.rotated_explicit = true;
        }
        P::Explicit { axis, prog, names, expr, .. } => {
            // 持ち上げ（文書 12 の IV3）を使う z = f の行は、縦を縮めると箱の外の高い所が箱の中へ入ってくるので、高さを広く作る
            // 2 つの座標を使う点ごとの極限（文書 2 の X7）は、最初の格子を 1 辺 41 点までにする（pointwise::SURFACE_N）
            let n = pointwise::surface_resolution(prog, ctx.resolution);
            b.inner = if ctx.tall > 1.0 && *axis == 2 && !ctx.flat {
                mesh::explicit_surface_tall(prog, dom, n, *axis, ctx.complex_mode, ctx.walls, ctx.refine, ctx.tall)
            } else {
                mesh::explicit_surface_opt(prog, dom, n, *axis, ctx.complex_mode, ctx.walls, ctx.refine)
            };
            if ctx.complex_mode == mesh::ComplexMode::Off {
                b.outline.1 = holes::extruded_lines(expr, prog, names, *axis, &space.with_hidden(ctx.params), dom, false);
            }
        }
        // 3 変数の関数（文書 10 の SL3）: 見せ方 3（伝達関数）と同じ格子の値。色の範囲は設定の箱の全体の 1 %〜99 %
        P::Scalar { prog, gpu, .. } => {
            let n = ctx.implicit_resolution.clamp(24, 96);
            if system::is_complex_valued(prog, dom) {
                let (vals, q) = complex_volume(prog, dom, n, clip_volume::Mask::of(ctx.space).as_ref());
                b.kind = format!("3 変数の関数の伝達関数（複素数。色は偏角、{n}³）");
                b.value_range = Some((0.0, q));
                b.volume = Some((vals, n));
            } else {
                b.kind = format!("3 変数の関数の伝達関数（{n}³）");
                let (range, sign) = scalar_stats(prog, ctx.home);
                b.value_range = Some(range);
                b.value_sign = sign;
                b.value_paint = true;
                let mask = clip_volume::Mask::of(space);
                let vals = grid_real(prog, dom, n, mask.as_ref());
                b.volume_edge = edge_distance(prog, dom, n, &vals, mask.as_ref());
                b.volume = Some((vals, n));
                // 切り欠きの断面（箱の面・切った面）を画素ごとに塗る式。2D の値の塗りと同じもの
                b.gpu2d = value_gpu(prog, gpu.as_deref(), space).ok();
            }
        }
        // 表示していない座標が絡む回転をした陽関数: 傾いた座標系の陽関数として作る。
        // 回転が変わるたびに計算し直す（点は使い回さない）。切り口のふたの元は作らない（回さない陽関数と同じ）
        P::Tilted { prog, color, frame, grid, .. } => {
            b.inner = mesh::explicit_tilted(
                prog,
                color.as_ref(),
                *frame,
                *grid,
                dom,
                ctx.resolution,
                ctx.walls,
                ctx.refine,
            );
        }
        // 恒等式（x² + y² + z² = x² + y² + z²）: 3D では描かず、説明だけ（文書 22 の RC4・D5。主張の行の 3D と同じ）。光線（GPU）も使わない
        // （F がどこでも 0 で、光線は箱の全体を面と見る）。回す前の形も作らない（回す依頼でも、ここで何も作らずに返す）。
        // f64 で 0 に見えて高い精度では 0 でない式（桁落ち）は、ふつうは式を作るときにまとめてある（`equation.rs` の `combine_cancelled`）。
        // まとめられなかった式は 2D と同じく「形を描けません」（文書 21 の RD9）
        P::Implicit { prog, from: None, sides: Some(s), .. } if never_equal(s, prog, ctx, 3).is_some() => {
            b.kind = never_equal(s, prog, ctx, 3).unwrap_or_default();
        }
        P::Implicit { prog, from: None, sides, .. } if identically_zero_3d(prog, dom) || rounded_identity(sides.as_deref(), prog, ctx, 3) => {
            b.kind = if sides.as_deref().is_some_and(|s| cancelled_at(s, prog, ctx, grid_3d(dom))) { CANCELLED_KIND } else { IDENTITY_3D_KIND }.into();
            b.gpu3d_off = Some(String::new());
        }
        // 回転が表示中の座標どうしだけの陰関数の、回す前の形だけを作る依頼（FLAG_LOCAL）: 回す前の F で、回転の中心から表示範囲の角までの
        // 距離 ρ の立方体にメッシュを作る（[`mesh::LocalMesh`]）。表示する面（回した F で表示範囲に作るもの）は作らない（Worker が
        // 先に別の呼び出しで作って返し、その後でこれを呼ぶ）。次に回転を再生・ドラッグするときは、これを描画側で 3D オブジェクトとして
        // 回すだけで描ける。
        // 動いている間だけ使うので、格子のマスの数は表示範囲と同じにする（マスは表示範囲より 1.5〜2.5 倍大きい。法線は式の勾配から
        // 求めるので、光の当たり方は止まったときとそろう）。細かくすると、止まったときの計算と三角形の数が何倍にもなる
        // （ジャイロイドで 0.1 → 1 秒、17 万 → 125 万個）。
        // 段差のある式（floor・mod など）の枝は、立方体に内接する球（どの向きに回しても表示範囲が入る所）の中だけで調べる
        // （[`mesh::in_inscribed_ball`]）。角まで調べると、枝の数が部品の数の上限を超えて、表示範囲の中の枝まで描かなくなる
        // （mod(x, 2) + mod(y, 2) + mod(z, 2) = 2 で 2 割欠けた）
        P::Implicit { local: Some(lp), .. } if ctx.local => {
            let ext = rotated_domain(space, dom);
            // 回す前の形は、基準点を引かずに作る（回す前の座標は画面の座標ではない。[`mesh::LocalMesh::project`] が回してから引く）
            let _zero = origin::Scope::enter([0.0; 3]);
            let mut m = mesh::in_inscribed_ball(|| {
                mesh::implicit_solid_opt(lp, ext, ctx.implicit_resolution, &[], 0, mesh::Refine::Light)
            });
            mesh::add_cluster_lod(&mut m);
            let local = mesh::LocalMesh { mesh: m, prog: lp.clone(), dims: space.dims, axes: space.axes, slice: space.slice.clone(), cap: true };
            b.local = Some((local, lp.used_params().to_vec()));
        }
        // 不等式の領域の回す前の形（陰関数の上と同じ）: 回す前の不等式で、回転の中心から表示範囲の角までの距離 ρ の立方体に作る。
        // 小さい領域は fit_to_shape で領域の周りだけの格子にするので、回転の再生・ドラッグ中も止まったときと同じ細かさで回る
        // （前は再生のたびに格子 16 ほどで作り直して、境目がぎざぎざに崩れて見えた）
        P::System { eqs, local: Some(lr), strict, .. } if ctx.local && eqs.is_empty() => {
            let ext = rotated_domain(space, dom);
            // 面の型（文書 11 の BD4）も、止まったときと同じに（回す前の不等式の「かつ」で）
            let typing = boundary::faces::face_types_on().then(|| boundary::FaceTyping::new(boundary::SetScene::from_cuts(&lr.cuts, strict), &ext));
            // 回す前の形は、基準点を引かずに作る（陰関数の上と同じ）
            let _zero = origin::Scope::enter([0.0; 3]);
            let flat_faces = polytope::half_spaces(&lr.cuts, strict).map(|h| polytope::solve(&h, ext));
            let mut m = match &flat_faces {
                Some(polytope::Shape::Solid(faces)) => polytope::mesh_of(faces),
                Some(polytope::Shape::Flat(face)) => polytope::mesh_of(std::slice::from_ref(face)),
                Some(_) => mesh::Mesh::default(),
                None => fit_to_shape(ext, ctx.implicit_resolution, &lr.cuts.iter().map(Cond::Below).collect::<Vec<_>>(), |d| {
                    system::region_faces_typed(&lr.cuts, strict, &lr.faces, d, ctx.implicit_resolution, ctx.resolution, ctx.implicit_refine, ctx.refine, typing.as_ref())
                }),
            };
            mesh::add_cluster_lod(&mut m);
            // 点・線分に縮んだ領域は、向きごとに作り直す（面の無い形は回せない）
            if !matches!(flat_faces, Some(polytope::Shape::Point(_) | polytope::Shape::Segment(..))) {
                let local = mesh::LocalMesh { mesh: m, prog: lr.max.clone(), dims: space.dims, axes: space.axes, slice: space.slice.clone(), cap: true };
                b.local = Some((local, lr.max.used_params().to_vec()));
            }
        }
        // 不等式で切った陰関数の面（半球・切ったハート）の回す前の形: 回す前の F の面を、回す前の不等式で切る
        P::System { eqs, local: Some(lr), .. } if ctx.local && eqs.len() == 1 => {
            let Some(lp) = &lr.surface else { return Ok(b) };
            let ext = rotated_domain(space, dom);
            let _zero = origin::Scope::enter([0.0; 3]);
            let conds: Vec<Cond> = std::iter::once(Cond::Zero(lp)).chain(lr.cuts.iter().map(Cond::Below)).collect();
            let mut m = fit_to_shape(ext, ctx.implicit_resolution, &conds, |d| {
                let mut m = mesh::in_inscribed_ball(|| mesh::implicit_solid_opt(lp, d, ctx.implicit_resolution, &[], 0, mesh::Refine::Light));
                for g in &lr.cuts {
                    hidden_cuts::split_hidden(&mut m, g, false);
                    system::trim_mesh(&mut m, &mut system::values_of(g), 8);
                }
                m
            });
            mesh::add_cluster_lod(&mut m);
            let mut names = lp.used_params().to_vec();
            names.extend(lr.max.used_params().iter().cloned());
            b.local = Some((mesh::LocalMesh { mesh: m, prog: lp.clone(), dims: space.dims, axes: space.axes, slice: space.slice.clone(), cap: false }, names));
        }
        // 複素数の陰関数（値が複素数の F = 0）: Re F = Im F = 0 の線として、連立方程式の交わる線と同じ道で描く
        // 複素数の色分けをするなら、曲面（|F| = 1・Re F = 0・Im F = 0）を作って、頂点の F の値で色を付ける（陽関数の色分けと同じ色）
        P::Implicit { prog, .. } if system::is_complex_valued(prog, dom) => {
            use functions::Func;
            let surface = match ctx.complex_mode {
                mesh::ComplexMode::Abs | mesh::ComplexMode::Arg => Some((prog.level_of(Func::Abs, 1.0), "|F| = 1 の曲面、色は arg F")),
                mesh::ComplexMode::Re => Some((prog.level_of(Func::Re, 0.0), "Re F = 0 の曲面、色は F")),
                mesh::ComplexMode::Im => Some((prog.level_of(Func::Im, 0.0), "Im F = 0 の曲面、色は F")),
                _ => None,
            };
            if let Some((g, label)) = surface {
                b.kind = format!("複素数の陰関数（{label}）");
                b.inner = mesh::implicit_solid_opt(&g, dom, ctx.implicit_resolution, &[], 0, ctx.implicit_refine);
                mesh::color_by_complex(&mut b.inner, prog);
            } else {
                let (re, im) = (prog.part(Func::Re), prog.part(Func::Im));
                // Re F と Im F が同じ面になる式（i F = 0、F + i F = 0、F + i F² = 0。#122）: 片方の面の上で、もう片方がどこでもほぼ 0 なら、
                // その面が解（交わりは線でなく面）
                let n = ctx.implicit_resolution;
                let mut done = false;
                for (first, second) in [(&re, &im), (&im, &re)] {
                    let surface = mesh::implicit_solid_opt(first, dom, n, &[], 0, ctx.implicit_refine);
                    if !surface.indices.is_empty() && system::vanishes_on(first, second, &surface, dom) {
                        b.kind = "複素数の陰関数（Re F と Im F が同じ面になるので、F = 0 の面。数値で判定）".into();
                        b.inner = surface;
                        b.fields.push(mesh::Field::new(first, &[], 0, dom));
                        done = true;
                        break;
                    }
                }
                if !done {
                    b.curve = true;
                    b.kind = "複素数の陰関数（Re F = Im F = 0 の曲線）".into();
                    b.inner = system::intersection_curve(&re, &im, dom, n, ctx.implicit_refine);
                }
            }
        }
        // 面にならず、線・点だけになる式（A² + B² = 0 は A = B = 0 の線）: 交わる線・点として描く
        P::Implicit { prog, .. } if prog.common_zero_sets().is_some() => {
            let sets = prog.common_zero_sets().unwrap_or_default();
            let (m, kind) = system::common_zero_sets(&sets, dom, ctx.implicit_resolution, ctx.implicit_refine);
            b.inner = m;
            b.kind = kind;
            b.curve = true;
        }
        P::Implicit { prog, sides, .. } => {
            // 段差の枝の中で恒等的に成り立つ解（体積がある）は、下で枝の範囲から作るので、ふつうの面は作らない
            let volumes = mesh::branch_volumes_3d(prog, dom);
            // 絶対値・max の場合分けの 1 つで恒等的に成り立つ解（max(|x|, |y|) = max(|x|, 1)。体積がある）と、残りの面
            let flat_parts = sides.as_deref().filter(|_| volumes.is_empty() && prog.may_crease() && prog.branch_sites() == 0).and_then(|s| {
                let pts = grid_3d(dom);
                let zero = crease_regions::flat_points(prog, &pts, 1e-3 * ctx.size);
                // 高い精度では 0 でない（桁落ち）なら、体積のある解ではない
                if zero.is_empty() || cancelled_at(s, prog, ctx, zero) {
                    return None;
                }
                let shown = ctx.space.shown();
                let vars: Vec<&str> = shown.iter().map(String::as_str).collect();
                crease_regions::split(s, &vars, &ctx.space.with_hidden(ctx.params), &pts)
            });
            if let Some(pieces) = &flat_parts {
                let (m, inside) = crease_regions::solid(pieces, prog, dom, ctx.implicit_resolution, ctx.implicit_refine);
                b.inner = m;
                b.kind = "陰関数（体積のある解を含む）".into();
                b.fields = inside.iter().map(|cuts| mesh::Field::region_strict(cuts, &vec![false; cuts.len()])).collect();
                b.gpu3d_off = Some("体積のある解と、面だけの解の両方があるので、メッシュで描きます".into());
                return Ok(b);
            }
            if volumes.is_empty() {
                b.inner = fit_to_shape(dom, ctx.implicit_resolution, &[Cond::Zero(prog)], |d| mesh::implicit_solid_opt(prog, d, ctx.implicit_resolution, &[], 0, ctx.implicit_refine));
                b.kind.push_str(&b.inner.note);
                b.fields.push(mesh::Field::new(prog, &[], 0, dom));
                if let Some(s) = sides.as_deref() {
                    let shown = ctx.space.shown();
                    let vars: Vec<&str> = shown.iter().map(String::as_str).collect();
                    if let Some(note) = saturated::mend_3d(prog, s, &vars, &ctx.space.with_hidden(ctx.params), dom, &grid_3d(dom), &mut b.inner) {
                        b.kind.push_str(note);
                        b.gpu3d_off = Some("64 ビットの値が飽和・あふれる所があるので、メッシュで描きます".into());
                    }
                }
                if let Some(note) = unresolved::note_3d(prog, dom, ctx.implicit_resolution) {
                    b.kind.push_str(note);
                } else {
                    let small = specks::balls_3d(&b.inner, dom);
                    b.kind.push_str(&specks::note(&small, "閉じた面", 3));
                }
            }
            // 段差の枝の中で恒等的に成り立つ解（floor(x) + floor(y) + floor(z) = 0 の単位立方体の並び。体積がある）: 枝の範囲の境目の面を、
            // 枝ごとに小さい箱の中で作る（メッシュでも体積の解を描く。スマートフォンの「自動」はメッシュ）。光線（GPU）はそのまま使える
            if !volumes.is_empty() {
                // 枝の範囲は、段差の元の引数が 1 次式なら凸多面体（平面の多角形を切るだけで正確）。そうでなければ領域の面の道
                let parts: Vec<mesh::Mesh> = volumes
                    .iter()
                    .map(|(cuts, _strict, bx)| match cuts.iter().map(mesh::affine_of).collect::<Option<Vec<_>>>() {
                        Some(planes) => mesh::convex_faces(&planes, *bx),
                        None => system::region_faces(cuts, &[], *bx, 8, 8, mesh::Refine::Light, false),
                    })
                    .collect();
                b.inner = mesh::merge(parts, false);
                b.kind = "陰関数（体積のある解）".into();
                // 中身がある図なので、不等式の領域と同じく、切り口と表示範囲の端にふたをする（回して範囲の端で斜めに切れると、中が見えていた）。
                // 1 次式の枝のふたは多角形をちょうど。そうでない枝は格子で作るので、枝が多すぎるときは作らない
                let flat = volumes.iter().all(|(cuts, ..)| cuts.iter().all(|c| mesh::affine_of(c).is_some()));
                b.fields = if flat || volumes.len() <= 200 {
                    volumes.iter().map(|(cuts, strict, _)| mesh::Field::region_strict(cuts, strict)).collect()
                } else {
                    Vec::new()
                };
            }
            // 段差の飛ぶ面の上だけの解（floor(x) + floor(-x) = 0 の整数の平面。#175）。光線（GPU）では厚さ 0 の面は描けないので、メッシュで描く。
            // 体積のある解の式では、飛ぶ面はその境目なので足さない
            let jumps = if volumes.is_empty() { mesh::jump_surfaces(prog, dom, ctx.implicit_resolution) } else { mesh::Mesh::default() };
            if !jumps.indices.is_empty() {
                b.inner = mesh::merge(vec![std::mem::take(&mut b.inner), jumps], false);
                b.gpu3d_off = Some("段差の飛ぶ面の上だけで成り立つ解があるので、メッシュで描きます".into());
                // 細い枝として描けなかった所は、飛ぶ面として描いた
                b.kind = b.kind.replace("（細かすぎて描けない部分あり）", "");
            }
            // 面になる因数と混ざった、線・点だけの因数（(x² + y²)(z − 1) = 0 の z 軸。#120）: 添えの線・点として描く
            if let Some(sets) = prog.lower_dim_parts() {
                let (m, _) = system::common_zero_sets(&sets, dom, ctx.implicit_resolution, ctx.implicit_refine);
                b.extra = m.positions;
                if !b.extra.is_empty() {
                    b.kind.push_str("（線・点の部分を含む）");
                }
            }
        }
        // 薄い壁では 1 辺で両方の境界を横切る。max(min F, −max F) にまとめると
        // 両端が同符号になり、壁に穴が開くので、それぞれの零点を別々に追う。
        P::Solid { bounds: Some(bounds), .. } => {
            let faces: Vec<mesh::Mesh> =
                bounds.progs.iter().map(|f| mesh::implicit_solid_opt(f, dom, ctx.implicit_resolution, &[], 0, ctx.implicit_refine)).collect();
            // 面の注意（粗くして表示など）は、2 枚で同じものを 1 回だけ
            for note in faces.iter().map(|f| f.note.clone()) {
                if !b.kind.contains(&note) {
                    b.kind.push_str(&note);
                }
            }
            if let Some(note) = &bounds.note {
                b.kind.push_str(&format!("（{note}）"));
            }
            b.inner = mesh::merge(faces, false);
            b.fields.push(mesh::Field::region(&bounds.progs));
        }
        // 複素数の等式を 1 つの座標の範囲で重ねた図: 等式 2 本（Re F = Im F = 0）なので、跡は立体でなく面（[`complex_sheet`]）
        P::Solid { prog, ranges, names, pair, .. } if ranges.len() == 1 && (pair.is_some() || complex_sheet::is_complex(prog, dom, ranges[0])) => {
            let name = equation::coord_index(&names[0]).map_or_else(|| names[0].clone(), numbered::shown);
            match complex_sheet::sheet(prog, pair.as_deref().unwrap_or(&[]), dom, ranges[0], ctx.implicit_resolution) {
                Some(s) => {
                    b.kind = format!("{}（{name} を動かした跡の面。色は {name}）", if pair.is_some() { "連立方程式" } else { "複素数の陰関数" });
                    b.inner = s.mesh;
                    b.value_range = Some(s.range);
                }
                // 実部と虚部が同じ所で 0 になる式は、実の等式 1 本と同じ立体
                None if ranges[0].0.is_finite() && ranges[0].1.is_finite() => {
                    let part = [functions::Func::Re, functions::Func::Im].map(|f| prog.part(f));
                    let of = part.map(|p| (mesh::implicit_solid(&p, dom, ctx.implicit_resolution, ranges, space.samples), p));
                    let [re, im] = of;
                    let (m, p) = if re.0.indices.len() >= im.0.indices.len() { re } else { im };
                    b.inner = m;
                    b.kind.push_str(&b.inner.note);
                    b.fields.push(mesh::Field::new(&p, ranges, space.samples, dom));
                }
                None => return Err("この式は、範囲を決めないと重ねられません".into()),
            }
        }
        P::Solid { prog, ranges, .. } => {
            b.inner = mesh::implicit_solid(prog, dom, ctx.implicit_resolution, ranges, space.samples);
            b.kind.push_str(&b.inner.note);
            b.fields.push(mesh::Field::new(prog, ranges, space.samples, dom));
        }
        // 媒介変数表示: n 次元の点を計算してから、回転・射影する
        P::Surface { sets, vars } => {
            let tol = ctx.refine.then_some(ctx.size * 1e-3);
            let (u, v) = ((ctx.range)(&vars[0]), (ctx.range)(&vars[1]));
            b.shape = Some(mesh::parametric_surface_nd_opt(sets, u, v, ctx.resolution, tol, &declare::source::holes()));
        }
        // 極小曲面（文書 4 の J0）: 格子の上で積分した点を、媒介変数の曲面と同じ形にする
        P::Weierstrass(w) => b.shape = Some(weierstrass_shape(w, ctx)),
        // 立体は面が6枚になるので、1枚あたりを少し粗くする
        // 辺だけ描く: 媒介変数を 1 つだけ動かした曲線（媒介変数の直方体の辺の像）
        P::Volume { sets, vars } | P::Sheets { sets, vars } if ctx.edges => {
            let r: Vec<(f64, f64)> = vars.iter().map(|v| (ctx.range)(v)).collect();
            b.curve = true;
            b.kind = format!("{} · 辺 {} 本", b.kind, vars.len() << (vars.len() - 1));
            b.shape = Some(mesh::parametric_edges_nd(sets, &r, 400, ctx.size * 2e-4));
        }
        // 媒介変数 3 つの立体の外側の境界（文書 16 の AC6）と、次元 4 の断面（面）
        P::Volume { sets, vars } if ctx.outline || ctx.section => b.shape = Some(apparent_shape(sets, vars, ctx, &mut b.kind)),
        P::Volume { sets, vars } => {
            let r = [(ctx.range)(&vars[0]), (ctx.range)(&vars[1]), (ctx.range)(&vars[2])];
            b.shape = Some(mesh::parametric_solid_nd(sets, r, (ctx.resolution * 2 / 3).max(2)));
        }
        // 外側の境界（文書 16）: 標本だけを作り、境界は射影のとき（mesh::project）に作る
        P::Sheets { sets, vars } if (ctx.outline || ctx.section) && vars.len() == 4 => b.shape = Some(apparent_shape(sets, vars, ctx, &mut b.kind)),
        P::Sheets { sets, vars } => b.shape = Some(sheets(sets, vars, ctx, &mut b.kind)),
        P::Curve { sets, vars } => {
            b.shape = Some(mesh::parametric_curve_nd(sets, (ctx.range)(&vars[0]), 400, ctx.size * 2e-4));
        }
        P::Param { .. } | P::Multi(_) | P::ComplexPlane { .. } | P::Envelope { .. } | P::Locus(_) | P::Field { .. } | P::Arrows { .. } | P::Oriented { .. } | P::Ode(_) | P::Points { .. } | P::Limit { .. } | P::MultiLimit(_) | P::VectorLimit(_) | P::PreimageLimit(_) | P::Conformal(_) | P::Linear { .. } | P::Epicycles { .. } | P::Scene(_) | P::Knot(_) | P::Distance(_) => {}
        // 等式 1 本と不等式: 等式の行を今までの道で描き、できたメッシュを不等式ごとに切り取る（system::trim_mesh）。
        // 回した陽関数の点（shape）は射影してメッシュにする（回転が変わるたびに計算し直す）。切り口のふたは作らない
        // 切り取った後の面が表示範囲に比べて小さければ（x² + y² = 1, 0 ≤ z ≤ 1 を ±6 で）、その周りだけで作り直す（fit_to_shape）
        P::System { base: Some(base), eqs, cuts, strict, .. } if eqs.len() == 1 => {
            let made = std::cell::RefCell::new(None);
            let trimmed = |d: mesh::Domain| -> mesh::Mesh {
                let c = Ctx { dom: d, ..ctx.clone() };
                let inner = match build(base, &c) {
                    Ok(x) => x.settle(),
                    Err(e) => {
                        made.borrow_mut().get_or_insert(Err(e));
                        return mesh::Mesh::default();
                    }
                };
                let mut m = match &inner.shape {
                    Some(sh) => mesh::project(sh, &ctx.view, d),
                    None => inner.inner,
                };
                for g in cuts {
                    hidden_cuts::split_hidden(&mut m, g, ctx.refine);
                    system::trim_mesh(&mut m, &mut system::values_of(g), 8);
                }
                let mut first = made.borrow_mut();
                if first.is_none() {
                    let mut dashed = inner.outline.1;
                    dashed.extend(project_dashed(&inner.source_dashed, ctx.space.dims, &ctx.view, d, false));
                    *first = Some(Ok((inner.curve, inner.kind, dashed)));
                }
                m
            };
            let conds: Vec<Cond> = eqs.iter().map(Cond::Zero).chain(cuts.iter().map(Cond::Below)).collect();
            let m = if cuts.is_empty() { trimmed(dom) } else { fit_to_shape(dom, ctx.implicit_resolution, &conds, trimmed) };
            let (curve, kind, mut dashed) = made.into_inner().unwrap_or_else(|| Err("内部エラー".into()))?;
            for g in cuts {
                system::clip_segments(&mut dashed, &mut system::values_of(g), 12);
            }
            // 等号つきの不等式の境目に面が接するだけの点（x² + y² + z² = 1, z ≥ 1 の (0, 0, 1)。#206）: 切り取ると消えるので、添えの点にする
            if !curve && !cuts.is_empty() && !ctx.flat {
                if let P::Implicit { prog, .. } = &**base {
                    let n = ctx.implicit_resolution;
                    let surface = mesh::implicit_solid_opt(prog, dom, n, &[], 0, ctx.implicit_refine);
                    let h = (0..3).map(|a| (dom.hi[a] - dom.lo[a]) / n.max(2) as f64).fold(f64::INFINITY, f64::min);
                    let kept: Vec<[f64; 3]> = m.positions.chunks_exact(3).map(origin::abs3).collect();
                    let mut pts = Vec::new();
                    for (i, g) in cuts.iter().enumerate() {
                        if strict.get(i) == Some(&true) {
                            continue;
                        }
                        for p in system::touching_points(prog, g, &surface, dom, n) {
                            let inside = cuts.iter().zip(strict.iter()).all(|(c, &st)| {
                                let v = system::values_of(c)(&[p])[0];
                                let eps = 1e-3 * strict_margin(c, dom);
                                if st { v < -eps } else { v <= eps }
                            });
                            let near = kept.iter().any(|q| (0..3).map(|c| (q[c] - p[c]).powi(2)).sum::<f64>() < (2.0 * h).powi(2));
                            if inside && !near {
                                pts.push(p);
                            }
                        }
                    }
                    b.extra = system::points_mesh(&pts).positions;
                }
            }
            b.inner = m;
            b.outline.1 = dashed;
            b.curve = curve;
            b.kind = if cuts.is_empty() { kind } else { format!("{kind}（不等式で切り取り）") };
        }
        // 交わる線: 書いた順で 1 本目の等式の面の上で、2 本目の等式の線を取り出し、ニュートン法で寄せる（system.rs）。
        // 不等式があれば、線分を切る
        P::System { eqs, cuts, exact, subst, .. } if eqs.len() == 2 => {
            let n = ctx.implicit_resolution;
            // 1 本目と同じ面になる 2 本目（定数倍・恒等式。#206）: 面そのものが解
            let surface = mesh::implicit_solid_opt(&eqs[0], dom, n, &[], 0, ctx.implicit_refine);
            for (first, second) in [(0, 1), (1, 0)] {
                let own = (first == 1).then(|| mesh::implicit_solid_opt(&eqs[1], dom, n, &[], 0, ctx.implicit_refine));
                let s = own.as_ref().unwrap_or(&surface);
                if system::vanishes_on(&eqs[first], &eqs[second], s, dom) {
                    let mut m = own.unwrap_or_else(|| mesh::implicit_solid_opt(&eqs[0], dom, n, &[], 0, ctx.implicit_refine));
                    for g in cuts {
                        system::trim_mesh(&mut m, &mut system::values_of(g), 8);
                    }
                    b.inner = m;
                    b.kind = "連立方程式の面（2 本の式が同じ面）".into();
                    b.fields.push(mesh::Field::new(&eqs[first], &[], 0, dom));
                    return Ok(b);
                }
            }
            b.curve = true;
            b.inner = system::intersection_curve(&eqs[0], &eqs[1], dom, n, ctx.implicit_refine);
            touching::smooth_short(&eqs[0], &eqs[1], &mut b.inner.positions, (0..3).map(|a| (dom.hi[a] - dom.lo[a]) / n.max(2) as f64).fold(f64::INFINITY, f64::min));
            // 面どうしが接するだけの所（球 2 つが 1 点で、球と円柱が赤道の円で接する。#119・#206）
            let touch = system::touching_points(&eqs[0], &eqs[1], &surface, dom, n);
            if !touch.is_empty() {
                let h = (0..3).map(|a| (dom.hi[a] - dom.lo[a]) / n.max(2) as f64).fold(f64::INFINITY, f64::min);
                b.inner = mesh::merge(vec![std::mem::take(&mut b.inner), touching::link(&touch, h, dom)], true);
            }
            // 縦の座標を使わない 2 本の等式で、符号の変わる所が無い（接するだけ: y = x², y = 0 は x = y = 0 の直線）なら、
            // グレブナー基底で求めた平面の解（exact[1]）を縦にのばした直線にする
            if b.inner.positions.is_empty() && !eqs.iter().any(|e| e.uses_var_index(2)) {
                if let Some(pts) = &exact[1] {
                    let mut pos = Vec::new();
                    for p in pts.iter().filter(|p| (0..2).all(|a| p[a] >= dom.lo[a] && p[a] <= dom.hi[a])) {
                        if !pos.is_empty() {
                            pos.extend([f32::NAN; 3]);
                        }
                        let n = 64;
                        for k in 0..=n {
                            let z = dom.lo[2] + (dom.hi[2] - dom.lo[2]) * k as f64 / n as f64;
                            pos.extend(origin::p32([p[0], p[1], z]));
                        }
                    }
                    b.inner.positions = pos;
                }
            }
            // 片方が「座標 = その座標を使わない式」なら、代入した平面の陰関数の線（文書 22 の RC5）。接する交わり（z = x⁴, z = 0）・
            // 格子の 1 マスより小さい円（球と z = 0.999999）は上の道で描けない。D6: 上の道の線が無いか、線の長さの合計が代入した線の
            // 0.8 倍より短いときだけ、代入した線にする（今描けている交わりは変えない）。平面の格子は 2D の曲線と同じ細かさ。
            // 上の道に線があるときは、先に 3D の格子と同じ粗さで長さを見積もり（細かい格子の 1/10 ほどの時間）、明らかに足りていれば細かい線は作らない
            if let Some(s) = subst.as_deref().filter(|_| !mesh::field_mode_is_split()) {
                let now_len = system::curve_length(&b.inner.positions);
                // 接する線は、散らばった点をつないだ近似なので、代入した線（重根を外して正確）があればそちら
                let maybe = now_len == 0.0 || !touch.is_empty() || now_len < 0.8 * 1.05 * system::curve_length(&system::substituted_curve(s, dom, n.max(8)).positions);
                if maybe {
                    let alt = system::substituted_curve(s, dom, (n * 4).clamp(8, 1200));
                    let alt_len = system::curve_length(&alt.positions);
                    let better = if !touch.is_empty() { alt_len > 0.0 } else if now_len == 0.0 { alt_len > 0.0 || b.inner.positions.is_empty() } else { now_len < 0.8 * alt_len };
                    if better && !alt.positions.is_empty() {
                        b.inner = alt;
                    }
                }
            }
            for g in cuts {
                system::clip_segments(&mut b.inner.positions, &mut system::values_of(g), 12);
            }
        }
        // 等式 3 本以上の点: 2 本の交わる線の上で 3 本目の符号が変わる所から、全部の等式へ寄せる。不等式を満たす点だけ残す
        P::System { eqs, cuts, strict, exact, .. } if eqs.len() >= 3 => {
            let pts = system::points_on_curve(eqs, dom, ctx.implicit_resolution, ctx.implicit_refine);
            // 多項式なら、グレブナー基底で求めた解（接するだけの交点も）を合わせる
            let pts = system::with_exact(pts, exact[0].as_deref(), dom, 3);
            let h = (0..3).map(|a| (dom.hi[a] - dom.lo[a]) / ctx.implicit_resolution.max(2) as f64).fold(f64::INFINITY, f64::min);
            let pts = system::points_inside(pts, cuts, strict, h, 3);
            b.curve = true;
            b.kind = format!("連立方程式の点（{} 個）", pts.len());
            b.inner = system::points_mesh(&pts);
        }
        // 不等式の領域: 面 G_i = 0 ごとに作り、ほかの不等式で切り取る。切り口と表示範囲の端には、ふたをする
        // 媒介変数表示を不等式で切り取る: 射影してから、曲面なら三角形を、曲線なら線分を切る（回転が変わるたびに計算し直す）
        P::System { base: Some(base), eqs, cuts, .. } if eqs.is_empty() => {
            let inner = build(base, ctx)?.settle();
            let mut m = match &inner.shape {
                Some(sh) => mesh::project(sh, &ctx.view, dom),
                None => inner.inner,
            };
            for g in cuts {
                if inner.curve {
                    system::clip_segments(&mut m.positions, &mut system::values_of(g), 12);
                } else {
                    hidden_cuts::split_hidden(&mut m, g, ctx.refine);
                    system::trim_mesh(&mut m, &mut system::values_of(g), 8);
                }
            }
            b.inner = m;
            b.curve = inner.curve;
            b.kind = format!("{}（不等式で切り取り）", inner.kind);
        }
        // 霧: G = max G_i（全部の不等式を満たす所が G ≤ 0）を格子で返す。面を作らないので、境目の面を作るより軽い
        // （面は G_i ごとに格子で計算した上で、細分・切り取り・ふたを作る）
        // ∂V など、塗りの領域に入らない面のある行（文書 11 の BD4）は霧にしない
        P::System { eqs, cuts, scene, .. } if eqs.is_empty() && ctx.region_fog && !scene.as_deref().is_some_and(boundary::faces::has_thin_faces) => {
            let n = ctx.implicit_resolution.clamp(24, 128);
            let mut g = grid_values(&cuts[0], dom, n);
            for c in &cuts[1..] {
                for (a, v) in g.iter_mut().zip(grid_values(c, dom, n)) {
                    // どちらかが定義されない所は、領域の外（NaN）
                    *a = if a.is_nan() || v.is_nan() { f32::NAN } else { a.max(v) };
                }
            }
            b.kind.push_str(&format!("（霧、{n}³）"));
            let mut g = region_distance(&g, dom, n);
            if let Some(m) = clip_volume::Mask::of(ctx.space) {
                let q = grid_points(dom, n);
                let h: Vec<f32> = m.values(&[&q[0], &q[1], &q[2]]).into_iter().map(|v| if v.is_finite() { v as f32 } else { f32::NAN }).collect();
                clip_volume::meet(&mut g, &region_distance(&h, dom, n));
            }
            b.volume = Some((g, n));
        }
        P::System { eqs, cuts, faces, strict, scene, .. } if eqs.is_empty() => {
            // 面の型（文書 11 の BD4）: 所属の式（論理式・集合の書き方・∂ などの木。無ければ不等式の「かつ」）で、境界でない面を捨てる。
            // 位相の演算のある木は、塗りの領域の面に入らない面（薄い部分・切れ目。∂V はこれだけ）を原子ごとの候補の面から足す
            let typing = boundary::faces::face_types_on().then(|| {
                let set = match scene {
                    Some(s) => (**s).clone(),
                    None => boundary::SetScene::from_cuts(cuts, strict),
                };
                boundary::FaceTyping::new(set, &dom)
            });
            let thin = typing.as_ref().is_some_and(|t| boundary::faces::has_thin_faces(&t.scene));
            let boundary_only = typing.as_ref().is_some_and(|t| matches!(t.scene.root, boundary::Node::Boundary(_)));
            // 全部の条件が 1 次なら、半空間の切り取りで多面体をちょうど作る（格子を使わない）
            let flat_faces = polytope::half_spaces(cuts, strict).filter(|_| !thin && typing.as_ref().is_none_or(|t| t.scene.is_one_clause()));
            if let Some(halves) = &flat_faces {
                flat_faced_region(&mut b, halves, typing.as_ref(), dom, ctx);
            } else {
                // 「または」「∂」のある集合では、条件が全部は成り立たない所にも面がある
                let conds: Vec<Cond> = if scene.is_none() { cuts.iter().map(Cond::Below).collect() } else { Vec::new() };
                b.inner = fit_to_shape(dom, ctx.implicit_resolution, &conds, |d| {
                    let m = system::region_faces_typed(cuts, strict, faces, d, ctx.implicit_resolution, ctx.resolution, ctx.implicit_refine, ctx.refine, typing.as_ref());
                    match &typing {
                        Some(t) if thin => mesh::merge(vec![m, t.thin_faces(d, ctx.implicit_resolution, ctx.implicit_refine)], false),
                        _ => m,
                    }
                });
            }
            // 三角形が 1 つも残らなかった面（(x − 1)² < 0）の、頂点だけを残さない
            if b.inner.indices.is_empty() {
                b.inner = mesh::Mesh::default();
            }
            // 体積の無い領域（x² + y² ≤ 0 の z 軸・接する円柱と平面の線）: 面が 1 つもできなければ、縮んだ線・点を探す
            if b.inner.indices.is_empty() && b.extra.is_empty() && typing.as_ref().is_none_or(|t| t.scene.is_one_clause() && t.scene.topology_label().is_none()) && flat_faces.is_none() && !strict.iter().any(|s| *s) && !origin::active() {
                let m = touching::thin_region_lines(cuts, dom, ctx.implicit_resolution, &|i| mesh::implicit_solid_opt(&cuts[i], dom, ctx.implicit_resolution, &[], 0, mesh::Refine::Light));
                if system::curve_length(&m.positions) > 0.0 {
                    b.extra = m.positions;
                    b.kind.push_str("（体積の無い線の部分だけ。数値で見つけたもの）");
                } else if cuts.len() > 1 && !m.positions.is_empty() {
                    // 接する 2 つの球など。1 本の式の 1 点（x² + y² + z² ≤ 0）は、後で丸めなしで確かめる（section_point）
                    b.extra = m.positions;
                    b.kind.push_str("（体積の無い点だけ。数値で見つけたもの）");
                }
            }
            // 点を調べる（文書 11 の PT1 の 6）: 内点・境界点・外点と、境界の面のメッシュの頂点までの距離（近似。表示範囲の端のふたは除く）
            b.probe_available = true;
            if let Some(pr) = &ctx.probe {
                let mut set = match scene {
                    Some(s) => (**s).clone(),
                    None => boundary::SetScene::from_cuts(cuts, strict),
                };
                set.dims = 3;
                set.set_view(&dom);
                let tol = 1e-6 * ctx.size;
                let on_box = |c: &[f32]| (0..3).any(|a| (origin::abs64(c[a], a) - dom.lo[a]).abs() <= tol || (origin::abs64(c[a], a) - dom.hi[a]).abs() <= tol);
                // 平らな面だけの多面体は頂点が角にしか無いので、面の上に点を散らして測る
                let dense = flat_faces.is_some().then(|| polytope::spread(&b.inner, pr.p));
                let verts: Vec<f32> = dense.as_ref().unwrap_or(&b.inner.positions).chunks_exact(3).filter(|c| !on_box(c)).flat_map(|c| c.iter().copied()).collect();
                let r = boundary::probe_3d(&set, &verts, pr.p, pr.metric, 1e-4 * set.size);
                b.set_probe = probe_info(pr, &r, 3, true);
            }
            // ∂V の行は面だけ（表示範囲の端のふたを作らない。2.5）
            if !boundary_only {
                b.fields.push(mesh::Field::region_strict(cuts, strict));
            }
            let label = typing.as_ref().and_then(|t| t.scene.topology_label());
            let h = (0..3).map(|a| (dom.hi[a] - dom.lo[a]) / ctx.implicit_resolution.max(2) as f64).fold(f64::INFINITY, f64::min);
            if label.is_none() {
                if let Some(t) = system::thin_region(cuts, &b.inner, h) {
                    b.kind = format!("{}（厚さ約 {}。格子より薄い）", b.kind, critical::num_text(t));
                }
            }
            // 分類の文（BD4 の 3・4）: ∂V は「集合の境界（面）」、閉包・内部は V と同じ絵で、含む・含まないを文で
            if let Some(t) = &typing {
                if let Some(label) = label {
                    b.kind = if boundary_only { format!("{label}（面）") } else { label.to_string() };
                    if boundary_only && b.inner.indices.is_empty() {
                        expand::add_note("表示範囲の中に境界はありません");
                    }
                }
                if let Some(note) = t.note() {
                    expand::add_note(note);
                }
            }
        }
        P::SetImage(_) => unreachable!("set images are built before the 2D/3D split"),
        P::System { .. } => return Err("連立方程式・不等式は、まだ描けません".into()),
    }
    Ok(b)
}

/// 1 次の不等式だけの領域（[`polytope`]）を `b` に入れる。面の型（≤ と < の縁）の記録と、内部の無い領域（面・線分・点）の文も
fn flat_faced_region(b: &mut Built, halves: &[polytope::Half], typing: Option<&boundary::FaceTyping>, dom: mesh::Domain, ctx: &Ctx) {
    use boundary::faces::{SEEN_CLOSED, SEEN_OPEN, SEEN_THIN};
    use polytope::Shape;
    let see = |bits: u8| {
        if let Some(t) = typing {
            t.see(bits);
        }
    };
    // 内部・外部を取った集合は、内部の無い領域なら空
    let open = typing.is_some_and(|t| matches!(t.scene.root, boundary::Node::Interior(_) | boundary::Node::Exterior(_)));
    let cut = ctx.space.dims >= 4 && ctx.space.param_ranges.is_empty() && ctx.space.ranges.iter().all(Option::is_none);
    let whole = if cut { "この断面は" } else { "" };
    let text = |p: [f64; 3]| format!("({})", p.map(|v| critical::num_text(v)).join(", "));
    match polytope::solve(halves, dom) {
        Shape::Solid(faces) => {
            faces.iter().for_each(|f| see(if f.strict { SEEN_OPEN } else { SEEN_CLOSED }));
            b.inner = polytope::mesh_of(&faces);
        }
        Shape::Empty => {}
        _ if open => {}
        Shape::Flat(face) => {
            see(SEEN_THIN);
            b.inner = polytope::mesh_of(&[face]);
            b.kind.push_str(&format!("（{whole}厚さの無い平らな面だけ）"));
        }
        Shape::Segment(p, q) => {
            see(SEEN_THIN);
            let (s, t) = (origin::p32(p), origin::p32(q));
            b.extra = [s, t, [f32::NAN; 3]].concat();
            b.kind.push_str(&format!("（{whole}線分 {}–{} だけ）", text(p), text(q)));
        }
        Shape::Point(p) => {
            see(SEEN_THIN);
            let s = origin::p32(p);
            b.extra = [s, s, [f32::NAN; 3]].concat();
            b.kind.push_str(&format!("（{whole} 1 点 {} だけ）", text(p)).replace("（ ", "（"));
        }
    }
}

/// 媒介変数が4つ以上の図形（面の集まり）を作り、説明に面の枚数を足す
fn sheets(sets: &[Vec<eval::Program>], vars: &[String], ctx: &Ctx, kind: &mut String) -> mesh::NdShape {
    let ranges: Vec<(f64, f64)> = vars.iter().map(|v| (ctx.range)(v)).collect();
    let (_, count, n) = mesh::sheet_layout(vars.len(), ctx.layers, ctx.resolution);
    *kind = format!("{kind} · 面 {count} 枚（{n} × {n}）");
    mesh::parametric_sheets_nd(sets, &ranges, ctx.layers, ctx.resolution)
}

/// 媒介変数が 4 つの図形の外側の境界（文書 16 の AC1）・断面（AC4）と、3 つの立体の外側の境界（AC6）: 標本を作り、
/// 説明に「· 外側の境界」「· w の断面」を足す。境界（と三角形の数の説明）は射影のとき（[`mesh::project`] → [`apparent::project`]）に作る。
/// 断面は次元 4 のときだけ（隠れた座標が 1 つ。2.2。媒介変数 4 つなら立体、3 つなら面）。ほかは外側の境界で描く
fn apparent_shape(sets: &[Vec<eval::Program>], vars: &[String], ctx: &Ctx, kind: &mut String) -> mesh::NdShape {
    let ranges: Vec<(f64, f64)> = vars.iter().map(|v| (ctx.range)(v)).collect();
    let source = apparent::sample(sets, &ranges, apparent::divisions(ctx.resolution, vars.len()));
    let mode = match ctx.space.hidden_row() {
        Some((h, row)) if ctx.section => {
            apparent::Mode::Section { row, value: ctx.space.slice.get(h).copied().unwrap_or(0.0), name: equation::coord_name(h) }
        }
        _ => apparent::Mode::Outline,
    };
    *kind = match &mode {
        apparent::Mode::Section { name, .. } => format!("{kind} · {name} の断面"),
        apparent::Mode::Outline => format!("{kind} · 外側の境界"),
    };
    mesh::NdShape {
        dims: source.dims,
        apparent: Some(Box::new(apparent::Apparent {
            source,
            mode,
            quality: apparent::Quality { fine: ctx.refine, cells: ctx.implicit_resolution },
            sheets: (ctx.layers, ctx.resolution),
        })),
        ..Default::default()
    }
}

/// 縦の座標を使っているか（使っていなければ、投影も切り口も同じ形になる）
fn plot_uses_vertical(plot: &equation::Plot) -> bool {
    use equation::Plot as P;
    match plot {
        P::Explicit { axis: 2, .. } => true,
        // y = f(x, z) などの f の変数は、残り2つの表示中の座標（2つ目が縦）
        P::Explicit { prog, .. } => prog.uses_var_index(1),
        P::Implicit { prog, .. } | P::Solid { prog, .. } => prog.uses_var_index(2),
        // 傾いた座標系の陽関数は、3 次元の曲面を作ってから押しつぶす（2D の切り口では、この道にならない）
        P::Tilted { .. } => true,
        P::System { eqs, cuts, .. } => eqs.iter().chain(cuts).any(|p| p.uses_var_index(2)),
        _ => false,
    }
}

/// 2D 表示の図形を作る（[`plot`] の `flat` を参照）。切り口の形が縦の座標（切り口の位置）によるかも付ける
fn build_2d(plot: &equation::Plot, ctx: &Ctx) -> Result<Built, String> {
    // 注目する点の札の z を出すか（文書 15 の PI2。誤りで返っても前の値が残らないよう、先に入れる）
    LAST_USES_VERTICAL.with(|c| c.set(plot_uses_vertical(plot)));
    let mut b = build_2d_inner(plot, ctx)?;
    // 点を作ってから切る図形（媒介変数表示の曲面・立体）は、切り口の位置で形が変わる
    b.uses_vertical |= plot_uses_vertical(plot) || (b.shape.is_some() && !b.curve);
    LAST_USES_VERTICAL.with(|c| c.set(b.uses_vertical));
    Ok(b)
}

/// 2D の切り口の陽関数 縦 = f(横, 奥) を、画素ごとに描く式: 陰関数 f − 縦 = 0（縦の座標は uniform の uPos。文書 10 の SL1）。
/// 縦の座標を変数にしておくと、切り口の位置を変えても GLSL を作り直さない
fn explicit_slice_gpu(expr: &parser::Expr, names: &[String; 3], ctx: &Ctx) -> Option<gpu2d::Scene2d> {
    use parser::{BinOp, Expr};
    let f = Expr::Bin(BinOp::Sub, Box::new(expr.clone()), Box::new(Expr::Var(names[2].clone())));
    let refs = [names[0].as_str(), names[1].as_str(), names[2].as_str()];
    let prog = eval::Program::compile_with(&f, &refs, &ctx.space.with_hidden(ctx.params)).ok()?;
    gpu2d::scene(Some(&prog), &[], &[]).ok()
}

/// 陰関数の、画素ごとに描く式（回転・断面・パラメータを uniform で渡せる形があればそれ、無ければ畳み込んだ式）
fn implicit_gpu(prog: &eval::Program, gpu: &Option<Box<equation::GpuImplicit>>, space: &equation::Space) -> Option<gpu2d::Scene2d> {
    match gpu {
        Some(g) => gpu2d::scene_affine(Some(&g.prog), &[], &[], g.dims, g.params.len()).ok().map(|s| with_affine(s, space, &g.params)),
        None => gpu2d::scene(Some(prog), &[], &[]).ok(),
    }
}

/// 連立（等式 0 本か 1 本と不等式）の、画素ごとに描く式
/// 不等式の「かつ」G_1 ⋚ 0, …, G_k ⋚ 0 の補集合（表示範囲の中、縦の座標 0 の面）の三角形を、頂点 3 つずつ並べる（文書 11 の PT0）。
/// 部分 i は「G_1〜G_{i−1} を満たし、G_i を満たさない」所で、部分どうしは重ならない（半透明の塗りが二重に濃くならない）。
/// 式が定義されない所（√x の x < 0）は、どの部分にも入らない（画素ごとの描き方では、そこも外として塗る）
fn outside_triangles(cuts: &[eval::Program], strict: &[bool], dom: mesh::Domain, n: usize) -> Vec<f32> {
    let mut out = Vec::new();
    for i in 0..cuts.len() {
        let mut cs: Vec<eval::Program> = cuts[..i].to_vec();
        cs.insert(0, cuts[i].negated());
        let mut st: Vec<bool> = strict.iter().take(i).copied().collect();
        st.insert(0, !strict.get(i).copied().unwrap_or(false));
        let m = mesh::Field::region_strict(&cs, &st).flat_region(dom, n);
        for &k in &m.indices {
            let k = k as usize * 3;
            out.extend_from_slice(&[m.positions[k], m.positions[k + 1], 0.0]);
        }
    }
    out
}

fn system_gpu(
    eqs: &[eval::Program], cuts: &[eval::Program], strict: &[bool], gpu: &Option<Box<equation::GpuSystem>>, space: &equation::Space,
) -> Option<gpu2d::Scene2d> {
    // 長い領域の式は、組み立てが終わらないので計算の図のまま
    let short = |s: &gpu2d::Scene2d| s.glsl.len() <= gpu2d::MAX_REGION_GLSL;
    match (eqs.len(), gpu) {
        (0, Some(g)) => gpu2d::scene_affine(None, &g.cuts, strict, g.dims, g.params.len()).ok().filter(short).map(|s| with_affine(s, space, &g.params)),
        (0, None) => gpu2d::scene(None, cuts, strict).ok().filter(short),
        (1, Some(g)) => gpu2d::scene_affine(g.eqs.first(), &g.cuts, strict, g.dims, g.params.len()).ok().map(|s| with_affine(s, space, &g.params)),
        (1, None) => gpu2d::scene(Some(&eqs[0]), cuts, strict).ok(),
        _ => None,
    }
}

/// 2D の切り口の位置 c でずらした図形 `shifted` の、画素ごとに描く式を、ずらす前の図形 `source` から作る
/// （[`equation::take_flat_gpu`]。c は uniform の uPos で渡すので、GLSL は c によらない）。2 つの種類が合わなければ None
fn unshifted_gpu2d(source: &equation::Plot, shifted: &equation::Plot, ctx: &Ctx) -> Option<gpu2d::Scene2d> {
    use equation::Plot as P;
    match (source, shifted) {
        (P::Explicit { axis: 2, rotated: false, expr, names, .. }, P::Explicit { axis: 2, rotated: false, .. }) => explicit_slice_gpu(expr, names, ctx),
        (P::Implicit { prog, gpu, .. }, P::Implicit { .. }) => implicit_gpu(prog, gpu, ctx.space),
        (P::System { eqs, cuts, strict, gpu, .. }, P::System { eqs: e1, cuts: c1, .. }) if eqs.len() == e1.len() && cuts.len() == c1.len() => {
            system_gpu(eqs, cuts, strict, gpu, ctx.space)
        }
        _ => None,
    }
}

/// 値で塗り分ける条件つきの行 z = f(x, y){条件}（#383）なら、その陽関数。
/// 横・奥の座標を使わない式（定数の平面 z = 1）は、塗り分ける値が 1 つなので入れない（切り取った形の影のまま）
fn conditional_paint(plot: &equation::Plot) -> Option<&equation::Plot> {
    use equation::Plot as P;
    match plot {
        P::System { base: Some(base), eqs, cuts, .. } if eqs.len() == 1 && !cuts.is_empty() => match &**base {
            e @ P::Explicit { axis: 2, prog, .. } if prog.uses_var_index(0) || prog.uses_var_index(1) => Some(e),
            _ => None,
        },
        _ => None,
    }
}

/// z = f(x, y){条件} の 2D の塗り分け（#383）: 条件の無い式と同じ格子の塗り（[`mesh::flat_map`]）を、条件ごとに切り取る。
/// 条件が縦の座標を使えば（z ≤ 4）、その点の高さ f(x, y) を入れて決める。
/// 条件の中が表示範囲に比べて小さければ、その周りだけで作り直す（3D の切り取った面と同じ [`fit_to_shape`]）
fn cut_flat_map(prog: &eval::Program, names: &[String; 3], expr: &parser::Expr, cuts: &[eval::Program], ctx: &Ctx) -> Built {
    let cut = |g: &eval::Program, pts: &[[f64; 3]]| {
        if !g.uses_var_index(2) {
            return system::values_of(g)(pts);
        }
        let (xs, ys): (Vec<f64>, Vec<f64>) = pts.iter().map(|p| (p[0], p[1])).unzip();
        let mut z = vec![num_complex::Complex64::new(0.0, 0.0); pts.len()];
        prog.eval_batch(&[&xs, &ys], &mut z);
        let on: Vec<[f64; 3]> = pts.iter().zip(z).map(|(p, z)| [p[0], p[1], eval::as_real(z)]).collect();
        system::values_of(g)(&on)
    };
    let inner = fit_to_shape(ctx.dom, ctx.resolution, &[], |d| {
        let mut m = mesh::flat_map_opt(prog, d, ctx.resolution, ctx.complex_mode, ctx.refine);
        for g in cuts {
            system::trim_mesh(&mut m, &mut |pts| cut(g, pts), 12);
        }
        m
    });
    let mut b = Built { kind: format!("{} の値で塗り分け（不等式で切り取り）", names[2]), inner, ..Default::default() };
    if ctx.complex_mode == mesh::ComplexMode::Off {
        b.outline.1 = holes::extruded_lines(expr, prog, names, 2, &ctx.space.with_hidden(ctx.params), ctx.dom, true);
        for g in cuts {
            system::clip_segments(&mut b.outline.1, &mut |pts| cut(g, pts), 12);
        }
    }
    b
}

fn build_2d_inner(plot: &equation::Plot, ctx: &Ctx) -> Result<Built, String> {
    use equation::Plot as P;
    // 3 変数の関数は、投影・切り口によらず断面（縦の座標 = 位置 c）の値の塗り（文書 10 の 2.4・SL3）
    if let P::Scalar { prog, gpu, .. } = plot {
        // 座標面の断面（SL12）では、色の範囲は代入する前の式で、直交座標の設定の箱から決める（位置 c・座標系によらない）
        let source = SURFACE_RANGE.with(|r| r.borrow().clone());
        let range = || scalar_range(source.as_ref().unwrap_or(prog), ctx.home);
        return Ok(value_paint(prog, ctx, range, "3 変数の関数の断面の値".into(), || value_gpu(prog, gpu.as_deref(), ctx.space)));
    }
    let (space, dom) = (ctx.space, ctx.dom);
    let uses_vertical = plot_uses_vertical(plot);
    // 回した陽関数: 回す前の形を n 次元の点で作り、回して射影してから平面に描く（plot・Shape::project）
    if let P::Explicit { axis, prog, names, expr, rotated: true } = plot {
        if *axis == 2 || uses_vertical {
            // 曲面を作り、射影した後で切り口の線か、押しつぶした形にする。
            // z = f(x, y) を押しつぶした形は、回した後の高さで塗り分ける（格子線用の座標の3つ目が回した後の縦の座標）
            let ctx3 = Ctx { flat: false, flat_slice: false, ..ctx.clone() };
            let mut b = build(plot, &ctx3)?;
            b.kind = if ctx.flat_slice {
                format!("{}の切り口", b.kind)
            } else if *axis == 2 {
                format!("{} の値で塗り分け", names[2])
            } else {
                format!("{}の投影", b.kind)
            };
            return Ok(b);
        }
        let other = if *axis == 0 { &names[1] } else { &names[0] };
        let ext = rotated_domain(space, dom);
        let breaks = explicit_curve_breaks(expr, prog, names, *axis, &space.with_hidden(ctx.params), ext);
        let (shape, source_holes) =
            mesh::explicit_curve_nd_with_holes(prog, *axis, space.axes, &space.slice, ext, ctx.size * 1e-4, &breaks);
        return Ok(Built {
            kind: format!("{} = f({})", names[*axis], other),
            curve: true,
            shape: Some(shape),
            source_holes,
            rotated_explicit: true,
            ..Default::default()
        });
    }
    // 条件つきの z = f(x, y){条件}（#383）: 条件の無い式と同じく値で塗り分け、条件の外だけを塗らない
    let painted = conditional_paint(plot).filter(|_| !ctx.flat_slice);
    if let (Some(P::Explicit { prog, names, expr, rotated: false, .. }), P::System { cuts, .. }) = (painted, plot) {
        return Ok(cut_flat_map(prog, names, expr, cuts, ctx));
    }
    // 投影: 3次元の図形を作ってから、縦の座標を 0 にする（z = f(x, y) は値で塗り分ける）
    if !ctx.flat_slice && uses_vertical && !matches!(plot, P::Explicit { axis: 2, .. }) {
        let ctx3 = Ctx { flat: false, flat_slice: false, ..ctx.clone() };
        let mut b = build(plot, &ctx3)?.settle();
        // 面は格子のマスの分だけ表示範囲からはみ出して作る。縦の範囲の外の分は、投影では余分な塗りになるので切る
        if b.shape.is_none() && !b.curve {
            let all = (f64::NEG_INFINITY, f64::INFINITY);
            let slab = mesh::Domain { lo: [all.0, all.0, dom.lo[2]], hi: [all.1, all.1, dom.hi[2]] };
            coords::trim_to_domain(&mut b.inner, slab, false, false);
        }
        // 回した z = f(x, y){条件} は、条件の無いときと同じく、回した後の高さ（格子線用の座標の 3 つ目）で塗り分ける
        b.kind = match painted {
            Some(P::Explicit { names, .. }) => format!("{} の値で塗り分け（不等式で切り取り）", names[2]),
            _ => format!("{}の投影", b.kind),
        };
        // 不等式の領域は、境目の面と表示範囲の端のふたをまとめて平らにする（端で切れた所も塗る）
        if let P::System { eqs, cuts, strict, .. } = plot {
            if eqs.is_empty() {
                let caps = mesh::Field::region_strict(cuts, strict).box_caps(dom, ctx.implicit_resolution.max(8), None);
                b.inner = mesh::merge(vec![std::mem::take(&mut b.inner), caps], false);
            }
        }
        b.fields.clear();
        if b.shape.is_none() {
            mesh::flatten(&mut b.inner, b.curve);
            for point in b.outline.1.chunks_exact_mut(3).filter(|p| p[0].is_finite()) {
                point[2] = 0.0;
            }
        }
        return Ok(b);
    }
    // 平面の曲線は、立体の格子よりずっと細かくしても軽い
    let res2 = (ctx.implicit_resolution * 4).clamp(8, 1200);
    let mut b = Built { kind: plot.kind_label(), ..Default::default() };
    // 面積のある解（見分けと描画で 2 回計算しない）
    let mut flat = std::cell::OnceCell::new();
    match plot {
        // 切り口: z = f(x, y) と平面 z = 0 の交わりは、曲線 f(x, y) = 0
        P::Explicit { axis: 2, prog, names, expr, .. } if ctx.flat_slice => {
            b.curve = true;
            b.kind = format!("{} = f({}, {}) の切り口（f = 0）", names[2], names[0], names[1]);
            b.inner = mesh::implicit_curve_2d(prog, dom, res2);
            // f − 縦 の陰関数（縦は uPos）。作れなければ今までどおり f（切り口の位置 0 のときだけ正しい。0 でなければ plot が作り直す）
            b.gpu2d = explicit_slice_gpu(expr, names, ctx).or_else(|| gpu2d::scene(Some(prog), &[], &[]).ok());
        }
        // 横・奥の座標を使わない式（定数・定積分の値の行）は、2D では画面が 1 色になってほかの図形を隠すだけなので塗らない
        P::Explicit { axis: 2, prog, names, .. } if !prog.uses_var_index(0) && !prog.uses_var_index(1) => {
            b.kind = format!("{} = 定数（2D では塗らない）", names[2]);
        }
        P::Explicit { axis: 2, prog, names, expr, .. } => {
            b.kind = format!("{} の値で塗り分け", names[2]);
            b.inner = mesh::flat_map_opt(prog, dom, ctx.resolution, ctx.complex_mode, ctx.refine);
            if ctx.complex_mode == mesh::ComplexMode::Off {
                b.outline.1 = holes::extruded_lines(expr, prog, names, 2, &space.with_hidden(ctx.params), dom, true);
                // 塗りは画素ごと（値の塗りと同じ GLSL）: 頂点の値だけで塗ると、格子より細かい波や段差（z = sin(x² + y²) を縮小した所）で、
                // 本当は無い円や縞が並び、拡大縮小のたびに入れ替わる。GLSL に移せない式は、今までどおり頂点で塗る
                b.gpu2d = equation::gpu_value(expr, ctx.params, space).and_then(|g| value_gpu(prog, Some(&g), space).ok());
            }
        }
        // 点ごとの極限（文書 2 の X7）の曲線は、再生・ドラッグ中は最初の 400 等分の点だけ（1 点ごとに極限を求めるので重い）
        P::Explicit { axis, prog, names, .. } if prog.has_slow_pointwise() && !ctx.refine => {
            b.curve = true;
            let other = if *axis == 0 { &names[1] } else { &names[0] };
            b.kind = format!("{} = f({})", names[*axis], other);
            (b.inner, b.holes) = mesh::explicit_curve_passes(prog, *axis, dom, ctx.size * 1e-4, &[], 0);
        }
        P::Explicit { axis, prog, names, expr, .. } => {
            b.curve = true;
            let other = if *axis == 0 { &names[1] } else { &names[0] };
            b.kind = format!("{} = f({})", names[*axis], other);
            let breaks = explicit_curve_ends(expr, prog, names, *axis, ctx);
            (b.inner, b.holes) = mesh::with_window(ctx.window(None), || if prog.has_slow_pointwise() {
                // 点ごとの極限（座標を含む ∞ の積・入れ子の …・X7 の極限）の曲線は、細かくする回を 1 秒まで（1 点ごとに重い。
                // 文書 19 の EL11、計画 docs/plan-bugfix.md の決めたこと 4）
                mesh::with_curve_ms(1000.0, || mesh::explicit_curve_with_holes(prog, *axis, dom, ctx.size * 1e-4, &breaks))
            } else {
                mesh::explicit_curve_with_holes(prog, *axis, dom, ctx.size * 1e-4, &breaks)
            });
            if ctx.window(None).is_some() && !prog.has_slow_pointwise() && mesh::fill_unresolved(prog, *axis, dom, &mut b.inner.positions) {
                b.kind.push_str("（1 画素より細かく振れる所は、取る値の範囲を塗った帯）");
            } else {
                add_narrow_extrema(&mut b.inner.positions, expr, prog, names, *axis, &space.with_hidden(ctx.params), dom, ctx.size * 1e-4);
                if !prog.has_slow_pointwise() {
                    mesh::reveal_hidden(prog, *axis, dom, &mut b.inner.positions, (dom.hi[*axis] - dom.lo[*axis]) / 900.0, !ctx.refine);
                }
                b.kind.push_str(unresolved::note_curve(&b.inner.positions, *axis, dom).unwrap_or_default());
            }
            curve_ends(&mut b, &breaks, *axis, ctx, |_| [true; 3]);
        }
        // 複素数の陰関数の 2D 表示: Re F = Im F = 0 の交点
        P::Implicit { prog, .. } if system::is_complex_valued(prog, dom) => {
            let (re, im) = (prog.part(functions::Func::Re), prog.part(functions::Func::Im));
            b.curve = true;
            // Re F と Im F が同じ曲線になる式（#122 の 2D）: その曲線が解
            // Re F = 0 の曲線は、交点を探すときにも使う
            let real_line = mesh::implicit_curve_2d(&re, dom, res2);
            for (line, first, second) in [(Some(&real_line), &re, &im), (None, &im, &re)] {
                let line = line.cloned().unwrap_or_else(|| mesh::implicit_curve_2d(first, dom, res2));
                if !line.positions.is_empty() && system::vanishes_on(first, second, &line, dom) {
                    b.kind = "複素数の陰関数（Re F と Im F が同じ曲線になるので、F = 0 の曲線。数値で判定）".into();
                    b.inner = line;
                    return Ok(b);
                }
            }
            let pts = system::flat_points_on(&real_line, &re, &im, dom, res2);
            b.kind = format!("複素数の陰関数（Re F = Im F = 0 の点、{} 個）", pts.len());
            b.inner = system::points_mesh(&pts);
        }
        // 段差の枝の中で恒等的に成り立つ解（floor(x) + floor(y) = 0 の正方形の並び。面積がある）: その範囲を塗り、曲線の部分は添えの線にする
        P::Implicit { prog, from: None, .. } if mesh::branch_regions_2d(prog, dom, res2 / 2).is_some() => {
            b.kind = "陰関数（面積のある解を含む）".into();
            b.inner = mesh::branch_regions_2d(prog, dom, res2 / 2).unwrap_or_default();
            b.extra = mesh::implicit_curve_2d(prog, dom, res2).positions;
        }
        // 両辺の差が 0 でない定数の等式（|e^{ix}| = 2・x² + 1 = x²）: 空の図にせず、成り立たないと答える
        P::Implicit { prog, from: None, sides: Some(s), .. } if never_equal(s, prog, ctx, 2).is_some() => {
            b.kind = never_equal(s, prog, ctx, 2).unwrap_or_default();
        }
        // 恒等式（√x = √x・(x − 1)/(x − 1) = 1）: 定義される所の全体が解なので、領域として塗る（#206）
        P::Implicit { prog, from: None, sides, .. } if identically_zero_2d(prog, dom) || rounded_identity(sides.as_deref(), prog, ctx, 2) => {
            // f64 で 0 に見えても、高い精度では 0 でない（10²⁰ + y = 10²⁰ + x² の桁落ち。文書 21 の RD9）: 恒等式とせず、形は描かない
            // （f64 の値がどこでも 0 なので、曲線の点を作れない。描くのは文書 22）
            if sides.as_deref().is_some_and(|s| cancelled_2d(s, prog, ctx)) {
                b.kind = CANCELLED_KIND.into();
                return Ok(b);
            }
            b.kind = "陰関数（恒等式: 定義される所の全体）".into();
            // 丸めの誤差で 0 から揺れる恒等式（座標面の上で代入した式。SL12）は、F ≤ 0 でなく「定義される所」を塗る
            let fill = if exactly_zero_2d(prog, dom) { prog.clone() } else { prog.defined_marker() };
            b.inner = mesh::Field::region_strict(std::slice::from_ref(&fill), &[false]).cap(dom, 2, 0.0, true, res2 / 2);
        }
        // 絶対値・max・√ などの場合分けの 1 つで恒等的に成り立つ解（|x| = x の右半分・|x| + |y| = |x + y| の 2 つの四半分）: その範囲を塗る。
        // 境目を探すだけでは、何も描かない（または縁だけ描く）のに、何も言わなかった
        P::Implicit { prog, from: None, sides, .. } if flat.get_or_init(|| flat_part_2d(prog, sides.as_deref(), ctx, res2 / 2)).is_some() => {
            b.kind = "陰関数（面積のある解を含む）".into();
            (b.inner, b.extra) = flat.take().flatten().unwrap_or_default();
        }
        P::Implicit { prog, from, gpu, sides, .. } => {
            b.curve = true;
            b.kind = match from {
                // 回した陽関数（2D の切り口）: 縦の座標 = 0 の曲線
                Some(f) => format!("{f} を回したものの切り口"),
                None => "陰関数の曲線".into(),
            };
            (b.inner, b.extra) = mesh::implicit_curve_2d_parts(prog, dom, res2);
            // 回転・断面・パラメータを uniform で渡せる形（元の座標の式）があればそれ、無ければ畳み込んだ式
            b.gpu2d = implicit_gpu(prog, gpu, space);
            let (line, extra) = (&mut b.inner.positions, &mut b.extra);
            let shown = ctx.space.shown();
            let vars: Vec<&str> = shown.iter().map(String::as_str).collect();
            // f64 の値が飽和する所の嘘の線（画素ごとの描き方は 32 ビットなので、もっと早く飽和する）
            let checked = sides.as_deref().filter(|_| from.is_none()).and_then(|s| saturated::mend_2d(prog, s, &vars, &ctx.space.with_hidden(ctx.params), dom, res2, ctx.refine, line));
            if let Some(note) = checked {
                b.gpu2d = None;
                b.kind.push_str(note);
            }
            let fine = if checked.is_none() { unresolved::mend_2d(prog, dom, res2, ctx.refine, line, extra) } else { None };
            b.kind.push_str(fine.unwrap_or_default());
            // 見えないほど小さい閉じた曲線: 場所を言い、画素ごとの描き方でも消えないように、添えの線でも描く
            let (small, own) = if fine.is_none() { specks::loops_2d(line, dom) } else { Default::default() };
            if !small.is_empty() {
                b.kind.push_str(&specks::note(&small, "閉じた曲線", 2));
                if !b.extra.is_empty() {
                    b.extra.extend([f32::NAN; 3]);
                }
                b.extra.extend(own);
            }
            if b.inner.positions.is_empty() && b.extra.is_empty() && section_point::nowhere(prog) {
                b.kind.push_str("（集合が空です。どの点でも成り立ちません）");
            }
        }
        // ∃a ∈ [a₀, a₁] の x, y の多項式の族（通過領域。文書 6 の L6）: 点ごとの正確な判定で塗り、境目は二分法で詰めた点を結ぶ
        P::Solid { exact: Some(sweep), .. } => {
            b.kind = "範囲で重ねた領域（通過領域。境目は正確）".into();
            // 動かしている間は粗く（格子を半分・二分法を少なく・角の点を足さない）
            let (n, iters, depth) = if ctx.refine { (res2 / 2, 40, 4) } else { (res2 / 4, 20, 0) };
            let (fill, line) = sweep.region((dom.lo[0], dom.hi[0]), (dom.lo[1], dom.hi[1]), n, iters, depth);
            b.inner = fill;
            b.outline = (line, Vec::new());
        }
        P::Solid { bounds: Some(bounds), .. } => {
            b.kind = match &bounds.note {
                Some(note) => format!("範囲で重ねた領域（{note}）"),
                None => "範囲で重ねた領域".into(),
            };
            b.inner = mesh::Field::region(&bounds.progs).cap(dom, 2, 0.0, true, res2 / 2);
        }
        // 複素数の等式（3D では面）の範囲は無限でもよいが、2D の塗りは等分した点で調べる
        P::Solid { ranges, .. } if ranges.iter().any(|(a, b)| a.is_infinite() || b.is_infinite()) => {
            return Err("この式は、範囲を決めないと重ねられません".into());
        }
        P::Solid { prog, ranges, .. } => {
            b.kind = "範囲で重ねた領域".into();
            b.inner = mesh::Field::new(prog, ranges, space.samples, dom).cap(dom, 2, 0.0, true, res2 / 2);
        }
        P::Surface { sets, vars } => {
            let tol = ctx.refine.then_some(ctx.size * 1e-3);
            let (u, v) = ((ctx.range)(&vars[0]), (ctx.range)(&vars[1]));
            // 真上からの投影では、縦の成分は値があるかだけが効く（極のとなりのマスを捨てない）
            let seen = if ctx.flat_slice || space.rotation.iter().any(|a| *a != 0.0) { None } else { flat_shadow::seen(sets, [u, v], ctx.resolution) };
            let sets = seen.as_ref().unwrap_or(sets);
            b.shape = Some(mesh::parametric_surface_nd_opt(sets, u, v, ctx.resolution, tol, &declare::source::holes()));
        }
        // 辺だけ描く: 媒介変数を 1 つだけ動かした曲線（媒介変数の直方体の辺の像）
        P::Volume { sets, vars } | P::Sheets { sets, vars } if ctx.edges => {
            let r: Vec<(f64, f64)> = vars.iter().map(|v| (ctx.range)(v)).collect();
            b.curve = true;
            b.kind = format!("{} · 辺 {} 本", b.kind, vars.len() << (vars.len() - 1));
            b.shape = Some(mesh::parametric_edges_nd(sets, &r, 400, ctx.size * 2e-4));
        }
        P::Volume { sets, vars } if ctx.outline || ctx.section => b.shape = Some(apparent_shape(sets, vars, ctx, &mut b.kind)),
        P::Volume { sets, vars } => {
            let r = [(ctx.range)(&vars[0]), (ctx.range)(&vars[1]), (ctx.range)(&vars[2])];
            b.shape = Some(mesh::parametric_solid_nd(sets, r, (ctx.resolution * 2 / 3).max(2)));
        }
        // 外側の境界（文書 16 の AC3・AC6）: 3 次元の境界を作ってから、投影（押しつぶす）か切り口の線にする（flat_finish）
        P::Sheets { sets, vars } if (ctx.outline || ctx.section) && vars.len() == 4 => b.shape = Some(apparent_shape(sets, vars, ctx, &mut b.kind)),
        P::Sheets { sets, vars } => b.shape = Some(sheets(sets, vars, ctx, &mut b.kind)),
        P::Curve { sets, vars } => {
            b.curve = true;
            let window = (!ctx.flat_slice).then(|| ctx.window(Some(ctx.view.clone()))).flatten();
            b.shape = Some(mesh::with_window(window, || mesh::parametric_curve_nd(sets, (ctx.range)(&vars[0]), 400, ctx.size * 1e-4)));
        }
        P::Weierstrass(w) => b.shape = Some(weierstrass_shape(w, ctx)),
        // 傾いた座標系の陽関数は、上の投影の道で作る
        P::Param { .. } | P::Multi(_) | P::SetImage(_) | P::ComplexPlane { .. } | P::Envelope { .. } | P::Locus(_) | P::Tilted { .. } | P::Field { .. } | P::Arrows { .. } | P::Oriented { .. } | P::Ode(_) | P::Points { .. } | P::Limit { .. } | P::MultiLimit(_) | P::VectorLimit(_) | P::PreimageLimit(_) | P::Conformal(_) | P::Linear { .. } | P::Epicycles { .. } | P::Scene(_) | P::Scalar { .. } | P::Knot(_) | P::Distance(_) => {}
        // 媒介変数表示を切り取ったもの: 3D で作ってから、切り口の線か、押しつぶした形にする
        P::System { base: Some(base), eqs, .. } if eqs.is_empty() && !base.param_vars().is_empty() => {
            let ctx3 = Ctx { flat: false, flat_slice: false, ..ctx.clone() };
            let inner = build(plot, &ctx3)?.settle();
            b.kind = inner.kind;
            b.curve = inner.curve || ctx.flat_slice;
            b.uses_vertical = ctx.flat_slice && !inner.curve;
            b.inner = flat_finish(inner.inner, inner.curve, ctx.flat_slice, ctx.flat_pos());
        }
        // 縦の座標 = 0 の 2 次元の問題として描く（切り口、または縦の座標を使わない式）
        P::System { base, eqs, cuts, strict, gpu, exact, scene, .. } => match eqs.len() {
            0 => {
                b.kind = "不等式の領域（2D）".into();
                // 段差の飛ぶ所が升ほどに詰まった所は、格子を細かくする（升より細いすき間を塗らない。文書 11 の PT5）
                b.inner = mesh::Field::region_strict(cuts, strict).flat_region(dom, res2 / 2);
                b.gpu2d = system_gpu(eqs, cuts, strict, gpu, space);
                // 境目の線は、所属の式の点の型で決める（文書 11 の BD2）: 集合に入る境界は実線、入らない境界は破線、
                // 境界でない零点（y² ≥ 0 の y = 0）・かたまりの継ぎ目は引かない。抜けた点は白丸、破線の側で集合に入る点は黒丸。
                // 所属の式が無い行（ふつうの不等式の行）は、不等式の「かつ」として作る
                let from_cuts = scene.is_none();
                let mut set = match scene {
                    Some(s) => (**s).clone(),
                    None => boundary::SetScene::from_cuts(cuts, strict),
                };
                set.dims = 2;
                set.set_view(&dom);
                let o = boundary::outline_2d(&set, dom, res2);
                // 点を調べる（文書 11 の PT1）: 内点・境界点・外点と境界までの距離、球と集合の重なり
                b.probe_available = true;
                if let Some(pr) = &ctx.probe {
                    let r = boundary::probe(&set, &o, pr.p, pr.metric, 1e-4 * set.size);
                    b.set_probe = probe_info(pr, &r, 2, false);
                    b.set_probe_fill = probe_fill(cuts, strict, pr, dom);
                }
                // ∂・閉包・内部・外部（文書 11 の BD3）: 分類の文と、境界が無い・曲線の端の説明
                if let Some(label) = set.topology_label() {
                    b.kind = format!("{label}（2D）");
                    let nothing = o.solid.is_empty() && o.dashed.is_empty() && o.holes.is_empty() && o.marks.is_empty();
                    if matches!(set.root, boundary::Node::Boundary(_)) {
                        if !set.relative.is_empty() {
                            expand::add_note("ℝ² の集合としての境界は、曲線そのもの");
                        }
                        if nothing {
                            expand::add_note("表示範囲の中に境界はありません");
                        }
                    }
                }
                // 連結成分（文書 11 の PT2）: 升で数え、成分ごとの色の画像を塗りの代わりに置く（曲線の集合・境界だけの行は数えない）
                // 等式のかたまり（曲線・点）との和も数えない（升では、面積の無い部分が見えない）
                let mixed = set.relative.is_empty() && has_equation(&set);
                b.components_available = set.relative.is_empty() && !mixed && !matches!(set.root, boundary::Node::Boundary(_));
                if ctx.set_components && b.components_available {
                    (b.set_components, b.set_raster) = components_picture(&set, dom, &o.cracks, ctx.refine);
                }
                b.set_info = o.info.to_vec();
                // 漸化式の番号ごとの条件は、式の形で開閉を決める
                if let Some(kind) = orbit::openness(&set).filter(|_| b.set_info[0] != 0.0) {
                    b.set_info[0] = kind;
                }
                let mut o = o;
                if mixed {
                    b.extra = split_thin_parts(&set, &mut o, dom, res2);
                }
                b.outline = (o.solid, o.dashed);
                b.holes = o.holes;
                b.marks = (o.marks.clone(), o.marks);
                // 外部の塗り（文書 11 の PT0）: 塗りの不等式の「かつ」の補集合を、重ならない部分に分けて作る
                // （部分 i = 不等式 1〜i−1 を満たし、i を満たさない所。i の向きを逆にし、厳密かどうかも入れ替える）
                // （線の下に隠れる外の縁は粗くてよいので、塗りの半分の細かさ。三角形の数は塗りの 1/4 ほど）
                if ctx.set_paint {
                    b.set_outside = outside_triangles(cuts, strict, dom, (res2 / 4).max(8));
                }
                // GPU が引く実線は、全部が「含む縁」の ≤ の不等式だけ（所属の式から作った行は、不等式とまとめた式の番号が合わないのでメッシュの線）
                let lines = if from_cuts { o.gpu_lines } else { 0 };
                if let Some(g) = &mut b.gpu2d {
                    gpu2d::set_lines(g, lines);
                }
            }
            1 => {
                b.curve = true;
                b.kind = "陰関数の曲線（不等式で切り取り）".into();
                let explicit = match base.as_deref() {
                    Some(P::Explicit { axis: axis @ (0 | 1), prog, names, expr, rotated: false }) => Some((*axis, prog, names, expr)),
                    _ => None,
                };
                let mut breaks = Vec::new();
                let whole = if let Some((axis, prog, names, expr)) = explicit {
                    // 陽関数は、範囲の無いときと同じ細かさで追う（陰関数の格子では、細かい段がつぶれる）
                    breaks = explicit_curve_ends(expr, prog, names, axis, ctx);
                    let more = |line: &mut Vec<f32>| add_narrow_extrema(line, expr, prog, names, axis, &space.with_hidden(ctx.params), dom, ctx.size * 1e-4);
                    let c = cut_curve::Cuts { cuts, strict };
                    let run = || cut_curve::trace(prog, &eqs[0], axis, &c, dom, ctx.size * 1e-4, res2, breaks.clone(), more);
                    // 表示範囲の遠く外（y = e^{x²} の上）まで同じ細かさにしない（範囲の無いときと同じ）
                    b.inner = mesh::with_window(ctx.window(None), || if prog.has_slow_pointwise() { mesh::with_curve_ms(1000.0, run) } else { run() });
                    // 境目に接するだけの点は、マスごとに頂点のある線から探す（1 次の条件 0 ≤ x < 1 だけなら、接する所は無い）
                    if c.straight(axis, dom) { Vec::new() } else { mesh::implicit_curve_2d(&eqs[0], dom, res2).positions }
                } else {
                    (b.inner, b.extra) = mesh::implicit_curve_2d_parts(&eqs[0], dom, res2);
                    b.gpu2d = system_gpu(eqs, cuts, strict, gpu, space);
                    if let Some(note) = unresolved::mend_2d(&eqs[0], dom, res2, ctx.refine, &mut b.inner.positions, &mut b.extra) {
                        b.kind.push_str(note);
                    }
                    let whole = b.inner.positions.clone();
                    for (i, g) in cuts.iter().enumerate() {
                        // 曲線が不等式の縁の上に乗る所は、等号の有無で残すか決める（文書 26 の SN8）
                        let mut value = system::values_on_curve(&eqs[0], g, strict.get(i) == Some(&true), dom, res2);
                        system::clip_segments(&mut b.inner.positions, &mut value, 12);
                        system::clip_segments(&mut b.extra, &mut value, 12);
                    }
                    whole
                };
                // 切り取りで残った、マスの 1/100 より短い切れ端（接する点のすぐ脇で、折れ線が境目を少しはみ出した所）は捨てる
                let h = (0..2).map(|a| (dom.hi[a] - dom.lo[a]) / res2.max(2) as f64).fold(f64::INFINITY, f64::min);
                if explicit.is_some() {
                    cut_curve::drop_short(&mut b.inner.positions, 1e-2 * h);
                } else {
                    drop_slivers(&mut b.inner.positions, 1e-2 * h);
                }
                // 等号つきの不等式の境目に、曲線が接するだけの点（x² + y² = 1, x ≥ 1 の (1, 0)。#206）: 切り取ると長さが無くなって消える。
                // 境目の線と接する点のうち、残った曲線から離れていて、ほかの不等式も満たすものを点として足す
                let touches = inequality_touches_2d(&eqs[0], cuts, strict, &whole, &b.inner.positions, dom, res2);
                if !touches.is_empty() {
                    if !b.extra.is_empty() {
                        b.extra.extend_from_slice(&[f32::NAN; 3]);
                    }
                    b.extra.extend(system::points_mesh(&touches).positions);
                }
                // 定義域つきの陽関数の跳びの端（文書 25 の FV20）: 跳びの点と、そのすぐ両側が、全部の条件を満たすか
                if let Some((axis, ..)) = explicit.filter(|_| ctx.jump_ends) {
                    let step = 1e-6 * (dom.hi[1 - axis] - dom.lo[1 - axis]);
                    curve_ends(&mut b, &breaks, axis, ctx, |br| {
                        // その点の値（無ければ、どちらかの端の高さで条件の中かを見る）
                        let own = br.ends.and_then(|e| (0..2).find(|&k| e[k])).and_then(|k| br.sides[k]).or(br.value);
                        let at = [(br.x - step, br.sides[0]), (br.x, own.or(br.sides[0]).or(br.sides[1])), (br.x + step, br.sides[1])];
                        at.map(|(x, y)| {
                            y.is_none_or(|y| {
                                let p = [if axis == 1 { [x, y, 0.0] } else { [y, x, 0.0] }];
                                cuts.iter().zip(strict).all(|(g, &strict)| system::values_of(g)(&p).iter().all(|&v| if strict { v < 0.0 } else { v <= 0.0 }))
                            })
                        })
                    });
                }
            }
            2 => {
                // 2 本の式が同じ曲線になる（定数倍・恒等式）: その曲線が解
                let mut shared = None;
                for (first, second) in [(0, 1), (1, 0)] {
                    let (mut line, mut extra) = mesh::implicit_curve_2d_parts(&eqs[first], dom, res2);
                    let whole = mesh::Mesh { positions: [line.positions.clone(), extra.clone()].concat(), ..Default::default() };
                    if !whole.positions.is_empty() && system::vanishes_on(&eqs[first], &eqs[second], &whole, dom) {
                        for (i, g) in cuts.iter().enumerate() {
                            let mut value = system::values_on_curve(&eqs[first], g, strict.get(i) == Some(&true), dom, res2);
                            system::clip_segments(&mut line.positions, &mut value, 12);
                            system::clip_segments(&mut extra, &mut value, 12);
                        }
                        b.curve = true;
                        b.kind = "連立方程式の曲線（2 本の式が同じ曲線）".into();
                        (b.inner, b.extra) = (line, extra);
                        return Ok(b);
                    }
                    if first == 0 {
                        shared = system::overlap::part(&eqs[0], &eqs[1], &line.positions, dom);
                    }
                }
                let pts = system::with_exact(system::flat_points(&eqs[0], &eqs[1], dom, res2), exact[1].as_deref(), dom, 2);
                let h = (0..2).map(|a| (dom.hi[a] - dom.lo[a]) / res2.max(2) as f64).fold(f64::INFINITY, f64::min);
                let pts = system::points_inside(pts, cuts, strict, h, 2);
                b.curve = true;
                // 一部だけ重なる 2 本（y = |x| と y = x）: 重なる線と、そこから離れた交点
                if let Some(mut line) = shared {
                    let pts: Vec<[f64; 3]> = pts.into_iter().filter(|p| !system::overlap::near(&line, *p, 2.0 * h)).collect();
                    for (i, g) in cuts.iter().enumerate() {
                        system::clip_segments(&mut line, &mut system::values_on_curve(&eqs[0], g, strict.get(i) == Some(&true), dom, res2), 12);
                    }
                    let more = if pts.is_empty() { String::new() } else { format!("と、交わる点 {} 個", pts.len()) };
                    b.kind = format!("連立方程式の曲線（2 本の式が一部で重なる）{more}");
                    b.inner = mesh::merge(vec![mesh::Mesh { positions: line, ..Default::default() }, system::points_mesh(&pts)], true);
                    return Ok(b);
                }
                b.kind = format!("連立方程式の点（{} 個）", pts.len());
                b.inner = system::points_mesh(&pts);
            }
            _ => return Err("2D 表示では、等式は 2 本までにしてください".into()),
        },
    }
    Ok(b)
}

/// 所属の式に、等式のかたまり（曲線・点）があるか（位相の演算の木は含めない）
fn has_equation(set: &boundary::SetScene) -> bool {
    matches!(&set.root, boundary::Node::Dnf(cs) if cs.iter().flatten().any(|l| l.rel == logic::Op::Eq))
}

/// 領域と曲線・点の和（文書 26 の SN8）の線と印から、領域の外の曲線と、離れた点を取り出して、添えの線・点にする（#121 と同じ見せ方）。
/// 残るのは領域の縁の線と、縁の開いた所に乗る点。両側（点はまわり 8 方向）が集合の外なら、領域の縁ではない。
/// 実線の途中にあって、破線は来ていない点の印は捨てる（同じ縁を 2 つの式で書いた和 $x^2 + y^2 = 1$・$\sqrt{x^2 + y^2} < 1$ で、弦のたわみのために付く）
fn split_thin_parts(set: &boundary::SetScene, o: &mut boundary::Outline2d, dom: mesh::Domain, n: usize) -> Vec<f32> {
    let delta = 1e-4 * set.size;
    let near = 0.05 * (0..2).map(|a| (dom.hi[a] - dom.lo[a]) / n.max(2) as f64).fold(f64::INFINITY, f64::min);
    let mut parts: Vec<Vec<f32>> = Vec::new();
    let lines = std::mem::take(&mut o.solid);
    let xs: Vec<&[f32]> = lines.chunks_exact(3).collect();
    // 点が、折れ線の上（`middle` なら、端でない所）にあるか
    let on_line = |line: &[&[f32]], c: [f64; 2], middle: bool| {
        line.split(|p| !p[0].is_finite()).filter(|r| r.len() > 1).any(|run| {
            let at = |p: &[f32]| [origin::abs64(p[0], 0), origin::abs64(p[1], 1)];
            let far = |p: [f64; 2]| (p[0] - c[0]).hypot(p[1] - c[1]) > near;
            let (first, last) = (at(run[0]), at(run[run.len() - 1]));
            let closed = (first[0] - last[0]).hypot(first[1] - last[1]) <= near;
            (!middle || closed || (far(first) && far(last)))
                && run.windows(2).any(|w| {
                    let (a, b) = (at(w[0]), at(w[1]));
                    let d = [b[0] - a[0], b[1] - a[1]];
                    let t = (((c[0] - a[0]) * d[0] + (c[1] - a[1]) * d[1]) / (d[0] * d[0] + d[1] * d[1]).max(1e-300)).clamp(0.0, 1.0);
                    !far([a[0] + t * d[0], a[1] + t * d[1]])
                })
        })
    };
    let dashed: Vec<&[f32]> = o.dashed.chunks_exact(3).collect();
    for run in xs.split(|p| !p[0].is_finite()).filter(|r| r.len() > 1) {
        // 折れ線は 1 つの種類なので、いちばん長い線分の中点の両側で見る
        let at = |p: &[f32]| [origin::abs64(p[0], 0), origin::abs64(p[1], 1), 0.0];
        let longest = run.windows(2).map(|w| (at(w[0]), at(w[1]))).max_by(|a, b| {
            let len = |s: &([f64; 3], [f64; 3])| (s.1[0] - s.0[0]).hypot(s.1[1] - s.0[1]);
            len(a).total_cmp(&len(b))
        });
        let Some((a, b)) = longest else { continue };
        let (d, len) = ([b[0] - a[0], b[1] - a[1]], (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-300));
        let side = |s: f64| [0.5 * (a[0] + b[0]) - s * d[1] / len, 0.5 * (a[1] + b[1]) + s * d[0] / len, 0.0];
        let flat: Vec<f32> = run.iter().flat_map(|p| p.iter().copied()).collect();
        if set.member(&[side(delta), side(-delta)]).contains(&true) {
            if !o.solid.is_empty() {
                o.solid.extend_from_slice(&[f32::NAN; 3]);
            }
            o.solid.extend(flat);
        } else {
            parts.push(flat);
        }
    }
    for p in std::mem::take(&mut o.marks).chunks_exact(3) {
        let c = [origin::abs64(p[0], 0), origin::abs64(p[1], 1)];
        if on_line(&xs, c, true) && !on_line(&dashed, c, false) {
            continue;
        }
        let ring: Vec<[f64; 3]> = (0..8)
            .map(|k| {
                let t = (k as f64 + 0.37) * std::f64::consts::FRAC_PI_4;
                [c[0] + delta * t.cos(), c[1] + delta * t.sin(), 0.0]
            })
            .collect();
        if set.member(&ring).contains(&true) {
            o.marks.extend_from_slice(p);
        } else {
            parts.push([p, p].concat());
        }
    }
    parts.join(&[f32::NAN; 3][..])
}

/// 標本の間に隠れた細い山・谷（y = 1/(1 + 10²⁰ (x − 0.234567)²) の高さ 1 の山。幅 10⁻¹⁰ で、どの標本にも乗らない。#206）を曲線に足す。
/// 導関数 f′ を記号微分して 1,000 点で調べ（符号の変わる所が 200 を超える波打つ式は調べない）、符号が変わる所を二分法で詰めて極値の点 x* を求める。そこでの f(x*) が、
/// 曲線（両隣の頂点を結んだ線分）から `tol` より離れていれば、頂点 (x*, f(x*)) を曲線に差し込む。
/// すぐ隣の値のどちらかが f(x*) から離れていれば、1 点だけの値か跳びの端なので差し込まない（曲線とその点が縦線でつながる。
/// $y = x^2\ (x < 1),\ 3 - x$ の x = 1 では、左の枝の端 (1, 1) の前に (1, 2) が入って、跳びの両側がつながっていた）
fn add_narrow_extrema(positions: &mut Vec<f32>, expr: &parser::Expr, prog: &eval::Program, names: &[String; 3], axis: usize, params: &eval::Params, dom: mesh::Domain, tol: f64) {
    if timing::is_paused() {
        return;
    }
    let free = usize::from(axis == 0);
    let var = &names[free];
    let section = expr.substitute(&|name| (name == names[2]).then_some(parser::Expr::Num(0.0)));
    let Ok(d) = diff::diff(&section, var) else { return };
    let Ok(dp) = eval::Program::compile_with(&d, &[var.as_str()], params) else { return };
    let (lo, hi) = (dom.lo[free], dom.hi[free]);
    let n = 1000;
    let xs: Vec<f64> = (0..=n).map(|k| lo + (hi - lo) * k as f64 / n as f64).collect();
    let eval_d = |pts: &[f64]| {
        let mut out = vec![num_complex::Complex64::new(0.0, 0.0); pts.len()];
        dp.eval_batch(&[pts], &mut out);
        out.iter().map(|v| eval::as_real(*v)).collect::<Vec<f64>>()
    };
    let ds = eval_d(&xs);
    // 符号が変わる所（多すぎる式は、細い山を探すまでもなく波打っているので調べない）
    let brackets: Vec<(f64, f64, bool)> = (0..n)
        .filter(|&k| ds[k].is_finite() && ds[k + 1].is_finite() && ds[k] != 0.0 && ds[k + 1] != 0.0 && (ds[k] < 0.0) != (ds[k + 1] < 0.0))
        .map(|k| (xs[k], xs[k + 1], ds[k] < 0.0))
        .collect();
    if brackets.is_empty() || brackets.len() > 200 {
        return;
    }
    // 二分法（まとめて計算する）
    let (mut l, mut r): (Vec<f64>, Vec<f64>) = brackets.iter().map(|b| (b.0, b.1)).unzip();
    for _ in 0..60 {
        let mids: Vec<f64> = l.iter().zip(&r).map(|(a, b)| 0.5 * (a + b)).collect();
        let dm = eval_d(&mids);
        for (k, (&m, v)) in mids.iter().zip(dm).enumerate() {
            if !v.is_finite() {
                continue;
            }
            if (v < 0.0) == brackets[k].2 {
                l[k] = m;
            } else {
                r[k] = m;
            }
        }
    }
    let extrema: Vec<f64> = l.iter().zip(&r).map(|(a, b)| 0.5 * (a + b)).collect();
    let ys = holes::curve_samples(prog, &extrema);
    for (x, y) in extrema.into_iter().zip(ys) {
        if !y.is_finite() || y < dom.lo[axis] - (dom.hi[axis] - dom.lo[axis]) || y > dom.hi[axis] + (dom.hi[axis] - dom.lo[axis]) {
            continue;
        }
        // 曲線の頂点の列（NaN で区切る）のうち、x を挟む隣り合った頂点
        let count = positions.len() / 3;
        let at = |k: usize, c: usize| origin::abs64(positions[3 * k + c], c);
        let Some(k) = (0..count.saturating_sub(1)).find(|&k| {
            at(k, 0).is_finite() && at(k + 1, 0).is_finite() && at(k, free) <= x && x <= at(k + 1, free) && at(k, free) < at(k + 1, free)
        }) else {
            continue;
        };
        let t = (x - at(k, free)) / (at(k + 1, free) - at(k, free));
        let line = at(k, axis) + t * (at(k + 1, axis) - at(k, axis));
        if (y - line).abs() <= tol {
            continue;
        }
        let near = 4.0 * f64::EPSILON * x.abs().max(1e-3 * (hi - lo));
        if holes::curve_samples(prog, &[x - near, x + near]).iter().any(|v| (v - y).abs() > 0.5 * (y - line).abs()) {
            continue;
        }
        let mut p = [0.0f32; 3];
        p[free] = origin::pos32(x, free);
        p[axis] = origin::pos32(y, axis);
        positions.splice(3 * (k + 1)..3 * (k + 1), p);
    }
}

/// 曲線（2 点と NaN の組の列）のうち、長さが `min` より短い線分を捨てる（長さ 0 の点はそのまま）
fn drop_slivers(pos: &mut Vec<f32>, min: f64) {
    let mut out = Vec::with_capacity(pos.len());
    for seg in pos.chunks(9) {
        if seg.len() == 9 && seg[..6].iter().all(|v| v.is_finite()) {
            let len = ((seg[3] - seg[0]) as f64).hypot((seg[4] - seg[1]) as f64);
            if len > 0.0 && len < min {
                continue;
            }
        }
        out.extend_from_slice(seg);
    }
    *pos = out;
}

/// 2D の式が、表示範囲の格子（41 × 41 点と、ずらした 40 × 40 点）の定義される点の全部で 0（|F| ≤ 10⁻¹³）か（恒等式）
fn identically_zero_2d(prog: &eval::Program, dom: mesh::Domain) -> bool {
    let n = 41;
    let mut pts = Vec::with_capacity(2 * n * n);
    for k in 0..n * n {
        let (i, j) = ((k % n) as f64, (k / n) as f64);
        let at = |a: usize, t: f64| dom.lo[a] + (dom.hi[a] - dom.lo[a]) * t;
        pts.push([at(0, i / (n - 1) as f64), at(1, j / (n - 1) as f64), 0.0]);
        pts.push([at(0, (i + 0.37) / n as f64), at(1, (j + 0.61) / n as f64), 0.0]);
    }
    let vals = system::values_of(prog)(&pts);
    let defined: Vec<f64> = vals.into_iter().filter(|v| v.is_finite()).collect();
    !defined.is_empty() && defined.iter().all(|v| v.abs() <= 1e-13)
}

/// 折れ目・符号のある 2D の式の、面積をもって F = 0 になる所（塗る領域）と、残りの曲線。無ければ None。
/// 41 × 41 の点のうち、まわりの 8 点（間隔の 1/4 離れた所）もすべて 0 のものがあれば、面積があるとみなす
fn flat_part_2d(prog: &eval::Program, sides: Option<&[parser::Expr; 2]>, ctx: &Ctx, n: usize) -> Option<(mesh::Mesh, Vec<f32>)> {
    use crate::functions::Func;
    /// 0 とみなす値（1 の大きさの項の丸めの誤差より少し大きく）
    const ZERO: f64 = 1e-12;
    if !(prog.may_crease() || prog.branch_sites() > 0) {
        return None;
    }
    let (dom, k) = (ctx.dom, 41);
    let h = [0, 1].map(|a| (dom.hi[a] - dom.lo[a]) / k as f64);
    let mut values = system::values_of(prog);
    let pts: Vec<[f64; 3]> = (0..k * k).map(|i| [dom.lo[0] + h[0] * ((i % k) as f64 + 0.37), dom.lo[1] + h[1] * ((i / k) as f64 + 0.61), 0.0]).collect();
    let flat: Vec<[f64; 3]> = pts.iter().zip(values(&pts)).filter(|(_, v)| v.abs() <= ZERO).map(|(p, _)| *p).collect();
    let around: Vec<[f64; 3]> = flat
        .iter()
        .flat_map(|p| (0..9).map(move |i| [p[0] + 0.25 * h[0] * ((i % 3) as f64 - 1.0), p[1] + 0.25 * h[1] * ((i / 3) as f64 - 1.0), 0.0]))
        .collect();
    let near = values(&around);
    let mut solid: Vec<([f64; 3], f64)> = Vec::new();
    for (p, v) in around.chunks_exact(9).zip(near.chunks_exact(9)) {
        if v.iter().all(|v| v.abs() <= ZERO) {
            // 丸めの誤差より小さい 0 でない値は、本当に小さい値（e^(−30|x|)）: 0 ではない
            if v.iter().any(|v| *v != 0.0 && v.abs() < 1e-20) {
                return None;
            }
            solid.extend(p.iter().copied().zip(v.iter().map(|v| v.abs())));
        }
    }
    if solid.is_empty() {
        return None;
    }
    // 高い精度では 0 でない（桁落ち）なら、面積のある解ではない
    solid.sort_by(|a, b| b.1.total_cmp(&a.1));
    if sides.is_some_and(|s| cancelled_at(s, prog, ctx, solid.iter().map(|p| p.0).collect())) {
        return None;
    }
    // 折れ目が絶対値・max・min だけなら、場合ごとの条件で、縁と残りの線をちょうど作る
    if let Some(s) = sides.filter(|_| prog.branch_sites() == 0) {
        let shown = ctx.space.shown();
        let vars: Vec<&str> = shown.iter().map(String::as_str).collect();
        if let Some(pieces) = crease_regions::split(s, &vars, &ctx.space.with_hidden(ctx.params), &pts) {
            let (region, extra) = crease_regions::flat(&pieces, prog, dom, n);
            if !region.indices.is_empty() {
                return Some((region, extra));
            }
        }
    }
    let region = mesh::Field::region_strict(&[prog.level_of(Func::Abs, ZERO)], &[false]).cap(dom, 2, 0.0, true, n);
    if region.indices.is_empty() {
        return None;
    }
    // 残りの曲線: 線分の真ん中で F がほとんど 0 で、塗った所の中でないもの（sgn x = 1 の飛ぶ線 x = 0 は解ではない）
    let line = mesh::implicit_curve_2d(prog, dom, 2 * n).positions;
    let mut extra: Vec<f32> = Vec::new();
    for w in line.windows(6).step_by(3).filter(|w| w.iter().all(|v| v.is_finite())) {
        let at = |c: usize| 0.5 * (origin::abs64(w[c], c) + origin::abs64(w[c + 3], c));
        let mid = [at(0), at(1), 0.0];
        let on = values(&[mid])[0].abs();
        let e = 0.02;
        let beside = values(&[[mid[0] - e * h[0], mid[1], 0.0], [mid[0] + e * h[0], mid[1], 0.0], [mid[0], mid[1] - e * h[1], 0.0], [mid[0], mid[1] + e * h[1], 0.0]]);
        if on <= 1e-3 && !beside.iter().any(|v| v.abs() <= ZERO) {
            extra.extend_from_slice(w);
            extra.extend_from_slice(&[f32::NAN; 3]);
        }
    }
    Some((region, extra))
}

/// 両辺の差が、定義される所のどこでも同じ 0 でない数と示せる等式なら、答えの文。数値で差が揃っている式だけを、式の計算で確かめる
fn never_equal(sides: &[parser::Expr; 2], prog: &eval::Program, ctx: &Ctx, dims: usize) -> Option<String> {
    // 隠れた座標を使う式は、今の断面で成り立つ点が無いだけ（zw = 1 の w = 0 の断面）
    let hidden = |k: usize| !ctx.space.axes.contains(&k);
    if (0..ctx.space.dims).filter(|k| hidden(*k)).any(|k| sides.iter().any(|e| e.uses_var(&equation::coord_name(k)))) {
        return None;
    }
    let (dom, n) = (ctx.dom, 5);
    let at = |a: usize, k: usize| if a < dims { dom.lo[a] + (dom.hi[a] - dom.lo[a]) * (k as f64 + [0.37, 0.61, 0.29][a]) / n as f64 } else { 0.0 };
    let pts: Vec<[f64; 3]> = (0..n * n * if dims > 2 { n } else { 1 }).map(|k| [at(0, k % n), at(1, k / n % n), at(2, k / (n * n))]).collect();
    let values: Vec<f64> = system::values_of(prog)(&pts).into_iter().filter(|v| v.is_finite()).collect();
    // 有理数 1 つに揃っているか（式の計算の相手にできる数だけ）
    let gap = (values.first()? * 720.0).round() / 720.0;
    if gap == 0.0 || values.iter().any(|v| (v - gap).abs() > 1e-9 * (1.0 + gap.abs())) {
        return None;
    }
    let shown = ctx.space.shown();
    let difference = |sign: f64| {
        let gap = parser::Expr::Bin(parser::BinOp::Div, Box::new(parser::Expr::Num((gap * sign * 720.0).round())), Box::new(parser::Expr::Num(720.0)));
        discrete::letters::proved(&sides[0], &parser::Expr::Bin(parser::BinOp::Add, Box::new(sides[1].clone()), Box::new(gap)), &shown[..], &[], &ctx.space.with_hidden(ctx.params))
    };
    // 差の向き（F = 左 − 右 か 右 − 左）は、式を立てた所による
    let sign = [1.0, -1.0].into_iter().find(|s| difference(*s))?;
    Some(format!("成り立たない（偽）。どの点でも、左辺 − 右辺 = {}", critical::num_text(gap * sign)))
}

/// 値が丸めの誤差で 0 から揺れる恒等式（$x^2-1=(x-1)(x+1)$・$\frac{x^2-1}{x-1}=x+1$）か。両辺の大きさに比べてどこでも小さい式だけを、式の計算で確かめる
fn rounded_identity(sides: Option<&[parser::Expr; 2]>, prog: &eval::Program, ctx: &Ctx, dims: usize) -> bool {
    /// 丸めの誤差とみなす、両辺の大きさとの比（差の大きさそのものでは見ない: 恒等式の両辺は [`claim::out_of_scale`] が 10¹⁵ 倍している）
    const NOISE: f64 = 1e-9;
    let Some(sides) = sides else { return false };
    let (dom, n) = (ctx.dom, 5);
    let at = |a: usize, k: usize| if a < dims { dom.lo[a] + (dom.hi[a] - dom.lo[a]) * (k as f64 + [0.37, 0.61, 0.29][a]) / n as f64 } else { 0.0 };
    let pts: Vec<[f64; 3]> = (0..n * n * if dims > 2 { n } else { 1 }).map(|k| [at(0, k % n), at(1, k / n % n), at(2, k / (n * n))]).collect();
    let gaps = system::values_of(prog)(&pts);
    if !gaps.iter().any(|v| v.is_finite()) {
        return false;
    }
    let shown = ctx.space.shown();
    let vars: Vec<&str> = shown.iter().map(String::as_str).collect();
    let params = ctx.space.with_hidden(ctx.params);
    let Ok(side) = eval::Program::compile_with(&sides[0], &vars, &params) else { return false };
    let small = |(v, l): (&f64, f64)| !v.is_finite() || !l.is_finite() || v.abs() <= NOISE * (1.0 + l.abs());
    gaps.iter().zip(system::values_of(&side)(&pts)).all(small) && discrete::letters::proved(&sides[0], &sides[1], &shown[..], &[], &params)
}

/// 桁落ちで f64 の値がどこでも 0 になる陰関数の種類（文書 21 の RD9）
pub const CANCELLED_KIND: &str = "陰関数（値が桁落ちで 0 になり、形を描けません）";

/// [`identically_zero_2d`] が恒等式とした F = l − r（`sides`）が、高い精度では 0 でないか（文書 21 の RD9。[`claim::cancelled_in_f64`]）。
/// 点は同じ格子の、F が定義される点から等しい間隔で 5 つ。高い精度で計算できなければ偽（今の判定のまま）
fn cancelled_2d(sides: &[parser::Expr; 2], prog: &eval::Program, ctx: &Ctx) -> bool {
    let (dom, n) = (ctx.dom, 41);
    let at = |a: usize, t: f64| dom.lo[a] + (dom.hi[a] - dom.lo[a]) * t;
    let pts: Vec<[f64; 3]> = (0..n * n).map(|k| [at(0, ((k % n) as f64 + 0.37) / n as f64), at(1, ((k / n) as f64 + 0.61) / n as f64), 0.0]).collect();
    cancelled_at(sides, prog, ctx, pts)
}

/// 3D の陰関数の格子（17³ 点。位置は格子の線からずらす）
fn grid_3d(dom: mesh::Domain) -> Vec<[f64; 3]> {
    let n = 17;
    let shift = [0.37, 0.61, 0.29];
    let at = |a: usize, k: usize| dom.lo[a] + (dom.hi[a] - dom.lo[a]) * (k as f64 + shift[a]) / n as f64;
    (0..n * n * n).map(|k| [at(0, k % n), at(1, (k / n) % n), at(2, k / (n * n))]).collect()
}

/// 3D の式が、表示範囲の格子（17³ 点）の定義される点の全部で 0（|F| ≤ 10⁻¹³）か（恒等式。2D の [`identically_zero_2d`] と同じ。文書 22 の RC4）
/// ふつうの面の式は、はじめの 1 段（17² 点）で 0 でない値が出るので、残りは計算しない（3D の陰関数のたびに通るので）
fn identically_zero_3d(prog: &eval::Program, dom: mesh::Domain) -> bool {
    let pts = grid_3d(dom);
    let mut values = system::values_of(prog);
    let (head, rest) = pts.split_at(17 * 17);
    let mut defined = false;
    for part in [head, rest] {
        for v in values(part).into_iter().filter(|v| v.is_finite()) {
            if v.abs() > 1e-13 {
                return false;
            }
            defined = true;
        }
    }
    defined
}

/// 3D の恒等式の種類（文書 22 の D5。主張の行の 3D と同じく、塗るのは 2D 表示だけ）
pub const IDENTITY_3D_KIND: &str = "陰関数（恒等式: 定義される所の全体。3D では描きません）";

/// [`cancelled_2d`] の、点 `pts` の中で F が定義される点から等しい間隔で 5 つを選んで確かめるもの（2D・3D）
fn cancelled_at(sides: &[parser::Expr; 2], prog: &eval::Program, ctx: &Ctx, pts: Vec<[f64; 3]>) -> bool {
    let vals = system::values_of(prog)(&pts);
    let defined: Vec<[f64; 3]> = pts.into_iter().zip(vals).filter(|(_, v)| v.is_finite()).map(|(p, _)| p).collect();
    if defined.is_empty() {
        return false;
    }
    let points: Vec<Vec<f64>> = (0..5).map(|i| defined[(2 * i + 1) * defined.len() / 10].to_vec()).collect();
    let shown = ctx.space.shown();
    let vars: Vec<&str> = shown.iter().map(String::as_str).collect();
    claim::cancelled_in_f64(&sides[0], &sides[1], &vars, &points, &ctx.space.with_hidden(ctx.params)) == Some(true)
}

/// [`identically_zero_2d`] の格子の、定義される点の全部でちょうど 0 か（丸めの誤差も無い恒等式）
fn exactly_zero_2d(prog: &eval::Program, dom: mesh::Domain) -> bool {
    let n = 41;
    let at = |a: usize, t: f64| dom.lo[a] + (dom.hi[a] - dom.lo[a]) * t;
    let pts: Vec<[f64; 3]> = (0..n * n).map(|k| [at(0, (k % n) as f64 / (n - 1) as f64), at(1, (k / n) as f64 / (n - 1) as f64), 0.0]).collect();
    system::values_of(prog)(&pts).into_iter().filter(|v| v.is_finite()).all(|v| v == 0.0)
}

/// 2D の曲線 F = 0（切り取る前の線 `whole`、切り取った後の線 `kept`）が、等号つきの不等式 G ≤ 0 の境目 G = 0 に接するだけの点
/// （[`system::tangent_points`]）のうち、ほかの不等式も満たし、残った曲線から 2 マスより離れたもの
fn inequality_touches_2d(eq: &eval::Program, cuts: &[eval::Program], strict: &[bool], whole: &[f32], kept: &[f32], dom: mesh::Domain, n: usize) -> Vec<[f64; 3]> {
    let points: Vec<[f64; 3]> = whole.chunks_exact(3).filter(|p| p[0].is_finite()).map(origin::abs3).collect();
    if points.is_empty() {
        return Vec::new();
    }
    let h = (0..2).map(|a| (dom.hi[a] - dom.lo[a]) / n.max(2) as f64).fold(f64::INFINITY, f64::min);
    let rest: Vec<[f64; 2]> = kept.chunks_exact(3).filter(|p| p[0].is_finite()).map(|p| [origin::abs64(p[0], 0), origin::abs64(p[1], 1)]).collect();
    let mut out: Vec<[f64; 3]> = Vec::new();
    for (g, &s) in cuts.iter().zip(strict) {
        if s {
            continue;
        }
        let gv = system::values_of(g)(&points);
        for p in system::tangent_points(eq, g, &points, &gv, [0, 1].map(|a| (dom.hi[a] - dom.lo[a]) / n.max(2) as f64)) {
            let inside = cuts.iter().zip(strict).all(|(c, &cs)| {
                let v = system::values_of(c)(&[p])[0];
                let eps = 1e-3 * strict_margin(c, dom);
                if cs { v < -eps } else { v <= eps }
            });
            let near = rest.iter().any(|q| (q[0] - p[0]).hypot(q[1] - p[1]) < 2.0 * h);
            if inside && !near && !out.iter().any(|q| (q[0] - p[0]).hypot(q[1] - p[1]) < 0.25 * h) {
                out.push(p);
            }
        }
    }
    out
}

/// 境目の線を切るとき、厳密な不等式 G < 0 を G ≤ −ε として扱う ε（表示範囲の z = 0 の 33 × 33 点での |G| の最大の 10⁻⁶ 倍。#139）。
/// 線の頂点は f32 なので、10⁻⁷ ほどずれる（0.3 は 0.30000001）。それより大きく、見えないほど小さく
fn strict_margin(g: &eval::Program, dom: mesh::Domain) -> f64 {
    let n = 33;
    let at = |a: usize, k: usize| dom.lo[a] + (dom.hi[a] - dom.lo[a]) * k as f64 / (n - 1) as f64;
    let pts: Vec<[f64; 3]> = (0..n * n).map(|k| [at(0, k % n), at(1, k / n), 0.0]).collect();
    (1e-6 * boundary::usual_size(&system::values_of(g)(&pts))).max(1e-300)
}

/// 3D の陰関数を光線で描くためのもの（[`Gpu3d`]）と、使えないときの理由（2D 表示では、画素ごとの描き方を使えない理由）。
/// 陰関数・不等式の領域でない式（陽関数・媒介変数表示など）は、もともと GPU の描き方の対象ではないので、理由も空
#[allow(clippy::too_many_arguments)]
fn gpu3d_of(
    plot: &equation::Plot,
    consts: &eval::Params,
    space: &equation::Space,
    flat: bool,
    hidden_on: bool,
    coord: bool,
    has_gpu2d: bool,
) -> (Option<Gpu3d>, String) {
    if coord {
        let implicit = matches!(plot, equation::Plot::Implicit { .. } | equation::Plot::System { .. });
        return (None, if implicit { "座標系を使う式は、GPU の描き方では使えません".into() } else { String::new() });
    }
    if flat {
        let reason = if has_gpu2d {
            String::new()
        } else {
            match plot {
                equation::Plot::Implicit { prog, .. } => prog_reason(prog),
                equation::Plot::System { eqs, cuts, .. } => eqs.iter().chain(cuts).map(prog_reason).find(|r| !r.is_empty()).unwrap_or_else(|| "この式は 2D の画素ごとの描き方では使えません".into()),
                _ => String::new(),
            }
        };
        return (None, reason);
    }
    if hidden_on {
        let implicit = matches!(plot, equation::Plot::Implicit { .. });
        return (None, if implicit { "表示していない座標の見せ方を使う式は、GPU の描き方では使えません".into() } else { String::new() });
    }
    let equation::Plot::Implicit { prog, gpu, .. } = plot else {
        return (None, String::new());
    };
    let Some(g) = gpu else { return (None, prog_reason(prog)) };
    let idx: Vec<usize> = (g.dims..g.dims + g.params.len()).collect();
    match g.prog.to_glsl(&eval::GlslOptions { name: "gR".into(), params: idx, ..Default::default() }) {
        Ok(code) => {
            let values = g.params.iter().map(|n| consts.get(n).map_or(0.0, |c| c.re)).collect();
            (Some(Gpu3d { glsl: code.source(), params: g.params.clone(), values, affine: space.gpu_affine(), axes: space.axes, hidden: space.gpu_hidden() }), String::new())
        }
        Err(e) => (None, e),
    }
}

/// GPU（f32）では桁が足りない式を、GPU を使わずメッシュで描く理由（文書 22 の RC3・D3。⚙ の描画の方法の欄に出る）
pub const F32_REASON: &str = "桁の多い打ち消しがあり、GPU（f32）では計算できないのでメッシュで描きます";

/// GPU（2D の画素ごと・3D の光線）で描く式のどれかが、f32 で桁が足りないか（文書 22 の RC3）。
/// 2D は等式・不等式・値の塗り（縦の座標は切り口の位置。値の塗りは `paint_pos`、ほかはずらした式の 0）、3D は陰関数。
/// 確かめる式は、パラメータを今の値で畳み込んだ式（uniform で渡す GLSL も、今の値ではこの式と同じ値。スライダーを動かした後の頼みで決め直す）
fn gpu_f32_unreliable(plot: &equation::Plot, dom: mesh::Domain, flat: bool, paint_pos: f64) -> bool {
    use equation::Plot as P;
    if !flat {
        return matches!(plot, P::Implicit { prog, .. } if f32_unreliable(prog, dom, None));
    }
    match plot {
        P::Implicit { prog, .. } | P::Explicit { prog, .. } => f32_unreliable(prog, dom, Some(0.0)),
        P::System { eqs, cuts, .. } => eqs.iter().chain(cuts).any(|p| f32_unreliable(p, dom, Some(0.0))),
        // 値の塗り: 場合分けが 1 つだけの式（3 重積分の図）は、GPU と同じく値と領域の不等式に分けて確かめる
        P::Scalar { prog, .. } => match prog.single_case() {
            Some((v, cuts, _)) => std::iter::once(&v).chain(&cuts).any(|p| f32_unreliable(p, dom, Some(paint_pos))),
            None => f32_unreliable(prog, dom, Some(paint_pos)),
        },
        _ => false,
    }
}

/// 式を f32 で計算すると（[`eval::Program::eval_batch_f32`]）、表示範囲の格子（2D は 41 × 41、3D は 17³。位置は格子の線からずらす）の
/// f64 で定義される点のうち 2 % を超えて値が崩れるか（文書 22 の D3）。崩れる点: f64 で 0 でない値が、f32 で 0・±∞・NaN になるか、符号が逆になる。
/// ±∞ は符号が合っていても崩れる（GPU は ∞・NaN の画素の区間を「0 を含むかもしれない」として塗る。x⁴⁰ + y⁴⁰ = 1 を ±12 で描くと、
/// |x| > 9.1 の帯を全部塗った）。0 も同じ（e¹⁰⁰ˣ = e¹⁰⁰ʸ は x, y < −0.87 で両辺が f32 の 0 に流れ、その所を全部塗った。f64 の値は 10⁻³⁸ より小さいが 0 でない）。
/// f64 でちょうど 0 の点（面積のある解）は比べない。`flat_z` は 2D の縦の座標の値（None なら 3D）。GPU に移せない式・変数が 3 つより多い式は偽
pub fn f32_unreliable(prog: &eval::Program, dom: mesh::Domain, flat_z: Option<f64>) -> bool {
    let nv = prog.vars().len();
    if nv > 3 {
        return false;
    }
    let n = if flat_z.is_some() { 41 } else { 17 };
    let total = if flat_z.is_some() { n * n } else { n * n * n };
    let shift = [0.37, 0.61, 0.29];
    let at = |a: usize, k: usize| dom.lo[a] + (dom.hi[a] - dom.lo[a]) * (k as f64 + shift[a]) / n as f64;
    let mut cols: [Vec<f64>; 3] = Default::default();
    for k in 0..total {
        cols[0].push(at(0, k % n));
        cols[1].push(at(1, (k / n) % n));
        cols[2].push(flat_z.unwrap_or_else(|| at(2, k / (n * n))));
    }
    let inputs: Vec<&[f64]> = cols.iter().take(nv).map(Vec::as_slice).collect();
    let Some(low) = prog.eval_batch_f32(&inputs, total) else { return false };
    let mut exact = vec![0.0; total];
    prog.eval_batch_real(&inputs, &mut exact);
    let (mut defined, mut bad) = (0usize, 0usize);
    for (&v, &w) in exact.iter().zip(&low) {
        if !v.is_finite() {
            continue;
        }
        defined += 1;
        let broken = v != 0.0 && (!w.is_finite() || w == 0.0 || (w > 0.0) != (v > 0.0));
        bad += usize::from(broken);
    }
    defined > 0 && bad * 50 > defined
}

/// 式が GPU の描き方に移せない理由（移せるなら空）
fn prog_reason(prog: &eval::Program) -> String {
    prog.to_glsl(&eval::GlslOptions::default()).err().unwrap_or_default()
}

/// [`gpu2d::scene_affine`] の図形に、画素の座標から式の座標への 1 次式とパラメータの名前を入れる（値は [`plot`] で入れる）
fn with_affine(mut s: gpu2d::Scene2d, space: &equation::Space, params: &[String]) -> gpu2d::Scene2d {
    s.affine = space.gpu_affine();
    s.hidden = space.gpu_hidden();
    s.params = params.to_vec();
    s
}

/// [`MeshResult::undefined_note`] の文。パラメータを使う行は、その値を添える（「a = 0 では、…」）
fn undefined_text(used: &[String], consts: &eval::Params) -> String {
    let short = |v: f64| -> String {
        let s = format!("{:.6}", v + 0.0);
        let s = if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s };
        if s == "-0" { "0".into() } else { s.replace('-', "−") }
    };
    let vals: Vec<String> = used
        .iter()
        .filter_map(|n| {
            let c = consts.get(n)?;
            let v = if c.im == 0.0 { short(c.re) } else { format!("{} {} {}i", short(c.re), if c.im < 0.0 { "−" } else { "+" }, short(c.im.abs())) };
            Some(format!("{n} = {v}"))
        })
        .collect();
    let base = "値がどこでも定義されません（0 で割る・値が無限大になるなど）";
    if vals.is_empty() { base.into() } else { format!("{} では、{base}", vals.join("・")) }
}

/// ≠ で除いた所 h = 0（`hs` のどれか）を示す。曲線なら、線分が h = 0 を横切る点（はさみうち法で寄せる）を白丸の点にし、
/// 面・領域なら、三角形ごとに h = 0 の線分を求めて点線にする。曲線が h = 0 の上を走っている（頂点の半分以上で h = 0）なら、
/// 曲線全体が除かれる（3 つ目の値が true）。戻り値は（白丸の点, 点線の線分, 曲線全体が除かれるか）
fn mark_excluded<'a>(mesh: &mesh::Mesh, curve: bool, hs: impl Iterator<Item = &'a eval::Program>) -> (Vec<f32>, Vec<f32>, bool) {
    let mut hs = hs.peekable();
    if hs.peek().is_none() {
        return (Vec::new(), Vec::new(), false);
    }
    let pts: Vec<[f64; 3]> = mesh.positions.chunks_exact(3).map(origin::abs3).collect();
    let eval_at = |h: &eval::Program, q: &[[f64; 3]]| -> Vec<f64> {
        let cols: [Vec<f64>; 3] = [0, 1, 2].map(|c| q.iter().map(|p| p[c]).collect());
        let mut out = vec![num_complex::Complex64::new(0.0, 0.0); q.len()];
        h.eval_batch(&[&cols[0], &cols[1], &cols[2]], &mut out);
        out.iter().map(|v| if v.im.abs() <= 1e-9 * v.re.abs().max(1.0) { v.re } else { f64::NAN }).collect()
    };
    let lerp = |a: [f64; 3], b: [f64; 3], t: f64| [0, 1, 2].map(|c| a[c] + t * (b[c] - a[c]));
    let (mut holes, mut dashed) = (Vec::new(), Vec::new());
    for h in hs {
        let v = eval_at(h, &pts);
        if curve {
            let zeros = v.iter().filter(|x| **x == 0.0).count();
            if zeros * 2 > v.iter().filter(|x| x.is_finite()).count() {
                return (Vec::new(), Vec::new(), true);
            }
            // 符号が変わる線分（はさみうち法で 30 回寄せる）と、ちょうど 0 の頂点
            let mut found: Vec<[f64; 3]> = Vec::new();
            let mut segs: Vec<([f64; 3], [f64; 3], f64, f64)> = Vec::new();
            for k in 0..pts.len().saturating_sub(1) {
                let (a, b) = (v[k], v[k + 1]);
                if !(a.is_finite() && b.is_finite()) {
                    continue;
                }
                if a == 0.0 {
                    found.push(pts[k]);
                } else if a * b < 0.0 {
                    segs.push((pts[k], pts[k + 1], a, b));
                }
            }
            if let Some(&last) = v.last() {
                if last == 0.0 {
                    found.push(pts[pts.len() - 1]);
                }
            }
            for _ in 0..30 {
                if segs.is_empty() {
                    break;
                }
                let mids: Vec<[f64; 3]> = segs.iter().map(|&(a, b, fa, fb)| lerp(a, b, fa / (fa - fb))).collect();
                let fm = eval_at(h, &mids);
                for (s, (m, f)) in segs.iter_mut().zip(mids.iter().zip(fm)) {
                    if !f.is_finite() || f == 0.0 {
                        if f == 0.0 {
                            found.push(*m);
                        }
                        s.0 = *m;
                        s.1 = *m;
                        s.2 = 0.0;
                        s.3 = 0.0;
                    } else if f * s.2 < 0.0 {
                        (s.1, s.3) = (*m, f);
                    } else {
                        (s.0, s.2) = (*m, f);
                    }
                }
                segs.retain(|s| s.2 != 0.0 || s.0 != s.1);
                // 寄り切った（端の値がとても小さい）線分は、点を決める
                segs.retain(|&(a, b, fa, fb)| {
                    let done = (0..3).all(|c| (a[c] - b[c]).abs() <= 1e-12 * (1.0 + a[c].abs()));
                    if done {
                        found.push(lerp(a, b, fa / (fa - fb)));
                    }
                    !done
                });
            }
            for (a, b, fa, fb) in segs {
                found.push(if fa == fb { a } else { lerp(a, b, fa / (fa - fb)) });
            }
            for p in found.into_iter().take(500) {
                holes.extend(origin::p32(p));
            }
        } else {
            for t in mesh.indices.chunks_exact(3) {
                let ids = [t[0] as usize, t[1] as usize, t[2] as usize];
                let f = ids.map(|i| v[i]);
                if !f.iter().all(|x| x.is_finite()) {
                    continue;
                }
                let mut cross = Vec::with_capacity(2);
                for (i, j) in [(0, 1), (1, 2), (2, 0)] {
                    if (f[i] < 0.0) != (f[j] < 0.0) {
                        cross.push(lerp(pts[ids[i]], pts[ids[j]], f[i] / (f[i] - f[j])));
                    }
                }
                if let [a, b] = cross[..] {
                    dashed.extend(origin::p32(a));
                    dashed.extend(origin::p32(b));
                    dashed.extend([f32::NAN; 3]);
                }
            }
        }
    }
    (holes, dashed, false)
}

/// 表示範囲に比べて小さい図形を、図形の周りだけの格子で作り直す（表示範囲を広げると粗くなるのを防ぐ）。
///
/// 格子のマスの数は表示範囲の 1 辺あたり `n` なので、表示範囲を 4 倍に広げると、半径 1 の球は 1 辺 4 マスほどで粗くなっていた。
/// まず表示範囲の格子で作り、できた面の外接箱（1.5 マスの余白つき）の 1 辺が表示範囲の 2/3 以下なら、その箱を立方体に広げた所
/// （表示範囲に収まるように寄せる）に同じマスの数の格子を置いて作り直す。作り直した面が箱の端（表示範囲の端でない所）に触れたら、
/// 粗い格子で見落とした部分が箱で切れたとみなして、表示範囲の格子の面のままにする。
///
/// 薄い図形・小さい図形は、表示範囲の格子では一部しか（まったく）見つからないことがある。`conds`（面の上で成り立つ条件）を渡すと、
/// 解を必ず含む箱（[`solution_box`]）と比べて、できた面が届いていなければ、その箱で作り直す
fn fit_to_shape(dom: mesh::Domain, n: usize, conds: &[Cond], make: impl Fn(mesh::Domain) -> mesh::Mesh) -> mesh::Mesh {
    let n = n.max(2) as f64;
    let side = |d: &mesh::Domain| (0..3).map(|a| d.hi[a] - d.lo[a]).fold(0.0, f64::max);
    let (mut best, mut box_) = (make(dom), dom);
    let first_lines = best.edge_lines.clone();
    // 周りだけの箱で作り直した面が箱の端に触れた（粗い格子で落ちていた部分がある）
    let mut missed = false;
    // 1 回目は表示範囲の 2/3 以下になるとき。粗い格子の余白（1.5 マス）が大きいので、作り直した面でもう一度だけ詰める（8 割以下になるとき）
    for shrink in [2.0 / 3.0, 0.8] {
        let Some((lo, hi)) = bounds(&best.positions) else { break };
        let pad = 1.5 * side(&box_) / n;
        let ext = (0..3).map(|a| (hi[a] - lo[a]) + 2.0 * pad).fold(0.0, f64::max);
        if !(ext > 0.0 && ext <= side(&box_) * shrink) {
            break;
        }
        let mut fit = dom;
        for a in 0..3 {
            if ext < dom.hi[a] - dom.lo[a] {
                let upper = (dom.hi[a] - ext).max(dom.lo[a]);
                let l = (0.5 * (lo[a] + hi[a]) - 0.5 * ext).clamp(dom.lo[a], upper);
                fit.lo[a] = l;
                fit.hi[a] = l + ext;
            }
        }
        let next = make(fit);
        let Some((lo2, hi2)) = bounds(&next.positions) else { break };
        let tol = 0.5 * ext / n;
        let touches = (0..3).any(|a| (lo2[a] - fit.lo[a] < tol && fit.lo[a] > dom.lo[a] + tol) || (fit.hi[a] - hi2[a] < tol && fit.hi[a] < dom.hi[a] - tol));
        if touches {
            missed = true;
            break;
        }
        (best, box_) = (next, fit);
    }
    if let Some(sure) = solution_box(&dom, conds) {
        let cells = n;
        let ext = (0..3).map(|a| sure.hi[a] - sure.lo[a]).fold(0.0, f64::max) * (1.0 + 3.0 / cells);
        let mut fit = dom;
        for a in 0..3 {
            // 細長い図形では、マスも細長くする（縦横比 16 まで）。立方体の格子では、太さが 2 マスしかなく、尖った先が落ちる
            let side = ((sure.hi[a] - sure.lo[a]) * (1.0 + 3.0 / cells)).max(ext / 16.0);
            if side < dom.hi[a] - dom.lo[a] {
                fit.lo[a] = (0.5 * (sure.lo[a] + sure.hi[a]) - 0.5 * side).clamp(dom.lo[a], dom.hi[a] - side);
                fit.hi[a] = fit.lo[a] + side;
            }
        }
        // 面が `slack` より長く届いていない向きがあり、その先に解があるかもしれないか。箱は広めに出ることがある（区間の見積もりすぎ）ので、
        // 届いていない所だけをもう一度調べて、無いと示せたら作り直さない
        let short = |m: &mesh::Mesh, slack: f64| bounds(&m.positions).is_none_or(|(lo, hi)| {
            (0..3).any(|a| {
                let (mut below, mut above) = (sure, sure);
                below.hi[a] = lo[a] - slack;
                above.lo[a] = hi[a] + slack;
                [below, above].iter().any(|part| part.hi[a] > part.lo[a] && solution_box(part, conds).is_some())
            })
        });
        let slack = if missed { 0.5 * ext / cells } else { 2.0 * side(&box_) / cells };
        if ext > 0.0 && ext <= side(&dom) * (2.0 / 3.0) && short(&best, slack) {
            let next = make(fit);
            // 解を含む箱は広めに出ることがある（区間の見積もりすぎ）。作り直して広がったときだけ替える
            let wider = match (bounds(&best.positions), bounds(&next.positions)) {
                (None, new) => new.is_some() && has_inside(&next, conds),
                (Some((lo, hi)), Some((lo2, hi2))) => (0..3).any(|a| lo[a] - lo2[a] > ext / cells || hi2[a] - hi[a] > ext / cells),
                _ => false,
            };
            if wider {
                best = next;
            }
        }
    }
    // 面にならない特異点の線（mesh::singular::trace_singular_lines）は、表示範囲の格子で作った 1 回目のものを使う
    // （ローマ曲面のひげは面の外へ伸びるので、面の周りだけの箱では途中で切れる。線はニュートン法で寄せるので格子の粗さによらない）
    best.edge_lines = first_lines;
    best
}

/// 不等式だけの領域の面 `mesh` が、中身（どの条件もちょうど 0 でなく負の点）を囲んでいるか。頂点から両側へ少し動いた点で見る。
/// $(x^2+y^2-4)^2+z^2\le0$ のように線に縮んだ領域では、0 に触れるだけの面ができるが、中身は無い（線として描く。[`touching`]）
fn has_inside(mesh: &mesh::Mesh, conds: &[Cond]) -> bool {
    if conds.iter().any(|c| matches!(c, Cond::Zero(_))) || mesh.normals.len() != mesh.positions.len() {
        return true;
    }
    let Some((lo, hi)) = bounds(&mesh.positions) else { return false };
    let size = (0..3).map(|a| hi[a] - lo[a]).fold(0.0, f64::max);
    let mut pts: Vec<[f64; 3]> = Vec::new();
    for (p, n) in mesh.positions.chunks_exact(3).zip(mesh.normals.chunks_exact(3)) {
        let p = origin::abs3(p);
        for s in [1e-2, -1e-2, 1e-4, -1e-4] {
            pts.push([0, 1, 2].map(|c| p[c] + s * size * n[c] as f64));
        }
    }
    let mut inside = vec![true; pts.len()];
    for c in conds {
        for (i, v) in inside.iter_mut().zip(system::values_of(c.program())(&pts)) {
            *i &= v < 0.0;
        }
    }
    inside.contains(&true)
}

/// 面の上で成り立つ条件（変数は表示中の 3 つの座標）
#[derive(Clone, Copy)]
enum Cond<'a> {
    /// F = 0
    Zero(&'a eval::Program),
    /// G ≤ 0
    Below(&'a eval::Program),
}

impl<'a> Cond<'a> {
    fn program(&self) -> &'a eval::Program {
        match *self {
            Cond::Zero(p) | Cond::Below(p) => p,
        }
    }
}

/// `dom` の中の、条件を全部満たす点を必ず全部含む箱。表示範囲を二分しながら、区間演算で「この箱には無い」と示せた箱を捨て、
/// 残った箱を囲む。条件が無い・区間演算が使えない・どこにも無いと示せたときは None
fn solution_box(dom: &mesh::Domain, conds: &[Cond]) -> Option<mesh::Domain> {
    use interval::Interval;
    if conds.is_empty() || conds.iter().any(|c| !c.program().supports_interval() || c.program().vars().len() != 3) {
        return None;
    }
    // 命令の多い式は、手間がおよそ同じになるように箱を減らす
    let ops: usize = conds.iter().map(|c| c.program().op_count()).sum();
    let most = (4_000 * 40 / ops.max(40)).max(500);
    let may = |b: &[Interval; 3]| conds.iter().all(|c| {
        let v = c.program().eval_interval_dec(b);
        !v.is_empty() && v.lo <= 0.0 && (matches!(c, Cond::Below(_)) || v.hi >= 0.0)
    });
    mesh::surviving_box(dom.lo, dom.hi, most, &may).map(|(lo, hi)| mesh::Domain { lo, hi })
}

/// 頂点の外接箱（有限な頂点だけ）。頂点が無ければ None
fn bounds(positions: &[f32]) -> Option<([f64; 3], [f64; 3])> {
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for p in positions.chunks_exact(3) {
        if p.iter().all(|v| v.is_finite()) {
            for a in 0..3 {
                lo[a] = lo[a].min(origin::abs64(p[a], a));
                hi[a] = hi[a].max(origin::abs64(p[a], a));
            }
        }
    }
    lo[0].is_finite().then_some((lo, hi))
}

/// 回した陽関数を計算する範囲（表示中の座標で）: 回転の中心から表示範囲の角までの距離 ρ の、中心の周りの立方体。
/// 回転は中心からの距離を変えないので、どの角度に回しても表示範囲が欠けない（角度が変わっても計算し直さなくてよい）
fn rotated_domain(space: &equation::Space, dom: mesh::Domain) -> mesh::Domain {
    let c: Vec<f64> = space.axes.iter().map(|&a| space.center.get(a).copied().unwrap_or(0.0)).collect();
    let rho = (0..3)
        .map(|a| (dom.lo[a] - c[a]).abs().max((dom.hi[a] - c[a]).abs()).powi(2))
        .sum::<f64>()
        .sqrt();
    mesh::Domain { lo: [c[0] - rho, c[1] - rho, c[2] - rho], hi: [c[0] + rho, c[1] + rho, c[2] + rho] }
}

/// 媒介変数表示の、回転・射影する前の形（n 次元の点）。Worker が式ごとに持っておく
#[wasm_bindgen]
pub struct Shape {
    source: Option<Box<declare::source::Source>>,
    /// 点の色の範囲（隠れた座標の色。無ければ None）。射影し直しても同じ
    value_range: Option<(f64, f64)>,
    /// n 次元の点（媒介変数表示・回した陽関数）。回す前の形で作った陰関数なら None で、`local` を使う。
    /// 外側の境界（文書 16）は、射影のたびに寄せる段までするか（[`apparent_view`]）を中で差し替えるので RefCell
    inner: std::cell::RefCell<Option<mesh::NdShape>>,
    source_holes: Vec<f64>,
    source_dashed: Vec<f64>,
    local: Option<mesh::LocalMesh>,
    /// 2D 表示（射影した後で縦の座標を 0 にする）
    flat: bool,
    /// 2D 表示の切り口（射影した後で、平面との交わりの線にする）
    flat_slice: bool,
    explicit_used: Option<Vec<String>>,
    kind: String,
    /// [`MeshResult::undefined_note`]。射影し直しても同じ
    undefined_note: String,
    /// [`MeshResult::ellipsis_reading`]。射影し直しても同じ
    ellipsis_reading: String,
    params: Vec<String>,
    curve: bool,
    used_params: Vec<String>,
    /// 座標系（[`coord_system`]）。射影し直した後に同じ写像をかける
    coord: Option<coords::CoordMap>,
    /// 3D の陰関数を光線で描くためのもの（回す前の形のメッシュの結果にも載せる。載せないと描画側が光線の箱を捨てる）
    gpu3d: Option<Gpu3d>,
    /// 定数の式の値（[`MeshResult::values`]）。射影し直しても同じ
    values: Vec<f64>,
    /// 点での方向微分の確かめ（[`MeshResult::ddir_report`]）。射影し直しても同じ
    ddir: Option<directional::DirReport>,
    /// 複素積分の図（[`MeshResult::contour`]）。射影し直しても同じ
    contour: Option<contour::Report>,
    /// 位相（[`MeshResult::topology`]）。射影し直しても同じ
    topology: Vec<f64>,
    topology_available: bool,
    /// 次元（[`MeshResult::dimension`]）。射影し直しても同じ
    dimension: Dimension,
    /// 結び目の図（文書 1 の U4）。射影し直したときも、射影した曲線を切り直す
    knot_available: bool,
    knot_gap: f64,
    /// リーマン面（文書 1 の R2）。`riemann` が空でなければ、リーマン面の n 次元の点（回転だけなら射影し直せる。
    /// 表示する軸・断面の値が変わったら作り直す）
    riemann_available: u8,
    riemann: Vec<f64>,
    /// 外側の境界で、作ったときに説明（`kind`）に足した文。射影し直したら、新しい三角形の数の文に置き換える
    apparent_note: String,
}

#[wasm_bindgen]
impl Shape {
    /// 回転した陽関数から作った形か。そうなら、表示する軸・断面の値・回転の中心が変わると使い回せない
    #[wasm_bindgen(getter)]
    pub fn view_dependent(&self) -> bool {
        self.explicit_used.is_some() || !self.riemann.is_empty()
    }

    /// 回す前の形で作った陰関数か。そうなら、陰関数の細かさ・念入りに探すかでも形が変わる
    #[wasm_bindgen(getter)]
    pub fn implicit(&self) -> bool {
        self.local.is_some()
    }

    /// この形の project で規則格子の全頂点を残した場合だけ、画面側で三角形を再利用できる。
    /// 切り口・座標系・裏返す立体・細分した面・視点の後ろ等で欠ける面は通常どおり送る。
    pub fn regular_grid_side(&self, result: &MeshResult) -> usize {
        if self.flat || self.coord.is_some() {
            return 0;
        }
        let inner = self.inner.borrow();
        let Some(sh) = inner.as_ref() else { return 0 };
        let Some((m, _)) = &sh.grid else { return 0 };
        if sh.solid || sh.apparent.is_some() || sh.tris.is_some() || sh.dims == 0 || *m < 2 {
            return 0;
        }
        let count = sh.points.len() / sh.dims;
        // 範囲で切って三角形が減ったもの（点の数は同じこともある）は、規則格子ではない
        if count == 0 || result.inner.positions.len() != count * 3 || result.inner.indices.len() != count / (*m * *m) * 6 * (*m - 1) * (*m - 1) {
            return 0;
        }
        *m
    }

    /// 回転・表示する軸・表示範囲を変えて、もう一度3次元に射影する（式は計算し直さない）。
    /// 引数の意味は [`plot`] と同じ。
    /// 回転した陽関数で、新しい回転が「表示中の座標どうし」でなくなったときは
    /// "RECOMPUTE" というエラーを返す（傾いた座標系の陽関数・陰関数として計算し直す必要がある）
    pub fn project(
        &self,
        domain: &[f64],
        dims: u32,
        axes: &[u32],
        rotation: &[f64],
        center: &[f64],
        perspective: f64,
    ) -> Result<MeshResult, JsError> {
        let start = timing::now_ms();
        timing::reset();
        // 頂点を送る基準点（文書 3 の K0。plot と同じ決まり）
        let _origin = origin::Scope::enter(origin::choose(domain, self.flat));
        // 2D の切り口の位置（[`flat_position`]。plot と同じく、この 1 回だけ）。媒介変数表示の形は、射影した後でこの平面で切る
        let pos = take_flat_pos();
        let pos = if self.flat && self.flat_slice { pos } else { 0.0 };
        // 外側の境界・断面の設定（[`apparent_view`]。この 1 回だけ。呼ばれていなければ寄せる段までし、断面の値は作ったときのまま）
        let apparent_set = take_apparent_view();
        let fine = apparent_set.as_ref().map_or(true, |(_, fine)| *fine);
        let (space, dom) = self.space_for(domain, dims, axes, rotation, center)?;
        let view = space.view(perspective);
        let mut shape = self.inner.borrow_mut();
        // 外側の境界で、説明に足す新しい文（三角形の数・像に厚みがない）
        let mut note = None;
        // 断面が点・線だけのときの、添えの線・点
        let mut touch = Vec::new();
        let (mut inner, field, solid) = match (shape.as_mut(), &self.local) {
            (Some(sh), _) if sh.apparent.is_some() => {
                let a = sh.apparent.as_mut().expect("外側の境界");
                a.quality.fine = fine;
                // 断面: 新しい回転での隠れた座標の行と、スライダーの値（文書 16 の AC4）
                if let apparent::Mode::Section { row, value, .. } = &mut a.mode {
                    if let Some((h, r)) = space.hidden_row() {
                        *row = r;
                        if let Some(v) = apparent_set.as_ref().and_then(|(slice, _)| slice.get(h)) {
                            *value = *v;
                        }
                    }
                }
                let (mut m, closed) = apparent::project_closed(a, &view, dom);
                note = Some(std::mem::take(&mut m.note));
                if !self.flat {
                    touch = std::mem::take(&mut m.edge_lines);
                }
                (m, None, closed)
            }
            (Some(sh), _) => (mesh::project(sh, &view, dom), None, sh.solid),
            (None, Some(l)) => {
                let field = (!self.flat).then(|| (vec![l.field(&view, dom)], dom));
                (l.project(&view), field, false)
            }
            (None, None) => return Err(JsError::new("RECOMPUTE")),
        };
        drop(shape);
        let mut knot_lines = Vec::new();
        if self.flat {
            if self.knot_available && self.knot_gap > 0.0 && self.curve {
                knot_lines = inner.positions.clone();
                inner.positions = tube::diagram_cut(&inner.positions, self.knot_gap).0;
            }
            inner = flat_finish(inner, self.curve, self.flat_slice, pos);
        }
        let curve = self.curve || self.flat_slice;
        let (field, solid) = if let Some(c) = &self.coord {
            // 回した陽関数は作る範囲からはみ出して作るので切る（媒介変数表示は切らない。[`plot`] と同じ）
            if self.explicit_used.is_some() {
                coords::trim_to_domain(&mut inner, dom, curve, self.flat);
            }
            lift_to_slice(&mut [&mut inner.positions], pos);
            c.apply(&mut inner, curve, self.flat);
            (None, false)
        } else {
            (field, solid)
        };
        if !self.flat && !curve && self.coord.is_none() {
            inner.edge_lines = mesh::box_edge_lines(&inner, dom);
        }
        let end = timing::now_ms();
        record_stats(&mut inner, start, end, end);
        let mut result = self.result(inner, field, solid && !self.flat, None);
        result.knot_lines = knot_lines;
        result.extra = touch;
        if let Some(note) = note {
            // 作ったときの文（三角形の数など）を、この回転で作った境界の文に置き換える（AC1 の検査の不具合 6）
            if !self.apparent_note.is_empty() {
                result.kind = self.kind.replacen(&self.apparent_note, &note, 1);
            }
            result.apparent_note = note;
        }
        let marks = self.source_holes.chunks_exact(dims as usize).map(|p| view.apply(p));
        let size = (0..3).map(|a| (dom.hi[a] - dom.lo[a]).powi(2)).sum::<f64>().sqrt();
        append_visible_holes(&mut result.holes, marks, dom, self.flat, self.flat_slice && !self.curve, pos, size);
        // リーマン面の分岐点の印（文書 1 の R3。回したら射影し直す）
        let branch_marks = riemann_marks(&self.riemann, dims as usize).chunks_exact(dims as usize).map(|p| view.apply(p));
        append_visible_holes(&mut result.marks, branch_marks, dom, self.flat, false, pos, size);
        result.marks_target = result.marks.clone();
        if !curve {
            result.outline.1 = project_dashed(&self.source_dashed, dims as usize, &view, dom, self.flat);
        }
        if let Some(c) = &self.coord {
            lift_to_slice(&mut [&mut result.holes], pos);
            result.holes_target = c.apply_line(&mut result.holes, self.flat);
            result.outline_target.1 = c.apply_line(&mut result.outline.1, self.flat);
        }
        Ok(result)
    }

    /// 回す前の形で作った陰関数で、2D 表示でないなら true。メッシュを作り直さず、描画側で
    /// [`Shape::local_mesh`] のメッシュに [`Shape::transform`] の 1 次式を掛けて描ける
    #[wasm_bindgen(getter)]
    pub fn rigid(&self) -> bool {
        self.local.is_some() && !self.flat && self.coord.is_none()
    }

    /// 回す前の形のメッシュ（[`Shape::rigid`] のときだけ）
    pub fn local_mesh(&self) -> Option<MeshResult> {
        let l = self.local.as_ref().filter(|_| !self.flat && self.coord.is_none())?;
        let space = equation::Space::basic(l.dims, l.axes, vec![0.0; l.dims]);
        Some(self.result(l.project(&space.view(0.0)), None, false, None))
    }

    /// 回転だけを変えたときの、頂点に掛ける 1 次式（結果の `transform`）と切り口のふたの元（`take_field`）。メッシュは空。
    /// 引数の意味は [`Shape::project`] と同じ（遠近法は使わない）。回せないときは "RECOMPUTE" のエラー
    pub fn transform(&self, domain: &[f64], dims: u32, axes: &[u32], rotation: &[f64], center: &[f64]) -> Result<MeshResult, JsError> {
        let start = timing::now_ms();
        timing::reset();
        let Some(l) = self.local.as_ref().filter(|_| !self.flat && self.coord.is_none()) else {
            return Err(JsError::new("RECOMPUTE"));
        };
        let (view, dom) = self.view_for(domain, dims, axes, rotation, center, 0.0)?;
        let (m, t) = l.affine(&view);
        let tr = [m[0][0], m[0][1], m[0][2], t[0], m[1][0], m[1][1], m[1][2], t[1], m[2][0], m[2][1], m[2][2], t[2]];
        let mut inner = mesh::Mesh::default();
        let end = timing::now_ms();
        record_stats(&mut inner, start, end, end);
        Ok(self.result(inner, l.cap.then(|| (vec![l.field(&view, dom)], dom)), false, Some(tr)))
    }

    /// 結果の入れ物（式の説明などは、この形のものを使う）
    fn result(
        &self,
        mut inner: mesh::Mesh,
        field: Option<(Vec<mesh::Field>, mesh::Domain)>,
        solid: bool,
        transform: Option<[f64; 12]>,
    ) -> MeshResult {
        let lines = std::mem::take(&mut inner.edge_lines);
        let inner_complex_empty = inner.complex.is_empty();
        MeshResult {
            source: self.source.clone(),
            scene: None,
            locus: LocusMesh::default(),
            unfinished: String::new(),
            near: None,
            inner,
            origin: origin::origin(),
            flat: self.flat,
            flat_slice: self.flat_slice,
            // 点を作ってから切る形（曲面）なら、切り口の位置による
            uses_vertical: self.flat && self.flat_slice && !self.curve,
            outline: (lines, Vec::new()),
            outline_values: Vec::new(),
            vector_arrows: false,
            vivid: false,
        diverging: false,
        curvature_available: false,
        geodesic: Vec::new(),
        geodesic_vars: String::new(),
            outline_target: Default::default(),
            extra: Vec::new(),
            extra_target: Vec::new(),
            coord: None,
            value_range: self.value_range.filter(|_| !inner_complex_empty),
            value_paint: false,
            value_sign: 0,
            slice_area: Vec::new(),
            slice_volume: None,
            volume: None,
            volume_edge: Vec::new(),
            volume_box: Vec::new(),
            solid,
            field,
            shape: None,
            local: None,
            transform,
            explicit_used: None,
            kind: self.kind.clone(),
            undefined_note: self.undefined_note.clone(),
            ellipsis_reading: self.ellipsis_reading.clone(),
            params: self.params.clone(),
            curve: self.curve || self.flat_slice,
            shape_curve: self.curve,
            used_params: self.used_params.clone(),
            param: None,
            local_available: false,
            defs: Default::default(),
            gpu2d: None,
            // 光線の 1 次式は、回転だけが変わったら描画側が書き換える（setPlotTransform）。ここでは形を作ったときのまま
            gpu3d: self.gpu3d.clone(),
            class_info: Vec::new(),
            raster: None,
            fractal: None,
            fractal3d: Vec::new(),
            tiling: None,
            linear: None,
            quadratic_axes: Default::default(),
            values: self.values.clone(),
            ddir: self.ddir.clone(),
            contour: self.contour.clone(),
            topology: self.topology.clone(),
            topology_available: self.topology_available,
            dimension: self.dimension.clone(),
            knot_available: self.knot_available,
            knot_gap: self.knot_gap,
            knot_lines: Vec::new(),
            riemann_available: self.riemann_available,
            riemann: self.riemann.clone(),
            gpu_reason: String::new(),
            ode_states: Vec::new(),
            ode_var: String::new(),
            ode_t0: f64::NAN,
            holes: Vec::new(),
            holes_target: Vec::new(),
            marks: Vec::new(),
            marks_target: Vec::new(),
            jump_marks: 0,
            source_holes: Vec::new(),
            source_dashed: Vec::new(),
            limit: None,
            set_info: Vec::new(),
            set_outside: Vec::new(),
            set_probe: Vec::new(),
            set_probe_fill: Vec::new(),
            probe_available: false,
            set_components: Vec::new(),
            multiplicity: Vec::new(),
            multiplicity_available: false,
            inverse_branches: Box::default(),
            relation: Box::default(),
            components_available: false,
            pointwise: None,
            stage_series: false,
            set_accumulation: Vec::new(),
            multi: None,
            vector: None,
            vector_source: Vec::new(),
            preimage: None,
            apparent_note: String::new(),
        }
    }
}

impl Shape {
    /// 回転・射影の設定と表示範囲。回した陽関数・回す前の形で作った陰関数で、回転が条件を外れたら "RECOMPUTE" のエラー
    fn view_for(
        &self,
        domain: &[f64],
        dims: u32,
        axes: &[u32],
        rotation: &[f64],
        center: &[f64],
        perspective: f64,
    ) -> Result<(mesh::View, mesh::Domain), JsError> {
        let (space, dom) = self.space_for(domain, dims, axes, rotation, center)?;
        Ok((space.view(perspective), dom))
    }

    /// [`Shape::view_for`] の、射影の設定を作る前の座標の設定（断面の隠れた座標の行に使う）
    fn space_for(&self, domain: &[f64], dims: u32, axes: &[u32], rotation: &[f64], center: &[f64]) -> Result<(equation::Space, mesh::Domain), JsError> {
        let n = dims as usize;
        let dims_of = self.inner.borrow().as_ref().map_or_else(|| self.local.as_ref().map_or(0, |l| l.dims), |s| s.dims);
        if domain.len() != 6 || axes.len() != 3 || !many_axes::rotation_fits(n, rotation) || n != dims_of {
            return Err(JsError::new("内部エラー: 射影の指定が合っていません"));
        }
        let mut space = equation::Space::basic(n, [axes[0] as usize, axes[1] as usize, axes[2] as usize], vec![0.0; n]);
        space.rotation = rotation.to_vec();
        space.center = center.to_vec();
        if let Some(used) = &self.explicit_used {
            // 回した陽関数は、回転が無くなったら回さない陽関数として作り直す（陰関数は、回転が 0 でも回す前の形のまま描ける）
            let zero = self.inner.borrow().is_some() && space.rotation.iter().all(|&a| a == 0.0);
            if zero || !space.rotation_keeps_shown(used) {
                return Err(JsError::new("RECOMPUTE"));
            }
        }
        let dom = mesh::Domain { lo: [domain[0], domain[2], domain[4]], hi: [domain[1], domain[3], domain[5]] };
        Ok((space, dom))
    }
}

/// 陰関数・範囲で重ねた立体の中身。切り口の位置だけが変わったときは、これで切り口のふただけを作り直す
#[wasm_bindgen]
pub struct CapSource {
    inner: Vec<mesh::Field>,
    /// 範囲で切った媒介変数の立体（[`clip_cap`]）
    solids: Vec<clip_cap::MeshSolid>,
    dom: mesh::Domain,
    /// ふたの頂点が引く基準点（元の結果の `origin`。文書 3 の K0）
    origin: [f64; 3],
}

/// 前に範囲（[`clip_region::clip_region_set`]）を決めてから、範囲で切った媒介変数の立体があれば、そのふたの元。依頼ごとに、図を作った後に呼ぶ
#[wasm_bindgen]
pub fn take_region_solids(domain: &[f64], origin: &[f64]) -> Option<CapSource> {
    let solids = clip_cap::take_solids();
    let (&[a, b, c, d, e, f], false) = (domain, solids.is_empty()) else { return None };
    let origin = std::array::from_fn(|k| origin.get(k).copied().unwrap_or(0.0));
    Some(CapSource { inner: Vec::new(), solids, dom: mesh::Domain { lo: [a, c, e], hi: [b, d, f] }, origin })
}

#[wasm_bindgen]
impl CapSource {
    /// 範囲で切った媒介変数の立体のふたの元か（範囲が無くなれば使わない）
    #[wasm_bindgen(getter)]
    pub fn of_region(&self) -> bool {
        !self.solids.is_empty()
    }

    /// 今の範囲（[`clip_region::clip_region_set`]）の形・箱・切り口（`axis` が負なら無し）で切ったふた。`axes`・`slice` は
    /// [`clip_region::clip_region_cut`] と同じ。`fine` でなければ、動かしている間の粗い版
    pub fn region_caps(&self, axis: i32, pos: f64, keep_below: bool, axes: &[u32], slice: &[f64], fine: bool) -> clip_cap::RegionCap {
        let _origin = origin::Scope::enter(self.origin);
        let place = clip_cap::Place { axes: std::array::from_fn(|k| axes.get(k).map_or(k, |a| *a as usize)), slice: slice.to_vec() };
        clip_cap::region_cap(&self.inner, &self.solids, &place, self.dom, (0..3).contains(&axis).then_some((axis as usize, pos, keep_below)), if fine { clip_cap::FINE } else { clip_cap::QUICK })
    }

    /// 平面「画面の `axis` 番目（0: 横, 1: 奥, 2: 縦）の座標 = `pos`」での切り口のふた。
    /// `keep_below` なら座標が `pos` 以下の側を残す（ふたは反対側を向く）。`n` は格子の1辺のマス数
    pub fn cap(&self, axis: u32, pos: f64, keep_below: bool, n: u32) -> Result<MeshResult, JsError> {
        self.caps(axis as i32, pos, keep_below, n, 0)
    }

    /// 切り口のふた（`axis` が負なら切り口なし）と、範囲で重ねた立体の表示範囲の端のふた（`box_n` が 0 なら作らない。
    /// 細かさは `box_n`）をまとめたもの。端のふたは、切り口で切り落とされる側を描かない
    pub fn caps(&self, axis: i32, pos: f64, keep_below: bool, n: u32, box_n: u32) -> Result<MeshResult, JsError> {
        if axis > 2 {
            return Err(JsError::new("内部エラー: 切り口の軸の番号が違います"));
        }
        let start = timing::now_ms();
        timing::reset();
        let _origin = origin::Scope::enter(self.origin);
        let cut = (axis >= 0).then_some((axis as usize, pos, keep_below));
        let mut parts = Vec::new();
        for f in &self.inner {
            if let Some((a, p, k)) = cut {
                parts.push(f.cap_shown(self.dom, a, p, k, n.clamp(2, 1000) as usize));
            }
            if box_n > 0 && f.is_stacked() {
                parts.push(f.box_caps(self.dom, box_n.clamp(2, 1000) as usize, cut));
            }
        }
        let mut inner = mesh::merge(parts, false);
        let end = timing::now_ms();
        record_stats(&mut inner, start, end, end);
        Ok(MeshResult {
            source: None,
            scene: None,
            locus: LocusMesh::default(),
            unfinished: String::new(),
            near: None,
            inner,
            origin: self.origin,
            kind: String::new(),
            undefined_note: String::new(),
            ellipsis_reading: String::new(),
            params: Vec::new(),
            curve: false,
            shape_curve: false,
            used_params: Vec::new(),
            param: None,
            local_available: false,
            shape: None,
            explicit_used: None,
            local: None,
            transform: None,
            field: None,
            solid: false,
            flat: false,
            flat_slice: false,
            uses_vertical: false,
            outline: Default::default(),
            outline_values: Vec::new(),
            vector_arrows: false,
            vivid: false,
        diverging: false,
        curvature_available: false,
        geodesic: Vec::new(),
        geodesic_vars: String::new(),
            outline_target: Default::default(),
            extra: Vec::new(),
            extra_target: Vec::new(),
            coord: None,
            value_range: None,
            value_paint: false,
            value_sign: 0,
            slice_area: Vec::new(),
            slice_volume: None,
            volume: None,
            volume_edge: Vec::new(),
            volume_box: Vec::new(),
            defs: Default::default(),
            gpu2d: None,
            gpu3d: None,
            class_info: Vec::new(),
            raster: None,
            fractal: None,
            fractal3d: Vec::new(),
            tiling: None,
            linear: None,
            quadratic_axes: Default::default(),
            values: Vec::new(),
            ddir: None,
            contour: None,
            topology: Vec::new(),
            topology_available: false,
            dimension: Dimension::default(),
            knot_available: false,
            knot_gap: 0.0,
            knot_lines: Vec::new(),
            riemann_available: 0,
            riemann: Vec::new(),
            gpu_reason: String::new(),
            ode_states: Vec::new(),
            ode_var: String::new(),
            ode_t0: f64::NAN,
            holes: Vec::new(),
            holes_target: Vec::new(),
            marks: Vec::new(),
            marks_target: Vec::new(),
            jump_marks: 0,
            source_holes: Vec::new(),
            source_dashed: Vec::new(),
            limit: None,
            set_info: Vec::new(),
            set_outside: Vec::new(),
            set_probe: Vec::new(),
            set_probe_fill: Vec::new(),
            probe_available: false,
            set_components: Vec::new(),
            multiplicity: Vec::new(),
            multiplicity_available: false,
            inverse_branches: Box::default(),
            relation: Box::default(),
            components_available: false,
            pointwise: None,
            stage_series: false,
            set_accumulation: Vec::new(),
            multi: None,
            vector: None,
            vector_source: Vec::new(),
            preimage: None,
            apparent_note: String::new(),
        })
    }
}
