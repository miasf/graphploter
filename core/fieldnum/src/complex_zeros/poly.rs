//! 複素数の係数の多項式

use super::{z, Field, Slopes, Z};

#[derive(Debug, Clone, PartialEq)]
pub struct Poly {
    pub n: usize,
    /// 指数の並びと係数（同じ指数は 1 つ。係数 0 は無い）
    pub terms: Vec<(Vec<u32>, Z)>,
}

impl Poly {
    pub fn new(n: usize, terms: impl IntoIterator<Item = (Vec<u32>, Z)>) -> Poly {
        let mut out: Vec<(Vec<u32>, Z)> = Vec::new();
        for (e, c) in terms {
            match out.iter_mut().find(|t| t.0 == e) {
                Some(t) => t.1 = t.1 + c,
                None => out.push((e, c)),
            }
        }
        out.retain(|t| t.1 != Z::ZERO);
        out.sort_by(|a, b| b.0.iter().sum::<u32>().cmp(&a.0.iter().sum()).then(b.0.cmp(&a.0)));
        Poly { n, terms: out }
    }

    pub fn degree(&self) -> u32 {
        self.terms.iter().map(|t| t.0.iter().sum()).max().unwrap_or(0)
    }

    pub fn degree_in(&self, k: usize) -> u32 {
        self.terms.iter().map(|t| t.0[k]).max().unwrap_or(0)
    }

    pub fn partial(&self, k: usize) -> Poly {
        Poly::new(self.n, self.terms.iter().filter(|t| t.0[k] > 0).map(|(e, c)| {
            let mut e = e.clone();
            e[k] -= 1;
            (e.clone(), c.scale(f64::from(e[k] + 1)))
        }))
    }

    /// 0 でない定数を掛けると係数が全部実数になるなら、その式
    pub fn real(&self) -> Option<Poly> {
        let lead = self.terms.first()?.1;
        let turned = Poly { n: self.n, terms: self.terms.iter().map(|(e, c)| (e.clone(), if lead.im == 0.0 { *c } else { *c / lead })).collect() };
        turned.terms.iter().all(|t| t.1.im.abs() <= 1e-14 * t.1.re.abs()).then(|| Poly { n: self.n, terms: turned.terms.into_iter().map(|(e, c)| (e, z(c.re, 0.0))).collect() })
    }

    /// 文字 `k` の多項式と見た係数（低い次数から）。ほかの文字には `at` を入れる
    pub fn along(&self, k: usize, at: &[Z]) -> Vec<Z> {
        let mut out = vec![Z::ZERO; self.degree_in(k) as usize + 1];
        for (e, c) in &self.terms {
            let v = e.iter().enumerate().filter(|(j, _)| *j != k).fold(*c, |v, (j, p)| v * power(at[j], *p));
            out[e[k] as usize] = out[e[k] as usize] + v;
        }
        out
    }

    /// 次数 `d` の項だけ
    pub fn part(&self, d: u32) -> Poly {
        Poly { n: self.n, terms: self.terms.iter().filter(|t| t.0.iter().sum::<u32>() == d).cloned().collect() }
    }
}

pub fn power(a: Z, k: u32) -> Z {
    (0..k).fold(Z::ONE, |v, _| v * a)
}

impl Field for Poly {
    fn n(&self) -> usize {
        self.n
    }

    fn value(&self, at: &[Z]) -> Z {
        self.terms.iter().fold(Z::ZERO, |v, (e, c)| v + e.iter().zip(at).fold(*c, |t, (k, a)| t * power(*a, *k)))
    }

    fn slopes(&self, at: &[Z]) -> Slopes {
        let mut own = vec![Z::ZERO; self.n];
        for (e, c) in &self.terms {
            for (k, d) in own.iter_mut().enumerate().filter(|(k, _)| e[*k] > 0) {
                let v = e.iter().enumerate().fold(c.scale(f64::from(e[k])), |t, (j, p)| t * power(at[j], if j == k { p - 1 } else { *p }));
                *d = *d + v;
            }
        }
        Slopes { own, bar: vec![Z::ZERO; self.n] }
    }
}

fn horner(c: &[Z], x: Z) -> (Z, Z) {
    c.iter().rev().fold((Z::ZERO, Z::ZERO), |(v, d), a| (v * x + *a, d * x + v))
}

/// 1 変数の多項式（低い次数から）の根の全部（重なりの数だけ並べる）。定数なら空
pub fn roots(c: &[Z]) -> Vec<Z> {
    let top = c.iter().map(|a| a.abs()).fold(0.0, f64::max);
    let mut c: Vec<Z> = c.to_vec();
    while c.last().is_some_and(|a| a.abs() <= 1e-14 * top) {
        c.pop();
    }
    let mut out = Vec::new();
    while c.first().is_some_and(|a| *a == Z::ZERO) {
        c.remove(0);
        out.push(Z::ZERO);
    }
    let d = c.len().saturating_sub(1);
    match d {
        0 => return out,
        1 => {
            out.push(-c[0] / c[1]);
            return out;
        }
        2 => {
            // 桁落ちの無いほうの根から
            let s = (c[1] * c[1] - (c[0] * c[2]).scale(4.0)).sqrt();
            let b = if (c[1].conj() * s).re >= 0.0 { c[1] + s } else { c[1] - s };
            if b == Z::ZERO {
                out.extend([Z::ZERO; 2]);
            } else {
                out.extend([b.scale(-0.5) / c[2], c[0].scale(-2.0) / b]);
            }
            return out;
        }
        _ => {}
    }
    // Aberth の方法
    let reach = (0..d).filter(|k| c[*k] != Z::ZERO).map(|k| (c[k].abs() / c[d].abs()).powf(1.0 / (d - k) as f64)).fold(0.0, f64::max).max(1e-300);
    let mut x: Vec<Z> = (0..d).map(|k| { let a = std::f64::consts::TAU * k as f64 / d as f64 + 0.4; z(a.cos(), a.sin()).scale(reach) }).collect();
    for _ in 0..200 {
        let mut moved = 0.0f64;
        for k in 0..d {
            let (v, s) = horner(&c, x[k]);
            if v == Z::ZERO {
                continue;
            }
            let near = (0..d).filter(|j| *j != k && x[*j] != x[k]).fold(Z::ZERO, |t, j| t + Z::ONE / (x[k] - x[j]));
            let r = if s == Z::ZERO { z(1e-3 * reach, 1e-3 * reach) } else { v / s };
            let step = r / (Z::ONE - r * near);
            if step.is_finite() {
                x[k] = x[k] - step;
                moved = moved.max(step.abs());
            }
        }
        if moved <= 1e-15 * reach {
            break;
        }
    }
    out.extend(x);
    out
}
