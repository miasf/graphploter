//! 等式で書いた曲線の上の線積分 $\oint_{x^2+y^2=1}\frac1x\,ds$ の値と、発散の判定。
//!
//! 平面の曲線は [`crate::level_curve`] がたどった区間ごとに、媒介変数の 1 次元の積分にする。中身が曲線の上で限りなく大きくなる点は、
//! $\frac1{|g|}$ の極小として探し、近づくときの大きさの累乗から、発散するかを決める（−1 乗かそれより速ければ発散）。
//! 曲線の式 $(\cos t,\sin t)$ で書いたときと、同じ答えになるように。
//! 空間の曲線・たどれない曲線は、今までの点の一覧で足す前に、いちばん大きい点のまわりだけ同じ判定をする

use super::*;
use crate::implicit::{Manifold, Node};
use crate::quad::{Budget, Tol, Trouble};

/// 線積分で、接ベクトルから場の成分ごとの係数を作る決まり
#[derive(Clone, Copy)]
pub(super) enum Weight {
    /// 弧長 $ds$
    Arc,
    /// $F\cdot dr$
    Dot,
    /// $dx_j$
    Coord(usize),
}

/// 中身 `f`（場の成分）と、点の成分の微分 `jac` で決まる、曲線の上の 1 次元の中身
pub(super) struct Line<'a> {
    pub fields: &'a [crate::eval::Program],
    pub jac: &'a [Vec<crate::eval::Program>],
    /// 点の成分（誤りに出す点の座標）
    pub comps: &'a [crate::eval::Program],
    pub weight: Weight,
}

impl Line<'_> {
    /// 変数の値 `u` の点の、読める座標
    fn place(&self, u: [f64; 3]) -> String {
        let p = self.jac.first().map_or(0, Vec::len);
        let inputs: Vec<&[f64]> = u[..p].chunks(1).collect();
        let part = |f: &crate::eval::Program| {
            let mut out = [num_complex::Complex64::new(0.0, 0.0)];
            f.eval_batch(&inputs, &mut out);
            short_number(if out[0].re.abs() < 5e-7 { 0.0 } else { out[0].re })
        };
        format!("({}) ", self.comps.iter().map(part).collect::<Vec<_>>().join(", "))
    }

    /// 点 `pts`・接ベクトル `slopes` での値（実数でなければ NaN）
    fn values(&self, pts: &[[f64; 3]], slopes: &[[f64; 3]]) -> Vec<f64> {
        let p = self.jac.first().map_or(0, Vec::len);
        let cols: Vec<Vec<f64>> = (0..p).map(|l| pts.iter().map(|q| q[l]).collect()).collect();
        let inputs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
        let run = |f: &crate::eval::Program| -> Vec<f64> {
            let mut out = vec![num_complex::Complex64::new(0.0, 0.0); pts.len()];
            f.eval_batch(&inputs, &mut out);
            out.iter().map(|v| crate::eval::as_real(*v)).collect()
        };
        let dr: Vec<Vec<Vec<f64>>> = self.jac.iter().map(|row| row.iter().map(run).collect()).collect();
        let f: Vec<Vec<f64>> = self.fields.iter().map(run).collect();
        (0..pts.len())
            .map(|i| {
                let t: Vec<f64> = dr.iter().map(|row| row.iter().zip(&slopes[i]).map(|(d, s)| d[i] * s).sum()).collect();
                match self.weight {
                    Weight::Arc => f[0][i] * t.iter().map(|x| x * x).sum::<f64>().sqrt(),
                    Weight::Dot => f.iter().zip(&t).map(|(f, t)| f[i] * t).sum(),
                    Weight::Coord(j) => f[0][i] * t[j],
                }
            })
            .collect()
    }
}

/// 中身が限りなく大きくなる点
struct Peak {
    at: f64,
    /// 近くでの大きさ $|t-t_0|^p$ の $p$（決まらなければ None）
    power: Option<f64>,
}

/// $[lo, hi]$ の中の $\frac1{|g|}$ の極小（`reach` は、大きさの累乗を見る距離の目安）。限りなく大きくなると言える点だけ
fn peak(g: &dyn Fn(&[f64]) -> Vec<f64>, lo: f64, hi: f64, ends: (f64, f64), reach: f64) -> Option<Peak> {
    let size = |t: f64| {
        let v = g(&[t])[0];
        if v.is_nan() { 0.0 } else { 1.0 / v.abs() }
    };
    let q = 0.5 * (5f64.sqrt() - 1.0);
    let (mut a, mut b) = (lo, hi);
    let (mut c, mut d) = (b - q * (b - a), a + q * (b - a));
    let (mut fc, mut fd) = (size(c), size(d));
    for _ in 0..90 {
        if fc <= fd {
            (b, d, fd) = (d, c, fc);
            c = b - q * (b - a);
            fc = size(c);
        } else {
            (a, c, fc) = (c, d, fd);
            d = a + q * (b - a);
            fd = size(d);
        }
    }
    let mut at = 0.5 * (a + b);
    for e in [ends.0, ends.1] {
        if (at - e).abs() < 1e-7 * reach {
            at = e;
        }
    }
    // 近づくほど大きくなるか: 距離 10⁻² 〜 10⁻⁶ の、両側の大きい方。丸めで乱れる所（中身が ∞ になる・小さくなる）の手前まで
    let near = |s: f64| {
        let ts: Vec<f64> = [at - s, at + s].into_iter().filter(|t| *t >= ends.0 && *t <= ends.1).collect();
        g(&ts).into_iter().filter(|v| !v.is_nan()).fold(0.0f64, |m, v| m.max(v.abs()))
    };
    let sizes: Vec<f64> = (0..=10).map(|k| near(reach * 10f64.powf(-1.0 - 0.5 * k as f64))).collect();
    let run = 1 + sizes.windows(2).take_while(|w| w[1].is_finite() && w[1] > w[0]).count();
    // 頂上の大きさ。分母がちょうど 0 の点の値は、∞ でなく NaN になることがある
    let close: Vec<f64> = (-20..=20).map(|k| at + reach * 2e-10 * k as f64).filter(|t| *t >= ends.0 && *t <= ends.1).collect();
    let top = g(&close).into_iter().fold(0.0, |m: f64, v| if v.is_nan() { f64::INFINITY } else { m.max(v.abs()) });
    if run < 4 {
        // 中身が実数でなくなる所の縁は、大きくならない
        let infinite = g(&close).iter().any(|v| v.is_infinite());
        return (infinite && sizes[0] > 0.0).then_some(Peak { at, power: None });
    }
    // 2 桁近づいたときの増え方（丸めで乱れ始める手前の所で）
    let last = if run > 8 { run - 3 } else { run - 1 };
    let first = last.saturating_sub(4);
    let power = 2.0 * (sizes[first].log10() - sizes[last].log10()) / (last - first) as f64;
    // 曲線のすぐそばにあるだけの特異点は、頭打ちになる
    if power > -0.05 || top < sizes[run - 1] * 10f64.powf(-1.5 * power) {
        return None;
    }
    Some(Peak { at, power: Some(power) })
}

/// 発散する・確かめられないときの誤り
fn refusal(place: &str, power: Option<f64>) -> Option<String> {
    match power {
        Some(p) if p > -0.956 => None,
        Some(p) if p > -0.995 => Some(format!("積分が収束するかを確かめられません（{place}の近くで、中身が 距離の {} 乗のように大きくなり、−1 乗に近いので収束がとても遅い）", short_number((p * 100.0).round() / 100.0))),
        Some(p) => Some(format!(
            "積分は発散します（曲線の上の点 {place}の近くで、中身の大きさが 距離の −1 乗{}大きくなり、積分が有限になりません）",
            if p < -1.05 { "より速く" } else { "のように" }
        )),
        None => Some(format!("積分が収束するかを確かめられません（{place}の近くで、中身が限りなく大きくなる）")),
    }
}

/// たどった平面の曲線の上の積分
pub(super) fn total(paths: &[crate::level_curve::Path], line: &Line) -> Result<f64, String> {
    const SAMPLES: usize = 33;
    let budget = Budget::new(4_000_000);
    let tol = Tol { rel: 1e-12, panels: 4000, ends: false };
    let (mut parts, mut size) = (Vec::new(), 0.0);
    for s in paths.iter().flat_map(|p| &p.segs) {
        let g = |ts: &[f64]| {
            let (pts, slopes): (Vec<[f64; 3]>, Vec<[f64; 3]>) = ts.iter().map(|&t| (s.at(t), s.slope(t))).map(|(z, d)| ([z.re, z.im, 0.0], [d.re, d.im, 0.0])).unzip();
            line.values(&pts, &slopes)
        };
        let ts: Vec<f64> = (0..SAMPLES).map(|k| -1.0 + 2.0 * k as f64 / (SAMPLES - 1) as f64).collect();
        // 端と真ん中はちょうど特異点に当たりやすいので、少しずらした点で大きさを見る
        let values = g(&ts.iter().map(|t| t * (1.0 - 1e-9) + 1.3e-10).collect::<Vec<_>>());
        size += 2.0 * values.iter().filter(|v| v.is_finite()).map(|v| v.abs()).sum::<f64>() / SAMPLES as f64;
        let mut cuts: Vec<(f64, f64)> = Vec::new();
        for k in 0..SAMPLES {
            let here = if values[k].is_nan() { f64::INFINITY } else { values[k].abs() };
            let (l, r) = (k.saturating_sub(1), (k + 1).min(SAMPLES - 1));
            if values[l].is_nan() && values[r].is_nan() || values[l].abs() > here || values[r].abs() > here || here == 0.0 {
                continue;
            }
            let Some(found) = peak(&g, ts[l], ts[r], (-1.0, 1.0), 1.0) else { continue };
            let z = s.at(found.at);
            if let Some(e) = refusal(&line.place([z.re, z.im, 0.0]), found.power) {
                return Err(e);
            }
            cuts.push((found.at, found.power.unwrap_or(0.0)));
        }
        let mut f = |ts: &[f64], out: &mut [f64]| out.copy_from_slice(&g(ts));
        let part = if cuts.is_empty() {
            crate::quad::integrate(&mut f, -1.0, 1.0, tol, &budget)
        } else {
            // 累乗の形の特異点は、ごく近くを式で（$\lvert x\rvert^{-0.9}$ は刻みを細かくしても遅く、$(1-x)^{-1/4}$ は
            // 特異点のすぐ近くで、中身が丸めで実数でなくなる）。対数などは、刻みを細かくして
            let at: Vec<f64> = cuts.iter().map(|c| c.0).collect();
            let found = match near_powers(&mut f, &cuts, &budget) {
                Some(v) => Ok(v),
                None => crate::quad::integrate_split(&mut f, -1.0, 1.0, &at, false, Tol { rel: 1e-10, ..tol }, &budget),
            };
            found.map_err(|t| {
                let (at, power) = match t {
                    Trouble::Diverges { at, power } => (at, Some(power.min(-1.0))),
                    Trouble::Unsure { at, .. } | Trouble::Unchecked { at } => (at, None),
                    Trouble::TooManyPoints => (0.0, None),
                };
                let z = s.at(at);
                refusal(&line.place([z.re, z.im, 0.0]), power).unwrap_or_default()
            })?
        };
        if budget.exhausted() {
            return Err("等式で書いた曲線の上の積分を計算しきれません（中身が細かく振動するか、曲線の近くで大きくなりすぎる）".into());
        }
        parts.push(part);
    }
    let total = crate::accurate::sum(&parts);
    // 打ち消し合って丸めだけが残った値は 0
    Ok(if total.abs() <= 1e-13 * size { 0.0 } else { total })
}

/// 特異点 `cuts`（位置と累乗）のごく近くを、$C\lvert t-t_0\rvert^p$ の積分で置き換えた $\int_{-1}^1$。累乗の形でなければ None
fn near_powers(f: &mut dyn FnMut(&[f64], &mut [f64]), cuts: &[(f64, f64)], budget: &Budget) -> Option<f64> {
    const NEAR: f64 = 1e-3;
    let mut cuts = cuts.to_vec();
    cuts.sort_by(|a, b| a.0.total_cmp(&b.0));
    if cuts.windows(2).any(|w| w[1].0 - w[0].0 < 16.0 * NEAR) || cuts.iter().any(|c| c.1 >= 0.0) {
        return None;
    }
    let mut value = |t: f64| {
        let mut out = [0.0];
        f(&[t], &mut out);
        out[0]
    };
    // 片側ずつ: 端から NEAR までは $s^p(C+as+bs^2)$ の積分（$p$ は、1・2・4・8 倍の距離の値の比から）
    let mut total = 0.0;
    let mut pieces = Vec::new();
    let mut from = -1.0;
    for (c, _) in &cuts {
        for side in [-1.0, 1.0] {
            if !(-1.0..=1.0).contains(&(c + side * 8.0 * NEAR)) {
                continue;
            }
            let v = [1.0, 2.0, 4.0, 8.0].map(|k| value(c + side * k * NEAR));
            let r = [v[1] / v[0], v[2] / v[1], v[3] / v[2]].map(f64::log2);
            let p = (8.0 * r[0] - 6.0 * r[1] + r[2]) / 3.0;
            // 丸めの分だけずれた累乗は、簡単な分数に
            let p = (1..=12).map(|q| (p * f64::from(q)).round() / f64::from(q)).find(|s| (s - p).abs() < 1e-6).unwrap_or(p);
            // 対数が掛かると、比が距離でゆっくり変わる
            if p.is_nan() || p <= -0.956 || (r[1] - r[0]).abs() > 3e-3 {
                return None;
            }
            // $s=\mathrm{NEAR}\cdot k$（$k=1,2,4$）での $f\,k^{-p}=C+ak+bk^2$
            let [w1, w2, w4] = [v[0], v[1] * 2f64.powf(-p), v[2] * 4f64.powf(-p)];
            let b = ((w4 - w2) / 2.0 - (w2 - w1)) / 3.0;
            let a = w2 - w1 - 3.0 * b;
            total += NEAR * ((w1 - a - b) / (p + 1.0) + a / (p + 2.0) + b / (p + 3.0));
        }
        if c - NEAR > from {
            pieces.push((from, c - NEAR));
        }
        from = (c + NEAR).max(-1.0);
    }
    if from < 1.0 {
        pieces.push((from, 1.0));
    }
    let tol = Tol { rel: 1e-11, panels: 4000, ends: true };
    let total = total + pieces.into_iter().map(|(a, b)| crate::quad::integrate(f, a, b, tol, budget)).sum::<f64>();
    total.is_finite().then_some(total)
}

/// 点の一覧で足す曲線（空間の曲線など）で、中身がいちばん大きい点のまわりが発散していれば、その誤り
pub(super) fn check(m: &Manifold, nodes: &[Node], line: &Line) -> Result<(), String> {
    let pts: Vec<[f64; 3]> = nodes.iter().map(|n| n.u).collect();
    let slopes: Vec<[f64; 3]> = nodes.iter().map(|n| n.frame[0]).collect();
    let sizes: Vec<f64> = line.values(&pts, &slopes).into_iter().map(f64::abs).collect();
    let mut sorted: Vec<f64> = sizes.iter().copied().filter(|v| v.is_finite()).collect();
    sorted.sort_by(f64::total_cmp);
    let Some(&middle) = sorted.get(sorted.len() / 2) else { return Ok(()) };
    let length: f64 = nodes.iter().map(|n| n.w).sum();
    let mut left: Vec<usize> = (0..nodes.len()).filter(|&i| sizes[i] > 1e3 * middle.max(1e-300)).collect();
    for _ in 0..8 {
        let Some(&top) = left.iter().max_by(|a, b| sizes[**a].total_cmp(&sizes[**b])) else { break };
        let (u, t) = (pts[top], slopes[top]);
        let g = |ss: &[f64]| {
            let (pts, slopes): (Vec<[f64; 3]>, Vec<[f64; 3]>) = ss.iter().map(|&s| m.along(u, t, s)).unzip();
            line.values(&pts, &slopes)
        };
        let reach = 0.05 * length;
        if let Some(found) = peak(&g, -0.2 * reach, 0.2 * reach, (-reach, reach), reach) {
            if let Some(e) = refusal(&line.place(m.along(u, t, found.at).0), found.power) {
                return Err(e);
            }
        }
        let far = |i: &usize| (0..3).map(|l| (pts[*i][l] - u[l]).powi(2)).sum::<f64>().sqrt() > 0.2 * reach;
        left.retain(far);
    }
    Ok(())
}
