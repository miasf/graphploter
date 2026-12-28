//! 不等式だけで決めた立体・領域の中の、格子の間に落ちる細い穴・薄いすき間・小さな島。
//!
//! 格子の点・三角形の頂点の符号だけを見ると、マスより細い形は、どの点にも当たらずに消える（$(x-0.31)^2+(y-0.17)^2\ge0.0004$ の
//! まっすぐな穴、$|x-0.3|\ge0.001$ のすき間）。ここでは、次の 3 つを順に使う。
//!
//! 1. **無いと示す**（[`find`]）: 箱の上の区間の計算で、値が 0 をまたがないか、どれかの座標の向きの傾きが 0 をまたがなければ、その箱の中に
//!    細い形は無い（細い形を横切る線の上では、値が増えてから減る）。穴の無い式の多くは、大きい箱のうちに片が付く
//! 2. **点を見つける**（[`dive`]）: 示せなかった所だけ、値がいちばん深い点を探す。反対の符号の点が見つかれば、そこを格子の点・三角形の頂点にする
//! 3. **張る**: 面 $G=0$ が元の面に無ければ、見つけた点を角にした四面体で張り（[`nets`]）、ほかの面を切る所では、
//!    見つけた点で三角形を割ってから切る（[`faces`]）。頂点はどれも $G=0$ の上
//!
//! 何も見つからなければ、メッシュには触らない（1 ビットも変わらない）。手間の上限に当たったときは [`take_unsure`] が真になり、
//! 式の下に「落としているかもしれない」と書く

pub mod cap;
pub mod faces;
pub mod find;
pub mod nets;
pub mod slope;

use crate::eval::Program;
use crate::mesh::{Domain, Mesh};
use find::Search;
use slope::Slopes;
use std::cell::Cell;

pub(crate) type P3 = [f64; 3];

/// 区間の計算の命令の数の上限（1 つの面を調べるとき。数十 ms まで）
pub(crate) const WORK: usize = 6_000_000;

thread_local! {
    static UNSURE: Cell<bool> = const { Cell::new(false) };
}

/// 手間の上限で、細い所が無いことも有ることも決められなかった
pub(crate) fn mark_unsure() {
    UNSURE.with(|u| u.set(true));
}

/// 前に呼んでから、決められなかった所があったか（読むと消える）
pub fn take_unsure() -> bool {
    UNSURE.with(|u| u.replace(false))
}

/// 式の下に足す文
pub const UNSURE_NOTE: &str = "（計算の手間の上限で、マスより細い穴・すき間・島を落としているかもしれません）";

pub(crate) fn sub(a: P3, b: P3) -> P3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub(crate) fn dot(a: P3, b: P3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(crate) fn norm(a: P3) -> f64 {
    dot(a, a).sqrt()
}

pub(crate) fn lerp(a: P3, b: P3, t: f64) -> P3 {
    [0, 1, 2].map(|c| a[c] + t * (b[c] - a[c]))
}

/// 点の近くに面があるかを調べる表（面の三角形の上に、`size` の半分より細かく点を散らしたもの）
struct Near {
    size: f64,
    cells: crate::adaptive::HashMap<[i64; 3], Vec<P3>>,
}

impl Near {
    fn new(mesh: &Mesh, size: f64) -> Near {
        let mut near = Near { size, cells: Default::default() };
        let at = |k: u32| crate::origin::abs3(&mesh.positions[3 * k as usize..3 * k as usize + 3]);
        for t in mesh.indices.chunks_exact(3) {
            let [a, b, c] = [at(t[0]), at(t[1]), at(t[2])];
            let long = norm(sub(b, a)).max(norm(sub(c, a))).max(norm(sub(c, b)));
            let n = ((2.0 * long / size).ceil() as usize).clamp(1, 400);
            for i in 0..=n {
                for j in 0..=n - i {
                    let (u, v) = (i as f64 / n as f64, j as f64 / n as f64);
                    near.add([0, 1, 2].map(|x| a[x] + u * (b[x] - a[x]) + v * (c[x] - a[x])));
                }
            }
        }
        near
    }

    fn from_points(pts: &[P3], size: f64) -> Near {
        let mut near = Near { size, cells: Default::default() };
        pts.iter().for_each(|p| near.add(*p));
        near
    }

    fn key(&self, p: P3) -> [i64; 3] {
        p.map(|v| (v / self.size).floor() as i64)
    }

    fn add(&mut self, p: P3) {
        let list = self.cells.entry(self.key(p)).or_default();
        // 近すぎる点は入れない（細かい三角形で増えすぎないように）
        let tiny = 0.1 * self.size;
        if !list.iter().any(|q| norm(sub(*q, p)) < tiny) {
            list.push(p);
        }
    }

    fn has(&self, p: P3) -> bool {
        let k = self.key(p);
        (0..27).any(|d| {
            let q = [k[0] + d % 3 - 1, k[1] + d / 3 % 3 - 1, k[2] + d / 9 - 1];
            self.cells.get(&q).is_some_and(|l| l.iter().any(|s| norm(sub(*s, p)) <= self.size))
        })
    }
}

/// 面のつながった部分ごとの、三角形の番号
fn parts(mesh: &Mesh) -> Vec<Vec<usize>> {
    let mut parent: Vec<u32> = (0..(mesh.positions.len() / 3) as u32).collect();
    fn root(p: &mut [u32], mut x: u32) -> u32 {
        while p[x as usize] != x {
            p[x as usize] = p[p[x as usize] as usize];
            x = p[x as usize];
        }
        x
    }
    for t in mesh.indices.chunks_exact(3) {
        for (a, b) in [(t[0], t[1]), (t[1], t[2])] {
            let (a, b) = (root(&mut parent, a), root(&mut parent, b));
            if a != b {
                parent[a.max(b) as usize] = a.min(b);
            }
        }
    }
    let mut at: std::collections::BTreeMap<u32, Vec<usize>> = Default::default();
    for (k, t) in mesh.indices.chunks_exact(3).enumerate() {
        at.entry(root(&mut parent, t[0])).or_default().push(k);
    }
    at.into_values().collect()
}

/// 三角形の一部だけのメッシュ（使わない頂点は除く）
fn only(mesh: &Mesh, tris: impl Iterator<Item = usize>) -> Mesh {
    let mut map: crate::adaptive::HashMap<u32, u32> = Default::default();
    let mut out = Mesh { keep_full: mesh.keep_full, note: mesh.note.clone(), stats: mesh.stats, edge_lines: mesh.edge_lines.clone(), ..Default::default() };
    let n = mesh.positions.len();
    for t in tris {
        for &v in &mesh.indices[3 * t..3 * t + 3] {
            let id = *map.entry(v).or_insert_with(|| {
                let r = 3 * v as usize..3 * v as usize + 3;
                for (from, to) in [(&mesh.positions, &mut out.positions), (&mesh.normals, &mut out.normals), (&mesh.grid_coords, &mut out.grid_coords), (&mesh.complex, &mut out.complex)] {
                    if from.len() == n {
                        to.extend_from_slice(&from[r.clone()]);
                    }
                }
                (out.positions.len() / 3 - 1) as u32
            });
            out.indices.push(id);
        }
    }
    out
}

fn corners(m: &Mesh, t: usize) -> [P3; 3] {
    [0, 1, 2].map(|k| crate::origin::abs3(&m.positions[3 * m.indices[3 * t + k] as usize..][..3]))
}

/// 三角形の辺の 4 つに 1 つより多くで、両端の面の向きが 35° より違う（マスが形に比べて粗い）
fn rough(mesh: &Mesh, part: &[usize]) -> bool {
    if mesh.normals.len() != mesh.positions.len() {
        return false;
    }
    let n = |v: u32| [0, 1, 2].map(|c| mesh.normals[3 * v as usize + c] as f64);
    let bent = part
        .iter()
        .flat_map(|&t| [(0, 1), (1, 2), (2, 0)].map(|(i, j)| (mesh.indices[3 * t + i], mesh.indices[3 * t + j])))
        .filter(|&(a, b)| dot(n(a), n(b)) < 0.82)
        .count();
    4 * bent > 3 * part.len()
}

/// 面 $G=0$（`mesh`。格子 `n` で作ったもの）に、格子の間に落ちた部分を足す。元の面に近い所が無い部分だけを足し、
/// 足した部分のすぐそばにあった切れ端は取り替える。足したら true
pub fn complete(mesh: &mut Mesh, g: &Program, dom: Domain, n: usize) -> bool {
    let Some(slopes) = Slopes::new(g) else { return false };
    let h = (0..3).map(|a| (dom.hi[a] - dom.lo[a]) / n.max(2) as f64).fold(0.0, f64::max);
    let mut search = Search::new(g, &slopes, WORK);
    let thin = search.hidden(dom, h);
    if search.unsure {
        mark_unsure();
    }
    if thin.is_empty() {
        return false;
    }
    let near;
    // 細い所を角ばった面（4 角形の管など）で張ってある部分は、無いものとみなして張り直す
    let around = Near::from_points(&thin, 0.75 * h);
    let split = parts(mesh);
    let bad: Vec<bool> = split.iter().map(|p| rough(mesh, p) && p.iter().any(|&t| around.has(corners(mesh, t)[0]))).collect();
    if bad.contains(&true) {
        let mut good: Vec<usize> = split.iter().zip(&bad).filter(|(_, b)| !**b).flat_map(|(p, _)| p.iter().copied()).collect();
        good.sort_unstable();
        near = Near::new(&only(mesh, good.into_iter()), 0.75 * h);
    } else {
        near = Near::new(mesh, 0.75 * h);
    }
    let lost: Vec<P3> = thin.into_iter().filter(|q| !near.has(*q)).collect();
    if lost.is_empty() {
        return false;
    }
    let Some(whole) = nets::build(g, &slopes, dom, h, &lost) else {
        mark_unsure();
        return false;
    };
    let center = |m: &Mesh, t: usize| {
        let [a, b, c] = corners(m, t);
        [0, 1, 2].map(|x| (a[x] + b[x] + c[x]) / 3.0)
    };
    let far = |m: &Mesh, part: &[usize], near: &Near, share: f64| {
        let step = (part.len() / 2000).max(1);
        let all = part.iter().step_by(step).count();
        let away = part.iter().step_by(step).filter(|&&t| !near.has(center(m, t)) || !near.has(corners(m, t)[0])).count();
        away as f64 > share * all as f64
    };
    let fresh: Vec<usize> = parts(&whole).into_iter().filter(|p| far(&whole, p, &near, 0.02)).flatten().collect();
    if fresh.is_empty() {
        mark_unsure();
        return false;
    }
    let add = only(&whole, fresh.into_iter());
    let around = Near::new(&add, 0.75 * h);
    let mut keep: Vec<usize> = split.iter().zip(&bad).filter(|(p, b)| !**b && far(mesh, p, &around, 0.05)).flat_map(|(p, _)| p.iter().copied()).collect();
    keep.sort_unstable();
    let edge_lines = std::mem::take(&mut mesh.edge_lines);
    let (stats, note, keep_full) = (mesh.stats, std::mem::take(&mut mesh.note), mesh.keep_full);
    let old = if keep.len() == mesh.indices.len() / 3 { std::mem::take(mesh) } else { only(mesh, keep.into_iter()) };
    // 粗い版は、足した面も入れて後で作り直す
    let old = Mesh { lod_mesh: None, lod: Vec::new(), ..old };
    *mesh = if old.indices.is_empty() { add } else { crate::mesh::merge(vec![old, add], false) };
    (mesh.edge_lines, mesh.stats, mesh.note, mesh.keep_full) = (edge_lines, stats, note, keep_full);
    true
}

pub mod dbg {
    use super::*;

    pub fn dbg() {
        for src in ["10^(-4)-x^2-y^2", "0.0001-x^2-y^2", "0.0004-(sqrt(x^2+y^2)-1)^2-z^2"] {
            let p = Program::compile(&crate::parser::parse(src).unwrap(), &["x", "y", "z"]).unwrap();
            println!("{src} interval {} slopes {}", p.supports_interval(), Slopes::new(&p).is_some());
            let Some(s) = Slopes::new(&p) else { continue };
            let dom = Domain { lo: [-3.0; 3], hi: [3.0; 3] };
            let mut f = Search::new(&p, &s, WORK);
            let q = f.hidden(dom, 0.075);
            println!("  {} 点 unsure {} left {} {:?}", q.len(), f.unsure, 0, &q[..q.len().min(3)]);
            let m = nets::build(&p, &s, dom, 0.075, &q);
            println!("  {:?}", m.map(|m| (m.indices.len() / 3, parts(&m).len())));
        }
    }
}
