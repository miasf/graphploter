//! 実部 $p$ を決めたとき、その上にある解 $p+iq$ のうち $\lVert q\rVert$ が一番小さいもの。
//!
//! 係数が実数の 2 次式 $F$ では、テイラーの展開がちょうど
//! $F(p+iq)=F(p)-q^{\mathsf T}Aq+i\,\nabla F(p)\cdot q$ なので、$\nabla F(p)\cdot q=0$ と $q^{\mathsf T}Aq=F(p)$ だけの問題になる
//! （$z^2+w^2=1$ なら $q\perp p$、$\lVert q\rVert^2=\lVert p\rVert^2-1$）。1 次式は連立 1 次方程式。ほかは標本から探す

use super::poly::Poly;
use super::{dot, rows, shortest, without, z, Field, Slopes, Z};

/// 式で解けるもの
#[derive(Debug, Clone)]
pub enum Rule {
    /// 係数が実数の 2 次式（定数倍を除いて）: $F=p^{\mathsf T}Ap+b\cdot p+c$
    Quadratic { a: Vec<Vec<f64>>, b: Vec<f64>, c: f64 },
    /// 1 次式 $\alpha\cdot z+\gamma$
    Linear { a: Vec<Z>, c: Z },
}

impl Rule {
    pub fn of(f: &Poly) -> Option<Rule> {
        let n = f.n;
        match f.degree() {
            1 => {
                let mut a = vec![Z::ZERO; n];
                let mut c = Z::ZERO;
                for (e, k) in &f.terms {
                    match e.iter().position(|p| *p == 1) {
                        Some(j) => a[j] = *k,
                        None => c = *k,
                    }
                }
                Some(Rule::Linear { a, c })
            }
            2 => {
                let f = f.real()?;
                let (mut a, mut b, mut c) = (vec![vec![0.0; n]; n], vec![0.0; n], 0.0);
                for (e, k) in &f.terms {
                    let at: Vec<usize> = e.iter().enumerate().flat_map(|(j, p)| std::iter::repeat_n(j, *p as usize)).collect();
                    match at[..] {
                        [] => c = k.re,
                        [j] => b[j] = k.re,
                        [i, j] if i == j => a[i][i] = k.re,
                        [i, j] => (a[i][j], a[j][i]) = (0.5 * k.re, 0.5 * k.re),
                        _ => return None,
                    }
                }
                Some(Rule::Quadratic { a, b, c })
            }
            _ => None,
        }
    }

    /// $p$ の上の、虚部の一番小さい解の虚部。無ければ None
    pub fn least(&self, p: &[f64]) -> Option<Vec<f64>> {
        let n = p.len();
        match self {
            Rule::Linear { a, c } => {
                // α·(iq) = −(α·p + γ)
                let v = a.iter().zip(p).fold(*c, |v, (a, x)| v + a.scale(*x));
                let r = [a.iter().map(|a| -a.im).collect::<Vec<_>>(), a.iter().map(|a| a.re).collect()];
                let q = shortest(&r, &[-v.re, -v.im]);
                let left = a.iter().zip(&q).fold(v, |v, (a, y)| v + *a * z(0.0, *y));
                let scale = a.iter().zip(p).map(|(a, x)| a.abs() * x.abs()).sum::<f64>() + c.abs();
                (left.abs() <= 1e-12 * scale.max(1e-300)).then_some(q)
            }
            Rule::Quadratic { a, b, c } => {
                let ap: Vec<f64> = a.iter().map(|r| dot(r, p)).collect();
                let v = dot(&ap, p) + dot(b, p) + c;
                let g: Vec<f64> = ap.iter().zip(b).map(|(x, y)| 2.0 * x + y).collect();
                let size = a.iter().flatten().map(|x| x.abs()).fold(0.0, f64::max);
                let scale = size * dot(p, p) + dot(b, p).abs() + c.abs();
                if v.abs() <= 1e-14 * scale {
                    return Some(vec![0.0; n]);
                }
                // q の動ける向き: ∇F(p) と直交する向き（∇F(p) = 0 なら全部）
                let flat = dot(&g, &g).sqrt() <= 1e-12 * (size * dot(p, p).sqrt() + b.iter().map(|x| x.abs()).sum::<f64>()).max(1e-300);
                let basis = if flat { super::tangent::kernel(&[], n) } else { super::tangent::kernel(&[g], n) };
                let m: Vec<Vec<f64>> = basis.iter().map(|u| { let au: Vec<f64> = a.iter().map(|r| dot(r, u)).collect(); basis.iter().map(|w| dot(&au, w)).collect() }).collect();
                let (values, vectors) = super::tangent::symmetric(&m);
                let best = values.iter().enumerate().filter(|(_, l)| l.abs() > 1e-13 * size && v / **l > 0.0).max_by(|a, b| a.1.abs().total_cmp(&b.1.abs()))?;
                let t = (v / best.1).sqrt();
                Some((0..n).map(|j| t * basis.iter().zip(&vectors[best.0]).map(|(u, k)| k * u[j]).sum::<f64>()).collect())
            }
        }
    }
}

/// 虚部の向きだけの傾きの行
fn upright(f: &dyn Field, s: &Slopes) -> Vec<Vec<f64>> {
    rows(f, s).into_iter().map(|r| r.iter().skip(1).step_by(2).copied().collect()).collect()
}

fn lifted(p: &[f64], q: &[f64]) -> Vec<Z> {
    p.iter().zip(q).map(|(x, y)| z(*x, *y)).collect()
}

/// `q` から出発して、$F(p+iq)=0$ に着く。`reach` より遠くへ行くか、着かなければ None
fn fixed(f: &dyn Field, p: &[f64], q: &[f64], reach: f64) -> Option<Vec<f64>> {
    let mut q = q.to_vec();
    let mut before = f64::INFINITY;
    for k in 0..60 {
        let at = lifted(p, &q);
        let v = f.value(&at);
        if !v.is_finite() {
            return None;
        }
        let s = f.slopes(&at);
        let size = v.abs();
        if size <= 1e-12 * (1.0 + s.size()) {
            return Some(q);
        }
        // 10 回ごとに、あまり縮んでいなければやめる
        if k % 10 == 9 {
            if size > 0.3 * before {
                break;
            }
            before = size;
        }
        let want = if f.real() { vec![-v.re] } else { vec![-v.re, -v.im] };
        let d = shortest(&upright(f, &s), &want);
        let l = dot(&d, &d).sqrt();
        if !l.is_finite() || l == 0.0 {
            break;
        }
        let cut = (0.5 * reach / l).min(1.0);
        q.iter_mut().zip(&d).for_each(|(x, y)| *x += cut * y);
        if dot(&q, &q) > 4.0 * reach * reach {
            return None;
        }
    }
    let at = lifted(p, &q);
    // 重なった解（縁の上）は、値が小さければよい
    (f.value(&at).abs() <= 1e-9 * (1.0 + f.slopes(&at).size())).then_some(q)
}

/// 解の集まりの中を、$\lVert q\rVert$ の小さいほうへ滑る（解が点だけなら、そのまま）
fn slid(f: &dyn Field, p: &[f64], q: Vec<f64>, reach: f64) -> Vec<f64> {
    let free = q.len() > if f.real() { 1 } else { 2 };
    if !free {
        return q;
    }
    let mut q = q;
    for _ in 0..60 {
        let s = f.slopes(&lifted(p, &q));
        let down = without(&upright(f, &s), &q);
        let l = dot(&down, &down).sqrt();
        let own = dot(&q, &q).sqrt();
        if l <= 1e-7 * own.max(1e-9) {
            break;
        }
        let mut k = 1.0;
        let next = loop {
            let to: Vec<f64> = q.iter().zip(&down).map(|(x, y)| x - k * y).collect();
            match fixed(f, p, &to, reach).filter(|t| dot(t, t).sqrt() < own * (1.0 - 1e-12)) {
                Some(t) => break Some(t),
                None if k < 1e-3 => break None,
                None => k *= 0.5,
            }
        };
        match next {
            Some(t) => q = t,
            None => break,
        }
    }
    q
}

/// 出発の点の並び: 虚部 0 の近くと、半径 `reach` までの球の中
pub fn starts(n: usize, reach: f64, fine: usize) -> Vec<Vec<f64>> {
    // 0 ちょうどでは傾きが消えるので、少しずらす
    let mut out = vec![(0..n).map(|k| 1e-3 * reach * (1.0 + 0.7 * k as f64)).collect::<Vec<f64>>()];
    for r in 1..=fine {
        let r = reach * (r as f64 - 0.4) / fine as f64;
        let around = 4 * fine;
        for k in 0..around {
            let a = std::f64::consts::TAU * (k as f64 + 0.31) / around as f64;
            if n == 2 {
                out.push(vec![r * a.cos(), r * a.sin()]);
            } else {
                // 球の上に散らす
                let h = 1.0 - 2.0 * (k as f64 + 0.5) / around as f64;
                let t = 2.399_963_229_728_653 * k as f64;
                let s = (1.0 - h * h).sqrt();
                out.push(vec![r * s * t.cos(), r * s * t.sin(), r * h]);
            }
        }
    }
    out
}

/// 標本から: 出発の点 `from` のそれぞれから解に着き、半径 `reach` の中で一番虚部の小さいもの
pub fn found(f: &dyn Field, p: &[f64], from: &[Vec<f64>], reach: f64) -> Option<Vec<f64>> {
    // 実数の解なら 0
    let real: Vec<Z> = p.iter().map(|x| z(*x, 0.0)).collect();
    if f.value(&real).abs() <= 1e-13 * (1.0 + f.slopes(&real).size()) {
        return Some(vec![0.0; p.len()]);
    }
    let mut best: Option<(f64, Vec<f64>)> = None;
    for q in from {
        let Some(q) = fixed(f, p, q, reach) else { continue };
        let q = slid(f, p, q, reach);
        let l = dot(&q, &q).sqrt();
        if l <= reach * (1.0 + 1e-9) && best.as_ref().is_none_or(|b| l < b.0) {
            best = Some((l, q));
        }
    }
    best.map(|b| b.1)
}

/// 格子の点ごとの、虚部の一番小さい解
#[derive(Debug, Clone)]
pub struct Table {
    pub across: usize,
    pub up: usize,
    pub best: Vec<Option<Vec<f64>>>,
}

/// 出発の点のそれぞれから着く解の全部（同じ解は 1 つ）
pub fn all(f: &dyn Field, p: &[f64], from: &[Vec<f64>], reach: f64) -> Vec<Vec<f64>> {
    let mut out: Vec<Vec<f64>> = Vec::new();
    for q in from {
        let Some(q) = fixed(f, p, q, reach) else { continue };
        let near = |o: &Vec<f64>| o.iter().zip(&q).all(|(a, b)| (a - b).abs() < 1e-5 * (1.0 + reach));
        if dot(&q, &q).sqrt() <= reach && !out.iter().any(near) {
            out.push(q);
        }
    }
    out
}

fn size(q: &Option<Vec<f64>>) -> f64 {
    q.as_ref().map_or(f64::INFINITY, |q| dot(q, q).sqrt())
}

/// 隣の点の解からもたどって、もっと小さい解に替える（変わらなくなるまで）
fn spread(f: &dyn Field, at: &dyn Fn(usize, usize) -> Vec<f64>, t: &mut Table, reach: f64) {
    let (across, up) = (t.across, t.up);
    for round in 0..8 {
        let mut moved = false;
        for j in 0..up {
            for i in 0..across {
                let (i, j) = if round % 2 == 0 { (i, j) } else { (across - 1 - i, up - 1 - j) };
                let k = j * across + i;
                let now = size(&t.best[k]);
                let mut near: Vec<Vec<f64>> = Vec::new();
                for (a, b) in [(i.wrapping_sub(1), j), (i + 1, j), (i, j.wrapping_sub(1)), (i, j + 1)] {
                    if a < across && b < up {
                        // 隣のほうが小さい所と、まだ見つからない所だけ
                        near.extend(t.best[b * across + a].clone().filter(|q| dot(q, q).sqrt() < now));
                    }
                }
                if near.is_empty() {
                    continue;
                }
                if let Some(q) = found(f, &at(i, j), &near, reach).filter(|q| dot(q, q).sqrt() < now * (1.0 - 1e-6) - 1e-9) {
                    t.best[k] = Some(q);
                    moved = true;
                }
            }
        }
        if !moved {
            break;
        }
    }
}

/// 格子の全部の点を、全部の出発の点から調べる
pub fn table(f: &dyn Field, at: &dyn Fn(usize, usize) -> Vec<f64>, across: usize, up: usize, reach: f64, fine: usize) -> Table {
    let from = starts(f.n(), reach, fine);
    let mut t = Table { across, up, best: (0..across * up).map(|k| found(f, &at(k % across, k / across), &from, reach)).collect() };
    spread(f, at, &mut t, reach);
    t
}

/// 目を半分にした表。初めの表の点はそのまま使い、間の点は、隣の解からたどる
pub fn finer(f: &dyn Field, at: &dyn Fn(usize, usize) -> Vec<f64>, t: &Table, reach: f64) -> Table {
    let (across, up) = (2 * t.across - 1, 2 * t.up - 1);
    let old = |i: usize, j: usize| t.best[j / 2 * t.across + i / 2].clone();
    let mut best = Vec::with_capacity(across * up);
    for j in 0..up {
        for i in 0..across {
            if i % 2 == 0 && j % 2 == 0 {
                best.push(old(i, j));
                continue;
            }
            let from: Vec<Vec<f64>> = [(i - i % 2, j - j % 2), (i + i % 2, j - j % 2), (i - i % 2, j + j % 2), (i + i % 2, j + j % 2)].into_iter().filter_map(|(a, b)| old(a, b)).collect();
            best.push(if from.is_empty() { None } else { found(f, &at(i, j), &from, reach) });
        }
    }
    let mut t = Table { across, up, best };
    spread(f, at, &mut t, reach);
    t
}
