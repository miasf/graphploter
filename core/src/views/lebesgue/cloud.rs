//! 平面・空間の領域の上の関数を、標本で調べる: 符号・限りなく大きくなる点・そこと遠くでの、正の部分と負の部分の行き先。
//!
//! 累次積分は、$\frac{x^2-y^2}{(x^2+y^2)^2}$ のように正の部分も負の部分も ∞ の関数を、有限の値で通り抜けることがある。
//! 限りなく大きくなる点のまわり（と遠く）を、幅が 2 倍ずつの輪に分け、輪ごとの大きさの減り方から決める（[`super::integral::fate`]）

use super::integral::{fate, Fate};
use crate::eval::{Params, Program};
use crate::logic::Op;
use crate::parser::Formula;

/// 初めに見る標本の数
const FIRST: usize = 1 << 15;
/// 輪 1 つの標本の数
const PER_RING: usize = 1 << 12;
/// 輪の数
const RINGS: i32 = 18;
/// 限りなく大きくなる所を探す、始まりの点の数
const CLIMBS: usize = 16;
/// 別々の点とみなす、限りなく大きくなる点の数の上限（これより多ければ、線に沿って大きくなる）
const PEAKS: usize = 4;

pub(super) struct Cloud {
    clauses: Vec<Vec<(Program, Op)>>,
    dim: usize,
    /// 領域の入る箱（座標ごとの下端・上端）
    sides: Vec<(f64, f64)>,
    /// 限りなく広がるか
    endless: bool,
}

/// 関数を見た結果
pub(super) struct Look {
    pub plus: bool,
    pub minus: bool,
    /// 値の無い所があるか
    pub missing: bool,
    /// 限りなく大きくなる点（線に沿って大きくなるなら `None`）
    peaks: Option<Vec<Vec<f64>>>,
}

/// 0 から 1 の、むらの無い標本の i 番目の、k 番目の座標
fn spread(i: usize, k: usize) -> f64 {
    const STEP: [f64; 3] = [0.754_877_666_246_693, 0.569_840_290_998_053_3, 0.361_803_398_874_989_5];
    (0.5 + (i + 1) as f64 * STEP[k]).fract()
}

/// 向きと、0 から 1 の割合
fn ray(i: usize, dim: usize) -> (Vec<f64>, f64) {
    let t = std::f64::consts::TAU * spread(i, 0);
    let r = spread(i, 1);
    if dim == 2 {
        return (vec![t.cos(), t.sin()], r);
    }
    let z = 2.0 * spread(i, 2) - 1.0;
    let s = (1.0 - z * z).sqrt();
    (vec![s * t.cos(), s * t.sin(), z], r)
}

impl Cloud {
    pub fn new(f: &Formula, names: &[&str], params: &Params) -> Option<Cloud> {
        let list = if *f == Formula::True { vec![Vec::new()] } else { crate::logic::clauses(f, &[], &crate::expand::set_def).ok()? };
        let mut clauses = Vec::new();
        for c in list {
            let mut one = Vec::new();
            for l in c {
                let d = crate::expand::expand(&crate::diff::sub(l.l, l.r), params).ok()?;
                let p = Program::compile_with(&d, names, params).ok()?;
                crate::expand::note_params(p.used_params());
                one.push((p, l.op));
            }
            clauses.push(one);
        }
        let dim = names.len();
        let mut out = Cloud { clauses, dim, sides: vec![(-1.0, 1.0); dim], endless: false };
        out.fit(f, params);
        Some(out)
    }

    /// 領域の入る箱を決める
    fn fit(&mut self, f: &Formula, params: &Params) {
        // 遠くの輪に領域の点があるか
        let at = |r: f64| -> Vec<Vec<f64>> {
            let mut cols = vec![Vec::new(); self.dim];
            for i in 0..PER_RING {
                let (d, t) = ray(i, self.dim);
                d.iter().zip(&mut cols).for_each(|(d, c)| c.push(d * r * (1.0 + t)));
            }
            cols
        };
        let any = |me: &Cloud, r: f64| me.inside(&at(r)).iter().any(|b| *b);
        let proven = if self.dim == 2 { crate::views::cells::proven_reach(f, params) } else { None };
        self.endless = proven.is_none() && (any(self, 1e4) || any(self, 1e6));
        let reach = proven.unwrap_or_else(|| {
            let far = (-6..=16).rev().find(|k| any(self, 2f64.powi(*k))).unwrap_or(0);
            2f64.powi(far + 1)
        });
        let reach = if self.endless { reach.min(64.0) } else { reach };
        self.sides = vec![(-reach, reach); self.dim];
        for _ in 0..4 {
            let cols = self.uniform();
            let ok = self.inside(&cols);
            let (mut sides, mut found) = (Vec::new(), false);
            for (c, old) in cols.iter().zip(&self.sides) {
                let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
                for (v, _) in c.iter().zip(&ok).filter(|(_, ok)| **ok) {
                    (lo, hi, found) = (lo.min(*v), hi.max(*v), true);
                }
                let pad = 0.02 * (hi - lo) + 1e-12;
                sides.push(((lo - pad).max(old.0), (hi + pad).min(old.1)));
            }
            if !found {
                break;
            }
            self.sides = sides;
        }
    }

    fn uniform(&self) -> Vec<Vec<f64>> {
        self.sides.iter().enumerate().map(|(k, (lo, hi))| (0..FIRST).map(|i| lo + (hi - lo) * spread(i, k)).collect()).collect()
    }

    fn inside(&self, cols: &[Vec<f64>]) -> Vec<bool> {
        let n = cols[0].len();
        let inputs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
        let mut out = vec![false; n];
        let mut v = vec![0.0; n];
        for clause in &self.clauses {
            let mut ok = vec![true; n];
            for (p, op) in clause {
                p.eval_batch_real(&inputs, &mut v);
                for (o, v) in ok.iter_mut().zip(&v) {
                    *o &= match op {
                        Op::Eq => *v == 0.0,
                        Op::Ne => *v != 0.0,
                        Op::Le => *v <= 0.0,
                        Op::Lt => *v < 0.0,
                    };
                }
            }
            out.iter_mut().zip(ok).for_each(|(a, b)| *a |= b);
        }
        out
    }

    fn values(&self, h: &Program, cols: &[Vec<f64>]) -> Vec<f64> {
        let inputs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
        let mut v = vec![f64::NAN; cols[0].len()];
        h.eval_batch_real(&inputs, &mut v);
        v
    }

    /// 領域の全体で、符号と、限りなく大きくなる点を見る
    pub fn look(&self, h: &Program) -> Look {
        let cols = self.uniform();
        let (ok, v) = (self.inside(&cols), self.values(h, &cols));
        let mut out = Look { plus: false, minus: false, missing: false, peaks: Some(Vec::new()) };
        let mut empty = 0;
        let mut tall: Vec<(f64, usize)> = Vec::new();
        for (i, (v, _)) in v.iter().zip(&ok).enumerate().filter(|(_, (_, ok))| **ok) {
            empty += usize::from(v.is_nan());
            out.plus |= *v > 0.0;
            out.minus |= *v < 0.0;
            if !v.is_nan() {
                tall.push((v.abs(), i));
            }
        }
        out.missing = empty > 1;
        if tall.is_empty() {
            return out;
        }
        tall.sort_by(fieldnum::sorts::by_first_down);
        let usual = tall[tall.len() / 2].0;
        let mut peaks: Vec<Vec<f64>> = Vec::new();
        let size = self.sides.iter().map(|(a, b)| b - a).fold(0.0, f64::max);
        for (_, i) in tall.iter().take(CLIMBS) {
            let p: Vec<f64> = cols.iter().map(|c| c[*i]).collect();
            let Some(p) = self.climb(h, p, size, usual) else { continue };
            if !peaks.iter().any(|q| q.iter().zip(&p).all(|(a, b)| (a - b).abs() < 1e-3 * size)) {
                peaks.push(p);
            }
        }
        out.peaks = (peaks.len() <= PEAKS).then_some(peaks);
        out
    }

    /// 点 p から、大きさの増える向きに登る。限りなく大きくなれば、その点
    fn climb(&self, h: &Program, mut p: Vec<f64>, size: f64, usual: f64) -> Option<Vec<f64>> {
        let mut step = 0.05 * size;
        let mut best = f64::NEG_INFINITY;
        for round in 0..60 {
            let mut cols: Vec<Vec<f64>> = p.iter().map(|v| vec![*v]).collect();
            for i in 0..64 {
                let (d, t) = ray(i + 64 * round, self.dim);
                d.iter().zip(&mut cols).zip(&p).for_each(|((d, c), p)| c.push(p + step * t * d));
            }
            let (ok, v) = (self.inside(&cols), self.values(h, &cols));
            let top = v.iter().zip(&ok).enumerate().filter(|(_, (v, ok))| **ok && !v.is_nan()).map(|(i, (v, _))| (v.abs(), i)).max_by(|a, b| a.0.total_cmp(&b.0))?;
            if top.0 > best {
                best = top.0;
                p = cols.iter().map(|c| c[top.1]).collect();
            }
            step *= 0.65;
        }
        if best <= 1e6 * usual.max(1e-300) {
            return None;
        }
        // 登り着いた点を、近くの短い小数に
        let near = |v: f64| crate::boundary::shortest(v - 1e-6 * size, v + 1e-6 * size);
        Some(p.into_iter().map(near).collect())
    }

    /// 正の部分・負の部分の行き先（限りなく大きくなる点と、遠くだけを見る。どちらも無ければ有限）
    pub fn fates(&self, h: &Program, look: &Look) -> (Fate, Fate) {
        let Some(peaks) = &look.peaks else { return (Fate::Unknown, Fate::Unknown) };
        let size = self.sides.iter().map(|(a, b)| b - a).fold(0.0, f64::max);
        let mut out = (Fate::Finite(0.0), Fate::Finite(0.0));
        let mut add = |f: (Fate, Fate)| {
            let join = |a: Fate, b: Fate| match (a, b) {
                (Fate::Infinite, _) | (_, Fate::Infinite) => Fate::Infinite,
                (Fate::Unknown, _) | (_, Fate::Unknown) => Fate::Unknown,
                _ => Fate::Finite(0.0),
            };
            out = (join(out.0, f.0), join(out.1, f.1));
        };
        for p in peaks {
            add(self.rings(h, p, |k| 0.25 * size * 0.5f64.powi(k)));
        }
        if self.endless {
            add(self.rings(h, &vec![0.0; self.dim], |k| 8.0 * 2f64.powi(k)));
        }
        out
    }

    /// 点 p のまわりの、半径 `radius(k)` から その 2 倍までの輪
    fn rings(&self, h: &Program, p: &[f64], radius: impl Fn(i32) -> f64) -> (Fate, Fate) {
        let (mut plus, mut minus) = (Vec::new(), Vec::new());
        for k in 0..RINGS {
            let r = radius(k);
            let mut cols = vec![Vec::with_capacity(PER_RING); self.dim];
            let mut weights = Vec::with_capacity(PER_RING);
            for i in 0..PER_RING {
                let (d, t) = ray(i, self.dim);
                let s = r * (1.0 + t);
                d.iter().zip(&mut cols).zip(p).for_each(|((d, c), p)| c.push(p + s * d));
                let around = if self.dim == 2 { std::f64::consts::TAU * s } else { 2.0 * std::f64::consts::TAU * s * s };
                weights.push(around * r / PER_RING as f64);
            }
            let (ok, v) = (self.inside(&cols), self.values(h, &cols));
            let (mut a, mut b) = (0.0, 0.0);
            for ((v, ok), w) in v.iter().zip(&ok).zip(&weights) {
                if *ok && !v.is_nan() {
                    if *v > 0.0 { a += v * w } else { b -= v * w }
                }
            }
            plus.push(a);
            minus.push(b);
        }
        (fate(&plus), fate(&minus))
    }
}
