//! 測度の値・$\mu(A)$・$\int_A f\,d\mu$・外測度・容積・$L^p$ ノルム（文書 28 の 2.6・2.7・2.7a・RL2・RL5・RL7）。
//!
//! 命令の引数（解析器 `parser/notation.rs` が作る。**集合の引数は `Expr::Cond(Formula::Set(集合))`** で、[`set_of`] が取り出す）:
//!
//! | 届く文 | 命令 | 引数 |
//! |---|---|---|
//! | `mu([0,2]∪[3,4])`・`{lambda}(A)`・`m(A)`・`{count}(⦃1,2,5⦄)`・`{delta}_1(A)`・`P_(X)(A)`・`(mu×nu)(A×B)` | `measure` | 測度の式, 集合 |
//! | `mu^(∗)(A)`・`{mu}_(*)(A)` | `outermeasure`・`innermeasure` | 測度の名前, 集合 |
//! | `conj(J)(A)`・`{under_J}(A)`・`{outercontent}(A)`・`{innercontent}(A)` | `outercontent`・`innercontent` | 集合 |
//! | `abs(A)`（条件・区間で決めた集合）・`{length}(A)`・`{area}(A)`・`{volume}(A)` | `size`・`length`・`area`・`volume` | 集合 |
//! | `f_(*) mu`・`f_(*)(@restrict(…))`（`f_(*) mu(B)` は `measure` の測度の式） | `pushforward` | 写像の名前, 測度の式 |
//! | `@increment(t)(F(t))`（$dF(t)$・$d\lfloor x\rfloor$。`{mu_F}`・測度の行の `dF` も同じ測度） | `increment` | t, 式 |
//! | `@restrict(mu,A)`・`@pointmass(a)` | `restrict`・`pointmass` | 測度の式, 集合・点の式（組も） |
//! | `@lebint(集合; 測度; x)(f)` | `lebint` | x, 集合, 測度の式（`{dx}` は、$dx$ と書いた 1 次元の集合の上の積分）, f |
//! | `@lpnorm(f,p)`・`@lpnorm(f,p,{mu})`・`@lpnormon(f,p,集合)` | `lpnorm`・`lpnormon` | f, p（∞ は `Num(∞)`）, 測度の式・集合 |
//! | `@esssup(f)`・`@esssup(f,集合)` | `esssup`・`essinf` | f, 集合 |
//! | `{disc}(f)`・`D_(f)`（集合の位置） | [`named_set`] | 関数の名前 |
//!
//! # 中身のファイル（RL2）
//!
//! - `measure/sets.rs`: 集合を測れる形に読む（整数・有理数・無理数の組ごとの区間の並び、端の式）
//! - `measure/tail.rs`: 番号で並べた終わりの無い ⋃・⋂・上極限・下極限を、区間の和に
//! - `measure/mass.rs`: 測度の値 [`Measure`] と、集合の大きさ [`Mass`]（[`Meter`]）
//! - `measure/increment.rs`: 関数の増分で測る測度 $\mu_F$（文書 41 の CG1）
//! - `measure/selfsimilar.rs`: 自己相似な測度（カントール関数の増分・$\mu=\sum p_i(f_i)_*\mu$）
//! - `measure/capacity.rs`: 加法性を満たさない集合関数 $\nu(A)=\lambda(A)^2$ と、ショケ積分・上限と最小の積分（文書 41 の CG8）
//! - `measure/compare.rs`: $\nu\ll\mu$・$\nu\perp\mu$・密度 $\frac{d\nu}{d\mu}$・ルベーグ分解
//! - `measure/spikes.rs`: 1 次式でない $\delta(g(x))$ の積分
//! - `measure/read.rs`: 測度の書き方を読む（行 [`claim`] と、式の中の測度）
//! - `measure/draw.rs`: 絵
//!
//! # ほかの機能から引く入口（ルベーグ積分など）
//!
//! - [`measure_value`]: 測度の式（名前・$2\lambda+3\delta_1$・$f_*\mu$）を [`Measure`] に。部分は密度・点の重み・台（制限の集合）に分かれている
//! - [`measure_of`]: 測度と集合から、大きさ [`Mass`]（計算できる式・値・厳密か・知らせる文）
//! - [`size_of`]: 測度を決めないで、集合の長さ・面積・体積
//!
//! # 決まり
//!
//! - 測度の行の [`Claim`] は `marks` に `mu%measure`（`crate::parser::MEASURE`）を持つ。すると `mu(…)` の括弧がいつも集合になり、`∫_A f dμ`（A が
//!   名前・平面の集合のときの `{by_mu}` の印）が [`over_region`] へ来る
//! - 同じ名前のスライダー・定義があれば、いつもそちら（[`taken`]・`read.rs` の `held`）
//! - 逆像 `S=f^(-1)([1,4])`・上極限 `S=@limsup(n,∞) A_(n)` の行は [`claim`] が集合として引き受け、集合の位置では [`claimed_set`] が答える
//! - 厳密値の欄は、厳密値の道が [`exact_form`] で同じ値の式を受け取って答える
//! - テストは `core/tests/view_measure.rs`

mod capacity;
mod compare;
mod curve;
mod draw;
mod ends;
mod exprs;
mod flat;
mod increment;
mod jordan;
#[path = "lebesgue.rs"]
pub(crate) mod lebesgue;
mod mass;
mod read;
mod selfsimilar;
mod sets;
pub(crate) mod spikes;
pub(super) mod tail;

use super::{Claim, Known, Row, Shaped, Use};
use crate::eval::Params;
use crate::expand::{split_subscript, Expander, Val};
use crate::parser::{BinOp, Expr, Formula, SetE, Tok, MEASURE};
use crate::scene::Scene;
pub use mass::{Kind, Mass, Measure, Part};
pub(crate) use mass::Meter;
use read::Held;

/// 不連続点の集合 $D_f$ を運ぶ名前の頭（`SetE::Named("disc of f")`。空白があるので、書いた名前とぶつからない）
pub const DISCONTINUITIES: &str = "disc of ";
/// 集合を取る命令のある文の目印（全部の行で見るので、文字の並びだけで）
const COMMANDS: [&str; 18] =
    ["mu", "nu", "{lambda}", "{count}", "{delta}", "{length}", "{area}", "{volume}", "content}", "J)", "{under_J}", "abs(", "P_(", "m(", "m (", "_(*)", "(∗)", "@cdiff("];
/// 測度の行の種類
const LABEL: &str = "測度";
/// 集合の行の種類
const SET: &str = "集合";

/// 説明の文に出す数
fn short(v: f64) -> String {
    super::table::number_text(v)
}

// ---------------------------------------------------------------------------
// ほかの機能から引く入口
// ---------------------------------------------------------------------------

/// 式（名前・$2\lambda+3\delta_1$・$f_*\mu$・$\mu|_A$・$\mu\times\nu$）を測度の値に
pub(crate) fn measure_value(x: &mut Expander, e: &Expr) -> Result<Measure, String> {
    read::of_expr(x, e)
}

/// 式の、計算エンジンの文（書けなければ `None`）
pub(crate) fn engine_text(e: &Expr) -> Option<String> {
    exprs::engine(e)
}

/// 数の式の値
pub(crate) fn number(e: &Expr, params: &Params) -> Option<f64> {
    exprs::value(e, params)
}

/// 変数 `v` の値ごとの式の値（値の無い所は NaN）
pub(crate) fn numbers(e: &Expr, v: &str, xs: &[f64], params: &Params) -> Option<Vec<f64>> {
    exprs::values(e, v, xs, params)
}

/// 式の中のスライダーを、使ったものに数える。今の値では答えに出てこなくても（高さ 0 の段）、動かしたら計算し直すため
pub(crate) fn note_sliders(e: &Expr, params: &Params) {
    let mut vars = Vec::new();
    e.collect_vars(&mut vars);
    vars.retain(|v| params.contains_key(v));
    crate::expand::note_params(&vars);
}

/// 片側から近づけた極限の式（±∞ なら `Err(符号)`。式の形で求められなければ None）
pub(crate) fn side_limit(e: &Expr, v: &str, at: &Expr, right: bool, params: &Params) -> Option<Result<Expr, i32>> {
    exprs::limit_at(e, v, at, if right { 1 } else { -1 }, params)
}

/// 説明の文に出す数
pub(crate) fn shown_number(v: f64) -> String {
    short(v)
}

/// 集合の大きさ $\mu(A)$
pub(crate) fn measure_of(x: &mut Expander, m: &Measure, s: &SetE) -> Result<Mass, String> {
    Meter { x }.measure(m, s)
}

/// 集合の長さ・面積・体積（集合の次元に合わせる）
pub(crate) fn size_of(x: &mut Expander, s: &SetE) -> Result<Mass, String> {
    measure_of(x, &Measure::lebesgue(), s)
}

// ---------------------------------------------------------------------------
// 命令の値
// ---------------------------------------------------------------------------

/// 引数の集合
pub(crate) fn set_of(e: &Expr) -> Option<&SetE> {
    match e {
        Expr::Cond(f) => match &**f {
            Formula::Set(s) => Some(s),
            _ => None,
        },
        _ => None,
    }
}

/// 測度の式に同じ名前のスライダーがあれば、今までどおりの積（μ·[a, b]・μ·A）
fn taken(x: &mut Expander, args: &[Expr]) -> Option<Result<Val, String>> {
    let head = args.first()?;
    let mut vars = Vec::new();
    head.collect_vars(&mut vars);
    if !vars.iter().any(|v| x.params.contains_key(v)) || read::is_measure(x, head) {
        return None;
    }
    let right = match args.get(1).and_then(set_of)? {
        SetE::Interval { lo, hi, lo_open: false, hi_open: false } => Expr::list(vec![lo.clone(), hi.clone()]),
        SetE::Interval { lo, hi, lo_open: true, hi_open: true } => Expr::Tuple(vec![lo.clone(), hi.clone()]),
        SetE::Named(n) => Expr::Var(n.clone()),
        _ => return Some(Err(format!("{} はスライダーなので、集合の測度にできません（測度には、ほかの名前を使ってください）", vars.join("・")))),
    };
    Some(x.val(&Expr::Bin(BinOp::Mul, Box::new(head.clone()), Box::new(right))))
}

/// 個数が決まらないとき
const UNCOUNTED: &str = "集合の個数を決められません（要素を全部は並べられません）";

/// 条件に $e^x$・$\sin x$・$2^x$ のような、式では解けないことの多い関数があるか
fn unsolvable(s: &SetE) -> bool {
    use crate::functions::Func::*;
    let SetE::Builder { point: Expr::Var(v), cond } = s else { return false };
    let found = std::cell::Cell::new(false);
    cond.rewrite_exprs(&|e| {
        e.rewrite(&|x| {
            let hard = match x {
                Expr::Call(Exp | Ln | Log10 | Sin | Cos | Sinh | Cosh | Tanh | Atan, a) => a.iter().any(|a| a.uses_var(v)),
                Expr::Bin(crate::parser::BinOp::Pow, _, n) => n.uses_var(v),
                _ => false,
            };
            found.set(found.get() || hard);
            None
        });
        None
    });
    found.get()
}

/// 集合の条件・端に残った、値の決まっていない文字（定義の引数 `a(n)=|{k ∣ k ≤ n}|` の n など）
fn unsettled(s: &SetE, params: &Params) -> Option<String> {
    let mut vars = Vec::new();
    free_vars(&sets::opened(s, params), &mut vars);
    vars.into_iter().find(|v| !params.contains_key(v) && !crate::expand::is_defined(v))
}

/// 定義の引数の入った個数 $p(b)=2^{-2}\#\{v\in\{0,1\}^2\mid f(v)=b\}$（文書 32 の BA11）: b は値が決まっていないので、数えずに、
/// b によらない条件の範囲を渡る和 $\sum_{v\in\{0,1\}^2}[f(v)=b]$ にする。その範囲が有限の並びでなければ None
fn count_as_sum(x: &mut Expander, args: &[Expr]) -> Option<Result<Val, String>> {
    let [Expr::Var(m), set] = args else { return None };
    let SetE::Builder { point, cond } = set_of(set).filter(|_| m == "count")? else { return None };
    // 整数を動く文字は、引数で決まる端まで（ℕ の全部を渡る和にすると、途中で打ち切った数になる）
    if let Some(vars) = crate::bound::distinct_names(point) {
        let vars: Vec<String> = vars.into_iter().map(String::from).collect();
        if let Some((_, rest)) = super::set_of_sets::integer_conditions(cond, &vars) {
            // 引数・決まっていない文字か、グラフの座標 x（$y=\#\{k\in\mathbb N\mid k\le x\}$）。条件の中で範囲を決めた文字があれば、今までの道
            let mut free = Vec::new();
            rest.iter().for_each(|f| f.collect_vars(&mut free));
            let v = free.into_iter().find(|v| !vars.contains(v) && !x.params.contains_key(v) && !crate::expand::is_defined(v))?;
            // 値の決まっていない n・媒介変数 t だけの行は、数えられないと言う
            if !crate::expand::is_argument(&v) && !matches!(v.as_str(), "x" | "y" | "z") || rest.iter().any(|f| matches!(f, Formula::In(..))) {
                return None;
            }
            // 1 次でない端 #{k ∈ ℕ ∣ k² ≤ n} は、和の側が端を見つける
            let linear = ranged_count(cond, &vars, x.params);
            let whole = || Expr::Op { op: "sumset".into(), args: vec![point.clone(), Expr::Cond(cond.clone()), Expr::Num(1.0)] };
            let endless = |v: &Val| matches!(v, Val::S(e) if crate::pointwise::ranged::has_endless(e));
            return match x.val(&linear.clone().unwrap_or_else(whole)) {
                // 端の無い和は、途中で打ち切った数になるので使わない
                Ok(v) if endless(&v) => Some(Err(UNCOUNTED.into())),
                Ok(v) => Some(Ok(v)),
                Err(e) if linear.is_some() || e.contains("'#") => Some(Err(e)),
                // 引数の値を入れてから数え直す（`Expander::apply_by_substitution`）
                Err(_) if crate::expand::is_argument(&v) => Some(Err(format!("変数 '{v}' の値が決まらないので、集合の個数を決められません"))),
                Err(_) => None,
            };
        }
    }
    let v = unsettled(set_of(set)?, x.params)?;
    let Formula::And(parts) = &**cond else { return None };
    let (inner, outer): (Vec<Formula>, Vec<Formula>) = parts.iter().cloned().partition(|f| {
        let mut vars = Vec::new();
        f.collect_vars(&mut vars);
        vars.contains(&v)
    });
    if inner.is_empty() || outer.is_empty() {
        return None;
    }
    // 番号の範囲が有限個に決まるときだけ（#{k ∈ ℕ ∣ k² ≤ n} を、途中で打ち切った和にしない）。ほかは、引数の値を入れてから数える
    let range = SetE::Builder { point: point.clone(), cond: Box::new(Formula::And(outer.clone())) };
    let endless = |f: &Formula| matches!(f, Formula::In(_, s) if whole_numbers(s));
    if outer.iter().any(endless) {
        crate::views::set_size::elements(&range, x.params)?;
    }
    let cond = |list: Vec<Formula>| Expr::Cond(Box::new(Formula::And(list)));
    let case = |args: Vec<Expr>| Expr::Op { op: "case".into(), args };
    let one = Expr::Op { op: "cases".into(), args: vec![case(vec![Expr::Num(1.0), cond(inner)]), case(vec![Expr::Num(0.0)])] };
    x.val(&Expr::Op { op: "sumset".into(), args: vec![point.clone(), cond(outer), one] }).ok().map(Ok)
}

/// 引数の入った整数の点の個数 $\#\{k\in\mathbb N\mid k\le n,\ \gcd(k,n)=1\}$・$\#\{(x,y)\in\mathbb Z^2\mid x,y\ge0,\ 2x+5y\le n\}$ を、
/// 文字ごとに範囲を決めた 1 の和 $\sum_{0\le x\le n/2}\sum_{0\le y\le(n-2x)/5}1$ に。端の決まらない文字があれば None
fn ranged_count(cond: &Formula, vars: &[String], params: &Params) -> Option<Expr> {
    use crate::logic::Op;
    let (natural, rest) = super::set_of_sets::integer_conditions(cond, vars)?;
    let value = |n: &str| params.get(n).filter(|v| v.im == 0.0).map(|v| v.re);
    let mut list = Vec::new();
    for (v, _) in vars.iter().zip(&natural).filter(|x| *x.1) {
        list.extend(crate::integer_ranges::halves(&crate::diff::sub(Expr::Num(1.0), Expr::Var(v.clone())), Op::Le, vars, &|_| None));
    }
    let clauses = crate::logic::clauses(&Formula::And(rest.clone()), vars, &crate::expand::set_def).ok()?;
    let [lits] = clauses.as_slice() else { return None };
    for l in lits {
        list.extend(crate::integer_ranges::halves(&crate::diff::sub(l.l.clone(), l.r.clone()), l.op, vars, &value));
    }
    // 約数の個数 #{d ∈ ℕ ∣ d ∣ n} は、約数を動く和
    let divisor = |l: &crate::logic::Lit| matches!((&l.l, l.op, &l.r), (Expr::Call(crate::functions::Func::Mod, a), Op::Eq, Expr::Num(0.0)) if matches!((a.first(), a.get(1), vars), (Some(n), Some(Expr::Var(d)), [v]) if d == v && !n.uses_var(v)));
    let ranges = match crate::integer_ranges::nested(&list, vars) {
        Some(r) => r,
        None if natural == [true] && lits.iter().any(divisor) => vec![Formula::True],
        None => return None,
    };
    let mut out = Expr::Num(1.0);
    for (i, (v, range)) in vars.iter().zip(ranges).enumerate().rev() {
        let mut conds = vec![range];
        if i + 1 == vars.len() {
            conds.extend(rest.iter().cloned());
        }
        out = Expr::Op { op: "sumset".into(), args: vec![Expr::Var(v.clone()), Expr::Cond(Box::new(Formula::And(conds))), out] };
    }
    Some(out)
}

/// ℕ・ℤ か、それを因子に持つ直積か（終わりの無い番号の範囲）
fn whole_numbers(s: &SetE) -> bool {
    match s {
        SetE::Numbers(_) => true,
        SetE::Product(v) => v.iter().any(whole_numbers),
        _ => false,
    }
}

/// 集合の外から来る文字（内包の要素の名前は除く）
fn free_vars(s: &SetE, out: &mut Vec<String>) {
    match s {
        SetE::Builder { point, cond } => {
            let bound = crate::bound::names(point, cond, &crate::expand::is_slider);
            let mut all = Vec::new();
            point.collect_vars(&mut all);
            cond.collect_vars(&mut all);
            out.extend(all.into_iter().filter(|v| !bound.contains(v)));
        }
        SetE::Union(a, b) | SetE::Inter(a, b) | SetE::Diff(a, b) | SetE::SymDiff(a, b) => {
            free_vars(a, out);
            free_vars(b, out);
        }
        SetE::Product(v) => v.iter().for_each(|a| free_vars(a, out)),
        SetE::Finite(v) => v.iter().for_each(|e| e.collect_vars(out)),
        SetE::Interval { lo, hi, .. } => [lo, hi].into_iter().for_each(|e| e.collect_vars(out)),
        _ => {}
    }
}

/// 平面・空間の点で、等式が座標の数だけある集合 {(x, y) ∣ x² + y² = 1, y = x}（ふつうは離れた点）か
fn crossed(s: &SetE, params: &Params) -> bool {
    let s = sets::resolved(s, params);
    let SetE::Builder { point: Expr::Tuple(p), cond } = super::set_size::merged(&s, 0).unwrap_or(s) else { return false };
    let mut parts = Vec::new();
    crate::relation::conjuncts(&cond, &mut parts);
    let equal = |f: &Formula| matches!(f, Formula::Chain(c) if c.rels == [crate::parser::Rel::Eq]);
    p.iter().all(|e| matches!(e, Expr::Var(_))) && parts.iter().filter(|f| equal(f)).count() >= p.len()
}

/// 命令の計算（値の欄・厳密値の欄・絵の行が同じものを使う）
fn mass(x: &mut Expander, op: &str, args: &[Expr]) -> Result<Mass, String> {
    // 次元の高い、とびとびの成分のある直積の部分集合は、点を並べずに数える
    let counts = matches!((op, args.first()), ("measure", Some(Expr::Var(m))) if m == "count") || op == "size";
    if let Some(n) = args.last().and_then(set_of).filter(|_| counts).and_then(super::product_sets::whole_product) {
        let (value, expr) = n?;
        return Ok(Mass { expr, value, exact: true, notes: vec!["有限集合なので、個数".into()] });
    }
    if let Some(n) = args.last().and_then(set_of).filter(|_| counts).and_then(super::product_sets::count) {
        let n = n?;
        let note = if n.is_infinite() { "点が無限個あるので、個数は ∞" } else { "有限集合なので、個数" };
        return Ok(Mass { expr: Expr::Num(n), value: n, exact: true, notes: vec![note.into()] });
    }
    let set = super::set_size::lettered(super::terms::open(lebesgue::named(args.last().and_then(set_of).ok_or("内部エラー: 集合の引数の形")?)));
    // 複素数の集合 |{z ∈ ℂ ∣ z⁵ = 1}| は、平面の点の集合（式の中の集合は、読んだときには直していない）
    let set = super::complex_sets::lift_set(&set).unwrap_or(set);
    let measured = |x: &mut Expander, dim: Option<usize>, what: &str| -> Result<Mass, String> {
        let k = Meter { x }.arity(&set)?;
        match dim {
            Some(d) if k != 0 && k != d => Err(format!("{what} は、{}の集合に使ってください", ["", "数直線", "平面", "空間"][d])),
            _ => size_of(x, &set),
        }
    };
    match op {
        "measure" | "outermeasure" | "innermeasure" => {
            if let Some(m) = capacity::value(x, &args[0], &set) {
                return if op == "measure" { m } else { Err(capacity::not_a_measure(&expr_text(&args[0]).unwrap_or_default())) };
            }
            let m = measure_value(x, &args[0])?;
            // 式に直せない集合の、定義の引数 μ([0,t] ∪ [2,3]) の t は、値を入れてから
            // 解けない方程式の解は、漏れなく数えられれば、その個数
            let whole = if counts && unsolvable(&set) && unsettled(&set, x.params).is_none() { super::set_size::counted(&set, x.params) } else { None };
            let whole = whole.map(|v| Mass { expr: Expr::Num(v.len() as f64), value: v.len() as f64, exact: true, notes: vec!["範囲を細かく分けて、解を漏れなく数えました".into()] });
            let mut out = whole.map_or_else(|| measure_of(x, &m, &set), Ok).map_err(|e| match unsettled(&set, x.params).filter(|_| e.starts_with(sets::UNKNOWN)) {
                Some(v) => format!("変数 '{v}' の値が決まらないので、集合の測度を決められません"),
                None => e,
            })?;
            // 決まっていない文字 a のある {t ∣ t² = a} を形だけ解いて（±√a）、a によらない「2 個」と答えない
            if let Some(v) = unsettled(&set, x.params).filter(|v| matches!(&args[0], Expr::Var(n) if n == "count") && !out.expr.uses_var(v)) {
                // 外の集合 {a ∣ #{…} = 2} の文字は、内側の名前になっている
                return Err(if v.starts_with("#pt") {
                    "中の集合の個数が、外の文字の値でどう変わるかを決められません".into()
                } else {
                    format!("変数 '{v}' の値が決まらないので、集合の個数を決められません")
                });
            }
            if let Some(name) = &m.assumed {
                let what = ["大きさ", "長さ", "面積", "体積"][Meter { x }.arity(&set)?.min(3)];
                out.notes.insert(0, format!("{what}で測りました（{name} を決めていないとき）"));
            }
            if op != "measure" {
                out.notes.push(if out.notes.iter().any(|n| n.contains("可算")) {
                    "長さの合計がいくらでも小さい、可算個の区間で覆えます".into()
                } else {
                    "測れる集合なので、外測度・内測度・測度は同じです".into()
                });
            }
            Ok(out)
        }
        "outercontent" | "innercontent" => {
            let own = Meter { x }.content(&set, op == "outercontent")?;
            let other = Meter { x }.content(&set, op != "outercontent");
            let mut out = own;
            if let Ok(other) = other {
                let (o, i) = if op == "outercontent" { (out.value, other.value) } else { (other.value, out.value) };
                if (o - i).abs() <= 1e-9 * (1.0 + o.abs()) || (o.is_infinite() && i.is_infinite()) {
                    if o.is_finite() {
                        out.notes.push("外容積と内容積が等しいので、容積のある集合です".into());
                    }
                } else {
                    // 可算個で覆う外測度との違いを 1 行で
                    let cover = size_of(x, &set).map(|m| format!("。可算個の区間で覆ってよい外測度は {}", short(m.value))).unwrap_or_default();
                    out.notes.push(format!("有限個の区間では、外から {}・内から {} までしか詰まりません{cover}", short(o), short(i)));
                }
            }
            Ok(out)
        }
        // 凸包の周の長さ length(∂hull(P))（文書 25 の FV12）
        "length" => match &set {
            SetE::Boundary(b) => match super::data::plane::hull_length(b) {
                Some(v) => Ok(Mass { expr: Expr::Num(v), value: v, exact: false, notes: vec!["凸包の周の長さ".into()] }),
                None => measured(x, Some(1), "length"),
            },
            // 平面・空間の曲線の集合（文書 33 の TI10）
            _ => match curve::length(x, &sets::opened(&set, x.params)) {
                Some(m) => m,
                // 等式で書いた平面の曲線 {(x, y) ∣ x² + y² = 1} は、弧の長さの積分で
                None if Meter { x }.arity(&set) == Ok(2) => {
                    let point = sets::point_of(&["x", "y"]);
                    let on = Expr::Cond(Box::new(Formula::In(point.clone(), set.clone())));
                    let ds = Expr::Op { op: "mode:d_s".into(), args: Vec::new() };
                    let whole = Expr::Op { op: "intset".into(), args: vec![point, on, ds, Expr::Num(1.0)] };
                    match (Meter { x }).mass(whole, true) {
                        Ok(m) => Ok(m.noted("曲線の長さ（∫ ds）")),
                        Err(_) => measured(x, Some(1), "length"),
                    }
                }
                None => measured(x, Some(1), "length"),
            },
        },
        "area" => measured(x, Some(2), "area"),
        "volume" => measured(x, Some(3), "volume"),
        _ => {
            // |A|: 有限集合なら個数、ほかは長さ・面積・体積
            let count = |n: f64, note: &str| Mass { expr: Expr::Num(n), value: n, exact: true, notes: vec![note.into()] };

            // 値の決まっていない文字のある条件は、どの要素も当てはまらず 0 個と数えてしまうので、数えない
            if let Some(v) = unsettled(&set, x.params).filter(|_| sets::Sets::new(x.params).countable(&set)) {
                return Err(format!("変数 '{v}' の値が決まらないので、集合の個数を決められません"));
            }
            // 条件で決めた集合 {(a,b) ∈ F×F ∣ a+b = 4} も、有限個に決まれば個数（面積 0 とは答えない）
            if let Some(n) = super::set_of_sets::polygon_count(&set).or_else(|| super::set_of_sets::finite_count(&set)) {
                return Ok(count(n, "有限集合なので、個数"));
            }
            // 整数の点の集合は、いつも個数（無限個なら ∞）
            if let Some(n) = super::set_of_sets::whole_count(&set).filter(|_| unsettled(&set, x.params).is_none()) {
                let n = n?;
                return Ok(count(n, if n.is_infinite() { "整数の点が無限個あるので、個数は ∞" } else { "有限集合なので、個数" }));
            }
            if crate::relation::enumerate(&sets::opened(&set, x.params), x.params).is_some() {
                let mut m = measure_of(x, &Measure::of(Kind::Count, 0), &set)?;
                m.notes.push("有限集合なので、個数".into());
                return Ok(m);
            }
            // 複素数の有限集合 {z ∈ G ∣ z² = 1}・{z ∣ z⁴ = 1} ∩ ℝ
            if let Some(n) = args.last().and_then(set_of).and_then(super::complex_sets::counted::count) {
                return Ok(count(n as f64, "有限集合なので、個数"));
            }
            // 数えられる集合（長さ・面積は 0）の要素を並べられないとき: 長さ 0 とは答えない
            let sets = sets::Sets::new(x.params);
            if sets.countable(&set) || sets.discrete(&set) || crossed(&set, x.params) {
                if let Some(v) = unsettled(&set, x.params) {
                    return Err(format!("変数 '{v}' の値が決まらないので、集合の個数を決められません"));
                }
                return match measure_of(x, &Measure::of(Kind::Count, 0), &set) {
                    Ok(m) if m.value.is_infinite() => Ok(count(m.value, "要素が無限個あるので、個数は ∞")),
                    Ok(m) => Ok(m.noted("有限集合なので、個数")),
                    // 整数の番号を動かして、有限個と示せる集合（斜めの格子 $\{a+b\omega\mid\lvert a+b\omega\rvert\le2\}$）
                    Err(_) => match &sets::resolved(&set, x.params) {
                        SetE::Builder { point, cond } => match crate::set_image::finite_elements(point, cond, x.params) {
                            Some(all) => Ok(count(all.len() as f64, "有限集合なので、個数")),
                            None => Err(UNCOUNTED.into()),
                        },
                        _ => Err(UNCOUNTED.into()),
                    },
                };
            }
            // 定義の引数の入った端（|[0,a]∪[3,4]| の a）は、引数の値を入れてから
            let m = measured(x, None, "|A|").map_err(|e| match unsettled(&set, x.params) {
                Some(v) => format!("変数 '{v}' の値が決まらないので、集合の大きさを決められません"),
                None => e,
            })?;
            // 面積 0（円・線分・1 点）は、「有限個と分からない」であって、大きさ 0 ではない
            if m.value != 0.0 {
                return Ok(m);
            }
            let dims = Meter { x }.arity(&set)?;
            match flat::size(&set, dims, x.params) {
                flat::Size::Points(0) => Ok(m.noted("空集合")),
                flat::Size::Points(n) => Ok(count(n as f64, "有限集合なので、個数")),
                flat::Size::Unknown(why) => Err(why),
            }
        }
    }
}

/// 高さの動く集合 $\{f>t\}$ の大きさを $t$ の式にする（`lebesgue/layers.rs`）。ほかの集合・外測度などは `None`
fn moving(x: &mut Expander, op: &str, args: &[Expr]) -> Option<Result<Expr, String>> {
    if !matches!(op, "measure" | "length" | "size") {
        return None;
    }
    let set = args.last().and_then(set_of)?;
    if let Some(e) = args.first().filter(|_| op == "measure").and_then(|m| capacity::moving(x, m, set)) {
        return Some(e);
    }
    // 数えられる集合の |A| は、長さの式でなく個数。並べられる集合なら、高さごとの段。#A も同じ
    let counted = op == "measure" && matches!(args.first(), Some(Expr::Var(m)) if m == "count");
    if (op == "size" || counted) && (sets::Sets::new(x.params).countable(set) || lebesgue::layers::read(x, set).is_some_and(|l| capacity::scattered(x, &l.on))) {
        // 並べられなければ断る（決まっていない文字のまま数えて、0 個と答えない）。文字の名前を言うのは、定義の引数（#0）なら、値を入れてから求め直すため
        let level = lebesgue::layers::read(x, set)?;
        return Some(lebesgue::layers::moving(x, &Measure::of(Kind::Count, 0), set)?.map_err(|e| {
            let mut vars = Vec::new();
            level.c.collect_vars(&mut vars);
            match vars.into_iter().find(|v| !x.params.contains_key(v) && !crate::expand::is_defined(v)) {
                Some(v) => format!("変数 '{v}' の値が決まらないので、集合の個数を決められません"),
                None => e,
            }
        }));
    }
    let m = if op == "measure" { measure_value(x, &args[0]).ok()? } else { Measure::lebesgue() };
    // 端の動く区間 [0, t] と、その交わり。|[0, t]| は t = 0 で 1 点（個数 1）なので、値を入れてから
    let e = lebesgue::layers::moving(x, &m, set).or_else(|| {
        let set = lebesgue::layers::lined(x, set).filter(|_| op != "size")?;
        lebesgue::layers::moving(x, &m, &set)
    })?;
    if let Some(name) = &m.assumed {
        crate::expand::add_note(&format!("長さで測りました（{name} を決めていないとき）"));
    }
    Some(e)
}

/// 命令の値を式の値にする
fn command(x: &mut Expander, op: &str, args: &[Expr]) -> Result<Val, String> {
    if let Some(e) = moving(x, op, args) {
        return e.map(Val::S);
    }
    let m = match mass(x, op, args) {
        // 1/0 と同じ、値の無い所（数列・関数の途中の点なら、そこだけ描かない）
        Err(e) if e.contains(sets::NO_END) => return Ok(Val::S(Expr::Num(f64::NAN))),
        m => m?,
    };
    m.notes.iter().for_each(|n| crate::expand::add_note(n));
    if !m.exact {
        crate::expand::mark_numeric();
    }
    if m.value.is_infinite() {
        return Ok(Val::S(Expr::Num(m.value)));
    }
    x.val(&m.expr)
}

/// 厳密値の道に渡す、命令の値の式。命令でなければ None、数値でしか決まらなければ理由
pub(crate) fn exact_form(op: &str, args: &[Expr], params: &Params) -> Option<Result<Expr, String>> {
    let own = matches!(op, "measure" | "outermeasure" | "innermeasure" | "outercontent" | "innercontent" | "length" | "area" | "volume" | "size");
    let defs = crate::expand::current_defs();
    let mut x = Expander::new(&defs, params);
    // 集合の直径・距離（文書 36 の RG4）
    if let Some(e) = super::setmath::extent::exact_form(&mut x, op, args) {
        return Some(e);
    }
    if op == "rnd" {
        return compare::exact_form(&mut x, args);
    }
    if op == "lebint" {
        if let Some(e) = lebesgue::spread_out(&mut x, args) {
            return Some(e);
        }
        if let Some(e) = capacity::lettered(&mut x, args) {
            return Some(e);
        }
    }
    if !own {
        return lebesgue::exact_form(&mut x, op, args).map(ready);
    }
    if taken(&mut x, args).is_some() {
        return None;
    }
    if let Some(e) = moving(&mut x, op, args) {
        return Some(e);
    }
    Some(ready(mass(&mut x, op, args)))
}

/// 厳密値の道に渡せる大きさの式
fn ready(m: Result<Mass, String>) -> Result<Expr, String> {
    match m? {
        m if m.value.is_infinite() => Err("値が ∞ です".into()),
        m if !m.exact => Err("集合の端か、和が数値でしか決まりません".into()),
        m => Ok(m.expr),
    }
}

/// $\mu(A)$
pub(crate) fn measure(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    if let Some(v) = count_as_sum(x, args) {
        return v;
    }
    taken(x, args).unwrap_or_else(|| command(x, "measure", args))
}

/// 外測度 $\mu^*(A)$
pub(crate) fn outermeasure(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    command(x, "outermeasure", args)
}

/// 内測度 $\mu_*(A)$
pub(crate) fn innermeasure(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    command(x, "innermeasure", args)
}

/// ジョルダン外容積
pub(crate) fn outercontent(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    command(x, "outercontent", args)
}

/// ジョルダン内容積
pub(crate) fn innercontent(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    command(x, "innercontent", args)
}

/// $|A|$（有限集合なら個数、ほかは長さ・面積・体積）
pub(crate) fn size(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    match command(x, "size", args) {
        // 定義の行 f(n) = |{k ∈ ℤ ∣ 1 ≤ k ≤ n, …}| は、#{…} と同じく、引数の入った範囲の和に
        Err(e) if !e.contains("'#") => {
            let integers = |s: &Expr| matches!(set_of(s), Some(SetE::Builder { point, cond }) if crate::bound::distinct_names(point).is_some_and(|v| super::set_of_sets::integer_conditions(cond, &v.into_iter().map(String::from).collect::<Vec<_>>()).is_some()));
            let count = args.last().filter(|s| integers(s)).and_then(|set| count_as_sum(x, &[Expr::Var("count".into()), set.clone()]));
            count.unwrap_or(Err(e))
        }
        r => r,
    }
}

/// 長さ
pub(crate) fn length(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    command(x, "length", args)
}

/// 面積
pub(crate) fn area(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    command(x, "area", args)
}

/// 体積
pub(crate) fn volume(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    command(x, "volume", args)
}

/// 測度の式を、数の式の中で使ったとき
const NOT_A_NUMBER: &str = "測度は数ではありません。μ([0, 1]) のように、集合を入れて使ってください";

/// 写した測度 $f_*\mu$（値にならない。測度の行の中で使う）
pub(crate) fn pushforward(_: &mut Expander, _: &[Expr]) -> Result<Val, String> {
    Err(NOT_A_NUMBER.into())
}

/// 制限 $\mu|_A$
pub(crate) fn restrict(_: &mut Expander, _: &[Expr]) -> Result<Val, String> {
    Err(NOT_A_NUMBER.into())
}

/// 全変動・正の部分・負の部分の測度 $\lvert\nu\rvert$・$\nu^\pm$
pub(crate) fn jordan(_: &mut Expander, _: &[Expr]) -> Result<Val, String> {
    Err(NOT_A_NUMBER.into())
}

/// 増分の測度 $dF$（値にならない。積分・測度の行の中で使う）
pub(crate) fn increment(_: &mut Expander, _: &[Expr]) -> Result<Val, String> {
    Err(NOT_A_NUMBER.into())
}

pub(crate) use compare::{relates, rnd};

/// 点の重み $\delta_a$
pub(crate) fn pointmass(_: &mut Expander, _: &[Expr]) -> Result<Val, String> {
    Err(NOT_A_NUMBER.into())
}

/// $\int_A f\,d\mu$（計算は `lebesgue.rs`）
pub(crate) fn lebint(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    // 端が文字の、足し算でない積分
    if let Some(e) = capacity::lettered(x, args) {
        return e.and_then(|e| x.scalar(&e)).map(Val::S);
    }
    lebesgue::lebint(x, args)
}

/// くり返しの積分 `@lebint(…)(@lebint(…)…)` の、今までの積分と点の値の和の式（`limits_state/eval.rs` から）
pub(crate) fn lowered(v: &str, args: &[Expr], body: &Expr, params: &Params) -> Option<Expr> {
    if let Some(e) = lebesgue::iterated::lowered(v, args, body, params) {
        return Some(e);
    }
    // 直積測度などの、値の式がちょうど決まる積分（発散・数値だけのものは、今までの答えのまま）
    let [set, m] = args else { return None };
    if matches!(m, Expr::Var(m) if m == "dx") {
        return None;
    }
    exact_form("lebint", &[Expr::Var(v.into()), set.clone(), m.clone(), body.clone()], params)?.ok()
}

/// 測度 μ を決めた図の、平面の集合・名前の集合の上の $\int_A f\,d\mu$。`args` は `@intset` の引数（[変数の組, 条件…, 印 `mode:…`…, 中身]。
/// 印 `mode:by_mu` の名前が測度）
pub(crate) fn over_region(x: &mut Expander, args: &[Expr]) -> Result<Expr, String> {
    lebesgue::over_region(x, args)
}

/// ノルム・本質的な上限の値
fn essential(x: &mut Expander, op: &str, args: &[Expr]) -> Result<Val, String> {
    let m = lebesgue::norms::mass(x, op, args)?;
    lebesgue::told(x, m)
}

/// $\int_a^bf\,dg$ の、g の中のカントール関数の分の値と、残りの g（変数 `v` の式）。カントール関数が無ければ `None`（`darboux.rs` から）
pub(crate) fn singular_increment(x: &mut Expander, f: &Expr, g: &Expr, v: &str, ends: [&Expr; 2]) -> Option<Result<(Mass, Expr), String>> {
    let open = |x: &mut Expander, e: &Expr| x.scalar(&if v == "x" { e.clone() } else { exprs::put(e, v, &exprs::var("x")) });
    let name = if let Expr::Apply { name, .. } = g { name.clone() } else { "積む側の関数".into() };
    let g = crate::expand::isolated(|| crate::diff::exactly(|| open(x, g))).ok().filter(selfsimilar::uses_cantor)?;
    let go = |x: &mut Expander| -> Result<(Mass, Expr), String> {
        let (parts, rest) = selfsimilar::of_body(x, &g, &name)?.ok_or("内部エラー: カントール関数の増分")?;
        let f = open(x, f)?;
        let on = SetE::closed(ends[0].clone(), ends[1].clone());
        let mass = lebesgue::Ask::of(x, &f, "x", &on, Measure { parts, assumed: None })?.value(x)?;
        Ok((mass, if v == "x" { rest } else { exprs::put(&rest, "x", &exprs::var(v)) }))
    };
    Some(go(x))
}

/// $\lVert f\rVert_p$・$\lVert f\rVert_{L^p(\mu)}$
pub(crate) fn lpnorm(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    // 行列のノルム ‖A‖_1・‖A‖_2・‖A‖_∞・‖A‖_F（文書 33 の TS3）
    if let Some(v) = super::subspaces::values::matrix_norm(x, args)? {
        return Ok(v);
    }
    // 点の p ノルム ‖(x, y)‖_p（文書 26 の SN18）
    if let Some(v) = super::setmath::point_norm(x, args)? {
        return Ok(v);
    }
    essential(x, "lpnorm", args)
}

/// $\lVert f\rVert_{L^p(A)}$
pub(crate) fn lpnormon(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    essential(x, "lpnormon", args)
}

/// 本質的な上限
pub(crate) fn esssup(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    essential(x, "esssup", args)
}

/// 本質的な下限
pub(crate) fn essinf(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    essential(x, "essinf", args)
}

// ---------------------------------------------------------------------------
// 集合の行（逆像・上極限）と、番号つきの集合
// ---------------------------------------------------------------------------

/// 名前で運ぶ集合（[`crate::expand::set_def`] から）: 不連続点の集合。決められなければ `None`（使う所が「決められません」と言う）
pub(crate) fn named_set(name: &str) -> Option<SetE> {
    // 点の並びの凸包 hull(P)（文書 25 の FV12）
    if let Some(s) = super::data::plane::hull_set(name) {
        return Some(s);
    }
    lebesgue::almost::discontinuities(name.strip_prefix(DISCONTINUITIES)?).ok()
}

/// 文が、今まで行として読めなかった集合（逆像・上極限・下極限）を使っているか
fn new_set(text: &str) -> bool {
    // 関係の閉包だけの行 R^(∗)・R^(+)
    let closure = || crate::relation::closure::base(text).is_some_and(|n| crate::relation::closure::is_relation(&super::unwritten(n)));
    text.contains("@limsup(") || text.contains("@liminf(") || text.contains("@limset(") || text.contains("^(-1)(") || text.contains("^(-1)[") || text.contains("{hull}") || closure()
}

/// 上極限・下極限の入る文が、数の式か: 前後に集合の記号の無い式の中にあるか、中身が関数・数で始まる
fn numeric_limit(text: &str) -> bool {
    use crate::parser::Tok;
    let set_sign = |c: char| matches!(c, '∪' | '∩' | '∖' | '△' | '⦃' | '[');
    let Some(at) = text.find("@limsup(").or_else(|| text.find("@liminf(")) else { return false };
    if text.contains(set_sign) {
        return false;
    }
    let Ok(toks) = crate::parser::tokenize(&text[at..]) else { return false };
    let Some(mut k) = toks.iter().position(|t| t.tok == Tok::RParen).map(|k| k + 1) else { return false };
    // (−1)^n・(1/n) の括弧は中を見る。区間 (−1, 1/n) は、括弧の中の一番外にカンマがある
    while toks.get(k).is_some_and(|t| t.tok == Tok::LParen) {
        let mut depth = 0;
        for t in &toks[k..] {
            match t.tok {
                Tok::LParen => depth += 1,
                Tok::RParen => depth -= 1,
                Tok::Comma if depth == 1 => return false,
                _ => {}
            }
            if depth == 0 {
                break;
            }
        }
        k += 1;
    }
    let number = matches!(toks.get(k).map(|t| &t.tok), Some(Tok::Func(_) | Tok::Num(_) | Tok::Minus | Tok::Const(_)));
    number || text[..at].contains('/')
}

/// 関係・論理の記号が括弧の外に無いか（集合だけの文か）
pub(super) fn alone(text: &str) -> bool {
    let mut depth = 0i32;
    text.chars().all(|c| {
        match c {
            '(' | '[' | '⟦' | '⦃' => depth += 1,
            ')' | ']' | '⟧' | '⦄' => depth -= 1,
            _ => {}
        }
        depth != 0 || !matches!(c, '=' | '<' | '>' | '≤' | '≥' | '≠' | '∈' | '∉' | '∋' | '⊆' | '⊂' | '⊇' | '⊃' | '⊊' | '⊋' | '⊄' | '⊈' | '⊅' | '⊉' | '∧' | '∨' | '¬' | '⇒' | '⇔' | '⇐' | '∼' | ';' | ',' | '+' | '*' | '/')
    })
}

/// 文の中の逆像 `f^(-1)(…)`・`f^(-1)[…]` の、写像の名前
fn inverted(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for (k, _) in text.match_indices("^(-1)") {
        if text[k + 5..].starts_with(['(', '[']) {
            let head: Vec<char> = text[..k].trim_end().chars().rev().take_while(|c| c.is_alphanumeric() || matches!(c, '_' | '{' | '}')).collect();
            out.push(super::unwritten(&head.into_iter().rev().collect::<String>()));
        }
    }
    out
}

/// 引き受けた集合の行の右辺の文
struct SetText(String);

/// 集合の行 `B=F_2` を引き受けるときの中身（族の 1 つを使う行。`families.rs`）
pub(super) fn set_data(right: &str) -> std::rc::Rc<dyn std::any::Any> {
    std::rc::Rc::new(SetText(right.into()))
}

/// 引き受けた集合の行の右辺
pub(super) fn text_of(c: &Claim) -> Option<String> {
    c.data.as_ref()?.downcast_ref::<SetText>().map(|t| t.0.clone())
}

/// 区間を使った集合の書き方 `[0,1]∪[2,3]`・`[0,1]∖ℚ`・`(0,1]`・`B∪C`（C は行 `C=[2,3]`）か。どれも今までは誤りだった
fn of_intervals(right: &str, known: &Known) -> bool {
    let half = |t: &str| t.starts_with('(') && t.ends_with(']') || t.starts_with('[') && t.ends_with(')') && !t.contains(['∪', '∩', '∖', '△']);
    if !right.contains(['∪', '∩', '∖', '△']) && !half(right) {
        return false;
    }
    fn uses(s: &SetE, known: &Known) -> bool {
        match s {
            SetE::Interval { .. } => true,
            SetE::Named(n) => known.lines.iter().any(|l| l.split_once('=').is_some_and(|(h, r)| crate::expand::set_def_name(h) == *n && r.trim().starts_with('[') && r.trim().ends_with(']') && !r.contains(['∪', '∩', '∖', '△']))),
            SetE::Union(a, b) | SetE::Inter(a, b) | SetE::Diff(a, b) | SetE::SymDiff(a, b) => uses(a, known) || uses(b, known),
            SetE::Complement(a) => uses(a, known),
            _ => false,
        }
    }
    crate::parser::parse_set(right, &[]).is_ok_and(|s| uses(&s, known))
}

/// 集合の行 `S=f^(-1)([1,4])`・`S=@limsup(n,∞) A_(n)`・`A=[0,1]∪[2,3]` の名前と右辺
fn set_line<'l>(line: &'l str, known: &Known) -> Option<(String, &'l str)> {
    let (left, right) = line.split_once('=')?;
    let right = right.trim();
    // 1/limsup …・limsup |a_n|^{1/n} は数（文書 33 の TS4）
    if numeric_limit(right) {
        return None;
    }
    // 関係の閉包 T=R^(∗)・T=R^(+)（R は、ほかの行で決めた組の集合か ⇔ の関係）
    if let Some(base) = crate::relation::closure::base(right) {
        let pairs = |l: &&str| match l.split_once('=') {
            Some((h, r)) if h.trim() == base => r.contains("⦃") && r.contains("(") && r.contains(","),
            _ => crate::parser::relation_head(l).is_some_and(|h| h.0 == super::unwritten(base)),
        };
        let name = crate::expand::set_def_name(left);
        let fresh = crate::expand::definable(&name) && !known.params.contains_key(&name) && name.chars().all(char::is_alphanumeric);
        return (fresh && name != super::unwritten(base) && known.lines.iter().any(pairs)).then_some((name, right));
    }
    if !new_set(right) && !of_intervals(right, known) || !alone(right) || right.contains("{hull}") && super::data::plane::taken(known.lines) {
        return None;
    }
    // 集合の計算 `C={hull}(P)-D` は `setmath.rs` が読む
    if right.contains("{hull}") && crate::parser::parse_set(right, &[]).is_err() {
        return None;
    }
    let name = crate::expand::set_def_name(left);
    let fresh = |n: &str| crate::expand::definable(n) && !known.params.contains_key(n);
    if !crate::expand::set_name_form(&name) || !fresh(&name) {
        return None;
    }
    // 関係・有限の写像 f の逆像 f^(-1)[{1}] は、今までの道が読む。ここは、関数 f(x) = … の逆像だけ
    let function = |n: &String| {
        known.lines.iter().any(|l| {
            let left = l.split_once('=').map_or("", |(l, _)| l.trim());
            left.ends_with(')') && left.split_once('(').is_some_and(|(h, _)| !h.ends_with('_') && super::unwritten(h) == *n)
        })
    };
    if !inverted(right).iter().all(function) {
        return None;
    }
    // 逆関数の値 a = f^(-1)(b) と読める行は、今までの道
    if !right.contains("@lim") {
        let inside = right.split_once("^(-1)(").map(|(_, r)| r.trim_end().trim_end_matches(')').trim());
        let one = inside.is_some_and(|t| t.chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '{' | '}')));
        if one && !inside.is_some_and(|t| fresh(&crate::expand::set_def_name(t)) && t.chars().any(char::is_alphabetic)) {
            return None;
        }
    }
    let toks = crate::parser::tokenize(right).ok()?;
    // 番号つきの集合 A_(n) は、定義の表ができてから読める
    let read = right.contains("@lim") || crate::parser::parse_set(right, &[]).is_ok();
    (read && !toks.iter().any(|t| matches!(&t.tok, Tok::Var(v) if *v == name))).then_some((name, right))
}

/// 加法性を満たさない集合関数の行 $\nu(A)=\lambda(A)^2$ か（文書 41 の CG8。`lines` は式の一覧の行の全部）
pub(crate) fn set_function_line<S: AsRef<str>>(line: &str, lines: &[S], params: &Params) -> bool {
    if !line.contains(')') {
        return false;
    }
    let lines: Vec<&str> = lines.iter().map(AsRef::as_ref).collect();
    capacity::held(line, &Known { claims: &super::Claims::default(), params, lines: &lines }).is_some()
}

/// 測度の行・集合の行を引き受ける
pub fn claim(line: &str, known: &Known) -> Option<Claim> {
    if let Some((name, held)) = capacity::held(line, known) {
        let mut c = Claim::new(capacity::LABEL, line, &[&name]);
        c.marks = vec![format!("{name}{MEASURE}")];
        c.data = Some(std::rc::Rc::new(held));
        c.value = Some(capacity::no_value);
        return Some(c);
    }
    if let Some((name, held)) = read::held(line, known) {
        let mut c = Claim::new(LABEL, line, &[&name]);
        c.marks = vec![format!("{name}{MEASURE}")];
        c.data = Some(std::rc::Rc::new(held));
        c.value = Some(not_a_number);
        return Some(c);
    }
    let (name, right) = set_line(line, known)?;
    let mut c = Claim::new(SET, line, &[&name]);
    c.data = Some(std::rc::Rc::new(SetText(right.into())));
    Some(c)
}

fn not_a_number(_: &mut Expander, _: &Claim, _: &Use) -> Result<Option<Val>, String> {
    Err(NOT_A_NUMBER.into())
}

/// 引き受けた集合の行の集合（[`crate::expand::set_def`]・[`crate::expand::is_set_name`] から。使ったと数えるのは呼ぶ側）
pub(crate) fn claimed_set(claims: &super::Claims, name: &str, params: &Params) -> Option<SetE> {
    let text = |n: &str| claims.get(n).and_then(|c| c.data.as_ref()).and_then(|d| d.downcast_ref::<SetText>()).map(|t| t.0.clone());
    let first = text(name)?;
    // 番号・点ごとの集合を通って自分に戻る定義（文書 26 の SN16）
    if let Some(e) = super::families::looped(name, name) {
        return Some(crate::expand::cycles::broken(&e));
    }
    // ほかの集合の行を通って自分に戻る定義は、たどらない
    let mut seen = vec![name.to_string()];
    let mut todo = vec![first.clone()];
    while let Some(t) = todo.pop() {
        for t in crate::parser::tokenize(&t).ok()? {
            let Tok::Var(v) = t.tok else { continue };
            if v == name {
                return None;
            }
            if !seen.contains(&v) {
                todo.extend(text(&v));
                seen.push(v);
            }
        }
    }
    let s = lebesgue::named(&crate::parser::parse_set(&first, &crate::expand::names()).ok()?);
    Some(tail::open(&s, params).unwrap_or(s))
}

/// 終わりの無い ⋃・⋂・上極限・下極限を、区間の和に直したもの（直せなければ None）
pub(crate) fn open_endless(s: &SetE, params: &Params) -> Option<SetE> {
    tail::open(s, params)
}

/// 数の式の文（計算エンジンの文。直せなければ None）
pub(crate) fn expr_text(e: &Expr) -> Option<String> {
    exprs::text(e, &crate::expand::sliders())
}

/// 集合の文（説明・誤りに出す）
pub(crate) fn set_text(s: &SetE, params: &Params) -> Option<String> {
    let text = |e: &Expr| exprs::text(e, params).map(|t| shown_fractions(&t));
    // 整数・有理数の条件の無い集合は、点と区間に整理して
    if !sets::rational_inside(&Formula::Set(s.clone()), 0) {
        let parts = spans(s, params).ok()?;
        let one = |[lo, hi]: &[Option<End>; 2]| -> Option<String> {
            if let (Some(a), Some(b)) = (lo, hi) {
                if a.value == b.value {
                    return Some(format!("{{{}}}", text(&a.expr)?));
                }
            }
            let end = |e: &Option<End>, far: &str| e.as_ref().map_or(Some(far.to_string()), |e| text(&e.expr));
            let open = |e: &Option<End>| e.as_ref().is_none_or(|e| e.open);
            Some(format!("{}{},{}{}", if open(lo) { '(' } else { '[' }, end(lo, "-∞")?, end(hi, "∞")?, if open(hi) { ')' } else { ']' }))
        };
        let v = parts.iter().map(one).collect::<Option<Vec<_>>>()?;
        return Some(if v.is_empty() { "∅".into() } else { v.join(" ∪ ") });
    }
    written(s, params).map(|t| shown_fractions(&t))
}

/// 計算エンジンの文の分数 `((1)/(2))` を 1/2 に
fn shown_fractions(t: &str) -> String {
    let mut t = t.to_string();
    // いちばん内側の、数・名前 1 つだけの括弧を外す
    while let Some((a, b)) = t.char_indices().filter(|(_, c)| *c == '(').find_map(|(a, _)| {
        let b = a + t[a..].find(')')?;
        let inner = &t[a + 1..b];
        let one = !inner.is_empty() && inner.chars().all(|c| c.is_alphanumeric() || matches!(c, '.' | '/' | '-'));
        let call = t[..a].ends_with(|c: char| c.is_alphabetic());
        (one && !call && !inner.trim_start_matches('-').contains('-')).then_some((a, b))
    }) {
        t = format!("{}{}{}", &t[..a], &t[a + 1..b], &t[b + 1..]);
    }
    t.replace('⦃', "{").replace('⦄', "}")
}

/// 集合の極限（[`super::nets`]）の、数直線の集合（要素の文字は `x`）
pub(crate) fn net_set(net: &super::nets::Net, x: &str, params: &Params) -> Option<SetE> {
    tail::net_set(net, x, params)
}

/// 番号の条件が、終わりの無い等差の列なら、初めと差（数直線の位相の、点の列の集まる先。文書 26 の SN22）
pub(crate) fn endless_count(n: &str, cond: &Formula, params: &Params) -> Option<(i64, i64)> {
    tail::endless_count(n, cond, params)
}

/// 番号 m → ∞ の極限の式（±∞ なら `Err(符号)`。求められなければ None）
pub(crate) fn limit_at_infinity(e: &Expr, m: &str, params: &Params) -> Option<Result<Expr, i32>> {
    exprs::limit_at_infinity(e, m, params)
}

/// 有限個の番号の ⋃・⋂ を開いた集合
pub(super) fn opened(s: &SetE, params: &Params) -> SetE {
    sets::opened(s, params)
}

/// 区間の端（値と、含まないか。None は ∞）の組
pub(super) type Ends = (Option<(super::setmath::convex::Num, bool)>, Option<(super::setmath::convex::Num, bool)>);

/// `dom` の中の数直線の集合の、[整数・整数でない有理数・無理数] ごとの点と区間の並び（文書 26 の SN22）。決められなければ誤り
pub(super) fn classes(s: &SetE, dom: crate::line_set::Span, params: &Params) -> Result<[Vec<Ends>; 3], String> {
    let sets = sets::Sets::new(params);
    let c = sets.set(&sets::opened(s, params), dom, 0).ok_or_else(|| sets.unknown(s))?;
    sets.learn(s);
    let end = |v: f64, open: bool| {
        v.is_finite().then(|| {
            // 式に直せない端は、丸めた数のまま（有理数とは読まない）
            let (e, exact) = sets.end(v);
            let n = if exact { super::setmath::number(&e) } else { None };
            (n.unwrap_or_else(|| super::setmath::convex::Num::new(Expr::Num(v), v, None)), open)
        })
    };
    let ends = |l: &crate::line_set::LineSet| l.spans.iter().map(|s| (end(s.lo, s.lo_open), end(s.hi, s.hi_open))).collect();
    Ok([ends(&c.whole), ends(&c.rational), ends(&c.irrational)])
}

/// 集合の端: 式と値、含まないか、丸めずに式へ直せたか
pub(crate) struct End {
    pub expr: Expr,
    pub value: f64,
    pub open: bool,
    pub exact: bool,
}

/// 整数・有理数の条件の無い数直線の集合の、点と区間の並び（None は ±∞。文書 34 の NS2）
pub(crate) fn spans(s: &SetE, params: &Params) -> Result<Vec<[Option<End>; 2]>, String> {
    let sets = sets::Sets::new(params);
    let c = sets.set(&sets::opened(s, params), sets::whole_line(), 0).ok_or_else(|| sets.unknown(s))?;
    sets.learn(s);
    let end = |v: f64, open: bool| {
        v.is_finite().then(|| {
            let (expr, exact) = sets.end(v);
            End { expr, value: v, open, exact }
        })
    };
    Ok(c.irrational.spans.iter().map(|s| [end(s.lo, s.lo_open), end(s.hi, s.hi_open)]).collect())
}

/// 引き受けた集合の行の名前か
pub(crate) fn is_claimed_set(claims: &super::Claims, name: &str) -> bool {
    claims.get(name).and_then(|c| c.data.as_ref()).is_some_and(|d| d.downcast_ref::<SetText>().is_some())
}

/// 番号つきの集合 $A_n$ の $n$ 番目（集合の位置の `A_(n)`・`A_3`。解析器から）。行 `A_(n)=[0,1/n)`・`A_(n)=⦃x∣…⦄` があるときだけ
pub(crate) fn numbered_set(name: &str, index: &Expr) -> Option<SetE> {
    // 角括弧・丸括弧の 2 つの数の列は、区間
    if let Some(seq) = crate::expand::seq_def(name) {
        let put = |s: &SetE, v: &str| s.rewrite_exprs(&|e| matches!(e, Expr::Var(n) if n == v).then(|| index.clone()));
        let (v, shift, body) = seq.single_step()?;
        let set = match body {
            Expr::List(ends, ..) if ends.len() == 2 => SetE::closed(ends[0].clone(), ends[1].clone()),
            Expr::Tuple(ends) if ends.len() == 2 => SetE::Interval { lo: ends[0].clone(), hi: ends[1].clone(), lo_open: true, hi_open: true },
            _ => return None,
        };
        return (shift == 0).then(|| put(&set, v));
    }
    super::families::member(name, super::families::Style::Sub, std::slice::from_ref(index))
}

// ---------------------------------------------------------------------------
// 行
// ---------------------------------------------------------------------------

/// 区間を使った集合の行 `A=[0,1]∪[2,3]`: 今までの数直線の集合の絵。ℚ のあるもの（どの区間にも詰まっている）は、軸の上の線と説明
fn interval_row(row: &Row, head: &str, body: &str) -> Result<Shaped, String> {
    let s = lebesgue::named(&crate::parser::parse_set(body, &crate::expand::names()).map_err(|e| e.to_string())?);
    // 複素数の集合と区間の演算 B=A∖[0,1]（文書 26 の SN19）は、平面の集合の道
    if super::complex_sets::is_complex(&s) {
        return Ok(Shaped::No);
    }
    if !sets::rational_inside(&Formula::Set(s.clone()), 0) {
        let text = written(&s, row.params).ok_or("この集合は、まだ描けません")?;
        return set_row(row, &format!("{head}="), &text);
    }
    let c = sets::Sets::new(row.params);
    let c = c.line(&s).ok_or_else(|| c.unknown(&s))?;
    let mut scene = Scene::new(if c.countable() { "有理数だけの集合（どの区間にも詰まっていて、長さは 0）" } else { "有理数を除いた集合（長さは、除く前と同じ）" });
    if row.draw {
        let line = draw::axis(row);
        if let Some(spans) = mass::seen(&s, row.params, line.lo, line.hi) {
            draw::set_on_axis(&mut scene, &line, &spans);
        }
    }
    Ok(Shaped::Scene(scene))
}

/// 集合だけの行を、今までの道が読む形 `⦃x∣x∈(…)⦄` に
fn set_row(row: &Row, head: &str, text: &str) -> Result<Shaped, String> {
    let s = crate::parser::parse_set(text, &crate::expand::names()).map_err(|e| e.to_string())?;
    let open = tail::open(&s, row.params);
    if let (None, Some(o)) = (&open, crate::logic::endless::drawn(&s, row.params).filter(|_| text.contains("@lim"))) {
        // 分母に番号のある点の集合（ℚ ∩ [0, 1]・{0, 1}）
        return match written(&o, row.params) {
            Some(body) => Ok(Shaped::Rewrite(format!("{head}⦃x∣x∈({body})⦄"))),
            // 条件の中に極限のある点の集合 {(x, 0.6) ∣ x ∈ limsup Aₙ} は、像の道が描く
            None if text.trim_start().starts_with('⦃') => Ok(Shaped::No),
            None => Err("この極限は決まりますが、図はまだ描けません（x ∈ …・= …・⊆ … の行では使えます）".into()),
        };
    }
    if s.has_big() && open.is_none() && text.contains("@lim") {
        return Err(format!("{}（番号ごとの集合 A_n の端が、番号を大きくしたときにどこへ近づくかが決まりません）", sets::UNKNOWN));
    }
    let k = crate::logic::arity(open.as_ref().unwrap_or(&s), &crate::expand::set_def)?;
    let body = match &open {
        Some(o) => written(o, row.params).ok_or_else(|| sets::UNKNOWN.to_string())?,
        None => text.to_string(),
    };
    let point = ["x", "x", "(x,y)", "(x,y,z)"].get(k).ok_or("4 次元以上の集合は描けません")?;
    Ok(Shaped::Rewrite(format!("{head}⦃{point}∣{point}∈({body})⦄")))
}

/// 終わりの無い ⋃ の集合の行 `S=⦃x∣@bigcup(n; 1<=n<=∞) (…)⦄`（今までは誤り）: 区間の和に直せればその集合、重ならない区間の列なら、見えている番号まで
fn endless_row(row: &Row) -> Option<Shaped> {
    let text = row.source;
    // 名前だけの行 T
    let named = text.chars().count() <= 24 && crate::expand::is_set_name(text) && !crate::expand::brace_list(text);
    if !named && !text.contains("@big") {
        return None;
    }
    let (head, body) = match text.split_once('=') {
        Some((l, r)) if !l.contains(['⦃', '(', '<', '>', '@']) => (format!("{}=", l.trim()), r.trim()),
        _ => (String::new(), text.trim()),
    };
    if !named && !body.starts_with('⦃') && !body.starts_with("@big") {
        return None;
    }
    let s = if named { sets::resolved(&SetE::Named(text.into()), row.params) } else { crate::parser::parse_set(body, &crate::expand::names()).ok()? };
    // 番号の終わりを ∞ と書いていないものは、集合の極限の定義の形 ⋂_{r>0} ⋃_{0<t<r} だけ
    if !s.has_big() || !named && !text.contains("∞)") && !super::nets::defines(&s, row.params) {
        return None;
    }
    if let Some(open) = tail::open(&s, row.params) {
        return Some(Shaped::Rewrite(format!("{head}⦃x∣x∈({})⦄", written(&open, row.params)?)));
    }
    let a = tail::apart(&s, row.params)?;
    // 画面の外か、画素より短い番号から先は描かない
    let (lo, hi) = (row.view[0], row.view[1]);
    let ks: Vec<f64> = (0..100).map(|k| (a.from + a.step * k) as f64).collect();
    let ends = exprs::values(&a.lo, &a.n, &ks, row.params)?.into_iter().zip(exprs::values(&a.hi, &a.n, &ks, row.params)?);
    let last = ends.enumerate().filter(|(_, (p, q))| *q >= lo && *p <= hi && q - p > 1e-4 * (hi - lo)).map(|(k, _)| k).last()?;
    crate::expand::add_note(&format!("終わりの無い列なので、番号 {} までを描いています", ks[last]));
    let item = format!("({}<=x<=", exprs::engine(&a.lo)?) + &format!("{})", exprs::engine(&a.hi)?);
    Some(Shaped::Rewrite(format!("{head}⦃x∣@bigcup({}; {}<={}<={}) {item}⦄", a.n, a.from, a.n, ks[last])))
}

/// 区間の演算でできた集合の文
fn written(s: &SetE, params: &Params) -> Option<String> {
    let two = |a: &SetE, b: &SetE, c: char| Some(format!("({}{c}{})", written(a, params)?, written(b, params)?));
    Some(match s {
        SetE::Empty => "∅".into(),
        SetE::Numbers(c) => c.to_string(),
        SetE::Named(n) => super::data::plane::rewritten_name(n).unwrap_or_else(|| super::written(n)),
        SetE::Finite(v) => format!("⦃{}⦄", v.iter().map(|e| exprs::text(e, params)).collect::<Option<Vec<_>>>()?.join(",")),
        SetE::Interval { lo, hi, lo_open, hi_open } => {
            format!("{}{},{}{}", if *lo_open { '(' } else { '[' }, exprs::text(lo, params)?, exprs::text(hi, params)?, if *hi_open { ')' } else { ']' })
        }
        SetE::Union(a, b) => two(a, b, '∪')?,
        SetE::Inter(a, b) => two(a, b, '∩')?,
        SetE::Diff(a, b) => two(a, b, '∖')?,
        SetE::SymDiff(a, b) => two(a, b, '△')?,
        SetE::Complement(a) => format!("({})ᶜ", written(a, params)?),
        _ => return None,
    })
}

/// 画面に出す測度の名前
fn shown(name: &str) -> String {
    // 増分の測度 μ_F
    if let Some(f) = name.strip_prefix("mu_") {
        return format!("μ_{f}");
    }
    let greek = |n: &str| match n {
        "mu" => "μ".to_string(),
        "nu" => "ν".to_string(),
        "lambda" => "λ".to_string(),
        "delta" => "δ".to_string(),
        "rho" => "ρ".to_string(),
        "pi" => "π".to_string(),
        n => n.to_string(),
    };
    match split_subscript(name) {
        Some((h, d)) => format!("{}_{d}", greek(h)),
        None => greek(name),
    }
}

/// 行の終わりの括弧の中の文（$\mu(A)$ の A）
fn last_group(text: &str) -> Option<String> {
    let chars: Vec<char> = text.trim().chars().collect();
    let open = (0..chars.len()).filter(|&k| chars[k] == '(').find(|&k| super::matching(&chars, k) == Some(chars.len() - 1))?;
    Some(chars[open + 1..chars.len() - 1].iter().collect())
}

/// $\int_Af\,d\mu$ だけの行に、A の上だけの塗りを重ねる。ノルム・ess sup だけの行は、説明の文だけ
fn lebesgue_row(row: &Row) -> Option<Shaped> {
    let text = row.source;
    for (head, word) in [("@lpnorm", "L^p ノルムの値"), ("@esssup(", "本質的な上限の値"), ("@essinf(", "本質的な下限の値")] {
        if text.starts_with(head) {
            let e = crate::parser::parse_with(text, &crate::expand::names()).ok()?;
            if matches!(&e, Expr::Op { op, .. } if head.contains(op.as_str().trim_end_matches("on"))) {
                crate::expand::set_kind(word.into());
            }
            return None;
        }
    }
    let nonadditive = text.starts_with("(C)") || text.starts_with("(S)");
    if !row.draw || !text.starts_with("@lebint(") && !text.starts_with("@intset(") && !nonadditive {
        return None;
    }
    let e = crate::parser::parse_with(text, &crate::expand::names()).ok()?;
    let defs = crate::expand::current_defs();
    let mut x = Expander::new(&defs, row.params);
    if let Some(scene) = capacity::over(row, &mut x, &e) {
        return Some(Shaped::Over(scene));
    }
    // くり返しの積分は値だけ（数直線の上の塗りにならない）
    if matches!(&e, Expr::Binder { op, body, .. } if op == "lebint" && lebesgue::iterated::nested(body)) {
        crate::expand::set_kind("くり返しの積分の値（書いた順のまま）".into());
        return None;
    }
    let (q, kind) = lebesgue::painted(&mut x, &e)?;
    crate::expand::set_kind(kind.into());
    if lebesgue::slices::on(row) {
        // 値が出ない積分の理由は、今までの道が言う
        let scene = lebesgue::slices::scene(row, &mut x, &q).unwrap_or_else(|e| {
            let mut s = lebesgue::draw::scene(row, &mut x, &q);
            s.note(format!("値域を刻めません: {e}"));
            s
        });
        return Some(Shaped::Over(scene));
    }
    // 「面積と柱」の図（文書 41 の CG7）
    if q.dim == 1 && super::columns::on(row, "bars") {
        let read = |row: &Row| {
            let defs = crate::expand::current_defs();
            let mut x = Expander::new(&defs, row.params);
            let e = crate::parser::parse_with(row.source, &crate::expand::names()).ok()?;
            let (q, _) = lebesgue::painted(&mut x, &e)?;
            lebesgue::draw::found(row, &mut x, &q)
        };
        if let Some(f) = lebesgue::draw::found(row, &mut x, &q) {
            return Some(Shaped::Over(crate::expand::isolated(|| super::columns::scene(row, &f, &read))));
        }
    }
    Some(Shaped::Over(lebesgue::draw::scene(row, &mut x, &q)))
}

/// 式で書いた単関数の和 $\sum_{k=1}^ny_{k-1}\,\mu(f^{-1}([y_{k-1},y_k)))$ の行に、値域を刻む絵を重ねる
fn slices_row(row: &Row) -> Option<Shaped> {
    let text = row.source;
    if !row.draw || !text.starts_with("@sum(") || !text.contains("^(-1)(") {
        return None;
    }
    let e = crate::parser::parse_with(text, &crate::expand::names()).ok()?;
    let defs = crate::expand::current_defs();
    lebesgue::slices::written(row, &mut Expander::new(&defs, row.params), &e).map(Shaped::Over)
}

/// 測度の行・$\mu(A)$ の行の絵
pub fn row(row: &Row) -> Result<Shaped, String> {
    let text = row.source;
    let defs = crate::expand::current_defs();
    // 引き受けた行
    let own = defs.views.iter().find(|c| c.line == text).cloned().or_else(|| claim(text, &Known { claims: &defs.views, params: row.params, lines: &defs.views.lines() }));
    if let Some(c) = &own {
        let data = c.data.as_ref();
        if let Some(held) = data.and_then(|d| d.downcast_ref::<capacity::Held>()) {
            return capacity::definition(row, c.name(), held).map(Shaped::Scene);
        }
        if let Some(held) = data.and_then(|d| d.downcast_ref::<Held>()) {
            let mut x = Expander::new(&defs, row.params);
            let m = read::of_held(&mut x, held)?;
            return draw::measure_scene(row, &m, &format!(" {}", shown(c.name()))).map(Shaped::Scene);
        }
        if let Some(SetText(body)) = data.and_then(|d| d.downcast_ref::<SetText>()) {
            let head = text.split_once('=').map_or("", |(l, _)| l);
            if !new_set(body) {
                return interval_row(row, head.trim(), body);
            }
            return set_row(row, &format!("{}=", head.trim()), body);
        }
        return Ok(Shaped::No);
    }
    if let Some(r) = lebesgue::iterated::row(row).or_else(|| compare::row(row)).or_else(|| compare::density_row(row)) {
        return r;
    }
    // 密度だけの行 dν/dμ は、そのグラフ
    if text.starts_with("@rnd(") {
        if let Ok(Expr::Op { op, args }) = crate::parser::parse_with(text, &crate::expand::names()) {
            let x = Expander::new(&defs, row.params);
            if op == "rnd" && args.len() == 2 && args.iter().all(|a| read::is_measure(&x, a)) {
                let inner = text.trim_end().trim_end_matches(')');
                return Ok(Shaped::Rewrite(format!("y={inner},x)")));
            }
        }
    }
    if let Some(r) = lebesgue::converge::row(row) {
        return r;
    }
    if let Some(r) = lebesgue::almost::row(row).or_else(|| lebesgue::almost::disc_row(row)) {
        return r;
    }
    if let Some(shaped) = lebesgue::almost::split_row(row) {
        return Ok(shaped);
    }
    lebesgue::almost::riemann_note(text, row.params);
    capacity::told(row);
    if let Some(shaped) = lebesgue_row(row).or_else(|| slices_row(row)) {
        return Ok(shaped);
    }
    if let Some(shaped) = endless_row(row) {
        return Ok(shaped);
    }
    if new_set(text) && alone(text) && set_only(text) {
        return set_row(row, "", text);
    }
    let any = defs.views.iter().any(|c| c.label == LABEL || c.label == capacity::LABEL);
    if !alone(&text.replace(['+', '*', '/', ','], " ")) || (!any && !COMMANDS.iter().any(|m| text.contains(m))) {
        return Ok(Shaped::No);
    }
    let Ok(e) = crate::parser::parse_with(text, &crate::expand::names()) else { return Ok(Shaped::No) };
    let mut x = Expander::new(&defs, row.params);
    // 測度だけの行（名前・2μ + δ_1・f_*μ）。決めていない μ・2λ だけの行は、今までどおり「スライダーを追加」を出す
    let mut vars = Vec::new();
    e.collect_vars(&mut vars);
    if let Expr::Index { name, .. } = &e {
        vars.push(name.clone());
    }
    let own = vars.iter().any(|v| defs.views.get(v).is_some_and(|c| c.label == LABEL));
    if (own || !read::only_lebesgue(&e)) && read::is_measure(&x, &e) {
        let m = measure_value(&mut x, &e)?;
        let name = match &e {
            Expr::Var(n) => format!(" {}", shown(n)),
            Expr::Index { .. } => format!(" {}", compare::title(&e, "")),
            _ => String::new(),
        };
        return draw::measure_scene(row, &m, &name).map(Shaped::Scene);
    }
    // μ(A) だけの行
    let Expr::Op { op, args } = &e else { return Ok(Shaped::No) };
    let Some(set) = args.last().and_then(set_of) else { return Ok(Shaped::No) };
    if !row.draw || taken(&mut x, args).is_some() {
        return Ok(Shaped::No);
    }
    let inside = last_group(text).unwrap_or_default();
    let scene = match op.as_str() {
        // ν(A) は値だけ。絵は、測っている集合
        "measure" if capacity::is_capacity(&x, &args[0]) => draw::set_scene(row, &Measure::lebesgue(), set, &inside),
        "measure" => {
            let m = measure_value(&mut x, &args[0])?;
            draw::set_scene(row, &m, set, &inside)
        }
        "length" | "area" | "size" => draw::set_scene(row, &Measure::lebesgue(), set, &inside),
        "outermeasure" | "innermeasure" => {
            let size = mass(&mut x, op, args)?;
            draw::cover_scene(row, set, &size, op == "innermeasure")
        }
        "outercontent" | "innercontent" => draw::grid_scene(row, set, &inside),
        _ => return Ok(Shaped::No),
    };
    Ok(Shaped::Over(scene))
}

/// 集合の記号が、集合を取る命令 μ(…)・|A|・length(…) の中だけにある、数の式の行か（論理式の行と読まない。`equation.rs` から）
pub(crate) fn value_row(text: &str) -> bool {
    if text.contains(['⇔', '⇒', '∧', '∨']) && !text.contains(['⦃', '∣']) || !text.contains("@lebint(") && !COMMANDS.iter().any(|m| text.contains(m)) && !crate::expand::current_defs().views.iter().any(|c| c.label == LABEL || c.label == capacity::LABEL) {
        return false;
    }
    let sized = |e: &Expr| {
        let found = std::cell::Cell::new(false);
        e.rewrite(&|x| {
            found.set(found.get() || matches!(x, Expr::Op { args, .. } | Expr::Binder { args, .. } if args.iter().any(|a| set_of(a).is_some())));
            None
        });
        found.get()
    };
    crate::parser::parse_system_with(text, &crate::expand::names()).is_ok_and(|chains| chains.iter().flat_map(|c| &c.exprs).any(sized))
}

/// 文の全体が、集合として読めるか（逆像の f は、定義した関数だけ。関係・有限の写像の逆像は、今までの道が読む）
fn set_only(text: &str) -> bool {
    if !inverted(text).iter().all(|n| crate::expand::function_arity(n).is_some() && !crate::expand::is_set_name(n)) {
        return false;
    }
    // f^(-1)(4)・f^(-1)(c) は逆関数の値
    let inside = text.split_once("^(-1)(").map(|(_, r)| r.trim_end().trim_end_matches(')').trim().to_string());
    if inside.is_some_and(|t| t.chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '{' | '}')) && !crate::expand::is_set_name(&crate::expand::set_def_name(&t))) {
        return false;
    }
    crate::parser::parse_set(text, &crate::expand::names()).is_ok()
}
