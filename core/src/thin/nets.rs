//! 格子より細い所も落とさない、面 $G=0$ の張り方。
//!
//! 1. 面が通るかもしれないマス（区間の計算で 0 をまたぐ立方体）だけを残す
//! 2. マスの辺・四角・中に、角と符号の違う点が隠れていれば、そのいちばん深い点を頂点にする。隠れていなければ、四角と中の頂点は真ん中
//! 3. マスを「中の頂点と、四角ごとの扇形の三角形」の四面体に分け、四面体の辺の上の G = 0 の点で面を張る。
//!    隣のマスとは、角・辺・四角の頂点を共有するので、すき間は無い。まっすぐな細い管は、管の中の頂点をつないだ線を囲む細長い三角形になる
//! 4. 面の向きが大きく変わる辺を割り、真ん中の点を G = 0 の上へ寄せる（管のまわりの丸み）
//!
//! マスが粗すぎて、見つけてある細い所（`lost`）が入らなければ、マスを半分にしてやり直す

use super::find::{dive, Place};
use super::slope::Slopes;
use super::{dot, lerp, norm, sub, Near, P3};
use crate::adaptive::HashMap;
use crate::eval::Program;
use crate::mesh::{Domain, Mesh};
use crate::system::{gradients, values_of};

/// 1 辺を分ける数（はじめ）
const FIRST: usize = 20;
/// 1 度に扱うマスの数の上限（面の通るものだけ）
const CUBES: usize = 24_000;
/// 三角形の数の上限
const TRIANGLES: usize = 600_000;
/// 辺の両端の面の向きのなす角がこれより大きければ割る（18°）
const TURN: f64 = 0.951;
/// 割る回数の上限
const ROUNDS: usize = 8;

/// 面 $G=0$ の全体。`h` は元の格子の 1 マス、`lost` は面の上の点で、元の面の近くに無いものと、そこでの細さ。作れなければ None
pub(crate) fn build(g: &Program, slopes: &Slopes, dom: Domain, h: f64, lost: &[(P3, f64)]) -> Option<Mesh> {
    // 格子の面が、きりのよい座標（管の軸など）に乗らないように、少しずらして広げる
    let (mut lo, mut hi) = (dom.lo, dom.hi);
    for (a, (l, r)) in [(0.913, 1.247), (1.171, 0.871), (1.039, 1.323)].into_iter().enumerate() {
        let step = (dom.hi[a] - dom.lo[a]) / FIRST as f64;
        lo[a] -= l * h.min(step);
        hi[a] += r * h.min(step);
    }
    let mut best: Option<(usize, Mesh)> = None;
    let mut n = FIRST;
    while let Some(cubes) = live_cubes(slopes, lo, hi, n) {
        let Some((m, broken)) = tetra_net(g, slopes, lo, hi, n, &cubes) else { break };
        let missed = Near::new(&m, lost, h).missed(&m, 0.75).len() + broken;
        if best.as_ref().is_none_or(|b| missed < b.0) {
            best = Some((missed, m));
        }
        if best.as_ref().is_some_and(|b| b.0 == 0) {
            break;
        }
        n *= 2;
    }
    let (missed, mut m) = best?;
    if missed > 0 {
        super::mark_unsure();
    }
    if m.indices.is_empty() {
        return None;
    }
    round_off(&mut m, g, h);
    Some(m)
}

/// 面が通るかもしれないマスの番号。多すぎるか、値の範囲の分からないマスがあれば None
fn live_cubes(slopes: &Slopes, lo: P3, hi: P3, n: usize) -> Option<Vec<[usize; 3]>> {
    let at = |a: usize, k: usize| lo[a] + (hi[a] - lo[a]) * k as f64 / n as f64;
    let mut level = vec![([0usize; 3], [n; 3])];
    loop {
        let mut next = Vec::new();
        let mut done = true;
        for (l, r) in level {
            let live = match slopes.bound([0, 1, 2].map(|a| at(a, l[a])), [0, 1, 2].map(|a| at(a, r[a]))) {
                Some(b) => b.value.lo <= 0.0 && b.value.hi >= 0.0,
                None if (0..3).all(|a| r[a] - l[a] == 1) => return None,
                None => true,
            };
            if !live {
                continue;
            }
            let mut parts = vec![(l, r)];
            for a in 0..3 {
                if r[a] - l[a] > 1 {
                    done = false;
                    let m = (l[a] + r[a]) / 2;
                    parts = parts
                        .into_iter()
                        .flat_map(|(l, r)| {
                            let (mut r1, mut l2) = (r, l);
                            r1[a] = m;
                            l2[a] = m;
                            [(l, r1), (l2, r)]
                        })
                        .collect();
                }
            }
            next.extend(parts);
        }
        if next.len() > CUBES * if done { 1 } else { 8 } {
            return None;
        }
        level = next;
        if done {
            return Some(level.into_iter().map(|c| c.0).collect());
        }
    }
}

/// 頂点（位置と値）
#[derive(Default)]
struct Verts {
    at: Vec<P3>,
    value: Vec<f64>,
}

impl Verts {
    fn add(&mut self, p: P3, v: f64) -> u32 {
        self.at.push(p);
        self.value.push(v);
        (self.at.len() - 1) as u32
    }

    fn inside(&self, k: u32) -> bool {
        self.value[k as usize] <= 0.0
    }
}

/// 箱の列のうち、角の符号がそろっているのに、反対の符号の点が隠れているかもしれないもので、いちばん深い点（箱の内側へ少し寄せる）を探す。
/// `hint` は箱ごとの探し始める点（u）
fn buried(g: &Program, slopes: &Slopes, boxes: &[(P3, P3, bool, [f64; 3])]) -> Vec<Option<(P3, f64)>> {
    let mut places = Vec::new();
    let mut from = Vec::new();
    for (k, &(lo, hi, inside, start)) in boxes.iter().enumerate() {
        let Some(b) = slopes.bound(lo, hi) else { continue };
        let free = |a: usize| hi[a] > lo[a];
        let away = if inside { b.value.hi <= 0.0 } else { b.value.lo > 0.0 };
        if away || (0..3).any(|a| free(a) && b.slope[a].has_sign()) {
            // 値が増えるだけの向きがあっても、四角・立方体では縁の上に隠れることがあるが、縁の点は縁として先に見つける
            continue;
        }
        let mut p = Place::of_box(lo, hi, if inside { -1.0 } else { 1.0 });
        p.start = start;
        places.push(p);
        from.push(k);
    }
    let mut out = vec![None; boxes.len()];
    let found: Vec<(usize, P3)> = dive(g, &places, false)
        .into_iter()
        .enumerate()
        .filter(|(_, (_, v))| *v < 0.0)
        .map(|(j, (u, _))| (j, places[j].at(u.map(|x| x.clamp(1e-4, 1.0 - 1e-4)))))
        .collect();
    let v = values_of(g)(&found.iter().map(|f| f.1).collect::<Vec<_>>());
    for ((j, p), v) in found.into_iter().zip(v) {
        if places[j].sign * v < 0.0 {
            out[from[j]] = Some((p, v));
        }
    }
    out
}

/// 四面体の網で張った面（角ばったまま。頂点は G = 0 の上）と、四角を通り抜ける細い形が、マスの中の頂点とつながらなかった所の数
fn tetra_net(g: &Program, slopes: &Slopes, lo: P3, hi: P3, n: usize, cubes: &[[usize; 3]]) -> Option<(Mesh, usize)> {
    let m = n + 1;
    let id = |q: [usize; 3]| q[0] + m * (q[1] + m * q[2]);
    let pos = |q: [usize; 3]| [0, 1, 2].map(|a| lo[a] + (hi[a] - lo[a]) * q[a] as f64 / n as f64);
    let step = |q: [usize; 3], a: usize| {
        let mut r = q;
        r[a] += 1;
        r
    };
    let mut verts = Verts::default();
    // 角
    let mut corner: HashMap<usize, u32> = Default::default();
    let mut list: Vec<[usize; 3]> = Vec::new();
    let mut edges: Vec<([usize; 3], usize)> = Vec::new();
    let mut faces: Vec<([usize; 3], usize)> = Vec::new();
    let mut edge_at: HashMap<(usize, usize), usize> = Default::default();
    let mut face_at: HashMap<(usize, usize), usize> = Default::default();
    for &c in cubes {
        for k in 0..8 {
            let q = [0, 1, 2].map(|a| c[a] + (k >> a & 1));
            corner.entry(id(q)).or_insert_with(|| {
                list.push(q);
                (list.len() - 1) as u32
            });
            for a in 0..3 {
                if k >> a & 1 == 0 {
                    edge_at.entry((id(q), a)).or_insert_with(|| {
                        edges.push((q, a));
                        edges.len() - 1
                    });
                }
            }
        }
        for a in 0..3 {
            for q in [c, step(c, a)] {
                face_at.entry((id(q), a)).or_insert_with(|| {
                    faces.push((q, a));
                    faces.len() - 1
                });
            }
        }
    }
    let pts: Vec<P3> = list.iter().map(|&q| pos(q)).collect();
    let v = values_of(g)(&pts);
    if v.iter().any(|x| !x.is_finite()) {
        return None;
    }
    for (p, v) in pts.into_iter().zip(v) {
        verts.add(p, v);
    }
    // 辺: 両端の符号がそろった辺の中に隠れた点
    let ends: Vec<(u32, u32)> = edges.iter().map(|&(q, a)| (corner[&id(q)], corner[&id(step(q, a))])).collect();
    let asked: Vec<usize> = (0..edges.len()).filter(|&k| verts.inside(ends[k].0) == verts.inside(ends[k].1)).collect();
    let boxes: Vec<_> = asked.iter().map(|&k| (verts.at[ends[k].0 as usize], verts.at[ends[k].1 as usize], verts.inside(ends[k].0), [0.5; 3])).collect();
    let mut on_edge: Vec<Option<u32>> = vec![None; edges.len()];
    for (&k, f) in asked.iter().zip(buried(g, slopes, &boxes)) {
        on_edge[k] = f.map(|(p, v)| verts.add(p, v));
    }
    // 四角: 角の符号がそろい、中に隠れた点があればその点、無ければ真ん中
    let others = |a: usize| ((a + 1) % 3, (a + 2) % 3);
    let ring = |q: [usize; 3], a: usize| {
        let (u, w) = others(a);
        let c = [q, step(q, u), step(step(q, u), w), step(q, w)].map(|r| corner[&id(r)]);
        let e = [(q, u), (step(q, u), w), (step(q, w), u), (q, w)].map(|(r, b)| on_edge[edge_at[&(id(r), b)]]);
        (c, e)
    };
    let uniform = |verts: &Verts, c: &[u32]| c.iter().all(|&k| verts.inside(k) == verts.inside(c[0]));
    let mean = |verts: &Verts, l: &[u32]| {
        let s = l.iter().fold([0.0; 3], |s: P3, &k| [0, 1, 2].map(|x| s[x] + verts.at[k as usize][x]));
        s.map(|x| x / l.len() as f64)
    };
    // 箱の中の点を u に直す（幅のある向きだけを詰めて並べる）
    let as_u = |lo: P3, hi: P3, p: P3| {
        let mut u = [0.5; 3];
        for (k, a) in (0..3).filter(|&a| hi[a] > lo[a]).enumerate() {
            u[k] = (p[a] - lo[a]) / (hi[a] - lo[a]);
        }
        u
    };
    let mut boxes = Vec::new();
    let mut asked = Vec::new();
    for (k, &(q, a)) in faces.iter().enumerate() {
        let (c, e) = ring(q, a);
        let special: Vec<u32> = e.iter().flatten().copied().collect();
        // 角がすき間の中にたまたま入ると、角の符号はそろわない。辺に隠れた点があれば、そこと同じ側の深い点を探す
        if uniform(&verts, &c) || !special.is_empty() {
            let (l, r) = (verts.at[c[0] as usize], verts.at[c[2] as usize]);
            let start = if special.is_empty() { [0.5; 3] } else { as_u(l, r, mean(&verts, &special)) };
            boxes.push((l, r, special.first().map_or(verts.inside(c[0]), |&s| !verts.inside(s)), start));
            asked.push(k);
        }
    }
    let mut on_face: Vec<Option<(P3, f64)>> = vec![None; faces.len()];
    let mut face_special = vec![false; faces.len()];
    for (&k, f) in asked.iter().zip(buried(g, slopes, &boxes)) {
        face_special[k] = f.is_some();
        on_face[k] = f;
    }
    let rest: Vec<usize> = (0..faces.len()).filter(|&k| on_face[k].is_none()).collect();
    let mids: Vec<P3> = rest.iter().map(|&k| mean(&verts, &ring(faces[k].0, faces[k].1).0)).collect();
    for ((k, p), v) in rest.into_iter().zip(&mids).zip(values_of(g)(&mids)) {
        on_face[k] = Some((*p, v));
    }
    let on_face: Vec<u32> = on_face.into_iter().map(|f| f.map(|(p, v)| verts.add(p, v))).collect::<Option<_>>()?;
    // 立方体の中
    let sides = |c: [usize; 3]| [(c, 0), (step(c, 0), 0), (c, 1), (step(c, 1), 1), (c, 2), (step(c, 2), 2)];
    let eight = |c: [usize; 3]| [0usize, 1, 2, 3, 4, 5, 6, 7].map(|k| corner[&id([0, 1, 2].map(|a| c[a] + (k >> a & 1)))]);
    let mut boxes = Vec::new();
    let mut asked = Vec::new();
    for (k, &c) in cubes.iter().enumerate() {
        let e = eight(c);
        {
            let (l, r) = (verts.at[e[0] as usize], verts.at[e[7] as usize]);
            let mut special: Vec<u32> = sides(c).iter().map(|&(q, a)| face_at[&(id(q), a)]).filter(|&f| face_special[f]).map(|f| on_face[f]).collect();
            if special.is_empty() {
                special = sides(c).iter().flat_map(|&(q, a)| ring(q, a).1).flatten().collect();
            }
            if !uniform(&verts, &e) && special.is_empty() {
                continue;
            }
            let start = if special.is_empty() { [0.5; 3] } else { as_u(l, r, mean(&verts, &special)) };
            boxes.push((l, r, special.first().map_or(verts.inside(e[0]), |&s| !verts.inside(s)), start));
            asked.push(k);
        }
    }
    let mut center: Vec<Option<(P3, f64)>> = vec![None; cubes.len()];
    for (&k, f) in asked.iter().zip(buried(g, slopes, &boxes)) {
        center[k] = f;
    }
    let rest: Vec<usize> = (0..cubes.len()).filter(|&k| center[k].is_none()).collect();
    let mids: Vec<P3> = rest.iter().map(|&k| mean(&verts, &eight(cubes[k]))).collect();
    for ((k, p), v) in rest.into_iter().zip(&mids).zip(values_of(g)(&mids)) {
        center[k] = Some((*p, v));
    }
    let center: Vec<u32> = center.into_iter().map(|f| f.map(|(p, v)| verts.add(p, v))).collect::<Option<_>>()?;
    if verts.value.iter().any(|v| !v.is_finite()) {
        return None;
    }
    // 四角で見つけた点から、マスの中の頂点までの線が、細い形の中を通っているか（曲がった管では、マスが粗いと外へ出る）
    let mut line: Vec<P3> = Vec::new();
    let mut want: Vec<bool> = Vec::new();
    for (k, &c) in cubes.iter().enumerate() {
        if !uniform(&verts, &eight(c)) {
            continue;
        }
        for (q, a) in sides(c) {
            let f = face_at[&(id(q), a)];
            if face_special[f] {
                for s in 1..=8 {
                    line.push(lerp(verts.at[on_face[f] as usize], verts.at[center[k] as usize], s as f64 / 8.0));
                    want.push(verts.inside(on_face[f]));
                }
            }
        }
    }
    let through = values_of(g)(&line);
    let broken = (0..line.len() / 8).filter(|&k| (8 * k..8 * k + 8).any(|i| (through[i] <= 0.0) != want[i])).count();
    // 四面体ごとの三角形（頂点は、辺の両端の番号）
    let mut cut: HashMap<(u32, u32), u32> = Default::default();
    let mut pairs: Vec<(u32, u32)> = Vec::new();
    let mut tris: Vec<[u32; 3]> = Vec::new();
    let mut outward: Vec<P3> = Vec::new();
    for (k, &c) in cubes.iter().enumerate() {
        for (q, a) in sides(c) {
            let f = on_face[face_at[&(id(q), a)]];
            let (cs, es) = ring(q, a);
            let mut round: Vec<u32> = Vec::with_capacity(8);
            for i in 0..4 {
                round.push(cs[i]);
                round.extend(es[i]);
            }
            for i in 0..round.len() {
                let tet = [center[k], f, round[i], round[(i + 1) % round.len()]];
                let (ins, outs): (Vec<u32>, Vec<u32>) = tet.iter().partition(|&&v| verts.inside(v));
                if ins.is_empty() || outs.is_empty() {
                    continue;
                }
                let mut point = |a: u32, b: u32| {
                    *cut.entry((a, b)).or_insert_with(|| {
                        pairs.push((a, b));
                        (pairs.len() - 1) as u32
                    })
                };
                let poly: Vec<u32> = match (ins.as_slice(), outs.as_slice()) {
                    (&[a], o) => o.iter().map(|&b| point(a, b)).collect(),
                    (i, &[b]) => i.iter().map(|&a| point(a, b)).collect(),
                    (&[a, b], &[c, d]) => vec![point(a, c), point(a, d), point(b, d), point(b, c)],
                    _ => continue,
                };
                let toward = sub(mean(&verts, &outs), mean(&verts, &ins));
                for t in 1..poly.len() - 1 {
                    tris.push([poly[0], poly[t], poly[t + 1]]);
                    outward.push(toward);
                }
            }
        }
        if tris.len() > TRIANGLES {
            return None;
        }
    }
    let ends: Vec<(P3, P3, f64, f64)> =
        pairs.iter().map(|&(a, b)| (verts.at[a as usize], verts.at[b as usize], verts.value[a as usize], verts.value[b as usize])).collect();
    let t = crate::system::edge_cuts(&ends, &mut values_of(g), 30);
    let points: Vec<P3> = ends.iter().zip(t).map(|(e, t)| lerp(e.0, e.1, t)).collect();
    let mut mesh = Mesh::default();
    for p in &points {
        mesh.positions.extend(crate::origin::p32(*p));
    }
    for (t, d) in tris.into_iter().zip(outward) {
        let [a, b, c] = t.map(|k| points[k as usize]);
        let (e, f) = (sub(b, a), sub(c, a));
        let n = [e[1] * f[2] - e[2] * f[1], e[2] * f[0] - e[0] * f[2], e[0] * f[1] - e[1] * f[0]];
        mesh.indices.extend(if dot(n, d) < 0.0 { [t[0], t[2], t[1]] } else { t });
    }
    Some((mesh, broken))
}

/// 単位の法線（G の増える向き。勾配が無ければ 0）
fn normals(g: &Program, pts: &[P3], h: f64) -> Vec<P3> {
    gradients(g, pts, 1e-6 * h)
        .into_iter()
        .map(|d| {
            let l = norm(d);
            if l > 0.0 && l.is_finite() { d.map(|x| x / l) } else { [0.0; 3] }
        })
        .collect()
}

/// 面の向きが大きく変わる辺を割り、真ん中の点を面の上へ寄せる。法線も付ける
fn round_off(mesh: &mut Mesh, g: &Program, h: f64) {
    let mut at: Vec<P3> = mesh.positions.chunks_exact(3).map(crate::origin::abs3).collect();
    let mut nrm = normals(g, &at, h);
    let mut tris: Vec<[u32; 3]> = mesh.indices.chunks_exact(3).map(|t| [t[0], t[1], t[2]]).collect();
    let tiny = 1e-6 * h;
    for round in 0..ROUNDS {
        // なめらかな面なら、割るたびに角は半分ほどになる。それより大きく残る所は折れ目なので、もう割らない
        let crease = (1.5 * std::f64::consts::PI * 0.5f64.powi(round as i32)).min(std::f64::consts::PI).cos();
        let mut seen: HashMap<(u32, u32), Option<u32>> = Default::default();
        let mut ask: Vec<(u32, u32)> = Vec::new();
        for t in &tris {
            for k in 0..3 {
                let (a, b) = (t[k].min(t[(k + 1) % 3]), t[k].max(t[(k + 1) % 3]));
                if a == b || seen.contains_key(&(a, b)) {
                    continue;
                }
                seen.insert((a, b), None);
                let (na, nb) = (nrm[a as usize], nrm[b as usize]);
                let turn = dot(na, nb);
                // 向きがほとんど逆の 2 点（管を突き抜ける辺）は、寄せる向きが決まらない
                if turn < TURN && turn > crease.max(-0.9) && norm(na) > 0.5 && norm(nb) > 0.5 && norm(sub(at[a as usize], at[b as usize])) > tiny {
                    ask.push((a, b));
                }
            }
        }
        if ask.is_empty() || tris.len() + 3 * ask.len() > TRIANGLES {
            break;
        }
        let mids: Vec<P3> = ask.iter().map(|&(a, b)| lerp(at[a as usize], at[b as usize], 0.5)).collect();
        let dirs: Vec<P3> = ask
            .iter()
            .map(|&(a, b)| {
                let s = [0, 1, 2].map(|c| nrm[a as usize][c] + nrm[b as usize][c]);
                let l = norm(s).max(1e-9);
                s.map(|x| x / l)
            })
            .collect();
        let long: Vec<f64> = ask.iter().map(|&(a, b)| norm(sub(at[a as usize], at[b as usize]))).collect();
        let put = onto_along(g, &mids, &dirs, &long);
        let mut made = 0;
        for (e, p) in ask.iter().zip(put) {
            if let Some(p) = p {
                at.push(p);
                seen.insert(*e, Some((at.len() - 1) as u32));
                made += 1;
            }
        }
        if made == 0 {
            break;
        }
        let first = nrm.len();
        nrm.extend(normals(g, &at[first..], h));
        let mut next = Vec::with_capacity(tris.len() + 3 * made);
        for t in tris {
            let m = [0, 1, 2].map(|k| seen.get(&(t[k].min(t[(k + 1) % 3]), t[k].max(t[(k + 1) % 3]))).copied().flatten());
            next.extend(crate::hidden_cuts::pieces(t, m));
        }
        tris = next;
    }
    mesh.positions = at.iter().flat_map(|p| crate::origin::p32(*p)).collect();
    // 32 ビットに丸めて重なった頂点の、面積の無い三角形は除く
    let same = |a: u32, b: u32| mesh.positions[3 * a as usize..][..3] == mesh.positions[3 * b as usize..][..3];
    mesh.indices = tris.into_iter().filter(|t| !(same(t[0], t[1]) || same(t[1], t[2]) || same(t[2], t[0]))).flatten().collect();
    crate::mesh::compute_normals(mesh);
    for (k, n) in nrm.iter().enumerate() {
        if norm(*n) > 0.5 {
            for c in 0..3 {
                mesh.normals[3 * k + c] = n[c] as f32;
            }
        }
    }
}

/// 点 `p` を通る向き `d` の直線の上で、G が負から正に変わる、いちばん近い点（`long` の 0.75 倍まで）。無ければ None
fn onto_along(g: &Program, pts: &[P3], dirs: &[P3], long: &[f64]) -> Vec<Option<P3>> {
    let mut value = values_of(g);
    let v = value(pts);
    let go = |k: usize, t: f64| [0, 1, 2].map(|c| pts[k][c] + t * dirs[k][c]);
    // 中なら外へ、外なら中へ、少しずつ離れて探す
    let mut open: Vec<usize> = (0..pts.len()).filter(|&k| v[k].is_finite()).collect();
    let mut last: Vec<(P3, f64)> = pts.iter().copied().zip(v.iter().copied()).collect();
    let mut ends = Vec::new();
    let mut from = Vec::new();
    for s in 1..=12 {
        let try_at: Vec<P3> = open.iter().map(|&k| go(k, if v[k] <= 0.0 { 1.0 } else { -1.0 } * 0.0625 * s as f64 * long[k])).collect();
        let w = value(&try_at);
        let mut rest = Vec::new();
        for ((&k, q), w) in open.iter().zip(try_at).zip(w) {
            if !w.is_finite() {
                continue;
            }
            if (w <= 0.0) != (v[k] <= 0.0) {
                let (a, b) = if w <= 0.0 { ((q, w), last[k]) } else { (last[k], (q, w)) };
                ends.push((a.0, b.0, a.1, b.1));
                from.push(k);
            } else {
                last[k] = (q, w);
                rest.push(k);
            }
        }
        open = rest;
        if open.is_empty() {
            break;
        }
    }
    let t = crate::system::edge_cuts(&ends, &mut value, 24);
    let mut out = vec![None; pts.len()];
    for ((k, e), t) in from.into_iter().zip(ends).zip(t) {
        out[k] = Some(lerp(e.0, e.1, t));
    }
    out
}
