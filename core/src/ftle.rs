//! FTLE（有限時間リアプノフ指数）と、点のかたまりを流す絵。文書 4（`docs/plan-visual-extras.md`）の B4。
//!
//! FTLE: 近くにいた点どうしが、時間 $T$ の後にどれだけ引き離されたかを指数の率で表した数。流れの写像 $\Phi$ の微分 $D\Phi$ の
//! いちばん大きい特異値を $\sigma_{\max}$ として $\dfrac{1}{\lvert T\rvert}\ln\sigma_{\max}$。画素の中心を 1 画素外まで（$(w + 2)(h + 2)$ 点）
//! [`flow_batch`] で流し、$D\Phi$ はとなりの点との中心差分で作る（格子の幅で差分を取るので近似。拡大すると値が変わる）。
//!
//! 点のかたまり: FTLE の見方を伝えるため（0 章の B2 の (8)）、小さな円板に並べた点を同じ流れで流し、コマごとの位置を返す。
//! FTLE の大きい所に置いたかたまりは引き裂かれ、小さい所のかたまりはまとまったまま運ばれる。

use crate::flowmap::{flow_batch, FlowOptions, FlowSystem, Stop};
use std::ops::Range;

/// 画素ごとの FTLE（行 0 が y の最小。求められない画素は NaN）。`t0` から `t0 + t` まで流す（`t < 0` なら後ろ向き）。
/// `swap` は状態の成分の順が（縦, 横）のとき。特異値は座標の入れ替えで変わらないので、入れ替えるのは始点だけ
#[allow(clippy::too_many_arguments)]
pub fn ftle(sys: &FlowSystem, rect: [f64; 4], w: usize, h: usize, t0: f64, t: f64, limit: f64, swap: bool) -> Vec<f32> {
    ftle_rows(sys, rect, w, h, 0..h, t0, t, limit, swap)
}

/// [`ftle`] の、画像の行 `rows` の分だけ（画像を横の帯に分けて計算するとき。B8）。差分に上下 1 画素外の点が要るので、
/// その行の点も流す。点の座標は画像全体の番号で決める（帯ごとの範囲から計算すると丸めが変わる）ので、全部の帯をつなぐと [`ftle`] と同じ値
#[allow(clippy::too_many_arguments)]
pub fn ftle_rows(sys: &FlowSystem, rect: [f64; 4], w: usize, h: usize, rows: Range<usize>, t0: f64, t: f64, limit: f64, swap: bool) -> Vec<f32> {
    assert_eq!(sys.dims, 2);
    let (dx, dy) = ((rect[1] - rect[0]) / w as f64, (rect[3] - rect[2]) / h as f64);
    let r0 = rows.start.min(h);
    let r1 = rows.end.min(h).max(r0);
    // 画素の中心を 1 画素外まで広げた格子（横 w + 2・縦 h + 2）の、行 r0..r1 + 2（画像の行 j は格子の行 j + 1）
    let nx = w + 2;
    let (g0, g1) = (r0, r1 + 2);
    let mut starts = Vec::with_capacity(nx * (g1 - g0));
    for j in g0..g1 {
        let y = rect[2] + (j as f64 - 0.5) * dy;
        for i in 0..nx {
            let x = rect[0] + (i as f64 - 0.5) * dx;
            starts.push(if swap { vec![y, x] } else { vec![x, y] });
        }
    }
    let ends = flow_batch(sys, &starts, FlowOptions::new(t0, t0 + t, limit), &mut |_, _, _, _| false);
    let end = |i: usize, j: usize| -> Option<[f64; 2]> {
        let e = &ends[(j - g0) * nx + i];
        (e.stop == Stop::Reached).then(|| [e.state[0], e.state[1]])
    };
    let mut out = Vec::with_capacity(w * (r1 - r0));
    for j in r0 + 1..=r1 {
        for i in 1..=w {
            let v = match (end(i + 1, j), end(i - 1, j), end(i, j + 1), end(i, j - 1)) {
                // 状態の成分を表示の座標で微分した行列（swap なら行が入れ替わるだけで、特異値は同じ）
                (Some(r), Some(l), Some(u), Some(d)) => value(
                    (r[0] - l[0]) / (2.0 * dx),
                    (u[0] - d[0]) / (2.0 * dy),
                    (r[1] - l[1]) / (2.0 * dx),
                    (u[1] - d[1]) / (2.0 * dy),
                    t,
                ),
                _ => f32::NAN,
            };
            out.push(v);
        }
    }
    out
}

/// $D\Phi = \begin{pmatrix} a & b \\ c & e \end{pmatrix}$ から $\frac{1}{2\lvert T\rvert}\ln\lambda_{\max}(D\Phi^\top D\Phi)$。
/// $T$ が大きいと $\lambda_{\max}$ があふれるので、いちばん大きい成分 $m$ で割ってから $\ln$ を取り、$2\ln m$ を足す
fn value(a: f64, b: f64, c: f64, e: f64, t: f64) -> f32 {
    let m = a.abs().max(b.abs()).max(c.abs()).max(e.abs());
    if !(m.is_finite() && m > 0.0) {
        return f32::NAN;
    }
    let (a, b, c, e) = (a / m, b / m, c / m, e / m);
    let (p, q, s) = (a * a + c * c, a * b + c * e, b * b + e * e);
    let lam = 0.5 * (p + s) + (0.25 * (p - s) * (p - s) + q * q).sqrt();
    if !(lam > 0.0) {
        return f32::NAN;
    }
    ((lam.ln() + 2.0 * m.ln()) / (2.0 * t.abs())) as f32
}

/// 1 つのかたまりの点の数のおよそ（円板の中の格子。半径を 10 等分）
pub const BLOB_STEPS: i32 = 10;
/// かたまりを流すコマの数（初めの位置を含む）
pub const BLOB_FRAMES: usize = 61;

/// 中心 `c`・半径 `r` の円板の中に、格子に並べた点（表示の座標）
pub fn blob_points(c: [f64; 2], r: f64) -> Vec<[f64; 2]> {
    let mut v = Vec::new();
    for j in -BLOB_STEPS..=BLOB_STEPS {
        for i in -BLOB_STEPS..=BLOB_STEPS {
            if i * i + j * j <= BLOB_STEPS * BLOB_STEPS {
                let s = r / BLOB_STEPS as f64;
                v.push([c[0] + i as f64 * s, c[1] + j as f64 * s]);
            }
        }
    }
    v
}

/// 点（表示の座標）を `t0` から `t0 + t` まで流し、[`BLOB_FRAMES`] コマの位置を返す（コマ × 点 × 2。表示の座標。
/// 箱を出た・求められなかった点は、その後のコマで NaN）。コマごとに前のコマの位置から続けて流す
pub fn flow_blobs(sys: &FlowSystem, points: &[[f64; 2]], t0: f64, t: f64, limit: f64, swap: bool) -> Vec<f32> {
    let n = points.len();
    let to_state = |p: [f64; 2]| if swap { vec![p[1], p[0]] } else { vec![p[0], p[1]] };
    let mut cur: Vec<Option<Vec<f64>>> = points.iter().map(|&p| Some(to_state(p))).collect();
    let mut out = Vec::with_capacity(BLOB_FRAMES * n * 2);
    let push = |out: &mut Vec<f32>, cur: &[Option<Vec<f64>>]| {
        for s in cur {
            match s {
                Some(y) => {
                    let (x, yy) = if swap { (y[1], y[0]) } else { (y[0], y[1]) };
                    out.extend([x as f32, yy as f32]);
                }
                None => out.extend([f32::NAN, f32::NAN]),
            }
        }
    };
    push(&mut out, &cur);
    for k in 1..BLOB_FRAMES {
        let (ta, tb) = (t0 + t * (k - 1) as f64 / (BLOB_FRAMES - 1) as f64, t0 + t * k as f64 / (BLOB_FRAMES - 1) as f64);
        let live: Vec<usize> = (0..n).filter(|&i| cur[i].is_some()).collect();
        let starts: Vec<Vec<f64>> = live.iter().map(|&i| cur[i].clone().unwrap_or_default()).collect();
        let ends = flow_batch(sys, &starts, FlowOptions::new(ta, tb, limit), &mut |_, _, _, _| false);
        for (&i, e) in live.iter().zip(ends) {
            cur[i] = (e.stop == Stop::Reached).then_some(e.state);
        }
        push(&mut out, &cur);
    }
    out
}

/// かたまりを自動で置く所: FTLE がいちばん大きい画素と、いちばん小さい画素の中心（縁から 1 割より内側。表示の座標）。
/// 有限な値が無ければ空
pub fn auto_centers(values: &[f32], rect: [f64; 4], w: usize, h: usize) -> Vec<[f64; 2]> {
    let (mx, my) = (w / 10, h / 10);
    let mut best: Option<(f32, usize)> = None;
    let mut worst: Option<(f32, usize)> = None;
    for j in my..h - my {
        for i in mx..w - mx {
            let v = values[j * w + i];
            if !v.is_finite() {
                continue;
            }
            let k = j * w + i;
            if best.is_none_or(|(b, _)| v > b) {
                best = Some((v, k));
            }
            if worst.is_none_or(|(b, _)| v < b) {
                worst = Some((v, k));
            }
        }
    }
    let center = |k: usize| {
        let (i, j) = (k % w, k / w);
        [rect[0] + (i as f64 + 0.5) * (rect[1] - rect[0]) / w as f64, rect[2] + (j as f64 + 0.5) * (rect[3] - rect[2]) / h as f64]
    };
    best.into_iter().chain(worst).map(|(_, k)| center(k)).collect()
}
