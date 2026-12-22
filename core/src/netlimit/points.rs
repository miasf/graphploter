//! 数・点 $X \in \mathbb R^n$ の作り方（文書 28 の 2.4 の「数の $q$」。[`Nearby`] の 1 つ目）。
//!
//! 1. $q = q_0$ になる点（**中心**）を探す。$q_0$ に近づくのが無限遠なら、原点から外へ向かう
//! 2. 中心から出る半直線の上で $|q - q_0|$ がちょうど段の中に入る点を取る。向きは一様なもの（角度）と、座標軸に対数の刻みで寄せたもの
//!    （$y = x^2$ のような曲線は、原点の近くでは軸にどんどん寄る向きになる）
//! 3. いちばん大きい（小さい）向きから**登る**。前の段で見つけた向きの動き方を延長した所からも登るので、細くなっていく尾根
//!    （$\frac{x^2y}{x^4+y^2}$ の $y = x^2$）を、段が進んでも見失わない。段の中の $|q - q_0|$ も動かす（$\sin\frac1q$ の振動）
//! 4. 中身の分母（と $\ln$ の中）が 0 になる向きを、向きの輪の上で探し、そのすぐそばも見る。近づくほど大きくなり続けるなら、その段で限りなく大きい
//!    （$\frac{x^3+y^3}{x-y}$ は、$y = x$ のそばの細い所だけで大きい）
//! 5. 中心が線・面に並ぶ（$xy \to 0$・$x^2+y^2 \to 1$）なら、一番良い中心から、$q = q_0$ の上を歩いて良い所を探す
//!
//! 値の丸め誤差が大きい標本は使わない（[`Careful`]）

use super::careful::Careful;
use super::spread::{delta, End, Nearby, Shell};
use crate::eval::{Params, Program};
use crate::functions::Func;
use crate::limit;
use crate::parser::{BinOp, Expr};

type Point = Vec<f64>;

/// 半直線の上の、初めに見る位置 $t = 2^m$（$|m| \le 140$）
const SCAN: i32 = 140;
/// 登ると、一様に取った標本のこの倍を超えて大きくなるなら、段の中で限りなく大きいとみなす
const ESCAPE: f64 = 1e9;

/// 毎回同じ並びの乱数
#[derive(Clone)]
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }

    /// $[-1, 1)$
    fn signed(&mut self) -> f64 {
        2.0 * self.next() - 1.0
    }

    /// 一様な向き
    fn direction(&mut self, n: usize) -> Point {
        loop {
            let u: Point = (0..n).map(|_| self.signed()).collect();
            let r = u.iter().map(|v| v * v).sum::<f64>();
            if r > 1e-3 && r <= 1.0 {
                return unit(&u);
            }
        }
    }
}

/// 成分の大きさの最大を 1 にした向き
fn unit(u: &[f64]) -> Point {
    let m = u.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    u.iter().map(|v| v / m).collect()
}

/// 中心（か、無限遠）と、そこから出る向き
#[derive(Clone)]
struct Center {
    z: Point,
    /// 無限遠へ（$t \to \infty$）
    far: bool,
    dirs: Vec<Point>,
    /// 向きごとの、$t = 2^m$ での $|q - q_0|$
    scan: Vec<Vec<f64>>,
    /// 前の 2 段までの、最大（0）・最小（1）の向き。新しいほうが後ろ
    track: [Vec<Point>; 2],
}

/// 見つけた点: 向き・位置・値
#[derive(Clone)]
struct Found {
    u: Point,
    t: f64,
    end: End,
}

/// 1 つの中心の、登る前の様子: 一番良い点・分母が 0 の所で限りなく大きい側
struct Look {
    first: [Found; 2],
    /// 分母の 0 のそばを足す前の、値の大きさ
    plain: [f64; 2],
    pole: [bool; 2],
}

#[derive(Clone)]
pub struct Points {
    n: usize,
    lefts: Vec<Program>,
    lefts_noise: Vec<Careful>,
    targets: Vec<f64>,
    side: i8,
    body: Program,
    body_noise: Careful,
    /// 0 になると中身が限りなく大きくなりうる式（分母・$\ln$ の中）
    dens: Vec<Program>,
    /// 向きの輪（分母の 0 を探す。3 変数から。2 変数は角度の順に並べた向き）
    loops: Vec<Vec<Point>>,
    /// 線・面に並ぶ中心の上を歩いて着いた所と歩幅（最大・最小）
    walker: [Option<(Point, f64)>; 2],
    centers: Vec<Center>,
    /// 中心がいくつもある（線・面に並ぶ）
    many: bool,
    /// 今までの $|E|$ の最大（丸め誤差を比べる大きさ）
    scale: f64,
    /// $q > q_0$・$q < q_0$ の側から近づけるか（左が 1 つで $q_0$ が有限のとき）
    pub above: bool,
    pub below: bool,
    rng: Rng,
}

impl Points {
    /// `lefts` → `targets`（±∞ も）の近くの、`body` の標本。`vars` は展開した式の変数
    pub fn new(lefts: &[Expr], targets: &[f64], side: i8, body: &Expr, vars: &[String], params: &Params) -> Result<Points, String> {
        let names: Vec<&str> = vars.iter().map(String::as_str).collect();
        let compile = |e: &Expr| -> Result<Program, String> {
            let p = Program::compile_with(e, &names, params)?;
            crate::expand::note_params(p.used_params());
            Ok(p)
        };
        let mut out = Points {
            n: vars.len(),
            lefts: lefts.iter().map(compile).collect::<Result<_, _>>()?,
            lefts_noise: lefts.iter().map(|e| Careful::new(e, vars, params)).collect(),
            targets: targets.to_vec(),
            side,
            body: compile(body)?,
            body_noise: Careful::new(body, vars, params),
            dens: denominators(body).iter().filter_map(|e| compile(e).ok()).collect(),
            loops: Vec::new(),
            walker: [None, None],
            centers: Vec::new(),
            many: false,
            scale: 0.0,
            above: false,
            below: false,
            rng: Rng(28),
        };
        out.find();
        out.loops = out.circles();
        Ok(out)
    }

    /// 近づき方が 1 つでもあるか
    pub fn reachable(&self) -> bool {
        !self.centers.is_empty()
    }

    /// 中心が 1 点なら、その点
    pub fn center(&self) -> Option<&[f64]> {
        match self.centers.as_slice() {
            [c] if !c.far => Some(&c.z),
            _ => None,
        }
    }

    fn columns(&self, at: &[Point]) -> Vec<Vec<f64>> {
        (0..self.n).map(|i| at.iter().map(|p| p[i]).collect()).collect()
    }

    fn values(&self, p: &Program, at: &[Point]) -> Vec<f64> {
        let cols = self.columns(at);
        let refs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
        let mut out = vec![num_complex::Complex64::default(); at.len()];
        p.eval_batch(&refs, &mut out);
        out.into_iter().map(limit::real_sample).collect()
    }

    pub fn bodies(&self, at: &[Point]) -> Vec<f64> {
        self.values(&self.body, at)
    }

    /// 近さ $|q - q_0|$（$q_0 = \pm\infty$ なら $1/|q|$。値が無い・違う側なら ∞）と、$q - q_0$ の向き
    fn gaps(&self, at: &[Point]) -> Vec<(f64, f64)> {
        let mut out = vec![(0.0f64, 0.0); at.len()];
        for (p, &a) in self.lefts.iter().zip(&self.targets) {
            for (o, q) in out.iter_mut().zip(self.values(p, at)) {
                let (d, s) = if q.is_nan() {
                    (f64::INFINITY, 0.0)
                } else if a.is_infinite() {
                    (if q.signum() == a.signum() && q != 0.0 { 1.0 / q.abs() } else { f64::INFINITY }, a.signum())
                } else {
                    let g = q - a;
                    (if g * f64::from(self.side) < 0.0 { f64::INFINITY } else { g.abs() }, g.signum())
                };
                *o = (o.0.max(d), s);
            }
        }
        out
    }

    fn gap(&self, x: &Point) -> f64 {
        self.gaps(std::slice::from_ref(x))[0].0
    }

    /// $q$ の丸め誤差が、近さに比べて十分小さいか
    fn sure(&self, x: &Point) -> bool {
        self.lefts_noise.iter().zip(&self.lefts).zip(&self.targets).all(|((c, p), &a)| {
            let Some(noise) = c.noise(x, &[]) else { return true };
            let q = self.values(p, std::slice::from_ref(x))[0];
            // 1 つの成分だけが近すぎるのはよい（近さは最大で決まる）
            noise <= if a.is_infinite() { q.abs() / 16.0 } else { self.gap(x) / 16.0 }
        })
    }

    /// 値を標本に使えるなら、その丸め誤差
    fn usable(&self, x: &Point, e: f64) -> Option<f64> {
        if e.is_nan() {
            return None;
        }
        let noise = self.body_noise.noise(x, &[]).unwrap_or(1e-14 * e.abs().min(f64::MAX));
        (noise <= 1e-6 * self.scale.max(e.abs()).min(f64::MAX) && self.sure(x)).then_some(noise)
    }

    // ------------------------------------------------------------ 中心

    fn find(&mut self) {
        let n = self.n;
        let mut zeros: Vec<(Point, f64)> = Vec::new();
        let origin = vec![0.0; n];
        zeros.push((origin.clone(), self.gap(&origin)));
        // 近さの小さい所へ降りる
        let mut starts = vec![origin.clone()];
        for scale in [1.0, 1.0, 1.0, 8.0, 8.0, 64.0] {
            starts.push((0..n).map(|_| scale * self.rng.signed()).collect());
        }
        for s in &starts {
            let wide = 1.0f64.max(s.iter().fold(0.0, |m: f64, v| m.max(v.abs())));
            let found = self.descend(s, wide);
            zeros.extend(found);
        }
        // 直線の上で q = q₀ を横切る・接する点
        for scale in [1.0, 1.0, 4.0, 16.0, 1024.0, 1_048_576.0, 1_048_576.0] {
            let base: Point = (0..n).map(|_| scale * self.rng.signed()).collect();
            for _ in 0..6 {
                let u = self.rng.direction(n);
                let found = self.crossings(&base, &u, scale);
                zeros.extend(found);
            }
        }
        // 丸い数に直しても近さが増えなければ、丸い数にする。同じ点はまとめる
        let mut kept: Vec<(Point, f64)> = Vec::new();
        for (z, d) in zeros {
            let round: Point = z.iter().map(|v| (v * 1_048_576.0).round() / 1_048_576.0).collect();
            let r = self.gap(&round);
            let (z, d) = if r <= d { (round, r) } else { (z, d) };
            let same = |w: &Point| w.iter().zip(&z).all(|(a, b)| (a - b).abs() <= 1e-6 * (1.0 + a.abs()));
            match kept.iter_mut().find(|(w, _)| same(w)) {
                Some(k) if d < k.1 => *k = (z, d),
                Some(_) => {}
                None => kept.push((z, d)),
            }
        }
        let size = |z: &Point| z.iter().fold(0.0f64, |m, v| m.max(v.abs()));
        kept.sort_by(|a, b| size(&a.0).total_cmp(&size(&b.0)));
        let full = self.directions();
        kept.retain(|(_, d)| *d < 1e-7);
        self.many = kept.len() > 8;
        if kept.len() > 10 {
            // 近いもの 5 個と、残りから等間隔に 5 個
            let far = kept.split_off(5);
            let last = far.len() - 1;
            kept.extend((0..5).map(|k| far[k * last / 4].clone()));
        }
        let mut near: Vec<Center> = Vec::new();
        for (z, _) in kept {
            // 線・面に並ぶなら、向きを減らす（原点に近い 1 つだけは全部の向き）
            let dirs = if !self.many || near.is_empty() || n == 1 { full.clone() } else { full.iter().step_by(full.len().div_ceil(50)).cloned().collect() };
            let c = self.with_scan(z, false, dirs);
            if c.scan.iter().any(|s| s[0] < delta(24)) {
                near.push(c);
            }
        }
        // 無限遠
        let c = self.with_scan(origin, true, full);
        let end = 2 * SCAN as usize;
        if c.scan.iter().any(|s| s[end] < 0.02 && s[end] < 0.5 * s[SCAN as usize + 20]) {
            near.push(c);
        }
        self.centers = near;
    }

    fn with_scan(&self, z: Point, far: bool, dirs: Vec<Point>) -> Center {
        let at: Vec<Point> = dirs.iter().flat_map(|u| (-SCAN..=SCAN).map(|m| step(&z, u, f64::from(m).exp2())).collect::<Vec<_>>()).collect();
        let gaps = self.gaps(&at);
        let scan = gaps.chunks(2 * SCAN as usize + 1).map(|c| c.iter().map(|g| g.0).collect()).collect();
        Center { z, far, dirs, scan, track: [Vec::new(), Vec::new()] }
    }

    /// 試す向き
    fn directions(&mut self) -> Vec<Point> {
        let n = self.n;
        let mut out: Vec<Point> = Vec::new();
        for i in 0..n {
            for s in [1.0, -1.0] {
                let mut u = vec![0.0; n];
                u[i] = s;
                out.push(u);
            }
        }
        if n == 2 {
            out.extend((0..72).map(|k| (f64::from(k) + 0.5) * std::f64::consts::TAU / 72.0).map(|a| unit(&[a.cos(), a.sin()])));
            for j in 1..=56 {
                let v = f64::from(-j).exp2();
                for (a, b) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
                    out.push(vec![a, b * v]);
                    out.push(vec![b * v, a]);
                }
            }
        } else if n > 2 {
            for bits in 0..1u32 << n.min(6) {
                out.push((0..n).map(|i| if bits >> (i % 6) & 1 == 0 { 1.0 } else { -1.0 }).collect());
            }
            for _ in 0..200 {
                let u = self.rng.direction(n);
                out.push(u);
            }
            for _ in 0..400 {
                let u: Point = (0..n).map(|_| self.rng.signed().signum() * (-40.0 * self.rng.next()).exp2()).collect();
                out.push(unit(&u));
            }
        }
        out
    }

    /// 近さを小さくする向きへ、座標ごとに歩幅を半分ずつにして降りる
    /// （初めの歩幅は `wide`）。0 まで降りられなければ `None`
    fn descend(&self, start: &Point, wide: f64) -> Option<(Point, f64)> {
        let mut x = start.clone();
        let mut d = self.gap(&x);
        let mut h = wide.log2().ceil().exp2();
        for _ in 0..400 {
            if d == 0.0 || h < 1e-17 * x.iter().fold(1e-3, |m: f64, v| m.max(v.abs())) {
                break;
            }
            let tries: Vec<Point> = (0..self.n)
                .flat_map(|i| [h, -h].map(|s| { let mut y = x.clone(); y[i] += s; y }))
                .chain((0..self.n.saturating_sub(1)).flat_map(|i| [(h, h), (h, -h), (-h, h), (-h, -h)].map(|(a, b)| { let mut y = x.clone(); y[i] += a; y[i + 1] += b; y })))
                .collect();
            let gaps = self.gaps(&tries);
            let best = (0..tries.len()).min_by(|&a, &b| gaps[a].0.total_cmp(&gaps[b].0))?;
            if gaps[best].0 < d {
                (x, d) = (tries[best].clone(), gaps[best].0);
            } else {
                h *= 0.5;
            }
        }
        (d <= 1e-10).then_some((x, d))
    }

    /// 直線 `base + t u`（$|t| \le 2$ `scale`）の上で、近さが 0 になる点
    fn crossings(&self, base: &Point, u: &Point, scale: f64) -> Vec<(Point, f64)> {
        const CELLS: usize = 64;
        let at = |t: f64| step(base, u, t);
        let ts: Vec<f64> = (0..=CELLS).map(|k| 2.0 * scale * (2.0 * k as f64 / CELLS as f64 - 1.0)).collect();
        let g = self.gaps(&ts.iter().map(|&t| at(t)).collect::<Vec<_>>());
        let usual = g.iter().map(|g| g.0).filter(|d| d.is_finite()).fold(0.0, f64::max);
        let mut out = Vec::new();
        for k in 1..CELLS {
            // 近さの極小を黄金分割で詰める（横切る所でも接する所でも、近さは V か U の形）
            if !(g[k].0 <= g[k - 1].0 && g[k].0 <= g[k + 1].0) || !g[k].0.is_finite() {
                continue;
            }
            let (mut a, mut b) = (ts[k - 1], ts[k + 1]);
            for _ in 0..90 {
                let (c, d) = (a + 0.381_966_011_25 * (b - a), b - 0.381_966_011_25 * (b - a));
                let g = self.gaps(&[at(c), at(d)]);
                if g[0].0 <= g[1].0 { b = d } else { a = c }
            }
            let x = at(0.5 * (a + b));
            // 遠くの点では座標の丸めが粗いので、そこから座標ごとに降りて 0 にする
            if self.gap(&x) <= 1e-6 * usual {
                out.extend(self.descend(&x, 1e-9 * scale));
            }
        }
        out
    }

    // ------------------------------------------------------------ 1 段

    /// 向き `i` の半直線が、近さ `want` を通る所を挟む $t$（近さの小さいほう, 大きいほう）
    fn bracket(c: &Center, i: usize, want: f64) -> Option<(f64, f64)> {
        let s = &c.scan[i];
        let t = |j: usize| f64::from(j as i32 - SCAN).exp2();
        if c.far {
            let j = (0..s.len()).rev().find(|&j| s[j] >= want)?;
            (j + 1 < s.len()).then(|| (t(j + 1), t(j)))
        } else {
            let j = (0..s.len()).find(|&j| s[j] >= want)?;
            (j > 0).then(|| (t(j - 1), t(j)))
        }
    }

    /// 向きごとの、近さが段 `d` の中（$[d/2, d)$）に入る $t$。`from` は挟む $t$
    fn enter(&self, c: &Center, jobs: Vec<(Point, (f64, f64))>, d: f64) -> Vec<(Point, f64)> {
        let mut jobs: Vec<(Point, f64, f64, f64, f64)> = jobs.into_iter().map(|(u, (a, b))| (u, a, b, f64::NAN, f64::NAN)).collect();
        let mut out = Vec::new();
        for round in 0..60 {
            if jobs.is_empty() {
                break;
            }
            // 近さが t のべきなら 1 回で当たる。続けて外れたら真ん中
            let ts: Vec<f64> = jobs
                .iter()
                .map(|(_, a, b, da, db)| {
                    let s = ((0.7 * d).ln() - da.ln()) / (db.ln() - da.ln());
                    let s = if round < 8 && s.is_finite() { s.clamp(0.02, 0.98) } else { 0.5 };
                    (a.ln() + s * (b.ln() - a.ln())).exp()
                })
                .collect();
            let at: Vec<Point> = jobs.iter().zip(&ts).map(|(j, &t)| step(&c.z, &j.0, t)).collect();
            let gaps = self.gaps(&at);
            let mut rest = Vec::new();
            for (((u, a, b, da, db), t), (g, _)) in jobs.into_iter().zip(ts).zip(gaps) {
                if g >= 0.5 * d && g < d {
                    out.push((u, t));
                } else if (a / b - 1.0).abs() < 1e-14 {
                    // 跳びで段を飛び越える
                } else if g < 0.5 * d {
                    rest.push((u, t, b, g, db));
                } else {
                    rest.push((u, a, t, da, g));
                }
            }
            jobs = rest;
        }
        out
    }

    /// 向きを少し変えた後、$t$ を合わせ直す（近さを $t$ のべきと見て直す）
    fn settle(&self, c: &Center, us: Vec<Point>, t: f64, d: f64) -> Vec<Option<(Point, f64)>> {
        let mut ts = vec![t; us.len()];
        let mut done = vec![false; us.len()];
        for _ in 0..8 {
            let open: Vec<usize> = (0..us.len()).filter(|&i| !done[i] && ts[i].is_finite()).collect();
            if open.is_empty() {
                break;
            }
            let at: Vec<Point> = open.iter().flat_map(|&i| [step(&c.z, &us[i], ts[i]), step(&c.z, &us[i], 1.01 * ts[i])]).collect();
            let gaps = self.gaps(&at);
            for (&i, g) in open.iter().zip(gaps.chunks(2)) {
                let (g0, g1) = (g[0].0, g[1].0);
                if g0 >= 0.5 * d && g0 < d {
                    done[i] = true;
                    continue;
                }
                let p = (g1 / g0).ln() / 1.01f64.ln();
                let next = ts[i] * (0.7 * d / g0).powf(1.0 / p);
                ts[i] = if p.abs() > 1e-3 && next > 0.0 { next } else { f64::NAN };
            }
        }
        us.into_iter().zip(ts).zip(done).map(|((u, t), ok)| ok.then_some((u, t))).collect()
    }

    /// 向きと $t$ の点の値を見て、`sign` の向きに一番良いもの
    fn best(&self, c: &Center, list: &[(Point, f64)], sign: f64) -> Option<Found> {
        let at: Vec<Point> = list.iter().map(|(u, t)| step(&c.z, u, *t)).collect();
        let e = self.bodies(&at);
        let mut order: Vec<usize> = (0..at.len()).filter(|&i| !e[i].is_nan()).collect();
        order.sort_by(|&a, &b| (sign * e[b]).total_cmp(&(sign * e[a])));
        order.into_iter().find_map(|i| {
            let noise = self.usable(&at[i], e[i])?;
            Some(Found { u: list[i].0.clone(), t: list[i].1, end: End { e: e[i], noise, at: at[i].clone() } })
        })
    }

    /// `from` から、`sign` の向きに登る（向きと、段の中の近さ）
    fn climb(&self, c: &Center, from: Found, sign: f64, d: f64) -> Found {
        let mut now = from;
        let better = |a: &Found, b: &Found| sign * (a.end.e - b.end.e) > 1e-13 * b.end.e.abs();
        if self.n > 1 {
            let mut h = 0.5f64;
            let mut left = 90;
            while h > 1e-7 && left > 0 {
                left -= 1;
                let mut us = Vec::with_capacity(4 * self.n);
                for i in 0..self.n {
                    for s in [h, -h] {
                        let mut u = now.u.clone();
                        u[i] += s;
                        us.push(u);
                        // 小さい成分は、割合で動かす
                        let mut u = now.u.clone();
                        u[i] *= s.exp();
                        us.push(u);
                    }
                }
                us.retain(|u| u.iter().any(|v| *v != 0.0));
                let us: Vec<Point> = us.iter().map(|u| unit(u)).collect();
                let list: Vec<(Point, f64)> = self.settle(c, us, now.t, d).into_iter().flatten().collect();
                match self.best(c, &list, sign).filter(|f| better(f, &now)) {
                    Some(f) => now = f,
                    None => h *= 0.5,
                }
            }
        }
        // 段の中で t だけを動かす
        let mut h = 0.2f64;
        while h > 1e-15 {
            let list: Vec<(Point, f64)> = [now.t * (1.0 + h), now.t * (1.0 - h)]
                .into_iter()
                .filter(|&t| (0.5 * d..d).contains(&self.gap(&step(&c.z, &now.u, t))))
                .map(|t| (now.u.clone(), t))
                .collect();
            match self.best(c, &list, sign).filter(|f| better(f, &now)) {
                Some(f) => now = f,
                None => h *= 0.5,
            }
        }
        now
    }

    /// 前の段の動き方を延ばした向き
    fn continued(track: &[Point]) -> Vec<Point> {
        let mut out: Vec<Point> = track.last().cloned().into_iter().collect();
        if let [.., a, b] = track {
            // 成分ごとに同じ比で縮む（y = x²）・角度の差が同じ比で縮む（y = 2x + x²）
            let ratio: Point = a.iter().zip(b).map(|(a, b)| if a * b > 0.0 { b * (b / a) } else { *b }).collect();
            out.push(ratio);
            out.extend([0.25, 0.5, 0.71, 1.0].map(|s| a.iter().zip(b).map(|(a, b)| b + s * (b - a)).collect()));
        }
        out.retain(|u: &Point| u.iter().all(|v| v.is_finite()) && u.iter().any(|v| *v != 0.0));
        out.iter().map(|u| unit(u)).collect()
    }

    /// 値のある標本の 3/4 以上が、丸めに埋もれていないか（24 個で見る）。軸のすぐそばの向きは、$\frac{1-\cos xy}{x^2y^2}$ のように
    /// いつも桁落ちしやすいので、ほかの向きがあれば数えない
    fn clear(&self, c: &Center, list: &[(Point, f64)]) -> bool {
        let broad: Vec<&(Point, f64)> = list.iter().filter(|(u, _)| u.iter().all(|v| v.abs() >= 0.02)).collect();
        let list = if broad.is_empty() { list.iter().collect() } else { broad };
        let at: Vec<Point> = list.iter().step_by(list.len().div_ceil(24).max(1)).map(|(u, t)| step(&c.z, u, *t)).collect();
        let e: Vec<(usize, f64)> = self.bodies(&at).into_iter().enumerate().filter(|(_, e)| !e.is_nan()).collect();
        let good = e.iter().filter(|(i, e)| self.usable(&at[*i], *e).is_some()).count();
        4 * good >= 3 * e.len() && good > 0
    }

    /// 中心 `j` の段 `d` を見渡す（登らない）
    fn look(&mut self, j: usize, d: f64) -> Option<Look> {
        let c = self.centers[j].clone();
        let jobs = (0..c.dirs.len()).filter_map(|i| Some((c.dirs[i].clone(), Self::bracket(&c, i, 0.7 * d)?))).collect();
        let base = self.enter(&c, jobs, d);
        if base.is_empty() {
            return None;
        }
        let mut list = base.clone();
        // 段の中の近さも変える（向き 16 本 × 16 個）
        for (u, t) in base.iter().step_by(base.len().div_ceil(16)) {
            let near = self.gaps(&[step(&c.z, u, *t), step(&c.z, u, 1.01 * t)]);
            let p = (near[1].0 / near[0].0).ln() / 1.01f64.ln();
            if p.is_nan() || p.abs() <= 1e-3 {
                continue;
            }
            for _ in 0..16 {
                let want = d * (0.5 + 0.5 * self.rng.next());
                list.push((u.clone(), t * (want / near[0].0).powf(1.0 / p)));
            }
        }
        let at: Vec<Point> = list.iter().map(|(u, t)| step(&c.z, u, *t)).collect();
        let gaps = self.gaps(&at);
        for (g, s) in &gaps {
            if *g > 0.0 && *g < d {
                self.above |= *s > 0.0;
                self.below |= *s < 0.0;
            }
        }
        let mut inside: Vec<(Point, f64)> = list.into_iter().zip(gaps).filter(|(_, g)| g.0 >= 0.5 * d && g.0 < d).map(|(l, _)| l).collect();
        // 丸めに埋もれた標本が多い段は使わない（残った標本だけの広がりは、狭いほうへ偏る）
        if !self.clear(&c, &inside) {
            return None;
        }
        let plain = [self.best(&c, &inside, 1.0)?.end.e.abs(), self.best(&c, &inside, -1.0)?.end.e.abs()];
        let (more, pole) = self.ridges(&c, base, d);
        inside.extend(more);
        let first = [self.best(&c, &inside, 1.0)?, self.best(&c, &inside, -1.0)?];
        Some(Look { first, plain, pole })
    }

    /// 見渡した所から登る
    fn refine(&mut self, j: usize, look: &Look, which: usize, d: f64) -> Found {
        let c = self.centers[j].clone();
        let sign = SIGNS[which];
        let first = look.first[which].clone();
        let seeds: Vec<(Point, f64)> = self.settle(&c, Self::continued(&c.track[which]), first.t, d).into_iter().flatten().collect();
        let mut found = self.climb(&c, first, sign, d);
        if let Some(s) = self.best(&c, &seeds, sign) {
            let s = self.climb(&c, s, sign, d);
            if sign * (s.end.e - found.end.e) > 0.0 {
                found = s;
            }
        }
        // 段の中だけで限りなく大きくなる（1/x の x = 0 のそば・分母の 0 のそば）
        if look.pole[which] || sign * found.end.e > ESCAPE * look.plain[which].max(1.0) {
            found.end.e = sign * f64::INFINITY;
        }
        let track = &mut self.centers[j].track[which];
        track.push(found.u.clone());
        if track.len() > 2 {
            track.remove(0);
        }
        found
    }

    /// 向きの輪（3 変数から）: 座標の平面の輪と、でたらめな平面の輪
    fn circles(&mut self) -> Vec<Vec<Point>> {
        const TURN: usize = 48;
        if self.n < 3 || self.dens.is_empty() {
            return Vec::new();
        }
        let n = self.n;
        let axis = |i: usize| (0..n).map(|k| f64::from(u8::from(k == i))).collect::<Point>();
        let mut planes: Vec<(Point, Point)> = (0..n).flat_map(|i| (0..i).map(move |j| (i, j))).take(6).map(|(i, j)| (axis(i), axis(j))).collect();
        for _ in 0..5 {
            let pair = (self.rng.direction(n), self.rng.direction(n));
            planes.push(pair);
        }
        planes
            .iter()
            .map(|(a, b)| {
                (0..=TURN)
                    .map(|k| (k as f64 + 0.37) * std::f64::consts::TAU / TURN as f64)
                    .map(|t| unit(&a.iter().zip(b).map(|(a, b)| a * t.cos() + b * t.sin()).collect::<Vec<_>>()))
                    .collect()
            })
            .collect()
    }

    /// 分母が 0 になる（か、0 に近い）向きのそばの点と、[+∞, −∞] に行くか
    fn ridges(&self, c: &Center, base: Vec<(Point, f64)>, d: f64) -> (Vec<(Point, f64)>, [bool; 2]) {
        let (mut out, mut pole) = (Vec::new(), [false; 2]);
        if self.n < 2 || self.dens.is_empty() {
            return (out, pole);
        }
        let arcs: Vec<Vec<(Point, f64)>> = if self.n == 2 {
            let mut round = base;
            let angle = |u: &Point| u[1].atan2(u[0]);
            round.sort_by(|a, b| angle(&a.0).total_cmp(&angle(&b.0)));
            let first = round[0].clone();
            round.push(first);
            vec![round]
        } else {
            let t = base[base.len() / 2].1;
            self.loops.iter().map(|l| self.settle(c, l.clone(), t, d).into_iter().flatten().collect()).collect()
        };
        for den in &self.dens {
            for arc in &arcs {
                let v = self.values(den, &arc.iter().map(|(u, t)| step(&c.z, u, *t)).collect::<Vec<_>>());
                let mut size: Vec<f64> = v.iter().map(|v| v.abs()).filter(|v| v.is_finite()).collect();
                if size.is_empty() {
                    continue;
                }
                size.sort_by(f64::total_cmp);
                let usual = size[size.len() / 2];
                // 符号が変わる所と、0 に近い極小
                let mut spots: Vec<(usize, usize, bool)> = Vec::new();
                for i in 0..v.len().saturating_sub(1) {
                    if v[i] * v[i + 1] < 0.0 {
                        spots.push((i, i + 1, true));
                    } else if i > 0 && v[i].abs() <= v[i - 1].abs() && v[i].abs() <= v[i + 1].abs() && v[i].abs() < 0.05 * usual {
                        spots.push((i - 1, i + 1, false));
                    }
                }
                for (a, b, crossing) in spots.into_iter().take(12) {
                    self.beside(c, den, (&arc[a], &arc[b]), crossing, d, &mut out, &mut pole);
                }
            }
        }
        (out, pole)
    }

    /// 向き `a`・`b` の間で分母が 0 に近い向きを詰め、そのそばの点を足す。分母の符号が変わり（本当に 0 になる）、近づくほど大きくなり続けるなら
    /// `pole`。符号が変わらない極小は、ごく小さい正の値で止まることがある（$(x-y^2)^2+x^4$）ので、足した点の値だけで決める
    #[allow(clippy::too_many_arguments)]
    fn beside(&self, c: &Center, den: &Program, (a, b): (&(Point, f64), &(Point, f64)), crossing: bool, d: f64, out: &mut Vec<(Point, f64)>, pole: &mut [bool; 2]) {
        let between = |s: f64| -> Point { a.0.iter().zip(&b.0).map(|(p, q)| p + s * (q - p)).collect() };
        let at = |s: &[f64]| -> Vec<Option<(Point, f64)>> { self.settle(c, s.iter().map(|&s| between(s)).collect(), a.1, d) };
        let value = |s: &[f64]| -> Vec<f64> {
            at(s).into_iter().map(|p| p.map_or(f64::NAN, |(u, t)| self.values(den, &[step(&c.z, &u, t)])[0])).collect()
        };
        let (mut lo, mut hi) = (0.0f64, 1.0f64);
        if crossing {
            let left = self.values(den, &[step(&c.z, &a.0, a.1)])[0];
            for _ in 0..54 {
                let mid = 0.5 * (lo + hi);
                if value(&[mid])[0] * left > 0.0 { lo = mid } else { hi = mid }
            }
        } else {
            for _ in 0..70 {
                let (p, q) = (lo + 0.381_966_011_25 * (hi - lo), hi - 0.381_966_011_25 * (hi - lo));
                let v = value(&[p, q]);
                if v[0].abs() <= v[1].abs() { hi = q } else { lo = p }
            }
        }
        let root = 0.5 * (lo + hi);
        // 尾根がごく細いとき（$\frac{x^4}{(x-y^2)^2+x^4}$ の幅は $x^2$）は、底そのものだけが当たる
        out.extend(at(&[root]).into_iter().flatten());
        for side in [1.0, -1.0] {
            // 向きの差が 2^{-40} より近い所は、座標の丸めで飛び飛びになる
            let points: Vec<(usize, Point, f64)> = at(&(0..=40).map(|j| root + side * f64::from(-j).exp2()).collect::<Vec<_>>())
                .into_iter()
                .enumerate()
                .filter_map(|(j, p)| p.map(|(u, t)| (j, u, t)))
                .collect();
            let x: Vec<Point> = points.iter().map(|(_, u, t)| step(&c.z, u, *t)).collect();
            let e = self.bodies(&x);
            // 使える点だけを、遠いほうから
            let run: Vec<(usize, f64)> = (0..x.len()).filter(|&i| e[i].is_finite() && self.usable(&x[i], e[i]).is_some()).map(|i| (points[i].0, e[i])).collect();
            if let [.., (far, _)] = run.as_slice() {
                let tail: Vec<f64> = run.iter().rev().take(9).rev().map(|r| r.1.abs()).collect();
                let up: Vec<f64> = tail.windows(2).map(|w| w[1] - w[0]).collect();
                // 半分ずつ近づくごとの増え方が衰えない（ln も）。0 でない有限の値に落ち着くものは衰える
                if crossing && tail.len() == 9 && *far >= 18 && up.iter().all(|u| *u > 1e-9 * tail[8]) && up.windows(2).all(|w| w[1] >= 0.8 * w[0]) {
                    pole[usize::from(run[run.len() - 1].1 < 0.0)] = true;
                }
            }
            out.extend(points.into_iter().map(|(_, u, t)| (u, t)));
        }
    }

    /// 線・面に並ぶ中心の上へ戻す（$q = q_0$ へ、傾きの向きに）
    fn onto(&self, z: &Point) -> Option<(Point, Point)> {
        if self.lefts.len() != 1 || self.targets[0].is_infinite() {
            return None;
        }
        let q = |x: &[Point]| -> Vec<f64> { self.values(&self.lefts[0], x).into_iter().map(|q| q - self.targets[0]).collect() };
        let mut z = z.clone();
        let mut slope = vec![0.0; self.n];
        for _ in 0..60 {
            let mut at = vec![z.clone()];
            let h: Vec<f64> = z.iter().map(|v| 1e-6 * (1.0 + v.abs())).collect();
            for i in 0..self.n {
                for s in [h[i], -h[i]] {
                    let mut y = z.clone();
                    y[i] += s;
                    at.push(y);
                }
            }
            let v = q(&at);
            let g: Point = (0..self.n).map(|i| (v[1 + 2 * i] - v[2 + 2 * i]) / (2.0 * h[i])).collect();
            let r = g.iter().map(|g| g * g).sum::<f64>();
            if !(r > 0.0 && r.is_finite()) {
                break;
            }
            slope = unit(&g);
            let to: Point = z.iter().zip(&g).map(|(z, g)| z - v[0] * g / r).collect();
            let moved = to.iter().zip(&z).any(|(a, b)| (a - b).abs() > 1e-15 * (1.0 + b.abs()));
            z = to;
            if !moved {
                break;
            }
        }
        let wide = 1e-9 * (1.0 + z.iter().fold(0.0, |m: f64, v| m.max(v.abs())));
        self.descend(&z, wide).map(|(z, _)| (z, slope))
    }

    /// 線・面に並ぶ中心の上を歩いて、値の良い所へ。比べるのは、中心から $q$ の傾きの向きに出た点どうし（向きをそろえないと、
    /// 段の幅のうちの動きが、中心の動きを隠す）。着いた所と、歩く前の点の良いほう
    fn walk(&mut self, from: Point, found: Found, which: usize, d: f64) -> Found {
        let sign = SIGNS[which];
        let bare = |z: &Point| Center { z: z.clone(), far: false, dirs: Vec::new(), scan: Vec::new(), track: [Vec::new(), Vec::new()] };
        let try_at = |z: &Point, t: f64| -> Option<(Point, Found)> {
            let (z, slope) = self.onto(z)?;
            let us: Vec<Point> = [1.0, -1.0].iter().map(|s| slope.iter().map(|v| s * v).collect::<Point>()).filter(|u| u.iter().any(|v| *v != 0.0)).collect();
            let list: Vec<(Point, f64)> = self.settle(&bare(&z), us, t, d).into_iter().flatten().collect();
            let f = self.best(&bare(&z), &list, sign)?;
            Some((z, f))
        };
        let size = |z: &Point| z.iter().fold(1.0f64, |m, v| m.max(v.abs()));
        let here = try_at(&from, found.t).map(|(z, f)| (0.5 * size(&z), z, f));
        // 前の段で着いた所のほうが良ければ、そこから
        let before = self.walker[which].clone().and_then(|(w, stride)| try_at(&w, found.t).map(|(z, f)| (stride, z, f)));
        let better = |a: &f64, b: &f64| (sign * a).total_cmp(&(sign * b));
        let Some((mut h, mut z, mut now)) = here.into_iter().chain(before).max_by(|a, b| better(&a.2.end.e, &b.2.end.e)) else { return found };
        // 歩幅を倍にしながら続けて良くなった値と、その向き
        let mut run = vec![now.end.e];
        let mut began = size(&z);
        let mut ahead = None;
        for _ in 0..80 {
            if h <= 1e-9 * size(&z) {
                break;
            }
            let moves: Vec<(usize, Option<(Point, Found)>)> = (0..2 * self.n)
                .map(|m| {
                    let mut y = z.clone();
                    y[m / 2] += if m % 2 == 0 { h } else { -h };
                    (m, try_at(&y, now.t))
                })
                .collect();
            // 前と同じ向きの先が、座標の丸めで段に入れなくなった
            let wall = ahead.is_some_and(|a: usize| moves[a].1.is_none());
            let best = moves.into_iter().filter_map(|(m, f)| Some((m, f?))).max_by(|a, b| better(&a.1.1.end.e, &b.1.1.end.e));
            let best = best.filter(|(_, (_, f))| sign * (f.end.e - now.end.e) > 1e-12 * now.end.e.abs());
            // 倍々に歩いて、値の増え方が衰えない（x や ln x。arctan x は衰える）まま外へ出て行き止まりなら、限りなく大きい。
            // 遠くから戻る途中（−x² が 0 に近づく）は、行き止まりでも言わない
            let up: Vec<f64> = run.windows(2).map(|w| sign * (w[1] - w[0])).collect();
            let rising = up.len() >= 5 && up[up.len() - 4..].windows(2).all(|w| w[1] >= 0.8 * w[0]);
            let outward = size(&z) >= 8.0 * began && sign * now.end.e > 0.0;
            if rising && outward && ((wall && best.is_none()) || size(&z) > 1e9) {
                now.end.e = sign * f64::INFINITY;
                self.walker[which] = None;
                return now;
            }
            match best {
                Some((m, (y, f))) => {
                    (z, now) = (y, f);
                    run.push(now.end.e);
                    ahead = Some(m);
                    h *= 2.0;
                }
                None => {
                    h *= 0.5;
                    run = vec![now.end.e];
                    began = size(&z);
                    ahead = None;
                }
            }
        }
        self.walker[which] = Some((z.clone(), (h * 64.0).min(size(&z))));
        if better(&found.end.e, &now.end.e).is_ge() { found } else { now }
    }

    /// 中心から出る何本かの半直線の上の極限（[`limit`]）が、どれも同じ有限の値なら、その値
    pub fn along(&self) -> Option<f64> {
        let mut found = Vec::new();
        for c in &self.centers {
            let picked: Vec<usize> = (0..c.dirs.len()).filter(|&i| Self::bracket(c, i, 0.35).is_some()).collect();
            for &i in picked.iter().step_by(picked.len().div_ceil(8).max(1)) {
                let (_, t) = Self::bracket(c, i, 0.35)?;
                let list = |scale: f64| -> Vec<f64> {
                    let at: Vec<Point> = (0..limit::STEPS as i32)
                        .map(|k| step(&c.z, &c.dirs[i], if c.far { t * scale * f64::from(k).exp2() } else { t * scale * f64::from(-k).exp2() }))
                        .collect();
                    self.bodies(&at)
                };
                if let limit::Behavior::Value(v) = limit::behavior_of(&list(1.0), &list(181.0 / 128.0)) {
                    if v.is_finite() {
                        found.push(v);
                    }
                }
            }
        }
        found.sort_by(f64::total_cmp);
        let v = *found.get(found.len() / 2)?;
        found.iter().all(|w| (w - v).abs() <= 1e-6 * v.abs().max(self.scale)).then_some(v)
    }
}

/// 最大を探す向き・最小を探す向き
const SIGNS: [f64; 2] = [1.0, -1.0];

/// 0 になると中身が限りなく大きくなりうる式: 割る式・負のべきの底・$\ln$ の中・$\tan$ などの分母
fn denominators(body: &Expr) -> Vec<Expr> {
    let found = std::cell::RefCell::new(Vec::new());
    body.rewrite(&|e| {
        let of = match e {
            Expr::Bin(BinOp::Div, _, b) => Some((**b).clone()),
            Expr::Bin(BinOp::Pow, a, p) if matches!(&**p, Expr::Num(v) if *v < 0.0) || matches!(&**p, Expr::Neg(_)) => Some((**a).clone()),
            Expr::Call(Func::Ln | Func::Log10, a) => a.first().cloned(),
            Expr::Call(Func::Tan | Func::Sec, a) => Some(Expr::Call(Func::Cos, a.clone())),
            Expr::Call(Func::Cot | Func::Csc, a) => Some(Expr::Call(Func::Sin, a.clone())),
            _ => None,
        };
        let mut list = found.borrow_mut();
        if let Some(d) = of.filter(|d| !matches!(d, Expr::Num(_) | Expr::Const(_)) && !list.contains(d)) {
            list.push(d);
        }
        None
    });
    found.into_inner()
}

impl Nearby for Points {
    fn shell(&mut self, k: usize) -> Result<Option<Shell>, String> {
        let d = delta(k);
        let looks: Vec<Option<Look>> = (0..self.centers.len()).map(|j| self.look(j, d)).collect();
        let mut ends = Vec::with_capacity(2);
        for (which, sign) in SIGNS.into_iter().enumerate() {
            let better = |a: &Found, b: &Found| (sign * a.end.e).total_cmp(&(sign * b.end.e));
            let seen = looks.iter().enumerate().filter_map(|(j, l)| Some((j, l.as_ref()?)));
            let best = if self.many {
                // 線・面に並ぶ: 一番良い中心だけから登り、中心も動かす
                let Some((j, l)) = seen.max_by(|(_, a), (_, b)| a.pole[which].cmp(&b.pole[which]).then(better(&a.first[which], &b.first[which]))) else { return Ok(None) };
                let found = self.refine(j, l, which, d);
                if found.end.e.is_infinite() || self.centers[j].far {
                    found
                } else {
                    // 一番良い中心からと、原点に近い中心から（遠くまで歩く余地がある）
                    let near = self.centers[0].z.clone();
                    let found = self.walk(self.centers[j].z.clone(), found, which, d);
                    if found.end.e.is_infinite() || j == 0 { found } else { self.walk(near, found, which, d) }
                }
            } else {
                let all: Vec<Found> = seen.collect::<Vec<_>>().into_iter().map(|(j, l)| self.refine(j, l, which, d)).collect();
                let Some(f) = all.into_iter().max_by(better) else { return Ok(None) };
                f
            };
            if best.end.e.is_finite() && k <= 6 {
                self.scale = self.scale.max(best.end.e.abs());
            }
            ends.push(best.end);
        }
        let lo = ends.pop();
        Ok(ends.pop().zip(lo).map(|(hi, lo)| Shell { k, lo, hi }))
    }
}

fn step(z: &[f64], u: &[f64], t: f64) -> Point {
    z.iter().zip(u).map(|(z, u)| z + t * u).collect()
}

/// 図に描く、近さがちょうど δ の線（δ ごと。点は変数の順、切れ目は `NaN`）。1 変数なら、その点の並び。
/// 中心が 1 点か無限遠なら、中心から出る半直線の上の点をつなぐ。線・面に並ぶなら、範囲 `window` のマス目の等高線
pub fn contour(p: &Points, deltas: &[f64], window: [f64; 4]) -> Vec<Vec<Point>> {
    let gap = vec![f64::NAN; p.n];
    if p.n == 2 && (p.many || p.centers.len() > 1) {
        return grid(p, deltas, window);
    }
    const TURN: usize = 180;
    let dirs: Vec<Point> = if p.n == 1 { vec![vec![1.0], vec![-1.0]] } else { (0..=TURN).map(|k| k as f64 * std::f64::consts::TAU / TURN as f64).map(|a| vec![a.cos(), a.sin()]).collect() };
    let around: Vec<Center> = p.centers.iter().map(|c| p.with_scan(c.z.clone(), c.far, dirs.clone())).collect();
    deltas
        .iter()
        .map(|&d| {
            let mut out: Vec<Point> = Vec::new();
            for c in &around {
                let mut span: Vec<Option<(f64, f64)>> = (0..dirs.len()).map(|i| Points::bracket(c, i, d)).collect();
                let mut ends = vec![(f64::NAN, f64::NAN); dirs.len()];
                let mut at = vec![gap.clone(); dirs.len()];
                for round in 0..24 {
                    let t: Vec<f64> = span
                        .iter()
                        .zip(&ends)
                        .map(|(s, (a, b))| {
                            let Some((t0, t1)) = s else { return f64::NAN };
                            let w = (d.ln() - a.ln()) / (b.ln() - a.ln());
                            let w = if round % 4 != 3 && w.is_finite() { w.clamp(0.001, 0.999) } else { 0.5 };
                            (t0.ln() + w * (t1.ln() - t0.ln())).exp()
                        })
                        .collect();
                    at = dirs.iter().zip(&t).map(|(u, &t)| step(&c.z, u, t)).collect();
                    for (i, (g, _)) in p.gaps(&at).into_iter().enumerate() {
                        let Some((t0, t1)) = &mut span[i] else { continue };
                        if g < d {
                            (*t0, ends[i].0) = (t[i], g);
                        } else {
                            (*t1, ends[i].1) = (t[i], g);
                        }
                    }
                }
                out.extend(at.into_iter().map(|x| if x.iter().all(|v| v.is_finite()) { x } else { gap.clone() }));
                if p.n == 2 {
                    out.push(gap.clone());
                }
            }
            out
        })
        .collect()
}

/// マス目の等高線（2 変数）
fn grid(p: &Points, deltas: &[f64], [x0, x1, y0, y1]: [f64; 4]) -> Vec<Vec<Point>> {
    const N: usize = 140;
    let x = |i: usize| x0 + (x1 - x0) * i as f64 / N as f64;
    let y = |j: usize| y0 + (y1 - y0) * j as f64 / N as f64;
    let at: Vec<Point> = (0..=N).flat_map(|j| (0..=N).map(move |i| vec![x(i), y(j)])).collect();
    let g = p.gaps(&at);
    // 近さに q − q₀ の符号を付けると、線をまたぐ所でもなめらか
    let v: Vec<f64> = g.iter().map(|(d, s)| if d.is_finite() { d * if *s < 0.0 { -1.0 } else { 1.0 } } else { f64::NAN }).collect();
    let id = |i: usize, j: usize| j * (N + 1) + i;
    deltas
        .iter()
        .map(|&d| {
            let mut out = Vec::new();
            for level in [d, -d] {
                for j in 0..N {
                    for i in 0..N {
                        for tri in [[id(i, j), id(i + 1, j), id(i + 1, j + 1)], [id(i, j), id(i + 1, j + 1), id(i, j + 1)]] {
                            let cut: Vec<Point> = [(0, 1), (1, 2), (2, 0)]
                                .into_iter()
                                .filter_map(|(a, b)| {
                                    let (a, b) = (tri[a], tri[b]);
                                    let (u, w) = (v[a] - level, v[b] - level);
                                    (u.is_finite() && w.is_finite() && (u < 0.0) != (w < 0.0)).then(|| {
                                        let s = u / (u - w);
                                        at[a].iter().zip(&at[b]).map(|(p, q)| p + s * (q - p)).collect()
                                    })
                                })
                                .collect();
                            if let [a, b] = cut.as_slice() {
                                out.extend([a.clone(), b.clone(), vec![f64::NAN; 2]]);
                            }
                        }
                    }
                }
            }
            out
        })
        .collect()
}
