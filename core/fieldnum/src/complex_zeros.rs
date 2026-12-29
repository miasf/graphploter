//! 複素数の等式 $F(z_1,\dots,z_n)=0$ の零点の集合を、実部 $p$ と虚部 $q$（$z=p+iq$）に分けて見るための計算。
//!
//! | 中身 | すること |
//! |---|---|
//! | [`poly`] | 複素数の係数の多項式（値・傾き・根） |
//! | [`above`] | 実部 $p$ の上にある解のうち、虚部の大きさ $\lVert q\rVert$ が一番小さいもの（2 次式は式で、ほかは標本から） |
//! | [`shapes`] | 条件の成り立つ所を三角形に分ける・等高線・等値面 |
//! | [`sheets`] | 曲線 $F(z,w)=0$（実 2 次元の面）を、$z$ の座標と $w$ の座標の 2 種類の網で張る |
//! | [`tangent`] | 接ベクトル $t$ と $it$ |
//! | [`far`] | 無限遠の点と、別の座標の窓の式 |

pub mod above;
pub mod far;
pub mod poly;
pub mod shapes;
pub mod sheets;
pub mod tangent;

#[cfg(test)]
mod tests;

use std::ops::{Add, Div, Mul, Neg, Sub};

/// 複素数
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Z {
    pub re: f64,
    pub im: f64,
}

pub const fn z(re: f64, im: f64) -> Z {
    Z { re, im }
}

impl Z {
    pub const ZERO: Z = z(0.0, 0.0);
    pub const ONE: Z = z(1.0, 0.0);
    pub const I: Z = z(0.0, 1.0);

    pub fn abs(self) -> f64 {
        self.re.hypot(self.im)
    }

    pub fn norm2(self) -> f64 {
        self.re * self.re + self.im * self.im
    }

    pub fn conj(self) -> Z {
        z(self.re, -self.im)
    }

    pub fn scale(self, k: f64) -> Z {
        z(self.re * k, self.im * k)
    }

    pub fn is_finite(self) -> bool {
        self.re.is_finite() && self.im.is_finite()
    }

    pub fn sqrt(self) -> Z {
        let r = self.abs();
        let re = (0.5 * (r + self.re)).max(0.0).sqrt();
        let im = (0.5 * (r - self.re)).max(0.0).sqrt();
        z(re, if self.im < 0.0 { -im } else { im })
    }
}

impl Add for Z {
    type Output = Z;
    fn add(self, o: Z) -> Z {
        z(self.re + o.re, self.im + o.im)
    }
}
impl Sub for Z {
    type Output = Z;
    fn sub(self, o: Z) -> Z {
        z(self.re - o.re, self.im - o.im)
    }
}
impl Mul for Z {
    type Output = Z;
    fn mul(self, o: Z) -> Z {
        z(self.re * o.re - self.im * o.im, self.re * o.im + self.im * o.re)
    }
}
impl Div for Z {
    type Output = Z;
    fn div(self, o: Z) -> Z {
        (self * o.conj()).scale(1.0 / o.norm2())
    }
}
impl Neg for Z {
    type Output = Z;
    fn neg(self) -> Z {
        z(-self.re, -self.im)
    }
}

/// 傾き: $\partial F/\partial z_k$ と $\partial F/\partial\bar z_k$（正則なら 2 つ目は 0）
#[derive(Debug, Clone, PartialEq)]
pub struct Slopes {
    pub own: Vec<Z>,
    pub bar: Vec<Z>,
}

impl Slopes {
    /// 傾きの大きさ
    pub fn size(&self) -> f64 {
        self.own.iter().chain(&self.bar).map(|c| c.norm2()).sum::<f64>().sqrt()
    }
}

/// 複素数 n 個の関数
pub trait Field {
    fn n(&self) -> usize;
    fn value(&self, at: &[Z]) -> Z;
    /// 値がいつも実数か（等式が実数 1 本。$z\bar z+w\bar w=1$ など）
    fn real(&self) -> bool {
        false
    }
    /// 正則か（$\bar z$ を使わない）
    fn holomorphic(&self) -> bool {
        true
    }
    /// 傾き。決めていなければ、中央差分
    fn slopes(&self, at: &[Z]) -> Slopes {
        let n = self.n();
        let mut p = at.to_vec();
        let mut out = Slopes { own: vec![Z::ZERO; n], bar: vec![Z::ZERO; n] };
        for k in 0..n {
            let keep = p[k];
            let h = 6e-6 * keep.abs().max(1.0);
            let mut along = |d: Z| {
                p[k] = keep + d;
                let up = self.value(&p);
                p[k] = keep - d;
                let down = self.value(&p);
                p[k] = keep;
                (up - down).scale(0.5 / h)
            };
            let x = along(z(h, 0.0));
            if self.holomorphic() {
                out.own[k] = x;
                continue;
            }
            let y = along(z(0.0, h)) * Z::I;
            out.own[k] = (x - y).scale(0.5);
            out.bar[k] = (x + y).scale(0.5);
        }
        out
    }
}

/// $i\zeta$ を入れた関数 $G(\zeta)=F(i\zeta)$。$G$ の解の実部は、$F$ の解の虚部（$i(q-ip)=p+iq$）
pub struct Turned<'a>(pub &'a dyn Field);

impl Field for Turned<'_> {
    fn n(&self) -> usize {
        self.0.n()
    }
    fn value(&self, at: &[Z]) -> Z {
        self.0.value(&at.iter().map(|c| Z::I * *c).collect::<Vec<_>>())
    }
    fn real(&self) -> bool {
        self.0.real()
    }
    fn holomorphic(&self) -> bool {
        self.0.holomorphic()
    }
    fn slopes(&self, at: &[Z]) -> Slopes {
        let s = self.0.slopes(&at.iter().map(|c| Z::I * *c).collect::<Vec<_>>());
        Slopes { own: s.own.iter().map(|c| Z::I * *c).collect(), bar: s.bar.iter().map(|c| -(Z::I * *c)).collect() }
    }
}

/// 点の実の座標 $(x_1,y_1,x_2,y_2,\dots)$
pub fn flat(at: &[Z]) -> Vec<f64> {
    at.iter().flat_map(|c| [c.re, c.im]).collect()
}

/// 実の座標についての傾きの行（等式が実数 1 本なら 1 行、複素数なら実部と虚部の 2 行）
pub fn rows(f: &dyn Field, s: &Slopes) -> Vec<Vec<f64>> {
    let along: Vec<Z> = s.own.iter().zip(&s.bar).flat_map(|(a, b)| [*a + *b, Z::I * (*a - *b)]).collect();
    let mut out = vec![along.iter().map(|c| c.re).collect()];
    if !f.real() {
        out.push(along.iter().map(|c| c.im).collect());
    }
    out
}

pub(crate) fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// `rows`（1〜2 本）を満たす一番短い修正 $d$: $\text{rows}\cdot d=\text{want}$（向きが重なるときは、大きい方だけ）
pub(crate) fn shortest(rows: &[Vec<f64>], want: &[f64]) -> Vec<f64> {
    let n = rows[0].len();
    let mut basis: Vec<(Vec<f64>, f64)> = Vec::new();
    let mut order: Vec<usize> = (0..rows.len()).collect();
    order.sort_by(|a, b| dot(&rows[*b], &rows[*b]).total_cmp(&dot(&rows[*a], &rows[*a])));
    let top = dot(&rows[order[0]], &rows[order[0]]);
    for k in order {
        let (mut r, mut w) = (rows[k].clone(), want[k]);
        for (b, c) in &basis {
            let s = dot(&r, b);
            r.iter_mut().zip(b).for_each(|(x, y)| *x -= s * y);
            w -= s * c;
        }
        let size = dot(&r, &r);
        if size <= 1e-20 * top || size == 0.0 {
            continue;
        }
        let l = size.sqrt();
        basis.push((r.iter().map(|x| x / l).collect(), w / l));
    }
    let mut out = vec![0.0; n];
    for (b, c) in &basis {
        out.iter_mut().zip(b).for_each(|(x, y)| *x += c * y);
    }
    out
}

/// `v` から、`rows` の張る向きの成分を引く
pub(crate) fn without(rows: &[Vec<f64>], v: &[f64]) -> Vec<f64> {
    let along: Vec<f64> = rows.iter().map(|r| dot(r, v)).collect();
    let d = shortest(rows, &along);
    v.iter().zip(d).map(|(x, y)| x - y).collect()
}

/// `at` にいちばん近い零点（あたり）: 一番短い修正をくり返す。着かなければ None
pub fn settled(f: &dyn Field, at: &[Z]) -> Option<Vec<Z>> {
    let mut p = at.to_vec();
    for _ in 0..200 {
        let v = f.value(&p);
        if !v.is_finite() {
            return None;
        }
        let s = f.slopes(&p);
        if v.abs() <= 1e-13 * (1.0 + s.size()) {
            return Some(p);
        }
        let want = if f.real() { vec![-v.re] } else { vec![-v.re, -v.im] };
        let d = shortest(&rows(f, &s), &want);
        let step = dot(&d, &d).sqrt();
        if !step.is_finite() || step == 0.0 {
            return None;
        }
        // 行きすぎないように、1 回の動きを点の大きさまでに
        let most = 0.5 * (1.0 + flat(&p).iter().map(|x| x * x).sum::<f64>().sqrt());
        let k = (most / step).min(1.0);
        p.iter_mut().zip(d.chunks_exact(2)).for_each(|(c, d)| *c = *c + z(k * d[0], k * d[1]));
        if step <= 1e-15 * (1.0 + most) {
            break;
        }
    }
    let v = f.value(&p).abs();
    (v <= 1e-9 * (1.0 + f.slopes(&p).size())).then_some(p)
}
