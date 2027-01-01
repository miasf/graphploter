//! 有理数の係数の多項式の連立の、実数の解の数と、実数の解があるか。どちらも厳密。
//!
//! - 解が有限個: グレブナー基底（[`crate::groebner::reduced_basis`]）の剰余環の跡の形 $(\operatorname{Tr}(h\,m_im_j))$ の符号数は
//!   $\#\{h>0\}-\#\{h<0\}$（エルミートの方法）。これを組み合わせて、不等式も満たす解を数える。根の近似値は使わない
//! - 解が無限にある: 決めた点に最も近い点は、勾配と差のベクトルが 1 次従属の所にある。その連立が有限個の解なら、実数の解の有無で決まる。
//!   不等式は、等号で効くものの選び方ごとに調べる。$g<0$ は $u^2g+1=0$、$g\ne0$ は $ug=1$ と、文字を 1 つ足して閉じた形にする

use fieldnum::trees::CollectTree as _;
use super::pol::{int, rat, signature, Mat, Pol, Stop, Work};
use super::project::{Sys, R};
use crate::exact::num::{self, Int, Rat};
use crate::exact::Budget;
use crate::groebner::{reduced_basis, solve_terms, Terms};
use std::collections::BTreeMap;

type Mono = Vec<u16>;
type RatPol = BTreeMap<Mono, Rat>;

/// 基底の式の数の上限（これより増える連立は、決められないとする）
const LONGEST: usize = 400;

/// 剰余環
pub(super) enum Ring {
    /// 複素数でも解が無い
    Nothing,
    Finite(Quotient),
    Infinite,
}

pub(super) struct Quotient {
    n: usize,
    basis: Vec<RatPol>,
    /// 剰余環の基底の単項式
    monos: Vec<Mono>,
    /// $m_im_j$ の成分
    table: Vec<Vec<Vec<Rat>>>,
    /// $\operatorname{Tr}(m_im_j)$
    traces: Vec<Vec<Rat>>,
}

fn ints(p: &Pol) -> Vec<(Mono, Int)> {
    let p = p.tidy();
    p.t.iter().filter_map(|(e, c)| Some((e.clone(), num::as_int(&c.as_rational()?)?))).collect()
}

fn terms<const N: usize>(p: &Pol) -> Terms<N> {
    ints(p).into_iter().map(|(e, c)| (std::array::from_fn(|k| e.get(k).copied().unwrap_or(0)), c)).collect()
}

fn basis_of<const N: usize>(ps: &[Pol], effort: u64) -> Option<Vec<RatPol>> {
    let b = reduced_basis::<N>(ps.iter().map(terms::<N>).collect(), &Budget::new(effort), f64::INFINITY, LONGEST)?;
    Some(b.into_iter().map(|p| p.into_iter().map(|(m, c)| (m.to_vec(), Rat::from(c))).collect_tree()).collect())
}

/// 連立 = 0 の剰余環（係数は有理数）
pub(super) fn ring(ps: &[Pol], w: &Work) -> Result<Ring, Stop> {
    let n = ps[0].n;
    let ps: Vec<Pol> = ps.iter().filter(|p| !p.is_zero()).cloned().collect();
    if ps.is_empty() {
        return Ok(Ring::Infinite);
    }
    w.spend(1)?;
    let basis = match n {
        1 => basis_of::<1>(&ps, w.1),
        2 => basis_of::<2>(&ps, w.1),
        3 => basis_of::<3>(&ps, w.1),
        4 => basis_of::<4>(&ps, w.1),
        5 => basis_of::<5>(&ps, w.1),
        6 => basis_of::<6>(&ps, w.1),
        _ => None,
    }
    .ok_or(Stop)?;
    let lead: Vec<Mono> = basis.iter().filter_map(|p| p.keys().next_back().cloned()).collect();
    if lead.iter().any(|m| m.iter().all(|k| *k == 0)) {
        return Ok(Ring::Nothing);
    }
    // どの文字にも、そのべきだけの先頭項があれば有限個
    let tops: Option<Vec<u16>> = (0..n).map(|k| lead.iter().filter(|m| m.iter().enumerate().all(|(j, e)| j == k || *e == 0)).map(|m| m[k]).min()).collect();
    let Some(tops) = tops else { return Ok(Ring::Infinite) };
    let mut monos: Vec<Mono> = vec![vec![]];
    for top in &tops {
        monos = monos.iter().flat_map(|m| (0..*top).map(move |k| m.iter().copied().chain([k]).collect())).collect();
        w.spend(monos.len())?;
    }
    monos.retain(|m| !lead.iter().any(|l| l.iter().zip(m).all(|(a, b)| a <= b)));
    monos.sort_by_key(|m| (m.iter().sum::<u16>(), m.clone()));
    let mut q = Quotient { n, basis, monos, table: Vec::new(), traces: Vec::new() };
    q.fill(w)?;
    Ok(Ring::Finite(q))
}

impl Quotient {
    /// 剰余（基底の単項式の成分）
    fn reduce(&self, mut p: RatPol, w: &Work) -> Result<Vec<Rat>, Stop> {
        let mut out = vec![Rat::ZERO; self.monos.len()];
        while let Some((m, c)) = p.pop_last() {
            if c.is_zero() {
                continue;
            }
            if let Some(k) = self.monos.iter().position(|b| *b == m) {
                out[k] += c;
                continue;
            }
            let (g, lead) = self.basis.iter().filter_map(|g| Some((g, g.last_key_value()?))).find(|(_, l)| l.0.iter().zip(&m).all(|(a, b)| a <= b)).ok_or(Stop)?;
            w.spend(g.len())?;
            let f = c / lead.1;
            for (e, d) in g.iter().filter(|(e, _)| *e != lead.0) {
                let e: Mono = e.iter().zip(&m).zip(lead.0).map(|((e, m), l)| e + m - l).collect();
                *p.entry(e).or_insert(Rat::ZERO) -= f.clone() * d;
            }
        }
        Ok(out)
    }

    fn fill(&mut self, w: &Work) -> Result<(), Stop> {
        let d = self.monos.len();
        // 文字 k を掛ける行列（列ごと）
        let mut times: Vec<Vec<Vec<Rat>>> = Vec::new();
        for k in 0..self.n {
            let mut cols = Vec::new();
            for m in &self.monos {
                let mut m = m.clone();
                m[k] += 1;
                cols.push(self.reduce(RatPol::from([(m, Rat::ONE)]), w)?);
            }
            times.push(cols);
        }
        let mut table: Vec<Vec<Vec<Rat>>> = Vec::new();
        for (i, m) in self.monos.iter().enumerate() {
            let row = match m.iter().position(|e| *e > 0) {
                None => (0..d).map(|j| (0..d).map(|l| if j == l { Rat::ONE } else { Rat::ZERO }).collect()).collect(),
                Some(k) => {
                    let mut less = m.clone();
                    less[k] -= 1;
                    let from = self.monos[..i].iter().position(|b| *b == less).ok_or(Stop)?;
                    table[from].iter().map(|v| combine(v, &times[k], w)).collect::<Result<Vec<_>, _>>()?
                }
            };
            table.push(row);
        }
        let trace: Vec<Rat> = table.iter().map(|row| row.iter().enumerate().fold(Rat::ZERO, |s, (j, v)| s + &v[j])).collect();
        self.traces = table.iter().map(|row| row.iter().map(|v| inner(v, &trace)).collect()).collect();
        self.table = table;
        Ok(())
    }

    fn times(&self, a: &[Rat], b: &[Rat], w: &Work) -> Result<Vec<Rat>, Stop> {
        let d = self.monos.len();
        let mut out = vec![Rat::ZERO; d];
        for (i, x) in a.iter().enumerate().filter(|(_, x)| !x.is_zero()) {
            let row = combine(b, &self.table[i], w)?;
            out.iter_mut().zip(row).for_each(|(o, r)| *o += r * x);
        }
        Ok(out)
    }

    /// $\#\{h>0\}-\#\{h<0\}$（実数の解の上で。h は剰余環の元）
    fn query(&self, h: &[Rat], w: &Work) -> Result<i64, Stop> {
        let d = self.monos.len();
        w.spend(d * d * d)?;
        let y = combine(h, &self.traces, w)?;
        let m: Mat = (0..d).map(|i| (0..d).map(|j| rat(inner(&self.table[i][j], &y))).collect()).collect();
        let (pos, neg) = signature(&m);
        Ok(pos as i64 - neg as i64)
    }

    /// 関係 `cuts` を全部満たす、相異なる実数の解の数
    pub fn count(&self, cuts: &Sys, w: &Work) -> Result<usize, Stop> {
        if self.monos.is_empty() {
            return Ok(0);
        }
        let one: Vec<Rat> = (0..self.monos.len()).map(|k| if self.monos[k].iter().all(|e| *e == 0) { Rat::ONE } else { Rat::ZERO }).collect();
        // 符号 s ∈ {−1, 0, 1} の所だけ 1 の式: s < 0 は (s² − s)/2、s ≠ 0 は s²、s ≤ 0 は 1 − (s² + s)/2、s = 0 は 1 − s²。2^k 倍して整数で足す
        let mut terms: Vec<(i64, Vec<Rat>)> = vec![(1, one)];
        for (p, r) in cuts {
            let g = self.reduce(p.t.iter().filter_map(|(e, c)| Some((e.clone(), c.as_rational()?))).collect_tree(), w)?;
            let g2 = self.times(&g, &g, w)?;
            let weights: [i64; 3] = match r {
                R::Lt => [0, -1, 1],
                R::Le => [2, -1, -1],
                R::Ne => [0, 0, 2],
                R::Eq => [2, 0, -2],
            };
            let mut next = Vec::new();
            for (c, h) in &terms {
                for (k, by) in weights.iter().enumerate().filter(|(_, b)| **b != 0) {
                    let h = match k {
                        0 => h.clone(),
                        1 => self.times(h, &g, w)?,
                        _ => self.times(h, &g2, w)?,
                    };
                    next.push((c * by, h));
                }
            }
            terms = next;
        }
        let mut sum = 0;
        for (c, h) in &terms {
            sum += c * self.query(h, w)?;
        }
        Ok((sum >> cuts.len()) as usize)
    }
}

fn inner(a: &[Rat], b: &[Rat]) -> Rat {
    a.iter().zip(b).filter(|(x, y)| !x.is_zero() && !y.is_zero()).fold(Rat::ZERO, |s, (x, y)| s + x.clone() * y)
}

/// $\sum_kv_k\,\text{cols}_k$
fn combine(v: &[Rat], cols: &[Vec<Rat>], w: &Work) -> Result<Vec<Rat>, Stop> {
    let mut out = vec![Rat::ZERO; cols.first().map_or(0, Vec::len)];
    for (x, col) in v.iter().zip(cols).filter(|(x, _)| !x.is_zero()) {
        w.spend(col.len())?;
        out.iter_mut().zip(col).filter(|(_, c)| !c.is_zero()).for_each(|(o, c)| *o += x.clone() * c);
    }
    Ok(out)
}

/// 解の近似値（文字が 3 つまで。求まらなければ None）
pub(super) fn points(ps: &[Pol], w: &Work) -> Option<Vec<Vec<f64>>> {
    let n = ps[0].n;
    let ts: Vec<Terms<3>> = ps.iter().filter(|p| !p.is_zero()).map(terms::<3>).collect();
    let found = solve_terms(&ts, n, &Budget::new(w.1), f64::INFINITY)?;
    Some(found.into_iter().map(|p| p[..n].to_vec()).collect())
}

/// 近似の点が、関係を（丸めの大きさの中で）満たすか
pub(super) fn nearly(cuts: &Sys, p: &[f64]) -> bool {
    cuts.iter().all(|(g, r)| {
        let (v, tol) = (g.approx(p), 1e-7 * (1e-12 + g.size(p)));
        match r {
            R::Eq => v.abs() <= tol,
            R::Ne => v.abs() > tol,
            R::Le => v <= tol,
            R::Lt => v < -tol,
        }
    })
}

/// 実数の解があるか
pub(super) enum Exists {
    No,
    /// 見つけた点の近似値（文字が多いと無い）
    Yes(Option<Vec<f64>>),
}

fn determinant(m: &[Vec<Pol>], w: &Work) -> Result<Pol, Stop> {
    if let [r] = m {
        return Ok(r[0].clone());
    }
    let mut out = Pol::zero(m[0][0].n);
    for (j, p) in m[0].iter().enumerate().filter(|(_, p)| !p.is_zero()) {
        let less: Vec<Vec<Pol>> = m[1..].iter().map(|r| r.iter().enumerate().filter(|(k, _)| *k != j).map(|(_, p)| p.clone()).collect()).collect();
        let t = p.mul(&determinant(&less, w)?, w)?;
        out = if j % 2 == 0 { out.add(&t) } else { out.sub(&t) };
    }
    Ok(out)
}

fn choices(n: usize, k: usize) -> Vec<Vec<usize>> {
    (0u32..1 << n).filter(|m| m.count_ones() as usize == k).map(|m| (0..n).filter(|i| m >> i & 1 == 1).collect()).collect()
}

/// 係数が有理数の関係の並びに、実数の解があるか。決められなければ Err
pub(super) fn exists(sys: &Sys, w: &Work) -> Result<Exists, Stop> {
    all_ways(sys, w).or_else(|Stop| sections(sys, w).ok_or(Stop))
}

/// 長くて決まらない連立は、文字を 1 つずつ小さな数に決めた切り口に解があるかを見る。あれば「ある」（厳密）。無くても「無い」とは言わない
fn sections(sys: &Sys, w: &Work) -> Option<Exists> {
    let n = sys.first()?.0.n;
    if n < 2 || sys.iter().filter(|r| r.1 == R::Eq).count() >= n {
        return None;
    }
    for (a, b) in [(0, 1), (1, 1), (-1, 1), (1, 2), (-1, 2), (2, 1), (-2, 1)] {
        for i in 0..n {
            let v = super::pol::div(&int(a), &int(b));
            let less = |p: &Pol| p.at(i, &v).renumber(n - 1, &|k| if k > i { k - 1 } else { k });
            let Some(cut) = super::project::simplified(&sys.iter().map(|(p, r)| (less(p), *r)).collect()) else { continue };
            let put = |mut p: Vec<f64>| {
                p.insert(i, v.approx());
                p
            };
            if cut.is_empty() {
                return Some(Exists::Yes(Some(put(vec![0.0; n - 1]))));
            }
            if let Ok(Exists::Yes(p)) = exists(&cut, &Work::new(w.1 / 4)) {
                return Some(Exists::Yes(p.map(put)));
            }
        }
    }
    None
}

/// 等号で効く不等式の選び方の全部で [`nearest`]
fn all_ways(sys: &Sys, w: &Work) -> Result<Exists, Stop> {
    let own = sys.first().map_or(0, |r| r.0.n);
    let open = sys.iter().filter(|r| matches!(r.1, R::Lt | R::Ne)).count();
    let n = own + open;
    let (mut eqs, mut cuts, mut slack) = (Vec::new(), Vec::new(), own);
    for (p, r) in sys {
        let p = p.renumber(n, &|i| i);
        match r {
            R::Eq => eqs.push(p),
            R::Le => cuts.push(p),
            _ => {
                let u = Pol::var(n, slack);
                slack += 1;
                let (by, one) = if *r == R::Lt { (u.mul(&u, w)?, int(1)) } else { (u, int(-1)) };
                eqs.push(p.mul(&by, w)?.add(&Pol::constant(n, one)));
            }
        }
    }
    let mut unknown = false;
    for on in 0u32..1u32.checked_shl(cuts.len() as u32).ok_or(Stop)? {
        let (active, rest): (Vec<usize>, Vec<usize>) = (0..cuts.len()).partition(|k| on >> k & 1 == 1);
        let f: Vec<Pol> = eqs.iter().cloned().chain(active.iter().map(|k| cuts[*k].clone())).collect();
        let rest: Sys = rest.iter().map(|k| (cuts[*k].clone(), R::Le)).collect();
        match nearest(&f, &rest, n, w) {
            Ok(Exists::Yes(p)) => return Ok(Exists::Yes(p.map(|p| p[..own].to_vec()))),
            Ok(Exists::No) => {}
            Err(Stop) => unknown = true,
        }
    }
    if unknown { Err(Stop) } else { Ok(Exists::No) }
}

/// f = 0 の上で、決めた点に最も近い点の候補のうち、`rest` を満たすものがあるか
fn nearest(f: &[Pol], rest: &Sys, n: usize, w: &Work) -> Result<Exists, Stop> {
    // 偶然の対称を避けた点
    const CENTERS: [[(i64, i64); 6]; 3] = [[(1, 3), (-2, 7), (3, 11), (-5, 13), (4, 17), (-6, 19)], [(-9, 7), (8, 5), (-6, 11), (3, 4), (-7, 9), (5, 8)], [(5, 2), (-7, 3), (9, 4), (-8, 7), (11, 5), (-3, 8)]];
    for c in CENTERS {
        let c: Vec<_> = c.iter().map(|(a, b)| super::pol::div(&int(*a), &int(*b))).collect();
        if f.is_empty() {
            let at = c[..n].to_vec();
            if super::project::holds(rest, &at) {
                return Ok(Exists::Yes(Some(at.iter().map(|v| v.approx()).collect())));
            }
            // 内側の点が無いかは、等号で効く選び方の側で決まる
            return Ok(Exists::No);
        }
        let mut all = f.to_vec();
        if f.len() < n {
            let mut rows: Vec<Vec<Pol>> = f.iter().map(|p| (0..n).map(|i| p.diff(i)).collect()).collect();
            rows.push((0..n).map(|i| Pol::var(n, i).sub(&Pol::constant(n, c[i].clone()))).collect());
            for cols in choices(n, rows.len()) {
                let m: Vec<Vec<Pol>> = rows.iter().map(|r| cols.iter().map(|k| r[*k].clone()).collect()).collect();
                all.push(determinant(&m, w)?);
            }
        }
        match ring(&all, w)? {
            Ring::Nothing => return Ok(Exists::No),
            Ring::Infinite => continue,
            Ring::Finite(q) => {
                if q.count(rest, w)? == 0 {
                    return Ok(Exists::No);
                }
                let near = if (2..=3).contains(&n) { points(&all, w).and_then(|ps| ps.into_iter().find(|p| nearly(rest, p))) } else { None };
                return Ok(Exists::Yes(near));
            }
        }
    }
    Err(Stop)
}
