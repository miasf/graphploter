//! 分布の見せ方（文書 30 の DF1）: 滑らかな密度・経験分布の階段・箱ひげ・バイオリン・点の雨・分位を比べる図（Q–Q）と、
//! 式の中の値 $\operatorname{quantile}(X,p)$・$\operatorname{median}(X)$・$\operatorname{ecdf}(X,x)$・$\operatorname{std}(X)$・$\operatorname{iqr}(X)$。
//!
//! # 相手は 1 つの口 [`source`] にまとめる（標本の列を返す）
//!
//! 乱数の行・乱数から作った量（標本）、数の並び `L=[1,2,4]`・有限集合 `S=⦃1,2,5⦄`・数列の項の集合 `⦃a_(n)∣1<=n<=20⦄`・
//! 番号で決まる数列の行 `a_(n)=…`（データ）。集合は、同じ値を 1 つに数える（そうしたときは知らせる）
//!
//! # 分位の決まり
//!
//! - 分布の分かる乱数（宣言したもの・その 1 次式・独立な正規分布の和）は、標本でなく累積の逆（[`Law`]）。ちょうど分かれ目
//!   （サイコロの 1/2）は、両側の値の真ん中
//! - データと標本は、並べた値の間を直線でつなぐ（[`fieldnum::spread::quantile`]）
//! - 式の中では、番号で引く関数 `Func::RandAt` の種類 [`LEVEL`]（p が座標でもよい）
//!
//! # 行
//!
//! - ⚙ の `show` が [`Show`] のどれかのときだけ描く。乱数の行は `random.rs` の `distribution` が [`draw`] を呼び（⚙ の欄は random のまま）、
//!   データの行と、データの組 $(L, M)$ は [`row`]
//! - 箱・バイオリン・点の雨は、横軸の下の段に描く（縦の位置は値ではない）。段の始まり `lane` は画面が送る
//!   （`web/src/lib/views/spreadLanes.ts`。ほかの行の段の高さ `tall` の合計）
//! - ⚙ の鍵: `show`・`band`（滑らかにする幅。0 は自動）・`whisker`（`ends` なら最小〜最大）・`fence`（箱の幅の何倍まで）・`tall`（段の高さ）・
//!   `versus`（比べる理論の分布 `normal`・`uniform`・`exp`）・`terms`（数列の行の項の数）
//!
//! 計算の芯は `core/fieldnum/src/spread.rs`、テストは `core/tests/view_spread.rs`

use std::rc::Rc;

use fieldnum::dist::Dist;
use fieldnum::spread::{self as core, Smooth, Whisker};
use num_complex::Complex64 as C;

use super::random::{self, bin, constant, num, short, FROM_TABLE};
use super::{Arg, Row, Settings, Shaped};
use crate::expand::{current_defs, Def, Expander, Val};
use crate::functions::Func;
use crate::parser::{BinOp, Expr, Formula, SetE};
use crate::scene::{Act, Action, Label, Layer, Part, Role, Scene, Target, Track, BREAK, P3};
use crate::special as sp;
use crate::timing::count_text;

// ---------------------------------------------------------------------------
// 番号で引く関数（Func::RandAt の種類。0〜12 は random.rs・steps.rs）
// ---------------------------------------------------------------------------

/// 分位: [`LEVEL`], 分布の番号（[`FROM_TABLE`] なら表）, 母数 a（表の番号）, 母数 b, 割合 p
pub(super) const LEVEL: usize = 13;
/// 続いた値の分布の分位の傾き 1/f(q(p))（引数は [`LEVEL`] と同じ）
pub(super) const SLOPE: usize = 14;

/// 命令 `Func::RandAt`（種類 [`LEVEL`]・[`SLOPE`]）の値。`v` は種類の次から
pub(super) fn level_at(v: &[f64], slope: bool) -> f64 {
    let p = v[3];
    let law = Law { kind: v[0] as usize, a: v[1], b: v[2] };
    if slope {
        return random::dist(law.kind, law.a, law.b).map_or(f64::NAN, |d| 1.0 / d.pdf(law.quantile(p)));
    }
    law.quantile(p)
}

/// 分位の式の、変数 `p` での微分に使う節（続いた値の名前のある分布だけ。表から引く分位は段か折れ線なので `None`）
pub(crate) fn slope_of(args: &[Expr]) -> Option<Expr> {
    let (Expr::Num(kind), Expr::Num(law)) = (args.first()?, args.get(1)?) else { return None };
    let named = *kind as usize == LEVEL && random::dist(*law as usize, 1.0, 1.0).is_some_and(|d| !d.discrete());
    let mut args = args.to_vec();
    args[0] = num(SLOPE as f64);
    named.then(|| random::call(Func::RandAt, args))
}

/// 表から引く段・折れ線の節（分位・経験分布）か。微分すると黙って 0 になるので、`diff.rs` が誤りにする
pub(crate) fn is_stair(args: &[Expr]) -> bool {
    matches!(args.first(), Some(Expr::Num(k)) if [LEVEL, SLOPE, random::SHARE, super::bands::POINT, random::laws::SHARE_OF, super::sde::PATH].contains(&(*k as usize)))
}

/// 分布 1 つ: 名前のある分布の種類（[`random::laws`]）と母数か、表（自分の密度・有限個の値・並べた標本）
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Law {
    kind: usize,
    a: f64,
    b: f64,
}

impl Law {
    /// 乱数の節（番号・種が決まったもの）の分布
    pub(super) fn of(node: &Expr) -> Option<Law> {
        let Expr::Call(Func::RandAt, args) = node else { return None };
        let (Expr::Num(kind), Expr::Num(a), Expr::Num(b)) = (&args[0], &args[1], &args[2]) else { return None };
        (*kind as usize == FROM_TABLE || random::laws::is_named(*kind as usize)).then_some(Law { kind: *kind as usize, a: *a, b: *b })
    }

    /// 並べた標本・データの表
    fn table(id: u64) -> Law {
        Law { kind: FROM_TABLE, a: id as f64, b: 0.0 }
    }

    fn quantile(&self, p: f64) -> f64 {
        if self.kind == FROM_TABLE {
            return match random::table(self.a as u64).as_deref() {
                _ if !(0.0..=1.0).contains(&p) => f64::NAN,
                Some(random::Table::Density(d, _)) => d.quantile(p),
                Some(random::Table::Values(_, s)) => core::level(s, p),
                Some(random::Table::Sorted(s)) => core::quantile(s, p),
                _ => f64::NAN,
            };
        }
        random::dist(self.kind, self.a, self.b).map_or(f64::NAN, |d| d.quantile(&|x| below(&d, x), p))
    }

    fn node(&self, p: Expr) -> Expr {
        random::rand_node(vec![num(LEVEL as f64), num(self.kind as f64), num(self.a), num(self.b), p])
    }
}

/// 名前のある分布の累積 $P(X\le x)$
pub(super) fn below(d: &Dist, x: f64) -> f64 {
    let c = |v: f64| C::new(v, 0.0);
    match *d {
        Dist::Normal { mean, var } => 0.5 * sp::erfc(c((mean - x) / (2.0 * var).sqrt())).re,
        Dist::Uniform { a, b } => ((x - a) / (b - a)).clamp(0.0, 1.0),
        Dist::Exp { rate } => -(-rate * x.max(0.0)).exp_m1(),
        Dist::Gamma { theta, .. } if x <= 0.0 || theta <= 0.0 => 0.0,
        Dist::Gamma { k, theta } => core::gamma_share(k, x / theta, false),
        Dist::Beta { a, b } => sp::beta_regularized(c(x.clamp(0.0, 1.0)), c(a), c(b)).re,
        Dist::Poisson { .. } | Dist::Binomial { .. } if x < 0.0 => 0.0,
        Dist::Poisson { rate } => core::gamma_share(x.floor() + 1.0, rate, true),
        Dist::Binomial { n, .. } if x >= n => 1.0,
        Dist::Binomial { n, p } => sp::beta_regularized(c(1.0 - p), c(n - x.floor()), c(x.floor() + 1.0)).re,
        Dist::NegBinomial { r, .. } if x < r => 0.0,
        Dist::NegBinomial { r, p } => sp::beta_regularized(c(p), c(r), c(x.floor() - r + 1.0)).re,
        Dist::Hypergeometric { .. } => random::laws::picked(d, x.floor()),
        Dist::StudentT { nu } => {
            let far = 0.5 * sp::beta_regularized(c(nu / (nu + x * x)), c(0.5 * nu), c(0.5)).re;
            if x < 0.0 { far } else { 1.0 - far }
        }
        Dist::FRatio { .. } | Dist::LogNormal { .. } if x <= 0.0 => 0.0,
        Dist::FRatio { d1, d2 } => sp::beta_regularized(c(d1 * x / (d1 * x + d2)), c(0.5 * d1), c(0.5 * d2)).re,
        Dist::Cauchy { at, width } if x < at - width => (width / (at - x)).atan() / std::f64::consts::PI,
        Dist::Cauchy { at, width } => 0.5 + ((x - at) / width).atan() / std::f64::consts::PI,
        Dist::LogNormal { mean, var } => 0.5 * sp::erfc(c((mean - x.ln()) / (2.0 * var).sqrt())).re,
        Dist::Weibull { k, lambda } => -(-(x.max(0.0) / lambda).powf(k)).exp_m1(),
    }
}

// ---------------------------------------------------------------------------
// 相手の標本の列
// ---------------------------------------------------------------------------

/// 比べる相手 1 つ
pub(super) struct Item {
    /// 図の札・注に出す名前
    pub name: String,
    /// 値（標本は引いた順、データは並べた順。どれも有限）
    pub values: Vec<f64>,
    /// 乱数の標本か（偽ならデータ）
    pub drawn: bool,
    /// 宣言した乱数そのものなら、その節（正確な分布を重ねる）
    pub node: Option<Expr>,
}

impl Item {
    fn sorted(&self) -> Vec<f64> {
        let mut s = self.values.clone();
        s.sort_by(f64::total_cmp);
        s
    }

    pub(super) fn count(&self) -> String {
        format!("{} {} 個", if self.drawn { "標本" } else { "データ" }, count_text(self.values.len() as f64))
    }
}

const WANTED: &str = "乱数 X・数の並び L = [1, 2, 4]・有限個の数の集合";

/// 並べたデータ（乱数の入らないもの）。`e` がデータの形でなければ `None`
fn listed(x: &mut Expander, e: &Expr) -> Result<Option<Vec<f64>>, String> {
    let set = match e {
        Expr::Var(n) if !x.params.contains_key(n) && crate::expand::is_set_name(n) => crate::expand::set_def(n).map(|s| (s, format!("集合 {n}"))),
        Expr::Cond(f) => match &**f {
            Formula::Set(s) => Some((s.clone(), "集合".to_string())),
            _ => None,
        },
        _ => None,
    };
    if let Some((s, name)) = set {
        return members(x, &s, &name).map(Some);
    }
    let items = match x.val(e) {
        Ok(Val::S(Expr::List(items, ..))) => items,
        // 式の中の波括弧 {1, 2, 5} は丸括弧で届く。集合なので、同じ値は 1 つ
        Ok(Val::S(Expr::Tuple(items))) => return numbers(x, &items).map(|v| v.map(once)),
        // 並びの入った式 L²・2L + 1 は、番号ごとの値の並び
        Ok(Val::S(e)) if crate::equation::first_list(&e).is_some() => crate::equation::expand_lists(&[e])?.into_iter().flatten().collect(),
        _ => return Ok(None),
    };
    numbers(x, &items)
}

/// 並びの項の値（乱数が入っていれば `None`）
fn numbers(x: &Expander, items: &[Expr]) -> Result<Option<Vec<f64>>, String> {
    if items.iter().any(random::random) {
        return Ok(None);
    }
    let mut used = Vec::new();
    items.iter().for_each(|i| i.collect_vars(&mut used));
    used.retain(|v| x.params.contains_key(v));
    crate::expand::note_params(&used);
    let values = items.iter().enumerate().map(|(k, i)| super::data::value(x, i, "並び", k + 1).map_err(|e| e.replace("番目の点", "番目の数"))).collect::<Result<Vec<_>, _>>()?;
    if values.is_empty() { Err("並びに数がありません".into()) } else { Ok(Some(values)) }
}

/// 集合の元（数だけ・有限個）
fn members(x: &mut Expander, s: &SetE, name: &str) -> Result<Vec<f64>, String> {
    let bad = || format!("{name}の元を並べられません（有限個の数の集合にしてください。例: {{1, 2, 5}}・{{a_n | 1 ≤ n ≤ 20}}）");
    let points = super::data::set_points(x, &super::terms::open(s.clone()), 0).ok_or_else(bad)?;
    crate::expand::note_params(&x.params.keys().cloned().collect::<Vec<_>>());
    if points.is_empty() {
        return Err(format!("{name}は空なので、分布がありません"));
    }
    if points.iter().any(|p| p.len() != 1) {
        return Err(bad());
    }
    Ok(once(points.into_iter().map(|p| p[0]).collect()))
}

/// 集合の元として、同じ値を 1 つにする
fn once(values: Vec<f64>) -> Vec<f64> {
    let mut sorted = values.clone();
    sorted.sort_by(f64::total_cmp);
    sorted.dedup();
    if sorted.len() < values.len() {
        crate::expand::add_note("集合なので、同じ値は 1 つに数えました（重ねて数えるなら [1, 2, 2, 5] のような並びに）");
        return sorted;
    }
    values
}

/// 命令の引数の、分布の相手
enum Source {
    Data(Vec<f64>),
    /// 標本の番号の入った式
    Random(Expr),
}

/// 相手 `e` を読む。`what` は誤りの文の頭（「中央値 median」）
fn source(x: &mut Expander, e: &Expr, what: &str) -> Result<Source, String> {
    let given = random::all(|| listed(x, e)).map_err(random::explain)?;
    if let Some(v) = given {
        return Ok(Source::Data(v));
    }
    let part = random::inner(x, &[e])?.remove(0);
    if matches!(part, Expr::Tuple(_)) || crate::equation::first_list(&part).is_some() {
        return Err(format!("{what} の相手は、数 1 つの量にしてください（点の組や、乱数を並べたものでなく、成分ごとに書く）"));
    }
    if !random::random(&part) {
        // 決めていない文字なら「スライダーを追加」の出る文
        return Err(crate::eval::param_error_in(&part, &[], x.params).unwrap_or_else(|| format!("{what} の相手は、{WANTED}にしてください")));
    }
    Ok(Source::Random(part))
}

/// 引数が 1 つなら相手、2 つ以上なら数を並べたデータ（`median(1, 2, 2, 5)`）
fn given(x: &mut Expander, args: &[Expr], what: &str) -> Result<Source, String> {
    match args {
        [] => Err(format!("{what} の括弧の中に、{WANTED}を書いてください")),
        [e] => source(x, e, what),
        many => {
            let items = many.iter().map(|e| x.scalar(e)).collect::<Result<Vec<_>, _>>()?;
            numbers(x, &items)?.map(Source::Data).ok_or_else(|| format!("{what} に並べるのは数だけです（乱数は 1 つだけ書く）"))
        }
    }
}

fn sorted_table(values: &[f64]) -> Result<u64, String> {
    random::table_of(&crate::timing::digest(&[&"spread sorted", &values]), || {
        let mut s = values.to_vec();
        s.sort_by(f64::total_cmp);
        Ok(random::Table::Sorted(s))
    })
}

/// 乱数の式の、座標だけの部分と、標本の列（並べた表の番号・個数・並べた値）
fn sampled(x: &Expander, part: &Expr, default: f64, what: &str) -> Result<(Expr, u64, usize, Rc<Vec<Vec<f64>>>), String> {
    let l = random::linear(part, x.params, &|e| random::random(e) && random::free_vars(e, x.params).is_empty())
        .ok_or_else(|| format!("{what} の相手に、乱数と混ざった座標は使えません（X + x のような足し算なら使えます。割合は P(X x ≤ 1) のように書けます）"))?;
    let total = l.terms.iter().fold(num(0.0), |s, (e, d)| bin(BinOp::Add, s, bin(BinOp::Mul, num(*d), e.clone())));
    let (cols, n) = random::columns(std::slice::from_ref(&total), x.params, random::count(default))?;
    if cols[0].iter().any(|v| !v.is_finite()) {
        return Err(format!("{what} の相手に、値の無い標本があります（ln や √ の中が負になる・0 で割るなど）。場合分けで外してください"));
    }
    Ok((l.rest, sorted_table(&cols[0])?, n, cols))
}

/// 相手の p 分位の式
fn level(x: &mut Expander, of: &Source, p: Expr, what: &str) -> Result<Expr, String> {
    let fixed = constant(&p, x.params);
    if fixed.is_some_and(|v| !(-1e-12..=1.0 + 1e-12).contains(&v)) {
        return Err(format!("分位の割合 p は 0 から 1 の間にしてください（今は {}）", short(fixed.unwrap_or(f64::NAN))));
    }
    let p = fixed.map_or(p, |v| num(v.clamp(0.0, 1.0)));
    let sum = |rest: Expr, e: Expr| if rest == num(0.0) { e } else { bin(BinOp::Add, rest, e) };
    let out = match of {
        Source::Data(v) => Law::table(sorted_table(v)?).node(p),
        Source::Random(part) => match exact(x, part, &p) {
            Some(e) => {
                crate::expand::add_note("正確な値です（標本でなく、分布の式から）");
                e
            }
            // 乱数と座標の混ざった量（文書 30 の DF2）
            None if super::bands::mixed(part, x.params) => super::bands::quantile(part, &p, x.params, what)?,
            None => {
                let (rest, id, n, cols) = sampled(x, part, random::COUNTED, what)?;
                let width = fixed.map(|p| {
                    // 順位のずれ ±2√(np(1 − p)) の間の値の、半分の幅
                    let mut s = cols[0].clone();
                    s.sort_by(f64::total_cmp);
                    let d = 2.0 * (p * (1.0 - p) / n as f64).sqrt();
                    0.5 * (core::quantile(&s, (p + d).min(1.0)) - core::quantile(&s, (p - d).max(0.0)))
                });
                crate::expand::add_note(&format!("標本 {} 個から{}", count_text(n as f64), width.map_or(String::new(), |w| format!("。±{}", random::width_text(w)))));
                sum(rest, Law::table(id).node(p))
            }
        },
    };
    settled(x, out)
}

/// 数に決まる式は、数にする
fn settled(x: &Expander, e: Expr) -> Result<Expr, String> {
    if !random::free_vars(&e, x.params).is_empty() {
        return Ok(e);
    }
    constant(&e, x.params).map(num).ok_or_else(|| "この分位は有限になりません（分布の端が無限に遠い）".into())
}

/// 分布の分かる乱数の分位: 宣言した乱数の 1 次式と、独立な正規分布の和
fn exact(x: &Expander, part: &Expr, p: &Expr) -> Option<Expr> {
    let l = random::linear(part, x.params, &random::is_draw)?;
    let laws = l.terms.iter().map(|(n, d)| Law::of(n).map(|w| (w, *d))).collect::<Option<Vec<_>>>()?;
    let (law, d) = match laws.as_slice() {
        [(law, d)] => (*law, *d),
        many if !many.is_empty() && many.iter().all(|(w, _)| w.kind == 0) => {
            let mean = many.iter().map(|(w, d)| w.a * d).sum();
            let var = many.iter().map(|(w, d)| w.b * d * d).sum();
            (Law { kind: 0, a: mean, b: var }, 1.0)
        }
        _ => return None,
    };
    if d == 0.0 {
        return None;
    }
    let p = if d > 0.0 { p.clone() } else { bin(BinOp::Sub, num(1.0), p.clone()) };
    let q = law.node(p);
    let q = if d == 1.0 { q } else { bin(BinOp::Mul, num(d), q) };
    Some(if l.rest == num(0.0) { q } else { bin(BinOp::Add, l.rest, q) })
}

// ---------------------------------------------------------------------------
// 式の中の命令（CALLS）
// ---------------------------------------------------------------------------

/// `quantile(X, p)`: 値がそれ以下になる割合が p の値
pub(crate) fn quantile(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let [e, p] = args else { return Err("分位は quantile(X, p) の形で書いてください（p は 0 から 1 の割合。例: quantile(X, 0.9)）".into()) };
    let p = x.scalar(p)?;
    if matches!(p, Expr::Tuple(_) | Expr::List(..) | Expr::Matrix { .. }) {
        return Err("quantile の 2 つ目には、割合を 1 つだけ書いてください".into());
    }
    let of = source(x, e, "分位 quantile")?;
    let fixed = constant(&p, x.params);
    let out = level(x, &of, p, "分位 quantile")?;
    // データの分位は、本によって決め方が違う（文書 33）。教科書の下側の定義の値と違えば、両方を言う
    if let (Source::Data(v), Some(p), Expr::Num(got)) = (&of, fixed, &out) {
        let mut s = v.clone();
        s.sort_by(f64::total_cmp);
        let n = s.len();
        let k = ((p * n as f64 - 1e-9).ceil().max(1.0) as usize).min(n);
        if n > 0 && (s[k - 1] - got).abs() > 1e-12 * got.abs().max(1.0) {
            crate::expand::add_note(&format!("並べたデータの間を 1 次式でつなぐ決め方の値。「それ以下の割合が p に届く、いちばん小さいデータ」の決め方なら {}", short(s[k - 1])));
        }
    }
    Ok(Val::S(out))
}

/// `median(X)`: 中央値
pub(crate) fn median(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let of = given(x, args, "中央値 median")?;
    level(x, &of, num(0.5), "中央値 median").map(Val::S)
}

/// `iqr(X)`: 四分位範囲
pub(crate) fn iqr(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let of = given(x, args, "四分位範囲 iqr")?;
    let (a, b) = (level(x, &of, num(0.25), "四分位範囲 iqr")?, level(x, &of, num(0.75), "四分位範囲 iqr")?);
    settled(x, bin(BinOp::Sub, b, a)).map(Val::S)
}

/// `std(X)`: 標準偏差（分散 V[X] の平方根。データは n で割った分散）
pub(crate) fn std(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    if let Source::Data(v) = given(x, args, "標準偏差 std")? {
        crate::expand::add_note(BY_N);
        return Ok(Val::S(num(core::moments(&v).1.sqrt())));
    }
    match random::var(x, args)? {
        Val::S(Expr::Num(v)) => Ok(Val::S(num(v.max(0.0).sqrt()))),
        Val::S(e) => Ok(Val::S(random::call(Func::Sqrt, vec![e]))),
        v => Ok(v),
    }
}

const BY_N: &str = "分散は、データの個数 n で割ったもの";

/// データの平均・分散（`mean(L)`・`var(L)`・E[L]）。乱数なら `None`（`random.rs` が続ける）
pub(super) fn data_moment(x: &mut Expander, args: &[Expr], var: bool) -> Result<Option<f64>, String> {
    let [e] = args else { return Ok(None) };
    let data = match e {
        Expr::Tuple(_) => None,
        e if random::named_in(e) => None,
        e => random::all(|| listed(x, e))?,
    };
    Ok(data.map(|v| {
        let (m, s) = core::moments(&v);
        if var {
            crate::expand::add_note(BY_N);
            s
        } else {
            m
        }
    }))
}

/// 同じ番号どうしを組にしたデータ 2 つ（乱数なら `None`。共分散・相関）
pub(super) fn data_pair(x: &mut Expander, a: &Expr, b: &Expr) -> Result<Option<[Vec<f64>; 2]>, String> {
    if random::named_in(a) || random::named_in(b) {
        return Ok(None);
    }
    let (Some(p), Some(q)) = (random::all(|| listed(x, a))?, random::all(|| listed(x, b))?) else { return Ok(None) };
    if p.len() != q.len() {
        return Err(format!("2 つの並びの個数が違います（{} 個と {} 個）。同じ番号の数どうしを組にします", p.len(), q.len()));
    }
    crate::expand::add_note(BY_N);
    Ok(Some([p, q]))
}

/// `ecdf(X, x)`: 経験分布（標本・データのうち、x 以下の割合）
pub(crate) fn ecdf(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let [e, at] = args else { return Err("経験分布は ecdf(X, x) の形で書いてください（X のうち、x 以下の割合）".into()) };
    let at = x.scalar(at)?;
    if matches!(at, Expr::Tuple(_) | Expr::List(..) | Expr::Matrix { .. }) {
        return Err("ecdf の 2 つ目には、比べる値を 1 つだけ書いてください".into());
    }
    let (id, at) = match source(x, e, "経験分布 ecdf")? {
        // 文・上限の条件の中では、定義の式 (1/n)Σ 1_{v ≤ x} のまま正確に比べる（表から引く値は、跳ぶ所が探索から見えない。文書 33 の TS6）
        Source::Data(v) if crate::diff::exact_only() && v.len() <= OPENED => return Ok(Val::S(share_formula(&v, &at))),
        // 書いた数（0.3 など）の丸めで、ちょうどの値を取りこぼさない表
        Source::Data(v) => (random::values_table(&v)?, at),
        Source::Random(part) => {
            let (rest, id, n, _) = sampled(x, &part, random::COUNTED, "経験分布 ecdf")?;
            crate::expand::add_note(&format!("標本 {} 個の経験分布", count_text(n as f64)));
            (id, if rest == num(0.0) { at } else { bin(BinOp::Sub, at, rest) })
        }
    };
    settled(x, random::rand_node(vec![num(random::SHARE as f64), num(id as f64), at])).map(Val::S)
}

// ---------------------------------------------------------------------------
// 見せ方
// ---------------------------------------------------------------------------

/// 経験分布を、段の和の式に開くデータの個数の上限（場合分けが多いと、文の判定が終わらない）
const OPENED: usize = 24;

/// 経験分布の定義の式 $\frac1n\#\{v\le x\}$
fn share_formula(values: &[f64], at: &Expr) -> Expr {
    // 1 が 0 ≤ x − v のとき、ほかは 0
    let step = |v: f64| random::call(Func::Piece, vec![num(1.0), num(0.0), bin(BinOp::Sub, at.clone(), num(v)), num(1.0), num(0.0), num(0.0), num(0.0)]);
    let sum = values.iter().map(|v| step(*v)).reduce(|a, b| bin(BinOp::Add, a, b)).unwrap_or(num(0.0));
    bin(BinOp::Div, sum, num(values.len() as f64))
}

/// 見せ方（⚙ の `show`）
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Show {
    /// ヒストグラム（データの行だけ。乱数の行は今までの密度の絵）
    Bars,
    Smooth,
    Stairs,
    Box,
    Violin,
    Rain,
    Levels,
}

impl Show {
    /// 横軸の下の段に描くもの
    pub(super) fn lane(self) -> bool {
        matches!(self, Show::Box | Show::Violin | Show::Rain)
    }
}

/// ⚙ で選んだ、この機能の見せ方（ほかなら `None`）
pub(super) fn asked(s: &Settings) -> Option<Show> {
    Some(match s.text("show")?.trim() {
        "bars" => Show::Bars,
        "smooth" => Show::Smooth,
        "ecdf" => Show::Stairs,
        "box" => Show::Box,
        "violin" => Show::Violin,
        "rain" => Show::Rain,
        "qq" => Show::Levels,
        _ => return None,
    })
}

/// 画面が、行を今までの道（波括弧の並びの行）より先に機能へ見せるか
pub(crate) fn wanted(s: &Settings) -> bool {
    asked(s).is_some()
}

/// 相手の並びの絵。`times` は ▶ で増やす標本の数（相手 1 つの滑らかな密度だけ）
pub(super) fn draw(row: &Row, s: &mut Scene, show: Show, items: &[Item], times: Option<&[usize]>) -> Result<(), String> {
    match show {
        Show::Bars => {
            for (k, i) in items.iter().enumerate() {
                random::bars(row, s, &i.values, k as u8);
            }
            versus(row, s, items, false)?;
        }
        Show::Smooth => {
            for (k, i) in items.iter().enumerate() {
                smooth(row, s, i, k as u8, times.filter(|_| items.len() == 1));
            }
            versus(row, s, items, false)?;
        }
        Show::Stairs => {
            for (k, i) in items.iter().enumerate() {
                stairs(row, s, i, k as u8);
            }
            versus(row, s, items, true)?;
        }
        Show::Levels => levels(row, s, items)?,
        Show::Box | Show::Violin | Show::Rain => {
            let tall = height(row);
            let from = row.settings.number("lane", 0.0).max(0.0);
            for (k, i) in items.iter().enumerate() {
                lane(row, s, show, i, k as u8, -(from + (k as f64 + 0.5) * tall), tall);
            }
            s.note("横軸の下の段に描きます（縦の位置は値ではありません）");
        }
    }
    fit(row, s, if show == Show::Stairs { items } else { &[] });
    Ok(())
}

/// 段の高さ
fn height(row: &Row) -> f64 {
    let tall = row.settings.number("tall", 1.0);
    if tall > 0.0 { tall } else { 1.0 }
}

/// 図が表示範囲からはみ出していれば「図に合わせて拡大」のボタン
fn fit(row: &Row, s: &mut Scene, stairs: &[Item]) {
    if !row.flat {
        return;
    }
    let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
    // 階段の線は表示範囲の端まで伸ばしてあるので、値の範囲で見る
    let steps = stairs.iter().flat_map(|i| i.values.iter().flat_map(|&v| [row.place(&[v, 0.0]), row.place(&[v, 1.0])]));
    let layers = s.fills.iter().chain(&s.points).chain(s.lines.iter().filter(|_| s.fills.is_empty() && s.points.is_empty())).filter(|_| stairs.is_empty());
    for p in layers.flat_map(|l| points(l)).chain(steps).filter(|p| p[0].is_finite() && p[1].is_finite()) {
        for k in 0..2 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    }
    let inside = (0..2).all(|k| lo[k] >= row.view[2 * k] && hi[k] <= row.view[2 * k + 1]);
    if lo[0] <= hi[0] && !inside {
        let half = 0.55 * (hi[0] - lo[0]).max(hi[1] - lo[1]).max(1e-9);
        s.actions.push(Action { label: "図に合わせて拡大".into(), what: Act::Zoom([0.5 * (lo[0] + hi[0]), 0.5 * (lo[1] + hi[1]), 0.0, half]) });
    }
}

fn points(l: &Layer) -> impl Iterator<Item = P3> + '_ {
    l.points.chunks_exact(3).map(|p| [p[0], p[1], p[2]])
}

/// 標本・当てはめの値を、有効数字 4 桁で（標本の揺れより細かい桁は出さない）
pub(super) fn rough(v: f64) -> String {
    if v == 0.0 || !v.is_finite() {
        return short(v);
    }
    let unit = 10f64.powi(3 - v.abs().log10().floor() as i32);
    short(if unit.is_finite() && unit > 0.0 { (v * unit).round() / unit } else { v })
}

/// 注の頭（相手が 2 つ以上なら名前）
fn head(i: &Item) -> String {
    if i.name.is_empty() { i.count() } else { format!("{}: {}", i.name, i.count()) }
}

// ---- 滑らかな密度 ----

/// 滑らかにする幅（⚙ の `band`、0 なら自動。どの値も同じなら 0）
fn band(row: &Row, sorted: &[f64]) -> f64 {
    let own = row.settings.number("band", 0.0);
    if own > 0.0 { own } else { core::bandwidth(sorted) }
}

/// 滑らかな密度を見る横の位置: 等間隔と、標本の順位（裾の長い分布でも山が見える）
fn places(sorted: &[f64], h: f64) -> Vec<f64> {
    let (lo, hi) = (sorted[0] - 4.0 * h, sorted[sorted.len() - 1] + 4.0 * h);
    let mut xs: Vec<f64> = (0..=300).map(|k| lo + (hi - lo) * k as f64 / 300.0).collect();
    if hi - lo > 60.0 * h {
        xs.extend((0..=200).flat_map(|k| {
            let v = sorted[k * (sorted.len() - 1) / 200];
            [-2.0, -1.0, 0.0, 1.0, 2.0].map(|d| v + d * h)
        }));
        xs.sort_by(f64::total_cmp);
    }
    xs
}

/// 2 本の線の間の帯の三角形
fn strip(low: &[P3], high: &[P3]) -> Vec<P3> {
    low.windows(2).zip(high.windows(2)).flat_map(|(a, b)| [a[0], a[1], b[1], a[0], b[1], b[0]]).collect()
}

pub(super) fn smooth(row: &Row, s: &mut Scene, i: &Item, tone: u8, times: Option<&[usize]>) {
    let sorted = i.sorted();
    let h = band(row, &sorted);
    if h <= 0.0 {
        let at = |y| row.place(&[sorted[0], y]);
        s.line(Layer::new(Role::Main, &[at(0.0), at(1.0)]).tone(tone).named(&i.name));
        s.point(Layer::new(Role::Main, &[at(1.0)]).tone(tone));
        s.note(format!("{}。どれも同じ値 {} なので、滑らかにする幅を決められません（棒の高さは割合 1。幅は ⚙ で決められます）", head(i), short(sorted[0])));
        return;
    }
    let xs = places(&sorted, h);
    let curve = |sorted: &[f64]| -> Vec<P3> {
        let f = Smooth::new(sorted, h);
        xs.iter().map(|&x| row.place(&[x, f.at(x)])).collect()
    };
    let base: Vec<P3> = xs.iter().map(|&x| row.place(&[x, 0.0])).collect();
    let top = curve(&sorted);
    let fill = s.fill(Layer::new(Role::Main, &strip(&base, &top)).tone(tone));
    let line = s.line(Layer::new(Role::Main, &top).tone(tone).named(if i.name.is_empty() { "滑らかな密度" } else { &i.name }));
    if let Some((exact, false)) = i.node.as_ref().and_then(|n| random::exact_density(row, n, &sorted)) {
        s.line(Layer::new(Role::Result, &exact).named("正確な密度"));
    }
    s.note(format!("{}。滑らかにする幅 {}{}（値ごとに、標準偏差がこの幅の正規分布の山を置いて平均）", head(i), rough(h), if row.settings.number("band", 0.0) > 0.0 { "" } else { "（自動）" }));
    if let Some(times) = times {
        let all: Vec<Vec<P3>> = times
            .iter()
            .map(|&m| {
                let mut first = i.values[..m].to_vec();
                first.sort_by(f64::total_cmp);
                curve(&first)
            })
            .collect();
        let track = |target, points: Vec<P3>| Track { target, part: Part::All, data: points.into_iter().flatten().collect() };
        let fills = all.iter().flat_map(|c| strip(&base, c)).collect();
        s.frames = Some(random::growing(times, vec![track(Target::Fills(fill), fills), track(Target::Lines(line), all.concat())]));
    }
}

// ---- 経験分布の階段 ----

/// 端の丸を付ける段の数
const DOTTED: usize = 60;

fn stairs(row: &Row, s: &mut Scene, i: &Item, tone: u8) {
    let sorted = i.sorted();
    let steps = core::steps(&sorted);
    let dotted = steps.len() <= DOTTED;
    let put = |x: f64, y: f64| row.place(&[x, y]);
    let pad = (sorted[sorted.len() - 1] - sorted[0]).max(1.0);
    let mut line = vec![put(row.view[0].min(sorted[0] - pad), 0.0)];
    for &(v, from, to) in &steps {
        line.push(put(v, from));
        if dotted {
            line.push(BREAK);
        }
        line.push(put(v, to));
    }
    line.push(put(row.view[1].max(sorted[sorted.len() - 1] + pad), 1.0));
    s.line(Layer::new(Role::Main, &line).tone(tone).named(if i.name.is_empty() { "経験分布" } else { &i.name }));
    if dotted {
        s.point(Layer::new(Role::Open, &steps.iter().map(|p| put(p.0, p.1)).collect::<Vec<_>>()).tone(tone));
        s.point(Layer::new(Role::Closed, &steps.iter().map(|p| put(p.0, p.2)).collect::<Vec<_>>()).tone(tone));
    }
    if let Some(d) = i.node.as_ref().and_then(Law::of).and_then(|w| random::dist(w.kind, w.a, w.b)).filter(|d| !d.discrete()) {
        s.line(Layer::new(Role::Result, &theory(row, &d, &sorted, true)).named("正確な分布"));
    }
    s.note(format!("{}。高さは、その値以下の割合（値 1 つごとに 1/{} ずつ上がる）", head(i), count_text(sorted.len() as f64)));
}

// ---- 理論の分布との比較 ----

/// ⚙「比べる分布」: 平均と標準偏差をそろえた分布と、その名前
fn fitted(which: &str, sorted: &[f64]) -> Result<Option<(Dist, String)>, String> {
    let (mean, var) = core::moments(sorted);
    let sd = var.sqrt();
    if which.is_empty() {
        return Ok(None);
    }
    if core::bandwidth(sorted) <= 0.0 {
        return Err("どの値も同じなので、比べる分布を決められません".into());
    }
    Ok(Some(match which {
        "uniform" => {
            let (a, b) = (mean - 3f64.sqrt() * sd, mean + 3f64.sqrt() * sd);
            (Dist::Uniform { a, b }, format!("U({}, {})", rough(a), rough(b)))
        }
        "exp" => {
            if mean <= 0.0 {
                return Err(format!("平均が {} なので、指数分布とは比べられません（指数分布の値は正。平均だけをそろえます）", short(mean)));
            }
            (Dist::Exp { rate: 1.0 / mean }, format!("Exp({})", rough(1.0 / mean)))
        }
        _ => (Dist::Normal { mean, var }, format!("N({}, {})", rough(mean), rough(var))),
    }))
}

/// 分布 `d` の密度（`total` なら累積）の線
fn theory(row: &Row, d: &Dist, sorted: &[f64], total: bool) -> Vec<P3> {
    let (lo, hi) = (sorted[0], sorted[sorted.len() - 1]);
    let (mean, sd) = d.middle();
    let (lo, hi) = (lo.min(mean - 3.5 * sd), hi.max(mean + 3.5 * sd));
    let mut xs: Vec<f64> = (0..=300).map(|k| lo + (hi - lo) * k as f64 / 300.0).chain((-30..=30).map(|k| mean + 0.12 * sd * k as f64)).collect();
    // 端の跳びは、すぐ両側に点を取る
    let (a, b) = d.support();
    xs.extend([a, b].into_iter().filter(|v| v.is_finite()).flat_map(|e| [e - 1e-9 * e.abs().max(1.0), e, e + 1e-9 * e.abs().max(1.0)]));
    xs.sort_by(f64::total_cmp);
    xs.into_iter().map(|x| (x, if total { below(d, x) } else { d.pdf(x) })).map(|(x, y)| if y.is_finite() { row.place(&[x, y]) } else { BREAK }).collect()
}

/// 密度・累積の絵に、⚙ で選んだ理論の分布の線を重ねる
pub(super) fn versus(row: &Row, s: &mut Scene, items: &[Item], total: bool) -> Result<(), String> {
    let which = row.settings.text("versus").unwrap_or("").trim();
    for (k, i) in items.iter().enumerate() {
        let sorted = i.sorted();
        let Some((d, name)) = fitted(which, &sorted)? else { return Ok(()) };
        // 行の色・正確な線（橙）と紛れない色
        s.line(Layer::new(Role::Aux, &theory(row, &d, &sorted, total)).tone(k as u8 + 3).named(&name));
        s.note(format!("うすい線は、{}をそろえた {name}", if which == "exp" { "平均" } else { "平均と標準偏差" }));
    }
    Ok(())
}

// ---- 箱ひげ・バイオリン・点の雨 ----

fn whisker(row: &Row) -> (Whisker, String) {
    if row.settings.text("whisker").map(str::trim) == Some("ends") {
        return (Whisker::Ends, "ひげは最小から最大まで".into());
    }
    let k = row.settings.number("fence", 1.5).max(0.0);
    (Whisker::Fence(k), format!("ひげは、箱の端から箱の幅の {} 倍までにある値まで", short(k)))
}

fn lane(row: &Row, s: &mut Scene, show: Show, i: &Item, tone: u8, c: f64, tall: f64) {
    let sorted = i.sorted();
    let (rule, how) = whisker(row);
    let b = core::boxed(&sorted, rule);
    let put = |x: f64, y: f64| row.place(&[x, y]);
    // 箱の中心と半分の高さ
    let (mid, half) = match show {
        Show::Box => (c, 0.25 * tall),
        Show::Violin => (c, 0.05 * tall),
        _ => (c - 0.08 * tall, 0.06 * tall),
    };
    if show != Show::Box {
        body(row, s, show, &sorted, tone, c, tall);
    }
    let quad = |x0: f64, x1: f64| [put(x0, mid - half), put(x1, mid - half), put(x1, mid + half), put(x0, mid + half)];
    let q = quad(b.q1, b.q3);
    s.fill(Layer::new(Role::Main, &[q[0], q[1], q[2], q[0], q[2], q[3]]).tone(tone));
    let mut line = vec![q[0], q[1], q[2], q[3], q[0], BREAK];
    let cap = 0.5 * half;
    for (from, to) in [(b.q1, b.low), (b.q3, b.high)] {
        line.extend([put(from, mid), put(to, mid), BREAK, put(to, mid - cap), put(to, mid + cap), BREAK]);
    }
    s.line(Layer::new(Role::Main, &line).tone(tone));
    s.line(Layer::new(Role::Result, &[put(b.median, mid - half), put(b.median, mid + half)]).named(if tone == 0 { "中央値" } else { "" }));
    let far: Vec<f64> = sorted[..b.below].iter().chain(&sorted[sorted.len() - b.above..]).copied().collect();
    if show == Show::Rain {
        // 雨の粒: 縦のずれは、番号で決まる乱数（いつ開いても同じ）
        let drop = |k: usize| fieldnum::rng::unit(1, 7, 0, k as u64, 0);
        let dots: Vec<P3> = i.values.iter().enumerate().map(|(k, &v)| put(v, c - (0.19 + 0.26 * drop(k)) * tall)).collect();
        s.point(Layer::new(Role::Main, &dots).tone(tone));
    } else if !far.is_empty() {
        s.point(Layer::new(Role::Main, &far.iter().map(|&v| put(v, mid)).collect::<Vec<_>>()).tone(tone));
    }
    if !i.name.is_empty() {
        // いちばん左の形の、さらに左
        let left = s.fills.iter().chain(&s.points).flat_map(points).chain([put(b.low, c)]).filter(|p| p[0].is_finite()).fold(f64::INFINITY, |a, p| a.min(p[0]));
        s.labels.push(Label { at: put(left - 0.35 * tall, c), text: i.name.clone(), role: Role::Main });
    }
    let outside = match (rule, far.len()) {
        (Whisker::Ends, _) => String::new(),
        (_, 0) => "（外の値は無し）".into(),
        (_, n) => format!("（外の点 {} 個）", count_text(n as f64)),
    };
    let say = |v: f64| if i.drawn { rough(v) } else { short(v) };
    let mut note = format!("{}。中央値 {}、箱は四分位 {} 〜 {}。{how}{outside}", head(i), say(b.median), say(b.q1), say(b.q3));
    if show != Show::Box {
        let h = band(row, &sorted);
        note += &if h > 0.0 { format!("。滑らかにする幅 {}（ふくらみは、段ごとにいちばん太い所をそろえた）", rough(h)) } else { "。どれも同じ値なので、ふくらみは描けません".into() };
    }
    s.note(note);
}

/// バイオリンの胴（両側）・点の雨の雲（上側だけ）
fn body(row: &Row, s: &mut Scene, show: Show, sorted: &[f64], tone: u8, c: f64, tall: f64) {
    let h = band(row, sorted);
    if h <= 0.0 {
        return;
    }
    let f = Smooth::new(sorted, h);
    let xs = places(sorted, h);
    let ys: Vec<f64> = xs.iter().map(|&x| f.at(x)).collect();
    let top = ys.iter().copied().fold(0.0, f64::max);
    let (base, size) = if show == Show::Violin { (c, 0.44 * tall) } else { (c + 0.02 * tall, 0.44 * tall) };
    let side = |sign: f64| -> Vec<P3> { xs.iter().zip(&ys).map(|(&x, y)| row.place(&[x, base + sign * size * y / top])).collect() };
    let (up, down) = (side(1.0), side(if show == Show::Violin { -1.0 } else { 0.0 }));
    s.fill(Layer::new(Role::Main, &strip(&down, &up)).tone(tone));
    let mut line = up;
    line.extend(down.into_iter().rev());
    line.push(line[0]);
    s.line(Layer::new(Role::Aux, &line).tone(tone));
}

// ---- 分位を比べる図 ----

fn levels(row: &Row, s: &mut Scene, items: &[Item]) -> Result<(), String> {
    let mut span = (f64::INFINITY, f64::NEG_INFINITY);
    let mut dots = |s: &mut Scene, points: Vec<(f64, f64)>, tone: u8, name: &str| {
        for (a, b) in points.iter().filter(|p| p.0.is_finite() && p.1.is_finite()) {
            span = (span.0.min(*a).min(*b), span.1.max(*a).max(*b));
        }
        let at: Vec<P3> = points.into_iter().filter(|p| p.0.is_finite() && p.1.is_finite()).map(|(a, b)| row.place(&[a, b])).collect();
        s.point(Layer::new(Role::Main, &at).tone(tone).named(name));
    };
    if let [i] = items {
        let sorted = i.sorted();
        let n = sorted.len();
        let which = row.settings.text("versus").unwrap_or("").trim();
        let own = i.node.as_ref().and_then(Law::of).filter(|_| which.is_empty());
        let share = |k: usize| (k as f64 + 0.5) / n as f64;
        let (xs, name): (Vec<f64>, String) = match own {
            Some(law) => ((0..n).map(|k| law.quantile(share(k))).collect(), "宣言した分布".into()),
            None => {
                let Some((d, name)) = fitted(if which.is_empty() { "normal" } else { which }, &sorted)? else { return Ok(()) };
                let q = |p| d.quantile(&|x| below(&d, x), p);
                ((0..n).map(|k| q(share(k))).collect(), format!("{}をそろえた {name}", if which == "exp" { "平均" } else { "平均と標準偏差" }))
            }
        };
        dots(s, xs.into_iter().zip(sorted).collect(), 0, "");
        s.note(format!("{}。横は{name} の分位、縦は値の分位", head(i)));
    } else {
        let first = items[0].sorted();
        for (k, i) in items.iter().enumerate().skip(1) {
            let other = i.sorted();
            // 少ないほうの個数で、同じ割合の値どうしを組にする（個数が同じなら、小さい順の値どうし）
            let m = first.len().min(other.len());
            let share = |k: usize| if m > 1 { k as f64 / (m - 1) as f64 } else { 0.5 };
            dots(s, (0..m).map(|k| (core::quantile(&first, share(k)), core::quantile(&other, share(k)))).collect(), k as u8 - 1, if items.len() > 2 { &i.name } else { "" });
            s.note(format!("横は {}（{}）、縦は {}（{}）の分位を、{} 組", items[0].name, items[0].count(), i.name, i.count(), count_text(m as f64)));
        }
    }
    if span.0 <= span.1 {
        let pad = 0.05 * (span.1 - span.0).max(1e-9);
        s.line(Layer::new(Role::Result, &[span.0 - pad, span.1 + pad].map(|v| row.place(&[v, v]))).named("y = x"));
    }
    s.note("点が直線 y = x に並べば同じ分布、別の直線なら伸ばしてずらした分布、端で曲がれば裾の重さが違う");
    Ok(())
}

// ---------------------------------------------------------------------------
// 行（乱数の入らないデータと、組）
// ---------------------------------------------------------------------------

/// 数列の行で並べる項の数（⚙ の `terms`）
const TERMS: f64 = 100.0;

/// 数の並び・有限集合・数列の行と、それらの組の行（⚙ で見せ方を選んだときだけ）
pub fn row(row: &Row) -> Result<Shaped, String> {
    let Some(show) = asked(row.settings) else { return Ok(Shaped::No) };
    let defs = current_defs();
    if row.source.contains(['∼', '⇔', '≤', '<', '>']) && !row.source.contains('⦃') {
        return Ok(Shaped::No);
    }
    let mut x = Expander::new(&defs, row.params);
    if random::mentions(row.source, &defs.views) {
        // 乱数だけの組は random.rs の行（⚙ の欄が違う）。データの混ざった組 (X, L) だけをここで
        return match pair(&mut x, row.source, &defs.views)? {
            Some(items) if items.iter().any(|i| !i.drawn) => finish(row, show, None, items),
            _ => Ok(Shaped::No),
        };
    }
    let (name, text) = match row.source.split_once('=').filter(|(l, _)| !l.contains(['⦃', '[', '∣']) && (!l.contains('(') || l.contains("_("))) {
        Some((l, r)) => (Some(super::unwritten(l)), r.trim()),
        None => (None, row.source),
    };
    // 数列の行 a_(n) = …
    if let Some((n, true)) = name.as_ref().map(|n| (n, defs.seq(n).is_some())) {
        let values = terms(row, &mut x, n)?;
        return finish(row, show, name.clone(), vec![Item { name: format!("{n}_n"), values, drawn: false, node: None }]);
    }
    if name.is_none() {
        if let Some(items) = pair(&mut x, text, &defs.views)? {
            return finish(row, show, None, items);
        }
    }
    let Some(values) = text_values(&mut x, text)? else { return Ok(Shaped::No) };
    let label = name.clone().unwrap_or_default();
    finish(row, show, name, vec![Item { name: label, values, drawn: false, node: None }])
}

/// 式か集合の文のデータ
fn text_values(x: &mut Expander, text: &str) -> Result<Option<Vec<f64>>, String> {
    let names = crate::expand::names();
    if text.contains(['⦃', '∪', '∩', '∖']) {
        return match crate::parser::parse_set(text, &names) {
            Ok(s) => members(x, &s, "この集合").map(Some),
            Err(_) => Ok(None),
        };
    }
    let Ok(e) = crate::parser::parse_with(text, &names) else { return Ok(None) };
    // 1 つの数・点は、分布の相手ではない
    match &e {
        Expr::Var(n) if !matches!(x.defs.get(n), Some(Def::Value(Expr::List(..)))) && !crate::expand::is_set_name(n) => Ok(None),
        _ => listed(x, &e),
    }
}

/// 組の行 `(X, Y)`・`(L, M)` の成分（どれも分布の相手のときだけ）。`random.rs` も使う
pub(super) fn pair(x: &mut Expander, text: &str, claims: &super::Claims) -> Result<Option<Vec<Item>>, String> {
    let Some(inner) = text.trim().strip_prefix('(').and_then(|t| t.strip_suffix(')')) else { return Ok(None) };
    let Some(parts) = super::split_args(inner).filter(|p| p.len() > 1) else { return Ok(None) };
    let mut out = Vec::new();
    for Arg { text, .. } in &parts {
        let name = pretty(text);
        if random::mentions(text, claims) {
            let Ok(e) = crate::parser::parse_with(text, &crate::expand::names()) else { return Ok(None) };
            let part = random::inner(x, &[&e])?.remove(0);
            if !random::random(&part) || matches!(part, Expr::Tuple(_) | Expr::List(..)) || !random::free_vars(&part, x.params).is_empty() {
                return Ok(None);
            }
            let (cols, _) = random::columns(std::slice::from_ref(&part), x.params, random::count(random::DRAWN))?;
            let values: Vec<f64> = cols[0].iter().copied().filter(|v| v.is_finite()).collect();
            if values.is_empty() {
                return Err(format!("{name} には、実数の値がある標本が 1 つもありません"));
            }
            out.push(Item { name, values, drawn: true, node: Some(part).filter(random::is_draw) });
        } else {
            match text_values(x, text)? {
                Some(values) => out.push(Item { name, values, drawn: false, node: None }),
                None => return Ok(None),
            }
        }
    }
    Ok(Some(out))
}

/// 計算エンジンの文を、札に出す短い字に
pub(super) fn pretty(text: &str) -> String {
    let t: String = text.chars().filter(|c| !matches!(c, '{' | '}' | ' ')).collect();
    t.replace("^(2)", "²").replace("_(", "(")
}

/// 数列の、初項からの項の値
fn terms(row: &Row, x: &mut Expander, name: &str) -> Result<Vec<f64>, String> {
    let wanted = row.settings.number("terms", TERMS).max(1.0).floor() as i64;
    let at = |x: &mut Expander, k: i64| -> Option<f64> {
        let e = x.scalar(&Expr::Index { name: name.into(), index: Box::new(num(k as f64)) }).ok()?;
        x.constant_value(&e).filter(|v| v.im == 0.0).map(|v| v.re)
    };
    let first = (0..=20).find(|&k| at(x, k).is_some()).ok_or_else(|| format!("数列 {name} の項の値を決められません（初項の行があるか確かめてください）"))?;
    let job = crate::timing::job();
    let mut out = Vec::new();
    for k in first..first + wanted {
        let Some(v) = at(x, k) else { break };
        out.push(v);
        if job.out_of_time() {
            crate::timing::note_unfinished(&format!("{} 項まで", count_text(out.len() as f64)));
            break;
        }
    }
    crate::expand::add_note(&format!("{name}_{first} から {name}_{} まで", first + out.len() as i64 - 1));
    Ok(out)
}

fn finish(row: &Row, show: Show, name: Option<String>, items: Vec<Item>) -> Result<Shaped, String> {
    let what = match show {
        Show::Bars => "ヒストグラム",
        Show::Smooth => "滑らかな密度",
        Show::Stairs => "経験分布",
        Show::Box => "箱ひげ図",
        Show::Violin => "バイオリン図",
        Show::Rain => "点の雨",
        Show::Levels => "分位を比べる図",
    };
    let kind = format!("{what}（{}）", items.iter().map(Item::count).collect::<Vec<_>>().join("・"));
    if let Some(n) = &name {
        crate::expand::mark_def_line(n, Some(kind.clone()));
    }
    let mut s = Scene::new(kind);
    if row.draw {
        let mut items = items;
        // 1 つだけの行では、名前は段の札にだけ出す
        if items.len() == 1 && !show.lane() {
            items[0].name.clear();
        }
        draw(row, &mut s, show, &items, None)?;
    }
    Ok(Shaped::Scene(s))
}

/// 1 つ目の引数に集合を取れる命令か（解析器が見る）
pub(crate) fn takes_set(name: &str) -> bool {
    matches!(name, "quantile" | "median" | "ecdf" | "std" | "iqr" | "mean" | "var")
}

/// 行の文に、この機能の値の命令があるか
pub(super) fn has_value(source: &str) -> bool {
    ["{quantile}", "{median}", "{ecdf}", "{std}", "{iqr}"].iter().any(|n| source.contains(n))
}

/// 乱数の行の相手 1 つの名前（宣言・作った量の行なら左辺、ほかは式）
pub(super) fn row_name(source: &str) -> String {
    let left = source.split(['∼', '=']).next().unwrap_or(source);
    pretty(super::split_args(left).and_then(|v| v.into_iter().next().map(|a| a.text)).as_deref().unwrap_or(left))
}
