//! 向き 1 つでの支持線と触れる所（数値）、向きを 1 周したときの角と辺、離れた 2 つの形のいちばん近い点（文書 30 の DF10）。

use super::body::{Round, Shape};
use crate::views::setmath::convex::P2;

pub type P = [f64; 2];

const TURN: f64 = std::f64::consts::TAU;

pub fn unit(t: f64) -> P {
    // 0・90・180・270 度ちょうどでは、丸めを残さない
    let clean = |v: f64| if v.abs() < 1e-15 { 0.0 } else { v };
    [clean(t.cos()), clean(t.sin())]
}

pub fn dot(a: P, b: P) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

fn far(a: P, b: P) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// 角を 0 以上 2π 未満に
pub fn wrap(t: f64) -> f64 {
    let t = t.rem_euclid(TURN);
    if t >= TURN - 1e-13 { 0.0 } else { t }
}

/// 支持線と触れる所: 向き u の左回りの直角 $u^\perp$ に沿って、`ends[0]` から `ends[1]` まで（同じなら点）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Touch {
    pub h: f64,
    pub ends: [P; 2],
    /// 端がそのまま限りなく続くか
    pub endless: [bool; 2],
}

impl Touch {
    pub fn is_point(&self) -> bool {
        self.ends[0] == self.ends[1] && self.endless == [false, false]
    }

    pub fn middle(&self) -> P {
        [0, 1].map(|k| 0.5 * (self.ends[0][k] + self.ends[1][k]))
    }
}

/// 形の大きさ（丸めを比べる目安）
pub fn size(s: &Shape) -> f64 {
    let at = |p: &P2| p[0].v.abs().max(p[1].v.abs());
    match s {
        Shape::Hull { blobs, .. } => blobs
            .iter()
            .map(|b| {
                at(&b.at)
                    + match &b.round {
                        Round::Point => 0.0,
                        Round::Disk(r) => r.v,
                        Round::Ellipse(m) => m[0].v.max(m[2].v).sqrt(),
                    }
            })
            .fold(0.0, f64::max),
        Shape::Cut(c) => {
            let around = (0..16).flat_map(|k| c.conics.iter().filter_map(move |q| q.touch(unit(TURN * (f64::from(k) + 0.5) / 16.0)))).map(|(p, _)| p[0].abs().max(p[1].abs()));
            let corners = c.corners.iter().map(at).fold(0.0, f64::max);
            if corners > 0.0 { corners } else { around.fold(f64::INFINITY, f64::min).min(1e6) }
        }
        Shape::Join(v) => v.iter().map(size).fold(0.0, f64::max),
        Shape::Sum(v) => v.iter().map(size).sum(),
    }
}

fn plain(p: &P2) -> P {
    [p[0].v, p[1].v]
}

/// 候補の点の中から、いちばん外にある所。`near` は h の丸めの分。丸い縁が角で終わる所では、縁の点と角が丸めの分の高さで並ぶことが
/// あるので、線の長さが $\sqrt{near}$ の程度（全体の 10 万分の 1）までなら点とみなす
fn outermost(v: impl Iterator<Item = P>, u: P, near: f64) -> Option<Touch> {
    let v: Vec<P> = v.collect();
    let t = widest(v.iter().copied(), u, near)?;
    if t.ends[0] != t.ends[1] && far(t.ends[0], t.ends[1]) <= 1e7 * near {
        let top = v.iter().copied().max_by(|p, q| dot(u, *p).total_cmp(&dot(u, *q)))?;
        return Some(Touch { ends: [top, top], ..t });
    }
    Some(t)
}

fn widest(v: impl Iterator<Item = P>, u: P, near: f64) -> Option<Touch> {
    let along = |p: P| u[0] * p[1] - u[1] * p[0];
    let mut best: Option<Touch> = None;
    for p in v {
        let h = dot(u, p);
        best = Some(match best {
            Some(b) if h < b.h - near => b,
            Some(b) if h <= b.h + near => {
                let ends = [if along(p) < along(b.ends[0]) { p } else { b.ends[0] }, if along(p) > along(b.ends[1]) { p } else { b.ends[1] }];
                Touch { h: b.h.max(h), ends, ..b }
            }
            _ => Touch { h, ends: [p, p], endless: [false, false] },
        });
    }
    best
}

/// 向き u（長さ 1）の支持線と触れる所。u の向きへ限りなく伸びるなら `None`
pub fn touch(s: &Shape, u: P) -> Option<Touch> {
    let near = 1e-12 * size(s).max(1e-300);
    let side = [-u[1], u[0]];
    match s {
        Shape::Hull { blobs, rays } => {
            let slope = |d: &P2| (dot(plain(d), u) / plain(d)[0].hypot(plain(d)[1]), dot(plain(d), side));
            if rays.iter().any(|d| slope(d).0 > 1e-12) {
                return None;
            }
            let points = blobs.iter().map(|b| {
                let at = plain(&b.at);
                match &b.round {
                    Round::Point => at,
                    Round::Disk(r) => [at[0] + r.v * u[0], at[1] + r.v * u[1]],
                    Round::Ellipse(m) => {
                        let to = [m[0].v * u[0] + m[1].v * u[1], m[1].v * u[0] + m[2].v * u[1]];
                        let s = dot(u, to).max(1e-300).sqrt();
                        [at[0] + to[0] / s, at[1] + to[1] / s]
                    }
                }
            });
            let mut t = outermost(points, u, near)?;
            for d in rays.iter().map(slope).filter(|d| d.0 >= -1e-12) {
                t.endless[usize::from(d.1 > 0.0)] = true;
            }
            Some(t)
        }
        Shape::Cut(c) => {
            if let Some(d) = &c.ray {
                let len = plain(d)[0].hypot(plain(d)[1]);
                let up = dot(plain(d), u) / len;
                if up > 1e-12 || up >= -1e-12 && c.sides.iter().any(|s| dot(plain(s), u) > 1e-12) {
                    return None;
                }
            }
            let arcs = c.conics.iter().enumerate().filter_map(|(k, q)| q.touch(u).filter(|(p, _)| c.holds(*p, Some(k))).map(|(p, _)| p));
            let mut t = outermost(c.corners.iter().map(plain).chain(arcs), u, near)?;
            if let Some(d) = c.ray.as_ref().map(plain).filter(|d| dot(*d, u).abs() <= 1e-12 * d[0].hypot(d[1])) {
                t.endless[usize::from(dot(d, side) > 0.0)] = true;
            }
            Some(t)
        }
        Shape::Join(v) => {
            let all = v.iter().map(|s| touch(s, u)).collect::<Option<Vec<_>>>()?;
            let top = all.iter().map(|t| t.h).fold(f64::NEG_INFINITY, f64::max);
            let on: Vec<&Touch> = all.iter().filter(|t| t.h >= top - near).collect();
            let mut t = outermost(on.iter().flat_map(|t| t.ends), u, near)?;
            t.endless = [0, 1].map(|k| on.iter().any(|t| t.endless[k]));
            Some(t)
        }
        Shape::Sum(v) => v.iter().map(|s| touch(s, u)).collect::<Option<Vec<_>>>()?.into_iter().reduce(|a, b| Touch {
            h: a.h + b.h,
            ends: [0, 1].map(|k| [0, 1].map(|c| a.ends[k][c] + b.ends[k][c])),
            endless: [0, 1].map(|k| a.endless[k] || b.endless[k]),
        }),
    }
}

/// 角（法線の向きが 1 つに決まらない点）と、法線の扇の始まりと終わりの角（終わりは始まりより大きい）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Corner {
    pub at: P,
    pub from: f64,
    pub to: f64,
}

/// 1 周したときの、辺の法線の角（小さい順）と角
#[derive(Debug, Clone, Default)]
pub struct Around {
    pub edges: Vec<f64>,
    pub corners: Vec<Corner>,
}

/// 角の候補の点
fn candidates(s: &Shape) -> Vec<P> {
    match s {
        Shape::Hull { blobs, .. } => blobs.iter().filter(|b| matches!(b.round, Round::Point)).map(|b| plain(&b.at)).collect(),
        Shape::Cut(c) => c.corners.iter().map(plain).collect(),
        Shape::Join(v) => v.iter().flat_map(candidates).collect(),
        // 和の角は、どちらでも角の所だけ
        Shape::Sum(v) => v.iter().map(candidates).reduce(|a, b| a.iter().flat_map(|p| b.iter().map(move |q| [p[0] + q[0], p[1] + q[1]])).collect()).unwrap_or_default(),
    }
}

/// 条件 `inside` が真の角 a と偽の角 b の間で、変わり目を挟む
fn edge_of(mut a: f64, mut b: f64, inside: &dyn Fn(f64) -> bool) -> f64 {
    for _ in 0..60 {
        let mid = 0.5 * (a + b);
        if inside(mid) { a = mid } else { b = mid }
    }
    0.5 * (a + b)
}

pub fn around(s: &Shape) -> Around {
    let mut out = Around::default();
    let mut edges: Vec<f64> = Vec::new();
    // 頂点の並びだけの凸多角形は、辺から直に
    if let Shape::Hull { blobs, rays } = s {
        let same = blobs.windows(2).all(|w| match (&w[0].round, &w[1].round) {
            (Round::Point, Round::Point) => true,
            (Round::Disk(r), Round::Disk(q)) => r.v == q.v,
            _ => false,
        });
        if same && rays.is_empty() && blobs.len() > 1 {
            let v: Vec<P> = blobs.iter().map(|b| plain(&b.at)).collect();
            let v: Vec<P> = fieldnum::plane::hull(&v).into_iter().map(|k| v[k]).collect();
            let n = v.len();
            let normal = |k: usize| {
                let (a, b) = (v[k % n], v[(k + 1) % n]);
                wrap((a[0] - b[0]).atan2(b[1] - a[1]))
            };
            edges = (0..n).map(normal).collect();
            if matches!(blobs[0].round, Round::Point) {
                for k in 0..n {
                    let (from, mut to) = (normal(k + n - 1), normal(k));
                    if to <= from {
                        to += TURN;
                    }
                    out.corners.push(Corner { at: v[k], from, to });
                }
            }
            edges.sort_by(f64::total_cmp);
            edges.dedup_by(|a, b| (*a - *b).abs() < 1e-12);
            out.edges = edges;
            return out;
        }
    }
    const STEPS: usize = 1440;
    let near = 1e-9 * size(s).max(1e-300);
    let step = TURN / STEPS as f64;
    let at = |k: usize| step * k as f64;
    let found: Vec<Option<Touch>> = (0..STEPS).map(|k| touch(s, unit(at(k)))).collect();
    for c in candidates(s) {
        let on = |t: f64| touch(s, unit(t)).is_some_and(|x| x.ends.iter().any(|e| far(*e, c) <= near));
        let hit: Vec<bool> = found.iter().map(|t| t.is_some_and(|x| x.ends.iter().any(|e| far(*e, c) <= near))).collect();
        let Some(start) = (0..STEPS).find(|&k| hit[k] && !hit[(k + STEPS - 1) % STEPS]) else {
            if hit.iter().all(|h| *h) {
                out.corners.push(Corner { at: c, from: 0.0, to: TURN });
            }
            continue;
        };
        let len = (0..STEPS).take_while(|j| hit[(start + j) % STEPS]).count();
        let from = edge_of(at(start), at(start) - step, &on);
        let to = edge_of(at(start + len - 1), at(start + len), &on);
        if to - from > 1e-6 {
            out.corners.push(Corner { at: c, from, to });
        }
    }
    // 辺の法線: 角の扇の端で、触れる所が線になる向き
    for c in &out.corners {
        edges.extend([c.from, c.to].map(wrap));
    }
    // 角の無い辺（円板どうしの共通接線など）: 隣の向きと触れる所が跳ぶ所
    for k in 0..STEPS {
        if let (Some(a), Some(b)) = (found[k], found[(k + 1) % STEPS]) {
            if far(a.ends[1], b.ends[0]) > 1e3 * near + 8.0 * step * size(s) {
                let (mut lo, mut hi) = (at(k), at(k + 1));
                let (mut p, mut q) = (a.ends[1], b.ends[0]);
                for _ in 0..60 {
                    let mid = 0.5 * (lo + hi);
                    let Some(t) = touch(s, unit(mid)) else { break };
                    if far(p, t.ends[0]) <= far(t.ends[1], q) { (lo, p) = (mid, t.ends[1]) } else { (hi, q) = (mid, t.ends[0]) }
                }
                if far(p, q) > 1e3 * near {
                    edges.push(wrap(0.5 * (lo + hi)));
                }
            }
        }
    }
    // 限りなく続く縁の法線
    let mut rays = Vec::new();
    collect_rays(s, &mut rays);
    edges.extend(rays.iter().flat_map(|d| [d[1].atan2(d[0]) + 0.25 * TURN, d[1].atan2(d[0]) - 0.25 * TURN]).map(wrap));
    edges.sort_by(f64::total_cmp);
    edges.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
    // 触れる所が本当に線になる向きだけ（丸めで外れた角は、近くの直角の向きに合わせる）
    out.edges = edges.into_iter().filter_map(|t| line_near(s, t)).collect();
    out
}

fn collect_rays(s: &Shape, out: &mut Vec<P>) {
    match s {
        Shape::Hull { rays, .. } => out.extend(rays.iter().map(plain)),
        Shape::Cut(c) => out.extend(c.ray.iter().map(plain)),
        Shape::Join(v) | Shape::Sum(v) => v.iter().for_each(|s| collect_rays(s, out)),
    }
}

impl Around {
    /// 縁の点を並べた細かい多角形（近似）から、もとの形の角と辺だけを残す: 扇の狭い角は丸い縁を刻んだもの、辺は両端が角のものだけ
    /// （平らに近い丸い縁を辺と言わない。丸い縁になめらかにつながる辺は、辺のコマが付かないだけ）
    pub fn plain(mut self) -> Around {
        self.corners.retain(|c| c.to - c.from > 0.03);
        let ends = |t: f64, side: fn(&Corner) -> f64| self.corners.iter().any(|c| (wrap(side(c) - t + 1.0) - 1.0).abs() < 1e-6);
        self.edges.retain(|t| ends(*t, |c| c.from) && ends(*t, |c| c.to));
        self
    }
}

/// 角 t のすぐ近くで、触れる所が線になる向き。t の両側の触れる点から、辺の法線を作り直す
fn line_near(s: &Shape, t: f64) -> Option<f64> {
    if touch(s, unit(t)).is_some_and(|x| !x.is_point()) {
        return Some(t);
    }
    const GAP: f64 = 1e-7;
    let (a, b) = (touch(s, unit(t - GAP))?, touch(s, unit(t + GAP))?);
    let (p, q) = (a.ends[1], b.ends[0]);
    if far(p, q) <= 1e-5 * size(s) {
        return None;
    }
    Some(wrap((p[0] - q[0]).atan2(q[1] - p[1])))
}

/// 辺の全体（丸めで片方の端だけになったときも、両側から）
pub fn whole(s: &Shape, t: f64, on_edge: bool) -> Option<Touch> {
    let x = touch(s, unit(t))?;
    if !on_edge || !x.is_point() {
        return Some(x);
    }
    const GAP: f64 = 1e-7;
    match (touch(s, unit(t - GAP)), touch(s, unit(t + GAP))) {
        (Some(a), Some(b)) => Some(Touch { ends: [a.ends[1], b.ends[0]], ..x }),
        _ => Some(x),
    }
}

// ---------------------------------------------------------------------------
// 離れた 2 つの形
// ---------------------------------------------------------------------------

/// 2 つの形の間
#[derive(Debug, Clone, PartialEq)]
pub enum Between {
    /// いちばん近い 2 点・a から b への向き・距離・組が 1 つに決まるか
    Apart { a: P, b: P, u: P, d: f64, single: bool },
    /// 触れている（距離 0。分ける直線は支持線）
    Touching { at: P, u: P },
    /// 重なる
    Overlap,
}

/// 向き u で測ったすき間 $-h_A(u)-h_B(-u)$ と、両側の触れる所
fn gap(a: &Shape, b: &Shape, t: f64) -> Option<(f64, Touch, Touch)> {
    let u = unit(t);
    let (x, y) = (touch(a, u)?, touch(b, [-u[0], -u[1]])?);
    Some((-x.h - y.h, x, y))
}

/// 分ける向きは、すき間がいちばん広い向き。すき間が正の向きの集まりは半円より狭く、そこですき間は山 1 つなので、粗く見てから細かくする
pub fn between(a: &Shape, b: &Shape) -> Between {
    const STEPS: usize = 1440;
    let step = TURN / STEPS as f64;
    let value = |t: f64| gap(a, b, t).map_or(f64::NEG_INFINITY, |g| g.0);
    let mut tries: Vec<f64> = (0..STEPS).map(|k| step * k as f64).collect();
    let special: Vec<f64> = around(a).edges.into_iter().chain(around(b).edges.into_iter().map(|t| wrap(t + 0.5 * TURN))).collect();
    tries.extend(&special);
    let Some(best) = tries.iter().copied().filter(|t| value(*t).is_finite()).max_by(|x, y| value(*x).total_cmp(&value(*y))) else { return Between::Overlap };
    // すき間の傾き (b の点 − a の点)·u⊥ の符号で挟む
    let slope = |t: f64| gap(a, b, t).map(|(_, x, y)| {
        let u = unit(t);
        let (p, q) = (x.middle(), y.middle());
        u[0] * (q[1] - p[1]) - u[1] * (q[0] - p[0])
    });
    let (mut lo, mut hi) = (best - step, best + step);
    for _ in 0..70 {
        let mid = 0.5 * (lo + hi);
        match slope(mid) {
            Some(s) if s > 0.0 => lo = mid,
            Some(_) => hi = mid,
            // 片方が伸びる向き: 見つけてある向きの側へ寄せる
            None if mid < best => lo = mid,
            None => hi = mid,
        }
    }
    let mut at = 0.5 * (lo + hi);
    if value(best) >= value(at) {
        at = best;
    }
    // 辺の法線のすぐ近くなら、ちょうどその向きに
    if let Some(t) = special.iter().copied().find(|t| (wrap(t - at + 0.5 * TURN) - 0.5 * TURN).abs() < 1e-9 || value(*t) >= value(at)) {
        at = t;
    }
    let scale = size(a).max(size(b)).max(1e-300);
    let Some((d, x, y)) = gap(a, b, at) else { return Between::Overlap };
    let u = unit(at);
    if d < -1e-9 * scale {
        return Between::Overlap;
    }
    // 触れる所が辺どうしなら、向かい合う部分の真ん中
    let along = |p: P| u[0] * p[1] - u[1] * p[0];
    let ends = |t: &Touch| {
        let (s, e) = (along(t.ends[0]), along(t.ends[1]));
        let v = (s.min(e), s.max(e));
        // endless は t の向き（b では逆向き）で付いているので、点の並びに合わせる
        let flip = s > e;
        (if t.endless[usize::from(flip)] { f64::NEG_INFINITY } else { v.0 }, if t.endless[usize::from(!flip)] { f64::INFINITY } else { v.1 })
    };
    // b の側は向きが逆なので、限りなく続く端も入れ替わる
    let back = Touch { ends: [y.ends[1], y.ends[0]], endless: [y.endless[1], y.endless[0]], ..y };
    let (p, q) = (ends(&x), ends(&back));
    let (lo, hi) = (p.0.max(q.0), p.1.min(q.1));
    let place = |s: f64, h: f64| [u[0] * h - u[1] * s, u[1] * h + u[0] * s];
    let (s, single) = if hi - lo > 1e-9 * scale {
        let s = match (lo.is_finite(), hi.is_finite()) {
            (true, true) => 0.5 * (lo + hi),
            (true, false) => lo,
            (false, true) => hi,
            _ => 0.0,
        };
        (Some(s), false)
    } else {
        (None, true)
    };
    let (p, q) = match s {
        Some(s) => (place(s, x.h), place(s, -y.h)),
        None if x.is_point() && y.is_point() => (x.ends[0], y.ends[0]),
        // 片方が点: もう片方の線へ下ろす
        None if x.is_point() => (x.ends[0], place(along(x.ends[0]), -y.h)),
        None if y.is_point() => (place(along(y.ends[0]), x.h), y.ends[0]),
        None => (place(0.5 * (lo + hi), x.h), place(0.5 * (lo + hi), -y.h)),
    };
    if d <= 1e-9 * scale {
        return Between::Touching { at: p, u };
    }
    // 点どうしなら、結ぶ向きのほうが正確
    let d = far(p, q);
    Between::Apart { a: p, b: q, u: [(q[0] - p[0]) / d, (q[1] - p[1]) / d], d, single }
}
