//! 貼り合わせた形と、平らな形から貼る途中（文書 27 の NQ3）。式を知らない純粋な計算。
//!
//! [`Shape::stage`] は、進み具合 q（0 で平ら、1 で貼り終わり）を決めた途中の形で、[`Stage::at`] が点を場所に移す。
//! どの形も q と点について連続なので、途中で面が裂けたり、裏返って飛んだりしない。
//! - 円柱・メビウスの帯は、帯を曲げながら（メビウスは半回転ねじりながら）輪にする
//! - クラインの壺は、筒に巻いてから、筒の芯の向きを曲げて瓶の形にする。両端の芯の向きが逆になるので、断面の円は逆向きに重なる
//! - 射影平面は、円板 → 半球 → クロスキャップ $(2xz, 2yz, z^2 - x^2)$（$p$ と $-p$ で同じ値）
//!
//! 長さは保てないので、見やすい大きさにする（トーラスと同じ。[`super::SHEET`]）

use std::f64::consts::{PI, TAU};

use fieldnum::lattice::V2;

use super::{arc, ease, torus, SHEET, TUBE};
use crate::scene::P3;

/// 円柱・メビウスの帯の輪の半径と、帯の幅の半分
const BAND: f64 = 1.9;
const HALF: f64 = 0.9;
/// 球とクロスキャップの大きさ
const BALL: f64 = 1.7;
const CAP: f64 = 2.2;
/// クラインの壺の大きさ（式の長さ 1 あたり）と、芯の線の点の数
const BOTTLE: f64 = 0.14;
const STEPS: usize = 960;
/// 筒に巻き終わる進み具合（残りで、長い芯を曲げる）
const ROLLED: f64 = 0.3;

/// 形。長方形の点は、辺の長さを 1 にした座標 $(x, y) \in [0, 1]^2$ で受け取る
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Shape {
    /// 区間 [a, a + l] → 円
    Ring { from: f64, long: f64 },
    /// 数直線を m で折る（点は座標そのもの）
    Fold { m: f64 },
    /// 円周（点は回転の数）→ 2 回巻いた円
    Double,
    /// 長方形: 貼る向き（`turned` なら縦に貼る）と、元の辺の長さ
    Tube { turned: bool, size: V2 },
    Moebius { turned: bool, size: V2 },
    Torus { size: V2 },
    Bottle { turned: bool, size: V2 },
    /// 長方形の向かい合う辺を、両方とも逆向きに
    Plane { size: V2 },
    /// 半球（点は経度の回転の数と、北極からの角 / π）の p ∼ −p
    Opposite,
    /// 角を挟む辺どうしを貼った球（`turned` なら、左上の角と右下の角を通る折り目）
    Pillow { turned: bool },
    /// 縁を 1 点に: 円板（点は座標そのもの）か長方形
    Disc,
    Purse { size: V2 },
}

fn mix(x: f64, y: f64, k: f64) -> f64 {
    x + (y - x) * k
}

/// [`ease`] より途中の速さがそろった 0〜1（いちばん速い所で平均の 1.25 倍。長く動く瓶の芯で、1 コマの動きを小さくする）
fn glide(t: f64) -> f64 {
    const RAMP: f64 = 0.2;
    let t = t.clamp(0.0, 1.0);
    let start = |t: f64| t * t / (2.0 * RAMP * (1.0 - RAMP));
    match t {
        t if t < RAMP => start(t),
        t if t > 1.0 - RAMP => 1.0 - start(1.0 - t),
        t => (t - 0.5 * RAMP) / (1.0 - RAMP),
    }
}

fn blend(a: P3, b: P3, k: f64) -> P3 {
    [0, 1, 2].map(|j| mix(a[j], b[j], k))
}

/// 平面の中で、角 a だけ回す
fn spin([x, y, z]: P3, a: f64) -> P3 {
    let (s, c) = a.sin_cos();
    [x * c - y * s, x * s + y * c, z]
}

/// 縦（y）を高さ（z）に起こす。k = 1 で (x, y, z) → (x, −z, y)
fn raise([x, y, z]: P3, k: f64) -> P3 {
    let (s, c) = (0.5 * PI * k).sin_cos();
    [x, y * c - z * s, y * s + z * c]
}

/// 正方形 [−1, 1]² → 単位円板（縁は縁へ、向かい合う点は向かい合う点へ）
fn round([x, y]: V2) -> V2 {
    [x * (1.0 - 0.5 * y * y).max(0.0).sqrt(), y * (1.0 - 0.5 * x * x).max(0.0).sqrt()]
}

/// 半球の点（経度の向き・北極からの角）→ クロスキャップ
fn cross_cap([x, y, z]: P3) -> P3 {
    [2.0 * CAP * x * z, 2.0 * CAP * y * z, CAP * (z * z - x * x)]
}

/// 円板の点 → 上の半球（半径 1。角は中心からの長さに比例）
fn dome([x, y]: V2) -> P3 {
    let r = x.hypot(y);
    if r < 1e-12 {
        return [0.0, 0.0, 1.0];
    }
    let (s, c) = (0.5 * PI * r).sin_cos();
    [x / r * s, y / r * s, c]
}

/// 長さ l の線の、中心からの長さ x の点を、全体で角 a だけ曲げた弧の上に（返すのは、横・縦と、曲がった角）
fn curl(l: f64, x: f64, a: f64) -> (f64, f64, f64) {
    let phi = a * x / l;
    if a.abs() < 1e-6 { (x, 0.0, phi) } else { (l / a * phi.sin(), l / a * (1.0 - phi.cos()), phi) }
}

/// 途中の形
pub(super) struct Stage<'a> {
    shape: &'a Shape,
    q: f64,
    /// クラインの壺の芯の線の点と向き（ほかの形では空）
    spine: Vec<[f64; 3]>,
}

/// クラインの壺の芯の線 $C(u) = (6\cos u(1 + \sin u), 16\sin u)$ の微分。$u = \frac{3\pi}2$ で止まって、来た道の向きに戻る
fn spine_step(s: f64) -> V2 {
    let (sin, cos) = (1.5 * PI + TAU * s).sin_cos();
    [TAU * BOTTLE * (6.0 * cos * cos - 6.0 * sin * (1.0 + sin)), TAU * BOTTLE * 16.0 * cos]
}

/// 芯の線の太さ
fn thick(s: f64) -> f64 {
    BOTTLE * (4.0 - 2.0 * (1.5 * PI + TAU * s).cos())
}

/// 平らな長さ `flat` の筒の芯を、k だけ曲げた線（横・縦・上向きから測った向き）。真ん中が原点
fn spine(flat: f64, k: f64) -> Vec<[f64; 3]> {
    // 向き: 上（0）から始まり、左へ倒れて下（−π）で終わる
    let mut last = 0.0;
    let turn: Vec<f64> = (0..=STEPS)
        .map(|j| {
            if j > 0 && j < STEPS {
                let [x, z] = spine_step(j as f64 / STEPS as f64);
                let a = x.atan2(z);
                last = a + TAU * ((last - a) / TAU).round();
            } else if j == STEPS {
                last = PI * (last / PI).round();
            }
            last
        })
        .collect();
    let speed = |j: usize| {
        let [x, z] = spine_step(j as f64 / STEPS as f64);
        mix(flat, x.hypot(z), k)
    };
    let step = |j: usize| {
        let (sin, cos) = (k * turn[j]).sin_cos();
        [speed(j) * sin, speed(j) * cos]
    };
    let mut at = [0.0; 2];
    let mut out = vec![[0.0, 0.0, 0.0]];
    for j in 1..=STEPS {
        let (a, b) = (step(j - 1), step(j));
        at = [0, 1].map(|i| at[i] + 0.5 * (a[i] + b[i]) / STEPS as f64);
        out.push([at[0], at[1], k * turn[j]]);
    }
    // 点の平均を原点に（曲げる動きが、両端に半分ずつ分かれる）
    let mid = [0, 1].map(|i| out[1..].iter().zip(&out).map(|(p, q)| 0.5 * (p[i] + q[i])).sum::<f64>() / STEPS as f64);
    out.iter().map(|p| [p[0] - mid[0], p[1] - mid[1], p[2]]).collect()
}

impl Shape {
    pub fn stage(&self, q: f64) -> Stage<'_> {
        let spine = match self {
            Shape::Bottle { turned, size } => {
                let [w, h] = turned_size(*turned, *size);
                spine(w * SHEET / w.max(h), glide((q - ROLLED) / (1.0 - ROLLED)))
            }
            _ => Vec::new(),
        };
        Stage { shape: self, q, spine }
    }

    /// 3D で自分と交わって見える形か
    pub fn crosses(&self) -> bool {
        matches!(self, Shape::Bottle { .. } | Shape::Plane { .. } | Shape::Opposite)
    }

    /// ▶ の途中の文
    pub fn story(&self, q: f64) -> &'static str {
        let (flat, middle, end) = match self {
            Shape::Ring { .. } => ("線分の両端が離れている", ["端どうしを近づける"; 2], "両端が 1 点になった円"),
            Shape::Fold { .. } => ("割る前の数直線", ["左の半分を、右の半分に重ねる"; 2], "重なって 1 本になった線"),
            Shape::Double => ("割る前の円周", ["向かい合う点どうしを近づける"; 2], "2 回巻いて重なった円"),
            Shape::Tube { .. } => ("平らな長方形（大きさは見やすく変えている）", ["同じ色の辺どうしを近づける"; 2], "円柱"),
            Shape::Moebius { .. } => ("平らな長方形（大きさは見やすく変えている）", ["半回転ねじって、矢印の向きをそろえる"; 2], "メビウスの帯"),
            Shape::Torus { .. } => ("平らな長方形（大きさは見やすく変えている）", ["上と下の辺を貼って、筒にする", "左と右の辺を貼って、筒の両端をつなぐ"], "トーラス"),
            Shape::Bottle { .. } => ("平らな長方形（大きさは見やすく変えている）", ["同じ向きの辺を貼って、筒にする", "筒の端を横から中に通して、逆向きの円どうしを貼る"], "クラインの壺"),
            Shape::Plane { .. } => ("平らな長方形（大きさは見やすく変えている）", ["ふくらませて半球にする", "縁の向かい合う点どうしを貼る"], "射影平面（クロスキャップ）"),
            Shape::Opposite => ("半球（縁の向かい合う 2 点が同じ点）", ["縁の向かい合う点どうしを貼る"; 2], "射影平面（クロスキャップ）"),
            Shape::Pillow { .. } => ("平らな正方形（大きさは見やすく変えている）", ["対角線で折って、辺どうしを貼る"; 2], "球面"),
            Shape::Disc | Shape::Purse { .. } => ("平らな面（大きさは見やすく変えている）", ["縁をしぼる"; 2], "縁が 1 点になった球面"),
        };
        match q {
            _ if q <= 0.0 => flat,
            _ if q >= 1.0 => end,
            _ => middle[usize::from(q >= if matches!(self, Shape::Bottle { .. }) { ROLLED } else { 0.5 })],
        }
    }
}

fn turned_size(turned: bool, [w, h]: V2) -> V2 {
    if turned { [h, w] } else { [w, h] }
}

impl Stage<'_> {
    pub fn at(&self, p: V2) -> P3 {
        let q = self.q;
        let e = ease(q);
        // 縦に貼る長方形は、90° 回して横に貼る（返すときに、平らな側では元の向きへ戻す）
        let local = |turned: bool| if turned { [p[1], 1.0 - p[0]] } else { p };
        let back = |v: P3, turned: bool| if turned { spin(v, 0.5 * PI * (1.0 - e)) } else { v };
        match self.shape {
            Shape::Ring { from, long } => {
                let [x, y] = arc(*long, p[0], q);
                [x + from * (1.0 - q), y, 0.0]
            }
            Shape::Fold { m } => {
                let d = m - p[0];
                if d <= 0.0 {
                    return [p[0], p[1], 0.0];
                }
                let (s, c) = (PI * e).sin_cos();
                [m - d * c, d * s, 0.0]
            }
            Shape::Double => {
                let ((s1, c1), (s2, c2)) = ((TAU * p[0]).sin_cos(), (2.0 * TAU * p[0]).sin_cos());
                [mix(c1, 0.5 * c2, e), mix(s1, 0.5 * s2, e), 0.0]
            }
            Shape::Tube { turned, size } | Shape::Moebius { turned, size } => {
                let [w, h] = turned_size(*turned, *size);
                let k = SHEET / w.max(h);
                let [s, t] = local(*turned);
                let (l, v) = (mix(k * w, TAU * BAND, e), (t - 0.5) * mix(k * h, 2.0 * HALF, e));
                let (x, d, phi) = curl(l, (s - 0.5) * l, TAU * e);
                let twist = if matches!(self.shape, Shape::Moebius { .. }) { PI * e * (s - 0.5) } else { 0.0 };
                let (side, up) = (v * twist.sin(), v * twist.cos());
                // 面の法線（輪の内側）へ side、幅の向きへ up
                let (sin, cos) = phi.sin_cos();
                back(raise([x - side * sin, up, -(d + side * cos - e * BAND)], e), *turned)
            }
            Shape::Torus { size } => torus([size[0], 0.0], [0.0, size[1]], p, q),
            Shape::Bottle { turned, size } => {
                let [w, h] = turned_size(*turned, *size);
                let [s, t] = local(*turned);
                let (roll, bend) = (ease(q / ROLLED), glide((q - ROLLED) / (1.0 - ROLLED)));
                let k = SHEET / w.max(h);
                let round = mix(k * h, TAU * TUBE, roll);
                let (y, z, _) = curl(round, (t - 0.5) * round, TAU * roll);
                let wide = mix(1.0, thick(s) / TUBE, bend);
                let (y, z) = (y * wide, (z - roll * TUBE) * wide);
                let j = (s.clamp(0.0, 1.0) * STEPS as f64).min(STEPS as f64);
                let (a, b) = (self.spine[j as usize], self.spine[(j as usize + 1).min(STEPS)]);
                let c = [0, 1, 2].map(|i| mix(a[i], b[i], j.fract()));
                // 芯の向き (sin, cos) に垂直な向き (cos, −sin)。平らなときの芯は横、起き上がると縦
                let (sin, cos) = c[2].sin_cos();
                let v = [c[1] - y * sin, c[0] + y * cos, z];
                back(cycle(v, glide(q)), *turned)
            }
            Shape::Plane { size } => {
                let k = SHEET / size[0].max(size[1]);
                let flat = [(p[0] - 0.5) * k * size[0], (p[1] - 0.5) * k * size[1], 0.0];
                let d = dome(round([2.0 * p[0] - 1.0, 2.0 * p[1] - 1.0]));
                let (up, join) = (ease(2.0 * q), ease(2.0 * q - 1.0));
                blend(blend(flat, d.map(|v| CAP * v), up), cross_cap(d), join)
            }
            Shape::Opposite => {
                let ((s, c), (sin, cos)) = ((TAU * p[0]).sin_cos(), (PI * p[1]).sin_cos());
                let d = [c * sin, s * sin, cos];
                blend(d.map(|v| CAP * v), cross_cap(d), e)
            }
            Shape::Pillow { turned } => {
                let k = 0.8 * SHEET;
                let s = if *turned { 1.0 - p[0] } else { p[0] };
                let m = 0.5 * (s + p[1]);
                // 対角線からの向きつきの幅（−1〜1。端が貼る辺）
                let (across, half) = (0.5 * (s - p[1]), m.min(1.0 - m));
                let turn = if half < 1e-12 { 0.0 } else { (across / half).clamp(-1.0, 1.0) };
                let radius = mix(k * half * 2f64.sqrt() / PI, BALL * (PI * m).sin(), e);
                let phi = PI * turn;
                let (x, y) = if e < 1e-6 { (radius * phi, 0.0) } else { (radius * (e * phi).sin() / e, radius * (1.0 - (e * phi).cos()) / e - e * radius) };
                let z = mix(k * 2f64.sqrt() * (m - 0.5), -BALL * (PI * m).cos(), e);
                let v = raise(spin([x, z, -y], -0.25 * PI * (1.0 - e)), e);
                if *turned { [-v[0], v[1], v[2]] } else { v }
            }
            Shape::Disc => purse(p, [SHEET / 2.0 * p[0], SHEET / 2.0 * p[1]], q),
            Shape::Purse { size } => {
                let k = SHEET / size[0].max(size[1]);
                let flat = [(p[0] - 0.5) * k * size[0], (p[1] - 0.5) * k * size[1]];
                let d = round([2.0 * p[0] - 1.0, 2.0 * p[1] - 1.0]);
                let c = ease(2.0 * q);
                purse(d, [0, 1].map(|j| mix(flat[j], 0.5 * SHEET * d[j], c)), q)
            }
        }
    }
}

/// 円板をすぼめて球にする: 中心からの長さはそのまま、中心を下にして丸める。`flat` は、平らに置いたときの場所
fn purse(d: V2, flat: V2, q: f64) -> P3 {
    let e = ease(q);
    let r = d[0].hypot(d[1]);
    let long = mix(0.5 * SHEET, PI * BALL, e);
    let far = flat[0].hypot(flat[1]) * long / (0.5 * SHEET);
    if r < 1e-12 || far < 1e-12 {
        return [0.0, 0.0, -e * BALL];
    }
    let a = PI * e;
    let phi = a * far / long;
    let (x, z) = if a < 1e-6 { (far, 0.0) } else { (long / a * phi.sin(), long / a * (1.0 - phi.cos())) };
    let l = flat[0].hypot(flat[1]);
    [x * flat[0] / l, x * flat[1] / l, z - e * BALL]
}

/// 横（芯）→ 縦、縦 → 横、高さ → 奥の回転（(1, 1, 1) のまわりの −120°）を、k だけ
fn cycle(v: P3, k: f64) -> P3 {
    let (s, c) = (-TAU / 3.0 * k).sin_cos();
    let n = 1.0 / 3f64.sqrt();
    let dot = n * (v[0] + v[1] + v[2]);
    let cross = [n * (v[2] - v[1]), n * (v[0] - v[2]), n * (v[1] - v[0])];
    [0, 1, 2].map(|j| v[j] * c + cross[j] * s + n * dot * (1.0 - c))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::topology::measure;

    fn gap(a: P3, b: P3) -> f64 {
        (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f64>().sqrt()
    }

    #[test]
    fn the_bottle_closes() {
        let c = spine(5.0, 1.0);
        let (a, b) = (c[0], c[STEPS]);
        assert!((a[0] - b[0]).abs() < 1e-9 && (a[1] - b[1]).abs() < 1e-9, "{a:?} {b:?}");
        assert!((b[2] + PI).abs() < 1e-12, "{}", b[2]);
    }

    /// 貼り終わった形の χ・縁・向き: 三角形に分けて、貼る辺の点だけを溶接して数える
    #[test]
    fn the_glued_shapes_have_the_right_topology() {
        let size = [1.0, 2.0];
        let n = 24;
        for turned in [false, true] {
            // 左右の辺・下と上の辺の貼り方（逆向きなら Some(true)）。縦に貼る形（turned）は、2 つを入れ替える
            for (shape, across, along, chi, edges, orientable) in [
                (Shape::Tube { turned, size }, Some(false), None, 0, 2, true),
                (Shape::Moebius { turned, size }, Some(true), None, 0, 1, false),
                (Shape::Torus { size }, Some(false), Some(false), 0, 0, true),
                (Shape::Bottle { turned, size }, Some(true), Some(false), 0, 0, false),
                (Shape::Plane { size }, Some(true), Some(true), 1, 0, false),
            ] {
                let (across, along) = if turned { (along, across) } else { (across, along) };
                let end = shape.stage(1.0);
                let at = |i: usize, j: usize| (j * (n + 1) + i) as u32;
                // マスの真ん中にも点を置く（置かないと、射影平面では、角を切る 2 つの三角形の 3 点が全部重なって 1 枚に数えられる）
                let spot = |i: f64, j: f64| end.at([i / n as f64, j / n as f64]);
                let corners = (0..=n).flat_map(|j| (0..=n).map(move |i| (i as f64, j as f64)));
                let middles = (0..n).flat_map(|j| (0..n).map(move |i| (i as f64 + 0.5, j as f64 + 0.5)));
                let points: Vec<f64> = corners.chain(middles).flat_map(|(i, j)| spot(i, j)).collect();
                let mut tris: Vec<u32> = Vec::new();
                for j in 0..n {
                    for i in 0..n {
                        let ring = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
                        let mid = ((n + 1) * (n + 1) + j * n + i) as u32;
                        tris.extend((0..4).flat_map(|k| [ring[k], ring[(k + 1) % 4], mid]));
                    }
                }
                let mut seams = Vec::new();
                for k in 0..=n {
                    seams.extend(across.map(|flip| (at(0, k), at(n, if flip { n - k } else { k }))));
                    seams.extend(along.map(|flip| (at(k, 0), at(if flip { n - k } else { k }, n))));
                }
                let t = measure(&points, 3, &tris, &seams, 1e-9, &|_| false);
                let c = &t.components[0];
                assert_eq!((t.components.len(), c.chi, c.boundaries, c.orientable, c.nonmanifold_edges), (1, chi, edges, orientable, 0), "{shape:?}");
            }
        }
    }

    #[test]
    fn the_flat_sheet_is_not_turned_or_mirrored() {
        // 平らなコマでは、横は横・縦は縦のまま（矢印の向きが、基本の領域の絵と同じになる）
        let size = [1.0, 1.0];
        for turned in [false, true] {
            for shape in [Shape::Tube { turned, size }, Shape::Moebius { turned, size }, Shape::Torus { size }, Shape::Bottle { turned, size }, Shape::Plane { size }, Shape::Pillow { turned }, Shape::Purse { size }] {
                let f = shape.stage(0.0);
                let (o, x, y) = (f.at([0.5, 0.5]), f.at([0.75, 0.5]), f.at([0.5, 0.75]));
                assert!(gap(o, [0.0; 3]) < 1e-9, "{shape:?} {o:?}");
                assert!(x[0] > 0.9 && x[1].abs() < 1e-9 && x[2].abs() < 1e-9, "{shape:?} {x:?}");
                assert!(y[1] > 0.9 && y[0].abs() < 1e-9 && y[2].abs() < 1e-9, "{shape:?} {y:?}");
            }
        }
    }

    #[test]
    fn corners_fold_into_a_ball() {
        for turned in [false, true] {
            let end = Shape::Pillow { turned };
            let end = end.stage(1.0);
            for k in 0..=10 {
                let t = f64::from(k) / 10.0;
                let (p, r) = if turned { ([1.0, t], [1.0 - t, 0.0]) } else { ([0.0, t], [t, 0.0]) };
                assert!(gap(end.at(p), end.at(r)) < 1e-9, "{turned} {t}");
            }
            assert!((gap(end.at([0.3, 0.6]), [0.0; 3]) - BALL).abs() < 1e-9);
        }
    }

    #[test]
    fn opposite_points_meet() {
        let end = Shape::Opposite.stage(1.0);
        assert!(gap(end.at([0.1, 0.5]), end.at([0.6, 0.5])) < 1e-9);
        let s = Shape::Disc;
        let s = s.stage(1.0);
        assert!(gap(s.at([1.0, 0.0]), s.at([0.0, -1.0])) < 1e-9);
        assert!((gap(s.at([0.2, 0.3]), [0.0; 3]) - BALL).abs() < 1e-9);
    }
}
