//! 見かけの境界（文書 16 `docs/plan-apparent-contour.md`）。媒介変数 k 個（4 つ。AC6 で 3 つも）の図形 $F: B \to \mathbb R^n$ を、
//! 回転・射影 $P$（遠近法を含む）で 3 次元に写した像 $G(B)$（$G = P \circ F$）の、外側の境界 $\partial G(B)$ を描く。
//!
//! 流れ（指示書の 2.5）:
//! 1. 標本（[`sample`]）: 媒介変数の箱を各辺 N 等分した $(N + 1)^k$ 点で F を計算して覚える（回す前の n 次元の点。
//!    回転が変わっても計算し直さない）
//! 2. 塗る（[`splat`]）: 今の回転・射影で標本を 3 次元へ移し、媒介変数の箱を小箱に分けて、小箱ごとに像を平行多面体
//!    （zonotope。中心 c と k 本の生成ベクトル g）で近似する。3 次元の格子点ごとに、どれかの平行多面体に入るかと、
//!    その深さ φ（中が負）を残す
//! 3. 面（[`nets`]）: φ の Surface Nets（`mesh::nets_on_grid`）。どの角度でも閉じた 1 枚の面になる（多重描画が無い）
//!
//! 4・5 の「縁の頂点を式の上へ寄せる」は AC2。
//!
//! 計画との違い（0 章に書いた）:
//! - 小箱は標本の 1 目（セル）に固定せず、媒介変数の箱を半分ずつに分けていき、中の標本が全部 1 つの平行多面体（の 1 次式）
//!   から 0.1 目以内に収まった所で止める（[`ACCEPT`]）。線形の写像（正八胞体）なら箱全体が 1 つの平行多面体になる
//! - 1 目のセルには、2 階差分のふくらみ（弧と弦の差 $|\Delta^2|/8$）を向きごとに足して広げる（曲がった像を覆いきるため）
//! - 格子点の外側の値は、塗る段ではなく、中の点のとなりだけで後から求める（[`Painter::outside`]）
//! - 周りまで全部中になった区画（[`Tiles`]）にしか写らない小箱は塗らない（4 次元の小箱は同じ所に何十回も写る）
//! - 値が飛ぶセルの目安は、角どうしの距離ではなく、生成ベクトルがとなりのセルの辺の 4 倍を超えること（[`Painter::jumps`]）

use crate::eval::{Program, ProgramSet};
use crate::mesh::{self, Domain, Mesh, View};

/// 媒介変数の数の上限（4 つ。セルの角は 2^k 個、生成ベクトルの組は kC2 個）
const MAXK: usize = 4;
/// 組 (i, j) の数の上限（4C2）
const MAXF: usize = 6;
/// 小箱を 1 つの平行多面体で近似してよい、中の標本のずれの上限（格子の 1 目 h に対して）
const ACCEPT: f64 = 0.1;
/// 格子の 1 辺の目の数の上限（陰関数の細かさは 300 まで選べるが、φ と番号で 1 点 8 バイト。160 で 35 MB）
const MAX_CELLS: usize = 160;
/// 標本の分割 N の範囲（2.6。媒介変数表示の細かさの 1/6 を丸める）
const DIV_RANGE: (usize, usize) = (8, 28);
/// 区画（[`Tiles`]）の 1 辺の格子点の数
const TILE: usize = 2;
/// 標本をまとめて計算する点の数
const CHUNK: usize = 8192;
/// 平行射影を固定の大きさの表で計算する、点の次元の上限（超えたら View::apply）
const MAXD: usize = 8;

/// 外側の境界・断面の元。回す前の n 次元の点の標本と、寄せる段（AC2）で使う式
#[derive(Clone)]
pub struct Source {
    /// 媒介変数の数（3 か 4）
    pub k: usize,
    /// 媒介変数の範囲（k 個）
    pub ranges: Vec<(f64, f64)>,
    /// 点の次元 n
    pub dims: usize,
    /// 1 辺の分割 N（点は N + 1 個）
    pub div: usize,
    /// リストの組ごとの式（1 組 = 1 つの図形。組ごとに境界を作ってつなげる）
    pub sets: Vec<Vec<Program>>,
    /// 組ごとに (N+1)^k × n（定義されない点は NaN。番号は t₁ がいちばん速い）
    pub samples: Vec<Vec<f32>>,
}

impl std::fmt::Debug for Source {
    // 標本（数十万個）は並べない
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Source")
            .field("k", &self.k)
            .field("ranges", &self.ranges)
            .field("dims", &self.dims)
            .field("div", &self.div)
            .field("sets", &self.sets.len())
            .finish()
    }
}

/// 何を描くか。断面（`Section`）は AC4 で足す
#[derive(Clone, Debug)]
pub enum Mode {
    /// 像の外側の境界
    Outline,
}

/// 細かさ。`cells` = 格子の 1 辺の目の数 M（長い辺）。`fine` で 2.5 の 4・5（寄せる段。AC2）もする
#[derive(Clone, Copy, Debug)]
pub struct Quality {
    pub fine: bool,
    pub cells: usize,
}

/// 作った結果の付けたし
#[derive(Clone, Debug, Default)]
pub struct Report {
    pub triangles: usize,
    /// 像に厚みが無い（格子点が 1 つも像に入らなかった。D9: 標本の面で描く）
    pub flat: bool,
    /// 断面が空（AC4）
    pub empty: bool,
    /// 隠れた座標の最小・最大（AC4 の断面の説明）
    pub hidden: Option<(f64, f64)>,
    /// 表示範囲で切れていない（閉じた面）
    pub closed: bool,
}

/// [`mesh::NdShape::apparent`] の中身: 標本・描き方・細かさと、像に厚みが無いときの標本の面の (中の面の分割, 細かさ)
#[derive(Clone, Debug)]
pub struct Apparent {
    pub source: Source,
    pub mode: Mode,
    pub quality: Quality,
    pub sheets: (usize, usize),
}

/// 媒介変数表示の細かさから、標本の 1 辺の分割 N を決める（2.6: 1/6 を 8〜28 に丸める。既定の 150 なら 25）
pub fn divisions(resolution: usize) -> usize {
    ((resolution as f64 / 6.0).round() as usize).clamp(DIV_RANGE.0, DIV_RANGE.1)
}

/// 2.5 の 1: 組ごとに $(N+1)^k$ 点で式を計算して覚える（[`mesh::parametric_sheets_nd`] と同じく、変数の列を渡してまとめて計算）
pub fn sample(sets: &[Vec<Program>], ranges: &[(f64, f64)], div: usize) -> Source {
    let k = ranges.len();
    assert!((1..=MAXK).contains(&k), "媒介変数は 1〜{MAXK} 個");
    let div = div.max(1);
    let n1 = div + 1;
    let count = n1.pow(k as u32);
    // 変数ごとの n1 個の値。点は CHUNK 個ずつ、変数の列を作って計算する（大きな作業領域を作らない）
    let vals: Vec<Vec<f64>> = ranges.iter().map(|&(a, b)| (0..n1).map(|i| a + (b - a) * i as f64 / div as f64).collect()).collect();
    let dims = sets.first().map_or(0, |p| p.len());
    let sets_c: Vec<ProgramSet> = sets.iter().map(|progs| ProgramSet::new(progs)).collect();
    let mut samples: Vec<Vec<f32>> = sets.iter().map(|_| Vec::with_capacity(count * dims)).collect();
    let mut cols = vec![vec![0.0; CHUNK]; k];
    let mut out = Vec::with_capacity(CHUNK * dims);
    // 点の番号の、変数ごとの位置（t₁ がいちばん速い）
    let mut idx = [0usize; MAXK];
    let mut start = 0;
    while start < count {
        let len = CHUNK.min(count - start);
        for p in 0..len {
            for c in 0..k {
                cols[c][p] = vals[c][idx[c]];
            }
            let mut c = 0;
            while c < k {
                idx[c] += 1;
                if idx[c] < n1 {
                    break;
                }
                idx[c] = 0;
                c += 1;
            }
        }
        let inputs: Vec<&[f64]> = cols.iter().map(|c| &c[..len]).collect();
        for (set, dst) in sets_c.iter().zip(samples.iter_mut()) {
            out.clear();
            set.eval_points(&inputs, len, &mut out);
            dst.extend(out.iter().map(|&v| v as f32));
        }
        start += len;
    }
    Source { k, ranges: ranges.to_vec(), dims, div, sets: sets.to_vec(), samples }
}

/// 外側の境界を作る（組ごとに作ってつなげる）。`mode`・`q.fine` は AC2・AC4 で使う
pub fn boundary(src: &Source, mode: &Mode, view: &View, dom: Domain, q: Quality) -> (Mesh, Report) {
    let Mode::Outline = mode;
    let mut report = Report { flat: true, closed: true, ..Default::default() };
    let mut meshes = Vec::new();
    for samples in &src.samples {
        let pts = project_samples(samples, src.dims, view);
        match splat(&pts, src.k, src.div, dom, q.cells) {
            Splat::Grid(g) => {
                report.flat = false;
                report.closed &= g.closed;
                meshes.push(nets(&g, dom));
            }
            // 表示範囲の外（何も描かない。厚みが無いのではない）
            Splat::Outside => report.flat = false,
            Splat::Flat => {}
        }
    }
    let mesh = mesh::merge(meshes, false);
    report.triangles = mesh.indices.len() / 3;
    (mesh, report)
}

/// [`mesh::project`] から呼ぶ: 外側の境界のメッシュ。説明に足す文を `note` に入れる。
/// 像に厚みが無ければ、標本の面で描く（D9）
pub fn project(a: &Apparent, view: &View, dom: Domain) -> Mesh {
    let (mut m, report) = boundary(&a.source, &a.mode, view, dom, a.quality);
    if report.flat {
        let (layers, resolution) = a.sheets;
        let shape = mesh::parametric_sheets_nd(&a.source.sets, &a.source.ranges, layers, resolution);
        m = mesh::project(&shape, view, dom);
        m.note = "（像に厚みがないので、標本の面で描いています）".into();
        return m;
    }
    m.note = format!("（三角形 {} 個）", report.triangles);
    m
}

/// 標本を今の回転・射影で 3 次元へ（視点の後ろ・定義されない点は NaN）
fn project_samples(samples: &[f32], dims: usize, view: &View) -> Vec<[f64; 3]> {
    let dims = dims.max(1);
    if !view.hidden.is_empty() {
        // 遠近法: View::apply そのもの
        let mut p = vec![0.0; dims];
        return samples
            .chunks_exact(dims)
            .map(|s| {
                for (d, &v) in p.iter_mut().zip(s) {
                    *d = f64::from(v);
                }
                view.apply(&p)
            })
            .collect();
    }
    // 平行射影は 1 次式（View::apply と同じ値）
    let mut rows = [(0.0, [0.0; MAXD]); 3];
    for (r, (c0, cs)) in rows.iter_mut().zip(&view.rows) {
        r.0 = *c0;
        for (d, &c) in r.1.iter_mut().zip(cs) {
            *d = c;
        }
    }
    if dims > MAXD {
        let mut p = vec![0.0; dims];
        return samples
            .chunks_exact(dims)
            .map(|s| {
                for (d, &v) in p.iter_mut().zip(s) {
                    *d = f64::from(v);
                }
                view.apply(&p)
            })
            .collect();
    }
    samples
        .chunks_exact(dims)
        .map(|s| {
            let mut p = [0.0; MAXD];
            for (d, &v) in p.iter_mut().zip(s) {
                *d = f64::from(v);
            }
            rows.map(|(c0, cs)| c0 + (0..MAXD).map(|k| cs[k] * p[k]).sum::<f64>())
        })
        .collect()
}

// ---------------------------------------------------------------------------------------------
// 平行多面体（zonotope）

/// 中心 c と生成ベクトル g₁…g_k の平行多面体 $\{c + \sum_l \lambda_l g_l \mid \lambda \in [-\frac12, \frac12]^k\}$ を、
/// 向き $\hat n_{ij} = g_i \times g_j / |g_i \times g_j|$ の帯 $|\hat n \cdot (y - c)| \le b$ の共通部分で表したもの。
/// $b = \frac12\sum_l |\hat n \cdot g_l|$（その向きの支持関数）に、曲がり e と丸めの余裕を足して広げてある。
/// 帯の幅が支持関数なので、どの向きの帯も平行多面体を含む（ほぼ平行な組の向きが誤差で揺れても、削りはしない）
#[derive(Clone, Copy, Debug)]
struct Zono {
    c: [f64; 3],
    n: [[f64; 3]; MAXF],
    b: [f64; MAXF],
    nf: usize,
    /// 外接箱の半分の幅（広げた分を含む）
    ext: [f64; 3],
}

impl Zono {
    /// `e` は広げる量（向きによらない）、`more(n̂)` は向きごとに足す量（曲がりのふくらみ）。
    /// 生成ベクトルが 3 次元を張らない（像が平ら）なら None
    fn new(c: [f64; 3], g: &[[f64; 3]], e: f64, more: impl Fn([f64; 3]) -> f64) -> Option<Zono> {
        let len = |v: [f64; 3]| dot(v, v).sqrt();
        let gmax = g.iter().map(|&v| len(v)).fold(0.0, f64::max);
        if !(gmax > 0.0) {
            return None;
        }
        let mut z = Zono { c, n: [[0.0; 3]; MAXF], b: [0.0; MAXF], nf: 0, ext: [0.0; 3] };
        // 帯の幅の最小（e を足す前）。0 に近ければ平ら
        let mut thin = f64::INFINITY;
        for i in 0..g.len() {
            for j in i + 1..g.len() {
                let v = cross(g[i], g[j]);
                let l = len(v);
                if !(l > 1e-12 * len(g[i]) * len(g[j])) {
                    continue;
                }
                let n = v.map(|x| x / l);
                let w = 0.5 * g.iter().map(|&q| dot(n, q).abs()).sum::<f64>();
                thin = thin.min(w);
                z.n[z.nf] = n;
                z.b[z.nf] = w + e + more(n);
                z.nf += 1;
            }
        }
        if z.nf == 0 || !(thin > 1e-6 * gmax) {
            return None;
        }
        for a in 0..3 {
            let w = 0.5 * g.iter().map(|q| q[a].abs()).sum::<f64>();
            let mut axis = [0.0; 3];
            axis[a] = 1.0;
            z.ext[a] = w + e + more(axis);
        }
        Some(z)
    }

    /// 帯ごとの余り $b - |\hat n \cdot (y - c)|$ の最小。正なら中で、値は平行多面体（広げたもの）の面までの距離
    fn slack(&self, y: [f64; 3]) -> f64 {
        let d = sub(y, self.c);
        (0..self.nf).map(|k| self.b[k] - dot(self.n[k], d).abs()).fold(f64::INFINITY, f64::min)
    }

    /// 外接箱の余り（外接箱の外なら負）
    fn box_slack(&self, y: [f64; 3]) -> f64 {
        (0..3).map(|a| self.ext[a] - (y[a] - self.c[a]).abs()).fold(f64::INFINITY, f64::min)
    }
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn finite3(p: [f64; 3]) -> bool {
    p[0].is_finite() && p[1].is_finite() && p[2].is_finite()
}

// ---------------------------------------------------------------------------------------------
// 2.5 の 2: 塗る

/// 媒介変数の小箱（標本の番号で lo〜hi。使わない向きは lo = hi = 0）
#[derive(Clone, Copy, Debug)]
struct Block {
    lo: [u16; MAXK],
    hi: [u16; MAXK],
    /// 中の標本の、平行多面体（の 1 次式）からのずれの最大
    e: f64,
}

/// 像の格子。φ は中が負（陰関数の F < 0 と同じ向き）で、中の点は平行多面体の面までの距離、外の点は
/// （中の点のとなりなら）いちばん近い平行多面体の面からはみ出した量。どれにも近くない点は +2h
pub(crate) struct Grid {
    /// 各向きの目の数（格子点は m + 1 個）
    m: [usize; 3],
    /// 格子の原点（格子点 0 の位置）と 1 目の大きさ
    lo: [f64; 3],
    h: f64,
    phi: Vec<f32>,
    /// いちばん深く入った小箱の番号（`blocks` の添字。無ければ u32::MAX）。AC2 のいちばん近い点の出発点に使う。
    /// 周りまで全部中の点（[`Tiles`] の決まった区画）では、いちばん深いとは限らない
    #[allow(dead_code)]
    cell: Vec<u32>,
    #[allow(dead_code)]
    blocks: Vec<Block>,
    /// 表示範囲で切れていない
    closed: bool,
}

impl Grid {
    fn at(&self, i: usize, j: usize, l: usize) -> usize {
        i + (self.m[0] + 1) * (j + (self.m[1] + 1) * l)
    }
}

enum Splat {
    Grid(Grid),
    /// 像が表示範囲の外
    Outside,
    /// 像に厚みが無い（定義される点が無いときも）
    Flat,
}

/// 格子点を TILE × TILE × TILE ずつにまとめた区画。区画とその周りの 26 区画の点が全部中なら「決まった」区画。
/// 決まった区画の点は、周り（Surface Nets のセルの角になる範囲）が全部中なので、値がどうなっても面は変わらない。
/// そこだけに写る小箱は塗らずに飛ばす（4 次元の小箱は、像の同じ所に何十回も重なって写るため）
struct Tiles {
    n: [usize; 3],
    /// 区画の点の数と、そのうち中の点の数
    need: Vec<u16>,
    have: Vec<u16>,
    settled: Vec<bool>,
}

impl Tiles {
    fn new(m: [usize; 3]) -> Tiles {
        let pts = m.map(|v| v + 1);
        let n = pts.map(|p| p.div_ceil(TILE));
        let size = |a: usize, t: usize| (pts[a] - t * TILE).min(TILE);
        let mut need = Vec::with_capacity(n[0] * n[1] * n[2]);
        for tl in 0..n[2] {
            for tj in 0..n[1] {
                for ti in 0..n[0] {
                    need.push((size(0, ti) * size(1, tj) * size(2, tl)) as u16);
                }
            }
        }
        let count = need.len();
        Tiles { n, need, have: vec![0; count], settled: vec![false; count] }
    }

    fn id(&self, t: [usize; 3]) -> usize {
        t[0] + self.n[0] * (t[1] + self.n[1] * t[2])
    }

    /// 格子点 (i, j, l) が中になった
    fn add(&mut self, i: usize, j: usize, l: usize) {
        let t = self.id([i / TILE, j / TILE, l / TILE]);
        self.have[t] += 1;
    }

    fn full(&self, t: [usize; 3]) -> bool {
        let id = self.id(t);
        self.have[id] == self.need[id]
    }

    /// 格子点の番号の範囲 lo〜hi（両端を含む）が、全部決まった区画の中か
    fn settled(&mut self, lo: [usize; 3], hi: [usize; 3]) -> bool {
        let (tlo, thi) = (lo.map(|v| v / TILE), hi.map(|v| v / TILE));
        for tl in tlo[2]..=thi[2] {
            for tj in tlo[1]..=thi[1] {
                for ti in tlo[0]..=thi[0] {
                    let t = [ti, tj, tl];
                    let id = self.id(t);
                    if self.settled[id] {
                        continue;
                    }
                    // 周りの 26 区画も全部中（格子の端の区画は、像の外の余白なので決まらない）
                    if (0..3).any(|a| t[a] == 0 || t[a] + 1 >= self.n[a]) {
                        return false;
                    }
                    for dl in 0..3 {
                        for dj in 0..3 {
                            for di in 0..3 {
                                if !self.full([ti + di - 1, tj + dj - 1, tl + dl - 1]) {
                                    return false;
                                }
                            }
                        }
                    }
                    self.settled[id] = true;
                }
            }
        }
        true
    }
}

/// 標本の並び（t₁ がいちばん速い）と、小箱の角・平行多面体を作る道具
struct Painter<'a> {
    pts: &'a [[f64; 3]],
    k: usize,
    div: usize,
    stride: [usize; MAXK],
    /// 1 目のセルの 2^k 個の角の、番号のずれ（角の番号 mask のビット i が向き i の上の端）
    corner_off: [usize; 1 << MAXK],
    /// 値が飛ぶ所の目安（表示範囲の対角線の 2 %。`param_jumps` と同じ）
    jump: f64,
}

impl Painter<'_> {
    fn index(&self, s: [usize; MAXK]) -> usize {
        (0..self.k).map(|i| s[i] * self.stride[i]).sum()
    }

    fn point(&self, s: [usize; MAXK]) -> [f64; 3] {
        self.pts[self.index(s)]
    }

    fn is_leaf(&self, b: &Block) -> bool {
        (0..self.k).all(|i| b.hi[i] - b.lo[i] <= 1)
    }

    /// 小箱の 2^k 個の角（NaN があれば None）
    fn corners(&self, b: &Block) -> Option<[[f64; 3]; 1 << MAXK]> {
        let nc = 1usize << self.k;
        let mut out = [[0.0; 3]; 1 << MAXK];
        if self.is_leaf(b) {
            let base = self.index(b.lo.map(usize::from));
            for (slot, off) in out.iter_mut().zip(&self.corner_off).take(nc) {
                let p = self.pts[base + off];
                if !finite3(p) {
                    return None;
                }
                *slot = p;
            }
            return Some(out);
        }
        for (mask, slot) in out.iter_mut().enumerate().take(nc) {
            let s: [usize; MAXK] = std::array::from_fn(|i| usize::from(if i < self.k && mask >> i & 1 == 1 { b.hi[i] } else { b.lo[i] }));
            let p = self.point(s);
            if !finite3(p) {
                return None;
            }
            *slot = p;
        }
        Some(out)
    }

    /// 角から、中心（角の平均）と生成ベクトル（向きごとに、その向きの辺 2^(k−1) 本の平均）
    fn fit(&self, corner: &[[f64; 3]; 1 << MAXK]) -> ([f64; 3], [[f64; 3]; MAXK]) {
        let k = self.k;
        let nc = 1usize << k;
        let mut c = [0.0; 3];
        let mut g = [[0.0; 3]; MAXK];
        for (mask, p) in corner.iter().enumerate().take(nc) {
            for a in 0..3 {
                c[a] += p[a];
            }
            for (i, gi) in g.iter_mut().enumerate().take(k) {
                if mask >> i & 1 == 0 {
                    let q = corner[mask | 1 << i];
                    for a in 0..3 {
                        gi[a] += q[a] - p[a];
                    }
                }
            }
        }
        let half = (nc / 2) as f64;
        (c.map(|v| v / nc as f64), g.map(|v| v.map(|x| x / half)))
    }

    /// 角の、1 次式 $c + \sum_i (\pm\frac12) g_i$ からのずれの最大（1 目のセル）
    fn corner_deviation(&self, corner: &[[f64; 3]; 1 << MAXK], c: [f64; 3], g: &[[f64; 3]; MAXK]) -> f64 {
        let k = self.k;
        let mut worst: f64 = 0.0;
        for (mask, p) in corner.iter().enumerate().take(1 << k) {
            let mut d = sub(*p, c);
            for (i, gi) in g.iter().enumerate().take(k) {
                let s = if mask >> i & 1 == 1 { 0.5 } else { -0.5 };
                for a in 0..3 {
                    d[a] -= s * gi[a];
                }
            }
            worst = worst.max(dot(d, d));
        }
        worst.sqrt()
    }

    /// 小箱の中の全部の標本の、1 次式 $c + \sum_i \lambda_i g_i$（$\lambda_i \in [-\frac12, \frac12]$）からのずれの最大。
    /// `limit` を超えた・NaN があれば None（途中でやめる）
    fn deviation(&self, b: &Block, c: [f64; 3], g: &[[f64; 3]; MAXK], limit: f64) -> Option<f64> {
        let k = self.k;
        let span: [f64; MAXK] = std::array::from_fn(|i| if i < k { f64::from(b.hi[i] - b.lo[i]).max(1.0) } else { 1.0 });
        let lim2 = limit * limit;
        let mut worst2: f64 = 0.0;
        // 0 番目より後ろの向きの位置（lo からのずれ）を数え上げる
        let mut off = [0usize; MAXK];
        loop {
            let mut base = c;
            let mut s = [0usize; MAXK];
            for i in 1..k {
                s[i] = usize::from(b.lo[i]) + off[i];
                let lam = off[i] as f64 / span[i] - 0.5;
                for a in 0..3 {
                    base[a] += lam * g[i][a];
                }
            }
            s[0] = usize::from(b.lo[0]);
            let start = self.index(s);
            for t in 0..=usize::from(b.hi[0] - b.lo[0]) {
                let lam = t as f64 / span[0] - 0.5;
                let p = self.pts[start + t];
                let d = [p[0] - base[0] - lam * g[0][0], p[1] - base[1] - lam * g[0][1], p[2] - base[2] - lam * g[0][2]];
                let d2 = dot(d, d);
                // NaN も「超えた」にする
                if !(d2 <= lim2) {
                    return None;
                }
                worst2 = worst2.max(d2);
            }
            let mut i = 1;
            while i < k {
                off[i] += 1;
                if off[i] <= usize::from(b.hi[i] - b.lo[i]) {
                    break;
                }
                off[i] = 0;
                i += 1;
            }
            if i >= k {
                break;
            }
        }
        Some(worst2.sqrt())
    }

    /// 標本の 1 目のセルで、向き i の 2 階差分（角 `s` で。端なら内側へずらす）。そのセルの辺のふくらみの元
    fn second_diff(&self, s: [usize; MAXK], i: usize) -> Option<[f64; 3]> {
        if self.div < 2 {
            return None;
        }
        let mut m = s;
        m[i] = s[i].clamp(1, self.div - 1);
        let at = self.index(m);
        let st = self.stride[i];
        let (pa, pm, pb) = (self.pts[at - st], self.pts[at], self.pts[at + st]);
        let d = [pa[0] - 2.0 * pm[0] + pb[0], pa[1] - 2.0 * pm[1] + pb[1], pa[2] - 2.0 * pm[2] + pb[2]];
        finite3(d).then_some(d)
    }

    /// 標本の 1 目のセルが値の飛び（`floor` の段差・`tan` の極）をまたぐか: 生成ベクトルが表示範囲の対角線の 2 % より長く、
    /// 同じ向きのとなりのセルの辺（角を通る列で）の 4 倍より長い
    fn jumps(&self, b: &Block, g: &[[f64; 3]; MAXK]) -> bool {
        let lo: [usize; MAXK] = b.lo.map(usize::from);
        (0..self.k).any(|i| {
            let len = dot(g[i], g[i]).sqrt();
            if len <= self.jump {
                return false;
            }
            let edge = |a: [usize; MAXK], d: [usize; MAXK]| {
                let v = sub(self.point(d), self.point(a));
                let l = dot(v, v).sqrt();
                l.is_finite().then_some(l)
            };
            let mut near = 0.0f64;
            let mut seen = false;
            if lo[i] >= 1 {
                let mut a = lo;
                a[i] -= 1;
                if let Some(l) = edge(a, lo) {
                    near = near.max(l);
                    seen = true;
                }
            }
            if lo[i] + 2 <= self.div {
                let (mut a, mut d) = (lo, lo);
                a[i] += 1;
                d[i] += 2;
                if let Some(l) = edge(a, d) {
                    near = near.max(l);
                    seen = true;
                }
            }
            seen && len > 4.0 * near
        })
    }

    /// 小箱の平行多面体（広げたもの）。標本の 1 目のセルなら、2 階差分のふくらみ（弧と弦の差 |Δ²|/8）を向きごとに足す
    fn zono(&self, b: &Block, c: [f64; 3], g: &[[f64; 3]; MAXK], eps: f64) -> Option<Zono> {
        let k = self.k;
        // 向き i ごとに、小箱の 2 つの角（lo と hi）での Δ²/8 の大きいほう（無ければ 0）
        let mut bulge = [[0.0; 3]; MAXK];
        if self.is_leaf(b) {
            let lo: [usize; MAXK] = b.lo.map(usize::from);
            let hi: [usize; MAXK] = b.hi.map(usize::from);
            for (i, out) in bulge.iter_mut().enumerate().take(k) {
                let g2 = dot(g[i], g[i]);
                let mut best = 0.0;
                for s in [lo, hi] {
                    // 2 階差分が 1 階より大きい所はなめらかでない（飛びのとなり）ので使わない
                    if let Some(d) = self.second_diff(s, i) {
                        let d2 = dot(d, d);
                        if d2 <= g2 && d2 > best {
                            best = d2;
                            *out = d.map(|v| v / 8.0);
                        }
                    }
                }
            }
        }
        let more = |n: [f64; 3]| bulge.iter().take(k).map(|a| dot(n, *a).abs()).sum::<f64>();
        Zono::new(c, &g[..k], b.e + eps, more)
    }
}

/// 2.5 の 2: 標本を塗って像の格子を作る。`m` は長い辺の目の数
fn splat(pts: &[[f64; 3]], k: usize, div: usize, dom: Domain, m: usize) -> Splat {
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for &p in pts {
        if finite3(p) {
            for a in 0..3 {
                lo[a] = lo[a].min(p[a]);
                hi[a] = hi[a].max(p[a]);
            }
        }
    }
    if !(lo[0] <= hi[0]) {
        return Splat::Flat;
    }
    // 外接箱と表示範囲の共通部分の長い辺を m 目に
    let inner: [f64; 3] = std::array::from_fn(|a| hi[a].min(dom.hi[a]) - lo[a].max(dom.lo[a]));
    if inner.iter().any(|&s| s < 0.0) {
        return Splat::Outside;
    }
    let m = m.clamp(2, MAX_CELLS);
    let h = inner.iter().cloned().fold(0.0, f64::max) / m as f64;
    if !(h > 0.0) {
        return Splat::Flat;
    }
    let glo: [f64; 3] = std::array::from_fn(|a| lo[a].max(dom.lo[a]) - 2.0 * h);
    let ghi: [f64; 3] = std::array::from_fn(|a| hi[a].min(dom.hi[a]) + 2.0 * h);
    let gm: [usize; 3] = std::array::from_fn(|a| ((ghi[a] - glo[a]) / h).ceil().max(1.0) as usize);
    let count = (gm[0] + 1) * (gm[1] + 1) * (gm[2] + 1);
    let closed = (0..3).all(|a| lo[a] >= dom.lo[a] && hi[a] <= dom.hi[a]);
    let mut grid = Grid { m: gm, lo: glo, h, phi: vec![(2.0 * h) as f32; count], cell: vec![u32::MAX; count], blocks: Vec::new(), closed };
    let mut tiles = Tiles::new(gm);

    let n1 = div + 1;
    let diag = (0..3).map(|a| (dom.hi[a] - dom.lo[a]).powi(2)).sum::<f64>().sqrt();
    let stride: [usize; MAXK] = std::array::from_fn(|i| if i < k { n1.pow(i as u32) } else { 0 });
    let corner_off = std::array::from_fn(|mask| (0..k).filter(|&i| mask >> i & 1 == 1).map(|i| stride[i]).sum());
    let painter = Painter { pts, k, div, stride, corner_off, jump: 0.02 * diag };
    // 格子点がちょうど 2 つの小箱の境の面に乗ったとき、どちらにも入らないことにならないよう、少しだけ広げる
    let eps = 1e-7 * h;
    let root = Block { lo: [0; MAXK], hi: std::array::from_fn(|i| if i < k { div as u16 } else { 0 }), e: 0.0 };
    // 媒介変数の箱の面に触れる小箱を先に塗り、中の小箱は後にする。像のどの点も、ふつうは箱の面の像に入る
    // （点の逆像の線は箱の面で終わる）ので、先に像のほとんどが中になり、後の中の小箱は決まった区画で飛ばせる
    let mut stack = vec![root];
    let mut deferred = Vec::new();
    let mut later = true;
    let on_face = |b: &Block| (0..k).any(|i| b.lo[i] == 0 || usize::from(b.hi[i]) == div);
    loop {
        let Some(mut b) = stack.pop() else {
            if !later || deferred.is_empty() {
                break;
            }
            later = false;
            std::mem::swap(&mut stack, &mut deferred);
            continue;
        };
        if later && !on_face(&b) {
            deferred.push(b);
            continue;
        }
        let leaf = painter.is_leaf(&b);
        let Some(corner) = painter.corners(&b) else {
            if !leaf {
                split(&b, k, &mut stack);
            }
            continue;
        };
        let (c, g) = painter.fit(&corner);
        let e = if leaf {
            painter.corner_deviation(&corner, c, &g)
        } else {
            match painter.deviation(&b, c, &g, ACCEPT * h) {
                Some(e) => e,
                None => {
                    split(&b, k, &mut stack);
                    continue;
                }
            }
        };
        if leaf && painter.jumps(&b, &g) {
            continue;
        }
        // 塗る範囲（角の外接箱を、ずれ・ふくらみの分だけ広げたもの）が全部決まった区画なら飛ばす
        let pad = 2.0 * e + eps + if leaf { (0..k).map(|i| dot(g[i], g[i]).sqrt()).sum::<f64>() / 8.0 } else { 0.0 };
        if let Some((ilo, ihi)) = corner_box(&grid, &corner[..1 << k], pad) {
            if tiles.settled(ilo, ihi) {
                continue;
            }
        } else {
            continue;
        }
        b.e = e;
        let Some(z) = painter.zono(&b, c, &g, eps) else { continue };
        let id = grid.blocks.len() as u32;
        grid.blocks.push(b);
        paint_inside(&mut grid, &mut tiles, &z, id);
    }
    if !grid.phi.iter().any(|&v| v < 0.0) {
        return Splat::Flat;
    }
    painter.outside(&mut grid, eps);
    Splat::Grid(grid)
}

/// 点の外接箱を `pad` だけ広げた範囲の、格子点の番号（格子の外に出たら切る。格子と交わらなければ None）
fn corner_box(grid: &Grid, pts: &[[f64; 3]], pad: f64) -> Option<([usize; 3], [usize; 3])> {
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for p in pts {
        for a in 0..3 {
            lo[a] = lo[a].min(p[a]);
            hi[a] = hi[a].max(p[a]);
        }
    }
    let mut ilo = [0; 3];
    let mut ihi = [0; 3];
    for a in 0..3 {
        let l = ((lo[a] - pad - grid.lo[a]) / grid.h).floor().max(0.0);
        let u = ((hi[a] + pad - grid.lo[a]) / grid.h).ceil().min(grid.m[a] as f64);
        if !(l <= u) {
            return None;
        }
        ilo[a] = l as usize;
        ihi[a] = u as usize;
    }
    Some((ilo, ihi))
}

/// 小箱を、長さ 2 以上の向きごとに半分に分ける
fn split(b: &Block, k: usize, stack: &mut Vec<Block>) {
    let first = stack.len();
    stack.push(*b);
    for i in 0..k {
        if b.hi[i] - b.lo[i] < 2 {
            continue;
        }
        let mid = (b.lo[i] + b.hi[i]) / 2;
        for p in first..stack.len() {
            let mut c = stack[p];
            stack[p].hi[i] = mid;
            c.lo[i] = mid;
            stack.push(c);
        }
    }
}

/// 平行多面体の中の格子点に、深さ（面までの距離）を塗る。格子の行（x の向き）ごとに、帯の条件から入る範囲を先に求める
fn paint_inside(grid: &mut Grid, tiles: &mut Tiles, z: &Zono, id: u32) {
    let h = grid.h;
    let mut ilo = [0usize; 3];
    let mut ihi = [0usize; 3];
    for a in 0..3 {
        let l = ((z.c[a] - z.ext[a] - grid.lo[a]) / h).ceil().max(0.0);
        let u = ((z.c[a] + z.ext[a] - grid.lo[a]) / h).floor().min(grid.m[a] as f64);
        if !(l <= u) {
            return;
        }
        ilo[a] = l as usize;
        ihi[a] = u as usize;
    }
    let nf = z.nf;
    // 帯 f の値 n̂·(y − c) = base[f] + i·step[f][0] + j·step[f][1] + l·step[f][2]
    let base: [f64; MAXF] = std::array::from_fn(|f| if f < nf { dot(z.n[f], sub(grid.lo, z.c)) } else { 0.0 });
    let step: [[f64; 3]; MAXF] = std::array::from_fn(|f| z.n[f].map(|v| v * h));
    // 行の向きの 1 歩の逆数（割り算を行ごとにしない。行の向きに垂直な帯は 0）
    let inv: [f64; MAXF] = std::array::from_fn(|f| if f < nf && step[f][0].abs() >= 1e-300 { 1.0 / step[f][0] } else { 0.0 });
    // この平行多面体で塗れるいちばん深い値（帯の幅の最小）。もうそれより深い点は調べない
    let deepest = -(z.b[..nf].iter().cloned().fold(f64::INFINITY, f64::min)) as f32;
    for l in ilo[2]..=ihi[2] {
        for j in ilo[1]..=ihi[1] {
            let mut a0 = [0.0; MAXF];
            let (mut from, mut to) = (ilo[0] as f64, ihi[0] as f64);
            for f in 0..nf {
                a0[f] = base[f] + j as f64 * step[f][1] + l as f64 * step[f][2];
                let b = z.b[f];
                if inv[f] == 0.0 {
                    if a0[f].abs() >= b {
                        from = f64::INFINITY;
                    }
                    continue;
                }
                let (t0, t1) = ((-b - a0[f]) * inv[f], (b - a0[f]) * inv[f]);
                from = from.max(t0.min(t1));
                to = to.min(t0.max(t1));
            }
            if !(from <= to) {
                continue;
            }
            let row = grid.at(0, j, l);
            for i in from.ceil() as usize..=to.floor() as usize {
                if grid.phi[row + i] <= deepest {
                    continue;
                }
                let mut s = f64::INFINITY;
                for f in 0..nf {
                    s = s.min(z.b[f] - (a0[f] + i as f64 * step[f][0]).abs());
                }
                if s > 0.0 {
                    let v = -s as f32;
                    let old = grid.phi[row + i];
                    if v < old {
                        if old >= 0.0 {
                            tiles.add(i, j, l);
                        }
                        grid.phi[row + i] = v;
                        grid.cell[row + i] = id;
                    }
                }
            }
        }
    }
}

impl Painter<'_> {
    /// 中の点のとなり（6 方向）にある外の点に、となりの中の点を塗った小箱の平行多面体からはみ出した量を入れる
    /// （Surface Nets の交わる位置は φ の 1 次の補間なので、縁の両側の値が距離に比例していると位置が合う）
    fn outside(&self, grid: &mut Grid, eps: f64) {
        let (mx, my, mz) = (grid.m[0], grid.m[1], grid.m[2]);
        let sy = mx + 1;
        let sz = (mx + 1) * (my + 1);
        let cap = 2.0 * grid.h;
        // 小箱の平行多面体は、となりの点どうしで同じものを何度も使うので、少しだけ覚えておく
        let mut memo: Vec<(u32, Option<Zono>)> = vec![(u32::MAX, None); 64];
        let mut zono_of = |id: u32| -> Option<Zono> {
            let slot = &mut memo[id as usize % 64];
            if slot.0 != id {
                let b = grid.blocks[id as usize];
                let z = self.corners(&b).and_then(|corner| {
                    let (c, g) = self.fit(&corner);
                    self.zono(&b, c, &g, eps)
                });
                *slot = (id, z);
            }
            slot.1
        };
        let mut updates = Vec::new();
        for l in 0..=mz {
            for j in 0..=my {
                for i in 0..=mx {
                    let at = i + sy * j + sz * l;
                    if grid.phi[at] < 0.0 {
                        continue;
                    }
                    let mut ids = [u32::MAX; 6];
                    let mut n = 0;
                    let mut look = |nb: usize| {
                        if grid.phi[nb] < 0.0 {
                            let id = grid.cell[nb];
                            if !ids[..n].contains(&id) {
                                ids[n] = id;
                                n += 1;
                            }
                        }
                    };
                    if i > 0 {
                        look(at - 1);
                    }
                    if i < mx {
                        look(at + 1);
                    }
                    if j > 0 {
                        look(at - sy);
                    }
                    if j < my {
                        look(at + sy);
                    }
                    if l > 0 {
                        look(at - sz);
                    }
                    if l < mz {
                        look(at + sz);
                    }
                    if n == 0 {
                        continue;
                    }
                    let y = [grid.lo[0] + i as f64 * grid.h, grid.lo[1] + j as f64 * grid.h, grid.lo[2] + l as f64 * grid.h];
                    let mut best = f64::NEG_INFINITY;
                    for &id in &ids[..n] {
                        if let Some(z) = zono_of(id) {
                            best = best.max(z.slack(y).min(z.box_slack(y)));
                        }
                    }
                    // 塗る段で中にならなかった点なので best ≤ 0（外）。念のため 0 以上・2h 以下にそろえる
                    let v = (-best).clamp(0.0, cap);
                    updates.push((at, v as f32));
                }
            }
        }
        for (at, v) in updates {
            grid.phi[at] = v;
        }
    }
}

// ---------------------------------------------------------------------------------------------
// 2.5 の 3: 面

/// φ の Surface Nets。交わる位置は φ の 1 次の補間、表示範囲の外の目は使わない。格子線は引かない（D10）
fn nets(g: &Grid, dom: Domain) -> Mesh {
    let (m, h, lo) = (g.m, g.h, g.lo);
    let at = |c: [usize; 3]| g.at(c[0], c[1], c[2]);
    // 角の符号がそろわない目だけを見る（行ごとに、4 本の角の列の「どれかが中」「全部が中」をまとめてから）
    let mut mixed = vec![false; m[0] * m[1] * m[2]];
    let mut any = vec![false; m[0] + 1];
    let mut all = vec![false; m[0] + 1];
    for l in 0..m[2] {
        for j in 0..m[1] {
            let rows = [g.at(0, j, l), g.at(0, j + 1, l), g.at(0, j, l + 1), g.at(0, j + 1, l + 1)];
            for i in 0..=m[0] {
                let n = rows.iter().filter(|&&r| g.phi[r + i] < 0.0).count();
                any[i] = n > 0;
                all[i] = n == 4;
            }
            let row = m[0] * (j + m[1] * l);
            for i in 0..m[0] {
                mixed[row + i] = (any[i] || any[i + 1]) && !(all[i] && all[i + 1]);
            }
        }
    }
    let cell_ok = |c: [usize; 3]| {
        mixed[c[0] + m[0] * (c[1] + m[1] * c[2])]
            && (0..3).all(|a| lo[a] + (c[a] + 1) as f64 * h > dom.lo[a] && lo[a] + c[a] as f64 * h < dom.hi[a])
    };
    let val = |c: [usize; 3]| g.phi[at(c)];
    let cross = |p: [usize; 3], a: usize| -> Option<(f64, bool)> {
        let mut q = p;
        q[a] += 1;
        let (f0, f1) = (g.phi[at(p)], g.phi[at(q)]);
        if (f0 < 0.0) == (f1 < 0.0) {
            return None;
        }
        Some((f64::from(f0 / (f0 - f1)), f0 < 0.0))
    };
    let pos = |p: [f64; 3]| [lo[0] + p[0] * h, lo[1] + p[1] * h, lo[2] + p[2] * h];
    let mut mesh = mesh::nets_on_grid(m, cell_ok, val, cross, pos);
    mesh.grid_coords = vec![mesh::NO_GRID; mesh.positions.len()];
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 乱数（xorshift）
    struct Rng(u64);
    impl Rng {
        fn next(&mut self) -> f64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            (self.0 >> 11) as f64 / (1u64 << 53) as f64
        }
        fn range(&mut self, a: f64, b: f64) -> f64 {
            a + (b - a) * self.next()
        }
    }

    fn det3(a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> f64 {
        dot(a, cross(b, c))
    }

    /// 素朴な判定（線形計画）: $G\lambda = y - c$、$\lambda \in [-\frac12, \frac12]^4$ を満たす λ があるか。
    /// G（3 × 4、階数 3）の解は直線 $\lambda_0 + t v$（v は G の核）なので、各成分の条件から t の区間の共通部分を求める
    fn naive_inside(c: [f64; 3], g: &[[f64; 3]; 4], y: [f64; 3]) -> bool {
        let d = sub(y, c);
        // 核: v_i = (−1)^i det(i 番目の列を除いた 3 本)
        let v = [det3(g[1], g[2], g[3]), -det3(g[0], g[2], g[3]), det3(g[0], g[1], g[3]), -det3(g[0], g[1], g[2])];
        // 特解 λ₀ = Gᵀ w、(G Gᵀ) w = d
        let mut a = [[0.0; 3]; 3];
        for r in 0..3 {
            for s in 0..3 {
                a[r][s] = (0..4).map(|l| g[l][r] * g[l][s]).sum();
            }
        }
        let det = det3(a[0], a[1], a[2]);
        let col = |r: usize| [a[0][r], a[1][r], a[2][r]];
        let w = [det3(d, col(1), col(2)) / det, det3(col(0), d, col(2)) / det, det3(col(0), col(1), d) / det];
        let lam0: [f64; 4] = std::array::from_fn(|l| dot(g[l], w));
        let (mut from, mut to) = (f64::NEG_INFINITY, f64::INFINITY);
        for l in 0..4 {
            if v[l].abs() < 1e-300 {
                if lam0[l].abs() > 0.5 {
                    return false;
                }
                continue;
            }
            let (t0, t1) = ((-0.5 - lam0[l]) / v[l], (0.5 - lam0[l]) / v[l]);
            from = from.max(t0.min(t1));
            to = to.min(t0.max(t1));
        }
        from <= to
    }

    /// 平行多面体の判定（帯の共通部分）を、乱数の 4 本の生成ベクトルと 1,000 点で、線形計画の素朴な判定と比べる
    /// （境から 10⁻⁹ 以内の点は除く）
    #[test]
    fn zonotope_matches_linear_programming() {
        let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
        let mut checked = 0;
        for _ in 0..20 {
            let g: [[f64; 3]; 4] = std::array::from_fn(|_| std::array::from_fn(|_| rng.range(-1.0, 1.0)));
            let c: [f64; 3] = std::array::from_fn(|_| rng.range(-0.5, 0.5));
            let z = Zono::new(c, &g, 0.0, |_| 0.0).expect("乱数の 4 本は 3 次元を張る");
            assert_eq!(z.nf, 6);
            let ext: [f64; 3] = std::array::from_fn(|a| 0.5 * g.iter().map(|q| q[a].abs()).sum::<f64>());
            let (mut inside, mut outside) = (0, 0);
            for p in 0..1000 {
                // 半分は外接箱の中から、半分は c + Σ λ g（λ ∈ [−0.7, 0.7]。境の近くの中と外）から
                let y: [f64; 3] = if p % 2 == 0 {
                    std::array::from_fn(|a| c[a] + rng.range(-1.1, 1.1) * ext[a])
                } else {
                    let lam: [f64; 4] = std::array::from_fn(|_| rng.range(-0.7, 0.7));
                    std::array::from_fn(|a| c[a] + (0..4).map(|l| lam[l] * g[l][a]).sum::<f64>())
                };
                let s = z.slack(y);
                if s.abs() <= 1e-9 {
                    continue;
                }
                let want = naive_inside(c, &g, y);
                assert_eq!(s > 0.0, want, "g = {g:?}, c = {c:?}, y = {y:?}, 余り {s}");
                checked += 1;
                if want {
                    inside += 1;
                } else {
                    outside += 1;
                }
            }
            // 中と外の両方を見ている
            assert!(inside > 100 && outside > 100, "中 {inside}・外 {outside}");
        }
        assert!(checked > 19_000);
    }

    #[test]
    fn zonotope_box_and_flat() {
        // 軸に沿った 3 本と、平行な 4 本目: 箱 [−1, 1] × [−½, ½] × [−¼, ¼]（x は 1 + 1 = 2 の幅）
        let g = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 0.5], [1.0, 0.0, 0.0]];
        let z = Zono::new([0.0; 3], &g, 0.0, |_| 0.0).unwrap();
        assert!(z.slack([0.99, 0.0, 0.0]) > 0.0 && z.slack([1.01, 0.0, 0.0]) < 0.0);
        assert!(z.slack([0.0, 0.49, 0.24]) > 0.0 && z.slack([0.0, 0.0, 0.26]) < 0.0);
        assert!((z.slack([0.0; 3]) - 0.25).abs() < 1e-12);
        // 平面の中だけの 4 本は平ら
        let flat = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [1.0, 1.0, 0.0], [2.0, -1.0, 0.0]];
        assert!(Zono::new([0.0; 3], &flat, 0.0, |_| 0.0).is_none());
    }
}
