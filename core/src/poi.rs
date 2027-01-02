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

mod range;
pub use range::{boundary_curve, domain_ends, Judge, Probe};

// 種類の番号（画面の poiText.ts と同じ。文書 15 の 2.6）
pub const MAX: u8 = 0;
pub const MIN: u8 = 1;
pub const ZERO: u8 = 3;
pub const YINT: u8 = 4;
pub const XINT: u8 = 6;
pub const XMAX: u8 = 7;
pub const XMIN: u8 = 8;
pub const YMAX: u8 = 9;
pub const YMIN: u8 = 10;
pub const RMAX: u8 = 11;
pub const RMIN: u8 = 12;
pub const CROSS: u8 = 13;
pub const END: u8 = 14;
pub const CORNER: u8 = 15;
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
    /// ●（集合に入る）か ○ か。範囲の判定（PI5 の [`Judge`]）の前は、求めた側が分かる所属（媒介変数の曲線の、定義されない点の極限は ○）。
    /// 判定の後は、BD1 の所属とその「かつ」
    pub filled: bool,
    /// 交点（種類 13）の相手の行の id（同じ点で相手がいくつもあれば全部。PI4）
    pub partners: Vec<i32>,
    /// 定義域の縁・跳びの端点（D25。[`domain_ends`]）。● なら、軸の上の端に零点・切片を足す（`y = \sqrt x` の原点）
    pub edge: bool,
}

impl Poi {
    fn new(x: f64, y: f64, kind: u8) -> Poi {
        Poi { p: [x, y, 0.0], kinds: vec![kind], filled: true, partners: Vec::new(), edge: false }
    }
}

pub struct Found {
    pub points: Vec<Poi>,
    /// V の中の点を上限で切った
    pub cut: bool,
}

impl Found {
    /// `last_poi` の形: 種類ごとに [x, y, z, 種類, 塗り(1 = ●, 0 = ○), 相手の行の id] を並べる（同じ点の種類は同じ座標）。
    /// 交点（種類 13）は相手ごとに 1 つ（相手の id）、ほかの種類の相手は −1
    pub fn flatten(&self) -> Vec<f64> {
        let mut out = Vec::new();
        for q in &self.points {
            let fill = if q.filled { 1.0 } else { 0.0 };
            for &k in &q.kinds {
                if k == CROSS && !q.partners.is_empty() {
                    for &id in &q.partners {
                        out.extend_from_slice(&[q.p[0], q.p[1], q.p[2], k as f64, fill, id as f64]);
                    }
                } else {
                    out.extend_from_slice(&[q.p[0], q.p[1], q.p[2], k as f64, fill, -1.0]);
                }
            }
        }
        out
    }

    /// 交点（相手ごとに上限で切った後）を足す。自分の点と同じ場所（`tol` 以内）なら、その点に種類と相手を足す（D31。交点・x 切片）
    pub fn add_crossings(&mut self, cross: Vec<Poi>, tol: f64) {
        for q in cross {
            match self.points.iter_mut().find(|m| (0..3).all(|a| (m.p[a] - q.p[a]).abs() <= tol)) {
                Some(m) => {
                    if !m.kinds.contains(&CROSS) {
                        m.kinds.push(CROSS);
                        m.kinds.sort_unstable();
                    }
                    for id in q.partners {
                        if !m.partners.contains(&id) {
                            m.partners.push(id);
                        }
                    }
                }
                None => self.points.push(q),
            }
        }
    }
}

/// 前からの形（[x, y, z, 種類] × n。陽関数の [`critical::points_of_interest`]）を 6 個の形にする（3D の道。中身は同じ）
pub fn widen(raw: &[f64]) -> Vec<f64> {
    raw.chunks_exact(4).flat_map(|c| [c[0], c[1], c[2], c[3], 1.0, -1.0]).collect()
}

/// 前からの形の点を [`Poi`] にする（まとめるのは [`finish`]）
pub fn from_raw(raw: &[f64]) -> Vec<Poi> {
    raw.chunks_exact(4).map(|c| Poi { p: [c[0], c[1], c[2]], kinds: vec![c[3] as u8], filled: true, partners: Vec::new(), edge: false }).collect()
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
                for id in q.partners {
                    if !m.partners.contains(&id) {
                        m.partners.push(id);
                    }
                }
                m.filled &= q.filled;
                m.edge |= q.edge;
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
            vx.push(crate::origin::abs64(q[0], 0));
            vy.push(crate::origin::abs64(q[1], 1));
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
            // 折れ線は、格子の点をちょうど通る所で、ごくわずか（10⁻⁶ ほど）切れていることがある（x² − y² = 1 の (1, 0)）。
            // h がほとんど 0 の端点も種にする（軸の上に重なった線は除く）
            let least = 1e-5 * if matches!(side, Side::XInt | Side::YInt) { size } else { gscale };
            for &(a, b) in &segs {
                let (ha, hb) = (hv[a], hv[b]);
                let along_axis = ha.abs() <= least && hb.abs() <= least;
                if ha.is_finite() && hb.is_finite() && !along_axis && ha.signum() == hb.signum() {
                    for k in [a, b] {
                        if hv[k] != 0.0 && hv[k].abs() <= least {
                            seeds.push([vx[k], vy[k]]);
                        }
                    }
                }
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

// ---------------------------------------------------------------- 別の行との交点（PI4）

/// 交点を求めるための曲線の形（文書 15 の PI4・2.1）。陽関数は両方（$F = y - f(x)$ と $\gamma(x) = (x, f(x))$）、
/// 陰関数は $F$ だけ、媒介変数・座標系の行は $\gamma$ だけを持つ
#[derive(Clone, Debug)]
pub struct Curve {
    /// $F(x, y) = 0$ の $F$（縦の座標は 0 を入れた後）と、横・奥の座標の名前
    pub implicit: Option<(Expr, [String; 2])>,
    /// 媒介変数表示 $\gamma(t)$（座標系の行は、座標系の式で写した後）
    pub param: Option<ParamCurve>,
}

/// 媒介変数表示の曲線 $\gamma(t) = (x(t), y(t))$（$t$ の名前と範囲）
#[derive(Clone, Debug)]
pub struct ParamCurve {
    pub comps: [Expr; 2],
    pub var: String,
    pub range: (f64, f64),
}

/// 1 つの相手との交点
pub struct Cross {
    pub points: Vec<Poi>,
    /// V の中の交点を上限（100 個。D13）で切った
    pub cut: bool,
    /// 重なり（0 なし・1 一部・2 全体。D14）
    pub overlap: u8,
}

/// 重なりの許し: $|F_B| \le 10^{-12} \times$（$F_B$ の R の上の大きさ）。計画の $10^{-9}$ では、6 重の接点 $y = (x-1)^6$ と $y = 0$ の
/// 許しの幅（$|x - 1| \le 0.037$）が R の幅の 1 % を超えて重なりに見えた（6 章の 4）。$10^{-12}$ なら 0.012
const OVERLAP_TOL: f64 = 1e-12;
/// 媒介変数どうしの重なりの許し（相手の曲線までの距離。R の幅の割合）
const OVERLAP_DIST: f64 = 1e-10;
/// 重なりにする長さ（R の幅の割合。D14）
const OVERLAP_LEN: f64 = 0.01;
/// 曲線に沿って符号の変わり目を探す標本の数
const CROSS_STEPS: usize = 2000;

/// 選んだ行の曲線 `a` と相手の行 `b`（id）の交点（種類 13）と重なり。`rbox` は計算する範囲 R [x0, x1, y0, y1]、
/// `view` は画面 V（あれば V の中の点だけを返し、100 個で切る）。組ごとの求め方（2.1）:
/// - `a` が媒介変数（陽関数を含む）で `b` が陰関数（陽関数を含む）: $h(t) = F_B(\gamma_A(t))$ の符号の変わり目（[`along`]）
/// - `a` が陰関数で `b` が媒介変数: $F_A(\gamma_B(t))$（相手の曲線に沿って）
/// - 陰関数どうし: `a` の折れ線の上の $F_B$ の符号の変わり目を $(F_A, F_B) = \mathbf 0$ のニュートン法で詰め、接する点は [`crate::system::tangent_points`]
/// - 媒介変数どうし: 折れ線どうしの交わりを種に $\gamma_A(s) = \gamma_B(t)$ のニュートン法
///
/// 2 つとも多項式の $F$ なら、グレブナー基底の厳密な点で置き換える（重なりがあれば使わない）
pub fn cross_points(a: &Curve, b: &Curve, id: i32, rbox: [f64; 4], view: Option<[f64; 4]>, params: &Params) -> Cross {
    let w = (rbox[1] - rbox[0]).max(rbox[3] - rbox[2]);
    let raw = match (a, b) {
        (Curve { param: Some(pa), .. }, Curve { implicit: Some(fb), .. }) => along(pa, fb, params, rbox, w),
        (Curve { implicit: Some(fa), .. }, Curve { param: Some(pb), .. }) => along(pb, fa, params, rbox, w),
        (Curve { implicit: Some(fa), .. }, Curve { implicit: Some(fb), .. }) => implicit_pair(fa, fb, params, rbox, w),
        (Curve { param: Some(pa), .. }, Curve { param: Some(pb), .. }) => param_pair(pa, pb, params, rbox, w),
        _ => None,
    };
    let (mut pts, overlap) = raw.unwrap_or_default();
    // 2 つとも多項式なら、厳密な点（符号が変わらない接点も入る）。近い数値の点は捨てる（system::with_exact と同じ）
    if overlap == 0 {
        if let (Some(fa), Some(fb)) = (&a.implicit, &b.implicit) {
            let names = [fa.1[0].as_str(), fa.1[1].as_str()];
            if let Some(exact) = crate::groebner::solve(&[fa.0.clone(), rename(fb, &fa.1)], &names, params) {
                let tol = 1e-6 * w;
                let mut out: Vec<[f64; 2]> = exact.iter().map(|p| [p[0], p[1]]).filter(|p| in_box(p[0], p[1], rbox)).collect();
                for p in pts {
                    if !out.iter().any(|q| (p[0] - q[0]).abs() <= tol && (p[1] - q[1]).abs() <= tol) {
                        out.push(p);
                    }
                }
                pts = out;
            }
        }
    }
    let tol = 1e-7 * w;
    let mut uniq: Vec<[f64; 2]> = Vec::new();
    for p in pts {
        if p[0].is_finite() && p[1].is_finite() && !uniq.iter().any(|q| (p[0] - q[0]).abs() <= tol && (p[1] - q[1]).abs() <= tol) {
            uniq.push([snap(p[0], w), snap(p[1], w)]);
        }
    }
    let [cx, cy] = match view {
        Some([x0, x1, y0, y1]) => {
            uniq.retain(|p| {
                let m = 1e-9 * (1.0 + p[0].abs().max(p[1].abs()));
                p[0] >= x0 - m && p[0] <= x1 + m && p[1] >= y0 - m && p[1] <= y1 + m
            });
            [(x0 + x1) / 2.0, (y0 + y1) / 2.0]
        }
        None => [(rbox[0] + rbox[1]) / 2.0, (rbox[2] + rbox[3]) / 2.0],
    };
    let cut = view.is_some() && uniq.len() > LIMIT;
    if cut {
        let d = |p: &[f64; 2]| (p[0] - cx).hypot(p[1] - cy);
        uniq.sort_by(|a, b| d(a).total_cmp(&d(b)));
        uniq.truncate(LIMIT);
    }
    uniq.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    let points = uniq.into_iter().map(|p| Poi { p: [p[0], p[1], 0.0], kinds: vec![CROSS], filled: true, partners: vec![id], edge: false }).collect();
    Cross { points, cut, overlap }
}

/// `f` の変数の名前を `names` に置き換えた式（相手の行の座標の名前が違うとき）
fn rename(f: &(Expr, [String; 2]), names: &[String; 2]) -> Expr {
    if f.1 == *names {
        return f.0.clone();
    }
    f.0.substitute(&|v: &str| {
        if v == f.1[0] {
            Some(Expr::Var(names[0].clone()))
        } else if v == f.1[1] {
            Some(Expr::Var(names[1].clone()))
        } else {
            None
        }
    })
}

fn in_box(x: f64, y: f64, r: [f64; 4]) -> bool {
    let m = 1e-9 * (r[1] - r[0]).max(r[3] - r[2]);
    x >= r[0] - m && x <= r[1] + m && y >= r[2] - m && y <= r[3] + m
}

/// $F$ の R の上の大きさ（17 × 17 の格子の $|F|$ の最大）
fn grid_scale(p: &Program, r: [f64; 4]) -> f64 {
    const G: usize = 17;
    let [x0, x1, y0, y1] = r;
    let gx: Vec<f64> = (0..G * G).map(|i| x0 + (x1 - x0) * (i % G) as f64 / (G - 1) as f64).collect();
    let gy: Vec<f64> = (0..G * G).map(|i| y0 + (y1 - y0) * (i / G) as f64 / (G - 1) as f64).collect();
    eval2(p, &gx, &gy).into_iter().filter(|v| v.is_finite()).fold(0.0f64, |a, b| a.max(b.abs())).max(1e-300)
}

/// 標本の並び（曲線に沿った順）で、`marked`（重なりの許し以内）が続き、長さが `min_len` 以上の区間を重なりにする。
/// 戻り値は（重なりとその両隣の標本か、重なり 0・1・2）。全体は、R の中の標本（`inside`）が全部重なりのとき
fn overlap_runs(marked: &[bool], inside: &[bool], xs: &[f64], ys: &[f64], min_len: f64) -> (Vec<bool>, u8) {
    let n = marked.len();
    let mut banned = vec![false; n];
    let mut any = false;
    let mut i = 0;
    while i < n {
        if !marked[i] {
            i += 1;
            continue;
        }
        let s = i;
        while i < n && marked[i] {
            i += 1;
        }
        let e = i - 1;
        let len: f64 = (s..e).map(|j| (xs[j + 1] - xs[j]).hypot(ys[j + 1] - ys[j])).filter(|v| v.is_finite()).sum();
        if len >= min_len {
            any = true;
            for b in &mut banned[s.saturating_sub(1)..=(e + 1).min(n - 1)] {
                *b = true;
            }
        }
    }
    let whole = any && (0..n).all(|j| !inside[j] || (marked[j] && banned[j]));
    (banned, if whole { 2 } else if any { 1 } else { 0 })
}

/// [a0, b0] で h の符号が変わる所（二分法 60 回の後、h′ があればニュートン法 3 回）
fn bisect(hp: &Program, dhp: Option<&Program>, a0: f64, b0: f64, ha: f64) -> f64 {
    let (mut lo, mut hi, mut flo) = (a0, b0, ha);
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
    let mut t = 0.5 * (lo + hi);
    if let Some(dp) = dhp {
        for _ in 0..3 {
            let (v, dv) = (at1(hp, t), at1(dp, t));
            let q = t - v / dv;
            if !(q.is_finite() && q >= a0 && q <= b0) || at1(hp, q).abs() > v.abs() {
                break;
            }
            t = q;
        }
    }
    t
}

/// 媒介変数の曲線 `p` に沿って、$h(t) = F(\gamma(t))$（`f` は陰関数の $F$）が 0 になる点と重なり（文書 15 の PI4 の 2・3）。
/// $h$ は式を入れ替えて作り（記号微分で $h'$ も）、$t$ の範囲を 2,000 等分した標本で、符号の変わり目（二分法とニュートン法）・
/// 標本がちょうど 0 の所・符号の変わらない接点（$|h|$ の極小で、2 次式で当てはめた底が 0 に届きそうな所を三分探索し、
/// まわりの小さい区間の区間演算で 0 を含むか確かめる。`system::tangent_points` と同じ考え）を探す。
/// $|h|$ が許し以下の標本が続き、長さが R の幅の 1 % 以上なら重なり（D14）で、その中と両隣の点は捨てる
fn along(p: &ParamCurve, f: &(Expr, [String; 2]), params: &Params, rbox: [f64; 4], w: f64) -> Option<(Vec<[f64; 2]>, u8)> {
    use crate::interval::{Interval, Range};
    let (t0, t1) = p.range;
    if !(t0.is_finite() && t1.is_finite() && t1 > t0) {
        return None;
    }
    let var = p.var.as_str();
    let [xn, yn] = [f.1[0].as_str(), f.1[1].as_str()];
    let h = f.0.substitute(&|v: &str| {
        if v == xn {
            Some(p.comps[0].clone())
        } else if v == yn {
            Some(p.comps[1].clone())
        } else {
            None
        }
    });
    let c1 = |e: &Expr| Program::compile_with(e, &[var], params).ok();
    let (hp, xp, yp) = (c1(&h)?, c1(&p.comps[0])?, c1(&p.comps[1])?);
    let dhp = crate::diff::diff(&h, var).ok().and_then(|e| c1(&e));
    let fscale = grid_scale(&Program::compile_with(&f.0, &[xn, yn], params).ok()?, rbox);
    let n = CROSS_STEPS;
    let step = (t1 - t0) / n as f64;
    let ts: Vec<f64> = (0..=n).map(|i| if i == n { t1 } else { t0 + step * i as f64 }).collect();
    let (hv, xs, ys) = (eval1(&hp, &ts), eval1(&xp, &ts), eval1(&yp, &ts));
    let inside: Vec<bool> = (0..=n).map(|i| hv[i].is_finite() && in_box(xs[i], ys[i], rbox)).collect();
    let tol = OVERLAP_TOL * fscale;
    let marked: Vec<bool> = (0..=n).map(|i| inside[i] && hv[i].abs() <= tol).collect();
    let (banned, overlap) = overlap_runs(&marked, &inside, &xs, &ys, OVERLAP_LEN * w);
    let accept = 1e-8 * fscale;
    let mut roots: Vec<f64> = Vec::new();
    for i in 0..=n {
        if banned[i] || !hv[i].is_finite() {
            continue;
        }
        if hv[i] == 0.0 {
            roots.push(ts[i]);
            continue;
        }
        if i < n && !banned[i + 1] && hv[i + 1].is_finite() && hv[i + 1] != 0.0 && hv[i].signum() != hv[i + 1].signum() {
            let t = bisect(&hp, dhp.as_ref(), ts[i], ts[i + 1], hv[i]);
            // 極（y = 1/x と y = 0）・跳び（floor）の符号の変わり目は、詰めても |h| が小さくならないので捨てる
            if at1(&hp, t).abs() <= accept {
                roots.push(t);
            }
        }
    }
    // 符号の変わらない接点（y = cos x と y = 1 の (0, 1)）
    for i in 1..n {
        if banned[i - 1] || banned[i] || banned[i + 1] {
            continue;
        }
        let (a, b, c) = (hv[i - 1], hv[i], hv[i + 1]);
        if !(a.is_finite() && b.is_finite() && c.is_finite()) || b == 0.0 || a.signum() != b.signum() || c.signum() != b.signum() {
            continue;
        }
        if !(b.abs() < a.abs() && b.abs() <= c.abs()) {
            continue;
        }
        // 3 つの標本の 2 次式の底の値（標本の間隔を 1 として）。底が 0 から遠い（|h| が 0 に届かない谷）なら調べない
        let (curv, slope) = (a - 2.0 * b + c, (c - a) / 2.0);
        let bottom = if curv != 0.0 { b - slope * slope / (2.0 * curv) } else { b };
        if bottom.signum() == b.signum() && bottom.abs() > 0.25 * b.abs() {
            continue;
        }
        let (mut lo, mut hi) = (ts[i - 1], ts[i + 1]);
        for _ in 0..60 {
            let (u, v) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
            let (fu, fv) = (at1(&hp, u).abs(), at1(&hp, v).abs());
            if !(fu.is_finite() && fv.is_finite()) {
                break;
            }
            if fu > fv {
                lo = u;
            } else {
                hi = v;
            }
        }
        let t = 0.5 * (lo + hi);
        let v = at1(&hp, t);
        let d = 1e-6 * step;
        let ok = match hp.eval_interval(&[Interval::new(t - d, t + d)]) {
            Range::Known(iv) => iv.lo <= 0.0 && 0.0 <= iv.hi,
            Range::Unknown => v.abs() <= 1e-9 * fscale,
        };
        if ok && v.abs() <= accept {
            roots.push(t);
        }
    }
    let pts = roots.into_iter().map(|t| [at1(&xp, t), at1(&yp, t)]).filter(|q| q[0].is_finite() && q[1].is_finite()).collect();
    Some((pts, overlap))
}

/// 陰関数どうしの交点と重なり。`a` の折れ線（[`crate::mesh::implicit_curve_2d`]）の頂点を $F_A = 0$ へ寄せてから $F_B$ を計算し、
/// 符号の変わり目を $(F_A, F_B) = \mathbf 0$ のニュートン法（記号微分のヤコビ行列）で詰める。接する点は [`crate::system::tangent_points`]。
/// 重なりは、$|F_B|$ が許し以下の頂点どうしの線分の長さの和が R の幅の 1 % 以上のとき（陰関数の折れ線は線分がばらばらなので、
/// 続きでなく長さの和で見る）。重なりのときは、許し以下の頂点の 2 マス以内の点を捨てる
fn implicit_pair(fa: &(Expr, [String; 2]), fb: &(Expr, [String; 2]), params: &Params, rbox: [f64; 4], w: f64) -> Option<(Vec<[f64; 2]>, u8)> {
    let names = [fa.1[0].as_str(), fa.1[1].as_str()];
    let fbe = rename(fb, &fa.1);
    let d = |e: &Expr, v: &str| crate::diff::diff(e, v).ok();
    let c2 = |e: &Expr| Program::compile_with(e, &names, params).ok();
    let (fap, fbp) = (c2(&fa.0)?, c2(&fbe)?);
    let (fax, fay) = (c2(&d(&fa.0, names[0])?)?, c2(&d(&fa.0, names[1])?)?);
    let (fbx, fby) = (c2(&d(&fbe, names[0])?)?, c2(&d(&fbe, names[1])?)?);
    let [x0, x1, y0, y1] = rbox;
    let (bw, bh) = (x1 - x0, y1 - y0);
    if !(bw > 0.0 && bh > 0.0) {
        return None;
    }
    const N: usize = 160;
    let cell = bw.min(bh) / N as f64;
    let curve = crate::mesh::implicit_curve_2d(&fap, crate::mesh::Domain { lo: [x0, y0, -1.0], hi: [x1, y1, 1.0] }, N);
    let (mut vx, mut vy) = (Vec::new(), Vec::new());
    let mut segs: Vec<(usize, usize)> = Vec::new();
    let mut prev: Option<usize> = None;
    for q in curve.positions.chunks_exact(3) {
        if q[0].is_finite() && q[1].is_finite() {
            vx.push(crate::origin::abs64(q[0], 0));
            vy.push(crate::origin::abs64(q[1], 1));
            let k = vx.len() - 1;
            if let Some(p) = prev {
                segs.push((p, k));
            }
            prev = Some(k);
        } else {
            prev = None;
        }
    }
    if segs.is_empty() {
        return Some((Vec::new(), 0));
    }
    // 頂点は f32 に丸めてあり、曲線から少し離れている（重なりの |F_B| が許しより大きくなる）ので、F_A = 0 へ寄せる（勾配の向きのニュートン法 3 回）
    for _ in 0..3 {
        let (f, gx, gy) = (eval2(&fap, &vx, &vy), eval2(&fax, &vx, &vy), eval2(&fay, &vx, &vy));
        for i in 0..vx.len() {
            let n2 = gx[i] * gx[i] + gy[i] * gy[i];
            if !(f[i].is_finite() && n2 > 0.0 && n2.is_finite()) {
                continue;
            }
            let (mut dx, mut dy) = (f[i] * gx[i] / n2, f[i] * gy[i] / n2);
            let len = dx.hypot(dy);
            if len > cell {
                (dx, dy) = (dx * cell / len, dy * cell / len);
            }
            vx[i] -= dx;
            vy[i] -= dy;
        }
    }
    let g = eval2(&fbp, &vx, &vy);
    let (scale_a, scale_b) = (grid_scale(&fap, rbox), grid_scale(&fbp, rbox));
    let tol = OVERLAP_TOL * scale_b;
    let marked: Vec<bool> = g.iter().map(|v| v.is_finite() && v.abs() <= tol).collect();
    let (mut olen, mut all) = (0.0, true);
    for &(a, b) in &segs {
        if marked[a] && marked[b] {
            olen += (vx[b] - vx[a]).hypot(vy[b] - vy[a]);
        } else {
            all = false;
        }
    }
    let overlap: u8 = if olen >= OVERLAP_LEN * w { if all { 2 } else { 1 } } else { 0 };
    // 重なりの近く（許し以下の頂点の 2 マス以内）
    let reach = 2.0 * cell;
    let key = |x: f64, y: f64| ((x / reach).floor() as i64, (y / reach).floor() as i64);
    let mut near: std::collections::HashSet<(i64, i64)> = Default::default();
    if overlap != 0 {
        for i in 0..vx.len() {
            if marked[i] {
                let (kx, ky) = key(vx[i], vy[i]);
                for dx in -1..=1 {
                    for dy in -1..=1 {
                        near.insert((kx + dx, ky + dy));
                    }
                }
            }
        }
    }
    let banned = |x: f64, y: f64| overlap != 0 && near.contains(&key(x, y));
    let mut seeds: Vec<[f64; 2]> = Vec::new();
    for &(a, b) in &segs {
        let (ga, gb) = (g[a], g[b]);
        if !(ga.is_finite() && gb.is_finite()) {
            continue;
        }
        if ga == 0.0 {
            seeds.push([vx[a], vy[a]]);
        } else if gb != 0.0 && ga.signum() != gb.signum() {
            let s = ga / (ga - gb);
            seeds.push([vx[a] + s * (vx[b] - vx[a]), vy[a] + s * (vy[b] - vy[a])]);
        }
    }
    seeds.retain(|p| !banned(p[0], p[1]));
    let mut out: Vec<[f64; 2]> = newton_pair(&[&fap, &fax, &fay], &[&fbp, &fbx, &fby], &seeds, cell, w, scale_a, scale_b).into_iter().flatten().collect();
    // 符号の変わらない接点（system::tangent_points は縦の座標つきの 3 変数の式で計算する）
    let names3 = [names[0], names[1], "\u{1}縦"];
    if let (Ok(fa3), Ok(fb3)) = (Program::compile_with(&fa.0, &names3, params), Program::compile_with(&fbe, &names3, params)) {
        let pts3: Vec<[f64; 3]> = (0..vx.len()).map(|i| [vx[i], vy[i], 0.0]).collect();
        for q in crate::system::tangent_points(&fa3, &fb3, &pts3, &g, [bw / N as f64, bh / N as f64]) {
            if !banned(q[0], q[1]) {
                out.push([q[0], q[1]]);
            }
        }
    }
    out.retain(|p| !banned(p[0], p[1]));
    Some((out, overlap))
}

/// (F_A, F_B) = 0 のニュートン法（全部の種をまとめて）。`a`・`b` は [F, F_x, F_y]。1 歩は 1 マスまで、種から 4 マスより遠くへ行った点・
/// 収束しない点・|F| が小さくならない点は None
fn newton_pair(a: &[&Program; 3], b: &[&Program; 3], seeds: &[[f64; 2]], cell: f64, size: f64, scale_a: f64, scale_b: f64) -> Vec<Option<[f64; 2]>> {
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
        let v: Vec<Vec<f64>> = a.iter().chain(b.iter()).map(|p| eval2(p, &xs, &ys)).collect();
        for (j, &i) in active.iter().enumerate() {
            let [f, fx, fy, g, gx, gy] = [v[0][j], v[1][j], v[2][j], v[3][j], v[4][j], v[5][j]];
            if ![f, fx, fy, g, gx, gy].iter().all(|t| t.is_finite()) {
                alive[i] = false;
                continue;
            }
            // (JᵀJ + μI) d = Jᵀ G（接する所でも進めるように、ごく小さい μ）
            let (a11, a12, a22) = (fx * fx + gx * gx, fx * fy + gx * gy, fy * fy + gy * gy);
            let mu = 1e-14 * (a11 + a22) + 1e-300;
            let (b1, b2) = (fx * f + gx * g, fy * f + gy * g);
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
    let xs: Vec<f64> = cur.iter().map(|p| p[0]).collect();
    let ys: Vec<f64> = cur.iter().map(|p| p[1]).collect();
    let (fv, gv) = (eval2(a[0], &xs, &ys), eval2(b[0], &xs, &ys));
    (0..n).map(|i| (alive[i] && done[i] && fv[i].abs() <= 1e-9 * scale_a && gv[i].abs() <= 1e-9 * scale_b).then_some(cur[i])).collect()
}

/// 媒介変数の曲線の標本（`CROSS_STEPS` 等分）と、成分・導関数の式
struct Sampled {
    ts: Vec<f64>,
    xs: Vec<f64>,
    ys: Vec<f64>,
    /// [x, y, x′, y′]
    progs: [Program; 4],
}

fn sample(p: &ParamCurve, params: &Params) -> Option<Sampled> {
    let (t0, t1) = p.range;
    if !(t0.is_finite() && t1.is_finite() && t1 > t0) {
        return None;
    }
    let var = p.var.as_str();
    let c = |e: &Expr| Program::compile_with(e, &[var], params).ok();
    let d = |e: &Expr| crate::diff::diff(e, var).ok();
    let progs = [c(&p.comps[0])?, c(&p.comps[1])?, c(&d(&p.comps[0])?)?, c(&d(&p.comps[1])?)?];
    let n = CROSS_STEPS;
    let ts: Vec<f64> = (0..=n).map(|i| if i == n { t1 } else { t0 + (t1 - t0) * i as f64 / n as f64 }).collect();
    let (xs, ys) = (eval1(&progs[0], &ts), eval1(&progs[1], &ts));
    Some(Sampled { ts, xs, ys, progs })
}

/// 媒介変数どうしの交点と重なり。重なりは `a` の標本から `b` の曲線までの距離（近い線分から $\gamma_B(s)$ のガウス・ニュートン法で寄せる）が
/// R の幅の $10^{-10}$ 以下の標本の続き。交点は折れ線どうしの交わりを種に $\gamma_A(s) = \gamma_B(t)$ のニュートン法（[`self_crossings`] と同じ）
fn param_pair(pa: &ParamCurve, pb: &ParamCurve, params: &Params, rbox: [f64; 4], w: f64) -> Option<(Vec<[f64; 2]>, u8)> {
    let (a, b) = (sample(pa, params)?, sample(pb, params)?);
    let n = a.ts.len() - 1;
    let cs = w / 64.0;
    let key = |x: f64, y: f64| ((x / cs).floor() as i64, (y / cs).floor() as i64);
    let seg_ok = |s: &Sampled, i: usize| s.xs[i].is_finite() && s.ys[i].is_finite() && s.xs[i + 1].is_finite() && s.ys[i + 1].is_finite();
    // b の線分を格子のマスに分ける（R の外の線分・飛んだ線分は除く）
    let cells_of = |s: &Sampled, i: usize| -> Option<((i64, i64), (i64, i64))> {
        let (lx, hx) = (s.xs[i].min(s.xs[i + 1]), s.xs[i].max(s.xs[i + 1]));
        let (ly, hy) = (s.ys[i].min(s.ys[i + 1]), s.ys[i].max(s.ys[i + 1]));
        if hx < rbox[0] - cs || lx > rbox[1] + cs || hy < rbox[2] - cs || ly > rbox[3] + cs {
            return None;
        }
        let (lo, hi) = (key(lx, ly), key(hx, hy));
        ((hi.0 - lo.0 + 1) * (hi.1 - lo.1 + 1) <= 64).then_some((lo, hi))
    };
    let mut cells: crate::adaptive::HashMap<(i64, i64), Vec<usize>> = Default::default();
    for j in 0..b.ts.len() - 1 {
        if !seg_ok(&b, j) {
            continue;
        }
        if let Some((lo, hi)) = cells_of(&b, j) {
            for cx in lo.0..=hi.0 {
                for cy in lo.1..=hi.1 {
                    cells.entry((cx, cy)).or_default().push(j);
                }
            }
        }
    }
    let at = |p: &Program, t: f64| at1(p, t);
    // a の標本から b までの距離
    let inside: Vec<bool> = (0..=n).map(|i| a.xs[i].is_finite() && a.ys[i].is_finite() && in_box(a.xs[i], a.ys[i], rbox)).collect();
    let mut marked = vec![false; n + 1];
    for i in 0..=n {
        if !inside[i] {
            continue;
        }
        let (px, py) = (a.xs[i], a.ys[i]);
        let Some(list) = cells.get(&key(px, py)) else { continue };
        // 一番近い線分の上の点の t
        let mut best: Option<(f64, f64)> = None;
        for &j in list {
            let (ax, ay, bx, by) = (b.xs[j], b.ys[j], b.xs[j + 1], b.ys[j + 1]);
            let l2 = (bx - ax).powi(2) + (by - ay).powi(2);
            let u = if l2 > 0.0 { (((px - ax) * (bx - ax) + (py - ay) * (by - ay)) / l2).clamp(0.0, 1.0) } else { 0.0 };
            let dist = (ax + u * (bx - ax) - px).hypot(ay + u * (by - ay) - py);
            if best.is_none_or(|(d, _)| dist < d) {
                best = Some((dist, b.ts[j] + u * (b.ts[j + 1] - b.ts[j])));
            }
        }
        let Some((_, mut s)) = best else { continue };
        for _ in 0..4 {
            let (ex, ey) = (at(&b.progs[0], s) - px, at(&b.progs[1], s) - py);
            let (dx, dy) = (at(&b.progs[2], s), at(&b.progs[3], s));
            let d2 = dx * dx + dy * dy;
            if !(d2 > 0.0 && d2.is_finite()) {
                break;
            }
            s = (s - (ex * dx + ey * dy) / d2).clamp(pb.range.0, pb.range.1);
        }
        let dist = (at(&b.progs[0], s) - px).hypot(at(&b.progs[1], s) - py);
        marked[i] = dist <= OVERLAP_DIST * w;
    }
    let (banned, overlap) = overlap_runs(&marked, &inside, &a.xs, &a.ys, OVERLAP_LEN * w);
    // 折れ線どうしの交わり
    let mut seeds: Vec<(f64, f64)> = Vec::new();
    let mut seen: std::collections::HashSet<(usize, usize)> = Default::default();
    for i in 0..n {
        if banned[i] || banned[i + 1] || !seg_ok(&a, i) {
            continue;
        }
        let Some((lo, hi)) = cells_of(&a, i) else { continue };
        for cx in lo.0..=hi.0 {
            for cy in lo.1..=hi.1 {
                let Some(list) = cells.get(&(cx, cy)) else { continue };
                for &j in list {
                    if !seen.insert((i, j)) {
                        continue;
                    }
                    let (p0, p1) = ([a.xs[i], a.ys[i]], [a.xs[i + 1], a.ys[i + 1]]);
                    let (q0, q1) = ([b.xs[j], b.ys[j]], [b.xs[j + 1], b.ys[j + 1]]);
                    let r = [p1[0] - p0[0], p1[1] - p0[1]];
                    let s = [q1[0] - q0[0], q1[1] - q0[1]];
                    let den = r[0] * s[1] - r[1] * s[0];
                    if den == 0.0 {
                        continue;
                    }
                    let wv = [q0[0] - p0[0], q0[1] - p0[1]];
                    let u = (wv[0] * s[1] - wv[1] * s[0]) / den;
                    let v = (wv[0] * r[1] - wv[1] * r[0]) / den;
                    if (0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v) {
                        seeds.push((a.ts[i] + u * (a.ts[i + 1] - a.ts[i]), b.ts[j] + v * (b.ts[j + 1] - b.ts[j])));
                    }
                }
            }
        }
    }
    let (pa_len, pb_len) = (pa.range.1 - pa.range.0, pb.range.1 - pb.range.0);
    let mut out = Vec::new();
    for (mut s, mut t) in seeds {
        let mut good = false;
        for _ in 0..12 {
            let (gx, gy) = (at(&a.progs[0], s) - at(&b.progs[0], t), at(&a.progs[1], s) - at(&b.progs[1], t));
            let [m11, m21, m12, m22] = [at(&a.progs[2], s), at(&a.progs[3], s), -at(&b.progs[2], t), -at(&b.progs[3], t)];
            let det = m11 * m22 - m12 * m21;
            if !(det.is_finite() && det != 0.0 && gx.is_finite() && gy.is_finite()) {
                break;
            }
            let (ds, dt) = ((m22 * gx - m12 * gy) / det, (m11 * gy - m21 * gx) / det);
            s -= ds;
            t -= dt;
            if ds.abs() <= 1e-14 * pa_len && dt.abs() <= 1e-14 * pb_len {
                good = true;
                break;
            }
        }
        let ina = s >= pa.range.0 - 1e-12 * pa_len && s <= pa.range.1 + 1e-12 * pa_len;
        let inb = t >= pb.range.0 - 1e-12 * pb_len && t <= pb.range.1 + 1e-12 * pb_len;
        if !(good && ina && inb) {
            continue;
        }
        let (x, y) = (at(&a.progs[0], s), at(&a.progs[1], s));
        if (x - at(&b.progs[0], t)).hypot(y - at(&b.progs[1], t)) <= 1e-9 * w {
            out.push([x, y]);
        }
    }
    Some((out, overlap))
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
