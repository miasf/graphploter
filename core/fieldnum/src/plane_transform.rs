//! 2 変数のフーリエ変換とラドン変換（文書 30 の DF9）の計算の芯。
//!
//! 図は、真ん中 (cx, cy)・半分の幅 h の正方形を n × n のマスに分け、マスの真ん中の値（集合ならマスに入っている割合）を並べたもの
//! （[`Square`]。横が速く、下の行から）。正方形の外は 0 とみなす。
//!
//! - フーリエ変換の決まり: $\hat f(u,v)=\iint f(x,y)\,e^{-2\pi i(ux+vy)}\,dx\,dy$。周波数は長さ 1 あたりの波の数、位相は座標の原点が基準（[`forward`]）
//! - 戻す計算 [`backward`] は、全部の周波数を通せば標本のままに戻る（丸めの誤差だけ）
//! - ラドン変換の決まり: 角度 θ・距離 s の直線は、正方形の真ん中 c から見て $(p-c)\cdot(\cos\theta,\sin\theta)=s$（[`Sinogram`]・[`line_integral`]）
//! - 投影を足し戻す [`Sinogram::back`]: 角度 m 本で $\frac{\pi}{m}\sum_k q_k(p\cdot n_k)$。$q$ は投影そのもの（ぼける）か、$|\sigma|$ を掛けたもの（元に戻る）

use std::f64::consts::{PI, TAU};

use crate::timefreq::Fft;

/// 調べる正方形と、1 辺のマスの数（フーリエ変換では 2 の累乗）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Square {
    pub center: [f64; 2],
    pub half: f64,
    pub n: usize,
}

impl Square {
    pub fn step(&self) -> f64 {
        2.0 * self.half / self.n as f64
    }

    /// 横（axis = 0）か縦（1）の、k 番目のマスの真ん中
    pub fn at(&self, axis: usize, k: usize) -> f64 {
        self.center[axis] - self.half + (k as f64 + 0.5) * self.step()
    }

    /// となりの周波数との差
    pub fn frequency_step(&self) -> f64 {
        0.5 / self.half
    }

    /// 扱える周波数の端（これより細かい波は、遅い波に化ける）
    pub fn nyquist(&self) -> f64 {
        0.5 * self.n as f64 * self.frequency_step()
    }

    /// 変換の並びの k 番目の、周波数の番号（−n/2 〜 n/2−1）
    pub fn wave(&self, k: usize) -> i64 {
        if k < self.n.div_ceil(2) { k as i64 } else { k as i64 - self.n as i64 }
    }

    /// 周波数の番号の、変換の並びでの場所
    pub fn slot(&self, wave: i64) -> usize {
        wave.rem_euclid(self.n as i64) as usize
    }
}

// ---------------------------------------------------------------------------
// 端の処理
// ---------------------------------------------------------------------------

/// 端をなだらかに 0 にする窓（横の窓 × 縦の窓）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Taper {
    /// 切り取るだけ
    None,
    Hann,
    /// 端で $e^{-4.5}$（σ が半分の幅の 1/3）
    Gauss,
}

impl Taper {
    /// 真ん中からの割合 u（端が ±1）での重み
    pub fn weight(self, u: f64) -> f64 {
        match self {
            Taper::None => 1.0,
            Taper::Hann => 0.5 * (1.0 + (PI * u).cos()),
            Taper::Gauss => (-4.5 * u * u).exp(),
        }
    }

    pub fn apply(self, sq: &Square, f: &mut [f64]) {
        if self == Taper::None {
            return;
        }
        let w: Vec<f64> = (0..sq.n).map(|k| self.weight((2 * k + 1) as f64 / sq.n as f64 - 1.0)).collect();
        for (row, wy) in f.chunks_exact_mut(sq.n).zip(&w) {
            row.iter_mut().zip(&w).for_each(|(v, wx)| *v *= wx * wy);
        }
    }
}

/// 向かい合う端の食い違い [左右, 下上]: 端のマスの値の差の大きさの平均（二乗平均）を、図の中の値の広がり（最大 − 最小）で割ったもの。
/// 変換は図を敷きつめたものとして扱うので、食い違いは「跳び」になり、その向きの軸に沿った明るい筋を作る
pub fn edge_jumps(sq: &Square, f: &[f64]) -> [f64; 2] {
    let n = sq.n;
    let (lo, hi) = f.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(*v), b.max(*v)));
    if !(hi > lo) || n < 4 {
        return [0.0; 2];
    }
    // 敷きつめても滑らかに続く図なら、端どうしの差は、となりのマスどうしの差（全体の平均）くらいしかない。それを引いて、跳びだけを残す
    let one = |v: &dyn Fn(usize, usize) -> f64| {
        let gap = |i: usize, j: usize| ((0..n).map(|k| (v(i, k) - v(j, k)).powi(2)).sum::<f64>() / n as f64).sqrt();
        let usual = ((1..n).map(|i| gap(i, i - 1).powi(2)).sum::<f64>() / (n - 1) as f64).sqrt();
        ((gap(0, n - 1) - usual) / (hi - lo)).max(0.0)
    };
    [one(&|i, k| f[k * n + i]), one(&|i, k| f[i * n + k])]
}

// ---------------------------------------------------------------------------
// フーリエ変換
// ---------------------------------------------------------------------------

fn both_ways(n: usize, z: &mut [[f64; 2]], back: bool) {
    let fft = Fft::new(n);
    let mut turned = vec![[0.0; 2]; z.len()];
    for _ in 0..2 {
        z.chunks_exact_mut(n).for_each(|row| fft.run(row, back));
        for (j, row) in z.chunks_exact(n).enumerate() {
            for (i, v) in row.iter().enumerate() {
                turned[i * n + j] = *v;
            }
        }
        z.copy_from_slice(&turned);
    }
}

/// $\hat f$ の値。並びは [`Square::wave`] の順（横の番号が速い）
pub fn forward(sq: &Square, f: &[f64]) -> Vec<[f64; 2]> {
    let n = sq.n;
    assert_eq!(f.len(), n * n);
    let mut z: Vec<[f64; 2]> = f.iter().map(|v| [*v, 0.0]).collect();
    both_ways(n, &mut z, false);
    let area = sq.step() * sq.step();
    // 標本の始まり（左下のマスの真ん中）の分だけ位相を戻す
    let turn = |axis: usize| -> Vec<[f64; 2]> {
        let start = sq.at(axis, 0);
        (0..n).map(|k| (-TAU * (sq.wave(k) as f64 * sq.frequency_step() * start).fract()).sin_cos()).map(|(s, c)| [c, s]).collect()
    };
    let (tx, ty) = (turn(0), turn(1));
    for (row, b) in z.chunks_exact_mut(n).zip(&ty) {
        for (v, a) in row.iter_mut().zip(&tx) {
            let t = [a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]];
            *v = [area * (v[0] * t[0] - v[1] * t[1]), area * (v[0] * t[1] + v[1] * t[0])];
        }
    }
    z
}

/// 周波数ごとの重み `pass(u, v)`（0〜1。$(u,v)$ と $(-u,-v)$ で同じ）を掛けて、戻した図
pub fn backward(sq: &Square, spectrum: &[[f64; 2]], pass: &dyn Fn(f64, f64) -> f64) -> Vec<f64> {
    let n = sq.n;
    let df = sq.frequency_step();
    let mut z = spectrum.to_vec();
    let turn = |axis: usize| -> Vec<[f64; 2]> {
        let start = sq.at(axis, 0);
        (0..n).map(|k| (TAU * (sq.wave(k) as f64 * df * start).fract()).sin_cos()).map(|(s, c)| [c, s]).collect()
    };
    let (tx, ty) = (turn(0), turn(1));
    for (l, (row, b)) in z.chunks_exact_mut(n).zip(&ty).enumerate() {
        let v = sq.wave(l) as f64 * df;
        for (k, (z, a)) in row.iter_mut().zip(&tx).enumerate() {
            let w = pass(sq.wave(k) as f64 * df, v) * df * df;
            let t = [a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]];
            *z = [w * (z[0] * t[0] - z[1] * t[1]), w * (z[0] * t[1] + z[1] * t[0])];
        }
    }
    both_ways(n, &mut z, true);
    z.into_iter().map(|z| z[0]).collect()
}

/// 通す周波数の形
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Region {
    All,
    /// 原点を中心にした、半径の円の中（低いほうだけ）
    Disk(f64),
    /// 内と外の半径の間の輪
    Ring(f64, f64),
    /// 原点を通る向き（ラジアン）の直線のまわりの、半分の幅の帯
    Strip(f64, f64),
    /// 点 (u, v) と、反対側の点 (−u, −v) のまわりの、半径の円 2 つ
    Spot([f64; 2], f64),
}

/// 通す周波数
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pass {
    pub region: Region,
    /// 形の外を通すか（円なら、高いほうだけ）
    pub outside: bool,
    /// 縁をなだらかにするか（半径の 0.75〜1.25 倍の間で 1 → 0）
    pub soft: bool,
}

impl Pass {
    pub const ALL: Pass = Pass { region: Region::All, outside: false, soft: false };

    /// 周波数 (u, v) に掛ける重み
    pub fn weight(&self, u: f64, v: f64) -> f64 {
        let inside = |d: f64, r: f64| {
            if !self.soft {
                return if d <= r * (1.0 + 1e-12) { 1.0 } else { 0.0 };
            }
            if r <= 0.0 {
                return if d <= 0.0 { 1.0 } else { 0.0 };
            }
            let t = ((d / r - 0.75) / 0.5).clamp(0.0, 1.0);
            0.5 * (1.0 + (PI * t).cos())
        };
        let w = match self.region {
            Region::All => return 1.0,
            Region::Disk(r) => inside(u.hypot(v), r),
            Region::Ring(a, b) => {
                let (a, b) = (a.min(b), a.max(b));
                let d = u.hypot(v);
                // 内の縁はちょうどの所も通す
                let hole = if a <= 0.0 { 0.0 } else if self.soft { inside(d, a) } else if d < a * (1.0 - 1e-12) { 1.0 } else { 0.0 };
                inside(d, b) * (1.0 - hole)
            }
            Region::Strip(t, w) => inside((u * t.sin() - v * t.cos()).abs(), w),
            Region::Spot([a, b], r) => inside((u - a).hypot(v - b), r).max(inside((u + a).hypot(v + b), r)),
        };
        if self.outside { 1.0 - w } else { w }
    }
}

/// 重みを掛けた後に残るエネルギーの割合（$\iint|\hat f|^2$ の比。図がすべて 0 なら 1）
pub fn share(sq: &Square, spectrum: &[[f64; 2]], pass: &dyn Fn(f64, f64) -> f64) -> f64 {
    let df = sq.frequency_step();
    let (mut kept, mut all) = (0.0, 0.0);
    for (l, row) in spectrum.chunks_exact(sq.n).enumerate() {
        for (k, z) in row.iter().enumerate() {
            let e = z[0] * z[0] + z[1] * z[1];
            all += e;
            kept += e * pass(sq.wave(k) as f64 * df, sq.wave(l) as f64 * df).powi(2);
        }
    }
    if all > 0.0 { kept / all } else { 1.0 }
}

/// 全体のエネルギーの割合 `part` が入る、いちばん小さい正方形 $|u|,|v|\le F$ の F
pub fn reach(sq: &Square, spectrum: &[[f64; 2]], part: f64) -> f64 {
    let n = sq.n;
    let mut rings = vec![0.0; n / 2 + 1];
    for (l, row) in spectrum.chunks_exact(n).enumerate() {
        for (k, z) in row.iter().enumerate() {
            let d = sq.wave(k).unsigned_abs().max(sq.wave(l).unsigned_abs()) as usize;
            rings[d] += z[0] * z[0] + z[1] * z[1];
        }
    }
    let all: f64 = rings.iter().sum();
    let mut sum = 0.0;
    let k = rings.iter().position(|e| {
        sum += e;
        sum >= part * all
    });
    k.unwrap_or(n / 2) as f64 * sq.frequency_step()
}

// ---------------------------------------------------------------------------
// 直線の上の積分
// ---------------------------------------------------------------------------

/// 直線（角度 θ・真ん中からの距離 s）が正方形の中を通る区間。直線の上の点は $c+s\,n+t\,n^\perp$、$n=(\cos\theta,\sin\theta)$、$n^\perp=(-\sin\theta,\cos\theta)$
pub fn chord(sq: &Square, theta: f64, s: f64) -> Option<[f64; 2]> {
    let (sin, cos) = theta.sin_cos();
    let (mut lo, mut hi) = (f64::NEG_INFINITY, f64::INFINITY);
    for (p, d) in [(s * cos, -sin), (s * sin, cos)] {
        if d.abs() < 1e-15 {
            if p.abs() > sq.half {
                return None;
            }
            continue;
        }
        let (a, b) = ((-sq.half - p) / d, (sq.half - p) / d);
        lo = lo.max(a.min(b));
        hi = hi.min(a.max(b));
    }
    (lo < hi).then_some([lo, hi])
}

/// 区間の上の積分。跳びのある関数でも、跳びのまわりの区間を半分に割り続けて求める。`f` はまとめて値を出す関数
pub fn integrate(f: &mut dyn FnMut(&[f64]) -> Vec<f64>, a: f64, b: f64) -> f64 {
    // 5 点のガウス・ロバット（両端の値も使う。端と内の点の間にある跳びを見落とさない）
    let inner = (3.0f64 / 7.0).sqrt();
    let nodes = [(-1.0, 0.1), (-inner, 49.0 / 90.0), (0.0, 32.0 / 45.0), (inner, 49.0 / 90.0), (1.0, 0.1)];
    const PANELS: usize = 512;
    let mut sums = |list: &[[f64; 2]]| -> Vec<[f64; 2]> {
        let ts: Vec<f64> = list.iter().flat_map(|[a, b]| nodes.map(|(x, _)| 0.5 * (a + b) + 0.5 * (b - a) * x)).collect();
        let vs = f(&ts);
        list.iter()
            .zip(vs.chunks_exact(5))
            .map(|([a, b], v)| {
                let half = 0.5 * (b - a);
                [half * v.iter().zip(&nodes).map(|(v, (_, w))| v * w).sum::<f64>(), half * v.iter().zip(&nodes).map(|(v, (_, w))| v.abs() * w).sum::<f64>()]
            })
            .collect()
    };
    let mut open: Vec<[f64; 2]> = (0..PANELS).map(|k| [k, k + 1].map(|k| a + (b - a) * k as f64 / PANELS as f64)).collect();
    let mut rough = sums(&open);
    let size = rough.iter().map(|v| v[1]).sum::<f64>().max(f64::MIN_POSITIVE);
    let mut total = 0.0;
    for depth in 0..44 {
        let halves: Vec<[f64; 2]> = open.iter().flat_map(|[a, b]| [[*a, 0.5 * (a + b)], [0.5 * (a + b), *b]]).collect();
        let fine = sums(&halves);
        let (mut next, mut kept) = (Vec::new(), Vec::new());
        for (k, r) in rough.iter().enumerate() {
            let pair = [fine[2 * k], fine[2 * k + 1]];
            // 割り続ける所が増えすぎたら（どこでも荒れた関数）、今の値で打ち切る
            if (pair[0][0] + pair[1][0] - r[0]).abs() <= 1e-13 * size || depth == 43 || open.len() > 8 * PANELS {
                total += pair[0][0] + pair[1][0];
            } else {
                next.extend([halves[2 * k], halves[2 * k + 1]]);
                kept.extend(pair);
            }
        }
        if next.is_empty() {
            break;
        }
        (open, rough) = (next, kept);
    }
    total
}

/// 直線の上の積分（正方形の中だけ）。`f(xs, ys)` は点ごとの値
pub fn line_integral(sq: &Square, theta: f64, s: f64, f: &mut dyn FnMut(&[f64], &[f64]) -> Vec<f64>) -> f64 {
    let Some([a, b]) = chord(sq, theta, s) else { return 0.0 };
    let (sin, cos) = theta.sin_cos();
    let mut on = |ts: &[f64]| {
        let xs: Vec<f64> = ts.iter().map(|t| sq.center[0] + s * cos - t * sin).collect();
        let ys: Vec<f64> = ts.iter().map(|t| sq.center[1] + s * sin + t * cos).collect();
        f(&xs, &ys)
    };
    integrate(&mut on, a, b)
}

/// 角度と距離の図（ラドン変換）。角度は $\pi k/m$（$k<m$）、距離は −S〜S を等分したマスの真ん中
#[derive(Debug, Clone)]
pub struct Sinogram {
    pub angles: usize,
    pub bins: usize,
    /// 距離の端 S（正方形の角までの長さ）
    pub reach: f64,
    /// 角度ごとに、距離の小さいほうから
    pub data: Vec<f64>,
}

impl Sinogram {
    pub fn empty(sq: &Square, angles: usize, bins: usize) -> Sinogram {
        Sinogram { angles, bins, reach: sq.half * 2f64.sqrt(), data: Vec::with_capacity(angles * bins) }
    }

    pub fn step(&self) -> f64 {
        2.0 * self.reach / self.bins as f64
    }

    pub fn offset(&self, k: usize) -> f64 {
        -self.reach + (k as f64 + 0.5) * self.step()
    }

    pub fn done(&self) -> bool {
        self.data.len() == self.angles * self.bins
    }

    /// 次の角度の投影を足す
    pub fn advance(&mut self, sq: &Square, f: &[f64]) {
        let theta = PI * (self.data.len() / self.bins) as f64 / self.angles as f64;
        let row = self.project(sq, f, theta);
        self.data.extend(row);
    }

    /// 角度 θ の投影（距離のマスごと）。値は図のマスの間を直線でつないで読む（マスの幅ごとに足す）
    pub fn project(&self, sq: &Square, f: &[f64], theta: f64) -> Vec<f64> {
        let mut out = Vec::with_capacity(self.bins);
        let (sin, cos) = theta.sin_cos();
        let (h, n) = (sq.step(), sq.n as i64);
        let get = |i: i64, j: i64| if (0..n).contains(&i) && (0..n).contains(&j) { f[(j * n + i) as usize] } else { 0.0 };
        for k in 0..self.bins {
            let s = self.offset(k);
            // 端のマスの外側へも 1 マス分、直線で 0 に下がる
            let wide = Square { half: sq.half + h, ..*sq };
            let Some([a, b]) = chord(&wide, theta, s) else {
                out.push(0.0);
                continue;
            };
            let count = ((b - a) / h).ceil().max(1.0) as usize;
            let dt = (b - a) / count as f64;
            let place = |p: f64| (p + sq.half) / h - 0.5;
            let mut sum = 0.0;
            for m in 0..count {
                let t = a + (m as f64 + 0.5) * dt;
                let (x, y) = (place(s * cos - t * sin), place(s * sin + t * cos));
                let (i, j) = (x.floor(), y.floor());
                let (p, q) = (x - i, y - j);
                let (i, j) = (i as i64, j as i64);
                sum += (1.0 - q) * ((1.0 - p) * get(i, j) + p * get(i + 1, j)) + q * ((1.0 - p) * get(i, j + 1) + p * get(i + 1, j + 1));
            }
            out.push(sum * dt);
        }
        out
    }

    pub fn of(sq: &Square, f: &[f64], angles: usize, bins: usize) -> Sinogram {
        let mut s = Sinogram::empty(sq, angles, bins);
        while !s.done() {
            s.advance(sq, f);
        }
        s
    }

    /// 角度の番号 k の投影
    pub fn row(&self, k: usize) -> &[f64] {
        &self.data[k * self.bins..(k + 1) * self.bins]
    }

    /// 投影ごとにフィルターを掛けたもの
    pub fn filtered(&self, filter: Filter) -> Sinogram {
        if filter == Filter::None {
            return self.clone();
        }
        let n = (2 * self.bins).next_power_of_two();
        let (fft, d) = (Fft::new(n), self.step());
        // |σ| を、標本の間隔 d で扱える周波数までに切ったものの、距離の側の形（0 の周波数の値が正しくなる）
        let mut kernel = vec![[0.0; 2]; n];
        for (k, v) in kernel.iter_mut().enumerate() {
            let j = k.min(n - k);
            v[0] = if j == 0 { 0.25 / (d * d) } else if j % 2 == 1 { -1.0 / (PI * j as f64 * d).powi(2) } else { 0.0 };
        }
        fft.run(&mut kernel, false);
        let gain: Vec<f64> = kernel
            .iter()
            .enumerate()
            .map(|(k, v)| {
                let at = k.min(n - k) as f64 / (n / 2) as f64;
                let calm = if filter == Filter::Hann { 0.5 * (1.0 + (PI * at).cos()) } else { 1.0 };
                v[0] * d * calm / n as f64
            })
            .collect();
        let mut data = Vec::with_capacity(self.data.len());
        for k in 0..self.angles {
            let mut z: Vec<[f64; 2]> = self.row(k).iter().map(|v| [*v, 0.0]).chain(std::iter::repeat([0.0; 2])).take(n).collect();
            fft.run(&mut z, false);
            z.iter_mut().zip(&gain).for_each(|(z, g)| *z = [z[0] * g, z[1] * g]);
            fft.run(&mut z, true);
            data.extend(z[..self.bins].iter().map(|z| z[0]));
        }
        Sinogram { data, ..self.clone() }
    }

    /// 角度を `every` 本おきに使って足し戻した図（正方形 `sq` のマスの真ん中の値）
    pub fn back(&self, sq: &Square, every: usize) -> Vec<f64> {
        let used: Vec<usize> = (0..self.angles).step_by(every.max(1)).collect();
        let (d, weight) = (self.step(), PI / used.len() as f64);
        let mut out = vec![0.0; sq.n * sq.n];
        let last = self.bins as f64 - 1.0;
        for k in used {
            let (sin, cos) = (PI * k as f64 / self.angles as f64).sin_cos();
            let q = self.row(k);
            for (j, row) in out.chunks_exact_mut(sq.n).enumerate() {
                let y = sq.at(1, j) - sq.center[1];
                for (i, v) in row.iter_mut().enumerate() {
                    let x = sq.at(0, i) - sq.center[0];
                    let at = ((x * cos + y * sin + self.reach) / d - 0.5).clamp(0.0, last);
                    let low = (at as usize).min(self.bins - 2);
                    let p = at - low as f64;
                    *v += weight * ((1.0 - p) * q[low] + p * q[low + 1]);
                }
            }
        }
        out
    }
}

/// 足し戻す前に投影に掛けるもの
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Filter {
    /// 掛けない（$1/r$ でぼけた図になる）
    None,
    /// $|\sigma|$（元の図に戻る）
    Ramp,
    /// $|\sigma|$ に、速い波を弱めるハン窓を掛けたもの（ざらつきが減り、少しぼける）
    Hann,
}

/// 図どうしのずれ（二乗平均）を、2 つ目の図の値の広がり（最大 − 最小）で割ったもの
pub fn difference(a: &[f64], b: &[f64]) -> f64 {
    let (lo, hi) = b.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), v| (l.min(*v), h.max(*v)));
    let mean = a.iter().zip(b).map(|(a, b)| (a - b).powi(2)).sum::<f64>() / a.len().max(1) as f64;
    if hi > lo { mean.sqrt() / (hi - lo) } else { mean.sqrt() }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SQ: Square = Square { center: [0.0; 2], half: 4.0, n: 64 };

    fn grid(sq: &Square, f: impl Fn(f64, f64) -> f64) -> Vec<f64> {
        (0..sq.n * sq.n).map(|k| f(sq.at(0, k % sq.n), sq.at(1, k / sq.n))).collect()
    }

    #[track_caller]
    fn near(a: f64, b: f64, tol: f64) {
        assert!((a - b).abs() <= tol, "{a} と {b}（許す差 {tol}）");
    }

    fn at(sq: &Square, z: &[[f64; 2]], u: i64, v: i64) -> [f64; 2] {
        z[sq.slot(v) * sq.n + sq.slot(u)]
    }

    #[test]
    fn a_gaussian_turns_into_itself() {
        // e^{-π(x²+y²)} の変換は e^{-π(u²+v²)}（位相は 0）
        let z = forward(&SQ, &grid(&SQ, |x, y| (-PI * (x * x + y * y)).exp()));
        let df = SQ.frequency_step();
        for (u, v) in [(0, 0), (4, 0), (0, -8), (5, 6), (-9, 3)] {
            let [a, b] = at(&SQ, &z, u, v);
            near(a, (-PI * df * df * (u * u + v * v) as f64).exp(), 1e-12);
            near(b, 0.0, 1e-12);
        }
    }

    #[test]
    fn a_shift_only_turns_the_phase() {
        // (a, b) だけずらすと e^{-2πi(ua+vb)} が掛かる。正方形の真ん中が原点でなくても、位相の基準は原点
        let (a, b) = (0.7, -0.3);
        let f = |x: f64, y: f64| (-PI * ((x - a).powi(2) + (y - b).powi(2))).exp();
        for sq in [SQ, Square { center: [1.0, 0.5], ..SQ }] {
            let z = forward(&sq, &grid(&sq, f));
            for (u, v) in [(1, 0), (0, 3), (2, -5)] {
                let (p, q) = (u as f64 * sq.frequency_step(), v as f64 * sq.frequency_step());
                let (size, turn) = ((-PI * (p * p + q * q)).exp(), -TAU * (p * a + q * b));
                let got = at(&sq, &z, u, v);
                near(got[0], size * turn.cos(), 1e-9);
                near(got[1], size * turn.sin(), 1e-9);
            }
        }
    }

    #[test]
    fn a_plane_wave_is_two_points() {
        // cos 2π(x + y/2): (1, 1/2) と (−1, −1/2) に、面積の半分。ほかは 0
        let z = forward(&SQ, &grid(&SQ, |x, y| (TAU * (x + 0.5 * y)).cos()));
        for (k, z) in z.iter().enumerate() {
            let on = [(8, 4), (-8, -4)].contains(&(SQ.wave(k % 64), SQ.wave(k / 64)));
            near(z[0].hypot(z[1]), if on { 32.0 } else { 0.0 }, 1e-9);
        }
    }

    #[test]
    fn everything_passed_comes_back() {
        let f = grid(&Square { center: [0.3, -2.0], ..SQ }, |x, y| x * y.sin() + if x > 0.4 { 3.0 } else { 0.0 });
        let sq = Square { center: [0.3, -2.0], ..SQ };
        let z = forward(&sq, &f);
        let back = backward(&sq, &z, &|u, v| Pass::ALL.weight(u, v));
        assert!(f.iter().zip(&back).all(|(a, b)| (a - b).abs() < 1e-11));
        // 低いほうと高いほうの和も元に戻る（縁がなだらかでも）
        for soft in [false, true] {
            let low = Pass { region: Region::Disk(1.3), outside: false, soft };
            let high = Pass { outside: true, ..low };
            let [a, b] = [low, high].map(|p| backward(&sq, &z, &|u, v| p.weight(u, v)));
            assert!(f.iter().zip(a.iter().zip(&b)).all(|(f, (a, b))| (f - a - b).abs() < 1e-11));
        }
    }

    #[test]
    fn regions_pick_their_waves() {
        let f = grid(&SQ, |x, y| 5.0 + (TAU * 0.5 * x).cos() + (TAU * 2.0 * y).cos());
        let z = forward(&SQ, &f);
        let kept = |region, outside| backward(&SQ, &z, &move |u, v| Pass { region, outside, soft: false }.weight(u, v));
        let same = |got: Vec<f64>, want: &dyn Fn(f64, f64) -> f64| assert!(got.iter().zip(grid(&SQ, want)).all(|(a, b)| (a - b).abs() < 1e-10));
        same(kept(Region::Disk(1.0), false), &|x, _| 5.0 + (TAU * 0.5 * x).cos());
        same(kept(Region::Disk(1.0), true), &|_, y| (TAU * 2.0 * y).cos());
        same(kept(Region::Ring(0.25, 0.5), false), &|x, _| (TAU * 0.5 * x).cos());
        same(kept(Region::Strip(PI / 2.0, 0.1), false), &|_, y| 5.0 + (TAU * 2.0 * y).cos());
        same(kept(Region::Spot([0.0, 2.0], 0.1), false), &|_, y| (TAU * 2.0 * y).cos());
        // エネルギーの割合: 25 と 1/2 と 1/2
        near(share(&SQ, &z, &|u, v| Pass { region: Region::Disk(0.1), outside: false, soft: false }.weight(u, v)), 25.0 / 26.0, 1e-12);
        near(reach(&SQ, &z, 0.99), 2.0, 1e-12);
    }

    #[test]
    fn cut_edges_are_noticed_on_their_axis() {
        // 横に傾いた図は左右の端が跳ぶ。端で 0 の山・周期の合う波は跳ばない。周期の合わない波は跳ぶ
        let [a, b] = edge_jumps(&SQ, &grid(&SQ, |x, _| x));
        assert!(a > 0.9 && b < 1e-12, "{a} {b}");
        for calm in [edge_jumps(&SQ, &grid(&SQ, |x, y| (-x * x - y * y).exp())), edge_jumps(&SQ, &grid(&SQ, |x, y| (TAU * (x + 0.5 * y)).cos()))] {
            assert!(calm.iter().all(|v| *v < 0.01), "{calm:?}");
        }
        let [a, b] = edge_jumps(&SQ, &grid(&SQ, |_, y| (TAU * 0.3 * y).cos()));
        let c = edge_jumps(&SQ, &grid(&SQ, |_, y| (TAU * 0.3 * y).sin()));
        assert!(a < 1e-12 && b < 0.02 && c[1] > 0.1, "{a} {b} {c:?}");
    }

    #[test]
    fn a_disk_has_the_chord_lengths() {
        let r = 1.5;
        for s in [0.0f64, 0.4, -1.0, 1.49, 1.6] {
            let got = line_integral(&SQ, 0.7, s, &mut |xs, ys| xs.iter().zip(ys).map(|(x, y)| if x * x + y * y <= r * r { 1.0 } else { 0.0 }).collect());
            near(got, 2.0 * (r * r - s * s).max(0.0).sqrt(), 1e-9);
        }
        // 正方形の外は数えない: 1 の積分は、横の線なら 8、斜めの線なら 8√2
        near(line_integral(&SQ, PI / 2.0, 1.0, &mut |xs, _| vec![1.0; xs.len()]), 8.0, 1e-9);
        near(line_integral(&SQ, PI / 4.0, 0.0, &mut |xs, _| vec![1.0; xs.len()]), 8.0 * 2f64.sqrt(), 1e-9);
        assert_eq!(chord(&SQ, 0.0, 4.5), None);
    }

    #[test]
    fn projections_follow_shifts_and_turns() {
        // e^{-π|p-a|²} の投影は e^{-π(s-a·n)²}
        let sq = Square { n: 128, ..SQ };
        let a = [1.0, -0.5];
        let g = Sinogram::of(&sq, &grid(&sq, |x, y| (-PI * ((x - a[0]).powi(2) + (y - a[1]).powi(2))).exp()), 12, 128);
        for k in 0..12 {
            let (sin, cos) = (PI * k as f64 / 12.0).sin_cos();
            for b in 0..128 {
                near(g.row(k)[b], (-PI * (g.offset(b) - a[0] * cos - a[1] * sin).powi(2)).exp(), 3e-3);
            }
        }
        // どの角度の投影も、足せば全体の積分 1
        for k in 0..12 {
            near(g.row(k).iter().sum::<f64>() * g.step(), 1.0, 2e-3);
        }
    }

    #[test]
    fn filtered_projections_rebuild_the_picture() {
        let sq = Square { n: 128, ..SQ };
        let f = grid(&sq, |x, y| (-PI * ((x - 1.0).powi(2) + y * y) / 2.0).exp());
        let g = Sinogram::of(&sq, &f, 180, 182);
        let sharp = g.filtered(Filter::Ramp);
        let off: Vec<f64> = [60, 20, 10, 1].map(|e| difference(&sharp.back(&sq, e), &f)).to_vec();
        assert!(off.windows(2).all(|w| w[1] < w[0]) && off[3] < 1e-3, "{off:?}");
        // フィルターなしは 1/r でぼける: 山の真ん中の値は ∫₀^π p(0) dθ = π√2
        let blurred = g.back(&sq, 1);
        let top = blurred.iter().copied().fold(0.0, f64::max);
        near(top, PI * 2f64.sqrt(), 0.02);
        assert!(difference(&g.filtered(Filter::Hann).back(&sq, 1), &f) < 0.02);
    }

    #[test]
    fn jumps_are_integrated_sharply() {
        let mut step = |ts: &[f64]| ts.iter().map(|t| if *t < 1.0 / 3.0 { 1.0 } else { t * t }).collect::<Vec<_>>();
        near(integrate(&mut step, 0.0, 1.0), 1.0 / 3.0 + (1.0 - 1.0 / 27.0) / 3.0, 1e-10);
        near(integrate(&mut |ts| vec![0.0; ts.len()], 0.0, 1.0), 0.0, 0.0);
    }
}
