//! リーマン面のメッシュ（文書 1 `docs/plan-riemann-topology.md` の R2）。
//!
//! R0 の試作（`core/tests/riemann_prototype.rs`）の作り方を、R1 の値の集合（[`super::Branches`]）と R4 の方程式の根（[`super::Algebraic`]）に使えるようにしたもの（[`ValueSet`]）。
//! どの点にも「何枚目」という番号を付けず、となりどうしの値の集合を値の近さで対応させる（計画 2.2）:
//!
//! 1. 格子（1 辺 n マス）の点ごとに全部の枝を計算する（値の集合）。値が有限でない点は「穴」（頂点を置かない）
//! 2. 分岐点を探す: $\Delta = \prod_{i<j}(w_i - w_j)^2$ の零点。格子の点で「値の間隔の最小」が周りより小さい所から、
//!    $L = \Delta'/\Delta = \sum_{i<j} 2(w_i' - w_j')/(w_i - w_j)$ でニュートン法（$\Delta$ そのものは掛け算が多くあふれるので作らない）。
//!    重根（$e \ge 3$）は 1 次の収束に落ちるので、続けて 2 点の $1/L$ から重複度を見積もって速める（正則な式のとき）
//! 3. 分岐点を節点として入れる（計画 2.3）: 格子の頂点の $10^{-3}h$ 以内なら頂点を動かし、辺の近くなら辺を分け、
//!    それ以外は三角形を 3 つに分ける（R0 の SNAP）。分岐点を 2 つ含む三角形は、分岐点を結ぶ辺を二分する。
//!    分岐点の値は、周りの値の間隔との比でまとめる（R0）
//! 4. 三角形ごとに 3 頂点の値の集合を対応させる（R0 の貪欲法と「端」。互いに一番近い組でない組を含む三角形は描かない）
//! 5. 一周して戻らない三角形（と、枚数を打ち切っていない関数で互いに一番近くない組を含む三角形）は、
//!    最長辺の二分（Rivara。継ぎ目が合うように隣も分ける）で細かくする（6 回まで）。分岐点が三角形の中に残っていれば、
//!    その三角形の重心からもニュートン法で探して入れる
//! 6. 頂点 (節点, 値) ごとの点と、描く三角形
//!
//! 二分しても一周して戻らない、いちばん細かい三角形で、分岐点も見つからないもの（$\log(z - c)$ の $c$ がマスの内側にあるときなど、
//! 値が発散する所を囲む三角形）は「穴」に数える（描かない。説明の「描けなかった三角形」には入れない）。
//!
//! 2 つ以上の値が一緒に発散する極（$\sqrt{z^2-1}/(z-2)$ の 2）は、2 の前に探して周りの格子の点を穴にする（#256。R5 で直した。
//! 極がマスの内側にあると、値 $\pm A/(z-p)$ の向きが三角形の辺ごとに大きく回って、対応を黙って取り違えていた）。対応の関数は R3 と共通（[`super::follow`]）。

use super::follow::{finite, match_sets, min_gap, nearest, Match};
use super::{Slopes, ValueSet};
use num_complex::Complex64 as C;
use std::collections::HashMap;

/// 分岐点が格子の頂点・辺の上にあるとみなす近さ（格子の間隔との比。R0 の SNAP。分岐点の位置の誤差より十分大きく、h より十分小さく）
const SNAP: f64 = 1e-3;
/// 二分の回数の上限（計画 R2 の 3。`adaptive.rs` と同じ 6 回）
const MAX_LEVEL: u8 = 6;
/// 分岐点の数の上限（これより多ければ、見つかった順にここまで）
const MAX_BRANCH_POINTS: usize = 256;
/// ニュートン法を始める点の数の上限
const MAX_CANDIDATES: usize = 4096;
/// ニュートン法の回数の上限
const NEWTON_STEPS: usize = 120;
/// 枝の数の上限（[`super::MAX_BRANCHES`]）
const MAXB: usize = super::MAX_BRANCHES;
const NO: u32 = u32::MAX;

/// 節点の種類
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NodeKind {
    /// ふつうの点（値が全部ある）
    Regular,
    /// 分岐点（重なった値をまとめてある）
    Branch,
    /// 値が有限でない点（頂点を置かず、接する三角形を描かない）
    Hole,
}

/// 作ったメッシュの数
#[derive(Debug, Default, Clone)]
pub struct RiemannStats {
    /// 枝の数（格子の点の値の数）
    pub sheets: usize,
    /// 枚数を打ち切った関数か（[`ValueSet::truncated`]）
    pub truncated: bool,
    /// 一周して同じ値に戻らず描かなかった三角形（枚ごとに数える）。二分しても直らなかったもの
    pub contradictions: usize,
    /// 互いに一番近い組でない組を含み描かなかった三角形（枚数を打ち切った関数の「端」。誤りではない。R0）
    pub edges: usize,
    /// 枚数を打ち切っていない関数で、互いに一番近い組でない（あいまいな）まま残ったもの
    pub ambiguous: usize,
    /// 穴（値が有限でない点）に接して描かなかった三角形
    pub holes: usize,
    /// 二分しても一周して戻らず、分岐点も見つからなかったいちばん細かい三角形（値が発散する所とみなして描かない）
    pub singular: usize,
    /// 分岐点を 2 つ含んだまま残った三角形
    pub unsupported: usize,
    /// 二分で増えた節点の三角形の数
    pub refined: usize,
}

impl RiemannStats {
    /// 説明に出す「描けなかった三角形」の数（端と穴は出さない。R0 の気づき）
    pub fn failed(&self) -> usize {
        self.contradictions + self.ambiguous + self.unsupported
    }
}

/// リーマン面のメッシュ。頂点は (節点, その点の値) の組
#[derive(Debug, Default, Clone)]
pub struct RiemannMesh {
    /// 節点の位置 z（変数の 2 つの座標 = Re z, Im z）
    pub node_z: Vec<C>,
    pub kind: Vec<NodeKind>,
    /// 頂点ごとの値と節点
    pub w: Vec<C>,
    pub vnode: Vec<u32>,
    /// 描く三角形（頂点の番号を 3 つずつ。向きは z の平面で反時計回り）
    pub tris: Vec<u32>,
    /// 節点の三角形（対応を付ける前。分岐点の扇形・二分した三角形を含む）
    pub base: Vec<[u32; 3]>,
    /// 入れた分岐点（範囲の中）
    pub branch_points: Vec<C>,
    /// 格子の間隔（横と奥の小さいほう）
    pub h: f64,
    pub stats: RiemannStats,
}

fn key(a: u32, b: u32) -> (u32, u32) {
    if a < b {
        (a, b)
    } else {
        (b, a)
    }
}

/// 点 z から線分 a–b までの距離
fn seg_dist(z: C, a: C, b: C) -> f64 {
    let d = b - a;
    let l2 = d.norm_sqr();
    if l2 == 0.0 {
        return (z - a).norm();
    }
    let t = (((z - a) * d.conj()).re / l2).clamp(0.0, 1.0);
    (z - (a + d * t)).norm()
}

/// 三角形の対応の結果
#[derive(Clone, Copy, Default)]
struct TriRes {
    /// 描く三角形（[`Builder::sheet`] の範囲）
    start: u32,
    count: u32,
    /// 一周して戻らない枚の数
    contra: u16,
    /// 互いに一番近い組でない組を含む枚の数
    unclear: u16,
    /// 穴に接する
    hole: bool,
    /// 分岐点を 2 つ以上含む
    multi: bool,
    /// 分岐点を含む（扇形）
    fan: bool,
}

#[derive(Clone, Copy)]
struct Tri {
    v: [u32; 3],
    alive: bool,
    level: u8,
    res: TriRes,
}

/// 頂点 = (節点, 値の番号)
type Vtx = (u32, u16);

struct Builder<'a> {
    br: &'a dyn ValueSet,
    nb: usize,
    z: Vec<C>,
    kind: Vec<NodeKind>,
    /// 節点ごとの全部の枝の値（nb 個ずつ。分岐点もまとめる前の値）
    raw: Vec<C>,
    /// 分岐点の、まとめた値
    merged: HashMap<u32, Vec<C>>,
    tris: Vec<Tri>,
    /// 辺 → その辺を持つ生きている三角形（2 つまで。空きは NO）。辺を分けるときだけ作る
    edges: HashMap<(u32, u32), [u32; 2]>,
    linked: bool,
    /// 描く三角形（三角形ごとの結果 [`TriRes`] が範囲を持つ）
    sheet: Vec<[Vtx; 3]>,
    h: f64,
    dom: [(f64, f64); 2],
    /// 値の微分（[`ValueSet::slopes`]。作る前は None、中心差分なら Some(None)）
    derivs: Option<Option<Slopes<'a>>>,
    /// 先にまとめて計算した辺の中点の値
    prefetched: HashMap<(u32, u32), Vec<C>>,
    branch_points: Vec<C>,
    /// 2 つ以上の値が一緒に発散する極（#256）と、周りを穴にする半径
    poles: Vec<C>,
    pole_r: f64,
}

/// リーマン面のメッシュを作る（R2）。`dom` は 2 つの変数の範囲、`n` は格子の 1 辺のマス数、`refine` なら一周して戻らない三角形を二分する
/// （再生・ドラッグ中は false にして速さを優先する）
pub fn riemann_mesh(br: &dyn ValueSet, dom: [(f64, f64); 2], n: usize, refine: bool) -> Result<RiemannMesh, String> {
    if br.sheets() == 0 {
        return Err("内部エラー: 枝がありません".into());
    }
    if br.sheets() > MAXB {
        return Err(format!("枝が多すぎます（{MAXB} まで）"));
    }
    let [(x0, x1), (y0, y1)] = dom;
    if !(x1 > x0 && y1 > y0 && x0.is_finite() && y0.is_finite() && x1.is_finite() && y1.is_finite()) {
        return Err("内部エラー: 範囲が空です".into());
    }
    let n = n.clamp(2, 1000);
    let nb = br.sheets();
    let (hx, hy) = ((x1 - x0) / n as f64, (y1 - y0) / n as f64);
    let m = n + 1;
    let mut z = Vec::with_capacity(m * m);
    for j in 0..m {
        for i in 0..m {
            let x = if i == n { x1 } else { x0 + i as f64 * hx };
            let y = if j == n { y1 } else { y0 + j as f64 * hy };
            z.push(C::new(x, y));
        }
    }
    let xs: Vec<f64> = z.iter().map(|c| c.re).collect();
    let ys: Vec<f64> = z.iter().map(|c| c.im).collect();
    let raw = br.values(&xs, &ys);
    let kind = (0..z.len())
        .map(|p| if raw[p * nb..(p + 1) * nb].iter().all(|v| finite(*v)) { NodeKind::Regular } else { NodeKind::Hole })
        .collect();
    let mut tris = Vec::with_capacity(2 * n * n + 64);
    for j in 0..n {
        for i in 0..n {
            let a = (j * m + i) as u32;
            let (b, c) = (a + 1, a + m as u32);
            let d = c + 1;
            for v in [[a, b, d], [a, d, c]] {
                tris.push(Tri { v, alive: true, level: 0, res: TriRes::default() });
            }
        }
    }
    let mut bd = Builder {
        br,
        nb,
        z,
        kind,
        raw,
        merged: HashMap::new(),
        tris,
        edges: HashMap::new(),
        linked: false,
        sheet: Vec::new(),
        h: hx.min(hy),
        dom,
        derivs: None,
        prefetched: HashMap::new(),
        branch_points: Vec::new(),
        poles: Vec::new(),
        pole_r: 0.9 * hx.hypot(hy),
    };
    // 値が発散する点（方程式の最高次の係数が 0 の点。R4）を先に節点にする（値が有限でないので穴になる）
    // 2 つ以上の値に掛かる極（$\sqrt{z^2-1}/(z-2)$ の 2）の周りを穴にする（#256。極がマスの内側にあると対応を取り違えるため）
    let poles = bd.search_poles(n);
    bd.cut_poles(poles);
    for p in br.poles(dom, n) {
        bd.insert(p);
    }
    let found = bd.search(n);
    bd.insert_all(found);
    bd.match_all();
    // 一周して戻らない三角形の中に分岐点が残っていないか（格子で見つからなかった、近い 2 つの分岐点など）
    bd.late_branch_points();
    if refine {
        bd.refine_passes();
        bd.late_branch_points();
    }
    bd.split_by_monodromy();
    Ok(bd.finish(refine))
}

impl Builder<'_> {
    fn vals(&self, p: u32) -> &[C] {
        match self.merged.get(&p) {
            Some(v) => v,
            None => &self.raw[p as usize * self.nb..(p as usize + 1) * self.nb],
        }
    }

    fn raw_of(&self, p: u32) -> &[C] {
        &self.raw[p as usize * self.nb..(p as usize + 1) * self.nb]
    }

    fn eval_points(&self, zs: &[C]) -> Vec<C> {
        let xs: Vec<f64> = zs.iter().map(|c| c.re).collect();
        let ys: Vec<f64> = zs.iter().map(|c| c.im).collect();
        self.br.values(&xs, &ys)
    }

    /// 節点を足す（値を計算する。値が有限でなければ穴）
    fn add_node(&mut self, z: C, branch: bool, vals: Option<Vec<C>>) -> u32 {
        let v = vals.unwrap_or_else(|| self.eval_points(&[z]));
        let k = self.z.len() as u32;
        let ok = v.iter().all(|w| finite(*w)) && !self.near_pole(z);
        self.z.push(z);
        self.raw.extend_from_slice(&v);
        self.kind.push(match (ok, branch) {
            (false, _) => NodeKind::Hole,
            (true, true) => NodeKind::Branch,
            (true, false) => NodeKind::Regular,
        });
        k
    }

    // ---- 三角形と辺の表 ----

    fn link(&mut self) {
        if self.linked {
            return;
        }
        self.linked = true;
        let mut map: HashMap<(u32, u32), [u32; 2]> = HashMap::with_capacity(self.tris.len() * 3 / 2 + 16);
        for (t, tri) in self.tris.iter().enumerate().filter(|(_, t)| t.alive) {
            for k in 0..3 {
                let slot = map.entry(key(tri.v[k], tri.v[(k + 1) % 3])).or_insert([NO, NO]);
                if slot[0] == NO {
                    slot[0] = t as u32;
                } else {
                    slot[1] = t as u32;
                }
            }
        }
        self.edges = map;
    }

    fn add_tri(&mut self, v: [u32; 3], level: u8) -> u32 {
        let t = self.tris.len() as u32;
        self.tris.push(Tri { v, alive: true, level, res: TriRes::default() });
        if self.linked {
            for k in 0..3 {
                let slot = self.edges.entry(key(v[k], v[(k + 1) % 3])).or_insert([NO, NO]);
                if slot[0] == NO {
                    slot[0] = t;
                } else {
                    slot[1] = t;
                }
            }
        }
        t
    }

    fn kill(&mut self, t: u32) {
        let v = self.tris[t as usize].v;
        self.tris[t as usize].alive = false;
        if self.linked {
            for k in 0..3 {
                let e = key(v[k], v[(k + 1) % 3]);
                if let Some(slot) = self.edges.get_mut(&e) {
                    for s in slot.iter_mut() {
                        if *s == t {
                            *s = NO;
                        }
                    }
                    if *slot == [NO, NO] {
                        self.edges.remove(&e);
                    }
                }
            }
        }
    }

    /// 辺 a–b を持つ生きている三角形
    fn on_edge(&self, a: u32, b: u32) -> Vec<u32> {
        self.edges.get(&key(a, b)).map_or_else(Vec::new, |s| s.iter().copied().filter(|&t| t != NO && self.tris[t as usize].alive).collect())
    }

    /// 辺 a–b を点 `at`（無ければ中点）で分ける（辺を持つ三角形を全部 2 つずつに分けるので、継ぎ目が合う）。新しい節点
    fn split_edge(&mut self, a: u32, b: u32, at: Option<C>, branch: bool, level_inc: u8) -> u32 {
        self.link();
        let ts = self.on_edge(a, b);
        let z = at.unwrap_or_else(|| 0.5 * (self.z[a as usize] + self.z[b as usize]));
        let vals = if at.is_none() { self.prefetched.remove(&key(a, b)) } else { None };
        let mnode = self.add_node(z, branch, vals);
        for t in ts {
            let tri = self.tris[t as usize];
            let i = (0..3).find(|&i| key(tri.v[i], tri.v[(i + 1) % 3]) == key(a, b)).expect("辺");
            let (p, q, r) = (tri.v[i], tri.v[(i + 1) % 3], tri.v[(i + 2) % 3]);
            self.kill(t);
            let level = tri.level.saturating_add(level_inc);
            self.add_tri([p, mnode, r], level);
            self.add_tri([mnode, q, r], level);
        }
        mnode
    }

    /// 最長辺（長さが同じなら番号の小さい組）
    fn longest(&self, t: u32) -> (u32, u32) {
        let v = self.tris[t as usize].v;
        let mut best: Option<(f64, (u32, u32))> = None;
        for k in 0..3 {
            let e = key(v[k], v[(k + 1) % 3]);
            let l = (self.z[e.0 as usize] - self.z[e.1 as usize]).norm_sqr();
            let better = match best {
                None => true,
                Some((bl, be)) => l > bl * (1.0 + 1e-12) || (l >= bl * (1.0 - 1e-12) && e < be),
            };
            if better {
                best = Some((l, e));
            }
        }
        best.expect("辺").1
    }

    /// 三角形 t を最長辺で二分する（Rivara: 辺の向こうの三角形の最長辺が違えば、先に向こうを分ける）
    fn bisect(&mut self, t: u32, depth: usize) {
        let mut guard = 0;
        while self.tris[t as usize].alive && guard < 8 {
            guard += 1;
            let e = self.longest(t);
            let other = self.on_edge(e.0, e.1).into_iter().find(|&o| o != t);
            match other {
                Some(o) if self.longest(o) != e && depth < 32 => self.bisect(o, depth + 1),
                _ => {
                    self.split_edge(e.0, e.1, None, false, 1);
                    return;
                }
            }
        }
    }

    // ---- 値に掛かる極（#256） ----

    fn near_pole(&self, z: C) -> bool {
        self.poles.iter().any(|p| (p - z).norm() < self.pole_r)
    }

    /// 2 つ以上の値が一緒に発散する極を探す: 格子の点で値の大きさの最大 $\max_k |w_k|$ が周り 8 点以上の所から
    /// （正則な関数の大きさは内側で極大にならないので、極大は特異点の近く）、$1/w$ のニュートン法 $z + w/w'$ で詰める。
    /// 詰めた点で 2 つ以上の値が始めの $10^4$ 倍より大きい（か有限でない）ものだけ（1 つの値だけの極は対応を乱さない）
    fn search_poles(&mut self, n: usize) -> Vec<C> {
        let nb = self.nb;
        if nb < 2 {
            return Vec::new();
        }
        let m = n + 1;
        let size: Vec<f64> = (0..m * m)
            .map(|p| if self.kind[p] == NodeKind::Hole { f64::NAN } else { self.raw[p * nb..(p + 1) * nb].iter().map(|w| w.norm()).fold(0.0, f64::max) })
            .collect();
        let mut starts: Vec<(f64, C)> = Vec::new();
        for j in 0..m {
            for i in 0..m {
                let u = size[j * m + i];
                if !u.is_finite() || u == 0.0 {
                    continue;
                }
                let (mut lo, mut hi, mut count) = (f64::INFINITY, 0.0f64, 0);
                for dj in -1i64..=1 {
                    for di in -1i64..=1 {
                        let (ii, jj) = (i as i64 + di, j as i64 + dj);
                        if (di == 0 && dj == 0) || ii < 0 || jj < 0 || ii >= m as i64 || jj >= m as i64 {
                            continue;
                        }
                        let q = size[jj as usize * m + ii as usize];
                        if q.is_finite() {
                            lo = lo.min(q);
                            hi = hi.max(q);
                            count += 1;
                        }
                    }
                }
                if count > 0 && u >= hi && u > lo * (1.0 + 1e-6) {
                    starts.push((lo / u, self.z[j * m + i]));
                }
            }
        }
        if starts.is_empty() {
            return Vec::new();
        }
        if starts.len() > MAX_CANDIDATES {
            starts.sort_by(|a, b| a.0.total_cmp(&b.0));
            starts.truncate(MAX_CANDIDATES);
        }
        let reach = 2.5 * self.h;
        let h = self.h;
        // (z, 始めの点, 始めの大きさ, 0: 続ける・1: 見つかった・2: やめた, 最後の歩み)
        let mut walks: Vec<(C, C, f64, u8, f64)> = starts.iter().map(|&(_, z)| (z, z, f64::NAN, 0u8, f64::INFINITY)).collect();
        let mut found: Vec<C> = Vec::new();
        for _ in 0..NEWTON_STEPS {
            let act: Vec<usize> = (0..walks.len()).filter(|&k| walks[k].3 == 0).collect();
            if act.is_empty() {
                break;
            }
            let zs: Vec<C> = act.iter().map(|&k| walks[k].0).collect();
            let (vals, dx, dy) = self.values_and_derivs(&zs);
            for (r, &k) in act.iter().enumerate() {
                let w = &vals[r * nb..(r + 1) * nb];
                let wk = &mut walks[k];
                let u = w.iter().map(|v| v.norm()).fold(0.0, f64::max);
                if wk.2.is_nan() {
                    wk.2 = u;
                }
                // 2 つ以上の値が大きく育った（か有限でない）
                let big = w.iter().filter(|v| !finite(**v) || v.norm() > 1e4 * wk.2).count();
                if w.iter().any(|v| !finite(*v)) {
                    wk.3 = if big >= 2 { 1 } else { 2 };
                    continue;
                }
                let b = (0..nb).max_by(|&a, &c| w[a].norm().total_cmp(&w[c].norm())).expect("値");
                let (wx, wy, wb) = (dx[r * nb + b], dy[r * nb + b], w[b]);
                // w_x dx + w_y dy = w（1/w のニュートン法に w² を掛けた形。正則なら dx + i dy = w/w'）
                let det = wx.re * wy.im - wy.re * wx.im;
                if det == 0.0 || !det.is_finite() {
                    wk.3 = 2;
                    continue;
                }
                let step = C::new((wb.re * wy.im - wy.re * wb.im) / det, (wx.re * wb.im - wb.re * wx.im) / det);
                let next = wk.0 + step;
                if !finite(next) || (next - wk.1).norm() > reach {
                    wk.3 = 2;
                    continue;
                }
                wk.0 = next;
                wk.4 = step.norm();
                if step.norm() <= 1e-13 * (h + next.norm()) {
                    wk.3 = if big >= 2 { 1 } else { 2 };
                }
            }
        }
        // 最後の歩みが十分小さいもの（重い極は 1 次の収束）も、2 つ以上の値が育っていれば見つかったとする
        let late: Vec<usize> = (0..walks.len()).filter(|&k| walks[k].3 == 0 && walks[k].4 <= 1e-9 * h).collect();
        if !late.is_empty() {
            let zs: Vec<C> = late.iter().map(|&k| walks[k].0).collect();
            let vals = self.eval_points(&zs);
            for (r, &k) in late.iter().enumerate() {
                let w = &vals[r * nb..(r + 1) * nb];
                if w.iter().filter(|v| !finite(**v) || v.norm() > 1e4 * walks[k].2).count() >= 2 {
                    walks[k].3 = 1;
                }
            }
        }
        let [(x0, x1), (y0, y1)] = self.dom;
        let tol = self.pole_r;
        for wk in walks.iter().filter(|w| w.3 == 1) {
            let z = wk.0;
            if z.re < x0 - tol || z.re > x1 + tol || z.im < y0 - tol || z.im > y1 + tol {
                continue;
            }
            if found.iter().any(|b| (b - z).norm() <= 1e-7 * h) {
                continue;
            }
            found.push(z);
        }
        found
    }

    /// 極の周り（[`Builder::pole_r`]。マスの対角線の 0.9 倍）の格子の点を穴にする。穴に接する三角形は描かないので、
    /// 描く三角形の辺は極から対角線の 0.75 倍より離れ、辺が極から見て 70° ほどより大きく開かない（値 $\pm A/(z-p)$ の向きが逆にならない）
    fn cut_poles(&mut self, poles: Vec<C>) {
        if poles.is_empty() {
            return;
        }
        self.poles = poles;
        for p in 0..self.z.len() {
            if self.kind[p] != NodeKind::Hole && self.near_pole(self.z[p]) {
                self.kind[p] = NodeKind::Hole;
            }
        }
    }

    // ---- 分岐点 ----

    /// 枝の値と微分（x・y で）を点 zs でまとめて計算する。微分は値の集合の [`ValueSet::slopes`]
    /// （枝の式なら記号微分、方程式の根なら $-P_x/P_w$）、無ければ中心差分
    fn values_and_derivs(&mut self, zs: &[C]) -> (Vec<C>, Vec<C>, Vec<C>) {
        if self.derivs.is_none() {
            self.derivs = Some(self.br.slopes());
        }
        let xs: Vec<f64> = zs.iter().map(|c| c.re).collect();
        let ys: Vec<f64> = zs.iter().map(|c| c.im).collect();
        match self.derivs.as_ref().expect("微分") {
            Some(f) => f(&xs, &ys),
            None => {
                let vals = self.br.values(&xs, &ys);
                let e = 1e-7 * self.h.max(1e-300);
                let shifted = |dx: f64, dy: f64| {
                    let a: Vec<f64> = xs.iter().map(|x| x + dx).collect();
                    let b: Vec<f64> = ys.iter().map(|y| y + dy).collect();
                    self.br.values(&a, &b)
                };
                let (xp, xm, yp, ym) = (shifted(e, 0.0), shifted(-e, 0.0), shifted(0.0, e), shifted(0.0, -e));
                let d = |p: &[C], q: &[C]| p.iter().zip(q).map(|(a, b)| (a - b) / (2.0 * e)).collect::<Vec<C>>();
                (vals, d(&xp, &xm), d(&yp, &ym))
            }
        }
    }

    /// 格子の点で「値の間隔の最小」が周り 8 点より小さい所から、分岐点を探す
    fn search(&mut self, n: usize) -> Vec<C> {
        let nb = self.nb;
        if nb < 2 {
            return Vec::new();
        }
        let m = n + 1;
        let gap: Vec<f64> =
            (0..m * m).map(|p| if self.kind[p] == NodeKind::Hole { f64::NAN } else { min_gap(&self.raw[p * nb..(p + 1) * nb]) }).collect();
        let mut starts: Vec<(f64, C)> = Vec::new();
        for j in 0..m {
            for i in 0..m {
                let g = gap[j * m + i];
                if !g.is_finite() {
                    continue;
                }
                let (mut lo, mut hi, mut count) = (f64::INFINITY, 0.0f64, 0);
                for dj in -1i64..=1 {
                    for di in -1i64..=1 {
                        let (ii, jj) = (i as i64 + di, j as i64 + dj);
                        if (di == 0 && dj == 0) || ii < 0 || jj < 0 || ii >= m as i64 || jj >= m as i64 {
                            continue;
                        }
                        let q = gap[jj as usize * m + ii as usize];
                        if q.is_finite() {
                            lo = lo.min(q);
                            hi = hi.max(q);
                            count += 1;
                        }
                    }
                }
                // 周りより小さい（同じ値が並ぶ所は、周りに大きい値があるときだけ。log のように差が一定の所は選ばない）
                if count > 0 && (g == 0.0 || (g <= lo * (1.0 + 1e-12) && g < hi * (1.0 - 1e-6))) {
                    starts.push((g / hi.max(f64::MIN_POSITIVE), self.z[j * m + i]));
                }
            }
        }
        if starts.len() > MAX_CANDIDATES {
            starts.sort_by(|a, b| a.0.total_cmp(&b.0));
            starts.truncate(MAX_CANDIDATES);
        }
        let starts: Vec<C> = starts.into_iter().map(|(_, z)| z).collect();
        self.newton(&starts, 2.5 * self.h)
    }

    /// 点 `starts` からニュートン法で Δ の零点を探す（`reach` より遠くへ行ったらやめる）。見つかった点（範囲の中、重複を除く）
    fn newton(&mut self, starts: &[C], reach: f64) -> Vec<C> {
        #[derive(Clone, Copy)]
        struct Walk {
            z: C,
            start: C,
            /// 前の点と、そこでの 1/L（重複度の見積もり）
            prev: Option<(C, C)>,
            /// 0: 続ける, 1: 見つかった, 2: やめた
            state: u8,
            g0: f64,
            g: f64,
        }
        let nb = self.nb;
        let h = self.h;
        let mut walks: Vec<Walk> = starts.iter().map(|&z| Walk { z, start: z, prev: None, state: 0, g0: f64::NAN, g: f64::NAN }).collect();
        for _ in 0..NEWTON_STEPS {
            let act: Vec<usize> = (0..walks.len()).filter(|&k| walks[k].state == 0).collect();
            if act.is_empty() {
                break;
            }
            let zs: Vec<C> = act.iter().map(|&k| walks[k].z).collect();
            let (vals, dx, dy) = self.values_and_derivs(&zs);
            for (r, &k) in act.iter().enumerate() {
                let w = &vals[r * nb..(r + 1) * nb];
                let (wx, wy) = (&dx[r * nb..(r + 1) * nb], &dy[r * nb..(r + 1) * nb]);
                let wk = &mut walks[k];
                if !w.iter().all(|v| finite(*v)) {
                    wk.state = 2;
                    continue;
                }
                let g = min_gap(w);
                if wk.g0.is_nan() {
                    wk.g0 = g;
                }
                wk.g = g;
                if g == 0.0 {
                    wk.state = 1;
                    continue;
                }
                let (mut lx, mut ly) = (C::new(0.0, 0.0), C::new(0.0, 0.0));
                for i in 0..nb {
                    for j in i + 1..nb {
                        let d = w[i] - w[j];
                        lx += 2.0 * (wx[i] - wx[j]) / d;
                        ly += 2.0 * (wy[i] - wy[j]) / d;
                    }
                }
                if !finite(lx) || !finite(ly) || (lx.norm_sqr() == 0.0 && ly.norm_sqr() == 0.0) {
                    wk.state = 2;
                    continue;
                }
                // 正則（Δ が z = x + iy の関数）なら ∂/∂y = i ∂/∂x。複素数のニュートン法 z − 1/L（重根は重複度 m を見積もって z − m/L）
                let holo = (ly - C::i() * lx).norm() <= 1e-6 * lx.norm();
                let step = if holo {
                    let inv = 1.0 / lx;
                    let mut s = -inv;
                    if let Some((zp, ip)) = wk.prev {
                        let mm = (zp - wk.z) / (ip - inv);
                        let r = mm.re.round();
                        if r >= 2.0 && (mm - C::new(r, 0.0)).norm() < 0.2 {
                            s = -r * inv;
                        }
                    }
                    wk.prev = Some((wk.z, inv));
                    s
                } else {
                    // 2 つの実数の未知数 (dx, dy): 1 + Lx dx + Ly dy = 0
                    let det = lx.re * ly.im - ly.re * lx.im;
                    if det == 0.0 || !det.is_finite() {
                        wk.state = 2;
                        continue;
                    }
                    C::new((-ly.im) / det, lx.im / det)
                };
                let next = wk.z + step;
                if !finite(next) || (next - wk.start).norm() > reach {
                    wk.state = 2;
                    continue;
                }
                wk.z = next;
                if step.norm() <= 1e-13 * (h + next.norm()) {
                    wk.state = 1;
                }
            }
        }
        let [(x0, x1), (y0, y1)] = self.dom;
        let tol = SNAP * h;
        let mut out: Vec<C> = Vec::new();
        for wk in &walks {
            // 動きが十分小さくなるまで続かなかったものは、最後の歩みが h の 10⁻⁹ 以下なら見つかったとする
            let done = wk.state == 1 || (wk.state == 0 && wk.prev.is_some_and(|(zp, _)| (zp - wk.z).norm() <= 1e-9 * h));
            if !done {
                continue;
            }
            // 値が本当に重なる所か（始めた点より間隔が十分小さい）
            if !(wk.g <= 0.1 * wk.g0 || wk.g == 0.0) {
                continue;
            }
            let z = wk.z;
            if z.re < x0 - tol || z.re > x1 + tol || z.im < y0 - tol || z.im > y1 + tol {
                continue;
            }
            if out.iter().chain(&self.branch_points).any(|b| (b - z).norm() <= 1e-7 * h) {
                continue;
            }
            out.push(z);
        }
        out.sort_by(|a, b| a.re.total_cmp(&b.re).then(a.im.total_cmp(&b.im)));
        out
    }

    /// 分岐点を節点として入れ、分岐点どうしを結ぶ辺を分け、分岐点の値をまとめる
    fn insert_all(&mut self, found: Vec<C>) {
        let room = MAX_BRANCH_POINTS.saturating_sub(self.branch_points.len());
        let mut added = Vec::new();
        for b in found.into_iter().take(room) {
            if let Some(p) = self.insert(b) {
                added.push(p);
                self.branch_points.push(b);
            }
        }
        if added.is_empty() {
            return;
        }
        self.separate();
        self.merge_values();
    }

    /// 分岐点 b を節点にする（R0 の SNAP）。入れた節点（入れなければ None）
    fn insert(&mut self, b: C) -> Option<u32> {
        let tol = SNAP * self.h;
        // b を含む三角形（重心座標の最小が一番大きいもの）
        let mut best: Option<(f64, u32)> = None;
        for (t, tri) in self.tris.iter().enumerate().filter(|(_, t)| t.alive) {
            let [a, bb, c] = tri.v.map(|p| self.z[p as usize]);
            let (lo_x, hi_x) = (a.re.min(bb.re).min(c.re) - tol, a.re.max(bb.re).max(c.re) + tol);
            let (lo_y, hi_y) = (a.im.min(bb.im).min(c.im) - tol, a.im.max(bb.im).max(c.im) + tol);
            if b.re < lo_x || b.re > hi_x || b.im < lo_y || b.im > hi_y {
                continue;
            }
            let cross = |u: C, v: C| u.re * v.im - u.im * v.re;
            let area = cross(bb - a, c - a);
            if area == 0.0 {
                continue;
            }
            let l = [cross(bb - b, c - b) / area, cross(c - b, a - b) / area, cross(a - b, bb - b) / area];
            let lmin = l[0].min(l[1]).min(l[2]);
            if best.is_none_or(|(bl, _)| lmin > bl) {
                best = Some((lmin, t as u32));
            }
        }
        let (lmin, t) = best?;
        let v = self.tris[t as usize].v;
        // 三角形の外（範囲の外）で、辺からも遠い
        if lmin < 0.0 && (0..3).all(|k| seg_dist(b, self.z[v[k] as usize], self.z[v[(k + 1) % 3] as usize]) >= tol) {
            return None;
        }
        // 頂点の近く: 頂点を分岐点の位置へ動かす
        for &p in &v {
            if (self.z[p as usize] - b).norm() < tol {
                if self.kind[p as usize] != NodeKind::Regular {
                    return None;
                }
                let vals = self.eval_points(&[b]);
                if !vals.iter().all(|w| finite(*w)) {
                    // 値が発散する点（[`ValueSet::poles`]）: 頂点を動かして穴にする
                    self.z[p as usize] = b;
                    self.raw[p as usize * self.nb..(p as usize + 1) * self.nb].copy_from_slice(&vals);
                    self.kind[p as usize] = NodeKind::Hole;
                    return None;
                }
                self.z[p as usize] = b;
                self.raw[p as usize * self.nb..(p as usize + 1) * self.nb].copy_from_slice(&vals);
                self.kind[p as usize] = NodeKind::Branch;
                return Some(p);
            }
        }
        // 辺の近く: 辺を分ける（辺の両側の三角形が扇形になる）
        for k in 0..3 {
            let (a, c) = (v[k], v[(k + 1) % 3]);
            if seg_dist(b, self.z[a as usize], self.z[c as usize]) < tol {
                let p = self.split_edge(a, c, Some(b), true, 0);
                return (self.kind[p as usize] == NodeKind::Branch).then_some(p);
            }
        }
        // 三角形の中: 3 つに分ける
        let p = self.add_node(b, true, None);
        let level = self.tris[t as usize].level;
        self.kill(t);
        for k in 0..3 {
            self.add_tri([v[k], v[(k + 1) % 3], p], level);
        }
        (self.kind[p as usize] == NodeKind::Branch).then_some(p)
    }

    /// 分岐点を 2 つ含む三角形の、分岐点どうしを結ぶ辺を二分する（三角形に分岐点が 2 つあると対応が決まらない）
    fn separate(&mut self) {
        for _ in 0..12 {
            let mut todo: Vec<(u32, u32)> = Vec::new();
            for tri in self.tris.iter().filter(|t| t.alive) {
                for k in 0..3 {
                    let (a, b) = (tri.v[k], tri.v[(k + 1) % 3]);
                    if self.kind[a as usize] == NodeKind::Branch && self.kind[b as usize] == NodeKind::Branch {
                        todo.push(key(a, b));
                    }
                }
            }
            if todo.is_empty() {
                return;
            }
            todo.sort_unstable();
            todo.dedup();
            self.link();
            for (a, b) in todo {
                if !self.on_edge(a, b).is_empty() {
                    self.split_edge(a, b, None, false, 0);
                }
            }
        }
    }

    /// 分岐点の重なった値を 1 つにまとめる（計画 2.3）。許しは、周りの節点の「値の間隔の最小」の最小の 1/4
    /// （分岐点の位置の誤差 δ で値は δ^{1/e} に広がるが、周りの値の間隔は h^{1/e} ほど。R0 の Merge::Relative。
    /// 最小を使うのは、近くにもう 1 つ分岐点があるとき、その分岐点で重なる値の組をここでまとめないため）
    fn merge_values(&mut self) {
        let branch: Vec<u32> = (0..self.z.len() as u32).filter(|&p| self.kind[p as usize] == NodeKind::Branch && !self.merged.contains_key(&p)).collect();
        if branch.is_empty() {
            return;
        }
        let mut ring: HashMap<u32, Vec<u32>> = branch.iter().map(|&p| (p, Vec::new())).collect();
        for tri in self.tris.iter().filter(|t| t.alive) {
            for &p in &tri.v {
                if let Some(r) = ring.get_mut(&p) {
                    r.extend(tri.v.iter().copied().filter(|&q| q != p));
                }
            }
        }
        for p in branch {
            let tol = 0.25
                * ring[&p]
                    .iter()
                    .filter(|&&q| self.kind[q as usize] == NodeKind::Regular)
                    .map(|&q| min_gap(self.raw_of(q)))
                    .fold(f64::INFINITY, f64::min);
            let tol = if tol.is_finite() { tol } else { 0.0 };
            let mut groups: Vec<(C, usize)> = Vec::new();
            for &v in self.raw_of(p) {
                match groups.iter_mut().find(|(s, c)| (*s / *c as f64 - v).norm() <= tol) {
                    Some((s, c)) => {
                        *s += v;
                        *c += 1;
                    }
                    None => groups.push((v, 1)),
                }
            }
            self.merged.insert(p, groups.iter().map(|(s, c)| *s / *c as f64).collect());
        }
    }

    // ---- 対応 ----

    /// 値の集合の重心（枚数を打ち切っていない関数だけ。打ち切った関数は 0）。重心は値の対称な式なので一価で、
    /// 引いてから比べると、どの枝にも共通の一価の部分（$\sqrt z + 1/(z - 2)$ の極・$z^3 + \sqrt z$ の速く動く部分）が対応を乱さない。
    /// 打ち切った関数（$\log$）は窓がずれる所で重心が飛び、窓の中の値の並びは重心からどこでも同じなので引かない
    fn centroid(&self, p: u32) -> C {
        if self.br.truncated() || self.nb < 2 {
            return C::new(0.0, 0.0);
        }
        self.raw_of(p).iter().sum::<C>() / self.nb as f64
    }

    fn edge_match(&self, u: u32, v: u32) -> Match {
        let off = self.centroid(u) - self.centroid(v);
        if u < v {
            match_sets(self.vals(u), self.vals(v), off)
        } else {
            match_sets(self.vals(v), self.vals(u), -off).inverse(self.nb)
        }
    }

    /// 三角形 t の 3 頂点の値の集合を対応させ、描く三角形を [`Builder::sheet`] に足す（R0）
    fn match_tri(&mut self, t: u32) {
        let v = self.tris[t as usize].v;
        let ks = v.map(|p| self.kind[p as usize]);
        let mut res = TriRes { start: self.sheet.len() as u32, ..Default::default() };
        if ks.contains(&NodeKind::Hole) {
            res.hole = true;
            self.tris[t as usize].res = res;
            return;
        }
        let nb = self.nb;
        match ks.iter().filter(|k| **k == NodeKind::Branch).count() {
            0 => {
                let (m01, m12, m20) = (self.edge_match(v[0], v[1]), self.edge_match(v[1], v[2]), self.edge_match(v[2], v[0]));
                for k in 0..nb {
                    let k1 = m01.perm[k] as usize;
                    let k2 = m12.perm[k1] as usize;
                    if m20.perm[k2] as usize != k {
                        res.contra += 1;
                        continue;
                    }
                    if !(m01.clear[k] && m12.clear[k1] && m20.clear[k2]) {
                        res.unclear += 1;
                        continue;
                    }
                    self.sheet.push([(v[0], k as u16), (v[1], k1 as u16), (v[2], k2 as u16)]);
                }
            }
            1 => {
                // 分岐点を先頭に回す（巡回なので向きは変わらない）。分岐点以外の 2 頂点の対応を使い、
                // 分岐点の頂点は値が一番近い分岐点の値につなぐ（R0）
                res.fan = true;
                let r = ks.iter().position(|k| *k == NodeKind::Branch).expect("分岐点");
                let (b, u, w) = (v[r], v[(r + 1) % 3], v[(r + 2) % 3]);
                let m = self.edge_match(u, w);
                for k in 0..nb {
                    let l = m.perm[k] as usize;
                    if !m.clear[k] {
                        res.unclear += 1;
                        continue;
                    }
                    let bv = self.vals(b);
                    let cb = self.centroid(b);
                    let (bi, bj) = (nearest(bv, self.vals(u)[k] - self.centroid(u) + cb).0, nearest(bv, self.vals(w)[l] - self.centroid(w) + cb).0);
                    if bi != bj {
                        res.contra += 1;
                        continue;
                    }
                    self.sheet.push([(b, bi as u16), (u, k as u16), (w, l as u16)]);
                }
            }
            _ => res.multi = true,
        }
        res.count = self.sheet.len() as u32 - res.start;
        self.tris[t as usize].res = res;
    }

    fn match_all(&mut self) {
        self.sheet.clear();
        for t in 0..self.tris.len() as u32 {
            if self.tris[t as usize].alive {
                self.match_tri(t);
            }
        }
    }

    /// 二分する三角形か
    fn needs_refine(&self, t: &Tri) -> bool {
        let r = &t.res;
        !r.hole && (r.contra > 0 || r.multi || (r.unclear > 0 && !self.br.truncated()))
    }

    /// 一周して戻らない三角形（と、あいまいな三角形）を最長辺で二分する（6 回まで。足す三角形は最初の数の半分まで）
    fn refine_passes(&mut self) {
        let budget = self.tris.iter().filter(|t| t.alive).count() / 2 + 64;
        let mut added = 0usize;
        for _ in 0..MAX_LEVEL {
            let marked: Vec<u32> = (0..self.tris.len() as u32)
                .filter(|&t| {
                    let tri = &self.tris[t as usize];
                    tri.alive && tri.level < MAX_LEVEL && self.needs_refine(tri)
                })
                .collect();
            if marked.is_empty() || added >= budget {
                break;
            }
            self.link();
            // 最長辺の中点をまとめて計算しておく
            let mut mids: Vec<(u32, u32)> = marked.iter().map(|&t| self.longest(t)).collect();
            mids.sort_unstable();
            mids.dedup();
            let zs: Vec<C> = mids.iter().map(|&(a, b)| 0.5 * (self.z[a as usize] + self.z[b as usize])).collect();
            let vals = self.eval_points(&zs);
            for (k, e) in mids.into_iter().enumerate() {
                self.prefetched.insert(e, vals[k * self.nb..(k + 1) * self.nb].to_vec());
            }
            let before = self.tris.len();
            let alive_before = self.tris.iter().filter(|t| t.alive).count();
            for t in marked {
                if self.tris[t as usize].alive {
                    self.bisect(t, 0);
                }
            }
            self.prefetched.clear();
            for t in before as u32..self.tris.len() as u32 {
                if self.tris[t as usize].alive {
                    self.match_tri(t);
                }
            }
            added += self.tris.iter().filter(|t| t.alive).count() - alive_before;
        }
    }

    /// 一周して戻らない三角形（分岐点を含まないもの）の重心から分岐点を探し、見つかれば入れて対応を付け直す
    fn late_branch_points(&mut self) {
        if self.nb < 2 {
            return;
        }
        let starts: Vec<C> = self
            .tris
            .iter()
            .filter(|t| t.alive && t.res.contra > 0 && !t.res.fan && !t.res.hole)
            .map(|t| (self.z[t.v[0] as usize] + self.z[t.v[1] as usize] + self.z[t.v[2] as usize]) / 3.0)
            .take(MAX_CANDIDATES)
            .collect();
        if starts.is_empty() {
            return;
        }
        let found = self.newton(&starts, 2.5 * self.h);
        if found.is_empty() {
            return;
        }
        self.insert_all(found);
        self.match_all();
    }

    /// 分岐点の周りの扇形を一周して、値の入れ替え（置換）の巡回ごとに分岐点の頂点を分ける。
    /// 値が重なっても入れ替わらない所（$z\sqrt{z-1}$ の 0・$\sqrt{z^2}$ の 0 のように、枝が交わるだけの所）は、
    /// 値の近さでまとめると 2 枚がその頂点でつままれる。巡回 1 つが 1 つの頂点（長さが分岐指数）なら、つままない。
    /// 一周できない分岐点（範囲の縁の上・穴やあいまいな組や一周して戻らない組のある扇形）は、今のまま（値の近さでまとめたもの）
    fn split_by_monodromy(&mut self) {
        let nb = self.nb;
        if nb < 2 {
            return;
        }
        let mut around: HashMap<u32, Vec<u32>> = HashMap::new();
        for (t, tri) in self.tris.iter().enumerate().filter(|(_, t)| t.alive) {
            for &p in &tri.v {
                if self.kind[p as usize] == NodeKind::Branch {
                    around.entry(p).or_default().push(t as u32);
                }
            }
        }
        let mut points: Vec<u32> = around.keys().copied().collect();
        points.sort_unstable();
        for b in points {
            // 扇形 (b, u, w)（b を先頭に回した反時計回り）の u → (w, 三角形)
            let mut next: HashMap<u32, (u32, u32)> = HashMap::new();
            let mut ok = true;
            for &t in &around[&b] {
                let tri = &self.tris[t as usize];
                let r = &tri.res;
                // 一周して戻らない扇形（中にもう 1 つ分岐点が残っているかもしれない）も、数を隠さないよう今のまま
                if r.hole || r.multi || r.unclear > 0 || r.contra > 0 || !r.fan {
                    ok = false;
                    break;
                }
                let i = tri.v.iter().position(|&p| p == b).expect("分岐点");
                if next.insert(tri.v[(i + 1) % 3], (tri.v[(i + 2) % 3], t)).is_some() {
                    ok = false;
                    break;
                }
            }
            if !ok || next.is_empty() {
                continue;
            }
            let start = *next.keys().min().expect("扇形");
            let mut order: Vec<(u32, u32, u32)> = Vec::with_capacity(next.len());
            let mut u = start;
            loop {
                let Some(&(w, t)) = next.get(&u) else {
                    ok = false;
                    break;
                };
                order.push((u, w, t));
                u = w;
                if u == start || order.len() > next.len() {
                    break;
                }
            }
            if !ok || u != start || order.len() != next.len() {
                continue;
            }
            // 一周しながら、始めの頂点の値の番号（印）を運ぶ。lab[k] = 今の頂点の値 k の印
            let mut lab: Vec<u8> = (0..nb as u8).collect();
            let mut steps: Vec<(Match, Vec<u8>)> = Vec::with_capacity(order.len());
            for &(u, w, _) in &order {
                let m = self.edge_match(u, w);
                let mut moved = vec![0u8; nb];
                for k in 0..nb {
                    moved[m.perm[k] as usize] = lab[k];
                }
                steps.push((m, std::mem::replace(&mut lab, moved)));
            }
            // 一周した後の置換: 印 L は値の番号 sigma[L] に移った。巡回ごとに 1 つの頂点
            let mut sigma = vec![0usize; nb];
            for k in 0..nb {
                sigma[lab[k] as usize] = k;
            }
            let mut group = vec![usize::MAX; nb];
            let mut count = 0;
            for l in 0..nb {
                if group[l] == usize::MAX {
                    let mut x = l;
                    while group[x] == usize::MAX {
                        group[x] = count;
                        x = sigma[x];
                    }
                    count += 1;
                }
            }
            // 頂点の値: 巡回の最初の印の、始めの頂点での値に一番近い、まとめた値（重心をそろえて比べる）
            let near = self.vals(b).to_vec();
            let shift = self.centroid(b) - self.centroid(start);
            let mut values = vec![C::new(0.0, 0.0); count];
            let mut seen = vec![false; count];
            for l in 0..nb {
                if !seen[group[l]] {
                    seen[group[l]] = true;
                    values[group[l]] = near[nearest(&near, self.vals(start)[l] + shift).0];
                }
            }
            self.merged.insert(b, values);
            for (&(u, w, t), (m, lab_u)) in order.iter().zip(&steps) {
                let first = self.sheet.len() as u32;
                for k in 0..nb {
                    self.sheet.push([(b, group[lab_u[k] as usize] as u16), (u, k as u16), (w, m.perm[k] as u16)]);
                }
                let r = &mut self.tris[t as usize].res;
                r.start = first;
                r.count = nb as u32;
                r.contra = 0;
            }
        }
    }

    fn finish(self, refined: bool) -> RiemannMesh {
        let nodes = self.z.len();
        let mut first = vec![NO; nodes];
        let mut w = Vec::with_capacity(nodes * self.nb);
        let mut vnode = Vec::with_capacity(nodes * self.nb);
        for p in 0..nodes as u32 {
            if self.kind[p as usize] == NodeKind::Hole {
                continue;
            }
            first[p as usize] = w.len() as u32;
            let vals = self.vals(p);
            w.extend_from_slice(vals);
            vnode.extend(std::iter::repeat_n(p, vals.len()));
        }
        let mut stats = RiemannStats { sheets: self.nb, truncated: self.br.truncated(), ..Default::default() };
        let mut tris = Vec::with_capacity(self.sheet.len() * 3);
        let mut base = Vec::new();
        let initial = self.tris.iter().take_while(|t| t.level == 0).count();
        for tri in self.tris.iter().filter(|t| t.alive) {
            base.push(tri.v);
            let r = &tri.res;
            for s in &self.sheet[r.start as usize..(r.start + r.count) as usize] {
                tris.extend(s.map(|(p, k)| first[p as usize] + k as u32));
            }
            if r.hole {
                stats.holes += self.nb;
            }
            if r.multi {
                stats.unsupported += self.nb;
            }
            // 二分しきっても一周して戻らない、分岐点を含まない小さな三角形: 値が発散する所（log の原点など）とみなす
            if refined && r.contra > 0 && tri.level >= MAX_LEVEL && !r.fan {
                stats.singular += r.contra as usize;
            } else {
                stats.contradictions += r.contra as usize;
            }
            if self.br.truncated() {
                stats.edges += r.unclear as usize;
            } else {
                stats.ambiguous += r.unclear as usize;
            }
        }
        stats.refined = base.len().saturating_sub(initial);
        RiemannMesh { node_z: self.z, kind: self.kind, w, vnode, tris, base, branch_points: self.branch_points, h: self.h, stats }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::branch::enumerate;
    use crate::eval::Params;
    use crate::parser::{parse, Expr};

    fn in_z(src: &str) -> Expr {
        let z = parse("(x + i*y)").unwrap();
        parse(src).unwrap().substitute(&|n| (n == "z").then(|| z.clone()))
    }

    fn mesh(src: &str, n: usize) -> RiemannMesh {
        let dom = [(-3.0, 3.0), (-3.0, 3.0)];
        let br = enumerate(&in_z(src), &["x", "y"], &Params::new(), 3, &dom).unwrap();
        riemann_mesh(&br, dom, n, true).unwrap()
    }

    #[test]
    fn matching_fast_path_agrees_with_greedy() {
        let p = [C::new(0.0, 0.0), C::new(1.0, 0.0), C::new(5.0, 1.0)];
        let q = [C::new(5.1, 1.0), C::new(0.1, 0.0), C::new(0.9, 0.1)];
        let m = match_sets(&p, &q, C::new(0.0, 0.0));
        assert_eq!(&m.perm[..3], &[1, 2, 0]);
        assert!(m.clear[..3].iter().all(|&c| c));
        // 互いに一番近くない組は clear でない（打ち切った log の端）
        let p = [C::new(0.0, -1.0), C::new(0.0, 1.0), C::new(0.0, 3.0)];
        let q = [C::new(0.0, -3.0), C::new(0.0, -1.0), C::new(0.0, 1.0)];
        let m = match_sets(&p, &q, C::new(0.0, 0.0));
        assert_eq!(&m.perm[..3], &[1, 2, 0]);
        assert_eq!(&m.clear[..3], &[true, true, false]);
    }

    #[test]
    fn finds_branch_points_of_sqrt() {
        let r = mesh("sqrt(z*(z - 1))", 64);
        assert_eq!(r.branch_points.len(), 2, "{:?}", r.branch_points);
        assert!(r.branch_points.iter().any(|b| b.norm() < 1e-9));
        assert!(r.branch_points.iter().any(|b| (b - 1.0).norm() < 1e-9));
        assert_eq!(r.stats.failed(), 0, "{:?}", r.stats);
    }

    #[test]
    fn single_valued_is_one_sheet_without_branch_points() {
        let r = mesh("z^2 + 1", 16);
        assert!(r.branch_points.is_empty());
        assert_eq!(r.tris.len() / 3, 2 * 16 * 16);
    }
}
