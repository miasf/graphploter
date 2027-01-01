//! 文字の入った係数の環 $K[t_1,t_2,\dots]$（$K$ は [`Ring`] なら何でも）。割り算をしないので、文字が 0 になる場合も落とさない。
//!
//! 文字は番号で持つ（名前は使う側）。$\mathbb F_q$ の元を動く文字どうしを**関数として**比べるときは、[`Letters::frobenius`] に $q$ を入れると
//! $t^q=t$ で次数を下げる（$q$ 個の元の全部で 0 になる多項式は、下げた形が 0 のものだけ）。

use crate::trees::CollectTree as _;
use crate::canonical::Ring;
use std::collections::{BTreeMap, BTreeSet};

/// 文字の番号と次数（1 以上）の、番号の小さい順の並び。空なら定数の項
pub type Mono = Vec<(u32, u32)>;

/// 多項式（0 の係数は持たない）
#[derive(Clone, Debug, PartialEq)]
pub struct Sum<E> {
    pub terms: BTreeMap<Mono, E>,
}

impl<E> Default for Sum<E> {
    fn default() -> Self {
        Sum { terms: BTreeMap::new() }
    }
}

/// 係数の環 `base` の上の多項式の環
#[derive(Clone, Debug)]
pub struct Letters<K> {
    pub base: K,
    /// 文字が $\mathbb F_q$ の元を動くときの $q$
    pub frobenius: Option<u32>,
}

impl<E: Clone + PartialEq> Sum<E> {
    /// 数だけの式なら、その数（0 は `None` でなく `Some(None)`）
    pub fn number(&self) -> Option<Option<&E>> {
        match self.terms.len() {
            0 => Some(None),
            1 => self.terms.get(&Mono::new()).map(Some),
            _ => None,
        }
    }

    /// 出てくる文字
    pub fn letters(&self) -> BTreeSet<u32> {
        self.terms.keys().flatten().map(|(v, _)| *v).collect()
    }

    /// `picked` の文字だけの単項式ごとに分けた、残りの文字の係数
    pub fn split(&self, picked: impl Fn(u32) -> bool) -> BTreeMap<Mono, Sum<E>> {
        let mut out: BTreeMap<Mono, Sum<E>> = BTreeMap::new();
        for (m, c) in &self.terms {
            let (a, b): (Mono, Mono) = m.iter().partition(|(v, _)| picked(*v));
            // 分けた 2 つの組から元の単項式が決まるので、同じ場所に 2 回は来ない
            out.entry(a).or_default().terms.insert(b, c.clone());
        }
        out
    }
}

impl<K: Ring> Letters<K> {
    pub fn new(base: K) -> Self {
        Letters { base, frobenius: None }
    }

    pub fn number(&self, c: K::E) -> Sum<K::E> {
        let mut out = Sum::default();
        self.put(&mut out, Mono::new(), c);
        out
    }

    pub fn letter(&self, v: u32) -> Sum<K::E> {
        Sum { terms: BTreeMap::from([(vec![(v, 1)], self.base.one())]) }
    }

    fn put(&self, to: &mut Sum<K::E>, m: Mono, c: K::E) {
        let c = match to.terms.get(&m) {
            Some(old) => self.base.add(old, &c),
            None => c,
        };
        if self.base.is_zero(&c) {
            to.terms.remove(&m);
        } else {
            to.terms.insert(m, c);
        }
    }

    fn times(&self, a: &Mono, b: &Mono) -> Mono {
        let mut out: BTreeMap<u32, u32> = a.iter().copied().collect_tree();
        b.iter().for_each(|(v, k)| *out.entry(*v).or_default() += k);
        if let Some(q) = self.frobenius.filter(|q| *q >= 2) {
            // t^q = t なので、1 以上の次数は q−1 おきに同じ
            out.values_mut().filter(|k| **k >= q).for_each(|k| *k = (*k - 1) % (q - 1) + 1);
        }
        out.into_iter().collect()
    }

    /// 文字 `v` を式 `by` に替える
    pub fn replace(&self, p: &Sum<K::E>, v: u32, by: &Sum<K::E>) -> Sum<K::E> {
        let mut out = Sum::default();
        for (m, c) in &p.terms {
            let rest: Mono = m.iter().copied().filter(|x| x.0 != v).collect();
            let k = m.iter().find(|x| x.0 == v).map_or(0, |x| x.1);
            let one = Sum { terms: BTreeMap::from([(rest, c.clone())]) };
            let whole = (0..k).fold(one, |s, _| self.mul(&s, by));
            out = self.add(&out, &whole);
        }
        out
    }
}

impl<K: Ring> Ring for Letters<K> {
    type E = Sum<K::E>;
    fn zero(&self) -> Self::E {
        Sum::default()
    }
    fn one(&self) -> Self::E {
        self.number(self.base.one())
    }
    fn add(&self, a: &Self::E, b: &Self::E) -> Self::E {
        let mut out = a.clone();
        b.terms.iter().for_each(|(m, c)| self.put(&mut out, m.clone(), c.clone()));
        out
    }
    fn neg(&self, a: &Self::E) -> Self::E {
        Sum { terms: a.terms.iter().map(|(m, c)| (m.clone(), self.base.neg(c))).collect() }
    }
    fn mul(&self, a: &Self::E, b: &Self::E) -> Self::E {
        let mut out = Sum::default();
        for (m, x) in &a.terms {
            if self.stopped() {
                break;
            }
            for (n, y) in &b.terms {
                self.put(&mut out, self.times(m, n), self.base.mul(x, y));
            }
        }
        out
    }
    fn is_zero(&self, a: &Self::E) -> bool {
        a.terms.is_empty()
    }
    fn stopped(&self) -> bool {
        self.base.stopped()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canonical::Fp;

    #[test]
    fn letters_are_not_divided() {
        let r = Letters::new(Fp(7));
        let (s, t) = (r.letter(0), r.letter(1));
        let sum = r.add(&s, &t);
        // (s+t)² = s² + 2st + t²
        let square = r.mul(&sum, &sum);
        assert_eq!(square.terms, BTreeMap::from([(vec![(0, 2)], 1), (vec![(0, 1), (1, 1)], 2), (vec![(1, 2)], 1)]));
        assert!(r.is_zero(&r.sub(&square, &r.mul(&sum, &sum))));
        assert_eq!(square.letters(), BTreeSet::from([0, 1]));
        assert_eq!(r.number(0).number(), Some(None));
        assert_eq!(r.number(3).number(), Some(Some(&3)));
        assert_eq!(square.number(), None);
        // s = −t を入れると 0
        assert!(r.is_zero(&r.replace(&square, 0, &r.neg(&t))));
        // s だけで分ける
        let parts = square.split(|v| v == 0);
        assert_eq!(parts[&vec![(0, 1)]].terms, BTreeMap::from([(vec![(1, 1)], 2)]));
        assert_eq!(parts.len(), 3);
    }

    #[test]
    fn a_reduced_polynomial_is_zero_exactly_when_the_function_is() {
        // 𝔽₂・𝔽₃・𝔽₅ の上の 1 文字の多項式を、全部の元を入れた値で比べる
        for q in [2u64, 3, 5] {
            let r = Letters { base: Fp(q), frobenius: Some(q as u32) };
            let t = r.letter(0);
            let power = |k: u32| (0..k).fold(r.one(), |s, _| r.mul(&s, &t));
            for a in 0..8 {
                for b in 0..8 {
                    let same = r.is_zero(&r.sub(&power(a), &power(b)));
                    let raise = |x: u64, k: u32| (0..k).fold(1, |s, _| s * x % q);
                    assert_eq!(same, (0..q).all(|x| raise(x, a) == raise(x, b)), "t^{a} と t^{b}（𝔽_{q}）");
                }
            }
        }
    }
}
