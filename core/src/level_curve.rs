//! 等式 1 つで書いた平面の曲線 {F = 0}（$\lvert\sin z\rvert = 1$・$\lvert z-1\rvert + \lvert z+1\rvert = 4$・$\lvert x\rvert + \lvert y\rvert = 1$）を、
//! 向きの付いた弧の列にする。不等式 G ≥ 0 があれば、その中の部分だけ。
//!
//! たどり方は F の**符号だけ**を使う（勾配は使わない。角のある曲線・自分と交わる曲線でも同じ道）:
//!
//! 1. 今いる点 p から半径 h の弧（進む向きの ±60°）の上で、F の符号が「右が正・左が負」に変わる所をちょうど 1 つ探して進む。
//!    曲がりが大きい・符号の変わり目が 1 つでないときは h を半分にする
//! 2. h がとても小さくなったら、p は**頂点**（角・交点）。p のまわりを 1 周見て、来た枝の隣の「F が負の部分」をはさむ、もう一方の枝へ続ける。
//!    だから、交点で輪がつながった曲線（$\lvert z^2-1\rvert = 1$ の 8 の字）は、F が負の部分ごとの輪に分かれる
//! 3. 始めの点に戻れば閉じた輪、不等式の外に出れば端のある弧、どこまでも遠くへ行けば「限りなく続く」
//!
//! 向きは、曲線が囲む側（遠くを含まない側）を左に見る向き。1 つの輪なら反時計回りで、等式の左辺と右辺を入れ替えても変わらない。
//!
//! 弧は、頂点の間ごとに、多項式の片 γ(t)（−1 ≤ t ≤ 1）の列にする（[`Seg`]）。弦に垂直な線の上で F = 0 を解いた点を通る、チェビシェフ点の補間で、
//! 係数の終わりの項が丸めの大きさになるまで弦を分ける。

use crate::eval::{as_real, Program};
use num_complex::Complex64 as C;
use std::f64::consts::PI;

/// F・G は (x, y) の 2 変数の Program
pub struct Level {
    pub f: Program,
    pub ineqs: Vec<Program>,
}

/// 多項式の片: γ(t) = Σ coef[k] t^k（−1 ≤ t ≤ 1）
#[derive(Clone, Debug)]
pub struct Seg {
    pub coef: Vec<C>,
}

/// 1 本の弧か輪
#[derive(Clone, Debug)]
pub struct Path {
    pub segs: Vec<Seg>,
    pub closed: bool,
    /// 囲む向きの付いた面積（閉じた輪だけ。反時計回りなら正）
    pub area: f64,
    pub from: C,
    pub to: C,
}

/// 曲線が 1 本の道にならない理由
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Why {
    /// 見つからない（空か、両辺の差が符号を変えない）
    Empty,
    /// どこまでも遠くへ続く
    Unbounded,
    /// 輪が限りなく多い
    Endless,
    /// 輪が多すぎる
    Many,
    /// 値の無い所の縁などで途切れる
    Broken,
}

/// 格子の分割数・箱を広げる回数・輪の数の上限
const GRID: usize = 128;
const GROW: usize = 14;
const MAX_PATHS: usize = 200;
/// 輪が増え続けた回数がこれに届いたら「限りなく多い」
const ENDLESS: usize = 4;
/// 1 本の道の歩数の上限
const MAX_STEPS: usize = 20_000;
/// 片の次数
const DEGREE: usize = 16;

fn unit(a: f64) -> C {
    C::new(a.cos(), a.sin())
}

/// 角を (−π, π] に
fn wrap(a: f64) -> f64 {
    let mut a = a % (2.0 * PI);
    if a > PI {
        a -= 2.0 * PI;
    } else if a <= -PI {
        a += 2.0 * PI;
    }
    a
}

impl Path {
    /// 逆向きの道
    pub fn reversed(mut self) -> Path {
        self.segs.reverse();
        for s in &mut self.segs {
            s.coef.iter_mut().skip(1).step_by(2).for_each(|c| *c = -*c);
        }
        std::mem::swap(&mut self.from, &mut self.to);
        self.area = -self.area;
        self
    }
}

impl Seg {
    pub fn at(&self, t: f64) -> C {
        self.coef.iter().rev().fold(C::new(0.0, 0.0), |s, c| s * t + c)
    }
    pub fn slope(&self, t: f64) -> C {
        self.coef.iter().enumerate().skip(1).rev().fold(C::new(0.0, 0.0), |s, (k, c)| s * t + c * k as f64)
    }
}

/// たどった道（折れ線と、頂点の番号）
struct Walk {
    pts: Vec<C>,
    vertices: Vec<usize>,
    closed: bool,
}

enum Stop {
    Closed,
    /// 不等式の縁
    Edge,
    Far,
    Broken,
}

struct Tracer<'a> {
    level: &'a Level,
    /// F の符号（囲む側を負にそろえるとき −1）
    sign: f64,
    /// 長さの目安
    scale: f64,
    /// F の大きさの目安（曲線から `scale` の 1/10 ほど離れた所の値。丸めの誤差の見積もりに使う）
    size: f64,
}

impl<'a> Tracer<'a> {
    fn new(level: &'a Level, sign: f64, scale: f64, seed: C) -> Tracer<'a> {
        let ring: Vec<C> = (0..8).map(|k| seed + 0.1 * scale * unit(PI * (k as f64 + 0.3) / 4.0)).collect();
        let size = run(&level.f, &ring).into_iter().filter(|v| v.is_finite()).fold(1e-300f64, |m, v| m.max(v.abs()));
        Tracer { level, sign, scale, size }
    }

    fn many(&self, ps: &[C]) -> Vec<f64> {
        run(&self.level.f, ps).into_iter().map(|v| v * self.sign).collect()
    }
    fn one(&self, p: C) -> f64 {
        self.many(&[p])[0]
    }
    fn inside(&self, p: C) -> bool {
        self.level.ineqs.iter().all(|g| run(g, &[p])[0] >= 0.0)
    }

    /// 弧 c + r·e^{iθ} の上の、a から b までの符号の変わり目を詰める（`None` は極）
    fn root_on_arc(&self, c: C, r: f64, a: (f64, f64), b: (f64, f64)) -> Option<f64> {
        root(|t| self.one(c + r * unit(t)), a, b)
    }

    /// p から向き `dir` へ、半径 h の点。±60° の中に「右が正・左が負」の変わり目がちょうど 1 つのときだけ
    fn ahead(&self, p: C, dir: f64, h: f64) -> Option<f64> {
        const N: usize = 12;
        const W: f64 = PI / 3.0;
        // 等分点のちょうど上（まっすぐな線の F = 0）に乗らないよう、少しずらす
        let ts: Vec<f64> = (0..=N).map(|k| dir - W + 2.0 * W * (k as f64 + 0.137) / (N as f64 + 0.3)).collect();
        let vs = self.many(&ts.iter().map(|&t| p + h * unit(t)).collect::<Vec<_>>());
        if vs.iter().any(|v| v.is_nan()) {
            return None;
        }
        let mut hit = None;
        for k in 0..N {
            if (vs[k] < 0.0) != (vs[k + 1] < 0.0) {
                if hit.is_some() || vs[k] < 0.0 {
                    return None;
                }
                hit = Some(k);
            }
        }
        let k = hit?;
        self.root_on_arc(p, h, (ts[k], vs[k]), (ts[k + 1], vs[k + 1]))
    }

    /// 角の点 c（近似）を、前後の枝の直線の交わりで詰める
    fn corner(&self, c: C, dir: f64) -> Option<C> {
        let r = 1e-7 * self.scale;
        let (near, far) = (self.turn(c, dir, r)?, self.turn(c, dir, 2.0 * r)?);
        let line = |a: f64, b: f64| {
            let p = c + r * unit(a);
            (p, c + 2.0 * r * unit(b) - p)
        };
        let ((p, u), (q, v)) = (line(near.0, far.0), line(near.1, far.1));
        let cross = |a: C, b: C| (a.conj() * b).im;
        let det = cross(u, v);
        if det.abs() < 1e-3 * u.norm() * v.norm() {
            return None;
        }
        let x = p + u * (cross(q - p, v) / det);
        ((x - c).norm() < 1e-9 * self.scale).then_some(x)
    }

    /// 頂点 c に、向き `dir` で着いたとき、c から見た来た枝の向きと、F が負の部分をはさむもう一方の枝の向き
    fn turn(&self, c: C, dir: f64, r: f64) -> Option<(f64, f64)> {
        let back = dir + PI;
        // 来た枝のまわりは細かく（尖った所）、残りは等分
        let mut ts: Vec<f64> = (0..360).map(|k| back - PI + 2.0 * PI * (k as f64 + 0.37) / 360.0).collect();
        for k in 0..90 {
            let d = 1e-9 * 10f64.powf(k as f64 / 10.0);
            if d < 0.02 {
                ts.push(back - d);
                ts.push(back + d);
            }
        }
        ts.sort_by(f64::total_cmp);
        let vs = self.many(&ts.iter().map(|&t| c + r * unit(t)).collect::<Vec<_>>());
        let n = ts.len();
        // 角の増える向きに見て、(負 → 正) が来た枝の側、(正 → 負) が出て行く枝
        let change = |k: usize| -> Option<bool> {
            let (a, b) = (vs[k], vs[(k + 1) % n]);
            (!a.is_nan() && !b.is_nan() && (a < 0.0) != (b < 0.0)).then_some(a < 0.0)
        };
        let at = |k: usize| -> Option<f64> {
            let (a, mut b) = (ts[k], ts[(k + 1) % n]);
            if b < a {
                b += 2.0 * PI;
            }
            self.root_on_arc(c, r, (a, vs[k]), (b, vs[(k + 1) % n]))
        };
        let came = (0..n).filter(|&k| change(k) == Some(true)).min_by(|&a, &b| wrap(ts[a] - back).abs().total_cmp(&wrap(ts[b] - back).abs()))?;
        let from = at(came)?;
        if wrap(from - back).abs() > 0.8 {
            return None;
        }
        for j in 1..n {
            let k = (came + n - j) % n;
            if vs[k].is_nan() {
                return None;
            }
            if change(k) == Some(false) {
                return at(k).map(|to| (from, to));
            }
        }
        None
    }

    /// 尖った所（前後の枝が同じ向きに重なる）の先: 2 本の枝の真ん中から、向き `dir` へ、F の符号の変わる所まで
    fn cusp(&self, p: C, dir: f64) -> Option<C> {
        let side = C::new(0.0, 1.0) * unit(dir);
        // もう一方の枝は、右か左のどちらか近いほう。間（くさびの中）の符号と、幅を測る
        let mut found = None;
        for k in 0..60 {
            let d = 1e-14 * self.scale * 10f64.powf(k as f64 / 6.0);
            for s in [1.0, -1.0] {
                let (a, b) = (self.one(p + side * (s * d)), self.one(p + side * (s * d * 1.6)));
                if found.is_none() && a * b < 0.0 {
                    let across = root(|t| self.one(p + side * (s * t)), (d, a), (1.6 * d, b));
                    found = across.map(|t| (s * t, a));
                }
            }
        }
        let (width, inner) = found?;
        let within = |v: f64| (v < 0.0) == (inner < 0.0);
        let mut m = p + side * (0.5 * width);
        let mut half = 0.5 * width.abs();
        let mut tip = None;
        // くさびの真ん中を進む: 前の壁までの半分だけ進み、左右の壁の真ん中に寄り直す（向き dir が軸から少しずれていても先に着く）
        for _ in 0..80 {
            if !within(self.one(m)) {
                break;
            }
            let ahead = |t: f64| self.one(m + unit(dir) * t);
            let mut hi = half;
            while within(ahead(hi)) {
                hi *= 2.0;
                if hi > 1e-4 * self.scale {
                    return None;
                }
            }
            let Some(t) = root(ahead, (0.0, ahead(0.0)), (hi, ahead(hi))) else { break };
            tip = Some(m + unit(dir) * t);
            if t < 1e-13 * self.scale {
                break;
            }
            let next = m + unit(dir) * (0.5 * t);
            let wall = |s: f64| {
                let f = |d: f64| self.one(next + side * (s * d));
                let (a, b) = (f(0.0), f(2.0 * half));
                (within(a) && !within(b)).then(|| root(f, (0.0, a), (2.0 * half, b))).flatten()
            };
            let (Some(l), Some(r)) = (wall(1.0), wall(-1.0)) else { break };
            m = next + side * (0.5 * (l - r));
            half = 0.5 * (l + r);
        }
        tip
    }

    /// 交点（勾配が 0 で F = 0 の点）なら、ニュートン法で詰める。角（勾配が決まらない）なら None
    fn crossing(&self, c: C) -> Option<C> {
        let h = 1e-3 * self.scale;
        // 4 次の精度の差分の、勾配とヘッセ行列
        let mut p = c;
        for _ in 0..6 {
            let e = [C::new(h, 0.0), C::new(0.0, h)];
            let mut ps = vec![p];
            for d in e {
                ps.extend([p + 2.0 * d, p + d, p - d, p - 2.0 * d]);
            }
            ps.extend([p + e[0] + e[1], p + e[0] - e[1], p - e[0] + e[1], p - e[0] - e[1]]);
            let v = self.many(&ps);
            if v.iter().any(|v| !v.is_finite()) {
                return None;
            }
            let g = |o: usize| (-v[o] + 8.0 * v[o + 1] - 8.0 * v[o + 2] + v[o + 3]) / (12.0 * h);
            let s = |o: usize| (v[o + 1] + v[o + 2] - 2.0 * v[0]) / (h * h);
            let (gx, gy, a, d) = (g(1), g(5), s(1), s(5));
            let b = (v[9] - v[10] - v[11] + v[12]) / (4.0 * h * h);
            let det = a * d - b * b;
            if det.abs() < 1e-12 * (a * a + d * d + b * b) || !det.is_finite() {
                return None;
            }
            let step = C::new((d * gx - b * gy) / det, (a * gy - b * gx) / det);
            p -= step;
            if (p - c).norm() > 1e-5 * self.scale {
                return None;
            }
            if step.norm() < 1e-12 * self.scale {
                return (self.one(p).abs() <= 1e-12 * self.size).then_some(p);
            }
        }
        None
    }

    /// 点 p（曲線の上）から、向き `dir` へたどる
    fn walk(&self, start: C, dir0: f64, h0: f64) -> (Walk, Stop) {
        let mut w = Walk { pts: vec![start], vertices: Vec::new(), closed: false };
        let (mut p, mut dir, mut h) = (start, dir0, h0);
        let tiny = 1e-11 * self.scale;
        // 交点を探した所（同じ所で何度も探さない）
        let mut looked = false;
        let bounded = !self.level.ineqs.is_empty();
        for step in 0..MAX_STEPS {
            // 始めの点に戻ったか
            let d = start - p;
            if step >= 3 && d.norm() <= 1.2 * h && wrap(d.arg() - dir).abs() < 0.6 && wrap(dir0 - dir).abs() < 0.8 {
                w.pts.push(start);
                w.closed = true;
                return (w, Stop::Closed);
            }
            let next = self.ahead(p, dir, h).filter(|a| wrap(a - dir).abs() < 0.25).and_then(|a| {
                // 途中の点も同じ道の上か（隣の曲線へ飛び移らない）
                self.ahead(p, dir, 0.5 * h).filter(|m| wrap(m - a).abs() < 0.2)?;
                // 着いた先からも同じ向きに続くか（角をほんの少し曲がった所に着くと、角を見失う）
                let m = self.ahead(p + h * unit(a), a, 0.5 * h).filter(|m| wrap(m - a).abs() < 0.25)?;
                Some((a, m))
            });
            let Some((a, m)) = next else {
                h *= 0.5;
                // 交点: 近くでは F が 2 次で小さく、丸めで符号が乱れるので、手前（10⁻⁶）で詰め、近すぎる点は捨てる
                let cross = if h < 1e-6 * self.scale && !looked {
                    looked = true;
                    self.crossing(p)
                } else {
                    None
                };
                if h > tiny && cross.is_none() {
                    continue;
                }
                let (c, r, out);
                if let Some(x) = cross {
                    (c, r) = (x, 1e-4 * self.scale);
                    while w.pts.len() > 1 && (w.pts[w.pts.len() - 1] - c).norm() < r && w.vertices.last() != Some(&(w.pts.len() - 1)) {
                        w.pts.pop();
                    }
                    let Some(t) = self.turn(c, (c - w.pts[w.pts.len() - 1]).arg(), r) else { return (w, Stop::Broken) };
                    out = t.1;
                    w.pts.push(c);
                } else {
                    // 角: 前後の枝の、2 点ずつを通る線の交わり
                    r = 1e-6 * self.scale;
                    let Some(t) = self.turn(p, dir, r) else { return (w, Stop::Broken) };
                    c = self.corner(p, dir).unwrap_or(p);
                    out = self.turn(c, dir, r).map_or(t.1, |t| t.1);
                    let last = w.pts.len() - 1;
                    if last == 0 {
                        return (w, Stop::Broken);
                    }
                    w.pts[last] = c;
                    if wrap(out - dir - PI).abs() < 0.1 {
                        if let Some(tip) = self.cusp(p, dir) {
                            w.pts.push(tip);
                            w.vertices.push(last + 1);
                            // 先から折り返して、もう一方の枝へ（枝の上の点は turn が決める）
                            w.pts.push(p + unit(out) * r);
                            let q = p + unit(out) * r;
                            p = q;
                            dir = out;
                            h = r;
                            looked = false;
                            continue;
                        }
                    }
                }
                looked = false;
                w.vertices.push(w.pts.len() - 1);
                let q = c + r * unit(out);
                if bounded && !self.inside(q) {
                    return (w, Stop::Edge);
                }
                w.pts.push(q);
                p = q;
                dir = out;
                h = r;
                continue;
            };
            let q = p + h * unit(a);
            if bounded && !self.inside(q) {
                // 縁を、曲線の上の点のまま二分法で詰める
                let (mut lo, mut hi) = (0.0, h);
                let mut end = p;
                for _ in 0..60 {
                    let m = 0.5 * (lo + hi);
                    if m <= lo || m >= hi {
                        break;
                    }
                    let Some(b) = self.ahead(p, dir, m) else { break };
                    let c = p + m * unit(b);
                    if self.inside(c) {
                        lo = m;
                        end = c;
                    } else {
                        hi = m;
                    }
                }
                if (end - p).norm() > tiny {
                    w.pts.push(end);
                }
                return (w, Stop::Edge);
            }
            let bend = wrap(a - dir).abs();
            // 着いた点の接線の向き（弦の向き a は接線より κh/2 手前、その先の弦 m は κh/4 先）
            dir = m - wrap(m - a) / 3.0;
            p = q;
            w.pts.push(p);
            looked = false;
            if bend < 0.08 {
                h *= 1.6;
            }
            if p.norm() > 1e7 * (1.0 + self.scale) || !p.norm().is_finite() {
                return (w, Stop::Far);
            }
        }
        (w, Stop::Broken)
    }

    /// 点 p での曲線の向き（右が正・左が負）
    fn heading(&self, p: C) -> Option<(f64, f64)> {
        let mut r = 1e-3 * self.scale;
        while r > 1e-9 * self.scale {
            let ts: Vec<f64> = (0..48).map(|k| 2.0 * PI * (k as f64 + 0.37) / 48.0).collect();
            let vs = self.many(&ts.iter().map(|&t| p + r * unit(t)).collect::<Vec<_>>());
            let falls: Vec<usize> = (0..48).filter(|&k| vs[k] > 0.0 && vs[(k + 1) % 48] < 0.0).collect();
            let rises = (0..48).filter(|&k| vs[k] < 0.0 && vs[(k + 1) % 48] > 0.0).count();
            if let ([k], 1) = (falls.as_slice(), rises) {
                let a = 0.5 * (ts[*k] + if *k == 47 { ts[0] + 2.0 * PI } else { ts[k + 1] });
                // 接線の向き（弦の向き d₁・d₂ は、半径 r・r/2 で κr/2・κr/4 だけ先）
                if let (Some(d1), Some(d2)) = (self.ahead(p, a, r), self.ahead(p, a, 0.5 * r)) {
                    if wrap(d1 - d2).abs() < 0.1 {
                        return Some((d2 - wrap(d1 - d2), r));
                    }
                }
            }
            r *= 0.25;
        }
        None
    }

    /// 種の点から、弧か輪を 1 本（両側へたどる）
    fn path(&self, seed: C) -> Result<Option<Walk>, Why> {
        let Some((dir, h)) = self.heading(seed) else { return Ok(None) };
        let (w, stop) = self.walk(seed, dir, h);
        match stop {
            Stop::Closed => return Ok(Some(w)),
            Stop::Far => return Err(Why::Unbounded),
            Stop::Broken => return Err(Why::Broken),
            Stop::Edge => {}
        }
        // 端がある: 逆向きにもたどってつなぐ（符号を逆にすると、逆向きの曲線になる）
        let rev = Tracer { level: self.level, sign: -self.sign, ..*self };
        let Some((dir, h)) = rev.heading(seed) else { return Ok(None) };
        let (b, stop) = rev.walk(seed, dir, h);
        match stop {
            Stop::Far => return Err(Why::Unbounded),
            Stop::Broken => return Err(Why::Broken),
            Stop::Closed | Stop::Edge => {}
        }
        let nb = b.pts.len() - 1;
        let mut pts: Vec<C> = b.pts.into_iter().rev().collect();
        let mut vertices: Vec<usize> = b.vertices.iter().rev().map(|v| nb - v).collect();
        pts.pop();
        vertices.extend(w.vertices.iter().map(|v| v + nb));
        pts.extend(w.pts);
        Ok(Some(Walk { pts, vertices, closed: false }))
    }

    /// 弦 a → b の片（`mid` は弦の割合 s での、弦からのずれの見積もり）。うまく当てはまらなければ None
    fn fit(&self, pts: &[C]) -> Option<Seg> {
        let (a, b) = (pts[0], pts[pts.len() - 1]);
        let chord = b - a;
        let len = chord.norm();
        if len <= 0.0 {
            return None;
        }
        let e = chord / len;
        // 弦の座標での折れ線（縦が割合、横がずれ）。弦の向きに単調で、傾きが小さいこと
        let local: Vec<(f64, f64)> = pts.iter().map(|p| (p - a) / e).map(|z| (z.re / len, z.im / len)).collect();
        for q in local.windows(2) {
            let (ds, dh) = (q[1].0 - q[0].0, q[1].1 - q[0].1);
            if ds <= 0.0 || dh.abs() > 0.7 * ds {
                return None;
            }
        }
        let guess = |s: f64| {
            let k = local.partition_point(|q| q.0 <= s).clamp(1, local.len() - 1);
            let (p, q) = (local[k - 1], local[k]);
            let gap = q.0 - p.0;
            (p.1 + (q.1 - p.1) * ((s - p.0) / gap).clamp(0.0, 1.0), gap)
        };
        let n = DEGREE;
        let node = |j: usize| -(PI * j as f64 / n as f64).cos();
        let place = |s: f64, h: f64| a + e * C::new(s * len, h * len);
        let mut hs = vec![0.0; n + 1];
        // F の丸めの誤差が動かす、点の位置（交点の近くでは F の傾きが小さいので大きい）
        let mut blur = 0.0f64;
        for (j, slot) in hs.iter_mut().enumerate().take(n).skip(1) {
            let s = 0.5 * (node(j) + 1.0);
            let (g, gap) = guess(s);
            let f = |h: f64| self.one(place(s, h));
            // 見積もりのまわりを広げながら、符号の変わる所をはさむ（左 = +h が負）
            let mut w = (0.02 * gap).max(1e-15);
            let mut found = None;
            for _ in 0..60 {
                if w > 0.3 * gap.max(1e-12) {
                    break;
                }
                let (lo, hi) = (f(g - w), f(g + w));
                if lo > 0.0 && hi < 0.0 {
                    found = Some(((g - w, lo), (g + w, hi)));
                    break;
                }
                if lo.is_nan() || hi.is_nan() {
                    return None;
                }
                if lo == 0.0 || hi == 0.0 {
                    let h = if lo == 0.0 { g - w } else { g + w };
                    found = Some(((h, 0.0), (h, 0.0)));
                    break;
                }
                w *= 2.0;
            }
            let (l, r) = found?;
            if r.0 > l.0 {
                blur = blur.max(32.0 * f64::EPSILON * self.size * (r.0 - l.0) / (l.1 - r.1).abs());
            }
            *slot = if l.0 == r.0 { l.0 } else { root(f, l, r)? };
        }
        // ずれ h の、チェビシェフ級数 → べきの係数
        let mut cheb = vec![0.0; n + 1];
        for (k, c) in cheb.iter_mut().enumerate() {
            let mut sum = 0.0;
            for (j, h) in hs.iter().enumerate() {
                let edge = if j == 0 || j == n { 0.5 } else { 1.0 };
                sum += edge * h * (PI * k as f64 * (n - j) as f64 / n as f64).cos();
            }
            *c = sum * 2.0 / n as f64 * if k == 0 || k == n { 0.5 } else { 1.0 };
        }
        let noise = 4e-15 + 1e-14 * self.scale.min(1e6 * len) / len * 0.01 + blur.min(1e-9);
        if cheb[n - 2..].iter().any(|c| c.abs() > noise) {
            return None;
        }
        // 丸めだけの高い次数は落とす
        while cheb.len() > 2 && cheb.last().is_some_and(|c| c.abs() <= 3e-16) {
            cheb.pop();
        }
        let mut power = vec![0.0; n + 1];
        let (mut t0, mut t1) = (vec![0.0; n + 2], vec![0.0; n + 2]);
        t0[0] = 1.0;
        t1[1] = 1.0;
        for (k, c) in cheb.iter().enumerate() {
            for (p, t) in power.iter_mut().zip(&t0) {
                *p += c * t;
            }
            if k + 1 == cheb.len() {
                break;
            }
            let mut t2 = vec![0.0; n + 2];
            for i in 0..n + 1 {
                t2[i + 1] += 2.0 * t1[i];
            }
            for (x, y) in t2.iter_mut().zip(&t0) {
                *x -= y;
            }
            t0 = std::mem::replace(&mut t1, t2);
        }
        while power.len() > 2 && power.last() == Some(&0.0) {
            power.pop();
        }
        let mut coef: Vec<C> = power.iter().map(|&h| e * C::new(0.0, h * len)).collect();
        coef[0] += 0.5 * (a + b);
        coef[1] += 0.5 * chord;
        Some(Seg { coef })
    }

    /// 頂点の間の折れ線を、片の列に
    fn segments(&self, pts: &[C], out: &mut Vec<Seg>) {
        // なめらかな弧を、当てはまるまで真ん中（長さ）で分ける
        let mut todo: Vec<Vec<C>> = vec![pts.to_vec()];
        while let Some(part) = todo.pop() {
            if part.len() < 2 {
                continue;
            }
            if let Some(s) = self.fit(&part) {
                out.push(s);
                continue;
            }
            let len: f64 = part.windows(2).map(|w| (w[1] - w[0]).norm()).sum();
            if part.len() == 2 {
                let (a, b) = (part[0], part[1]);
                let half = 0.5 * len;
                // 折れ線の 1 区間の中: 曲線の上の点を足す。足せない・短すぎるなら弦のまま
                let mid = (half > 1e-10 * self.scale).then(|| self.ahead(a, (b - a).arg(), half)).flatten().map(|t| a + half * unit(t));
                match mid {
                    Some(m) if (m - b).norm() < 0.9 * len => {
                        todo.push(vec![m, b]);
                        todo.push(vec![a, m]);
                    }
                    _ => out.push(Seg { coef: vec![0.5 * (a + b), 0.5 * (b - a)] }),
                }
                continue;
            }
            let (mut acc, mut k) = (0.0, 0);
            while k + 2 < part.len() && (acc < 0.5 * len || k == 0) {
                acc += (part[k + 1] - part[k]).norm();
                k += 1;
            }
            todo.push(part[k..].to_vec());
            todo.push(part[..=k].to_vec());
        }
    }

    fn finish(&self, w: &Walk) -> Path {
        let mut segs = Vec::new();
        let mut from = 0;
        for &v in w.vertices.iter().chain(std::iter::once(&(w.pts.len() - 1))) {
            if v > from {
                self.segments(&w.pts[from..=v], &mut segs);
                from = v;
            }
        }
        let o = w.pts[0];
        let area = if w.closed { w.pts.windows(2).map(|q| 0.5 * ((q[0] - o).conj() * (q[1] - o)).im).sum() } else { 0.0 };
        Path { segs, closed: w.closed, area, from: o, to: w.pts[w.pts.len() - 1] }
    }
}

fn run(prog: &Program, ps: &[C]) -> Vec<f64> {
    let xs: Vec<f64> = ps.iter().map(|p| p.re).collect();
    let ys: Vec<f64> = ps.iter().map(|p| p.im).collect();
    let mut out = vec![C::new(0.0, 0.0); ps.len()];
    prog.eval_batch(&[&xs, &ys], &mut out);
    out.iter().map(|v| as_real(*v)).collect()
}

/// 符号の違う 2 点の間の根（イリノイ法。値が 0 に近づかない = 極なら None）
fn root(f: impl Fn(f64) -> f64, a: (f64, f64), b: (f64, f64)) -> Option<f64> {
    let ((mut x0, mut y0), (mut x1, mut y1)) = (a, b);
    if y0 == 0.0 {
        return Some(x0);
    }
    if y1 == 0.0 {
        return Some(x1);
    }
    let size = y0.abs().max(y1.abs());
    let mut side = 0;
    let (mut x, mut y) = (0.5 * (x0 + x1), f64::INFINITY);
    for k in 0..120 {
        x = if k % 8 == 7 || !y0.is_finite() || !y1.is_finite() { 0.5 * (x0 + x1) } else { (x0 * y1 - x1 * y0) / (y1 - y0) };
        if !(x > x0.min(x1) && x < x0.max(x1)) {
            x = 0.5 * (x0 + x1);
        }
        y = f(x);
        if y.is_nan() {
            return None;
        }
        if y == 0.0 || (x1 - x0).abs() <= 2.0 * f64::EPSILON * x.abs().max(1e-300) {
            break;
        }
        if (y < 0.0) == (y0 < 0.0) {
            (x0, y0) = (x, y);
            if side == -1 {
                y1 *= 0.5;
            }
            side = -1;
        } else {
            (x1, y1) = (x, y);
            if side == 1 {
                y0 *= 0.5;
            }
            side = 1;
        }
    }
    (y.abs() <= 1e-6 * size || size < 1e-12).then_some(x)
}

/// 種の点が、もうたどった道の上か
fn on_walk(w: &Walk, p: C) -> bool {
    w.pts.windows(2).any(|q| {
        let d = q[1] - q[0];
        let n = d.norm();
        if n == 0.0 {
            return false;
        }
        let z = (p - q[0]) / d;
        z.re >= -0.01 && z.re <= 1.01 && z.im.abs() <= 0.06
    })
}

/// 曲線（不等式で切る前）が、遠くを含まない側を持つか（遠くの F の符号がどこも同じ）。直線・双曲線なら偽
pub fn encloses(level: &Level) -> bool {
    let far = run(&level.f, &far_ring(2f64.powi(GROW as i32)));
    !(far.iter().any(|v| *v < 0.0) && far.iter().any(|v| *v > 0.0))
}

fn far_ring(r: f64) -> Vec<C> {
    (0..512).map(|k| r * unit(2.0 * PI * (k as f64 + 0.31) / 512.0)).collect()
}

/// [`trace`] と同じで、向きは F が負の側を左に見るまま（向きを自分で決める呼び出し用）
pub fn trace_raw(level: &Level) -> Result<Vec<Path>, Why> {
    trace_signed(level, 1.0).map(|r| r.0)
}

/// 曲線 {F = 0, G ≥ 0} の全部の弧と輪。向きは、囲む側を左に見る向き
pub fn trace(level: &Level) -> Result<Vec<Path>, Why> {
    let (paths, flip) = trace_signed(level, 1.0)?;
    if flip {
        return trace_signed(level, -1.0).map(|r| r.0);
    }
    Ok(paths)
}

/// 返すのは、道の列と、向きが逆か（囲む側が正だったか）
fn trace_signed(level: &Level, sign: f64) -> Result<(Vec<Path>, bool), Why> {
    let allowed = |ps: &[C]| -> Vec<bool> {
        let mut ok = vec![true; ps.len()];
        for g in &level.ineqs {
            for (o, v) in ok.iter_mut().zip(run(g, ps)) {
                *o = *o && v >= 0.0;
            }
        }
        ok
    };
    // 不等式の範囲が限りなく広がるか
    let wide = (8..=GROW).any(|k| allowed(&far_ring(2f64.powi(k as i32))).iter().any(|&o| o));
    let mut walks: Vec<Walk> = Vec::new();
    let mut scale = 0.0;
    let mut streak = 0;
    for k in 0..=GROW {
        let half = 2f64.powi(k as i32 + 1);
        let seeds = seeds(level, half, &allowed);
        let before = walks.len();
        for s in seeds {
            if walks.iter().any(|w| on_walk(w, s)) {
                continue;
            }
            if scale == 0.0 {
                scale = half;
            }
            let t = Tracer::new(level, sign, scale, s);
            if let Some(w) = t.path(s)? {
                walks.push(w);
            }
            if walks.len() > MAX_PATHS {
                return Err(if wide { Why::Endless } else { Why::Many });
            }
        }
        // 箱を広げるたびに新しい輪が出続ける
        streak = if walks.len() > before && before > 0 { streak + 1 } else { 0 };
        if wide && streak >= ENDLESS {
            return Err(Why::Endless);
        }
    }
    if walks.is_empty() {
        return Err(Why::Empty);
    }
    let t = Tracer::new(level, sign, scale, walks[0].pts[0]);
    let paths: Vec<Path> = walks.iter().map(|w| t.finish(w)).collect();
    // 囲む側: いちばん大きい輪が時計回りか、遠くがどこも負なら逆
    let flip = if paths.iter().all(|p| p.closed) {
        paths.iter().max_by(|a, b| a.area.abs().total_cmp(&b.area.abs())).is_some_and(|p| p.area < 0.0)
    } else {
        let far = t.many(&far_ring(2f64.powi(GROW as i32)));
        far.iter().any(|v| *v < 0.0) && !far.iter().any(|v| *v > 0.0)
    };
    Ok((paths, flip))
}

/// 箱 [−half, half]² の格子の、符号の変わる辺の上の点と、格子の間に落ちた小さい輪の上の点
fn seeds(level: &Level, half: f64, allowed: &dyn Fn(&[C]) -> Vec<bool>) -> Vec<C> {
    let n = GRID;
    // 対称な曲線の頂点に格子が重ならないよう、少しずらす
    let (ox, oy) = (0.013 * half / n as f64 * 7.0, 0.017 * half / n as f64 * 11.0);
    let at = |i: usize, j: usize| C::new(-half + 2.0 * half * i as f64 / n as f64 + ox, -half + 2.0 * half * j as f64 / n as f64 + oy);
    let grid: Vec<C> = (0..=n).flat_map(|j| (0..=n).map(move |i| (i, j))).map(|(i, j)| at(i, j)).collect();
    let v = run(&level.f, &grid);
    let id = |i: usize, j: usize| j * (n + 1) + i;
    let mut pairs: Vec<(C, f64, C, f64)> = Vec::new();
    let mut dips: Vec<(f64, usize, usize)> = Vec::new();
    for j in 0..=n {
        for i in 0..=n {
            let a = v[id(i, j)];
            if a.is_nan() {
                continue;
            }
            for (i2, j2) in [(i + 1, j), (i, j + 1)] {
                if i2 <= n && j2 <= n {
                    let b = v[id(i2, j2)];
                    if !b.is_nan() && (a < 0.0) != (b < 0.0) {
                        pairs.push((at(i, j), a, at(i2, j2), b));
                    }
                }
            }
            if i > 0 && j > 0 && i < n && j < n && a != 0.0 {
                let low = [(0, 0), (1, 0), (2, 0), (0, 1), (2, 1), (0, 2), (1, 2), (2, 2)].iter().all(|&(p, q)| {
                    let b = v[id(i + p - 1, j + q - 1)];
                    !b.is_nan() && (b < 0.0) == (a < 0.0) && b.abs() >= a.abs()
                });
                if low {
                    dips.push((a.abs(), i, j));
                }
            }
        }
    }
    // 小さい輪: 符号が同じまま |F| が極小の格子点から、下りて符号の変わる点を探す
    dips.sort_by(|a, b| a.0.total_cmp(&b.0));
    for &(_, i, j) in dips.iter().take(48) {
        let (mut p, mut h) = (at(i, j), 0.5 * 2.0 * half / n as f64);
        let s = if v[id(i, j)] < 0.0 { -1.0 } else { 1.0 };
        let mut best = v[id(i, j)] * s;
        for _ in 0..44 {
            let ps: Vec<C> = (0..8).map(|k| p + h * unit(PI * k as f64 / 4.0)).collect();
            let vs = run(&level.f, &ps);
            let (k, b) = vs.iter().map(|v| v * s).enumerate().filter(|(_, v)| !v.is_nan()).fold((0, f64::INFINITY), |m, x| if x.1 < m.1 { x } else { m });
            if b < 0.0 {
                pairs.push((p, best * s, ps[k], b * s));
                break;
            }
            if b < best {
                p = ps[k];
                best = b;
            } else {
                h *= 0.5;
            }
        }
    }
    let mut out = Vec::new();
    for (p, a, q, b) in pairs {
        if let Some(t) = root(|t| run(&level.f, &[p + (q - p) * t])[0], (0.0, a), (1.0, b)) {
            out.push(p + (q - p) * t);
        }
    }
    let ok = allowed(&out);
    out.into_iter().zip(ok).filter(|(_, o)| *o).map(|(p, _)| p).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse;

    fn level(f: &str, gs: &[&str]) -> Level {
        let c = |s: &str| Program::compile_with(&parse(s).unwrap(), &["x", "y"], &Default::default()).unwrap();
        Level { f: c(f), ineqs: gs.iter().map(|g| c(g)).collect() }
    }

    fn length(p: &Path) -> f64 {
        p.segs.iter().map(|s| (0..200).map(|k| s.slope(-1.0 + (k as f64 + 0.5) / 100.0).norm() * 0.01).sum::<f64>()).sum()
    }

    /// (輪の数, 面積の和, 長さの和)
    fn sums(f: &str, gs: &[&str]) -> (usize, f64, f64) {
        let ps = trace(&level(f, gs)).unwrap();
        for p in &ps {
            for q in p.segs.windows(2) {
                assert!((q[0].at(1.0) - q[1].at(-1.0)).norm() < 1e-9, "{f}: 片がつながらない");
            }
        }
        (ps.len(), ps.iter().map(|p| p.area).sum(), ps.iter().map(length).sum())
    }

    #[test]
    fn closed_curves() {
        for (f, n, len) in [
            ("x^2+y^2-1", 1, 2.0 * PI),
            ("1-x^2-y^2", 1, 2.0 * PI),
            ("abs(x)+abs(y)-1", 1, 4.0 * 2f64.sqrt()),
            ("max(abs(x),abs(y))-1", 1, 8.0),
            // 楕円 x²/4 + y²/3 = 1
            ("sqrt((x-1)^2+y^2)+sqrt((x+1)^2+y^2)-4", 1, 11.739_696_5),
            // レムニスケート（2 つの輪。長さ 5.244115108 × √2 倍: |z² − 1| = 1 は a = √2）
            ("(x^2+y^2)^2-2*(x^2-y^2)", 2, 7.416_298_709),
            // 小さい輪
            ("(x-300)^2+y^2-0.01", 1, 0.2 * PI),
            // カージオイド（尖点）r = 1 + cos θ
            ("(x^2+y^2-x)^2-x^2-y^2", 1, 8.0),
        ] {
            let (k, area, l) = sums(f, &[]);
            assert_eq!(k, n, "{f}");
            assert!(area > 0.0, "{f}: 反時計回り");
            assert!((l - len).abs() < 1e-4 * len, "{f}: 長さ {l} ≠ {len}");
        }
    }

    #[test]
    fn endless_and_cut() {
        let sin1 = "sin(x)^2+sinh(y)^2-1";
        assert_eq!(trace(&level(sin1, &[])).unwrap_err(), Why::Endless);
        assert_eq!(trace(&level("x", &[])).unwrap_err(), Why::Unbounded);
        assert_eq!(trace(&level("y-x^2", &[])).unwrap_err(), Why::Unbounded);
        assert_eq!(trace(&level("x^2+y^2+1", &[])).unwrap_err(), Why::Empty);
        let ps = trace(&level(sin1, &["pi/2-x", "x+pi/2"])).unwrap();
        assert_eq!(ps.len(), 1);
        assert!(ps[0].closed && ps[0].area > 0.0);
        // 半円
        let ps = trace(&level("x^2+y^2-1", &["y"])).unwrap();
        assert_eq!(ps.len(), 1);
        assert!(!ps[0].closed && (ps[0].from - 1.0).norm() < 1e-9 && (ps[0].to + 1.0).norm() < 1e-9, "{:?} {:?}", ps[0].from, ps[0].to);
    }
}
