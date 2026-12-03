//! 2D の注目する点（文書 15 の PI3。`docs/plan-points-of-interest.md` の 2.1・2.2）。
//!
//! 選んだ行の曲線 $C$ の上で、種類ごとの関数 $h$ の符号が変わる所を探し、詰める。
//!
//! - 陰関数 $F(x, y) = 0$（縦の座標は 0 を入れた後）: [`crate::mesh::implicit_curve_2d`] の折れ線の頂点で $h$ の符号の変わり目を種にし、
//!   $(F, h) = \mathbf 0$ をニュートン法で詰める。$h$ は x 切片 $y$・y 切片 $x$・x の極値 $F_y$・y の極値 $F_x$。
//!   偏導関数は記号微分（[`crate::diff`]）。極大か極小かは $x'' = -F_{yy}/F_x$・$y'' = -F_{xx}/F_y$ の符号。
//!   自分と交わる点・孤立した点は、$\nabla F = \mathbf 0$ の点（ヘッセ行列のニュートン法）のうち $|F|$ が小さいもの（鞍点が交わる点、極値が孤立した点）
//! - 媒介変数 $\gamma(t) = (x(t), y(t))$: $t$ の範囲を 2,000 等分した点で $h$ の符号の変わり目を探し、二分法 60 回の後ニュートン法 3 回。
//!   $h$ は $y$・$x$・$x'$・$y'$。自分と交わる点は、隣り合わない線分どうしの交わりを種に $\gamma(s) = \gamma(t)$ を解く。
//!   閉じていなければ両端を端点（D29）
//! - 陽関数は今の [`crate::critical::points_of_interest_with`]（零点・極値・y 切片）
//!
//! 同じ場所（範囲の幅の $10^{-7}$ 以内）の点は 1 つにまとめて種類を並べ（D31）、画面 $V$ の中の点だけを返す。
//! $V$ の中が 100 個を超えたら、$V$ の中心に近い 100 個にして「切った」印を立てる（D13）。

use crate::critical;
use crate::eval::{as_real, Params, Program};
use crate::parser::Expr;
use num_complex::Complex64 as C;

// 種類の番号（画面の poiText.ts と同じ。文書 15 の 2.6）
pub const MAX: u8 = 0;
pub const MIN: u8 = 1;
pub const YINT: u8 = 4;
pub const XINT: u8 = 6;
pub const XMAX: u8 = 7;
pub const XMIN: u8 = 8;
pub const YMAX: u8 = 9;
pub const YMIN: u8 = 10;
pub const RMAX: u8 = 11;
pub const RMIN: u8 = 12;
pub const END: u8 = 14;
pub const SELF: u8 = 16;
pub const ISOLATED: u8 = 17;

/// 画面 V の中の自分の点の上限（D13）
pub const LIMIT: usize = 100;
/// [`Found::flatten`] の 1 点の長さ（[x, y, z, 種類, 塗り, 相手の行の id]）
pub const STRIDE: usize = 6;

/// 注目する点 1 つ（同じ場所の種類をまとめたもの）
#[derive(Debug, Clone)]
pub struct Poi {
    pub p: [f64; 3],
    pub kinds: Vec<u8>,
    /// ●（集合に入る）か ○ か。PI3 の点は全部 ●
    pub filled: bool,
    /// 交点の相手の行の id（無ければ −1。PI4）
    pub partner: i32,
}

impl Poi {
    fn new(x: f64, y: f64, kind: u8) -> Poi {
        Poi { p: [x, y, 0.0], kinds: vec![kind], filled: true, partner: -1 }
    }
}

pub struct Found {
    pub points: Vec<Poi>,
    /// V の中の点を上限で切った
    pub cut: bool,
}

impl Found {
    /// `last_poi` の形: 種類ごとに [x, y, z, 種類, 塗り(1 = ●, 0 = ○), 相手の行の id] を並べる（同じ点の種類は同じ座標）
    pub fn flatten(&self) -> Vec<f64> {
        let mut out = Vec::new();
        for q in &self.points {
            for &k in &q.kinds {
                out.extend_from_slice(&[q.p[0], q.p[1], q.p[2], k as f64, if q.filled { 1.0 } else { 0.0 }, q.partner as f64]);
            }
        }
        out
    }
}

/// 前からの形（[x, y, z, 種類] × n。陽関数の [`critical::points_of_interest`]）を 6 個の形にする（3D の道。中身は同じ）
pub fn widen(raw: &[f64]) -> Vec<f64> {
    raw.chunks_exact(4).flat_map(|c| [c[0], c[1], c[2], c[3], 1.0, -1.0]).collect()
}

/// 前からの形の点を [`Poi`] にする（まとめるのは [`finish`]）
pub fn from_raw(raw: &[f64]) -> Vec<Poi> {
    raw.chunks_exact(4).map(|c| Poi { p: [c[0], c[1], c[2]], kinds: vec![c[3] as u8], filled: true, partner: -1 }).collect()
}

/// 同じ場所（`tol` 以内）の点をまとめ、V（あれば）の中だけにし、上限で切る
pub fn finish(points: Vec<Poi>, view: Option<[f64; 4]>, tol: f64) -> Found {
    let mut merged: Vec<Poi> = Vec::new();
    for q in points {
        if !q.p.iter().all(|v| v.is_finite()) {
            continue;
        }
        match merged.iter_mut().find(|m| (0..3).all(|a| (m.p[a] - q.p[a]).abs() <= tol)) {
            Some(m) => {
                for k in q.kinds {
                    if !m.kinds.contains(&k) {
                        m.kinds.push(k);
                    }
                }
            }
            None => merged.push(q),
        }
    }
    for m in &mut merged {
        m.kinds.sort_unstable();
    }
    let Some([x0, x1, y0, y1]) = view else { return Found { points: merged, cut: false } };
    let inside = |p: &[f64; 3]| {
        let m = 1e-9 * (1.0 + p[0].abs().max(p[1].abs()));
        p[0] >= x0 - m && p[0] <= x1 + m && p[1] >= y0 - m && p[1] <= y1 + m
    };
    merged.retain(|q| inside(&q.p));
    let cut = merged.len() > LIMIT;
    if cut {
        let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
        let d = |q: &Poi| (q.p[0] - cx).hypot(q.p[1] - cy);
        merged.sort_by(|a, b| d(a).total_cmp(&d(b)));
        merged.truncate(LIMIT);
        merged.sort_by(|a, b| a.p[0].total_cmp(&b.p[0]).then(a.p[1].total_cmp(&b.p[1])));
    }
    Found { points: merged, cut }
}

/// 2 変数の式の点ごとの値
fn eval2(p: &Program, xs: &[f64], ys: &[f64]) -> Vec<f64> {
    let mut out = vec![C::new(0.0, 0.0); xs.len()];
    if !xs.is_empty() {
        p.eval_batch(&[xs, ys], &mut out);
    }
    out.into_iter().map(as_real).collect()
}

/// 1 変数の式の点ごとの値
fn eval1(p: &Program, ts: &[f64]) -> Vec<f64> {
    let mut out = vec![C::new(0.0, 0.0); ts.len()];
    if !ts.is_empty() {
        p.eval_batch(&[ts], &mut out);
    }
    out.into_iter().map(as_real).collect()
}

fn at1(p: &Program, t: f64) -> f64 {
    eval1(p, &[t])[0]
}

/// 0 のすぐ近くの座標を 0 にする（札に −1e−17 と出さない）
fn snap(v: f64, scale: f64) -> f64 {
    if v.abs() <= 1e-12 * scale { 0.0 } else { v }
}

// ---------------------------------------------------------------- 陰関数

/// 陰関数の h の種類
#[derive(Clone, Copy, PartialEq)]
enum Side {
    /// h = y（x 切片）
    XInt,
    /// h = x（y 切片）
    YInt,
    /// h = F_y（x の極値）
    XExt,
    /// h = F_x（y の極値）
    YExt,
}

/// 陰関数 F = 0（`f` の変数は表示中の 3 つの座標の名前 `shown`。縦の座標は 0 を入れる）の、計算する範囲 `r` = [x0, x1, y0, y1] の中の注目する点
pub fn implicit_points(f: &Expr, shown: &[String; 3], r: [f64; 4], params: &Params) -> Vec<Poi> {
    implicit_points_opt(f, shown, r, params).unwrap_or_default()
}

fn implicit_points_opt(f: &Expr, shown: &[String; 3], r: [f64; 4], params: &Params) -> Option<Vec<Poi>> {
    let (xn, yn) = (shown[0].as_str(), shown[1].as_str());
    let f = f.substitute(&|v: &str| (v == shown[2]).then_some(Expr::Num(0.0)));
    let d = |e: &Expr, v: &str| crate::diff::diff(e, v).ok();
    let fx = d(&f, xn)?;
    let fy = d(&f, yn)?;
    let (fxx, fxy, fyy) = (d(&fx, xn)?, d(&fx, yn)?, d(&fy, yn)?);
    let vars = [xn, yn];
    let c = |e: &Expr| Program::compile_with(e, &vars, params).ok();
    let (fp, fxp, fyp, fxxp, fxyp, fyyp) = (c(&f)?, c(&fx)?, c(&fy)?, c(&fxx)?, c(&fxy)?, c(&fyy)?);
    let [x0, x1, y0, y1] = r;
    let (w, h) = (x1 - x0, y1 - y0);
    if !(w > 0.0 && h > 0.0) {
        return None;
    }
    let size = w.max(h);
    const N: usize = 160;
    let cell = w.min(h) / N as f64;
    let dom = crate::mesh::Domain { lo: [x0, y0, -1.0], hi: [x1, y1, 1.0] };
    let curve = crate::mesh::implicit_curve_2d(&fp, dom, N);
    // 折れ線の頂点と線分
    let (mut vx, mut vy) = (Vec::new(), Vec::new());
    let mut segs: Vec<(usize, usize)> = Vec::new();
    let mut prev: Option<usize> = None;
    for q in curve.positions.chunks_exact(3) {
        if q[0].is_finite() && q[1].is_finite() {
            vx.push(q[0] as f64);
            vy.push(q[1] as f64);
            let k = vx.len() - 1;
            if let Some(p) = prev {
                segs.push((p, k));
            }
            prev = Some(k);
        } else {
            prev = None;
        }
    }
    // 値の大きさの目安（|F| を 0 とみなす幅）
    let fscale = {
        const G: usize = 17;
        let gx: Vec<f64> = (0..G * G).map(|i| x0 + w * (i % G) as f64 / (G - 1) as f64).collect();
        let gy: Vec<f64> = (0..G * G).map(|i| y0 + h * (i / G) as f64 / (G - 1) as f64).collect();
        eval2(&fp, &gx, &gy).into_iter().filter(|v| v.is_finite()).fold(0.0f64, |a, b| a.max(b.abs())).max(1e-300)
    };
    let mut out: Vec<Poi> = Vec::new();
    let progs = [&fp, &fxp, &fyp, &fxxp, &fxyp, &fyyp];
    let fxv = eval2(&fxp, &vx, &vy);
    let fyv = eval2(&fyp, &vx, &vy);
    let gscale = fxv.iter().zip(&fyv).map(|(a, b)| a.hypot(*b)).filter(|v| v.is_finite()).fold(0.0f64, f64::max).max(1e-300);
    if !segs.is_empty() {
        for side in [Side::XInt, Side::YInt, Side::XExt, Side::YExt] {
            let hv: &[f64] = match side {
                Side::XInt => &vy,
                Side::YInt => &vx,
                Side::XExt => &fyv,
                Side::YExt => &fxv,
            };
            let mut seeds: Vec<[f64; 2]> = Vec::new();
            for &(a, b) in &segs {
                let (ha, hb) = (hv[a], hv[b]);
                if !(ha.is_finite() && hb.is_finite()) {
                    continue;
                }
                if ha == 0.0 && hb == 0.0 {
                    continue; // 線分ごと h = 0（軸の上に重なった線）。点にしない
                }
                if ha == 0.0 {
                    seeds.push([vx[a], vy[a]]);
                } else if hb == 0.0 {
                    seeds.push([vx[b], vy[b]]);
                } else if ha.signum() != hb.signum() {
                    let s = ha / (ha - hb);
                    seeds.push([vx[a] + s * (vx[b] - vx[a]), vy[a] + s * (vy[b] - vy[a])]);
                }
            }
            if seeds.is_empty() {
                continue;
            }
            for p in newton_implicit(&progs, side, &seeds, cell, size, fscale).into_iter().flatten() {
                let v = |prog: &Program| eval2(prog, &[p[0]], &[p[1]])[0];
                let (x, y) = (snap(p[0], size), snap(p[1], size));
                match side {
                    Side::XInt => out.push(Poi::new(x, 0.0, XINT)),
                    Side::YInt => out.push(Poi::new(0.0, y, YINT)),
                    Side::XExt | Side::YExt => {
                        // x の極値: x(y) の x″ = −F_yy / F_x。y の極値: y″ = −F_xx / F_y。F_x（F_y）が 0 の点（特異点）は出さない
                        let (num, den) = if side == Side::XExt { (v(&fyyp), v(&fxp)) } else { (v(&fxxp), v(&fyp)) };
                        if !(num.is_finite() && den.is_finite()) || den.abs() <= 1e-6 * gscale || num.abs() <= 1e-9 * fscale / (size * size) {
                            continue;
                        }
                        let second = -num / den;
                        let kind = match (side, second < 0.0) {
                            (Side::XExt, true) => XMAX,
                            (Side::XExt, false) => XMIN,
                            (_, true) => YMAX,
                            (_, false) => YMIN,
                        };
                        let mut q = Poi::new(x, y, kind);
                        // 軸に接する点（符号が変わらない切片）: x の極値が x = 0 なら y 切片、y の極値が y = 0 なら x 切片
                        if side == Side::XExt && x == 0.0 {
                            q.kinds.push(YINT);
                        }
                        if side == Side::YExt && y == 0.0 {
                            q.kinds.push(XINT);
                        }
                        out.push(q);
                    }
                }
            }
        }
    }
    // 自分と交わる点・孤立した点: F の停留点（∇F = 0）のうち、F がほぼ 0 のもの。ヘッセ行列の行列式が負なら交わる点（鞍点）、
    // 正なら孤立した点（極値）。種は、折れ線の頂点のうち |∇F| が小さいもの（4 マスごとに 1 つ）と、範囲の 12 × 12 の格子
    // （孤立した点には折れ線が無い）。critical::find（2 変数で 2,304 個の種）は円で 6 ms かかったので使わない
    let mut seeds: Vec<[f64; 2]> = Vec::new();
    let mut taken: std::collections::HashSet<(i64, i64)> = Default::default();
    for i in 0..vx.len() {
        if fxv[i].hypot(fyv[i]) <= 0.1 * gscale && taken.insert(((vx[i] / (4.0 * cell)).floor() as i64, (vy[i] / (4.0 * cell)).floor() as i64)) {
            seeds.push([vx[i], vy[i]]);
        }
    }
    const G: usize = 12;
    for i in 0..G * G {
        seeds.push([x0 + w * ((i % G) as f64 + 0.5) / G as f64, y0 + h * ((i / G) as f64 + 0.5) / G as f64]);
    }
    for (p, det) in newton_gradient(&progs, &seeds, w.max(h) / G as f64, size, fscale) {
        let kind = if det < 0.0 { SELF } else { ISOLATED };
        let (x, y) = (snap(p[0], size), snap(p[1], size));
        let mut q = Poi::new(x, y, kind);
        // 軸の上にあれば、その軸との交点でもある（レムニスケートの原点。折れ線は交わる点でつながらないので、上の道では見つからない）
        if kind == SELF && y == 0.0 {
            q.kinds.push(XINT);
        }
        if kind == SELF && x == 0.0 {
            q.kinds.push(YINT);
        }
        out.push(q);
    }
    Some(out)
}

/// ∇F = 0 のニュートン法（ヘッセ行列）。収束して |F| が小さい点と、そこでのヘッセ行列の行列式（0 に近いものは除く）
fn newton_gradient(progs: &[&Program; 6], seeds: &[[f64; 2]], reach: f64, size: f64, fscale: f64) -> Vec<([f64; 2], f64)> {
    let n = seeds.len();
    let mut cur = seeds.to_vec();
    let mut alive = vec![true; n];
    let mut done = vec![false; n];
    for _ in 0..60 {
        let active: Vec<usize> = (0..n).filter(|&i| alive[i] && !done[i]).collect();
        if active.is_empty() {
            break;
        }
        let xs: Vec<f64> = active.iter().map(|&i| cur[i][0]).collect();
        let ys: Vec<f64> = active.iter().map(|&i| cur[i][1]).collect();
        let v: Vec<Vec<f64>> = progs[1..].iter().map(|p| eval2(p, &xs, &ys)).collect();
        for (j, &i) in active.iter().enumerate() {
            let [gx, gy, hxx, hxy, hyy] = [v[0][j], v[1][j], v[2][j], v[3][j], v[4][j]];
            let det = hxx * hyy - hxy * hxy;
            if ![gx, gy, det].iter().all(|t| t.is_finite()) || det == 0.0 {
                alive[i] = false;
                continue;
            }
            let mut d = [(hyy * gx - hxy * gy) / det, (hxx * gy - hxy * gx) / det];
            let len = d[0].hypot(d[1]);
            if len > 0.25 * reach {
                d = [d[0] * 0.25 * reach / len, d[1] * 0.25 * reach / len];
            }
            cur[i] = [cur[i][0] - d[0], cur[i][1] - d[1]];
            if (cur[i][0] - seeds[i][0]).hypot(cur[i][1] - seeds[i][1]) > 2.0 * reach {
                alive[i] = false;
            } else if len <= 1e-15 * size {
                done[i] = true;
            }
        }
    }
    let idx: Vec<usize> = (0..n).filter(|&i| alive[i] && done[i]).collect();
    let xs: Vec<f64> = idx.iter().map(|&i| cur[i][0]).collect();
    let ys: Vec<f64> = idx.iter().map(|&i| cur[i][1]).collect();
    let v: Vec<Vec<f64>> = [progs[0], progs[3], progs[4], progs[5]].iter().map(|p| eval2(p, &xs, &ys)).collect();
    let mut out: Vec<([f64; 2], f64)> = Vec::new();
    for (j, &i) in idx.iter().enumerate() {
        let det = v[1][j] * v[3][j] - v[2][j] * v[2][j];
        let hs = v[1][j].abs().max(v[2][j].abs()).max(v[3][j].abs());
        if !(v[0][j].abs() <= 1e-9 * fscale) || !(det.abs() > 1e-9 * hs * hs) {
            continue;
        }
        if !out.iter().any(|(q, _)| (q[0] - cur[i][0]).hypot(q[1] - cur[i][1]) <= 1e-9 * size) {
            out.push((cur[i], det));
        }
    }
    out
}

/// (F, h) = 0 のニュートン法（全部の種をまとめて）。`progs` は [F, F_x, F_y, F_xx, F_xy, F_yy]。
/// 1 歩は格子の 1 マスまで。種から 4 マスより遠くへ行った点・収束しない点・|F| が小さくならない点は None
fn newton_implicit(progs: &[&Program; 6], side: Side, seeds: &[[f64; 2]], cell: f64, size: f64, fscale: f64) -> Vec<Option<[f64; 2]>> {
    let n = seeds.len();
    let mut cur: Vec<[f64; 2]> = seeds.to_vec();
    let mut alive = vec![true; n];
    let mut done = vec![false; n];
    for _ in 0..80 {
        let active: Vec<usize> = (0..n).filter(|&i| alive[i] && !done[i]).collect();
        if active.is_empty() {
            break;
        }
        let xs: Vec<f64> = active.iter().map(|&i| cur[i][0]).collect();
        let ys: Vec<f64> = active.iter().map(|&i| cur[i][1]).collect();
        let v: Vec<Vec<f64>> = progs.iter().map(|p| eval2(p, &xs, &ys)).collect();
        for (j, &i) in active.iter().enumerate() {
            let [f, fx, fy, fxx, fxy, fyy] = [v[0][j], v[1][j], v[2][j], v[3][j], v[4][j], v[5][j]];
            let (hval, hx, hy) = match side {
                Side::XInt => (cur[i][1], 0.0, 1.0),
                Side::YInt => (cur[i][0], 1.0, 0.0),
                Side::XExt => (fy, fxy, fyy),
                Side::YExt => (fx, fxx, fxy),
            };
            if ![f, fx, fy, hval, hx, hy].iter().all(|t| t.is_finite()) {
                alive[i] = false;
                continue;
            }
            // (JᵀJ + μI) d = Jᵀ G（J が特異な点（自分と交わる点）でも進めるように、ごく小さい μ）
            let (a11, a12, a22) = (fx * fx + hx * hx, fx * fy + hx * hy, fy * fy + hy * hy);
            let mu = 1e-14 * (a11 + a22) + 1e-300;
            let (b1, b2) = (fx * f + hx * hval, fy * f + hy * hval);
            let det = (a11 + mu) * (a22 + mu) - a12 * a12;
            if det == 0.0 || !det.is_finite() {
                alive[i] = false;
                continue;
            }
            let mut d = [((a22 + mu) * b1 - a12 * b2) / det, ((a11 + mu) * b2 - a12 * b1) / det];
            let len = d[0].hypot(d[1]);
            if len > cell {
                d = [d[0] * cell / len, d[1] * cell / len];
            }
            cur[i] = [cur[i][0] - d[0], cur[i][1] - d[1]];
            if (cur[i][0] - seeds[i][0]).hypot(cur[i][1] - seeds[i][1]) > 4.0 * cell {
                alive[i] = false;
            } else if len <= 1e-15 * size {
                done[i] = true;
            }
        }
    }
    // 最後の値で確かめる
    let xs: Vec<f64> = cur.iter().map(|p| p[0]).collect();
    let ys: Vec<f64> = cur.iter().map(|p| p[1]).collect();
    let fv = eval2(progs[0], &xs, &ys);
    (0..n).map(|i| (alive[i] && done[i] && fv[i].abs() <= 1e-9 * fscale).then_some(cur[i])).collect()
}

// ---------------------------------------------------------------- 媒介変数

/// 媒介変数の曲線を 2,000 等分する
const PARAM_STEPS: usize = 2000;

/// 媒介変数表示の曲線 (x(t), y(t))（`t` の名前 `var`、範囲 `range`）の注目する点
pub fn param_points(comps: [&Expr; 2], var: &str, range: (f64, f64), params: &Params) -> Vec<Poi> {
    param_points_opt(comps, var, range, params).unwrap_or_default()
}

fn param_points_opt(comps: [&Expr; 2], var: &str, (t0, t1): (f64, f64), params: &Params) -> Option<Vec<Poi>> {
    // 媒介変数を使わない組（点の行 `(1, 2)`）は出さない（2.2）
    if !(t0.is_finite() && t1.is_finite() && t1 > t0) || !comps.iter().any(|c| c.uses_var(var)) {
        return None;
    }
    let d = |e: &Expr| crate::diff::diff(e, var).ok();
    let (dx, dy) = (d(comps[0])?, d(comps[1])?);
    let (dxx, dyy) = (d(&dx)?, d(&dy)?);
    let c = |e: &Expr| Program::compile_with(e, &[var], params).ok();
    let (xp, yp, dxp, dyp, dxxp, dyyp) = (c(comps[0])?, c(comps[1])?, c(&dx)?, c(&dy)?, c(&dxx)?, c(&dyy)?);
    let n = PARAM_STEPS;
    let ts: Vec<f64> = (0..=n).map(|i| if i == n { t1 } else { t0 + (t1 - t0) * i as f64 / n as f64 }).collect();
    let (xs, ys, dxs, dys) = (eval1(&xp, &ts), eval1(&yp, &ts), eval1(&dxp, &ts), eval1(&dyp, &ts));
    // 大きさの目安（点の広がり・速さ）
    let fin: Vec<usize> = (0..=n).filter(|&i| xs[i].is_finite() && ys[i].is_finite()).collect();
    if fin.is_empty() {
        return None;
    }
    let ext = |v: &[f64]| fin.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &i| (a.min(v[i]), b.max(v[i])));
    let ((ax, bx), (ay, by)) = (ext(&xs), ext(&ys));
    let size = (bx - ax).max(by - ay).max(ax.abs().max(bx.abs()).max(ay.abs()).max(by.abs()) * 1e-6).max(1e-300);
    let speed = dxs.iter().zip(&dys).map(|(a, b)| a.hypot(*b)).filter(|v| v.is_finite()).fold(0.0f64, f64::max).max(1e-300);
    let closed = xs[0].is_finite() && ys[0].is_finite() && (xs[0] - xs[n]).hypot(ys[0] - ys[n]) <= 1e-9 * size;
    let point = |t: f64| (at1(&xp, t), at1(&yp, t));
    let mut out: Vec<Poi> = Vec::new();
    // h の符号の変わり目（h の導関数 hd でニュートン法）。2 つ目は t が増える向きに h が負から正なら 1、正から負なら −1、
    // 符号が変わらない（標本がちょうど 0 で前後が同じ符号）なら 0
    let roots = |hv: &[f64], hp: &Program, hd: &Program| -> Vec<(f64, f64)> {
        let mut r = Vec::new();
        for i in 0..=n {
            let a = hv[i];
            if !a.is_finite() {
                continue;
            }
            if a == 0.0 {
                // 続けて 0 の所（軸の上に重なった線・一定の成分）は点にしない
                if !(i > 0 && hv[i - 1] == 0.0) && !(i < n && hv[i + 1] == 0.0) {
                    let before = if i > 0 { hv[i - 1] } else { f64::NAN };
                    let after = if i < n { hv[i + 1] } else { f64::NAN };
                    let dir = match (before.is_finite(), after.is_finite()) {
                        (true, true) if before.signum() != after.signum() => after.signum(),
                        _ => 0.0,
                    };
                    r.push((ts[i], dir));
                }
                continue;
            }
            if i == n || !hv[i + 1].is_finite() || hv[i + 1] == 0.0 || a.signum() == hv[i + 1].signum() {
                continue;
            }
            let (mut lo, mut hi, mut flo) = (ts[i], ts[i + 1], a);
            for _ in 0..60 {
                let m = 0.5 * (lo + hi);
                let fm = at1(hp, m);
                if !fm.is_finite() {
                    break;
                }
                if fm == 0.0 {
                    (lo, hi) = (m, m);
                    break;
                }
                if fm.signum() == flo.signum() {
                    (lo, flo) = (m, fm);
                } else {
                    hi = m;
                }
            }
            let (a0, b0) = (ts[i], ts[i + 1]);
            let mut t = 0.5 * (lo + hi);
            for _ in 0..3 {
                let (v, dv) = (at1(hp, t), at1(hd, t));
                let q = t - v / dv;
                if !(q.is_finite() && q >= a0 && q <= b0) || at1(hp, q).abs() > v.abs() {
                    break;
                }
                t = q;
            }
            r.push((t, -a.signum()));
        }
        r
    };
    // x 切片（y = 0）・y 切片（x = 0）
    for (t, _) in roots(&ys, &yp, &dyp) {
        let (x, _) = point(t);
        out.push(Poi::new(snap(x, size), 0.0, XINT));
    }
    for (t, _) in roots(&xs, &xp, &dxp) {
        let (_, y) = point(t);
        out.push(Poi::new(0.0, snap(y, size), YINT));
    }
    // x の極値（x′ = 0）・y の極値（y′ = 0）。もう片方の速さが 0 の点（尖った点）は出さない。
    // 極大・極小は x′（y′）の符号の変わる向きで決める（2 階の導関数が 0 の平らな極値、`r=1+0.5\cos	heta` の (−0.5, 0) の
    // $x - (-0.5) \propto (	heta - \pi)^4$ も拾う）。符号が変わらない所だけ 2 階の導関数の符号で決める
    for (hv, hp, hd, other, horizontal) in [(&dxs, &dxp, &dxxp, &dyp, true), (&dys, &dyp, &dyyp, &dxp, false)] {
        for (t, dir) in roots(hv, hp, hd) {
            let (second, o) = (at1(hd, t), at1(other, t));
            if !o.is_finite() || o.abs() <= 1e-9 * speed {
                continue;
            }
            if dir == 0.0 && !(second.is_finite() && second.abs() > 1e-9 * speed / (t1 - t0)) {
                continue;
            }
            let (x, y) = point(t);
            let (x, y) = (snap(x, size), snap(y, size));
            let is_max = if dir != 0.0 { dir < 0.0 } else { second < 0.0 };
            let kind = match (horizontal, is_max) {
                (true, true) => XMAX,
                (true, false) => XMIN,
                (false, true) => YMAX,
                (false, false) => YMIN,
            };
            let mut q = Poi::new(x, y, kind);
            if horizontal && x == 0.0 {
                q.kinds.push(YINT);
            }
            if !horizontal && y == 0.0 {
                q.kinds.push(XINT);
            }
            out.push(q);
        }
    }
    // 端点（閉じた曲線なら出さない。D29）
    if !closed {
        for i in [0, n] {
            if xs[i].is_finite() && ys[i].is_finite() {
                out.push(Poi::new(snap(xs[i], size), snap(ys[i], size), END));
            }
        }
    }
    // 自分と交わる点
    let progs = [&xp, &yp, &dxp, &dyp];
    for (x, y) in self_crossings(&progs, &ts, &xs, &ys, closed, size) {
        out.push(Poi::new(snap(x, size), snap(y, size), SELF));
    }
    Some(out)
}

/// 折れ線の隣り合わない線分どうしの交わりを種に、γ(s) = γ(t) をニュートン法で解く（`progs` は [x, y, x′, y′]）
fn self_crossings(progs: &[&Program; 4], ts: &[f64], xs: &[f64], ys: &[f64], closed: bool, size: f64) -> Vec<(f64, f64)> {
    let n = ts.len() - 1;
    let period = ts[n] - ts[0];
    let ok = |i: usize| xs[i].is_finite() && ys[i].is_finite() && xs[i + 1].is_finite() && ys[i + 1].is_finite();
    // 線分を格子のマスに分ける
    let cs = size / 64.0;
    let key = |x: f64, y: f64| ((x / cs).floor() as i64, (y / cs).floor() as i64);
    let mut cells: crate::adaptive::HashMap<(i64, i64), Vec<usize>> = Default::default();
    for i in 0..n {
        if !ok(i) {
            continue;
        }
        let (a, b) = (key(xs[i].min(xs[i + 1]), ys[i].min(ys[i + 1])), key(xs[i].max(xs[i + 1]), ys[i].max(ys[i + 1])));
        if (b.0 - a.0 + 1) * (b.1 - a.1 + 1) > 64 {
            continue; // 飛んだ線分（値が大きく跳ぶ所）
        }
        for cx in a.0..=b.0 {
            for cy in a.1..=b.1 {
                cells.entry((cx, cy)).or_default().push(i);
            }
        }
    }
    let mut seeds: Vec<(f64, f64)> = Vec::new();
    let mut seen: std::collections::HashSet<(usize, usize)> = Default::default();
    for list in cells.values() {
        for (u, &i) in list.iter().enumerate() {
            for &j in &list[u + 1..] {
                let (i, j) = (i.min(j), i.max(j));
                if j <= i + 1 || (closed && i == 0 && j == n - 1) || !seen.insert((i, j)) {
                    continue;
                }
                // 線分 p0 p1 と q0 q1 の交わり
                let (p0, p1) = ([xs[i], ys[i]], [xs[i + 1], ys[i + 1]]);
                let (q0, q1) = ([xs[j], ys[j]], [xs[j + 1], ys[j + 1]]);
                let r = [p1[0] - p0[0], p1[1] - p0[1]];
                let s = [q1[0] - q0[0], q1[1] - q0[1]];
                let den = r[0] * s[1] - r[1] * s[0];
                if den == 0.0 {
                    continue;
                }
                let w = [q0[0] - p0[0], q0[1] - p0[1]];
                let a = (w[0] * s[1] - w[1] * s[0]) / den;
                let b = (w[0] * r[1] - w[1] * r[0]) / den;
                if (0.0..=1.0).contains(&a) && (0.0..=1.0).contains(&b) {
                    seeds.push((ts[i] + a * (ts[i + 1] - ts[i]), ts[j] + b * (ts[j + 1] - ts[j])));
                }
            }
        }
    }
    let mut out = Vec::new();
    for (mut s, mut t) in seeds {
        let mut good = false;
        for _ in 0..12 {
            let [xs_, ys_, xt, yt] = [at1(progs[0], s), at1(progs[1], s), at1(progs[0], t), at1(progs[1], t)];
            let (gx, gy) = (xs_ - xt, ys_ - yt);
            let [a, c, b, d] = [at1(progs[2], s), at1(progs[3], s), -at1(progs[2], t), -at1(progs[3], t)];
            let det = a * d - b * c;
            if !(det.is_finite() && det != 0.0 && gx.is_finite() && gy.is_finite()) {
                break;
            }
            let (ds, dt) = ((d * gx - b * gy) / det, (a * gy - c * gx) / det);
            s -= ds;
            t -= dt;
            if ds.abs().max(dt.abs()) <= 1e-14 * period {
                good = true;
                break;
            }
        }
        let inside = |v: f64| v >= ts[0] - 1e-12 * period && v <= ts[n] + 1e-12 * period;
        if !good || !inside(s) || !inside(t) || (s - t).abs() <= 1e-6 * period || (closed && ((s - t).abs() - period).abs() <= 1e-6 * period) {
            continue;
        }
        let (x, y) = (at1(progs[0], s), at1(progs[1], s));
        if (x - at1(progs[0], t)).hypot(y - at1(progs[1], t)) <= 1e-9 * size {
            out.push((x, y));
        }
    }
    out
}

// ---------------------------------------------------------------- 座標系の行（極座標。D30）

/// 座標の値の空間の陽関数 `shown[axis] = e(shown[k])` を、座標系の式 `map`（表示中の座標の名前の式 3 つ）で写した曲線の注目する点。
/// 媒介変数 `shown[k]` の範囲は `range`。動径（axis = 0）の陽関数なら、r の極大・極小（[`critical::points_of_interest_with`]）も写して足す
#[allow(clippy::too_many_arguments)]
pub fn coord_points(
    axis: usize, k: usize, e: &Expr, shown: &[String; 3], map: &[Expr; 3], domain: &[f64; 6], params: &Params, opts: critical::PoiOpts,
) -> Vec<Poi> {
    let (lo, hi) = (domain[2 * k].min(domain[2 * k + 1]), domain[2 * k].max(domain[2 * k + 1]));
    let rest = 3 - axis - k;
    let e0 = e.substitute(&|v: &str| (v == shown[rest]).then_some(Expr::Num(0.0)));
    let comp = |m: &Expr| {
        m.substitute(&|v: &str| {
            if v == shown[axis] {
                Some(e0.clone())
            } else if v == shown[rest] {
                Some(Expr::Num(0.0))
            } else {
                None
            }
        })
    };
    let (cx, cy) = (comp(&map[0]), comp(&map[1]));
    let mut out = param_points([&cx, &cy], &shown[k], (lo, hi), params);
    if axis == 0 {
        let raw = critical::points_of_interest_with(axis, e, shown, domain, params, true, opts);
        let names: Vec<&str> = shown.iter().map(String::as_str).collect();
        let progs: Option<Vec<Program>> = map[..2].iter().map(|m| Program::compile_with(m, &names, params).ok()).collect();
        if let Some(progs) = progs {
            for c in raw.chunks_exact(4) {
                let kind = match c[3] {
                    v if v == critical::POI_MAX => RMAX,
                    v if v == critical::POI_MIN => RMIN,
                    _ => continue,
                };
                let at = |p: &Program| {
                    let mut o = [C::new(0.0, 0.0)];
                    p.eval_batch(&[&[c[0]], &[c[1]], &[c[2]]], &mut o);
                    as_real(o[0])
                };
                let (x, y) = (at(&progs[0]), at(&progs[1]));
                let s = x.abs().max(y.abs()).max(1.0);
                out.push(Poi::new(snap(x, s), snap(y, s), kind));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_and_cuts() {
        let pts: Vec<Poi> = (0..300).map(|i| Poi::new(i as f64 - 150.0, 0.0, XINT)).chain([Poi::new(1e-9, 0.0, YINT)]).collect();
        let f = finish(pts, Some([-120.0, 120.0, -1.0, 1.0]), 1e-7 * 300.0);
        assert!(f.cut);
        assert_eq!(f.points.len(), LIMIT);
        assert!(f.points.iter().all(|q| q.p[0].abs() <= 50.0));
        let origin = f.points.iter().find(|q| q.p[0] == 0.0).unwrap();
        assert_eq!(origin.kinds, vec![YINT, XINT]);
    }
}
