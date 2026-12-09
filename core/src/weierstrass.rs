//! ワイエルシュトラス・エンネパーの表現（文書 4 `docs/plan-visual-extras.md` の J0）。
//!
//! 極小曲面（石けん膜のように、どこでも平均曲率 $H = 0$ の曲面）は、2 つの複素関数 $f, g$ から
//! $$\mathbf x(z) = \operatorname{Re}\int_{z_0}^{z}\varphi\,d\zeta,\qquad \varphi = \left(\tfrac12 f\,(1 - g^2),\ \tfrac{i}{2} f\,(1 + g^2),\ f g\right)$$
//! で作れる（$g$ は法線の向きの立体射影）。$f = 1, g = z$ でエンネパー、$f = 1/z^2, g = z$ でカテノイド、$f = i/z^2, g = z$ でヘリコイド。
//!
//! $z = z(u, v)$ は長方形 $u + iv$ か、極 $u e^{iv}$（⚙）。格子の真ん中を基準にして、$u$ 方向に 1 行、その行の各点から $v$ 方向に各列、
//! 1 升ずつ 5 点のガウス・ルジャンドルで $\int\varphi\,dz$ を足していく。被積分関数が有限でない所から先は穴にする。

use crate::eval::{Params, Program};
use crate::mesh::NdShape;
use crate::parser::{BinOp, Expr};
use num_complex::Complex64 as C;

/// 命令列の変数の名前（利用者の媒介変数 u, v と同じ。範囲の欄も u, v）
pub const VARS: [&str; 2] = ["u", "v"];

/// 作った表現。命令列の変数は (u, v)。値は複素数のまま
#[derive(Clone)]
pub struct Weierstrass {
    /// $\varphi$ の 3 成分（$z$ に $z(u, v)$ を入れたもの）
    pub phi: [Program; 3],
    /// $\varphi' = d\varphi/dz$ の 3 成分（曲率の色分けに使う）
    pub dphi: [Program; 3],
    /// 極の格子 $z = u e^{iv}$ か（でなければ長方形 $z = u + iv$）
    pub polar: bool,
    /// 説明（「f = 1, g = z」）
    pub label: String,
}

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

fn i() -> Expr {
    Expr::Const(crate::parser::Constant::I)
}

/// $z(u, v)$ の式
fn z_of(polar: bool) -> Expr {
    let (u, v) = (Expr::Var(VARS[0].into()), Expr::Var(VARS[1].into()));
    if polar {
        // u e^{iv}
        bin(BinOp::Mul, u, Expr::Call(crate::functions::Func::Exp, vec![bin(BinOp::Mul, i(), v)]))
    } else {
        bin(BinOp::Add, u, bin(BinOp::Mul, i(), v))
    }
}

/// $z$ の式 $f, g$（展開した後）から表現を作る。`z` 以外の名前はパラメータ
pub fn build(f: &Expr, g: &Expr, params: &Params, polar: bool, label: String) -> Result<Weierstrass, String> {
    let one = Expr::Num(1.0);
    let half = Expr::Num(0.5);
    let g2 = bin(BinOp::Pow, g.clone(), Expr::Num(2.0));
    // φ = (½ f (1 − g²), (i/2) f (1 + g²), f g)
    let phi_z = [
        bin(BinOp::Mul, bin(BinOp::Mul, half.clone(), f.clone()), bin(BinOp::Sub, one.clone(), g2.clone())),
        bin(BinOp::Mul, bin(BinOp::Mul, bin(BinOp::Mul, half, i()), f.clone()), bin(BinOp::Add, one, g2)),
        bin(BinOp::Mul, f.clone(), g.clone()),
    ];
    let z = z_of(polar);
    let put = |e: &Expr| e.substitute(&|name: &str| (name == "z").then(|| z.clone()));
    let compile = |e: &Expr| Program::compile_with(&put(e), &VARS, params);
    let phi = [compile(&phi_z[0])?, compile(&phi_z[1])?, compile(&phi_z[2])?];
    let d = |e: &Expr| crate::diff::diff(e, "z").and_then(|de| compile(&de));
    let dphi = [d(&phi_z[0])?, d(&phi_z[1])?, d(&phi_z[2])?];
    Ok(Weierstrass { phi, dphi, polar, label })
}

/// $z$ の $u, v$ での 1 階・2 階の微分 $(z_u, z_v, z_{uu}, z_{uv}, z_{vv})$
fn z_derivatives(polar: bool, u: f64, v: f64) -> [C; 5] {
    if polar {
        let e = C::from_polar(1.0, v);
        let ie = C::i() * e;
        [e, ie * u, C::new(0.0, 0.0), ie, -e * u]
    } else {
        [C::new(1.0, 0.0), C::i(), C::new(0.0, 0.0), C::new(0.0, 0.0), C::new(0.0, 0.0)]
    }
}

/// 3 成分の命令列を点の列でまとめて計算する（成分ごとの値の列）
fn eval3(progs: &[Program; 3], us: &[f64], vs: &[f64]) -> [Vec<C>; 3] {
    progs.each_ref().map(|p| {
        let mut out = vec![C::new(0.0, 0.0); us.len()];
        p.eval_batch(&[us, vs], &mut out);
        out
    })
}

/// 5 点のガウス・ルジャンドルの点（[−1, 1]）と重み
const GL5: [(f64, f64); 5] = [
    (-0.906_179_845_938_664, 0.236_926_885_056_189_08),
    (-0.538_469_310_105_683_1, 0.478_628_670_499_366_47),
    (0.0, 0.568_888_888_888_888_9),
    (0.538_469_310_105_683_1, 0.478_628_670_499_366_47),
    (0.906_179_845_938_664, 0.236_926_885_056_189_08),
];

/// GL5 の 1・3・5 番目の点 $\{-a, 0, a\}$ だけを使う 3 点の公式の重み（2 次の多項式まで正しい: $w_a = 1/(3a^2)$、$w_0 = 2 - 2w_a$）。
/// 2・4 番目は 0。GL5 との差を升の誤差の目安にする
const Q3: [f64; 5] = {
    let a = 0.906_179_845_938_664;
    let wa = 1.0 / (3.0 * a * a);
    [wa, 0.0, 2.0 - 2.0 * wa, 0.0, wa]
};

/// 作った曲面と、その説明に足すこと
pub struct Made {
    pub shape: NdShape,
    /// 極の格子で $v$ の範囲がちょうど $2\pi$ のとき、$v$ の両端の点の差 $\operatorname{Re}\oint\varphi\,dz$（基準の行で）
    pub period: Option<[f64; 3]>,
    /// 被積分関数が有限でない所があって、そこから先を穴にした
    pub holes: bool,
}

/// 格子（1 辺 n + 1 点）の上で積分して、曲面の点にする。点の並びは媒介変数の曲面と同じ（`k = j (n + 1) + i`、i が u の向き）
pub fn surface(w: &Weierstrass, ur: (f64, f64), vr: (f64, f64), n: usize) -> Made {
    let n = n.max(2);
    let m = n + 1;
    let hu = (ur.1 - ur.0) / n as f64;
    let hv = (vr.1 - vr.0) / n as f64;
    let uu = |i: usize| ur.0 + hu * i as f64;
    let vv = |j: usize| vr.0 + hv * j as f64;
    let c = n / 2;
    // 被積分関数の点: 基準の行（u の升 n 個）と、各列（v の升 n 個 × 列 m 本）。升ごとに 5 点
    let mut us = Vec::with_capacity(5 * (n + n * m));
    let mut vs = Vec::with_capacity(us.capacity());
    for i in 0..n {
        for (t, _) in GL5 {
            us.push(uu(i) + hu * 0.5 * (1.0 + t));
            vs.push(vv(c));
        }
    }
    for i in 0..m {
        for j in 0..n {
            for (t, _) in GL5 {
                us.push(uu(i));
                vs.push(vv(j) + hv * 0.5 * (1.0 + t));
            }
        }
    }
    let phi = eval3(&w.phi, &us, &vs);
    // 升 s（点 5s..5s+5）の ∫ φ dz（向き: u か v が増える向き）。
    // 極が升の中・すぐそばにあると、点がちょうど極に当たらなくても値は大きく間違う。同じ点の 1・3・5 番目だけを使う 3 点の公式
    // （2 次まで正しい）と比べ、差が 1 割を超えたら有限でないのと同じに扱う（極から先は穴にする）
    let cell = |s: usize, along_u: bool| -> Option<[C; 3]> {
        let mut acc = [C::new(0.0, 0.0); 3];
        let mut low = [C::new(0.0, 0.0); 3];
        for (k, (_, wt)) in GL5.iter().enumerate() {
            let p = 5 * s + k;
            let dz = z_derivatives(w.polar, us[p], vs[p]);
            let (dzdt, h) = if along_u { (dz[0], hu) } else { (dz[1], hv) };
            for a in 0..3 {
                let f = phi[a][p] * dzdt * (0.5 * h);
                if !(f.re.is_finite() && f.im.is_finite()) {
                    return None;
                }
                acc[a] += f * *wt;
                low[a] += f * Q3[k];
            }
        }
        let norm = |x: &[C; 3]| x.iter().map(|c| c.norm_sqr()).sum::<f64>().sqrt();
        let diff = [acc[0] - low[0], acc[1] - low[1], acc[2] - low[2]];
        (norm(&diff) <= 0.1 * norm(&acc)).then_some(acc)
    };
    let nan = [C::new(f64::NAN, f64::NAN); 3];
    let mut holes = false;
    // 基準の行: node_row[i] は (u_i, v_c) の値
    let mut row = vec![nan; m];
    row[c] = [C::new(0.0, 0.0); 3];
    for i in c..n {
        let next = match (row[i][0].re.is_finite(), cell(i, true)) {
            (true, Some(d)) => [row[i][0] + d[0], row[i][1] + d[1], row[i][2] + d[2]],
            _ => {
                holes = true;
                nan
            }
        };
        row[i + 1] = next;
    }
    for i in (0..c).rev() {
        row[i] = match (row[i + 1][0].re.is_finite(), cell(i, true)) {
            (true, Some(d)) => [row[i + 1][0] - d[0], row[i + 1][1] - d[1], row[i + 1][2] - d[2]],
            _ => {
                holes = true;
                nan
            }
        };
    }
    // 各列: node[i][j]。列 i の升 j は、点の並びで n + i n + j 番目
    let mut node = vec![nan; m * m];
    for i in 0..m {
        let col = |j: usize| n + i * n + j;
        node[c * m + i] = row[i];
        for j in c..n {
            let prev = node[j * m + i];
            node[(j + 1) * m + i] = match (prev[0].re.is_finite(), cell(col(j), false)) {
                (true, Some(d)) => [prev[0] + d[0], prev[1] + d[1], prev[2] + d[2]],
                _ => {
                    holes = true;
                    nan
                }
            };
        }
        for j in (0..c).rev() {
            let prev = node[(j + 1) * m + i];
            node[j * m + i] = match (prev[0].re.is_finite(), cell(col(j), false)) {
                (true, Some(d)) => [prev[0] - d[0], prev[1] - d[1], prev[2] - d[2]],
                _ => {
                    holes = true;
                    nan
                }
            };
        }
    }
    let mut points = Vec::with_capacity(3 * m * m);
    let mut grid = Vec::with_capacity(2 * m * m);
    for j in 0..m {
        for i in 0..m {
            let p = node[j * m + i];
            points.extend(p.iter().map(|z| if z.re.is_finite() { z.re } else { f64::NAN }));
            grid.extend_from_slice(&[(uu(i) - ur.0) as f32, (vv(j) - vr.0) as f32]);
        }
    }
    let period = (w.polar && ((vr.1 - vr.0) - std::f64::consts::TAU).abs() < 1e-9).then(|| {
        let (a, b) = (node[c], node[n * m + c]);
        [b[0].re - a[0].re, b[1].re - a[1].re, b[2].re - a[2].re]
    });
    let shape = NdShape { dims: 3, points, grid: Some((m, grid)), solid: false, complex: Vec::new(), tris: None, keep_full: false, keep_far: false, apparent: None };
    Made { shape, period, holes }
}

/// 点ごとの (u, v) での曲率（N2 の色分け）。$\mathbf x_u = \operatorname{Re}(\varphi z_u)$、
/// $\mathbf x_{uu} = \operatorname{Re}(\varphi' z_u^2 + \varphi z_{uu})$ などを作り、第 1・第 2 基本形式の式に渡す
pub fn curvature(w: &Weierstrass, uv: &[[f64; 2]], which: crate::curvature::Which) -> Vec<f64> {
    let us: Vec<f64> = uv.iter().map(|p| p[0]).collect();
    let vs: Vec<f64> = uv.iter().map(|p| p[1]).collect();
    let phi = eval3(&w.phi, &us, &vs);
    let dphi = eval3(&w.dphi, &us, &vs);
    (0..uv.len())
        .map(|k| {
            let [zu, zv, zuu, zuv, zvv] = z_derivatives(w.polar, us[k], vs[k]);
            let re = |f: &dyn Fn(usize) -> C| [0, 1, 2].map(|a| f(a).re);
            let ru = re(&|a| phi[a][k] * zu);
            let rv = re(&|a| phi[a][k] * zv);
            let ruu = re(&|a| dphi[a][k] * zu * zu + phi[a][k] * zuu);
            let ruv = re(&|a| dphi[a][k] * zu * zv + phi[a][k] * zuv);
            let rvv = re(&|a| dphi[a][k] * zv * zv + phi[a][k] * zvv);
            crate::curvature::from_derivatives(ru, rv, ruu, ruv, rvv, which)
        })
        .collect()
}

/// 点ごとの (u, v) での第 1 基本形式 $(E, F, G)$。$\mathbf x_u = \operatorname{Re}(\varphi z_u)$、$\mathbf x_v = \operatorname{Re}(\varphi z_v)$。
/// 同伴族（$f$ に $e^{i\alpha}$ を掛けたもの）は長さを変えずに曲がるので、$\alpha$ によらず同じ値になる
pub fn metric(w: &Weierstrass, uv: &[[f64; 2]]) -> Vec<[f64; 3]> {
    let us: Vec<f64> = uv.iter().map(|p| p[0]).collect();
    let vs: Vec<f64> = uv.iter().map(|p| p[1]).collect();
    let phi = eval3(&w.phi, &us, &vs);
    (0..uv.len())
        .map(|k| {
            let [zu, zv, ..] = z_derivatives(w.polar, us[k], vs[k]);
            let xu = [0, 1, 2].map(|a| (phi[a][k] * zu).re);
            let xv = [0, 1, 2].map(|a| (phi[a][k] * zv).re);
            let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
            [dot(xu, xu), dot(xu, xv), dot(xv, xv)]
        })
        .collect()
}
