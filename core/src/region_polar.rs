//! 領域 $\{p\mid g_k(p)\ge0\}$ の上の積分を、点 $c$ から出る半直線に沿って求める（平面は極座標、空間は球座標）。
//!
//! `region.rs` の適応型の積分は、座標ごとに切って重ねるので、1 点で大きくなる中身 $\frac1{x^2+y^2}$ や、曲がった縁で大きくなる中身
//! $\frac1{\sqrt{1-x^2-y^2}}$ では計算の回数を使い切り、粗い求積に戻っていた（$2\pi$ が 6.07、発散する $\iint\frac{dxdy}{x^2+y^2}$ が 173）。
//! 半直線の上なら、大きくなる所は区間の端に来るので、`quad.rs` の端の調べで、値も発散も決まる。
//!
//! 半直線の上の切り口は標本で探すので、同じ切り口で測った面積（体積）が `region.rs` の値と合うときだけ答える

use crate::eval::Program;
use crate::quad::{self, Budget, Tol, Trouble};
use crate::region::Integrand;
use std::cell::RefCell;
use std::f64::consts::PI;

/// 半直線の上の標本の数
const SAMPLES: usize = 256;
/// 計算の回数の上限（1 つの中心で。平面・空間）
const WORK: [u64; 2] = [4_000_000, 10_000_000];

/// 答え
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Rays {
    Value(f64),
    /// 発散する（どの向きの半直線でも）。符号（正負の両方なら 0）・大きくなる点（縁か遠くなら None）・領域がどこまでも続くか
    Diverges { sign: i32, center: Option<[f64; 3]>, endless: bool },
    Unknown,
}

/// 発散の仕方: 符号と、中心で起きたか
type Blow = (i32, bool);

struct Star<'a> {
    progs: &'a [Program],
    n: usize,
    c: [f64; 3],
    /// 調べる半径（∞ まで続く領域なら ∞）
    reach: f64,
}

impl Star<'_> {
    fn point(&self, u: &[f64; 3], r: f64) -> [f64; 3] {
        std::array::from_fn(|k| self.c[k] + r * u[k])
    }

    fn inside(&self, u: &[f64; 3], rs: &[f64]) -> Vec<bool> {
        let cols: Vec<Vec<f64>> = (0..self.n).map(|k| rs.iter().map(|&r| self.point(u, r)[k]).collect()).collect();
        let ins: Vec<&[f64]> = cols.iter().map(|c| c.as_slice()).collect();
        let mut ok = vec![true; rs.len()];
        let mut v = vec![num_complex::Complex64::default(); rs.len()];
        for p in self.progs {
            p.eval_batch(&ins, &mut v);
            for (o, v) in ok.iter_mut().zip(&v) {
                *o &= crate::eval::as_real(*v) >= 0.0;
            }
        }
        ok
    }

    /// 向き u の半直線の、領域の中の区間
    fn sections(&self, u: &[f64; 3]) -> Vec<(f64, f64)> {
        let rs: Vec<f64> = if self.reach.is_finite() {
            // 端の近く（中心と、箱の縁）も拾えるように、中心の側だけ等比の点を足す
            let near = (1..=30).rev().map(|k| self.reach / SAMPLES as f64 * 0.5f64.powi(k));
            near.chain((1..=SAMPLES).map(|k| self.reach * k as f64 / SAMPLES as f64)).collect()
        } else {
            (0..SAMPLES).map(|k| 2f64.powf(-30.0 + 60.0 * k as f64 / (SAMPLES - 1) as f64)).collect()
        };
        let ok = self.inside(u, &rs);
        let edge = |mut a: f64, mut b: f64, inner: bool| {
            // a は inner の側、b は反対の側
            for _ in 0..60 {
                let m = 0.5 * (a + b);
                if m == a || m == b {
                    break;
                }
                if self.inside(u, &[m])[0] == inner { a = m } else { b = m }
            }
            a
        };
        let mut out = Vec::new();
        let mut from = ok[0].then_some(0.0);
        for k in 1..rs.len() {
            match (ok[k - 1], ok[k]) {
                (false, true) => from = Some(edge(rs[k], rs[k - 1], true)),
                (true, false) => out.extend(from.take().map(|a| (a, edge(rs[k - 1], rs[k], true)))),
                _ => {}
            }
        }
        if let Some(a) = from {
            out.push((a, if self.reach.is_finite() { self.reach } else { f64::INFINITY }));
        }
        out
    }

    /// 向き u の半直線の上の $\int f\,r^{n-1}dr$ と、$\int r^{n-1}dr$（有限の領域だけ）。発散するなら Err(Some(…))、分からなければ Err(None)
    fn along(&self, u: &[f64; 3], f: &Integrand, tol: Tol, budget: &Budget) -> Result<(f64, f64), Option<Blow>> {
        let power = self.n as i32 - 1;
        let g = |rs: &[f64], out: &mut [f64]| {
            let cols: Vec<Vec<f64>> = (0..self.n).map(|k| rs.iter().map(|&r| self.point(u, r)[k]).collect()).collect();
            let ins: Vec<&[f64]> = cols.iter().map(|c| c.as_slice()).collect();
            f(&ins, out);
            for (o, r) in out.iter_mut().zip(rs) {
                *o = if *o == 0.0 { 0.0 } else { *o * r.powi(power) };
            }
        };
        // 変数を t = r + s にずらす（s は中心の座標の大きさ）。端の調べは t の桁の 10⁻¹² までなので、c + ru の丸めより細かい r を使わない
        let shift = self.c.iter().fold(0.0f64, |m, v| m.max(v.abs()));
        let mut buf = Vec::new();
        let mut g = |ts: &[f64], out: &mut [f64]| {
            buf.clear();
            buf.extend(ts.iter().map(|t| t - shift));
            g(&buf, out);
        };
        let (mut total, mut size) = (0.0, 0.0);
        for (a, b) in self.sections(u) {
            if b <= a {
                continue;
            }
            let sign = |g: &mut dyn FnMut(&[f64], &mut [f64]), r: f64| {
                let mut o = [0.0];
                g(&[r], &mut o);
                o[0].signum() as i32
            };
            // 端のすぐ近くの細い区間は、中身の丸めで相対の目標に届かない。全体の大きさに比べて小さい誤差なら終える
            let guess = if b.is_finite() {
                let mut o = [0.0; 3];
                g(&[0.31, 0.52, 0.77].map(|t| a + t * (b - a) + shift), &mut o);
                (b - a) * o.iter().map(|v| v.abs()).fold(f64::INFINITY, f64::min)
            } else {
                0.0
            };
            budget.floor.set(if guess.is_finite() { 1e-9 * guess } else { 0.0 });
            let (a0, b0) = (a, b);
            let (a, b) = (a + shift, b + shift);
            match quad::integrate_split(&mut g, a, b, &[], false, tol, budget) {
                Ok(v) if v.is_finite() => total += v,
                Ok(_) if b.is_infinite() => {
                    let far = a.max(1.0) * 1e9;
                    return Err(match crate::quad_tail::tail(&mut g, a.max(1.0), 1.0, budget) {
                        crate::quad_tail::Tail::Slow { p, steady: true } if p <= 1.0 + 1e-6 => Some((sign(&mut g, far), false)),
                        _ => None,
                    });
                }
                Err(Trouble::Diverges { at, .. }) => {
                    let w = if b.is_finite() { b - a } else { 1.0 };
                    let near = if at == a { a + 1e-6 * w } else { b - 1e-6 * w };
                    return Err(Some((sign(&mut g, near), at == a && a0 == 0.0)));
                }
                _ => return Err(None),
            }
            size += (b0.powi(self.n as i32) - a0.powi(self.n as i32)) / f64::from(self.n as i32);
        }
        Ok((total, size))
    }

    fn direction(&self, angle: f64, height: f64) -> [f64; 3] {
        let (s, c) = angle.sin_cos();
        if self.n == 2 {
            return [c, s, 0.0];
        }
        let w = (1.0 - height * height).max(0.0).sqrt();
        [w * c, w * s, height]
    }

    /// 値と、面積（体積）
    fn total(&self, f: &Integrand, budget: &Budget) -> Result<(f64, f64), Option<Blow>> {
        let inner = Tol { rel: 1e-11, panels: 400, ends: false };
        // 先に、特別でない向きをいくつか（領域に当たる向きが 5 つになるまで。中心が角にあると、当たる向きは少ない）。
        // 半分より多くで発散すれば、積分が発散する
        let mut blows = Vec::new();
        let mut met = 0;
        for k in 0..160 {
            let turn = (0.317 + 0.618_033_988_749_894_9 * f64::from(k)).fract();
            let u = self.direction(2.0 * PI * turn, 2.0 * (0.191 + 0.754_877_666_246_693 * f64::from(k)).fract() - 1.0);
            if self.sections(&u).iter().all(|s| s.1 <= s.0) {
                continue;
            }
            match self.along(&u, f, inner, budget) {
                Ok(_) => {}
                Err(Some(b)) => blows.push(b),
                Err(None) => return Err(None),
            }
            met += 1;
            if met == 5 {
                break;
            }
        }
        if !blows.is_empty() {
            let same = blows.iter().all(|b| b.0 == blows[0].0);
            let sure = blows.len() >= 3 && 2 * blows.len() > met;
            return Err(sure.then(|| (if same { blows[0].0 } else { 0 }, blows.iter().all(|b| b.1))));
        }
        // 半直線 1 本に手間がかかりすぎる（端の丸めで目標に届かない）なら、角度で重ねても終わらない
        if budget.left() < WORK[self.n - 2] - 5 * 60_000 {
            return Err(None);
        }
        let size = RefCell::new(0.0);
        // 角度で積分する。面積は、同じ点・同じ重みの代わりに、別に 1 回積分する
        let pass = |want: usize| -> f64 {
            let ray = |u: &[f64; 3]| -> f64 {
                match self.along(u, f, inner, budget) {
                    Ok(v) => if want == 0 { v.0 } else { v.1 },
                    Err(_) => f64::NAN,
                }
            };
            let round = |height: f64, tol: Tol| {
                let mut g = |ts: &[f64], out: &mut [f64]| {
                    for (o, &t) in out.iter_mut().zip(ts) {
                        *o = if budget.exhausted() { f64::NAN } else { ray(&self.direction(t, height)) };
                    }
                    budget.floor.set(0.0);
                };
                quad::integrate(&mut g, 0.1234, 0.1234 + 2.0 * PI, tol, budget)
            };
            if self.n == 2 {
                return round(0.0, Tol { rel: 1e-8, panels: 300, ends: false });
            }
            let mut g = |hs: &[f64], out: &mut [f64]| {
                for (o, &h) in out.iter_mut().zip(hs) {
                    *o = if budget.exhausted() { f64::NAN } else { round(h, Tol { rel: 1e-8, panels: 40, ends: false }) };
                }
            };
            quad::integrate(&mut g, -1.0, 1.0, Tol { rel: 1e-7, panels: 40, ends: true }, budget)
        };
        let v = pass(0);
        if self.reach.is_finite() {
            *size.borrow_mut() = pass(1);
        }
        let size = size.into_inner();
        if v.is_finite() && size.is_finite() && !budget.rough.get() && !budget.exhausted() { Ok((v, size)) } else { Err(None) }
    }
}

/// 領域の中で中身が限りなく大きくならなそうか（格子の点の |f| の最大と、そこから詰めた最大が、同じくらい）。領域が見つからなければ None
pub(crate) fn tame(progs: &[Program], n: usize, known: &[(Option<f64>, Option<f64>)], f: &Integrand) -> Option<bool> {
    let e = crate::region::extent(progs.to_vec(), n, known, Vec::new()).ok()??;
    peak(progs, n, &e.lo, &e.hi, f).map(|(_, coarse, top)| top.is_finite() && top <= 10.0 * coarse)
}

/// 領域の中で |f| のいちばん大きい（か、値が無い）点と、格子の点での最大、詰めた最大。格子で探し、幅を縮めながら詰める
fn peak(progs: &[Program], n: usize, lo: &[f64; 3], hi: &[f64; 3], f: &Integrand) -> Option<([f64; 3], f64, f64)> {
    let side = if n == 2 { 41 } else { 17 };
    let value = |ps: &[[f64; 3]]| -> Vec<f64> {
        let cols: Vec<Vec<f64>> = (0..n).map(|k| ps.iter().map(|p| p[k]).collect()).collect();
        let ins: Vec<&[f64]> = cols.iter().map(|c| c.as_slice()).collect();
        let mut out = vec![0.0; ps.len()];
        f(&ins, &mut out);
        let mut v = vec![num_complex::Complex64::default(); ps.len()];
        for p in progs {
            p.eval_batch(&ins, &mut v);
            for (o, v) in out.iter_mut().zip(&v) {
                if crate::eval::as_real(*v).is_nan() || v.re < 0.0 {
                    *o = -1.0;
                }
            }
        }
        out.iter().map(|v| if v.is_finite() { if *v == -1.0 { -1.0 } else { v.abs() } } else { f64::INFINITY }).collect()
    };
    let grid = |c: &[f64; 3], w: &[f64; 3], side: usize| -> Vec<[f64; 3]> {
        let count = side.pow(n as u32);
        (0..count).map(|i| std::array::from_fn(|k| if k < n { c[k] + w[k] * (2.0 * ((i / side.pow(k as u32)) % side) as f64 / (side - 1) as f64 - 1.0) } else { 0.0 })).collect()
    };
    let mut c: [f64; 3] = std::array::from_fn(|k| 0.5 * (lo[k] + hi[k]));
    let mut w: [f64; 3] = std::array::from_fn(|k| 0.5 * (hi[k] - lo[k]));
    let mut size = side;
    let (mut coarse, mut most) = (f64::NAN, 0.0);
    for _ in 0..60 {
        let ps = grid(&c, &w, size);
        let (at, top) = value(&ps).into_iter().enumerate().fold((None, -0.5), |b, (i, v)| if v > b.1 { (Some(i), v) } else { b });
        c = ps[at?];
        most = top;
        if coarse.is_nan() {
            coarse = top;
        }
        if top == f64::INFINITY {
            break;
        }
        let shrink = if size == side { 2.0 / (side - 1) as f64 } else { 0.5 };
        w = w.map(|x| x * shrink);
        size = 5;
    }
    // 0 や簡単な分数のすぐ近くなら、その数に
    let c = c.map(|x| {
        let r = (x * 5040.0).round() / 5040.0;
        if (x - r).abs() <= 1e-6 * (1.0 + x.abs()) { r } else { x }
    });
    Some((c, coarse, most))
}

/// 領域の上の f の積分。`area` は領域の面積（体積）を求める関数（切り口の見落としを調べる）
pub(crate) fn integrate(progs: &[Program], n: usize, known: &[(Option<f64>, Option<f64>)], f: &Integrand, area: &dyn Fn() -> Option<f64>) -> Rays {
    if !(2..=3).contains(&n) {
        return Rays::Unknown;
    }
    let ext = match crate::region::extent(progs.to_vec(), n, known, Vec::new()) {
        Ok(Some(e)) => Some(e),
        Ok(None) => return Rays::Unknown,
        // どこまでも続く領域
        Err(_) => None,
    };
    // 中身が 1 点で大きくなるならその点、縁や直線で大きくなるなら真ん中が先
    let mut centers: Vec<[f64; 3]> = Vec::new();
    if let Some(e) = &ext {
        let mid = std::array::from_fn(|k| if k < n { 0.5 * (e.lo[k] + e.hi[k]) } else { 0.0 });
        let top = peak(progs, n, &e.lo, &e.hi, f).map(|p| p.0);
        // 真ん中でも中身が普通の大きさなら、詰めた点は縁の上のことが多い
        let inner = top.is_some_and(|c| (0..n).all(|k| (c[k] - mid[k]).abs() <= 1e-6 * (e.hi[k] - e.lo[k])));
        let on_edge = !inner && progs.iter().any(|p| {
            let mut o = [num_complex::Complex64::default()];
            let c = top.unwrap_or(mid);
            let ins: Vec<&[f64]> = c[..n].iter().map(std::slice::from_ref).collect();
            p.eval_batch(&ins, &mut o);
            o[0].re.abs() <= 1e-6
        });
        if on_edge {
            centers.push(mid);
        }
        centers.extend(top);
        centers.push([0.0; 3]);
        centers.push(mid);
        let far = |c: &[f64; 3]| (0..n).any(|k| c[k] < e.lo[k] - 1e-9 || c[k] > e.hi[k] + 1e-9);
        centers.retain(|c| !far(c));
    }
    if ext.is_none() {
        centers.push([0.0; 3]);
    }
    let mut met: Vec<[f64; 3]> = Vec::new();
    centers.retain(|c| {
        let new = !met.contains(c);
        met.push(*c);
        new
    });
    let mut known_area = None;
    for c in centers {
        let reach = ext.as_ref().map_or(f64::INFINITY, |e| (0..n).map(|k| (e.hi[k] - c[k]).abs().max((c[k] - e.lo[k]).abs()).powi(2)).sum::<f64>().sqrt() * 1.0001);
        let star = Star { progs, n, c, reach };
        let budget = Budget::new(WORK[n - 2]);
        match star.total(f, &budget) {
            Ok((v, size)) => {
                if ext.is_some() {
                    let known = *known_area.get_or_insert_with(area);
                    if !known.is_some_and(|a| (a - size).abs() <= 1e-6 * a.abs()) {
                        continue;
                    }
                }
                return Rays::Value(v);
            }
            Err(Some((sign, center))) => return Rays::Diverges { sign, center: center.then_some(c), endless: ext.is_none() },
            Err(None) => {}
        }
    }
    Rays::Unknown
}
