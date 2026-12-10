//! 次元を測る（文書 3 `docs/plan-fractal-hyperbolic.md` の I4）。ボックス計数の次元と、相似次元（モランの式）。
//!
//! 図形を一辺 $\varepsilon$ の箱で覆うのに要る箱の数 $N(\varepsilon)$ が $\varepsilon^{-D}$ のように増えるとき、$D$ が次元。
//! 図形の外接正方形の一辺 $L$ に対し $\varepsilon_k = L / 2^k$ として、$\log N(\varepsilon_k)$ を $\log(1/\varepsilon_k)$ に
//! 最小二乗で当てはめた傾きを $D$ とする。数える段は $k = 2$ から、箱の数が線分の数の $1/4$（点なら点の数の $1/8$）を超える手前まで
//! （細かすぎる箱は、図形ではなく点の間隔を数えてしまう。カオス・ゲームの点は乱数なので、$1/4$ では一番細かい段で
//! 点の入らない箱が 1 割ほど出て傾きが下がる）で、当てはめに使うのはそのうち細かい方の最大 6 段
//! （粗い段の数は図形の外形で決まり、正方形を埋めるように見えるアポロニウスのガスケットでは傾きを 2 の側へ引っぱる）。
//! 段の数が 4 未満なら「細かさが足りません」。
//!
//! 箱の格子の置き方で数が揺れる（コッホ曲線の端のように、図形の自己相似の点と箱の境目がそろうと、どの段でも数が少なめになる）ので、
//! 格子を斜めに $0$・$L/3$・$2L/3$ ずらした 3 通りで数えて平均する。$2^k/3$ の小数部は $1/3$ か $2/3$ なので、
//! どの段でも箱の $0$・$1/3$・$2/3$ だけずらした 3 通りになる。ずらした格子が外接正方形からはみ出した分は、反対の端に回して数える
//! （外接正方形を $2^k 	imes 2^k$ の枡目の周期的な格子とみなす。はみ出した分を新しい箱にすると、正方形を埋める図形
//! （ヒルベルト曲線・シェルピンスキーのカーペットの外枠）で $(2^k + 1)^2$ 個になり、傾きが 2 より 0.1 ほど小さくなるため）。
//!
//! - 点: 一番細かい段（$2^{21}$ 等分）の箱の番号を Z 順（ビットを交互に並べた番号）にして、ずらし方ごとに 1 回だけ並べ替える。
//!   粗い段の箱は番号の上の桁なので、並べた列を 1 回なめるだけで、どの段の箱の数も数えられる
//! - 線（NaN で切れた折れ線）: 点ではなく線分で数える。段ごとに、線分が通る箱を格子に沿ってたどって全部数える
//!   （線分が箱より長くても抜けない）。2D の曲線のメッシュは、なめらかな曲線を画面の画素より細かく分けた折れ線なので、
//!   線分の数ではなく表示範囲の幅の $1/512$ の箱まで数える（$1/4$ では、円のメッシュで段が 2 つしか残らない）。
//!   枠は、外接正方形を両側に一辺の $1/8$ ずつ広げたものにする（円のように外接正方形に接する曲線は、周期に回すと接する所の箱が
//!   反対の端の箱と重なり、細かい段でも数が $2^{k/2}$ ほど少なくなって、傾きが 1 より 0.05〜0.1 大きくなるため）
//! - 脱出時間の境目: 基準の実装で画像（$N \le 256$ なら $1024 \times 1024$）を作り、脱出しない画素のうち、
//!   隣（上下左右）に脱出する画素があるものの中心を点にする。画像は、先に $256 \times 256$ の粗い画像で境目のある所を探し、
//!   それを覆う正方形（表示範囲の中）にする。外接正方形ではなく画像の正方形を枠にして（箱は $2^m$ 画素の枡目）、
//!   箱は 8 画素以上（画素の太さを数えないように）。枠を表示範囲にしたとき（曲線のメッシュも）も、境目そのものの外接正方形の
//!   $1/4$ より大きい箱は数えない（表示範囲に比べて小さな図形が 1〜4 個の箱に収まる段で、傾きが下がるため）
//!
//! 数は当てはめる範囲で変わるので、目安（「≈」と段の数を必ず出す。6 章）。

use crate::fractal::{escape_raster, EscapeRaster, EscapeRule};

/// ボックス計数の結果
#[derive(Debug, Clone, PartialEq)]
pub struct BoxDim {
    /// 当てはめた傾き（次元の目安）
    pub d: f64,
    /// 当てはめに使った段の数
    pub levels: usize,
    /// 当てはめの決定係数 $R^2$（1 に近いほど直線に乗っている）
    pub r2: f64,
    /// 当てはめに使った箱の大きさの範囲（小さい方, 大きい方）
    pub eps: (f64, f64),
    /// 段ごとの $(k, N(\varepsilon_k))$（当てはめに使った段だけ。$N$ は 3 通りの格子の平均）
    pub counts: Vec<(u32, f64)>,
}

/// 一番細かい段（座標ごとに $2^{21}$ 等分。3 つの座標の番号を 63 ビットに並べる）
const FINEST: u32 = 21;
/// 数え始める段（$\varepsilon = L/4$）
const FIRST: u32 = 2;
/// 当てはめに要る段の数
const MIN_LEVELS: usize = 4;
/// 当てはめに使う段の数の上限（数えた段のうち細かい方から）
const FIT_LEVELS: usize = 6;
/// 格子のずらし方（外接正方形の一辺 $L$ に対する割合。どの座標も同じだけずらす）
const SHIFTS: [f64; 3] = [0.0, 1.0 / 3.0, 2.0 / 3.0];
/// 脱出時間の境目を探す画像の一辺の画素数（回数の上限 $N \le 256$ のとき）
pub const ESCAPE_SIZE: usize = 1024;
/// 脱出時間の境目を数える箱の、一辺の最小の画素数
const ESCAPE_MIN_PIXELS: f64 = 8.0;
/// 脱出時間の境目のある所を先に探す、粗い画像の一辺の画素数
const COARSE: usize = 256;

const EMPTY: &str = "次元を測る点がありません";
const SINGLE: &str = "点が 1 か所に集まっていて、次元を測れません";

/// 外接正方形（左下の角と一辺の長さ）。有限の点だけを使う。点が無い・一辺が 0 なら誤り
fn frame<'a>(pts: impl Iterator<Item = &'a [f64; 3]>, dims: usize) -> Result<([f64; 3], f64), String> {
    let mut lo = [0.0; 3];
    let mut hi = [0.0; 3];
    let mut any = false;
    for p in pts.filter(|p| p[..dims].iter().all(|v| v.is_finite())) {
        if !any {
            lo = *p;
            hi = *p;
            any = true;
        }
        for a in 0..dims {
            lo[a] = lo[a].min(p[a]);
            hi[a] = hi[a].max(p[a]);
        }
    }
    if !any {
        return Err(EMPTY.into());
    }
    let side = (0..dims).map(|a| hi[a] - lo[a]).fold(0.0, f64::max);
    if !(side > 0.0 && side.is_finite()) {
        return Err(SINGLE.into());
    }
    for v in lo.iter_mut().skip(dims) {
        *v = 0.0;
    }
    Ok((lo, side))
}

/// 21 ビットの数の各ビットの間に 0 を 2 つずつはさむ（Z 順の番号）
fn spread3(a: u64) -> u64 {
    let mut x = a & 0x1f_ffff;
    x = (x | x << 32) & 0x001f_0000_0000_ffff;
    x = (x | x << 16) & 0x001f_0000_ff00_00ff;
    x = (x | x << 8) & 0x100f_00f0_0f00_f00f;
    x = (x | x << 4) & 0x10c3_0c30_c30c_30c3;
    x = (x | x << 2) & 0x1249_2492_4924_9249;
    x
}

/// 座標 $v$ の、原点 `lo`・一辺 $L/2^{\text{bits}}$ の格子の箱の番号（箱は下端を含み上端を含まない。周期に回す前）
fn cell(v: f64, lo: f64, side: f64, bits: u32) -> u64 {
    let c = ((v - lo) / side * (1u64 << bits) as f64).floor();
    if c <= 0.0 {
        0
    } else {
        c as u64
    }
}

/// 段 $k$ の箱の大きさ
fn eps_of(side: f64, k: u32) -> f64 {
    side / (1u64 << k) as f64
}

/// 数えた段のうち細かい方の最大 [`FIT_LEVELS`] 段で、$\log N$ を $\log(1/\varepsilon)$ に当てはめる
fn fit(mut counts: Vec<(u32, f64)>, side: f64) -> Result<BoxDim, String> {
    if counts.len() > FIT_LEVELS {
        counts.drain(..counts.len() - FIT_LEVELS);
    }
    let levels = counts.len();
    if levels < MIN_LEVELS {
        return Err(format!(
            "細かさが足りません（当てはめに使える箱の大きさが {levels} 段だけです。{MIN_LEVELS} 段以上要ります。点を増やすか、深さ n を大きくしてください）"
        ));
    }
    let xs: Vec<f64> = counts.iter().map(|&(k, _)| -eps_of(side, k).ln()).collect();
    let ys: Vec<f64> = counts.iter().map(|&(_, n)| n.ln()).collect();
    let m = levels as f64;
    let (mx, my) = (xs.iter().sum::<f64>() / m, ys.iter().sum::<f64>() / m);
    let sxx: f64 = xs.iter().map(|x| (x - mx).powi(2)).sum();
    let sxy: f64 = xs.iter().zip(&ys).map(|(x, y)| (x - mx) * (y - my)).sum();
    let syy: f64 = ys.iter().map(|y| (y - my).powi(2)).sum();
    let d = sxy / sxx;
    let r2 = if syy > 0.0 { (sxy * sxy / (sxx * syy)).min(1.0) } else { 1.0 };
    let (k0, k1) = (counts[0].0, counts[levels - 1].0);
    Ok(BoxDim { d, levels, r2, eps: (eps_of(side, k1), eps_of(side, k0)), counts })
}

/// 点の集まりのボックス計数の次元（`dims` は使う座標の数 1〜3。1 次元・2 次元の点は残りの座標を 0 にしてある）。
/// 段 $k$ は、箱の数が（一番細かい段で同じ箱の点を 1 つと数えた）点の数の $1/8$ を超える手前まで
pub fn box_dimension_points(p: &[[f64; 3]], dims: usize) -> Result<BoxDim, String> {
    points_dimension(p, dims, 0.0, None)
}

/// [`box_dimension_points`] で、箱の一辺を `min_eps` 以上に限り、枠（左下の角と一辺）を決めたもの（None なら外接正方形）
fn points_dimension(p: &[[f64; 3]], dims: usize, min_eps: f64, given: Option<([f64; 3], f64)>) -> Result<BoxDim, String> {
    let dims = dims.clamp(1, 3);
    let tight = frame(p.iter(), dims)?;
    let (lo, side) = given.unwrap_or(tight);
    // 枠を決めたとき（表示範囲）も、図形そのものの外接正方形の 1/4 より大きい箱は数えない（小さな図形が 1 つの箱に収まる段で傾きが下がる）
    let max_eps = tight.1 / (1u64 << FIRST) as f64;
    let finite: Vec<&[f64; 3]> = p.iter().filter(|q| q[..dims].iter().all(|v| v.is_finite())).collect();
    // ずらし方ごとの、段ごとの箱の数（FIRST..=FINEST）
    let mut per_shift: Vec<Vec<usize>> = Vec::with_capacity(SHIFTS.len());
    let mut distinct = 0;
    let mut keys: Vec<u64> = Vec::with_capacity(finite.len());
    for (s, &shift) in SHIFTS.iter().enumerate() {
        keys.clear();
        let mask = (1u64 << FINEST) - 1;
        keys.extend(finite.iter().map(|q| (0..dims).fold(0u64, |acc, a| acc | spread3(cell(q[a], lo[a] - shift * side, side, FINEST) & mask) << a)));
        keys.sort_unstable();
        keys.dedup();
        if s == 0 {
            distinct = keys.len();
        }
        per_shift.push(
            (FIRST..=FINEST)
                .map(|k| {
                    let shift = 3 * (FINEST - k);
                    let mut n = 0usize;
                    let mut last = u64::MAX;
                    for &key in &keys {
                        let b = key >> shift;
                        if b != last {
                            n += 1;
                            last = b;
                        }
                    }
                    n
                })
                .collect(),
        );
    }
    let limit = (distinct / 8) as f64;
    let mut counts = Vec::new();
    for (i, k) in (FIRST..=FINEST).enumerate() {
        let n = per_shift.iter().map(|c| c[i] as f64).sum::<f64>() / SHIFTS.len() as f64;
        if n > limit || eps_of(side, k) < min_eps * (1.0 - 1e-9) {
            break;
        }
        if eps_of(side, k) > max_eps * (1.0 + 1e-9) {
            continue;
        }
        counts.push((k, n));
    }
    fit(counts, side)
}

/// 線分 $a$–$b$ が通る箱（原点 `lo`・一辺 $L/2^{\text{bits}}$ の格子。番号は $2^{\text{bits}}$ の周期に回す）を、格子に沿って全部 `out` に入れる。
/// 1 歩で 1 つの座標だけ 1 つ進むので、歩数は両端の箱の番号の差の和で決まる（必ず止まる）
fn walk(a: &[f64; 3], b: &[f64; 3], lo: &[f64; 3], side: f64, bits: u32, dims: usize, out: &mut Vec<u64>) {
    let g = (1u64 << bits) as f64;
    let mut c = [0i64; 3];
    let mut end = [0i64; 3];
    let mut t_max = [f64::INFINITY; 3];
    let mut t_delta = [f64::INFINITY; 3];
    for k in 0..dims {
        let ua = (a[k] - lo[k]) / side * g;
        let ub = (b[k] - lo[k]) / side * g;
        c[k] = cell(a[k], lo[k], side, bits) as i64;
        end[k] = cell(b[k], lo[k], side, bits) as i64;
        let d = ub - ua;
        if end[k] != c[k] && d != 0.0 {
            let next = if d > 0.0 { (c[k] + 1) as f64 } else { c[k] as f64 };
            t_max[k] = (next - ua) / d;
            t_delta[k] = 1.0 / d.abs();
        }
    }
    let mask = (1u64 << bits) - 1;
    let key = |c: &[i64; 3]| (0..dims).fold(0u64, |acc, k| acc | ((c[k] as u64) & mask) << (21 * k));
    out.push(key(&c));
    let steps: i64 = (0..dims).map(|k| (end[k] - c[k]).abs()).sum();
    for _ in 0..steps {
        // まだ端の箱に着いていない座標のうち、次の境目を一番先に越えるもの
        let k = (0..dims).filter(|&k| c[k] != end[k]).min_by(|&i, &j| t_max[i].total_cmp(&t_max[j])).unwrap_or(0);
        c[k] += (end[k] - c[k]).signum();
        t_max[k] += t_delta[k];
        out.push(key(&c));
    }
}

/// 折れ線（NaN で切れた点の列。L システム・アポロニウスのガスケット・軌道）のボックス計数の次元。線分が通る箱を全部数える。
/// 段 $k$ は、箱の数が線分の数の $1/4$ を超える手前まで。線分が無ければ（点だけの列）点として数える
pub fn box_dimension_segments(p: &[[f64; 3]], dims: usize) -> Result<BoxDim, String> {
    segments_dimension(p, dims, Some(4), 0.0, None)
}

/// 2D の曲線のメッシュ（なめらかな曲線を、画面の画素より細かく分けた折れ線）のボックス計数の次元。
/// [`box_dimension_segments`] と同じだが、枠は外接正方形を両側に一辺の 1/8 ずつ広げたもので、
/// 段 $k$ は線分の数によらず、箱の一辺が表示範囲 `view` $= [x_0, x_1, y_0, y_1]$ を覆う正方形の $1/512$ 以上まで
pub fn box_dimension_mesh_curve(p: &[[f64; 3]], view: [f64; 4]) -> Result<BoxDim, String> {
    let (_, vside) = view_square(view)?;
    let (lo, side) = frame(p.iter(), 2)?;
    let margin = side / 8.0;
    segments_dimension(p, 2, None, vside / 512.0, Some(([lo[0] - margin, lo[1] - margin, 0.0], side + 2.0 * margin))).map_err(|e| {
        if e.starts_with("細かさが足りません") {
            "細かさが足りません（曲線が表示範囲に比べて小さすぎます。曲線が表示範囲いっぱいになるように拡大してください）".to_string()
        } else {
            e
        }
    })
}

/// 表示範囲 $[x_0, x_1, y_0, y_1]$ を覆う正方形（左下の角と一辺）
fn view_square(view: [f64; 4]) -> Result<([f64; 3], f64), String> {
    let [x0, x1, y0, y1] = view;
    let (cx, cy) = (0.5 * (x0 + x1), 0.5 * (y0 + y1));
    let half = 0.5 * (x1 - x0).abs().max((y1 - y0).abs());
    if !(half > 0.0 && half.is_finite() && cx.is_finite() && cy.is_finite()) {
        return Err(EMPTY.into());
    }
    Ok(([cx - half, cy - half, 0.0], 2.0 * half))
}

/// 折れ線のボックス計数の次元（段は、箱の数が線分の数の `1/per_box` を超える手前まで（None なら数によらない）、箱の一辺が `min_eps` 以上まで。
/// 枠 `given` が None なら外接正方形）
fn segments_dimension(p: &[[f64; 3]], dims: usize, per_box: Option<usize>, min_eps: f64, given: Option<([f64; 3], f64)>) -> Result<BoxDim, String> {
    let dims = dims.clamp(1, 3);
    let finite = |q: &[f64; 3]| q[..dims].iter().all(|v| v.is_finite());
    let segs: Vec<(&[f64; 3], &[f64; 3])> =
        p.windows(2).filter(|w| finite(&w[0]) && finite(&w[1]) && w[0][..dims] != w[1][..dims]).map(|w| (&w[0], &w[1])).collect();
    if segs.is_empty() {
        return box_dimension_points(p, dims);
    }
    let tight = frame(segs.iter().flat_map(|(a, b)| [*a, *b]), dims)?;
    let (lo, side) = given.unwrap_or(tight);
    let max_eps = tight.1 / (1u64 << FIRST) as f64;
    let limit = per_box.map_or(f64::INFINITY, |b| (segs.len() / b.max(1)) as f64);
    let mut counts = Vec::new();
    let mut keys = Vec::new();
    for k in FIRST..=FINEST {
        if eps_of(side, k) < min_eps * (1.0 - 1e-9) {
            break;
        }
        if eps_of(side, k) > max_eps * (1.0 + 1e-9) {
            continue;
        }
        let mut total = 0usize;
        for &shift in &SHIFTS {
            let origin = [lo[0] - shift * side, lo[1] - shift * side, lo[2] - shift * side];
            keys.clear();
            for (a, b) in &segs {
                walk(a, b, &origin, side, k, dims, &mut keys);
                if keys.len() > 4 * segs.len() + (1 << 16) {
                    // 長い線分が細かい段で箱をたくさん通るときは、途中で重なりを除いて詰める
                    keys.sort_unstable();
                    keys.dedup();
                }
            }
            keys.sort_unstable();
            keys.dedup();
            total += keys.len();
        }
        let n = total as f64 / SHIFTS.len() as f64;
        if n > limit {
            break;
        }
        counts.push((k, n));
    }
    fit(counts, side)
}

/// 相似次元: 縮小率 $r_i$ の並びで $\sum_i r_i^{\,s} = 1$ を $s \in [0, 10]$ の二分法で解いた $s$（モランの式）。
/// 写像の重なりは確かめない（重なりが無ければ、引き寄せる集合の次元）。縮まない写像（$r_i \ge 1$）があれば None
pub fn moran(r: &[f64]) -> Option<f64> {
    if r.is_empty() || r.iter().any(|&x| !(0.0..1.0).contains(&x)) {
        return None;
    }
    let f = |s: f64| r.iter().filter(|&&x| x > 0.0).map(|&x| x.powf(s)).sum::<f64>() - 1.0;
    let (mut a, mut b) = (0.0_f64, 10.0_f64);
    if f(a) <= 0.0 {
        return Some(0.0);
    }
    if f(b) >= 0.0 {
        return Some(b);
    }
    for _ in 0..200 {
        let m = 0.5 * (a + b);
        if m <= a || m >= b {
            break;
        }
        if f(m) > 0.0 {
            a = m;
        } else {
            b = m;
        }
    }
    Some(0.5 * (a + b))
}

/// 脱出時間の画像の、脱出しない画素のうち、隣（上下左右）に脱出する画素があるものの中心（境目の内側の 1 画素の幅の線）
pub fn escape_boundary(r: &EscapeRaster) -> Vec<[f64; 3]> {
    let [x0, x1, y0, y1] = r.rect;
    let (dx, dy) = ((x1 - x0) / r.w as f64, (y1 - y0) / r.h as f64);
    let inside = |i: usize, j: usize| r.nu[j * r.w + i] < 0.0;
    let mut out = Vec::new();
    for j in 0..r.h {
        for i in 0..r.w {
            if !inside(i, j) {
                continue;
            }
            let edge = (i > 0 && !inside(i - 1, j)) || (i + 1 < r.w && !inside(i + 1, j)) || (j > 0 && !inside(i, j - 1)) || (j + 1 < r.h && !inside(i, j + 1));
            if edge {
                out.push([x0 + (i as f64 + 0.5) * dx, y0 + (j as f64 + 0.5) * dy, 0.0]);
            }
        }
    }
    out
}

/// 脱出時間の境目を探す画像の一辺の画素数。回数の上限 $N \le 256$ なら 1024、それより多ければ
/// 計算の量（画素の数 × $N$）がほぼ同じになるように減らす（256 まで。16 の倍数）
pub fn escape_size(max_iter: u32) -> usize {
    let n = ESCAPE_SIZE as f64 * (256.0 / f64::from(max_iter.max(1))).sqrt().min(1.0);
    ((n as usize).max(256) / 16) * 16
}

/// 脱出時間の図の境目のボックス計数の次元。表示範囲 `rect` $= [x_0, x_1, y_0, y_1]$ を覆う正方形のうち、
/// 境目のある所（粗い画像で探す）を覆う正方形を $n \times n$ 画素にして、境目の画素の中心を点として数える（箱は 8 画素以上）
pub fn escape_dimension(rule: &EscapeRule, rect: [f64; 4], n: usize, max_iter: u32, radius: f64) -> Result<BoxDim, String> {
    let (vlo, vside) = view_square(rect)?;
    // 先に粗い画像（256 × 256）で境目のある所を探し、その外接正方形を両側に一辺の 1/8（粗い画素 2 つ分以上）広げて
    // 表示範囲を覆う正方形の中に収めたものを、n × n 画素にする（表示範囲に比べて小さく見える図形でも、画素を境目に使う。
    // 広げるのは、格子を周期に回したとき、円のように枠に接する図形の両端の箱が重ならないように）
    let coarse = escape_raster(rule, [vlo[0], vlo[0] + vside, vlo[1], vlo[1] + vside], COARSE, COARSE, max_iter, radius, 0);
    let found = escape_boundary(&coarse);
    if found.is_empty() {
        return Err("表示範囲に、脱出する点としない点の境目がありません".into());
    }
    let (blo, bside) = frame(found.iter(), 2).unwrap_or((vlo, vside));
    let margin = (2.0 * vside / COARSE as f64).max(bside / 8.0);
    let side = (bside + 2.0 * margin).min(vside);
    let place = |c: f64, v0: f64| (c - 0.5 * side).clamp(v0, v0 + vside - side);
    let lo = [place(blo[0] + 0.5 * bside, vlo[0]), place(blo[1] + 0.5 * bside, vlo[1]), 0.0];
    let r = escape_raster(rule, [lo[0], lo[0] + side, lo[1], lo[1] + side], n, n, max_iter, radius, 0);
    let pts = escape_boundary(&r);
    if pts.is_empty() {
        return Err("表示範囲に、脱出する点としない点の境目がありません".into());
    }
    points_dimension(&pts, 2, ESCAPE_MIN_PIXELS * side / n as f64, Some((lo, side))).map_err(|e| {
        if e.starts_with("細かさが足りません") {
            "細かさが足りません（境目が表示範囲に比べて小さすぎます。境目が表示範囲いっぱいになるように拡大してください）".to_string()
        } else {
            e
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spread_keeps_bits_apart() {
        assert_eq!(spread3(0b1011), 0b001_000_001_001);
        assert_eq!(spread3((1 << 21) - 1).count_ones(), 21);
    }

    #[test]
    fn line_and_square_points() {
        // 線分の上の等間隔の点は 1、正方形の格子の点は 2
        let line: Vec<[f64; 3]> = (0..100_000).map(|i| [i as f64 / 99_999.0, 0.5 * i as f64 / 99_999.0, 0.0]).collect();
        let d = box_dimension_points(&line, 2).unwrap();
        assert!((d.d - 1.0).abs() < 0.01, "{d:?}");
        let sq: Vec<[f64; 3]> = (0..512 * 512).map(|i| [(i % 512) as f64, (i / 512) as f64, 0.0]).collect();
        let d = box_dimension_points(&sq, 2).unwrap();
        assert!((d.d - 2.0).abs() < 0.02, "{d:?}");
    }

    #[test]
    fn one_long_segment_counts_every_box() {
        // 1 本の斜めの線分でも、通る箱を全部数える（端から端まで抜けない）
        let lo = [0.0; 3];
        let mut out = Vec::new();
        walk(&[0.0, 0.0, 0.0], &[1.0, 0.3, 0.0], &lo, 1.0, 10, 2, &mut out);
        out.sort_unstable();
        out.dedup();
        // 初めの箱と、横に 1024 本・縦に ⌊0.3 × 1024⌋ = 307 本の境目を越えた箱（右端 x = 1 の箱は周期に回して左端の列の 307 段目）
        assert_eq!(out.len(), 1 + 1024 + 307);
    }

    #[test]
    fn moran_solves_simple_cases() {
        assert!((moran(&[0.5; 3]).unwrap() - 3f64.ln() / 2f64.ln()).abs() < 1e-12);
        assert!((moran(&[0.5, 0.5]).unwrap() - 1.0).abs() < 1e-12);
        assert_eq!(moran(&[0.5, 1.0]), None);
        assert_eq!(moran(&[]), None);
        assert_eq!(moran(&[0.3]), Some(0.0));
    }

    #[test]
    fn escape_size_keeps_work_bounded() {
        assert_eq!(escape_size(100), 1024);
        assert_eq!(escape_size(256), 1024);
        assert_eq!(escape_size(1024), 512);
        assert_eq!(escape_size(1_000_000), 256);
    }
}
