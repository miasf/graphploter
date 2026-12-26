//! 値が複素数で、絶対値が限りなく大きくなる極限（文書 44）: $\lim_{t\to\infty}(t+i)$・$\lim_{n\to\infty}(1+i)^n$。
//!
//! 実数の $+\infty$・$-\infty$ は向きのある無限大。値が複素数の式は実軸の上を動くとは限らないので、$\lvert f\rvert\to\infty$ のときの答えは、
//! 向きの無い $\infty$（拡張した複素平面の無限遠点）。実部と虚部の行き先も分かれば添える。
//! $\lvert f\rvert$ の極限は厳密値の道で求める（標本の数の大きさだけで「発散」と言わない）。

use super::{eval, State};
use crate::eval::{Params, Program};
use crate::expand::Expander;
use crate::functions::Func;
use crate::parser::{BinOp, Chain, Expr, Rel};
use num_complex::Complex64 as C;

/// 極限の中身が、動く先の近くで実数でない値を取るか（$i$ を書いただけの $i\cdot i\,t=-t$ は実数）
fn leaves_the_line(var: &str, args: &[Expr], body: &Expr, params: &Params) -> bool {
    let defs = crate::expand::current_defs();
    let local = "#far";
    let body = body.substitute(&|n| (n == var).then(|| Expr::Var(local.into())));
    let opened = crate::expand::isolated(|| Expander::new(&defs, params).scalar(&body));
    let Ok(opened) = opened else { return false };
    if !crate::oscillation::bare_i(&opened) {
        return false;
    }
    let Ok(f) = Program::compile_with(&opened, &[local], params) else { return false };
    let points: Vec<f64> = match args.first().and_then(Expr::infinity_sign) {
        // 整数の番号でも値のある点
        Some(s) => [7.0, 40.0, 301.0].iter().map(|v| v * f64::from(s)).collect(),
        None => {
            let Some(a) = args.first().and_then(|a| crate::discrete::letters::number(a, params)).map(|v| v.0) else { return false };
            [0.1, 0.01, 1e-3, -0.1, -0.01, -1e-3].iter().map(|h| a + h).collect()
        }
    };
    let mut out = vec![C::default(); points.len()];
    f.eval_batch(&[&points], &mut out);
    out.iter().any(|v| v.re.is_finite() && v.im.is_finite() && v.im.abs() > 1e-12 * v.norm())
}

/// 絶対値が限りなく大きくなる、値が複素数の極限か。実部と虚部の行き先の文を返す
fn unbounded(e: &Expr, params: &Params) -> Option<String> {
    let Expr::Binder { op, var, args, body } = e else { return None };
    if !matches!(op.as_str(), "lim" | "seqlim") || eval::endless(body) || !leaves_the_line(var, args, body, params) {
        return None;
    }
    let of = |f: Func| {
        let e = Expr::Binder { op: op.clone(), var: var.clone(), args: args.clone(), body: Box::new(Expr::Call(f, vec![(**body).clone()])) };
        eval::of_expr(&e, params, eval::LIGHT_WORK).0.ok()
    };
    // |f|² = (Re f)² + (Im f)² でも
    let square = || {
        let two = |f: Func| Expr::Bin(BinOp::Pow, Box::new(Expr::Call(f, vec![(**body).clone()])), Box::new(Expr::Num(2.0)));
        let sum = Expr::Bin(BinOp::Add, Box::new(two(Func::Re)), Box::new(two(Func::Im)));
        let e = Expr::Binder { op: op.clone(), var: var.clone(), args: args.clone(), body: Box::new(sum) };
        eval::of_expr(&e, params, eval::LIGHT_WORK).0.ok()
    };
    let up = Some(State::Infinite(true));
    if of(Func::Abs) != up && square() != up {
        return None;
    }
    let part = |name: &str, s: Option<State>| {
        Some(match s? {
            State::Infinite(up) => format!("{name}が {} に発散", if up { "+∞" } else { "−∞" }),
            s @ State::Value(_) => format!("{name}は {} に近づく", s.told()),
            State::Oscillates => format!("{name}は振動"),
            _ => return None,
        })
    };
    let parts: Vec<String> = [part("実部", of(Func::Re)), part("虚部", of(Func::Im))].into_iter().flatten().collect();
    Some(if parts.is_empty() { String::new() } else { format!("。{}", parts.join("、")) })
}

const SIZE: &str = "値が複素数で、絶対値が限りなく大きくなる";

/// 極限だけの行と、極限を $\infty$・数と比べる行の答え。この形でなければ None
pub(super) fn answer(chain: &Chain, params: &Params) -> Option<String> {
    match (chain.exprs.as_slice(), chain.rels.as_slice()) {
        ([e], []) => unbounded(e, params).map(|how| format!("値: ∞（{SIZE}。向きのある +∞・−∞ ではない{how}）")),
        ([l, r], [Rel::Eq]) => {
            let (limit, other) = if matches!(l, Expr::Binder { .. }) { (l, r) } else { (r, l) };
            if eval::endless(other) {
                return None;
            }
            match other.infinity_sign() {
                Some(1) => unbounded(limit, params).map(|how| format!("成り立つ（真）（{SIZE}ので、拡張した複素平面の ∞{how}）")),
                Some(_) => unbounded(limit, params).map(|how| format!("成り立たない（偽）（{SIZE}ときの ∞ には向きがなく、実数の −∞ ではない{how}）")),
                None => {
                    crate::discrete::letters::number(other, params)?;
                    unbounded(limit, params).map(|how| format!("成り立たない（偽）（左右のうち極限の側は、{SIZE}ので、数ではない{how}）"))
                }
            }
        }
        _ => None,
    }
}
