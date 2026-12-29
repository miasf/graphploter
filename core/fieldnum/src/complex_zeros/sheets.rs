//! 曲線 $F(z,w)=0$（$\mathbb C^2$ の中の実 2 次元の面）を、2 種類の網で張る。
//!
//! $\lvert F_w\rvert\ge\lvert F_z\rvert$ の所では $w$ が $z$ で書けて $\lvert dw/dz\rvert\le1$、反対の所では $z$ が $w$ で書けて $\lvert dz/dw\rvert\le1$。
//! どちらかの網は傾きが 1 までなので、枝の点（$F_w=0$）でも網が破れない

use super::poly::{roots, Poly};
use super::{Field, Z};

/// 面の点
pub type Point = [Z; 2];

/// 1 つの文字を決めたときの、もう 1 つの文字の解
pub trait Solve: Field {
    /// 文字 `k` 以外に `at` を入れた、文字 `k` の解の全部（大きさ `reach` までの中で見つかるもの）
    fn solve(&self, k: usize, at: Z, reach: f64) -> Vec<Z>;
}

impl Solve for Poly {
    fn solve(&self, k: usize, at: Z, _reach: f64) -> Vec<Z> {
        let p = if k == 0 { [Z::ZERO, at] } else { [at, Z::ZERO] };
        let mut out = roots(&self.along(k, &p));
        // 根の公式の丸めを、1 回だけ直す
        for r in &mut out {
            let q = if k == 0 { [*r, at] } else { [at, *r] };
            let (v, s) = (self.value(&q), self.slopes(&q).own[k]);
            let step = v / s;
            if step.is_finite() && step.abs() < 1e-6 * (1.0 + r.abs()) {
                *r = *r - step;
            }
        }
        out
    }
}

/// 1 変数の、出発の点からのニュートン法で見つかる解（多項式でない式のため。見落としはありうる）
pub fn hunted(f: &dyn Field, k: usize, at: Z, reach: f64) -> Vec<Z> {
    let put = |x: Z| if k == 0 { [x, at] } else { [at, x] };
    let mut out: Vec<Z> = Vec::new();
    for a in 0..7 {
        for b in 0..7 {
            let mut x = super::z(reach * (a as f64 - 3.04) / 3.0, reach * (b as f64 - 2.97) / 3.0);
            for _ in 0..40 {
                let v = f.value(&put(x));
                let step = v / f.slopes(&put(x)).own[k];
                if !step.is_finite() {
                    break;
                }
                let l = step.abs();
                x = x - step.scale((0.5 * reach / l).min(1.0));
                if l <= 1e-13 * (1.0 + x.abs()) {
                    if x.abs() <= 1.5 * reach && out.iter().all(|r| (*r - x).abs() > 1e-7 * (1.0 + x.abs())) {
                        out.push(x);
                    }
                    break;
                }
            }
        }
    }
    out
}

/// 面の三角形の集まり
#[derive(Debug, Clone, Default)]
pub struct Sheets {
    /// `z` で張った所（$\lvert F_w\rvert\ge\lvert F_z\rvert$）と、`w` で張った所
    pub parts: [Vec<[Point; 3]>; 2],
    /// 2 つの所の境の線
    pub seam: Vec<[Point; 2]>,
}

/// 多角形（面の点と、残す側の値）を、値が 0 以上の所で切る
fn cut(ring: &[(Point, f64)], keep: &dyn Fn(&(Point, f64)) -> f64) -> Vec<(Point, f64)> {
    let mut out = Vec::new();
    for (k, a) in ring.iter().enumerate() {
        let b = &ring[(k + 1) % ring.len()];
        let (u, v) = (keep(a), keep(b));
        if u >= 0.0 {
            out.push(*a);
        }
        if (u >= 0.0) != (v >= 0.0) {
            let t = u / (u - v);
            let p = [0, 1].map(|c| a.0[c] + (b.0[c] - a.0[c]).scale(t));
            out.push((p, a.1 + (b.1 - a.1) * t));
        }
    }
    out
}

/// 箱 $\lvert\operatorname{Re}\rvert,\lvert\operatorname{Im}\rvert\le$ `half` の中の面。`n` は網の目の数
pub fn sheets(f: &dyn Solve, half: f64, n: usize, stop: &mut dyn FnMut() -> bool) -> Option<Sheets> {
    let mut out = Sheets::default();
    for part in 0..2 {
        // part 0: z を動かして w を解く
        let (base, other) = (part, 1 - part);
        let at = |i: usize, j: usize| super::z(half * (2.0 * i as f64 / n as f64 - 1.0), half * (2.0 * j as f64 / n as f64 - 1.0));
        let point = |b: Z, o: Z| if base == 0 { [b, o] } else { [o, b] };
        // 傾きの差: 0 以上なら、この網で張る
        let lead = |p: &Point| {
            let s = f.slopes(p);
            let (a, b) = (s.own[other].abs(), s.own[base].abs() + s.bar[base].abs());
            if a + b == 0.0 { 0.0 } else { (a - b) / (a + b) }
        };
        let mut rows: Vec<Vec<Vec<(Point, f64)>>> = Vec::new();
        let h = 2.0 * half / n as f64;
        for j in 0..=n {
            if stop() {
                return None;
            }
            rows.push((0..=n).map(|i| { let b = at(i, j); f.solve(other, b, half).into_iter().map(|o| point(b, o)).map(|p| (p, lead(&p))).collect() }).collect());
            if j == 0 {
                continue;
            }
            for i in 0..n {
                let corners = [&rows[j - 1][i], &rows[j - 1][i + 1], &rows[j][i + 1], &rows[j][i]];
                // どの角から見ても同じ面を 1 回だけ張るため、いちばん左下の角の根から追う
                for first in corners[0] {
                    let near = |list: &[(Point, f64)]| list.iter().copied().min_by(|a, b| (a.0[other] - first.0[other]).abs().total_cmp(&(b.0[other] - first.0[other]).abs()));
                    let Some(ring) = [near(corners[1]), near(corners[2]), near(corners[3])].into_iter().collect::<Option<Vec<_>>>() else { continue };
                    let ring: Vec<(Point, f64)> = std::iter::once(*first).chain(ring).collect();
                    if ring.iter().all(|p| p.1 < 0.0) || ring.iter().any(|p| (p.0[other] - first.0[other]).abs() > 3.0 * h) {
                        continue;
                    }
                    let mut ring = cut(&ring, &|p| p.1);
                    // 境の線（片方の網からだけ）
                    if part == 0 {
                        for (k, a) in ring.iter().enumerate() {
                            let b = &ring[(k + 1) % ring.len()];
                            if a.1.abs() < 1e-12 && b.1.abs() < 1e-12 {
                                out.seam.push([a.0, b.0]);
                            }
                        }
                    }
                    // もう 1 つの文字も箱の中に
                    for side in 0..4 {
                        ring = cut(&ring, &|p| {
                            let o = p.0[other];
                            half + [o.re, -o.re, o.im, -o.im][side]
                        });
                    }
                    for k in 1..ring.len().saturating_sub(1) {
                        out.parts[part].push([ring[0].0, ring[k].0, ring[k + 1].0]);
                    }
                }
            }
        }
    }
    Some(out)
}

/// 三角形の集まりの上の、`value` が `step` の整数倍になる線
pub fn lines(faces: &[[Point; 3]], value: &dyn Fn(&Point) -> f64, step: f64) -> Vec<[Point; 2]> {
    let mut out = Vec::new();
    for t in faces {
        let v = [0, 1, 2].map(|k| value(&t[k]) / step);
        let (lo, hi) = (v.iter().copied().fold(f64::INFINITY, f64::min), v.iter().copied().fold(f64::NEG_INFINITY, f64::max));
        if !(hi - lo).is_finite() || hi - lo > 50.0 {
            continue;
        }
        let mut m = lo.ceil();
        while m <= hi {
            let mut ends: Vec<Point> = Vec::new();
            for (a, b) in [(0, 1), (1, 2), (2, 0)] {
                // 半開の辺で数える（頂点をちょうど通る線を 2 回数えない）
                if (v[a] < m) != (v[b] < m) {
                    let s = (m - v[a]) / (v[b] - v[a]);
                    ends.push([0, 1].map(|c| t[a][c] + (t[b][c] - t[a][c]).scale(s)));
                }
            }
            if let [a, b] = ends[..] {
                out.push([a, b]);
            }
            m += 1.0;
        }
    }
    out
}

/// 曲線の上で、文字 `k` についての傾きが 0 になる点（もう 1 つの文字で書けなくなる点）。三角形の集まりの頂点から探す（近似）
pub fn flats(f: &dyn Field, faces: &[[Point; 3]], k: usize, half: f64) -> Vec<Point> {
    let slope = |p: &Point| f.slopes(p).own[k];
    let mut out: Vec<Point> = Vec::new();
    // 傾きの小さい順に、まばらに選んだ頂点から
    let mut from: Vec<(f64, Point)> = faces.iter().map(|t| (slope(&t[0]).abs() / (1.0 + f.slopes(&t[0]).size()), t[0])).collect();
    from.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut tried: Vec<Point> = Vec::new();
    let far = |a: &Point, b: &Point| (a[0] - b[0]).abs() + (a[1] - b[1]).abs();
    for (_, p) in from {
        if tried.len() > 60 {
            break;
        }
        if tried.iter().any(|q| far(q, &p) < 0.08 * half) {
            continue;
        }
        tried.push(p);
        // (F, F_k) = 0 のニュートン法（2 つの複素数の未知数）
        let mut x = p;
        for _ in 0..60 {
            let (v, s) = (f.value(&x), f.slopes(&x));
            let g = s.own[k];
            let h = 1e-5 * (1.0 + x[0].abs().max(x[1].abs()));
            let d = [0, 1].map(|c| { let (mut a, mut b) = (x, x); a[c].re += h; b[c].re -= h; (slope(&a) - slope(&b)).scale(0.5 / h) });
            let det = s.own[0] * d[1] - s.own[1] * d[0];
            let step = [(v * d[1] - s.own[1] * g) / det, (s.own[0] * g - v * d[0]) / det];
            if !step.iter().all(|c| c.is_finite()) {
                break;
            }
            let l = step[0].abs() + step[1].abs();
            let c = (0.5 * half / l).min(1.0);
            x = [x[0] - step[0].scale(c), x[1] - step[1].scale(c)];
            if l < 1e-10 * (1.0 + x[0].abs() + x[1].abs()) {
                break;
            }
        }
        let s = f.slopes(&x);
        let good = x.iter().all(|c| c.is_finite() && c.re.abs() <= half * (1.0 + 1e-9) && c.im.abs() <= half * (1.0 + 1e-9)) && f.value(&x).abs() < 1e-7 * (1.0 + s.size()) && s.own[k].abs() < 1e-5 * (1.0 + s.size());
        if good && out.iter().all(|q| far(q, &x) > 1e-4 * (1.0 + half)) {
            out.push(x);
        }
    }
    out
}
