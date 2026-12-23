//! 倍精度の丸めだけから出うる誤差の大きさの見積もり（文書 30 の DF5）。
//!
//! 式の木をたどり、節ごとに「引数の丸めが値を動かす分 + この節の丸め」を足していく（上からの見積もり）。
//! 差分の商 $\frac{f(1+h)-f(1)}{h}$ では、$f$ の値の丸めが $h$ で割られて $\varepsilon/h$ になるので、$h$ を小さくすると増えていくことが分かる。
//! スライダーの値そのもの（刻み h・番号 n）は、書いたとおりの数とみて、誤差を数えない。

use super::super::riemann::{number, Sum};
use crate::eval::Program;
use crate::expand::{Def, Expander};
use crate::functions::Func;
use crate::parser::{BinOp, Expr};

/// 1 回の丸めの相対の大きさ
const UNIT: f64 = 0.5 * f64::EPSILON;
/// 定義を開く深さの限り（これより深い所は、値の丸めだけを数える）
const DEEP: usize = 24;

/// 式 `e`（値は `at`）の、丸めだけから出うる誤差
pub(super) fn of(x: &mut Expander, e: &Expr, at: &[f64]) -> f64 {
    let size = at.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    let plain = 4.0 * UNIT * size;
    if let Expr::Tuple(items) = e {
        return items.iter().filter_map(|e| walk(x, e, 0)).fold(plain, |m, (_, b)| m.max(b));
    }
    match walk(x, e, 0) {
        Some((_, b)) if b.is_finite() => b.max(UNIT * size),
        _ => plain,
    }
}

/// 値と、その誤差の見積もり（読めない形は `None`）
fn walk(x: &mut Expander, e: &Expr, depth: usize) -> Option<(f64, f64)> {
    if depth > DEEP {
        let v = number(x, e).ok()?;
        return Some((v, 4.0 * UNIT * v.abs()));
    }
    match e {
        // 整数・2 進で書き切れる数は、ちょうど
        Expr::Num(v) => Some((*v, if (v * 1024.0).fract() == 0.0 { 0.0 } else { UNIT * v.abs() })),
        Expr::Var(name) if x.params.contains_key(name) => Some((x.params.get(name)?.re, 0.0)),
        Expr::Var(name) => match x.defs.get(name) {
            Some(Def::Value(body)) => walk(x, body, depth + 1),
            _ => leaf(x, e),
        },
        Expr::Neg(a) => walk(x, a, depth).map(|(v, b)| (-v, b)),
        Expr::Bin(op, a, b) => {
            let ((u, du), (w, dw)) = (walk(x, a, depth)?, walk(x, b, depth)?);
            let (v, moved) = match op {
                BinOp::Add => (u + w, du + dw),
                BinOp::Sub => (u - w, du + dw),
                BinOp::Mul => (u * w, u.abs() * dw + w.abs() * du),
                BinOp::Div => (u / w, (du + (u / w).abs() * dw) / w.abs()),
                BinOp::Pow => {
                    let v = number(x, e).ok()?;
                    let base = if du > 0.0 { (w * v / u).abs() * du } else { 0.0 };
                    let power = if dw > 0.0 { (v * u.abs().ln()).abs() * dw } else { 0.0 };
                    (v, base + power + UNIT * v.abs())
                }
            };
            Some((v, moved + UNIT * v.abs()))
        }
        Expr::Call(f, args) => {
            let parts: Vec<(f64, f64)> = args.iter().map(|a| walk(x, a, depth)).collect::<Option<_>>()?;
            called(*f, &parts)
        }
        // 利用者の関数は、中身を開く（引数は式のまま入れる）
        Expr::Apply { name, primes: 0, args } => match x.defs.get(name) {
            Some(Def::Function { args: names, body }) if names.len() == args.len() => {
                let opened = body.substitute(&|v| names.iter().position(|n| n == v).map(|k| args[k].clone()));
                walk(x, &opened, depth + 1)
            }
            _ => leaf(x, e),
        },
        // 和は、項の絶対値の和の丸め（打ち消し合っても、項の丸めは残る）
        Expr::Binder { op, var, args, body } if op == "sum" => {
            let sizes = Expr::Binder { op: op.clone(), var: var.clone(), args: args.clone(), body: Box::new(Expr::Call(Func::Abs, vec![(**body).clone()])) };
            let v = number(x, e).ok()?;
            let size = number(x, &sizes).ok().filter(|s| s.is_finite()).unwrap_or(v.abs());
            Some((v, 4.0 * UNIT * size))
        }
        Expr::Op { op, args } if op == "rsum" => {
            let v = number(x, e).ok()?;
            let size = Sum::of(x, op, args).map_or(v.abs(), |s| weight(x, &s));
            Some((v, 4.0 * UNIT * size))
        }
        _ => leaf(x, e),
    }
}

/// 中を見ない節: 値の丸めだけ
fn leaf(x: &mut Expander, e: &Expr) -> Option<(f64, f64)> {
    let v = number(x, e).ok()?;
    Some((v, 4.0 * UNIT * v.abs()))
}

/// 関数の値と、引数の誤差が値を動かす分（微分は、近くの 2 点の差で）
fn called(f: Func, parts: &[(f64, f64)]) -> Option<(f64, f64)> {
    let at = |k: usize, move_by: f64| -> Option<f64> {
        let args = parts.iter().enumerate().map(|(j, p)| Expr::Num(p.0 + if j == k { move_by } else { 0.0 })).collect();
        let p = Program::compile_with(&Expr::Call(f, args), &[], &Default::default()).ok()?;
        let mut out = [f64::NAN];
        p.eval_batch_real(&[], &mut out);
        Some(out[0])
    };
    let v = at(0, 0.0)?;
    let mut bound = 2.0 * UNIT * v.abs();
    for (k, (u, du)) in parts.iter().enumerate().filter(|(_, p)| p.1 > 0.0) {
        let d = 1e-5 * u.abs().max(1e-3);
        let slope = match (at(k, d)?, at(k, -d)?) {
            (a, b) if a.is_finite() && b.is_finite() => (a - b).abs() / (2.0 * d),
            (a, b) => [a, b].into_iter().filter(|w| w.is_finite()).map(|w| (w - v).abs() / d).fold(0.0, f64::max),
        };
        bound += slope * du;
    }
    Some((v, bound))
}

/// リーマン和の、項の大きさの和 $\sum_k|f(\zeta_k)|\Delta x_k$（打ち消し合う前の大きさ）
pub(super) fn weight(x: &mut Expander, s: &Sum) -> f64 {
    let n = s.nodes.count();
    // 多すぎるときは飛び飛びに見て、個数の分だけ増やす
    let step = n.div_ceil(512);
    let ks: Vec<usize> = (1..=n).step_by(step).collect();
    let tagged = if s.kind == super::super::riemann::Kind::Tagged { s.clone() } else { s.with_share(0.5) };
    let heights = tagged.heights(x, &ks);
    ks.iter().zip(heights).map(|(&k, (_, h))| h.abs() * (s.nodes.at((k + step - 1).min(n)) - s.nodes.at(k - 1)).abs()).filter(|v| v.is_finite()).sum()
}

/// 式の中に使われている定義を開いて、文字 `var` が見えるようにする（極限を取るため。`var` を使わない定義はそのまま）
pub(super) fn opened(x: &Expander, e: &Expr, var: &str) -> Expr {
    let mut now = e.clone();
    for _ in 0..DEEP {
        let next = now.rewrite(&|n| match n {
            Expr::Var(name) if name != var && !x.params.contains_key(name) => match x.defs.get(name) {
                Some(Def::Value(body)) => Some(body.clone()),
                _ => None,
            },
            Expr::Apply { name, primes: 0, args } => match x.defs.get(name) {
                Some(Def::Function { args: names, body }) if names.len() == args.len() && body.uses_var(var) => {
                    Some(body.substitute(&|v| names.iter().position(|n| n == v).map(|k| args[k].clone())))
                }
                _ => None,
            },
            _ => None,
        });
        if next == now {
            break;
        }
        now = next;
    }
    now
}
