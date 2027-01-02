//! 中身の大きな値どうしが打ち消し合って、f64 の求積では桁の残らない定積分。
//!
//! $\int_{-4}^4\left(e^{x^3}-e^{-x^3}+10^{-7}\right)dx$ は $8\times10^{-7}$ だが、中身は $10^{27}$ まで大きくなるので、f64 で足すと
//! 丸めの残り $-8.6\times10^{11}$ が値に見える。丸めの大きさより値が小さいときは、高い精度の求積（[`crate::exact::hiprec`]）で計算し直す。

use crate::eval::{Params, Program};
use crate::exact::{hiprec, latex::to_engine, term_in, Budget};
use crate::parser::{BinOp, Expr};

/// 丸めの大きさが値のこの割合を超えたら、計算し直す（画面に出す桁が残らない）
const SHORT: f64 = 1e-9;
/// 高い精度の求積に使う仕事の量
const WORK: u64 = 1_500_000;

/// 区間 [a, b] の等間隔の点での、中身の大きさの平均
fn average(body: &Expr, var: &str, params: &Params, a: f64, b: f64) -> Option<f64> {
    const N: usize = 512;
    let xs: Vec<f64> = (0..N).map(|k| a + (b - a) * (k as f64 + 0.5) / N as f64).collect();
    let mut out = vec![num_complex::Complex64::default(); N];
    Program::compile_with(body, &[var], params).ok()?.eval_batch(&[&xs], &mut out);
    let sizes: Vec<f64> = out.iter().map(|v| v.norm()).filter(|v| v.is_finite()).collect();
    (!sizes.is_empty()).then(|| sizes.iter().sum::<f64>() / sizes.len() as f64)
}

/// 値 `v` を出した求積の、標本の大きさの最大 `largest` と区間 [a, b] から、丸めで桁の残らない値を直す。
/// 直せず、丸めの残りと区別できない値なら Err
pub(super) fn settle(v: f64, (largest, a, b): (f64, f64, f64), var: &str, (lo, hi): (&Expr, &Expr), body: &Expr, params: &Params) -> Result<f64, String> {
    let noise = |size: f64| 4.0 * f64::EPSILON * size * (b - a).abs();
    if noise(largest) <= SHORT * v.abs() {
        return Ok(v);
    }
    // 端や途中で限りなく大きくなる中身（1/x^0.97）は、いちばん大きい標本でなく、等間隔の点の平均で見る
    let Some(size) = average(body, var, params, a, b) else { return Ok(v) };
    let noise = noise(size);
    if !noise.is_finite() || noise <= SHORT * v.abs() {
        return Ok(v);
    }
    let sharp = |lo: &Expr, hi: &Expr, var: &str, body: &Expr| {
        let whole = Expr::Binder { op: "int".into(), var: var.into(), args: vec![lo.clone(), hi.clone()], body: Box::new(body.clone()) };
        // 誤差の見積もりが、f64 の丸めより十分小さいものだけ
        hiprec::evaluate_expr(&whole, params, hiprec::DIGITS, &Budget::new(WORK))
            .ok()
            .filter(|w| w.to_f64().1 == 0.0 && w.err.to_f64() <= (1e-10 * w.to_f64().0.abs()).max(1e-6 * noise))
            .map(|w| w.to_f64().0)
    };
    if let Some(w) = folded(var, (lo, hi), body, params, &sharp).or_else(|| sharp(lo, hi, var, body)) {
        return Ok(w);
    }
    if noise > SHORT && v.abs() <= noise {
        return Err("中身の大きな値どうしが打ち消し合って、積分の値の桁が残りません（区間を分けるか、打ち消す項を先にまとめてください）".into());
    }
    Ok(v)
}

/// 区間の真ん中 c で折り返した $\int_0^h\bigl(f(c+s)+f(c-s)\bigr)ds$。奇関数の大きな項（$e^{x^3}-e^{-x^3}$）は、式のまま消える。
/// 1 つも消えなければ（折り返した式が短くならなければ）None
fn folded(var: &str, (lo, hi): (&Expr, &Expr), body: &Expr, params: &Params, sharp: &dyn Fn(&Expr, &Expr, &str, &Expr) -> Option<f64>) -> Option<f64> {
    const S: &str = "s";
    if body.uses_var(S) && var != S || params.contains_key(S) {
        return None;
    }
    let bin = |op, a: &Expr, b: &Expr| Expr::Bin(op, Box::new(a.clone()), Box::new(b.clone()));
    let half = |e: Expr| bin(BinOp::Div, &e, &Expr::Num(2.0));
    let (mid, h) = (half(bin(BinOp::Add, lo, hi)), half(bin(BinOp::Sub, hi, lo)));
    let at = |op| {
        let x = bin(op, &mid, &Expr::Var(S.into()));
        body.substitute(&|n: &str| (n == var).then(|| x.clone()))
    };
    let letters = [S.to_string()];
    let (one, both) = (term_in(&at(BinOp::Add), params, &letters)?, term_in(&bin(BinOp::Add, &at(BinOp::Add), &at(BinOp::Sub)), params, &letters)?);
    if both.size() >= one.size() + 2 {
        return None;
    }
    let g = crate::parser::parse(&to_engine(&both)).ok()?;
    if !g.uses_var(S) {
        let t = term_in(&bin(BinOp::Mul, &h, &g), params, &[])?;
        return crate::exact::ball::value(&t, 64).ok().filter(crate::exact::ball::Ball::is_real).map(|b| b.to_f64().0);
    }
    sharp(&Expr::Num(0.0), &h, S, &g)
}

/// 2 重・3 重の積分の値 `v` が、式から分かる山の真ん中での中身の大きさに比べて、あり得ないほど小さいか（$e^{-10^{12}((x-\frac13)^2+(y-\frac17)^2)}$ の
/// 山が標本の間に落ちて 0 になった）。`ends` は k 番目の変数の端（外側の値から）
pub(super) fn missed_peak(v: f64, g: &Expr, names: &[&str], f: &Program, params: &Params, ends: impl Fn(usize, &[f64]) -> (f64, f64)) -> bool {
    if names.len() < 2 || names.len() > 3 || !v.is_finite() {
        return false;
    }
    let mut at = Vec::new();
    for (k, name) in names.iter().enumerate() {
        let (a, b) = ends(k, &at);
        let Some(c) = crate::breakpoints::centers(g, name, params).into_iter().find(|c| *c != 0.0 && *c > a.min(b) && *c < a.max(b)) else { return false };
        at.push(c);
    }
    let cols: Vec<[f64; 1]> = at.iter().map(|c| [*c]).collect();
    let inputs: Vec<&[f64]> = cols.iter().map(|c| c.as_slice()).collect();
    let mut out = [num_complex::Complex64::default()];
    f.eval_batch(&inputs, &mut out);
    out[0].re.is_finite() && v.abs() < 1e-30 * out[0].re.abs()
}
