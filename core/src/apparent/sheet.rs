//! 媒介変数 3 つの図形 $F:B\to\mathbb R^4$ の断面 $\{(q_x,q_y,q_z)\mid q_w=c\}$（文書 16 の AC4 の、媒介変数 3 つのもの）。
//!
//! 断面は、媒介変数の箱の中の曲面 $q_w(F(p))=c$ を $F$ で写した面。標本の格子を四面体に分けて $q_w-c$ の符号の変わる辺の点を取り（マーチング四面体法）、
//! 点は割線で式の上へ寄せる。
//!
//! 値がちょうど 0 の格子点は、正・負のどちらにも入れずに扱う: 箱の面の上だけで $q_w=c$ になる図形（$(\cos a\cos b,\cos a\sin b,\sin a\cos c,\sin a\sin c)$、
//! $0\le c\le\pi$ の $w=0$）は、符号の変わる辺が無いので、3 つの角が全部 0 の三角形をそのまま面にする

use super::{row_at, Source};
use crate::eval::{Program, ProgramSet};
use crate::mesh::{Domain, Mesh, View, ViewRow};
use std::collections::{HashMap, HashSet};

/// 立方体を 6 つの四面体に分ける（角の番号はビットで x, y, z。どの面の対角線もとなりの立方体と合う）
const TETS: [[usize; 4]; 6] = [[0, 1, 3, 7], [0, 1, 5, 7], [0, 2, 3, 7], [0, 2, 6, 7], [0, 4, 5, 7], [0, 4, 6, 7]];

/// 標本（回した 4 次元の点。t₁ がいちばん速い (div + 1)³ 個）から断面の面を作る
pub(super) fn section(src: &Source, progs: &[Program], pts: &[[f64; 4]], row: &ViewRow, value: f64, view: &View, dom: Domain) -> Mesh {
    let n = src.div + 1;
    let size = pts.iter().map(|p| (p[3] - value).abs()).filter(|v| v.is_finite()).fold(0.0, f64::max);
    // 標本は f32 なので、その丸めより小さい値は 0 とみなす
    let level = |k: usize| {
        let v = pts[k][3] - value;
        if v.abs() <= 1e-6 * size.max(value.abs()) { 0.0 } else { v }
    };
    let at = |k: usize| [k % n, k / n % n, k / n / n].map(|i| i as f64 / src.div as f64);
    // 面の点: 格子点か、辺の上の点
    let mut points: Vec<(usize, usize)> = Vec::new();
    let mut known: HashMap<(usize, usize), u32> = HashMap::new();
    let mut point = |a: usize, b: usize| -> u32 {
        let key = (a.min(b), a.max(b));
        *known.entry(key).or_insert_with(|| {
            points.push(key);
            points.len() as u32 - 1
        })
    };
    let mut faces: Vec<([u32; 3], [usize; 2])> = Vec::new();
    let mut flat: HashSet<[usize; 3]> = HashSet::new();
    for cell in 0..src.div.pow(3) {
        let c = [cell % src.div, cell / src.div % src.div, cell / src.div / src.div];
        let corner = |b: usize| (c[0] + (b & 1)) + n * ((c[1] + (b >> 1 & 1)) + n * (c[2] + (b >> 2)));
        let sign = |b: usize| level(corner(b));
        let all: [f64; 8] = std::array::from_fn(sign);
        if all.iter().all(|v| *v > 0.0) || all.iter().all(|v| *v < 0.0) {
            continue;
        }
        for t in TETS {
            if t.iter().any(|&b| !pts[corner(b)].iter().all(|v| v.is_finite())) {
                continue;
            }
            let pick = |f: &dyn Fn(f64) -> bool| -> Vec<usize> { t.iter().filter(|&&b| f(all[b])).map(|&b| corner(b)).collect() };
            let (low, zero, high) = (pick(&|v| v < 0.0), pick(&|v| v == 0.0), pick(&|v| v > 0.0));
            // 面の向きは、値の小さい側から大きい側へ
            match (low.as_slice(), zero.as_slice(), high.as_slice()) {
                ([one], &[p, q, r], []) | ([], &[p, q, r], [one]) => {
                    let mut key = [p, q, r];
                    key.sort_unstable();
                    if flat.insert(key) {
                        faces.push((key.map(|k| point(k, k)), if low.is_empty() { [p, *one] } else { [*one, p] }));
                    }
                }
                ([a], &[p, q], [b]) => faces.push(([point(p, p), point(q, q), point(*a, *b)], [*a, *b])),
                (l, &[p], h) if !l.is_empty() && !h.is_empty() => {
                    let cross: Vec<u32> = l.iter().flat_map(|a| h.iter().map(|b| (*a, *b))).map(|(a, b)| point(a, b)).collect();
                    faces.push(([point(p, p), cross[0], cross[1]], [l[0], h[0]]));
                }
                (l, [], h) if !l.is_empty() && !h.is_empty() => {
                    if let (&[a, b], &[u, v]) = (l, h) {
                        let q = [point(a, u), point(a, v), point(b, v), point(b, u)];
                        faces.push(([q[0], q[1], q[2]], [a, u]));
                        faces.push(([q[0], q[2], q[3]], [a, u]));
                    } else {
                        let q: Vec<u32> = l.iter().flat_map(|a| h.iter().map(|b| (*a, *b))).map(|(a, b)| point(a, b)).collect();
                        faces.push(([q[0], q[1], q[2]], [l[0], h[0]]));
                    }
                }
                _ => {}
            }
        }
    }
    let places = settle(src, progs, row, value, &points.iter().map(|&(a, b)| (at(a), at(b))).collect::<Vec<_>>());

    // 式の点 → 画面の点。表示範囲から大きく外れた点は使わない（[`crate::mesh::project`] と同じ）
    let near = |p: &[f64; 3]| (0..3).all(|a| p[a].is_finite() && p[a] >= 2.0 * dom.lo[a] - dom.hi[a] && p[a] <= 2.0 * dom.hi[a] - dom.lo[a]);
    let shown: Vec<[f64; 3]> = places.iter().map(|(_, p)| view.apply(p)).collect();
    let mut mesh = Mesh { positions: shown.iter().flat_map(|p| crate::origin::p32(if near(p) { *p } else { [0.0; 3] })).collect(), ..Default::default() };
    let width = (0..3).map(|a| dom.hi[a] - dom.lo[a]).fold(0.0, f64::max);
    let minus = |a: [f64; 3], b: [f64; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let cross = |a: [f64; 3], b: [f64; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    for (f, [from, to]) in faces {
        let q = f.map(|k| shown[k as usize]);
        if !q.iter().all(near) {
            continue;
        }
        // 1 点・1 本の線につぶれた三角形
        let s = cross(minus(q[1], q[0]), minus(q[2], q[0]));
        if s.iter().map(|v| v * v).sum::<f64>().sqrt() <= 1e-10 * width * width {
            continue;
        }
        let p = f.map(|k| places[k as usize].0);
        let (m, up) = (cross(minus(p[1], p[0]), minus(p[2], p[0])), minus(at(to), at(from)));
        let turned = m[0] * up[0] + m[1] * up[1] + m[2] * up[2] < 0.0;
        mesh.indices.extend(if turned { [f[0], f[2], f[1]] } else { f });
    }
    crate::mesh::compute_normals(&mut mesh);
    mesh
}

/// 辺（箱の中の 0〜1 の座標の両端）の上の $q_w=c$ の点を詰めて、(箱の中の座標, F の値) を返す。両端が同じなら、その点
fn settle(src: &Source, progs: &[Program], row: &ViewRow, value: f64, edges: &[([f64; 3], [f64; 3])]) -> Vec<([f64; 3], Vec<f64>)> {
    let set = ProgramSet::new(progs);
    let dims = src.dims.max(1);
    let eval = |ps: &[[f64; 3]]| -> Vec<Vec<f64>> {
        let cols: Vec<Vec<f64>> = (0..3).map(|a| ps.iter().map(|p| src.ranges[a].0 + (src.ranges[a].1 - src.ranges[a].0) * p[a]).collect()).collect();
        let inputs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
        let mut out = Vec::with_capacity(ps.len() * dims);
        set.eval_points(&inputs, ps.len(), &mut out);
        out.chunks_exact(dims).map(<[f64]>::to_vec).collect()
    };
    let gap = |p: &Vec<f64>| row_at(row, p) - value;
    let mix = |(a, b): &([f64; 3], [f64; 3]), t: f64| -> [f64; 3] { std::array::from_fn(|k| a[k] + (b[k] - a[k]) * t) };
    let ends = |second: bool| eval(&edges.iter().map(|e| if second { e.1 } else { e.0 }).collect::<Vec<_>>()).iter().map(gap).collect::<Vec<f64>>();
    let mut span: Vec<[f64; 4]> = ends(false).into_iter().zip(ends(true)).map(|(u, v)| [0.0, 1.0, u, v]).collect();
    // 前に動かした端（0 が始めの端）。同じ端が続けて動いたら、残った端の値を半分にする（イリノイ法。はさみうちが片側に張り付かない）
    let mut moved: Vec<Option<usize>> = vec![None; span.len()];
    let mut last = Vec::new();
    for _ in 0..10 {
        // 割線の点。符号が変わっていなければ（標本の丸めの差）真ん中
        let ts: Vec<f64> = span.iter().map(|s| if s[2] * s[3] < 0.0 { s[0] - s[2] * (s[1] - s[0]) / (s[3] - s[2]) } else { 0.5 * (s[0] + s[1]) }).collect();
        let ps: Vec<[f64; 3]> = edges.iter().zip(&ts).map(|(e, t)| mix(e, *t)).collect();
        let values = eval(&ps);
        for (((s, side), t), v) in span.iter_mut().zip(&mut moved).zip(&ts).zip(&values) {
            let g = gap(v);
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
