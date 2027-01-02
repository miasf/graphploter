//! 2D の陰関数の曲線で、格子のマスの 4 つの角だけでは足りないマスを、細かい格子で描き直す。
//!
//! - **値の有る角と無い角が混ざるマス**（$\sqrt{1-x^2-y^2}=\frac1{10}$ の円・$y=\ln x$ の $x=0$ のそば）。角の 1 つに値が無いだけで
//!   マスの全部を描かずにいたので、曲線が定義域の縁の 1 マス手前で切れたり、縁に沿う曲線がほとんど消えたりした
//! - **マスの 1 辺を 2 回横切るマス**（尖った点の先・原点に集まる細い葉。$y^2(1-x^2)=(x^2+2y-1)^2$ の両端）。角の符号はそろっているので、
//!   先の細い所が切れ切れの粒になっていた
//!
//! マスを [`PARTS`] 等分し、まだ値の有る角と無い角が混ざる小さいマスは、もう 1 回だけ等分する。曲線が通らないと区間演算で分かるマスは調べない。
//! 交点は二分で詰め、$|F|$ が小さくならない所（極・跳び）は結ばない。

use super::{eval_2d, may_vanish_2d, too_short, Domain};
use crate::eval::Program;

/// 1 回の等分の数
const PARTS: usize = 8;
/// 1 回に描き直すマスの数の上限（波打つ式・ざらざらした式では、どのマスも当てはまる。[`crate::unresolved`] に任せる）
const MOST: usize = 1500;

/// 描き直すマス（左下と大きさ）
type Cell = ([f64; 2], [f64; 2]);

/// 値の有る角と無い角が混ざり、曲線が通りうるマス（番号 i + j n）。`f` は (n + 1)² 点の値
pub(super) fn ragged(prog: &Program, f: &[f64], dom: Domain, n: usize) -> Vec<usize> {
    let m = n + 1;
    // 全部の点に値がある式（ほとんどの式）では、何もしない
    if f.iter().all(|v| v.is_finite()) {
        return Vec::new();
    }
    let mut out = Vec::new();
    for j in 0..n {
        for i in 0..n {
            let k = j * m + i;
            let good = [f[k], f[k + 1], f[k + m], f[k + m + 1]].iter().filter(|v| v.is_finite()).count();
            if good != 0 && good != 4 {
                out.push(j * n + i);
            }
        }
    }
    if out.len() > 4 * MOST {
        return Vec::new();
    }
    let half = [(dom.hi[0] - dom.lo[0]) / (2 * n) as f64, (dom.hi[1] - dom.lo[1]) / (2 * n) as f64];
    out.retain(|c| may_vanish_2d(prog, [dom.at(0, (c % n) as f64 + 0.5, n), dom.at(1, (c / n) as f64 + 0.5, n)], half));
    if out.len() > MOST {
        return Vec::new();
    }
    let at = |c: usize| cell_of(dom, n, c);
    let keep = changes_before_the_edge(prog, &out.iter().map(|c| at(*c)).collect::<Vec<_>>());
    out.into_iter().zip(keep).filter(|(_, k)| *k).map(|(c, _)| c).collect()
}

/// マス（番号 i + j n）の左下と大きさ
fn cell_of(dom: Domain, n: usize, c: usize) -> Cell {
    let (a, b) = ([dom.at(0, (c % n) as f64, n), dom.at(1, (c / n) as f64, n)], [dom.at(0, (c % n) as f64 + 1.0, n), dom.at(1, (c / n) as f64 + 1.0, n)]);
    (a, [b[0] - a[0], b[1] - a[1]])
}

/// 値の有る角と無い角が混ざるマスの中で、値のある所の縁までに符号が変わるか。角の符号と、値の有る角から無い角へ詰めた縁の値の符号が
/// 1 つでも違えば真。曲線の無い縁（ほとんどの縁）を、等分せずに外す
fn changes_before_the_edge(prog: &Program, cells: &[Cell]) -> Vec<bool> {
    let corner = |(p, s): &Cell, k: usize| [p[0] + s[0] * [0.0, 1.0, 1.0, 0.0][k], p[1] + s[1] * [0.0, 0.0, 1.0, 1.0][k]];
    let eval = |pts: &[[f64; 2]]| eval_2d(prog, &pts.iter().map(|p| p[0]).collect::<Vec<_>>(), &pts.iter().map(|p| p[1]).collect::<Vec<_>>());
    let f = eval(&cells.iter().flat_map(|c| (0..4).map(move |k| corner(c, k))).collect::<Vec<_>>());
    // マスごとの符号（負・正が出たか）
    let mut seen = vec![[false; 2]; cells.len()];
    // (マス, 値の有る側, 無い側, 有る側の値, 始めの値)。辺と対角線
    let mut ways: Vec<(usize, [f64; 2], [f64; 2], f64, f64)> = Vec::new();
    for (i, c) in cells.iter().enumerate() {
        let v = &f[4 * i..4 * i + 4];
        v.iter().filter(|v| v.is_finite()).for_each(|v| seen[i][usize::from(*v >= 0.0)] = true);
        for (a, b) in [(0, 1), (1, 2), (2, 3), (3, 0), (0, 2), (1, 3)] {
            if v[a].is_finite() != v[b].is_finite() {
                let (a, b) = if v[a].is_finite() { (a, b) } else { (b, a) };
                ways.push((i, corner(c, a), corner(c, b), v[a], v[a]));
            }
        }
    }
    for round in 0..26 {
        // 12 回で決まらなければ、値が 0 へ近づいている所だけを続ける（縁の 1/10000 マス内側を通る曲線。縮小した √(y − x²) = 1/20 の急な所）
        ways.retain(|w| seen[w.0] != [true; 2] && (round < 12 || w.3.abs() < 0.3 * w.4.abs()));
        let mid: Vec<[f64; 2]> = ways.iter().map(|(_, a, b, ..)| [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1])]).collect();
        for ((w, m), v) in ways.iter_mut().zip(&mid).zip(eval(&mid)) {
            if v.is_finite() {
                (w.1, w.3) = (*m, v);
                seen[w.0][usize::from(v >= 0.0)] = true;
            } else {
                w.2 = *m;
            }
        }
    }
    seen.into_iter().map(|s| s == [true; 2]).collect()
}

/// マス `cells`（番号 i + j n）の中の曲線を、線分（2 点と NaN）にして `pts` に足す
pub(super) fn trace(prog: &Program, dom: Domain, n: usize, cells: &[usize], pts: &mut Vec<f32>) {
    let first: Vec<Cell> = cells.iter().map(|&c| cell_of(dom, n, c)).collect();
    let scale = ((dom.hi[0] - dom.lo[0]) + (dom.hi[1] - dom.lo[1])) as f32;
    let mut fine = Vec::new();
    let mut mixed = march::<PARTS>(prog, &first, scale, &mut fine);
    mixed.retain(|(p, s)| may_vanish_2d(prog, [p[0] + 0.5 * s[0], p[1] + 0.5 * s[1]], [0.5 * s[0], 0.5 * s[1]]));
    let mut keep = changes_before_the_edge(prog, &mixed).into_iter();
    mixed.retain(|_| keep.next() == Some(true));
    // 定義域の縁が長いときは、等分を粗くする
    let last = if mixed.len() <= 2 * MOST {
        march::<PARTS>(prog, &mixed, scale, &mut fine)
    } else if mixed.len() <= 8 * MOST {
        march::<{ PARTS / 2 }>(prog, &mixed, scale, &mut fine)
    } else {
        Vec::new()
    };
    beside_the_edge(prog, &last, scale, &mut fine);
    let cell = [(dom.hi[0] - dom.lo[0]) / n as f64, (dom.hi[1] - dom.lo[1]) / n as f64];
    pts.extend(straighten(&fine, cell));
}

/// 等分しても値の有る角と無い角が混ざる小さいマスで、縁のすぐ内側を通る曲線（急な所の $\sqrt{y-x^2}=\frac1{20}$ は、縁まで小さいマスの 1/100）を結ぶ。
/// マスの 4 辺の上の零点が、値の無い角へ向かう辺（縁まで詰めて、途中で符号が変わる所）も入れてちょうど 2 つなら、その間
fn beside_the_edge(prog: &Program, cells: &[Cell], scale: f32, pts: &mut Vec<f32>) {
    if cells.is_empty() || cells.len() > 16 * MOST {
        return;
    }
    let corner = |(p, s): &Cell, k: usize| [p[0] + s[0] * [0.0, 1.0, 1.0, 0.0][k], p[1] + s[1] * [0.0, 0.0, 1.0, 1.0][k]];
    let eval = |pts: &[[f64; 2]]| eval_2d(prog, &pts.iter().map(|p| p[0]).collect::<Vec<_>>(), &pts.iter().map(|p| p[1]).collect::<Vec<_>>());
    let f = eval(&cells.iter().flat_map(|c| (0..4).map(move |k| corner(c, k))).collect::<Vec<_>>());
    // (マス, 始めの側, 反対側, 始めの値, 符号が変わったか)
    let mut ways: Vec<(usize, [f64; 2], [f64; 2], f64, bool)> = Vec::new();
    for (i, c) in cells.iter().enumerate() {
        for (a, b) in [(0, 1), (1, 2), (2, 3), (3, 0)] {
            let (u, v) = (f[4 * i + a], f[4 * i + b]);
            let (a, b, u, v) = if u.is_finite() { (a, b, u, v) } else { (b, a, v, u) };
            if u.is_finite() && (v.is_nan() || (u < 0.0) != (v < 0.0)) {
                ways.push((i, corner(c, a), corner(c, b), u, v.is_finite()));
            }
        }
    }
    let first: Vec<f64> = ways.iter().map(|w| w.3.abs()).collect();
    let mut now = first.clone();
    for _ in 0..30 {
        let mid: Vec<[f64; 2]> = ways.iter().map(|(_, a, b, ..)| [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1])]).collect();
        for (((w, m), v), now) in ways.iter_mut().zip(&mid).zip(eval(&mid)).zip(&mut now) {
            if v.is_finite() && (v < 0.0) == (w.3 < 0.0) {
                (w.1, *now) = (*m, v.abs());
            } else {
                w.2 = *m;
                w.4 |= v.is_finite();
            }
        }
    }
    let mut k = 0;
    while k < ways.len() {
        let n = ways[k..].iter().take_while(|w| w.0 == ways[k].0).count();
        let roots: Vec<[f64; 2]> = (k..k + n).filter(|&j| ways[j].4 && now[j] <= 1e-2 * first[j]).map(|j| ways[j].1).collect();
        k += n;
        if let [a, b] = roots[..] {
            let (a, b) = (crate::origin::xy2(a), crate::origin::xy2(b));
            if !too_short([a[0], a[1], 0.0], [b[0], b[1], 0.0], scale) {
                pts.extend([a[0], a[1], 0.0, b[0], b[1], 0.0, f32::NAN, f32::NAN, f32::NAN]);
            }
        }
    }
}

/// 線分（2 点と NaN）を端どうしでつなぎ、まっすぐに近い所の頂点を抜く（頂点の数を、ふつうのマスと同じくらいにする）。
/// ずれはマスの 1/100 まで、1 本の長さは 1 マスまで。途中で枝分かれする点・端の点は残す
fn straighten(pts: &[f32], cell: [f64; 2]) -> Vec<f32> {
    type Key = (u32, u32);
    let key = |p: &[f32]| -> Key { ((p[0] + 0.0).to_bits(), (p[1] + 0.0).to_bits()) };
    let segs: Vec<(Key, Key)> = pts.chunks_exact(9).map(|s| (key(&s[..2]), key(&s[3..5]))).collect();
    let mut at: crate::adaptive::HashMap<Key, Vec<usize>> = Default::default();
    for (i, (a, b)) in segs.iter().enumerate() {
        at.entry(*a).or_default().push(i);
        at.entry(*b).or_default().push(i);
    }
    let place = |k: Key| [f64::from(f32::from_bits(k.0)) / cell[0], f64::from(f32::from_bits(k.1)) / cell[1]];
    let mut used = vec![false; segs.len()];
    let mut out = Vec::new();
    // 端・枝分かれから始め、残った輪は、どこからでも
    let ends = (0..segs.len()).flat_map(|i| [(i, segs[i].0), (i, segs[i].1)]).filter(|(_, k)| at[k].len() != 2);
    let rest = (0..segs.len()).map(|i| (i, segs[i].0));
    for (first, start) in ends.chain(rest) {
        if used[first] {
            continue;
        }
        let (mut line, mut i, mut from) = (vec![start], first, start);
        loop {
            used[i] = true;
            from = if segs[i].0 == from { segs[i].1 } else { segs[i].0 };
            line.push(from);
            let next = &at[&from];
            match next.iter().find(|&&j| !used[j]) {
                Some(&j) if next.len() == 2 => i = j,
                _ => break,
            }
        }
        let p: Vec<[f64; 2]> = line.iter().map(|k| place(*k)).collect();
        let mut a = 0;
        while a + 1 < p.len() {
            let mut b = a + 1;
            while b + 1 < p.len() {
                let d = [p[b + 1][0] - p[a][0], p[b + 1][1] - p[a][1]];
                let l = d[0].hypot(d[1]);
                let straight = |q: &[f64; 2]| ((q[0] - p[a][0]) * d[1] - (q[1] - p[a][1]) * d[0]).abs() <= 0.01 * l;
                if l > 1.0 || l == 0.0 || !p[a + 1..=b].iter().all(straight) {
                    break;
                }
                b += 1;
            }
            let (u, v) = (line[a], line[b]);
            out.extend([f32::from_bits(u.0), f32::from_bits(u.1), 0.0, f32::from_bits(v.0), f32::from_bits(v.1), 0.0, f32::NAN, f32::NAN, f32::NAN]);
            a = b;
        }
    }
    out
}

/// マスを P 等分して曲線を結ぶ。値の有る角と無い角が混ざる小さいマスを返す
fn march<const P: usize>(prog: &Program, cells: &[Cell], scale: f32, pts: &mut Vec<f32>) -> Vec<Cell> {
    let m = P + 1;
    let (mut xs, mut ys) = (Vec::with_capacity(cells.len() * m * m), Vec::with_capacity(cells.len() * m * m));
    for (p, s) in cells {
        for k in 0..m * m {
            // 隣のマスと同じ辺の上の点が同じ値になるように、端は足し算 1 回で
            xs.push(p[0] + s[0] * ((k % m) as f64 / P as f64));
            ys.push(p[1] + s[1] * ((k / m) as f64 / P as f64));
        }
    }
    let f = eval_2d(prog, &xs, &ys);
    let changes = |a: usize, b: usize| f[a].is_finite() && f[b].is_finite() && (f[a] < 0.0) != (f[b] < 0.0);
    // 符号の変わる辺（横・縦）の交点
    let mut edges: Vec<(usize, usize)> = Vec::new();
    for c in 0..cells.len() {
        for k in 0..m * m {
            let a = c * m * m + k;
            for b in [(k % m < P).then_some(a + 1), (k / m < P).then_some(a + m)].into_iter().flatten() {
                if changes(a, b) {
                    edges.push((a, b));
                }
            }
        }
    }
    let at: crate::adaptive::HashMap<(usize, usize), [f64; 2]> = edges
        .iter()
        .zip(roots(prog, &edges.iter().map(|&(a, b)| ([xs[a], ys[a]], [xs[b], ys[b]], f[a], f[b])).collect::<Vec<_>>()))
        .filter_map(|(e, p)| p.map(|p| (*e, p)))
        .collect();
    let mut mixed = Vec::new();
    for (c, (_, s)) in cells.iter().enumerate() {
        for k in (0..P * P).map(|k| c * m * m + (k / P) * m + k % P) {
            let v = [k, k + 1, k + m + 1, k + m];
            let good = v.iter().filter(|&&q| f[q].is_finite()).count();
            if good != 4 {
                if good != 0 {
                    mixed.push(([xs[k], ys[k]], [s[0] / P as f64, s[1] / P as f64]));
                }
                continue;
            }

            let cross: Vec<[f64; 2]> = (0..4).filter_map(|e| at.get(&(v[e].min(v[(e + 1) % 4]), v[e].max(v[(e + 1) % 4])))).copied().collect();
            let pairs: &[(usize, usize)] = match cross.len() {
                2 => &[(0, 1)],
                4 => {
                    let center = v.iter().map(|&q| f[q]).sum::<f64>();
                    if (center < 0.0) == (f[v[0]] < 0.0) { &[(0, 1), (2, 3)] } else { &[(0, 3), (1, 2)] }
                }
                _ => &[],
            };
            for &(a, b) in pairs {
                let (a, b) = (crate::origin::xy2(cross[a]), crate::origin::xy2(cross[b]));
                if !too_short([a[0], a[1], 0.0], [b[0], b[1], 0.0], scale) {
                    pts.extend([a[0], a[1], 0.0, b[0], b[1], 0.0, f32::NAN, f32::NAN, f32::NAN]);
                }
            }
        }
    }
    mixed
}

/// 符号の違う 2 点の間の零点を二分で詰める。$|F|$ が小さくならない所（極・跳び）・途中で値の無くなる所は None
fn roots(prog: &Program, edges: &[([f64; 2], [f64; 2], f64, f64)]) -> Vec<Option<[f64; 2]>> {
    let mut now = edges.to_vec();
    for _ in 0..24 {
        let mid: Vec<[f64; 2]> = now.iter().map(|(a, b, ..)| [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1])]).collect();
        let v = eval_2d(prog, &mid.iter().map(|p| p[0]).collect::<Vec<_>>(), &mid.iter().map(|p| p[1]).collect::<Vec<_>>());
        for ((e, m), v) in now.iter_mut().zip(mid).zip(v) {
            if v.is_nan() || (v < 0.0) == (e.2 < 0.0) {
                (e.0, e.2) = (m, v);
            } else {
                (e.1, e.3) = (m, v);
            }
        }
    }
    now.iter()
        .zip(edges)
        .map(|(e, was)| (e.2.abs().max(e.3.abs()) <= 1e-2 * was.2.abs().max(was.3.abs())).then_some([0.5 * (e.0[0] + e.1[0]), 0.5 * (e.0[1] + e.1[1])]))
        .collect()
}
