//! 曲面の 1 点での曲がり方: 媒介変数の面・陽関数・陰関数を、同じ形（[`Local`]）にそろえる。
//!
//! - 媒介変数の面 $\mathbf r(u, v)$（陽関数は $(u, v, f)$）: 位置（[`State`]）は $(u, v, 0)$、法線は $\mathbf r_u \times \mathbf r_v$ の向き
//! - 陰関数 $F = 0$: 位置は面の上の点そのもの、法線は $-\nabla F$ の向き（曲率の符号が [`crate::curvature`] の決まりとそろう）
//! - 法曲率は、法線の側へ曲がるなら正。微分は 4 次の中心差分（刻みは範囲の $10^{-4}$ 倍。2 階の微分の誤差は $10^{-8}$ ほど）

use crate::curvature::{derivatives3, eval_real, stencil_cols, STENCIL3};
use crate::eval::Program;
use crate::geodesic::{onto, SurfaceFn};
use crate::mesh::Domain;

pub type V3 = [f64; 3];
/// 位置: 媒介変数の面なら (u, v, 0)、陰関数なら面の上の点
pub type State = [f64; 3];

pub fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn length(a: V3) -> f64 {
    a[0].hypot(a[1]).hypot(a[2])
}
/// a + k b
pub fn plus(a: V3, k: f64, b: V3) -> V3 {
    [0, 1, 2].map(|j| a[j] + k * b[j])
}
pub fn scaled(a: V3, k: f64) -> V3 {
    a.map(|v| v * k)
}
pub fn unit(a: V3) -> Option<V3> {
    let l = length(a);
    (l.is_finite() && l > 0.0).then(|| scaled(a, 1.0 / l))
}
pub fn finite(a: V3) -> bool {
    a.iter().all(|v| v.is_finite())
}

/// 曲面
pub enum Kind<'a> {
    Param { r: &'a SurfaceFn<'a>, range: [(f64, f64); 2], periodic: [bool; 2] },
    Implicit { prog: &'a Program },
}

pub struct Shape<'a> {
    pub kind: Kind<'a>,
    /// 表示範囲の対角線の長さ
    pub size: f64,
    /// 点がこの箱の外なら、線を描かない（陽関数・陰関数。媒介変数の面は箱で切らない）
    pub within: Option<Domain>,
}

/// 1 点での曲がり方
#[derive(Clone, Copy, Debug)]
pub struct Local {
    pub at: State,
    pub p: V3,
    /// 単位法線
    pub n: V3,
    /// 位置を動かしたときの点の動き（陰関数では接平面の軸と同じ）
    pub ru: V3,
    pub rv: V3,
    /// 接平面の直交する軸（e × g = n）
    pub e: V3,
    pub g: V3,
    /// 曲がり方の行列 [[aa, ab], [ab, bb]] の aa, ab, bb（e, g の軸で）
    pub bend: V3,
    /// 差分の丸めの誤差の大きさ（法曲率の単位）
    pub noise: f64,
}

/// 主曲率と主方向（k₁ ≥ k₂。e₁ × e₂ = n）
#[derive(Clone, Copy, Debug)]
pub struct Principal {
    pub k: [f64; 2],
    pub dir: [V3; 2],
}

impl Local {
    /// 2 つの主曲率の差の半分
    pub fn split(&self) -> f64 {
        (0.5 * (self.bend[0] - self.bend[2])).hypot(self.bend[1])
    }

    pub fn mean(&self) -> f64 {
        0.5 * (self.bend[0] + self.bend[2])
    }

    pub fn gauss(&self) -> f64 {
        self.bend[0] * self.bend[2] - self.bend[1] * self.bend[1]
    }

    /// 曲がりの大きさ（主曲率の絶対値の大きいほう）
    pub fn size(&self) -> f64 {
        self.mean().abs() + self.split()
    }

    /// 主方向が決まらない点か。`floor` はこの面で見える曲がりの大きさ（面の広がりの逆数）
    pub fn umbilic(&self, floor: f64) -> bool {
        self.split() <= 1e-6 * self.size().max(floor) + 10.0 * self.noise
    }

    pub fn principal(&self) -> Principal {
        let turn = 0.5 * (2.0 * self.bend[1]).atan2(self.bend[0] - self.bend[2]);
        let e1 = plus(scaled(self.e, turn.cos()), turn.sin(), self.g);
        Principal { k: [self.mean() + self.split(), self.mean() - self.split()], dir: [e1, cross(self.n, e1)] }
    }

    /// 接ベクトル w の向きの曲がり w″·n（w の長さの 2 乗に比例）
    pub fn bending(&self, w: V3) -> f64 {
        let (a, b) = (dot(w, self.e), dot(w, self.g));
        self.bend[0] * a * a + 2.0 * self.bend[1] * a * b + self.bend[2] * b * b
    }

    /// 接ベクトル w の向きに動くときの、位置の動き（媒介変数の面）
    fn velocity(&self, w: V3) -> State {
        let (e, f, g) = (dot(self.ru, self.ru), dot(self.ru, self.rv), dot(self.rv, self.rv));
        let det = e * g - f * f;
        let (a, b) = (dot(self.ru, w), dot(self.rv, w));
        [(g * a - f * b) / det, (e * b - f * a) / det, 0.0]
    }

    /// 面積の要素 |r_u × r_v|
    pub fn density(&self) -> f64 {
        length(cross(self.ru, self.rv))
    }

    /// 法線の向きを反対に見たもの
    pub fn flipped(mut self) -> Local {
        self.n = scaled(self.n, -1.0);
        self.g = scaled(self.g, -1.0);
        self.bend = [-self.bend[0], self.bend[1], -self.bend[2]];
        self
    }
}

/// 差分の点のずらし方（中心・各軸の ±1, ±2・斜めの ±1, ±2）
const STEPS: [[f64; 2]; 17] = [
    [0.0, 0.0],
    [1.0, 0.0],
    [-1.0, 0.0],
    [2.0, 0.0],
    [-2.0, 0.0],
    [0.0, 1.0],
    [0.0, -1.0],
    [0.0, 2.0],
    [0.0, -2.0],
    [1.0, 1.0],
    [1.0, -1.0],
    [-1.0, 1.0],
    [-1.0, -1.0],
    [2.0, 2.0],
    [2.0, -2.0],
    [-2.0, 2.0],
    [-2.0, -2.0],
];

/// 進む単位の向きと、向きの変わり方（[`Shape::step`]）
pub type Turn<'a> = dyn Fn(&Local, V3) -> Option<(V3, V3)> + 'a;

impl Shape<'_> {
    /// 位置ごとの曲がり方（値が無い・法線が決まらない所は `None`）
    pub fn locals(&self, at: &[State]) -> Vec<Option<Local>> {
        if at.is_empty() {
            return Vec::new();
        }
        match &self.kind {
            Kind::Param { r, range, .. } => {
                let h = range.map(|(a, b)| 1e-4 * (b - a).abs().max(1e-9));
                let uv: Vec<[f64; 2]> = at.iter().flat_map(|s| STEPS.iter().map(move |d| [s[0] + d[0] * h[0], s[1] + d[1] * h[1]])).collect();
                r(&uv).chunks_exact(17).zip(at).map(|(q, s)| param_local(q, *s, h)).collect()
            }
            Kind::Implicit { prog } => {
                let d = 3e-5 * self.size;
                let f = eval_real(prog, &stencil_cols(at, &STENCIL3, [d; 3]));
                f.chunks_exact(19).zip(at).map(|(v, s)| implicit_local(v, *s, d)).collect()
            }
        }
    }

    pub fn local(&self, at: State) -> Option<Local> {
        self.locals(&[at]).pop().flatten()
    }

    /// 位置ごとの点（値が無ければ NaN）
    pub fn places(&self, at: &[State]) -> Vec<V3> {
        match &self.kind {
            Kind::Param { r, .. } => r(&at.iter().map(|s| [s[0], s[1]]).collect::<Vec<_>>()),
            Kind::Implicit { .. } => at.to_vec(),
        }
    }

    pub fn is_param(&self) -> bool {
        matches!(self.kind, Kind::Param { .. })
    }

    /// 陰関数なら、面の近くの点を面の上へ寄せる（寄せられなければ `None`）
    pub fn settle(&self, at: State) -> Option<State> {
        match &self.kind {
            Kind::Param { .. } => finite(at).then_some(at),
            Kind::Implicit { prog } => finite(at).then(|| onto(prog, at, 1e-5 * self.size, 0.25 * self.size, 40)).flatten().map(|(p, _)| p),
        }
    }

    /// 点 `from` から接ベクトル w だけ動かした位置（1 次の近似。陰関数は面の上へ寄せる）
    pub fn moved(&self, from: &Local, w: V3) -> Option<State> {
        self.settle(plus(from.at, 1.0, if self.is_param() { from.velocity(w) } else { w }))
    }

    /// 媒介変数の範囲・表示範囲の中か（両端がつながる向きは、いつも中）
    pub fn inside(&self, at: State, p: V3) -> bool {
        let ranged = match &self.kind {
            Kind::Param { range, periodic, .. } => (0..2).all(|k| {
                let (lo, hi) = (range[k].0.min(range[k].1), range[k].0.max(range[k].1));
                let slack = 1e-9 * (hi - lo);
                periodic[k] || (lo - slack..=hi + slack).contains(&at[k])
            }),
            Kind::Implicit { .. } => true,
        };
        ranged && self.within.as_ref().is_none_or(|d| (0..3).all(|a| p[a] >= d.lo[a] && p[a] <= d.hi[a]))
    }

    /// 点と向き w を、曲面に沿って長さ h だけ進める（4 次のルンゲ・クッタ）
    pub fn step(&self, from: &Local, w: V3, h: f64, turn: &Turn) -> Option<(Local, V3)> {
        let slope = |l: &Local, w: V3| turn(l, w).map(|(go, dw)| (if self.is_param() { l.velocity(go) } else { go }, dw));
        let look = |k: f64, (ds, dw): (State, V3)| self.local(plus(from.at, k, ds)).map(|l| (l, plus(w, k, dw)));
        let a = slope(from, w)?;
        let (l, x) = look(0.5 * h, a)?;
        let b = slope(&l, x)?;
        let (l, x) = look(0.5 * h, b)?;
        let c = slope(&l, x)?;
        let (l, x) = look(h, c)?;
        let d = slope(&l, x)?;
        let mix = |p: V3, q: V3, r: V3, s: V3| [0, 1, 2].map(|j| (p[j] + 2.0 * q[j] + 2.0 * r[j] + s[j]) / 6.0);
        let at = self.settle(plus(from.at, h, mix(a.0, b.0, c.0, d.0)))?;
        let l = self.local(at)?;
        Some((l, plus(w, h, mix(a.1, b.1, c.1, d.1))))
    }

    /// 接ベクトル w の向きへまっすぐ（測地線に沿って）、`steps` 歩で長さ |w| だけ進む。通った点と、終わりの単位の向き
    pub fn geodesic(&self, from: &Local, w: V3, steps: usize) -> Option<(Vec<Local>, V3)> {
        let total = length(w);
        let mut dir = unit(w)?;
        let mut out = vec![*from];
        // まっすぐ進む向きは、面と一緒に曲がるだけ: w′ = (w″·n) n
        let turn = |l: &Local, w: V3| Some((w, scaled(l.n, l.bending(w))));
        for _ in 0..steps {
            let (l, w) = self.step(out.last()?, dir, total / steps as f64, &turn)?;
            dir = unit(plus(w, -dot(w, l.n), l.n))?;
            out.push(l);
        }
        Some((out, dir))
    }
}

fn param_local(q: &[V3], at: State, h: [f64; 2]) -> Option<Local> {
    if !q.iter().all(|p| finite(*p)) {
        return None;
    }
    let first = |i: usize, h: f64| [0, 1, 2].map(|a| (8.0 * (q[i][a] - q[i + 1][a]) - (q[i + 2][a] - q[i + 3][a])) / (12.0 * h));
    let second = |i: usize, h: f64| [0, 1, 2].map(|a| (16.0 * (q[i][a] + q[i + 1][a]) - (q[i + 2][a] + q[i + 3][a]) - 30.0 * q[0][a]) / (12.0 * h * h));
    let (ru, rv) = (first(1, h[0]), first(5, h[1]));
    let (ruu, rvv) = (second(1, h[0]), second(5, h[1]));
    let ruv = [0, 1, 2].map(|a| {
        let m = |i: usize| q[i][a] - q[i + 1][a] - q[i + 2][a] + q[i + 3][a];
        (4.0 * m(9) - m(13) / 4.0) / (12.0 * h[0] * h[1])
    });
    let (lu, lv) = (length(ru), length(rv));
    let across = cross(ru, rv);
    let reach = q.iter().map(|p| length(*p)).fold(0.0, f64::max);
    // 位置を動かしても点が動かない（球の極）・2 つの向きがそろう所は、法線が決まらない
    if !(length(across) > 1e-9 * lu * lv) || lu * h[0] <= 1e-12 * reach || lv * h[1] <= 1e-12 * reach {
        return None;
    }
    let n = unit(across)?;
    let e = unit(ru)?;
    let g = cross(n, e);
    let (c, d) = (dot(rv, e), dot(rv, g));
    let (l, m, k) = (dot(ruu, n), dot(ruv, n), dot(rvv, n));
    let aa = l / lu / lu;
    let ab = (m / lu - aa * c) / d;
    let bb = (k - 2.0 * c * d * ab - c * c * aa) / d / d;
    let noise = 1e-15 * reach * ((h[0] * lu).powi(-2) + (h[1] * d).powi(-2));
    [aa, ab, bb].iter().all(|v| v.is_finite()).then_some(Local { at, p: q[0], n, ru, rv, e, g, bend: [aa, ab, bb], noise })
}

fn implicit_local(v: &[f64], at: State, d: f64) -> Option<Local> {
    if !v.iter().all(|x| x.is_finite()) {
        return None;
    }
    let (grad, hess) = derivatives3(v, d);
    let steep = length(grad);
    let n = scaled(unit(grad)?, -1.0);
    // 接平面の軸: 法線からいちばん遠い座標の軸を射影したもの
    let axis = (0..3).min_by(|a, b| n[*a].abs().total_cmp(&n[*b].abs()))?;
    let mut x = [0.0; 3];
    x[axis] = 1.0;
    let e = unit(plus(x, -dot(x, n), n))?;
    let g = cross(n, e);
    let form = |a: V3, b: V3| (0..3).map(|i| (0..3).map(|j| a[i] * hess[i][j] * b[j]).sum::<f64>()).sum::<f64>() / steep;
    // 値の丸めの誤差は、座標の大きさ × 傾きほど
    let reach = v.iter().fold(length(at) * steep, |m, x| m.max(x.abs()));
    let bend = [form(e, e), form(e, g), form(g, g)];
    bend.iter().all(|v| v.is_finite()).then_some(Local { at, p: at, n, ru: e, rv: g, e, g, bend, noise: 1e-15 * reach / d / d / steep })
}
