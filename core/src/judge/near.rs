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
}

/// 近似で決めた印を消す（数を 1 つ入れて調べる前に）
pub(super) fn reset() {
    USED.set(false);
}

/// 直前に入れた数で、近似で決めていれば、そう書く
pub(super) fn told() {
    if USED.take() {
        crate::expand::add_note("値が近似の式を含むので、左右の近似値の差が大きいことで決めた");
    }
}

/// 並んだ関係の真偽。近い値が 1 つでもあって、それで決まるなら None
pub(super) fn decide(rels: &[Rel], sides: &[Expr], params: &Params) -> Option<bool> {
    let value = |e: &Expr| -> Option<f64> {
        let mut out = [num_complex::Complex64::default()];
        Program::compile_with(e, &[], params).ok()?.eval_batch(&[], &mut out);
        (out[0].im == 0.0 && out[0].re.is_finite()).then_some(out[0].re)
    };
    let v: Vec<f64> = sides.iter().map(value).collect::<Option<_>>()?;
    let mut sure = true;
    for (r, w) in rels.iter().zip(v.windows(2)) {
        let far = (w[0] - w[1]).abs() > APART * (1.0 + w[0].abs() + w[1].abs());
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
