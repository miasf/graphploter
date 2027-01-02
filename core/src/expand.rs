//! 展開の段: 数学の記法（計画 `docs/plan-math-notation.md`）を、今までの式（`Expr` の 8 つの節だけ）に直す。
//!
//! ```text
//! 文字列 → 構文木（新しい節あり） → [この段] → 構文木（今までの節だけ） → 今までの道（陽関数・陰関数・…）
//! ```
//!
//! - 関数の定義 `f(x) = x^2` と、その呼び出し `f(2x)`・合成 `g(f(x))`・関数どうしの演算 `(f + g)(x)`・`(f ∘ g)(x)`（M1）
//! - 総和 `@sum(n, 1, N) 項`・総積 `@prod(…)`、等差のリスト `[1, 3, …, 9]`、両方の符号 `±`・`∓`（M4）
//! - 微分 `@diff(x) 項`・`@diff(x, 2) 項`、導関数 `f'(x)`（M3。記号微分は `diff.rs`）
//! - 場合分け `@cases(値, 条件; 値, 条件; それ以外の値)`（M2。[`crate::functions::Func::Piece`] にする）
//! - 差分 `@fdiff(x) 項`（前進 Δ）・`@bdiff`（後退 ∇）・`@cdiff`（中心 δ）。`@fdiff(x, h) 項` で幅 h（既定 1。式でよく、x を使ってもよい）、
//!   `@fdiff(x, h, k) 項` で k 階（総和 Σ の逆。M4 の続き）
//! - 定積分 `@int(t, a, b)(式)`（M5。ガウス・ルジャンドルの 16 点 × 2 区間の重み付きの和にする。端は式でも ∞ でもよい）。
//!   3 重まで（入れ子の 2 重目は 8 点、3 重目は 4 点 × 2 区間）
//! - 不定積分 `@int(x)(式)`（積分定数を省いた形。表で扱える形は記号で `integrate.rs`、扱えなければ数値で $\int_0^x$）
//! - ベクトル（組）の計算: 和・差・スカラー倍・内積（`*`）・外積（`×`）・大きさ（`abs`）。勾配 `@grad f`・発散 `@div F`・
//!   回転 `@rot F`（`@curl`）・ラプラシアン `@lap f`（座標は x, y, z）
//! - 線積分・面積分・体積分: 点を媒介変数の式で書いた `@intset((cos(t), sin(t), 0), 0 ≤ t ≤ 2pi)(f)`（弧長 ds・面積 dS・体積 dV）と、
//!   `@intset(…; {vec})(F)`（F · dr・F · dS）。`; {d_s}`・`; {d_x}, {d_y}` は積分の記号の d の後の文字（範囲の次元と合うかを確かめ、
//!   曲線の上の dx は x′(t) を掛ける）。変数の組の範囲の等式 `@intset((x, y, z), x = y = z, 0 ≤ x ≤ 1)(f)` は、解いて曲線・曲面にする。
//!   1 次式に解けない等式 `@intset((x, y), x^2 + y^2 = 1)(f)` は、媒介変数を作らずに点と重みを数値で求める（`implicit.rs`）
//! - 領域の上の重積分 `@intset((x, y), 0 ≤ x ≤ 1, x^2 ≤ y ≤ x)(式)`（条件から累次積分の順番と範囲を見つける。
//!   範囲の形にならない条件は、条件の外を 0 にした近似。変数ごとの範囲が無くても、1 次式の範囲 `−1 ≤ x + y ≤ 1, 0 ≤ x − y ≤ 1` なら
//!   変数変換（ヤコビアン 1/|det|）で累次積分にする）
//!
//! 定義は、ほかの行（式の一覧）から [`Defs::parse`] で作り、[`install`] で入れておく（`lib.rs` が `plot` の間だけ入れる）。
//! 計算エンジンの式の文法は `parser.rs` の先頭の説明。展開した後の式には、新しい節を残さない（残れば内部エラー）

use fieldnum::trees::CollectTree as _;
use crate::eval::Params;
use crate::parser::{definition_head, parse_system_with, BinOp, Expr, Rel};
use crate::functions::Func;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::rc::Rc;

pub(crate) mod boxes;
pub(crate) mod cycles;
pub(crate) mod divisor_sets;
mod cancelled;
mod double_contour;
mod list_copies;
mod endpoints;
mod holomorphic;
pub(crate) use holomorphic::{analytic, toward, EVERY_WAY, NOT_HOLOMORPHIC};
pub(crate) mod lattice;
mod late_terms;
mod open_indices;
mod many;
mod marching;
pub(crate) use many::as_region;
mod surface_poles;
mod wide_sums;
mod vanishing_terms;
/// 等式で書いた曲線の上の線積分の、値と発散
mod traced;
mod tails;
pub(crate) mod ends;
pub(crate) mod extremum;
pub mod geometry;
mod given;
mod kept_values;
mod listed;
mod long_sums;
mod smooth_sums;
pub(crate) mod plain_conditions;
pub(crate) use given::{inlined, not_a_scaled_matrix, written_value};
pub mod linalg;
pub(crate) mod parts;
/// 文書 21 の RD14 で意味を付けた記号（⊗・⊕・⨁・⨂・部分集合を動く和・deg・□・上極限）
mod symbols;
pub(crate) mod slow_items;
mod thin_regions;
pub(crate) mod units;
pub(crate) mod block_sizes;
pub(crate) mod kron_sizes;
pub(crate) use symbols::{pretty_name, screen_name, undefined_terms_in};
use linalg::{cross, norm, Mat};

/// 展開した式の節の数の上限（計画 2.5）。球座標で書いた球の体積積分（3 重・体積要素 |det J|）が約 132 万節（展開とコンパイルで 0.4 秒ほど）。
/// これより大きい式は、メモリ（WASM で数十 MB）と時間が重くなるので断る
pub const MAX_NODES: usize = 1_500_000;

/// 座標・媒介変数を含む（数にならない）数列の項を、前の項の式を入れ子にして展開してよい深さ（文書 3 の F0）。
/// 数になる項は今までどおり 10,000 項までたどれる
pub const MAX_SYMBOLIC_TERM_DEPTH: usize = 500;
/// Σ・Π の項の数の上限
pub(crate) const MAX_TERMS: usize = 2_000;
/// 有限集合の直積の点を、並べて足す個数（これより多い点の和は、[`crate::exact::cube`] が並べずに足す。厳密値の道の項の数の上限 10,000 より小さく）
const LISTED_POINTS: usize = 1 << 13;
/// 座標の入る ∞ までの和（[`Expander::truncated_sum`]）の 1 行の時間の目安 [ms]（文書 8 の LM5）
const SUM_LINE_MS: f64 = 50.0;
/// 打ち切った和を描く時間が、項を調べる時間（257 点）の何倍か（見積もり）。2 次元の曲線 Σ sin(nx)/n（400 項）で、
/// 調べるのに 3.5 ms・行の全体で 43 ms だった（2026-12-11。描く点が多い Σ sin(n²x)/n² は 75 倍ほど）
const SUM_DRAW_FACTOR: f64 = 12.0;
/// 座標の入る ∞ までの和の項の数の、時間に依らない上限（式の節の数の上限 [`MAX_NODES`] も別に効く）
const SUM_HARD_CAP: i64 = 100_000;
/// 文字列（`"F+F"`。LaTeX の `\text{…}`）を `@lsystem` の引数の外で使ったときの誤り（文書 3 の I0）
pub const TEXT_HERE: &str = "文字列はここでは使えません（文字列は lsystem の引数でだけ使えます）";
const LIMIT_INDEX_SAMPLE: &str = "数列の添字を標本ごとに評価します";
const LIMIT_INTEGRAL_SAMPLE: &str = "積分を標本ごとに評価します";
/// 標本ごとに計算する多変数の極限（文書 2 の X4）の図に使う式の節の数の上限（∞ までの和を打ち切った式は描かない）
const SAMPLED_DRAWING_NODES: usize = 20_000;
/// 向きを逆にした範囲（`; {rev}`。文書 11 の BD6）の上の、向きの無い積分（ds・dS・dA・dV）の説明
pub const UNORIENTED_NOTE: &str = "向きに依らない積分です（範囲の向きを逆にしても値は変わりません）";

/// → の左が式の極限が定義の引数（`#0`）を使う誤りの目印（呼び出しが引数を数にしてから求め直す。`Expander::preimage_limit_form`）
const PLIM_ARGUMENT: &str = "→ の左が式の極限の、定義の引数が数に決まっていません";

fn uses_internal_var(expr: &Expr, except: Option<&str>) -> bool {
    let mut vars = Vec::new();
    expr.collect_vars(&mut vars);
    vars.iter().any(|v| v.starts_with('#') && Some(v.as_str()) != except)
}

fn arithmetic_sample_error(error: &str) -> bool {
    // Σ の 2 つは、標本ごとに計算する ∞ までの和（文書 2 の X4）が、その点で発散する・項が実数にならない（Σ x^k/k の |x| ≥ 1）
    [
        "左極限と右極限が一致しません", "振動のため", "極限の収束を数値計算で確認できません", "積分が収束しない",
        "Σ が収束しないようです", "Σ の項が実数の値になりません", "Σ の項が 0 に近づかない", "Σ の項が限りなく大きくなる",
        // ∞ までの積も同じ（文書 19 の EL11。∏ (1 + x/k²) の極限の標本）
        "Π が ∞ に発散します", "Π の項が 1 に近づかない", "Π が収束しないようです", "Π の項が実数の値になりません",
    ]
    .iter()
    .any(|prefix| error.starts_with(prefix))
}
/// … のリスト・リストの組み合わせが、この数を超えたら知らせる（上限は無い。文書 19 の D15）
pub const LIST_NOTE: usize = 10_000;
/// `±` の符号を表す変数（展開の後、[`crate::equation::compile_with`] が +1 と −1 の 2 つの図形にする。利用者は書けない名前）
pub const PM_SIGN: &str = "#pm";
/// 関数の呼び出しの入れ子の深さの上限
const MAX_DEPTH: usize = 64;

/// 定義 1 つ
#[derive(Debug, Clone)]
pub enum Def {
    /// 関数 `f(x, y) = body`。`args` は仮引数の名前
    Function { args: Vec<String>, body: Expr },
    /// 引数の無い定義（関数の形 `h = f + g`・`h = f ∘ g`）
    Value(Expr),
    /// 集合の定義 `S = {(x, y) | …}`・`S = A ∪ B`（計画 M11）
    Set(crate::parser::SetE),
}

/// 同じ数列に、偶数項と奇数項など複数の規則を書ける。
#[derive(Debug, Clone, Default)]
pub struct Seq {
    rules: Vec<SequenceRule>,
}

impl Seq {
    /// 規則が 1 つで、左辺が 1 段ずつの `a_(n + s) = 右辺` なら（番号の文字, s, 右辺）。乱数の標本経路（文書 25 の FV11）が使う
    pub(crate) fn single_step(&self) -> Option<(&str, i64, &Expr)> {
        match self.rules.as_slice() {
            [r] if r.index.step == 1 => Some((&r.index.var, r.index.shift, &r.body)),
            // 番号が 1 つずつの規則は全部の項を決めるので、後の行（同じ数列をもう一度書いた行）は使われない
            [r, ..] if r.index.step == 1 && !r.has_cases => Some((&r.index.var, r.index.shift, &r.body)),
            _ => None,
        }
    }

    /// いちばん先に書いた規則 $a_{n+s}=\dots$ の、番号の文字・ずれ・右辺
    pub(crate) fn first_rule(&self) -> Option<(&str, i64, &Expr)> {
        self.rules.first().filter(|r| r.index.step == 1).map(|r| (r.index.var.as_str(), r.index.shift, &r.body))
    }

    /// [`Seq::single_step`] のうち、場合分けの無い漸化式
    pub(crate) fn plain_step(&self) -> Option<(&str, i64, &Expr)> {
        self.rules.first().is_some_and(|r| !r.has_cases).then(|| self.single_step())?
    }

    /// 番号の式 1 つで決まる数列 `a_(n) = 右辺`（自分自身も場合分けも使わない）なら（番号の文字, 右辺）
    pub(crate) fn explicit(&self) -> Option<(&str, &Expr)> {
        match self.rules.as_slice() {
            [r, ..] if r.index.step == 1 && r.index.shift == 0 && !r.recursive && !r.has_cases => Some((&r.index.var, &r.body)),
            _ => None,
        }
    }

    /// 場合分け 1 つで決まる数列 `a_(n) = @cases(…)`（自分自身は使わない）なら（番号の文字, 右辺）
    pub(crate) fn by_cases(&self) -> Option<(&str, &Expr)> {
        match self.rules.as_slice() {
            [r] if r.index.step == 1 && r.index.shift == 0 && !r.recursive && r.has_cases => Some((&r.index.var, &r.body)),
            _ => None,
        }
    }

    /// 番号 k を決める規則の（番号の文字, その値, 右辺, 自分自身を使うか）。場合分けのある規則は返さない
    pub(crate) fn rule_at(&self, k: i64) -> Option<(&str, i64, &Expr, bool)> {
        self.rules.iter().find_map(|r| r.index.parameter(k).map(|n| (r, n))).filter(|(r, _)| !r.has_cases).map(|(r, n)| (r.index.var.as_str(), n, &r.body, r.recursive))
    }
}

#[derive(Debug, Clone)]
struct SequenceRule {
    index: SequenceIndex,
    body: Expr,
    recursive: bool,
    has_cases: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct SequenceIndex {
    var: String,
    step: i64,
    shift: i64,
}

impl SequenceIndex {
    fn parameter(&self, k: i64) -> Option<i64> {
        let delta = k.checked_sub(self.shift)?;
        if delta.checked_rem(self.step)? != 0 {
            return None;
        }
        delta.checked_div(self.step)
    }
}

#[derive(Debug)]
enum SequenceInverse {
    Root(f64),
    Exp,
    TenToPower,
    Divide(Expr),
    MultiplyByDivisor(Expr),
}

#[derive(Debug)]
pub(crate) struct SequenceHead {
    pub(crate) name: String,
    index: SequenceIndex,
    inverses: Vec<SequenceInverse>,
}

impl SequenceHead {
    pub(crate) fn argument_at(&self, k: i64, params: &Params) -> Option<i64> {
        if params.contains_key(&format!("{}{k}", self.name)) {
            return None;
        }
        self.index.parameter(k)
    }

    /// 左辺が数列の項そのもの a_(n+s) か（比・べき・積の形でない）
    pub(crate) fn is_term(&self) -> bool {
        self.inverses.is_empty()
    }

    pub(crate) fn uses_principal_root(&self) -> bool {
        self.inverses.iter().any(|inverse| matches!(inverse, SequenceInverse::Root(p) if *p > 1.0))
    }
}

/// 方向微分の、向きの長さの読み方の注
pub(crate) const ALONG_UNIT: &str = "向きは単位ベクトル û = u / ‖u‖ に直して計算";
pub(crate) const ALONG: &str = "向きの長さでは割らない値（定義の極限のとおり）";

/// 方向微分の注: どちらの長さの読みか（`unit` は長さ 1 に直したか）と、もう一方の値。`square` は向きの長さの 2 乗、`value` は出した値
pub(crate) fn along(unit: bool, square: Option<f64>, value: Option<f64>) -> String {
    use crate::views::partition::short;
    let head = if unit { ALONG_UNIT } else { ALONG };
    let Some(q) = square.filter(|q| q.is_finite() && *q > 0.0) else { return head.into() };
    let r = q.sqrt();
    // 整数の平方根は、根号のまま
    let whole = q.round();
    let size = if (q - whole).abs() <= 1e-12 * q && whole < 1e9 && r.fract() != 0.0 { format!("√{whole}") } else { short(r) };
    match (value.filter(|v| v.is_finite()), unit) {
        (Some(0.0), _) => format!("{head}。向きの長さを変えても 0"),
        (Some(v), true) => format!("{head}。長さで割らなければ {}", short(v * r)),
        (Some(v), false) => {
            let mark = if ((v / r) * 1e6).fract() == 0.0 { "=" } else { "≈" };
            format!("{head}。長さ 1 の向きなら {} ÷ {size} {mark} {}", short(v), short(v / r))
        }
        (None, true) => format!("{head}。長さで割らなければ {size} 倍"),
        (None, false) => format!("{head}。長さ 1 の向きなら {size} で割る"),
    }
}

/// 定義の表（名前 → 定義）
#[derive(Debug, Clone, Default)]
pub struct Defs {
    map: BTreeMap<String, Def>,
    /// 数列（名前は座標と同じでもよい: `z_(n+1) = z_(n)^2 + c`。ふつうの定義とは別の表）
    seqs: BTreeMap<String, Seq>,
    /// 座標を使う初項（(数列の名前, 添字) → 式。`z_0 = x + iy`。文書 3 の F0・D2）
    starts: BTreeMap<(String, i64), Expr>,
    /// 番号の付いた名前 `m_0` に、点・行列の値を書いた行の名前（もう決まった項なら定義でなく主張。[`settle`]）
    numbered: BTreeSet<String>,
    /// 中置で読む関係の名前（2 つ組・4 つ組の集合として定義された 1 文字の名前と記号。文書 13 の RL1）
    rels: Rc<Vec<String>>,
    /// ⇔ で定義した関係（名前 → 定義の行）。`x ∼ y ⇔ …` の行（文書 13 の RL1）
    iff: BTreeMap<String, String>,
    /// 矢印の書き方 `f: A → B, x ↦ 式` で定義した写像の名前（行の頭の `@arrow`。文書 13 の RL2）
    arrows: Vec<String>,
    /// 波括弧の並びで定義した名前 `A = ⦃1, 2, 3⦄` の有限集合（文書 13 の FN0・D2）。式の位置では今までどおりベクトル（`map` の定義）、
    /// 集合の位置（∈ の右・× など）でだけ、この有限集合（[`set_def`]）
    pub(crate) lists: BTreeMap<String, crate::parser::SetE>,
    /// `= 0` の形を解いた規則だけで定義した数列の名前（文書 21 の RD6。[`solved_seq`]）
    solved: BTreeSet<String>,
    /// 引数の無い定義のうち、値が関数でないもの（行列・ベクトル・数）。後ろの括弧は呼び出しでなく積（#382。[`is_factor_name`]）
    factors: Rc<Vec<String>>,
    /// 自分自身を使う集合の定義（名前 → 理由の文。#387。[`cycles`]）。[`set_def`] は、たどれない集合にして返す
    broken: BTreeMap<String, String>,
    /// 集合の定義の行（名前 → 使われている行の文。輪の上の定義の行の誤りを、その行の名前で書くため）
    set_lines: BTreeMap<String, String>,
    /// もう定義してある関数の名前を左辺に書いた、別の行（`f(x, y) = 4`）。定義でなく方程式として読む（[`repeated_definition`]）
    repeated: Vec<String>,
    /// 数・関数の定義として読ませず、分野ごとの見方の機能が引き受けた行（乱数の宣言・時間発展・系など。文書 25 の 2.1）
    pub views: crate::views::Claims,
    /// f64 では桁が落ちる数の、書いてある桁の値（f64 のビット → 値。違う数が同じ f64 になれば None）。主張の行の厳密な比べに使う
    pub(crate) digits: Rc<HashMap<u64, Option<crate::exact::num::Rat>>>,
    /// 定義を集めたときのスライダーの値（集合の所属で、要素の名前がスライダーかを見る。文書 26 の SN6）
    pub(crate) sliders: Params,
}

/// 今の行のスライダー（[`Defs::parse`] に渡した値）
pub(crate) fn sliders() -> Params {
    current().sliders.clone()
}

/// スライダーの名前か
pub(crate) fn is_slider(name: &str) -> bool {
    current().sliders.contains_key(name)
}

/// 定義した名前か（[`names`] の表を作らずに見る）
pub(crate) fn is_defined(name: &str) -> bool {
    current().map.contains_key(name)
}

thread_local! {
    /// [`Defs::parse`] の間だけ使う関係の名前（定義を集めている途中なので、入れた定義の表からは引けない）
    static RELATION_OVERRIDE: RefCell<Option<Rc<Vec<String>>>> = const { RefCell::new(None) };
    /// [`Defs::parse`] の間だけ使う、番号 i を引数に持つ関数の名前（[`index_defined`]。理由は上と同じ）
    static INDEX_OVERRIDE: RefCell<Option<Vec<String>>> = const { RefCell::new(None) };
}

/// [`INDEX_OVERRIDE`] を入れ、捨てると前に戻す
struct IndexOverride(Option<Vec<String>>);

impl IndexOverride {
    fn set(names: Vec<String>) -> IndexOverride {
        IndexOverride(INDEX_OVERRIDE.with(|o| o.borrow_mut().replace(names)))
    }
}

impl Drop for IndexOverride {
    fn drop(&mut self) {
        let prev = self.0.take();
        INDEX_OVERRIDE.with(|o| *o.borrow_mut() = prev);
    }
}

/// 番号 i を引数に持つ関数の定義 `c(i, j) = …` がある名前か（解析器が、その行の i を虚数単位でなく番号と読む。文書 25 の FV0）
pub fn index_defined(name: &str) -> bool {
    if let Some(found) = INDEX_OVERRIDE.with(|o| o.borrow().as_ref().map(|v| v.iter().any(|n| n == name))) {
        return found;
    }
    matches!(current().get(name), Some(Def::Function { args, .. }) if args.iter().any(|a| a == "i"))
}

/// [`RELATION_OVERRIDE`] を入れ、捨てると前に戻す
struct RelationOverride(Option<Rc<Vec<String>>>);

impl RelationOverride {
    fn set(names: Vec<String>) -> RelationOverride {
        RelationOverride(RELATION_OVERRIDE.with(|o| o.borrow_mut().replace(Rc::new(names))))
    }
    fn replace(&self, names: Vec<String>) {
        RELATION_OVERRIDE.with(|o| *o.borrow_mut() = Some(Rc::new(names)));
    }
}

impl Drop for RelationOverride {
    fn drop(&mut self) {
        let prev = self.0.take();
        RELATION_OVERRIDE.with(|o| *o.borrow_mut() = prev);
    }
}

/// 中置で読む関係の名前（解析器が使う。文書 13 の RL1）
pub fn relation_names() -> Rc<Vec<String>> {
    RELATION_OVERRIDE.with(|o| o.borrow().clone()).unwrap_or_else(|| current().rels.clone())
}

thread_local! {
    /// [`Defs::parse`] の間だけ使う、関数でない定義の名前（[`Defs::factors`]。[`RELATION_OVERRIDE`] と同じ）
    static FACTOR_OVERRIDE: RefCell<Option<Rc<Vec<String>>>> = const { RefCell::new(None) };
}

/// [`FACTOR_OVERRIDE`] を入れ、捨てると前に戻す
struct FactorOverride(Option<Rc<Vec<String>>>);

impl FactorOverride {
    fn set(names: Rc<Vec<String>>) -> FactorOverride {
        FactorOverride(FACTOR_OVERRIDE.with(|o| o.borrow_mut().replace(names)))
    }
}

impl Drop for FactorOverride {
    fn drop(&mut self) {
        let prev = self.0.take();
        FACTOR_OVERRIDE.with(|o| *o.borrow_mut() = prev);
    }
}

/// 値が関数でない、引数の無い定義の名前か（行列 `A = ⟦…⟧`・ベクトルなど）。後ろの括弧は積なので、`A(B)^2` のべきは括弧だけに掛かり、
/// `A^2(v)` は A² と v の積（解析器が使う。#382）
pub fn is_factor_name(name: &str) -> bool {
    let has = |names: &Rc<Vec<String>>| names.iter().any(|n| n == name);
    FACTOR_OVERRIDE.with(|o| o.borrow().as_ref().map(has)).unwrap_or_else(|| has(&current().factors))
}

/// [`is_factor_name`] か、定義の表を作り始めたばかりで、まだどちらか分からない名前か（`B = A^(+)`・`r = rho(A)` の行。文書 30 の DF4）
pub(crate) fn may_be_factor(name: &str) -> bool {
    is_factor_name(name) || FACTOR_OVERRIDE.with(|o| o.borrow().as_ref().is_some_and(|n| n.is_empty()))
}

/// 引数の無い定義 `values`（名前と右辺）のうち、値が関数でないもの。右辺が関数（`functions` と、値が関数の定義）を呼び出さずに使えば
/// 関数とみなす（`h = f + g`・`h = f ∘ g`。`k = 2h` のように定義をたどるので、増えなくなるまで繰り返す）。組・行列そのものは関数でない
fn factor_names(values: &[(String, Expr)], functions: Vec<String>) -> Vec<String> {
    let mut functions = functions;
    loop {
        let found = values
            .iter()
            .find(|(n, e)| !functions.contains(n) && !matches!(e, Expr::Tuple(_) | Expr::Matrix { .. }) && uses_function_value(e, &functions));
        match found {
            Some((n, _)) => functions.push(n.clone()),
            None => break,
        }
    }
    values.iter().filter(|(n, _)| !functions.contains(n)).map(|(n, _)| n.clone()).collect()
}

/// ⇔ で定義した関係の、定義の行（文書 13 の RL1）
pub fn relation_line(name: &str) -> Option<String> {
    current().iff.get(name).cloned()
}

/// 矢印の書き方の行 `@arrow f = ⦃…⦄`（latex.ts が `f: A → B, x ↦ 式` から作る。文書 13 の RL2）なら、頭の `@arrow` を外した集合の定義の行
pub fn arrow_body(src: &str) -> Option<&str> {
    let rest = src.trim_start().strip_prefix("@arrow")?;
    rest.starts_with(char::is_whitespace).then(|| rest.trim_start())
}

/// 矢印の書き方で定義した写像か（文書 13 の RL2）
pub fn arrow_defined(name: &str) -> bool {
    current().arrows.iter().any(|n| n == name)
}

/// 定義を集めている途中の表から集合の定義を引く（自分自身を使う定義は、たどれない集合にして返す。#387）
fn safe_lookup(map: &BTreeMap<String, Def>) -> impl Fn(&str) -> Option<crate::parser::SetE> + '_ {
    let broken = cycles::find(map, &BTreeMap::new());
    move |n: &str| match map.get(n) {
        Some(Def::Set(_)) if broken.contains_key(n) => Some(cycles::broken(&broken[n])),
        Some(Def::Set(s)) => Some(s.clone()),
        _ => None,
    }
}

/// 集合の定義の表から、中置で読む関係の名前を集める: 名前が 1 文字（記号も）で、点が 2 つ組か 4 つ組（文書 13 の RL1）
fn relation_names_of(map: &BTreeMap<String, Def>) -> Vec<String> {
    let lookup = safe_lookup(map);
    // 像・逆像 f[A]・f^(-1)[B] の定義は、平面の点の集合でも関係ではない（文書 13 の RL4）
    fn image_like(s: &crate::parser::SetE) -> bool {
        use crate::parser::SetE as S;
        match s {
            S::Image(..) | S::Preimage(..) => true,
            S::Union(a, b) | S::Inter(a, b) | S::Diff(a, b) | S::SymDiff(a, b) => image_like(a) || image_like(b),
            S::Complement(a) => image_like(a),
            _ => false,
        }
    }
    map.iter()
        .filter(|(name, def)| {
            name.chars().count() == 1
                && matches!(def, Def::Set(s) if !image_like(s) && matches!(crate::logic::arity(s, &lookup), Ok(2 | 4)))
        })
        .map(|(name, _)| name.clone())
        .collect()
}

/// 逆関係・合成・像・逆像の行の目印（論理・集合の記号の無い行で、解析してみる前に見る。文書 13 の RL4）
pub const DERIVED_MARKS: [&str; 5] = ["∘", "^(-1)", "^-1", "[", "("];

/// 式が集合の上限・下限・最大・最小 `@supof(S)` など（文書 13 の PO0）を使うか（値が点になりうるので、引数の無い定義 `P = sup S` にする）
fn uses_order_value(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|x: &Expr| {
        if matches!(x, Expr::Op { op, .. } if crate::parser::ORDER_VALUES.contains(&op.as_str())) {
            found.set(true);
        }
        None
    });
    found.get()
}

/// 値の定義の右辺 `e` が使う、スライダーでない媒介変数の名前（t, u, v, t₁, …。出てきた順）。座標を使う式は空（#370）。
///
/// `W = u + iv` のような式は、スライダー（パラメータ）の値でなく、使う行（曲面の行など）の媒介変数の式なので、
/// 引数の無い定義にして使う行の中で展開する（関数の定義 `W(u, v) = u + iv` を書かなくてよい）。
/// - 媒介変数がスライダーなら（`u = 1` の行がある）、今までどおりスライダーの値の式（パラメータの定義。使ったスライダーは `lastUsedParams`）
/// - 座標を使う式（`R = x^2 + y^2`）は今までどおり方程式（R がスライダーなら陰関数）
/// - Σ・∫ などが束縛する添字（`a = Σ_{t=1}^{3} t`）は数えない（[`Expr::collect_vars`] が外へ出さない）
pub fn free_param_vars(e: &Expr, params: &Params) -> Vec<String> {
    let mut vars = Vec::new();
    e.collect_vars(&mut vars);
    if vars.iter().any(|v| crate::equation::coord_index(v).is_some()) {
        return Vec::new();
    }
    vars.into_iter().filter(|v| crate::equation::is_param_var(v) && !params.contains_key(v)).collect()
}

/// 式が座標（x, y, z, …）を使うか
fn uses_coordinates(e: &Expr) -> bool {
    let mut vars = Vec::new();
    e.collect_vars(&mut vars);
    vars.iter().any(|v| crate::equation::coord_index(v).is_some())
}

/// 名前 `name` の集合が z の等式・不等式だけで決まるなら、その条件（z の集合か、z の等式だけの (x, y, z) の集合）。
/// 複素数の集合 $\{w\in\mathbb C\mid \lvert w\rvert=1\}$ の文字は、z にそろえる
pub(crate) fn level_conditions(name: &str) -> Option<Vec<Expr>> {
    use crate::parser::{Formula, SetE};
    let zv = crate::contour::COMPLEX_VAR;
    let own = |s: Option<SetE>| match s {
        Some(SetE::Builder { point, cond }) if matches!(&point, Expr::Var(v) if v == zv) || matches!(&point, Expr::Tuple(v) if matches!(v.last(), Some(Expr::Var(w)) if w == zv)) => Some((zv.to_string(), cond)),
        Some(SetE::Builder { point: Expr::Var(v), cond }) => {
            let mut conds = Vec::new();
            formula_conditions((*cond).clone(), &mut conds);
            let complex = conds.iter().any(|c| matches!(c, Expr::Cond(f) if matches!(&**f, Formula::In(Expr::Var(w), SetE::Numbers('ℂ')) if *w == v)));
            (complex && !conds.iter().any(|c| c.uses_var(zv))).then_some((v, cond))
        }
        _ => None,
    };
    // {z ∈ ℂ | …} は、ふだん平面の点の集合に直して引くので、書いたままの条件を
    let (letter, cond) = own(set_def(name)).or_else(|| own(set_def_written(name)))?;
    let mut conds = Vec::new();
    formula_conditions((*cond).clone(), &mut conds);
    // z ∈ ℂ は点の種類を言っているだけ
    conds.retain(|c| !matches!(c, Expr::Cond(f) if matches!(&**f, Formula::In(Expr::Var(v), SetE::Numbers('ℂ')) if *v == letter)));
    let plain = conds.iter().all(|c| matches!(c, Expr::Op { op, .. } if op.starts_with("rel:"))) && !conds.iter().any(|c| c.uses_var("x") || c.uses_var("y"));
    plain.then(|| conds.iter().map(|c| c.substitute(&|v: &str| (v == letter).then(|| Expr::Var(zv.into())))).collect())
}

/// 集合の定義の行の左辺の名前（`S`・`{ell}`・添字の数字の付いた `C_1` は `C1`。式の中の `C_1` と同じ名前。2026-12-09 の AB2c）
pub fn set_def_name(lhs: &str) -> String {
    // 書体の付いた文字の数字の添字 `{cal_C}_4` は `cal_C4`（parser の字句と同じ名前。文書 21 の RD5）
    if let Some((inner, digits)) = lhs.trim().strip_prefix('{').and_then(|r| r.split_once("}_")) {
        if !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) && inner.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            return format!("{inner}{digits}");
        }
    }
    let name = lhs.trim().trim_start_matches('{').trim_end_matches('}');
    match name.split_once('_') {
        Some((head, digits)) if !head.is_empty() && head.chars().all(|c| c.is_ascii_alphabetic()) && !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) => {
            format!("{head}{digits}")
        }
        _ => name.to_string(),
    }
}

/// 定義にできる名前か（計画 2.4）: 座標（x, y, z, w, w₂, …）・e・i・媒介変数（t, u, v, t₁, …）・座標系の座標の名前は不可
pub fn definable(name: &str) -> bool {
    let is_param_var = matches!(name, "t" | "u" | "v")
        || name.strip_prefix('t').is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()));
    !(crate::equation::coord_index(name).is_some()
        || matches!(name, "e" | "i" | "theta" | "phi" | "rho")
        // 代数から決まる集まり `ideals(K)=⦃…⦄` は、定義でなく等式（文書 32 の BA6）
        || matches!(name, "ideals" | "filters" | "ultrafilters")
        || is_param_var
        || name.is_empty())
}

/// 関数の名前にできるか: [`definable`] に加えて、`u(x) = …`・`v(t) = …`・`w(x) = …` の頭も（文書 30 の NX2。括弧の無い u・v・w は、
/// 今までどおり媒介変数・座標）と、`t(x) = …`・`φ(x) = …`・`θ(t) = …`・`ρ(x) = …`（括弧の無い名前は、今までどおり媒介変数・角度）
pub fn callable(name: &str) -> bool {
    definable(name) || matches!(name, "u" | "v" | "w" | "t" | "phi" | "theta" | "rho")
}

/// 集合の名前の形か: 英数字の `A`・`C1` と、書体や言葉の添字の付いた `cal_C`（𝒞）・`A_infty`（A_∞）・`C_A`
pub(crate) fn set_name_form(name: &str) -> bool {
    name.starts_with(char::is_alphabetic) && !name.ends_with('_') && name.chars().all(|c| c.is_alphanumeric() || c == '_')
}

/// 直積の成分が全部集合か（名前は `is_set` で見る）
fn factors_are_sets(s: &crate::parser::SetE, is_set: &dyn Fn(&str) -> bool) -> bool {
    match s {
        crate::parser::SetE::Named(n) => is_set(n),
        crate::parser::SetE::Product(v) => v.iter().all(|s| factors_are_sets(s, is_set)),
        // T(s)×N(s) の T(s) は、集合の像とも読めるので、中が集合のときだけ
        crate::parser::SetE::Image(_, a) => factors_are_sets(a, is_set),
        _ => true,
    }
}

/// 直積の定義の右辺（`[0,1]×[0,2]`・`A×Q`）。成分は全部集合で、名前は `is_set` で見る。(1,2)×(3,4) は外積のまま
pub(crate) fn product_of_sets(rhs: &str, names: &[String], is_set: &dyn Fn(&str) -> bool) -> Option<crate::parser::SetE> {
    use crate::parser::SetE;
    if !rhs.contains('×') || rhs.chars().any(|c| crate::parser::LOGIC_CHARS.contains(c)) {
        return None;
    }
    let Ok(SetE::Product(parts)) = crate::parser::parse_set(rhs.trim(), names) else { return None };
    let open = |s: &SetE| matches!(s, SetE::Interval { lo_open: true, hi_open: true, .. });
    (!parts.iter().all(open) && parts.iter().all(|s| factors_are_sets(s, is_set))).then_some(SetE::Product(parts))
}

impl Defs {
    /// 式の一覧の行（`\n` 区切り）から、定義の行を集める。定義でない行・誤りのある行は無視する
    /// （誤りは、その行を描くときに出る）。`params` にある名前（スライダー）は定義にしない（`a(x+1)` は今までどおり積）
    pub fn parse(src: &str, params: &Params) -> Defs {
        crate::discrete::note_rows(src, params);
        let _sliders = crate::bound::family::sliders(params);
        // 複素数の集合は、定義の表ができてから、引くときに直す（文書 26 の SN19）
        let _complex = crate::views::complex_sets::later(src);
        // ⚙「ブール代数として読む」の定義の行（`@boolean(…)`）は数の定義ではない（exact::bool_notation が読む。文書 9 の BL6）
        // L システムの行（`@lsystem(…)`）は、規則の文字列の中の = を定義と読まないよう外す（文書 3 の I0）
        let lines: Vec<&str> = src.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with("@boolean(") && !l.starts_with("@lsystem") && !crate::views::matrix_functions::is_claim(l, src.lines()) && !crate::views::matrix_values::is_claim(l, src.lines())).collect();
        // 1 行に並べた 0・1 の漸化式 x_(n+1)=…,y_(n+1)=… は、1 つずつの定義の行に分ける（文書 32 の BA8）
        let steps = crate::views::transitions::separated(&lines);
        let lines: Vec<&str> = steps.as_ref().map_or(lines, |v| v.iter().map(String::as_str).collect());
        // 微分形式の積分・ベクトルの ∧（文書 36 の RG2）
        let forms = crate::forms::definitions(&lines, params);
        let lines: Vec<&str> = forms.as_ref().map_or(lines, |v| v.iter().map(String::as_str).collect());
        // 値としての ∧・∨・⊕・¬ は、0・1 の演算の呼び出しに書き直してから読む（文書 32 の BA1）
        let logic = crate::value_logic::definitions(&lines, params);
        let lines: Vec<&str> = logic.as_ref().map_or(lines, |v| v.iter().map(String::as_str).collect());
        // 名前の集合の冪 A^2 は、直積 A×A に書き直してから読む
        let powers = crate::set_power::definitions(&lines, params);
        let lines: Vec<&str> = powers.as_ref().map_or(lines, |v| v.iter().map(String::as_str).collect());
        // 集合の列の極限 lim A_n・A_∞
        let limits = crate::set_limit::definitions(&lines, params);
        let lines: Vec<&str> = limits.as_ref().map_or(lines, |v| v.iter().map(String::as_str).collect());
        // 分野ごとの見方の機能が引き受ける行（X ∼ N(0,1)・u_t = u_xx など）は、数・関数の定義から外す（文書 25 の 2.1。表は views::CLAIMS）
        let views = crate::views::claims(&lines, params);
        // 集合の計算 A+B・dom f・距離 d(p,A) は、集合の名前 1 つに包んでから読む（文書 26 の SN18）
        let kept = {
            let _families = crate::views::families::scope(&views, &[]);
            crate::views::setmath::definitions(crate::views::topology::definitions(crate::views::numbers::relations(views.leave(&lines), params), params), &views, params)
        };
        let lines: Vec<&str> = kept.iter().map(String::as_str).collect();
        // 矢印の書き方の行 `@arrow f = ⦃…⦄` は、頭を外した集合の定義（文書 13 の RL2）
        let arrow_names: Vec<String> = lines.iter().filter_map(|l| arrow_body(l)?.split_once('=')).map(|(name, _)| set_def_name(name)).collect();
        let lines: Vec<&str> = lines.into_iter().map(|l| arrow_body(l).unwrap_or(l)).collect();
        // 波括弧の並びの定義の行 `A = ⦃1, 2, 3⦄` は、丸括弧の組の定義 `A = (1, 2, 3)` と同じに読み、有限集合は別の表に（文書 13 の FN0・D2）
        let listed: Vec<(String, String, crate::parser::SetE)> = lines.iter().filter_map(|l| brace_list_line(l)).collect();
        // 省いた引数を補う: `g(x)={spline}(P)` は `g(x)={spline}(P,x)`（文書 25 の FV2）
        let own = crate::views::data::own_names(&lines);
        let rewritten: Vec<String> = lines
            .iter()
            .map(|l| brace_list_line(l).map(|(_, v, _)| v).or_else(|| crate::views::data::with_argument(l, &own)).unwrap_or_else(|| l.to_string()))
            .collect();
        let lines: Vec<&str> = rewritten.iter().map(String::as_str).collect();
        // 読んでいる間の関係の名前（入れてある前の定義の表の名前を使わない。文書 13 の RL1）
        let relations = RelationOverride::set(Vec::new());
        let unknown_factors = FactorOverride::set(Rc::default());
        // 1 回目: 関数の定義の左辺 `f(x) =` から名前を集める
        let mut heads: Vec<(usize, String, Vec<String>)> = Vec::new();
        let mut repeated: Vec<String> = Vec::new();
        for (k, line) in lines.iter().enumerate() {
            if let Some((name, args)) = definition_head(line) {
                // 命令の値の等式 `{entropy}(f)=1`（f はほかの行の関数）は、entropy という関数の定義ではない（文書 32 の BA11）
                let command = crate::views::named(&name) && matches!(args.as_slice(), [f] if lines.iter().any(|l| definition_head(l).is_some_and(|h| h.0 == *f)));
                // 集合の大きさの等式 `mu(A)=11/12`・`{length}(C)=2 pi`（A・C はほかの行の集合）も（文書 41 の CG1）
                let measured = matches!(name.as_str(), "length" | "area" | "volume" | "count" | "lambda" | "mu" | "nu" | "m") || views.get(&name).is_some();
                let sized = measured && matches!(args.as_slice(), [a] if a.starts_with(|c: char| c.is_ascii_uppercase()) && src.lines().any(|l| l.split_once('=').is_some_and(|(h, r)| (set_def_name(h) == *a || member_of(h.trim(), a)) && r.trim_start().trim_start_matches('(').starts_with(['[', '⦃']))));
                if callable(&name) && !params.contains_key(&name) && !command && !sized {
                    match heads.iter().find(|h| h.1 == name) {
                        None => heads.push((k, name, args)),
                        // 同じ文をもう 1 度書いた行は、定義の行のまま
                        Some(first) if lines[first.0].trim() != line.trim() => repeated.push(line.trim().to_string()),
                        Some(_) => {}
                    }
                }
            }
        }
        // 番号 i を引数に持つ定義 `c(i, j) = …`（文書 25 の FV0）: 同じ名前をほかの行が定義していれば、i は虚数単位のまま
        // （f(z) = z² と f(i) = −1 が並ぶ図は今までどおり）
        for (k, line) in lines.iter().enumerate() {
            let Some((name, args)) = crate::parser::definition_head_indexed(line) else { continue };
            let taken = heads.iter().any(|h| h.1 == name) || lines.iter().enumerate().any(|(j, l)| j != k && crate::parser::assigns(l, &name));
            if callable(&name) && !params.contains_key(&name) && !taken {
                heads.push((k, name, args));
            }
        }
        let _indexed = IndexOverride::set(heads.iter().filter(|h| h.2.iter().any(|a| a == "i")).map(|h| h.1.clone()).collect());
        // 機能が引き受けた、引数を取る名前（格子 D(i, j)・関数の列 F_n(x)）も、呼び出しとして読む
        let mut names: Vec<String> = heads.iter().map(|h| h.1.clone()).chain(views.parser_names()).collect();
        // 値がベクトルの関数 γ(t) = (cos t, sin t) の成分 γ_1(t)・γ_2′(t)（文書 33 の TI10）。同じ名前を別に決めていれば、そちら
        let mut components: Vec<(String, Vec<String>, Expr)> = Vec::new();
        for (k, name, args) in &heads {
            let Ok(chains) = parse_system_with(lines[*k], &names) else { continue };
            let [chain] = chains.as_slice() else { continue };
            if chain.rels != [Rel::Eq] {
                continue;
            }
            for j in 1..=9 {
                let Some(body) = vector_component(&chain.exprs[1], j) else { break };
                let own = format!("{name}{j}");
                let taken = !definable(&own) || params.contains_key(&own) || names.contains(&own) || lines.iter().any(|l| crate::parser::assigns(l, &own));
                if !taken {
                    components.push((own, args.clone(), body));
                }
            }
        }
        names.extend(components.iter().map(|c| c.0.clone()));
        // 値が点の関数（右辺が組か、値が点の関数の呼び出し）。`A = F(1, 2)` は点の定義（文書 34 の NS6）
        let bodies: Vec<(&String, Expr)> = heads.iter().filter_map(|(k, name, _)| match parse_system_with(lines[*k], &names).ok()?.as_slice() {
            [c] if c.rels == [Rel::Eq] => Some((name, c.exprs[1].clone())),
            _ => None,
        }).collect();
        let mut pointed: Vec<String> = pointed_rows(&lines, &views, &names);
        loop {
            let before = pointed.len();
            for (name, body) in &bodies {
                if !pointed.contains(name) && (matches!(body, Expr::Tuple(_)) || calls_point(body, &pointed)) {
                    pointed.push(name.to_string());
                }
            }
            if pointed.len() == before {
                break;
            }
        }
        // 引数の無い定義 `h = f + g`: 右辺が関数の名前を（呼び出さずに）使う行。h もほかの行から使えるので、増えなくなるまで繰り返す
        let mut values: Vec<(usize, String)> = Vec::new();
        let mut value_bodies: Vec<(String, Expr)> = Vec::new();
        // 値が点の数列の行（右辺の形を決めるのに使う）
        let terms = listed::terms(&lines, &names);
        for _ in 0..8 {
            let before = values.len();
            for (k, line) in lines.iter().enumerate() {
                if heads.iter().any(|h| h.0 == k) || values.iter().any(|v| v.0 == k) {
                    continue;
                }
                let Ok(chains) = parse_system_with(line, &names) else { continue };
                let [chain] = chains.as_slice() else { continue };
                if chain.rels != [Rel::Eq] {
                    continue;
                }
                let Expr::Var(name) = &chain.exprs[0] else { continue };
                // u・v・w は、ベクトル u = (1, 2)・w = u + v の名前にだけできる
                // 点の並びの項から作ったベクトル・行列 m = (1/n) Σ_j P_j・C = (1/n) Σ_j (P_j − m)(P_j − m)^T
                let made = || listed::Shapes::new(&value_bodies, &terms, params).made(&chain.exprs[1]);
                let vector = |e: &Expr| has_vector_or_matrix(e) || made() || value_bodies.iter().any(|(n, b)| has_vector_or_matrix(b) && e.uses_var(n));
                if !(definable(name) || callable(name) && vector(&chain.exprs[1])) || params.contains_key(name) || names.contains(name) {
                    continue;
                }
                // 媒介変数 u, v, t を使う値 `W = u + iv` も、使う行で展開する式の定義（#370）
                if uses_function_value(&chain.exprs[1], &names)
                    || !definable(name)
                    || has_vector_or_matrix(&chain.exprs[1])
                    || made()
                    || value_bodies.iter().any(|(n, b)| has_vector_or_matrix(b) && times_tuple(&chain.exprs[1], n))
                    || units::written(&chain.exprs[1], &|n| params.contains_key(n) || names.iter().any(|d| d == n) || lines.iter().any(|l| plain_head(l) == Some(n)))
                    || calls_point(&chain.exprs[1], &pointed)
                    || number_list(name, &chain.exprs[1], params)
                    || crate::many_definitions::names_value(name)
                    || uses_order_value(&chain.exprs[1])
                    // 値がベクトル・行列の積分と、積の積分（文書 41 の CG6）
                    || parts::integral_value(&chain.exprs[1], &|n| bodies.iter().find(|(f, _)| *f == n).map(|b| b.1.clone()).or_else(|| value_bodies.iter().find(|(v, _)| v == n).map(|b| b.1.clone())))
                    || !free_param_vars(&chain.exprs[1], params).is_empty()
                {
                    names.push(name.clone());
                    values.push((k, name.clone()));
                    value_bodies.push((name.clone(), chain.exprs[1].clone()));
                }
            }
            if values.len() == before {
                break;
            }
        }
        // 関数でない定義の名前が決まったので、この後（定義の右辺・集合・数列）は A(B)^2 のべきを括弧だけに掛けて読む（#382）
        let factors = Rc::new(factor_names(&value_bodies, heads.iter().map(|h| h.1.clone()).collect()));
        drop(unknown_factors);
        let _factors = FactorOverride::set(factors.clone());
        // 集合・関数の定義の中の、番号・点ごとの集合の 1 つ F_2・F(a) は、この表から読む（文書 26 の SN16）
        let _families = crate::views::families::scope(&views, &names);
        let mut map = BTreeMap::new();
        let mut iff = BTreeMap::new();
        let mut set_lines = BTreeMap::new();
        // 関係の名前（`x R y` の R）は集合の定義が出そろってから決まる（文書 13 の RL1）。1 回目は関係の名前なしで読み、
        // 関係が見つかったら、読めなかった行だけを、関係の名前を知った上でもう一度読む
        for round in 0..2 {
            if round == 1 {
                let rels = relation_names_of(&map);
                if rels.is_empty() {
                    break;
                }
                relations.replace(rels);
            }
            // 集合の定義 `S = …`（右辺に論理・集合の記号がある行）
            for line in &lines {
                let Some((name, rhs)) = line.split_once('=') else { continue };
                let name = &set_def_name(name);
                let simple = set_name_form(name);
                if !simple || !definable(name) || params.contains_key(name) || names.iter().any(|n| n == name) {
                    continue;
                }
                if round == 1 && map.contains_key(name.as_str()) {
                    continue;
                }
                // 決めた後の A = ∅ は主張（文書 33 の TI11）。画面は、調べる行そのものも最後の定義として渡す
                // A = ℂ も（文書 34 の NS4）
                if matches!(rhs.trim(), "∅" | "ℂ") && map.contains_key(name.as_str()) {
                    continue;
                }
                if !rhs.chars().any(|c| crate::parser::LOGIC_CHARS.contains(c)) {
                    continue;
                }
                if let Some(set) = crate::parser::parse_formula(rhs, &names).ok().as_ref().and_then(crate::logic::as_set) {
                    map.insert(name.to_string(), Def::Set(set));
                    set_lines.insert(name.to_string(), line.to_string());
                }
            }
            // ⇔ で定める関係 `x ∼ y ⇔ 条件`・`(x, y) ≼ (u, v) ⇔ 条件`（文書 13 の RL1）: `名前 = ⦃(左, 右) ∣ 条件⦄` と同じ定義。
            // 名前がスライダー・関数・ほかの定義で使われていれば定義にしない（その行を描くときに「もう定義されています」）
            for line in &lines {
                let Some((name, left, right, cond)) = crate::parser::relation_head(line) else { continue };
                if !definable(&name) || params.contains_key(&name) || names.contains(&name) || map.contains_key(&name) || iff.contains_key(&name) {
                    continue;
                }
                let Ok(cond) = crate::parser::parse_formula(&cond, &names) else { continue };
                let point = Expr::Tuple(left.iter().chain(&right).map(|v| Expr::Var(v.clone())).collect());
                map.insert(name.clone(), Def::Set(crate::parser::SetE::Builder { point, cond: Box::new(cond) }));
                set_lines.insert(name.clone(), line.to_string());
                iff.insert(name, line.to_string());
            }
        }
        // 閉包・内部・外部の、集合の記号の無い定義 `B = conj(A)`・`B = A^(°)`・`B = @cl(A)`（文書 11 の BD3）。
        // 中身が集合の定義のときだけ（`w = conj(z)` は共役のまま）。定義が定義を使ってもよいように、増えなくなるまで繰り返す
        for _ in 0..8 {
            let before = map.len();
            for line in &lines {
                let Some((name, rhs)) = line.split_once('=') else { continue };
                let name = &set_def_name(name);
                let simple = set_name_form(name);
                if !simple || map.contains_key(name.as_str()) || !definable(name) || params.contains_key(name) || names.iter().any(|n| n == name) {
                    continue;
                }
                // 集合に付けた名前を写した `B=(A)`（`B=A` の行は `set_power.rs` がこの形に直す。文書 34 の NS1）
                if let Some(of) = rhs.trim().strip_prefix('(').and_then(|r| r.strip_suffix(')')).map(set_def_name).filter(|n| n != name && set_name_form(n)) {
                    if matches!(map.get(&of), Some(Def::Set(_))) || crate::views::measure::claimed_set(&views, &of, params).is_some() {
                        map.insert(name.to_string(), Def::Set(crate::parser::SetE::Named(of)));
                        set_lines.insert(name.to_string(), line.to_string());
                    }
                    continue;
                }
                if rhs.chars().any(|c| crate::parser::LOGIC_CHARS.contains(c)) || !["@cl", "@interior", "@ext", "@rel", "conj", "°"].iter().any(|k| rhs.contains(k)) {
                    continue;
                }
                let Ok(f) = crate::parser::parse_formula(rhs, &names) else { continue };
                // 機能が引き受けた集合の行 `Q=ℚ∩[0,1]`（文書 28）の閉包も（文書 26 の SN22）
                let on_sets = {
                    let known = safe_lookup(&map);
                    crate::logic::topology_on_sets(&f, &|n: &str| known(n).or_else(|| crate::views::setmath::is_made(n).then(|| crate::parser::SetE::Named(n.into()))).or_else(|| crate::views::measure::claimed_set(&views, n, params)))
                };
                if on_sets {
                    if let Some(set) = crate::logic::as_set(&f) {
                        map.insert(name.to_string(), Def::Set(set));
                        set_lines.insert(name.to_string(), line.to_string());
                    }
                }
            }
            if map.len() == before {
                break;
            }
        }
        // 逆関係・合成・像・逆像の、論理・集合の記号の無い定義 `Q = R^(-1)`・`T = S ∘ R`・`B = f[A]`・`C = f^(-1)[B]`（文書 13 の RL4）。
        // 中身が集合の名前（像・逆像の f は関数でもよい）のときだけ（`h = f ∘ g` は関数の合成のまま）。`D = f[A]`・`C = f^(-1)[B]` は
        // 関数を使う引数の無い定義（値）にも読めるので、集合の定義に読めたら値の定義から外す。定義が定義を使ってもよいように、増えなくなるまで繰り返す
        for _ in 0..8 {
            let before = map.len();
            for line in &lines {
                let Some((name, rhs)) = line.split_once('=') else { continue };
                let name = &set_def_name(name);
                let simple = set_name_form(name);
                let value = values.iter().any(|v| v.1 == *name);
                if !simple || map.contains_key(name.as_str()) || !definable(name) || params.contains_key(name) || (names.iter().any(|n| n == name) && !value) {
                    continue;
                }
                if rhs.chars().any(|c| crate::parser::LOGIC_CHARS.contains(c)) || !DERIVED_MARKS.iter().any(|k| rhs.contains(k)) {
                    continue;
                }
                let Ok(crate::parser::Formula::Set(set)) = crate::parser::parse_formula(rhs, &names) else { continue };
                let is_set = |n: &str| matches!(map.get(n), Some(Def::Set(_)));
                let is_map = |n: &str| is_set(n) || (n != name && names.iter().any(|m| m == n));
                if set.has_derived() && crate::logic::derived_operands(&set, &is_set, &is_map) {
                    map.insert(name.to_string(), Def::Set(set));
                    set_lines.insert(name.to_string(), line.to_string());
                    values.retain(|v| v.1 != *name);
                    names.retain(|n| n != name);
                }
            }
            if map.len() == before {
                break;
            }
        }
        // 直積の、論理・集合の記号の無い定義 `B = [0,1]×[0,2]`・`B = A×A`。名前の成分は、集合の定義のときだけ（ベクトルの外積 `c = a×b` は値のまま）
        for _ in 0..8 {
            let before = map.len();
            for line in &lines {
                let Some((name, rhs)) = line.split_once('=').filter(|(_, r)| r.contains('×')) else { continue };
                let name = &set_def_name(name);
                let simple = set_name_form(name);
                let value = values.iter().any(|v| v.1 == *name);
                if !simple || map.contains_key(name.as_str()) || !definable(name) || params.contains_key(name) || (names.iter().any(|n| n == name) && !value) {
                    continue;
                }
                let is_set = |n: &str| n != name && (matches!(map.get(n), Some(Def::Set(_))) || crate::views::setmath::is_made(n) || crate::views::measure::claimed_set(&views, n, params).is_some());
                if let Some(set) = product_of_sets(rhs, &names, &is_set) {
                    map.insert(name.to_string(), Def::Set(set));
                    set_lines.insert(name.to_string(), line.to_string());
                    values.retain(|v| v.1 != *name);
                    names.retain(|n| n != name);
                }
            }
            if map.len() == before {
                break;
            }
        }
        // 関数の定義の中身は、集合で書いた写像の名前も呼べる名前として読む（`h(x) = f(x) + 1`。行に直接書いた f(f(1)) と同じ。#290）
        let callable: Vec<String> = names.iter().cloned().chain(map.iter().filter(|(n, d)| matches!(d, Def::Set(_)) && !names.contains(n)).map(|(n, _)| n.clone())).collect();
        for (k, name, args) in heads {
            let Ok(chains) = parse_system_with(lines[k], &callable) else { continue };
            let [chain] = chains.as_slice() else { continue };
            if chain.rels != [Rel::Eq] {
                continue;
            }
            let body = free_preimage_arguments(&chain.exprs[1], &args);
            map.insert(name, Def::Function { args, body });
        }
        for (name, args, body) in components {
            let body = free_preimage_arguments(&body, &args);
            map.insert(name, Def::Function { args, body });
        }
        let mut numbered = BTreeSet::new();
        for (k, name) in values {
            let Ok(chains) = parse_system_with(lines[k], &names) else { continue };
            // 番号の付いた名前 `m_0` に、点・行列の値を書いた行（[`settle`]）
            let right = &chains[0].exprs[1];
            let vector = || has_vector_or_matrix(right) || calls_point(right, &pointed) || value_bodies.iter().any(|(n, b)| has_vector_or_matrix(b) && right.uses_var(n)) || listed::Shapes::new(&value_bodies, &terms, params).made(right);
            if split_subscript(&name).is_some() && vector() {
                numbered.insert(name.clone());
            }
            map.insert(name, Def::Value(chains[0].exprs[1].clone()));
        }
        // 区間の名前の大きさ `k={lambda}(A)`（`A=[0,2]`）は、A の要素ごとの積ではなく数（パラメータ）
        let sized: Vec<String> = map.iter().filter(|(_, d)| matches!(d, Def::Value(e) if sizes_interval(e, &map, params))).map(|(n, _)| n.clone()).collect();
        for n in sized {
            map.remove(&n);
        }
        // 数列 `a_(n) = 式`・`a_(n+1) = 式`
        // `= 0` の形の漸化式（`a_(n+2) - 5a_(n+1) + 6a_(n) = 0`）と、同じ行の初項（`z_(n+1) = …, z_0 = 0`）も（文書 21 の RD6）。
        // 解いた形の規則は、同じ名前を左辺の形で定義した行が無いときだけ（あとで足す）
        let mut seqs = BTreeMap::new();
        let mut solved_rows: Vec<SequenceRow> = Vec::new();
        let mut row_starts: Vec<(String, i64, Expr)> = Vec::new();
        for line in &lines {
            let Ok(chains) = parse_system_with(line, &names) else { continue };
            let Some(row) = sequence_row(&chains) else { continue };
            if row.solved {
                solved_rows.push(row);
                continue;
            }
            for (k, e) in &row.starts {
                row_starts.push((row.name.clone(), *k, e.clone()));
            }
            let Some(head) = sequence_head(&row.lhs) else { continue };
            let mut body = row.rhs;
            for inverse in head.inverses {
                body = match inverse {
                    SequenceInverse::Root(1.0) => body,
                    SequenceInverse::Root(2.0) => Expr::Call(crate::functions::Func::Sqrt, vec![body]),
                    SequenceInverse::Root(p) => power(body, Expr::Num(1.0 / p)),
                    SequenceInverse::Exp => Expr::Call(crate::functions::Func::Exp, vec![body]),
                    SequenceInverse::TenToPower => power(Expr::Num(10.0), body),
                    SequenceInverse::Divide(factor) => Expr::Bin(BinOp::Div, Box::new(body), Box::new(factor)),
                    SequenceInverse::MultiplyByDivisor(divisor) => undo_sequence_division(body, divisor),
                };
            }
            let (recursive, has_cases) = sequence_body_features(&body, &head.name);
            seqs.entry(head.name).or_insert_with(Seq::default).rules.push(SequenceRule { index: head.index, body, recursive, has_cases });
        }
        let mut solved = BTreeSet::new();
        for row in solved_rows {
            let Some(head) = sequence_head(&row.lhs) else { continue };
            if seqs.contains_key(&head.name) && !solved.contains(&head.name) {
                continue;
            }
            for (k, e) in &row.starts {
                row_starts.push((row.name.clone(), *k, e.clone()));
            }
            let (recursive, has_cases) = sequence_body_features(&row.rhs, &head.name);
            solved.insert(head.name.clone());
            seqs.entry(head.name).or_insert_with(Seq::default).rules.push(SequenceRule { index: head.index, body: row.rhs, recursive, has_cases });
        }
        // 座標を使う初項 `z_0 = x + iy`（字句では z0 = x + i y。文書 3 の F0・D2）: 数の初項はスライダー（パラメータ）なので、
        // 右辺が座標を使う行だけを、定義した数列の初項にする
        let mut starts = BTreeMap::new();
        for line in &lines {
            let Ok(chains) = parse_system_with(line, &names) else { continue };
            let [chain] = chains.as_slice() else { continue };
            if chain.rels != [Rel::Eq] {
                continue;
            }
            let Expr::Var(v) = &chain.exprs[0] else { continue };
            let Some((name, digits)) = split_subscript(v) else { continue };
            let Ok(k) = digits.parse::<i64>() else { continue };
            if !seqs.contains_key(name) || params.contains_key(v) || crate::equation::coord_index(v).is_some() {
                continue;
            }
            // ベクトルの初項 p_0 = (3, 1) も（文書 33 の TI10。点としての定義はそのまま残る）
            if uses_coordinates(&chain.exprs[1]) || map.contains_key(v) {
                starts.insert((name.to_string(), k), chain.exprs[1].clone());
            }
        }
        // 規則と同じ行に書いた初項（`z_(n+1) = z_(n)^2 + x + iy, z_0 = 0`。文書 21 の RD6）は、数でも座標の式でもその行の初項。
        // 同じ名前のスライダー（z0）があれば、ほかの行の初項と同じくスライダーが勝つ
        for (name, k, e) in row_starts {
            if seqs.contains_key(&name) && !params.contains_key(&format!("{name}{k}")) {
                starts.entry((name, k)).or_insert(e);
            }
        }
        let rels = Rc::new(relation_names_of(&map));
        drop(relations);
        let arrows = arrow_names.into_iter().filter(|n| matches!(map.get(n), Some(Def::Set(_)))).collect();
        let lists: BTreeMap<String, crate::parser::SetE> = listed
            .into_iter()
            .filter(|(name, _, _)| definable(name) && !params.contains_key(name) && !matches!(map.get(name), Some(Def::Set(_) | Def::Function { .. })))
            .map(|(name, _, set)| (name, set))
            .collect_tree();
        let mut out = Defs { map, seqs, starts, rels, iff, arrows, lists, solved, factors, broken: BTreeMap::new(), set_lines, repeated, views, numbered, digits: Rc::new(crate::judge::literal::lost_digits(src)), sliders: params.clone() };
        out.open_capital_terms(params);
        out.broken = cycles::find(&out.map, &out.lists);
        // 表の中身も「たどれない集合」にする。`set_def` を通らずに表をたどる段が、輪を枝分かれしながら何億回も回らないように
        for (n, reason) in &out.broken {
            if let Some(Def::Set(s)) = out.map.get_mut(n) {
                *s = cycles::broken(reason);
            }
        }
        out
    }

    /// 大文字・ギリシャ文字の添字の名前 `k_N`（字句では 1 つの名前 `{k_N}`。ボルツマン定数 k_B などのため）を、数列 k が定義されていて
    /// 名前 k_N そのもの（スライダー・定義）が無いときだけ、数列の項 k_(N) にする（#381）。変わらなければ None
    fn capital_terms(&self, e: &Expr, params: &Params) -> Option<Expr> {
        if self.seqs.is_empty() {
            return None;
        }
        let mut names = Vec::new();
        e.collect_vars(&mut names);
        names.iter().any(|n| self.capital_term(n, params).is_some()).then(|| e.rewrite(&|x| match x {
            Expr::Var(n) => self.capital_term(n, params),
            _ => None,
        }))
    }

    fn capital_term(&self, name: &str, params: &Params) -> Option<Expr> {
        let (head, index) = name.split_once('_')?;
        let letter = index.chars().all(|c| c.is_ascii_alphabetic()) && (index.len() == 1 || crate::parser::is_greek_letter(index));
        (letter && self.seqs.contains_key(head) && !self.map.contains_key(name) && !params.contains_key(name))
            .then(|| Expr::Index { name: head.to_string(), index: Box::new(Expr::Var(index.to_string())) })
    }

    /// 定義の中身の k_N も（引数・束縛した添字の N に値が入る前に、項の形にしておく）
    fn open_capital_terms(&mut self, params: &Params) {
        if self.seqs.is_empty() {
            return;
        }
        let read = |x: &Expr| match x {
            Expr::Var(n) => self.capital_term(n, params),
            _ => None,
        };
        let map: BTreeMap<String, Def> = self
            .map
            .iter()
            .map(|(name, d)| {
                let d = match d {
                    Def::Function { args, body } => Def::Function { args: args.clone(), body: body.rewrite(&read) },
                    Def::Value(e) => Def::Value(e.rewrite(&read)),
                    Def::Set(s) => Def::Set(s.rewrite_exprs(&read)),
                };
                (name.clone(), d)
            })
            .collect_tree();
        let mut seqs = self.seqs.clone();
        for rule in seqs.values_mut().flat_map(|s| s.rules.iter_mut()) {
            rule.body = rule.body.rewrite(&read);
        }
        self.map = map;
        self.seqs = seqs;
    }

    /// 座標を使う初項（`z_0 = x + iy`）の式
    pub(crate) fn coordinate_start(&self, name: &str, k: i64) -> Option<&Expr> {
        self.starts.get(&(name.to_string(), k))
    }

    /// 行に書いた初項（同じ行の `a_0 = 2`・座標を使う初項）の番号
    pub(crate) fn written_starts(&self, name: &str) -> Vec<i64> {
        self.starts.keys().filter(|(n, _)| n == name).map(|(_, k)| *k).collect()
    }

    /// 数列の初項の添字（スライダーの初項と、座標を使う初項のうち、いちばん小さい番号）
    pub(crate) fn first_known_term(&self, name: &str, params: &Params) -> Option<i64> {
        let coordinate = self.starts.keys().filter(|(n, _)| n == name).map(|(_, k)| *k).min();
        match (first_term(name, params), coordinate) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        }
    }

    /// 定義された名前（解析器に渡して `f(x)` を呼び出しとして読ませる）
    pub fn names(&self) -> Vec<String> {
        // 引数の名前での偏微分 S_u(a, b)（x・y・z での f_x は、今までの道が読む）
        let partial = self.map.iter().flat_map(|(name, d)| match d {
            Def::Function { args, .. } if args.len() > 1 => args.iter().filter(|a| !DIRECTIONAL_XYZ.contains(&a.as_str())).map(|a| format!("{name}{}{a}", crate::parser::PARTIAL)).collect(),
            _ => Vec::new(),
        });
        // 行列 A の χ_A(t)・m_A(t)（文書 37 の LN4。自分で決めた名前があれば、そちら）
        let polynomials = self.map.iter().filter(|(n, d)| matches!(d, Def::Value(_)) && n.len() == 1 && n.as_bytes()[0].is_ascii_uppercase() && self.factors.contains(n)).flat_map(|(n, _)| {
            let own = |name: &str| self.map.contains_key(name) || self.sliders.contains_key(name);
            let chi = format!("chi_{n}");
            let least = !own("m") && !own(&format!("m_{n}"));
            [(!own(&chi)).then_some(chi), least.then(|| format!("m{}{n}", crate::parser::PARTIAL))].into_iter().flatten()
        });
        self.map.keys().cloned().chain(self.views.parser_names()).chain(partial).chain(polynomials).collect()
    }

    pub fn get(&self, name: &str) -> Option<&Def> {
        self.map.get(name)
    }

    pub fn seq(&self, name: &str) -> Option<&Seq> {
        self.seqs.get(name)
    }

    /// 数列の定義が 1 つでもあるか
    pub(crate) fn has_sequences(&self) -> bool {
        !self.seqs.is_empty()
    }

    pub fn is_empty(&self) -> bool {
        self.map.is_empty() && self.seqs.is_empty() && self.views.is_empty()
    }
}

/// 関数の定義の本体の、→ の左が式の極限（[`crate::parser::PLIM`]）が束縛した変数から、定義の引数を外す（文書 2 の X5。D15）。
/// 解析器は左の文字を定義の名前以外すべて束縛するので、`F(a)=\lim_{ax\to1}x^2` の `a` も極限の変数になっていた。
/// 引数はパラメータと同じく近づける変数でなく、`F(2)` の 2 に置き換わる（引数はスライダーの同じ名前より優先。今の定義の決まり）。
/// 引数と同じ名前を束縛する内側の節（`\sum_{a=1}^3`）の中では、その名前は引数でない
fn free_preimage_arguments(e: &Expr, args: &[String]) -> Expr {
    use crate::parser::{binds, unroll_mlim, MLIM_INNER, PLIM, PLIM_NONE};
    if args.is_empty() {
        return e.clone();
    }
    e.rewrite(&|node| match node {
        Expr::Binder { op, var, args: targets, body } if op == PLIM => {
            let (chain, inner) = unroll_mlim(var, body);
            let mut kept: Vec<String> = chain.into_iter().filter(|v| !args.contains(v)).collect();
            if kept.is_empty() {
                kept.push(PLIM_NONE.into());
            }
            let mut inner = free_preimage_arguments(inner, args);
            for v in kept[1..].iter().rev() {
                inner = Expr::Binder { op: MLIM_INNER.into(), var: v.clone(), args: Vec::new(), body: Box::new(inner) };
            }
            let targets = targets.iter().map(|t| free_preimage_arguments(t, args)).collect();
            Some(Expr::Binder { op: op.clone(), var: kept[0].clone(), args: targets, body: Box::new(inner) })
        }
        Expr::Binder { op, var, args: bounds, body } if binds(op) && args.contains(var) => {
            let rest: Vec<String> = args.iter().filter(|a| *a != var).cloned().collect();
            Some(Expr::Binder {
                op: op.clone(),
                var: var.clone(),
                args: bounds.iter().map(|b| free_preimage_arguments(b, args)).collect(),
                body: Box::new(free_preimage_arguments(body, &rest)),
            })
        }
        _ => None,
    })
}

fn power(base: Expr, exponent: Expr) -> Expr {
    Expr::Bin(BinOp::Pow, Box::new(base), Box::new(exponent))
}

fn undo_sequence_division(body: Expr, divisor: Expr) -> Expr {
    use crate::functions::Func;
    let product = |divisor| Expr::Bin(BinOp::Mul, Box::new(body), Box::new(divisor));
    if let Expr::Num(value) = divisor {
        return if value != 0.0 && value.is_finite() { product(divisor) } else { Expr::Num(f64::NAN) };
    }
    // Multiplying by the denominator only preserves the equation where it is nonzero.
    let nonzero = Expr::Op { op: "rel:>".into(), args: vec![Expr::Call(Func::Abs, vec![divisor.clone()]), Expr::Num(0.0)] };
    let case = Expr::Op { op: "case".into(), args: vec![product(divisor), nonzero] };
    Expr::Op { op: "sequence_division".into(), args: vec![case] }
}

/// 左辺の添字を、整数係数の 1 次式として読む。
pub(crate) fn sequence_index(e: &Expr, var: &str) -> Option<(i64, i64)> {
    match e {
        Expr::Var(v) if v == var => Some((1, 0)),
        Expr::Num(n) if n.fract() == 0.0 && n.abs() <= (1_i64 << 53) as f64 => Some((0, *n as i64)),
        Expr::Neg(a) => {
            let (m, b) = sequence_index(a, var)?;
            Some((m.checked_neg()?, b.checked_neg()?))
        }
        Expr::Bin(op, a, b) => {
            let (am, ab) = sequence_index(a, var)?;
            let (bm, bb) = sequence_index(b, var)?;
            match op {
                BinOp::Add => Some((am.checked_add(bm)?, ab.checked_add(bb)?)),
                BinOp::Sub => Some((am.checked_sub(bm)?, ab.checked_sub(bb)?)),
                BinOp::Mul if am == 0 => Some((ab.checked_mul(bm)?, ab.checked_mul(bb)?)),
                BinOp::Mul if bm == 0 => Some((bb.checked_mul(am)?, bb.checked_mul(ab)?)),
                BinOp::Div if bm == 0 && am.checked_rem(bb)? == 0 && ab.checked_rem(bb)? == 0 => Some((am.checked_div(bb)?, ab.checked_div(bb)?)),
                _ => None,
            }
        }
        _ => None,
    }
}

/// a_(2n+1)、a_(n+1)^2、log(a_(n+1)) などの左辺。
pub(crate) fn sequence_head(mut e: &Expr) -> Option<SequenceHead> {
    use crate::functions::Func;
    let mut inverses = Vec::new();
    loop {
        match e {
            Expr::Bin(BinOp::Pow, base, exp) => match &**exp {
                Expr::Num(p) if *p > 0.0 && p.fract() == 0.0 => {
                    inverses.push(SequenceInverse::Root(*p));
                    e = base;
                }
                _ => return None,
            },
            Expr::Call(f @ (Func::Ln | Func::Log10), args) => {
                let [arg] = args.as_slice() else { return None };
                inverses.push(if *f == Func::Ln { SequenceInverse::Exp } else { SequenceInverse::TenToPower });
                e = arg;
            }
            Expr::Bin(BinOp::Mul, ..) => {
                let mut head = sequence_product_head(e)?;
                inverses.append(&mut head.inverses);
                head.inverses = inverses;
                return Some(head);
            }
            Expr::Bin(BinOp::Div, numerator, divisor) => {
                inverses.push(SequenceInverse::MultiplyByDivisor(divisor.as_ref().clone()));
                e = numerator;
            }
            Expr::Index { name, index } => {
                let mut vars = Vec::new();
                index.collect_vars(&mut vars);
                let [var] = vars.as_slice() else { return None };
                if crate::equation::coord_index(var).is_some() {
                    return None;
                }
                let (step, shift) = sequence_index(index, var)?;
                // 単位行列・零行列のべきの等式 I_n² = I_n は、数列の規則ではない
                if matches!(name.as_str(), "I" | "O") && inverses.iter().any(|i| matches!(i, SequenceInverse::Root(_))) {
                    return None;
                }
                return (step != 0).then(|| SequenceHead {
                    name: name.clone(),
                    index: SequenceIndex { var: var.clone(), step, shift },
                    inverses,
                });
            }
            _ => return None,
        }
    }
}

/// 数列の定義の行の形（文書 21 の RD6）: 規則の左辺 `lhs`（[`sequence_head`] で読める形）と右辺、同じ行に書いた初項（添字, 式）
pub(crate) struct SequenceRow {
    pub(crate) name: String,
    pub(crate) lhs: Expr,
    pub(crate) rhs: Expr,
    pub(crate) starts: Vec<(i64, Expr)>,
    /// `= 0` の形を一番大きい番号の項について解いた規則か
    pub(crate) solved: bool,
}

/// 行の連鎖が数列の定義の行なら、その形。1 つ目が規則（左辺の形 `a_(n+1) = …` か、`= 0` の形の漸化式）で、
/// 残りが同じ数列の初項 `a_0 = …`（`\quad`・カンマで並べた。#127・#128）のときだけ
pub(crate) fn sequence_row(chains: &[crate::parser::Chain]) -> Option<SequenceRow> {
    let (first, rest) = chains.split_first()?;
    if chains.iter().any(|c| c.rels != [Rel::Eq]) {
        return None;
    }
    let (lhs, rhs, solved) = match sequence_head(&first.exprs[0]) {
        Some(_) => (first.exprs[0].clone(), first.exprs[1].clone(), false),
        None => {
            let (lhs, rhs) = solve_recurrence(&first.exprs[0], &first.exprs[1])?;
            (lhs, rhs, true)
        }
    };
    let name = sequence_head(&lhs)?.name;
    let mut starts = Vec::with_capacity(rest.len());
    for c in rest {
        let k = match &c.exprs[0] {
            Expr::Var(v) => match split_subscript(v) {
                Some((base, digits)) if base == name => digits.parse::<i64>().ok()?,
                _ => return None,
            },
            Expr::Index { name: n, index } if *n == name => match **index {
                Expr::Num(k) if k.fract() == 0.0 && k.abs() < 1e15 => k as i64,
                _ => return None,
            },
            _ => return None,
        };
        if starts.iter().any(|(j, _)| *j == k) {
            return None;
        }
        starts.push((k, c.exprs[1].clone()));
    }
    Some(SequenceRow { name, lhs, rhs, starts, solved })
}

/// `= 0` の形の漸化式 `a_(n+2) - 5a_(n+1) + 6a_(n) = 0`（#454）を、一番大きい番号の項について解く: `(a_(n+2), 5a_(n+1) - 6a_(n))`。
/// 数列の項（添字に文字を 1 つ使う項）が 1 つの名前だけで、番号の違う項が 2 つ以上あり（漸化式）、一番大きい番号の項について 1 次のときだけ。
/// 常微分方程式の y の形（`equation.rs` の `ode_line`）と同じく、係数 $d$ を微分で求めて $-f_0 / d$。
/// 座標を使う行（`y = a_(n+1) - a_(n)` など）は解かない（今までどおり、方程式の行）
fn solve_recurrence(lhs: &Expr, rhs: &Expr) -> Option<(Expr, Expr)> {
    const TOP: &str = "#rd6top";
    let f = Expr::Bin(BinOp::Sub, Box::new(lhs.clone()), Box::new(rhs.clone()));
    if uses_coordinates(&f) {
        return None;
    }
    // 項を集める: (添字の式, 番号の (step, shift))。名前・添字の文字・step は全部同じ
    let found: RefCell<Vec<(Expr, i64)>> = RefCell::new(Vec::new());
    let key: RefCell<Option<(String, String, i64)>> = RefCell::new(None);
    let mixed = std::cell::Cell::new(false);
    let _ = f.rewrite(&|e| {
        let Expr::Index { name, index } = e else { return None };
        let mut vars = Vec::new();
        index.collect_vars(&mut vars);
        if vars.is_empty() {
            return None;
        }
        let ok = match vars.as_slice() {
            [var] if crate::equation::coord_index(var).is_none() => sequence_index(index, var).filter(|(step, _)| *step > 0).map(|(step, shift)| (var.clone(), step, shift)),
            _ => None,
        };
        let Some((var, step, shift)) = ok else {
            mixed.set(true);
            return None;
        };
        let mut key = key.borrow_mut();
        match &*key {
            Some((n, v, s)) if (n, v, *s) != (name, &var, step) => mixed.set(true),
            Some(_) => {}
            None => *key = Some((name.clone(), var, step)),
        }
        found.borrow_mut().push(((**index).clone(), shift));
        None
    });
    let (name, var, _) = key.into_inner()?;
    let found = found.into_inner();
    if mixed.get() {
        return None;
    }
    let top = found.iter().map(|f| f.1).max()?;
    if !found.iter().any(|f| f.1 != top) {
        return None;
    }
    let top_index = found.iter().find(|f| f.1 == top)?.0.clone();
    // 項を仮の名前に置き換えて微分する（一番大きい番号の項は TOP、ほかは #rd6q<番号>）
    let hold = |shift: i64| if shift == top { TOP.to_string() } else { format!("#rd6q{}", shift - top) };
    let flat = f.rewrite(&|e| match e {
        Expr::Index { name: n, index } if *n == name => sequence_index(index, &var).map(|(_, shift)| Expr::Var(hold(shift))),
        _ => None,
    });
    let ds = crate::diff::diff(&flat, TOP).ok()?;
    if ds.uses_var(TOP) || matches!(ds, Expr::Num(d) if d == 0.0 || !d.is_finite()) {
        return None;
    }
    let f0 = flat.substitute(&|v| (v == TOP).then_some(Expr::Num(0.0)));
    let body = crate::diff::neg(crate::diff::div(f0, ds));
    // 仮の名前を項に戻す
    let back = body.substitute(&|v| {
        let offset: i64 = v.strip_prefix("#rd6q")?.parse().ok()?;
        found.iter().find(|f| f.1 - top == offset).map(|f| Expr::Index { name: name.clone(), index: Box::new(f.0.clone()) })
    });
    Some((Expr::Index { name, index: Box::new(top_index) }, back))
}

fn sequence_product_head(product: &Expr) -> Option<SequenceHead> {
    let mut pending = vec![product];
    let mut factors = Vec::new();
    let mut target: Option<(usize, SequenceHead)> = None;
    let mut tied = false;
    while let Some(factor) = pending.pop() {
        if let Expr::Bin(BinOp::Mul, left, right) = factor {
            pending.extend([right.as_ref(), left.as_ref()]);
            continue;
        }
        if let Some(head) = sequence_head(factor) {
            if let Some((_, best)) = &target {
                // Parallel indices of the same sequence have a fixed order for every n.
                if head.name != best.name || head.index.var != best.index.var || head.index.step != best.index.step {
                    return None;
                }
                if head.index.shift <= best.index.shift {
                    tied |= head.index.shift == best.index.shift;
                    factors.push(factor);
                    continue;
                }
            }
            target = Some((factors.len(), head));
            tied = false;
        } else if !matches!(factor, Expr::Num(_) | Expr::Const(_) | Expr::Var(_))
            && !matches!(factor, Expr::Index { index, .. } if matches!(**index, Expr::Num(_)))
        {
            return None;
        }
        factors.push(factor);
    }
    let (target, mut head) = target?;
    if tied {
        return None;
    }
    // Divide out the other factors before undoing the target's own power or log.
    head.inverses.splice(0..0, factors.into_iter().enumerate()
        .filter(|(i, _)| *i != target)
        .map(|(_, factor)| SequenceInverse::Divide(factor.clone())));
    Some(head)
}

fn sequence_body_features(body: &Expr, name: &str) -> (bool, bool) {
    let found = std::cell::Cell::new(false);
    let has_cases = std::cell::Cell::new(false);
    let _ = body.rewrite(&|e| {
        let same = match e {
            Expr::Index { name: n, .. } => n == name,
            Expr::Var(n) => split_subscript(n).is_some_and(|(base, _)| base == name),
            _ => false,
        };
        if same {
            found.set(true);
        }
        if matches!(e, Expr::Op { op, .. } if op == "cases") {
            has_cases.set(true);
        }
        None
    });
    (found.get(), has_cases.get())
}

/// 場合分けの条件の 1 つ（`rel:…` の関係の連鎖か `Expr::Cond`）を論理式にする（#334）
pub(crate) fn condition_formula(c: &Expr) -> Result<crate::parser::Formula, String> {
    use crate::parser::{Chain, Formula};
    match c {
        Expr::Cond(f) => Ok((**f).clone()),
        Expr::Op { op, args } if op.starts_with("rel:") => {
            let rels = op
                .trim_start_matches("rel:")
                .chars()
                .map(|r| match r {
                    '<' => Rel::Lt,
                    '≤' => Rel::Le,
                    '>' => Rel::Gt,
                    '≥' => Rel::Ge,
                    _ => Rel::Eq,
                })
                .collect::<Vec<_>>();
            Ok(Formula::Chain(Chain { pos: vec![0; args.len()], exprs: args.clone(), rels }))
        }
        _ => Err("内部エラー: 条件の形".into()),
    }
}

/// 論理式の条件を「かつ」のかたまりに分けた後の、場合の数の目安（`logic::MAX_CLAUSES` と同じ）
const MAX_CASE_PIECES: usize = crate::logic::MAX_CLAUSES;

/// 負の番号の付いた名前 $c_{-1}$ の、名前と番号の間（スライダーの名前 `c_neg1`。画面の `names.ts` と同じ）
const NEGATIVE: &str = "_neg";

/// 番号の付いた名前（$c_3$ は `c3`、$c_{-1}$ は `c_neg1`）
pub(crate) fn term_name(name: &str, k: i64) -> String {
    if k < 0 { format!("{name}{NEGATIVE}{}", k.unsigned_abs()) } else { format!("{name}{k}") }
}

/// 番号の付いたスライダー c_0・c_{-1} があるか
pub(crate) fn has_numbered(name: &str, params: &Params) -> bool {
    params.keys().any(|n| n.strip_prefix(name).is_some_and(|r| !r.is_empty() && r.trim_start_matches(NEGATIVE).bytes().all(|b| b.is_ascii_digit())))
}

/// 左辺が負の番号の付いた名前 $c_{-1}$ なら、そのスライダーの名前
pub(crate) fn negative_term(e: &Expr) -> Option<String> {
    let Expr::Index { name, index } = e else { return None };
    let k = match &**index {
        Expr::Num(k) => *k,
        Expr::Neg(a) => match **a {
            Expr::Num(k) => -k,
            _ => return None,
        },
        _ => return None,
    };
    (k < 0.0 && k.fract() == 0.0 && k > -1e6 && definable(name)).then(|| term_name(name, k as i64))
}

fn initial_index(name: &str, param: &str) -> Option<i64> {
    let suffix = param.strip_prefix(name)?;
    let k: i64 = suffix.parse().ok()?;
    (k >= 0 && suffix == k.to_string()).then_some(k)
}

/// 数列の初項の添字（パラメータ a1 などのうち、いちばん小さい番号）。
pub fn first_term(name: &str, params: &Params) -> Option<i64> {
    params.keys().filter_map(|param| initial_index(name, param)).min()
}

/// 数列の項の行 `a_5 = 32` で、その項がほかの行の式だけで決まるなら、合っているかを注に書く。値は今までどおり、書いた行のほうを使う
/// （$a_n=2^n$ の $a_0$ だけを決め直す書き方）。初項（式だけでは決まらない項・$a_{n+s}=\dots$ の s 番目までの項）には何も書かない
pub(crate) fn note_fixed_term(param: &str, written: &Expr, value: num_complex::Complex64, params: &Params) {
    let defs = current();
    let Some((name, k)) = defs.seqs.keys().find_map(|n| Some((n.clone(), initial_index(n, param)?))) else { return };
    let rule = defs.seqs[&name].rules.iter().find(|r| r.index.parameter(k).is_some());
    if rule.is_none_or(|r| r.index.shift > 0 && k <= r.index.shift) {
        return;
    }
    let mut others = params.clone();
    others.remove(param);
    let mut x = Expander::new(&defs, &others);
    let Some((fixed, v)) = x.term_value(&name, k).ok().and_then(|e| x.numeric_value(&e).map(|v| (e, v))).filter(|(_, v)| v.re.is_finite() && v.im.is_finite()) else { return };
    let shown = format!("{}_{k}", screen_name(&name));
    let text = |c: num_complex::Complex64| crate::claim::value_text(c, 6);
    // 正確に持てる整数どうしは、1 の違いも違い（4999950000 と 4999950001）
    let whole = |c: num_complex::Complex64| c.im == 0.0 && c.re.fract() == 0.0 && c.re.abs() < 2f64.powi(50);
    if (v - value).norm() > 1e-9 * (1.0 + v.norm().max(value.norm())) || whole(v) && whole(value) && v != value {
        add_note(&format!("式で決まる {shown} は {} なので、成り立たない（偽）。この一覧では {shown} だけを {} に決め直して使います", text(v), text(value)));
        return;
    }
    // 漸化式の項は、分数の計算で比べる（f64 では、近い整数 4106118243 と 4106118244 も同じに見える）
    if let Some((own, right)) = crate::judge::term(&name, k, &others).zip(crate::judge::fraction_of(written, &others)) {
        let whole = own.denominator().to_string() == "1";
        let exact = if whole { own.numerator().to_string().replace('-', "−") } else { format!("{}/{}", own.numerator(), own.denominator()).replace('-', "−") };
        add_note(&if own == right { format!("式で決まる {shown} と同じ: 成り立つ（真）") } else { format!("式で決まる {shown} は {exact} なので、成り立たない（偽）。この一覧では {shown} だけを {} に決め直して使います", text(value)) });
        return;
    }
    let term = explicit_term(&name, &Expr::Num(k as f64)).unwrap_or(fixed);
    let same = crate::claim::sign_of_difference(&term, written, &others) == Some(std::cmp::Ordering::Equal);
    add_note(&if same { format!("式で決まる {shown} と同じ: 成り立つ（真）") } else { format!("式で決まる {shown} と数値では同じです（等しいかは確かめていません）") });
}

/// 数列・範囲つきの族 `name` の `k` 番目の項が、番号の式だけで決まって値があるか。
/// 自分に戻る規則（x と y が互いを使うものも）の項は初めの値がありうるので、範囲の外・どの場合にも入らない番号・1/0 の項は値が無いので、違う
fn settled_rule(defs: &Defs, name: &str, k: i64, params: &Params) -> bool {
    use crate::views::index_rows;
    /// 番号の式だけで決まるなら、使っている数列・族の名前を `open` に積みながらたどる
    fn explicit(defs: &Defs, name: &str, open: &mut Vec<String>) -> bool {
        if open.iter().any(|n| n == name) {
            return false;
        }
        let bodies = match defs.seq(name).map(|s| s.rules.as_slice()) {
            Some([r]) if !r.recursive && r.index.step == 1 && r.index.shift == 0 => vec![r.body.clone()],
            Some(_) => return false,
            None => index_rows::ranged_bodies(defs, name),
        };
        let used = std::cell::RefCell::new(BTreeSet::new());
        for b in &bodies {
            b.rewrite(&|e| {
                let n = match e {
                    Expr::Index { name, .. } => Some(name.as_str()),
                    Expr::Var(v) => split_subscript(v).map(|s| s.0),
                    _ => None,
                };
                used.borrow_mut().extend(n.map(String::from));
                None
            });
        }
        open.push(name.to_string());
        let out = used.into_inner().iter().all(|n| explicit(defs, n, open));
        open.pop();
        out
    }
    fn number(e: &Expr, params: &Params) -> Option<num_complex::Complex64> {
        let p = crate::eval::Program::compile_with(e, &[], params).ok()?;
        let mut out = [num_complex::Complex64::default()];
        p.eval_batch(&[], &mut out);
        Some(out[0])
    }
    /// 項の式
    fn at(defs: &Defs, name: &str, k: f64, params: &Params) -> Option<Expr> {
        match defs.seq(name) {
            Some(s) => s.rules.first().map(|r| r.body.substitute(&|v| (v == r.index.var).then_some(Expr::Num(k)))),
            None => index_rows::body_at(defs, name, k as i64, params),
        }
    }
    /// 数だけでできた部分に有限でない値（1/0・ln 0）が無く、場合分けはどれかの場合に入るか
    fn finite(defs: &Defs, e: &Expr, params: &Params) -> bool {
        if let Expr::Index { name, index } = e {
            return match number(index, params).map(|v| v.re).filter(|k| k.fract() == 0.0) {
                Some(k) if defs.seq(name).is_some() || !index_rows::ranged_bodies(defs, name).is_empty() => at(defs, name, k, params).is_some_and(|e| finite(defs, &e, params)),
                _ => true,
            };
        }
        if let Some(v) = number(e, params) {
            return v.re.is_finite() && v.im.is_finite();
        }
        match e {
            Expr::Neg(a) => finite(defs, a, params),
            Expr::Bin(_, a, b) => finite(defs, a, params) && finite(defs, b, params),
            Expr::Call(f, args) if *f != crate::functions::Func::Piece => args.iter().all(|a| finite(defs, a, params)),
            Expr::Tuple(items) | Expr::Matrix { items, .. } => items.iter().all(|a| finite(defs, a, params)),
            Expr::Op { op, args } if op == "cases" => {
                let mut x = Expander::new(defs, params);
                for case in args {
                    let Expr::Op { args: case, .. } = case else { return false };
                    let Some((value, conditions)) = case.split_first() else { return false };
                    let mut fits = true;
                    for c in conditions {
                        match condition_formula(c).and_then(|f| index_rows::holds(&mut x, &f)) {
                            Ok(v) => fits &= v,
                            Err(_) => return false,
                        }
                    }
                    if fits {
                        return finite(defs, value, params);
                    }
                }
                false
            }
            _ => true,
        }
    }
    (defs.seq(name).is_some() || !index_rows::ranged_bodies(defs, name).is_empty())
        && explicit(defs, name, &mut Vec::new())
        && at(defs, name, k as f64, params).is_some_and(|e| finite(defs, &e, params))
}

/// 左辺の $m_0$ が、番号の式で決まる数列・族の項なら、その項の式。点・行列の行 $m_0=m_{17}$ は定義でなく、値についての主張
/// （数の項は [`note_fixed_term`] か [`crate::claim`] が、書いた値と合うかを言う）
pub(crate) fn settled_term(e: &Expr, params: &Params) -> Option<Expr> {
    let Expr::Var(v) = e else { return None };
    let (name, digits) = split_subscript(v).filter(|_| !params.contains_key(v))?;
    let k: i64 = digits.parse().ok()?;
    let defs = current();
    (defs.get(v).is_none() && defs.coordinate_start(name, k).is_none() && settled_rule(&defs, name, k, params)).then(|| Expr::Index { name: name.into(), index: Box::new(Expr::Num(k as f64)) })
}

/// 行 `a_(n) = 式` が、前の行でもう決めた数列 a をもう一度書いた行か（どの番号も前の行の規則で決まる）。番号の文字と、左辺の番号のずれ
pub(crate) fn sequence_twice(head: &SequenceHead, rhs: &Expr) -> Option<(String, i64)> {
    let defs = current();
    let first = defs.seq(&head.name)?.rules.first()?;
    let single = head.index.step == 1 && first.index.step == 1 && !first.has_cases;
    // 比・べきの形 a_(n+1)/a_(n)=3 は、右辺を解き直して覚えるので、番号のずれだけで見分ける
    let own = first.index == head.index && (first.body == *rhs || !head.inverses.is_empty());
    (single && !own).then(|| (head.index.var.clone(), head.index.shift))
}

/// 番号 `from` から `count` 個の項の、実数の値（決まらない項は飛ばす）。どの行の規則かは問わない
pub(crate) fn real_terms(name: &str, from: i64, count: i64, params: &Params) -> Vec<(i64, f64)> {
    let defs = current();
    let mut x = Expander::new(&defs, params);
    (from..from + count).filter_map(|k| Some((k, x.term_value(name, k).ok().and_then(|e| x.numeric_value(&e)).filter(|v| v.im == 0.0 && v.re.is_finite())?.re))).collect()
}

pub(crate) fn sequence_start(head: &SequenceHead, params: &Params) -> i64 {
    let defs = current();
    if let Some(seq) = defs.seq(&head.name) {
        if seq.rules.iter().any(|rule| rule.recursive) {
            return defs.first_known_term(&head.name, params).unwrap_or_else(|| i64::from(!seq.rules.iter().any(|rule| rule.has_cases)));
        }
    }
    0
}

const MAX_SEQUENCE_PLOT_STEPS: i64 = 512;

fn sequence_plot_start<'a>(
    expander: &mut Expander<'_>,
    start: &'a Expr,
    start_error: &str,
) -> Result<(&'a str, i64), String> {
    let (name, first) = match start {
        Expr::Var(v) => {
            let (name, digits) = split_subscript(v).ok_or(start_error)?;
            (name, digits.parse::<i64>().map_err(|_| "開始項の添字が大きすぎます")?)
        }
        Expr::Index { name, index } => (name.as_str(), expander.integer(index, "開始項の添字")?),
        _ => return Err(start_error.into()),
    };
    if expander.defs.seq(name).is_none() {
        return Err(format!("数列 {name} の定義を追加してください"));
    }
    Ok((name, first))
}

fn sequence_plot_term(expander: &mut Expander<'_>, name: &str, k: i64) -> Result<Option<num_complex::Complex64>, String> {
    let expr = expander.term_value(name, k)?;
    Ok(expander.constant_value(&expr))
}

fn sequence_plot_value(expander: &mut Expander<'_>, name: &str, k: i64, label: &str) -> Result<f64, String> {
    let value = sequence_plot_term(expander, name, k)?.map(crate::eval::as_real);
    value.filter(|v| (*v as f32).is_finite())
        .ok_or_else(|| format!("{label}には有限の実数の項が必要です（{name}_{k}）"))
}

fn sequence_complex_value(expander: &mut Expander<'_>, name: &str, k: i64, label: &str) -> Result<num_complex::Complex64, String> {
    sequence_plot_term(expander, name, k)?
        .filter(|v| (v.re as f32).is_finite() && (v.im as f32).is_finite())
        .ok_or_else(|| format!("{label}には描画できる範囲の有限な項が必要です（{name}_{k}）"))
}

/// 開始項から、階段図に必要な連続した実数の項を求める。
pub(crate) fn cobweb_terms(start: &Expr, steps: &Expr, params: &Params) -> Result<Vec<f64>, String> {
    let defs = current();
    let mut expander = Expander::new(&defs, params);
    let start_error = "階段図の最初の引数は a_1 や a_(N) のように数列の項を書いてください";
    let (name, first) = sequence_plot_start(&mut expander, start, start_error)?;
    let steps = expander.integer(steps, "階段図の反復回数")?;
    if !(1..=MAX_SEQUENCE_PLOT_STEPS).contains(&steps) {
        return Err(format!("階段図の反復回数は 1〜{MAX_SEQUENCE_PLOT_STEPS} にしてください"));
    }
    let last = first.checked_add(steps).ok_or("最後の項の添字が大きすぎます")?;
    (first..=last).map(|k| sequence_plot_value(&mut expander, name, k, "階段図")).collect()
}

/// 式の頭から和・差・符号・定数との積だけをたどって、$\lfloor u\rfloor/v$ を $u/v$ に（`under` に $v$）。ほかの所に段の関数が残れば None
fn open_steps(e: &Expr, var: &str, under: &mut Vec<Expr>) -> Option<Expr> {
    let go = |e: &Expr, under: &mut Vec<Expr>| open_steps(e, var, under).map(Box::new);
    let still = |e: &Expr| {
        let found = std::cell::Cell::new(false);
        let _ = e.rewrite(&|x| {
            found.set(found.get() || matches!(x, Expr::Call(Func::Floor | Func::Ceil | Func::Round, _)));
            None
        });
        !found.get()
    };
    if still(e) {
        return Some(e.clone());
    }
    Some(match e {
        Expr::Neg(a) => Expr::Neg(go(a, under)?),
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => Expr::Bin(*op, go(a, under)?, go(b, under)?),
        Expr::Bin(BinOp::Mul, a, b) if !a.uses_var(var) && still(a) => Expr::Bin(BinOp::Mul, a.clone(), go(b, under)?),
        Expr::Bin(BinOp::Mul, a, b) if !b.uses_var(var) && still(b) => Expr::Bin(BinOp::Mul, go(a, under)?, b.clone()),
        Expr::Bin(BinOp::Div, a, b) if still(b) => match &**a {
            Expr::Call(Func::Floor | Func::Ceil | Func::Round, u) if u.len() == 1 && still(&u[0]) => {
                under.push((**b).clone());
                Expr::Bin(BinOp::Div, Box::new(u[0].clone()), b.clone())
            }
            a if !b.uses_var(var) => Expr::Bin(BinOp::Div, go(a, under)?, b.clone()),
            _ => return None,
        },
        _ => return None,
    })
}

/// 関数 f を始まりの値からくり返した値 $x_0,\ f(x_0),\ f(f(x_0)),\dots$（階段図 cobweb(f, x_0, N)）
pub(crate) fn cobweb_of(f: &str, start: &Expr, steps: &Expr, params: &Params) -> Result<Vec<f64>, String> {
    let defs = current();
    let mut expander = Expander::new(&defs, params);
    let steps = expander.integer(steps, "階段図の反復回数")?;
    if !(1..=MAX_SEQUENCE_PLOT_STEPS).contains(&steps) {
        return Err(format!("階段図の反復回数は 1〜{MAX_SEQUENCE_PLOT_STEPS} にしてください"));
    }
    let real = |v: num_complex::Complex64| (v.im == 0.0 && (v.re as f32).is_finite()).then_some(v.re);
    let start = expander.scalar(start)?;
    let first = expander.numeric_value(&start).and_then(real).ok_or("階段図の始まりは、有限な実数にしてください")?;
    let body = expander.scalar(&Expr::Apply { name: f.into(), primes: 0, args: vec![Expr::Var("#c".into())] }).map_err(|_| format!("階段図の最初の引数は、1 変数の関数の名前（{0}(x) = … の {0}）にしてください", screen_name(f)))?;
    let rule = crate::eval::Program::compile_with(&body, &["#c"], params)?;
    let mut out = vec![first];
    for k in 1..=steps {
        let mut next = [num_complex::Complex64::default()];
        rule.eval_batch(&[&[out[out.len() - 1]]], &mut next);
        out.push(real(next[0]).ok_or_else(|| format!("{k} 回目の値が、描画できる有限な実数になりません"))?);
    }
    rule.used_params().iter().for_each(|p| note_param(p));
    Ok(out)
}

/// 脱出時間の回数の上限（文書 3 の F0）。利用者の設定に上限は付けない（文書 3 の K4。2026-12-11 に利用者が決めた）ので、
/// 回数を持つ `u32` の上限。重いときは画面が知らせ、深い拡大の GPU は少しずつ描く（止まらない）
pub const MAX_ESCAPE_ITER: i64 = u32::MAX as i64;

/// 脱出時間の規則の式で $z_n$ の実部・虚部を表す変数の名前（[`escape_parts`]）
pub const ESCAPE_VARS: [&str; 4] = ["#u", "#v", "x", "y"];

/// 2 つのレーン（`vec4` の状態）の規則の式の変数（文書 3 の F7）: [成分 0, 成分 1, x, y, 成分 2, 成分 3]。
/// 初めの 4 つは [`ESCAPE_VARS`] と同じなので、1 レーンの命令列はそのまま使える
pub const STATE4_VARS: [&str; 6] = ["#u", "#v", "x", "y", "#p", "#q"];

/// 漸化式の状態の形（文書 3 の F7 の 1）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StateForm {
    /// 1 本の複素数の漸化式 $z_{n+1} = R(z_n)$（F0）
    One,
    /// 実数の 2 本の組 $(u_n, v_n)$。$u + iv$ の 1 つの複素数に詰める（1 レーン。F5 の平面の写像と同じ）
    Pair,
    /// 実数の 3 本・4 本の組。成分 0・1 と 2・3 をそれぞれ 1 つの複素数に詰める（2 レーン）
    Tuple(usize),
    /// 前の 2 項を使う 1 本の複素数の漸化式 $z_{n+1} = R(z_n, z_{n-1})$。状態は $(z_n, z_{n-1})$（2 レーン）
    TwoTerm,
}

/// 脱出時間の規則と初項（文書 3 の F0）。[`escape_parts`] が作る
pub(crate) struct EscapeParts {
    /// 数列の名前（組なら `u, v`）
    pub(crate) name: String,
    /// 規則 $z_{n+1} = R(z_n, x, y)$ の右辺の $z_n$ を $u + iv$（変数 `#u`・`#v`）に置き換えて展開した式（2 レーンならレーン 0）
    pub(crate) step: Expr,
    /// 初項の式（変数は x・y。スライダーの初項はパラメータの名前のまま）
    pub(crate) start: Expr,
    /// 最大の回数 N
    pub(crate) max_iter: u32,
    /// 2 つ目のレーンの規則と初項（文書 3 の F7。[`StateForm::Tuple`]・[`StateForm::TwoTerm`]）。あるときは、どの式も変数は [`STATE4_VARS`]
    pub(crate) wide: Option<(Expr, Expr)>,
    pub(crate) form: StateForm,
    /// 最初の初項の添字（`z_0` なら 0。臨界点の案内（F7 の 3）で画面が初項の行を探す）
    pub(crate) first: i64,
}

/// `@escape(z_0, N)` の初項 z_0 と回数 N から、規則と初項を取り出す（文書 3 の F0・D1）。
/// **項は展開しない**: 規則は 1 つ前の項だけを使う形 $z_{n+1} = R(z_n, \ldots)$ に限り、$z_n$ を $u + iv$ に置き換えた式を 1 つ作る。
/// 添字 n そのもの・場合分けを使う規則、偶数項と奇数項で別の規則は使えない。
/// 組の状態 `@escape(u_0, v_0, N)`（2〜4 本の実数の漸化式）と、前の 2 項を使う漸化式 $z_{n+1} = R(z_n, z_{n-1})$ は [`rule_parts`]（文書 3 の F7 の 1）
pub(crate) fn escape_parts(start: &Expr, steps: &Expr, params: &Params) -> Result<EscapeParts, String> {
    rule_parts(std::slice::from_ref(start), steps, params, "escape")
}

/// 複素数 $a + ib$ の式
fn complex_of(re: Expr, im: Expr) -> Expr {
    Expr::Bin(BinOp::Add, Box::new(re), Box::new(Expr::Bin(BinOp::Mul, Box::new(im), Box::new(Expr::Const(crate::parser::Constant::I)))))
}

/// [`escape_parts`] の中身。`starts` は初項の並び（1 本なら `z_0`、組なら `u_0, v_0, …`。文書 3 の F7）。
/// `what` は誤りの文に出す行の名前（`escape`・収束で塗る `converge`（文書 3 の F6））。
///
/// - 1 本で 1 つ前の項だけを使う規則（F0）は今までどおり $z_n = u + iv$ の 1 レーン
/// - 実数の 2 本の組 $(u_n, v_n)$ は、$\operatorname{Re} U + i \operatorname{Re} V$ の 1 レーンに詰める（脱出の判定 $u^2 + v^2$ は状態のユークリッドの長さ）
/// - 実数の 3 本・4 本の組は、成分 2・3 を 2 つ目のレーンにする（`vec4` の状態）。組の成分は実数で、値の実部を使う
/// - 1 本で前の 2 項 $z_n$・$z_{n-1}$ を使う規則（割線法）は、状態を $(z_n, z_{n-1})$ の 2 レーンにし、初項は $(z_1, z_0)$（2 つとも定義が要る）
pub(crate) fn rule_parts(starts: &[Expr], steps: &Expr, params: &Params, what: &str) -> Result<EscapeParts, String> {
    let defs = current();
    let mut expander = Expander::new(&defs, params);
    let start_error = format!("{what} の最初の引数には z_0 のように数列の初項を書いてください");
    if starts.len() > 4 {
        return Err(format!("{what} の組の状態は 4 本の漸化式までです（初項が {} 個あります）", starts.len()));
    }
    let mut heads: Vec<(&str, i64)> = Vec::with_capacity(starts.len());
    for s in starts {
        let head = sequence_plot_start(&mut expander, s, &start_error)?;
        if heads.iter().any(|h| h.0 == head.0) {
            return Err(format!("{what} の組の初項に、同じ数列 {} が 2 回あります", head.0));
        }
        heads.push(head);
    }
    let max_iter = expander.integer(steps, &format!("{what} の回数"))?;
    if max_iter < 1 {
        return Err(format!("{what} の回数は 1 以上の整数にしてください"));
    }
    if max_iter > MAX_ESCAPE_ITER {
        return Err(format!("{what} の回数は {MAX_ESCAPE_ITER} までです（回数を 32 ビットの整数で数えます）"));
    }
    let names: Vec<&str> = heads.iter().map(|h| h.0).collect();
    let tuple = names.len() > 1;
    let usage = |name: &str| {
        if tuple {
            format!("{what} の組の状態は {name}_{{n+1}} = ({} の式) の形の漸化式で使えます", names.iter().map(|n| format!("{n}_n")).collect::<Vec<_>>().join("・"))
        } else {
            format!("{what} は {name}_{{n+1}} = ({name}_n の式) か ({name}_n・{name}_{{n-1}} の式) の形の漸化式で使えます")
        }
    };
    // 組の成分 j の変数（実数の成分。成分 0・1 がレーン 0、2・3 がレーン 1）
    let [u, v, _, _, p, q] = STATE4_VARS;
    let slot = |j: usize| Expr::Var([u, v, p, q][j].into());
    let z = complex_of(Expr::Var(u.into()), Expr::Var(v.into()));
    let z_prev = complex_of(Expr::Var(p.into()), Expr::Var(q.into()));
    let mut bodies = Vec::with_capacity(names.len());
    let mut two_term = false;
    for name in &names {
        let seq = defs.seq(name).ok_or_else(|| usage(name))?;
        let [rule] = seq.rules.as_slice() else { return Err(usage(name)) };
        // 組では、自分の前の項を使わない成分（u_{n+1} = v_n）もある
        if (!tuple && !rule.recursive) || rule.has_cases || rule.index.step != 1 {
            return Err(usage(name));
        }
        let var = rule.index.var.as_str();
        let previous = rule.index.shift - 1;
        let other_term = std::cell::Cell::new(false);
        let uses_prev = std::cell::Cell::new(false);
        let body = rule.body.rewrite(&|e| match e {
            Expr::Index { name: n, index } if names.contains(&n.as_str()) => {
                let j = names.iter().position(|m| m == n).expect("名前はある");
                match sequence_index(index, var) {
                    Some((1, off)) if off == previous => Some(if tuple { slot(j) } else { z.clone() }),
                    // 2 項の漸化式（1 本だけ）: z_{n-1}
                    Some((1, off)) if !tuple && off == previous - 1 => {
                        uses_prev.set(true);
                        Some(z_prev.clone())
                    }
                    _ => {
                        let mut vars = Vec::new();
                        index.collect_vars(&mut vars);
                        other_term.set(other_term.get() || vars.iter().any(|w| w == var));
                        None
                    }
                }
            }
            _ => None,
        });
        let mut vars = Vec::new();
        body.collect_vars(&mut vars);
        if other_term.get() || vars.iter().any(|w| w == var) {
            return Err(usage(name));
        }
        two_term |= uses_prev.get();
        note_used(name);
        bodies.push(expander.scalar(&body)?);
    }
    let re = |e: Expr| Expr::Call(crate::functions::Func::Re, vec![e]);
    let mut first_terms = Vec::with_capacity(names.len());
    for &(name, first) in &heads {
        first_terms.push(expander.term_value(name, first)?);
    }
    let name = names.join(", ");
    let (form, step, start, wide) = match names.len() {
        1 if two_term => {
            let (n0, first) = heads[0];
            // z_{first+1} も初項として定義されているか（スライダーか、座標を使う初項）。無ければ漸化式で求めようとして z_{first−1} を探してしまう
            let next = first.checked_add(1).ok_or("開始項の添字が大きすぎます")?;
            if !(params.contains_key(&format!("{n0}{next}")) || defs.coordinate_start(n0, next).is_some()) {
                return Err(format!("前の 2 項を使う漸化式には、初項が 2 つ要ります（{n0}_{first} と {n0}_{next} を定義してください）"));
            }
            let second = expander.term_value(n0, next)?;
            let lane1 = complex_of(Expr::Var(u.into()), Expr::Var(v.into()));
            (StateForm::TwoTerm, bodies[0].clone(), second, Some((lane1, first_terms[0].clone())))
        }
        1 => (StateForm::One, bodies[0].clone(), first_terms[0].clone(), None),
        2 => {
            let step = complex_of(re(bodies[0].clone()), re(bodies[1].clone()));
            let start = complex_of(re(first_terms[0].clone()), re(first_terms[1].clone()));
            (StateForm::Pair, step, start, None)
        }
        k => {
            let lane = |a: &Expr, b: Option<&Expr>| match b {
                Some(b) => complex_of(re(a.clone()), re(b.clone())),
                None => re(a.clone()),
            };
            let step = lane(&bodies[0], Some(&bodies[1]));
            let start = lane(&first_terms[0], Some(&first_terms[1]));
            let wide = (lane(&bodies[2], bodies.get(3)), lane(&first_terms[2], first_terms.get(3)));
            (StateForm::Tuple(k), step, start, Some(wide))
        }
    };
    let big = |e: &Expr| e.node_count() > 4096;
    if big(&step) || big(&start) || wide.as_ref().is_some_and(|(a, b)| big(a) || big(b)) {
        return Err(format!("{what} の規則の式が大きすぎます"));
    }
    Ok(EscapeParts { name, step, start, max_iter: max_iter as u32, wide, form, first: heads[0].1 })
}

/// 各数列の開始項を座標にする。1 列の複素数列は実部と虚部を軸にする。
pub(crate) fn orbit_points(starts: &[Expr], steps: &Expr, dots: bool, params: &Params) -> Result<(Vec<[f64; 3]>, bool), String> {
    let defs = current();
    let mut expander = Expander::new(&defs, params);
    let start_error = "軌道の座標には a_0 や a_(N) のように数列の項を書いてください";
    let starts = starts.iter()
        .map(|start| sequence_plot_start(&mut expander, start, start_error))
        .collect::<Result<Vec<_>, _>>()?;
    // 座標を使う初項（z_0 = x + iy）は点ごとに違うので、1 本の軌道にならない（文書 3 の F0・D2）
    if let Some((name, first)) = starts.iter().find(|(name, first)| defs.coordinate_start(name, *first).is_some()) {
        return Err(format!("軌道の初項 {name}_{first} は座標を使っています（軌道は数の初項から始めてください。点ごとの図は escape で描けます）"));
    }
    let steps = orbit_steps(&mut expander, steps, dots)?;
    if starts.iter().any(|&(_, first)| first.checked_add(steps).is_none()) {
        return Err("最後の項の添字が大きすぎます".into());
    }
    // 長い軌道は、規則を 1 回だけ命令の列にして進める（値はもとの道とビットまで同じ）
    if steps > 1_000 {
        starts.iter().for_each(|&(name, first)| expander.fill_ahead(name, first + steps));
    }
    if let [(name, first)] = starts.as_slice() {
        let mut complex = false;
        let points = (0..=steps).map(|offset| {
            let v = sequence_complex_value(&mut expander, name, first + offset, "軌道")?;
            let im = if crate::eval::as_real(v).is_finite() { 0.0 } else { v.im };
            complex |= im != 0.0;
            Ok([v.re, im, 0.0])
        }).collect::<Result<_, String>>()?;
        return Ok((points, complex));
    }
    let points = (0..=steps).map(|offset| {
        let mut point = [0.0; 3];
        for (coordinate, &(name, first)) in point.iter_mut().zip(&starts) {
            *coordinate = sequence_plot_value(&mut expander, name, first + offset, "軌道")?;
        }
        Ok(point)
    }).collect::<Result<_, String>>()?;
    Ok((points, false))
}

fn orbit_steps(expander: &mut Expander<'_>, steps: &Expr, dots: bool) -> Result<i64, String> {
    let steps = expander.integer(steps, "軌道の反復回数")?;
    let max_steps = if dots { 8_192 } else { MAX_SEQUENCE_PLOT_STEPS };
    if !(0..=max_steps).contains(&steps) {
        return Err(format!("軌道の反復回数は 0〜{max_steps} にしてください"));
    }
    Ok(steps)
}

pub(crate) fn matrix_orbit(matrix: &Expr, start: &[Expr], steps: &Expr, dots: bool, params: &Params) -> Result<Vec<[f64; 3]>, String> {
    let defs = current();
    let mut expander = Expander::new(&defs, params);
    let mat = expander.scalar(matrix)?;
    let mat = Mat::of(&mat).filter(|m| m.rows == start.len() && m.cols == start.len())
        .ok_or("軌道の行列は、初期点と同じ次元の 2×2 または 3×3 の正方行列にしてください")?;
    let steps = orbit_steps(&mut expander, steps, dots)?;
    let weights: Vec<_> = mat.items.iter().map(|v| expander.number(v, "軌道の行列の成分")).collect::<Result<_, _>>()?;
    let mut point = [0.0; 3];
    for (p, expr) in point.iter_mut().zip(start) {
        *p = expander.number(expr, "軌道の初期点")?;
    }
    let mut points = Vec::with_capacity(steps as usize + 1);
    for _ in 0..=steps {
        if point.iter().any(|p| !(*p as f32).is_finite()) {
            return Err("軌道に描画できる範囲を超えた項があります（反復回数を減らしてください）".into());
        }
        points.push(point);
        let mut next = [0.0; 3];
        for (p, row) in next.iter_mut().zip(weights.chunks_exact(start.len())) {
            *p = row.iter().zip(&point).map(|(a, x)| a * x).sum();
        }
        point = next;
    }
    Ok(points)
}

/// 各添字に対応する頂点を (添字, 実部, 虚部) に置く。
pub(crate) fn recurrence_nodes(start: &Expr, count: &Expr, distance: &Expr, params: &Params) -> Result<(Vec<[f64; 3]>, f64), String> {
    let defs = current();
    let mut expander = Expander::new(&defs, params);
    let start_error = "リカレンスネットワークの開始項は a_0 などの数列の項を書いてください";
    let (name, first) = sequence_plot_start(&mut expander, start, start_error)?;
    let count = expander.integer(count, "リカレンスネットワークの項数")?;
    if !(1..=128).contains(&count) {
        return Err("リカレンスネットワークの項数は 1〜128 にしてください".into());
    }
    let distance = expander.number(distance, "リカレンスネットワークの距離")?;
    if distance < 0.0 {
        return Err("リカレンスネットワークの距離は 0 以上にしてください".into());
    }
    let last = first.checked_add(count - 1).ok_or("最後の項の添字が大きすぎます")?;
    let nodes = (first..=last).map(|k| {
        let value = sequence_complex_value(&mut expander, name, k, "リカレンスネットワーク")?;
        Ok([k as f64, value.re, value.im])
    }).collect::<Result<Vec<_>, String>>()?;
    Ok((nodes, distance))
}

/// 二変数関数 f(x, r) を、各 r について同じ初期値から反復する。
pub(crate) fn bifurcation_points(map: &str, start: &Expr, lo: &Expr, hi: &Expr, params: &Params) -> Result<Vec<[f64; 3]>, String> {
    const COLUMNS: usize = 401;
    const BURN_IN: usize = 400;
    const SAMPLES: usize = 48;
    let defs = current();
    let mut expander = Expander::new(&defs, params);
    let start = expander.number(start, "分岐図の初期値")?;
    let lo = expander.number(lo, "分岐図のパラメータの下限")?;
    let hi = expander.number(hi, "分岐図のパラメータの上限")?;
    if lo >= hi || !(lo as f32).is_finite() || !(hi as f32).is_finite() {
        return Err("分岐図の範囲は、描画できる値で下限を上限より小さくしてください".into());
    }
    let vars = ["#state", "#parameter"];
    let call = Expr::Apply { name: map.into(), primes: 0, args: vars.iter().map(|&v| Expr::Var(v.into())).collect() };
    let expr = expander.scalar(&call)?;
    if expr.node_count() > 512 {
        return Err("分岐図の写像の式が大きすぎます".into());
    }
    let program = crate::eval::Program::compile_with(&expr, &vars, params)?;
    record_used_params(program.used_params());
    let controls: Vec<_> = (0..COLUMNS).map(|k| lo + (hi - lo) * (k as f64 / (COLUMNS - 1) as f64)).collect();
    let mut states = vec![start; COLUMNS];
    let mut values = vec![num_complex::Complex64::default(); COLUMNS];
    let mut columns = vec![Vec::new(); COLUMNS];
    for step in 0..BURN_IN + SAMPLES {
        program.eval_batch(&[&states, &controls], &mut values);
        for (i, (state, value)) in states.iter_mut().zip(&values).enumerate() {
            if !state.is_finite() {
                continue;
            }
            let value = crate::eval::as_real(*value);
            *state = if (value as f32).is_finite() { value } else { f64::NAN };
            if step >= BURN_IN && state.is_finite() {
                let column = &mut columns[i];
                let value = *state as f32;
                if !column.contains(&value) {
                    column.push(value);
                }
            }
        }
    }
    Ok(controls.into_iter().zip(columns).flat_map(|(r, values)| {
        values.into_iter().map(move |v| [r, f64::from(v), 0.0])
    }).collect())
}

/// 行の使う漸化式の数列に初項が足りなければ、その誤りの文。値の決まらない項は飛ばして調べるので、足りないまま「調べた値では成り立つ」と言わないために使う
pub(crate) fn missing_start(source: &str, params: &Params) -> Option<String> {
    /// 初項が足りるかを見る番号（規則がここまでに初項へ行き着く）
    const PROBE: i64 = 12;
    let defs = current();
    let used = |name: &str| source.match_indices(&format!("{name}_(")).any(|(at, _)| !source[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_'));
    let mut names = defs.seqs.iter().filter(|(name, seq)| seq.rules.iter().any(|r| r.recursive) && used(name));
    names.find_map(|(name, _)| (PROBE..PROBE + 4).find_map(|k| Expander::new(&defs, params).term_value(name, k).err().filter(|e| e.contains("（初項 "))))
}

/// この行の規則で決まる項を描く。別の添字を指定する行には点を残す。
pub(crate) fn sequence_terms(head: &SequenceHead, from: i64, to: i64, params: &Params) -> Result<Option<Vec<(i64, num_complex::Complex64)>>, String> {
    let defs = current();
    let Some(seq) = defs.seq(&head.name) else { return Ok(None) };
    let mut x = Expander::new(&defs, params);
    let step = i128::from(head.index.step).abs();
    let start = i128::from(from) + (i128::from(head.index.shift) - i128::from(from)).rem_euclid(step);
    let mut indices: BTreeSet<i64> = (0..MAX_TERMS)
        .map(|i| start + i as i128 * step)
        .take_while(|&k| k <= i128::from(to))
        .map(|k| k as i64)
        .collect();
    indices.extend(params.keys().filter_map(|param| initial_index(&head.name, param)).filter(|k| (from..=to).contains(k)));
    let mut out = Vec::new();
    let mut first_missing = None;
    let mut has_calculated_term = false;
    let mut undefined = Vec::new();
    for k in indices.into_iter().take(MAX_TERMS) {
        let initial = params.contains_key(&format!("{}{k}", head.name));
        let rule = seq.rules.iter().find(|r| r.index.parameter(k).is_some());
        let belongs = match rule {
            Some(r) => r.index == head.index,
            None => seq.rules[0].index == head.index && initial,
        };
        if !belongs {
            continue;
        }
        let e = match x.term_value(&head.name, k) {
            Ok(e) => e,
            Err(e) if e.starts_with("変数 '") && e.contains("（初項 ") => {
                first_missing.get_or_insert(e);
                continue;
            }
            Err(e) => return Err(e),
        };
        let Some(value) = x.numeric_value(&e) else { return Ok(None) };
        if value.re.is_nan() && !initial && x.term_body(&(head.name.clone(), k), &(head.name.clone(), k)).is_ok_and(|b| matches!(b, Expr::Num(v) if v.is_nan())) {
            undefined.push(k);
        }
        out.push((k, value));
        has_calculated_term |= !initial;
    }
    if !undefined.is_empty() {
        let var = head.index.var.trim_matches(['{', '}']);
        add_note(&format!("{var} = {} の項は、0 で割る式になって決まらないので描いていません", index_list(&undefined)));
    }
    if let Some(error) = first_missing {
        if !has_calculated_term {
            return Err(error);
        }
        if let Some((_, message)) = error.split_once('（') {
            add_note(message.trim_end_matches('）'));
        }
    }
    Ok(Some(out))
}
/// 項が平面・空間の点の漸化式 $p_{n+1}=Ap_n$ の、番号 `from` からの `count` 項（文書 33 の TI10）。点の数列でなければ None
pub(crate) fn sequence_vectors(head: &SequenceHead, from: i64, count: usize, params: &Params) -> Option<Vec<Vec<f64>>> {
    let defs = current();
    defs.seq(&head.name)?;
    let mut x = Expander::new(&defs, params);
    let mut out = Vec::new();
    for k in 0..count as i64 {
        let Ok(e) = x.term_value(&head.name, from + k) else { break };
        let items = Mat::of(&e).filter(|m| (m.cols == 1 || m.rows == 1) && (2..=3).contains(&m.items.len()))?.items;
        let p: Vec<f64> = items.iter().map(|e| x.numeric_value(e).filter(|v| v.im == 0.0).map(|v| v.re)).collect::<Option<_>>()?;
        if p.iter().any(|v| !v.is_finite()) {
            break;
        }
        out.push(p);
    }
    Some(out).filter(|v| v.len() > 1)
}

/// 横の座標の表示範囲（数列の点の添字の範囲に使う。`lib.rs` が入れる）
pub fn set_view_x(lo: f64, hi: f64) {
    VIEW_X.with(|x| x.set((lo, hi)));
}

pub fn view_x() -> (f64, f64) {
    VIEW_X.with(|x| x.get())
}

/// 表示中の 3 つの座標の表示範囲（横・奥・縦の順に下端・上端。停留点を探す範囲に使う。`lib.rs` が入れる）
pub fn set_view_box(b: [f64; 6]) {
    VIEW_BOX.with(|x| x.set(b));
}

pub fn view_box() -> [f64; 6] {
    VIEW_BOX.with(|x| x.get())
}

/// 数字の添字の付いた名前 `a1` が、定義した数列の項の名前か
pub fn is_term_name(name: &str) -> bool {
    split_subscript(name).is_some_and(|(h, _)| current().seq(h).is_some()) && crate::equation::coord_index(name).is_none()
}

/// 座標を使う初項 `z_0 = x + iy` の定義があるか（文書 3 の F0・D2）
pub fn coordinate_start_defined(name: &str, k: i64) -> bool {
    current().coordinate_start(name, k).is_some()
}

/// 数列 `name` が `= 0` の形を解いた規則だけで定義されているか（文書 21 の RD6。左辺の形で定義した行があれば false）
pub(crate) fn solved_seq(name: &str) -> bool {
    current().solved.contains(name)
}

/// 今の定義の数列
pub fn seq_def(name: &str) -> Option<Seq> {
    current().seq(name).cloned()
}

/// 式が、関数の名前を呼び出さずに（値として）使っているか（`f + g`・`f ∘ g`・`sin(f)`）
fn uses_function_value(e: &Expr, names: &[String]) -> bool {
    match e {
        Expr::Var(v) => names.contains(v),
        Expr::Num(_) | Expr::Const(_) | Expr::Prime { .. } | Expr::Cond(_) | Expr::Text(_) => false,
        Expr::Neg(a) | Expr::Index { index: a, .. } => uses_function_value(a, names),
        Expr::Bin(_, a, b) => uses_function_value(a, names) || uses_function_value(b, names),
        Expr::Call(_, args) | Expr::Tuple(args) | Expr::List(args, ..) | Expr::Op { args, .. } => {
            args.iter().any(|a| uses_function_value(a, names))
        }
        // 呼び出しの引数の中の名前は値（`g(f)` は無いが、`f(g(x))` は呼び出しなので数えない）
        Expr::Apply { args, .. } => args.iter().any(|a| uses_function_value(a, names)),
        Expr::Matrix { items, .. } => items.iter().any(|a| uses_function_value(a, names)),
        Expr::Binder { args, body, .. } => args.iter().any(|a| uses_function_value(a, names)) || uses_function_value(body, names),
    }
}

/// 書いた形のままのベクトル（組・1 列か 1 行の行列と、その和・差・数との積）の `j` 番目の成分。形から分からなければ None
fn vector_component(e: &Expr, j: usize) -> Option<Expr> {
    match e {
        Expr::Tuple(items) => items.get(j - 1).cloned(),
        Expr::Matrix { rows, cols, items } if *rows == 1 || *cols == 1 => items.get(j - 1).cloned(),
        Expr::Neg(a) => Some(Expr::Neg(Box::new(vector_component(a, j)?))),
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => Some(Expr::Bin(*op, Box::new(vector_component(a, j)?), Box::new(vector_component(b, j)?))),
        Expr::Bin(op @ (BinOp::Mul | BinOp::Div), a, b) => match (has_vector_or_matrix(a), has_vector_or_matrix(b)) {
            (true, false) => Some(Expr::Bin(*op, Box::new(vector_component(a, j)?), b.clone())),
            (false, true) if *op == BinOp::Mul => Some(Expr::Bin(*op, a.clone(), Box::new(vector_component(b, j)?))),
            _ => None,
        },
        _ => None,
    }
}

/// 値が点の関数 `names` の呼び出しと、その和・差・数の倍か
fn calls_point(e: &Expr, names: &[String]) -> bool {
    match e {
        Expr::Apply { name, primes: 0, .. } => names.contains(name),
        Expr::Neg(a) => calls_point(a, names),
        Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => calls_point(a, names) || calls_point(b, names),
        Expr::Bin(BinOp::Mul | BinOp::Div, a, b) => calls_point(a, names) != calls_point(b, names),
        // 値が点の数列・番号の付いた族の項（[`pointed_rows`] の名前 `p_`）と、その和
        Expr::Index { name, .. } => names.contains(&format!("{name}_")),
        // 組で決めた名前 `v=(1,2,3)`（[`pointed_rows`] の名前 `v=`）
        Expr::Var(v) if names.iter().any(|n| n.strip_suffix('=') == Some(v)) => true,
        // 場合分けは、どれかの場合の値が点なら点
        Expr::Op { op, args } if op == "cases" => args.iter().any(|case| matches!(case, Expr::Op { op, args } if op == "case" && args.iter().any(|a| matches!(a, Expr::Tuple(_)) || calls_point(a, names)))),
        Expr::Var(v) => v.ends_with(|c: char| c.is_ascii_digit()) && names.contains(&format!("{}_", v.trim_end_matches(|c: char| c.is_ascii_digit()).trim_end_matches('_'))),
        Expr::Binder { op, body, .. } if matches!(op.as_str(), "sum" | "sumset") => matches!(**body, Expr::Tuple(_)) || calls_point(body, names),
        _ => false,
    }
}

/// 右辺が組の行 `v=(1,2,3)` の名前を `v=` と書いたもの
fn tuple_head(line: &str, names: &[String]) -> Option<String> {
    let head = plain_head(line)?;
    let chain = parse_system_with(line, names).ok()?.into_iter().next()?;
    (chain.rels == [Rel::Eq] && matches!(chain.exprs[1], Expr::Tuple(_))).then(|| format!("{head}="))
}

/// 値が点（組）の数列・番号の付いた族の行 `p_(k)=(k,k^2)`・`p_(j)=@indexed(…)` の名前。関数の名前と分けて `p_` と書く
fn pointed_rows(lines: &[&str], views: &crate::views::Claims, names: &[String]) -> Vec<String> {
    let rows: Vec<(String, Expr)> = lines
        .iter()
        .filter(|l| l.contains("_(") && l.contains('='))
        .filter_map(|l| {
            let (name, rest) = l.split_once("_(")?;
            Some((name.trim_matches(['{', '}']).to_string(), rest.split_once('=')?.1.to_string()))
        })
        .chain(crate::views::index_rows::bodies(views))
        .filter_map(|(name, body)| {
            let body = parse_system_with(&body, names).ok()?.into_iter().next()?.exprs.into_iter().next()?;
            Some((format!("{name}_"), body))
        })
        .collect();
    // 族の値に使った、組で決めた名前 `v=(1,2,3)`（族の中だけで見るので、族が無ければ集めない）
    let mut out: Vec<String> = if rows.is_empty() { Vec::new() } else { lines.iter().filter_map(|l| tuple_head(l, names)).collect() };
    loop {
        let before = out.len();
        for (name, body) in &rows {
            let vector = matches!(body, Expr::Tuple(_)) || has(body, &|e| matches!(e, Expr::Op { op, .. } if op == "unitvec" || op == "onesvec")) && !matches!(body, Expr::Op { .. } | Expr::Call(..)) || matches!(body, Expr::Op { op, .. } if op == "unitvec" || op == "onesvec");
            if !out.contains(name) && (vector || calls_point(body, &out)) {
                out.push(name.clone());
            }
        }
        if out.len() == before {
            return out;
        }
    }
}

/// 行 `E=…` の左辺の、1 文字の名前
fn plain_head(line: &str) -> Option<&str> {
    line.split_once('=').map(|(l, _)| l.trim()).filter(|l| l.len() == 1 && l.chars().all(|c| c.is_ascii_alphabetic()))
}

/// 式が、組（ベクトル）か行列を含むか（`{vec_b} = (1, 2, 3)`・`A = ⟦1, 2; 3, 4⟧` を定義として読むため）
/// 行列・ベクトルの名前 `name` の直後に、成分 2 つ以上の組が付いているか（行列に点を掛けた $Q=A(1,2)$。関数の呼び出しの形で届く）
fn times_tuple(e: &Expr, name: &str) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|e| {
        found.set(found.get() || matches!(e, Expr::Apply { name: n, primes: 0, args } if n == name && args.len() > 1));
        None
    });
    found.get()
}

fn has_vector_or_matrix(e: &Expr) -> bool {
    match e {
        Expr::Tuple(_) | Expr::Matrix { .. } => true,
        // 点のリスト `P_1 = [(1, 1), (−1, 1), …]`（周転円の γ に名前で使う。文書 4 の E2）
        Expr::List(items, ..) => items.iter().any(has_vector_or_matrix),
        Expr::Neg(a) => has_vector_or_matrix(a),
        Expr::Bin(_, a, b) => has_vector_or_matrix(a) || has_vector_or_matrix(b),
        // 交点 `Q = @meet(x^2 + y^2 = 1, y = t)` は点（引数に組が無くても。文書 6 の L7）
        Expr::Op { op, .. } if op == "meet" => true,
        // 対角行列 `A = {diag}(1, −1)` は、中に行列の括弧が無くても行列
        Expr::Op { op, .. } if op == "diag" => true,
        // 点の並びの共分散行列 `C = {cov}(P)`
        Expr::Op { op, args } if matches!(op.as_str(), "cov" | "Cov") && args.len() == 1 => true,
        Expr::Call(_, args) | Expr::Op { args, .. } => args.iter().any(has_vector_or_matrix),
        _ => false,
    }
}

// ---------------------------------------------------------------------------
// 今の定義（plot の間だけ入れる）
// ---------------------------------------------------------------------------

thread_local! {
    static CURRENT: RefCell<Rc<Defs>> = RefCell::new(Rc::new(Defs::default()));
    /// 展開で使った定義の名前（画面が、定義が変わったときに描き直す式を決めるのに使う）
    static USED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    /// 式の説明に足す注意
    static NOTES: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    /// ≠ で除いた所 h = 左 − 右 ≠ 0 の h（表示中の座標の式）。曲線なら h = 0 の点に白丸、面・領域なら h = 0 の線を点線で描く
    static EXCLUDED: RefCell<Vec<(Expr, crate::eval::Program)>> = const { RefCell::new(Vec::new()) };
    /// 集合の条件で決めた媒介変数の範囲
    static PARAM_RANGES: RefCell<Vec<(String, f64, f64)>> = const { RefCell::new(Vec::new()) };
    /// 近似を使った（範囲の形にならない条件で切り取った領域の積分）。画面の説明に「（積分は近似）」と出す
    static APPROX: RefCell<bool> = const { RefCell::new(false) };
    /// 近似の値が式に入ったか（[`expand_exactly`]）
    static ROUNDED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// 数値の手続き（定積分・極限・∞ までの和・表の無い関数の差分の導関数）を通ったか。値の表示で「≈」にする（文書 2 の V0）
    static NUMERIC: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// 座標を含む ∞ の Σ・Π を通ったか（画面の ⚙ に段 m を出す。文書 19 の D28。[`take_series_stage`]）
    static SERIES_STAGE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// 点での方向微分を定義の極限でも確かめた結果（文書 2 の W1。行の中で最初のもの。`lib.rs` が `MeshResult::ddir_report` にする）
    static DIRECTIONAL: RefCell<Option<crate::directional::DirReport>> = const { RefCell::new(None) };
    /// 展開の途中で値を使ったパラメータ（Σ の範囲の N など。展開した式には残らないので、別に覚えておく）
    static USED_PARAMS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    /// 直前にコンパイルした行が定義の行なら、その名前と、描いたものの説明（`y = f(x)` など。描かないなら None）
    static DEF_LINE: RefCell<Option<(String, Option<String>)>> = const { RefCell::new(None) };
    /// 原点から表示範囲の箱の最も遠い角までの距離（ker・Im の直線・平面の長さ。`lib.rs` が入れる）
    static REACH: RefCell<f64> = const { RefCell::new(20.0) };
    /// 作った図形を、表示範囲の箱で切るか（ker・Im）
    static TRIM: RefCell<bool> = const { RefCell::new(false) };
    /// 式の説明（「ker A（2 次元。平面）」「det = −2」）。あれば、ふつうの説明の代わりに出す
    static KIND: RefCell<Option<String>> = const { RefCell::new(None) };
    /// 横の座標の表示範囲
    static VIEW_X: std::cell::Cell<(f64, f64)> = const { std::cell::Cell::new((-10.0, 10.0)) };
    static VIEW_BOX: std::cell::Cell<[f64; 6]> = const { std::cell::Cell::new([-10.0, 10.0, -10.0, 10.0, -10.0, 10.0]) };
    /// 常微分方程式の初期値の欄（状態の成分ごとの式。計画 M9。`lib.rs` が入れる）
    static ODE_INIT: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    /// 常微分方程式の状態の名前（`x`・`y'` など。初期値の欄の見出しに使う）
    static ODE_STATES: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    /// 常微分方程式の初期時刻の欄の式（空なら 0）と、初期時刻の欄が無かった前の保存データか（#131。`lib.rs` が入れる）
    static ODE_START: RefCell<(String, bool)> = const { RefCell::new((String::new(), false)) };
    /// 常微分方程式のポアンカレ断面の欄（文書 4 の B6。`lib.rs` が入れる）
    static ODE_SECTION: RefCell<Option<crate::section::SectionSrc>> = const { RefCell::new(None) };
    /// 解いた常微分方程式の独立変数の名前と初期時刻（説明・見出しに使う。#131）
    static ODE_SOLVED: RefCell<(String, f64)> = const { RefCell::new((String::new(), f64::NAN)) };
    /// 向きの矢印を集めている間（`@orient` の行。文書 11 の BD7）は Some。境界・縁の上の積分が、値の代わりに点と向きを入れる
    static ORIENT: RefCell<Option<Vec<Oriented>>> = const { RefCell::new(None) };
    /// 複素積分の図の記録（文書 6 の Z4。行の中で最初の、値の出た複素積分。`lib.rs` が `MeshResult::contour` にする）
    static CONTOUR: RefCell<Option<crate::contour::Report>> = const { RefCell::new(None) };
}

/// 境界・縁の上の点 1 つと、積分が使う向き（文書 11 の BD7 の向きの矢印）。`d` は単位ベクトルで、向きの符号（領域を左に見る・外向き・
/// 右ねじ）と範囲の向きの反転（`{rev}`）を掛けてある。値の計算と同じ点・同じ符号から作るので、矢印と値の向きは食い違わない
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Oriented {
    pub p: [f64; 3],
    pub d: [f64; 3],
    /// 曲面の法線なら true（矢印を面から立てる）、曲線の接線なら false（線の上に矢じり）
    pub surface: bool,
    /// 同じ部分（境界の部分・縁の部分・曲面）の点は同じ番号
    pub group: usize,
    /// 重み（弧長・面積）。矢印を部分に配る数を決める
    pub w: f64,
    /// 立体の中へ向く法線（向きを逆にした立体の境界）。立体の中に隠れないように、矢印は外から面へ刺さる形（先が点の上）に描く
    pub into: bool,
}

/// 向きの矢印を集め始める（[`take_orientation`] で取り出すまで、境界・縁の上の積分は値を出さずに点と向きを入れる）
pub fn begin_orientation() {
    ORIENT.with(|o| *o.borrow_mut() = Some(Vec::new()));
}

/// 集めた向きの矢印を取り出し、集めるのをやめる
pub fn take_orientation() -> Vec<Oriented> {
    ORIENT.with(|o| o.borrow_mut().take()).unwrap_or_default()
}

fn orienting() -> bool {
    ORIENT.with(|o| o.borrow().is_some())
}

/// 向きの矢印の点を足す。`d` は長さを 1 にし、`rev` なら逆にする（長さ 0・有限でない向きは捨てる）
fn push_oriented(p: [f64; 3], d: [f64; 3], surface: bool, group: usize, w: f64, rev: bool, into: bool) {
    let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    if !(l > 0.0 && l.is_finite()) || !p.iter().all(|x| x.is_finite()) {
        return;
    }
    let s = if rev { -1.0 / l } else { 1.0 / l };
    let item = Oriented { p, d: [d[0] * s, d[1] * s, d[2] * s], surface, group, w, into };
    ORIENT.with(|o| {
        if let Some(v) = o.borrow_mut().as_mut() {
            v.push(item);
        }
    });
}

/// 常微分方程式の初期値の欄の式を入れる（[`install`] の後）
pub fn set_ode_init(v: Vec<String>) {
    ODE_INIT.with(|x| *x.borrow_mut() = v);
}

pub fn ode_init() -> Vec<String> {
    ODE_INIT.with(|x| x.borrow().clone())
}

pub fn set_ode_start_from((src, legacy): (String, bool)) {
    ODE_START.with(|x| *x.borrow_mut() = (src, legacy));
}

pub fn ode_start() -> (String, bool) {
    ODE_START.with(|x| x.borrow().clone())
}

pub fn set_ode_section(v: Option<crate::section::SectionSrc>) {
    ODE_SECTION.with(|x| *x.borrow_mut() = v);
}

pub fn ode_section() -> Option<crate::section::SectionSrc> {
    ODE_SECTION.with(|x| x.borrow().clone())
}

pub fn set_ode_solved(var: String, t0: f64) {
    ODE_SOLVED.with(|x| *x.borrow_mut() = (var, t0));
}

pub fn ode_solved() -> (String, f64) {
    ODE_SOLVED.with(|x| x.borrow().clone())
}

pub fn set_ode_states(v: Vec<String>) {
    ODE_STATES.with(|x| *x.borrow_mut() = v);
}

pub fn ode_states() -> Vec<String> {
    ODE_STATES.with(|x| x.borrow().clone())
}

/// 原点から表示範囲の箱の最も遠い角までの距離を入れる（[`install`] の後、コンパイルの前）
pub fn set_reach(r: f64) {
    if r.is_finite() && r > 0.0 {
        REACH.with(|x| *x.borrow_mut() = r);
    }
}

pub fn reach() -> f64 {
    REACH.with(|x| *x.borrow())
}

/// 作った図形を、表示範囲の箱で切る
pub fn request_trim() {
    TRIM.with(|x| *x.borrow_mut() = true);
}

pub fn trim_requested() -> bool {
    TRIM.with(|x| *x.borrow())
}

/// 式の説明を決める（ふつうの説明の代わりに出す）
pub fn set_kind(label: String) {
    KIND.with(|x| *x.borrow_mut() = Some(label));
}

pub(crate) fn clear_kind() {
    KIND.with(|x| *x.borrow_mut() = None);
}

pub fn kind_label() -> Option<String> {
    KIND.with(|x| x.borrow().clone()).map(crate::generic::atoms::text)
}

/// 式を展開して、行列・ベクトルなら (行の数, 列の数, 成分の式)。そうでなければ None（計画 M7 の、行列を描く行の判定）
pub fn matrix_value(e: &Expr, params: &Params) -> Result<Option<(usize, usize, Vec<Expr>)>, String> {
    let defs = current();
    let mut x = Expander::new(&defs, params);
    Ok(match x.val(units::sized_inside(e, params).as_ref().unwrap_or(e))? {
        Val::S(v) => Mat::of(&v).map(|m| (m.rows, m.cols, m.items)),
        Val::Fn { .. } => None,
    })
}

/// 式を展開して、数ならその式。行列・ベクトルなら None（文書 33 の TI4）
pub(crate) fn number_value(e: &Expr, params: &Params) -> Result<Option<Expr>, String> {
    let defs = current();
    let v = Expander::new(&defs, params).scalar(e)?;
    Ok(Mat::of(&v).is_none().then_some(v))
}

/// `@span(v₁, …, v_k)` の列が v_i の行列（行・列・成分。文書 23 の ST4・D11）
pub fn span_value(args: &[Expr], params: &Params) -> Result<(usize, usize, Vec<Expr>), String> {
    let defs = current();
    let m = Expander::new(&defs, params).span_columns(args)?;
    Ok((m.rows, m.cols, m.items))
}

/// 名前が、2 列以上の行列を値に持つ定義か（`A ⊕ B` の ⊕ を直和と読む左の式。文書 21 の RD14。列ベクトルは数の組と見分けにくいので入れない）
pub fn is_matrix_name(name: &str) -> bool {
    if !matches!(current().get(name), Some(Def::Value(_))) {
        return false;
    }
    matches!(matrix_value(&Expr::Var(name.to_string()), &Params::new()), Ok(Some((r, c, _))) if r * c > 1 && c > 1)
}

/// 式が使っている、座標・媒介変数でない名前を「使ったパラメータ」に数える（まだ定義されていない文字でもよい。
/// 行列の定義の成分の文字が後からスライダーになったときに、その行を描き直すため）
pub fn note_names(items: &[Expr]) {
    let mut vs = Vec::new();
    items.iter().for_each(|e| e.collect_vars(&mut vs));
    USED_PARAMS.with(|u| {
        let mut u = u.borrow_mut();
        for v in vs {
            if definable(&v) && !u.contains(&v) {
                u.push(v);
            }
        }
    });
}

/// 成分が全部、数とパラメータだけの式なら、その値（座標・媒介変数を含めば None）
pub fn numbers(items: &[Expr], params: &Params) -> Option<Vec<f64>> {
    items
        .iter()
        .map(|e| {
            let prog = crate::eval::Program::compile_with(e, &[], params).ok()?;
            USED_PARAMS.with(|u| {
                let mut u = u.borrow_mut();
                for p in prog.used_params() {
                    if !u.contains(p) {
                        u.push(p.clone());
                    }
                }
            });
            let mut out = [num_complex::Complex64::new(0.0, 0.0)];
            prog.eval_batch(&[], &mut out);
            let v = crate::eval::as_real(out[0]);
            v.is_finite().then_some(v)
        })
        .collect()
}

/// [`install`] の戻り値。捨てると、前の定義に戻す
pub struct Installed(Option<Rc<Defs>>);

impl Drop for Installed {
    fn drop(&mut self) {
        if let Some(prev) = self.0.take() {
            CURRENT.with(|c| *c.borrow_mut() = prev);
        }
    }
}

/// 前に入れた定義の表を、もう一度使う（戻り値を捨てるまで）。使った定義などの記録は、そのまま
pub(crate) fn again(defs: &Rc<Defs>) -> Installed {
    Installed(Some(CURRENT.with(|c| std::mem::replace(&mut *c.borrow_mut(), defs.clone()))))
}

/// 今の定義に、値の定義 `name` を 1 つ足す（戻り値を捨てるまで）。使った定義などの記録は、そのまま（番号の座標。`numbered.rs`）
pub(crate) fn with_value(name: &str, value: Expr) -> Installed {
    let mut defs = (*current()).clone();
    defs.map.insert(name.to_string(), Def::Value(value));
    Installed(Some(CURRENT.with(|c| std::mem::replace(&mut *c.borrow_mut(), Rc::new(defs)))))
}

/// 定義を入れる（戻り値を捨てるまで）。使った定義の名前と、定義の行の印も空にする
pub fn install(mut defs: Defs) -> Installed {
    USED.with(|u| u.borrow_mut().clear());
    USED_PARAMS.with(|u| u.borrow_mut().clear());
    APPROX.with(|a| *a.borrow_mut() = false);
    NUMERIC.with(|n| n.set(false));
    SERIES_STAGE.with(|n| n.set(false));
    DIRECTIONAL.with(|d| *d.borrow_mut() = None);
    NOTES.with(|n| n.borrow_mut().clear());
    EXCLUDED.with(|n| n.borrow_mut().clear());
    PARAM_RANGES.with(|r| r.borrow_mut().clear());
    DEF_LINE.with(|d| *d.borrow_mut() = None);
    REACH.with(|x| *x.borrow_mut() = 20.0);
    TRIM.with(|x| *x.borrow_mut() = false);
    KIND.with(|x| *x.borrow_mut() = None);
    crate::relation::class::clear();
    crate::relation::order::clear();
    ODE_INIT.with(|x| x.borrow_mut().clear());
    ODE_STATES.with(|x| x.borrow_mut().clear());
    ODE_START.with(|x| *x.borrow_mut() = (String::new(), false));
    ODE_SECTION.with(|x| *x.borrow_mut() = None);
    ODE_SOLVED.with(|x| *x.borrow_mut() = (String::new(), f64::NAN));
    ORIENT.with(|o| *o.borrow_mut() = None);
    CONTOUR.with(|c| *c.borrow_mut() = None);
    let numbered = std::mem::take(&mut defs.numbered);
    let out = Installed(Some(CURRENT.with(|c| std::mem::replace(&mut *c.borrow_mut(), Rc::new(defs)))));
    if !numbered.is_empty() {
        settle(&numbered);
    }
    out
}

/// 点・行列の数列・族 $m_k=\frac1n\sum_jx_j$ の下の行 $m_0=m_{17}$ を、今の定義から外す。もう決まった項についての主張なので（[`settled_term`]）、
/// 偽の行があっても、ほかの行の $m_0$ は式で決まる値のまま
fn settle(names: &BTreeSet<String>) {
    let defs = current();
    let params = &defs.sliders;
    let (used, used_params) = (USED.take(), USED_PARAMS.take());
    let found: Vec<(&String, (String, i64))> = isolated(|| {
        let start = |name: &str| split_subscript(name).and_then(|(n, k)| Some((n.to_string(), k.parse::<i64>().ok()?)));
        // 座標を使う初項 `z_0 = (x, y)`。座標の名前 w に決めたベクトルは、座標でない
        let moving = |e: &Expr| {
            let mut names = Vec::new();
            e.collect_vars(&mut names);
            names.iter().any(|n| crate::equation::coord_index(n).is_some() && !defs.map.contains_key(n))
        };
        names
            .iter()
            .filter_map(|name| Some((name, start(name)?)))
            .filter(|(name, at)| defs.map.contains_key(*name) && !defs.starts.get(at).is_some_and(&moving) && settled_rule(&defs, &at.0, at.1, params))
            .collect()
    });
    USED.set(used);
    USED_PARAMS.set(used_params);
    if found.is_empty() {
        return;
    }
    let mut kept = (*defs).clone();
    for (name, at) in &found {
        kept.map.remove(*name);
        kept.starts.remove(at);
    }
    CURRENT.set(Rc::new(kept));
}

/// 式の中の数 `v` が、書いた値そのものと言えないか（倍精度で下の桁が落ちた字句・$2^{53}$ 以上の整数・計算の途中で丸めた小数）
pub(crate) fn unsure_number(v: f64) -> bool {
    clipped_number(v) || crate::belongs::is_rounded(v)
}

/// そのうち、書いた字句が倍精度に収まらず、桁が落ちたもの（計算の途中で丸めた印は見ない）
pub(crate) fn clipped_number(v: f64) -> bool {
    !v.is_finite() || v.fract() == 0.0 && v.abs() >= 9007199254740992.0 || current().digits.contains_key(&v.abs().to_bits())
}

fn current() -> Rc<Defs> {
    CURRENT.with(|c| c.borrow().clone())
}

/// 今の行の途中で、ほかの行を 1 つ読んで図形を作る（文書 25 の `views::figure`）。種類の文・注記・定義の行の印・媒介変数の範囲などの
/// 「行に 1 つの記録」を取っておいて空にし、終わったら戻す。使った定義とスライダーの記録（[`used`]・[`used_params`]）は、そのまま足していく
pub(crate) fn isolated<T>(f: impl FnOnce() -> T) -> T {
    let outer = Isolated::set_aside();
    let out = f();
    outer.put_back();
    out
}

/// [`isolated`] が取っておく記録。[`isolated`] は呼ぶ所ごと（2027-01-01 に 754 か所）に写しができるので、出し入れは 1 つの関数にする
struct Isolated {
    kind: Option<String>,
    def: Option<(String, Option<String>)>,
    notes: Vec<String>,
    excluded: Vec<(Expr, crate::eval::Program)>,
    ranges: Vec<(String, f64, f64)>,
    approx: bool,
    numeric: bool,
    stage: bool,
    directional: Option<crate::directional::DirReport>,
    orient: Option<Vec<Oriented>>,
    contour: Option<crate::contour::Report>,
    trim: bool,
    init: Vec<String>,
    states: Vec<String>,
    start: (String, bool),
    section: Option<crate::section::SectionSrc>,
    solved: (String, f64),
    marks: Vec<crate::claim::doubt::Doubt>,
}

impl Isolated {
    #[inline(never)]
    fn set_aside() -> Isolated {
        Isolated {
            kind: KIND.take(),
            def: DEF_LINE.take(),
            notes: NOTES.take(),
            excluded: EXCLUDED.take(),
            ranges: PARAM_RANGES.take(),
            approx: APPROX.take(),
            numeric: NUMERIC.take(),
            stage: SERIES_STAGE.take(),
            directional: DIRECTIONAL.take(),
            orient: ORIENT.take(),
            contour: CONTOUR.take(),
            trim: TRIM.take(),
            init: ODE_INIT.take(),
            states: ODE_STATES.take(),
            start: ODE_START.take(),
            section: ODE_SECTION.take(),
            solved: ODE_SOLVED.replace((String::new(), f64::NAN)),
            marks: crate::claim::doubt::set_aside(),
        }
    }

    #[inline(never)]
    fn put_back(self) {
        crate::claim::doubt::put_back(self.marks);
        KIND.set(self.kind);
        DEF_LINE.set(self.def);
        NOTES.set(self.notes);
        EXCLUDED.set(self.excluded);
        PARAM_RANGES.set(self.ranges);
        APPROX.set(self.approx);
        NUMERIC.set(self.numeric);
        SERIES_STAGE.set(self.stage);
        DIRECTIONAL.set(self.directional);
        ORIENT.set(self.orient);
        CONTOUR.set(self.contour);
        TRIM.set(self.trim);
        ODE_INIT.set(self.init);
        ODE_STATES.set(self.states);
        ODE_START.set(self.start);
        ODE_SECTION.set(self.section);
        ODE_SOLVED.set(self.solved);
    }
}

/// `f` の間に使った定義とスライダーを、別に集める（外の記録にも足す。漸化式の段を覚えるとき。`views/recursion.rs`）
pub(crate) fn recorded<T>(f: impl FnOnce() -> T) -> (T, Vec<String>, Vec<String>) {
    let (used, params) = (USED.take(), USED_PARAMS.take());
    let out = f();
    let (new, more) = (USED.replace(used), USED_PARAMS.replace(params));
    new.iter().for_each(|n| note_used(n));
    note_params(&more);
    (out, new, more)
}

/// 今の定義の表（厳密値の道 `exact::convert` が、展開の段を通らずに定義を読むため）
pub(crate) fn current_defs() -> Rc<Defs> {
    current()
}

/// 番号の式 1 つで決まる数列 `a_(n) = 右辺` の、番号 `index` の項の式（漸化式・場合分けの数列は None）
pub(crate) fn explicit_term(name: &str, index: &Expr) -> Option<Expr> {
    let defs = current();
    let (var, body) = defs.seq(name)?.explicit()?;
    note_used(name);
    Some(body.substitute(&|v: &str| (v == var).then(|| index.clone())))
}

/// 今の定義の名前
pub fn names() -> Vec<String> {
    current().names()
}

/// 集合の定義（計画 M11）。使ったら、使った定義に数える。複素数の集合は、平面の集合に直して返す（文書 26 の SN19）
pub fn set_def(name: &str) -> Option<crate::parser::SetE> {
    set_def_written(name).map(|s| crate::views::complex_sets::lift_set(&s).unwrap_or(s))
}

/// 条件が、集合を ∩・∖ でつないだものへの所属か（名前は定義をたどる）
fn overlaps(f: &crate::parser::Formula, depth: usize) -> bool {
    use crate::parser::{Formula, SetE};
    fn joined(s: &SetE, depth: usize) -> bool {
        match s {
            SetE::Inter(..) | SetE::Diff(..) => true,
            SetE::Named(n) if depth < 8 => set_def(n).is_some_and(|s| joined(&s, depth + 1)),
            _ => false,
        }
    }
    match f {
        Formula::In(_, s) => joined(s, depth),
        Formula::And(v) => v.iter().any(|g| overlaps(g, depth)),
        _ => false,
    }
}

/// 書いたままの [`set_def`]
pub(crate) fn set_def_written(name: &str) -> Option<crate::parser::SetE> {
    // 不連続点の集合 D_f など、名前で運ぶ集合（文書 28 の 2.7a）
    if let Some(s) = crate::views::measure::named_set(name).or_else(|| crate::views::setmath::named_set(name)).or_else(|| crate::relation::closure::named_set(name)) {
        return Some(s);
    }
    // 定義の中の、漸化式の段 C_k（文書 26 の SN17）は、使う所で番号を値にする
    let settled = |s| crate::views::disc::condition::settle_set(&s).unwrap_or(s);
    defined_set(name).map(|s| crate::views::terms::open(crate::views::limits::open(crate::views::recursion::settled(settled(s)))))
}

/// 定義に書いたままの集合（点の文字 $x\in\{0,1\}^4$ を、成分の組に開かない）
pub(crate) fn set_as_written(name: &str) -> Option<crate::parser::SetE> {
    defined_set(name)
}

fn defined_set(name: &str) -> Option<crate::parser::SetE> {
    let defs = current();
    if let Some(reason) = defs.broken.get(name) {
        note_used(name);
        return Some(cycles::broken(reason));
    }
    match defs.get(name) {
        Some(Def::Set(s)) => {
            note_used(name);
            // 数直線の集合の閉包・内部・境界は、区間と点に直して渡す（文書 26 の SN22）。決まらなければ書いたまま返し、使う側が誤りを出す
            if let Some(Ok(open)) = crate::views::topology::resolved(s) {
                return Some(open);
            }
            // 定義の中の ⋃・⋂ は、使う所で展開する（端のスライダーを、使う行のスライダーに数える）。多すぎて展開できなければ
            // そのまま返し、誤りは使う側が出す（所属は番号の式から決める。crate::belongs）
            if s.has_big() {
                // 終わりの無い ⋃・⋂・上極限で、区間の和に直せるもの（文書 28 の 2.7a）
                if let Some(open) = crate::views::measure::open_endless(s, &defs.sliders) {
                    return Some(open);
                }
                if let Ok(crate::parser::Formula::Set(open)) = expand_big(&crate::parser::Formula::Set(s.clone()), &defs.sliders) {
                    return Some(open);
                }
            }
            Some(s.clone())
        }
        // 波括弧の並びで定義した名前は、集合の位置でだけ有限集合（文書 13 の FN0・D2）
        _ => defs.lists.get(name).cloned().or_else(|| crate::views::measure::claimed_set(&defs.views, name, &defs.sliders)).inspect(|_| note_used(name)),
    }
}

/// 行 `source` が、自分自身を使う集合の定義の行なら、その誤りの文（#387）。同じ名前を 2 度定義していれば、使われている行だけ
pub fn self_use_error(source: &str) -> Option<String> {
    let defs = current();
    if defs.broken.is_empty() {
        return None;
    }
    let line = source.trim();
    let line = arrow_body(line).unwrap_or(line);
    let (name, _) = defs.set_lines.iter().find(|(n, l)| defs.broken.contains_key(*n) && l.as_str() == line)?;
    note_used(name);
    defs.broken.get(name).cloned()
}

/// 集合 s が（定義をたどって）自分自身を使う集合に行き着くなら、その誤りの文（#387）
pub(crate) fn broken_use(s: &crate::parser::SetE) -> Option<String> {
    let defs = current();
    if defs.broken.is_empty() {
        return None;
    }
    cycles::reaches(s, &defs.map, &defs.lists, &defs.broken).inspect(|n| note_used(n)).and_then(|n| defs.broken.get(&n).cloned())
}

/// 集合として定義した名前（`S = ⦃1, 2⦄`・`A = {(x, y) ∣ …}`）か。使った定義には数えない（`@lb(S)` の読み分け。文書 21 の D5）
pub fn is_set_name(name: &str) -> bool {
    let defs = current();
    matches!(defs.get(name), Some(Def::Set(_))) || defs.lists.contains_key(name) || crate::views::measure::is_claimed_set(&defs.views, name) || crate::views::setmath::is_made(name) || crate::relation::closure::is_name(name)
}

/// 波括弧の並びで定義した名前（`A = ⦃1, 2, 3⦄`）か（文書 13 の FN0）。名前だけの行は、今までどおりベクトル・点の行にする
pub fn brace_list(name: &str) -> bool {
    current().lists.contains_key(name)
}

/// 数の並びの定義 `L = [1, 2, 4]` の右辺か（文書 25 の FV2。項は `L_1`・`L_(k)`）。座標・媒介変数を使う並びは、今までどおりの読み方。
/// `r = [1, 2, 3]` は極座標の円の並びなので定義にしない（スライダーの名前・座標は、呼ぶ側が先に外す）
fn number_list(name: &str, e: &Expr, params: &Params) -> bool {
    name != "r" && matches!(e, Expr::List(items, ..) if !items.is_empty()) && !has_vector_or_matrix(e) && !uses_coordinates(e) && free_param_vars(e, params).is_empty()
}

/// 決めていない測度の名前と、数 2 つの並びの大文字の名前の積（`{lambda}(A)`・`m(A)`）が、式の中にあるか
fn sizes_interval(e: &Expr, map: &BTreeMap<String, Def>, params: &Params) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|x: &Expr| {
        if let Expr::Bin(BinOp::Mul, a, b) = x {
            if let (Expr::Var(m), Expr::Var(s)) = (&**a, &**b) {
                let free = crate::parser::notation::MEASURE_NAMES.contains(&m.as_str()) && !params.contains_key(m) && !map.contains_key(m);
                if free && s.starts_with(|c: char| c.is_ascii_uppercase()) && matches!(map.get(s), Some(Def::Value(Expr::List(v, ..))) if v.len() == 2) {
                    found.set(true);
                }
            }
        }
        None
    });
    found.get()
}

/// 数 2 つの並び `A = [0, 2]` で定義した大文字の名前か。集合を取る所（$\mu(A)$）では、閉区間として読む
pub(crate) fn interval_name(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_uppercase()) && matches!(current().get(name), Some(Def::Value(Expr::List(v, ..))) if v.len() == 2)
}

/// 数の並びとして定義した名前か（[`number_list`]）
pub(crate) fn is_number_list(defs: &Defs, name: &str, params: &Params) -> bool {
    matches!(defs.get(name), Some(Def::Value(e)) if number_list(name, e, params))
}

/// 並び `L` の `k` 番目（1 から）の項
fn list_item(name: &str, items: &[Expr], k: i64) -> Result<Expr, String> {
    let item = usize::try_from(k).ok().and_then(|k| items.get(k.checked_sub(1)?));
    item.cloned().ok_or_else(|| format!("{name} は {} 個の並びなので、{k} 番目はありません（番号は 1 から）", items.len()))
}

/// 波括弧の並びの定義の行 `名前 = ⦃要素, 要素, …⦄`（latex.ts が `A=\{1,2,3\}` に付けた印。文書 13 の FN0・D2）なら、
/// (名前, 丸括弧の組に読み替えた行 `名前 = (要素, …)`, 有限集合)。中身の深さ 0 にカンマがあり、縦線 ∣ が無く、右辺がこの括弧だけのとき
pub fn brace_list_line(src: &str) -> Option<(String, String, crate::parser::SetE)> {
    let (lhs, rhs) = src.split_once('=')?;
    let name = set_def_name(lhs);
    if name.is_empty() || !name.chars().all(|c| c.is_alphanumeric() || c == '_') {
        return None;
    }
    let inner = rhs.trim().strip_prefix('⦃')?.strip_suffix('⦄')?;
    let mut depth = 0i32;
    let mut comma = false;
    for c in inner.chars() {
        match c {
            '(' | '[' | '⦃' | '⟦' | '{' => depth += 1,
            ')' | ']' | '⦄' | '⟧' | '}' => {
                depth -= 1;
                if depth < 0 {
                    return None;
                }
            }
            ',' if depth == 0 => comma = true,
            '∣' if depth == 0 => return None,
            _ => {}
        }
    }
    if depth != 0 || !comma {
        return None;
    }
    let set = match crate::parser::parse_formula(&format!("⦃{inner}⦄"), &[]) {
        Ok(crate::parser::Formula::Set(s @ crate::parser::SetE::Finite(_))) => s,
        _ => return None,
    };
    Some((name, format!("{lhs}=({inner})"), set))
}

/// 点の定義（`A = (1, 2)`・`\mathrm{A}(1, 2)`。値が組の、引数の無い定義）なら、その組（中の定義は展開する。パラメータは名前のまま）。
/// `A ∈ C`・`A ∈ ⦃(x, y) ∣ …⦄` の点の名前を組にするため（2026-12-09 の AB2c。Q7・Q10）。使ったら、使った定義に数える
pub fn defined_point(name: &str) -> Option<Expr> {
    if !matches!(current().get(name), Some(Def::Value(_))) {
        return None;
    }
    match expand(&Expr::Var(name.to_string()), &Params::default()) {
        Ok(t @ Expr::Tuple(_)) => {
            note_used(name);
            Some(t)
        }
        _ => None,
    }
}

/// 式の説明に足す注意（「≠ は描けないので無視」など）
/// ≠ で除いた所の式 h（[`EXCLUDED`]）を足す
pub fn add_excluded(expr: Expr, h: crate::eval::Program) {
    EXCLUDED.with(|n| n.borrow_mut().push((expr, h)));
}

/// ≠ で除いた所の式を取り出す（空にする）
pub fn take_excluded() -> Vec<(Expr, crate::eval::Program)> {
    EXCLUDED.with(|n| std::mem::take(&mut *n.borrow_mut()))
}

/// 展開の途中で値を使ったパラメータを覚える（展開した式に残らないもの）
fn record_used_params(names: &[String]) {
    USED_PARAMS.with(|u| {
        let mut u = u.borrow_mut();
        for p in names {
            if !u.contains(p) {
                u.push(p.clone());
            }
        }
    });
}

/// 読み方の試し。うまくいかなければ、途中で付いた注記を捨てる（使わなかった読み方の注を、答えに付けない）
pub(crate) fn trial<T>(f: impl FnOnce() -> Option<T>) -> Option<T> {
    let before = NOTES.with(|n| n.borrow().clone());
    let out = f();
    if out.is_none() {
        NOTES.set(before);
    }
    out
}

pub fn add_note(s: &str) {
    if ["近似", "打ち切り", "までの和"].iter().any(|w| s.contains(w)) {
        ROUNDED.with(|r| r.set(true));
    }
    NOTES.with(|n| {
        let mut n = n.borrow_mut();
        if !n.iter().any(|x| x == s) {
            n.push(s.to_string());
        }
    });
}

/// 式の説明に、条件に合う注意があるか
pub(crate) fn noted(ok: &dyn Fn(&str) -> bool) -> bool {
    NOTES.with(|n| n.borrow().iter().any(|n| ok(n)))
}

/// 等分した点で求めた最大・最小の注
pub(crate) const SAMPLED_EXTREMUM: &str = "max・min は 64 等分の点での近似";

/// 頭が `head` の注意だけを消す（ほかの道で試し読みしたときの、別の読み方の注意）
pub(crate) fn forget_note(head: &str) {
    NOTES.with(|n| n.borrow_mut().retain(|n| !n.starts_with(head)));
}

/// 式の説明に足した注意を消す（値が出ずに、別の道で描き直すとき。文書 2 の X3）
pub(crate) fn clear_notes() {
    NOTES.with(|n| n.borrow_mut().clear());
}

/// 式の説明に足す注意
/// 条件に合う注を消す（後の段が、行の図を別の図に替えたとき）
pub(crate) fn drop_notes(gone: impl Fn(&str) -> bool) {
    NOTES.with(|n| n.borrow_mut().retain(|x| !gone(x)));
}

pub fn notes() -> Vec<String> {
    let all = NOTES.with(|n| n.borrow().clone());
    // 剰余の集合は、数直線の集合としての開閉・長さを言わない
    let classes = all.iter().any(|n| n == crate::textbook::CLASSES);
    all.into_iter().map(crate::generic::atoms::text).filter(|n| !crate::generic::atoms::line_only(n) && !(classes && n.starts_with("ℝ の"))).collect()
}

/// 媒介変数の範囲を決める（{(cos t, sin t) | 0 ≤ t ≤ π} の条件から。画面の範囲の欄より優先する）
pub fn set_param_range(name: &str, lo: f64, hi: f64) {
    PARAM_RANGES.with(|r| r.borrow_mut().push((name.to_string(), lo, hi)));
}

/// [`set_param_range`] で決めた範囲を忘れる（交点の相手の行を読む前。文書 15 の PI4）
pub fn clear_param_ranges() {
    PARAM_RANGES.with(|r| r.borrow_mut().clear());
}

/// [`set_param_range`] で決めた媒介変数の範囲
pub fn param_range(name: &str) -> Option<(f64, f64)> {
    PARAM_RANGES.with(|r| r.borrow().iter().find(|(n, _, _)| n == name).map(|(_, a, b)| (*a, *b)))
}

/// 展開で使った定義の名前（重複なし、出てきた順）
pub fn used() -> Vec<String> {
    crate::generic::origins(USED.with(|u| u.borrow().clone())).iter().map(|n| crate::relation::sign_text(n)).collect()
}

/// 近似を使ったか（[`install`] の後。範囲の形にならない条件で切り取った領域の積分）
pub fn approximate() -> bool {
    APPROX.with(|a| *a.borrow())
}

/// 数値の手続きを通ったか（[`install`] の後。文書 2 の V0）
pub fn numeric_used() -> bool {
    NUMERIC.with(|n| n.get())
}

/// 数値の手続きを通った印を立てる（定積分・極限・∞ までの和・差分の導関数）
pub(crate) fn mark_numeric() {
    NUMERIC.with(|n| n.set(true));
}

/// 値を f64 に丸めた印を立てる（数値で探した最大・最小）。表示は変えず、主張の判定が、その値を正確な数として比べない
pub(crate) fn mark_rounded() {
    ROUNDED.with(|r| r.set(true));
}

/// f の中で、数値の手続き（積分・極限・無限和）・近似・f64 に丸めた最大最小を通ったか（外の印はそのまま残す）
pub(crate) fn numeric_in<T>(f: impl FnOnce() -> T) -> (T, bool) {
    let saved = (approximate(), numeric_used(), ROUNDED.with(|r| r.replace(false)));
    APPROX.with(|a| *a.borrow_mut() = false);
    NUMERIC.with(|n| n.set(false));
    let (out, doubts) = crate::claim::doubt::within(f);
    let numeric = approximate() || numeric_used() || ROUNDED.with(|r| r.get()) || !doubts.is_empty();
    APPROX.with(|a| *a.borrow_mut() |= saved.0);
    NUMERIC.with(|n| n.set(n.get() || saved.1));
    ROUNDED.with(|r| r.set(r.get() || saved.2));
    (out, numeric)
}

/// 数を丸めずに [`expand`] した式と、それでも近似の値が入ったか（文の判定で使う。文書 33 の TI11）
pub(crate) fn expand_exactly(e: &Expr, params: &Params) -> (Result<Expr, String>, bool) {
    let saved = (approximate(), numeric_used(), ROUNDED.with(|r| r.get()));
    APPROX.with(|a| *a.borrow_mut() = false);
    NUMERIC.with(|n| n.set(false));
    ROUNDED.with(|r| r.set(false));
    let (out, doubts) = crate::claim::doubt::within(|| crate::diff::exactly(|| expand(e, params)));
    let rounded = approximate() || numeric_used() || ROUNDED.with(|r| r.get()) || !doubts.is_empty();
    APPROX.with(|a| *a.borrow_mut() |= saved.0);
    NUMERIC.with(|n| n.set(n.get() || saved.1));
    ROUNDED.with(|r| r.set(saved.2));
    (out, rounded)
}

/// 座標を含む ∞ の Σ・Π を通った印を立てる（文書 19 の D28）
fn mark_series_stage() {
    SERIES_STAGE.with(|n| n.set(true));
}

/// 前に呼んでから、座標を含む ∞ の Σ・Π（⚙ の段 m で m 項の部分和・部分積にできるもの。文書 19 の D28）を展開したか。印は消す
pub fn take_series_stage() -> bool {
    SERIES_STAGE.with(|n| n.replace(false))
}

/// $\lim_{n\to\infty}\sup_{x\in[a,b]}\lvert l-r\rvert$ の、式の計算で決まる値（一様収束 $l\rightrightarrows r$ の判定）。決まらなければ None
pub(crate) fn uniform_gap(l: &Expr, r: &Expr, x: &str, [a, b]: [f64; 2], params: &Params) -> Option<f64> {
    let gap = Expr::Call(Func::Abs, vec![Expr::Bin(BinOp::Sub, Box::new(l.clone()), Box::new(r.clone()))]);
    let sup = Expr::Binder { op: "sup".into(), var: x.into(), args: vec![Expr::Num(a), Expr::Num(b), Expr::Num(0.0)], body: Box::new(gap) };
    let defs = current();
    let found = isolated(|| Expander::new(&defs, params).uniform_limit("n", &[Expr::Num(f64::INFINITY)], &sup))?.ok()?;
    let p = crate::eval::Program::compile_with(&found, &[], params).ok()?;
    let mut out = [num_complex::Complex64::default()];
    p.eval_batch(&[], &mut out);
    (out[0].im == 0.0 && !out[0].re.is_nan()).then_some(out[0].re)
}

/// 上限の極限の計算の中での、番号と x の文字
const UNIFORM: [&str; 2] = ["#limit", "#sup"];

/// 上限の極限 $\lim_{n\to\infty}\sup_{x\in I}\lvert g\rvert$ が 0 でないと示せるなら、選んだ点 $x_n$ と、そこでの差の極限（$\infty$ なら None）。
/// 点を選ばずに差の 2 乗の平均で示したときは、点は None で、平均の平方根
pub(crate) fn uniform_miss(limit: &Expr, params: &Params) -> Option<(Option<String>, Option<crate::exact::term::Term>)> {
    use crate::exact::uniform_gap::{fate, Fate};
    let Expr::Binder { op, var, args, body } = limit else { return None };
    if !matches!(op.as_str(), "lim" | "seqlim") {
        return None;
    }
    let defs = current();
    let (found, _) = crate::exact::with_work_limit(crate::exact::DEFAULT_WORK, || {
        let (g, span) = isolated(|| Expander::new(&defs, params).uniform_parts(var, args, body))?;
        fate(&g, UNIFORM[1], UNIFORM[0], &span)
    });
    let (at, limit) = match found? {
        Fate::Away { at, limit } => (at, limit),
        Fate::Spread { mean } => return Some((None, Some(crate::exact::commands::expand(&crate::exact::term::pow(mean, crate::exact::term::Term::rat(1, 2)))))),
        Fate::Zero => return None,
    };
    let named = crate::exact::diff::subst(&at, UNIFORM[0], &crate::exact::term::Term::Sym(var.clone()));
    let at = crate::exact::plain::text(&named)?;
    Some((Some(at), if let crate::exact::limit::Lim::Value(v) = limit { Some(v) } else { None }))
}

/// 差 $l-r$ の上限が 0 に近づかないと示せるなら、その理由
pub(crate) fn uniform_away(l: &Expr, r: &Expr, x: &str, [a, b]: [f64; 2], params: &Params) -> Option<String> {
    let gap = Expr::Call(Func::Abs, vec![Expr::Bin(BinOp::Sub, Box::new(l.clone()), Box::new(r.clone()))]);
    let sup = Expr::Binder { op: "sup".into(), var: x.into(), args: vec![Expr::Num(a), Expr::Num(b), Expr::Num(0.0)], body: Box::new(gap) };
    let limit = Expr::Binder { op: "lim".into(), var: "n".into(), args: vec![Expr::Num(f64::INFINITY)], body: Box::new(sup) };
    uniform_miss(&limit, params).map(|m| away_text(x, "n", &m))
}

/// 「x = 1/n での差は 1 に近づくので、上限は 0 に近づきません」
pub(crate) fn away_text(x: &str, n: &str, (at, limit): &(Option<String>, Option<crate::exact::term::Term>)) -> String {
    let Some(at) = at else {
        let root = limit.as_ref().map(crate::limits_state::number).unwrap_or_default();
        return format!("角の速さの違う波の和なので、{x} の全体での差の 2 乗の平均の平方根は {n} → ∞ で {root} に近づき、差の絶対値の上限は 0 に近づきません");
    };
    let to = limit.as_ref().map_or_else(|| "限りなく大きくなるので".to_string(), |v| format!("{} に近づくので", crate::limits_state::number(v)));
    format!("{x} = {at} での差は、{n} → ∞ で {to}、差の絶対値の上限は 0 に近づきません")
}

/// 式の説明の注記と近似・数値の印（[`notes`]・[`approximate`]・[`numeric_used`]）を取っておき、空にする。
/// 戻すのは [`end_watch`]（文書 13 の RL5: 関係の判定が、原子の式ごとに近似を使ったかを見る。行の説明は変えない）
pub(crate) fn begin_watch() -> (Vec<String>, bool, bool) {
    let saved = (notes(), approximate(), numeric_used());
    NOTES.with(|n| n.borrow_mut().clear());
    APPROX.with(|a| *a.borrow_mut() = false);
    NUMERIC.with(|n| n.set(false));
    saved
}

/// [`begin_watch`] の後に、注記か近似・数値の印が付いたかを返し、取っておいたものに戻す
pub(crate) fn end_watch(saved: (Vec<String>, bool, bool)) -> bool {
    let touched = !notes().is_empty() || approximate() || numeric_used();
    NOTES.with(|n| *n.borrow_mut() = saved.0);
    APPROX.with(|a| *a.borrow_mut() = saved.1);
    NUMERIC.with(|n| n.set(saved.2));
    touched
}

/// 点での方向微分の確かめの結果（[`install`] の後。文書 2 の W1）
pub fn directional_report() -> Option<crate::directional::DirReport> {
    DIRECTIONAL.with(|d| d.borrow().clone())
}

/// 複素積分の図の記録（[`install`] の後。文書 6 の Z4。行の中で最初の、値の出た複素積分）
pub fn contour_report() -> Option<crate::contour::Report> {
    CONTOUR.with(|c| c.borrow().clone())
}

/// 経路の図の記録を捨てる。成分ごとに積分した行列では、1 つの成分だけの留数の和になるため
pub(crate) fn forget_contour() {
    CONTOUR.take();
}

/// 展開の途中で値を使ったパラメータ（[`install`] の後。Σ の範囲など、展開した式に残らないもの）
pub fn used_params() -> Vec<String> {
    USED_PARAMS.with(|u| u.borrow().clone())
}

/// 直前にコンパイルした行が定義の行なら、その名前
pub fn def_line() -> Option<String> {
    DEF_LINE.with(|d| d.borrow().as_ref().map(|d| d.0.clone()))
}

/// 直前にコンパイルした定義の行の説明（「f の定義（y = f(x)）」）。定義の行でなければ None
pub fn def_line_label() -> Option<String> {
    DEF_LINE.with(|d| {
        d.borrow().as_ref().map(|(name, drawn)| {
            // ベクトルの名前 vec_F は「ベクトル F」と出す（矢印を重ねる文字や太字の数学用文字は、スマホの字体によって □ になる）
            // 時間尺度 𝕋 の行（文書 41 の CG4）
            let scale = name == "vec_T" && crate::discrete::scale::is_row_text();
            let name = if scale { "𝕋".to_string() } else { name.strip_prefix("vec_").map_or_else(|| name.clone(), |v| format!("ベクトル {}", if v.len() > 1 { screen_name(v) } else { v.to_string() })) };
            // 分割の名前 Delta・Delta1 は Δ・Δ1（文書 28）
            let name = name.strip_prefix("Delta").map_or_else(|| name.clone(), |d| format!("Δ{d}"));
            // 同じ文字の 2 つ目の族 `F()`・`F_()`（views/families.rs）は F
            let name = name.trim_end_matches("()").trim_end_matches('_').to_string();
            // zeta の定義 → ζ の定義、sigma_x・psi1 → σ_x・ψ₁（hat_x・vec_e のような飾りの名前はそのまま）
            // 自分で決めた字（番号つきの射影 π_1 も）は、式の側（equation.rs）と同じ字に
            let name = crate::own_letters::face(&name).unwrap_or_else(|| greek_face(&name));
            // 筆記体の cal_C は C、C_infty は C_∞
            let written = ["cal_", "scr_", "frak_"].iter().any(|p| name.starts_with(p)) || name.ends_with("_infty");
            let name = if written || crate::textbook::column_letters::shown(&name).is_some() { pretty_name(&name) } else { name };
            match drawn {
                Some(l) => format!("{name} の定義（{}）", crate::generic::atoms::text(l.clone())),
                None => format!("{name} の定義"),
            }
        })
    })
}

/// ギリシャ文字の名前（添字つきも）を、文字そのもので
fn greek_face(name: &str) -> String {
    use crate::views::choice::greek;
    if let Some((head, sub)) = name.split_once('_') {
        let face = greek(head);
        return if face != head || head.len() == 1 { format!("{face}_{}", greek(sub)) } else { name.into() };
    }
    // 英字の a1 はそのまま
    let head = name.trim_end_matches(|c: char| c.is_ascii_digit());
    if greek(head) == head { name.into() } else { greek(name) }
}

/// コンパイルした行が定義の行だったことを記録する（`equation.rs`）。`drawn` は描いたものの説明
pub fn mark_def_line(name: &str, drawn: Option<String>) {
    // 隠れた名前（`e(p,q)`・`x(t)` の行。`generic::edges`）は、利用者の書いた名前に
    // 族の 1 つ γ_a(t)（`generic::members`）は、ギリシャ文字も文字で
    let name = if crate::generic::members::is(name) { screen_name(crate::generic::shown(name)) } else { crate::generic::shown(name).to_string() };
    DEF_LINE.with(|d| *d.borrow_mut() = Some((crate::relation::sign_text(&name), drawn)));
}

/// パラメータを「使った」に数える（展開した式に残らない初項など）
fn note_param(name: &str) {
    USED_PARAMS.with(|u| {
        let mut u = u.borrow_mut();
        if !u.iter().any(|n| n == name) {
            u.push(name.to_string());
        }
    });
}

/// 「使った」の記録から、パラメータの表に無い名前（試しに数を入れた文字）を外す
pub(crate) fn keep_params(params: &Params) {
    USED_PARAMS.with(|u| u.borrow_mut().retain(|n| params.contains_key(n)));
}

/// パラメータを「使った」に数える（測地線の欄など、式の外で使ったもの。値が変わったら計算し直す）
pub fn note_params(names: &[String]) {
    for n in names {
        note_param(n);
    }
}

/// 文 `f` に出てくる名前と、そこから定義をたどって行き着くスライダーを、全部「使った」に数える（文の答えのように、式を残さずに調べた行）
pub(crate) fn note_reached(f: &crate::parser::Formula, params: &Params) {
    note_params(&reached_by(f, params));
}

/// 文 `f` の名前から、定義をたどって行き着くスライダー（答えの「（a = 2 のとき）」に書く）
pub(crate) fn reached_by(f: &crate::parser::Formula, params: &Params) -> Vec<String> {
    follow(cycles::names_in_formula(f), params)
}

/// 式の名前から、定義をたどって行き着くスライダー
pub(crate) fn reached_in(e: &Expr, params: &Params) -> Vec<String> {
    follow(cycles::names_in_expr(e), params)
}

/// 文の中か、そこから行き着く定義の中に、`wanted` の書き方があるか（`wanted` は式の Debug の文を見る）
pub(crate) fn reaches(f: &crate::parser::Formula, wanted: &dyn Fn(&str) -> bool) -> bool {
    let defs = current();
    let mut seen: std::collections::BTreeSet<String> = Default::default();
    let mut next: Vec<String> = cycles::names_in_formula(f).into_iter().collect();
    if wanted(&format!("{f:?}")) {
        return true;
    }
    while let Some(n) = next.pop() {
        if !seen.insert(n.clone()) {
            continue;
        }
        if let Some(d) = defs.map.get(&n) {
            if wanted(&format!("{d:?}")) {
                return true;
            }
            next.extend(cycles::names_in(d));
        }
    }
    false
}

fn follow(names: std::collections::BTreeSet<String>, params: &Params) -> Vec<String> {
    let defs = current();
    let mut out = Vec::new();
    let mut seen: std::collections::BTreeSet<String> = Default::default();
    let mut next: Vec<String> = names.into_iter().collect();
    while let Some(n) = next.pop() {
        if !seen.insert(n.clone()) {
            continue;
        }
        if params.contains_key(&n) {
            out.push(n);
            continue;
        }
        next.extend(defs.map.get(&n).map(cycles::names_in).into_iter().flatten());
        next.extend(defs.lists.get(&n).map(cycles::names_in_set).into_iter().flatten());
        next.extend(defs.seqs.get(&n).iter().flat_map(|s| &s.rules).flat_map(|r| cycles::names_in_term(&r.index.var, &r.body)));
    }
    out.sort();
    out
}

/// 試しに値を入れただけの文字（$\lim_{n\to\infty}$ の n など）を、「使った」に数えない
pub(crate) fn without_param<T>(name: &str, f: impl FnOnce() -> T) -> T {
    let had = USED_PARAMS.with(|u| u.borrow().iter().any(|n| n == name));
    let out = f();
    if !had {
        USED_PARAMS.with(|u| u.borrow_mut().retain(|n| n != name));
    }
    out
}

/// 使った定義とスライダーの記録を、そのまま（[`set_used`] で戻すため。[`used`] は画面に見せる名前に直したもの）
pub(crate) fn used_record() -> (Vec<String>, Vec<String>) {
    (USED.with(|u| u.borrow().clone()), USED_PARAMS.with(|u| u.borrow().clone()))
}

/// 使った定義とスライダーの記録を、覚えてあった答えのものに替える（`complex_rows/known_terms.rs`）
pub(crate) fn set_used(names: Vec<String>, sliders: Vec<String>) {
    USED.set(names);
    USED_PARAMS.set(sliders);
}

/// 定義を「使った」に数える（定義が変わったら、使う行を計算し直すため）
pub(crate) fn note_used(name: &str) {
    USED.with(|u| {
        let mut u = u.borrow_mut();
        if !u.iter().any(|n| n == name) {
            u.push(name.to_string());
        }
    });
}

// ---------------------------------------------------------------------------
// 展開
// ---------------------------------------------------------------------------

/// 展開の途中の値の形
#[derive(Debug, Clone)]
pub(crate) enum Val {
    /// ふつうの式（スカラー。組・リストもここ）
    S(Expr),
    /// 関数。仮引数は `#0`, `#1`, …（利用者が書けない名前なので、本体の中の外の名前とぶつからない）
    Fn { arity: usize, body: Expr },
}

/// ∇ の相手の関数が無い誤りの頭（[`Expander::bin_flat`] が、成分の数の誤りより先に出す）
const NO_FUNCTION: &str = "∇ の相手の関数";

/// ∇·・∇×・∇²（と、ベクトルの式への ∇ の誤り）。`coords` は微分する座標 3 つの、式の中での名前
fn vector_derivative(op: &str, v: &Expr, coords: &[String]) -> Result<Expr, String> {
    use crate::diff::{add, diff, sub};
    let name = match op {
        "grad" => "∇（勾配）",
        "div" => "∇·（発散）",
        "rot" | "curl" => "∇×（回転）",
        _ => "∇²（ラプラシアン）",
    };
    let d = |e: &Expr, c: &str| diff(e, c);
    Ok(match (op, v) {
        ("grad", Expr::Tuple(_)) => return Err(format!("{name} はスカラーの式に使ってください")),
        // ベクトル場の Δ は、成分ごと（直交座標。rot rot F = grad div F − ΔF の Δ）
        ("lap", Expr::Tuple(items)) if items.len() <= 3 => Expr::Tuple(items.iter().map(|f| vector_derivative(op, f, coords)).collect::<Result<_, _>>()?),
        ("lap", _) => {
            let mut s = Expr::Num(0.0);
            for c in coords {
                s = add(s, d(&d(v, c)?, c)?);
            }
            s
        }
        ("div", Expr::Tuple(items)) if items.len() <= 3 => {
            let mut s = Expr::Num(0.0);
            for (f, c) in items.iter().zip(coords) {
                s = add(s, d(f, c)?);
            }
            s
        }
        ("rot" | "curl", Expr::Tuple(items)) if items.len() == 2 => sub(d(&items[1], &coords[0])?, d(&items[0], &coords[1])?),
        ("rot" | "curl", Expr::Tuple(items)) if items.len() == 3 => {
            let (p, q, r) = (&items[0], &items[1], &items[2]);
            Expr::Tuple(vec![sub(d(r, &coords[1])?, d(q, &coords[2])?), sub(d(p, &coords[2])?, d(r, &coords[0])?), sub(d(q, &coords[0])?, d(p, &coords[1])?)])
        }
        _ => return Err(format!("{name} は 2 成分か 3 成分のベクトル場 (P, Q, R) に使ってください")),
    })
}

/// 式の中に、数だけでできた 0 の分母があるか（場合分け・Σ など、使わないかもしれない所の中は見ない）
fn divides_by_zero(e: &Expr) -> bool {
    fn number(e: &Expr) -> Option<f64> {
        Some(match e {
            Expr::Num(v) => *v,
            Expr::Neg(a) => -number(a)?,
            Expr::Bin(op, a, b) => {
                let (a, b) = (number(a)?, number(b)?);
                match op {
                    BinOp::Add => a + b,
                    BinOp::Sub => a - b,
                    BinOp::Mul => a * b,
                    BinOp::Div => a / b,
                    BinOp::Pow => a.powf(b),
                }
            }
            _ => return None,
        })
    }
    match e {
        Expr::Bin(BinOp::Div, a, b) => number(b) == Some(0.0) || divides_by_zero(a) || divides_by_zero(b),
        Expr::Bin(_, a, b) => divides_by_zero(a) || divides_by_zero(b),
        Expr::Neg(a) => divides_by_zero(a),
        Expr::Call(f, args) if *f != Func::Piece => args.iter().any(divides_by_zero),
        _ => false,
    }
}

/// 添字の値の並びの文（`0`・`0, 3`。多ければ初めの 3 つと個数）
fn index_list(ks: &[i64]) -> String {
    let shown: Vec<String> = ks.iter().take(3).map(i64::to_string).collect();
    if ks.len() > 3 { format!("{} など {} 個", shown.join(", "), ks.len()) } else { shown.join(", ") }
}

/// ∇・∇·・∇×・Δ の演算子か
fn is_vector_operator(e: &Expr) -> bool {
    matches!(e, Expr::Op { op, args } if args.len() == 1 && matches!(op.as_str(), "grad" | "div" | "rot" | "curl" | "lap"))
}

/// 積 `whole` が、名前だけで書いた場 × 点ごとの値を持つ場の式（座標を使う・∇ や Δ の値。値は `arg`）か。
/// 関数の値になる式の後ろの組 $\operatorname{mle}(f)(x,y)$・$(f\circ g)(x,y)$ は、引数の当てはめ
fn field_value(whole: &Expr, arg: &Expr) -> bool {
    fn by_name(e: &Expr) -> bool {
        match e {
            Expr::Var(_) | Expr::Num(_) => true,
            Expr::Neg(a) => by_name(a),
            Expr::Bin(_, a, b) => by_name(a) && by_name(b),
            _ => false,
        }
    }
    let Expr::Bin(BinOp::Mul, l, r) = whole else { return false };
    by_name(l) && (is_vector_operator(r) || !matches!(arg, Expr::Tuple(_)) && ["x", "y", "z"].iter().any(|v| arg.uses_var(v)))
}

/// 積 `whole` の左が、座標の場の名前 1 つか（$f\cdot3z$。引数の数が合わない当てはめの誤りだった所を、点ごとの積に）
fn by_field_name(whole: &Expr) -> bool {
    matches!(whole, Expr::Bin(BinOp::Mul, l, _) if matches!(&**l, Expr::Var(f) if crate::parser::coordinates_of(f).is_some()))
}

/// 式の中に、番号の付いた名前 `a_(k)`・`F_(k)(x)` があるか
fn has_index(e: &Expr) -> bool {
    has(e, &|e| matches!(e, Expr::Index { .. }) || matches!(e, Expr::Op { op, .. } if op == crate::parser::INDEXED))
}

pub(crate) fn has(e: &Expr, wanted: &dyn Fn(&Expr) -> bool) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        found.set(found.get() || wanted(x));
        None
    });
    found.get()
}

/// ∇ の相手が $f\times F$ か $f\cdot F$ のとき、$f$・$F$ と、∇ を $f$ だけに掛けた式 $(\nabla f)\times F$・$(\nabla f)\cdot F$
/// （$F$ がベクトルのときだけ、呼ぶ側がこちらに読み替える）
pub(crate) fn gradient_factor(arg: &Expr) -> Option<(&Expr, &Expr, Expr)> {
    let gradient = |f: &Expr| Expr::Op { op: "grad".into(), args: vec![f.clone()] };
    match arg {
        Expr::Op { op, args } if op == "cross" && args.len() == 2 => Some((&args[0], &args[1], Expr::Op { op: "cross".into(), args: vec![gradient(&args[0]), args[1].clone()] })),
        Expr::Bin(BinOp::Mul, f, field) => Some((f, field, Expr::Bin(BinOp::Mul, Box::new(gradient(f)), field.clone()))),
        _ => None,
    }
}

/// 式のどこかに ∇・∇·・∇×・Δ があるか
pub(crate) fn has_vector_operator(e: &Expr) -> bool {
    has(e, &is_vector_operator)
}

/// 式のどこかに外積 $F\times G$ があるか（× の片側でも、値がベクトルの関数の名前だけ）
pub(crate) fn has_field_cross(e: &Expr) -> bool {
    let defs = current();
    let field = |x: &Expr| matches!(x, Expr::Var(v) if matches!(defs.get(v), Some(Def::Function { args, body: Expr::Tuple(_) }) if args.len() >= 2));
    has(e, &|x| matches!(x, Expr::Op { op, args } if op == "cross" && args.iter().any(field)))
}

/// ベクトル解析の行（∇・∇·・∇×・Δ のある行）では、名前だけの場 $f$・$F$（引数が座標 x, y, z の、2 変数か 3 変数の関数）を
/// $f(x,y,z)$ と読む: $\nabla(fg)=f\nabla g+g\nabla f$。関数の合成（$f\circ g$）のある式は、そのまま
pub(crate) fn fields_at_coordinates(e: &Expr) -> Expr {
    let defs = current();
    let coords = ["x", "y", "z"];
    let field = |name: &str| match defs.get(name) {
        Some(Def::Function { args, .. }) if matches!(args.len(), 2 | 3) && args.iter().zip(coords).all(|(a, c)| a == c) => Some(args.len()),
        Some(Def::Value(_)) => function_arity(name).filter(|n| matches!(n, 2 | 3)),
        _ => None,
    };
    if has(e, &|x| matches!(x, Expr::Op { op, .. } if op == "compose")) {
        return e.clone();
    }
    e.rewrite(&|x| match x {
        // 演算子の相手が名前だけなら、演算子の側が座標に当てはめる
        Expr::Op { args, .. } if is_vector_operator(x) && matches!(args[0], Expr::Var(_)) => Some(x.clone()),
        Expr::Var(v) => field(v).map(|n| Expr::Apply { name: v.clone(), primes: 0, args: coords[..n].iter().map(|c| Expr::Var((*c).into())).collect() }),
        _ => None,
    })
}

/// 仮引数の名前
pub(crate) fn arg_name(k: usize) -> String {
    format!("#{k}")
}

/// 仮引数の名前 `#k`（[`arg_name`]）か
pub(crate) fn is_argument(name: &str) -> bool {
    name.strip_prefix('#').is_some_and(|k| !k.is_empty() && k.bytes().all(|b| b.is_ascii_digit()))
}

/// 関数の本体の仮引数 `#k` に、式 `args[k]` を一度に代入する
pub(crate) fn apply_body(body: &Expr, args: &[Expr]) -> Expr {
    body.substitute(&|v: &str| v.strip_prefix('#').and_then(|k| k.parse::<usize>().ok()).and_then(|k| args.get(k).cloned()))
}

/// リストを渡した関数の値: 引数を 2 か所以上で使う関数 p(a) = (a, a²) に [1, 2, 3] を渡したら、要素ごとに計算した
/// [p(1), p(2), p(3)]。そのまま代入すると、2 か所のリストが別々に展開されて 9 通りになる。
/// 違う引数のリストどうしは、今までどおり組み合わせの全部。引数を 1 か所でしか使わなければ None（代入と同じになる）
fn apply_each(body: &Expr, args: &[Expr]) -> Option<Expr> {
    let twice = |k: usize| count_var(body, &arg_name(k)) > 1;
    if !args.iter().enumerate().any(|(k, a)| crate::equation::first_list(a).is_some() && twice(k)) {
        return None;
    }
    // 引数のリストの出どころ。1 つの名前のリストだけなら、答えのリストも同じ出どころ（(f(L), L) も番号どうし）
    let mut from = Vec::new();
    for a in args.iter().chain([body]) {
        crate::equation::map_lists(a, &mut |items, o| {
            from.push(o.clone());
            Expr::List(items.clone(), o.clone())
        });
    }
    from.dedup();
    let rows = crate::equation::expand_lists(args).ok()?;
    // 本体の中にもリストがあれば（f(x) = x² + [0, 1]）、要素の中にリストが残らないように、ここで展開する
    let mut out = Vec::new();
    for r in &rows {
        out.extend(crate::equation::expand_lists(&[apply_body(body, r)]).ok()?.into_iter().map(|mut v| v.remove(0)));
    }
    Some(Expr::List(out, if let [one] = from.as_slice() { one.clone() } else { None }))
}

/// 名前 `name` の値の中の、出どころの無いリストに、名前の印を付ける（[`crate::parser::Origin`]）。
/// ほかの名前から来たリスト（M = 2L の L）は、その名前のまま（(L, M) も番号どうし）
fn named_lists(e: Expr, name: &str) -> Expr {
    if crate::equation::first_list(&e).is_none() {
        return e;
    }
    let mut k = 0;
    crate::equation::map_lists(&e, &mut |items, from| {
        k += 1;
        Expr::List(items.clone(), from.clone().or_else(|| Some(format!("{name}#{k}").into())))
    })
}

/// 1 次式でない関数を何重にも入れ子にした、数だけの式か（分数の桁が合成のたびに 2 倍になり、厳密には計算できない）
pub(crate) fn deep_iteration(e: &Expr) -> bool {
    let (mut e, mut depth, mut digits) = (e, 0, 1.0f64);
    let defs = current();
    while let Expr::Apply { name, args, .. } = e {
        let [inner] = args.as_slice() else { return false };
        if let Some(Def::Function { args: formal, body }) = defs.get(name) {
            digits *= formal.iter().map(|a| count_var(body, a)).max().unwrap_or(1).max(1) as f64;
        }
        depth += 1;
        e = inner;
    }
    depth > 8 && digits > 1e4
}

/// 関数 `name` を n 回合成した式が、節の数の上限に入るか。引数が数だけなら、値を 1 つずつ計算するので大きくならない
pub(crate) fn iteration_fits(name: &str, n: usize, args: &[Expr]) -> bool {
    let mut vars = Vec::new();
    args.iter().for_each(|a| a.collect_vars(&mut vars));
    if vars.is_empty() {
        return true;
    }
    let defs = current();
    let Some(Def::Function { args: formal, body }) = defs.get(name) else { return n <= 20 };
    let uses = formal.iter().map(|a| count_var(body, a)).max().unwrap_or(1).max(1) as f64;
    // Σ uses^k ≤ n·usesⁿ
    (body.node_count() as f64) * (n as f64) * uses.powi(n as i32 - 1) <= MAX_NODES as f64
}

/// 式の中に変数 `name` が出てくる回数
fn count_var(e: &Expr, name: &str) -> usize {
    let seen = std::cell::Cell::new(0);
    e.substitute(&|v: &str| {
        seen.set(seen.get() + usize::from(v == name));
        None
    });
    seen.get()
}

type TermKey = (String, i64);

enum TermEvaluation {
    Running,
    Needs(TermKey),
}

pub(crate) struct Expander<'a> {
    pub(crate) defs: &'a Defs,
    pub(crate) params: &'a Params,
    /// 積分の入れ子の深さ（2 重まで）
    int_depth: usize,
    /// 展開中の定義の名前（自分自身を使う定義を見つける）
    stack: Vec<String>,
    /// 漸化式の項（名前, 添字 → 値の式）。同じ展開の中で使い回す
    memo: HashMap<TermKey, Expr>,
    /// 初項を少し変えた計算（[`Self::keeps_digits`]）: (数列の名前, 変えた値（変える初項が無ければ None）, 項の覚え)
    nudged: Option<(String, Option<Params>, HashMap<TermKey, Expr>)>,
    /// 記号のまま残った項の、記号の項の連なりの深さ（数になった項は 0。[`MAX_SYMBOLIC_TERM_DEPTH`]）
    term_depth: HashMap<TermKey, usize>,
    /// 今の項の式を展開する間に使った項の深さの最大
    term_hit_depth: usize,
    /// 項の展開中に、先に求める必要がある項を記録する。
    term_evaluation: Option<TermEvaluation>,
    /// 極限の中身を先に式へ展開できるか調べている間だけ true。
    probing_limit: bool,
    limit_sample_depth: usize,
    limit_samples_left: usize,
    /// 複素積分の経路の片を積分している間だけ（文書 6 の Z2。[`Expander::contour_integral`] が立て、
    /// [`Expander::closed_integral_value`] の値が複素数の道が読む）
    contour_piece: Option<PieceInfo>,
    /// 今展開している中身の、外側の複素積分の文字（`#w`・z。値は複素数で、点ごとに積む節の座標にはならない）
    path_letters: Vec<String>,
    /// 座標を含む積分を、動く跳びで分けた小区間を積分している間だけ true（小区間をもう一度分けない。文書 22 の RC7）
    jump_split: bool,
    /// ∞ までの Σ を打ち切った式にせず、残りの文字に数が入ってから ∞ まで足す節にする（[`wide_sums`]）
    whole_tails: bool,
    /// 相手が 2 成分のベクトルの間だけ true: 2 変数の $\nabla f$ を 2 成分にする（[`Expander::bin_flat`]。文書 25 の FV4）
    flat_gradient: bool,
    /// 点ごとに範囲の変わる Σ・Π の添字（中の Σ・Π の端に使える。[`ends`]）
    moving: Vec<String>,
    /// 番号と範囲を付けた族の値（[`crate::views::index_rows`]）
    pub(crate) families: crate::views::index_rows::Memo,
}

/// 積分している経路の片（文書 6 の Z2）
#[derive(Clone)]
struct PieceInfo {
    /// 区間を分ける点（経路の近くの特異点に一番近い t）。特異点を探せなかった（式を複素平面で計算できない）なら None
    cuts: Option<Vec<f64>>,
    /// γ(t)（文言に出す z の値）
    gamma: Expr,
    /// 経路のすぐ近く（長さの 1/100 以内）の特異点の説明（「z ≈ 0.999（1 位の極、距離 0.001）」）。値を確かめられないときの文言に使う
    near: Option<String>,
}

/// 式を展開して、今までの節だけの式にする。新しい節を使っていない式は、そのまま返す
pub fn expand(e: &Expr, params: &Params) -> Result<Expr, String> {
    // i を書いた式（⚙「複素数として評価」の +0i を含む）は、展開の中で数にする積分などの中身も複素数の式として計算する
    // （中身の √t だけをコンパイルすると i が無く、実数の式の約束で t < 0 が値なしになる。文書 22 の D11）
    if crate::parser::uses_i(e) {
        return crate::eval::with_real_strict(false, || expand_any(e, params));
    }
    let out = expand_any(e, params)?;
    let slider = |v: &str| {
        let c = params.get(v).filter(|c| c.im == 0.0)?;
        note_param(v);
        Some(c.re)
    };
    Ok(crate::modular::settled(&out, &slider)?.unwrap_or(out))
}

fn expand_any(e: &Expr, params: &Params) -> Result<Expr, String> {
    // x(r, θ) = … と決めた座標の ∂x/∂r（文書 35 の DT2）
    let of_coordinates = crate::views::coordinate_functions::opened(e);
    let e = of_coordinates.as_ref().unwrap_or(e);
    // ブロック行列の中の I・O の大きさを、掛ける相手・等式の向こう側から（文書 37 の LN9）
    let sized = units::sized_inside(e, params);
    let e = sized.as_ref().unwrap_or(e);
    let terms = current().capital_terms(e, params);
    let folded = fold_gamma_ratios(terms.as_ref().unwrap_or(e), params);
    let e = &folded;
    if !e.has_notation() && !mentions_defs(e) && !nested_tuple(e, true) && !e.uses_var("∗") {
        return Ok(crate::views::tensor_uses::weights::steadied(e, params).unwrap_or_else(|| e.clone()));
    }
    let defs = current();
    // 積分・Σ の中に書いたリストは、写しどうしをそろえて動かす（expand/list_copies.rs）
    let numbered = list_copies::numbered(e);
    let e = numbered.as_ref().unwrap_or(e);
    let mut x = Expander::new(&defs, params);
    let out = match x.val(e)? {
        Val::S(s) => s,
        Val::Fn { arity, body } => x.at_coordinates(e, arity, &body).ok_or_else(|| fn_as_value_error(e))?,
    };
    let out = if numbered.is_some() { list_copies::settled(out) } else { out };
    if out.node_count() > MAX_NODES {
        return Err("式が大きくなりすぎます（関数の入れ子・Σ の項の数を減らしてください）".into());
    }
    // 定義を重ねた式も、木をたどる関数のスタックに入る深さまで（depth.rs）
    if out.depth() > crate::depth::DEEPEST_OPENED {
        return Err("式の入れ子が深すぎます（関数の入れ子・つないだ項の数を減らしてください）".into());
    }
    if !has(&out, &tails::is_tail) {
        return Ok(out);
    }
    let out = tails::closed(&out, &defs, params);
    if has(&out, &tails::is_tail) {
        add_note(tails::NOTE);
    }
    Ok(out)
}

/// 極限の計算の結果（[`Expander::limit_form`]）
enum LimitForm {
    /// 定数の極限: グラフ（極限だけの行のとき）と判定
    Report(Option<crate::limit::Graph>, crate::limit::Report),
    /// 座標を使う極限（文書 2 の X7）: 点ごとの極限の節と、使う座標などの名前
    Pointwise(Expr, Vec<String>),
    /// 中身がベクトル（文書 2 の X6）: 成分ごとの極限
    Vector(Box<crate::vectorlimit::VectorLimit>),
}

/// 極限だけの行の結果（[`limit_line`]）
pub(crate) enum LimitLine {
    /// 極限のパネル（グラフと判定）
    Panel(crate::limit::Graph, crate::limit::Report),
    /// 座標を使う極限（文書 2 の X7）: 座標の関数として描く。使う座標などの名前
    Pointwise(Vec<String>),
    /// 中身がベクトル（文書 2 の X6）
    Vector(Box<crate::vectorlimit::VectorLimit>),
}

pub(crate) fn limit_line(op: &str, var: &str, args: &[Expr], body: &Expr, params: &Params) -> Result<LimitLine, String> {
    let _quiet = ends::Quiet::start();
    // 行列のべきの極限 lim Aⁿ は、値の行列（ふつうの式の道で描く。文書 33 の TI10）
    if Expander::new(&current(), params).matrix_tail(false, var, args.first(), body)?.is_some() {
        return Ok(LimitLine::Pointwise(Vec::new()));
    }
    // 値が行列の極限（行列の写像の微分の定義。文書 41 の CG2）も
    if Expander::new(&current(), params).matrix_limit(op, var, args, body)?.is_some() {
        return Ok(LimitLine::Pointwise(Vec::new()));
    }
    // 上限の極限の値が式で求まれば、値の行
    if let Some(Ok(_)) = Expander::new(&current(), params).uniform_limit(var, args, body) {
        return Ok(LimitLine::Pointwise(Vec::new()));
    }
    // 複素数の変数の極限は、値の行（文書 44）
    if let Some(v) = Expander::new(&current(), params).complex_limit(op, var, args, body) {
        return v.map(|_| LimitLine::Pointwise(Vec::new()));
    }
    Ok(match Expander::new(&current(), params).limit_form(op, var, args, body, true)? {
        LimitForm::Report(graph, report) => LimitLine::Panel(graph.expect("極限だけの行にはグラフがある"), report),
        LimitForm::Pointwise(_, names) => LimitLine::Pointwise(names),
        LimitForm::Vector(v) => LimitLine::Vector(v),
    })
}

/// 多変数の極限の計算の結果（[`Expander::multi_limit_form`]。文書 2 の X0）
enum MultiForm {
    /// 定数の近づく先と、パラメータ・定数だけの中身: 結果と中身の式
    Report(Box<MultiPanel>),
    /// 近づく先か中身が座標を使う（点ごとの極限。文書 2 の X7 の 5）: 点ごとの極限の節と、使う座標などの名前
    Pointwise(Expr, Vec<String>),
    /// 中身がベクトル（文書 2 の X6）: 成分ごとの多変数の極限
    Vector(Box<crate::vectorlimit::VectorLimit>),
}

/// 多変数の極限だけの行の結果（[`multi_limit_line`]）
pub(crate) struct MultiPanel {
    pub report: crate::multilimit::MultiReport,
    /// 中身（変数は `locals` の順）
    pub body: crate::eval::Program,
    /// 展開した中身の式（変数は `locals`）
    pub expr: Expr,
    /// 中身の中の極限の変数の名前（書いた名前と重ならないもの）
    pub locals: Vec<String>,
}

/// 多変数の極限だけの行（`@mlim((x, y), (a, b)) 中身`）
pub(crate) enum MultiLine {
    Panel(Box<MultiPanel>),
    /// 座標を使う（点ごとの極限）: 使う座標などの名前
    Pointwise(Vec<String>),
    /// 中身がベクトル（文書 2 の X6）
    Vector(Box<crate::vectorlimit::VectorLimit>),
}

pub(crate) fn multi_limit_line(var: &str, args: &[Expr], body: &Expr, params: &Params) -> Result<MultiLine, String> {
    Ok(match Expander::new(&current(), params).multi_limit_form(var, args, body)? {
        MultiForm::Report(panel) => MultiLine::Panel(panel),
        MultiForm::Pointwise(_, names) => MultiLine::Pointwise(names),
        MultiForm::Vector(v) => MultiLine::Vector(v),
    })
}

/// → の左が式の極限だけの行の結果（[`preimage_limit_line`]。文書 2 の X5）
pub(crate) struct PreimagePanel {
    pub limit: crate::preimage::PreimageLimit,
    /// 展開した中身の式（変数は `locals`）
    pub expr: Expr,
    /// 中身の中の極限の変数の名前（書いた名前と重ならないもの）
    pub locals: Vec<String>,
}

/// → の左が式の極限だけの行（`@mlim((2x),(1)) 中身`。文書 2 の X5）
pub(crate) fn preimage_limit_line(var: &str, args: &[Expr], body: &Expr, params: &Params) -> Result<Box<PreimagePanel>, String> {
    Expander::new(&current(), params).preimage_limit_form(var, args, body)
}

/// ベクトルの極限の値の式（文書 2 の X6）: 全部の成分が有限の値に近づくならその組、そうでなければ成分を名指しした誤り
fn vector_value(v: &crate::vectorlimit::VectorLimit) -> Result<Expr, String> {
    Ok(Expr::Tuple(v.value()?.into_iter().map(Expr::Num).collect()))
}

/// 座標を使うベクトルの極限の誤り（文書 2 の X6。点ごとの極限は 1 つの数の中身だけ）
const POINTWISE_VECTOR: &str = "座標を使うベクトルの極限は、まだ書けません（成分ごとに 1 行ずつ書いてください）";

/// 座標を使う入れ子の … の誤り（文書 19 の EL3。x の関数として描くのは EL4）
const NEST_COORDINATES: &str = "座標を含む入れ子の …（x^{x^{⋯}} など）は、まだ描けません（数とパラメータだけの入れ子は値が出ます）";

/// 点ごとの極限の中身を展開できなかったときの誤り（標本ごとに調べる目印の誤りを、言葉にする）
fn pointwise_body_error(e: &str) -> String {
    if e == LIMIT_INTEGRAL_SAMPLE || e == LIMIT_INDEX_SAMPLE {
        "座標を使う極限の中身に、極限の変数を使う積分・数列の項は、まだ書けません".into()
    } else {
        e.to_string()
    }
}

/// 集合の上の Σ・Π の添字の集合（[`index_set`]。文書 19 の EL14）
pub(crate) enum IndexSet {
    /// 並べた添字の値（今の道。[`Expander::enumerate`]）
    Values(Vec<Vec<f64>>),
    /// k = from + step·j（j = 0, 1, 2, …）。条件が k ≥ a（と mod(k, q) = r）だけの集合（D23）
    Arithmetic { from: i64, step: i64 },
    /// from 以上の素数全体（D23）
    Primes { from: i64 },
    /// 下の端の無い整数の全体（$n\in\mathbb Z$）か、`to` 以下の整数（$n\in\mathbb Z,\ n\le b$）
    Below { to: Option<i64> },
}

/// 名前を付けた有限集合の上の番号 `j∈S` で、S の条件が込み入って場合に分けられないものは、要素を並べた集合に（検算 qa6）
fn listed_index(cond: crate::parser::Formula, names: &[String], params: &Params) -> crate::parser::Formula {
    use crate::parser::{Formula, SetE};
    let Formula::In(Expr::Var(v), s @ SetE::Named(n)) = &cond else { return cond };
    // ∪・∩・∖ で作った集合は、条件に直すと「または」が増えるので、いつも要素を並べてみる
    let worked = matches!(set_def(n), Some(SetE::Union(..) | SetE::Inter(..) | SetE::Diff(..) | SetE::SymDiff(..)));
    if !worked && crate::logic::clauses(&cond, names, &|n: &str| set_def(n)).is_ok() {
        return cond;
    }
    let whole = |p: &Vec<f64>| matches!(p.as_slice(), [x] if x.fract() == 0.0);
    match crate::claim::finite_points(s, params).filter(|p| p.iter().all(whole)) {
        Some(p) if p.is_empty() => Formula::In(Expr::Var(v.clone()), SetE::Empty),
        Some(p) => Formula::In(Expr::Var(v.clone()), SetE::Finite(p.into_iter().map(|x| Expr::Num(x[0])).collect())),
        None => cond,
    }
}

/// 集合の上の Σ・Π（`@sumset(n; 条件)`）の添字の名前と集合（厳密値の道から使う。p の慣習の読み方の文も残す）
pub(crate) fn index_set(sum: bool, vars: &Expr, cond: &crate::parser::Formula, params: &Params) -> Result<(Vec<String>, IndexSet), String> {
    index_set_for(sum, vars, cond, None, params)
}

/// [`index_set`]。中身 `body` が分かれば、範囲の書いていない添字の組も（[`Expander::enumerate_open`]）
pub(crate) fn index_set_for(sum: bool, vars: &Expr, cond: &crate::parser::Formula, body: Option<&Expr>, params: &Params) -> Result<(Vec<String>, IndexSet), String> {
    let defs = current();
    let mut x = Expander::new(&defs, params);
    let names = Expander::index_vars(vars)?;
    let cond = listed_index(index_condition(if sum { "Σ" } else { "Π" }, &names, cond)?, &names, params);
    let set = match x.unbounded_set(&names, &cond)? {
        IndexSet::Values(_) => IndexSet::Values(match body {
            Some(body) => x.enumerate_open(&names, &cond, body, sum)?,
            None => x.enumerate(&names, &cond)?,
        }),
        s => s,
    };
    Ok((names, set))
}

/// 原子 `a op b` が `isprime(v) = 1`（`1 = isprime(v)`）か
fn prime_literal(a: &Expr, op: crate::logic::Op, b: &Expr, v: &str) -> bool {
    let call = |e: &Expr| matches!(e, Expr::Call(Func::IsPrime, args) if matches!(args.as_slice(), [Expr::Var(n)] if n == v));
    let one = |e: &Expr| matches!(e, Expr::Num(x) if *x == 1.0);
    op == crate::logic::Op::Eq && ((call(a) && one(b)) || (call(b) && one(a)))
}

/// `d ∣ n` の読み（`parser` が mod(n, d) = 0 と 1 ≤ d をこの順に並べる）の 2 つか。この 1 ≤ d は書いた下の端ではない
fn divides_range(f: &crate::parser::Formula, g: &crate::parser::Formula, v: &str) -> bool {
    use crate::parser::Formula;
    let is_v = |e: &Expr| matches!(e, Expr::Var(d) if d == v);
    matches!((f, g), (Formula::Chain(m), Formula::Chain(c)) if m.rels == [Rel::Eq] && c.rels == [Rel::Le]
        && matches!((&m.exprs[0], &c.exprs[0]), (Expr::Call(Func::Mod, args), Expr::Num(one)) if args.last().is_some_and(is_v) && *one == 1.0)
        && is_v(&c.exprs[1]))
}

/// 添字 v の条件に、下の端・値・集合の所属・素数の条件のどれかが書いてあるか（p の慣習を使わない。D22）。
/// 「かつ」の並びの関係の連鎖と ≠ だけを見て、ほかの形（「または」・∈・否定）は書いてあるとみなす
fn written_domain(f: &crate::parser::Formula, v: &str) -> bool {
    use crate::parser::Formula;
    let is_v = |e: &Expr| matches!(e, Expr::Var(n) if n == v);
    match f {
        Formula::True | Formula::Ne(..) => false,
        Formula::And(list) => list.iter().enumerate().any(|(i, g)| !(i > 0 && divides_range(&list[i - 1], g, v)) && written_domain(g, v)),
        Formula::Chain(c) => {
            c.exprs.iter().any(|e| prime_literal(e, crate::logic::Op::Eq, &Expr::Num(1.0), v))
                || c.rels.iter().enumerate().any(|(i, r)| {
                    let (a, b) = (&c.exprs[i], &c.exprs[i + 1]);
                    match r {
                        Rel::Lt | Rel::Le => is_v(b) && !a.uses_var(v),
                        Rel::Gt | Rel::Ge => is_v(a) && !b.uses_var(v),
                        Rel::Eq => is_v(a) || is_v(b),
                    }
                })
        }
        _ => true,
    }
}

/// $\sum_{i=1}^{n}y_i\prod_{j\ne i}\frac{x-x_j}{x_i-x_j}$ の、範囲の書かれていない添字 $j\ne i$ は、外の添字 `var` と同じ範囲を動く
/// （教科書の書き方。文書 33 の TI10）。`range` は外の添字の条件。その形が中に無ければ None
pub(crate) fn same_range(var: &str, range: &crate::parser::Formula, body: &Expr) -> Option<Expr> {
    use crate::parser::Formula;
    let hit = std::cell::Cell::new(false);
    let out = body.rewrite(&|e| {
        let Expr::Op { op, args } = e else { return None };
        let ("sumset" | "prodset", [Expr::Var(j), Expr::Cond(cond), inner]) = (op.as_str(), args.as_slice()) else { return None };
        let other = match &**cond {
            Formula::Ne(Expr::Var(a), Expr::Var(b)) if a == j => b,
            Formula::Ne(Expr::Var(a), Expr::Var(b)) if b == j => a,
            _ => return None,
        };
        if other != var {
            return None;
        }
        hit.set(true);
        add_note(&format!("{j} ≠ {var} の {j} は、{var} と同じ範囲を動くと読んだ"));
        let own = crate::logic::substitute(range, &|n: &str| (n == var).then(|| Expr::Var(j.clone())));
        let cond = Formula::And(vec![own, (**cond).clone()]);
        Some(Expr::Op { op: op.clone(), args: vec![Expr::Var(j.clone()), Expr::Cond(Box::new(cond)), inner.clone()] })
    });
    hit.get().then_some(out)
}

/// 添字 v の条件に、上の端 $v\le x$・$v<x$（$x$ は v を使わない式）が「かつ」で書いてあるか
fn upper_end(f: &crate::parser::Formula, v: &str) -> bool {
    use crate::parser::Formula;
    let is_v = |e: &Expr| matches!(e, Expr::Var(n) if n == v);
    match f {
        Formula::And(list) => list.iter().any(|g| upper_end(g, v)),
        Formula::Chain(c) => c.rels.iter().enumerate().any(|(i, r)| match r {
            Rel::Lt | Rel::Le => is_v(&c.exprs[i]) && !c.exprs[i + 1].uses_var(v),
            Rel::Gt | Rel::Ge => is_v(&c.exprs[i + 1]) && !c.exprs[i].uses_var(v),
            Rel::Eq => false,
        }),
        _ => false,
    }
}

/// 添字の条件の読み（文書 19 の EL14・D22）: 添字が 1 つで文字が p、条件に下の端・集合の所属・素数の条件が書かれていなければ、
/// p は素数と読む（`\prod_p`・`\prod_{p\le x}`・`\prod_{p\mid n}` の慣習）。条件に isprime(p) = 1 を足し、読み方の文を残す。
/// 下の端のある `\sum_{1\le p\le10}`・ほかの文字の `\sum_{d\mid12}` は今のまま。条件の無い添字（`\sum_k` の `⊤`）で p でなければ誤り
fn index_condition(sym: &str, names: &[String], cond: &crate::parser::Formula) -> Result<crate::parser::Formula, String> {
    use crate::parser::{Chain, Formula};
    let convention = matches!(names, [v] if v == "p") && !written_domain(cond, "p");
    if !convention {
        if matches!(cond, Formula::True) {
            return Err(format!("{sym} の下に、n ∈ S や 1 ≤ n ≤ 10 のように添字を書いてください"));
        }
        // 上の端だけの $\sum_{n\le x}$ の n は、1 からの整数（文書 36 の RG3）
        if let ([v], "Σ" | "Π") = (names, sym) {
            if upper_end(cond, v) && !written_domain(cond, v) {
                let tex = crate::ellipsis::tex_of(&Expr::Var(v.clone()));
                crate::ellipsis::record(crate::ellipsis::Reading {
                    shape: crate::ellipsis::Shape::Convention,
                    latex: format!(r"{tex}\ \text{{は 1 以上の整数と読みました}}"),
                    rewritten: String::new(),
                });
                let from_one = Formula::Chain(Chain { exprs: vec![Expr::Num(1.0), Expr::Var(v.clone())], rels: vec![Rel::Le], pos: vec![0, 0] });
                return Ok(match cond {
                    Formula::And(list) => Formula::And(list.iter().cloned().chain([from_one]).collect()),
                    c => Formula::And(vec![c.clone(), from_one]),
                });
            }
        }
        return Ok(cond.clone());
    }
    let op = match sym {
        "Σ" => r"\sum",
        "Π" => r"\prod",
        "⋃" => r"\bigcup",
        _ => r"\bigcap",
    };
    crate::ellipsis::record(crate::ellipsis::Reading {
        shape: crate::ellipsis::Shape::Convention,
        latex: format!(r"p\ \text{{は素数（}}{op}_{{p}}\text{{ の慣習）}}"),
        rewritten: String::new(),
    });
    let prime = Formula::Chain(Chain { exprs: vec![Expr::Call(Func::IsPrime, vec![Expr::Var("p".into())]), Expr::Num(1.0)], rels: vec![Rel::Eq], pos: vec![0, 0] });
    Ok(match cond {
        Formula::True => prime,
        Formula::And(list) => Formula::And(list.iter().cloned().chain([prime]).collect()),
        c => Formula::And(vec![c.clone(), prime]),
    })
}

/// k = from + step·j（j = 0, 1, 2, …）の Σ・Π の ∞（step が 1 なら k = from, from + 1, … のまま。明示の Σ・Π と同じ道で同じ値）
pub(crate) fn below_binder(sum: bool, var: &str, to: Option<i64>, body: &Expr) -> Expr {
    let args = vec![Expr::Num(f64::NEG_INFINITY), Expr::Num(to.map_or(f64::INFINITY, |b| b as f64))];
    Expr::Binder { op: if sum { "sum" } else { "prod" }.into(), var: var.to_string(), args, body: Box::new(body.clone()) }
}

pub(crate) fn arithmetic_binder(sum: bool, var: &str, from: i64, step: i64, body: &Expr) -> Expr {
    let op = if sum { "sum" } else { "prod" }.to_string();
    let (lo, body) = if step == 1 {
        (from, body.clone())
    } else {
        let k = crate::diff::add(Expr::Num(from as f64), crate::diff::mul(Expr::Num(step as f64), Expr::Var(var.to_string())));
        (0, body.substitute(&|n: &str| (n == var).then(|| k.clone())))
    };
    Expr::Binder { op, var: var.to_string(), args: vec![Expr::Num(lo as f64), Expr::Num(f64::INFINITY)], body: Box::new(body) }
}

/// 1 行に $\sum^{\infty}$・広義積分だけを書いて値が出なかった行を、部分和・$F(R)$ の極限として調べる（文書 2 の X3。
/// [`Expander::convergence_line`]）。当てはまらなければ None
pub(crate) fn convergence_line(e: &Expr, params: &Params) -> Option<Result<(crate::limit::Graph, crate::limit::Report), String>> {
    Expander::new(&current(), params).convergence_line(e)
}

/// 式の途中（一番外でない所）に組があるか（ベクトルの計算。展開の段で成分の式にする）
fn nested_tuple(e: &Expr, top: bool) -> bool {
    match e {
        Expr::Tuple(items) => !top || items.iter().any(|i| nested_tuple(i, false)),
        Expr::Num(_) | Expr::Const(_) | Expr::Var(_) => false,
        Expr::Neg(a) => nested_tuple(a, false),
        Expr::Bin(_, a, b) => nested_tuple(a, false) || nested_tuple(b, false),
        Expr::Call(_, args) | Expr::List(args, ..) => args.iter().any(|a| nested_tuple(a, false)),
        _ => false,
    }
}

/// 方向微分の座標（向きの成分の数だけ先頭から使う。文書 2 の W0・W1）
const DIRECTIONAL_XYZ: [&str; 3] = ["x", "y", "z"];

/// 偏微分の添字 `f_(x)`・`f_(yx)`・`f_(xx)`（文書 21 の RD4）: 添字が座標 x, y, z の名前だけ（積 `y x`・つないだ名前 `yx`）なら、
/// 微分する変数を書いた順に（f_{yx} は y、x の順。∂/∂x(∂f/∂y)）。8 階まで。ほかの添字（数列の項 n・数）は None
pub(crate) fn partial_subscript(index: &Expr) -> Option<Vec<&'static str>> {
    fn walk(e: &Expr, out: &mut Vec<&'static str>) -> bool {
        match e {
            Expr::Var(v) if !v.is_empty() => v.chars().all(|c| match DIRECTIONAL_XYZ.iter().find(|x| x.starts_with(c)) {
                Some(x) => {
                    out.push(x);
                    true
                }
                None => false,
            }),
            Expr::Bin(BinOp::Mul, a, b) => walk(a, out) && walk(b, out),
            _ => false,
        }
    }
    let mut out = Vec::new();
    (walk(index, &mut out) && (1..=8).contains(&out.len())).then_some(out)
}

/// 偏微分の読み方の文の式 `\frac{\partial^{2} f}{\partial x\,\partial y}`（`vars` は微分した順。分母は逆の順に書く）
fn partial_tex(f: &str, vars: &[&str]) -> String {
    let n = vars.len();
    let top = if n == 1 { r"\partial".to_string() } else { format!(r"\partial^{{{n}}}") };
    let bottom: Vec<String> = vars.iter().rev().map(|v| format!(r"\partial {v}")).collect();
    format!(r"\frac{{{top} {f}}}{{{}}}", bottom.join(r"\,"))
}

/// 式が、定義された名前を（呼び出しでなく）使っているか
pub(crate) fn mentions_defs(e: &Expr) -> bool {
    let defs = current();
    if defs.is_empty() {
        return false;
    }
    let mut vs = Vec::new();
    e.collect_vars(&mut vs);
    vs.iter().any(|v| defs.get(v).is_some() || defs.views.mentions(v) || split_subscript(v).is_some_and(|(h, _)| defs.get(h).is_some() || defs.seq(h).is_some()))
}

/**
 * 値が組（ベクトル）の関数 F⃗(x, y, z) = (…) を、名前だけで書いた所: 座標 x, y, z に当てはめたベクトル場にする
 * （`F⃗` だけの行は矢印の場、`F⃗ · (1, 0, 0)` は場の成分）。値がスカラーの関数は、今までどおり引数を書いてもらう
 */
fn field_at_xyz(arity: usize, body: &Expr) -> Option<Expr> {
    (arity <= 3 && matches!(body, Expr::Tuple(_))).then(|| apply_body(body, &["x", "y", "z"][..arity].iter().map(|c| Expr::Var((*c).into())).collect::<Vec<_>>()))
}

/// 式 `es` のどこにも（節が束縛する名前としても）出てこない内部の名前。`base` に # を足していく
fn fresh_local(es: &[&Expr], base: &str) -> String {
    let mut used = Vec::new();
    es.iter().for_each(|e| e.collect_vars(&mut used));
    let shown = format!("{es:?}");
    let mut local = base.to_string();
    while used.contains(&local) || shown.contains(&format!("{local:?}")) {
        local.push('#');
    }
    local
}

/// 複素数の値の定数の式（虚部が 0 なら実数の数。留数の値。文書 6 の Z3）
fn complex_constant(v: num_complex::Complex64) -> Expr {
    if v.im == 0.0 {
        return Expr::Num(v.re);
    }
    let im = crate::diff::mul(Expr::Num(v.im), Expr::Const(crate::parser::Constant::I));
    if v.re == 0.0 { im } else { crate::diff::add(Expr::Num(v.re), im) }
}

fn fn_as_value_error(e: &Expr) -> String {
    let mut vs = Vec::new();
    e.collect_vars(&mut vs);
    let defs = current();
    match vs.iter().find(|v| defs.get(v).is_some()) {
        Some(f) => format!("{f} は関数です。{f}(x) のように引数を書いてください"),
        None => "関数は、f(x) のように引数を書いて使ってください".into(),
    }
}

/// 極限の中身の標本を、標本ごとに展開して求める（[`Expander::limit_samples_at`]。文書 2 の X4 の [`crate::sampled::Sampler`]）。
/// 計算量の上限（入れ子の内側の極限が上限に届いたときも）は None
struct BodySampler<'e, 'a> {
    x: &'e mut Expander<'a>,
    body: &'e Expr,
    vars: Vec<&'e str>,
}

impl crate::sampled::Sampler for BodySampler<'_, '_> {
    fn sample(&mut self, cols: &[Vec<f64>]) -> Result<Option<Vec<f64>>, String> {
        match self.x.limit_samples_at(self.body, &self.vars, cols) {
            Ok(v) => Ok(Some(v)),
            Err(e) if e == crate::sampled::BUDGET => Ok(None),
            Err(e) => Err(e),
        }
    }

    fn left(&self) -> usize {
        self.x.limit_samples_left
    }

    fn set_left(&mut self, left: usize) {
        self.x.limit_samples_left = left;
    }
}

impl<'a> Expander<'a> {
    pub(crate) fn new(defs: &'a Defs, params: &'a Params) -> Self {
        Self {
            defs, params, int_depth: 0, stack: Vec::new(), memo: HashMap::new(), nudged: None, term_depth: HashMap::new(), term_hit_depth: 0, term_evaluation: None,
            probing_limit: false, limit_sample_depth: 0, limit_samples_left: crate::sampled::ONE_VARIABLE_BUDGET,
            contour_piece: None, path_letters: Vec::new(), jump_split: false, whole_tails: false, flat_gradient: false, moving: Vec::new(), families: Default::default(),
        }
    }

    fn enter(&mut self, name: &str) -> Result<(), String> {
        if self.stack.iter().any(|n| n == name) {
            return Err(format!("{name} の定義が {name} 自身を使っています"));
        }
        if self.stack.len() >= MAX_DEPTH {
            return Err("関数の呼び出しの入れ子が深すぎます".into());
        }
        self.stack.push(name.to_string());
        note_used(name);
        Ok(())
    }

    /// 名前が、どの行でも決めていない名前か（定義・スライダー・数列・波括弧の並びのどれでもない）
    fn undefined_name(&self, name: &str) -> bool {
        self.defs.get(name).is_none() && !self.params.contains_key(name) && self.defs.seq(name).is_none() && !self.defs.lists.contains_key(name)
    }

    /// 偏微分の添字・D_k f の中身の名前 `name`（値 `value`）を、座標 x, y, z の式にして `vars` の順に微分する（文書 21 の RD4）。
    /// 関数 f(x, y) = … は仮引数を座標に当てはめる（方向微分 D_u f と同じ）。値の定義はその式、スライダーは定数。決めていない名前は名前の誤り
    fn partial_of_name(&mut self, name: &str, value: Option<Val>, vars: &[&str]) -> Result<Expr, String> {
        let f = match value {
            Some(Val::Fn { arity, body }) if arity <= 3 => apply_body(&body, &DIRECTIONAL_XYZ[..arity].iter().map(|c| Expr::Var((*c).into())).collect::<Vec<_>>()),
            Some(Val::Fn { arity, .. }) => return Err(format!("{name} は引数が {arity} 個なので、添字の偏微分は使えません（∂ で書いてください）")),
            Some(Val::S(s)) => s,
            None if self.undefined_name(name) => return Err(format!("変数 '{name}' はここでは使えません")),
            None => Expr::Var(name.into()),
        };
        // f(t, x) = … の f_x は、x と名付けた引数で。引数に無い文字（f(u, v) の f_x）は、座標に当てはめた順
        let own = match self.defs.get(name) {
            Some(Def::Function { args, .. }) if vars.iter().all(|v| args.iter().any(|a| a == v)) => Some(args.clone()),
            _ => None,
        };
        let mut d = f;
        for v in vars {
            let at = own.as_ref().and_then(|a| a.iter().position(|a| a == v)).map_or(*v, |k| DIRECTIONAL_XYZ[k]);
            d = crate::diff::diff_n_marked(&d, at, 1)?;
        }
        Ok(d)
    }

    /// 引数の番号の偏微分 `@pdiff(k) f`（LaTeX の D_k f。文書 21 の RD4）: k 番目の引数で微分する。引数は座標 x, y, z に当てはめる
    /// （D_1 f = f_x）。名前 D_k（字句の `D1`）を利用者が定義していれば、書いたとおりの掛け算 D_k · f（2.2）
    fn argument_partial(&mut self, k: &Expr, body: &Expr) -> Result<Val, String> {
        let k = match k {
            Expr::Num(v) if v.fract() == 0.0 && (1.0..=3.0).contains(v) => *v as usize,
            _ => return Err("D_k f の k は 1, 2, 3 のどれかにしてください".into()),
        };
        let written = format!("D{k}");
        if !self.undefined_name(&written) {
            return self.val(&Expr::Bin(BinOp::Mul, Box::new(Expr::Var(written)), Box::new(body.clone())));
        }
        // f(y, x) = … の 1 番目の引数は、y と名付けた引数
        let own = match body {
            Expr::Var(name) => match self.defs.get(name) {
                Some(Def::Function { args, .. }) => args.get(k - 1).cloned(),
                _ => None,
            },
            _ => None,
        };
        let v = own.as_deref().unwrap_or(DIRECTIONAL_XYZ[k - 1]);
        let (d, f) = match body {
            Expr::Var(name) if crate::equation::coord_index(name).is_none() => {
                let value = self.def_value(name)?;
                (self.partial_of_name(name, value, &[v])?, name.clone())
            }
            _ => (crate::diff::diff_n_marked(&self.scalar(body)?, v, 1)?, crate::ellipsis::tex_of(body).trim().to_string()),
        };
        crate::ellipsis::record_note(format!(r"D_{{{k}}} {f}\ \text{{を {k} 番目の変数（{v}）での偏微分}}\ {}\ \text{{と読みました}}", partial_tex(&f, &[v])));
        Ok(Val::S(d))
    }

    /// 本体を仮引数の名前のまま展開できない定義（Σ の端が引数 `S(n, k) = Σ_{j=0}^{k} …`）の呼び出し `name(args)`: 引数を本体に入れてから展開する
    /// （文書 21 の RD4）。関数の定義でなければ None
    fn apply_by_substitution(&mut self, name: &str, args: &[Expr]) -> Result<Option<Val>, String> {
        let Some(Def::Function { args: params, body }) = self.defs.get(name).cloned() else { return Ok(None) };
        let mut vals = args.iter().map(|a| self.scalar(a)).collect::<Result<Vec<_>, _>>()?;
        if let [Expr::Tuple(items)] = vals.as_slice() {
            if params.len() > 1 && items.len() == params.len() {
                vals = items.clone();
            }
        }
        if vals.len() != params.len() {
            return Err(format!("{name} の引数は {} 個です（{} 個あります）", params.len(), vals.len()));
        }
        let renamed = body.substitute(&|v: &str| params.iter().position(|a| a == v).map(|k| Expr::Var(arg_name(k))));
        let depth = self.stack.len();
        self.enter(name)?;
        let out = self.val(&apply_body(&renamed, &vals));
        self.stack.truncate(depth);
        out.map(Some)
    }

    /// 定義された名前の値（関数）。定義が無ければ None
    pub(crate) fn def_value(&mut self, name: &str) -> Result<Option<Val>, String> {
        let Some(def) = self.defs.get(name).cloned() else { return Ok(None) };
        let depth = self.stack.len();
        self.enter(name)?;
        // 誤りのときも、開いた名前を戻す（同じ展開器で別の点を試すと、「自身を使っています」になった）
        let v = self.opened(name, def);
        self.stack.truncate(depth);
        v.map(Some)
    }

    /// 組の成分の値。関数 u(x)・ベクトル u = (1, 2) を定義していても、曲面 (u, v, u+v) の括弧の無い u・v は媒介変数（文書 30 の NX2）
    fn component_value(&mut self, e: &Expr) -> Result<Expr, String> {
        let own = |n: &str| matches!(n, "u" | "v" | "w" | "t") && matches!(self.defs.get(n), Some(Def::Function { .. } | Def::Value(_)));
        let mut mine = ["u", "v", "w", "t"].into_iter().filter(|n| own(n) && e.uses_var(n)).peekable();
        if mine.peek().is_none() {
            return self.scalar(e);
        }
        // ベクトルの名前だけなら、成分が数になる使い方（(|u|, u·v)）は定義のほう
        if mine.all(|n| matches!(self.defs.get(n), Some(Def::Value(_)))) {
            if let Ok(value) = self.scalar(e) {
                if !matches!(value, Expr::Tuple(_) | Expr::Matrix { .. }) {
                    return Ok(value);
                }
            }
        }
        let held = e.substitute(&|n| own(n).then(|| Expr::Var(format!("#{n}"))));
        Ok(self.scalar(&held)?.substitute(&|n| n.strip_prefix('#').filter(|n| matches!(*n, "u" | "v" | "w" | "t")).map(|n| Expr::Var(n.into()))))
    }

    /// 定義の中身を開いた値（[`Expander::def_value`]）
    fn opened(&mut self, name: &str, def: Def) -> Result<Val, String> {
        Ok(match def {
            Def::Function { args, body } => {
                // 仮引数を #k に置き換え、本体を展開する（本体の中の呼び出しも、ここで展開される）
                let renamed = body.substitute(&|v: &str| args.iter().position(|a| a == v).map(|k| Expr::Var(arg_name(k))));
                match self.val(&renamed)? {
                    Val::S(b) => {
                        // 本体の使う数列 z_{n+1} = z_n² + x + iy などの中に隠れていた座標も、この関数の引数（N(1, 0) で x = 1。文書 33 の TI10）
                        let hidden = |v: &str| crate::equation::coord_index(v).is_some() && !self.params.contains_key(v);
                        let b = if args.iter().any(|a| hidden(a) && b.uses_var(a)) {
                            b.substitute(&|v: &str| args.iter().position(|a| a == v && hidden(a)).map(|k| Expr::Var(arg_name(k))))
                        } else {
                            b
                        };
                        Val::Fn { arity: args.len(), body: b }
                    }
                    // g(x, y) = mle(f): 引数をそのまま渡す（文書 32 の BA4）。左辺が (y, x) の順なら、名前で合わせる
                    Val::Fn { arity, body } if arity == args.len() && crate::views::walsh::gives_function(&renamed) => {
                        let at = self.boolean_coordinates(arity);
                        if at.iter().enumerate().all(|(k, n)| *n == arg_name(k)) {
                            Val::Fn { arity, body }
                        } else if matches!(renamed, Expr::Op { .. }) {
                            Val::Fn { arity, body: apply_body(&body, &at.into_iter().map(Expr::Var).collect::<Vec<_>>()) }
                        } else {
                            return Err(format!("{name} の右辺の関数に、引数を (x, y) のように書いてください（左辺の引数の順と、座標の順が違うため）"));
                        }
                    }
                    // h(x, y, z) = f + 2g・m(x, y) = fg: 名前だけで書いた場の、同じ点での値（座標の順に並んだ引数だけ）
                    Val::Fn { arity, body } if (2..=3).contains(&arity) && args.iter().map(String::as_str).eq(["x", "y", "z"][..arity].iter().copied()) => Val::Fn { arity, body },
                    Val::Fn { .. } => return Err(format!("{name} の値が関数になっています（{name}(x) = g(x) のように書いてください）")),
                }
            }
            // 右辺の中の I・O の大きさは、右辺の中で決まるものを先に（M = [I O; C I][A B; O S]・A⊗I + I⊗B）
            Def::Value(e) => match self.val(units::sized_inside(&e, self.params).as_ref().unwrap_or(&e))? {
                // J = E_{21} − E_{12} は、決めた所で大きさも決まる。1 のベクトルや I の残る式は、使う所で（文書 37 の LN1）
                Val::S(e) if units::mentions(&e) => Val::S(units::settled(e.clone()).unwrap_or(e)),
                Val::S(e) => Val::S(named_lists(e, name)),
                v => v,
            },
            Def::Set(_) => return Err(format!("集合 {name} は式の中では使えません（x ∈ {name} や、{name} だけの行で使ってください）")),
        })
    }

    /// 特殊関数と読めるかもしれない呼び出し（[`crate::parser::SUBCALL`]。文書 21 の RD2・D1・D2）。
    /// 名前（`T`・`T7`・数列 `T_n`・関数・集合）を利用者がどこかの行で定義していれば書いたとおりの式（`T7·x`。2.2）、
    /// していなければ表の関数（`chebyshevT(7, x)`）にして、読み方の行に「T_7 をチェビシェフ多項式と読みました」を残す（2.3）
    pub(crate) fn sub_call(&mut self, args: &[Expr]) -> Result<Expr, String> {
        let call = crate::parser::SubCall::of(args).ok_or("内部エラー: 特殊関数の節の形が違います")?;
        let written = call.as_written();
        let mut names = vec![call.name.to_string()];
        if let Some(Expr::Num(n)) = call.sub {
            names.push(format!("{}{}", call.name, *n as u64));
        }
        let defined = |n: &String| self.params.contains_key(n) || self.defs.get(n).is_some() || self.defs.lists.contains_key(n);
        if names.iter().any(defined) || self.defs.seq(call.name).is_some() {
            return Ok(written);
        }
        // 数論の関数（文書 36 の RG3）: 測度などの見方の行が決めた名前なら、そちら
        if let Some(found) = crate::arith::letter(call.name, call.sub.is_some()) {
            if self.defs.views.mentions(call.name) || crate::equation::coord_index(call.name).is_some() {
                return Ok(written);
            }
            return Ok(read_letter(&call, found));
        }
        let found = crate::parser::special_sub(call.name, call.sub.is_some(), call.sup.is_some(), call.args.len());
        // $J_0^2(x)$ は $(J_0(x))^2$（上付きを取る関数が無く、上付きが 2 以上の整数のとき）
        let power = call.sup.filter(|k| found.is_none() && matches!(k, Expr::Num(k) if *k >= 2.0 && k.fract() == 0.0));
        let found = found.or_else(|| power.and_then(|_| crate::parser::special_sub(call.name, call.sub.is_some(), false, call.args.len())));
        let Some((f, what)) = found else {
            return Ok(written);
        };
        let tex = crate::ellipsis::tex_of;
        let mut head = if call.name == "eta" { r"\eta".to_string() } else { call.name.to_string() };
        if let Some(sub) = call.sub {
            head.push_str(&format!("_{{{}}}", tex(sub)));
        }
        if let Some(sup) = call.sup.filter(|_| power.is_none()) {
            head.push_str(&format!("^{{{}}}", tex(sup)));
        }
        let engine = f.names()[0];
        crate::ellipsis::record_note(format!(r"{head}\ \text{{を{what}（{engine}）と読みました}}"));
        if let ("He", Some(n), [x]) = (call.name, call.sub, call.args) {
            return Ok(crate::parser::probabilist_hermite(n, x));
        }
        if let Some(k) = power {
            let once = Expr::Call(f, call.sub.into_iter().chain(call.args).cloned().collect());
            return Ok(Expr::Bin(crate::parser::BinOp::Pow, Box::new(once), Box::new(k.clone())));
        }
        Ok(Expr::Call(f, call.sub.into_iter().chain(call.sup).chain(call.args).cloned().collect()))
    }

    /// 集合の定義を写像として使う `f(…)`（文書 13 の RL2）: 関係を `値 = 式` の形に解いた関数（[`crate::relation::function_of`]）。
    /// 写像でない（点が 2 つ組・4 つ組でない・解けない・解が 2 つ以上）なら、今の誤りに理由を足す
    fn set_function(&mut self, name: &str) -> Result<Val, String> {
        let Some(r) = crate::relation::of(name) else {
            return Err(format!("集合 {name} は式の中では使えません（x ∈ {name} や、{name} だけの行で使ってください）"));
        };
        self.enter(name)?;
        let params = self.params;
        let solved = crate::relation::implicit::function_or_root(&r, params, &mut |e| self.scalar(e));
        self.stack.pop();
        let (body, note) = match solved {
            Ok(Some(found)) => found,
            Ok(None) => {
                let outs = r.right.vars.join(", ");
                let lhs = if r.right.vars.len() == 1 { outs } else { format!("({outs})") };
                return Err(format!("{name} は写像として使えません（{lhs} = … の形に解けません）"));
            }
            Err(e) => return Err(format!("{name} は写像として使えません（{e}）")),
        };
        if let Some(n) = note {
            add_note(&n);
        }
        let args = &r.left.vars;
        let renamed = body.substitute(&|v: &str| args.iter().position(|a| a == v).map(|k| Expr::Var(arg_name(k))));
        self.enter(name)?;
        let value = self.val(&renamed);
        self.stack.pop();
        match value? {
            Val::S(b) => Ok(Val::Fn { arity: args.len(), body: b }),
            Val::Fn { .. } => Err(format!("{name} の値が関数になっています")),
        }
    }

    /// スカラーでなければならない所の値
    pub(crate) fn scalar(&mut self, e: &Expr) -> Result<Expr, String> {
        match self.val(e)? {
            Val::S(s) => Ok(s),
            Val::Fn { arity, body } => self.at_coordinates(e, arity, &body).ok_or_else(|| fn_as_value_error(e)),
        }
    }

    /// 数の要る所の関数の値: ベクトル場と、関数を返す命令 $\operatorname{mle}(f)$（文書 32 の BA4）は、座標に当てはめる
    fn at_coordinates(&self, e: &Expr, arity: usize, body: &Expr) -> Option<Expr> {
        if crate::views::walsh::gives_function(e) {
            return Some(apply_body(body, &self.boolean_coordinates(arity).into_iter().map(Expr::Var).collect::<Vec<_>>()));
        }
        field_at_xyz(arity, body)
    }

    /// 関数を引数に当てはめる
    pub(crate) fn apply(&self, name: &str, arity: usize, body: &Expr, args: Vec<Expr>) -> Result<Expr, String> {
        // 引数が組 1 つで、関数の引数が 2 つ以上なら、組の成分を引数にする（(f + g)((x, y)) の形）
        let args = match args.as_slice() {
            [Expr::Tuple(items)] if arity > 1 && items.len() == arity => items.clone(),
            _ => args,
        };
        if args.len() != arity {
            return Err(format!("{name} の引数は {arity} 個です（{} 個あります）", args.len()));
        }
        let mut out = apply_each(body, &args).unwrap_or_else(|| apply_body(body, &args));
        // 欠測 NA のある場合分けは、引数の値で条件が決まるなら、選ばれた場合だけにする
        if crate::missing::inside(&out) {
            out = crate::missing::chosen(&out, &|m| self.numeric_value(m).map(|v| v.re));
        }
        if out.node_count() > MAX_NODES {
            return Err("式が大きくなりすぎます（関数の入れ子を減らしてください）".into());
        }
        Ok(out)
    }

    /// 式の値。木を 1 段下りるたびに積むので、枝ごとに別の関数にして 1 段の大きさを小さく保つ
    /// （1 つの関数に書くと 1 段 11 KB になり、1+1+… を 120 個並べただけでスタックがあふれる）
    pub(crate) fn val(&mut self, e: &Expr) -> Result<Val, String> {
        if crate::timing::overtime_now_and_then() {
            return Err(crate::timing::OVERTIME.into());
        }
        // 分野ごとの見方の機能が引き受けた名前の値（X・X_(k)・F_(5)(x)。文書 25）。引き受けた行が無ければ見ない
        if !self.defs.views.is_empty() {
            if let Some(v) = crate::views::claimed_value(self, e)? {
                return Ok(v);
            }
        }
        match e {
            Expr::Num(_) | Expr::Const(_) => Ok(Val::S(e.clone())),
            Expr::Neg(a) => self.val_neg(a),
            Expr::Bin(BinOp::Pow, a, b) => self.val_pow(e, a, b),
            Expr::Bin(op, a, b) => self.val_bin(e, *op, a, b),
            Expr::Call(f, args) => self.val_call(e, f, args),
            _ => self.val_named(e),
        }
    }

    #[inline(never)]
    fn val_neg(&mut self, a: &Expr) -> Result<Val, String> {
        Ok(match self.val(a)? {
        Val::S(Expr::Tuple(items)) => Val::S(Expr::Tuple(items.into_iter().map(|c| Expr::Neg(Box::new(c))).collect())),
        Val::S(Expr::Matrix { rows, cols, items }) => {
            Val::S(Expr::Matrix { rows, cols, items: items.into_iter().map(|c| Expr::Neg(Box::new(c))).collect() })
        }
        Val::S(s) => Val::S(Expr::Neg(Box::new(s))),
        Val::Fn { arity, body } => Val::Fn { arity, body: Expr::Neg(Box::new(body)) },
        })
    }

    #[inline(never)]
    fn val_pow(&mut self, e: &Expr, a: &Expr, b: &Expr) -> Result<Val, String> {
        let va = self.val(a)?;
        // 行列・ベクトルのべき: ^T（転置）・^†（共役転置）・整数（負は逆行列）
        if let Some(m) = if let Val::S(base) = &va { Mat::of(base) } else { None } {
            match b {
                // T がパラメータでも、行列の ^T は転置を優先する
                Expr::Var(t) if t == "T" => return Ok(Val::S(m.transpose().into_expr())),
                Expr::Var(t) if t == "†" => return Ok(Val::S(m.dagger().into_expr())),
                // 逆の転置 A^{-T}（文書 37 の LN1）
                Expr::Neg(t) if matches!(&**t, Expr::Var(t) if t == "T") => return Ok(Val::S(m.inverse()?.transpose().into_expr())),
                // 随伴 A^*（線型代数の教科書の書き方）。成分ごとの共役は \overline{A}
                Expr::Var(t) if t == "∗" => {
                    add_note("A^* は共役転置（随伴）と読みました。成分ごとの共役は A に上線を付けて書きます");
                    return Ok(Val::S(m.dagger().into_expr()));
                }
                _ => {}
            }
            if m.cols == 1 {
                return Err("ベクトルのべきは使えません（内積 v · v か、大きさ |v|^2 と書いてください）".into());
            }
            if let Some(root) = crate::views::matrix_functions::half_power(self, b, &m) {
                return Ok(Val::S(root?));
            }
            let k = self.integer(b, "行列のべき")?;
            return Ok(Val::S(m.power(k, MAX_NODES)?.into_expr()));
        }
        // 共役 z^∗
        if matches!(b, Expr::Var(t) if t == "∗") {
            return match va {
                Val::S(s) => Ok(Val::S(Expr::Call(crate::functions::Func::Conj, vec![s]))),
                Val::Fn { .. } => Err(fn_as_value_error(a)),
            };
        }
        let vb = self.val(b)?;
        // e^{tA}（文書 37 の LN4）
        if let (Val::S(Expr::Const(crate::parser::Constant::E)), Some(m)) = (&va, if let Val::S(k) = &vb { Mat::of(k).filter(|m| m.cols > 1) } else { None }) {
            if let Some(v) = crate::views::matrix_functions::exponent(self, b, &m) {
                return Ok(Val::S(v?));
            }
        }
        // 行列の指数関数 e^A（文書 35 の DT2）
        if let (Val::S(base), Some(m)) = (&va, if let Val::S(k) = &vb { Mat::of(k).filter(|m| m.cols > 1) } else { None }) {
            if crate::views::matrix_words::is_e(base) {
                return Ok(Val::S(crate::views::matrix_words::exponential(&m, self.params)?.into_expr()));
            }
        }
        self.bin(BinOp::Pow, va, vb, e)
    }

    #[inline(never)]
    fn val_bin(&mut self, e: &Expr, op: BinOp, a: &Expr, b: &Expr) -> Result<Val, String> {
        let va = self.val(a)?;
        let vb = match (op, linalg::stood(b)) {
            // M(cos t, sin t)^T: 縦のベクトルを横に書いたもの
            (BinOp::Mul, Some(t @ Expr::Tuple(v))) if matches!(&va, Val::S(Expr::Matrix { cols, .. }) if *cols == v.len()) => self.val(t)?,
            _ => self.val(b)?,
        };
        if let Some(v) = given::endless_ratio(op, (a, &va), (b, &vb)) {
            return Ok(Val::S(v));
        }
        let deep = |v: &Val| matches!(v, Val::S(Expr::Tuple(t)) if t.len() == 3);
        let retry = !self.flat_gradient && deep(&va) != deep(&vb);
        match self.bin(op, va, vb, e) {
            Err(err) if retry => self.bin_flat(op, a, b, e, err),
            v => v,
        }
    }

    #[inline(never)]
    fn val_call(&mut self, e: &Expr, f: &Func, args: &[Expr]) -> Result<Val, String> {
        if let (Func::Mod, [a, m]) = (*f, args) {
            if let Some(v) = self.big_remainder(a, m)? {
                return Ok(Val::S(v));
            }
        }
        let vals = args.iter().map(|a| self.val(a)).collect::<Result<Vec<_>, _>>()?;
        if crate::value_logic::is_op(*f) {
            return self.bit_operation(*f, vals);
        }
        // 1 引数の関数に関数を渡したら合成（sin(f) = sin ∘ f）
        if let [Val::Fn { arity, body }] = vals.as_slice() {
            return Ok(Val::Fn { arity: *arity, body: Expr::Call(*f, vec![body.clone()]) });
        }
        // ベクトルの大きさ |v| = √(v · v)、行列の |A| は行列式。Re・Im・conj と、床・天井・四捨五入 ⌊v⌋ は成分ごと。ほかの関数には渡せない
        if let Some(m) = if let [Val::S(v)] = vals.as_slice() { Mat::of(v) } else { None } {
            use crate::functions::Func;
            // sin A・√A・ln A・exp(tA)（文書 37 の LN4）
            if let Some(v) = crate::views::matrix_functions::applied(self, *f, &args[0], &m) {
                return Ok(Val::S(v?));
            }
            return Ok(Val::S(match f {
                Func::Abs if m.cols == 1 => self.accurate_norm(&m.items),
                Func::Abs => m.det()?,
                Func::Exp if m.cols > 1 => crate::views::matrix_words::exponential(&m, self.params)?.into_expr(),
                Func::Re | Func::Im | Func::Conj | Func::Floor | Func::Ceil | Func::Round => {
                    Mat { rows: m.rows, cols: m.cols, items: m.items.iter().map(|c| Expr::Call(*f, vec![c.clone()])).collect() }.into_expr()
                }
                _ => return Err(format!("{} に{}は渡せません", f.names().first().copied().unwrap_or("この関数"), m.describe())),
            }));
        }
        let mut out = Vec::with_capacity(vals.len());
        for v in vals {
            match v {
                Val::S(s) => out.push(s),
                Val::Fn { .. } => return Err(fn_as_value_error(e)),
            }
        }
        if *f == Func::Perm {
            return Ok(Val::S(crate::permutation::folded(out)));
        }
        Ok(Val::S(Expr::Call(*f, out)))
    }

    /// 四則・関数の外の節（名前・自作の関数・組・リスト・演算子）の値
    #[inline(never)]
    fn val_named(&mut self, e: &Expr) -> Result<Val, String> {
        Ok(match e {
            Expr::Num(_) | Expr::Const(_) | Expr::Neg(_) | Expr::Bin(..) | Expr::Call(..) => return self.val(e),
            Expr::Var(name) => match self.def_value(name)? {
                Some(v) => v,
                None => match self.component_var(name)? {
                    Some(c) => Val::S(c),
                    None => Val::S(e.clone()),
                },
            },
            // χ_A(t)・m_A(t)（文書 37 の LN4）
            Expr::Apply { name, primes: 0, args } if args.len() == 1 && crate::views::matrix_functions::named(name).is_some() => {
                Val::S(crate::views::matrix_functions::named_value(self, name, &args[0])?)
            }
            Expr::Apply { name, primes, args } => {
                // F(x)=∫_{-x}^{x}g(t)dt の値 F''(1): 原始関数に端を入れた式を 2 回微分すると、式がふくらみ続ける。端の規則で開いてから
                if *primes >= 2 && args.len() == 1 && self.integral_inside(name) && self.numeric_value(&args[0]).is_some() {
                    if let Some(open) = crate::views::leibniz::opened(e, self.params) {
                        note_used(name);
                        return self.val(&open);
                    }
                }
                if self.limit_sample_depth > 0 && *primes == 0 {
                    if let Some(value) = self.apply_at_limit_sample(name, args)? {
                        return Ok(value);
                    }
                }
                let depth = self.stack.len();
                // 行列・ベクトルを渡した自作の関数（文書 33 の TS3）
                let mut ready = None;
                if *primes == 0 {
                    if let Some(v) = self.applied_with_whole_tails(e, name, args)? {
                        return Ok(v);
                    }
                    match self.given_vectors(name, args)? {
                        given::Given::Value(value) => return Ok(value),
                        given::Given::Args(vals) => ready = Some(vals),
                        given::Given::Unread => {}
                    }
                }
                if *primes > 0 {
                    if let Some(v) = self.applied_with_whole_tails(e, name, args)? {
                        return Ok(v);
                    }
                }
                // 端が両方 ∞ の複素数の積分で決めた f(1): 引数を数にしてから、留数で
                // 積分で決めた関数の、数での値も（決まった点の和より細かく積める。0/0 になる中身も、引数を入れてから）
                if *primes == 0 && (self.whole_line_inside(name) || self.integral_inside(name)) && args.iter().all(|a| self.numeric_value(a).is_some()) {
                    if let Some(v) = self.apply_by_substitution(name, args)? {
                        return Ok(v);
                    }
                }
                // 写像として定義した集合 `f = ⦃(x, y) ∣ y = …⦄`・`f: A → B, x ↦ …` の f(…)（文書 13 の RL2）
                let as_map = if matches!(self.defs.get(name), Some(Def::Set(_))) { Some(self.set_function(name)?) } else { None };
                let f = match as_map {
                    Some(v) => Some(v),
                    None => match self.def_value(name) {
                    // 1_ℚ(x) を使う関数は、引数を入れてから有理数かどうかを決める（文書 28 の 2.3a）
                    Err(e) if *primes == 0 && (e.contains("'#") || e.starts_with(crate::logic::NOT_DRAWN_Q) || e.starts_with(crate::views::matrix_words::EXP_NEEDS_NUMBERS) || e.starts_with(crate::views::product_integral::END_NEEDS_NUMBER) || e.starts_with(crate::views::choice::NEEDS_NUMBERS) || self.takes_extent(name, 0)) => {
                        self.stack.truncate(depth);
                        // 有理数かどうかは、書いた引数から決める（下の道は引数を小数にするので、f(1/3) の 1/3 が丸めた数になる）
                        if e.starts_with(crate::logic::NOT_DRAWN_Q) {
                            if let Some(v) = self.apply_by_substitution(name, args)? {
                                return Ok(v);
                            }
                        }
                        if let Some(value) = self.apply_at_limit_sample(name, args)? {
                            return Ok(value);
                        }
                        // → の左が式の極限の引数が数でない（定義の行の y = F(x)）: 内部の名前 #0 を見せない。
                        // 引数がほかの定義の引数なら、その定義の呼び出しで数にしてから求め直すので、誤りはそのまま返す
                        if e.contains(PLIM_ARGUMENT) && !args.iter().any(|a| uses_internal_var(a, None)) {
                            return Err(format!("座標を使う、→ の左が式の極限は、まだ書けません（{name} は {name}(2) のように、引数に数を入れて使ってください）"));
                        }
                        // Σ の端が引数の定義 S(n, k) = Σ_{j=0}^{k} …: 引数を入れてから展開する（文書 21 の RD4。前は「変数 '#1'」が見えていた）
                        if let Some(v) = self.apply_by_substitution(name, args)? {
                            return Ok(v);
                        }
                        return Err(e);
                    }
                    // 端に引数の入る Σ・Π の微分（階段。bg1）
                    Err(e) if *primes > 0 && args.len() == 1 && e.contains("'#") => {
                        self.stack.truncate(depth);
                        return self.derivative_through(name, *primes as usize, &args[0])?.ok_or(e);
                    }
                    // 引数を数と見ると読めない定義 F(P, A, B) = A + … (P − A)·(B − A) …: 点を渡したら、点を入れてから計算する（文書 33 の TS5）
                    Err(e) if *primes == 0 && ready.as_ref().is_some_and(|v| v.iter().any(|a| matches!(a, Expr::Tuple(_) | Expr::Matrix { .. }))) => {
                        self.stack.truncate(depth);
                        return self.apply_by_substitution(name, args).ok().flatten().ok_or(e);
                    }
                    value => value?,
                    },
                };
                let Some(f) = f else {
                    return Err(format!("{name} は定義されていません"));
                };
                // 展開済みの引数は使い回す（2 回展開すると、入れ子 M(M(M(…))) の時間が深さごとに 2 倍になる）
                let mut args = match ready {
                    Some(vals) => vals,
                    None => args.iter().map(|a| self.scalar(a)).collect::<Result<Vec<_>, _>>()?,
                };
                // 数だけの大きな引数（くり返しの合成 f(f(⋯f(0.3)⋯))）は、値にしてから渡す（式のまま入れると、合成のたびに何倍にもなる）
                if !crate::diff::exact_only() {
                    for a in args.iter_mut().filter(|a| a.node_count() > 100) {
                        if let Some(v) = self.constant_value(a) {
                            *a = complex_constant(v);
                        }
                    }
                }
                match f {
                    Val::Fn { arity, body } => {
                        // f'(u): 本体を仮引数で微分してから当てはめる
                        let body = if *primes > 0 {
                            if arity != 1 {
                                return Err(format!("{name} は引数が {arity} 個なので、' ではなく ∂ で微分してください"));
                            }
                            let letter = match self.defs.get(name) {
                                Some(Def::Function { args, .. }) => args.first().cloned(),
                                _ => None,
                            };
                            if let (Some(letter), [a]) = (letter, args.as_slice()) {
                                self.differentiable(&screen_name(name), &letter, &body, &arg_name(0), a)?;
                            }
                            let d = crate::diff::diff_n_marked(&body, &arg_name(0), *primes as usize)?;
                            // 数の点での値 f′(a): 場合分けの境目・折れ目の上なら定義どおりに（#345）
                            if let [a] = args.as_slice() {
                                if let Some(v) = self.derivative_at(&body, &arg_name(0), *primes as usize, &d, a)? {
                                    return Ok(Val::S(v));
                                }
                            }
                            d
                        } else {
                            body
                        };
                        let vectors = args.iter().any(|a| matches!(a, Expr::Tuple(_) | Expr::Matrix { .. }));
                        let out = self.apply(name, arity, &body, args)?;
                        // 点を渡した値 M(A, B) = (A + B)/2 は、組に計算しておく（文書 33 の TI5）。組どうしの和のままだと、次の呼び出し M(M(A, B), B) が点と気づけない
                        let depth = self.stack.len();
                        let done = if vectors { self.scalar(&out).ok() } else { None };
                        self.stack.truncate(depth);
                        Val::S(done.unwrap_or(out))
                    }
                    // 関数でない定義（行列・ベクトル・数）の直後の括弧は、掛け算（A (x, y, z)）
                    Val::S(s) if *primes == 0 => {
                        let arg = if args.len() == 1 { args.into_iter().next().unwrap_or(Expr::Num(0.0)) } else { Expr::Tuple(args) };
                        self.bin(BinOp::Mul, Val::S(s), Val::S(arg), e)?
                    }
                    Val::S(_) => return Err(format!("{name} は関数ではありません")),
                }
            }
            Expr::Tuple(items) => Val::S(Expr::Tuple(items.iter().map(|a| self.component_value(a)).collect::<Result<_, _>>()?)),
            // 書いたリストの出どころの印は、並べた後も残す（積分の中で写されたもの同士をそろえる。expand/list_copies.rs）
            Expr::List(items, from) if items.iter().any(is_ellipsis) => Val::S(match self.arithmetic_list(items)? {
                Expr::List(v, None) => Expr::List(v, from.clone()),
                e => e,
            }),
            Expr::List(items, from) => {
                let items = items.iter().map(|a| self.scalar(a)).collect::<Result<Vec<_>, _>>()?;
                Val::S(match crate::views::matrix_language::commutator(&items) {
                    Some(m) => m?,
                    None => Expr::List(items, from.clone()),
                })
            }
            // 添字の付いた特殊関数 T_7(x)・1 文字の名前の特殊関数 W(x)（文書 21 の RD2）
            Expr::Op { op, args } if op == crate::parser::SUBCALL => {
                let e = self.sub_call(args)?;
                return self.val(&e);
            }
            // 乱数の並びの最大・最小 max_{1≤i≤n} X_i
            Expr::Op { op, args } if crate::parser::ORDER_VALUES.contains(&op.as_str()) && !self.defs.views.is_empty() && crate::views::random::over_numbers(args) => {
                crate::views::random::extremum(self, op, args).unwrap_or_else(|| Err("乱数の最大・最小は、max_{1 ≤ i ≤ n} X_i のように番号の範囲を書いてください".into()))?
            }
            Expr::Op { op, args } if op.starts_with("boxat:") => Val::S(boxes::part(self, op, args).unwrap_or_else(|| Err("内部エラー: 箱の積分の成分".into()))?),
            Expr::Op { op, args } if op == "pm" || op == "mp" => {
                // a ± b → a + s b、∓ は a − s b（s は +1 と −1。全部の ± がそろって動く）
                let sign = Expr::Var(PM_SIGN.into());
                let signed = |b: Expr| Expr::Bin(BinOp::Mul, Box::new(sign.clone()), Box::new(b));
                let minus = op == "mp";
                match args.as_slice() {
                    [b] => {
                        let b = signed(self.scalar(b)?);
                        Val::S(if minus { Expr::Neg(Box::new(b)) } else { b })
                    }
                    [a, b] => {
                        let (a, b) = (self.scalar(a)?, signed(self.scalar(b)?));
                        Val::S(Expr::Bin(if minus { BinOp::Sub } else { BinOp::Add }, Box::new(a), Box::new(b)))
                    }
                    _ => return Err("内部エラー: ± の形".into()),
                }
            }
            Expr::Op { op, args } if matches!(op.as_str(), "cases" | "sequence_division") => Val::S(self.cases(args)?),
            // 回数が文字の導関数 f^{(k)}(a)（Σ の中の k・スライダー）
            Expr::Op { op, args } if op == crate::parser::ORDERED_DERIVATIVE => {
                let [Expr::Apply { name, args: at, .. }, order] = args.as_slice() else { return Err("内部エラー: 導関数の形".into()) };
                let k = self.integer(order, "微分の回数")?;
                let Some(primes) = u8::try_from(k).ok() else { return Err(format!("微分の回数は 0 から 255 までにしてください（今は {k}）")) };
                let call = Expr::Apply { name: name.clone(), primes, args: at.clone() };
                // 数の点での値は、厳密値の道の数に（12 階の導関数の式のまま足すと、式が大きく、桁落ちした値で線がぎざぎざになる）
                match if primes >= 2 && !crate::diff::exact_only() { self.derivative_value(&call) } else { None } {
                    Some(v) => Val::S(v),
                    None => self.val(&call)?,
                }
            }
            Expr::Op { op, args } if op == "sumset" || op == "prodset" => Val::S(self.set_sum(op == "sumset", args)?),
            Expr::Cond(_) => return Err("条件は、Σ・Π の下でだけ使えます".into()),
            // 文字列（文書 3 の I0）。@lsystem は行の段で受けるので、ここに来るのはほかの所の文字列
            Expr::Text(_) => return Err(TEXT_HERE.into()),
            Expr::Op { op, args } if op == "intset" => Val::S(match self.region_integral(args) {
                Ok(v) if args.last().is_some_and(|b| parts::left_over(b, &v)) => self.region_by_parts(args).unwrap_or(Ok(v))?,
                Err(e) => self.region_by_parts(args).unwrap_or(Err(e))?,
                v => v?,
            }),
            Expr::Op { op, .. } if op == "ellipsis" => return Err("… はリスト [1, 2, …, 10] の中で使ってください".into()),
            // 入れ子の … の書き直し（文書 19 の EL3）は数列の極限の中身だけ（[`Expander::nest_limit`]）
            Expr::Op { op, .. } if op == crate::nest::OP => return Err(NEST_COORDINATES.into()),
            // 分割の点を使う Σ_{k=1}^{n} の n は、決めていなければ区間の数（文書 28 の 2.2）
            // Σ (tA)^k/k!・Σ A^k・lim (I + A/n)^n は、行列の関数の式で
            Expr::Binder { op, var, args, body } if matches!(op.as_str(), "sum" | "lim" | "seqlim") && crate::views::matrix_series::closed(op, var, args, body, self.params).is_some() => {
                let e = crate::views::matrix_series::closed(op, var, args, body, self.params).ok_or("内部エラー: 行列の級数")?;
                self.val(&e)?
            }
            Expr::Binder { op, var, args, body } if op == "sum" || op == "prod" => match crate::views::partition::bounds(self, var, args, body)? {
                Some(args) => Val::S(self.sum_or_prod(op == "sum", var, &args, body)?),
                None => Val::S(self.sum_or_prod(op == "sum", var, args, body)?),
            },
            // 𝟏_ℚ を使う関数は、測度 0 の点を除いた値にする（今までは誤り。文書 28 の D3）
            Expr::Binder { op, var, args, body } if op == "int" => {
                let spelled = crate::views::measure::lebesgue::spelled_body(self, var, body);
                let body = spelled.as_ref().unwrap_or(body);
                // ∫ G(k) dk の G が積分で決めた関数なら、中の積分を書いたときと同じに（決まった点の和を、もう一度積まない）
                let named = self.integrals_opened(body, 0);
                let body = named.as_ref().unwrap_or(body);
                let before = notes();
                let whole = self.integral(var, args, body);
                // 値がベクトル・行列の積分は、成分ごとに（文書 41 の CG6）
                let split = if whole.as_ref().map_or(true, |v| parts::left_over(body, v)) {
                    let tried = NOTES.replace(before);
                    self.integral_by_parts(var, args, body).or_else(|| {
                        NOTES.set(tried);
                        None
                    })
                } else {
                    None
                };
                Val::S(match (split, whole) {
                    (Some(v), _) => v?,
                    (None, Err(e)) => crate::views::measure::lebesgue::rational_integral(self, var, args, body).unwrap_or(Err(e))?,
                    (None, v) => v?,
                })
            }
            Expr::Binder { op, var, args, body } if op == "laplace" || op == "ilaplace" => Val::S(self.laplace(op == "ilaplace", var, args, body)?),
            Expr::Binder { op, var, args, body } if op == "evaldiff" => {
                let [lo, hi] = args.as_slice() else { return Err("評価の角括弧に下端と上端を付けてください".into()) };
                let mut local = "#evaldiff".to_string();
                while body.uses_var(&local) {
                    local.push('#');
                }
                let inner = body.substitute(&|name| (name == var).then(|| Expr::Var(local.clone())));
                let expanded = self.scalar(&inner)?;
                let mut at = |bound: &Expr| {
                    if bound.infinity_sign().is_some() {
                        return self.limit_value("lim", var, std::slice::from_ref(bound), body);
                    }
                    let value = self.scalar(bound)?;
                    self.check_kinks_at(&expanded, std::slice::from_ref(&local), std::slice::from_ref(&value))?;
                    Ok::<_, String>(expanded.substitute(&|name| (name == local).then(|| value.clone())))
                };
                Val::S(crate::diff::sub(at(hi)?, at(lo)?))
            }
            Expr::Binder { op, var, args, body } if op == "pvint" => Val::S(self.principal_value(var, args, body)?),
            // 次元が文字の箱の上の積分 ∫_{[0,1]^n} f(x) dx
            Expr::Binder { op, var, args, body } if op == boxes::BOX => {
                let e = boxes::separated(self, var, args, body, false)?;
                Val::S(self.scalar(&e)?)
            }
            Expr::Binder { op, var, args, body } if op == crate::parser::FP_INT => Val::S(self.finite_part(var, args, body)?),
            // 留数・回転数（文書 6 の Z3）
            Expr::Binder { op, var, args, body } if op == "res" => Val::S(self.residue_value(var, args, body)?),
            // 母関数の係数 [x^n] f(x)（文書 44）
            Expr::Binder { op, var, args, body } if op == "coef" => {
                let mut used = Vec::new();
                e.collect_vars(&mut used);
                used.iter().filter(|v| *v != var && self.params.contains_key(v.as_str())).for_each(|v| note_param(v));
                let [n] = args.as_slice() else { return Err("係数は [x^n] f(x) の形で書いてください".into()) };
                Val::S(crate::exact::coefficient::expression(self.defs, self.params, var, n, body)?)
            }
            Expr::Op { op, args } if op == "ind" => Val::S(self.winding_value(args)?),
            Expr::Binder { op, var, args, body } if matches!(op.as_str(), "lim" | "seqlim") => {
                // 番号で変わる分割の上の極限 lim_{n→∞} R(f,Δ,ζ)（文書 28 の RL6）
                // 項の数が増える乱数の和の確率・平均は、番号ごとに標本を取り直すと終わらない（文書 36 の RG9）
                if crate::views::random::growing_sum(var, body) {
                    return Err("乱数の和の確率・平均の極限は、その行だけに書いてください（大数の法則・中心極限定理から答えます）".into());
                }
                // 数論の和・関数の極限は、証明された定理の主な項から（文書 36 の RG9）
                if let Some(main) = crate::views::landau::theorems::main_part(var, args, body, self.params) {
                    if let crate::views::landau::Limit::Value(v) = crate::views::landau::exact_limit(&main, var, &args[0], 0, self.params) {
                        return Ok(Val::S(Expr::Num(v)));
                    }
                    let e = Expr::Binder { op: op.clone(), var: var.clone(), args: args.clone(), body: Box::new(main) };
                    return Ok(Val::S(self.scalar(&e)?));
                }
                // 上限の極限（一様収束の定義）は、番号ごとの近似の値を並べずに
                if let Some(v) = self.uniform_limit(var, args, body) {
                    return v.map(Val::S);
                }
                // 跳びの前後の値 F(x−)・F(x+) は、標本で近づけずに式のまま（文書 41 の CG1）
                if let Some(e) = self.one_sided(var, args, body) {
                    return Ok(Val::S(e));
                }
                // 有限個の行列の積の極限（積の積分の定義。文書 41 の CG6）
                if let Some(v) = crate::views::product_integral::refined(self, var, args, body) {
                    return v.map(Val::S);
                }
                match crate::netlimit::partitions::sequence_value(self, var, args, body)? {
                    Some(e) => Val::S(e),
                    None => Val::S(match self.matrix_tail(false, var, args.first(), body)?.map_or_else(|| self.matrix_limit(op, var, args, body), |v| Ok(Some(v)))? {
                        Some(v) => v,
                        // 部分和の極限で書いた級数 lim_{N→∞} Σ_{n=0}^{N} xⁿ は、∞ までの和と同じ（文書 33 の TS4。今までの道が断ったときだけ）
                        None => match (self.limit_value(op, var, args, body), crate::views::disc::read::endless(e)) {
                            (Err(why), Some((k, lo, inner))) => self.sum_or_prod(true, k, &[lo.clone(), Expr::Num(f64::INFINITY)], inner).map_err(|_| why)?,
                            (v, _) => v?,
                        },
                    }),
                }
            }
            // 多変数の極限（文書 2 の X0）
            Expr::Binder { op, var, args, body } if op == crate::parser::MLIM => Val::S(self.multi_limit_value(var, args, body)?),
            Expr::Binder { op, .. } if op == crate::parser::MLIM_INNER => return Err("内部エラー: 多変数の極限の形".into()),
            // → の左が式の極限（文書 2 の X5）
            Expr::Binder { op, var, args, body } if op == crate::parser::PLIM => Val::S(self.preimage_limit_value(var, args, body)?),
            Expr::Op { op, .. } if op == crate::parser::PLIM_PAIR => return Err("内部エラー: → の左が式の極限の形".into()),
            // 展開した点ごとの極限の節（もう一度展開されたとき）は、そのまま
            Expr::Binder { op, .. } if op == crate::pointwise::OP || op == crate::pointwise::OP_MULTI => Val::S(e.clone()),
            // 展開した点ごとに積む積分の節（#378）も、そのまま
            Expr::Binder { op, .. } if op == crate::pointwise::integral::OP => Val::S(e.clone()),
            // ∃・∀ を消した範囲の最小の節（crate::sweep::OP。中身は展開済み）も、そのまま（文書 13 の RL3）
            Expr::Binder { op, .. } if op == crate::sweep::OP => Val::S(e.clone()),
            // 漸化式の番号を進める節（中身は展開済み）も
            Expr::Binder { op, .. } if op == crate::orbit::OP => Val::S(e.clone()),
            // 条件で決めた写像の値（文書 36 の RG5）は、式で解けない写像の値の節に
            Expr::Binder { op, var, args, body } if op == crate::relation::implicit::TEXT => {
                use crate::relation::implicit::{MARKED, OP, SURE, VAR};
                let own = if matches!(args.get(2), Some(Expr::Num(v)) if *v == MARKED) { SURE } else { VAR };
                let body = self.scalar(&body.substitute(&|n| (n == var).then(|| Expr::Var(own.into()))))?;
                let end = |a: &Expr| match a {
                    Expr::Neg(b) => if let Expr::Num(v) = &**b { Some(Expr::Num(0.0 - v)) } else { None },
                    Expr::Num(_) => Some(a.clone()),
                    _ => None,
                };
                let args = args.iter().take(2).map(|a| end(a).ok_or("内部エラー: 条件で決めた値の範囲")).collect::<Result<Vec<_>, _>>()?;
                Val::S(Expr::Binder { op: OP.into(), var: own.into(), args, body: Box::new(body) })
            }
            // 式で解けない写像の値の節（文書 13 の RL9。中身は展開済み）も、そのまま
            Expr::Binder { op, .. } if op == crate::relation::implicit::OP => Val::S(e.clone()),
            Expr::Binder { op, var, args, body } if matches!(op.as_str(), "max" | "min" | "sup" | "inf") => {
                // 範囲を集合で書いたもの（開いた端・無限の範囲。文書 26 の SN13）は、引数が 3 つ
                Val::S(if args.len() == 3 { self.open_extremum(op, var, args, body)? } else { self.extremum(matches!(op.as_str(), "max" | "sup"), var, args, body)? })
            }
            Expr::Binder { op, var, args, body } if op == "fdiff" || op == "bdiff" || op == "cdiff" => {
                Val::S(self.difference(op, var, args, body)?)
            }
            Expr::Binder { op, var, args, body } if op == "diff" => {
                let k = match args.as_slice() {
                    [] => 1,
                    [k] => {
                        let k = self.integer(k, "微分の回数")?;
                        if !(0..=8).contains(&k) {
                            return Err("微分の回数は 0〜8 にしてください".into());
                        }
                        k as usize
                    }
                    _ => return Err("微分は d/dx か d²/dx² の形で書いてください".into()),
                };
                // 読めない定義の行の名前を、x によらない文字とみなして 0 にしない（文書 32 の 1 章の 36 番）
                if let Expr::Var(n) = &**body {
                    // 決めていない関数 u の ∂u/∂x も（u, v は媒介変数の名前でもあるので、名前の誤りにならない）
                    if matches!(n.as_str(), "u" | "v") && n != var && matches!(var.as_str(), "x" | "y" | "z" | "t") && self.undefined_name(n) {
                        return Err(format!("関数 {n} が決まっていません（{n}(x, y) = … の行を足してください）"));
                    }
                    if n != var && !self.params.contains_key(n) && self.defs.get(n).is_none() && crate::value_logic::unread(n) {
                        return Err(format!("{n} の定義の行が読めないので、微分できません（{n} の行の誤りを直してください）"));
                    }
                    // P=∂f/∂x の f も
                    if matches!(n.as_str(), "f" | "g" | "h") && matches!(var.as_str(), "x" | "y" | "z" | "t") && self.undefined_name(n) && !crate::value_logic::unread(n) {
                        return Err(format!("変数 '{n}' はここでは使えません（{n}(x, y) = … の行を足してください）"));
                    }
                }
                // スライダーの文字で微分する $\frac{d}{dt}\int_t^{2t}$: 今の値を入れた積分は数になり、微分が 0 になってしまうので、
                // 文字のまま展開して微分してから、その文字に戻す（文書 41 の CG3）
                if self.params.contains_key(var) && self.integrates(body) {
                    let mut local = "#d".to_string();
                    while body.uses_var(&local) {
                        local.push('#');
                    }
                    let moved = body.substitute(&|v| (v == var).then(|| Expr::Var(local.clone())));
                    let s = self.scalar(&moved)?;
                    let d = crate::diff::diff_n_marked(&s, &local, k)?;
                    note_param(var);
                    return Ok(Val::S(d.substitute(&|v| (v == local).then(|| Expr::Var(var.clone())))));
                }
                match self.val(body)? {
                    Val::S(s) => Val::S(crate::diff::diff_n_marked(&s, var, k)?),
                    // df/dx（f は引数 1 つの関数）は f'(x)
                    Val::Fn { arity: 1, body } => Val::S(apply_body(&crate::diff::diff_n_marked(&body, &arg_name(0), k)?, &[Expr::Var(var.clone())])),
                    // ∂/∂x mle(f)（文書 32 の BA4）
                    Val::Fn { arity, body: f } if crate::views::walsh::gives_function(body) => {
                        let f = self.at_coordinates(body, arity, &f).ok_or_else(|| fn_as_value_error(body))?;
                        Val::S(crate::diff::diff_n_marked(&f, var, k)?)
                    }
                    Val::Fn { .. } => return Err(fn_as_value_error(body)),
                }
            }
            Expr::Op { op, args } if op == "cross" => {
                if args.len() != 2 {
                    return Err("外積 × の両側に 1 つずつ書いてください".into());
                }
                // 外積: 両方がベクトル（3 成分ならベクトル、2 成分ならスカラー）。スカラーどうしは掛け算
                match (self.val(&args[0])?, self.val(&args[1])?) {
                    (Val::S(Expr::Tuple(u)), Val::S(Expr::Tuple(v))) => Val::S(cross(&u, &v)?),
                    (Val::S(Expr::Tuple(_)), Val::S(o)) | (Val::S(o), Val::S(Expr::Tuple(_))) if !matches!(o, Expr::Matrix { .. }) => {
                        return Err("× の両側がベクトルなら外積、スカラーなら掛け算です（ベクトルとスカラーなら · か並べて書いてください）".into())
                    }
                    (va, vb) => self.bin(BinOp::Mul, va, vb, e)?,
                }
            }
            Expr::Op { op, args } if matches!(op.as_str(), "grad" | "div" | "rot" | "curl" | "lap") => Val::S(self.vector_operator(op, &args[0])?),
            // 方向微分 `@ddir(u) f`（文書 2 の W0）
            Expr::Op { op, args } if op == "ddir" && args.len() == 2 => Val::S(self.directional(&args[0], &args[1], true)?),
            // 向きの長さで割らない、定義のとおりの方向微分 `@dirv(v) f`（文書 41 の D5）
            Expr::Op { op, args } if op == "dirv" && args.len() == 2 => Val::S(self.directional(&args[0], &args[1], false)?),
            // 引数の番号の偏微分 `@pdiff(k) f`（LaTeX の D_1 f。文書 21 の RD4）
            Expr::Op { op, args } if op == "pdiff" && args.len() == 2 => self.argument_partial(&args[0], &args[1])?,
            // 点での値 `@at(式, x, a, y, b, …)`（LaTeX の \left.式\right|_{x=a, y=b}）: 式を展開してから、変数に値を一度に入れる
            // （∇ × F⃗ のように、展開してはじめて x, y, z が出てくる式にも効く）
            Expr::Op { op, args } if op == "at" => {
                if args.len() < 3 || args.len() % 2 == 0 {
                    return Err("点での値は、式|_{x = a, y = b} の形で書いてください".into());
                }
                // 定義の行の ∇f(p) は、f の引数の数が分からないまま読んである。p が点なら、成分ごとに入れる（文書 33 の TS6）
                if let Some((name, dims)) = self.lone_point(args) {
                    if let Expr::Tuple(point) = self.scalar(&args[2])? {
                        if point.len() == dims {
                            if let Some(e) = crate::parser::point_by_components(&args[0], &name, &point) {
                                return self.val(&e);
                            }
                        }
                    }
                }
                let mut names = Vec::new();
                let mut values = Vec::new();
                for pair in args[1..].chunks(2) {
                    // (x, y) = (3, 4)・(x, y) = P: 成分ごとに
                    if let Expr::Tuple(vars) = &pair[0] {
                        let Expr::Tuple(point) = self.scalar(&pair[1])? else { return Err("点での値の (x, y) = の右には、点 (a, b) を書いてください".into()) };
                        if vars.len() != point.len() {
                            return Err(format!("点での値の、= の左（{} 個）と右（{} 個）の成分の数が違います", vars.len(), point.len()));
                        }
                        for (v, p) in vars.iter().zip(point) {
                            let Expr::Var(n) = v else { return Err("点での値の、= の左には変数の名前を書いてください".into()) };
                            names.push(n.clone());
                            values.push(p);
                        }
                        continue;
                    }
                    let Expr::Var(n) = &pair[0] else { return Err("点での値の、= の左には変数の名前を書いてください".into()) };
                    names.push(n.clone());
                    values.push(self.scalar(&pair[1])?);
                }
                let body = match self.val(&args[0])? {
                    Val::S(s) => s,
                    Val::Fn { arity, body } => field_at_xyz(arity, &body).ok_or_else(|| fn_as_value_error(&args[0]))?,
                };
                // 点での方向微分 D_u f(a)（文書 2 の W1）: 点と向きが数なら、定義の極限でも求めて記号の値とくらべる
                // （折れ目の確かめ check_kinks_at の代わり。食い違えば極限の値、両側の極限が無ければ値なし）
                let checked = match &args[0] {
                    Expr::Op { op, args: d } if matches!(op.as_str(), "ddir" | "dirv") && d.len() == 2 => self.directional_at(&d[0], &d[1], &body, &names, &values, op == "ddir")?,
                    _ => None,
                };
                // 1 変数の導関数の点での値 `@at(@diff(x) f, x, a)`: 場合分けの境目・折れ目の上なら定義どおりに（#345）
                let checked = match (checked, &args[0]) {
                    (None, Expr::Binder { op, var, args: order, body: inner }) if op == "diff" && names.len() == 1 && names[0] == *var => {
                        let k = match order.as_slice() {
                            [] => Some(1),
                            [k] => self.integer(k, "微分の回数").ok().filter(|k| (1..=8).contains(k)).map(|k| k as usize),
                            _ => None,
                        };
                        let f = match self.val(inner)? {
                            Val::S(s) => Some(s),
                            Val::Fn { arity: 1, body: b } => Some(apply_body(&b, &[Expr::Var(var.clone())])),
                            Val::Fn { .. } => None,
                        };
                        match (k, f) {
                            (Some(k), Some(f)) => self.derivative_at(&f, var, k, &body, &values[0])?,
                            _ => None,
                        }
                    }
                    (c, _) => c,
                };
                match checked {
                    Some(v) => Val::S(v),
                    None => {
                        self.check_kinks_at(&body, &names, &values)?;
                        let put = body.substitute(&|v: &str| names.iter().position(|n| n == v).map(|k| values[k].clone()));
                        match self.continued(&args[0], &names, &values, &put) {
                            Some(v) => v,
                            None => Val::S(put),
                        }
                    }
                }
            }
            // 形を指定する命令 `@factor(式)`・`@expand`・`@apart`（文書 8 の SC2）: 今の道では中身そのもの（形は厳密値の道が変える）
            Expr::Op { op, args } if matches!(op.as_str(), "factor" | "expand" | "apart") && args.len() == 1 => self.val(&args[0])?,
            // テイラー多項式 `@taylor(f, x, a, n)`・`@taylor(f, (x, y), (a, b), n)`
            Expr::Op { op, args } if op == "taylor" => Val::S(self.taylor(args)?),
            // フーリエ級数の部分和 `@fourier(f, N)`・`@fourier(f, N, P)`（文書 4 の E0）
            Expr::Op { op, args } if op == "fourier" => Val::S(self.fourier(args)?),
            // 分野ごとの見方の命令 fit(P, ax+b)・f ⊛ g・@prob(…) など（文書 25。表は views::CALLS）
            Expr::Op { op, args } if crate::views::has(op) => crate::views::call(self, op, args)?,
            // 変数を束縛する命令 @upint(x, a, b) f・@lebint(…)（文書 28。引数は [変数, 頭の引数…, 中身]）
            Expr::Binder { op, var, args, body } if crate::views::BINDERS.contains(&op.as_str()) || crate::discrete::is_name(op) => {
                let all: Vec<Expr> = std::iter::once(Expr::Var(var.clone())).chain(args.iter().cloned()).chain(std::iter::once((**body).clone())).collect();
                crate::views::call(self, op, &all)?
            }
            // 引数の名前での偏微分の値 S_u(a, b)
            Expr::Op { op, args } if op == crate::parser::INDEXED => {
                let [Expr::Var(name), Expr::Var(by), at @ ..] = args.as_slice() else { return Err("内部エラー: 番号つきの呼び出しの形".into()) };
                if let ("m", None, [t]) = (name.as_str(), self.defs.get(name), at) {
                    return Ok(Val::S(crate::views::matrix_functions::named_value(self, &format!("m_{by}"), t)?));
                }
                let k = match self.defs.get(name) {
                    Some(Def::Function { args, .. }) => args.iter().position(|a| a == by),
                    _ => None,
                };
                let (Some(k), Some(Val::Fn { arity, body })) = (k, self.def_value(name)?) else { return Err(format!("{name}_(…) の添字はまだ使えません")) };
                let mut at = at.iter().map(|a| self.scalar(a)).collect::<Result<Vec<_>, _>>()?;
                if let [Expr::Tuple(items)] = at.as_slice() {
                    at = items.clone();
                }
                if at.len() != arity {
                    return Err(format!("{name}_{by} の引数は {arity} 個です（{} 個あります）", at.len()));
                }
                let d = |e: &Expr| crate::diff::diff_n_marked(e, &arg_name(k), 1);
                let d = if let Expr::Tuple(v) = &body { Expr::Tuple(v.iter().map(d).collect::<Result<Vec<_>, _>>()?) } else { d(&body)? };
                Val::S(apply_body(&d, &at))
            }
            Expr::Op { op, args } if op == "compose" => {
                if args.len() != 2 {
                    return Err("合成 ∘ の両側に 1 つずつ書いてください".into());
                }
                let (f, g) = (self.val(&args[0])?, self.val(&args[1])?);
                match (f, g) {
                    (Val::Fn { arity: 1, body: fb }, Val::Fn { arity, body: gb }) => {
                        Val::Fn { arity, body: apply_body(&fb, &[gb]) }
                    }
                    (Val::Fn { arity, body: fb }, Val::Fn { arity: ga, body: Expr::Tuple(items) }) if items.len() == arity => {
                        Val::Fn { arity: ga, body: apply_body(&fb, &items) }
                    }
                    (Val::Fn { .. }, Val::Fn { .. }) => return Err("合成 f ∘ g では、g の値の数と f の引数の数をそろえてください".into()),
                    // 成分ごとの積 A ∘ B（文書 37 の LN1）
                    (Val::S(a), Val::S(b)) if Mat::of(&a).is_some() && Mat::of(&b).is_some() => {
                        let (Some(a), Some(b)) = (Mat::of(&a), Mat::of(&b)) else { return Err("内部エラー: 成分ごとの積の形".into()) };
                        Val::S(crate::views::matrix_language::entrywise(&a, &b)?.into_expr())
                    }
                    _ => return Err("∘ の両側には関数を書いてください".into()),
                }
            }
            // 交点 `@meet`（L1・L7）: 曲線は 2 点の直線か等式 `x² + y² = 1`（左辺 − 右辺にして渡す）。円・2 次曲線との交点は 2 つの点のリスト。
            // 軌跡の行は、交点の選び方ごとに `meet+`・`meet-` に置き換えて、1 つの点にする（locus.rs）
            Expr::Op { op, args } if (op == "meet" && !matches!(self.def_value(op)?, Some(Val::Fn { .. }))) || geometry::meet_sign(op).is_some() => {
                let args = args
                    .iter()
                    .map(|a| match a {
                        Expr::Op { op: r, args: s } if r == "rel:=" && s.len() == 2 => {
                            self.scalar(&Expr::Bin(BinOp::Sub, Box::new(s[0].clone()), Box::new(s[1].clone())))
                        }
                        Expr::Op { op: r, .. } if r.starts_with("rel:") => Err("@meet の曲線は、等式（x^2 + y^2 = 1 など）で書いてください".into()),
                        a => self.scalar(a),
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                Val::S(geometry::meet_with(&args, geometry::meet_sign(op))?)
            }
            // 上限・下限・最大・最小 `@supof(S)` など（文書 13 の PO0）: 実数の集合は数、平面は点。最大・最小が無ければ誤り
            Expr::Op { op, args } if crate::parser::ORDER_VALUES.contains(&op.as_str()) => {
                return self.extent(op, args);
            }
            // 双曲幾何の値 `@hdist(p, q)`・`@hangle(a, b, c)`（文書 3 の Y0）。点は複素数か組 (x, y)。
            // 同じ名前の関数を利用者が定義していれば、そちらを使う
            Expr::Op { op, args } if crate::hyperbolic::VALUE_NAMES.contains(&op.as_str()) => {
                if let Some(Val::Fn { arity, body }) = self.def_value(op)? {
                    let args = args.iter().map(|a| self.scalar(a)).collect::<Result<Vec<_>, _>>()?;
                    return Ok(Val::S(self.apply(op, arity, &body, args)?));
                }
                let args = args.iter().map(|a| self.scalar(a).map(crate::hyperbolic::complex_point)).collect::<Result<Vec<_>, _>>()?;
                Val::S(crate::hyperbolic::expand_value(op, &args, |e| self.constant_value(e))?)
            }
            Expr::Op { op, .. } if crate::hyperbolic::LINE_NAMES.contains(&op.as_str()) => {
                return Err(format!("@{op}（双曲幾何の描く行）は、1 行にそれだけを書いてください（式の中では @hdist・@hangle が使えます）"))
            }
            // 図形の関数 `@mid(A, B)` など（L1）と、3 つの点のなす角 `@angle(A, P, B)`（∠APB）。
            // 同じ名前の関数を利用者が定義していれば、そちらを使う
            Expr::Op { op, args } if op == "lk" => Val::S(Expr::Num(crate::tube::link_value(args, self.params)? as f64)),
            Expr::Op { op, args } if geometry::is_name(op) || (op == "angle" && args.len() == 3) => {
                if let Some(Val::Fn { arity, body }) = self.def_value(op)? {
                    let args = args.iter().map(|a| self.scalar(a)).collect::<Result<Vec<_>, _>>()?;
                    return Ok(Val::S(self.apply(op, arity, &body, args)?));
                }
                let args = args.iter().map(|a| self.scalar(a)).collect::<Result<Vec<_>, _>>()?;
                Val::S(geometry::call(op, &args)?)
            }
            Expr::Op { op, args } if matches!(op.as_str(), "det" | "tr" | "inv" | "transpose" | "norm" | "dot" | "angle") => {
                match self.long_matrix(op, args)? {
                    Some(v) => Val::S(v),
                    None => Val::S(self.matrix_op(op, args)?),
                }
            }
            // det A (…): 括弧の中が数なら det(A)·(…)、行列なら det(A(…))（定義の途中で、まだどちらか分からなかった行。文書 37 の LN9）
            Expr::Op { op, args } if op == "detby" => {
                let [Expr::Text(what), a, b] = args.as_slice() else { return Err("内部エラー: 行列式の形".into()) };
                let times = |a: Expr| Expr::Bin(BinOp::Mul, Box::new(a), Box::new(b.clone()));
                let of = |a: Expr| Expr::Op { op: what.clone(), args: vec![a] };
                let matrix = Mat::of(&self.scalar(b)?).is_some();
                return self.val(&if matrix { of(times(a.clone())) } else { times(of(a.clone())) });
            }
            Expr::Op { op, args } if op == "dim" || op == "rank" => match self.long_matrix(op, args)? {
                Some(v) => Val::S(v),
                None => Val::S(Expr::Num(self.dimension(op, args)? as f64)),
            },
            Expr::Op { op, .. } if op == "eig" => {
                return Err("@eig(A)（固有値・固有空間）は、1 行にそれだけを書いてください（決まった固有値 λ の固有空間は @ker(A − λI)）".into())
            }
            Expr::Op { op, .. } if matches!(op.as_str(), "diagonalize" | "jordan") => {
                return Err(format!("@{op}（対角化・ジョルダン標準形）は、1 行にそれだけを書いてください"))
            }
            Expr::Op { op, .. } if matches!(op.as_str(), "ker" | "im") => {
                return Err(format!("@{op}(A) は、1 行にそれだけを書いてください（式の中では @dim(@{op}(A)) の形で使えます）"))
            }
            Expr::Op { op, .. } if op == "span" => {
                return Err("span{…}（張る空間）は、1 行にそれだけを書いてください（式の中では dim span{…} の形で使えます）".into())
            }
            // 文書 21 の RD14（D19〜D23）: ⊗・⊕・⊗ の累乗・部分集合を動く和・deg・□・上極限・下極限・⨁・⨂
            Expr::Op { op, args } if symbols::is_op(op) => Val::S(self.symbol_op(op, args)?),
            Expr::Binder { op, var, args, body } if symbols::is_binder(op) => Val::S(self.symbol_binder(op, var, args, body)?),
            Expr::Op { op, .. } => return Err(format!("@{op} はまだ使えません")),
            Expr::Binder { op, .. } => return Err(format!("@{op} はまだ使えません")),
            Expr::Matrix { rows, cols, items: written } => {
                let items = match self.slow_items(written) {
                    Some(v) => v?,
                    None => written.iter().map(|a| self.scalar(a)).collect::<Result<Vec<_>, _>>()?,
                };
                Val::S(crate::views::matrix_words::blocks(*rows, *cols, written, items)?.into_expr())
            }
            Expr::Index { name, index } if self.defs.seq(name).is_some() => Val::S(self.term(name, index)?),
            Expr::Index { name, index } => match self.def_value(name)? {
                Some(Val::S(v)) if Mat::of(&v).is_some() => Val::S(self.component(name, &v, index)?),
                Some(Val::S(Expr::List(items, ..))) => Val::S(list_item(name, &items, self.integer(index, &format!("{name} の番号"))?)?),
                // 偏微分の添字 f_x・f_{yx}（文書 21 の RD4。数列は上の腕、ベクトル・行列の成分はその上）
                value if crate::equation::coord_index(name).is_none() && partial_subscript(index).is_some() => {
                    let vars = partial_subscript(index).unwrap_or_default();
                    let d = self.partial_of_name(name, value, &vars)?;
                    let sub: String = vars.concat();
                    crate::ellipsis::record_note(format!(r"{name}_{{{sub}}}\ \text{{を偏微分}}\ {}\ \text{{と読みました}}", partial_tex(name, &vars)));
                    Val::S(d)
                }
                None if matches!(name.as_str(), "I" | "E" | "O") && self.undefined_name(name) => {
                    match crate::views::matrix_words::indexed(name, index, &mut |k| self.integer(k, &format!("{name} の大きさ"))) {
                        Some(m) => Val::S(m?),
                        None => return Err(format!("{name}_(…) の添字: {name} が定義されていません（単位行列は I_n、零行列は O_n・O_{{m,n}} と書きます）")),
                    }
                }
                // 番号の付いた名前を 1 つずつ決めた並び M_1 = …, M_2 = … の M_j（文書 37 の LN1）
                // 数の係数 c_{-1} = 2・c_0 = 1（スライダー）も。番号の無い c のスライダーが別にあってもよい
                None if (self.undefined_name(name) || self.params.contains_key(name)) && self.numbered(name, index)?.is_some() => match self.numbered(name, index)? {
                    Some(one) => return self.val(&Expr::Var(one)),
                    None => return Err("内部エラー: 番号の付いた名前".into()),
                },
                // 決めていない名前の添字（数列の項 a_n など）: 何を定義すればよいかを言う（文書 21 の RD4。前は「添字はまだ使えません」）
                None if self.undefined_name(name) => {
                    return Err(format!("{name}_(…) の添字: {name} が定義されていません（数列なら {name}_(n) = … の行、ベクトル・行列なら {name} = … の行を足してください）{}", crate::complex_rows::guidance(name, self.defs)))
                }
                _ => return Err(format!("{name}_(…) の添字はまだ使えません")),
            },
            // 決めていない名前のプライム f'(x)・f^{(3)}(x)（文書 21 の RD4）: 名前の誤りにして、画面が「f(x) の定義を追加」を出す
            Expr::Prime { name, .. } if crate::equation::coord_index(name).is_none() && self.undefined_name(name) => {
                return Err(format!("変数 '{name}' はここでは使えません"))
            }
            Expr::Prime { name, order } => return Err(format!("{name}{} はまだ使えません", "'".repeat(*order as usize))),
        })
    }

    /// 番号 `index` の付いた名前 `M2` を、行 `M_2=…` で決めてあれば、その名前。番号が決まらない・決めていない番号なら None
    fn numbered(&mut self, name: &str, index: &Expr) -> Result<Option<String>, String> {
        if self.defs.get(&format!("{name}1")).is_none() && self.defs.get(&format!("{name}0")).is_none() && self.defs.get(&format!("{name}2")).is_none() && !has_numbered(name, self.params) {
            return Ok(None);
        }
        let k = match self.integer(index, &format!("{name} の番号")) {
            Ok(k) => k,
            // 値で決めた項（スライダー）だけの a_(n+1): 数列 a を決める行の案内のほうへ
            Err(_) if ["0", "1", "2"].iter().all(|k| self.defs.get(&format!("{name}{k}")).is_none()) => return Ok(None),
            Err(e) => return Err(e),
        };
        let one = term_name(name, k);
        if self.params.contains_key(&one) {
            note_param(&one);
            return Ok(Some(one));
        }
        if self.defs.get(&one).is_none() {
            return Err(format!("{name}_{k} を決めた行がありません（{name}_{k} = … の行を足してください）"));
        }
        Ok(Some(one))
    }

    /// ベクトル・行列の値（そうでなければ、演算子の名前を入れたエラー）
    fn mat(&mut self, e: &Expr, what: &str) -> Result<Mat, String> {
        let v = self.scalar(e)?;
        Mat::of(&v).ok_or_else(|| format!("{what} には行列・ベクトルを書いてください"))
    }

    /// 行列・ベクトルの関数の形の演算子（@det・@tr・@inv・@transpose・@norm・@dot・@angle）
    fn matrix_op(&mut self, op: &str, args: &[Expr]) -> Result<Expr, String> {
        let what = format!("@{op}");
        let want = if matches!(op, "dot" | "angle") { 2 } else { 1 };
        if args.len() != want {
            return Err(format!("{what} の引数は {want} 個です（{} 個あります）", args.len()));
        }
        Ok(match op {
            "det" => match self.scalar(&args[0])? {
                // 1 × 1（スカラー）の行列式は、その数
                v => match Mat::of(&v) {
                    Some(m) => m.det()?,
                    None => {
                        units::unsized_value(&v)?;
                        v
                    }
                },
            },
            "tr" => {
                // 1 × 1（スカラー）のトレースは、その数（行 × 列の積 BA など）
                let v = match self.scalar(&args[0]) {
                    // 固有値 0 があって log M が無い tr(M log M) は、0 log 0 = 0 と約束した値
                    Err(e) => return crate::views::tensor_uses::entropy::trace_log(self, &args[0]).ok_or(e),
                    v => v?,
                };
                let Some(m) = Mat::of(&v) else {
                    if matches!(v, Expr::List(..)) {
                        return Err(format!("{what} には行列・ベクトルを書いてください"));
                    }
                    units::unsized_value(&v)?;
                    return Ok(v);
                };
                let diagonal: Vec<Expr> = (0..m.rows.min(m.cols)).map(|k| m.at(k, k).clone()).collect();
                match (m.rows == m.cols).then(|| self.real_values(&diagonal)).flatten() {
                    Some(v) => Expr::Num(crate::accurate::sum(&v)),
                    None => m.trace()?,
                }
            }
            "inv" => self.mat(&args[0], &what)?.inverse()?.into_expr(),
            "transpose" => self.mat(&args[0], &what)?.transpose().into_expr(),
            "norm" => {
                let v = self.scalar(&args[0])?;
                // 数の ‖x‖ は |x|（文書 28 の RL3）。決めていないベクトルの名前は、今までどおり誤り
                if Mat::of(&v).is_none() && !matches!(v, Expr::List(..)) && !matches!(&v, Expr::Var(n) if n.starts_with("vec_")) {
                    units::unsized_value(&v)?;
                    return Ok(Expr::Call(Func::Abs, vec![v]));
                }
                let m = Mat::of(&v).ok_or_else(|| format!("{what} には行列・ベクトルを書いてください"))?;
                if m.cols != 1 {
                    // 行列の ‖A‖ は作用素ノルム（文書 33 の TS3）。‖Av‖ の v を数とみなした行列ではない
                    given::not_a_scaled_matrix(&args[0], &m.items, self.params)?;
                    return Ok(crate::views::subspaces::values::operator_norm(self, &m));
                }
                self.accurate_norm(&m.items)
            }
            _ => {
                let (u, v) = (self.mat(&args[0], &what)?, self.mat(&args[1], &what)?);
                if u.cols != 1 || v.cols != 1 {
                    return Err(format!("{what} にはベクトルを 2 つ書いてください"));
                }
                let d = match (u.items.len() == v.items.len()).then(|| self.real_values(&u.items).zip(self.real_values(&v.items))).flatten() {
                    Some((a, b)) => Expr::Num(crate::accurate::dot(&a, &b)),
                    None => {
                        // 複素数の成分: 後ろを共役にする（関数の内積 ∫ f ḡ と同じ。‖v‖² = ⟨v,v⟩）
                        let complex = |m: &Mat| m.items.iter().any(|e| crate::parser::uses_i(e) || self.params.iter().any(|(n, z)| z.im != 0.0 && e.uses_var(n)));
                        if op == "dot" && (complex(&u) || complex(&v)) {
                            if args[0] != args[1] {
                                add_note("⟨u, v⟩ は、後ろの成分を共役にして掛けた和（複素数の内積）と読みました");
                            }
                            let turned: Vec<Expr> = v.items.iter().map(|e| Expr::Call(crate::functions::Func::Conj, vec![e.clone()])).collect();
                            linalg::dot(&u.items, &turned)?
                        } else {
                            linalg::dot(&u.items, &v.items)?
                        }
                    }
                };
                if op == "dot" {
                    d
                } else {
                    // なす角 arccos(u · v / (|u| |v|))
                    let den = crate::diff::mul(norm(&u.items), norm(&v.items));
                    Expr::Call(crate::functions::Func::Acos, vec![crate::diff::div(d, den)])
                }
            }
        })
    }

    /// 階数 `@rank(A)` と、次元 `@dim(@ker(A))`・`@dim(Im(A))`。成分を数にして、掃き出しで求める
    fn dimension(&mut self, op: &str, args: &[Expr]) -> Result<usize, String> {
        let [arg] = args else { return Err(format!("@{op} の引数は 1 個です")) };
        // dim span{v₁, …}・rank span{…}: 列が v_i の行列の階数（文書 23 の ST4・D11）
        if let Expr::Op { op: o, args: vs } = arg {
            if o == "span" {
                let m = self.span_columns(vs)?;
                let Some(a) = crate::linalg::Matrix::from_items(m.rows, m.cols, &m.items, self.params) else {
                    return Err(crate::eval::only_numbers(&m.items, self.params, || "span{…} のベクトルの成分は、数とパラメータだけで書いてください".into()));
                };
                return Ok(a.rank());
            }
        }
        let (kind, inner) = match (op, arg) {
            ("rank", a) => ("rank", a),
            (_, Expr::Op { op: o, args: a }) if (o == "ker" || o == "im") && a.len() == 1 => (o.as_str(), &a[0]),
            (_, Expr::Call(crate::functions::Func::Im, a)) if a.len() == 1 => ("im", &a[0]),
            // dim A（行列そのもの）: 何の次元かが決まらないので、書き方を案内する
            (_, Expr::Var(n)) => {
                return Err(format!(
                    "dim の中が {n} だけです。零空間の次元なら dim ker {n}、像の次元なら dim Im {n}（= rank {n}）と書いてください"
                ))
            }
            _ => return Err("dim の中を ker A か Im A にしてください（dim ker A・dim Im A の形で使います）".into()),
        };
        let m = self.mat(inner, &format!("@{op}"))?;
        // 成分の式が有理数の計算なら、正確に掃き出す（`1/3` を f64 の有限小数にしない。#350）
        let Some(a) = crate::linalg::Matrix::from_items(m.rows, m.cols, &m.items, self.params) else {
            return Err(crate::eval::only_numbers(&m.items, self.params, || "階数・次元を求める行列の成分は、数とパラメータだけで書いてください".into()));
        };
        let rank = a.rank();
        Ok(if kind == "ker" { m.cols - rank } else { rank })
    }

    /// `@span(v₁, …, v_k)` の列が v_i の行列（文書 23 の ST4・D11）。v_i は組・列ベクトル・行ベクトル・ベクトルの名前で、成分の数がそろうこと
    fn span_columns(&mut self, args: &[Expr]) -> Result<Mat, String> {
        if args.is_empty() {
            return Err("span{…} の中に、ベクトルを書いてください".into());
        }
        let mut columns: Vec<Vec<Expr>> = Vec::with_capacity(args.len());
        for a in args {
            let v = self.scalar(a)?;
            let Some(m) = Mat::of(&v).filter(|m| m.rows == 1 || m.cols == 1) else {
                return Err("span{…} の中には、(1, 0, 1) のようなベクトルを並べてください（行列 A の列が張る空間は Im A）".into());
            };
            columns.push(m.items);
        }
        let n = columns[0].len();
        if columns.iter().any(|c| c.len() != n) {
            return Err("span{…} のベクトルの成分の数がそろっていません".into());
        }
        let items = (0..n).flat_map(|i| columns.iter().map(move |c| c[i].clone())).collect();
        Ok(Mat { rows: n, cols: args.len(), items })
    }

    /// 数列の添字は整数に評価できる式。必要な項と初項だけを参照する。
    fn term(&mut self, name: &str, index: &Expr) -> Result<Expr, String> {
        if self.probing_limit && uses_internal_var(index, None) {
            return Err(LIMIT_INDEX_SAMPLE.into());
        }
        let k = self.integer(index, &format!("{name} の添字"))?;
        let value = self.term_value(name, k)?;
        self.keeps_digits(name, k, &value)?;
        Ok(value)
    }

    /// 漸化式の遠い項が、初項の丸めほどの違い（相対 2⁻⁵⁰）で変わってしまう（$a_{n+1} = 4a_n(1 - a_n)$ の $a_{100}$）なら誤り。
    /// 数の初項を少し変えた同じ計算と比べる。初項が全部整数なら見ない（コラッツの偶奇のように、整数であることを使う規則がある）
    fn keeps_digits(&mut self, name: &str, k: i64, value: &Expr) -> Result<(), String> {
        const FAR: i64 = 30;
        // marching.rs の道は、自分で確かめている
        if k <= FAR || k > marching::ALONG || self.term_evaluation.is_some() || self.limit_sample_depth > 0 || !self.defs.seq(name).is_some_and(|s| s.rules.iter().any(|r| r.recursive)) {
            return Ok(());
        }
        let Expr::Num(v) = value else { return Ok(()) };
        if self.nudged.is_none() {
            let mut params = self.params.clone();
            let mut moved = false;
            for (n, c) in params.iter_mut() {
                if initial_index(name, n).is_some() && c.re.fract() != 0.0 {
                    c.re *= 1.0 + 2f64.powi(-50);
                    moved = true;
                }
            }
            self.nudged = Some((name.to_string(), moved.then_some(params), HashMap::new()));
        }
        let Some((of, Some(params), memo)) = self.nudged.take() else { return Ok(()) };
        if of != name {
            self.nudged = Some((of, Some(params), memo));
            return Ok(());
        }
        let (other, memo) = {
            let mut x = Expander::new(self.defs, &params);
            x.memo = memo;
            (x.term_value(name, k), std::mem::take(&mut x.memo))
        };
        self.nudged = Some((of, Some(params), memo));
        match other {
            Ok(Expr::Num(w)) if v.is_finite() && !((w - v).abs() <= 1e-5 * v.abs().max(w.abs()).max(1e-9)) => Err(format!(
                "{name}_{k} は、初項の丸め（10⁻¹⁵ ほどの違い）で値が変わってしまうので、数値では決められません"
            )),
            _ => Ok(()),
        }
    }

    fn term_value(&mut self, name: &str, k: i64) -> Result<Expr, String> {
        note_used(name);
        let param = term_name(name, k);
        if self.params.contains_key(&param) {
            note_param(&param);
            return Ok(Expr::Var(param));
        }
        if let Some(start) = self.defs.coordinate_start(name, k) {
            let start = start.clone();
            return if uses_coordinates(&start) { Ok(start) } else { self.scalar(&start) };
        }
        let key = (name.to_owned(), k);
        if let Some(value) = self.memo.get(&key) {
            // 記号のまま残る項の連なりの深さ（[`MAX_SYMBOLIC_TERM_DEPTH`]）
            self.term_hit_depth = self.term_hit_depth.max(self.term_depth.get(&key).copied().unwrap_or(0));
            return Ok(value.clone());
        }
        if let Some(evaluation) = &mut self.term_evaluation {
            // 展開の途中で必要になった項を積み、先にその項の値を求めてから再開する。
            if matches!(evaluation, TermEvaluation::Running) {
                *evaluation = TermEvaluation::Needs(key);
            }
            return Err("数列の項を計算中".into());
        }
        self.resolve_term(key)
    }

    fn term_body(&self, (name, k): &TermKey, root: &TermKey) -> Result<Expr, String> {
        let missing = |i| format!("変数 '{name}{i}' はここでは使えません（初項 {name}_{i} を定義してください）");
        let Some(seq) = self.defs.seq(name) else { return Err(format!("{name} の数列は定義されていません")) };
        let Some((rule, n)) = seq.rules.iter().find_map(|rule| rule.index.parameter(*k).map(|n| (rule, n))) else {
            return Err(if *k >= 0 { missing(*k) } else { format!("{name} の添字 {k} に対応する定義がありません") });
        };
        if rule.recursive {
            if rule.has_cases {
                if *k < 0 {
                    return Err(missing(0));
                }
            } else if let Some(first) = self.defs.first_known_term(name, self.params) {
                if *k < 0 || (*k < first && (root.0 != *name || root.1 >= first)) {
                    // 0 番より前まで戻ったのなら、足りないのは、決まっている初項に続く番号
                    let next = || (first..).find(|i| !self.params.contains_key(&term_name(name, *i)) && self.defs.coordinate_start(name, *i).is_none());
                    return Err(missing(if *k < 0 && first >= 0 { next().unwrap_or(0) } else { (*k).max(0) }));
                }
            } else if *k < 0 || (*k == 0 && root.0 == *name && root.1 > 0 && rule.index.step.unsigned_abs() == 1) {
                return Err(missing(i64::from(root.0 == *name && root.1 > 0 && rule.index.step.unsigned_abs() == 1)));
            }
        }
        let body = rule.body.substitute(&|v| (v == rule.index.var).then_some(Expr::Num(n as f64)));
        // 0 で割る番号の項は決まらない。∞ として計算を続けると、$(1+\frac1m)^m$ の m = 0 が ∞⁰ = 1、$e^{-1/m}$ が 0 と、値があるように見える
        Ok(if divides_by_zero(&body) { Expr::Num(f64::NAN) } else { body })
    }

    /// 成分が全部実数の組・行列なら、成分を数にしたもの
    fn numeric_items(&self, e: &Expr) -> Option<Expr> {
        let number = |e: &Expr| self.numeric_value(e).filter(|v| v.im == 0.0).map(|v| Expr::Num(v.re));
        match e {
            Expr::Tuple(v) => Some(Expr::Tuple(v.iter().map(number).collect::<Option<_>>()?)),
            Expr::Matrix { rows, cols, items } => Some(Expr::Matrix { rows: *rows, cols: *cols, items: items.iter().map(number).collect::<Option<_>>()? }),
            _ => None,
        }
    }

    /// 番号 `var` が行列のべき・点の漸化式の番号で、式のままでは成分に分けられない極限 $\lim_{n\to\infty}A^nv$・級数 $\sum_{n=0}^{\infty}A^n$ を、
    /// 番号に数を入れた値の並びから求める（文書 33 の TI10）。`at` は極限の行き先か、級数の初めの番号。その形でなければ None
    fn matrix_tail(&mut self, sum: bool, var: &str, at: Option<&Expr>, body: &Expr) -> Result<Option<Expr>, String> {
        /// 級数の項の数・極限の番号の上限（2 のべき）
        const TERMS: i64 = 4000;
        const DOUBLINGS: u32 = 40;
        const TINY: f64 = 1e-14;
        let Some(at) = at else { return Ok(None) };
        if !sum && at.infinity_sign() != Some(1) {
            return Ok(None);
        }
        // 中身の形を見るだけなので、その間に付いた注は捨てる
        let notes = NOTES.with(|n| n.borrow().clone());
        let shown = self.scalar(body);
        NOTES.set(notes);
        match shown {
            // 成分に分かれるベクトルの級数 Σ (1/2ⁿ, 1/3ⁿ) は、成分ごと
            Ok(Expr::Tuple(items)) if sum => {
                let ends = [at.clone(), Expr::Num(f64::INFINITY)];
                return Ok(Some(Expr::Tuple(items.iter().map(|e| self.sum_or_prod(true, var, &ends, e)).collect::<Result<_, _>>()?)));
            }
            Ok(Expr::Tuple(_)) => return Ok(None),
            Ok(e) if !has_vector_or_matrix(&e) => return Ok(None),
            _ => {}
        }
        let from = if sum { self.integer(at, "Σ の範囲")? } else { 1 };
        let shape = |e: &Expr| match e {
            Expr::Tuple(v) => Some((v.len(), 1, v.clone())),
            Expr::Matrix { rows, cols, items } => Some((*rows, *cols, items.clone())),
            _ => None,
        };
        let term = |x: &mut Self, k: i64| -> Option<(usize, usize, Vec<f64>)> {
            let e = x.scalar(&body.substitute(&|n: &str| (n == var).then_some(Expr::Num(k as f64)))).ok()?;
            let (rows, cols, items) = shape(&x.numeric_items(&e)?)?;
            Some((rows, cols, items.iter().map(|i| if let Expr::Num(v) = i { *v } else { f64::NAN }).collect()))
        };
        let Some((rows, cols, first)) = term(self, from.max(1)) else { return Ok(None) };
        let size = |v: &[f64]| v.iter().fold(0.0f64, |m, x| if x.is_nan() { f64::NAN } else { m.max(x.abs()) });
        let apart = |a: &[f64], b: &[f64]| size(&a.iter().zip(b).map(|(a, b)| a - b).collect::<Vec<_>>());
        mark_numeric();
        let found = if sum {
            let mut total = vec![crate::accurate::Sum::default(); first.len()];
            let mut small = 0;
            let mut found = None;
            for k in from..from + TERMS {
                let Some((_, _, v)) = term(self, k) else { return Ok(None) };
                v.iter().zip(&mut total).for_each(|(v, t)| t.add(*v));
                let now: Vec<f64> = total.iter().map(crate::accurate::Sum::value).collect();
                small = if size(&v) <= 1e-17 * (1.0 + size(&now)) { small + 1 } else { 0 };
                if !(size(&now) < 1e100) {
                    break;
                }
                if small == 3 {
                    found = Some(now);
                    break;
                }
            }
            found
        } else {
            let mut last = first;
            let mut found = None;
            for j in 1..=DOUBLINGS {
                let k = 1i64 << j;
                let (Some((_, _, v)), Some((_, _, next))) = (term(self, k), term(self, k + 1)) else { return Ok(None) };
                let scale = TINY * (1.0 + size(&v));
                if !(size(&v) < 1e100) {
                    break;
                }
                if apart(&v, &last) <= scale && apart(&v, &next) <= scale {
                    // 0 に近づく成分は 0
                    found = Some(v.iter().map(|x| if x.abs() <= TINY { 0.0 } else { *x }).collect());
                    break;
                }
                last = v;
            }
            found
        };
        let Some(v) = found else {
            return Err(format!("{}の極限が見つかりません（収束しないようです）", if sum { "行列・ベクトルの級数" } else { "行列・ベクトル" }));
        };
        let items: Vec<Expr> = v.into_iter().map(|v| Expr::Num(v)).collect();
        Ok(Some(if cols == 1 { Expr::Tuple(items) } else { Expr::Matrix { rows, cols, items } }))
    }

    fn resolve_term(&mut self, root: TermKey) -> Result<Expr, String> {
        if root.1 > marching::ALONG {
            if let Some(far) = self.far_term(&root) {
                return far;
            }
        }
        self.resolve_term_along(root)
    }

    /// 要る項を後ろから積んで求める
    fn resolve_term_along(&mut self, root: TermKey) -> Result<Expr, String> {
        const MAX_SEQUENCE_TERMS: usize = 10_000;
        let body = self.term_body(&root, &root)?;
        let mut active = HashSet::from([root.clone()]);
        let mut frames = vec![(root.clone(), body)];
        let mut work = 1;
        let stack_len = self.stack.len();
        let int_depth = self.int_depth;
        while let Some((_, body)) = frames.last() {
            self.term_evaluation = Some(TermEvaluation::Running);
            self.term_hit_depth = 0;
            let result = self.scalar(body);
            let evaluation = self.term_evaluation.take();
            self.stack.truncate(stack_len);
            self.int_depth = int_depth;
            if let Some(TermEvaluation::Needs(key)) = evaluation {
                if !active.insert(key.clone()) {
                    return Err(format!("数列の参照が循環しています（{}_{}）", key.0, key.1));
                }
                if work == MAX_SEQUENCE_TERMS {
                    return Err(format!("数列の計算に必要な項が多すぎます（{MAX_SEQUENCE_TERMS} 項まで）"));
                }
                // 遠い項を順に求めている間（根も遠い）は、手前の項はもう覚えてあるので、そのまま積む
                if key.1 > marching::ALONG && root.1 <= marching::ALONG {
                    if let Some(far) = self.far_term(&key) {
                        far?;
                        active.remove(&key);
                        continue;
                    }
                }
                let body = self.term_body(&key, &root)?;
                frames.push((key, body));
                work += 1;
                continue;
            }
            let e = result?;
            let mut depth = 0;
            let value = match self.numeric_value(&e) {
                Some(v) if v.im == 0.0 || crate::eval::as_real(v).is_finite() => Expr::Num(v.re),
                Some(v) if v.re.is_finite() && v.im.is_finite() => {
                    let imaginary = Expr::Bin(BinOp::Mul, Box::new(Expr::Num(v.im)), Box::new(Expr::Const(crate::parser::Constant::I)));
                    Expr::Bin(BinOp::Add, Box::new(Expr::Num(v.re)), Box::new(imaginary))
                }
                Some(_) => Expr::Num(f64::NAN),
                // ベクトル・行列の項は、成分ごとの数
                None if self.numeric_items(&e).is_some() => self.numeric_items(&e).unwrap_or(e),
                None => {
                    // 座標・媒介変数を含む項は、前の項の式を入れ子にして深くなる（z₁₀₀₀ の式の木は深さが数千になり、
                    // 後の段の再帰でスタックがあふれる。文書 3 の F0）
                    depth = self.term_hit_depth + 1;
                    if depth > MAX_SYMBOLIC_TERM_DEPTH {
                        return Err(format!("添字が大きすぎます（{MAX_SYMBOLIC_TERM_DEPTH} まで。くり返しの図は escape を使ってください）"));
                    }
                    e
                }
            };
            if value.node_count() > MAX_NODES {
                return Err(format!("{} の項の式が大きくなりすぎます（添字を小さくしてください）", root.0));
            }
            let (key, _) = frames.pop().unwrap();
            active.remove(&key);
            self.term_depth.insert(key.clone(), depth);
            self.memo.insert(key, value);
        }
        Ok(self.memo[&root].clone())
    }
    /// 成分の取り出し `v_(2)`・`A_(1, 2)`（番号は 1 から）
    fn component(&mut self, name: &str, value: &Expr, index: &Expr) -> Result<Expr, String> {
        let Some(m) = Mat::of(value) else { return Err(format!("{name} はベクトル・行列ではありません")) };
        let what = format!("{name} の添字");
        let (i, j) = match index {
            Expr::Tuple(ix) if ix.len() == 2 => (self.integer(&ix[0], &what)?, self.integer(&ix[1], &what)?),
            Expr::Tuple(_) => return Err(format!("{name} の添字は 1 つか 2 つにしてください")),
            k if m.cols == 1 => (self.integer(k, &what)?, 1),
            k if m.rows == 1 => (1, self.integer(k, &what)?),
            // 行列の A_{ii}・A_{ij} は、行と列の番号を並べた字（文書 33 の TS6。Σ A_{ii} = tr A）
            Expr::Bin(BinOp::Mul, a, b) => (self.integer(a, &what)?, self.integer(b, &what)?),
            _ => return Err(format!("行列 {name} の成分は {name}_(1, 2) のように、行と列の番号で書いてください")),
        };
        if i < 1 || j < 1 || i as usize > m.rows || j as usize > m.cols {
            // 番号 1 つで書いた成分 w_{i+1} は、番号だけを言う
            let which = if m.cols == 1 && !matches!(index, Expr::Tuple(_)) { format!("{i} 番目の") } else { format!("({i}, {j}) ") };
            return Err(format!("{name} は{}なので、{which}成分はありません", m.describe()));
        }
        Ok(m.at(i as usize - 1, j as usize - 1).clone())
    }

    /// `v_1`（字句では変数 `v1`）: v がベクトルとして定義されていて、`v1` という名前のパラメータ・座標が無ければ、1 つ目の成分
    fn component_var(&mut self, name: &str) -> Result<Option<Expr>, String> {
        let Some((head, digits)) = split_subscript(name) else { return Ok(None) };
        // 数列の項 a₂₀（字句では変数 a20）: 同じ名前のパラメータ（初項）が無ければ、項
        if self.defs.seq(head).is_some() && !self.params.contains_key(name) && crate::equation::coord_index(name).is_none() {
            let k: f64 = digits.parse().map_err(|_| format!("{name} の添字を読めません"))?;
            return self.term(head, &Expr::Num(k)).map(Some);
        }
        if self.params.contains_key(name) || crate::equation::coord_index(name).is_some() || self.defs.get(head).is_none() {
            return Ok(None);
        }
        // $N(t)=N_0e^{-\lambda t}$・$P(t)=P_0+t$ の右辺の N_0 は、N の成分ではなく、別の数（初めの値）
        if self.stack.iter().any(|n| n == head) {
            return Ok(None);
        }
        let Some(Val::S(v)) = self.def_value(head)? else { return Ok(None) };
        // 並びの項 L_1・P_1（文書 25 の FV2）
        if let Expr::List(items, ..) = &v {
            return list_item(head, items, digits.parse().map_err(|_| format!("{name} の添字を読めません"))?).map(Some);
        }
        if !Mat::of(&v).is_some_and(|m| m.cols == 1 || m.rows == 1) {
            return Ok(None);
        }
        let k: f64 = digits.parse().map_err(|_| format!("{name} の添字を読めません"))?;
        self.component(head, &v, &Expr::Num(k)).map(Some)
    }

    /// 場合分けを [`crate::functions::Func::Piece`] の呼び出しにする。条件 `L < R` の余裕は R − L（厳密）、
    /// `L ≤ R` は R − L、`L = R` は −|L − R|。連鎖 `0 ≤ x < 1` と `,` で並べた条件は全部成り立つとき（かつ）
    fn cases(&mut self, cases: &[Expr]) -> Result<Expr, String> {
        use crate::functions::Func;
        let mut out = Vec::new();
        // 値が点（組）の場合分けも、条件が数で決まるなら、選ばれた場合だけを使う（成分ごとに読めるように）
        let points = cases.iter().any(|c| matches!(c, Expr::Op { args, .. } if matches!(args.first(), Some(Expr::Tuple(_)))));
        // 欠測 NA のある場合分けも、条件が数で決まるなら、選ばれた場合だけを使う
        // 行列の成分 A_{ij}（i ≤ 2, j ≤ 2）も。当てはまらない場合の番号の成分は無い
        let entries = cases.iter().any(|c| {
            let found = std::cell::Cell::new(false);
            c.rewrite(&|x| {
                found.set(found.get() || matches!(x, Expr::Index { name, .. } if is_matrix_name(name)));
                None
            });
            found.get()
        });
        let mut choose_branch = self.term_evaluation.is_some() || points || entries || cases.iter().any(crate::missing::inside);
        for (k, case) in cases.iter().enumerate() {
            let Expr::Op { args, .. } = case else { return Err("内部エラー: 場合分けの形".into()) };
            // 論理式の条件（≠・∈・∨ など。#334）は選言標準形にし、「かつ」のかたまりごとに同じ値の場合を並べる（初めに合う場合を使う）
            if args[1..].iter().any(|c| matches!(c, Expr::Cond(_))) {
                let formula = crate::parser::Formula::And(args[1..].iter().map(condition_formula).collect::<Result<Vec<_>, _>>()?);
                let clauses = crate::logic::clauses(&formula, &[], &set_def)?;
                let mut split = Vec::new();
                for clause in clauses {
                    let mut chains = vec![args[0].clone()];
                    for lit in clause {
                        use crate::logic::Op;
                        let (rel, l, r) = match lit.op {
                            Op::Lt => ("<", lit.l, lit.r),
                            Op::Le => ("≤", lit.l, lit.r),
                            Op::Eq => ("=", lit.l, lit.r),
                            // a ≠ b は |a − b| > 0
                            Op::Ne if whole_gap(&lit.l, &lit.r).is_some() => (">", whole_gap(&lit.l, &lit.r).unwrap_or(Expr::Num(0.0)), Expr::Num(0.0)),
                            Op::Ne => (">", Expr::Call(Func::Abs, vec![Expr::Bin(BinOp::Sub, Box::new(lit.l), Box::new(lit.r))]), Expr::Num(0.0)),
                        };
                        chains.push(Expr::Op { op: format!("rel:{rel}"), args: vec![l, r] });
                    }
                    // 「かつ」のかたまりが空なら、いつも成り立つ（0 ≤ 0 と書く。条件の無い場合と区別する）
                    if chains.len() == 1 {
                        chains.push(Expr::Op { op: "rel:≤".into(), args: vec![Expr::Num(0.0), Expr::Num(0.0)] });
                    }
                    split.push(Expr::Op { op: "case".into(), args: chains });
                }
                if split.is_empty() {
                    // 決して成り立たない条件（0 < 0）
                    split.push(Expr::Op { op: "case".into(), args: vec![args[0].clone(), Expr::Op { op: "rel:<".into(), args: vec![Expr::Num(0.0), Expr::Num(0.0)] }] });
                }
                let mut rest = cases.to_vec();
                rest.splice(k..=k, split);
                if rest.len() > 4 * MAX_CASE_PIECES {
                    return Err(format!("場合分けの条件が多すぎます（約 {} 個。{} 個まで）", rest.len(), 4 * MAX_CASE_PIECES));
                }
                return self.cases(&rest);
            }
            let mut margins = Vec::new();
            let mut strict: u64 = 0;
            for chain in &args[1..] {
                let Expr::Op { op, args: exprs } = chain else { return Err("内部エラー: 条件の形".into()) };
                let rels: Vec<char> = op.trim_start_matches("rel:").chars().collect();
                let gaps: Vec<Option<Expr>> = rels.iter().enumerate().map(|(j, r)| whole_gap(exprs.get(j)?, exprs.get(j + 1)?).filter(|_| *r == '=')).collect();
                let exprs = exprs.iter().map(|e| self.scalar(e)).collect::<Result<Vec<_>, _>>()?;
                for (j, r) in rels.iter().enumerate() {
                    if let Some(gap) = &gaps[j] {
                        let gap = self.scalar(gap)?;
                        margins.push(Expr::Neg(Box::new(gap)));
                        continue;
                    }
                    let (l, rr) = (exprs[j].clone(), exprs[j + 1].clone());
                    let d = |a: Expr, b: Expr| Expr::Bin(BinOp::Sub, Box::new(a), Box::new(b));
                    let (m, s) = match r {
                        '<' => (d(rr, l), true),
                        '≤' => (d(rr, l), false),
                        '>' => (d(l, rr), true),
                        '≥' => (d(l, rr), false),
                        _ => (Expr::Neg(Box::new(Expr::Call(Func::Abs, vec![d(l, rr)]))), false),
                    };
                    if margins.len() >= 50 {
                        return Err("場合分けの条件が多すぎます".into());
                    }
                    if s {
                        strict |= 1 << margins.len();
                    }
                    margins.push(m);
                }
            }
            if margins.is_empty() && k + 1 != cases.len() {
                return Err("条件の無い場合（それ以外）は、最後に書いてください".into());
            }
            if choose_branch {
                // 添字の代入後に条件が決まる数列では、必要な分岐の項だけを求める。
                let mut matches = true;
                for (j, margin) in margins.iter().enumerate() {
                    let Some(v) = self.numeric_value(margin) else {
                        choose_branch = false;
                        break;
                    };
                    matches &= if strict >> j & 1 == 1 { v.re > 0.0 } else { v.re >= 0.0 };
                }
                if choose_branch {
                    if matches {
                        return self.scalar(&args[0]);
                    }
                    continue;
                }
            }
            out.push(Expr::Num(margins.len() as f64));
            out.push(Expr::Num(strict as f64));
            out.extend(margins);
            out.push(self.scalar(&args[0])?);
        }
        if choose_branch {
            return Ok(Expr::Num(f64::NAN));
        }
        Ok(Expr::Call(Func::Piece, out))
    }

    /// 差分（幅 h、k 階）。前進 $\Delta_h f(x) = f(x+h) - f(x)$、後退 $\nabla_h f(x) = f(x) - f(x-h)$、
    /// 中心 $\delta_h f(x) = f(x+\tfrac h2) - f(x-\tfrac h2)$。変数を x + h などに置き換えた式を作る（置き換えは 1 回なので、
    /// h が x を含んでも f(x + h(x)) − f(x) になる）。k 階は k 回くり返す（h が x を含むなら、h も一緒にずれる）
    fn difference(&mut self, op: &str, var: &str, args: &[Expr], body: &Expr) -> Result<Expr, String> {
        let sym = match op {
            "fdiff" => "Δ",
            "bdiff" => "∇",
            _ => "δ",
        };
        let (h, k) = match args {
            [] => (Expr::Num(1.0), 1),
            [h] => (self.scalar(h)?, 1),
            [h, k] => {
                let k = self.integer(k, &format!("{sym} の階数"))?;
                if !(0..=8).contains(&k) {
                    return Err(format!("{sym} の階数は 0〜8 にしてください"));
                }
                (self.scalar(h)?, k as usize)
            }
            _ => return Err(format!("{sym} は {sym}_{{x}}、{sym}_{{x, h}} の形で書いてください")),
        };
        // 中身（df のように関数の名前だけなら、その関数を x に当てはめたもの）
        let mut f = match self.val(body)? {
            Val::S(s) => s,
            Val::Fn { arity: 1, body } => apply_body(&body, &[Expr::Var(var.to_string())]),
            Val::Fn { .. } => return Err(fn_as_value_error(body)),
        };
        let b = |o: BinOp, x: Expr, y: Expr| Expr::Bin(o, Box::new(x), Box::new(y));
        let x = Expr::Var(var.to_string());
        let shifted = |f: &Expr, by: Expr| f.substitute(&|v: &str| (v == var).then(|| b(BinOp::Add, x.clone(), by.clone())));
        // 多項式 f は、有限のテイラー展開 f(x + s) − f(x) = Σ_{j≥1} f⁽ʲ⁾(x) sʲ / j! で引き算をしない（#205）。
        // 引き算だと、x に比べて小さい幅（Δ_{10⁻²⁰} x の x = 1）は x + h が x に丸められて 0 になる
        // 導関数の式が大きくなる多項式（(x² + 1)¹⁰ は 20 階まで微分して項が 2²⁰ 個ほどに。#346）は、係数に展開してから
        // f⁽ʲ⁾(x)/j! = Σ_m C(m + j, j) c_{m+j} x^m で作る（[`polynomial_shift`]）
        let taylor = |f: &Expr, by: &Expr| -> Option<Expr> {
            if !is_polynomial_in(f, var) {
                return None;
            }
            let (mut d, mut sum, mut factorial) = (f.clone(), None::<Expr>, 1.0);
            for j in 1..=64 {
                d = crate::diff::diff(&d, var).ok()?;
                if d.node_count() > TAYLOR_DIFF_NODES {
                    return polynomial_shift(f, var, by);
                }
                if matches!(d, Expr::Num(v) if v == 0.0) {
                    return Some(sum.unwrap_or(Expr::Num(0.0)));
                }
                factorial *= j as f64;
                let term = b(BinOp::Div, b(BinOp::Mul, d.clone(), b(BinOp::Pow, by.clone(), Expr::Num(j as f64))), Expr::Num(factorial));
                sum = Some(match sum {
                    Some(s) => b(BinOp::Add, s, term),
                    None => term,
                });
            }
            None
        };
        // 多項式でなければ引き算。x + s が丸めで s の半分以上を失う所（幅が x に比べて小さすぎる所）は、値にしない
        let kept = |by: &Expr, value: Expr| {
            let moved = b(BinOp::Sub, b(BinOp::Add, x.clone(), by.clone()), x.clone());
            let ratio = b(BinOp::Div, Expr::Call(Func::Abs, vec![moved]), Expr::Call(Func::Abs, vec![by.clone()]));
            Expr::Call(Func::Guard, vec![value, b(BinOp::Sub, ratio, Expr::Num(0.5))])
        };
        let neg = |e: Expr| Expr::Neg(Box::new(e));
        for _ in 0..k {
            let half = b(BinOp::Div, h.clone(), Expr::Num(2.0));
            f = match op {
                "fdiff" => taylor(&f, &h).unwrap_or_else(|| kept(&h, b(BinOp::Sub, shifted(&f, h.clone()), f.clone()))),
                "bdiff" => taylor(&f, &neg(h.clone())).map(neg).unwrap_or_else(|| {
                    kept(&h, b(BinOp::Sub, f.clone(), shifted(&f, neg(h.clone()))))
                }),
                _ => match (taylor(&f, &half), taylor(&f, &neg(half.clone()))) {
                    (Some(p), Some(m)) => b(BinOp::Sub, p, m),
                    _ => kept(&half, b(BinOp::Sub, shifted(&f, half.clone()), shifted(&f, neg(half.clone())))),
                },
            };
            if f.node_count() > MAX_NODES {
                return Err(format!("{sym} の式が大きくなりすぎます（階数を減らしてください）"));
            }
        }
        Ok(f)
    }

    /// 添字の変数の名前（変数か変数の組）
    fn index_vars(vars: &Expr) -> Result<Vec<String>, String> {
        let msg = || "添字は n か (m, n) のように変数で書いてください".to_string();
        match vars {
            Expr::Var(v) => Ok(vec![v.clone()]),
            Expr::Tuple(items) => items.iter().map(|e| if let Expr::Var(v) = e { Ok(v.clone()) } else { Err(msg()) }).collect(),
            _ => Err(msg()),
        }
    }

    /// 数とパラメータだけの式の値（座標などを含めばエラー）
    fn const_value(&mut self, e: &Expr, what: &str) -> Result<f64, String> {
        self.number(e, what)
    }

    /// 条件を満たす添字の値を全部並べる（計画 M4 の追加: 集合の上の総和）。
    /// 要素を書き並べた集合 `n ∈ {1, 4, 9}` があればその要素、無ければ条件の不等式から整数の範囲を出し、1 つずつ条件を調べる。
    /// 候補の数に上限は無い（BF17・決めたこと 2）。調べるのは時間で区切る（[`Self::keep_satisfying`]）
    pub(crate) fn enumerate(&mut self, vars: &[String], cond: &crate::parser::Formula) -> Result<Vec<Vec<f64>>, String> {
        use crate::logic::{Lit, Op};
        use crate::parser::{Formula, SetE};
        let what = "Σ・Π の条件";
        let lookup = |n: &str| set_def(n);
        let point = if vars.len() == 1 { Expr::Var(vars[0].clone()) } else { Expr::Tuple(vars.iter().map(|v| Expr::Var(v.clone())).collect()) };
        // 書き並べた集合
        fn finite_of(f: &Formula, point: &Expr) -> Option<Vec<Expr>> {
            match f {
                Formula::In(p, set) if p == point => match set {
                    SetE::Finite(items) => Some(items.clone()),
                    SetE::Named(n) => match set_def(n) {
                        Some(SetE::Finite(items)) => Some(items),
                        _ => None,
                    },
                    _ => None,
                },
                Formula::And(v) => v.iter().find_map(|g| finite_of(g, point)),
                _ => None,
            }
        }
        let mut candidates: Vec<Vec<f64>> = Vec::new();
        if let Some(items) = finite_of(cond, &point) {
            for it in items {
                let comps = match it {
                    Expr::Tuple(c) => c,
                    e => vec![e],
                };
                if comps.len() != vars.len() {
                    return Err("集合の要素の成分の数が、添字の数と違います".into());
                }
                let mut vals = Vec::new();
                for c in &comps {
                    let e = self.scalar(c)?;
                    vals.push(self.const_value(&e, what)?);
                }
                candidates.push(vals);
            }
        } else {
            // 条件の不等式から、添字ごとの整数の範囲を出す（「または」で分かれていれば、全部を含む範囲）
            // $x\in\{0,1\}^n$ は「x_i = 0 または 1」に分けると $2^n$ 個になる。分けずに、集合の要素の組を並べる
            if let Some(n) = crate::exact::cube::large(vars, cond) {
                return crate::exact::cube::listed(vars, cond, LISTED_POINTS).ok_or_else(|| format!("条件が複雑すぎます（点が {} 個の集合の上の和・積を、点を並べずには計算できません）", crate::timing::count_text(n)));
            }
            let clauses = crate::logic::clauses(cond, vars, &lookup)?;
            let mut lo = vec![f64::INFINITY; vars.len()];
            let mut hi = vec![f64::NEG_INFINITY; vars.len()];
            for c in &clauses {
                // このかたまりでの添字ごとの範囲。別の添字で書いた端（m < n）は、その添字の範囲が分かってから区間演算で絞る
                let n = vars.len();
                let (mut l, mut h) = (vec![f64::NEG_INFINITY; n], vec![f64::INFINITY; n]);
                for _ in 0..=n {
                    for (k, v) in vars.iter().enumerate() {
                        for lit @ Lit { l: a, op, r: b } in c {
                            // d² ∣ N なら d ≤ √|N|
                            if let Some((whole, _, power)) = lattice::power_divisor(lit).filter(|(whole, name, _)| name == v && !vars.iter().any(|w| whole.uses_var(w))) {
                                let e = self.scalar(whole)?;
                                if let Some(x) = self.const_value(&e, what).ok().filter(|x| *x != 0.0) {
                                    h[k] = h[k].min((x.abs().powf(1.0 / power) + 1e-6).floor());
                                }
                                continue;
                            }
                            // isprime(v) = 1 なら v ≥ 2（素数の上の Σ・Π は、下の端を書かなくてよい。文書 19 の EL14）
                            if prime_literal(a, *op, b, v) {
                                l[k] = l[k].max(2.0);
                                continue;
                            }
                            // v ∣ N（mod(N, v) = 0）で N が 0 でない数なら、約数は |N| まで（N = 0 の約数には限りが無い。文書 26 の SN4）
                            if let (Expr::Call(Func::Mod, args), Op::Eq, Expr::Num(0.0)) = (a, op, b) {
                                if let [whole, Expr::Var(name)] = args.as_slice() {
                                    if name == v && !vars.iter().any(|w| whole.uses_var(w)) {
                                        let e = self.scalar(whole)?;
                                        if let Some(x) = self.const_value(&e, what).ok().filter(|x| *x != 0.0) {
                                            h[k] = h[k].min(x.abs().floor());
                                        }
                                    }
                                }
                                continue;
                            }
                            let is_v = |e: &Expr| matches!(e, Expr::Var(name) if name == v);
                            let other = if is_v(a) { b } else if is_v(b) { a } else { continue };
                            if other.uses_var(v) {
                                continue;
                            }
                            // 反対側の値の範囲（ほかの添字を使うなら、その添字の今の範囲で）
                            let used: Vec<usize> = (0..n).filter(|&j| other.uses_var(&vars[j])).collect();
                            let e = self.scalar(other)?;
                            let (xl, xh) = if used.is_empty() {
                                match self.const_value(&e, what) {
                                    Ok(x) => (x, x),
                                    Err(_) => continue,
                                }
                            } else {
                                // まだ分からない端は ±10¹² と置く（上の端を出すには相手の上の端だけが要り、下の端も同じなので、
                                // 要る側の答えが有限なら使える。m < n ≤ 3 から m ≤ 2）
                                const BIG: f64 = 1e12;
                                let names: Vec<&str> = used.iter().map(|&j| vars[j].as_str()).collect();
                                let Ok(p) = crate::eval::Program::compile_with(&e, &names, self.params) else { continue };
                                let boxes: Vec<crate::interval::Interval> =
                                    used.iter().map(|&j| crate::interval::Interval::new(l[j].max(-BIG), h[j].min(BIG))).collect();
                                match p.eval_interval(&boxes) {
                                    crate::interval::Range::Known(i) => (
                                        if i.lo > -BIG / 10.0 { i.lo } else { f64::NEG_INFINITY },
                                        if i.hi < BIG / 10.0 { i.hi } else { f64::INFINITY },
                                    ),
                                    crate::interval::Range::Unknown => continue,
                                }
                            };
                            match (op, is_v(a)) {
                                (Op::Lt, true) => h[k] = h[k].min(xh.ceil() - 1.0),
                                (Op::Le, true) => h[k] = h[k].min(xh.floor()),
                                (Op::Lt, false) => l[k] = l[k].max(xl.floor() + 1.0),
                                (Op::Le, false) => l[k] = l[k].max(xl.ceil()),
                                (Op::Eq, _) => {
                                    l[k] = l[k].max(xl.ceil());
                                    h[k] = h[k].min(xh.floor());
                                }
                                _ => {}
                            }
                        }
                    }
                }
                // a² + b² ≤ 4・|a + bi| ≤ 2 からの範囲（文書 44）
                if l.iter().chain(&h).any(|v| !v.is_finite()) {
                    for (k, (p, q)) in lattice::ranges(self, vars, c).unwrap_or_default().into_iter().enumerate() {
                        (l[k], h[k]) = (l[k].max(p), h[k].min(q));
                    }
                }
                // a + b = 4・ab ≤ 6（a, b ≥ 0 か 1）からの上の端
                if h.iter().any(|v| !v.is_finite()) {
                    for (k, q) in lattice::ceilings(self, vars, &l, c).into_iter().enumerate() {
                        h[k] = h[k].min(q);
                    }
                }
                for (k, v) in vars.iter().enumerate() {
                    if !l[k].is_finite() || !h[k].is_finite() {
                        return Err(format!("Σ・Π の添字 {v} の範囲を、1 ≤ {v} ≤ 10 や {v} ∈ {{1, 2, 3}} のように書いてください"));
                    }
                    lo[k] = lo[k].min(l[k]);
                    hi[k] = hi[k].max(h[k]);
                }
            }
            // N を割り切る番号は、N の約数だけを候補にする（divisor_sets.rs）
            if let [v] = vars {
                if hi[0] - lo[0] >= divisor_sets::SHORT {
                    if let Some(found) = self.divisor_candidates(v, &clauses, lo[0], hi[0]) {
                        return self.keep_satisfying(vars, cond, Candidates::List(found?));
                    }
                }
            }
            // 素数の添字（どのかたまりにも isprime(p) = 1）は、篩で素数だけを候補にする（範囲の大きさに上限を付けない。文書 19 の EL14・D23）
            if let [v] = vars {
                if !clauses.is_empty() && clauses.iter().all(|c| c.iter().any(|Lit { l: a, op, r: b }| prime_literal(a, *op, b, v))) {
                    if hi[0] >= lo[0] {
                        let mut late = false;
                        crate::primes::for_each_segment(lo[0].max(2.0) as u64, hi[0] as u64, |ps| {
                            candidates.extend(ps.iter().map(|&p| vec![p as f64]));
                            // 1 つずつ並べるので、10⁹ までの素数（5 千万個）でメモリも使い切る
                            late = candidates.len() > (1 << 24) || crate::timing::overtime();
                            !late
                        });
                        if late {
                            return Err(crate::timing::OVERTIME.into());
                        }
                    }
                    return self.keep_satisfying(vars, cond, Candidates::List(candidates));
                }
            }
            // 添字の組を、番号から作る（各添字の範囲の大きさを桁にした数え方。並べずに、調べるときに番号から作る）
            let sizes: Vec<f64> = (0..vars.len()).map(|k| (hi[k] - lo[k] + 1.0).max(0.0)).collect();
            return self.keep_satisfying(vars, cond, Candidates::Grid { lo, sizes });
        }
        self.keep_satisfying(vars, cond, Candidates::List(candidates))
    }

    /// 添字の値の候補のうち、条件を満たすものだけを残す（[`Self::enumerate`]）。候補の数に上限は無いので、時間で区切る
    /// （止まらない守り。`docs/plan-bugfix.md` の 2.3）: 頼みの持ち時間を過ぎたら、調べた所までと残した組を頼みの鍵で覚えて、
    /// 残した組だけを返し、説明に「添字の候補 N 個のうち k 個まで調べました」と知らせる（その組の Σ・Π は途中の値）。次の頼みは続きから調べる
    /// （同じ順に調べるので、続けた結果は 1 回で調べたものと同じ）
    fn keep_satisfying(&mut self, vars: &[String], cond: &crate::parser::Formula, candidates: Candidates) -> Result<Vec<Vec<f64>>, String> {
        use crate::timing::Resumed;
        /// 続きの状態: 次に調べる候補の番号と、そこまでに残した組
        #[derive(Clone)]
        struct Checked {
            next: u64,
            kept: Vec<Vec<f64>>,
        }
        /// 時間を見る間隔（候補の数）
        const CHUNK: u64 = 256;
        let total = candidates.len();
        let key = crate::timing::request_key().map(|k| format!("enumerate\u{1}{k}\u{1}{}", crate::timing::digest(&[cond, &vars, &candidates.shape()])));
        let partial = |c: &Checked| {
            let (n, k) = (crate::timing::count_text(total as f64), crate::timing::count_text(c.next as f64));
            crate::timing::note_unfinished(&format!("添字の候補 {n} 個のうち {k} 個まで"));
            add_note(&format!("添字の候補 {n} 個のうち {k} 個まで調べました"));
        };
        let mut state = match key.as_deref().map(crate::timing::resume::<Checked>) {
            Some(Resumed::Done(c)) => {
                let kept = c.kept.clone();
                crate::timing::save(key.as_deref().unwrap_or_default(), c, true);
                return Ok(kept);
            }
            Some(Resumed::Paused(c)) => {
                partial(&c);
                let kept = c.kept.clone();
                crate::timing::save(key.as_deref().unwrap_or_default(), c, false);
                return Ok(kept);
            }
            Some(Resumed::Continue(Some(c))) if c.next <= total => c,
            _ => Checked { next: 0, kept: Vec::new() },
        };
        let job = crate::timing::job();
        while state.next < total {
            let vals = candidates.get(state.next);
            // 整数の比べだけの条件は、そのまま整数で（初めの 1 つは、使ったスライダーと誤りを知るために、ふつうの道で）
            let quick = if state.next > 0 { plain_conditions::At { vars, values: &vals, params: self.params }.holds(cond) } else { None };
            let kept = match quick {
                Some(t) => t,
                None => self.satisfies(vars, cond, &vals)?,
            };
            if kept {
                state.kept.push(vals);
            }
            state.next += 1;
            if state.next < total && state.next % CHUNK == 0 && job.out_of_time() {
                if let Some(k) = &key {
                    partial(&state);
                    let kept = state.kept.clone();
                    crate::timing::save(k, state, false);
                    return Ok(kept);
                }
            }
        }
        if let Some(k) = &key {
            crate::timing::save(k, state.clone(), true);
        }
        Ok(state.kept)
    }

    /// 添字の値の組 `vals` が条件を満たすか（[`Self::keep_satisfying`]）
    pub(crate) fn satisfies(&mut self, vars: &[String], cond: &crate::parser::Formula, vals: &[f64]) -> Result<bool, String> {
        use crate::logic::{Lit, Op};
        let what = "Σ・Π の条件";
        let lookup = |n: &str| set_def(n);
        let f = crate::logic::substitute(cond, &|n: &str| vars.iter().position(|v| v == n).map(|k| Expr::Num(vals[k])));
        let clauses = crate::logic::clauses(&f, vars, &lookup)?;
        for c in &clauses {
            let mut ok = true;
            for Lit { l, op, r } in c {
                let (a, b) = (self.scalar(l)?, self.scalar(r)?);
                let (a, b) = (self.const_value(&a, what)?, self.const_value(&b, what)?);
                let eq = (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1.0);
                ok &= match op {
                    Op::Lt => a < b && !eq,
                    Op::Le => a <= b || eq,
                    Op::Eq => eq,
                    Op::Ne => !eq,
                };
                if !ok {
                    break;
                }
            }
            if ok {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// 条件に ∃・∀ のある番号の集合 $\{x\in\{1,\dots,34\}\mid\exists y\in\mathbb N,\ xy=34\}$ を、残りの条件で並べてから、値を 1 つずつ入れて選ぶ（検算 qa9）
    fn chosen_index(&mut self, names: &[String], cond: &crate::parser::Formula, body: &Expr, sum: bool) -> Result<Option<crate::parser::Formula>, String> {
        use crate::parser::{Formula, SetE};
        let mut parts = Vec::new();
        let mut waiting = vec![cond.clone()];
        while let Some(f) = waiting.pop() {
            match f {
                Formula::And(v) => waiting.extend(v),
                // x ∈ {x ∈ A ∣ 条件}
                Formula::In(Expr::Var(x), s) if matches!(&s, SetE::Builder { point: Expr::Var(_), cond } if crate::judge::quantified(cond)) => {
                    let SetE::Builder { point: Expr::Var(v), cond } = &s else { continue };
                    waiting.push(crate::logic::substitute(cond, &|n: &str| (n == v).then(|| Expr::Var(x.clone()))));
                }
                f => parts.push(f),
            }
        }
        let (hard, plain): (Vec<Formula>, Vec<Formula>) = parts.into_iter().partition(crate::judge::quantified);
        if hard.is_empty() || plain.is_empty() {
            return Ok(None);
        }
        // 数を並べた集合の番号は、その数の全部（ほかの条件は、値を入れて）
        let listed = plain.iter().position(|f| matches!((f, names), (Formula::In(Expr::Var(v), SetE::Finite(items)), [n]) if v == n && items.iter().all(|e| matches!(e, Expr::Num(_)))));
        let (values, hard) = match listed {
            Some(k) => {
                let mut values: Vec<Vec<f64>> = Vec::new();
                if let Formula::In(_, SetE::Finite(items)) = &plain[k] {
                    items.iter().for_each(|e| if let Expr::Num(v) = e { if !values.contains(&vec![*v]) { values.push(vec![*v]) } });
                }
                (values, plain.iter().enumerate().filter(|p| p.0 != k).map(|p| p.1.clone()).chain(hard).collect::<Vec<_>>())
            }
            None => match self.enumerate_open(names, &Formula::And(plain), body, sum) {
                Ok(v) => (v.into_iter().collect(), hard),
                Err(_) => return Ok(None),
            },
        };
        let hard = Formula::And(hard);
        let mut kept = Vec::new();
        for v in values {
            let at = crate::logic::substitute(&hard, &|n: &str| names.iter().position(|m| m == n).map(|k| Expr::Num(v[k])));
            match isolated(|| crate::judge::truth(&at, self.params)) {
                Some(true) => kept.push(if let [x] = v.as_slice() { Expr::Num(*x) } else { Expr::Tuple(v.iter().map(|x| Expr::Num(*x)).collect()) }),
                Some(false) => {}
                None => {
                    let shown: Vec<String> = names.iter().zip(&v).map(|(n, x)| format!("{} = {x}", screen_name(n))).collect();
                    return Err(format!("添字の条件の ∃・∀ が、{} で成り立つか決められません", shown.join("、")));
                }
            }
        }
        let point = if let [n] = names { Expr::Var(n.clone()) } else { Expr::Tuple(names.iter().map(|n| Expr::Var(n.clone())).collect()) };
        Ok(Some(Formula::In(point, if kept.is_empty() { SetE::Empty } else { SetE::Finite(kept) })))
    }

    /// 集合の上の総和・総積 `@sumset(n; 条件) 項`
    fn set_sum(&mut self, sum: bool, args: &[Expr]) -> Result<Expr, String> {
        let sym = if sum { "Σ" } else { "Π" };
        // 条件に ∃・∀ のある番号の集合は、先に番号を並べる
        let picked = match args {
            [vars, Expr::Cond(cond), body] => Self::index_vars(vars).ok().map(|names| self.chosen_index(&names, cond, body, sum)).transpose()?.flatten().map(|c| [vars.clone(), Expr::Cond(Box::new(c)), body.clone()]),
            _ => None,
        };
        let args = picked.as_ref().map_or(args, |p| &p[..]);
        // Σ_{x ∈ g⁻¹({3})}・Σ_{x ∈ [−1,3], x² = y}（実数の番号）
        if let Some(e) = crate::discrete::real_index::rewritten(sum, args, self.params) {
            return self.scalar(&e?);
        }
        // Σ_{z ∈ {1, i, −1, −i}}・Σ_{zⁿ = 1}（文書 44 の CN5）
        if let Some(e) = crate::discrete::complex_index::rewritten(sum, args, self.params) {
            return self.scalar(&e?);
        }
        // Σ_{p ∈ A} の番号が点（文書 30 の NX2）
        let points = crate::views::point_letters::spelled_arguments(args);
        let args = points.as_deref().unwrap_or(args);
        let [vars, Expr::Cond(cond), body] = args else { return Err("内部エラー: 集合の上の総和の形".into()) };
        let names = Self::index_vars(vars)?;
        // 束縛する文字と同じ名前のスライダーがあると、添字 a_k の k がスライダーの値になってしまう
        if names.iter().any(|n| self.params.contains_key(n)) && has_index(body) {
            let put = |v: &str| names.iter().any(|n| n == v && self.params.contains_key(n)).then(|| Expr::Var(format!("{v}'")));
            let args: Vec<Expr> = args.iter().map(|a| a.substitute(&put)).collect();
            return self.set_sum(sum, &args);
        }
        // Σ_x x P(X=x) の x は、X の取る値の全部
        if sum && matches!(**cond, crate::parser::Formula::True) {
            if let Some(e) = crate::views::random::over_support(self, &names, body)? {
                return Ok(e);
            }
        }
        let cond = listed_index(index_condition(sym, &names, cond)?, &names, self.params);
        let shared = if let [v] = names.as_slice() { same_range(v, &cond, body) } else { None };
        let body = shared.as_ref().unwrap_or(body);
        // 上の端の無い集合（文書 19 の EL14・D23）: k ≥ a（と mod(k, q) = r）は Σ・Π の ∞、素数全体は篩と残りの見積もり
        match self.unbounded_set(&names, &cond)? {
            IndexSet::Arithmetic { from, step } => return self.scalar(&arithmetic_binder(sum, &names[0], from, step, body)),
            IndexSet::Primes { from } => return self.prime_total(sum, &names[0], from, body).map(Expr::Num),
            IndexSet::Below { to } => return self.scalar(&below_binder(sum, &names[0], to, body)),
            IndexSet::Values(_) => {}
        }
        // 範囲に座標が入る（文書 36 の RG3）
        let ranged = if crate::exact::cube::large(&names, &cond).is_some() { None } else { self.ranged_sum(sum, &names, &cond, body)? };
        if let Some(e) = ranged {
            return Ok(e);
        }
        let values = match self.enumerate_open(&names, &cond, body, sum) {
            Ok(values) => values,
            // 並べた集合の上で、条件に座標が入る Σ_{x ∈ X, g(x) = y}
            Err(e) => {
                // 並べた集合の上で、条件に座標が入る Σ_{x ∈ X, g(x) = y}
                if let Some(e) = crate::discrete::real_index::moving(&names, &cond, self.params).then(|| crate::discrete::real_index::listed_cases(sum, vars, &names, &cond, body, self.params)).flatten() {
                    return self.scalar(&e);
                }
                // 整数の組の全体を動く Σ_{(m,n)≠(0,0)}
                if let Some(v) = if sum { crate::exact::cube::value(self.defs, self.params, &names, &cond, body) } else { None } {
                    let mut used = Vec::new();
                    body.collect_vars(&mut used);
                    used.iter().filter(|p| self.params.contains_key(*p) && !names.contains(p)).for_each(|p| note_param(p));
                    return Ok(Expr::Num(v));
                }
                // 並べずに足せない式は、もう少し多くまで並べる
                match crate::exact::cube::listed(&names, &cond, 1 << 17) {
                    Some(values) => values,
                    None => return (if sum { self.lattice_sum(&names, &cond, body) } else { None }).unwrap_or(Err(e)),
                }
            }
        };
        if values.len() > MAX_TERMS {
            // 素数の上の積・和（\prod_{p\le x} の x が大きい）は、項の数に上限を付けない（D23。項が数になる式だけ）
            if let Some(v) = self.prime_values_total(sum, &names, &cond, body, &values) {
                return Ok(Expr::Num(v));
            }
            if crate::views::index_rows::used(self, body) {
                return self.numbered_terms(sum, &names, values.iter().cloned(), values.len(), body);
            }
            // そのほかも上限を付けない（BF17・決めたこと 2）: 項が数になる式は数で足す・掛ける。座標の入る項は、点ごとに添字の組を回して
            // 足す・掛ける命令にする（`pointwise::series`。式に展開すると木が大きくなりすぎる）
            if let Some(g) = self.scalar(body).ok() {
                let mut free = Vec::new();
                g.collect_vars(&mut free);
                free.retain(|n| !names.contains(n) && !self.params.contains_key(n));
                if free.is_empty() {
                    if let Some(v) = self.set_values_total(sum, &names, &g, &values) {
                        return Ok(Expr::Num(v));
                    }
                } else {
                    let node = crate::pointwise::series::set_node(sum, &names, &values, &g);
                    let args = vec![Expr::Num(f64::INFINITY), Expr::Num(0.0), Expr::Num(1.0), Expr::Num(0.0)];
                    return Ok(Expr::Binder { op: crate::pointwise::OP.into(), var: names[0].clone(), args, body: Box::new(node) });
                }
            }
            return Err(format!("{sym} の項が多すぎます（{} 個。{MAX_TERMS} 個まで）", values.len()));
        }
        if values.is_empty() {
            return Ok(Expr::Num(if sum { 0.0 } else { 1.0 }));
        }
        let whole = !self.whole_tails && self.endless_within(body, &names);
        if whole {
            if let Some(v) = self.whole_tail_total(sum, &names, &values, body) {
                return Ok(Expr::Num(v));
            }
        }
        let symbolic = if whole { None } else { self.scalar(body).ok() };
        let mut terms = Vec::with_capacity(values.len());
        let mut nodes = 0;
        for vals in &values {
            let put = |e: &Expr| e.substitute(&|v: &str| names.iter().position(|n| n == v).map(|k| Expr::Num(vals[k])));
            let t = match &symbolic {
                Some(s) => put(s),
                None => self.scalar(&put(body))?,
            };
            nodes += t.node_count();
            if nodes > MAX_NODES {
                return Err(format!("{sym} の式が大きくなりすぎます（項の数を減らしてください）"));
            }
            terms.push(t);
        }
        // 点の和 Σ_{p ∈ A} p は、成分ごと
        if sum && terms.iter().any(|t| matches!(t, Expr::Tuple(_))) {
            return self.scalar(&balanced(terms, BinOp::Add));
        }
        // 項が全部定数なら、桁を保って計算する（10¹⁶ + 1 − 10¹⁶ を 0 にしない、10²⁰⁰ · 10²⁰⁰ · 10⁻²⁰⁰ を途中であふれさせない。#204）
        if let Some(values) = self.real_values(&terms[..1]).and_then(|_| self.real_values(&terms)) {
            return Ok(Expr::Num(if sum { crate::accurate::sum(&values) } else { crate::accurate::product(&values) }));
        }
        Ok(balanced(terms, if sum { BinOp::Add } else { BinOp::Mul }))
    }

    /// 範囲に座標（束縛していない名前）の入る Σ・Π（文書 36 の RG3）: 点ごとに範囲を決めて足す・掛ける節（[`crate::pointwise::ranged`]）。
    /// 範囲が数だけなら None。定義の仮引数 `#k` が入るときは、引数を入れてから展開し直す誤り（[`Self::apply_by_substitution`]）
    fn ranged_sum(&mut self, sum: bool, names: &[String], cond: &crate::parser::Formula, body: &Expr) -> Result<Option<Expr>, String> {
        let sym = if sum { "Σ" } else { "Π" };
        let mut free = Vec::new();
        cond.collect_vars(&mut free);
        if let Some(k) = free.iter().find(|n| is_argument(n)) {
            return Err(format!("{sym} の範囲の '{k}' は、引数に数を入れてから決まります"));
        }
        let [v, ..] = names else { return Ok(None) };
        let Ok(clauses) = crate::logic::clauses(cond, names, &|n: &str| set_def(n)) else { return Ok(None) };
        let [clause] = clauses.as_slice() else { return Ok(None) };
        let mut lits = Vec::with_capacity(clause.len());
        let mut moving = false;
        for lit in clause {
            let (Ok(l), Ok(r)) = (self.scalar(&lit.l), self.scalar(&lit.r)) else { return Ok(None) };
            moving |= [&l, &r].iter().any(|e| self.free_names(e, v).iter().any(|n| !names.contains(n)));
            lits.push(crate::logic::Lit { l, op: lit.op, r });
        }
        if !moving {
            return Ok(None);
        }
        let (bounds, whole) = lattice::moving(self, names, &lits);
        // 添字 2 つ以上 $\sum_{a^2+b^2=x}$ は、外の添字から順に入れ子にする。条件は、使う添字が全部決まる所で確かめる
        let mut body = body.clone();
        for (k, v) in names.iter().enumerate().rev() {
            let own: Vec<crate::logic::Lit> = lits.iter().filter(|l| [&l.l, &l.r].iter().any(|e| e.uses_var(v)) && !names[k + 1..].iter().any(|w| l.l.uses_var(w) || l.r.uses_var(w))).cloned().collect();
            let prime = |l: &crate::logic::Lit| prime_literal(&l.l, l.op, &l.r, v);
            // 書いてある条件で端が決まる添字には、何も足さない（$\sum_{n\le x}$ の形を見分ける道がある）
            let written = crate::pointwise::ranged::read(sum, own.clone(), v, &prime).filter(|s| !s.endless() || bounds[k].is_empty());
            let Some(mut shape) = written.or_else(|| crate::pointwise::ranged::read(sum, own.into_iter().chain(bounds[k].iter().cloned()).collect(), v, &prime)) else { return Ok(None) };
            if names.len() > 1 && shape.endless() {
                return Ok(None);
            }
            shape.whole.extend(whole.iter().filter(|_| k == 0).cloned());
            body = self.ranged_node(&shape, v, &body)?;
        }
        Ok(Some(body))
    }

    /// 添字の集合の形（文書 19 の EL14・D23）。上の端の書かれていない 1 つの添字で、条件が「下の端」と「mod(k, q) = r」（1 つまで）だけなら
    /// 等差の並び、「isprime(p) = 1」と下の端だけなら素数全体。ほかは `Values`（中身は空。今の道の [`Self::enumerate`] が並べるか誤りにする）
    fn unbounded_set(&mut self, names: &[String], cond: &crate::parser::Formula) -> Result<IndexSet, String> {
        use crate::logic::{Lit, Op};
        let finite = Ok(IndexSet::Values(Vec::new()));
        let [v] = names else { return finite };
        let Ok(clauses) = crate::logic::clauses(cond, names, &|n: &str| set_def(n)) else { return finite };
        let [c] = clauses.as_slice() else { return finite };
        let is_v = |e: &Expr| matches!(e, Expr::Var(n) if n == v);
        let (mut lo, mut prime, mut modulus) = (f64::NEG_INFINITY, false, None::<(i64, i64)>);
        // 下の端が無いことを書いてある（$n\in\mathbb Z$・$-\infty<n$）なら、上の端も受ける
        let (mut hi, mut endless) = (f64::INFINITY, false);
        for Lit { l, op, r } in c {
            if crate::pointwise::ranged::integer_literal(l, *op, r, v) {
                endless = true;
                continue;
            }
            // いつも成り立つ −∞ < n・n < ∞
            if (l.infinity_sign() == Some(-1) && is_v(r) || is_v(l) && r.infinity_sign() == Some(1)) && matches!(op, Op::Lt | Op::Le) {
                endless |= is_v(r);
                continue;
            }
            if prime_literal(l, *op, r, v) {
                prime = true;
                continue;
            }
            if *op == Op::Eq {
                if let Some(m) = self.congruence(l, r, v).or_else(|| self.congruence(r, l, v)) {
                    if modulus.is_some() {
                        return finite;
                    }
                    modulus = Some(m);
                    continue;
                }
            }
            if is_v(l) && !r.uses_var(v) && matches!(op, Op::Lt | Op::Le) {
                let Some(x) = self.scalar(r).ok().and_then(|e| self.const_value(&e, "Σ・Π の条件").ok()) else { return finite };
                hi = hi.min(if *op == Op::Lt { x.ceil() - 1.0 } else { x.floor() });
                continue;
            }
            // 下の端 a ≤ k・a < k だけ（k = a・k ≠ a があれば、今の道）
            let other = if is_v(r) && !is_v(l) { l } else { return finite };
            if other.uses_var(v) {
                return finite;
            }
            let Ok(e) = self.scalar(other) else { return finite };
            let Ok(x) = self.const_value(&e, "Σ・Π の条件") else { return finite };
            match op {
                Op::Lt => lo = lo.max(x.floor() + 1.0),
                Op::Le => lo = lo.max(x.ceil()),
                _ => return finite,
            }
        }
        if hi < f64::INFINITY && (lo.is_finite() || !endless || prime || modulus.is_some()) {
            return finite;
        }
        if endless && !lo.is_finite() && !prime && modulus.is_none() {
            return Ok(IndexSet::Below { to: (hi < f64::INFINITY).then_some(hi as i64) });
        }
        if prime {
            return if modulus.is_some() { finite } else { Ok(IndexSet::Primes { from: lo.max(2.0) as i64 }) };
        }
        if !lo.is_finite() {
            return finite;
        }
        let a = lo as i64;
        Ok(match modulus {
            None => IndexSet::Arithmetic { from: a, step: 1 },
            Some((q, r)) => IndexSet::Arithmetic { from: a + (r - a).rem_euclid(q), step: q },
        })
    }

    /// `mod(k, q)` = `r`（q は 1 以上の整数、r は 0 ≤ r < q の整数の定数）なら (q, r)
    fn congruence(&mut self, e: &Expr, rhs: &Expr, v: &str) -> Option<(i64, i64)> {
        let Expr::Call(Func::Mod, args) = e else { return None };
        let [Expr::Var(k), q] = args.as_slice() else { return None };
        if k != v || q.uses_var(v) || rhs.uses_var(v) {
            return None;
        }
        let q = self.scalar(q).ok().and_then(|q| self.const_value(&q, "Σ・Π の条件").ok())?;
        let r = self.scalar(rhs).ok().and_then(|r| self.const_value(&r, "Σ・Π の条件").ok())?;
        (q.fract() == 0.0 && r.fract() == 0.0 && q >= 1.0 && (0.0..q).contains(&r) && q < 1e15).then_some((q as i64, r as i64))
    }

    /// 素数全体の Σ・Π（`from` 以上の素数。文書 19 の EL14・D23）: 素数 ≤ N の部分和・部分積に、残りの素数定理の積分の見積もりを足す
    /// （[`crate::primes::total_sliced`]。N は ⚙ の設定、既定 $2^{20}$）。値を出したら注に「素数 N まで。残りは見積もり（約 …）」。
    /// 篩は時間で区切り、途中なら「途中の値（素数 ≤ m まで）」
    fn prime_total(&mut self, sum: bool, var: &str, from: i64, body: &Expr) -> Result<f64, String> {
        use crate::primes::Total;
        let sym = if sum { "Σ" } else { "Π" };
        let g = self.scalar(body)?;
        let f = crate::eval::Program::compile_with(&g, &[var], self.params)
            .map_err(|_| format!("素数全体の {sym} は、値が数になる式（座標を含まない式）だけ計算できます"))?;
        f.used_params().iter().for_each(|p| note_param(p));
        mark_numeric();
        let n = crate::primes::limit().max(2 * from.max(1) as u64);
        // 篩は時間で区切る（止まらない守り。`docs/plan-bugfix.md` の 2.3）。続きの鍵は項の式とパラメータの値
        let values: Vec<String> = f.used_params().iter().map(|p| format!("{p}={:?}", self.params.get(p))).collect();
        let key = format!("{sum}\u{1}{var}\u{1}{from}\u{1}{g:?}\u{1}{}", values.join(","));
        // from より小さい素数の項は、和なら 0、積なら 1（対数 0）
        let below = |xs: &[f64], v: Vec<f64>, empty: f64| -> Vec<f64> { xs.iter().zip(v).map(|(x, v)| if *x < from as f64 { empty } else { v }).collect() };
        let (outcome, reached) = if sum {
            let terms = |xs: &[f64]| -> Vec<f64> {
                let mut out = vec![0.0; xs.len()];
                f.eval_batch_real(&[xs], &mut out);
                below(xs, out, 0.0)
            };
            crate::primes::total_sliced(Some(&key), &terms, None, n)
        } else {
            let term = crate::product::Term { value: &f, log: self.product_log(&g, var), at: &[] };
            let values = |xs: &[f64]| below(xs, term.values(xs), 1.0);
            let logs = |xs: &[f64]| below(xs, term.logs(xs), 0.0);
            crate::primes::total_sliced(Some(&key), &values, Some(&logs), n)
        };
        // 途中で返した（素数 ≤ m まで篩った所）: 値は m までの部分和・部分積に残りの見積もりを足した途中の値。判定は m で決める
        // （残りの積分が発散する・小さくならないのは m によらない）
        let n = match reached {
            Some(m) => {
                let upto = crate::primes::grouped(m);
                crate::timing::note_unfinished(&format!("素数 ≤ {upto} まで"));
                if matches!(outcome, Total::Value { .. }) {
                    add_note(&format!("途中の値（素数 ≤ {upto} まで）"));
                }
                m
            }
            None => n,
        };
        match outcome {
            Total::Value { value, remainder } => {
                if reached.is_none() {
                    add_note(&crate::primes::note(n, remainder));
                }
                Ok(value)
            }
            // 0 に発散する積は、今の ∞ までの積と同じく値 0 と注
            Total::NotShrinking { toward: Some(t) } if !sum && t == 0.0 => {
                add_note(&format!("Π は 0 に発散します（素数の項の対数の和が −∞ に発散します。{}）", crate::product::PROD_ZERO_WHY));
                Ok(0.0)
            }
            Total::NotShrinking { toward: Some(t) } => Err(format!("素数全体の {sym} は {} に発散します", if t > 0.0 { "∞" } else { "−∞" })),
            Total::NotShrinking { toward: None } => Err(format!(
                "素数全体の {sym} は、素数 {} までの残りの見積もりが小さくならないので、値を出せません（収束しないか、収束がとても遅い）",
                crate::primes::grouped(n)
            )),
            Total::NotReal { at } => Err(format!("{sym} の項が {var} = {at} で実数の値になりません")),
        }
    }

    /// 素数の上の有限の Σ・Π で、項が [`MAX_TERMS`] 個を超えるもの（`\prod_{p\le x}` の x が大きい。文書 19 の EL14）: 項が数になる式なら、
    /// 命令列でまとめて計算して桁を保って足す（掛ける）。素数の条件でない・項が数にならない・実数にならない項があれば None（今の誤り）
    fn prime_values_total(&mut self, sum: bool, names: &[String], cond: &crate::parser::Formula, body: &Expr, values: &[Vec<f64>]) -> Option<f64> {
        let [v] = names else { return None };
        let clauses = crate::logic::clauses(cond, names, &|n: &str| set_def(n)).ok()?;
        if clauses.is_empty() || !clauses.iter().all(|c| c.iter().any(|lit| prime_literal(&lit.l, lit.op, &lit.r, v))) {
            return None;
        }
        mark_numeric();
        let g = self.scalar(body).ok()?;
        let f = crate::eval::Program::compile_with(&g, &[v.as_str()], self.params).ok()?;
        f.used_params().iter().for_each(|p| note_param(p));
        let xs: Vec<f64> = values.iter().map(|x| x[0]).collect();
        let mut out = vec![0.0; xs.len()];
        f.eval_batch_real(&[&xs], &mut out);
        if out.iter().any(|t| !t.is_finite()) {
            return None;
        }
        Some(if sum { crate::accurate::sum(&out) } else { crate::accurate::product(&out) })
    }

    /// 集合の上の Σ・Π で、添字の組が [`MAX_TERMS`] 個を超え、項 `g` が数になる式（座標を含まない）もの（BF17）: 組ごとの項を順に並べて、
    /// 桁を保って足す・掛ける（2,000 個以下の項が全部定数の道と同じ [`crate::accurate`]）。項が実数にならない・有限でない組があれば None
    fn set_values_total(&mut self, sum: bool, names: &[String], g: &Expr, values: &[Vec<f64>]) -> Option<f64> {
        if crate::diff::exact_only() {
            return None;
        }
        let vars: Vec<&str> = names.iter().map(String::as_str).collect();
        let f = crate::eval::Program::compile_with(g, &vars, self.params).ok()?;
        f.used_params().iter().for_each(|p| note_param(p));
        let cols: Vec<Vec<f64>> = (0..names.len()).map(|d| values.iter().map(|x| x[d]).collect()).collect();
        let refs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
        let mut out = vec![num_complex::Complex64::new(0.0, 0.0); values.len()];
        f.eval_batch(&refs, &mut out);
        if out.iter().any(|t| t.im != 0.0 || !t.re.is_finite()) {
            return None;
        }
        let out: Vec<f64> = out.into_iter().map(|t| t.re).collect();
        let mut whole = long_sums::Whole::default();
        out.iter().for_each(|v| whole.add(*v));
        whole.mark(sum);
        Some(if sum { crate::accurate::sum(&out) } else { crate::accurate::product(&out) })
    }

    /// 値が行列の極限 $\lim_{h\to0}\frac{f(X+hH)-f(X)}h$（文書 41 の CG2）: 成分ごとに。行列の出てこない中身は None
    fn matrix_limit(&mut self, op: &str, var: &str, args: &[Expr], body: &Expr) -> Result<Option<Expr>, String> {
        let found = std::cell::Cell::new(false);
        body.rewrite(&|e| {
            if matches!(e, Expr::Matrix { .. }) || matches!(e, Expr::Var(n) if is_matrix_name(n)) {
                found.set(true);
            }
            None
        });
        if !found.get() {
            return Ok(None);
        }
        let mut local = "#mat".to_string();
        while body.uses_var(&local) {
            local.push('#');
        }
        let renamed = body.substitute(&|n| (n == var).then(|| Expr::Var(local.clone())));
        // 値が数の式（det など）は、今までの道で
        let Ok(Expr::Matrix { rows, cols, items }) = self.limit_body(&renamed) else { return Ok(None) };
        let items = items.iter().map(|c| if c.uses_var(&local) { self.limit_value(op, &local, args, c) } else { Ok(c.clone()) }).collect::<Result<Vec<_>, _>>()?;
        Ok(Some(Expr::Matrix { rows, cols, items }))
    }

    /// 1 変数の実数の極限。近づく先と中身には、スライダーや定義を使える。
    /// 極限の値の式: 定数の極限はその値（判定できなければ誤り）、座標を使う極限は点ごとの極限の節（[`crate::pointwise::OP`]）
    /// 跳ぶ式の片側の極限 $\lim_{t\to a\pm}$ を、式のまま（[`crate::views::onesided`]）。跳ばない中身・決められないものは `None`
    pub(crate) fn one_sided(&mut self, var: &str, args: &[Expr], body: &Expr) -> Option<Expr> {
        let [target, side] = args else { return None };
        let target = isolated(|| self.scalar(target)).ok()?;
        let mut local = "onesided".to_string();
        while body.uses_var(&local) || target.uses_var(&local) {
            local.push('a');
        }
        let body = body.substitute(&|name| (name == var).then(|| Expr::Var(local.clone())));
        let body = isolated(|| self.scalar(&body)).ok()?;
        crate::views::onesided::value(&body, &local, &target, !side.is_minus_one(), self.params)
    }

    fn limit_value(&mut self, op: &str, var: &str, args: &[Expr], body: &Expr) -> Result<Expr, String> {
        if let Some(v) = self.complex_limit(op, var, args, body) {
            return v;
        }
        if let Some(v) = self.uniform_limit(var, args, body) {
            return v;
        }
        let stepless = self.without_steps(op, var, args, body);
        let body = stepless.as_ref().unwrap_or(body);
        Ok(match self.limit_form(op, var, args, body, false)? {
            // 値が 0 や ∞ につぶれて数では決まらない |a_n/a_{n+1}|（a_n = 1/2ⁿ）は、約分した式で（文書 33 の TS4）
            LimitForm::Report(_, report) => match report.value() {
                Ok(v) => {
                    crate::claim::doubt::mark(crate::claim::doubt::Side::Loose, crate::claim::doubt::LIMIT);
                    Expr::Num(v)
                }
                Err(why) => {
                    let found = crate::views::disc::read::tail_value(self, var, args, body);
                    // 桁落ちで決まらない (e^{A+tH} − e^A)/t の成分は、高い精度の値から（文書 41 の CG9）
                    Expr::Num(found.or_else(|| self.exponential_quotient(var, args, body)).ok_or(why)?)
                }
            },
            LimitForm::Pointwise(node, _) => node,
            LimitForm::Vector(v) => vector_value(&v)?,
        })
    }

    /// 一様なノルムの極限 $\lim_{n\to\infty}\sup_{x\in I}|g(x,n)|$（一様収束の定義）を、式の計算で（[`crate::exact::uniform`]）。
    /// 番号を大きくすると山が動いて細くなる $\frac{nx}{1+n^2x^2}$ は、区間を等分した点の値では追えない
    fn uniform_limit(&mut self, var: &str, args: &[Expr], body: &Expr) -> Option<Result<Expr, String>> {
        let (g, span) = self.uniform_parts(var, args, body)?;
        match crate::exact::uniform::sup_limit(&g, UNIFORM[1], UNIFORM[0], span)? {
            Ok(t) => crate::judge::closed::expr(&t).map(Ok),
            Err(_) => Some(Ok(Expr::Num(f64::INFINITY))),
        }
    }

    /// 上限の極限の、中身の式（番号と x は [`UNIFORM`] の文字）と区間
    fn uniform_parts(&mut self, var: &str, args: &[Expr], body: &Expr) -> Option<(crate::exact::term::Term, [crate::exact::uniform::End; 2])> {
        use crate::exact::uniform::End;
        let [target] = args else { return None };
        // 名前を付けたノルム $M_n:=\sup_x|f_n(x)|$ は開いて
        let named = match body {
            Expr::Index { name, index } => {
                let (letter, term) = self.defs.seq(name)?.explicit()?;
                Some(term.substitute(&|v| (v == letter).then(|| (**index).clone())))
            }
            _ => None,
        };
        let Expr::Binder { op, var: x, args: range, body: inside } = named.as_ref().unwrap_or(body) else { return None };
        let [lo, hi, ..] = range.as_slice() else { return None };
        if !matches!(op.as_str(), "sup" | "max") || target.infinity_sign() != Some(1) || x == var {
            return None;
        }
        let letters = UNIFORM;
        let put = |e: &Expr| e.substitute(&|v| if v == var { Some(Expr::Var(letters[0].into())) } else if v == x { Some(Expr::Var(letters[1].into())) } else { None });
        let mut term = |e: &Expr| -> Option<crate::exact::term::Term> {
            let e = isolated(|| self.limit_body(&put(e))).ok()?;
            let letters = letters.map(|v| (v, crate::exact::term::Term::Sym(v.into()), crate::exact::assume::Props::REAL));
            crate::complex_rows::term_of(&e, &letters, self.params).ok()
        };
        let mut end = |e: &Expr| match e.infinity_sign() {
            Some(s) => Some(End::Far(s)),
            None => term(e).map(End::At),
        };
        let span = [end(lo)?, end(hi)?];
        Some((term(inside)?, span))
    }

    /// $\frac{\lfloor u\rfloor}v$（$\frac1v\to0$）の極限を、同じ極限を持つ $\frac uv$ に（$\lvert\lfloor u\rfloor-u\rvert\le1$）。和・差と、定数との積の中だけ
    fn without_steps(&mut self, op: &str, var: &str, args: &[Expr], body: &Expr) -> Option<Expr> {
        let worth = std::cell::Cell::new(false);
        let steps = |e: &Expr| {
            worth.set(false);
            let _ = e.rewrite(&|x| {
                worth.set(worth.get() || matches!(x, Expr::Call(Func::Floor | Func::Ceil | Func::Round, a) if a.iter().any(|a| a.uses_var(var))));
                None
            });
            worth.get()
        };
        let opened = match body {
            Expr::Index { name, index } => {
                let (letter, term) = self.defs.seq(name)?.explicit()?;
                term.substitute(&|n| (n == letter).then(|| (**index).clone()))
            }
            Expr::Apply { .. } => isolated(|| self.limit_body(body)).ok()?,
            _ => body.clone(),
        };
        if !matches!(op, "lim" | "seqlim") || !steps(&opened) {
            return None;
        }
        let mut under = Vec::new();
        let out = open_steps(&opened, var, &mut under)?;
        for v in under {
            let inverse = Expr::Bin(BinOp::Div, Box::new(Expr::Num(1.0)), Box::new(v));
            let to = isolated(|| self.limit_value(op, var, args, &inverse)).ok()?;
            self.constant_value(&to).filter(|z| z.norm() < 1e-9)?;
        }
        Some(out)
    }

    /// 2 次の行列の指数関数の成分の入った、$t\to0$ の差の商の極限（倍精度では、分子の丸めの残りが $1/t$ 倍になって決まらない）
    fn exponential_quotient(&mut self, var: &str, args: &[Expr], body: &Expr) -> Option<f64> {
        let [target] = args else { return None };
        let point = crate::views::measure::number(&self.scalar(target).ok()?, self.params)?;
        let local = "#limit";
        let e = self.limit_body(&body.substitute(&|n| (n == var).then(|| Expr::Var(local.into())))).ok()?;
        crate::views::matrix_functions::quotient_limit(&e, local, point, self.params)
    }

    /// 多変数の極限の値の式: 近づいて見えるならその値（そうでなければ理由の誤り）、座標を使う極限は点ごとの極限の節
    fn multi_limit_value(&mut self, var: &str, args: &[Expr], body: &Expr) -> Result<Expr, String> {
        Ok(match self.multi_limit_form(var, args, body)? {
            MultiForm::Report(panel) => {
                crate::claim::doubt::mark(crate::claim::doubt::Side::Loose, crate::claim::doubt::LIMIT);
                Expr::Num(panel.report.value()?)
            }
            MultiForm::Pointwise(node, _) => node,
            MultiForm::Vector(v) => vector_value(&v)?,
        })
    }

    /// 多変数の極限 $\lim_{(x,y)\to(a,b)}$（文書 2 の X0。D8・D15）。→ の左の変数だけを束縛する。近づく先に極限の変数は使えない。
    /// 近づく先か中身が座標（束縛していない名前）を使うなら、点ごとの極限の節（[`crate::pointwise::OP_MULTI`]）
    fn multi_limit_form(&mut self, var: &str, args: &[Expr], body: &Expr) -> Result<MultiForm, String> {
        use crate::eval::Program;
        mark_numeric();
        // ベクトルの名前の変数 \lim_{\mathbf x\to\mathbf a}（文書 2 の X6。D13）: 変数の組 (x, y)・(x, y, z) に読み替える
        if crate::parser::unroll_mlim(var, body).0.len() == 1 {
            let (var, args, body) = self.vector_variable(var, args, body)?;
            return self.multi_limit_form(&var, &args, &body);
        }
        let (vars, body) = crate::parser::unroll_mlim(var, body);
        let targets: Vec<Expr> = args.iter().map(|t| self.scalar(t)).collect::<Result<_, _>>()?;
        for t in &targets {
            if let Some(v) = vars.iter().find(|v| t.uses_var(v)) {
                return Err(format!("極限の変数 {v} を、近づく先にも使っています（(h, k) → (x, y) のように、別の文字で近づけてください）"));
            }
        }
        // 中身の変数は、同じ名前の定義・パラメータ・外の変数を隠す（1 変数の極限と同じく、別の名前にする）
        let locals: Vec<String> = (0..vars.len())
            .map(|i| {
                let mut l = format!("#mlim{i}");
                while body.uses_var(&l) || targets.iter().any(|t| t.uses_var(&l)) {
                    l.push('#');
                }
                l
            })
            .collect();
        let renamed = body.substitute(&|name| vars.iter().position(|v| v == name).map(|i| Expr::Var(locals[i].clone())));
        let readable = |e: String| -> String {
            if e == LIMIT_INDEX_SAMPLE {
                return "多変数の極限の中身に、極限の変数を使う数列の項は、まだ使えません".into();
            }
            locals.iter().zip(&vars).rev().fold(e, |e, (l, v)| e.replace(l.as_str(), v))
        };
        let expanded = match self.limit_body(&renamed) {
            Ok(e) => e,
            // 中身を命令列にできない（極限の変数を使う積分・Σ）: 標本ごとに計算する（文書 2 の X4）
            Err(e) if e == LIMIT_INTEGRAL_SAMPLE || e == LIMIT_INDEX_SAMPLE => {
                // 入れ子の内側なら、目印の誤りのまま外側へ返す（外側も標本ごとに調べる）
                return self.sampled_multi_limit(&vars, &targets, &locals, &renamed)
                    .map_err(|e| if e == LIMIT_INTEGRAL_SAMPLE { e } else { readable(e) });
            }
            Err(e) => return Err(readable(e)),
        };
        let mut free: Vec<String> = Vec::new();
        for n in targets.iter().flat_map(|t| self.free_names(t, "")).chain(self.free_names(&expanded, "")) {
            if !locals.contains(&n) && !free.contains(&n) {
                free.push(n);
            }
        }
        if !free.is_empty() && matches!(expanded, Expr::Tuple(_)) {
            return Err(POINTWISE_VECTOR.into());
        }
        if !free.is_empty() {
            // 座標を使う多変数の極限（微分可能の定義の式など）: 点ごとの極限（文書 2 の X7 の 5）
            let mut inner = expanded;
            for l in locals[1..].iter().rev() {
                inner = Expr::Binder { op: crate::parser::MLIM_INNER.into(), var: l.clone(), args: Vec::new(), body: Box::new(inner) };
            }
            let node = Expr::Binder { op: crate::pointwise::OP_MULTI.into(), var: locals[0].clone(), args: targets, body: Box::new(inner) };
            return Ok(MultiForm::Pointwise(node, free));
        }
        let point = self.multi_limit_point(&targets)?;
        let names: Vec<&str> = locals.iter().map(String::as_str).collect();
        // 中身がベクトル（文書 2 の X6）: 成分ごとに多変数の極限
        if let Expr::Tuple(items) = &expanded {
            let mut parts = Vec::with_capacity(items.len());
            for c in items {
                let prog = Program::compile_with(c, &names, self.params).map_err(readable)?;
                prog.used_params().iter().for_each(|p| note_param(p));
                parts.push(crate::vectorlimit::Part::Multi(crate::multilimit::analyze(&prog, &vars, &point)));
            }
            let v = crate::vectorlimit::VectorLimit { vars, point, side: 0, sequence: false, parts, curve: None };
            return Ok(MultiForm::Vector(Box::new(v)));
        }
        let prog = Program::compile_with(&expanded, &names, self.params).map_err(readable)?;
        prog.used_params().iter().for_each(|p| note_param(p));
        let report = crate::multilimit::analyze(&prog, &vars, &point);
        Ok(MultiForm::Report(Box::new(MultiPanel { report, body: prog, expr: expanded, locals })))
    }

    /// 多変数の極限の近づく先の点（実数の点でなければ誤り）
    fn multi_limit_point(&self, targets: &[Expr]) -> Result<Vec<f64>, String> {
        let mut point = Vec::with_capacity(targets.len());
        for t in targets {
            let p = crate::eval::Program::compile_with(t, &[], self.params)?;
            p.used_params().iter().for_each(|p| note_param(p));
            let mut value = [num_complex::Complex64::default()];
            p.eval_batch(&[], &mut value);
            if value[0].im != 0.0 || !value[0].re.is_finite() {
                return Err("多変数の極限の近づく先には、実数の点を書いてください（∞ はまだ使えません）".into());
            }
            point.push(value[0].re);
        }
        Ok(point)
    }

    /// 中身を命令列にできない多変数の極限（極限の変数を使う積分・Σ・数列の項。文書 2 の X4）: 標本ごとに中身を展開して計算する
    /// （[`crate::multilimit::analyze_sampled`]）。計算量は行全体で [`crate::sampled::MULTI_BUDGET`]、時間は
    /// [`crate::sampled::MULTI_DEADLINE_MS`] まで。中身が組なら、成分ごとに（命令列にできる成分は今までの道で）調べ、計算量と時間を
    /// 標本ごとに調べる成分に等分して配る。`body` の変数は `locals`
    fn sampled_multi_limit(&mut self, vars: &[String], targets: &[Expr], locals: &[String], body: &Expr) -> Result<MultiForm, String> {
        use crate::{eval::Program, sampled};
        let mut free: Vec<String> = Vec::new();
        for n in targets.iter().flat_map(|t| self.free_names(t, "")).chain(self.free_names(body, "")) {
            if !locals.contains(&n) && !free.contains(&n) {
                free.push(n);
            }
        }
        // 入れ子の極限の内側で、外側の極限の変数だけを使う: 外側も標本ごとに調べる（1 変数の極限と同じ）
        if self.probing_limit && !free.is_empty() && free.iter().all(|n| n.starts_with('#')) {
            return Err(LIMIT_INTEGRAL_SAMPLE.into());
        }
        if !free.is_empty() {
            return Err("座標を使う多変数の極限の中身に、極限の変数を使う積分・Σ・数列の項は、まだ使えません".into());
        }
        let point = self.multi_limit_point(targets)?;
        if self.limit_sample_depth == 0 {
            self.limit_samples_left = sampled::MULTI_BUDGET;
        }
        let deadline = crate::timing::now_ms() + sampled::MULTI_DEADLINE_MS;
        let names: Vec<&str> = locals.iter().map(String::as_str).collect();
        if let Expr::Tuple(items) = body {
            // 成分ごとに: 命令列にできる成分は今までの道、できない成分は標本ごと
            let bodies: Vec<Result<Expr, String>> = items.iter().map(|c| self.limit_body(c)).collect();
            let mut heavy = bodies.iter().filter(|b| b.is_err()).count();
            let mut parts = Vec::with_capacity(items.len());
            for (c, expanded) in items.iter().zip(bodies) {
                let report = match expanded {
                    Ok(e) => {
                        let prog = Program::compile_with(&e, &names, self.params)?;
                        prog.used_params().iter().for_each(|p| note_param(p));
                        crate::multilimit::analyze(&prog, vars, &point)
                    }
                    Err(e) if e == LIMIT_INTEGRAL_SAMPLE || e == LIMIT_INDEX_SAMPLE => {
                        let left = self.limit_samples_left;
                        let share = left / heavy;
                        self.limit_samples_left = share;
                        let until = crate::timing::now_ms() + (deadline - crate::timing::now_ms()).max(0.0) / heavy as f64;
                        let mut sampler = BodySampler { x: self, body: c, vars: names.clone() };
                        let report = crate::multilimit::analyze_sampled(&mut sampler, vars, &point, until);
                        self.limit_samples_left = left - (share - self.limit_samples_left.min(share));
                        heavy -= 1;
                        report?
                    }
                    Err(e) => return Err(e),
                };
                parts.push(crate::vectorlimit::Part::Multi(report));
            }
            let v = crate::vectorlimit::VectorLimit { vars: vars.to_vec(), point, side: 0, sequence: false, parts, curve: None };
            return Ok(MultiForm::Vector(Box::new(v)));
        }
        let report = {
            let mut sampler = BodySampler { x: self, body, vars: names.clone() };
            crate::multilimit::analyze_sampled(&mut sampler, vars, &point, deadline)?
        };
        // 図（曲面・経路の線の高さ）には、中身を決まった点の和の積分で表した式を使う（標本ごとの積分より粗いが、描くには足りる）。
        // 作れない・大きすぎる（∞ までの和を打ち切った式）なら描かない。そのときの注意（打ち切った和）は説明に出さない
        let notes = notes();
        let stack_len = self.stack.len();
        let int_depth = self.int_depth;
        let drawn = self.scalar(body).ok().filter(|e| e.node_count() <= SAMPLED_DRAWING_NODES);
        self.stack.truncate(stack_len);
        self.int_depth = int_depth;
        NOTES.with(|n| *n.borrow_mut() = notes);
        let drawn = drawn.and_then(|e| Some((Program::compile_with(&e, &names, self.params).ok()?, e)));
        let (prog, expr) = match drawn {
            Some(d) => d,
            None => (Program::compile_with(&Expr::Num(f64::NAN), &names, self.params)?, Expr::Num(f64::NAN)),
        };
        Ok(MultiForm::Report(Box::new(MultiPanel { report, body: prog, expr, locals: locals.to_vec() })))
    }

    /// → の左が式の極限の値の式（文書 2 の X5）: 全部の行き先で同じ値に近づくならその値、そうでなければ理由の誤り
    fn preimage_limit_value(&mut self, var: &str, args: &[Expr], body: &Expr) -> Result<Expr, String> {
        // 量が近づく極限（|Δ| → 0・a_n → 0・x² + y² → 0。文書 28 の 2.4）
        if let Some(v) = crate::netlimit::value(self, var, args, body)? {
            return Ok(v);
        }
        Ok(Expr::Num(self.preimage_limit_form(var, args, body)?.limit.value()?))
    }

    /// → の左が式の極限 $\lim_{g(x) \to a} f(x)$・$\lim_{G(\mathbf x) \to \mathbf a} f(\mathbf x)$（文書 2 の X5。D12・D15。[`crate::parser::PLIM`] の節）。
    /// 束縛するのは → の左の式の文字のうちパラメータ・定義でないもの（解析器は定義を除いてある）で、数は成分の数と同じ。
    /// 行き先（$g = a$ の解と ±∞。[`crate::preimage`]）ごとに、1 変数は今の極限（[`crate::limit::analyze`]。片側の行き先は片側の極限）、
    /// 多変数は X0 の経路の極限（[`crate::multilimit::analyze`]）を求める。座標を使う形（点ごと）・中身や左が組の形は、まだ誤り
    fn preimage_limit_form(&mut self, var: &str, args: &[Expr], body: &Expr) -> Result<Box<PreimagePanel>, String> {
        use crate::eval::Program;
        use crate::preimage::{BranchLimit, Dest, PreimageLimit};
        use crate::vectorlimit::Part;
        mark_numeric();
        let internal = || "内部エラー: → の左が式の極限の形".to_string();
        let (all, inner) = crate::parser::unroll_mlim(var, body);
        let Expr::Op { op, args: pair } = inner else { return Err(internal()) };
        let (Some((side, targets)), Some((body, lefts))) = (args.split_last(), pair.split_last()) else { return Err(internal()) };
        if op != crate::parser::PLIM_PAIR || lefts.len() != targets.len() {
            return Err(internal());
        }
        let side: i8 = match side {
            Expr::Num(v) if *v > 0.0 => 1,
            Expr::Num(v) if *v < 0.0 => -1,
            _ => 0,
        };
        // D15: パラメータ・定義の名前は束縛しない
        // 定義の引数は定義を読むときに外してある（`free_preimage_arguments`。残らなければ印の PLIM_NONE）
        let vars: Vec<String> = all
            .into_iter()
            .filter(|v| v != crate::parser::PLIM_NONE && !self.params.contains_key(v) && self.defs.get(v).is_none())
            .collect();
        if vars.len() != lefts.len() {
            return Err(if vars.is_empty() {
                "近づける変数が決まりません（→ の左の式に、変数がありません）".into()
            } else {
                format!("近づける変数が決まりません（→ の左の変数 {} の数と、成分の数 {} が違います）", vars.join(", "), lefts.len())
            });
        }
        if let Some(v) = vars.iter().find(|v| targets.iter().any(|t| t.uses_var(v))) {
            return Err(format!("極限の変数 {v} を、近づく先にも使っています（→ の右には、{v} を使わない値を書いてください）"));
        }
        let targets: Vec<Expr> = targets.iter().map(|t| self.scalar(t)).collect::<Result<_, _>>()?;
        let locals: Vec<String> = (0..vars.len())
            .map(|i| {
                let mut l = format!("#plim{i}");
                while body.uses_var(&l) || lefts.iter().any(|g| g.uses_var(&l)) {
                    l.push('#');
                }
                l
            })
            .collect();
        let rename = |e: &Expr| e.substitute(&|name| vars.iter().position(|v| v == name).map(|i| Expr::Var(locals[i].clone())));
        let readable = |e: String| -> String {
            if e == LIMIT_INTEGRAL_SAMPLE || e == LIMIT_INDEX_SAMPLE {
                return "→ の左が式の極限に、極限の変数を使う積分・Σ・数列の項は、まだ使えません".into();
            }
            locals.iter().zip(&vars).rev().fold(e, |e, (l, v)| e.replace(l.as_str(), v))
        };
        let gs: Vec<Expr> = lefts.iter().map(|g| self.limit_body(&rename(g)).map_err(readable)).collect::<Result<_, _>>()?;
        let expanded = self.limit_body(&rename(body)).map_err(readable)?;
        if gs.iter().chain(std::iter::once(&expanded)).any(|e| matches!(e, Expr::Tuple(_))) {
            return Err("→ の左が式の極限の中身・左の成分に、組は書けません".into());
        }
        let free: Vec<String> = targets.iter().chain(&gs).chain(std::iter::once(&expanded))
            .flat_map(|e| self.free_names(e, ""))
            .filter(|n| !locals.contains(n))
            .collect();
        // 定義の引数（`#0`。`F(a)=\lim_{ax\to1}x^2`）: 命令列にできない名前の誤りにして、呼び出し（`F(2)`）で引数を数にしてから
        // 求め直す（`Expander::apply_at_limit_sample`。1 変数の極限の近づく先の引数と同じ道）
        if let Some(n) = free.iter().find(|n| n.strip_prefix('#').is_some_and(|k| !k.is_empty() && k.bytes().all(|b| b.is_ascii_digit()))) {
            return Err(format!("変数 '{n}' はここでは使えません（{PLIM_ARGUMENT}）"));
        }
        if !free.is_empty() {
            return Err("座標を使う、→ の左が式の極限は、まだ書けません（→ の左・右・中身には、極限の変数とパラメータだけを使ってください）".into());
        }
        let mut point = Vec::with_capacity(targets.len());
        for t in &targets {
            let p = Program::compile_with(t, &[], self.params)?;
            p.used_params().iter().for_each(|p| note_param(p));
            let mut value = [num_complex::Complex64::default()];
            p.eval_batch(&[], &mut value);
            if value[0].im != 0.0 || !value[0].re.is_finite() {
                return Err("→ の左が式の極限の近づく先には、実数を書いてください（∞ はまだ使えません）".into());
            }
            point.push(value[0].re);
        }
        let names: Vec<&str> = locals.iter().map(String::as_str).collect();
        let compile = |e: &Expr| -> Result<Program, String> {
            let p = Program::compile_with(e, &names, self.params).map_err(readable)?;
            p.used_params().iter().for_each(|p| note_param(p));
            Ok(p)
        };
        let gprogs: Vec<Program> = gs.iter().map(compile).collect::<Result<_, _>>()?;
        let prog = compile(&expanded)?;
        let mut branches = Vec::new();
        let truncated;
        if vars.len() == 1 {
            let dg = crate::diff::diff(&gs[0], &locals[0]).ok().and_then(|e| Program::compile_with(&e, &names, self.params).ok());
            let found = crate::preimage::preimages_1d(&gprogs[0], dg.as_ref(), point[0], side, &vars[0]);
            if found.branches.is_empty() {
                let mark = match side {
                    1 => "⁺",
                    -1 => "⁻",
                    _ => "",
                };
                return Err(format!(
                    "→ の左の式が {}{mark} に近づくような {} の近づき方が見つかりません（近づく点がありません）",
                    crate::multilimit::num(point[0]),
                    vars[0]
                ));
            }
            truncated = found.truncated;
            for b in found.branches {
                let mut sample = |xs: &[f64]| Ok(crate::limit::program_samples(&prog, xs));
                let report = match &b.dest {
                    Dest::At(p) => {
                        let removable = crate::limit::removable_quotient(&expanded, &locals[0], p[0], self.params);
                        crate::limit::analyze(&mut sample, &vars[0], p[0], b.side, removable, false)?
                    }
                    Dest::PlusInf => crate::limit::analyze(&mut sample, &vars[0], f64::INFINITY, 0, None, false)?,
                    Dest::MinusInf => crate::limit::analyze(&mut sample, &vars[0], f64::NEG_INFINITY, 0, None, false)?,
                };
                branches.push(BranchLimit { branch: b, part: Part::One(report) });
            }
        } else {
            // ヤコビ行列 ∂G_i/∂x_j（記号微分。作れなければ差分）
            let jac: Option<Vec<Program>> = gs
                .iter()
                .flat_map(|g| locals.iter().map(move |l| (g, l)))
                .map(|(g, l)| crate::diff::diff(g, l).ok().and_then(|e| Program::compile_with(&e, &names, self.params).ok()))
                .collect();
            let (points, cut) = crate::preimage::preimages_nd(&gprogs, jac.as_deref(), &point)?;
            if points.is_empty() {
                let shown: Vec<String> = point.iter().map(|v| crate::multilimit::num(*v)).collect();
                return Err(format!(
                    "→ の左の式が ({}) に近づくような ({}) の近づき方が見つかりません（近づく点がありません）",
                    shown.join(", "),
                    vars.join(", ")
                ));
            }
            truncated = cut;
            for p in points {
                let report = crate::multilimit::analyze(&prog, &vars, &p);
                branches.push(BranchLimit { branch: crate::preimage::Branch { dest: Dest::At(p), side: 0 }, part: Part::Multi(report) });
            }
        }
        let limit = PreimageLimit { vars, target: point, side, branches, truncated, body: prog, surface: None };
        Ok(Box::new(PreimagePanel { limit, expr: expanded, locals }))
    }

    /// ベクトルの名前の変数の多変数の極限 `@mlim({vec_x}, 近づく先) 中身`（文書 2 の X6。D13）を、変数の組の形
    /// `@mlim((x, y), (a, b)) 中身` に読み替える（中身の `{vec_x}` は組 (x, y) にする。同じ名前の定義は隠す）。
    /// 成分の数は近づく先から（組・ベクトルの名前）。近づく先が 0（\mathbf 0）なら、中身で `f(\mathbf x)` と渡す関数の引数の数から。
    /// 中身がほかに x・y・z を使っていれば、変数の名前は x₁・x₂・x₃
    fn vector_variable(&mut self, var: &str, args: &[Expr], body: &Expr) -> Result<(String, Vec<Expr>, Expr), String> {
        if !var.starts_with("vec_") {
            return Err("多変数の極限は (x, y) → (a, b) の形で書いてください".into());
        }
        let [target] = args else { return Err("内部エラー: ベクトルの極限の近づく先".into()) };
        let shown = var.strip_prefix("vec_").unwrap_or(var);
        let targets: Option<Vec<Expr>> = match target {
            Expr::Tuple(items) => Some(items.clone()),
            _ => match self.val(target)? {
                Val::S(Expr::Tuple(items)) => Some(items),
                Val::S(Expr::Num(v)) if v == 0.0 => None,
                Val::S(Expr::Var(v)) if v.starts_with("vec_") => {
                    return Err(format!("近づく先のベクトル {} が定義されていません", v.trim_start_matches("vec_")));
                }
                _ => return Err(format!("ベクトル {shown} の近づく先は、(0, 0) のような組か、ベクトルの名前で書いてください")),
            },
        };
        let n = match &targets {
            Some(items) => items.len(),
            None => {
                // f(𝐱) の f の引数の数
                let found = std::cell::Cell::new(None);
                body.rewrite(&|e| {
                    if let Expr::Apply { name, args, .. } = e {
                        if matches!(args.as_slice(), [Expr::Var(v)] if v == var) {
                            if let Some(Def::Function { args, .. }) = self.defs.get(name) {
                                found.set(found.get().or(Some(args.len())));
                            }
                        }
                    }
                    None
                });
                found.get().ok_or_else(|| format!("ベクトル {shown} の成分の数が決まりません。近づく先を (0, 0) のように書いてください"))?
            }
        };
        if !(2..=3).contains(&n) {
            return Err(format!("ベクトル {shown} の成分は 2 つか 3 つにしてください（多変数の極限は変数 2 つか 3 つ）"));
        }
        let targets = targets.unwrap_or_else(|| vec![Expr::Num(0.0); n]);
        let plain = ["x", "y", "z"];
        let names: Vec<String> = if plain[..n].iter().any(|c| body.uses_var(c)) {
            ["x₁", "x₂", "x₃"][..n].iter().map(|c| (*c).to_string()).collect()
        } else {
            plain[..n].iter().map(|c| (*c).to_string()).collect()
        };
        let tuple = Expr::Tuple(names.iter().map(|c| Expr::Var(c.clone())).collect());
        let mut inner = body.substitute(&|name| (name == var).then(|| tuple.clone()));
        for v in names[1..].iter().rev() {
            inner = Expr::Binder { op: crate::parser::MLIM_INNER.into(), var: v.clone(), args: Vec::new(), body: Box::new(inner) };
        }
        Ok((names[0].clone(), targets, inner))
    }

    /// 式の中の、束縛していない名前（パラメータと `skip` を除く）。残るのは座標・入れ子の外の極限の変数・関数の仮引数で、
    /// 極限を点ごとの極限にする（文書 2 の X7。D14・D15）
    fn free_names(&self, e: &Expr, skip: &str) -> Vec<String> {
        let mut names = Vec::new();
        e.collect_vars(&mut names);
        names.retain(|n| n != skip && !self.params.contains_key(n));
        names
    }

    /// 中身を、極限の変数 `local` の式に展開する（定積分・数列の項は標本ごとに調べる目印の誤りにする）
    fn limit_body(&mut self, body: &Expr) -> Result<Expr, String> {
        let stack_len = self.stack.len();
        let int_depth = self.int_depth;
        let previous_probe = std::mem::replace(&mut self.probing_limit, true);
        let expanded = self.scalar(body);
        self.probing_limit = previous_probe;
        self.stack.truncate(stack_len);
        self.int_depth = int_depth;
        expanded
    }

    /// 1 変数の実数の極限。近づく先と中身には、スライダーや定義を使える。
    /// 近づく先か中身が座標（束縛していない名前）を使うなら、点ごとの極限の節（[`LimitForm::Pointwise`]）
    fn limit_form(
        &mut self,
        op: &str,
        var: &str,
        args: &[Expr],
        body: &Expr,
        graph: bool,
    ) -> Result<LimitForm, String> {
        use crate::{eval::Program, limit::{self, Graph}};
        mark_numeric();
        // 標本の数を端に入れた Σ の「端が整数でないので」は、行の注にしない
        let _quiet = ends::Quiet::start();
        let (target, side) = match args {
            [target] => (target, 0),
            [target, Expr::Num(1.0)] => (target, 1),
            [target, side] if side.is_minus_one() => (target, -1),
            _ => return Err("極限の近づく先と向きを確かめてください（x → a、x → a⁺、x → a⁻）".into()),
        };
        let target_expr = self.scalar(target)?;
        // 中身の変数は、同じ名前の定義・パラメータを隠す。入れ子の外側の変数とも区別する。
        // 近づく先に外側の極限の変数が入る（g(t) = lim_{u→t} sin u の g(x + a) を lim_{x→0} で調べる）ときも、別の名前にする
        // （同じ名前だと、点ごとの極限の中身が外側の変数を極限の変数と取り違え、lim_{x→0} sin(x) = 0 になっていた）
        // 番号でない文字の極限（x → 2）は別の名前: 端に x のある Σ・Π を、点ごとの和（[`ends`]）として調べる
        let mut local = if op == "seqlim" || var == "n" || ends::counts(var, body) { "#limit" } else { "#near" }.to_string();
        while body.uses_var(&local) || target_expr.uses_var(&local) {
            local.push('#');
        }
        let pointwise = |target: Expr, sequence: bool, start: f64, local: &str, body: Expr| Expr::Binder {
            op: crate::pointwise::OP.into(),
            var: local.to_string(),
            args: vec![target, Expr::Num(f64::from(side)), Expr::Num(if sequence { 1.0 } else { 0.0 }), Expr::Num(start)],
            body: Box::new(body),
        };
        // 近づく先が座標を使う（\lim_{t\to x}）: 点ごとの極限（D14）。→ の左の文字だけを束縛する（D15。\lim_{x\to x} は誤り）
        let target_free = self.free_names(&target_expr, "");
        if !target_free.is_empty() {
            if target_free.iter().any(|n| n == var) {
                return Err(format!("極限の変数 {var} を、近づく先にも使っています（t → {var} のように、別の文字で近づけてください）"));
            }
            if op == "seqlim" {
                return Err("自然数の添字の極限は n → ∞ の形で書いてください".into());
            }
            let renamed = body.substitute(&|name| (name == var).then(|| Expr::Var(local.clone())));
            let expanded = self.limit_body(&renamed).map_err(|e| pointwise_body_error(&e))?;
            if matches!(expanded, Expr::Tuple(_)) {
                return Err(POINTWISE_VECTOR.into());
            }
            let mut names = target_free;
            for n in self.free_names(&expanded, &local) {
                if !names.contains(&n) {
                    names.push(n);
                }
            }
            return Ok(LimitForm::Pointwise(pointwise(target_expr, false, 1.0, &local, expanded), names));
        }
        let infinity = matches!(&target_expr, Expr::Num(v) if v.is_infinite())
            || matches!(&target_expr, Expr::Neg(e) if matches!(&**e, Expr::Num(v) if v.is_infinite()));
        let target = Program::compile_with(&target_expr, &[], self.params)?;
        target.used_params().iter().for_each(|p| note_param(p));
        let mut value = [num_complex::Complex64::default()];
        target.eval_batch(&[], &mut value);
        let point = value[0].re;
        if value[0].im != 0.0 || (!point.is_finite() && !(infinity && point.is_infinite() && side == 0)) {
            return Err("極限の近づく先には、実数または向きの付かない ±∞ を書いてください".into());
        }
        if op == "seqlim" && point != f64::INFINITY {
            return Err("自然数の添字の極限は n → ∞ の形で書いてください".into());
        }

        // Σ・Π の端に使う番号の文字（$\lim_{N\to\infty}\sum_{k=1}^{N}$）も、n と同じく自然数（bg1）
        let sequence = point == f64::INFINITY && (op == "seqlim" || var == "n" || ends::counts(var, body));
        let body = body.substitute(&|name| (name == var).then(|| Expr::Var(local.clone())));
        let start = match &body {
            Expr::Index { name, index } if matches!(&**index, Expr::Var(v) if v == &local)
                && self.defs.seq(name).is_some_and(|seq| seq.rules.iter().any(|r| r.recursive)) =>
            {
                first_term(name, self.params).unwrap_or(1).max(1) as f64
            }
            _ => 1.0,
        };
        let done = |(graph, report): (Option<Graph>, limit::Report)| LimitForm::Report(graph, report);
        if sequence {
            if let Some(result) = self.partial_sum_limit(&body, &local, var, graph, start) {
                return result.map(done);
            }
            if let Some(result) = self.nest_limit(&body, &local, var, graph) {
                return result;
            }
        }
        let expanded = self.limit_body(&body);
        // 中身がベクトル（組・ベクトルの名前・値が組の関数）: 成分ごとの極限（文書 2 の X6。D13）。
        // 展開できない組（成分に極限の変数を使う積分がある）も、書いた組の成分ごとに調べる
        let components = match (&expanded, &body) {
            (Ok(Expr::Tuple(items)), _) | (Err(_), Expr::Tuple(items)) => Some(items.clone()),
            _ => None,
        };
        if let Some(items) = components {
            return self.vector_limit(op, var, args, &local, &items, (point, side, sequence)).map(LimitForm::Vector);
        }
        // 中身が座標を使う（\lim_{h\to0} \frac{f(x+h)-f(x)}{h}）: 点ごとの極限（D14）
        if let Ok(expanded) = &expanded {
            let names = self.free_names(expanded, &local);
            if !names.is_empty() {
                return Ok(LimitForm::Pointwise(pointwise(target_expr, sequence, start, &local, expanded.clone()), names));
            }
        }
        let symbolic = expanded.and_then(|expanded| {
            let expanded = if sequence { limit::whole_turns(&expanded, &local) } else { expanded };
            let expanded = limit::settled::pieces(&expanded, &local, point, self.params);
            let prog = Program::compile_with(&expanded, &[&local], self.params)?;
            Ok((expanded, prog))
        });
        if let Ok((expanded, prog)) = symbolic {
            prog.used_params().iter().for_each(|p| note_param(p));
            let mut sample = |xs: &[f64]| {
                let mut out = limit::program_samples(&prog, xs);
                // 途中の値だけがあふれた所（n!eⁿ/(nⁿ√n)）
                crate::log_eval::mend(&expanded, &local, xs, &mut out, self.params);
                Ok(out)
            };
            // 振れ幅のゆっくり縮む極限（D8・#362）は、値と一緒に残る振れ幅を説明に出す
            let explain = |report: &limit::Report| {
                if let Some(note) = report.decay_note() {
                    add_note(&note);
                }
            };
            if sequence {
                let mut result = limit::sequence_closed_form(&mut sample, var, graph, start)?;
                let late = result.1.value().ok().and_then(|near| match crate::log_eval::blows_up(&expanded, &local, self.params) {
                    Some(sign) if near.is_finite() => Some(sign * f64::INFINITY),
                    _ => limit::late::value(near, &mut sample, &expanded, &local, self.params),
                });
                if let Some(v) = late {
                    result.1.right = limit::Behavior::Value(v);
                }
                explain(&result.1);
                return Ok(done(result));
            }
            let removable = limit::removable_quotient(&expanded, &local, point, self.params)
                .or_else(|| crate::pointwise::quotient::at_point(&expanded, &local, point, self.params));
            let mut report = limit::analyze(&mut sample, var, point, side, removable, graph)?;
            if removable.is_none() {
                limit::settle_slow_decay(&mut sample, &mut report)?;
                explain(&report);
            }
            return Ok(LimitForm::Report(graph.then_some(Graph::Function(prog)), report));
        }
        let error = symbolic.err().unwrap();
        let indexed = error == LIMIT_INDEX_SAMPLE;
        if !indexed && error != LIMIT_INTEGRAL_SAMPLE && !error.contains(&local)
            && !(error.contains("'#") && body.uses_var(&local))
        {
            return Err(error);
        }
        // 標本ごとに調べる中身が座標を使う（h → 0 での (1/h)∫_x^{x+h} f など）: 点ごとの極限ではまだ扱えない（文書 2 の X7）
        let free = self.free_names(&body, &local);
        // 入れ子の極限の内側で、外側の極限の変数だけを使う（\lim_{x\to0}\lim_{y\to0} \frac{1}{xy}\int_0^{xy}）: 外側の中身を調べている間なら、
        // 外側も標本ごとに調べる（外側の標本ごとに、この極限を数として求める。文書 2 の X4）
        if self.probing_limit && !free.is_empty() && free.iter().all(|n| n.starts_with('#')) {
            return Err(LIMIT_INTEGRAL_SAMPLE.into());
        }
        let coordinates = !free.is_empty();
        let unsupported = |e: String| if coordinates { pointwise_body_error(LIMIT_INTEGRAL_SAMPLE) } else { e };
        if sequence || (indexed && point == f64::INFINITY) {
            let mut sample = |xs: &[f64]| self.limit_samples(&body, &local, xs);
            let found = limit::sequence(&mut sample, var, graph, start).map(|(graph, mut report)| {
                limit::accelerate(&mut sample, &mut report);
                done((graph, report))
            });
            // 番号ごとの値で決まらない（|a_n/a_{n+1}| の a_n = 1/2ⁿ が 0 になる）とき、約分した式で決まれば、その式で（文書 33 の TS4）
            let lost = found.as_ref().map_or(true, |f| matches!(f, LimitForm::Report(_, r) if r.value().is_err()));
            // 約分した式を数で調べ直すだけだと、(1 + 2⁻ⁿ)^{2ⁿ} が丸めで 1 に見える。式から正確に決まる値と合うときだけ使う
            let exact = if lost { crate::views::disc::read::tail_value(self, &local, args, &body) } else { None };
            if let Some((v, b)) = exact.zip(crate::views::disc::read::reduced(self, &body, &local)) {
                let b = b.substitute(&|name| (name == local).then(|| Expr::Var(var.to_string())));
                if let Ok(LimitForm::Report(g, r)) = self.limit_form(op, var, args, &b, graph) {
                    if r.value().is_ok_and(|w| (w - v).abs() <= 1e-9 * v.abs().max(1.0)) {
                        return Ok(LimitForm::Report(g, r));
                    }
                }
            }
            return found.map_err(unsupported);
        }
        // 標本が重いので、浅い所で値が決まれば深い所を計算せず、図の標本は残りの計算量に合わせて間引く（文書 2 の X4）
        let mut sampler = BodySampler { x: self, body: &body, vars: vec![local.as_str()] };
        let (report, curve) = crate::sampled::analyze(&mut sampler, var, point, side, graph, view_x()).map_err(unsupported)?;
        Ok(LimitForm::Report(curve.map(Graph::Sampled), report))
    }

    /// 中身がベクトルの 1 変数の極限（文書 2 の X6。D13）: 成分ごとに [`Self::limit_form`] で求める。`items` の変数は `local`。
    /// 図の曲線のため、成分ごとの命令列も作る（積分などで作れなければ曲線なし）
    fn vector_limit(
        &mut self,
        op: &str,
        var: &str,
        args: &[Expr],
        local: &str,
        items: &[Expr],
        (point, side, sequence): (f64, i8, bool),
    ) -> Result<Box<crate::vectorlimit::VectorLimit>, String> {
        use crate::vectorlimit::{Part, VectorLimit};
        let mut parts = Vec::with_capacity(items.len());
        for (k, c) in items.iter().enumerate() {
            let c = c.substitute(&|name| (name == local).then(|| Expr::Var(var.to_string())));
            match self.limit_form(op, var, args, &c, false).map_err(|e| format!("{} つ目の成分: {e}", k + 1))? {
                LimitForm::Report(_, report) => parts.push(Part::One(report)),
                LimitForm::Pointwise(..) => return Err(POINTWISE_VECTOR.into()),
                LimitForm::Vector(_) => return Err("組の成分に組は書けません".into()),
            }
        }
        let curve = items
            .iter()
            .map(|c| {
                let e = self.limit_body(c).ok()?;
                crate::eval::Program::compile_with(&e, &[local], self.params).ok()
            })
            .collect::<Option<Vec<_>>>();
        Ok(Box::new(VectorLimit { vars: vec![var.to_string()], point: vec![point], side, sequence, parts, curve }))
    }

    /// 数列の極限の中身が、上の端が極限の変数の Σ（`@sum(k, a, n) 項`。項は n を使わない）なら、項の `Program` を 1 つ作り、
    /// 部分和を累積で求めて（[`crate::convergence::PartialSums`]）、添字 $2^{20}$ まで調べる（計画 `docs/plan-analysis.md` の X2）。
    /// Π（`@prod(k, a, n) 項`）も同じく、部分積を項の対数の和と負の項の数の累積で求める（文書 19 の EL10）。
    /// 項が n を使う・項を添字の変数だけの式にできない（数列の項 `a_(k)` など）ときは None（今までの道で調べる）
    fn partial_sum_limit(
        &mut self,
        body: &Expr,
        local: &str,
        var: &str,
        graph: bool,
        start: f64,
    ) -> Option<Result<(Option<crate::limit::Graph>, crate::limit::Report), String>> {
        let Expr::Binder { op, var: index, args, body: term } = body else { return None };
        let [lo, Expr::Var(hi)] = args.as_slice() else { return None };
        if !matches!(op.as_str(), "sum" | "prod") || hi != local || lo.uses_var(local) || term.uses_var(local) {
            return None;
        }
        let product = op == "prod";
        let stack_len = self.stack.len();
        let int_depth = self.int_depth;
        let prog = self.integer(lo, if product { "Π の範囲" } else { "Σ の範囲" }).ok().and_then(|lo| {
            let term = self.scalar(term).ok()?;
            let prog = crate::eval::Program::compile_with(&term, &[index], self.params).ok()?;
            // 部分積は項の対数の和を累積する（文書 19 の EL10。対数の作り方は ∞ までの積と同じ）
            let log = product.then(|| self.product_log(&term, index));
            Some((lo, prog, log))
        });
        self.stack.truncate(stack_len);
        self.int_depth = int_depth;
        let (lo, prog, log) = prog?;
        prog.used_params().iter().for_each(|p| note_param(p));
        let factor = log.map(|log| crate::product::Term { value: &prog, log, at: &[] });
        let mut sums = match &factor {
            Some(t) => crate::convergence::PartialSums::product(t, lo),
            None => crate::convergence::PartialSums::new(&prog, lo),
        };
        let result = {
            let mut sample = |ns: &[f64]| Ok(sums.values(ns));
            crate::limit::partial_sums(&mut sample, var, graph, start)
        };
        // 振動の幅が縮んでいく（ゆっくり収束しうる）列を「振動」と言わない（X3。Σ (−1)^k / ln(k + 1)）
        Some(result.map(|(curve, mut report)| {
            crate::convergence::settle_partial_sums(&mut report, &mut sums, start);
            // 部分和の外挿（10 桁ほど）と同じ値を、級数の加速がもっと細かく出せば、そちらを
            if let (false, crate::limit::Behavior::Value(v)) = (product, report.right) {
                if let Ok(w) = sum_to_infinity(&prog, lo, None) {
                    if (v - w).abs() <= 1e-8 * w.abs() {
                        report.right = crate::limit::Behavior::Value(w);
                    }
                }
            }
            (curve, report)
        }))
    }

    /// 入れ子の … を書き直した数列の極限（`@seqlim(m, ∞) #nest(m, 文脈, 種, 前置き, 確かめ)`。文書 19 の EL3）: 文脈・種・前置きを
    /// 命令列にして [`crate::nest::Nest`] で $m$ 段の打ち切りの値を計算し、数列の極限の判定に渡す。
    /// 種に単位元の無い入れ子（確かめが 1。`\cos(\cos(\cdots))`）は、値が出たら種 1, −1, 2 でも調べ、値が変われば読み方の行に知らせる（D11）。
    /// 座標を使う入れ子（$x^{x^{\cdots}}$。EL4）は、点ごとの極限の節（中身は展開した `#nest`。段 m を選んだ行（D13）は段の数が数）。
    /// 中身が `#nest` でなければ None
    fn nest_limit(&mut self, body: &Expr, local: &str, var: &str, graph: bool) -> Option<Result<LimitForm, String>> {
        let Expr::Op { op, args } = body else { return None };
        let [Expr::Var(m), context, seed, prefix, Expr::Num(check)] = args.as_slice() else { return None };
        if op != crate::nest::OP || m != local {
            return None;
        }
        Some(self.nest_report([context, seed, prefix], *check != 0.0, (local, var), graph))
    }

    fn nest_report(&mut self, parts: [&Expr; 3], check: bool, (local, var): (&str, &str), graph: bool) -> Result<LimitForm, String> {
        use crate::eval::Program;
        use crate::nest::{Nest, HOLE, INDEX};
        let stack_len = self.stack.len();
        let int_depth = self.int_depth;
        let expanded = parts.map(|e| self.scalar(e));
        self.stack.truncate(stack_len);
        self.int_depth = int_depth;
        let [context, seed, prefix] = expanded;
        let (context, seed, prefix) = (context?, seed?, prefix?);
        let mut names = Vec::new();
        for e in [&context, &seed, &prefix] {
            for n in self.free_names(e, "") {
                if n != HOLE && n != INDEX && !names.contains(&n) {
                    names.push(n);
                }
            }
        }
        // 座標を使う入れ子（EL4）: 点ごとの極限の節にする（`eval.rs` が座標ごとの入れ子の命令にする）
        if !names.is_empty() {
            let m = crate::nest::stage().map_or_else(|| Expr::Var(local.to_string()), Expr::Num);
            let body = Expr::Op { op: crate::nest::OP.into(), args: vec![m, context, seed, prefix, Expr::Num(f64::from(u8::from(check)))] };
            let args = vec![Expr::Num(f64::INFINITY), Expr::Num(0.0), Expr::Num(1.0), Expr::Num(1.0)];
            let node = Expr::Binder { op: crate::pointwise::OP.into(), var: local.to_string(), args, body: Box::new(body) };
            return Ok(LimitForm::Pointwise(node, names));
        }
        let step = Program::compile_with(&context, &[HOLE, INDEX], self.params)?;
        let start = Program::compile_with(&seed, &[INDEX], self.params)?;
        let outer = match &prefix {
            Expr::Var(v) if v == HOLE => None,
            _ => Some(Program::compile_with(&prefix, &[HOLE], self.params)?),
        };
        for p in [&step, &start].into_iter().chain(outer.as_ref()) {
            p.used_params().iter().for_each(|p| note_param(p));
        }
        // 不動点の道（計画 docs/plan-bugfix.md の 2.4）: 段がくり返しに入らなければ、最後の段から不動点 T* で極限を決める
        let slope = crate::nest::slope(&context, &[HOLE, INDEX], self.params);
        let nest = Nest::new(step, start, outer, context.uses_var(INDEX) || seed.uses_var(INDEX)).with_slope(slope);
        let run = |mut nest: Nest, graph: bool| {
            let mut sample = |ms: &[f64]| Ok(nest.values(ms));
            let mut result = crate::limit::sequence(&mut sample, var, graph, 1.0)?;
            let note = crate::nest::settle_report(&nest, &mut result.1);
            Ok::<_, String>((result, note))
        };
        let (result, note) = run(nest.clone(), graph)?;
        if let Some(note) = note {
            add_note(&note);
        }
        // D11: 種 0 の値が、ほかの種（1, −1, 2）の値と違えば知らせる（ほかの種で値が出ないものは比べない）
        if let (true, Ok(v)) = (check, result.1.value()) {
            for t0 in [1.0, -1.0, 2.0] {
                let Ok(w) = run(nest.with_seed(t0), false).and_then(|((_, r), _)| r.value()) else { continue };
                if v != w && !crate::limit::same_value(v, w) {
                    let num = crate::limit::number_text;
                    crate::ellipsis::record(crate::ellipsis::Reading {
                        shape: crate::ellipsis::Shape::Seed,
                        latex: format!("\\text{{種によって値が変わります（種 0 なら {}、種 {} なら {}）}}", num(v), num(t0), num(w)),
                        rewritten: String::new(),
                    });
                    break;
                }
            }
        }
        Ok(LimitForm::Report(result.0, result.1))
    }

    /// 1 行に $\sum_{k=a}^{\infty}$ か広義積分だけを書き、値が出なかった行（文書 2 の X3）: 部分和 $S_n$・$F(R)$ の極限として調べる。
    /// 項・中身が添字・積分の変数とパラメータだけの式でない、初めの項が実数でない、区間の中に積分できない点がある、などは None（今までの誤り）
    fn convergence_line(&mut self, e: &Expr) -> Option<Result<(crate::limit::Graph, crate::limit::Report), String>> {
        use crate::eval::Program;
        // 集合の上の Σ（文書 19 の EL14）: k ≥ a の集合は Σ の ∞ と同じパネル、素数全体は素数の部分和のパネル
        if let Expr::Op { op, args } = e {
            let ([vars, Expr::Cond(cond), body], "sumset") = (args.as_slice(), op.as_str()) else { return None };
            let names = Self::index_vars(vars).ok()?;
            let cond = index_condition("Σ", &names, cond).ok()?;
            return match self.unbounded_set(&names, &cond).ok()? {
                IndexSet::Arithmetic { from, step } => self.convergence_line(&arithmetic_binder(true, &names[0], from, step, body)),
                IndexSet::Primes { from } => {
                    let var = names[0].as_str();
                    let g = self.scalar(body).ok()?;
                    let f = Program::compile_with(&g, &[var], self.params).ok()?;
                    f.used_params().iter().for_each(|p| note_param(p));
                    mark_numeric();
                    let terms = |xs: &[f64]| -> Vec<f64> {
                        let mut out = vec![0.0; xs.len()];
                        f.eval_batch_real(&[xs], &mut out);
                        xs.iter().zip(out).map(|(x, v)| if *x < from as f64 { 0.0 } else { v }).collect()
                    };
                    let n = crate::primes::limit().max(2 * from.max(1) as u64);
                    // 行き先は残りの積分の発散で決まり、篩い終えた所によらないので、篩は時間で区切ってよい（値の行と同じ鍵。2.3）
                    let values: Vec<String> = f.used_params().iter().map(|p| format!("{p}={:?}", self.params.get(p))).collect();
                    let key = format!("true\u{1}{var}\u{1}{from}\u{1}{g:?}\u{1}{}", values.join(","));
                    let toward = match crate::primes::total_sliced(Some(&key), &terms, None, n).0 {
                        crate::primes::Total::NotShrinking { toward } => toward,
                        _ => None,
                    };
                    let index = ["n", "m", "N"].into_iter().find(|n| *n != var && !body.uses_var(n)).unwrap_or("n");
                    crate::primes::series_panel(&terms, toward, index, var)
                }
                IndexSet::Values(_) | IndexSet::Below { .. } => None,
            };
        }
        let Expr::Binder { op, var, args, body } = e else { return None };
        let [lo, hi] = args.as_slice() else { return None };
        // 結果の変数の名前（項・中身の文字と重ならないもの）
        // 部分和は S_n（ε–N の学習表示の N と重ならないように、小文字の n）、積分は F(R)
        let name = |names: &[&str]| names.iter().find(|n| *n != var && !body.uses_var(n)).map_or(names[0], |n| *n).to_string();
        let real = |v: Option<num_complex::Complex64>| v.filter(|v| v.im == 0.0).map(|v| v.re);
        match op.as_str() {
            "sum" => {
                if !matches!(self.scalar(hi).ok()?, Expr::Num(v) if v == f64::INFINITY) {
                    return None;
                }
                let a = self.integer(lo, "Σ の範囲").ok()?;
                // 項の中の終わりの無い和は、途中で打ち切った式になるので、部分和の極限には使えない
                if wide_sums::endless_inside(body, var) {
                    return None;
                }
                let g = self.scalar(body).ok()?;
                let f = Program::compile_with(&g, &[var], self.params).ok()?;
                f.used_params().iter().for_each(|p| note_param(p));
                // 初めの項が実数でない（極・複素数）なら、今までの「項が実数の値になりません」
                let ks: Vec<f64> = (0..64).map(|i| (a + i) as f64).collect();
                let mut first = vec![0.0; ks.len()];
                f.eval_batch_real(&[&ks], &mut first);
                if first.iter().any(|t| !t.is_finite()) {
                    return None;
                }
                mark_numeric();
                crate::convergence::series(&f, a, &name(&["n", "m", "N"]), var)
            }
            // ∞ までの積（文書 19 の EL15・D21）: 部分積 P_n の極限。複素数の項は、値を出す道の結果（振動）も渡す。
            // 実数の項は値を出す道をもう一度通らず（時間のため）、項が 1 に近づかないかだけ見る
            "prod" => {
                if !matches!(self.scalar(hi).ok()?, Expr::Num(v) if v == f64::INFINITY) {
                    return None;
                }
                let a = self.integer(lo, "Π の範囲").ok()?;
                if wide_sums::endless_inside(body, var) {
                    return None;
                }
                let g = self.scalar(body).ok()?;
                let f = Program::compile_with(&g, &[var], self.params).ok()?;
                f.used_params().iter().for_each(|p| note_param(p));
                let term = crate::product::Term { value: &f, log: self.product_log(&g, var), at: &[] };
                let first: Vec<f64> = (0..64).map(|i| (a + i) as f64).collect();
                let complex = self.complex_term(&g, &f) && term.values(&first).iter().any(|v| v.is_nan());
                let outcome = if complex {
                    crate::product::complex_product_to_infinity(&term, a)
                } else if crate::product::far_terms_not_to_one(&term, a) {
                    crate::product::ProdOutcome::NotToOne
                } else {
                    crate::product::ProdOutcome::Unknown
                };
                // 値にならない項（極）があれば、今までの誤り（実数の項は部分積が NaN になり、パネルの道が None を返す）
                if matches!(outcome, crate::product::ProdOutcome::NotReal) {
                    return None;
                }
                mark_numeric();
                crate::convergence::product(&term, a, &name(&["n", "m", "N"]), var, &outcome, complex)
            }
            "int" => {
                let end = |this: &Self, e: &Expr| -> Option<f64> {
                    match e {
                        Expr::Num(v) => Some(*v),
                        Expr::Neg(a) if matches!(&**a, Expr::Num(v) if v.is_infinite()) => Some(f64::NEG_INFINITY),
                        _ => real(this.constant_value(e)),
                    }
                };
                let (lo, hi) = (self.scalar(lo).ok()?, self.scalar(hi).ok()?);
                let (a, b) = (end(self, &lo)?, end(self, &hi)?);
                // 有限の範囲の累次積分は、端の極限の絵でなく値の状態（+∞ に発散）で答える
                if a.is_finite() && b.is_finite() && matches!(&**body, Expr::Binder { op, .. } if op == "int") {
                    return None;
                }
                let g = self.scalar(body).ok()?;
                let f = Program::compile_with(&g, &[var], self.params).ok()?;
                f.used_params().iter().for_each(|p| note_param(p));
                // 区間の中の積分できない点（1/(x − 1) の 1・tan の π/2）があれば、今までの誤り（端の極限ではない）
                let found = crate::breakpoints::find(&g, var, self.params, a, b);
                if found.too_many_singular {
                    return None;
                }
                let mut h = |ts: &[f64], out: &mut [f64]| f.eval_batch_real(&[ts], out);
                for &p in found.points.iter().filter(|p| a < **p && **p < b) {
                    let width = 1e-3 * p.abs().max(1.0);
                    if [1.0, -1.0].iter().any(|&dir| crate::quad::end_check(&mut h, p, dir, width).is_some()) {
                        return None;
                    }
                }
                mark_numeric();
                crate::convergence::improper(&f, a, b, &name(&["R", "T", "U"]), var, view_x())
            }
            _ => None,
        }
    }

    fn limit_samples(&mut self, body: &Expr, var: &str, xs: &[f64]) -> Result<Vec<f64>, String> {
        self.limit_samples_at(body, &[var], &[xs.to_vec()])
    }

    /// 中身 `body` の、変数 `vars` を `cols`（変数ごとの位置の列）の値にした標本（標本ごとに展開して積分・Σ を計算する）
    fn limit_samples_at(&mut self, body: &Expr, vars: &[&str], cols: &[Vec<f64>]) -> Result<Vec<f64>, String> {
        let count = cols.first().map_or(0, Vec::len);
        self.limit_samples_left = self.limit_samples_left.checked_sub(count)
            .ok_or(crate::sampled::BUDGET)?;
        let previous_probe = std::mem::take(&mut self.probing_limit);
        self.limit_sample_depth += 1;
        let stack_len = self.stack.len();
        let int_depth = self.int_depth;
        let values = (0..count).map(|j| {
            if cols.iter().any(|c| !c[j].is_finite()) { return Ok(f64::NAN); }
            let at_x = |name: &str| vars.iter().position(|v| *v == name).map(|i| Expr::Num(cols[i][j]));
            let result = self.scalar(&body.substitute(&at_x));
            self.stack.truncate(stack_len);
            self.int_depth = int_depth;
            let value = match result {
                Ok(value) => value.substitute(&at_x),
                Err(e) if arithmetic_sample_error(&e) => return Ok(f64::NAN),
                Err(e) => return Err(e),
            };
            let p = crate::eval::Program::compile_with(&value, &[], self.params)?;
            p.used_params().iter().for_each(|p| note_param(p));
            let mut out = [num_complex::Complex64::default()];
            p.eval_batch(&[], &mut out);
            Ok(crate::limit::real_sample(out[0]))
        }).collect();
        self.limit_sample_depth -= 1;
        self.probing_limit = previous_probe;
        values
    }

    fn apply_at_limit_sample(&mut self, name: &str, actual: &[Expr]) -> Result<Option<Val>, String> {
        let Some(Def::Function { args, body }) = self.defs.get(name).cloned() else { return Ok(None) };
        if args.len() != actual.len() { return Ok(None); }
        let mut values = Vec::with_capacity(actual.len());
        for arg in actual {
            let arg = self.scalar(arg)?;
            let Some(v) = self.constant_value(&arg).filter(|v| v.im == 0.0) else { return Ok(None) };
            values.push(Expr::Num(v.re));
        }
        self.enter(name)?;
        let stack_len = self.stack.len() - 1;
        let expr = body.substitute(&|v| args.iter().position(|a| a == v).map(|i| values[i].clone()));
        let result = self.val(&expr);
        self.stack.truncate(stack_len);
        result.map(Some)
    }

    /// 定積分 $\int_a^b g(t)\,dt$ を、区間を 2 つに分けたガウス・ルジャンドルの重み付きの和にする（2 重目は 8 点 × 2）。
    /// 端 a, b は式のまま（x を使ってよい）。∞ の端は変数変換で有限の区間にする:
    /// $[a, \infty)$ は $t = a + \frac{s}{1-s}$、$(-\infty, b]$ は $t = b - \frac{s}{1-s}$（$s \in [0, 1)$）、
    /// $(-\infty, \infty)$ は $(-\infty, 0]$ と $[0, \infty)$ に分ける
    /// ラプラス変換 `@laplace(t) f`・逆変換 `@ilaplace(s) F`（文書 8 の OD1）。答えは x の関数（横軸を s・t として描く）。
    /// 厳密値の道で変換できれば、その式（変換は収束する x > σ だけ）。できなければ、変換は $\int_0^\infty e^{-xt}f\,dt$ の数値積分、
    /// 逆変換はエラー（数値の逆変換は振動する関数で誤った線を描くので使わない）
    fn laplace(&mut self, inverse: bool, var: &str, args: &[Expr], body: &Expr) -> Result<Expr, String> {
        if !args.is_empty() {
            return Err(if inverse { "逆ラプラス変換は @ilaplace(s) F の形で書いてください" } else { "ラプラス変換は @laplace(t) f の形で書いてください" }.into());
        }
        // 1 変数の関数の名前だけ（\mathcal{L}\{f\}(s)。文書 21 の RD11）は、その関数を変換の変数で呼んだもの f(t)
        let applied;
        let body = match body {
            Expr::Var(n) if function_arity(n) == Some(1) => {
                applied = Expr::Apply { name: n.clone(), primes: 0, args: vec![Expr::Var(var.to_string())] };
                &applied
            }
            _ => body,
        };
        if body.uses_var("x") {
            return Err("ラプラス変換の中では x を使えません（答えを x の関数として描きます）".into());
        }
        let mut local = "#laplace".to_string();
        while body.uses_var(&local) {
            local.push('#');
        }
        let inner = body.substitute(&|name| (name == var).then(|| Expr::Var(local.clone())));
        let expanded = self.scalar(&inner)?;
        if let Some((value, sigma)) = crate::exact::laplace::numeric_form(&expanded, &local, inverse, self.params) {
            let engine = crate::exact::latex::to_engine(&value);
            if let Ok(parsed) = crate::parser::parse(&engine) {
                let f = self.scalar(&parsed)?;
                return Ok(match sigma {
                    // x > σ だけで値を出す（[`Func::Guard`] は 2 つ目が 0 以上のときだけ値を通す）
                    Some(s) => {
                        let margin = crate::diff::sub(crate::diff::sub(Expr::Var("x".into()), Expr::Num(s.to_f64().value())), Expr::Num(1e-300));
                        Expr::Call(crate::functions::Func::Guard, vec![f, margin])
                    }
                    None => f,
                });
            }
        }
        if inverse {
            return Err("逆ラプラス変換は、s の有理関数（と e^{−as} を掛けた形。分子の次数は分母の次数まで）だけ描けます".into());
        }
        let kernel = Expr::Call(crate::functions::Func::Exp, vec![Expr::Neg(Box::new(Expr::Bin(BinOp::Mul, Box::new(Expr::Var("x".into())), Box::new(Expr::Var(local.clone())))))]);
        let integrand = Expr::Bin(BinOp::Mul, Box::new(kernel), Box::new(expanded));
        self.integral(&local, &[Expr::Num(0.0), Expr::Num(f64::INFINITY)], &integrand)
    }

    /// デルタ関数を含む定積分 $\int_a^b \bigl(r(x) + \sum_k g_k(x)\,\delta(u_k(x))\bigr)dx$（$u_k$ は 1 次式 $cx + d$）:
    /// $\int_a^b r\,dx + \sum_k \frac{g_k(x_k)}{\lvert c\rvert}$（$x_k = -d/c$ が区間の中の項だけ）。端が数なら、端の上の $x_k$ は誤り。
    /// 端が変数（$\int_0^x$）なら、区間の中かを $\operatorname{H}(b - x_k) - \operatorname{H}(a - x_k)$ の式にする（端の上は重さの半分。$H(0) = \frac12$）。
    /// 1 次式でない中身・不定積分は誤り
    fn sifted_integral(&mut self, var: &str, args: &[Expr], body: &Expr) -> Result<Expr, String> {
        const MSG: &str = SIFTED;
        let [lo, hi] = args else { return Err(MSG.into()) };
        let (lo, hi) = (self.scalar(lo)?, self.scalar(hi)?);
        let ends = match (self.numeric_value(&lo), self.numeric_value(&hi)) {
            (Some(a), Some(b)) if a.im == 0.0 && b.im == 0.0 && !a.re.is_nan() && !b.re.is_nan() => Some((a.re, b.re)),
            (Some(_), Some(_)) => return Err(MSG.into()),
            _ => None,
        };
        let (rest, deltas) = split_dirac(body).ok_or_else(|| MSG.to_string())?;
        // 3 点の値だけでは、|x| − 1 も 1 次式に見えるので、傾きが変わらないことを式で確かめる
        for (_, u) in &deltas {
            if self.scalar(u).ok().and_then(|u| crate::diff::diff(&u, var).ok()).is_none_or(|d| d.uses_var(var)) {
                return Err(MSG.into());
            }
        }
        let mut at = |e: &Expr, x: f64| -> Result<f64, String> {
            let v = e.substitute(&|name| (name == var).then(|| Expr::Num(x)));
            let v = self.scalar(&v)?;
            match self.constant_value(&v) {
                Some(c) if c.im == 0.0 => Ok(c.re),
                _ => Err(MSG.to_string()),
            }
        };
        let mut spike = Expr::Num(0.0);
        for (g, u) in &deltas {
            let (u0, u1, u2) = (at(u, 0.0)?, at(u, 1.0)?, at(u, 2.0)?);
            let c = u1 - u0;
            if c == 0.0 || ((u2 - u1) - c).abs() > 1e-12 * c.abs().max(u0.abs()) {
                return Err(MSG.into());
            }
            let x0 = -u0 / c;
            let weight = at(g, x0)? / c.abs();
            let inside = match ends {
                Some((a, b)) => {
                    let near = |e: f64| (x0 - e).abs() <= 1e-12 * x0.abs().max(1.0);
                    if near(a) || near(b) {
                        return Err("デルタ関数の位置が積分の端にあるので、値が決まりません".into());
                    }
                    Expr::Num(if x0 > a.min(b) && x0 < a.max(b) { if b > a { 1.0 } else { -1.0 } } else { 0.0 })
                }
                None => {
                    let step = |e: &Expr| Expr::Call(Func::Heaviside, vec![crate::diff::sub(e.clone(), Expr::Num(x0))]);
                    crate::diff::sub(step(&hi), step(&lo))
                }
            };
            spike = crate::diff::add(spike, crate::diff::mul(Expr::Num(weight), inside));
        }
        if matches!(rest, Expr::Num(v) if v == 0.0) {
            return Ok(spike);
        }
        let smooth = self.integral(var, &[lo, hi], &rest)?;
        Ok(crate::diff::add(smooth, spike))
    }

    /// 段・折れ目のある、区分ごとに多項式の関数の定積分（[`crate::piecewise`]）と、開いた両端・中身。ほかの形は None
    pub(crate) fn pieced_integral(&mut self, var: &str, lo: &Expr, hi: &Expr, body: &Expr) -> Option<(crate::piecewise::Q, [Expr; 3])> {
        if lo.infinity_sign().is_some() || hi.infinity_sign().is_some() || has_integral(body) || !hides_steps(body) {
            return None;
        }
        let before = (approximate(), numeric_used());
        let found = isolated(|| {
            let (lo, hi, f) = (self.scalar(lo).ok()?, self.scalar(hi).ok()?, self.scalar(body).ok()?);
            crate::piecewise::integral(&f, var, &lo, &hi, self.params).map(|v| (v, [lo, hi, f]))
        });
        debug_assert_eq!(before, (approximate(), numeric_used()));
        let (v, exprs) = found?;
        // 値になって消えたスライダーも、使ったものに数える
        let mut names = Vec::new();
        exprs.iter().for_each(|e| e.collect_vars(&mut names));
        names.retain(|n| self.params.contains_key(n));
        note_params(&names);
        Some((v, exprs))
    }

    /// 上と下の端が同じ積分 $\int_a^af(x)\,dx$ は、中身が a で有限と言えるときだけ 0（$\int_0^0\frac{dx}x$ は None）
    pub(crate) fn empty_integral(&mut self, var: &str, lo: &Expr, hi: &Expr, body: &Expr) -> Option<Expr> {
        if lo.infinity_sign().is_some() || hi.infinity_sign().is_some() || has_integral(body) {
            return None;
        }
        let same = isolated(|| Some((self.scalar(lo).ok()?, self.scalar(hi).ok()?)).filter(|(a, b)| a == b).map(|p| p.0))?;
        let at = isolated(|| self.scalar(body).ok())?.substitute(&|v: &str| (v == var).then(|| same.clone()));
        if !crate::value::surely_finite(&at, self.params) {
            return None;
        }
        // 0 になって消えたスライダーも、使ったものに数える
        let mut names = Vec::new();
        [&same, &at].iter().for_each(|e| e.collect_vars(&mut names));
        names.retain(|n| self.params.contains_key(n));
        note_params(&names);
        Some(Expr::Num(0.0))
    }

    /// 式の形だけで決まる定積分の値（[`crate::exact_zero`]）。0 のときと、丸めない展開（[`expand_exactly`]）で値が式に書けるとき
    fn known_integral(&mut self, var: &str, lo: &Expr, hi: &Expr, body: &Expr) -> Option<Expr> {
        // 入れ子は、中の積分を数値にしてしまうので見ない。極限を探す点ごとの積分も、式の形では決まらない
        let endless = |e: &Expr| e.infinity_sign().is_some();
        if self.int_depth > 0 || self.limit_sample_depth > 0 || self.probing_limit || endless(lo) || endless(hi) || has_integral(body) || self.params.values().any(|v| v.im != 0.0) {
            return None;
        }
        let saved = (approximate(), numeric_used(), ROUNDED.with(|r| r.get()));
        APPROX.with(|a| *a.borrow_mut() = false);
        NUMERIC.with(|n| n.set(false));
        ROUNDED.with(|r| r.set(false));
        let exact = crate::diff::exact_only();
        let found = trial(|| {
            let (lo, hi, body) = crate::diff::exactly(|| Some((self.scalar(lo).ok()?, self.scalar(hi).ok()?, self.scalar(body).ok()?)))?;
            if approximate() || numeric_used() || ROUNDED.with(|r| r.get()) {
                return None;
            }
            let calc = crate::exact_zero::Calc::new(&|_| false);
            let v = calc.integral(var, &lo, &hi, &body)?;
            // 奇関数の大きな項（sinh t⁵）が消えて定数だけ残るものも、数値の和の打ち消しの残りでなく、ちょうどの値に
            let constant = || calc.even_part(var, &lo, &hi, &body).is_some_and(|r| !r.uses_var(var));
            (exact || v == Expr::Num(0.0) || constant()).then_some(v)
        });
        APPROX.with(|a| *a.borrow_mut() = saved.0);
        NUMERIC.with(|n| n.set(saved.1));
        ROUNDED.with(|r| r.set(saved.2));
        found
    }

    fn integral(&mut self, var: &str, args: &[Expr], body: &Expr) -> Result<Expr, String> {
        // デルタ関数は今の道では x ≠ 0 で 0 なので、そのまま数値積分すると重さを黙って落とす。
        // 端が数の定積分で、δ(1 次式) が項の因子なら、その項は g(x₀)/|c|（定義どおり）、残りをふつうに積分する
        let opened = hides_dirac(body).then(|| self.scalar(body)).transpose()?.filter(has_dirac);
        let body = opened.as_ref().unwrap_or(body);
        if has_dirac(body) {
            // δ(1 次式) は今までの道、ほかは根ごとの重みの和（文書 41 の CG1）
            return match self.sifted_integral(var, args, body) {
                Err(e) if e == SIFTED && args.len() == 2 => crate::views::measure::spikes::integral(self, var, args, body),
                r => r,
            };
        }
        if args.is_empty() {
            return self.indefinite(var, body);
        }
        let [lo, hi] = args else { return Err("積分の範囲を書いてください（∫_0^1 の形）".into()) };
        if let Some(v) = self.indicated(var, args, body)? {
            return Ok(v);
        }
        if let Some(v) = self.deep_integral(var, args, body)? {
            return Ok(v);
        }
        // 段・折れ目で割った区間ごとの多項式（⌊・⌋・sign・|・|・場合分け）は、割って正確に足す
        if let Some(v) = self.pieced_integral(var, lo, hi, body).and_then(|v| v.0.expr()) {
            return Ok(v);
        }
        if let Some(v) = self.empty_integral(var, lo, hi, body) {
            return Ok(v);
        }
        // 奇関数の対称な区間の積分など、式の形で値がちょうど決まるもの（数値の印を立てない。文書 33）
        if let Some(v) = self.known_integral(var, lo, hi, body) {
            return Ok(v);
        }
        mark_numeric();
        if self.probing_limit
            && (uses_internal_var(lo, None) || uses_internal_var(hi, None) || uses_internal_var(body, Some(var)))
        {
            return Err(LIMIT_INTEGRAL_SAMPLE.into());
        }
        if self.int_depth >= 3 {
            return Err("積分の入れ子は 3 重までにしてください".into());
        }
        let (lo, hi) = (self.scalar(lo)?, self.scalar(hi)?);
        // 端が複素数の ∫_a^b f(z) dz: a から b への線分の上の複素積分（文書 6 の Z1）
        if let (Some(a), Some(b)) = (self.constant_value(&lo), self.constant_value(&hi)) {
            if a.im != 0.0 || b.im != 0.0 {
                let c = crate::contour::polyline(&[lo, hi])?;
                return self.contour_integral(&c, body, var, false);
            }
        }
        if self.limit_sample_depth > 0 {
            if let Some(value) = self.wide_integral_primitive(var, &lo, &hi, body) {
                return Ok(Expr::Num(value));
            }
        }
        if let Some(v) = self.complex_tail_integral(var, &lo, &hi, body)? {
            return Ok(v);
        }
        // 値が定数になる積分は、適応型の積分で 1 つの数にする（決まった点の和より、ずっと正確）。値が複素数のこともある（文書 6 の Z2）
        if let Some(v) = self.closed_integral(var, &lo, &hi, body)? {
            return Ok(if v.im == 0.0 { Expr::Num(v.re) } else { crate::diff::add(Expr::Num(v.re), crate::diff::mul(Expr::Num(v.im), Expr::Const(crate::parser::Constant::I))) });
        }
        // 座標を含む積分の中身が、積分の変数の 1 次式の所で跳ぶ・折れる（sign(x − t)・|x − t|・場合分けの t < x）なら、
        // その根で区間を分ける（文書 22 の RC7。決まった点の和では、跳びが点と点の間を動いて誤差の見積もりが大きくなる）
        if self.int_depth == 0 && !self.jump_split && !has_integral(body) {
            if let Some(v) = self.pointwise_integral(var, &lo, &hi, body)? {
                return Ok(v);
            }
            if let Some(v) = self.mended_integral(var, &lo, &hi, body)? {
                return Ok(v);
            }
            if let Some(v) = self.jump_split_integral(var, &lo, &hi, body)? {
                return Ok(v);
            }
        }
        let inf = |e: &Expr| match e {
            Expr::Num(v) if v.is_infinite() => Some(v.signum()),
            Expr::Neg(a) => match &**a {
                Expr::Num(v) if v.is_infinite() => Some(-v.signum()),
                _ => None,
            },
            _ => None,
        };
        let num = Expr::Num;
        // 節を作るときに定数をその場で計算する（端が数なら、積分の点の位置が数 1 つになる。3 重積分の式の大きさを抑える）
        let b = |op: BinOp, x: Expr, y: Expr| match op {
            BinOp::Add => crate::diff::add(x, y),
            BinOp::Sub => crate::diff::sub(x, y),
            BinOp::Mul => crate::diff::mul(x, y),
            BinOp::Div => crate::diff::div(x, y),
            BinOp::Pow => crate::diff::pow(x, y),
        };
        // 片方の端が ±∞ で、もう片方の端が 0 の向こう側に来うる（式か、0 の向こう側の数）なら、0 で 2 つに分ける
        // （文書 22 の RC14。#363）: (−∞, b] = (−∞, min(b, 0)] + [min(b, 0), b]、[a, ∞) = [a, max(a, 0)] + [max(a, 0), ∞)。
        // (−∞, b] の変換 t = b − s/(1−s) では、b > 0 のとき中身の山（e^{−t²} の t = 0）が s の区間の真ん中へ動き、
        // ガウス・クロンロッドの 15 点の和と 7 点の和の差（誤差の見積もり）が許しを超えて値を出さなかった（値そのものは 10⁻⁷ まで合っていた）。
        // 分ければ、半無限の側の変換の形が b によらず、端の点の集まる s = 0 に山が来る（RC7 の (−∞, ∞) の分け方と同じ考え）。
        // 半無限の側の端 min(b, 0)・max(a, 0) は、もう分けない（[`surely_signed`]）
        if self.int_depth == 0 && !has_integral(body) {
            let split = match (inf(&lo), inf(&hi)) {
                (Some(-1.0), None) if !surely_signed(&hi, -1.0) => Some(Expr::Call(crate::functions::Func::Min, vec![hi.clone(), num(0.0)])),
                (None, Some(1.0)) if !surely_signed(&lo, 1.0) => Some(Expr::Call(crate::functions::Func::Max, vec![lo.clone(), num(0.0)])),
                _ => None,
            };
            if let Some(c) = split {
                let c = match self.constant_value(&c) {
                    Some(v) if v.im == 0.0 => num(v.re),
                    _ => c,
                };
                let left = self.integral(var, &[lo.clone(), c.clone()], body)?;
                let right = self.integral(var, &[c, hi.clone()], body)?;
                return Ok(b(BinOp::Add, left, right));
            }
        }
        let s = Expr::Var("#s".into());
        let one_minus_s = b(BinOp::Sub, num(1.0), s.clone());
        // 置き換え: t = φ(s)、dt = φ'(s) ds。s の範囲 [s0, s1]
        let (phi, dphi, s0, s1) = match (inf(&lo), inf(&hi)) {
            (None, None) => (s.clone(), num(1.0), lo.clone(), hi.clone()),
            (None, Some(1.0)) | (Some(-1.0), None) => {
                // [a, ∞) と (−∞, b]
                let (base, dir) = if inf(&hi).is_some() { (lo.clone(), BinOp::Add) } else { (hi.clone(), BinOp::Sub) };
                let u = b(BinOp::Div, s.clone(), one_minus_s.clone());
                let jac = b(BinOp::Div, num(1.0), b(BinOp::Pow, one_minus_s.clone(), num(2.0)));
                (b(dir, base, u), jac, num(0.0), num(1.0))
            }
            (Some(-1.0), Some(1.0)) => {
                // (−∞, ∞) は (−∞, 0] と [0, ∞) に分ける（1 つの変換 t = s/(1−s²) より、ずっと誤差が小さい）
                let neg_inf = Expr::Neg(Box::new(num(f64::INFINITY)));
                let left = self.integral(var, &[neg_inf, num(0.0)], body)?;
                let right = self.integral(var, &[num(0.0), num(f64::INFINITY)], body)?;
                return Ok(b(BinOp::Add, left, right));
            }
            (Some(1.0), _) | (_, Some(-1.0)) => {
                return Err("積分の端の ∞ の向きを確かめてください（下の端に ∞、上の端に −∞ は書けません）".into())
            }
            _ => return Err("積分の範囲を確かめてください".into()),
        };
        if self.int_depth == 0 && !has_integral(body) {
            // いちばん外側の積分は、誤差を見積もれる形にする（計画 stage2b の 2.5 (a)。#113）。
            // 中に積分がある入れ子は、式が大きくなりすぎる（コンパイルが 10 倍）ので、今までの点の和のまま
            self.end_checks(var, &lo, &hi, body)?;
            // 区間の中の、積分できない極 c（1/t の 0 など）: 端が c をはさむ・c に乗る x では値を出さない。
            // 点ごとの和は c の両側が打ち消し合って有限の値になる（∫_1^{−1} 1/t dt が 0 になる。#167）
            let poles = if inf(&lo).is_none() && inf(&hi).is_none() { self.interior_poles(var, &lo, &hi, body) } else { Vec::new() };
            let mut value = self.integral_checked(var, body, &phi, &dphi, s0, s1, false)?;
            for c in poles {
                // (c − a)(c − b) ≤ 0（c が端の間か端の上）なら NaN（[`Func::Guard`] は 2 つ目が 0 以上のときだけ値を通す）
                let outside = b(BinOp::Mul, b(BinOp::Sub, num(c), lo.clone()), b(BinOp::Sub, num(c), hi.clone()));
                value = Expr::Call(crate::functions::Func::Guard, vec![value, b(BinOp::Sub, outside, num(1e-300))]);
            }
            return Ok(value);
        }
        // 入れ子の深さごとの点の数（2 区間それぞれ）。3 重積分で被積分関数を 32 × 16 × 8 = 4,096 回計算する
        let (nodes, weights) = gauss_legendre([16, 8, 4][self.int_depth.min(2)]);
        // 区間 [s0, s1] を 2 つに分ける: 幅の半分 h、j 番目の中点 m_j
        let h = b(BinOp::Div, b(BinOp::Sub, s1, s0.clone()), num(2.0));
        let half_h = b(BinOp::Div, h.clone(), num(2.0));
        self.int_depth += 1;
        // 先に中身を記号のまま展開する（中の微分・差分は、積分の変数の式になる）。できなければ点ごとに展開する
        let symbolic = self.scalar(body).ok();
        let mut terms = Vec::new();
        let mut nodes_count = 0;
        for j in 0..2 {
            let mid = b(BinOp::Add, s0.clone(), b(BinOp::Mul, num(j as f64 + 0.5), h.clone()));
            for (xi, w) in nodes.iter().zip(&weights) {
                let sk = b(BinOp::Add, mid.clone(), b(BinOp::Mul, num(*xi), half_h.clone()));
                let at_s = |e: &Expr| e.substitute(&|v: &str| (v == "#s").then(|| sk.clone()));
                let t = at_s(&phi);
                let put = |e: &Expr| e.substitute(&|v: &str| (v == var).then(|| t.clone()));
                let g = match &symbolic {
                    Some(s) => put(s),
                    None => match self.scalar(&put(body)) {
                        Ok(g) => g,
                        Err(e) => {
                            self.int_depth -= 1;
                            return Err(e);
                        }
                    },
                };
                let term = b(BinOp::Mul, num(*w), b(BinOp::Mul, g, at_s(&dphi)));
                nodes_count += term.node_count();
                if nodes_count > MAX_NODES {
                    self.int_depth -= 1;
                    return Err("積分の式が大きくなりすぎます（入れ子を減らしてください）".into());
                }
                terms.push(term);
            }
        }
        self.int_depth -= 1;
        Ok(b(BinOp::Mul, half_h, balanced(terms, BinOp::Add)))
    }

    /// 変数の端の積分（いちばん外側）: $s \in [s_0, s_1]$ を $s = s_0 + (s_1 - s_0)\frac{1 - \cos \pi u}{2}$ と置き換えて端に点を集め
    /// （端の $\frac{1}{\sqrt t}$ がなめらかになる）、$u$ の 8 区間（曲面は 4 区間。両端に向かって幅を半分ずつ）ごとにガウス・クロンロッドの 15 点の和 K と、同じ点の 7 点の和 G を作る。
    /// $|K - G| > 10^{-5}(1 + |G|)$ の点（振動が速くて点が足りない所）は、値を出さない（NaN。グラフが途切れる）。
    /// `even` なら端に点を集めず、$s = s_0 + (s_1 - s_0)u$ を等分した区間で見る（端に特異点の無い中身で、山が区間のどこに来るか
    /// 分からないとき。#376）。座標で動く山の曲面（[`crate::breakpoints::smooth_moving_peak`]）は、渡されなくてもそうする
    #[allow(clippy::too_many_arguments)]
    fn integral_checked(&mut self, var: &str, body: &Expr, phi: &Expr, dphi: &Expr, s0: Expr, s1: Expr, even: bool) -> Result<Expr, String> {
        use crate::functions::Func;
        use crate::quad::{WG, WGK, XGK};
        let num = Expr::Num;
        let b = |op: BinOp, x: Expr, y: Expr| match op {
            BinOp::Add => crate::diff::add(x, y),
            BinOp::Sub => crate::diff::sub(x, y),
            BinOp::Mul => crate::diff::mul(x, y),
            BinOp::Div => crate::diff::div(x, y),
            BinOp::Pow => crate::diff::pow(x, y),
        };
        // u の区間: 両端に向かって幅を半分ずつにする（端の近くの山 e^{−t²}・端の特異点を、x が大きくても捉える）。
        // 曲面（端か中身が座標を 2 つ以上使う）は点の数が多いので 4 区間、曲線は 8 区間
        let mut used = Vec::new();
        for e in [body, phi, &s0, &s1] {
            e.collect_vars(&mut used);
        }
        let coords = used.iter().filter(|v| v.as_str() != var && !v.starts_with('#') && !self.params.contains_key(v.as_str())).count();
        let plain = matches!(phi, Expr::Var(v) if v == "#s") && matches!(dphi, Expr::Num(d) if *d == 1.0);
        self.int_depth += 1;
        let symbolic = self.scalar(body).ok();
        self.int_depth -= 1;
        // 端が式の動く山の曲面 z = ∫_0^x e^{−(t−y)²} dt（#376）: 山は区間のどこにでも来るので、端に点を集めると真ん中の山で点が足りず、
        // ±10 の範囲の角で値なしになった（値そのものは 10⁻⁸ まで合っていた）。等分なら ±12 まですべての点で値が出る。点の数は同じ。
        // 端を窓に寄せた曲面（[`crate::breakpoints::vanishing_window`]）の小区間（幅の 8〜16 倍まで）も、同じ理由で等分にする
        let even = even
            || coords >= 2
                && plain
                && symbolic.as_ref().is_some_and(|g| {
                    crate::breakpoints::vanishing_window(g, var, 8.0).is_some()
                        || !self.jump_split && crate::breakpoints::smooth_moving_peak(g, var, self.params)
                });
        let cuts: &[f64] = match (coords >= 2, even) {
            (true, false) => &[0.0, 0.125, 0.5, 0.875, 1.0],
            (true, true) => &[0.0, 0.25, 0.5, 0.75, 1.0],
            (false, false) => &[0.0, 0.0625, 0.125, 0.25, 0.5, 0.75, 0.875, 0.9375, 1.0],
            (false, true) => &[0.0, 0.125, 0.25, 0.375, 0.5, 0.625, 0.75, 0.875, 1.0],
        };
        // 分けた小区間（[`Self::split_sum`]）で端が式なら、点の位置を s₀(1 − c) + s₁c、幅 s₁ − s₀ を和の外に出す
        // （点ごとに端の式を 1 回ずつ。座標で動く山の端 min(max(x − 0.28, 0), 10) が点ごとに 3 回写されて、展開した式が大きくなった。#366）。
        // 端が数の小区間・分けない積分は今までどおり（点の位置は 1 つの数）
        let compact = even || self.jump_split && plain && !(matches!(s0, Expr::Num(_)) && matches!(s1, Expr::Num(_)));
        let width = b(BinOp::Sub, s1.clone(), s0.clone());
        self.int_depth += 1;
        // u での被積分関数の値 g(u) ds/du（compact なら ds/du の幅を除いたもの）
        let node = |this: &mut Self, u: f64| -> Result<Expr, String> {
            let q = std::f64::consts::PI * u;
            let (c, dc) = if even { (u, 1.0) } else { (0.5 * (1.0 - q.cos()), 0.5 * std::f64::consts::PI * q.sin()) };
            let (sk, jac_u) = if compact {
                (b(BinOp::Add, b(BinOp::Mul, num(1.0 - c), s0.clone()), b(BinOp::Mul, num(c), s1.clone())), num(dc))
            } else {
                (
                    b(BinOp::Add, s0.clone(), b(BinOp::Mul, num(c), width.clone())),
                    b(BinOp::Mul, num(0.5 * std::f64::consts::PI * q.sin()), width.clone()),
                )
            };
            let at_s = |e: &Expr| e.substitute(&|v: &str| (v == "#s").then(|| sk.clone()));
            let t = at_s(phi);
            let put = |e: &Expr| e.substitute(&|v: &str| (v == var).then(|| t.clone()));
            let g = match &symbolic {
                Some(s) => put(s),
                None => this.scalar(&put(body))?,
            };
            Ok(b(BinOp::Mul, g, b(BinOp::Mul, at_s(dphi), jac_u)))
        };
        let mut kronrod = Vec::new();
        let mut gauss = Vec::new();
        let mut size = 0;
        for p in 0..cuts.len() - 1 {
            let (u0, u1) = (cuts[p], cuts[p + 1]);
            let (c, h) = (0.5 * (u0 + u1), 0.5 * (u1 - u0));
            let mid = match node(self, c) {
                Ok(e) => e,
                Err(e) => {
                    self.int_depth -= 1;
                    return Err(e);
                }
            };
            kronrod.push(b(BinOp::Mul, num(h * WGK[7]), mid.clone()));
            gauss.push(b(BinOp::Mul, num(h * WG[3]), mid));
            for j in 0..7 {
                let pair = match (node(self, c - h * XGK[j]), node(self, c + h * XGK[j])) {
                    (Ok(l), Ok(r)) => b(BinOp::Add, l, r),
                    (Err(e), _) | (_, Err(e)) => {
                        self.int_depth -= 1;
                        return Err(e);
                    }
                };
                size += pair.node_count();
                if size > MAX_NODES {
                    self.int_depth -= 1;
                    return Err("積分の式が大きくなりすぎます（入れ子を減らしてください）".into());
                }
                kronrod.push(b(BinOp::Mul, num(h * WGK[j]), pair.clone()));
                if j % 2 == 1 {
                    gauss.push(b(BinOp::Mul, num(h * WG[j / 2]), pair));
                }
            }
        }
        self.int_depth -= 1;
        let (k, g) = (balanced(kronrod, BinOp::Add), balanced(gauss, BinOp::Add));
        let (k, g) = if compact { (b(BinOp::Mul, width.clone(), k), b(BinOp::Mul, width, g)) } else { (k, g) };
        // 余裕 m = 10⁻⁵ (1 + |G|) − |K − G| が 0 以上なら K、そうでなければ NaN（[`Func::Guard`]。場合分け [`Func::Piece`] にすると、
        // 値が飛ぶ所を探す処理が曲面の全体で動いて、描くのが 70 倍遅くなる。√min(0, m) を足すと、微分が NaN になる）。
        // |K − G| は 7 点の和の誤差なので、K の誤差はずっと小さい（QUADPACK の見積もり (200 |K − G|)^{1.5} で 10⁻⁴ 程度まで）。
        // 許しの大きさは |K| でなく |G| で測る（式の中の K の写しが 3 つから 2 つに減る。許しの差は 10⁻⁵ |K − G| だけ。#376）
        let margin = b(
            BinOp::Sub,
            b(BinOp::Mul, num(1e-5), b(BinOp::Add, num(1.0), Expr::Call(Func::Abs, vec![g.clone()]))),
            Expr::Call(Func::Abs, vec![b(BinOp::Sub, k.clone(), g)]),
        );
        add_note("変数の端の積分は近似です。誤差の見積もりが大きい点（振動が速い所など）は、値を出さずに描きません");
        Ok(Expr::Call(Func::Guard, vec![k, margin]))
    }

    /// 端に ∞ のある、中身の値が複素数の積分 $\int_{-\infty}^\infty f(x)e^{-2\pi ix\xi}\,dx$（文書 36 の RG3。定義で書いたフーリエ変換）:
    /// 実部と虚部を、点ごとに積む節（[`crate::pointwise::integral`]）にする。ξ が座標・定義の引数でも、数でも同じ道（数ならここで値にする）。
    /// 決まった点の和では、振動する複素数の中身の誤差の見積もりが大きく、値が出なかった。中身が実数なら None
    fn complex_tail_integral(&mut self, var: &str, lo: &Expr, hi: &Expr, body: &Expr) -> Result<Option<Expr>, String> {
        let endless = lo.infinity_sign() == Some(-1) || hi.infinity_sign() == Some(1);
        let wrong = lo.infinity_sign() == Some(1) || hi.infinity_sign() == Some(-1);
        if !endless || wrong || self.int_depth > 0 || self.contour_piece.is_some() || self.limit_sample_depth > 0 || has_integral(body) {
            return Ok(None);
        }
        let Ok(g) = self.scalar(body) else { return Ok(None) };
        if matches!(g, Expr::Tuple(_) | Expr::Matrix { .. } | Expr::List(..)) || !crate::parser::uses_i(&g) || crate::eval::real_expression(&g, self.params) {
            return Ok(None);
        }
        let mut parts = Vec::new();
        crate::breakpoints::collect(&g, var, &mut parts);
        if parts.len() > crate::breakpoints::MAX_PARTS {
            return Ok(None);
        }
        let whole = point_parts(var, lo, hi, &g, 1.0);
        if self.free_names(&whole, "").is_empty() {
            let Ok(p) = crate::eval::Program::compile_with(&whole, &[], self.params) else { return Ok(None) };
            p.used_params().iter().for_each(|n| note_param(n));
            let mut out = [num_complex::Complex64::new(0.0, 0.0)];
            p.eval_batch(&[], &mut out);
            // 確かめられないときは、理由を言う今までの道へ
            return Ok((out[0].re.is_finite() && out[0].im.is_finite()).then(|| complex_constant(out[0])));
        }
        // 残る文字が定義の引数なら、座標が入ってから式になる（[`tails`]）。近似の注は、式にならないと分かったときだけ
        if !tails::closable(&whole, self.defs, self.params) {
            add_note(tails::NOTE);
        }
        Ok(Some(whole))
    }

    /// 複素平面の経路の片の積分 $\int_a^b f(t)\,dt$ で、積分の文字のほかに決まっていない文字が残るもの
    /// （コーシーの積分公式 $f(z)=\frac1{2\pi i}\oint\frac{f(w)}{w-z}dw$ の z）。点ごとに適応型で積む。
    /// 決まった点の和では、極が経路に近い z で値が出ず、経路の上に乗る z で主値を出していた。文字が残らなければ None
    fn path_point_integral(&mut self, a: &Expr, b: &Expr, f: &Expr) -> Option<Expr> {
        let var = crate::contour::PATH_VAR;
        if self.int_depth > 0 || self.limit_sample_depth > 0 || has_integral(f) {
            return None;
        }
        let g = self.scalar(f).ok()?;
        let names = self.free_names(&g, var);
        if matches!(g, Expr::Tuple(_) | Expr::Matrix { .. } | Expr::List(..)) || names.is_empty() || names.iter().any(|n| self.path_letters.contains(n)) {
            return None;
        }
        let mut parts = Vec::new();
        crate::breakpoints::collect(&g, var, &mut parts);
        if parts.len() > crate::breakpoints::MAX_PARTS {
            return None;
        }
        add_note("別の文字の残る経路の積分は、点ごとに積んだ近似です。極が経路の上に乗る点など、誤差を確かめられない点は値を出しません");
        Some(point_parts(var, a, b, &g, 2.0))
    }

    /// 座標を含む積分の中身に、根を式で書いて分けられない折れ目・跳びがあれば（[`crate::breakpoints::needs_pointwise`]。
    /// $\int_0^1 \mathbf 1_{[0,x]}(f(s))\,ds$・$\int_0^x \max(\sin s, 0)\,ds$・$\int_0^x\lfloor s\rfloor ds$）、座標の値ごとに折れ目を探して積む節にする（#378。
    /// [`crate::pointwise::integral`]）。複素数の中身・もとになる式が多すぎる中身は、今までの道のまま
    fn pointwise_integral(&mut self, var: &str, lo: &Expr, hi: &Expr, body: &Expr) -> Result<Option<Expr>, String> {
        if self.contour_piece.is_some() {
            return Ok(None);
        }
        let Ok(g) = self.scalar(body) else { return Ok(None) };
        if !crate::breakpoints::needs_pointwise(&g, var, self.params) || !crate::eval::real_expression(&g, self.params) {
            return Ok(None);
        }
        // 下の端に ∞・上の端に −∞ は、今までの道が誤りにする
        if lo.infinity_sign() == Some(1) || hi.infinity_sign() == Some(-1) {
            return Ok(None);
        }
        let mut parts = Vec::new();
        crate::breakpoints::collect(&g, var, &mut parts);
        if parts.len() > crate::breakpoints::MAX_PARTS {
            return Ok(None);
        }
        self.end_checks(var, lo, hi, body)?;
        // 積分の変数は内部の名前にする（端の x・中身の x と重ならない）。中身に同じ種類の節があれば、別の名前にする
        let local = fresh_local(&[lo, hi, &g], "#int");
        let inner = g.substitute(&|v: &str| (v == var).then(|| Expr::Var(local.clone())));
        add_note("折れ目・跳びのある積分は、点ごとに折れ目を探して分けた近似です。折れ目の数や誤差を確かめられない点は、値を出さずに描きません");
        Ok(Some(Expr::Binder { op: crate::pointwise::integral::OP.into(), var: local, args: vec![lo.clone(), hi.clone()], body: Box::new(inner) }))
    }

    /// 端の片方が数で、もう片方が 1 つの座標の式の積分のうち、中身に取り除ける穴があるもの（[`crate::pointwise::mend`]）と、数の端で中身が
    /// 積分できる大きさで値を失うもの（$\ln t$ の 0）を、点ごとに積む節にする。決まった点の和では、端の重なる x（値は 0）と、
    /// 和の点が穴に乗る x が白丸になった。中身がほかの座標を使う・積分できない極が範囲にあるなら None（今までの道）
    fn mended_integral(&mut self, var: &str, lo: &Expr, hi: &Expr, body: &Expr) -> Result<Option<Expr>, String> {
        if self.contour_piece.is_some() || self.probing_limit || self.limit_sample_depth > 0 || lo.infinity_sign().is_some() || hi.infinity_sign().is_some() {
            return Ok(None);
        }
        let Ok(g) = self.scalar(body) else { return Ok(None) };
        let mut used = Vec::new();
        [lo, hi].iter().for_each(|e| e.collect_vars(&mut used));
        used.retain(|v| !self.params.contains_key(v.as_str()));
        used.sort();
        used.dedup();
        let Ok(f) = crate::eval::Program::compile_with(&g, &[var], self.params) else { return Ok(None) };
        if used.len() != 1 || used[0].strip_prefix('#').is_some_and(|k| !k.chars().all(|c| c.is_ascii_digit())) || !crate::eval::real_expression(&g, self.params) {
            return Ok(None);
        }
        let ends: Vec<f64> = [lo, hi].iter().filter_map(|e| self.constant_value(e)).filter(|v| v.im == 0.0 && v.re.is_finite()).map(|v| v.re).collect();
        let mended = crate::pointwise::mend::mend(&g, var, &ends, self.params);
        let lost = |x: &f64| {
            let mut out = [num_complex::Complex64::new(0.0, 0.0)];
            f.eval_batch(&[&[*x]], &mut out);
            !crate::eval::as_real(out[0]).is_finite()
        };
        if mended.is_none() && !ends.iter().any(lost) {
            return Ok(None);
        }
        self.end_checks(var, lo, hi, body)?;
        if !self.interior_poles(var, lo, hi, body).is_empty() {
            return Ok(None);
        }
        let g = mended.unwrap_or(g);
        let local = fresh_local(&[lo, hi, &g], "#int");
        let inner = g.substitute(&|v: &str| (v == var).then(|| Expr::Var(local.clone())));
        add_note("変数の端の積分は近似です。誤差の見積もりが大きい点（振動が速い所など）は、値を出さずに描きません");
        Ok(Some(Expr::Binder { op: crate::pointwise::integral::OP.into(), var: local, args: vec![lo.clone(), hi.clone()], body: Box::new(inner) }))
    }

    /// 座標を含む積分 $\int_a^b f(t, x)\,dt$ を、中身の動く跳び（[`crate::breakpoints::linear_jump_roots`] の根 $t_k(x)$。4 つまで）で
    /// 小区間に分けた和にする（文書 22 の RC7・D7）。根は入れ子の min・max で小さい順に並べ、区間 [a, b] の中に寄せる
    /// （$c = \min(\max(t_0, a), b)$。区間の外の根は幅 0 の小区間になる）。端は数・±∞・式のどれでもよい:
    /// 数の端で a > b なら $-\int_b^a$、式の端で根が 1 つなら $\int_a^c + \int_c^b$（c は a と b の間に寄せる。向きによらず正しい）、
    /// 根が 2 つ以上なら $\operatorname{sign}(b - a)\int_{\min(a,b)}^{\max(a,b)}$。根が無い（跳びの無い積分）なら None（今までどおり）。
    /// 中身の 2 次式の山の中心（[`crate::breakpoints::quadratic_peaks`]。$e^{-(t-5)^2/0.01}$ の $t = 5$）も同じく分ける点にする（文書 22 の RC15）。
    /// 片方の端が数で根がどれも数なら、min・max の網を使わない短い形にする（下の「片方の端が数 a」）
    fn jump_split_integral(&mut self, var: &str, lo: &Expr, hi: &Expr, body: &Expr) -> Result<Option<Expr>, String> {
        use crate::functions::Func;
        let Ok(g) = self.scalar(body) else { return Ok(None) };
        let numeric = |this: &Self, e: &Expr| this.constant_value(e).filter(|v| v.im == 0.0).map(|v| v.re);
        let surface = self.integral_coords(var, &[lo, hi, &g]) >= 2;
        // 裾の長い山 1/(0.01 + (t−5)²)（#376）は、t = c + h sinh v と置き換えて 1 つの区間で計算する
        if !surface {
            if let Some(v) = self.long_tail_integral(var, lo, hi, &g, body)? {
                return Ok(Some(v));
            }
        }
        // 指数の山 e^{−(t−c)²/h²} は中心から遠くで 0 なので、式の端を山の窓 [A, B]（c ± L h）の中に寄せる（#376）。
        // 端が 10⁵ でも、置き換えの区間は窓の幅までで、山が端の 1 区間に収まらず値なしになることがない。窓の外の中身は、
        // 曲線（L = 28）では e^{−784} が f64 で 0、曲面（L = 8）では e^{−64} = 10⁻²⁸ 倍。数の端も寄せる（山から遠い 0 から始まる細い山）。
        // もう一方の端が ±∞ なら、寄せるのは山から遠ざかる側だけでよい。
        // 両端が式（∫_x^{x+1}・∫_{−x}^x）は寄せない（端の式が大きくなり、展開した式が 1.4 倍・描く時間が 1.6 倍になった）
        let is_formula = |e: &Expr| e.infinity_sign().is_none() && numeric(self, e).is_none();
        let window = if is_formula(lo) != is_formula(hi) {
            crate::breakpoints::vanishing_window(&g, var, if surface { 8.0 } else { 28.0 })
        } else {
            None
        };
        let clamp = |this: &Self, e: &Expr, other: &Expr| -> Expr {
            let Some((a, b)) = window else { return e.clone() };
            if e.infinity_sign().is_some() {
                return e.clone();
            }
            if let Some(v) = numeric(this, e) {
                return Expr::Num(v.clamp(a, b));
            }
            let e = if other.infinity_sign() == Some(-1) { e.clone() } else { Expr::Call(Func::Max, vec![e.clone(), Expr::Num(a)]) };
            if other.infinity_sign() == Some(1) { e } else { Expr::Call(Func::Min, vec![e, Expr::Num(b)]) }
        };
        let raw = (lo, hi);
        let (lo, hi) = (&clamp(self, lo, hi), &clamp(self, hi, lo));
        let ends = (lo.infinity_sign(), hi.infinity_sign());
        let (a_num, b_num) = (numeric(self, lo), numeric(self, hi));
        // 分ける点の候補を (土台, ずれ) で持つ（点は 土台 + ずれ。座標・パラメータを使わない点は土台 0 の数）。
        // 土台が同じ点どうしは、ずれの順に並ぶ（山の中心 c と両側 c ± L h。min・max の網で並べなくてよい）。
        // 中心は数にしておく（−(0/−2) のままだと、RC14 の分け方が min(c, x) を 0 以下と見られず、もう一度分ける）
        // （パラメータ・座標を使う点は式のまま。スライダー・座標で動く）
        let split_point = |this: &Self, e: Expr| -> (Expr, f64) {
            let mut used = Vec::new();
            e.collect_vars(&mut used);
            match numeric(this, &e) {
                Some(v) if used.is_empty() => (Expr::Num(0.0), v),
                _ => (e, 0.0),
            }
        };
        let mut found: Vec<(Expr, f64)> =
            crate::breakpoints::linear_jump_roots(&g, var, self.params).into_iter().map(|r| split_point(self, r)).collect();
        // 中身の 2 次式の山の中心（文書 22 の RC15。#364）も分ける点にする。跳びの根の後に並べる。
        // 中心が端と同じ山（∫_0^x e^{−t²} dt の t = 0）は、下の端と同じとして除く（端に点の集まる置き換えで捉えられる。今までどおり）。
        // 山の幅 h が分かれば、両側 c ± L h でも分ける（#365）: 中心だけでは、山から遠い端までの小区間 [c, x] が広すぎると
        // （曲線は幅の 265 倍、曲面は 9 倍ほどから）山が置き換えの端の 1 区間に収まらず値なしになる。両側で分けると、山を含む小区間の
        // 幅が L h までになり、その外の小区間には山の裾しか無い。L は、曲線（u の 8 区間）では 28（e^{−28²} が f64 で 0 になり、
        // 裾の小区間の値と導関数がちょうど 0。L = 5.7 では、細い山の探し `add_narrow_extrema` が裾の丸め誤差の符号の揺れを
        // 100 か所ほど調べ直して、描くのが 5 倍遅くなった）、曲面（u の 4 区間）では 6。
        // 両側は、中心から端までの遠さが幅の far 倍（曲線 100・曲面 6。中心だけで合う遠さの 1/2.6・2/3）を超えうる側だけに置く
        // （式の端の遠さは REACH = 100 とみる。∫_0^x e^{−t²} dt・正規分布の累積のような幅 1 ほどの山は、曲線では x が 265 ほどまで
        // 中心だけで合うので分けない。分けると展開した式が 2〜4 倍になった）。
        // 座標で動く山（#366。∫_0^{10} e^{−(t−x)²/0.01} dt の t = x）は、端が座標を使わないときだけ分ける
        // （端が式だと小区間の端が入れ子の min・max になり、z = ∫_0^x e^{−(t−y)²} dt のグラフが 3 倍ほど遅くなった。RC15）
        const REACH: f64 = 100.0;
        // 窓に寄せた曲面は、中心だけで合う遠さ（幅の 9 倍）の内の 8 倍までしか伸びないので、両側で分けない
        let (side, far) = match (surface, window.is_some()) {
            (true, false) => (6.0, 6.0),
            (true, true) => (6.0, 8.5),
            (false, _) => (28.0, 100.0),
        };
        let fixed_ends = [lo, hi].iter().all(|e| e.infinity_sign().is_some() || numeric(self, e).is_some());
        let mut sides = Vec::new();
        for p in crate::breakpoints::quadratic_peaks(&g, var, self.params) {
            if p.moving && !fixed_ends {
                continue;
            }
            let (base, at) = split_point(self, p.center);
            // 式の端が中心から伸びる遠さの目安（窓があれば窓の端まで。#376）
            let (reach_below, reach_above) = match window {
                Some((a, b)) => ((at - a).clamp(0.0, REACH), (b - at).clamp(0.0, REACH)),
                None => (REACH, REACH),
            };
            if let Some(h) = p.width {
                // 区間が中心を含むときに、中心から下の側・上の側へ区間が伸びる遠さ。数の端はその距離、∞ の端は 2（半無限の置き換え
                // t = b ∓ s/(1 − s) は、端の近くを幅 1 ほどの区間と同じ細かさで見る）、式の端は REACH（座標の端が届く遠さの目安）。
                // 式の端は、もう一方の端が山の下の裾 c − L h より下（数・−∞）なら上の側へだけ、上の裾より上なら下の側へだけ伸びる
                // （∫_0^x e^{−(t−5)²/0.01} dt の x が 0 の下なら、区間 [x, 0] は山も裾も含まない）。もう一方の端が裾の中
                // （曲面の ∫_0^x y e^{−(t−1)²} dt の 0）・式なら両側へ（x < 0 の [x, 0] の端 0 に山の裾がかかる）。
                // 座標で動く中心は、端が両方とも数なら区間の幅、そうでなければ REACH
                let (below, above) = match base {
                    Expr::Num(_) => {
                        let mut d = (0.0f64, 0.0f64);
                        let end_at = [(lo, a_num), (hi, b_num)];
                        for (k, &(e, v)) in end_at.iter().enumerate() {
                            let (other, w) = end_at[1 - k];
                            match (e.infinity_sign(), v) {
                                (Some(s), _) if s < 0 => d.0 = d.0.max(2.0),
                                (Some(_), _) => d.1 = d.1.max(2.0),
                                (None, Some(v)) if v < at => d.0 = d.0.max(at - v),
                                (None, Some(v)) => d.1 = d.1.max(v - at),
                                (None, None) => match (other.infinity_sign(), w) {
                                    (Some(s), _) if s < 0 => d.1 = d.1.max(reach_above),
                                    (Some(_), _) => d.0 = d.0.max(reach_below),
                                    (None, Some(w)) => {
                                        if w >= at - side * h {
                                            d.0 = d.0.max(reach_below);
                                        }
                                        if w <= at + side * h {
                                            d.1 = d.1.max(reach_above);
                                        }
                                    }
                                    _ => d = (d.0.max(reach_below), d.1.max(reach_above)),
                                },
                            }
                        }
                        d
                    }
                    _ => match (ends, a_num, b_num) {
                        ((None, None), Some(a), Some(b)) => ((b - a).abs(), (b - a).abs()),
                        _ => (REACH, REACH),
                    },
                };
                if below > far * h {
                    sides.push((base.clone(), at - side * h));
                }
                if above > far * h {
                    sides.push((base.clone(), at + side * h));
                }
            }
            found.push((base, at));
        }
        found.extend(sides);
        // 分ける点が無ければ今までの道（None）。端を窓に寄せたときは、寄せた端の 1 つの区間（∫_0^x e^{−t²} dt。#376）
        let unsplit = |this: &mut Self| match window {
            Some(_) => this.split_sum(var, &[lo.clone(), hi.clone()], body).map(Some),
            None => Ok(None),
        };
        if found.is_empty() {
            return unsplit(self);
        }
        let point = |(base, at): &(Expr, f64)| match base {
            Expr::Num(_) => Expr::Num(*at),
            _ if *at == 0.0 => base.clone(),
            _ => crate::diff::add(base.clone(), Expr::Num(*at)),
        };
        let mut kept: Vec<(Expr, f64)> = Vec::new();
        let mut roots: Vec<Expr> = Vec::new();
        for cand in found {
            let t0 = point(&cand);
            // 数の根が数の区間の外・端の上なら分けない。端と同じ式（∫_0^x sign(x − t) の t = x）・前の根と同じ式も
            let c = numeric(self, &t0);
            if let (Some(c), Some(a), Some(b)) = (c, a_num, b_num) {
                if !(c > a.min(b) && c < a.max(b)) {
                    continue;
                }
            }
            // 窓の外の根（e^{−t²} sign(t − 100) の 100）: 中身が 0 の所なので分けない
            if let (Some(c), Some((a, b))) = (c, window) {
                if !(c > a && c < b) {
                    continue;
                }
            }
            let same = |this: &Self, r: &Expr| match (&t0, r) {
                (Expr::Num(p), Expr::Num(q)) => (p - q).abs() <= 1e-12 * p.abs().max(1.0),
                _ => this.same_values(r, &t0),
            };
            if [lo, hi].iter().any(|e| e.infinity_sign().is_none() && same(self, e)) || roots.iter().any(|r| same(self, r)) {
                continue;
            }
            kept.push(cand);
            roots.push(t0);
        }
        if roots.is_empty() {
            return unsplit(self);
        }
        // 土台が 1 つ（どれも数・1 つの山の中心と両側）なら、ずれの順に並べる（MAX_SPLIT_POINTS まで）。
        // 土台の違う点を並べるのは入れ子の min・max の網なので、見つけた順（跳び・中心・両側）に 4 つまで
        let one_base = kept.windows(2).all(|w| w[0].0 == w[1].0);
        if one_base {
            let mut order: Vec<usize> = (0..kept.len().min(crate::breakpoints::MAX_SPLIT_POINTS)).collect();
            order.sort_by(|&i, &j| kept[i].1.total_cmp(&kept[j].1));
            roots = order.into_iter().map(|i| roots[i].clone()).collect();
        } else {
            roots.truncate(crate::breakpoints::MAX_MOVING_JUMPS);
        }
        let call2 = |f: Func, a: Expr, b: Expr| match (&a, &b) {
            (Expr::Num(x), Expr::Num(y)) => Expr::Num(if f == Func::Min { x.min(*y) } else { x.max(*y) }),
            // min(r, min(e, B)) = min(e, min(r, B))（窓に寄せた端。#376）
            (Expr::Num(r), Expr::Call(g, args)) if *g == f && args.len() == 2 && matches!(args[1], Expr::Num(_)) => {
                let Expr::Num(q) = args[1] else { unreachable!() };
                Expr::Call(f, vec![args[0].clone(), Expr::Num(if f == Func::Min { r.min(q) } else { r.max(q) })])
            }
            _ => Expr::Call(f, vec![a, b]),
        };
        // 片方の端が数 a、他方が式 x（有限）で、根がどれも数なら、min・max の網も向きの符号も使わずに分ける（文書 22 の RC15）:
        // a より上の根 r（小さい順）は min(r, x)、下の根（大きい順）は max(r, x) を端にして a → 上の根 → 下の根 → x と足す
        // （両側にあるときは、上の根を min(r, max(a, x)) にする）。x > a なら上の根の所で、x < a なら下の根の所で分かれ、
        // ほかの小区間は幅 0 になる。端が式の小区間の端の式が小さいので、展開した式・描く手間が増えにくい
        let fixed: Option<Vec<f64>> = roots.iter().map(|r| numeric(self, r)).collect();
        if let (Some(fixed), (None, None)) = (fixed, ends) {
            let one_numeric = match (a_num, b_num) {
                (Some(a), None) if a.is_finite() => Some((a, hi.clone(), false)),
                (None, Some(b)) if b.is_finite() => Some((b, lo.clone(), true)),
                _ => None,
            };
            if let Some((a, x, reversed)) = one_numeric {
                let mut above: Vec<f64> = fixed.iter().copied().filter(|&r| r > a).collect();
                let mut below: Vec<f64> = fixed.iter().copied().filter(|&r| r < a).collect();
                above.sort_by(f64::total_cmp);
                below.sort_by(|p, q| q.total_cmp(p));
                // 窓に寄せた端で、根が a の片側だけなら: 寄せた端 min(max(x, A), B) の両側が要るのは最初の小区間だけ。その先の小区間
                // [min(x, r), min(x, B)] は、x が r の手前なら幅 0 なので、窓の手前の側へ寄せなくてよい（端の式が短い。#376）
                if let (Some((low, high)), true) = (window, above.is_empty() != below.is_empty()) {
                    let x0 = if reversed { raw.0 } else { raw.1 };
                    let (roots, near, last) = if below.is_empty() { (above, Func::Min, high) } else { (below, Func::Max, low) };
                    let first = Expr::Call(Func::Max, vec![x0.clone(), Expr::Num(if near == Func::Min { low } else { roots[0] })]);
                    let first = Expr::Call(Func::Min, vec![first, Expr::Num(if near == Func::Min { roots[0] } else { high })]);
                    let rest: Vec<Expr> = roots.iter().chain([&last]).map(|&r| Expr::Call(near, vec![x0.clone(), Expr::Num(r)])).collect();
                    let sum = crate::diff::add(self.split_sum(var, &[Expr::Num(a), first], body)?, self.split_sum(var, &rest, body)?);
                    return Ok(Some(if reversed { crate::diff::neg(sum) } else { sum }));
                }
                let top = if below.is_empty() { x.clone() } else { call2(Func::Max, Expr::Num(a), x.clone()) };
                let mut cuts = vec![Expr::Num(a)];
                cuts.extend(above.into_iter().map(|r| call2(Func::Min, Expr::Num(r), top.clone())));
                cuts.extend(below.into_iter().map(|r| call2(Func::Max, Expr::Num(r), x.clone())));
                cuts.push(x);
                let sum = self.split_sum(var, &cuts, body)?;
                return Ok(Some(if reversed { crate::diff::neg(sum) } else { sum }));
            }
        }
        // 小さい順に並べる（入れ子の min・max。比べる組は 2・3・4 個の並べ替えの網）。土台が 1 つなら並べてある
        let net: &[(usize, usize)] = match roots.len() {
            _ if one_base => &[],
            1 => &[],
            2 => &[(0, 1)],
            3 => &[(0, 1), (1, 2), (0, 1)],
            _ => &[(0, 1), (2, 3), (0, 2), (1, 3), (1, 2)],
        };
        for &(i, j) in net {
            let (p, q) = (roots[i].clone(), roots[j].clone());
            roots[i] = call2(Func::Min, p.clone(), q.clone());
            roots[j] = call2(Func::Max, p, q);
        }
        // (下の端, 上の端, 和に掛ける向き)。根は [下, 上] の中に寄せる
        let (q0, q1, flip): (Expr, Expr, Option<Expr>) = match ends {
            // (−∞, ∞) は今までの道が (−∞, 0] と [0, ∞) に分け、それぞれがここへ戻って根で分ける
            // （(−∞, c] の 1 つの変換では、e^{−t²} の山が区間の真ん中に来て誤差の見積もりが大きくなる）
            (Some(-1), Some(1)) => return Ok(None),
            (Some(-1), None) => {
                roots = roots.into_iter().map(|r| call2(Func::Min, r, hi.clone())).collect();
                (lo.clone(), hi.clone(), None)
            }
            (None, Some(1)) => {
                roots = roots.into_iter().map(|r| call2(Func::Max, r, lo.clone())).collect();
                (lo.clone(), hi.clone(), None)
            }
            (None, None) => {
                let (q0, q1, flip) = match (a_num, b_num) {
                    (Some(a), Some(b)) if a <= b => (lo.clone(), hi.clone(), None),
                    (Some(_), Some(_)) => (hi.clone(), lo.clone(), Some(Expr::Num(-1.0))),
                    // 式の端で根が 1 つ: ∫_a^c + ∫_c^b（c は a と b の間）は向きによらない
                    _ if roots.len() == 1 => {
                        let (l, h) = (call2(Func::Min, lo.clone(), hi.clone()), call2(Func::Max, lo.clone(), hi.clone()));
                        let c = call2(Func::Min, call2(Func::Max, roots[0].clone(), l), h);
                        roots = vec![c];
                        (lo.clone(), hi.clone(), None)
                    }
                    _ => (
                        call2(Func::Min, lo.clone(), hi.clone()),
                        call2(Func::Max, lo.clone(), hi.clone()),
                        Some(Expr::Call(Func::Sign, vec![crate::diff::sub(hi.clone(), lo.clone())])),
                    ),
                };
                if flip.is_some() || a_num.is_some() && b_num.is_some() {
                    roots = roots.into_iter().map(|r| call2(Func::Min, call2(Func::Max, r, q0.clone()), q1.clone())).collect();
                }
                (q0, q1, flip)
            }
            // 下の端に ∞・上の端に −∞ は、今までの道が誤りにする
            _ => return Ok(None),
        };
        let mut cuts = vec![q0];
        cuts.extend(roots);
        cuts.push(q1);
        let sum = self.split_sum(var, &cuts, body)?;
        Ok(Some(match flip {
            Some(f) => crate::diff::mul(f, sum),
            None => sum,
        }))
    }

    /// 裾の長い細い山の積分 $\int_a^x \frac{dt}{0.01 + (t-5)^2}$（#376。[`crate::breakpoints::long_tail`]。片方の端が数、他方が式の曲線）。
    /// $t = c + h\sinh v$ と置き換えると、中身 × $dt/dv$ が $v$ のなめらかな式（$\frac{1}{h\cosh v}$）になり、$v$ の範囲は
    /// $\operatorname{asinh}\frac{x-c}{h}$（$x = 10^9$ でも 24）なので、等分の 1 つの区間で山から裾の果てまで計算できる
    /// （中心と両側で分けると、裾の区間 $[c + 28h, x]$ が $x \ge 2800$ ほどで値なしになり、式も大きかった）。
    /// 幅 1 以上の山 $\frac{1}{1+t^2}$ は今までどおり（置き換えると展開した式が大きくなる）
    fn long_tail_integral(&mut self, var: &str, lo: &Expr, hi: &Expr, g: &Expr, body: &Expr) -> Result<Option<Expr>, String> {
        use crate::functions::Func;
        if lo.infinity_sign().is_some() || hi.infinity_sign().is_some() {
            return Ok(None);
        }
        let numeric = |e: &Expr| self.constant_value(e).filter(|v| v.im == 0.0).map(|v| v.re);
        let ends = (numeric(lo), numeric(hi));
        if ends.0.is_some() == ends.1.is_some() {
            return Ok(None);
        }
        let Some((c, h)) = crate::breakpoints::long_tail(g, var).filter(|&(_, h)| h < 1.0) else { return Ok(None) };
        let v = Expr::Var("#s".into());
        let scaled = |f: Func| crate::diff::mul(Expr::Num(h), Expr::Call(f, vec![v.clone()]));
        let phi = crate::diff::add(Expr::Num(c), scaled(Func::Sinh));
        let end = |e: &Expr, value: Option<f64>| match value {
            Some(x) => Expr::Num(((x - c) / h).asinh()),
            None => Expr::Call(Func::Asinh, vec![crate::diff::div(crate::diff::sub(e.clone(), Expr::Num(c)), Expr::Num(h))]),
        };
        let (s0, s1) = (end(lo, ends.0), end(hi, ends.1));
        self.integral_checked(var, body, &phi, &scaled(Func::Cosh), s0, s1, true).map(Some)
    }

    /// 分ける点の列 $c_0, c_1, \dots, c_n$ の小区間の積分の和 $\sum_k \int_{c_k}^{c_{k+1}}$（小区間はもう分けない印 `jump_split` を立てて今までの道で）
    fn split_sum(&mut self, var: &str, cuts: &[Expr], body: &Expr) -> Result<Expr, String> {
        let previous = std::mem::replace(&mut self.jump_split, true);
        let mut sum = Expr::Num(0.0);
        for w in cuts.windows(2) {
            match self.integral(var, &[w[0].clone(), w[1].clone()], body) {
                Ok(v) => sum = crate::diff::add(sum, v),
                Err(e) => {
                    self.jump_split = previous;
                    return Err(e);
                }
            }
        }
        self.jump_split = previous;
        Ok(sum)
    }

    /// 積分の端と中身（`exprs`）が使う座標の数（積分の変数・内部の変数 `#…`・パラメータを除く）。
    /// [`Self::integral_checked`] は 2 つ以上（曲面）なら u の 4 区間、そうでなければ 8 区間で計算する
    fn integral_coords(&self, var: &str, exprs: &[&Expr]) -> usize {
        let mut used = Vec::new();
        for e in exprs {
            e.collect_vars(&mut used);
        }
        used.iter().filter(|v| v.as_str() != var && !v.starts_with('#') && !self.params.contains_key(v.as_str())).count()
    }

    /// 2 つの式が同じ値か（座標などの変数に決まった数を 3 組入れて比べる。根の重なり・端と同じ根を除くのに使う）
    fn same_values(&self, a: &Expr, b: &Expr) -> bool {
        use crate::eval::Program;
        let d = crate::diff::sub(a.clone(), b.clone());
        let mut used = Vec::new();
        d.collect_vars(&mut used);
        used.retain(|v| !self.params.contains_key(v.as_str()));
        used.sort();
        used.dedup();
        let names: Vec<&str> = used.iter().map(|s| s.as_str()).collect();
        let Ok(p) = Program::compile_with(&d, &names, self.params) else { return false };
        let probes = [0.3719, -1.2847, 2.0531];
        let cols: Vec<Vec<f64>> = (0..names.len()).map(|k| (0..3).map(|j| probes[(j + k) % 3] * (1.0 + 0.17 * k as f64)).collect()).collect();
        let args: Vec<&[f64]> = cols.iter().map(|c| c.as_slice()).collect();
        let mut out = vec![num_complex::Complex64::new(0.0, 0.0); 3];
        if names.is_empty() {
            p.eval_batch(&[], &mut out[..1]);
            return crate::eval::as_real(out[0]).abs() <= 1e-12;
        }
        p.eval_batch(&args, &mut out);
        out.iter().all(|v| crate::eval::as_real(*v).abs() <= 1e-12)
    }

    /// 変数の端の積分 $\int_a^x f(t)\,dt$ の、数の端 a で発散しないかを先に確かめる（中身が積分の変数とパラメータだけのとき。
    /// $\int_0^x \frac1t\,dt$ は、どの x でも発散するので描かない。#109）
    fn end_checks(&mut self, var: &str, lo: &Expr, hi: &Expr, body: &Expr) -> Result<(), String> {
        use crate::eval::Program;
        let Ok(g) = self.scalar(body) else { return Ok(()) };
        let Ok(f) = Program::compile_with(&g, &[var], self.params) else { return Ok(()) };
        let mut h = |ts: &[f64], out: &mut [f64]| {
            let mut vals = vec![num_complex::Complex64::new(0.0, 0.0); ts.len()];
            f.eval_batch(&[ts], &mut vals);
            for (o, v) in out.iter_mut().zip(&vals) {
                *o = crate::eval::as_real(*v);
            }
        };
        for end in [lo, hi] {
            let Some(a) = self.constant_value(end).filter(|v| v.im == 0.0 && v.re.is_finite()).map(|v| v.re) else { continue };
            for dir in [1.0, -1.0] {
                if let Some(t) = crate::quad::end_check(&mut h, a, dir, 1.0) {
                    return Err(trouble_message(var, t));
                }
            }
        }
        Ok(())
    }

    /// 変数の端の積分 $\int_a^x f(t)\,dt$ の被積分関数の、積分できない極（両側のどちらかで発散する点）。
    /// 中身が積分の変数とパラメータだけのときに、端が動きうる範囲（端の式を表示範囲の上で調べた値と、数の端）の中で探す。
    /// 定数の積分と同じ調べ（`breakpoints.rs` の点 → `quad.rs` の端の検査）を使う（#167）
    fn interior_poles(&mut self, var: &str, lo: &Expr, hi: &Expr, body: &Expr) -> Vec<f64> {
        use crate::eval::Program;
        let Ok(g) = self.scalar(body) else { return Vec::new() };
        let Ok(f) = Program::compile_with(&g, &[var], self.params) else { return Vec::new() };
        // 端が動きうる範囲: 端の式の変数（座標・曲線の媒介変数）を、表示範囲の全部の軸を合わせた範囲で動かした値
        let vb = view_box();
        let (umin, umax) = vb.iter().filter(|v| v.is_finite()).fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &v| (a.min(v), b.max(v)));
        if !(umin < umax) {
            return Vec::new();
        }
        let (mut a, mut b) = (f64::INFINITY, f64::NEG_INFINITY);
        for e in [lo, hi] {
            let mut used = Vec::new();
            e.collect_vars(&mut used);
            used.retain(|v| !v.starts_with('#') && !self.params.contains_key(v.as_str()));
            used.sort();
            used.dedup();
            let names: Vec<&str> = used.iter().map(|s| s.as_str()).collect();
            let Ok(p) = Program::compile_with(e, &names, self.params) else { continue };
            // 変数ごとに 65 点（2 つまで。3 つ以上は表示範囲だけ）
            let grid: Vec<f64> = (0..=64).map(|k| umin + (umax - umin) * k as f64 / 64.0).collect();
            let cols: Vec<Vec<f64>> = match names.len() {
                0 => vec![],
                1 => vec![grid.clone()],
                2 => vec![grid.iter().flat_map(|&u| std::iter::repeat_n(u, grid.len())).collect(), grid.repeat(grid.len())],
                _ => {
                    a = a.min(umin);
                    b = b.max(umax);
                    continue;
                }
            };
            let n = cols.first().map_or(1, |c| c.len());
            let args: Vec<&[f64]> = cols.iter().map(|c| c.as_slice()).collect();
            let mut out = vec![num_complex::Complex64::new(0.0, 0.0); n];
            p.eval_batch(&args, &mut out);
            for v in out.iter().map(|c| crate::eval::as_real(*c)).filter(|v| v.is_finite()) {
                a = a.min(v);
                b = b.max(v);
            }
        }
        if !(a < b) {
            return Vec::new();
        }
        // 端の点そのものも探せるよう、少し広げる
        let pad = 1e-3 * (b - a).max(1.0);
        let found = crate::breakpoints::find(&g, var, self.params, a - pad, b + pad);
        let mut h = |ts: &[f64], out: &mut [f64]| {
            let mut vals = vec![num_complex::Complex64::new(0.0, 0.0); ts.len()];
            f.eval_batch(&[ts], &mut vals);
            for (o, v) in out.iter_mut().zip(&vals) {
                *o = crate::eval::as_real(*v);
            }
        };
        let mut poles = Vec::new();
        let pts = &found.points[..found.points.len().min(64)];
        for (k, &c) in pts.iter().enumerate() {
            // 調べる幅は、隣の点まで（隣の点の発散を、この点の発散と見誤らない）
            let gap = |j: Option<usize>| j.and_then(|j| pts.get(j)).map_or(1.0, |&d| (0.5 * (d - c).abs()).min(1.0));
            let (left, right) = (gap(k.checked_sub(1)), gap(Some(k + 1)));
            if crate::quad::end_check(&mut h, c, 1.0, right).is_some() || crate::quad::end_check(&mut h, c, -1.0, left).is_some() {
                poles.push(c);
            }
        }
        poles
    }

    /// コーシーの主値 $\mathrm{PV}\int_a^b f(t)\,dt = \lim_{\varepsilon \to 0} \left(\int_a^{c - \varepsilon} + \int_{c + \varepsilon}^b\right)$
    /// （区間の中の特異点 c ごと）。値が定数になる 1 重の積分だけ。端で発散する積分は、主値でも発散する
    fn principal_value(&mut self, var: &str, args: &[Expr], body: &Expr) -> Result<Expr, String> {
        let [lo, hi] = args else { return Err("主値（PV）は、∫_a^b … dt の形の定積分に付けてください".into()) };
        let (lo, hi) = (self.scalar(lo)?, self.scalar(hi)?);
        let mut found = self.closed_integral_pv(var, &lo, &hi, body, true);
        // $(-\infty,\infty)$ で端ごとに発散しても、両側を同じ速さで広げると有限のことがある: $\int_0^\infty(f(x)+f(-x))\,dx$（文書 41 の CG3）
        if found.is_err() && lo.infinity_sign() == Some(-1) && hi.infinity_sign() == Some(1) {
            let mirror = body.substitute(&|v| (v == var).then(|| Expr::Neg(Box::new(Expr::Var(var.to_string())))));
            let both = Expr::Bin(BinOp::Add, Box::new(body.clone()), Box::new(mirror));
            if let Ok(v) = self.closed_integral_pv(var, &Expr::Num(0.0), &hi, &both, true) {
                found = Ok(v);
            }
        }
        // 特異点と ∞ の端が両方ある $\mathrm{PV}\int_0^\infty\frac{dx}{x^2-1}$ など、数値で確かめられないものは式で
        if found.is_err() {
            if let Some(v) = self.agreed_integral("pvint", var, &[lo.clone(), hi.clone()], body)?.and_then(Result::ok) {
                return Ok(v);
            }
        }
        match found? {
            // 主値は実数の道だけ（値が複素数の道は主値を取らない）
            Some(v) => Ok(Expr::Num(v.re)),
            None => Err("主値（PV）は、値が定数になる定積分（端と中身が、積分の変数とパラメータだけの式）だけ計算できます".into()),
        }
    }

    /// 式（使っている定義の中も）に定積分があるか
    fn integrates(&self, e: &Expr) -> bool {
        let mut seen: Vec<String> = Vec::new();
        let mut next = vec![e.clone()];
        while let Some(e) = next.pop() {
            let found = std::cell::Cell::new(false);
            let names = std::cell::RefCell::new(Vec::new());
            e.rewrite(&|x| {
                match x {
                    Expr::Binder { op, args, .. } if args.len() == 2 && matches!(op.as_str(), "int" | "pvint" | crate::parser::FP_INT) => found.set(true),
                    Expr::Apply { name, .. } => names.borrow_mut().push(name.clone()),
                    Expr::Var(name) => names.borrow_mut().push(name.clone()),
                    _ => {}
                }
                None
            });
            if found.get() {
                return true;
            }
            for n in names.into_inner() {
                if seen.contains(&n) {
                    continue;
                }
                if let Some(Def::Function { body, .. } | Def::Value(body)) = self.defs.get(&n) {
                    next.push(body.clone());
                }
                seen.push(n);
            }
        }
        false
    }

    /// 有限部分 $\mathrm{f.p.}\int_a^b f(t)\,dt$（文書 41 の CG3）。原始関数の端の展開から、式で求める（[`crate::limits_state`]）
    fn finite_part(&mut self, var: &str, args: &[Expr], body: &Expr) -> Result<Expr, String> {
        let [lo, hi] = args else { return Err("有限部分（f.p.）は、∫_a^b … dt の形の定積分に付けてください".into()) };
        let ends = [self.scalar(lo)?, self.scalar(hi)?];
        self.agreed_integral(crate::parser::FP_INT, var, &ends, body)?.unwrap_or_else(|| Err("有限部分の値を数にできません".into()))
    }

    /// 主値・有限部分を、式の計算で求める（[`crate::limits_state`]）。値を数にできなければ None
    fn agreed_integral(&mut self, op: &str, var: &str, ends: &[Expr; 2], body: &Expr) -> Result<Option<Result<Expr, String>>, String> {
        let mut local = "#fp".to_string();
        while body.uses_var(&local) {
            local.push('#');
        }
        let f = self.scalar(&body.substitute(&|v| (v == var).then(|| Expr::Var(local.clone()))))?;
        let mut names = Vec::new();
        ends.iter().chain([&f]).for_each(|e| e.collect_vars(&mut names));
        names.iter().filter(|n| self.params.contains_key(*n)).for_each(|n| note_param(n));
        if let Some(e) = ends.iter().chain([&f]).find_map(|e| crate::eval::param_error_in(e, &[&local], self.params)) {
            return Err(e);
        }
        let v = match crate::limits_state::eval::agreed_value(op, &local, ends, &f, self.params) {
            Ok(v) => v,
            Err(e) => return Ok(Some(Err(e))),
        };
        mark_numeric();
        Ok(crate::exact::ball::value(&v, 64).ok().map(|v| Ok(Expr::Num(v.to_f64().0))))
    }

    fn wide_integral_primitive(&mut self, var: &str, lo: &Expr, hi: &Expr, body: &Expr) -> Option<f64> {
        let a = self.constant_value(lo)?;
        let b = self.constant_value(hi)?;
        if a.im != 0.0 || b.im != 0.0 || (b.re - a.re).abs() < 32.0 {
            return None;
        }
        let mut local = "#integral".to_string();
        while body.uses_var(&local) { local.push('#'); }
        let depth = self.stack.len();
        let integral_depth = self.int_depth;
        self.int_depth += 1;
        let expanded = self.scalar(&body.substitute(&|v| (v == var).then(|| Expr::Var(local.clone()))));
        self.stack.truncate(depth);
        self.int_depth = integral_depth;
        let primitive = crate::integrate::regular_antiderivative(&expanded.ok()?, &local)?;
        let prog = crate::eval::Program::compile_with(&primitive, &[&local], self.params).ok()?;
        prog.used_params().iter().for_each(|p| note_param(p));
        let mut out = [num_complex::Complex64::default(); 2];
        prog.eval_batch(&[&[a.re, b.re]], &mut out);
        let value = out[1] - out[0];
        (value.im == 0.0 && value.re.is_finite()).then_some(value.re)
    }

    /// 値が定数になる積分（端と中身が、積分の変数とパラメータだけの式）を、適応型の積分（`quad.rs`）で数にする。
    /// すぐ内側に続く積分 ∫∫∫（内側の端は外側の積分の変数の式でよい）も、まとめて入れ子のまま計算する
    /// （内側を決まった点の和にすると、内側の誤差がそのまま残る）。定数にならない・計算が多すぎるときは None
    /// （今までの、点の和の式にする道に任せる）
    fn closed_integral(&mut self, var: &str, lo: &Expr, hi: &Expr, body: &Expr) -> Result<Option<num_complex::Complex64>, String> {
        self.closed_integral_pv(var, lo, hi, body, false)
    }

    /// [`Self::closed_integral`]。`pv` ならコーシーの主値（区間の中の特異点の両側を、等しい距離でまとめて積分する）
    fn closed_integral_pv(&mut self, var: &str, lo: &Expr, hi: &Expr, body: &Expr, pv: bool) -> Result<Option<num_complex::Complex64>, String> {
        // e^{ix}/(1+x²)・cos x/(1+x²)・縦の直線の上の積分は、数値では遅いので、留数で
        if !pv {
            if let Some(v) = self.by_residues(var, lo, hi, body, true) {
                return Ok(Some(v));
            }
        }
        // ∫(a + ∫f) = ∫a + ∫∫f（端が有限のとき）
        if let (false, Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b)) = (pv || lo.infinity_sign().is_some() || hi.infinity_sign().is_some(), body) {
            if has_integral(a) || has_integral(b) {
                if let (Some(a), Some(b)) = (self.closed_integral(var, lo, hi, a)?, self.closed_integral(var, lo, hi, b)?) {
                    return Ok(Some(if *op == BinOp::Add { a + b } else { a - b }));
                }
            }
        }
        // 端に ∞ がある積分で誤差が目標に届かないのは、ほとんど発散しているとき（∫₀^∞ 1 dt など）
        let found = self.closed_integral_value(var, lo, hi, body, pv);
        let unsure = matches!(&found, Some(Ok((_, true, true)))) || matches!(&found, Some(Err(e)) if e.starts_with(SLOW_WAVES));
        if let Some(v) = if unsure && !pv { self.by_residues(var, lo, hi, body, false) } else { None } {
            return Ok(Some(v));
        }
        if let Some(v) = if unsure && !pv { self.waves_apart(var, lo, hi, body) } else { None } {
            return Ok(Some(v));
        }
        match found {
            Some(Err(e)) => Err(e),
            // $e^{x^2}$ と $e^{-x^2}$ の積のように、途中の値があふれる中身は、式を簡単にしてから
            Some(Ok((_, true, true))) if !pv && self.simpler_inside(var, body).is_some_and(|b| matches!(self.closed_integral_value(var, lo, hi, &b, pv), Some(Ok((_, a, b))) if !(a && b))) => {
                let b = self.simpler_inside(var, body).unwrap_or_else(|| body.clone());
                match self.closed_integral_value(var, lo, hi, &b, pv) {
                    Some(Ok((v, _, _))) => Ok(Some(v)),
                    _ => Ok(None),
                }
            }
            Some(Ok((_, true, true))) => Err("積分が収束しないようです（∞ までの積分が発散する・とても遅く 0 に近づく・範囲の中に中身が定義されない所がある）".to_string()),
            Some(Ok((v, _, _))) => Ok(Some(v)),
            None => Ok(None),
        }
    }

    /// 積分の中身を、式の計算で簡単にしたもの（指数の和をまとめる）。変わらなければ None
    fn simpler_inside(&self, var: &str, body: &Expr) -> Option<Expr> {
        const WORK: u64 = 400_000;
        let grown = |e: &Expr| {
            let hit = std::cell::Cell::new(false);
            e.rewrite(&|x| {
                hit.set(hit.get() || matches!(x, Expr::Call(Func::Exp, _)) || matches!(x, Expr::Bin(BinOp::Pow, a, k) if matches!(**a, Expr::Const(crate::parser::Constant::E)) && k.uses_var(var)));
                None
            });
            hit.get()
        };
        if !grown(body) {
            return None;
        }
        let e = crate::exact::with_work_limit(WORK, || {
            let mut c = crate::exact::convert::Converter::new(self.defs, self.params);
            let t = c.with_letters(&[var.to_string()], &[], body).ok()?;
            crate::judge::closed::expr(&crate::exact::commands::expand(&t))
        })
        .0?;
        (e != *body).then_some(e)
    }

    /// 関数 `name` の本体に積分があるか（呼んでいる関数の中は見ない）
    fn integral_inside(&self, name: &str) -> bool {
        // 引数で微分する式 d/dx ∫₀ˣ… には、数を先に入れない
        matches!(self.defs.get(name), Some(Def::Function { args, body }) if integral_binder(body) && !moved_by(body, args))
    }

    /// 積分で決めた関数の本体の、積分の残らない式（仮引数は文字のまま）。3 つの点で、数で積んだ値と合うときだけ
    fn integral_closed(&mut self, name: &str) -> Option<Expr> {
        thread_local! {
            static KNOWN: std::cell::RefCell<Vec<(String, Option<Expr>)>> = const { std::cell::RefCell::new(Vec::new()) };
        }
        let Some(Def::Function { args: letters, body }) = self.defs.get(name).cloned() else { return None };
        let mut used: Vec<String> = Vec::new();
        body.collect_vars(&mut used);
        let sliders: Vec<_> = self.params.iter().filter(|p| used.contains(p.0)).collect();
        let key = format!("{letters:?}{body:?}{sliders:?}");
        if let Some(k) = KNOWN.with(|k| k.borrow().iter().find(|x| x.0 == key).map(|x| x.1.clone())) {
            return k;
        }
        // 仮引数は実数全体を動くとして、答えを 3 つの数で確かめさせる
        let every: Vec<crate::exact::multiple::Step> = letters.iter().map(|l| crate::exact::multiple::Step::Range(l.clone(), crate::exact::limit::Point::MinusInf, crate::exact::limit::Point::PlusInf)).collect();
        let (t, _) = crate::exact::with_work_limit(60_000, || crate::exact::multiple::with_outer(&every, || crate::exact::convert::Converter::new(&self.defs, self.params).with_letters(&letters, &[], &body)).ok());
        let text = t.filter(|t| !t.has_division_by_zero()).map(|t| crate::exact::latex::to_engine(&t)).filter(|t| !t.contains('@'));
        let closed = text.and_then(|t| crate::parser::parse(&t).ok()).filter(|e| {
            [0.7, -1.3, 2.1].iter().all(|v| {
                let at = |k: usize| Expr::Num(v + 0.3 * k as f64);
                let own = e.substitute(&|n| letters.iter().position(|l| l == n).map(at));
                let args: Vec<Expr> = (0..letters.len()).map(at).collect();
                let depth = self.stack.len();
                let sum = self.apply_by_substitution(name, &args).ok().flatten();
                self.stack.truncate(depth);
                let Some(Val::S(sum)) = sum else { return false };
                matches!((self.constant_value(&own), self.constant_value(&sum)), (Some(a), Some(b)) if (a - b).norm() <= 1e-7 * (1.0 + b.norm()))
            })
        });
        KNOWN.with(|k| {
            let mut k = k.borrow_mut();
            if k.len() >= 16 {
                k.remove(0);
            }
            k.push((key, closed.clone()));
        });
        closed
    }

    /// 式の中の、積分で決めた関数の呼び出し $G(k)$ を、積分の残らない式か、引数を入れた積分に。無ければ None
    fn integrals_opened(&mut self, e: &Expr, depth: usize) -> Option<Expr> {
        if depth > 3 {
            return None;
        }
        let names = std::cell::RefCell::new(Vec::<String>::new());
        e.rewrite(&|e| {
            if let Expr::Apply { name, primes: 0, .. } = e {
                if self.integral_inside(name) && !names.borrow().contains(name) {
                    names.borrow_mut().push(name.clone());
                }
            }
            None
        });
        let closed: Vec<(String, Expr)> = names.into_inner().into_iter().filter_map(|n| self.integral_closed(&n).map(|c| (n, c))).collect();
        let found = std::cell::Cell::new(false);
        let out = e.rewrite(&|e| {
            let Expr::Apply { name, primes: 0, args } = e else { return None };
            let Some(Def::Function { args: params, body }) = self.defs.get(name) else { return None };
            if params.len() != args.len() || !integral_binder(body) || self.whole_line_inside(name) && args.iter().all(|a| self.numeric_value(a).is_some()) {
                return None;
            }
            if let Some((_, c)) = closed.iter().find(|c| c.0 == *name) {
                found.set(true);
                return Some(c.substitute(&|v| params.iter().position(|p| p == v).map(|k| args[k].clone())));
            }
            // 引数の式と同じ名前の積分の文字は、別の名前に
            let body = body.rewrite(&|b| match b {
                Expr::Binder { op, var, args: ends, body } if op == "int" && args.iter().any(|a| a.uses_var(var)) => {
                    let own = fresh_local(&args.iter().chain([&**body]).collect::<Vec<_>>(), &format!("#{var}"));
                    Some(Expr::Binder { op: op.clone(), var: own.clone(), args: ends.clone(), body: Box::new(body.substitute(&|v| (v == var).then(|| Expr::Var(own.clone())))) })
                }
                _ => None,
            });
            found.set(true);
            Some(body.substitute(&|v| params.iter().position(|p| p == v).map(|k| args[k].clone())))
        });
        found.get().then(|| self.integrals_opened(&out, depth + 1).unwrap_or(out))
    }

    /// 関数 `name` の本体に、$i$ のある $\int_{-\infty}^\infty$ があるか（ラプラス逆変換 $f(t)=\frac1{2\pi i}\int_{c-i\infty}^{c+i\infty}F(s)e^{st}ds$ など）
    fn whole_line_inside(&self, name: &str) -> bool {
        let Some(Def::Function { body, .. }) = self.defs.get(name) else { return false };
        let found = std::cell::Cell::new(false);
        body.rewrite(&|e| {
            if let Expr::Binder { op, args, body, .. } = e {
                let whole = op == "int" && args.first().and_then(Expr::infinity_sign) == Some(-1) && args.get(1).and_then(Expr::infinity_sign) == Some(1);
                found.set(found.get() || whole && crate::oscillation::has_i(body));
            }
            None
        });
        found.get()
    }

    /// $\int_{-\infty}^\infty$ 有理関数 × 振動 を、留数の厳密値から（[`crate::exact::residue::real_integral`]）。`turned` なら、$i$ か三角関数のある中身だけ
    fn by_residues(&mut self, var: &str, lo: &Expr, hi: &Expr, body: &Expr, turned: bool) -> Option<num_complex::Complex64> {
        use crate::exact::limit::Point;
        if lo.infinity_sign() != Some(-1) || hi.infinity_sign() != Some(1) || self.limit_sample_depth > 0 {
            return None;
        }
        let mut local = "#wave".to_string();
        while body.uses_var(&local) {
            local.push('#');
        }
        let (depth, integral_depth) = (self.stack.len(), self.int_depth);
        self.int_depth += 1;
        let expanded = self.scalar(&body.substitute(&|v| (v == var).then(|| Expr::Var(local.clone()))));
        self.stack.truncate(depth);
        self.int_depth = integral_depth;
        let f = expanded.ok()?;
        if turned && !crate::oscillation::has_i(&f) && !crate::oscillation::waves(&f, &local) || !self.free_names(&f, &local).is_empty() {
            return None;
        }
        let v = crate::exact::with_work_limit(crate::exact::DEFAULT_WORK / 4, || {
            let t = crate::exact::convert::Converter::new(self.defs, self.params).integrand(&local, &f).ok()?;
            crate::exact::residue::real_integral(&t, &local, &Point::MinusInf, &Point::PlusInf).ok()?
        })
        .0?;
        let (re, im) = crate::exact::ball::value(&v, 64).ok()?.to_f64();
        let mut used = Vec::new();
        f.collect_vars(&mut used);
        used.iter().filter(|n| self.params.contains_key(*n)).for_each(|n| note_param(n));
        Some(num_complex::Complex64::new(re, im)).filter(|v| v.is_finite())
    }

    /// 三角関数の積を和に直して、項ごとに積分する（[`crate::oscillation`]）。どの項も収束を確かめられたときだけ
    fn waves_apart(&mut self, var: &str, lo: &Expr, hi: &Expr, body: &Expr) -> Option<num_complex::Complex64> {
        let mut local = "#wave".to_string();
        while body.uses_var(&local) {
            local.push('#');
        }
        let depth = self.stack.len();
        let integral_depth = self.int_depth;
        self.int_depth += 1;
        let expanded = self.scalar(&body.substitute(&|v| (v == var).then(|| Expr::Var(local.clone()))));
        self.stack.truncate(depth);
        self.int_depth = integral_depth;
        let mut sum = num_complex::Complex64::default();
        for (turned, t) in crate::oscillation::terms(&expanded.ok()?, &local)? {
            match self.closed_integral_value(&local, lo, hi, &t, false) {
                Some(Ok((v, false, _))) if v.is_finite() => sum += if turned { num_complex::Complex64::i() * v } else { v },
                _ => return None,
            }
        }
        Some(sum)
    }

    /// 端が数で、変数を分けられる累次積分の値（[`crate::separable`]）。どの 1 変数の積分も、目標の誤差で有限のときだけ
    fn separated(&mut self, levels: &[(String, Expr, Expr)], g: &Expr) -> Option<num_complex::Complex64> {
        let vars: Vec<&str> = levels.iter().map(|l| l.0.as_str()).collect();
        if levels.iter().any(|l| vars.iter().any(|v| l.1.uses_var(v) || l.2.uses_var(v)) || l.1.infinity_sign().is_some() || l.2.infinity_sign().is_some()) {
            return None;
        }
        let parts = crate::separable::terms(g, &vars)?;
        // 同じ因子の積分は 1 回だけ（2 変数の係数 c_{kl} の表では、k ごと・l ごとの積分が何度も出る）
        let mut total = num_complex::Complex64::default();
        for p in &parts {
            let mut value = num_complex::Complex64::new(1.0, 0.0);
            for (k, f) in crate::separable::by_variable(p, &vars).into_iter().enumerate() {
                let mut names = Vec::new();
                [&f, &levels[k].1, &levels[k].2].iter().for_each(|e| e.collect_vars(&mut names));
                let values: Vec<(&String, num_complex::Complex64)> = names.iter().filter_map(|n| self.params.get(n).map(|v| (n, *v))).collect();
                let key = crate::timing::digest(&[&levels[k], &f, &values]);
                let v = match crate::separable::known(&key) {
                    Some(v) => {
                        values.iter().for_each(|(n, _)| note_param(n));
                        v
                    }
                    None => match self.closed_integral_value(&levels[k].0, &levels[k].1, &levels[k].2, &f, false) {
                        Some(Ok((v, false, _))) if v.is_finite() => {
                            crate::separable::remember(key, v);
                            v
                        }
                        _ => return None,
                    },
                };
                value *= v;
            }
            total += value;
        }
        Some(total)
    }

    /// [`Self::closed_integral`] の本体。(値, 誤差が目標に届かなかったか, 端に ∞ があるか)。値を出せない理由が分かれば Err。
    /// 値は、中身が複素数の 1 重の定積分（文書 6 の Z2）だけ複素数で、ほかは実数
    fn closed_integral_value(&mut self, var: &str, lo: &Expr, hi: &Expr, body: &Expr, pv: bool) -> Option<Result<(num_complex::Complex64, bool, bool), String>> {
        use kept_values::Value;
        // 時間のかかった値は覚えておく（kept_values.rs）
        let vars = [var.to_string()];
        if lo.uses_var(var) || hi.uses_var(var) {
            return self.closed_integral_now(var, lo, hi, body, pv);
        }
        self.kept(
            if pv { "pv" } else { "int" },
            &vars,
            &[lo, hi, body],
            |v: &Option<Result<(num_complex::Complex64, bool, bool), String>>| Some(Value::Line(v.clone())),
            |v| if let Value::Line(v) = v { Some(v) } else { None },
            |x| x.closed_integral_now(var, lo, hi, body, pv),
        )
    }

    fn closed_integral_now(&mut self, var: &str, lo: &Expr, hi: &Expr, body: &Expr, pv: bool) -> Option<Result<(num_complex::Complex64, bool, bool), String>> {
        let real = |v: f64| num_complex::Complex64::new(v, 0.0);
        use crate::eval::Program;
        let mut levels: Vec<(String, Expr, Expr)> = vec![(var.to_string(), lo.clone(), hi.clone())];
        // 中の積分に掛かる因子は、内側の中身へ（cos k・∫f dx = ∫cos k・f dx。外に置くと、決まった点の粗い和になる）
        let carried = factor_inside(body);
        let mut inner = carried.as_ref().unwrap_or(body);
        while let Expr::Binder { op, var: v, args, body: b } = inner {
            if op != "int" || args.len() != 2 || levels.len() >= 3 || levels.iter().any(|l| &l.0 == v) {
                break;
            }
            let (Ok(l), Ok(h)) = (self.scalar(&args[0]), self.scalar(&args[1])) else { break };
            levels.push((v.clone(), l, h));
            inner = b;
        }
        let names: Vec<&str> = levels.iter().map(|l| l.0.as_str()).collect();
        // 端の式（±∞ はコンパイルできないので、数のまま持つ）
        let bound = |e: &Expr, i: usize| -> Option<Bound> {
            match e {
                Expr::Num(v) if v.is_infinite() => Some(Bound::Inf(*v)),
                Expr::Neg(a) if matches!(&**a, Expr::Num(v) if v.is_infinite()) => {
                    let Expr::Num(v) = &**a else { return None };
                    Some(Bound::Inf(-*v))
                }
                _ => Program::compile_with(e, &names[..i], self.params).ok().map(Bound::Prog),
            }
        };
        let mut bounds = Vec::with_capacity(levels.len());
        for (i, (_, l, h)) in levels.iter().enumerate() {
            bounds.push((bound(l, i)?, bound(h, i)?));
        }
        self.int_depth += levels.len();
        let own: Vec<String> = levels.iter().map(|l| l.0.clone()).collect();
        let whole = !self.whole_tails && self.endless_within(inner, &own);
        let g = if whole { self.with_whole_tails(|x| x.scalar(inner)) } else { self.scalar(inner) };
        self.int_depth -= levels.len();
        let g = g.ok()?;
        let f = Program::compile_with(&g, &names, self.params).ok()?;
        // 中の ∞ の和が、点ごとに決まらない（条件収束で遅い・発散）なら、打ち切った和を積分した値は出さない
        if whole && !self.tails_settle(&f, &bounds) {
            return Some(Err("積分の中の Σ の値を決められません（項がとても遅く小さくなるか、収束しない）".into()));
        }
        // パラメータを使っていれば、スライダーが動いたら計算し直す
        USED_PARAMS.with(|u| {
            let mut u = u.borrow_mut();
            let progs = bounds.iter().flat_map(|(a, b)| [a, b]).filter_map(|b| if let Bound::Prog(p) = b { Some(p) } else { None });
            for p in progs.flat_map(|p| p.used_params()).chain(f.used_params()) {
                if !u.contains(p) {
                    u.push(p.clone());
                }
            }
        });
        let limit_sample = self.limit_sample_depth > 0;
        // 複素数の波・球面の波の中身は、変数ごとの積分の積に分けられれば、先に分けて（separable.rs）。実数の中身は、今までの道で積めなかったときだけ
        if levels.len() > 1 && !limit_sample && !pv && (crate::parser::uses_i(&g) || crate::separable::turns(&g)) {
            if let Some(v) = self.separated(&levels, &g) {
                return Some(Ok((v, false, false)));
            }
        }
        let budget = crate::quad::Budget::new(if limit_sample { 24_000 } else { CLOSED_BUDGET });
        let infinite = bounds.iter().any(|(a, b)| matches!(a, Bound::Inf(_)) || matches!(b, Bound::Inf(_)));
        let v = if levels.len() == 1 && !limit_sample {
            // 1 重の積分: 式から分かる特異点・境目で区間を分け、端ごとに発散しないかを確かめる（計画 stage2b の 2.1・2.2）
            let at = |b: &Bound| match b {
                Bound::Inf(v) => *v,
                Bound::Prog(p) => {
                    let mut out = [num_complex::Complex64::new(0.0, 0.0)];
                    p.eval_batch(&[], &mut out);
                    crate::eval::as_real(out[0])
                }
            };
            let (a, b) = (at(&bounds[0].0), at(&bounds[0].1));
            // 中身の値が複素数（文書 6 の Z2。複素積分を媒介変数にしたもの）: 実部と虚部を同時に積む適応型の求積
            // （実数の道は as_real で NaN にして、決まった点の数の和に落ちる。1.2 の調べ）
            let complex = !pv && a.is_finite() && b.is_finite();
            if complex && complex_valued(&f, a, b) {
                return Some(self.complex_closed(&g, &f, var, a, b));
            }
            // 多項式なら有理数で正確に（被積分関数の値そのものが丸めで 1 や t を失う (t + 10¹⁶) − 10¹⁶ など。#204）
            if !pv && a.is_finite() && b.is_finite() {
                if let Some(v) = crate::groebner::polynomial_integral(&g, var, self.params, a, b) {
                    return Some(Ok((real(v), false, false)));
                }
            }
            let mut found = crate::breakpoints::find(&g, var, self.params, a, b);
            if !pv {
                found.points.extend(crate::breakpoints::peak_cuts(&g, var, self.params, a, b));
            }
            if found.too_many_singular {
                return Some(Err(trouble_message(var, crate::quad::Trouble::TooManyPoints)));
            }
            // 値が複素数の点に当たったか（区間の一部だけ複素数の中身。調べた 33 点に入らなかった）
            let saw_complex = std::cell::Cell::new(false);
            // 標本の大きさの最大（どこでもほとんど 0 なら、狭い山を見落としたかもしれない）
            let largest = std::cell::Cell::new(0.0f64);
            let mut h = |ts: &[f64], out: &mut [f64]| {
                let mut vals = vec![num_complex::Complex64::new(0.0, 0.0); ts.len()];
                f.eval_batch(&[ts], &mut vals);
                for (o, v) in out.iter_mut().zip(&vals) {
                    *o = crate::eval::as_real(*v);
                    largest.set(largest.get().max(o.abs()));
                    if o.is_nan() && v.re.is_finite() && v.im.is_finite() {
                        saw_complex.set(true);
                    }
                }
            };
            let tol = crate::quad::Tol { rel: 1e-10, panels: 20_000, ends: false };
            // 飛ぶ所が多すぎて分ける点に入れなかったとき（∫₀³⁰ ⌊x²⌋ dx の 899 か所）: 飛ぶ所を全部求めて、間ごとに積分する。
            // 分けないままの適応型の求積は、小さい段差を見落としても誤差の見積もりに出ない（8985.2065 が 8985.1915 になっていた）
            if found.dropped && !pv && a.is_finite() && b.is_finite() {
                match crate::breakpoints::find_jumps(&g, var, self.params, a, b) {
                    Some(cuts) => {
                        let (lo, hi) = (a.min(b), a.max(b));
                        let mut edges = vec![lo];
                        edges.extend(cuts);
                        edges.push(hi);
                        let budget = crate::quad::Budget::new(CLOSED_BUDGET);
                        let v: f64 = edges.windows(2).map(|w| crate::quad::integrate(&mut h, w[0], w[1], tol, &budget)).sum();
                        if v.is_finite() && !budget.exhausted() {
                            return Some(Ok((real(if a > b { -v } else { v }), budget.rough.get(), false)));
                        }
                    }
                    None => add_note("飛ぶ・折れる所が多すぎるので、積分の値は近似です（段差を見落としていることがあります）"),
                }
            }
            let centers = crate::breakpoints::centers(&g, var, self.params);
            match crate::quad::integrate_humps(&mut h, a, b, &found.points, &centers, pv, tol, &budget) {
                Ok(v) if complex && !v.is_finite() && saw_complex.get() => return Some(self.complex_closed(&g, &f, var, a, b)),
                Ok(_) if budget.exhausted() => {
                    // 今までの点の和の式に戻すと、意味の無い数になることがある（端の近くで激しく振動する関数など）
                    return Some(Err("計算の回数の上限に届いたので、積分の値を確かめられません（中身が激しく振動する・発散しうる所が多いなど）".into()));
                }
                Ok(v) if v.is_finite() && a != b && largest.get() < 1e-60 && crate::breakpoints::hidden_peaks(&g, var, self.params) => {
                    return Some(Err("中身の値が、調べたどの点でもほとんど 0 です（狭い範囲だけで大きくなる値を見落としている可能性があるので、値を出しません。値の大きい所だけに区間を狭めてください）".into()));
                }
                Ok(v) if complex => match cancelled::settle(v, (largest.get(), a, b), var, (lo, hi), &g, self.params) {
                    Ok(v) => v,
                    Err(e) => return Some(Err(e)),
                },
                Ok(v) => v,
                Err(t) => return Some(Err(trouble_message(var, t))),
            }
        } else {
            if pv {
                return Some(Err("主値（PV）は、1 重の定積分だけ計算できます".into()));
            }
            if !limit_sample {
                if let Some(e) = self.inner_divergence(&names, &bounds, &g, &f) {
                    return Some(Err(e));
                }
            }
            let moving = crate::breakpoints::Moving::new(&g, &names, self.params);
            let (a, b) = (bound_at(&bounds[0].0, &[]), bound_at(&bounds[0].1, &[]));
            // 極限の標本の 1 重の積分は、式から分かる山の真ん中でも分ける
            let peaks: Vec<f64> = if levels.len() == 1 && a < b { crate::breakpoints::centers(&g, var, self.params).into_iter().filter(|c| *c != 0.0 && *c > a && *c < b).collect() } else { Vec::new() };
            if peaks.is_empty() {
                let v = nested_integral(&bounds, &f, &moving, 0, [0.0; 3], &budget, limit_sample, false);
                if !limit_sample && cancelled::missed_peak(v, &g, &names, &f, self.params, |k, outer| (bound_at(&bounds[k].0, outer), bound_at(&bounds[k].1, outer))) {
                    return Some(Err("中身の値が、調べたどの点でもほとんど 0 です（狭い範囲だけで大きくなる値を見落としている可能性があるので、値を出しません。値の大きい所だけに区間を狭めてください）".into()));
                }
                v
            } else {
                let edges: Vec<Bound> = std::iter::once(a).chain(peaks).chain([b]).map(Bound::Inf).collect();
                let mut total = 0.0;
                let mut edges = edges.into_iter().peekable();
                while let (Some(lo), Some(hi)) = (edges.next(), edges.peek()) {
                    let Bound::Inf(hi) = hi else { break };
                    total += nested_integral(&[(lo, Bound::Inf(*hi))], &f, &moving, 0, [0.0; 3], &budget, limit_sample, false);
                }
                total
            }
        };
        if limit_sample && (budget.exhausted() || budget.rough.get() || budget.unresolved.get() || !v.is_finite()) {
            return Some(Ok((real(f64::NAN), true, infinite)));
        }
        if budget.unresolved.get() {
            // 有限の区間の激しい振動（#260）。収束しないのではなく、数値で求めきれない
            return Some(Err("中身の振動の回数が多すぎて、数値では積分の値を求めきれません（区間を短くすると求められることがあります）".into()));
        }
        if budget.nondecay.get() {
            return Some(Err("振動が小さくならないので、積分は収束しません（上の端までの積分が振動し続けて、極限がありません）".into()));
        }
        if budget.slowdecay.get() {
            return Some(Err("振動の小さくなり方が遅すぎて、積分が収束するかを確かめられません。収束する場合もありますが、数値では確かめられないので値を出しません".into()));
        }
        // 累次積分が上限に届いた・誤差が目標に届かずに値にならなかったときは、今までの点の和の道に戻さない
        // （戻すと、誤りの印なしに外れた値になる。∫₋₁¹∫₋₁¹ |x² − y²|^(−1/3) dx dy が 7.392。#360）
        let nested = levels.len() > 1 && !limit_sample;
        let failed = nested && (budget.exhausted() || !v.is_finite() && !infinite && budget.rough.get());
        if let Some(v) = if failed && !pv { self.separated(&levels, &g) } else { None } {
            return Some(Ok((v, false, false)));
        }
        if nested && budget.exhausted() {
            return Some(Err("計算の回数の上限に届いたので、累次積分の値を確かめられません（中身が発散しうる所・折れる所が多い、内側の積分の値が尖るなど）".into()));
        }
        if nested && !v.is_finite() && !infinite && budget.rough.get() {
            return Some(Err("累次積分の誤差の見積もりが目標に届かず、値を確かめられません（中身が発散しうる所の近くなど）".into()));
        }
        if budget.exhausted() {
            return None;
        }
        if !v.is_finite() {
            // 端に ∞ があって有限の値にならない: 発散している（今までの点の和にすると、意味の無い数になる）
            return infinite.then_some(Ok((real(v), true, true)));
        }
        let rough = budget.rough.get();
        if nested && rough {
            // 内側の積分の値が、外側の端で 1/x くらいの速さで大きくなる（∫₀¹∫₀ˣ dy dx/(x² + y²)）。前は 29.8 のような途中の値を出していた
            let moving = crate::breakpoints::Moving::new(&g, &names, self.params);
            let (a, b) = (bound_at(&bounds[0].0, &[]), bound_at(&bounds[0].1, &[]));
            let inner = crate::quad::Budget::new(CLOSED_BUDGET);
            let mut outer = |ts: &[f64], out: &mut [f64]| {
                for (o, &t) in out.iter_mut().zip(ts) {
                    *o = if inner.exhausted() { f64::NAN } else { nested_integral(&bounds, &f, &moving, 1, [t, 0.0, 0.0], &inner, false, false) };
                }
            };
            for (at, dir) in [(a, (b - a).signum()), (b, (a - b).signum())] {
                if at.is_finite() && (b - a).is_finite() && a != b {
                    if let Some(t @ crate::quad::Trouble::Diverges { .. }) = crate::quad::end_check(&mut outer, at, dir, 0.5 * (b - a).abs()) {
                        return Some(Err(trouble_message(&names[0], t).replacen("中身の大きさ", "内側の積分の大きさ", 1)));
                    }
                }
            }
        }
        if rough || budget.blurred.get() {
            add_note("積分の誤差の見積もりが目標（10⁻¹⁰）に届いていません（端で発散する・激しく振動するなど）");
        }
        Some(Ok((real(v), rough, infinite)))
    }

    /// 累次積分（変数 `names`、外側から。端 `bounds`、中身 `g`・その命令列 `f`）のいちばん内側の積分が発散するなら、その理由の文（#299）。
    /// 外側の変数を区間の中のありふれた 2 か所（0.382・0.637 の所）に決めて、内側を 1 重の積分と同じ道（区間を分ける点・端の検査）で調べ、
    /// どちらも発散すれば、外側の変数の値の多くで内側が発散するので、累次積分は発散する（入れ子の求積は、内側の発散を
    /// 有限の大きな値として外側に足していた。∫₀¹∫₋₁² dx/(1 − cos x) dy が 78.05）。1 か所でも発散しなければ何も言わない
    fn inner_divergence(&self, names: &[&str], bounds: &[(Bound, Bound)], g: &Expr, f: &crate::eval::Program) -> Option<String> {
        use num_complex::Complex64 as C;
        let n = names.len();
        if n < 2 {
            return None;
        }
        let value = |b: &Bound, p: &[f64]| match b {
            Bound::Inf(v) => *v,
            Bound::Prog(prog) => {
                let cols: Vec<[f64; 1]> = p.iter().map(|&v| [v]).collect();
                let inputs: Vec<&[f64]> = cols.iter().map(|c| c.as_slice()).collect();
                let mut out = [C::new(0.0, 0.0)];
                prog.eval_batch(&inputs, &mut out);
                crate::eval::as_real(out[0])
            }
        };
        let var = names[n - 1];
        let mut first: Option<String> = None;
        for frac in [0.381_966_011_250_105, 0.637_423_989_748_689_7] {
            let mut p = Vec::with_capacity(n - 1);
            for (lo, hi) in &bounds[..n - 1] {
                let (a, b) = (value(lo, &p), value(hi, &p));
                let t = match (a.is_finite(), b.is_finite()) {
                    (true, true) => a + (b - a) * frac,
                    (true, false) => a + frac,
                    (false, true) => b - frac,
                    (false, false) => frac,
                };
                if !t.is_finite() {
                    return None;
                }
                p.push(t);
            }
            let (a, b) = (value(&bounds[n - 1].0, &p), value(&bounds[n - 1].1, &p));
            if a.is_nan() || b.is_nan() || a == b {
                return None;
            }
            let fixed = g.substitute(&|v: &str| names[..n - 1].iter().position(|u| *u == v).map(|i| Expr::Num(p[i])));
            let found = crate::breakpoints::find(&fixed, var, self.params, a, b);
            if found.too_many_singular {
                return None;
            }
            let mut h = |ts: &[f64], out: &mut [f64]| {
                let cols: Vec<Vec<f64>> = (0..n).map(|k| if k + 1 == n { ts.to_vec() } else { vec![p[k]; ts.len()] }).collect();
                let inputs: Vec<&[f64]> = cols.iter().map(|c| c.as_slice()).collect();
                let mut vals = vec![C::new(0.0, 0.0); ts.len()];
                f.eval_batch(&inputs, &mut vals);
                for (o, v) in out.iter_mut().zip(&vals) {
                    *o = crate::eval::as_real(*v);
                }
            };
            let budget = crate::quad::Budget::new(CLOSED_BUDGET);
            let tol = crate::quad::Tol { rel: 1e-10, panels: 20_000, ends: false };
            match crate::quad::integrate_split(&mut h, a, b, &found.points, false, tol, &budget) {
                Err(t @ crate::quad::Trouble::Diverges { .. }) if first.is_none() => {
                    let at: Vec<String> = names[..n - 1].iter().zip(&p).map(|(u, v)| format!("{u} = {}", short_number(*v))).collect();
                    let why = trouble_message(var, t);
                    first = Some(why.replacen("積分は発散します（", &format!("内側の {var} の積分が発散するので、積分は発散します（{} のとき、", at.join("・")), 1));
                }
                Err(crate::quad::Trouble::Diverges { .. }) => {}
                _ => return None,
            }
        }
        first
    }

    /// 中身の値が複素数の 1 重の定積分 $\int_a^b g(t)\,dt$（文書 6 の Z2。`f` は g を `var` の Program にしたもの）。
    /// 区間を分ける点は、複素積分の経路の片なら [`Self::contour_integral`] が探した特異点の t、ふつうの積分なら `var` を複素数にして
    /// 実軸の区間 [a, b] の近くの特異点を探す（同じ [`crate::contour::near_path`]）。[`crate::quad::integrate_split_c`] で積み、
    /// 端・分けた点で発散すれば「…の上に特異点」、収束を確かめられない・誤差が目標に届かない・値が有限でなければ
    /// 「…の近くに特異点がある可能性」の誤り（値を黙って返さない。担当 A の理由）
    fn complex_closed(&mut self, g: &Expr, f: &crate::eval::Program, var: &str, a: f64, b: f64) -> Result<(num_complex::Complex64, bool, bool), String> {
        let mut h = |ts: &[f64], out: &mut [num_complex::Complex64]| f.eval_batch(&[ts], out);
        self.complex_closed_by(g, &mut h, var, a, b)
    }

    /// [`Self::complex_closed`] の中身の値を、関数 `h`（点の列 → 値の列）で渡す形（文書 6 の Z5: 経路に沿って続けた多価関数の値）
    fn complex_closed_by(
        &mut self,
        g: &Expr,
        h: &mut dyn FnMut(&[f64], &mut [num_complex::Complex64]),
        var: &str,
        a: f64,
        b: f64,
    ) -> Result<(num_complex::Complex64, bool, bool), String> {
        use crate::contour::SingularKind;
        use crate::quad::Trouble;
        // 経路の片の積分（中身の中の別の積分は、経路の片ではない）
        let piece = if var == crate::contour::PATH_VAR { self.contour_piece.clone() } else { None };
        let place = if piece.is_some() { "経路" } else { "積分の範囲" };
        // 文言の点: 経路なら z = γ(t)、ふつうの積分なら積分の変数の値
        let gamma = piece.as_ref().and_then(|p| crate::eval::Program::compile_with(&p.gamma, &[crate::contour::PATH_VAR], self.params).ok());
        let point = |t: f64| -> String {
            match &gamma {
                Some(p) => {
                    let mut o = [num_complex::Complex64::new(0.0, 0.0)];
                    p.eval_batch(&[&[t]], &mut o);
                    format!("z ≈ {}", complex_text(o[0]))
                }
                None => format!("{var} ≈ {}", short_number(t)),
            }
        };
        let mut close = piece.as_ref().and_then(|p| p.near.clone());
        // ふつうの積分で見つけた特異点（値の丸めの誤差の確かめに使う。経路の片は contour_integral が全体で確かめる）
        let mut found: Vec<crate::contour::NearSingularity> = Vec::new();
        let cuts: Vec<f64> = match piece.as_ref().and_then(|p| p.cuts.clone()) {
            Some(c) => c,
            None => {
                let seg = crate::contour::param(&Expr::Var(var.into()), var, Expr::Num(a), Expr::Num(b), crate::contour::Shape::Segment)?;
                match crate::contour::near_path(g, var, &seg, self.params) {
                    Some(near) => {
                        if let Some(n) = near.iter().find(|n| n.on_path && matches!(n.s.kind, SingularKind::Pole(_))) {
                            return Err(format!(
                                "{place}の上に中身の特異点（{}）があります（{}）。そこで中身が発散するので、積分は発散します",
                                singular_kind_text(n.s.kind),
                                point(n.t)
                            ));
                        }
                        if let Some(n) = near.iter().find(|n| n.dist < 1e-2 * (b - a)) {
                            close = Some(near_text(var, n));
                        }
                        let cuts = near.iter().filter(|n| n.dist <= 0.25 * (b - a)).map(|n| n.t).collect();
                        found = near;
                        cuts
                    }
                    None => Vec::new(),
                }
            }
        };
        let budget = crate::quad::Budget::new(CLOSED_BUDGET);
        let tol = crate::quad::Tol { rel: 1e-10, panels: 20_000, ends: false };
        let maybe = |why: String| match &close {
            // 特異点が見つかっていて、とても近い: 丸めの誤差で値を確かめられない
            Some(c) => format!("{place}のすぐ近くに特異点 {c}があり、{why}。値を出しません（{place}を少しずらしてください）"),
            None => format!("{place}の近くに特異点がある可能性があります（{why}）。値を出しません（{place}を少しずらして確かめてください）"),
        };
        match crate::quad::integrate_split_c(h, a, b, &cuts, tol, &budget) {
            // 見つけた特異点がすぐ近くにある（上ではない）: 端の近くまで分けきれずに発散に見えた
            Err(Trouble::Diverges { .. }) if close.is_some() => {
                Err(maybe(format!("{} の近くで中身が大きくなりすぎて、積分が収束するかを確かめられません", point(cuts_near(&cuts, a, b)))))
            }
            Err(Trouble::Diverges { at, .. }) => Err(format!("{place}の上に特異点があります（{} の近くで中身が発散します）。積分は発散します", point(at))),
            Err(Trouble::Unsure { at, .. }) => Err(maybe(format!("{} の近くで中身が大きくなり、積分が収束するかを確かめられません", point(at)))),
            Err(Trouble::TooManyPoints) => Err(maybe("中身が発散しうる点が多すぎて、区間を分けきれません".into())),
            Err(Trouble::Unchecked { at }) => Err(maybe(format!("区間が短すぎて、{} の近くを調べられません", point(at)))),
            Ok(_) if budget.exhausted() => Err(maybe("計算の回数の上限に届きました".into())),
            Ok(v) if !(v.re.is_finite() && v.im.is_finite()) => Err(maybe("値が有限になりません".into())),
            Ok(_) if budget.rough.get() => Err(maybe("積分の誤差の見積もりが目標（10⁻¹⁰）に届きません".into())),
            Ok(v) => {
                check_rounding(v, &found, place, var, b - a)?;
                Ok((v, false, false))
            }
        }
    }

    /// 添字つきの最大・最小 $\max_{t \in [a, b]} g(t)$（計画 M12）: 範囲を 64 等分した 65 点での値の max・min（近似）
    /// `max_{t ∈ [a, b]} g`・`min` で、a・b・g が t とパラメータだけの式のとき（計画 P1-7。A69 + 区間演算）。
    /// 区間演算が使える式は分枝限定法: 区間の上限（最大なら）の大きい順に半分に分け、真ん中の値で今までの最大を更新し、
    /// 上限が今までの最大 + 許容（1e-12 倍）以下の区間は捨てる。残りが無くなれば、その値は 1e-12 の精度で保証つき。
    /// 区間演算が使えない式（特殊関数）は、4,097 点で探して、いちばん良い点の周りを黄金分割で詰める（近似。説明に注意を出す）。
    /// 定数にならなければ None（今までの 65 点の近似の式にする）。値があふれる点か、限りなく大きくなる点があれば ±∞
    /// （捨てて残りだけで選ぶと、$\max_{[-10,10]}\lvert x^{500}\rvert$ が $10^{308}$ ほどの、間違った有限の数になる）
    fn closed_extremum(&mut self, max: bool, var: &str, lo: &Expr, hi: &Expr, g: &Expr) -> Option<f64> {
        use crate::eval::Program;
        use crate::interval::{Interval, Range};
        use num_complex::Complex64 as C;
        let num = |e: &Expr| -> Option<f64> {
            let p = Program::compile_with(e, &[], self.params).ok()?;
            let mut out = [C::new(0.0, 0.0)];
            p.eval_batch(&[], &mut out);
            Some(crate::eval::as_real(out[0])).filter(|v| v.is_finite())
        };
        let (a, b) = (num(lo)?, num(hi)?);
        let f = Program::compile_with(g, &[var], self.params).ok()?;
        USED_PARAMS.with(|u| {
            let mut u = u.borrow_mut();
            for p in f.used_params() {
                if !u.contains(p) {
                    u.push(p.clone());
                }
            }
        });
        let (a, b) = (a.min(b), a.max(b));
        // 最大を求める形にそろえる（最小は −g の最大）
        let sign = if max { 1.0 } else { -1.0 };
        let vals = |ts: &[f64]| -> Vec<f64> {
            let mut out = vec![C::new(0.0, 0.0); ts.len()];
            f.eval_batch(&[ts], &mut out);
            out.iter().map(|v| sign * crate::eval::as_real(*v)).collect()
        };
        let pick = |ts: &[f64], vs: &[f64]| ts.iter().zip(vs).filter(|(_, v)| v.is_finite()).fold((f64::NAN, f64::NEG_INFINITY), |m, (&t, &v)| if v > m.1 { (t, v) } else { m });
        let ts: Vec<f64> = (0..=4096).map(|k| a + (b - a) * k as f64 / 4096.0).collect();
        let first = vals(&ts);
        if first.contains(&f64::INFINITY) {
            return Some(sign * f64::INFINITY);
        }
        let (mut best_t, mut best) = pick(&ts, &first);
        if best == f64::NEG_INFINITY {
            return None; // どこでも値が実数にならない
        }
        // 本当の最大までの離れの上界
        let mut width = f64::INFINITY;
        if f.supports_interval() && a < b {
            // 分枝限定法（上限の大きい順。BinaryHeap は最大を先に出す）
            let upper = |lo: f64, hi: f64| -> f64 {
                match f.eval_interval(&[Interval::new(lo, hi)]) {
                    Range::Known(iv) => if max { iv.hi } else { -iv.lo },
                    Range::Unknown => f64::INFINITY,
                }
            };
            let mut heap = std::collections::BinaryHeap::new();
            let key = |u: f64| (u.to_bits() as i64 ^ (((u.to_bits() as i64) >> 63) & i64::MAX)) as i128;
            heap.push((key(upper(a, b)), a.to_bits(), b.to_bits()));
            let mut steps = 0;
            let mut proved = false;
            while let Some((_, lb, hb)) = heap.pop() {
                let (l, h) = (f64::from_bits(lb), f64::from_bits(hb));
                let u = upper(l, h);
                // 上限の大きい順に出てくるので、これが今までの最大 + 許容以下なら、残り全部も以下（証明が済んだ）
                if u <= best + 1e-12 * best.abs().max(1e-300) {
                    proved = true;
                    break;
                }
                steps += 1;
                if steps > 20_000 {
                    width = u;
                    break;
                }
                let m = 0.5 * (l + h);
                if m <= l || m >= h {
                    continue; // 浮動小数点の幅の下限（この区間の値は端の点で見ている）
                }
                let v = vals(&[m])[0];
                if v == f64::INFINITY {
                    return Some(sign * v);
                }
                if v.is_finite() && v > best {
                    (best_t, best) = (m, v);
                }
                for (p, q) in [(l, m), (m, h)] {
                    let uq = upper(p, q);
                    if uq > best + 1e-12 * best.abs().max(1e-300) {
                        heap.push((key(uq), p.to_bits(), q.to_bits()));
                    }
                }
            }
            if proved || heap.is_empty() {
                return Some(sign * best);
            }
        }
        // 区間演算が使えない・分枝限定が終わらない: いちばん良い点の周りを黄金分割で詰める（近似）
        let step = (b - a) / 4096.0;
        let (mut lo_t, mut hi_t) = ((best_t - step).max(a), (best_t + step).min(b));
        let r = 0.618_033_988_749_895;
        // 隣に、値の無い点か、符号が逆の大きい値があったか（1/|x| の 0・tan の極・あふれ）
        let odd = |v: f64| v.is_nan() || v < -1e12;
        let mut torn = vals(&[lo_t, hi_t]).into_iter().any(odd);
        // 詰めるほど伸び続けるか（極をわずかに外して登っている）
        let mut half = best;
        for k in 0..80 {
            if k == 40 {
                half = best;
            }
            let (c, d) = (hi_t - r * (hi_t - lo_t), lo_t + r * (hi_t - lo_t));
            let v = vals(&[c, d]);
            if v.contains(&f64::INFINITY) {
                return Some(sign * f64::INFINITY);
            }
            torn |= v.iter().copied().any(odd);
            if v[0] >= v[1] { hi_t = d } else { lo_t = c }
            for vv in v {
                if vv.is_finite() && vv > best {
                    best = vv;
                }
            }
        }
        if best > 1e12 && (torn || best > 100.0 * half.max(1.0)) {
            return Some(sign * f64::INFINITY);
        }
        add_note("max・min は 4,097 点と黄金分割での近似（区間演算が使えない式）");
        crate::claim::doubt::mark_within(crate::claim::doubt::Side::of(max), crate::claim::doubt::SEARCHED, (width - best).max(0.0));
        Some(sign * best)
    }

    fn extremum(&mut self, max: bool, var: &str, args: &[Expr], body: &Expr) -> Result<Expr, String> {
        let [lo, hi] = args else { return Err("max・min は、max_{t ∈ [0, 1]} の形で範囲を書いてください".into()) };
        let (lo, hi) = (self.scalar(lo)?, self.scalar(hi)?);
        if !self.whole_tails && self.endless_within(body, &[var.to_string()]) {
            if let Some(v) = self.with_whole_tails(|x| x.scalar(body)).ok().and_then(|g| self.closed_extremum(max, var, &lo, &hi, &g)) {
                return extremum::reached(v, max).map(Expr::Num);
            }
        }
        let g = self.scalar(body)?;
        // 値が定数になるもの（範囲と中身が t とパラメータだけ）は、分枝限定法で保証つきの最大・最小にする
        if let Some(v) = self.closed_extremum(max, var, &lo, &hi, &g) {
            return extremum::reached(v, max).map(Expr::Num);
        }
        // 線分までの距離 min_{t ∈ [0, 1]} √(t の 2 次式) は、頂点を範囲に収めた閉じた形で（文書 26 の SN18）
        if let Some(e) = crate::views::setmath::clamped_minimum(&g, var, &lo, &hi).filter(|_| !max) {
            return Ok(e);
        }
        let range = crate::parser::SetE::Interval { lo: lo.clone(), hi: hi.clone(), lo_open: false, hi_open: false };
        if let Some(e) = self.exact_extremum(max, true, var, range, &g) {
            return Ok(e);
        }
        Ok(self.sampled_extremum(max, var, &lo, &hi, &g))
    }

    /// 座標などによって変わる最大・最小（`attained`）・上限・下限が、式の計算だけで求まれば、その場合分けの式（文書 33 の TI9）
    pub(crate) fn exact_extremum(&self, max: bool, attained: bool, var: &str, range: crate::parser::SetE, g: &Expr) -> Option<Expr> {
        let cond = crate::parser::Formula::In(Expr::Var(var.into()), range);
        let b = crate::judge::bounds::exact(g, &cond, vec![var.to_string()], max, attained, self.params)?.ok()?;
        let name = match (max, attained) {
            (true, true) => "max",
            (false, true) => "min",
            (true, false) => "sup",
            (false, false) => "inf",
        };
        crate::value_logic::extent::tell(&b, name);
        Some(b.value)
    }

    /// 座標などによって変わる最大・最小の、等分した点での式
    fn sampled_extremum(&mut self, max: bool, var: &str, lo: &Expr, hi: &Expr, g: &Expr) -> Expr {
        const N: usize = 64;
        let f = if max { crate::functions::Func::Max } else { crate::functions::Func::Min };
        let mut terms = Vec::with_capacity(N + 1);
        for k in 0..=N {
            let s = k as f64 / N as f64;
            let t = crate::diff::add(crate::diff::mul(Expr::Num(1.0 - s), lo.clone()), crate::diff::mul(Expr::Num(s), hi.clone()));
            terms.push(g.substitute(&|v| (v == var).then(|| t.clone())));
        }
        // 平衡のとれた木で max・min をとる
        while terms.len() > 1 {
            let mut next = Vec::with_capacity(terms.len().div_ceil(2));
            let mut it = terms.into_iter();
            while let Some(a) = it.next() {
                next.push(match it.next() {
                    Some(b) => Expr::Call(f, vec![a, b]),
                    None => a,
                });
            }
            terms = next;
        }
        add_note(SAMPLED_EXTREMUM);
        crate::claim::doubt::mark(crate::claim::doubt::Side::Loose, crate::claim::doubt::SEARCHED);
        terms.pop().unwrap_or(Expr::Num(0.0))
    }

    /// 不定積分（積分定数を省いた形）: 表で扱える形は記号で（`integrate.rs`）、扱えなければ数値で $\int_0^x f(t)\,dt$
    /// （そのときの積分定数は F(0) = 0 になるもの）
    fn indefinite(&mut self, var: &str, body: &Expr) -> Result<Expr, String> {
        let f = match self.val(body)? {
            Val::S(s) => s,
            Val::Fn { arity: 1, body } => apply_body(&body, &[Expr::Var(var.to_string())]),
            Val::Fn { .. } => return Err(fn_as_value_error(body)),
        };
        if let Some(big_f) = crate::integrate::antiderivative(&f, var) {
            return Ok(big_f);
        }
        // 数値: 0 から x まで（中身はもう展開済みなので、そのまま積分の変数を入れる）
        self.integral(var, &[Expr::Num(0.0), Expr::Var(var.to_string())], &f)
    }

    /// 今展開している関数の定義の、引数の名前（定義の外・引数の無い定義では None）
    /// 関数の定義の引数の名前（無ければ x, y, z。J_F と点を省いたとき）
    pub(crate) fn names_of(&self, name: &str) -> Vec<String> {
        match self.defs.get(name) {
            Some(Def::Function { args, .. }) => args.clone(),
            _ => ["x", "y", "z"].map(String::from).to_vec(),
        }
    }

    /// 点での値 `@at(微分 f(x), x, p)` で、f が引数 2〜3 個の関数なら、その名前と引数の数
    fn lone_point(&self, args: &[Expr]) -> Option<(String, usize)> {
        let ([_, Expr::Var(letter), _], Some((name, [Expr::Var(given)]))) = (args, crate::parser::differentiated_call(&args[0])) else { return None };
        match self.defs.get(name) {
            Some(Def::Function { args, .. }) if letter == given && matches!(args.len(), 2 | 3) => Some((name.to_string(), args.len())),
            _ => None,
        }
    }

    fn formal_args(&self) -> Option<&'a [String]> {
        match self.defs.get(self.stack.last()?) {
            Some(Def::Function { args, .. }) => Some(args),
            _ => None,
        }
    }

    /// 勾配の座標の、今の式の中での名前: ふつうは x, y, z。写像の定義 $G(x, y) = (x, y) - h\nabla f(x, y)$ の中では、引数の x, y は
    /// 内部の名前 `#0`, `#1` になっている（そのまま x で微分すると、黙って 0 になる）。引数が x, y, z のどれでもない定義（$G(a, b)$）で、
    /// 引数の数が `arity` と同じなら、引数を順に座標と読む
    fn coordinates(&self, arity: usize) -> Vec<String> {
        const XYZ: [&str; 3] = ["x", "y", "z"];
        let formal = self.formal_args().unwrap_or_default();
        if formal.len() == arity && arity <= 3 && !formal.iter().any(|a| XYZ.contains(&a.as_str())) {
            return (0..arity).map(arg_name).chain(XYZ[arity..].iter().map(|c| c.to_string())).collect();
        }
        XYZ.iter().map(|c| formal.iter().position(|a| a == c).map_or(c.to_string(), arg_name)).collect()
    }

    /// 勾配（文書 25 の FV4）。`v` は `arg` を展開したスカラーの式。成分は 3 つ。ただし相手が 2 成分のベクトルのとき
    /// （[`Expander::bin_flat`]）は、2 変数の式なら 2 つ
    fn gradient(&mut self, arg: &Expr, v: &Expr) -> Result<Expr, String> {
        use crate::diff::diff;
        // 引数が x, y, z のどれでもない定義の中の ∇L(a, b)・∇f(r(t), s(t)): L の勾配に、書いた引数を入れる
        let own = self.formal_args().is_some_and(|f| !f.iter().any(|a| matches!(a.as_str(), "x" | "y" | "z")));
        let (mut items, arity) = match arg {
            Expr::Apply { name, primes: 0, args } if own && args.len() <= 3 && matches!(self.defs.get(name), Some(Def::Function { .. })) => {
                let args = args.iter().map(|a| self.scalar(a)).collect::<Result<Vec<_>, _>>()?;
                match self.def_value(name)? {
                    Some(Val::Fn { arity, body }) if arity == args.len() => {
                        let parts = (0..3).map(|k| if k < arity { Ok(apply_body(&diff(&body, &arg_name(k))?, &args)) } else { Ok(Expr::Num(0.0)) });
                        (parts.collect::<Result<Vec<_>, String>>()?, arity)
                    }
                    _ => return Err(fn_as_value_error(arg)),
                }
            }
            _ => {
                // 関数の引数の数。式（値の定義も）なら、z を使うかで見る
                let arity = match arg {
                    Expr::Apply { args, .. } => Some(args.len()),
                    Expr::Var(name) => match self.defs.get(name) {
                        Some(Def::Function { args, .. }) => Some(args.len()),
                        _ => None,
                    },
                    _ => None,
                };
                // 引数に無い x, y, z が本体に残っていれば、それで微分する（F(t) = ∇(x² + y²)）
                let free = ["x", "y", "z"].iter().any(|c| v.uses_var(c));
                let formal = self.formal_args().map_or(0, |f| f.len());
                let coords = self.coordinates(if free { 0 } else { arity.unwrap_or(formal) });
                let arity = arity.unwrap_or(if v.uses_var(&coords[2]) { 3 } else { 2 });
                (coords.iter().map(|c| diff(v, c)).collect::<Result<Vec<_>, _>>()?, arity)
            }
        };
        // 定義の無い名前の ∇q を 0 とみて、黙って (x, y) − h∇q = (x, y) にしない
        if let (true, Expr::Var(q)) = (self.flat_gradient, arg) {
            if self.defs.get(q).is_none() && !self.params.contains_key(q) && definable(q) && !q.starts_with('#') {
                return Err(format!("{NO_FUNCTION} {q} がありません（{q}(x, y) = … の行を足してください）"));
            }
        }
        if self.flat_gradient && arity <= 2 {
            items.truncate(2);
        }
        Ok(Expr::Tuple(items))
    }

    /// 2 成分と 3 成分で合わなかった二項演算を、2 変数の $\nabla f$ を 2 成分にして計算し直す（$(x, y) - h\nabla f(x, y)$・
    /// $H^{-1}\nabla f(x, y)$。文書 25 の FV4）。それでも合わなければ、元の誤り `err`（∇ の相手の関数が無いときは、そのこと）
    fn bin_flat(&mut self, op: BinOp, a: &Expr, b: &Expr, whole: &Expr, err: String) -> Result<Val, String> {
        let depth = self.stack.len();
        self.flat_gradient = true;
        let out = (|| {
            let (va, vb) = (self.val(a)?, self.val(b)?);
            self.bin(op, va, vb, whole)
        })();
        self.flat_gradient = false;
        self.stack.truncate(depth);
        out.map_err(|e: String| if e.starts_with(NO_FUNCTION) { e } else { err })
    }

    /// 領域の上の重積分 `@intset((x, y), 条件…)(中身)`。条件を「変数 ≤ 式」の形の範囲に分け、
    /// 内側の変数の範囲が外側の変数だけで決まる順番を探して、累次積分にする。範囲の形にならない条件（x² + y² ≤ 1 など）は、
    /// 中身に「条件の外では 0」を掛けた近似にする（境目で値が飛ぶので、誤差は 10⁻² ほど）
    /// 勾配・発散・回転・ラプラシアン（座標は x, y, z）。中身が関数の名前なら、座標に当てはめる
    fn vector_operator(&mut self, op: &str, arg: &Expr) -> Result<Expr, String> {
        // 決めていない関数 u の Δu・∇·u は、u の値が分からない（x で微分して 0 にしない）。x, y, z そのものと、スライダーの数は今までどおり
        if let Expr::Var(q) = arg {
            let coordinate = crate::equation::coord_index(q).is_some() || q.starts_with('#') || matches!(q.as_str(), "r" | "theta" | "phi" | "rho" | "t");
            if !coordinate && self.undefined_name(q) {
                return Err(format!("{NO_FUNCTION} {q} がありません（{q} が決まっていません。{q}(x, y) = … の行を足してください）"));
            }
        }
        // 引数が x, y, z のどれでもない定義の中の ∇·F(a, b)・∇²f(r(t), s(t)): F のほうの答えに、書いた引数を入れる（勾配と同じ）
        let own = self.formal_args().is_some_and(|f| !f.iter().any(|a| matches!(a.as_str(), "x" | "y" | "z")));
        if let Expr::Apply { name, primes: 0, args } = arg {
            if op != "grad" && own && args.len() <= 3 && matches!(self.defs.get(name), Some(Def::Function { .. })) {
                let args = args.iter().map(|a| self.scalar(a)).collect::<Result<Vec<_>, _>>()?;
                return match self.def_value(name)? {
                    Some(Val::Fn { arity, body }) if arity == args.len() => {
                        Ok(apply_body(&vector_derivative(op, &body, &[arg_name(0), arg_name(1), arg_name(2)])?, &args))
                    }
                    _ => Err(fn_as_value_error(arg)),
                };
            }
        }
        // ∇f × F は (∇f) × F、∇f · ∇g は (∇f) · (∇g)（外積と、ベクトルを掛けた積の勾配ではない）
        if op == "grad" {
            if let Some((f, field, whole)) = gradient_factor(arg) {
                if matches!(self.val(field)?, Val::S(Expr::Tuple(_)) | Val::Fn { body: Expr::Tuple(_), .. }) && !matches!(self.val(f)?, Val::S(Expr::Tuple(_)) | Val::Fn { body: Expr::Tuple(_), .. }) {
                    return match self.val(&whole)? {
                        Val::S(s) => Ok(s),
                        Val::Fn { .. } => Err(fn_as_value_error(arg)),
                    };
                }
            }
        }
        let v = match self.val(arg)? {
            Val::S(s) => s,
            Val::Fn { arity, body } if arity <= 3 => {
                let coords = self.coordinates(arity);
                apply_body(&body, &coords.into_iter().take(arity).map(Expr::Var).collect::<Vec<_>>())
            }
            Val::Fn { .. } => return Err(fn_as_value_error(arg)),
        };
        if op == "grad" && !matches!(v, Expr::Tuple(_)) {
            return self.gradient(arg, &v);
        }
        // 引数に無い x, y, z が残っていれば、それで微分する（F(t) = ∇·(x², y)）
        let free = ["x", "y", "z"].iter().any(|c| v.uses_var(c));
        let formal = self.formal_args().map_or(0, |f| f.len());
        vector_derivative(op, &v, &self.coordinates(if free { 0 } else { formal }))
    }

    /// 方向微分 $D_{\mathbf u} f = \sum_i \frac{\partial f}{\partial x_i} \frac{u_i}{\lVert\mathbf u\rVert}$（文書 2 の W0。D5・D6）。
    /// 座標は x, y, z の先頭 n 個（n は u の成分の数 = 2 か 3）。中身が関数の名前なら、座標に当てはめる。
    /// u は単位ベクトルに直して計算する（単位ベクトルでなければ説明に書く）。点での値は外側の `@at` が入れる
    fn directional(&mut self, u: &Expr, body: &Expr, unit: bool) -> Result<Expr, String> {
        use crate::diff::{add, diff_n_marked, div, mul, pow};
        if let Some(flipped) = self.boolean_direction(u, body)? {
            return Ok(flipped);
        }
        let (comps, f) = self.directional_parts(u, body)?;
        // 長さ。成分が全部実数の定数なら値を確かめる（0 なら誤り、1 なら割らない）
        let norm = match self.real_values(&comps) {
            _ if !unit => Expr::Num(1.0),
            Some(v) => {
                let r = crate::accurate::norm(&v);
                if r == 0.0 {
                    return Err("方向微分の向きのベクトルが 0 です".into());
                }
                if !r.is_finite() {
                    return Err("方向微分の向きのベクトルの長さが有限ではありません".into());
                }
                // (0.6, 0.8) の長さは 1 から 1 ulp ずれることがある。そのくらいなら単位ベクトルとして扱う
                Expr::Num(if (r - 1.0).abs() <= 4.0 * f64::EPSILON { 1.0 } else { r })
            }
            None => pow(comps.iter().fold(Expr::Num(0.0), |s, c| add(s, mul(c.clone(), c.clone()))), Expr::Num(0.5)),
        };
        let square = self.real_values(&comps).map(|v| v.iter().map(|c| c * c).sum::<f64>());
        if norm != Expr::Num(1.0) {
            self.told_length(&along(true, square, None), ALONG_UNIT);
        } else if !unit && self.real_values(&comps).is_none_or(|v| (crate::accurate::norm(&v) - 1.0).abs() > 1e-12) {
            self.told_length(&along(false, square, None), ALONG);
        }
        let mut s = Expr::Num(0.0);
        // 定義の中では、引数の x, y, z は内部の名前になっている（勾配・∇· と同じ決まり）。引数が x, y, z のどれでもない定義の中の
        // D_u f(a, b)・D_u f(r(t), s(t)) は、f の導関数に、書いた引数を入れる
        let own = self.formal_args().is_some_and(|f| !f.iter().any(|a| matches!(a.as_str(), "x" | "y" | "z")));
        let inner = match body {
            Expr::Apply { name, primes: 0, args } if own && args.len() == comps.len() && matches!(self.defs.get(name), Some(Def::Function { .. })) => {
                let args = args.iter().map(|a| self.scalar(a)).collect::<Result<Vec<_>, _>>()?;
                match self.def_value(name)? {
                    Some(Val::Fn { arity, body }) if arity == args.len() => Some((body, args)),
                    _ => None,
                }
            }
            _ => None,
        };
        let free = DIRECTIONAL_XYZ.iter().any(|c| f.uses_var(c));
        let formal = self.formal_args().map_or(0, |f| f.len());
        let coords = self.coordinates(if free { 0 } else { formal });
        for (k, (c, x)) in comps.iter().zip(&coords).enumerate() {
            let d = match &inner {
                Some((g, args)) => apply_body(&diff_n_marked(g, &arg_name(k), 1)?, args),
                None => diff_n_marked(&f, x, 1)?,
            };
            s = add(s, mul(d, c.clone()));
        }
        Ok(div(s, norm))
    }

    /// 向きの長さの注 `note`。点での値まで書いた注（頭が同じ）があれば、足さない（同じ行を何度か展開しても 1 回だけ）
    fn told_length(&self, note: &str, head: &str) {
        if !noted(&|n| n.starts_with(head)) {
            add_note(note);
        }
    }

    /// ブール関数の向きつき差分 $D_{\mathbf v} f(x) = f(x) \oplus f(x \oplus \mathbf v)$（文書 32。v の 1 の成分を同時に反転する）。
    /// 中身の全体が 0・1 の値の演算でなければ None（ふつうの方向微分）
    fn boolean_direction(&mut self, u: &Expr, body: &Expr) -> Result<Option<Expr>, String> {
        use crate::functions::Func;
        // 中身と、反転する引数の式。引数が x, y, z のどれでもない定義の中の D_v f(a, b) は、書いた引数を反転する
        let own = self.formal_args().is_some_and(|f| !f.iter().any(|a| matches!(a.as_str(), "x" | "y" | "z")));
        let value = match body {
            Expr::Apply { name, primes: 0, args } if own && args.len() > 1 => match self.def_value(name) {
                Ok(Some(Val::Fn { arity, body })) if arity == args.len() && crate::value_logic::is_boolean(&body) => {
                    let args = args.iter().map(|a| self.scalar(a)).collect::<Result<Vec<_>, _>>()?;
                    Some((body, Some(args)))
                }
                _ => None,
            },
            _ => None,
        };
        let value = match value {
            Some(v) => v,
            // 読めない中身の誤りは、ふつうの方向微分が言う
            None => match self.val(body) {
                Ok(Val::Fn { arity, body }) if crate::value_logic::is_boolean(&body) => {
                    let coords = self.boolean_coordinates(arity).into_iter().map(Expr::Var).collect();
                    (body, Some(coords))
                }
                Ok(Val::S(e)) if crate::value_logic::is_boolean(&e) => (e, None),
                _ => return Ok(None),
            },
        };
        // 向き e_1 は、中身の変数の数の基本ベクトル（文書 32 の BA3）
        let u = value.1.as_ref().and_then(|a| self.basis_vector(u, a.len())).unwrap_or_else(|| u.clone());
        let Val::S(Expr::Tuple(comps)) = self.val(&u)? else { return Ok(None) };
        let n = comps.len();
        // 座標の式は、座標を #v0, #v1, … に替えて関数にそろえる（外の定義の引数 #0 と混ぜない）
        let mark = if value.1.is_some() { "#" } else { "#v" };
        let (g, args) = match value {
            (g, Some(args)) => (g, args),
            (e, None) => {
                let coords = self.boolean_coordinates(n);
                (e.substitute(&|v| coords.iter().position(|c| c == v).map(|k| Expr::Var(format!("#v{k}")))), coords.into_iter().map(Expr::Var).collect::<Vec<_>>())
            }
        };
        if args.len() != n {
            return Err(format!("{} は {} 変数ですが、向きは {n} 次元です", if let Expr::Var(v) = body { v.as_str() } else { "関数" }, args.len()));
        }
        let mut moved = Vec::with_capacity(n);
        for (c, a) in comps.iter().zip(&args) {
            match self.constant_value(c).map(|v| v.re) {
                Some(v) if v != 0.0 && v != 1.0 => {
                    return Err(format!("ブール関数の差分 D_v f の向き v は、0 と 1 の組で書いてください（{} が入っています）", crate::equation::format_number(v)));
                }
                _ => {}
            }
            // スライダーの成分は、値が変わっても式の形を変えない
            moved.push(match c {
                Expr::Num(0.0) => a.clone(),
                Expr::Num(_) => Expr::Call(Func::BNot, vec![a.clone()]),
                c => Expr::Call(Func::BXor, vec![a.clone(), c.clone()]),
            });
        }
        let put = |to: &[Expr]| g.substitute(&|v: &str| v.strip_prefix(mark).and_then(|k| k.parse::<usize>().ok()).and_then(|k| to.get(k).cloned()));
        add_note("ブール関数なので、向き v の差分 f(x) ⊕ f(x ⊕ v) で計算");
        Ok(Some(Expr::Call(Func::BXor, vec![put(&args), put(&moved)])))
    }

    /// [`Expander::coordinates`] の、4 つ以上の座標（x, y, z, w, …）でも使える形
    fn boolean_coordinates(&self, n: usize) -> Vec<String> {
        if n <= 3 {
            return self.coordinates(n).into_iter().take(n).collect();
        }
        let formal = self.formal_args().unwrap_or_default();
        let named = |k: usize| crate::equation::coord_name(k);
        if formal.len() == n && !(0..n).any(|k| formal.contains(&named(k))) {
            return (0..n).map(arg_name).collect();
        }
        (0..n).map(|k| formal.iter().position(|a| *a == named(k)).map_or(named(k), arg_name)).collect()
    }

    /// 方向微分の向きの成分（2 つか 3 つ）と、中身の式（座標 x, y（, z）の式。関数の名前なら座標に当てはめる）
    fn directional_parts(&mut self, u: &Expr, body: &Expr) -> Result<(Vec<Expr>, Expr), String> {
        // 名前だけの向き・中身が、定義もパラメータも無い名前のまま残ったら、そう言う（W0 では「成分のベクトルで書いてください」・
        // 値 0 になっていた。D_{\mathbf{v}} f の v の行が無い・f の行が無いとき）
        let undefined = |e: &Expr, v: &Val, params: &Params| match (e, v) {
            (Expr::Var(name), Val::S(Expr::Var(got))) if name == got && !params.contains_key(name) && !DIRECTIONAL_XYZ.contains(&name.as_str()) => {
                Some(name.clone())
            }
            _ => None,
        };
        let uv = self.val(u)?;
        if let Some(name) = undefined(u, &uv, self.params) {
            let v = name.strip_prefix("vec_").unwrap_or(&name);
            return Err(format!("方向微分の向きのベクトル {v} が定義されていません（{v} を (3, 4) のような組で定義する行を足してください）"));
        }
        let comps = match uv {
            Val::S(Expr::Tuple(c)) if (2..=3).contains(&c.len()) => c,
            _ => return Err("方向微分 D_u の向きは、2 つか 3 つの成分のベクトルで書いてください（例: D_{(1, 2)} f・D_{\\mathbf{u}} f）".into()),
        };
        let n = comps.len();
        let bv = self.val(body)?;
        if let Some(name) = undefined(body, &bv, self.params) {
            return Err(format!("{name} は定義されていません（方向微分は、{name}(x, y) = … と定義した関数か、x, y の式に使ってください）"));
        }
        let f = match bv {
            Val::S(Expr::Tuple(_)) => return Err("方向微分 D_u はスカラーの式（関数）に使ってください".into()),
            Val::S(s) => s,
            Val::Fn { arity, body: b } if arity == n => apply_body(&b, &self.coordinates(n).into_iter().take(n).map(Expr::Var).collect::<Vec<_>>()),
            Val::Fn { arity, .. } => {
                let name = match body {
                    Expr::Var(v) => v.clone(),
                    _ => "関数".into(),
                };
                return Err(format!("{name} は {arity} 変数ですが、向きは {n} 次元です"));
            }
        };
        Ok((comps, f))
    }

    /// 点での方向微分 `@at(@ddir(u) f, x, a, y, b)`（文書 2 の W1）。点と向きがどれも数で、点の名前が座標 x, y（, z）のちょうど全部なら、
    /// 定義の極限 $\lim_{h\to0} (f(\mathbf a + h\hat{\mathbf u}) - f(\mathbf a))/h$ でも求めて記号の値 $S$（`body` に点を入れたもの）とくらべ、
    /// 出す値の式を返す（一致: 点を入れた `body`、食い違い: 極限の値、無い・判定できない: NaN）。確かめられない形なら None（W0 のまま）
    fn directional_at(&mut self, u: &Expr, inner: &Expr, body: &Expr, names: &[String], values: &[Expr], unit: bool) -> Result<Option<Expr>, String> {
        // ブール関数の差分は極限でない
        if crate::value_logic::is_boolean(body) {
            return Ok(None);
        }
        let (comps, f) = self.directional_parts(u, inner)?;
        let n = comps.len();
        let xyz = &DIRECTIONAL_XYZ[..n];
        let Some(order) = xyz.iter().map(|c| names.iter().position(|m| m == c)).collect::<Option<Vec<usize>>>() else { return Ok(None) };
        if names.len() != n {
            return Ok(None);
        }
        let Some(point) = self.real_values(values) else { return Ok(None) };
        let Some(dir) = self.real_values(&comps) else { return Ok(None) };
        let a: Vec<f64> = order.iter().map(|&k| point[k]).collect();
        let norm = crate::accurate::norm(&dir);
        if !(norm.is_finite() && norm > 0.0) {
            return Ok(None);
        }
        let u_hat: Vec<f64> = dir.iter().map(|c| c / norm).collect();
        let at = body.substitute(&|v: &str| names.iter().position(|m| m == v).map(|k| values[k].clone()));
        // 長さで割らない読みでも、確かめは長さ 1 の向きでして、終わりに長さを掛ける（D_v f = ‖v‖ D_û f）
        let scale = if unit { 1.0 } else { norm };
        let symbolic = self.numeric_value(&at).map_or(f64::NAN, |c| if c.im == 0.0 { c.re / scale } else { f64::NAN });
        let Ok((mut report, used)) = crate::directional::check(&f, xyz, &a, &u_hat, symbolic, self.params) else { return Ok(None) };
        // 説明の文に使う関数の名前（D_u g(1, 2) の g。式に掛けたときは f のまま）
        if let Expr::Var(name) = inner {
            report.name = name.clone();
        }
        record_used_params(&used);
        // 学習表示の標本（文書 2 の W2。画面がビット 1024 で頼んだときだけ。行の最初の点での方向微分だけ）
        if let Some(radius) = crate::directional::lesson_radius().filter(|_| n == 2 && DIRECTIONAL.with(|d| d.borrow().is_none())) {
            let mut symbolic = [f64::NAN; 2];
            for (s, x) in symbolic.iter_mut().zip(xyz) {
                let Ok(d) = crate::diff::diff(&f, x) else { continue };
                let d = d.substitute(&|v: &str| xyz.iter().position(|c| *c == v).map(|k| Expr::Num(a[k])));
                *s = self.numeric_value(&d).map_or(f64::NAN, |c| if c.im == 0.0 { c.re } else { f64::NAN });
            }
            report.lesson = crate::directional::lesson(&f, [a[0], a[1]], [u_hat[0], u_hat[1]], radius, &report, symbolic, self.params).ok().flatten();
        }
        let value = match report.shown {
            crate::directional::Shown::Symbolic | crate::directional::Shown::Unchecked => at,
            _ => {
                mark_numeric();
                Expr::Num(report.value() * scale)
            }
        };
        report.scale(scale);
        // 点での値が分かったので、もう一方の長さの読みの値も（2 つ以上の方向微分がある行は、割る長さだけ）
        let square = dir.iter().map(|c| c * c).sum::<f64>();
        let (general, valued) = (along(unit, Some(square), None), along(unit, Some(square), Some(report.value())));
        if noted(&|n| n == general) && DIRECTIONAL.with(|d| d.borrow().is_none()) {
            forget_note(&general);
            add_note(&valued);
        }
        DIRECTIONAL.with(|d| {
            d.borrow_mut().get_or_insert(report);
        });
        Ok(Some(value))
    }

    /// 点を媒介変数の式で書いた集合の上の積分（線積分・面積分・体積分）。被積分関数の座標 `coords`（ふつうは x, y, z）に点の成分を入れ、
    /// 弧長 $|\mathbf r'|$・面積要素 $|\mathbf r_u \times \mathbf r_v|$・体積要素 $|\det J|$（`vec` なら $\mathbf F \cdot \mathbf r'$・
    /// $\mathbf F \cdot (\mathbf r_u \times \mathbf r_v)$）を掛けて、媒介変数の領域の上の積分にする。
    /// 媒介変数 `params` を渡さなければ、条件に出てくる名前のうち点の式に出てくるもの（出てくる順。面の向き $\mathbf r_u \times \mathbf r_v$ もこの順）。
    /// 条件の等式（`y = x^2`・`x = y = z`）は、媒介変数のどれかについて解いて点の式に入れる（[`Self::eliminate`]）。
    /// `diffs` は積分の記号の d の後の文字（ds・dS・dV・dx …）。範囲の次元と合わなければ誤り（[`Self::measure_of`]）。
    /// `rev` は範囲の向きを逆にする印（`; {rev}`。文書 11 の BD6）: 向きのある積分（F · dr・F · dS・座標の dx・dx dy）は −1 倍、
    /// 向きの無い積分は値をそのままにして、説明に「向きに依らない積分です」
    #[allow(clippy::too_many_arguments)]
    fn parametric_integral(
        &mut self,
        point: &Expr,
        chains: &[Expr],
        vec_mode: bool,
        diffs: &[String],
        params: Option<Vec<String>>,
        coords: &[String],
        body: &Expr,
        rev: bool,
    ) -> Result<Expr, String> {
        use crate::diff::{add, diff, mul, neg, sub};
        let mut comps: Vec<Expr> = match self.scalar(point)? {
            Expr::Tuple(items) => items,
            e => vec![e],
        };
        let dim = comps.len();
        if dim > 3 {
            return Err("曲線・曲面の点は 3 成分までにしてください".into());
        }
        let mut params = match params {
            Some(p) => p,
            None => {
                // 条件に出てくる名前（パラメータ・定義の名前は除く）のうち、点の式に出てくるもの
                let mut in_cond: Vec<String> = Vec::new();
                for chain in chains {
                    match chain {
                        Expr::Op { args, .. } => args.iter().for_each(|e| e.collect_vars(&mut in_cond)),
                        Expr::Cond(f) => f.collect_vars(&mut in_cond),
                        e => e.collect_vars(&mut in_cond),
                    }
                }
                self.image_params(&comps, &in_cond)
            }
        };
        // 等式の条件を解いて、点の式に入れる。残りの条件は媒介変数の範囲
        let (eqs, mut chains) = split_equalities(chains);
        if !eqs.is_empty() {
            let written = (comps.clone(), params.clone(), chains.clone());
            let (solved, rest, unsolved) = self.eliminate(&params, &eqs)?;
            let back = |v: &str| solved.iter().find(|(w, _)| w == v).map(|(_, e)| e.clone());
            comps = comps.iter().map(|c| c.substitute(&back)).collect();
            chains = chains.iter().map(|c| subst_chain(c, &back)).collect();
            params = rest;
            // 1 次式に解けない等式（x² + y² = 1・x² + y² + z² = 1）が残れば、点を数値で探す
            if !unsolved.is_empty() {
                return self.implicit_integral(&comps, &chains, &unsolved, &params, vec_mode, diffs, coords, body, rev);
            }
            // z = x² + y² の上の 1/z: 解いた式の 2 重積分は、中の特異点を見落とすので、曲面の上で発散を見る
            let plain = written.1.len() == 3 && written.0.iter().zip(&written.1).all(|(c, v)| matches!(c, Expr::Var(w) if w == v)) && written.1 == coords;
            if let (true, [eq]) = (plain && dim == 3, eqs.as_slice()) {
                if let Ok(measure) = self.measure_of(2, 3, diffs, vec_mode, &[], coords) {
                    if let Some(e) = self.surface_diverges(eq, &written.2, &written.1, vec_mode, &measure, body) {
                        return Err(e);
                    }
                }
            }
        }
        let k = params.len();
        if k == 0 {
            return Err(if eqs.is_empty() {
                "曲線・曲面の媒介変数の範囲を、0 ≤ t ≤ 2π のように書いてください".into()
            } else {
                "等式で範囲が 1 点になります（積分は 0）。曲線なら、等式を 1 つ減らしてください".into()
            });
        }
        let measure = self.measure_of(k, dim, diffs, vec_mode, &params, coords)?;
        let jac: Vec<Vec<Expr>> = params.iter().map(|p| comps.iter().map(|c| diff(c, p)).collect::<Result<_, _>>()).collect::<Result<_, _>>()?;
        // 被積分関数（関数の名前なら座標に当てはめる）の座標に点の成分を入れる
        let coord_vars: Vec<Expr> = coords.iter().map(|c| Expr::Var(c.clone())).collect();
        let g = match self.val(body)? {
            Val::S(s) => s,
            Val::Fn { arity, body } if arity <= coords.len() => apply_body(&body, &coord_vars[..arity]),
            Val::Fn { .. } => return Err(fn_as_value_error(body)),
        };
        // 重なりの注記（MP0）で、像の画素の中心で値を求める（点の成分を入れる前の、座標の式）
        let g_coords = g.clone();
        let g = g.substitute(&|v: &str| coords[..dim.min(coords.len())].iter().position(|c| c == v).map(|i| comps[i].clone()));
        let dot = |u: &[Expr], v: &[Expr]| u.iter().zip(v).fold(Expr::Num(0.0), |s, (a, b)| add(s, mul(a.clone(), b.clone())));
        if vec_mode {
            let Expr::Tuple(f) = &g else { return Err("F · dr・F · dS の F はベクトル場 (P, Q, R) にしてください".into()) };
            if f.len() != dim {
                return Err(format!("ベクトル場の成分の数（{}）を、点の成分の数（{dim}）にそろえてください", f.len()));
            }
        } else if matches!(g, Expr::Tuple(_)) {
            return Err("ベクトル場を積分するなら F · dr・F · dS の形で書いてください".into());
        }
        let normal = || match cross(&jac[0], &jac[1]) {
            Ok(Expr::Tuple(n)) => Ok(n),
            Ok(_) => Err("内部エラー: 法線".to_string()),
            Err(e) => Err(e),
        };
        let integrand = match measure {
            Measure::Natural if vec_mode => {
                let Expr::Tuple(f) = &g else { return Err("F · dr・F · dS の F はベクトル場 (P, Q, R) にしてください".into()) };
                match k {
                    1 => dot(f, &jac[0]),
                    2 if dim == 3 => dot(f, &normal()?),
                    _ => return Err("F · dr は曲線（媒介変数 1 つ）、F · dS は 3 次元の曲面（媒介変数 2 つ）で使えます".into()),
                }
            }
            Measure::Natural => {
                let m = match (k, dim) {
                    (1, _) => norm(&jac[0]),
                    (2, 3) => norm(&normal()?),
                    (2, 2) => Expr::Call(crate::functions::Func::Abs, vec![sub(mul(jac[0][0].clone(), jac[1][1].clone()), mul(jac[0][1].clone(), jac[1][0].clone()))]),
                    (3, 3) => Expr::Call(crate::functions::Func::Abs, vec![det3(&jac)]),
                    _ => return Err(format!("媒介変数 {k} つで {dim} 成分の点の積分はできません（曲線は 1 つ、曲面は 2 つ、立体は 3 つ）")),
                };
                mul(g, m)
            }
            Measure::Plain => g,
            Measure::Coord(i) => mul(g, jac[0][i].clone()),
            Measure::Form(i, sign) => {
                let n = normal()?;
                let c = n[i].clone();
                mul(g, if sign { c } else { neg(c) })
            }
        };
        let natural_area = matches!(measure, Measure::Natural) && !vec_mode && k == 2 && dim == 2;
        let mut args = vec![Expr::Tuple(params.iter().map(|p| Expr::Var(p.clone())).collect())];
        args.extend(chains.iter().cloned());
        args.push(integrand);
        let value = self.region_integral(&args)?;
        // 平面の点を媒介変数 2 つで書いた ∬ f dA（#129。文書 13 の MP0・D8）: 値はパラメータの積分のまま（重なりを数える）。
        // パラメータが像を 2 重以上に覆っていれば、注記に最大の重なりと、重なりを数えない値（画素で数える近似）を出す
        if natural_area {
            if let Some(note) = self.overlap_note(&params, &chains, &comps, &g_coords, &coords[..2]) {
                add_note(&note);
            }
        }
        Ok(match orientation(rev, vec_mode, measure) {
            Some(true) => neg(value),
            _ => value,
        })
    }

    /// 媒介変数 2 つの平面の点の重なりの注記（文書 13 の MP0 の 5・D8）。媒介変数の範囲の箱（条件のうち、媒介変数と数・パラメータの式の
    /// 不等式から決める）を 256 × 256 の格子の三角形に分け（重心が条件の外の三角形は捨てる）、写して、像の外接の箱の 1024 × 1024 画素で数える
    /// （[`crate::multiplicity::count_triangles`]）。2 重以上の面積が像の面積の 0.5 % を超えたら、
    /// 「パラメータが像を最大 n 重に覆っています · 重なりを数えない値 ≈ …」（Σ_{N ≥ 1} f(画素の中心) h²。3 桁）。
    /// 範囲の箱が決まらない（端が別の媒介変数の式だけ）・式が計算できないときは何もしない（None）
    fn overlap_note(&mut self, params: &[String], chains: &[Expr], comps: &[Expr], g: &Expr, coords: &[String]) -> Option<String> {
        use crate::eval::Program;
        use num_complex::Complex64 as C;
        const GRID: usize = 256;
        const PIX: usize = 1024;
        let [p0, p1] = params else { return None };
        let pairs = self.condition_pairs(params, chains).ok()?;
        // 媒介変数ごとの範囲（数とパラメータの式の端の、いちばん狭いもの）
        let mut bounds = [(f64::NEG_INFINITY, f64::INFINITY); 2];
        for (l, _, r) in &pairs {
            for (i, p) in [p0, p1].into_iter().enumerate() {
                match (l, r) {
                    (Expr::Var(v), r) if v == p => {
                        if let Some(c) = self.constant_value(r).filter(|c| c.im == 0.0) {
                            bounds[i].1 = bounds[i].1.min(c.re);
                        }
                    }
                    (l, Expr::Var(v)) if v == p => {
                        if let Some(c) = self.constant_value(l).filter(|c| c.im == 0.0) {
                            bounds[i].0 = bounds[i].0.max(c.re);
                        }
                    }
                    _ => {}
                }
            }
        }
        if bounds.iter().any(|(lo, hi)| !(lo.is_finite() && hi.is_finite() && lo < hi)) {
            return None;
        }
        let names: Vec<&str> = params.iter().map(String::as_str).collect();
        let compile = |e: &Expr, vars: &[&str]| Program::compile_with(e, vars, self.params).ok();
        let maps = [compile(&comps[0], &names)?, compile(&comps[1], &names)?];
        // 範囲の箱の端そのものの条件は、格子の点がいつも満たすので調べない
        let is_bound = |l: &Expr, r: &Expr| match (l, r) {
            (Expr::Var(v), e) | (e, Expr::Var(v)) => params.contains(v) && !params.iter().any(|p| e.uses_var(p)),
            _ => false,
        };
        let conds: Vec<Program> =
            pairs.iter().filter(|(l, _, r)| !is_bound(l, r)).map(|(l, _, r)| compile(&crate::diff::sub(r.clone(), l.clone()), &names)).collect::<Option<_>>()?;
        let cnames: Vec<&str> = coords.iter().map(String::as_str).collect();
        let f = compile(g, &cnames)?;
        let eval = |p: &Program, inputs: &[&[f64]]| -> Vec<f64> {
            let mut out = vec![C::new(0.0, 0.0); inputs[0].len()];
            p.eval_batch(inputs, &mut out);
            out.iter().map(|v| crate::eval::as_real(*v)).collect()
        };
        // 格子の頂点（元の点）と写した先
        let n = GRID + 1;
        let (mut us, mut vs) = (Vec::with_capacity(n * n), Vec::with_capacity(n * n));
        for j in 0..n {
            for i in 0..n {
                us.push(bounds[0].0 + (bounds[0].1 - bounds[0].0) * i as f64 / GRID as f64);
                vs.push(bounds[1].0 + (bounds[1].1 - bounds[1].0) * j as f64 / GRID as f64);
            }
        }
        let (xs, ys) = (eval(&maps[0], &[&us, &vs]), eval(&maps[1], &[&us, &vs]));
        // 三角形（升ごとに 2 つ）と、その重心が条件を満たすか
        let mut tris: Vec<u32> = Vec::with_capacity(GRID * GRID * 6);
        for j in 0..GRID {
            for i in 0..GRID {
                let k = (j * n + i) as u32;
                let (a, b, c, d) = (k, k + 1, k + n as u32 + 1, k + n as u32);
                tris.extend([a, b, c, a, c, d]);
            }
        }
        let centroid = |t: &[u32], s: &[f64]| (s[t[0] as usize] + s[t[1] as usize] + s[t[2] as usize]) / 3.0;
        let (cu, cv): (Vec<f64>, Vec<f64>) = tris.chunks_exact(3).map(|t| (centroid(t, &us), centroid(t, &vs))).unzip();
        let mut keep = vec![true; cu.len()];
        for c in &conds {
            for (k, g) in keep.iter_mut().zip(eval(c, &[&cu, &cv])) {
                *k &= g >= 0.0;
            }
        }
        let tris: Vec<u32> = tris.chunks_exact(3).zip(&keep).filter(|(_, k)| **k).flat_map(|(t, _)| t.iter().copied()).collect();
        // 像の外接の箱
        let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
        for &k in &tris {
            let p = [xs[k as usize], ys[k as usize]];
            if p.iter().all(|v| v.is_finite()) {
                for a in 0..2 {
                    lo[a] = lo[a].min(p[a]);
                    hi[a] = hi[a].max(p[a]);
                }
            }
        }
        if !(lo[0] < hi[0] && lo[1] < hi[1]) {
            return None;
        }
        let points: Vec<f64> = xs.iter().zip(&ys).flat_map(|(x, y)| [*x, *y]).collect();
        let src: Vec<f64> = us.iter().zip(&vs).flat_map(|(u, v)| [*u, *v]).collect();
        let rect = [lo[0], hi[0], lo[1], hi[1]];
        let (count, _) = crate::multiplicity::count_grid(&points, &src, &tris, rect, PIX, PIX);
        let image = count.iter().filter(|&&c| c >= 1).count();
        let single = count.iter().filter(|&&c| c == 1).count();
        if !crate::multiplicity::overlapping(image as f64, single as f64) {
            return None;
        }
        let max = count.iter().copied().max().unwrap_or(0);
        // 重なりを数えない値: 像の画素（N ≥ 1）の中心での f の和 × 画素の面積
        let (mut px, mut py) = (Vec::with_capacity(image), Vec::with_capacity(image));
        for (k, &c) in count.iter().enumerate() {
            if c >= 1 {
                let (x, y) = crate::raster::pixel_center(rect, PIX, PIX, k % PIX, k / PIX);
                px.push(x);
                py.push(y);
            }
        }
        let cell = (rect[1] - rect[0]) / PIX as f64 * (rect[3] - rect[2]) / PIX as f64;
        let sum: f64 = eval(&f, &[&px, &py]).iter().filter(|v| v.is_finite()).sum();
        let value = sum * cell;
        Some(format!("パラメータが像を最大 {max} 重に覆っています · 重なりを数えない値 ≈ {}", crate::sig3(value)))
    }

    /// 媒介変数の点の式 `comps` の媒介変数: 条件に出てくる名前 `in_cond`（パラメータ・定義の名前は除く）のうち、点の式に出てくるもの
    /// （出てくる順）。面積分の面の向き r_u × r_v はこの順で、曲面の縁の上の積分（文書 11 の BD6）も同じ順で決める
    fn image_params(&self, comps: &[Expr], in_cond: &[String]) -> Vec<String> {
        let mut ps: Vec<String> = Vec::new();
        for c in comps {
            let mut vs = Vec::new();
            c.collect_vars(&mut vs);
            for v in vs {
                if in_cond.contains(&v) && !self.params.contains_key(&v) && !self.defs.map.contains_key(&v) && !ps.contains(&v) {
                    ps.push(v);
                }
            }
        }
        ps
    }

    /// 集合の境界の上の積分 `@intset((x, y), (x, y) ∈ ∂D; 印)(中身)`・`@intset((x, y, z), (x, y, z) ∈ ∂V; {vec})(F)`（文書 11 の BD5）と、
    /// 曲面の縁の上の積分 `@intset((x, y, z), (x, y, z) ∈ ∂S; {vec})(F)`（S は等式のある集合か、媒介変数で書いた曲面。BD6）。
    /// 条件が「点 ∈ ∂（集合）」の 1 つだけのときに使う（当てはまらなければ None）。境界は集合から自動で見つけ
    /// （[`crate::boundary::boundary_parts`]）、向きは文書 11 の 2.8 の決まり（平面の領域は D を左に見る向き、立体は外向きの法線、
    /// 曲面の縁は面の法線から右ねじ）。等式の書き方・解いた座標の向きには依らない（曲面の法線は、面積分と同じ決め方）。
    /// 印 `{vec}`・`{d_s}`・`{d_x}`・`{d_S}` は、ほかの範囲の積分と同じ決まり。`rev` は範囲の向きを逆にする印（BD6）。
    /// 自己検査: 同じ点と重みで、面積 ∮ x dy（立体は体積 ⅓∯ (x, y, z) · dS、曲面の縁は ½∮ r × dr = ∬_S n dS）と、
    /// ∮ dr = 0（∯ dS = 0）を比べ、合わなければ値に注意を付ける（黙って間違った値を出さない）
    #[allow(clippy::too_many_arguments)]
    fn boundary_integral(&mut self, vars_e: &Expr, chains: &[Expr], vec_mode: bool, diffs: &[String], body: &Expr, rev: bool) -> Result<Option<Expr>, String> {
        use crate::boundary::integral::normal_of;
        use crate::eval::Program;
        use crate::logic::{Topo, TopoOp};
        use crate::parser::Formula;
        let [Expr::Cond(f)] = chains else { return Ok(None) };
        let lookup = |n: &str| set_def(n);
        if !crate::logic::mentions_topology(f, &lookup) {
            return Ok(None);
        }
        let names: Vec<String> = match vars_e {
            Expr::Var(v) => vec![v.clone()],
            Expr::Tuple(items) => {
                let vs: Option<Vec<String>> = items.iter().map(|i| if let Expr::Var(v) = i { Some(v.clone()) } else { None }).collect();
                match vs {
                    Some(vs) => vs,
                    None => return Ok(None),
                }
            }
            _ => return Ok(None),
        };
        // ∮_{∂S} の S を空間の曲面と別の行で決めたとき、画面は平面の点 (x, y) で送る（S の中身を見ないため）。点を空間に（文書 33 の TI12。
        // S の上の積分は [`named_region`] が同じようにする）
        if let Formula::In(p, set) = &**f {
            if p == vars_e && names == ["x", "y"] && crate::logic::arity(set, &lookup) == Ok(3) {
                let at = Expr::Tuple(["x", "y", "z"].iter().map(|c| Expr::Var((*c).into())).collect());
                let on = [Expr::Cond(Box::new(Formula::In(at.clone(), set.clone())))];
                return self.boundary_integral(&at, &on, vec_mode, diffs, body, rev);
            }
        }
        // 媒介変数で書いた集合 ⦃r(u, v) ∣ 条件⦄ の境界（曲面なら縁）は、媒介変数の領域の境界を写したもの（BD6）
        if let Some((point, cond)) = boundary_of_image(f, &lookup) {
            return self.image_boundary_integral(&names, &point, &cond, vec_mode, diffs, body, rev).map(Some);
        }
        let dims = names.len();
        if dims == 1 {
            return Err("数直線の集合の境界は点なので、その上の積分はできません（平面の集合 {(x, y) | …} の境界で使ってください）".into());
        }
        let tree = crate::logic::topology(f, &names, &lookup)?;
        let Topo::Op(TopoOp::Boundary, inner) = tree else { return Ok(None) };
        if dims > 3 {
            return Err("境界の上の積分は、平面の集合 {(x, y) | …} か空間の集合 {(x, y, z) | …} で使ってください".into());
        }
        // 葉ごとに選言標準形にして、原子の式を展開する
        let tree = inner.try_map(&mut |leaf: &crate::parser::Formula| {
            let clauses = crate::logic::clauses(leaf, &names, &lookup)?;
            clauses
                .into_iter()
                .map(|c| {
                    c.into_iter()
                        .map(|l| Ok(crate::logic::Lit { l: self.scalar(&l.l)?, op: l.op, r: self.scalar(&l.r)? }))
                        .collect::<Result<Vec<_>, String>>()
                })
                .collect::<Result<Vec<_>, String>>()
        })?;
        let vars: Vec<&str> = names.iter().map(String::as_str).collect();
        let params = self.params;
        let used: RefCell<Vec<String>> = RefCell::new(Vec::new());
        let compile = |e: &Expr| -> Result<Program, String> {
            let p = Program::compile_with(e, &vars, params).map_err(|e| crate::eval::param_error(e, || format!("境界の上の積分の集合は、変数 {} とパラメータだけの式で書いてください", names.join(", "))))?;
            used.borrow_mut().extend(p.used_params().iter().cloned());
            Ok(p)
        };
        let mut scene = crate::boundary::SetScene::from_topo(&tree, dims, &compile)?;
        record_used_params(&used.borrow());
        if !scene.relative.is_empty() {
            // 等式のある集合: 曲面の縁（BD6）。曲線の端・点は誤り
            if dims == 3 && scene.relative.len() == 1 {
                return self.surface_boundary_integral(scene, &tree, &names, vec_mode, diffs, body, rev).map(Some);
            }
            return Err("曲線の端は点なので、その上の線積分はできません（∂ は、面積のある集合 {(x, y) | 不等式}・曲面 {(x, y, z) | 等式, 不等式} に使ってください）".into());
        }
        let parts = crate::boundary::boundary_parts(&mut scene, &names, self.params)?;
        record_used_params(&parts.used);
        // 向きの矢印（BD7）: 値と同じ点・同じ符号の接線（平面）・法線（立体）
        if orienting() {
            for (j, piece) in parts.pieces.iter().enumerate() {
                for (nd, &s) in piece.nodes.iter().zip(&piece.signs) {
                    if s != 0.0 {
                        let dir = if dims == 2 { nd.frame[0] } else { normal_of(dims, &nd.frame) };
                        push_oriented(nd.u, [s * dir[0], s * dir[1], s * dir[2]], dims == 3, j, nd.w, rev, dims == 3 && rev);
                    }
                }
            }
            return Ok(Some(Expr::Num(0.0)));
        }
        let k = dims - 1;
        let measure = self.measure_of(k, dims, diffs, vec_mode, &[], &names)?;
        let oriented = vec_mode || matches!(measure, Measure::Coord(_) | Measure::Form(..));
        let fields = self.boundary_fields(body, &names, vec_mode)?;
        if parts.no_interior {
            add_note(if dims == 2 {
                "集合に内部（面積のある所）が見つかりません。内部の無い線・点の上は、行きと帰りで打ち消すので入れていません（値は 0）"
            } else {
                "集合に内部（体積のある所）が見つかりません。内部の無い面・線の上は、表と裏で打ち消すので入れていません（値は 0）"
            });
            orientation(rev, vec_mode, measure);
            return Ok(Some(Expr::Num(0.0)));
        }
        // 点ごとに、場の成分ごとの係数（向きの符号 × 重み × 接線・法線の成分）
        let mut pts: Vec<[f64; 3]> = Vec::new();
        let mut coefs: Vec<Vec<f64>> = vec![Vec::new(); fields.len()];
        for piece in &parts.pieces {
            for (nd, &s) in piece.nodes.iter().zip(&piece.signs) {
                if s == 0.0 {
                    continue;
                }
                let t = nd.frame[0];
                let n = normal_of(dims, &nd.frame);
                let dir = if dims == 2 { t } else { n };
                pts.push(nd.u);
                if vec_mode {
                    for (c, cv) in coefs.iter_mut().enumerate() {
                        cv.push(s * nd.w * dir[c]);
                    }
                    continue;
                }
                coefs[0].push(match measure {
                    Measure::Natural | Measure::Plain => nd.w,
                    Measure::Coord(j) => s * nd.w * t[j],
                    Measure::Form(j, pos) => s * nd.w * if pos { n[j] } else { -n[j] },
                });
            }
        }
        // 自己検査: 面積・体積を集合の領域の求積（塗る所の式）と、∮ dr = 0（∯ dS = 0）を比べる
        let off = crate::boundary::integral::self_check(&parts);
        // 説明
        let mixed = parts.pieces.iter().any(|p| p.mixed);
        if !mixed && !parts.pieces.is_empty() {
            let comps = parts.components();
            let outer = comps.iter().filter(|v| **v > 0.0).count();
            let inner = comps.len() - outer;
            let total = comps.len();
            let text = match (dims, oriented, inner) {
                (2, false, _) => format!("境界は {total} 本の曲線"),
                (2, true, 0) => format!("境界は {total} 本の曲線: 反時計回り（領域を左に見る向き）"),
                (2, true, _) => format!("境界は {total} 本の曲線: 外 {outer} 本は反時計回り、内 {inner} 本は時計回り（領域を左に見る向き）"),
                (_, false, _) => format!("境界は {total} 枚の曲面"),
                (_, true, 0) => format!("境界は {total} 枚の曲面: 法線は外向き"),
                (_, true, _) => format!("境界は {total} 枚の曲面: 外 {outer} 枚は外向き、内 {inner} 枚は内向き（どちらも立体の外へ向く法線）"),
            };
            add_note(&text);
        }
        if parts.thin || parts.crack {
            add_note(if dims == 2 {
                "内部の無い線・抜いた線は、行きと帰りで打ち消すので入れていません"
            } else {
                "内部の無い面・抜いた面は、表と裏で打ち消すので入れていません"
            });
        }
        if mixed {
            add_note("境界の一部は近似");
        }
        if let Some(d) = off {
            add_note(&format!("精度に注意: 境界の検査が合いません。差 {}", crate::sci2(d)));
        }
        // 範囲の向きを逆にする印（BD6）
        if orientation(rev, vec_mode, measure) == Some(true) {
            coefs.iter_mut().flatten().for_each(|c| *c = -*c);
        }
        // 部分ごとの値（BD7）: 境界が 2 つ以上の連結成分で、向きのある積分の中身が数になるとき（外の円 +8π、内の円 −2π）
        if oriented && !mixed && !parts.pieces.is_empty() {
            if let Some(values) = self.boundary_contributions(&pts, &fields, &coefs, &names) {
                let comps = parts.component_values(&values);
                if comps.len() >= 2 {
                    let (what, out, inn) = if dims == 2 { ("曲線", "外", "内") } else { ("曲面", "外", "内") };
                    let list: Vec<String> = comps.iter().map(|(m, v)| format!("{} {}", if *m > 0.0 { out } else { inn }, signed_number(*v))).collect();
                    let total: f64 = comps.iter().map(|c| c.1).sum();
                    add_note(&format!("{what}ごとの値: {}（合計 {}）", list.join("、"), plain_number(total)));
                }
            }
        }
        self.boundary_sum(&pts, &fields, &coefs, &names).map(Some)
    }

    /// 境界の点ごとの、積分への寄与 Σ_c 係数 · F_c(点)（[`Self::boundary_sum`] と同じ式。中身が座標とパラメータだけの式でなければ None）
    fn boundary_contributions(&self, pts: &[[f64; 3]], fields: &[Expr], coefs: &[Vec<f64>], names: &[String]) -> Option<Vec<f64>> {
        use crate::eval::Program;
        let dims = names.len();
        let vars: Vec<&str> = names.iter().map(String::as_str).collect();
        let cols: Vec<Vec<f64>> = (0..dims).map(|l| pts.iter().map(|q| q[l]).collect()).collect();
        let inputs: Vec<&[f64]> = cols.iter().map(|c| c.as_slice()).collect();
        let mut out = vec![0.0; pts.len()];
        for (f, cs) in fields.iter().zip(coefs) {
            let prog = Program::compile_with(f, &vars, self.params).ok()?;
            let mut vals = vec![num_complex::Complex64::new(0.0, 0.0); pts.len()];
            if !pts.is_empty() {
                prog.eval_batch(&inputs, &mut vals);
            }
            for (o, (v, c)) in out.iter_mut().zip(vals.iter().zip(cs)) {
                *o += crate::eval::as_real(*v) * c;
            }
        }
        Some(out)
    }

    /// 境界の上の積分の中身（関数の名前なら座標に当てはめる）を、場の成分の並びにする（`vec` ならベクトル場の成分、ほかは 1 つ）
    fn boundary_fields(&mut self, body: &Expr, names: &[String], vec_mode: bool) -> Result<Vec<Expr>, String> {
        let dims = names.len();
        let coord_vars: Vec<Expr> = names.iter().map(|c| Expr::Var(c.clone())).collect();
        let g = match self.val(body)? {
            Val::S(s) => s,
            Val::Fn { arity, body } if arity <= dims => apply_body(&body, &coord_vars[..arity]),
            Val::Fn { .. } => return Err(fn_as_value_error(body)),
        };
        Ok(match (&g, vec_mode) {
            (Expr::Tuple(f), true) if f.len() == dims => f.clone(),
            (Expr::Tuple(f), true) => return Err(format!("ベクトル場の成分の数（{}）を、点の成分の数（{dims}）にそろえてください", f.len())),
            (_, true) => return Err("F · dr・F · dS の F はベクトル場 (P, Q, R) にしてください".into()),
            (Expr::Tuple(_), false) => return Err("ベクトル場を積分するなら F · dr・F · dS の形で書いてください".into()),
            (_, false) => vec![g.clone()],
        })
    }

    /// 境界の点 `pts`（座標 `names`）と、場の成分ごとの係数 `coefs` から値を作る。被積分関数が座標とパラメータだけの式なら、
    /// 点で計算して足す（数になる）。そうでなければ Σ 係数 · f(点) の式
    fn boundary_sum(&self, pts: &[[f64; 3]], fields: &[Expr], coefs: &[Vec<f64>], names: &[String]) -> Result<Expr, String> {
        use crate::eval::Program;
        let dims = names.len();
        let vars: Vec<&str> = names.iter().map(String::as_str).collect();
        let at = |prog: &Program| -> Vec<f64> {
            let cols: Vec<Vec<f64>> = (0..dims).map(|l| pts.iter().map(|q| q[l]).collect()).collect();
            let inputs: Vec<&[f64]> = cols.iter().map(|c| c.as_slice()).collect();
            let mut out = vec![num_complex::Complex64::new(0.0, 0.0); pts.len()];
            if !pts.is_empty() {
                prog.eval_batch(&inputs, &mut out);
            }
            out.iter().map(|v| crate::eval::as_real(*v)).collect()
        };
        let progs: Option<Vec<Program>> = fields.iter().map(|f| Program::compile_with(f, &vars, self.params).ok()).collect();
        if let Some(progs) = progs {
            let (mut total, mut size) = (0.0, 0.0);
            for (prog, cs) in progs.iter().zip(coefs) {
                record_used_params(prog.used_params());
                for (f, c) in at(prog).iter().zip(cs) {
                    total += f * c;
                    size += (f * c).abs();
                }
            }
            // 打ち消し合って丸めだけが残った値は 0（∮ z̄ dz の実部 −5·10⁻¹⁸ など）
            return Ok(Expr::Num(if total.abs() <= 1e-13 * size { 0.0 } else { total }));
        }
        let mut terms = Vec::new();
        let mut count = 0;
        for (f, cs) in fields.iter().zip(coefs) {
            for (u, c) in pts.iter().zip(cs) {
                let put = f.substitute(&|v: &str| names.iter().position(|w| w == v).map(|l| Expr::Num(u[l])));
                let term = Expr::Bin(BinOp::Mul, Box::new(Expr::Num(*c)), Box::new(put));
                count += term.node_count();
                if count > MAX_NODES {
                    return Err("積分の式が大きくなりすぎます（境界の上の、ほかの変数を含む積分）".to_string());
                }
                terms.push(term);
            }
        }
        Ok(if terms.is_empty() { Expr::Num(0.0) } else { balanced(terms, BinOp::Add) })
    }

    /// 等式のある集合 S = {等式 F = 0, 条件}（空間の曲面）の縁 ∂S の上の積分（文書 11 の BD6）。`scene` は S の所属の式
    /// （相対位相の面が F の原子 1 つ）、`tree` はその葉の選言標準形（展開済み）。
    ///
    /// **曲面の向きは、面積分 ∬_S F · dS と同じ決め方**（`parametric_integral` と同じ媒介変数 [`Self::image_params`] と
    /// [`Self::eliminate`]）:
    /// - F が 1 次式に解ける（z = 0・z = x² + y²）なら、解いた座標を残りの座標 (p₀, p₁) の式にした媒介変数の曲面
    ///   r(p₀, p₁)（法線 r_{p₀} × r_{p₁}）。縁は (p₀, p₁) の平面の領域 D の境界を写したもの（[`Self::param_boundary`]。等式の書き方
    ///   z = 0・0 = z・−z = 0 で向きは変わらない。面積分と同じ）
    /// - 解けない（球面 x² + y² + z² = 1）なら法線は ∇F/|∇F|（F = 左辺 − 右辺。`implicit_integral` と同じ）。縁は等式 2 本の
    ///   空間の曲線で、点ごとに T = n × ν の向きにそろえる（[`crate::boundary::integral::surface_edge_parts`]）
    #[allow(clippy::too_many_arguments)]
    fn surface_boundary_integral(
        &mut self,
        mut scene: crate::boundary::SetScene,
        tree: &crate::logic::Topo<Vec<Vec<crate::logic::Lit>>>,
        names: &[String],
        vec_mode: bool,
        diffs: &[String],
        body: &Expr,
        rev: bool,
    ) -> Result<Expr, String> {
        use crate::logic::{Lit, Op, Topo};
        let rel = scene.relative[0];
        // 葉の条件（出てきた順）
        fn leaves<'t>(t: &'t Topo<Vec<Vec<Lit>>>, out: &mut Vec<&'t Lit>) {
            match t {
                Topo::Leaf(cs) => cs.iter().flatten().for_each(|l| out.push(l)),
                Topo::Not(a) | Topo::Op(_, a) => leaves(a, out),
                Topo::And(v) | Topo::Or(v) => v.iter().for_each(|a| leaves(a, out)),
            }
        }
        let mut lits: Vec<&Lit> = Vec::new();
        leaves(tree, &mut lits);
        let is_surface = |l: &Lit| l.op == Op::Eq && scene.lit_atom(rel, &l.l, &l.r).is_some();
        // 面の等式を、書いたとおりの (左辺, 右辺) で
        let Some(eq) = lits.iter().find(|l| is_surface(l)) else { return Err("内部エラー: 曲面の等式が見つかりません".into()) };
        let (l, r) = (eq.l.clone(), eq.r.clone());
        let mut in_cond: Vec<String> = Vec::new();
        for lit in &lits {
            lit.l.collect_vars(&mut in_cond);
            lit.r.collect_vars(&mut in_cond);
        }
        let coords: Vec<Expr> = names.iter().map(|v| Expr::Var(v.clone())).collect();
        let ps = self.image_params(&coords, &in_cond);
        let (solved, rest, unsolved) = self.eliminate(&ps, &[(l.clone(), r.clone())])?;
        if unsolved.is_empty() && solved.len() == 1 && rest.len() == 2 {
            // 1 次式に解ける等式: 媒介変数の曲面 r(p₀, p₁) と、その領域 D の境界
            let back = |v: &str| solved.iter().find(|(w, _)| w == v).map(|(_, e)| e.clone());
            let comps: Vec<Expr> = coords.iter().map(|c| c.substitute(&back)).collect();
            let dtree = tree.try_map(&mut |cs: &Vec<Vec<Lit>>| {
                Ok(cs
                    .iter()
                    .map(|c| c.iter().filter(|l| !is_surface(l)).map(|l| Lit { l: l.l.substitute(&back), op: l.op, r: l.r.substitute(&back) }).collect())
                    .collect::<Vec<Vec<Lit>>>())
            })?;
            return self.param_boundary(comps, rest, &dtree, names, vec_mode, diffs, body, rev);
        }
        if ps.len() != 3 || !unsolved.is_empty() && unsolved.len() != 1 {
            return Err("曲面の縁の上の積分は、等式 1 つと不等式で書いた曲面 {(x, y, z) | 等式, 不等式} で使ってください".into());
        }
        // 1 次式に解けない等式: 法線は ∇F/|∇F|（F = 左辺 − 右辺）
        let f = crate::diff::sub(l, r);
        let unit = |_: [f64; 3], g: [f64; 3]| -> [f64; 3] {
            let n = (g[0] * g[0] + g[1] * g[1] + g[2] * g[2]).sqrt();
            if n.is_finite() && n > 0.0 {
                [g[0] / n, g[1] / n, g[2] / n]
            } else {
                [0.0; 3]
            }
        };
        let parts = crate::boundary::integral::surface_edge_parts(&mut scene, &f, names, self.params, &unit, !orienting())?;
        record_used_params(&parts.used);
        // 向きの矢印（BD7）: 縁の接線（値と同じ符号）と、曲面の法線（面積分と同じ ∇F/|∇F|）
        if orienting() {
            for (j, piece) in parts.pieces.iter().enumerate() {
                for (nd, &s) in piece.nodes.iter().zip(&piece.signs) {
                    if s != 0.0 {
                        let t = nd.frame[0];
                        push_oriented(nd.u, [s * t[0], s * t[1], s * t[2]], false, j, nd.w, rev, false);
                    }
                }
            }
            if !parts.no_interior {
                let group = parts.pieces.len();
                for (p, n, w) in crate::boundary::integral::surface_samples(&scene, &f, names, self.params, &unit, parts.lo, parts.hi) {
                    push_oriented(p, n, true, group, w, rev, false);
                }
            }
            return Ok(Expr::Num(0.0));
        }
        let measure = self.measure_of(1, 3, diffs, vec_mode, &[], names)?;
        let fields = self.boundary_fields(body, names, vec_mode)?;
        let mut pts: Vec<[f64; 3]> = Vec::new();
        let mut coefs: Vec<Vec<f64>> = vec![Vec::new(); fields.len()];
        for piece in &parts.pieces {
            for (nd, &s) in piece.nodes.iter().zip(&piece.signs) {
                if s == 0.0 {
                    continue;
                }
                let t = nd.frame[0];
                pts.push(nd.u);
                if vec_mode {
                    for (c, cv) in coefs.iter_mut().enumerate() {
                        cv.push(s * nd.w * t[c]);
                    }
                    continue;
                }
                coefs[0].push(match measure {
                    Measure::Coord(j) => s * nd.w * t[j],
                    _ => nd.w,
                });
            }
        }
        if parts.no_interior {
            add_note("曲面が見つかりません（等式と条件を満たす点がありません）");
        } else if parts.pieces.is_empty() {
            add_note(NO_EDGE_NOTE);
        } else {
            let mixed = parts.pieces.iter().any(|p| p.mixed);
            if mixed {
                add_note("縁の一部は近似");
            } else {
                add_note(&edge_note(parts.components().len()));
            }
            if parts.thin || parts.crack {
                add_note("曲面から抜いた線・はみ出した線は、行きと帰りで打ち消すので入れていません");
            }
            if let Some(d) = crate::boundary::integral::self_check(&parts) {
                add_note(&format!("精度に注意: 縁の検査が合いません。差 {}", crate::sci2(d)));
            }
        }
        if orientation(rev, vec_mode, measure) == Some(true) {
            coefs.iter_mut().flatten().for_each(|c| *c = -*c);
        }
        self.boundary_sum(&pts, &fields, &coefs, names)
    }

    /// 媒介変数で書いた集合 ⦃`point` ∣ `cond`⦄ の境界の上の積分（文書 11 の BD6）。曲面なら縁、平面の領域・立体なら境界。
    /// 媒介変数は面積分と同じ決め方（[`Self::image_params`]: 条件に出てくる名前のうち、点の式に出てくるもの。出てくる順）
    #[allow(clippy::too_many_arguments)]
    fn image_boundary_integral(
        &mut self,
        names: &[String],
        point: &Expr,
        cond: &crate::parser::Formula,
        vec_mode: bool,
        diffs: &[String],
        body: &Expr,
        rev: bool,
    ) -> Result<Expr, String> {
        let comps: Vec<Expr> = match self.scalar(point)? {
            Expr::Tuple(items) => items,
            e => vec![e],
        };
        if comps.len() != names.len() {
            return Err(format!("点の成分の数（{}）を、集合の点の成分の数（{}）にそろえてください", names.len(), comps.len()));
        }
        let mut in_cond: Vec<String> = Vec::new();
        cond.collect_vars(&mut in_cond);
        let params = self.image_params(&comps, &in_cond);
        let lookup = |n: &str| set_def(n);
        let clauses = crate::logic::clauses(cond, &params, &lookup)?;
        let leaf = clauses
            .into_iter()
            .map(|c| c.into_iter().map(|l| Ok(crate::logic::Lit { l: self.scalar(&l.l)?, op: l.op, r: self.scalar(&l.r)? })).collect::<Result<Vec<_>, String>>())
            .collect::<Result<Vec<_>, String>>()?;
        self.param_boundary(comps, params, &crate::logic::Topo::Leaf(leaf), names, vec_mode, diffs, body, rev)
    }

    /// 媒介変数 `params` の領域 D（所属は `tree`。展開済みの選言標準形）を写像 `comps` で写した集合 r(D) の境界・縁の上の積分
    /// （文書 11 の BD6。[`crate::boundary::integral::param_edge`]）。曲面の縁は ∂D を写したもので、向きは法線 r_{p₀} × r_{p₁} から
    /// 右ねじ（面積分と同じ法線）。平面の領域・立体は、写像が向きを逆にすれば逆にたどる
    #[allow(clippy::too_many_arguments)]
    fn param_boundary(
        &mut self,
        comps: Vec<Expr>,
        params: Vec<String>,
        tree: &crate::logic::Topo<Vec<Vec<crate::logic::Lit>>>,
        names: &[String],
        vec_mode: bool,
        diffs: &[String],
        body: &Expr,
        rev: bool,
    ) -> Result<Expr, String> {
        use crate::eval::Program;
        let (k, dim) = (params.len(), comps.len());
        if k == 1 {
            return Err("曲線の端は点なので、その上の線積分はできません（∂ は、曲面・平面の領域・立体に使ってください）".into());
        }
        let vars: Vec<&str> = params.iter().map(String::as_str).collect();
        let consts = self.params;
        let used: RefCell<Vec<String>> = RefCell::new(Vec::new());
        let compile = |e: &Expr| -> Result<Program, String> {
            let p = Program::compile_with(e, &vars, consts).map_err(|e| crate::eval::param_error(e, || format!("媒介変数の範囲は、媒介変数 {} とパラメータだけの式で書いてください", params.join(", "))))?;
            used.borrow_mut().extend(p.used_params().iter().cloned());
            Ok(p)
        };
        let mut dscene = crate::boundary::SetScene::from_topo(tree, k, &compile)?;
        record_used_params(&used.borrow());
        if !dscene.relative.is_empty() {
            return Err("媒介変数の範囲に等式があると、境界の上の積分はできません（媒介変数の範囲は不等式で書いてください）".into());
        }
        let edge = crate::boundary::integral::param_edge(&mut dscene, &params, &comps, self.params)?;
        record_used_params(&edge.used);
        // 向きの矢印（BD7）: 本当の縁・境界の点（継ぎ目・つぶれた辺は描かない）の向きと、曲面なら法線 r_u × r_v
        if orienting() {
            let surface_edge = k == 2 && dim == 3;
            for nd in edge.nodes.iter().filter(|n| n.edge) {
                push_oriented(nd.r, nd.v, k == 3, nd.piece, nd.w, rev, k == 3 && rev);
            }
            if surface_edge && !edge.parts.no_interior {
                let group = edge.parts.pieces.len();
                for (p, n, w) in crate::boundary::integral::param_surface_samples(&dscene, &params, &comps, self.params, edge.parts.lo, edge.parts.hi) {
                    push_oriented(p, n, true, group, w, rev, false);
                }
            }
            return Ok(Expr::Num(0.0));
        }
        let measure = self.measure_of(k - 1, dim, diffs, vec_mode, &[], names)?;
        let fields = self.boundary_fields(body, names, vec_mode)?;
        if edge.parts.no_interior {
            add_note("媒介変数の範囲に内部（面積・体積のある所）が見つかりません（値は 0）");
            orientation(rev, vec_mode, measure);
            return Ok(Expr::Num(0.0));
        }
        let len = |v: [f64; 3]| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        let mut pts: Vec<[f64; 3]> = Vec::with_capacity(edge.nodes.len());
        let mut coefs: Vec<Vec<f64>> = vec![Vec::with_capacity(edge.nodes.len()); fields.len()];
        for nd in &edge.nodes {
            pts.push(nd.r);
            if vec_mode {
                for (c, cv) in coefs.iter_mut().enumerate() {
                    cv.push(nd.w * nd.v[c]);
                }
                continue;
            }
            coefs[0].push(match measure {
                Measure::Coord(j) => nd.w * nd.v[j],
                Measure::Form(j, pos) => nd.w * if pos { nd.v[j] } else { -nd.v[j] },
                // 向きに依らない積分（∮ f ds）は継ぎ目の行きと帰りが打ち消さないので、本当の縁の点だけ
                Measure::Natural | Measure::Plain => {
                    if nd.edge {
                        nd.w * len(nd.v)
                    } else {
                        0.0
                    }
                }
            });
        }
        // 説明
        let seams = edge.total_size - edge.edge_size > 1e-6 * edge.total_size.max(1e-300);
        if k == 2 && dim == 3 {
            if edge.edge_size <= 1e-6 * edge.total_size || edge.total_size == 0.0 {
                add_note(NO_EDGE_NOTE);
            } else {
                add_note(&edge_note(edge.components));
            }
        } else {
            let what = if k == 2 { "曲線（写した領域を左に見る向き）" } else { "曲面（写した立体の外向きの法線）" };
            add_note(&format!("境界は {} {}の{what}", edge.components, if k == 2 { "本" } else { "枚" }));
            if edge.flipped {
                add_note("写像が向きを逆にするので、媒介変数の範囲の境界を逆向きにたどります");
            }
        }
        if seams {
            add_note("継ぎ目（行きと帰り）と 1 点に縮んだ辺は、打ち消し合います");
        }
        if let Some(d) = crate::boundary::integral::self_check(&edge.parts) {
            add_note(&format!("精度に注意: 媒介変数の範囲の境界の検査が合いません。差 {}", crate::sci2(d)));
        }
        if orientation(rev, vec_mode, measure) == Some(true) {
            coefs.iter_mut().flatten().for_each(|c| *c = -*c);
        }
        self.boundary_sum(&pts, &fields, &coefs, names)
    }

    /// 閉じた曲面 `eq` = 0 の上の、多項式の流束・面積分の値（[`crate::exact::closed_surfaces`]）
    fn closed_surface(&mut self, eq: &Expr, fields: &[Expr], params: &[String], flux: bool) -> Option<f64> {
        use crate::exact::{closed_surfaces::{value, Body}, convert::Converter, term::Term};
        let defs = current_defs();
        let used = crate::eval::Program::compile_with(&fields.iter().cloned().reduce(|a, b| Expr::Bin(BinOp::Add, Box::new(a), Box::new(b)))?, &params.iter().map(String::as_str).collect::<Vec<_>>(), self.params).ok()?;
        let v = crate::exact::with_work_limit(2_000_000, || {
            let mut c = Converter::new(&defs, self.params);
            let bind: Vec<(String, Term)> = params.iter().map(|n| (n.clone(), Term::Sym(n.clone()))).collect();
            let f = c.term_with(bind.clone(), eq).ok()?;
            let v = fields.iter().map(|e| c.term_with(bind.clone(), e).ok()).collect::<Option<Vec<_>>>()?;
            value(&f, params, &if flux { Body::Flux(&v) } else { Body::Area(v.first()?) })
        })
        .0?;
        let (re, im) = crate::exact::ball::value(&v, 64).ok()?.to_f64();
        (im == 0.0 && re.is_finite()).then(|| {
            record_used_params(used.used_params());
            re
        })
    }

    /// 1 次式に解けない等式で書いた曲線・曲面（`{(x, y) | x² + y² = 1}`・`{(x, y, z) | x² + y² + z² = 1, z ≥ 0}`）の上の積分。
    /// 点と重みは `implicit.rs` が数値で求める（変数 `params` の空間の曲線・曲面の、弧長・面積の重みと、単位接線・枠）。
    /// 点の成分 `comps`（`params` の式。ふつうは変数そのもの）で写した先の弧長・面積・F · dr・F · dS にする。
    /// `eqs` は解けずに残った等式の左辺 − 右辺、`chains` は残りの条件（不等式）。
    /// 向きは、平面の曲線なら {F < 0} を左に見る向き（F = 左辺 − 右辺。円 x² + y² = 1 なら反時計回り）、
    /// 空間の曲線（等式 2 つ）なら ∇F₁ × ∇F₂、曲面なら ∇F の向き（{F < 0} の外向き。球面 x² + y² + z² = 1 なら外向き）
    #[allow(clippy::too_many_arguments)]
    fn implicit_integral(
        &mut self,
        comps: &[Expr],
        chains: &[Expr],
        eqs: &[Expr],
        params: &[String],
        vec_mode: bool,
        diffs: &[String],
        coords: &[String],
        body: &Expr,
        rev: bool,
    ) -> Result<Expr, String> {
        use crate::diff::{diff, sub};
        use crate::eval::{as_real, Program};
        let (p, q, dim) = (params.len(), eqs.len(), comps.len());
        if p > 3 {
            return Err("等式で書いた曲線・曲面の変数は 3 つまでにしてください".into());
        }
        if q >= p {
            return Err("等式の数が変数の数と同じなので、範囲が点になります（積分は 0）。曲線なら、等式を 1 つ減らしてください".into());
        }
        let k = p - q;
        let measure = self.measure_of(k, dim, diffs, vec_mode, &[], coords)?;
        if vec_mode && !(k == 1 || (k == 2 && dim == 3)) {
            return Err("F · dr は曲線、F · dS は 3 次元の曲面で使えます".into());
        }
        let names: Vec<&str> = params.iter().map(|s| s.as_str()).collect();
        let consts = self.params;
        let mut used: Vec<String> = Vec::new();
        let mut compile = |e: &Expr, what: &str| -> Result<Program, String> {
            let prog = Program::compile_with(e, &names, consts)
                .map_err(|e| crate::eval::param_error(e, || format!("等式で書いた曲線・曲面の{what}は、変数 {} とパラメータだけの式にしてください", params.join(", "))))?;
            used.extend(prog.used_params().iter().cloned());
            Ok(prog)
        };
        let mut eq_progs = Vec::new();
        let mut grads = Vec::new();
        for f in eqs {
            eq_progs.push(compile(f, "等式")?);
            let mut row = Vec::new();
            for v in params {
                row.push(compile(&diff(f, v)?, "等式")?);
            }
            grads.push(row);
        }
        let mut jac: Vec<Vec<Program>> = Vec::new();
        for c in comps {
            let mut row = Vec::new();
            for v in params {
                row.push(compile(&diff(c, v)?, "点")?);
            }
            jac.push(row);
        }
        let points = comps.iter().map(|c| compile(c, "点")).collect::<Result<Vec<_>, _>>()?;
        let pairs = self.condition_pairs(params, chains)?;
        let free = |e: &Expr| !params.iter().any(|v| e.uses_var(v));
        let mut known: Vec<(Option<f64>, Option<f64>)> = vec![(None, None); 3];
        let mut ineqs = Vec::new();
        for (l, _, r) in &pairs {
            ineqs.push(compile(&sub(r.clone(), l.clone()), "条件")?);
            for (i, v) in params.iter().enumerate() {
                let is_v = |e: &Expr| matches!(e, Expr::Var(name) if name == v);
                if is_v(r) && free(l) {
                    if let Some(a) = self.numeric(l) {
                        known[i].0 = Some(known[i].0.map_or(a, |b: f64| b.max(a)));
                    }
                } else if is_v(l) && free(r) {
                    if let Some(a) = self.numeric(r) {
                        known[i].1 = Some(known[i].1.map_or(a, |b: f64| b.min(a)));
                    }
                }
            }
        }
        record_used_params(&used);
        let manifold = crate::implicit::Manifold { p, eqs: eq_progs, grads, ineqs, known };
        // 被積分関数（関数の名前なら座標に当てはめる）の座標に点の成分を入れる
        let coord_vars: Vec<Expr> = coords.iter().map(|c| Expr::Var(c.clone())).collect();
        let g = match self.val(body)? {
            Val::S(s) => s,
            Val::Fn { arity, body } if arity <= coords.len() => apply_body(&body, &coord_vars[..arity]),
            Val::Fn { .. } => return Err(fn_as_value_error(body)),
        };
        let g = g.substitute(&|v: &str| coords[..dim.min(coords.len())].iter().position(|c| c == v).map(|i| comps[i].clone()));
        let fields: Vec<Expr> = match (&g, vec_mode) {
            (Expr::Tuple(f), true) if f.len() == dim => f.clone(),
            (Expr::Tuple(f), true) => return Err(format!("ベクトル場の成分の数（{}）を、点の成分の数（{dim}）にそろえてください", f.len())),
            (_, true) => return Err("F · dr・F · dS の F はベクトル場 (P, Q, R) にしてください".into()),
            (Expr::Tuple(_), false) => return Err("ベクトル場を積分するなら F · dr・F · dS の形で書いてください".into()),
            (_, false) => vec![g.clone()],
        };
        // 球面・楕円面などの上の多項式は、公式ですぐに（`exact/closed_surfaces.rs`）
        let plain = comps.iter().zip(params).all(|(c, v)| matches!(c, Expr::Var(w) if w == v));
        if let ((3, 1, 3), true, true) = ((p, q, dim), plain && pairs.is_empty(), vec_mode || matches!(measure, Measure::Natural | Measure::Plain)) {
            if let Some(v) = self.closed_surface(&eqs[0], &fields, params, vec_mode) {
                return Ok(Expr::Num(if orientation(rev, vec_mode, measure) == Some(true) { -v } else { v }));
            }
        }
        // 被積分関数が変数とパラメータだけの式なら、その細かさにも合わせて点を置く
        let probes: Option<Vec<Program>> = fields.iter().map(|f| Program::compile_with(f, &names, self.params).ok()).collect();
        let traced_paths = if k == 1 && probes.is_some() { crate::implicit::traced(&manifold) } else { None };
        // 曲線の上の、値が数になる積分: 発散する点（1/(1 − x) の (1, 0)）を確かめながら、1 次元の積分で
        let weight = match measure {
            _ if vec_mode => Some(traced::Weight::Dot),
            Measure::Natural | Measure::Plain => Some(traced::Weight::Arc),
            Measure::Coord(j) => Some(traced::Weight::Coord(j)),
            Measure::Form(..) => None,
        };
        let line = match (&probes, weight) {
            (Some(fields), Some(weight)) if k == 1 => Some(traced::Line { fields, jac: &jac, comps: &points, weight }),
            _ => None,
        };
        let nodes = match &probes {
            Some(_) if line.is_some() && traced_paths.is_some() => Vec::new(),
            Some(progs) if k == 1 => {
                let probe = |pts: &[[f64; 3]]| -> Vec<Vec<f64>> {
                    let cols: Vec<Vec<f64>> = (0..p).map(|l| pts.iter().map(|q| q[l]).collect()).collect();
                    let inputs: Vec<&[f64]> = cols.iter().map(|c| c.as_slice()).collect();
                    let run = |prog: &Program| {
                        let mut out = vec![num_complex::Complex64::new(0.0, 0.0); pts.len()];
                        prog.eval_batch(&inputs, &mut out);
                        out.iter().map(|v| as_real(*v)).collect()
                    };
                    progs.iter().map(run).collect()
                };
                crate::implicit::curve_nodes(&manifold, &probe)?
            }
            _ => crate::implicit::nodes(&manifold)?,
        };
        let mut found = None;
        if let Some(line) = &line {
            line.fields.iter().for_each(|f| record_used_params(f.used_params()));
            match &traced_paths {
                Some(paths) => found = Some(traced::total(paths, line)?),
                None => traced::check(&manifold, &nodes, line)?,
            }
        }
        let pts: Vec<[f64; 3]> = nodes.iter().map(|n| n.u).collect();
        // 曲面の上で被積分関数が限りなく大きくなる積分（表面の点が (x, y, z) そのもののとき）
        if let (Some(progs), (3, 1, 3)) = (&probes, (p, q, dim)) {
            let whole = comps.iter().zip(params).all(|(c, v)| matches!(c, Expr::Var(w) if w == v));
            let weight = match measure {
                _ if vec_mode => surface_poles::Weight::Flux,
                Measure::Form(j, sign) => surface_poles::Weight::Part(j, if sign { 1.0 } else { -1.0 }),
                _ => surface_poles::Weight::Area,
            };
            if whole {
                if let Some(v) = self.surface_poles(&manifold, &fields, progs, params, weight, &pts)? {
                    progs.iter().for_each(|p| record_used_params(p.used_params()));
                    return Ok(Expr::Num(if orientation(rev, vec_mode, measure) == Some(true) { -v } else { v }));
                }
            }
        }
        let at = |prog: &Program| -> Vec<f64> {
            let cols: Vec<Vec<f64>> = (0..p).map(|l| pts.iter().map(|q| q[l]).collect()).collect();
            let inputs: Vec<&[f64]> = cols.iter().map(|c| c.as_slice()).collect();
            let mut out = vec![num_complex::Complex64::new(0.0, 0.0); pts.len()];
            prog.eval_batch(&inputs, &mut out);
            out.iter().map(|v| as_real(*v)).collect()
        };
        // 点ごとに、写した先の接ベクトル（曲線）・法線 r_u × r_v にあたるもの（曲面）から、場の成分ごとに掛ける係数を作る
        let dr: Vec<Vec<Vec<f64>>> = jac.iter().map(|row| row.iter().map(&at).collect()).collect();
        let mut coefs: Vec<Vec<f64>> = vec![Vec::with_capacity(nodes.len()); fields.len()];
        for (i, n) in nodes.iter().enumerate() {
            let tangent = |j: usize| -> Vec<f64> { (0..dim).map(|c| (0..p).map(|l| dr[c][l][i] * n.frame[j][l]).sum()).collect() };
            let t0 = tangent(0);
            let normal = || -> [f64; 3] {
                let t1 = tangent(1);
                if dim < 3 {
                    return [0.0; 3];
                }
                [t0[1] * t1[2] - t0[2] * t1[1], t0[2] * t1[0] - t0[0] * t1[2], t0[0] * t1[1] - t0[1] * t1[0]]
            };
            let len = |v: &[f64]| v.iter().map(|x| x * x).sum::<f64>().sqrt();
            if vec_mode {
                let v: Vec<f64> = if k == 1 { t0.clone() } else { normal().to_vec() };
                for (c, cv) in coefs.iter_mut().enumerate() {
                    cv.push(n.w * v[c]);
                }
                continue;
            }
            let c = match measure {
                Measure::Natural | Measure::Plain => match (k, dim) {
                    (1, _) => len(&t0),
                    (2, 3) => len(&normal()),
                    (2, 2) => {
                        let t1 = tangent(1);
                        (t0[0] * t1[1] - t0[1] * t1[0]).abs()
                    }
                    _ => return Err(format!("{k} 次元の範囲を {dim} 成分の点に写した積分はできません")),
                },
                Measure::Coord(j) => t0[j],
                Measure::Form(j, sign) => {
                    let v = normal()[j];
                    if sign {
                        v
                    } else {
                        -v
                    }
                }
            };
            coefs[0].push(n.w * c);
        }
        // 範囲の向きを逆にする印（文書 11 の BD6）
        if orientation(rev, vec_mode, measure) == Some(true) {
            coefs.iter_mut().flatten().for_each(|c| *c = -*c);
        }
        // 1 = x² + y² のように囲む側が右辺 < 左辺 の側なら、書き方の決まりで時計回りになる。黙って符号が変わらないように言う
        if !rev && k == 1 && (vec_mode || matches!(measure, Measure::Coord(_))) && crate::implicit::encloses_positive(&manifold) {
            add_note(CLOCKWISE_NOTE);
        }
        if let Some(v) = found {
            return Ok(Expr::Num(if v != 0.0 && orientation(rev, vec_mode, measure) == Some(true) { -v } else { v }));
        }
        // 被積分関数が変数とパラメータだけの式なら、点で計算して足す（数になる）。そうでなければ Σ 係数 · f(点)
        if let Some(progs) = probes {
            let (mut total, mut size) = (0.0, 0.0);
            for (prog, cs) in progs.iter().zip(&coefs) {
                record_used_params(prog.used_params());
                for (f, c) in at(prog).iter().zip(cs) {
                    total += f * c;
                    size += (f * c).abs();
                }
            }
            // 打ち消し合って丸めだけが残った値は 0
            return Ok(Expr::Num(if k == 1 && total.abs() <= 1e-13 * size { 0.0 } else { total }));
        }
        let mut terms = Vec::new();
        let mut count = 0;
        for (f, cs) in fields.iter().zip(&coefs) {
            for (n, c) in nodes.iter().zip(cs) {
                let put = f.substitute(&|v: &str| params.iter().position(|w| w == v).map(|l| Expr::Num(n.u[l])));
                let term = Expr::Bin(BinOp::Mul, Box::new(Expr::Num(*c)), Box::new(put));
                count += term.node_count();
                if count > MAX_NODES {
                    return Err("積分の式が大きくなりすぎます（等式で書いた曲線・曲面の上の、ほかの変数を含む積分）".to_string());
                }
                terms.push(term);
            }
        }
        Ok(if terms.is_empty() { Expr::Num(0.0) } else { balanced(terms, BinOp::Add) })
    }

    /// 積分の記号の d の後の文字 `diffs` から、媒介変数 `params`（k 個）・点の成分 dim 個の範囲の上で掛けるもの（測度）を決める。
    /// - 無し: 範囲の次元から（曲線は弧長、曲面は面積、立体は体積）
    /// - ds: 曲線の弧長、dS・dA・dσ: 曲面・平面の領域の面積、dV: 立体の体積（範囲の次元と違えば誤り。ds の範囲が曲面など）
    /// - 媒介変数そのもの（dt・du dv）: 何も掛けない
    /// - 座標（`coords`）: 曲線の上の dx は $x'(t)$、曲面の上の dx dy は法線の z 成分（向きの付いた面積）。
    ///   座標の数が範囲の次元と同じ（平面の領域の dx dy）なら、面積・体積
    /// - `vec`（F · dr・F · dS）: dr は曲線、dS は曲面
    fn measure_of(&self, k: usize, dim: usize, diffs: &[String], vec_mode: bool, params: &[String], coords: &[String]) -> Result<Measure, String> {
        let shape = shape_name(k, dim);
        let need = |want: usize, d: &str| -> Result<Measure, String> {
            if want == k {
                return Ok(Measure::Natural);
            }
            let hint = match k {
                1 => "曲線なら ds ",
                2 if dim == 2 => "平面の領域なら dA（dx dy）",
                2 => "曲面なら dS ",
                _ => "立体なら dV ",
            };
            Err(format!("d{d} は{}の上の積分に使う記号ですが、この範囲は{shape}です（{hint}と書いてください）", shape_name(want, dim.max(want))))
        };
        if vec_mode {
            return match diffs {
                [] => Ok(Measure::Natural),
                [d] if d == "r" || d == "s" => need(1, d).map_err(|_| format!("F · dr は曲線の上の積分ですが、この範囲は{shape}です（曲面なら F · dS と書いてください）")),
                [d] if d == "S" || d == "A" || d == "σ" || d == "sigma" => {
                    if k == 2 && dim == 3 {
                        Ok(Measure::Natural)
                    } else {
                        Err(format!("F · dS は 3 次元の曲面の上の積分ですが、この範囲は{shape}です（曲線なら F · dr と書いてください）"))
                    }
                }
                _ => Err(format!("ベクトル場の積分は F · dr か F · dS の形で書いてください（d{} は使えません）", diffs.join(" d"))),
            };
        }
        if diffs.is_empty() {
            return Ok(Measure::Natural);
        }
        // 弧長 ds・面積 dS・dA・dσ・体積 dV（ds はいつも弧長。ほかは、範囲の変数の名前なら、その変数の d）
        if let [d] = diffs {
            let own = params.iter().any(|p| p == d);
            match d.as_str() {
                "s" => return need(1, d),
                "S" | "A" | "σ" | "sigma" if !own => return need(2, if d == "sigma" { "σ" } else { d }),
                "V" if !own => return need(3, d),
                _ => {}
            }
        }
        // 媒介変数そのもの（並びは問わない）
        if diffs.len() == k && diffs.iter().all(|d| params.contains(d)) && (1..k).all(|i| !diffs[..i].contains(&diffs[i])) {
            // 平面の領域 {(x, y) | …} の dx dy もここ（点が変数の組なら、何も掛けないのが面積）
            return Ok(Measure::Plain);
        }
        // 座標の d（dx・dy・dz）
        let idx: Option<Vec<usize>> = diffs.iter().map(|d| coords[..dim.min(coords.len())].iter().position(|c| c == d)).collect();
        if let Some(idx) = idx {
            if (1..idx.len()).any(|i| idx[..i].contains(&idx[i])) {
                return Err(format!("積分の d{} が重なっています", diffs.join(" d")));
            }
            match (idx.len(), k, dim) {
                // 範囲と同じ次元の座標を全部並べた dx dy・dx dy dz は、面積・体積
                (n, _, _) if n == k && n == dim => return Ok(Measure::Natural),
                (1, 1, _) => return Ok(Measure::Coord(idx[0])),
                (2, 2, 3) => {
                    // dy dz → 法線の x 成分、dz dx → y 成分、dx dy → z 成分（逆の順なら向きが逆）
                    let missing = 3 - idx[0] - idx[1];
                    let sign = (idx[0] + 1) % 3 == idx[1];
                    return Ok(Measure::Form(missing, sign));
                }
                _ => {}
            }
            let ds = diffs.iter().map(|d| format!("d{d}")).collect::<Vec<_>>().join(" ");
            let want = match k {
                1 => "曲線なら ds か dx 1 つ".to_string(),
                2 if dim == 2 => "平面の領域なら dA か dx dy".to_string(),
                2 => "曲面なら dS か dx dy（向きの付いた面積）".to_string(),
                _ => "立体なら dV か dx dy dz".to_string(),
            };
            return Err(format!("{ds} は、この範囲の積分に合いません（範囲は{shape}。{want} と書いてください）"));
        }
        let ds = diffs.iter().map(|d| format!("d{d}")).collect::<Vec<_>>().join(" ");
        Err(format!(
            "積分の {ds} の文字が、範囲の変数（{}）にも、ds・dS・dA・dV にもなっていません",
            params.iter().chain(coords[..dim.min(coords.len())].iter()).cloned().collect::<Vec<_>>().join(", ")
        ))
    }

    /// 等式の条件 `eqs`（左, 右）を、変数 `vars` のどれかについて解く（その変数の 1 次式になっている等式だけ）。
    /// 解いた変数と式（残りの変数だけの式）の組と、解かずに残った変数（媒介変数）、1 次式に解けずに残った等式を返す。
    /// 後ろの変数から解く（x = y = z なら y = x, z = x で、x が媒介変数）。係数が数の変数を先に選ぶ（0 で割らない）
    fn eliminate(&mut self, vars: &[String], eqs: &[(Expr, Expr)]) -> Result<Solved, String> {
        use crate::diff::{diff, div, neg, sub};
        let mut solved: Vec<(String, Expr)> = Vec::new();
        let mut pending: Vec<Expr> = Vec::new();
        for (l, r) in eqs {
            pending.push(sub(self.scalar(l)?, self.scalar(r)?));
        }
        while !pending.is_empty() {
            let mut progress = false;
            let mut k = 0;
            while k < pending.len() {
                let back = |v: &str| solved.iter().find(|(w, _)| w == v).map(|(_, e)| e.clone());
                let g = pending[k].substitute(&back);
                let free: Vec<&String> = vars.iter().filter(|v| g.uses_var(v) && !solved.iter().any(|(w, _)| w == *v)).collect();
                if free.is_empty() {
                    // 変数の無い等式（1 = 1）は落とす。成り立たない等式（0 = 1）なら範囲が空
                    if self.numeric(&g).is_some_and(|c| c.abs() > 1e-12) {
                        return Err("等式の条件が成り立たないので、範囲が空です".into());
                    }
                    pending.remove(k);
                    progress = true;
                    continue;
                }
                // 1 次式になっている変数（係数が数のものを先に）
                let mut best: Option<(bool, &String, Expr)> = None;
                for v in free.iter().rev() {
                    let Ok(a) = diff(&g, v) else { continue };
                    if a.uses_var(v) {
                        continue;
                    }
                    let constant = match self.numeric(&a) {
                        Some(c) if c.abs() <= 1e-12 => continue,
                        Some(_) => true,
                        None => false,
                    };
                    if best.as_ref().is_none_or(|b| constant && !b.0) {
                        best = Some((constant, v, a));
                    }
                }
                let Some((_, v, a)) = best else {
                    k += 1;
                    continue;
                };
                let v = v.clone();
                let zero = |w: &str| (w == v).then_some(Expr::Num(0.0));
                let value = neg(div(g.substitute(&zero), a));
                let only = |w: &str| (w == v).then(|| value.clone());
                for (_, e) in &mut solved {
                    *e = e.substitute(&only);
                }
                solved.push((v, value));
                pending.remove(k);
                progress = true;
            }
            if !progress {
                // 1 次式に解けない等式（x² + y² = 1 など）は、残して返す（数値で点を探す: implicit.rs）
                break;
            }
        }
        let back = |v: &str| solved.iter().find(|(w, _)| w == v).map(|(_, e)| e.clone());
        let unsolved = pending.iter().map(|g| g.substitute(&back)).collect();
        let rest = vars.iter().filter(|v| !solved.iter().any(|(w, _)| w == *v)).cloned().collect();
        Ok((solved, rest, unsolved))
    }

    /// 変数を含まない式の値（パラメータは今の値）。変数があれば None。誤りを記録しない
    fn numeric(&self, e: &Expr) -> Option<f64> {
        let p = crate::eval::Program::compile_with(e, &[], self.params).ok()?;
        let mut out = [num_complex::Complex64::new(0.0, 0.0)];
        p.eval_batch(&[], &mut out);
        Some(crate::eval::as_real(out[0])).filter(|v| v.is_finite())
    }

    /// 1 次式の範囲で書いた領域（平行四辺形・平行六面体。`−1 ≤ x + y ≤ 1, 0 ≤ x − y ≤ 1`）の上の積分を、変数変換で累次積分にする。
    /// 下と上の両方の端がある 1 次式 $g_i = \sum_j a_{ij} x_j + b_i$ を変数の数だけ選び、新しい変数 $u_i = g_i$ に取り替える。
    /// $x = A^{-1}(u - b)$ を中身と残りの条件に入れ、ヤコビアン $1 / |\det A|$ を掛けて、$u$ の箱の上の積分にする。
    /// そういう 1 次式が足りない（または互いに独立でない）なら `None`
    fn linear_change(&mut self, vars: &[String], pairs: &[(Expr, bool, Expr)], body: &Expr) -> Result<Option<Expr>, String> {
        use crate::diff::{add, diff, div, mul, sub};
        let n = vars.len();
        let free = |e: &Expr| !vars.iter().any(|v| e.uses_var(v));
        // 条件ごとに、「数 ≤ 1 次式」（下の端）か「1 次式 ≤ 数」（上の端）かを調べる
        struct Form {
            g: Expr,
            coef: Vec<Expr>,
            lo: bool,
            hi: bool,
        }
        let mut forms: Vec<Form> = Vec::new();
        let mut role: Vec<Option<(usize, bool)>> = Vec::new();
        for (l, _, r) in pairs {
            let (g, lower) = match (free(l), free(r)) {
                (true, false) => (r, true),
                (false, true) => (l, false),
                _ => {
                    role.push(None);
                    continue;
                }
            };
            // 1 次式: どの変数で微分しても、変数が残らない
            let coef: Option<Vec<Expr>> = vars.iter().map(|v| diff(g, v).ok().filter(|d| free(d))).collect();
            let Some(coef) = coef else {
                role.push(None);
                continue;
            };
            let i = forms.iter().position(|f| f.g == *g).unwrap_or_else(|| {
                forms.push(Form { g: g.clone(), coef, lo: false, hi: false });
                forms.len() - 1
            });
            if lower {
                forms[i].lo = true;
            } else {
                forms[i].hi = true;
            }
            role.push(Some((i, lower)));
        }
        let chosen: Vec<usize> = (0..forms.len()).filter(|&i| forms[i].lo && forms[i].hi).take(n).collect();
        if chosen.len() < n {
            return Ok(None);
        }
        // 行列式（行 = 選んだ 1 次式の係数。列 col を w に取り替えたものも作る: クラメルの公式）
        let m = |a: &Expr, b: &Expr| mul(a.clone(), b.clone());
        let det = |rows: &[Vec<Expr>]| -> Expr {
            match rows.len() {
                1 => rows[0][0].clone(),
                2 => sub(m(&rows[0][0], &rows[1][1]), m(&rows[0][1], &rows[1][0])),
                _ => {
                    let minor = |j: usize, k: usize| sub(m(&rows[1][j], &rows[2][k]), m(&rows[1][k], &rows[2][j]));
                    add(sub(m(&rows[0][0], &minor(1, 2)), m(&rows[0][1], &minor(0, 2))), m(&rows[0][2], &minor(0, 1)))
                }
            }
        };
        let a: Vec<Vec<Expr>> = chosen.iter().map(|&i| forms[i].coef.clone()).collect();
        let d = det(&a);
        // 係数が数なら、独立かを確かめる（x + y と 2x + 2y では変換できない）
        if let Ok(v) = self.number(&d, "領域の条件") {
            if v.abs() < 1e-12 {
                return Ok(None);
            }
        }
        let zero = |v: &str| vars.iter().any(|w| w == v).then_some(Expr::Num(0.0));
        let names: Vec<String> = (0..n).map(|i| format!("⟨u{i}⟩")).collect();
        // w = u − b
        let w: Vec<Expr> = chosen.iter().zip(&names).map(|(&i, u)| sub(Expr::Var(u.clone()), forms[i].g.substitute(&zero))).collect();
        let xs: Vec<Expr> = (0..n)
            .map(|col| {
                let mut rows = a.clone();
                for (row, wi) in rows.iter_mut().zip(&w) {
                    row[col] = wi.clone();
                }
                div(det(&rows), d.clone())
            })
            .collect();
        let back = |v: &str| vars.iter().position(|w| w == v).map(|j| xs[j].clone());
        let body = self.scalar(body)?.substitute(&back);
        let body = div(body, Expr::Call(crate::functions::Func::Abs, vec![d]));
        let mut args = vec![Expr::Tuple(names.iter().map(|u| Expr::Var(u.clone())).collect())];
        for ((l, strict, r), role) in pairs.iter().zip(&role) {
            let op = if *strict { "rel:<" } else { "rel:≤" }.to_string();
            let u = |i: usize| chosen.iter().position(|&c| c == i).map(|k| Expr::Var(names[k].clone()));
            let sides = match role.and_then(|(i, lower)| u(i).map(|u| (u, lower))) {
                Some((u, true)) => vec![l.clone(), u],
                Some((u, false)) => vec![u, r.clone()],
                None => vec![l.substitute(&back), r.substitute(&back)],
            };
            args.push(Expr::Op { op, args: sides });
        }
        args.push(body);
        self.region_integral(&args).map(Some)
    }

    /// 範囲の条件（不等式の鎖・論理式）を「左 関係 右」の組にする（関係は '<' なら true、'≤' なら false。'>'・'≥' は左右を入れ替える）。
    /// 論理式（∨・¬ など）は、選言標準形にして 1 本の不等式 max_k min_j (右 − 左) ≥ 0 にまとめる
    fn condition_pairs(&mut self, vars: &[String], chains: &[Expr]) -> Result<Vec<(Expr, bool, Expr)>, String> {
        let mut pairs: Vec<(Expr, bool, Expr)> = Vec::new();
        for chain in chains {
            // 論理式の条件（∨・¬ など）: 選言標準形にして、1 本の不等式 max_k min_j (右 − 左) ≥ 0 にまとめる
            // （「かつ」のかたまり k のどれかを全部満たす）。等式は面積・体積が 0、≠ は面積・体積を変えないので落とす
            if let Expr::Cond(f) = chain {
                use crate::functions::Func;
                use crate::logic::Op as L;
                let lookup = |n: &str| set_def(n);
                let clauses = crate::logic::clauses(f, vars, &lookup)?;
                // 変数の端だけの「かつ」（t ∈ [0, x]）は、0 ≤ t ≤ x と書いたのと同じに、端として渡す
                let is_end = |e: &Expr| matches!(e, Expr::Var(v) if vars.contains(v));
                if let [clause] = clauses.as_slice() {
                    if !clause.is_empty() && clause.iter().all(|lit| matches!(lit.op, L::Lt | L::Le) && (is_end(&lit.l) || is_end(&lit.r))) {
                        for lit in clause {
                            pairs.push((self.scalar(&lit.l)?, lit.op == L::Lt, self.scalar(&lit.r)?));
                        }
                        continue;
                    }
                }
                let mut alts = Vec::new();
                for clause in &clauses {
                    let mut gs = Vec::new();
                    for lit in clause {
                        match lit.op {
                            // 値の無い所（√x の x < 0 など）は外（min・max でまとめる前に。文書 22 の D11）
                            L::Lt | L::Le => gs.push(crate::diff::nan_outside(crate::diff::sub(self.scalar(&lit.r)?, self.scalar(&lit.l)?), false)),
                            L::Ne => {}
                            L::Eq => {} // 面積・体積 0 の部分（そのかたまりは落とす）
                        }
                    }
                    if clause.iter().any(|lit| lit.op == L::Eq) {
                        continue;
                    }
                    alts.push(gs.into_iter().reduce(|a, b| Expr::Call(Func::Min, vec![a, b])).unwrap_or(Expr::Num(1.0)));
                }
                let g = alts.into_iter().reduce(|a, b| Expr::Call(Func::Max, vec![a, b])).unwrap_or(Expr::Num(-1.0));
                pairs.push((Expr::Num(0.0), false, g));
                continue;
            }
            let Expr::Op { op, args: exprs } = chain else { return Err("内部エラー: 条件の形".into()) };
            let rels: Vec<char> = op.trim_start_matches("rel:").chars().collect();
            let exprs = exprs.iter().map(|e| self.scalar(e)).collect::<Result<Vec<_>, _>>()?;
            for (j, r) in rels.iter().enumerate() {
                let (l, rr) = (exprs[j].clone(), exprs[j + 1].clone());
                match r {
                    '<' => pairs.push((l, true, rr)),
                    '≤' => pairs.push((l, false, rr)),
                    '>' => pairs.push((rr, true, l)),
                    '≥' => pairs.push((rr, false, l)),
                    _ => return Err("積分する領域の条件に = は使えません（面積・体積が 0 になります）".into()),
                }
            }
        }
        Ok(pairs)
    }

    /// 複素積分の経路の読み取り（文書 6 の Z1）。`@intset(点, 条件…; {d_z})` の点と条件が、次のどれかなら経路にする:
    /// - 点が `z` で、条件が等式 `abs(c z + d) = r` 1 つ → 円（反時計回り）
    /// - 点が `z` で、条件が z の等式 1 つ（と不等式）→ 等式の曲線（[`Self::level_path`]）
    /// - 点が `z` で、条件が `a ≤ z ≤ b`（端のどちらかの値が実数でない）→ 線分
    /// - 点が点の並び `[z₀, z₁, …]`（条件なし）→ 折れ線
    /// - 点が名前（条件なし）で、点の並びの定義 `C = [z₀, z₁, …]` → 折れ線
    /// - 点が名前（条件なし）で、1 変数の関数の定義 `γ(t) = …` → その経路（$0 \le t \le 2\pi$）
    /// - 点が組でない式（`e^(it)`）で、条件が媒介変数の範囲 → 媒介変数の経路
    ///
    /// どれにも当たらなければ None（今までの道）
    pub(crate) fn complex_path(&mut self, vars_e: &Expr, chains: &[Expr]) -> Result<Option<crate::contour::Contour>, String> {
        use crate::contour::{self, Shape};
        let zv = contour::COMPLEX_VAR;
        match vars_e {
            Expr::List(points, ..) if chains.is_empty() => {
                let pts = points.iter().map(|p| self.scalar(p)).collect::<Result<Vec<_>, _>>()?;
                if pts.iter().any(|p| matches!(p, Expr::Tuple(_) | Expr::List(..))) {
                    return Err("折れ線の経路の点は、複素数（1 + i など）で書いてください".into());
                }
                Ok(Some(contour::polyline(&pts)?))
            }
            Expr::Var(v) if v == zv => {
                let [Expr::Op { op, args }] = chains else { return self.level_path(chains) };
                if op == "rel:=" && args.len() == 2 {
                    let (l, r) = (self.scalar(&args[0])?, self.scalar(&args[1])?);
                    for (side, radius) in [(&l, &r), (&r, &l)] {
                        let Expr::Call(Func::Abs, inner) = side else { continue };
                        let [arg] = inner.as_slice() else { continue };
                        let Some(c) = contour::circle(arg, radius, zv)? else { continue };
                        if let Some(v) = self.constant_value(radius) {
                            if v.im != 0.0 || v.re <= 0.0 {
                                return Err("円の経路 |z − a| = r の半径 r は、正の数にしてください".into());
                            }
                        }
                        return Ok(Some(c));
                    }
                    return self.level_path(chains);
                }
                // a ≤ z ≤ b（端が複素数）: 線分。端が実数なら今までの区間の積分と同じなので、そのまま
                let rels: Vec<char> = op.trim_start_matches("rel:").chars().collect();
                if rels.len() == 2 && rels.iter().all(|c| matches!(c, '<' | '≤')) && args.len() == 3 && matches!(&args[1], Expr::Var(w) if w == zv) {
                    let (a, b) = (self.scalar(&args[0])?, self.scalar(&args[2])?);
                    if let (Some(va), Some(vb)) = (self.constant_value(&a), self.constant_value(&b)) {
                        if va.im != 0.0 || vb.im != 0.0 {
                            return Ok(Some(contour::polyline(&[a, b])?));
                        }
                    }
                }
                Ok(None)
            }
            Expr::Var(name) if chains.is_empty() => {
                let shown = contour::name_label(name);
                match self.val(vars_e) {
                    Ok(Val::Fn { arity: 1, body }) => {
                        let gamma = apply_body(&body, &[Expr::Var(contour::PATH_VAR.into())]);
                        // 範囲の無い経路は、1 周して戻るとき（γ(t) = 2e^{it}）だけ 0 ≤ t ≤ 2π と読む。戻らないものを黙って 2π まで進めない
                        let at = |t: Expr| self.constant_value(&apply_body(&body, &[t]));
                        let turn = crate::diff::mul(Expr::Num(2.0), Expr::Const(crate::parser::Constant::Pi));
                        if let (Some(a), Some(b)) = (at(Expr::Num(0.0)), at(turn)) {
                            if (a - b).norm() > 1e-9 * (1.0 + a.norm() + b.norm()) {
                                return Err(format!("経路 {shown} の範囲が決まっていません。{shown}(t) = … の後ろに「, 0 ≤ t ≤ 1」のように続けるか、「0 ≤ t ≤ 1」の行を足してください"));
                            }
                            add_note(&format!("経路 {shown} の範囲は、書いていないので 0 ≤ t ≤ 2π"));
                        }
                        let c = contour::Contour {
                            pieces: vec![contour::piece(gamma, Expr::Num(0.0), crate::diff::mul(Expr::Num(2.0), Expr::Const(crate::parser::Constant::Pi)))?],
                            shape: Shape::Named(name.clone()),
                        };
                        Ok(Some(c))
                    }
                    // 点の並び C = [0, 1, 1 + i] の行: その場に並べた折れ線と同じ
                    Ok(Val::S(list @ Expr::List(..))) => self.complex_path(&list, &[]),
                    Ok(Val::Fn { .. }) => Err(format!("経路 {shown} は、1 変数の関数 {shown}(t) = … で定義してください")),
                    _ if self.defs.get(name).is_none() => Err(format!(
                        "経路 {shown} を、{shown}(t) = … の行で定義するか、下の欄に {{e^{{it}} | 0 ≤ t ≤ 2π}} の形で書いてください"
                    )),
                    _ => Ok(None),
                }
            }
            Expr::Tuple(_) | Expr::List(..) => Ok(None),
            e if !chains.is_empty() => {
                let gamma = self.scalar(e)?;
                if matches!(gamma, Expr::Tuple(_) | Expr::List(..)) {
                    return Ok(None);
                }
                // 媒介変数: 条件に出てくる名前（パラメータ・定義の名前は除く）のうち、経路の式に出てくるもの
                let mut in_cond: Vec<String> = Vec::new();
                for chain in chains {
                    match chain {
                        Expr::Op { args, .. } => args.iter().for_each(|e| e.collect_vars(&mut in_cond)),
                        Expr::Cond(f) => f.collect_vars(&mut in_cond),
                        e => e.collect_vars(&mut in_cond),
                    }
                }
                let mut used = Vec::new();
                gamma.collect_vars(&mut used);
                let ps: Vec<String> =
                    used.into_iter().filter(|v| in_cond.contains(v) && !self.params.contains_key(v) && !self.defs.map.contains_key(v)).collect();
                let [t] = ps.as_slice() else {
                    return Err(if ps.is_empty() {
                        "複素数の経路の媒介変数の範囲を、{e^{it} | 0 ≤ t ≤ 2π} のように書いてください".into()
                    } else {
                        format!("複素数の経路の媒介変数は 1 つにしてください（{} があります）", ps.join(", "))
                    });
                };
                let pairs = self.condition_pairs(std::slice::from_ref(t), chains)?;
                let is_t = |e: &Expr| matches!(e, Expr::Var(w) if w == t);
                let lows: Vec<&Expr> = pairs.iter().filter(|(l, _, r)| is_t(r) && !l.uses_var(t)).map(|(l, _, _)| l).collect();
                let highs: Vec<&Expr> = pairs.iter().filter(|(l, _, r)| is_t(l) && !r.uses_var(t)).map(|(_, _, r)| r).collect();
                let ([a], [b]) = (lows.as_slice(), highs.as_slice()) else {
                    return Err(format!("複素数の経路の媒介変数の範囲は、0 ≤ {t} ≤ 2π のように両端を 1 つずつ書いてください"));
                };
                Ok(Some(contour::param(&gamma, t, (*a).clone(), (*b).clone(), Shape::Param)?))
            }
            _ => Ok(None),
        }
    }

    /// 積分の文字が `letter`（z か `#w`。[`crate::contour::lettered`]）の経路。`#w` のときは、w を z に、別の z を `#z` にして読み、戻す
    fn lettered_path(&mut self, vars_e: &Expr, chains: &[Expr], letter: &str) -> Result<Option<crate::contour::Contour>, String> {
        const OTHER: &str = "#z";
        let zv = crate::contour::COMPLEX_VAR;
        let own = letter == zv;
        let swap = |e: &Expr| if own { e.clone() } else { e.substitute(&|v: &str| if v == letter { Some(Expr::Var(zv.into())) } else { (v == zv).then(|| Expr::Var(OTHER.into())) }) };
        let (at, conds): (Expr, Vec<Expr>) = (swap(vars_e), chains.iter().map(swap).collect());
        // 名前の曲線 C: |z| = 1・C = {z ∈ ℂ | |z − 1| + |z + 1| = 4}: 定義の条件を、その場に書いたのと同じに
        let found = match self.named_level(&at, &conds)? {
            Some(c) => Some(c),
            None => self.complex_path(&at, &conds)?,
        };
        Ok(found.map(|mut c| {
            if !own {
                let back = |e: &mut Expr| *e = e.substitute(&|v: &str| (v == OTHER).then(|| Expr::Var(zv.into())));
                c.pieces.iter_mut().for_each(|p| [&mut p.gamma, &mut p.dgamma, &mut p.a, &mut p.b].into_iter().for_each(back));
            }
            c
        }))
    }

    /// 等式で決めた集合の名前（z の集合か、z の等式だけの (x, y, z) の集合）の経路。ほかの名前（媒介変数の曲線・平面の点の集合）は None
    fn named_level(&mut self, vars_e: &Expr, chains: &[Expr]) -> Result<Option<crate::contour::Contour>, String> {
        use crate::parser::{Formula, SetE};
        let name = match (vars_e, chains) {
            (Expr::Var(name), []) => name.clone(),
            (_, [Expr::Cond(f)]) => match &**f {
                Formula::In(p, SetE::Named(name)) if p == vars_e => name.clone(),
                _ => return Ok(None),
            },
            _ => return Ok(None),
        };
        let Some(conds) = level_conditions(&name) else { return Ok(None) };
        self.complex_path(&Expr::Var(crate::contour::COMPLEX_VAR.into()), &conds)
    }

    /// 平面の範囲の条件が極座標の等式 r = 1 + cos θ（x・y を使わず、r・θ に行やスライダーの値が無い）なら、
    /// r = √(x² + y²)・θ = 2 arctan(y/(r + x)) に直す。θ は −π から π の 1 周なので、θ を 1 周進めて変わる等式（r = θ のうずまき）は断る
    fn polar_curve(&self, vars_e: &Expr, chains: Vec<Expr>) -> Result<Vec<Expr>, String> {
        let plane = matches!(vars_e, Expr::Tuple(v) if v.len() == 2 && matches!((&v[0], &v[1]), (Expr::Var(a), Expr::Var(b)) if a == "x" && b == "y"));
        let free = |v: &str| !self.params.contains_key(v) && !is_defined(v);
        let polar = |c: &Expr| matches!(c, Expr::Op { op, args } if op == "rel:=" && args.len() == 2) && c.uses_var("r") && !c.uses_var("x") && !c.uses_var("y");
        if !plane || !free("r") || !free("theta") || !chains.iter().any(polar) {
            return Ok(chains);
        }
        let turned = |c: &Expr, theta: f64, radius: f64| -> Option<f64> {
            let Expr::Op { args, .. } = c else { return None };
            let at = |e: &Expr| {
                let e = e.substitute(&|v: &str| match v {
                    "r" => Some(Expr::Num(radius)),
                    "theta" => Some(Expr::Num(theta)),
                    _ => None,
                });
                crate::eval::Program::compile_with(&e, &[], self.params).ok().map(|p| {
                    let mut o = [num_complex::Complex64::new(0.0, 0.0)];
                    p.eval_batch(&[], &mut o);
                    o[0].re
                })
            };
            Some(at(&args[0])? - at(&args[1])?)
        };
        for c in chains.iter().filter(|c| polar(c)) {
            for k in 0..5 {
                let t = -2.7 + 1.13 * k as f64;
                if let (Some(a), Some(b)) = (turned(c, t, 0.83), turned(c, t + 2.0 * std::f64::consts::PI, 0.83)) {
                    if (a - b).abs() > 1e-9 * (1.0 + a.abs()) {
                        return Err("θ を 1 周進めると r が変わる曲線（うずまきなど）は、{(r(t) cos t, r(t) sin t) | 0 ≤ t ≤ 2π} の形で、回る範囲を付けて書いてください".into());
                    }
                }
            }
        }
        let (x, y) = (Expr::Var("x".into()), Expr::Var("y".into()));
        let sq = |e: &Expr| Expr::Bin(BinOp::Pow, Box::new(e.clone()), Box::new(Expr::Num(2.0)));
        let r = Expr::Call(crate::functions::Func::Sqrt, vec![crate::diff::add(sq(&x), sq(&y))]);
        // θ = 2 arctan(y / (r + x))（−π < θ < π。記号のまま微分できる形）
        let half = crate::diff::div(y.clone(), crate::diff::add(r.clone(), x.clone()));
        let theta = crate::diff::mul(Expr::Num(2.0), Expr::Call(crate::functions::Func::Atan, vec![half]));
        Ok(chains
            .iter()
            .map(|c| {
                c.substitute(&|v: &str| match v {
                    "r" => Some(r.clone()),
                    "theta" => Some(theta.clone()),
                    _ => None,
                })
            })
            .collect())
    }

    /// 等式で書いた複素平面の曲線（$\lvert z-1\rvert+\lvert z+1\rvert=4$・$\lvert z^2-1\rvert=2$・$\operatorname{Re}z=0,\ \lvert z\rvert\le1$）。
    /// 条件は z の等式 1 つと、残りは不等式。$z=x+iy$ の平面で [`crate::level_curve`] がたどる。z の等式が 1 つでなければ None
    fn level_path(&mut self, chains: &[Expr]) -> Result<Option<crate::contour::Contour>, String> {
        use crate::diff::{add, mul, sub};
        use crate::eval::Program;
        use crate::level_curve::{self, Level, Why};
        let zv = crate::contour::COMPLEX_VAR;
        let is_eq = |c: &&Expr| matches!(c, Expr::Op { op, args } if op == "rel:=" && args.len() == 2 && [zv, "x", "y"].iter().any(|v| c.uses_var(v)));
        let (eqs, rest): (Vec<&Expr>, Vec<&Expr>) = chains.iter().partition(is_eq);
        let [Expr::Op { args, .. }] = eqs.as_slice() else { return Ok(None) };
        let f = sub(self.scalar(&args[0])?, self.scalar(&args[1])?);
        let rest: Vec<Expr> = rest.into_iter().cloned().collect();
        let pairs = self.condition_pairs(&[zv.to_string(), "x".into(), "y".into()], &rest)?;
        const NAMES: [&str; 2] = ["#x", "#y"];
        let z = add(Expr::Var(NAMES[0].into()), mul(Expr::Const(crate::parser::Constant::I), Expr::Var(NAMES[1].into())));
        let compile = |e: &Expr| -> Result<Program, String> {
            // 条件の x・y は z の実部・虚部（|z| = 1, y ≥ 0・x² + y² = 1）
            let e = e.substitute(&|v: &str| match v {
                "x" => Some(Expr::Var(NAMES[0].into())),
                "y" => Some(Expr::Var(NAMES[1].into())),
                _ => (v == zv).then(|| z.clone()),
            });
            let prog = Program::compile_with(&e, &NAMES, self.params)
                .map_err(|e| crate::eval::param_error(e, || "等式で書いた経路の条件は、z とパラメータだけの式にしてください".to_string()))?;
            record_used_params(prog.used_params());
            Ok(prog)
        };
        let level = Level { f: compile(&f)?, ineqs: pairs.iter().map(|(l, _, r)| compile(&sub(r.clone(), l.clone()))).collect::<Result<_, _>>()? };
        const CUT: &str = "不等式を足して、1 つの輪か端のある弧にしてください（例: |sin z| = 1, |Re z| ≤ π/2）";
        let paths = level_curve::trace(&level).map_err(|why| match why {
            Why::Empty => "経路の等式を満たす曲線が見つかりません（両辺の差が符号を変える所をたどります。z² = 1 のような等式は点の集まりです）".to_string(),
            Why::Unbounded => format!("経路の曲線が、限りなく遠くまで続いています。{CUT}"),
            Why::Endless => format!("経路の曲線は、輪が限りなくつながっています（どの輪を回るか決まりません）。{CUT}"),
            Why::Many => "経路の輪が多すぎます（200 個まで）。不等式で範囲を狭めてください".to_string(),
            Why::Broken => "経路の曲線が途中で切れています（値の無い所の縁に着きました）。不等式で範囲を狭めてください".to_string(),
        })?;
        // 何も囲まない曲線（直線など）の弧は、左から右（同じなら下から上）へ
        let backward = |p: &level_curve::Path| {
            let d = p.to - p.from;
            if d.re.abs() > 1e-9 * d.norm() { d.re < 0.0 } else { d.im < 0.0 }
        };
        let paths: Vec<_> = if level_curve::encloses(&level) {
            paths
        } else {
            paths.into_iter().map(|p| if !p.closed && backward(&p) { p.reversed() } else { p }).collect()
        };
        let (loops, arcs): (Vec<_>, Vec<_>) = paths.iter().partition(|p| p.closed);
        let holes = loops.iter().filter(|p| p.area < 0.0).count();
        if loops.len() > 1 {
            add_note(&if holes > 0 {
                format!("経路は {} 個の輪: 囲まれた範囲を左に見る向き（外の輪は反時計回り、内の輪は時計回り）に回って、足します", loops.len())
            } else {
                format!("経路は {} 個の輪: それぞれを反時計回りに 1 周して、足します", loops.len())
            });
        }
        if !arcs.is_empty() {
            let ends: Vec<String> = arcs.iter().take(3).map(|p| format!("{} → {}", rough_complex(p.from), rough_complex(p.to))).collect();
            add_note(&format!("経路は端のある弧: {}{}", ends.join("、"), if arcs.len() > 3 { " など" } else { "" }));
        }
        Ok(Some(crate::contour::level(&paths)))
    }

    /// 複素積分 $\sum_k \int_{a_k}^{b_k} f(\gamma_k(t))\,\gamma_k'(t)\,dt$（文書 6 の Z1）。`zvar` は被積分関数の中の積分の変数
    /// （`dz` の z。束縛変数なので、3 次元の座標の z ではない）。`arc` なら弧長 |dz| = |γ′(t)| dt
    fn contour_integral(&mut self, c: &crate::contour::Contour, body: &Expr, zvar: &str, arc: bool) -> Result<Expr, String> {
        // 複素積分は複素数の計算（文書 22 の D11 の外）: 実軸の上の経路（γ(t) = t）でも、中身の √z などを複素数の値で計算する
        crate::eval::with_real_strict(false, || self.contour_integral_inner(c, body, zvar, arc))
    }

    fn contour_integral_inner(&mut self, c: &crate::contour::Contour, body: &Expr, zvar: &str, arc: bool) -> Result<Expr, String> {
        // 滑らかに閉じた 2 つの経路の 2 重の積分は、等間隔の 2 重の和で（文書 44）
        if let Some(v) = self.double_contour(c, body, zvar, arc) {
            mark_numeric();
            return Ok(complex_constant(v));
        }
        let z = Expr::Var(zvar.into());
        self.path_letters.push(zvar.into());
        let inner = self.val(body);
        self.path_letters.pop();
        let g = match inner? {
            Val::S(s) => s,
            Val::Fn { arity: 1, body } => apply_body(&body, &[z]),
            Val::Fn { .. } => return Err(fn_as_value_error(body)),
        };
        if matches!(g, Expr::Tuple(_) | Expr::List(..)) {
            return Err("複素積分の中身は、数の値の式（f(z)）にしてください".into());
        }
        // 主値と書いた Log は続けない。続ける関数と和になっていれば、分けて積分する
        let mix = crate::contour::principal::mix(&g, zvar, self.params);
        if let crate::contour::principal::Mix::Parts(kept, rest) = &mix {
            let kept = self.contour_integral_inner(c, kept, zvar, arc)?;
            let rest = self.contour_integral_inner(c, rest, zvar, arc)?;
            // 図と内訳は、分けた片方だけのものになるので出さない
            CONTOUR.take();
            return Ok(crate::diff::add(kept, rest));
        }
        // 経路の近く・上の特異点（文書 6 の Z2）: 経路の上の極は誤り、近くの特異点はその点に一番近い t で区間を分ける
        let length = crate::contour::Traced::new(c, self.params).map_or(0.0, |t| t.length);
        let near = self.contour_singularities(c, &g, zvar)?;
        if near.is_none() {
            self.fixed_poles(c, &g, zvar)?;
        }
        let close = near.as_ref().and_then(|v| v.iter().find(|n| n.dist < 1e-2 * length)).map(|n| near_text("z", n));
        // 多価関数を経路に沿って続ける（文書 6 の Z5）。枝の切れ目を通らない（続けた値が主値のまま）なら今までの道
        let cont = match mix {
            crate::contour::principal::Mix::Alone => None,
            crate::contour::principal::Mix::Tangled if self.continuation(c, &g, zvar)?.is_some() => {
                return Err("主値の Log と、経路に沿って続ける多価の関数（√・ln など）が 1 つの項に混ざっていて、経路が枝の切れ目を通ります。どちらの枝で掛けるか決まらないので、値を出しません（全部を主値にするか、続けるかにそろえてください）".into());
            }
            _ => self.continuation(c, &g, zvar)?,
        };
        let mut total: Option<Expr> = None;
        for (k, (f, a, b)) in crate::contour::integrand(c, &g, zvar, arc).into_iter().enumerate() {
            let cuts = near.as_ref().map(|v| v.iter().filter(|n| n.piece == k).map(|n| n.t).collect());
            let prev = self.contour_piece.replace(PieceInfo { cuts, gamma: c.pieces[k].gamma.clone(), near: close.clone() });
            let v = match &cont {
                Some(ct) => self.continued_piece(ct, k, &f, arc),
                None => match self.path_point_integral(&a, &b, &f) {
                    Some(v) => Ok(v),
                    None => self.integral(crate::contour::PATH_VAR, &[a, b], &f),
                },
            };
            self.contour_piece = prev;
            let v = v?;
            total = Some(match total {
                None => v,
                Some(s) => crate::diff::add(s, v),
            });
        }
        let mut total = total.ok_or_else(|| "内部エラー: 経路の片が無い".to_string())?;
        // 値が数のとき（座標を使う積分は、点ごとの和の式のまま）
        let mut left = Vec::new();
        total.collect_vars(&mut left);
        if let (Some(near), true) = (&near, left.is_empty()) {
            // 片のつなぎ目・閉じた経路の始めと終わりの、t の丸めの隙間（10⁻¹⁶）を閉じる（特異点がつなぎ目の近くにあると、隙間の分が抜ける）
            let seam = match &cont {
                Some(ct) => Some(ct.seam(arc)),
                None => crate::contour::seam_terms(&g, zvar, c, self.params, arc),
            };
            if let Some(s) = seam.filter(|s| s.norm() > 0.0) {
                total = crate::diff::add(total, crate::diff::add(Expr::Num(s.re), crate::diff::mul(Expr::Num(s.im), Expr::Const(crate::parser::Constant::I))));
            }
            if let Some(v) = self.constant_value(&total) {
                check_rounding(v, near, "経路", "z", length)?;
                // 打ち消し合って残った丸めの誤差（10⁻¹⁶ ほど）を、値として見せない
                let floor = crate::contour::rounding_floor(&g, zvar, c, self.params).unwrap_or(0.0);
                let clean = |x: f64| if x.abs() <= floor { 0.0 } else { x };
                let (raw, v) = (v, num_complex::Complex64::new(clean(v.re), clean(v.im)));
                if v != raw {
                    // 虚部が 0 になっても、複素数の値の行のまま（スライダーで極が外へ出たときに、絵の種類が変わらない）
                    let im = Expr::Bin(BinOp::Mul, Box::new(Expr::Num(v.im)), Box::new(Expr::Const(crate::parser::Constant::I)));
                    total = Expr::Bin(BinOp::Add, Box::new(Expr::Num(v.re)), Box::new(im));
                }
                // 図と留数定理の表の記録（文書 6 の Z4）。行の中で最初の複素積分だけ
                if CONTOUR.with(|r| r.borrow().is_none()) {
                    if let Some(report) = self.contour_report(c, &g, zvar, arc, v, near, cont.as_ref()) {
                        CONTOUR.with(|r| *r.borrow_mut() = Some(report));
                    }
                }
            }
        }
        if let Some(ct) = &cont {
            add_note(&format!("{} を経路に沿って続けました（出発は主値）", continued_names(&ct.names)));
        }
        Ok(total)
    }

    /// 多価関数を経路に沿って続けた値（文書 6 の Z5。[`crate::contour::continued::along`]）。枝の切れ目を通るときだけ Some
    /// （通らなければ、主値のままの今までの道と同じ値）。経路が分岐点・値の定義されない点の上を通るときは誤り（2.4 の決めごと）
    fn continuation(&self, c: &crate::contour::Contour, g: &Expr, zvar: &str) -> Result<Option<crate::contour::continued::Continued>, String> {
        use crate::contour::continued::{along, Why};
        match along(c, g, zvar, self.params) {
            Ok(Some(ct)) if ct.crossed => Ok(Some(ct)),
            Ok(_) => Ok(None),
            Err(f) => {
                let names = continued_names(&f.names);
                let at = complex_text(f.at);
                Err(match f.why {
                    Why::Branch => format!(
                        "経路が {names} の分岐点の上（またはすぐ近く）を通ります（z ≈ {at}）。そこから先へ続ける枝が 1 つに決まらないので、値を出しません（経路を少しずらしてください）"
                    ),
                    Why::Start => format!("経路の始めの点の近く（z ≈ {at}）で {names} の値が 1 つに決まらないので、経路に沿って続けられません（経路を少しずらしてください）"),
                    Why::Undefined => format!(
                        "経路の上に、{names} を含む中身が定義されない点があります（z ≈ {at}）。そこから先へ経路に沿って続けられないので、値を出しません（経路を少しずらしてください）"
                    ),
                    Why::Budget => format!("{names} を経路に沿って続ける計算の回数の上限に届きました（z ≈ {at} の辺り）。値を出しません"),
                    Why::Internal => format!("内部エラー: {names} を経路に沿って続けた値の表が合いません（z ≈ {at}）"),
                })
            }
        }
    }

    /// 経路の片 k の積分を、経路に沿って続けた値（Z5）で計算する（求積と誤りの文言は Z2 の [`Self::complex_closed_by`] と同じ道）
    fn continued_piece(&mut self, ct: &crate::contour::continued::Continued, k: usize, f: &Expr, arc: bool) -> Result<Expr, String> {
        mark_numeric();
        let (a, b) = ct.range(k);
        let mut h = |ts: &[f64], out: &mut [num_complex::Complex64]| ct.integrand(k, ts, out, arc);
        let r = self.complex_closed_by(f, &mut h, crate::contour::PATH_VAR, a, b);
        if let Some(z) = ct.failed() {
            return Err(format!(
                "経路が {} の分岐点のすぐ近くを通ります（z ≈ {}）。そこで続ける枝が 1 つに決まらないので、値を出しません（経路を少しずらしてください）",
                continued_names(&ct.names),
                complex_text(z)
            ));
        }
        Ok(complex_constant(r?.0))
    }

    /// 複素積分の図と留数定理の表の記録（文書 6 の Z4。[`crate::contour::Report`]）。`v` は積分の値、`near` は経路の近くの特異点。
    /// 閉じた経路なら、経路を囲む長方形の格子を種にして中の特異点も探し（Z2 の [`crate::contour::singularities`]）、
    /// 回転数と留数（Z3）から留数定理の内訳を作る。内訳の和が積分の値と合わなければ、内訳を出さずに説明に書く（食い違う表を黙って出さない）。
    /// 経路を数にできなければ None
    /// `cont` は経路に沿って続けた多価関数（Z5）: 途中までの値は続けた値で作り、留数・留数定理の内訳は出さない
    /// （経路の中に枝の切れ目があるので、1 つの関数の留数定理にならない。極の印と回転数は出す）
    #[allow(clippy::too_many_arguments)]
    fn contour_report(
        &self,
        c: &crate::contour::Contour,
        g: &Expr,
        zvar: &str,
        arc: bool,
        v: num_complex::Complex64,
        near: &[crate::contour::NearSingularity],
        cont: Option<&crate::contour::continued::Continued>,
    ) -> Option<crate::contour::Report> {
        use crate::contour::{self, Mark, SingularKind, Singularity};
        use num_complex::Complex64 as C;
        let traced = contour::Traced::new(c, self.params)?;
        let path: Vec<C> = traced.pieces.iter().flat_map(|p| p.points.iter().map(|(_, z)| *z)).collect();
        let &start = path.first()?;
        // 閉じているか（回転数 `contour::winding` と同じ決め方: 始点から最も遠い点までの距離の 10⁻⁹ 倍）
        let size = path.iter().fold(0.0f64, |m, z| m.max((z - start).norm())).max(1e-300);
        let ends: Vec<(C, C)> = traced.pieces.iter().map(|p| (p.points[0].1, p.points[p.points.len() - 1].1)).collect();
        let closed = contour::all_closed(&ends, 1e-9 * size);
        let scale = traced.length;
        // 特異点: 経路の近くのものと、閉じた経路なら中のもの
        let mut found: Vec<Singularity> = near.iter().map(|n| n.s).collect();
        if closed {
            for s in contour::singularities(g, zvar, self.params, &contour::inside_seeds(&path), scale).unwrap_or_default() {
                if !found.iter().any(|f| (f.z - s.z).norm() <= 1e-9 * scale) {
                    found.push(s);
                }
            }
        }
        // 円の中心と原点は、数値で見落としやすい（f'/f の、f の 2 重の零点。打ち消し合いで桁が落ちる）ので、展開で確かめる
        if closed {
            for z in [C::new(0.0, 0.0), 0.5 * (path.iter().fold(path[0], |a, z| C::new(a.re.min(z.re), a.im.min(z.im))) + path.iter().fold(path[0], |a, z| C::new(a.re.max(z.re), a.im.max(z.im))))] {
                let known = |found: &[Singularity], z: C| found.iter().any(|f| (f.z - z).norm() <= 1e-3 * scale.min(1.0));
                if known(&found, z) || !contour::winding(c, z, self.params).is_ok_and(|k| k != 0) {
                    continue;
                }
                if let Some((z, k)) = crate::exact::winding::pole_near(g, zvar, z, self.params).filter(|x| !known(&found, x.0) && (x.0 - z).norm() < 1e-9 * scale) {
                    found.push(Singularity { z, kind: SingularKind::Pole(k) });
                }
            }
        }
        // 数値では極と決まらなかった点を、展開で確かめる（f'/f の、f の 2 重の零点など）
        for s in found.iter_mut().filter(|s| s.kind == SingularKind::Other) {
            if let Some((z, k)) = crate::exact::winding::pole_near(g, zvar, s.z, self.params) {
                *s = Singularity { z, kind: SingularKind::Pole(k) };
            }
        }
        let all = std::mem::take(&mut found);
        for s in all {
            if !found.iter().any(|f: &Singularity| (f.z - s.z).norm() <= 1e-9 * scale) {
                found.push(s);
            }
        }
        // 印を付けるのは、経路を囲む長方形を縦横に半分ずつ広げた所の中だけ（ニュートン法が遠くの極へ行くことがある）
        let (mut lo, mut hi) = (C::new(f64::INFINITY, f64::INFINITY), C::new(f64::NEG_INFINITY, f64::NEG_INFINITY));
        for z in &path {
            lo = C::new(lo.re.min(z.re), lo.im.min(z.im));
            hi = C::new(hi.re.max(z.re), hi.im.max(z.im));
        }
        let pad = 0.5 * (hi.re - lo.re).max(hi.im - lo.im);
        let shown = |z: C| z.re >= lo.re - pad && z.re <= hi.re + pad && z.im >= lo.im - pad && z.im <= hi.im + pad;
        // 主値の Log の枝の切れ目が、経路の中を通るので、留数定理は使えない
        let cut = !matches!(contour::principal::mix(g, zvar, self.params), contour::principal::Mix::Absent);
        let holomorphic = !arc && !cut && !contour::uses_nonholomorphic(g, zvar) && cont.is_none();
        // 極（表の行の順: 実部、虚部の小さい順）
        let mut poles: Vec<C> = found.iter().filter(|s| matches!(s.kind, SingularKind::Pole(_))).map(|s| s.z).collect();
        poles.sort_by(|a, b| (a.re, a.im).partial_cmp(&(b.re, b.im)).unwrap_or(std::cmp::Ordering::Equal));
        let mut marks: Vec<Mark> = Vec::new();
        for s in found.iter().filter(|s| shown(s.z)) {
            let index = if closed { contour::winding(c, s.z, self.params).ok() } else { None };
            let residue = if holomorphic && matches!(s.kind, SingularKind::Pole(_)) {
                let others: Vec<C> = poles.iter().copied().filter(|p| (p - s.z).norm() > 1e-9 * scale).collect();
                crate::residue::residue(g, zvar, s.z, &others, self.params).ok().map(|r| r.value)
            } else {
                None
            };
            marks.push(Mark { s: *s, residue, index });
        }
        // 留数定理の内訳（閉じた経路の、正則な関数だけ）
        let theorem = if closed && holomorphic {
            if let Some(m) = found.iter().find(|s| s.kind == SingularKind::Other && contour::winding(c, s.z, self.params).is_ok_and(|k| k != 0)) {
                // 丸めの誤差ほどの実部・虚部は 0 にして書く（z ≈ 0 + 0i にしない）
                let snap = |v: f64| if v.abs() <= 1e-9 * scale { 0.0 } else { v };
                add_note(&format!("経路の中に極でない特異点（z ≈ {}）があるので、留数定理の内訳は出しません", complex_text(C::new(snap(m.z.re), snap(m.z.im)))));
                None
            } else {
                match crate::residue::theorem(c, g, zvar, &poles, self.params) {
                    Ok(t) if (t.value - v).norm() <= 1e-7 * v.norm().max(1.0) => Some(t),
                    Ok(t) => {
                        add_note(&format!(
                            "留数定理の和 2πi Σ ind·Res = {}（見つけた極から）が積分の値と合いません。見つけられない特異点（真性特異点・分岐点など）がある可能性があるので、留数の表は出しません",
                            complex_text(t.value)
                        ));
                        None
                    }
                    Err(_) => None,
                }
            }
        } else {
            None
        };
        let partial = self.contour_partials(c, g, zvar, arc, &traced, near, v, cont);
        // 輪や弧の切れ目には、数でない点をはさむ（図で、離れた輪どうしを線でつながない）
        let mut path = path;
        let mut at = 0;
        for (k, p) in traced.pieces.iter().enumerate() {
            at += p.points.len();
            if ends.get(k + 1).is_some_and(|n| (n.0 - ends[k].1).norm() > 1e-9 * size) {
                path.insert(at, C::new(f64::NAN, f64::NAN));
                at += 1;
            }
        }
        // 0 の特異点が −3.9e−31 と出ないように、経路の大きさに比べて桁落ちの分しか無い成分は 0
        let clean = |z: &mut C| {
            for v in [&mut z.re, &mut z.im] {
                if v.abs() <= 1e-13 * size {
                    *v = 0.0;
                }
            }
        };
        let (mut marks, mut theorem) = (marks, theorem);
        marks.iter_mut().for_each(|m| clean(&mut m.s.z));
        theorem.iter_mut().for_each(|t| t.rows.iter_mut().for_each(|r| clean(&mut r.at)));
        Some(contour::Report { closed, path, partial, marks, value: v, theorem })
    }

    /// 途中までの積分の値の列（文書 6 の Z4。[`crate::contour::Report::partial`]）。経路を長さで 256 個ほどの区間に分け
    /// （片ごとに長さの割合で、1 つ以上）、区間ごとの積分（適応型。近くの特異点の t で分ける）を足していく。
    /// 終点の値が積分の値 `v` と $10^{-8}$（値の大きさ、1 未満は 1 に対して）で合わなければ空（違う軌跡を描かない）
    #[allow(clippy::too_many_arguments)]
    fn contour_partials(
        &self,
        c: &crate::contour::Contour,
        g: &Expr,
        zvar: &str,
        arc: bool,
        traced: &crate::contour::Traced,
        near: &[crate::contour::NearSingularity],
        v: num_complex::Complex64,
        cont: Option<&crate::contour::continued::Continued>,
    ) -> Vec<(num_complex::Complex64, num_complex::Complex64)> {
        use crate::contour::PATH_VAR;
        use crate::quad::{Budget, Tol};
        use num_complex::Complex64 as C;
        const STEPS: f64 = 256.0;
        let total_len = traced.length;
        if !(total_len > 0.0 && total_len.is_finite()) {
            return Vec::new();
        }
        let mut out = vec![(traced.pieces[0].points[0].1, C::new(0.0, 0.0))];
        let mut acc = C::new(0.0, 0.0);
        let finite = |z: C| z.re.is_finite() && z.im.is_finite();
        for (k, (f, _, _)) in crate::contour::integrand(c, g, zvar, arc).into_iter().enumerate() {
            // 中身の値: 経路に沿って続けた多価関数（Z5）か、式の Program
            let prog = match cont {
                Some(_) => None,
                None => match crate::eval::Program::compile_with(&f, &[PATH_VAR], self.params) {
                    Ok(p) => Some(p),
                    Err(_) => return Vec::new(),
                },
            };
            let p = &traced.pieces[k];
            // 次の輪・弧の始め: 値はそのままで、点だけ移る
            if k > 0 && out.last().is_some_and(|l| (l.0 - p.points[0].1).norm() > 1e-9 * total_len) {
                out.push((p.points[0].1, acc));
            }
            let len: f64 = p.points.windows(2).map(|w| (w[1].1 - w[0].1).norm()).sum();
            let n = ((STEPS * len / total_len).round() as usize).max(1);
            let cuts: Vec<f64> = near.iter().filter(|s| s.piece == k).map(|s| s.t).collect();
            let mut h = |ts: &[f64], o: &mut [C]| match (&prog, cont) {
                (Some(prog), _) => prog.eval_batch(&[ts], o),
                (None, Some(ct)) => ct.integrand(k, ts, o, arc),
                (None, None) => o.iter_mut().for_each(|x| *x = C::new(f64::NAN, f64::NAN)),
            };
            for j in 0..n {
                let t0 = p.a + (p.b - p.a) * j as f64 / n as f64;
                let t1 = if j + 1 == n { p.b } else { p.a + (p.b - p.a) * (j + 1) as f64 / n as f64 };
                let inner: Vec<f64> = cuts.iter().copied().filter(|t| (t - t0) * (t - t1) < 0.0).collect();
                // ふつうは区間ごとの適応型（特異点の t で分ける）。届かなければ、端からの積分（Z2 と同じ道）
                let mut ends = vec![t0];
                ends.extend(inner.iter().copied());
                ends.push(t1);
                let budget = Budget::new(400_000);
                let tol = Tol { rel: 1e-11, panels: 2000, ends: false };
                let mut piece_v: C = ends.windows(2).map(|w| crate::quad::finite_c(&mut h, w[0], w[1], tol, &budget)).sum();
                if !finite(piece_v) || budget.rough.get() || budget.exhausted() {
                    let budget = Budget::new(CLOSED_BUDGET);
                    match crate::quad::integrate_split_c(&mut h, t0, t1, &inner, Tol { rel: 1e-10, panels: 20_000, ends: false }, &budget) {
                        Ok(x) if finite(x) => piece_v = x,
                        _ => return Vec::new(),
                    }
                }
                acc += piece_v;
                out.push((traced.at(k, t1), acc));
            }
        }
        // 片のつなぎ目・閉じた経路の始めと終わりの丸めの隙間（積分の値にも足してある）
        let seam = match cont {
            Some(ct) => Some(ct.seam(arc)),
            None => crate::contour::seam_terms(g, zvar, c, self.params, arc),
        };
        if let Some(s) = seam {
            acc += s;
            if let Some(last) = out.last_mut() {
                last.1 = acc;
            }
        }
        if (acc - v).norm() > 1e-8 * v.norm().max(1.0) {
            return Vec::new();
        }
        out
    }

    /// 複素積分の中身 g（`zvar` の式）の、経路の近くの特異点（文書 6 の Z2。[`crate::contour::near_path`]）。
    /// 経路の上の極は誤り（積分は発散する。決めたこと D4）。
    /// 式か経路を数にできない（座標を使う）ときは None（今の適応型の求積のまま。値が有限でなければ誤り）
    fn contour_singularities(&self, c: &crate::contour::Contour, g: &Expr, zvar: &str) -> Result<Option<Vec<crate::contour::NearSingularity>>, String> {
        use crate::contour::SingularKind;
        // パラメータを使っていれば、スライダーが動いたら計算し直す（経路の上の誤りの行も）
        let mut used = Vec::new();
        g.collect_vars(&mut used);
        for p in &c.pieces {
            for e in [&p.gamma, &p.a, &p.b] {
                e.collect_vars(&mut used);
            }
        }
        for v in used.iter().filter(|v| self.params.contains_key(v.as_str())) {
            note_param(v);
        }
        let Some(near) = crate::contour::near_path(g, zvar, c, self.params) else { return Ok(None) };
        if let Some(n) = near.iter().find(|n| n.on_path && matches!(n.s.kind, SingularKind::Pole(_))) {
            return Err(format!(
                "経路の上に特異点（{}）があります（z ≈ {}）。経路の上に極があると、積分は発散します（経路を少しずらしてください）",
                singular_kind_text(n.s.kind),
                complex_text(n.s.z)
            ));
        }
        Ok(Some(near))
    }

    /// 中身や経路に別の文字が残るとき、その文字の値によらず経路の上にある極（$\oint_{\lvert w\rvert=1}\frac{dw}{(w-1)(w-z)}$ の 1）を断る。
    /// 文字に半端な複素数を 2 通り入れて、どちらでも経路の上に極があるかを見る
    fn fixed_poles(&self, c: &crate::contour::Contour, g: &Expr, zvar: &str) -> Result<(), String> {
        let mut names = self.free_names(g, zvar);
        c.pieces.iter().for_each(|p| names.extend(self.free_names(&p.gamma, crate::contour::PATH_VAR)));
        names.sort();
        names.dedup();
        let mut found: Vec<String> = Vec::new();
        for shift in [0.0, 0.618_033_988_75] {
            let put = |e: &Expr| {
                e.substitute(&|v: &str| {
                    let k = names.iter().position(|n| n == v)? as f64;
                    Some(complex_constant(num_complex::Complex64::new(0.313_7 + 0.271_8 * k + shift, 0.141_4 + 0.173_2 * k - 0.5 * shift)))
                })
            };
            let mut at = c.clone();
            at.pieces.iter_mut().for_each(|p| (p.gamma, p.dgamma) = (put(&p.gamma), put(&p.dgamma)));
            match self.contour_singularities(&at, &put(g), zvar) {
                Ok(_) => return Ok(()),
                Err(e) => found.push(e),
            }
        }
        // 場所が文字の値で変わる極（|w − z| = 1 の上の w = z + 1）は、入れてみた値での場所を見せない
        Err(match found.pop() {
            Some(e) if found.contains(&e) => e,
            _ => "経路の上にいつも極があります（場所は、残った文字の値で変わります）。経路の上に極があると、積分は発散します（経路を少しずらしてください）".into(),
        })
    }

    /// 留数 `@res(z, a) f`（文書 6 の Z3）。値は複素数の定数
    fn residue_value(&mut self, var: &str, args: &[Expr], body: &Expr) -> Result<Expr, String> {
        let [at] = args else { return Err("留数は Res_{z=a} f（@res(z, a) f）の形で書いてください".into()) };
        let at = self.scalar(at)?;
        // Res_{z=∞} f = −Res_{w=0} f(1/w)/w²
        if at.infinity_sign().is_some() {
            let one = |p: f64| Expr::Bin(BinOp::Div, Box::new(Expr::Num(p)), Box::new(Expr::Var(var.into())));
            let f = match self.val(body)? {
                Val::S(s) => s,
                Val::Fn { arity: 1, body } => apply_body(&body, &[Expr::Var(var.into())]),
                Val::Fn { .. } => return Err(fn_as_value_error(body)),
            };
            let turned = f.substitute(&|v: &str| (v == var).then(|| one(1.0)));
            let square = Expr::Bin(BinOp::Pow, Box::new(Expr::Var(var.into())), Box::new(Expr::Num(2.0)));
            let body = Expr::Bin(BinOp::Div, Box::new(Expr::Neg(Box::new(turned))), Box::new(square));
            return self.residue_value(var, &[Expr::Num(0.0)], &body);
        }
        let Some(a) = self.constant_value(&at) else {
            return Err("留数の点 a は、数かパラメータの式にしてください（Res_{z=a} f の a）".into());
        };
        let f = match self.val(body)? {
            Val::S(s) => s,
            Val::Fn { arity: 1, body } => apply_body(&body, &[Expr::Var(var.into())]),
            Val::Fn { .. } => return Err(fn_as_value_error(body)),
        };
        if matches!(f, Expr::Tuple(_) | Expr::List(..)) {
            return Err("留数を求める関数は、数の値の式（f(z)）にしてください".into());
        }
        if let Ok(p) = crate::eval::Program::compile_with(&f, &[var], self.params) {
            p.used_params().iter().for_each(|p| note_param(p));
        }
        // a のまわりのほかの特異点を Z2 の探し方で探して渡す（留数の円の半径を、最も近いほかの特異点までの距離より小さくする）。
        // 種は a を中心とする半径 1, 10⁻¹, …, 10⁻⁹ の円の 4 点ずつ（ごく近い極も拾う）。見つからない・探せない式（座標を使う）なら、
        // 半径を 1 から半分にしていく決め方だけ
        let seeds: Vec<num_complex::Complex64> = (0..10)
            .flat_map(|e| {
                (0..4).map(move |k| a + num_complex::Complex64::from_polar(10f64.powi(-e), std::f64::consts::TAU * (k as f64 + 0.5 * (e % 2) as f64) / 4.0))
            })
            .collect();
        let others: Vec<num_complex::Complex64> = crate::contour::singularities(&f, var, self.params, &seeds, 1.0)
            .unwrap_or_default()
            .into_iter()
            .map(|s| s.z)
            .filter(|z| (z - a).norm() > 1e-9 * (1.0 + a.norm()))
            .collect();
        // 円の上の和で求まらない（z³e^{3/z} の桁あふれなど）ときは、展開から（検算 q11）
        let value = crate::residue::residue(&f, var, a, &others, self.params).map(|r| r.value).or_else(|e| crate::exact::laurent_value::residue_value(&f, var, &at, self.params).ok_or(e))?;
        Ok(complex_constant(value))
    }

    /// 回転数 `@ind(経路; a)`（文書 6 の Z3）。経路は複素積分の経路の書き方（`(z), abs(z) = 1`・`[0, 1, i, 0]`・`{gamma}`・
    /// `e^(it), 0 ≤ t ≤ 2π`）で、最後の引数が点 a。値は整数
    fn winding_value(&mut self, args: &[Expr]) -> Result<Expr, String> {
        let usage = "回転数は ind_γ(a)（@ind(経路; a)。経路は |z| = 1・{e^{it} | 0 ≤ t ≤ 2π}・0 → 1 → i → 0・名前で定義した γ）の形で書いてください";
        let [vars_e, chains @ .., at] = args else { return Err(usage.into()) };
        let at = self.scalar(at)?;
        let Some(a) = self.constant_value(&at) else {
            return Err("回転数の点 a は、数かパラメータの式にしてください（ind_γ(a) の a）".into());
        };
        let Some(c) = self.complex_path(vars_e, chains)? else { return Err(usage.into()) };
        for p in &c.pieces {
            for e in [&p.gamma, &p.a, &p.b] {
                if let Ok(prog) = crate::eval::Program::compile_with(e, &[crate::contour::PATH_VAR], self.params) {
                    prog.used_params().iter().for_each(|p| note_param(p));
                }
            }
        }
        Ok(Expr::Num(crate::contour::winding(&c, a, self.params)? as f64))
    }

    fn region_integral(&mut self, args: &[Expr]) -> Result<Expr, String> {
        use crate::functions::Func;
        // 縁の曲がった領域の求積は、中身と条件の細い山を探さない
        let peaked = |e: &Expr| crate::claim::doubt::peaked(e, 1e2);
        let inside = |f: &crate::parser::Formula| {
            let found = std::cell::Cell::new(false);
            let _ = f.rewrite_exprs(&|e| {
                found.set(found.get() || peaked(e));
                None
            });
            found.get()
        };
        // 条件がどれも 1 つの変数だけ（箱）なら、1 変数ずつの積分が細い山を探す
        let tangled = args.iter().skip(1).rev().skip(1).any(|a| {
            let mut names = Vec::new();
            match a {
                Expr::Cond(f) => f.collect_vars(&mut names),
                a => a.collect_vars(&mut names),
            }
            names.iter().filter(|n| args[0].uses_var(n)).count() > 1
        });
        if tangled && args.iter().any(|a| peaked(a) || matches!(a, Expr::Cond(f) if inside(f))) {
            crate::claim::doubt::mark(crate::claim::doubt::Side::Loose, crate::claim::doubt::REGION);
        }
        let (Some(vars_e), Some(body)) = (args.first(), args.last()) else { return Err("内部エラー: 領域の積分の形".into()) };
        // 点が変数の組でなければ（媒介変数の式）、線積分・面積分・体積分。`; {vec}`・`; {d_s}` の印も、ここで取り出す
        let mut vec_mode = false;
        // `; {rev}`: 範囲の向きを逆にする（文書 11 の BD6。範囲の欄の「向きを逆にする」と、書き方 −S・−C）
        let mut rev = false;
        let mut diffs: Vec<String> = Vec::new();
        // `; {free}`: 端の 2 点だけを書いた線積分（文書 44）
        let mut free = false;
        // 弧長 |dz| の印 `{absd_z}`（複素数の経路だけ。文書 6 の Z1）
        let mut arc: Option<String> = None;
        // 別の z がある経路の、積分の文字（[`crate::contour::lettered`]）
        let mut inner: Option<String> = None;
        for a in &args[1..args.len() - 1] {
            let Expr::Op { op, .. } = a else { continue };
            let Some(m) = op.strip_prefix("mode:") else { continue };
            if m == "vec" {
                vec_mode = true;
            } else if m == "rev" {
                rev = !rev;
            } else if m == "free" {
                free = true;
            } else if m.starts_with("by_") {
                // 測度 μ を決めた図の ∫_A f dμ（文書 28 の 2.7）
                return crate::views::measure::over_region(self, args);
            } else if let Some(d) = m.strip_prefix("d_") {
                diffs.push(numbered_name(d));
            } else if let Some(d) = m.strip_prefix("absd_") {
                arc = Some(d.to_string());
            } else if let Some(d) = m.strip_prefix("inner_") {
                inner = Some(format!("#{d}"));
                diffs.push(crate::contour::COMPLEX_VAR.into());
            } else if let Some(d) = m.strip_prefix("absinner_") {
                inner = Some(format!("#{d}"));
                arc = Some(crate::contour::COMPLEX_VAR.into());
            } else {
                return Err(format!("; の後の {m} は使えません（{{vec}} か {{d_s}} のように書いてください）"));
            }
        }
        // 場の成分を先に決める積分: 端の点だけの線積分・F · n ds
        let field = match (vec_mode, free, diffs.as_slice()) {
            (true, true, _) => Some(self.path_free(if let Expr::Tuple(p) = vars_e { p.len() } else { 1 }, body)?),
            (true, false, [d]) if d == "n" => {
                diffs = vec!["r".into()];
                Some(self.across(body)?)
            }
            _ => None,
        };
        let body = field.as_ref().unwrap_or(body);
        // 平面の範囲の ∬_R |z|² dA の z は、x + iy（絶対値・共役・実部・虚部・偏角の中にだけ出てくるとき）
        let planar = matches!(vars_e, Expr::Tuple(v) if matches!(v.as_slice(), [Expr::Var(a), Expr::Var(b)] if a == "x" && b == "y"));
        let read = (planar && !vec_mode && matches!(diffs.iter().map(String::as_str).collect::<Vec<_>>().as_slice(), ["A"] | ["x", "y"] | ["y", "x"]))
            .then(|| {
                // 条件 |z| ≤ 1 の z も
                let put = |e: &Expr| match e {
                    Expr::Cond(f) => Expr::Cond(Box::new(f.rewrite_exprs(&|e| endpoints::plane_letter(e)))),
                    e => endpoints::plane_letter(e).unwrap_or_else(|| e.clone()),
                };
                (endpoints::plane_letter(body), args[1..args.len() - 1].iter().map(put).collect::<Vec<_>>())
            })
            .filter(|(b, a)| b.is_some() || a.as_slice() != &args[1..args.len() - 1]);
        if read.is_some() {
            add_note("z = x + iy と読みました");
        }
        let args: Vec<Expr> = match &read {
            Some((_, conds)) => std::iter::once(vars_e.clone()).chain(conds.iter().cloned()).chain([body.clone()]).collect(),
            None => args.to_vec(),
        };
        let args = args.as_slice();
        let body = read.as_ref().and_then(|r| r.0.as_ref()).unwrap_or(body);
        // 数直線の集合を決めた名前 A の ∫_A f dx（文書 28 の RL5。平面の範囲として読むと、いつも誤り）
        if let Some(v) = crate::views::measure::lebesgue::over_line(self, args) {
            return v;
        }
        let chains: Vec<Expr> = args[1..args.len() - 1].iter().filter(|a| !matches!(a, Expr::Op { op, .. } if op.starts_with("mode:"))).cloned().collect();
        let chains = self.polar_curve(vars_e, chains)?;
        // 複素積分 ∫_C f(z) dz（文書 6 の Z1）: d の文字が z だけで、経路が複素数の経路の書き方のどれかに当たるときだけ。
        // 当たらなければ今までの道（∭ … dz・P dz の z は 3 次元の座標のまま）
        let complex_mark = match (&arc, diffs.as_slice()) {
            (None, [d]) if !vec_mode => Some((d.clone(), false)),
            (Some(d), []) if !vec_mode => Some((d.clone(), true)),
            _ => None,
        };
        if let Some((zv, is_arc)) = complex_mark {
            if zv == crate::contour::COMPLEX_VAR {
                let turned = |c: crate::contour::Contour| if rev { c.reversed() } else { c };
                let zv = inner.unwrap_or(zv);
                if let Some(c) = self.lettered_path(vars_e, &chains, &zv)? {
                    return self.contour_integral(&turned(c), body, &zv, is_arc);
                }
                // 経路でない集合の名前（数直線の区間の和 C = [0, 1] ∪ [2, 3] など）: 名前の集合の点の上の積分
                if let (Expr::Var(name), true) = (vars_e, chains.is_empty()) {
                    if set_def(name).is_some() {
                        let point = |n: &[&str]| Expr::Tuple(n.iter().map(|v| Expr::Var((*v).to_string())).collect());
                        let here = Expr::Cond(Box::new(crate::parser::Formula::In(point(&["x", "y"]), crate::parser::SetE::Named(name.clone()))));
                        // d の文字は、数直線の座標 x に
                        let body = body.substitute(&|v: &str| (v == zv).then(|| Expr::Var("x".into())));
                        let marks = rev.then(|| Expr::Op { op: "mode:rev".into(), args: Vec::new() });
                        let d = Expr::Op { op: format!("mode:{}", if is_arc { "absd_x" } else { "d_x" }), args: Vec::new() };
                        let args: Vec<Expr> = [point(&["x", "y"]), here, d].into_iter().chain(marks).chain([body]).collect();
                        return self.region_integral(&args);
                    }
                }
                // 平面の曲線 x² + y² = 1 の上の f(z) dz: z = x + iy。z の出てこない等式 1 つだけの範囲は、空間では曲面なので、
                // dz の積分としてはほかの読みが無い
                let coords = matches!(vars_e, Expr::Tuple(v) if v.len() >= 2 && ["x", "y"].iter().zip(v).all(|(n, e)| matches!(e, Expr::Var(w) if w == n)));
                let eqs = chains.iter().filter(|c| matches!(c, Expr::Op { op, .. } if op == "rel:=")).count();
                if coords && eqs == 1 && !chains.iter().any(|c| c.uses_var(crate::contour::COMPLEX_VAR)) {
                    if let Some(c) = self.level_path(&chains)? {
                        add_note("z = x + iy と読みました");
                        return self.contour_integral(&turned(c), body, &zv, is_arc);
                    }
                }
            }
        }
        if arc.is_some() {
            return Err("|dz| は、複素数の経路（|z| = 1・{e^{it} | 0 ≤ t ≤ 2π}・0 → 1 + i など）の上の積分で使えます".into());
        }
        let plain_vars = |e: &Expr| -> bool {
            let names: Vec<&String> = match e {
                Expr::Var(v) => vec![v],
                Expr::Tuple(items) => items.iter().filter_map(|i| if let Expr::Var(v) = i { Some(v) } else { None }).collect(),
                _ => return false,
            };
            let n = if let Expr::Tuple(items) = e { items.len() } else { 1 };
            names.len() == n && (1..names.len()).all(|i| !names[..i].contains(&names[i]))
        };
        // 条件が名前の集合の所属 `(x, y) ∈ C` だけで、C が曲線・曲面（シートの行の C: x² + y² = 1・C = ⦃(cos t, sin t) ∣ …⦄）なら、
        // 定義の点と条件の範囲にする（範囲の欄が空の ∮_C。2026-12-09 の AB2c の Q10）
        if let Some((point, conds)) = named_region(vars_e, &chains, &plain_vars)? {
            let marks = args[1..args.len() - 1].iter().filter(|a| matches!(a, Expr::Op { op, .. } if op.starts_with("mode:"))).cloned();
            let args: Vec<Expr> = std::iter::once(point).chain(conds).chain(marks).chain(std::iter::once(body.clone())).collect();
            return self.region_integral(&args);
        }
        // 条件が「点 ∈ ∂（集合）」だけなら、集合の境界の上の積分（文書 11 の BD5・BD6）
        if let Some(e) = self.boundary_integral(vars_e, &chains, vec_mode, &diffs, body, rev)? {
            return Ok(e);
        }
        const XYZ: [&str; 3] = ["x", "y", "z"];
        if vec_mode || !plain_vars(vars_e) {
            let coords: Vec<String> = XYZ.iter().map(|c| c.to_string()).collect();
            return self.parametric_integral(vars_e, &chains, vec_mode, &diffs, None, &coords, body, rev);
        }
        // 変数の組 (x, y, z) の範囲: 等式の条件（y = x², x = y = z）があれば、解いて曲線・曲面の積分にする。
        // 無ければ、積分の d の文字が範囲の次元と合うかだけ確かめて、今までの重積分
        let names: Vec<String> = match vars_e {
            Expr::Var(v) => vec![v.clone()],
            Expr::Tuple(items) => items.iter().filter_map(|i| if let Expr::Var(v) = i { Some(v.clone()) } else { None }).collect(),
            _ => Vec::new(),
        };
        if !split_equalities(&chains).0.is_empty() {
            return self.parametric_integral(vars_e, &chains, false, &diffs, Some(names.clone()), &names, body, rev);
        }
        // 平面の領域・立体の上の重積分は、向きに依らない
        if rev {
            add_note(UNORIENTED_NOTE);
        }
        if !diffs.is_empty() {
            match self.measure_of(names.len(), names.len(), &diffs, false, &names, &names)? {
                Measure::Natural | Measure::Plain => {}
                _ => return Err("内部エラー: 領域の積分の測度".into()),
            }
        }
        let args: Vec<Expr> = std::iter::once(vars_e.clone()).chain(chains).chain(std::iter::once(body.clone())).collect();
        let args = args.as_slice();
        let vars: Vec<String> = match vars_e {
            Expr::Var(v) => vec![v.clone()],
            Expr::Tuple(items) => items
                .iter()
                .map(|e| match e {
                    Expr::Var(v) => Ok(v.clone()),
                    _ => Err("積分する領域の点は、(x, y) のように変数の組で書いてください".to_string()),
                })
                .collect::<Result<_, _>>()?,
            _ => return Err("積分する領域の点は、(x, y) のように変数の組で書いてください".into()),
        };
        if let Some(e) = self.complex_region(&vars, args)? {
            return Ok(e);
        }
        if vars.len() > 3 {
            let pairs = self.condition_pairs(&vars, &args[1..args.len() - 1])?;
            return self.many_region(&vars, &pairs, body);
        }
        // 条件を「左 関係 右」の組に分ける（関係は '<' か '≤'。'>'・'≥' は左右を入れ替える）
        let pairs = self.condition_pairs(&vars, &args[1..args.len() - 1])?;
        // 順番（外側から内側）ごとに、範囲に使える組を内側の変数から順に割り当てる
        let is_var = |e: &Expr, v: &str| matches!(e, Expr::Var(n) if n == v);
        let mut best: Option<(Vec<String>, Vec<(Vec<Expr>, Vec<Expr>)>, Vec<usize>)> = None;
        // 一番外側の変数の端だけが書かれていない領域（x² ≤ y ≤ x・x > 2, 0 < y < 1/x²）: 端を ±∞ にした順番
        let mut open: Option<(Vec<String>, Vec<(Vec<Expr>, Vec<Expr>)>)> = None;
        for order in permutations(&vars) {
            let mut used = vec![false; pairs.len()];
            let mut bounds: Vec<(Vec<Expr>, Vec<Expr>)> = vec![(Vec::new(), Vec::new()); order.len()];
            // 内側の変数の範囲「下の端 ≤ 上の端」から決まる、外側の変数の条件（1 ≤ x ≤ y なら 1 ≤ y）。
            // 外側の変数に範囲の端が書かれていないとき（1 ≤ x ≤ y, y ≤ 3 の y の下の端）だけ使う
            let mut implied: Vec<(Expr, Expr)> = Vec::new();
            for i in (0..order.len()).rev() {
                let v = &order[i];
                let inner = &order[i..];
                // 反対側が v と内側の変数を使わない
                let free = |e: &Expr| !inner.iter().any(|w| e.uses_var(w));
                for (k, (l, _, r)) in pairs.iter().enumerate() {
                    if used[k] {
                        continue;
                    }
                    if is_var(r, v) && free(l) {
                        bounds[i].0.push(l.clone());
                        used[k] = true;
                    } else if is_var(l, v) && free(r) {
                        bounds[i].1.push(r.clone());
                        used[k] = true;
                    }
                }
                if bounds[i].0.is_empty() {
                    bounds[i].0.extend(implied.iter().filter(|(l, r)| is_var(r, v) && free(l)).map(|(l, _)| l.clone()));
                }
                if bounds[i].1.is_empty() {
                    bounds[i].1.extend(implied.iter().filter(|(l, r)| is_var(l, v) && free(r)).map(|(_, r)| r.clone()));
                }
                for lo in &bounds[i].0 {
                    for hi in &bounds[i].1 {
                        implied.push((lo.clone(), hi.clone()));
                    }
                }
            }
            if bounds.iter().any(|(lo, hi)| lo.is_empty() || hi.is_empty()) {
                if open.is_none() && used.iter().all(|u| *u) && bounds[1..].iter().all(|(lo, hi)| !lo.is_empty() && !hi.is_empty()) {
                    let ends = &mut bounds[0];
                    for (end, r) in [(&mut ends.0, f64::NEG_INFINITY), (&mut ends.1, f64::INFINITY)] {
                        if end.is_empty() {
                            end.push(Expr::Num(r));
                        }
                    }
                    open = Some((order, bounds));
                }
                continue;
            }
            let rest: Vec<usize> = (0..pairs.len()).filter(|&k| !used[k]).collect();
            if best.as_ref().is_none_or(|b| rest.len() < b.2.len()) {
                best = Some((order, bounds, rest));
            }
        }
        // 積分しない文字の残る条件（∫_{x²+y²+w²≤4} 1 dw・∫_{x²≤w≤x} w dw）は、残る文字の式に（mi1）。範囲が空になる所は 0
        if let Some(e) = self.marginal(&vars, &pairs, body)? {
            return Ok(e);
        }
        let Some((order, bounds, rest)) = best else {
            // 変数ごとの範囲が無くても、条件が 1 次式の範囲（−1 ≤ x + y ≤ 1, 0 ≤ x − y ≤ 1）なら、変数変換で累次積分にする
            if let Some(e) = self.linear_change(&vars, &pairs, body)? {
                return Ok(e);
            }
            if let Some((order, mut bounds)) = open {
                self.narrow_outer(&order, &mut bounds);
                let ends = [&bounds[0].0[0], &bounds[0].1[0]].map(|e| e.infinity_sign().is_none());
                let nested = self.nested_integral(&order, &bounds, body.clone());
                // 外側の端が決まった（x² ≤ y ≤ x + 2 の −1 ≤ x ≤ 2）
                if ends == [true, true] {
                    return nested;
                }
                let far = self.reaches_far(&order, &bounds);
                return self.open_region(&vars, &pairs, body, nested, far);
            }
            // 角のある領域 |x| + |y| ≤ 1 は、角の所で分けて
            if thin_regions::has_sides(&pairs) {
                if let Some(e) = self.thin_region(&vars, &pairs, body) {
                    return Ok(e);
                }
            }
            // 累次積分の形に書けない領域（x² + y² ≤ 1）: 領域の境目を数値で探して、点を置く
            match self.general_region(&vars, &pairs, body) {
                Ok(Some(e)) => return Ok(e),
                Ok(None) => {}
                // 重ならない集合の A ∩ B の上は 0。条件で書いた 1 つの集合が空のときは、書き間違いかもしれないので誤りのまま
                Err(_) if args[1..args.len() - 1].iter().any(|a| matches!(a, Expr::Cond(f) if overlaps(f, 0))) && self.is_empty_region(&vars, &pairs) => return Ok(Expr::Num(0.0)),
                // 格子の点に当たらない小さな領域
                Err(e) if e == crate::region::NOT_FOUND => return self.thin_region(&vars, &pairs, body).ok_or(e),
                Err(e) => return Err(e),
            }
            return Err(format!(
                "積分する領域は、それぞれの変数の範囲を書いてください（例: 0 ≤ {0} ≤ 1, 0 ≤ {1} ≤ {0}）",
                vars[0],
                vars.get(1).cloned().unwrap_or_else(|| "y".into())
            ));
        };
        // 範囲の形にならない条件: 条件の外で 0 になる因子を掛ける（近似）
        let mut f = body.clone();
        if !rest.is_empty() {
            // 境目が 2 次までの平面の領域は、交わる所で分けて（細い帯・小さな円板を格子で探すと、見落とす）
            if let Some(e) = self.thin_region(&vars, &pairs, body) {
                return Ok(e);
            }
            // 境目を数値で探せる領域なら、そうする（条件の外を 0 にする近似より、ずっと正確）
            if let Ok(Some(e)) = self.general_region(&vars, &pairs, body) {
                return Ok(e);
            }
            APPROX.with(|a| *a.borrow_mut() = true);
            let mut piece = vec![Expr::Num(rest.len() as f64), Expr::Num(0.0)];
            let mut strict: u64 = 0;
            for (j, &k) in rest.iter().enumerate() {
                let (l, s, r) = &pairs[k];
                if *s {
                    strict |= 1 << j;
                }
                piece.push(Expr::Bin(BinOp::Sub, Box::new(r.clone()), Box::new(l.clone())));
            }
            piece[1] = Expr::Num(strict as f64);
            piece.extend([Expr::Num(1.0), Expr::Num(0.0), Expr::Num(0.0), Expr::Num(0.0)]);
            f = Expr::Bin(BinOp::Mul, Box::new(f), Box::new(Expr::Call(Func::Piece, piece)));
        }
        let mut bounds = bounds;
        self.narrow_outer(&order, &mut bounds);
        let missed = (!rest.is_empty()).then(|| f.clone());
        let found = self.nested_integral(&order, &bounds, f);
        // 条件の内側に標本が 1 つも入らなかった 0 は、値ではない
        if let (Ok(Expr::Num(v)), Some(Expr::Bin(_, _, inside))) = (&found, missed) {
            if *v == 0.0 && matches!(self.nested_integral(&order, &bounds, *inside), Ok(Expr::Num(a)) if a == 0.0) && !self.is_empty_region(&vars, &pairs) {
                return Err(crate::region::NOT_FOUND.into());
            }
        }
        found
    }

    /// 中身の値が複素数の、領域の上の積分 $\int_D(u+iv)\,dA=\int_Du\,dA+i\int_Dv\,dA$。適応型の積分は実数の中身だけなので、分けないと
    /// 計算の回数を使い切ってから、置いた点の和（近似。1〜3 秒）になった。中身が i を使わない・ほかの座標を使うなら None
    fn complex_region(&mut self, vars: &[String], args: &[Expr]) -> Result<Option<Expr>, String> {
        let Some((body, ranges)) = args.split_last() else { return Ok(None) };
        self.int_depth += vars.len();
        let scalar = self.scalar(body).ok();
        self.int_depth -= vars.len();
        let Some(g) = scalar else { return Ok(None) };
        let names: Vec<&str> = vars.iter().map(String::as_str).collect();
        let split = matches!(g, Expr::Call(Func::Re | Func::Im, _));
        if split || !crate::parser::uses_i(&g) || crate::eval::Program::compile_with(&g, &names, self.params).is_err() {
            return Ok(None);
        }
        let mut part = |f: Func| {
            let args: Vec<Expr> = ranges.iter().cloned().chain([Expr::Call(f, vec![g.clone()])]).collect();
            self.region_integral(&args)
        };
        let (re, im) = (part(Func::Re)?, part(Func::Im)?);
        Ok(Some(match im {
            Expr::Num(v) if v == 0.0 => re,
            im => crate::diff::add(re, crate::diff::mul(im, Expr::Const(crate::parser::Constant::I))),
        }))
    }

    /// 限りなく広がるかもしれない領域の積分。`nested` は、外側の端を ±∞ にした累次積分。
    /// 点を探して置く道（[`Self::general_region`]）は、細く長い裾（x > 2, 0 < y < 1/(x ln x)。面積は ∞）を途中で切って、有限の値を出すことがある。
    /// 遠くまで中身がある（`far`）なら 2 つを比べて、合わなければ累次積分の答え（発散・確かめられないの知らせも）にする
    fn open_region(&mut self, vars: &[String], pairs: &[(Expr, bool, Expr)], body: &Expr, nested: Result<Expr, String>, far: bool) -> Result<Expr, String> {
        let found = self.general_region(vars, pairs, body);
        let real = |e: &Expr| self.constant_value(e).filter(|v| v.im == 0.0 && v.re.is_finite()).map(|v| v.re);
        match (found, nested) {
            (Ok(Some(e)), Ok(n)) => match (real(&e), real(&n)) {
                (Some(a), Some(b)) if far && (a - b).abs() > 1e-6 * (1.0 + b.abs()) => Ok(n),
                _ => Ok(e),
            },
            (Ok(Some(_)), Err(why)) if far && (why.contains("収束しない") || why.contains("確かめられません")) => Err(why),
            (Ok(Some(e)), Err(_)) => Ok(e),
            (Ok(None) | Err(_), Ok(n)) => Ok(n),
            (Err(e), Err(_)) | (Ok(None), Err(e)) => Err(e),
        }
    }

    /// 平面の領域が、外側の変数のとても遠い所（10²〜10⁶ の標本）にも中身を持つか
    fn reaches_far(&self, order: &[String], bounds: &[(Vec<Expr>, Vec<Expr>)]) -> bool {
        let [v, _] = order else { return false };
        let ends = |es: &[Expr]| es.iter().map(|e| crate::eval::Program::compile_with(e, &[v.as_str()], self.params).ok()).collect::<Option<Vec<_>>>();
        let (Some(lows), Some(highs)) = (ends(&bounds[1].0), ends(&bounds[1].1)) else { return false };
        let at: Vec<f64> = (0..240).map(|i| 10f64.powf(2.0 + 4.0 * (f64::from(i / 2) + 0.37) / 120.0) * if i % 2 == 0 { 1.0 } else { -1.0 }).collect();
        let values = |ps: &[crate::eval::Program], pick: fn(f64, f64) -> f64, from: f64| {
            let mut all = vec![from; at.len()];
            for p in ps {
                let mut out = vec![0.0; at.len()];
                p.eval_batch_real(&[&at], &mut out);
                all.iter_mut().zip(&out).for_each(|(a, o)| *a = if o.is_nan() { f64::NAN } else { pick(*a, *o) });
            }
            all
        };
        let (lo, hi) = (values(&lows, f64::max, f64::NEG_INFINITY), values(&highs, f64::min, f64::INFINITY));
        let within = |x: f64| [(&bounds[0].0, 1.0), (&bounds[0].1, -1.0)].iter().all(|(es, s)| es.iter().all(|e| self.constant_value(e).is_none_or(|c| (x - c.re) * s >= 0.0)));
        at.iter().zip(lo.iter().zip(&hi)).any(|(x, (l, h))| l < h && within(*x))
    }

    /// 変数の順番（外側から）と端の候補から、累次積分を作る
    fn nested_integral(&mut self, order: &[String], bounds: &[(Vec<Expr>, Vec<Expr>)], mut f: Expr) -> Result<Expr, String> {
        // 内側から積分で包む。下の端は max、上の端は min
        let fold = |es: &[Expr], g: Func| {
            es[1..].iter().fold(es[0].clone(), |acc, e| Expr::Call(g, vec![acc, e.clone()]))
        };
        for (v, (lo, hi)) in order.iter().zip(bounds).rev() {
            let (lo, mut hi) = (fold(lo, Func::Max), fold(hi, Func::Min));
            // 端が外側の変数の式なら、下の端 > 上の端になる所（0 ≤ y ≤ sin x の sin x < 0 の所）は空。逆向きの積分（負の値）にしない
            if order.iter().any(|w| lo.uses_var(w) || hi.uses_var(w)) {
                hi = Expr::Call(Func::Max, vec![lo.clone(), hi]);
            } else if let (Some(a), Some(b)) = (self.constant_value(&lo), self.constant_value(&hi)) {
                // 端が数（とパラメータ）で、下の端 > 上の端なら、集合は空（{y | 2 ≤ y ≤ 1} の積分は 0。逆向きの積分 −∫_1^2 にしない）。
                // 2 重積分の薄切り（文書 12 の IV7）の断面 {y | x₀² ≤ y ≤ x₀} が x₀ > 1 で空になる所。端の式は変えない（厳密な値の道のため）
                if a.im == 0.0 && b.im == 0.0 && a.re > b.re {
                    hi = lo.clone();
                }
            }
            f = Expr::Binder { op: "int".into(), var: v.clone(), args: vec![lo, hi], body: Box::new(f) };
        }
        self.scalar(&f)
    }

    /// 累次積分の一番外側の変数の範囲（数）を、内側の範囲「下の端 ≤ 上の端」が成り立つ所まで狭める。
    /// −100 ≤ x ≤ 100, x² ≤ y ≤ x は 0 ≤ x ≤ 1 だけで中身があり、そのままだと外側の求積の点が全部外れて 0 になる。
    /// 端の差が外側の変数の 1 次式か、2 次の係数が負の 2 次式のときだけ（ほかは今までどおり）
    fn narrow_outer(&self, order: &[String], bounds: &mut [(Vec<Expr>, Vec<Expr>)]) {
        let v = order[0].as_str();
        let real = |e: &Expr| self.constant_value(e).filter(|c| c.im == 0.0 && !c.re.is_nan()).map(|c| c.re);
        let all = |es: &[Expr]| es.iter().map(real).collect::<Option<Vec<f64>>>();
        let (Some(lows), Some(highs)) = (all(&bounds[0].0), all(&bounds[0].1)) else { return };
        let (a, b) = (lows.into_iter().fold(f64::NEG_INFINITY, f64::max), highs.into_iter().fold(f64::INFINITY, f64::min));
        let (mut lo, mut hi) = (a, b);
        let only_outer = |e: &Expr| !order[1..].iter().any(|w| e.uses_var(w));
        for (l, h) in bounds[1..].iter().flat_map(|(ls, hs)| ls.iter().flat_map(move |l| hs.iter().map(move |h| (l, h)))) {
            if !(only_outer(l) && only_outer(h) && (l.uses_var(v) || h.uses_var(v))) {
                continue;
            }
            let Some((_, _, c, Some(p), Some(q))) = self.as_quadratic(&crate::diff::sub(h.clone(), l.clone()), v, &[v]) else { continue };
            let Some(r) = real(&c) else { continue };
            // p v² + q v + r ≥ 0
            if p < 0.0 {
                let disc = q * q - 4.0 * p * r;
                if disc >= 0.0 {
                    // 桁落ちしない根の公式
                    let t = -0.5 * (q + disc.sqrt().copysign(q));
                    let (r1, r2) = (t / p, if t == 0.0 { 0.0 } else { r / t });
                    lo = lo.max(r1.min(r2));
                    hi = hi.min(r1.max(r2));
                }
            } else if p == 0.0 && q > 0.0 {
                lo = lo.max(-r / q);
            } else if p == 0.0 && q < 0.0 {
                hi = hi.min(-r / q);
            }
        }
        if lo < hi && lo > a {
            bounds[0].0 = vec![Expr::Num(lo)];
        }
        if lo < hi && hi < b {
            bounds[0].1 = vec![Expr::Num(hi)];
        }
    }

    /// 累次積分の形に書けない領域の上の積分（`region.rs`）。条件が積分の変数とパラメータだけの式でなければ None
    /// （領域がほかの座標で変わるときは、点を置く場所を前もって決められない）。結果は Σ 重み · 中身(点)
    /// g を v の 2 次以下の式と見たときの係数（`solve.rs`）
    fn as_quadratic(&self, g: &Expr, v: &str, names: &[&str]) -> Option<Quadratic> {
        crate::solve::quadratic(g, v, names, self.params)
    }

    /// 球殻 $a^2\le x^2+y^2+z^2\le b^2$（$a>0$）の上の積分を、球座標の累次積分で。中身に折れる・跳ぶ関数があるとき、条件が距離だけでないときは None
    fn shell(&mut self, vars: &[String], pairs: &[(Expr, bool, Expr)], body: &Expr) -> Option<Expr> {
        use crate::diff::{mul, sub};
        use crate::functions::Func;
        let [x, y, z] = vars else { return None };
        let names = [x.as_str(), y.as_str(), z.as_str()];
        // 条件 r − l = c − k (x² + y² + z²)
        let (mut inner, mut outer) = (0.0f64, f64::INFINITY);
        // 名前の集合 (x, y, z) ∈ M の条件は、min でまとめた 1 本で届く
        fn parts(e: &Expr, out: &mut Vec<Expr>) {
            match e {
                Expr::Call(Func::Min, v) => v.iter().for_each(|e| parts(e, out)),
                e => out.push(e.clone()),
            }
        }
        let mut conditions = Vec::new();
        for (l, _, r) in pairs {
            if *l == Expr::Num(0.0) { parts(r, &mut conditions) } else { conditions.push(sub(r.clone(), l.clone())) }
        }
        for mut g in conditions {
            let mut k = None;
            for v in names {
                let (_, _, c, Some(p), Some(q)) = crate::solve::quadratic(&g, v, &names, self.params)? else { return None };
                if q.abs() > 1e-14 || p == 0.0 || k.is_some_and(|k: f64| (k - p).abs() > 1e-12 * p.abs()) {
                    return None;
                }
                k = Some(p);
                g = c;
            }
            let (c, k) = (self.constant_value(&g).filter(|c| c.im == 0.0)?.re, k?);
            let square = -c / k;
            if k > 0.0 { inner = inner.max(square) } else { outer = outer.min(square) }
        }
        if !(inner > 0.0 && outer.is_finite() && inner < outer) {
            return None;
        }
        let rough = std::cell::Cell::new(false);
        body.rewrite(&|e| {
            let plain = |f: &Func| matches!(f, Func::Sin | Func::Cos | Func::Exp | Func::Sqrt | Func::Ln | Func::Sinh | Func::Cosh | Func::Tanh | Func::Atan);
            rough.set(rough.get() || matches!(e, Expr::Call(f, _) if !plain(f)));
            None
        });
        if rough.get() {
            return None;
        }
        let var = |n: &str| Expr::Var(n.into());
        let call = |f: Func, n: &str| Expr::Call(f, vec![var(n)]);
        let (r, p, t) = ("#ρ", "#φ", "#θ");
        let flat = mul(var(r), call(Func::Sin, p));
        let at = [mul(flat.clone(), call(Func::Cos, t)), mul(flat.clone(), call(Func::Sin, t)), mul(var(r), call(Func::Cos, p))];
        let f = body.substitute(&|v: &str| names.iter().position(|n| *n == v).map(|k| at[k].clone()));
        let f = mul(f, mul(var(r), flat));
        let ends = |a: f64, b: f64| (vec![Expr::Num(a)], vec![Expr::Num(b)]);
        let order = [t, p, r].map(String::from);
        let bounds = [ends(0.0, std::f64::consts::TAU), ends(0.0, std::f64::consts::PI), ends(inner.sqrt(), outer.sqrt())];
        let value = self.nested_integral(&order, &bounds, f).ok()?;
        self.constant_value(&value).is_some_and(|v| v.re.is_finite()).then_some(value)
    }

    /// 3 重積分の領域で、ある変数 v の条件が全部「v の範囲」に直せるとき（v について 2 次以下の不等式で、v² の係数が負の数か 0）、
    /// v の積分を内側の 1 次元の積分 $\int_{\max_i l_i}^{\min_j h_j} f\,dv$ にし、残り 2 変数の領域（v を含まない条件と、
    /// 2 次式の判別式 ≥ 0、すべての l_i ≤ h_j）の上で 2 重の領域の積分（`region.rs`）にする。
    /// 球 x² + y² + z² ≤ 1 は −√(1 − x² − y²) ≤ z ≤ √(1 − x² − y²) と円板に、2 本の円柱 x² + z² ≤ 1, y² + z² ≤ 1 は
    /// z の範囲と正方形になる。3 次元の切り口を探すより、ずっと速く正確（2 次元の切り口だけ探せばよい）。直せなければ None
    fn reduced_region(&mut self, vars: &[String], pairs: &[(Expr, bool, Expr)], f: &crate::eval::Program, budget: &crate::quad::Budget) -> Option<f64> {
        use crate::diff::{add, div, mul, sub};
        use crate::eval::Program;
        use num_complex::Complex64 as C;
        let names: Vec<&str> = vars.iter().map(|s| s.as_str()).collect();
        'var: for k in (0..3).rev() {
            let v = vars[k].as_str();
            let outer: Vec<String> = vars.iter().enumerate().filter(|(i, _)| *i != k).map(|(_, s)| s.clone()).collect();
            let (mut lows, mut highs, mut rest) = (Vec::new(), Vec::new(), Vec::new());
            // v² の係数が正の条件（球殻の内側の球の外 x² + y² + z² ≥ 25）の、抜ける区間 (r₁, r₂) と判別式。1 つまで
            let mut hole: Option<(Expr, Expr, Expr)> = None;
            for (l, s, r) in pairs {
                if !l.uses_var(v) && !r.uses_var(v) {
                    rest.push((l.clone(), *s, r.clone()));
                    continue;
                }
                let g = sub(r.clone(), l.clone()); // g ≥ 0
                // 1. v の 2 次以下の式なら、根の公式で
                let quadratic = match self.as_quadratic(&g, v, &names) {
                    Some((_, b, c, Some(av), b_const)) => {
                        // 1 次式（a = 0）は、丸め誤差で a が 0 にならないこともあるので幅を持たせる
                        let av = if av.abs() <= 1e-12 { 0.0 } else { av };
                        if av < 0.0 {
                            // a v² + b v + c ≥ 0（a < 0）: 2 つの根の間。判別式が負なら空
                            let disc = sub(mul(b.clone(), b.clone()), mul(Expr::Num(4.0 * av), c));
                            let root = Expr::Call(crate::functions::Func::Sqrt, vec![disc.clone()]);
                            let two_a = Expr::Num(2.0 * av);
                            lows.push(div(add(Expr::Neg(Box::new(b.clone())), root.clone()), two_a.clone()));
                            highs.push(div(sub(Expr::Neg(Box::new(b)), root), two_a));
                            rest.push((Expr::Num(0.0), false, disc));
                            true
                        } else if av == 0.0 {
                            match b_const {
                                Some(bv) if bv > 0.0 => lows.push(div(Expr::Neg(Box::new(c)), Expr::Num(bv))),
                                Some(bv) if bv < 0.0 => highs.push(div(Expr::Neg(Box::new(c)), Expr::Num(bv))),
                                Some(_) => rest.push((Expr::Num(0.0), false, c)),
                                None => {}
                            }
                            b_const.is_some()
                        } else if hole.is_none() {
                            // a v² + b v + c ≥ 0（a > 0）: 2 つの根の外側。判別式が正の所では区間 (r₁, r₂) が抜け、負の所では抜けない。
                            // 外側の 2 変数の領域を、判別式の符号で 2 つに分けて積分する（下の `pieces`）
                            let disc = sub(mul(b.clone(), b.clone()), mul(Expr::Num(4.0 * av), c));
                            let root = Expr::Call(crate::functions::Func::Sqrt, vec![disc.clone()]);
                            let two_a = Expr::Num(2.0 * av);
                            let r1 = div(sub(Expr::Neg(Box::new(b.clone())), root.clone()), two_a.clone());
                            let r2 = div(add(Expr::Neg(Box::new(b)), root), two_a);
                            hole = Some((r1, r2, disc));
                            true
                        } else {
                            false // 2 つ目の抜ける区間（区間の数が 3 つ以上になりうる）
                        }
                    }
                    _ => false,
                };
                // 2. v が 1 か所にしか出てこなければ、孤立法で（√x + √y + √z ≤ 1・|x| + |y| + |z| ≤ 1）
                if !quadratic {
                    let Some((lo, hi, conds)) = isolate(&g, v) else { continue 'var };
                    lows.extend(lo);
                    highs.extend(hi);
                    rest.extend(conds.into_iter().map(|c| (Expr::Num(0.0), false, c)));
                }
            }
            for lo in &lows {
                for hi in &highs {
                    rest.push((lo.clone(), false, hi.clone()));
                }
            }
            let onames: Vec<&str> = outer.iter().map(|s| s.as_str()).collect();
            let compile = |es: &[Expr]| es.iter().map(|e| Program::compile_with(e, &onames, self.params).ok()).collect::<Option<Vec<_>>>();
            let (Some(low_p), Some(high_p)) = (compile(&lows), compile(&highs)) else { continue };
            let hole_p = match &hole {
                Some((r1, r2, _)) => match (compile(std::slice::from_ref(r1)), compile(std::slice::from_ref(r2))) {
                    (Some(a), Some(b)) => Some((a, b)),
                    _ => continue,
                },
                None => None,
            };
            // 抜ける区間があれば、外側の領域を「判別式 ≤ 0（抜けない）」と「判別式 ≥ 0（抜ける）」に分ける
            let regions = match &hole {
                None => vec![rest.clone()],
                Some((_, _, disc)) => {
                    let mut whole = rest.clone();
                    whole.push((disc.clone(), false, Expr::Num(0.0)));
                    let mut holed = rest.clone();
                    holed.push((Expr::Num(0.0), false, disc.clone()));
                    vec![whole, holed]
                }
            };
            let mut pieces = Vec::new();
            for r in &regions {
                let Some(pk) = self.region_programs(&outer, r) else { continue 'var };
                pieces.push(pk);
            }
            // 中身が定数（体積など）なら、内側の積分は (上の端 − 下の端) · 定数。定数かは式で決める（積分の変数を 1 つも使わない）。
            // 点の値で決めると、区分的な式（max(r², 25)・⌊r²/30⌋）が試した点でたまたま同じ値のとき定数とみなしてしまう（#305）
            let fconst = if (0..3).any(|i| f.uses_var_index(i)) {
                None
            } else {
                let mut out = [C::new(0.0, 0.0)];
                let zero = [0.0];
                f.eval_batch(&[&zero[..], &zero[..], &zero[..]], &mut out);
                (out[0].im == 0.0 && out[0].re.is_finite()).then_some(out[0].re)
            };
            // 範囲の端の式を、点の並びにまとめて計算する（1 点ずつ計算すると、呼び出しの手間が計算より大きい）
            let ends = |progs: &[Program], inputs: &[&[f64]], init: f64, pick: fn(f64, f64) -> f64| -> Vec<f64> {
                let len = inputs[0].len();
                let mut acc = vec![init; len];
                let mut vals = vec![C::new(0.0, 0.0); len];
                for p in progs {
                    p.eval_batch(inputs, &mut vals);
                    for (a, v) in acc.iter_mut().zip(&vals) {
                        *a = pick(*a, crate::eval::as_real(*v));
                    }
                }
                acc
            };
            // 外側の点ごとの、v の積分。`holed` なら区間 (r₁, r₂) を抜く
            let integrand = |inputs: &[&[f64]], out: &mut [f64], holed: bool| {
                let los = ends(&low_p, inputs, f64::NEG_INFINITY, f64::max);
                let his = ends(&high_p, inputs, f64::INFINITY, f64::min);
                let gap = match (&hole_p, holed) {
                    (Some((a, b)), true) => Some((ends(a, inputs, f64::NAN, |_, v| v), ends(b, inputs, f64::NAN, |_, v| v))),
                    _ => None,
                };
                for (j, o) in out.iter_mut().enumerate() {
                    let pt = [inputs[0][j], inputs[1][j]];
                    let (lo, hi) = (los[j], his[j]);
                    if hi <= lo || hi.is_nan() || lo.is_nan() {
                        *o = 0.0;
                        continue;
                    }
                    // 区間 [lo, hi] から (r₁, r₂) を抜いた残り（判別式が丸めで負になった所は抜かない）
                    let spans = match &gap {
                        Some((r1, r2)) if r1[j] <= r2[j] => [(lo, hi.min(r1[j])), (lo.max(r2[j]), hi)],
                        _ => [(lo, hi), (0.0, 0.0)],
                    };
                    if let Some(c) = fconst {
                        *o = spans.iter().filter(|(a, b)| b > a).map(|(a, b)| c * (b - a)).sum();
                        continue;
                    }
                    let mut g = |ts: &[f64], vals: &mut [f64]| {
                        let cols: Vec<Vec<f64>> = (0..3)
                            .map(|i| if i == k { ts.to_vec() } else { vec![pt[if i < k { i } else { i - 1 }]; ts.len()] })
                            .collect();
                        let ins: Vec<&[f64]> = cols.iter().map(|c| c.as_slice()).collect();
                        let mut res = vec![C::new(0.0, 0.0); ts.len()];
                        f.eval_batch(&ins, &mut res);
                        for (o, r) in vals.iter_mut().zip(&res) {
                            *o = crate::eval::as_real(*r);
                        }
                    };
                    let tol = crate::quad::Tol { rel: 1e-11, panels: 100, ends: true };
                    *o = spans.iter().filter(|(a, b)| b > a).map(|&(a, b)| crate::quad::integrate(&mut g, a, b, tol, budget)).sum();
                }
            };
            if hole.is_none() {
                let (progs, known) = pieces.pop()?;
                return crate::region::integrate(progs, 2, &known, &|i: &[&[f64]], o: &mut [f64]| integrand(i, o, false), budget);
            }
            // 2 つの部分の和。格子の点が 1 つも入らない部分（判別式がいつも正・いつも負）は 0。両方とも入らなければ、今までの道に任せる
            let mut total = 0.0;
            let mut found = false;
            for ((progs, known), holed) in pieces.into_iter().zip([false, true]) {
                match crate::region::integrate_in(progs, 2, &known, Vec::new(), 1.0, 0, &|i: &[&[f64]], o: &mut [f64]| integrand(i, o, holed), budget) {
                    Err(()) => {}
                    Ok(Some((v, true))) => {
                        total += v;
                        found = true;
                    }
                    _ => return None,
                }
            }
            return found.then_some(total);
        }
        None
    }

    /// 条件の組（左 ≤ 右）を、領域の条件の式（右 − 左 ≥ 0）と、数で書かれた変数ごとの端にする。式にできなければ None
    fn region_programs(&mut self, vars: &[String], pairs: &[(Expr, bool, Expr)]) -> Option<RegionPrograms> {
        let names: Vec<&str> = vars.iter().map(|v| v.as_str()).collect();
        let free = |e: &Expr| !vars.iter().any(|v| e.uses_var(v));
        let mut progs = Vec::new();
        let mut known: Vec<(Option<f64>, Option<f64>)> = vec![(None, None); vars.len()];
        for (l, _, r) in pairs {
            let g = Expr::Bin(BinOp::Sub, Box::new(r.clone()), Box::new(l.clone()));
            progs.push(crate::eval::Program::compile_with(&g, &names, self.params).ok()?);
            for (i, v) in vars.iter().enumerate() {
                let is_v = |e: &Expr| matches!(e, Expr::Var(name) if name == v);
                if is_v(r) && free(l) {
                    if let Ok(a) = self.number(l, "領域の条件") {
                        known[i].0 = Some(known[i].0.map_or(a, |b: f64| b.max(a)));
                    }
                } else if is_v(l) && free(r) {
                    if let Ok(a) = self.number(r, "領域の条件") {
                        known[i].1 = Some(known[i].1.map_or(a, |b: f64| b.min(a)));
                    }
                }
            }
        }
        Some((progs, known))
    }

    /// 領域の条件が、切り口を探す標本の間隔より細かく波打つか（$x^2+y^2+z^2+\sin200\pi z\le1$）。三角関数・段のある関数の引数が、
    /// 領域を囲む箱の上で動く幅（区間演算）で決める。このとき、見つけた切り口の外にも領域があるかもしれず、誤差の見積もりは当てにならない
    fn edge_waves(&self, vars: &[String], pairs: &[(Expr, bool, Expr)], progs: &[crate::eval::Program], known: &[(Option<f64>, Option<f64>)]) -> bool {
        let names: Vec<&str> = vars.iter().map(|v| v.as_str()).collect();
        let args = RefCell::new(Vec::new());
        for (l, _, r) in pairs {
            for side in [l, r] {
                side.rewrite(&|x| {
                    // 半波 1 つの引数の幅
                    let (u, half) = match x {
                        Expr::Call(Func::Sin | Func::Cos | Func::Tan, a) if a.len() == 1 => (a[0].clone(), std::f64::consts::PI),
                        Expr::Call(Func::Floor | Func::Ceil, a) if a.len() == 1 => (a[0].clone(), 1.0),
                        Expr::Call(Func::Mod, a) if a.len() == 2 => (Expr::Bin(BinOp::Div, Box::new(a[0].clone()), Box::new(a[1].clone())), 1.0),
                        _ => return None,
                    };
                    if vars.iter().any(|v| u.uses_var(v)) {
                        args.borrow_mut().push((u, half));
                    }
                    None
                });
            }
        }
        let args = args.into_inner();
        if args.is_empty() {
            return false;
        }
        let Ok(Some(ext)) = crate::region::extent(progs.to_vec(), vars.len(), known, Vec::new()) else { return true };
        let boxes: Vec<crate::interval::Interval> = (0..vars.len()).map(|i| crate::interval::Interval::new(ext.lo[i], ext.hi[i])).collect();
        args.iter().any(|(u, half)| {
            let Ok(p) = crate::eval::Program::compile_with(u, &names, self.params) else { return true };
            match p.eval_interval(&boxes) {
                crate::interval::Range::Known(i) => !((i.hi - i.lo) / half <= crate::region::waves_found(vars.len())),
                _ => true,
            }
        })
    }

    /// 値が定数になる領域の積分で、中身 g が積分の変数を含む max・min・⌊⌋・⌈⌉ を含むとき、それぞれが 1 つの式になる所
    /// （max(a, b) は a ≥ b と a < b、⌊u⌋ は k ≤ u < k + 1）に領域を分け、部分ごとの積分（[`Self::general_region`]）の和にする（#305）。
    /// 中身の中で値が跳ぶ・折れると、適応型の積分は計算の回数の上限に届き、粗い求積に戻って誤差の大きい値になる。
    /// 分けると跳ぶ・折れる所が領域の境目になり、境目は切り口の端として正確に扱える。
    /// ⌊u⌋ の k の範囲は、領域を囲む箱（`region::extent`）の上の u の区間演算で決める。分けた部分には箱の端を条件として足す
    /// （空の部分を、箱の中で探して 0 にする）。分けられない（箱が見つからない・区間演算が使えない・部分が多すぎる）なら None
    fn split_piecewise(&mut self, vars: &[String], pairs: &[(Expr, bool, Expr)], g: &Expr, progs: &[crate::eval::Program], known: &[(Option<f64>, Option<f64>)]) -> Result<Option<Expr>, String> {
        /// 部分の数の上限
        const MAX_PIECES: usize = 64;
        let n = vars.len();
        let names: Vec<&str> = vars.iter().map(|v| v.as_str()).collect();
        let find = |e: &Expr| -> Option<Expr> {
            let found = RefCell::new(None);
            e.rewrite(&|x| {
                let piecewise = matches!(x, Expr::Call(Func::Max | Func::Min, a) if a.len() == 2) || matches!(x, Expr::Call(Func::Floor | Func::Ceil, a) if a.len() == 1);
                if found.borrow().is_none() && piecewise && vars.iter().any(|v| x.uses_var(v)) {
                    *found.borrow_mut() = Some(x.clone());
                }
                None
            });
            found.into_inner()
        };
        if find(g).is_none() {
            return Ok(None);
        }
        let Ok(Some(ext)) = crate::region::extent(progs.to_vec(), n, known, Vec::new()) else { return Ok(None) };
        let boxes: Vec<crate::interval::Interval> = (0..n).map(|i| crate::interval::Interval::new(ext.lo[i], ext.hi[i])).collect();
        let mut base = pairs.to_vec();
        for (i, v) in vars.iter().enumerate() {
            base.push((Expr::Num(ext.lo[i]), false, Expr::Var(v.clone())));
            base.push((Expr::Var(v.clone()), false, Expr::Num(ext.hi[i])));
        }
        let mut work = vec![(base, g.clone())];
        let mut done = Vec::new();
        while let Some((ps, e)) = work.pop() {
            let Some(t) = find(&e) else {
                done.push((ps, e));
                continue;
            };
            let put = |by: Expr| e.rewrite(&|x| (x == &t).then(|| by.clone()));
            let with = |c: Vec<(Expr, bool, Expr)>| ps.iter().cloned().chain(c).collect::<Vec<_>>();
            match &t {
                Expr::Call(f @ (Func::Max | Func::Min), a) => {
                    let (x, y) = (a[0].clone(), a[1].clone());
                    // max は y ≤ x で x、x < y で y。min は x ≤ y で x、y < x で y
                    let (cx, cy) = if *f == Func::Max { ((y.clone(), false, x.clone()), (x.clone(), true, y.clone())) } else { ((x.clone(), false, y.clone()), (y.clone(), true, x.clone())) };
                    work.push((with(vec![cx]), put(x)));
                    work.push((with(vec![cy]), put(y)));
                }
                Expr::Call(f, a) => {
                    let u = &a[0];
                    let Ok(prog) = crate::eval::Program::compile_with(u, &names, self.params) else { return Ok(None) };
                    let crate::interval::Range::Known(iv) = prog.eval_interval(&boxes) else { return Ok(None) };
                    let floor = *f == Func::Floor;
                    let (k0, k1) = if floor { (iv.lo.floor(), iv.hi.floor()) } else { (iv.lo.ceil(), iv.hi.ceil()) };
                    if !(k0.is_finite() && k1.is_finite()) || k1 - k0 >= MAX_PIECES as f64 {
                        return Ok(None);
                    }
                    let mut k = k0;
                    while k <= k1 {
                        // ⌊u⌋ = k は k ≤ u < k + 1、⌈u⌉ = k は k − 1 < u ≤ k
                        let conds = if floor {
                            vec![(Expr::Num(k), false, u.clone()), (u.clone(), true, Expr::Num(k + 1.0))]
                        } else {
                            vec![(Expr::Num(k - 1.0), true, u.clone()), (u.clone(), false, Expr::Num(k))]
                        };
                        work.push((with(conds), put(Expr::Num(k))));
                        k += 1.0;
                    }
                }
                _ => unreachable!(),
            }
            if work.len() + done.len() > MAX_PIECES {
                return Ok(None);
            }
        }
        let mut terms = Vec::with_capacity(done.len());
        for (ps, e) in done {
            match self.general_region(vars, &ps, &e)? {
                Some(v) => terms.push(v),
                None => return Ok(None),
            }
        }
        Ok(Some(balanced(terms, BinOp::Add)))
    }

    fn general_region(&mut self, vars: &[String], pairs: &[(Expr, bool, Expr)], body: &Expr) -> Result<Option<Expr>, String> {
        use kept_values::Value;
        // 時間のかかった値は覚えておく（kept_values.rs）
        let strict: String = pairs.iter().map(|p| if p.1 { '<' } else { '≤' }).collect();
        let parts: Vec<&Expr> = pairs.iter().flat_map(|p| [&p.0, &p.2]).chain([body]).collect();
        self.kept(
            &format!("region {strict}"),
            vars,
            &parts,
            |v: &Result<Option<Expr>, String>| Some(Value::Region(v.clone())),
            |v| if let Value::Region(v) = v { Some(v) } else { None },
            |x| x.general_region_now(vars, pairs, body),
        )
    }

    fn general_region_now(&mut self, vars: &[String], pairs: &[(Expr, bool, Expr)], body: &Expr) -> Result<Option<Expr>, String> {
        let n = vars.len();
        // 値は求積の近似（求まった 0 を、ちょうどの 0 として比べない）
        mark_rounded();
        // 名前の立体 (x, y, z) ∈ V の条件は 0 ≤ min(…) の 1 本で届く。条件ごとに分ければ、変数ごとの端が見えて、1 次元の積分に直せる
        // （円柱 x² + y² ≤ 1, 0 ≤ z ≤ 2 の上の積分が 18 秒かかっていた）
        let joined = |(l, _, r): &(Expr, bool, Expr)| *l == Expr::Num(0.0) && matches!(r, Expr::Call(crate::functions::Func::Min, _));
        if n == 3 && pairs.iter().any(joined) {
            let apart: Vec<(Expr, bool, Expr)> = pairs
                .iter()
                .flat_map(|p| match &p.2 {
                    Expr::Call(crate::functions::Func::Min, parts) if joined(p) => parts.iter().map(|r| (p.0.clone(), p.1, r.clone())).collect(),
                    _ => vec![p.clone()],
                })
                .collect();
            return self.general_region(vars, &apart, body);
        }
        let names: Vec<&str> = vars.iter().map(|v| v.as_str()).collect();
        let free = |e: &Expr| !vars.iter().any(|v| e.uses_var(v));
        let mut progs = Vec::new();
        let mut known: Vec<(Option<f64>, Option<f64>)> = vec![(None, None); n];
        let mut used: Vec<String> = Vec::new();
        for (l, _, r) in pairs {
            let g = Expr::Bin(BinOp::Sub, Box::new(r.clone()), Box::new(l.clone()));
            let Ok(prog) = crate::eval::Program::compile_with(&g, &names, self.params) else { return Ok(None) };
            used.extend(prog.used_params().iter().cloned());
            progs.push(prog);
            // 数で書かれた端（0 ≤ x・x ≤ 1）は、領域を探す箱にそのまま使う
            for (i, v) in vars.iter().enumerate() {
                let is_v = |e: &Expr| matches!(e, Expr::Var(name) if name == v);
                if is_v(r) && free(l) {
                    if let Ok(a) = self.number(l, "領域の条件") {
                        known[i].0 = Some(known[i].0.map_or(a, |b: f64| b.max(a)));
                    }
                } else if is_v(l) && free(r) {
                    if let Ok(a) = self.number(r, "領域の条件") {
                        known[i].1 = Some(known[i].1.map_or(a, |b: f64| b.min(a)));
                    }
                }
            }
        }
        USED_PARAMS.with(|u| {
            let mut u = u.borrow_mut();
            for p in used {
                if !u.contains(&p) {
                    u.push(p);
                }
            }
        });
        // 値が定数になる積分（中身が積分の変数とパラメータだけの式）は、適応型の積分で数にする
        self.int_depth += n;
        let scalar = self.scalar(body).ok();
        let closed = scalar.as_ref().and_then(|g| crate::eval::Program::compile_with(g, &names, self.params).ok());
        self.int_depth -= n;
        let mut unsure = None;
        if let Some(f) = closed {
            // 中身が max・min・⌊⌋・⌈⌉ で式の変わる所は、領域を分けて積分する（跳ぶ・折れる所が中身の中にあると、適応型の積分が終わらない）
            if let Some(e) = self.split_piecewise(vars, pairs, scalar.as_ref().unwrap_or(body), &progs, &known)? {
                return Ok(Some(e));
            }
            USED_PARAMS.with(|u| {
                let mut u = u.borrow_mut();
                for p in f.used_params() {
                    if !u.contains(p) {
                        u.push(p.clone());
                    }
                }
            });
            let budget = crate::quad::Budget::new(CLOSED_BUDGET);
            // 3 重積分で、ある変数の条件が全部その変数の範囲に直せるなら、その変数を内側の 1 次元の積分にする
            // 球殻（条件が全部、原点からの距離だけ）は、球座標の累次積分に
            if let Some(e) = self.shell(vars, pairs, scalar.as_ref().unwrap_or(body)) {
                return Ok(Some(e));
            }
            let reduced = if n == 3 { self.reduced_region(vars, pairs, &f, &budget) } else { None };
            // 計算の回数を使い切ったときの、途中の値（粗い求積の値と比べる）と、箱の格子で領域が見つからなかったか
            let mut partial = None;
            let mut unseen = false;
            let rv = reduced.or_else(|| {
                let r = crate::region::integrate_in(progs.clone(), n, &known, Vec::new(), 1.0, 0, &crate::region::program_integrand(&f), &budget);
                unseen = r.is_err();
                let r = r.ok().flatten();
                partial = r.map(|r| r.0);
                r.filter(|r| r.1).map(|r| r.0)
            });
            // 平面の 2 次までの条件なら、境目の交わる所で帯に分けた求積とも比べる（文書 33。三日月形の先を切り落とした値を出していた）
            let fine = if n == 2 && pairs.len() <= 6 { self.banded(vars, pairs, &f) } else { None };
            let rv = match (rv, fine) {
                (Some(v), Some(w)) if (v - w).abs() > 1e-9 * (1.0 + w.abs()) && (v - w).abs() <= 1e-2 * (1.0 + w.abs()) => {
                    budget.rough.set(false);
                    Some(w)
                }
                // 標本で探す道が、とがった先で計算の回数を使い切った。中身が限りなく大きくなるときは、この求積も当てにならない
                (None, Some(w)) if w != 0.0 && crate::region_polar::tame(&progs, n, &known, &crate::region::program_integrand(&f)) == Some(true) => {
                    budget.rough.set(false);
                    Some(w)
                }
                (v, _) => v,
            };
            // 決まらないのは、1 点や曲がった縁で中身が大きくなるときが多い。半直線に沿って求め直す
            let tame = || crate::region_polar::tame(&progs, n, &known, &crate::region::program_integrand(&f)) != Some(false);
            // 遠くの小さい円板（見つからないだけ）で、中身がふつうの大きさなら、下の求積で足りる
            let far = rv.is_none() && unseen && tame();
            if !far && (rv.is_none() || budget.rough.get()) {
                let area = || {
                    let one = |_: &[&[f64]], out: &mut [f64]| out.fill(1.0);
                    let budget = crate::quad::Budget::new(CLOSED_BUDGET);
                    crate::region::integrate(progs.clone(), n, &known, &one, &budget).filter(|_| !budget.rough.get())
                };
                match crate::region_polar::integrate(&progs, n, &known, &crate::region::program_integrand(&f), &area) {
                    crate::region_polar::Rays::Value(v) => return Ok(Some(Expr::Num(v))),
                    crate::region_polar::Rays::Diverges { sign, center, endless } => {
                        let at = match center {
                            Some(c) => format!("点 ({}) の近くで", c[..n].iter().map(|v| short_number(*v)).collect::<Vec<_>>().join(", ")),
                            None if endless => "領域がどこまでも続いていて、遠くで".into(),
                            None => "領域の縁の近くで".into(),
                        };
                        let to = match sign {
                            0 => "正の側にも負の側にも発散するので、値がありません",
                            1.. => "+∞ に発散します",
                            _ => "−∞ に発散します",
                        };
                        return Err(format!("積分は発散します（{at}、中身が大きいまま残る。{to}）"));
                    }
                    crate::region_polar::Rays::Unknown => {}
                }
            }
            if let Some(v) = rv {
                if budget.rough.get() {
                    if !tame() {
                        return Err("積分の値を確かめられません（中身が限りなく大きくなる所があって、誤差の見積もりが目標に届かない。発散するかもしれません）".into());
                    }
                    add_note("積分の誤差の見積もりが目標（10⁻¹⁰）に届いていません（端で発散する・激しく振動するなど）");
                } else if self.edge_waves(vars, pairs, &progs, &known) {
                    add_note(EDGE_WAVES);
                }
                return Ok(Some(Expr::Num(v)));
            }
            // 中身がふつうの大きさなら、粗い求積の値でよい
            unsure = (!far && !tame()).then_some(partial);
        }
        // 適応型の積分が計算の回数を使い切った領域も、ここへ来る。`unsure` は、値の定まる積分の、使い切ったときの途中の値
        if self.edge_waves(vars, pairs, &progs, &known) {
            add_note(EDGE_WAVES);
        }
        let points = match crate::region::quadrature(progs, n, &known) {
            // 入る点が無いと、式の計算で決まる領域（$a>1$ の $a^2\le x^2+y^2\le1$）の積分は 0
            Err(e) if e == crate::region::NOT_FOUND && self.is_nowhere(vars, pairs) => {
                add_note("積分する領域は空なので、値は 0");
                return Ok(Some(Expr::Num(0.0)));
            }
            points => points?,
        };
        self.int_depth += n;
        let result = (|| {
            let symbolic = self.scalar(body).ok();
            let mut terms = Vec::with_capacity(points.len());
            let mut nodes_count = 0;
            for (p, w) in &points {
                let put = |e: &Expr| e.substitute(&|v: &str| vars.iter().position(|name| name == v).map(|k| Expr::Num(p[k])));
                let g = match &symbolic {
                    Some(s) => put(s),
                    None => self.scalar(&put(body))?,
                };
                let term = Expr::Bin(BinOp::Mul, Box::new(Expr::Num(*w)), Box::new(g));
                nodes_count += term.node_count();
                if nodes_count > MAX_NODES {
                    return Err("積分の式が大きくなりすぎます（入れ子を減らしてください）".to_string());
                }
                terms.push(term);
            }
            Ok(if terms.is_empty() { Expr::Num(0.0) } else { balanced(terms, BinOp::Add) })
        })();
        self.int_depth -= n;
        // 粗い求積の値は、誤差が分からない。適応型の途中の値と合わなければ、値として出さない（2π が 6.07 になっていた）
        if let (Some(unsure), Ok(e)) = (unsure, &result) {
            let rough = self.number(e, "積分").ok();
            if !matches!((unsure, rough), (Some(v), Some(w)) if (v - w).abs() <= 1e-4 * (1.0 + w.abs())) {
                return Err("計算の回数の上限に届いたので、積分の値を確かめられません（中身が大きくなる所・折れる所が領域の中にある、領域がとがっているなど）".into());
            }
            add_note("積分の誤差の見積もりが目標（10⁻¹⁰）に届いていません（端で発散する・激しく振動するなど）");
        }
        result.map(Some)
    }

    /// 数の点での高階の導関数の値。数に決まらなければ None
    fn derivative_value(&self, call: &Expr) -> Option<Expr> {
        let Expr::Apply { args, .. } = call else { return None };
        if !args.iter().all(|a| self.constant_value(a).is_some()) {
            return None;
        }
        let t = crate::exact::with_work_limit(300_000, || {
            let t = crate::exact::convert::Converter::new(self.defs, self.params).term(call).ok()?;
            (!crate::exact::exhausted() && t.is_number()).then_some(t)
        })
        .0?;
        let (re, im) = crate::exact::ball::value(&t, 96).ok()?.to_f64();
        if im != 0.0 || !re.is_finite() {
            return None;
        }
        note_params(&reached_in(call, self.params));
        Some(Expr::Num(re))
    }

    /// 6×6 より大きく、小数では桁の足りない成分（2⁵³ 以上）のある行列の、行列式・階数の値。厳密値の道で決める
    /// （成分が 3¹¹⁸ + 2¹¹⁸ まである階数 2 の行列が、小数では階数 1 に見えた）。ほかの行列は None
    fn long_matrix(&mut self, op: &str, args: &[Expr]) -> Result<Option<Expr>, String> {
        let ("det" | "rank", [of]) = (op, args) else { return Ok(None) };
        let Ok(value) = self.scalar(of) else { return Ok(None) };
        let Some(m) = linalg::Mat::of(&value) else { return Ok(None) };
        let size = m.rows.max(m.cols);
        if size <= linalg::MAX_SIZE || !m.items.iter().any(|e| matches!(e, Expr::Num(v) if v.abs() >= 9_007_199_254_740_992.0)) {
            return Ok(None);
        }
        let call = &Expr::Op { op: op.into(), args: args.to_vec() };
        let t = crate::exact::with_work_limit(crate::exact::DEFAULT_WORK, || {
            let t = crate::exact::convert::Converter::new(self.defs, self.params).term(call).ok()?;
            (!crate::exact::exhausted() && t.is_number()).then_some(t)
        });
        match t.0.and_then(|t| crate::exact::ball::value(&t, 96).ok()).map(|b| b.to_f64()) {
            Some((re, im)) if im == 0.0 && re.is_finite() => {
                note_params(&reached_in(call, self.params));
                Ok(Some(Expr::Num(re)))
            }
            _ if size > 20 => Err(format!("成分の桁が多く、{}×{} の行列の値が小数の計算では決まりません", m.rows, m.cols)),
            _ => Ok(None),
        }
    }

    /// 条件をみたす点が 1 つも無いと、式の計算で決まるか
    fn is_nowhere(&self, vars: &[String], pairs: &[(Expr, bool, Expr)]) -> bool {
        use crate::parser::{Chain, Formula, Rel};
        use crate::functions::Func;
        // 塗る所の式 max_k min_j g_j ≥ 0 は、「かつ・または」に戻す。値の無い所を外にする max(−∞, g) は、g だけに
        fn above(l: &Expr, strict: bool, r: &Expr) -> Formula {
            match (l, r) {
                (Expr::Num(z), Expr::Call(f @ (Func::Min | Func::Max), v)) if *z == 0.0 => {
                    let parts = v.iter().filter(|e| !matches!(e, Expr::Num(v) if *v == f64::NEG_INFINITY)).map(|e| above(l, strict, e)).collect();
                    if *f == Func::Min { Formula::And(parts) } else { Formula::Or(parts) }
                }
                _ => Formula::Chain(Chain { exprs: vec![l.clone(), r.clone()], rels: vec![if strict { Rel::Lt } else { Rel::Le }], pos: vec![0, 0] }),
            }
        }
        let all = Formula::And(pairs.iter().map(|(l, strict, r)| above(l, *strict, r)).collect());
        let some = vars.iter().rev().fold(all, |f, v| Formula::Quant { exists: true, var: v.clone(), range: None, body: Box::new(f) });
        crate::judge::holds(&some, self.params) == Some(false)
    }

    /// 平面の領域が空か（面積がちょうど 0）。2 次までの境目だけ
    fn is_empty_region(&self, vars: &[String], pairs: &[(Expr, bool, Expr)]) -> bool {
        let names: Vec<&str> = vars.iter().map(|v| v.as_str()).collect();
        let one = crate::eval::Program::compile_with(&Expr::Num(1.0), &names, self.params);
        vars.len() == 2 && one.is_ok_and(|one| self.banded(vars, pairs, &one) == Some(0.0))
    }

    /// 平面の領域の積分の値を、境目の交わる所で帯に分けて（[`crate::exact::cells::measured`]）
    fn banded(&self, vars: &[String], pairs: &[(Expr, bool, Expr)], f: &crate::eval::Program) -> Option<f64> {
        use crate::exact::term::{sub, Term};
        let mut c = crate::exact::convert::Converter::new(self.defs, self.params);
        let own: Vec<(String, Term)> = vars.iter().map(|v| (v.clone(), Term::Sym(v.clone()))).collect();
        crate::exact::with_work_limit(200_000, || {
            // 値の無い所を外にする max(−∞, g)（[`crate::diff::nan_outside`]）は、中身だけに（境目が多項式の領域しか読まないので、値の無い所は無い）
            let bare = |e: &Expr| {
                e.rewrite(&|x| match x {
                    Expr::Call(crate::functions::Func::Max, a) if a.len() == 2 && matches!(a[0], Expr::Num(v) if v == f64::NEG_INFINITY) => Some(a[1].clone()),
                    _ => None,
                })
            };
            let atoms = pairs.iter().map(|(l, _, r)| Some(sub(c.term_with(own.clone(), &bare(r)).ok()?, c.term_with(own.clone(), &bare(l)).ok()?))).collect::<Option<Vec<_>>>()?;
            let value = |x: f64, y: f64| {
                let mut out = [num_complex::Complex64::new(0.0, 0.0)];
                f.eval_batch(&[&[x], &[y]], &mut out);
                crate::eval::as_real(out[0])
            };
            crate::exact::cells::measured(&atoms, [vars[0].as_str(), vars[1].as_str()], &value)
        })
        .0
    }

    /// 式の値（数）。`what` はエラーの文に入れる名前（「Σ の範囲」など）。座標・媒介変数を含めばエラー
    pub(crate) fn number(&mut self, e: &Expr, what: &str) -> Result<f64, String> {
        let s = self.scalar(e)?;
        let prog = crate::eval::Program::compile_with(&s, &[], self.params).map_err(|err| {
            match err.strip_prefix("変数 '").and_then(|r| r.split_once('\'')) {
                Some((name, _)) if self.params.contains_key(name) || !definable(name) => format!("{what}に {name} は使えません"),
                // 未定義の文字は、画面側の「スライダーを追加」ボタンが読める文言のままにする
                Some(_) => err,
                None => format!("{what}は、数とパラメータだけで書いてください"),
            }
        })?;
        USED_PARAMS.with(|u| {
            let mut u = u.borrow_mut();
            for p in prog.used_params() {
                if !u.contains(p) {
                    u.push(p.clone());
                }
            }
        });
        let mut out = [num_complex::Complex64::new(0.0, 0.0)];
        prog.eval_batch(&[], &mut out);
        let v = crate::eval::as_real(out[0]);
        if v.is_infinite() {
            // Σ_{k=1}^{∞} など（Σ は項を全部書き並べて計算するので、無限には足せない）。
            // 前は「実数の値になりません」と出て、何がいけないのか分からなかった
            return Err(format!("{what}に ∞ は使えません（有限の値にしてください）"));
        }
        if !v.is_finite() {
            return Err(format!("{what}が実数の値になりません"));
        }
        Ok(v)
    }

    /// 整数の値（整数から 10⁻⁹ より離れていればエラー）
    /// テイラー多項式 $T_n(\mathbf x) = \sum_{|\alpha| \le n} \frac{\partial^\alpha f(\mathbf a)}{\alpha!} (\mathbf x - \mathbf a)^\alpha$。
    /// 偏導関数は記号微分（[`crate::diff::diff`]）で作り、中心 $\mathbf a$ を入れる。係数が数（とパラメータ）だけなら数にし、
    /// 説明に多項式を出す（`T₅(x) = x − x³/6 + x⁵/120`）
    /// フーリエ級数の部分和 $S_N$（文書 4 の E0）。$f$ は 1 変数の関数か、文字 1 つの式（文字が無ければ $x$）。
    /// 係数は [`crate::fourier::SAMPLES`] 点の FFT で数にし、$\cos$・$\sin$ の和の式にして返す（今の陽関数と同じ道で描く）
    fn fourier(&mut self, args: &[Expr]) -> Result<Expr, String> {
        let usage = "フーリエ級数は fourier(f, N)（周期 2π）か fourier(f, N, P)（周期 P）の形で書いてください";
        let (f, n, period) = match args {
            [f, n] => (f, n, None),
            [f, n, p] => (f, n, Some(p)),
            _ => return Err(usage.into()),
        };
        let n = self.integer(n, "fourier の項の数 N")?;
        let max = crate::fourier::MAX_TERMS as i64;
        if !(0..=max).contains(&n) {
            return Err(format!("fourier の項の数 N は 0〜{max} の整数にしてください"));
        }
        let period = match period {
            Some(p) => self.number(p, "fourier の周期 P")?,
            None => 2.0 * std::f64::consts::PI,
        };
        if !(period > 0.0 && period.is_finite()) {
            return Err("fourier の周期 P は正の数にしてください".into());
        }
        let (body, var) = match self.val(f)? {
            Val::Fn { arity: 1, body } => (apply_body(&body, &[Expr::Var("x".into())]), "x".to_string()),
            Val::Fn { .. } => return Err("fourier の関数は 1 変数にしてください".into()),
            Val::S(s) => {
                let mut vars = Vec::new();
                s.collect_vars(&mut vars);
                vars.retain(|v| !self.params.contains_key(v.as_str()));
                vars.sort();
                vars.dedup();
                match vars.as_slice() {
                    [] => (s, "x".to_string()),
                    [v] => {
                        let v = v.clone();
                        (s, v)
                    }
                    _ => return Err(format!("fourier の関数の文字は 1 つにしてください（今は {}）", vars.join(", "))),
                }
            }
        };
        if matches!(body, Expr::Tuple(_) | Expr::List(..)) || Mat::of(&body).is_some() {
            return Err("fourier の関数は、値が実数になる式にしてください".into());
        }
        let prog = crate::eval::Program::compile_with(&body, &[&var], self.params)?;
        prog.used_params().iter().for_each(|p| note_param(p));
        let m = crate::fourier::SAMPLES;
        let xs = crate::fourier::sample_points(period, m);
        let mut out = vec![num_complex::Complex64::new(0.0, 0.0); m];
        prog.eval_batch(&[&xs], &mut out);
        if out.iter().any(|c| c.im.abs() > 1e-9 * c.re.abs().max(1.0)) {
            return Err("fourier の関数は、値が実数になる式にしてください（複素数の値の関数は epicycles で）".into());
        }
        let values: Vec<f64> = out.iter().map(|c| c.re).collect();
        let series = crate::fourier::real_series(&values, period, n as usize)?;
        add_note(&crate::fourier::note(&series, m));
        Ok(crate::fourier::partial_sum_expr(&series, &var))
    }

    fn taylor(&mut self, args: &[Expr]) -> Result<Expr, String> {
        // 5 つ目は、いちばん低い次数（書かなければ 0）: Taylor(f, x, a, 3, 3) は 3 次の項だけ
        let ([f, vars, centers, order], least) = match args {
            [f, vars, centers, order, least] => ([f, vars, centers, order], self.integer(least, "テイラー展開の最低次数")?),
            [f, vars, centers, order] => ([f, vars, centers, order], 0),
            _ => return Err("テイラー展開は Taylor(f, x, a, n)（多変数なら Taylor(f, (x, y), (a, b), n)。5 つ目に m を書くと m 次から n 次まで）の形で書いてください".into()),
        };
        let least = usize::try_from(least).map_err(|_| "テイラー展開の最低次数は 0 以上にしてください")?;
        if let Some(e) = crate::expansion::powers::expand(self, f, vars, centers, order, least)? {
            return Ok(e);
        }
        let names: Vec<String> = match vars {
            Expr::Var(v) => vec![v.clone()],
            Expr::Tuple(items) => items
                .iter()
                .map(|v| match v {
                    Expr::Var(v) => Ok(v.clone()),
                    _ => Err("テイラー展開の 2 つ目には、変数の名前（x か (x, y)）を書いてください".to_string()),
                })
                .collect::<Result<_, _>>()?,
            _ => return Err("テイラー展開の 2 つ目には、変数の名前（x か (x, y)）を書いてください".into()),
        };
        let k = names.len();
        if !(1..=3).contains(&k) || names.iter().enumerate().any(|(i, n)| names[..i].contains(n)) {
            return Err("テイラー展開の変数は、違う名前を 1〜3 個にしてください".into());
        }
        let centers: Vec<Expr> = match (centers, k) {
            (Expr::Tuple(items), _) if items.len() == k => items.iter().map(|c| self.scalar(c)).collect::<Result<_, _>>()?,
            (Expr::Tuple(_), 1) => return Err("1 変数のテイラー展開の中心は、数 1 つにしてください".into()),
            (c, 1) => vec![self.scalar(c)?],
            // 点の名前 a = (1, 2)
            (c @ Expr::Var(_), _) if matches!(self.scalar(c), Ok(Expr::Tuple(p)) if p.len() == k) => match self.scalar(c)? {
                Expr::Tuple(p) => p,
                p => vec![p],
            },
            _ => return Err(format!("テイラー展開の中心は、変数と同じ {k} 個の組 (a, b{}) にしてください", if k == 3 { ", c" } else { "" })),
        };
        if centers.iter().any(|c| names.iter().any(|v| c.uses_var(v))) {
            return Err("テイラー展開の中心に、展開する変数は使えません".into());
        }
        // 次数の代わりに組 (i, j) を書くと、混合項 x^i y^j だけ
        let only: Option<Vec<usize>> = match order {
            Expr::Tuple(items) if items.len() == k && k > 1 => Some(items.iter().map(|e| self.integer(e, "混合項の次数").and_then(|v| usize::try_from(v).map_err(|_| "混合項の次数は 0 以上にしてください".into()))).collect::<Result<_, String>>()?),
            Expr::Tuple(_) => return Err(format!("混合項の次数は、変数と同じ {k} 個の組にしてください")),
            _ => None,
        };
        let n = match &only {
            Some(a) => a.iter().sum::<usize>() as i64,
            None => self.integer(order, "テイラー展開の次数")?,
        };
        let kept = |a: &[usize]| only.as_ref().map_or(a.iter().sum::<usize>() >= least, |o| o == a);
        let max = [20, 10, 6][k - 1];
        if !(0..=max).contains(&n) {
            return Err(format!("{k} 変数のテイラー展開の次数は 0〜{max} にしてください"));
        }
        let n = n as usize;
        // f は式か、引数が変数の数と同じ関数（関数の名前だけでもよい）
        let body = match self.val(f)? {
            Val::S(s) => s,
            Val::Fn { arity, body } if arity == k => apply_body(&body, &names.iter().map(|v| Expr::Var(v.clone())).collect::<Vec<_>>()),
            Val::Fn { .. } => return Err(format!("テイラー展開する関数の引数の数を、変数の数（{k}）にそろえてください")),
        };
        if matches!(body, Expr::Tuple(_) | Expr::List(..)) || Mat::of(&body).is_some() {
            return Err("テイラー展開できるのは、値が数になる式です（ベクトル・リストは成分ごとに書いてください）".into());
        }
        // 1 変数で中心が数なら、べき級数の計算で係数を直接求める（記号微分で 20 階まで微分すると式が大きくなりすぎる。[`crate::series`]）
        let center_values: Option<Vec<f64>> = centers.iter().map(|c| self.constant_value(c).filter(|c| c.im == 0.0).map(|c| c.re)).collect();
        let name_refs: Vec<&str> = names.iter().map(|v| v.as_str()).collect();
        // 展開点での値と、まわりからの極限（#116）。展開する変数のほかに文字が残る式（sin(x y) の x についての展開）は確かめない
        let check = |e: &Expr| center_values.as_ref().and_then(|cv| point_check(e, &name_refs, cv, self.params));
        if k == 1 {
            if let Some(a) = self.constant_value(&centers[0]) {
                let value = |e: &Expr| self.constant_value(e);
                if let Some(coefs) = crate::series::taylor(&body, &names[0], a, n, &value) {
                    // べき級数で求まるのは、展開点で解析的なとき。ただし中心が極に丸めの分だけ近い（tan x の π/2）と、
                    // 値は有限でも、まわりで発散している
                    if let (Some((v, near)), Some(cv)) = (check(&body), &center_values) {
                        if matches!(near, crate::series::Near::Diverges) {
                            taylor_value(&[0], &names, cv, v, near, n)?;
                        }
                    }
                    let real = coefs.iter().all(|c| c.im.abs() <= 1e-12 * c.re.abs().max(1.0)) && a.im == 0.0;
                    let mut terms = Vec::new();
                    for (j, c) in coefs.iter().enumerate() {
                        if c.norm() < 1e-14 || !kept(&[j]) {
                            continue;
                        }
                        let coef = if c.im.abs() <= 1e-12 * c.re.abs().max(1.0) {
                            Expr::Num(c.re)
                        } else {
                            crate::diff::add(Expr::Num(c.re), crate::diff::mul(Expr::Num(c.im), Expr::Const(crate::parser::Constant::I)))
                        };
                        let shift = crate::diff::sub(Expr::Var(names[0].clone()), centers[0].clone());
                        terms.push(if j == 0 { coef } else { crate::diff::mul(coef, crate::diff::pow(shift, Expr::Num(j as f64))) });
                    }
                    if real {
                        let shown: Vec<(Vec<usize>, num_complex::Complex64)> = coefs.iter().enumerate().filter(|(j, _)| kept(&[*j])).map(|(j, c)| (vec![j], num_complex::Complex64::new(c.re, 0.0))).collect();
                        if !crate::derivatives::repeated::hidden(&names[0]) {
                            add_note(&crate::expansion::part_text(taylor_text(n, &names, &[a.re], &shown), n, least, &only));
                        }
                    }
                    return Ok(balanced(terms, BinOp::Add));
                }
            }
        }
        // 多重指数 α を次数の順に。∂^α f は、α から 1 つ減らした指数の偏導関数をもう 1 回微分して作る
        let mut indices: Vec<Vec<usize>> = vec![vec![0; k]];
        let mut derivs: Vec<Expr> = vec![body];
        let mut terms: Vec<Expr> = Vec::new();
        let mut shown: Vec<(Vec<usize>, num_complex::Complex64)> = Vec::new();
        let mut numeric = true;
        let at = |e: &Expr| e.substitute(&|v: &str| names.iter().position(|n| n == v).map(|i| centers[i].clone()));
        let mut start = 0;
        for degree in 0..=n {
            if degree > 0 {
                let end = indices.len();
                for p in start..end {
                    // 最後に 0 でない成分以降だけを増やす（同じ指数を 2 回作らない）
                    let last = indices[p].iter().rposition(|&a| a > 0).unwrap_or(0);
                    for j in last..k {
                        let mut a = indices[p].clone();
                        a[j] += 1;
                        let d = crate::diff::diff(&derivs[p], &names[j])?;
                        if d.node_count() > 200_000 {
                            return Err("テイラー展開の導関数が大きくなりすぎました（次数を下げてください）".into());
                        }
                        indices.push(a);
                        derivs.push(d);
                    }
                }
                start = end;
            } else {
                start = 0;
            }
            for p in start..indices.len() {
                let alpha = &indices[p];
                if !kept(alpha) {
                    continue;
                }
                let fact: f64 = alpha.iter().map(|&a| (1..=a).map(|i| i as f64).product::<f64>()).product();
                // 展開点の値とまわりからの極限で、∂^α f(a) が存在するかを確かめる（#116。|x| の f′(0) を sign(0) = 0 にしない）
                let checked = match (check(&derivs[p]), &center_values) {
                    (Some((v, near)), Some(cv)) => Some(taylor_value(alpha, &names, cv, v, near, n)? / fact),
                    _ => None,
                };
                let coef = match checked {
                    Some(c) => Some(c),
                    None => self.constant_value(&crate::diff::div(at(&derivs[p]), Expr::Num(fact))),
                };
                // 数とパラメータだけの係数は、数にする（式が短くなり、説明にも出せる）
                let coef = match coef {
                    Some(c) if c.im.abs() <= 1e-12 * c.re.abs().max(1.0) => {
                        shown.push((alpha.clone(), num_complex::Complex64::new(c.re, 0.0)));
                        Expr::Num(c.re)
                    }
                    Some(c) => {
                        numeric = false;
                        crate::diff::add(Expr::Num(c.re), crate::diff::mul(Expr::Num(c.im), Expr::Const(crate::parser::Constant::I)))
                    }
                    None => {
                        numeric = false;
                        crate::diff::div(at(&derivs[p]), Expr::Num(fact))
                    }
                };
                if matches!(coef, Expr::Num(v) if v.abs() < 1e-14) {
                    continue;
                }
                let mut term = coef;
                for (i, &a) in alpha.iter().enumerate() {
                    if a > 0 {
                        let shift = crate::diff::sub(Expr::Var(names[i].clone()), centers[i].clone());
                        term = crate::diff::mul(term, crate::diff::pow(shift, Expr::Num(a as f64)));
                    }
                }
                terms.push(term);
            }
        }
        // 中心が数なら、説明に多項式を出す
        if let (true, Some(cv)) = (numeric, center_values) {
            if !crate::derivatives::repeated::hidden(&names[0]) {
                            add_note(&crate::expansion::part_text(taylor_text(n, &names, &cv, &shown), n, least, &only));
                        }
        }
        Ok(balanced(terms, BinOp::Add))
    }

    /// ベクトルの大きさ。成分が全部実数の定数なら、いちばん大きい成分で割ってから求める（#204）
    pub(crate) fn accurate_norm(&self, items: &[Expr]) -> Expr {
        match self.real_values(items) {
            Some(v) => Expr::Num(crate::accurate::norm(&v)),
            // 複素数の成分（複素数のスライダーも）は、実部と虚部を並べた長さ
            None => match items.iter().map(|e| self.constant_value(e)).collect::<Option<Vec<_>>>() {
                Some(v) if !crate::diff::exact_only() => Expr::Num(crate::accurate::norm(&v.iter().flat_map(|c| [c.re, c.im]).collect::<Vec<_>>())),
                _ => norm(items),
            },
        }
    }

    /// 式が全部、実数の定数（数とパラメータだけ）なら、その値の並び（#204。桁を保って和・積・内積を求めるため）
    fn real_values(&self, items: &[Expr]) -> Option<Vec<f64>> {
        if crate::diff::exact_only() {
            return None;
        }
        items
            .iter()
            .map(|e| self.constant_value(e).filter(|c| c.im == 0.0).map(|c| c.re))
            .collect()
    }

    /// 数とパラメータだけの式の値（変数を含めば None）。使ったパラメータを覚える
    pub(crate) fn constant_value(&self, e: &Expr) -> Option<num_complex::Complex64> {
        self.numeric_value(e).filter(|v| v.re.is_finite() && v.im.is_finite())
    }

    /// 複素関数の留数の計算 $\left.\frac{d}{dz}\bigl((z-a)^2f(z)\bigr)\right|_{z=a}$: $z=a$ では $f$ が決まっていないので、正則に続けた値（$z\to a$ の極限）
    fn continued(&mut self, e: &Expr, names: &[String], values: &[Expr], put: &Expr) -> Option<Val> {
        let ([n], [a]) = (names, values) else { return None };
        if !matches!(n.as_str(), "z" | "w" | "zeta") || self.numeric_value(put).is_some_and(|v| v.re.is_finite() && v.im.is_finite()) {
            return None;
        }
        self.numeric_value(a).filter(|v| v.re.is_finite() && v.im.is_finite())?;
        let lim = Expr::Binder { op: "lim".into(), var: n.clone(), args: vec![a.clone()], body: Box::new(e.clone()) };
        let v = trial(|| match self.val(&lim).ok()? {
            Val::S(v) => self.numeric_value(&v).filter(|c| c.re.is_finite() && c.im.is_finite()).map(|_| v),
            Val::Fn { .. } => None,
        })?;
        add_note(&format!("その点では式が決まっていないので、続けた値（{} をその点へ近づけた極限）", screen_name(n)));
        Some(Val::S(v))
    }

    /// 1 変数の k 階の導関数 $f^{(k)}(a)$ を、点 a が折れ目の印（場合分けの境目・|u| の 0 など）の上にあるとき、定義どおりに決める（#345）。
    /// 記号微分した式に a を入れた値は、選ばれた枝の導関数（1 点だけ値を決めた $\{1, x = 0;\ \frac{e^x - 1}{x}\}$ の 0 では 0）なので:
    /// - $f, f', \dots, f^{(k-1)}$ が a で連続でなければ（f の値と極限が違う・左右の極限が違う）、存在しない
    /// - 連続なら、$f^{(k)}$ の a での両側の極限が値（平均値の定理）。左右で違えば存在しない
    ///
    /// 印の上でない・点が数でない・極限が求まらないときは None（今までどおり式に a を入れる）。`d` は $f^{(k)}$（印つき）
    fn derivative_at(&self, f: &Expr, var: &str, k: usize, d: &Expr, a: &Expr) -> Result<Option<Expr>, String> {
        use crate::series::Near;
        if k == 0 {
            return Ok(None);
        }
        // 点の関数 γ(t) = (x(t), y(t)) は、成分ごとに
        if let (Expr::Tuple(fs), Expr::Tuple(ds)) = (f, d) {
            if fs.len() != ds.len() {
                return Ok(None);
            }
            let parts = fs.iter().zip(ds).map(|(f, d)| self.derivative_at(f, var, k, d, a)).collect::<Result<Vec<_>, _>>()?;
            if parts.iter().all(Option::is_none) {
                return Ok(None);
            }
            return Ok(Some(Expr::Tuple(parts.into_iter().zip(ds).map(|(p, d)| p.unwrap_or_else(|| d.substitute(&|v| (v == var).then(|| a.clone())))).collect())));
        }
        let Some(at) = self.numeric_value(a).filter(|c| c.re.is_finite() && c.im == 0.0).map(|c| c.re) else { return Ok(None) };
        let kinks = std::cell::RefCell::new(Vec::new());
        let _ = d.rewrite(&|node| {
            if let Expr::Call(Func::Guard, args) = node {
                if let [_, Expr::Call(Func::Abs, s)] = args.as_slice() {
                    kinks.borrow_mut().push(s[0].clone());
                }
            }
            None
        });
        let names = [var];
        let on_kink = kinks.into_inner().iter().any(|s| point_check(s, &names, &[at], self.params).is_some_and(|(v, _)| v.re == 0.0 && v.im == 0.0));
        if !on_kink {
            return Ok(None);
        }
        let finite = |v: num_complex::Complex64| v.re.is_finite() && v.im.is_finite();
        let num = |v: num_complex::Complex64| crate::critical::num_text(v.re);
        let point = format!("x = {}", crate::critical::num_text(at));
        let name = |j: usize| match j {
            0 => "関数".to_string(),
            1 => "導関数".to_string(),
            j => format!("{j} 階の導関数"),
        };
        let what = if k == 1 { "導関数".to_string() } else { format!("{k} 階の導関数") };
        let none = |why: String| Err(format!("{point} で{why}ので、{what}は存在しません"));
        // f, f′, …, f⁽ᵏ⁻¹⁾ が a で連続か（f⁽ʲ⁾(a) は j ≥ 1 では極限で決めるので、極限があればよい）
        for j in 0..k {
            let dj = if j == 0 { f.clone() } else { crate::diff::diff_n_marked(f, var, j)? };
            let Some((value, near)) = point_near(&dj, var, at, self.params) else { return Ok(None) };
            match near {
                Near::Limit(l, err) if j > 0 || (finite(value) && (l - value).norm() <= 10.0 * err + 1e-9 * l.norm().max(1.0)) => {}
                Near::Limit(l, _) if finite(value) => return none(format!("{}の値 {} と極限 {} が違う（連続でない）", name(j), num(value), num(l))),
                Near::Limit(_, _) => return none(format!("{}の値が無い", name(j))),
                Near::Jump(l, r) => return none(format!("{}の左の極限 {} と右の極限 {} が違う（連続でない）", name(j), num(l), num(r))),
                Near::Diverges => return none(format!("{}が発散する", name(j))),
                Near::Unknown => return Ok(None),
            }
        }
        let Some((value, near)) = point_near(d, var, at, self.params) else { return Ok(None) };
        match near {
            Near::Limit(..) if branch_derivative(f, var, k, at, a, self.params).is_some() => Ok(branch_derivative(f, var, k, at, a, self.params)),
            Near::Limit(l, err) if finite(value) && (l - value).norm() <= 10.0 * err + 1e-12 * l.norm() => Ok(None),
            Near::Limit(l, _) if l.im.abs() <= 1e-12 * l.re.abs().max(1.0) => Ok(Some(Expr::Num(l.re))),
            Near::Limit(l, _) => Ok(Some(crate::diff::add(Expr::Num(l.re), crate::diff::mul(Expr::Num(l.im), Expr::Const(crate::parser::Constant::I))))),
            Near::Jump(l, r) => Err(format!("{point} は折れ目で、{}の左の極限 {} と右の極限 {} が違うので、{what}は存在しません", name(k), num(l), num(r))),
            Near::Diverges => none(format!("{}が発散する", name(k))),
            Near::Unknown => Ok(None),
        }
    }

    /// 導関数の折れ目の印（`diff.rs` の `kink`。余裕 |s| の Guard）がある式を、s = 0 の点で値にするとき（#205）:
    /// 式に入れた値は片側の値（$\frac{d}{dx}|x|$ の原点で sign(0) = 0）なので、左右の極限をくらべ、違えば導関数は存在しない。
    /// 点が数でなければ（スライダーを使う式など）調べない
    fn check_kinks_at(&self, body: &Expr, names: &[String], values: &[Expr]) -> Result<(), String> {
        let kinks = std::cell::RefCell::new(Vec::new());
        let _ = body.rewrite(&|node| {
            if let Expr::Call(Func::Guard, args) = node {
                if let [_, Expr::Call(Func::Abs, s)] = args.as_slice() {
                    kinks.borrow_mut().push(s[0].clone());
                }
            }
            None
        });
        let kinks = kinks.into_inner();
        if kinks.is_empty() {
            return Ok(());
        }
        let Some(at) = values.iter().map(|v| self.numeric_value(v).filter(|c| c.im == 0.0).map(|c| c.re)).collect::<Option<Vec<f64>>>() else {
            return Ok(());
        };
        let name_refs: Vec<&str> = names.iter().map(String::as_str).collect();
        let on_kink = kinks.iter().any(|s| {
            point_check(s, &name_refs, &at, self.params).is_some_and(|(v, _)| v.re == 0.0 && v.im == 0.0)
        });
        if !on_kink {
            return Ok(());
        }
        let Some((_, near)) = point_check(body, &name_refs, &at, self.params) else { return Ok(()) };
        let num = |v: num_complex::Complex64| crate::critical::num_text(v.re);
        let point = if names.len() == 1 {
            format!("{} = {}", names[0], crate::critical::num_text(at[0]))
        } else {
            format!("({}) = ({})", names.join(", "), at.iter().map(|v| crate::critical::num_text(*v)).collect::<Vec<_>>().join(", "))
        };
        match near {
            crate::series::Near::Jump(l, r) if names.len() == 1 => {
                Err(format!("{point} は折れ目で、導関数の左の極限 {} と右の極限 {} が違うので、導関数は存在しません", num(l), num(r)))
            }
            crate::series::Near::Jump(l, r) => {
                Err(format!("{point} は折れ目で、導関数の極限が近づく向きによって違う（{} と {}）ので、導関数は存在しません", num(l), num(r)))
            }
            _ => Ok(()),
        }
    }

    /// スライダー・番号の入った整数のべきの余り $a^n\bmod m$ を、余りを取りながら計算する（[`crate::modular`]）。小数で正しければ None
    fn big_remainder(&mut self, a: &Expr, m: &Expr) -> Result<Option<Expr>, String> {
        if !crate::modular::grows(a) || DIRECTIONAL_XYZ.iter().chain(&["t", "u", "v"]).any(|c| a.uses_var(c) || m.uses_var(c)) {
            return Ok(None);
        }
        let mut leaf = |e: &Expr| {
            let v = self.scalar(e).ok()?;
            self.constant_value(&v).filter(|c| c.im == 0.0).map(|c| c.re)
        };
        match crate::modular::value(a, m, &mut leaf) {
            Some(v) => v.map(|v| Some(Expr::Num(v))),
            None => Ok(None),
        }
    }

    fn numeric_value(&self, e: &Expr) -> Option<num_complex::Complex64> {
        // 数列で既に数にした項や初期値を、表と描画のために再コンパイルしない。
        if let Expr::Num(n) = e {
            return Some(num_complex::Complex64::new(*n, 0.0));
        }
        if let Expr::Var(name) = e {
            let value = self.params.get(name)?;
            note_param(name);
            return Some(*value);
        }
        let prog = crate::eval::Program::compile_with(e, &[], self.params).ok()?;
        USED_PARAMS.with(|u| {
            let mut u = u.borrow_mut();
            for p in prog.used_params() {
                if !u.contains(p) {
                    u.push(p.clone());
                }
            }
        });
        let mut out = [num_complex::Complex64::new(0.0, 0.0)];
        prog.eval_batch(&[], &mut out);
        Some(out[0])
    }

    pub(crate) fn integer(&mut self, e: &Expr, what: &str) -> Result<i64, String> {
        let v = self.number(e, what)?;
        let r = v.round();
        if (v - r).abs() > 1e-9 {
            return Err(format!("{what}は整数にしてください（今は {v}。スライダーなら、刻みを 1 にしてください）"));
        }
        Ok(r as i64)
    }

    /// 項が複素数の式か（i を書いた・複素数の値のパラメータを使う。文書 19 の EL15・D26）
    fn complex_term(&self, g: &Expr, f: &crate::eval::Program) -> bool {
        crate::parser::uses_i(g) || f.used_params().iter().any(|p| self.params.get(p).is_some_and(|c| c.im != 0.0))
    }

    /// Σ・Π: 束縛する変数に a, a + 1, …, b を入れた中身を、平衡のとれた木で足す・掛ける。b < a なら 0（Π は 1）
    /// `Σ_{var=a}^{∞} body`（値が定数になるもの）。項の式をコンパイルして [`sum_to_infinity`] で計算する。
    /// 項が実数にならず、項が複素数の式なら、実部と虚部をそれぞれ同じ加速で足す（文書 19 の EL15・D26）
    fn infinite_sum(&mut self, var: &str, a: i64, body: &Expr) -> Result<Expr, String> {
        let g = crate::limit::whole_turns(&self.scalar(body)?, var);
        let f = crate::eval::Program::compile_with(&g, &[var], self.params)
            .map_err(|_| "∞ までの総和は、値が数になる式（座標を含まない式）だけ計算できます".to_string())?;
        USED_PARAMS.with(|u| {
            let mut u = u.borrow_mut();
            for p in f.used_params() {
                if !u.contains(p) {
                    u.push(p.clone());
                }
            }
        });
        mark_numeric();
        if let Some(v) = wide_sums::growing(body, var, &f, a) {
            return v.map(Expr::Num).ok_or_else(|| "Σ が収束しないようです（発散する・収束がとても遅い）".into());
        }
        doubt_terms(&g);
        // 始めの項だけが小さい級数 Σ 3ⁿ/n²⁵ に、小さくなった所までの和を返さない
        if crate::log_eval::blows_up(&g, var, self.params).is_some() {
            return Err("Σ の項が限りなく大きくなるので発散します".into());
        }
        let numeric = match sum_to_infinity(&f, a, Some((&g, self.params))) {
            Err(e) if e == NOT_REAL_SUM && self.complex_term(&g, &f) => (|| {
                use num_complex::Complex64 as C;
                let values = |xs: &[f64]| {
                    let mut out = vec![C::new(0.0, 0.0); xs.len()];
                    f.eval_batch(&[xs], &mut out);
                    out
                };
                let finite = |v: f64| if v.is_finite() { v } else { f64::NAN };
                // 実部・虚部が周期で 0 になる項（i^k / k の実部 0, −1/2, 0, 1/4, …）は交代の加速に乗らないので、部分和の外挿も
                // （外挿の点 N = 64·2^j は周期 2〜4 の倍数なので、周期の揺れが点ごとにそろう）
                let part = |f: &dyn Fn(&[f64]) -> Vec<f64>| {
                    sum_to_infinity_with(f, a).or_else(|e| crate::product::log_sum_extrapolated(f, a).ok_or(e))
                };
                vanishing_terms::check(&|xs| values(xs).into_iter().map(|v| v.norm()).collect(), a)?;
                let re = part(&|xs| values(xs).into_iter().map(|v| finite(v.re)).collect())?;
                let im = part(&|xs| values(xs).into_iter().map(|v| finite(v.im)).collect())?;
                Ok(complex_constant(C::new(re, im)))
            })(),
            r => match late_terms::sum(&g, var, a, self.params, &r) {
                Some(Err(e)) => return Err(e),
                Some(v) => v.map(Expr::Num),
                None => r.map(Expr::Num),
            },
        };
        numeric.or_else(|e| vanishing_terms::closed(&g, var, a, self.params).ok_or(e)).map_err(|e| match e.contains("発散します") && !steady_terms(&g) {
            true => "Σ が収束するかを確かめられません（項が大きい番号で変わる式なので、調べた番号までの値からは決められません）".into(),
            false => e,
        })
    }

    /// `Π_{var=a}^{∞} body`（値が定数になるもの。文書 8 の LM5）。項の対数の和を [`sum_to_infinity_with`] で求める
    /// （[`crate::product::product_to_infinity`]）。項の対数は式で作る（[`Self::product_log`]。項が 1 に近い所で下の桁を失わないように）。
    /// 項が実数にならず、項が複素数の式なら、対数の主値の和で複素数の値を出す（文書 19 の EL15・D26）。
    /// 値が出た実数の積が条件収束なら、注を 1 行（D21）
    fn infinite_prod(&mut self, var: &str, (lo, a): (&Expr, i64), body: &Expr) -> Result<Expr, String> {
        let g = self.scalar(body)?;
        let Ok(f) = crate::eval::Program::compile_with(&g, &[var], self.params) else {
            // 中身に座標などがある（文書 19 の EL11）。極限の中身で項が極限の変数（内部の名前）だけを使うなら、Σ と同じく極限の標本ごとに ∞ までの積を計算する
            let names = self.free_names(&g, var);
            if self.probing_limit && uses_internal_var(&g, Some(var)) && names.iter().all(|n| n.starts_with('#')) {
                return Err(LIMIT_INTEGRAL_SAMPLE.into());
            }
            // ⚙ の段 m（D28）: m 項の部分積
            if !names.is_empty() {
                mark_series_stage();
                if let Some(m) = crate::nest::stage() {
                    return self.partial_series(false, var, (lo, a), m, body);
                }
            }
            return self.pointwise_prod(var, a, g);
        };
        USED_PARAMS.with(|u| {
            let mut u = u.borrow_mut();
            for p in f.used_params() {
                if !u.contains(p) {
                    u.push(p.clone());
                }
            }
        });
        mark_numeric();
        doubt_terms(&g);
        // 大きい番号に山のある積 Π(1 + 1/(1+(n−5000)²)) は、そこまでを 1 つずつ掛ける
        if let Some((head, m)) = late_terms::head_of_product(&g, var, a, &f, self.params) {
            let moved = Expr::Bin(BinOp::Add, Box::new(Expr::Var(var.into())), Box::new(Expr::Num(m)));
            let rest = body.substitute(&|n: &str| (n == var).then(|| moved.clone()));
            let tail = self.infinite_prod(var, (&Expr::Num(1.0), 1), &rest)?;
            return Ok(crate::diff::mul(Expr::Num(head), tail));
        }
        let term = crate::product::Term { value: &f, log: self.product_log(&g, var), at: &[] };
        let params = self.params;
        // 項の k → ∞ の極限（厳密値の道。数値で確かめられないときだけ呼ばれる。#284）
        let mut limit_is_one = || crate::exact::infinite_prod::term_limit_is_one(&g, var, params);
        let outcome = match crate::product::product_to_infinity(&term, a, var, &mut limit_is_one) {
            crate::product::ProdOutcome::NotReal if self.complex_term(&g, &f) => crate::product::complex_product_to_infinity(&term, a),
            o => o,
        };
        let real = matches!(outcome, crate::product::ProdOutcome::Value { value, .. } if value.im == 0.0);
        let (v, note) = outcome.into_complex_result(var)?;
        if let Some(n) = note {
            add_note(&n);
        }
        if real && crate::product::conditional(&term, a) {
            add_note("条件収束（項の順を変えると値が変わります）");
        }
        Ok(complex_constant(v))
    }

    /// 積の項 `g`（添字 `var`）の「項 − 1」の式: 有理関数なら厳密値の道で (n − d)/d に（4k²/(4k² − 1) − 1 = 1/(4k² − 1)）、
    /// そうでなければ 1 ± h の形の h
    fn product_minus_one(&mut self, g: &Expr, var: &str) -> Option<Expr> {
        let rational = crate::exact::infinite_prod::minus_one(g, var, self.params)
            .and_then(|t| crate::parser::parse(&crate::exact::latex::to_engine(&t)).ok())
            .and_then(|e| self.scalar(&e).ok());
        rational.or_else(|| match g {
            Expr::Bin(BinOp::Add, x, y) if matches!(**x, Expr::Num(v) if v == 1.0) => Some((**y).clone()),
            Expr::Bin(BinOp::Add, x, y) if matches!(**y, Expr::Num(v) if v == 1.0) => Some((**x).clone()),
            Expr::Bin(BinOp::Sub, x, y) if matches!(**x, Expr::Num(v) if v == 1.0) => Some(Expr::Neg(y.clone())),
            _ => None,
        })
    }

    /// 積の項 `g`（添字 `var`）の対数の計算のしかた（文書 19 の EL10。#285）: 項 − 1 の式 h が作れれば ln(1 + h)、
    /// 作れなければ式の形で部品に分け（[`crate::product::log_parts`]。e^{1/k²} は 1/k²、k^{1/k²} は ln k / k²）、
    /// 分けられなければ（cos(1/k)）項を計算してから ln
    fn product_log(&mut self, g: &Expr, var: &str) -> crate::product::Log {
        let log = self.product_log_expr(g, var);
        crate::product::compile_log(&log, &[var], self.params)
    }

    /// [`Self::product_log`] の、命令列にする前の式（座標を含む項の積は、座標と添字の命令列にする。文書 19 の EL11）
    fn product_log_expr(&mut self, g: &Expr, var: &str) -> crate::product::LogExpr {
        if let Some(h) = self.product_minus_one(g, var) {
            return crate::product::LogExpr::MinusOne(h);
        }
        crate::product::LogExpr::Parts(crate::product::log_parts(g, var, &mut |e| self.product_minus_one(e, var)))
    }

    /// 座標を含む項の `Π_{var=a}^{∞} g`（文書 19 の EL11・D19）: 点ごとの極限の節（[`crate::pointwise::OP`]）の中身を
    /// ∞ の積の節（[`crate::product::node`]）にする。`eval.rs` が、座標ごとに定数の行と同じ ∞ の積の道で計算する命令にする
    /// （Σ のように打ち切った式にしない。積の項の対数は 1/k² で減ることが多く、打ち切ると 3〜4 桁しか合わない）。
    /// 座標でもパラメータでもない名前が無ければ（命令列にできない別の理由）、今までの誤り
    fn pointwise_prod(&mut self, var: &str, a: i64, g: Expr) -> Result<Expr, String> {
        if self.free_names(&g, var).is_empty() {
            return Err("∞ までの総積は、値が数になる式（座標を含まない式）だけ計算できます".into());
        }
        mark_numeric();
        let log = self.product_log_expr(&g, var);
        let body = crate::product::node(a, g, &log);
        let args = vec![Expr::Num(f64::INFINITY), Expr::Num(0.0), Expr::Num(1.0), Expr::Num(a as f64)];
        Ok(Expr::Binder { op: crate::pointwise::OP.into(), var: var.to_string(), args, body: Box::new(body) })
    }

    /// 座標を含む ∞ の Σ・Π を、⚙ の段 m（文書 19 の D28）の m 項で打ち切った部分和・部分積 `Σ_{var=a}^{a+m−1}`（明示の有限の Σ・Π と同じ道）
    fn partial_series(&mut self, sum: bool, var: &str, (lo, a): (&Expr, i64), m: f64, body: &Expr) -> Result<Expr, String> {
        let sym = if sum { "Σ" } else { "Π" };
        let what = if sum { "部分和" } else { "部分積" };
        let last = a.saturating_add(m as i64).saturating_sub(1);
        add_note(&format!("{sym} の ∞ を {var} = {a} から {m} 項の{what}で打ち切った値（⚙ の段 m）"));
        self.sum_or_prod(sum, var, &[lo.clone(), Expr::Num(last as f64)], body)
    }

    /// `Σ_{var=a}^{∞} body` で、中身に座標などの変数があるもの。項の大きさを表示範囲の点（決まった 257 点）で調べ、
    /// 項の最大が、それまでの和の大きさの 10⁻⁹ 倍より小さい項が 4 つ続いたら、そこまでの和にする（説明に打ち切った所を出す）。
    /// 小さくならなければ、上限で打ち切る（収束しない・遅い級数。説明に出す）。上限は時間で決める（文書 8 の LM5）: 400 項までは必ず調べ、
    /// その先は、調べるのにかかった時間 × (1 + [`SUM_DRAW_FACTOR`]) が 1 行の目安 [`SUM_LINE_MS`] を超えるまで続ける
    /// （軽い項・速い機械ほど多く足す。描き方が時間で変わるので、比べるテストは `mesh::set_fixed_timing(true)` で、そのときは 400 項）
    fn truncated_sum(&mut self, var: &str, a: i64, g: &Expr) -> Result<Expr, String> {
        if let Some(e) = self.power_series(var, a, g) {
            return Ok(e);
        }
        const CAP: i64 = 400;
        let started = crate::timing::now_ms();
        let mut vars: Vec<String> = Vec::new();
        g.collect_vars(&mut vars);
        vars.retain(|v| v != var && !self.params.contains_key(v));
        vars.dedup();
        let mut sorted = vars.clone();
        sorted.sort();
        sorted.dedup();
        let vars = sorted;
        let names: Vec<&str> = vars.iter().map(|s| s.as_str()).collect();
        // 変数ごとの範囲: 表示中の座標は表示範囲、そのほかは [−10, 10]
        let vb = view_box();
        let range = |v: &str| -> (f64, f64) {
            match crate::equation::coord_index(v) {
                Some(0) => (vb[0], vb[1]),
                Some(1) => (vb[2], vb[3]),
                Some(2) => (vb[4], vb[5]),
                _ => (-10.0, 10.0),
            }
        };
        // 決まった点（ファン・デル・コルプト列。変数ごとに別の素数の基数）と、範囲の両端・真ん中
        const PRIMES: [u32; 8] = [2, 3, 5, 7, 11, 13, 17, 19];
        let radical = |mut i: u32, b: u32| {
            let (mut f, mut r) = (1.0, 0.0);
            while i > 0 {
                f /= b as f64;
                r += f * (i % b) as f64;
                i /= b;
            }
            r
        };
        let m = 257usize;
        let samples: Vec<Vec<f64>> = vars
            .iter()
            .enumerate()
            .map(|(j, v)| {
                let (lo, hi) = range(v);
                (0..m).map(|i| lo + (hi - lo) * if i == 0 { 0.5 } else { radical(i as u32, PRIMES[j % 8]) }).collect()
            })
            .collect();
        let inputs: Vec<&[f64]> = samples.iter().map(|s| s.as_slice()).collect();
        let mut terms = Vec::new();
        let mut partial = vec![num_complex::Complex64::new(0.0, 0.0); m];
        let mut small = 0;
        let mut nodes = 0;
        let mut n = a;
        let mut converged = false;
        // 最後の、表示範囲で 0 でない項の添字（無ければ None）
        let mut nonzero: Option<i64> = None;
        // 後ろの半分より多くの項がちょうど 0 か（項が有限個の和: Σ C(3, k) x^k）
        let zero_tail = |n: i64, nonzero: Option<i64>| nonzero.is_none_or(|j| 2 * (n - 1 - j) >= n - a);
        while n - a < SUM_HARD_CAP {
            if n - a >= CAP && (crate::mesh::fixed_timing() || zero_tail(n, nonzero) || (crate::timing::now_ms() - started) * (1.0 + SUM_DRAW_FACTOR) >= SUM_LINE_MS) {
                break;
            }
            let t = g.substitute(&|v: &str| (v == var).then_some(Expr::Num(n as f64)));
            let prog = crate::eval::Program::compile_with(&t, &names, self.params)
                .map_err(|e| format!("∞ までの総和の項を計算できません（{e}）"))?;
            USED_PARAMS.with(|u| {
                let mut u = u.borrow_mut();
                for p in prog.used_params() {
                    if !u.contains(p) {
                        u.push(p.clone());
                    }
                }
            });
            let mut out = vec![num_complex::Complex64::new(0.0, 0.0); m];
            prog.eval_batch(&inputs, &mut out);
            let mut biggest = 0.0f64;
            let mut size = 0.0f64;
            for (s, o) in partial.iter_mut().zip(&out) {
                if o.re.is_finite() && o.im.is_finite() {
                    *s += *o;
                    biggest = biggest.max(o.norm());
                }
                if s.re.is_finite() && s.im.is_finite() {
                    size = size.max(s.norm());
                }
            }
            nodes += t.node_count();
            if nodes > MAX_NODES {
                return Err("∞ までの総和の式が大きくなりすぎます".into());
            }
            terms.push(t);
            n += 1;
            // 表示範囲の点で全部ちょうど 0 の項は「小さい」に数えず、続きの数も 0 に戻さない（初めの項が 0 の Σ C(k, 4) x^k の k = 0..3 で、
            // 和もまだ 0 なので収束したとしていた。#325）
            if out.iter().all(|o| o.re == 0.0 && o.im == 0.0) {
                continue;
            }
            nonzero = Some(n - 1);
            if biggest <= 1e-9 * size.max(1e-300) || biggest == 0.0 {
                small += 1;
                if small >= 4 {
                    converged = true;
                    break;
                }
            } else {
                small = 0;
            }
        }
        // 打ち切った所で、後ろの半分より多くの項が表示範囲で 0（項が有限個の和）なら、最後の 0 でない項までの和
        let finite = !converged && zero_tail(n, nonzero);
        if finite {
            let last = nonzero.unwrap_or(a - 1);
            terms.truncate((last - a + 1) as usize);
            if terms.is_empty() {
                terms.push(Expr::Num(0.0));
            }
            add_note(&format!("Σ の ∞ は {var} = {last} までの和。その先の項は {var} = {} まで表示範囲で 0", n - 1));
            warn_outside();
            return Ok(balanced(terms, BinOp::Add));
        }
        add_note(&if converged {
            format!("Σ の ∞ は {var} = {} までの和。その先の項は表示範囲で和の 10⁻⁹ 倍より小さい", n - 1)
        } else {
            format!("Σ の ∞ は {var} = {} までで打ち切り（項がまだ小さくならない）", n - 1)
        });
        // 調べたのは表示範囲の点だけ（文書 8 の LM5）
        warn_outside();
        if converged {
            return Ok(balanced(terms, BinOp::Add));
        }
        // 打ち切ったときは、項が小さくならない点を描かない（文書 19 の EL8。D18）
        Ok(Self::divergence_guard(terms, var, n - 1, &names, &samples, self.params, true))
    }

    /// 変数 1 つのべき級数（[`crate::exact::power_series`]。文書 33 の TI8）: 収束する範囲を項の比の極限と端の判定から決め、
    /// 範囲の外は描かない。閉じた形があれば、項の比が ½ より大きい所はそれで計算する（端のすぐ近くまで正確）。
    /// 無ければ決まった数の項の和で、足りない端の近くは描かない。時間で項の数を変えないので、絵と説明はいつも同じ
    fn power_series(&mut self, var: &str, a: i64, g: &Expr) -> Option<Expr> {
        const TERMS: i64 = 400;
        let mut vars: Vec<String> = Vec::new();
        g.collect_vars(&mut vars);
        vars.retain(|v| v != var && !self.params.contains_key(v));
        vars.sort();
        vars.dedup();
        let [x] = vars.as_slice() else { return None };
        // 関数の定義 f(x) = Σ … の中の引数（内部の名前 #0）は、読める名前にしてから渡し、答えの式で戻す
        let plain = if x.starts_with('#') { "x" } else { x.as_str() };
        let body = if plain == x { g.clone() } else { g.substitute(&|v: &str| (v == x).then(|| Expr::Var(plain.to_string()))) };
        let mut r = crate::exact::power_series::of_body(&body, var, a, plain, self.params)?;
        if plain != x {
            r.text = r.text.replace(plain, "引数");
        }
        let engine = |this: &mut Self, t: &crate::exact::term::Term| {
            let e = crate::parser::parse(&crate::exact::latex::to_engine(t)).ok().and_then(|e| this.scalar(&e).ok())?;
            Some(if plain == x { e } else { e.substitute(&|v: &str| (v == plain).then(|| Expr::Var(x.clone()))) })
        };
        let term = |n: i64| g.substitute(&|v: &str| (v == var).then_some(Expr::Num(n as f64)));
        let bin = |op: BinOp, l: Expr, r: Expr| Expr::Bin(op, Box::new(l), Box::new(r));
        let abs = |e: Expr| Expr::Call(Func::Abs, vec![e]);
        let base = engine(self, &r.base)?;
        if r.nowhere {
            add_note(&format!("Σ が収束するのは {}（項の比が限りなく大きくなる）", r.text));
            return Some(Expr::Call(Func::Guard, vec![term(a), Expr::Neg(Box::new(abs(base)))]));
        }
        let ratio = match &r.ratio {
            Some(t) => Some(engine(self, t)?),
            None => None,
        };
        // 1 − |比|（範囲の中で正）。比 q がちょうど ±1 の端は、収束するなら描き、発散するなら描かない（1/(1 − x) は x = −1 でも ½ になる）:
        // 余裕に δ₀ + δ₁q を足して、q = 1 で ±10⁻¹⁵、q = −1 で ±10⁻¹⁵ にする
        let [plus, minus] = r.ends.map(|kept| if kept { 1e-15 } else { -1e-15 });
        let inside = ratio.clone().map(|q| {
            let tilt = bin(BinOp::Mul, Expr::Num((plus - minus) / 2.0), q.clone());
            bin(BinOp::Add, bin(BinOp::Sub, Expr::Num(1.0 + (plus + minus) / 2.0), abs(q)), tilt)
        });
        let guard = |e: Expr| match &inside {
            Some(m) => Expr::Call(Func::Guard, vec![e, m.clone()]),
            None => e,
        };
        let part = |count: i64| (a..a + count).map(term).collect::<Vec<_>>();
        let names = [x.as_str()];
        let eval = |e: &Expr, at: f64| -> Option<f64> {
            let mut out = [num_complex::Complex64::new(0.0, 0.0)];
            crate::eval::Program::compile_with(e, &names, self.params).ok()?.eval_batch(&[&[at]], &mut out);
            (out[0].re.is_finite() && out[0].im.abs() < 1e-12).then_some(out[0].re)
        };
        if self.whole_tails && r.closed.is_none() {
            return None;
        }
        // 閉じた形は、部分和と合うときだけ使う（比が ½ 〜 0.8 の点で比べる）
        let size = ratio.clone().unwrap_or_else(|| base.clone());
        let closed = r.closed.as_ref().and_then(|t| engine(self, t)).filter(|c| {
            let sum = balanced(part(200), BinOp::Add);
            let sizes = if ratio.is_some() { [0.5, 0.6, 0.7, 0.8] } else { [1.0, 2.0, 4.0, 6.0] };
            sizes.iter().flat_map(|&u| r.at(u)).all(|at| match (eval(&sum, at), eval(c, at)) {
                (Some(s), Some(v)) => (s - v).abs() <= 1e-9 * (1.0 + s.abs()),
                _ => false,
            })
        });
        let says = format!("Σ の収束する範囲は {}", r.text);
        if let Some(c) = closed {
            add_note(&format!("{says}。閉じた形の和で描いています"));
            // 比が小さい所（閉じた形が 0/0 や桁落ちになる中心の近く）は部分和、ほかは閉じた形
            let (few, edge) = if ratio.is_some() { (80, 0.5) } else { (30, 1.0) };
            let near = bin(BinOp::Sub, Expr::Num(edge), abs(size));
            let args = vec![Expr::Num(1.0), Expr::Num(0.0), near, balanced(part(few), BinOp::Add), Expr::Num(0.0), Expr::Num(0.0), c];
            return Some(guard(Expr::Call(Func::Piece, args)));
        }
        if self.whole_tails {
            return None;
        }
        // どこでも収束する級数は、今までの道が表示範囲で項が小さくなるまで足す（説明の「範囲の外」の断りは要らない）
        if ratio.is_none() {
            add_note(&says);
            return None;
        }
        let samples: Vec<f64> = {
            let vb = view_box();
            let (lo, hi) = match crate::equation::coord_index(x) {
                Some(k @ 0..=2) => (vb[2 * k], vb[2 * k + 1]),
                _ => (-10.0, 10.0),
            };
            (0..257).map(|i| lo + (hi - lo) * i as f64 / 256.0).filter(|&v| eval(&size, v).is_some_and(|q| q.abs() < 1.0)).collect()
        };
        add_note(&format!("{says}。{TERMS} 項の和で描き、それで足りない端の近くは描いていません"));
        let sum = if samples.is_empty() { balanced(part(TERMS), BinOp::Add) } else { Self::divergence_guard(part(TERMS), var, a + TERMS - 1, &names, &[samples], self.params, false) };
        Some(guard(sum))
    }

    /// 打ち切った ∞ の和 `terms`（最後の添字 `last`）を、項が小さくならない点で NaN にする式にする（文書 19 の EL8。D18）。
    /// 項の数を 4q として、|項| の和を前の窓 P（q 項。全体の ¼〜½）・後ろの窓 Q（2q 項。½〜終わり）に取り、
    /// 後ろの |項| の平均が前の平均の 0.9 倍を超え（項が 0 に近づかない。Q > 1.8 P）、かつ 和の 10⁻⁹ 倍を超える（項が和に比べてまだ小さくない。
    /// Q > 2q × 10⁻⁹ |和|）点を描かない（[`Func::Guard`] の余裕 max(1.8 P, 2q × 10⁻⁹ |和|) − Q）。
    /// 二つ目だけ（計画の「打ち切った所の項 ÷ 和 > 10⁻⁹」）だと、収束の遅い級数（Σ sin(kx)/k）が全部消えるので、一つ目と組にする。
    /// 平均の比は、1/kᵖ で減る項で 2⁻ᵖ（p = 1 で 0.5）、xᵏ で u(1 + u)/2（u = |x|^q）なので |x| ≥ 0.9993 ほど（q = 100）から描かない。
    /// 窓を同じ長さにすると、Σ sin(kx)/k の x ≈ 0.01〜0.05 で振動の位相から比が 0.9 を超える所が飛び飛びにできるので、後ろの窓を長くした
    /// （描かない点は跳びの所の |x| < 0.003 ほどだけ）。表示範囲の調べた点（[`Self::truncated_sum`] の 257 点）に描かない点が 1 つも無ければ、
    /// 印を付けずに今の和の式を返す（収束の遅い級数の絵と速さは今のまま。|項| の分で描く時間が 2 倍ほどになるため。
    /// 調べた点の間の細い所は見逃す。Σ sin(kx)/k の跳びの所は、表示範囲を 0 の近くまで広げたときだけ描かない）。
    /// 印を付けたときは、同じ項の式は命令列で 1 つにまとまるので（`eval.rs` の `Builder`）、増える計算は |項| と足し算だけ。
    /// 説明に、表示範囲の調べた点のうち描かない点の数（変数が 1 つなら、描かない範囲を二分法で 4 桁まで）を出す
    /// もう 1 つ、項が等比で減る点で、打ち切った後の残りの見積もりが和の 10⁻⁶ 倍を超える点も描かない（Σ xᵏ の |x| が 1 のすぐ内側。#293）
    pub(crate) fn divergence_guard(terms: Vec<Expr>, var: &str, last: i64, names: &[&str], samples: &[Vec<f64>], params: &Params, told: bool) -> Expr {
        let len = terms.len();
        let q = len / 4;
        if q == 0 {
            return balanced(terms, BinOp::Add);
        }
        let abs = |e: &Expr| Expr::Call(Func::Abs, vec![e.clone()]);
        let abs_sum = |ts: &[Expr]| balanced(ts.iter().map(abs).collect(), BinOp::Add);
        let bin = |op: BinOp, x: Expr, y: Expr| Expr::Bin(op, Box::new(x), Box::new(y));
        let max = |x: Expr, y: Expr| Expr::Call(Func::Max, vec![x, y]);
        // |項| の和の 4 つの窓（q 項ずつ。W1 が今までの前の窓 P、W2 + W3 が後ろの窓 Q）
        let w: Vec<Expr> = (0..4).map(|i| abs_sum(&terms[len - (4 - i) * q..len - (3 - i) * q])).collect();
        let before = w[1].clone();
        let after = bin(BinOp::Add, w[2].clone(), w[3].clone());
        let sum = balanced(terms, BinOp::Add);
        let bound = max(bin(BinOp::Mul, Expr::Num(1.8), before), bin(BinOp::Mul, Expr::Num(2e-9 * q as f64), abs(&sum)));
        let margin = bin(BinOp::Sub, bound, after);
        // 等比で減る点の残り（#293）: 窓の比 ρᵢ = Wᵢ / Wᵢ₋₁ が 3 つともほぼ同じ（差が ρ₃ の 5% 以内）で ρ₃ < 1 なら、項は等比 r（ρ = r^q）で
        // 減っているとみなし、打ち切った後の残りを W₃ ρ₃ / (1 − ρ₃) と見積もる。それが和の 10⁻⁶ 倍を超える点は描かない
        // （Σ xᵏ の x = −0.999 で 400 項の部分和 0.165 を描いていた。正しくは 0.50025）。比がそろわない点（べきで減る Σ sin(kx)/k）は
        // 残りを測れないので、今までどおり（項の大きさだけで決めると、収束の遅い級数まで消える。EL8）
        let ratio = |i: usize| bin(BinOp::Div, w[i].clone(), max(w[i - 1].clone(), Expr::Num(1e-300)));
        let (r1, r2, r3) = (ratio(1), ratio(2), ratio(3));
        // 比が増えていく（べきで減る）なら正: max(ρ₃ − 1.05 ρ₂, ρ₂ − 1.05 ρ₁)
        let grow = |x: Expr, y: Expr| bin(BinOp::Sub, x, bin(BinOp::Mul, Expr::Num(1.05), y));
        let not_geometric = max(grow(r3.clone(), r2.clone()), grow(r2, r1));
        let not_below_one = bin(BinOp::Sub, r3.clone(), Expr::Num(1.0));
        let rest = bin(BinOp::Div, bin(BinOp::Mul, w[3].clone(), r3.clone()), bin(BinOp::Sub, Expr::Num(1.0), r3));
        let rest_small = bin(BinOp::Sub, bin(BinOp::Mul, Expr::Num(1e-6), abs(&sum)), rest);
        let geometric_margin = max(max(not_geometric, not_below_one), rest_small);
        // どちらかが負なら描かない（前のほうが NaN なら、今までどおり NaN）
        let margin = Expr::Call(Func::Min, vec![margin, geometric_margin]);
        // 表示範囲の調べた点で、描かない点を数える。1 点も無ければ印を付けない（式も絵も今のまま。|項| の分の計算も増やさない）
        let Ok(prog) = crate::eval::Program::compile_with(&margin, names, params) else {
            return sum;
        };
        let m = samples.first().map_or(1, |s| s.len());
        let inputs: Vec<&[f64]> = samples.iter().map(|s| s.as_slice()).collect();
        let mut out = vec![num_complex::Complex64::new(0.0, 0.0); m];
        prog.eval_batch(&inputs, &mut out);
        let flags: Vec<bool> = out.iter().map(|o| !(o.re >= 0.0)).collect();
        let count = flags.iter().filter(|&&b| b).count();
        if count == 0 {
            return sum;
        }
        let at = |x: f64| {
            let mut o = [num_complex::Complex64::new(0.0, 0.0)];
            prog.eval_batch(&[&[x]], &mut o);
            !(o[0].re >= 0.0)
        };
        if !told {
            return Expr::Call(Func::Guard, vec![sum, margin]);
        }
        let place = match samples {
            _ if count == m => Some("表示範囲の全体".to_string()),
            [xs] => Some(Self::bad_ranges(names[0], xs, &flags, &at)),
            _ => None,
        };
        add_note(&match place {
            Some(p) => format!("{p} は {var} = {last} まで項が十分に小さくならないので、収束しない・収束が遅い所として描きません（表示範囲の {m} 点のうち {count} 点）"),
            None => format!("{var} = {last} まで項が十分に小さくならない所は、収束しない・収束が遅い所として描きません（表示範囲の {m} 点のうち {count} 点）"),
        });
        Expr::Call(Func::Guard, vec![sum, margin])
    }

    /// 1 つの変数 `name` の調べた点 `xs`（描かない点の印 `flags`）から、描かない範囲の文（「x ≤ −0.9989, 0.9989 ≤ x」）を作る。
    /// 境目は隣り合う点の間を `bad`（その点を描かないか）の二分法で 4 桁まで。範囲の端の点が描かない点なら、その向きは端なし。
    /// 範囲が 4 つを超えたら「ほか」
    fn bad_ranges(name: &str, xs: &[f64], flags: &[bool], bad: &dyn Fn(f64) -> bool) -> String {
        let mut pts: Vec<(f64, bool)> = xs.iter().copied().zip(flags.iter().copied()).filter(|p| p.0.is_finite()).collect();
        pts.sort_by(fieldnum::sorts::by_first);
        let edge = |a: f64, b: f64| {
            // a の側が描かない点、b の側が描く点
            let (mut a, mut b) = (a, b);
            for _ in 0..40 {
                let c = 0.5 * (a + b);
                if bad(c) {
                    a = c;
                } else {
                    b = c;
                }
                if (a - b).abs() <= 1e-6 * (1.0 + a.abs()) {
                    break;
                }
            }
            0.5 * (a + b)
        };
        let num = |v: f64| {
            let s = format!("{v:.4}");
            let s = s.trim_end_matches('0').trim_end_matches('.');
            if s == "-0" { "0".to_string() } else { s.replace('-', "−") }
        };
        let mut parts = Vec::new();
        let mut i = 0;
        while i < pts.len() {
            if !pts[i].1 {
                i += 1;
                continue;
            }
            let start = i;
            while i < pts.len() && pts[i].1 {
                i += 1;
            }
            let left = (start > 0).then(|| edge(pts[start].0, pts[start - 1].0));
            let right = (i < pts.len()).then(|| edge(pts[i - 1].0, pts[i].0));
            parts.push(match (left, right) {
                (Some(l), Some(r)) => format!("{} ≤ {name} ≤ {}", num(l), num(r)),
                (Some(l), None) => format!("{} ≤ {name}", num(l)),
                (None, Some(r)) => format!("{name} ≤ {}", num(r)),
                (None, None) => format!("{name} の全体"),
            });
        }
        if parts.len() > 4 {
            parts.truncate(4);
            parts.push("ほか".into());
        }
        parts.join(", ")
    }

    fn sum_or_prod(&mut self, sum: bool, var: &str, args: &[Expr], body: &Expr) -> Result<Expr, String> {
        // 束縛する文字と同じ名前のスライダーがあると、添字 a_k の k がスライダーの値になってしまう
        if self.params.contains_key(var) && has_index(body) {
            let own = format!("{var}'");
            let body = body.substitute(&|v: &str| (v == var).then(|| Expr::Var(own.clone())));
            return self.sum_or_prod(sum, &own, args, &body);
        }
        let sym = if sum { "Σ" } else { "Π" };
        let [lo, hi] = args else {
            return Err(format!("{sym} は、範囲を {sym}_{{{var}=1}}^{{10}} の形で書いてください"));
        };
        // 端の x は外の x（$\sum_{x=1}^{x}x$ の添字とは別の文字）
        if args.iter().any(|a| a.uses_var(var)) {
            let own = format!("{var}′");
            let body = body.substitute(&|n: &str| (n == var).then(|| Expr::Var(own.clone())));
            return self.sum_or_prod(sum, &own, args, &body);
        }
        let what = format!("{sym} の範囲");
        let range = crate::parser::Chain { exprs: vec![lo.clone(), Expr::Var(var.into()), hi.clone()], rels: vec![Rel::Le, Rel::Le], pos: vec![0; 3] };
        let shared = same_range(var, &crate::parser::Formula::Chain(range), body);
        let body = shared.as_ref().unwrap_or(body);
        let (low, high) = (self.scalar(lo), self.scalar(hi)?);
        // 下の端が −∞ か、上の端が ∞ で下の端が座標（bg1。[`ends`]）
        if let Ok(low) = &low {
            if let Some(e) = self.endless_ends(sum, var, low, &high, body)? {
                return Ok(e);
            }
        }
        // 上の端が ∞: 値が定数になる総和だけ、級数の加速で計算する。総積は項の対数の和にする（文書 8 の LM5）
        if matches!(high, Expr::Num(v) if v == f64::INFINITY) {
            // 中の Σ・Π の端に、この添字を使える（$\sum_{j=1}^{\infty}\sum_{k=1}^{j}$）
            self.moving.push(var.to_string());
            let out = self.endless_sum_or_prod(sum, var, lo, body);
            self.moving.pop();
            return out;
        }
        if let Ok(low) = &low {
            if let Some(e) = self.ranged_ends(sum, var, low, &high, body)? {
                return Ok(e);
            }
        }
        let (a, b) = self.whole_ends(var, lo, Some(hi), &what)?;
        self.finite_sum_or_prod(sum, var, (a, b), body)
    }

    /// 上の端が ∞ の Σ・Π（下の端は数）
    fn endless_sum_or_prod(&mut self, sum: bool, var: &str, lo: &Expr, body: &Expr) -> Result<Expr, String> {
        {
            let a = self.whole_ends(var, lo, None, if sum { "Σ の範囲" } else { "Π の範囲" })?.0;
            // 回数が和の文字の導関数 f⁽ᵏ⁾(a) は、k の式に直した和で（文書 33）。⚙ の段があれば、書いたままの部分和
            if sum {
                let mut c = crate::exact::convert::Converter::new(self.defs, self.params);
                if let Some(e) = crate::exact::taylor::opened(&mut c, var, &[lo.clone(), Expr::Num(f64::INFINITY)], body) {
                    let e = e?;
                    mark_series_stage();
                    if let Some(m) = crate::nest::stage() {
                        return self.partial_series(true, var, (lo, a), m, body);
                    }
                    let split = matches!(&e, Expr::Bin(..));
                    let before = notes().iter().filter(|n| n.contains(RANGE_NOTE)).count();
                    let v = self.scalar(&e)?;
                    if split && notes().iter().filter(|n| n.contains(RANGE_NOTE)).count() > before + 1 {
                        add_note("和を 2 つ以上に分けて足しています。描くのは、どれも収束する所だけ");
                    }
                    return Ok(v);
                }
            }
            // 番号の式で決まる数列の項 Σ a_n xⁿ は、右辺の式で（漸化式の数列は、項を並べて足す。文書 33 の TS4）
            let opened = crate::views::disc::read::open_terms(body, var);
            let body = opened.as_ref().unwrap_or(body);
            if !sum {
                return self.infinite_prod(var, (lo, a), body);
            }
            if let Some(e) = crate::views::disc::read::recursive_sum(self, var, a, body)? {
                return Ok(e);
            }
            if let Some(v) = self.matrix_tail(true, var, Some(lo), body)? {
                return Ok(v);
            }
            if let Some(e) = self.nested_sum(var, a, body) {
                return e;
            }
            // 中身に座標など（値が 1 つの数にならない変数）があれば、項が表示範囲で十分小さくなる所で打ち切った和にする
            // （ワイエルシュトラウス関数 Σ aⁿ cos(bⁿ π x) など）
            let cut = || notes().iter().filter(|n| n.contains("までで打ち切り")).count();
            let before = cut();
            let g = self.scalar(body)?;
            let one = crate::eval::Program::compile_with(&g, &[var], self.params).is_ok();
            if one && wide_sums::endless_inside(body, var) && cut() > before {
                return Err("Σ の中の Σ の値を決められません（中の和の項が、とても遅く小さくなるか、収束しない）".into());
            }
            if !one {
                // 極限の中身で、項が極限の変数（内部の名前）だけを使う（\lim_{x\to0} \frac1x \sum_{k=1}^\infty \frac{x^k}{k}）: 打ち切った和の式にせず、
                // 極限の標本ごとに ∞ までの和を計算する（文書 2 の X4。打ち切った和は |x| ≥ 1 で発散する級数にも値を出し、曲線も重かった）
                if self.probing_limit && uses_internal_var(&g, Some(var)) && self.free_names(&g, var).iter().all(|n| n.starts_with('#')) {
                    return Err(LIMIT_INTEGRAL_SAMPLE.into());
                }
                if self.whole_tails {
                    return self.whole_tail(var, a, body, &g);
                }
                // ⚙ の段 m（文書 19 の D28）: m 項の部分和
                mark_series_stage();
                if let Some(m) = crate::nest::stage() {
                    return self.partial_series(true, var, (lo, a), m, body);
                }
                return self.truncated_sum(var, a, &g);
            }
            self.infinite_sum(var, a, body)
        }
    }

    /// 展開せずに番号を回す Σ・Π
    fn looped(&mut self, sum: bool, var: &str, (a, b): (i64, i64), body: &Expr) -> Option<Expr> {
        // 項が数になる（座標の入らない）和・積は、式に展開せず数で足す・掛ける（上限なし。文書 19 の D15）
        if let Some(v) = self.many_terms(sum, var, a, b, body) {
            return Some(Expr::Num(v));
        }
        // 座標の入る項は、式に展開すると木が大きくなるので、点ごとに k = a..b を回して足す・掛ける命令にする
        // （`pointwise::series`。BF17・決めたこと 2。⚙ の段 m が 2,000 を超えた ∞ の Σ・Π の部分和・部分積もここ）
        let g = self.scalar(body).ok().filter(|g| !self.free_names(g, var).is_empty())?;
        let node = crate::pointwise::series::node(sum, a, b, g);
        let args = vec![Expr::Num(f64::INFINITY), Expr::Num(0.0), Expr::Num(1.0), Expr::Num(a as f64)];
        Some(Expr::Binder { op: crate::pointwise::OP.into(), var: var.to_string(), args, body: Box::new(node) })
    }

    /// 項の値を足した `total` が、整数を正しく持てない大きさ（$2^{53}$ 以上）の項どうしの打ち消しで桁を失っていれば、厳密値の道の値
    /// （$\sum_{k=0}^{100}(-1)^k\binom{100}k$ は 0。項の丸めだけが残ると $10^{14}$ になる）
    fn cancelled(&self, var: &str, (a, b): (i64, i64), body: &Expr, values: &[f64], total: f64) -> Option<f64> {
        let most = values.iter().fold(0.0f64, |m, v| m.max(v.abs()));
        if most < 9_007_199_254_740_992.0 || !most.is_finite() || total.abs() > 1e-9 * most {
            return None;
        }
        let e = Expr::Binder { op: "sum".into(), var: var.to_string(), args: vec![Expr::Num(a as f64), Expr::Num(b as f64)], body: Box::new(body.clone()) };
        let t = crate::exact::term_of(&e, self.params).filter(|t| t.is_number())?;
        let (re, im) = crate::exact::ball::value(&t, 80).ok()?.to_f64();
        (im == 0.0 && re.is_finite()).then_some(re)
    }

    /// Σ・Π（番号は a から b まで）
    fn finite_sum_or_prod(&mut self, sum: bool, var: &str, (a, b): (i64, i64), body: &Expr) -> Result<Expr, String> {
        let sym = if sum { "Σ" } else { "Π" };
        if b < a {
            return Ok(Expr::Num(if sum { 0.0 } else { 1.0 }));
        }
        // 項の中の ∞ までの和は、番号に数を入れてから ∞ まで足す（番号が文字のままだと、打ち切った和の式になる）
        let own = [var.to_string()];
        let whole = !self.whole_tails && self.endless_within(body, &own);
        if whole && b.abs_diff(a) >= MAX_TERMS as u64 {
            // 初めの項が発散するなら、その誤り
            self.scalar(&body.substitute(&|v: &str| (v == var).then_some(Expr::Num(a as f64))))?;
        } else if whole {
            let values: Vec<Vec<f64>> = (a..=b).map(|k| vec![k as f64]).collect();
            if let Some(v) = self.whole_tail_total(sum, &own, &values, body) {
                return Ok(Expr::Num(v));
            }
        }
        // 番号と範囲を付けた族の項は、番号を入れてから 1 つずつ（範囲の外の番号は、そこで誤りになる）
        if b.abs_diff(a) >= MAX_TERMS as u64 && crate::views::index_rows::used(self, body) {
            return self.numbered_terms(sum, &[var.to_string()], (a..=b).map(|k| vec![k as f64]), (b.saturating_sub(a).saturating_add(1)) as usize, body);
        }
        if b.abs_diff(a) >= MAX_TERMS as u64 {
            // 番号の入らない項は、数えずに項の数を掛ける（何億項でも終わる）
            let mut names = Vec::new();
            body.collect_vars(&mut names);
            if !names.iter().any(|n| n == var) {
                let one = self.scalar(body)?;
                // u=k+1 と決めた u のように、開くと番号が出てくる項は 1 つずつ
                one.collect_vars(&mut names);
                if !matches!(one, Expr::Tuple(_) | Expr::Matrix { .. }) && !names.iter().any(|n| n == var) {
                    let many = Expr::Num(b.abs_diff(a) as f64 + 1.0);
                    return Ok(match (&one, &many) {
                        (Expr::Num(v), Expr::Num(n)) => Expr::Num(if sum { v * n } else { v.powf(*n) }),
                        _ => Expr::Bin(if sum { BinOp::Mul } else { BinOp::Pow }, Box::new(one), Box::new(many)),
                    });
                }
            }
            // 閉じた形のある長い和は、足さずに（long_sums.rs）
            if let Some(v) = self.closed_total(sum, var, (a, b), body) {
                return Ok(Expr::Num(v));
            }
            if let Some(e) = self.looped(sum, var, (a, b), body) {
                return Ok(e);
            }
            return Err(format!("{sym} の項が多すぎます（{} 個。{MAX_TERMS} 個まで）", b.saturating_sub(a).saturating_add(1)));
        }
        let mut terms = Vec::with_capacity((b.saturating_sub(a).saturating_add(1)) as usize);
        let mut nodes = 0;
        // 先に中身を記号のまま 1 回展開して、数を入れる（中の微分・差分は、その変数の式になってから数が入る）。
        // 展開できなければ（範囲が束縛する変数で決まる入れ子の Σ など）、項ごとに数を入れてから展開する
        let symbolic = if whole { None } else { self.scalar(body).ok() };
        let powers = symbolic.as_ref().is_some_and(|s| crate::modular::has_power(s, var));
        // 展開すると木が大きくなりすぎる和（$\sum_{i=1}^{1000}\sum_{j=1}^{1000}$）は、項の多い和と同じに、展開せずに番号を回す
        if symbolic.as_ref().is_some_and(|s| !matches!(s, Expr::Tuple(_) | Expr::Matrix { .. }) && s.node_count().saturating_mul((b.saturating_sub(a).saturating_add(1)) as usize) > MAX_NODES) {
            if let Some(e) = self.looped(sum, var, (a, b), body) {
                return Ok(e);
            }
        }
        for k in a..=b {
            let put = |e: &Expr| e.substitute(&|v: &str| (v == var).then_some(Expr::Num(k as f64)));
            let t = match &symbolic {
                Some(s) if powers => self.scalar(&put(s))?,
                Some(s) => put(s),
                None => self.scalar(&put(body))?,
            };
            nodes += t.node_count();
            if nodes > MAX_NODES {
                return Err(format!("{sym} の式が大きくなりすぎます（項の数を減らしてください）"));
            }
            terms.push(t);
        }
        // ベクトル・行列の和と、行列の積（書いた順に左から）は、行列の計算で（文書 33 の TI10）
        if matches!(terms[0], Expr::Tuple(_) | Expr::Matrix { .. }) {
            let op = if sum { BinOp::Add } else { BinOp::Mul };
            let mut all = terms.into_iter();
            let mut out = all.next().unwrap_or(Expr::Num(0.0));
            for t in all {
                out = self.scalar(&Expr::Bin(op, Box::new(out), Box::new(t)))?;
                out = self.numeric_items(&out).unwrap_or(out);
                if out.node_count() > MAX_NODES {
                    return Err(format!("{sym} の式が大きくなりすぎます（項の数を減らしてください）"));
                }
            }
            return Ok(out);
        }
        // 項が全部定数なら、桁を保って計算する（10¹⁶ + 1 − 10¹⁶ を 0 にしない、10²⁰⁰ · 10²⁰⁰ · 10⁻²⁰⁰ を途中であふれさせない。#204）
        if let Some(values) = self.real_values(&terms[..1]).and_then(|_| self.real_values(&terms)) {
            let total = if sum { crate::accurate::sum(&values) } else { crate::accurate::product(&values) };
            return Ok(Expr::Num(if sum { self.cancelled(var, (a, b), body, &values, total) } else { None }.unwrap_or(total)));
        }
        Ok(balanced(terms, if sum { BinOp::Add } else { BinOp::Mul }))
    }

    /// 番号と範囲を付けた族を使う、項の多い Σ・Π: 項に番号を入れて、数を足す・掛ける。項の数に上限は無く、時間だけ区切る
    fn numbered_terms(&mut self, sum: bool, names: &[String], values: impl Iterator<Item = Vec<f64>>, count: usize, body: &Expr) -> Result<Expr, String> {
        let sym = if sum { "Σ" } else { "Π" };
        let job = crate::timing::job();
        let (mut total, mut product) = (Vec::new(), crate::accurate::Product::default());
        let mut shape: Option<Expr> = None;
        for (done, at) in values.enumerate() {
            let t = self.scalar(&body.substitute(&|v: &str| names.iter().position(|n| n == v).map(|k| Expr::Num(at[k]))))?;
            let items = match &t {
                Expr::Tuple(v) | Expr::Matrix { items: v, .. } if sum => v.clone(),
                t => vec![t.clone()],
            };
            let v = self.real_values(&items).ok_or_else(|| format!("{sym} の項が多いので、項は数だけの式にしてください（{count} 個）"))?;
            if total.is_empty() {
                total = vec![crate::accurate::Sum::default(); v.len()];
            }
            if total.len() != v.len() {
                return Err(format!("{sym} の項の成分の数がそろっていません"));
            }
            if sum {
                total.iter_mut().zip(&v).for_each(|(s, v)| s.add(*v));
            } else {
                product.add(v[0]);
            }
            shape.get_or_insert(t);
            if done % 64 == 0 && job.out_of_time() {
                return Err(format!("{sym} の項が多く、時間の中で計算できませんでした（{count} 個のうち {done} 個まで）"));
            }
        }
        if !sum {
            return Ok(Expr::Num(product.value()));
        }
        let mut items = total.iter().map(|s| Expr::Num(s.value()));
        Ok(match shape {
            Some(Expr::Tuple(_)) => Expr::Tuple(items.collect()),
            Some(Expr::Matrix { rows, cols, .. }) => Expr::Matrix { rows, cols, items: items.collect() },
            _ => items.next().unwrap_or(Expr::Num(0.0)),
        })
    }

    /// 項が数になる Σ・Π（var = a, …, b）を、式に展開せずに数で計算する（[`crate::accurate::Sum`]。文書 19 の D15）。
    /// 項の式が座標などを含む・実数にならないときは None。
    /// 項の数に上限は無いので、時間で区切る（止まらない守り。`docs/plan-bugfix.md` の 2.3）: 頼みの持ち時間を過ぎたら、
    /// 足した所までの状態を式とパラメータの値の鍵で覚えて、途中の値と「途中の値（k ≤ 3.2×10⁹ まで）」の注を返す（画面は「· 計算中」を足す）。次の頼みは続きから
    /// （2¹⁶ 項ずつの区切りは 1 回で計算したときと同じなので、続けた値はビットまで同じ）
    fn many_terms(&mut self, sum: bool, var: &str, a: i64, b: i64, body: &Expr) -> Option<f64> {
        use crate::timing::Resumed;
        /// 続きの状態: 次の k と、そこまでの和・積
        #[derive(Clone)]
        struct Terms {
            next: i64,
            sum: crate::accurate::Sum,
            product: crate::accurate::Product,
            /// 整数だけを、桁を落とさずに足し・掛けたか
            whole: long_sums::Whole,
        }
        const CHUNK: i64 = 1 << 16;
        let g = self.with_whole_tails(|x| x.scalar(body)).ok()?;
        let prog = crate::eval::Program::compile_with(&g, &[var], self.params).ok()?;
        prog.used_params().iter().for_each(|p| note_param(p));
        // 滑らかな項の、とても長い和は、区間ごとに（smooth_sums.rs）
        if sum && b.abs_diff(a) >= 1 << 22 {
            if let Some(v) = smooth_sums::total(&g, var, self.params, (a, b)) {
                mark_rounded();
                return Some(v);
            }
        }
        let values: Vec<String> = prog.used_params().iter().map(|n| format!("{n}={:?}", self.params.get(n))).collect();
        let key = format!("many_terms\u{1}{sum}\u{1}{var}\u{1}{a}\u{1}{b}\u{1}{g:?}\u{1}{}", values.join(","));
        let value = |t: &Terms| if sum { t.sum.value() } else { t.product.value() };
        // 途中で返すときの注（k は足し終えた最後の添字）
        let partial = |t: &Terms| {
            let upto = crate::timing::count_text((t.next - 1) as f64);
            crate::timing::note_unfinished(&format!("{var} ≤ {upto} まで"));
            add_note(&format!("途中の値（{var} ≤ {upto} まで）"));
        };
        let mut t = match crate::timing::resume::<Terms>(&key) {
            Resumed::Done(t) => {
                let v = value(&t);
                t.whole.mark(sum);
                crate::timing::save(&key, t, true);
                return Some(v);
            }
            Resumed::Paused(t) => {
                partial(&t);
                let v = value(&t);
                crate::timing::save(&key, t, false);
                return Some(v);
            }
            Resumed::Continue(t) => t.unwrap_or(Terms { next: a, sum: Default::default(), product: Default::default(), whole: Default::default() }),
        };
        let job = crate::timing::job();
        let mut ks: Vec<f64> = Vec::with_capacity(CHUNK as usize);
        let mut out = Vec::new();
        while t.next <= b {
            let lo = t.next;
            let hi = lo.saturating_add(CHUNK - 1).min(b);
            ks.clear();
            ks.extend((lo..=hi).map(|k| k as f64));
            out.resize(ks.len(), num_complex::Complex64::new(0.0, 0.0));
            prog.eval_batch(&[&ks], &mut out);
            for c in &out {
                if c.im != 0.0 || !c.re.is_finite() {
                    return None;
                }
                t.whole.add(c.re);
                if sum {
                    t.sum.add(c.re);
                } else {
                    t.product.add(c.re);
                }
            }
            if hi == b {
                break;
            }
            t.next = hi + 1;
            if job.out_of_time() {
                partial(&t);
                let v = value(&t);
                crate::timing::save(&key, t, false);
                return Some(v);
            }
        }
        t.next = b.saturating_add(1);
        let v = value(&t);
        t.whole.mark(sum);
        crate::timing::save(&key, t, true);
        Some(v)
    }

    /// … のリストを数の並びにする。`[a, …, c]`（公差 1）・`[a, b, …, c]`（公差 b − a）は今までどおり、`[1, 4, 9, …, 100]`（3 項以上）は
    /// 規則を読み取る（文書 19 の EL2。[`crate::ellipsis::list_items`]）。値はスライダーなどを入れてから決める。要素の数に上限は無い（D15）
    fn arithmetic_list(&mut self, items: &[Expr]) -> Result<Expr, String> {
        let what = "… のリストの値";
        let Some(at) = items.iter().position(is_ellipsis) else { return Ok(Expr::list(items.to_vec())) };
        if items.iter().filter(|x| is_ellipsis(x)).count() > 1 {
            return Err("… は [1, 2, …, 10] か [1, …, 10] の形で使ってください".into());
        }
        let before = items[..at].iter().map(|x| self.number(x, what)).collect::<Result<Vec<_>, _>>()?;
        let after = items[at + 1..].iter().map(|x| self.number(x, what)).collect::<Result<Vec<_>, _>>()?;
        let values = crate::ellipsis::list_items(&before, &after)?;
        if values.len() > LIST_NOTE {
            add_note(&format!("リストの要素が {} 個あります（多いと時間がかかります）", values.len()));
        }
        Ok(Expr::list(values.into_iter().map(Expr::Num).collect()))
    }

    /// 2 項の演算。関数どうしは点ごと、関数 × 式は当てはめ（`(f + g)(x)`・`f x`）
    pub(crate) fn bin(&mut self, op: BinOp, a: Val, b: Val, whole: &Expr) -> Result<Val, String> {
        let mk = |a: Expr, b: Expr| Expr::Bin(op, Box::new(a), Box::new(b));
        Ok(match (a, b) {
            (Val::S(a), Val::S(b)) => match self.tensor_sides(op, whole, &a, &b).map_or_else(|| linalg::binary(op, &a, &b), |(a, b)| linalg::binary(op, &a, &b))? {
                Some(v) => Val::S(v),
                // e^{1000}/(e^{1000}+e^{1001}) は、∞/∞ にならない形に
                None if op == BinOp::Div => Val::S(crate::views::tensor_uses::weights::steady(self, &a, &b).unwrap_or_else(|| mk(a, b))),
                None if op == BinOp::Mul => Val::S(crate::views::tensor_uses::weights::steady_product(self, &a, &b).unwrap_or_else(|| mk(a, b))),
                None => Val::S(mk(a, b)),
            },
            // 名前だけで書いた場 f に、場の式を掛ける（$f\,\Delta g$・$f\,\nabla g$。引数 1 個の関数なら、今までどおり f x の当てはめ）
            (Val::Fn { arity: arity @ 2..=3, body }, Val::S(arg)) if op == BinOp::Mul && (field_value(whole, &arg) || by_field_name(whole) && !matches!(&arg, Expr::Tuple(v) if v.len() == arity)) => {
                let f = apply_body(&body, &["x", "y", "z"][..arity].iter().map(|v| Expr::Var((*v).into())).collect::<Vec<_>>());
                return self.bin(op, Val::S(f), Val::S(arg), whole);
            }
            (Val::Fn { arity, body }, Val::S(arg)) if op == BinOp::Mul => {
                Val::S(self.apply("この関数", arity, &body, vec![arg])?)
            }
            (Val::Fn { arity: n, body: fa }, Val::Fn { arity: m, body: fb }) => {
                if n != m {
                    return Err(format!("引数の数が違う関数どうし（{n} 個と {m} 個）は計算できません"));
                }
                Val::Fn { arity: n, body: mk(fa, fb) }
            }
            (Val::Fn { arity, body }, Val::S(c)) => {
                if op == BinOp::Pow {
                    if c.is_minus_one() {
                        return Err("逆関数 f⁻¹ は、y = f⁻¹(x) の形（片側がそれだけ）でだけ使えます".into());
                    }
                    return Err("関数のべき乗 f² は使えません（f(x)^2 と書いてください）".into());
                }
                Val::Fn { arity, body: mk(body, c) }
            }
            (Val::S(c), Val::Fn { arity, body }) => {
                if op == BinOp::Pow {
                    return Err(fn_as_value_error(whole));
                }
                Val::Fn { arity, body: mk(c, body) }
            }
        })
    }
}

/// ガウス・ルジャンドルの n 点の節点と重み（区間 [−1, 1]）。ルジャンドル多項式 $P_n$ の根をニュートン法で求める
/// 不等式 g ≥ 0 を、変数 v の範囲（下の端の並び・上の端の並び）と、v を含まない条件（≥ 0 になるべき式の並び）に解く。
/// v が g の中に 1 か所しか出てこないときの「孤立法」: g = A ± u（u だけが v を含む）から u の範囲を出し、
/// u の外側の演算から順に逆の演算を当てて v の範囲にする（符号・定数倍・定数の足し引き・√・|·|・2 乗・exp・ln）。
/// 解けなければ None
fn isolate(g: &Expr, v: &str) -> Option<(Vec<Expr>, Vec<Expr>, Vec<Expr>)> {
    let (mut lows, mut highs, mut conds) = (Vec::new(), Vec::new(), Vec::new());
    // g ≥ 0 ⇔ 0 ≤ g: 「u ≥ 0」を解く
    bound_of(g, Expr::Num(0.0), false, v, &mut lows, &mut highs, &mut conds)?;
    Some((lows, highs, conds))
}

/// 和・差を (符号, 項) に分ける
fn add_terms(e: &Expr, sign: f64, out: &mut Vec<(f64, Expr)>) {
    match e {
        Expr::Bin(BinOp::Add, a, b) => {
            add_terms(a, sign, out);
            add_terms(b, sign, out);
        }
        Expr::Bin(BinOp::Sub, a, b) => {
            add_terms(a, sign, out);
            add_terms(b, -sign, out);
        }
        Expr::Neg(a) => add_terms(a, -sign, out),
        _ => out.push((sign, e.clone())),
    }
}

/// u ≤ b（upper）・u ≥ b（!upper）を、v の範囲と条件に解いて足す。解けなければ None
#[allow(clippy::too_many_arguments)]
fn bound_of(u: &Expr, b: Expr, upper: bool, v: &str, lows: &mut Vec<Expr>, highs: &mut Vec<Expr>, conds: &mut Vec<Expr>) -> Option<()> {
    use crate::diff::{add, div, mul, sub};
    use crate::functions::Func;
    let neg = |e: Expr| Expr::Neg(Box::new(e));
    let num = |e: &Expr| match e {
        Expr::Num(k) => Some(*k),
        Expr::Neg(a) => match &**a {
            Expr::Num(k) => Some(-*k),
            _ => None,
        },
        _ => None,
    };
    if matches!(u, Expr::Var(n) if n == v) {
        if upper { highs.push(b) } else { lows.push(b) }
        return Some(());
    }
    if !u.uses_var(v) {
        // v を含まない: 条件そのもの（u ≤ b なら b − u ≥ 0）
        conds.push(if upper { sub(b, u.clone()) } else { sub(u.clone(), b) });
        return Some(());
    }
    match u {
        Expr::Bin(BinOp::Add | BinOp::Sub, ..) | Expr::Neg(_) => {
            // u = A + σ w（w だけが v を含む）: σ w ≤ b − A
            let mut terms = Vec::new();
            add_terms(u, 1.0, &mut terms);
            let with: Vec<&(f64, Expr)> = terms.iter().filter(|t| t.1.uses_var(v)).collect();
            if with.len() != 1 {
                return None;
            }
            let (sigma, w) = with[0].clone();
            let mut rest = b;
            for (s, t) in terms.iter().filter(|t| !t.1.uses_var(v)) {
                rest = if *s > 0.0 { sub(rest, t.clone()) } else { add(rest, t.clone()) };
            }
            if sigma > 0.0 {
                bound_of(&w, rest, upper, v, lows, highs, conds)
            } else {
                bound_of(&w, neg(rest), !upper, v, lows, highs, conds)
            }
        }
        // 定数倍 k w・w k・w / k
        Expr::Bin(BinOp::Mul, a, c) if num(a).is_some() || num(c).is_some() => {
            let (k, w) = match num(a) {
                Some(k) => (k, &**c),
                None => (num(c)?, &**a),
            };
            if k == 0.0 {
                return None;
            }
            bound_of(w, div(b, Expr::Num(k)), if k > 0.0 { upper } else { !upper }, v, lows, highs, conds)
        }
        Expr::Bin(BinOp::Div, w, c) if num(c).is_some() => {
            let k = num(c)?;
            if k == 0.0 {
                return None;
            }
            bound_of(w, mul(b, Expr::Num(k)), if k > 0.0 { upper } else { !upper }, v, lows, highs, conds)
        }
        // √w ≤ b ⇔ b ≥ 0 かつ 0 ≤ w ≤ b²、√w ≥ b ⇔ w ≥ max(b, 0)²
        Expr::Call(Func::Sqrt, args) if args.len() == 1 => {
            let w = &args[0];
            if upper {
                conds.push(b.clone());
                bound_of(w, Expr::Num(0.0), false, v, lows, highs, conds)?;
                bound_of(w, mul(b.clone(), b), true, v, lows, highs, conds)
            } else {
                let m = Expr::Call(Func::Max, vec![b, Expr::Num(0.0)]);
                bound_of(w, mul(m.clone(), m), false, v, lows, highs, conds)
            }
        }
        // |w| ≤ b ⇔ −b ≤ w ≤ b（|w| ≥ b は区間 2 つになるので解かない）
        Expr::Call(Func::Abs, args) if args.len() == 1 && upper => {
            bound_of(&args[0], b.clone(), true, v, lows, highs, conds)?;
            bound_of(&args[0], neg(b), false, v, lows, highs, conds)
        }
        // w² ≤ b ⇔ b ≥ 0 かつ −√b ≤ w ≤ √b
        Expr::Bin(BinOp::Pow, w, e) if upper && num(e) == Some(2.0) => {
            conds.push(b.clone());
            let r = Expr::Call(Func::Sqrt, vec![b]);
            bound_of(w, r.clone(), true, v, lows, highs, conds)?;
            bound_of(w, neg(r), false, v, lows, highs, conds)
        }
        // e^w ≤ b ⇔ b > 0 かつ w ≤ ln b（e^w ≥ b は b ≤ 0 で全部になるので解かない）
        Expr::Call(Func::Exp, args) if args.len() == 1 && upper => {
            conds.push(b.clone());
            bound_of(&args[0], Expr::Call(Func::Ln, vec![b]), true, v, lows, highs, conds)
        }
        // ln w ≤ b ⇔ 0 ≤ w ≤ e^b、ln w ≥ b ⇔ w ≥ e^b
        Expr::Call(Func::Ln, args) if args.len() == 1 => {
            let eb = Expr::Call(Func::Exp, vec![b]);
            if upper {
                bound_of(&args[0], Expr::Num(0.0), false, v, lows, highs, conds)?;
            }
            bound_of(&args[0], eb, upper, v, lows, highs, conds)
        }
        _ => None,
    }
}

/// ∞ までの和・積の項 `g` が、遠くで変わりうる式（場合分け・⌊⌋・大きい数を書いた式）なら、和の値に印を付ける。
/// 項が 8 つ続けて小さければ足すのをやめるので、$2^{-n}+e^{-(n-10^5)^2}$ の遠い山は入らない
fn doubt_terms(g: &Expr) {
    use crate::claim::doubt;
    if !steady_terms(g) {
        doubt::mark(doubt::Side::Loose, doubt::SERIES);
    }
}

/// 項が、調べた番号の先でも同じように動くと見てよい式か
fn steady_terms(g: &Expr) -> bool {
    !crate::claim::doubt::broken(g) && crate::claim::doubt::ordinary(g, 1e4)
}

/// `Σ_{k=a}^{∞} f(k)`（計画 `docs/plan-render-algorithms.md` の P1-1。A33）。次の順に試し、2 通りの計算が合ったものを返す:
/// 1. そのまま足す（項が和の 10⁻¹⁷ 倍より小さくなれば終わり。13 万項まで）
/// 2. 交代級数（項の符号が交互で、絶対値が減っていく）: Cohen・Villegas・Zagier の加速（項 n 個で誤差 5.8⁻ⁿ ほど）。n = 30 と 40 で比べる
/// 3. オイラー・マクローリンの和公式: Σ_{k=a}^{N−1} f(k) + ∫_N^∞ f(x) dx + f(N)/2 − f′(N)/12（f は整数でない x でも実数になること）。
///    N を 2 通りに変えて比べる。∫ が収束しなければ発散。ちょうど 0 の項が周期でくり返すなら、和公式の代わりに、周期の項ずつまとめた和の
///    部分和の外挿（[`zero_period`]）
///
/// どれも合わなければ、発散するか収束が遅すぎるとして誤りにする
/// べき級数の収束する範囲の注の頭
const RANGE_NOTE: &str = "Σ の収束する範囲は";

fn sum_to_infinity(f: &crate::eval::Program, a: i64, term: Option<(&Expr, &Params)>) -> Result<f64, String> {
    use num_complex::Complex64 as C;
    let eval = |xs: &[f64]| -> Vec<f64> {
        let mut out = vec![C::new(0.0, 0.0); xs.len()];
        f.eval_batch(&[xs], &mut out);
        let mut out: Vec<f64> = out.iter().map(|v| crate::eval::as_real(*v)).collect();
        // 途中の値だけがあふれた項（C(2n, n)/4ⁿ）
        if let (Some((term, params)), [var]) = (term, f.vars()) {
            crate::log_eval::mend(term, var, xs, &mut out, params);
        }
        out
    };
    sum_to_infinity_with(&eval, a)
}

/// 項が実数にならない ∞ の Σ の誤り（複素数の項の道に切り替える目印。文書 19 の EL15）
const NOT_REAL_SUM: &str = "Σ の項が実数の値になりません";

/// [`sum_to_infinity`] の中身。項の値は `eval`（添字の並び → 項の値。実数にならなければ NaN）で計算する
/// （∞ までの積は、項の対数を桁落ちなく計算する関数を渡す。文書 8 の LM5）
pub(crate) fn sum_to_infinity_with(eval: &dyn Fn(&[f64]) -> Vec<f64>, a: i64) -> Result<f64, String> {
    sum_to_infinity_from(eval, a, false)
}

/// 座標を含む ∞ の積の点ごとの項の対数の和（文書 19 の EL11）: [`sum_to_infinity_with`] と同じ道だが、1.（そのまま足す）が
/// 13 万項で終わらないと見込めるとき（最後の項 k = a + 131071 が、初めの 1024 項の和の 10⁻¹⁶ 倍より大きい）は、初めの 1024 項の後で 2. に進む。
/// べきで減る項（sin x の積の対数は 1/k²）は、13 万項足しても 1. では終わらない（終わるには項が和の 10⁻¹⁷ 倍まで小さくなる）ので、
/// 点ごとに 13 万項を足すと曲線 1 本で 5,000 万項になる。項が単調に減るなら、止めても 1. で値が出る点は無い
pub(crate) fn sum_to_infinity_quick(eval: &dyn Fn(&[f64]) -> Vec<f64>, a: i64) -> Result<f64, String> {
    sum_to_infinity_from(eval, a, true)
}

fn sum_to_infinity_from(eval: &dyn Fn(&[f64]) -> Vec<f64>, a: i64, quick: bool) -> Result<f64, String> {
    let terms = |from: i64, n: usize| eval(&(0..n).map(|k| (from + k as i64) as f64).collect::<Vec<_>>());
    let close = |x: f64, y: f64| (x - y).abs() <= 1e-11 * x.abs().max(y.abs()).max(1e-300) || (x - y).abs() <= 1e-300;
    let first = terms(a, 64);
    if first.iter().any(|t| !t.is_finite()) {
        return Err("Σ の項が実数の値になりません".into());
    }
    // 1. そのまま足す（Neumaier の補償つき和）
    {
        let (mut s, mut comp) = (0.0f64, 0.0f64);
        // 項の大きさの和。項 1 つの丸め（相対 4ε ほど）の合計が和に比べて大きければ、残った桁は無い（Σ(−20)ⁿ/n! は e²⁰ の項が打ち消し合う）
        let mut size = 0.0f64;
        let mut k = a;
        let mut small = 0;
        // 最後の 0 でない項の添字（a からの数）
        let mut nonzero: Option<i64> = None;
        // 1 つ前の項
        let mut previous = 0.0f64;
        // 1. の最後の項（quick のときだけ。実数にならなければ止めない）
        let last = if quick { eval(&[(a + 131_071) as f64])[0] } else { f64::NAN };
        while k - a < 131_072 {
            if quick && k - a == 1024 && last.is_finite() && last.abs() > 1e-16 * (s + comp).abs() {
                break;
            }
            let ts = terms(k, 1024);
            for (j, t) in ts.into_iter().enumerate() {
                if !t.is_finite() {
                    // 初めから 256 項以上ちょうど 0 が続いた後に値にならない項は、0 × あふれ（0·2^k の k ≥ 1024・0·e^k の k ≥ 710）とみなして和は 0
                    // （厳密値の道の答えと同じ）
                    if nonzero.is_none() && k - a + j as i64 >= 256 {
                        return Ok(0.0);
                    }
                    // 途中から 256 項以上ちょうど 0 が続いた後のあふれ（⌊100/5^k⌋ の 5^k）も、そこまでの和
                    if nonzero.is_some_and(|n| k - a + j as i64 - n >= 256) {
                        return Ok(s + comp);
                    }
                    // 大きくなり続けて f64 であふれた（$\sum2^n$）
                    if t.is_infinite() && previous.abs() > 1e290 {
                        return Err("Σ の項が限りなく大きくなるので発散します".into());
                    }
                    return Err("Σ の項が実数の値になりません".into());
                }
                previous = t;
                // ちょうど 0 の項は「小さい」に数えない（数えると、0 の項が 8 つ続いた所で足すのをやめる。floor(k/9)/2^k。#324）。
                // 続きの数も 0 に戻さない（(1 + (−1)^k)/2^k の奇数の項）
                if t == 0.0 {
                    continue;
                }
                nonzero = Some(k - a + j as i64);
                let n = s + t;
                comp += if s.abs() >= t.abs() { (s - n) + t } else { (t - n) + s };
                s = n;
                size += t.abs();
                small = if t.abs() <= 1e-17 * (s + comp).abs() { small + 1 } else { 0 };
                if small >= 8 {
                    let error = 4.0 * f64::EPSILON * size;
                    if error > 1e-10 && error > 1e-6 * (s + comp).abs() {
                        return Err("大きい項どうしが打ち消し合って、数値では和の桁が残りません".into());
                    }
                    return Ok(s + comp);
                }
            }
            k += 1024;
        }
        // 13 万項を足し終え、後ろの ¾ の項が全部ちょうど 0（項が有限個の和: Σ 0・Σ C(5, k)）なら、その和。
        // 和公式に任せると、整数でない k の項（C(5, k + ½) ≠ 0）の ∫ が入る
        if k - a >= 131_072 && nonzero.is_none_or(|j| j < 32_768) {
            return Ok(s + comp);
        }
    }
    // 2. 交代級数
    let alternating = first.windows(2).all(|w| w[0] * w[1] < 0.0) && first.windows(2).skip(8).all(|w| w[1].abs() <= w[0].abs() * (1.0 + 1e-12));
    // 発散する交代級数（1 − 1 + 1 − …）にも「自然な和」を返してしまうので、遠くの項が十分小さいことを先に確かめる
    let far = eval(&[(a + 10_000) as f64])[0];
    // 項の大きさが 0 でない値 c に近づく交代級数（(−1)^k (1/100 + 1/√k)）も、遠くの項が初めの項の 0.05 倍より小さくなる。CVZ は c の分を
    // アーベル和 ±c/2 として足すので、値を出してしまう（#326）。項の大きさの行き先 c を外挿で確かめる（`hiprec::cvz_sum` と同じ守り）
    let tends_to_zero = alternating && {
        match alternating_limit(eval, a, first[0].abs()) {
            TermLimit::Zero => true,
            TermLimit::NotZero => return Err("Σ の項が 0 に近づかないので発散します".into()),
            TermLimit::Unknown => false,
        }
    };
    // （$\frac{(-1)^k}{k^{1/4}}$ の k = 10⁴ の項は、初めの項の 0.1 倍）
    if tends_to_zero && far.is_finite() && far.abs() < 0.5 * first[0].abs() {
        let cvz = |n: usize| {
            let ak: Vec<f64> = first.iter().take(n).map(|t| t.abs()).collect();
            let mut d = (3.0 + 8f64.sqrt()).powi(n as i32);
            d = (d + 1.0 / d) / 2.0;
            let (mut b, mut c, mut s) = (-1.0f64, -d, 0.0f64);
            for (k, &v) in ak.iter().enumerate() {
                c = b - c;
                s += c * v;
                let (kf, nf) = (k as f64, n as f64);
                b *= (kf + nf) * (kf - nf) / ((kf + 0.5) * (kf + 1.0));
            }
            first[0].signum() * s / d
        };
        let (s30, s40) = (cvz(30), cvz(40));
        if close(s30, s40) {
            return Ok(s40);
        }
    }
    // 項が 0 に近づかない級数（cos(kπ/2) など、符号が交互でないもの）に、振動する ∫ の「自然な値」を返さない（検算 q11）
    if !quick {
        vanishing_terms::check(&|xs| eval(xs).into_iter().map(f64::abs).collect(), a)?;
    }
    // ちょうど 0 の項が周期 p でくり返す（floor の式で 9 項に 1 つだけ 0 でない）なら、p 項ずつまとめた和の部分和の外挿（#324）。
    // 和公式は使わない（整数でない k の項が、整数の項の並びとつながらない）
    if let Some(p) = zero_period(&terms(a, 1024)) {
        let grouped = |js: &[f64]| -> Vec<f64> {
            let ks: Vec<f64> = js.iter().flat_map(|&j| (0..p).map(move |i| (a + (p * j as usize + i) as i64) as f64)).collect();
            eval(&ks).chunks(p).map(|c| c.iter().sum()).collect()
        };
        return crate::product::log_sum_extrapolated(&grouped, 0).ok_or_else(|| "Σ が収束しないようです（発散する・収束がとても遅い）".into());
    }
    // 3. オイラー・マクローリン（f′ と f‴ の補正まで。f‴ は中心差分）
    let half = eval(&[a as f64 + 0.5]);
    if half[0].is_finite() {
        // 和公式の値。数にならない・∫ が確かでない（回数を使い切った）なら None
        let em = |n: i64, stretched: bool| -> Option<f64> {
            // 座標を含む項の積の点（quick）は 2 万回まで（1 点ごとに呼ぶので。項の打ち消し合いで ∫ が 10⁻¹² に届かない点
            // （(1 + x/k)e^{−x/k} の x ≈ 0）で、30 万回を使い切ると 1 点 250 ms かかった。文書 19 の EL11）
            let budget = crate::quad::Budget::new(if quick { 20_000 } else { 300_000 });
            let head: f64 = terms(a, (n - a) as usize).iter().sum();
            let mut g = |xs: &[f64], out: &mut [f64]| out.copy_from_slice(&eval(xs));
            let tail = if stretched {
                // ln x/x^{1.8} のようにゆっくり減る項の尾は、x = e^u と置けば指数の速さで減る（検算 q11）
                let mut g = |us: &[f64], out: &mut [f64]| {
                    let xs: Vec<f64> = us.iter().map(|u| u.exp()).collect();
                    out.iter_mut().zip(eval(&xs)).zip(&xs).for_each(|((o, v), x)| *o = if v == 0.0 { 0.0 } else { v * x });
                };
                crate::quad::integrate(&mut g, (n as f64).ln(), 600.0, crate::quad::Tol { rel: 1e-13, panels: 1000, ends: false }, &budget)
            } else {
                crate::quad::integrate(&mut g, n as f64, f64::INFINITY, crate::quad::Tol { rel: 1e-12, panels: 1000, ends: false }, &budget)
            };
            let (x, h) = (n as f64, 0.05);
            let v = eval(&[x, x + h, x - h, x + 2.0 * h, x - 2.0 * h]);
            let d1 = (v[1] - v[2]) / (2.0 * h);
            let d3 = (v[3] - 2.0 * v[1] + 2.0 * v[2] - v[4]) / (2.0 * h * h * h);
            let s = head + tail + v[0] / 2.0 - d1 / 12.0 + d3 / 720.0;
            (s.is_finite() && !budget.rough.get()).then_some(s)
        };
        // 1 つ目の N で数にならなければ、2 つ目は計算しない（発散する Σ 1/k では ∫ が振動の零点の探索で 30 万回を使い切り、
        // 1 回で 100 ms ほどかかる。文書 2 の X3 で、1 行の時間を減らすため。結果は前と同じ）
        // 和公式の残りは N が大きいほど小さいので、差は大きい N の値の誤差の上限としては大きめに出る（sin(k)/k² で
        // 差 4e-11、大きい N の値の誤差 4e-12）。差が 1e-9 以内なら大きい N の値を返す
        // 引き伸ばした尾は、u = 300・600 で中身がもう無いと見えるときだけ（1/k・1/(k ln²k) の尾は残る）
        let gone = || {
            let far = eval(&[300f64.exp(), 600f64.exp()]);
            far[0].abs() * 300f64.exp() < 1e-18 && far[1].abs() * 600f64.exp() < 1e-30
        };
        for stretched in [false, true] {
            if stretched && (quick || !gone()) {
                break;
            }
            if let Some(s1) = em(a + 1024, stretched) {
                if let Some(s2) = em(a + 4096, stretched) {
                    if (s1 - s2).abs() <= 1e-9 * s2.abs().max(1e-300) {
                        return Ok(s2);
                    }
                }
            }
        }
    }
    // 4. 符号のそろった項が、べきの速さで 0 に近づく（1 − cos(1/n) は、遠くで桁が落ちて ∫ が求まらない）: 部分和の外挿
    let ns: Vec<f64> = (0..32).map(|j| (16.0 * 1.25f64.powi(j)).round()).collect();
    let most = ns[ns.len() - 1] as usize;
    let ts = terms(a, most);
    if quick || ts.iter().any(|t| !t.is_finite() || *t == 0.0 || t.signum() != ts[0].signum()) {
        return Err("Σ が収束しないようです（発散する・収束がとても遅い）".into());
    }
    let mut run = ts.iter().scan(0.0, |s, t| {
        *s += t;
        Some(*s)
    });
    let mut done = 0;
    let sums: Vec<f64> = ns.iter().map(|&n| {
        let v = run.nth(n as usize - 1 - done).unwrap_or(f64::NAN);
        done = n as usize;
        v
    }).collect();
    let last: Vec<f64> = ns.iter().map(|&n| ts[n as usize - 1]).collect();
    crate::quad_tail::settled(&ns, &sums, &last, 1e-9).ok_or_else(|| "Σ が収束しないようです（発散する・収束がとても遅い）".into())
}

/// ちょうど 0 の項の並びの周期 p（2〜64）。初めの項 `ts` の 64 番目から先で、0 の項の位置が周期 p でくり返し、
/// 周期の中に 0 の項と 0 でない項の両方があるもの（[`sum_to_infinity_from`]。#324）
fn zero_period(ts: &[f64]) -> Option<usize> {
    let z: Vec<bool> = ts.iter().skip(64).map(|t| *t == 0.0).collect();
    (2..=64).find(|&p| z.len() >= 4 * p && z.windows(p + 1).all(|w| w[0] == w[p]) && z[..p].iter().any(|&b| b) && z[..p].iter().any(|&b| !b))
}

/// 交代級数の項の大きさの行き先（[`alternating_limit`]）
enum TermLimit {
    /// 0 に近づく
    Zero,
    /// 0 でない値に近づく（発散する）
    NotZero,
    /// 決められない（1/ln k のようにとても遅く近づく・遠くの項が計算できない）
    Unknown,
}

/// 交代級数 $\sum (-1)^k a_k$ の項の大きさ $\lvert a_k\rvert$ の行き先（#326）。$k - a = 10^4, 10^5, …, 10^{10}$ の $\lvert a_k\rvert$ の、
/// 計算できた最後の 3 つ $v_1, v_2, v_3$ に Aitken の外挿 $c = \frac{v_1 v_3 - v_2^2}{v_1 + v_3 - 2v_2}$ をかける
/// （$c + b k^{-p}$ の形なら、10 倍ずつの点で $c$ がちょうど出る）。$\lvert c\rvert$ が項の大きさの最大の $10^{-6}$ 倍以下なら 0 に近づく。
/// $c$ が 0 から離れていて、$v_3$ がもう $c$ の 1% 以内なら 0 でない値に近づく
fn alternating_limit(eval: &dyn Fn(&[f64]) -> Vec<f64>, a: i64, first: f64) -> TermLimit {
    let ks: Vec<f64> = (4..=10).map(|p| a as f64 + 10f64.powi(p)).collect();
    let v: Vec<f64> = eval(&ks).into_iter().map(f64::abs).take_while(|t| t.is_finite()).collect();
    if v.len() < 3 {
        return TermLimit::Unknown;
    }
    let big = v.iter().fold(first, |m, &t| m.max(t));
    let [v1, v2, v3] = [v[v.len() - 3], v[v.len() - 2], v[v.len() - 1]];
    if v3 <= 1e-12 * big {
        return TermLimit::Zero;
    }
    let d = v1 + v3 - 2.0 * v2;
    let c = if d == 0.0 { v3 } else { (v1 * v3 - v2 * v2) / d };
    if !c.is_finite() {
        return TermLimit::Unknown;
    }
    if c.abs() <= 1e-6 * big {
        TermLimit::Zero
    } else if (v3 - c).abs() <= 0.01 * c.abs() {
        TermLimit::NotZero
    } else {
        TermLimit::Unknown
    }
}

/// 積分の d の文字。番号の付いた変数 dx_1 は、構文木の名前 x1 に
pub(crate) fn numbered_name(d: &str) -> String {
    match d.split_once('_') {
        Some((head, k)) if head.len() == 1 && !k.is_empty() && k.bytes().all(|b| b.is_ascii_digit()) => format!("{head}{k}"),
        _ => d.to_string(),
    }
}

/// 値が定数になる積分 1 つで、中身を計算してよい回数の上限（3 重積分でも 0.5 秒ほどで終わる数）
const CLOSED_BUDGET: u64 = 6_000_000;

/// 入れ子の積分 ∫_{a₀}^{b₀} ∫_{a₁(t₀)}^{b₁(t₀)} … f dt… の、i 段目から内側（`p` は外側の積分の変数の値）
use crate::solve::Quadratic;

/// 領域の条件の式（≥ 0）と、変数ごとの数で書かれた端（[`Expander::region_programs`]）
type RegionPrograms = (Vec<crate::eval::Program>, Vec<(Option<f64>, Option<f64>)>);

/// 入れ子の積分の端: 外側の積分の変数の式か、±∞
enum Bound {
    Prog(crate::eval::Program),
    Inf(f64),
}

/// 式が呼び出す関数の定義の中に、デルタ関数があるか（f(t) = δ(t − 1) の ∫ f(t) dt。開かずに積むと、重さを落として 0 になる）
pub(crate) fn hides_dirac(e: &Expr) -> bool {
    fn inside(e: &Expr, defs: &Defs, seen: &mut Vec<String>) -> bool {
        let mut names = Vec::new();
        let called = RefCell::new(&mut names);
        e.rewrite(&|n| {
            if let Expr::Apply { name, .. } | Expr::Var(name) = n {
                called.borrow_mut().push(name.clone());
            }
            None
        });
        names.into_iter().any(|n| {
            if seen.contains(&n) {
                return false;
            }
            seen.push(n.clone());
            matches!(defs.get(&n), Some(Def::Function { body, .. }) if has_dirac(body) || inside(body, defs, seen))
        })
    }
    inside(e, &current(), &mut Vec::new())
}

/// 1 次式でない δ の積分を、今までの道が断る文
const SIFTED: &str = "デルタ関数を含む積分は、定積分で、δ(1 次式) が項に掛かった形だけ計算できます";

/// 式の中にデルタ関数があるか
pub(crate) fn has_dirac(e: &Expr) -> bool {
    match e {
        Expr::Call(Func::Dirac, _) => true,
        Expr::Binder { body, args, .. } => has_dirac(body) || args.iter().any(has_dirac),
        Expr::Neg(a) => has_dirac(a),
        Expr::Bin(_, a, b) => has_dirac(a) || has_dirac(b),
        Expr::Call(_, args) | Expr::Tuple(args) | Expr::List(args, ..) | Expr::Op { args, .. } | Expr::Apply { args, .. } => args.iter().any(has_dirac),
        _ => false,
    }
}

/// 積分の中身を「デルタ関数の無い部分 r」と「g·δ(u) の項の (g, u)」に分ける。δ が和・差・符号・積と割り算の因子として
/// 1 つずつ出る形だけ（δ どうしの積・関数の中の δ は None）
pub(crate) fn split_dirac(e: &Expr) -> Option<(Expr, Vec<(Expr, Expr)>)> {
    use crate::diff::{add, div, mul, neg, sub};
    if !has_dirac(e) {
        return Some((e.clone(), Vec::new()));
    }
    Some(match e {
        Expr::Call(Func::Dirac, a) if a.len() == 1 && !has_dirac(&a[0]) => (Expr::Num(0.0), vec![(Expr::Num(1.0), a[0].clone())]),
        Expr::Neg(a) => {
            let (r, ds) = split_dirac(a)?;
            (neg(r), ds.into_iter().map(|(g, u)| (neg(g), u)).collect())
        }
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            let (ra, mut da) = split_dirac(a)?;
            let (rb, db) = split_dirac(b)?;
            let minus = *op == BinOp::Sub;
            da.extend(db.into_iter().map(|(g, u)| (if minus { neg(g) } else { g }, u)));
            (if minus { sub(ra, rb) } else { add(ra, rb) }, da)
        }
        Expr::Bin(BinOp::Mul, a, b) if has_dirac(a) != has_dirac(b) => {
            let (d, k) = if has_dirac(a) { (a, b) } else { (b, a) };
            let (r, ds) = split_dirac(d)?;
            (mul(r, (**k).clone()), ds.into_iter().map(|(g, u)| (mul(g, (**k).clone()), u)).collect())
        }
        Expr::Bin(BinOp::Div, a, b) if !has_dirac(b) => {
            let (r, ds) = split_dirac(a)?;
            (div(r, (**b).clone()), ds.into_iter().map(|(g, u)| (div(g, (**b).clone()), u)).collect())
        }
        _ => return None,
    })
}

/// 段・折れ目のある式かもしれないか（⌊・⌋ などを書いているか、名前で呼ぶ関数・記法を使う）
fn hides_steps(e: &Expr) -> bool {
    match e {
        Expr::Neg(a) => hides_steps(a),
        Expr::Bin(_, a, b) => hides_steps(a) || hides_steps(b),
        Expr::Call(_, args) => crate::piecewise::jumps(e) || args.iter().any(hides_steps),
        Expr::Apply { .. } | Expr::Op { .. } => true,
        Expr::Var(n) => crate::expand::current_defs().get(n).is_some(),
        _ => false,
    }
}

/// 式の中に積分（`@int`・`@intset`）があるか
/// 式の中に $\int_a^b$ があるか（関数の引数・場合分けの中も）
/// 積分に掛かる因子 $c\int f\,dx$・$\int f\,dx/c$・$-\int f\,dx$（入れ子の積分も）を、中身へ入れた式。変えなければ None
fn factor_inside(e: &Expr) -> Option<Expr> {
    let into = |whole: &Expr, by: &dyn Fn(Expr) -> Expr, others: &[&Expr]| -> Option<Expr> {
        let whole = factor_inside(whole).unwrap_or_else(|| whole.clone());
        let Expr::Binder { op, var, args, body } = &whole else { return None };
        if op != "int" || args.len() != 2 {
            return None;
        }
        let clash = others.iter().any(|o| o.uses_var(var));
        let name = if clash { fresh_local(&others.iter().copied().chain([&**body]).collect::<Vec<_>>(), &format!("#{var}")) } else { var.clone() };
        let body = if clash { body.substitute(&|v| (v == var).then(|| Expr::Var(name.clone()))) } else { (**body).clone() };
        let body = by(body);
        let body = factor_inside(&body).unwrap_or(body);
        Some(Expr::Binder { op: op.clone(), var: name, args: args.clone(), body: Box::new(body) })
    };
    match e {
        Expr::Neg(a) if has_integral(a) => into(a, &|b| Expr::Neg(Box::new(b)), &[]),
        Expr::Bin(BinOp::Mul, a, b) if has_integral(b) && !has_integral(a) => into(b, &|x| Expr::Bin(BinOp::Mul, a.clone(), Box::new(x)), &[a]),
        Expr::Bin(op @ (BinOp::Mul | BinOp::Div), a, b) if has_integral(a) && !has_integral(b) => into(a, &|x| Expr::Bin(*op, Box::new(x), b.clone()), &[b]),
        _ => None,
    }
}

/// 仮引数 `args` のどれかで微分・極限・積分をする式か（仮引数の文字が、束縛の文字として出る）
fn moved_by(e: &Expr, args: &[String]) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|e| {
        found.set(found.get() || matches!(e, Expr::Binder { var, .. } if args.contains(var)));
        None
    });
    found.get()
}

fn integral_binder(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|e| {
        found.set(found.get() || matches!(e, Expr::Binder { op, .. } if op == "int"));
        None
    });
    found.get()
}

fn has_integral(e: &Expr) -> bool {
    match e {
        Expr::Binder { op, body, args, .. } => op == "int" || has_integral(body) || args.iter().any(has_integral),
        Expr::Op { op, args } => op == "intset" || args.iter().any(has_integral),
        Expr::Neg(a) => has_integral(a),
        Expr::Bin(_, a, b) => has_integral(a) || has_integral(b),
        Expr::Call(_, args) | Expr::Tuple(args) | Expr::List(args, ..) => args.iter().any(has_integral),
        Expr::Apply { args, .. } => args.iter().any(has_integral),
        _ => false,
    }
}

/// 式の値が、どの座標でも 0 か `sign` の向き（−1 なら 0 以下、1 なら 0 以上）にあると形から分かるか
/// （数・その向きの数を含む min（0 以下）・max（0 以上）・符号を変えたもの）。分からなければ false（文書 22 の RC14。
/// 半無限の積分を 0 で分けた後の端 min(b, 0)・max(a, 0)、RC7 の (−∞, 0] の根 min(t₀, 0) をもう一度分けない）
fn surely_signed(e: &Expr, sign: f64) -> bool {
    use crate::functions::Func;
    match e {
        Expr::Num(v) => v * sign >= 0.0,
        Expr::Neg(a) => surely_signed(a, -sign),
        Expr::Call(Func::Min, args) if sign < 0.0 => args.iter().any(|a| surely_signed(a, sign)),
        Expr::Call(Func::Max, args) if sign > 0.0 => args.iter().any(|a| surely_signed(a, sign)),
        Expr::Call(Func::Min | Func::Max, args) => args.iter().all(|a| surely_signed(a, sign)),
        _ => false,
    }
}

/// 経路に沿って続けた多価の関数の名前（文書 6 の Z5 の説明・誤りの文。「√」「√・log」。無ければ「多価関数」）
fn continued_names(names: &[&str]) -> String {
    if names.is_empty() {
        "多価関数".into()
    } else {
        names.join("・")
    }
}

/// 複素数の短い文字列（文言に出す。0.999・1 + 2i・−i）
fn complex_text(z: num_complex::Complex64) -> String {
    let tiny = 1e-9 * z.norm();
    let (re, im) = (if z.re.abs() <= tiny { 0.0 } else { z.re }, if z.im.abs() <= tiny { 0.0 } else { z.im });
    let imag = |v: f64| {
        let s = short_number(v.abs());
        if s == "1" { "i".to_string() } else { format!("{s}i") }
    };
    match (re == 0.0, im == 0.0) {
        (_, true) => short_number(re),
        (true, false) => format!("{}{}", if im < 0.0 { "−" } else { "" }, imag(im)),
        _ => format!("{} {} {}", short_number(re), if im < 0.0 { "−" } else { "+" }, imag(im)),
    }
}

/// 経路のすぐ近くの特異点のための、丸めの誤差の目安（[`crate::contour::NearSingularity::rounding`]）を確かめて、説明を 1 つ書く（文書 6 の Z2）。
/// 値の大きさ（1 より小さければ 1）の 10⁻⁴ 倍より大きければ、値は意味が無いので誤り。10⁻⁸ 倍（極が経路に近い所の目標）より大きければ、
/// 説明に誤差を書く（値を黙って返さない）。そうでなく、経路の長さの 1/100 より近い特異点があれば、そこで区間を分けたと書く
/// 説明に書く、丸めた複素数（4 桁）
fn rough_complex(z: num_complex::Complex64) -> String {
    let r = |v: f64| (v * 1e4).round() / 1e4 + 0.0;
    complex_text(num_complex::Complex64::new(r(z.re), r(z.im)))
}

fn check_rounding(v: num_complex::Complex64, near: &[crate::contour::NearSingularity], place: &str, var: &str, length: f64) -> Result<(), String> {
    let Some(n) = near.iter().filter(|n| !n.on_path).max_by(|a, b| a.rounding.total_cmp(&b.rounding)) else { return Ok(()) };
    let scale = v.norm().max(1.0);
    if n.rounding > 1e-4 * scale {
        return Err(format!(
            "{place}のすぐ近くに特異点 {}があり、丸めの誤差（{} 程度）が大きすぎて値を確かめられません。値を出しません（{place}を少しずらしてください）",
            near_text(var, n),
            crate::sci2(n.rounding)
        ));
    }
    if n.rounding > 1e-8 * scale {
        add_note(&format!("{place}のすぐ近くに特異点 {}があるので、値の誤差は ±{} 程度です（丸めの限界）", near_text(var, n), crate::sci2(n.rounding)));
    } else if let Some(n) = near.iter().find(|n| !n.on_path && n.dist < 1e-2 * length) {
        add_note(&format!("{place}のすぐ近くに特異点 {}があります。その点で積分の区間を分けて計算しました", near_text(var, n)));
    }
    Ok(())
}

/// 分けた点のうち区間の真ん中に近いもの（無ければ端 a）。文言の点に使う
fn cuts_near(cuts: &[f64], a: f64, b: f64) -> f64 {
    cuts.iter().copied().filter(|t| *t > a && *t < b).next().unwrap_or(a)
}

/// 見つけた特異点の説明（「z ≈ 0.999（1 位の極、距離 0.001）」）
fn near_text(var: &str, n: &crate::contour::NearSingularity) -> String {
    format!(
        "{var} ≈ {}（{}、距離 {}）",
        complex_text(n.s.z),
        singular_kind_text(n.s.kind),
        if n.dist >= 1e-4 { short_number(n.dist) } else { crate::sci2(n.dist) }
    )
}

/// 特異点の種類の文字（「1 位の極」）
fn singular_kind_text(k: crate::contour::SingularKind) -> String {
    match k {
        crate::contour::SingularKind::Pole(m) => format!("{m} 位の極"),
        crate::contour::SingularKind::Other => "極でない特異点".into(),
    }
}

/// 数を短く書く（0.3・1.5708・−2）
fn short_number(v: f64) -> String {
    let s = format!("{:.6}", v);
    let s = s.trim_end_matches('0').trim_end_matches('.');
    let s = if s == "-0" { "0" } else { s };
    s.replace('-', "−")
}

/// 中身の値が複素数か（区間 [a, b] の中の 33 点のどれかで、値が数で、虚部が [`crate::eval::as_real`] で捨てられない大きさ）。文書 6 の Z2
fn complex_valued(f: &crate::eval::Program, a: f64, b: f64) -> bool {
    let ts: Vec<f64> = (0..33).map(|k| a + (b - a) * (k as f64 + 0.371) / 33.0).collect();
    let mut vals = vec![num_complex::Complex64::new(0.0, 0.0); ts.len()];
    f.eval_batch(&[&ts], &mut vals);
    vals.iter().any(|v| v.re.is_finite() && v.im.is_finite() && crate::eval::as_real(*v).is_nan())
}

/// 端の検査で値を出せないときの、理由の文（計画 stage2b の 2.2。決めたこと 2: 確かめられないときは、そう書く）
fn trouble_message(var: &str, t: crate::quad::Trouble) -> String {
    use crate::quad::Trouble;
    let near = |at: f64| if short_number(at) == "0" { format!("|{var}|") } else if at < 0.0 { format!("|{var} + {}|", short_number(-at)) } else { format!("|{var} − {}|", short_number(at)) };
    match t {
        Trouble::Diverges { at, power } => format!(
            "積分は発散します（{var} = {} の近くで、中身の大きさが {}^({}) のように大きくなる。−1 乗かそれより速く大きくなると、面積は有限になりません）",
            short_number(at),
            near(at),
            short_number((power * 100.0).round() / 100.0)
        ),
        Trouble::Unsure { at, oscillating: true, .. } => format!(
            "積分が収束するかを確かめられません（{var} = {} の近くで、中身が振動しながら大きくなる）。収束する場合もありますが、数値では確かめられないので値を出しません",
            short_number(at)
        ),
        Trouble::Unsure { at, power, .. } => format!(
            "積分が収束するかを確かめられません（{var} = {} の近くで、中身の大きさが {}^({}) のように大きくなり、−1 乗に近いので収束がとても遅い）。収束する場合もありますが、数値では確かめられないので値を出しません",
            short_number(at),
            near(at),
            short_number((power * 100.0).round() / 100.0)
        ),
        Trouble::TooManyPoints => "中身が発散しうる点（分母が 0 になる所など）が多すぎて、積分を計算できません（区間を短くしてください）".into(),
        Trouble::Unchecked { at } => format!(
            "積分の区間が端の数の大きさに比べて短すぎて、{var} = {} の近くで中身がどう大きくなるかを調べられません。端で発散するかを確かめられないので、値を出しません",
            short_number(at)
        ),
    }
}

///
/// いちばん内側の積分は、外側の変数の値ごとに、中身の式から分かる区間の中の特異点・境目（`moving`。外側の変数で動く。#356）で区間を分ける。
/// 分ける点が無ければ今までどおり 1 区間（値のビットも今までと同じ）。
/// `strong` は、外側の積分を内側の分ける点の重なる所で分けた（#360）ときの内側: 端の置き換えを 2 回重ね、端のすぐ近くの分ける点も残す
fn nested_integral(
    bounds: &[(Bound, Bound)],
    f: &crate::eval::Program,
    moving: &crate::breakpoints::Moving,
    i: usize,
    p: [f64; 3],
    budget: &crate::quad::Budget,
    wide: bool,
    strong: bool,
) -> f64 {
    use num_complex::Complex64 as C;
    let n = bounds.len();
    let at = |b: &Bound| bound_at(b, &p[..i]);
    let (a, b) = (at(&bounds[i].0), at(&bounds[i].1));
    // 外側ほど目標を厳しくする（内側の積分の誤差は、外側の値の誤差として足される）
    let tol = crate::quad::Tol { rel: if n == 1 { 1e-10 } else if i == 0 { 1e-9 } else { 1e-11 }, panels: [[20_000, 0, 0], [400, 200, 0], [200, 100, 100]][n - 1][i], ends: true };
    let integrate = if wide {
        crate::quad::integrate_wide
    } else if strong {
        crate::quad::integrate_ends2
    } else {
        crate::quad::integrate
    };
    if i + 1 == n {
        let cuts = if moving.is_empty() { Vec::new() } else { moving.find_with(&p[..i], a, b, strong).points };
        let near_edge = |t: f64| {
            let d = 4e-12 * (b - a).abs().max(t.abs());
            (t - a).abs() <= d || (t - b).abs() <= d || cuts.iter().any(|c| (t - c).abs() <= d)
        };
        let mut g = |ts: &[f64], out: &mut [f64]| {
            let cols: Vec<Vec<f64>> = (0..n).map(|k| if k == i { ts.to_vec() } else { vec![p[k]; ts.len()] }).collect();
            let inputs: Vec<&[f64]> = cols.iter().map(|c| c.as_slice()).collect();
            let mut vals = vec![C::new(0.0, 0.0); ts.len()];
            f.eval_batch(&inputs, &mut vals);
            for ((o, v), t) in out.iter_mut().zip(&vals).zip(ts) {
                *o = crate::eval::as_real(*v);
                // 分けた点・内側の端のすぐ近く（端の置き換えの点が丸めで端に重なった）の ∞ は、幅 0 の点なので数えない
                // （内側の積分が発散するかは、先に `inner_divergence` が外側の 2 か所で確かめている）。分ける点は、端から
                // 10⁻¹² ほどの所では除かれ、0 の近くでは 0 にそろえられる（`breakpoints::search`）ので、外側の変数が分ける点の
                // 重なる所・分ける点が端から出ていく所のすぐ近くでは、特異点が端や分けた点から 10⁻¹² ほど離れた所に残る（#360）
                if !o.is_finite() && near_edge(*t) {
                    *o = 0.0;
                }
            }
        };
        if cuts.is_empty() || cuts.len() > crate::breakpoints::MAX_POINTS {
            return integrate(&mut g, a, b, tol, budget);
        }
        // 分けた点の間の小区間ごとに積む（端の特異点は、端の置き換え `ends` でなめらかにする）
        let (lo, hi) = (a.min(b), a.max(b));
        let mut edges = vec![lo];
        edges.extend(&cuts);
        edges.push(hi);
        let total: f64 = edges.windows(2).map(|w| integrate(&mut g, w[0], w[1], tol, budget)).sum();
        if a > b { -total } else { total }
    } else {
        // 2 重の積分の外側は、内側の分ける点が重なる・内側の端から出ていく所で分ける（#360）。内側の積分の値はそこで尖る・折れる
        // （∫₋₁¹∫₋₁¹ |x² − y²|^(−1/3) dx dy の y = 0 で |y|^(1/3) の形）。分けたときは、外側も内側も端の置き換えを 2 回重ねる
        // （[`crate::quad::integrate_ends2`]。1 回では尖りと端の特異点の近くで区間の数・計算の回数の上限に届く）。
        // 3 重の積分の真ん中の段は、外側の変数の値ごとに探すことになり重いので、今までどおり分けない。分ける所が無ければ今までと同じ
        let cuts = if n == 2 && !wide && !moving.is_empty() {
            let ends = |t: f64| (bound_at(&bounds[1].0, &[t]), bound_at(&bounds[1].1, &[t]));
            moving.merges(&[], &ends, a, b)
        } else {
            Vec::new()
        };
        let split = !cuts.is_empty();
        let mut g = |ts: &[f64], out: &mut [f64]| {
            for (o, &t) in out.iter_mut().zip(ts) {
                let mut q = p;
                q[i] = t;
                *o = nested_integral(bounds, f, moving, i + 1, q, budget, wide, strong || split);
            }
        };
        if !split {
            return integrate(&mut g, a, b, tol, budget);
        }
        let (lo, hi) = (a.min(b), a.max(b));
        let mut edges = vec![lo];
        edges.extend(&cuts);
        edges.push(hi);
        let total: f64 = edges.windows(2).map(|w| crate::quad::integrate_ends2(&mut g, w[0], w[1], tol, budget)).sum();
        if a > b { -total } else { total }
    }
}

/// 累次積分の端 `b` の値（外側の積分の変数の値 `p`）
fn bound_at(b: &Bound, p: &[f64]) -> f64 {
    let prog = match b {
        Bound::Inf(v) => return *v,
        Bound::Prog(prog) => prog,
    };
    let cols: Vec<[f64; 1]> = p.iter().map(|&v| [v]).collect();
    let inputs: Vec<&[f64]> = cols.iter().map(|c| c.as_slice()).collect();
    let mut out = [num_complex::Complex64::new(0.0, 0.0)];
    prog.eval_batch(&inputs, &mut out);
    crate::eval::as_real(out[0])
}

pub fn gauss_legendre(n: usize) -> (Vec<f64>, Vec<f64>) {
    let mut xs = vec![0.0; n];
    let mut ws = vec![0.0; n];
    for i in 0..n {
        // 根の初期値（チェビシェフの近似）
        let mut x = (std::f64::consts::PI * (i as f64 + 0.75) / (n as f64 + 0.5)).cos();
        let mut dp = 0.0;
        for _ in 0..100 {
            // P_n(x) と P_n'(x) を漸化式で
            let (mut p0, mut p1) = (1.0, x);
            for k in 2..=n {
                let p2 = ((2 * k - 1) as f64 * x * p1 - (k - 1) as f64 * p0) / k as f64;
                p0 = p1;
                p1 = p2;
            }
            dp = n as f64 * (x * p1 - p0) / (x * x - 1.0);
            let dx = p1 / dp;
            x -= dx;
            if dx.abs() < 1e-16 {
                break;
            }
        }
        xs[i] = x;
        ws[i] = 2.0 / ((1.0 - x * x) * dp * dp);
    }
    (xs, ws)
}

/// 等式を解いた結果: (解いた変数, その式) の並びと、残った変数（[`Expander::eliminate`]）
/// 解いた変数と式、残った変数（媒介変数）、1 次式に解けずに残った等式（左辺 − 右辺。残った変数の式）
type Solved = (Vec<(String, Expr)>, Vec<String>, Vec<Expr>);

/// 範囲の上の積分で、媒介変数の領域の上の中身に掛けるもの（[`Expander::measure_of`]）
#[derive(Debug, Clone, Copy, PartialEq)]
enum Measure {
    /// 範囲の次元の大きさ（弧長・面積・体積。`vec` なら F · r′・F · (r_u × r_v)）
    Natural,
    /// 何も掛けない（媒介変数そのものの d）
    Plain,
    /// 曲線の上の dx: 点の i 番目の成分の微分
    Coord(usize),
    /// 曲面の上の dx dy: 法線 r_u × r_v の i 番目の成分（false なら向きが逆）
    Form(usize, bool),
}

/// 等式の左辺と右辺の書き方で、囲む側を右に見て回るときの説明
const CLOCKWISE_NOTE: &str = "この書き方では時計回りです（左辺 < 右辺 の側を左に見る向き）。左辺と右辺を入れ替えると反時計回りになります";

/// 範囲の向きを逆にする印 `; {rev}`（文書 11 の BD6）の扱い。印が無ければ None。向きのある積分（F · dr・F · dS・曲線の上の dx・
/// 曲面の上の dx dy）なら Some(true)（値を −1 倍する）。向きの無い積分（ds・dS・dA・dV・媒介変数の d）なら、値はそのままで
/// 説明「向きに依らない積分です」を足して Some(false)
fn orientation(rev: bool, vec_mode: bool, measure: Measure) -> Option<bool> {
    if !rev {
        return None;
    }
    let oriented = vec_mode || matches!(measure, Measure::Coord(_) | Measure::Form(..));
    if !oriented {
        add_note(UNORIENTED_NOTE);
    }
    Some(oriented)
}

/// 縁の無い曲面（球面・トーラス）の説明（文書 11 の BD6）
/// 説明の文の数（有効 7 桁。末尾の 0 は消す）
fn plain_number(v: f64) -> String {
    if v == 0.0 || !v.is_finite() {
        return if v == 0.0 { "0".into() } else { v.to_string() };
    }
    let a = v.abs();
    let s = if (1e-4..1e10).contains(&a) {
        let digits = (7 - 1 - a.log10().floor() as i32).max(0) as usize;
        let t = format!("{v:.digits$}");
        if t.contains('.') { t.trim_end_matches('0').trim_end_matches('.').to_string() } else { t }
    } else {
        crate::sci2(v)
    };
    s.replace('-', "−")
}

/// 符号付きの数（+8.37758・−6.283185）
fn signed_number(v: f64) -> String {
    let s = plain_number(v);
    if v > 0.0 { format!("+{s}") } else { s }
}

/// 揺れる積分の収束を確かめられないときの理由の始まり
const SLOW_WAVES: &str = "振動の小さくなり方が遅すぎて";
const NO_EDGE_NOTE: &str = "縁がありません（閉じた曲面。値は 0）";

/// 曲面の縁の説明（文書 11 の BD6）
fn edge_note(curves: usize) -> String {
    format!("曲面の縁は {curves} 本の曲線: 向きは面の法線から右ねじ（法線の先から見て反時計回り）")
}

/// 条件が「点 ∈ ∂（媒介変数で書いた集合 ⦃r(u, v) ∣ 条件⦄）」なら、その点の式と条件（文書 11 の BD6）。
/// 名前の集合は定義をたどる。点が変数の組（⦃(x, y, z) ∣ …⦄）の集合は None（等式・不等式で書いた集合の道）
fn boundary_of_image(f: &crate::parser::Formula, sets: crate::logic::SetLookup) -> Option<(Expr, crate::parser::Formula)> {
    use crate::parser::{Formula, SetE};
    let Formula::In(_, SetE::Boundary(inner)) = f else { return None };
    let mut s: SetE = (**inner).clone();
    for _ in 0..32 {
        match s {
            SetE::Named(n) => s = sets(&n)?,
            SetE::Builder { point, cond } => {
                let items: Vec<&Expr> = match &point {
                    Expr::Tuple(items) => items.iter().collect(),
                    e => vec![e],
                };
                let plain = items.iter().all(|e| matches!(e, Expr::Var(_)))
                    && (1..items.len()).all(|i| !items[..i].iter().any(|e| *e == items[i]));
                return (!plain).then(|| (point.clone(), *cond));
            }
            _ => return None,
        }
    }
    None
}

/// 媒介変数 k 個・点の成分 dim 個の範囲の呼び名
fn shape_name(k: usize, dim: usize) -> &'static str {
    match (k, dim) {
        (0, _) => "点",
        (1, 1) => "区間",
        (1, _) => "曲線（媒介変数 1 つ）",
        (2, 2) => "平面の領域",
        (2, _) => "曲面（媒介変数 2 つ）",
        _ => "立体（媒介変数 3 つ）",
    }
}

/// 範囲の条件を、等式（左, 右）とそれ以外に分ける。`x = y = z` は x = y と y = z、`0 ≤ x = y` は 0 ≤ x と x = y
/// 論理式を、積分の範囲の条件の並び（関係の連鎖は `rel:…`、ほかは `Expr::Cond`）にする
fn formula_conditions(f: crate::parser::Formula, out: &mut Vec<Expr>) {
    use crate::parser::Formula;
    match f {
        Formula::And(v) => v.into_iter().for_each(|g| formula_conditions(g, out)),
        Formula::True => {}
        Formula::Chain(c) if !c.rels.is_empty() => out.push(crate::parser::rel_of_chain(c)),
        f => out.push(Expr::Cond(Box::new(f))),
    }
}

/// 積分の範囲が名前の集合の所属 `(x, y) ∈ C` だけのとき（latex.ts は範囲の欄が空の名前をこの形で渡す。2026-12-09 の AB2c の Q10）、
/// C の定義の点と条件。C が曲線・曲面（等式のある `⦃(x, y) ∣ x² + y² = 1⦄`、媒介変数の `⦃(cos t, sin t) ∣ 0 ≤ t ≤ 2π⦄`）のときだけ。
/// 点の変数は範囲の点に付け替える（成分の数が違えば x, y, z の先頭）。領域（等式の無い集合）は None（今までどおり ∈ の条件で積分する）。
/// C が定義されていなければ、範囲の欄か定義の行を書くように言う
pub(crate) fn named_region(vars_e: &Expr, chains: &[Expr], plain_vars: &dyn Fn(&Expr) -> bool) -> Result<Option<(Expr, Vec<Expr>)>, String> {
    use crate::parser::{Formula, SetE};
    let [Expr::Cond(f)] = chains else { return Ok(None) };
    let Formula::In(p, SetE::Named(name)) = &**f else { return Ok(None) };
    if p != vars_e {
        return Ok(None);
    }
    let Some(set) = set_def(name) else {
        return Err(format!("{name} の範囲を、下の欄に書くか、{name}: x^2 + y^2 = 1・{name} = {{(x, y) | …}} のような行で定義してください"));
    };
    let SetE::Builder { point, cond } = &set else { return Ok(None) };
    if !plain_vars(point) {
        // 媒介変数で書いた曲線・曲面
        let mut conds = Vec::new();
        formula_conditions((**cond).clone(), &mut conds);
        return Ok(Some((point.clone(), conds)));
    }
    let k = if let Expr::Tuple(items) = point { items.len() } else { 1 };
    let n = if let Expr::Tuple(items) = vars_e { items.len() } else { 1 };
    let target = if k == n {
        vars_e.clone()
    } else if k <= 3 && k >= 2 {
        Expr::Tuple(["x", "y", "z"][..k].iter().map(|c| Expr::Var((*c).into())).collect())
    } else {
        return Ok(None);
    };
    let mut conds = Vec::new();
    formula_conditions(crate::logic::member(&target, &set, &set_def)?, &mut conds);
    if split_equalities(&conds).0.is_empty() {
        return Ok(None);
    }
    Ok(Some((target, conds)))
}

fn split_equalities(chains: &[Expr]) -> (Vec<(Expr, Expr)>, Vec<Expr>) {
    let mut eqs = Vec::new();
    let mut rest = Vec::new();
    for c in chains {
        match c {
            Expr::Op { op, args } if op.starts_with("rel:") && op.contains('=') => {
                for (j, r) in op.trim_start_matches("rel:").chars().enumerate() {
                    let (l, rr) = (args[j].clone(), args[j + 1].clone());
                    if r == '=' {
                        eqs.push((l, rr));
                    } else {
                        rest.push(Expr::Op { op: format!("rel:{r}"), args: vec![l, rr] });
                    }
                }
            }
            _ => rest.push(c.clone()),
        }
    }
    (eqs, rest)
}

/// 範囲の条件の変数に式を入れる
fn subst_chain(c: &Expr, s: &dyn Fn(&str) -> Option<Expr>) -> Expr {
    match c {
        Expr::Op { op, args } => Expr::Op { op: op.clone(), args: args.iter().map(|e| e.substitute(s)).collect() },
        Expr::Cond(f) => Expr::Cond(Box::new(crate::logic::substitute(f, s))),
        e => e.substitute(s),
    }
}

/// 3 × 3 の行列式（列 cols[j][i]）
fn det3(cols: &[Vec<Expr>]) -> Expr {
    use crate::diff::{add, mul, sub};
    let a = |i: usize, j: usize| cols[j][i].clone();
    let minor = |i: usize, j: usize, k: usize, l: usize| sub(mul(a(i, k), a(j, l)), mul(a(i, l), a(j, k)));
    add(sub(mul(a(0, 0), minor(1, 2, 1, 2)), mul(a(0, 1), minor(1, 2, 0, 2))), mul(a(0, 2), minor(1, 2, 0, 1)))
}

/// 並び替えの全部（3 つまで）
fn permutations(v: &[String]) -> Vec<Vec<String>> {
    if v.len() <= 1 {
        return vec![v.to_vec()];
    }
    let mut out = Vec::new();
    for i in 0..v.len() {
        let mut rest = v.to_vec();
        let first = rest.remove(i);
        for mut p in permutations(&rest) {
            p.insert(0, first.clone());
            out.push(p);
        }
    }
    out
}

/// 数字の添字の付いた名前 `v1` を、(v, 1) に分ける（頭は 1 文字）
pub(crate) fn split_subscript(name: &str) -> Option<(&str, &str)> {
    let first = name.chars().next()?;
    let (head, digits) = name.split_at(first.len_utf8());
    if !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) && first.is_alphabetic() {
        return Some((head, digits));
    }
    // 英字の名前の数字の添字 `omega0`（\omega_0。字句が {omega}_0 を 1 つの名前にする。文書 21 の RD3）
    let cut = name.find(|c: char| c.is_ascii_digit())?;
    let (head, digits) = name.split_at(cut);
    (cut > 1 && head.chars().all(|c| c.is_ascii_alphabetic()) && digits.bytes().all(|b| b.is_ascii_digit())).then_some((head, digits))
}

fn is_ellipsis(e: &Expr) -> bool {
    matches!(e, Expr::Op { op, .. } if op == "ellipsis")
}

/// 項を、深さが log₂ になるように組んで足す・掛ける（左に偏った木にしない）
/// 打ち切った ∞ の和は、表示範囲の点しか調べていない。どこで収束するかを項の比から言えたとき（[`Expander::power_series`]）は要らない
fn warn_outside() {
    if !noted(&|n| n.starts_with("Σ の収束する範囲は")) {
        add_note("表示範囲の外では、まだ収束していないかもしれません");
    }
}

pub(crate) fn balanced(mut terms: Vec<Expr>, op: BinOp) -> Expr {
    while terms.len() > 1 {
        let mut next = Vec::with_capacity(terms.len().div_ceil(2));
        let mut it = terms.into_iter();
        while let Some(a) = it.next() {
            next.push(match it.next() {
                Some(b) => Expr::Bin(op, Box::new(a), Box::new(b)),
                None => a,
            });
        }
        terms = next;
    }
    terms.pop().unwrap_or(Expr::Num(0.0))
}

/// 添字の終わりが無いときの誤りの頭（[`Expander::enumerate`]）
const ENDLESS_INDEX: &str = "Σ・Π の添字 ";

/// [`endless_index`] の頭
pub(crate) const UNDECIDED_INDEX: &str = "決められません: ";

/// 終わりの無い ⋃・⋂ の番号を消せないときの誤り（文書 34 の NS2）
fn endless_index(or: bool, names: &[String]) -> String {
    let n = names.iter().map(|n| screen_name(crate::bound::shown(n))).collect::<Vec<_>>().join(", ");
    let sign = if or { "⋃" } else { "⋂" };
    format!("{UNDECIDED_INDEX}終わりの無い {sign} から番号 {n} を消せません（読めるのは、[1, {n}] のように端が増えていく・減っていくだけの範囲と、{{p/{n} | p ∈ ℤ}} のような分数です。{n} に終わりを付けると並べて調べます）")
}

/// 論理式の中の ⋃・⋂（[`crate::parser::Formula::Big`]）を、添字ごとの「または」「かつ」に展開する（計画 M12 の一部）。
/// 集合の中（内包的表記 {点 | 条件} の条件・集合の演算・点 ∈ 集合 の集合）も開く（文書 11 の PT5。
/// `{(x,y) | 0 ≤ x ≤ 1, ⋀_k …}` を、集合の外に出した `{…} ∩ ⋂_k {…}` と同じ領域の道に乗せる）
pub fn expand_big(f: &crate::parser::Formula, params: &Params) -> Result<crate::parser::Formula, String> {
    use crate::parser::{Formula as F, SetE as S};
    let defs = current();
    let mut x = Expander::new(&defs, params);
    fn set(s: &S, x: &mut Expander) -> Result<S, String> {
        let b = |t: &S, x: &mut Expander| set(t, x).map(Box::new);
        Ok(match s {
            S::Builder { point, cond } => match go(cond, x) {
                Ok(cond) => S::Builder { point: point.clone(), cond: Box::new(cond) },
                // 終わりの無い番号は、消せれば消す（文書 34 の NS2）
                Err(e) => crate::logic::endless::drawn(s, x.params).ok_or(e)?,
            },
            S::Product(parts) => S::Product(parts.iter().map(|p| set(p, x)).collect::<Result<_, _>>()?),
            S::Union(p, q) => S::Union(b(p, x)?, b(q, x)?),
            S::Inter(p, q) => S::Inter(b(p, x)?, b(q, x)?),
            S::Diff(p, q) => S::Diff(b(p, x)?, b(q, x)?),
            S::SymDiff(p, q) => S::SymDiff(b(p, x)?, b(q, x)?),
            S::Complement(p) => S::Complement(b(p, x)?),
            S::Boundary(p) => S::Boundary(b(p, x)?),
            S::Closure(p) => S::Closure(b(p, x)?),
            S::Interior(p) => S::Interior(b(p, x)?),
            S::Exterior(p) => S::Exterior(b(p, x)?),
            // 逆関係・合成・像・逆像（文書 13 の RL4）
            S::Inverse(p) => S::Inverse(b(p, x)?),
            S::Compose(p, q) => S::Compose(b(p, x)?, b(q, x)?),
            S::Image(f, p) => S::Image(f.clone(), b(p, x)?),
            S::Preimage(f, p) => S::Preimage(f.clone(), b(p, x)?),
            S::Class(..) => s.clone(),
            S::Order(op, p, r) => S::Order(*op, b(p, x)?, r.clone()),
            S::Named(_) | S::Finite(_) | S::Interval { .. } | S::Numbers(_) | S::Empty => s.clone(),
        })
    }
    fn go(f: &F, x: &mut Expander) -> Result<F, String> {
        let b = |g: &F, x: &mut Expander| go(g, x).map(Box::new);
        Ok(match f {
            F::Big { or, vars, cond, body } => {
                let names = Expander::index_vars(vars)?;
                // p の慣習（文書 19 の EL14・D22）は ⋃・⋂ の下でも同じ
                let cond = index_condition(if *or { "⋃" } else { "⋂" }, &names, cond)?;
                let values = match x.enumerate(&names, &cond) {
                    Ok(v) => v,
                    Err(e) => {
                        // 集合の ⋃・⋂ そのものの行
                        if let Some(s) = crate::logic::as_set(f).and_then(|s| crate::logic::endless::drawn(&s, x.params)) {
                            return Ok(F::Set(s));
                        }
                        // 終わりはあるが、その値が決まっていない（m にスライダーが無い）ときは、今までの文
                        let endless = names.iter().any(|n| crate::logic::endless::is_endless(n, &cond, x.params));
                        return Err(if endless && e.starts_with(ENDLESS_INDEX) { endless_index(*or, &names) } else { e });
                    }
                };
                let mut parts = Vec::new();
                for vals in values {
                    let g = crate::logic::substitute(body, &|v: &str| names.iter().position(|n| n == v).map(|k| Expr::Num(vals[k])));
                    parts.push(go(&g, x)?);
                }
                if parts.is_empty() {
                    if *or { F::False } else { F::True }
                } else if *or {
                    F::Or(parts)
                } else {
                    F::And(parts)
                }
            }
            F::Not(a) => F::Not(b(a, x)?),
            F::And(v) => F::And(v.iter().map(|g| go(g, x)).collect::<Result<_, _>>()?),
            F::Or(v) => F::Or(v.iter().map(|g| go(g, x)).collect::<Result<_, _>>()?),
            F::Xor(p, q) => F::Xor(b(p, x)?, b(q, x)?),
            F::Iff(p, q) => F::Iff(b(p, x)?, b(q, x)?),
            F::Implies(p, q) => F::Implies(b(p, x)?, b(q, x)?),
            F::Nand(p, q) => F::Nand(b(p, x)?, b(q, x)?),
            F::Nor(p, q) => F::Nor(b(p, x)?, b(q, x)?),
            F::Set(s) => F::Set(set(s, x)?),
            F::In(p, s) => F::In(p.clone(), set(s, x)?),
            // ∃・∀ の中身の ⋃・⋂ も開く（∃・∀ そのものは crate::logic::eliminate が消す。文書 13 の RL3）
            F::Quant { exists, var, range, body } => {
                let range = range.as_ref().map(|s| set(s, x).map(Box::new)).transpose()?;
                F::Quant { exists: *exists, var: var.clone(), range, body: b(body, x)? }
            }
            F::True | F::False | F::Chain(_) | F::Ne(..) => f.clone(),
        })
    }
    go(f, &mut x)
}

/// 等式の片側が `f^(-1)(式)`（f は引数 1 つの関数）だけなら、`f(反対側) = 式` に書き換える（逆関数）
pub fn rewrite_inverse(l: Expr, r: Expr) -> (Expr, Expr) {
    let defs = current();
    let inv = |e: &Expr| -> Option<(String, Expr)> {
        let Expr::Bin(BinOp::Mul, a, arg) = e else { return None };
        let Expr::Bin(BinOp::Pow, f, k) = &**a else { return None };
        let Expr::Var(name) = &**f else { return None };
        let one_arg = match defs.get(name) {
            Some(Def::Function { args, .. }) => args.len() == 1,
            Some(Def::Value(_)) => {
                let params = Params::new();
                let mut x = Expander::new(&defs, &params);
                matches!(x.def_value(name), Ok(Some(Val::Fn { arity: 1, .. })))
            }
            // 区間つきの写像 `g: [0,2] → ℝ, x ↦ x³ + x`（#385 の 6）。集合 B の逆像 g⁻¹(B) は、集合の読みのまま
            Some(Def::Set(_)) => {
                let set = matches!(&**arg, Expr::Var(b) if matches!(defs.get(b), Some(Def::Set(_))));
                let params = Params::new();
                let mut x = Expander::new(&defs, &params);
                !set && matches!(x.set_function(name), Ok(Val::Fn { arity: 1, .. }))
            }
            None => false,
        };
        (k.is_minus_one() && one_arg).then(|| (name.clone(), (**arg).clone()))
    };
    if let Some((f, arg)) = inv(&l) {
        return (Expr::Apply { name: f, primes: 0, args: vec![r] }, arg);
    }
    if let Some((f, arg)) = inv(&r) {
        return (arg, Expr::Apply { name: f, primes: 0, args: vec![l] });
    }
    (l, r)
}

/// `a`（`H_4`）が、番号つきの集合の族の頭 `H_(n)` の 1 つか
fn member_of(head: &str, a: &str) -> bool {
    let base = a.trim_end_matches(|c: char| c.is_ascii_digit());
    let family = head.split_once("_(").map(|(b, _)| set_def_name(b));
    base.len() < a.len() && family.is_some_and(|f| f == base.trim_end_matches('_'))
}

/// 定義した関数 `name` の引数の数（`f(x, y) = …` も、合成 `h = f ∘ g` も）。関数でなければ None（文書 3 の I1 の IFS の写像）
pub fn function_arity(name: &str) -> Option<usize> {
    let defs = current();
    match defs.get(name) {
        Some(Def::Function { args, .. }) => Some(args.len()),
        Some(Def::Value(_)) => {
            let params = Params::new();
            let mut x = Expander::new(&defs, &params);
            match x.def_value(name) {
                Ok(Some(Val::Fn { arity, .. })) => Some(arity),
                _ => None,
            }
        }
        _ => None,
    }
}

/// 定義した関数（`f(x) = …`・`h = f ∘ g`）の、引数の数と値の成分の数（値が組ならその長さ）。関数でなければ None（文書 13 の RL4 の像・逆像）
pub fn function_sides(name: &str) -> Option<(usize, usize)> {
    let defs = current();
    if !matches!(defs.get(name), Some(Def::Function { .. } | Def::Value(_))) {
        return None;
    }
    let params = Params::new();
    let mut x = Expander::new(&defs, &params);
    match x.def_value(name) {
        Ok(Some(Val::Fn { arity, body })) => Some((arity, if let Expr::Tuple(items) = &body { items.len() } else { 1 })),
        _ => None,
    }
}

/// 定義した関数の中身（ほかの関数を開いた後の式）。関数でなければ None
pub(crate) fn function_body(name: &str) -> Option<Expr> {
    let defs = current();
    if !matches!(defs.get(name), Some(Def::Function { .. })) {
        return None;
    }
    let params = Params::new();
    match Expander::new(&defs, &params).def_value(name) {
        Ok(Some(Val::Fn { body, .. })) => Some(body),
        _ => None,
    }
}

/// もう定義してある関数の名前を左辺に書いた行か（`f(x, y) = x² + y²` が別の行にあるときの `f(x, y) = 4`）。
/// 定義でなく、方程式（等高線 x² + y² = 4）として読む
pub fn repeated_definition(source: &str) -> bool {
    current().repeated.iter().any(|l| l == source.trim())
}

/// 定義の行（左辺が `f(x, y)`（定義と同じ仮引数）か、引数の無い定義の名前）なら、(名前, 引数の数, 値が組か)。
/// 展開できない定義（自分自身を使うなど）は、引数の数だけ返す（描くときに誤りが出る）
pub fn definition_line(l: &Expr) -> Option<(String, usize, bool)> {
    let defs = current();
    let name = match l {
        Expr::Apply { name, primes: 0, args } => match defs.get(name) {
            Some(Def::Function { args: formal, .. })
                if args.len() == formal.len() && args.iter().zip(formal).all(|(a, f)| matches!(a, Expr::Var(v) if v == f)) =>
            {
                name
            }
            _ => return None,
        },
        Expr::Var(name) if matches!(defs.get(name), Some(Def::Value(_))) => name,
        _ => return None,
    };
    let params = Params::new();
    let mut x = Expander::new(&defs, &params);
    Some(match x.def_value(name) {
        Ok(Some(Val::Fn { arity, body })) => (name.clone(), arity, matches!(body, Expr::Tuple(_))),
        _ => (
            name.clone(),
            match defs.get(name) {
                Some(Def::Function { args, .. }) => args.len(),
                _ => 0,
            },
            false,
        ),
    })
}

/// 係数を、小さい分母の分数で書けるなら分数で（1/6・−3/2）。書けなければ有効 6 桁
fn coefficient_text(v: f64) -> (bool, String) {
    let neg = v < 0.0;
    let a = v.abs();
    // 連分数で、値が浮動小数点の誤差の範囲で一致する分数を探す（e・π のような数は分数にしない）
    let (mut h0, mut h1, mut k0, mut k1) = (0.0f64, 1.0f64, 1.0f64, 0.0f64);
    let mut x = a;
    let mut frac = None;
    for _ in 0..30 {
        let q = x.floor();
        let (h2, k2) = (q * h1 + h0, q * k1 + k0);
        // 分母は 10⁷ まで。分子が 1000 以下なら分母は 10¹⁸ まで（1/20! のような階乗の逆数も分数で出す）。
        // 分子も分母も大きい分数（4551459/808579796）は、無理数をたまたま近似しただけなので使わない
        if k2 > 1e18 || h2 > 1e7 || (k2 > 1e7 && h2 > 1000.0) {
            break;
        }
        (h0, h1, k0, k1) = (h1, h2, k1, k2);
        if (h1 / k1 - a).abs() <= 4e-16 * a.max(1e-300) {
            frac = Some((h1, k1));
            break;
        }
        let r = x - q;
        if r < 1e-15 {
            break;
        }
        x = 1.0 / r;
    }
    let text = match frac {
        Some((h, k)) if k == 1.0 => format!("{h}"),
        Some((h, k)) => format!("{h}/{k}"),
        // 小さすぎる・大きすぎる数は、有効 6 桁の指数表記（2.50521×10⁻⁸）
        None if a != 0.0 && (a < 1e-3 || a >= 1e7) => {
            let e = a.log10().floor() as i32;
            let m = format!("{:.5}", a / 10f64.powi(e));
            let m = m.trim_end_matches('0').trim_end_matches('.');
            let sup: String = e.to_string().chars().map(|c| if c == '-' { '⁻' } else { "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().nth(c.to_digit(10).unwrap() as usize).unwrap() }).collect();
            format!("{m}×10{sup}")
        }
        None => {
            let s = format!("{a:.6}");
            s.trim_end_matches('0').trim_end_matches('.').to_string()
        }
    };
    (neg, text)
}

/// 上付きの数字（² ³ …）
fn superscript(n: usize) -> String {
    if n == 1 {
        return String::new();
    }
    n.to_string().chars().map(|c| "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().nth(c.to_digit(10).unwrap() as usize).unwrap()).collect()
}

/// Γ(a)/Γ(b)（a, b が数だけの式。172!/171! など）を [`gamma_ratio`] の値にする（#204）。
/// どちらの Γ もあふれても比は有限。整数の階乗の比は正確に（5!/3! = 20）
fn fold_gamma_ratios(e: &Expr, params: &Params) -> Expr {
    use crate::functions::Func;
    // 数だけの式に限る（パラメータを使う比を数に畳むと、使ったパラメータが分からなくなり、スライダーを動かしても描き直されない）
    let _ = params;
    let none = Params::new();
    let value = |x: &Expr| -> Option<f64> {
        let p = crate::eval::Program::compile_with(x, &[], &none).ok()?;
        let mut out = [num_complex::Complex64::new(0.0, 0.0)];
        p.eval_batch(&[], &mut out);
        (out[0].im == 0.0).then_some(out[0].re)
    };
    e.rewrite(&|n| match n {
        Expr::Bin(BinOp::Div, a, b) => match (&**a, &**b) {
            (Expr::Call(Func::Gamma, x), Expr::Call(Func::Gamma, y)) if x.len() == 1 && y.len() == 1 => {
                gamma_ratio(value(&x[0])?, value(&y[0])?).filter(|r| !crate::diff::exact_only() || r.fract() == 0.0 && *r < 9e15).map(Expr::Num)
            }
            _ => None,
        },
        _ => None,
    })
}

/// Γ(p)/Γ(q)（p, q > 0）。p − q が 0〜1000 の整数なら q (q + 1) ⋯ (p − 1) を桁を保って掛け（5!/3! = 20 ちょうど）、
/// そうでなければ exp(ln Γ(p) − ln Γ(q))。整数でなく、どちらの Γ もあふれない（171 未満）なら None（今までどおり割る）
fn gamma_ratio(p: f64, q: f64) -> Option<f64> {
    let d = p - q;
    let integers = p == p.round() && q == q.round();
    if !(p.is_finite() && q.is_finite()) || (p < 171.0 && q < 171.0 && !integers) || p <= 0.0 || q <= 0.0 {
        return None;
    }
    if d == d.round() && d.abs() <= 1000.0 {
        let factors: Vec<f64> = (0..d.abs() as usize).map(|k| q.min(p) + k as f64).collect();
        let prod = crate::accurate::product(&factors);
        return Some(if d >= 0.0 { prod } else { 1.0 / prod });
    }
    let lg = |v: f64| crate::special::log_gamma(num_complex::Complex64::new(v, 0.0)).re;
    Some((lg(p) - lg(q)).exp())
}

/// 切り口を探す標本の間隔より細かく波打つ領域の積分の知らせ（[`Expander::edge_waves`]）
const EDGE_WAVES: &str = "領域の境目が細かく波打つので、標本で探した範囲の上の近似です（細い部分を見落としているかもしれません）";

/// 式 e の、点 `at`（変数 `names`）での値と、まわりからの極限。変数とパラメータのほかに文字が残れば None
/// var の多項式か（係数は var を含まない式でよい。累乗は 0 以上の整数の定数だけ）
/// 差分のテイラーの道（`difference`）で、1 階の導関数の式の節の数がこれを超えたら係数の展開に切り替える（#346）
const TAYLOR_DIFF_NODES: usize = 4_000;

/// 多項式 e（[`is_polynomial_in`]）の var についての係数 c₀, c₁, …（係数は var を含まない式）。
/// 次数が 1024 を超えるか、係数の式が大きくなりすぎれば None
pub(crate) fn polynomial_coefficients(e: &Expr, var: &str) -> Option<Vec<Expr>> {
    use crate::diff::{add, div, mul, neg, sub};
    const MAX_DEGREE: usize = 1024;
    const MAX_COEF_NODES: usize = 200_000;
    fn times(p: &[Expr], q: &[Expr]) -> Option<Vec<Expr>> {
        if p.len() + q.len() - 1 > MAX_DEGREE + 1 {
            return None;
        }
        let mut out = vec![Expr::Num(0.0); p.len() + q.len() - 1];
        for (i, a) in p.iter().enumerate() {
            for (j, b) in q.iter().enumerate() {
                out[i + j] = add(std::mem::replace(&mut out[i + j], Expr::Num(0.0)), mul(a.clone(), b.clone()));
            }
        }
        (out.iter().map(Expr::node_count).sum::<usize>() <= MAX_COEF_NODES).then_some(out)
    }
    fn zip(p: Vec<Expr>, q: Vec<Expr>, f: fn(Expr, Expr) -> Expr) -> Vec<Expr> {
        let n = p.len().max(q.len());
        let (mut p, mut q) = (p.into_iter(), q.into_iter());
        (0..n).map(|_| f(p.next().unwrap_or(Expr::Num(0.0)), q.next().unwrap_or(Expr::Num(0.0)))).collect()
    }
    if !e.uses_var(var) {
        return Some(vec![e.clone()]);
    }
    Some(match e {
        Expr::Var(_) => vec![Expr::Num(0.0), Expr::Num(1.0)],
        Expr::Neg(a) => polynomial_coefficients(a, var)?.into_iter().map(neg).collect(),
        Expr::Bin(BinOp::Add, a, b) => zip(polynomial_coefficients(a, var)?, polynomial_coefficients(b, var)?, add),
        Expr::Bin(BinOp::Sub, a, b) => zip(polynomial_coefficients(a, var)?, polynomial_coefficients(b, var)?, sub),
        Expr::Bin(BinOp::Mul, a, b) => times(&polynomial_coefficients(a, var)?, &polynomial_coefficients(b, var)?)?,
        Expr::Bin(BinOp::Div, a, b) if !b.uses_var(var) => polynomial_coefficients(a, var)?.into_iter().map(|c| div(c, (**b).clone())).collect(),
        Expr::Bin(BinOp::Pow, a, b) => {
            let Expr::Num(n) = **b else { return None };
            if !(n >= 0.0 && n.fract() == 0.0 && n <= 64.0) {
                return None;
            }
            let base = polynomial_coefficients(a, var)?;
            let (mut out, mut sq, mut n) = (vec![Expr::Num(1.0)], base, n as u32);
            while n > 0 {
                if n & 1 == 1 {
                    out = times(&out, &sq)?;
                }
                n >>= 1;
                if n > 0 {
                    sq = times(&sq, &sq)?;
                }
            }
            out
        }
        _ => return None,
    })
}

/// 多項式 f の $f(x + s) - f(x) = \sum_{j \ge 1} s^j \sum_m \binom{m+j}{j} c_{m+j} x^m$（係数 c は [`polynomial_coefficients`]。#346）。
/// 内側の和はホーナー法で
fn polynomial_shift(f: &Expr, var: &str, by: &Expr) -> Option<Expr> {
    use crate::diff::{add, mul};
    let c = polynomial_coefficients(f, var)?;
    let x = Expr::Var(var.to_string());
    let degree = c.len() - 1;
    let mut sum = Expr::Num(0.0);
    for j in (1..=degree).rev() {
        // C(m + j, j)（m = 0, 1, …）
        let mut binom = vec![1.0f64; degree - j + 1];
        for m in 1..binom.len() {
            binom[m] = binom[m - 1] * (m + j) as f64 / m as f64;
        }
        let mut d = Expr::Num(0.0);
        for m in (0..=degree - j).rev() {
            d = add(mul(d, x.clone()), mul(Expr::Num(binom[m]), c[m + j].clone()));
        }
        // Σ_j s^j d_j もホーナー法で: s (d₁ + s (d₂ + …))
        sum = mul(add(d, sum), by.clone());
    }
    (sum.node_count() <= MAX_NODES).then_some(sum)
}

pub(crate) fn is_polynomial_in(e: &Expr, var: &str) -> bool {
    if !e.uses_var(var) {
        return true;
    }
    match e {
        Expr::Var(_) => true,
        Expr::Neg(a) => is_polynomial_in(a, var),
        Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => is_polynomial_in(a, var) && is_polynomial_in(b, var),
        Expr::Bin(BinOp::Div, a, b) => is_polynomial_in(a, var) && !b.uses_var(var),
        Expr::Bin(BinOp::Pow, a, b) => {
            matches!(**b, Expr::Num(n) if n >= 0.0 && n.fract() == 0.0 && n <= 64.0) && is_polynomial_in(a, var)
        }
        _ => false,
    }
}

/// 場合分け f の境目 `a`（値は `at`）での k 階の導関数を、隣の枝の式のまま（印の無い式。厳密の道が読める）で返す。
/// 端（片側にだけ枝がある $0\le t\le 1$ の 0）はその枝の導関数、両側に枝があれば、値と k 階までの導関数が厳密に等しいときだけ。
/// 決まらなければ None（呼ぶ側が数値の極限で答える）
fn branch_derivative(f: &Expr, var: &str, k: usize, at: f64, a: &Expr, params: &Params) -> Option<Expr> {
    use crate::functions::Func;
    let Expr::Call(Func::Piece, args) = f else { return None };
    let branch = |x: f64| -> Option<usize> {
        let values: Vec<f64> = args.iter().map(|e| point_check(e, &[var], &[x], params).map_or(f64::NAN, |(v, _)| if v.im == 0.0 { v.re } else { f64::NAN })).collect();
        crate::functions::piece_index(args.len(), |i| values[i])
    };
    let h = 1e-7 * at.abs().max(1.0);
    let (left, right) = (branch(at - h), branch(at + h));
    let own = branch(at)?;
    // 枝 i の j 階の導関数の、点での式（折れ目・段差の印や場合分けが残る枝は、ここでは決めない）
    let value = |i: usize, j: usize| -> Option<Expr> {
        let d = if j == 0 { args[i].clone() } else { crate::diff::diff_n_marked(&args[i], var, j).ok()? };
        let marked = std::cell::Cell::new(false);
        let _ = d.rewrite(&|n| {
            if matches!(n, Expr::Call(Func::Guard | Func::Piece, _)) {
                marked.set(true);
            }
            None
        });
        (!marked.get()).then(|| d.substitute(&|v| (v == var).then(|| a.clone())))
    };
    let same = |i: usize, l: usize, j: usize| -> Option<()> {
        if i == l {
            return Some(());
        }
        let gap = crate::claim::combined_value(&crate::diff::sub(value(i, j)?, value(l, j)?), params)?;
        matches!(gap.expr, Expr::Num(0.0)).then_some(())
    };
    let near = left.or(right)?;
    same(own, near, 0)?;
    if let (Some(l), Some(r)) = (left, right) {
        for j in 0..=k {
            same(l, r, j)?;
        }
    }
    value(near, k)
}

/// 1 変数の式 e の点 a での値と、まわりからの極限（[`crate::series::near`]）。`near` が極限を決められないとき
/// （$\frac{e^x - 1}{x}$ の導関数のように、桁落ちで差が底に向かって縮まない）は、片側ごとに $h = 2^{-k}$ の値を
/// 4 点ずつ $h \to 0$ へ外挿し（ネヴィル）、続く 3 つの外挿値が相対 10⁻⁶ でそろう所（h の大きい側から初めての区間）を片側の極限とする（#345）。
/// `near` の極限の誤差の見積もりが大きいときも同じ（外挿で決まらなければ `near` の答えのまま）
pub(crate) fn point_near(e: &Expr, var: &str, at: f64, params: &Params) -> Option<(num_complex::Complex64, crate::series::Near)> {
    use crate::series::Near;
    use num_complex::Complex64 as C;
    let (value, near) = point_check(e, &[var], &[at], params)?;
    match near {
        Near::Unknown => {}
        // 極限の誤差の見積もりが大きい（2 階の導関数の桁落ちなど）ときも、外挿で求め直す
        Near::Limit(l, err) if err > 1e-9 * l.norm().max(1.0) => {}
        _ => return Some((value, near)),
    }
    let prog = crate::eval::Program::compile_with(e, &[var], params).ok()?;
    const N: usize = 36;
    let s = at.abs().max(1.0);
    let side = |sign: f64| -> Option<(C, f64)> {
        let hs: Vec<f64> = (1..=N).map(|k| s * 0.5f64.powi(k as i32)).collect();
        let xs: Vec<f64> = hs.iter().map(|h| at + sign * h).collect();
        let mut v = vec![C::new(0.0, 0.0); N];
        prog.eval_batch(&[&xs], &mut v);
        // 4 点 (h_k, …, h_{k+3}) を通る 3 次式の h = 0 での値
        let extrapolate = |k: usize| -> C {
            let mut p: Vec<C> = v[k..k + 4].to_vec();
            let h = &hs[k..k + 4];
            for m in 1..4 {
                for i in 0..4 - m {
                    p[i] = (p[i + 1] * h[i] - p[i] * h[i + m]) / (h[i] - h[i + m]);
                }
            }
            p[0]
        };
        let r: Vec<C> = (0..N - 3).map(extrapolate).collect();
        let finite = |c: &C| c.re.is_finite() && c.im.is_finite();
        // h の大きい側から見て、そろう所が初めて続く区間の中でいちばんそろう所（小さい h では桁落ちの雑音が増え、
        // さらに小さい h で値がたまたま一定になる所（どれも 0 など）は使わない）
        let mut best: Option<(C, f64)> = None;
        for w in r.windows(3) {
            let spread = (w[1] - w[0]).norm().max((w[2] - w[1]).norm());
            if w.iter().all(finite) && spread <= 1e-6 * w[1].norm().max(1.0) {
                if best.is_none_or(|(_, e)| spread < e) {
                    best = Some((w[1], spread));
                }
            } else if best.is_some() {
                break;
            }
        }
        best
    };
    let (Some((l, el)), Some((r, er))) = (side(-1.0), side(1.0)) else { return Some((value, near)) };
    let err = el.max(er) + 1e-12 * l.norm().max(r.norm());
    Some((value, if (l - r).norm() > 10.0 * err + 1e-9 * l.norm().max(1.0) { Near::Jump(l, r) } else { Near::Limit((l + r) / 2.0, err) }))
}

fn point_check(e: &Expr, names: &[&str], at: &[f64], params: &Params) -> Option<(num_complex::Complex64, crate::series::Near)> {
    let prog = crate::eval::Program::compile_with(e, names, params).ok()?;
    let cols: Vec<[f64; 1]> = at.iter().map(|v| [*v]).collect();
    let inputs: Vec<&[f64]> = cols.iter().map(|c| c.as_slice()).collect();
    let mut out = [num_complex::Complex64::new(0.0, 0.0)];
    prog.eval_batch(&inputs, &mut out);
    Some((out[0], crate::series::near(&prog, at)))
}

/// テイラー多項式の、展開点 $\mathbf a$ での $\partial^\alpha f$ の値（#116）。`value` は記号微分した式に $\mathbf a$ を入れた値、
/// `near` はまわりからの極限。
/// - 0 階: $f(\mathbf a)$ が数でなければ作れない。1 次以上なら $f$ が $\mathbf a$ で連続（極限 = 値）であること
/// - 1 階以上: 極限があること。値は極限（1 つ下の導関数が連続で、導関数に極限があれば、導関数の値はその極限。
///   1 点だけ値を決めた場合分け `{1, x = 0; sin(x)/x}` を記号微分すると、決めた枝の導関数 0 が入るので、値でなく極限を使う）。
///   極限が無ければ（左右で違う・発散する）、その階の導関数は存在しない
fn taylor_value(
    alpha: &[usize],
    names: &[String],
    a: &[f64],
    value: num_complex::Complex64,
    near: crate::series::Near,
    n: usize,
) -> Result<num_complex::Complex64, String> {
    use crate::series::Near;
    let num = |v: num_complex::Complex64| {
        if v.im.abs() <= 1e-12 * v.re.abs().max(1.0) {
            crate::critical::num_text(v.re)
        } else {
            format!("{} {} {}i", crate::critical::num_text(v.re), if v.im < 0.0 { "−" } else { "+" }, crate::critical::num_text(v.im.abs()))
        }
    };
    let at = if names.len() == 1 {
        format!("{} = {}", names[0], crate::critical::num_text(a[0]))
    } else {
        format!("({}) = ({})", names.join(", "), a.iter().map(|v| crate::critical::num_text(*v)).collect::<Vec<_>>().join(", "))
    };
    let degree: usize = alpha.iter().sum();
    let name = if names.len() == 1 {
        match degree {
            0 => "f".to_string(),
            1 => "f′".to_string(),
            2 => "f″".to_string(),
            3 => "f‴".to_string(),
            d => format!("f⁽{}⁾", superscript(d)),
        }
    } else if degree == 0 {
        "f".to_string()
    } else {
        let den: String = alpha.iter().zip(names).filter(|(a, _)| **a > 0).map(|(a, v)| format!("∂{v}{}", if *a > 1 { superscript(*a) } else { String::new() })).collect();
        format!("∂{}f/{den}", if degree > 1 { superscript(degree) } else { String::new() })
    };
    let finite = |v: num_complex::Complex64| v.re.is_finite() && v.im.is_finite();
    let fails_from = |d: usize| {
        if d == 0 {
            "テイラー多項式は作れません".to_string()
        } else {
            format!("{d} 次以上のテイラー多項式は作れません（{} 次までなら作れます）", d - 1)
        }
    };
    // 「{at} で {name} …ので」の …
    let why = |near: Near, name: &str| match near {
        Near::Jump(l, r) if names.len() == 1 => format!("{at} で {name} の左の極限 {} と右の極限 {} が違う", num(l), num(r)),
        Near::Jump(l, r) => format!("{at} で {name} の極限が、近づく向きによって違う（{} と {}）", num(l), num(r)),
        Near::Diverges => format!("{at} に近づくと {name} が発散する"),
        _ => format!("{at} で {name} の極限が求まらない（振動する・片側で値が無いなど）"),
    };
    if degree == 0 {
        if !finite(value) {
            let hint = match near {
                Near::Limit(l, _) => format!("。{at} に近づくときの極限は {} なので、場合分けで値を決めれば展開できます", num(l)),
                _ => String::new(),
            };
            return Err(format!("{at} で f の値がありません（∞ や未定義）。テイラー多項式は、展開点で値のある関数で作ります{hint}"));
        }
        if n == 0 {
            return Ok(value);
        }
        return match near {
            Near::Limit(l, err) if (l - value).norm() <= 10.0 * err + 1e-12 * l.norm() => Ok(value),
            Near::Limit(l, _) => Err(format!("{at} で f が連続でない（値 {}、極限 {}）ので、{}", num(value), num(l), fails_from(1))),
            near => Err(format!("{}ので f は連続でなく、{}", why(near, "f"), fails_from(1))),
        };
    }
    match near {
        Near::Limit(l, err) if finite(value) && (l - value).norm() <= 10.0 * err + 1e-12 * l.norm() => Ok(value),
        Near::Limit(l, _) => Ok(l),
        Near::Unknown if !finite(value) => Err(format!("{at} のまわりで {name} の値を計算できないので、{}", fails_from(degree))),
        Near::Unknown => Err(format!("{}ので、{name} が存在するかを確かめられません。{}", why(near, &name), fails_from(degree))),
        near => Err(format!("{}ので、{name} は存在しません。{}", why(near, &name), fails_from(degree))),
    }
}

/// 説明に出すテイラー多項式（`T₃(x) = x − x³/6`、`T₂(x, y) = 1 + (x − 1) + …`）
pub(crate) fn taylor_text(n: usize, names: &[String], centers: &[f64], terms: &[(Vec<usize>, num_complex::Complex64)]) -> String {
    let sub: String = n.to_string().chars().map(|c| "₀₁₂₃₄₅₆₇₈₉".chars().nth(c.to_digit(10).unwrap() as usize).unwrap()).collect();
    let shift = |i: usize, wrap: bool| -> String {
        let c = centers[i];
        if c == 0.0 {
            names[i].clone()
        } else {
            let (neg, t) = coefficient_text(c);
            let s = format!("{} {} {t}", names[i], if neg { "+" } else { "−" });
            if wrap { format!("({s})") } else { s }
        }
    };
    let mut out = String::new();
    for (alpha, c) in terms {
        let v = c.re;
        if v.abs() < 1e-14 {
            continue;
        }
        let factors: Vec<usize> = (0..alpha.len()).filter(|&i| alpha[i] > 0).collect();
        let mono: String = factors
            .iter()
            .map(|&i| {
                format!("{}{}", shift(i, true), superscript(alpha[i]))
            })
            .collect();
        let (neg, t) = coefficient_text(v);
        let body = if mono.is_empty() {
            t
        } else if t == "1" {
            mono
        } else if let Some((p, q)) = t.split_once('/') {
            if p == "1" { format!("{mono}/{q}") } else { format!("{p}{mono}/{q}") }
        } else {
            format!("{t}{mono}")
        };
        if out.is_empty() {
            out = if neg { format!("−{body}") } else { body };
        } else {
            out.push_str(if neg { " − " } else { " + " });
            out.push_str(&body);
        }
    }
    if out.is_empty() {
        out = "0".into();
    }
    format!("T{sub}({}) = {out}", names.join(", "))
}

/// 集合の上の Σ・Π の添字の候補（展開の `keep_satisfying`）
enum Candidates {
    /// 書き並べた組・素数（全部並べてある）
    List(Vec<Vec<f64>>),
    /// 添字ごとの整数の範囲 lo[k], …, lo[k] + sizes[k] − 1 の全部の組（番号から作る。最後の添字がいちばん速く変わる）
    Grid { lo: Vec<f64>, sizes: Vec<f64> },
}

impl Candidates {
    fn len(&self) -> u64 {
        match self {
            Candidates::List(v) => v.len() as u64,
            Candidates::Grid { sizes, .. } => {
                let total: f64 = sizes.iter().product();
                if total >= u64::MAX as f64 { u64::MAX } else { total as u64 }
            }
        }
    }

    /// 鍵に使う形（並べた組は数と最初・最後だけ。中身は頼みの鍵（式・定義）で決まる）
    fn shape(&self) -> String {
        match self {
            Candidates::List(v) => format!("list {} {:?} {:?}", v.len(), v.first(), v.last()),
            Candidates::Grid { lo, sizes } => format!("grid {lo:?} {sizes:?}"),
        }
    }

    /// 番号 `idx` の組
    fn get(&self, idx: u64) -> Vec<f64> {
        match self {
            Candidates::List(v) => v[idx as usize].clone(),
            Candidates::Grid { lo, sizes } => {
                let mut rest = idx;
                let mut vals = vec![0.0; lo.len()];
                for k in (0..lo.len()).rev() {
                    let size = sizes[k] as u64;
                    vals[k] = lo[k] + (rest % size) as f64;
                    rest /= size;
                }
                vals
            }
        }
    }
}

/// 複素数の中身の積分 $\int_{lo}^{hi} g\,dt$ を、点ごとに積む節の組 $\int\operatorname{Re}g + i\int\operatorname{Im}g$ にする（`kind` は [`crate::pointwise::integral`] の 3 つ目の引数）
fn point_parts(var: &str, lo: &Expr, hi: &Expr, g: &Expr, kind: f64) -> Expr {
    use crate::functions::Func;
    let local = fresh_local(&[lo, hi, g], "#int");
    let inner = g.substitute(&|v: &str| (v == var).then(|| Expr::Var(local.clone())));
    let part = |f: Func| Expr::Binder {
        op: crate::pointwise::integral::OP.into(),
        var: local.clone(),
        args: vec![lo.clone(), hi.clone(), Expr::Num(kind)],
        body: Box::new(Expr::Call(f, vec![inner.clone()])),
    };
    crate::diff::add(part(Func::Re), crate::diff::mul(part(Func::Im), Expr::Const(crate::parser::Constant::I)))
}

/// 整数の条件 $\sin\pi u=0$（`logic.rs` の ℤ の書き直し）の、最も近い整数との差 $|u-\operatorname{round}u|$。
/// 倍精度の $\sin2\pi$ は 0 にならず、場合分けで「2 は整数でない」と選んでいた
fn whole_gap(l: &Expr, r: &Expr) -> Option<Expr> {
    use crate::functions::Func;
    use crate::parser::Constant;
    let (Expr::Call(Func::Sin, a), Expr::Num(0.0)) = (l, r) else { return None };
    let [Expr::Bin(BinOp::Mul, p, q)] = a.as_slice() else { return None };
    let u = match (&**p, &**q) {
        (Expr::Const(Constant::Pi), u) | (u, Expr::Const(Constant::Pi)) => u,
        _ => return None,
    };
    let near = Expr::Call(Func::Round, vec![u.clone()]);
    Some(Expr::Call(Func::Abs, vec![Expr::Bin(BinOp::Sub, Box::new(u.clone()), Box::new(near))]))
}

/// 数論の関数 1 文字の呼び出しを、その関数に。読み方も残す
fn read_letter(call: &crate::parser::SubCall, found: crate::arith::Letter) -> Expr {
    let head = crate::ellipsis::tex_of(&Expr::Var(call.name.into()));
    let head = match call.sub {
        Some(sub) => format!("{head}_{{{}}}", crate::ellipsis::tex_of(sub)),
        None => head,
    };
    crate::ellipsis::record_note(format!(r"{head}\ \text{{を{}（{}）と読みました}}", found.what, found.func.names()[0]));
    let first = call.sub.cloned().or(found.before.map(Expr::Num));
    Expr::Call(found.func, first.into_iter().chain(call.args.iter().cloned()).collect())
}

/// 式の中の $\varphi(n)$・$\sigma_2(n)$ などを、数論の関数に。その名前を決めた行があれば、そのまま
pub(crate) fn with_arithmetic(e: &Expr, params: &Params) -> Expr {
    let defs = current_defs();
    e.rewrite(&|x| {
        let Expr::Op { op, args } = x else { return None };
        let call = (op == crate::parser::SUBCALL).then(|| crate::parser::SubCall::of(args))??;
        let own = |n: &str| params.contains_key(n) || defs.get(n).is_some() || defs.lists.contains_key(n) || defs.seq(n).is_some() || defs.views.mentions(n);
        if call.sup.is_some() || own(call.name) || crate::equation::coord_index(call.name).is_some() {
            return None;
        }
        Some(read_letter(&call, crate::arith::letter(call.name, call.sub.is_some())?))
    })
}
