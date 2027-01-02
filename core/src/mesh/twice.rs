//! 2D の陰関数の曲線で、マスより細い帯（$(x-y)^2=10^{-4}$・$|y-x|=\frac1{100}$ のような、すぐ隣を並んで通る 2 本）をなぞる。
//!
//! 帯がマスより細いと、格子点の符号はどれもそろっていて、辺を 2 回横切っていることが見えない。数が少なければ、そのマスだけを
//! [`super::fine_cells`] の細かい格子で描き直す。広く縮小した図では、そういうマスが帯に沿って何百も並ぶので、ここで:
//!
//! 1. 格子の線ごとに $|F|$ の谷を三分探索で詰め、谷の底で符号が逆になる点を、辺の途中の点として足す
//! 2. その点と両端の間の零点を二分で詰める（1 本の辺に 2 つ）
//! 3. マスの縁を、角と途中の点の並びとして 1 周し、符号の変わる所どうしを結ぶ。4 か所で変わるときは、真ん中の値で結び方を決める

use super::{eval_2d, scan, too_short};
use crate::eval::Program;

type P2 = [f64; 2];

/// 調べる辺の数の上限（格子点の数に対する割合の逆数）。これより多ければ、帯でなく波か模様
const SHARE: usize = 24;

/// 格子 `m × m`（値 `f`）の、マスより細い帯の通るマス（番号 i + j (m − 1)）と、その中の線分
pub(super) struct Strips {
    pub cells: crate::adaptive::HashSet<usize>,
    pub segments: Vec<f32>,
}

/// 多すぎて調べないか、帯が無ければ None
pub(super) fn strips(prog: &Program, f: &[f64], xs: &[f64], ys: &[f64], m: usize, scale: f32) -> Option<Strips> {
    let mids = valleys(prog, f, xs, ys, m)?;
    let n = m - 1;
    let mut cells = crate::adaptive::HashSet::default();
    for id in mids.keys() {
        let (i, j, down) = (id / 2 % m, id / 2 / m, id % 2 == 1);
        // 辺の両側のマス
        let other = if down { i.checked_sub(1).map(|i| (i, j)) } else { j.checked_sub(1).map(|j| (i, j)) };
        cells.extend([Some((i, j)), other].into_iter().flatten().filter(|&(i, j)| i < n && j < n).map(|(i, j)| j * n + i));
    }
    let mut order: Vec<usize> = cells.iter().copied().collect();
    order.sort_unstable();
    // マスの縁の点の並び（角と途中の点。最後の印が、途中の点か）
    let corner = |k: usize| ([xs[k], ys[k]], f[k], false);
    let rings: Vec<Vec<(P2, f64, bool)>> = order
        .iter()
        .map(|c| {
            let k = c / n * m + c % n;
            let ks = [k, k + 1, k + m + 1, k + m];
            if ks.iter().any(|&k| !f[k].is_finite()) {
                return Vec::new();
            }
            (0..4).flat_map(|e| {
                let (a, b) = (ks[e], ks[(e + 1) % 4]);
                let id = 2 * a.min(b) + usize::from(a.abs_diff(b) == m);
                std::iter::once(corner(a)).chain(mids.get(&id).map(|&(p, v)| (p, v, true)))
            }).collect()
        })
        .collect();
    cells.retain(|c| order.binary_search(c).is_ok_and(|i| !rings[i].is_empty()));
    // 符号の変わる隣どうしの間の零点
    let ends: Vec<(usize, usize)> = rings.iter().enumerate().flat_map(|(c, r)| (0..r.len()).filter(|&k| (r[k].1 < 0.0) != (r[(k + 1) % r.len()].1 < 0.0)).map(move |k| (c, k))).collect();
    let zeros = bisect(prog, &ends.iter().map(|&(c, k)| [k, (k + 1) % rings[c].len()].map(|k| (rings[c][k].0, rings[c][k].1))).collect::<Vec<_>>());
    let mut segments = Vec::new();
    let mut put = |a: P2, b: P2| {
        let (p, q) = (crate::origin::xy32(a[0], a[1]), crate::origin::xy32(b[0], b[1]));
        if !too_short(p, q, scale) {
            segments.extend(crate::origin::seg2(a, b));
        }
    };
    // 4 か所で変わるマス: (零点 4 つ, 調べる点, 帯の側が負か)
    let mut four: Vec<([P2; 4], P2, bool)> = Vec::new();
    let mut from = 0;
    for (c, ring) in rings.iter().enumerate() {
        let here = ends[from..].iter().take_while(|e| e.0 == c).count();
        let (ks, z) = (&ends[from..from + here], zeros[from..from + here].iter().copied().collect::<Option<Vec<P2>>>());
        from += here;
        match z.as_deref() {
            Some(&[a, b]) => put(a, b),
            Some(&[a, b, c, d]) => {
                // 零点の間の 4 つの弧。弧 0 と 2・弧 1 と 3 は符号が同じ。途中の点の多い組が、帯の側
                let arc = |k: usize| {
                    let (u, v) = (ks[k].1, ks[(k + 1) % 4].1);
                    (1..=(v + ring.len() - u) % ring.len()).map(move |s| (u + s) % ring.len())
                };
                let count = |k: usize| arc(k).chain(arc(k + 2)).filter(|&i| ring[i].2).count();
                let first = usize::from(count(1) > count(0));
                let inner = |k: usize| arc(k).max_by_key(|&i| ring[i].2).unwrap_or(0);
                let (u, v) = (inner(first), inner(first + 2));
                let z = if first == 0 { [a, b, c, d] } else { [b, c, d, a] };
                four.push((z, [0.5 * (ring[u].0[0] + ring[v].0[0]), 0.5 * (ring[u].0[1] + ring[v].0[1])], ring[u].1 < 0.0));
            }
            _ => {}
        }
    }
    let middle = eval_2d(prog, &four.iter().map(|q| q.1[0]).collect::<Vec<_>>(), &four.iter().map(|q| q.1[1]).collect::<Vec<_>>());
    for (([a, b, c, d], _, negative), v) in four.into_iter().zip(middle) {
        // 真ん中も帯の側なら、2 つの弧はつながっている: 間の零点どうしを結ぶ。違えば、弧を 1 つずつ切り取る
        if (v < 0.0) == negative {
            put(b, c);
            put(d, a);
        } else {
            put(a, b);
            put(c, d);
        }
    }
    Some(Strips { cells, segments })
}

/// 両端の符号がそろい、途中で逆になる辺: 番号（2 × 始点 + 縦なら 1）→ 逆の符号の点とその値
fn valleys(prog: &Program, f: &[f64], xs: &[f64], ys: &[f64], m: usize) -> Option<crate::adaptive::HashMap<usize, (P2, f64)>> {
    // (辺の番号, 始点, 辺の向き, 符号, 外側の大きさ)
    let mut list: Vec<(usize, P2, P2, f64, f64)> = Vec::new();
    for dir in 0..2 {
        let step = if dir == 0 { 1 } else { m };
        let room = scan::valley_edges(f, m, dir, |k| {
            let [a, b, c, d] = [f[k - step], f[k], f[k + step], f[k + 2 * step]];
            let s = a.signum();
            let outer = 0.5 * a.abs() + 0.5 * d.abs();
            if a.is_finite() && d.is_finite() && b * s >= 0.0 && c * s >= 0.0 && (b.abs() + c.abs() < 0.5 * outer || folded(a, b, c, d)) {
                list.push((2 * k + dir, [xs[k], ys[k]], [xs[k + step] - xs[k], ys[k + step] - ys[k]], s, outer));
            }
            list.len() <= m * m / SHARE
        });
        if !room {
            return None;
        }
    }
    let mut out = crate::adaptive::HashMap::default();
    // 谷の底まで待たず、符号が逆になった所でやめる
    let (mut lo, mut hi) = (vec![0.0f64; list.len()], vec![1.0f64; list.len()]);
    let mut left: Vec<usize> = (0..list.len()).collect();
    for _ in 0..24 {
        let ts: Vec<(usize, f64)> = left.iter().flat_map(|&c| { let d = (hi[c] - lo[c]) / 3.0; [(c, lo[c] + d), (c, hi[c] - d)] }).collect();
        let at = |&(c, t): &(usize, f64)| { let (_, p, d, ..) = list[c]; [p[0] + d[0] * t, p[1] + d[1] * t] };
        let ps: Vec<P2> = ts.iter().map(at).collect();
        let v = eval_2d(prog, &ps.iter().map(|p| p[0]).collect::<Vec<_>>(), &ps.iter().map(|p| p[1]).collect::<Vec<_>>());
        for (pair, v) in ts.chunks_exact(2).zip(v.chunks_exact(2)) {
            let (c, s) = (pair[0].0, list[pair[0].0].3);
            let g = |v: f64| if v.is_nan() { f64::INFINITY } else { s * v };
            let low = usize::from(g(v[1]) < g(v[0]));
            if g(v[low]) < -1e-9 * list[c].4 {
                out.insert(list[c].0, (at(&pair[low]), v[low]));
            } else if low == 1 {
                lo[c] = pair[0].1;
            } else {
                hi[c] = pair[1].1;
            }
        }
        left.retain(|c| !out.contains_key(&list[*c].0));
    }
    (!out.is_empty()).then_some(out)
}

/// 両側の直線を延ばすと、同じ所で 0 になる（|y − x| のような折れた谷）
fn folded(a: f64, b: f64, c: f64, d: f64) -> bool {
    b.abs() / (a.abs() - b.abs()) + c.abs() / (d.abs() - c.abs()) <= 1.05
}

/// 符号の違う 2 点の間の零点。|F| が小さくならなければ None（極・跳び）
fn bisect(prog: &Program, pairs: &[[(P2, f64); 2]]) -> Vec<Option<P2>> {
    let mut now = pairs.to_vec();
    for _ in 0..20 {
        let mid: Vec<P2> = now.iter().map(|[a, b]| [0.5 * (a.0[0] + b.0[0]), 0.5 * (a.0[1] + b.0[1])]).collect();
        let v = eval_2d(prog, &mid.iter().map(|p| p[0]).collect::<Vec<_>>(), &mid.iter().map(|p| p[1]).collect::<Vec<_>>());
        for ((e, m), v) in now.iter_mut().zip(mid).zip(v) {
            if v.is_nan() || (v < 0.0) == (e[0].1 < 0.0) { e[0] = (m, v) } else { e[1] = (m, v) }
        }
    }
    now.iter()
        .zip(pairs)
        .map(|([a, b], [p, q])| (a.1.abs().max(b.1.abs()) <= 1e-2 * p.1.abs().max(q.1.abs())).then_some([0.5 * (a.0[0] + b.0[0]), 0.5 * (a.0[1] + b.0[1])]))
        .collect()
}
