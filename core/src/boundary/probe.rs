//! PT1: 近傍（文書 11 `docs/plan-set-boundary.md` の 5 章 PT1）。
//!
//! 点 p が集合 V の内点・境界点・外点のどれか（[`SetScene::locate`]。BD1 の点の判定）と、境界までの距離 $d_\partial$ を求める。
//! 距離は、BD2 の線（実線・破線）と印（白丸・黒丸）までの、選んだ距離（$d_2$・$d_1$・$d_\infty$）での最小（折れ線の線分ごと）。
//! 内点なら $\varepsilon \le d_\partial$ のとき $B(p, \varepsilon) \subset V$、外点なら $B(p, \varepsilon) \cap V = \emptyset$。
//! 距離の種類を替えても、内点・境界点・外点は変わらない（変わるのは距離の数だけ）。

use super::{Outline2d, Place, SetScene, PROBE_NEAR};

type P = [f64; 3];

/// 距離の種類（「点を調べる」の欄。2.9 の `probe` の 3 つ目）
pub const METRIC_EUCLID: u32 = 2;
pub const METRIC_TAXI: u32 = 1;
pub const METRIC_MAX: u32 = 0;

/// 点を調べた結果（PT1）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Probe {
    pub place: Place,
    /// p が V に入るか
    pub member: bool,
    /// 境界（表示範囲の中の線・印）までの距離。境界が無ければ無限大
    pub dist: f64,
}

/// ベクトルの長さ（`metric`: 2 は $d_2$、1 は $d_1$、0 は $d_\infty$。ほかの値は $d_2$）
pub fn norm(v: P, metric: u32) -> f64 {
    match metric {
        METRIC_TAXI => v[0].abs() + v[1].abs() + v[2].abs(),
        METRIC_MAX => v[0].abs().max(v[1].abs()).max(v[2].abs()),
        _ => (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt(),
    }
}

fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// 点 p から線分 ab までの距離。$f(t) = \lVert p - a - t(b - a)\rVert$ は t について凸なので、
/// $d_2$ は射影、$d_1$・$d_\infty$（折れ線の形の関数）は折れ目（成分が 0 になる t・2 つの成分の絶対値が等しくなる t）と端で最小を探す
pub fn segment_distance(p: P, a: P, b: P, metric: u32) -> f64 {
    let d = sub(b, a);
    let u = sub(p, a);
    let at = |t: f64| {
        let t = t.clamp(0.0, 1.0);
        norm([u[0] - t * d[0], u[1] - t * d[1], u[2] - t * d[2]], metric)
    };
    let len2 = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
    if len2 == 0.0 {
        return norm(u, metric);
    }
    if !matches!(metric, METRIC_TAXI | METRIC_MAX) {
        return at((u[0] * d[0] + u[1] * d[1] + u[2] * d[2]) / len2);
    }
    let mut best = at(0.0).min(at(1.0));
    for i in 0..3 {
        if d[i] != 0.0 {
            best = best.min(at(u[i] / d[i]));
        }
        if metric == METRIC_MAX {
            for j in i + 1..3 {
                for s in [1.0, -1.0] {
                    let den = d[i] - s * d[j];
                    if den != 0.0 {
                        best = best.min(at((u[i] - s * u[j]) / den));
                    }
                }
            }
        }
    }
    best
}

/// 点 p から、折れ線（(x, y, z) の並び。NaN の組で区切る）と点（(x, y, z) の並び）までの、いちばん近い距離（無ければ無限大）。
/// 線と点は画面に渡す f32（基準点を引いたもの。文書 3 の K0）、p は元の座標
pub fn distance_to(p: P, lines: &[&[f32]], points: &[&[f32]], metric: u32) -> f64 {
    let mut best = f64::INFINITY;
    let pt = |c: &[f32]| -> Option<P> { c.iter().all(|v| v.is_finite()).then(|| crate::origin::abs3(c)) };
    for buf in lines {
        let mut prev: Option<P> = None;
        for c in buf.chunks_exact(3) {
            let q = pt(c);
            if let (Some(a), Some(b)) = (prev, q) {
                best = best.min(segment_distance(p, a, b, metric));
            }
            prev = q;
        }
    }
    for buf in points {
        for q in buf.chunks_exact(3).filter_map(pt) {
            best = best.min(norm(sub(p, q), metric));
        }
    }
    best
}

/// 2D の集合で点を調べる（`outline` は同じ集合・同じ表示範囲の [`super::outline_2d`]）。`delta` はまわりを調べる半径
/// （BD2 と同じ対角線の 10⁻⁴ 倍）。線・印から対角線の 10⁻⁶ 倍より近い点は、候補の上の点として型で決める
pub fn probe(scene: &SetScene, outline: &Outline2d, p: P, metric: u32, delta: f64) -> Probe {
    let lines: [&[f32]; 2] = [&outline.solid, &outline.dashed];
    let points: [&[f32]; 2] = [&outline.holes, &outline.marks];
    let dist = distance_to(p, &lines, &points, metric);
    let near = distance_to(p, &lines, &points, METRIC_EUCLID);
    let (place, member) = scene.locate(p, delta, near <= PROBE_NEAR * scene.size);
    Probe { place, member, dist }
}

/// 3D の集合で点を調べる（PT1 の 6）。距離は境界の面のメッシュの頂点（`vertices`。(x, y, z) の並び）までの最小（近似）
pub fn probe_3d(scene: &SetScene, vertices: &[f32], p: P, metric: u32, delta: f64) -> Probe {
    let dist = distance_to(p, &[], &[vertices], metric);
    let (place, member) = scene.locate(p, delta, false);
    Probe { place, member, dist }
}

impl Place {
    /// 画面に渡す番号（0 内点 / 1 境界点 / 2 外点。2.9 の `set_info` の並び）
    pub fn code(self) -> f64 {
        match self {
            Place::Interior => 0.0,
            Place::Boundary => 1.0,
            Place::Exterior => 2.0,
        }
    }
}
