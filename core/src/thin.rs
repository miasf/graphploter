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
    static ON: Cell<bool> = const { Cell::new(true) };
}

/// テスト用: 細い所を探すか（このスレッドだけ。既定は探す）。切ると、足す前と同じ図（前後を比べるため）
#[doc(hidden)]
pub fn set_on(on: bool) {
    ON.with(|c| c.set(on));
}

/// 細い所を探せる式なら、その傾きの計算
pub(crate) fn slopes(g: &Program) -> Option<Slopes> {
    ON.with(|c| c.get()).then(|| Slopes::new(g)).flatten()
}

/// 手間の上限で、細い所が無いことも有ることも決められなかった
pub(crate) fn mark_unsure() {
    if std::env::var_os("THIN_DEBUG").is_some() {
        eprintln!("unsure {}", std::backtrace::Backtrace::force_capture());
    }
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

/// 点 p と三角形 abc の距離
fn to_triangle(p: P3, [a, b, c]: [P3; 3]) -> f64 {
    let (ab, ac, ap) = (sub(b, a), sub(c, a), sub(p, a));
    let (aa, bb, cc, d1, d2) = (dot(ab, ab), dot(ab, ac), dot(ac, ac), dot(ap, ab), dot(ap, ac));
    let det = aa * cc - bb * bb;
    if det > 0.0 {
        let (u, v) = ((cc * d1 - bb * d2) / det, (aa * d2 - bb * d1) / det);
        if u >= 0.0 && v >= 0.0 && u + v <= 1.0 {
            return norm([0, 1, 2].map(|k| ap[k] - u * ab[k] - v * ac[k]));
        }
    }
    let side = |a: P3, b: P3| {
        let d = sub(b, a);
        let l = dot(d, d);
        let t = if l > 0.0 { (dot(sub(p, a), d) / l).clamp(0.0, 1.0) } else { 0.0 };
        norm(sub(p, lerp(a, b, t)))
    };
    side(a, b).min(side(b, c)).min(side(c, a))
}

/// 見つけた点（と、そこでの細さ）ごとの、近くの三角形
struct Near<'a> {
    points: &'a [(P3, f64)],
    size: f64,
    /// 点のあるマスごとの、点の番号と、近くの三角形の番号
    cells: crate::adaptive::HashMap<[i64; 3], (Vec<usize>, Vec<usize>)>,
}

impl<'a> Near<'a> {
    fn new(mesh: &Mesh, points: &'a [(P3, f64)], size: f64) -> Near<'a> {
        let key = |p: P3| p.map(|v| (v / size).floor() as i64);
        let mut near = Near { points, size, cells: Default::default() };
        let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for (k, (p, _)) in points.iter().enumerate() {
            near.cells.entry(key(*p)).or_default().0.push(k);
            for a in 0..3 {
                lo[a] = lo[a].min(p[a] - size);
                hi[a] = hi[a].max(p[a] + size);
            }
        }
        for t in 0..mesh.indices.len() / 3 {
            let c = corners(mesh, t);
            let l = [0, 1, 2].map(|a| c[0][a].min(c[1][a]).min(c[2][a]));
            let r = [0, 1, 2].map(|a| c[0][a].max(c[1][a]).max(c[2][a]));
            if (0..3).any(|a| r[a] < lo[a] || l[a] > hi[a]) {
                continue;
            }
            let (l, r) = (key([0, 1, 2].map(|a| l[a].max(lo[a]) - 0.5 * size)), key([0, 1, 2].map(|a| r[a].min(hi[a]) + 0.5 * size)));
            for z in l[2]..=r[2] {
                for y in l[1]..=r[1] {
                    for x in l[0]..=r[0] {
                        if let Some(e) = near.cells.get_mut(&[x, y, z]) {
                            e.1.push(t);
                        }
                    }
                }
            }
        }
        near
    }

    /// 三角形の番号ごとに、近くの点までの距離が「細さ × `share`」（半マスまで）以下のもの
    fn touched(&self, mesh: &Mesh, share: f64) -> Vec<usize> {
        let mut out: Vec<usize> = Vec::new();
        for (ps, ts) in self.cells.values() {
            out.extend(ts.iter().copied().filter(|&t| ps.iter().any(|&k| to_triangle(self.points[k].0, corners(mesh, t)) <= self.reach(k, share))));
        }
        out.sort_unstable();
        out.dedup();
        out
    }

    fn reach(&self, k: usize, share: f64) -> f64 {
        (share * self.points[k].1).min(0.5 * self.size) + 1e-6 * self.size
    }

    /// 近くに面の無い点の番号
    fn missed(&self, mesh: &Mesh, share: f64) -> Vec<usize> {
        let mut out: Vec<usize> = Vec::new();
        for (ps, ts) in self.cells.values() {
            out.extend(ps.iter().copied().filter(|&k| !ts.iter().any(|&t| to_triangle(self.points[k].0, corners(mesh, t)) <= self.reach(k, share))));
        }
        out.sort_unstable();
        out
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

/// 面 $G=0$（`mesh`。格子 `n` で作ったもの）に、格子の間に落ちた部分を足す。元の面に近い所が無い部分だけを足し、
/// 足した部分のすぐそばにあった切れ端は取り替える。足したら true
pub fn complete(mesh: &mut Mesh, g: &Program, dom: Domain, n: usize) -> bool {
    let Some(slopes) = slopes(g) else { return false };
    let h = (0..3).map(|a| (dom.hi[a] - dom.lo[a]) / n.max(2) as f64).fold(0.0, f64::max);
    let mut search = Search::new(g, &slopes, WORK);
    let thin = search.hidden(dom, h);
    if search.unsure {
        mark_unsure();
    }
    if thin.is_empty() {
        return false;
    }
    // 面の上の点なのに、元の面が細さの 1/4 より離れている所（面が無いか、4 角形の管のように粗い）
    let lost: Vec<(P3, f64)> = Near::new(mesh, &thin, h).missed(mesh, 0.25).into_iter().map(|k| thin[k]).collect();
    if lost.is_empty() {
        return false;
    }
    let Some(whole) = nets::build(g, &slopes, dom, h, &lost) else {
        mark_unsure();
        return false;
    };
    // 張り直した面のうち、見つけた点を通る部分
    let mut hit = vec![false; whole.indices.len() / 3];
    Near::new(&whole, &lost, h).touched(&whole, 0.75).into_iter().for_each(|t| hit[t] = true);
    let fresh: Vec<usize> = parts(&whole).into_iter().filter(|p| p.iter().any(|&t| hit[t])).flatten().collect();
    if fresh.is_empty() {
        mark_unsure();
        return false;
    }
    let add = only(&whole, fresh.into_iter());
    // 足した面のすぐそばだけにある元の部分（粗い管・切れ端）は取り替える
    let split = parts(mesh);
    let centers: Vec<(P3, f64)> = split
        .iter()
        .flat_map(|p| p.iter().step_by((p.len() / 300).max(1)))
        .map(|&t| {
            let [a, b, c] = corners(mesh, t);
            ([0, 1, 2].map(|x| (a[x] + b[x] + c[x]) / 3.0), h)
        })
        .collect();
    let mut away = vec![false; centers.len()];
    Near::new(&add, &centers, h).missed(&add, 0.5).into_iter().for_each(|k| away[k] = true);
    let mut keep: Vec<usize> = Vec::new();
    let mut at = 0;
    for p in &split {
        let count = p.iter().step_by((p.len() / 300).max(1)).count();
        if away[at..at + count].iter().filter(|a| **a).count() * 20 > count {
            keep.extend(p);
        }
        at += count;
    }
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
