//! 流れをたどる計算: 粒子の道・出し続けた粒子の線・今の時刻の流線（`views/transport.rs` から）。
//!
//! どれも解くのは `crate::ode::solve_with_tol`。終わりの時刻まで行けないときは、そこで止めて、いつ・どこで・なぜかを [`Stop`] で返す

use crate::eval::Program;
use crate::ode::{solve_with_tol, Options, Step};

pub type V = [f64; 3];

/// 1 歩の誤差の許し（絶対, 相対）。面積のずれが見えないように、ふだんの解き方より厳しくする
const TOL: (f64, f64) = (1e-11, 1e-10);
/// 流線は絵だけなので、少しゆるく
const DRAWN: (f64, f64) = (1e-9, 1e-8);

/// 計算する命令にした場。変数はいつも x, y, z, t の順（平面では z = 0）
pub struct Flow {
    pub progs: Vec<Program>,
    /// 動く成分の数（2 か 3）
    pub dims: usize,
    /// たどるのをやめる遠さ
    pub limit: f64,
}

/// 止まったわけ
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Why {
    /// 有限の時間で、限りなく遠くへ行く
    Blowup,
    /// 計算できる大きさを超えた（発散するとは限らない）
    Far,
    /// 場の値が無いか、限りなく大きくなる所に入った
    Edge,
    /// 向きが細かく入れ替わって、進めない
    Stuck,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stop {
    pub t: f64,
    pub at: V,
    pub why: Why,
}

fn norm(v: &[f64]) -> f64 {
    v.iter().map(|c| c * c).sum::<f64>().sqrt()
}

impl Flow {
    /// 時刻 t・点 p での速さ
    pub fn at(&self, t: f64, p: &[f64], out: &mut [f64]) {
        let z = [p.get(2).copied().unwrap_or(0.0)];
        let (x, y, t) = ([p[0]], [p[1]], [t]);
        let cols: [&[f64]; 4] = [&x, &y, &z, &t];
        for (o, f) in out.iter_mut().zip(&self.progs) {
            f.eval_batch_real(&cols, std::slice::from_mut(o));
        }
    }

    /// 時刻 `from` に p にいた粒子を `to` までたどる。受け入れた歩ごとに `on` を呼ぶ。途中で止まったら、その所
    pub fn trace(&self, from: f64, p: V, to: f64, on: &mut dyn FnMut(&Step)) -> Option<Stop> {
        if from == to {
            return None;
        }
        let steps = 200_000;
        let opt = Options { limit: self.limit, chord: 0.0, max_arc: f64::INFINITY, arc_dims: 0, max_steps: steps };
        let (mut t, mut y) = (from, p);
        let cut = solve_with_tol(&mut |t, y, dy| self.at(t, y, dy), from, &p[..self.dims], to, opt, TOL, &mut |s| {
            on(s);
            t = s.t1;
            y[..s.y1.len()].copy_from_slice(s.y1);
            true
        });
        if (to - t) * (to - from).signum() <= 0.0 {
            return None;
        }
        let mut v = [0.0; 3];
        self.at(t, &y[..self.dims], &mut v[..self.dims]);
        // 大きさが e 倍になるまでの時間が 0 に縮んでいれば、有限の時間での発散（指数の伸びなら縮まない）
        let (size, speed) = (norm(&y), norm(&v));
        let near = size > 1e6 * (1.0 + norm(&p)) && !(size / speed > 1e-6 * (to - from).abs());
        let why = if near { Why::Blowup } else if size > self.limit { Why::Far } else if cut { Why::Stuck } else { Why::Edge };
        Some(Stop { t, at: y, why })
    }

    /// [`Flow::trace`] の、決まった時刻 `times`（小さい順）での所。`from` より前は `p`、止まった後は NaN
    pub fn sampled(&self, from: f64, p: V, times: &[f64]) -> (Vec<V>, Option<Stop>) {
        let first = times.partition_point(|t| *t <= from);
        let mut out = vec![p; first];
        out.reserve(times.len() - first);
        let end = times.last().copied().unwrap_or(from).max(from);
        let stop = self.trace(from, p, end, &mut |s| {
            while let Some(t) = times.get(out.len()).filter(|t| **t <= s.t1) {
                let mut q = [0.0; 3];
                s.at(((t - s.t0) / s.h).clamp(0.0, 1.0), &mut q[..self.dims]);
                out.push(q);
            }
        });
        out.resize(times.len(), [f64::NAN; 3]);
        (out, stop)
    }

    /// 粒子の道の点（時刻と所）。間は、弦が `gap` より長くならないように埋める
    pub fn path(&self, from: f64, p: V, to: f64, gap: f64) -> (Vec<(f64, V)>, Option<Stop>) {
        let mut out = vec![(from, p)];
        let stop = self.trace(from, p, to, &mut |s| {
            let chord = s.y0.iter().zip(s.y1).map(|(a, b)| (a - b).powi(2)).sum::<f64>().sqrt();
            let m = ((chord / gap).ceil() as usize).clamp(4, 200);
            for j in 1..=m {
                let q = j as f64 / m as f64;
                let mut at = [0.0; 3];
                s.at(q, &mut at[..self.dims]);
                out.push((s.t0 + q * s.h, at));
            }
        });
        (out, stop)
    }

    /// 時刻 t の場を止めて、p から向き `sign` へたどった流線。長さ `ds` ごとに `count` 個（足りない分は NaN）と、一周して閉じたか
    pub fn frozen(&self, t: f64, p: V, sign: f64, ds: f64, count: usize, inside: &dyn Fn(&[f64]) -> bool) -> (Vec<V>, bool) {
        let mut v = [0.0; 3];
        self.at(t, &p[..self.dims], &mut v[..self.dims]);
        let speed = norm(&v);
        let mut out: Vec<V> = Vec::with_capacity(count);
        let mut closed = false;
        if speed > 0.0 && speed.is_finite() {
            // 長さで進む。止まる点の近くでは、ゆっくりになるだけで向きが暴れない
            let small = (1e-4 * speed).powi(2);
            let mut rhs = |_: f64, y: &[f64], dy: &mut [f64]| {
                self.at(t, y, dy);
                let n = (dy.iter().map(|c| c * c).sum::<f64>() + small).sqrt() * sign;
                dy.iter_mut().for_each(|c| *c /= n);
            };
            let opt = Options { limit: 1e150, chord: 0.0, max_arc: f64::INFINITY, arc_dims: 0, max_steps: 20_000 };
            let mut before = p;
            solve_with_tol(&mut rhs, 0.0, &p[..self.dims], ds * count as f64, opt, DRAWN, &mut |s| {
                while out.len() < count && (out.len() + 1) as f64 * ds <= s.t1 * (1.0 + 1e-14) {
                    let mut q = [0.0; 3];
                    s.at((((out.len() + 1) as f64 * ds - s.t0) / s.h).clamp(0.0, 1.0), &mut q[..self.dims]);
                    // 出た点のすぐ横を、同じ向きに通ったら一周
                    if out.len() > 3 && passes(before, q, p, 0.02 * ds) {
                        out.push(p);
                        closed = true;
                        return false;
                    }
                    out.push(q);
                    before = q;
                    if !inside(&q) {
                        return false;
                    }
                }
                true
            });
        }
        out.resize(count, [f64::NAN; 3]);
        (out, closed)
    }
}

/// 点 p が、線分 ab から `near` より近いか
fn passes(a: V, b: V, p: V, near: f64) -> bool {
    fieldnum::closure::from_segment(p, a, b) <= near
}
