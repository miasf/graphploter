//! 図が式と合っているかの点検: 式の表を 1 行ずつ画面と同じ入口で描き、図の点を式に入れ直す（流し方は `core/scripts/figures/README.md`）。
//!
//!     cargo run --profile fasttest --example figure_check -- 行.tsv 出力.tsv [--jobs 4] [--secs 20] [--zoom 10] [--shift 0.7] [--slide 1.3] [--swap]
//!
//! 行.tsv の欄は `row_digest` と同じ（名前・次元・2D・範囲・スライダー・ほかの行・式）。答えを手で用意せず、次の 3 つを調べる。
//!
//! - **満たすか**: 線の上の点（頂点と、その間）・三角形の頂点と重心の近くに、式 $F=0$ の本当の解があるか。符号の変わり目は二分法で詰め、
//!   $|F|$ が小さくならない所（極・跳び）は解と数えない
//! - **描き落とし**: 表示範囲の細かい格子で見つけた解の近くに、図があるか。符号の変わらない解（接する所）も、ニュートン法で詰めて見る
//! - **領域**: 不等式の塗りの内外が、不等式の真偽と同じか。境目に線があるか
//!
//! ずれは表示範囲の幅に対する割合で、線の太さ（1/1000）・その 3 倍・1/100 の 3 段に分けて数える（曲面は 5 倍ずつ粗く）。
//! 出力の欄: 名前・終わり方・種類・頂点の数・ms・調べた点・ずれ 3 段・調べた解・落ち 3 段・いちばん悪い所・種類の文

#[path = "figure_check/pixels.rs"]
mod pixels;
#[path = "figure_check/views.rs"]
mod views;

use graph_core::equation::{Plot, Space};
use graph_core::eval::{Params, Program};
use graph_core::{definitions, mesh, plot, MeshResult};
use num_complex::Complex64;
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{channel, Receiver};
use std::sync::Mutex;
use std::time::{Duration, Instant};

type P3 = [f64; 3];

// ───────── 行を読む・描く ─────────

struct Row<'a> {
    name: &'a str,
    dims: usize,
    flat: bool,
    view: [f64; 6],
    params: &'a str,
    defs: &'a str,
    src: &'a str,
}

fn row(line: &str) -> Option<Row<'_>> {
    let [name, dims, flat, view, params, defs, src] = line.split('\t').collect::<Vec<_>>()[..] else { return None };
    let view: Vec<f64> = view.split(',').filter_map(|v| v.parse().ok()).collect();
    Some(Row { name, dims: dims.parse().ok()?, flat: flat == "1", view: view.try_into().ok()?, params, defs, src })
}

const TAU: f64 = std::f64::consts::TAU;

/// 画面と同じ入口で描く。`vars` は媒介変数の名前（範囲はどれも 0〜2π）
fn draw(src: &str, defs: &str, names: &[String], values: &[f64], vars: &[String], r: &Row) -> Option<MeshResult> {
    definitions(defs);
    let ranges: Vec<f64> = vars.iter().flat_map(|_| [0.0, TAU]).collect();
    let n = r.dims;
    let m = graph_core::equation::rot_dims(n);
    plot(
        src, &r.view, 150, 80, &vars.join(","), &ranges, &names.join(","), values, "", n as u32, &[0, 1, 2], &vec![0.0; n],
        &vec![f64::NAN; 2 * n], "", &[], 24, &vec![0.0; m * (m - 1) / 2], &vec![0.0; m], 0.0, 0, false, r.flat, 1, false, 0,
    )
    .ok()
}

fn read(src: &str, defs: &str, r: &Row, names: &[String], values: &[f64]) -> Result<graph_core::views::Look, String> {
    let params: Params = names.iter().zip(values.chunks_exact(2)).map(|(n, v)| (n.clone(), Complex64::new(v[0], v[1]))).collect();
    let mut rows = [src.to_string()];
    let _defs = graph_core::generic::install(defs, &mut rows, &params)?;
    graph_core::views::look(&rows[0], &params, &Space::basic(r.dims, [0, 1, 2], vec![0.0; r.dims]), r.view, r.flat, "")
}

// ───────── 表示範囲と、式の値 ─────────

/// 表示範囲。点は「範囲の幅を 1 とした座標」で扱う（ずれの大きさを画面の割合で測るため）
#[derive(Clone, Copy)]
struct Frame {
    lo: P3,
    size: P3,
    flat: bool,
}

impl Frame {
    fn world(&self, q: P3) -> P3 {
        std::array::from_fn(|k| if k == 2 && self.flat { 0.0 } else { self.lo[k] + q[k] * self.size[k] })
    }
    fn unit(&self, p: P3) -> P3 {
        std::array::from_fn(|k| if k == 2 && self.flat { 0.0 } else { (p[k] - self.lo[k]) / self.size[k] })
    }
    fn axes(&self) -> usize {
        if self.flat { 2 } else { 3 }
    }
    fn inside(&self, q: &P3, m: f64) -> bool {
        (0..self.axes()).all(|k| q[k] >= m && q[k] <= 1.0 - m)
    }
}

/// 図の満たす式 1 本 F = 0。点はまとめて渡す
#[derive(Clone)]
struct Field {
    prog: Program,
    /// 陽関数なら、値になる座標
    axis: Option<usize>,
    frame: Frame,
}

impl Field {
    fn eval(&self, qs: &[P3]) -> Vec<f64> {
        let ps: Vec<P3> = qs.iter().map(|q| self.frame.world(*q)).collect();
        let cols: Vec<Vec<f64>> = (0..3).filter(|k| Some(*k) != self.axis).map(|k| ps.iter().map(|p| p[k]).collect()).collect();
        let mut out = vec![0.0; ps.len()];
        let refs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
        self.prog.eval_batch_real(&refs, &mut out);
        if let Some(a) = self.axis {
            out.iter_mut().zip(&ps).for_each(|(v, p)| *v = p[a] - *v);
        }
        out
    }

    /// 符号の違う 2 点の間を詰めて、本当の解なら、その点。極・跳びは None
    fn roots(&self, pairs: &[(P3, P3)], ends: &[(f64, f64)]) -> Vec<Option<P3>> {
        let (mut ab, mut f) = (pairs.to_vec(), ends.to_vec());
        for _ in 0..60 {
            let mid: Vec<P3> = ab.iter().map(|(a, b)| lerp(a, b, 0.5)).collect();
            for (k, v) in self.eval(&mid).into_iter().enumerate() {
                if v == 0.0 {
                    (ab[k], f[k]) = ((mid[k], mid[k]), (0.0, 0.0));
                } else if v.is_nan() {
                    f[k] = (f64::NAN, f64::NAN);
                } else if (v < 0.0) == (f[k].0 < 0.0) {
                    (ab[k].0, f[k].0) = (mid[k], v);
                } else {
                    (ab[k].1, f[k].1) = (mid[k], v);
                }
            }
        }
        ab.iter().zip(&f).zip(ends).map(|((p, f), e)| (f.0.abs().max(f.1.abs()) <= 1e-2 * e.0.abs().max(e.1.abs())).then_some(p.0)).collect()
    }

    /// 点ごとに、半径 tol の中に本当の解があるか
    fn near_root(&self, qs: &[P3], tol: f64) -> Vec<bool> {
        let n = self.frame.axes();
        let mut ok = vec![false; qs.len()];
        // 1 次の見積もり: 1 歩進めて |F| がはっきり小さくなる（極では、2 倍離れるだけなので 1/2 にしかならない）
        let f0 = self.eval(qs);
        let (step, next) = self.newton(qs, &f0, 1e-6);
        let f1 = self.eval(&next);
        for k in 0..qs.len() {
            ok[k] = f0[k] == 0.0 || (step[k] <= tol && f1[k].abs() < 0.3 * f0[k].abs());
        }
        // 残りは、まわりの点との間の符号の変わり目を詰める
        let rest: Vec<usize> = (0..qs.len()).filter(|&k| !ok[k]).collect();
        let dirs = directions(n);
        for part in rest.chunks(512) {
            let mut ring = Vec::with_capacity(part.len() * dirs.len() * 2);
            for &k in part {
                for r in [0.35 * tol, tol] {
                    ring.extend(dirs.iter().map(|d| [qs[k][0] + r * d[0], qs[k][1] + r * d[1], qs[k][2] + r * d[2]]));
                }
            }
            let v = self.eval(&ring);
            let (mut pairs, mut ends, mut owner) = (Vec::new(), Vec::new(), Vec::new());
            let (mut rims, mut rim_owner): (Vec<(P3, f64, P3)>, Vec<usize>) = (Vec::new(), Vec::new());
            for (i, &k) in part.iter().enumerate() {
                let m = dirs.len();
                let at = |j: usize| i * m * 2 + j;
                let mut put = |a: P3, fa: f64, b: P3, fb: f64| {
                    if fa == 0.0 || fb == 0.0 {
                        ok[k] = true;
                    } else if fa * fb < 0.0 || (fa < 0.0) != (fb < 0.0) && fa.is_finite() && fb.is_finite() {
                        pairs.push((a, b));
                        ends.push((fa, fb));
                        owner.push(k);
                    } else if fa.is_finite() != fb.is_finite() {
                        rims.push(if fa.is_finite() { (a, fa, b) } else { (b, fb, a) });
                        rim_owner.push(k);
                    }
                };
                for j in 0..m {
                    let (a, b) = (at(j), at(m + j));
                    put(qs[k], f0[k], ring[a], v[a]);
                    put(ring[a], v[a], ring[b], v[b]);
                    let (c, d) = (at((j + 1) % m), at(m + (j + 1) % m));
                    put(ring[a], v[a], ring[c], v[c]);
                    put(ring[b], v[b], ring[d], v[d]);
                }
            }
            // 値のある所の縁の値まで見る（√ の端では、縁のごく近くだけで符号が変わる）
            for ((a, fa, (b, fb)), k) in rims.iter().zip(self.rims(&rims)).map(|(r, e)| (r.0, r.1, e)).zip(rim_owner) {
                if fb.abs() <= 1e-4 * fa.abs() {
                    ok[k] = true;
                } else if (fa < 0.0) != (fb < 0.0) {
                    pairs.push((a, b));
                    ends.push((fa, fb));
                    owner.push(k);
                }
            }
            for (r, k) in self.roots(&pairs, &ends).into_iter().zip(owner) {
                ok[k] |= r.is_some();
            }
            // 符号の変わらない解（接する所・尖った点）: 近くのいちばん小さい所から詰める
            let left: Vec<(usize, P3)> = part
                .iter()
                .enumerate()
                .filter(|(_, k)| !ok[**k])
                .filter_map(|(i, &k)| {
                    let own = i * dirs.len() * 2..(i + 1) * dirs.len() * 2;
                    own.filter(|&j| v[j].is_finite()).min_by(|a, b| v[*a].abs().total_cmp(&v[*b].abs())).map(|j| (k, ring[j]))
                })
                .collect();
            let start: Vec<P3> = left.iter().map(|l| l.1).collect();
            for (found, (k, _)) in self.dig(&left.iter().map(|(k, _)| (qs[*k], f0[*k])).collect::<Vec<_>>(), tol).into_iter().zip(&left) {
                ok[*k] |= found;
            }
            for (end, (k, _)) in self.polish(&start).into_iter().zip(&left) {
                ok[*k] |= end.is_some_and(|e| dist(&e, &qs[*k]) <= 1.5 * tol);
            }
        }
        ok
    }

    /// 点ごとに、半径 tol の中で F が中心と逆の符号になる所へ寄っていき（細い山・谷の先）、見つかれば間の解を確かめる
    fn dig(&self, list: &[(P3, f64)], tol: f64) -> Vec<bool> {
        let dirs = directions(self.frame.axes());
        let mut best: Vec<(P3, f64)> = list.to_vec();
        for (c, f) in best.iter_mut() {
            if !f.is_finite() {
                (*c, *f) = (*c, 0.0);
            }
        }
        let sign: Vec<f64> = list.iter().map(|(_, f)| if *f < 0.0 { -1.0 } else { 1.0 }).collect();
        let mut r = tol;
        for round in 0..18 {
            let around: Vec<P3> = best.iter().flat_map(|(c, _)| dirs.iter().map(move |d| [c[0] + r * d[0], c[1] + r * d[1], c[2] + r * d[2]])).collect();
            let v = self.eval(&around);
            for k in 0..best.len() {
                for j in k * dirs.len()..(k + 1) * dirs.len() {
                    if v[j] * sign[k] < best[k].1 * sign[k] && dist(&around[j], &list[k].0) <= 1.05 * tol {
                        best[k] = (around[j], v[j]);
                    }
                }
            }
            r *= if round < 2 { 0.7 } else { 0.55 };
        }
        let hit: Vec<usize> = (0..list.len()).filter(|&k| list[k].1.is_finite() && best[k].1 * list[k].1 < 0.0).collect();
        let pairs: Vec<(P3, P3)> = hit.iter().map(|&k| (list[k].0, best[k].0)).collect();
        let ends: Vec<(f64, f64)> = hit.iter().map(|&k| (list[k].1, best[k].1)).collect();
        let mut out = vec![false; list.len()];
        self.roots(&pairs, &ends).into_iter().zip(hit).for_each(|(r, k)| out[k] = r.is_some());
        // 陽関数は、縦に近ければそれでよい（跳びの端の点）
        if let Some(a) = self.axis {
            let size = self.frame.size[a];
            out.iter_mut().zip(&best).for_each(|(o, b)| *o |= b.1.abs() / size <= tol);
        }
        out
    }

    /// 値のある点から無い点へ詰めた、値のある側の端と、その値
    fn rims(&self, list: &[(P3, f64, P3)]) -> Vec<(P3, f64)> {
        let (mut a, mut b): (Vec<(P3, f64)>, Vec<P3>) = list.iter().map(|(a, f, b)| ((*a, *f), *b)).unzip();
        for _ in 0..200 {
            let mid: Vec<P3> = a.iter().zip(&b).map(|(a, b)| lerp(&a.0, b, 0.5)).collect();
            for (k, v) in self.eval(&mid).into_iter().enumerate() {
                if v.is_finite() { a[k] = (mid[k], v) } else { b[k] = mid[k] }
            }
        }
        a
    }

    fn newton(&self, qs: &[P3], f0: &[f64], h: f64) -> (Vec<f64>, Vec<P3>) {
        let n = self.frame.axes();
        let mut grad = vec![[0.0; 3]; qs.len()];
        for a in 0..n {
            let moved = |s: f64| qs.iter().map(|q| { let mut q = *q; q[a] += s; q }).collect::<Vec<_>>();
            let (p, m) = (self.eval(&moved(h)), self.eval(&moved(-h)));
            for k in 0..qs.len() {
                grad[k][a] = (p[k] - m[k]) / (2.0 * h);
            }
        }
        let steps = grad.iter().zip(f0).map(|(g, f)| {
            let s: f64 = g.iter().map(|x| x * x).sum();
            g.map(|x| if s > 0.0 { -f * x / s } else { f64::NAN })
        });
        steps.zip(qs).map(|(s, q)| (s.iter().map(|x| x * x).sum::<f64>().sqrt(), std::array::from_fn(|k| q[k] + s[k]))).unzip()
    }

    /// ニュートン法を繰り返した先が解なら、その点（重なった解でも、1 回に半分ずつ近づく）
    fn polish(&self, start: &[P3]) -> Vec<Option<P3>> {
        let mut at = start.to_vec();
        let first = self.eval(&at);
        let mut f = first.clone();
        for round in 0..30 {
            // 折れ目（max(x − y, y − x) = 0）の近くでは、差分の幅が折れ目をまたぐと進めないので、だんだん狭くする
            let (_, next) = self.newton(&at, &f, [1e-6, 1e-8, 1e-10][round / 10]);
            let v = self.eval(&next);
            for k in 0..at.len() {
                if v[k].abs() < f[k].abs() {
                    (at[k], f[k]) = (next[k], v[k]);
                }
            }
        }
        at.into_iter().zip(f).zip(first).map(|((p, f), f0)| (f.abs() <= 1e-5 * f0.abs()).then_some(p)).collect()
    }
}

fn lerp(a: &P3, b: &P3, s: f64) -> P3 {
    std::array::from_fn(|k| a[k] + s * (b[k] - a[k]))
}

fn dist(a: &P3, b: &P3) -> f64 {
    (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f64>().sqrt()
}

fn directions(n: usize) -> Vec<P3> {
    if n == 2 {
        return (0..16).map(|k| (k as f64 + 0.13) * TAU / 16.0).map(|t| [t.cos(), t.sin(), 0.0]).collect();
    }
    (0..26)
        .map(|k| {
            let z = 1.0 - (2.0 * k as f64 + 1.0) / 26.0;
            let (r, t) = ((1.0 - z * z).sqrt(), k as f64 * 2.399963);
            [r * t.cos(), r * t.sin(), z]
        })
        .collect()
}

// ───────── 図形の部品と、点からの距離 ─────────

/// 線分（2 点が同じなら点）か三角形を升に分けて持ち、点からの距離を返す
struct Near {
    cell: f64,
    /// これより遠い所は、この長さとする
    far: f64,
    flat: bool,
    parts: Vec<[P3; 3]>,
    bins: HashMap<[i32; 3], Vec<u32>>,
}

impl Near {
    fn new(parts: Vec<[P3; 3]>, far: f64) -> Near {
        let mut cell: f64 = 0.0;
        for k in 0..3 {
            let ends = parts.iter().flatten().fold([f64::INFINITY, f64::NEG_INFINITY], |e, p| [e[0].min(p[k].clamp(-0.2, 1.2)), e[1].max(p[k].clamp(-0.2, 1.2))]);
            cell = cell.max(ends[1] - ends[0]);
        }
        let cell = (cell / 30.0).clamp(far / 60.0, far / 8.0);
        let flat = parts.iter().flatten().all(|p| p[2] == 0.0);
        let mut bins: HashMap<[i32; 3], Vec<u32>> = HashMap::new();
        for (i, p) in parts.iter().enumerate() {
            let key = |f: fn(f64, f64) -> f64| -> [i32; 3] { std::array::from_fn(|k| ((f(f(p[0][k], p[1][k]), p[2][k]).clamp(-0.2, 1.2)) / cell).floor() as i32) };
            let (a, b) = (key(f64::min), key(f64::max));
            for x in a[0]..=b[0] {
                for y in a[1]..=b[1] {
                    for z in a[2]..=b[2] {
                        // 斜めの線分・三角形の箱の、通らない升は除く
                        let c: P3 = [x, y, z].map(|v| (v as f64 + 0.5) * cell);
                        if to_part(&c, p) <= cell * 0.87 {
                            bins.entry([x, y, z]).or_default().push(i as u32);
                        }
                    }
                }
            }
        }
        Near { cell, far, flat, parts, bins }
    }

    /// 距離（`far` より遠ければ、その長さ）。近い升から順に見て、それより近いものが残っていなければやめる
    fn distance(&self, q: &P3) -> f64 {
        let rings = (self.far / self.cell).ceil() as i32;
        let c: [i32; 3] = q.map(|v| (v / self.cell).floor() as i32);
        let mut best = self.far;
        for ring in 0..=rings {
            if best <= (ring - 1).max(0) as f64 * self.cell && ring > 0 {
                break;
            }
            let z_ring = if self.flat { 0 } else { ring };
            for x in -ring..=ring {
                for y in -ring..=ring {
                    for z in -z_ring..=z_ring {
                        if x.abs().max(y.abs()).max(z.abs()) != ring {
                            continue;
                        }
                        for i in self.bins.get(&[c[0] + x, c[1] + y, c[2] + z]).into_iter().flatten() {
                            best = best.min(to_part(q, &self.parts[*i as usize]));
                        }
                    }
                }
            }
        }
        best
    }

    /// 2D の三角形の中か
    fn covers(&self, q: &P3) -> bool {
        let c: [i32; 3] = q.map(|v| (v / self.cell).floor() as i32);
        self.bins.get(&c).into_iter().flatten().any(|i| {
            let [a, b, c] = &self.parts[*i as usize];
            let s = |p: &P3, r: &P3| (r[0] - p[0]) * (q[1] - p[1]) - (r[1] - p[1]) * (q[0] - p[0]);
            let (u, v, w) = (s(a, b), s(b, c), s(c, a));
            (u + v + w).abs() > 1e-14 && ((u >= 0.0 && v >= 0.0 && w >= 0.0) || (u <= 0.0 && v <= 0.0 && w <= 0.0))
        })
    }
}

fn to_segment(q: &P3, a: &P3, b: &P3) -> f64 {
    let l2 = dist(a, b).powi(2);
    let s = if l2 > 0.0 { ((0..3).map(|k| (q[k] - a[k]) * (b[k] - a[k])).sum::<f64>() / l2).clamp(0.0, 1.0) } else { 0.0 };
    dist(q, &lerp(a, b, s))
}

fn to_part(q: &P3, [a, b, c]: &[P3; 3]) -> f64 {
    if b == c {
        return to_segment(q, a, b);
    }
    let sub = |a: &P3, b: &P3| -> P3 { std::array::from_fn(|k| a[k] - b[k]) };
    let dot = |a: &P3, b: &P3| -> f64 { (0..3).map(|k| a[k] * b[k]).sum() };
    let (u, v, w) = (sub(b, a), sub(c, a), sub(q, a));
    let (uu, uv, vv, wu, wv) = (dot(&u, &u), dot(&u, &v), dot(&v, &v), dot(&w, &u), dot(&w, &v));
    let det = uu * vv - uv * uv;
    if det > 1e-30 {
        let (s, t) = ((vv * wu - uv * wv) / det, (uu * wv - uv * wu) / det);
        if s >= 0.0 && t >= 0.0 && s + t <= 1.0 {
            return dist(q, &std::array::from_fn(|k| a[k] + s * u[k] + t * v[k]));
        }
    }
    to_segment(q, a, b).min(to_segment(q, b, c)).min(to_segment(q, c, a))
}

/// NaN で切った点の列を線分に
fn segments(list: &[P3]) -> Vec<[P3; 3]> {
    let mut out = Vec::new();
    for run in list.split(|p| p[0].is_nan()) {
        match run {
            [] => {}
            [p] => out.push([*p, *p, *p]),
            _ => out.extend(run.windows(2).map(|w| [w[0], w[1], w[1]])),
        }
    }
    out
}

// ───────── 点検の結果 ─────────

#[derive(Default)]
struct Found {
    /// 調べた点の数と、ずれが 3 段のそれぞれを超えた数
    drawn: usize,
    off: [usize; 3],
    /// 調べた解の数と、図までの距離が 3 段のそれぞれを超えた数
    solutions: usize,
    lost: [usize; 3],
    worst: Option<(usize, String)>,
}

impl Found {
    fn remark(&mut self, level: usize, text: impl FnOnce() -> String) {
        if self.worst.as_ref().is_none_or(|w| w.0 < level) {
            self.worst = Some((level, text()));
        }
    }
}

const LINE: [f64; 3] = [1e-3, 3e-3, 1e-2];
const FACE: [f64; 3] = [5e-3, 1.5e-2, 5e-2];

/// 図の点が、式のどれか 1 本（`wanted` が真なら全部）を満たすか
fn satisfied(fields: &[Field], all: bool, qs: Vec<P3>, levels: [f64; 3], out: &mut Found) {
    out.drawn += qs.len();
    let mut left = qs;
    for (k, tol) in levels.into_iter().enumerate() {
        let mut good = vec![all; left.len()];
        for f in fields {
            for (g, ok) in good.iter_mut().zip(f.near_root(&left, tol)) {
                *g = if all { *g && ok } else { *g || ok };
            }
        }
        left = left.into_iter().zip(good).filter(|(_, g)| !g).map(|(q, _)| q).collect();
        out.off[k] += left.len();
        let Some(q) = left.get(left.len() / 2) else { return };
        let p = fields[0].frame.world(*q);
        out.remark(k, || format!("解でない ({:.5}, {:.5}, {:.5})", p[0], p[1], p[2]));
    }
}

/// 解の近くに図があるか
fn covered(near: &Near, sols: &[P3], frame: Frame, levels: [f64; 3], out: &mut Found) {
    let sols: Vec<&P3> = sols.iter().filter(|q| frame.inside(q, 2e-3)).collect();
    out.solutions += sols.len();
    for q in sols {
        let d = near.distance(q);
        for (k, l) in levels.into_iter().enumerate() {
            if d > l {
                out.lost[k] += 1;
                let p = frame.world(*q);
                out.remark(k, || format!("図が無い ({:.5}, {:.5}, {:.5})", p[0], p[1], p[2]));
            }
        }
    }
}

/// 線の上の、調べる点: 頂点と、線分の途中（1/400 おき）。表示範囲の中だけ
fn along(segs: &[[P3; 3]], frame: Frame) -> Vec<P3> {
    let mut out = Vec::new();
    for [a, b, _] in segs {
        // 表示範囲のずっと外まで伸びる線分は、範囲に掛かる所だけ
        let (mut t0, mut t1) = (0.0f64, 1.0f64);
        for k in 0..frame.axes() {
            let d = b[k] - a[k];
            if d.abs() > 1e-300 {
                let (u, v) = ((-0.01 - a[k]) / d, (1.01 - a[k]) / d);
                (t0, t1) = (t0.max(u.min(v)), t1.min(u.max(v)));
            } else if !(-0.01..=1.01).contains(&a[k]) {
                t1 = -1.0;
            }
        }
        if t0 > t1 {
            continue;
        }
        let (a, b) = (&lerp(a, b, t0), &lerp(a, b, t1));
        let n = (dist(a, b).min(3.0) * 400.0).ceil().max(1.0) as usize;
        out.extend((0..=n).map(|k| lerp(a, b, k as f64 / n as f64)));
    }
    out.retain(|q| frame.inside(q, 0.0));
    thin(out, 5_000)
}

fn thin(v: Vec<P3>, most: usize) -> Vec<P3> {
    let step = v.len().div_ceil(most).max(1);
    v.into_iter().step_by(step).collect()
}

/// 三角形の上の、調べる点: 頂点・辺の中点・重心
fn over(tris: &[[P3; 3]], frame: Frame) -> Vec<P3> {
    let mut out = Vec::new();
    for [a, b, c] in tris {
        out.extend([*a, lerp(a, b, 0.5), lerp(&lerp(a, b, 0.5), c, 1.0 / 3.0)]);
    }
    out.retain(|q| frame.inside(q, 0.0));
    thin(out, 6_000)
}

/// 格子の辺の符号の変わり目と、|F| の谷から見つけた解
fn solutions(f: &Field) -> Vec<P3> {
    let flat = f.frame.flat;
    let n: [usize; 3] = if flat { [421, 421, 1] } else { [61, 61, 61] };
    // 格子の点がちょうど 0・1 の上に乗らないように、半端にずらす
    let at = |i: usize, j: usize, k: usize| -> P3 {
        [(i as f64 + 0.377) / n[0] as f64, (j as f64 + 0.411) / n[1] as f64, if flat { 0.0 } else { (k as f64 + 0.443) / n[2] as f64 }]
    };
    let id = |i: usize, j: usize, k: usize| i + n[0] * (j + n[1] * k);
    let pts: Vec<P3> = (0..n[2]).flat_map(|k| (0..n[1]).flat_map(move |j| (0..n[0]).map(move |i| at(i, j, k)))).collect();
    let v = f.eval(&pts);
    let (mut pairs, mut ends, mut low) = (Vec::new(), Vec::new(), Vec::new());
    for k in 0..n[2] {
        for j in 0..n[1] {
            for i in 0..n[0] {
                let a = id(i, j, k);
                let next = [(i + 1, j, k), (i, j + 1, k), (i, j, k + 1)];
                for (x, y, z) in next.into_iter().filter(|c| c.0 < n[0] && c.1 < n[1] && c.2 < n[2]) {
                    let b = id(x, y, z);
                    if v[a].is_finite() && v[b].is_finite() && v[a] != 0.0 && v[b] != 0.0 && (v[a] < 0.0) != (v[b] < 0.0) {
                        pairs.push((pts[a], pts[b]));
                        ends.push((v[a], v[b]));
                    }
                }
                // 谷: どちらかの向きで両隣より |F| が小さく、符号は同じ
                let inner = i > 0 && j > 0 && i + 1 < n[0] && j + 1 < n[1] && (flat || (k > 0 && k + 1 < n[2]));
                if inner && f.axis.is_none() {
                    let around = [(id(i - 1, j, k), id(i + 1, j, k)), (id(i, j - 1, k), id(i, j + 1, k))];
                    let same = |b: usize| v[b].is_finite() && (v[b] < 0.0) == (v[a] < 0.0);
                    if around.iter().all(|(p, q)| same(*p) && same(*q)) && around.iter().any(|(p, q)| v[a].abs() < v[*p].abs() && v[a].abs() < v[*q].abs()) {
                        low.push(pts[a]);
                    }
                }
            }
        }
    }
    let cut = |len: usize| len.div_ceil(12_000).max(1);
    let s = cut(pairs.len());
    let (pairs, ends): (Vec<_>, Vec<_>) = (pairs.into_iter().step_by(s).collect(), ends.into_iter().step_by(s).collect());
    let mut out: Vec<P3> = f.roots(&pairs, &ends).into_iter().flatten().collect();
    let low = thin(low, 1500);
    let gap = 2.0 / n[0] as f64;
    let touch: Vec<P3> = f.polish(&low).into_iter().zip(&low).filter_map(|(p, q)| p.filter(|p| dist(p, q) < gap)).collect();
    if flat {
        out.extend(touch);
    } else {
        out.extend(touch.iter().filter(|p| spread(p, &touch, 2.0 * gap)));
    }
    out
}

/// 接する解の点 p のまわりが、面として広がっているか（線・点だけの解は、計算エンジンが「描かない」と決めている。
/// `mesh.rs` の `keep_surface_touches`）: 近くの点の散らばりが、2 つの向きに同じくらいあるか
fn spread(p: &P3, all: &[P3], r: f64) -> bool {
    let near: Vec<P3> = all.iter().filter(|q| dist(p, q) < r).map(|q| std::array::from_fn(|k| q[k] - p[k])).collect();
    let Some(far) = near.iter().max_by(|a, b| dist(a, &[0.0; 3]).total_cmp(&dist(b, &[0.0; 3]))) else { return false };
    let l = dist(far, &[0.0; 3]);
    if l < 0.2 * r {
        return false;
    }
    let u = far.map(|v| v / l);
    near.iter().filter(|q| { let s: f64 = (0..3).map(|k| q[k] * u[k]).sum(); dist(q, &u.map(|v| v * s)) > 0.3 * l }).count() >= 3
}

/// 陽関数の解: 変数の格子の上の値
fn graph_points(f: &Field, axis: usize) -> Vec<P3> {
    let flat = f.frame.flat;
    let other: Vec<usize> = (0..f.frame.axes()).filter(|k| *k != axis).collect();
    let mut pts = Vec::new();
    if flat {
        pts.extend((0..12_011).map(|i| { let mut q = [0.0; 3]; q[other[0]] = (i as f64 + 0.377) / 12_011.0; q }));
    } else {
        for i in 0..181 {
            for j in 0..181 {
                let mut q = [0.0; 3];
                (q[other[0]], q[other[1]]) = ((i as f64 + 0.377) / 181.0, (j as f64 + 0.411) / 181.0);
                pts.push(q);
            }
        }
    }
    let size = f.frame.size[axis];
    // F = p − f なので、p = 0（範囲の左端）での F から f が分かる
    let v = f.eval(&pts);
    let mut kept = vec![true; v.len()];
    if flat {
        let mut at = 0;
        for run in v.split(|v| !v.is_finite()) {
            kept[at..at + run.len()].fill(run.len() >= 12);
            at += run.len() + 1;
        }
    }
    pts.into_iter().zip(v).zip(kept).filter(|((_, v), k)| *k && v.is_finite()).map(|(p, _)| p).map(|(mut q, v)| { q[axis] = -v / size; q }).collect()
}

// ───────── 図形の種類ごと ─────────

/// 調べられる形にした図形の式
enum Shape<'a> {
    /// F = 0 のうち、全部の G ≤ 0 の所
    Zero(Vec<Field>, Vec<Field>),
    /// G ≤ 0（厳密なら <）の領域
    Region(Vec<Field>, Vec<bool>),
    /// 媒介変数表示
    Traced(&'a [Vec<Program>], usize),
}

fn shape<'a>(p: &'a Plot, frame: Frame) -> Result<Vec<Shape<'a>>, &'static str> {
    let field = |prog: &Program, axis: Option<usize>| Field { prog: prog.clone(), axis, frame };
    let uses_z = |p: &Program| p.vars().len() == 3 && p.uses_var_index(2);
    Ok(match p {
        Plot::Explicit { rotated: true, .. } => return Err("回した陽関数"),
        Plot::Explicit { axis: 2, .. } if frame.flat => return Err("値の塗り"),
        Plot::Explicit { axis, prog, .. } if frame.flat && prog.uses_var_index(1) && *axis < 2 => return Err("投影"),
        // 座標を使わない式（数・積分の値の行）は、画面が図にしないことがある
        Plot::Explicit { prog, .. } if (0..prog.vars().len()).all(|k| !prog.uses_var_index(k)) => return Err("定数"),
        Plot::Explicit { axis, prog, .. } => vec![Shape::Zero(vec![field(prog, Some(*axis))], vec![])],
        Plot::Implicit { prog, .. } if frame.flat && uses_z(prog) => return Err("投影"),
        Plot::Implicit { prog, .. } if graph_core::system::is_complex_valued(prog, mesh::Domain { lo: frame.lo, hi: std::array::from_fn(|k| frame.lo[k] + frame.size[k]) }) => {
            use graph_core::functions::Func;
            vec![Shape::Zero(vec![field(&prog.part(Func::Re), None), field(&prog.part(Func::Im), None)], vec![])]
        }
        Plot::Implicit { prog, .. } => vec![Shape::Zero(vec![field(prog, None)], vec![])],
        Plot::System { base: Some(b), eqs, .. } if eqs.is_empty() && !b.param_vars().is_empty() => return Err("切り取った媒介変数表示"),
        Plot::System { eqs, cuts, .. } if frame.flat && eqs.iter().chain(cuts).any(uses_z) => return Err("投影"),
        Plot::System { eqs, cuts, strict, .. } => {
            let cuts: Vec<Field> = cuts.iter().map(|g| field(g, None)).collect();
            if eqs.is_empty() { vec![Shape::Region(cuts, strict.clone())] } else { vec![Shape::Zero(eqs.iter().map(|g| field(g, None)).collect(), cuts)] }
        }
        Plot::Curve { sets, .. } => vec![Shape::Traced(sets, 1)],
        Plot::Surface { sets, .. } if !frame.flat => vec![Shape::Traced(sets, 2)],
        Plot::Multi(ps) => {
            let all: Result<Vec<_>, _> = ps.iter().map(|p| shape(p, frame)).collect();
            all?.into_iter().flatten().collect()
        }
        Plot::ComplexPlane { inner, .. } | Plot::Envelope { inner, .. } => shape(inner, frame)?,
        Plot::Surface { .. } | Plot::Volume { .. } | Plot::Sheets { .. } => return Err("投影"),
        Plot::Scene(_) => return Err("絵"),
        Plot::Param { .. } => return Err("数"),
        Plot::Solid { .. } => return Err("重ねた領域"),
        _ => return Err("そのほか"),
    })
}

#[allow(clippy::too_many_arguments)]
fn check(shapes: &[Shape], lines: &[[P3; 3]], dots: &[[P3; 3]], tris: &[[P3; 3]], edges: &[[P3; 3]], frame: Frame, ranges: [(f64, f64); 2], mixed: bool, out: &mut Found) {
    let zero: Vec<(&Vec<Field>, &Vec<Field>)> = shapes.iter().filter_map(|s| if let Shape::Zero(f, g) = s { Some((f, g)) } else { None }).collect();
    let traced: Vec<(&[Vec<Program>], usize)> = shapes.iter().filter_map(|s| if let Shape::Traced(s, d) = s { Some((*s, *d)) } else { None }).collect();
    let regions: Vec<(&Vec<Field>, &Vec<bool>)> = shapes.iter().filter_map(|s| if let Shape::Region(g, s) = s { Some((g, s)) } else { None }).collect();
    // 曲面は三角形、曲線は線
    let faces = !frame.flat && !tris.is_empty();
    let (parts, levels) = if faces { (tris, FACE) } else { (lines, LINE) };
    let near = Near::new([parts, dots].concat(), levels[2] * 2.0);
    if zero.len() == shapes.len() && !zero.is_empty() {
        // 陽関数の長さの無い線は、跳びの所の値の点（その x ちょうどでだけ正しい）なので見ない
        let long: Vec<[P3; 3]> = lines.iter().filter(|l| l[0] != l[1] || zero.iter().all(|(f, _)| f[0].axis.is_none())).copied().collect();
        let qs = if faces { over(tris, frame) } else { along(&long, frame) };
        // 組が 1 つなら全部の等式、いくつもあればどれか 1 本（リスト）
        let all = zero.len() == 1;
        let fields: Vec<Field> = zero.iter().flat_map(|(f, _)| f.iter().cloned()).collect();
        satisfied(&fields, all, qs.clone(), levels, out);
        if all {
            // 不等式: はっきり外（まわり全部が外）の点が無いか
            outside(zero[0].1, qs, levels, out);
        }
        for (f, g) in &zero {
            if f.len() > 1 {
                continue; // 2 本の交わりの描き落としは crossings で見る
            }
            let mut sols = match f[0].axis {
                Some(a) => graph_points(&f[0], a),
                None => solutions(&f[0]),
            };
            for c in g.iter() {
                // 境目の際は、切り方の違いなので見ない
                let vals = member_ring(c, &sols, levels[1]);
                sols = sols.into_iter().zip(vals).filter(|(_, v)| *v == Some(true)).map(|(q, _)| q).collect();
            }
            covered(&near, &sols, frame, levels, out);
        }
        if let [(f, g)] = zero[..] {
            if f.len() == 2 {
                let mut sols = crossings(f);
                for c in g.iter() {
                    let vals = member_ring(c, &sols, levels[1]);
                    sols = sols.into_iter().zip(vals).filter(|(_, v)| *v == Some(true)).map(|(q, _)| q).collect();
                }
                covered(&near, &sols, frame, levels, out);
            }
        }
    }
    if traced.len() == shapes.len() && !traced.is_empty() {
        let mut dense: Vec<[P3; 3]> = Vec::new();
        let mut seeds = Vec::new();
        for (sets, d) in &traced {
            for set in sets.iter() {
                let (pts, got, at) = trace(set, *d, ranges, frame);
                seeds.push((set, *d, at));
                covered(&near, &pts, frame, levels, out);
                dense.extend(got);
            }
        }
        let own = Near::new(dense, levels[2] * 2.0);
        let qs = if faces { over(tris, frame) } else { along(lines, frame) };
        out.drawn += qs.len();
        let (mut tried, mut fixed) = (0, 0);
        for q in &qs {
            let mut d = own.distance(q);
            // 詰めるのは 60 点まで（残りは、標本を結んだ部品からの距離のまま。たくさんあるときは、どれも本当にずれていることが多い）
            if d > levels[0] && tried < 40 {
                tried += 1;
                d = seeds.iter().map(|(set, n, at)| closest(set, *n, at, ranges, frame, q)).fold(d, f64::min);
                fixed += usize::from(d <= levels[0]);
            } else if d > levels[0] && fixed == tried {
                // 詰めた点が全部合っていた: 標本が粗いだけ（大きく拡大したとき）
                continue;
            }
            for (k, l) in levels.into_iter().enumerate() {
                if d > l {
                    out.off[k] += 1;
                    let p = frame.world(*q);
                    out.remark(k, || format!("解でない ({:.5}, {:.5}, {:.5})", p[0], p[1], p[2]));
                }
            }
        }
    }
    if let [(g, strict)] = regions[..] {
        if shapes.len() == 1 && frame.flat {
            region(g, strict, tris, lines, edges, frame, mixed, out);
        } else if shapes.len() == 1 && !tris.is_empty() && !frame.flat {
            // 立体: 面の点は、どれかの境目の上か、表示範囲の端
            let qs: Vec<P3> = over(tris, frame).into_iter().filter(|q| frame.inside(q, 1e-3)).collect();
            let mut on = qs;
            for g in g.iter() {
                on = member_ring(g, &on, FACE[0]).into_iter().zip(on).filter(|(m, _)| m.is_some()).map(|(_, q)| q).collect();
            }
            satisfied(g, false, on, FACE, out);
        }
    }
}

/// 点のまわり全部で G ≤ 0 なら真、全部で G > 0 なら偽、混ざれば None（境目の際）
fn member_ring(g: &Field, qs: &[P3], tol: f64) -> Vec<Option<bool>> {
    let dirs = directions(g.frame.axes());
    let ring: Vec<P3> = qs.iter().flat_map(|q| std::iter::once(*q).chain(dirs.iter().map(|d| [q[0] + tol * d[0], q[1] + tol * d[1], q[2] + tol * d[2]]))).collect();
    let v = g.eval(&ring);
    v.chunks(dirs.len() + 1).map(|c| if c.iter().all(|v| *v <= 0.0) { Some(true) } else if c.iter().all(|v| !(*v <= 0.0)) { Some(false) } else { None }).collect()
}

fn outside(cuts: &[Field], qs: Vec<P3>, levels: [f64; 3], out: &mut Found) {
    for g in cuts {
        for (k, tol) in levels.into_iter().enumerate() {
            let bad: Vec<P3> = member_ring(g, &qs, tol).into_iter().zip(&qs).filter(|(m, _)| *m == Some(false)).map(|(_, q)| *q).collect();
            out.off[k] += bad.len();
            if let Some(q) = bad.first() {
                let p = g.frame.world(*q);
                out.remark(k, || format!("不等式の外 ({:.5}, {:.5}, {:.5})", p[0], p[1], p[2]));
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn region(cuts: &[Field], strict: &[bool], tris: &[[P3; 3]], lines: &[[P3; 3]], edges: &[[P3; 3]], frame: Frame, mixed: bool, out: &mut Found) {
    let fill = Near::new(tris.to_vec(), 1.0 / 8.0);
    let n = 151;
    let qs: Vec<P3> = (0..n * n).map(|k| [((k % n) as f64 + 0.377) / n as f64, ((k / n) as f64 + 0.411) / n as f64, 0.0]).collect();
    // 前の段でも悪かった点だけを、次の段で数える（広い輪は、細いすき間を飛びこえるので）
    let mut bad = vec![true; qs.len()];
    for (k, tol) in LINE.into_iter().enumerate() {
        // 全部の不等式で真なら中、どれかで偽なら外。際は見ない
        let mut inside = vec![Some(true); qs.len()];
        for (g, strict) in cuts.iter().zip(strict.iter().chain(std::iter::repeat(&false))) {
            let own = g.eval(&qs);
            for ((m, r), v) in inside.iter_mut().zip(member_ring(g, &qs, tol)).zip(own) {
                // 等号だけで成り立つ所（G ≡ 0）は、厳密なら外
                let r = if *strict && v == 0.0 { None } else { r };
                *m = match (*m, r) {
                    (Some(false), _) | (_, Some(false)) => Some(false),
                    (Some(true), Some(true)) => Some(true),
                    _ => None,
                };
            }
        }
        for ((q, m), bad) in qs.iter().zip(&inside).zip(&mut bad) {
            let was = std::mem::replace(bad, false);
            let Some(m) = m.as_ref().filter(|_| was) else { continue };
            let c = fill.covers(q);
            *bad = *m != c;
            let p = frame.world(*q);
            if k == 0 {
                *(if *m { &mut out.solutions } else { &mut out.drawn }) += 1;
            }
            if *m && !c {
                out.lost[k] += 1;
                out.remark(k, || format!("塗りが無い ({:.5}, {:.5})", p[0], p[1]));
            } else if !*m && c {
                out.off[k] += 1;
                out.remark(k, || format!("余分な塗り ({:.5}, {:.5})", p[0], p[1]));
            }
        }
    }
    // 曲線・点との和（x² = 4 ⇔ x = 2 など）の線は、塗りの不等式では分からない
    if mixed {
        return;
    }
    // 境目の線: 線の上の点は、どれかの境目の上
    let all: Vec<[P3; 3]> = lines.iter().chain(edges).copied().collect();
    // （⌊x⌋ のように G が 0 を飛びこえる境目もあるので、中と外が混ざっていれば境目とする）
    let fields = cuts;
    let mut on = along(&all, frame);
    for g in fields {
        on = member_ring(g, &on, LINE[0]).into_iter().zip(on).filter(|(m, _)| m.is_some()).map(|(_, q)| q).collect();
    }
    satisfied(fields, false, on, LINE, out);
    // 境目（中と外が変わり、G が 0 を通る所）に線があるか
    let near = Near::new(all, LINE[2] * 4.0);
    for g in fields {
        let mut sols = solutions(g);
        for (other, _) in fields.iter().zip(0..).filter(|(o, _)| !std::ptr::eq(*o, g)) {
            sols = member_ring(other, &sols, LINE[1]).into_iter().zip(sols).filter(|(m, _)| *m == Some(true)).map(|(_, q)| q).collect();
        }
        // まわりに中の点と外の点の両方がある所だけ（(x − 1)² ≤ 0 の線や、中を通る零点は線を引かないことがある）
        sols = member_ring(g, &sols, LINE[0]).into_iter().zip(sols).filter(|(m, _)| m.is_none()).map(|(_, q)| q).collect();
        let two = crossing_sides(g, &sols);
        sols = sols.into_iter().zip(two).filter(|(_, t)| *t).map(|(q, _)| q).collect();
        covered(&near, &sols, frame, LINE, out);
    }
}

/// まわりに、G < 0 の点と G > 0 の点がどちらも 3 つ以上あるか
fn crossing_sides(g: &Field, qs: &[P3]) -> Vec<bool> {
    let dirs = directions(2);
    let ring: Vec<P3> = qs.iter().flat_map(|q| dirs.iter().map(|d| [q[0] + 1e-3 * d[0], q[1] + 1e-3 * d[1], 0.0])).collect();
    g.eval(&ring).chunks(dirs.len()).map(|c| c.iter().filter(|v| **v < 0.0).count() > 2 && c.iter().filter(|v| **v > 0.0).count() > 2).collect()
}

/// 2 本の等式の交わり: 1 本目の解から、ガウス・ニュートン法で 2 本とも 0 の点へ
fn crossings(f: &[Field]) -> Vec<P3> {
    let n = f[0].frame.axes();
    let start = thin(solutions(&f[0]), 12_000);
    let second = f[1].eval(&start);
    // 2 本目の値が小さいほうから 4 分の 1 だけを詰める
    let mut order: Vec<usize> = (0..start.len()).filter(|&k| second[k].is_finite()).collect();
    order.sort_by(|a, b| second[*a].abs().total_cmp(&second[*b].abs()));
    order.truncate(start.len() / 4 + 1);
    let mut at: Vec<P3> = order.iter().map(|&k| start[k]).collect();
    let first: Vec<f64> = order.iter().map(|&k| second[k].abs()).collect();
    let h = 1e-6;
    let mut last = vec![f64::INFINITY; at.len()];
    let value = |at: &[P3]| (f[0].eval(at), f[1].eval(at));
    for _ in 0..25 {
        let v = value(&at);
        let mut g = vec![[[0.0; 3]; 2]; at.len()];
        for a in 0..n {
            let moved = |s: f64| at.iter().map(|q| { let mut q = *q; q[a] += s; q }).collect::<Vec<_>>();
            let (p, m) = (value(&moved(h)), value(&moved(-h)));
            for k in 0..at.len() {
                g[k][0][a] = (p.0[k] - m.0[k]) / (2.0 * h);
                g[k][1][a] = (p.1[k] - m.1[k]) / (2.0 * h);
            }
        }
        for k in 0..at.len() {
            let dot = |a: &P3, b: &P3| -> f64 { (0..3).map(|i| a[i] * b[i]).sum() };
            let (u, w) = (g[k][0], g[k][1]);
            let (a, b, c) = (dot(&u, &u), dot(&u, &w), dot(&w, &w));
            let det = a * c - b * b;
            if det > 1e-12 * a * c {
                let (s, t) = ((c * v.0[k] - b * v.1[k]) / det, (a * v.1[k] - b * v.0[k]) / det);
                let next: P3 = std::array::from_fn(|i| at[k][i] - (s * u[i] + t * w[i]).clamp(-0.05, 0.05));
                last[k] = dist(&at[k], &next);
                at[k] = next;
            }
        }
    }
    let v = value(&at);
    at.into_iter().enumerate().filter(|(k, _)| v.1[*k].abs() <= 1e-9 * (1e-3 + first[*k]) && v.0[*k].abs() <= 1e-9 && last[*k] < 1e-6).map(|(_, q)| q).collect()
}

/// 媒介変数を細かく動かした点と、隣どうしを結んだ部品（跳びは結ばない）
fn trace(set: &[Program], d: usize, ranges: [(f64, f64); 2], frame: Frame) -> (Vec<P3>, Vec<[P3; 3]>, Vec<([f64; 2], P3)>) {
    let n = if d == 1 { 24_001 } else { 251 };
    let at = |k: usize, r: (f64, f64)| r.0 + (r.1 - r.0) * k as f64 / (n - 1) as f64;
    let cols: Vec<Vec<f64>> = if d == 1 {
        vec![(0..n).map(|k| at(k, ranges[0])).collect()]
    } else {
        vec![(0..n * n).map(|k| at(k % n, ranges[0])).collect(), (0..n * n).map(|k| at(k / n, ranges[1])).collect()]
    };
    let refs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
    let mut pts = vec![[0.0; 3]; cols[0].len()];
    for (c, prog) in set.iter().enumerate().take(3) {
        let mut v = vec![0.0; pts.len()];
        prog.eval_batch_real(&refs, &mut v);
        pts.iter_mut().zip(v).for_each(|(p, v)| p[c] = v);
    }
    let pts: Vec<P3> = pts.into_iter().map(|p| if p.iter().all(|v| v.is_finite()) { frame.unit(p) } else { [f64::NAN; 3] }).collect();
    let seeds = (0..pts.len()).filter(|&k| !pts[k][0].is_nan()).map(|k| ([cols[0][k], cols.get(1).map_or(0.0, |c| c[k])], pts[k])).collect();
    let good = |p: &P3| !p[0].is_nan() && p.iter().all(|v| (-0.1..=1.1).contains(v));
    let mut parts = Vec::new();
    if d == 1 {
        // 隣の歩幅の 3 倍より長い歩は、跳び
        let step = |k: usize| if k + 1 < pts.len() { dist(&pts[k], &pts[k + 1]) } else { f64::NAN };
        let near = |p: &P3| p.iter().all(|v| (-60.0..=60.0).contains(v));
        for k in 0..pts.len() - 1 {
            let (a, b) = (&pts[k], &pts[k + 1]);
            let d = step(k);
            let usual = [k.checked_sub(1), Some(k + 1)].into_iter().flatten().map(step).fold(f64::NAN, f64::max);
            if !a[0].is_nan() && !b[0].is_nan() && near(a) && near(b) && (d < 0.002 || d < 3.0 * usual) {
                // 升に入れるのは、表示範囲の箱に掛かるものだけ
                if (0..3).all(|c| a[c].min(b[c]) <= 1.1 && a[c].max(b[c]) >= -0.1) {
                    parts.push([*a, *b, *b]);
                }
            }
        }
    } else {
        for j in 0..n - 1 {
            for i in 0..n - 1 {
                let q = [j * n + i, j * n + i + 1, (j + 1) * n + i, (j + 1) * n + i + 1].map(|k| pts[k]);
                if q.iter().all(good) && dist(&q[0], &q[3]) < 0.1 && dist(&q[1], &q[2]) < 0.1 {
                    parts.extend([[q[0], q[1], q[2]], [q[1], q[3], q[2]]]);
                }
            }
        }
    }
    (pts.into_iter().filter(good).collect(), parts, seeds)
}

/// 点 q から媒介変数表示までの距離: 近い標本のいくつかから、媒介変数を動かす幅を縮めながら詰める
fn closest(set: &[Program], d: usize, seeds: &[([f64; 2], P3)], ranges: [(f64, f64); 2], frame: Frame, q: &P3) -> f64 {
    let mut near: Vec<(f64, [f64; 2])> = seeds.iter().map(|(t, p)| (dist(p, q), *t)).collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    near.truncate(4);
    let n = if d == 1 { 24_000.0 } else { 250.0 };
    let mut best = f64::INFINITY;
    for (mut here, mut t) in near {
        let mut h = [0, 1].map(|k| (ranges[k].1 - ranges[k].0) / n);
        for _ in 0..40 {
            let tries: Vec<[f64; 2]> = (0..if d == 1 { 8 } else { 16 })
                .map(|k| if d == 1 { [t[0] + h[0] * [-1.0, -0.6, -0.3, -0.1, 0.1, 0.3, 0.6, 1.0][k], t[1]] } else { let a = k as f64 * TAU / 16.0; [t[0] + h[0] * a.cos(), t[1] + h[1] * a.sin()] })
                .map(|t| [0, 1].map(|k| t[k].clamp(ranges[k].0, ranges[k].1)))
                .collect();
            let cols: Vec<Vec<f64>> = (0..d).map(|c| tries.iter().map(|t| t[c]).collect()).collect();
            let refs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
            let mut pts = vec![[0.0; 3]; tries.len()];
            for (c, prog) in set.iter().enumerate().take(3) {
                let mut v = vec![0.0; tries.len()];
                prog.eval_batch_real(&refs, &mut v);
                pts.iter_mut().zip(v).for_each(|(p, v)| p[c] = v);
            }
            let got = pts.iter().map(|p| dist(&frame.unit(*p), q)).enumerate().filter(|(_, d)| d.is_finite()).min_by(|a, b| a.1.total_cmp(&b.1));
            match got {
                Some((k, v)) if v < here => (here, t) = (v, tries[k]),
                _ => h = h.map(|h| h * 0.5),
            }
        }
        best = best.min(here);
    }
    best
}

// ───────── 1 行 ─────────

#[derive(Clone, Copy, Default)]
struct Change {
    zoom: Option<f64>,
    shift: f64,
    slide: Option<f64>,
    swap: bool,
    near: Option<[f64; 4]>,
    /// 画素ごとの描き方も調べる（1: 今の決まり、2: 定義域の縁のそばの曲線を探さない決まり）
    pixels: u8,
    glsl: bool,
}

/// 描いた図の部品（範囲の幅を 1 とした座標）
struct Parts {
    lines: Vec<[P3; 3]>,
    tris: Vec<[P3; 3]>,
    edges: Vec<[P3; 3]>,
    dots: Vec<[P3; 3]>,
    /// 添えの線（lines にも入っている）
    extra: Vec<[P3; 3]>,
    count: usize,
    pixels: bool,
    kind: String,
}

fn parts(m: &mut MeshResult, frame: Frame) -> Parts {
    let o = m.origin();
    let list = |v: Vec<f32>| -> Vec<P3> {
        v.chunks_exact(3).map(|p| if p[0].is_nan() { [f64::NAN; 3] } else { frame.unit(std::array::from_fn(|k| p[k] as f64 + o[k])) }).collect()
    };
    let (pos, idx) = (list(m.positions()), m.indices());
    let count = pos.iter().filter(|p| !p[0].is_nan()).count();
    let tris: Vec<[P3; 3]> = idx.chunks_exact(3).map(|t| [0, 1, 2].map(|k| pos[t[k] as usize])).filter(|t| t.iter().all(|p| !p[0].is_nan())).collect();
    let mut lines = if idx.is_empty() { segments(&pos) } else { Vec::new() };
    let extra = segments(&list(m.take_extra()));
    lines.extend(&extra);
    let solid = segments(&list(m.take_outline()));
    let edges = segments(&list(m.take_outline_dashed()));
    if frame.flat {
        lines.extend(&solid);
    }
    // 点の印（接する所・孤立した点）
    let dots = list(m.take_marks()).into_iter().chain(list(m.take_holes())).filter(|p| !p[0].is_nan()).map(|p| [p, p, p]).collect();
    Parts { lines, tris, edges, dots, extra, count, pixels: !m.gpu2d_glsl().is_empty(), kind: m.kind().replace(['\t', '\n', '\r'], " ") }
}

/// 1 行の結果。画素の点検・広い図との比べは、行を分けて後ろに付ける（区切りはこの文字）
const MORE: char = '\u{1e}';

fn answer(line: &str, change: Change) -> String {
    let Some(mut r) = row(line) else { return format!("{}\t読めない行", line.split('\t').next().unwrap_or("")) };
    mesh::set_fixed_timing(true);
    if change.swap {
        r.flat = !r.flat;
    }
    for k in 0..3 {
        let (c, h) = ((r.view[2 * k] + r.view[2 * k + 1]) / 2.0, (r.view[2 * k + 1] - r.view[2 * k]) / 2.0);
        let (c, h) = (c + change.shift * h, h * change.zoom.unwrap_or(1.0));
        (r.view[2 * k], r.view[2 * k + 1]) = (c - h, c + h);
    }
    let clean = |s: &str| s.replace(['\t', '\n', '\r'], " ");
    let (mut names, mut values): (Vec<String>, Vec<f64>) = (Vec::new(), Vec::new());
    for p in r.params.split('␞').filter(|p| !p.is_empty()) {
        if read(p, "", &r, &names, &values).is_err() {
            continue;
        }
        let Some(m) = draw(p, "", &names, &values, &[], &r) else { continue };
        let (name, value) = (m.param_name(), m.param_value());
        if value.len() == 2 && !name.is_empty() && !names.contains(&name) {
            names.push(name);
            // 整数の文字（次数・番号）は、1 つずらす
            let move_by = change.slide.map_or(value[0], |s| if value[0].fract() == 0.0 { value[0] + 1.0 } else { value[0] * s });
            values.extend([move_by, value[1]]);
        }
    }
    let defs = r.defs.replace('␞', "\n");
    let frame_of = |r: &Row| Frame { lo: [r.view[0], r.view[2], r.view[4]], size: [r.view[1] - r.view[0], r.view[3] - r.view[2], r.view[5] - r.view[4]], flat: r.flat };
    // 名前の終わりが @寄る10 などの行: もとの範囲の図を描き、その上の点を中心に範囲を変える
    let mut wide = None;
    if let Some((_, view)) = r.name.rsplit_once('@').filter(|(_, v)| *v != "もと") {
        let Ok(look) = read(r.src, &defs, &r, &names, &values) else { return format!("{}\t誤り", r.name) };
        let frame = frame_of(&r);
        let Some(mut m) = draw(r.src, &defs, &names, &values, &look.plot.param_vars(), &r) else { return format!("{}\t誤り\t描くとき", r.name) };
        let p = parts(&mut m, frame);
        let centre = views::focus(r.name, &p.lines, &p.tris, frame).map(|q| frame.world(q));
        let Some(next) = views::change(r.view, view, centre) else { return format!("{}\t見ない\t図の上の点が無い", r.name) };
        r.view = next;
        if view == "寄る10" || view == "ずらす" {
            wide = Some((p, frame));
        }
    }
    let look = match read(r.src, &defs, &r, &names, &values) {
        Ok(l) => l,
        Err(e) => return format!("{}\t誤り\t{}", r.name, clean(&e)),
    };
    let frame = frame_of(&r);
    // 式の側は、図を作る前に読む（図を作ると、定義の置き場が空になるため、式はもう組み立ててある）
    let shapes = match shape(&look.plot, frame) {
        Ok(s) if r.dims == 3 => s,
        Ok(_) => return format!("{}\t見ない\t4 次元以上\t{}", r.name, clean(&look.kind)),
        Err(why) => return format!("{}\t見ない\t{why}\t{}", r.name, clean(&look.kind)),
    };
    let t = Instant::now();
    let Some(mut m) = draw(r.src, &defs, &names, &values, &look.plot.param_vars(), &r) else { return format!("{}\t誤り\t描くとき", r.name) };
    let ms = t.elapsed().as_millis();
    let Parts { lines, tris, edges, dots, extra, count, pixels, kind } = parts(&mut m, frame);
    if let Some([x, y, z, far]) = change.near {
        let c = frame.unit([x, y, z]);
        for s in &shapes {
            let fields = match s {
                Shape::Zero(f, _) | Shape::Region(f, _) => f,
                Shape::Traced(..) => continue,
            };
            fields.iter().for_each(|f| eprintln!("  値 {:?}", f.eval(&[c])));
        }
        for p in lines.iter().chain(&dots).chain(&tris).filter(|p| to_part(&c, p) * frame.size[0] <= far) {
            let w = p.map(|p| frame.world(p));
            eprintln!("  {:?}", w.map(|p| p.map(|v| (v * 1e6).round() / 1e6)));
        }
    }
    if count == 0 && lines.is_empty() && kind.starts_with("成り立") {
        return format!("{}\t見ない\t文だけ\t{kind}", r.name);
    }
    let what = match shapes.first() {
        Some(Shape::Zero(f, g)) => format!("{}{}", if f.len() > 1 { "交わり" } else if f[0].axis.is_some() { "陽関数" } else { "陰関数" }, if g.is_empty() { "" } else { "と条件" }),
        Some(Shape::Region(..)) => "領域".into(),
        Some(Shape::Traced(_, d)) => if *d == 1 { "媒介曲線" } else { "媒介曲面" }.into(),
        None => return format!("{}\t見ない\t空\t{kind}", r.name),
    };
    // GLSL と表示範囲だけを出す（画面の描き方の前後を、ブラウザで比べる。tools/gpu-g4/compare.mjs）
    if change.glsl {
        let text = |s: &str| format!("{s:?}").replace("\\'", "'");
        return format!("{{\"src\":{},\"glsl\":{},\"affine\":{:?},\"values\":{:?},\"view\":{:?}}}", text(r.name), text(&m.gpu2d_glsl()), m.gpu2d_affine(), m.gpu2d_values(), r.view);
    }
    let mut out = Found::default();
    if !(kind.contains("帯") || kind.contains("恒等式") || kind.contains("集合の境界") || kind.contains("面積のある")) {
        let own = kind.contains("span") || kind.contains("直線") || (kind.contains("平面") && !kind.contains("複素平面"));
        let reach = (0..3).map(|k| frame.lo[k].abs().max((frame.lo[k] + frame.size[k]).abs())).sum::<f64>();
        let given: Vec<(f64, f64)> = look.plot.param_vars().iter().map(|v| {
            let (a, b) = graph_core::expand::param_range(v).unwrap_or(if own { (-reach, reach) } else { (0.0, TAU) });
            (if a.is_finite() { a } else { -2.0 * reach }, if b.is_finite() { b } else { 2.0 * reach })
        }).chain([(0.0, TAU); 2]).collect();
        check(&shapes, &lines, &dots, &tris, &edges, frame, [given[0], given[1]], kind.contains("曲線・点の和") || kind.contains("成り立つ文"), &mut out);
    }
    let three = |v: [usize; 3]| v.map(|x| x.to_string()).join(",");
    let record = |name: &str, what: &str, out: Found| {
        format!("{name}\t調べた\t{what}\t{count}\t{ms}\t{}\t{}\t{}\t{}\t{}\t{kind}", out.drawn, three(out.off), out.solutions, three(out.lost), out.worst.map_or(String::new(), |w| w.1))
    };
    let mut all = vec![record(r.name, &format!("{}{what}", match (r.flat, pixels) { (true, true) => "2D画素 ", (true, false) => "2D ", _ => "3D " }), out)];
    if pixels && change.pixels > 0 && frame.flat {
        let rim = if change.pixels == 1 { pixels::broken(&m.gpu2d_glsl()) } else { 0 };
        let mut out = Found::default();
        match &shapes[..] {
            [Shape::Zero(f, g)] if f.len() == 1 && f[0].axis.is_none() => pixels::check(Some(&f[0]), g, &[], frame, rim, &extra, &mut out),
            [Shape::Region(g, strict)] => pixels::check(None, g, strict, frame, rim, &extra, &mut out),
            _ => {}
        }
        if out.drawn + out.solutions > 0 {
            all.push(record(&format!("{} #画素", r.name), &format!("画素 {what}"), out));
        }
    }
    if let Some((w, wide)) = wide {
        let faces = !tris.is_empty() && !frame.flat;
        let mut out = Found::default();
        // 塗りは、縁どうしを比べる（表示範囲の端の縁は除く）
        let border = |t: &[[P3; 3]], l: &[[P3; 3]]| -> Vec<[P3; 3]> {
            if faces {
                return t.to_vec();
            }
            let on_side = |s: &[P3; 3]| (0..2).any(|k| [0.0, 1.0].iter().any(|e| s.iter().all(|p| (p[k] - e).abs() < 1e-4)));
            views::rims(t).into_iter().filter(|s| !on_side(s)).chain(if t.is_empty() { l.to_vec() } else { Vec::new() }).collect()
        };
        let (old, new) = (border(&w.tris, &[&w.lines[..], &w.dots].concat()), border(&tris, &[&lines[..], &dots].concat()));
        views::compare((&old, wide), (&new, frame), faces, if faces { FACE } else { LINE }, &mut out);
        if out.drawn + out.solutions > 0 {
            all.push(record(&format!("{} #広い図と", r.name), &format!("比べ {what}"), out));
        }
    }
    eprintln!("点検 {} ms", t.elapsed().as_millis() - ms);
    all.join(&MORE.to_string())
}

// ───────── 並べて流す ─────────

fn serve(change: Change) {
    std::panic::set_hook(Box::new(|_| {}));
    for line in std::io::stdin().lock().lines().map_while(Result::ok) {
        let name = line.split('\t').next().unwrap_or("").to_string();
        let got = std::thread::Builder::new().stack_size(64 << 20).spawn(move || answer(&line, change)).expect("スレッド").join();
        println!("{}", got.unwrap_or_else(|_| format!("{name}\t止まった")));
        let _ = std::io::stdout().flush();
    }
}

struct Server {
    child: Child,
    to: ChildStdin,
    from: Receiver<String>,
}

fn start(args: &[String]) -> Server {
    let mut child = Command::new("sh")
        .args(["-c", "ulimit -v 6291456; ulimit -c 0; exec \"$0\" \"$@\""])
        .arg(&args[0])
        .arg("--serve")
        .args(&args[3..])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("処理を起こせない");
    let (to, out) = (child.stdin.take().expect("入力"), child.stdout.take().expect("出力"));
    let (tx, from) = channel();
    std::thread::spawn(move || BufReader::new(out).lines().map_while(Result::ok).try_for_each(|l| tx.send(l)));
    Server { child, to, from }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let option = |name: &str| args.iter().position(|a| a == name).and_then(|k| args.get(k + 1)).and_then(|v| v.parse::<f64>().ok());
    let change = Change { glsl: args.iter().any(|a| a == "--glsl"), zoom: option("--zoom"), shift: option("--shift").unwrap_or(0.0), slide: option("--slide"), swap: args.iter().any(|a| a == "--swap"), pixels: if args.iter().any(|a| a == "--pixels") { 1 } else if args.iter().any(|a| a == "--pixels-before") { 2 } else { 0 }, near: args.iter().position(|a| a == "--near").map(|k| std::array::from_fn(|i| args[k + 1 + i].parse().expect("点と半径"))) };
    // 1 行だけ: figure_check --one 行.tsv [--near x y z 半径]（その点の近くの図の部品も出す）
    if args.get(1).is_some_and(|a| a == "--one") {
        let text = std::fs::read_to_string(&args[2]).expect("行の表");
        return text.lines().for_each(|l| println!("{}", answer(l, change).replace(MORE, "\n")));
    }
    if args.get(1).is_some_and(|a| a == "--serve") {
        return serve(change);
    }
    let (Some(table), Some(out)) = (args.get(1), args.get(2)) else { panic!("使い方: figure_check <行.tsv> <出力.tsv> [--jobs 4] [--secs 20] …") };
    let jobs = option("--jobs").unwrap_or(4.0) as usize;
    let secs = option("--secs").unwrap_or(20.0);
    let text = std::fs::read_to_string(table).expect("行の表");
    // --views: 1 行を、範囲を変えた行に増やす
    let grown: String = if args.iter().any(|a| a == "--views") {
        text.lines().filter_map(|l| l.split_once('\t')).flat_map(|(name, rest)| views::VIEWS.map(|v| format!("{name}@{}\t{rest}\n", v.0))).collect()
    } else {
        text
    };
    let lines: Vec<&str> = grown.lines().filter(|l| !l.is_empty()).collect();
    let (next, done) = (AtomicUsize::new(0), Mutex::new(vec![String::new(); lines.len()]));
    // 途中で止めても結果が残るように、できた行から書く（全部できたら、元の順に書き直す）
    let live = Mutex::new(std::fs::File::create(out).expect("出力"));
    std::thread::scope(|s| {
        for _ in 0..jobs {
            s.spawn(|| {
                let mut server = start(&args);
                loop {
                    let k = next.fetch_add(1, Ordering::Relaxed);
                    let Some(line) = lines.get(k) else { break };
                    let sent = writeln!(server.to, "{line}").and_then(|_| server.to.flush()).is_ok();
                    let got = if sent { server.from.recv_timeout(Duration::from_secs_f64(secs)) } else { Err(std::sync::mpsc::RecvTimeoutError::Disconnected) };
                    let got = got.unwrap_or_else(|e| {
                        let _ = server.child.kill();
                        let _ = server.child.wait();
                        server = start(&args);
                        let why = if e == std::sync::mpsc::RecvTimeoutError::Timeout { "時間切れ" } else { "止まった" };
                        format!("{}\t{why}", line.split('\t').next().unwrap_or(""))
                    });
                    writeln!(live.lock().unwrap(), "{}", got.replace(MORE, "\n")).expect("出力");
                    done.lock().unwrap()[k] = got;
                }
                drop(server.to);
                let _ = server.child.wait();
            });
        }
    });
    let mut f = std::fs::File::create(out).expect("出力");
    for l in done.into_inner().unwrap() {
        writeln!(f, "{}", l.replace(MORE, "\n")).expect("出力");
    }
}
