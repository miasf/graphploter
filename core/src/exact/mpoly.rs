//! 多変数の多項式（係数は有理数）と、その分数（文書 8 の IG0）。
//!
//! 不定積分の答えを微分して中身に戻ることを記号で確かめる（[`super::zero_test`]）ときと、
//! 三角関数の有理式の置換（$\sin x$・$\cos x$ の 2 変数の有理式。[`super::integrate`]）に使う。
//! 分数は約分しない（0 かどうかを見るだけなので、分子が 0 になれば足りる）。大きさは仕事の量で数え、上限を超えたら [`Big`]

use super::num::Rat;
use super::poly::Poly;
use super::terms::{Exps, Sorted, Terms};
use dashu::base::BitTest;
use std::collections::BTreeMap;

/// 式が大きくなりすぎた（項の数の上限を超えた）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Big;

/// 1 つの多項式の項の数の上限
const MAX_TERMS: usize = 20_000;

/// べきの係数のビット数の上限（$3^{34000000}$ を整数で作らない）
const MAX_COEFF_BITS: u64 = 1 << 20;

/// $v\mathrel{+}=c$。整数どうしなら、約分をしない
fn add_to(v: &mut Rat, c: &Rat) {
    if v.is_int() && c.is_int() {
        *v = Rat::from(v.numerator() + c.numerator());
    } else {
        *v += c;
    }
}

/// $ab$。整数どうしなら、約分をしない
fn times(a: &Rat, b: &Rat) -> Rat {
    if a.is_int() && b.is_int() { Rat::from(a.numerator() * b.numerator()) } else { a.clone() * b }
}

/// 項 $c\,x^e$ を足す（0 になれば消す）
fn join(t: &mut Sorted, e: Exps, c: &Rat) {
    t.join(e, c, add_to);
}

/// 順に並んだ項どうしの和（0 になった項は消す）
fn merged(a: &Sorted, b: &Sorted) -> Sorted {
    let mut out: Vec<(Exps, Rat)> = Vec::with_capacity(a.len() + b.len());
    let (mut a, mut b) = (a.iter().peekable(), b.iter().peekable());
    loop {
        let side = match (a.peek(), b.peek()) {
            (Some(x), Some(y)) => x.0.cmp(y.0),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => return Sorted::ready(out),
        };
        match side {
            // a の項は、値が 0 でもそのまま残す（[`join`] は、足す側だけを見る）
            std::cmp::Ordering::Less => out.extend(a.next().map(|(e, c)| (e.clone(), c.clone()))),
            std::cmp::Ordering::Greater => out.extend(b.next().filter(|(_, c)| !c.is_zero()).map(|(e, c)| (e.clone(), c.clone()))),
            std::cmp::Ordering::Equal => {
                if let (Some((e, c)), Some((_, d))) = (a.next(), b.next()) {
                    let mut v = c.clone();
                    add_to(&mut v, d);
                    if !v.is_zero() {
                        out.push((e.clone(), v));
                    }
                }
            }
        }
    }
}

/// 項の組がこれより多い積は、木に足していく（1 本の並びに入れていくと、後ろをずらす手間が増える）
const SMALL_PRODUCT: usize = 256;

/// 多変数の多項式。鍵は変数ごとの指数（長さは変数の数）
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MPoly {
    pub n: usize,
    pub t: Terms,
}

impl MPoly {
    pub fn zero(n: usize) -> MPoly {
        MPoly { n, t: Terms::default() }
    }

    pub fn constant(n: usize, c: Rat) -> MPoly {
        let mut p = MPoly::zero(n);
        if !c.is_zero() {
            p.t.insert(vec![0; n], c);
        }
        p
    }

    pub fn one(n: usize) -> MPoly {
        MPoly::constant(n, Rat::ONE)
    }

    /// 変数 i
    pub fn var(n: usize, i: usize) -> MPoly {
        let mut e = vec![0; n];
        e[i] = 1;
        let mut p = MPoly::zero(n);
        p.t.insert(e, Rat::ONE);
        p
    }

    pub fn is_zero(&self) -> bool {
        self.t.is_empty()
    }

    /// 定数なら、その値
    pub fn as_constant(&self) -> Option<Rat> {
        if self.t.is_empty() {
            return Some(Rat::ZERO);
        }
        if self.t.len() == 1 {
            let (e, c) = self.t.iter().next().unwrap();
            if e.iter().all(|k| *k == 0) {
                return Some(c.clone());
            }
        }
        None
    }

    fn is_one(&self) -> bool {
        self.t.len() == 1 && self.t.iter().all(|(e, c)| *c == Rat::ONE && e.iter().all(|k| *k == 0))
    }

    pub fn len(&self) -> usize {
        self.t.len()
    }

    fn check(self) -> Result<MPoly, Big> {
        super::spend(self.t.len() as u64);
        if self.t.len() > MAX_TERMS {
            Err(Big)
        } else {
            Ok(self)
        }
    }

    pub fn add(&self, o: &MPoly) -> Result<MPoly, Big> {
        // 片方が 0 なら、もう片方のまま
        if o.t.is_empty() {
            return self.clone().check();
        }
        if self.t.is_empty() && o.t.values().all(|c| !c.is_zero()) {
            return MPoly { n: self.n, t: o.t.clone() }.check();
        }
        MPoly { n: self.n, t: merged(&self.t, &o.t).into() }.check()
    }

    /// その場で足す（`x = x.add(o)?` と同じ。全体を写さない）
    pub(crate) fn plus(&mut self, o: &MPoly) -> Result<(), Big> {
        if self.t.is_empty() {
            *self = self.add(o)?;
            return Ok(());
        }
        if !o.t.is_empty() {
            if o.t.len() * 8 < self.t.len() {
                let t = &mut *self.t;
                for (e, c) in &o.t {
                    join(t, e.clone(), c);
                }
            } else {
                self.t = merged(&self.t, &o.t).into();
            }
        }
        super::spend(self.t.len() as u64);
        if self.t.len() > MAX_TERMS { Err(Big) } else { Ok(()) }
    }

    /// 割り切れるときの商（辞書式の順の先頭の項で割っていく）。`each` は 1 歩ごとに、残り・商・割る式の項の数の和を受け取る。
    /// 残りはその場で引く（数える仕事の量は、1 歩ごとに `add`・`mul`・`sub` を呼ぶのと同じ）
    pub(crate) fn divided<E: From<Big>>(&self, q: &MPoly, each: &mut dyn FnMut(usize) -> Result<(), E>) -> Result<Option<MPoly>, E> {
        let Some((qe, qc)) = q.t.iter().next_back() else { return Ok(None) };
        let mut rest: Sorted = (*self.t).clone();
        // 大きい項から順に出るので、後ろから
        let mut out: Vec<(Exps, Rat)> = Vec::new();
        while let Some((e, c)) = rest.iter().next_back() {
            if e.iter().zip(qe).any(|(a, b)| a < b) {
                return Ok(None);
            }
            each(rest.len() + out.len() + q.t.len())?;
            let (k, by): (Exps, Rat) = (e.iter().zip(qe).map(|(a, b)| a - b).collect(), c.clone() / qc);
            let less = -by.clone();
            out.push((k.clone(), by));
            for (f, d) in &q.t {
                let e = k.plus(f).ok_or(Big)?;
                join(&mut rest, e, &times(&less, d));
            }
            super::spend((out.len() + q.t.len() + rest.len()) as u64);
            if [out.len(), q.t.len(), rest.len()].iter().any(|n| *n > MAX_TERMS) {
                return Err(Big.into());
            }
        }
        out.reverse();
        Ok(Some(MPoly { n: self.n, t: Sorted::ready(out).into() }))
    }

    pub fn neg(&self) -> MPoly {
        MPoly { n: self.n, t: Sorted::ready(self.t.iter().map(|(e, c)| (e.clone(), -c.clone())).collect()).into() }
    }

    pub fn sub(&self, o: &MPoly) -> Result<MPoly, Big> {
        self.add(&o.neg())
    }

    pub fn scale(&self, c: &Rat) -> MPoly {
        if c.is_zero() {
            return MPoly::zero(self.n);
        }
        MPoly { n: self.n, t: Sorted::ready(self.t.iter().map(|(e, v)| (e.clone(), times(v, c))).collect()).into() }
    }

    pub fn mul(&self, o: &MPoly) -> Result<MPoly, Big> {
        if self.t.len().saturating_mul(o.t.len()) > MAX_TERMS * 8 {
            return Err(Big);
        }
        // 1 を掛けるなら、もう片方のまま
        for (a, b) in [(self, o), (o, self)] {
            if a.is_one() && b.t.values().all(|c| !c.is_zero()) {
                return MPoly { n: self.n, t: b.t.clone() }.check();
            }
        }
        // 項が 1 つだけの式を掛けても、項の並びの順は変わらない
        for (a, b) in [(self, o), (o, self)] {
            if let (1, Some((e1, c1))) = (a.t.len(), a.t.iter().next()) {
                let mut terms = b.t.iter().map(|(e2, c2)| Some((e1.plus(e2)?, times(c1, c2)))).collect::<Option<Vec<_>>>().ok_or(Big)?;
                terms.retain(|(_, c)| !c.is_zero());
                return MPoly { n: self.n, t: Sorted::ready(terms).into() }.check();
            }
        }
        if self.t.len() * o.t.len() <= SMALL_PRODUCT {
            let mut t = Sorted::default();
            for (e1, c1) in &self.t {
                for (e2, c2) in &o.t {
                    add_to(t.at(e1.plus(e2).ok_or(Big)?), &times(c1, c2));
                }
            }
            t.retain(|_, c| !c.is_zero());
            return MPoly { n: self.n, t: t.into() }.check();
        }
        let mut t: BTreeMap<Exps, Rat> = BTreeMap::new();
        for (e1, c1) in &self.t {
            for (e2, c2) in &o.t {
                add_to(t.entry(e1.plus(e2).ok_or(Big)?).or_insert(Rat::ZERO), &times(c1, c2));
            }
        }
        t.retain(|_, c| !c.is_zero());
        MPoly { n: self.n, t: t.into() }.check()
    }

    pub fn pow(&self, k: u32) -> Result<MPoly, Big> {
        // 1 つの項のべきは、指数と係数だけで決まる（$e^{-36000000}$ を 3600 万回の掛け算にしない）
        if self.t.len() == 1 && k > 1 {
            let (e, c) = self.t.iter().next().unwrap();
            let e = e.iter().map(|a| a.checked_mul(k)).collect::<Option<Exps>>().ok_or(Big)?;
            let one = c.numerator().is_one() || (-c.numerator()).is_one();
            let bits = (c.numerator().bit_len() + c.denominator().bit_len()) as u64;
            if !(one && c.denominator().is_one()) && bits * u64::from(k) > MAX_COEFF_BITS {
                return Err(Big);
            }
            return Ok(MPoly { n: self.n, t: [(e, c.pow(k as isize))].into() });
        }
        // 2 つ以上の項のべきは、項の数が指数より増える
        if self.t.len() > 1 && k as usize > MAX_TERMS {
            return Err(Big);
        }
        if self.t.is_empty() {
            return Ok(if k == 0 { MPoly::one(self.n) } else { self.clone() });
        }
        let mut acc = MPoly::one(self.n);
        for _ in 0..k {
            acc = acc.mul(self)?;
        }
        Ok(acc)
    }

    /// 変数 i の次数
    pub fn deg_in(&self, i: usize) -> u32 {
        self.t.degree(i)
    }

    /// 変数 i を −(変数 i) にする
    pub fn flip(&self, i: usize) -> MPoly {
        MPoly { n: self.n, t: self.t.iter().map(|(e, c)| (e.clone(), if e[i] % 2 == 1 { -c.clone() } else { c.clone() })).collect() }
    }

    /// 変数 i の指数が全部偶数か
    pub fn even_in(&self, i: usize) -> bool {
        self.t.keys().all(|e| e[i] % 2 == 0)
    }

    /// 変数 i の指数が全部奇数か（0 の多項式は真）
    pub fn odd_in(&self, i: usize) -> bool {
        self.t.keys().all(|e| e[i] % 2 == 1)
    }

    /// 変数 i で 1 回割る（全部の項が i を含むときだけ）
    pub fn div_var(&self, i: usize) -> Option<MPoly> {
        if self.t.keys().any(|e| e[i] == 0) {
            return None;
        }
        let mut t = Vec::with_capacity(self.t.len());
        for (e, c) in &self.t {
            let mut e = e.clone();
            e[i] -= 1;
            t.push((e, c.clone()));
        }
        // どの項も同じだけ減るので、並びの順は変わらない
        Some(MPoly { n: self.n, t: Sorted::ready(t).into() })
    }

    /// 関係 $v_i^k = r$（r の変数 i の次数は k 未満）で、変数 i の次数を k 未満にする
    pub fn reduce(&self, i: usize, k: u32, r: &MPoly) -> Result<MPoly, Big> {
        let mut cur = self.clone();
        for _ in 0..64 {
            if cur.deg_in(i) < k {
                return Ok(cur);
            }
            let mut keep = MPoly::zero(self.n);
            let mut acc: BTreeMap<Exps, Rat> = BTreeMap::new();
            for (e, c) in &cur.t {
                if e[i] >= k {
                    let mut e2 = e.clone();
                    e2[i] -= k;
                    // その場で足す（項ごとに全体を写すと、項の数の 2 乗の手間になる）
                    for (er, cr) in &r.t {
                        add_to(acc.entry(e2.plus(er).ok_or(Big)?).or_insert(Rat::ZERO), &times(c, cr));
                    }
                    super::spend(r.t.len() as u64);
                    if acc.len() > 2 * MAX_TERMS {
                        return Err(Big);
                    }
                } else {
                    keep.t.insert(e.clone(), c.clone());
                }
            }
            acc.retain(|_, c| !c.is_zero());
            cur = keep.add(&MPoly { n: self.n, t: acc.into() }.check()?)?;
        }
        Err(Big)
    }

    /// 1 変数の有理関数に直す: 変数 j の $v_j^k$ を `f(j, k)`（分子, 分母）で置き換える
    pub fn to_univariate(&self, f: &dyn Fn(usize, u32) -> Option<(Poly, Poly)>) -> Option<(Poly, Poly)> {
        // 項ごとに (分子, 分母) を作り、分母が同じものは足す
        let mut groups: Vec<(Poly, Poly)> = Vec::new();
        for (e, c) in &self.t {
            let mut n = Poly::constant(c.clone());
            let mut d = Poly::constant(Rat::ONE);
            for (j, k) in e.iter().enumerate() {
                if *k == 0 {
                    continue;
                }
                let (a, b) = f(j, *k)?;
                n = n.mul(&a);
                d = d.mul(&b);
            }
            match groups.iter_mut().find(|(_, gd)| *gd == d) {
                Some(g) => g.0 = g.0.add(&n),
                None => groups.push((n, d)),
            }
            super::spend(1);
        }
        let mut n = Poly::zero();
        let mut d = Poly::constant(Rat::ONE);
        for (gn, gd) in groups {
            n = n.mul(&gd).add(&gn.mul(&d));
            d = d.mul(&gd);
        }
        Some((n, d))
    }
}

/// 多項式の分数（約分しない）
#[derive(Debug, Clone)]
pub struct Frac {
    pub num: MPoly,
    pub den: MPoly,
}

impl Frac {
    pub fn of(p: MPoly) -> Frac {
        let n = p.n;
        Frac { num: p, den: MPoly::one(n) }
    }

    pub fn constant(n: usize, c: Rat) -> Frac {
        Frac::of(MPoly::constant(n, c))
    }

    /// 分母が定数なら分子に入れる
    fn tidy(self) -> Frac {
        if let Some(c) = self.den.as_constant() {
            if !c.is_zero() && c != Rat::ONE {
                let n = self.num.n;
                return Frac { num: self.num.scale(&(Rat::ONE / c)), den: MPoly::one(n) };
            }
        }
        self
    }

    pub fn add(&self, o: &Frac) -> Result<Frac, Big> {
        if self.den == o.den {
            return Ok(Frac { num: self.num.add(&o.num)?, den: self.den.clone() }.tidy());
        }
        Ok(Frac { num: self.num.mul(&o.den)?.add(&o.num.mul(&self.den)?)?, den: self.den.mul(&o.den)? }.tidy())
    }

    pub fn mul(&self, o: &Frac) -> Result<Frac, Big> {
        Ok(Frac { num: self.num.mul(&o.num)?, den: self.den.mul(&o.den)? }.tidy())
    }

    pub fn inv(&self) -> Option<Frac> {
        if self.num.is_zero() {
            return None;
        }
        Some(Frac { num: self.den.clone(), den: self.num.clone() }.tidy())
    }

    pub fn pow(&self, k: i64) -> Result<Option<Frac>, Big> {
        let base = if k < 0 {
            match self.inv() {
                Some(b) => b,
                None => return Ok(None),
            }
        } else {
            self.clone()
        };
        // 切り捨てない（$e^{2^{32}+1}$ を e と見誤る）
        let k = u32::try_from(k.unsigned_abs()).map_err(|_| Big)?;
        Ok(Some(Frac { num: base.num.pow(k)?, den: base.den.pow(k)? }.tidy()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exact::num::Int;

    /// でたらめな 3 変数の多項式（決まった種）
    fn made(seed: &mut u64) -> MPoly {
        let mut next = |n: u64| {
            *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (*seed >> 33) % n
        };
        let terms = next(5);
        let mut p = MPoly::zero(3);
        for _ in 0..terms {
            let e = (0..3).map(|_| next(3) as u32).collect::<Vec<_>>();
            let c = Rat::from(Int::from(next(9) as i64 - 4)) / Rat::from(Int::from(1 + next(4) as i64));
            p = p.add(&MPoly { n: 3, t: [(e, c)].into() }).unwrap();
        }
        p
    }

    /// 近道のある足し算・掛け算・割り算が、項を 1 つずつ計算したものと同じ
    #[test]
    fn short_cuts_give_the_same_polynomials() {
        let mut seed = 11;
        let (mut exact, mut not) = (0, 0);
        for _ in 0..400 {
            let (p, q) = (made(&mut seed), made(&mut seed));
            let mut want: BTreeMap<Vec<u32>, Rat> = BTreeMap::new();
            for (a, c) in &p.t {
                for (b, d) in &q.t {
                    *want.entry(a.iter().zip(b).map(|(a, b)| a + b).collect()).or_insert(Rat::ZERO) += c.clone() * d;
                }
            }
            want.retain(|_, c| !c.is_zero());
            let product = p.mul(&q).unwrap();
            assert_eq!(*product.t, want);
            let mut sum = p.clone();
            sum.plus(&q).unwrap();
            assert_eq!(sum, p.add(&q).unwrap());
            assert!(sum.t.values().all(|c| !c.is_zero()));
            let over = |a: &MPoly, b: &MPoly| a.divided::<Big>(b, &mut |_| Ok(())).unwrap();
            if q.is_zero() {
                continue;
            }
            // p q ÷ q = p。割り切れるなら、商に掛けて元に戻る
            assert_eq!(over(&product, &q), Some(p.clone()));
            match over(&sum, &q) {
                Some(r) => {
                    exact += 1;
                    assert_eq!(r.mul(&q).unwrap(), sum);
                }
                None => not += 1,
            }
        }
        assert!(exact > 20 && not > 100, "{exact} {not}");
    }
}
