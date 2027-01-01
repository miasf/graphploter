//! 係数が平方根の数（[`QRad`]。有理数を含む）の多変数の多項式と、その 2 次式の線形代数。
//!
//! 符号・0 かどうかはちょうど決まる。長い計算は [`Work`] で仕事の量を数え、超えたら「決められない」にする（時計は見ない）

use fieldnum::trees::CollectTree as _;
use crate::exact::algebraic::QRad;
use crate::exact::num::{self, Int, Rat};
use std::cell::Cell;
use std::collections::BTreeMap;

pub(super) type K = QRad;

pub(super) fn int(v: i64) -> K {
    QRad::rational(Rat::from(Int::from(v)))
}

pub(super) fn rat(q: Rat) -> K {
    QRad::rational(q)
}

pub(super) fn zero() -> K {
    rat(Rat::ZERO)
}

/// $a/b$（b は 0 でない）
pub(super) fn div(a: &K, b: &K) -> K {
    a.mul(&b.inverse().expect("0 で割らない"))
}

/// 計算を途中でやめた
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Stop;

/// 仕事の量の残りと、基底（[`super::ideal`]）1 つに使ってよい手間
pub(super) struct Work(Cell<u64>, pub u64);

impl Work {
    pub fn new(n: u64) -> Work {
        Work(Cell::new(n), n)
    }

    pub fn spend(&self, n: usize) -> Result<(), Stop> {
        let left = self.0.get().saturating_sub(n as u64);
        self.0.set(left);
        if left == 0 {
            return Err(Stop);
        }
        crate::effort::charge(n as u64 * 16);
        if crate::effort::over() { Err(Stop) } else { Ok(()) }
    }
}

/// 多項式。鍵は変数ごとの指数
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Pol {
    pub n: usize,
    pub t: BTreeMap<Vec<u16>, K>,
}

impl Pol {
    pub fn zero(n: usize) -> Pol {
        Pol { n, t: BTreeMap::new() }
    }

    pub fn constant(n: usize, c: K) -> Pol {
        let mut p = Pol::zero(n);
        p.put(vec![0; n], c);
        p
    }

    pub fn var(n: usize, i: usize) -> Pol {
        let mut e = vec![0; n];
        e[i] = 1;
        let mut p = Pol::zero(n);
        p.put(e, int(1));
        p
    }

    /// 項を 1 つ足す
    pub fn put(&mut self, e: Vec<u16>, c: K) {
        if c.is_zero() {
            return;
        }
        let v = match self.t.get(&e) {
            Some(old) => old.add(&c),
            None => c,
        };
        if v.is_zero() {
            self.t.remove(&e);
        } else {
            self.t.insert(e, v);
        }
    }

    pub fn is_zero(&self) -> bool {
        self.t.is_empty()
    }

    /// 定数なら、その値
    pub fn as_constant(&self) -> Option<K> {
        match self.t.len() {
            0 => Some(zero()),
            1 => self.t.get(&vec![0; self.n]).cloned(),
            _ => None,
        }
    }

    pub fn add(&self, o: &Pol) -> Pol {
        let mut out = self.clone();
        o.t.iter().for_each(|(e, c)| out.put(e.clone(), c.clone()));
        out
    }

    pub fn scale(&self, k: &K) -> Pol {
        Pol { n: self.n, t: if k.is_zero() { BTreeMap::new() } else { self.t.iter().map(|(e, c)| (e.clone(), c.mul(k))).collect_tree() } }
    }

    pub fn neg(&self) -> Pol {
        Pol { n: self.n, t: self.t.iter().map(|(e, c)| (e.clone(), c.neg())).collect_tree() }
    }

    pub fn sub(&self, o: &Pol) -> Pol {
        self.add(&o.neg())
    }

    pub fn mul(&self, o: &Pol, w: &Work) -> Result<Pol, Stop> {
        w.spend(self.t.len() * o.t.len() + 1)?;
        let mut out = Pol::zero(self.n);
        for (a, c) in &self.t {
            for (b, d) in &o.t {
                let e = a.iter().zip(b).map(|(x, y)| x.checked_add(*y)).collect::<Option<Vec<u16>>>().ok_or(Stop)?;
                out.put(e, c.mul(d));
            }
        }
        Ok(out)
    }

    pub fn pow(&self, k: u32, w: &Work) -> Result<Pol, Stop> {
        let mut out = Pol::constant(self.n, int(1));
        for _ in 0..k {
            out = out.mul(self, w)?;
        }
        Ok(out)
    }

    pub fn uses(&self, i: usize) -> bool {
        self.t.keys().any(|e| e[i] > 0)
    }

    pub fn deg_in(&self, i: usize) -> usize {
        self.t.keys().map(|e| e[i] as usize).max().unwrap_or(0)
    }

    /// 変数 `s` だけで数えた次数
    pub fn deg_over(&self, s: &[usize]) -> usize {
        self.t.keys().map(|e| s.iter().map(|i| e[*i] as usize).sum()).max().unwrap_or(0)
    }

    /// 変数 i の多項式とみた係数（0 次から）
    pub fn coefs(&self, i: usize) -> Vec<Pol> {
        let mut out = vec![Pol::zero(self.n); self.deg_in(i) + 1];
        for (e, c) in &self.t {
            let mut f = e.clone();
            f[i] = 0;
            out[e[i] as usize].put(f, c.clone());
        }
        out
    }

    /// 変数 i に式を入れる
    pub fn put_in(&self, i: usize, v: &Pol, w: &Work) -> Result<Pol, Stop> {
        if !self.uses(i) {
            return Ok(self.clone());
        }
        let mut out = Pol::zero(self.n);
        for c in self.coefs(i).iter().rev() {
            out = out.mul(v, w)?.add(c);
        }
        Ok(out)
    }

    /// 変数 i に数を入れる
    pub fn at(&self, i: usize, v: &K) -> Pol {
        let mut out = Pol::zero(self.n);
        for (e, c) in &self.t {
            let mut f = e.clone();
            f[i] = 0;
            out.put(f, (0..e[i]).fold(c.clone(), |c, _| c.mul(v)));
        }
        out
    }

    /// 全部の変数に数を入れた値
    pub fn value(&self, v: &[K]) -> K {
        self.t.iter().fold(zero(), |s, (e, c)| {
            let term = e.iter().zip(v).fold(c.clone(), |c, (k, v)| (0..*k).fold(c, |c, _| c.mul(v)));
            s.add(&term)
        })
    }

    pub fn approx(&self, v: &[f64]) -> f64 {
        self.t.iter().map(|(e, c)| e.iter().zip(v).fold(c.approx(), |c, (k, v)| c * v.powi(i32::from(*k)))).sum()
    }

    /// 項の大きさの和（[`Pol::approx`] の丸めの目安）
    pub fn size(&self, v: &[f64]) -> f64 {
        self.t.iter().map(|(e, c)| e.iter().zip(v).fold(c.approx().abs(), |c, (k, v)| c * v.abs().powi(i32::from(*k)))).sum()
    }

    pub fn diff(&self, i: usize) -> Pol {
        let mut out = Pol::zero(self.n);
        for (e, c) in self.t.iter().filter(|(e, _)| e[i] > 0) {
            let mut f = e.clone();
            f[i] -= 1;
            out.put(f, c.scale(&Rat::from(Int::from(e[i]))));
        }
        out
    }

    /// 変数の番号を付け替える（`to(i)` は、使っている変数 i の新しい番号）
    pub fn renumber(&self, n: usize, to: &dyn Fn(usize) -> usize) -> Pol {
        let mut out = Pol::zero(n);
        for (e, c) in &self.t {
            let mut f = vec![0; n];
            e.iter().enumerate().filter(|(_, k)| **k > 0).for_each(|(i, k)| f[to(i)] += k);
            out.put(f, c.clone());
        }
        out
    }

    /// 全部の項を割り切る、変数 i の最大のべき
    pub fn content_in(&self, i: usize) -> u16 {
        self.t.keys().map(|e| e[i]).min().unwrap_or(0)
    }

    pub fn divided(&self, i: usize, k: u16) -> Pol {
        let less = |e: &Vec<u16>| {
            let mut e = e.clone();
            e[i] -= k;
            e
        };
        Pol { n: self.n, t: self.t.iter().map(|(e, c)| (less(e), c.clone())).collect_tree() }
    }

    /// 係数が全部有理数か
    pub fn rational(&self) -> bool {
        self.t.values().all(|c| c.as_rational().is_some())
    }

    /// 分母を払い、係数の公約数で割る（正の数倍だけ。符号は変えない）
    pub fn tidy(&self) -> Pol {
        let l = self.t.values().fold(Int::ONE, |l, c| num::lcm(&l, &c.denominator_lcm()));
        let p = self.scale(&rat(Rat::from(l)));
        let ints: Option<Vec<Int>> = p.t.values().map(|c| num::as_int(&c.as_rational()?)).collect();
        match ints.map(|v| v.iter().fold(Int::ZERO, |g, c| num::gcd(&g, c))) {
            Some(g) if g > Int::ONE => p.scale(&rat(Rat::ONE / Rat::from(g))),
            _ => p,
        }
    }

    /// 2 次以下の式を $x^\top Ax+b\cdot x+c$ に。`s` のほかの変数か 3 次以上の項があれば None
    pub fn quadratic(&self, s: &[usize]) -> Option<(Mat, Vec<K>, K)> {
        let m = s.len();
        let (mut a, mut b, mut c) = (vec![vec![zero(); m]; m], vec![zero(); m], zero());
        let half = div(&int(1), &int(2));
        for (e, v) in &self.t {
            let on: Vec<(usize, u16)> = e.iter().enumerate().filter(|(_, k)| **k > 0).map(|(i, k)| (i, *k)).collect();
            let at = |i: usize| s.iter().position(|j| *j == i);
            match on.as_slice() {
                [] => c = v.clone(),
                [(i, 1)] => b[at(*i)?] = v.clone(),
                [(i, 2)] => {
                    let i = at(*i)?;
                    a[i][i] = v.clone();
                }
                [(i, 1), (j, 1)] => {
                    let (i, j) = (at(*i)?, at(*j)?);
                    a[i][j] = v.mul(&half);
                    a[j][i] = a[i][j].clone();
                }
                _ => return None,
            }
        }
        Some((a, b, c))
    }
}

pub(super) type Mat = Vec<Vec<K>>;

pub(super) fn dot(a: &[K], b: &[K]) -> K {
    a.iter().zip(b).fold(zero(), |s, (x, y)| s.add(&x.mul(y)))
}

pub(super) fn apply(a: &Mat, x: &[K]) -> Vec<K> {
    a.iter().map(|r| dot(r, x)).collect()
}

/// 行を掃き出した形と、軸の列（`cols` 列目まで）
pub(super) fn reduced(mut m: Mat, cols: usize) -> (Mat, Vec<usize>) {
    let mut pivots = Vec::new();
    for c in 0..cols {
        let r = pivots.len();
        let Some(k) = (r..m.len()).find(|k| !m[*k][c].is_zero()) else { continue };
        m.swap(r, k);
        let inv = m[r][c].inverse().expect("0 でない");
        m[r].iter_mut().for_each(|x| *x = x.mul(&inv));
        let own = m[r].clone();
        for (_, row) in m.iter_mut().enumerate().filter(|(j, _)| *j != r) {
            let f = row[c].clone();
            if !f.is_zero() {
                row.iter_mut().zip(&own).for_each(|(x, o)| *x = x.sub(&f.mul(o)));
            }
        }
        pivots.push(c);
    }
    (m, pivots)
}

/// $Ax=b$ の解 1 つ（無ければ None）
pub(super) fn solve(a: &Mat, b: &[K]) -> Option<Vec<K>> {
    let n = a.first().map_or(0, Vec::len);
    let rows = a.iter().zip(b).map(|(r, b)| r.iter().cloned().chain([b.clone()]).collect()).collect();
    let (m, pivots) = reduced(rows, n);
    if m[pivots.len()..].iter().any(|r| !r[n].is_zero()) {
        return None;
    }
    let mut x = vec![zero(); n];
    pivots.iter().zip(&m).for_each(|(c, r)| x[*c] = r[n].clone());
    Some(x)
}

/// $Ax=0$ の解の基底（n は列の数）
pub(super) fn kernel(a: &Mat, n: usize) -> Vec<Vec<K>> {
    let (m, pivots) = reduced(a.clone(), n);
    (0..n)
        .filter(|c| !pivots.contains(c))
        .map(|f| {
            let mut x = vec![zero(); n];
            x[f] = int(1);
            pivots.iter().zip(&m).for_each(|(c, r)| x[*c] = r[f].neg());
            x
        })
        .collect()
}

pub(super) fn transpose(a: &Mat) -> Mat {
    (0..a.first().map_or(0, Vec::len)).map(|j| a.iter().map(|r| r[j].clone()).collect()).collect()
}

pub(super) fn product(a: &Mat, b: &Mat) -> Mat {
    let t = transpose(b);
    a.iter().map(|r| t.iter().map(|c| dot(r, c)).collect()).collect()
}

/// 対称行列の正・負の固有値の数（合同変換で対角にする）
pub(super) fn signature(a: &Mat) -> (usize, usize) {
    let mut m = a.clone();
    let (mut pos, mut neg) = (0, 0);
    while !m.is_empty() {
        let n = m.len();
        let k = match (0..n).find(|k| !m[*k][*k].is_zero()) {
            Some(k) => k,
            None => {
                // 対角がすべて 0: 0 でない成分 (i, j) の行と列 j を i に足すと、対角に 2m_ij が出る
                let Some((i, j)) = (0..n).flat_map(|i| (0..n).map(move |j| (i, j))).find(|(i, j)| !m[*i][*j].is_zero()) else { break };
                for c in 0..n {
                    m[i][c] = m[i][c].add(&m[j][c]);
                }
                for row in m.iter_mut() {
                    row[i] = row[i].add(&row[j]);
                }
                i
            }
        };
        if m[k][k].sign() > 0 { pos += 1 } else { neg += 1 }
        let inv = m[k][k].inverse().expect("0 でない");
        let row = m[k].clone();
        let keep: Vec<usize> = (0..n).filter(|i| *i != k).collect();
        m = keep
            .iter()
            .map(|i| {
                let f = row[*i].mul(&inv);
                keep.iter().map(|j| m[*i][*j].sub(&f.mul(&row[*j]))).collect()
            })
            .collect();
    }
    (pos, neg)
}
