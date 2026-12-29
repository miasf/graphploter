//! 複素数の曲線 $f(z,w)=c$ を、4 次元の中の面のまま、半径 $R$ の球の中だけ三角形に張る。
//!
//! 一般の向きの座標 $(z',w')$ に回すと、どの $z'$ の上にも $w'$ が次数の数だけある。$z'$ の平面をマス目に分け、マスの角で根を求めて、
//! 近い根どうしをつなぐ。マスのまわりを 1 周して別の根に移る（中に分かれ目のある）マスは細かく分け、最後は、1 周の輪を 1 点から張ってふさぐ。
//! 分け方を先に決め、細かいマスととなり合う辺には細かい側の角も入れるので、境目にすき間ができない

use std::collections::{HashMap, HashSet};

use super::roots;
use crate::links::{abs2, add, conj, mul, polar, scale, sub, Point, Poly2, C};

/// 平面のマス目の数
const GRID: u32 = 36;
/// マスを分ける深さ
const DEEP: u32 = 5;

fn size2(p: Point) -> f64 {
    abs2(p[0]) + abs2(p[1])
}

struct Sheets<'a> {
    g: Poly2,
    c: C,
    d: usize,
    m: [[C; 2]; 2],
    reach: f64,
    /// 細かい格子の点の番号 → 根
    known: HashMap<(u32, u32), Vec<C>>,
    /// 分け終わったマス（左下の番号, 1 辺）と、その角の全部
    leaves: Vec<(u32, u32, u32)>,
    corners: HashSet<(u32, u32)>,
    out: Vec<[Point; 3]>,
    stop: &'a dyn Fn() -> bool,
}

/// 面の三角形の全部。`f` が定数なら空。時間切れなら None
pub fn surface(f: &Poly2, c: C, reach: f64, stop: &dyn Fn() -> bool) -> Option<Vec<[Point; 3]>> {
    let d = f.degree();
    if d == 0 || !(reach > 0.0) {
        return Some(Vec::new());
    }
    // w′^d の係数がいちばん大きい向き
    let ways = [(0.61, 0.9), (0.37, 2.3), (1.13, 4.1), (0.83, 5.3)].map(|(a, b): (f64, f64)| {
        let (co, si) = ([a.cos(), 0.0], scale(polar(b), a.sin()));
        [[co, scale(conj(si), -1.0)], [si, co]]
    });
    let (m, g) = ways.map(|m| (m, f.turned(m))).into_iter().max_by(|a, b| abs2(a.1.c[0][d]).total_cmp(&abs2(b.1.c[0][d])))?;
    let mut s = Sheets { g, c, d, m, reach, known: HashMap::new(), leaves: Vec::new(), corners: HashSet::new(), out: Vec::new(), stop };
    let side = 1 << DEEP;
    for i in 0..GRID {
        for j in 0..GRID {
            s.cell(i * side, j * side, side)?;
        }
        if stop() {
            return None;
        }
    }
    for k in 0..s.leaves.len() {
        if k % 1024 == 0 && stop() {
            return None;
        }
        s.fill(s.leaves[k]);
    }
    Some(s.out)
}

/// `a` の並びに合わせた `b` と、組が紛れないか。`same` より近い根（重なった成分の根）は、どちらと組んでも同じ
fn matched(a: &[C], b: &[C], same: f64) -> (Vec<C>, bool) {
    let n = a.len();
    // 近い組から順に
    let mut pairs: Vec<(f64, usize, usize)> = (0..n).flat_map(|i| (0..n).map(move |j| (i, j))).map(|(i, j)| (abs2(sub(a[i], b[j])), i, j)).collect();
    pairs.sort_by(|x, y| x.0.total_cmp(&y.0));
    let mut to = vec![usize::MAX; n];
    let mut used = vec![false; n];
    for (_, i, j) in &pairs {
        if to[*i] == usize::MAX && !used[*j] {
            to[*i] = *j;
            used[*j] = true;
        }
    }
    let clear = (0..n).all(|i| {
        let own = abs2(sub(a[i], b[to[i]]));
        (0..n).all(|j| j == to[i] || abs2(sub(a[i], b[j])) > 4.0 * own || abs2(sub(b[j], b[to[i]])) < same * same)
    });
    (to.into_iter().map(|j| b[j]).collect(), clear)
}

impl Sheets<'_> {
    fn place(&self, i: u32, j: u32) -> C {
        let n = f64::from(GRID << DEEP);
        [2.0 * f64::from(i) / n - 1.0, 2.0 * f64::from(j) / n - 1.0].map(|v| 1.001 * v * self.reach)
    }

    fn roots(&mut self, i: u32, j: u32) -> Vec<C> {
        if let Some(v) = self.known.get(&(i, j)) {
            return v.clone();
        }
        let z = self.place(i, j);
        let mut col: Vec<C> = (0..=self.d).map(|b| (0..=self.d - b).rev().fold([0.0; 2], |s, a| add(mul(s, z), self.g.c[a][b]))).collect();
        col[0] = sub(col[0], self.c);
        let v = roots(&col, None);
        self.known.insert((i, j), v.clone());
        v
    }

    fn cell(&mut self, i: u32, j: u32, side: u32) -> Option<()> {
        let corners = [(i, j), (i + side, j), (i + side, j + side), (i, j + side)];
        let at = corners.map(|(a, b)| self.place(a, b));
        // 球の外のマス（z′ だけで外と分かる）
        let half = 1.001 * self.reach * f64::from(side) / f64::from(GRID << DEEP);
        let middle = scale(add(at[0], at[2]), 0.5);
        if abs2(middle).sqrt() - 1.5 * half > self.reach {
            return Some(());
        }
        let found = corners.map(|(a, b)| self.roots(a, b));
        if found.iter().any(|v| v.len() != self.d) {
            return if side > 1 { self.split(i, j, side) } else { Some(()) };
        }
        let (_, turned, clear) = self.around(&found);
        if (turned || !clear) && side > 1 {
            return self.split(i, j, side);
        }
        self.leaves.push((i, j, side));
        self.corners.extend(corners);
        Some(())
    }

    /// 点を順に回って根をつなぐ: 点ごとの根の並び・1 周して別の根に移るか・組が紛れなかったか
    fn around(&self, found: &[Vec<C>]) -> ((Vec<Vec<C>>, Vec<usize>), bool, bool) {
        let same = 1e-5 * self.reach;
        let mut around = vec![found[0].clone()];
        let mut clear = true;
        for k in 1..found.len() {
            let (next, sure) = matched(&around[k - 1], &found[k], same);
            clear &= sure;
            around.push(next);
        }
        let (home, sure) = matched(&around[found.len() - 1], &found[0], same);
        clear &= sure;
        let to: Vec<usize> = home.iter().enumerate().map(|(k, v)| if abs2(sub(*v, found[0][k])) < same * same { k } else { found[0].iter().position(|w| w == v).unwrap_or(k) }).collect();
        let turned = to.iter().enumerate().any(|(k, t)| k != *t);
        ((around, to), turned, clear)
    }

    /// 分け終わったマスを張る
    fn fill(&mut self, (i, j, side): (u32, u32, u32)) {
        // となりの細かいマスの角も入れた、まわりの点
        let edge = (0..side).map(|k| (i + k, j)).chain((0..side).map(|k| (i + side, j + k))).chain((0..side).map(|k| (i + side - k, j + side))).chain((0..side).map(|k| (i, j + side - k)));
        let border: Vec<(u32, u32)> = edge.filter(|p| self.corners.contains(p)).collect();
        let at: Vec<C> = border.iter().map(|(a, b)| self.place(*a, *b)).collect();
        let found: Vec<Vec<C>> = border.iter().map(|(a, b)| self.roots(*a, *b)).collect();
        if found.iter().any(|v| v.len() != self.d) {
            return;
        }
        let ((around, to), ..) = self.around(&found);
        let mut seen = vec![false; self.d];
        for first in 0..self.d {
            // 1 周して移る葉を、元に戻るまでつなげた多角形
            let mut ring: Vec<Point> = Vec::new();
            let mut k = first;
            while !seen[k] {
                seen[k] = true;
                ring.extend((0..at.len()).map(|q| [at[q], around[q][k]]));
                k = to[k];
            }
            match ring.len() {
                0 => {}
                4 => {
                    self.push([ring[0], ring[1], ring[2]]);
                    self.push([ring[0], ring[2], ring[3]]);
                }
                n => {
                    let sum = ring.iter().fold([[0.0; 2]; 2], |s, p| [add(s[0], p[0]), add(s[1], p[1])]);
                    let middle = [scale(sum[0], 1.0 / n as f64), scale(sum[1], 1.0 / n as f64)];
                    for q in 0..n {
                        self.push([middle, ring[q], ring[(q + 1) % n]]);
                    }
                }
            }
        }
    }

    fn split(&mut self, i: u32, j: u32, side: u32) -> Option<()> {
        if (self.stop)() {
            return None;
        }
        let h = side / 2;
        for (a, b) in [(0, 0), (h, 0), (0, h), (h, h)] {
            self.cell(i + a, j + b, h)?;
        }
        Some(())
    }

    /// 三角形を、球の中だけにして、元の座標で足す
    fn push(&mut self, t: [Point; 3]) {
        let r2 = self.reach * self.reach;
        let gap = t.map(|p| r2 - size2(p));
        let mut kept: Vec<Point> = Vec::with_capacity(4);
        for k in 0..3 {
            let (p, q, u, v) = (t[k], t[(k + 1) % 3], gap[k], gap[(k + 1) % 3]);
            if u >= 0.0 {
                kept.push(p);
            }
            if (u >= 0.0) != (v >= 0.0) {
                let s = u / (u - v);
                kept.push([add(p[0], scale(sub(q[0], p[0]), s)), add(p[1], scale(sub(q[1], p[1]), s))]);
            }
        }
        let m = self.m;
        let back = |q: Point| -> Point { [add(mul(m[0][0], q[0]), mul(m[0][1], q[1])), add(mul(m[1][0], q[0]), mul(m[1][1], q[1]))] };
        for k in 2..kept.len() {
            self.out.push([back(kept[0]), back(kept[k - 1]), back(kept[k])]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::links::abs;

    fn area(t: &[[Point; 3]]) -> f64 {
        t.iter()
            .map(|[a, b, c]| {
                let v = |p: &Point, q: &Point| [q[0][0] - p[0][0], q[0][1] - p[0][1], q[1][0] - p[1][0], q[1][1] - p[1][1]];
                let (u, w) = (v(a, b), v(a, c));
                let dot = |x: [f64; 4], y: [f64; 4]| (0..4).map(|k| x[k] * y[k]).sum::<f64>();
                0.5 * (dot(u, u) * dot(w, w) - dot(u, w).powi(2)).max(0.0).sqrt()
            })
            .sum()
    }

    fn real(t: &[(usize, usize, f64)]) -> Poly2 {
        Poly2::new(&t.iter().map(|(i, j, c)| (*i, *j, [*c, 0.0])).collect::<Vec<_>>())
    }

    #[test]
    fn areas_and_points() {
        let pi = std::f64::consts::PI;
        // 複素直線は円板。zw = 0 は 2 枚、z² = w² も 2 枚。原点で k 重の錐は k π R²
        for (f, expected) in [(real(&[(1, 0, 1.0)]), pi), (real(&[(1, 0, 1.0), (0, 1, 2.0)]), pi), (real(&[(1, 1, 1.0)]), 2.0 * pi), (real(&[(3, 0, 1.0), (0, 3, -1.0)]), 3.0 * pi)] {
            let s = surface(&f, [0.0; 2], 1.0, &|| false).unwrap();
            assert!((area(&s) - expected).abs() < 0.01 * expected, "{f:?}: {}", area(&s));
        }
        // w = z²: ∫(1 + 4ρ²)2πρ dρ、ρ² + ρ⁴ = 1 まで
        let s = surface(&real(&[(0, 1, 1.0), (2, 0, -1.0)]), [0.0; 2], 1.0, &|| false).unwrap();
        let t = (5f64.sqrt() - 1.0) / 2.0;
        let exact = pi * (t + 2.0 * t * t);
        assert!((area(&s) - exact).abs() < 0.01 * exact, "{} {exact}", area(&s));
        // z² − w³ = c の点は曲線の上
        let f = real(&[(2, 0, 1.0), (0, 3, -1.0)]);
        let s = surface(&f, [0.25, 0.0], 1.5, &|| false).unwrap();
        assert!(s.len() > 1000);
        // すき間が無い: 球の中の辺は、どれも 2 枚の三角形が共有する
        let key = |p: &Point| [p[0][0], p[0][1], p[1][0], p[1][1]].map(|v| (v * 1e7).round() as i64);
        let mut edges: HashMap<[[i64; 4]; 2], u32> = HashMap::new();
        for t in &s {
            for k in 0..3 {
                let (a, b) = (t[k], t[(k + 1) % 3]);
                if size2(a).max(size2(b)) < 1.45 * 1.45 && key(&a) != key(&b) {
                    let mut e = [key(&a), key(&b)];
                    e.sort_unstable();
                    *edges.entry(e).or_default() += 1;
                }
            }
        }
        let open = edges.values().filter(|n| **n != 2).count();
        assert!(open == 0, "{open} / {}", edges.len());
        let off = s.iter().flatten().map(|p| abs(sub(f.at(*p).0, [0.25, 0.0]))).fold(0.0, f64::max);
        assert!(off < 0.03, "{off}");
        // 重なった成分 (z − 1)²(z − w) でも、細かく分け続けない
        let s = surface(&real(&[(3, 0, 1.0), (2, 1, -1.0), (2, 0, -2.0), (1, 1, 2.0), (1, 0, 1.0), (0, 1, -1.0)]), [0.0; 2], 2.0, &|| false).unwrap();
        assert!((3000..30000).contains(&s.len()), "{}", s.len());
        assert!(surface(&real(&[(0, 0, 1.0)]), [0.0; 2], 1.0, &|| false).unwrap().is_empty());
    }
}
