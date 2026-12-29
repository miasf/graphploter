//! 中身が整数に近づく切り捨て・切り上げの極限 $\lim_{x\to0}\lfloor\cos x\rfloor=0$。
//!
//! 近づく先のごく近くでは、$\cos x=1-\frac{x^2}2$ が丸めでちょうど 1 になり、切り捨てた値を 1 と読んでいた（極限でなく、その点での値）。
//! 丸めの届かない所で、中身が整数に上から近づくか下から近づくかを見て、切り捨てを 1 つの数に替える。両側で違えば（$\lim_{x\to1}\lfloor x\rfloor$）、
//! 近づく先で切り替わる式にする。入口は [`crate::views::landau::theorems::main_part`]（極限を読むどの道も、中身をここに通す）

use crate::eval::Params;
use crate::functions::Func;
use crate::parser::{BinOp, Expr};
use num_complex::Complex64;

/// 近づく先からの幅 $2^{-k}$（$\infty$ では $2^k$）
const NEAR: std::ops::RangeInclusive<i32> = 1..=16;
/// 向きを見る点の数
const SEEN: usize = 4;
/// 丸めで 1 点の値になってしまう近さ $2^{-k}$（ここの値が違うときだけ、値の決め方を書く）
const CLOSE: i32 = 40;
/// 中身と整数の差が、これより小さければ丸めと区別しない
const NOISE: f64 = 1e-12;

/// 切り捨て・切り上げを、近づく先のそばでの数に替えた中身（替える所が無ければ None）
pub(crate) fn settled(var: &str, args: &[Expr], body: &Expr, params: &Params) -> Option<Expr> {
    let (target, side) = match args {
        [t] => (t, 0.0),
        [t, s] => (t, if s.is_minus_one() { -1.0 } else { 1.0 }),
        _ => return None,
    };
    let mut near = params.clone();
    near.remove(var);
    let steps = |e: &Expr| is_step(e, var);
    let opened = opened(body, var, &near)?;
    let (point, ways) = match target.infinity_sign() {
        Some(s) => (None, vec![f64::from(s)]),
        None => (Some(crate::discrete::letters::number(target, &near)?.0), if side == 0.0 { vec![-1.0, 1.0] } else { vec![side] }),
    };
    let at = |k: i32, way: f64| point.map_or(way * 2f64.powi(k), |p| p + way * 2f64.powi(-k));
    let done = std::cell::Cell::new(false);
    let rounded = std::cell::Cell::new(false);
    let out = opened.rewrite(&|e| {
        let Expr::Call(f, v) = e else { return None };
        if !steps(e) {
            return None;
        }
        let values: Option<Vec<f64>> = ways.iter().map(|w| step(*f, &v[0], var, &|k| at(k, *w), &near)).collect();
        let values = values?;
        done.set(true);
        let close = |way: f64| {
            let mut p = near.clone();
            p.insert(var.to_string(), Complex64::new(at(CLOSE, way), 0.0));
            crate::discrete::letters::number(e, &p).map(|v| v.0)
        };
        if ways.iter().zip(&values).any(|(w, v)| close(*w) != Some(*v)) {
            rounded.set(true);
        }
        let bin = |op, a, b| Expr::Bin(op, Box::new(a), Box::new(b));
        let number = |v: f64| if v < 0.0 { Expr::Neg(Box::new(Expr::Num(-v))) } else { Expr::Num(v) };
        Some(match values.as_slice() {
            // 左 + (右 − 左) H(x − a)
            [l, r] if l != r => {
                let after = Expr::Call(Func::Heaviside, vec![bin(BinOp::Sub, Expr::Var(var.into()), target.clone())]);
                bin(BinOp::Add, number(*l), bin(BinOp::Mul, number(r - l), after))
            }
            all => number(*all.first()?),
        })
    });
    done.get().then(|| {
        if rounded.get() {
            crate::expand::add_note("切り捨て・切り上げの中身は整数に近づくので、上と下のどちらから近づくかで値を決めました");
        }
        out
    })
}

/// 変数 `var` を使う切り捨て・切り上げか
fn is_step(e: &Expr, var: &str) -> bool {
    matches!(e, Expr::Call(Func::Floor | Func::Ceil, v) if v.len() == 1 && uses(&v[0], var))
}

/// 決めた関数を開いた中身（変数を使う切り捨て・切り上げが無ければ None）
fn opened(body: &Expr, var: &str, params: &Params) -> Option<Expr> {
    let may = has(body, &|e| matches!(e, Expr::Call(Func::Floor | Func::Ceil, _) | Expr::Apply { .. }) || matches!(e, Expr::Op { op, .. } if op == "gauss"));
    let e = may.then(|| crate::expand::isolated(|| crate::expand::expand(body, params)))?.ok()?;
    has(&e, &|e| is_step(e, var)).then_some(e)
}

/// 中身に、変数を使う切り捨て・切り上げがあるか
pub(crate) fn has_steps(body: &Expr, var: &str, params: &Params) -> bool {
    let mut near = params.clone();
    near.remove(var);
    opened(body, var, &near).is_some()
}

/// 中身 `u` が整数に片側から近づくときの、切り捨て・切り上げの値
fn step(f: Func, u: &Expr, var: &str, at: &dyn Fn(i32) -> f64, params: &Params) -> Option<f64> {
    let values: Vec<f64> = NEAR
        .filter_map(|k| {
            let mut p = params.clone();
            p.insert(var.to_string(), Complex64::new(at(k), 0.0));
            crate::discrete::letters::number(u, &p).map(|v| v.0)
        })
        .collect();
    let whole = values.last()?.round();
    // 丸めと区別できる差のうち、近づく先にいちばん近い 4 つ
    let gaps: Vec<f64> = values.iter().map(|v| v - whole).filter(|d| d.abs() > NOISE * whole.abs().max(1.0)).collect();
    let last = gaps.get(gaps.len().checked_sub(SEEN)?..)?;
    let shrinks = last.windows(2).all(|w| w[1].abs() < 0.95 * w[0].abs() && w[0].signum() == w[1].signum()) && last[SEEN - 1].abs() < 1e-3;
    shrinks.then_some(())?;
    Some(match (f, last[0] > 0.0) {
        (Func::Floor, true) => whole,
        (Func::Floor, false) => whole - 1.0,
        (_, true) => whole + 1.0,
        (_, false) => whole,
    })
}

fn uses(e: &Expr, var: &str) -> bool {
    let mut all = Vec::new();
    e.collect_vars(&mut all);
    all.iter().any(|v| v == var)
}

fn has(e: &Expr, f: &dyn Fn(&Expr) -> bool) -> bool {
    let hit = std::cell::Cell::new(false);
    e.rewrite(&|e| {
        if f(e) {
            hit.set(true);
        }
        None
    });
    hit.get()
}
