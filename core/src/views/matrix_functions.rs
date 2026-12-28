//! 式の中の行列の関数（文書 37 の LN4）: $e^{tA}$・$\sin A$・$\cos A$・$\sqrt A$・$A^{1/2}$・$\ln A$ と、関数に行列を入れた $p(A)$。
//!
//! - 行列を $sA$（s は t などの文字の式、A は数とスライダー）と分け、A の固有値ごとの射影から、成分を
//!   $\sum c\,s^je^{ps}\cos(qs)$ の形の式にする。t は式のまま残るので、▶・曲線・微分がそのまま使える
//! - A が有理数なら、どの固有値が重なるかをちょうど決める（[`crate::exact::matfun::split`]）。ほかの数は、固有値が離れているときだけ小数で
//! - $p(A)$ は、p を多項式として係数に直してから行列を入れる。$p(t)=\det(tI-A)$ に $t=A$ を字のまま入れて $\det(AI-A)=0$ としない
//!
//! 文字も t も無い $e^A$ は、文書 35 の DT2 が受け持つ（[`exponent`] は None を返す）。

use crate::diff::{add, div, mul, neg};
use crate::eval::Params;
use crate::exact::{matfun, Budget, Stop};
use crate::expand::linalg::{identity_multiple, Mat};
use crate::expand::{Expander, Val};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};

type Z = (f64, f64);

fn num(v: f64) -> Expr {
    if v < 0.0 { Expr::Neg(Box::new(Expr::Num(-v))) } else { Expr::Num(v + 0.0) }
}

fn call(f: Func, x: Expr) -> Expr {
    Expr::Call(f, vec![x])
}

/// 係数の仕事の量（8 次の行列で足りる）
const WORK: u64 = 20_000_000;

/// $f(sA)$ の材料: 固有値 α・$(A-\alpha I)^jZ_\alpha$ の j と成分。共役な組は虚部が正のものだけ
struct Pieces {
    s: Expr,
    parts: Vec<(Z, usize, Vec<Z>)>,
}

/// 成分を、数（とスライダー）の倍と、文字の因子に分ける
fn separate(e: &Expr, params: &Params, coef: &mut Expr, rest: &mut Vec<Expr>) {
    let fixed = |e: &Expr| crate::expand::numbers(std::slice::from_ref(e), params).is_some();
    match e {
        e if fixed(e) => *coef = mul(coef.clone(), e.clone()),
        Expr::Neg(a) => {
            *coef = neg(coef.clone());
            separate(a, params, coef, rest);
        }
        Expr::Bin(BinOp::Mul, a, b) => {
            separate(a, params, coef, rest);
            separate(b, params, coef, rest);
        }
        Expr::Bin(BinOp::Div, a, b) if fixed(b) => {
            *coef = div(coef.clone(), (**b).clone());
            separate(a, params, coef, rest);
        }
        e => rest.push(e.clone()),
    }
}

/// $M=sA$ と分ける（s, A の成分の式）。成分ごとに文字の因子が違えば None
fn scaled(m: &Mat, params: &Params) -> Option<(Expr, Vec<Expr>)> {
    let mut common: Option<Vec<Expr>> = None;
    let mut out = Vec::new();
    for e in &m.items {
        let (mut coef, mut rest) = (Expr::Num(1.0), Vec::new());
        separate(e, params, &mut coef, &mut rest);
        if crate::expand::numbers(std::slice::from_ref(&coef), params)? == [0.0] {
            out.push(Expr::Num(0.0));
            continue;
        }
        rest.sort_by_cached_key(|e| format!("{e:?}"));
        if *common.get_or_insert_with(|| rest.clone()) != rest {
            return None;
        }
        out.push(coef);
    }
    let s = common.unwrap_or_default().into_iter().reduce(mul).unwrap_or(Expr::Num(1.0));
    Some((s, out))
}

fn stopped(s: Stop) -> String {
    match s {
        Stop::NotFound(s) | Stop::NotExist(s) => s,
        Stop::TimeUp => "計算が大きすぎます".into(),
    }
}

/// 有理数だけなら、その行列の固有値の分解
pub(crate) fn exact_eigen(items: &[Expr], n: usize, params: &Params) -> Option<Result<crate::exact::eigen::Eigen, String>> {
    let a = items.iter().map(|e| crate::linalg::rational_value(e, params).map(|q| crate::exact::term::Term::Num(q.0))).collect::<Option<Vec<_>>>()?;
    Some(crate::exact::eigen::eigen(&crate::exact::matrix::EMat { rows: n, cols: n, a }, crate::exact::eigen::MAX_EIG, &Budget::new(WORK)).map_err(stopped))
}

fn pieces(m: &Mat, f: &matfun::MatFn, params: &Params) -> Result<Option<Pieces>, String> {
    let n = m.rows;
    let Some((s, a)) = scaled(m, params) else { return Ok(None) };
    let once = matches!(f, matfun::MatFn::Sqrt | matfun::MatFn::Ln);
    if once && s != Expr::Num(1.0) {
        return Ok(None);
    }
    crate::expand::mark_numeric();
    if let Some(e) = exact_eigen(&a, n, params) {
        let e = e?;
        let budget = Budget::new(WORK);
        matfun::exists(f, &e, &budget).map_err(stopped)?;
        let split = matfun::split(&e, &budget).map_err(stopped)?;
        let values = matfun::eigenvalues(&e).ok_or("固有値を小数で求められませんでした")?;
        let mut parts = Vec::new();
        for (g, alpha) in values.into_iter().filter(|(_, z)| z.1 >= 0.0) {
            let part = &split[g];
            parts.extend((0..part.powers.len()).map(|j| (alpha, j, part.value(j, alpha))));
        }
        return Ok(Some(Pieces { s, parts }));
    }
    // 有理数でない数: 固有値が離れていれば、射影 Π (A − μI)/(λ − μ)
    let v = crate::expand::numbers(&a, params).ok_or("行列の成分の値を計算できません")?;
    let size = v.iter().fold(0.0f64, |s, x| s.max(x.abs()));
    let z: Vec<Z> = v.iter().map(|x| (*x, 0.0)).collect();
    let mut ev = fieldnum::matrices::eigenvalues(n, &z).ok_or("固有値を小数で求められませんでした")?;
    ev.iter_mut().for_each(|e| if e.1.abs() < 1e-9 * size { e.1 = 0.0 });
    let far = |x: Z, y: Z| (x.0 - y.0).hypot(x.1 - y.1);
    // 対称行列は必ず対角化できるので、重なった固有値をまとめてよい
    let symmetric = (0..n * n).all(|k| (v[k] - v[k % n * n + k / n]).abs() <= 1e-13 * size);
    if symmetric {
        ev.sort_by(|a, b| a.0.total_cmp(&b.0));
        ev.dedup_by(|a, b| far(*a, *b) < 1e-8 * size);
    }
    for (i, x) in ev.iter().enumerate() {
        if ev[..i].iter().any(|y| far(*x, *y) < 1e-6 * size) {
            return Err("固有値が近すぎて、行列の関数を小数では決められません（成分を整数か分数で書くと、正確に決まります）".into());
        }
        if once && x.0.hypot(x.1) < 1e-9 * size.max(1e-300) {
            return Err("固有値 0 かどうかを、小数では決められません（成分を整数か分数で書いてください）".into());
        }
    }
    let times = |p: &[Z], q: &[Z]| -> Vec<Z> {
        (0..n * n).map(|k| (0..n).fold((0.0, 0.0), |s: Z, l| { let (x, y) = (p[k / n * n + l], q[l * n + k % n]); (s.0 + x.0 * y.0 - x.1 * y.1, s.1 + x.0 * y.1 + x.1 * y.0) })).collect()
    };
    let one: Vec<Z> = (0..n * n).map(|k| (f64::from(u8::from(k / n == k % n)), 0.0)).collect();
    let mut parts = Vec::new();
    for x in ev.iter().filter(|x| x.1 >= 0.0) {
        let mut p = one.clone();
        for y in ev.iter().filter(|y| *y != x) {
            let (d, r) = ((x.0 - y.0, x.1 - y.1), far(*x, *y).powi(2));
            let step: Vec<Z> = (0..n * n).map(|k| { let c = (z[k].0 - y.0 * one[k].0, z[k].1 - y.1 * one[k].0); ((c.0 * d.0 + c.1 * d.1) / r, (c.1 * d.0 - c.0 * d.1) / r) }).collect();
            p = times(&p, &step);
        }
        parts.push((*x, 0, p));
    }
    Ok(Some(Pieces { s, parts }))
}

/// 成分を式に: $\frac{1}{j!}\frac{d^j}{dx^j}f(sx)|_{x=\alpha}\cdot c$ の和（共役な組は実部の 2 倍）
fn assemble(f: &matfun::MatFn, p: &Pieces, n: usize) -> Vec<Expr> {
    use matfun::MatFn as F;
    let size = p.parts.iter().flat_map(|x| &x.2).fold(0.0f64, |s, c| s.max(c.0.abs()).max(c.1.abs()));
    let mut out: Vec<Expr> = vec![Expr::Num(0.0); n * n];
    for ((re, im), j, coef) in &p.parts {
        let (re, im, j) = (*re, *im, *j);
        let pair = im != 0.0;
        let factorial: f64 = (1..=j).map(|k| k as f64).product();
        // f の値を、式の実部・虚部 (x, y) で。x·c.0 − y·c.1 が実部
        let at = |c: f64| if c == 0.0 { Expr::Num(0.0) } else { mul(num(c), p.s.clone()) };
        let (x, y): (Expr, Expr) = match f {
            F::Exp => {
                let e = if re == 0.0 { Expr::Num(1.0) } else { call(Func::Exp, at(re)) };
                if pair { (mul(e.clone(), call(Func::Cos, at(im))), mul(e, call(Func::Sin, at(im)))) } else { (e, Expr::Num(0.0)) }
            }
            F::Sin | F::Cos | F::Sinh | F::Cosh => {
                let round = matches!(f, F::Sin | F::Cos);
                let turn = j + usize::from(matches!(f, F::Cos | F::Cosh));
                let (s, c, sh, ch) = if round { (Func::Sin, Func::Cos, Func::Sinh, Func::Cosh) } else { (Func::Sinh, Func::Cosh, Func::Sin, Func::Cos) };
                let odd = turn % 2 == 1;
                let main = call(if odd { c } else { s }, at(re));
                let sign = |e: Expr, minus: bool| if minus { neg(e) } else { e };
                let minus = round && turn % 4 >= 2;
                if pair {
                    let other = call(if odd { s } else { c }, at(re));
                    // sin(a+bi) = sin a cosh b + i cos a sinh b、cos(a+bi) = cos a cosh b − i sin a sinh b、sinh・cosh は符号が全部 +
                    (sign(mul(main, call(ch, at(im))), minus), sign(mul(other, call(sh, at(im))), minus != (round && odd)))
                } else {
                    (sign(main, minus), Expr::Num(0.0))
                }
            }
            F::Sqrt | F::Ln | F::Power(_) => {
                let (r, t) = (re.hypot(im), im.atan2(re));
                let value = |k: f64, a: f64| (num(k * a.cos()), num(if (a.sin()).abs() < 1e-15 { 0.0 } else { k * a.sin() }));
                let turn = -(j as f64) * t;
                match f {
                    F::Ln if j == 0 => (num(r.ln()), num(t)),
                    F::Ln => value(if j % 2 == 1 { 1.0 } else { -1.0 } * factorial / j as f64 * r.powi(-(j as i32)), turn),
                    _ if r == 0.0 => (Expr::Num(0.0), Expr::Num(0.0)),
                    _ => value((0..j).map(|i| 0.5 - i as f64).product::<f64>() * r.powf(0.5 - j as f64), 0.5 * t + turn),
                }
            }
        };
        let scale = if j == 0 { Expr::Num(1.0) } else { (0..j).fold(num(1.0 / factorial), |e, _| mul(e, p.s.clone())) };
        for (k, c) in coef.iter().enumerate() {
            let clean = |v: f64| if v.abs() <= 1e-14 * size { 0.0 } else { v };
            let (a, b) = (clean(c.0), clean(c.1));
            if a == 0.0 && b == 0.0 {
                continue;
            }
            let part = |e: &Expr, v: f64| if v == 0.0 { Expr::Num(0.0) } else { mul(num(v), e.clone()) };
            let term = if pair {
                add(part(&x, 2.0 * a), part(&y, -2.0 * b))
            } else if matches!(&y, Expr::Num(v) if *v == 0.0) {
                part(&x, a)
            } else {
                // 負の固有値の √・ln は虚部が残る
                add(part(&x, a), mul(part(&y, a), Expr::Const(Constant::I)))
            };
            out[k] = add(out[k].clone(), mul(scale.clone(), term));
        }
    }
    out
}

/// 文字のままでは値を書けないときの誤りの頭
pub(crate) const NO_LETTERS: &str = "文字の入った行列の指数関数は、tA";

/// 文字の入った行列の指数関数（対角の等しい三角・対角・2 次）
fn letters(x: &mut Expander, m: &Mat) -> Result<Mat, String> {
    let n = m.rows;
    let zero = |e: &Expr| matches!(e, Expr::Num(v) if *v == 0.0);
    let none = |f: &dyn Fn(usize, usize) -> bool| (0..n * n).all(|k| !f(k / n, k % n) || zero(&m.items[k]));
    let make = |items: Vec<Expr>| Mat { rows: n, cols: n, items };
    if none(&|i, j| i != j) {
        return Ok(make((0..n * n).map(|k| if k / n == k % n { call(Func::Exp, m.items[k].clone()) } else { Expr::Num(0.0) }).collect()));
    }
    if (none(&|i, j| i > j) || none(&|i, j| i < j)) && (1..n).all(|i| m.at(i, i) == m.at(0, 0)) {
        let nil = make((0..n * n).map(|k| if k / n == k % n { Expr::Num(0.0) } else { m.items[k].clone() }).collect());
        let (mut sum, mut term) = (Mat::identity(n), Mat::identity(n));
        for k in 1..n {
            term = term.times(&nil)?;
            term.items.iter_mut().for_each(|e| if !zero(e) && k > 1 { *e = div(e.clone(), Expr::Num(k as f64)) });
            sum.items = sum.items.iter().zip(&term.items).map(|(a, b)| add(a.clone(), b.clone())).collect();
        }
        let size = call(Func::Exp, m.at(0, 0).clone());
        sum.items.iter_mut().for_each(|e| *e = mul(size.clone(), e.clone()));
        return Ok(sum);
    }
    if n != 2 {
        return Err("文字の入った行列の指数関数は、tA（A は数とスライダーの行列）・2 次の行列・対角の等しい三角行列で計算できます".into());
    }
    // e^M = e^τ (C I + S (M − τI))、w = ((a − d)/2)² + bc、C = cosh√w・S = sinh√w/√w（w < 0 なら cos・sin、w = 0 なら 1）
    let (a, b, c, d) = (m.at(0, 0).clone(), m.at(0, 1).clone(), m.at(1, 0).clone(), m.at(1, 1).clone());
    let half = |e: Expr| div(e, Expr::Num(2.0));
    let gap = half(add(a.clone(), neg(d.clone())));
    let w = add(mul(gap.clone(), gap.clone()), mul(b.clone(), c.clone()));
    let case = |name: &str, v: Expr| Expr::Op { op: "case".into(), args: vec![v, Expr::Op { op: format!("rel:{name}"), args: vec![w.clone(), Expr::Num(0.0)] }] };
    let (up, down) = (call(Func::Sqrt, w.clone()), call(Func::Sqrt, neg(w.clone())));
    let mut cases = |p: Expr, q: Expr| x.scalar(&Expr::Op { op: "cases".into(), args: vec![case(">", p), case("<", q), Expr::Op { op: "case".into(), args: vec![Expr::Num(1.0)] }] });
    let big = cases(call(Func::Cosh, up.clone()), call(Func::Cos, down.clone()))?;
    let slope = cases(div(call(Func::Sinh, up.clone()), up), div(call(Func::Sin, down.clone()), down))?;
    let size = call(Func::Exp, half(add(a, d)));
    let on = |g: Expr| mul(size.clone(), add(big.clone(), mul(g, slope.clone())));
    let off = |e: Expr| mul(size.clone(), mul(e, slope.clone()));
    Ok(Mat { rows: 2, cols: 2, items: vec![on(gap.clone()), off(b), off(c), on(neg(gap))] })
}

/// 式 `e`（[`letters`] の $\cosh\sqrt w$ の場合分けが入ったものだけ）の、`v` → `at` の極限。桁落ちの無い $at\pm2^{-3},\dots,at\pm2^{-9}$ の値だけを使い、
/// 左右の平均（刻みの偶関数）をリチャードソンの外挿で。左右が離れたまま・外挿がそろわなければ `None`
pub(crate) fn quotient_limit(e: &Expr, v: &str, at: f64, params: &Params) -> Option<f64> {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|n| {
        found.set(found.get() || matches!(n, Expr::Call(Func::Cosh, _)));
        None
    });
    if !found.get() {
        return None;
    }
    let steps: Vec<f64> = (3..10).map(|j| 2f64.powi(-j)).collect();
    let at_points = |sign: f64| super::measure::numbers(e, v, &steps.iter().map(|h| at + sign * h).collect::<Vec<_>>(), params);
    let (right, left) = (at_points(1.0)?, at_points(-1.0)?);
    if right.iter().chain(&left).any(|v| !v.is_finite()) {
        return None;
    }
    let mut row: Vec<f64> = Vec::new();
    let mut best = Vec::new();
    for (p, m) in right.iter().zip(&left) {
        let mut now = vec![0.5 * (p + m)];
        for (k, old) in row.iter().enumerate() {
            let by = 4f64.powi(k as i32 + 1);
            now.push((by * now[k] - old) / (by - 1.0));
        }
        best.push(*now.last()?);
        row = now;
    }
    let (a, b) = (best[best.len() - 1], best[best.len() - 2]);
    let size = 1.0 + right.iter().chain(&left).fold(0.0f64, |m, v| m.max(v.abs()));
    // 左右の差は、刻みと一緒に半分ずつになる
    let closing = right.iter().zip(&left).map(|(p, m)| (p - m).abs()).collect::<Vec<_>>().windows(2).all(|w| w[1] <= 0.75 * w[0] || w[1] <= 1e-11 * size);
    let v = if a.abs() < 1e-11 * size { 0.0 } else { a };
    (closing && (a - b).abs() <= 1e-10 * size).then_some(v)
}

fn value(x: &mut Expander, f: matfun::MatFn, m: &Mat) -> Result<Expr, String> {
    if m.rows != m.cols {
        return Err(format!("行列の関数は、正方行列で使います（{}です）", m.describe()));
    }
    let params = x.params;
    let Some(p) = pieces(m, &f, params)? else {
        return match f {
            matfun::MatFn::Exp => letters(x, m).map(Mat::into_expr),
            _ => Err("この行列の関数は、tA（A は数とスライダーの行列）の形で計算できます".into()),
        };
    };
    let items = assemble(&f, &p, m.rows);
    if matches!(f, matfun::MatFn::Sqrt | matfun::MatFn::Ln) {
        let name = if f == matfun::MatFn::Sqrt { "√A" } else { "ln A" };
        crate::expand::add_note(&if p.parts.iter().any(|q| q.0 .0 < 0.0 && q.0 .1 == 0.0) {
            format!("{name} は主値です（負の固有値があるので、成分は実数になりません）")
        } else {
            format!("{name} は主値です（{}）", if f == matfun::MatFn::Sqrt { "固有値の実部が 0 以上の平方根" } else { "固有値の虚部が −π から π の対数" })
        });
    }
    Ok(Mat { rows: m.rows, cols: m.cols, items }.into_expr())
}

/// 行列を入れた関数 `sin A`・`exp(tA)`・`√A`。行列の関数にしない名前なら None（$e^A$ は [`exponent`]）
pub(crate) fn applied(x: &mut Expander, f: Func, written: &Expr, m: &Mat) -> Option<Result<Expr, String>> {
    if m.cols == 1 {
        return None;
    }
    match matfun::MatFn::of(f)? {
        matfun::MatFn::Exp => exponent(x, written, m),
        f => Some(value(x, f, m)),
    }
}

/// $e^{tA}$（`written` は肩の式）。文字もスライダーも書いていない $e^A$ は None（文書 35 の DT2）
pub(crate) fn exponent(x: &mut Expander, written: &Expr, m: &Mat) -> Option<Result<Expr, String>> {
    let mut names = Vec::new();
    written.collect_vars(&mut names);
    names.retain(|n| !crate::expand::is_defined(n));
    if names.is_empty() && crate::expand::numbers(&m.items, x.params).is_some() {
        return None;
    }
    Some(value(x, matfun::MatFn::Exp, m))
}

/// $A^{1/2}$・$A^{-1/2}$
pub(crate) fn half_power(x: &mut Expander, exponent: &Expr, m: &Mat) -> Option<Result<Expr, String>> {
    let k = crate::expand::numbers(std::slice::from_ref(&x.scalar(exponent).ok()?), x.params)?[0];
    if k.abs() != 0.5 || m.cols == 1 {
        return None;
    }
    Some(value(x, matfun::MatFn::Sqrt, m).and_then(|r| match Mat::of(&r) {
        Some(r) if k < 0.0 => r.inverse().map(Mat::into_expr),
        _ => Ok(r),
    }))
}

// ---------------------------------------------------------------------------
// 多項式に行列を入れる
// ---------------------------------------------------------------------------

/// 式が t の多項式か（t の入る所が、和・積・自然数乗・数での割り算・`tI`・行列式・トレースだけか）。
/// `scalar` は、t を数と読まなければならない所（`tI`・定数項）を見つけたら立てる
fn polynomial(e: &Expr, t: &str, scalar: &std::cell::Cell<bool>) -> bool {
    if !e.uses_var(t) {
        return true;
    }
    if identity_multiple(e).is_some() {
        scalar.set(true);
        return true;
    }
    match e {
        Expr::Var(_) => true,
        Expr::Neg(a) => polynomial(a, t, scalar),
        Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => {
            // t を含む項と、行列でない定数の項の和
            if a.uses_var(t) != b.uses_var(t) {
                let fixed = if a.uses_var(t) { b } else { a };
                if identity_multiple(fixed).is_none() && !any_matrix(fixed) {
                    scalar.set(true);
                }
            }
            polynomial(a, t, scalar) && polynomial(b, t, scalar)
        }
        Expr::Bin(BinOp::Mul, a, b) => polynomial(a, t, scalar) && polynomial(b, t, scalar),
        Expr::Bin(BinOp::Div, a, b) => !b.uses_var(t) && polynomial(a, t, scalar),
        Expr::Bin(BinOp::Pow, a, b) => matches!(**b, Expr::Num(k) if k >= 0.0 && k.fract() == 0.0) && polynomial(a, t, scalar),
        // det(tI − A)。t が行列そのものの det(M)・tr(M) + 1 は、多項式と読まない
        Expr::Op { op, args } if op == "det" || op == "tr" => {
            let inner = std::cell::Cell::new(false);
            let ok = args.iter().all(|a| polynomial(a, t, &inner)) && inner.get();
            scalar.set(scalar.get() || ok);
            ok
        }
        Expr::Matrix { items, .. } => {
            scalar.set(true);
            items.iter().all(|a| polynomial(a, t, scalar))
        }
        _ => false,
    }
}

/// 行列の値になる名前・行列の書き方があるか
fn any_matrix(e: &Expr) -> bool {
    let found = std::cell::Cell::new(matches!(e, Expr::Matrix { .. }));
    let mut names = Vec::new();
    e.collect_vars(&mut names);
    e.rewrite(&|e| {
        if matches!(e, Expr::Matrix { .. }) {
            found.set(true);
        }
        None
    });
    found.get() || names.iter().any(|n| crate::expand::is_matrix_name(n))
}

/// 引数 1 つの関数の本体が、行列を入れるときに「t の多項式」と読む本体か
pub(crate) fn takes_matrix_as_polynomial(body: &Expr, t: &str) -> bool {
    let scalar = std::cell::Cell::new(false);
    body.uses_var(t) && polynomial(body, t, &scalar) && scalar.get()
}

/// 展開した式の、t の係数（低い次数から）
pub(crate) fn coefficients(e: &Expr, t: &str) -> Option<Vec<Expr>> {
    if !e.uses_var(t) {
        return Some(vec![e.clone()]);
    }
    let times = |a: &[Expr], b: &[Expr]| {
        let mut out = vec![Expr::Num(0.0); a.len() + b.len() - 1];
        for (i, x) in a.iter().enumerate() {
            for (j, y) in b.iter().enumerate() {
                out[i + j] = add(out[i + j].clone(), mul(x.clone(), y.clone()));
            }
        }
        out
    };
    Some(match e {
        Expr::Var(_) => vec![Expr::Num(0.0), Expr::Num(1.0)],
        Expr::Neg(a) => coefficients(a, t)?.into_iter().map(neg).collect(),
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            let (a, b) = (coefficients(a, t)?, coefficients(b, t)?);
            let get = |v: &[Expr], k: usize| v.get(k).cloned().unwrap_or(Expr::Num(0.0));
            (0..a.len().max(b.len())).map(|k| add(get(&a, k), if *op == BinOp::Sub { neg(get(&b, k)) } else { get(&b, k) })).collect()
        }
        Expr::Bin(BinOp::Mul, a, b) => times(&coefficients(a, t)?, &coefficients(b, t)?),
        Expr::Bin(BinOp::Div, a, b) if !b.uses_var(t) => coefficients(a, t)?.into_iter().map(|c| div(c, (**b).clone())).collect(),
        Expr::Bin(BinOp::Pow, a, b) => match **b {
            Expr::Num(k) if (0.0..=64.0).contains(&k) && k.fract() == 0.0 => {
                let a = coefficients(a, t)?;
                (0..k as usize).fold(vec![Expr::Num(1.0)], |s, _| times(&s, &a))
            }
            _ => return None,
        },
        _ => return None,
    })
}

/// 係数の並び（低い次数から）の多項式に、行列を入れる
pub(crate) fn at_matrix(c: &[Expr], m: &Mat) -> Result<Mat, String> {
    let n = m.rows;
    if n != m.cols {
        return Err(format!("多項式に入れる行列は、正方行列にしてください（{}です）", m.describe()));
    }
    let mut out = Mat { rows: n, cols: n, items: vec![Expr::Num(0.0); n * n] };
    for c in c.iter().rev() {
        out = out.times(m)?;
        for i in 0..n {
            out.items[i * n + i] = add(out.items[i * n + i].clone(), c.clone());
        }
        if out.node_count() > 20_000 {
            return Err("行列を入れた多項式の式が大きくなりすぎます".into());
        }
    }
    Ok(out)
}

/// 和・積の項の単位行列 I を数 1 に（$X^2-5X+6I$）。$\det(tI-A)$ などの中の I は行列のまま
fn ones(e: &Expr) -> Expr {
    match e {
        Expr::Var(v) if v == "I" => Expr::Num(1.0),
        Expr::Neg(a) => Expr::Neg(Box::new(ones(a))),
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div), a, b) => Expr::Bin(*op, Box::new(ones(a)), Box::new(ones(b))),
        _ => e.clone(),
    }
}

/// $p(A)$（引数 1 つの関数に、2 列以上の行列を渡した）。多項式と読まない本体なら None
pub(crate) fn polynomial_at(x: &mut Expander, name: &str, body: &Expr, t: &str, m: &Mat) -> Option<Result<Val, String>> {
    if m.cols == 1 {
        return None;
    }
    // tr(X)I + X² の tr(X)・det(X) は、入れた行列の跡・行列式（数）
    let body = &body.rewrite(&|e| match e {
        Expr::Op { op, args } if matches!(args.as_slice(), [Expr::Var(v)] if v == t) && m.rows == m.cols => match op.as_str() {
            "tr" => m.trace().ok(),
            "det" => m.det().ok(),
            _ => None,
        },
        _ => None,
    });
    if !takes_matrix_as_polynomial(body, t) {
        return None;
    }
    const HELD: &str = "#p";
    let unit = !x.params.contains_key("I") && !crate::expand::is_defined("I");
    let held = if unit { ones(body) } else { body.clone() }.substitute(&|v: &str| (v == t).then(|| Expr::Var(HELD.into())));
    Some(x.scalar(&held).and_then(|e| {
        let c = coefficients(&e, HELD).ok_or_else(|| format!("{name} を多項式に直せないので、行列を入れられません"))?;
        crate::expand::add_note(&format!("{name} に行列を入れました（定数項は単位行列の倍）"));
        Ok(Val::S(at_matrix(&c, m)?.into_expr()))
    }))
}

// ---------------------------------------------------------------------------
// χ_A(t)・m_A(t)
// ---------------------------------------------------------------------------

/// `chi_A`・`m_A`（A は行列の定義）で、同じ名前の定義・スライダーが無ければ、(最小多項式か, 行列の名前)
pub(crate) fn named(name: &str) -> Option<(bool, &str)> {
    let (least, a) = match (name.strip_prefix("chi_"), name.strip_prefix("m_")) {
        (Some(a), _) => (false, a),
        (_, Some(a)) => (true, a),
        _ => return None,
    };
    (a.len() == 1 && crate::expand::is_matrix_name(a) && !crate::expand::is_defined(name) && !crate::expand::is_slider(name)).then_some((least, a))
}

/// 名前の多項式の係数（低い次数から）
fn named_coefficients(x: &mut Expander, name: &str) -> Result<Vec<Expr>, String> {
    let (least, a) = named(name).ok_or_else(|| format!("{name} は定義されていません"))?;
    let value = x.scalar(&Expr::Var(a.into()))?;
    let m = Mat::of(&value).ok_or_else(|| format!("{a} は行列ではありません"))?;
    let n = m.rows;
    if n != m.cols {
        return Err(format!("固有多項式・最小多項式は、正方行列で決まります（{a} は{}です）", m.describe()));
    }
    if least {
        let e = exact_eigen(&m.items, n, x.params).ok_or("最小多項式は、成分が整数か分数の行列で決まります（小数の誤差で変わるため）")??;
        crate::expand::numbers(&m.items, x.params);
        return Ok(matfun::minimal(&e.a, &Budget::new(WORK)).0.iter().map(|q| num(q.to_f64().value())).collect());
    }
    const HELD: &str = "#p";
    let shifted = Mat { rows: n, cols: n, items: (0..n * n).map(|k| if k / n == k % n { add(Expr::Var(HELD.into()), neg(m.items[k].clone())) } else { neg(m.items[k].clone()) }).collect() };
    coefficients(&shifted.det()?, HELD).ok_or_else(|| "固有多項式の式を作れません".into())
}

/// $\chi_A(t)$・$m_A(t)$ の値。t が行列なら、行列を入れた値
pub(crate) fn named_value(x: &mut Expander, name: &str, at: &Expr) -> Result<Expr, String> {
    let c = named_coefficients(x, name)?;
    let t = x.scalar(at)?;
    if let Some(m) = Mat::of(&t).filter(|m| m.cols > 1) {
        return at_matrix(&c, &m).map(Mat::into_expr);
    }
    if !matches!(t, Expr::Num(_)) && Mat::of(&t).is_some() {
        return Err(format!("{name} には、数か正方行列を入れてください"));
    }
    Ok(c.into_iter().rev().reduce(|s, c| add(mul(s, t.clone()), c)).unwrap_or(Expr::Num(0.0)))
}

/// $x'=Ax$・$\vec x'=A\vec x$（A は 2・3 次の行列の名前か、書いた行列）を、座標で書いた連立の微分方程式に直した文
pub(crate) fn vector_equation(source: &str, params: &Params) -> Option<String> {
    let (left, right) = source.split_once('=')?;
    let (left, right) = (left.trim(), right.trim());
    let x = left.strip_suffix("'")?.trim_end();
    if !matches!(x, "x" | "{vec_x}") {
        return None;
    }
    let a = right.strip_suffix(x)?.trim_end();
    let e = crate::parser::parse_with(a, &crate::expand::names()).ok()?;
    if !matches!(&e, Expr::Matrix { .. }) && !matches!(&e, Expr::Var(n) if crate::expand::is_matrix_name(n)) || crate::expand::is_defined(x.trim_matches(['{', '}'])) {
        return None;
    }
    let (rows, cols, _) = crate::expand::isolated(|| crate::expand::matrix_value(&e, params)).ok()??;
    match (rows, cols) {
        (2, 2) => Some(format!("⟦x';y'⟧=({a}) ⟦x;y⟧")),
        (3, 3) => Some(format!("⟦x';y';z'⟧=({a}) ⟦x;y;z⟧")),
        _ => None,
    }
}

/// 行 `{chi_A} (B)=…`・`m_(A)(B)=…`（A・B は、ほかの行で決めた大文字 1 つの名前）か。関数の定義でなく、多項式に行列を入れた等式
pub(crate) fn is_claim<'a>(line: &str, rows: impl Iterator<Item = &'a str> + Clone) -> bool {
    if !line.starts_with("{chi_") && !line.starts_with("m_(") {
        return false;
    }
    let t: String = line.chars().filter(|c| !matches!(c, ' ' | '{' | '}' | '(' | ')')).collect();
    let Some(rest) = t.strip_prefix("chi_").or_else(|| t.strip_prefix("m_")) else { return false };
    let c: Vec<char> = rest.chars().take(3).collect();
    let given = |n: char| rows.clone().any(|l| l.trim_start().strip_prefix(n).is_some_and(|l| l.trim_start().starts_with('=')));
    matches!(c.as_slice(), [a, b, '='] if a.is_ascii_uppercase() && b.is_ascii_uppercase() && given(*a) && given(*b))
}
