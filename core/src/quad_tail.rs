//! ∞ までの積分のうち、中身が $\lvert t\rvert^{-p}$（$p < 3/2$）のようにゆっくり小さくなるもの。
//!
//! `quad.rs` の写し方（$t = a + s/(1-s)$）は、$s = 1$ の丸めで $t$ の大きい所を切り捨てる。$\int_1^\infty x^{-6/5}dx = 5$ が 4.9973、
//! 発散する $\int_1^\infty x^{-1/3}dx$ が $1.2\times10^{11}$ になっていた。ここでは遠くの点での値の比から $p$ を測り、
//! $p \le 1$ なら発散、$1 < p < 3/2$ なら $t = b\,e^u$ と置く（中身は $e^{-(p-1)u}$ で小さくなる）。
//! $\frac{1}{t\ln^2t}$ のように $p$ が 1 へ寄っていく中身は、$u$ の側で $u^{-q}$ になるので、部分和を外挿する（[`by_log`]）

use crate::quad::{integrate as quad, least_squares_first, Budget, Tol};

/// 測る点の数
const POINTS: usize = 9;
/// $u$ の上限（$e^u$ があふれない所まで）
const FAR: f64 = 690.0;

/// 遠くでの小さくなり方
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Tail {
    /// 符号が変わる・0 になる・$p \ge 3/2$ など。今までの写し方でよい
    Other,
    /// $\lvert f\rvert$ が $\lvert t\rvert^{-p}$ くらい。`steady` は、場所によらず同じ $p$ か
    Slow { p: f64, steady: bool },
}

/// 始点の縮尺の約 $2^{20}$〜$2^{52}$ 倍の所での、$\lvert f\rvert \approx C\lvert t\rvert^{-p}$ の $p$
pub(crate) fn tail(f: &mut dyn FnMut(&[f64], &mut [f64]), base: f64, dir: f64, budget: &Budget) -> Tail {
    if !budget.take(POINTS as u64) {
        return Tail::Other;
    }
    let l = base.abs().max(1.0);
    // 2 の累乗ちょうどの間隔だと、周期のある中身がどの点でも同じ値になりうる。少しずらした比にする
    let ts: [f64; POINTS] = std::array::from_fn(|k| dir * l * 2f64.powi(20) * 16.37f64.powi(k as i32));
    let mut v = [0.0; POINTS];
    f(&ts, &mut v);
    if v.iter().any(|x| !x.is_finite() || *x == 0.0 || x.signum() != v[0].signum()) {
        return Tail::Other;
    }
    let ps: [f64; POINTS - 1] = std::array::from_fn(|k| (v[k] / v[k + 1]).ln() / 16.37f64.ln());
    let p = ps[POINTS - 2];
    let spread = ps[3..].iter().map(|q| (q - p).abs()).fold(0.0, f64::max);
    // 振動を含む中身（(2 + cos t)/t など）は、点ごとの比が大きく揺れる
    if p >= 1.5 || spread > 0.25 {
        return Tail::Other;
    }
    Tail::Slow { p, steady: spread <= (0.01 * (p - 1.0).abs()).clamp(1e-9, 1e-3) }
}

/// $\int_a^\infty f\,dt$（`dir` < 0 なら $\int_{-\infty}^a$）。発散する・決められないなら None
pub(crate) fn integrate(f: &mut dyn FnMut(&[f64], &mut [f64]), base: f64, dir: f64, p: f64, steady: bool, tol: Tol, budget: &Budget) -> Option<f64> {
    if steady && p <= 1.0 + 1e-6 {
        return None;
    }
    // 近くの有限の区間と、t = b e^u と置く残りの境目（0 と同じ側の、縮尺 1 以上の所）
    let l = base.abs().max(1.0);
    let b = dir * (dir * base + l).max(l);
    let was = budget.rough.replace(false);
    let near = quad(f, base.min(b), base.max(b), tol, budget);
    let mut ts = [0.0; 15];
    let mut g = |us: &[f64], out: &mut [f64]| {
        let n = us.len();
        for (t, &u) in ts[..n].iter_mut().zip(us) {
            *t = b * u.exp();
        }
        f(&ts[..n], out);
        for (o, &t) in out.iter_mut().zip(&ts) {
            *o *= t.abs();
        }
    };
    let mut rest = None;
    if p > 1.0 + 1e-6 {
        let far = (40.0 / (p - 1.0)).min(FAR);
        let v = quad(&mut g, 0.0, far, tol, budget);
        let mut end = [0.0];
        g(&[far], &mut end);
        // 切り捨てた先は、中身が C t^{-p} に落ち着いていれば等比で足せる。落ち着いていなければ、無視できる大きさのときだけ
        let cut = end[0] / (p - 1.0);
        if steady || cut.abs() <= tol.rel * (near + v).abs() {
            rest = Some(v + cut);
        }
    }
    if rest.is_none() && !steady && (p - 1.0).abs() < 0.3 {
        rest = by_log(&mut g, tol, budget);
    }
    let rough = budget.rough.replace(was);
    let v = near + rest?;
    (v.is_finite() && !rough && !budget.exhausted()).then_some(v)
}

/// $\int_0^\infty g\,du$。$g \approx u^{-q}(c_0 + c_1/u + \cdots)$ とみて、$S = S(U) + U g(U)\sum_{i<k}c_iU^{-i}$ を最小二乗で合わせて外挿する。
/// 形が合わない（$\frac{1}{u\ln u}$ など。発散も収束もある）と、次数や使う点を変えたときに値がそろわないので None
fn by_log(g: &mut dyn FnMut(&[f64], &mut [f64]), tol: Tol, budget: &Budget) -> Option<f64> {
    const N: usize = 28;
    let us: [f64; N] = std::array::from_fn(|k| 0.98 * FAR * 0.87f64.powi((N - 1 - k) as i32));
    let mut at = [0.0; N];
    for (us, out) in us.chunks(15).zip(at.chunks_mut(15)) {
        if !budget.take(us.len() as u64) {
            return None;
        }
        g(us, out);
    }
    if at.iter().any(|v| !v.is_finite() || *v == 0.0) {
        return None;
    }
    let inner = Tol { rel: tol.rel.min(1e-12), ..tol };
    let (mut from, mut sum) = (0.0, 0.0);
    let mut sums = Vec::with_capacity(N);
    for &u in &us {
        sum += quad(g, from, u, inner, budget);
        sums.push(sum);
        from = u;
    }
    settled(&us, &sums, &at, 1e-9)
}

/// 部分和 $S(U)$（足す項・中身 $g(U)$ が $U^{-q}(c_0+c_1/U+\cdots)$ の形で小さくなる）の行き先。`at` は $g$ の値。
/// $q$ が 1 に近い・1 へ寄っていく（$\frac1{u\ln u}$）・外挿の値がそろわないなら None
pub(crate) fn settled(us: &[f64], sums: &[f64], at: &[f64], tol: f64) -> Option<f64> {
    let n = us.len();
    let q = |a: usize, b: usize| (at[a] / at[b]).ln() / (us[b] / us[a]).ln();
    let (mid, far) = (q(n - 13, n - 7), q(n - 7, n - 1));
    if far.is_nan() || far < 1.05 || far + (far - mid).min(0.0) < 1.05 {
        return None;
    }
    let fit = |k: usize, n0: usize| {
        let rows = (n0..n)
            .map(|m| {
                let w = us[m] * at[m];
                std::iter::once(1.0).chain((0..k).map(|i| w * (us[n0] / us[m]).powi(i as i32))).collect()
            })
            .collect();
        least_squares_first(rows, sums[n0..].to_vec())
    };
    // 点の取り方 2 通りと次数 3 つの、6 つの値がそろうこと
    let mut best: Option<(f64, f64)> = None;
    for k in 3..8 {
        let vs: Option<Vec<f64>> = [(k, n / 5), (k, n / 2), (k + 1, n / 5), (k + 1, n / 2), (k + 2, n / 5), (k + 2, n / 2)].iter().map(|&(k, n0)| fit(k, n0)).collect();
        let vs = vs?;
        let (lo, hi) = vs.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), v| (l.min(*v), h.max(*v)));
        if best.is_none_or(|(d, _)| hi - lo < d) {
            best = Some((hi - lo, vs[3]));
        }
    }
    let (d, v) = best?;
    (v.is_finite() && d <= tol * v.abs()).then_some(v)
}

/// 0 から `dir` の向きに幅 `h` の区間の積分で、中身が 0 の近くで $\frac1t$ に近い速さで大きくなるもの。$t = \frac1u$ と置く
pub(crate) fn at_zero(f: &mut dyn FnMut(&[f64], &mut [f64]), dir: f64, h: f64, tol: Tol, budget: &Budget) -> Option<f64> {
    let mut ts = [0.0; 15];
    let mut g = |us: &[f64], out: &mut [f64]| {
        let n = us.len();
        for (t, &u) in ts[..n].iter_mut().zip(us) {
            *t = dir / u;
        }
        f(&ts[..n], out);
        for (o, &u) in out.iter_mut().zip(us) {
            // u² は e^690 の 2 乗であふれる
            *o = *o / u / u;
        }
    };
    match tail(&mut g, 1.0 / h, 1.0, budget) {
        Tail::Slow { p, steady } => integrate(&mut g, 1.0 / h, 1.0, p, steady, tol, budget),
        Tail::Other => None,
    }
}
