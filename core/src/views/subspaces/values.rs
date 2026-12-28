//! 行列の値になる名前（文書 30 の DF4）: 擬似逆行列 $A^+$・最小と最大の特異値・条件数・スペクトル半径。
//!
//! - 成分に座標・媒介変数・スライダー・複素数が入ってよい。成分を実部と虚部に分けて（[`parts`]）、値を実数の式にする
//! - 短い辺が 2 までの特異値と、2 × 2 のスペクトル半径は閉じた式（微分・GPU の描き方がそのまま効く）。それより大きい行列は、
//!   点ごとに数で求める関数 [`Func::MatVal`]（中身は `fieldnum::matrices`）
//! - $A^+$ は、階数 $r$ と、独立な $r$ 本の行・列を決めて、式で作る。階数は、スライダーは今の値・座標は決まった点で調べる。
//!   有理数だけの行列は、分数のまま計算する

use num_complex::Complex64 as C;

use crate::expand::linalg::Mat;
use crate::expand::{Expander, Val};
use crate::functions::Func;
use crate::groebner::Rat;
use crate::interval::Interval;
use crate::linalg::Matrix;
use crate::parser::{uses_i, BinOp, Expr};
use crate::set_image::complex::{bin, call, is, neg, parts, ZERO};

/// [`Func::MatVal`] の 1 つ目の引数（求める値の番号）
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum What {
    Least = 0,
    Greatest = 1,
    Radius = 2,
}

/// [`Func::MatVal`] の値。引数は [求める値, 行の数, 列の数, 成分の実部…, 成分の虚部…]（虚部は、全部 0 なら無い）
pub(crate) fn at_point(a: &[f64]) -> f64 {
    let (rows, cols) = (a[1] as usize, a[2] as usize);
    let n = rows * cols;
    let items = &a[3..];
    let z: Vec<(f64, f64)> = (0..n).map(|k| (items[k], items.get(n + k).copied().unwrap_or(0.0))).collect();
    if a[0] == What::Radius as usize as f64 {
        return fieldnum::matrices::spectral_radius(rows, &z);
    }
    let s = fieldnum::matrices::singular_values(rows, cols, &z);
    if a[0] == What::Least as usize as f64 { s[s.len() - 1] } else { s[0] }
}

/// [`at_point`] の、複素数の並びで受ける版（成分はもう実部と虚部に分けてあるので、実数でなければ値なし）
pub(crate) fn at_complex(a: &[C]) -> C {
    let v: Vec<f64> = a.iter().map(|z| if z.im == 0.0 { z.re } else { f64::NAN }).collect();
    C::new(at_point(&v), 0.0)
}

/// [`Func::MatVal`] の値の範囲（引数の範囲から）。特異値は、成分を動かした分の 2 乗の和の平方根より大きくは動かない。
/// スペクトル半径は、成分の 2 乗の和の平方根を超えない
pub(crate) fn over_box(a: &[Interval]) -> Option<Interval> {
    if a[3..].iter().any(|i| !(i.lo.is_finite() && i.hi.is_finite())) {
        return None;
    }
    let long = |f: &dyn Fn(&Interval) -> f64| a[3..].iter().map(|i| f(i) * f(i)).sum::<f64>().sqrt();
    if a[0].lo == What::Radius as usize as f64 {
        return Interval::new(0.0, long(&|i| i.lo.abs().max(i.hi.abs()))).widen();
    }
    let v = at_point(&a.iter().map(|i| 0.5 * (i.lo + i.hi)).collect::<Vec<_>>());
    let r = long(&|i| 0.5 * (i.hi - i.lo));
    Interval::new((v - r).max(0.0), v + r).widen()
}

/// 引数 1 つを行列として読む（数は 1 × 1）
pub(crate) fn matrix(x: &mut Expander, args: &[Expr], what: &str) -> Result<Mat, String> {
    let [arg] = args else { return Err(format!("{what} の引数は、行列 1 つにしてください")) };
    match x.scalar(arg)? {
        Expr::List(..) => Err(format!("{what} には行列を書いてください")),
        v => Ok(Mat::of(&v).unwrap_or(Mat { rows: 1, cols: 1, items: vec![v] })),
    }
}

fn square(m: &Mat, what: &str) -> Result<(), String> {
    if m.rows == m.cols { Ok(()) } else { Err(format!("{what}は正方行列で使えます（{}です）", m.describe())) }
}

pub(crate) fn pinv(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let m = matrix(x, args, "擬似逆行列 A⁺")?;
    Ok(Val::S(pseudo_inverse(x, &m)?.into_expr()))
}

pub(crate) fn sigma_min(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let m = matrix(x, args, "最小の特異値 σ_min")?;
    Ok(Val::S(value(x, &m, What::Least)))
}

pub(crate) fn sigma_max(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let m = matrix(x, args, "最大の特異値 σ_max")?;
    Ok(Val::S(value(x, &m, What::Greatest)))
}

pub(crate) fn cond(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let m = matrix(x, args, "条件数 cond")?;
    let (top, low) = (value(x, &m, What::Greatest), value(x, &m, What::Least));
    Ok(Val::S(match (&top, &low) {
        // 階数が落ちた行列の条件数は無限大
        (_, Expr::Num(v)) if *v == 0.0 => Expr::Num(f64::INFINITY),
        (Expr::Num(a), Expr::Num(b)) => Expr::Num(a / b),
        _ => bin(BinOp::Div, top, low),
    }))
}

/// `ρ(M)`。引数は [括弧の中, 今までの読み方での後ろの因子]（`ρ(M)^2` なら 2 つ目は `M^2`）。
/// 括弧の中が正方行列でないか、同じ名前のスライダーがあれば、今までどおり ρ との積
pub(crate) fn radius(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let [arg, factor] = args else { return Err("ρ(M) の引数は、行列 1 つにしてください".into()) };
    let rho = Expr::Var("rho".into());
    let product = || Expr::Bin(BinOp::Mul, Box::new(rho.clone()), Box::new(factor.clone()));
    let read = if x.params.contains_key("rho") { None } else { Mat::of(&x.scalar(arg)?).filter(|m| m.cols > 1) };
    let Some(m) = read else { return x.val(&product()) };
    square(&m, "スペクトル半径 ρ")?;
    let v = value(x, &m, What::Radius);
    match factor {
        Expr::Bin(BinOp::Pow, base, e) if **base == *arg => x.val(&Expr::Bin(BinOp::Pow, Box::new(v), e.clone())),
        _ => Ok(Val::S(v)),
    }
}

/// 行列の $\lVert A\rVert$: 作用素ノルム（いちばん大きく伸ばす倍率。最大の特異値。文書 33 の TS3）
pub(crate) fn operator_norm(x: &Expander, m: &Mat) -> Expr {
    crate::expand::add_note("行列の ‖ ‖ は作用素ノルム（いちばん大きく伸ばす倍率 = 最大の特異値）と読みました");
    value(x, m, What::Greatest)
}

/// `‖A‖_p` の p
#[derive(Clone, Copy, PartialEq)]
enum Power {
    One,
    Two,
    Infinite,
    /// 成分の 2 乗の和の平方根（フロベニウスノルム）
    Frobenius,
}

fn power(e: &Expr) -> Option<Power> {
    match e {
        Expr::Num(v) if *v == 1.0 => Some(Power::One),
        Expr::Num(v) if *v == 2.0 => Some(Power::Two),
        e if crate::views::matrix_values::is_op(e) => Some(Power::Two),
        Expr::Var(n) if n == "F" => Some(Power::Frobenius),
        e if e.infinity_sign() == Some(1) => Some(Power::Infinite),
        _ => None,
    }
}

/// 2 列以上の行列の `‖A‖_p`（引数は [A, p]）。行列でなければ None
pub(crate) fn matrix_norm(x: &mut Expander, args: &[Expr]) -> Result<Option<Val>, String> {
    let [a, p] = args else { return Ok(None) };
    // ‖x‖_G（自分で決めた内積の長さ。文書 37 の LN6）
    if let Some(v) = crate::views::decompose::values::weighted_norm(x, args)? {
        return Ok(Some(v));
    }
    // 関数の L^p ノルムなど、行列でない中身は試すだけ（注記を残さない）
    let read = crate::expand::isolated(|| Expander::new(x.defs, x.params).scalar(a).ok().and_then(|v| Mat::of(&v)));
    if read.is_none_or(|m| m.cols < 2) {
        return Ok(None);
    }
    let m = matrix(x, std::slice::from_ref(a), "行列のノルム")?;
    crate::expand::not_a_scaled_matrix(a, &m.items, x.params)?;
    let size = |e: &Expr| root(size2(&parts(e, &|n: &str| !n.starts_with('#') && x.params.get(n).is_none_or(|v| v.im == 0.0))));
    let largest = |lines: Vec<Expr>| lines.into_iter().reduce(|a, b| match (&a, &b) {
        (Expr::Num(p), Expr::Num(q)) => num(p.max(*q)),
        _ => Expr::Call(Func::Max, vec![a, b]),
    }).unwrap_or(ZERO);
    let (rows, cols) = (0..m.rows, 0..m.cols);
    Ok(Some(Val::S(match power(p) {
        Some(Power::Two) => operator_norm(x, &m),
        Some(Power::One) => largest(cols.map(|j| sum(rows.clone().map(|i| size(m.at(i, j))))).collect()),
        Some(Power::Infinite) => largest(rows.map(|i| sum(cols.clone().map(|j| size(m.at(i, j))))).collect()),
        Some(Power::Frobenius) => root(sum(m.items.iter().map(|e| size2(&parts(e, &|n: &str| !n.starts_with('#') && x.params.get(n).is_none_or(|v| v.im == 0.0)))))),
        None => return Err("行列のノルム ‖A‖_p の p は、1・2・∞・op か F にしてください".into()),
    })))
}

type Z = (Expr, Expr);

fn num(v: f64) -> Expr {
    Expr::Num(v)
}

fn plus(a: Expr, b: Expr) -> Expr {
    bin(BinOp::Add, a, b)
}

fn minus(a: Expr, b: Expr) -> Expr {
    if a == b { ZERO } else { bin(BinOp::Sub, a, b) }
}

fn times(a: Expr, b: Expr) -> Expr {
    match (&a, &b) {
        (Expr::Num(p), Expr::Num(q)) => num(p * q),
        _ => bin(BinOp::Mul, a, b),
    }
}

fn half(a: Expr) -> Expr {
    bin(BinOp::Div, a, num(2.0))
}

fn sq(a: &Expr) -> Expr {
    match a {
        Expr::Num(v) => num(v * v),
        Expr::Neg(a) => sq(a),
        a => bin(BinOp::Pow, a.clone(), num(2.0)),
    }
}

fn root(a: Expr) -> Expr {
    match a {
        Expr::Num(v) => num(v.sqrt()),
        a => call(Func::Sqrt, a),
    }
}

fn max(a: Expr, b: f64) -> Expr {
    Expr::Call(Func::Max, vec![a, num(b)])
}

fn sum(items: impl IntoIterator<Item = Expr>) -> Expr {
    items.into_iter().fold(ZERO, plus)
}

fn size2(z: &Z) -> Expr {
    plus(sq(&z.0), sq(&z.1))
}

fn zmul(a: &Z, b: &Z) -> Z {
    let p = |a: &Expr, b: &Expr| times(a.clone(), b.clone());
    (minus(p(&a.0, &b.0), p(&a.1, &b.1)), plus(p(&a.0, &b.1), p(&a.1, &b.0)))
}

fn zsub(a: Z, b: Z) -> Z {
    (minus(a.0, b.0), minus(a.1, b.1))
}

fn zadd(a: Z, b: Z) -> Z {
    (plus(a.0, b.0), plus(a.1, b.1))
}

/// 成分が全部数か（スライダーも無い）
fn constants(x: &Expander, m: &Mat) -> Option<Vec<C>> {
    let fixed = |e: &Expr| {
        let mut v = Vec::new();
        e.collect_vars(&mut v);
        v.is_empty()
    };
    if !m.items.iter().all(fixed) {
        return None;
    }
    m.items.iter().map(|e| x.constant_value(e)).collect()
}

/// 特異値・スペクトル半径の式
fn value(x: &Expander, m: &Mat, what: What) -> Expr {
    if let Some(v) = constants(x, m) {
        return num(number(m, x, &v, what));
    }
    // 名前の値が実数か。仮引数 #k には、後で複素数が入るかもしれない
    let real = |n: &str| !n.starts_with('#') && x.params.get(n).is_none_or(|v| v.im == 0.0);
    let z: Vec<Z> = m.items.iter().map(|e| parts(e, &real)).collect();
    let short = m.rows.min(m.cols);
    match (what, short) {
        (_, 1) => root(sum(z.iter().map(size2))),
        (What::Radius, 2) => radius2(&z),
        (What::Radius, _) => by_point(m, &z, what),
        (_, 2) => {
            let long = m.rows.max(m.cols);
            let at = |p: usize, i: usize| if m.rows == 2 { &z[p * m.cols + i] } else { &z[i * m.cols + p] };
            let pair: [Vec<&Z>; 2] = [0, 1].map(|p| (0..long).map(|i| at(p, i)).collect());
            singular2(&pair, what)
        }
        _ => by_point(m, &z, what),
    }
}

/// 点ごとに数で求める関数
fn by_point(m: &Mat, z: &[Z], what: What) -> Expr {
    let mut args = vec![num(what as usize as f64), num(m.rows as f64), num(m.cols as f64)];
    args.extend(z.iter().map(|z| z.0.clone()));
    if !z.iter().all(|z| is(&z.1, 0.0)) {
        args.extend(z.iter().map(|z| z.1.clone()));
    }
    Expr::Call(Func::MatVal, args)
}

/// 短い辺が 2 の行列の特異値。$(\sigma_1\pm\sigma_2)^2=T\pm2D$（$T$ は成分の 2 乗の和、$D^2$ は 2 次の小行列式の 2 乗の和）。
/// 差の方は桁が落ちるので、実数の 2 × 2 では平方の和
/// $(\sigma_1\mp\sigma_2)^2=(a\mp d)^2+(b\pm c)^2$、ほかは $(\sigma_1-\sigma_2)(\sigma_1+\sigma_2)=\sigma_1^2-\sigma_2^2$ を使う
fn singular2(v: &[Vec<&Z>; 2], what: What) -> Expr {
    let real = v.iter().flatten().all(|z| is(&z.1, 0.0));
    let (total, gap) = if let ([a, c], [b, d], true) = (v[0].as_slice(), v[1].as_slice(), real) {
        let ([a, b], [c, d]) = ([&a.0, &b.0], [&c.0, &d.0]);
        let long = |p: Expr, q: Expr| root(plus(sq(&p), sq(&q)));
        let (p, q) = (plus(a.clone(), d.clone()), minus(c.clone(), b.clone()));
        let (r, s) = (minus(a.clone(), d.clone()), plus(b.clone(), c.clone()));
        let (x, y) = (long(p, q), long(r, s));
        // 行列式の符号で、どちらが和か変わる
        if what == What::Least {
            return half(call(Func::Abs, minus(x, y)));
        }
        (x, y)
    } else {
        let g = |p: usize| sum(v[p].iter().map(|z| size2(z)));
        let inner = v[0].iter().zip(&v[1]).fold((ZERO, ZERO), |s, (a, b)| zadd(s, zmul(&(a.0.clone(), neg(a.1.clone())), b)));
        let mut minors = Vec::new();
        for i in 0..v[0].len() {
            for j in i + 1..v[0].len() {
                minors.push(size2(&zsub(zmul(v[0][i], v[1][j]), zmul(v[0][j], v[1][i]))));
            }
        }
        let (g0, g1) = (g(0), g(1));
        let total = plus(plus(g0.clone(), g1.clone()), times(num(2.0), root(sum(minors))));
        let split = plus(sq(&minus(g0, g1)), times(num(4.0), size2(&inner)));
        let gap = if is(&split, 0.0) { ZERO } else { root(bin(BinOp::Div, split, max(total.clone(), 1e-30))) };
        (root(total), gap)
    };
    half(if what == What::Least { minus(total, gap) } else { plus(total, gap) })
}

/// 2 × 2 のスペクトル半径: 和 $t$・積 $d$・$\delta=t^2-4d$ から、$\lvert t\pm\sqrt\delta\rvert^2=P\pm\sqrt{2\lvert t\rvert^2\lvert\delta\rvert+2\operatorname{Re}(t^2\overline\delta)}$、
/// $P=\lvert t\rvert^2+\lvert\delta\rvert$
fn radius2(z: &[Z]) -> Expr {
    let [a, b, c, d] = z else { return num(f64::NAN) };
    let t = zadd(a.clone(), d.clone());
    let off = zsub(a.clone(), d.clone());
    let bc = zmul(b, c);
    let delta = zadd(zmul(&off, &off), (times(num(4.0), bc.0), times(num(4.0), bc.1)));
    let long = if is(&delta.1, 0.0) { call(Func::Abs, delta.0.clone()) } else { root(size2(&delta)) };
    let t2 = zmul(&t, &t);
    let cross = plus(times(size2(&t), long.clone()), plus(times(t2.0, delta.0), times(t2.1, delta.1)));
    let inner = root(max(times(num(2.0), cross), 0.0));
    half(root(plus(plus(size2(&t), long), inner)))
}

/// 数だけの行列の値
fn number(m: &Mat, x: &Expander, v: &[C], what: What) -> f64 {
    let z: Vec<(f64, f64)> = v.iter().map(|c| (c.re, c.im)).collect();
    if what == What::Radius {
        // 有理数の行列は、重なった固有値の桁が落ちないように、固有多項式の因数から
        let exact = Matrix::from_items(m.rows, m.cols, &m.items, x.params).and_then(|a| a.rationals()).and_then(|q| super::radius::of(m.rows, &q));
        return exact.map_or_else(|| fieldnum::matrices::spectral_radius(m.rows, &z), |r| r.0);
    }
    let s = fieldnum::matrices::singular_values(m.rows, m.cols, &z);
    if what == What::Greatest {
        return s[0];
    }
    // 有理数の行列で階数が落ちていれば、丸めの残りでなく 0
    let short = m.rows.min(m.cols);
    let lost = Matrix::from_items(m.rows, m.cols, &m.items, x.params).and_then(|a| a.reduce_exact()).is_some_and(|r| r.pivots.len() < short);
    if lost { 0.0 } else { s[short - 1] }
}

/// 擬似逆行列
fn pseudo_inverse(x: &Expander, m: &Mat) -> Result<Mat, String> {
    let flip = |items: Vec<Expr>| Mat { rows: m.cols, cols: m.rows, items };
    let mut names = Vec::new();
    m.items.iter().for_each(|e| e.collect_vars(&mut names));
    names.sort();
    names.dedup();
    let free: Vec<&str> = names.iter().filter(|n| !x.params.contains_key(*n)).map(String::as_str).collect();
    if free.is_empty() {
        // 数だけ（か、スライダーが入っていて、式にすると長い）
        if names.is_empty() || m.rows.max(m.cols) > 3 {
            return Ok(flip(numeric(x, m).ok_or("擬似逆行列 A⁺ の成分が、有限の数になりません")?));
        }
    }
    // 階数と、独立な行・列。座標には決まった点を入れて、いちばん階数の高い点で決める
    let mut best: Option<Independent> = None;
    for k in 0..if free.is_empty() { 1 } else { 4 } {
        let put = |n: &str| free.iter().position(|f| *f == n).map(|i| num(0.37 + 1.618 * ((k * 5 + i * 3 + 1) as f64 * 0.7548776662).fract()));
        let at: Option<Vec<C>> = m.items.iter().map(|e| x.constant_value(&e.substitute(&put))).collect();
        let Some(at) = at else { continue };
        let found = independent(m.rows, m.cols, at);
        if best.as_ref().is_none_or(|b| found.0.len() > b.0.len()) {
            best = Some(found);
        }
    }
    let (rows, cols) = best.ok_or("擬似逆行列 A⁺ の成分に、値の決まらない文字があります")?;
    let r = rows.len();
    if r == 0 {
        return Ok(flip(vec![ZERO; m.items.len()]));
    }
    if r == m.rows && r == m.cols {
        return m.inverse();
    }
    let real = |n: &str| !n.starts_with('#') && x.params.get(n).is_none_or(|v| v.im == 0.0);
    let plain = m.items.iter().all(|e| is(&parts(e, &real).1, 0.0));
    let turn = |a: &Mat| if plain { a.transpose() } else { a.dagger() };
    let pick = |rows: &[usize], cols: &[usize]| Mat {
        rows: rows.len(),
        cols: cols.len(),
        items: rows.iter().flat_map(|&i| cols.iter().map(move |&j| m.at(i, j).clone())).collect(),
    };
    let (all_rows, all_cols): (Vec<usize>, Vec<usize>) = ((0..m.rows).collect(), (0..m.cols).collect());
    // A = C W⁻¹ R（C は選んだ列、R は選んだ行、W は交わる所）なので、A⁺ = R⁺ W C⁺
    let left = |c: &Mat| -> Result<Mat, String> { turn(c).times(c)?.inverse()?.times(&turn(c)) };
    let right = |a: &Mat| -> Result<Mat, String> { turn(a).times(&a.times(&turn(a))?.inverse()?) };
    if r == m.cols {
        return left(m);
    }
    if r == m.rows {
        return right(m);
    }
    right(&pick(&rows, &all_cols))?.times(&pick(&rows, &cols))?.times(&left(&pick(&all_rows, &cols))?)
}

/// 独立な行と列の番号（同じ数）
type Independent = (Vec<usize>, Vec<usize>);

/// 完全な軸の選び方の掃き出しで、独立な行と列を選ぶ
fn independent(rows: usize, cols: usize, mut a: Vec<C>) -> Independent {
    let top = a.iter().map(|z| z.norm()).fold(0.0, f64::max);
    let (mut used, mut taken) = (Vec::new(), Vec::new());
    while used.len() < rows.min(cols) {
        let mut best = (0.0, 0, 0);
        for i in (0..rows).filter(|i| !used.contains(i)) {
            for j in (0..cols).filter(|j| !taken.contains(j)) {
                let v = a[i * cols + j].norm();
                if v > best.0 {
                    best = (v, i, j);
                }
            }
        }
        let (v, p, q) = best;
        if v <= crate::linalg::RANK_TOL * top || v == 0.0 {
            break;
        }
        for i in (0..rows).filter(|i| *i != p && !used.contains(i)) {
            let f = a[i * cols + q] / a[p * cols + q];
            for j in 0..cols {
                let d = f * a[p * cols + j];
                a[i * cols + j] -= d;
            }
        }
        used.push(p);
        taken.push(q);
    }
    used.sort_unstable();
    taken.sort_unstable();
    (used, taken)
}

/// 数の行列（スライダーは今の値）の擬似逆行列の成分
fn numeric(x: &Expander, m: &Mat) -> Option<Vec<Expr>> {
    if let Some(a) = Matrix::from_items(m.rows, m.cols, &m.items, x.params) {
        return Some(pinv_of(&a).a.into_iter().map(num).collect());
    }
    // 複素数: 実部と虚部を並べた 2 倍の実数の行列 (P, −Q; Q, P) の擬似逆行列も、同じ形になる
    let v: Vec<C> = m.items.iter().map(|e| x.constant_value(e)).collect::<Option<_>>()?;
    let (r, c) = (m.rows, m.cols);
    let mut a = vec![0.0; 4 * r * c];
    for i in 0..r {
        for j in 0..c {
            let z = v[i * c + j];
            for (p, q, w) in [(0, 0, z.re), (r, c, z.re), (r, 0, z.im), (0, c, -z.im)] {
                a[(i + p) * 2 * c + j + q] = w;
            }
        }
    }
    let p = pinv_of(&Matrix::new(2 * r, 2 * c, a));
    let item = |i: usize, j: usize| {
        let (re, im) = (p.at(i, j), p.at(i + c, j));
        plus(num(re), if im == 0.0 { ZERO } else { bin(BinOp::Mul, num(im), Expr::Const(crate::parser::Constant::I)) })
    };
    Some((0..c).flat_map(|i| (0..r).map(move |j| (i, j))).map(|(i, j)| item(i, j)).collect())
}

/// 実数の行列の擬似逆行列。有理数なら分数で計算し、ほかは特異値分解で（階数は `rank A` と同じ決め方）
pub(super) fn pinv_of(a: &Matrix) -> Matrix {
    if let Some(p) = rational(a) {
        return p;
    }
    let (rank, svd) = (a.rank(), a.svd());
    let mut out = vec![0.0; a.rows * a.cols];
    for k in 0..rank {
        for i in 0..a.cols {
            for j in 0..a.rows {
                out[i * a.rows + j] += svd.v.at(i, k) * svd.u.at(j, k) / svd.s[k];
            }
        }
    }
    Matrix::new(a.cols, a.rows, out)
}

/// 分数のままの擬似逆行列（桁があふれたら None）: 掃き出した 0 でない行 $F$ と、軸の列 $C$ で $A=CF$、$A^+=F^\top(C^\top AF^\top)^{-1}C^\top$
fn rational(a: &Matrix) -> Option<Matrix> {
    let q = a.rationals()?;
    let red = reduced(q.clone(), a.rows, a.cols)?;
    let (r, m, n) = (red.1.len(), a.rows, a.cols);
    if r == 0 {
        return Some(Matrix::from_rationals(n, m, vec![Rat::zero(); n * m]));
    }
    let f = Matrix::from_rationals(r, n, red.0[..r * n].to_vec());
    let c = Matrix::from_rationals(m, r, (0..m).flat_map(|i| red.1.iter().map(|&j| q[i * n + j].clone()).collect::<Vec<_>>()).collect());
    let (ft, ct) = (f.transpose(), c.transpose());
    let mid = ct.rational_product(a)?.rational_product(&ft)?.rationals()?;
    // (mid | I) を掃き出して逆行列
    let wide: Vec<Rat> = (0..r).flat_map(|i| (0..2 * r).map(move |j| (i, j))).map(|(i, j)| if j < r { mid[i * r + j].clone() } else if i == j - r { Rat::one() } else { Rat::zero() }).collect();
    let solved = reduced(wide, r, 2 * r)?.0;
    let inv = Matrix::from_rationals(r, r, (0..r).flat_map(|i| solved[i * 2 * r + r..(i + 1) * 2 * r].to_vec()).collect());
    ft.rational_product(&inv)?.rational_product(&ct)
}

/// 分数の掃き出し（掃き出した行列と、軸の列）
fn reduced(mut a: Vec<Rat>, m: usize, n: usize) -> Option<(Vec<Rat>, Vec<usize>)> {
    let mut pivots = Vec::new();
    for c in 0..n {
        let r = pivots.len();
        let Some(p) = (r..m).find(|&i| !a[i * n + c].is_zero()) else { continue };
        for k in 0..n {
            a.swap(r * n + k, p * n + k);
        }
        let d = a[r * n + c].clone();
        for k in 0..n {
            a[r * n + k] = a[r * n + k].div(&d)?;
        }
        for i in (0..m).filter(|i| *i != r) {
            let f = a[i * n + c].clone();
            if f.is_zero() {
                continue;
            }
            for k in 0..n {
                a[i * n + k] = a[i * n + k].add(&f.mul(&a[r * n + k])?.neg())?;
            }
        }
        pivots.push(c);
    }
    Some((a, pivots))
}

/// 厳密値の道（`exact/convert.rs`）に渡す式: 有理数の行列（スライダーなし）の特異値・条件数・スペクトル半径を、根号の式に。
/// 短い辺が 2 まで（スペクトル半径は、いちばん大きい固有値が 2 次までの因数の根のとき）。自分の命令でなければ None
pub(crate) fn exact_form(op: &str, args: &[Expr], params: &crate::eval::Params) -> Option<Result<Expr, String>> {
    // 行列の ‖A‖・‖A‖_p（ベクトル・関数のノルムは、ほかの道）
    let shape = |e: &Expr| matches!(crate::expand::isolated(|| crate::expand::matrix_value(e, params)), Ok(Some((_, c, _))) if c > 1);
    let (op, args) = match (op, args) {
        ("norm", [a]) if shape(a) => ("sigmamax", &args[..1]),
        ("lpnorm", [a, p]) if shape(a) => match power(p)? {
            Power::Two => ("sigmamax", &args[..1]),
            p => return Some(exact_entries(a, p, params).ok_or_else(|| "この行列のノルムは、まだ厳密に計算できません".into())),
        },
        _ => (op, args),
    };
    if !matches!(op, "sigmamin" | "sigmamax" | "cond" | "specrad") {
        return None;
    }
    let hard = || Some(Err("この行列の特異値・固有値は、まだ厳密に計算できません".into()));
    let Ok(Some((rows, cols, items))) = crate::expand::matrix_value(&args[0], params) else { return hard() };
    if items.iter().any(uses_i) {
        return hard();
    }
    let Some(a) = Matrix::from_items(rows, cols, &items, params) else { return hard() };
    let Some(q) = a.rationals() else { return hard() };
    let frac = fraction;
    let short = rows.min(cols);
    let dot = |p: usize, r: usize| {
        let at = |p: usize, i: usize| if rows == short { &q[p * cols + i] } else { &q[i * cols + p] };
        (0..rows.max(cols)).try_fold(Rat::zero(), |s, i| s.add(&at(p, i).mul(at(r, i))?))
    };
    let form = || -> Option<Expr> {
        let two = Rat::new(2, 1)?;
        if op == "specrad" {
            if (rows, cols) != (2, 2) {
                return if rows == cols { super::radius::of(rows, &q)?.1 } else { None };
            }
            let t = q[0].add(&q[3])?;
            let d = q[0].mul(&q[3])?.add(&q[1].mul(&q[2])?.neg())?;
            let delta = t.mul(&t)?.add(&d.mul(&Rat::new(4, 1)?)?.neg())?;
            let size = frac(&if t.f() < 0.0 { t.neg() } else { t })?;
            return Some(if delta.f() >= 0.0 { half(plus(size, call(Func::Sqrt, frac(&delta)?))) } else { call(Func::Sqrt, frac(&d)?) });
        }
        let total = (0..short).try_fold(Rat::zero(), |s, p| s.add(&dot(p, p)?))?;
        if short == 1 {
            return Some(if op == "cond" { num(1.0) } else { call(Func::Sqrt, frac(&total)?) });
        }
        if short != 2 {
            return None;
        }
        // σ² = (T ± √(T² − 4G))/2（G は内積の行列の行列式）
        let g = dot(0, 0)?.mul(&dot(1, 1)?)?.add(&dot(0, 1)?.mul(&dot(0, 1)?)?.neg())?;
        let split = call(Func::Sqrt, frac(&total.mul(&total)?.add(&g.mul(&Rat::new(4, 1)?)?.neg())?)?);
        let side = |up: bool| Some(call(Func::Sqrt, bin(BinOp::Div, bin(if up { BinOp::Add } else { BinOp::Sub }, frac(&total)?, split.clone()), frac(&two)?)));
        match op {
            "sigmamin" if g.is_zero() => Some(ZERO),
            "sigmamin" => side(false),
            "sigmamax" => side(true),
            _ if g.is_zero() => None,
            // σ₁/σ₂ = σ₁²/√G
            _ => Some(bin(BinOp::Div, half(plus(frac(&total)?, split.clone())), call(Func::Sqrt, frac(&g)?))),
        }
    };
    match form() {
        Some(e) => Some(Ok(e)),
        None => hard(),
    }
}

/// 厳密値の道に渡す式: 単位球の上の $\lVert Av\rVert$ の上限・下限（`@supof` など）。この形でなければ None
pub(crate) fn exact_extreme(op: &str, args: &[Expr], params: &crate::eval::Params) -> Option<Result<Expr, String>> {
    use crate::parser::Formula;
    use crate::relation::optimum::ball;
    let [Expr::Cond(f)] = args else { return None };
    let Formula::Set(s) = &**f else { return None };
    let Some(r) = ball::of_set(s, params) else { return crate::relation::optimum::rayleigh::exact(op, s, params).map(Ok) };
    let up = matches!(op, "supof" | "maxof");
    if !r.exact(up) || op == "maxof" && r.ball == Some(ball::Ball::Solid(true)) {
        return None;
    }
    let short = r.map.rows.min(r.map.cols);
    // 核の向きは 0
    if !up && (r.map.cols > r.map.rows || r.map.reduce_exact().is_some_and(|a| a.pivots.len() < short)) {
        return Some(Ok(ZERO));
    }
    // スライダーの今の値が短い小数なら、その分数（ほかの行列の命令と同じ）
    let q = r.map.rationals().or_else(|| Matrix::new(r.map.rows, r.map.cols, r.map.a.clone()).rationals())?;
    let m = Expr::Matrix { rows: r.map.rows, cols: r.map.cols, items: q.iter().map(fraction).collect::<Option<_>>()? };
    exact_form(if up { "sigmamax" } else { "sigmamin" }, &[m], params)
}

/// 有理数の行列の、成分から決まるノルム
fn exact_entries(a: &Expr, p: Power, params: &crate::eval::Params) -> Option<Expr> {
    let (rows, cols, items) = crate::expand::matrix_value(a, params).ok()??;
    let q = Matrix::from_items(rows, cols, &items, params)?.rationals()?;
    let total = |v: &mut dyn Iterator<Item = Rat>| -> Option<Rat> { let mut s = Rat::zero(); for r in v { s = s.add(&r)?; } Some(s) };
    if p == Power::Frobenius {
        let squares = q.iter().map(|r| r.mul(r)).collect::<Option<Vec<_>>>()?;
        return Some(call(Func::Sqrt, fraction(&total(&mut squares.into_iter())?)?));
    }
    let size = |r: &Rat| if r.f() < 0.0 { r.neg() } else { r.clone() };
    let (lines, across) = if p == Power::One { (cols, rows) } else { (rows, cols) };
    let sums = (0..lines).map(|k| total(&mut (0..across).map(|j| size(&q[if p == Power::One { j * cols + k } else { k * cols + j }])))).collect::<Option<Vec<_>>>()?;
    fraction(sums.iter().max_by(|a, b| a.f().total_cmp(&b.f()))?)
}

/// 分数の式（分子と分母が、f64 の整数でちょうど表せるときだけ）
pub(crate) fn fraction(r: &Rat) -> Option<Expr> {
    let v = r.f();
    let whole = |v: f64| v.fract() == 0.0 && v.abs() < 9e15;
    if whole(v) {
        return (Rat::new(v as i128, 1)? == *r).then_some(num(v));
    }
    let part = |b: String| b.parse::<f64>().ok().filter(|v| v.abs() < 9e15);
    let (n, d) = (part(r.0.numerator().to_string())?, part(r.0.denominator().to_string())?);
    Some(bin(BinOp::Div, num(n), num(d)))
}
