//! 極限の中身の場合分けのうち、近づく先のそばで、どの場合かがもう変わらないもの。
//!
//! $\lim_{n\to\infty}\begin{cases}0&(n<10^6)\\1&(n\ge10^6)\end{cases}$ は 1。標本の番号は 4,096 までなので、標本だけで決めると、
//! 境目の手前の値 0 を答えてしまう。条件の差（左 − 右）が極限の変数の 1 次式なら、行き先での符号は式から決まるので、先に場合を選ぶ。

use crate::eval::{Params, Program};
use crate::functions::{piece_index, Func};
use crate::parser::{BinOp, Expr};
use num_complex::Complex64 as C;

/// 近づく先 `to`（±∞ も）のそばで決まる場合分けを、選ばれる場合の値に置き換えた式。1 つの条件でも決まらなければ、そのまま
pub(crate) fn pieces(e: &Expr, var: &str, to: f64, params: &Params) -> Expr {
    e.rewrite(&|x| {
        let Expr::Call(f, args) = x else { return None };
        if !x.uses_var(var) {
            return None;
        }
        if *f != Func::Piece {
            return if to.is_infinite() { folded(*f, args, var, to, params) } else { None };
        }
        // 条件の差は符号だけ、数（差の個数・等号の有無）は数のまま
        let mut signs = Vec::with_capacity(args.len());
        let mut at = 0;
        while at + 2 < args.len() {
            let (Expr::Num(k), Expr::Num(strict)) = (&args[at], &args[at + 1]) else { return None };
            signs.extend([*k, *strict]);
            let value = at + 2 + *k as usize;
            for m in args.get(at + 2..value)? {
                signs.push(sign(m, var, to, params)?);
            }
            signs.push(0.0);
            at = value + 1;
        }
        signs.resize(args.len(), 0.0);
        let chosen = args.get(piece_index(args.len(), |k| signs[k])?)?;
        Some(pieces(chosen, var, to, params))
    })
}

/// 遠くでの $\max$・$\min$・絶対値・符号（$\max(x,10^9)$ は $x$、$\lvert x-10^7\rvert$ は $x-10^7$）
fn folded(f: Func, args: &[Expr], var: &str, to: f64, params: &Params) -> Option<Expr> {
    let inner = |e: &Expr| pieces(e, var, to, params);
    match (f, args) {
        (Func::Max | Func::Min, [a, b]) => {
            let s = sign(&Expr::Bin(BinOp::Sub, Box::new(a.clone()), Box::new(b.clone())), var, to, params)?;
            Some(inner(if (s > 0.0) == (f == Func::Max) { a } else { b }))
        }
        (Func::Abs, [a]) => Some(if sign(a, var, to, params)? > 0.0 { inner(a) } else { Expr::Neg(Box::new(inner(a))) }),
        (Func::Sign, [a]) if a.uses_var(var) => Some(Expr::Num(sign(a, var, to, params)?)),
        _ => None,
    }
}

/// 行き先のそばでの、差 m の符号（±1）。行き先でちょうど 0 になるもの・形から分からないものは None
fn sign(m: &Expr, var: &str, to: f64, params: &Params) -> Option<f64> {
    let value = |at: f64| {
        let mut out = [C::default()];
        Program::compile_with(m, &[var], params).ok()?.eval_batch(&[&[at]], &mut out);
        (out[0].im == 0.0 && out[0].re.is_finite()).then_some(out[0].re)
    };
    if to.is_finite() {
        // 続いた関数は、行き先での値の符号がそばでも変わらない。丸めの幅に入る値は決めない
        let (v, size) = (value(to)?, size(m, var, to, params)?);
        return (v.abs() > 1e-13 * size).then(|| v.signum());
    }
    if !m.uses_var(var) {
        return value(0.0).filter(|v| *v != 0.0).map(f64::signum);
    }
    (crate::solve::form::degree(m, &[var], &[var], params)? == 1).then_some(())?;
    let slope = value(1.0)? - value(0.0)?;
    // 1 を足しても変わらないほど大きい数が入る式は、傾きが丸めで消える
    (slope != 0.0).then(|| slope.signum() * to.signum())
}

/// 和・差・積・絶対値だけの（どこでも続いた）式なら、項の大きさの和
fn size(e: &Expr, var: &str, at: f64, params: &Params) -> Option<f64> {
    let of = |e: &Expr| size(e, var, at, params);
    Some(match e {
        Expr::Num(v) => v.abs(),
        Expr::Const(_) => 4.0,
        Expr::Var(v) if v == var => at.abs(),
        Expr::Var(v) => params.get(v).filter(|c| c.im == 0.0)?.re.abs(),
        Expr::Neg(a) => of(a)?,
        Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => of(a)? + of(b)?,
        Expr::Bin(BinOp::Mul, a, b) => of(a)? * of(b)?,
        Expr::Call(Func::Abs, a) if a.len() == 1 => of(&a[0])?,
        _ => return None,
    })
}
