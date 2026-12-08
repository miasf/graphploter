//! 押した点を式の上へ戻す（`docs/plan-locus-complex-integral.md` の N4）。
//!
//! 画面で押した点は、描いた折れ線・三角形の上の点なので、式の上からは少しずれている。ここで式の上の正確な点に寄せる:
//! - 陰関数 $F = 0$（2D の曲線・3D の面）: 押した点からニュートン法で面へ寄せる（[`crate::system::newton_onto_in`]）
//! - 媒介変数の曲線 $\mathbf r(t)$: $\lvert \mathbf r(t) - \mathbf p\rvert^2$ を最小にする $t$（粗い格子 256 点 → ニュートン法）
//! - 媒介変数の曲面 $\mathbf r(u, v)$: 同じことを 2 変数で（格子 32 × 32 → ガウス・ニュートン法）
//!
//! 座標は全部「表示中の座標」（画面の横・奥・縦。2D は縦 0）。計算は 1 点だけなので、画面のスレッドの WASM から呼ぶ。

use crate::equation::{Plot, Space};
use crate::eval::{Params, Program};
use crate::mesh::View;
use num_complex::Complex64 as C;

/// 押した点・取っ手を計算するときの、表示の設定
pub struct Setting<'a> {
    pub params: &'a Params,
    pub space: &'a Space,
    pub view: View,
    /// 2D 表示（縦の座標は 0 にする）
    pub flat: bool,
    /// 表示範囲の対角線の長さ（曲線を細かくする目安）
    pub size: f64,
    /// 媒介変数の範囲（範囲の欄。無ければ 0〜2π）
    pub range: &'a dyn Fn(&str) -> (f64, f64),
}

impl Setting<'_> {
    /// n 次元の点を表示中の座標にする（2D は縦 0）
    pub fn show(&self, p: &[f64]) -> [f64; 3] {
        let mut q = self.view.apply(p);
        if self.flat {
            q[2] = 0.0;
        }
        q
    }
}

/// 戻した点の種類
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Onto {
    Implicit,
    Curve { t: f64 },
    Surface { u: f64, v: f64 },
}

/// 戻した点と、その種類・媒介変数の名前（曲線は 1 つ、曲面は 2 つ）
pub type Found = ([f64; 3], Onto, Vec<String>);

/// 押した点 p（表示中の座標）を、source の図形の上へ戻す。戻せなければ None（画面側は元の点のまま）。
/// `tol` は、寄せた点が押した点からこれより遠ければ使わない距離（別の枝へ飛んだ。画面の 3 画素ほど）
pub fn onto(source: &str, s: &Setting, p: [f64; 3], tol: f64) -> Result<Option<Found>, String> {
    let plot = crate::equation::compile_with(source, s.params, s.space)?;
    Ok(onto_plot(&plot, s, p, tol))
}

fn onto_plot(plot: &Plot, s: &Setting, p: [f64; 3], tol: f64) -> Option<Found> {
    let dist = |q: &[f64; 3]| ((q[0] - p[0]).powi(2) + (q[1] - p[1]).powi(2) + (q[2] - p[2]).powi(2)).sqrt();
    let found = match plot {
        Plot::Implicit { prog, .. } => implicit(prog, s, p, tol).map(|q| (q, Onto::Implicit, Vec::new())),
        Plot::Curve { sets, vars } if vars.len() == 1 => {
            curve(sets, s, (s.range)(&vars[0]), p).map(|(q, t)| (q, Onto::Curve { t }, vars.clone()))
        }
        Plot::Locus(l) => {
            curve(&l.sets, s, l.range.unwrap_or_else(|| (s.range)(&l.var)), p).map(|(q, t)| (q, Onto::Curve { t }, vec![l.var.clone()]))
        }
        Plot::Surface { sets, vars } if vars.len() == 2 => {
            let r = [(s.range)(&vars[0]), (s.range)(&vars[1])];
            surface(sets, s, r, p).map(|(q, u, v)| (q, Onto::Surface { u, v }, vars.clone()))
        }
        // 直線でない族の包絡線（L6）は、方程式の陰関数
        Plot::Envelope { inner, .. } => return onto_plot(inner, s, p, tol),
        // リストで複数になった図形は、一番近いもの
        Plot::Multi(ps) => ps
            .iter()
            .filter_map(|q| onto_plot(q, s, p, tol))
            .min_by(|a, b| dist(&a.0).total_cmp(&dist(&b.0))),
        _ => None,
    }?;
    (dist(&found.0) <= tol).then_some(found)
}

/// 陰関数 F = 0 の上へ寄せる（`prog` の変数は表示中の 3 つの座標）。2D では縦の座標を動かさない
fn implicit(prog: &Program, s: &Setting, p: [f64; 3], tol: f64) -> Option<[f64; 3]> {
    let mut q = p;
    if s.flat {
        q[2] = 0.0;
        // 縦の座標で値が変わる式（2D の投影）は、縦 0 の切り口とは違う図形なので寄せない
        let at = |z: f64| {
            let mut o = [C::new(0.0, 0.0)];
            prog.eval_batch(&[&[q[0]][..], &[q[1]][..], &[z][..]], &mut o);
            o[0].re
        };
        let (a, b) = (at(0.0), at(1.0));
        if (a - b).abs() > 1e-12 * (1.0 + a.abs()) {
            return None;
        }
    }
    let dims = if s.flat { 2 } else { 3 };
    crate::system::newton_onto_in(&[prog], &[q], tol, dims).into_iter().next().flatten()
}

/// 媒介変数の値 t での点（表示中の座標）
fn at_t(progs: &[Program], s: &Setting, t: f64) -> [f64; 3] {
    s.show(&crate::locus::Locus::eval(progs, t))
}

fn d2(a: &[f64; 3], b: &[f64; 3]) -> f64 {
    (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)
}

/// 媒介変数の曲線の、p に一番近い点と t（曲線が何本もあれば一番近いもの）
fn curve(sets: &[Vec<Program>], s: &Setting, range: (f64, f64), p: [f64; 3]) -> Option<([f64; 3], f64)> {
    let (a, b) = (range.0.min(range.1), range.0.max(range.1));
    if !(a.is_finite() && b.is_finite()) || a == b {
        return None;
    }
    let mut best: Option<([f64; 3], f64, f64)> = None;
    for progs in sets {
        // 粗い格子（256 点）で一番近い所
        const N: usize = 256;
        let mut start: Option<(f64, f64)> = None;
        for k in 0..=N {
            let t = a + (b - a) * k as f64 / N as f64;
            let q = at_t(progs, s, t);
            let d = d2(&q, &p);
            if d.is_finite() && start.is_none_or(|(_, e)| d < e) {
                start = Some((t, d));
            }
        }
        let Some((mut t, _)) = start else { continue };
        // ニュートン法: g(t) = |r(t) − p|² の g'(t) = 0。微分は中心差分（1 点だけなので十分）
        let h = 1e-5 * (b - a);
        for _ in 0..30 {
            let r0 = at_t(progs, s, t);
            let (rp, rm) = (at_t(progs, s, t + h), at_t(progs, s, t - h));
            let d1: Vec<f64> = (0..3).map(|c| (rp[c] - rm[c]) / (2.0 * h)).collect();
            let dd: Vec<f64> = (0..3).map(|c| (rp[c] - 2.0 * r0[c] + rm[c]) / (h * h)).collect();
            let e: Vec<f64> = (0..3).map(|c| r0[c] - p[c]).collect();
            let g1: f64 = (0..3).map(|c| e[c] * d1[c]).sum();
            let speed: f64 = d1.iter().map(|v| v * v).sum();
            let mut g2: f64 = speed + (0..3).map(|c| e[c] * dd[c]).sum::<f64>();
            // 曲がりの向きで g'' が正でなくなったら、ガウス・ニュートン法（|r'|² だけ）にする
            if !(g2 > 0.25 * speed) {
                g2 = speed;
            }
            if !(g2 > 0.0) || !g1.is_finite() {
                break;
            }
            let next = (t - g1 / g2).clamp(a, b);
            let step = (next - t).abs();
            t = next;
            if step <= 1e-15 * (1.0 + t.abs()) {
                break;
            }
        }
        let q = at_t(progs, s, t);
        let d = d2(&q, &p);
        if d.is_finite() && best.is_none_or(|(_, _, e)| d < e) {
            best = Some((q, t, d));
        }
    }
    best.map(|(q, t, _)| (q, t))
}

/// 媒介変数の値 (u, v) での点（表示中の座標）
fn at_uv(progs: &[Program], s: &Setting, u: f64, v: f64) -> [f64; 3] {
    let pt: Vec<f64> = progs
        .iter()
        .map(|p| {
            let mut o = [C::new(0.0, 0.0)];
            p.eval_batch(&[&[u][..], &[v][..]], &mut o);
            if o[0].im.abs() > 1e-9 * (1.0 + o[0].re.abs()) { f64::NAN } else { o[0].re }
        })
        .collect();
    s.show(&pt)
}

/// 媒介変数の曲面の、p に一番近い点と (u, v)
fn surface(sets: &[Vec<Program>], s: &Setting, r: [(f64, f64); 2], p: [f64; 3]) -> Option<([f64; 3], f64, f64)> {
    let lo = [r[0].0.min(r[0].1), r[1].0.min(r[1].1)];
    let hi = [r[0].0.max(r[0].1), r[1].0.max(r[1].1)];
    if (0..2).any(|k| !(lo[k].is_finite() && hi[k].is_finite()) || lo[k] == hi[k]) {
        return None;
    }
    let mut best: Option<([f64; 3], f64, f64, f64)> = None;
    for progs in sets {
        // 格子 32 × 32 で一番近い所
        const N: usize = 32;
        let mut start: Option<(f64, f64, f64)> = None;
        for i in 0..=N {
            for j in 0..=N {
                let u = lo[0] + (hi[0] - lo[0]) * i as f64 / N as f64;
                let v = lo[1] + (hi[1] - lo[1]) * j as f64 / N as f64;
                let d = d2(&at_uv(progs, s, u, v), &p);
                if d.is_finite() && start.is_none_or(|(_, _, e)| d < e) {
                    start = Some((u, v, d));
                }
            }
        }
        let Some((mut u, mut v, _)) = start else { continue };
        // ガウス・ニュートン法: (JᵀJ) δ = −Jᵀ(r − p)
        let (hu, hv) = (1e-6 * (hi[0] - lo[0]), 1e-6 * (hi[1] - lo[1]));
        for _ in 0..40 {
            let r0 = at_uv(progs, s, u, v);
            let ru: Vec<f64> = {
                let (a, b) = (at_uv(progs, s, u + hu, v), at_uv(progs, s, u - hu, v));
                (0..3).map(|c| (a[c] - b[c]) / (2.0 * hu)).collect()
            };
            let rv: Vec<f64> = {
                let (a, b) = (at_uv(progs, s, u, v + hv), at_uv(progs, s, u, v - hv));
                (0..3).map(|c| (a[c] - b[c]) / (2.0 * hv)).collect()
            };
            let e: Vec<f64> = (0..3).map(|c| r0[c] - p[c]).collect();
            let dot = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(x, y)| x * y).sum::<f64>();
            let (a11, a12, a22) = (dot(&ru, &ru), dot(&ru, &rv), dot(&rv, &rv));
            let (b1, b2) = (-dot(&ru, &e), -dot(&rv, &e));
            let det = a11 * a22 - a12 * a12;
            if !(det.abs() > 1e-300) || !det.is_finite() {
                break;
            }
            let du = (b1 * a22 - b2 * a12) / det;
            let dv = (a11 * b2 - a12 * b1) / det;
            let (nu, nv) = ((u + du).clamp(lo[0], hi[0]), (v + dv).clamp(lo[1], hi[1]));
            let step = (nu - u).abs() + (nv - v).abs();
            u = nu;
            v = nv;
            if step <= 1e-15 * (1.0 + u.abs() + v.abs()) {
                break;
            }
        }
        let q = at_uv(progs, s, u, v);
        let d = d2(&q, &p);
        if d.is_finite() && best.is_none_or(|(_, _, _, e)| d < e) {
            best = Some((q, u, v, d));
        }
    }
    best.map(|(q, u, v, _)| (q, u, v))
}
