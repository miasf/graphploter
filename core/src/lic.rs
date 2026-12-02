//! LIC（線積分たたみ込み）。文書 4（`docs/plan-visual-extras.md`）の B2（試作）・B3（ベクトル場の ⚙）。
//!
//! 白黒の砂嵐の模様を、ベクトル場の流れに沿ってなぞって平均する。流れの向きが「筋」になって見える。
//!
//! - 場は、画素の角の格子（まわりに `pad` 画素の余白を付けた (w + 2·pad + 1)(h + 2·pad + 1) 点）で一度だけ計算し、
//!   間は双一次の補間で読む（式を何度も計算しない）
//! - 雑音は、平面の格子（画素の大きさの正方形。原点にそろえる）の番号から作る。表示範囲を画素の整数倍だけ動かすと、
//!   同じ模様がそのままずれる（表示範囲を動かしても模様が泳がない）
//! - 余白があるので、画像の端の画素も、画像の外まで流れをたどれる（ずらした絵と、重なる所で同じ値になる）

use crate::eval::{as_real, Program};
use num_complex::Complex64 as C;
use std::ops::Range;

/// 1 歩の長さ（画素）
pub const STEP: f64 = 0.7;

/// 片側 `length` 歩でたどるのに要る余白（画素）
pub fn pad_for(length: usize) -> usize {
    (STEP * length as f64).ceil() as usize + 1
}

/// 画素の角の格子で計算したベクトル場
#[derive(Debug, Clone)]
pub struct FieldGrid {
    /// 画像の画素の数
    pub w: usize,
    pub h: usize,
    /// 画像の範囲 [x の最小, x の最大, y の最小, y の最大]（余白を含まない）
    pub rect: [f64; 4],
    /// 余白（画素）
    pub pad: usize,
    /// 持っている角の格子の最初の行（余白を含めた格子の番号）。画像全体なら 0。
    /// 画像を横の帯に分けて計算するとき（B8）は、帯の画像の行 r0..r1 に要る行 r0..r1 + 2·pad + 1 だけを持つ
    pub row0: usize,
    /// 角の点の場（行ごと。行 0 が y の最小。横 w + 2·pad + 1 点。有限でない値は 0）
    pub vx: Vec<f32>,
    pub vy: Vec<f32>,
}

impl FieldGrid {
    /// 角の格子の横の点の数
    pub fn cols(&self) -> usize {
        self.w + 2 * self.pad + 1
    }

    /// 画像全体の角の格子の縦の点の数
    fn rows(&self) -> usize {
        self.h + 2 * self.pad + 1
    }

    /// 持っている角の格子の行の数
    fn stored_rows(&self) -> usize {
        self.vx.len() / self.cols()
    }

    /// この格子で LIC を求める画像の行（画像全体なら 0..h）
    pub fn image_rows(&self) -> Range<usize> {
        self.row0..self.row0 + self.stored_rows() - 2 * self.pad - 1
    }

    /// 画素の大きさ
    fn cell(&self) -> (f64, f64) {
        ((self.rect[1] - self.rect[0]) / self.w as f64, (self.rect[3] - self.rect[2]) / self.h as f64)
    }

    /// 画素 (i, j)（j は画像全体の行の番号）の中心での |F|（角の 4 点の平均の大きさ）
    pub fn magnitude(&self, i: usize, j: usize) -> f32 {
        let cols = self.cols();
        let k = (j - self.row0 + self.pad) * cols + i + self.pad;
        let ax = (self.vx[k] + self.vx[k + 1] + self.vx[k + cols] + self.vx[k + cols + 1]) / 4.0;
        let ay = (self.vy[k] + self.vy[k + 1] + self.vy[k + cols] + self.vy[k + cols + 1]) / 4.0;
        ax.hypot(ay)
    }
}

/// 場の式（2 つ。変数は x, y と、3 つ目があれば `slice` に固定する変数（ローレンツの断面の z・時間に頼る場の t））を、
/// 画素の角の格子で計算する。`pad` は余白の画素の数（[`pad_for`]）
pub fn sample_field(progs: &[Program], rect: [f64; 4], w: usize, h: usize, slice: f64, pad: usize) -> FieldGrid {
    sample_field_rows(progs, rect, w, h, slice, pad, 0..h)
}

/// [`sample_field`] の、画像の行 `rows` の LIC に要る角の格子の行（r0..r1 + 2·pad + 1）だけ（帯に分けて計算するとき。B8）。
/// 点の座標は画像全体の番号で決めるので、同じ点では [`sample_field`] と同じ値
pub fn sample_field_rows(progs: &[Program], rect: [f64; 4], w: usize, h: usize, slice: f64, pad: usize, rows: Range<usize>) -> FieldGrid {
    assert!(progs.len() >= 2 && w > 0 && h > 0);
    let r0 = rows.start.min(h);
    let r1 = rows.end.min(h).max(r0);
    let nx = w + 2 * pad + 1;
    let (dx, dy) = ((rect[1] - rect[0]) / w as f64, (rect[3] - rect[2]) / h as f64);
    let n = nx * (r1 - r0 + 2 * pad + 1);
    let mut xs = Vec::with_capacity(n);
    let mut ys = Vec::with_capacity(n);
    for j in r0..r1 + 2 * pad + 1 {
        let y = rect[2] + (j as f64 - pad as f64) * dy;
        for i in 0..nx {
            xs.push(rect[0] + (i as f64 - pad as f64) * dx);
            ys.push(y);
        }
    }
    let ss = vec![slice; n];
    let mut buf = vec![C::new(0.0, 0.0); n];
    let mut comp = |p: &Program| -> Vec<f32> {
        let all: [&[f64]; 3] = [&xs, &ys, &ss];
        p.eval_batch(&all[..p.vars().len().min(3)], &mut buf);
        buf.iter()
            .map(|&z| {
                let v = as_real(z);
                if v.is_finite() { v as f32 } else { 0.0 }
            })
            .collect()
    };
    let vx = comp(&progs[0]);
    let vy = comp(&progs[1]);
    FieldGrid { w, h, rect, pad, row0: r0, vx, vy }
}

/// 整数の組 → [0, 1) の決まった値（白色雑音。SplitMix64 の混ぜ方）
pub fn lattice_noise(i: i64, j: i64) -> f32 {
    let mut z = (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (j as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z >> 40) as f32 / (1u64 << 24) as f32
}

/// LIC: 画素ごとに、場の向きに沿って前と後ろへ `length` 歩（1 歩 [`STEP`] 画素）たどり、通った所の雑音を平均する。
/// 結果は画素ごとの濃さ（0〜1。行 0 が y の最小）。場が 0 の所では、たどらずにその画素の雑音のまま。
/// 余白の外に出たら、その向きはそこまで。格子が帯（[`sample_field_rows`]）なら、その帯の行（[`FieldGrid::image_rows`]）の分だけ。
/// たどる所は画素の中心から片側 `length`·0.7 画素（< 余白）までなので、帯の格子の中に収まる。座標は画像全体の番号で計算するので、
/// 帯ごとに求めてつないでも、画像全体で求めた値と同じ
pub fn lic(f: &FieldGrid, length: usize) -> Vec<f32> {
    let (dx, dy) = f.cell();
    let (nx, ny) = (f.cols(), f.rows());
    let rows = f.image_rows();
    let row0 = f.row0;
    // 平面の格子の番号 = floor(x / dx)。余白の左下の角の番号を整数の部分と端数に分けて持つ
    // （画素の整数倍だけずらすと、整数の部分だけが変わる）
    let ox = f.rect[0] / dx - f.pad as f64;
    let oy = f.rect[2] / dy - f.pad as f64;
    let (oxi, oyi) = (ox.floor(), oy.floor());
    let (oxf, oyf) = (ox - oxi, oy - oyi);
    // 雑音の表: 格子の座標 (gx, gy) の升は (floor(gx + oxf), floor(gy + oyf))。gx ≤ nx − 1 なので 0〜nx。
    // 縦は、持っている格子の行（row0 から）と、その 1 つ上まで
    let tx = nx + 1;
    let ty = f.stored_rows() + 1;
    let mut table = Vec::with_capacity(tx * ty);
    for j in 0..ty {
        for i in 0..tx {
            table.push(lattice_noise(oxi as i64 + i as i64, oyi as i64 + (row0 + j) as i64));
        }
    }
    let noise = |gx: f64, gy: f64| table[((gy + oyf) as usize - row0) * tx + (gx + oxf) as usize];
    // 向きは画素の単位で決める（画素の大きさが縦と横で違ってもよい）。向きだけを使うので、縦横の比 dx/dy だけ掛ける
    // （1/dx を掛けると、深く拡大したときに f32 があふれる）
    let aspect = (dx / dy) as f32;
    let (xmax, ymax) = ((nx - 1) as f64, (ny - 1) as f64);
    // 場は (x 成分, y 成分) を並べた表にして、画素の単位の向きにしておく（1 歩で読む所が 1 つの塊になる）
    let field: Vec<[f32; 2]> = f.vx.iter().zip(&f.vy).map(|(&a, &b)| [a, b * aspect]).collect();
    // (gx, gy) は余白の内側にある（たどる所で確かめる）
    let dir = |gx: f64, gy: f64| -> Option<(f64, f64)> {
        let i = (gx as usize).min(nx - 2);
        let j = (gy as usize).min(ny - 2);
        let (fx, fy) = ((gx - i as f64) as f32, (gy - j as f64) as f32);
        let k = (j - row0) * nx + i;
        let (p, q, r, s) = (field[k], field[k + 1], field[k + nx], field[k + nx + 1]);
        let mix = |c: usize| {
            let a = p[c] + (q[c] - p[c]) * fx;
            let b = r[c] + (s[c] - r[c]) * fx;
            (a + (b - a) * fy) as f64
        };
        let (px, py) = (mix(0), mix(1));
        let r2 = px * px + py * py;
        (r2 > 1e-300 && r2.is_finite()).then(|| {
            let r = r2.sqrt().recip();
            (px * r, py * r)
        })
    };
    let pad = f.pad as f64;
    // 帯の p 番目の画素の中心（画像全体の行の番号で）
    let center = |p: usize| ((p % f.w) as f64 + 0.5 + pad, (rows.start + p / f.w) as f64 + 0.5 + pad);
    // 1 本のたどり（画素ごとに前と後ろの 2 本）は、1 歩ごとに前の歩の答えを待つ。CHAINS 本を並べて 1 歩ずつ進め、待ち時間を重ねる
    // （1 本ずつの計算の順番は変わらないので、値は 1 本ずつ進めたときと同じ）
    const CHAINS: usize = 8;
    let pixels = f.w * rows.len();
    let total = pixels * 2;
    let mut sums = vec![0f32; total];
    let mut counts = vec![0u32; total];
    for base in (0..total).step_by(CHAINS) {
        let m = CHAINS.min(total - base);
        let mut xs = [0.0f64; CHAINS];
        let mut ys = [0.0f64; CHAINS];
        let mut alive = [false; CHAINS];
        let mut acc = [0f32; CHAINS];
        let mut cnt = [0u32; CHAINS];
        for c in 0..m {
            (xs[c], ys[c]) = center((base + c) / 2);
            alive[c] = true;
        }
        for _ in 0..length {
            let mut any = false;
            for c in 0..m {
                if !alive[c] {
                    continue;
                }
                let Some((ux, uy)) = dir(xs[c], ys[c]) else {
                    alive[c] = false;
                    continue;
                };
                let step = if (base + c) % 2 == 0 { STEP } else { -STEP };
                let (x, y) = (xs[c] + step * ux, ys[c] + step * uy);
                if !(x >= 0.0 && y >= 0.0 && x <= xmax && y <= ymax) {
                    alive[c] = false;
                    continue;
                }
                (xs[c], ys[c]) = (x, y);
                acc[c] += noise(x, y);
                cnt[c] += 1;
                any = true;
            }
            if !any {
                break;
            }
        }
        sums[base..base + m].copy_from_slice(&acc[..m]);
        counts[base..base + m].copy_from_slice(&cnt[..m]);
    }
    let mut out = Vec::with_capacity(pixels);
    for p in 0..pixels {
        let (cx, cy) = center(p);
        let sum = noise(cx, cy) + sums[2 * p] + sums[2 * p + 1];
        out.push(sum / (1 + counts[2 * p] + counts[2 * p + 1]) as f32);
    }
    out
}
