//! 中の詰まった立体を、表示範囲の形・箱・切り口の平面で切ったときの、切り口のふた。
//!
//! ふたは「残す所の境目の面」の上で、立体の条件（$G\le0$）が成り立つ所。残す所は、範囲（[`Region`]。「または」の中の「かつ」）と、
//! 箱の 6 つの面・切り口の平面の内側なので、境目の面は 1 本の不等式の $l=r$ か、平面のどれか:
//! - 面ごとに、その面の三角形（平面はちょうど。曲面は格子で見つけて $l=r$ へ寄せ、弦のずれが大きさの $2\times10^{-4}$ を超える所だけ細かくする）を作り、
//!   ほかの条件と立体の条件で切る。条件は、いつも面の上へ寄せた点で調べるので、縁の点は両方の条件を（丸めの範囲で）満たす
//! - 「または」のほかのかたまりの内側に入った所は、範囲の境目ではないので除く。同じ式の面が 2 つのかたまりにあれば、片方だけに描く
//! - 立体の境目の面が切る面とちょうど重なる所には、ふたを作らない（立体の面がもうある。2 枚重ねるとちらつく）

use crate::adaptive::HashMap;
use crate::clip_region::{cut_triangles, level_surface, split_marked, Atom, Cols, Inside, Region};
use crate::interval::Interval;
use crate::mesh::{Domain, Field, NdShape, View, ViewRow};
use std::cell::RefCell;
use wasm_bindgen::prelude::*;

/// 曲がった面の細かさ
#[derive(Debug, Clone, Copy)]
pub struct Quality {
    /// 面を見つける格子の、1 辺のマスの数
    cells: usize,
    /// 弦のずれの許し（範囲の大きさに対する割合）
    flat: f64,
}

/// 止まったとき
pub const FINE: Quality = Quality { cells: 40, flat: 3e-4 };
/// スライダー・切り口を動かしている間と、透けた入れ物の面
pub const QUICK: Quality = Quality { cells: 18, flat: 2e-3 };

/// 同じ面の 2 枚目を除く幅（両辺の大きさに対する割合）
const SAME: f64 = 1e-8;

/// 画面の 3 座標と、範囲の式の座標の対応: 画面の座標の番号と、画面に無い座標の値
#[derive(Debug, Clone)]
pub struct Place {
    pub axes: [usize; 3],
    pub slice: Vec<f64>,
}

impl Place {
    pub(crate) fn cols(&self, q: &[Vec<f64>], coords: usize) -> Cols {
        (0..coords)
            .map(|k| match self.axes.iter().position(|&a| a == k) {
                Some(a) => q[a].clone(),
                None => vec![self.slice.get(k).copied().unwrap_or(0.0); q[0].len()],
            })
            .collect()
    }
    fn boxes(&self, b: &[Interval], coords: usize) -> Vec<Interval> {
        (0..coords).map(|k| self.axes.iter().position(|&a| a == k).map_or(Interval::point(self.slice.get(k).copied().unwrap_or(0.0)), |a| b[a])).collect()
    }
}

/// 中の詰まった立体（変数は画面の 3 座標）
pub(crate) trait Solid {
    /// 切る面の上の点（外向きの単位の法線 `n`）が中身か（0 以下）。立体の境目がその面と重なる所は中身にしない
    fn on_face(&self, q: &[Vec<f64>], n: &[Vec<f64>]) -> Vec<f64>;
    fn range(&self, b: &[Interval]) -> (f64, f64);
}

/// 不等式の領域・範囲で重ねた立体
pub(crate) struct FieldSolid<'a> {
    field: &'a Field,
    /// 値の大きさ（箱の中の標本の最大）の 10⁻⁷ 倍
    margin: Vec<f64>,
}

impl<'a> FieldSolid<'a> {
    pub fn new(field: &'a Field, lo: [f64; 3], hi: [f64; 3]) -> FieldSolid<'a> {
        const N: usize = 9;
        let mut q: Cols = vec![Vec::with_capacity(N * N * N); 3];
        for k in 0..N * N * N {
            for (a, i) in [k % N, k / N % N, k / N / N].into_iter().enumerate() {
                q[a].push(lo[a] + (hi[a] - lo[a]) * (i as f64 + 0.5) / N as f64);
            }
        }
        let margin = field.inside_values(&q).iter().map(|v| 1e-7 * v.iter().filter(|x| x.is_finite()).fold(0.0f64, |m, x| m.max(x.abs()))).collect();
        FieldSolid { field, margin }
    }
}

impl Solid for FieldSolid<'_> {
    fn on_face(&self, q: &[Vec<f64>], _: &[Vec<f64>]) -> Vec<f64> {
        let mut out = vec![f64::NEG_INFINITY; q[0].len()];
        for (v, m) in self.field.inside_values(q).iter().zip(&self.margin) {
            out.iter_mut().zip(v).for_each(|(o, v)| *o = if v.is_nan() { f64::INFINITY } else { o.max(v + m) });
        }
        out
    }
    fn range(&self, b: &[Interval]) -> (f64, f64) {
        let r = self.field.inside_ranges(&[b[0], b[1], b[2]]);
        r.iter().zip(&self.margin).fold((f64::NEG_INFINITY, f64::NEG_INFINITY), |o, (r, m)| (o.0.max(r.0 + m), o.1.max(r.1 + m)))
    }
}

/// 閉じた面で囲まれた立体（媒介変数の立体）。点が中か外かは、縦の半直線が面と交わる回数の偶奇で決める
#[derive(Debug)]
pub(crate) struct MeshSolid {
    tris: Vec<[[f64; 3]; 3]>,
    lo: [f64; 3],
    cell: [f64; 3],
    /// 横・奥のマスごとの三角形
    columns: Vec<Vec<u32>>,
    /// 立方体のマスごとの、三角形があるか（z の番号のビット）
    filled: Vec<u64>,
    /// 立方体のマスごとの、三角形の弦のずれの見積もり（平らな面では 0。曲がった面と切る面がちょうど重なる所を見分ける幅）
    bulge: Vec<f32>,
    /// 丸めより大きい、わずかな幅
    step: f64,
}

/// [`MeshSolid`] の 1 辺のマスの数（`filled` のビットの数）
const BINS: usize = 64;

impl MeshSolid {
    /// 頂点 `at` と三角形。閉じた面でなければ None
    pub fn new(points: &[[f64; 3]], tris: &[u32], size: f64) -> Option<MeshSolid> {
        let bulges = closed(points, tris, size)?;
        let tris: Vec<[[f64; 3]; 3]> = tris.chunks_exact(3).map(|t| [0, 1, 2].map(|k| points[t[k] as usize])).collect();
        let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for p in tris.iter().flatten() {
            for a in 0..3 {
                (lo[a], hi[a]) = (lo[a].min(p[a]), hi[a].max(p[a]));
            }
        }
        let cell: [f64; 3] = std::array::from_fn(|a| ((hi[a] - lo[a]) / BINS as f64).max(1e-12 * size));
        let mut s = MeshSolid { tris: Vec::new(), lo, cell, columns: vec![Vec::new(); BINS * BINS], filled: vec![0; BINS * BINS], bulge: vec![0.0; BINS * BINS * BINS], step: 1e-6 * size };
        for (k, t) in tris.iter().enumerate() {
            let b: [[usize; 2]; 3] = std::array::from_fn(|a| {
                let (p, q) = (t.iter().fold(f64::INFINITY, |m, p| m.min(p[a])), t.iter().fold(f64::NEG_INFINITY, |m, p| m.max(p[a])));
                [s.bin(p - 1e-9 * size, a), s.bin(q + 1e-9 * size, a)]
            });
            let bits = (u64::MAX >> (63 - b[2][1])) & (u64::MAX << b[2][0]);
            for j in b[1][0]..=b[1][1] {
                for i in b[0][0]..=b[0][1] {
                    s.columns[j * BINS + i].push(k as u32);
                    s.filled[j * BINS + i] |= bits;
                    if bulges[k] > 0.0 {
                        for z in b[2][0]..=b[2][1] {
                            let m = &mut s.bulge[(z * BINS + j) * BINS + i];
                            *m = m.max(bulges[k] as f32);
                        }
                    }
                }
            }
        }
        s.tris = tris;
        Some(s)
    }

    fn bin(&self, v: f64, a: usize) -> usize {
        ((v - self.lo[a]) / self.cell[a]).floor().clamp(0.0, (BINS - 1) as f64) as usize
    }

    fn contains(&self, p: [f64; 3]) -> bool {
        // 頂点・辺のちょうど上を通らないように、半端にずらす
        let (x, y) = (p[0] + 1.37e-7 * self.cell[0] * BINS as f64, p[1] + 2.11e-7 * self.cell[1] * BINS as f64);
        let end = |a: usize| self.lo[a] + self.cell[a] * BINS as f64;
        if !(x >= self.lo[0] && x <= end(0) && y >= self.lo[1] && y <= end(1) && p[2] >= self.lo[2] && p[2] <= end(2)) {
            return false;
        }
        let mut inside = false;
        for &k in &self.columns[self.bin(y, 1) * BINS + self.bin(x, 0)] {
            let [a, b, c] = self.tris[k as usize];
            let w = |p: [f64; 3], q: [f64; 3]| (q[0] - p[0]) * (y - p[1]) - (q[1] - p[1]) * (x - p[0]);
            let (u, v, t) = (w(b, c), w(c, a), w(a, b));
            if (u > 0.0) == (v > 0.0) && (v > 0.0) == (t > 0.0) {
                let s = u + v + t;
                if s != 0.0 && (u * a[2] + v * b[2] + t * c[2]) / s > p[2] {
                    inside = !inside;
                }
            }
        }
        inside
    }
}

impl Solid for MeshSolid {
    fn on_face(&self, q: &[Vec<f64>], n: &[Vec<f64>]) -> Vec<f64> {
        (0..q[0].len())
            .map(|k| {
                let [x, y, z] = [0, 1, 2].map(|a| self.bin(q[a][k], a));
                let step = self.step + f64::from(self.bulge[(z * BINS + y) * BINS + x]);
                let at = |s: f64| [0, 1, 2].map(|a| q[a][k] + s * step * n[a][k]);
                if self.contains(at(-1.0)) && self.contains(at(1.0)) { -1.0 } else { 1.0 }
            })
            .collect()
    }
    fn range(&self, b: &[Interval]) -> (f64, f64) {
        let ends: [[usize; 2]; 3] = std::array::from_fn(|a| [self.bin(b[a].lo - 2.0 * self.step, a).saturating_sub(1), (self.bin(b[a].hi + 2.0 * self.step, a) + 1).min(BINS - 1)]);
        let bits = (u64::MAX >> (63 - ends[2][1])) & (u64::MAX << ends[2][0]);
        if (ends[1][0]..=ends[1][1]).any(|j| (ends[0][0]..=ends[0][1]).any(|i| self.filled[j * BINS + i] & bits != 0)) {
            return (f64::NEG_INFINITY, f64::INFINITY);
        }
        let v = if self.contains([0, 1, 2].map(|a| 0.5 * (b[a].lo + b[a].hi))) { -1.0 } else { 1.0 };
        (v, v)
    }
}

/// 三角形の集まりが閉じている（同じ場所の頂点をまとめて、どの辺も偶数枚の三角形が分け合う）なら、三角形ごとの弦のずれの見積もり:
/// なめらかにつながる隣（向きの差が 40 度より小さい）との角の差 × 辺の長さ ÷ 4
fn closed(points: &[[f64; 3]], tris: &[u32], size: f64) -> Option<Vec<f64>> {
    if tris.is_empty() {
        return None;
    }
    let grid = 1e-6 * size;
    let mut seen: HashMap<[i64; 3], u32> = HashMap::with_capacity_and_hasher(points.len(), Default::default());
    let ids: Vec<u32> = points
        .iter()
        .map(|p| {
            let key = p.map(|v| (v / grid).round() as i64);
            // 丸めの境目で別れた点も、隣のマスを見て同じにする
            for d in 0..27 {
                let near = [key[0] + d % 3 - 1, key[1] + d / 3 % 3 - 1, key[2] + d / 9 - 1];
                if let Some(&id) = seen.get(&near) {
                    return id;
                }
            }
            let id = seen.len() as u32;
            seen.insert(key, id);
            id
        })
        .collect();
    let mut edges: HashMap<(u32, u32), (u32, u32)> = HashMap::with_capacity_and_hasher(tris.len(), Default::default());
    let mut out = vec![0.0f64; tris.len() / 3];
    let mut normals = vec![[0.0f64; 3]; tris.len() / 3];
    let at = |v: u32| points[v as usize];
    let mut longest = vec![0.0f64; tris.len() / 3];
    for (k, t) in tris.chunks_exact(3).enumerate() {
        let (a, b, c) = (at(t[0]), at(t[1]), at(t[2]));
        let (u, v) = ([0, 1, 2].map(|k| b[k] - a[k]), [0, 1, 2].map(|k| c[k] - a[k]));
        let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
        let len = |v: [f64; 3]| v.iter().map(|x| x * x).sum::<f64>().sqrt();
        normals[k] = n.map(|x| x / len(n).max(1e-300));
        longest[k] = len(u).max(len(v)).max(len([0, 1, 2].map(|k| c[k] - b[k])));
        let t = [t[0], t[1], t[2]].map(|v| ids[v as usize]);
        if t[0] == t[1] || t[1] == t[2] || t[2] == t[0] {
            continue;
        }
        for e in 0..3 {
            let (a, b) = (t[e], t[(e + 1) % 3]);
            let slot = edges.entry((a.min(b), a.max(b))).or_default();
            slot.0 += 1;
            if slot.0 % 2 == 1 {
                slot.1 = k as u32;
                continue;
            }
            let j = slot.1 as usize;
            let angle = (0..3).map(|c| normals[k][c] * normals[j][c]).sum::<f64>().abs().min(1.0).acos();
            if angle > 1e-6 && angle < 0.7 {
                let e = 0.25 * angle * longest[k].max(longest[j]);
                (out[k], out[j]) = (out[k].max(e), out[j].max(e));
            }
        }
    }
    edges.values().all(|n| n.0 % 2 == 0).then_some(out)
}

/// 切る平面: 画面の軸の番号・位置・位置以下を残すか
pub type Plane = (usize, f64, bool);

/// 残す所の境目の面
#[derive(Debug, Clone, Copy)]
enum What {
    /// 平面（番号）
    Plane(usize),
    /// 範囲の、かたまり i の j 本目の不等式の l = r
    Atom(usize, usize),
}

struct Face<'a> {
    region: Option<&'a Region>,
    place: &'a Place,
    planes: &'a [Plane],
    solid: &'a dyn Solid,
    what: What,
    /// 平らな面か（点を寄せなくてよい）
    flat: bool,
    size: f64,
    /// 範囲の大きさ（弦のずれの許しの基準）
    own: f64,
    quality: Quality,
}

impl Face<'_> {
    fn atom(&self) -> Option<&Atom> {
        match (self.what, self.region) {
            (What::Atom(i, j), Some(r)) => Some(&r.clauses[i][j]),
            _ => None,
        }
    }

    /// 面の式の値（面の上で 0、残す側で負）
    fn level(&self, q: &[Vec<f64>]) -> Vec<f64> {
        match (self.what, self.atom()) {
            (What::Plane(k), _) => {
                let (a, at, below) = self.planes[k];
                q[a].iter().map(|v| if below { v - at } else { at - v }).collect()
            }
            (_, Some(atom)) => {
                let (l, r) = atom.sides(&self.place.cols(q, self.region.map_or(1, |r| r.coords)));
                l.iter().zip(&r).map(|(l, r)| l - r).collect()
            }
            _ => Vec::new(),
        }
    }

    fn gradient(&self, q: &[Vec<f64>]) -> Cols {
        let n = q[0].len();
        if let What::Plane(k) = self.what {
            let (a, _, below) = self.planes[k];
            return (0..3).map(|c| vec![if c != a { 0.0 } else if below { 1.0 } else { -1.0 }; n]).collect();
        }
        let e = 1e-5 * self.size;
        // 6 つのずらした点を 1 度に計算する
        let mut all: Cols = q.iter().map(|c| c.repeat(6)).collect();
        for a in 0..3 {
            for k in 0..n {
                all[a][2 * a * n + k] += e;
                all[a][(2 * a + 1) * n + k] -= e;
            }
        }
        let v = self.level(&all);
        (0..3).map(|a| (0..n).map(|k| (v[2 * a * n + k] - v[(2 * a + 1) * n + k]) / (2.0 * e)).collect()).collect()
    }

    /// 点を面の上へ寄せる（寄せられない点は元のまま）
    fn project(&self, q: &[Vec<f64>]) -> Cols {
        let mut p: Cols = q.to_vec();
        if self.flat {
            return p;
        }
        let far = 2.0 * self.size / self.quality.cells as f64;
        let mut f = self.level(&p);
        // 向きは初めの点で 1 度だけ求め、同じ向きのまま寄せる（弦の上の点は面のすぐ近くなので、2〜3 回で丸めまで近づく）。
        // 近づき方が鈍い点（折れ目・曲がりの強い所）があるときだけ、向きを求め直す
        let start = f.iter().map(|v| v.abs()).filter(|v| v.is_finite()).fold(0.0, f64::max);
        for _ in 0..3 {
            let g = self.gradient(&p);
            let scale: Vec<f64> = (0..f.len()).map(|k| (0..3).map(|a| g[a][k] * g[a][k]).sum::<f64>()).collect();
            // 丸めの大きさ: 点の座標を 1 ulp 動かしたときの値の動き
            let done = |v: f64, k: usize| !(v.abs() > 1e-13 * self.size * scale[k].sqrt());
            let mut slow = false;
            for step in 0..4 {
                let mut next = p.clone();
                let mut any = false;
                for k in 0..f.len() {
                    let t = f[k] / scale[k];
                    if !done(f[k], k) && t.is_finite() && t.abs() * scale[k].sqrt() <= far {
                        (0..3).for_each(|a| next[a][k] -= t * g[a][k]);
                        any = true;
                    }
                }
                if !any {
                    break;
                }
                let h = self.level(&next);
                slow = false;
                for k in 0..f.len() {
                    if h[k].abs() < f[k].abs() {
                        slow |= step > 0 && h[k].abs() > 0.1 * f[k].abs() && !done(h[k], k);
                        (0..3).for_each(|a| p[a][k] = next[a][k]);
                        f[k] = h[k];
                    } else {
                        slow |= !done(f[k], k);
                    }
                }
            }
            if !slow || f.iter().all(|v| !(v.abs() > 1e-9 * start)) {
                break;
            }
        }
        for k in 0..f.len() {
            if (0..3).map(|a| (p[a][k] - q[a][k]).powi(2)).sum::<f64>().sqrt() > far {
                (0..3).for_each(|a| p[a][k] = q[a][k]);
            }
        }
        p
    }

    fn normals(&self, q: &[Vec<f64>]) -> Cols {
        let mut g = self.gradient(q);
        for k in 0..q[0].len() {
            let len = (0..3).map(|a| g[a][k] * g[a][k]).sum::<f64>().sqrt();
            (0..3).for_each(|a| g[a][k] = if len > 0.0 { g[a][k] / len } else { 0.0 });
        }
        g
    }

    /// 面の上の点の条件（面そのものの式のほか。立体の条件は入れない）の値。`add` に、条件ごとの値を渡す
    fn each_condition<T>(&self, plane: impl Fn(usize) -> T, atom: impl Fn(&Atom, f64) -> T, other: impl Fn(Vec<T>) -> T) -> Vec<T> {
        let mut out = Vec::new();
        let own = match self.what {
            What::Plane(k) => k,
            What::Atom(..) => usize::MAX,
        };
        out.extend((0..self.planes.len()).filter(|&k| k != own).map(&plane));
        let Some(region) = self.region else { return out };
        match self.what {
            What::Plane(_) => {
                // どれかのかたまりの内側（区間でも点でも、呼ぶ側で全体の値を足す）
            }
            What::Atom(i, j) => {
                let me = &region.clauses[i][j];
                for (n, a) in region.clauses[i].iter().enumerate().filter(|(n, _)| *n != j) {
                    out.push(atom(a, if n < j { SAME } else { -SAME }));
                }
                for (m, c) in region.clauses.iter().enumerate().filter(|(m, _)| *m != i) {
                    let shares = c.iter().any(|a| a.same(me));
                    if shares && m > i {
                        continue; // 同じ面は、先のかたまりの方だけに描く
                    }
                    out.push(other(c.iter().filter(|a| !a.same(me) && !a.opposite(me)).map(|a| atom(a, 0.0)).collect()));
                }
            }
        }
        out
    }
}

impl Inside for Face<'_> {
    fn values(&self, cols: &[Vec<f64>]) -> Vec<f64> {
        let n = cols[0].len();
        if n == 0 {
            return Vec::new();
        }
        let q = self.project(cols);
        let w = self.place.cols(&q, self.region.map_or(1, |r| r.coords));
        let worst = |list: Vec<Vec<f64>>| -> Vec<f64> { list.iter().fold(vec![f64::NEG_INFINITY; n], |mut m, v| { m.iter_mut().zip(v).for_each(|(m, v)| *m = m.max(*v)); m }) };
        let mut list = self.each_condition(
            |k| {
                let (a, at, below) = self.planes[k];
                q[a].iter().map(|v| (if below { v - at } else { at - v }) + SAME * self.size).collect()
            },
            |a, slack| a.gap(&w, slack),
            // ほかのかたまりの内側（全部が負）なら外す
            |c| worst(c).into_iter().map(|v| if v == f64::NEG_INFINITY { f64::INFINITY } else { -v }).collect(),
        );
        if let (What::Plane(_), Some(r)) = (self.what, self.region) {
            list.push(Region::values(r, &w));
        }
        let mut out = worst(list);
        // 立体の条件は重いことがあるので、ほかの条件の内側の点だけ
        let live: Vec<usize> = (0..n).filter(|&k| out[k] < f64::INFINITY).collect();
        let pick = |c: &Vec<f64>| -> Vec<f64> { live.iter().map(|&k| c[k]).collect() };
        let at: Cols = q.iter().map(pick).collect();
        if !live.is_empty() {
            let normals = self.normals(&at);
            for (&k, v) in live.iter().zip(self.solid.on_face(&at, &normals)) {
                out[k] = out[k].max(v);
            }
        }
        out
    }

    fn range(&self, b: &[Interval]) -> (f64, f64) {
        // 曲面の三角形は、面からふくらみの分だけ離れている
        let wide = b.iter().map(|i| i.hi - i.lo).fold(0.0, f64::max);
        let r = if self.flat { 0.0 } else { 0.15 * wide };
        let b: Vec<Interval> = b.iter().map(|i| Interval::new(i.lo - r, i.hi + r)).collect();
        let w = self.place.boxes(&b, self.region.map_or(1, |r| r.coords));
        let worst = |list: Vec<(f64, f64)>| list.iter().fold((f64::NEG_INFINITY, f64::NEG_INFINITY), |m, r| (m.0.max(r.0), m.1.max(r.1)));
        let list = self.each_condition(
            |k| {
                let (a, at, below) = self.planes[k];
                let e = SAME * self.size;
                if below { (b[a].lo - at + e, b[a].hi - at + e) } else { (at - b[a].hi + e, at - b[a].lo + e) }
            },
            |a, slack| a.gap_range(&w, slack),
            |c| {
                let m = worst(c);
                (-m.1, if m.0 == f64::NEG_INFINITY { f64::INFINITY } else { -m.0 })
            },
        );
        let mut out = worst(list);
        if let (What::Plane(_), Some(r)) = (self.what, self.region) {
            out = worst(vec![out, Region::range(r, &w)]);
        }
        if out.0 > 0.0 {
            return out;
        }
        worst(vec![out, self.solid.range(&b)])
    }
}

/// ふた: 頂点（3 個ずつ）・法線・三角形と、縁の線（切れ目は NaN）
#[derive(Debug, Default, Clone)]
pub struct Caps {
    pub positions: Vec<f64>,
    pub normals: Vec<f64>,
    pub tris: Vec<u32>,
    pub edges: Vec<f64>,
}

/// 立体の切り口のふた。`lo`・`hi` は画面の箱（ふたは、描画側の切り落としの誤差で欠けないように、対角線の 10⁻⁴ 倍だけ内側に作る）、
/// `cut` は切り口の平面
/// （`only_cut` なら、その平面のふただけ: どちらが中身か決まっていない陰関数）
pub(crate) fn caps(region: Option<&Region>, place: &Place, solid: &dyn Solid, lo: [f64; 3], hi: [f64; 3], cut: Option<Plane>, only_cut: bool, quality: Quality) -> Caps {
    let diagonal = (0..3).map(|a| (hi[a] - lo[a]).powi(2)).sum::<f64>().sqrt();
    let size = (0..3).map(|a| hi[a] - lo[a]).fold(0.0, f64::max);
    if !(size > 0.0 && size.is_finite()) {
        return Caps::default();
    }
    let eps = 1e-4 * diagonal;
    let mut planes: Vec<Plane> = (0..3).flat_map(|a| [(a, lo[a] + eps, false), (a, hi[a] - eps, true)]).collect();
    planes.extend(cut);
    // 範囲のある所だけを見る
    let coords = region.map_or(1, |r| r.coords).max(place.axes.iter().max().map_or(0, |a| a + 1));
    let (mut from, mut to) = (lo, hi);
    if let Some(r) = region {
        let ends = |e: [f64; 3]| -> Vec<f64> { place.cols(&[vec![e[0]], vec![e[1]], vec![e[2]]], coords).iter().map(|c| c[0]).collect() };
        let Some(t) = r.tight_box(&ends(lo), &ends(hi)) else { return Caps::default() };
        for a in 0..3 {
            (from[a], to[a]) = (t.lo[place.axes[a]], t.hi[place.axes[a]]);
        }
    }
    // 弦のずれの基準: 2 番目に長い辺（長い柱では太さ）
    let mut sides = [0, 1, 2].map(|a| to[a] - from[a]);
    sides.sort_by(f64::total_cmp);
    let own = if sides[1] > 0.0 { sides[1].min(size) } else { size };
    let mut out = Caps::default();
    let mut faces: Vec<What> = (0..planes.len()).map(What::Plane).collect();
    if let Some(r) = region {
        faces.extend(r.clauses.iter().enumerate().flat_map(|(i, c)| c.iter().enumerate().filter(|(_, a)| a.has_edge()).map(move |(j, _)| What::Atom(i, j))));
    }
    if only_cut {
        faces.retain(|f| matches!(f, What::Plane(6)));
    }
    for what in faces {
        let mut face = Face { region, place, planes: &planes, solid, what, flat: matches!(what, What::Plane(_)), size, own, quality };
        // 平面が範囲に届いていなければ、面は無い
        if let What::Plane(k) = what {
            let (a, at, _) = planes[k];
            if at < from[a] - eps || at > to[a] + eps {
                continue;
            }
        }
        let plane = face_plane(&face, lo, hi);
        face.flat = plane.is_some();
        let (mut cols, tris) = match plane {
            Some(p) => polygon(p, lo, hi),
            None => curved(&face, from, to),
        };
        if !tris.is_empty() {
            let kept = cut_triangles(&face, &mut cols, &tris, size, false).map_or(tris, |c| c.tris);
            add(&mut out, &face, &cols, &kept);
        }
    }
    out
}

/// 平らな面なら (n, d)（n · q + d = 0。n は残す所の外向き）
fn face_plane(face: &Face, lo: [f64; 3], hi: [f64; 3]) -> Option<([f64; 3], f64)> {
    if let What::Plane(k) = face.what {
        let (a, at, below) = face.planes[k];
        let s = if below { 1.0 } else { -1.0 };
        let mut n = [0.0; 3];
        n[a] = s;
        return Some((n, -s * at));
    }
    if face.atom()?.may_crease() {
        return None;
    }
    let size = face.size;
    let c: [f64; 3] = std::array::from_fn(|a| 0.5 * (lo[a] + hi[a]));
    let mut pts = vec![c];
    pts.extend((0..3).map(|a| std::array::from_fn(|k| c[k] + if k == a { 0.5 * size } else { 0.0 })));
    // 半端に散らした点で、1 次式かを確かめる
    pts.extend((1..24).map(|i| std::array::from_fn(|a| c[a] + size * ((i as f64 * [0.754877666, 0.569840291, 0.430159709][a]).fract() - 0.5))));
    let cols: Cols = (0..3).map(|a| pts.iter().map(|p| p[a]).collect()).collect();
    let v = face.level(&cols);
    let n: [f64; 3] = std::array::from_fn(|a| (v[a + 1] - v[0]) / (0.5 * size));
    let d = v[0] - (0..3).map(|a| n[a] * c[a]).sum::<f64>();
    let most = v.iter().fold(0.0f64, |m, x| m.max(x.abs()));
    let ok = pts.iter().zip(&v).all(|(p, v)| ((0..3).map(|a| n[a] * p[a]).sum::<f64>() + d - v).abs() <= 1e-10 * most);
    (ok && most.is_finite() && n.iter().any(|x| *x != 0.0)).then_some((n, d))
}

/// 平面 n · q + d = 0 の、箱の中の多角形（扇形の三角形）
fn polygon((n, d): ([f64; 3], f64), lo: [f64; 3], hi: [f64; 3]) -> (Cols, Vec<u32>) {
    let len = n.iter().map(|x| x * x).sum::<f64>().sqrt();
    let n = n.map(|x| x / len);
    let c: [f64; 3] = std::array::from_fn(|a| 0.5 * (lo[a] + hi[a]));
    let t = (0..3).map(|a| n[a] * c[a]).sum::<f64>() + d / len;
    let foot: [f64; 3] = std::array::from_fn(|a| c[a] - t * n[a]);
    // 平面の 2 つの向き（一番小さい成分の軸との外積から）
    let small = (0..3).min_by(|&a, &b| n[a].abs().total_cmp(&n[b].abs())).unwrap_or(0);
    let cross = |a: [f64; 3], b: [f64; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let u = cross(n, std::array::from_fn(|a| (a == small) as u8 as f64));
    let l = u.iter().map(|x| x * x).sum::<f64>().sqrt();
    let u = u.map(|x| x / l);
    let v = cross(n, u);
    let r = (0..3).map(|a| hi[a] - lo[a]).sum::<f64>();
    let mut poly: Vec<[f64; 3]> = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].iter().map(|&(s, t)| std::array::from_fn(|a| foot[a] + r * (s * u[a] + t * v[a]))).collect();
    for a in 0..3 {
        for (at, below) in [(lo[a], false), (hi[a], true)] {
            // 平面が箱の面に平行なら、切らない（面の上の点を丸めで落とさない）
            if n[a].abs() < 1.0 - 1e-12 {
                poly = crate::mesh::clip_poly(&poly, a, at, below);
            }
        }
    }
    let tris = (1..poly.len().max(2) as u32 - 1).flat_map(|k| [0, k, k + 1]).collect();
    ((0..3).map(|a| poly.iter().map(|p| p[a]).collect()).collect(), tris)
}

/// 曲がった面: 格子で見つけ、面の上へ寄せ、弦のずれが大きい辺を割る
fn curved(face: &Face, lo: [f64; 3], hi: [f64; 3]) -> (Cols, Vec<u32>) {
    let value = |p: &[[f64; 3]]| -> Vec<f64> {
        let q: Cols = (0..3).map(|a| p.iter().map(|p| p[a]).collect()).collect();
        face.level(&q).into_iter().map(|v| if v.is_nan() { f64::INFINITY } else { v }).collect()
    };
    let (points, tris) = level_surface(&value, lo, hi, face.quality.cells);
    let mut cols: Cols = (0..3).map(|a| points.iter().skip(a).step_by(3).copied().collect()).collect();
    if tris.is_empty() {
        return (cols, tris);
    }
    cols = face.project(&cols);
    let mut now: Vec<[u32; 3]> = tris.chunks_exact(3).map(|t| [t[0], t[1], t[2]]).collect();
    let mut fresh = 0; // この番号からの頂点を持つ三角形だけ、次に調べる
    for _ in 0..8 {
        let mut edges: Vec<(u32, u32)> = now
            .iter()
            .filter(|t| t.iter().any(|&v| v as usize >= fresh))
            .flat_map(|t| (0..3).map(|e| (t[e].min(t[(e + 1) % 3]), t[e].max(t[(e + 1) % 3]))))
            .collect();
        edges.sort_unstable();
        edges.dedup();
        let mids: Cols = cols.iter().map(|c| edges.iter().map(|&(a, b)| 0.5 * (c[a as usize] + c[b as usize])).collect()).collect();
        let on = face.project(&mids);
        let off = |k: usize| (0..3).map(|a| (on[a][k] - mids[a][k]).powi(2)).sum::<f64>().sqrt();
        let split: Vec<usize> = (0..edges.len()).filter(|&k| off(k) > face.quality.flat * face.own).collect();
        if split.is_empty() {
            break;
        }
        fresh = cols[0].len();
        let wanted: Vec<(u32, u32)> = split.iter().map(|&k| edges[k]).collect();
        now = split_marked(&mut cols, now, &wanted, &mut Vec::new(), |t| *t, |t, _| t);
        for (n, &k) in split.iter().enumerate() {
            (0..3).for_each(|a| cols[a][fresh + n] = on[a][k]);
        }
    }
    (cols, now.concat())
}

/// 切った面を、寄せた頂点・外向きの法線・縁の線にして足す
fn add(out: &mut Caps, face: &Face, cols: &Cols, tris: &[u32]) {
    let mut index: Vec<u32> = vec![u32::MAX; cols[0].len()];
    let mut used: Vec<usize> = Vec::new();
    let mut now: Vec<[u32; 3]> = Vec::with_capacity(tris.len() / 3);
    for t in tris.chunks_exact(3) {
        now.push([t[0], t[1], t[2]].map(|v| {
            let slot = &mut index[v as usize];
            if *slot == u32::MAX {
                *slot = used.len() as u32;
                used.push(v as usize);
            }
            *slot
        }));
    }
    if used.is_empty() {
        return;
    }
    let q: Cols = cols.iter().map(|c| used.iter().map(|&k| c[k]).collect()).collect();
    let q = face.project(&q);
    let n = face.normals(&q);
    let base = (out.positions.len() / 3) as u32;
    let at = |k: u32| [0, 1, 2].map(|a| q[a][k as usize]);
    let mut count: HashMap<(u32, u32), u32> = HashMap::with_capacity_and_hasher(3 * now.len(), Default::default());
    for t in &mut now {
        let [a, b, c] = t.map(at);
        let (u, v) = ([0, 1, 2].map(|k| b[k] - a[k]), [0, 1, 2].map(|k| c[k] - a[k]));
        let w = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
        if (0..3).map(|k| w[k] * t.iter().map(|&i| n[k][i as usize]).sum::<f64>()).sum::<f64>() < 0.0 {
            t.swap(1, 2);
        }
        for e in 0..3 {
            let (a, b) = (t[e], t[(e + 1) % 3]);
            *count.entry((a.min(b), a.max(b))).or_default() += 1;
        }
    }
    for k in 0..used.len() {
        out.positions.extend(at(k as u32));
        out.normals.extend([0, 1, 2].map(|a| n[a][k]));
    }
    out.tris.extend(now.iter().flatten().map(|v| base + v));
    // 縁: 1 枚の三角形だけが使う辺を、つないで線にする
    let mut next: Vec<Vec<u32>> = vec![Vec::new(); used.len()];
    let mut rim: Vec<(u32, u32)> = count.into_iter().filter(|(_, n)| *n == 1).map(|(e, _)| e).collect();
    rim.sort_unstable();
    for &(a, b) in &rim {
        next[a as usize].push(b);
        next[b as usize].push(a);
    }
    for (start, _) in rim {
        while let Some(first) = next[start as usize].pop() {
            let (mut from, mut to) = (start, first);
            out.edges.extend(at(start));
            loop {
                out.edges.extend(at(to));
                if let Some(k) = next[to as usize].iter().position(|&v| v == from) {
                    next[to as usize].swap_remove(k);
                }
                let Some(n) = next[to as usize].pop() else { break };
                (from, to) = (to, n);
            }
            out.edges.extend([f64::NAN; 3]);
        }
    }
}

// ---------------------------------------------------------------------------
// 画面との口
// ---------------------------------------------------------------------------

thread_local! {
    /// 範囲で切った図の、媒介変数の立体（切る前の閉じた面）
    static SOLIDS: RefCell<Vec<MeshSolid>> = const { RefCell::new(Vec::new()) };
}

pub(crate) fn forget_solids() {
    SOLIDS.with(|s| s.borrow_mut().clear());
}

/// [`note_solid`] で覚えた立体を取り出す
pub(crate) fn take_solids() -> Vec<MeshSolid> {
    SOLIDS.with(|s| s.take())
}

/// 範囲で切る前の立体を覚える（6 枚の面の組ごと。画面の 3 座標がそのまま範囲の座標になる見方だけ: 透視・世界の回転では、切り口は平らに写らない）
pub(crate) fn note_solid(shape: &NdShape, view: &View, rows: &[ViewRow], tris: &[u32], m: usize, dom: Domain) {
    if view.own.is_some() || !view.hidden.is_empty() || rows.iter().any(|r| !view.rows.contains(r) && r.1.iter().any(|c| *c != 0.0)) {
        return;
    }
    let size = (0..3).map(|a| dom.hi[a] - dom.lo[a]).fold(0.0, f64::max);
    let points: Vec<[f64; 3]> = shape.points.chunks_exact(shape.dims).map(|p| view.apply(p)).collect();
    if points.iter().flatten().any(|v| !v.is_finite()) {
        return;
    }
    let per = 6 * 6 * (m - 1) * (m - 1);
    let made = tris.chunks(per.max(3)).filter_map(|t| MeshSolid::new(&points, t, size));
    SOLIDS.with(|s| s.borrow_mut().extend(made));
}

/// 立体を切ったふた（頂点は `origin` からの差）と、縁の線（切れ目は NaN）
#[wasm_bindgen]
#[derive(Debug, Default)]
pub struct RegionCap {
    positions: Vec<f32>,
    normals: Vec<f32>,
    indices: Vec<u32>,
    edges: Vec<f32>,
}

#[wasm_bindgen]
impl RegionCap {
    pub fn take_positions(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.positions)
    }
    pub fn take_normals(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.normals)
    }
    pub fn take_indices(&mut self) -> Vec<u32> {
        std::mem::take(&mut self.indices)
    }
    pub fn take_edges(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.edges)
    }
}

impl RegionCap {
    fn push(&mut self, c: &Caps) {
        let base = (self.positions.len() / 3) as u32;
        let at = |p: &[f64]| crate::origin::p32([p[0], p[1], p[2]]);
        self.positions.extend(c.positions.chunks_exact(3).flat_map(at));
        self.normals.extend(c.normals.iter().map(|v| *v as f32));
        self.indices.extend(c.tris.iter().map(|t| base + t));
        self.edges.extend(c.edges.chunks_exact(3).flat_map(at));
    }
}

/// 全部が中身の立体（範囲そのものの面を作る）
struct Everything;

impl Solid for Everything {
    fn on_face(&self, q: &[Vec<f64>], _: &[Vec<f64>]) -> Vec<f64> {
        vec![-1.0; q[0].len()]
    }
    fn range(&self, _: &[Interval]) -> (f64, f64) {
        (-1.0, -1.0)
    }
}

/// 範囲そのものを包む面（直方体に届いている所は直方体の面）。角・稜線がそのまま立つ
pub(crate) fn shell(region: &Region, place: &Place, lo: [f64; 3], hi: [f64; 3]) -> Caps {
    caps(Some(region), place, &Everything, lo, hi, None, false, QUICK)
}

/// 今の範囲で切った、不等式の領域のふた（テストの口）
pub fn region_cap_of(fields: &[Field], axes: [usize; 3], slice: &[f64], dom: Domain, cut: Option<Plane>) -> RegionCap {
    region_cap(fields, &[], &Place { axes, slice: slice.to_vec() }, dom, cut, FINE)
}

/// 今の範囲で切った立体のふた（[`caps`]）。`fields` は不等式の領域・陰関数、`solids` は媒介変数の立体
pub(crate) fn region_cap(fields: &[Field], solids: &[MeshSolid], place: &Place, dom: Domain, cut: Option<Plane>, quality: Quality) -> RegionCap {
    let region = crate::clip_region::current();
    let region = region.as_deref();
    let mut out = RegionCap::default();
    for f in fields {
        out.push(&caps(region, place, &FieldSolid::new(f, dom.lo, dom.hi), dom.lo, dom.hi, cut, !f.is_stacked(), quality));
    }
    for s in solids {
        out.push(&caps(region, place, s, dom.lo, dom.hi, cut, false, quality));
    }
    out
}
