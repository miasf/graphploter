//! 乱数の標本（文書 25 の 2.2・FV1・FV11 の道すじ）。
//!
//! - 届く文: `X∼N(0,1)`・`X_(k)∼U(0,1)`・`X,Y∼ {Exp} (1)`・`X∼(1,2,3)`（有限集合 {1,2,3} も丸括弧で届く）・`X∼f`・
//!   `M=((1)/(30)) @sum(k,1,30) X_(k)`・`y= @prob(@cases(1,Y>x;0))`（$P(Y > x)$。条件つき確率は引数 2 つ）・`@mean(X)`（$\mathbb{E}[X]$）。
//!   `E[X]`・`V[X]` は文字のまま届く（リストを掛けた式と同じ文なので、括弧の中に乱数があって E が利用者の名前でないときだけ平均と読む。`E(X)`・`{Var} (X)`・
//!   ` sigma (X)`・`{Cov} (X,Y)`・` rho (X,Y)`・条件つきの `E[X∣X>0]`・`E[X∣Y]` も。[`words`]）
//! - `∼` は関係・漸近の記号でもある。分布と読むのは、左が名前（番号つき・カンマの並びも）で、右の全体が分布のときだけ（[`declared`]）
//!
//! # 芯: 乱数は 1 つの関数の値（[`Func::RandAt`]）
//!
//! 名前 `X_(k)` は、式の中では「種・名前・番号 k・標本の番号から直に決まる関数」[`Func::RandAt`] になる（[`value`]）。番号は式のままでよいので、
//! Σ・数列・$X_{\operatorname{round}(x)}$ も今までの道がそのまま計算する。標本の番号に何を入れるかで 2 通りに使う（[`Which`]）:
//! - **標本 1 本**（いつもはこちら）: 標本の番号は数（⚙「何本目か」）。乱数は決まった数になり、曲線・数列・点の行として今までの道が描く
//! - **標本の全部**（分布の行・$P$・$E$・$V$ の中）: 標本の番号は変数 [`SAMPLE`]。0, 1, 2, … を入れてまとめて計算すると標本の列になる
//!
//! 同じ名前・同じ番号なら式の中のどこでも同じ関数なので、$X - X$ は 0、$X_1$ と $X_2$ は独立になる（列の取り違えが起きない）。
//! 母数にも式を書ける（`X_(k)∼N(k,1)`・`X∼N(M,1)`）。計算の芯（番号で引く乱数・分布）は `core/fieldnum/src/rng.rs`・`dist.rs`
//!
//! 種は宣言の行の ⚙（ほかの行へは [`super::Settings::of`] で届く）。テストは `core/tests/view_random.rs`

use fieldnum::trees::CollectTree as _;
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::rc::Rc;

use fieldnum::dist::{share_below, Density, DensityError, Dist, Draws};
use num_complex::Complex64 as C;

use super::{split_args, Claim, Known, Row, Shaped, Use};
use crate::eval::{Params, Program};
use crate::expand::{current_defs, Expander, Val};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr, Rel, Tok};
use crate::scene::{Act, Action, Follow, Frames, Layer, MiniSeries, Part, Role, Scene, Series, Target, Track, BREAK, P3};
use crate::timing;

mod apart;
mod cells;
mod closed;
mod cumulant;
pub(super) mod density;
mod effects;
pub(super) mod events;
mod exclusive;
mod expansion;
mod expect;
mod family;
mod generating;
mod folding;
pub(crate) mod given;
mod inequality;
mod limits;
pub(super) mod laws;
pub(super) mod increments;
mod moments;
mod pairing;
mod pairs;
mod point;
mod given_moments;
mod power_limits;
pub(in crate::views) use power_limits::inverse;
mod sums;
mod data_forms;
pub(super) mod ranks;
mod same_law;
mod stated;
pub(crate) mod sheet;
pub(crate) mod shorthand;
mod truncated;
mod vector;
mod words;
use expect::How;
use laws::HOW;
pub(crate) use closed::{exact_form, exact_row};
pub(crate) use cumulant::{joint as cumulant_of, single as cumulant};
pub(crate) use exclusive::xor;
pub(crate) use family::{extremum, over_numbers};
pub(crate) use ranks::ranked;
pub use moments::equality;
pub(crate) use moments::{corr, cov, given_mean, given_var, mean, var};
pub(super) use folding::folded_row;
pub(super) use laws::dist;
pub(super) use moments::fixed as mean_of;
pub(crate) use density::{over_support, pdf, pdf_given, pdf_within};
pub(super) use vector::rings as vector_rings;

/// 標本の番号の変数（標本の全部のとき。利用者は書けない名前）
pub(super) const SAMPLE: &str = "#sample";

/// 分布の行の標本の数・$P$・$E$・$V$ の標本の数・曲線の点ごとに平均を取るときの標本の数（⚙ で変えられる。上限なし）
pub(super) const DRAWN: f64 = 1_000.0;
pub(super) const COUNTED: f64 = 10_000.0;
pub(super) const PER_POINT: f64 = 2_000.0;

// ---------------------------------------------------------------------------
// 番号で引く関数（計算する命令 Func::RandAt の中身）
// ---------------------------------------------------------------------------

/// 1 つ目の引数（種類）。0〜6 と 32〜 は名前のある分布（[`laws`]）
pub(super) const FROM_TABLE: usize = 7;
pub(super) const SHARE: usize = 8;
const AVERAGE: usize = 9;
/// 漸化式の標本経路（[`Walks`]）。11・12 は関数の列の段と積分（[`super::steps::STAGE`]・[`super::steps::INTEGRAL`]）
const WALK: usize = 10;

/// 命令で番号を付けて引く表（式に入らないもの）
pub(super) enum Table {
    /// 自分の密度と、その式（割る前）
    Density(Density, Own),
    /// 有限個の値（書いた順。等しい確率）と、小さい順に並べたもの
    Values(Vec<f64>, Vec<f64>),
    /// 標本を小さい順に並べたもの（$P(Y \le x)$ の曲線）
    Sorted(Vec<f64>),
    /// 点ごとの平均（$\mathbb{E}[\cos(xX)]$ の曲線）
    Average(Average),
    /// 2 つの乱数の量の分布（文書 36 の RG9）
    Curve(pairs::Curve),
    /// 漸化式の道すじ
    Walks(Walks),
    /// 確率微分方程式の道（文書 36 の RG1）
    Paths(super::sde::Paths),
    /// ポアソン過程の到着の時刻（文書 36 の RG9）
    Arrivals(super::arrivals::Arrivals),
    /// 点ごとの分位（乱数と座標の混ざった量。文書 30 の DF2）
    Levels(super::bands::Pointwise),
    /// 単調な区間に分けた $Y=g(X)$
    Fold(folding::Fold),
    /// 自分で決めた、確率つきの値（$p_X(k)=\dots$）
    Weighted(given::Weighted),
    /// 自分で決めた同時密度（$f_{X,Y}(x,y)=\dots$）
    Joint(given::Joint),
    /// 小さい順に並べる乱数（順序統計量）
    Picked(ranks::Drawn),
}

/// 自分の密度の式（変数は [`SAMPLE`]。合計で割る前）
pub(super) struct Own {
    body: Expr,
    prog: Program,
    /// 分布を決める行 $f_X(x)=\dots$ から作った密度なら、分数のままの形
    given: Option<given::Shape>,
}

/// 点ごとの平均: 標本の列（乱数だけの部分は先に計算しておく）と、列と座標の式
pub(super) struct Average {
    columns: Vec<Vec<f64>>,
    /// 変数は、列・座標の順
    parts: Vec<Program>,
    what: Statistic,
    /// 中身が段になっている（条件・床関数）ので、点ごとの平均も段になるか
    stepped: bool,
}

/// 標本の列から出す量
#[derive(Debug, Clone, Copy, PartialEq)]
enum Statistic {
    Mean,
    Var,
    /// 条件つき確率（列は「両方」と「条件」の 0・1）
    Ratio,
    /// 条件つきの平均・分散（列は、条件の外で 0 にした量と、条件の 0・1）
    Given,
    GivenVar,
    /// 2 つの量の共分散・相関係数
    Cov,
    Corr,
    /// キュムラント（列は違う量ごと、数は量ごとの重なり。[`cumulant`]）
    Cumulant([u8; cumulant::KINDS]),
}

impl Statistic {
    /// 条件で割るもの
    fn conditional(self) -> bool {
        matches!(self, Statistic::Ratio | Statistic::Given | Statistic::GivenVar)
    }
}

/// 覚えておく表の数（古いものから忘れる。1 つの行が使う数よりずっと多い）
const TABLES_KEPT: usize = 256;

thread_local! {
    static TABLES: RefCell<Vec<(u64, Rc<Table>)>> = const { RefCell::new(Vec::new()) };
}

pub(super) fn table(id: u64) -> Option<Rc<Table>> {
    TABLES.with(|t| t.borrow().iter().rev().find(|(k, _)| *k == id).map(|(_, v)| v.clone()))
}

/// 中身の指紋 `key` の表の番号（無ければ作る）
pub(super) fn table_of(key: &str, make: impl FnOnce() -> Result<Table, String>) -> Result<u64, String> {
    let id = fieldnum::rng::name_id(key);
    let kept = TABLES.with(|t| {
        let mut t = t.borrow_mut();
        let at = t.iter().position(|(k, _)| *k == id)?;
        let found = t.remove(at);
        t.push(found);
        Some(())
    });
    if kept.is_none() {
        let made = Rc::new(make()?);
        TABLES.with(|t| {
            let mut t = t.borrow_mut();
            if t.len() >= TABLES_KEPT {
                t.remove(0);
            }
            t.push((id, made));
        });
    }
    Ok(id)
}

/// 有限個の値（等しい確率）の表の番号
pub(super) fn values_table(values: &[f64]) -> Result<u64, String> {
    table_of(&timing::digest(&[&"values", &values]), || {
        let mut sorted = values.to_vec();
        sorted.sort_by(f64::total_cmp);
        Ok(Table::Values(values.to_vec(), sorted))
    })
}

/// [`Func::RandAt`] の値。引数 7 つ:
/// - 分布: 種類, 母数 a, b, 種, 名前の番号, 番号 k, 標本の番号
/// - 表から引く: [`FROM_TABLE`], 表の番号, 0, 種, 名前の番号, 番号 k, 標本の番号
/// - 割合: [`SHARE`], 表の番号, 値 v, `v` を含まないか, 0, 0, 0
/// - 点ごとの平均: [`AVERAGE`], 表の番号, 座標 5 つまで
/// - 漸化式の道すじ: [`WALK`], 表の番号, 何番目の成分か, 0, 0, 番号 n, 標本の番号
/// - 分位: [`super::spread::LEVEL`], 分布の種類, 母数 a, b, 割合 p, 0, 0
/// - 点ごとの分位: [`super::bands::POINT`], 表の番号, 割合 p, 座標 4 つまで
/// - 関数の列の段: [`super::steps::STAGE`], 段の番号, 引数 5 つまで
pub(crate) fn rand_at(a: &[C]) -> C {
    let mut v = [0.0; 7];
    for (d, z) in v.iter_mut().zip(a) {
        // 実数でない引数（√ の中が負など）では値なし
        *d = if z.im == 0.0 { z.re } else { f64::NAN };
    }
    C::new(rand_at_real(&v), 0.0)
}

/// [`rand_at`] の実数の版
pub(crate) fn rand_at_real(v: &[f64; 7]) -> f64 {
    let kind = v[0] as usize;
    match kind {
        SHARE => match table(v[1] as u64).as_deref() {
            Some(Table::Sorted(s)) => share_below(s, v[2], v[3] != 0.0),
            // 書いた数（0.3 など）の丸めで、ちょうどの値を取りこぼさない
            Some(Table::Values(_, s)) => share_below(s, v[2] + snap(v[2]) * if v[3] != 0.0 { -1.0 } else { 1.0 }, v[3] != 0.0),
            Some(Table::Density(d, _)) => d.cdf(v[2]),
            Some(Table::Curve(c)) => c.cdf(v[2]),
            Some(Table::Weighted(w)) => w.below(v[2], v[3] != 0.0),
            _ => f64::NAN,
        },
        ranks::RANK => match table(v[1] as u64).as_deref() {
            Some(Table::Picked(list)) => ranks::at(list, v[2] as usize, v[6]),
            _ => f64::NAN,
        },
        given::JOINT | given::PICK => given::draw_at(kind, v),
        folding::DENSITY | folding::BELOW => match table(v[1] as u64).as_deref() {
            Some(Table::Fold(f)) => f.at(kind, v[2]),
            _ => f64::NAN,
        },
        AVERAGE => match table(v[1] as u64).as_deref() {
            Some(Table::Average(t)) => t.at(&v[2..]),
            _ => f64::NAN,
        },
        super::steps::STAGE => super::steps::stage_at(v[1] as u64, &v[2..]),
        super::steps::INTEGRAL => super::steps::integral_at(v[1] as u64, &v[2..]),
        super::bands::POINT => super::bands::level_at(v[1] as u64, &v[2..]),
        laws::SHARE_OF => laws::share_at(&v[1..]),
        super::sde::PATH => super::sde::path_at(&v[1..]),
        super::arrivals::JUMP => super::arrivals::count_at(&v[1..]),
        super::spread::LEVEL | super::spread::SLOPE => super::spread::level_at(&v[1..], kind == super::spread::SLOPE),
        _ => {
            let (index, sample) = (v[5].round(), v[6]);
            // 番号は整数だけ
            if !((v[5] - index).abs() <= 1e-9 && index.abs() < 9e15 && sample >= 0.0) {
                return f64::NAN;
            }
            if kind == WALK {
                return match table(v[1] as u64).as_deref() {
                    Some(Table::Walks(w)) => w.at(index as i64, v[2] as usize, sample as usize),
                    _ => f64::NAN,
                };
            }
            let mut draws = Draws::new(v[3] as u64, v[4] as u64, index as i64, sample as u64);
            if kind == FROM_TABLE {
                return match table(v[1] as u64).as_deref() {
                    Some(Table::Density(d, _)) => d.sample(&mut draws),
                    Some(Table::Weighted(w)) => w.sample(draws.next()),
                    Some(Table::Values(s, _)) => s[((draws.next() * s.len() as f64) as usize).min(s.len() - 1)],
                    _ => f64::NAN,
                };
            }
            dist(kind, v[1], v[2]).map_or(f64::NAN, |d| d.sample(&mut draws))
        }
    }
}

/// 整数・有限個の値と比べるときに見逃す、丸めの幅
fn snap(v: f64) -> f64 {
    1e-9 * v.abs().max(1.0)
}

impl Average {
    fn at(&self, coords: &[f64]) -> f64 {
        let n = self.columns.first().map_or(0, Vec::len);
        let vars = self.parts[0].vars().len();
        let fixed: Vec<Vec<f64>> = coords[..vars - self.columns.len()].iter().map(|&c| vec![c; n]).collect();
        let inputs: Vec<&[f64]> = self.columns.iter().chain(&fixed).map(Vec::as_slice).collect();
        let sums: Vec<Vec<f64>> = self
            .parts
            .iter()
            .map(|p| {
                let mut out = vec![0.0; n];
                p.eval_batch_real(&inputs, &mut out);
                out
            })
            .collect();
        statistic(self.what, &sums)
    }
}

/// 標本の列（比のときは分子と分母）から、平均・分散・比
fn statistic(what: Statistic, columns: &[Vec<f64>]) -> f64 {
    let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
    let m = mean(&columns[0]);
    // 2 つの列の、平均からのずれの積の平均
    let cross = |a: &[f64], b: &[f64]| {
        let (p, q) = (mean(a), mean(b));
        a.iter().zip(b).map(|(x, y)| (x - p) * (y - q)).sum::<f64>() / a.len() as f64
    };
    match what {
        Statistic::Mean => m,
        Statistic::Var => columns[0].iter().map(|x| (x - m) * (x - m)).sum::<f64>() / columns[0].len() as f64,
        Statistic::Ratio | Statistic::Given => m / mean(&columns[1]),
        Statistic::GivenVar => {
            let (count, m) = (columns[1].iter().sum::<f64>(), m / mean(&columns[1]));
            columns[0].iter().zip(&columns[1]).map(|(x, w)| w * (x - m) * (x - m)).sum::<f64>() / count
        }
        Statistic::Cov => cross(&columns[0], &columns[1]),
        Statistic::Corr => cross(&columns[0], &columns[1]) / (cross(&columns[0], &columns[0]) * cross(&columns[1], &columns[1])).sqrt(),
        Statistic::Cumulant(top) => cumulant::sampled(&top[..columns.len()], columns),
    }
}

// ---------------------------------------------------------------------------
// 式の道具
// ---------------------------------------------------------------------------

pub(super) fn num(v: f64) -> Expr {
    Expr::Num(v)
}

pub(super) fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

fn add(a: Expr, b: Expr) -> Expr {
    bin(BinOp::Add, a, b)
}

fn sub(a: Expr, b: Expr) -> Expr {
    bin(BinOp::Sub, a, b)
}

fn mul(a: Expr, b: Expr) -> Expr {
    bin(BinOp::Mul, a, b)
}

fn div(a: Expr, b: Expr) -> Expr {
    bin(BinOp::Div, a, b)
}

pub(super) fn call(f: Func, args: Vec<Expr>) -> Expr {
    Expr::Call(f, args)
}

/// 番号で引く関数の節（引数 7 つに、足りない分は 0）
pub(super) fn rand_node(args: Vec<Expr>) -> Expr {
    let mut args = args;
    args.resize(7, num(0.0));
    call(Func::RandAt, args)
}

/// 条件が成り立てば `then`、でなければ `other`（余裕 `margin` ≥ 0）
pub(super) fn when(margin: Expr, then: Expr, other: Expr) -> Expr {
    call(Func::Piece, vec![num(1.0), num(0.0), margin, then, num(0.0), num(0.0), other])
}

/// 式の中の節を順に見る（`f` が真を返した節の中には入らない）
pub(super) fn walk(e: &Expr, f: &mut dyn FnMut(&Expr) -> bool) {
    if f(e) {
        return;
    }
    match e {
        Expr::Neg(a) => walk(a, f),
        Expr::Bin(_, a, b) => {
            walk(a, f);
            walk(b, f);
        }
        Expr::Call(_, args) | Expr::Tuple(args) | Expr::List(args, ..) | Expr::Op { args, .. } => args.iter().for_each(|a| walk(a, f)),
        Expr::Binder { args, body, .. } => {
            args.iter().for_each(|a| walk(a, f));
            walk(body, f);
        }
        Expr::Matrix { items, .. } => items.iter().for_each(|a| walk(a, f)),
        _ => {}
    }
}

/// 標本の番号で変わる（乱数の入った）式か
pub(super) fn random(e: &Expr) -> bool {
    e.uses_var(SAMPLE)
}

/// 展開した式に残る、スライダーでない名前（座標・Σ の添字・決めていない文字）
pub(super) fn free_vars(e: &Expr, params: &Params) -> Vec<String> {
    let mut out = Vec::new();
    e.collect_vars(&mut out);
    out.retain(|v| v != SAMPLE && !params.contains_key(v));
    out
}

/// 数とスライダーだけの式の値（使ったスライダーを数える）
pub(crate) fn constant(e: &Expr, params: &Params) -> Option<f64> {
    if let Expr::Num(v) = e {
        return Some(*v);
    }
    if random(e) || !free_vars(e, params).is_empty() {
        return None;
    }
    let p = Program::compile_with(e, &[], params).ok()?;
    crate::expand::note_params(p.used_params());
    let mut out = [C::new(0.0, 0.0)];
    p.eval_batch(&[], &mut out);
    let v = crate::eval::as_real(out[0]);
    v.is_finite().then_some(v)
}

/// 式と、それが使うスライダーの値の指紋
pub(super) fn print_of(exprs: &[&Expr], params: &Params) -> String {
    let mut used = Vec::new();
    exprs.iter().for_each(|e| e.collect_vars(&mut used));
    let values: Vec<_> = used.iter().filter_map(|v| params.get(v).map(|c| (v, c.re.to_bits(), c.im.to_bits()))).collect();
    timing::digest(&[&exprs, &values])
}

/// 標本の番号の式を計算する命令にする。誤りの文に、標本の番号の内部の名前を出さない
fn compile(e: &Expr, params: &Params) -> Result<Program, String> {
    let p = Program::compile_with(e, &[SAMPLE], params).map_err(|e| {
        let plain = e.clone();
        crate::eval::param_error(e, || plain)
    })?;
    crate::expand::note_params(p.used_params());
    Ok(p)
}

/// 展開の誤りの文から、標本の番号の内部の名前を消す（数でなければならない所に乱数を書いた）
pub(super) fn explain(e: String) -> String {
    if !e.contains(SAMPLE) {
        return e;
    }
    "Σ の端・積分の端・行列の大きさなど、決まった数でなければならない所に乱数は書けません（個数が乱数の和は、Σ の端を十分大きい数にして、中身に k ≤ K の場合分けを掛けてください）".into()
}

/// 図や文に出す数（有効数字 6 桁まで）
pub(super) fn short(v: f64) -> String {
    if v == 0.0 || !v.is_finite() {
        return if v == 0.0 { "0".into() } else { format!("{v}") };
    }
    let text = if (1e-4..1e7).contains(&v.abs()) {
        let digits = (5 - v.abs().log10().floor() as i32).max(0) as usize;
        let s = format!("{v:.digits$}");
        if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s }
    } else {
        // 仮数 × 10 の累乗
        let s = format!("{v:.5e}");
        let (m, e) = s.split_once('e').unwrap_or((&s, "0"));
        let up = |c: char| if c == '-' { '⁻' } else { ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'][c.to_digit(10).unwrap_or(0) as usize] };
        format!("{}×10{}", m.trim_end_matches('0').trim_end_matches('.'), e.chars().map(up).collect::<String>())
    };
    text.replace('-', "−")
}

/// ± の幅（有効数字 2 桁）
pub(super) fn width_text(v: f64) -> String {
    if !(v > 0.0 && v.is_finite()) {
        return "0".into();
    }
    let digits = (1 - v.log10().floor() as i32).max(0) as usize;
    if v >= 1e-9 { format!("{v:.digits$}") } else { short(v) }
}

// ---------------------------------------------------------------------------
// 宣言 X ∼ 分布
// ---------------------------------------------------------------------------

/// 分布の書き方（引数はまだ文のまま）
#[derive(Debug, Clone, PartialEq)]
enum Spec {
    /// 分布の種類（[`laws`]）と引数
    Named(usize, Vec<String>),
    /// 有限集合の要素
    Finite(Vec<String>),
    /// 自分の密度の関数の名前
    Density(String),
}

/// 乱数の宣言
#[derive(Debug, Clone, PartialEq)]
struct Declared {
    /// 名前（`X_1` は `X1`）
    names: Vec<String>,
    /// 番号の文字（`X_(k)` は k。番号が無ければ空）
    index: Vec<String>,
    /// 並び `X_1,…,X_(n)` で書いた宣言の、番号の範囲
    run: Option<family::Run>,
    spec: Spec,
}

/// 乱数の名前の文 `X`・`X_1`・`X_(k)`・`{alpha}`・`X_(i,j)` を、名前と番号の文字に
fn named(text: &str) -> Option<(String, Vec<String>)> {
    let t = text.trim();
    let (base, sub) = match t.strip_suffix(')').and_then(|r| r.split_once("_(")) {
        Some((b, s)) => (b, split_args(s)?.into_iter().map(|a| a.text).collect()),
        None => (t, Vec::new()),
    };
    let letters = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_alphabetic() || c == '_');
    let word = match base.split_once('_').filter(|_| !base.starts_with('{')).or_else(|| base.split_once("}_")) {
        Some((b, d)) => letters(b.trim_start_matches('{')) && !d.is_empty() && d.bytes().all(|c| c.is_ascii_digit()) && sub.is_empty(),
        None => match base.strip_prefix('{') {
            Some(b) => b.strip_suffix('}').is_some_and(letters),
            None => letters(base) && (base.chars().count() == 1 || super::written(base) == base),
        },
    };
    let plain = |s: &String| s.chars().count() == 1 && s.chars().all(char::is_alphabetic);
    (word && sub.iter().all(plain)).then(|| (super::unwritten(base), sub))
}

/// 行の左と右（`∼` がちょうど 1 つで、関係の定義・条件の並びでないとき）
fn sides(line: &str) -> Option<(&str, &str)> {
    let (left, right) = line.split_once('∼')?;
    (!right.contains(['∼', '⇔', '=', '∣']) && !left.contains(['=', '⇔', '∣'])).then(|| (left.trim(), right.trim()))
}

/// 左の名前の並び（番号の文字は、どの名前も同じ）
fn left_names(left: &str) -> Option<(Vec<String>, Vec<String>)> {
    let all: Vec<_> = split_args(left)?.iter().map(|a| named(&a.text)).collect::<Option<_>>()?;
    let index = all.first()?.1.clone();
    all.iter().all(|n| n.1 == index).then(|| (all.into_iter().map(|n| n.0).collect(), index))
}

/// 乱数の宣言 `左 ∼ 分布` を読む（文字の並びだけを見る。密度の関数が本当にあるかは見ない）
fn declared(line: &str) -> Option<Declared> {
    let (left, right) = sides(line)?;
    let (names, index, run) = match family::run_of(left) {
        Some((name, run)) => (vec![name], vec![family::INDEX.to_string()], Some(run)),
        None => left_names(left).map(|(n, i)| (n, i, None))?,
    };
    let inside = |open: char, close: char| Some(split_args(right.strip_prefix(open)?.strip_suffix(close)?)?.into_iter().map(|a| a.text).collect::<Vec<_>>());
    // U{1, 2, 3}（どれも等しい確率）は、有限集合だけを書いたのと同じ
    let many = right.strip_prefix('U').map(str::trim_start).and_then(|r| r.strip_prefix('(')?.strip_suffix(')')).and_then(split_args).filter(|v| v.len() > 2);
    let even = right.strip_prefix('U').map(str::trim_start).and_then(|r| r.strip_prefix('⦃')?.strip_suffix('⦄')).and_then(split_args).or(many).map(|v| v.into_iter().map(|a| a.text).collect::<Vec<_>>());
    let spec = if let Some(items) = inside('(', ')').or_else(|| inside('⦃', '⦄')).or(even) {
        (!items.is_empty() && items.iter().all(|i| !i.is_empty())).then_some(Spec::Finite(items))?
    } else if let Some((kind, args)) = laws::read(right) {
        Spec::Named(kind, args)
    } else if right.contains('(') {
        return None;
    } else {
        // 密度の名前: 小文字かギリシャ文字の 1 つの名前（大文字どうし A ∼ B は関係のことが多い）
        let (f, sub) = named(right)?;
        let small = f.chars().next().is_some_and(char::is_lowercase);
        let coordinate = |n: &str| crate::equation::coord_index(n).is_some() || crate::equation::is_param_var(n);
        // 左は、小文字の座標（x ∼ y）を除く
        (sub.is_empty() && small && !coordinate(&f) && !names.contains(&f) && names.iter().all(|n| usable(n) && n.chars().next().is_some_and(|c| c.is_uppercase() || n.len() > 1))).then_some(Spec::Density(f))?
    };
    Some(Declared { names, index, run, spec })
}

/// 乱数の名前にできるか（座標・媒介変数・e・i は不可。角度の文字 θ・φ・ρ はよい）
pub(super) fn usable(name: &str) -> bool {
    crate::expand::definable(name) || matches!(name, "theta" | "phi" | "rho")
}

/// 引き受けた行の中身
#[derive(Debug, Clone)]
enum Held {
    Base(Declared),
    /// 作った量 `Y = …` の右辺の文
    Made(String),
    /// 初めの項 `S_0 = 2X`（乱数の道すじの初めなら、作った量。ほかは今までの道が読む）
    Start(String),
    /// 乱数を使う関数・数列の定義（今までの道が読む。前の項を使う数列の項は、道すじの表から引く。[`walk_value`]）
    Passed,
    /// 乱数を引数に取る定義 $\operatorname{Var}(X)=E[(X-E[X])^2]$: 引数の名前と、書き直した右辺の文
    Rule(Vec<String>, String),
    /// まとめて決めた乱数の組 $(X,Y)\sim N(\mu,\Sigma)$
    Vector(vector::Vector),
    /// 分布を決める行 $f_{X,Y}(x,y)=\dots$・$p_X(k)=\dots$
    Given(given::Given),
}

const LABEL: &str = "乱数";

fn held(c: &Claim) -> Option<&Held> {
    c.data.as_ref()?.downcast_ref::<Held>()
}

/// 名前（`X`・`X1`）を決めた乱数の行
fn random_claim(claims: &super::Claims, name: &str) -> bool {
    let of = |n: &str| claims.get(n).is_some_and(|c| held(c).is_some() || super::sde::is_process(c) || super::arrivals::is_counting(c));
    of(name) || crate::expand::split_subscript(name).is_some_and(|(h, _)| of(h))
}

/// 番号つきの名前 `D4` が、標本によらず決まる数列 $D_n=P(X\le1/n)$ の項か（乱数を使うのは確率・平均の中だけ）
fn settled(claims: &super::Claims, name: &str) -> bool {
    let Some(c) = crate::expand::split_subscript(name).and_then(|(h, _)| claims.get(h)) else { return false };
    let rule = c.instead.as_deref().unwrap_or(&c.line);
    let Some((left, right)) = rule.split_once('=') else { return false };
    matches!(held(c), Some(Held::Passed)) && left.contains("_(") && mentions(right, claims) && outside(right).is_some_and(|v| !v.iter().any(|v| random_claim(claims, v)))
}

/// 確率・平均・分散の命令の外にある名前
fn outside(text: &str) -> Option<Vec<String>> {
    let (mut depth, mut inside, mut out) = (0usize, None, Vec::new());
    for t in crate::parser::tokenize(text).ok()? {
        match t.tok {
            Tok::Op(o) if inside.is_none() && ["prob", "mean", "var", "cov", "corr", "cumulant", "cumulantof", "pdf", "pdfgiven", "pdfwithin"].contains(&o.as_str()) => inside = Some(depth),
            Tok::LParen => depth += 1,
            Tok::RParen => {
                depth = depth.saturating_sub(1);
                if inside == Some(depth) {
                    inside = None;
                }
            }
            Tok::Var(v) if inside.is_none() => out.push(v),
            _ => {}
        }
    }
    Some(out)
}

/// 平均・分散・共分散の書き方を命令に直した文（`row` は行の全体）。直す所が無ければ `None`
pub(super) fn spoken(text: &str, row: &str, params: &Params) -> Option<String> {
    let defs = current_defs();
    words::rewritten(text, &defs.views, &|n| defs.get(n).is_some() || words::taken(n, row, params, &defs.views, &defs.views.lines()))
}

/// 文に、乱数の名前か確率・平均の記号があるか
pub(super) fn mentions(text: &str, claims: &super::Claims) -> bool {
    if ["@prob", "@mean", "@var", "@cov", "@corr", "@cumulant", "@pdf"].iter().any(|n| text.contains(n)) || shorthand::written(text, claims) {
        return true;
    }
    !claims.is_empty() && crate::parser::tokenize(text).is_ok_and(|toks| toks.iter().any(|t| matches!(&t.tok, Tok::Var(v) if random_claim(claims, v))))
}

/// 乱数の宣言・乱数から作った量の行を引き受けるか
pub fn claim(line: &str, known: &Known) -> Option<Claim> {
    let with = |names: &[String], held: Held| {
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let mut c = Claim::new(LABEL, line, &names);
        c.value = Some(value);
        c.data = Some(Rc::new(held));
        c
    };
    // 自分で決めた密度・確率の行と、それと比べる行（given.rs が命令に直してある）
    if let Some((names, law)) = given::claimed(line) {
        let fresh = names.iter().all(|n| !known.params.contains_key(n));
        return fresh.then(|| with(&names, law.map_or(Held::Passed, Held::Given)));
    }
    // 関数の列 F_(n+1)(x) = F_(n)(x) + ε_(n) sin(x) は steps.rs が読む
    if super::steps::step_rule(line).is_some() {
        return None;
    }
    if line.contains('∼') {
        if let Some(v) = vector::read(line) {
            let fresh = v.names.iter().all(|n| usable(n) && !known.params.contains_key(n)) && !known.lines.iter().any(|l| l.contains('∼') && l.contains('⇔'));
            return fresh.then(|| with(&v.names.clone(), Held::Vector(v)));
        }
        let d = declared(line)?;
        let fresh = d.names.iter().all(|n| usable(n) && !known.params.contains_key(n));
        let slider = matches!(&d.spec, Spec::Density(f) if known.params.contains_key(f));
        // ほかの行で決めた点 p の p∼(2,4) は、宣言でなく関係
        let relation = known.lines.iter().any(|l| l.contains('∼') && l.contains('⇔'));
        let settled = relation && d.names.iter().any(|n| known.lines.iter().any(|l| *l != line && crate::parser::assigns(l, n)));
        return (fresh && !slider && !settled).then(|| with(&d.names.clone(), Held::Base(d)));
    }
    if known.claims.is_empty() {
        return None;
    }
    let (left, right) = line.split_once('=')?;
    if let Some((name, args, body)) = words::rule(line, known.params, known.claims, known.lines) {
        let mut c = with(&[name], Held::Rule(args, body));
        c.callable = true;
        return Some(c);
    }
    // 括弧の中の = （f_{Y ∣ X = 1}(y)）は、定義の = でない
    if left.matches('(').count() != left.matches(')').count() {
        return None;
    }
    if left.ends_with(['<', '>', '!', ':']) || !mentions(line, known.claims) || words::is_statement(line, known.claims) {
        return None;
    }
    let left = left.trim();
    // 密度の値の等式 f_X(1) = 2e^(−2)
    if shorthand::is_value(left, known.claims) {
        return None;
    }
    // 分布で決めた集合関数 ν(A) = P_X(A)²（文書 41 の CG8）は、測度の機能が読む
    if left.ends_with(')') && right.contains("P_(") && super::measure::set_function_line(line, known.lines, known.params) {
        return None;
    }
    let taken = |n: &str| words::taken(n, line, known.params, known.claims, known.lines);
    // 引数・番号の付いた左辺 f(x) = …・a_(n) = …（と、初めの項 a_0 = …）は、今までの道が読む定義
    let base = left.split_once('(').map_or(left, |(b, _)| b.trim_end_matches('_'));
    let (name, _) = named(base)?;
    if !crate::expand::definable(&name) || taken(&name) {
        return None;
    }
    // 標本によらず決まる数列の項の行 D_64 = 1/3 + 1/96 は、作った量でなく、ふつうの数列と同じ値の主張
    if settled(known.claims, &name) {
        let right = words::rewritten(right, known.claims, &taken).unwrap_or_else(|| right.into());
        if outside(&right).is_some_and(|v| v.iter().all(|v| !random_claim(known.claims, v) || settled(known.claims, v))) {
            return None;
        }
    }
    let first = crate::expand::split_subscript(&name).is_some_and(|(_, d)| d == "0");
    // 過程の初めの値 X_0 = 1（確率微分方程式。sde.rs）は、乱数を使わなければふつうのスライダー・数の定義
    if first && !mentions(right, known.claims) && crate::expand::split_subscript(&name).is_some_and(|(s, _)| known.claims.get(s).is_some_and(super::sde::is_process)) {
        return None;
    }
    if left.contains('(') || first {
        let start = if first { Held::Start(words::rewritten(right, known.claims, &taken).unwrap_or_else(|| right.trim().into())) } else { Held::Passed };
        let mut c = with(&[name], start);
        c.instead = Some(words::rewritten_row(line, known.claims, &taken).unwrap_or_else(|| line.into()));
        return Some(c);
    }
    // 作った量: 右辺に座標・媒介変数が無い 1 つの式
    let right = words::rewritten(right, known.claims, &taken).unwrap_or_else(|| right.trim().into());
    let e = crate::parser::parse(&right).ok()?;
    let mut vars = Vec::new();
    e.collect_vars(&mut vars);
    let plain = |v: &String| random_claim(known.claims, v) || !(crate::equation::coord_index(v).is_some() || crate::equation::is_param_var(v) || matches!(v.as_str(), "theta" | "phi" | "r"));
    vars.iter().all(plain).then(|| with(&[name], Held::Made(right)))
}

// ---------------------------------------------------------------------------
// 式の中での値
// ---------------------------------------------------------------------------

/// 標本の番号に何を入れるか
#[derive(Clone, Copy, PartialEq)]
enum Which {
    /// 標本 1 本（0 から）。`None` なら行の ⚙「何本目か」
    One(Option<u64>),
    All,
}

thread_local! {
    static WHICH: Cell<Which> = const { Cell::new(Which::One(None)) };
    /// 描いている宣言の行の名前（その行の種は、行そのものの ⚙ にある）
    static OWN: RefCell<Option<String>> = const { RefCell::new(None) };
    /// 標本 1 本の値を使った回数
    static SINGLE: Cell<u32> = const { Cell::new(0) };
    /// 作った量をたどっている名前（自分自身を使う定義を見つける）
    static INSIDE: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    /// 値の行（`4P(…)`）で、確率・平均の見積もりを数にせずに集める所
    static ESTIMATES: RefCell<Option<Vec<Estimate>>> = const { RefCell::new(None) };
}

/// 決めた読み方の間だけ `f` を行う
fn reading<T>(which: Which, f: impl FnOnce() -> T) -> T {
    struct Back(Which);
    impl Drop for Back {
        fn drop(&mut self) {
            WHICH.set(self.0);
        }
    }
    let _back = Back(WHICH.replace(which));
    f()
}

/// 標本の全部で読む間だけ `f` を行う
pub(super) fn all<T>(f: impl FnOnce() -> T) -> T {
    // 中の P・E を、行の見積もりに数えない（[`inner`] と同じ）
    let kept = ESTIMATES.with(|e| e.borrow_mut().take());
    let out = reading(Which::All, f);
    ESTIMATES.with(|e| *e.borrow_mut() = kept);
    out
}

/// 式に、乱数の名前が書いてあるか
pub(super) fn named_in(e: &Expr) -> bool {
    let mut vars = Vec::new();
    e.collect_vars(&mut vars);
    let defs = current_defs();
    vars.iter().any(|v| random_claim(&defs.views, v))
}

/// `name` を決めた行の絵を描く間だけ `f` を行う（種は、行そのものの ⚙ から）
pub(super) fn owned_by<T>(name: &str, f: impl FnOnce() -> T) -> T {
    let before = OWN.with(|o| o.borrow_mut().replace(name.into()));
    let out = f();
    OWN.with(|o| *o.borrow_mut() = before);
    out
}

/// 種（0 以上の整数にする）
pub(super) fn seed_of(name: &str) -> f64 {
    let settings = super::settings();
    let own = OWN.with(|o| o.borrow().as_deref() == Some(name));
    let seed = if own { settings.number("seed", 1.0) } else { settings.of(name).number("seed", 1.0) };
    seed.abs().floor().min(9e15)
}

/// 標本 1 本で読んでいるときの、標本の番号（0 から）。標本の全部のときは `None`
pub(super) fn single_sample() -> Option<u64> {
    match WHICH.get() {
        Which::All => None,
        Which::One(k) => Some(k.unwrap_or_else(|| super::settings().number("sample", 1.0).max(1.0).floor() as u64 - 1)),
    }
}

/// 今の読み方での標本の番号の式（標本 1 本なら数で、使ったと数える）
pub(super) fn sample_expr() -> Expr {
    match single_sample() {
        None => Expr::Var(SAMPLE.into()),
        Some(k) => {
            SINGLE.set(SINGLE.get() + 1);
            num(k as f64)
        }
    }
}

/// 標本の番号の変数か
pub(super) fn is_sample(name: &str) -> bool {
    name == SAMPLE
}

/// 式に、変数を束縛する節（点ごとに計算する積分・極限など）があるか
pub(super) fn any_binder(e: &Expr) -> bool {
    let mut found = false;
    walk(e, &mut |e| {
        found |= matches!(e, Expr::Binder { .. });
        found
    });
    found
}

/// `S0` が、乱数の数列 S の初めの項か
fn starts_walk(name: &str) -> bool {
    crate::expand::split_subscript(name).is_some_and(|(s, _)| random_sequence(s) || current_defs().views.get(s).is_some_and(super::sde::is_process))
}

/// 引き受けた名前の値
fn value(x: &mut Expander, claim: &Claim, of: &Use) -> Result<Option<Val>, String> {
    // 同じ名前の分布を決めた行が食い違っていれば、どちらも使わない
    if of.index.is_none() {
        given::clash(x, of.name)?;
    }
    match held(claim) {
        Some(Held::Given(g)) => given::value(x, claim.name(), g, of).map(Some),
        Some(Held::Base(d)) => draw(x, claim.name(), d, of).map(Some),
        Some(Held::Vector(v)) => vector::value(x, claim.name(), v, of).map(Some),
        Some(Held::Passed) => walk_value(x, claim, of),
        Some(Held::Rule(names, text)) => {
            if of.args.len() != names.len() {
                return Err(format!("{} の引数は {} 個です", of.name, names.len()));
            }
            // 引数は、計算する前の式のまま右辺に入れる（平均の中で、標本の全部を動く）
            let e = crate::parser::parse_with(text, &crate::expand::names()).map_err(|e| e.to_string())?;
            x.val(&e.substitute(&|v: &str| names.iter().position(|n| n == v).map(|k| of.args[k].clone()))).map(Some)
        }
        Some(Held::Start(_)) if !starts_walk(claim.name()) => Ok(None),
        Some(Held::Made(text) | Held::Start(text)) => {
            if of.index.is_some() {
                return Err(format!("{0} には番号がありません（番号つきにするには {0}_k = … と書いてください）", of.name));
            }
            if INSIDE.with(|s| s.borrow().iter().any(|n| n == of.name)) {
                return Err(format!("{0} の定義が {0} 自身を使っています", of.name));
            }
            let e = crate::parser::parse_with(text, &crate::expand::names()).map_err(|e| e.to_string())?;
            INSIDE.with(|s| s.borrow_mut().push(of.name.into()));
            let out = x.val(&e);
            INSIDE.with(|s| s.borrow_mut().pop());
            out.map(Some)
        }
        _ => Ok(None),
    }
}

/// 宣言した乱数 1 つ（番号つきなら番号の式を入れたもの）
fn draw(x: &mut Expander, line: &str, d: &Declared, of: &Use) -> Result<Val, String> {
    let index: Vec<Expr> = match of.index {
        None => Vec::new(),
        Some(Expr::Tuple(items)) => items.iter().map(|i| x.scalar(i)).collect::<Result<_, _>>()?,
        Some(i) => vec![x.scalar(i)?],
    };
    let name = of.name;
    match (d.index.len(), index.len()) {
        (0, 1..) => return Err(format!("乱数 {name} には番号がありません（{name}_k ∼ … と書くと、番号ごとに独立な乱数になります）")),
        (n, 0) if n > 0 => return Err(format!("乱数 {name} には番号を付けてください（{name}_1 や、Σ の中の {name}_k のように）")),
        (n, m) if n != m => return Err(format!("乱数 {name} の番号は {n} 個です（{m} 個あります）")),
        _ => {}
    }
    // 番号 1 つだけを別に宣言した行（X_1 ∼ U(0, 1)）があれば、Σ の中の X_(1) もそちら
    if let [i] = index.as_slice() {
        if let Some(c) = constant(i, x.params).and_then(|k| current_defs().views.get(&format!("{name}{k}")).cloned()) {
            if let Some(Held::Base(one)) = held(&c).filter(|_| c.name() != line) {
                crate::expand::note_used(c.name());
                return draw(x, c.name(), one, &Use { name: &format!("{name}{}", constant(i, x.params).unwrap_or(0.0)), index: None, args: &[] });
            }
        }
    }
    if let (Some(run), Some(k)) = (&d.run, index.first().and_then(|i| constant(i, x.params))) {
        run.check(x, name, k)?;
    }
    let sample = sample_expr();
    let id = fieldnum::rng::name_id(name) as f64;
    // 番号 2 つは 1 つの整数に詰める（|j| < 2²⁵ なら重ならない）
    let at = match index.as_slice() {
        [] => num(0.0),
        [k] => constant(k, x.params).map_or_else(|| k.clone(), num),
        [i, j] => {
            let both = add(mul(num((1u64 << 26) as f64), i.clone()), j.clone());
            constant(&both, x.params).map_or(both, num)
        }
        _ => return Err(format!("乱数 {name} の番号は 2 つまでです")),
    };
    let tail = [num(seed_of(line)), num(id), at, sample];
    let node = |kind: usize, a: Expr, b: Expr| rand_node([num(kind as f64), a, b].into_iter().chain(tail.iter().cloned()).collect());
    Ok(Val::S(match &d.spec {
        Spec::Named(kind, args) => {
            let mut args = args.iter().map(|a| parameter(x, a, &d.index, &index)).collect::<Result<Vec<_>, _>>()?;
            args.resize(args.len().max(2), num(0.0));
            let mut fixed = Vec::new();
            for a in args.iter_mut() {
                if let Some(v) = constant(a, x.params) {
                    *a = num(v);
                    fixed.push(v);
                }
            }
            // 母数が全部決まっていれば、範囲を確かめる（番号・乱数で変わる母数は、範囲の外の所が値なしになる）
            if fixed.len() == args.len() {
                laws::check(*kind, &fixed)?;
            }
            let mut args = laws::packed(args);
            if let Some(v) = args.get(1).and_then(|b| constant(b, x.params)) {
                args[1] = num(v);
            }
            let b = args.pop().unwrap_or(num(0.0));
            node(*kind, args.pop().unwrap_or(num(0.0)), b)
        }
        Spec::Finite(items) => {
            // 要素は数か点（点の成分ごとに同じ番目を引く）
            let mut columns: Vec<Vec<f64>> = Vec::new();
            for (k, item) in items.iter().enumerate() {
                let e = parameter(x, item, &d.index, &index)?;
                let parts = if let Expr::Tuple(p) = e { p } else { vec![e] };
                if k == 0 {
                    columns = vec![Vec::new(); parts.len()];
                }
                if parts.len() != columns.len() {
                    return Err(format!("{name} ∼ {{…}} の要素は、すべて数にするか、成分の数が同じ点にしてください"));
                }
                for (c, p) in columns.iter_mut().zip(&parts) {
                    c.push(constant(p, x.params).ok_or_else(|| unknown(p, x.params, "有限集合の要素"))?);
                }
            }
            let mut nodes = Vec::new();
            for c in columns {
                let id = values_table(&c)?;
                nodes.push(node(FROM_TABLE, num(id as f64), num(0.0)));
            }
            if nodes.len() == 1 { nodes.remove(0) } else { Expr::Tuple(nodes) }
        }
        Spec::Density(f) => {
            let (id, _) = density(x, f)?;
            node(FROM_TABLE, num(id as f64), num(0.0))
        }
    }))
}

/// 母数の式（番号の文字には、使った所の番号を入れる）
fn parameter(x: &mut Expander, text: &str, names: &[String], index: &[Expr]) -> Result<Expr, String> {
    let e = crate::parser::parse_with(text, &crate::expand::names()).map_err(|e| e.to_string())?;
    let at = |n: &str| names.iter().position(|v| v == n).map(|k| index[k].clone());
    // 番号の文字 i は、式の中では虚数単位と読まれている
    let e = e.rewrite(&|n: &Expr| matches!(n, Expr::Const(Constant::I)).then(|| at("i")).flatten());
    match x.val(&e.substitute(&at))? {
        Val::S(s) => Ok(s),
        Val::Fn { .. } => Err(format!("分布の母数 {text} が関数になっています（数か式にしてください）")),
    }
}

/// 乱数の分布（$P_X$。測度の値にするため。文書 28 の 2.6）
pub(super) enum Spread {
    /// 分布の種類（[`laws`]）と母数 2 つ（1 つの分布は 2 つ目が 0、超幾何分布は詰めたもの）
    Named(usize, Expr, Expr),
    /// 等しい確率の点
    Values(Vec<Vec<Expr>>),
    /// 密度の関数の名前（全体が 1 とは限らない）
    Density(String),
    /// ほかの乱数 1 つから作った量: もとの名前と、$x$ の式
    Made(String, Expr),
}

/// 乱数 `name`（`X`・`X1`）の分布。乱数の名前でなければ None
pub(super) fn law_of(x: &mut Expander, name: &str) -> Result<Option<Spread>, String> {
    let defs = x.defs;
    let (claim, index) = match defs.views.used(name, x.params) {
        Some(c) => (c, None),
        None => match crate::expand::split_subscript(name) {
            Some((h, d)) => match defs.views.used(h, x.params) {
                Some(c) => (c, Some(num(d.parse().unwrap_or(f64::NAN)))),
                None => return Ok(None),
            },
            None => return Ok(None),
        },
    };
    let at: Vec<Expr> = index.into_iter().collect();
    Ok(Some(match held(&claim) {
        Some(Held::Base(d)) => {
            if d.index.len() != at.len() {
                return Err(format!("乱数 {name} の番号の数が、宣言と違います"));
            }
            match &d.spec {
                Spec::Named(kind, args) => {
                    let mut v = args.iter().map(|a| parameter(x, a, &d.index, &at)).collect::<Result<Vec<_>, _>>()?;
                    v.resize(v.len().max(2), num(0.0));
                    if let Some(fixed) = v.iter().map(|e| constant(e, x.params)).collect::<Option<Vec<_>>>() {
                        laws::check(*kind, &fixed)?;
                    }
                    let mut v = laws::packed(v);
                    let b = v.pop().unwrap_or(num(0.0));
                    Spread::Named(*kind, v.pop().unwrap_or(num(0.0)), b)
                }
                Spec::Finite(items) => {
                    let points = items.iter().map(|i| parameter(x, i, &d.index, &at).map(|e| if let Expr::Tuple(p) = e { p } else { vec![e] }));
                    Spread::Values(points.collect::<Result<_, _>>()?)
                }
                Spec::Density(f) => Spread::Density(f.clone()),
            }
        }
        Some(Held::Made(text)) => {
            let e = crate::parser::parse_with(text, &crate::expand::names()).map_err(|e| e.to_string())?;
            let mut vars = Vec::new();
            e.collect_vars(&mut vars);
            vars.retain(|v| random_claim(&defs.views, v));
            let [one] = vars.as_slice() else {
                return Err(format!("{name} は乱数 {} つから作った量なので、分布の式を作れません（P(…) なら標本で見積もれます）", vars.len()));
            };
            let body = e.substitute(&|v: &str| (v == one).then(|| Expr::Var("x".into())));
            Spread::Made(one.clone(), x.scalar(&body)?)
        }
        _ => return Ok(None),
    }))
}

/// 数にならない式の誤り（決めていない文字なら、画面が「スライダーを追加」を出す文）
fn unknown(e: &Expr, params: &Params, what: &str) -> String {
    crate::eval::param_error_in(e, &[SAMPLE], params).unwrap_or_else(|| format!("{what}は、数とスライダーだけで書いてください"))
}

/// 自分の密度の関数 f の表の番号と、変数 [`SAMPLE`] の式にした f
fn density(x: &mut Expander, f: &str) -> Result<(u64, Expr), String> {
    let body = match x.def_value(f)? {
        Some(Val::Fn { arity: 1, body }) => body,
        _ => return Err(format!("∼ の右の {f} は、1 変数の関数（密度）にしてください（例: {f}(x) = e^(−x²) の行を足す）。{HOW}")),
    };
    if random(&body) {
        return Err(format!("密度 {f} に乱数は使えません"));
    }
    let at = |v: &str| (v == crate::expand::arg_name(0)).then(|| Expr::Var(SAMPLE.into()));
    let body = body.substitute(&at);
    let prog = compile(&body, x.params)?;
    let id = table_of(&print_of(&[&body], x.params), || {
        let made = Density::new(&|xs, ys| prog.eval_batch_real(&[xs], ys));
        made.map(|d| Table::Density(d, Own { body: body.clone(), prog, given: None })).map_err(|e| match e {
            DensityError::Negative(x) => format!("{f} は密度にできません: 値が負の所があります（x = {} の近く）。0 以上の関数にしてください", short(x)),
            DensityError::Infinite => format!("{f} は密度にできません: −∞ から ∞ までの積分が有限になりません。区間の外を 0 にしてください（例: {f}(x) に 1_[0, 1](x) を掛ける）"),
            DensityError::Zero => format!("{f} は密度にできません: どこでも 0 です（山の幅がとても狭いと見つけられません）"),
        })
    })?;
    Ok((id, body))
}

// ---------------------------------------------------------------------------
// 確率・平均・分散
// ---------------------------------------------------------------------------

/// 見積もり 1 つ（値の行で ± と移り変わりを出すために集める）
struct Estimate {
    what: Statistic,
    /// 標本の列（比のときは分子と分母）
    columns: Rc<Vec<Vec<f64>>>,
    /// 標本でなく求めた値と、求め方
    exact: Option<(f64, How)>,
    /// 有限でないと分かっているもの（[`endless_moment`]）
    endless: Endless,
}

/// 平均・分散のうち、積分が収束しないと分かったもの
#[derive(Clone, Copy, PartialEq)]
enum Endless {
    No,
    /// 見積もりの散らばり（± の元）が有限でない
    Spread,
    /// 見積もる値そのものが有限でない（名前つき）
    Value(&'static str),
}

/// 見積もりの変数の名前（値の行の式の中）
fn estimate_name(k: usize) -> String {
    format!("#estimate{k}")
}

/// `@prob(条件)`: 確率（標本の割合）。関係は引数にできないので、`latex.ts` は条件を `@cases(1,条件;0)` に入れて渡す（= 条件の指示関数の平均）
pub(crate) fn prob(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let (events, what) = match args {
        [a] => (vec![a], Statistic::Mean),
        // P(A ∣ B) = P(A かつ B)/P(B)
        [a, b] => (vec![a, b], Statistic::Ratio),
        _ => return Err("確率は P(X ≤ 1) か、条件つきの P(X ≤ 1 ∣ Y > 0) の形で書いてください".into()),
    };
    if events.iter().any(|e| !matches!(e, Expr::Op { op, .. } if op == "cases")) {
        return Err("P(…) の中は、P(X ≤ 1) のような条件にしてください".into());
    }
    let mut parts = inner(x, &events)?;
    if !parts.iter().any(random) {
        return Err("P(…) の中に乱数がありません（X ∼ N(0, 1) のような行を足して、その文字を使ってください）".into());
    }
    // 順序統計量 1 つの範囲は、不完全ベータ関数から。ほかは最大・最小の式に開く
    if parts.iter().any(ranks::has) {
        let events: Option<Vec<Vec<(Expr, bool)>>> = parts.iter().map(events_of).collect();
        let exact = events.and_then(|v| match v.as_slice() {
            [a] => ranks::chance(a, x.params),
            [a, b] => Some(div(ranks::chance(&[a.as_slice(), b].concat(), x.params)?, ranks::chance(b, x.params)?)),
            _ => None,
        });
        if exact.is_some() {
            if let [a, b] = parts.as_mut_slice() {
                *a = mul(a.clone(), b.clone());
            }
            return summarize(x, parts, what, exact.map(|e| (e, How::Sum)));
        }
        parts = parts.iter().map(ranks::plain).collect();
    }
    // 続いた値の量がちょうど 1 つの値になる条件 P(Y ≤ 1/2 ∣ X = 1/4)
    if let [a, b] = parts.as_slice() {
        if let Some((v, _)) = point::value(a, b, false, x.params) {
            return Ok(Val::S(num(v)));
        }
    }
    // 過程の決まった時刻の値は、独立な増えの和にしてから求める（文書 36 の RG9）
    let mut own = increments::split(&parts, x.params);
    let first = own.as_ref().unwrap_or(&parts)[0].clone();
    for p in std::iter::once(&mut parts).chain(own.as_mut()).filter(|p| p.len() == 2) {
        p[0] = mul(p[0].clone(), p[1].clone());
    }
    let own = own.unwrap_or_else(|| parts.clone());
    // 自分で決めた分布の乱数
    if let Some(found) = given::chance(&own, x.params) {
        return summarize(x, parts, what, Some(found?));
    }
    let exact = match what {
        Statistic::Ratio => {
            let whole = events_of(&own[1]);
            let both = events_of(&first).zip(whole.clone()).map(|(mut a, b)| {
                a.extend(b);
                a
            });
            both.zip(whole).and_then(|(a, b)| {
                let p = |m: &[(Expr, bool)]| exact_prob(m, x.params).or_else(|| family::chance(m, x.params));
                Some(div(p(&a)?, p(&b)?))
            })
        }
        _ => events_of(&own[0]).and_then(|m| exact_prob(&m, x.params).or_else(|| family::chance(&m, x.params)).or_else(|| sums::lattice(&m, x.params).map(num))),
    };
    // 座標の入った P(g(X) ≤ y) は、値が y 以下になる元の側の区間から
    let exact = exact.or_else(|| if what == Statistic::Mean && !free_vars(&parts[0], x.params).is_empty() { folding::chance(&own[0], x.params) } else { None });
    // 乱数の部分と座標の部分が足し算で分かれる条件 1 つ（P(Y > x)）は、標本を並べ替えて一度に引く
    let ranked = if what == Statistic::Mean && exact.is_none() { rank_curve(&parts[0], x.params)? } else { None };
    if let Some(curve) = ranked {
        return Ok(Val::S(curve));
    }
    if what == Statistic::Ratio && exact.as_ref().is_some_and(|e| constant_or_nan(e, x.params).is_some_and(f64::is_nan)) {
        return Err(moments::NEVER.into());
    }
    // 離散の乱数だけの条件（サイコロ 2 つの和など）は、値の組の和
    let fixed = parts.iter().all(|p| free_vars(p, x.params).is_empty());
    if let (true, Some(v)) = (exact.is_none() && fixed, moments::share(&own, x.params)) {
        return summarize(x, parts, what, Some((num(v?), How::Sum)));
    }
    // 続いた値の乱数 2 つの条件は、2 重積分（文書 36 の RG9）
    if let (true, Some(v)) = (exact.is_none() && fixed, moments::double(&own, x.params)) {
        return summarize(x, parts, what, Some((num(v?), How::Integral)));
    }
    // 離散の乱数で場合が分かれる条件と、⌊nX⌋ のような段の条件は、場合・区間ごとの確率の和（積分で求まるものは、上の道のまま）
    if let (true, Some(v)) = (exact.is_none() && fixed, cells::chance(&own, x.params)) {
        return summarize(x, parts, what, Some((num(v?), How::Sum)));
    }
    summarize(x, parts, what, exact.map(|e| (e, How::Sum)))
}

/// 乱数 1 つだけの量 g(X) で、$\int\lvert g\rvert^{\text{power}}\cdot$ 密度 が発散すると分かるか（連続の分布だけ。分からなければ false）。
/// 式から見つけた特異点と分布の範囲の端は [`crate::quad::end_check`]、無限の裾は対数の増え方で見る
fn endless_moment(e: &Expr, power: i32, params: &Params) -> bool {
    const X: &str = "#draw";
    let mut nodes: Vec<Expr> = Vec::new();
    walk(e, &mut |n| {
        let hit = is_draw(n);
        if hit && !nodes.contains(n) {
            nodes.push(n.clone());
        }
        hit
    });
    let [node] = nodes.as_slice() else { return false };
    let Some((law, _)) = law_of_node(node) else { return false };
    if law.discrete() {
        return false;
    }
    let g = e.rewrite(&|n| (n == node).then(|| Expr::Var(X.into())));
    if random(&g) {
        return false;
    }
    let Ok(prog) = crate::eval::Program::compile_with(&g, &[X], params) else { return false };
    let value = |xs: &[f64]| {
        let mut out = vec![0.0; xs.len()];
        prog.eval_batch_real(&[xs], &mut out);
        out
    };
    let (mean, sd) = law.middle();
    if !(sd > 0.0 && sd.is_finite() && mean.is_finite()) {
        return false;
    }
    let (a, b) = law.support();
    let (lo, hi) = (a.max(mean - 12.0 * sd), b.min(mean + 12.0 * sd));
    let mut f = |xs: &[f64], out: &mut [f64]| {
        for ((o, v), x) in out.iter_mut().zip(value(xs)).zip(xs) {
            *o = v.abs().powi(power) * law.pdf(*x);
        }
    };
    let mut points = crate::breakpoints::find(&g, X, params, lo, hi).points;
    points.extend([a, b].into_iter().filter(|c| c.is_finite()));
    let burst = |t: Option<crate::quad::Trouble>| matches!(t, Some(crate::quad::Trouble::Diverges { .. }));
    if points.iter().take(64).any(|&c| {
        let h = 1e-2 * sd;
        (c < b && burst(crate::quad::end_check(&mut f, c, 1.0, h))) || (c > a && burst(crate::quad::end_check(&mut f, c, -1.0, h)))
    }) {
        return true;
    }
    // 裾: |x| を増やしても ln(|g|^power · 密度) が −ln|x| より速く減らない（べきで減る裾は、遠くで見ないと傾きが分からない）
    let far = if law.heavy_tail() { [1e4, 1e5, 1e6, 1e7, 1e8] } else { [10.0, 14.0, 18.0, 22.0, 26.0] };
    [(b, 1.0), (a, -1.0)].into_iter().filter(|e| e.0.is_infinite()).any(|(_, dir)| {
        let xs: Vec<f64> = far.iter().map(|k| mean + dir * k * sd).collect();
        let size: Vec<f64> = value(&xs).iter().zip(&xs).map(|(v, x)| f64::from(power) * v.abs().ln() + law.pdf(*x).ln() + x.abs().ln()).collect();
        size.iter().all(|v| !v.is_nan() && *v > f64::NEG_INFINITY) && size.windows(2).all(|w| w[1] >= w[0] - 1e-6 || w[1] == f64::INFINITY)
    })
}

/// [`constant`] と同じで、値が有限でなければ `NaN` を返す
fn constant_or_nan(e: &Expr, params: &Params) -> Option<f64> {
    (free_vars(e, params).is_empty() && !random(e)).then(|| constant(e, params).unwrap_or(f64::NAN))
}

/// 極限の中身が、項の数が番号 `var` と増える乱数の和の、確率・平均・分散か
pub(crate) fn growing_sum(var: &str, body: &Expr) -> bool {
    let found = Cell::new(false);
    let _ = body.rewrite(&|e| {
        if let Expr::Op { op, args } = e {
            if matches!(op.as_str(), "prob" | "mean" | "var") {
                args.iter().for_each(|a| {
                    let _ = a.rewrite(&|x| {
                        let claims = &current_defs().views;
                        found.set(found.get() || matches!(x, Expr::Binder { op, args, body, .. } if op == "sum" && args.get(1).is_some_and(|n| n.uses_var(var)) && {
                            let hit = Cell::new(false);
                            let _ = body.rewrite(&|y| {
                                hit.set(hit.get() || matches!(y, Expr::Index { name, .. } if random_claim(claims, name)));
                                None
                            });
                            hit.get()
                        }));
                        None
                    });
                });
            }
        }
        None
    });
    found.get()
}

/// 中身を「標本の全部」で展開する（中の P・E は数にする）
pub(super) fn inner(x: &mut Expander, args: &[&Expr]) -> Result<Vec<Expr>, String> {
    let kept = ESTIMATES.with(|e| e.borrow_mut().take());
    let out = reading(Which::All, || args.iter().map(|a| match x.val(a)? {
        Val::S(s) => Ok(s),
        Val::Fn { .. } => Err("P(…)・E[…] の中が関数になっています（f(X) のように、乱数を入れてください）".to_string()),
    }).collect::<Result<Vec<_>, _>>()).map_err(explain);
    ESTIMATES.with(|e| *e.borrow_mut() = kept);
    out
}

/// 標本（か正確な式）から、確率・平均・分散の式を作る
fn summarize(x: &mut Expander, parts: Vec<Expr>, what: Statistic, exact: Option<(Expr, How)>) -> Result<Val, String> {
    let params = x.params;
    let free: Vec<String> = parts.iter().flat_map(|e| free_vars(e, params)).fold(Vec::new(), |mut a, v| {
        if !a.contains(&v) {
            a.push(v);
        }
        a
    });
    let title = |how: How| match how {
        How::Sum => "正確な値です（標本でなく、分布の式から）",
        How::Integral => "標本でなく、密度の積分から求めた値です",
    };
    if !free.is_empty() {
        if let Some((e, how)) = exact {
            crate::expand::add_note(title(how));
            return Ok(Val::S(e));
        }
        return average_curve(parts, what, free, params).map(Val::S);
    }
    let collecting = ESTIMATES.with(|e| e.borrow().is_some());
    let fixed = exact.as_ref().and_then(|(e, how)| Some((constant(e, params)?, *how)));
    if let (Some((v, how)), false) = (fixed, collecting) {
        crate::expand::add_note(title(how));
        return Ok(Val::S(num(v)));
    }
    let n = count(COUNTED);
    let (columns, done) = columns(&parts, params, n)?;
    if columns.iter().flatten().any(|v| !v.is_finite()) {
        // ∞ までの確率積分のように、標本では値が出なくても、分布の式で決まる量
        if let Some((v, how)) = fixed {
            crate::expand::add_note(title(how));
            return Ok(Val::S(num(v)));
        }
        return Err("平均を取る量に、値の無い標本があります（ln や √ の中が負になる・0 で割るなど）。場合分けで外してください".into());
    }
    if what.conditional() && columns[1].iter().all(|v| *v == 0.0) && fixed.is_none() {
        let point = if what == Statistic::Ratio { "" } else { "（連続な量が、特定の 1 つの値になる確率は 0 です。Y の値ごとの平均は E[X ∣ Y] の行で見られます）" };
        return Err(format!("条件に合う標本がありません（{} 個のうち 0 個）。⚙ の標本の数を増やすか、条件をゆるめてください{point}", timing::count_text(done as f64)));
    }
    if collecting {
        let k = ESTIMATES.with(|e| {
            let mut e = e.borrow_mut();
            let list = e.get_or_insert_with(Vec::new);
            list.push(Estimate { what, columns, exact: fixed, endless: Endless::No });
            list.len() - 1
        });
        return Ok(Val::S(Expr::Var(estimate_name(k))));
    }
    let (v, error) = (statistic(what, &columns), spread(what, &columns));
    if heavy_mean(what, &columns) {
        crate::expand::add_note(HEAVY);
    }
    crate::expand::add_note(&format!("標本 {} 個から。±{}", timing::count_text(done as f64), width_text(error)));
    Ok(Val::S(num(v)))
}

/// 見積もりの、標本 1 つごとの寄与（平均が 0。これの散らばりが見積もりの誤差になる）
fn influence(what: Statistic, columns: &[Vec<f64>]) -> Vec<f64> {
    let v = statistic(what, columns);
    let mean = |c: &[f64]| c.iter().sum::<f64>() / c.len() as f64;
    match what {
        Statistic::Mean => columns[0].iter().map(|x| x - v).collect(),
        Statistic::Var => {
            let m = mean(&columns[0]);
            columns[0].iter().map(|x| (x - m) * (x - m) - v).collect()
        }
        Statistic::Ratio | Statistic::Given => {
            let b = mean(&columns[1]);
            columns[0].iter().zip(&columns[1]).map(|(a, c)| (a - v * c) / b).collect()
        }
        Statistic::GivenVar => {
            let b = mean(&columns[1]);
            let m = mean(&columns[0]) / b;
            columns[0].iter().zip(&columns[1]).map(|(a, c)| c * ((a - m) * (a - m) - v) / b).collect()
        }
        Statistic::Cov | Statistic::Corr => {
            let (p, q) = (mean(&columns[0]), mean(&columns[1]));
            let sd = |c: &[f64]| if what == Statistic::Corr { statistic(Statistic::Var, &[c.to_vec()]).sqrt() } else { 1.0 };
            let (s, t) = (sd(&columns[0]), sd(&columns[1]));
            // 相関は、標準偏差の見積もりの揺れの分も引く
            let own = |a: f64, b: f64| if what == Statistic::Corr { 0.5 * v * (a * a + b * b) } else { v };
            columns[0].iter().zip(&columns[1]).map(|(x, y)| ((x - p) / s, (y - q) / t)).map(|(a, b)| a * b - own(a, b)).collect()
        }
        Statistic::Cumulant(top) => cumulant::influence(&top[..columns.len()], columns),
    }
}

/// 平均・分散の見積もりが [`heavy`] か（割合は、当てはまる標本が少ないだけなので見ない）
fn heavy_mean(what: Statistic, columns: &[Vec<f64>]) -> bool {
    what != Statistic::Ratio && columns[0].iter().any(|v| *v != 0.0 && *v != 1.0) && heavy(&influence(what, columns))
}

/// ± の幅: 標準誤差の 2 倍（およそ 95 %）
fn error_of(influence: &[f64]) -> f64 {
    let n = influence.len() as f64;
    2.0 * (influence.iter().map(|z| z * z).sum::<f64>() / n / n).sqrt()
}

fn spread(what: Statistic, columns: &[Vec<f64>]) -> f64 {
    let e = error_of(&influence(what, columns));
    // 1 つも（または全部が）当てはまらなかった割合は、幅 0 でなく 3/n
    if e == 0.0 && matches!(what, Statistic::Mean | Statistic::Ratio | Statistic::Given) && columns[0].iter().all(|v| *v == 0.0 || *v == 1.0) {
        let n = if what.conditional() { columns[1].iter().sum::<f64>() } else { columns[0].len() as f64 };
        return 3.0 / n;
    }
    e
}

/// 1 つの標本だけで散らばりの大半が決まっているか（平均の無い 1/X など。± も当てにならない）
fn heavy(influence: &[f64]) -> bool {
    let (top, all) = influence.iter().fold((0.0f64, 0.0), |(t, s), z| (t.max(z * z), s + z * z));
    influence.len() >= 500 && top > 0.25 * all && all > 0.0
}

const HEAVY: &str = "極端に離れた標本が 1 つで散らばりの大半を占めています。平均や分散が有限でない量かもしれません（種を替えると大きく変わります）";

/// 標本の数（⚙ の `n`。動かしている間は 1/8）
pub(super) fn count(default: f64) -> usize {
    let n = super::settings().number("n", default).max(1.0).floor();
    let coarse = super::CONTEXT.with(|c| c.borrow().as_ref().is_some_and(|c| c.coarse));
    if coarse && n > 200.0 { (n / 8.0) as usize } else { n as usize }
}

/// 標本の列を `n` 個（時間が来たら途中まで。できた数も返す）
pub(super) fn columns(exprs: &[Expr], params: &Params, n: usize) -> Result<(Rc<Vec<Vec<f64>>>, usize), String> {
    use timing::Resumed;
    // 1 つの式が Σ で何万項にもなることがあるので、区切りは細かく（道すじの表のかたまり [`block_of`] と同じ切り方）
    let progs = exprs.iter().map(|e| compile(e, params)).collect::<Result<Vec<_>, _>>()?;
    let refs: Vec<&Expr> = exprs.iter().collect();
    let key = format!("random\u{1}{n}\u{1}{}", print_of(&refs, params));
    let length = |c: &Rc<Vec<Vec<f64>>>| c.first().map_or(0, Vec::len);
    let unfinished = |k: usize| timing::note_unfinished(&format!("標本 {} 個まで", timing::count_text(k as f64)));
    let mut out = match timing::resume::<Rc<Vec<Vec<f64>>>>(&key) {
        Resumed::Done(c) => {
            timing::save(&key, c.clone(), true);
            return Ok((c, n));
        }
        Resumed::Paused(c) => {
            timing::save(&key, c.clone(), false);
            unfinished(length(&c));
            let k = length(&c);
            return Ok((c, k));
        }
        Resumed::Continue(c) => c.unwrap_or_else(|| Rc::new(vec![Vec::new(); progs.len()])),
    };
    let job = timing::job();
    let mut done = length(&out);
    while done < n {
        let (base, size) = block_of(done);
        let len = (base + size).min(n) - done;
        // 長い道すじは、かたまりの途中でも時間で区切る（初めのかたまりだけは最後まで）
        if done > 0 && !warm(exprs, done, len, &job) {
            timing::save(&key, out.clone(), false);
            unfinished(done);
            return Ok((out, done));
        }
        let at: Vec<f64> = (done..done + len).map(|k| k as f64).collect();
        let mut part = vec![0.0; len];
        for (c, p) in Rc::make_mut(&mut out).iter_mut().zip(&progs) {
            p.eval_batch_real(&[&at], &mut part);
            c.extend_from_slice(&part);
        }
        done += len;
        if done < n && job.out_of_time() {
            timing::save(&key, out.clone(), false);
            unfinished(done);
            return Ok((out, done));
        }
    }
    timing::save(&key, out.clone(), true);
    Ok((out, done))
}

/// 乱数の組 $(X, Y)$・組で作った量 `Z` の標本（値の無い標本は除く）。乱数の入らない式・組でない式なら `None`（文書 25 の FV12）
pub(super) fn cloud_of(e: &Expr, params: &Params) -> Result<Option<Vec<Vec<f64>>>, String> {
    if !crate::expand::current_defs().views.iter().any(|c| held(c).is_some()) {
        return Ok(None);
    }
    let Ok(Expr::Tuple(parts)) = reading(Which::All, || crate::expand::expand(e, params)) else { return Ok(None) };
    if !parts.iter().any(random) || parts.iter().any(|p| matches!(p, Expr::Tuple(_))) {
        return Ok(None);
    }
    let (cols, done) = columns(&parts, params, count(DRAWN))?;
    Ok(Some((0..done).map(|k| cols.iter().map(|c| c[k]).collect::<Vec<f64>>()).filter(|p| p.iter().all(|v| v.is_finite())).collect()))
}

/// 座標の入った平均（$\mathbb{E}[\cos(xX)]$・$P(xX + Y > 0)$）: 乱数だけの部分を先に列にしておき、点ごとに平均を取る関数
fn average_curve(parts: Vec<Expr>, what: Statistic, free: Vec<String>, params: &Params) -> Result<Expr, String> {
    if free.len() > 5 {
        return Err(format!("P(…)・E[…] の中の文字が多すぎます（{}）。乱数とスライダーのほかは 5 つまでです", free.join("・")));
    }
    let n = count(PER_POINT);
    let refs: Vec<&Expr> = parts.iter().collect();
    let key = timing::digest(&[&"average", &n, &what, &print_of(&refs, params)]);
    let (atoms, progs) = parted(&parts, &free, params)?;
    let id = table_of(&key, || {
        let (columns, _) = columns(&atoms, params, n)?;
        let mut stepped = false;
        parts.iter().for_each(|e| walk(e, &mut |e| {
            stepped |= matches!(e, Expr::Call(Func::Piece | Func::Floor | Func::Ceil | Func::Round | Func::Sign | Func::Heaviside | Func::Mod, _));
            stepped
        }));
        Ok(Table::Average(Average { columns: columns.to_vec(), parts: progs, what, stepped }))
    })?;
    crate::expand::add_note(&format!("点ごとに標本 {} 個の平均", timing::count_text(n as f64)));
    Ok(rand_node([num(AVERAGE as f64), num(id as f64)].into_iter().chain(free.into_iter().map(Expr::Var)).collect()))
}

/// 座標 `free` の入った式を、先に列にしておける部分（乱数だけの式）と、その列・座標の順の変数で計算する命令に分ける
pub(super) fn parted(parts: &[Expr], free: &[String], params: &Params) -> Result<(Vec<Expr>, Vec<Program>), String> {
    // 乱数を含み、座標を含まない、いちばん大きな部分を列の名前に
    let mut atoms: Vec<Expr> = Vec::new();
    for e in parts {
        walk(e, &mut |e| {
            let whole = random(e) && free_vars(e, params).is_empty();
            if whole && !atoms.contains(e) {
                atoms.push(e.clone());
            }
            whole
        });
    }
    if !atoms.iter().any(|a| *a == Expr::Var(SAMPLE.into())) {
        atoms.push(Expr::Var(SAMPLE.into()));
    }
    let name = |k: usize| format!("#column{k}");
    let vars: Vec<String> = (0..atoms.len()).map(name).chain(free.iter().cloned()).collect();
    let vars: Vec<&str> = vars.iter().map(String::as_str).collect();
    let progs = parts
        .iter()
        .map(|e| Program::compile_with(&e.rewrite(&|n: &Expr| atoms.iter().position(|a| a == n).map(|k| Expr::Var(name(k)))), &vars, params))
        .collect::<Result<Vec<_>, _>>()?;
    progs.iter().for_each(|p| crate::expand::note_params(p.used_params()));
    Ok((atoms, progs))
}

/// 条件 1 つ `c(x) + S ≥ 0`（S は乱数だけ）の確率の曲線を、並べ替えた標本から引く式。形が違えば `None`
fn rank_curve(event: &Expr, params: &Params) -> Result<Option<Expr>, String> {
    let Some(margins) = events_of(event) else { return Ok(None) };
    let [(margin, strict)] = margins.as_slice() else { return Ok(None) };
    if free_vars(margin, params).is_empty() {
        return Ok(None);
    }
    let Some(l) = linear(margin, params, &|e| random(e) && free_vars(e, params).is_empty()) else { return Ok(None) };
    let total = l.terms.iter().fold(num(0.0), |s, (e, d)| add(s, mul(num(*d), e.clone())));
    let n = count(COUNTED);
    let (columns, done) = columns(std::slice::from_ref(&total), params, n)?;
    if columns[0].iter().any(|v| v.is_nan()) {
        return Ok(None);
    }
    // 続いた値の乱数 2 つの量（和・積・最大）は、2 重積分の累積の表
    let mut sorted: Vec<f64> = columns[0].iter().step_by(4).copied().filter(|v| v.is_finite()).collect();
    sorted.sort_by(f64::total_cmp);
    if let Some(node) = pairs::law(&total, &sorted, params) {
        crate::expand::add_note("標本でなく、密度の積分から求めた曲線です（点の間はなめらかにつないでいます）");
        let edge = Expr::Neg(Box::new(l.rest));
        return Ok(Some(sub(num(1.0), cdf(&node, edge, !*strict).ok_or("内部エラー: 分布の表")?)));
    }
    let id = table_of(&timing::digest(&[&"sorted", &done, &print_of(&[&total], params)]), || {
        let mut s = columns[0].clone();
        s.sort_by(f64::total_cmp);
        Ok(Table::Sorted(s))
    })?;
    crate::expand::add_note(&format!("標本 {} 個から。±{}", timing::count_text(done as f64), width_text(1.0 / (done as f64).sqrt())));
    // S ≥ −c の割合 = 1 − (S < −c の割合)。＞ なら S ≤ −c を引く
    let below = rand_node(vec![num(SHARE as f64), num(id as f64), Expr::Neg(Box::new(l.rest)), num(if *strict { 0.0 } else { 1.0 })]);
    Ok(Some(sub(num(1.0), below)))
}

// ---- 正確な値 ----

/// 1 次式 rest + Σ d·節
pub(super) struct Linear {
    pub(super) rest: Expr,
    pub(super) terms: Vec<(Expr, f64)>,
}

/// 乱数の節（番号・種が決まったもの）
pub(super) fn is_draw(e: &Expr) -> bool {
    // 順序統計量は、もとの乱数と独立でないので、別の乱数 1 つと数えない
    matches!(e, Expr::Call(Func::RandAt, args) if args[0] != num(ranks::RANK as f64) && matches!(args[6], Expr::Var(_)) && args[..6].iter().all(|a| matches!(a, Expr::Num(_))))
}

/// `atom` が真の節についての 1 次式に分ける（係数は数かスライダー。1 次でなければ `None`）
pub(super) fn linear(e: &Expr, params: &Params, atom: &dyn Fn(&Expr) -> bool) -> Option<Linear> {
    if !random(e) {
        return Some(Linear { rest: e.clone(), terms: Vec::new() });
    }
    if atom(e) {
        return Some(Linear { rest: num(0.0), terms: vec![(e.clone(), 1.0)] });
    }
    let scaled = |l: Linear, d: f64, rest: &dyn Fn(Expr) -> Expr| Linear { rest: rest(l.rest), terms: l.terms.into_iter().map(|(n, c)| (n, c * d)).collect() };
    match e {
        Expr::Neg(a) => Some(scaled(linear(a, params, atom)?, -1.0, &|r| Expr::Neg(Box::new(r)))),
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            let (mut l, r) = (linear(a, params, atom)?, linear(b, params, atom)?);
            let s = if *op == BinOp::Sub { -1.0 } else { 1.0 };
            for (n, c) in r.terms {
                match l.terms.iter_mut().find(|t| t.0 == n) {
                    Some(t) => t.1 += s * c,
                    None => l.terms.push((n, s * c)),
                }
            }
            l.rest = bin(*op, l.rest, r.rest);
            Some(l)
        }
        Expr::Bin(BinOp::Mul, a, b) => {
            let (c, l) = if random(a) { (b, a) } else { (a, b) };
            let d = constant(c, params)?;
            Some(scaled(linear(l, params, atom)?, d, &|r| mul(num(d), r)))
        }
        Expr::Bin(BinOp::Div, a, b) => {
            let d = constant(b, params).filter(|d| *d != 0.0)?;
            Some(scaled(linear(a, params, atom)?, 1.0 / d, &|r| div(r, num(d))))
        }
        _ => None,
    }
}

/// 条件の指示関数 `@cases(1,条件;0)` を展開した式の、余裕（≥ 0 で成り立つ。真なら > 0）の並び（「または」のある条件は `None`）
fn events_of(e: &Expr) -> Option<Vec<(Expr, bool)>> {
    let Expr::Call(Func::Piece, args) = e else { return None };
    let (Expr::Num(k), Expr::Num(strict)) = (args.first()?, args.get(1)?) else { return None };
    let k = *k as usize;
    // 場合は 1 つだけで、その値は 1、それ以外は 0
    let one = args.get(2 + k) == Some(&num(1.0)) && args.len() == k + 6 && args[k + 3] == num(0.0) && args[k + 5] == num(0.0);
    let mut out = Vec::new();
    for (j, m) in args.get(2..2 + k)?.iter().enumerate() {
        let s = *strict as u64 >> j & 1 == 1;
        match m {
            // 等号 −|d| ≥ 0 は、d ≥ 0 かつ −d ≥ 0
            Expr::Neg(a) if !s && matches!(&**a, Expr::Call(Func::Abs, _)) => {
                let Expr::Call(_, d) = &**a else { return None };
                out.extend([(d[0].clone(), false), (Expr::Neg(Box::new(d[0].clone())), false)]);
            }
            _ => out.push((m.clone(), s)),
        }
    }
    one.then_some(out)
}

/// 独立な乱数 1 つずつの範囲の条件（「かつ」）の、正確な確率の式。形が違えば `None`
fn exact_prob(margins: &[(Expr, bool)], params: &Params) -> Option<Expr> {
    /// 1 つの乱数の下の端・上の端（値, 端を含まないか）と、|X| ≥ q のような外側の条件か
    struct Range {
        node: Expr,
        low: Option<(Expr, bool)>,
        high: Option<(Expr, bool)>,
        outside: bool,
    }
    if let Some(own) = sums::merged(margins, params) {
        return exact_prob(&own, params);
    }
    let is_abs = |e: &Expr| matches!(e, Expr::Call(Func::Abs, a) if random(&a[0]));
    let mut ranges: Vec<Range> = Vec::new();
    let mut todo: Vec<(Expr, bool, bool)> = margins.iter().rev().map(|(m, s)| (m.clone(), *s, false)).collect();
    while let Some((margin, strict, outside)) = todo.pop() {
        let l = linear(&margin, params, &|e| is_draw(e) || is_abs(e))?;
        let (node, d) = match l.terms.as_slice() {
            [(n, d)] if *d != 0.0 => (n.clone(), *d),
            _ => return None,
        };
        // c + d·X ≥ 0 の端 −c/d
        let edge = div(Expr::Neg(Box::new(l.rest)), num(d));
        if let Expr::Call(Func::Abs, a) = &node {
            // |L| ≤ q は q − L ≥ 0 かつ q + L ≥ 0。|L| ≥ q はその外側（端を含むかは逆）
            let far = d > 0.0;
            if outside || (far && margins.len() > 1) {
                return None;
            }
            todo.push((sub(edge.clone(), a[0].clone()), strict != far, far));
            todo.push((add(edge, a[0].clone()), strict != far, far));
            continue;
        }
        let at = ranges.iter().position(|r| r.node == node).unwrap_or_else(|| {
            ranges.push(Range { node, low: None, high: None, outside });
            ranges.len() - 1
        });
        let side = if d > 0.0 { &mut ranges[at].low } else { &mut ranges[at].high };
        *side = Some(match side.take() {
            None => (edge, strict),
            // 同じ向きの条件が 2 つ（X < 1 かつ X < 2）なら、きついほう
            Some((other, s)) => match (constant(&edge, params), constant(&other, params)) {
                (Some(p), Some(q)) if p == q => (edge, strict || s),
                (Some(p), Some(q)) => if (p > q) == (d > 0.0) { (edge, strict) } else { (other, s) },
                _ if s == strict => (call(if d > 0.0 { Func::Max } else { Func::Min }, vec![edge, other]), s),
                _ => return None,
            },
        });
    }
    // 同じ分布・同じ範囲の因子が続けば、累乗に（X_1, …, X_n の最大の F(a)^n）
    let mut factors: Vec<(Expr, usize)> = Vec::new();
    for r in ranges {
        let p = match (r.low, r.high) {
            // |X| ≥ q: 下の裾 ＋ 上の裾（中の確率を 1 から引くと、遠い裾で桁が落ちる）
            (Some((l, sl)), Some((h, sh))) if r.outside => call(Func::Min, vec![add(cdf(&r.node, l, !sl)?, tail(&r.node, h, !sh)?), num(1.0)]),
            (low, high) => {
                let p = between(&r.node, low, high, params)?;
                if r.outside { sub(num(1.0), p) } else { p }
            }
        };
        match factors.last_mut() {
            Some((q, n)) if *q == p => *n += 1,
            _ => factors.push((p, 1)),
        }
    }
    factors.into_iter().map(|(p, n)| match n {
        1 => p,
        2 => mul(p.clone(), p),
        n => bin(BinOp::Pow, p, num(n as f64)),
    }).reduce(mul)
}

/// 乱数の節が下の端・上の端（値, 端を含まないか）の間にある確率の式。上の裾は累積を 1 から引かずに裾の式で（$P(X > 9)$ の
/// $1 - \Phi(9)$ は 0 になる）、両端が平均より上なら裾どうしの差で求める
fn between(node: &Expr, low: Option<(Expr, bool)>, high: Option<(Expr, bool)>, params: &Params) -> Option<Expr> {
    let positive = |e: Expr| call(Func::Max, vec![e, num(0.0)]);
    let (low, high) = match (low, high) {
        (None, None) => return Some(num(1.0)),
        (None, Some((v, s))) => return cdf(node, v, s),
        (Some((v, s)), None) => return tail(node, v, s),
        (Some(l), Some(h)) => (l, h),
    };
    let lower = positive(sub(cdf(node, high.0.clone(), high.1)?, cdf(node, low.0.clone(), !low.1)?));
    let Some((law, mean)) = law_of_node(node) else { return Some(lower) };
    let upper = positive(sub(tail(node, low.0.clone(), low.1)?, tail(node, high.0.clone(), !high.1)?));
    // 山に比べてとても狭い範囲は、どちらの差でも桁が落ちるので、真ん中の密度 × 幅（幅の 2 乗の誤差しかない）
    if let (Some(a), Some(b), Some(sd)) = (constant(&low.0, params), constant(&high.0, params), Some(law.var().sqrt())) {
        if !law.discrete() && a < b && b - a < 1e-6 * sd {
            if let (Some(p), Some(q)) = (constant(&lower, params), constant(&upper, params)) {
                let thin = law.pdf(0.5 * (a + b)) * (b - a);
                if thin.is_finite() && (thin - p.max(q)).abs() <= 1e-9 {
                    return Some(num(thin));
                }
            }
        }
    }
    Some(when(sub(low.0, num(mean)), upper, lower))
}

/// 表でない分布と、その平均
fn law_of_node(node: &Expr) -> Option<(Dist, f64)> {
    let Expr::Call(Func::RandAt, args) = node else { return None };
    let (Expr::Num(kind), Expr::Num(a), Expr::Num(b)) = (&args[0], &args[1], &args[2]) else { return None };
    let d = dist(*kind as usize, *a, *b)?;
    let mean = d.mean();
    Some((d, mean))
}

/// 乱数の節の上の裾 $P(X > v)$（`strict` でなければ $P(X \ge v)$）の式。1 − [`cdf`] にしない（値が $10^{-16}$ より小さいと 0 になる）
fn tail(node: &Expr, v: Expr, strict: bool) -> Option<Expr> {
    let Some((law, _)) = law_of_node(node) else { return Some(sub(num(1.0), cdf(node, v, !strict)?)) };
    let above = |v: Expr| call(Func::Max, vec![v, num(0.0)]);
    let whole = |v: Expr| if strict { call(Func::Floor, vec![add(v, num(1e-9))]) } else { sub(call(Func::Ceil, vec![sub(v, num(1e-9))]), num(1.0)) };
    Some(match law {
        Dist::Normal { mean, var } if var > 0.0 => mul(num(0.5), call(Func::Erfc, vec![div(sub(v, num(mean)), num((2.0 * var).sqrt()))])),
        Dist::Normal { .. } => return None,
        Dist::Uniform { a, b } => call(Func::Min, vec![above(div(sub(num(b), v), num(b - a))), num(1.0)]),
        Dist::Exp { rate } => call(Func::Exp, vec![mul(num(-rate), above(v))]),
        Dist::Gamma { k, theta } => call(Func::GammaRegQ, vec![num(k), div(above(v), num(theta))]),
        Dist::Beta { a, b } => call(Func::BetaReg, vec![call(Func::Min, vec![above(sub(num(1.0), v)), num(1.0)]), num(b), num(a)]),
        Dist::Poisson { rate } => {
            // P(X > m) = P(m + 1, λ)（下側の正則化したガンマ）
            let m = whole(v);
            when(m.clone(), call(Func::GammaRegP, vec![add(above(m), num(1.0)), num(rate)]), num(1.0))
        }
        Dist::Binomial { n, p } => {
            // P(X > m) = I_p(m + 1, n − m)（0 ≤ m < n）
            let m = whole(v);
            let inside = call(Func::Min, vec![above(m.clone()), num(n - 1.0)]);
            let some = call(Func::BetaReg, vec![num(p), add(inside.clone(), num(1.0)), sub(num(n), inside)]);
            when(sub(m.clone(), num(n)), num(0.0), if n > 0.0 { when(m, some, num(1.0)) } else { num(1.0) })
        }
        _ => {
            let Expr::Call(_, args) = node else { return None };
            let (Expr::Num(kind), Expr::Num(a), Expr::Num(b)) = (&args[0], &args[1], &args[2]) else { return None };
            return laws::share(*kind as usize, *a, *b, v, strict, true);
        }
    })
}

/// 乱数の節の累積 $P(X \le v)$（`strict` なら $P(X < v)$）の式
fn cdf(node: &Expr, v: Expr, strict: bool) -> Option<Expr> {
    let Expr::Call(Func::RandAt, args) = node else { return None };
    let (Expr::Num(kind), Expr::Num(a), Expr::Num(b)) = (&args[0], &args[1], &args[2]) else { return None };
    let (a, b) = (*a, *b);
    if *kind as usize == FROM_TABLE {
        return Some(rand_node(vec![num(SHARE as f64), num(a), v, num(if strict { 1.0 } else { 0.0 })]));
    }
    let above = |v: Expr| call(Func::Max, vec![v, num(0.0)]);
    // 整数の値: v 以下のいちばん大きい整数（端を含まないなら v より小さいもの）
    let whole = |v: Expr| if strict { sub(call(Func::Ceil, vec![sub(v, num(1e-9))]), num(1.0)) } else { call(Func::Floor, vec![add(v, num(1e-9))]) };
    Some(match dist(*kind as usize, a, b)? {
        Dist::Normal { mean, var } if var > 0.0 => mul(num(0.5), call(Func::Erfc, vec![div(sub(num(mean), v), num((2.0 * var).sqrt()))])),
        Dist::Normal { .. } => return None,
        Dist::Uniform { a, b } => call(Func::Min, vec![above(div(sub(v, num(a)), num(b - a))), num(1.0)]),
        Dist::Exp { rate } => sub(num(1.0), call(Func::Exp, vec![mul(num(-rate), above(v))])),
        Dist::Gamma { k, theta } => call(Func::GammaRegP, vec![num(k), div(above(v), num(theta))]),
        Dist::Beta { a, b } => call(Func::BetaReg, vec![call(Func::Min, vec![above(v), num(1.0)]), num(a), num(b)]),
        Dist::Poisson { rate } => {
            let m = whole(v);
            when(m.clone(), call(Func::GammaRegQ, vec![add(above(m), num(1.0)), num(rate)]), num(0.0))
        }
        Dist::Binomial { n, p } => {
            // P(X ≤ m) = I_{1−p}(n − m, m + 1)（0 ≤ m < n）
            let m = whole(v);
            let inside = call(Func::Min, vec![above(m.clone()), num(n - 1.0)]);
            let some = call(Func::BetaReg, vec![num(1.0 - p), sub(num(n), inside.clone()), add(inside, num(1.0))]);
            when(sub(m.clone(), num(n)), num(1.0), if n > 0.0 { when(m, some, num(0.0)) } else { num(0.0) })
        }
        _ => return laws::share(*kind as usize, a, b, v, strict, false),
    })
}

/// 標準正規分布の分位
pub(super) fn normal_level(p: f64) -> f64 {
    super::spread::level_at(&[laws::find("N").map_or(0.0, |k| k.0 as f64), 0.0, 1.0, p], false)
}

/// 乱数の節の平均と分散の式
fn moments(node: &Expr) -> Option<(Expr, Expr)> {
    let Expr::Call(Func::RandAt, args) = node else { return None };
    let (Expr::Num(kind), Expr::Num(a), Expr::Num(b)) = (&args[0], &args[1], &args[2]) else { return None };
    let (m, v) = known_moments(*kind as usize, *a, *b)?;
    Some((num(m), num(v)))
}

fn known_moments(kind: usize, a: f64, b: f64) -> Option<(f64, f64)> {
    if kind != FROM_TABLE {
        return dist(kind, a, b).map(|d| (d.mean(), d.var()));
    }
    match &*table(a as u64)? {
        Table::Density(d, _) => Some((d.mean, d.var)),
        Table::Curve(c) if c.mean.is_finite() => Some((c.mean, c.var)),
        Table::Weighted(w) => Some(w.moments()),
        Table::Values(v, _) => {
            let v = std::slice::from_ref(v);
            Some((statistic(Statistic::Mean, v), statistic(Statistic::Var, v)))
        }
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// 行
// ---------------------------------------------------------------------------

/// 乱数の宣言の行と、乱数の名前を使う行
pub fn row(row: &Row) -> Result<Shaped, String> {
    // ⚙「展開」を入れた行（項ごと・足した所まで・元との差）
    if let Some(scene) = expansion::row(row)? {
        return Ok(Shaped::Scene(scene));
    }
    if let Some(shaped) = given::row(row)? {
        return Ok(shaped);
    }
    if row.source.contains('∼') {
        return declaration_row(row);
    }
    let defs = current_defs();
    let taken = |n: &str| defs.get(n).is_some() || words::taken(n, row.source, row.params, &defs.views, &defs.views.lines());
    // 分布で決めた集合関数 ν(A) = P_X(A)²（文書 41 の CG8）は、測度の機能が性質を言う
    if row.source.contains("P_(") && super::measure::set_function_line(row.source, &defs.views.lines(), row.params) {
        return Ok(Shaped::No);
    }
    if !mentions(row.source, &defs.views) && !words::spelled(row.source, &taken) {
        return Ok(Shaped::No);
    }
    // 道すじの初めの項の行 S_0 = 1・P_0 = (0, 0)（右辺に乱数が無い）は、今までどおりスライダー・点の行
    if let Some((left, right)) = row.source.split_once('=') {
        if named(left).is_some_and(|(n, index)| index.is_empty() && starts_walk(&n)) && !mentions(right, &defs.views) {
            return Ok(Shaped::No);
        }
    }
    if let Some(shaped) = walk_row(row)? {
        return Ok(shaped);
    }
    // 組 (X, Y)・(X, L) の、分布を比べる見せ方（文書 30 の DF1）
    if let Some(show) = super::spread::asked(row.settings) {
        if let Some(items) = super::spread::pair(&mut Expander::new(&defs, row.params), row.source, &defs.views)? {
            let mut s = Scene::new(format!("分布の比較（{}）", items.iter().map(|i| i.count()).collect::<Vec<_>>().join("・")));
            if row.draw {
                super::spread::draw(row, &mut s, show, &items, None)?;
            }
            return Ok(Shaped::Scene(s));
        }
    }
    let rewritten = words::rewritten_row(row.source, &defs.views, &taken);
    let text = rewritten.as_deref().unwrap_or(row.source);
    // 値ごとの条件つきの平均 E[X ∣ Y] だけの行
    if let Some(scene) = moments::given_row(row, text)? {
        return Ok(Shaped::Scene(scene));
    }
    if let Some(e) = quantity(text, &defs.views, row) {
        if let Some(scene) = quantity_row(row, &e)? {
            return Ok(Shaped::Scene(scene));
        }
    }
    // 座標・番号のある行: 標本 1 本の値を入れて、今までの道で描く
    let over = single_row(row, text)?;
    match rewritten {
        Some(text) => Ok(Shaped::Rewrite(text)),
        None => Ok(Shaped::Over(over)),
    }
}

/// 量だけの行（関係の無い式か、作った量の定義 `Y = 式`）なら、その式
fn quantity(text: &str, claims: &super::Claims, row: &Row) -> Option<Expr> {
    let chains = crate::parser::parse_system_with(text, &crate::expand::names()).ok()?;
    let [chain] = chains.as_slice() else { return None };
    match (chain.rels.as_slice(), chain.exprs.as_slice()) {
        ([], [e]) => Some(e.clone()),
        ([Rel::Eq], [Expr::Var(name), e]) => {
            let made = claims.get(name).is_some_and(|c| c.line == row.source && (matches!(held(c), Some(Held::Made(_))) || (matches!(held(c), Some(Held::Start(_))) && starts_walk(name))));
            made.then(|| e.clone())
        }
        _ => None,
    }
}

/// 宣言の行
fn declaration_row(row: &Row) -> Result<Shaped, String> {
    if let Some(Held::Vector(v)) = current_defs().views.iter().find(|c| c.line == row.source).and_then(held) {
        return vector::scene(row, v).map(Shaped::Scene);
    }
    let Some((left, right)) = sides(row.source) else {
        let several = row.source.matches('∼').count() > 1 && !row.source.contains('⇔');
        let first = super::split_outside(row.source, ',').and_then(|v| v.into_iter().find(|a| a.text.contains('∼')));
        return match first.and_then(|a| declared(&a.text)) {
            Some(_) if several => Err("乱数の宣言は 1 行に 1 つずつ書いてください（同じ分布なら X, Y ∼ N(0, 1) のように名前を並べられます）".into()),
            _ => Ok(Shaped::No),
        };
    };
    // ほかの機能が引き受けた行
    if current_defs().views.iter().any(|c| c.line == row.source && held(c).is_none()) {
        return Ok(Shaped::No);
    }
    // ∼ を関係として定義した図では、分布の名前と有限集合のほかは関係
    let relation = crate::expand::relation_line("∼").is_some() || crate::expand::is_set_name("∼");
    if relation && left_names(left).is_some_and(|(names, _)| names.iter().any(|n| crate::expand::is_defined(n))) {
        return Ok(Shaped::No);
    }
    let Some(d) = declared(row.source) else {
        // 乱数のつもりの書き間違い: 左が大文字かギリシャ文字の名前
        let meant = left_names(left).is_some_and(|(names, _)| names.iter().all(|n| usable(n) && (n.chars().next().is_some_and(char::is_uppercase) || n.chars().count() > 1)));
        if relation || !meant {
            return Ok(Shaped::No);
        }
        let known = right.rfind('(').into_iter().chain(right.find('(')).find_map(|open| laws::find(&right[..open])).map(|(k, n)| (laws::name(k), n));
        if known.is_some() && right.matches('(').count() > right.matches(')').count() {
            return Err("分布の括弧が閉じていません".into());
        }
        return match known {
            Some((name, n)) if right.ends_with(')') => Err(format!("分布 {name}(…) の引数は {n} 個です。{HOW}")),
            Some(_) => Err(format!("分布の後ろに式は続けられません（X ∼ N(0, 1) と書いてから、Y = X + 1 のように別の行で作ってください）。{HOW}")),
            // 大文字の名前どうし（A ∼ B）は、集合の対等などの関係かもしれない
            None if !right.contains(|c: char| "(^+-*/{".contains(c)) => Ok(Shaped::No),
            None => Err(format!("この分布は読めません。{HOW}")),
        };
    };
    if let (Spec::Density(f), true) = (&d.spec, relation) {
        if !matches!(crate::expand::function_sides(f), Some((1, 1))) {
            // 関係の行のまま（引き受けたことにはしない）
            return Ok(Shaped::Rewrite(row.source.into()));
        }
    }
    if let Some(bad) = d.names.iter().find(|n| !usable(n)) {
        return Err(format!("{bad} は座標や媒介変数・定数の名前なので、乱数の名前に使えません（X・Y・U のような文字にしてください）"));
    }
    if let Some(name) = d.names.iter().find(|n| row.params.contains_key(*n)) {
        return Err(format!("{name} という名前のスライダーがあるので、乱数の名前に使えません（スライダーの行を消すか、別の文字にしてください）"));
    }
    if let Some((k, _)) = d.names.iter().enumerate().find(|(k, n)| d.names[..*k].contains(n)) {
        return Err(format!("{} が 2 回あります", d.names[k]));
    }
    OWN.with(|o| *o.borrow_mut() = Some(d.names[0].clone()));
    let out = declaration_scene(row, &d);
    OWN.with(|o| *o.borrow_mut() = None);
    out.map(Shaped::Scene)
}

fn declaration_scene(row: &Row, d: &Declared) -> Result<Scene, String> {
    let defs = current_defs();
    let mut x = Expander::new(&defs, row.params);
    // 番号つきは 1 番（番号 2 つなら 1, 1）の分布を描く
    let index = match d.index.len() {
        0 => None,
        1 => Some(num(d.run.as_ref().map_or(1.0, |r| r.first as f64))),
        n => Some(Expr::Tuple(vec![num(1.0); n])),
    };
    let e = reading(Which::All, || draw(&mut x, &d.names[0], d, &Use { name: &d.names[0], index: index.as_ref(), args: &[] }))?;
    let Val::S(e) = e else { return Err("内部エラー: 乱数の値が関数です".into()) };
    let node = |k: usize| match &e {
        Expr::Tuple(items) => items[k].clone(),
        e => e.clone(),
    };
    let Expr::Call(_, args) = node(0) else { return Err("内部エラー: 乱数の節の形".into()) };
    let args: Vec<f64> = args.iter().map(|a| constant(a, row.params).unwrap_or(f64::NAN)).collect();
    let mut notes = Vec::new();
    let what = match &d.spec {
        Spec::Named(kind, texts) => {
            let shown: Vec<String> = texts.iter().zip(&args[1..]).map(|(t, v)| if v.is_nan() { t.clone() } else { short(*v) }).collect();
            notes.extend(laws::note(*kind).map(str::to_string));
            // 詰めた母数（超幾何分布）は、書いた文の値を出す
            let shown = if texts.len() > 2 { texts.iter().map(|t| parameter(&mut x, t, &d.index, &vec![num(1.0); d.index.len()]).ok().and_then(|e| constant(&e, row.params)).map_or(t.clone(), short)).collect() } else { shown };
            format!("{}({})", laws::name(*kind), shown.join(", "))
        }
        Spec::Finite(items) => format!("{{{}}} のどれか（どれも確率 1/{}）", items.join(", "), items.len()),
        Spec::Density(f) => {
            if let Some(Table::Density(t, _)) = table(args[1] as u64).as_deref() {
                notes.push(format!("{f} の積分の値は {}（これで割って密度にしました）", short(t.total)));
            }
            format!("密度 {f}")
        }
    };
    if let Some((m, v)) = known_moments(args[0] as usize, args[1], args[2]).filter(|_| !matches!(e, Expr::Tuple(_)) && !args[1].is_nan()) {
        // 自分の密度の NaN は「有限にならない」、名前のある分布の NaN は「決まらない」
        let or = |v: f64| match v {
            v if v.is_finite() => format!(" {}", short(v)),
            v if v.is_nan() && laws::is_named(args[0] as usize) => "はありません".into(),
            v if v.is_nan() => " 有限になりません".into(),
            _ => "は無限大".into(),
        };
        notes.push(format!("平均{}、分散{}{}", or(m), or(v), if v.is_finite() { format!("（標準偏差 {}）", short(v.sqrt())) } else { String::new() }));
    }
    if let Some(run) = &d.run {
        notes.push(format!("{0}_{1} から {0}_{2} は互いに独立で、どれも同じ分布。図は {0}_{1} の標本", d.names[0], run.first, run.last));
    } else if !d.index.is_empty() {
        let given = matches!(&d.spec, Spec::Named(_, a) if a.iter().any(|a| crate::parser::tokenize(a).is_ok_and(|t| t.iter().any(|t| matches!(&t.tok, Tok::Var(v) if d.index.contains(v))))));
        notes.push(format!("番号ごとに独立{}", if given { "。図は番号 1 の分布" } else { "" }));
    }
    if d.names.len() > 1 {
        notes.push(format!("{} は互いに独立。図は {} の標本", d.names.join("・"), d.names[0]));
    }
    let mut scene = distribution(row, &what, &e, &notes, !matches!(d.spec, Spec::Finite(_)))?;
    let seed = seed_of(&d.names[0]);
    scene.actions.push(Action { label: "引き直す".into(), what: Act::Set("seed".into(), format!("{}", seed + 1.0)) });
    Ok(scene)
}

/// 量の行。座標が残る（分布にできない）なら `None`
fn quantity_row(row: &Row, e: &Expr) -> Result<Option<Scene>, String> {
    let expand = || reading(Which::All, || crate::expand::expand(e, row.params)).map_err(explain);
    // 見積もりを集めながら展開する
    ESTIMATES.with(|s| *s.borrow_mut() = Some(Vec::new()));
    point::reset();
    let all = expand();
    let found = ESTIMATES.with(|s| s.borrow_mut().take()).unwrap_or_default();
    let all = all?;
    let free = free_vars(&all, row.params);
    let estimate = |v: &String| v.starts_with("#estimate");
    if free.iter().any(|v| crate::equation::coord_index(v).is_some() || crate::equation::is_param_var(v) || matches!(v.as_str(), "theta" | "phi" | "r")) {
        return Ok(None);
    }
    // 乱数と見積もりの混ざった式（(X − E[X])²）は、見積もりを数にして分布を描く
    if random(&all) {
        let e = if found.is_empty() { all } else { expand()? };
        return distribution(row, "分布", &e, &[], false).map(Some);
    }
    // 分位・中央値などの値（文書 30 の DF1。見積もりには集めない）・密度の値・確率を足した Σ の値
    let summed = row.source.contains("@sum") && ["@prob(", "p_("].iter().any(|p| row.source.contains(p));
    if found.is_empty() && (super::spread::has_value(row.source) || shorthand::written(row.source, &current_defs().views) || summed || point::used()) {
        if let Some(v) = constant(&all, row.params) {
            return Ok(Some(Scene::new(format!("値 {}", short(v)))));
        }
    }
    if found.is_empty() || matches!(all, Expr::Tuple(_) | Expr::List(..)) {
        // 乱数の入らない値（E[X] だけの点など）は、今までの道で
        return Ok(None);
    }
    let vars: Vec<String> = (0..found.len()).map(estimate_name).collect();
    if let Some(v) = free.iter().find(|v| !estimate(v)) {
        return Err(crate::eval::param_error_in(&all, &vars.iter().map(String::as_str).collect::<Vec<_>>(), row.params).unwrap_or_else(|| format!("変数 '{v}' はここでは使えません")));
    }
    value_scene(row, &all, &vars, &found).map(Some)
}

/// 確率・平均・分散の値の行（`4P(U² + V² ≤ 1)`・`E[X]/2`）: 値と ±、標本を増やしたときの移り変わり
fn value_scene(row: &Row, e: &Expr, vars: &[String], found: &[Estimate]) -> Result<Scene, String> {
    let names: Vec<&str> = vars.iter().map(String::as_str).collect();
    let prog = row.compile(e, &names)?;
    let at = |p: &[f64]| {
        let cols: Vec<&[f64]> = p.iter().map(std::slice::from_ref).collect();
        let mut out = [0.0];
        prog.eval_batch_real(&cols, &mut out);
        out[0]
    };
    let sampled: Vec<f64> = found.iter().map(|f| statistic(f.what, &f.columns)).collect();
    let exact: Option<Vec<(f64, How)>> = found.iter().map(|f| f.exact).collect();
    let best: Vec<f64> = found.iter().zip(&sampled).map(|(f, s)| f.exact.map_or(*s, |e| e.0)).collect();
    // 値の ±: 見積もりごとの傾き × 標本ごとの寄与をまとめてから、散らばりを見る（同じ標本を使う見積もりどうしの相関も入る）
    let n = found.iter().map(|f| f.columns[0].len()).min().unwrap_or(0);
    let mut z = vec![0.0; n];
    let mut lone = 0.0;
    for (k, f) in found.iter().enumerate() {
        let h = 1e-5 * sampled[k].abs().max(1e-3);
        let (mut lo, mut hi) = (sampled.clone(), sampled.clone());
        lo[k] -= h;
        hi[k] += h;
        let slope = (at(&hi) - at(&lo)) / (2.0 * h);
        influence(f.what, &f.columns).iter().zip(&mut z).for_each(|(i, z)| *z += slope * i);
        lone += slope.abs() * if influence(f.what, &f.columns).iter().all(|v| *v == 0.0) { spread(f.what, &f.columns) } else { 0.0 };
    }
    let error = error_of(&z).max(lone);
    // 打ち消し合って残った丸めだけの幅は 0
    let error = if error <= 1e-12 * at(&best).abs().max(1.0) { 0.0 } else { error };
    let count = timing::count_text(n as f64);
    let value = at(&best);
    if !value.is_finite() {
        return Err("値が有限の実数になりません（0 で割る・負の数の √ など）".into());
    }
    let endless = found.iter().find_map(|f| if let Endless::Value(name) = f.endless { Some(name) } else { None });
    let mut s = Scene::new(if let Some(name) = endless {
        format!("{name}は有限になりません（大きさ × 密度の積分が収束しません。標本からの数は、標本を増やしても収束しません）")
    } else if let Some(all) = &exact {
        let how = if all.iter().any(|e| e.1 == How::Integral) { "密度の積分から" } else { "正確" };
        format!("値 {}（{how}）", short(value))
    } else if found.iter().any(|f| f.endless == Endless::Spread) {
        format!("値 {}（標本 {count} 個から。分散が有限でないので、± は出せません）", short(value))
    } else {
        // 値は ± の桁の 1 つ下まで
        let text = if error > 0.0 { format!("{value:.0$}", (1 - error.log10().floor() as i32).clamp(0, 12) as usize).replace('-', "−") } else { short(value) };
        format!("値 {text}（±{}。標本 {count} 個から）", width_text(error))
    });
    if found.iter().any(|f| f.exact.is_none() && heavy_mean(f.what, &f.columns)) {
        s.note(HEAVY);
    }
    if exact.is_some() {
        let width = if found.iter().any(|f| f.endless == Endless::Spread) { "分散が有限でないので、± は出せません".to_string() } else { format!("±{}", width_text(error)) };
        s.note(format!("標本 {count} 個からは {}（{width}）", short(at(&sampled))));
    }
    if !row.draw {
        return Ok(s);
    }
    // 初めの m 個だけで見積もった値の移り変わり
    let steps = steps(n, 160, 10);
    let ys = running(&steps, found).iter().map(|p| at(p)).map(|v| if v.is_finite() { v } else { f64::NAN }).collect();
    let mut series = vec![Series { name: "標本からの値".into(), ys }];
    if exact.is_some() {
        series.push(Series { name: "正確な値".into(), ys: vec![value; steps.len()] });
    }
    s.graphs.push(MiniSeries { title: "標本を増やしたときの値".into(), xs: steps.iter().map(|&m| m as f64).collect(), series, log: [false, false], follow: Follow::None });
    Ok(s)
}

/// 初めの m 個（`steps` の順）だけでの、見積もりの値
fn running(steps: &[usize], found: &[Estimate]) -> Vec<Vec<f64>> {
    let mut out = vec![Vec::new(); steps.len()];
    for f in found {
        let (mut a, mut b, mut c, mut k) = (0.0, 0.0, 0.0, 0);
        let shift = f.columns[0].first().copied().unwrap_or(0.0);
        for (o, &m) in out.iter_mut().zip(steps) {
            while k < m {
                let x = f.columns[0][k];
                a += x;
                b += (x - shift) * (x - shift);
                c += f.columns.get(1).map_or(0.0, |v| v[k]);
                k += 1;
            }
            let (n, mean) = (m as f64, a / m as f64);
            o.push(match f.what {
                Statistic::Mean => mean,
                Statistic::Var => b / n - (mean - shift) * (mean - shift),
                Statistic::Ratio | Statistic::Given => a / c,
                Statistic::GivenVar | Statistic::Cov | Statistic::Corr | Statistic::Cumulant(_) => {
                    let first: Vec<Vec<f64>> = f.columns.iter().map(|v| v[..m].to_vec()).collect();
                    statistic(f.what, &first)
                }
            });
        }
    }
    out
}

/// 初めの m 個の m の並び: 1 か `first` から n まで、等しい比で `count` 個ほど（最後は n）
fn steps(n: usize, count: usize, first: usize) -> Vec<usize> {
    let from = first.min(n).max(1);
    let ratio = n as f64 / from as f64;
    let mut out: Vec<usize> = (0..count).map(|k| (from as f64 * ratio.powf(k as f64 / (count - 1).max(1) as f64)).round() as usize).collect();
    out.dedup();
    out
}

/// 標本 1 本で描く行に重ねる絵（読み方の注と、⚙「重ねる本数」の曲線・数列）
fn single_row(row: &Row, text: &str) -> Result<Scene, String> {
    let mut s = Scene::default();
    let chains = crate::parser::parse_system_with(text, &crate::expand::names()).unwrap_or_default();
    // 座標の無い条件（X ≤ 1・X² + Y² = 1）は、標本 1 本で成り立つかを見ても意味が無い
    let coordinate = |v: &String| crate::equation::coord_index(v).is_some() || crate::equation::is_param_var(v) || matches!(v.as_str(), "theta" | "phi" | "r");
    for c in chains.iter().filter(|c| !c.rels.is_empty()) {
        let mut vars = Vec::new();
        c.exprs.iter().for_each(|e| e.collect_vars(&mut vars));
        let defines = matches!(&c.exprs[0], Expr::Index { .. } | Expr::Apply { .. }) || matches!((&c.exprs[0], c.rels.as_slice()), (Expr::Var(v), [Rel::Eq]) if !random_claim(&current_defs().views, v));
        if !defines && !vars.iter().any(|v| coordinate(v) && !random_claim(&current_defs().views, v)) {
            // 標本によらず決まる項だけの式 D_4 = 1/2 は、数の式
            let defs = current_defs();
            let random: Vec<&String> = vars.iter().filter(|v| random_claim(&defs.views, v)).collect();
            if !random.is_empty() && random.iter().all(|v| settled(&defs.views, v)) {
                return Ok(s);
            }
            // 平均・確率の値との等式で、決めていない文字がある
            if ["@prob", "@mean(", "@var(", "@cov", "@corr", "@cumulant", "@pdf"].iter().any(|n| text.contains(n)) {
                if let Some(v) = vars.iter().find(|v| !random_claim(&defs.views, v) && !row.params.contains_key(*v) && defs.get(v).is_none()) {
                    return Err(format!("変数 '{v}' はここでは使えません（パラメータとして定義してください）"));
                }
            }
            return Err("乱数の条件だけの行は描けません。成り立つ確率は P(X ≤ 1) のように書いてください".into());
        }
    }
    let before = SINGLE.get();
    let mut stepped = false;
    for e in chains.iter().flat_map(|c| &c.exprs) {
        // 誤りは、今までの道が出す。見積もりの注（標本 … 個から）も、そのときに付く
        stepped |= crate::expand::isolated(|| crate::expand::expand(e, row.params).is_ok_and(|e| crate::expand::numeric_used() && steps_in(&e, row.params)));
    }
    if stepped {
        return Err("標本から数えた確率や、番号で引く乱数は、細かく見ると段になっているので微分できません（密度は、量だけの行 Y のヒストグラムで見られます）".into());
    }
    // 式として読めない行（集合など）と数列は、乱数の名前が書いてあるので使ったとみる
    let sequence = chains.iter().any(|c| matches!(c.exprs[0], Expr::Index { .. }));
    if SINGLE.get() == before && !chains.is_empty() && !sequence {
        return Ok(s);
    }
    let first = row.settings.number("sample", 1.0).max(1.0).floor() as u64;
    s.note(format!("乱数は標本 {first} 本目の値"));
    let copies = row.settings.number("copies", 1.0).max(1.0).floor() as u64;
    if copies > 1 && row.draw && row.flat {
        let copies = if row.coarse { copies.min(8) } else { copies };
        if let Some((points, drawn, dots)) = copy_curves(row, &chains, first, copies) {
            let layer = Layer::new(Role::Aux, &points).named("ほかの標本");
            if dots { s.point(layer) } else { s.line(layer) };
            s.note(format!("{} 本を重ねました（{first}〜{} 本目）", drawn + 1, first + drawn));
        }
    }
    Ok(s)
}

/// 展開した式に、座標で値の飛ぶ乱数の節（標本を数えた確率・番号が座標で変わる乱数）があるか
fn steps_in(e: &Expr, params: &Params) -> bool {
    let mut found = false;
    walk(e, &mut |e| {
        if let Expr::Call(Func::RandAt, args) = e {
            let moving = args.iter().any(|a| !free_vars(a, params).is_empty());
            let smooth = args[0] == num(AVERAGE as f64) && matches!(&args[1], Expr::Num(id) if matches!(table(*id as u64).as_deref(), Some(Table::Average(a)) if !a.stepped));
            // 有限個の値・自分の密度の累積も、表から引くので段か折れ線
            found |= moving && !smooth;
        }
        found
    });
    found
}

/// 2 本目からの曲線 `y = f(x)`（・関数の定義 `f(x) = …`）か数列の点 `a_n = …`。描けた本数と、点か
pub(super) fn copy_curves(row: &Row, chains: &[crate::parser::Chain], first: u64, copies: u64) -> Option<(Vec<P3>, u64, bool)> {
    let [chain] = chains else { return None };
    let ([Rel::Eq], [left, right]) = (chain.rels.as_slice(), chain.exprs.as_slice()) else { return None };
    let (var, body, dots) = match left {
        Expr::Var(y) if y == "y" => ("x".to_string(), right.clone(), false),
        Expr::Apply { args, primes: 0, .. } => match args.as_slice() {
            [Expr::Var(v)] => (v.clone(), right.clone(), false),
            _ => return None,
        },
        Expr::Index { index, name } => match &**index {
            // 漸化式（右辺に自分の名前）は、項そのものを番号ごとに展開する
            Expr::Var(n) => (n.clone(), Expr::Index { name: name.clone(), index: index.clone() }, true),
            _ => return None,
        },
        _ => return None,
    };
    let (lo, hi) = (row.view[0], row.view[1]);
    let job = timing::job();
    let mut out: Vec<P3> = Vec::new();
    let mut drawn = 0;
    for k in 1..copies {
        if k > 1 && job.out_of_time() {
            timing::note_unfinished(&format!("重ねた標本 {} 本まで", k));
            break;
        }
        let one = |e: &Expr| crate::expand::isolated(|| reading(Which::One(Some(first - 1 + k)), || crate::expand::expand(e, row.params)));
        if dots {
            // 番号ごとの値（定義の無い番号は飛ばす）
            for m in lo.ceil().max(0.0) as i64..=hi.floor() as i64 {
                let e = body.substitute(&|v: &str| (v == var).then(|| num(m as f64)));
                if let Some(y) = one(&e).ok().and_then(|e| constant(&e, row.params)) {
                    out.push(row.place(&[m as f64, y]));
                }
                if job.out_of_time() {
                    break;
                }
            }
        } else {
            let e = one(&body).ok()?;
            let prog = Program::compile_with(&e, &[var.as_str()], row.params).ok()?;
            const POINTS: usize = 1200;
            let xs: Vec<f64> = crate::log_axes::spread(lo, hi, POINTS);
            let mut ys = vec![0.0; xs.len()];
            prog.eval_batch_real(&[&xs], &mut ys);
            let at = |x: f64| {
                let mut y = [0.0];
                prog.eval_batch_real(&[&[x]], &mut y);
                y[0]
            };
            for (j, (&x, &y)) in xs.iter().zip(&ys).enumerate() {
                if j > 0 && jumps(&at, (xs[j - 1], ys[j - 1]), (x, y), 0.02 * (row.view[3] - row.view[2])) {
                    out.push(BREAK);
                }
                out.push(if y.is_finite() { row.place(&[x, y]) } else { BREAK });
            }
            out.push(BREAK);
        }
        drawn += 1;
    }
    (!out.is_empty()).then_some((out, drawn, dots))
}

/// 隣の点との間に跳びがあるか（半分にしていっても差が縮まらない）
pub(super) fn jumps(at: &dyn Fn(f64) -> f64, mut a: (f64, f64), mut b: (f64, f64), least: f64) -> bool {
    for _ in 0..30 {
        if !((a.1 - b.1).abs() > least) {
            return false;
        }
        let x = 0.5 * (a.0 + b.0);
        let m = (x, at(x));
        if (m.1 - a.1).abs() > (m.1 - b.1).abs() { b = m } else { a = m }
    }
    true
}

// ---------------------------------------------------------------------------
// 漸化式の標本経路（FV11）: S_(n+1) = 0.9 S_(n) + ε_(n)
//
// 番号と標本の番号から引く表 [`Walks`] を 1 つ作る（互いに使い合う数列は、まとめて 1 つの表）。式の中の `S_(k)` は、表から引く命令
// `Func::RandAt`（種類 [`WALK`]）になるので、S_20・P(S_10 > 0)・E[S_5]・(X_n, Y_n)・y = S_(round(x)) が、どれも今までの道でそのまま計算できる。
// 道すじの番号は標本の番号と同じ: ε_n の標本 k 本目だけを使って、道すじ k 本目ができる（本数・標本の数・計算の順番を変えても同じ値）。
// 式を入れ子に開かないので、右辺に S_n が 2 回出ても、仕事は段の数に比例する
// ---------------------------------------------------------------------------

/// 初めの項を探す番号の終わり
const LAST_START: i64 = 50;
/// 1 つのかたまりの標本の数（初めのかたまりは小さい。標本 1 本だけの行で、512 本ぶんを計算しない）
const FIRST_BLOCK: usize = 32;
const BLOCK: usize = 512;
/// 段の値を全部覚えておく大きさ（かたまり 1 つの、数の個数）と、表 1 つのかたまりの大きさの合計。超えた段は、頼まれたら計算し直す
const KEPT_ROWS: usize = 1 << 19;
const KEPT_NUMBERS: usize = 1 << 23;

/// 1 段の決まり（変数は [`Walks::vars`]）
enum Law {
    /// 番号を変数のままにした式
    Same(Vec<Program>),
    /// 番号ごとに展開した式（Σ の端に n があるなど、番号が数でないと展開できない右辺）
    Each { body: Expr, var: String, shift: i64, made: RefCell<std::collections::HashMap<i64, Vec<Program>>> },
}

/// 道すじの表
pub(super) struct Walks {
    names: Vec<String>,
    /// 名前ごとの、値の成分の数と、1 段の並びの中の始まり
    comps: Vec<usize>,
    offset: Vec<usize>,
    /// 1 段の数の個数（標本 1 本あたり）
    width: usize,
    /// 名前ごとの初めの項（番号 → 成分の式。変数は標本の番号）
    starts: Vec<BTreeMap<i64, Vec<Program>>>,
    laws: Vec<Law>,
    /// 同じ番号の項どうしを計算する順
    order: Vec<usize>,
    /// いちばん小さい番号
    from: i64,
    /// 何段前まで使うか
    depth: usize,
    blocks: RefCell<Vec<Block>>,
}

/// 続いた標本のかたまり 1 つの、計算した所まで
struct Block {
    base: usize,
    size: usize,
    /// 初めの段から順の値（[`KEPT_ROWS`] まで）
    rows: Vec<f64>,
    /// 次に計算する番号と、その前の `depth` 段（新しいものが前）
    next: i64,
    before: Vec<Vec<f64>>,
    /// 頼まれた段（覚えきれない先の段）
    asked: Vec<(i64, Vec<f64>)>,
}

/// 標本の番号のかたまり（始まりと大きさ）
pub(super) fn block_of(sample: usize) -> (usize, usize) {
    if sample < FIRST_BLOCK {
        (0, FIRST_BLOCK)
    } else if sample < BLOCK {
        (FIRST_BLOCK, BLOCK - FIRST_BLOCK)
    } else {
        (sample / BLOCK * BLOCK, BLOCK)
    }
}

impl Walks {
    /// 1 段前（`lag` = 1）までの値の変数の名前
    fn lagged(name: usize, comp: usize, lag: usize) -> String {
        format!("#walk{name}_{comp}_{lag}")
    }

    /// 決まりの式の変数: 番号・標本の番号・名前と成分と「何段前か」ごとの値
    fn vars(comps: &[usize], depth: usize) -> Vec<String> {
        let mut out = vec!["#n".to_string(), SAMPLE.to_string()];
        for (m, &c) in comps.iter().enumerate() {
            for c in 0..c {
                out.extend((0..=depth).map(|lag| Walks::lagged(m, c, lag)));
            }
        }
        out
    }

    /// 番号 j の段の値（標本ごと。成分の順に並べる）。`before` は前の段（新しいものが前）
    fn step(&self, j: i64, samples: &[f64], before: &[Vec<f64>]) -> Vec<f64> {
        let n = samples.len();
        let mut now = vec![f64::NAN; self.width * n];
        let nothing = vec![f64::NAN; n];
        let number = vec![j as f64; n];
        for &m in &self.order {
            let mut out = vec![f64::NAN; self.comps[m] * n];
            if let Some(start) = self.starts[m].get(&j) {
                for (p, o) in start.iter().zip(out.chunks_exact_mut(n)) {
                    p.eval_batch_real(&[samples], o);
                }
            } else {
                let mut inputs: Vec<&[f64]> = vec![&number, samples];
                for (at, &c) in self.offset.iter().zip(&self.comps) {
                    for c in *at..at + c {
                        inputs.push(&now[c * n..(c + 1) * n]);
                        inputs.extend((0..self.depth).map(|lag| before.get(lag).map_or(&nothing[..], |b| &b[c * n..(c + 1) * n])));
                    }
                }
                let run = |progs: &[Program], out: &mut [f64]| progs.iter().zip(out.chunks_exact_mut(n)).for_each(|(p, o)| p.eval_batch_real(&inputs, o));
                match &self.laws[m] {
                    Law::Same(progs) => run(progs, &mut out),
                    Law::Each { made, .. } => {
                        if let Some(progs) = made.borrow().get(&j) {
                            run(progs, &mut out);
                        }
                    }
                }
            }
            now[self.offset[m] * n..(self.offset[m] + self.comps[m]) * n].copy_from_slice(&out);
        }
        now
    }

    /// 番号ごとに展開する決まりを、番号 `to` まで用意する
    fn ready(&self, params: &Params, to: i64) -> Result<(), String> {
        for (m, law) in self.laws.iter().enumerate() {
            let Law::Each { body, var, shift, made } = law else { continue };
            for j in self.from..=to {
                if self.starts[m].contains_key(&j) || made.borrow().contains_key(&j) || self.starts[m].keys().next().is_some_and(|f| j < *f) {
                    continue;
                }
                let e = body.substitute(&|v: &str| (v == var).then(|| num((j - shift) as f64)));
                let progs = compile_law(&e, params, &self.names[m], &self.comps, m, self.depth)?;
                made.borrow_mut().insert(j, progs);
            }
        }
        Ok(())
    }

    /// かたまりを番号 `to` まで進める（時間が来たら途中で止めて `false`）
    fn advance(&self, b: &mut Block, to: i64, job: Option<&timing::Job>) -> bool {
        let samples: Vec<f64> = (b.base..b.base + b.size).map(|k| k as f64).collect();
        let row = self.width * b.size;
        while b.next <= to {
            let now = self.step(b.next, &samples, &b.before);
            if b.rows.len() == (b.next - self.from) as usize * row && b.rows.len() + row <= KEPT_ROWS.max(row * (self.depth + 1)) {
                b.rows.extend_from_slice(&now);
            }
            if b.next == to && b.rows.len() <= (to - self.from) as usize * row {
                if b.asked.len() >= 8 {
                    b.asked.remove(0);
                }
                b.asked.push((to, now.clone()));
            }
            b.before.insert(0, now);
            b.before.truncate(self.depth);
            b.next += 1;
            if b.next % 64 == 0 && b.next <= to && job.is_some_and(timing::Job::out_of_time) {
                return false;
            }
        }
        true
    }

    /// かたまりを取り出して、番号 j の段が引けるようにする。途中で止まったら `false`
    fn reach(&self, sample: usize, j: i64, job: Option<&timing::Job>) -> bool {
        let (base, size) = block_of(sample);
        let taken = {
            let mut blocks = self.blocks.borrow_mut();
            let at = blocks.iter().rposition(|b| b.base == base);
            at.map(|at| blocks.remove(at))
        };
        let mut b = taken.unwrap_or_else(|| Block { base, size, rows: Vec::new(), next: self.from, before: Vec::new(), asked: Vec::new() });
        let row = self.width * size;
        let there = |b: &Block| (j - self.from) as usize * row < b.rows.len() || b.asked.iter().any(|a| a.0 == j);
        let mut done = true;
        if !there(&b) {
            if b.next > j {
                // 通り過ぎた段: 覚えている終わりからやり直す
                let kept = b.rows.len() / row;
                b.next = self.from + kept as i64;
                b.before = (0..self.depth.min(kept)).map(|lag| b.rows[(kept - 1 - lag) * row..(kept - lag) * row].to_vec()).collect();
            }
            done = self.advance(&mut b, j, job);
        }
        let mut blocks = self.blocks.borrow_mut();
        blocks.push(b);
        while blocks.len() > 1 && blocks.iter().map(|b| b.rows.len()).sum::<usize>() > KEPT_NUMBERS {
            blocks.remove(0);
        }
        done
    }

    /// 番号 j の、並びの `column` 番目の値
    fn at(&self, j: i64, column: usize, sample: usize) -> f64 {
        if j < self.from || column >= self.width {
            return f64::NAN;
        }
        for _ in 0..2 {
            let found = self.blocks.borrow().iter().rev().find(|b| (b.base..b.base + b.size).contains(&sample)).and_then(|b| {
                let row = self.width * b.size;
                let at = column * b.size + sample - b.base;
                let start = (j - self.from) as usize * row;
                b.rows.get(start + at).copied().or_else(|| b.asked.iter().find(|a| a.0 == j).map(|a| a.1[at]))
            });
            if let Some(v) = found {
                return v;
            }
            self.reach(sample, j, None);
        }
        f64::NAN
    }
}

/// 数列の項を、`f` の返した式に置き換える（条件の中も）
fn rewrite_terms(e: &Expr, params: &Params, f: &dyn Fn(&str, &Expr) -> Option<Expr>) -> Expr {
    e.rewrite(&|e: &Expr| match e {
        Expr::Index { name, index } => f(name, index),
        Expr::Var(v) if !params.contains_key(v) => {
            let (head, digits) = crate::expand::split_subscript(v)?;
            f(head, &num(digits.parse().ok()?))
        }
        Expr::Cond(c) => Some(Expr::Cond(Box::new(c.rewrite_exprs(&|e: &Expr| Some(rewrite_terms(e, params, f)))))),
        _ => None,
    })
}

/// 初めの項の式（スライダー S0・同じ行の S_0 = 1・乱数 S_0 ∼ …・乱数から作った S_0 = 2X・点 P_0 = (0, 0)）
pub(super) fn start_of(name: &str, k: i64, params: &Params) -> Option<Expr> {
    let defs = current_defs();
    let own = format!("{name}{k}");
    if params.contains_key(&own) {
        return Some(Expr::Var(own));
    }
    if let Some(e) = defs.coordinate_start(name, k) {
        return Some(e.clone());
    }
    let random = defs.views.get(&own).is_some_and(|c| matches!(held(c), Some(Held::Base(_) | Held::Start(_))));
    (random || matches!(defs.get(&own), Some(crate::expand::Def::Value(_)))).then_some(Expr::Var(own))
}

/// 乱数を使う数列（関数・数列の定義として読ませた行）か
fn random_sequence(name: &str) -> bool {
    let defs = current_defs();
    defs.seq(name).is_some() && defs.views.get(name).is_some_and(|c| matches!(held(c), Some(Held::Passed)))
}

/// 作った道すじの表（定義・スライダー・⚙ のどれかが変わったら作り直す）
struct Kept {
    defs: Rc<crate::expand::Defs>,
    params: Params,
    settings: super::Settings,
    /// 名前 → 表の番号（道すじの形でない数列は `None`）と、作るときに使った定義とスライダー
    tables: std::collections::HashMap<String, (Option<u64>, Vec<String>, Vec<String>)>,
}

thread_local! {
    static KEPT: RefCell<Option<Kept>> = const { RefCell::new(None) };
    /// 表を作っている途中の名前
    static MAKING: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// 数列 `name` の道すじの表の番号と中身。前の項を使わない数列・この道で読めない形なら `None`（今までの道）
fn walks(name: &str, params: &Params) -> Result<Option<(u64, Rc<Table>)>, String> {
    if !random_sequence(name) {
        return Ok(None);
    }
    let (defs, settings) = (current_defs(), super::settings());
    let kept = KEPT.with(|k| {
        let mut k = k.borrow_mut();
        let same = k.as_ref().is_some_and(|k| Rc::ptr_eq(&k.defs, &defs) && k.settings == settings && k.params == *params);
        if !same {
            *k = Some(Kept { defs: defs.clone(), params: params.clone(), settings, tables: Default::default() });
        }
        k.as_ref().and_then(|k| k.tables.get(name).cloned())
    });
    if let Some((id, used, sliders)) = kept {
        used.iter().for_each(|n| crate::expand::note_used(n));
        crate::expand::note_params(&sliders);
        match id {
            None => return Ok(None),
            Some(id) => {
                if let Some(t) = table(id) {
                    return Ok(Some((id, t)));
                }
            }
        }
    }
    let before = MAKING.with(|m| m.borrow().len());
    let made = make_walks(name, params);
    MAKING.with(|m| m.borrow_mut().truncate(before));
    let id = made?;
    KEPT.with(|k| {
        if let Some(k) = k.borrow_mut().as_mut() {
            k.tables.insert(name.into(), (id, crate::expand::used(), crate::expand::used_params()));
        }
    });
    Ok(match id {
        Some(id) => table(id).map(|t| (id, t)),
        None => None,
    })
}

fn make_walks(name: &str, params: &Params) -> Result<Option<u64>, String> {
    let defs = current_defs();
    // この数列が使う、乱数の数列を全部集める
    let mut names = vec![name.to_string()];
    // 名前ごとの、使う項（名前, 何段前か）
    let mut uses: Vec<Vec<(usize, usize)>> = Vec::new();
    let mut k = 0;
    while k < names.len() {
        let Some((var, shift, body)) = defs.seq(&names[k]).and_then(crate::expand::Seq::single_step) else { return Ok(None) };
        let bad = Cell::new(crate::parser::uses_i(body));
        let found: RefCell<Vec<(String, usize)>> = RefCell::new(Vec::new());
        let _ = rewrite_terms(body, params, &|m, index| {
            if random_sequence(m) {
                match crate::expand::sequence_index(index, var) {
                    Some((1, s)) if s <= shift => found.borrow_mut().push((m.to_string(), (shift - s) as usize)),
                    Some((0, c)) if start_of(m, c, params).is_some() => {}
                    _ => bad.set(true),
                }
            }
            None
        });
        let mut seen = Vec::new();
        body.collect_vars(&mut seen);
        if bad.get() || seen.iter().any(|v| crate::equation::coord_index(v).is_some() && !params.contains_key(v)) {
            return Ok(None);
        }
        let mut own = Vec::new();
        for (m, lag) in found.into_inner() {
            let at = names.iter().position(|n| *n == m).unwrap_or_else(|| {
                names.push(m);
                names.len() - 1
            });
            if !own.contains(&(at, lag)) {
                own.push((at, lag));
            }
        }
        uses.push(own);
        k += 1;
    }
    // 自分から自分へ戻れるか（前の項を使う数列か）
    let returns = |from: usize| {
        let (mut seen, mut todo) = (vec![false; names.len()], vec![from]);
        while let Some(m) = todo.pop() {
            for &(next, _) in &uses[m] {
                if next == from {
                    return true;
                }
                if !std::mem::replace(&mut seen[next], true) {
                    todo.push(next);
                }
            }
        }
        false
    };
    if !returns(0) {
        return Ok(None);
    }
    // 初めの項
    let found: Vec<BTreeMap<i64, Expr>> = names.iter().map(|m| (0..=LAST_START).filter_map(|k| Some((k, start_of(m, k, params)?))).collect_tree()).collect();
    if (0..names.len()).any(|m| found[m].is_empty() && returns(m)) {
        // 初項が無い: 今までの道が、どの初項が要るかを言う
        return Ok(None);
    }
    let order = same_number_order(&names, &uses)?;
    MAKING.with(|m| m.borrow_mut().extend(names.iter().cloned()));
    let expand = |e: &Expr| -> Result<Vec<Expr>, String> {
        match reading(Which::All, || Expander::new(&defs, params).val(e)).map_err(explain)? {
            Val::S(Expr::Tuple(items)) => Ok(items),
            Val::S(e) => Ok(vec![e]),
            Val::Fn { .. } => Err(format!("{name} の右辺が関数になっています（引数を付けてください）")),
        }
    };
    let mut starts = Vec::new();
    let mut comps = Vec::new();
    let mut print = String::new();
    for (m, list) in found.iter().enumerate() {
        let mut own = BTreeMap::new();
        let mut size = 1;
        for (j, e) in list {
            let parts = expand(e)?;
            if !own.is_empty() && parts.len() != size {
                return Err(format!("{} の初めの項の、成分の数が違います", names[m]));
            }
            size = parts.len();
            print += &format!("{j}{}", print_of(&parts.iter().collect::<Vec<_>>(), params));
            own.insert(*j, parts.iter().map(|p| compile(p, params)).collect::<Result<Vec<_>, _>>()?);
        }
        starts.push(own);
        comps.push(size);
    }
    let depth = uses.iter().flatten().map(|u| u.1).max().unwrap_or(1);
    let mut laws = Vec::new();
    for (m, own) in names.iter().enumerate() {
        let (var, shift, body) = defs.seq(own).and_then(crate::expand::Seq::single_step).ok_or("内部エラー: 数列の規則")?;
        // 前の項を変数に
        let body = rewrite_terms(body, params, &|other, index| {
            let at = names.iter().position(|n| n == other)?;
            let (1, s) = crate::expand::sequence_index(index, var)? else { return None };
            let parts: Vec<Expr> = (0..comps[at]).map(|c| Expr::Var(Walks::lagged(at, c, (shift - s) as usize))).collect();
            Some(if parts.len() == 1 { parts[0].clone() } else { Expr::Tuple(parts) })
        });
        // 左辺の番号 j = n + shift なので、n は j − shift
        let n = if shift == 0 { Expr::Var("#n".into()) } else { sub(Expr::Var("#n".into()), num(shift as f64)) };
        let general = body.substitute(&|v: &str| (v == var).then(|| n.clone()));
        print += &format!("{own}{shift}{var}");
        match expand(&general) {
            Ok(parts) => {
                print += &print_of(&parts.iter().collect::<Vec<_>>(), params);
                laws.push(Law::Same(compile_parts(&parts, params, own, &comps, m, depth)?));
            }
            Err(_) => {
                // 番号を数にしてから展開する。使う定義は文に出ないので、指紋には定義の表の全部を入れる
                print += &timing::digest(&[&body, params, &defs]);
                laws.push(Law::Each { body, var: var.into(), shift, made: RefCell::default() });
            }
        }
    }
    let mut width = 0;
    let offset = comps
        .iter()
        .map(|c| {
            width += c;
            width - c
        })
        .collect();
    let from = starts.iter().filter_map(|s| s.keys().next()).min().copied().unwrap_or(0);
    let walks = Walks { names: names.clone(), comps, offset, width, starts, laws, order, from, depth, blocks: RefCell::default() };
    walks.ready(params, from + 1)?;
    table_of(&format!("walk{}{}{print}", names.join(","), timing::digest(&[&super::settings()])), || Ok(Table::Walks(walks))).map(Some)
}

/// 右辺を展開して、決まりの式にする（番号ごとに展開する形）
fn compile_law(e: &Expr, params: &Params, name: &str, comps: &[usize], m: usize, depth: usize) -> Result<Vec<Program>, String> {
    let defs = current_defs();
    let parts = match reading(Which::All, || Expander::new(&defs, params).val(e)).map_err(explain)? {
        Val::S(Expr::Tuple(items)) => items,
        Val::S(e) => vec![e],
        Val::Fn { .. } => return Err(format!("{name} の右辺が関数になっています（引数を付けてください）")),
    };
    compile_parts(&parts, params, name, comps, m, depth)
}

fn compile_parts(parts: &[Expr], params: &Params, name: &str, comps: &[usize], m: usize, depth: usize) -> Result<Vec<Program>, String> {
    if parts.len() != comps[m] {
        return Err(format!("{name} の右辺は成分が {} 個ですが、初めの項は {} 個です", parts.len(), comps[m]));
    }
    let vars = Walks::vars(comps, depth);
    let vars: Vec<&str> = vars.iter().map(String::as_str).collect();
    parts
        .iter()
        .map(|p| {
            let prog = Program::compile_with(p, &vars, params).map_err(|e| {
                let plain = e.clone();
                crate::eval::param_error(e, || plain)
            })?;
            crate::expand::note_params(prog.used_params());
            Ok(prog)
        })
        .collect()
}

/// 同じ番号の項どうしの使い方（B_(n+1) = A_(n+1) + 1）から、計算する順を決める
fn same_number_order(names: &[String], uses: &[Vec<(usize, usize)>]) -> Result<Vec<usize>, String> {
    let mut order: Vec<usize> = Vec::new();
    while order.len() < names.len() {
        let next = (0..names.len()).find(|m| !order.contains(m) && uses[*m].iter().all(|(other, lag)| *lag > 0 || order.contains(other)));
        match next {
            Some(m) => order.push(m),
            None => {
                let rest: Vec<&str> = (0..names.len()).filter(|m| !order.contains(m)).map(|m| names[m].as_str()).collect();
                return Err(format!("{} の漸化式が循環しています（同じ番号の項を互いに使っています。右辺は前の番号の項で書いてください）", rest.join("・")));
            }
        }
    }
    Ok(order)
}

/// 式の中の、乱数の数列の項 `S_(k)`。前の項を使わない数列・関数なら `None`（今までの道）
fn walk_value(x: &mut Expander, claim: &Claim, of: &Use) -> Result<Option<Val>, String> {
    let (Some(index), true) = (of.index, of.args.is_empty()) else { return Ok(None) };
    let name = claim.name();
    if MAKING.with(|m| m.borrow().iter().any(|n| n == name)) {
        // 右辺の S_0 は、初めの項の式
        let start = constant(&x.scalar(index)?, x.params).and_then(|k| start_of(name, k as i64, x.params));
        return match start {
            Some(e) => x.val(&e).map(Some),
            None => Err(format!("{name} の右辺で使えるのは、前の番号の項と初めの項だけです")),
        };
    }
    let Some((id, t)) = walks(name, x.params)? else { return Ok(None) };
    let Table::Walks(w) = &*t else { return Err("内部エラー: 標本経路の表".into()) };
    let at = x.scalar(index)?;
    let at = match constant(&at, x.params) {
        Some(v) => {
            let k = v.round();
            if (v - k).abs() > 1e-9 {
                return Err(format!("{name} の番号は整数にしてください（今は {}）", short(v)));
            }
            let first = w.starts[0].keys().next().copied().unwrap_or(w.from);
            if (k as i64) < first {
                return Err(format!("{name} の {} 番はありません（{first} 番から始まります）", short(k)));
            }
            w.ready(x.params, k as i64)?;
            num(k)
        }
        None => {
            w.ready(x.params, crate::expand::view_x().1.clamp(0.0, 1e4) as i64)?;
            at
        }
    };
    let sample = match WHICH.get() {
        Which::All => Expr::Var(SAMPLE.into()),
        Which::One(_) => {
            SINGLE.set(SINGLE.get() + 1);
            num(single_sample().unwrap_or(0) as f64)
        }
    };
    let node = |c: usize| rand_node(vec![num(WALK as f64), num(id as f64), num((w.offset[0] + c) as f64), num(0.0), num(0.0), at.clone(), sample.clone()]);
    Ok(Some(Val::S(if w.comps[0] == 1 { node(0) } else { Expr::Tuple((0..w.comps[0]).map(node).collect()) })))
}

/// 式の中の、番号の決まった道すじの項を、標本 `from` から `len` 個ぶん計算しておく（時間が来たら `false`）。
/// 命令の中では時計を見られないので、長い道すじはここで区切る
fn warm(exprs: &[Expr], from: usize, len: usize, job: &timing::Job) -> bool {
    let mut asked: Vec<(u64, i64)> = Vec::new();
    for e in exprs {
        walk(e, &mut |e| {
            if let Expr::Call(Func::RandAt, a) = e {
                if let (Expr::Num(kind), Expr::Num(id), Expr::Num(at)) = (&a[0], &a[1], &a[5]) {
                    if *kind == WALK as f64 && !asked.contains(&(*id as u64, *at as i64)) {
                        asked.push((*id as u64, *at as i64));
                    }
                }
            }
            false
        });
    }
    asked.iter().all(|(id, at)| match table(*id).as_deref() {
        Some(Table::Walks(w)) => {
            let (first, last) = (block_of(from).0, block_of(from + len - 1).0);
            w.reach(first, *at, Some(job)) && (first == last || w.reach(last, *at, Some(job)))
        }
        _ => true,
    })
}

// ---- 道すじの行の絵 ----

/// 重ねる道すじの本数の既定（⚙ の `copies`）
const PATHS: f64 = 20.0;
/// ▶ のコマの数の目安・道すじ 1 本の点の数の目安・小さなグラフの点の数の目安
const WALK_FRAMES: usize = 241;
const PATH_POINTS: usize = 4_000;
const GRAPH_POINTS: usize = 1_000;
/// 縦のヒストグラムの束の数の上限（どのコマも同じ数の三角形にする）・点の広がりの点の数の上限
const SIDE_BINS: usize = 48;
const CLOUD: usize = 2_000;

/// 時刻 1 つの分布
#[derive(Clone)]
struct Moment {
    n: i64,
    mean: Vec<f64>,
    sd: f64,
    /// 値が数 1 つのとき: 標本の 16 %・50 %・84 % の所（正規分布なら 平均 ∓ 標準偏差 と平均）
    marks: [f64; 3],
}

/// 標準偏差が、標本の真ん中の 68 % の幅の半分の何倍を超えたら「裾が重い」とするか（正規分布で 1、指数分布で 1.2、対数正規分布 σ = 1 で 1.8。
/// 平均の無いコーシー分布では、標本 1,000 個で 10 倍ほど、標本を増やすほど大きい）
const HEAVY_TAIL: f64 = 6.0;

impl Moment {
    fn heavy(&self) -> bool {
        self.sd > HEAVY_TAIL * 0.5 * (self.marks[2] - self.marks[0]) && self.marks[2] > self.marks[0]
    }
}

/// 進めている途中の道すじ
#[derive(Clone)]
struct Course {
    next: i64,
    before: Vec<Vec<f64>>,
    /// 覚えた時刻と、道すじごとの値（成分ごとに本数ずつ）
    times: Vec<i64>,
    paths: Vec<Vec<f64>>,
    moments: Vec<Moment>,
    /// コマごとの、束（下の端, 上の端, 密度）か、点
    frames: Vec<(i64, Vec<[f64; 3]>)>,
}

/// 標本の値の束（下の端, 上の端, 密度の割合。いちばん高い束が 1）
fn side_bins(values: &[f64], thin: f64) -> Vec<[f64; 3]> {
    let mut v: Vec<f64> = values.iter().copied().filter(|v| v.is_finite()).collect();
    if v.is_empty() {
        return Vec::new();
    }
    v.sort_by(f64::total_cmp);
    let n = v.len();
    let (runs, whole) = atoms(&v, false);
    let mut out: Vec<[f64; 3]> = if whole && runs.len() <= SIDE_BINS {
        // 飛び飛びの値（右か左へ 1 歩ずつの道すじなど）は、値ごとに 1 本
        let gap = runs.windows(2).map(|w| w[1].0 - w[0].0).fold(f64::INFINITY, f64::min);
        let half = if gap.is_finite() { 0.4 * gap } else { 0.5 * thin };
        runs.iter().map(|r| [r.0 - half, r.0 + half, (r.2 - r.1) as f64]).collect()
    } else {
        let (low, high) = (v[n / 4], v[3 * n / 4]);
        let iqr = high - low;
        // 極端に離れた値（真ん中の半分から、その幅の 6 倍より遠い）は束に入れない（入れると、束が 2〜3 本の大きな長方形になる）
        if iqr > 0.0 {
            v.retain(|x| (low - 6.0 * iqr..=high + 6.0 * iqr).contains(x));
        }
        let range = v[v.len() - 1] - v[0];
        let width = (2.0 * iqr / (n as f64).cbrt()).max(range / (SIDE_BINS - 1) as f64).max(1e-300);
        let first = (v[0] / width).floor();
        let mut bins: Vec<[f64; 3]> = Vec::new();
        for x in &v {
            let k = (x / width).floor() - first;
            let low = (first + k) * width;
            match bins.last_mut() {
                Some(b) if b[0] == low => b[2] += 1.0,
                _ => bins.push([low, low + width, 1.0]),
            }
        }
        bins
    };
    let top = out.iter().fold(0.0f64, |m, b| m.max(b[2]));
    out.iter_mut().for_each(|b| b[2] /= top);
    out.truncate(SIDE_BINS);
    out
}

/// 漸化式の行の道すじの絵（道すじの形でなければ `None`）。値が数 1 つなら、数列の点の行（今までの道）に重ねる
fn walk_row(row: &Row) -> Result<Option<Shaped>, String> {
    let defs = current_defs();
    let Some(own) = defs.views.iter().find(|c| c.line == row.source && matches!(held(c), Some(Held::Passed))) else { return Ok(None) };
    let Some((id, t)) = walks(own.name(), row.params)? else { return Ok(None) };
    let Table::Walks(w) = &*t else { return Err("内部エラー: 標本経路の表".into()) };
    let size = w.comps[0];
    if size > 3 {
        return Err(format!("点の漸化式の成分は 3 つまでです（{size} 個あります）"));
    }
    let first = w.starts[0].keys().next().copied().unwrap_or(w.from);
    let steps = row.settings.number("steps", 0.0).floor();
    let last = if steps >= 1.0 {
        first + steps.min(1e15) as i64
    } else if size == 1 && row.view[1].floor() > first as f64 {
        row.view[1].floor().min(1e15) as i64
    } else {
        first + if size == 1 { 50 } else { 100 }
    };
    let scene = walk_scene(row, id, w, first, last)?;
    Ok(Some(if size == 1 { Shaped::Over(scene) } else { Shaped::Scene(scene) }))
}

fn walk_scene(row: &Row, id: u64, w: &Walks, first: i64, last: i64) -> Result<Scene, String> {
    use timing::Resumed;
    let (size, name) = (w.comps[0], &w.names[0]);
    let range = |to: i64| format!("n = {first}〜{}", timing::count_text(to as f64));
    let mut s = Scene::new(format!("{name} の標本経路（{}）", range(last)));
    if !row.draw {
        return Ok(s);
    }
    let copies = row.settings.number("copies", PATHS).max(1.0).floor() as usize;
    let sample = single_sample().unwrap_or(0) as usize;
    let count = count(DRAWN);
    let spread = row.settings.on("spread", true);
    // 道すじ（何本目かから順に）と、分布の標本（0 から順に）をまとめて進める
    let samples: Vec<f64> = (sample..sample + copies).chain(0..count).map(|k| k as f64).collect();
    let total = (last - w.from + 1) as usize;
    let every = |most: usize| total.div_ceil(most).max(1) as i64;
    // コマの時刻（多ければ間引く。初めと終わりは入れる）
    let most = if size == 1 { WALK_FRAMES } else { WALK_FRAMES.min(4_000_000 / (3 * count.min(CLOUD)).max(1)).max(2) };
    let frames = (last - first + 1).min(most as i64);
    let frame_at = |k: i64| first + if frames > 1 { ((last - first) as f64 * k as f64 / (frames - 1) as f64).round() as i64 } else { 0 };
    let height = row.view[3] - row.view[2];
    let key = format!("walk{}", timing::digest(&[&id, &first, &last, &copies, &sample, &count, &spread, &height]));
    let mut c = match timing::resume::<Course>(&key) {
        Resumed::Done(c) | Resumed::Paused(c) => c,
        Resumed::Continue(c) => c.unwrap_or_else(|| Course { next: w.from, before: Vec::new(), times: Vec::new(), paths: Vec::new(), moments: Vec::new(), frames: Vec::new() }),
    };
    w.ready(row.params, last.min(c.next.saturating_add(100_000)))?;
    let job = timing::job();
    let n = samples.len();
    while c.next <= last {
        let j = c.next;
        w.ready(row.params, j)?;
        let now = w.step(j, &samples, &c.before);
        let column = |k: usize| &now[(w.offset[0] + k) * n..(w.offset[0] + k + 1) * n];
        if j >= first {
            let k = j - first;
            if k % every(PATH_POINTS) == 0 || j == last {
                c.times.push(j);
                c.paths.push((0..size).flat_map(|k| column(k)[..copies].to_vec()).collect());
            }
            let frame = frame_at(c.frames.len() as i64) == j;
            if k % every(GRAPH_POINTS) == 0 || j == last || frame {
                // 値の無い標本は数えない
                let good: Vec<usize> = (copies..n).filter(|&i| (0..size).all(|k| column(k)[i].is_finite())).collect();
                let m = good.len() as f64;
                let mean: Vec<f64> = (0..size).map(|k| good.iter().map(|&i| column(k)[i]).sum::<f64>() / m).collect();
                let var = (0..size).map(|k| good.iter().map(|&i| (column(k)[i] - mean[k]).powi(2)).sum::<f64>() / m).sum::<f64>();
                let marks = if size == 1 && !good.is_empty() {
                    let mut v: Vec<f64> = good.iter().map(|&i| column(0)[i]).collect();
                    let last = (v.len() - 1) as f64;
                    [0.16, 0.5, 0.84].map(|p| *v.select_nth_unstable_by((last * p).round() as usize, f64::total_cmp).1)
                } else {
                    [0.0; 3]
                };
                c.moments.push(Moment { n: j, mean, sd: var.sqrt(), marks });
            }
            if frame {
                let shape = if size > 1 {
                    (copies..n.min(copies + CLOUD)).map(|i| std::array::from_fn(|k| if k < size { column(k)[i] } else { 0.0 })).collect()
                } else if spread {
                    side_bins(&column(0)[copies..], 0.01 * height)
                } else {
                    Vec::new()
                };
                c.frames.push((j, shape));
            }
        }
        c.before.insert(0, now);
        c.before.truncate(w.depth);
        c.next += 1;
        if c.next <= last && c.next > first + 1 && job.out_of_time() {
            break;
        }
    }
    let done = c.next - 1;
    if done < last {
        timing::note_unfinished(&format!("n = {} まで", timing::count_text(done as f64)));
    }
    draw_course(row, &mut s, w, &c, copies, spread);
    s.note(format!("標本経路 {copies} 本（{}{}）", range(done), if sample > 0 { format!("。{} 本目から", sample + 1) } else { String::new() }));
    timing::save(&key, c, done >= last);
    Ok(s)
}

/// 進めた所までの絵
fn draw_course(row: &Row, s: &mut Scene, w: &Walks, c: &Course, copies: usize, spread: bool) {
    let size = w.comps[0];
    let place = |n: i64, v: &dyn Fn(usize) -> f64| -> P3 {
        let p: Vec<f64> = if size == 1 { vec![n as f64, v(0)] } else { (0..size).map(v).collect() };
        if p.iter().all(|v| v.is_finite()) { row.place(&p) } else { BREAK }
    };
    let path = |i: usize| -> Vec<P3> { c.times.iter().zip(&c.paths).map(|(n, p)| place(*n, &|k| p[k * copies + i])).collect() };
    if copies > 1 {
        let mut others: Vec<P3> = Vec::new();
        let mut pieces = Vec::new();
        for i in 1..copies {
            pieces.push(others.len() as u32);
            others.extend(path(i));
            others.push(BREAK);
        }
        let first = single_sample().unwrap_or(0) as usize;
        let tags = (1..copies).map(|i| format!("標本経路 {} 本目", first + i + 1)).collect();
        s.line(Layer { pieces, tags, ..Layer::new(Role::Aux, &others) }.named("ほかの標本経路"));
    }
    s.line(Layer::new(Role::Main, &path(0)).named("標本経路"));
    let Some(end) = c.moments.last() else { return };
    // 裾が重い（標準偏差が、少しの極端に離れた値だけで決まる）時刻が半分より多ければ、帯は標本の真ん中の 68 %（道すじの全部で同じ描き方）
    let heavy = size == 1 && 2 * c.moments.iter().filter(|m| m.heavy()).count() > c.moments.len();
    let mut tracks = Vec::new();
    if size == 1 {
        // `z` は −1・0・1: 平均 + z × 標準偏差。裾が重ければ、標本の 16 %・50 %・84 % の所
        let side = |z: i32| -> Vec<P3> {
            c.moments.iter().map(|m| place(m.n, &|_| if heavy { m.marks[(z + 1) as usize] } else { m.mean[0] + f64::from(z) * m.sd })).collect()
        };
        s.line(Layer::new(Role::Result, &side(0)).named(if heavy { "中央値" } else { "平均" }));
        let mut band = side(1);
        band.push(BREAK);
        band.extend(side(-1));
        s.line(Layer::new(Role::Aux, &band).tone(1).named(if heavy { "標本の 16 % と 84 %" } else { "平均 ± 標準偏差" }));
        if spread {
            // 縦のヒストグラム: 時刻 n の所から右へ（右に入らなければ左へ）。長さは画面の幅の 1/6 まで
            let long = (row.view[1] - row.view[0]) / 6.0;
            let shape = |(n, bins): &(i64, Vec<[f64; 3]>)| -> Vec<P3> {
                let x = *n as f64;
                let to = if x + long <= row.view[1] { long } else { -long };
                let mut out: Vec<P3> = bins
                    .iter()
                    .flat_map(|[a, b, h]| {
                        let q = [row.place(&[x, *a]), row.place(&[x + to * h, *a]), row.place(&[x + to * h, *b]), row.place(&[x, *b])];
                        [q[0], q[1], q[2], q[0], q[2], q[3]]
                    })
                    .collect();
                // 束の数が違うコマは、つぶれた三角形でそろえる
                out.resize(6 * SIDE_BINS, row.place(&[x, bins.first().map_or(0.0, |b| b[0])]));
                out
            };
            if let Some(last) = c.frames.last() {
                let at = s.fill(Layer::new(Role::Result, &shape(last)).named("この時刻の分布"));
                tracks.push(Track { target: Target::Fills(at), part: Part::All, data: c.frames.iter().flat_map(shape).flatten().collect() });
            }
        }
        // 今の時刻の線（分布を消しても、▶ で動くものが残る）
        let (lo, hi) = (row.view[2], row.view[3]);
        let line = |n: i64| [row.place(&[n as f64, lo]), row.place(&[n as f64, hi])];
        if let Some((n, _)) = c.frames.last() {
            let at = s.line(Layer::new(Role::Faint, &line(*n)));
            tracks.push(Track { target: Target::Lines(at), part: Part::All, data: c.frames.iter().flat_map(|f| line(f.0)).flatten().collect() });
        }
    } else if let Some((_, last)) = c.frames.last() {
        let show = |p: &[f64; 3]| if p.iter().all(|v| v.is_finite()) { row.place(&p[..size]) } else { BREAK };
        let at = s.point(Layer::new(Role::Aux, &last.iter().map(show).collect::<Vec<_>>()).named("この時刻の点"));
        tracks.push(Track { target: Target::Points(at), part: Part::All, data: c.frames.iter().flat_map(|f| f.1.iter().map(show)).flatten().collect() });
    }
    let of = |m: &Moment| {
        if heavy {
            return format!("中央値 {}、16〜84 % は {} 〜 {}", short(m.marks[1]), short(m.marks[0]), short(m.marks[2]));
        }
        let mean = m.mean.iter().map(|v| short(*v)).collect::<Vec<_>>().join(", ");
        if size == 1 { format!("平均 {mean}、標準偏差 {}", short(m.sd)) } else { format!("平均 ({mean})、平均からの遠さ {}（2 乗の平均の √）", short(m.sd)) }
    };
    let var = if heavy { String::new() } else { format!("、分散 {}", short(end.sd * end.sd)) };
    s.note(format!("n = {} では {}{var}（標本 {} 個から）", timing::count_text(end.n as f64), of(end), timing::count_text(count(DRAWN) as f64)));
    if heavy {
        s.note("裾が重く、平均と標準偏差は少しの極端に離れた値で決まってしまうので、線は中央値、帯は標本の 16 % から 84 % までの所です");
    }
    if c.frames.len() > 1 {
        let texts = c.frames.iter().map(|(n, _)| c.moments.iter().find(|m| m.n == *n).map_or(String::new(), |m| format!("n = {}：{}", timing::count_text(*n as f64), of(m)))).collect();
        s.frames = Some(Frames { name: "n".into(), times: c.frames.iter().map(|f| f.0 as f64).collect(), at: c.frames.len() - 1, tracks, texts });
    }
    let mut series = Vec::new();
    if heavy {
        for (k, name) in ["16 %", "中央値", "84 %"].into_iter().enumerate() {
            series.push(Series { name: name.into(), ys: c.moments.iter().map(|m| m.marks[k]).collect() });
        }
    } else if size == 1 {
        series.push(Series { name: "平均".into(), ys: c.moments.iter().map(|m| m.mean[0]).collect() });
    }
    if !heavy {
        series.push(Series { name: if size == 1 { "標準偏差" } else { "平均からの遠さ" }.into(), ys: c.moments.iter().map(|m| m.sd).collect() });
    }
    s.graphs.push(MiniSeries {
        title: if heavy { "中央値と 16 %・84 % の所の移り変わり" } else if size == 1 { "平均と標準偏差の移り変わり" } else { "広がりの移り変わり" }.into(),
        xs: c.moments.iter().map(|m| m.n as f64).collect(),
        series,
        log: [false, false],
        follow: if c.frames.len() > 1 { Follow::Frames } else { Follow::None },
    });
}

// ---------------------------------------------------------------------------
// 分布の絵
// ---------------------------------------------------------------------------

/// 見せ方（⚙ の `show`）
#[derive(Clone, Copy, PartialEq)]
enum Show {
    Density,
    Below,
    Above,
    Sorted,
}

/// 量 `e`（組なら 2〜3 成分）の分布の絵。`law` は、e が宣言した乱数そのもの（正確な密度・累積の線を重ねられる）か
fn distribution(row: &Row, what: &str, e: &Expr, notes: &[String], law: bool) -> Result<Scene, String> {
    let parts: Vec<Expr> = if let Expr::Tuple(items) = e { items.clone() } else { vec![e.clone()] };
    if parts.len() > 3 {
        return Err(format!("乱数の組の成分は 3 つまでです（{} 個あります）", parts.len()));
    }
    let wanted = count(DRAWN);
    let title = |n: usize, how: &str| format!("{what}（{how} {} 個）", timing::count_text(n as f64));
    if !row.draw {
        // 決めていない文字の誤りだけは、ここでも出す
        for p in &parts {
            compile(p, row.params)?;
        }
        return Ok(Scene::new(title(wanted, "標本")));
    }
    let even = if parts.len() == 1 && !row.settings.on("random", false) { evenly(&parts[0], wanted) } else { None };
    let (cols, done) = match &even {
        Some(e) => columns(std::slice::from_ref(e), row.params, wanted)?,
        None => columns(&parts, row.params, wanted)?,
    };
    let mut s = Scene::new(title(done, if even.is_some() { "等間隔の標本" } else { "標本" }));
    notes.iter().for_each(|n| s.note(n.clone()));
    let kept: Vec<usize> = (0..done).filter(|&k| cols.iter().all(|c| c[k].is_finite())).collect();
    if kept.len() < done {
        s.note(format!("値の無い標本 {} 個を除きました", timing::count_text((done - kept.len()) as f64)));
    }
    if kept.is_empty() {
        return Err("この量には、実数の値がある標本が 1 つもありません（ln や √ の中が負になる・0 で割るなど）".into());
    }
    let cols: Vec<Vec<f64>> = cols.iter().map(|c| kept.iter().map(|&k| c[k]).collect()).collect();
    let moving = even.is_none() && cols[0].len() >= 20 && !row.coarse;
    if parts.len() > 1 {
        cloud(row, &mut s, &cols, moving);
        return Ok(s);
    }
    let raw = &cols[0];
    let mut sorted = raw.clone();
    sorted.sort_by(f64::total_cmp);
    let mean = raw.iter().sum::<f64>() / raw.len() as f64;
    let var = raw.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / raw.len() as f64;
    if !law {
        s.note(format!("平均 {}、分散 {}（標本から）", short(mean), short(var)));
        if heavy(&raw.iter().map(|x| x - mean).collect::<Vec<_>>()) {
            s.note(HEAVY);
        }
    }
    let show = match row.settings.text("show").map(str::trim) {
        Some("below") => Show::Below,
        Some("above") => Show::Above,
        Some("sorted") => Show::Sorted,
        _ => Show::Density,
    };
    let (atoms, whole) = atoms(&sorted, even.is_some());
    let times = steps(raw.len(), 24, 20);
    // 続いた値の乱数 2 つの量なら、2 重積分の密度の線（文書 36 の RG9）
    let made = if law || !atoms.is_empty() || row.coarse { None } else { pairs::law(&parts[0], &sorted, row.params) };
    if let Some((m, v)) = made.as_ref().and_then(moments).and_then(|(m, v)| Some((constant(&m, row.params)?, constant(&v, row.params)?))) {
        s.note(format!("密度の線は、標本でなく 2 重積分から（平均 {}、分散 {}）", short(m), short(v)));
    }
    let node = if law { Some(&parts[0]) } else { made.as_ref() };
    let asked = super::spread::asked(row.settings).filter(|a| *a != super::spread::Show::Bars);
    let item = |name: String| super::spread::Item { name, values: raw.clone(), drawn: true, node: node.cloned() };
    match show {
        _ if asked.is_some() => {
            let show = asked.unwrap_or(super::spread::Show::Smooth);
            let name = if show.lane() { super::spread::row_name(row.source) } else { String::new() };
            super::spread::draw(row, &mut s, show, &[item(name)], moving.then_some(&times))?;
        }
        Show::Density => density_scene(row, &mut s, raw, &sorted, &atoms, whole, node, moving.then_some(&times)),
        _ => rank_scene(row, &mut s, raw, &sorted, &atoms, show, node, moving.then_some(&times)),
    }
    if asked.is_none() && matches!(show, Show::Density | Show::Below) {
        // ⚙「比べる分布」の線
        super::spread::versus(row, &mut s, &[item(String::new())], show == Show::Below)?;
    }
    if moving {
        // 小さなグラフ: 標本の平均の移り変わり
        let xs = steps(raw.len(), 160, 1);
        let one = [Estimate { what: Statistic::Mean, columns: Rc::new(cols.clone()), exact: None, endless: Endless::No }];
        let mut series = vec![Series { name: "標本の平均".into(), ys: running(&xs, &one).into_iter().map(|p| p[0]).collect() }];
        if let Some((m, _)) = node.and_then(|n| moments(n)).and_then(|(m, v)| Some((constant(&m, row.params)?, v))) {
            series.push(Series { name: "平均".into(), ys: vec![m; xs.len()] });
        }
        let follow = if s.frames.is_some() { Follow::Frames } else { Follow::None };
        s.graphs.push(MiniSeries { title: "標本の平均の移り変わり".into(), xs: xs.iter().map(|&n| n as f64).collect(), series, log: [false, false], follow });
    }
    Ok(s)
}

/// もとが一様な乱数 1〜2 個だけの量なら、等間隔の標本で計算する式（ぶれない絵）。
/// 2 個のときは、正方形をむらなく埋める並び（1/ρ, 1/ρ² ずつずらす。ρ³ = ρ + 1）を使う。格子に並べると足し算の値が同じ所に重なって、
/// 跳びのある分布に見え、(k/n, 黄金比ずつ) の並びも、足すと点が固まって累積が 1 % ずれた（2026-12-22）
fn evenly(e: &Expr, n: usize) -> Option<Expr> {
    let mut nodes: Vec<Expr> = Vec::new();
    let mut other = false;
    walk(e, &mut |e| {
        if let Expr::Call(Func::RandAt, args) = e {
            if is_draw(e) && args[0] == num(1.0) {
                if !nodes.contains(e) {
                    nodes.push(e.clone());
                }
            } else {
                other = true;
            }
            return true;
        }
        other |= matches!(e, Expr::Var(v) if v == SAMPLE);
        false
    });
    if other || nodes.is_empty() || nodes.len() > 2 {
        return None;
    }
    let k = add(Expr::Var(SAMPLE.into()), num(0.5));
    let shifted = |a: f64| call(Func::Mod, vec![add(mul(Expr::Var(SAMPLE.into()), num(a)), num(0.5)), num(1.0)]);
    let units = if nodes.len() == 1 { vec![div(k, num(n as f64))] } else { vec![shifted(0.754_877_666_246_692_7), shifted(0.569_840_290_998_053_2)] };
    Some(e.rewrite(&|e: &Expr| {
        let at = nodes.iter().position(|n| n == e)?;
        let Expr::Call(_, args) = e else { return None };
        let (Expr::Num(a), Expr::Num(b)) = (&args[1], &args[2]) else { return None };
        Some(add(num(*a), mul(num(b - a), units[at].clone())))
    }))
}

/// 重さのある点: 値と、並べた標本の中の始まりと終わりの番号
type Atom = (f64, usize, usize);

/// 同じ値が何度も出る所と、全部がそうした値か（整数の値だけの量など）
fn atoms(sorted: &[f64], even: bool) -> (Vec<Atom>, bool) {
    let n = sorted.len();
    let mut runs = runs(sorted);
    // 乱数の標本では、続いた量がちょうど同じ値になることはまず無い。等間隔の標本では、左右対称の式が 2, 4, … 回ずつ同じ値になる
    let least = if even { 12.max(n / 100) } else { 2 };
    let repeated: usize = runs.iter().map(|r| r.2 - r.1).filter(|c| *c >= least).sum();
    if repeated as f64 >= 0.9 * n as f64 {
        return (runs, true);
    }
    let least = least.max(3).max(n / 500);
    runs.retain(|r| r.2 - r.1 >= least);
    (runs, false)
}

/// 並べた標本の、同じ値の続き
fn runs(sorted: &[f64]) -> Vec<Atom> {
    let mut runs: Vec<Atom> = Vec::new();
    for (k, &v) in sorted.iter().enumerate() {
        match runs.last_mut() {
            // 計算の順番で最後の桁だけが違う値は、同じ値とみる（0.1 + 0.2 と 0.3）
            Some(r) if v - r.0 <= 1e-13 * v.abs().max(r.0.abs()) => r.2 = k + 1,
            _ => runs.push((v, k, k + 1)),
        }
    }
    runs
}

/// 束の幅（フリードマン・ダイアコニスの決まり。⚙ の `width` があればそれ）
pub(super) fn bin_width(row: &Row, sorted: &[f64]) -> f64 {
    let n = sorted.len();
    let own = row.settings.number("width", 0.0);
    if own > 0.0 {
        return own;
    }
    let range = sorted[n - 1] - sorted[0];
    let iqr = sorted[(3 * n / 4).min(n - 1)] - sorted[n / 4];
    let cube = (n as f64).cbrt();
    let w = if iqr > 0.0 { 2.0 * iqr / cube } else { range / cube };
    if w > 0.0 && w.is_finite() { w } else { 1.0 }
}

/// 密度の絵: ヒストグラム（続いた値）と棒（重さのある点）、分かる分布なら密度の線
#[allow(clippy::too_many_arguments)]
fn density_scene(row: &Row, s: &mut Scene, raw: &[f64], sorted: &[f64], atoms: &[Atom], whole: bool, node: Option<&Expr>, times: Option<&Vec<usize>>) {
    let n = sorted.len();
    let atom_of = |v: f64| {
        let k = atoms.partition_point(|a| a.0 <= v + 1e-13 * v.abs());
        (k > 0 && (v - atoms[k - 1].0).abs() <= 1e-12 * v.abs()).then(|| k - 1)
    };
    let smooth: Vec<f64> = if whole { Vec::new() } else { sorted.iter().copied().filter(|v| atom_of(*v).is_none()).collect() };
    let width = if smooth.is_empty() { 1.0 } else { bin_width(row, &smooth) };
    // 束は幅の整数倍で切る（標本を増やしても位置が動かない）。標本のある束だけを持つ（裾の長い分布でも、標本の数を超えない）
    let mut bins: Vec<f64> = smooth.iter().map(|v| (v / width).floor()).collect();
    bins.dedup();
    let place = |x: f64, y: f64| row.place(&[x, y]);
    let bars = |counts: &[f64], m: f64| -> (Vec<P3>, Vec<P3>) {
        let (mut fill, mut edge) = (Vec::with_capacity(6 * bins.len()), Vec::with_capacity(5 * bins.len()));
        for (b, c) in bins.iter().zip(counts) {
            let (x0, x1, h) = (b * width, (b + 1.0) * width, c / (m * width));
            let q = [place(x0, 0.0), place(x1, 0.0), place(x1, h), place(x0, h)];
            fill.extend([q[0], q[1], q[2], q[0], q[2], q[3]]);
            edge.extend([q[0], q[3], q[2], q[1], BREAK]);
        }
        (fill, edge)
    };
    let sticks = |counts: &[f64], m: f64| -> (Vec<P3>, Vec<P3>) {
        let tops: Vec<P3> = atoms.iter().zip(counts).map(|(a, c)| place(a.0, c / m)).collect();
        (atoms.iter().zip(&tops).flat_map(|(a, t)| [place(a.0, 0.0), *t, BREAK]).collect(), tops)
    };
    // 初めの m 個ごとの数（m は小さい順）
    let tally = |times: &[usize]| -> Vec<(Vec<f64>, Vec<f64>)> {
        let (mut b, mut a, mut k) = (vec![0.0; bins.len()], vec![0.0; atoms.len()], 0);
        times
            .iter()
            .map(|&m| {
                while k < m {
                    match atom_of(raw[k]) {
                        Some(j) => a[j] += 1.0,
                        None => b[bins.partition_point(|x| *x < (raw[k] / width).floor())] += 1.0,
                    }
                    k += 1;
                }
                (b.clone(), a.clone())
            })
            .collect()
    };
    let last = tally(&[n]).remove(0);
    let (mut fill_at, mut edge_at, mut stick_at, mut top_at) = (None, None, None, None);
    if !bins.is_empty() {
        let (fill, edge) = bars(&last.0, n as f64);
        fill_at = Some(s.fill(Layer::new(Role::Main, &fill)));
        edge_at = Some(s.line(Layer::new(Role::Main, &edge).named("ヒストグラム")));
        s.note(format!("束の幅 {}（高さは密度: 面積が割合）", short(width)));
    }
    if !atoms.is_empty() {
        let (lines, tops) = sticks(&last.1, n as f64);
        stick_at = Some(s.line(Layer::new(Role::Main, &lines).named("重さのある点")));
        top_at = Some(s.point(Layer::new(Role::Main, &tops)));
        s.note(if whole { "棒の高さは、その値になる割合".to_string() } else { format!("同じ値が何度も出る所 {} 個は棒（高さはその値になる割合）", atoms.len()) });
    }
    if let Some((curve, dots)) = node.and_then(|e| exact_density(row, e, sorted)) {
        if dots {
            s.point(Layer { points: curve.into_iter().flatten().collect(), ..Layer::new(Role::Aux, &[]) }.named("正確な確率"));
        } else {
            s.line(Layer::new(Role::Result, &curve).named("密度"));
        }
    }
    if let Some(times) = times {
        // 裾の長い分布で束がとても多いときは、コマの数を減らす（全部で 600 万個の数まで）
        let per = 33 * bins.len() + 12 * atoms.len();
        let times = thin(times, (6_000_000 / per.max(1)).max(2));
        let all = tally(&times);
        let mut tracks: Vec<Track> = Vec::new();
        let mut push = |target: Target, points: &dyn Fn(usize) -> Vec<P3>| {
            tracks.push(Track { target, part: Part::All, data: (0..times.len()).flat_map(points).flatten().collect() });
        };
        if let (Some(f), Some(e)) = (fill_at, edge_at) {
            push(Target::Fills(f), &|k| bars(&all[k].0, times[k] as f64).0);
            push(Target::Lines(e), &|k| bars(&all[k].0, times[k] as f64).1);
        }
        if let (Some(l), Some(p)) = (stick_at, top_at) {
            push(Target::Lines(l), &|k| sticks(&all[k].1, times[k] as f64).0);
            push(Target::Points(p), &|k| sticks(&all[k].1, times[k] as f64).1);
        }
        s.frames = Some(growing(&times, tracks));
    }
}

/// データの棒（ヒストグラムか、重さのある点。文書 30 の DF1）。`tone` は色の番号
pub(super) fn bars(row: &Row, s: &mut Scene, raw: &[f64], tone: u8) {
    let mut sorted = raw.to_vec();
    sorted.sort_by(f64::total_cmp);
    let (atoms, whole) = atoms(&sorted, false);
    let from = (s.fills.len(), s.lines.len(), s.points.len());
    density_scene(row, s, raw, &sorted, &atoms, whole, None, None);
    s.fills[from.0..].iter_mut().chain(&mut s.lines[from.1..]).chain(&mut s.points[from.2..]).for_each(|l| l.tone = tone);
}

/// [`bars`] で、重さのある点とみる値を、ほかの並び `like`（小さい順）に合わせたもの（すべての点と、選んだ一部を比べるとき。文書 30 の DF2）。
/// `times` は ▶ で増やす標本の数
pub(super) fn bars_like(row: &Row, s: &mut Scene, raw: &[f64], like: &[f64], tone: u8, times: Option<&[usize]>) {
    let mut sorted = raw.to_vec();
    sorted.sort_by(f64::total_cmp);
    let (known, whole) = atoms(like, false);
    let mut own = runs(&sorted);
    own.retain(|a| whole || known.iter().any(|k| (k.0 - a.0).abs() <= 1e-12 * a.0.abs()));
    let from = (s.fills.len(), s.lines.len(), s.points.len());
    density_scene(row, s, raw, &sorted, &own, whole, None, times.map(<[usize]>::to_vec).as_ref());
    s.fills[from.0..].iter_mut().chain(&mut s.lines[from.1..]).chain(&mut s.points[from.2..]).for_each(|l| l.tone = tone);
}

/// 並びから、両端を残して `most` 個ほどを選ぶ
fn thin(times: &[usize], most: usize) -> Vec<usize> {
    if times.len() <= most {
        return times.to_vec();
    }
    (0..most).map(|k| times[k * (times.len() - 1) / (most - 1)]).collect()
}

/// 標本の数 N を増やす ▶（初めの絵は最後のコマ）
pub(super) fn growing(times: &[usize], tracks: Vec<Track>) -> Frames {
    Frames {
        name: "N".into(),
        times: times.iter().map(|&n| n as f64).collect(),
        at: times.len() - 1,
        tracks,
        texts: times.iter().map(|&n| format!("標本 {} 個", timing::count_text(n as f64))).collect(),
    }
}

/// 宣言した乱数の正確な密度の線（整数の値なら確率の点。真を返す）
pub(super) fn exact_density(row: &Row, node: &Expr, sorted: &[f64]) -> Option<(Vec<P3>, bool)> {
    let Expr::Call(Func::RandAt, args) = node else { return None };
    let (Expr::Num(kind), Expr::Num(a), Expr::Num(b)) = (&args[0], &args[1], &args[2]) else { return None };
    let (lo, hi) = (sorted[0], sorted[sorted.len() - 1]);
    let pad = 0.1 * (hi - lo);
    let named = dist(*kind as usize, *a, *b);
    if let Some(d) = named.filter(Dist::discrete) {
        let step = ((hi - lo) / 2000.0).ceil().max(1.0);
        let count = ((hi - lo + 2.0 * pad.ceil()) / step) as usize;
        return Some(((0..=count).map(|k| lo - pad.ceil() + step * k as f64).filter(|v| d.pdf(*v) > 0.0).map(|v| row.place(&[v, d.pdf(v)])).collect(), true));
    }
    if hi <= lo {
        return None;
    }
    let held = table(*a as u64);
    let share = |x: f64| match (&named, held.as_deref()) {
        (Some(d), _) => d.pdf(x),
        // 自分の密度: 累積の差（関数 f を読み直さない）
        (None, Some(Table::Density(t, _))) => {
            let h = 1e-3 * (hi - lo) / 2.0;
            (t.cdf(x + h) - t.cdf(x - h)) / (2.0 * h)
        }
        (None, Some(Table::Curve(c))) => c.pdf(x),
        _ => f64::NAN,
    };
    const POINTS: usize = 600;
    // 裾の長い分布でも山が見えるように、標本の順位でも点を取る
    let mut xs: Vec<f64> = (0..=POINTS).map(|k| lo - pad + (hi - lo + 2.0 * pad) * k as f64 / POINTS as f64).collect();
    xs.extend((0..POINTS).map(|k| sorted[k * (sorted.len() - 1) / POINTS]));
    // 端の跳び（一様分布など）は、すぐ両側に点を取る
    let ends: Vec<f64> = match named {
        Some(Dist::Uniform { a, b }) => vec![a, b],
        Some(Dist::Exp { .. } | Dist::Gamma { .. } | Dist::FRatio { .. } | Dist::LogNormal { .. } | Dist::Weibull { .. }) => vec![0.0],
        Some(Dist::Beta { .. }) => vec![0.0, 1.0],
        _ => Vec::new(),
    };
    xs.extend(ends.iter().flat_map(|e| [e - 1e-9 * e.abs().max(1.0), *e, e + 1e-9 * e.abs().max(1.0)]));
    xs.sort_by(f64::total_cmp);
    Some((xs.into_iter().map(|x| (x, share(x))).map(|(x, y)| if y.is_finite() { row.place(&[x, y]) } else { BREAK }).collect(), false))
}

/// 累積・上側・大きい順の絵: どれも、並べ替えた標本 1 本から作る。
/// k 番目に小さい標本の値を v_k とすると、累積は (v_k, (k + ½)/n)、上側は (v_k, 1 − (k + ½)/n)、大きい順は (1 − (k + ½)/n, v_k)
#[allow(clippy::too_many_arguments)]
fn rank_scene(row: &Row, s: &mut Scene, raw: &[f64], sorted: &[f64], atoms: &[Atom], show: Show, node: Option<&Expr>, times: Option<&Vec<usize>>) {
    let n = sorted.len();
    // 割合 f（その値以下）と値 v の点
    let put = |v: f64, f: f64| match show {
        Show::Above => row.place(&[v, 1.0 - f]),
        Show::Sorted => row.place(&[1.0 - f, v]),
        _ => row.place(&[v, f]),
    };
    let (left, right) = (row.view[0].min(sorted[0]), row.view[1].max(sorted[n - 1]));
    if atoms.is_empty() {
        // 決まった数の点（コマごとに点の数が同じになる）
        let q = if times.is_some() { n.min(513) } else { n.min(8193) };
        let curve = |v: &[f64]| -> Vec<P3> {
            let m = v.len();
            let mut out = Vec::with_capacity(q + 2);
            if show != Show::Sorted {
                out.push(put(left, 0.0));
            }
            for j in 0..q {
                let at = if q > 1 { j as f64 * (m - 1) as f64 / (q - 1) as f64 } else { 0.0 };
                let (k, t) = (at.floor() as usize, at.fract());
                let value = if t > 0.0 { v[k] + t * (v[k + 1] - v[k]) } else { v[k] };
                out.push(put(value, (at + 0.5) / m as f64));
            }
            if show != Show::Sorted {
                out.push(put(right, 1.0));
            }
            out
        };
        let line = s.line(Layer::new(Role::Main, &curve(sorted)).named("標本"));
        if let Some(times) = times {
            let mut data = Vec::new();
            for &m in times {
                let mut first = raw[..m].to_vec();
                first.sort_by(f64::total_cmp);
                data.extend(curve(&first).into_iter().flatten());
            }
            s.frames = Some(growing(times, vec![Track { target: Target::Lines(line), part: Part::All, data }]));
        }
    } else {
        // 重さのある点では、累積が跳ぶ: 含む端に ●、含まない端に ○
        let share = |k: usize| k as f64 / n as f64;
        let (mut line, mut closed, mut open) = (Vec::new(), Vec::new(), Vec::new());
        if show != Show::Sorted {
            line.push(put(left, 0.0));
        }
        let mut k = 0;
        for a in atoms.iter().copied().chain([(f64::NAN, n, n)]) {
            // 間の続いた所（多ければ間引く）
            let step = ((a.1 - k) / 4000).max(1);
            line.extend((k..a.1).step_by(step).map(|j| put(sorted[j], (j as f64 + 0.5) / n as f64)));
            if a.0.is_nan() {
                break;
            }
            line.push(put(a.0, share(a.1)));
            if show != Show::Sorted {
                line.push(BREAK);
                open.push(put(a.0, share(a.1)));
                closed.push(put(a.0, share(a.2)));
            }
            line.push(put(a.0, share(a.2)));
            k = a.2;
        }
        if show != Show::Sorted {
            line.push(put(right, 1.0));
        }
        s.line(Layer::new(Role::Main, &line).named("標本"));
        if !open.is_empty() {
            s.point(Layer::new(Role::Open, &open));
            s.point(Layer::new(Role::Closed, &closed));
        }
    }
    // 分かる分布なら、正確な累積の線（整数の値の分布は、段が標本の線と重なるので描かない）
    if let Some(e) = node.filter(|_| atoms.is_empty()) {
        let exact = cdf(e, Expr::Var("#value".into()), false).and_then(|c| Program::compile_with(&c, &["#value"], row.params).ok());
        if let Some(p) = exact {
            let mut xs: Vec<f64> = (0..=400).map(|k| sorted[0] + (sorted[n - 1] - sorted[0]) * k as f64 / 400.0).collect();
            xs.extend((0..400).map(|k| sorted[k * (n - 1) / 400]));
            xs.sort_by(f64::total_cmp);
            let mut ys = vec![0.0; xs.len()];
            p.eval_batch_real(&[&xs], &mut ys);
            let curve: Vec<P3> = xs.iter().zip(&ys).filter(|(_, y)| y.is_finite()).map(|(x, y)| put(*x, *y)).collect();
            s.line(Layer::new(Role::Result, &curve).named("正確な分布"));
        }
    }
    s.note(match show {
        Show::Above => "高さは、その値より大きい割合 P(Y > y)",
        Show::Sorted => "横は大きいほうからの割合、縦は値（大きい順）",
        _ => "高さは、その値以下の割合 P(Y ≤ y)",
    });
}

/// 組の絵: 散布図（3 つなら点の雲）。2D では、下と左の縁にヒストグラム
fn cloud(row: &Row, s: &mut Scene, cols: &[Vec<f64>], moving: bool) {
    let n = cols[0].len();
    let points: Vec<P3> = (0..n)
        .map(|k| {
            let p: Vec<f64> = cols.iter().map(|c| c[k]).collect();
            row.place(&p)
        })
        .collect();
    let at = s.point(Layer::new(Role::Main, &points).named("標本"));
    let times = steps(n, 24, 1);
    let mut tracks = vec![Track { target: Target::Points(at), part: Part::Shown, data: times.iter().flat_map(|&m| [0.0, m as f64]).collect() }];
    if cols.len() == 2 {
        let mean = |c: &[f64]| c.iter().sum::<f64>() / n as f64;
        let (a, b) = (mean(&cols[0]), mean(&cols[1]));
        let cov = cols[0].iter().zip(&cols[1]).map(|(x, y)| (x - a) * (y - b)).sum::<f64>();
        let scale = (cols[0].iter().map(|x| (x - a) * (x - a)).sum::<f64>() * cols[1].iter().map(|y| (y - b) * (y - b)).sum::<f64>()).sqrt();
        s.note(format!("平均 ({}, {}){}", short(a), short(b), if scale > 0.0 { format!("、相関 {}", short((cov / scale * 1e4).round() / 1e4)) } else { String::new() }));
        if row.flat && row.settings.on("margins", true) {
            for (axis, col) in cols.iter().enumerate() {
                tracks.extend(margin(row, s, col, axis, &times));
            }
        }
    }
    if moving {
        s.frames = Some(growing(&times, tracks));
        let xs = steps(n, 160, 1);
        let series = cols
            .iter()
            .enumerate()
            .map(|(k, c)| {
                let one = [Estimate { what: Statistic::Mean, columns: Rc::new(vec![c.clone()]), exact: None, endless: Endless::No }];
                Series { name: format!("成分 {} の平均", k + 1), ys: running(&xs, &one).into_iter().map(|p| p[0]).collect() }
            })
            .collect();
        s.graphs.push(MiniSeries { title: "標本の平均の移り変わり".into(), xs: xs.iter().map(|&n| n as f64).collect(), series, log: [false, false], follow: Follow::Frames });
    }
}

/// 縁のヒストグラム（`axis` 0 は下の縁、1 は左の縁。いちばん高い束が画面の 1/8）と、N を増やすコマ
fn margin(row: &Row, s: &mut Scene, col: &[f64], axis: usize, times: &[usize]) -> Option<Track> {
    let mut sorted = col.to_vec();
    sorted.sort_by(f64::total_cmp);
    let width = bin_width(row, &sorted);
    let mut bins: Vec<f64> = sorted.iter().map(|v| (v / width).floor()).collect();
    bins.dedup();
    // 縁の絵は目安なので、束がとても多い裾の長い分布では省く
    if bins.len() > 2000 {
        return None;
    }
    let mut counts = vec![0.0; bins.len()];
    let mut k = 0;
    let mut frames: Vec<Vec<f64>> = Vec::new();
    for &m in times {
        while k < m {
            counts[bins.partition_point(|b| *b < (col[k] / width).floor())] += 1.0;
            k += 1;
        }
        frames.push(counts.iter().map(|c| c / m as f64).collect());
    }
    let top = frames.last()?.iter().copied().fold(0.0, f64::max);
    let (from, size) = if axis == 0 { (row.view[2], row.view[3] - row.view[2]) } else { (row.view[0], row.view[1] - row.view[0]) };
    let shape = |heights: &[f64]| -> Vec<P3> {
        let mut out = Vec::with_capacity(6 * bins.len());
        for (b, h) in bins.iter().zip(heights) {
            let put = |along: f64, h: f64| if axis == 0 { row.place(&[along, h]) } else { row.place(&[h, along]) };
            let (a, c, h) = (b * width, (b + 1.0) * width, from + size / 8.0 * (h / top).min(1.0));
            let q = [put(a, from), put(c, from), put(c, h), put(a, h)];
            out.extend([q[0], q[1], q[2], q[0], q[2], q[3]]);
        }
        out
    };
    let at = s.fill(Layer::new(Role::Aux, &shape(frames.last()?)).named(if axis == 0 { "横の成分" } else { "縦の成分" }));
    Some(Track { target: Target::Fills(at), part: Part::All, data: frames.iter().flat_map(|h| shape(h)).flatten().collect() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn declarations_are_told_from_relations() {
        let d = declared("X∼N(0,1)").unwrap();
        assert_eq!((d.names, d.spec), (vec!["X".to_string()], Spec::Named(0, vec!["0".into(), "1".into()])));
        let d = declared("X_(k)∼ {Exp} (2)").unwrap();
        assert_eq!((d.names, d.index, d.spec), (vec!["X".to_string()], vec!["k".to_string()], Spec::Named(2, vec!["2".into()])));
        assert_eq!(declared("X,Y∼U(0,1)").unwrap().names, ["X", "Y"]);
        assert_eq!(declared("X_1∼N(0,1)").unwrap().names, ["X1"]);
        assert_eq!(declared("{varepsilon}_(n)∼N(0,1)").unwrap().names, ["varepsilon"]);
        assert_eq!(declared("theta ∼U(0,2 pi )").unwrap().names, ["theta"]);
        assert_eq!(declared("X_(i,j)∼N(0,1)").unwrap().index, ["i", "j"]);
        assert_eq!(declared("X∼(1,2,3)").unwrap().spec, Spec::Finite(vec!["1".into(), "2".into(), "3".into()]));
        assert_eq!(declared("X∼f").unwrap().spec, Spec::Density("f".into()));
        assert_eq!(declared("X∼f_1").unwrap().spec, Spec::Density("f1".into()));
        assert_eq!(declared("X∼ {cal_N} (0,1)").unwrap().spec, Spec::Named(0, vec!["0".into(), "1".into()]));
        // 文書 36 の RG1
        assert_eq!(declared("T∼t_5").unwrap().spec, Spec::Named(laws::find("t").unwrap().0, vec!["5".into()]));
        assert_eq!(declared("X∼U⦃1,2⦄").unwrap().spec, Spec::Finite(vec!["1".into(), "2".into()]));
        // 関係・漸近・引数の数の違うもの・後ろに続きのあるものは、分布でない
        for line in ["x∼y", "x∼y⇔x-y=0", "x∼N", "f(x)∼x^2", "x∼N(y)", "X∼N(0,1)+1", "x+1∼U(0,1)", "N(0,1)", "A∼B", "a∼b", "X∼x", "X∼N(0,1)=1"] {
            assert!(declared(line).is_none(), "{line}");
        }
    }

    #[test]
    fn numbers_are_written_short() {
        assert_eq!(["0", "3.14159", "−0.5", "1000", "0.000123", "12"].map(String::from), [0.0, std::f64::consts::PI, -0.5, 1000.0, 0.000123, 12.0].map(short));
        assert_eq!((short(5.9049e-6), short(-1.5e12)), ("5.9049×10⁻⁶".into(), "−1.5×10¹²".into()));
        assert_eq!((width_text(0.01234), width_text(0.5), width_text(12.3)), ("0.012".into(), "0.50".into(), "12".into()));
    }

    #[test]
    fn steps_end_at_the_whole_sample() {
        assert_eq!((steps(1000, 24, 20)[0], *steps(1000, 24, 20).last().unwrap()), (20, 1000));
        assert_eq!((steps(5, 24, 20), steps(1, 10, 1)), (vec![5], vec![1]));
        assert!(steps(1000, 160, 1).windows(2).all(|w| w[0] < w[1]));
    }
}
