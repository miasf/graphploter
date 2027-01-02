//! 2 本の曲線が一部だけ重なる連立（$y=\lvert x\rvert,\ y=x$ の $x\ge0$・$y=\min(3,x),\ y=\max(x,2)$ の $2\le x\le3$）の、重なる部分。
//!
//! 全部が重なる 2 本は [`super::vanishes_on`] が見つけるが、一部だけのときは交点を探す道に入り、線分が解なのに、点がいくつか出るだけだった。
//!
//! 1 本目の折れ線の頂点を曲線の上へ寄せ、2 本目の値が丸めの大きさで 0 の頂点どうしを結ぶ線分を残す。重なりの端は、重なる頂点と
//! 重ならない頂点の間を二分で詰める。高い次数で触れるだけの 2 本（$y=\sin x,\ y=x$ の原点）は、差が丸めより大きいので重ならない。

use super::{gradients, values_of};
use crate::eval::Program;
use crate::mesh::Domain;

type P = [f64; 3];

/// 重なりとみなす、続いた線分の数の下限
const LEAST: usize = 4;

/// 点を `f` = 0 の上へ寄せる（勾配の向きのニュートン法）
fn onto(f: &Program, mut pts: Vec<P>, d: f64) -> Vec<P> {
    for _ in 0..6 {
        let (v, g) = (values_of(f)(&pts), gradients(f, &pts, d));
        for ((p, v), g) in pts.iter_mut().zip(v).zip(g) {
            let n = g[0] * g[0] + g[1] * g[1];
            if v.is_finite() && n > 0.0 && n.is_finite() {
                p[0] -= v * g[0] / n;
                p[1] -= v * g[1] / n;
            }
        }
    }
    pts
}

/// 折れ線の頂点を、`f` = 0 の上へ寄せる。1 歩が 1 マス `h` の 1/20 より長い頂点（曲線の特異点・極のそば）は動かさない
pub(super) fn settle(f: &Program, mut pts: Vec<P>, h: f64) -> Vec<P> {
    for _ in 0..2 {
        let (v, g) = (values_of(f)(&pts), gradients(f, &pts, 1e-5 * h));
        for ((p, v), g) in pts.iter_mut().zip(v).zip(g) {
            let n = g[0] * g[0] + g[1] * g[1];
            let step = v.abs() / n.sqrt();
            if step.is_finite() && step <= 0.05 * h {
                p[0] -= v * g[0] / n;
                p[1] -= v * g[1] / n;
            }
        }
    }
    pts
}

/// 曲線 `f1` = 0 の折れ線 `line`（2 点と NaN の組）のうち、`f2` = 0 でもある部分（同じ形）。重なりが無ければ None
pub(crate) fn part(f1: &Program, f2: &Program, line: &[f32], dom: Domain) -> Option<Vec<f32>> {
    let size = [dom.hi[0] - dom.lo[0], dom.hi[1] - dom.lo[1]];
    let d = 1e-7 * size[0].min(size[1]);
    let segs: Vec<[P; 2]> = line
        .chunks(9)
        .filter(|s| s.len() >= 6 && s[..6].iter().all(|v| v.is_finite()))
        .map(|s| [[crate::origin::abs64(s[0], 0), crate::origin::abs64(s[1], 1), 0.0], [crate::origin::abs64(s[3], 0), crate::origin::abs64(s[4], 1), 0.0]])
        .collect();
    // 点ごとに、2 本目の値が、表示範囲の幅の 1/20 離れた所の値の 10⁻¹³ 倍以下で、2 本目の曲線までの 1 次の見積もりの距離も
    // 表示範囲の幅の 10⁻⁷ 倍以下か（e^x は 50 進むと 10²¹ 倍になるので、値だけでは、離れた所でも 0 に見える）
    let both = |pts: &[P]| -> Vec<bool> {
        let v = values_of(f2)(pts);
        let around: Vec<P> = pts.iter().flat_map(|p| [[1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]].map(|s| [p[0] + 0.05 * size[0] * s[0], p[1] + 0.05 * size[1] * s[1], 0.0])).collect();
        let w = values_of(f2)(&around);
        let g = gradients(f2, pts, d);
        let close = |v: f64, g: &P| !(v.abs() > d * g[0].hypot(g[1]));
        v.iter().zip(w.chunks_exact(4)).zip(&g).map(|((v, w), g)| v.is_finite() && close(*v, g) && v.abs() <= 1e-13 * w.iter().filter(|w| w.is_finite()).fold(0.0f64, |m, w| m.max(w.abs()))).collect()
    };
    // まず、値がはっきり 0 でない頂点ばかりの式（ほとんどの連立）を、値だけで見分ける
    let ends: Vec<P> = segs.iter().flatten().copied().collect();
    let most = values_of(f2)(&ends).into_iter().filter(|v| v.is_finite()).fold(0.0f64, |m, v| m.max(v.abs()));
    if values_of(f2)(&ends).iter().filter(|v| v.abs() <= 1e-4 * most).count() < 2 * LEAST {
        return None;
    }
    let ends = onto(f1, ends, d);
    let on = both(&ends);
    if on.chunks_exact(2).filter(|w| w[0] && w[1]).count() < LEAST {
        return None;
    }
    let mut out = Vec::new();
    let mut put = |a: P, b: P| {
        let (a, b) = (crate::origin::p32(a), crate::origin::p32(b));
        if a != b {
            out.extend([a, b, [f32::NAN; 3]].concat());
        }
    };
    for (p, on) in ends.chunks_exact(2).zip(on.chunks_exact(2)) {
        match on {
            [true, true] => put(p[0], p[1]),
            [false, false] => {}
            _ => {
                let (mut a, mut b) = if on[0] { (p[0], p[1]) } else { (p[1], p[0]) };
                let start = a;
                for _ in 0..40 {
                    let m = onto(f1, vec![[0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1]), 0.0]], d);
                    if both(&m)[0] { a = m[0] } else { b = m[0] }
                }
                put(start, a);
            }
        }
    }
    Some(out)
}

/// 点 p から、線分（2 点と NaN の組）までの距離が r 以下か
pub(crate) fn near(line: &[f32], p: P, r: f64) -> bool {
    line.chunks_exact(9).any(|s| {
        let (a, b) = ([f64::from(s[0]), f64::from(s[1])], [f64::from(s[3]), f64::from(s[4])]);
        let q = crate::origin::p32(p);
        let q = [f64::from(q[0]), f64::from(q[1])];
        let d = [b[0] - a[0], b[1] - a[1]];
        let t = (((q[0] - a[0]) * d[0] + (q[1] - a[1]) * d[1]) / (d[0] * d[0] + d[1] * d[1])).clamp(0.0, 1.0);
        (q[0] - a[0] - t * d[0]).hypot(q[1] - a[1] - t * d[1]) <= r
    })
}
