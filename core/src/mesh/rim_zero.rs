//! 2D の陰関数の解のうち、値の決まる所の縁そのもの（$\lvert x\rvert-\sqrt y=x+y$ の $y=0,\ x\ge0$）。
//!
//! 縁の内側では符号が変わらず、外側には値が無いので、符号の変わり目からも、両側から接する谷からも見つからない。
//! 値のある格子点から無い格子点へ縁まで詰め、そこで 0 になる縁の点を、マスごとに結ぶ。
//! 縁の値まで決まる式（√・正の累乗・逆三角関数）だけを見る。$x\ln x=0$ の $x=0$ は、近づくと 0 になるが解ではない。

use super::{eval_2d, too_short};
use crate::eval::{OpView, Program};
use crate::functions::Func;
use crate::parser::BinOp;

type P2 = [f64; 2];

/// 調べる縁の辺の数の上限
const MOST: usize = 4000;

/// 縁の値まで決まる式か（縁のある関数があり、縁で値の無くなる関数が無い）
fn closed(prog: &Program) -> bool {
    let (ops, _) = prog.view();
    let constant = |k: &usize| matches!(ops[*k], OpView::Const(_));
    let positive = |k: &usize| matches!(ops[*k], OpView::Const(c) if c.re > 0.0);
    let mut edged = false;
    for op in &ops {
        match op {
            OpView::Call(Func::Sqrt | Func::Asin | Func::Acos | Func::Acosh, _) => edged = true,
            OpView::Bin(BinOp::Pow, _, e) if positive(e) => edged = true,
            OpView::Bin(BinOp::Pow, ..) => return false,
            OpView::Bin(BinOp::Div, _, b) if !constant(b) => return false,
            OpView::Call(Func::Ln | Func::Log10 | Func::Atanh | Func::Tan | Func::Cot | Func::Sec | Func::Csc | Func::Gamma | Func::Piece | Func::Guard, _) => return false,
            _ => {}
        }
    }
    edged
}

/// 格子 `m × m`（値 `f`）の、縁の上の解の線分（2 点と NaN）
pub(super) fn trace(prog: &Program, f: &[f64], xs: &[f64], ys: &[f64], m: usize, scale: f32, pts: &mut Vec<f32>) {
    if f.iter().all(|v| v.is_finite()) || !closed(prog) {
        return;
    }
    // (辺の番号 2 × 始点 + 縦なら 1, 値のある側, 無い側, 縁から離れた所の値の大きさ)
    let mut edges: Vec<(usize, P2, P2, f64)> = Vec::new();
    for k in 0..m * m {
        for (dir, step, room) in [(0, 1, k % m + 1 < m), (1, m, k / m + 1 < m)] {
            if !room || f[k].is_finite() == f[k + step].is_finite() {
                continue;
            }
            let (a, b, inner) = if f[k].is_finite() { (k, k + step, if (dir == 0 && k % m > 0) || (dir == 1 && k >= m) { Some(k - step) } else { None }) } else {
                let far = k + 2 * step;
                (k + step, k, ((dir == 0 && k % m + 2 < m) || (dir == 1 && far < m * m)).then_some(far))
            };
            let size = [Some(a), inner].into_iter().flatten().map(|k| f[k].abs()).filter(|v| v.is_finite()).fold(0.0, f64::max);
            edges.push((2 * k + dir, [xs[a], ys[a]], [xs[b], ys[b]], size));
        }
    }
    if edges.is_empty() || edges.len() > MOST {
        return;
    }
    // 10 回で 1/10 にもならない縁（ほとんどの縁）を外してから、縁まで詰める
    let mut now: Vec<f64> = vec![f64::INFINITY; edges.len()];
    for (rounds, least) in [(10, 0.1), (40, 1e-5)] {
        for _ in 0..rounds {
            let mid: Vec<P2> = edges.iter().map(|(_, a, b, _)| [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1])]).collect();
            let v = eval_2d(prog, &mid.iter().map(|p| p[0]).collect::<Vec<_>>(), &mid.iter().map(|p| p[1]).collect::<Vec<_>>());
            for (((e, m), v), now) in edges.iter_mut().zip(mid).zip(v).zip(&mut now) {
                if v.is_finite() { (e.1, *now) = (m, v.abs()) } else { e.2 = m }
            }
        }
        // 格子点がちょうど縁の上にあると、真ん中の点にはずっと値が無い
        let at = eval_2d(prog, &edges.iter().map(|e| e.1[0]).collect::<Vec<_>>(), &edges.iter().map(|e| e.1[1]).collect::<Vec<_>>());
        now = at.into_iter().map(f64::abs).collect();
        let keep: Vec<bool> = now.iter().zip(&edges).map(|(v, e)| e.3 > 0.0 && *v <= least * e.3).collect();
        let mut k = keep.iter();
        edges.retain(|_| *k.next().unwrap_or(&false));
        let mut k = keep.iter();
        now.retain(|_| *k.next().unwrap_or(&false));
    }
    let zeros: crate::adaptive::HashMap<usize, P2> = edges.iter().map(|e| (e.0, e.1)).collect();
    let mut cells: Vec<usize> = zeros.keys().flat_map(|id| {
        let (k, down) = (id / 2, id % 2 == 1);
        let other = if down { (k % m > 0).then(|| k - 1) } else { k.checked_sub(m) };
        [Some(k), other].into_iter().flatten()
    }).filter(|k| k % m + 1 < m && k / m + 1 < m).collect();
    cells.sort_unstable();
    cells.dedup();
    for k in cells {
        let mut found: Vec<P2> = Vec::new();
        for id in [2 * k, 2 * k + 1, 2 * (k + m), 2 * (k + 1) + 1] {
            if let Some(p) = zeros.get(&id).filter(|p| !found.contains(p)) {
                found.push(*p);
            }
        }
        if let [a, b] = found[..] {
            if !too_short(crate::origin::xy32(a[0], a[1]), crate::origin::xy32(b[0], b[1]), scale) {
                pts.extend(crate::origin::seg2(a, b));
            }
        }
    }
}
