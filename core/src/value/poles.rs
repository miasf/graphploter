//! 定数の式で、ちょうど 0 の数で割っている所・ちょうど 0 の数の対数。
//!
//! $\cos\frac\pi2$・$\sqrt2\cdot\sqrt2-2$ は、f64 では 0 でなく $6\times10^{-17}$ ほどの丸めの残りになり、$\frac1{\cos\frac\pi2}$ が
//! $1.6\times10^{16}$ という値を持つように見える。割る数の f64 の値がとても小さいときだけ、厳密値の道でちょうど 0 かを確かめる。

use super::real_of;
use crate::eval::{Params, Program};
use crate::functions::Func;
use crate::parser::{BinOp, Expr};

/// これより大きい割る数は、丸めの残りでない（確かめを省く）
const TINY: f64 = 1e-7;

/// 定数の式 e が、f64 では 0 のそばの数で、厳密にはちょうど 0 か
pub(crate) fn hidden_zero(e: &Expr, params: &Params) -> bool {
    let rough = || {
        // 複素数の値の式 e^{iπ} + 1 も
        let mut out = [num_complex::Complex64::default()];
        Program::compile_with(e, &[], params).ok()?.eval_batch(&[], &mut out);
        Some(out[0].norm())
    };
    if matches!(e, Expr::Num(_)) || !rough().is_some_and(|v| v != 0.0 && v < TINY) {
        return false;
    }
    let defs = crate::expand::current_defs();
    let (zero, _) = crate::exact::with_work_limit(200_000, || {
        let t = crate::exact::convert::Converter::new(&defs, params).term(e).ok()?;
        Some(t.is_number() && !t.has_division_by_zero() && (t.is_zero() || crate::exact::ball::is_zero(&t, &mut Vec::new()) == Some(true)))
    });
    zero == Some(true)
}

/// 式のどこかで、f64 では見えない 0 で割っているか（$\tan\frac\pi2$ も、$\cos\frac\pi2$ で割る）。場合分けは、選ばれる場合だけを見る
pub(crate) fn inside(e: &Expr, params: &Params) -> bool {
    e.depth() <= super::DEEP && within(e, params)
}

fn within(e: &Expr, params: &Params) -> bool {
    let of = |e: &Expr| within(e, params);
    match e {
        Expr::Neg(a) => of(a),
        Expr::Bin(op, a, b) => {
            of(a) || of(b) || match op {
                BinOp::Div => hidden_zero(b, params),
                BinOp::Pow => real_of(b, params).is_some_and(|k| k < 0.0) && hidden_zero(a, params),
                _ => false,
            }
        }
        Expr::Call(Func::Piece, args) => {
            let margins: Vec<f64> = args.iter().map(|a| real_of(a, params).unwrap_or(f64::NAN)).collect();
            crate::functions::piece_index(args.len(), |k| margins[k]).is_some_and(|k| of(&args[k]))
        }
        Expr::Call(f, args) => {
            args.iter().any(of) || match (f, args.as_slice()) {
                (Func::Tan, [_]) => hidden_zero(&Expr::Call(Func::Cos, args.clone()), params),
                (Func::Ln | Func::Log10, [a]) => hidden_zero(a, params),
                _ => false,
            }
        }
        Expr::Tuple(items) => items.iter().any(of),
        _ => false,
    }
}
