//! 格子の値から図形を作る: 値のある所の塗り・等高線・等値面。境は、辺の上で二分して決める（格子の目の粗さでぎざぎざにしない）

use std::collections::HashMap;

pub type P2 = [f64; 2];
pub type P3 = [f64; 3];

/// 四角い格子（横 `across`・縦 `up` 個の点）
#[derive(Debug, Clone, Copy)]
pub struct Grid {
    pub from: P2,
    pub to: P2,
    pub across: usize,
    pub up: usize,
}

impl Grid {
    pub fn at(&self, i: usize, j: usize) -> P2 {
        let one = |a: f64, b: f64, k: usize, n: usize| a + (b - a) * k as f64 / (n - 1) as f64;
        [one(self.from[0], self.to[0], i, self.across), one(self.from[1], self.to[1], j, self.up)]
    }
}

fn mix(a: P2, b: P2, t: f64) -> P2 {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

/// 塗り: 三角形の頂点と値・縁の線分
#[derive(Debug, Clone, Default)]
pub struct Fill {
    pub corners: Vec<(P2, f64)>,
    pub rim: Vec<[P2; 2]>,
}

/// 値のある所を塗る。`solve(点, 値のある側の格子の点の番号)` は、点での値（外なら None）
pub fn fill(g: &Grid, values: &[Option<f64>], solve: &mut dyn FnMut(P2, usize) -> Option<f64>) -> Fill {
    let mut out = Fill::default();
    let mut known: HashMap<(usize, usize), (P2, f64)> = HashMap::new();
    let spot = |k: usize| g.at(k % g.across, k / g.across);
    let mut edge = |a: usize, b: usize| -> (P2, f64) {
        // a が中、b が外
        *known.entry((a, b)).or_insert_with(|| {
            let (p, q) = (spot(a), spot(b));
            let (mut lo, mut hi, mut best) = (0.0, 1.0, values[a].unwrap_or(0.0));
            for _ in 0..18 {
                let m = 0.5 * (lo + hi);
                match solve(mix(p, q, m), a) {
                    Some(v) => (lo, best) = (m, v),
                    None => hi = m,
                }
            }
            (mix(p, q, lo), best)
        })
    };
    for j in 0..g.up - 1 {
        for i in 0..g.across - 1 {
            let k = j * g.across + i;
            let c = [k, k + 1, k + 1 + g.across, k + g.across];
            let inside = c.map(|k| values[k].is_some());
            if inside == [false; 4] {
                continue;
            }
            // 向かい合う角だけが中なら、角ごとに
            let groups: Vec<Vec<usize>> = if inside == [true, false, true, false] { vec![vec![0], vec![2]] } else if inside == [false, true, false, true] { vec![vec![1], vec![3]] } else { vec![(0..4).filter(|s| inside[*s]).collect()] };
            for own in groups {
                let mut ring: Vec<(P2, f64, bool)> = Vec::new();
                for s in 0..4 {
                    let (a, b) = (s, (s + 1) % 4);
                    let (ina, inb) = (own.contains(&a), own.contains(&b));
                    if ina {
                        ring.push((spot(c[a]), values[c[a]].unwrap_or(0.0), false));
                    }
                    if ina != inb {
                        let (p, v) = if ina { edge(c[a], c[b]) } else { edge(c[b], c[a]) };
                        ring.push((p, v, true));
                    }
                }
                for m in 1..ring.len().saturating_sub(1) {
                    out.corners.extend([ring[0], ring[m], ring[m + 1]].map(|r| (r.0, r.1)));
                }
                let n = ring.len();
                for m in 0..n {
                    let (a, b) = (ring[m], ring[(m + 1) % n]);
                    if a.2 && b.2 {
                        out.rim.push([a.0, b.0]);
                    }
                }
            }
        }
    }
    out
}

/// 等高線 $g=0$ の線分
pub fn contour(g: &Grid, f: &dyn Fn(P2) -> f64) -> Vec<[P2; 2]> {
    let v: Vec<f64> = (0..g.up).flat_map(|j| (0..g.across).map(move |i| (i, j))).map(|(i, j)| f(g.at(i, j))).collect();
    let mut out = Vec::new();
    for j in 0..g.up - 1 {
        for i in 0..g.across - 1 {
            let k = j * g.across + i;
            let c = [(k, g.at(i, j)), (k + 1, g.at(i + 1, j)), (k + 1 + g.across, g.at(i + 1, j + 1)), (k + g.across, g.at(i, j + 1))];
            if c.iter().any(|c| !v[c.0].is_finite()) {
                continue;
            }
            let side = c.map(|c| v[c.0] >= 0.0);
            let cut = |s: usize| {
                let (a, b) = (c[s], c[(s + 1) % 4]);
                let (mut lo, mut hi) = if side[s] { (0.0, 1.0) } else { (1.0, 0.0) };
                // lo は 0 以上の側
                for _ in 0..40 {
                    let m: f64 = 0.5 * (lo + hi);
                    if f(mix(a.1, b.1, m)) >= 0.0 { lo = m } else { hi = m }
                }
                mix(a.1, b.1, 0.5 * (lo + hi))
            };
            let cuts: Vec<usize> = (0..4).filter(|s| side[*s] != side[(s + 1) % 4]).collect();
            match cuts[..] {
                [a, b] => out.push([cut(a), cut(b)]),
                [_, _, _, _] => {
                    // 真ん中の符号で、つなぎ方を決める
                    let mid = f(mix(c[0].1, c[2].1, 0.5)) >= 0.0;
                    let pairs = if mid == side[0] { [(0, 1), (2, 3)] } else { [(3, 0), (1, 2)] };
                    out.extend(pairs.map(|(a, b)| [cut(a), cut(b)]));
                }
                _ => {}
            }
        }
    }
    out
}

/// 等値面 $g=0$ の三角形（立方体を 6 つの四面体に分ける）
pub fn surface(from: P3, to: P3, n: usize, f: &dyn Fn(P3) -> f64) -> Vec<[P3; 3]> {
    let at = |k: [usize; 3]| -> P3 { std::array::from_fn(|a| from[a] + (to[a] - from[a]) * k[a] as f64 / n as f64) };
    let m = n + 1;
    let v: Vec<f64> = (0..m * m * m).map(|k| f(at([k % m, k / m % m, k / (m * m)]))).collect();
    let mut out = Vec::new();
    const PATHS: [[usize; 2]; 6] = [[1, 3], [1, 5], [2, 3], [2, 6], [4, 5], [4, 6]];
    for k in 0..n * n * n {
        let c = [k % n, k / n % n, k / (n * n)];
        let corner = |b: usize| -> (P3, f64) {
            let q = [c[0] + (b & 1), c[1] + (b >> 1 & 1), c[2] + (b >> 2 & 1)];
            (at(q), v[q[0] + m * (q[1] + m * q[2])])
        };
        for [a, b] in PATHS {
            let t = [corner(0), corner(a), corner(b), corner(7)];
            if t.iter().any(|p| !p.1.is_finite()) {
                continue;
            }
            let (up, down): (Vec<_>, Vec<_>) = t.iter().partition(|p| p.1 >= 0.0);
            let cut = |p: &(P3, f64), q: &(P3, f64)| -> P3 {
                let (mut lo, mut hi) = (0.0, 1.0);
                for _ in 0..24 {
                    let s = 0.5 * (lo + hi);
                    let x: P3 = std::array::from_fn(|a| p.0[a] + (q.0[a] - p.0[a]) * s);
                    if f(x) >= 0.0 { lo = s } else { hi = s }
                }
                std::array::from_fn(|a| p.0[a] + (q.0[a] - p.0[a]) * 0.5 * (lo + hi))
            };
            match (up.len(), down.len()) {
                (1, 3) => out.push([cut(up[0], down[0]), cut(up[0], down[1]), cut(up[0], down[2])]),
                (3, 1) => out.push([cut(up[0], down[0]), cut(up[1], down[0]), cut(up[2], down[0])]),
                (2, 2) => {
                    let q = [cut(up[0], down[0]), cut(up[0], down[1]), cut(up[1], down[1]), cut(up[1], down[0])];
                    out.extend([[q[0], q[1], q[2]], [q[0], q[2], q[3]]]);
                }
                _ => {}
            }
        }
    }
    out
}
