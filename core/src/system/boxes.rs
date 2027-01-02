//! 2 本の曲線の交点で、格子の 1 マスより近くに並ぶもの（$y=\sqrt x,\ y=2x$ を ±500 で描いたときの $(0,0)$ と $(\frac14,\frac12)$）。
//!
//! 1 本目の線分の両端で 2 本目の符号を見る道では、1 本の線分に 2 つの交点が入ると符号が変わらず、どちらも抜ける。
//! ここでは表示範囲を 4 つずつに分け、区間演算で「どちらの式も 0 になりうる」箱だけを残して、点まで縮める。
//! 触れるだけ・ほとんど重なって進む 2 本では箱が減らないので、その所はやめる（[`super::tangent_points`] などに任せる）。

use super::{newton_onto_in, values_of};
use crate::eval::Program;
use crate::interval::Interval;
use crate::mesh::Domain;

type P = [f64; 3];
/// 箱の左下と右上
type Cell = ([f64; 2], [f64; 2]);

/// 調べる箱の数の上限（全部・大きい箱 1 つの中）
const BUDGET: usize = 40_000;
const LOCAL: usize = 120;
/// 並んで進む所（マスの端から端まで箱の残るマス）がこれだけあれば、ほとんど平行な 2 本（縮小した $y=x^2$ と $y=x^2-2$）とみてやめる
const PARALLEL: usize = 6;

/// 触れていそうな所（中心と大きさ）
pub(super) type Touch = ([f64; 2], [f64; 2]);

/// 横切る交点と、触れていそうな所（箱が減らない所）。`h` は格子の 1 マス。
/// 区間演算の使えない式・波の多い式では空（途中まで見つかった点は返す）
pub(super) fn roots(f1: &Program, f2: &Program, dom: Domain, h: f64) -> (Vec<P>, Vec<Touch>) {
    let mut left = BUDGET;
    let both = |c: &Cell| {
        let b = [Interval::new(c.0[0], c.1[0]), Interval::new(c.0[1], c.1[1]), Interval::point(0.0)];
        [f1, f2].iter().all(|f| f.vars().len() <= 3 && { let r = f.eval_interval_dec(&b[..f.vars().len()]); !r.is_empty() && r.may_contain_zero() })
    };
    // 1 マスの大きさの箱まで
    let mut cells: Vec<Cell> = vec![([dom.lo[0], dom.lo[1]], [dom.hi[0], dom.hi[1]])];
    while cells.first().is_some_and(|c| c.1[0] - c.0[0] > 2.0 * h) {
        cells = cells.iter().flat_map(quarters).collect();
        if cells.len() > left {
            return Default::default();
        }
        left -= cells.len();
        cells.retain(both);
    }
    // 離れた箱から順に見ても、上限で切れる所が片寄らないように、箱の多い図（波・重なり）ではやめる
    if cells.len() > 1200 {
        return Default::default();
    }
    let (mut found, mut touches): (Vec<P>, Vec<Touch>) = Default::default();
    let mut parallel = 0;
    for start in cells {
        if parallel >= PARALLEL {
            break;
        }
        let mut inner = vec![start];
        let mut tried = false;
        while inner.first().is_some_and(|c| c.1[0] - c.0[0] > 1e-9 * h) {
            inner = inner.iter().flat_map(quarters).collect();
            if inner.len() > left {
                return (found, touches);
            }
            left -= inner.len();
            let size = inner.first().map_or(0.0, |c| c.1[0] - c.0[0]);
            // もう見つけた交点のそばの箱は、それ以上縮めない
            if size < 1e-3 * h {
                inner.retain(|c| !found.iter().any(|q| (q[0] - c.0[0]).hypot(q[1] - c.0[1]) < 1e-2 * h));
            }
            inner.retain(both);
            // ふつうに横切る交点は、ここからニュートン法で詰める（縮め続けると、1 つに 3 倍の時間が掛かる）
            if let Some(c) = inner.first().filter(|_| size < 1e-4 * h && !tried) {
                tried = true;
                let p = [0.5 * (c.0[0] + c.1[0]), 0.5 * (c.0[1] + c.1[1]), 0.0];
                if let Some(q) = newton_onto_in(&[f1, f2], &[p], h, 2)[0].filter(|q| (q[0] - p[0]).hypot(q[1] - p[1]) < 1e-3 * h && small(f1, *q, h) && small(f2, *q, h)) {
                    found.push(q);
                }
            }
            if inner.len() > LOCAL {
                let side = |k: usize, up: bool| inner.iter().map(|c| if up { c.1[k] } else { c.0[k] }).fold(if up { f64::MIN } else { f64::MAX }, if up { f64::max } else { f64::min });
                let (lo, hi) = ([side(0, false), side(1, false)], [side(0, true), side(1, true)]);
                let (p, size) = ([0.5 * (lo[0] + hi[0]), 0.5 * (lo[1] + hi[1])], [hi[0] - lo[0], hi[1] - lo[1]]);
                let along = (0..2).any(|k| size[k] >= 0.9 * (start.1[k] - start.0[k]));
                parallel += usize::from(along);
                if !along && !touches.iter().any(|(q, s)| (0..2).all(|k| (q[k] - p[k]).abs() <= 0.5 * (s[k] + size[k]))) {
                    touches.push((p, size));
                }
                inner.clear();
            }
        }
        for c in inner {
            let p = [0.5 * (c.0[0] + c.1[0]), 0.5 * (c.0[1] + c.1[1]), 0.0];
            if !found.iter().any(|q| (q[0] - p[0]).hypot(q[1] - p[1]) < 1e-6 * h) && small(f1, p, h) && small(f2, p, h) {
                found.push(p);
            }
        }
    }
    (found, touches)
}

/// 点のまわり（1/1000 マス先）に比べて、点のそばの値が 0 か。極と、0 を飛びこえる所を除く（値の決まる端の点は、そばの点で見る）
fn small(f: &Program, p: P, h: f64) -> bool {
    let ring = |r: f64| -> f64 {
        let pts: Vec<P> = [[0.0, 0.0], [1.0, 0.3], [-1.0, 0.3], [0.3, 1.0], [0.3, -1.0]].iter().map(|d| [p[0] + r * d[0], p[1] + r * d[1], 0.0]).collect();
        values_of(f)(&pts).into_iter().filter(|v| v.is_finite()).fold(f64::NAN, |m, v| m.max(v.abs()))
    };
    let (near, far) = (ring(1e-8 * h), ring(1e-3 * h));
    near <= 1e-1 * far
}

fn quarters(c: &Cell) -> [Cell; 4] {
    let m = [0.5 * (c.0[0] + c.1[0]), 0.5 * (c.0[1] + c.1[1])];
    [([c.0[0], c.0[1]], m), ([m[0], c.0[1]], [c.1[0], m[1]]), ([c.0[0], m[1]], [m[0], c.1[1]]), (m, c.1)]
}

/// `found`（線分からたどった交点）に、箱から見つけた点のうち、まだ無いものを足す。`found` の点は、`tol` より近い箱の点を 1 つずつ受け持つ
pub(super) fn add_missing(mut found: Vec<P>, boxes: Vec<P>, tol: f64) -> Vec<P> {
    let far = |p: &P, q: &P| (p[0] - q[0]).hypot(p[1] - q[1]);
    let mut taken = vec![false; boxes.len()];
    for p in &found {
        let near = (0..boxes.len()).filter(|&k| !taken[k] && far(p, &boxes[k]) < tol).min_by(|a, b| far(p, &boxes[*a]).total_cmp(&far(p, &boxes[*b])));
        if let Some(k) = near {
            taken[k] = true;
        }
    }
    found.extend(boxes.into_iter().zip(taken).filter(|(_, t)| !t).map(|(p, _)| p));
    found
}
