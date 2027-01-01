//! 係数の体（有理数・平方根の数の複素数・小数の複素数）の上の多項式の計算。体ごとの違いは [`Field`] の中だけ。

use fieldnum::trees::CollectTree as _;
use std::collections::BTreeMap;

use num_complex::Complex64;

use crate::exact::num::Rat;
use crate::views::singular::numbers::Cx;

pub(crate) trait Field: Clone + PartialEq {
    fn zero() -> Self;
    fn one() -> Self;
    fn plus(&self, o: &Self) -> Self;
    fn times(&self, o: &Self) -> Self;
    fn minus_self(&self) -> Self;
    /// 逆数（0 なら None）
    fn inverse(&self) -> Option<Self>;
    /// 0 か（小数の体では、丸めの幅の中か）
    fn vanishes(&self) -> bool;
    fn of(q: &Rat) -> Self;
}

impl Field for Rat {
    fn zero() -> Rat {
        Rat::ZERO
    }
    fn one() -> Rat {
        Rat::ONE
    }
    fn plus(&self, o: &Rat) -> Rat {
        self.clone() + o
    }
    fn times(&self, o: &Rat) -> Rat {
        self.clone() * o
    }
    fn minus_self(&self) -> Rat {
        -self.clone()
    }
    fn inverse(&self) -> Option<Rat> {
        (!self.is_zero()).then(|| Rat::ONE / self)
    }
    fn vanishes(&self) -> bool {
        self.is_zero()
    }
    fn of(q: &Rat) -> Rat {
        q.clone()
    }
}

impl Field for Cx {
    fn zero() -> Cx {
        Cx::zero()
    }
    fn one() -> Cx {
        Cx::one()
    }
    fn plus(&self, o: &Cx) -> Cx {
        self.add(o)
    }
    fn times(&self, o: &Cx) -> Cx {
        self.mul(o)
    }
    fn minus_self(&self) -> Cx {
        self.neg()
    }
    fn inverse(&self) -> Option<Cx> {
        if self.is_zero() { None } else { Cx::inverse(self) }
    }
    fn vanishes(&self) -> bool {
        self.is_zero()
    }
    fn of(q: &Rat) -> Cx {
        Cx::rational(q.clone())
    }
}

/// 小数の計算で 0 とみなす幅
const TINY: f64 = 1e-9;

impl Field for Complex64 {
    fn zero() -> Complex64 {
        Complex64::new(0.0, 0.0)
    }
    fn one() -> Complex64 {
        Complex64::new(1.0, 0.0)
    }
    fn plus(&self, o: &Complex64) -> Complex64 {
        self + o
    }
    fn times(&self, o: &Complex64) -> Complex64 {
        self * o
    }
    fn minus_self(&self) -> Complex64 {
        -self
    }
    fn inverse(&self) -> Option<Complex64> {
        (self.norm() > 1e-300).then(|| self.inv())
    }
    fn vanishes(&self) -> bool {
        self.norm() < TINY
    }
    fn of(q: &Rat) -> Complex64 {
        Complex64::new(q.to_f64().value(), 0.0)
    }
}

pub(crate) fn near(c: &Cx) -> Complex64 {
    let (a, b) = c.approx();
    Complex64::new(a, b)
}

/// 多変数の多項式（鍵は変数ごとの指数。0 の項は持たない）
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Poly<F> {
    pub n: usize,
    pub t: BTreeMap<Vec<u32>, F>,
}

impl<F: Field> Poly<F> {
    pub fn zero(n: usize) -> Poly<F> {
        Poly { n, t: BTreeMap::new() }
    }

    pub fn constant(n: usize, c: F) -> Poly<F> {
        let mut p = Poly::zero(n);
        p.put(vec![0; n], c);
        p
    }

    pub fn var(n: usize, k: usize) -> Poly<F> {
        let mut e = vec![0; n];
        e[k] = 1;
        Poly { n, t: [(e, F::one())].into() }
    }

    pub fn put(&mut self, e: Vec<u32>, c: F) {
        let v = match self.t.get(&e) {
            Some(old) => old.plus(&c),
            None => c,
        };
        if v.vanishes() {
            self.t.remove(&e);
        } else {
            self.t.insert(e, v);
        }
    }

    pub fn is_zero(&self) -> bool {
        self.t.is_empty()
    }

    /// 全体の次数（0 の式は 0）
    pub fn degree(&self) -> u32 {
        self.t.keys().map(|e| e.iter().sum()).max().unwrap_or(0)
    }

    pub fn as_constant(&self) -> Option<F> {
        match self.t.len() {
            0 => Some(F::zero()),
            1 => self.t.iter().next().filter(|(e, _)| e.iter().all(|k| *k == 0)).map(|(_, c)| c.clone()),
            _ => None,
        }
    }

    pub fn add(&self, o: &Poly<F>) -> Poly<F> {
        let mut out = self.clone();
        o.t.iter().for_each(|(e, c)| out.put(e.clone(), c.clone()));
        out
    }

    pub fn neg(&self) -> Poly<F> {
        self.scale(&F::one().minus_self())
    }

    pub fn sub(&self, o: &Poly<F>) -> Poly<F> {
        self.add(&o.neg())
    }

    pub fn scale(&self, c: &F) -> Poly<F> {
        let mut out = Poly::zero(self.n);
        self.t.iter().for_each(|(e, v)| out.put(e.clone(), v.times(c)));
        out
    }

    pub fn mul(&self, o: &Poly<F>) -> Poly<F> {
        let mut out = Poly::zero(self.n);
        for (e, c) in &self.t {
            for (f, d) in &o.t {
                out.put(e.iter().zip(f).map(|(a, b)| a + b).collect(), c.times(d));
            }
        }
        out
    }

    pub fn pow(&self, k: u32) -> Poly<F> {
        (0..k).fold(Poly::constant(self.n, F::one()), |p, _| p.mul(self))
    }

    /// 変数 k の偏微分
    pub fn slope(&self, k: usize) -> Poly<F> {
        let mut out = Poly::zero(self.n);
        for (e, c) in self.t.iter().filter(|(e, _)| e[k] > 0) {
            let mut f = e.clone();
            f[k] -= 1;
            out.put(f, c.times(&F::of(&Rat::from(e[k]))));
        }
        out
    }

    /// 変数ごとに式を入れる（`m` は、入れる式の変数の数）
    pub fn composed(&self, into: &[Poly<F>], m: usize) -> Poly<F> {
        let mut powers: Vec<Vec<Poly<F>>> = into.iter().map(|_| vec![Poly::constant(m, F::one())]).collect();
        let mut out = Poly::zero(m);
        for (e, c) in &self.t {
            let mut now = Poly::constant(m, c.clone());
            for (k, d) in e.iter().enumerate().filter(|(_, d)| **d > 0) {
                while powers[k].len() <= *d as usize {
                    let next = powers[k][powers[k].len() - 1].mul(&into[k]);
                    powers[k].push(next);
                }
                now = now.mul(&powers[k][*d as usize]);
            }
            out = out.add(&now);
        }
        out
    }

    pub fn at(&self, p: &[F]) -> F {
        let mut out = F::zero();
        for (e, c) in &self.t {
            let mut now = c.clone();
            for (x, k) in p.iter().zip(e) {
                for _ in 0..*k {
                    now = now.times(x);
                }
            }
            out = out.plus(&now);
        }
        out
    }

    /// 割り切れるときの商
    pub fn over(&self, b: &Poly<F>) -> Option<Poly<F>> {
        let (lead, c) = b.t.iter().next_back()?;
        let c = c.inverse()?;
        let (mut rest, mut out) = (self.clone(), Poly::zero(self.n));
        while let Some((e, v)) = rest.t.iter().next_back() {
            let gap: Vec<u32> = e.iter().zip(lead).map(|(x, y)| x.checked_sub(*y)).collect::<Option<_>>()?;
            let one = Poly { n: self.n, t: [(gap.clone(), v.times(&c))].into() };
            let top = e.clone();
            rest = rest.sub(&b.mul(&one));
            // 小数の体で、先頭が丸めで残っても終わるように
            rest.t.remove(&top);
            out.t.extend(one.t);
        }
        Some(out)
    }

    pub fn map<G: Field>(&self, f: &dyn Fn(&F) -> G) -> Poly<G> {
        let mut out = Poly::zero(self.n);
        self.t.iter().for_each(|(e, c)| out.put(e.clone(), f(c)));
        out
    }

    /// 辞書式順序の先頭の係数を 1 に
    pub fn monic(&self) -> Poly<F> {
        self.t.values().next_back().and_then(F::inverse).map_or_else(|| self.clone(), |c| self.scale(&c))
    }
}

// ---------------------------------------------------------------------------
// 1 変数（低い次数から。末尾の 0 は持たない）
// ---------------------------------------------------------------------------

pub(crate) type Line<F> = Vec<F>;

pub(crate) fn trimmed<F: Field>(mut c: Line<F>) -> Line<F> {
    while c.last().is_some_and(F::vanishes) {
        c.pop();
    }
    c
}

pub(crate) fn sum<F: Field>(a: &[F], b: &[F]) -> Line<F> {
    trimmed((0..a.len().max(b.len())).map(|k| match (a.get(k), b.get(k)) { (Some(x), Some(y)) => x.plus(y), (Some(x), None) | (None, Some(x)) => x.clone(), _ => F::zero() }).collect())
}

pub(crate) fn multiple<F: Field>(a: &[F], c: &F) -> Line<F> {
    trimmed(a.iter().map(|x| x.times(c)).collect())
}

pub(crate) fn product<F: Field>(a: &[F], b: &[F]) -> Line<F> {
    if a.is_empty() || b.is_empty() {
        return Vec::new();
    }
    let mut out = vec![F::zero(); a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            out[i + j] = out[i + j].plus(&x.times(y));
        }
    }
    trimmed(out)
}

/// 商と余り（b は 0 でない）
pub(crate) fn quotient<F: Field>(a: &[F], b: &[F]) -> Option<(Line<F>, Line<F>)> {
    let top = b.last()?.inverse()?;
    let mut r = trimmed(a.to_vec());
    let mut q = vec![F::zero(); (r.len() + 1).saturating_sub(b.len())];
    while r.len() >= b.len() {
        let k = r.len() - b.len();
        let c = r.last()?.times(&top);
        for (i, v) in b.iter().enumerate() {
            r[k + i] = r[k + i].plus(&v.times(&c).minus_self());
        }
        r.pop();
        r = trimmed(r);
        q[k] = c;
    }
    Some((trimmed(q), r))
}

/// 最大公約数（先頭の係数は 1）
pub(crate) fn shared<F: Field>(a: &[F], b: &[F]) -> Option<Line<F>> {
    let (mut a, mut b) = (trimmed(a.to_vec()), trimmed(b.to_vec()));
    while !b.is_empty() {
        let r = quotient(&a, &b)?.1;
        a = b;
        b = r;
    }
    let c = a.last()?.inverse()?;
    Some(multiple(&a, &c))
}

/// a の、b を法とする逆元（互いに素でなければ None）
pub(crate) fn inverse_mod<F: Field>(a: &[F], b: &[F]) -> Option<Line<F>> {
    let (mut r0, mut r1) = (b.to_vec(), quotient(a, b)?.1);
    let (mut s0, mut s1): (Line<F>, Line<F>) = (Vec::new(), vec![F::one()]);
    while r1.len() > 1 {
        let (q, r) = quotient(&r0, &r1)?;
        let s = sum(&s0, &multiple(&product(&q, &s1), &F::one().minus_self()));
        (r0, r1, s0, s1) = (r1, r, s1, s);
    }
    let c = r1.first()?.inverse()?;
    Some(quotient(&multiple(&s1, &c), b)?.1)
}

// ---------------------------------------------------------------------------
// 連立 1 次方程式
// ---------------------------------------------------------------------------

/// 行ごとの 0 でない成分
pub(crate) type Sparse<F> = BTreeMap<usize, F>;

/// 被約な階段の形に足していく行列
pub(crate) struct Echelon<F> {
    rows: BTreeMap<usize, Sparse<F>>,
}

impl<F: Field> Echelon<F> {
    pub fn new() -> Echelon<F> {
        Echelon { rows: BTreeMap::new() }
    }

    /// 今の行で消した残り
    pub fn reduced(&self, mut r: Sparse<F>) -> Sparse<F> {
        let mut from = 0;
        while let Some((k, c)) = r.range(from..).find(|(k, _)| self.rows.contains_key(k)).map(|(k, c)| (*k, c.minus_self())) {
            for (j, v) in &self.rows[&k] {
                let now = r.get(j).map_or_else(|| v.times(&c), |x| x.plus(&v.times(&c)));
                if now.vanishes() || *j == k { r.remove(j); } else { r.insert(*j, now); }
            }
            from = k + 1;
        }
        r
    }

    /// 行を足す。階数が増えたか
    pub fn push(&mut self, r: Sparse<F>) -> bool {
        let r = self.reduced(r);
        let Some((k, c)) = r.iter().next().and_then(|(k, v)| Some((*k, v.inverse()?))) else { return false };
        let r: Sparse<F> = r.into_iter().map(|(j, v)| (j, v.times(&c))).collect_tree();
        for old in self.rows.values_mut() {
            let Some(c) = old.get(&k).map(F::minus_self) else { continue };
            for (j, v) in &r {
                let now = old.get(j).map_or_else(|| v.times(&c), |x| x.plus(&v.times(&c)));
                if now.vanishes() || *j == k { old.remove(j); } else { old.insert(*j, now); }
            }
        }
        self.rows.insert(k, r);
        true
    }

    /// 先頭の列の番号
    pub fn heads(&self) -> Vec<usize> {
        self.rows.keys().copied().collect()
    }

    pub fn row(&self, head: usize) -> Option<&Sparse<F>> {
        self.rows.get(&head)
    }

    /// 全部の行が 0 になるベクトル（長さ m）の基底
    pub fn kernel(&self, m: usize) -> Vec<Vec<F>> {
        (0..m).filter(|k| !self.rows.contains_key(k)).map(|free| {
            let mut v = vec![F::zero(); m];
            v[free] = F::one();
            for (k, r) in &self.rows {
                if let Some(c) = r.get(&free) {
                    v[*k] = c.minus_self();
                }
            }
            v
        }).collect()
    }
}
