//! 座標系の座標面のゆがみ（文書 10 の SL13・D21・D24・D25。2.8）。
//!
//! 座標面 $q_k = c$ の上の点は $\mathbf T(u, v, c)$（$(u, v)$ は画面の横・奥に置いた座標の値）。2D の図は座標の値そのままなので、
//! 長さ・角度・面積は一般に本当の値ではない。ここでは第 1 基本量 $E = \lVert\mathbf T_u\rVert^2$・$F = \mathbf T_u\cdot\mathbf T_v$・
//! $G = \lVert\mathbf T_v\rVert^2$ を作る範囲の 17 × 17 の点で求め、どの量が正しいか・継ぎ目と極・面のつぶれ・$c$ が面からの距離かを決める（[`surface_info`]）。
//! 隅の小さな 3D の図の曲面は、$c$ の範囲を 16 等分した 17 枚 × 33 × 33 点の $\mathbf T$（[`surface_layers`]）。
//!
//! 偏微分は記号の微分（[`crate::diff::diff`]）の式。微分できない式なら、範囲の幅の $10^{-5}$ の刻みの中心差分にする

use crate::diff;
use crate::equation::SurfaceMap;
use crate::eval::{Params, Program};

/// 座標面 1 枚のゆがみの種類（[`surface_info`]）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SurfaceInfo {
    /// 横・奥の両端の縁が同じ点の列か（継ぎ目。球の φ = 0 と 2π）
    pub seam: [bool; 2],
    /// 横の最小・最大・奥の最小・最大の縁が 1 点につぶれるか（極。球の θ = 0, π）
    pub pole: [bool; 4],
    /// 面全体がつぶれている（球の r = 0）
    pub collapsed: bool,
    /// 長さを保つ倍率 (√E, √G)。E・G が一定で F = 0 のときだけ（円柱 ρ = c は (c, 1)）
    pub isometric: Option<[f64; 2]>,
    /// 角度を保つ（F = 0 かつ各点で E = G）
    pub conformal: bool,
    /// 面積の比を保つ（EG − F² が一定）
    pub equal_area: bool,
    /// c が面からの距離（各点で |det DT| = |T_u × T_v|。T_c の面に垂直な成分の長さが 1）
    pub distance: bool,
}

impl SurfaceInfo {
    /// 画面に渡す形（13 個）: [継ぎ目 横, 奥, 極 横の最小, 最大, 奥の最小, 最大, つぶれ, 長さを保つか, √E, √G, 角度, 面積, 距離]（真偽は 1・0）
    pub fn pack(&self) -> [f64; INFO_LEN] {
        let b = |v: bool| if v { 1.0 } else { 0.0 };
        let [sx, sy] = self.isometric.unwrap_or([f64::NAN; 2]);
        [
            b(self.seam[0]),
            b(self.seam[1]),
            b(self.pole[0]),
            b(self.pole[1]),
            b(self.pole[2]),
            b(self.pole[3]),
            b(self.collapsed),
            b(self.isometric.is_some()),
            sx,
            sy,
            b(self.conformal),
            b(self.equal_area),
            b(self.distance),
        ]
    }
}

/// [`SurfaceInfo::pack`] の数の個数
pub const INFO_LEN: usize = 13;
/// 第 1 基本量を調べる格子の 1 辺の点の数（16 等分）
const GRID: usize = 17;
/// 継ぎ目・極を調べる縁の点の数
const EDGE: usize = 33;
/// 第 1 基本量の比べ方の許し（相対）
const TOL: f64 = 1e-6;
/// 同じ点か・つぶれているかの許し（大きさの比）
const SAME: f64 = 1e-9;
/// 小さな 3D の図の面: c の枚数と、1 枚の 1 辺の点の数
pub const LAYERS: usize = 17;
pub const LAYER_SIDE: usize = 33;

/// 写像 T（画面の横・奥・縦に置いた座標の値 → 3D の表示の座標）と、その偏微分 ∂T_i/∂x_j
pub struct Jacobian {
    t: [Program; 3],
    /// 記号の微分の式（d[3 i + j] = ∂T_i/∂x_j）。微分できなければ None（中心差分）
    d: Option<Vec<Program>>,
    /// 中心差分の刻み（座標ごと。範囲の幅の 10⁻⁵）
    step: [f64; 3],
}

impl std::fmt::Debug for Jacobian {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}|{:?}|{:?}", self.t, self.d, self.step)
    }
}

/// 点の列の T と偏微分（[`Jacobian::eval`]）
pub struct JacValues {
    pub t: [Vec<f64>; 3],
    /// d[3 i + j][点] = ∂T_i/∂x_j
    pub d: Vec<Vec<f64>>,
}

impl JacValues {
    /// 点 k の (T_u, T_v, T_c)
    pub fn columns(&self, k: usize) -> [[f64; 3]; 3] {
        let col = |j: usize| [self.d[j][k], self.d[3 + j][k], self.d[6 + j][k]];
        [col(0), col(1), col(2)]
    }
    pub fn point(&self, k: usize) -> [f64; 3] {
        [self.t[0][k], self.t[1][k], self.t[2][k]]
    }
}

impl Jacobian {
    /// 座標面の写像から作る。`ranges` は (横, 奥, 縦) の範囲（中心差分の刻みに使う）
    pub fn new(map: &SurfaceMap, params: &Params, ranges: [(f64, f64); 3]) -> Result<Jacobian, String> {
        let vars = ["x", "y", "z"];
        let t: Vec<Program> = map.exprs.iter().map(|e| Program::compile_with(e, &vars, params)).collect::<Result<_, _>>()?;
        let t: [Program; 3] = t.try_into().map_err(|_| "内部エラー: 座標系の式が 3 つではありません".to_string())?;
        let mut d = Vec::with_capacity(9);
        for e in &map.exprs {
            for v in vars {
                match diff::diff(e, v).and_then(|de| Program::compile_with(&de, &vars, params)) {
                    Ok(p) => d.push(p),
                    Err(_) => break,
                }
            }
        }
        let step = ranges.map(|(a, b)| {
            let w = (b - a).abs();
            if w.is_finite() && w > 0.0 { 1e-5 * w } else { 1e-5 }
        });
        Ok(Jacobian { t, d: (d.len() == 9).then_some(d), step })
    }

    /// 点の列 (u, v, c) の T と偏微分
    pub fn eval(&self, u: &[f64], v: &[f64], c: &[f64]) -> JacValues {
        let n = u.len();
        let run = |p: &Program, a: &[f64], b: &[f64], e: &[f64]| {
            let mut out = vec![0.0; n];
            p.eval_batch_real(&[a, b, e], &mut out);
            out
        };
        let t = [run(&self.t[0], u, v, c), run(&self.t[1], u, v, c), run(&self.t[2], u, v, c)];
        let d = match &self.d {
            Some(d) => d.iter().map(|p| run(p, u, v, c)).collect(),
            None => {
                // 中心差分（座標 j を ±h ずらす）
                let mut d = vec![Vec::new(); 9];
                for j in 0..3 {
                    let h = self.step[j];
                    let shift = |s: f64| -> [Vec<f64>; 3] {
                        let mut ins = [u.to_vec(), v.to_vec(), c.to_vec()];
                        for x in ins[j].iter_mut() {
                            *x += s;
                        }
                        let [a, b, e] = &ins;
                        [run(&self.t[0], a, b, e), run(&self.t[1], a, b, e), run(&self.t[2], a, b, e)]
                    };
                    let (p, m) = (shift(h), shift(-h));
                    for i in 0..3 {
                        d[3 * i + j] = p[i].iter().zip(&m[i]).map(|(a, b)| (a - b) / (2.0 * h)).collect();
                    }
                }
                d
            }
        };
        JacValues { t, d }
    }
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn norm(a: [f64; 3]) -> f64 {
    dot(a, a).sqrt()
}

/// 面積要素 |T_u × T_v|（`det` なら体積要素 |det DT| = |T_c · (T_u × T_v)|）。点 k の値
pub fn element(j: &JacValues, k: usize, det: bool) -> f64 {
    let [tu, tv, tc] = j.columns(k);
    let n = cross(tu, tv);
    if det { dot(tc, n).abs() } else { norm(n) }
}

/// `lo..hi` を `m` 等分した `m + 1` 点
fn grid(lo: f64, hi: f64, m: usize) -> impl Iterator<Item = f64> {
    (0..=m).map(move |k| if k == m { hi } else { lo + (hi - lo) * k as f64 / m as f64 })
}

/// 座標面「縦 = c」のゆがみの種類。`ranges` は (横, 奥, 縦) の作る範囲
pub fn surface_info(jac: &Jacobian, ranges: [(f64, f64); 3], c: f64) -> SurfaceInfo {
    let [(u0, u1), (v0, v1), _] = ranges;
    let (mut us, mut vs) = (Vec::with_capacity(GRID * GRID), Vec::with_capacity(GRID * GRID));
    for v in grid(v0, v1, GRID - 1) {
        for u in grid(u0, u1, GRID - 1) {
            us.push(u);
            vs.push(v);
        }
    }
    let cs = vec![c; us.len()];
    let jv = jac.eval(&us, &vs, &cs);
    // 縁（横の最小・最大・奥の最小・最大。各 33 点）
    let edge_u: Vec<f64> = grid(u0, u1, EDGE - 1).collect();
    let edge_v: Vec<f64> = grid(v0, v1, EDGE - 1).collect();
    let ce = vec![c; EDGE];
    let pts = |u: &[f64], v: &[f64]| -> Vec<[f64; 3]> {
        let mut out = [vec![0.0; EDGE], vec![0.0; EDGE], vec![0.0; EDGE]];
        for i in 0..3 {
            jac.t[i].eval_batch_real(&[u, v, &ce], &mut out[i]);
        }
        (0..EDGE).map(|k| [out[0][k], out[1][k], out[2][k]]).collect()
    };
    let edges = [
        pts(&vec![u0; EDGE], &edge_v),
        pts(&vec![u1; EDGE], &edge_v),
        pts(&edge_u, &vec![v0; EDGE]),
        pts(&edge_u, &vec![v1; EDGE]),
    ];
    let finite = |p: &[f64; 3]| p.iter().all(|v| v.is_finite());
    // 大きさ L（点の原点からの距離の最大）
    let size = (0..us.len())
        .map(|k| jv.point(k))
        .chain(edges.iter().flatten().copied())
        .filter(finite)
        .map(norm)
        .fold(0.0f64, f64::max);
    let same = |a: &[f64; 3], b: &[f64; 3]| finite(a) && finite(b) && norm([a[0] - b[0], a[1] - b[1], a[2] - b[2]]) <= SAME * size;
    let pole: [bool; 4] = std::array::from_fn(|k| {
        let e = &edges[k];
        e.iter().all(|p| same(p, &e[0]))
    });
    let seam_of = |a: usize, b: usize| edges[a].iter().zip(&edges[b]).all(|(p, q)| same(p, q)) && !(pole[a] && pole[b]);
    let seam = [seam_of(0, 1), seam_of(2, 3)];
    // 第 1 基本量
    let mut e_ = Vec::new();
    let mut f_ = Vec::new();
    let mut g_ = Vec::new();
    let mut cr = Vec::new();
    let mut dt = Vec::new();
    for k in 0..us.len() {
        let [tu, tv, tc] = jv.columns(k);
        if !(tu.iter().chain(&tv).chain(&tc).all(|v| v.is_finite())) {
            continue;
        }
        e_.push(dot(tu, tu));
        f_.push(dot(tu, tv));
        g_.push(dot(tv, tv));
        let n = cross(tu, tv);
        cr.push(norm(n));
        dt.push(dot(tc, n).abs());
    }
    let max = |v: &[f64]| v.iter().fold(0.0f64, |m, x| m.max(x.abs()));
    let min = |v: &[f64]| v.iter().fold(f64::INFINITY, |m, x| m.min(*x));
    let cross_max = max(&cr);
    let collapsed = cr.is_empty() || cross_max <= SAME * size * size;
    if collapsed {
        return SurfaceInfo { seam, pole, collapsed, isometric: None, conformal: false, equal_area: false, distance: dt.iter().zip(&cr).all(|(d, c)| (d - c).abs() <= TOL * d.max(*c) + SAME * size * size) };
    }
    let (emax, gmax) = (max(&e_), max(&g_));
    let f_zero = f_.iter().all(|f| f.abs() <= TOL * (emax * gmax).sqrt());
    let constant = |v: &[f64]| {
        let m = max(v);
        m > 0.0 && m - min(v) <= TOL * m
    };
    let isometric = (f_zero && constant(&e_) && constant(&g_)).then(|| {
        let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
        [mean(&e_).sqrt(), mean(&g_).sqrt()]
    });
    let conformal = f_zero && e_.iter().zip(&g_).all(|(e, g)| (e - g).abs() <= TOL * e.max(*g));
    let area: Vec<f64> = cr.iter().map(|c| c * c).collect();
    let equal_area = constant(&area);
    let distance = dt.iter().zip(&cr).all(|(d, c)| (d - c).abs() <= TOL * d.max(*c) + 1e-12 * cross_max);
    SurfaceInfo { seam, pole, collapsed, isometric, conformal, equal_area, distance }
}

/// 小さな 3D の図の面（D25）: c の範囲を 16 等分した 17 枚 × 33 × 33 点の T（3D の表示の座標。f32 で、枚 → 奥 → 横 の順。計算できない点は NaN）
pub fn surface_layers(jac: &Jacobian, ranges: [(f64, f64); 3]) -> Vec<f32> {
    let [(u0, u1), (v0, v1), (c0, c1)] = ranges;
    let per = LAYER_SIDE * LAYER_SIDE;
    let (mut us, mut vs, mut cs) = (Vec::with_capacity(LAYERS * per), Vec::with_capacity(LAYERS * per), Vec::with_capacity(LAYERS * per));
    for c in grid(c0, c1, LAYERS - 1) {
        for v in grid(v0, v1, LAYER_SIDE - 1) {
            for u in grid(u0, u1, LAYER_SIDE - 1) {
                us.push(u);
                vs.push(v);
                cs.push(c);
            }
        }
    }
    let n = us.len();
    let mut t = [vec![0.0; n], vec![0.0; n], vec![0.0; n]];
    for i in 0..3 {
        jac.t[i].eval_batch_real(&[&us, &vs, &cs], &mut t[i]);
    }
    let mut out = Vec::with_capacity(3 * n);
    for k in 0..n {
        for (a, ti) in t.iter().enumerate() {
            out.push(if ti[k].is_finite() { crate::origin::pos32(ti[k], a) } else { f32::NAN });
        }
    }
    out
}
