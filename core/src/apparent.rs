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
//! 4. 帯を直す（[`band`]。止まったとき = `Quality::fine`。AC2）: 面の通る目の角の格子点から、像のいちばん近い点
//!    （[`Fitter::nearest`]。2.3）を探す。距離 0 なら中、正なら外で、外の点には (いちばん近い点 q, 外向きの法線 n) を残す
//! 5. 頂点を置く（[`place`]。AC2）: 頂点の目の角の (q, n) の接平面から QEF（`crease::qef`）。向きが 1 つ（なめらかな所）なら
//!    もう一度いちばん近い点で式の上へ、2 つ以上（辺・角）なら QEF の点
//!
//! 計画との違い（0 章に書いた）:
//! - 小箱は標本の 1 目（セル）に固定せず、媒介変数の箱を半分ずつに分けていき、中の標本が全部 1 つの平行多面体（の 1 次式）
//!   から 0.1 目以内に収まった所で止める（[`ACCEPT`]）。線形の写像（正八胞体）なら箱全体が 1 つの平行多面体になる
//! - 1 目のセルには、2 階差分のふくらみ（弧と弦の差 $|\Delta^2|/8$）を向きごとに足して広げる（曲がった像を覆いきるため）
//! - 格子点の外側の値は、塗る段ではなく、中の点のとなりだけで後から求める（[`Painter::outside`]）
//! - 周りまで全部中になった区画（[`Tiles`]）にしか写らない小箱は塗らない（4 次元の小箱は同じ所に何十回も写る）
//! - 値が飛ぶセルの目安は、角どうしの距離ではなく、生成ベクトルがとなりのセルの辺の 4 倍を超えること（[`Painter::jumps`]）

use crate::adaptive::{HashMap, HashSet};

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

/// 外側の境界を作る（組ごとに作ってつなげる）。`q.fine` なら縁を式の上へ寄せる（2.5 の 4・5）。`mode` は AC4 で使う
pub fn boundary(src: &Source, mode: &Mode, view: &View, dom: Domain, q: Quality) -> (Mesh, Report) {
    let Mode::Outline = mode;
    let mut report = Report { flat: true, closed: true, ..Default::default() };
    let mut meshes = Vec::new();
    for (samples, progs) in src.samples.iter().zip(&src.sets) {
        let mut tp = std::time::Instant::now();
        let pts = project_samples(samples, src.dims, view);
        prof("project", &mut tp);
        let painter = Painter::new(&pts, src.k, src.div, dom);
        match splat(&painter, dom, q.cells, q.fine) {
            Splat::Grid(mut g) => {
                prof("splat", &mut tp);
                report.flat = false;
                report.closed &= g.closed;
                if q.fine {
                    let fit = Fitter { set: ProgramSet::new(progs), k: src.k, ranges: &src.ranges, view };
                    let herm = band(&mut g, &painter, &fit, dom);
                    prof("band", &mut tp);
                    let (mut m, at) = nets(&g, dom);
                    prof("nets", &mut tp);
                    place(&mut m, &at, &g, &herm, &fit, src.div);
                    prof("place", &mut tp);
                    meshes.push(m);
                } else {
                    meshes.push(nets(&g, dom).0);
                }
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

// 一時: 段ごとの時間（GP_AC_PROF があれば表示）
pub(crate) fn prof(label: &str, t: &mut std::time::Instant) {
    if std::env::var_os("GP_AC_PROF").is_some() {
        eprintln!("  {label}: {:.1} ms", t.elapsed().as_secs_f64() * 1e3);
    }
    *t = std::time::Instant::now();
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
    /// 周りまで全部中の点（[`Tiles`] の決まった区画）では、いちばん深いとは限らない（その点を覆う小箱ではある）
    cell: Vec<u32>,
    blocks: Vec<Block>,
    /// 表示範囲で切れていない
    closed: bool,
}

impl Grid {
    fn at(&self, i: usize, j: usize, l: usize) -> usize {
        i + (self.m[0] + 1) * (j + (self.m[1] + 1) * l)
    }

    /// 格子点の番号から (i, j, l)
    fn coords(&self, at: usize) -> [usize; 3] {
        let (sx, sy) = (self.m[0] + 1, self.m[1] + 1);
        [at % sx, at / sx % sy, at / (sx * sy)]
    }

    /// 格子の座標（目の単位。小数も可）から空間の座標
    fn world(&self, p: [f64; 3]) -> [f64; 3] {
        std::array::from_fn(|a| self.lo[a] + p[a] * self.h)
    }

    /// 格子点の空間の座標
    fn point(&self, at: usize) -> [f64; 3] {
        self.world(self.coords(at).map(|v| v as f64))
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

    /// 格子点の番号の範囲 lo〜hi（両端を含む）を塗らずに飛ばしてよいか: `full_only` なら全部中の区画の中、
    /// そうでなければ全部決まった区画の中
    fn skip(&mut self, lo: [usize; 3], hi: [usize; 3], full_only: bool) -> bool {
        if !full_only {
            return self.settled(lo, hi);
        }
        let (tlo, thi) = (lo.map(|v| v / TILE), hi.map(|v| v / TILE));
        for tl in tlo[2]..=thi[2] {
            for tj in tlo[1]..=thi[1] {
                for ti in tlo[0]..=thi[0] {
                    if !self.full([ti, tj, tl]) {
                        return false;
                    }
                }
            }
        }
        true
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

impl<'a> Painter<'a> {
    fn new(pts: &'a [[f64; 3]], k: usize, div: usize, dom: Domain) -> Painter<'a> {
        let n1 = div + 1;
        let diag = (0..3).map(|a| (dom.hi[a] - dom.lo[a]).powi(2)).sum::<f64>().sqrt();
        let stride: [usize; MAXK] = std::array::from_fn(|i| if i < k { n1.pow(i as u32) } else { 0 });
        let corner_off = std::array::from_fn(|mask| (0..k).filter(|&i| mask >> i & 1 == 1).map(|i| stride[i]).sum());
        Painter { pts, k, div, stride, corner_off, jump: 0.02 * diag }
    }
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

    /// 小箱の中の全部の標本の外接箱と、標本の間のふくらみの見積もり（向きごとの 1 目の辺の長さの最大の和の 1/4）。
    /// 定義されない点があれば None
    fn sample_box(&self, b: &Block) -> Option<([f64; 3], [f64; 3], f64)> {
        let k = self.k;
        let mut lo = [f64::INFINITY; 3];
        let mut hi = [f64::NEG_INFINITY; 3];
        let mut step = [0.0f64; MAXK];
        let mut s = b.lo.map(usize::from);
        loop {
            let at = self.index(s);
            let p = self.pts[at];
            if !finite3(p) {
                return None;
            }
            for a in 0..3 {
                lo[a] = lo[a].min(p[a]);
                hi[a] = hi[a].max(p[a]);
            }
            for i in 0..k {
                if s[i] < usize::from(b.hi[i]) {
                    let d = sub(self.pts[at + self.stride[i]], p);
                    step[i] = step[i].max(dot(d, d));
                }
            }
            let mut i = 0;
            while i < k {
                s[i] += 1;
                if s[i] <= usize::from(b.hi[i]) {
                    break;
                }
                s[i] = usize::from(b.lo[i]);
                i += 1;
            }
            if i >= k {
                break;
            }
        }
        // NaN の辺（となりが定義されない）は上で None になっている
        Some((lo, hi, step.iter().take(k).map(|v| v.sqrt()).sum::<f64>() / 4.0))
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

/// 2.5 の 2: 標本を塗って像の格子を作る。`m` は長い辺の目の数。
/// `fine`（後で縁を式の上へ寄せる）なら、塗る範囲が全部「中の点だけの区画」に入る小箱は塗らない（中・外が変わらず、
/// 変わるのは深さだけ。深さは帯の点を選ぶのに使うだけで、浅ければその点をいちばん近い点で確かめる）。
/// 粗い版は深さで縁の位置を決めるので、周りの区画まで中の「決まった区画」だけを飛ばす
fn splat(painter: &Painter, dom: Domain, m: usize, fine: bool) -> Splat {
    let (pts, k, div) = (painter.pts, painter.k, painter.div);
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

    // 格子点がちょうど 2 つの小箱の境の面に乗ったとき、どちらにも入らないことにならないよう、少しだけ広げる
    let eps = 1e-7 * h;
    let root = Block { lo: [0; MAXK], hi: std::array::from_fn(|i| if i < k { div as u16 } else { 0 }), e: 0.0 };
    // 媒介変数の箱の面に触れる小箱を先に塗り、中の小箱は後にする。像のどの点も、ふつうは箱の面の像に入る
    // （点の逆像の線は箱の面で終わる）ので、先に像のほとんどが中になり、後の中の小箱は決まった区画で飛ばせる
    let mut stack = vec![root];
    let mut deferred = Vec::new();
    let mut later = true;
    let on_face = |b: &Block| (0..k).any(|i| b.lo[i] == 0 || usize::from(b.hi[i]) == div);
    let mut cnt = [0usize; 8];
    let mut paint_ns = 0u128;
    let t_splat = std::time::Instant::now();
    loop {
        cnt[0] += 1;
        let Some(mut b) = stack.pop() else {
            if !later || deferred.is_empty() {
                break;
            }
            later = false;
            if std::env::var_os("GP_AC_PROF").is_some() { eprintln!("    face pass done {:.1} ms (paint {:.1})", t_splat.elapsed().as_secs_f64()*1e3, paint_ns as f64 * 1e-6); }
            std::mem::swap(&mut stack, &mut deferred);
            continue;
        };
        if later && !on_face(&b) {
            deferred.push(b);
            continue;
        }
        let leaf = painter.is_leaf(&b);
        if leaf { cnt[1] += 1; } else { cnt[2] += 1; }
        let Some(corner) = painter.corners(&b) else {
            if !leaf {
                split(&b, k, &mut stack);
            }
            continue;
        };
        // 大きい小箱: 角の外接箱が決まった区画の中なら、中の標本全部の外接箱を調べ、それも決まった区画の中なら
        // 中の小箱を全部飛ばす（分けてから 1 目ずつ確かめるより速い。決まった区画の中は、どう塗っても面が変わらない）
        if !leaf {
            let mut inside = |lo: &[[f64; 3]], pad: f64| corner_box(&grid, lo, pad).is_none_or(|(ilo, ihi)| tiles.skip(ilo, ihi, fine));
            if inside(&corner[..1 << k], eps) {
                if let Some((lo, hi, pad)) = painter.sample_box(&b) {
                    if inside(&[lo, hi], pad + eps) {
                        cnt[6] += 1;
                        continue;
                    }
                }
            }
        }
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
            if tiles.skip(ilo, ihi, fine) {
                cnt[3] += 1;
                continue;
            }
        } else {
            continue;
        }
        b.e = e;
        let Some(z) = painter.zono(&b, c, &g, eps) else { continue };
        let id = grid.blocks.len() as u32;
        grid.blocks.push(b);
        if leaf { cnt[4] += 1; } else { cnt[5] += 1; }
        let tq = std::time::Instant::now();
        cnt[7] += paint_inside(&mut grid, &mut tiles, &z, id);
        paint_ns += tq.elapsed().as_nanos();
    }
    if std::env::var_os("GP_AC_PROF2").is_some() && k == 4 {
        // 一時: 最後まで決まらない区画に触れる 1 目のセルの数（塗るしかないセルの数の下限）
        let mut need = 0usize;
        let mut face_need = 0usize;
        let n = div;
        for i4 in 0..n { for i3 in 0..n { for i2 in 0..n { for i1 in 0..n {
            let b = Block { lo: [i1 as u16, i2 as u16, i3 as u16, i4 as u16], hi: [i1 as u16 + 1, i2 as u16 + 1, i3 as u16 + 1, i4 as u16 + 1], e: 0.0 };
            let Some(corner) = painter.corners(&b) else { continue };
            let (_, g) = painter.fit(&corner);
            let pad = 2.0 * painter.corner_deviation(&corner, painter.fit(&corner).0, &g) + eps + (0..k).map(|i| dot(g[i], g[i]).sqrt()).sum::<f64>() / 8.0;
            if let Some((ilo, ihi)) = corner_box(&grid, &corner[..16], pad) {
                if !tiles.settled(ilo, ihi) { need += 1; if on_face(&b) { face_need += 1; } }
            }
        }}}}
        eprintln!("    splat: 塗るしかない 1 目 {need}（箱の面 {face_need}）");
    }
    if std::env::var_os("GP_AC_PROF").is_some() {
        eprintln!("    splat: 中ごと飛ばした {}", cnt[6]);
        eprintln!("    splat: 取り出し {} 1目 {} 大きい {} 飛ばした {} 塗った 1目 {} 大きい {} 格子 {:?} 塗る {:.1} ms 点 {}", cnt[0], cnt[1], cnt[2], cnt[3], cnt[4], cnt[5], grid.m, paint_ns as f64 * 1e-6, cnt[7]);
    }
    if !grid.phi.iter().any(|&v| v < 0.0) {
        return Splat::Flat;
    }
    let mut tq = std::time::Instant::now();
    painter.outside(&mut grid, eps);
    prof("    outside", &mut tq);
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
fn paint_inside(grid: &mut Grid, tiles: &mut Tiles, z: &Zono, id: u32) -> usize {
    let mut tested = 0usize;
    let h = grid.h;
    let mut ilo = [0usize; 3];
    let mut ihi = [0usize; 3];
    for a in 0..3 {
        let l = ((z.c[a] - z.ext[a] - grid.lo[a]) / h).ceil().max(0.0);
        let u = ((z.c[a] + z.ext[a] - grid.lo[a]) / h).floor().min(grid.m[a] as f64);
        if !(l <= u) {
            return tested;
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
    // いちばん薄い帯
    let thin = (0..nf).min_by(|&a, &b| z.b[a].total_cmp(&z.b[b])).unwrap_or(0);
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
            let (a0f, sf, bf) = (a0[thin], step[thin][0], z.b[thin]);
            for i in from.ceil() as usize..=to.floor() as usize {
                let old = grid.phi[row + i];
                // いちばん薄い帯だけで見た深さ（本当の深さ以上）より深く塗ってある点は、もう調べない
                // （塗る点の 9 割以上はここで終わる。4 次元の小箱は同じ所に何十回も重なって写るため）
                if old <= deepest || old <= -((bf - (a0f + i as f64 * sf).abs()) as f32) {
                    continue;
                }
                tested += 1;
                let mut s = f64::INFINITY;
                for f in 0..nf {
                    s = s.min(z.b[f] - (a0[f] + i as f64 * step[f][0]).abs());
                }
                if s > 0.0 {
                    let v = -s as f32;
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
    tested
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

/// 面の通る目（角の符号がそろわず、表示範囲に掛かる目）。番号は i + m₀ (j + m₁ l)
fn mixed_cells(g: &Grid, dom: Domain) -> Vec<bool> {
    let (m, h, lo) = (g.m, g.h, g.lo);
    // 行ごとに、4 本の角の列の「どれかが中」「全部が中」をまとめてから
    let mut mixed = vec![false; m[0] * m[1] * m[2]];
    let mut any = vec![false; m[0] + 1];
    let mut all = vec![false; m[0] + 1];
    let inside = |a: usize, c: usize| lo[a] + (c + 1) as f64 * h > dom.lo[a] && lo[a] + c as f64 * h < dom.hi[a];
    for l in 0..m[2] {
        for j in 0..m[1] {
            if !inside(1, j) || !inside(2, l) {
                continue;
            }
            let rows = [g.at(0, j, l), g.at(0, j + 1, l), g.at(0, j, l + 1), g.at(0, j + 1, l + 1)];
            for i in 0..=m[0] {
                let n = rows.iter().filter(|&&r| g.phi[r + i] < 0.0).count();
                any[i] = n > 0;
                all[i] = n == 4;
            }
            let row = m[0] * (j + m[1] * l);
            for i in 0..m[0] {
                mixed[row + i] = (any[i] || any[i + 1]) && !(all[i] && all[i + 1]) && inside(0, i);
            }
        }
    }
    mixed
}

/// φ の Surface Nets。交わる位置は φ の 1 次の補間、表示範囲の外の目は使わない。格子線は引かない（D10）。
/// 頂点ごとの格子の座標（目の単位。頂点の目は、その floor）も返す（[`place`] が使う）
fn nets(g: &Grid, dom: Domain) -> (Mesh, Vec<[f64; 3]>) {
    let (m, h, lo) = (g.m, g.h, g.lo);
    let at = |c: [usize; 3]| g.at(c[0], c[1], c[2]);
    // 角の符号がそろわない目だけを見る
    let mixed = mixed_cells(g, dom);
    let cell_ok = |c: [usize; 3]| mixed[c[0] + m[0] * (c[1] + m[1] * c[2])];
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
    // nets_on_grid は頂点を作るたびに pos を 1 回呼ぶので、呼ばれた順に格子の座標を覚える
    let grid_pos = std::cell::RefCell::new(Vec::new());
    let pos = |p: [f64; 3]| {
        grid_pos.borrow_mut().push(p);
        [lo[0] + p[0] * h, lo[1] + p[1] * h, lo[2] + p[2] * h]
    };
    let mut mesh = mesh::nets_on_grid(m, cell_ok, val, cross, pos);
    mesh.grid_coords = vec![mesh::NO_GRID; mesh.positions.len()];
    (mesh, grid_pos.into_inner())
}

// ---------------------------------------------------------------------------------------------
// 2.5 の 4・5: 縁を式の上へ（AC2）

/// いちばん近い点の距離がこれ（格子の 1 目 h に対して）以下なら、その点は像の上（中）とみなす（2.5 の 4 の τ）。
/// 計画の 10⁻⁶ h より大きいのは、たたみの近くで反復が 0 に届ききらない点を外と誤らないため（この幅の中・外の違いは
/// 頂点を式の上へ寄せる段で消える）
const TAU: f64 = 1e-4;
/// いちばん近い点の距離がこれ（h に対して）より大きければ局所解とみなして使わない（帯の点から像までは 1 目ほど）
const LOCAL: f64 = 2.0;
/// レーベンバーグ・マーカートの反復の上限
const LM_ITERS: usize = 20;
/// ヤコビ行列の前進差分の幅（媒介変数の範囲の幅に対して）
const DELTA: f64 = 1e-7;
/// 止める条件: 動ける向きの下る向き $J^\top r$ が $\lVert J\rVert\,\lVert r\rVert$ のこの割合より小さい
/// （r と像の接空間のなす角が 90° からこれだけ以内。法線の向きの誤差）
const STATIONARY: f64 = 1e-5;
/// 点ごとの出発点の数の上限
const MAX_STARTS: usize = 2;
/// 減衰 μ の始めの値（$J^\top J$ の対角の平均に対して。出発点は 1 目ほどの所なので小さく）
const MU0: f64 = 1e-4;

/// いちばん近い点: 媒介変数（[0, 1]^k にそろえた座標）、その像 q = G(p)、距離 |y − q|
#[derive(Clone, Copy, Debug)]
struct Near {
    u: [f64; MAXK],
    q: [f64; 3],
    dist: f64,
    /// q でのヤコビ行列（列 c は ∂G/∂u_c）
    jac: [[f64; 3]; MAXK],
}

/// 外の格子点のいちばん近い点 q と外向きの法線 n（Dual Contouring のヘルミートデータ）。u は q の媒介変数（次の出発点に使う）
#[derive(Clone, Copy, Debug)]
struct Herm {
    q: [f64; 3],
    n: [f64; 3],
    u: [f64; MAXK],
    /// q でのヤコビ行列（頂点を寄せるときの出発点に、計算し直さずに使う）
    jac: [[f64; 3]; MAXK],
}

/// 式 G = P∘F を、媒介変数の箱を [0, 1]^k にそろえた座標 u で計算する道具
struct Fitter<'a> {
    set: ProgramSet,
    k: usize,
    ranges: &'a [(f64, f64)],
    view: &'a View,
}

impl Fitter<'_> {
    /// u の列の G（3 次元。定義されない点・視点の後ろは NaN）を `out` に入れる
    fn eval(&self, us: &[[f64; MAXK]], out: &mut Vec<[f64; 3]>) {
        out.clear();
        let dims = self.set.len().max(1);
        let mut cols: Vec<Vec<f64>> = vec![Vec::with_capacity(CHUNK); self.k];
        let mut vals = Vec::with_capacity(CHUNK * dims);
        for chunk in us.chunks(CHUNK) {
            for (c, col) in cols.iter_mut().enumerate() {
                let (a, b) = self.ranges[c];
                col.clear();
                col.extend(chunk.iter().map(|u| a + (b - a) * u[c]));
            }
            let inputs: Vec<&[f64]> = cols.iter().map(|c| c.as_slice()).collect();
            vals.clear();
            self.set.eval_points(&inputs, chunk.len(), &mut vals);
            out.extend(vals.chunks_exact(dims).map(|p| self.view.apply(p)));
        }
    }

    /// 2.3 の最小化 $\min_{u \in [0,1]^k} \frac12\lVert G(u) - y\rVert^2$ を、点ごとの出発点から、点を全部まとめて進める
    /// （レーベンバーグ・マーカート。反復ごとに式を 1 回、点 × (1 + k) 個まとめて計算する。ヤコビ行列は前進差分）。
    /// 出発点のうち距離がいちばん小さい答え（出発点が無い・どれも計算できなければ None）。距離が `tol` 以下になったら止める
    fn nearest(&self, ys: &[[f64; 3]], seeds: &[Vec<Seed>], tol: f64) -> Vec<Option<Near>> {
        let k = self.k;
        let mut runs: Vec<Run> = Vec::new();
        for (y, list) in seeds.iter().enumerate() {
            for seed in list {
                let u = seed.u.map(|v| v.clamp(0.0, 1.0));
                let mut r = Run { y, u, g: [f64::NAN; 3], cost: f64::INFINITY, jac: [[0.0; 3]; MAXK], trial: u, pred: 0.0, mu: MU0, nu: 2.0, live: true };
                if let Some((g, jac)) = seed.known {
                    // 計算済みの出発点: 1 回目の計算を省いて、すぐ 1 歩目を決める
                    let res = sub(ys[y], g);
                    r.g = g;
                    r.cost = dot(res, res);
                    r.jac = jac;
                    r.live = r.cost.is_finite() && !(r.cost <= tol * tol || stationary(&jac, res, &u, k)) && r.advance(ys[y], k);
                }
                runs.push(r);
            }
        }
        // 前進差分の向き（上の端なら内側へ）
        let step = |t: f64| if t + DELTA <= 1.0 { DELTA } else { -DELTA };
        let mut us = Vec::new();
        let mut vals = Vec::new();
        let mut live: Vec<usize> = (0..runs.len()).collect();
        for _ in 0..=LM_ITERS {
            live.retain(|&i| runs[i].live);
            if live.is_empty() {
                break;
            }
            us.clear();
            for &i in &live {
                let t = runs[i].trial;
                us.push(t);
                for c in 0..k {
                    let mut v = t;
                    v[c] += step(t[c]);
                    us.push(v);
                }
            }
            self.eval(&us, &mut vals);
            for (slot, &i) in live.iter().enumerate() {
                let r = &mut runs[i];
                let at = slot * (k + 1);
                let g = vals[at];
                let y = ys[r.y];
                let res = sub(y, g);
                let cost = dot(res, res);
                let first = r.cost == f64::INFINITY;
                if cost < r.cost {
                    // 採る（NaN は採らない）。μ は、見込みどおりに減ったか（比 ρ）で決める（Nielsen）
                    if !first {
                        let rho = if r.pred > 0.0 { (r.cost - cost) / r.pred } else { 0.0 };
                        r.mu = (r.mu * (1.0 / 3.0f64).max(1.0 - (2.0 * rho - 1.0).powi(3))).max(1e-15);
                        r.nu = 2.0;
                    }
                    let mut jac = [[0.0; 3]; MAXK];
                    for (c, col) in jac.iter_mut().enumerate().take(k) {
                        let d = step(r.trial[c]);
                        let gc = vals[at + 1 + c];
                        let v = [(gc[0] - g[0]) / d, (gc[1] - g[1]) / d, (gc[2] - g[2]) / d];
                        // となりが計算できない向きには動かない
                        if finite3(v) {
                            *col = v;
                        }
                    }
                    let moved = (0..k).map(|c| (r.trial[c] - r.u[c]).abs()).fold(0.0, f64::max);
                    r.u = r.trial;
                    r.g = g;
                    r.cost = cost;
                    r.jac = jac;
                    if cost <= tol * tol || (!first && moved < 1e-12) || stationary(&r.jac, res, &r.u, k) {
                        r.live = false;
                        continue;
                    }
                } else {
                    // 出発点そのものが計算できない・μ が大きくなりすぎた（もう動けない）
                    r.mu *= r.nu;
                    r.nu *= 2.0;
                    if first || r.mu > 1e10 {
                        r.live = false;
                        continue;
                    }
                }
                r.live = r.advance(y, k);
            }
        }
        let mut out: Vec<Option<Near>> = vec![None; ys.len()];
        for r in &runs {
            if !r.cost.is_finite() {
                continue;
            }
            let dist = r.cost.sqrt();
            if out[r.y].is_none_or(|n| dist < n.dist) {
                out[r.y] = Some(Near { u: r.u, q: r.g, dist, jac: r.jac });
            }
        }
        out
    }
}

/// [`Fitter::nearest`] の出発点。`known` は、その点の像とヤコビ行列が計算済みなら (G, J)
#[derive(Clone, Copy, Debug)]
struct Seed {
    u: [f64; MAXK],
    known: Option<([f64; 3], [[f64; 3]; MAXK])>,
}

impl Seed {
    fn at(u: [f64; MAXK]) -> Seed {
        Seed { u, known: None }
    }
}

/// [`Fitter::nearest`] の 1 本の反復
struct Run {
    y: usize,
    /// 採った点・その像・距離の 2 乗・ヤコビ行列（列 c は ∂G/∂u_c）
    u: [f64; MAXK],
    g: [f64; 3],
    cost: f64,
    jac: [[f64; 3]; MAXK],
    /// 次に計算する点と、1 次式で見込んだ距離の 2 乗の減り
    trial: [f64; MAXK],
    pred: f64,
    /// 減衰 μ と、続けて退けたときに掛ける数 ν（Nielsen の決め方）
    mu: f64,
    nu: f64,
    live: bool,
}

impl Run {
    /// 採った点から次に計算する点を決める。もう動けなければ false
    fn advance(&mut self, y: [f64; 3], k: usize) -> bool {
        let res = sub(y, self.g);
        let d = lm_step(&self.jac, res, &self.u, (0.0, 1.0), k, self.mu);
        let trial: [f64; MAXK] = std::array::from_fn(|c| if c < k { (self.u[c] + d[c]).clamp(0.0, 1.0) } else { 0.0 });
        if (0..k).all(|c| (trial[c] - self.u[c]).abs() < 1e-13) {
            return false;
        }
        // 1 次式で見込む減り |r|² − |r − J δ|²（δ は箱に収めた後の歩幅）
        let mut jd = [0.0; 3];
        for c in 0..k {
            for a in 0..3 {
                jd[a] += self.jac[c][a] * (trial[c] - self.u[c]);
            }
        }
        let left = sub(res, jd);
        self.pred = self.cost - dot(left, left);
        self.trial = trial;
        true
    }
}

/// 端に張り付いて、下る向き（$J^\top r$ の成分 b）が外を向く成分か
fn pinned(u: f64, b: f64, (lo, hi): (f64, f64)) -> bool {
    (u <= lo && b < 0.0) || (u >= hi && b > 0.0)
}

/// 止まった点か: 動ける成分の $J^\top r$ が $\lVert J\rVert_F \lVert r\rVert$ の [`STATIONARY`] 倍以下（KKT の条件）
fn stationary(jac: &[[f64; 3]; MAXK], r: [f64; 3], u: &[f64; MAXK], k: usize) -> bool {
    let mut grad = 0.0;
    let mut norm = 0.0;
    for c in 0..k {
        let b = dot(jac[c], r);
        norm += dot(jac[c], jac[c]);
        if !pinned(u[c], b, (0.0, 1.0)) {
            grad += b * b;
        }
    }
    grad <= STATIONARY * STATIONARY * norm * dot(r, r)
}

/// レーベンバーグ・マーカートの 1 歩: $(J^\top J + \mu s I)\,\delta = J^\top r$（s は $J^\top J$ の対角の平均。
/// たたみの近くで $J$ の列が 0 に近づいても、その向きの歩幅が暴れないよう、対角ではなく一様に足す）。
/// 箱 [lo, hi] の端に張り付いて外を向く成分は 0 に固定して解き直す
fn lm_step(jac: &[[f64; 3]; MAXK], r: [f64; 3], u: &[f64; MAXK], bounds: (f64, f64), k: usize, mu: f64) -> [f64; MAXK] {
    let (lo, hi) = bounds;
    let mut a = [[0.0; MAXK]; MAXK];
    let mut b = [0.0; MAXK];
    for i in 0..k {
        b[i] = dot(jac[i], r);
        for j in 0..k {
            a[i][j] = dot(jac[i], jac[j]);
        }
    }
    let s = (0..k).map(|i| a[i][i]).sum::<f64>() / k as f64;
    let damp = mu * s + 1e-12 * s.max(1e-300);
    // 端で、下る向きが外を向く成分は固定
    let mut free: [bool; MAXK] = std::array::from_fn(|i| i < k && !pinned(u[i], b[i], bounds));
    let mut d = [0.0; MAXK];
    for _ in 0..=k {
        let mut idx = [0usize; MAXK];
        let mut n = 0;
        for i in (0..k).filter(|&i| free[i]) {
            idx[n] = i;
            n += 1;
        }
        let mut ra = [[0.0; MAXK]; MAXK];
        let mut rb = [0.0; MAXK];
        for p in 0..n {
            rb[p] = b[idx[p]];
            for q in 0..n {
                ra[p][q] = a[idx[p]][idx[q]];
            }
            ra[p][p] += damp;
        }
        d = [0.0; MAXK];
        if let Some(x) = solve_small(ra, rb, n) {
            for p in 0..n {
                d[idx[p]] = x[p];
            }
        }
        let mut changed = false;
        for &i in &idx[..n] {
            if (u[i] <= lo && d[i] < 0.0) || (u[i] >= hi && d[i] > 0.0) {
                free[i] = false;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    d
}

/// 小さな連立 1 次方程式 a x = b（n ≤ 4。部分ピボットのガウスの消去法）。解けなければ None
fn solve_small(mut a: [[f64; MAXK]; MAXK], mut b: [f64; MAXK], n: usize) -> Option<[f64; MAXK]> {
    for col in 0..n {
        let piv = (col..n).max_by(|&i, &j| a[i][col].abs().total_cmp(&a[j][col].abs()))?;
        if !(a[piv][col].abs() > 0.0) {
            return None;
        }
        a.swap(col, piv);
        b.swap(col, piv);
        for r in col + 1..n {
            let f = a[r][col] / a[col][col];
            for c in col..n {
                a[r][c] -= f * a[col][c];
            }
            b[r] -= f * b[col];
        }
    }
    let mut x = [0.0; MAXK];
    for r in (0..n).rev() {
        let s = b[r] - (r + 1..n).map(|c| a[r][c] * x[c]).sum::<f64>();
        x[r] = s / a[r][r];
    }
    x.iter().all(|v| v.is_finite()).then_some(x)
}

/// 出発点を並べて、ほぼ同じ所（どの向きも標本の 1 目の半分以内）の出発点を除き、先頭から `max` 個
fn distinct_starts(cand: impl IntoIterator<Item = [f64; MAXK]>, k: usize, div: usize, max: usize) -> Vec<[f64; MAXK]> {
    let near = 0.5 / div.max(1) as f64;
    let mut out: Vec<[f64; MAXK]> = Vec::with_capacity(max);
    for u in cand {
        if out.len() >= max {
            break;
        }
        if !out.iter().any(|v| (0..k).all(|c| (u[c] - v[c]).abs() <= near)) {
            out.push(u);
        }
    }
    out
}

/// 出発点を作るための、小箱の 1 次式（平行多面体の中心と生成ベクトル）。小箱の番号ごとに 1 回だけ作る
struct Models<'a> {
    painter: &'a Painter<'a>,
    blocks: &'a [Block],
    memo: HashMap<u32, Option<([f64; 3], [[f64; 3]; MAXK])>>,
}

impl Models<'_> {
    /// 小箱の 1 次式 $c + \sum_l \lambda_l g_l$（$\lambda \in [-\frac12, \frac12]^k$）で y にいちばん近い点を、
    /// 媒介変数（[0, 1]^k）に直したものと、1 次式での距離
    fn start(&mut self, id: u32, y: [f64; 3]) -> Option<([f64; MAXK], f64)> {
        let (c, g) = self.model(id)?;
        let (painter, blocks) = (self.painter, self.blocks);
        let k = painter.k;
        let model = |lam: &[f64; MAXK]| {
            let mut p = c;
            for (l, gl) in g.iter().enumerate().take(k) {
                for a in 0..3 {
                    p[a] += lam[l] * gl[a];
                }
            }
            p
        };
        // 凸な問題なので、端を固定しながらのガウス・ニュートンを数回
        let mut lam = [0.0; MAXK];
        for _ in 0..k + 2 {
            let d = lm_step(&g, sub(y, model(&lam)), &lam, (-0.5, 0.5), k, 1e-3);
            let next: [f64; MAXK] = std::array::from_fn(|l| if l < k { (lam[l] + d[l]).clamp(-0.5, 0.5) } else { 0.0 });
            let moved = (0..k).map(|l| (next[l] - lam[l]).abs()).fold(0.0, f64::max);
            lam = next;
            // 出発点なので、細かく解ききらなくてよい（続きはいちばん近い点の反復がする）
            if moved < 1e-6 {
                break;
            }
        }
        let p = model(&lam);
        let dist = dot(sub(y, p), sub(y, p)).sqrt();
        let b = blocks[id as usize];
        let div = painter.div as f64;
        let u = std::array::from_fn(|l| {
            if l < k {
                (f64::from(b.lo[l]) + (lam[l] + 0.5) * f64::from(b.hi[l] - b.lo[l])) / div
            } else {
                0.0
            }
        });
        dist.is_finite().then_some((u, dist))
    }

    /// 小箱の 1 次式（中心 c と生成ベクトル g。角が計算できない小箱は None）
    fn model(&mut self, id: u32) -> Option<([f64; 3], [[f64; 3]; MAXK])> {
        let (painter, blocks) = (self.painter, self.blocks);
        *self.memo.entry(id).or_insert_with(|| {
            let b = blocks[id as usize];
            painter.corners(&b).map(|corner| painter.fit(&corner))
        })
    }

    /// 格子点の出発点: その点ととなり（6 方向。無ければ周りの 26 点）を塗った小箱のうち、中心が y に近い
    /// [`MAX_STARTS`] + 1 個の 1 次式で、y に近いものから [`MAX_STARTS`] 個（ほぼ同じ所の出発点は 1 つにまとめる）
    fn starts_at(&mut self, g: &Grid, at: usize) -> Vec<Seed> {
        let y = g.point(at);
        let p = g.coords(at);
        let mut ids: Vec<u32> = Vec::new();
        let take = |ids: &mut Vec<u32>, q: [usize; 3]| {
            let id = g.cell[g.at(q[0], q[1], q[2])];
            if id != u32::MAX && !ids.contains(&id) {
                ids.push(id);
            }
        };
        take(&mut ids, p);
        for a in 0..3 {
            if p[a] > 0 {
                let mut q = p;
                q[a] -= 1;
                take(&mut ids, q);
            }
            if p[a] < g.m[a] {
                let mut q = p;
                q[a] += 1;
                take(&mut ids, q);
            }
        }
        if ids.is_empty() {
            for q in around(g, p) {
                take(&mut ids, q);
            }
        }
        if ids.len() > MAX_STARTS + 1 {
            let mut near: Vec<(u32, f64)> = ids
                .iter()
                .map(|&id| (id, self.model(id).map_or(f64::INFINITY, |(c, _)| dot(sub(y, c), sub(y, c)))))
                .collect();
            near.sort_by(|a, b| a.1.total_cmp(&b.1));
            ids = near.iter().take(MAX_STARTS + 1).map(|e| e.0).collect();
        }
        let mut cand: Vec<([f64; MAXK], f64)> = ids.iter().filter_map(|&id| self.start(id, y)).collect();
        cand.sort_by(|a, b| a.1.total_cmp(&b.1));
        distinct_starts(cand.into_iter().map(|c| c.0), self.painter.k, self.painter.div, MAX_STARTS)
            .into_iter()
            .map(Seed::at)
            .collect()
    }
}

/// 格子点 p の周り（3 × 3 × 3。格子の中だけ。p 自身も含む）
fn around(g: &Grid, p: [usize; 3]) -> impl Iterator<Item = [usize; 3]> + '_ {
    let range = move |a: usize| p[a].saturating_sub(1)..=(p[a] + 1).min(g.m[a]);
    range(2).flat_map(move |l| range(1).flat_map(move |j| range(0).map(move |i| [i, j, l])))
}

/// 格子点 p の 6 方向のとなり（格子の中だけ）
fn neighbors6(g: &Grid, at: usize) -> impl Iterator<Item = usize> + '_ {
    let p = g.coords(at);
    (0..6).filter_map(move |s| {
        let (a, up) = (s / 2, s % 2 == 1);
        let mut q = p;
        if up {
            if q[a] == g.m[a] {
                return None;
            }
            q[a] += 1;
        } else {
            if q[a] == 0 {
                return None;
            }
            q[a] -= 1;
        }
        Some(g.at(q[0], q[1], q[2]))
    })
}

/// いちばん近い点で決めた中・外（Some(true) = 像の上、Some(false) = 外、None = 局所解・計算できない。塗る段のまま）
fn verdict(nr: &Near, h: f64) -> Option<bool> {
    if nr.dist <= TAU * h {
        Some(true)
    } else if nr.dist <= LOCAL * h {
        Some(false)
    } else {
        None
    }
}

/// 2.5 の 4: 帯（面の通る目の角）の格子点を、いちばん近い点で確かめる。中で φ < −h/2 の点は確かなので見ない。
/// 距離が τ 以下なら中、より大きければ外で、外の点には [`Herm`] を残し、φ を距離にする。
/// 塗る段と中・外が食い違う点があれば、その周りの目の角を帯に足して 1 回だけやり直す。
/// 食い違いは、塗る段の外（中）から 6 方向にたどれるものだけを受け入れる（像の中に孤立した外の点 = 泡を作らない）
fn band(g: &mut Grid, painter: &Painter, fit: &Fitter, dom: Domain) -> HashMap<u32, Herm> {
    let h = g.h;
    let deep = (-0.5 * h) as f32;
    let mut seen = vec![false; g.phi.len()];
    let mut todo = Vec::new();
    let mixed = mixed_cells(g, dom);
    let m = g.m;
    for l in 0..m[2] {
        for j in 0..m[1] {
            for i in 0..m[0] {
                if !mixed[i + m[0] * (j + m[1] * l)] {
                    continue;
                }
                for mask in 0..8 {
                    let at = g.at(i + (mask & 1), j + (mask >> 1 & 1), l + (mask >> 2));
                    if !seen[at] {
                        seen[at] = true;
                        if !(g.phi[at] < deep) {
                            todo.push(at);
                        }
                    }
                }
            }
        }
    }
    let blocks = std::mem::take(&mut g.blocks);
    let mut models = Models { painter, blocks: &blocks, memo: HashMap::default() };
    let mut found: HashMap<usize, Near> = HashMap::default();
    probe(g, &mut models, fit, &todo, &mut found);
    // 食い違う点の周りを足して 1 回だけやり直す
    let mut more = Vec::new();
    for &at in &todo {
        let Some(v) = found.get(&at).and_then(|nr| verdict(nr, h)) else { continue };
        if v != (g.phi[at] < 0.0) {
            for q in around(g, g.coords(at)) {
                let b = g.at(q[0], q[1], q[2]);
                if !seen[b] {
                    seen[b] = true;
                    if !(g.phi[b] < deep) {
                        more.push(b);
                    }
                }
            }
        }
    }
    probe(g, &mut models, fit, &more, &mut found);
    g.blocks = blocks;
    let mut tp = std::time::Instant::now();
    let r = decide(g, &found);
    prof("    decide", &mut tp);
    r
}

/// 格子点ごとにいちばん近い点を求めて `found` に入れる
fn probe(g: &Grid, models: &mut Models, fit: &Fitter, pts: &[usize], found: &mut HashMap<usize, Near>) {
    if pts.is_empty() {
        return;
    }
    let mut tp = std::time::Instant::now();
    let ys: Vec<[f64; 3]> = pts.iter().map(|&at| g.point(at)).collect();
    let starts: Vec<Vec<Seed>> = pts.iter().map(|&at| models.starts_at(g, at)).collect();
    prof("    starts", &mut tp);
    let near = fit.nearest(&ys, &starts, TAU * g.h);
    prof("    nearest", &mut tp);
    for (&at, nr) in pts.iter().zip(near) {
        if let Some(nr) = nr {
            found.insert(at, nr);
        }
    }
    prof("    insert", &mut tp);
}

/// 候補 `cand` のうち、`seed` を満たす点から 6 方向にたどれるもの
fn reachable(g: &Grid, cand: &HashSet<usize>, seed: impl Fn(usize) -> bool) -> HashSet<usize> {
    let mut done = HashSet::default();
    let mut queue: Vec<usize> = cand.iter().copied().filter(|&at| neighbors6(g, at).any(&seed)).collect();
    done.extend(queue.iter().copied());
    while let Some(at) = queue.pop() {
        for b in neighbors6(g, at) {
            if cand.contains(&b) && done.insert(b) {
                queue.push(b);
            }
        }
    }
    done
}

/// 確かめた結果から φ を直し、外の点の [`Herm`] を作る
fn decide(g: &mut Grid, found: &HashMap<usize, Near>) -> HashMap<u32, Herm> {
    let h = g.h;
    let inside0: Vec<(usize, bool)> = found.keys().map(|&at| (at, g.phi[at] < 0.0)).collect();
    let was_inside = |at: usize| g.phi[at] < 0.0;
    let to_out: HashSet<usize> =
        inside0.iter().filter(|&&(at, inside)| inside && verdict(&found[&at], h) == Some(false)).map(|e| e.0).collect();
    let to_in: HashSet<usize> =
        inside0.iter().filter(|&&(at, inside)| !inside && verdict(&found[&at], h) == Some(true)).map(|e| e.0).collect();
    // 中→外は、外のまま残る点からたどれるものだけ。外→中は、中のまま残る点からたどれるものだけ
    let out = reachable(g, &to_out, |b| !was_inside(b) && !to_in.contains(&b));
    let inn = reachable(g, &to_in, |b| was_inside(b) && !out.contains(&b));
    let mut herm = HashMap::default();
    for &(at, inside) in &inside0 {
        let nr = found[&at];
        let outside = if inside { out.contains(&at) } else { !inn.contains(&at) };
        if inn.contains(&at) {
            g.phi[at] = (-TAU * h) as f32;
        } else if outside && verdict(&nr, h) == Some(false) {
            herm.insert(at as u32, Herm { q: nr.q, n: sub(g.point(at), nr.q).map(|v| v / nr.dist), u: nr.u, jac: nr.jac });
            g.phi[at] = nr.dist as f32;
        }
    }
    herm
}

/// 2.5 の 5: 頂点を置く。頂点の目の 8 つの角のうち、外で [`Herm`] のある角の接平面から QEF。
/// 向きが 2・3 つ（辺・角）なら QEF の点、1 つ（なめらかな所）なら頂点を平面に下ろした点を、外へ h/2 ずらして
/// いちばん近い点で式の上へ（辺・角も、曲がった辺では QEF の点が少し外れるので、同じく寄せる。辺・角の法線の扇の中から
/// 寄せるので、行き先は辺・角のまま）。目を 0.5 目広げた箱から出たら元の位置のまま。
/// 2 つの頂点が同じ位置になったら（角の点を 2 つの目が取り合ったとき）、点を含む目の頂点だけを動かす（重なった頂点は、
/// 三角形がつぶれて面が閉じなくなるため）
fn place(mesh: &mut Mesh, at: &[[f64; 3]], g: &Grid, herm: &HashMap<u32, Herm>, fit: &Fitter, div: usize) {
    let h = g.h;
    let k = fit.k;
    let count = at.len();
    // 頂点ごとの目
    let cells: Vec<[usize; 3]> = at.iter().map(|p| std::array::from_fn(|a| (p[a].floor().max(0.0) as usize).min(g.m[a] - 1))).collect();
    let near_cell = |x: [f64; 3], c: [usize; 3], margin: f64| {
        (0..3).all(|a| {
            let t = (x[a] - g.lo[a]) / h - c[a] as f64;
            t >= -margin && t <= 1.0 + margin
        })
    };
    // いちばん近い点をまとめて探す（頂点の番号・外へずらした点・出発点）
    let mut which: Vec<usize> = Vec::new();
    let mut ys = Vec::new();
    let mut starts = Vec::new();
    for v in 0..count {
        let c = cells[v];
        let mut planes: Vec<([f64; 3], [f64; 3])> = Vec::with_capacity(8);
        let mut us: Vec<&Herm> = Vec::with_capacity(8);
        for mask in 0..8 {
            let corner = g.at(c[0] + (mask & 1), c[1] + (mask >> 1 & 1), c[2] + (mask >> 2));
            if g.phi[corner] < 0.0 {
                continue;
            }
            if let Some(hm) = herm.get(&(corner as u32)) {
                planes.push((hm.q, hm.n));
                us.push(hm);
            }
        }
        if planes.is_empty() {
            continue;
        }
        let mut n = [0.0; 3];
        let mut mass = [0.0; 3];
        for (q, pn) in &planes {
            for a in 0..3 {
                n[a] += pn[a];
                mass[a] += q[a] / planes.len() as f64;
            }
        }
        let len = dot(n, n).sqrt();
        if !(len > 0.0) {
            continue;
        }
        let n = n.map(|v| v / len);
        let (x, rank) = mesh::crease::qef(&planes);
        let base = if rank >= 2 && near_cell(x, c, 0.5) {
            x
        } else {
            // なめらかな所（と、QEF の点が目から離れた辺・角）: 頂点を、角のいちばん近い点の重心を通る平面に下ろす
            let p = g.world(at[v]);
            let off = dot(n, sub(p, mass));
            std::array::from_fn(|a| p[a] - n[a] * off)
        };
        let y: [f64; 3] = std::array::from_fn(|a| base[a] + n[a] * 0.5 * h);
        // 出発点: 角のいちばん近い点のうち、置きたい点に近いもの
        us.sort_by(|a, b| dot(sub(a.q, base), sub(a.q, base)).total_cmp(&dot(sub(b.q, base), sub(b.q, base))));
        let near = 0.5 / div.max(1) as f64;
        let mut seeds: Vec<Seed> = Vec::with_capacity(MAX_STARTS);
        for hm in us {
            if seeds.len() >= MAX_STARTS {
                break;
            }
            if !seeds.iter().any(|s| (0..k).all(|c| (hm.u[c] - s.u[c]).abs() <= near)) {
                seeds.push(Seed { u: hm.u, known: Some((hm.q, hm.jac)) });
            }
        }
        which.push(v);
        ys.push(y);
        starts.push(seeds);
    }
    let mut target: Vec<Option<[f64; 3]>> = vec![None; count];
    for (&v, nr) in which.iter().zip(fit.nearest(&ys, &starts, 0.0)) {
        // ずらした点が像の中だった（へこんだ所）・遠すぎる答え・目から離れた答えは使わない
        if let Some(nr) = nr.filter(|nr| nr.dist > TAU * h && nr.dist <= LOCAL * h && near_cell(nr.q, cells[v], 0.5)) {
            target[v] = Some(nr.q);
        }
    }
    // 同じ位置（f32 でビットまで同じ）に置く頂点が 2 つ以上あれば、点を含む目の頂点（無ければ最初の頂点）だけを動かす
    let key = |p: [f64; 3]| p.map(|v| (v as f32).to_bits());
    let mut owner: HashMap<[u32; 3], usize> = HashMap::default();
    for v in 0..count {
        let Some(x) = target[v] else { continue };
        match owner.get(&key(x)) {
            None => {
                owner.insert(key(x), v);
            }
            Some(&w) => {
                if near_cell(x, cells[v], 0.0) && !near_cell(x, cells[w], 0.0) {
                    target[w] = None;
                    owner.insert(key(x), v);
                } else {
                    target[v] = None;
                }
            }
        }
    }
    for (v, t) in target.iter().enumerate() {
        if let Some(x) = t {
            for a in 0..3 {
                mesh.positions[3 * v + a] = x[a] as f32;
            }
        }
    }
    mesh::compute_normals(mesh);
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

    fn programs(srcs: &[&str]) -> Vec<Program> {
        let vars = ["t1", "t2", "t3", "t4"];
        srcs.iter().map(|s| Program::compile(&crate::parser::parse(s).unwrap(), &vars).unwrap()).collect()
    }

    /// いちばん近い点を 1 点だけ探す（出発点は {0.1, 0.5, 0.9}^4 の 81 個）。(q, n, 距離)
    fn nearest_one(progs: &[Program], ranges: &[(f64, f64)], y: [f64; 3]) -> ([f64; 3], [f64; 3], f64) {
        let view = View::identity(4);
        let fit = Fitter { set: ProgramSet::new(progs), k: 4, ranges, view: &view };
        let grid = [0.1, 0.5, 0.9];
        let starts: Vec<[f64; MAXK]> = (0..81).map(|i| [grid[i % 3], grid[i / 3 % 3], grid[i / 9 % 3], grid[i / 27]]).collect();
        let seeds: Vec<Seed> = starts.into_iter().map(Seed::at).collect();
        let nr = fit.nearest(&[y], &[seeds], 1e-12)[0].expect("いちばん近い点が無い");
        let n = if nr.dist > 0.0 { sub(y, nr.q).map(|v| v / nr.dist) } else { [0.0; 3] };
        (nr.q, n, nr.dist)
    }

    fn close3(a: [f64; 3], b: [f64; 3], tol: f64) -> bool {
        (0..3).all(|i| (a[i] - b[i]).abs() <= tol)
    }

    /// 位置・法線の許し（f32 の桁。止める条件 [`STATIONARY`] は法線の向きの誤差で、1e-9 ほどのずれは残る）
    const EPS: f64 = 1e-7;

    /// AC2 の単体のテスト: 正八胞体 xw = 0°（w の向きに写す）のいちばん近い点
    #[test]
    fn nearest_on_the_hypercube() {
        let progs = programs(&["t_1", "t_2", "t_3", "t_4"]);
        let ranges = [(-1.0, 1.0); 4];
        let (q, n, d) = nearest_one(&progs, &ranges, [2.0, 0.0, 0.0]);
        assert!(close3(q, [1.0, 0.0, 0.0], EPS) && close3(n, [1.0, 0.0, 0.0], EPS), "q = {q:?}, n = {n:?}");
        assert!((d - 1.0).abs() < EPS);
        // 像の中の点は距離 0
        let (_, _, d) = nearest_one(&progs, &ranges, [0.5, 0.5, 0.5]);
        assert!(d <= 1e-12, "距離 {d}");
        // 角の外: いちばん近い点は角、法線は対角線の向き
        let (q, n, _) = nearest_one(&progs, &ranges, [2.0, 2.0, 2.0]);
        let s = 1.0 / 3f64.sqrt();
        assert!(close3(q, [1.0; 3], EPS) && close3(n, [s; 3], EPS), "q = {q:?}, n = {n:?}");
    }

    /// AC2 の単体のテスト: デュオシリンダー（w の向きに写すと円柱 r ≤ 1, |z| ≤ 1）のいちばん近い点。
    /// 上の円板は、たたみ（t₂ = 0, 2π。媒介変数の箱の端でもある）と 2 次元の面の重なる所
    #[test]
    fn nearest_on_the_duocylinder() {
        let progs = programs(&["t_3*cos(t_1)", "t_3*sin(t_1)", "t_4*cos(t_2)", "t_4*sin(t_2)"]);
        let tau = 2.0 * std::f64::consts::PI;
        let ranges = [(0.0, tau), (0.0, tau), (0.0, 1.0), (0.0, 1.0)];
        let (q, n, _) = nearest_one(&progs, &ranges, [0.0, 0.0, 1.5]);
        assert!(close3(q, [0.0, 0.0, 1.0], EPS) && close3(n, [0.0, 0.0, 1.0], EPS), "q = {q:?}, n = {n:?}");
        let (q, n, _) = nearest_one(&progs, &ranges, [2.0, 0.0, 0.0]);
        assert!(close3(q, [1.0, 0.0, 0.0], EPS) && close3(n, [1.0, 0.0, 0.0], EPS), "q = {q:?}, n = {n:?}");
        // 下の円板（t₂ = π の、箱の中のたたみ）
        let (q, _, _) = nearest_one(&progs, &ranges, [0.3, 0.2, -1.2]);
        assert!(close3(q, [0.3, 0.2, -1.0], EPS), "q = {q:?}");
        // 中の点は距離 0
        let (_, _, d) = nearest_one(&progs, &ranges, [0.3, -0.4, 0.7]);
        assert!(d <= 1e-12, "距離 {d}");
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
