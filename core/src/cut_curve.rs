//! 範囲つきの陽関数の曲線 `y=C(x), 0≤x<1` の折れ線（2D）。範囲の無い `y=C(x)` と同じ細かさで曲線を追い、条件で切る。
//!
//! 条件つきの行の式は連立方程式（$y-C(x)=0$ と不等式）として届く。陰関数の格子で追うと、マスより細かい段（カントール関数の途中の段など）が
//! つぶれるので、元の式が陽関数なら、ここで描く。
//!
//! - 動く座標だけの条件（$0\le x<1$）は、境目の値そのものを曲線の区切りにする。端の高さは中の側から近づけた値なので、境目で跳ぶ関数でも、
//!   外の値へ向かう線が付かない
//! - ほかの条件（$y>0$・$x+y<1$）は、できた折れ線を切り取る

use crate::eval::Program;
use crate::holes::{curve_samples, Break};
use crate::mesh::{self, Domain, Mesh};
use crate::system;

/// 境目を探す刻みの数（条件 1 本ごと）
const STEPS: usize = 400;
/// 端の高さを測る点の、境目からの距離（表示範囲の幅に対する比）
const BESIDE: f64 = 1e-10;

/// 条件（$g\le0$、`strict` なら $g<0$）
pub(crate) struct Cuts<'a> {
    pub cuts: &'a [Program],
    pub strict: &'a [bool],
}

impl Cuts<'_> {
    fn strict(&self, i: usize) -> bool {
        self.strict.get(i) == Some(&true)
    }

    /// 動く座標 `free` だけの条件か
    fn along(g: &Program, free: usize) -> bool {
        (0..3).all(|k| k == free || !g.uses_var_index(k))
    }

    /// 動く座標の 1 次の条件だけか（表示範囲の両端・真ん中・ほかの 1 点の値が、1 つの直線に乗る）
    pub(crate) fn straight(&self, axis: usize, dom: Domain) -> bool {
        let free = usize::from(axis == 0);
        let (lo, hi) = (dom.lo[free], dom.hi[free]);
        self.cuts.iter().all(|g| {
            let v = [0.0, 0.5, 0.3, 1.0].map(|t| at(g, free, lo + (hi - lo) * t));
            let line = |t: f64| v[0] + (v[3] - v[0]) * t;
            let size = v[0].abs().max(v[3].abs());
            Cuts::along(g, free) && !g.may_crease() && (v[1] - line(0.5)).abs() <= 1e-12 * size && (v[2] - line(0.3)).abs() <= 1e-12 * size
        })
    }
}

fn at(g: &Program, free: usize, x: f64) -> f64 {
    let mut p = [0.0; 3];
    p[free] = x;
    system::values_of(g)(&[p])[0]
}

/// 条件の境目（動く座標だけの条件の、中と外が入れ替わる所）
fn borders(c: &Cuts, free: usize, (lo, hi): (f64, f64)) -> Vec<f64> {
    let mut out: Vec<f64> = Vec::new();
    for g in c.cuts.iter().filter(|g| Cuts::along(g, free)) {
        let inside = |x: f64| at(g, free, x) <= 0.0;
        let xs: Vec<f64> = (0..=STEPS).map(|k| lo + (hi - lo) * k as f64 / STEPS as f64).collect();
        let points: Vec<[f64; 3]> = xs.iter().map(|&x| std::array::from_fn(|k| if k == free { x } else { 0.0 })).collect();
        let values = system::values_of(g)(&points);
        for k in 0..STEPS {
            if (values[k] <= 0.0) == (values[k + 1] <= 0.0) {
                continue;
            }
            let (mut a, mut b) = (xs[k], xs[k + 1]);
            let left = inside(a);
            loop {
                let m = a + (b - a) / 2.0;
                if m <= a || m >= b {
                    break;
                }
                if inside(m) == left { a = m } else { b = m }
            }
            // 境目の値そのもの（g = 0 の側）
            let x = if at(g, free, a).abs() <= at(g, free, b).abs() { a } else { b };
            out.push(x);
        }
    }
    out.sort_by(f64::total_cmp);
    out.dedup();
    out
}

/// 線の端に重なる 1 点を捨てる（定義域の端の値。線の端がもうその点を描いている）
fn drop_covered(positions: &mut Vec<f32>, near: f64) {
    let points: Vec<&[f32]> = positions.chunks_exact(3).collect();
    let runs: Vec<&[&[f32]]> = points.split(|p| p.iter().any(|v| v.is_nan())).filter(|r| !r.is_empty()).collect();
    let single = |r: &[&[f32]]| r.iter().all(|p| *p == r[0]);
    let same = |a: &[f32], b: &[f32]| a.iter().zip(b).all(|(x, y)| f64::from(x - y).abs() <= near);
    let ends: Vec<&[f32]> = runs.iter().filter(|r| !single(r)).flat_map(|r| [r[0], r[r.len() - 1]]).collect();
    let mut out: Vec<f32> = Vec::new();
    for run in runs.iter().filter(|r| !single(r) || !ends.iter().any(|e| same(e, r[0]))) {
        if !out.is_empty() {
            out.extend([f32::NAN; 3]);
        }
        out.extend(run.iter().flat_map(|p| p.iter().copied()));
    }
    *positions = out;
}

/// 切った後に残った、長さが `min` より短い続きを捨てる（長さ 0 の点はそのまま）
pub(crate) fn drop_short(positions: &mut Vec<f32>, min: f64) {
    let mut out: Vec<f32> = Vec::new();
    for run in positions.chunks_exact(3).collect::<Vec<_>>().split(|p| p.iter().any(|v| v.is_nan())).filter(|r| !r.is_empty()) {
        let length: f64 = run.windows(2).map(|w| (0..3).map(|k| f64::from(w[1][k] - w[0][k]).powi(2)).sum::<f64>().sqrt()).sum();
        if length > 0.0 && length < min {
            continue;
        }
        if !out.is_empty() {
            out.extend([f32::NAN; 3]);
        }
        out.extend(run.iter().flat_map(|p| p.iter().copied()));
    }
    *positions = out;
}

/// 範囲つきの陽関数の曲線。`breaks` は範囲の無いときの区切り（跳び・抜けた点）、`more` は切る前の折れ線に足す所（細い山の頂）
pub(crate) fn trace(
    prog: &Program, eq: &Program, axis: usize, c: &Cuts, dom: Domain, tol: f64, res: usize, breaks: Vec<Break>, more: impl FnOnce(&mut Vec<f32>),
) -> Mesh {
    let free = usize::from(axis == 0);
    let (lo, hi) = (dom.lo[free], dom.hi[free]);
    let mut all = breaks;
    let near = |a: f64, b: f64| (a - b).abs() <= 1e-12 * (hi - lo);
    for x in borders(c, free, (lo, hi)).into_iter().filter(|x| *x > lo && *x < hi) {
        if all.iter().any(|b| near(b.x, x)) {
            continue;
        }
        let d = BESIDE * (hi - lo);
        let v = curve_samples(prog, &[x - d, x + d, x]);
        // つながっている側は、境目そのものの値（√x の x = 0 のように、すぐ隣の値が目に見えて離れることがある）
        let side = |y: f64| y.is_finite().then(|| if (y - v[2]).abs() <= 1e-3 * (dom.hi[axis] - dom.lo[axis]) { v[2] } else { y });
        all.push(Break { x, sides: [side(v[0]), side(v[1])], value: None, ends: Some([true; 2]), dot: false });
    }
    all.sort_by(|a, b| a.x.total_cmp(&b.x));
    let mut whole = mesh::explicit_curve_with_holes(prog, axis, dom, tol, &all).0;
    more(&mut whole.positions);
    // 動く座標だけの条件: 区切りの間は、まるごと中か外
    let keep = |run: &[f32]| {
        let xs: Vec<f64> = run.chunks_exact(3).map(|p| crate::origin::abs3(p)[free]).collect();
        let (a, b) = (xs[0], xs[xs.len() - 1]);
        let point = a == b;
        let mut x = a + (b - a) / 2.0;
        if point {
            // 1 点だけの値: 32 ビットに丸める前の位置で
            x = all.iter().map(|b| b.x).min_by(|p, q| (p - x).abs().total_cmp(&(q - x).abs())).filter(|p| (p - x).abs() <= 1e-6 * (hi - lo)).unwrap_or(x);
        }
        c.cuts.iter().enumerate().filter(|(_, g)| Cuts::along(g, free)).all(|(i, g)| {
            let v = at(g, free, x);
            if c.strict(i) { v < 0.0 } else { v <= 0.0 }
        })
    };
    let mut cut: Vec<f32> = Vec::new();
    for run in whole.positions.chunks_exact(3).collect::<Vec<_>>().split(|p| p.iter().any(|v| v.is_nan())) {
        let run: Vec<f32> = run.iter().flat_map(|p| p.iter().copied()).collect();
        if !run.is_empty() && keep(&run) {
            if !cut.is_empty() {
                cut.extend([f32::NAN; 3]);
            }
            cut.extend(run);
        }
    }
    for (i, g) in c.cuts.iter().enumerate().filter(|(_, g)| !Cuts::along(g, free)) {
        let mut value = system::values_on_curve(eq, g, c.strict(i), dom, res);
        system::clip_segments(&mut cut, &mut value, 12);
    }
    drop_covered(&mut cut, 1e-6 * (hi - lo));
    Mesh { positions: cut, ..Default::default() }
}
