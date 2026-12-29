//! ベクトル場の矢印（計画 `docs/plan-math-notation.md` の M8）。
//!
//! 表示範囲を各軸 n 個に分けた格子の中心で場の値を求め、矢印を置く。矢印 1 本は、太さのある軸（3D は筒、2D は帯）と、
//! 後ろが切れ込んだ矢じり（3D は円錐、2D はダーツの形）のメッシュ。色は大きさ ‖F‖ を頂点ごとの値に入れて、色の対応表で塗る

use crate::eval::{as_real, Program};
use crate::mesh::{Domain, Mesh};
use num_complex::Complex64 as C;

/// 矢印の作り方
#[derive(Debug, Clone, Copy)]
pub struct Style {
    /// 各軸の矢印の数（4〜24）
    pub count: usize,
    /// 長さをそろえる（向きだけを見る）
    pub unit: bool,
    /// 2D 表示（縦の成分を 0 にして、横・奥の平面に描く）
    pub flat: bool,
    /// 2D 表示の画面の横の幅（文書 10 の VW3。0 なら範囲の横の幅）。矢印の間隔は「幅 / 本数」を 1・2・5 × 10ⁿ に丸めたもの
    pub view: f64,
    /// 2D の矢印の点の縦の座標（断面の位置 c。文書 10 の SL8）。3D・投影では 0
    pub plane_pos: f64,
    /// 2D で、面に垂直な成分を色にする（手前が赤・奥が青。SL8）。垂直な成分が `home` の中でどこも 0 なら、今までどおり大きさの色
    pub normal_color: bool,
    /// 垂直な成分の色の範囲を決める箱（設定の箱。2.6 と同じく位置 c では変えない）
    pub home: Domain,
}

/// 2D の矢印・流線の始点の格子の間隔: `width / n` を 1・2・5 × 10ⁿ に丸める（対数で一番近いもの。文書 10 の VW3）
pub fn nice_step(width: f64, n: usize) -> f64 {
    let raw = width / n.max(1) as f64;
    if !(raw > 0.0) || !raw.is_finite() {
        return 1.0;
    }
    let e = raw.log10().floor();
    let mag = 10f64.powi(e as i32);
    let r = raw / mag;
    // 1 と 2 の境は √2、2 と 5 の境は √10、5 と 10 の境は √50
    let m = if r < std::f64::consts::SQRT_2 {
        1.0
    } else if r < 10f64.sqrt() {
        2.0
    } else if r < 50f64.sqrt() {
        5.0
    } else {
        10.0
    };
    m * mag
}

/// 平面に固定した格子の升の中心のうち、[lo, hi] に入るもの（間隔 `step` の整数倍 + 半分。範囲の端からではないので、
/// 範囲を動かしても同じ所の点はビットまで同じ。文書 10 の VW3）
pub fn lattice(lo: f64, hi: f64, step: f64) -> Vec<f64> {
    if !(step > 0.0) || !(hi >= lo) {
        return Vec::new();
    }
    let first = (lo / step - 0.5).ceil();
    let last = (hi / step - 0.5).floor();
    if !(last >= first) || last - first > 1e5 {
        return Vec::new();
    }
    (0..=(last - first) as i64).map(|i| (first + i as f64 + 0.5) * step).filter(|&c| c >= lo && c <= hi).collect()
}

/// 2D の格子の間隔 [横, 縦]（`n` は画面の横あたりの数）。画面の幅が分からなければ範囲の横の幅。
/// 範囲の中の升が多すぎる（画面の幅が範囲に比べて小さすぎる）ときは、間隔を 2 倍ずつ広げて各軸 `3n` 個までに抑える
fn flat_step(dom: Domain, view: f64, n: usize) -> [f64; 2] {
    let aspect = crate::aspect::get();
    let width = if view > 0.0 && view.is_finite() { view } else { dom.hi[0] - dom.lo[0] };
    let mut step = nice_step(width, n);
    let cap = (3 * n) as f64;
    // 縦は、縦の倍率を掛けて画面で横と同じくらいの間隔に（文書 25 の FV23a。1 なら横と同じ数）
    let up = |step: f64| if aspect == 1.0 { step } else { nice_step(step / aspect, 1) };
    while (dom.hi[0] - dom.lo[0]) / step > cap || (dom.hi[1] - dom.lo[1]) / up(step) > cap {
        step *= 2.0;
    }
    [step, up(step)]
}

/// 作った矢印
pub struct Arrows {
    /// 矢じり（頂点ごとの値の 1 つ目が大きさ）
    pub mesh: Mesh,
    /// 大きさの範囲（色の対応表の両端）。矢印が無ければ None
    pub range: Option<(f64, f64)>,
    /// 矢印の本数
    pub count: usize,
    /// 面の中の成分が 0 で、垂直な成分だけがある点の丸の数（垂直な成分を色にするときだけ。SL8）
    pub dots: usize,
    /// 垂直な成分の色の範囲 ±normal_max（0 なら垂直な成分の色ではない: 頂点の値は大きさ ‖F‖）。SL8
    pub normal_max: f64,
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn scale(a: [f64; 3], s: f64) -> [f64; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn len(a: [f64; 3]) -> f64 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}

/// 矢印を足していく入れ物
struct Builder {
    mesh: Mesh,
    flat: bool,
    /// 2D の縦の倍率（[`crate::aspect`]）: 形は縦を伸ばした座標で作り、頂点を置くときに戻す（画面で矢じりがつぶれないように）
    stretch: f64,
    /// 矢じりの円錐の側面の数（3D。軸の筒は、その数の 3/4）
    sides: usize,
}

impl Builder {
    fn new(flat: bool, arrows: usize) -> Builder {
        // 矢印が多いときは、側面を減らして頂点を抑える（24³ 本でも 30 万枚程度）
        Builder { mesh: Mesh::default(), flat, stretch: if flat { crate::aspect::get() } else { 1.0 }, sides: if arrows > 4000 { 6 } else { 8 } }
    }

    fn vertex(&mut self, p: [f64; 3], n: [f64; 3], value: f64) -> u32 {
        let k = (self.mesh.positions.len() / 3) as u32;
        self.mesh.positions.extend(crate::origin::p32([p[0], p[1] / self.stretch, p[2]]));
        self.mesh.normals.extend(n.map(|c| c as f32));
        self.mesh.complex.extend([value as f32, 0.0, 0.0]);
        k
    }

    /// 尾 `tail` から先 `tip` への矢印（縦を伸ばした座標。[`Builder::lift`]）。`value` は色にする値、`size` は太さ・矢じりの大きさの基準（格子の間隔など）。
    ///
    /// 形: 太さの一定な軸（3D は筒、2D は帯）と、後ろが切れ込んだ矢じり（ダーツの形）。矢じりの長さは `size` の 0.34 倍で、
    /// 矢印が短いときは全長の 0.6 倍まで縮める（短い矢印でも、軸と矢じりがはっきり見えるように）
    fn arrow(&mut self, tail: [f64; 3], tip: [f64; 3], value: f64, size: f64) {
        let v = sub(tip, tail);
        let l = len(v);
        if !(l > 0.0) || !l.is_finite() || !(size > 0.0) {
            return;
        }
        let d = scale(v, 1.0 / l);
        let mut h = 0.34 * size;
        let k = if h > 0.6 * l { 0.6 * l / h } else { 1.0 };
        h *= k;
        // 羽の半幅・切れ込みの深さ（矢じりの長さに対する割合）・軸の半幅
        let w = 0.17 * size * k.sqrt();
        let notch = 0.3 * h;
        let r = (0.05 * size).min(0.45 * w);
        let wing_at = sub(tip, scale(d, h));
        let notch_at = sub(tip, scale(d, h - notch));
        if self.flat {
            let side = [-d[1], d[0], 0.0];
            let up = [0.0, 0.0, 1.0];
            // 軸の帯（尾から切れ込みの点まで）
            let a = self.vertex(add(tail, scale(side, r)), up, value);
            let b = self.vertex(sub(tail, scale(side, r)), up, value);
            let c = self.vertex(sub(notch_at, scale(side, r)), up, value);
            let e = self.vertex(add(notch_at, scale(side, r)), up, value);
            self.mesh.indices.extend([a, b, c, a, c, e]);
            // 矢じり: 先・左の羽・切れ込み・右の羽
            let t = self.vertex(tip, up, value);
            let lw = self.vertex(add(wing_at, scale(side, w)), up, value);
            let n = self.vertex(notch_at, up, value);
            let rw = self.vertex(sub(wing_at, scale(side, w)), up, value);
            self.mesh.indices.extend([t, lw, n, t, n, rw]);
            return;
        }
        // 向きに垂直な 2 つの方向
        let helper = if d[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
        let e1 = {
            let c = cross(d, helper);
            scale(c, 1.0 / len(c))
        };
        let e2 = cross(d, e1);
        let ring = |n: usize, k: usize| {
            let a = std::f64::consts::TAU * k as f64 / n as f64;
            add(scale(e1, a.cos()), scale(e2, a.sin()))
        };
        let s = self.sides;
        // 矢じりの前の面（円錐）: 法線は母線に垂直。先の頂点は面ごとに置く（先で法線がつぶれないように）
        let front = |e: [f64; 3]| {
            let n = add(scale(e, h), scale(d, w));
            scale(n, 1.0 / len(n))
        };
        let base = (self.mesh.positions.len() / 3) as u32;
        for k in 0..s {
            let e = ring(s, k);
            self.vertex(add(wing_at, scale(e, w)), front(e), value);
        }
        for k in 0..s {
            let mid = ring(2 * s, 2 * k + 1);
            self.vertex(tip, front(mid), value);
        }
        for k in 0..s as u32 {
            let s32 = s as u32;
            self.mesh.indices.extend([base + s32 + k, base + k, base + (k + 1) % s32]);
        }
        // 矢じりの後ろの面（切れ込み。内向きの円錐）
        let back = |e: [f64; 3]| {
            let n = add(scale(d, -w), scale(e, -notch));
            scale(n, 1.0 / len(n))
        };
        let base = (self.mesh.positions.len() / 3) as u32;
        for k in 0..s {
            let e = ring(s, k);
            self.vertex(add(wing_at, scale(e, w)), back(e), value);
        }
        for k in 0..s {
            let mid = ring(2 * s, 2 * k + 1);
            self.vertex(notch_at, back(mid), value);
        }
        for k in 0..s as u32 {
            let s32 = s as u32;
            self.mesh.indices.extend([base + s32 + k, base + (k + 1) % s32, base + k]);
        }
        // 軸の筒（尾から切れ込みの点まで）と、尾のふた
        let m = (s * 3 / 4).max(4);
        let base = (self.mesh.positions.len() / 3) as u32;
        for k in 0..m {
            let e = ring(m, k);
            self.vertex(add(tail, scale(e, r)), e, value);
            self.vertex(add(notch_at, scale(e, r)), e, value);
        }
        let m32 = m as u32;
        for k in 0..m32 {
            let (a0, a1) = (base + 2 * k, base + 2 * k + 1);
            let (b0, b1) = (base + 2 * ((k + 1) % m32), base + 2 * ((k + 1) % m32) + 1);
            self.mesh.indices.extend([a0, b0, b1, a0, b1, a1]);
        }
        let cap = (self.mesh.positions.len() / 3) as u32;
        let back_n = scale(d, -1.0);
        for k in 0..m {
            self.vertex(add(tail, scale(ring(m, k), r)), back_n, value);
        }
        for k in 1..m32 - 1 {
            self.mesh.indices.extend([cap, cap + k + 1, cap + k]);
        }
    }

    /// 2D の丸（中心 `c`・半径 `r`。垂直な成分だけの点。SL8）
    fn dot(&mut self, c: [f64; 3], r: f64, value: f64) {
        let up = [0.0, 0.0, 1.0];
        let center = self.vertex(c, up, value);
        const N: u32 = 12;
        for k in 0..N {
            let a = std::f64::consts::TAU * k as f64 / N as f64;
            self.vertex(add(c, [r * a.cos(), r * a.sin(), 0.0]), up, value);
        }
        for k in 0..N {
            self.mesh.indices.extend([center, center + 1 + k, center + 1 + (k + 1) % N]);
        }
    }

    /// 図の座標の点・向き → 縦を伸ばした座標
    fn lift(&self, p: [f64; 3]) -> [f64; 3] {
        [p[0], p[1] * self.stretch, p[2]]
    }

    fn finish(mut self, range: Option<(f64, f64)>, count: usize) -> Arrows {
        // 小さな矢じりの頂点をまとめる粗い版は作らない
        self.mesh.keep_full = true;
        Arrows { mesh: self.mesh, range, count, dots: 0, normal_max: 0.0 }
    }
}

/// ベクトル場の矢印。`progs` は 3 つの成分（変数は表示中の 3 つの座標）。`rot` は、場の向きに掛ける行列
/// （表示中の座標どうしの回転。式の座標は、もう回した後の座標の式になっている）。
/// 2D（`style.flat`）では、点は平面 縦 = `plane_pos` の上（頂点は今までどおり縦 0 に置く）、矢印は面の中の 2 成分。
/// `normal_color` なら、面に垂直な成分を頂点の値にし（範囲 ±`normal_max`）、面の中の成分が 0 の点には丸を置く（文書 10 の SL8）
pub fn field(progs: &[Program], rot: Option<[[f64; 3]; 3]>, dom: Domain, style: Style) -> Arrows {
    let n = style.count.clamp(2, 64);
    let mut pts: [Vec<f64>; 3] = [Vec::new(), Vec::new(), Vec::new()];
    let step: [f64; 3] = if style.flat {
        // 2D 表示: 平面に固定した格子（間隔は画面の幅 / 本数を 1・2・5 × 10ⁿ に丸めたもの）の升の中心。
        // 範囲を動かしても矢印が泳がない（文書 10 の VW3）。縦の座標は断面の位置 c（SL8。今までは 0）
        let s = flat_step(dom, style.view, n);
        let (xs, ys) = (lattice(dom.lo[0], dom.hi[0], s[0]), lattice(dom.lo[1], dom.hi[1], s[1]));
        for &y in &ys {
            for &x in &xs {
                pts[0].push(x);
                pts[1].push(y);
                pts[2].push(style.plane_pos);
            }
        }
        [s[0], s[1] * crate::aspect::get(), s[0]]
    } else {
        let step: [f64; 3] = [0, 1, 2].map(|a| (dom.hi[a] - dom.lo[a]) / n as f64);
        for k in 0..n {
            for j in 0..n {
                for i in 0..n {
                    pts[0].push(dom.lo[0] + (i as f64 + 0.5) * step[0]);
                    pts[1].push(dom.lo[1] + (j as f64 + 0.5) * step[1]);
                    pts[2].push(dom.lo[2] + (k as f64 + 0.5) * step[2]);
                }
            }
        }
        step
    };
    let total = pts[0].len();
    let vecs3 = eval_field(progs, rot, &pts);
    // 向き（2D 表示は縦の成分を 0 に。垂直な成分は色に使う）と大きさ
    let mut vecs: Vec<[f64; 3]> = Vec::with_capacity(total);
    let mut mags: Vec<f64> = Vec::with_capacity(total);
    let mut normals: Vec<f64> = Vec::with_capacity(if style.flat { total } else { 0 });
    for mut v in vecs3 {
        if style.flat {
            normals.push(v[2]);
            v[2] = 0.0;
        }
        let m = len(v);
        mags.push(if m.is_finite() { m } else { f64::NAN });
        vecs.push(v);
    }
    // 垂直な成分の色の範囲（設定の箱の全体。位置 c では変えない）。どこも 0 なら大きさの色のまま
    let normal_max = if style.flat && style.normal_color { normal_scale(progs, rot, style.home) } else { 0.0 };
    let max = mags.iter().copied().filter(|m| m.is_finite()).fold(0.0, f64::max);
    let mut b = Builder::new(style.flat, total);
    if !(max > 0.0) && !(normal_max > 0.0) {
        return b.finish(None, 0);
    }
    let cell = if style.flat { step[0].min(step[1]) } else { step[0].min(step[1]).min(step[2]) };
    let mut count = 0;
    let mut min = f64::INFINITY;
    let mut dots = Vec::new();
    for k in 0..total {
        let m = mags[k];
        if !m.is_finite() {
            continue;
        }
        let c = b.lift([pts[0][k], pts[1][k], if style.flat { 0.0 } else { pts[2][k] }]);
        // 大きさが 0（最大の 10⁻⁹ 倍以下）の点は矢印を描かない（垂直な成分の色なら、垂直な成分があれば丸）
        if !(max > 0.0) || m <= 1e-9 * max {
            if normal_max > 0.0 && normals[k].is_finite() && normals[k].abs() > 1e-9 * normal_max {
                dots.push((c, normals[k]));
            }
            continue;
        }
        // 最大の大きさの矢印が、格子の間隔の 0.9 倍、最小でも 0.3 倍（小さい矢印も見えるように。大きさの違いは色でも分かる）。
        // 長さをそろえるなら、すべて 0.7 倍
        let l = if style.unit { 0.7 * cell } else { cell * (0.3 + 0.6 * m / max) };
        let v = b.lift(vecs[k]);
        // 縦の倍率が 1 なら len(v) は m と同じ数
        let half = scale(v, 0.5 * l / len(v));
        let value = if normal_max > 0.0 { normals[k] } else { m };
        b.arrow(sub(c, half), add(c, half), value, cell);
        min = min.min(m);
        count += 1;
    }
    for &(c, v) in &dots {
        b.dot(c, 0.12 * cell, v);
    }
    let range = if normal_max > 0.0 {
        Some((-normal_max, normal_max))
    } else if count > 0 {
        Some((if min < max { min } else { 0.0 }, max))
    } else {
        None
    };
    let mut a = b.finish(range, count);
    a.dots = dots.len();
    a.normal_max = normal_max;
    a
}

/// 点 `pts`（表示中の 3 つの座標の列）での場の値（回転を掛けた後。定義されない所は NaN を含む）
fn eval_field(progs: &[Program], rot: Option<[[f64; 3]; 3]>, pts: &[Vec<f64>; 3]) -> Vec<[f64; 3]> {
    let total = pts[0].len();
    let inputs: [&[f64]; 3] = [&pts[0], &pts[1], &pts[2]];
    let mut comps: Vec<Vec<f64>> = Vec::with_capacity(3);
    let mut buf = vec![C::new(0.0, 0.0); total];
    for p in progs.iter().take(3) {
        p.eval_batch(&inputs, &mut buf);
        comps.push(buf.iter().map(|z| as_real(*z)).collect());
    }
    while comps.len() < 3 {
        comps.push(vec![0.0; total]);
    }
    (0..total)
        .map(|k| {
            let f = [comps[0][k], comps[1][k], comps[2][k]];
            match rot {
                Some(m) => [0, 1, 2].map(|i| m[i][0] * f[0] + m[i][1] * f[1] + m[i][2] * f[2]),
                None => f,
            }
        })
        .collect()
}

/// 面に垂直な成分（縦の成分）の色の範囲: 箱 `home` の 16³ の升の中心での |F_縦| の 99 % の所（文書 10 の SL8。2.6 と同じく、
/// 断面の位置では変えない）。99 % の所が 0 でも 0 でない点があれば、その最大。どこも 0 なら 0
pub fn normal_scale(progs: &[Program], rot: Option<[[f64; 3]; 3]>, home: Domain) -> f64 {
    const N: usize = 16;
    let mut pts: [Vec<f64>; 3] = [Vec::new(), Vec::new(), Vec::new()];
    let at = |a: usize, i: usize| home.lo[a] + (i as f64 + 0.5) / N as f64 * (home.hi[a] - home.lo[a]);
    for k in 0..N {
        for j in 0..N {
            for i in 0..N {
                pts[0].push(at(0, i));
                pts[1].push(at(1, j));
                pts[2].push(at(2, k));
            }
        }
    }
    let mut vals: Vec<f64> = if rot.is_none() {
        // 回転が無ければ縦の成分の式だけ
        match progs.get(2) {
            None => return 0.0,
            Some(p) => {
                let inputs: [&[f64]; 3] = [&pts[0], &pts[1], &pts[2]];
                let mut buf = vec![C::new(0.0, 0.0); pts[0].len()];
                p.eval_batch(&inputs, &mut buf);
                buf.iter().map(|z| as_real(*z).abs()).collect()
            }
        }
    } else {
        eval_field(progs, rot, &pts).iter().map(|v| v[2].abs()).collect()
    };
    vals.retain(|v| v.is_finite());
    if vals.is_empty() {
        return 0.0;
    }
    vals.sort_by(|a, b| a.total_cmp(b));
    let q = vals[((vals.len() - 1) as f64 * 0.99).floor() as usize];
    let top = vals[vals.len() - 1];
    if q > 0.0 {
        q
    } else {
        top
    }
}

/// 流線の打ち切り（文書 18 の PP5）: 直近 [`STALL_STEPS`] 歩で進んだ弧長の和が、表示範囲の対角線の [`STALL_FRAC`] 倍より短ければ、
/// そこで止める（平衡点に吸い込まれた流線。止めないと弧長の上限に届かず、1 本ごとに歩数の上限 4,000 まで回っていた）。
/// 32 歩・$10^{-4}$ は測って決めた（`core/tests/param_plane_streamlines.rs`。16・32・64 歩、$10^{-4}$・$10^{-3}$ で時間はほぼ同じで、
/// 渦の吸い込みの線の残りの巻きが時間の大半。32 歩・$10^{-4}$ で、捨てる点は残した端から対角線の $1.5 \times 10^{-6}$ 倍以内。見た目は変わらない）
pub const STALL_STEPS: usize = 32;
pub const STALL_FRAC: f64 = 1e-4;

thread_local! {
    /// テスト用: 流線の打ち切りを切る（[`set_stream_stall_off`]）
    static STALL_OFF: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// テスト用: 流線の打ち切り（[`STALL_STEPS`]）を切る（このスレッドだけ）。打ち切る前の線と比べるため
#[doc(hidden)]
pub fn set_stream_stall_off(off: bool) {
    STALL_OFF.with(|c| c.set(off));
}

/// 流線（計画 M9）: 各軸 `m` 個の格子の点を始点に、$\mathbf x' = \mathbf F(\mathbf x)$ を前と後ろへ解いた曲線。
/// 弧長は、それぞれの向きに表示範囲の対角線の 2 倍まで。表示範囲を出たら止める。平衡点に吸い込まれて進まなくなったら止める（[`STALL_STEPS`]）。
/// 点の列を NaN で区切って返す。
/// 2 つ目は点ごとの大きさ ‖F‖（色を付けるため。区切りの所は NaN）
/// 2D 表示（`flat`）では、始点は矢印と同じく平面に固定した格子（`view` は画面の横の幅。0 なら範囲の横の幅。文書 10 の VW3）。
/// 場は平面 縦 = `pos`（断面の位置。SL8）の上の値で、点は縦 0 に置く。2 つ目は、`normal` なら点ごとの面に垂直な成分（大きさの代わり）
pub fn streamlines(
    progs: &[Program], rot: Option<[[f64; 3]; 3]>, dom: Domain, m: usize, flat: bool, view: f64, pos: f64, normal: bool,
) -> (Vec<f32>, Vec<f32>) {
    let m = m.clamp(1, 12);
    // 縦の倍率（文書 25 の FV23a）: 縦を伸ばした座標で解く（弦の長さ・止める長さを画面の長さで決めるため。1 なら今までとビットまで同じ）
    let up = if flat { crate::aspect::get() } else { 1.0 };
    let diag = {
        let d = sub(dom.hi, dom.lo);
        len([d[0], d[1] * up, d[2]])
    };
    let mut buf = [C::new(0.0, 0.0)];
    let normal_at = std::cell::Cell::new(0.0);
    let mut f = |_: f64, y: &[f64], dy: &mut [f64]| {
        let y = [y[0], y[1] / up, y[2]];
        let p = [[y[0]], [y[1]], [if flat { pos } else { y[2] }]];
        let inputs: [&[f64]; 3] = [&p[0], &p[1], &p[2]];
        let mut v = [0.0; 3];
        for (k, prog) in progs.iter().take(3).enumerate() {
            prog.eval_batch(&inputs, &mut buf);
            v[k] = as_real(buf[0]);
        }
        let v = match rot {
            Some(r) => [0, 1, 2].map(|i| r[i][0] * v[0] + r[i][1] * v[1] + r[i][2] * v[2]),
            None => v,
        };
        dy.copy_from_slice(&v);
        dy[1] *= up;
        if flat {
            // 面に垂直な成分は、流す前に覚えておく（色にするとき）
            normal_at.set(v[2]);
            dy[2] = 0.0;
        }
        // 表示範囲の外では止める（右辺を有限でなくすと、解法がそこで止まる）
        let pad: [f64; 3] = [0, 1, 2].map(|a| 1e-9 * (dom.hi[a] - dom.lo[a]).abs());
        if (0..if flat { 2 } else { 3 }).any(|a| y[a] < dom.lo[a] - pad[a] || y[a] > dom.hi[a] + pad[a]) {
            dy.iter_mut().for_each(|d| *d = f64::NAN);
        }
    };
    let opt = crate::ode::Options { limit: f64::INFINITY, chord: diag / 300.0, max_arc: 2.0 * diag, arc_dims: 3, max_steps: 4_000 };
    let mut out: Vec<f32> = Vec::new();
    let mut mags: Vec<f32> = Vec::new();
    let mut dy = [0.0; 3];
    let starts: Vec<[f64; 3]> = if flat {
        let s = flat_step(dom, view, m);
        let (xs, ys) = (lattice(dom.lo[0], dom.hi[0], s[0]), lattice(dom.lo[1], dom.hi[1], s[1]));
        ys.iter().flat_map(|&y| xs.iter().map(move |&x| [x, y * up, 0.0])).collect()
    } else {
        let at = |a: usize, q: usize, n: usize| dom.lo[a] + (q as f64 + 0.5) / n as f64 * (dom.hi[a] - dom.lo[a]);
        (0..m).flat_map(|k| (0..m).flat_map(move |j| (0..m).map(move |i| [at(0, i, m), at(1, j, m), at(2, k, m)]))).collect()
    };
    let stall = if STALL_OFF.with(|c| c.get()) { 0.0 } else { STALL_FRAC * diag };
    for &p0 in &starts {
        // 時間の範囲は、弧長の上限で止まるように十分長く
        let back = stream_solve(&mut f, &p0, -1e6, opt, stall);
        let fwd = stream_solve(&mut f, &p0, 1e6, opt, stall);
        if back.points.len() + fwd.points.len() < 3 {
            continue;
        }
        if !out.is_empty() {
            out.extend([f32::NAN; 3]);
            mags.push(f32::NAN);
        }
        for (_, y) in back.points.iter().rev().chain(fwd.points.iter().skip(1)) {
            out.extend(crate::origin::p32([y[0], y[1] / up, if flat { 0.0 } else { y[2] }]));
            f(0.0, &y[..], &mut dy);
            // 表示範囲の端をわずかに出た最後の点は、1 つ前の値
            let v = if normal && dy[0].is_finite() { normal_at.get() } else { len([dy[0], dy[1] / up, dy[2]]) };
            let prev = mags.last().copied().filter(|p| p.is_finite()).unwrap_or(0.0);
            mags.push(if v.is_finite() { v as f32 } else { prev });
        }
    }
    (out, mags)
}

/// 流線の 1 つの向き: [`crate::ode::solve`] と同じ点（弦が長い歩はエルミートの 3 次補間で埋める）に、打ち切り（[`STALL_STEPS`]）を足したもの。
/// 打ち切る歩までの点は `solve` とビットまで同じ。`stall` が 0 なら打ち切らない
fn stream_solve(f: &mut dyn FnMut(f64, &[f64], &mut [f64]), y0: &[f64], t1: f64, opt: crate::ode::Options, stall: f64) -> crate::ode::Solution {
    let n = y0.len();
    let dims = opt.arc_dims.min(n);
    let mut points = vec![(0.0, y0.to_vec())];
    // 直近 STALL_STEPS 歩の弦の長さ（輪）
    let mut recent = [0.0f64; STALL_STEPS];
    let mut steps = 0usize;
    let truncated = crate::ode::solve_with(f, 0.0, y0, t1, opt, &mut |s: &crate::ode::Step| {
        let chord = (0..dims).map(|i| (s.y1[i] - s.y0[i]).powi(2)).sum::<f64>().sqrt();
        if chord > opt.chord && opt.chord > 0.0 {
            let m = ((chord / opt.chord).ceil() as usize).min(64);
            for j in 1..m {
                let theta = j as f64 / m as f64;
                let mut p = vec![0.0; n];
                s.hermite(theta, &mut p);
                points.push((s.t0 + theta * s.h, p));
            }
        }
        points.push((s.t1, s.y1.to_vec()));
        recent[steps % STALL_STEPS] = chord;
        steps += 1;
        // 進まなくなった（直近の歩の弧長の和が短い）なら止める
        !(stall > 0.0 && steps >= STALL_STEPS && recent.iter().sum::<f64>() < stall)
    });
    crate::ode::Solution { points, truncated }
}

/// 向きの矢印（文書 11 の BD7）。(尾, 先, 太さ・矢じりの大きさの基準) ごとに、ベクトル場の矢印と同じ形の矢印。色は行の色（値は 0）
pub fn oriented(arrows: &[([f64; 3], [f64; 3], f64)], flat: bool) -> Arrows {
    let mut b = Builder::new(flat, arrows.len());
    for &(tail, tip, size) in arrows {
        let (tail, tip) = (b.lift(tail), b.lift(tip));
        b.arrow(tail, tip, 0.0, size);
    }
    b.finish(None, arrows.len())
}

/// 原点からのベクトル。軸は線分、先端は表示範囲に合わせた小さな三角形・円錐。
pub fn vectors(vs: &[[f64; 3]], flat: bool, span: f64) -> Mesh {
    let mut b = Builder::new(flat, vs.len());
    for v in vs {
        let tip = b.lift(if flat { [v[0], v[1], 0.0] } else { *v });
        let length = len(tip);
        if length == 0.0 || !length.is_finite() || tip.iter().any(|&x| !(x as f32).is_finite()) {
            continue;
        }
        let d = scale(tip, 1.0 / length);
        let height = (0.16 * length).min(0.035 * span);
        let radius = 0.36 * height;
        let base = sub(tip, scale(d, height));
        b.mesh.edge_lines.extend(crate::origin::p32([0.0; 3]));
        b.mesh.edge_lines.extend(crate::origin::p32([base[0], base[1] / b.stretch, base[2]]));
        b.mesh.edge_lines.extend([f32::NAN; 3]);
        if flat {
            let side = scale([-d[1], d[0], 0.0], radius);
            let n = [0.0, 0.0, 1.0];
            let left = b.vertex(sub(base, side), n, 0.0);
            let apex = b.vertex(tip, n, 0.0);
            let right = b.vertex(add(base, side), n, 0.0);
            b.mesh.indices.extend([left, apex, right]);
            continue;
        }

        const SIDES: usize = 12;
        let helper = if d[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
        let a = cross(d, helper);
        let a = scale(a, 1.0 / len(a));
        let e = cross(d, a);
        let ring = |step: f64| {
            let angle = std::f64::consts::TAU * step / SIDES as f64;
            add(scale(a, angle.cos()), scale(e, angle.sin()))
        };
        let cap = b.vertex(base, scale(d, -1.0), 0.0);
        for k in 0..SIDES {
            let (r1, r2) = (ring(k as f64), ring((k + 1) as f64));
            let (p, q) = (add(base, scale(r1, radius)), add(base, scale(r2, radius)));
            let normal = |r| scale(add(r, scale(d, 0.36)), 1.0 / 1.0_f64.hypot(0.36));
            let i = b.vertex(p, normal(r1), 0.0);
            let j = b.vertex(q, normal(r2), 0.0);
            let apex = b.vertex(tip, normal(ring(k as f64 + 0.5)), 0.0);
            let i_cap = b.vertex(p, scale(d, -1.0), 0.0);
            let j_cap = b.vertex(q, scale(d, -1.0), 0.0);
            b.mesh.indices.extend([apex, i, j, cap, j_cap, i_cap]);
        }
    }
    // 単色の矢じり。複素数の偏角で塗る頂点値は送らない。
    b.mesh.complex.clear();
    b.mesh.keep_full = true;
    b.mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rotation_field() -> Vec<Program> {
        ["-y", "x", "0 x"].iter().map(|s| Program::compile(&crate::parser::parse(s).unwrap(), &["x", "y", "z"]).unwrap()).collect()
    }

    /// 矢印ごとの (中心, 尾から先への向き, 色の値)。先と尾の中心は、[`Builder::arrow`] の頂点の並びから読む
    fn arrow_axes(a: &Arrows, flat: bool) -> Vec<([f64; 3], [f64; 3], f64)> {
        let per = a.mesh.positions.len() / 3 / a.count;
        let at = |k: usize| [0, 1, 2].map(|c| a.mesh.positions[3 * k + c] as f64);
        (0..a.count)
            .map(|i| {
                let o = i * per;
                let (tail, tip) = if flat {
                    (scale(add(at(o), at(o + 1)), 0.5), at(o + 4))
                } else {
                    // 先の頂点は、羽の s 個の後。尾のふたは、最後の m 個
                    let s = if a.count > 4000 { 6 } else { 8 };
                    let m = s * 3 / 4;
                    let tail = (per - m..per).fold([0.0; 3], |acc, k| add(acc, scale(at(o + k), 1.0 / m as f64)));
                    (tail, at(o + s))
                };
                (scale(add(tail, tip), 0.5), sub(tip, tail), a.mesh.complex[3 * o] as f64)
            })
            .collect()
    }

    #[test]
    fn arrows_follow_the_field() {
        let dom = Domain { lo: [-3.0; 3], hi: [3.0; 3] };
        let a = field(&rotation_field(), None, dom, Style { count: 9, unit: false, flat: false, view: 0.0, plane_pos: 0.0, normal_color: true, home: dom });
        // 9³ の格子のうち、z 軸の上（大きさ 0）の 9 点には矢印が無い
        assert_eq!(a.count, 9 * 9 * 9 - 9);
        for (c, dir, m) in arrow_axes(&a, false) {
            // 矢印は場の向き
            let want = [-c[1], c[0], 0.0];
            assert!(len(cross(dir, want)) < 1e-4 * len(dir) * len(want), "{c:?} {dir:?}");
            assert!(dir[0] * want[0] + dir[1] * want[1] > 0.0);
            assert!(len([c[0], c[1], 0.0]) > 0.1);
            assert!((m - len(want)).abs() < 0.2, "{m} {c:?}");
            // 長さは格子の間隔（6/9）の 0.3〜0.9 倍
            let l = len(dir);
            assert!(l > 0.299 * 6.0 / 9.0 && l < 0.901 * 6.0 / 9.0, "{l}");
        }
        // 色にする値は大きさ
        let (lo, hi) = a.range.unwrap();
        assert!(lo > 0.0 && (hi - (2.0 * (8.0f64 / 3.0).powi(2)).sqrt()).abs() < 1e-9);
        assert!(a.mesh.normals.iter().chain(&a.mesh.positions).all(|v| v.is_finite()));
        // 24³ 本でも 30 万枚程度
        let big = field(&rotation_field(), None, dom, Style { count: 24, unit: true, flat: false, view: 0.0, plane_pos: 0.0, normal_color: true, home: dom });
        assert!(big.mesh.indices.len() / 3 <= 320_000, "{}", big.mesh.indices.len() / 3);
    }

    #[test]
    fn small_arrows_stay_visible() {
        // 大きさが 100 倍違う場でも、小さい矢印は最大の矢印の 1/3 以上の長さ
        let progs: Vec<Program> = ["x^3", "0 x", "0 x"].iter().map(|s| Program::compile(&crate::parser::parse(s).unwrap(), &["x", "y", "z"]).unwrap()).collect();
        let dom = Domain { lo: [-3.0; 3], hi: [3.0; 3] };
        let a = field(&progs, None, dom, Style { count: 9, unit: false, flat: true, view: 0.0, plane_pos: 0.0, normal_color: true, home: dom });
        let ls: Vec<f64> = arrow_axes(&a, true).iter().map(|(_, d, _)| len(*d)).collect();
        let (lo, hi) = ls.iter().fold((f64::INFINITY, 0.0f64), |(a, b), &l| (a.min(l), b.max(l)));
        assert!(lo > hi / 3.2, "{lo} {hi}");
    }

    #[test]
    fn streamlines_of_rotation_are_circles() {
        let dom = Domain { lo: [-3.0; 3], hi: [3.0; 3] };
        let (pts, mags) = streamlines(&rotation_field(), None, dom, 3, false, 0.0, 0.0, false);
        assert!(pts.len() > 300);
        assert_eq!(mags.len() * 3, pts.len());
        // 点ごとの値は、その点での大きさ（回転の場では、軸からの距離）
        for (p, m) in pts.chunks_exact(3).zip(&mags) {
            if !p[0].is_nan() {
                assert!(((p[0] * p[0] + p[1] * p[1]).sqrt() - m).abs() < 1e-3);
            }
        }
        // 1 本ずつ: 半径が変わらない（円）
        let mut cur: Vec<[f32; 3]> = Vec::new();
        let check = |c: &Vec<[f32; 3]>| {
            if let Some(f) = c.first() {
                let r0 = (f[0] * f[0] + f[1] * f[1]).sqrt();
                assert!(c.iter().all(|p| ((p[0] * p[0] + p[1] * p[1]).sqrt() - r0).abs() < 1e-3 && p[2] == f[2]));
            }
        };
        for p in pts.chunks_exact(3) {
            if p[0].is_nan() {
                check(&cur);
                cur.clear();
            } else {
                cur.push([p[0], p[1], p[2]]);
            }
        }
        check(&cur);
    }

    #[test]
    fn flat_arrows_stay_in_the_plane() {
        let dom = Domain { lo: [-3.0; 3], hi: [3.0; 3] };
        let a = field(&rotation_field(), None, dom, Style { count: 18, unit: false, flat: true, view: 0.0, plane_pos: 0.0, normal_color: true, home: dom });
        // 間隔は 6 / 18 を 1・2・5 × 10ⁿ に丸めた 0.5。升の中心は 0.5 の整数倍 + 0.25 で、[-3, 3] に 12 × 12 個（文書 10 の VW3）
        assert_eq!(a.count, 12 * 12);
        for (c, _, _) in arrow_axes(&a, true) {
            for v in [c[0], c[1]] {
                let k = (v - 0.25) / 0.5;
                assert!((k - k.round()).abs() < 1e-5 && v.abs() < 3.0, "{c:?}");
            }
        }
        assert!(a.mesh.positions.chunks_exact(3).all(|p| p[2] == 0.0));
        // 軸の帯 2 枚と矢じり 2 枚
        assert_eq!(a.mesh.indices.len(), a.count * 12);
    }
}
