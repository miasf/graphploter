//! いくつかの式が同時に 0 になる所（交わる線・点）を描く。
//!
//! 2 つの式 $F_1 = F_2 = 0$ の線は、$F_1 = 0$ の面のメッシュの上で $F_2$ の等高線（値 0）を取り出し、
//! ニュートン法で 2 つの面の上へ寄せて作る（[`intersection_curve`]）。寄らない点（`tan` の極の偽の線など）は捨てる。
//! 3 つ以上の式の点は、はじめの 2 つの線の上で 3 つ目の式の符号が変わる所から、全部の式の上へ寄せて作る（[`points_on_curve`]）。
//!
//! 今は、$A^2 + B^2 = 0$ のように式の形から「面にならず、線・点だけになる」と分かる陰関数に使う
//! （[`crate::eval::Program::common_zero_sets`]）。複素数の陰関数 $\operatorname{Re} F = \operatorname{Im} F = 0$・連立方程式の土台にもなる。

mod straight;
mod boxes;
mod high_contact;
pub(crate) mod overlap;
pub(crate) use high_contact::may_jump;

use crate::eval::{as_real, Program};
use crate::mesh::{self, Domain, Mesh, Refine};
use num_complex::Complex64 as C;

/// ニュートン法のくり返しの回数
const NEWTON_STEPS: usize = 6;

/// メッシュの上の等高線（値 0）: 三角形の辺のうち、両端の `values` の符号が違うものに、直線補間した点を 1 つ置く
/// （辺ごとに 1 つ。隣の三角形と共有する）。三角形の中で点がちょうど 2 つなら、線分で結ぶ。
/// 値がちょうど 0 の頂点は正の側とみなす。どちらかの端の値が有限でない辺には、点を置かない。
/// 戻り値は点と、線分（点の番号の組）
pub fn contour_on_mesh(positions: &[[f64; 3]], indices: &[u32], values: &[f64]) -> (Vec<[f64; 3]>, Vec<[usize; 2]>) {
    let mut at: crate::adaptive::HashMap<(u32, u32), usize> = Default::default();
    let mut points = Vec::new();
    let mut segs = Vec::new();
    for t in indices.chunks_exact(3) {
        let mut found = [0usize; 3];
        let mut count = 0;
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            let (fa, fb) = (values[a as usize], values[b as usize]);
            if !(fa.is_finite() && fb.is_finite()) || (fa < 0.0) == (fb < 0.0) {
                continue;
            }
            let key = (a.min(b), a.max(b));
            let id = *at.entry(key).or_insert_with(|| {
                let s = fa / (fa - fb);
                let (pa, pb) = (positions[a as usize], positions[b as usize]);
                points.push([0, 1, 2].map(|c| pa[c] + s * (pb[c] - pa[c])));
                points.len() - 1
            });
            found[count] = id;
            count += 1;
        }
        if count == 2 && found[0] != found[1] {
            segs.push([found[0], found[1]]);
        }
    }
    (points, segs)
}

/// 折れ線の並び（NaN の点で区切る。区切りが続くこと・無いこともある）を、線分（2 点と NaN の 9 個）ずつに分ける。長さの無い点（同じ点 2 つ）もそのまま
pub(crate) fn segments(line: &[f32]) -> Vec<[f32; 9]> {
    let pts: Vec<&[f32]> = line.chunks_exact(3).collect();
    pts.windows(2)
        .filter(|w| w.iter().all(|p| p.iter().all(|v| v.is_finite())))
        .map(|w| [w[0][0], w[0][1], w[0][2], w[1][0], w[1][1], w[1][2], f32::NAN, f32::NAN, f32::NAN])
        .collect()
}

/// 式 `prog`（変数は 3 つの座標）の、点ごとの値（実数でなければ NaN）
pub(crate) fn values_at(prog: &Program, cols: &[Vec<f64>; 3]) -> Vec<f64> {
    let mut out = vec![0.0; cols[0].len()];
    prog.eval_batch_real(&[&cols[0], &cols[1], &cols[2]], &mut out);
    out
}

/// 小さな連立 1 次方程式 $M x = b$（$m \times m$。部分ピボットのガウスの消去法）。解けなければ None
fn solve(mut m: Vec<Vec<f64>>, mut b: Vec<f64>) -> Option<Vec<f64>> {
    let n = b.len();
    for c in 0..n {
        let p = (c..n).max_by(|&i, &j| m[i][c].abs().total_cmp(&m[j][c].abs()))?;
        if m[p][c] == 0.0 || m[p][c].is_nan() {
            return None;
        }
        m.swap(c, p);
        b.swap(c, p);
        for r in c + 1..n {
            let k = m[r][c] / m[c][c];
            let (top, rest) = m.split_at_mut(r);
            for (x, y) in rest[0][c..].iter_mut().zip(&top[c][c..]) {
                *x -= k * y;
            }
            b[r] -= k * b[c];
        }
    }
    let mut x = vec![0.0; n];
    for c in (0..n).rev() {
        let s: f64 = (c + 1..n).map(|j| m[c][j] * x[j]).sum();
        x[c] = (b[c] - s) / m[c][c];
    }
    x.iter().all(|v| v.is_finite()).then_some(x)
}

/// 点を、式 `progs` がどれも 0 になる所へ寄せる（ニュートン法。式の数 m は 1 以上で、3 より多くてもよい）。
///
/// $J$ は $m \times 3$ のヤコビ行列（中心差分。幅は $10^{-5} h$）で、
/// $\mathbf p \leftarrow \mathbf p - J^\top (J J^\top + \lambda I)^{-1} \mathbf F(\mathbf p)$、$\lambda = 10^{-12} \operatorname{tr}(J J^\top)$。
/// 1 歩の長さは $h$ まで。[`NEWTON_STEPS`] 回くり返し、最後の 1 歩が $10^{-3} h$ 未満で、最初の位置から動いた距離が $1.5 h$ 未満で、
/// どの式の値も $10^{-4} h |\nabla F_k|$ 以下になった点を「寄った」とする（寄らなければ None）。
/// 途中で値が有限でなくなった点も None
pub fn newton_onto(progs: &[&Program], points: &[[f64; 3]], h: f64) -> Vec<Option<[f64; 3]>> {
    newton_onto_in(progs, points, h, 3)
}

/// [`newton_onto`] で、はじめの `dims` 個の座標だけを動かす版（2D 表示では横・奥の 2 つ。縦の座標は 0 のまま）
pub fn newton_onto_in(progs: &[&Program], points: &[[f64; 3]], h: f64, dims: usize) -> Vec<Option<[f64; 3]>> {
    let m = progs.len();
    let d = 1e-5 * h;
    let mut cur: Vec<[f64; 3]> = points.to_vec();
    let mut alive: Vec<bool> = vec![true; points.len()];
    let mut last_step = vec![f64::INFINITY; points.len()];
    let mut residual_ok = vec![false; points.len()];
    for step in 0..=NEWTON_STEPS {
        let active: Vec<usize> = (0..cur.len()).filter(|&k| alive[k]).collect();
        if active.is_empty() {
            break;
        }
        // 点ごとに 7 点（中心と、各軸の ±）
        let mut cols: [Vec<f64>; 3] = Default::default();
        for &k in &active {
            for s in 0..7 {
                for (c, col) in cols.iter_mut().enumerate() {
                    let off = if s > 0 && (s - 1) / 2 == c { if s % 2 == 1 { d } else { -d } } else { 0.0 };
                    col.push(cur[k][c] + off);
                }
            }
        }
        let vals: Vec<Vec<f64>> = progs.iter().map(|p| values_at(p, &cols)).collect();
        for (j, &k) in active.iter().enumerate() {
            let f: Vec<f64> = (0..m).map(|i| vals[i][7 * j]).collect();
            let jac: Vec<[f64; 3]> = (0..m)
                .map(|i| {
                    [0, 1, 2].map(|c| {
                        if c < dims {
                            (vals[i][7 * j + 1 + 2 * c] - vals[i][7 * j + 2 + 2 * c]) / (2.0 * d)
                        } else {
                            0.0
                        }
                    })
                })
                .collect();
            if f.iter().chain(jac.iter().flatten()).any(|v| !v.is_finite()) {
                alive[k] = false;
                continue;
            }
            residual_ok[k] = (0..m).all(|i| {
                let g = jac[i].iter().map(|v| v * v).sum::<f64>().sqrt();
                f[i].abs() <= 1e-4 * h * g
            });
            if step == NEWTON_STEPS {
                continue;
            }
            let dot = |a: &[f64; 3], b: &[f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
            let jjt: Vec<Vec<f64>> = (0..m).map(|r| (0..m).map(|c| dot(&jac[r], &jac[c])).collect()).collect();
            let lambda = 1e-12 * (0..m).map(|r| jjt[r][r]).sum::<f64>();
            let mut a = jjt;
            for (r, row) in a.iter_mut().enumerate() {
                row[r] += lambda;
            }
            let Some(y) = solve(a, f) else {
                alive[k] = false;
                continue;
            };
            let mut delta = [0.0; 3];
            for (r, row) in jac.iter().enumerate() {
                for c in 0..3 {
                    delta[c] += row[c] * y[r];
                }
            }
            let len = dot(&delta, &delta).sqrt();
            let scale = if len > h { h / len } else { 1.0 };
            for c in 0..3 {
                cur[k][c] -= delta[c] * scale;
            }
            last_step[k] = len * scale;
        }
    }
    (0..cur.len())
        .map(|k| {
            let moved = (0..3).map(|c| (cur[k][c] - points[k][c]).powi(2)).sum::<f64>().sqrt();
            (alive[k] && residual_ok[k] && last_step[k] < 1e-3 * h && moved < 1.5 * h).then_some(cur[k])
        })
        .collect()
}

/// 格子の 1 マスの幅（いちばん狭い軸）
pub(crate) fn cell(dom: Domain, n: usize) -> f64 {
    (0..3).map(|a| (dom.hi[a] - dom.lo[a]) / n.max(2) as f64).fold(f64::INFINITY, f64::min)
}

/// $F_1 = F_2 = 0$ の線（寄せた後の点と、線分）。$F_1 = 0$ の面を作り、その上で $F_2$ の等高線を取り出して寄せる。
/// どちらかの端が寄らなかった線分は捨てる。F の計算を Worker に分ける依頼（計画・一部の計算）のときは、空のまま返す
fn curve_points(f1: &Program, f2: &Program, dom: Domain, n: usize, refine: Refine) -> (Vec<[f64; 3]>, Vec<[usize; 2]>) {
    if mesh::field_mode_is_split() {
        mesh::mark_unsplittable();
        return (Vec::new(), Vec::new());
    }
    let surf = mesh::implicit_solid_opt(f1, dom, n, &[], 0, refine);
    let pos: Vec<[f64; 3]> = surf.positions.chunks_exact(3).map(crate::origin::abs3).collect();
    if pos.is_empty() {
        return (Vec::new(), Vec::new());
    }
    let cols: [Vec<f64>; 3] = [0, 1, 2].map(|c| pos.iter().map(|p| p[c]).collect());
    let values = values_at(f2, &cols);
    let (points, segs) = contour_on_mesh(&pos, &surf.indices, &values);
    let h = cell(dom, n);
    // 線が自分と交わる点（X の字）: 三角形の上の等高線では、鞍点の X が向かい合う 2 本の弧に分かれるので、先に交点を求めておく
    let crossings = crossing_points(f1, f2, &points, &segs, h);
    let moved = newton_onto(&[f1, f2], &points, h);
    let mut keep = Vec::new();
    let mut at = vec![usize::MAX; points.len()];
    let mut out_segs = Vec::new();
    for [a, b] in segs {
        let (Some(pa), Some(pb)) = (moved[a], moved[b]) else { continue };
        for (i, p) in [(a, pa), (b, pb)] {
            if at[i] == usize::MAX {
                at[i] = keep.len();
                keep.push(p);
            }
        }
        out_segs.push([at[a], at[b]]);
    }
    for c in crossings {
        join_at_crossing(f1, f2, &mut keep, &mut out_segs, c, h);
    }
    (keep, out_segs)
}

/// 交点の周りで線を切る半径（格子の何マス分か）。等高線の弧が交点から離れて丸まるのは半マスほどなので、その外から結び直す
const CROSS_RADIUS: f64 = 1.5;

/// $F_1 = F_2 = 0$ の線が自分と交わる点（X の字の真ん中）。
///
/// 三角形の上の等高線（区分的に 1 次）は、$F_1 = 0$ の面の上での $F_2$ の鞍点を通る X を、必ず向かい合う 2 本の弧に分ける
/// （ヴィヴィアーニの曲線の $(2, 0, 0)$ では、球と円柱が接していて、球の上で $F_2 \approx (y^2 - z^2)/2$）。
/// 1. 等高線の点のうち、空間では $1.5h$ より近いのに、線分を 6 本たどっても行けない 2 点を探す（弧どうしが近づいている所）
/// 2. その真ん中から、面の上での $F_2$ の停留点（$F_1 = 0$ かつ $\nabla F_2$ の面に沿った成分が 0）をガウス・ニュートン法で求める
/// 3. そこで $|F_2| \le 10^{-4} h |\nabla F_2|$ なら交点（[`newton_onto`] の「寄った」と同じ基準）。0 でなければ、交わらずに近づいているだけ
///    （双曲線の 2 本の枝・小さな輪の真ん中）なので使わない
fn crossing_points(f1: &Program, f2: &Program, points: &[[f64; 3]], segs: &[[usize; 2]], h: f64) -> Vec<[f64; 3]> {
    const NEAR: f64 = 1.5;
    const HOPS: usize = 6;
    if points.len() < 4 {
        return Vec::new();
    }
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); points.len()];
    for &[a, b] in segs {
        adj[a].push(b);
        adj[b].push(a);
    }
    let r = NEAR * h;
    let key = |p: &[f64; 3]| p.map(|v| (v / r).floor() as i64);
    let mut grid: crate::adaptive::HashMap<[i64; 3], Vec<usize>> = Default::default();
    for (i, p) in points.iter().enumerate() {
        grid.entry(key(p)).or_default().push(i);
    }
    let dist = |a: &[f64; 3], b: &[f64; 3]| (0..3).map(|c| (a[c] - b[c]).powi(2)).sum::<f64>().sqrt();
    let mut seeds: Vec<[f64; 3]> = Vec::new();
    let mut seen = vec![usize::MAX; points.len()];
    for i in 0..points.len() {
        if adj[i].is_empty() {
            continue;
        }
        // i から線分を HOPS 本までたどって行ける点
        let mut frontier = vec![i];
        seen[i] = i;
        for _ in 0..HOPS {
            let mut next = Vec::new();
            for &u in &frontier {
                for &v in &adj[u] {
                    if seen[v] != i {
                        seen[v] = i;
                        next.push(v);
                    }
                }
            }
            frontier = next;
        }
        let k = key(&points[i]);
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    let Some(list) = grid.get(&[k[0] + dx, k[1] + dy, k[2] + dz]) else { continue };
                    for &j in list {
                        if j <= i || seen[j] == i || adj[j].is_empty() || dist(&points[i], &points[j]) >= r {
                            continue;
                        }
                        let m = [0, 1, 2].map(|c| 0.5 * (points[i][c] + points[j][c]));
                        if seeds.iter().all(|s| dist(s, &m) > h) {
                            seeds.push(m);
                        }
                    }
                }
            }
        }
    }
    let mut out: Vec<[f64; 3]> = Vec::new();
    for s in seeds {
        if let Some(p) = saddle_on_surface(f1, f2, s, h) {
            if out.iter().all(|q| dist(q, &p) > h) {
                out.push(p);
            }
        }
    }
    out
}

/// 点 `p` での値と勾配（中心差分。幅は $10^{-5} h$）。値か勾配が有限でなければ None
fn value_grad(prog: &Program, p: [f64; 3], h: f64) -> Option<(f64, [f64; 3])> {
    let d = 1e-5 * h;
    let mut cols: [Vec<f64>; 3] = Default::default();
    for s in 0..7 {
        for (c, col) in cols.iter_mut().enumerate() {
            let off = if s > 0 && (s - 1) / 2 == c { if s % 2 == 1 { d } else { -d } } else { 0.0 };
            col.push(p[c] + off);
        }
    }
    let v = values_at(prog, &cols);
    let g = [0, 1, 2].map(|c| (v[1 + 2 * c] - v[2 + 2 * c]) / (2.0 * d));
    (v.iter().all(|x| x.is_finite())).then_some((v[0], g))
}

/// `seed` の近くで、$F_1 = 0$ の面の上での $F_2$ の停留点を求め、そこで $F_2 \approx 0$ なら返す（[`crossing_points`] の 2・3）。
/// 残差は $(F_1 / |\nabla F_1|,\ h\,(\nabla F_2 - (\nabla F_2 \cdot \mathbf n)\mathbf n) / |\nabla F_2|)$（$\mathbf n$ は $F_1$ の面の単位法線。長さの単位にそろえる）。
/// ヤコビ行列は残差の中心差分（幅 $10^{-3} h$）。1 歩は $0.5 h$ まで、`seed` から $1.5 h$ より離れたらやめる
fn saddle_on_surface(f1: &Program, f2: &Program, seed: [f64; 3], h: f64) -> Option<[f64; 3]> {
    let (_, g10) = value_grad(f1, seed, h)?;
    let (_, g20) = value_grad(f2, seed, h)?;
    let norm = |v: [f64; 3]| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    let (s1, s2) = (norm(g10), norm(g20));
    if !(s1 > 0.0 && s2 > 0.0) {
        return None;
    }
    let residual = |p: [f64; 3]| -> Option<[f64; 4]> {
        let (v1, g1) = value_grad(f1, p, h)?;
        let (_, g2) = value_grad(f2, p, h)?;
        let l = norm(g1);
        if l == 0.0 {
            return None;
        }
        let n = g1.map(|v| v / l);
        let dn = g2[0] * n[0] + g2[1] * n[1] + g2[2] * n[2];
        let t = [0, 1, 2].map(|c| h * (g2[c] - dn * n[c]) / s2);
        Some([v1 / s1, t[0], t[1], t[2]])
    };
    let e = 1e-3 * h;
    let mut p = seed;
    for _ in 0..20 {
        let r = residual(p)?;
        let mut jac = [[0.0; 3]; 4];
        for c in 0..3 {
            let (mut a, mut b) = (p, p);
            a[c] += e;
            b[c] -= e;
            let (ra, rb) = (residual(a)?, residual(b)?);
            for k in 0..4 {
                jac[k][c] = (ra[k] - rb[k]) / (2.0 * e);
            }
        }
        // 正規方程式 JᵀJ δ = −Jᵀ r（少しだけ減衰を足す）
        let mut a = vec![vec![0.0; 3]; 3];
        let mut b = vec![0.0; 3];
        for i in 0..3 {
            for j in 0..3 {
                a[i][j] = (0..4).map(|k| jac[k][i] * jac[k][j]).sum();
            }
            b[i] = -(0..4).map(|k| jac[k][i] * r[k]).sum::<f64>();
        }
        let tr = a[0][0] + a[1][1] + a[2][2];
        for (i, row) in a.iter_mut().enumerate() {
            row[i] += 1e-10 * tr;
        }
        let delta = solve(a, b)?;
        let len = norm([delta[0], delta[1], delta[2]]);
        let scale = if len > 0.5 * h { 0.5 * h / len } else { 1.0 };
        for c in 0..3 {
            p[c] += delta[c] * scale;
        }
        if norm([0, 1, 2].map(|c| p[c] - seed[c])) > 1.5 * h {
            return None;
        }
        if len < 1e-7 * h {
            break;
        }
    }
    let r = residual(p)?;
    let (v2, g2) = value_grad(f2, p, h)?;
    let ok = r[0].abs() <= 1e-6 * h && norm([r[1], r[2], r[3]]) <= 1e-4 * h && v2.abs() <= 1e-4 * h * norm(g2);
    ok.then_some(p)
}

/// 交点 `c` の周り（半径 [`CROSS_RADIUS`] マス）の線分を捨て、切れた線の端を `c` へつなぎ直す（X の字にする）。
/// つなぐ線は $0.25 h$ ごとに区切り、間の点は [`newton_onto`] で 2 つの面の上へ寄せる（寄らなければ直線のまま）
fn join_at_crossing(f1: &Program, f2: &Program, points: &mut Vec<[f64; 3]>, segs: &mut Vec<[usize; 2]>, c: [f64; 3], h: f64) {
    let rho = CROSS_RADIUS * h;
    let dist = |p: &[f64; 3]| (0..3).map(|k| (p[k] - c[k]).powi(2)).sum::<f64>().sqrt();
    let inside: Vec<bool> = points.iter().map(|p| dist(p) < rho).collect();
    let mut ends: Vec<usize> = Vec::new();
    let mut kept = Vec::with_capacity(segs.len());
    for &[a, b] in segs.iter() {
        match (inside[a], inside[b]) {
            (false, false) => kept.push([a, b]),
            (true, false) => ends.push(b),
            (false, true) => ends.push(a),
            (true, true) => {}
        }
    }
    ends.sort_unstable();
    ends.dedup();
    // 端が 2 つより少なければ、交点ではなかった（線の端・途切れ）。何もしない
    if ends.len() < 2 {
        return;
    }
    *segs = kept;
    let center = points.len();
    points.push(c);
    for e in ends {
        let p = points[e];
        let pieces = (dist(&p) / (0.25 * h)).ceil().max(1.0) as usize;
        let mids: Vec<[f64; 3]> = (1..pieces).map(|k| {
            let t = k as f64 / pieces as f64;
            [0, 1, 2].map(|i| p[i] + t * (c[i] - p[i]))
        }).collect();
        let moved = newton_onto(&[f1, f2], &mids, h);
        let mut prev = e;
        for (m, mv) in mids.iter().zip(moved) {
            points.push(mv.unwrap_or(*m));
            let id = points.len() - 1;
            segs.push([prev, id]);
            prev = id;
        }
        segs.push([prev, center]);
    }
}

/// $F_1 = F_2 = 0$ の交わる線（曲線のメッシュ。線分ごとに 2 点と NaN）
pub fn intersection_curve(f1: &Program, f2: &Program, dom: Domain, n: usize, refine: Refine) -> Mesh {
    let (points, segs) = curve_points(f1, f2, dom, n, refine);
    let scale = (0..3).map(|a| (dom.hi[a] - dom.lo[a]) as f32).sum::<f32>();
    let mut out = Vec::with_capacity(segs.len() * 9);
    for [a, b] in segs {
        let (pa, pb) = (crate::origin::p32(points[a]), crate::origin::p32(points[b]));
        // 長さの無い線分は描かない（描画側が点とみなして丸を付ける）
        if mesh::too_short(pa, pb, scale) {
            continue;
        }
        out.extend_from_slice(&pa);
        out.extend_from_slice(&pb);
        out.extend_from_slice(&[f32::NAN; 3]);
    }
    Mesh { positions: out, ..Default::default() }
}

/// 点を、互いに `tol` より近いものを 1 つにまとめ、表示範囲（はじめの `dims` 個の座標）の外を捨てる
/// 寄せた点を同じ点とみなす近さ（マスの幅の何倍か）。ニュートン法で受け入れる点は、最後の一歩がマスの幅の 10⁻³ 倍より小さいので、
/// 同じ解へ寄った点どうしはそれより近い。マスの幅の 1/4 にしていたので、0.01 離れた 2 つの解（x(x − 0.01) = 0）が 1 つになっていた（#141）
const DISTINCT: f64 = 1e-2;

fn distinct_inside(points: impl IntoIterator<Item = [f64; 3]>, dom: Domain, dims: usize, tol: f64) -> Vec<[f64; 3]> {
    let mut found: Vec<[f64; 3]> = Vec::new();
    for p in points {
        let inside = (0..dims).all(|c| p[c] >= dom.lo[c] - 1e-9 && p[c] <= dom.hi[c] + 1e-9);
        let near = |q: &[f64; 3]| (0..3).map(|c| (q[c] - p[c]).powi(2)).sum::<f64>() < tol * tol;
        if inside && !found.iter().any(near) {
            found.push(p);
        }
    }
    found
}

/// 線分の両端の値 `g` の符号が違う所に、直線補間で点を置く
fn sign_changes(points: &[[f64; 3]], segs: &[[usize; 2]], g: &[f64]) -> Vec<[f64; 3]> {
    let mut seeds = Vec::new();
    for &[a, b] in segs {
        let (ga, gb) = (g[a], g[b]);
        if ga.is_finite() && gb.is_finite() && (ga < 0.0) != (gb < 0.0) {
            let s = ga / (ga - gb);
            seeds.push([0, 1, 2].map(|c| points[a][c] + s * (points[b][c] - points[a][c])));
        }
    }
    seeds
}

/// 式 `progs`（3 つ以上）がどれも 0 になる点。はじめの 2 つの式の線の上で、3 つ目の式の符号が変わる所を探し、全部の式の上へ寄せる。
/// 互いに 0.25h より近い点は 1 つにまとめ、表示範囲の外の点は捨てる
pub fn points_on_curve(progs: &[Program], dom: Domain, n: usize, refine: Refine) -> Vec<[f64; 3]> {
    assert!(progs.len() >= 3);
    // 平面どうしなら、線をなぞらずに解く（全部の式の上にあるか・表示範囲の中かは、下と同じ決まりで見る）
    if let Some(p) = straight::crossing(progs).filter(|_| !mesh::field_mode_is_split()) {
        let refs: Vec<&Program> = progs.iter().collect();
        let h = cell(dom, n);
        return distinct_inside(newton_onto(&refs, &[p], h).into_iter().flatten(), dom, 3, DISTINCT * h);
    }
    followed_points(progs, dom, n, refine)
}

/// [`points_on_curve`] の、はじめの 2 つの式の線をなぞる道
fn followed_points(progs: &[Program], dom: Domain, n: usize, refine: Refine) -> Vec<[f64; 3]> {
    let (points, segs) = curve_points(&progs[0], &progs[1], dom, n, refine);
    let h = cell(dom, n);
    if points.is_empty() {
        return Vec::new();
    }
    let cols: [Vec<f64>; 3] = [0, 1, 2].map(|c| points.iter().map(|p| p[c]).collect());
    let seeds = sign_changes(&points, &segs, &values_at(&progs[2], &cols));
    let refs: Vec<&Program> = progs.iter().collect();
    distinct_inside(newton_onto(&refs, &seeds, h).into_iter().flatten(), dom, 3, DISTINCT * h)
}

/// 点を、描画側が点とみなす形（同じ点を 2 つと NaN）の曲線のメッシュにする
pub fn points_mesh(points: &[[f64; 3]]) -> Mesh {
    let mut out = Vec::with_capacity(points.len() * 9);
    for p in points {
        let p = crate::origin::p32(*p);
        out.extend_from_slice(&p);
        out.extend_from_slice(&p);
        out.extend_from_slice(&[f32::NAN; 3]);
    }
    Mesh { positions: out, ..Default::default() }
}

/// 点のうち、不等式 `cuts`（G ≤ 0、`strict` なら G < 0）を全部満たすもの。`h` は格子の 1 マス、`dims` は表示の次元。
/// 縁の上の点（縁までの距離が、寄せた点の位置の誤差ほど）は、値の符号でなく等号の有無で決める（文書 26 の SN8）
pub fn points_inside(points: Vec<[f64; 3]>, cuts: &[Program], strict: &[bool], h: f64, dims: usize) -> Vec<[f64; 3]> {
    let mut keep = vec![true; points.len()];
    for (i, g) in cuts.iter().enumerate() {
        let vals = values_of(g)(&points);
        let slopes = steepness(g, &points, &vals, 1e-4 * h, dims);
        for (k, v) in vals.into_iter().enumerate() {
            keep[k] &= if v.abs() <= 1e-6 * h * slopes[k] { strict.get(i) != Some(&true) } else { v <= 0.0 };
        }
    }
    points.into_iter().zip(keep).filter_map(|(p, k)| k.then_some(p)).collect()
}

/// 点ごとの式 `g` の傾きの大きさ: 座標ごとに ±`d` だけ動かした値の差の最大 ÷ `d`（片側ずつ見るので、$|x - y|$ の折れ目でも 0 にならない）。
/// `vals` は点での値
fn steepness(g: &Program, pts: &[[f64; 3]], vals: &[f64], d: f64, dims: usize) -> Vec<f64> {
    let mut out = vec![0.0f64; pts.len()];
    for a in 0..dims {
        for s in [d, -d] {
            let moved: Vec<[f64; 3]> = pts
                .iter()
                .map(|p| {
                    let mut q = *p;
                    q[a] += s;
                    q
                })
                .collect();
            for (k, w) in values_of(g)(&moved).into_iter().enumerate() {
                let r = (w - vals[k]).abs() / d;
                if r.is_finite() {
                    out[k] = out[k].max(r);
                }
            }
        }
    }
    out
}

/// 2D の曲線 `eq` = 0 の折れ線を不等式 `g` で切るときの、点ごとの値（[`clip_segments`] に渡す。文書 26 の SN8）。
///
/// 折れ線の頂点は 32 ビットに丸めてあり、線分の途中の点は弦のたわみだけ曲線から離れているので、曲線が不等式の縁の上に乗る所
/// （$xy = 0,\ y \ge 0$ の線 $y = 0$）では、$g$ の符号は丸めの向きで決まってしまう。縁に近い点（1 マスの 1/20 まで）だけ、倍精度のまま
/// 曲線の上へ寄せて（ニュートン法）、そこでも $|g| \le \varepsilon |\nabla g|$（$\varepsilon$ は寄せた位置の誤差と倍精度の丸め）なら「縁の上」とし、
/// 等号つきなら中（−∞）、狭義（`strict`）なら外（+∞）にする。1 点で横切る・接するだけの所は、曲線に沿って 1 マスの 1/20 だけ進めば縁を離れるので、
/// 縁の上とみなさない。ほかの点の値は、今までと同じ $g$ の値
pub fn values_on_curve<'a>(eq: &'a Program, g: &'a Program, strict: bool, dom: Domain, n: usize) -> impl FnMut(&[[f64; 3]]) -> Vec<f64> + 'a {
    let h = (0..2).map(|a| (dom.hi[a] - dom.lo[a]) / n.max(2) as f64).fold(f64::INFINITY, f64::min);
    move |pts: &[[f64; 3]]| {
        let mut vals = values_of(g)(pts);
        let slopes = steepness(g, pts, &vals, 1e-4 * h, 2);
        let close: Vec<usize> = (0..pts.len()).filter(|&k| vals[k].abs() <= 0.05 * h * slopes[k]).collect();
        if close.is_empty() {
            return vals;
        }
        // 曲線の上へ寄せた点と、そこが縁の上か
        let on_edge = |pts: &[[f64; 3]]| -> (Vec<[f64; 3]>, Vec<bool>) {
            let (feet, errors) = onto_curve(eq, pts, h);
            let at_feet = values_of(g)(&feet);
            let slopes = steepness(g, &feet, &at_feet, 1e-4 * h, 2);
            let on = (0..feet.len())
                .map(|i| {
                    let size = feet[i][0].abs().max(feet[i][1].abs()).max(h);
                    at_feet[i].abs() <= (4.0 * errors[i] + 1e-13 * size) * slopes[i]
                })
                .collect();
            (feet, on)
        };
        let (feet, on) = on_edge(&close.iter().map(|&k| pts[k]).collect::<Vec<_>>());
        let (close, feet): (Vec<usize>, Vec<[f64; 3]>) = close.into_iter().zip(feet).zip(on).filter_map(|(p, on)| on.then_some(p)).unzip();
        // 曲線に沿って両側へ少し進んだ点（向きは不等式の縁の接線 = 曲線の接線。傾きが 0 の式もあるので、縦・横・斜めの 8 方向を曲線へ寄せる）
        let around: Vec<[f64; 3]> = feet
            .iter()
            .flat_map(|p| {
                (0..8).map(|k| {
                    let t = f64::from(k) * std::f64::consts::FRAC_PI_4;
                    [p[0] + 0.05 * h * t.cos(), p[1] + 0.05 * h * t.sin(), p[2]]
                })
            })
            .collect();
        let (moved, on) = on_edge(&around);
        for (i, &k) in close.iter().enumerate() {
            let along = (8 * i..8 * i + 8).any(|j| on[j] && (moved[j][0] - feet[i][0]).hypot(moved[j][1] - feet[i][1]) > 0.02 * h);
            if along {
                vals[k] = if strict { f64::INFINITY } else { f64::NEG_INFINITY };
            }
        }
        vals
    }
}

/// 2D の点を、曲線 `eq` = 0 の上へ倍精度で寄せる（ニュートン法。1 マスの 1/10 まで）。(寄せた点, 位置の誤差の見積もり = 最後の 1 歩)。
/// 寄せられない点（段差の線など）は元の点と、32 ビットの丸めの大きさ
fn onto_curve(eq: &Program, pts: &[[f64; 3]], h: f64) -> (Vec<[f64; 3]>, Vec<f64>) {
    const ROUNDS: usize = 12;
    let d = 1e-4 * h;
    let mut cur = pts.to_vec();
    let mut step = vec![f64::INFINITY; pts.len()];
    let mut todo: Vec<usize> = (0..pts.len()).collect();
    for _ in 0..ROUNDS {
        if todo.is_empty() {
            break;
        }
        let at: Vec<[f64; 3]> = todo
            .iter()
            .flat_map(|&k| {
                let p = cur[k];
                [p, [p[0] + d, p[1], p[2]], [p[0] - d, p[1], p[2]], [p[0], p[1] + d, p[2]], [p[0], p[1] - d, p[2]]]
            })
            .collect();
        let v = values_of(eq)(&at);
        let mut rest = Vec::with_capacity(todo.len());
        for (i, &k) in todo.iter().enumerate() {
            let v = &v[5 * i..5 * i + 5];
            if v[0] == 0.0 {
                step[k] = 0.0;
                continue;
            }
            let grad = [(v[1] - v[2]) / (2.0 * d), (v[3] - v[4]) / (2.0 * d)];
            let t = v[0] / (grad[0] * grad[0] + grad[1] * grad[1]);
            let move_by = [t * grad[0], t * grad[1]];
            let next = [cur[k][0] - move_by[0], cur[k][1] - move_by[1], cur[k][2]];
            let gone = (next[0] - pts[k][0]).hypot(next[1] - pts[k][1]);
            if !(gone <= 0.1 * h) {
                step[k] = f64::INFINITY;
                continue;
            }
            step[k] = move_by[0].hypot(move_by[1]);
            cur[k] = next;
            if step[k] > 1e-16 * (next[0].abs() + next[1].abs()) {
                rest.push(k);
            }
        }
        todo = rest;
    }
    let origin = crate::origin::origin();
    for k in 0..pts.len() {
        if !step[k].is_finite() {
            cur[k] = pts[k];
            step[k] = f64::from(f32::EPSILON) * (pts[k][0] - origin[0]).abs().max((pts[k][1] - origin[1]).abs());
        }
    }
    (cur, step)
}

/// 2D 表示の、2 本の式 F_1 = F_2 = 0 の交点（縦の座標は 0）。`implicit_curve_2d(F_1)` の線分の上で F_2 の符号が変わる所を探し、
/// 横・奥の座標だけを動かすニュートン法で寄せる
///
/// 線分を作る 1 本目は、極と跳びの無い式を選ぶ。極（tan x）のある曲線は、極と曲線が同じ 1 マスに入る所で線分が抜け、その上の交点も抜ける。
/// 跳ぶ式（sign x）の曲線では、跳びの所だけの値の点 (0, 0) が線分にならない
pub fn flat_points(f1: &Program, f2: &Program, dom: Domain, n: usize) -> Vec<[f64; 3]> {
    let broken = |f: &Program| if high_contact::has_poles(f) { 2 } else { i32::from(high_contact::may_jump(f)) };
    let (f1, f2) = if broken(f1) > broken(f2) { (f2, f1) } else { (f1, f2) };
    on_curve(&mesh::implicit_curve_2d(f1, dom, n), f1, f2, dom, n)
}

/// [`flat_points`] の、F₁ = 0 の曲線 `curve`（[`mesh::implicit_curve_2d`]）をもう作ってあるとき。1 本目に F₂ のほうが向いていれば、曲線から作り直す
pub(crate) fn flat_points_on(curve: &mesh::Mesh, f1: &Program, f2: &Program, dom: Domain, n: usize) -> Vec<[f64; 3]> {
    if high_contact::has_poles(f1) || high_contact::may_jump(f1) {
        return flat_points(f1, f2, dom, n);
    }
    on_curve(curve, f1, f2, dom, n)
}

/// F₁ = 0 の曲線 `curve` の線分の上で、F₂ = 0 との交点を探す
fn on_curve(curve: &mesh::Mesh, f1: &Program, f2: &Program, dom: Domain, n: usize) -> Vec<[f64; 3]> {
    // 2 本目に極があれば、線分を細かく見る（交点と極が 1 本の線分に入ると、両端の符号が同じになる）
    let parts = if high_contact::has_poles(f2) { 8 } else { 1 };
    let mut points = Vec::new();
    let mut segs = Vec::new();
    for s in curve.positions.chunks_exact(9) {
        if s[..6].iter().all(|v| v.is_finite()) {
            let (a, b) = ([crate::origin::abs64(s[0], 0), crate::origin::abs64(s[1], 1), 0.0], [crate::origin::abs64(s[3], 0), crate::origin::abs64(s[4], 1), 0.0]);
            points.push(a);
            for k in 1..=parts {
                let t = f64::from(k) / f64::from(parts);
                points.push(if k == parts { b } else { [0, 1, 2].map(|c| a[c] + t * (b[c] - a[c])) });
                segs.push([points.len() - 2, points.len() - 1]);
            }
        }
    }
    let h = (0..2).map(|a| (dom.hi[a] - dom.lo[a]) / n.max(2) as f64).fold(f64::INFINITY, f64::min);
    // 頂点は 32 ビットで、格子の点からも少し離してある（10⁻⁶ ほど）。ほとんど重なって進む 2 本では、そのずれが 2 本の差より大きい
    let points = overlap::settle(f1, points, h);
    let g = values_of(f2)(&points);
    let mut seeds = sign_changes(&points, &segs, &g);
    seeds.extend(gap_seeds(&points, &segs, &g, h));
    // 線分の上の種: ほとんど重なって進む 2 本の曲線（sin x = x の原点）は、ニュートン法では寄らない・余分な点に寄るので、二分で詰める
    let ends: Vec<[usize; 2]> = segs.iter().filter(|[a, b]| g[*a].is_finite() && g[*b].is_finite() && (g[*a] < 0.0) != (g[*b] < 0.0)).copied().collect();
    let slopes = steepness(f2, &seeds, &values_of(f2)(&seeds), 1e-4 * h, 2);
    let crossing: Vec<[f64; 3]> = newton_onto_in(&[f1, f2], &seeds, h, 2)
        .into_iter()
        .enumerate()
        .filter_map(|(k, p)| {
            // 切れ目の種（`gap_seeds`）は、両脇で符号が違う所だけ
            let Some(&[a, b]) = ends.get(k) else { return p.filter(|p| high_contact::crosses(f1, f2, *p, h)) };
            let length = (points[a][0] - points[b][0]).hypot(points[a][1] - points[b][1]);
            let along = g[a].abs().max(g[b].abs()) < 1e-3 * slopes[k] * length;
            if along || p.is_none() { high_contact::bisect(f1, f2, [points[a], points[b]], h).or(p.filter(|_| !along)) } else { p }
        })
        .collect();
    let crossing = crossing.into_iter();
    // 接するだけの交点（y = cos x と y = 1 の (0, 1)。#119）: 符号が変わらないので、上の道では見つからない
    // 1 本の線分に 2 つ入った交点・格子より細かい波の接点は、区間演算で箱を縮めて探す（跳ぶ式では、跳びの所の箱が残るので使わない）
    let jumps = high_contact::may_jump(f1) || high_contact::may_jump(f2);
    let (close, touches) = if jumps { Default::default() } else { boxes::roots(f1, f2, dom, h) };
    let touching = tangent_points_with(f1, f2, &points, &g, [0, 1].map(|a| (dom.hi[a] - dom.lo[a]) / n.max(2) as f64), &touches);
    let found = crossing.chain(touching);
    // 値が跳ぶ式（⌊x⌋・場合分け）では、跳びの端の、値を含まない側の点も入る。逆に、跳びの所ちょうどの値だけで成り立つ点（sign 0 = 0）は入らない
    if jumps {
        let at_jumps = ends.iter().filter_map(|[a, b]| high_contact::jump_between(f1, f2, [points[*a], points[*b]], h));
        let at_border = high_contact::on_border(f1, &points, dom, h);
        return distinct_inside(found.chain(at_jumps).chain(at_border).filter(|p| high_contact::holds(f1, *p, h) && high_contact::holds(f2, *p, h)), dom, 2, DISTINCT * h);
    }
    boxes::add_missing(distinct_inside(found, dom, 2, DISTINCT * h), close, DISTINCT * h)
}

/// 曲線 F₁ = 0 の切れ目をまたいで F₂ の符号が変わる所の種。F₁ がちょうど 0 になる格子点（`(x + i y)³ − 1` の Re の (1, 0)。
/// 表示範囲 ±2 の格子に乗る）では、曲線がその点のすぐ脇（10⁻⁶ ほど）で 2 本に切れ、どの線分の上でも F₂ の符号が変わらない（文書 22 の RC2）。
/// 1 本の線分にしか出てこない端どうしが 10⁻³h より近く、F₂ の符号が違う（か 0）なら、間の点を種にする（寄せた後に F₁ = F₂ = 0 を確かめる）
fn gap_seeds(points: &[[f64; 3]], segs: &[[usize; 2]], g: &[f64], h: f64) -> Vec<[f64; 3]> {
    let mut count: crate::adaptive::HashMap<(u64, u64), usize> = Default::default();
    let key = |p: &[f64; 3]| (p[0].to_bits(), p[1].to_bits());
    for &[a, b] in segs {
        *count.entry(key(&points[a])).or_default() += 1;
        *count.entry(key(&points[b])).or_default() += 1;
    }
    let ends: Vec<usize> = segs.iter().flatten().copied().filter(|&k| g[k].is_finite() && count[&key(&points[k])] == 1).collect();
    // 端が多すぎる（細かく切れた曲線）なら探さない（端どうしを全部比べるので）
    if ends.len() > 4000 {
        return Vec::new();
    }
    let tol = 1e-3 * h;
    let mut seeds = Vec::new();
    for (i, &a) in ends.iter().enumerate() {
        for &b in &ends[i + 1..] {
            let (p, q) = (points[a], points[b]);
            let changes = (g[a] < 0.0) != (g[b] < 0.0) || g[a] == 0.0 || g[b] == 0.0;
            if changes && (p[0] - q[0]).hypot(p[1] - q[1]) < tol {
                seeds.push([0, 1, 2].map(|c| 0.5 * (p[c] + q[c])));
            }
        }
    }
    seeds
}

/// [`tangent_points`] の候補: |F₂|（頂点での値 `g`）がまわりの頂点より小さく、まわりで符号が変わらない頂点。(頂点, 符号, まわりの |F₂| の最大)。
///
/// 「まわり」は、マスの縦横 `cell` で測って 1.6 マス以内。前は小さいほうの辺の 1.6 倍の円だったので、縦横の比が 1.6 を超える表示範囲では
/// 隣の頂点が 1 つも入らず、同じ所に重なる頂点（隣り合う線分の端）だけがまわりになって、曲線の頂点がほとんど全部候補になった
/// （フォード円 14 個の和集合の 91 組で、注目する点に図形の 20 倍の時間が掛かった。#380）。
/// 接する点の両脇では F₂ は 2 次以上で増えるので、最も近い頂点の値は、まわりの最大の半分にもならない。離れた曲線の最も近い所
/// （まわりの最大とほとんど同じ値）は、ここで捨てる
fn tangent_candidates(points: &[[f64; 3]], g: &[f64], cell: [f64; 2]) -> Vec<(usize, f64, f64)> {
    let r = [1.6 * cell[0], 1.6 * cell[1]];
    // 格子で近い頂点を探す
    let mut buckets: crate::adaptive::HashMap<(i64, i64), Vec<usize>> = Default::default();
    let key = |p: &[f64; 3]| ((p[0] / r[0]).floor() as i64, (p[1] / r[1]).floor() as i64);
    for (k, p) in points.iter().enumerate() {
        if g[k].is_finite() {
            buckets.entry(key(p)).or_default().push(k);
        }
    }
    let mut cands: Vec<(usize, f64, f64)> = Vec::new();
    for (k, p) in points.iter().enumerate() {
        if !g[k].is_finite() {
            continue;
        }
        let (bx, by) = key(p);
        let far2 = |q: usize| ((points[q][0] - p[0]) / r[0]).powi(2) + ((points[q][1] - p[1]) / r[1]).powi(2);
        let neighbors: Vec<usize> = (-1..=1)
            .flat_map(|dx| (-1..=1).map(move |dy| (dx, dy)))
            .flat_map(|(dx, dy)| buckets.get(&(bx + dx, by + dy)).map(|v| v.as_slice()).unwrap_or(&[]).iter().copied())
            .filter(|&q| q != k && far2(q) <= 1.0)
            .collect();
        let around = neighbors.iter().fold(0.0f64, |m, &q| m.max(g[q].abs()));
        if neighbors.is_empty() || around == 0.0 {
            continue;
        }
        // まわりの符号（折れ線の頂点が、接する点のすぐ脇でわずかにはみ出した値 |g| ≤ 10⁻² × まわり は数えない。
        // 頂点は f32 に丸めてあるので、接する点のそばでは符号が逆の小さい値になることがある）
        let sign = if neighbors.iter().map(|&q| g[q]).sum::<f64>() < 0.0 { -1.0 } else { 1.0 };
        let tiny = 1e-2 * around;
        let smallest = neighbors.iter().all(|&q| g[q].abs() > g[k].abs() || (g[q].abs() == g[k].abs() && q > k));
        let same = neighbors.iter().chain(std::iter::once(&k)).all(|&q| g[q] * sign > 0.0 || g[q].abs() <= tiny);
        // 離れた曲線: 両脇に頂点があって（違う 2 つの所）、値がほとんど変わらない
        let apart = || g[k].abs() > 0.9 * around && neighbors.iter().filter(|&&q| far2(q) > 1e-6).count() >= 2;
        if smallest && same && !apart() {
            cands.push((k, sign, around));
        }
    }
    cands
}

/// 2D の曲線 F₁ = 0（頂点 `points`、その上での F₂ の値 `g`）の上で、F₂ が符号を変えずに 0 に接する点（#119・#206）。`cell` は曲線を作った格子のマスの縦横。
/// |F₂| がまわり（1.6 マス以内）の頂点より小さく、まわりで符号が変わらない頂点（[`tangent_candidates`]）から、曲線に沿って F₂ の極小を三分探索で求め
/// （1 歩ごとにニュートン法で F₁ = 0 に寄せる）、その点のまわりの小さい箱（半径 10⁻⁶h。h はマスの小さいほうの辺）で区間演算をして、
/// F₂ が 0 になりうるときだけ点とする（y = 1 + 10⁻⁶ のように、わずかに離れた曲線は点にしない）。
/// 区間演算が使えない式は、極小の |F₂| がまわりの値の 10⁻⁹ 倍以下なら点とする
pub fn tangent_points(f1: &Program, f2: &Program, points: &[[f64; 3]], g: &[f64], cell: [f64; 2]) -> Vec<[f64; 3]> {
    tangent_points_with(f1, f2, points, g, cell, &[])
}

/// [`tangent_points`] に、触れていそうな所（中心と大きさ。[`boxes::roots`]）も足して調べる
fn tangent_points_with(f1: &Program, f2: &Program, points: &[[f64; 3]], g: &[f64], cell: [f64; 2], more: &[([f64; 2], [f64; 2])]) -> Vec<[f64; 3]> {
    use crate::interval::{Interval, Range};
    let h = cell[0].min(cell[1]);
    let cands = tangent_candidates(points, g, cell);
    let eval = |prog: &Program, p: [f64; 2]| values_at(prog, &[vec![p[0]], vec![p[1]], vec![0.0]])[0];
    let grad = |prog: &Program, p: [f64; 2]| {
        let d = 1e-6 * h;
        [(eval(prog, [p[0] + d, p[1]]) - eval(prog, [p[0] - d, p[1]])) / (2.0 * d), (eval(prog, [p[0], p[1] + d]) - eval(prog, [p[0], p[1] - d])) / (2.0 * d)]
    };
    // F₁ = 0 への寄せ（勾配の向きにニュートン法）
    let onto = |mut p: [f64; 2]| -> Option<[f64; 2]> {
        for _ in 0..30 {
            let v = eval(f1, p);
            let gr = grad(f1, p);
            let n2 = gr[0] * gr[0] + gr[1] * gr[1];
            if !(v.is_finite() && n2 > 0.0 && n2.is_finite()) {
                return None;
            }
            let step = [v * gr[0] / n2, v * gr[1] / n2];
            p = [p[0] - step[0], p[1] - step[1]];
            // 座標の丸めより小さい歩は進めない（拡大した表示では 10⁻¹² h が丸めより小さく、いつも 30 回回っていた。#380）
            if step[0].hypot(step[1]) < (1e-12 * h).max(4.0 * f64::EPSILON * p[0].abs().max(p[1].abs())) {
                break;
            }
        }
        Some(p)
    };
    let mut out = Vec::new();
    // 箱から見つけた、触れていそうな所は、両脇の値で符号を決める
    let from_grid = cands.into_iter().map(|(k, sign, around)| ([points[k][0], points[k][1]], Some((sign, around)), cell));
    for (start, known, cell) in from_grid.chain(more.iter().map(|(p, size)| (*p, None, *size))) {
        let Some(start) = onto(start) else { continue };
        let gr = grad(f1, start);
        let len = gr[0].hypot(gr[1]);
        if len == 0.0 || !len.is_finite() {
            continue;
        }
        let t = [-gr[1] / len, gr[0] / len];
        let along = |s: f64| onto([start[0] + s * t[0], start[1] + s * t[1]]);
        // 向き t に 1.5 マス
        let reach = 1.5 / (t[0] / cell[0]).hypot(t[1] / cell[1]);
        let (sign, around) = known.unwrap_or_else(|| {
            let sides = [-reach, reach].map(|s| along(s).map_or(0.0, |q| eval(f2, q))).map(|v| if v.is_finite() { v } else { 0.0 });
            (if sides[0] + sides[1] < 0.0 { -1.0 } else { 1.0 }, sides[0].abs().max(sides[1].abs()))
        });
        let value = |s: f64| along(s).map_or(f64::INFINITY, |q| sign * eval(f2, q)).max(f64::MIN);
        let (mut lo, mut hi) = (-reach, reach);
        for _ in 0..40 {
            let (a, b) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
            if value(a) > value(b) {
                lo = a;
            } else {
                hi = b;
            }
        }
        let at = 0.5 * (lo + hi);
        let Some(q) = along(at) else { continue };
        let v = eval(f2, q);
        // 両隣の 1 マス先で、どちらへも離れていくか。ほとんど重なって進む 2 本（sin x と x の原点のまわり）では、差そのものが下の箱より小さく、
        // 交わっていない点まで接点になる。片側で符号が逆なら横切る交点で、上の道が見つける
        // （曲線がそこまで無い側は見ない）
        let apart = [at - reach / 1.5, at + reach / 1.5].map(value).into_iter().filter(|w| w.is_finite()).collect::<Vec<f64>>();
        // 値が跳ぶ式では、跳びの片側の値がここに出るので、呼ぶ側（跳びの所ちょうどの値）で決める
        if !high_contact::may_jump(f2) && (apart.iter().any(|w| *w < -10.0 * v.abs()) || v.abs() > 1e-4 * apart.iter().copied().fold(0.0, f64::max)) {
            continue;
        }
        let rad = 1e-6 * h;
        let boxes = [Interval::new(q[0] - rad, q[0] + rad), Interval::new(q[1] - rad, q[1] + rad), Interval::point(0.0)];
        let ok = match f2.eval_interval(&boxes) {
            Range::Known(i) => i.lo <= 0.0 && 0.0 <= i.hi,
            Range::Unknown => v.abs() <= 1e-9 * around,
        };
        if ok || high_contact::may_jump(f2) {
            out.push([q[0], q[1], 0.0]);
        }
    }
    out
}

/// 数値で探した点に、グレブナー基底で求めた点（`exact`。表示範囲の中のもの）を合わせる。近い点は 1 つにする
/// （代数的に求めた点を優先する。符号が変わらない解は、数値では見つからない）
pub fn with_exact(found: Vec<[f64; 3]>, exact: Option<&[[f64; 3]]>, dom: Domain, dims: usize) -> Vec<[f64; 3]> {
    let Some(exact) = exact else { return found };
    let inside = |p: &[f64; 3]| (0..dims).all(|k| p[k] >= dom.lo[k] && p[k] <= dom.hi[k]);
    let tol = (0..dims).map(|k| dom.hi[k] - dom.lo[k]).fold(0.0f64, f64::max) * 1e-6;
    let mut out: Vec<[f64; 3]> = exact.iter().copied().filter(inside).collect();
    for p in found {
        if !out.iter().any(|q| (0..dims).all(|k| (p[k] - q[k]).abs() <= tol.max(1e-9))) {
            out.push(p);
        }
    }
    out
}

/// 因数ごとの「同時に 0 になる式の組」（[`Program::common_zero_sets`]）を描く。式が 2 つの組は線、3 つ以上の組は点。
/// 戻り値はメッシュ（曲線）と、説明（線か点か）
pub fn common_zero_sets(sets: &[Vec<Program>], dom: Domain, n: usize, refine: Refine) -> (Mesh, String) {
    let meshes: Vec<Mesh> = sets
        .iter()
        .map(|s| {
            if s.len() == 2 {
                intersection_curve(&s[0], &s[1], dom, n, refine)
            } else {
                points_mesh(&points_on_curve(s, dom, n, refine))
            }
        })
        .collect();
    let (lines, points) = (sets.iter().any(|s| s.len() == 2), sets.iter().any(|s| s.len() > 2));
    let what = match (lines, points) {
        (true, true) => "線・点",
        (true, false) => "線",
        _ => "点",
    };
    (mesh::merge(meshes, true), format!("陰関数（{what}だけの解）"))
}

/// 複素数の陰関数として描く式か: 虚部が 0 でない定数（i・複素数のパラメータ）を含み、表示範囲の中の点（6³ 個）で、
/// 値が有限な点のうち 2 割以上で実数にならない（|Im F| > 10⁻⁹ (1 + |Re F|)）。
/// `|x + i y| = z^2 + 1` のように i を含んでも値が実数の式、`sqrt(x)` のように定義域の外でだけ複素数になる式は、ふつうの陰関数のまま
pub fn is_complex_valued(prog: &Program, dom: Domain) -> bool {
    if !prog.has_complex_const() || prog.vars().len() != 3 {
        return false;
    }
    const K: usize = 6;
    let mut cols: [Vec<f64>; 3] = Default::default();
    for k in 0..K * K * K {
        let idx = [k % K, k / K % K, k / (K * K)];
        for c in 0..3 {
            cols[c].push(dom.lo[c] + (dom.hi[c] - dom.lo[c]) * (idx[c] as f64 + 0.5) / K as f64);
        }
    }
    let mut out = vec![C::new(0.0, 0.0); K * K * K];
    prog.eval_batch(&[&cols[0], &cols[1], &cols[2]], &mut out);
    let finite: Vec<&C> = out.iter().filter(|v| v.re.is_finite() && v.im.is_finite()).collect();
    let complex = finite.iter().filter(|v| v.im.abs() > 1e-9 * (1.0 + v.re.abs())).count();
    !finite.is_empty() && complex * 5 >= finite.len()
}

/// 式 `prog`（変数は 3 つの座標）を、点の列での値の関数にする（[`trim_mesh`]・[`clip_segments`] の条件）
pub fn values_of(prog: &Program) -> impl FnMut(&[[f64; 3]]) -> Vec<f64> + '_ {
    // 境目を探す繰り返しで何度も呼ばれるので、座標の列の置き場は使い回す
    let mut cols: [Vec<f64>; 3] = Default::default();
    move |pts: &[[f64; 3]]| {
        for (c, col) in cols.iter_mut().enumerate() {
            col.clear();
            col.extend(pts.iter().map(|p| p[c]));
        }
        values_at(prog, &cols)
    }
}

/// 辺 a → b（a が中、b が外）の上の境目の比 s（a から b へ）を、まとめて求める。
/// 両端の値がどちらも有限なら、はさみうち法（イリノイ法。残った側の値を半分にして、片側だけが動き続けるのを防ぐ）、
/// 外の端が NaN なら二分。全部の辺を 1 回ずつまとめて計算するのを `rounds` 回くり返し、中の側の端を返す
fn edge_cuts(
    ends: &[([f64; 3], [f64; 3], f64, f64)],
    value: &mut dyn FnMut(&[[f64; 3]]) -> Vec<f64>,
    rounds: usize,
) -> Vec<f64> {
    let mut lo = vec![0.0; ends.len()];
    let mut hi = vec![1.0; ends.len()];
    let mut glo: Vec<f64> = ends.iter().map(|e| e.2).collect();
    let mut ghi: Vec<f64> = ends.iter().map(|e| e.3).collect();
    // 前の回で動いた側（-1: 中の側, 1: 外の側, 0: まだ）
    let mut side = vec![0i8; ends.len()];
    for _ in 0..rounds {
        let ts: Vec<f64> = (0..ends.len())
            .map(|k| {
                let (a, b) = (glo[k], ghi[k]);
                if a.is_finite() && b.is_finite() && b > a {
                    let t = lo[k] + (hi[k] - lo[k]) * a / (a - b);
                    // 端にくっつきすぎないよう、区間の内側に収める
                    let w = 1e-3 * (hi[k] - lo[k]);
                    t.clamp(lo[k] + w, hi[k] - w)
                } else {
                    0.5 * (lo[k] + hi[k])
                }
            })
            .collect();
        let pts: Vec<[f64; 3]> =
            ends.iter().zip(&ts).map(|(&(a, b, _, _), &t)| [0, 1, 2].map(|c| a[c] + t * (b[c] - a[c]))).collect();
        let g = value(&pts);
        for k in 0..ends.len() {
            if g[k] <= 0.0 {
                lo[k] = ts[k];
                glo[k] = g[k];
                if side[k] == -1 {
                    ghi[k] *= 0.5;
                }
                side[k] = -1;
            } else {
                hi[k] = ts[k];
                ghi[k] = g[k];
                if side[k] == 1 {
                    glo[k] *= 0.5;
                }
                side[k] = 1;
            }
        }
    }
    lo
}

/// メッシュのうち、`value`（点の列での G。NaN は外）が 0 以下の所だけを残す。
/// 中と外が混ざる三角形は、中の側の多角形（三角形か四角形）にする。境目の点は辺ごとに 1 つ（隣の三角形と共有する）で、
/// 位置は辺の上の二分（`rounds` 回）で求める。新しい頂点の法線・`grid_coords`・`complex` は、辺の両端から同じ比で補間する。
/// 番号だけの粗い版（`lod`）は空にし（後で作り直す）、陰関数の粗い版（`lod_mesh`）は同じ条件で切る
pub fn trim_mesh(mesh: &mut Mesh, value: &mut dyn FnMut(&[[f64; 3]]) -> Vec<f64>, rounds: usize) {
    if let Some(l) = mesh.lod_mesh.as_deref_mut() {
        trim_mesh(l, value, rounds);
    }
    let count = mesh.positions.len() / 3;
    if count == 0 || mesh.indices.is_empty() {
        return;
    }
    let pos: Vec<[f64; 3]> = mesh.positions.chunks_exact(3).map(crate::origin::abs3).collect();
    let g = value(&pos);
    let inside: Vec<bool> = g.iter().map(|v| *v <= 0.0).collect();
    if inside.iter().all(|&b| b) {
        return;
    }
    let (edges, edge_id) = crossing_edges(mesh, &inside);
    let ends: Vec<_> = edges.iter().map(|&(a, b)| (pos[a as usize], pos[b as usize], g[a as usize], g[b as usize])).collect();
    let ts = edge_cuts(&ends, value, rounds);
    rebuild_trimmed(mesh, &inside, &edges, &edge_id, &ts);
}

/// 中と外を結ぶ辺（中の頂点, 外の頂点）と、その番号
fn crossing_edges(mesh: &Mesh, inside: &[bool]) -> (Vec<(u32, u32)>, crate::adaptive::HashMap<(u32, u32), usize>) {
    let mut edge_id: crate::adaptive::HashMap<(u32, u32), usize> = Default::default();
    let mut edges: Vec<(u32, u32)> = Vec::new();
    for t in mesh.indices.chunks_exact(3) {
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            if inside[a as usize] != inside[b as usize] {
                let key = if inside[a as usize] { (a, b) } else { (b, a) };
                edge_id.entry(key).or_insert_with(|| {
                    edges.push(key);
                    edges.len() - 1
                });
            }
        }
    }
    (edges, edge_id)
}

/// [`trim_mesh`] の、点ごとに残すか（`keep`。点と、そこでの向き = 頂点の法線を辺の上で補間したもの）で切る版（文書 11 の BD4: 3D の面を型で切る）。
/// 境目は辺の上の二分法（`rounds` 回）。粗い版（`lod`・`lod_mesh`）は捨てる（後で作り直す）
pub fn trim_mesh_by(mesh: &mut Mesh, keep: &mut dyn FnMut(&[[f64; 3]], &[[f64; 3]]) -> Vec<bool>, rounds: usize) {
    mesh.lod_mesh = None;
    mesh.lod.clear();
    let count = mesh.positions.len() / 3;
    if count == 0 || mesh.indices.is_empty() {
        return;
    }
    let pos: Vec<[f64; 3]> = mesh.positions.chunks_exact(3).map(crate::origin::abs3).collect();
    let unit = |n: [f64; 3]| {
        let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        if len > 0.0 && len.is_finite() {
            n.map(|v| v / len)
        } else {
            [0.0; 3]
        }
    };
    let nrm: Vec<[f64; 3]> = if mesh.normals.len() == mesh.positions.len() {
        mesh.normals.chunks_exact(3).map(|n| unit([n[0] as f64, n[1] as f64, n[2] as f64])).collect()
    } else {
        vec![[0.0; 3]; count]
    };
    let inside = keep(&pos, &nrm);
    if inside.iter().all(|&b| b) {
        return;
    }
    let (edges, edge_id) = crossing_edges(mesh, &inside);
    let (mut lo, mut hi) = (vec![0.0f64; edges.len()], vec![1.0f64; edges.len()]);
    for _ in 0..rounds {
        let ts: Vec<f64> = lo.iter().zip(&hi).map(|(a, b)| 0.5 * (a + b)).collect();
        let lerp = |a: [f64; 3], b: [f64; 3], t: f64| [0, 1, 2].map(|c| a[c] + t * (b[c] - a[c]));
        let pts: Vec<[f64; 3]> = edges.iter().zip(&ts).map(|(&(a, b), &t)| lerp(pos[a as usize], pos[b as usize], t)).collect();
        let ns: Vec<[f64; 3]> = edges.iter().zip(&ts).map(|(&(a, b), &t)| unit(lerp(nrm[a as usize], nrm[b as usize], t))).collect();
        let k = keep(&pts, &ns);
        for e in 0..edges.len() {
            if k[e] {
                lo[e] = ts[e];
            } else {
                hi[e] = ts[e];
            }
        }
    }
    rebuild_trimmed(mesh, &inside, &edges, &edge_id, &lo);
}

/// [`trim_mesh`] の後半: 中の頂点と、中と外を結ぶ辺の上の境目の点（中の頂点から比 `ts`）で、メッシュを組み直す
fn rebuild_trimmed(mesh: &mut Mesh, inside: &[bool], edges: &[(u32, u32)], edge_id: &crate::adaptive::HashMap<(u32, u32), usize>, ts: &[f64]) {
    let count = mesh.positions.len() / 3;
    // 残す頂点に新しい番号を付け、境目の点を足す
    let mut out = Mesh { keep_full: mesh.keep_full, note: mesh.note.clone(), stats: mesh.stats, ..Default::default() };
    let has_n = mesh.normals.len() == mesh.positions.len();
    let has_g = mesh.grid_coords.len() == mesh.positions.len();
    let has_c = mesh.complex.len() == mesh.positions.len();
    let mut map = vec![u32::MAX; count];
    let push_mix = |out: &mut Mesh, a: usize, b: usize, t: f64| -> u32 {
        let mix = |v: &[f32]| -> [f32; 3] { [0, 1, 2].map(|c| v[3 * a + c] + (t as f32) * (v[3 * b + c] - v[3 * a + c])) };
        out.positions.extend_from_slice(&mix(&mesh.positions));
        if has_n {
            let n = mix(&mesh.normals);
            let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            out.normals.extend(n.iter().map(|v| if len > 0.0 { v / len } else { *v }));
        }
        if has_g {
            out.grid_coords.extend_from_slice(&mix(&mesh.grid_coords));
        }
        if has_c {
            out.complex.extend_from_slice(&mix(&mesh.complex));
        }
        (out.positions.len() / 3 - 1) as u32
    };
    let keep = |out: &mut Mesh, map: &mut Vec<u32>, v: usize| -> u32 {
        if map[v] == u32::MAX {
            map[v] = push_mix(out, v, v, 0.0);
        }
        map[v]
    };
    let mut cut_at = vec![u32::MAX; edges.len()];
    let mut poly: Vec<u32> = Vec::with_capacity(4);
    for t in mesh.indices.chunks_exact(3) {
        let n_in = t.iter().filter(|&&v| inside[v as usize]).count();
        if n_in == 0 {
            continue;
        }
        poly.clear();
        for k in 0..3 {
            let (a, b) = (t[k] as usize, t[(k + 1) % 3] as usize);
            if inside[a] {
                poly.push(keep(&mut out, &mut map, a));
            }
            if inside[a] != inside[b] {
                let key = if inside[a] { (a as u32, b as u32) } else { (b as u32, a as u32) };
                let e = edge_id[&key];
                if cut_at[e] == u32::MAX {
                    cut_at[e] = push_mix(&mut out, key.0 as usize, key.1 as usize, ts[e]);
                }
                poly.push(cut_at[e]);
            }
        }
        for k in 1..poly.len() - 1 {
            out.indices.extend_from_slice(&[poly[0], poly[k], poly[k + 1]]);
        }
    }
    out.lod_mesh = mesh.lod_mesh.take();
    *mesh = out;
}

/// 曲線のメッシュ（点の列。NaN で切れ目。交わる線のような「線分ごとに 2 点と NaN」も、長さ 2 の列として同じに扱う）を、
/// `value` が 0 以下の所だけにする。中と外にまたがる線分は、境目を辺の上で求めて（`rounds` 回）、中の側だけ残す。
/// 長さの無い列（点）は、中ならそのまま残す。切った後に、ほとんど長さの無い列が残ったら捨てる（描画側が点とみなして丸を付けるため）
pub fn clip_segments(positions: &mut Vec<f32>, value: &mut dyn FnMut(&[[f64; 3]]) -> Vec<f64>, rounds: usize) {
    let pts: Vec<Option<[f64; 3]>> = positions
        .chunks_exact(3)
        .map(|q| q.iter().all(|v| v.is_finite()).then(|| crate::origin::abs3(q)))
        .collect();
    let finite: Vec<[f64; 3]> = pts.iter().flatten().copied().collect();
    let gf = value(&finite);
    let mut g = vec![f64::NAN; pts.len()];
    let mut k = 0;
    for (i, p) in pts.iter().enumerate() {
        if p.is_some() {
            g[i] = gf[k];
            k += 1;
        }
    }
    let inside = |i: usize| g[i] <= 0.0;
    // 中と外にまたがる線分 (i, i + 1) の境目
    let mut mixed = Vec::new();
    let mut ends = Vec::new();
    for i in 0..pts.len().saturating_sub(1) {
        if let (Some(a), Some(b)) = (pts[i], pts[i + 1]) {
            if inside(i) != inside(i + 1) {
                mixed.push(i);
                ends.push(if inside(i) { (a, b, g[i], g[i + 1]) } else { (b, a, g[i + 1], g[i]) });
            }
        }
    }
    let ts = edge_cuts(&ends, value, rounds);
    let mut cut_at: std::collections::HashMap<usize, [f64; 3]> = Default::default();
    for (k, &i) in mixed.iter().enumerate() {
        let (a, b, _, _) = ends[k];
        cut_at.insert(i, [0, 1, 2].map(|c| a[c] + ts[k] * (b[c] - a[c])));
    }
    // 列ごとに組み立てる（列と、境目で切った列か）
    let mut runs: Vec<(Vec<[f64; 3]>, bool)> = Vec::new();
    let mut cur: (Vec<[f64; 3]>, bool) = (Vec::new(), false);
    for (i, p) in pts.iter().enumerate() {
        let Some(p) = *p else {
            runs.push(std::mem::take(&mut cur));
            continue;
        };
        if inside(i) {
            cur.0.push(p);
        }
        if let Some(q) = cut_at.get(&i) {
            if inside(i) {
                // 出ていく: 境目で列を終える
                cur.0.push(*q);
                cur.1 = true;
                runs.push(std::mem::take(&mut cur));
            } else {
                // 入ってくる: 境目から新しい列を始める
                runs.push(std::mem::take(&mut cur));
                cur = (vec![*q], true);
            }
        } else if !inside(i) {
            runs.push(std::mem::take(&mut cur));
        }
    }
    runs.push(cur);
    let mut out: Vec<f32> = Vec::with_capacity(positions.len());
    for (run, cut) in runs.into_iter().filter(|r| !r.0.is_empty()) {
        // 切って長さがほとんど無くなった列は捨てる（元から点の列は残す）
        let span = run.iter().map(|q| (0..3).map(|c| (q[c] - run[0][c]).abs()).sum::<f64>()).fold(0.0, f64::max);
        let scale = 1.0 + run[0].iter().map(|v| v.abs()).sum::<f64>();
        if cut && span <= 1e-6 * scale {
            continue;
        }
        for q in &run {
            out.extend(crate::origin::p32(*q));
        }
        out.extend_from_slice(&[f32::NAN; 3]);
    }
    *positions = out;
}

pub(crate) fn cols_of(pts: &[[f64; 3]]) -> [Vec<f64>; 3] {
    [0, 1, 2].map(|c| pts.iter().map(|p| p[c]).collect())
}

/// 点 p での G の勾配（中心差分。幅 δ）
pub(crate) fn gradients(g: &Program, pts: &[[f64; 3]], delta: f64) -> Vec<[f64; 3]> {
    let mut out = vec![[0.0; 3]; pts.len()];
    // 6 回とも同じ列を使い、動かす軸の列だけを書き換える。いつも元の点から作る（足して引くと、丸めで元に戻らない）
    let mut cols = cols_of(pts);
    let (mut plus, mut minus) = (vec![0.0; pts.len()], vec![0.0; pts.len()]);
    for a in 0..3 {
        for (s, to) in [(delta, &mut plus), (-delta, &mut minus)] {
            for (x, p) in cols[a].iter_mut().zip(pts) {
                *x = p[a] + s;
            }
            g.eval_batch_real(&[&cols[0], &cols[1], &cols[2]], to);
        }
        for (k, o) in out.iter_mut().enumerate() {
            o[a] = (plus[k] - minus[k]) / (2.0 * delta);
            cols[a][k] = pts[k][a];
        }
    }
    out
}

/// 面 G = 0 の上の点を、G < 0 の側へ 10⁻³ マスだけずらす（勾配が 0・計算できない所は、ずらさない）
/// 点を面 G = 0 の上へ寄せる（ニュートン法を 2 回。勾配が無い・値が無い点はそのまま）
pub(crate) fn onto_surface(g: &Program, pts: &[[f64; 3]], h: f64) -> Vec<[f64; 3]> {
    let mut out = pts.to_vec();
    for _ in 0..2 {
        let v = values_at(g, &cols_of(&out));
        let d = gradients(g, &out, 1e-6 * h);
        for (p, (f, gr)) in out.iter_mut().zip(v.iter().zip(&d)) {
            let n2 = gr[0] * gr[0] + gr[1] * gr[1] + gr[2] * gr[2];
            if f.is_finite() && n2 > 0.0 && n2.is_finite() {
                let step = [0, 1, 2].map(|a| f * gr[a] / n2);
                // 寄せる量はマスの 1/2 まで（遠い点を別の面へ飛ばさない）
                if (step[0] * step[0] + step[1] * step[1] + step[2] * step[2]).sqrt() <= 0.5 * h {
                    for a in 0..3 {
                        p[a] -= step[a];
                    }
                }
            }
        }
    }
    out
}

fn shift_inward(g: &Program, pts: &[[f64; 3]], h: f64) -> Vec<[f64; 3]> {
    let eps = 1e-3 * h;
    gradients(g, pts, 1e-4 * h)
        .iter()
        .zip(pts)
        .map(|(d, p)| {
            let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
            if !(len.is_finite() && len > 0.0) {
                return *p;
            }
            [p[0] - eps * d[0] / len, p[1] - eps * d[1] / len, p[2] - eps * d[2] / len]
        })
        .collect()
}

/// G_i が飛ぶ所の面（[`mesh::implicit_jumps`]）の三角形のうち、重心を G_i < 0 の側（三角形の法線の逆。法線は G_i の増える側を向く）へ
/// 10⁻³ マスずらした点で、ほかの G_j が正のものを消す。ほかの不等式も同じ所で飛ぶとき（−4 < 1/x < 4 の x = 0）は、
/// 飛ぶ所の上の頂点の値は丸めでどちらの側の値にもなるので、頂点の値で切り取る前に、中身の側で決める
fn drop_jump_outside(m: &mut Mesh, cuts: &[Program], i: usize, h: f64) {
    if cuts.len() < 2 {
        return;
    }
    let p = &m.positions;
    let at = |k: u32| [0, 1, 2].map(|c| crate::origin::abs64(p[k as usize * 3 + c], c));
    let pts: Vec<[f64; 3]> = m
        .indices
        .chunks_exact(3)
        .map(|t| {
            let [a, b, c] = [at(t[0]), at(t[1]), at(t[2])];
            let (u, v) = ([0, 1, 2].map(|x| b[x] - a[x]), [0, 1, 2].map(|x| c[x] - a[x]));
            let nrm = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
            let len = (nrm[0] * nrm[0] + nrm[1] * nrm[1] + nrm[2] * nrm[2]).sqrt();
            let s = if len > 0.0 { 1e-3 * h / len } else { 0.0 };
            [0, 1, 2].map(|x| (a[x] + b[x] + c[x]) / 3.0 - s * nrm[x])
        })
        .collect();
    let mut out = vec![false; pts.len()];
    for (j, other) in cuts.iter().enumerate() {
        if j != i {
            for (o, v) in out.iter_mut().zip(values_at(other, &cols_of(&pts))) {
                *o |= v > 0.0;
            }
        }
    }
    if out.iter().any(|&b| b) {
        m.indices = m.indices.chunks_exact(3).enumerate().filter(|(k, _)| !out[*k]).flat_map(|(_, t)| t.iter().copied()).collect();
        m.lod.clear();
    }
}

/// 面 G_i = 0 の三角形のうち、重心（を中身の側へ少しずらした点）がほかの G_j > 0 の側に 10⁻² マスより離れているものを消す
fn drop_outside(m: &mut Mesh, g: &Program, cuts: &[Program], i: usize, h: f64) {
    // 不等式が 1 本だけなら、比べる相手が無く、何も消えない（重心ごとの勾配の計算を省く）
    if cuts.len() < 2 {
        return;
    }
    if let Some(l) = m.lod_mesh.as_deref_mut() {
        drop_outside(l, g, cuts, i, h);
    }
    let p = &m.positions;
    let at = |k: u32, c: usize| crate::origin::abs64(p[k as usize * 3 + c], c);
    let centers: Vec<[f64; 3]> = m.indices.chunks_exact(3).map(|t| [0, 1, 2].map(|c| (at(t[0], c) + at(t[1], c) + at(t[2], c)) / 3.0)).collect();
    if centers.is_empty() {
        return;
    }
    // 重心を面の上へ寄せてから、中身の側へずらす（ずらす量は 10⁻³・10⁻⁵・10⁻⁷ マスのうち、いちばん中の値。格子より薄い領域。#143）
    let on = onto_surface(g, &centers, h);
    let pts = shift_inward(g, &on, h);
    let shifted: Vec<Vec<[f64; 3]>> = [1e-2, 1e-4].iter().map(|&k| shift_inward(g, &on, k * h)).collect();
    let mut out = vec![false; pts.len()];
    for (j, other) in cuts.iter().enumerate() {
        if j == i {
            continue;
        }
        let mut vals = values_at(other, &cols_of(&pts));
        for more in &shifted {
            for (v, w) in vals.iter_mut().zip(values_at(other, &cols_of(more))) {
                if w < *v {
                    *v = w;
                }
            }
        }
        let grads = gradients(other, &pts, 1e-4 * h);
        for (k, o) in out.iter_mut().enumerate() {
            let d = grads[k];
            let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
            // 勾配が計算できない所は、値の符号だけで決める
            let far = if len.is_finite() && len > 0.0 { vals[k] > 1e-2 * h * len } else { vals[k] > 0.0 };
            *o |= far;
        }
    }
    if !out.iter().any(|&b| b) {
        return;
    }
    m.indices = m.indices.chunks_exact(3).enumerate().filter(|(k, _)| !out[*k]).flat_map(|(_, t)| t.iter().copied()).collect();
    m.lod.clear();
}

/// 陽関数で作った面の向きを、領域の外向き（∇G の向き。G ≤ 0 が中）にそろえる。陽関数の面はいつも座標の正の向きなので、
/// 下側の面（球の下半分 z = −√(1 − x² − y²)）は逆向きになる。三角形の多くが逆向きなら、面全体を裏返す（頂点の順と法線）
fn orient_outward(m: &mut Mesh, g: &Program) {
    let p = &m.positions;
    let at = |k: u32| [0, 1, 2].map(|c| crate::origin::abs64(p[k as usize * 3 + c], c));
    let tris: Vec<[[f64; 3]; 3]> = m.indices.chunks_exact(3).map(|t| [at(t[0]), at(t[1]), at(t[2])]).collect();
    if tris.is_empty() {
        return;
    }
    let centers: Vec<[f64; 3]> = tris.iter().map(|t| [0, 1, 2].map(|c| (t[0][c] + t[1][c] + t[2][c]) / 3.0)).collect();
    let grads = gradients(g, &centers, 1e-6);
    let mut score = 0.0;
    for (t, d) in tris.iter().zip(&grads) {
        let e1 = [0, 1, 2].map(|c| t[1][c] - t[0][c]);
        let e2 = [0, 1, 2].map(|c| t[2][c] - t[0][c]);
        let nrm = [e1[1] * e2[2] - e1[2] * e2[1], e1[2] * e2[0] - e1[0] * e2[2], e1[0] * e2[1] - e1[1] * e2[0]];
        let dot = nrm[0] * d[0] + nrm[1] * d[1] + nrm[2] * d[2];
        if dot.is_finite() {
            score += dot.signum();
        }
    }
    if score >= 0.0 {
        return;
    }
    for t in m.indices.chunks_exact_mut(3) {
        t.swap(1, 2);
    }
    for v in m.normals.iter_mut() {
        *v = -*v;
    }
    m.lod.clear();
    m.lod_mesh = None;
}

/// 重心が面 G = 0 から離れている（距離の見積もり |G| / |∇G| が、三角形のいちばん長い辺より遠い）三角形を消す
fn drop_off_surface(m: &mut Mesh, g: &Program) {
    let p = &m.positions;
    let at = |k: u32| [0, 1, 2].map(|c| crate::origin::abs64(p[k as usize * 3 + c], c));
    let tris: Vec<[[f64; 3]; 3]> = m.indices.chunks_exact(3).map(|t| [at(t[0]), at(t[1]), at(t[2])]).collect();
    if tris.is_empty() {
        return;
    }
    let centers: Vec<[f64; 3]> = tris.iter().map(|t| [0, 1, 2].map(|c| (t[0][c] + t[1][c] + t[2][c]) / 3.0)).collect();
    let vals = values_at(g, &cols_of(&centers));
    let size = tris.iter().map(|t| {
        let d = |a: [f64; 3], b: [f64; 3]| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt();
        d(t[0], t[1]).max(d(t[1], t[2])).max(d(t[2], t[0]))
    });
    let grads = gradients(g, &centers, 1e-6);
    let keep: Vec<bool> = size
        .zip(&vals)
        .zip(&grads)
        .map(|((s, v), d)| {
            let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
            !(v.is_finite() && len.is_finite() && len > 0.0) || v.abs() <= (s + 1e-9) * len
        })
        .collect();
    if keep.iter().all(|&b| b) {
        return;
    }
    m.indices = m.indices.chunks_exact(3).enumerate().filter(|(k, _)| keep[*k]).flat_map(|(_, t)| t.iter().copied()).collect();
    m.lod.clear();
    m.lod_mesh = None;
}

/// 面 `own` = 0 の三角形のうち、ほかの面 G = 0 と重なるもの（重心を `own` = 0 の上へ寄せた点で、G = 0 からの距離の見積もり
/// |G| / |∇G| が 10⁻⁹ マスより近い）を消す。寄せてから比べるので、すぐ近くの別の面（厚さ 5×10⁻⁵ の殻の外側。#143）は消さない
pub(crate) fn drop_on_surface(m: &mut Mesh, own: &Program, g: &Program, h: f64) {
    if let Some(l) = m.lod_mesh.as_deref_mut() {
        drop_on_surface(l, own, g, h);
    }
    let p = &m.positions;
    let at = |k: u32, c: usize| crate::origin::abs64(p[k as usize * 3 + c], c);
    let mut centers: Vec<[f64; 3]> = m.indices.chunks_exact(3).map(|t| [0, 1, 2].map(|c| (at(t[0], c) + at(t[1], c) + at(t[2], c)) / 3.0)).collect();
    if centers.is_empty() {
        return;
    }
    centers = onto_surface(own, &centers, h);
    let vals = values_at(g, &cols_of(&centers));
    let grads = gradients(g, &centers, 1e-6 * h);
    let on = |k: usize| {
        let d = grads[k];
        let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        vals[k].is_finite() && len.is_finite() && vals[k].abs() <= 1e-9 * h * len.max(f64::MIN_POSITIVE)
    };
    if !(0..centers.len()).any(on) {
        return;
    }
    m.indices = m.indices.chunks_exact(3).enumerate().filter(|(k, _)| !on(*k)).flat_map(|(_, t)| t.iter().copied()).collect();
    m.lod.clear();
}

/// 不等式の領域 G_1 ≤ 0, …, G_k ≤ 0 の境目の面。面 G_i = 0 ごとに作り、ほかの全部の G_j ≤ 0 で切り取ってまとめる
/// （角が立つ）。陰関数の粗い版も同じように切ってまとめる（どれかの面に粗い版が無ければ、全体の粗い版を作らない）。
/// 面 G_i = 0 を座標の 1 つについて解いた陽関数（`faces[i]`。`solve.rs`）があれば、陰関数の格子（`n`）ではなく
/// 陽関数の道（`resolution`。適応的に細かくする）で作る: 格子の粗さで面と切り取った縁がギザギザにならない
/// （`x² + y² ≤ 1, 0 ≤ z ≤ x³ + y³` の上の面 z = x³ + y³ と、円柱 x = ±√(1 − y²)）
pub fn region_faces(cuts: &[Program], faces: &[Vec<(usize, Program)>], dom: Domain, n: usize, resolution: usize, refine: Refine, explicit_refine: bool) -> Mesh {
    region_faces_typed(cuts, &[], faces, dom, n, resolution, refine, explicit_refine, None)
}

/// [`region_faces`] の、面の型（文書 11 の BD4。[`crate::boundary::FaceTyping`]）で「境界でない」三角形を捨て、定義域の縁の面
/// （[`mesh::domain_edge_3d`]。`z ≤ √x` の x = 0）を足すもの（`types` が None なら [`region_faces`] と同じ）。`strict` は不等式ごとに厳密か。
/// 型で捨てるのは、切り取りでは消えない所（G_i が 0 に接するだけの面の両側とも中・外の所、和集合の継ぎ目）だけ
#[allow(clippy::too_many_arguments)]
pub fn region_faces_typed(
    cuts: &[Program],
    strict: &[bool],
    faces: &[Vec<(usize, Program)>],
    dom: Domain,
    n: usize,
    resolution: usize,
    refine: Refine,
    explicit_refine: bool,
    types: Option<&crate::boundary::FaceTyping>,
) -> Mesh {
    if mesh::field_mode_is_split() {
        mesh::mark_unsplittable();
        return Mesh::default();
    }
    let mut parts = Vec::new();
    let mut lods = Vec::new();
    let h = cell(dom, n);
    for (i, g) in cuts.iter().enumerate() {
        // 陽関数にするのは、解が 1 つの面（その座標の 1 次式。z = x³ + y³・平面・円錐 z = √(x² + y²)）だけ。
        // 2 つに分かれる面（球・円柱 z = ±√(1 − y²)）は、2 枚の継ぎ目（面が垂直になる所）が領域の境目の上に来ると、
        // 継ぎ目に沿って細い三角形と切り取りの縞が出るので、今までどおり陰関数で作る。
        // 不等式が 1 本だけのときも、等式の行と同じ面にする（陽関数にしない）
        let explicit = faces.get(i).filter(|fs| fs.len() == 1 && cuts.len() >= 2);
        let mut m = match explicit {
            Some(fs) => {
                let parts: Vec<Mesh> = fs
                    .iter()
                    .map(|(axis, f)| {
                        let mut part = mesh::explicit_surface_opt(f, dom, resolution, *axis, mesh::ComplexMode::Off, false, explicit_refine);
                        orient_outward(&mut part, g);
                        part
                    })
                    .collect();
                let mut m = mesh::merge(parts, false);
                // 解いた式の余分な枝（孤立法で 2 乗した所など）は、面 G_i = 0 の上に無いので消す
                drop_off_surface(&mut m, g);
                m
            }
            _ => mesh::implicit_solid_opt(g, dom, n, &[], 0, refine),
        };
        for (j, other) in cuts.iter().enumerate() {
            if j != i {
                // ほかの G_j は、面 G_i = 0 から中身の側（G_i < 0 の側）へ少しずらした点で計算する。
                // 面の上で G_j もちょうど 0 になる所（0 ≤ xy ≤ x の x = 0 の面では、xy も x − xy も 0）は、面の上の値では
                // 中か外かが丸めの誤差で決まり、面がまだらに残る。ずらした点なら、面の中身の側に領域があるか（その面が領域の境目か）で決まる
                // 領域が格子より薄い（1 ≤ x² + y² + z² ≤ 1.0001。#143）と、10⁻³ マスずらした点が反対側の境目を越える。
                // 頂点を自分の面の上へ寄せ（マーチングキューブの頂点は面から少しずれている）、その点でほかの式がはっきり負
                // （−10⁻⁹ マス × 勾配より小さい）なら、ずらした点で外でも中とする。厚さ 0 の壁（0 ≤ xy ≤ x の x = 0 の y < 0）は、
                // 面の上の値がちょうど 0 なので、今までどおりずらした点で決まる
                let mut inward = |pts: &[[f64; 3]]| {
                    let on = onto_surface(g, pts, h);
                    let mut vals = values_at(other, &cols_of(&shift_inward(g, &on, h)));
                    let here = values_at(other, &cols_of(&on));
                    let grads = gradients(other, &on, 1e-6 * h);
                    for ((v, w), d) in vals.iter_mut().zip(&here).zip(&grads) {
                        let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
                        if w.is_finite() && len.is_finite() && *w < -1e-9 * h * len {
                            *v = v.min(*w);
                        }
                    }
                    vals
                };
                trim_mesh(&mut m, &mut inward, 8);
            }
        }
        // 頂点が全部中でも、中身が外の三角形を消す。頂点で切り取るので、ほかの G_j が面の上の線で 0 になる所
        // （z = 1 のふたの上の x = 0, y < 0 の線。xy が 0）では、線に沿った細い三角形が残る
        drop_outside(&mut m, g, cuts, i, h);
        // 面の型（BD4）: G_i が 0 に接するだけの所（z² ≥ 0 の z = 0）・和集合の継ぎ目で、両側とも中か外の三角形を捨てる
        let strict_i = strict.get(i).copied().unwrap_or(false);
        if let Some(t) = types {
            t.drop_none(&mut m, g, strict_i, false, h);
        }
        // ほかの面 G_j = 0（j < i）と重なる所は、その面で描いてあるので消す（重ねると、半透明の濃さが変わる）
        for other in &cuts[..i] {
            drop_on_surface(&mut m, g, other, h);
        }
        // G_i が 0 を通らずに符号を変える所（極・値が飛ぶ所）も領域の境目（(x² + y² − 1)/(x² + y² − 4) > 0 の x² + y² = 4）。
        // G_i = 0 の面には入らないので別に作り、ほかの G_j > 0 の側を切り取って足す。面の上へ寄せたり、勾配の向きへずらしたりする
        // 上の切り取りは G_i = 0 の面のためのもの（極の近くの勾配は当てにならない）なので、三角形の中身の側の点で消してから
        // （[`drop_jump_outside`]）、頂点の値で切る
        let mut jumps = mesh::implicit_jumps(g, dom, n);
        if !jumps.indices.is_empty() {
            drop_jump_outside(&mut jumps, cuts, i, h);
            for (j, other) in cuts.iter().enumerate() {
                if j != i {
                    trim_mesh(&mut jumps, &mut values_of(other), 8);
                }
            }
            if let Some(t) = types {
                t.drop_none(&mut jumps, g, strict_i, true, h);
            }
            m = mesh::merge(vec![m, jumps], false);
        }
        // 定義域の縁（BD4。8.4 の 24 番の残り）: G_i の値が有限の所とそうでない所の境の面。頂点は有限の側にあるので、
        // 自分も含めた全部の G_j ≤ 0 で切り取る（有限の側が領域に入る所だけ残る）。ほかの面 G_j = 0 と重なる所はそちらで描く
        if let Some(t) = types {
            let mut edge = mesh::domain_edge_3d(g, dom, n);
            if !edge.indices.is_empty() {
                for other in cuts {
                    trim_mesh(&mut edge, &mut values_of(other), 8);
                }
                for (j, other) in cuts.iter().enumerate() {
                    if j != i {
                        crate::boundary::faces::drop_on_zero(&mut edge, other, h);
                    }
                }
                t.drop_none(&mut edge, g, strict_i, true, h);
                if !edge.indices.is_empty() {
                    m = mesh::merge(vec![m, edge], false);
                }
            }
        }
        lods.push(m.lod_mesh.take());
        parts.push(m);
    }
    if cuts.len() == 1 {
        let mut m = parts.pop().unwrap_or_default();
        m.lod_mesh = lods.pop().flatten();
        return m;
    }
    let mut out = mesh::merge(parts, false);
    if out.indices.is_empty() {
        // 全部の三角形が領域の外だった。使われない頂点を残すと、何か描けたと数えられ、「この断面は空です」と言えなくなる
        return Mesh { keep_full: out.keep_full, note: out.note, stats: out.stats, ..Default::default() };
    }
    if lods.iter().all(|l| l.is_some()) {
        out.lod_mesh = Some(Box::new(mesh::merge(lods.into_iter().flatten().map(|b| *b).collect(), false)));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse;

    fn prog(src: &str) -> Program {
        Program::compile(&parse(src).unwrap(), &["x", "y", "z"]).unwrap()
    }

    const DOM: Domain = Domain { lo: [-3.0, -3.0, -3.0], hi: [3.0, 3.0, 3.0] };

    /// 曲線のメッシュの点（NaN で区切った線分の端）
    fn ends(m: &Mesh) -> Vec<[f64; 3]> {
        m.positions.chunks_exact(3).filter(|p| p[0].is_finite()).map(crate::origin::abs3).collect()
    }

    /// 線分の長さの合計
    fn length(m: &Mesh) -> f64 {
        m.positions
            .chunks_exact(9)
            .map(|s| (0..3).map(|c| (s[c] as f64 - s[3 + c] as f64).powi(2)).sum::<f64>().sqrt())
            .sum()
    }

    /// #380: 離れた 2 つの円では、縦横の比が 1.6 を超えるマスでも、接点の候補はほとんど出ない（前は頂点の 9 割が候補になった）。
    /// 接する円では、接点のそばの頂点が候補に残る
    #[test]
    fn tangent_candidates_are_few_in_any_aspect() {
        for (nx, ny) in [(1.0, 1.0), (1.0, 2.5), (3.0, 1.0)] {
            let cell = [0.01 * nx, 0.01 * ny];
            // 単位円の、マスの縦横ごとの頂点（隣り合う線分の端が 2 回ずつ並ぶ）
            let steps = 400;
            let pts: Vec<[f64; 3]> = (0..steps)
                .flat_map(|k| [k, k + 1])
                .map(|k| {
                    let t = std::f64::consts::TAU * k as f64 / steps as f64;
                    [t.cos(), t.sin(), 0.0]
                })
                .collect();
            let count = |c: f64, r: f64| {
                let g: Vec<f64> = pts.iter().map(|p| (p[0] - c).powi(2) + p[1].powi(2) - r * r).collect();
                super::tangent_candidates(&pts, &g, cell)
            };
            assert!(count(3.0, 0.5).len() <= 2, "離れた円 {nx}×{ny}: {}", count(3.0, 0.5).len());
            let touch = count(1.5, 0.5);
            assert!(!touch.is_empty() && touch.len() <= 4, "接する円 {nx}×{ny}: {}", touch.len());
            assert!(touch.iter().any(|&(k, _, _)| (pts[k][0] - 1.0).abs() < 1e-3), "接点 (1, 0) {nx}×{ny}");
        }
    }

    #[test]
    fn sum_of_squares_is_split_into_parts() {
        let parts = |s: &str| prog(s).common_zero_sets().map(|v| v.iter().map(|p| p.len()).collect::<Vec<_>>());
        assert_eq!(parts("x^2 + y^2"), Some(vec![2]));
        assert_eq!(parts("x^2 - (-y^2)"), Some(vec![2]));
        assert_eq!(parts("-(x - 1)^2 - 3 abs(y z - 1)"), Some(vec![2]));
        assert_eq!(parts("x^2 + y^2 + z^4"), Some(vec![3]));
        assert_eq!(parts("(x^2 + y^2) ((x - 1)^2 + z^2 + y^2)"), Some(vec![2, 3]));
        assert_eq!(parts("sqrt((x^2 + y^2 - 4)^2 + z^2)"), Some(vec![2]));
        // 面になるもの・0 以上と言えないもの
        assert_eq!(parts("x^2 + y^2 - 1"), None);
        assert_eq!(parts("x^2 - y^2"), None);
        assert_eq!(parts("x^3 + y^2"), None);
        assert_eq!(parts("(x^2 + y^2) (z - 1)"), None);
        assert_eq!(parts("(x - 1)^2"), None);
    }

    #[test]
    fn region_without_thin_walls() {
        // 0 ≤ xy ≤ x, x ≤ 2, |z| ≤ 1: x > 0, 0 ≤ y ≤ 1 の板。x = 0 の面では xy も x − xy も 0 なので、y < 0・y > 1 の所にも
        // 厚さ 0 の壁がある（集合としては入っている）が、描かない。x = 0, 0 ≤ y ≤ 1 の面（板の端）は 1 枚だけ描く
        let cuts = ["-x y", "x y - x", "x - 2", "z - 1", "-z - 1"].map(prog);
        let m = region_faces(&cuts, &[], DOM, 40, 60, Refine::Normal, true);
        let p = &m.positions;
        let mut wall = 0.0;
        for t in m.indices.chunks_exact(3) {
            let v = |k: usize, c: usize| p[t[k] as usize * 3 + c] as f64;
            let c = [0, 1, 2].map(|a| (v(0, a) + v(1, a) + v(2, a)) / 3.0);
            assert!(c[0] > -1e-3 && c[1] > -1e-3 && c[1] < 1.0 + 1e-3, "{c:?}");
            if c[0].abs() < 1e-3 {
                let e = |a: usize, b: usize| [0, 1, 2].map(|k| v(b, k) - v(a, k));
                let (u, w) = (e(0, 1), e(0, 2));
                wall += 0.5 * (u[1] * w[2] - u[2] * w[1]).abs();
            }
        }
        // x = 0 の面: 1 × 2
        assert!((wall - 2.0).abs() < 0.05, "{wall}");
    }

    #[test]
    fn line_of_two_surfaces() {
        let h = cell(DOM, 40);
        // x² + y² = 0: z 軸。回した式（格子に重ならない線）でも同じ
        for src in ["x^2 + y^2", "(x + 0.3 y - 0.2 z)^2 + (y - 0.7 z + 0.1)^2"] {
            let sets = prog(src).common_zero_sets().unwrap();
            let (m, kind) = common_zero_sets(&sets, DOM, 40, Refine::Normal);
            assert_eq!(kind, "陰関数（線だけの解）");
            let pts = ends(&m);
            assert!(!pts.is_empty(), "{src}");
            for p in &pts {
                for q in &sets[0] {
                    let cols = [vec![p[0]], vec![p[1]], vec![p[2]]];
                    assert!(values_at(q, &cols)[0].abs() < 1e-4, "{src}: {p:?}");
                }
            }
        }
        // 円 x² + y² = 4, z = 0 の長さは 4π（表示範囲に全部入る）
        let sets = prog("(x^2 + y^2 - 4)^2 + z^2").common_zero_sets().unwrap();
        let (m, _) = common_zero_sets(&sets, DOM, 40, Refine::Normal);
        let len = length(&m);
        assert!((len - 4.0 * std::f64::consts::PI).abs() < 0.02 * 4.0 * std::f64::consts::PI, "{len}");
        for p in ends(&m) {
            let r = (p[0] * p[0] + p[1] * p[1]).sqrt();
            assert!((r - 2.0).abs() < 1e-3 * h && p[2].abs() < 1e-3 * h, "{p:?}");
        }
    }

    #[test]
    fn tangent_poles_are_not_drawn() {
        // tan(x)² + y² = 0 の解は x = kπ, y = 0 の線。sin/cos に直さない tan の極（x = π/2 など）で符号が変わる所は、寄らないので描かない
        let sets = prog("tan(x)^2 + y^2").common_zero_sets().unwrap();
        let (m, _) = common_zero_sets(&sets, DOM, 40, Refine::Normal);
        let pts = ends(&m);
        assert!(!pts.is_empty());
        for p in pts {
            let k = (p[0] / std::f64::consts::PI).round();
            assert!((p[0] - k * std::f64::consts::PI).abs() < 1e-4 && p[1].abs() < 1e-4, "{p:?}");
        }
    }

    #[test]
    fn points_of_three_surfaces() {
        let sets = prog("x^2 + y^2 + z^2").common_zero_sets().unwrap();
        let (m, kind) = common_zero_sets(&sets, DOM, 40, Refine::Normal);
        assert_eq!(kind, "陰関数（点だけの解）");
        let pts = ends(&m);
        assert_eq!(pts.len(), 2, "{pts:?}");
        assert!(pts.iter().all(|p| p.iter().all(|v| v.abs() < 1e-6)));
        // 2 つの円の交わり: (x² + y² − 4)² + z² + (x − y)² = 0 → (±√2, ±√2, 0) の 2 点
        let sets = prog("(x^2 + y^2 - 4)^2 + z^2 + (x - y)^2").common_zero_sets().unwrap();
        let (m, _) = common_zero_sets(&sets, DOM, 40, Refine::Normal);
        let mut pts = ends(&m);
        pts.dedup();
        assert_eq!(pts.len(), 2, "{pts:?}");
        for p in pts {
            assert!((p[0].abs() - 2f64.sqrt()).abs() < 1e-5 && (p[0] - p[1]).abs() < 1e-5 && p[2].abs() < 1e-5, "{p:?}");
        }
    }
}

/// 3D の 2 つの式 F₁ = F₂ = 0 の、面どうしが接するだけの所（#119・#206）。F₁ = 0 の面の上で F₂ が符号を変えない（または変えても
/// わずかな）とき、F₂ の値が両隣より小さい「谷」の頂点から、F₁ = F₂ = 0 へ寄せる（ガウス・ニュートン法。接する所では
/// ヤコビ行列の階数が落ちるので、λ を足した最小二乗の一歩を 60 回まで）。寄った点のまわりの小さい箱（半径 10⁻⁶ h）で区間演算をして、
/// F₂ が 0 になりうる点だけを残す（中心の距離 2.00001 の球 2 つは残らない）。戻り値は、互いに 0.25h より離れた点
pub fn touching_points(f1: &Program, f2: &Program, surface: &Mesh, dom: Domain, n: usize) -> Vec<[f64; 3]> {
    use crate::interval::{Interval, Range};
    let pos: Vec<[f64; 3]> = surface.positions.chunks_exact(3).map(crate::origin::abs3).collect();
    if pos.is_empty() || surface.indices.is_empty() {
        return Vec::new();
    }
    let h = cell(dom, n);
    // 頂点は面から 10⁻⁴ マスほどずれている。そのままの値だと、内側から接する球のように F₂ の符号が変わって見える
    let pos = onto_surface(f1, &pos, h);
    let g = values_at(f2, &cols_of(&pos));
    let scale = g.iter().filter(|v| v.is_finite()).fold(0.0f64, |m, v| m.max(v.abs()));
    if scale == 0.0 {
        return Vec::new();
    }
    // 符号の変わる所（交わる線）のそばは、接するだけの所ではない（わずかな丸めの値 |F₂| ≤ 10⁻⁹ × 最大 は数えない）。
    // 交わる線と接する点の両方がある組もあるので、頂点ごとに、隣と符号がそろっているかを見る
    let tiny = 1e-9 * scale;
    let (pos_n, neg_n) = g.iter().filter(|v| v.is_finite()).fold((0, 0), |(p, q), &v| (p + (v > tiny) as usize, q + (v < -tiny) as usize));
    let mixed = pos_n.min(neg_n) > 0;
    let sign = if pos_n >= neg_n { 1.0 } else { -1.0 };
    // 頂点の隣（三角形の辺）
    let mut nbr: Vec<Vec<u32>> = vec![Vec::new(); pos.len()];
    for t in surface.indices.chunks_exact(3) {
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            if !nbr[a as usize].contains(&b) {
                nbr[a as usize].push(b);
            }
            if !nbr[b as usize].contains(&a) {
                nbr[b as usize].push(a);
            }
        }
    }
    // 谷の頂点: 値 a = sign·F₂ が、向かい合う 2 つの隣（間の向きが 120° より開いた組）のどちらより大きくなく、片方よりは小さい
    // （接する線を挟んで頂点が左右同じに並ぶと、いちばん小さい 2 つの値が同じになる）
    let a = |k: usize| if mixed { g[k].abs() } else { sign * g[k] };
    let mut seeds: Vec<[f64; 3]> = Vec::new();
    for k in 0..pos.len() {
        if !g[k].is_finite() || a(k) > 0.25 * scale {
            continue;
        }
        let around = &nbr[k];
        if mixed && around.iter().any(|&q| g[q as usize] * g[k] <= 0.0) {
            continue;
        }
        let valley = around.iter().enumerate().any(|(i, &p)| {
            around[i + 1..].iter().any(|&q| {
                let (p, q) = (p as usize, q as usize);
                let (u, v) = ([0, 1, 2].map(|c| pos[p][c] - pos[k][c]), [0, 1, 2].map(|c| pos[q][c] - pos[k][c]));
                let dot = u[0] * v[0] + u[1] * v[1] + u[2] * v[2];
                let len = (u.iter().map(|x| x * x).sum::<f64>() * v.iter().map(|x| x * x).sum::<f64>()).sqrt();
                dot < -0.5 * len && a(p) >= a(k) && a(q) >= a(k) && a(p).max(a(q)) > a(k)
            })
        });
        if valley {
            seeds.push(pos[k]);
        }
        if seeds.len() > 20_000 {
            break;
        }
    }
    // ガウス・ニュートン法（まとめて計算する）
    let d = 1e-6 * h;
    // 交わる線のある組では、2 つの面の向きが大きく違う谷（sin² θ > 1/4）は、接する所のそばではないので、寄せる前に外す
    if mixed && !seeds.is_empty() {
        let (a, b) = (gradients(f1, &seeds, 1e-5 * h), gradients(f2, &seeds, 1e-5 * h));
        let mut k = 0;
        seeds.retain(|_| {
            k += 1;
            1.0 - cos2(a[k - 1], b[k - 1]) < 0.25
        });
    }
    let start = seeds.clone();
    let mut cur = seeds;
    let mut alive = vec![true; cur.len()];
    for _ in 0..60 {
        let mut c: [Vec<f64>; 3] = Default::default();
        for p in &cur {
            for s in 0..7 {
                for (axis, col) in c.iter_mut().enumerate() {
                    let off = if s > 0 && (s - 1) / 2 == axis { if s % 2 == 1 { d } else { -d } } else { 0.0 };
                    col.push(p[axis] + off);
                }
            }
        }
        let (v1, v2) = (values_at(f1, &c), values_at(f2, &c));
        for (k, p) in cur.iter_mut().enumerate() {
            if !alive[k] {
                continue;
            }
            let f = [v1[7 * k], v2[7 * k]];
            let grad = |v: &[f64]| [0, 1, 2].map(|axis| (v[7 * k + 1 + 2 * axis] - v[7 * k + 2 + 2 * axis]) / (2.0 * d));
            let (j1, j2) = (grad(&v1), grad(&v2));
            if f.iter().chain(&j1).chain(&j2).any(|x| !x.is_finite()) {
                alive[k] = false;
                continue;
            }
            let dot = |x: &[f64; 3], y: &[f64; 3]| x[0] * y[0] + x[1] * y[1] + x[2] * y[2];
            let (a11, a12, a22) = (dot(&j1, &j1), dot(&j1, &j2), dot(&j2, &j2));
            let lambda = 1e-10 * (a11 + a22);
            let (b11, b22) = (a11 + lambda, a22 + lambda);
            let det = b11 * b22 - a12 * a12;
            if det == 0.0 || !det.is_finite() {
                alive[k] = false;
                continue;
            }
            let y = [(b22 * f[0] - a12 * f[1]) / det, (b11 * f[1] - a12 * f[0]) / det];
            let mut step = [0, 1, 2].map(|axis| j1[axis] * y[0] + j2[axis] * y[1]);
            let len = dot(&step, &step).sqrt();
            if len > h {
                step = step.map(|s| s * h / len);
            }
            for axis in 0..3 {
                p[axis] -= step[axis];
            }
        }
    }
    let rad = 1e-6 * h;
    let mut out: Vec<[f64; 3]> = Vec::new();
    for (k, p) in cur.into_iter().enumerate() {
        // 交わる線のある組では、寄せた先が交わる線（2 つの面の向きが違う所）なら、接する点ではない
        let far = || (0..3).map(|c| (p[c] - start[k][c]).powi(2)).sum::<f64>() > (2.0 * h).powi(2);
        if mixed && alive[k] && (far() || !parallel_at(f1, f2, p, h)) {
            continue;
        }
        if !alive[k] || (0..3).any(|c| p[c] < dom.lo[c] - 1e-9 || p[c] > dom.hi[c] + 1e-9) {
            continue;
        }
        let boxes: Vec<Interval> = (0..3).map(|c| Interval::new(p[c] - rad, p[c] + rad)).collect();
        let may = |f: &Program| match f.eval_interval(&boxes) {
            Range::Known(i) => i.lo <= 0.0 && 0.0 <= i.hi,
            Range::Unknown => {
                let v = values_at(f, &[vec![p[0]], vec![p[1]], vec![p[2]]])[0];
                v.abs() <= 1e-9 * scale.max(1.0)
            }
        };
        if may(f1) && may(f2) && !out.iter().any(|q| (0..3).map(|c| (q[c] - p[c]).powi(2)).sum::<f64>() < (0.25 * h).powi(2)) {
            out.push(p);
        }
    }
    out
}

/// 点 `p` で、2 つの面の法線がほとんど平行か（接しているか）
fn parallel_at(f1: &Program, f2: &Program, p: [f64; 3], h: f64) -> bool {
    let [a, b] = [f1, f2].map(|f| gradients(f, &[p], 1e-5 * h)[0]);
    1.0 - cos2(a, b) < 1e-6
}

/// 2 つの向きのなす角の cos²（どちらかが 0 か、計算できなければ 0）
fn cos2(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dot = |x: [f64; 3], y: [f64; 3]| x[0] * y[0] + x[1] * y[1] + x[2] * y[2];
    let size = dot(a, a) * dot(b, b);
    if size > 0.0 && size.is_finite() { dot(a, b).powi(2) / size } else { 0.0 }
}

/// F₂ が F₁ = 0 の面（`surface`）の上でどこでもほぼ 0（|F₂| ≤ 10⁻⁷ × 表示範囲での |F₂| の最大）か。
/// 1 本目と同じ面になる 2 本目の式（2x² + 2y² + 2z² = 2）・恒等式（z = z）（#206）
pub fn vanishes_on(f1: &Program, f2: &Program, surface: &Mesh, dom: Domain) -> bool {
    // 頂点（多くても 2,000 個）を、F₁ = 0 の上へ寄せてから調べる（メッシュの頂点は面から少しずれている）
    let all: Vec<[f64; 3]> =
        surface.positions.chunks_exact(3).filter(|p| p.iter().all(|v| v.is_finite())).map(crate::origin::abs3).collect();
    if all.is_empty() {
        return false;
    }
    let step = (all.len() / 2000).max(1);
    let mut pos: Vec<[f64; 3]> = all.into_iter().step_by(step).collect();
    let h = (0..3).map(|a| dom.hi[a] - dom.lo[a]).fold(f64::INFINITY, f64::min) * 1e-7;
    for _ in 0..4 {
        let mut c: [Vec<f64>; 3] = Default::default();
        for p in &pos {
            for s in 0..4 {
                for (axis, col) in c.iter_mut().enumerate() {
                    col.push(p[axis] + if s > 0 && s - 1 == axis { h } else { 0.0 });
                }
            }
        }
        let v = values_at(f1, &c);
        for (k, p) in pos.iter_mut().enumerate() {
            let f = v[4 * k];
            let g = [0, 1, 2].map(|a| (v[4 * k + 1 + a] - f) / h);
            let n2 = g[0] * g[0] + g[1] * g[1] + g[2] * g[2];
            if f.is_finite() && n2 > 0.0 && n2.is_finite() {
                for a in 0..3 {
                    p[a] -= f * g[a] / n2;
                }
            }
        }
    }
    let k = 9;
    let mut grid: Vec<[f64; 3]> = Vec::with_capacity(k * k * k);
    for i in 0..k * k * k {
        let idx = [i % k, i / k % k, i / (k * k)];
        grid.push([0, 1, 2].map(|c| dom.lo[c] + (dom.hi[c] - dom.lo[c]) * (idx[c] as f64 + 0.5) / k as f64));
    }
    let scale = values_of(f2)(&grid).into_iter().filter(|v| v.is_finite()).fold(0.0f64, |m, v| m.max(v.abs()));
    let on = values_of(f2)(&pos);
    if !on.iter().all(|v| v.is_finite() && v.abs() <= 1e-7 * scale.max(f64::MIN_POSITIVE)) {
        return false;
    }
    // 全体の最大だけで比べると、値の大きさが場所で何桁も違う式（±50 の $y=e^x$ と $y=x^2$。最大は 5 × 10²¹）では、まるで違う曲線も同じになる。
    // 点ごとに、表示範囲の幅の 1/20 離れた所の値とも比べる
    let mut around: Vec<[f64; 3]> = Vec::with_capacity(6 * pos.len());
    for p in &pos {
        for s in 0..6 {
            let d = 0.05 * (dom.hi[s / 2] - dom.lo[s / 2]);
            around.push([0, 1, 2].map(|a| if a == s / 2 { p[a] + if s % 2 == 0 { d } else { -d } } else { p[a] }));
        }
    }
    let near = values_of(f2)(&around);
    let same = on.iter().zip(near.chunks_exact(6)).all(|(v, w)| {
        let size = w.iter().filter(|w| w.is_finite()).fold(0.0f64, |m, w| m.max(w.abs()));
        // まわりも 0（面積のある解・恒等式）なら、全体の大きさで
        size == 0.0 || v.abs() <= 1e-6 * size
    });
    if !same {
        return false;
    }
    // e^x は、縮小した範囲の 1/20 進むだけで 10²¹ 倍になるので、値ではどこでも小さく見える（±500 の $y=e^x$ と $y=100x$）。
    // F₂ = 0 までの 1 次の見積もりの距離 |F₂| / |∇F₂| も、表示範囲の幅の 10⁻³ 倍を超える点がほとんど無いことを確かめる
    let (width, slopes) = (1e7 * h, gradients(f2, &pos, h));
    let far = on.iter().zip(slopes).filter(|(v, g)| v.abs() > 1e-3 * width * g.iter().map(|c| c * c).sum::<f64>().sqrt()).count();
    far * 20 <= on.len()
}

/// 不等式の領域の境目の面どうしの間の、ふつうの厚さ（面ごとの重心から、ほかの面 G_j = 0 までの距離の見積もり |G_j| / |∇G_j| の
/// 最も近いものの中央値）。格子のマスの 1/10 より薄ければその値（説明に出す。#143）
pub fn thin_region(cuts: &[Program], mesh: &Mesh, h: f64) -> Option<f64> {
    if cuts.len() < 2 {
        return None;
    }
    let p = &mesh.positions;
    let at = |k: u32, c: usize| crate::origin::abs64(p[k as usize * 3 + c], c);
    let centers: Vec<[f64; 3]> = mesh.indices.chunks_exact(3).step_by((mesh.indices.len() / 3 / 2000).max(1)).map(|t| [0, 1, 2].map(|c| (at(t[0], c) + at(t[1], c) + at(t[2], c)) / 3.0)).collect();
    if centers.is_empty() {
        return None;
    }
    // 重心ごとの、各面までの距離の見積もり
    let estimate = |pts: &[[f64; 3]]| -> Vec<Vec<f64>> {
        cuts.iter()
            .map(|g| {
                let v = values_at(g, &cols_of(pts));
                let d = gradients(g, pts, 1e-6 * h);
                (0..pts.len())
                    .map(|k| {
                        let len = (d[k][0] * d[k][0] + d[k][1] * d[k][1] + d[k][2] * d[k][2]).sqrt();
                        if v[k].is_finite() && len > 0.0 && len.is_finite() { v[k].abs() / len } else { f64::INFINITY }
                    })
                    .collect()
            })
            .collect()
    };
    let first = estimate(&centers);
    // 最も近い面（自分の面）の上へ寄せてから、ほかの面までの距離を測る
    let own: Vec<usize> = (0..centers.len()).map(|k| (0..cuts.len()).min_by(|&a, &b| first[a][k].total_cmp(&first[b][k])).unwrap_or(0)).collect();
    let mut moved = centers.clone();
    for (j, g) in cuts.iter().enumerate() {
        let idx: Vec<usize> = (0..centers.len()).filter(|&k| own[k] == j).collect();
        let pts: Vec<[f64; 3]> = idx.iter().map(|&k| centers[k]).collect();
        for (&k, p) in idx.iter().zip(onto_surface(g, &pts, h)) {
            moved[k] = p;
        }
    }
    let second = estimate(&moved);
    // 同じ面（距離がほぼ 0）は数えない
    let dists: Vec<f64> = (0..centers.len())
        .map(|k| (0..cuts.len()).filter(|&j| j != own[k]).map(|j| second[j][k]).filter(|&d| d > 1e-9 * h).fold(f64::INFINITY, f64::min))
        .collect();
    let mut finite: Vec<f64> = dists.into_iter().filter(|d| d.is_finite()).collect();
    if finite.is_empty() {
        return None;
    }
    finite.sort_by(f64::total_cmp);
    let median = finite[finite.len() / 2];
    (median < 0.1 * h).then_some(median)
}

/// 3D の連立の 2 本の等式の片方が「座標 = その座標を使わない式」（$z = x^4$・$z = 0.999999$）のときの、
/// もう片方へ代入した平面の陰関数（文書 22 の RC5）。接する交わり（$z = x^4, z = 0$）は 2 つの面の符号が変わらず、
/// 小さい円（球と $z = 0.999999$）は 3D の格子の 1 マスより小さく、[`intersection_curve`] では描けない。
/// 代入した $G(u, v) = 0$ は 2D の陰関数の道（重根の書き換え・孤立した点も）で描ける
#[derive(Debug, Clone)]
pub struct Substituted {
    /// 代入した座標（0: 横, 1: 奥, 2: 縦）
    pub axis: usize,
    /// 代入した後の式 $G(u, v)$（変数は残りの 2 つの座標。[`crate::equation::others`] の順）
    pub g: Program,
    /// 座標の式 $h(u, v)$（変数は `g` と同じ）
    pub h: Program,
}

/// [`Substituted`] の $G(u, v) = 0$ を平面の陰関数として描き（`n` は 2D の曲線の格子）、点を $(u, v, h(u, v))$ に戻した曲線のメッシュ
/// （線分の列と NaN の切れ目。孤立した点は同じ点 2 つと NaN）。$h$ が表示範囲の外へ出る所は切る
pub fn substituted_curve(s: &Substituted, dom: Domain, n: usize) -> Mesh {
    let a = s.axis;
    let (u, v) = crate::equation::others(a);
    let flat = Domain { lo: [dom.lo[u], dom.lo[v], dom.lo[a]], hi: [dom.hi[u], dom.hi[v], dom.hi[a]] };
    let o = crate::origin::origin();
    // 平面の曲線は、基準点を (u, v) の順に並べ替えて作り、f64 の (u, v) に戻す（NaN は切れ目）
    let uv: Vec<Option<[f64; 2]>> = {
        let _scope = crate::origin::Scope::enter([o[u], o[v], 0.0]);
        let (curve, extra) = mesh::implicit_curve_2d_parts(&s.g, flat, n);
        let mut pos = curve.positions;
        if !extra.is_empty() {
            pos.extend_from_slice(&[f32::NAN; 3]);
            pos.extend(extra);
        }
        pos.chunks_exact(3)
            .map(|q| (q[0].is_finite() && q[1].is_finite()).then(|| [crate::origin::abs64(q[0], 0), crate::origin::abs64(q[1], 1)]))
            .collect()
    };
    let h_at = |pts: &[[f64; 2]]| -> Vec<f64> {
        let (us, vs): (Vec<f64>, Vec<f64>) = pts.iter().map(|p| (p[0], p[1])).unzip();
        let mut out = vec![C::new(0.0, 0.0); pts.len()];
        s.h.eval_batch(&[&us, &vs], &mut out);
        out.into_iter().map(as_real).collect()
    };
    let finite: Vec<[f64; 2]> = uv.iter().flatten().copied().collect();
    let mut hs = h_at(&finite).into_iter();
    let mut positions = Vec::with_capacity(uv.len() * 3);
    for q in &uv {
        let p = q.and_then(|[pu, pv]| {
            let w = hs.next()?;
            let mut p = [0.0; 3];
            (p[u], p[v], p[a]) = (pu, pv, w);
            w.is_finite().then_some(p)
        });
        match p {
            Some(p) => positions.extend(crate::origin::p32(p)),
            None => positions.extend_from_slice(&[f32::NAN; 3]),
        }
    }
    // 座標の式の値が表示範囲の外の所を切る（境目は線分の上で求める）
    let (lo, hi) = (dom.lo[a], dom.hi[a]);
    let tol = 1e-9 * (hi - lo).abs();
    clip_segments(
        &mut positions,
        &mut |pts: &[[f64; 3]]| {
            let flat: Vec<[f64; 2]> = pts.iter().map(|p| [p[u], p[v]]).collect();
            h_at(&flat).into_iter().map(|w| if w.is_finite() { (lo - tol - w).max(w - hi - tol) } else { 1.0 }).collect()
        },
        12,
    );
    Mesh { positions, ..Default::default() }
}

/// 曲線のメッシュ（点の列と NaN の切れ目）の線の長さの合計（点だけの列は 0）
pub fn curve_length(positions: &[f32]) -> f64 {
    let mut total = 0.0;
    let mut prev: Option<[f64; 3]> = None;
    for q in positions.chunks_exact(3) {
        if q.iter().all(|v| v.is_finite()) {
            let p = [q[0], q[1], q[2]].map(f64::from);
            if let Some(r) = prev {
                total += (0..3).map(|c| (p[c] - r[c]).powi(2)).sum::<f64>().sqrt();
            }
            prev = Some(p);
        } else {
            prev = None;
        }
    }
    total
}
