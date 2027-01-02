//! 2D の陰関数で、値の決まる所がマスより小さく、格子点のほとんどに値が無いとき（±1000 で描いた $\sqrt{1-x^2-y^2}=\frac1{10}$）。
//! 何も描かずに黙っていたので、解のありうる所を区間演算で絞り、その狭い範囲で描き直す。

use super::{surviving_box, Domain};
use crate::eval::Program;

/// 調べる箱の数の上限
const MOST: usize = 4000;
/// 値のある格子点がこれより多ければ、ふつうに描く
const FEW: usize = 64;

/// 格子点 `f` のほとんどに値が無いとき、解のありうる箱（少し広げたもの）。どこにも無いか、ほとんど絞れなければ None
pub(super) fn hidden(prog: &Program, f: &[f64], dom: Domain) -> Option<Domain> {
    if f.iter().filter(|v| v.is_finite()).nth(FEW).is_some() || !prog.supports_interval() || prog.vars().len() > 3 {
        return None;
    }
    let may = |b: &[crate::interval::Interval; 2]| {
        let boxes = [b[0], b[1], crate::interval::Interval::point(0.0)];
        let r = prog.eval_interval_dec(&boxes[..prog.vars().len()]);
        !r.is_empty() && r.may_contain_zero()
    };
    let (lo, hi) = surviving_box([dom.lo[0], dom.lo[1]], [dom.hi[0], dom.hi[1]], MOST, &may)?;
    let size = [hi[0] - lo[0], hi[1] - lo[1]];
    if (0..2).any(|k| size[k] <= 0.0 || size[k] > 0.1 * (dom.hi[k] - dom.lo[k])) {
        return None;
    }
    let side = |k: usize| (lo[k] - 0.1 * size[k], hi[k] + 0.1 * size[k]);
    let (x, y) = (side(0), side(1));
    Some(Domain { lo: [x.0, y.0, dom.lo[2]], hi: [x.1, y.1, dom.hi[2]] })
}
