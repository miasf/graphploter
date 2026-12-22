//! 2 階差分を対角にする変換（1 つの向き）: 余弦・正弦・フーリエ。マスの数が 2 の累乗なら速い変換、ほかは行列を掛ける。
//!
//! 並びは n 行 × 幅。行の向きに掛け、幅の分をまとめて計算する（幅の向きの足し算・掛け算が並ぶので、まとめて速い）

use std::f64::consts::PI;

use crate::pde1::End;

/// 2 階差分を対角にする波の種類
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Basis {
    /// 傾き 0 と傾き 0
    Cos,
    /// 値 0 と値 0
    Sin,
    /// くり返し
    Turn,
    /// 初めの端が傾き・終わりの端が値
    CosHalf,
    /// 初めの端が値・終わりの端が傾き
    SinHalf,
}

impl Basis {
    pub fn of(ends: [End; 2], periodic: bool) -> Basis {
        match (periodic, ends) {
            (true, _) => Basis::Turn,
            (_, [End::Slope, End::Slope]) => Basis::Cos,
            (_, [End::Fixed, End::Fixed]) => Basis::Sin,
            (_, [End::Slope, End::Fixed]) => Basis::CosHalf,
            (_, [End::Fixed, End::Slope]) => Basis::SinHalf,
        }
    }
}

/// 1 つの向きの変換
pub struct Transform {
    n: usize,
    basis: Basis,
    /// 波ごとの、$-\delta^2$（$h^2$ で割る前）の固有値
    pub eigen: Vec<f64>,
    way: Way,
}

enum Way {
    /// 回転 $e^{-2\pi ik/n}$ と、余弦の変換に直す回転（$\cos$, $\sin$）
    Fast(Vec<[f64; 2]>, Vec<[f64; 2]>),
    /// 行列（行きと帰り）
    Dense([Vec<f64>; 2]),
}

impl Transform {
    /// `width` は掛ける相手の幅（速い変換は 2 列を 1 つの複素数にするので、偶数のとき）
    pub fn new(n: usize, width: usize, basis: Basis) -> Transform {
        let half = |k: f64| 4.0 * (0.5 * PI * k / n as f64).sin().powi(2);
        let eigen = (0..n)
            .map(|k| match basis {
                Basis::Cos => half(k as f64),
                // (−1)^i を掛けた余弦の変換の順: k 番目は sin(π(n−k)(i+½)/n)
                Basis::Sin => half((n - k) as f64),
                Basis::Turn => half(2.0 * k.min(n - k) as f64),
                Basis::CosHalf | Basis::SinHalf => half(k as f64 + 0.5),
            })
            .collect();
        let fast = n.is_power_of_two() && n >= 4 && width.is_multiple_of(2) && matches!(basis, Basis::Cos | Basis::Sin | Basis::Turn);
        let way = if fast {
            let roots = (0..n).map(|k| -2.0 * PI * k as f64 / n as f64).map(|a| [a.cos(), a.sin()]).collect();
            let post = (0..n).map(|k| if basis == Basis::Turn { 0.0 } else { 0.5 * PI * k as f64 / n as f64 }).map(|a| [a.cos(), a.sin()]).collect();
            Way::Fast(roots, post)
        } else {
            Way::Dense(matrices(n, basis))
        };
        Transform { n, basis, eigen, way }
    }

    /// `data`（n 行 × `w` 列）の行の向きに掛ける。`inverse` は逆変換。`work` は同じ大きさの作業場所
    pub fn apply(&self, data: &mut [f64], w: usize, inverse: bool, work: &mut [Vec<f64>; 2]) {
        let size = self.n * w;
        work.iter_mut().for_each(|v| v.resize(size, 0.0));
        match &self.way {
            Way::Dense(m) => multiply(&m[usize::from(inverse)], data, w, &mut work[0]),
            Way::Fast(roots, post) if inverse => self.back(data, w, roots, post, work),
            Way::Fast(roots, post) => self.there(data, w, roots, post, work),
        }
    }

    /// 並べ替え: 余弦の変換は、偶数番目を前から・奇数番目を後ろから
    fn slot(&self, i: usize) -> usize {
        match i % 2 {
            _ if self.basis == Basis::Turn => i,
            0 => i / 2,
            _ => self.n - 1 - i / 2,
        }
    }

    /// 正弦の変換は、1 つおきに符号を変えた余弦の変換
    fn sign(&self, i: usize) -> f64 {
        if self.basis == Basis::Sin && i % 2 == 1 { -1.0 } else { 1.0 }
    }

    fn there(&self, data: &mut [f64], w: usize, roots: &[[f64; 2]], post: &[[f64; 2]], work: &mut [Vec<f64>; 2]) {
        let (n, m) = (self.n, w / 2);
        let [a, b] = work;
        for (i, row) in data.chunks_exact(w).enumerate() {
            let c = self.sign(i);
            a[self.slot(i) * w..][..w].iter_mut().zip(row).for_each(|(t, v)| *t = c * v);
        }
        // 前の半分の列を実部、後ろの半分の列を虚部にして、2 列分をまとめて変換する
        let z = fourier(a, b, n, w, roots, false);
        // Z = P + iQ（P・Q は実数の列の変換）→ 番号 k と n − k の組から、P・Q の余弦の変換（くり返しなら実部と虚部）
        for k in 0..=n / 2 {
            let j = (n - k) % n;
            let [c, s] = post[k];
            let (zk, zj) = (&z[k * w..][..w], &z[j * w..][..w]);
            if j == k {
                data[k * w..][..w].iter_mut().zip(zk).for_each(|(o, v)| *o = c * v);
                continue;
            }
            let ((zkr, zki), (zjr, zji)) = (zk.split_at(m), zj.split_at(m));
            let [[okp, okq], [ojp, ojq]] = two_rows(data, k, j, w);
            for i in 0..m {
                let (pr, pi) = (0.5 * (zkr[i] + zjr[i]), 0.5 * (zki[i] - zji[i]));
                let (qr, qi) = (0.5 * (zki[i] + zji[i]), 0.5 * (zjr[i] - zkr[i]));
                okp[i] = c * pr + s * pi;
                ojp[i] = s * pr - c * pi;
                okq[i] = c * qr + s * qi;
                ojq[i] = s * qr - c * qi;
            }
        }
    }

    fn back(&self, data: &mut [f64], w: usize, roots: &[[f64; 2]], post: &[[f64; 2]], work: &mut [Vec<f64>; 2]) {
        let (n, m) = (self.n, w / 2);
        let [a, b] = work;
        for k in 0..=n / 2 {
            let j = (n - k) % n;
            let [c, s] = post[k];
            if j == k {
                a[k * w..][..w].iter_mut().zip(&data[k * w..][..w]).for_each(|(o, v)| *o = v / c);
                continue;
            }
            let ((xkp, xkq), (xjp, xjq)) = (data[k * w..][..w].split_at(m), data[j * w..][..w].split_at(m));
            let [[zkr, zki], [zjr, zji]] = two_rows(a, k, j, w);
            for i in 0..m {
                let (pr, pi) = (c * xkp[i] + s * xjp[i], s * xkp[i] - c * xjp[i]);
                let (qr, qi) = (c * xkq[i] + s * xjq[i], s * xkq[i] - c * xjq[i]);
                zkr[i] = pr - qi;
                zki[i] = pi + qr;
                zjr[i] = pr + qi;
                zji[i] = qr - pi;
            }
        }
        let z = fourier(a, b, n, w, roots, true);
        for (i, row) in data.chunks_exact_mut(w).enumerate() {
            let c = self.sign(i) / n as f64;
            row.iter_mut().zip(&z[self.slot(i) * w..][..w]).for_each(|(o, v)| *o = c * v);
        }
    }
}

/// k 行目と j 行目（k < j）を、前と後ろの半分ずつに
fn two_rows(data: &mut [f64], k: usize, j: usize, w: usize) -> [[&mut [f64]; 2]; 2] {
    let (head, tail) = data.split_at_mut(j * w);
    let (kp, kq) = head[k * w..][..w].split_at_mut(w / 2);
    let (jp, jq) = tail[..w].split_at_mut(w / 2);
    [[kp, kq], [jp, jq]]
}

/// 変換の行列（行きと帰り。波はどれも直交するので、行きは帰りの転置を長さで割ったもの）
fn matrices(n: usize, basis: Basis) -> [Vec<f64>; 2] {
    let wave = |k: usize, i: usize| -> f64 {
        let x = PI * (i as f64 + 0.5) / n as f64;
        match basis {
            Basis::Cos => (k as f64 * x).cos(),
            Basis::Sin => ((n - k) as f64 * x).sin(),
            Basis::Turn if 2 * k <= n => (2.0 * PI * ((k * i) % n) as f64 / n as f64).cos(),
            Basis::Turn => (2.0 * PI * (((n - k) * i) % n) as f64 / n as f64).sin(),
            Basis::CosHalf => ((k as f64 + 0.5) * x).cos(),
            Basis::SinHalf => ((k as f64 + 0.5) * x).sin(),
        }
    };
    let (mut there, mut back) = (vec![0.0; n * n], vec![0.0; n * n]);
    for k in 0..n {
        let size: f64 = (0..n).map(|i| wave(k, i).powi(2)).sum();
        for i in 0..n {
            there[k * n + i] = wave(k, i) / size;
            back[i * n + k] = wave(k, i);
        }
    }
    [there, back]
}

fn multiply(matrix: &[f64], data: &mut [f64], w: usize, out: &mut [f64]) {
    let n = data.len() / w;
    out.fill(0.0);
    for (row, m) in out.chunks_exact_mut(w).zip(matrix.chunks_exact(n)) {
        for (from, c) in data.chunks_exact(w).zip(m) {
            row.iter_mut().zip(from).for_each(|(o, v)| *o += c * v);
        }
    }
    data.copy_from_slice(out);
}

/// 複素数のフーリエ変換（n 行 × `w` 列。前の半分の列が実部、後ろの半分が虚部。n は 2 の累乗）。
/// `inverse` は実部と虚部を入れ替えて同じ計算をする（$1/n$ は掛けない）。並べ替えの要らない形（ストックハム）で `a` と `b` を行き来し、結果のあるほうを返す
fn fourier<'a>(a: &'a mut [f64], b: &'a mut [f64], n: usize, w: usize, roots: &[[f64; 2]], inverse: bool) -> &'a [f64] {
    let (mut from, mut to) = (a, b);
    let (mut len, mut step) = (n, 1);
    while len >= 4 {
        let quarter = len / 4;
        for p in 0..quarter {
            let turns = [1, 2, 3].map(|k| roots[k * p * step % n]);
            for q in 0..step {
                let rows = [0, 1, 2, 3].map(|k| &from[(q + step * (p + k * quarter)) * w..][..w]);
                let (o0, rest) = to[(q + step * 4 * p) * w..].split_at_mut(step * w);
                let (o1, rest) = rest.split_at_mut(step * w);
                let (o2, o3) = rest.split_at_mut(step * w);
                butterfly(rows, [&mut o0[..w], &mut o1[..w], &mut o2[..w], &mut o3[..w]], turns, inverse);
            }
        }
        std::mem::swap(&mut from, &mut to);
        len = quarter;
        step *= 4;
    }
    if len == 2 {
        let (x, y) = from.split_at(step * w);
        let (p, d) = to.split_at_mut(step * w);
        for ((p, d), (x, y)) in p.iter_mut().zip(d).zip(x.iter().zip(y)) {
            (*p, *d) = (x + y, x - y);
        }
        std::mem::swap(&mut from, &mut to);
    }
    from
}

/// 4 行をまとめた 1 組の計算
fn butterfly(rows: [&[f64]; 4], out: [&mut [f64]; 4], turns: [[f64; 2]; 3], inverse: bool) {
    let m = rows[0].len() / 2;
    let [(ar, ai), (br, bi), (cr, ci), (dr, di)] = rows.map(|r| halves(r, m, inverse));
    let [(o0r, o0i), (o1r, o1i), (o2r, o2i), (o3r, o3i)] = out.map(|r| {
        let (p, q) = r.split_at_mut(m);
        if inverse { (q, p) } else { (p, q) }
    });
    let [w1, w2, w3] = turns;
    for i in 0..m {
        let (sr, si) = (ar[i] + cr[i], ai[i] + ci[i]);
        let (er, ei) = (ar[i] - cr[i], ai[i] - ci[i]);
        let (tr, ti) = (br[i] + dr[i], bi[i] + di[i]);
        // i (b − d)
        let (jr, ji) = (di[i] - bi[i], br[i] - dr[i]);
        o0r[i] = sr + tr;
        o0i[i] = si + ti;
        let (r, s) = (er - jr, ei - ji);
        o1r[i] = r * w1[0] - s * w1[1];
        o1i[i] = r * w1[1] + s * w1[0];
        let (r, s) = (sr - tr, si - ti);
        o2r[i] = r * w2[0] - s * w2[1];
        o2i[i] = r * w2[1] + s * w2[0];
        let (r, s) = (er + jr, ei + ji);
        o3r[i] = r * w3[0] - s * w3[1];
        o3i[i] = r * w3[1] + s * w3[0];
    }
}

/// 1 行の実部と虚部（逆変換なら入れ替える）
fn halves(r: &[f64], m: usize, inverse: bool) -> (&[f64], &[f64]) {
    let (p, q) = r.split_at(m);
    if inverse { (q, p) } else { (p, q) }
}

/// 行と列を入れ替える（`rows` 行 × `cols` 列 → `cols` 行 × `rows` 列）
pub fn transpose(from: &[f64], rows: usize, cols: usize, to: &mut [f64]) {
    // 小さな四角ごとに（行をまたぐ読み書きが、続きの場所に収まるように）
    const B: usize = 16;
    for j0 in (0..rows).step_by(B) {
        for i0 in (0..cols).step_by(B) {
            for j in j0..(j0 + B).min(rows) {
                for i in i0..(i0 + B).min(cols) {
                    to[i * rows + j] = from[j * cols + i];
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Basis; 5] = [Basis::Cos, Basis::Sin, Basis::Turn, Basis::CosHalf, Basis::SinHalf];

    fn noise(k: usize) -> f64 {
        (0.754877 * (k + 1) as f64).fract() - 0.5
    }

    #[test]
    fn there_and_back() {
        for n in [4, 8, 16, 32, 128, 6, 15] {
            for basis in ALL {
                let t = Transform::new(n, 6, basis);
                let first: Vec<f64> = (0..6 * n).map(noise).collect();
                let mut v = first.clone();
                let mut work = [Vec::new(), Vec::new()];
                t.apply(&mut v, 6, false, &mut work);
                t.apply(&mut v, 6, true, &mut work);
                assert!(v.iter().zip(&first).all(|(a, b)| (a - b).abs() < 1e-13), "{n} {basis:?}");
            }
        }
    }

    #[test]
    fn the_second_difference_becomes_a_product() {
        // 端の外の値を折り返しで作った −δ² が、変換の先では固有値を掛けるだけになる（速い変換も、行列も）
        for n in [8, 64, 10] {
            for basis in ALL {
                let w = 4;
                let t = Transform::new(n, w, basis);
                let mut u: Vec<f64> = (0..w * n).map(noise).collect();
                let at = |i: isize, c: usize| -> f64 {
                    let v = |i: usize| u[i * w + c];
                    let (left, right) = match basis {
                        Basis::Cos => (1.0, 1.0),
                        Basis::Sin => (-1.0, -1.0),
                        Basis::CosHalf => (1.0, -1.0),
                        Basis::SinHalf => (-1.0, 1.0),
                        Basis::Turn => return v(i.rem_euclid(n as isize) as usize),
                    };
                    if i < 0 { left * v(0) } else if i as usize == n { right * v(n - 1) } else { v(i as usize) }
                };
                let mut d: Vec<f64> = (0..n as isize).flat_map(|i| (0..w).map(move |c| (i, c))).map(|(i, c)| 2.0 * at(i, c) - at(i - 1, c) - at(i + 1, c)).collect();
                let mut work = [Vec::new(), Vec::new()];
                t.apply(&mut u, w, false, &mut work);
                t.apply(&mut d, w, false, &mut work);
                for k in 0..n {
                    for c in 0..w {
                        assert!((d[k * w + c] - t.eigen[k] * u[k * w + c]).abs() < 1e-11, "{n} {basis:?} {k}");
                    }
                }
            }
        }
    }

    #[test]
    fn turning_a_table() {
        let a: Vec<f64> = (0..35 * 18).map(noise).collect();
        let mut b = vec![0.0; a.len()];
        transpose(&a, 18, 35, &mut b);
        assert!((0..18).all(|j| (0..35).all(|i| b[i * 18 + j] == a[j * 35 + i])));
    }
}
