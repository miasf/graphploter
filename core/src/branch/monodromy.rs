//! 分岐点の周りの値の入れ替わり（モノドロミー）・分岐指数・閉じたリーマン面の種数（文書 1 `docs/plan-riemann-topology.md` の R3）。
//!
//! 値の集合は [`ValueSet`]（R4）で受け取る（R1 の枝・R4 の方程式の根・関数で書いた集合）。経路に沿って続ける仕組み（`Engine`）と
//! 値の集合の対応（`match_sets`。R2 のメッシュと共通）は R5 の [`super::follow`] にある。
//!
//! - **続ける**: 経路（線分・円）の上に点を並べ、隣り合う 2 点の値を一番近いものどうしで対応させる。どの値も
//!   「両方の点の値の最小の間隔の 1/4」より動かないときだけ対応を信じ、そうでなければ間を二分して点を足す（[`MAX_ROUNDS`] 回まで。計画 R3 の 1）。
//!   重心は一価なので引いてから比べる（R2 と同じ。打ち切った関数は引かない）。打ち切った関数（$\log$ の仲間）で二分しきっても動きが大きい組は
//!   「窓の外へ出た」（飛び）として印を付ける
//! - **範囲の中の分岐点**: R2 のメッシュの分岐点・穴（値が有限でない格子の点）・二分しても一周して戻らない小さな三角形（値が発散する所）を中心に、
//!   ほかの候補までの距離の半分（範囲の大きさの 10⁻² が上限）の円で 1 周し、入れ替わり（置換）の巡回の長さを分岐指数にする
//! - **範囲の外と無限遠**: 範囲の四角を中心から 1.25 倍ずつ広げた輪（1 万倍まで）をマスに分け、マスの 4 辺を続けて 1 周の置換を求める。
//!   入れ替わるマス（と、値の間隔 ÷ 値の速さ = 特異点までの距離の目安が周りより小さい所のマス）は 4 つに分けて絞る（範囲の外の分岐点。位置はおおよそ）。
//!   一番外の輪の 1 周が無限遠の分岐（計画 R3 の 2。計画の「大きな円」を四角の輪にした: 範囲の四角と円のあいだに隙間を作らないため）
//! - **種数**: $2g - 2 = -2n + \sum_p \sum_{\text{巡回}} (\ell - 1)$（無限遠も足す。計画 2.4）
//!
//! 種数は次を全部満たすときだけ出す（R2 の申し送り）: 枚数を打ち切っていない・描けなかった三角形が無い・**範囲の中につまんだ頂点が無い**
//! （値に掛かる極がマスの内側にあると R2 が黙って取り違える不具合 #256 のガード）・メッシュの $\chi$ が分岐指数からの値（2.4 の 1 つ目の式）と同じ・
//! どの円も 1 周できた・範囲の外を調べきれた・閉じた面が 1 つにつながる・分岐指数の和が偶数。

use super::follow::{all_finite, follow_all, min_gap, nearest, Curve, Engine, Track};
pub use super::follow::Loop;
use super::{NodeKind, RiemannMesh, ValueSet};
use crate::topology::{self, Topology};
use num_complex::Complex64 as C;
use std::collections::HashMap;

/// 円の最初の点の数
const CIRCLE_POINTS: usize = 32;
/// 円の半径の上限（範囲の縦横の大きいほうの半分との比。計画 R3 の 10⁻²）
const CIRCLE_CAP: f64 = 1e-2;
/// 範囲の外の輪: 四角の 1 辺あたりのマスの数・輪の比・一番外の輪（範囲の何倍か）
const SIDE_CELLS: usize = 8;
const RING_RATIO: f64 = 1.25;
const FAR: f64 = 1e4;
/// 輪の頂点の位置をずらす割合（無理数。範囲の軸の上の分岐点（$\sqrt{z^2-16}$ の ±4 など）が格子の辺に乗らないように。
/// 辺に乗って続けられなければ、次の値でやり直す）
const SHIFTS: [f64; 2] = [0.381_966_011_250_105_2, 0.618_033_988_749_894_8];
/// 怪しいマス（入れ替わらないが、特異点までの距離の目安が周りより小さい）を分ける深さ（4 × 4 のマスまで。
/// 1 つのマスに打ち消し合う 2 つの分岐点（$\sqrt{(z-4)(z-4.5)}$）があっても見つけるため）
const PROBE_DEPTH: u8 = 2;
/// 範囲の外の分岐点の位置を絞る深さ（マスの 2⁻⁸ まで）
const LOCATE_DEPTH: u8 = 8;
/// 計算する値の数の上限（点の数 × 枝の数）。超えたら範囲の外を調べきれなかったとする（値が速く大きくなる関数・分岐点が無限にある関数）
const BUDGET: usize = 400_000;
/// 範囲の外の分岐点の数の上限（超えたら調べきれなかったとする）
const MAX_OUTSIDE: usize = 64;
/// 範囲の中の候補の数の上限
const MAX_INSIDE: usize = 256;
/// 範囲の縁の上とみなす近さ（格子の間隔との比。R2 の SNAP の 2 倍。範囲の外の輪の一番内側もこれだけ外に置く）
const EDGE_TOL: f64 = 2e-3;

/// 置換の巡回の長さ（長い順。計画 R3 の `cycles`）
pub fn cycles(perm: &[usize]) -> Vec<usize> {
    Loop { perm: perm.to_vec(), jumped: vec![false; perm.len()] }.split().0
}

/// 巡回の長さから $\sum (\ell - 1)$（分岐の数。リーマン・フルヴィッツの項）
pub fn ramification(lens: &[usize]) -> usize {
    lens.iter().map(|&l| l.saturating_sub(1)).sum()
}

/// 分岐点の場所
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// 範囲の中
    Inside = 0,
    /// 範囲の縁の上（R2 は一周できないので、円で分岐指数を求める）
    Edge = 1,
    /// 範囲の外（輪のマスを分けて絞った、おおよその位置）
    Outside = 2,
    /// 無限遠
    Infinity = 3,
}

/// 分岐点（R3 の表の 1 行）
#[derive(Clone, Debug)]
pub struct BranchPoint {
    /// 位置（無限遠は NaN）
    pub z: C,
    pub place: Place,
    /// 窓の外へ出ない巡回の長さ（長い順。分岐しない枚の 1 も含む）。1 周できなければ空
    pub cycles: Vec<usize>,
    /// 対数の分岐点（枚数は無限）
    pub log: bool,
    /// 1 周できず、分岐指数が分からない
    pub unknown: bool,
    /// 分岐点の上の値（長さ 2 以上の巡回ごと。印を付ける所。有限のものだけ）
    pub values: Vec<C>,
}

impl BranchPoint {
    /// $\sum (\ell - 1)$
    pub fn ramification(&self) -> usize {
        ramification(&self.cycles)
    }
}

/// 種数を出さない理由
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// 出した
    Shown = 0,
    /// 枚数を打ち切った関数（枚数は無限）
    Truncated = 1,
    /// 描いた面のつながりが分岐指数と合わない（描けなかった三角形・つまんだ頂点・χ の食い違い。#256）
    Mesh = 2,
    /// 範囲の中の分岐点の周りを 1 周できなかった
    Loop = 3,
    /// 範囲の外を調べきれなかった（値が大きすぎる・分岐点が多すぎる）
    Far = 4,
    /// 閉じた面がいくつかに分かれる
    Split = 5,
    /// 分岐指数の和が奇数（数が合わない）
    Odd = 6,
}

/// R3 の結果
#[derive(Clone, Debug)]
pub struct Analysis {
    /// 枝の数 n
    pub sheets: usize,
    /// 有限の分岐点（範囲の中・縁・外の順。入れ替わらない所（枝が交わるだけ・極）は入れない）
    pub points: Vec<BranchPoint>,
    /// 無限遠（範囲の外を調べきれなかったら None）
    pub infinity: Option<BranchPoint>,
    pub genus: Option<i64>,
    pub why: Why,
    /// 閉じた面の連結成分の数（分かったとき）
    pub components: Option<usize>,
    /// 全部の分岐点（無限遠を含む）の $\sum (\ell - 1)$（分かったとき）
    pub sum: Option<usize>,
    /// 描いた面の位相（U0。頂点は 4 次元 (Re z, Im z, Re w, Im w)、範囲の縁の上の頂点の縁は「箱で切れた」）
    pub topology: Topology,
    /// 描いた面の χ = V − E + F（範囲の縁の上でつまんだ頂点は分けて数える。打ち切った関数は U0 の成分の χ の和）と、
    /// 分岐指数からの χ（2.4 の 1 つ目の式。範囲の中の分岐点だけ。
    /// 穴は全部の枚から、値が発散する小さな三角形は入れ替わる枚から、周りを取り除いた分を引く）
    pub chi_mesh: i64,
    pub chi_formula: Option<i64>,
    /// 範囲の中につまんだ頂点・3 枚以上の面が集まる辺があるか
    pub pinched: bool,
}

impl Analysis {
    /// [`crate::MeshResult::riemann_info`] の R2 の並びの後ろに足す並び:
    /// `[種数 (無ければ NaN), 理由 (Why), 閉じた面の成分の数 (NaN), Σ(ℓ − 1) (NaN), 行の数 m,
    ///   行ごとに Re z, Im z, 場所 (Place), 印 (1: 対数, 2: 分からない), 巡回の数 c, 長さ × c,
    ///   位相の成分の数 q, 成分ごとに 8 個 (topology::Topology::flatten)]`。無限遠は最後の行（z は NaN）
    pub fn flatten(&self) -> Vec<f64> {
        let opt = |v: Option<f64>| v.unwrap_or(f64::NAN);
        let mut out = vec![opt(self.genus.map(|g| g as f64)), self.why as u8 as f64, opt(self.components.map(|c| c as f64)), opt(self.sum.map(|s| s as f64))];
        let rows: Vec<&BranchPoint> = self.points.iter().chain(&self.infinity).collect();
        out.push(rows.len() as f64);
        for p in rows {
            let flags = u8::from(p.log) | (u8::from(p.unknown) << 1);
            out.extend([p.z.re, p.z.im, p.place as u8 as f64, flags as f64, p.cycles.len() as f64]);
            out.extend(p.cycles.iter().map(|&l| l as f64));
        }
        out.push(self.topology.components.len() as f64);
        out.extend(self.topology.flatten());
        out
    }
}

/// 円の経路（1 周した点は始めの点と同じ値・同じ並びにする）。上限を超えたら None
fn circle_tracks(eng: &mut Engine, circles: &[(C, f64)]) -> Option<Vec<Track>> {
    let n = eng.n;
    let m = CIRCLE_POINTS;
    let zs: Vec<C> = circles.iter().flat_map(|&(c, r)| (0..m).map(move |i| Curve::Circle(c, r).at(i as f64 / m as f64))).collect();
    let vals = eng.eval(&zs)?;
    Some(
        circles
            .iter()
            .enumerate()
            .map(|(k, &(c, r))| {
                let mut v = vals[k * m * n..(k + 1) * m * n].to_vec();
                v.extend_from_within(0..n);
                let ts = (0..=m).map(|i| i as f64 / m as f64).collect();
                Track::new(Curve::Circle(c, r), ts, v, n)
            })
            .collect(),
    )
}

/// 中心 c・半径 r の円に沿って 1 周続けた入れ替わり（計画 R3 の `monodromy`。始めの点は c + r）。1 周できなければ None。
/// R5 の [`follow_all`]（経路に沿って全部の値を続ける）に、円の上の [`CIRCLE_POINTS`] 角形の閉じた経路を渡したもの
/// （二分は辺の上。[`analyze`] は同じ仕組み（`Engine`）で、たくさんの円をまとめて円周の上で二分する）
pub fn monodromy(vs: &dyn ValueSet, c: C, r: f64) -> Option<Loop> {
    let m = CIRCLE_POINTS;
    let path: Vec<C> = (0..=m).map(|i| if i == m { c + r } else { Curve::Circle(c, r).at(i as f64 / m as f64) }).collect();
    follow_all(vs, &path)
}

// ---- 範囲 ----

/// 範囲の四角
struct Geo {
    x0: f64,
    x1: f64,
    y0: f64,
    y1: f64,
    c: C,
    /// 横・縦の半分
    a: f64,
    b: f64,
    /// 範囲の縁の上とみなす近さ
    tol: f64,
}

impl Geo {
    fn new(dom: [(f64, f64); 2], h: f64) -> Geo {
        let [(x0, x1), (y0, y1)] = dom;
        Geo { x0, x1, y0, y1, c: C::new(0.5 * (x0 + x1), 0.5 * (y0 + y1)), a: 0.5 * (x1 - x0), b: 0.5 * (y1 - y0), tol: EDGE_TOL * h }
    }

    fn on_edge(&self, z: C) -> bool {
        z.re <= self.x0 + self.tol || z.re >= self.x1 - self.tol || z.im <= self.y0 + self.tol || z.im >= self.y1 - self.tol
    }

    fn cap(&self) -> f64 {
        CIRCLE_CAP * self.a.max(self.b)
    }

    /// 四角の縁を反時計回りに t ∈ [0, 4)（角が 0・1・2・3。0 は左下）
    fn rim(&self, t: f64) -> C {
        let t = t.rem_euclid(4.0);
        let side = (t.floor() as usize).min(3);
        let f = t - side as f64;
        let k = [C::new(self.x0, self.y0), C::new(self.x1, self.y0), C::new(self.x1, self.y1), C::new(self.x0, self.y1)];
        k[side] + (k[(side + 1) % 4] - k[side]) * f
    }

    /// 中心から s 倍した輪の、縁の位置 t の点
    fn at(&self, s: f64, t: f64) -> C {
        self.c + (self.rim(t) - self.c) * s
    }
}

// ---- 範囲の中の候補 ----

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Source {
    /// R2 の分岐点
    Branch,
    /// 値が有限でない格子の点のかたまり（全部の枚から周りを取り除いてある）
    Hole,
    /// 二分しても一周して戻らない小さな三角形のかたまり（値が発散する所。入れ替わる枚から取り除いてある）
    Singular,
}

#[derive(Clone, Copy, Debug)]
struct Candidate {
    z: C,
    src: Source,
    /// かたまりの大きさ（中心から一番遠い点まで）
    extent: f64,
}

/// 小さな union-find
struct Dsu(Vec<usize>);

impl Dsu {
    fn new(n: usize) -> Dsu {
        Dsu((0..n).collect())
    }
    fn find(&mut self, mut a: usize) -> usize {
        while self.0[a] != a {
            self.0[a] = self.0[self.0[a]];
            a = self.0[a];
        }
        a
    }
    fn union(&mut self, a: usize, b: usize) {
        let (ra, rb) = (self.find(a), self.find(b));
        if ra != rb {
            self.0[ra] = rb;
        }
    }
}

/// 点の集まりを、`link` でつながる組ごとに (中心, 大きさ) にする
fn clusters(points: &[C], links: &[(usize, usize)]) -> Vec<(C, f64)> {
    let mut d = Dsu::new(points.len());
    for &(a, b) in links {
        d.union(a, b);
    }
    let mut groups: HashMap<usize, Vec<C>> = HashMap::new();
    for (k, &z) in points.iter().enumerate() {
        groups.entry(d.find(k)).or_default().push(z);
    }
    let mut out: Vec<(C, f64)> = groups
        .into_values()
        .map(|zs| {
            let c = zs.iter().sum::<C>() / zs.len() as f64;
            (c, zs.iter().map(|z| (z - c).norm()).fold(0.0, f64::max))
        })
        .collect();
    out.sort_by(|a, b| a.0.re.total_cmp(&b.0.re).then(a.0.im.total_cmp(&b.0.im)));
    out
}

fn sorted3(t: [u32; 3]) -> [u32; 3] {
    let mut t = t;
    t.sort_unstable();
    t
}

/// 範囲の中で、1 周して入れ替わりを調べる所
fn candidates(rm: &RiemannMesh, n: usize) -> Vec<Candidate> {
    let mut out: Vec<Candidate> = rm.branch_points.iter().map(|&z| Candidate { z, src: Source::Branch, extent: 0.0 }).collect();
    let near_branch = |z: C| rm.branch_points.iter().any(|b| (b - z).norm() < rm.h);
    // 穴: 同じ三角形にある穴の点どうしを 1 つのかたまりに
    let holes: Vec<u32> = (0..rm.node_z.len() as u32).filter(|&p| rm.kind[p as usize] == NodeKind::Hole).collect();
    if !holes.is_empty() {
        let index: HashMap<u32, usize> = holes.iter().enumerate().map(|(k, &p)| (p, k)).collect();
        let mut links = Vec::new();
        for t in &rm.base {
            let hs: Vec<usize> = t.iter().filter_map(|p| index.get(p).copied()).collect();
            for w in hs.windows(2) {
                links.push((w[0], w[1]));
            }
        }
        let zs: Vec<C> = holes.iter().map(|&p| rm.node_z[p as usize]).collect();
        for (z, extent) in clusters(&zs, &links) {
            if !near_branch(z) {
                out.push(Candidate { z, src: Source::Hole, extent });
            }
        }
    }
    // 値が発散する所: 穴に接しない小さな三角形で、描いた枚が n より少ないもの（R2 の `singular`。打ち切った関数の「端」は大きな三角形なので入らない）
    if rm.stats.singular > 0 {
        let mut drawn: HashMap<[u32; 3], usize> = HashMap::new();
        for t in rm.tris.chunks_exact(3) {
            *drawn.entry(sorted3([t[0], t[1], t[2]].map(|v| rm.vnode[v as usize]))).or_default() += 1;
        }
        let small = 0.25 * rm.h;
        let mut cells: Vec<[u32; 3]> = Vec::new();
        for t in &rm.base {
            if t.iter().any(|&p| rm.kind[p as usize] == NodeKind::Hole) {
                continue;
            }
            let z = t.map(|p| rm.node_z[p as usize]);
            let longest = (z[0] - z[1]).norm().max((z[1] - z[2]).norm()).max((z[2] - z[0]).norm());
            if longest <= small && drawn.get(&sorted3(*t)).copied().unwrap_or(0) < n {
                cells.push(*t);
            }
        }
        // 頂点を共有する三角形を 1 つのかたまりに（中心は三角形の重心の平均）
        let mut by_node: HashMap<u32, usize> = HashMap::new();
        let mut links = Vec::new();
        for (k, t) in cells.iter().enumerate() {
            for p in t {
                if let Some(&o) = by_node.get(p) {
                    links.push((o, k));
                } else {
                    by_node.insert(*p, k);
                }
            }
        }
        let zs: Vec<C> = cells.iter().map(|t| t.iter().map(|&p| rm.node_z[p as usize]).sum::<C>() / 3.0).collect();
        for (z, extent) in clusters(&zs, &links) {
            if !near_branch(z) {
                out.push(Candidate { z, src: Source::Singular, extent: extent + small });
            }
        }
    }
    out.truncate(MAX_INSIDE);
    out
}

// ---- 描いた面の確かめ ----

/// 頂点の周り（リンク）の辺から (連結成分の数, 次数の最大)。`buf` は使い回す作業場（頂点ごとに確保しない）
fn link_shape(edges: &[(u32, u32)], buf: &mut (Vec<u32>, Vec<usize>, Vec<usize>)) -> (usize, usize) {
    let (ids, deg, parent) = buf;
    ids.clear();
    deg.clear();
    parent.clear();
    let pos = |a: u32, ids: &mut Vec<u32>, deg: &mut Vec<usize>, parent: &mut Vec<usize>| match ids.iter().position(|&x| x == a) {
        Some(i) => i,
        None => {
            ids.push(a);
            deg.push(0);
            parent.push(parent.len());
            ids.len() - 1
        }
    };
    fn find(p: &mut [usize], mut a: usize) -> usize {
        while p[a] != a {
            p[a] = p[p[a]];
            a = p[a];
        }
        a
    }
    for &(a, b) in edges {
        let i = pos(a, ids, deg, parent);
        let j = pos(b, ids, deg, parent);
        deg[i] += 1;
        deg[j] += 1;
        let (ri, rj) = (find(parent, i), find(parent, j));
        parent[ri] = rj;
    }
    let comps = (0..ids.len()).filter(|&i| find(parent, i) == i).count();
    (comps, deg.iter().copied().max().unwrap_or(0))
}

/// (範囲の中につまんだ頂点・3 枚以上の面が集まる辺があるか, 範囲の縁の上でつまんだ頂点を分けた χ = V − E + F)。
/// U0 の成分ごとの χ は、成分どうしが頂点 1 つで接するとその頂点を両方で数える（分けたのと同じ）が、
/// 1 つの成分の中のつまみは分けないので、ここで数え直す
fn mesh_check(rm: &RiemannMesh, g: &Geo) -> (bool, i64) {
    let nv = rm.w.len();
    let mut start = vec![0usize; nv + 1];
    for &v in &rm.tris {
        start[v as usize + 1] += 1;
    }
    for k in 0..nv {
        start[k + 1] += start[k];
    }
    let mut fill = start.clone();
    let mut opp = vec![(0u32, 0u32); rm.tris.len()];
    for t in rm.tris.chunks_exact(3) {
        for k in 0..3 {
            let v = t[k] as usize;
            opp[fill[v]] = (t[(k + 1) % 3], t[(k + 2) % 3]);
            fill[v] += 1;
        }
    }
    let mut bad = false;
    let mut extra = 0i64;
    let mut used = 0i64;
    // 辺の数 = 頂点ごとの隣の頂点の数の和 ÷ 2
    let mut ends = 0i64;
    let mut buf = (Vec::new(), Vec::new(), Vec::new());
    for v in 0..nv {
        let list = &opp[start[v]..start[v + 1]];
        if list.is_empty() {
            continue;
        }
        used += 1;
        let (comps, max_deg) = link_shape(list, &mut buf);
        ends += buf.0.len() as i64;
        if max_deg > 2 {
            bad = true;
        } else if comps > 1 {
            if g.on_edge(rm.node_z[rm.vnode[v] as usize]) {
                extra += comps as i64 - 1;
            } else {
                bad = true;
            }
        }
    }
    (bad, used - ends / 2 + (rm.tris.len() / 3) as i64 + extra)
}

/// 描いた面の位相（U0。頂点は 4 次元 (Re z, Im z, Re w, Im w)、溶接しない。範囲の縁の上の頂点は「箱の上」）
fn measure(rm: &RiemannMesh, g: &Geo) -> Topology {
    let mut pts = Vec::with_capacity(rm.w.len() * 4);
    for (v, w) in rm.w.iter().enumerate() {
        let z = rm.node_z[rm.vnode[v] as usize];
        pts.extend([z.re, z.im, w.re, w.im]);
    }
    let on_box = |v: u32| g.on_edge(rm.node_z[rm.vnode[v as usize] as usize]);
    topology::measure(&pts, 4, &rm.tris, &[], 0.0, &on_box)
}

// ---- 範囲の外 ----

/// 輪のマス（中心から s0〜s1 倍・縁の位置 t0〜t1。t の範囲は四角の 1 辺の中）
#[derive(Clone, Copy, Debug)]
struct Cell {
    s0: f64,
    s1: f64,
    t0: f64,
    t1: f64,
}

impl Cell {
    fn corners(&self) -> [(f64, f64); 4] {
        [(self.s0, self.t0), (self.s0, self.t1), (self.s1, self.t1), (self.s1, self.t0)]
    }
    fn children(&self) -> [Cell; 4] {
        let (sm, tm) = ((self.s0 * self.s1).sqrt(), 0.5 * (self.t0 + self.t1));
        [
            Cell { s0: self.s0, s1: sm, t0: self.t0, t1: tm },
            Cell { s0: self.s0, s1: sm, t0: tm, t1: self.t1 },
            Cell { s0: sm, s1: self.s1, t0: self.t0, t1: tm },
            Cell { s0: sm, s1: self.s1, t0: tm, t1: self.t1 },
        ]
    }
}

/// 輪の頂点・辺
struct Grid<'g> {
    g: &'g Geo,
    n: usize,
    z: Vec<C>,
    vals: Vec<C>,
    key: HashMap<(u64, u64), u32>,
    pending: Vec<u32>,
    edges: HashMap<(u32, u32), usize>,
    tracks: Vec<Track>,
    /// まだ続けていない経路の最初の番号
    fresh: usize,
}

impl<'g> Grid<'g> {
    fn new(g: &'g Geo, n: usize) -> Self {
        Grid { g, n, z: Vec::new(), vals: Vec::new(), key: HashMap::new(), pending: Vec::new(), edges: HashMap::new(), tracks: Vec::new(), fresh: 0 }
    }

    /// (s, t) の頂点（値は [`Grid::flush`] で計算する）
    fn vertex(&mut self, s: f64, t: f64) -> u32 {
        let t = t.rem_euclid(4.0);
        let k = (s.to_bits(), t.to_bits());
        if let Some(&v) = self.key.get(&k) {
            return v;
        }
        let v = self.z.len() as u32;
        self.z.push(self.g.at(s, t));
        self.vals.extend(std::iter::repeat_n(C::new(f64::NAN, f64::NAN), self.n));
        self.key.insert(k, v);
        self.pending.push(v);
        v
    }

    fn id(&self, s: f64, t: f64) -> u32 {
        self.key[&(s.to_bits(), t.rem_euclid(4.0).to_bits())]
    }

    fn flush(&mut self, eng: &mut Engine) -> bool {
        let zs: Vec<C> = self.pending.iter().map(|&v| self.z[v as usize]).collect();
        let Some(vals) = eng.eval(&zs) else { return false };
        let n = self.n;
        for (k, &v) in self.pending.iter().enumerate() {
            self.vals[v as usize * n..(v as usize + 1) * n].copy_from_slice(&vals[k * n..(k + 1) * n]);
        }
        self.pending.clear();
        true
    }

    fn values(&self, v: u32) -> &[C] {
        &self.vals[v as usize * self.n..(v as usize + 1) * self.n]
    }

    fn edge(&mut self, a: u32, b: u32) {
        let k = if a < b { (a, b) } else { (b, a) };
        if self.edges.contains_key(&k) {
            return;
        }
        let mut v = self.values(k.0).to_vec();
        v.extend_from_slice(self.values(k.1));
        let tr = Track::new(Curve::Line(self.z[k.0 as usize], self.z[k.1 as usize]), vec![0.0, 1.0], v, self.n);
        self.edges.insert(k, self.tracks.len());
        self.tracks.push(tr);
    }

    fn run(&mut self, eng: &mut Engine) {
        let start = self.fresh;
        eng.run(&mut self.tracks[start..]);
        self.fresh = self.tracks.len();
    }

    /// a → b の入れ替わり
    fn dir(&self, a: u32, b: u32) -> Option<Loop> {
        let (k, fwd) = if a < b { ((a, b), true) } else { ((b, a), false) };
        let l = self.tracks[*self.edges.get(&k)?].outcome()?;
        Some(if fwd { l.clone() } else { l.inverse() })
    }

    fn cell_vertices(&mut self, c: &Cell) -> [u32; 4] {
        c.corners().map(|(s, t)| self.vertex(s, t))
    }

    fn cell_edges(&mut self, c: &Cell) {
        let v = c.corners().map(|(s, t)| self.id(s, t));
        for k in 0..4 {
            self.edge(v[k], v[(k + 1) % 4]);
        }
    }

    /// マスの 4 辺を 1 周した入れ替わり（左下の角から）
    fn cell_loop(&self, c: &Cell) -> Option<Loop> {
        let v = c.corners().map(|(s, t)| self.id(s, t));
        let mut l = self.dir(v[0], v[1])?;
        for k in 1..4 {
            l = l.then(&self.dir(v[k], v[(k + 1) % 4])?);
        }
        Some(l)
    }

    fn center(&self, c: &Cell) -> C {
        self.g.at((c.s0 * c.s1).sqrt(), 0.5 * (c.t0 + c.t1))
    }
}

/// 範囲の外を調べた結果
struct Outside {
    points: Vec<(C, Loop)>,
    infinity: Loop,
    /// 輪の格子の辺（連結を調べる）: (頂点, 頂点, a → b の置換)
    links: Vec<(u32, u32, Vec<usize>)>,
    verts: usize,
    /// 一番内側の輪の左下の角の点と、その値（範囲のメッシュとつなぐ所）
    v0: (C, Vec<C>),
}

#[derive(Clone, Copy, Debug)]
enum ScanFail {
    /// 格子の辺を続けられなかった（ずらしてやり直す）
    Edge,
    /// 調べきれない（上限を超えた・分岐点が多すぎる）
    Far,
}

fn scan(eng: &mut Engine, g: &Geo) -> Option<Outside> {
    for &shift in &SHIFTS {
        match scan_with(eng, g, shift) {
            Ok(o) => return Some(o),
            Err(ScanFail::Edge) if !eng.over => continue,
            Err(_) => return None,
        }
    }
    None
}

fn scan_with(eng: &mut Engine, g: &Geo, shift: f64) -> Result<Outside, ScanFail> {
    let n = eng.n;
    // 縁の位置: 角と、1 辺を SIDE_CELLS に分けた位置を shift だけずらした所
    let ts: Vec<f64> = (0..4)
        .flat_map(|side| std::iter::once(side as f64).chain((0..SIDE_CELLS).map(move |i| side as f64 + (i as f64 + shift) / SIDE_CELLS as f64)))
        .collect();
    let m = ts.len();
    let s0 = 1.0 + g.tol / g.a.min(g.b);
    let kmax = (FAR.ln() / RING_RATIO.ln()).ceil() as usize;
    let ss: Vec<f64> = (0..=kmax).map(|k| s0 * RING_RATIO.powi(k as i32)).collect();
    let mut grid = Grid::new(g, n);
    for &s in &ss {
        for &t in &ts {
            grid.vertex(s, t);
        }
    }
    // 遠くで値が有限でない（$e^z$ のように速く大きくなる・$\sqrt{\sin z}$ のように分岐点が無限にある関数）なら、無限遠の周りは回れない
    if !grid.flush(eng) || !all_finite(&grid.vals) {
        return Err(ScanFail::Far);
    }
    let id = |k: usize, j: usize| (k * m + j % m) as u32;
    let next_t = |j: usize| if j + 1 == m { 4.0 } else { ts[j + 1] };
    let mut base: Vec<(u32, u32)> = Vec::new();
    for k in 0..=kmax {
        for j in 0..m {
            base.push((id(k, j), id(k, j + 1)));
            if k < kmax {
                base.push((id(k, j), id(k + 1, j)));
            }
        }
    }
    for &(a, b) in &base {
        grid.edge(a, b);
    }
    grid.run(eng);
    if eng.over {
        return Err(ScanFail::Far);
    }
    if base.iter().any(|&(a, b)| grid.dir(a, b).is_none()) {
        return Err(ScanFail::Edge);
    }
    // 頂点ごとの「特異点までの距離の目安」= 値の最小の間隔 ÷ 値の速さ（辺の端の区間から）
    let nv = (kmax + 1) * m;
    let mut speed = vec![0.0f64; nv];
    for &(a, b) in &base {
        let k = if a < b { (a, b) } else { (b, a) };
        let tr = &grid.tracks[grid.edges[&k]];
        speed[k.0 as usize] = speed[k.0 as usize].max(tr.speed[0]);
        speed[k.1 as usize] = speed[k.1 as usize].max(tr.speed[1]);
    }
    let dist: Vec<f64> = (0..nv).map(|v| min_gap(grid.values(v as u32)) / speed[v].max(f64::MIN_POSITIVE)).collect();
    // マス (k, j)
    let cell = |k: usize, j: usize| Cell { s0: ss[k], s1: ss[k + 1], t0: ts[j], t1: next_t(j) };
    let mut work: Vec<(Cell, u8)> = Vec::new();
    let mut probe = vec![false; kmax * m];
    for k in 0..kmax {
        for j in 0..m {
            let l = grid.cell_loop(&cell(k, j)).ok_or(ScanFail::Edge)?;
            if !l.trivial() {
                work.push((cell(k, j), 0));
                probe[k * m + j] = true;
            }
        }
    }
    // 怪しい頂点（距離の目安が周り 8 点のどれより小さい）の周りのマスも分けてみる（打ち消し合う 2 つの分岐点）
    for k in 0..kmax {
        for j in 0..m {
            let d = dist[id(k, j) as usize];
            let mut lower = true;
            for dk in -1i64..=1 {
                for dj in -1i64..=1 {
                    let kk = k as i64 + dk;
                    if (dk == 0 && dj == 0) || kk < 0 || kk > kmax as i64 {
                        continue;
                    }
                    let jj = (j as i64 + dj).rem_euclid(m as i64) as usize;
                    if dist[id(kk as usize, jj) as usize] <= d {
                        lower = false;
                    }
                }
            }
            if !lower {
                continue;
            }
            for (kk, jj) in [(k as i64 - 1, j + m - 1), (k as i64 - 1, j), (k as i64, j + m - 1), (k as i64, j)] {
                if kk < 0 || kk >= kmax as i64 {
                    continue;
                }
                let (kk, jj) = (kk as usize, jj % m);
                if !probe[kk * m + jj] {
                    probe[kk * m + jj] = true;
                    work.push((cell(kk, jj), PROBE_DEPTH));
                }
            }
        }
    }
    // 入れ替わるマスを 4 つに分けて絞る
    let mut points: Vec<(C, Loop)> = Vec::new();
    let mut parents: Vec<(Cell, u8, Option<Loop>)> = work.into_iter().map(|(c, f)| (c, f, grid.cell_loop(&c))).collect();
    for depth in 1..=LOCATE_DEPTH {
        if parents.is_empty() {
            break;
        }
        for (c, _, _) in &parents {
            for ch in c.children() {
                grid.cell_vertices(&ch);
            }
        }
        if !grid.flush(eng) {
            return Err(ScanFail::Far);
        }
        for (c, _, _) in &parents {
            for ch in c.children() {
                grid.cell_edges(&ch);
            }
        }
        grid.run(eng);
        if eng.over {
            return Err(ScanFail::Far);
        }
        let mut next = Vec::new();
        for (c, force, lp) in parents {
            let nontrivial = lp.as_ref().is_some_and(|l| !l.trivial());
            let kids: Vec<(Cell, Option<Loop>)> = c.children().into_iter().map(|ch| (ch, grid.cell_loop(&ch))).collect();
            let failed = kids.iter().any(|(_, l)| l.is_none());
            let hits: Vec<(Cell, Loop)> = kids.iter().filter_map(|(ch, l)| l.as_ref().filter(|l| !l.trivial()).map(|l| (*ch, l.clone()))).collect();
            if nontrivial && (failed || hits.is_empty()) {
                // 分けた辺の上に分岐点がある・分けると入れ替わりが消える: このマスを 1 つの点にする
                points.push((grid.center(&c), lp.expect("入れ替わり")));
                continue;
            }
            for (ch, l) in hits {
                if depth == LOCATE_DEPTH {
                    points.push((grid.center(&ch), l));
                } else {
                    next.push((ch, 0, Some(l)));
                }
            }
            if force > 1 && !failed && depth < LOCATE_DEPTH {
                for (ch, l) in kids {
                    if l.as_ref().is_some_and(|l| l.trivial()) {
                        next.push((ch, force - 1, l));
                    }
                }
            }
        }
        if points.len() > MAX_OUTSIDE {
            return Err(ScanFail::Far);
        }
        parents = next;
    }
    // 無限遠: 一番外の輪を反時計回りに 1 周
    let mut inf = Loop::identity(n);
    for j in 0..m {
        inf = inf.then(&grid.dir(id(kmax, j), id(kmax, j + 1)).ok_or(ScanFail::Edge)?);
    }
    // 連結を調べる辺は、分けたマスの辺も全部（同じマスに打ち消し合う 2 つの分岐点があると、元の格子の辺だけでは 2 つのあいだを回れない）
    let mut links: Vec<(u32, u32, Vec<usize>)> =
        grid.edges.iter().filter_map(|(&(a, b), &t)| grid.tracks[t].outcome().map(|l| (a, b, l.perm.clone()))).collect();
    links.sort_unstable_by_key(|l| (l.0, l.1));
    let v0 = id(0, 0);
    Ok(Outside { points, infinity: inf, links, verts: grid.z.len(), v0: (grid.z[v0 as usize], grid.values(v0).to_vec()) })
}

// ---- まとめ ----

/// 分岐点・分岐指数・種数を求める（R3）。`rm` は R2 のメッシュ（同じ値の集合・同じ範囲 `dom` で作ったもの）
pub fn analyze(vs: &dyn ValueSet, rm: &RiemannMesh, dom: [(f64, f64); 2]) -> Analysis {
    let n = vs.sheets();
    let g = Geo::new(dom, rm.h);
    let topology = measure(rm, &g);
    let mut an = Analysis {
        sheets: n,
        points: Vec::new(),
        infinity: None,
        genus: None,
        why: Why::Truncated,
        components: None,
        sum: None,
        chi_mesh: topology.components.iter().map(|c| c.chi).sum(),
        chi_formula: None,
        pinched: false,
        topology,
    };
    if n < 2 {
        return an;
    }
    let mut eng = Engine::new(vs, BUDGET);
    // 1. 範囲の中: 候補ごとに、ほかの候補までの距離の半分（上限あり）の円で 1 周
    let cands = candidates(rm, n);
    let circles: Vec<(C, f64)> = cands
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let d = cands.iter().enumerate().filter(|&(j, _)| j != i).map(|(_, o)| (o.z - c.z).norm()).fold(f64::INFINITY, f64::min);
            let r = g.cap().max(2.0 * c.extent).min(0.5 * d);
            (c.z, if r > 0.0 { r } else { g.cap() })
        })
        .collect();
    let mut tracks = circle_tracks(&mut eng, &circles).unwrap_or_default();
    eng.run(&mut tracks);
    let mut inside_ok = tracks.len() == cands.len();
    let mut sum = 0usize;
    let mut chi = n as i64;
    let mut marks: Vec<(usize, Vec<Vec<usize>>)> = Vec::new();
    for (k, c) in cands.iter().enumerate() {
        let place = if g.on_edge(c.z) { Place::Edge } else { Place::Inside };
        let lp = tracks.get(k).and_then(|t| t.outcome());
        let Some(lp) = lp else {
            inside_ok = false;
            if c.src == Source::Branch {
                an.points.push(BranchPoint { z: c.z, place, cycles: Vec::new(), log: false, unknown: true, values: Vec::new() });
            }
            continue;
        };
        let (lens, log) = lp.split();
        let ram = ramification(&lens);
        sum += ram;
        if place == Place::Inside {
            chi -= match c.src {
                Source::Branch => ram as i64,
                Source::Hole => n as i64,
                // 入れ替わる枚（巡回の長さ 2 以上）だけ、周りを取り除いてある
                Source::Singular => lens.iter().filter(|&&l| l > 1).sum::<usize>() as i64,
            };
        }
        if log || ram > 0 {
            // 印を付ける巡回（長さ 2 以上）の、円の始めの点での値の番号
            let mut seen = vec![false; n];
            let mut groups = Vec::new();
            for st in 0..n {
                if seen[st] || lp.jumped[st] {
                    continue;
                }
                let mut members = Vec::new();
                let mut x = st;
                while !seen[x] {
                    seen[x] = true;
                    members.push(x);
                    x = lp.perm[x];
                }
                if members.len() > 1 && members.iter().all(|&m| !lp.jumped[m]) {
                    groups.push(members);
                }
            }
            marks.push((an.points.len(), groups));
            an.points.push(BranchPoint { z: c.z, place, cycles: lens, log, unknown: false, values: Vec::new() });
        }
    }
    // 分岐点の上の値（印）: 巡回の値の平均（円の始めの点）に一番近い、分岐点での値
    let zs: Vec<C> = marks.iter().map(|(i, _)| an.points[*i].z).collect();
    if let Some(at) = eng.eval(&zs) {
        for (k, (i, groups)) in marks.iter().enumerate() {
            let here = &at[k * n..(k + 1) * n];
            if !all_finite(here) {
                continue;
            }
            let start = tracks[cands.iter().position(|c| c.z == an.points[*i].z).expect("候補")].at(0, n);
            let mut vals: Vec<C> = Vec::new();
            for gr in groups {
                let mean = gr.iter().map(|&m| start[m]).sum::<C>() / gr.len() as f64;
                let w = here[nearest(here, mean).0];
                if !vals.iter().any(|v| (v - w).norm() <= 1e-12 * (1.0 + w.norm())) {
                    vals.push(w);
                }
            }
            an.points[*i].values = vals;
        }
    }
    // 2. 範囲の外と無限遠
    let outside = scan(&mut eng, &g);
    if let Some(o) = &outside {
        let mut extra: Vec<BranchPoint> = o
            .points
            .iter()
            .map(|(z, l)| {
                let (lens, log) = l.split();
                sum += ramification(&lens);
                BranchPoint { z: *z, place: Place::Outside, cycles: lens, log, unknown: false, values: Vec::new() }
            })
            .collect();
        extra.sort_by(|a, b| a.z.re.total_cmp(&b.z.re).then(a.z.im.total_cmp(&b.z.im)));
        an.points.extend(extra);
        let (lens, log) = o.infinity.split();
        sum += ramification(&lens);
        an.infinity = Some(BranchPoint { z: C::new(f64::NAN, f64::NAN), place: Place::Infinity, cycles: lens, log, unknown: false, values: Vec::new() });
    }
    an.points.sort_by(|a, b| (a.place as u8).cmp(&(b.place as u8)).then(a.z.re.total_cmp(&b.z.re)).then(a.z.im.total_cmp(&b.z.im)));
    // 3. 種数を出してよいか
    if vs.truncated() || an.points.iter().chain(&an.infinity).any(|p| p.log) {
        an.why = Why::Truncated;
        return an;
    }
    let (pinched, chi_split) = mesh_check(rm, &g);
    an.pinched = pinched;
    an.chi_mesh = chi_split;
    if inside_ok {
        an.chi_formula = Some(chi);
    }
    if !inside_ok {
        an.why = Why::Loop;
        return an;
    }
    if pinched || rm.stats.failed() > 0 || an.chi_formula != Some(an.chi_mesh) {
        an.why = Why::Mesh;
        return an;
    }
    let Some(o) = outside else {
        an.why = Why::Far;
        return an;
    };
    an.sum = Some(sum);
    // 閉じた面の成分: 輪の格子の (頂点, 値) を辺の置換でつなぎ、範囲のメッシュとは一番内側の輪の角でつなぐ
    let nv = rm.w.len();
    let mut d = Dsu::new(o.verts * n + nv);
    for (a, b, perm) in &o.links {
        for k in 0..n {
            d.union(*a as usize * n + k, *b as usize * n + perm[k]);
        }
    }
    let off = o.verts * n;
    for t in rm.tris.chunks_exact(3) {
        d.union(off + t[0] as usize, off + t[1] as usize);
        d.union(off + t[0] as usize, off + t[2] as usize);
    }
    let corner = (0..rm.node_z.len()).filter(|&p| rm.kind[p] == NodeKind::Regular).min_by(|&p, &q| (rm.node_z[p] - o.v0.0).norm().total_cmp(&(rm.node_z[q] - o.v0.0).norm()));
    let first: Option<usize> = corner.and_then(|p| rm.vnode.iter().position(|&v| v as usize == p));
    let glued = match (corner, first) {
        (Some(p), Some(f)) if f + n <= nv && rm.vnode[f..f + n].iter().all(|&v| v as usize == p) => {
            let mut v = rm.w[f..f + n].to_vec();
            v.extend_from_slice(&o.v0.1);
            let mut tr = [Track::new(Curve::Line(rm.node_z[p], o.v0.0), vec![0.0, 1.0], v, n)];
            eng.run(&mut tr);
            tr[0].outcome().map(|l| {
                for k in 0..n {
                    d.union(off + f + k, l.perm[k]);
                }
            })
        }
        _ => None,
    };
    if glued.is_none() {
        an.why = Why::Far;
        return an;
    }
    let mut roots: Vec<usize> = (0..n).map(|k| d.find(k)).collect();
    roots.sort_unstable();
    roots.dedup();
    an.components = Some(roots.len());
    if roots.len() > 1 {
        an.why = Why::Split;
        return an;
    }
    // 2g − 2 = −2n + Σ(ℓ − 1)
    let twice = sum as i64 + 2 - 2 * n as i64;
    if twice % 2 != 0 || twice < 0 {
        an.why = Why::Odd;
        return an;
    }
    an.genus = Some(twice / 2);
    an.why = Why::Shown;
    an
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::branch::ValueFn;
    use std::f64::consts::TAU;

    /// 点の列ごとに値を並べる集合（`f(z)` が 1 点の値）
    fn set(n: usize, f: impl Fn(C) -> Vec<C>) -> ValueFn<impl Fn(&[f64], &[f64]) -> Vec<C>> {
        ValueFn { sheets: n, f: move |xs: &[f64], ys: &[f64]| xs.iter().zip(ys).flat_map(|(&x, &y)| f(C::new(x, y))).collect() }
    }

    #[test]
    fn square_root_swaps_around_the_origin() {
        let s = set(2, |z| {
            let w = z.sqrt();
            vec![w, -w]
        });
        let l = monodromy(&s, C::new(0.0, 0.0), 0.5).expect("1 周");
        assert_eq!(l.perm, vec![1, 0]);
        assert_eq!(cycles(&l.perm), vec![2]);
        // 原点を囲まない円では入れ替わらない
        let l = monodromy(&s, C::new(2.0, 1.0), 0.5).expect("1 周");
        assert!(l.trivial());
    }

    /// 打ち切った集合（窓を動かせない）
    struct Truncated<F: Fn(&[f64], &[f64]) -> Vec<C>>(ValueFn<F>);

    impl<F: Fn(&[f64], &[f64]) -> Vec<C>> ValueSet for Truncated<F> {
        fn sheets(&self) -> usize {
            self.0.sheets()
        }
        fn truncated(&self) -> bool {
            true
        }
        fn values(&self, xs: &[f64], ys: &[f64]) -> Vec<C> {
            self.0.values(xs, ys)
        }
        fn slopes(&self) -> Option<crate::branch::Slopes<'_>> {
            None
        }
    }

    #[test]
    fn truncated_log_is_a_log_point() {
        // log z の 3 枚（k = −1, 0, 1）
        let s = Truncated(set(3, |z| {
            let p = z.ln();
            vec![p, p + C::new(0.0, TAU), p - C::new(0.0, TAU)]
        }));
        let l = monodromy(&s, C::new(0.0, 0.0), 0.3).expect("1 周");
        let (lens, log) = l.split();
        assert!(log, "{l:?}");
        assert!(lens.is_empty(), "{lens:?}");
        // 原点を囲まない円は、切れ目をまたいでも入れ替わらない（端の飛びは数えない）
        let l = monodromy(&s, C::new(-1.0, 0.0), 0.3).expect("1 周");
        assert!(l.trivial(), "{l:?}");
    }

    #[test]
    fn cycles_and_composition() {
        assert_eq!(cycles(&[1, 2, 0, 4, 3, 5]), vec![3, 2, 1]);
        assert_eq!(ramification(&[3, 2, 1]), 3);
        let a = Loop { perm: vec![1, 2, 0], jumped: vec![false; 3] };
        assert_eq!(a.then(&a.inverse()), Loop::identity(3));
    }
}
