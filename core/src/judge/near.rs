//! 極限・∞ までの和・積分のように、値が近似でしか分からない式の入った、文字の残っていない等式・不等式。
//!
//! 近似の数は正確な値ではないので、等しいとは言わない。左右の差が、近似の誤差で説明できないほど大きいときだけ、
//! 等号は偽・不等号はその向きで真か偽、と答える。小さければ決めない

use crate::eval::{Params, Program};
use crate::parser::{Expr, Rel};
use std::cell::Cell;

/// これより大きい差（左右の大きさに比べて）だけを、差があると言う。積分・極限・和の値の誤差は、ふつう $10^{-6}$ より小さい
const APART: f64 = 1e-3;

thread_local! {
    static USED: Cell<bool> = const { Cell::new(false) };
    /// 直前に [`super::numbers`] が展開した辺に、読めないか、近似の値になるものがあったか（[`apart`] も、そこで None になる）
    static ROUGH: Cell<bool> = const { Cell::new(false) };
}

pub(super) fn expanded(rough: bool) {
    ROUGH.set(rough);
}

pub(super) fn rough() -> bool {
    ROUGH.get()
}

thread_local! {
    /// 今入れた数に、表示範囲の外のものがあるか
    static FAR: Cell<bool> = const { Cell::new(false) };
}

/// 近似で決めた印を消す（数を 1 つ入れて調べる前に）
pub(super) fn reset(values: &[Expr]) {
    USED.set(false);
    ROUGH.set(false);
    let view = crate::expand::view_box();
    let inside = |v: f64| view.chunks(2).all(|r| r[0] <= v && v <= r[1]);
    FAR.set(values.iter().any(|e| {
        let parts = if let Expr::Tuple(v) = e { v.as_slice() } else { std::slice::from_ref(e) };
        parts.iter().any(|e| !crate::eval::Program::compile_with(e, &[], &Params::new()).ok().is_some_and(|p| {
            let mut out = [num_complex::Complex64::default()];
            p.eval_batch(&[], &mut out);
            out[0].im == 0.0 && inside(out[0].re)
        }))
    }));
}

/// 直前に入れた数で、近似で決めていれば、そう書く
pub(super) fn told() {
    if USED.take() {
        crate::expand::add_note("値が近似の式を含むので、左右の近似値の差が大きいことで決めた");
    }
}

/// 文字の残っていない等式が、複素数の値で見て、丸めでは説明できないほど違うか
pub(super) fn apart(f: &crate::parser::Formula, params: &Params) -> bool {
    use crate::parser::Formula;
    let c = match f {
        Formula::Chain(c) => c,
        // 前提が真と分かるときだけ、結論を比べる
        Formula::Implies(given, then) => return crate::belongs::holds(given, params) == Some(true) && apart(then, params),
        _ => return false,
    };
    if c.rels.iter().any(|r| *r != Rel::Eq) {
        return false;
    }
    let value = |e: &Expr| -> Option<num_complex::Complex64> {
        // 極限・∞ までの和など、近似の値になる式は、ここでは見ない
        let (Ok(e), false) = crate::expand::expand_exactly(e, params) else { return None };
        let mut out = [num_complex::Complex64::default()];
        Program::compile_with(&e, &[], params).ok()?.eval_batch(&[], &mut out);
        out[0].is_finite().then_some(out[0])
    };
    let Some(v) = c.exprs.iter().map(value).collect::<Option<Vec<_>>>() else { return false };
    v.windows(2).any(|w| (w[0] - w[1]).norm() > APART * (1.0 + w[0].norm() + w[1].norm()))
}

/// 式の値の、足し引きする前の大きさ（$A-B$ の誤差は、$A$・$B$ の大きさで決まる）
fn scale(e: &Expr, value: &dyn Fn(&Expr) -> Option<f64>) -> f64 {
    use crate::parser::BinOp;
    let own = || value(e).map_or(0.0, f64::abs);
    match e {
        Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => own().max(scale(a, value)).max(scale(b, value)),
        Expr::Neg(a) => scale(a, value),
        _ => own(),
    }
}

/// 並んだ関係の真偽。近い値が 1 つでもあって、それで決まるなら None
pub(super) fn decide(rels: &[Rel], sides: &[Expr], params: &Params) -> Option<bool> {
    // ∞ までの和を途中で止めた式は、表示範囲の点だけで項の小ささを見ている。範囲の外の点（x = 100）の値は使えない
    if FAR.get() && crate::expand::noted(&|n| n.contains("表示範囲")) {
        return None;
    }
    let value = |e: &Expr| -> Option<f64> {
        let mut out = [num_complex::Complex64::default()];
        Program::compile_with(e, &[], params).ok()?.eval_batch(&[], &mut out);
        (out[0].im == 0.0 && out[0].re.is_finite()).then_some(out[0].re)
    };
    let v: Vec<f64> = sides.iter().map(value).collect::<Option<_>>()?;
    let sizes: Vec<f64> = sides.iter().map(|e| scale(e, &value)).collect();
    let mut sure = true;
    for ((r, w), s) in rels.iter().zip(v.windows(2)).zip(sizes.windows(2)) {
        let far = (w[0] - w[1]).abs() > APART * (1.0 + s[0] + s[1]);
        let holds = match r {
            Rel::Eq => false,
            Rel::Lt | Rel::Le => w[0] < w[1],
            Rel::Gt | Rel::Ge => w[0] > w[1],
        };
        if far && !holds {
            USED.set(true);
            return Some(false);
        }
        sure &= far;
    }
    if sure {
        USED.set(true);
    }
    sure.then_some(true)
}
