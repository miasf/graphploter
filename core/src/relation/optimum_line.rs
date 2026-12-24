//! 動く文字が 1 つの数のときの上限・下限 $\sup\{f(x)\mid\text{条件}\}$ で、式に穴・段差・発散のあるもの（文書 33 の「誤った値の直し 1」）。
//!
//! 半直線の上を探す道（[`super::optimum`]）は、見つけた点の値だけを見るので、$x-\lfloor x\rfloor$ の段の手前・$\frac{\sin x}{x}$ の穴・
//! $\tan x$ の極で、近づくだけの値を「取る」と言っていた。ここでは、条件の境目と式の跳ぶ所・値の無い所で直線を分け、
//!
//! - 分けた点の値（条件に合い、値があるときだけ「取る」）
//! - 分けた区間の端へ近づく値（片側の極限。「取る」とは言わない。限りなく大きければ有界でない）
//! - 区間の中のいちばん良い点（端へ近づく値と区別できなければ「取る」と言わない）
//!
//! を比べる。区間の中で値が一定（$\lfloor x\rfloor$）なら、その値は取る。

use super::judge::Tri;
use super::optimum::Best;
use super::order::snap;
use crate::eval::Program;
use crate::limit::Behavior;

/// 分けた 1 つの区間を見る点の数
const INSIDE: usize = 256;
/// 無限の区間の中を見る幅（端からの距離の上限）
const REACH: f64 = 1e6;

pub(super) struct Line<'a> {
    pub goal: &'a Program,
    /// 0 以上（真なら、0 は含まない）
    pub least: &'a [(Program, bool)],
    /// 0 でない
    pub apart: &'a [Program],
    /// 1 なら上限、−1 なら下限
    pub sign: f64,
}

fn at(p: &Program, xs: &[f64]) -> Vec<f64> {
    let mut out = vec![num_complex::Complex64::new(0.0, 0.0); xs.len()];
    p.eval_batch(&[xs], &mut out);
    out.into_iter().map(crate::eval::as_real).collect()
}

/// 2 進の短い小数（整数・1/2 など）か。ここでは式の値に丸めが入らないとみなす
fn plain(x: f64) -> bool {
    (x * 1024.0).fract() == 0.0 && x.abs() < 1e9
}

impl Line<'_> {
    fn values(&self, xs: &[f64]) -> Vec<f64> {
        at(self.goal, xs).into_iter().map(|v| self.sign * v).collect()
    }

    /// 条件に合うか。`exact` でなければ、境目の丸め（$x^2\le2$ の $\sqrt2$）を許す
    fn allowed(&self, x: f64) -> bool {
        let slack = if plain(x) { 0.0 } else { 1e-12 * (1.0 + x.abs()) };
        self.least.iter().all(|(p, strict)| {
            let v = at(p, &[x])[0];
            if *strict { v > slack } else { v >= -slack }
        }) && self.apart.iter().all(|p| at(p, &[x])[0].abs() > slack)
    }

    /// 端 `c` へ `dir` の側から近づくときの値（向きをそろえた値）。決まらなければ None
    fn toward(&self, c: f64, dir: f64) -> Option<f64> {
        let mut sample = |xs: &[f64]| Ok(self.values(xs));
        match crate::limit::side_judged(&mut sample, c, dir).ok()?.0 {
            Behavior::Value(v) => Some(v),
            _ => None,
        }
    }

    /// `cuts`（小さい順。条件の境目・式の跳ぶ所・値の無い所）で分けて調べる。条件に合う点が無ければ None
    pub fn run(&self, cuts: &[f64]) -> Option<Best> {
        let mut ends = vec![f64::NEG_INFINITY];
        ends.extend(cuts);
        ends.push(f64::INFINITY);
        // (値, 取るか, 点)
        let mut found: Vec<(f64, bool, f64)> = Vec::new();
        let mut unsure = false;
        // 値が決められない点の、ありうる大きいほうの値
        let mut doubt = f64::NEG_INFINITY;
        for &c in cuts {
            if !self.allowed(c) {
                continue;
            }
            let v = self.values(&[c])[0];
            if v.is_finite() {
                found.push((v, true, c));
            }
            // 丸めた点（√3 など）のすぐ隣で跳んでいれば、その点の値は決められない（⌊x²⌋ の √3 は 3 だが、f64 では 2）
            if !plain(c) {
                let near = self.values(&[c * (1.0 - 4e-16), c * (1.0 + 4e-16)]);
                if let Some(w) = near.into_iter().filter(|w| w.is_finite() && (w - v).abs() > 1e-6 * (1.0 + v.abs())).max_by(f64::total_cmp) {
                    doubt = doubt.max(w);
                }
            }
        }
        for w in ends.windows(2) {
            let (a, b) = (w[0], w[1]);
            let inner: Vec<f64> = match (a.is_finite(), b.is_finite()) {
                (true, true) => (1..INSIDE).map(|k| a + (b - a) * k as f64 / INSIDE as f64).collect(),
                // 無限の側は、端から倍々に離れる点と、近くの等間隔の点
                _ => {
                    let (c, dir) = if a.is_finite() { (a, 1.0) } else if b.is_finite() { (b, -1.0) } else { (0.0, 1.0) };
                    let mut v: Vec<f64> = (0..INSIDE).map(|k| c + dir * 1e-4 * (REACH / 1e-4f64).powf(k as f64 / INSIDE as f64)).collect();
                    v.extend((1..INSIDE).map(|k| c + dir * k as f64 / 8.0));
                    if !a.is_finite() && !b.is_finite() {
                        v.extend(v.clone().iter().map(|x| -x));
                    }
                    v.sort_by(f64::total_cmp);
                    v.dedup();
                    v
                }
            };
            if inner.windows(2).any(|w| w[1] <= w[0]) || !self.allowed(inner[inner.len() / 2]) {
                continue;
            }
            let v = self.values(&inner);
            if v.iter().any(|x| !x.is_finite()) {
                if v.iter().all(|x| !x.is_finite()) {
                    continue; // 式の値の無い区間
                }
                unsure = true;
            }
            let Some(k) = (0..v.len()).filter(|&k| v[k].is_finite()).max_by(|&i, &j| v[i].total_cmp(&v[j])) else { continue };
            // 区間の中で一定（段の上）: 取る
            let least = v.iter().filter(|x| x.is_finite()).fold(f64::INFINITY, |m, x| m.min(*x));
            if v[k] - least <= 1e-13 * (1.0 + v[k].abs()) {
                found.push((v[k], true, inner[k]));
                continue;
            }
            // 端へ近づく値
            let mut near = f64::NEG_INFINITY;
            for (c, dir) in [(a, 1.0), (b, -1.0)] {
                match self.toward(c, if c.is_finite() { dir } else { -dir }) {
                    Some(l) => {
                        near = near.max(l);
                        found.push((l, false, c));
                    }
                    None => unsure = true,
                }
            }
            // 中のいちばん良い点を、両どなりの点の間で詰める
            let (mut lo, mut hi) = (if k == 0 { inner[0] } else { inner[k - 1] }, *inner.get(k + 1).unwrap_or(&inner[k]));
            let (mut x, mut top) = (inner[k], v[k]);
            for _ in 0..14 {
                let fine: Vec<f64> = (0..=16).map(|j| lo + (hi - lo) * j as f64 / 16.0).collect();
                let w = self.values(&fine);
                let Some(j) = (0..fine.len()).filter(|&j| w[j].is_finite()).max_by(|&i, &j| w[i].total_cmp(&w[j])) else { break };
                if w[j] > top {
                    (x, top) = (fine[j], w[j]);
                }
                (lo, hi) = (fine[j.saturating_sub(1)], fine[(j + 1).min(16)]);
            }
            // 端へ近づく値と区別できない値は、端の値（取るとは言わない）
            if top > near + 1e-9 * (1.0 + near.abs()) || (near == f64::NEG_INFINITY && top.is_finite()) {
                found.push((top, true, x));
            }
        }
        let top = found.iter().map(|f| f.0).max_by(f64::total_cmp)?;
        if top == f64::INFINITY {
            return Some(Best { value: self.sign * top, attained: Tri::Out, open: false, at: vec![0.0], exact: true });
        }
        if doubt > top + 1e-9 * (1.0 + top.abs()) {
            unsure = true;
        }
        let close = |v: f64| v >= top - 1e-12 * (1.0 + top.abs());
        let kept = found.iter().find(|f| f.1 && close(f.0));
        let (_, _, x) = *kept.or_else(|| found.iter().find(|f| close(f.0)))?;
        Some(Best { value: snap(self.sign * top), attained: if kept.is_some() { Tri::In } else { Tri::Out }, open: unsure, at: vec![x], exact: true })
    }
}
