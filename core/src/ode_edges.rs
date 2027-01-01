//! 微分方程式の解が、右辺の値が無くなる所（分母が 0・tan の極）で終わるための印。
//!
//! 解法は歩ごとに進むので、$y'=\frac yx$ の解 $y=2x$ のように右辺の極限があると、右辺の定義されない $x=0$ を飛びこえて反対側まで続いてしまう。
//! 解は、右辺の定義される区間の中だけの関数なので、分母 $d(x,\mathbf y)$ が解に沿って 0 を通る所で線を終える。

use crate::eval::{Params, Program};
use crate::functions::Func;
use crate::parser::{BinOp, Expr};

/// 右辺の式の分母（積は因数ごと・累乗は底）のうち、変数を使うもの。式の順で、同じものは 1 つ
pub(crate) fn barriers(rhs: &[Expr], vars: &[&str], params: &Params) -> Vec<Program> {
    let mut found: Vec<Expr> = Vec::new();
    rhs.iter().for_each(|e| walk(e, &mut found));
    let mut out: Vec<Expr> = Vec::new();
    for e in found {
        if vars.iter().any(|v| e.uses_var(v)) && !out.contains(&e) {
            out.push(e);
        }
    }
    out.iter().filter_map(|e| Program::compile_with(e, vars, params).ok()).collect()
}

fn walk(e: &Expr, out: &mut Vec<Expr>) {
    match e {
        Expr::Neg(a) => walk(a, out),
        Expr::Bin(op, a, b) => {
            walk(a, out);
            walk(b, out);
            match op {
                BinOp::Div => factors(b, out),
                BinOp::Pow if negative(b) => factors(a, out),
                _ => {}
            }
        }
        Expr::Call(f, args) => {
            args.iter().for_each(|a| walk(a, out));
            if let (Func::Tan, [a]) = (f, args.as_slice()) {
                out.push(Expr::Call(Func::Cos, vec![a.clone()]));
            }
        }
        _ => {}
    }
}

fn negative(e: &Expr) -> bool {
    match e {
        Expr::Num(v) => *v < 0.0,
        Expr::Neg(a) => matches!(**a, Expr::Num(v) if v > 0.0) || matches!(&**a, Expr::Bin(BinOp::Div, p, q) if matches!((&**p, &**q), (Expr::Num(p), Expr::Num(q)) if *p > 0.0 && *q > 0.0)),
        _ => false,
    }
}

/// 0 になる所だけが要るので、積は因数に、累乗・絶対値・平方根は中身に分ける（$x^2$ は符号が変わらないが、$x$ は変わる）
fn factors(e: &Expr, out: &mut Vec<Expr>) {
    match e {
        Expr::Num(_) | Expr::Const(_) => {}
        Expr::Neg(a) => factors(a, out),
        Expr::Bin(BinOp::Mul, a, b) => {
            factors(a, out);
            factors(b, out);
        }
        Expr::Bin(BinOp::Div, a, _) => factors(a, out),
        Expr::Bin(BinOp::Pow, a, n) if matches!(**n, Expr::Num(n) if n > 0.0) => factors(a, out),
        Expr::Call(Func::Abs | Func::Sqrt, args) if args.len() == 1 => factors(&args[0], out),
        _ => out.push(e.clone()),
    }
}

/// 解の点の並び（初期時刻から外へ）を、分母のどれかが 0 を通る所で切る。切ったら、その時刻を返す
pub(crate) fn stop(points: &mut Vec<(f64, Vec<f64>)>, barriers: &[Program]) -> Option<f64> {
    if barriers.is_empty() || points.len() < 2 {
        return None;
    }
    let states = points[0].1.len();
    let value = |p: &Program, t: f64, y: &[f64]| {
        let cols: Vec<[f64; 1]> = y.iter().chain([&t]).map(|v| [*v]).collect();
        let refs: Vec<&[f64]> = cols[..p.vars().len()].iter().map(|c| &c[..]).collect();
        let mut out = [0.0];
        p.eval_batch_real(&refs, &mut out);
        out[0]
    };
    let columns: Vec<Vec<f64>> = (0..states).map(|k| points.iter().map(|p| p.1[k]).collect()).chain([points.iter().map(|p| p.0).collect()]).collect();
    let mut first: Option<(usize, f64, Vec<f64>)> = None;
    for p in barriers {
        let refs: Vec<&[f64]> = columns[..p.vars().len()].iter().map(Vec::as_slice).collect();
        let mut d = vec![0.0; points.len()];
        p.eval_batch_real(&refs, &mut d);
        let last = first.as_ref().map_or(points.len(), |f| f.0 + 1).min(points.len());
        for k in 1..last {
            let (a, b) = (d[k - 1], d[k]);
            if !a.is_finite() || !b.is_finite() || a == 0.0 || (b != 0.0 && (a < 0.0) == (b < 0.0)) {
                continue;
            }
            let (p0, p1) = (&points[k - 1], &points[k]);
            let at = |s: f64| (p0.0 + s * (p1.0 - p0.0), p0.1.iter().zip(&p1.1).map(|(u, v)| u + s * (v - u)).collect::<Vec<f64>>());
            let (mut lo, mut hi) = (0.0, 1.0);
            if b != 0.0 {
                for _ in 0..60 {
                    let mid = 0.5 * (lo + hi);
                    let (t, y) = at(mid);
                    let v = value(p, t, &y);
                    if v != 0.0 && (v < 0.0) == (a < 0.0) { lo = mid } else { hi = mid }
                }
                // 跳び（⌊x⌋ など）・極での符号の変わり目は、0 を通っていない
                let (t, y) = at(lo);
                if !(value(p, t, &y).abs() <= 1e-6 * a.abs().max(b.abs())) {
                    continue;
                }
            }
            let (t, y) = at(hi);
            if first.as_ref().is_none_or(|f| k < f.0 || (t - p0.0).abs() < (f.1 - p0.0).abs()) {
                first = Some((k, t, y));
            }
            break;
        }
    }
    let (k, t, y) = first?;
    points.truncate(k);
    points.push((t, y));
    Some(t)
}
