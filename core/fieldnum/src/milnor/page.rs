//! 球面 $\lvert z\rvert^2+\lvert w\rvert^2=r^2$ の上で偏角をそろえた面 $\arg f=\theta$。縁は、球面と曲線 $f=0$ の交わりの輪。
//!
//! 球面を、4 次元の立方体の縁（8 個の立方体）の格子で分け、どの小さな四面体でも $\operatorname{Im}(fe^{-i\theta})=0$ の切り口を
//! $\operatorname{Re}(fe^{-i\theta})>0$ の側だけ残す。頂点は隣の四面体と共有するので、頂点・辺・面の数から面の形（オイラー標数）も数えられる

use std::collections::HashMap;

use crate::links::{abs, mul, onto, polar, Point, Poly2, C};

/// 偏角のそろった面
#[derive(Debug, Clone, Default)]
pub struct Page {
    /// 球面の上の点
    pub points: Vec<Point>,
    pub triangles: Vec<[u32; 3]>,
    /// 縁の輪（点の番号の列）
    pub rims: Vec<Vec<u32>>,
    /// 頂点 − 辺 + 面
    pub euler: i64,
    /// つながりの数
    pub parts: usize,
}

/// 格子を、輪や面の対称な向きからずらす回転
fn turned(p: [f64; 4]) -> [f64; 4] {
    let mut p = p;
    for (i, j, t) in [(0, 1, 0.417_f64), (2, 3, 0.913), (0, 2, 0.271), (1, 3, 0.659), (0, 3, 0.153)] {
        let (s, c) = t.sin_cos();
        (p[i], p[j]) = (c * p[i] - s * p[j], s * p[i] + c * p[j]);
    }
    p
}

fn on_sphere(p: [f64; 4], r: f64) -> Point {
    let k = r / (p[0] * p[0] + p[1] * p[1] + p[2] * p[2] + p[3] * p[3]).sqrt();
    [[p[0] * k, p[1] * k], [p[2] * k, p[3] * k]]
}

fn between(a: Point, b: Point, t: f64, r: f64) -> Point {
    let m = |x: C, y: C| [x[0] + t * (y[0] - x[0]), x[1] + t * (y[1] - x[1])];
    let (z, w) = (m(a[0], b[0]), m(a[1], b[1]));
    on_sphere([z[0], z[1], w[0], w[1]], r)
}

/// 立方体を 6 つの四面体に分ける道（どの立方体でも同じ向きなので、隣の立方体と面の対角線が合う）
const PATHS: [[usize; 3]; 6] = [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]];

/// 面を作る。`n` は立方体の 1 辺の分け方。`stop` が真を返せばやめる
pub fn page(f: &Poly2, r: f64, theta: f64, n: usize, stop: &dyn Fn() -> bool) -> Option<Page> {
    let turn = polar(-theta);
    let at = |p: Point| mul(f.at(p).0, turn);
    // 格子の点: 4 つの座標が 0..=n で、どれかが端
    let mut index: HashMap<[u16; 4], u32> = HashMap::new();
    let mut grid: Vec<(Point, C)> = Vec::new();
    let mut vertex = |k: [u16; 4]| -> u32 {
        *index.entry(k).or_insert_with(|| {
            // 角へ寄りすぎないよう、角度で等間隔に
            let p = k.map(|v| ((2.0 * f64::from(v) / n as f64 - 1.0) * std::f64::consts::FRAC_PI_4).tan());
            let p = on_sphere(turned(p), r);
            grid.push((p, at(p)));
            (grid.len() - 1) as u32
        })
    };
    let mut tetrahedra: Vec<[u32; 4]> = Vec::with_capacity(48 * n * n * n);
    for fixed in 0..4 {
        let free: Vec<usize> = (0..4).filter(|a| *a != fixed).collect();
        for side in [0, n as u16] {
            for c in 0..n * n * n {
                let mut low = [0u16; 4];
                low[fixed] = side;
                (low[free[0]], low[free[1]], low[free[2]]) = ((c % n) as u16, (c / n % n) as u16, (c / n / n) as u16);
                for way in PATHS {
                    let mut k = low;
                    let mut t = [vertex(k); 4];
                    for (s, a) in way.iter().enumerate() {
                        k[free[*a]] += 1;
                        t[s + 1] = vertex(k);
                    }
                    tetrahedra.push(t);
                }
            }
        }
        if stop() {
            return None;
        }
    }
    let up = |v: u32| grid[v as usize].1[1] >= 0.0;
    // 切り口の頂点（四面体の辺の上）と、縁の頂点（切り口の辺の上）
    let mut cut: HashMap<(u32, u32), u32> = HashMap::new();
    let mut points: Vec<(Point, f64)> = Vec::new();
    let mut rim: HashMap<(u32, u32), u32> = HashMap::new();
    let mut out: Vec<[u32; 3]> = Vec::new();
    let mut edge_of = |a: u32, b: u32, points: &mut Vec<(Point, f64)>| -> u32 {
        let key = (a.min(b), a.max(b));
        *cut.entry(key).or_insert_with(|| {
            let ((p, u), (q, v)) = (grid[key.0 as usize], grid[key.1 as usize]);
            // 虚部が 0 になる所（はさみうち）
            let (mut lo, mut hi, mut fl, mut fh) = (0.0, 1.0, u[1], v[1]);
            let mut best = (p, u);
            let mut before = 0i8;
            for _ in 0..60 {
                let t = if fl == fh { 0.5 * (lo + hi) } else { lo - fl * (hi - lo) / (fh - fl) };
                let m = between(p, q, t, r);
                let v = at(m);
                best = (m, v);
                if v[1].abs() <= 1e-13 * (abs(u) + abs(v)) || hi - lo < 1e-15 {
                    break;
                }
                // 同じ側が続いたら、動かない端の値を半分に
                if (v[1] >= 0.0) == (fl >= 0.0) {
                    (lo, fl) = (t, v[1]);
                    if before == 1 { fh *= 0.5; }
                    before = 1;
                } else {
                    (hi, fh) = (t, v[1]);
                    if before == -1 { fl *= 0.5; }
                    before = -1;
                }
            }
            points.push((best.0, best.1[0]));
            (points.len() - 1) as u32
        })
    };
    for (k, t) in tetrahedra.iter().enumerate() {
        if k % 65536 == 0 && stop() {
            return None;
        }
        let (a, b): (Vec<u32>, Vec<u32>) = t.iter().partition(|v| up(**v));
        let poly: Vec<u32> = match (a.len(), b.len()) {
            (1, 3) => b.iter().map(|v| edge_of(a[0], *v, &mut points)).collect(),
            (3, 1) => a.iter().map(|v| edge_of(*v, b[0], &mut points)).collect(),
            (2, 2) => [(0, 0), (0, 1), (1, 1), (1, 0)].iter().map(|(i, j)| edge_of(a[*i], b[*j], &mut points)).collect(),
            _ => continue,
        };
        // 実部が正の側だけ
        let mut kept: Vec<u32> = Vec::new();
        for i in 0..poly.len() {
            let (p, q) = (poly[i], poly[(i + 1) % poly.len()]);
            let (u, v) = (points[p as usize].1, points[q as usize].1);
            if u > 0.0 {
                kept.push(p);
            }
            if (u > 0.0) != (v > 0.0) {
                let key = (p.min(q), p.max(q));
                kept.push(*rim.entry(key).or_insert_with(|| {
                    let ((p, u), (q, v)) = (points[key.0 as usize], points[key.1 as usize]);
                    let m = between(p, q, u / (u - v), r);
                    // 曲線の上へ。遠くへ飛ぶなら、そのまま
                    let size = apart(p, q);
                    let m = onto(f, r, m).filter(|x| apart(*x, m) < size).unwrap_or(m);
                    points.push((m, 0.0));
                    (points.len() - 1) as u32
                }));
            }
        }
        if kept.len() < 3 {
            continue;
        }
        // 向きをそろえる: 虚部の増える側を表に（裏表で光の当たり方が変わるので）
        if facing(f, turn, kept.iter().map(|v| points[*v as usize].0)) < 0.0 {
            kept.reverse();
        }
        out.extend((2..kept.len()).map(|i| [kept[0], kept[i - 1], kept[i]]));
    }
    Some(counted(points, out))
}

/// 多角形の表の向きと、$\operatorname{Im}(fe^{-i\theta})$ の増える向きの、球面の上での符号
fn facing(f: &Poly2, turn: C, poly: impl Iterator<Item = Point>) -> f64 {
    let p: Vec<[f64; 4]> = poly.map(|q| [q[0][0], q[0][1], q[1][0], q[1][1]]).collect();
    let n = p.len() as f64;
    let mean: [f64; 4] = std::array::from_fn(|k| p.iter().map(|q| q[k]).sum::<f64>() / n);
    let g = f.at([[mean[0], mean[1]], [mean[2], mean[3]]]).1.map(|v| mul(v, turn));
    // Im(a v) = a_i v_r + a_r v_i
    let up = [g[0][1], g[0][0], g[1][1], g[1][0]];
    let minor = |a: &[f64; 4], b: &[f64; 4], c: &[f64; 4], skip: usize| {
        let k: Vec<usize> = (0..4).filter(|j| *j != skip).collect();
        a[k[0]] * (b[k[1]] * c[k[2]] - b[k[2]] * c[k[1]]) - a[k[1]] * (b[k[0]] * c[k[2]] - b[k[2]] * c[k[0]]) + a[k[2]] * (b[k[0]] * c[k[1]] - b[k[1]] * c[k[0]])
    };
    let less = |a: &[f64; 4], b: &[f64; 4]| -> [f64; 4] { std::array::from_fn(|k| a[k] - b[k]) };
    (2..p.len())
        .map(|i| {
            let (u, v) = (less(&p[i - 1], &p[0]), less(&p[i], &p[0]));
            (0..4).map(|k| if k % 2 == 0 { mean[k] } else { -mean[k] } * minor(&u, &v, &up, k)).sum::<f64>()
        })
        .sum()
}

fn apart(a: Point, b: Point) -> f64 {
    (0..2).map(|k| (a[k][0] - b[k][0]).powi(2) + (a[k][1] - b[k][1]).powi(2)).sum::<f64>().sqrt()
}

/// 使った頂点だけに詰めて、辺・縁・つながりを数える
fn counted(points: Vec<(Point, f64)>, triangles: Vec<[u32; 3]>) -> Page {
    let mut to = vec![u32::MAX; points.len()];
    let mut own = Vec::new();
    let triangles: Vec<[u32; 3]> = triangles
        .iter()
        .map(|t| {
            t.map(|v| {
                if to[v as usize] == u32::MAX {
                    to[v as usize] = own.len() as u32;
                    own.push(points[v as usize].0);
                }
                to[v as usize]
            })
        })
        .collect();
    let mut edges: HashMap<(u32, u32), u32> = HashMap::new();
    let mut root: Vec<u32> = (0..own.len() as u32).collect();
    fn find(root: &mut [u32], mut v: u32) -> u32 {
        while root[v as usize] != v {
            root[v as usize] = root[root[v as usize] as usize];
            v = root[v as usize];
        }
        v
    }
    for t in &triangles {
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            *edges.entry((a.min(b), a.max(b))).or_default() += 1;
            let (x, y) = (find(&mut root, a), find(&mut root, b));
            root[x as usize] = y;
        }
    }
    let parts = (0..own.len() as u32).filter(|v| find(&mut root, *v) == *v).count();
    let euler = own.len() as i64 - edges.len() as i64 + triangles.len() as i64;
    let mut next: HashMap<u32, Vec<u32>> = HashMap::new();
    let mut border: Vec<(u32, u32)> = edges.into_iter().filter(|(_, n)| *n == 1).map(|(e, _)| e).collect();
    border.sort_unstable();
    for (a, b) in &border {
        next.entry(*a).or_default().push(*b);
        next.entry(*b).or_default().push(*a);
    }
    let mut rims = Vec::new();
    let mut seen = vec![false; own.len()];
    for (start, _) in &border {
        if seen[*start as usize] {
            continue;
        }
        let (mut ring, mut at) = (vec![*start], *start);
        seen[*start as usize] = true;
        while let Some(v) = next[&at].iter().find(|v| !seen[**v as usize]) {
            at = *v;
            seen[at as usize] = true;
            ring.push(at);
        }
        rims.push(ring);
    }
    Page { points: own, triangles, rims, euler, parts }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn real(t: &[(usize, usize, f64)]) -> Poly2 {
        Poly2::new(&t.iter().map(|(i, j, c)| (*i, *j, [*c, 0.0])).collect::<Vec<_>>())
    }

    /// 面のオイラー標数は 1 − μ、縁は輪の本数。どの θ でも同じ
    #[test]
    fn shape_of_the_pages() {
        for (f, mu, rims, n) in [
            (real(&[(1, 1, 1.0)]), 1, 2, 12),
            (real(&[(2, 0, 1.0), (0, 2, 1.0)]), 1, 2, 12),
            (real(&[(2, 0, 1.0), (0, 3, 1.0)]), 2, 1, 16),
            (real(&[(2, 0, 1.0), (0, 4, -1.0)]), 3, 2, 20),
            (real(&[(3, 0, 1.0), (0, 3, 1.0)]), 4, 3, 20),
            (real(&[(1, 0, 1.0), (0, 2, 1.0)]), 0, 1, 12),
        ] {
            for theta in [0.0, 0.9, 2.5, -1.3] {
                let p = page(&f, 0.7, theta, n, &|| false).unwrap();
                assert_eq!((p.euler, p.rims.len(), p.parts), (1 - mu, rims, 1), "{f:?} θ={theta}");
                for q in p.rims.iter().flatten() {
                    assert!(abs(f.at(p.points[*q as usize]).0) < 1e-6, "縁が曲線の上に無い");
                }
                // となり合う三角形の向きがそろっている（共有する辺を、逆向きに通る）
                let mut ways = std::collections::HashSet::new();
                for t in &p.triangles {
                    assert!((0..3).all(|k| ways.insert((t[k], t[(k + 1) % 3]))), "{f:?} θ={theta}: 向きがそろわない");
                }
                // 面の上では偏角が θ
                let rim: std::collections::HashSet<u32> = p.rims.iter().flatten().copied().collect();
                for (k, q) in p.points.iter().enumerate().filter(|(k, _)| !rim.contains(&(*k as u32))) {
                    let v = mul(f.at(*q).0, polar(-theta));
                    assert!(v[0] > 0.0 && v[1].abs() < 1e-6 && (apart(*q, [[0.0; 2]; 2]) - 0.7).abs() < 1e-12, "{f:?} θ={theta} {k}: {v:?}");
                }
            }
        }
    }
}
