//! 2 つの複素数の多項式の等式 $\sum_ja_jz^{m_j}w^{n_j}=0$ の、対数の絶対値の平面と偏角の平面での像。
//!
//! 格子の点が中かを調べるのではなく、縦の列ごとに、像の区間の両端を数として出す:
//!
//! - **対数の像**: 横 $u=\ln|z|$ を決めると、$z=e^{u+i\theta}$ の円の上で $w$ の根が動く。根の大きさを小さい順に並べた $m_1(\theta)\le\dots\le m_d(\theta)$ は、
//!   どれも $\theta$ の連続な関数なので、列は $[\min m_k,\max m_k]$ の合併にちょうど等しい。最小・最大は黄金分割で詰める
//! - **偏角の像**: 横 $\theta=\arg z$ を決めると、$z=re^{i\theta}$ の半直線の上で根の偏角が動く。根を 1 歩ずつ追い、通った弧の合併が列になる
//! - 列と列の間は、同じ数の区間がまっすぐつながるまで割る（[`sweep`]）。割り切れない所（区間が現れる・分かれる所）は、決めた幅で止める
//!
//! 時計は読まない（使う側が [`Sweep`] を 1 列ずつ進める）

use crate::matrices::Z;
use std::f64::consts::{PI, TAU};

fn add(a: Z, b: Z) -> Z {
    (a.0 + b.0, a.1 + b.1)
}

fn sub(a: Z, b: Z) -> Z {
    (a.0 - b.0, a.1 - b.1)
}

fn mul(a: Z, b: Z) -> Z {
    (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0)
}

fn div(a: Z, b: Z) -> Z {
    let k = b.0.abs().max(b.1.abs());
    let (c, d) = (b.0 / k, b.1 / k);
    let n = c * c + d * d;
    ((a.0 * c + a.1 * d) / n / k, (a.1 * c - a.0 * d) / n / k)
}

fn abs(a: Z) -> f64 {
    a.0.hypot(a.1)
}

fn arg(a: Z) -> f64 {
    a.1.atan2(a.0)
}

/// $re^{i\theta}$
fn polar(r: f64, t: f64) -> Z {
    (r * t.cos(), r * t.sin())
}

/// 項 1 つ $az^mw^n$（指数は負でもよい）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Term {
    pub a: Z,
    pub m: i32,
    pub n: i32,
}

/// 多項式の等式。0 の項は持たない
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Curve {
    pub terms: Vec<Term>,
    /// $w$ によらず成り立つ $z$（縦の直線）
    lines: Vec<Z>,
    /// 縦の直線の因数を割った残りの項。列の計算はこちらで（$z$ がその値のとき 0/0 にならない）
    rest: Vec<Term>,
    low: i32,
    /// $w$ の次数の幅
    d: usize,
}

/// 係数の並び（低い次数から）の根。0 と ∞ も数に入れて、いつも `c.len() - 1` 個（∞ は `(∞, 0)`）
fn solve(c: &[Z], out: &mut Vec<Z>) {
    out.clear();
    let n = c.len() - 1;
    let top = c.iter().map(|a| abs(*a)).fold(0.0, f64::max);
    if top == 0.0 {
        out.resize(n, (f64::NAN, 0.0));
        return;
    }
    let zero = |a: Z| abs(a) == 0.0;
    let from = c.iter().position(|a| !zero(*a)).unwrap_or(0);
    let to = c.iter().rposition(|a| !zero(*a)).unwrap_or(0);
    out.resize(from, (0.0, 0.0));
    let c = &c[from..=to];
    let d = c.len() - 1;
    match d {
        0 => {}
        1 => out.push(div((-c[0].0, -c[0].1), c[1])),
        2 => {
            // 桁落ちしない側の根を先に
            let (p, q) = (div(c[1], c[2]), div(c[0], c[2]));
            let h = (-p.0 / 2.0, -p.1 / 2.0);
            let e = sub(mul(h, h), q);
            let r = abs(e);
            let s = {
                let re = ((r + e.0.abs()) / 2.0).sqrt();
                let im = if re == 0.0 { 0.0 } else { e.1.abs() / (2.0 * re) };
                let (re, im) = if e.0 >= 0.0 { (re, im) } else { (im, re) };
                (re, if e.1 < 0.0 { -im } else { im })
            };
            let (x, y) = (add(h, s), sub(h, s));
            let big = if abs(x) >= abs(y) { x } else { y };
            out.push(big);
            out.push(if abs(big) == 0.0 { (0.0, 0.0) } else { div(q, big) });
        }
        _ => many(c, out),
    }
    out.resize(n, (f64::INFINITY, 0.0));
}

/// 3 次から上: 初めの値は、係数の大きさの折れ線（上に凸な包）から。全部の根を同時に直す（Aberth）
fn many(c: &[Z], out: &mut Vec<Z>) {
    let d = c.len() - 1;
    let logs: Vec<f64> = c.iter().map(|a| abs(*a).ln()).collect();
    let mut hull: Vec<usize> = Vec::new();
    for k in (0..=d).filter(|k| logs[*k].is_finite()) {
        while hull.len() >= 2 {
            let (a, b) = (hull[hull.len() - 2], hull[hull.len() - 1]);
            if (logs[b] - logs[a]) * (k - a) as f64 <= (logs[k] - logs[a]) * (b - a) as f64 {
                hull.pop();
            } else {
                break;
            }
        }
        hull.push(k);
    }
    let mut z: Vec<Z> = Vec::with_capacity(d);
    for (e, w) in hull.windows(2).enumerate() {
        let n = w[1] - w[0];
        let r = ((logs[w[0]] - logs[w[1]]) / n as f64).exp();
        z.extend((0..n).map(|k| polar(r, TAU * k as f64 / n as f64 + 0.7 + e as f64)));
    }
    let mut done = vec![false; d];
    for _ in 0..200 {
        for k in 0..d {
            if done[k] {
                continue;
            }
            // 大きい根は逆さまの多項式で計算する（あふれないように）
            let x = z[k];
            let turned = abs(x) > 1.0;
            let t = if turned { div((1.0, 0.0), x) } else { x };
            let (mut p, mut q, mut size) = ((0.0, 0.0), (0.0, 0.0), 0.0);
            for j in 0..=d {
                let a = if turned { c[j] } else { c[d - j] };
                q = add(mul(q, t), p);
                p = add(mul(p, t), a);
                size = size * abs(t) + abs(a);
            }
            if abs(p) <= 1e-15 * size {
                done[k] = true;
                continue;
            }
            // 比 P/P′（逆さまなら P(x) = x^d R(1/x) から）
            let newton = if turned {
                let back = sub((d as f64 * p.0, d as f64 * p.1), mul(t, q));
                div(mul(x, p), back)
            } else {
                div(p, q)
            };
            let mut pull = (0.0, 0.0);
            for j in (0..d).filter(|j| *j != k) {
                let gap = sub(x, z[j]);
                if abs(gap) > 0.0 {
                    pull = add(pull, div((1.0, 0.0), gap));
                }
            }
            let step = div(newton, sub((1.0, 0.0), mul(newton, pull)));
            if !(step.0.is_finite() && step.1.is_finite()) {
                z[k] = mul(x, (1.0 + 1e-3, 1e-3));
                continue;
            }
            z[k] = sub(x, step);
            done[k] = abs(step) <= 1e-15 * abs(x);
        }
        if done.iter().all(|d| *d) {
            break;
        }
    }
    out.extend(z);
}

/// 関数の最大を `[a, b]` の中で詰める（山が 1 つ。Brent: なめらかな山は放物線で、とがった山は黄金分割で）。(所, 値)
fn climb(f: &mut dyn FnMut(f64) -> f64, mut a: f64, mut b: f64) -> (f64, f64) {
    const G: f64 = 0.381_966_011_250_105_1;
    let mut x = a + G * (b - a);
    let mut fx = f(x);
    let ((mut w, mut fw), (mut v, mut fv)) = ((x, fx), (x, fx));
    let (mut d, mut e) = (0.0f64, 0.0f64);
    for _ in 0..100 {
        let m = (a + b) / 2.0;
        // なめらかな山の値の誤差は幅の 2 乗。とがった山でも 1e-10 まで
        let tol = 1e-10 * (1.0 + x.abs());
        if (x - m).abs() <= 2.0 * tol - (b - a) / 2.0 {
            break;
        }
        // 3 点がもう同じ値なら、丸めの底
        if e != 0.0 && w != x && v != x && w != v && fx - fw <= 1e-15 * (1.0 + fx.abs()) && fx - fv <= 1e-15 * (1.0 + fx.abs()) {
            break;
        }
        let mut golden = true;
        if e.abs() > tol {
            let r = (x - w) * (fx - fv);
            let q = (x - v) * (fx - fw);
            let mut p = (x - v) * q - (x - w) * r;
            let mut q = 2.0 * (q - r);
            if q > 0.0 {
                p = -p;
            }
            q = q.abs();
            let old = e;
            if p.is_finite() && q.is_finite() && p.abs() < (0.5 * q * old).abs() && p > q * (a - x) && p < q * (b - x) {
                e = d;
                d = p / q;
                golden = false;
            }
        }
        if golden {
            e = if x < m { b - x } else { a - x };
            d = G * e;
        }
        let u = if d.abs() >= tol { x + d } else { x + tol.copysign(d) };
        let fu = f(u);
        if fu >= fx {
            if u >= x { a = x } else { b = x }
            ((v, fv), (w, fw), (x, fx)) = ((w, fw), (x, fx), (u, fu));
        } else {
            if u < x { a = u } else { b = u }
            if fu >= fw || w == x {
                ((v, fv), (w, fw)) = ((w, fw), (u, fu));
            } else if fu >= fv || v == x || v == w {
                (v, fv) = (u, fu);
            }
        }
    }
    (x, fx)
}

/// 解 1 つ $(z,w)$。`double`: 縁の上で、2 つの解が 1 つに重なったもの
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Solution {
    pub z: Z,
    pub w: Z,
    pub double: bool,
}

/// 点の上の解
#[derive(Debug, Clone, PartialEq)]
pub enum Over {
    Points(Vec<Solution>),
    /// 曲線になる（限りなく多い）
    Endless,
}

/// 区間 [下, 上]。偏角なら下は $(-\pi,\pi]$、上は下 + 弧の長さ
pub type Span = [f64; 2];

impl Curve {
    /// 同じ指数の項をまとめる。打ち消し合って丸めの分だけ残った項は 0 とみなす
    pub fn new(terms: &[Term]) -> Curve {
        let mut out: Vec<(Term, f64)> = Vec::new();
        for t in terms {
            match out.iter_mut().find(|o| (o.0.m, o.0.n) == (t.m, t.n)) {
                Some(o) => {
                    o.0.a = add(o.0.a, t.a);
                    o.1 = o.1.max(abs(t.a));
                }
                None => out.push((*t, abs(t.a))),
            }
        }
        let mut terms: Vec<Term> = out.into_iter().filter(|(t, size)| abs(t.a) > 1e-14 * size).map(|o| o.0).collect();
        terms.sort_by_key(|t| (t.m + t.n, t.n));
        let low = terms.iter().map(|t| t.n).min().unwrap_or(0);
        let high = terms.iter().map(|t| t.n).max().unwrap_or(0);
        let mut out = Curve { rest: terms.clone(), terms, lines: Vec::new(), low, d: (high - low) as usize };
        // 重なった因数もあるので、無くなるまで割る
        while let Some(z) = out.shared().first().copied() {
            out.rest = (0..=out.d as i32).flat_map(|k| out.without(out.low + k, z)).collect();
            if !out.lines.iter().any(|s| abs(sub(*s, z)) <= 1e-6 * abs(z)) {
                out.lines.push(z);
            }
        }
        out
    }

    /// $w^n$ の係数を $z-z_0$ で割った項
    fn without(&self, n: i32, z0: Z) -> Vec<Term> {
        let c = self.in_z(n);
        let from = self.rest.iter().filter(|t| t.n == n).map(|t| t.m).min().unwrap_or(0);
        let mut carry = (0.0, 0.0);
        let mut out = Vec::new();
        for k in (1..c.len()).rev() {
            carry = add(c[k], mul(carry, z0));
            if abs(carry) > 0.0 {
                out.push(Term { a: carry, m: from + k as i32 - 1, n });
            }
        }
        out
    }

    /// $z$ と $w$ を入れ替えたもの
    pub fn swapped(&self) -> Curve {
        Curve::new(&self.terms.iter().map(|t| Term { a: t.a, m: t.n, n: t.m }).collect::<Vec<_>>())
    }

    pub fn is_real(&self) -> bool {
        self.terms.iter().all(|t| t.a.1 == 0.0)
    }

    /// $w^n$ の係数（$z$ の多項式）の並び。指数の低い方から、間の 0 も入れる
    fn in_z(&self, n: i32) -> Vec<Z> {
        let own = || self.rest.iter().filter(move |t| t.n == n);
        let (Some(a), Some(b)) = (own().map(|t| t.m).min(), own().map(|t| t.m).max()) else { return Vec::new() };
        (a..=b).map(|m| own().find(|t| t.m == m).map_or((0.0, 0.0), |t| t.a)).collect()
    }

    /// $w$ の係数のどれもが 0 になる $z\ne0$（等式が $w$ によらず成り立つ、縦の直線）
    pub fn upright(&self) -> Vec<Z> {
        self.lines.clone()
    }

    /// 残りの項の、縦の直線
    fn shared(&self) -> Vec<Z> {
        let mut parts = (0..=self.d as i32).map(|k| self.in_z(self.low + k)).filter(|c| !c.is_empty()).collect::<Vec<_>>();
        parts.sort_by_key(Vec::len);
        let Some(first) = parts.first() else { return Vec::new() };
        let mut out = Vec::new();
        solve(first, &mut out);
        let mut seen: Vec<Z> = Vec::new();
        for z in out {
            let all = parts.iter().all(|c| {
                let (p, size) = c.iter().rev().fold(((0.0, 0.0), 0.0), |(p, s), a| (add(mul(p, z), *a), s * abs(z) + abs(*a)));
                abs(p) <= 1e-7 * size
            });
            if all && !seen.iter().any(|s| abs(sub(*s, z)) <= 1e-6 * abs(z)) {
                seen.push(z);
            }
        }
        seen
    }

    /// $z$（対数の大きさと偏角）での根 $w=e^{\sigma}\omega$ の $\omega$ を `out` に入れ、$\sigma$ を返す。大きさは [`solve`] の約束のとおり。
    /// $\sigma$ は両端の係数がつり合う所（$z$ がとても大きいか小さいときに、係数があふれたり 0 に落ちたりしないように）
    fn roots(&self, u: f64, t: f64, c: &mut Vec<Z>, out: &mut Vec<Z>) -> f64 {
        c.clear();
        c.resize(self.d + 1, (0.0, 0.0));
        let size = |x: &Term| abs(x.a).ln() + x.m as f64 * u;
        let end = |n: i32| self.rest.iter().filter(|x| x.n == n).map(size).fold(f64::NEG_INFINITY, f64::max);
        let sigma = if self.d == 0 { 0.0 } else { (end(self.low) - end(self.low + self.d as i32)) / self.d as f64 };
        let part = |x: &Term| x.m as f64 * u + (x.n - self.low) as f64 * sigma;
        let scale = self.rest.iter().map(|x| abs(x.a).ln() + part(x)).fold(f64::NEG_INFINITY, f64::max);
        for x in &self.rest {
            let k = polar((part(x) - scale).exp(), x.m as f64 * t);
            let at = &mut c[(x.n - self.low) as usize];
            *at = add(*at, mul(x.a, k));
        }
        solve(c, out);
        sigma
    }

    /// 調べ始める角の数（$z$・$w$ の次数の幅から）
    fn rounds(&self) -> usize {
        let m = self.terms.iter().map(|t| t.m).max().unwrap_or(0) - self.terms.iter().map(|t| t.m).min().unwrap_or(0);
        32.max(12 * (m as usize + self.d))
    }

    /// 大きさの順に並べた、根の大きさの対数
    fn sizes(&self, u: f64, t: f64, work: &mut Work) {
        let sigma = self.roots(u, t, &mut work.c, &mut work.w);
        work.m.clear();
        work.m.extend(work.w.iter().map(|w| abs(*w).ln() + sigma));
        work.m.sort_by(f64::total_cmp);
    }

    /// 円の上の標本: 角と、並べた大きさ。端の係数（$w$ の最高次・定数項）の根の偏角も入れる（そこで細くとがる）
    fn ring(&self, u: f64, more: usize, work: &mut Work) -> Vec<(f64, Vec<f64>)> {
        let n = self.rounds() * more;
        let mut angles: Vec<f64> = (0..n).map(|k| TAU * k as f64 / n as f64).collect();
        angles.extend(self.ends().iter().map(|z| arg(*z).rem_euclid(TAU)));
        angles.sort_by(f64::total_cmp);
        angles.dedup_by(|a, b| (*a - *b).abs() < 1e-12);
        angles
            .into_iter()
            .map(|t| {
                self.sizes(u, t, work);
                (t, work.m.clone())
            })
            .collect()
    }

    /// 対数の像の、横が `u` の列（重ならない区間。下から）
    pub fn column(&self, u: f64) -> Vec<Span> {
        merged(self.bands(u))
    }

    /// 大きさの順に $k$ 番目の根の、$[\min,\max]$（$k=0,\dots,d-1$）
    pub fn bands(&self, u: f64) -> Vec<Span> {
        let mut work = Work::default();
        let ring = self.ring(u, 1, &mut work);
        let n = ring.len();
        (0..self.d)
            .map(|k| {
                let end = |sign: f64, work: &mut Work| {
                    let at = |i: usize| sign * ring[i % n].1[k];
                    let best = (0..n).map(at).fold(f64::NEG_INFINITY, f64::max);
                    let mut top = best;
                    for i in 0..n {
                        let (a, b, c) = (at(i + n - 1), at(i), at(i + 1));
                        // 山の標本だけ。隣との差の 2 倍を足しても届かない山は、いちばん上にならない
                        let near = (b - a).max(b - c);
                        if b < a || b < c || !b.is_finite() || b + 2.0 * near.min(1e300) + 1e-12 < best {
                            continue;
                        }
                        let from = if i == 0 { ring[n - 1].0 - TAU } else { ring[i - 1].0 };
                        let to = if i + 1 == n { ring[0].0 + TAU } else { ring[i + 1].0 };
                        if near == 0.0 {
                            continue;
                        }
                        let mut f = |t: f64| {
                            self.sizes(u, t, work);
                            let v = sign * work.m[k];
                            if v.is_nan() { f64::NEG_INFINITY } else { v }
                        };
                        top = top.max(climb(&mut f, from, to).1);
                    }
                    sign * top
                };
                [end(-1.0, &mut work), end(1.0, &mut work)]
            })
            .collect()
    }

    /// 対数の像の点 $(u,v)$ の上の解の全部
    pub fn over(&self, u: f64, v: f64) -> Over {
        const NEAR: f64 = 1e-9;
        if self.upright().iter().any(|z| (abs(*z).ln() - u).abs() <= NEAR) {
            return Over::Endless;
        }
        let mut work = Work::default();
        let ring = self.ring(u, 8, &mut work);
        let n = ring.len();
        let mut found: Vec<Solution> = Vec::new();
        let mut spare = Work::default();
        for k in 0..self.d {
            let at = |i: usize| ring[i % n].1[k] - v;
            if (0..n).filter(|i| at(*i).abs() <= 1e-11).count() * 4 > n {
                return Over::Endless;
            }
            let angle = |i: usize| ring[i % n].0 + TAU * (i / n) as f64;
            let mut value = |t: f64| {
                self.sizes(u, t, &mut work);
                work.m[k] - v
            };
            // 標本の間の山と谷も入れて、符号の変わる所を数える
            let mut path: Vec<(f64, f64)> = Vec::with_capacity(n + 8);
            for i in 1..=n {
                let (a, b, c) = (at(i - 1), at(i), at(i + 1));
                let sign = if b >= a && b >= c { 1.0 } else { -1.0 };
                let turn = (b >= a && b >= c) || (b <= a && b <= c);
                if turn && b.is_finite() && b.abs() <= 2.0 * (b - a).abs().max((b - c).abs()) + 1e-6 {
                    let (t, y) = climb(&mut |t| sign * value(t), angle(i - 1), angle(i + 1));
                    path.push((t, sign * y));
                } else {
                    path.push((angle(i), b));
                }
            }
            path.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut take = |t: f64, double: bool, work: &mut Work| {
                let sigma = self.roots(u, t, &mut work.c, &mut work.w).exp();
                work.w.iter_mut().for_each(|w| *w = (w.0 * sigma, w.1 * sigma));
                let Some(w) = work.w.iter().copied().min_by(|a, b| (abs(*a).ln() - v).abs().total_cmp(&(abs(*b).ln() - v).abs())) else { return };
                // 同じ大きさの根が 2 つ以上なら、どれも解
                for w in work.w.iter().filter(|x| (abs(**x).ln() - abs(w).ln()).abs() < 1e-9) {
                    let (z, w) = (polar(u.exp(), t), *w);
                    let same = |s: &Solution| abs(sub(s.z, z)) < 1e-5 * abs(z) && abs(sub(s.w, w)) < 1e-5 * abs(w);
                    match found.iter_mut().find(|s| same(s)) {
                        Some(s) => s.double |= double,
                        None => found.push(Solution { z, w, double }),
                    }
                }
            };
            let mut roots: Vec<(f64, bool)> = Vec::new();
            for i in 0..path.len() {
                let (mut a, mut b) = (path[i], path[(i + 1) % path.len()]);
                if i + 1 == path.len() {
                    b.0 += TAU;
                }
                if a.1.abs() <= NEAR {
                    roots.push((a.0, true));
                    continue;
                }
                if b.1.abs() <= NEAR || a.1 * b.1 > 0.0 || a.1.is_nan() || b.1.is_nan() {
                    continue;
                }
                for _ in 0..60 {
                    let t = (a.0 + b.0) / 2.0;
                    let y = value(t);
                    if y * a.1 > 0.0 { a = (t, y) } else { b = (t, y) }
                }
                roots.push(((a.0 + b.0) / 2.0, false));
            }
            for (t, near) in roots {
                // 片側の 2 点でも 0 のままなら、解は曲線になっている
                if near && [-1.0, 1.0].iter().any(|s| [3e-3, 1e-2].iter().all(|h| value(t + s * h).abs() <= 1e-11)) {
                    return Over::Endless;
                }
                // 標本の点がたまたま根の上なら、両側の符号が違う（重なっていない）
                let double = near && value(t - 1e-3) * value(t + 1e-3) > 0.0;
                take(t, double, &mut spare);
            }
        }
        found.sort_by(|a, b| arg(a.z).total_cmp(&arg(b.z)).then(arg(a.w).total_cmp(&arg(b.w))));
        Over::Points(found)
    }

    /// $w$ の最高次と定数項の係数の根 $z$（像の脚が縦に伸びる所）
    pub fn ends(&self) -> Vec<Z> {
        let mut out = Vec::new();
        for end in [self.low, self.low + self.d as i32] {
            let mut z = Vec::new();
            solve(&self.in_z(end), &mut z);
            out.extend(z);
        }
        out
    }

    /// 端の係数の根の、大きさの対数の範囲（この外では、像は細い脚だけ）
    fn reach(&self) -> f64 {
        let logs: Vec<f64> = self.rest.iter().map(|t| abs(t.a).ln()).collect();
        let wide = logs.iter().copied().fold(f64::NEG_INFINITY, f64::max) - logs.iter().copied().fold(f64::INFINITY, f64::min);
        wide.max(0.0) + (self.rest.len().max(1) as f64).ln() + 1.0
    }

    /// 半直線 $\arg z=\theta$ の上で根を追った道: 段ごとの $(\ln r,\omega)$（[`Curve::roots`] の $\omega$。偏角は根と同じ）。根の並びは隣の段とつながっている
    fn ray(&self, t: f64) -> Vec<(f64, Vec<Z>)> {
        let mut work = Work::default();
        let end = self.reach() + 34.0 * self.d.max(1) as f64;
        let at = |s: f64, work: &mut Work| {
            self.roots(s, t, &mut work.c, &mut work.w);
            work.w.clone()
        };
        // 真ん中は細かく、脚は粗く
        let core = self.reach();
        let n = 6 * self.rounds();
        let mut steps: Vec<f64> = (0..=n).map(|k| core * (2.0 * k as f64 / n as f64 - 1.0)).collect();
        let far = 40;
        steps.extend((1..=far).flat_map(|k| {
            let s = core + (end - core) * (k as f64 / far as f64).powi(2);
            [s, -s]
        }));
        steps.sort_by(f64::total_cmp);
        let mut out: Vec<(f64, Vec<Z>)> = vec![(steps[0], at(steps[0], &mut work))];
        for &goal in &steps[1..] {
            // 追えるまで半分に割る
            let mut stack = vec![goal];
            while let Some(&s) = stack.last() {
                let (from, before) = out.last().map(|o| (o.0, o.1.clone())).unwrap_or_default();
                let next = matched(&before, &at(s, &mut work));
                let calm = before.iter().zip(&next).all(|(a, b)| !(turn(*a, *b).abs() >= 0.35));
                if calm || s - from < 1e-7 {
                    out.push((s, next));
                    stack.pop();
                } else {
                    stack.push((from + s) / 2.0);
                }
            }
        }
        out
    }

    /// 偏角の像の、横が $\theta$ の列（重ならない弧。下の端は $(-\pi,\pi]$）
    pub fn fan(&self, t: f64) -> Vec<Span> {
        let path = self.ray(t);
        let mut spans: Vec<Span> = Vec::new();
        let mut work = Work::default();
        for k in 0..self.d {
            let mut now = arg(path[0].1[k]);
            let mut own = [now, now];
            let mut trail = vec![now];
            for w in path.windows(2) {
                let (a, b) = (w[0].1[k], w[1].1[k]);
                let by = turn(a, b);
                if by.abs() > 2.0 || !by.is_finite() {
                    // 0 か ∞ を通った: 偏角が跳ぶ（間は像に入らない）
                    spans.push(own);
                    now = arg(b);
                    own = [now, now];
                } else {
                    now += by;
                    own = [own[0].min(now), own[1].max(now)];
                }
                trail.push(now);
            }
            // 山と谷を詰める
            for i in 1..trail.len() - 1 {
                let (a, b, c) = (trail[i - 1], trail[i], trail[i + 1]);
                let sign = if b > a && b > c { 1.0 } else if b < a && b < c { -1.0 } else { continue };
                if (b - a).abs().max((b - c).abs()) > 1.0 || (b != own[0] && b != own[1] && sign * b + 0.1 < sign * own[usize::from(sign > 0.0)]) {
                    continue;
                }
                let near = path[i].1[k];
                let mut f = |s: f64| {
                    self.roots(s, t, &mut work.c, &mut work.w);
                    let w = work.w.iter().copied().min_by(|x, y| apart(near, *x).total_cmp(&apart(near, *y))).unwrap_or(near);
                    sign * (b + turn(near, w))
                };
                let (_, y) = climb(&mut f, path[i - 1].0, path[i + 1].0);
                let y = sign * y;
                own = [own[0].min(y), own[1].max(y)];
            }
            spans.push(own);
        }
        rounded(spans)
    }

    /// 偏角の像の点 $(\theta,\varphi)$ の上の解の全部
    pub fn along(&self, t: f64, phi: f64) -> Over {
        const NEAR: f64 = 1e-9;
        if self.upright().iter().any(|z| turn(polar(1.0, t), *z).abs() <= NEAR) {
            return Over::Endless;
        }
        let path = self.ray(t);
        let way = polar(1.0, phi);
        let mut found: Vec<Solution> = Vec::new();
        let mut work = Work::default();
        for k in 0..self.d {
            let off: Vec<f64> = path.iter().map(|p| turn(way, p.1[k])).collect();
            let inner = path.iter().zip(&off).filter(|(p, _)| p.0.abs() <= self.reach());
            if inner.clone().filter(|(_, o)| o.abs() <= 1e-11).count() > 3 {
                return Over::Endless;
            }
            for i in 0..off.len() - 1 {
                let (mut a, mut b) = ((path[i].0, off[i]), (path[i + 1].0, off[i + 1]));
                if a.1 * b.1 > 0.0 || (a.1 - b.1).abs() > 2.0 || a.1 == 0.0 {
                    continue;
                }
                let mut near = path[i].1[k];
                let mut sigma = 0.0;
                for _ in 0..60 {
                    let s = (a.0 + b.0) / 2.0;
                    sigma = self.roots(s, t, &mut work.c, &mut work.w);
                    near = work.w.iter().copied().min_by(|x, y| apart(near, *x).total_cmp(&apart(near, *y))).unwrap_or(near);
                    let y = turn(way, near);
                    if y * a.1 > 0.0 { a = (s, y) } else { b = (s, y) }
                }
                let z = polar(((a.0 + b.0) / 2.0).exp(), t);
                let near = (near.0 * sigma.exp(), near.1 * sigma.exp());
                // 0 や ∞ に近づくだけの脚は、解ではない
                if (a.0).abs() > self.reach() + 30.0 * self.d as f64 {
                    continue;
                }
                if !found.iter().any(|s| abs(sub(s.z, z)) < 1e-6 * abs(z) && abs(sub(s.w, near)) < 1e-6 * abs(near)) {
                    found.push(Solution { z, w: near, double: false });
                }
            }
        }
        found.sort_by(|a, b| abs(a.z).total_cmp(&abs(b.z)));
        Over::Points(found)
    }

    /// 項の指数の凸包の、内側（辺の上を除く）の整数の点の数。像の有限の穴の数は、これを超えない
    pub fn inner_points(&self) -> usize {
        let p: Vec<[i64; 2]> = self.terms.iter().map(|t| [t.m as i64, t.n as i64]).collect();
        let (Some(a), Some(b)) = (p.iter().map(|p| p[0]).min(), p.iter().map(|p| p[0]).max()) else { return 0 };
        let (c, d) = (p.iter().map(|p| p[1]).min().unwrap_or(0), p.iter().map(|p| p[1]).max().unwrap_or(0));
        // 内側 ⇔ その点を通るどの直線の両側にも項がある: 点から見た項の向きが、半周より広く囲む
        let inside = |x: i64, y: i64| {
            let mut t: Vec<f64> = p.iter().filter(|q| **q != [x, y]).map(|q| ((q[1] - y) as f64).atan2((q[0] - x) as f64)).collect();
            t.sort_by(f64::total_cmp);
            !t.is_empty() && (0..t.len()).all(|k| (t[(k + 1) % t.len()] - t[k] + if k + 1 == t.len() { TAU } else { 0.0 }) < PI - 1e-12)
        };
        (a..=b).flat_map(|x| (c..=d).map(move |y| (x, y))).filter(|(x, y)| inside(*x, *y)).count()
    }

    /// 像の有限の穴: ($u$ の範囲, いちばん縦に広い所の $u$, その $v$ の範囲)。`columns` 個の列を見て、山を詰める。細い穴は見落とすことがある
    pub fn holes(&self, columns: usize) -> Vec<Hole> {
        if self.inner_points() == 0 || self.d < 2 {
            return Vec::new();
        }
        // 触れ合う 2 つの根の大きさは、丸めの分だけ離れる
        const SHUT: f64 = 1e-9;
        let end = self.reach();
        let us: Vec<f64> = (0..=columns).map(|k| end * (2.0 * k as f64 / columns as f64 - 1.0)).collect();
        let all: Vec<Vec<Span>> = us.iter().map(|u| self.bands(*u)).collect();
        let gap = |b: &[Span], k: usize| b[k][0] - b[k - 1][1];
        // 縦の直線も、穴の壁になる
        let mut walls: Vec<f64> = self.lines.iter().map(|z| abs(*z).ln()).collect();
        walls.sort_by(f64::total_cmp);
        walls.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
        let mut out: Vec<Hole> = Vec::new();
        for k in 1..self.d {
            let g: Vec<f64> = all.iter().map(|b| gap(b, k)).collect();
            let mut tops: Vec<(usize, f64, f64)> = Vec::new();
            for i in 1..columns {
                if g[i] >= g[i - 1] && g[i] > g[i + 1] {
                    let (u, wide) = climb(&mut |u| gap(&self.bands(u), k), us[i - 1], us[i + 1]);
                    tops.push((i, u, wide));
                }
            }
            for w in walls.windows(2) {
                let u = (w[0] + w[1]) / 2.0;
                let i = us.partition_point(|x| *x < u);
                tops.push((i, u, gap(&self.bands(u), k)));
            }
            for (i, u, wide) in tops {
                if wide <= 1e-7 {
                    continue;
                }
                // 左右へ、閉じる所まで
                let edge = |dir: i64| -> Option<f64> {
                    // 山の隣の列から（山のすぐそばの列は、向きで飛ばす）
                    let mut j = i as i64 - 2 * dir;
                    let mut open = u;
                    loop {
                        j += dir;
                        let next = *us.get(usize::try_from(j).ok()?)?;
                        if (next - u) * dir as f64 <= 0.0 {
                            continue;
                        }
                        let wall = walls.iter().copied().filter(|w| (w - open) * dir as f64 > 0.0 && (next - w) * dir as f64 >= 0.0);
                        if let Some(w) = wall.min_by(|a, b| (a - open).abs().total_cmp(&(b - open).abs())) {
                            return Some(w);
                        }
                        if g[j as usize] <= SHUT {
                            let mut shut = next;
                            for _ in 0..40 {
                                let m = (open + shut) / 2.0;
                                if gap(&self.bands(m), k) > SHUT { open = m } else { shut = m }
                            }
                            return Some(open);
                        }
                        open = next;
                    }
                };
                let (Some(a), Some(b)) = (edge(-1), edge(1)) else { continue };
                let b0 = self.bands(u);
                if !out.iter().any(|h| h.order == k && h.across[0] <= u && u <= h.across[1]) {
                    out.push(Hole { order: k, across: [a, b], at: u, up: [b0[k - 1][1], b0[k][0]] });
                }
            }
        }
        out
    }
}

/// 有限の穴 1 つ
#[derive(Debug, Clone, PartialEq)]
pub struct Hole {
    order: usize,
    pub across: Span,
    pub at: f64,
    pub up: Span,
}

#[derive(Default)]
struct Work {
    c: Vec<Z>,
    w: Vec<Z>,
    m: Vec<f64>,
}

/// $a$ から $b$ への偏角の動き $(-\pi,\pi]$
fn turn(a: Z, b: Z) -> f64 {
    if !(abs(a).is_finite() && abs(b).is_finite()) || abs(a) == 0.0 || abs(b) == 0.0 {
        return f64::NAN;
    }
    let (a, b) = ((a.0 / abs(a), a.1 / abs(a)), (b.0 / abs(b), b.1 / abs(b)));
    arg(mul((a.0, -a.1), b))
}

/// 2 つの根の離れ具合（大きさによらない）
fn apart(a: Z, b: Z) -> f64 {
    let size = abs(a).max(abs(b));
    if size == 0.0 { 0.0 } else if size.is_finite() { abs(sub(a, b)) / size } else { 2.0 }
}

/// 前の段の並びに合わせて並べ替える（近い組から）
fn matched(before: &[Z], now: &[Z]) -> Vec<Z> {
    let n = before.len();
    let mut pairs: Vec<(f64, usize, usize)> = (0..n).flat_map(|i| (0..n).map(move |j| (apart(before[i], now[j]), i, j))).collect();
    pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (mut out, mut used) = (vec![None; n], vec![false; n]);
    for (_, i, j) in pairs {
        if out[i].is_none() && !used[j] {
            out[i] = Some(now[j]);
            used[j] = true;
        }
    }
    out.into_iter().zip(now).map(|(o, n)| o.unwrap_or(*n)).collect()
}

/// 区間をまとめる（丸めの分だけ離れたものも）
fn merged(mut s: Vec<Span>) -> Vec<Span> {
    s.retain(|s| !s[0].is_nan() && !s[1].is_nan() && s[1] > f64::NEG_INFINITY && s[0] < f64::INFINITY);
    s.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let mut out: Vec<Span> = Vec::new();
    for s in s {
        match out.last_mut() {
            Some(o) if s[0] <= o[1] + 1e-10 => o[1] = o[1].max(s[1]),
            _ => out.push(s),
        }
    }
    out
}

/// 弧をまとめる: 下の端を $(-\pi,\pi]$ に。1 周なら $[-\pi,\pi]$ 1 つ
fn rounded(s: Vec<Span>) -> Vec<Span> {
    const JOIN: f64 = 1e-9;
    let mut s: Vec<Span> = s.into_iter().filter(|s| s[0].is_finite() && s[1].is_finite()).collect();
    if s.iter().any(|s| s[1] - s[0] >= TAU - JOIN) {
        return vec![[-PI, PI]];
    }
    for s in &mut s {
        let low = PI - (PI - s[0]).rem_euclid(TAU);
        // -π のすぐ上に丸まった端は π に
        let low = if low + PI < JOIN { low + TAU } else { low };
        *s = [low, low + s[1] - s[0]];
    }
    let mut out = merged(s);
    // 上の端が π を越えて、下の方の弧に届くもの
    while out.len() > 1 {
        let last = out[out.len() - 1];
        if out[0][0] + TAU > last[1] + JOIN {
            break;
        }
        let first = out.remove(0);
        let k = out.len() - 1;
        out[k][1] = last[1].max(first[1] + TAU);
    }
    if out.iter().any(|s| s[1] - s[0] >= TAU - JOIN) { vec![[-PI, PI]] } else { out }
}

/// 列と列の間の台形 1 つ: 左の端・右の端の区間
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Slab {
    pub x: Span,
    pub left: Span,
    pub right: Span,
}

/// 列の並びを、まっすぐつながるまで割っていく仕事。1 回の [`Sweep::step`] で列を 1 つ計算する
#[derive(Debug, Clone)]
pub struct Sweep {
    /// 残りの組（右から左へ積む）
    todo: Vec<(f64, Vec<Span>, f64, Vec<Span>)>,
    ready: Vec<Slab>,
    /// 縦の範囲（外の端は、ここまでに切る）。偏角なら None
    clip: Option<Span>,
    /// 縦の誤差・横の幅の下限
    fine: f64,
    thin: f64,
}

impl Sweep {
    /// `xs` は小さい順の列の位置、`column` はその列の区間
    pub fn new(xs: &[f64], clip: Option<Span>, fine: f64, thin: f64, column: &dyn Fn(f64) -> Vec<Span>) -> Sweep {
        let all: Vec<(f64, Vec<Span>)> = xs.iter().map(|x| (*x, cut(column(*x), clip))).collect();
        let todo = all.windows(2).rev().map(|w| (w[0].0, w[0].1.clone(), w[1].0, w[1].1.clone())).collect();
        Sweep { todo, ready: Vec::new(), clip, fine, thin }
    }

    pub fn left(&self) -> usize {
        self.todo.len()
    }

    pub fn slabs(&self) -> &[Slab] {
        &self.ready
    }

    /// 1 歩進める。終わったら偽
    pub fn step(&mut self, column: &dyn Fn(f64) -> Vec<Span>) -> bool {
        let Some((a, left, b, right)) = self.todo.pop() else { return false };
        let round = self.clip.is_none();
        let m = (a + b) / 2.0;
        let mid = cut(column(m), self.clip);
        let straight = || -> Option<[Vec<Span>; 2]> {
            let r = lined(&left, &right, round)?;
            let c = lined(&left, &mid, round)?;
            let ok = left.iter().zip(&c).zip(&r).all(|((l, c), r)| (0..2).all(|e| (c[e] - (l[e] + r[e]) / 2.0).abs() <= self.fine));
            ok.then_some([c, r])
        };
        if let Some([c, r]) = straight() {
            for ((l, c), r) in left.iter().zip(c).zip(r) {
                self.ready.push(Slab { x: [a, m], left: *l, right: c });
                self.ready.push(Slab { x: [m, b], left: c, right: r });
            }
        } else if b - a <= self.thin {
            // 区間が現れる・分かれる所: 左右の半分ずつを、それぞれの列で
            self.ready.extend(left.iter().map(|s| Slab { x: [a, m], left: *s, right: *s }));
            self.ready.extend(right.iter().map(|s| Slab { x: [m, b], left: *s, right: *s }));
        } else {
            self.todo.push((m, mid.clone(), b, right));
            self.todo.push((a, left, m, mid));
        }
        true
    }
}

/// 縦の範囲に切る
fn cut(s: Vec<Span>, clip: Option<Span>) -> Vec<Span> {
    let Some([low, high]) = clip else { return s };
    s.into_iter().filter(|s| s[1] >= low && s[0] <= high).map(|s| [s[0].max(low), s[1].min(high)]).collect()
}

/// `b` の区間を `a` の並びに合わせる。偏角なら、いちばん近くなるように回し、1 周ずらす。数が違えば None
fn lined(a: &[Span], b: &[Span], round: bool) -> Option<Vec<Span>> {
    if a.len() != b.len() {
        return None;
    }
    if !round || a.is_empty() {
        return Some(b.to_vec());
    }
    let whole = |s: &[Span]| s.len() == 1 && s[0] == [-PI, PI];
    if whole(a) || whole(b) {
        return (whole(a) && whole(b)).then(|| b.to_vec());
    }
    let n = a.len();
    (0..n)
        .map(|by| {
            let v: Vec<Span> = (0..n)
                .map(|k| {
                    let s = b[(k + by) % n];
                    let shift = TAU * ((a[k][0] + a[k][1] - s[0] - s[1]) / 2.0 / TAU).round();
                    [s[0] + shift, s[1] + shift]
                })
                .collect();
            let off: f64 = a.iter().zip(&v).map(|(a, v)| (a[0] - v[0]).abs() + (a[1] - v[1]).abs()).sum();
            (off, v)
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|x| x.1)
}

/// 最大の項の塗り分け: 項 $k$ が最大になる凸多角形（範囲で切ったもの）と、最大が 2 つ以上並ぶ折れ線の部分（端 2 つ・項の組）。
/// `forms` は 1 次式 $(c,m,n)$: $c+mu+nv$
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Regions {
    pub cells: Vec<Vec<[f64; 2]>>,
    pub creases: Vec<([f64; 2], [f64; 2], usize, usize)>,
}

/// 凸多角形を、半平面 $c+mu+nv\ge0$ で切る
pub fn half(poly: &[[f64; 2]], f: [f64; 3]) -> Vec<[f64; 2]> {
    let at = |p: [f64; 2]| f[0] + f[1] * p[0] + f[2] * p[1];
    let mut out = Vec::with_capacity(poly.len() + 1);
    for k in 0..poly.len() {
        let (p, q) = (poly[k], poly[(k + 1) % poly.len()]);
        let (a, b) = (at(p), at(q));
        if a >= 0.0 {
            out.push(p);
        }
        if a * b < 0.0 {
            let t = a / (a - b);
            out.push([p[0] + t * (q[0] - p[0]), p[1] + t * (q[1] - p[1])]);
        }
    }
    out
}

/// [`Regions`] を範囲 `[u0, u1, v0, v1]` で
pub fn regions(forms: &[[f64; 3]], view: [f64; 4]) -> Regions {
    let [u0, u1, v0, v1] = view;
    let frame = [[u0, v0], [u1, v0], [u1, v1], [u0, v1]];
    let less = |a: [f64; 3], b: [f64; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let cells = forms
        .iter()
        .enumerate()
        .map(|(k, f)| {
            // 同じ傾きの項は、定数の大きい方（同じなら先の方）だけ
            if forms.iter().enumerate().any(|(j, g)| g[1..] == f[1..] && (g[0] > f[0] || g[0] == f[0] && j < k)) {
                return Vec::new();
            }
            forms.iter().filter(|g| g[1..] != f[1..]).fold(frame.to_vec(), |p, g| half(&p, less(*f, *g)))
        })
        .collect();
    let mut creases = Vec::new();
    for j in 0..forms.len() {
        for k in j + 1..forms.len() {
            let d = less(forms[j], forms[k]);
            let n2 = d[1] * d[1] + d[2] * d[2];
            if n2 == 0.0 {
                continue;
            }
            // 直線 d = 0 の上で、ほかの項より小さくない範囲
            let p = [-d[0] * d[1] / n2, -d[0] * d[2] / n2];
            let dir = [-d[2], d[1]];
            let (mut a, mut b) = (f64::NEG_INFINITY, f64::INFINITY);
            let mut keep = |c: f64, s: f64| {
                // c + s t ≥ 0
                if s > 0.0 {
                    a = a.max(-c / s);
                } else if s < 0.0 {
                    b = b.min(-c / s);
                } else if c < 0.0 {
                    b = f64::NEG_INFINITY;
                }
            };
            for (i, g) in forms.iter().enumerate().filter(|(i, _)| *i != j && *i != k) {
                let e = less(forms[j], *g);
                let c = e[0] + e[1] * p[0] + e[2] * p[1];
                let s = e[1] * dir[0] + e[2] * dir[1];
                // 3 つが同じ直線で並ぶときは、番号の先の組だけが引く
                if s.abs() <= 1e-12 * n2.sqrt() && c.abs() <= 1e-12 * (1.0 + e[0].abs()) {
                    if i < k {
                        keep(-1.0, 0.0);
                    }
                    continue;
                }
                keep(c, s);
            }
            for (axis, lo, hi) in [(0, u0, u1), (1, v0, v1)] {
                keep(p[axis] - lo, dir[axis]);
                keep(hi - p[axis], -dir[axis]);
            }
            if b - a > 1e-12 {
                let at = |t: f64| [p[0] + t * dir[0], p[1] + t * dir[1]];
                creases.push((at(a), at(b), j, k));
            }
        }
    }
    Regions { cells, creases }
}

#[cfg(test)]
mod tests;
