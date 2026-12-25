//! 積分の中身の、取り除ける穴（$\frac{\sin t}{t}$ の $t=0$・$\frac{t^2-1}{t-1}$ の $t=1$）を埋める。
//!
//! 穴を積分した関数 $\int_0^x\frac{\sin t}{t}\,dt$ は、穴の所でも値が決まる。決まった点の和（`expand.rs` の `integral_checked`）は、
//! 端が穴に重なる x で $\frac00$ になり、曲線に白丸が出た（始点が穴の外なら、和の点が穴に重なる x の全部に）。
//! 割り算ごとに、穴のそばを分子と分母のテイラー展開の商（多項式）に置き換える。そばでは割り算の桁落ち（$\frac{1-\cos t}{t^2}$）も消える。
//! 本当に大きくなる所（$\frac{\cos t}{t}$ の 0。分子の零点の次数が足りない）は埋めない。

use crate::eval::{Params, Program};
use crate::functions::Func;
use crate::parser::{BinOp, Expr};
use num_complex::Complex64 as C;

/// 商の多項式の次数
const DEGREE: usize = 8;
/// 分母の零点の次数の上限
const MAX_ORDER: usize = 6;
/// 多項式に置き換える幅の、はじめの値と、これより狭くしないと合わなければあきらめる値
const WIDEST: f64 = 1e-2;
const NARROWEST: f64 = 1e-6;

/// 式 `g`（変数は `var` だけ）の取り除ける穴を埋めた式。穴が無ければ None。`ends` は積分の端の数（穴の候補に入れる）
pub(crate) fn mend(g: &Expr, var: &str, ends: &[f64], params: &Params) -> Option<Expr> {
    let filled = std::cell::Cell::new(false);
    let out = g.rewrite(&|e| {
        let Expr::Bin(BinOp::Div, num, den) = e else { return None };
        if !den.uses_var(var) {
            return None;
        }
        let whole = |e: Expr| Program::compile_with(&e, &[], params).ok().map(|p| at(&p, &[])).filter(|v| v.is_finite());
        let mut at_zero: Vec<f64> = ends.to_vec();
        at_zero.extend(crate::solve::roots(den, var, &[var], params).into_iter().flatten().filter_map(whole));
        at_zero.sort_by(f64::total_cmp);
        at_zero.dedup_by(|a, b| (*a - *b).abs() <= 1e-12 * a.abs().max(1.0));
        let mut args = Vec::new();
        for c in at_zero {
            let Some((q, r)) = quotient(num, den, var, c, params) else { continue };
            let from = crate::diff::sub(Expr::Var(var.into()), Expr::Num(c));
            // q₀ + s(q₁ + s(q₂ + …))
            let poly = q.iter().rev().fold(Expr::Num(0.0), |acc, k| crate::diff::add(Expr::Num(*k), crate::diff::mul(from.clone(), acc)));
            let margin = crate::diff::sub(Expr::Num(r), Expr::Call(Func::Abs, vec![from]));
            args.extend([Expr::Num(1.0), Expr::Num(0.0), margin, poly]);
        }
        if args.is_empty() {
            return None;
        }
        filled.set(true);
        args.extend([Expr::Num(0.0), Expr::Num(0.0), e.clone()]);
        Some(Expr::Call(Func::Piece, args))
    });
    filled.get().then_some(out)
}

fn at(p: &Program, xs: &[f64]) -> f64 {
    let cols: Vec<&[f64]> = xs.chunks(1).collect();
    let mut out = [C::default()];
    p.eval_batch(&cols, &mut out);
    crate::eval::as_real(out[0])
}

/// 分母が c で 0 になり、商が c でも決まるなら、商のテイラー係数（$(t-c)^j$ の係数）と、それで置き換えてよい幅
fn quotient(num: &Expr, den: &Expr, var: &str, c: f64, params: &Params) -> Option<(Vec<f64>, f64)> {
    let value = |e: &Expr| {
        let p = Program::compile_with(e, &[], params).ok()?;
        let mut out = [C::default()];
        p.eval_batch(&[], &mut out);
        Some(out[0])
    };
    // 係数（実数だけ）。c の丸めで 0 のはずの係数に残る端数は 0 とみなす
    let series = |e: &Expr| -> Option<Vec<f64>> {
        let s = crate::series::taylor(e, var, C::new(c, 0.0), DEGREE + MAX_ORDER, &value)?;
        let top = s.iter().fold(0.0f64, |m, v| m.max(v.norm()));
        s.iter().map(|v| (v.im.abs() <= 1e-14 * top && v.re.is_finite()).then(|| if v.re.abs() <= 1e-14 * top { 0.0 } else { v.re })).collect()
    };
    let d = series(den)?;
    let order = d.iter().position(|v| *v != 0.0).filter(|k| (1..=MAX_ORDER).contains(k))?;
    let n = series(num)?;
    if n[..order].iter().any(|v| *v != 0.0) {
        return None;
    }
    let mut q: Vec<f64> = Vec::with_capacity(DEGREE + 1);
    for k in 0..=DEGREE {
        let known: f64 = (0..k).map(|j| q[j] * d[order + k - j]).sum();
        q.push((n[order + k] - known) / d[order]);
    }
    let mut r = WIDEST;
    while r >= NARROWEST {
        let size: Vec<f64> = q.iter().enumerate().map(|(k, v)| v.abs() * r.powi(k as i32)).collect();
        if size[DEGREE - 1] + size[DEGREE] <= 1e-15 * size.iter().fold(0.0f64, |m, v| m.max(*v)) {
            return Some((q, r));
        }
        r *= 0.5;
    }
    None
}
