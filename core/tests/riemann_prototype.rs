//! リーマン面の試作と測定（文書 1 `docs/plan-riemann-topology.md` の R0）。
//!
//! 計画 2.2 の作り方（格子の点ごとに多価関数の値を**全部**求め、三角形ごとに 3 頂点の値の集合を「一番近いものどうし」で
//! 対応させる。枝の切れ目という考えを使わない）が破綻しないかを、画面に出す前に Rust だけで確かめる。
//! 試作のコードはこのファイルの中だけにある（`core/src/` は触らない。採用するなら R1・R2 で `core/src/branch.rs` に移す）。
//!
//! 関数（値の集合は手で書く。R0 の 1）:
//! - $\sqrt z \to \{\pm\sqrt z\}$（分岐点 0、$e = 2$。0 は格子の頂点）
//! - $\log z \to \{\operatorname{Log} z + 2\pi i k \mid k = -1, 0, 1\}$（原点は値が発散するので「穴」にして頂点を置かない）
//! - $\sqrt[3]{z^3 - 1} \to \{\omega^j \cdot \text{主値}\}$（分岐点 $1, \omega, \omega^2$、各 $e = 3$。1 は格子の頂点、
//!   $\omega, \omega^2$ は縦の格子の線 $x = -1/2$ の上）
//! - おまけ: $\sqrt{z - c}$（分岐点がマスの内側にある場合。上の 3 つには無い）
//!
//! 測るもの（R0 の 3）: 飛び（描いた三角形の 3 頂点の値の差の最大）、$\chi$ と縁（U0 の `topology::measure`）、
//! 頂点の周り（リンク）が 1 つの輪か道か（つまんだ頂点が無いか。分岐点では周りの三角形の数から分岐指数）、時間。
//!
//! 表を出すには: `cargo test --release --test riemann_prototype -- --nocapture --test-threads=1`
//! （時間の上限も見るなら `--features timing` を足す）

use graph_core::topology::{measure, Component};
use num_complex::Complex64 as C;
use std::f64::consts::{PI, TAU};
use std::time::Instant;

/// 表示範囲 $[-2, 2]^2$
const LO: f64 = -2.0;
const HI: f64 = 2.0;
/// 「遠く」の三角形: どの頂点も分岐点・穴から RHO 以上離れている
const RHO: f64 = 0.25;
/// 分岐点が格子の頂点・格子の線の上にあるとみなす近さ（格子の間隔との比）。分岐点の位置の誤差（R2 のニュートン法で
/// 10⁻⁸ ほど。`branch_point_errors`）より十分大きく、h より十分小さくする。1e-9 にすると、本当は格子の頂点
/// （$z = 1$）や線（$x = -1/2$）の上にある分岐点が 10⁻⁸ ずれただけで「マスの内側」になり、その頂点（値がすべて 0）や
/// 分岐点のすぐ脇を通る辺の対応が決まらなくなった
const SNAP: f64 = 1e-3;
const MAX_SHEETS: usize = 4;
const SIDES: [usize; 3] = [64, 128, 256];

// ---- 多価関数（値の集合を手で書く） ----

#[derive(Clone, Copy)]
struct Special {
    z: C,
    /// 値が発散する所（log の原点）。頂点を置かず、接する三角形を描かない
    hole: bool,
}

struct Func {
    name: &'static str,
    sheets: usize,
    /// 値の集合（sheets 個）を out に入れる
    values: fn(C, &mut [C]),
    /// 導関数（どの枝も同じ式。z と、その枝の値 w から）
    deriv: fn(C, C) -> C,
    /// 分岐点・穴（位置は手で与える。R0 の 2）
    special: Vec<Special>,
    /// 分岐点の分岐指数（飛びを $h^{1/e}$ と比べる。log は 0）
    ram: usize,
    chi: i64,
    boundaries: usize,
}

fn omega() -> C {
    C::new(-0.5, 3f64.sqrt() / 2.0)
}

fn sqrt_values(z: C, out: &mut [C]) {
    let w = z.sqrt();
    out[0] = w;
    out[1] = -w;
}

fn sqrt_deriv(_z: C, w: C) -> C {
    0.5 / w
}

fn log_values(z: C, out: &mut [C]) {
    let l = z.ln();
    for (k, o) in out.iter_mut().enumerate() {
        *o = l + C::new(0.0, TAU * (k as f64 - 1.0));
    }
}

fn log_deriv(z: C, _w: C) -> C {
    1.0 / z
}

fn cbrt_values(z: C, out: &mut [C]) {
    let p = (z * z * z - 1.0).cbrt();
    let om = omega();
    out[0] = p;
    out[1] = p * om;
    out[2] = p * om * om;
}

/// $w^3 = z^3 - 1$ から $3w^2 w' = 3z^2$
fn cbrt_deriv(z: C, w: C) -> C {
    z * z / (w * w)
}

/// おまけの分岐点（マスの内側。どの格子でも格子の線から離れている）
const SHIFT: C = C::new(0.123, 0.456);

fn shifted_values(z: C, out: &mut [C]) {
    sqrt_values(z - SHIFT, out);
}

fn sqrt_z() -> Func {
    let special = vec![Special { z: C::new(0.0, 0.0), hole: false }];
    // 2 枚、分岐点 1 つ（e = 2）: χ = 2 − 1 = 1。外周を 1 周すると 2 枚が入れ替わるので縁は 1 本
    Func { name: "√z", sheets: 2, values: sqrt_values, deriv: sqrt_deriv, special, ram: 2, chi: 1, boundaries: 1 }
}

fn log_z() -> Func {
    let special = vec![Special { z: C::new(0.0, 0.0), hole: true }];
    // 穴の開いた正方形（円環）の上の 3 枚を、負の実軸で k → k+1 とつなぎ、上と下の端は開いたまま: 円板 1 枚（χ = 1、縁 1 本）
    Func { name: "log z", sheets: 3, values: log_values, deriv: log_deriv, special, ram: 0, chi: 1, boundaries: 1 }
}

fn cbrt_cubic() -> Func {
    let om = omega();
    let special = [C::new(1.0, 0.0), om, om * om].map(|z| Special { z, hole: false }).to_vec();
    // 3 枚、分岐点 3 つ（各 e = 3）: χ = 3 − 3·2 = −3。無限遠では w ≈ z で分岐しないので、外周の縁は 3 本
    Func { name: "∛(z³−1)", sheets: 3, values: cbrt_values, deriv: cbrt_deriv, special, ram: 3, chi: -3, boundaries: 3 }
}

fn sqrt_shifted() -> Func {
    let special = vec![Special { z: SHIFT, hole: false }];
    Func { name: "√(z−c)", sheets: 2, values: shifted_values, deriv: sqrt_deriv, special, ram: 2, chi: 1, boundaries: 1 }
}

// ---- 値の集合の対応 ----

/// 2 つの値の集合 p・q の対応。`perm[k]` = p[k] に対応する q の番号。
/// `clear[k]` = その組が互いに一番近い（p[k] から見て q[perm[k]] が、q[perm[k]] から見て p[k] が、ほかより真に近い）
#[derive(Clone, Copy)]
struct Match {
    perm: [u8; MAX_SHEETS],
    clear: [bool; MAX_SHEETS],
}

impl Match {
    fn inverse(&self, n: usize) -> Match {
        let mut m = Match { perm: [0; MAX_SHEETS], clear: [false; MAX_SHEETS] };
        for k in 0..n {
            let l = self.perm[k] as usize;
            m.perm[l] = k as u8;
            m.clear[l] = self.clear[k];
        }
        m
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Matcher {
    /// 計画の `match_sets`: 全部の並べ方から差の絶対値の和が最小のもの。一周の矛盾だけを見る
    PlanSum,
    /// 試作で採る形: 差の小さい組から貪欲に採り、互いに一番近い組でないもの（枚の端・あいまい）は描かない
    Greedy,
}

type Dist = [[f64; MAX_SHEETS]; MAX_SHEETS];

fn distances(p: &[C], q: &[C]) -> Dist {
    let mut d = [[0.0; MAX_SHEETS]; MAX_SHEETS];
    for (k, a) in p.iter().enumerate() {
        for (l, b) in q.iter().enumerate() {
            d[k][l] = (a - b).norm();
        }
    }
    d
}

fn mutual(d: &Dist, n: usize, k: usize, l: usize) -> bool {
    (0..n).all(|j| j == l || d[k][l] < d[k][j]) && (0..n).all(|j| j == k || d[k][l] < d[j][l])
}

fn match_greedy(p: &[C], q: &[C]) -> Match {
    let n = p.len();
    let d = distances(p, q);
    let mut pairs = [(0.0f64, 0u8, 0u8); MAX_SHEETS * MAX_SHEETS];
    for k in 0..n {
        for l in 0..n {
            pairs[k * n + l] = (d[k][l], k as u8, l as u8);
        }
    }
    let pairs = &mut pairs[..n * n];
    pairs.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
    let (mut used_p, mut used_q) = ([false; MAX_SHEETS], [false; MAX_SHEETS]);
    let mut m = Match { perm: [0; MAX_SHEETS], clear: [false; MAX_SHEETS] };
    for &(_, k, l) in pairs.iter() {
        let (k, l) = (k as usize, l as usize);
        if !used_p[k] && !used_q[l] {
            used_p[k] = true;
            used_q[l] = true;
            m.perm[k] = l as u8;
            m.clear[k] = mutual(&d, n, k, l);
        }
    }
    m
}

fn permutations(a: &mut [u8], at: usize, f: &mut dyn FnMut(&[u8])) {
    if at == a.len() {
        f(a);
        return;
    }
    for i in at..a.len() {
        a.swap(at, i);
        permutations(a, at + 1, f);
        a.swap(at, i);
    }
}

fn match_sum(p: &[C], q: &[C]) -> Match {
    let n = p.len();
    let d = distances(p, q);
    let mut best = (f64::INFINITY, [0u8; MAX_SHEETS]);
    let mut order: Vec<u8> = (0..n as u8).collect();
    permutations(&mut order, 0, &mut |s| {
        let cost: f64 = (0..n).map(|k| d[k][s[k] as usize]).sum();
        if cost < best.0 {
            best.0 = cost;
            best.1[..n].copy_from_slice(s);
        }
    });
    let mut m = Match { perm: best.1, clear: [false; MAX_SHEETS] };
    for k in 0..n {
        m.clear[k] = mutual(&d, n, k, m.perm[k] as usize);
    }
    m
}

fn nearest(set: &[C], w: C) -> usize {
    let mut best = (f64::INFINITY, 0);
    for (k, v) in set.iter().enumerate() {
        let d = (v - w).norm();
        if d < best.0 {
            best = (d, k);
        }
    }
    best.1
}

// ---- メッシュを作る ----

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Regular,
    Branch,
    Hole,
}

struct Built {
    h: f64,
    /// 節点（格子の点 (n+1)² 個と、格子の頂点に乗らない分岐点）
    node_z: Vec<C>,
    kind: Vec<Kind>,
    /// 頂点（= (節点, 値の番号)）ごとの値と節点
    w: Vec<C>,
    vnode: Vec<u32>,
    /// 節点の三角形（対応を付ける前。分岐点の扇形を含む）
    base: Vec<[u32; 3]>,
    /// 描く三角形（頂点の番号を 3 つずつ）
    tris: Vec<u32>,
    /// 一周して同じ値に戻らない（矛盾）
    contradictions: usize,
    /// 互いに一番近い組でない（枚の端・あいまい）。Greedy だけ
    unclear: usize,
    /// 穴に接する
    holes: usize,
    /// 分岐点を 2 つ以上含む（試作では扱わない）
    unsupported: usize,
}

/// 分岐点の頂点で、重なった値を 1 つにまとめる許し
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Merge {
    /// 値の大きさの 10⁻⁴ 以内（分岐点の位置が丸めの誤差 ε までしか違わないときだけ使える。
    /// e 重の分岐点の値は ε^{1/e} に広がるので、3 乗根で ε = 10⁻¹⁶ なら 10⁻⁵ ほど）
    Fixed,
    /// 周りの節点（扇形の三角形の頂点）の「値の間隔の最小」の最大の 1/4 以内。
    /// 分岐点の位置の誤差 δ で値は δ^{1/e} に広がるが、周りの節点の値の間隔は h^{1/e} ほどなので、δ ≪ h ならまとまる
    Relative,
}

/// 1 辺 n マスの格子で、値の集合を対応させてリーマン面の三角形を作る（計画 2.2・2.3）
fn build(f: &Func, n: usize, matcher: Matcher) -> Built {
    build_with(f, &f.special, n, matcher, Merge::Relative, SNAP)
}

/// 値の集合 set の、異なる値どうしの差の最小
fn min_gap(set: &[C]) -> f64 {
    let mut g = f64::INFINITY;
    for (k, a) in set.iter().enumerate() {
        for b in &set[k + 1..] {
            g = g.min((a - b).norm());
        }
    }
    g
}

/// 分岐点・穴を `special` で与えて作る（`f.special` は測るときの「分岐点からの距離」にだけ使う）
fn build_with(f: &Func, special: &[Special], n: usize, matcher: Matcher, merge: Merge, snap: f64) -> Built {
    let sheets = f.sheets;
    let h = (HI - LO) / n as f64;
    let side = n + 1;
    let mut node_z: Vec<C> = Vec::with_capacity(side * side + special.len());
    for j in 0..side {
        for i in 0..side {
            node_z.push(C::new(LO + i as f64 * h, LO + j as f64 * h));
        }
    }
    let mut kind = vec![Kind::Regular; node_z.len()];
    // 分岐点・穴を節点にする（2.3）。格子の頂点の近く（SNAP·h 以内）ならその頂点を分岐点の位置へ動かして使う。
    // 格子の線の近くなら線の両側のマスを、マスの内側ならそのマスを、分岐点を中心にした扇形の三角形にする
    // （線の上の分岐点を片側のマスにだけ入れると、隣のマスの辺が分岐点のちょうど上を通り、その辺の値の対応が決まらない）。
    // マスごとに (分岐点の節点, 分岐点が乗っているマスの辺。0: 下, 1: 右, 2: 上, 3: 左)
    let mut fan: Vec<Option<(u32, Option<usize>)>> = vec![None; n * n];
    let mut put = |i: usize, j: usize, p: u32, on: Option<usize>| {
        assert!(fan[j * n + i].is_none(), "1 つのマスに分岐点が 2 つ（試作では扱わない）");
        fan[j * n + i] = Some((p, on));
    };
    for s in special {
        let fx = (s.z.re - LO) / h;
        let fy = (s.z.im - LO) / h;
        let (rx, ry) = (fx.round(), fy.round());
        let on_x = (fx - rx).abs() < snap;
        let on_y = (fy - ry).abs() < snap;
        let k = if s.hole { Kind::Hole } else { Kind::Branch };
        if on_x && on_y {
            let q = ry as usize * side + rx as usize;
            kind[q] = k;
            node_z[q] = s.z;
            continue;
        }
        assert!(!s.hole, "穴は格子の頂点の上にだけ置く（試作）");
        let p = node_z.len() as u32;
        node_z.push(s.z);
        kind.push(Kind::Branch);
        if on_x {
            let (ix, j) = (rx as usize, fy.floor() as usize);
            put(ix - 1, j, p, Some(1));
            put(ix, j, p, Some(3));
        } else if on_y {
            let (i, jy) = (fx.floor() as usize, ry as usize);
            put(i, jy - 1, p, Some(2));
            put(i, jy, p, Some(0));
        } else {
            put(fx.floor() as usize, fy.floor() as usize, p, None);
        }
    }
    // 節点の三角形（向きは z の平面で反時計回り）
    let mut base: Vec<[u32; 3]> = Vec::with_capacity(2 * n * n + 8);
    for j in 0..n {
        for i in 0..n {
            let at = |i: usize, j: usize| (j * side + i) as u32;
            let (a, b, e, c) = (at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1));
            match fan[j * n + i] {
                None => {
                    base.push([a, b, e]);
                    base.push([a, e, c]);
                }
                Some((p, on)) => {
                    let corner = [a, b, e, c];
                    for k in 0..4 {
                        if on != Some(k) {
                            base.push([corner[k], corner[(k + 1) % 4], p]);
                        }
                    }
                }
            }
        }
    }
    // 値の集合。先に全部の節点で値を求め（値が有限でない節点は穴）、次に分岐点の頂点で重なった値をまとめる
    let mut all = vec![C::new(f64::NAN, f64::NAN); node_z.len() * sheets];
    for p in 0..node_z.len() {
        if kind[p] == Kind::Hole {
            continue;
        }
        let out = &mut all[p * sheets..(p + 1) * sheets];
        (f.values)(node_z[p], out);
        if kind[p] == Kind::Regular && !out.iter().all(|v| v.re.is_finite() && v.im.is_finite()) {
            kind[p] = Kind::Hole;
        }
    }
    let mut first = Vec::with_capacity(node_z.len() + 1);
    let mut w: Vec<C> = Vec::with_capacity(node_z.len() * sheets);
    let mut vnode: Vec<u32> = Vec::with_capacity(node_z.len() * sheets);
    first.push(0u32);
    for p in 0..node_z.len() {
        let set = &all[p * sheets..(p + 1) * sheets];
        match kind[p] {
            Kind::Hole => {}
            Kind::Regular => w.extend_from_slice(set),
            Kind::Branch => {
                // 重なった値を 1 つにまとめる（2.3）
                let tol = match merge {
                    Merge::Fixed => 1e-4 * set.iter().map(|v| v.norm()).fold(1.0, f64::max),
                    Merge::Relative => {
                        let mut gap: f64 = 0.0;
                        for t in base.iter().filter(|t| t.contains(&(p as u32))) {
                            for &q in t.iter().filter(|&&q| kind[q as usize] == Kind::Regular) {
                                gap = gap.max(min_gap(&all[q as usize * sheets..(q as usize + 1) * sheets]));
                            }
                        }
                        0.25 * gap
                    }
                };
                let mut groups: Vec<(C, usize)> = Vec::new();
                for &v in set {
                    match groups.iter_mut().find(|(s, c)| (*s / *c as f64 - v).norm() < tol) {
                        Some((s, c)) => {
                            *s += v;
                            *c += 1;
                        }
                        None => groups.push((v, 1)),
                    }
                }
                w.extend(groups.iter().map(|(s, c)| *s / *c as f64));
            }
        }
        vnode.resize(w.len(), p as u32);
        first.push(w.len() as u32);
    }
    // 三角形ごとの対応。辺の対応は番号の小さい節点から大きい節点への向きで求め、逆向きは逆の置換にする
    // （同じ辺を使う 2 つの三角形で対応が必ずそろう）
    let vals = |p: u32| &w[first[p as usize] as usize..first[p as usize + 1] as usize];
    let run = |p: &[C], q: &[C]| match matcher {
        Matcher::PlanSum => match_sum(p, q),
        Matcher::Greedy => match_greedy(p, q),
    };
    let edge = |u: u32, v: u32| if u < v { run(vals(u), vals(v)) } else { run(vals(v), vals(u)).inverse(sheets) };
    let check_clear = matcher == Matcher::Greedy;
    let mut tris: Vec<u32> = Vec::with_capacity(base.len() * sheets * 3);
    let (mut contradictions, mut unclear, mut holes, mut unsupported) = (0, 0, 0, 0);
    for t in &base {
        let ks = t.map(|p| kind[p as usize]);
        if ks.contains(&Kind::Hole) {
            holes += sheets;
            continue;
        }
        match ks.iter().filter(|k| **k == Kind::Branch).count() {
            0 => {
                let (m01, m12, m20) = (edge(t[0], t[1]), edge(t[1], t[2]), edge(t[2], t[0]));
                for k in 0..sheets {
                    let k1 = m01.perm[k] as usize;
                    let k2 = m12.perm[k1] as usize;
                    if m20.perm[k2] as usize != k {
                        contradictions += 1;
                        continue;
                    }
                    if check_clear && !(m01.clear[k] && m12.clear[k1] && m20.clear[k2]) {
                        unclear += 1;
                        continue;
                    }
                    tris.extend([first[t[0] as usize] + k as u32, first[t[1] as usize] + k1 as u32, first[t[2] as usize] + k2 as u32]);
                }
            }
            1 => {
                // 分岐点を 3 つ目に回す（巡回なので向きは変わらない）。分岐点以外の 2 頂点の対応だけを使い、
                // 分岐点の頂点は値が一番近い分岐点の値につなぐ（R0 の土台）
                let r = ks.iter().position(|k| *k == Kind::Branch).unwrap();
                let (u, v, b) = (t[(r + 1) % 3], t[(r + 2) % 3], t[r]);
                let m = edge(u, v);
                let bv = vals(b);
                for k in 0..sheets {
                    let l = m.perm[k] as usize;
                    if check_clear && !m.clear[k] {
                        unclear += 1;
                        continue;
                    }
                    let (bi, bj) = (nearest(bv, vals(u)[k]), nearest(bv, vals(v)[l]));
                    if bi != bj {
                        contradictions += 1;
                        continue;
                    }
                    tris.extend([first[u as usize] + k as u32, first[v as usize] + l as u32, first[b as usize] + bi as u32]);
                }
            }
            _ => unsupported += sheets,
        }
    }
    Built { h, node_z, kind, w, vnode, base, tris, contradictions, unclear, holes, unsupported }
}

/// U0 の測り方で χ・縁（頂点は 4 次元 (Re z, Im z, Re w, Im w)。溶接はしない: 頂点は (節点, 値の番号) で決まっている。
/// 3 次元に射影した位置で溶接すると、log の枚は Re w が同じで重なってしまう）
fn topology(b: &Built) -> Vec<Component> {
    let mut pts = Vec::with_capacity(b.w.len() * 4);
    for (v, w) in b.w.iter().enumerate() {
        let z = b.node_z[b.vnode[v] as usize];
        pts.extend([z.re, z.im, w.re, w.im]);
    }
    measure(&pts, 4, &b.tris, &[], 0.0, &|_| false).components
}

// ---- 測る ----

#[derive(Default, Debug)]
struct Jumps {
    /// 分岐点に接する三角形の飛びの最大
    fan: f64,
    /// 分岐点に接しないが、どこかの頂点が分岐点・穴から RHO 未満
    near: f64,
    /// どの頂点も分岐点・穴から RHO 以上
    far: f64,
    /// 接しない三角形の「飛び ÷ (三角形の z の差の最大 × 3 頂点の |w′| の最大)」の最大
    scaled: f64,
    /// 負の実軸をまたぐ（3 頂点の偏角の主値の幅が π を超える）節点の三角形の数（穴に接するものを除く）と、描いた数
    cross_base: usize,
    cross_drawn: usize,
    /// またぐ三角形の Im w の差の最大
    cross_im: f64,
}

fn spread(x: [f64; 3]) -> f64 {
    x[0].max(x[1]).max(x[2]) - x[0].min(x[1]).min(x[2])
}

fn pair_max(x: [C; 3]) -> f64 {
    (x[0] - x[1]).norm().max((x[1] - x[2]).norm()).max((x[2] - x[0]).norm())
}

fn jumps(f: &Func, b: &Built) -> Jumps {
    let dist_special = |z: C| f.special.iter().map(|s| (z - s.z).norm()).fold(f64::INFINITY, f64::min);
    let mut j = Jumps::default();
    for t in b.tris.chunks_exact(3) {
        let nodes = [t[0], t[1], t[2]].map(|v| b.vnode[v as usize] as usize);
        let z = nodes.map(|p| b.node_z[p]);
        let w = [t[0], t[1], t[2]].map(|v| b.w[v as usize]);
        let jump = pair_max(w);
        if nodes.iter().any(|&p| b.kind[p] == Kind::Branch) {
            j.fan = j.fan.max(jump);
        } else {
            let d = z.iter().map(|&z| dist_special(z)).fold(f64::INFINITY, f64::min);
            if d < RHO {
                j.near = j.near.max(jump);
            } else {
                j.far = j.far.max(jump);
            }
            let slope = (0..3).map(|k| (f.deriv)(z[k], w[k]).norm()).fold(0.0, f64::max);
            j.scaled = j.scaled.max(jump / (pair_max(z) * slope));
        }
        if spread(z.map(|z| z.arg())) > PI {
            j.cross_drawn += 1;
            j.cross_im = j.cross_im.max(spread(w.map(|w| w.im)));
        }
    }
    j.cross_base = b
        .base
        .iter()
        .filter(|t| t.iter().all(|&p| b.kind[p as usize] != Kind::Hole) && spread(t.map(|p| b.node_z[p as usize].arg())) > PI)
        .count();
    j
}

/// 頂点の周り（リンク: 頂点を含む三角形の向かいの辺）の形。(連結成分の数, 次数の最大, 1 つの輪か)
fn link_shape(edges: &[(u32, u32)]) -> (usize, usize, bool) {
    let mut ids: Vec<u32> = Vec::with_capacity(edges.len() + 1);
    let pos = |a: u32, ids: &mut Vec<u32>| match ids.iter().position(|&x| x == a) {
        Some(i) => i,
        None => {
            ids.push(a);
            ids.len() - 1
        }
    };
    let pairs: Vec<(usize, usize)> = edges.iter().map(|&(a, b)| (pos(a, &mut ids), pos(b, &mut ids))).collect();
    let mut deg = vec![0usize; ids.len()];
    let mut parent: Vec<usize> = (0..ids.len()).collect();
    fn find(p: &mut [usize], mut a: usize) -> usize {
        while p[a] != a {
            a = p[a];
        }
        a
    }
    for &(a, b) in &pairs {
        deg[a] += 1;
        deg[b] += 1;
        let (ra, rb) = (find(&mut parent, a), find(&mut parent, b));
        parent[ra] = rb;
    }
    let comps = (0..ids.len()).filter(|&i| find(&mut parent, i) == i).count();
    let max_deg = deg.iter().copied().max().unwrap_or(0);
    (comps, max_deg, comps == 1 && deg.iter().all(|&d| d == 2))
}

/// (つまんだ頂点（リンクが 2 つ以上に分かれる・3 本以上の辺が集まる）の数, 分岐点の値ごとの (分岐指数, 周りが 1 つの輪))。
/// U0 の χ は頂点のつまみを見ない（3 枚の円板が 1 点で接しても、1 つの輪でつながっても V・E・F は同じ）ので、ここで確かめる
fn links(b: &Built) -> (usize, Vec<(usize, bool)>) {
    let nv = b.w.len();
    let mut start = vec![0usize; nv + 1];
    for &v in &b.tris {
        start[v as usize + 1] += 1;
    }
    for k in 0..nv {
        start[k + 1] += start[k];
    }
    let mut fill = start.clone();
    let mut opp = vec![(0u32, 0u32); b.tris.len()];
    for t in b.tris.chunks_exact(3) {
        for k in 0..3 {
            let v = t[k] as usize;
            opp[fill[v]] = (t[(k + 1) % 3], t[(k + 2) % 3]);
            fill[v] += 1;
        }
    }
    let mut pinched = 0;
    let mut ram = Vec::new();
    for v in 0..nv {
        let list = &opp[start[v]..start[v + 1]];
        if list.is_empty() {
            continue;
        }
        let (comps, max_deg, cycle) = link_shape(list);
        if comps > 1 || max_deg > 2 {
            pinched += 1;
        }
        let p = b.vnode[v];
        if b.kind[p as usize] == Kind::Branch {
            let fan = b.base.iter().filter(|t| t.contains(&p)).count();
            ram.push((list.len() / fan, cycle && list.len() % fan == 0));
        }
    }
    (pinched, ram)
}

struct Row {
    name: &'static str,
    n: usize,
    h: f64,
    ram: usize,
    vertices: usize,
    triangles: usize,
    j: Jumps,
    contradictions: usize,
    unclear: usize,
    holes: usize,
    unsupported: usize,
    comps: Vec<Component>,
    pinched: usize,
    branch: Vec<(usize, bool)>,
    build_ms: f64,
    measure_ms: f64,
}

impl Row {
    /// 分岐点に接しない三角形の飛びの最大
    fn off(&self) -> f64 {
        self.j.near.max(self.j.far)
    }

    fn print(&self) {
        let c = &self.comps;
        let chi: i64 = c.iter().map(|c| c.chi).sum();
        let b: usize = c.iter().map(|c| c.boundaries).sum();
        let e = if self.branch.is_empty() { "—".to_string() } else { self.branch.iter().map(|(e, ok)| format!("{e}{}", if *ok { "" } else { "?" })).collect::<Vec<_>>().join("・") };
        let root = if self.ram == 0 { "—".to_string() } else { format!("{:.2}", self.off() / self.h.powf(1.0 / self.ram as f64)) };
        eprintln!(
            "| {} | {} | {:.4} | {:.2} | {} | {:.2} | {:.2} | {} | {} | {} | {} | {} | {} | {:.1} | {:.1} |",
            self.name,
            self.n,
            self.off(),
            self.off() / self.h,
            root,
            self.j.far / self.h,
            self.j.scaled,
            self.contradictions,
            self.unclear,
            if c.len() == 1 { format!("{chi}") } else { format!("{chi}（{} 成分）", c.len()) },
            b,
            e,
            self.pinched,
            self.build_ms,
            self.measure_ms,
        );
        eprintln!(
            "    頂点 {}・三角形 {}・穴 {}・扱わない {}・扇形の飛び {:.4}・near {:.4}・far {:.4}・負の実軸をまたぐ: 節点の三角形 {}・描いた {}・Im w の差の最大 {:.4}",
            self.vertices, self.triangles, self.holes, self.unsupported, self.j.fan, self.j.near, self.j.far, self.j.cross_base, self.j.cross_drawn, self.j.cross_im
        );
    }
}

fn best_ms(runs: usize, mut f: impl FnMut()) -> f64 {
    (0..runs)
        .map(|_| {
            let t = Instant::now();
            f();
            t.elapsed().as_secs_f64() * 1e3
        })
        .fold(f64::INFINITY, f64::min)
}

fn row(f: &Func, n: usize, matcher: Matcher) -> Row {
    let b = build(f, n, matcher);
    let comps = topology(&b);
    let (pinched, branch) = links(&b);
    let j = jumps(f, &b);
    let build_ms = best_ms(3, || drop(build(f, n, matcher)));
    let measure_ms = best_ms(3, || drop(topology(&b)));
    Row {
        name: f.name,
        n,
        h: b.h,
        ram: f.ram,
        vertices: b.w.len(),
        triangles: b.tris.len() / 3,
        j,
        contradictions: b.contradictions,
        unclear: b.unclear,
        holes: b.holes,
        unsupported: b.unsupported,
        comps,
        pinched,
        branch,
        build_ms,
        measure_ms,
    }
}

fn header() {
    eprintln!("| 関数 | 1 辺 | 飛びの最大（接しない） | ÷h | ÷h^(1/e) | 遠く ÷h | ÷(Δz·\\|w′\\|) | 矛盾 | 端 | χ | 縁 | 分岐指数 | つまみ | 作る ms | 測る ms |");
    eprintln!("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|");
}

/// 3 つの格子で測り、どの関数にも共通の条件を確かめる
fn check(f: &Func) -> Vec<Row> {
    header();
    let rows: Vec<Row> = SIDES.iter().map(|&n| row(f, n, Matcher::Greedy)).collect();
    for r in &rows {
        r.print();
        let c = &r.comps;
        assert_eq!(r.contradictions, 0, "{} {}: 一周して戻らない三角形", f.name, r.n);
        assert_eq!(r.unsupported, 0);
        assert_eq!(r.pinched, 0, "{} {}: つまんだ頂点", f.name, r.n);
        assert_eq!(c.len(), 1, "{} {}: 成分 {c:?}", f.name, r.n);
        assert_eq!((c[0].chi, c[0].boundaries, c[0].orientable, c[0].nonmanifold_edges), (f.chi, f.boundaries, true, 0), "{} {}", f.name, r.n);
        // 分岐点の周りが 1 つの輪で、分岐指数がそろう（リーマン・フルヴィッツ: χ = n − Σ(e − 1)）
        assert!(r.branch.iter().all(|&(e, ok)| ok && e == f.ram), "{} {}: {:?}", f.name, r.n, r.branch);
        if f.ram > 0 {
            let hurwitz = f.sheets as i64 - r.branch.iter().map(|&(e, _)| e as i64 - 1).sum::<i64>();
            assert_eq!(hurwitz, f.chi);
        }
        // 飛びを、その場所の傾き × 三角形の大きさで割った値は、格子によらず 1 の程度（対応の取り違えなら値の間隔の大きさで跳ねる）
        assert!(r.j.scaled < 1.5, "{} {}: 飛び ÷ (Δz·|w′|) = {}", f.name, r.n, r.j.scaled);
    }
    // 遠くの三角形の飛びは C h（格子を半分にすると飛びも半分）
    for w in rows.windows(2) {
        let ratio = w[0].j.far / w[1].j.far;
        assert!((1.9..2.1).contains(&ratio), "{}: 遠くの飛びの比 {ratio}（{} → {}）", f.name, w[0].n, w[1].n);
    }
    rows
}

#[test]
fn sqrt_z_is_one_disk_with_one_boundary() {
    let f = sqrt_z();
    let rows = check(&f);
    for r in &rows {
        assert_eq!(r.unclear, 0);
        // 原点の近くの飛びは √h に比例（√ は原点で傾きが無限大。h に比例しないのは関数の性質で、取り違えではない）
        let root = r.off() / r.h.sqrt();
        assert!(root < 1.0, "{}: 飛び ÷ √h = {root}", r.n);
    }
}

#[test]
fn cube_root_has_chi_minus_three_and_three_boundaries() {
    let f = cbrt_cubic();
    let rows = check(&f);
    for r in &rows {
        assert_eq!(r.unclear, 0);
        assert_eq!(r.branch.len(), 3);
        let root = r.off() / r.h.cbrt();
        assert!(root < 1.5, "{}: 飛び ÷ ∛h = {root}", r.n);
    }
}

#[test]
fn sqrt_with_branch_point_inside_a_cell() {
    let f = sqrt_shifted();
    let rows = check(&f);
    for r in &rows {
        assert_eq!(r.unclear, 0);
        assert!(r.off() / r.h.sqrt() < 1.0);
    }
}

#[test]
fn log_does_not_jump_across_the_negative_axis() {
    let f = log_z();
    let rows = check(&f);
    for r in &rows {
        let j = &r.j;
        assert!(j.cross_base > 0);
        // 負の実軸をまたぐ三角形は、3 枚のうち 2 枚（k → k+1 とつながる組）を描き、1 枚（上の端 k = 1 の続きの k = 2 が無い）は描かない
        assert_eq!(j.cross_drawn, 2 * j.cross_base, "{}", r.n);
        assert_eq!(r.unclear, j.cross_base, "{}: 端で描かないのは、またぐ三角形の 1 枚ずつだけ", r.n);
        // またいでも Im w は 2π 飛ばない（原点のまわりの三角形の見込む角ほど。穴に接する三角形は描かない）
        assert!(j.cross_im < PI / 2.0, "{}: またぐ所の Im w の差 {}", r.n, j.cross_im);
    }
}

/// 計画の `match_sets`（差の絶対値の和が最小の並べ方）は、log のように枚数を打ち切った集合で取り違える:
/// 負の実軸をまたぐ三角形で、正しい 2 組（差 ≈ 0）と端の 1 組（差 6π）の和より、全部を 1 枚ずらす 3 組（差 ≈ 2π ずつ）の和が
/// わずかに小さい。一周の矛盾は出ないので気づかず、3 枚がそれぞれ自分に 2π 飛んでつながる（円環 3 つ）
#[test]
fn plan_sum_matching_breaks_truncated_log() {
    let f = log_z();
    header();
    for &n in &SIDES {
        let r = row(&f, n, Matcher::PlanSum);
        r.print();
        assert_eq!(r.contradictions, 0);
        assert_eq!(r.comps.len(), 3, "{n}: {:?}", r.comps);
        assert!(r.comps.iter().all(|c| c.chi == 0 && c.boundaries == 2));
        // 飛びは 2π のまま格子を細かくしても減らない
        assert!((r.j.cross_im - TAU).abs() < 0.5, "{n}: {}", r.j.cross_im);
    }
}

/// 枚数が有限の関数（全部の値がそろう）では、計画の和の最小と貪欲法の対応は同じ三角形になる
#[test]
fn plan_sum_and_greedy_agree_for_finite_sheets() {
    for f in [sqrt_z(), cbrt_cubic(), sqrt_shifted()] {
        for &n in &SIDES[..2] {
            let a = build(&f, n, Matcher::Greedy);
            let b = build(&f, n, Matcher::PlanSum);
            assert_eq!(a.tris, b.tris, "{} {n}", f.name);
            assert_eq!(b.contradictions, 0);
        }
    }
}

/// R2 に向けた実験: 分岐点を入れ忘れたとき・位置がずれたとき（R2 は分岐点を Δ のニュートン法で探す）。
/// $\sqrt[3]{z^3-1}$ の $\Delta = \prod_{i<j}(w_i - w_j)^2 = -27(z^3-1)^2$ は分岐点で 2 重の零点なので、
/// ニュートン法で求めた位置は $\sqrt\varepsilon \approx 10^{-8}$ ほどしか合わない。値はその 1/3 乗の $10^{-3}$ ほどに広がる。
/// 分岐点 $1$ は格子の頂点、$\omega, \omega^2$ は格子の線の上にあるので、ずれると「頂点・線の近く」の扱いも試される
#[test]
fn branch_point_errors() {
    let f = cbrt_cubic();
    let shift = C::new(0.6, 0.8) * 1e-8;
    let moved: Vec<Special> = f.special.iter().map(|s| Special { z: s.z + shift, hole: false }).collect();
    eprintln!("| 場合 | 1 辺 | 矛盾 | 端 | χ | 縁 | 成分 | つまみ | 分岐指数 |");
    eprintln!("|---|---|---|---|---|---|---|---|---|");
    for &n in &SIDES {
        let cases = [
            ("入れ忘れ", build_with(&f, &[], n, Matcher::Greedy, Merge::Relative, SNAP)),
            ("10⁻⁸ ずれ・寄せる近さ 10⁻⁹h", build_with(&f, &moved, n, Matcher::Greedy, Merge::Relative, 1e-9)),
            ("10⁻⁸ ずれ・固定の許し", build_with(&f, &moved, n, Matcher::Greedy, Merge::Fixed, SNAP)),
            ("10⁻⁸ ずれ・周りとの比の許し", build_with(&f, &moved, n, Matcher::Greedy, Merge::Relative, SNAP)),
        ];
        let mut out = Vec::new();
        for (name, b) in &cases {
            let c = topology(b);
            let (pinched, branch) = links(b);
            let chi: i64 = c.iter().map(|c| c.chi).sum();
            let bd: usize = c.iter().map(|c| c.boundaries).sum();
            eprintln!("| {name} | {n} | {} | {} | {chi} | {bd} | {} | {pinched} | {:?} |", b.contradictions, b.unclear, c.len(), branch);
            out.push((b.contradictions + b.unclear, chi, bd, c.len(), pinched, branch));
        }
        // 入れ忘れは、描かない三角形の数と χ で必ず分かる（黙って違う面にならない）
        assert!(out[0].0 > 0 && out[0].1 != f.chi, "{n}: {:?}", out[0]);
        // 寄せる近さが位置の誤差より小さいと、本当の分岐点の上にある格子の頂点・辺が残って数が合わない
        assert!(out[1].0 > 0 && out[1].1 != f.chi, "{n}: {:?}", out[1]);
        // ずれた位置で値をまとめないと、分岐点の扇形が値ごとに分かれて数が合わない
        assert!(out[2].0 > 0 || out[2].1 != f.chi || out[2].4 > 0, "{n}: {:?}", out[2]);
        // 寄せる近さを広げ、周りの値の間隔との比でまとめれば、10⁻⁸ ずれても正しい面
        assert_eq!((out[3].0, out[3].1, out[3].2, out[3].3, out[3].4), (0, f.chi, f.boundaries, 1, 0), "{n}");
        assert!(out[3].5.iter().all(|&(e, ok)| ok && e == 3));
    }
}

#[test]
#[cfg_attr(not(feature = "timing"), ignore = "timing")]
fn prototype_is_fast() {
    // 1 辺 128 で、値の集合・対応・三角形を作るのが 100 ms 以内（ネイティブの release。5 回の最小）
    for f in [sqrt_z(), log_z(), cbrt_cubic()] {
        let ms = best_ms(5, || drop(build(&f, 128, Matcher::Greedy)));
        let b = build(&f, 128, Matcher::Greedy);
        let measure_ms = best_ms(5, || drop(topology(&b)));
        eprintln!("{}: 作る {ms:.2} ms・測る {measure_ms:.2} ms", f.name);
        assert!(ms < 100.0, "{}: {ms} ms", f.name);
    }
}
