//! 媒介変数 3 つの図形 $F:B\to\mathbb R^4$ の断面 $\{(q_x,q_y,q_z)\mid q_w=c\}$（文書 16 の AC4 の、媒介変数 3 つのもの）。
//!
//! 断面は、媒介変数の箱の中の曲面 $q_w(F(p))=c$ を $F$ で写した面。標本の格子を四面体に分けて $q_w-c$ の符号の変わる辺の点を取り（マーチング四面体法）、
//! 点は割線で式の上へ寄せる。
//!
//! 値がちょうど 0 の格子点は、正・負のどちらにも入れずに扱う: 箱の面の上だけで $q_w=c$ になる図形（$(\cos a\cos b,\cos a\sin b,\sin a\cos c,\sin a\sin c)$、
//! $0\le c\le\pi$ の $w=0$）は、符号の変わる辺が無いので、3 つの角がすべて 0 の三角形をそのまま面にする
//!
//! 断面が面でない値もある:
//! - 立体（$(u,v,t,1)$ の $w=1$、$w=\max(t-\frac12,0)$ の $w=0$）: 値が 0 の所の境（箱の壁と、0 でなくなる所を二分法で詰めたふた）
//! - 触れるだけ（$(u,v,t,u-v+2t)$ の最大・最小、$u^2+v^2+t^2$ の $w=0$）: 点・線（[`Touch`]。`Mesh::edge_lines` に入れ、`lib.rs` が添えの線・点にする）

use super::{row_at, Source};
use crate::eval::{Program, ProgramSet};
use crate::mesh::{Domain, Mesh, View, ViewRow};
use std::collections::{HashMap, HashSet};

/// 立方体を 6 つの四面体に分ける（角の番号はビットで x, y, z。どの面の対角線もとなりの立方体と合う）
const TETS: [[usize; 4]; 6] = [[0, 1, 3, 7], [0, 1, 5, 7], [0, 2, 3, 7], [0, 2, 6, 7], [0, 4, 5, 7], [0, 4, 6, 7]];

/// 面にも立体にもならない断面
#[derive(Clone, Debug, PartialEq)]
pub enum Touch {
    Point([f64; 3]),
    Segment([f64; 3], [f64; 3]),
    /// まっすぐな線分 1 本ではない線か、いくつかの点
    Lines,
    Dots(usize),
}

/// 断面の様子
#[derive(Clone, Debug, Default)]
pub struct Cut {
    pub mesh: Mesh,
    /// 立体の所がある（4 つの角と真ん中がすべて 0 の四面体がある）
    pub solid: bool,
    /// 標本が全部、断面に入る
    pub whole: bool,
    /// 面のほかの、立体の所だけでできている（閉じた境）
    pub closed: bool,
    pub touch: Option<Touch>,
    /// 式の値が断面の値に届かない（空）
    pub empty: bool,
}

type P3 = [f64; 3];

fn minus(a: P3, b: P3) -> P3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross(a: P3, b: P3) -> P3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn dot(a: P3, b: P3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn length(a: P3) -> f64 {
    dot(a, a).sqrt()
}

/// 面の角: 符号の変わる辺の上の点（`points` の番号）か、値が 0 の格子点から 0 でない格子点へ進んだ、0 の所の端（`rims` の番号）
#[derive(Clone, Copy)]
enum Corner {
    Cross(u32),
    Rim(u32),
    Sample(usize),
}

/// 標本（回した 4 次元の点。t₁ がいちばん速い (div + 1)³ 個）から断面を作る
pub(super) fn section(src: &Source, progs: &[Program], pts: &[[f64; 4]], row: &ViewRow, value: f64, view: &View, dom: Domain) -> Cut {
    let n = src.div + 1;
    let size = pts.iter().map(|p| (p[3] - value).abs()).filter(|v| v.is_finite()).fold(0.0, f64::max);
    let reach = pts.iter().flatten().map(|v| v.abs()).filter(|v| v.is_finite()).fold(0.0, f64::max);
    // 標本は f32 なので、その丸めより小さい値は 0 とみなす（座標の打ち消しで残る 1e-17 の類いも）
    let small = (1e-6 * size.max(value.abs())).max(1e-12 * reach);
    let level = |k: usize| {
        let v = pts[k][3] - value;
        if v.abs() <= small { 0.0 } else { v }
    };
    // 倍精度で計算し直した値の 0
    let exact = 1e-13 * size.max(value.abs()).max(reach);
    let at = |k: usize| [k % n, k / n % n, k / n / n].map(|i| i as f64 / src.div as f64);
    let finite = |k: usize| pts[k].iter().all(|v| v.is_finite());
    // 符号の変わる辺の上の点
    let mut points: Vec<(usize, usize)> = Vec::new();
    let mut known: HashMap<(usize, usize), u32> = HashMap::new();
    let mut point = |a: usize, b: usize| -> Corner {
        let key = (a.min(b), a.max(b));
        Corner::Cross(*known.entry(key).or_insert_with(|| {
            points.push(key);
            points.len() as u32 - 1
        }))
    };
    // 面と、その向き（箱の中で、この 2 点の 1 つ目から 2 つ目へ）
    let mut faces: Vec<([Corner; 3], [usize; 2])> = Vec::new();
    // 0 の角があって、符号の変わらない四面体（角と、箱の壁に乗る面）
    let mut resting: Vec<([usize; 4], [bool; 4])> = Vec::new();
    for cell in 0..src.div.pow(3) {
        let c = [cell % src.div, cell / src.div % src.div, cell / src.div / src.div];
        let corner = |b: usize| (c[0] + (b & 1)) + n * ((c[1] + (b >> 1 & 1)) + n * (c[2] + (b >> 2)));
        let all: [f64; 8] = std::array::from_fn(|b| level(corner(b)));
        if all.iter().all(|v| *v > 0.0) || all.iter().all(|v| *v < 0.0) {
            continue;
        }
        // 角 b・b' … が全部乗っている箱の壁があるか
        let wall = |bits: &[usize]| (0..3).any(|a| (c[a] == 0 && bits.iter().all(|b| b >> a & 1 == 0)) || (c[a] + 1 == src.div && bits.iter().all(|b| b >> a & 1 == 1)));
        for t in TETS {
            if t.iter().any(|&b| !finite(corner(b))) {
                continue;
            }
            let pick = |f: &dyn Fn(f64) -> bool| -> Vec<usize> { t.iter().filter(|&&b| f(all[b])).map(|&b| corner(b)).collect() };
            let (low, zero, high) = (pick(&|v| v < 0.0), pick(&|v| v == 0.0), pick(&|v| v > 0.0));
            // 面の向きは、値の小さい側から大きい側へ
            match (low.as_slice(), zero.as_slice(), high.as_slice()) {
                (l, z, h) if !z.is_empty() && (l.is_empty() || h.is_empty()) => {
                    // 面 i は、角 i の向かい
                    let walls: [bool; 4] = std::array::from_fn(|i| wall(&(0..4).filter(|k| *k != i).map(|k| t[k]).collect::<Vec<_>>()));
                    resting.push((t.map(corner), walls));
                }
                ([a], &[p, q], [b]) => faces.push(([point(p, p), point(q, q), point(*a, *b)], [*a, *b])),
                (l, &[p], h) if !l.is_empty() && !h.is_empty() => {
                    let cross: Vec<Corner> = l.iter().flat_map(|a| h.iter().map(|b| (*a, *b))).map(|(a, b)| point(a, b)).collect();
                    faces.push(([point(p, p), cross[0], cross[1]], [l[0], h[0]]));
                }
                (l, [], h) if !l.is_empty() && !h.is_empty() => {
                    if let (&[a, b], &[u, v]) = (l, h) {
                        let q = [point(a, u), point(a, v), point(b, v), point(b, u)];
                        faces.push(([q[0], q[1], q[2]], [a, u]));
                        faces.push(([q[0], q[2], q[3]], [a, u]));
                    } else {
                        let q: Vec<Corner> = l.iter().flat_map(|a| h.iter().map(|b| (*a, *b))).map(|(a, b)| point(a, b)).collect();
                        faces.push(([q[0], q[1], q[2]], [l[0], h[0]]));
                    }
                }
                _ => {}
            }
        }
    }
    let probe = Probe { src, set: ProgramSet::new(progs), row, value };
    // 角がすべて 0 でも、中が 0 とは限らない（w = sin a · sin c の 0 の面が 2 枚交わる所）。真ん中の値で、立体の所かを決める
    let middle: Vec<P3> = resting.iter().filter(|r| r.0.iter().all(|k| level(*k) == 0.0)).map(|r| center(&r.0.map(&at))).collect();
    let mut hollow = probe.gaps(&middle).into_iter();
    let resting: Vec<Rest> = resting
        .into_iter()
        .map(|(t, walls)| {
            let zero = t.iter().all(|k| level(*k) == 0.0);
            let gap = if zero { hollow.next().filter(|g| g.is_finite()).unwrap_or(0.0) } else { 0.0 };
            Rest { corners: t, walls, solid: zero && gap.abs() <= 100.0 * exact, sign: gap }
        })
        .collect();
    let solid = resting.iter().any(|r| r.solid);
    let bounded = resting_faces(&probe, &resting, &level, &at, exact, &mut faces);
    let places = settle(&probe, &points.iter().map(|&(a, b)| (at(a), at(b))).collect::<Vec<_>>());

    // 式の点 → 画面の点。表示範囲から大きく外れた点は使わない（[`crate::mesh::project`] と同じ）
    let near = |p: &P3| (0..3).all(|a| p[a].is_finite() && p[a] >= 2.0 * dom.lo[a] - dom.hi[a] && p[a] <= 2.0 * dom.hi[a] - dom.lo[a]);
    // 使う角だけに番号を付ける
    let mut samples: HashMap<usize, u32> = HashMap::new();
    let mut spots: Vec<P3> = Vec::new();
    let mut shown: Vec<P3> = Vec::new();
    for (p, q) in places.iter().chain(&bounded.rims) {
        spots.push(*p);
        shown.push(view.apply(q));
    }
    let wanted: Vec<usize> = faces.iter().flat_map(|f| f.0).filter_map(|c| if let Corner::Sample(k) = c { Some(k) } else { None }).collect();
    let fresh: Vec<usize> = wanted.into_iter().filter(|k| samples.insert(*k, 0).is_none()).collect();
    let starts: Vec<P3> = fresh.iter().map(|&k| at(k)).collect();
    for ((k, p), q) in fresh.iter().zip(&starts).zip(probe.points(&starts)) {
        samples.insert(*k, spots.len() as u32);
        spots.push(*p);
        shown.push(view.apply(&q));
    }
    let id = |c: Corner| match c {
        Corner::Cross(k) => k,
        Corner::Rim(k) => places.len() as u32 + k,
        Corner::Sample(k) => samples[&k],
    };
    let mut mesh = Mesh { positions: shown.iter().flat_map(|p| crate::origin::p32(if near(p) { *p } else { [0.0; 3] })).collect(), ..Default::default() };
    let width = (0..3).map(|a| dom.hi[a] - dom.lo[a]).fold(0.0, f64::max);
    // 1 点・1 本の線につぶれた三角形の辺（面が 1 枚も無いときだけ使う）と、表示範囲の外の三角形の数
    let mut thin: Vec<[P3; 2]> = Vec::new();
    let mut outside = 0;
    let first = faces.len() - bounded.count;
    let mut volume = 0.0;
    let mut inside = 0;
    for (i, (f, [from, to])) in faces.iter().enumerate() {
        let f = f.map(id);
        let q = f.map(|k| shown[k as usize]);
        if !q.iter().all(near) {
            outside += 1;
            continue;
        }
        let s = cross(minus(q[1], q[0]), minus(q[2], q[0]));
        if length(s) <= 1e-10 * width * width {
            thin.push((0..3).map(|k| [q[k], q[(k + 1) % 3]]).max_by(|a, b| length(minus(a[1], a[0])).total_cmp(&length(minus(b[1], b[0])))).expect("3 辺"));
            continue;
        }
        let p = f.map(|k| spots[k as usize]);
        let turned = dot(cross(minus(p[1], p[0]), minus(p[2], p[0])), minus(at(*to), at(*from))) < 0.0;
        if i >= first && bounded.skin[i - first] {
            volume += dot(q[0], cross(q[1], q[2])) * if turned { -1.0 } else { 1.0 };
            inside = mesh.indices.len();
        }
        mesh.indices.extend(if turned { [f[0], f[2], f[1]] } else { f });
    }
    // 立体の所の境は、箱の中で外向き。写像が向きを裏返していれば、裏返す
    if volume < 0.0 && inside > 0 {
        mesh.indices.chunks_exact_mut(3).for_each(|t| t.swap(1, 2));
    }
    crate::mesh::compute_normals(&mut mesh);
    let mut out = Cut { solid, whole: solid && (0..pts.len()).all(|k| !finite(k) || level(k) == 0.0), ..Default::default() };
    out.closed = solid && outside == 0 && bounded.skin.len() == faces.len() && bounded.skin.iter().all(|s| *s);
    if mesh.indices.is_empty() && outside == 0 {
        let mut lines = thin;
        let mut dots = Vec::new();
        if lines.is_empty() {
            let zeros = grid_touch(&probe, &resting, &level, &at, 1e-9 * size.max(value.abs()));
            let ends: Vec<P3> = zeros.0.iter().flatten().chain(&zeros.1).map(|&k| at(k)).collect();
            let mut there = probe.points(&ends).into_iter().map(|p| view.apply(&p));
            lines = zeros.0.iter().map(|_| [there.next().expect("端"), there.next().expect("端")]).collect();
            dots = there.collect();
            if lines.is_empty() && dots.is_empty() {
                let found = probe.nearest(pts, n, &at, 1e-9 * size.max(value.abs()));
                out.empty = found.is_empty();
                dots = found.iter().map(|p| view.apply(p)).collect();
            }
        }
        out.touch = shape_of(&lines, &dots, width);
        match &out.touch {
            Some(Touch::Point(p)) => (lines, dots) = (Vec::new(), vec![*p]),
            Some(Touch::Segment(p, q)) => (lines, dots) = (vec![[*p, *q]], Vec::new()),
            _ => {}
        }
        for [p, q] in lines.iter().copied().chain(dots.iter().map(|p| [*p, *p])).filter(|l| l.iter().all(near)) {
            mesh.edge_lines.extend(crate::origin::p32(p));
            mesh.edge_lines.extend(crate::origin::p32(q));
            mesh.edge_lines.extend([f32::NAN; 3]);
        }
    }
    out.mesh = mesh;
    out
}

/// 値が 0 の角があって、符号の変わらない四面体
struct Rest {
    corners: [usize; 4],
    /// 面 i（角 i の向かい）が箱の壁に乗るか
    walls: [bool; 4],
    /// 中まで 0
    solid: bool,
    /// 角がすべて 0 で中が 0 でないときの、真ん中の値
    sign: f64,
}

fn center<const K: usize>(ps: &[P3; K]) -> P3 {
    std::array::from_fn(|a| ps.iter().map(|p| p[a]).sum::<f64>() / K as f64)
}

fn sorted(mut key: [usize; 3]) -> [usize; 3] {
    key.sort_unstable();
    key
}

/// [`resting_faces`] の答え
struct Bounded {
    /// 0 の所の端の (箱の中の座標, F の値)
    rims: Vec<(P3, Vec<f64>)>,
    /// `faces` の終わりに足した面の数と、面ごとに立体の所の境か
    count: usize,
    skin: Vec<bool>,
}

/// 値が 0 の角があって符号の変わらない四面体から、面を作って `faces` の終わりに足す:
/// 立体の所の境（箱の壁と、0 でなくなる所のふた）と、両側（か片側）で 0 でなくなる面
fn resting_faces(probe: &Probe, tets: &[Rest], level: &dyn Fn(usize) -> f64, at: &dyn Fn(usize) -> P3, exact: f64, faces: &mut Vec<([Corner; 3], [usize; 2])>) -> Bounded {
    let mut keys: Vec<(usize, usize)> = Vec::new();
    let mut known: HashMap<(usize, usize), u32> = HashMap::new();
    for t in tets.iter().map(|r| &r.corners) {
        for &a in t.iter().filter(|k| level(**k) == 0.0) {
            for &b in t.iter().filter(|k| level(**k) != 0.0) {
                known.entry((a, b)).or_insert_with(|| {
                    keys.push((a, b));
                    keys.len() as u32 - 1
                });
            }
        }
    }
    let edges: Vec<(P3, P3)> = keys.iter().map(|&(a, b)| (at(a), at(b))).collect();
    let far = probe.last_zero(&edges, exact);
    // 格子点からほとんど進まない端は、格子点そのもの（0 の所が面・線・点）
    let moved: Vec<bool> = far.iter().map(|t| *t > 0.05).collect();
    let spots: Vec<P3> = edges.iter().zip(&far).zip(&moved).map(|((e, t), m)| if *m { mix(e, *t) } else { e.0 }).collect();
    let values = probe.points(&spots);
    let start = faces.len();
    let mut skin = Vec::new();
    // 格子の三角形に乗る面: 見た回数と、向き・立体の境としての向き
    let mut flat: HashMap<[usize; 3], (usize, bool, [usize; 2], [usize; 2])> = HashMap::new();
    let mut order: Vec<[usize; 3]> = Vec::new();
    // 3 つの角が 0 の三角形のうち、まわりと比べて真ん中も 0 に近いもの（0 の面が 2 枚交わる所の、斜めの三角形を除く）
    let mut thirds: HashMap<[usize; 3], bool> = HashMap::new();
    let mut ask: Vec<([usize; 3], f64)> = Vec::new();
    for r in tets.iter().filter(|r| !r.solid) {
        for i in 0..4 {
            let key = sorted([(i + 1) % 4, (i + 2) % 4, (i + 3) % 4].map(|k| r.corners[k]));
            if key.iter().all(|k| level(*k) == 0.0) {
                let scale = level(r.corners[i]).abs().max(r.sign.abs());
                thirds.entry(key).or_insert_with(|| { ask.push((key, scale)); false });
            }
        }
    }
    let middle: Vec<P3> = ask.iter().map(|(key, _)| center(&key.map(at))).collect();
    for ((key, scale), g) in ask.iter().zip(probe.gaps(&middle)) {
        thirds.insert(*key, g.abs() <= 0.1 * scale);
    }
    for Rest { corners: t, walls, solid, sign } in tets {
        let (zero, rest): (Vec<usize>, Vec<usize>) = t.iter().partition(|k| level(**k) == 0.0);
        let rim = |a: usize, b: usize| Corner::Rim(known[&(a, b)]);
        let any = |list: &[(usize, usize)]| list.iter().any(|k| moved[known[k] as usize]);
        // 0 の所と、0 でない所の境
        let mut lid = |list: &[[(usize, usize); 3]], out: [usize; 2]| {
            for f in list {
                faces.push((f.map(|(a, b)| rim(a, b)), out));
                skin.push(true);
            }
        };
        match (zero.as_slice(), rest.as_slice()) {
            (&[p, q, r], &[o]) => {
                if any(&[(p, o), (q, o), (r, o)]) {
                    lid(&[[(p, o), (q, o), (r, o)]], [p, o]);
                } else if thirds[&sorted([p, q, r])] {
                    let key = sorted([p, q, r]);
                    let up = if level(o) > 0.0 { [p, o] } else { [o, p] };
                    flat.entry(key).or_insert_with(|| { order.push(key); (0, false, up, [p, o]) }).0 += 1;
                }
            }
            (_, []) if !solid => {
                for i in 0..4 {
                    let [p, q, r] = [(i + 1) % 4, (i + 2) % 4, (i + 3) % 4].map(|k| t[k]);
                    let (key, o) = (sorted([p, q, r]), t[i]);
                    if thirds[&key] {
                        let up = if *sign > 0.0 { [p, o] } else { [o, p] };
                        flat.entry(key).or_insert_with(|| { order.push(key); (0, false, up, [p, o]) }).0 += 1;
                    }
                }
            }
            (&[p, q], &[a, b]) if any(&[(p, a), (q, a), (p, b), (q, b)]) => lid(&[[(p, a), (q, a), (q, b)], [(p, a), (q, b), (p, b)]], [p, a]),
            (&[p], &[a, b, c]) if any(&[(p, a), (p, b), (p, c)]) => lid(&[[(p, a), (p, b), (p, c)]], [p, a]),
            _ => {}
        }
        // 箱の壁の上の、0 の所
        for i in (0..4).filter(|i| walls[*i]) {
            let (z, o): (Vec<usize>, Vec<usize>) = (0..4).filter(|k| *k != i).map(|k| t[k]).partition(|k| level(*k) == 0.0);
            let out = [t[i], z.first().copied().unwrap_or(t[i])];
            let mut wall = |f: [Corner; 3]| {
                faces.push((f, out));
                skin.push(true);
            };
            match (z.as_slice(), o.as_slice()) {
                (&[p, q, r], []) => {
                    if *solid || level(t[i]) != 0.0 && any(&[(p, t[i]), (q, t[i]), (r, t[i])]) {
                        wall([Corner::Sample(p), Corner::Sample(q), Corner::Sample(r)]);
                    } else if let Some(f) = flat.get_mut(&sorted([p, q, r])) {
                        f.1 = true;
                    }
                }
                (&[p, q], &[a]) if any(&[(p, a), (q, a)]) => {
                    wall([Corner::Sample(p), Corner::Sample(q), rim(q, a)]);
                    wall([Corner::Sample(p), rim(q, a), rim(p, a)]);
                }
                (&[p], &[a, b]) if any(&[(p, a), (p, b)]) => wall([Corner::Sample(p), rim(p, a), rim(p, b)]),
                _ => {}
            }
        }
    }
    for key in order {
        let (seen, on_wall, up, out) = flat[&key];
        // 片側だけから見えて箱の壁でもない面の向こうは、立体の所
        let lid = seen == 1 && !on_wall;
        faces.push((key.map(Corner::Sample), if lid { out } else { up }));
        skin.push(lid);
    }
    Bounded { rims: spots.into_iter().zip(values).collect(), count: faces.len() - start, skin }
}

/// 面の無いとき、標本の格子の上で値が 0 の辺と、どの辺にも入らない点
fn grid_touch(probe: &Probe, tets: &[Rest], level: &dyn Fn(usize) -> f64, at: &dyn Fn(usize) -> P3, close: f64) -> (Vec<[usize; 2]>, Vec<usize>) {
    let mut lines = HashSet::new();
    let mut all = HashSet::new();
    for r in tets {
        let zero: Vec<usize> = r.corners.iter().copied().filter(|k| level(*k) == 0.0).collect();
        all.extend(zero.iter().copied());
        for (i, &a) in zero.iter().enumerate() {
            lines.extend(zero[..i].iter().map(|&b| [a.min(b), a.max(b)]));
        }
    }
    let mut lines: Vec<[usize; 2]> = lines.into_iter().collect();
    lines.sort_unstable();
    // となり合う 2 点が 0 でも、間が 0 とは限らない
    let middle: Vec<P3> = lines.iter().map(|l| center(&l.map(at))).collect();
    let mut keep = probe.gaps(&middle).into_iter().map(|g| g.abs() <= close);
    lines.retain(|_| keep.next().unwrap_or(false));
    lines.iter().flatten().for_each(|k| {
        all.remove(k);
    });
    let mut dots: Vec<_> = all.into_iter().collect();
    dots.sort_unstable();
    (lines, dots)
}

/// 線と点の集まりの形（1 点・まっすぐな線分 1 本・それ以外）
fn shape_of(lines: &[[P3; 2]], dots: &[P3], width: f64) -> Option<Touch> {
    let all: Vec<P3> = lines.iter().flatten().chain(dots).copied().collect();
    let first = *all.first()?;
    let tiny = 1e-6 * width;
    let far = |from: P3| all.iter().copied().max_by(|a, b| length(minus(*a, from)).total_cmp(&length(minus(*b, from)))).unwrap_or(from);
    let p = far(first);
    let q = far(p);
    let span = length(minus(q, p));
    if span <= tiny {
        return Some(Touch::Point(first));
    }
    if lines.is_empty() {
        let mut apart: Vec<P3> = Vec::new();
        for d in dots {
            if apart.iter().all(|a| length(minus(*a, *d)) > tiny) {
                apart.push(*d);
            }
        }
        return Some(Touch::Dots(apart.len()));
    }
    let along = minus(q, p).map(|v| v / span);
    let straight = all.iter().all(|a| length(cross(minus(*a, p), along)) <= tiny);
    // すき間なくつながっているか
    let mut spans: Vec<(f64, f64)> = lines.iter().map(|l| l.map(|a| dot(minus(a, p), along))).map(|[a, b]| (a.min(b), a.max(b))).collect();
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut end = 0.0;
    let joined = dots.is_empty() && spans.iter().all(|(a, b)| {
        let ok = *a <= end + tiny;
        end = f64::max(end, *b);
        ok
    });
    Some(if straight && joined { if p <= q { Touch::Segment(p, q) } else { Touch::Segment(q, p) } } else { Touch::Lines })
}

fn mix((a, b): &(P3, P3), t: f64) -> P3 {
    std::array::from_fn(|k| a[k] + (b[k] - a[k]) * t)
}

/// 箱の中の点（0〜1 の座標）で F と q_w − c を計算する
struct Probe<'a> {
    src: &'a Source,
    set: ProgramSet,
    row: &'a ViewRow,
    value: f64,
}

impl Probe<'_> {
    fn points(&self, ps: &[P3]) -> Vec<Vec<f64>> {
        let (r, dims) = (&self.src.ranges, self.src.dims.max(1));
        let cols: Vec<Vec<f64>> = (0..3).map(|a| ps.iter().map(|p| r[a].0 + (r[a].1 - r[a].0) * p[a]).collect()).collect();
        let inputs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
        let mut out = Vec::with_capacity(ps.len() * dims);
        self.set.eval_points(&inputs, ps.len(), &mut out);
        out.chunks_exact(dims).map(<[f64]>::to_vec).collect()
    }

    fn gap(&self, p: &[f64]) -> f64 {
        row_at(self.row, p) - self.value
    }

    fn gaps(&self, ps: &[P3]) -> Vec<f64> {
        self.points(ps).iter().map(|p| self.gap(p)).collect()
    }

    /// 始めの端で 0 の辺ごとに、0 が続く所の端（0〜1）
    fn last_zero(&self, edges: &[(P3, P3)], exact: f64) -> Vec<f64> {
        let mut span = vec![(0.0, 1.0); edges.len()];
        for _ in 0..if edges.is_empty() { 0 } else { 30 } {
            let ps: Vec<P3> = edges.iter().zip(&span).map(|(e, s)| mix(e, 0.5 * (s.0 + s.1))).collect();
            for (s, g) in span.iter_mut().zip(self.gaps(&ps)) {
                let m = 0.5 * (s.0 + s.1);
                *s = if g.abs() <= exact { (m, s.1) } else { (s.0, m) };
            }
        }
        span.into_iter().map(|s| s.0).collect()
    }

    /// 標本の間にある、値がちょうど c になる点（F の値）。|q_w − c| の小さい標本から、周りの 26 方向へ幅を半分にしながら下りる
    fn nearest(&self, pts: &[[f64; 4]], n: usize, at: &dyn Fn(usize) -> P3, close: f64) -> Vec<Vec<f64>> {
        const STARTS: usize = 24;
        let gap = |k: usize| (pts[k][3] - self.value).abs();
        // となりのどれよりも小さい標本だけ
        let lowest = |k: usize| {
            let c = [k % n, k / n % n, k / n / n];
            (0..3).all(|a| {
                let step = n.pow(a as u32);
                (c[a] == 0 || !(gap(k - step) < gap(k))) && (c[a] + 1 == n || !(gap(k + step) < gap(k)))
            })
        };
        let mut from: Vec<usize> = (0..pts.len()).filter(|&k| gap(k).is_finite() && lowest(k)).collect();
        from.sort_by(|a, b| gap(*a).total_cmp(&gap(*b)));
        from.truncate(STARTS);
        let mut out = Vec::new();
        for k in from {
            let (mut p, mut best, mut h) = (at(k), f64::INFINITY, 1.0 / (n - 1) as f64);
            while h > 1e-10 {
                let around: Vec<P3> = (0..27).map(|m| [m % 3, m / 3 % 3, m / 9]).map(|d| std::array::from_fn(|a| (p[a] + (d[a] as f64 - 1.0) * h).clamp(0.0, 1.0))).collect();
                let near = self.gaps(&around);
                let k = (0..27).filter(|i| near[*i].is_finite()).min_by(|a, b| near[*a].abs().total_cmp(&near[*b].abs())).unwrap_or(13);
                if near[k].abs() < best {
                    (p, best) = (around[k], near[k].abs());
                }
                if k == 13 || !(near[k].abs() < near[13].abs()) {
                    h *= 0.5;
                }
            }
            if best <= close {
                out.extend(self.points(&[p]));
            }
        }
        out
    }
}

/// 辺（箱の中の 0〜1 の座標の両端）の上の $q_w=c$ の点を詰めて、(箱の中の座標, F の値) を返す。両端が同じなら、その点
fn settle(probe: &Probe, edges: &[(P3, P3)]) -> Vec<(P3, Vec<f64>)> {
    let ends = |second: bool| probe.gaps(&edges.iter().map(|e| if second { e.1 } else { e.0 }).collect::<Vec<_>>());
    let mut span: Vec<[f64; 4]> = ends(false).into_iter().zip(ends(true)).map(|(u, v)| [0.0, 1.0, u, v]).collect();
    // 前に動かした端（0 が始めの端）。同じ端が続けて動いたら、残った端の値を半分にする（イリノイ法。はさみうちが片側に張り付かない）
    let mut moved: Vec<Option<usize>> = vec![None; span.len()];
    let mut last = Vec::new();
    for _ in 0..10 {
        // 割線の点。符号が変わっていなければ（標本の丸めの差）真ん中
        let ts: Vec<f64> = span.iter().map(|s| if s[2] * s[3] < 0.0 { s[0] - s[2] * (s[1] - s[0]) / (s[3] - s[2]) } else { 0.5 * (s[0] + s[1]) }).collect();
        let ps: Vec<P3> = edges.iter().zip(&ts).map(|(e, t)| mix(e, *t)).collect();
        let values = probe.points(&ps);
        for (((s, side), t), v) in span.iter_mut().zip(&mut moved).zip(&ts).zip(&values) {
            let g = probe.gap(v);
            if s[2] * s[3] >= 0.0 || !g.is_finite() {
                continue;
            }
            if g == 0.0 {
                *s = [*t, *t, 0.0, 0.0];
                continue;
            }
            let end = usize::from((g < 0.0) != (s[2] < 0.0));
            (s[end], s[2 + end]) = (*t, g);
            if *side == Some(end) {
                s[3 - end] *= 0.5;
            }
            *side = Some(end);
        }
        last = ps.into_iter().zip(values).collect();
    }
    last
}
