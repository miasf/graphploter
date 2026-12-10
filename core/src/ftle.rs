//! FTLE（有限時間リアプノフ指数）と、点のかたまりを流す絵。文書 4（`docs/plan-visual-extras.md`）の B4。
//!
//! FTLE: 近くにいた点どうしが、時間 $T$ の後にどれだけ引き離されたかを指数の率で表した数。流れの写像 $\Phi$ の微分 $D\Phi$ の
//! いちばん大きい特異値を $\sigma_{\max}$ として $\dfrac{1}{\lvert T\rvert}\ln\sigma_{\max}$。画素の中心を 1 画素外まで（$(w + 2)(h + 2)$ 点）
//! [`flow_batch`] で流し、$D\Phi$ はとなりの点との中心差分で作る（格子の幅で差分を取るので近似。拡大すると値が変わる）。
//!
//! 点のかたまり: FTLE の見方を伝えるため（0 章の B2 の (8)）、小さな円板に並べた点を同じ流れで流し、コマごとの位置を返す。
//! FTLE の大きい所に置いたかたまりは引き裂かれ、小さい所のかたまりはまとまったまま運ばれる。
//!
//! 一面の点（B9・D18）: 表示範囲の全体に格子に並べた点を、初めの位置で 2 色の市松に分けて（[`sheet_classes`]）流す。
//! コマは [`flow_batch`] 1 回の歩の間をエルミートの 3 次補間で埋めて取る（[`flow_frames`]）。

use crate::flowmap::{flow_batch, FlowOptions, FlowSystem, Stop};
use crate::ode::Step;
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

/// 3 つの状態の流れの FTLE を、画面の断面（縦の座標 = `pos`）の画素ごとに（文書 10 の SL9）。画像の行 `rows` の分だけ（帯に分けて計算するとき。B8）。
/// 状態の成分 k は画面の軸 `order[k]`（0 横・1 奥・2 縦）。面の中の 2 方向は [`ftle_rows`] と同じく画素の中心を 1 画素外まで広げた格子の中心差分、
/// 垂直の 1 方向は画素の中心から上下に `dz`（画素の大きさ。横と縦の平均）ずらした 2 点の中心差分で 3 × 3 の変形の勾配 J を作り、
/// $\frac{1}{2\lvert T\rvert}\ln\lambda_{\max}(J^\top J)$。点の座標は画像全体の番号で決めるので、帯ごとに求めてつないでも同じ値。
/// 流す点は 2 次元の格子に、画素ごとの上下の 2 点を足した数（画素の数のおよそ 3 倍）
#[allow(clippy::too_many_arguments)]
pub fn ftle_rows_3d(sys: &FlowSystem, rect: [f64; 4], w: usize, h: usize, rows: Range<usize>, pos: f64, t0: f64, t: f64, limit: f64, order: [usize; 3]) -> Vec<f32> {
    assert_eq!(sys.dims, 3);
    let (dx, dy) = ((rect[1] - rect[0]) / w as f64, (rect[3] - rect[2]) / h as f64);
    let dz = 0.5 * (dx.abs() + dy.abs());
    let r0 = rows.start.min(h);
    let r1 = rows.end.min(h).max(r0);
    let state = |s: [f64; 3]| -> Vec<f64> { order.iter().map(|&a| s[a]).collect() };
    // 画素の中心を 1 画素外まで広げた格子（横 w + 2）の行 r0..r1 + 2（画像の行 j は格子の行 j + 1）と、画素ごとの上下の 2 点
    let nx = w + 2;
    let (g0, g1) = (r0, r1 + 2);
    let mut starts = Vec::with_capacity(nx * (g1 - g0) + 2 * w * (r1 - r0));
    for j in g0..g1 {
        let y = rect[2] + (j as f64 - 0.5) * dy;
        for i in 0..nx {
            starts.push(state([rect[0] + (i as f64 - 0.5) * dx, y, pos]));
        }
    }
    let sheet = starts.len();
    for j in r0..r1 {
        let y = rect[2] + (j as f64 + 0.5) * dy;
        for i in 0..w {
            let x = rect[0] + (i as f64 + 0.5) * dx;
            starts.push(state([x, y, pos - dz]));
            starts.push(state([x, y, pos + dz]));
        }
    }
    let ends = flow_batch(sys, &starts, FlowOptions::new(t0, t0 + t, limit), &mut |_, _, _, _| false);
    let end = |k: usize| -> Option<[f64; 3]> {
        let e = &ends[k];
        (e.stop == Stop::Reached).then(|| [e.state[0], e.state[1], e.state[2]])
    };
    let at = |i: usize, j: usize| (j - g0) * nx + i;
    let mut out = Vec::with_capacity(w * (r1 - r0));
    for j in r0 + 1..=r1 {
        for i in 1..=w {
            let p = (j - 1 - r0) * w + (i - 1);
            let v = match (end(at(i + 1, j)), end(at(i - 1, j)), end(at(i, j + 1)), end(at(i, j - 1)), end(sheet + 2 * p), end(sheet + 2 * p + 1)) {
                (Some(r), Some(l), Some(u), Some(d), Some(b), Some(a)) => {
                    // 状態の成分 k（行）を、画面の (横, 奥, 縦)（列）で微分した行列。行・列の並べ替えで特異値は変わらない
                    let j3: [f64; 9] = std::array::from_fn(|q| {
                        let (k, c) = (q / 3, q % 3);
                        match c {
                            0 => (r[k] - l[k]) / (2.0 * dx),
                            1 => (u[k] - d[k]) / (2.0 * dy),
                            _ => (a[k] - b[k]) / (2.0 * dz),
                        }
                    });
                    value3(&j3, t)
                }
                _ => f32::NAN,
            };
            out.push(v);
        }
    }
    out
}

/// 3 × 3 の $D\Phi$（行ごとの 9 個）から $\frac{1}{2\lvert T\rvert}\ln\lambda_{\max}(D\Phi^\top D\Phi)$（[`value`] の 3 次元の形）。
/// あふれないよう、いちばん大きい成分 $m$ で割ってから求め、$2\ln m$ を足す
pub fn value3(j: &[f64; 9], t: f64) -> f32 {
    let m = j.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    if !(m.is_finite() && m > 0.0) {
        return f32::NAN;
    }
    let a: [f64; 9] = std::array::from_fn(|q| j[q] / m);
    // C = AᵀA（対称）
    let c = |p: usize, q: usize| a[p] * a[q] + a[3 + p] * a[3 + q] + a[6 + p] * a[6 + q];
    let lam = sym3_max([c(0, 0), c(0, 1), c(0, 2), c(1, 1), c(1, 2), c(2, 2)]);
    if !(lam > 0.0) {
        return f32::NAN;
    }
    ((lam.ln() + 2.0 * m.ln()) / (2.0 * t.abs())) as f32
}

/// 対称な 3 × 3 の行列 [c00, c01, c02, c11, c12, c22] のいちばん大きい固有値（三角関数の解の公式）
fn sym3_max(c: [f64; 6]) -> f64 {
    let [a, b, d, e, f, g] = c;
    let p1 = b * b + d * d + f * f;
    if p1 == 0.0 {
        return a.max(e).max(g);
    }
    let q = (a + e + g) / 3.0;
    let p2 = (a - q).powi(2) + (e - q).powi(2) + (g - q).powi(2) + 2.0 * p1;
    let p = (p2 / 6.0).sqrt();
    let (ba, be, bg, bb, bd, bf) = ((a - q) / p, (e - q) / p, (g - q) / p, b / p, d / p, f / p);
    let det = ba * (be * bg - bf * bf) - bb * (bb * bg - bf * bd) + bd * (bb * bf - be * bd);
    let r = (det / 2.0).clamp(-1.0, 1.0);
    let phi = r.acos() / 3.0;
    q + 2.0 * p * phi.cos()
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

/// 点（表示の座標）を `t0` から `t0 + t` まで流し、[`BLOB_FRAMES`] コマの位置を返す（コマ × 点 × 2。表示の座標から基準点を引いたもの。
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
                    out.extend(crate::origin::xy2([x, yy]));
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

/// 市松の 1 マスの点の数（縦・横）。B9
pub const SHEET_BLOCK: usize = 8;

/// 表示範囲 `rect`（[x0, x1, y0, y1]）に、升の中心に並べた点（表示の座標。行ごと、下の行から）と、横・縦の数。
/// 升が平面でほぼ正方形になるように、点の数の目安 `target` を表示範囲の横 ÷ 縦 `a`（1/16〜16 に収める）で分ける:
/// `nx = round(√(target·a))`・`ny = round(√(target/a))`（どちらも 1 以上）。点 (i, j) は `(x0 + (i + ½)(x1 − x0)/nx, y0 + (j + ½)(y1 − y0)/ny)`
/// （画素の中心と同じ流儀。表示範囲の縁 —— ダブルジャイアでは流れの止まった線 —— に点を乗せない）
pub fn sheet_points(rect: [f64; 4], target: usize) -> (Vec<[f64; 2]>, usize, usize) {
    let a = (rect[1] - rect[0]) / (rect[3] - rect[2]);
    let a = if a.is_finite() && a > 0.0 { a.clamp(1.0 / 16.0, 16.0) } else { 1.0 };
    let t = target as f64;
    let nx = ((t * a).sqrt().round() as usize).max(1);
    let ny = ((t / a).sqrt().round() as usize).max(1);
    let (dx, dy) = ((rect[1] - rect[0]) / nx as f64, (rect[3] - rect[2]) / ny as f64);
    let mut v = Vec::with_capacity(nx * ny);
    for j in 0..ny {
        let y = rect[2] + (j as f64 + 0.5) * dy;
        for i in 0..nx {
            v.push([rect[0] + (i as f64 + 0.5) * dx, y]);
        }
    }
    (v, nx, ny)
}

/// 点ごとの市松の組（0・1。[`sheet_points`] と同じ順）: `((i / SHEET_BLOCK) + (j / SHEET_BLOCK)) % 2`
pub fn sheet_classes(nx: usize, ny: usize) -> Vec<u8> {
    (0..ny).flat_map(|j| (0..nx).map(move |i| (((i / SHEET_BLOCK) + (j / SHEET_BLOCK)) % 2) as u8)).collect()
}

/// [`flow_blobs`] と同じ形の返事（[`BLOB_FRAMES`] コマ × 点 × 2 の f32。表示の座標。止まった点はその後のコマで NaN）を、
/// [`flow_batch`] 1 回で作る。受け入れた歩ごとに、その点の前の歩の（時刻・状態・右辺）と今の歩の間にあるコマの時刻 `t0 + t·k/60` を、
/// エルミートの 3 次補間（[`Step::hermite`]）で埋める。状態が有限でない歩では書かない。箱（`limit`）を出る歩では、
/// 補間した位置が箱の中のコマだけ書く（歩の終わりで捨てると、刻みの大きい所で箱に着く前に点が消える）。
/// コマ 0 は初めの位置。`swap` は状態の成分の順が（縦, 横）のとき
pub fn flow_frames(sys: &FlowSystem, points: &[[f64; 2]], t0: f64, t: f64, limit: f64, swap: bool) -> Vec<f32> {
    assert_eq!(sys.dims, 2);
    let n = points.len();
    let frames = BLOB_FRAMES;
    let mut out = vec![f32::NAN; frames * n * 2];
    let to_state = |p: [f64; 2]| if swap { [p[1], p[0]] } else { [p[0], p[1]] };
    let write = |out: &mut [f32], k: usize, i: usize, s: &[f64]| {
        let (x, y) = if swap { (s[1], s[0]) } else { (s[0], s[1]) };
        let q = crate::origin::xy2([x, y]);
        out[(k * n + i) * 2] = q[0];
        out[(k * n + i) * 2 + 1] = q[1];
    };
    let starts: Vec<[f64; 2]> = points.iter().map(|&p| to_state(p)).collect();
    for (i, s) in starts.iter().enumerate() {
        write(&mut out, 0, i, s);
    }
    if n == 0 {
        return out;
    }
    // 初めの右辺（エルミートの補間の、初めの歩の左端の傾き）。変数は状態の 2 つと t（式が使う所まで）
    let cols: [Vec<f64>; 3] = [starts.iter().map(|s| s[0]).collect(), starts.iter().map(|s| s[1]).collect(), vec![t0; n]];
    let mut f0 = [vec![0.0; n], vec![0.0; n]];
    for (c, p) in sys.rhs.iter().enumerate() {
        let inputs: Vec<&[f64]> = cols.iter().take(p.vars().len()).map(|c| &c[..]).collect();
        p.eval_batch_real(&inputs, &mut f0[c]);
    }
    // 点ごとの前の歩の終わり（時刻・状態・右辺）と、次に書くコマ
    let mut prev: Vec<(f64, [f64; 2], [f64; 2])> = (0..n).map(|i| (t0, starts[i], [f0[0][i], f0[1][i]])).collect();
    let mut next = vec![1usize; n];
    let frame_t = |k: usize| t0 + t * k as f64 / (frames - 1) as f64;
    let dir = t.signum();
    let ends = flow_batch(sys, &starts.iter().map(|s| s.to_vec()).collect::<Vec<_>>(), FlowOptions::new(t0, t0 + t, limit), &mut |i, state, tb, slope| {
        if !state.iter().all(|v| v.is_finite()) {
            return false;
        }
        // 箱を出る歩（flow_batch はこの後で止める）でも、補間した位置が箱の中のコマは書く（flow_blobs と同じく、箱に着くまで見える）
        let escaping = state.iter().any(|v| v.abs() > limit);
        let (ta, ya, fa) = prev[i];
        let (yb, fb) = ([state[0], state[1]], [slope[0], slope[1]]);
        let h = tb - ta;
        let step = Step { t0: ta, h, y0: &ya, f0: &fa, t1: tb, y1: &yb, f1: &fb, k: &[] };
        // 時刻の丸めで最後のコマが落ちないように、少しの余裕
        let tol = 1e-12 * tb.abs().max(t.abs());
        let mut p = [0.0; 2];
        while next[i] < frames {
            let tk = frame_t(next[i]);
            if (tk - tb) * dir > tol {
                break;
            }
            let s = if h != 0.0 { ((tk - ta) / h).clamp(0.0, 1.0) } else { 1.0 };
            step.hermite(s, &mut p);
            if escaping && !p.iter().all(|v| v.is_finite() && v.abs() <= limit) {
                break;
            }
            write(&mut out, next[i], i, &p);
            next[i] += 1;
        }
        prev[i] = (tb, yb, fb);
        false
    });
    // 着いた点のコマが（丸めで）残っていれば、着いた状態で埋める（ふつうは起きない。t = 0 なら全部のコマが初めの位置）
    for (i, e) in ends.iter().enumerate() {
        if e.stop == Stop::Reached {
            for k in next[i]..frames {
                write(&mut out, k, i, &e.state);
            }
        }
    }
    out
}
