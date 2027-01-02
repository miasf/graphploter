//! 多項式の項の並び [`Terms`]: 指数の並びの順に並べた 1 本の `Vec`。写しを作っても、書き換えるまでは同じものを指す。
//!
//! 量化を式の計算で消す判定（`judge/algebra.rs`・`judge/simplify.rs`）は、項が数個の多項式を何十万回も作って捨てる。前は `BTreeMap<Vec<u32>, Rat>` で、
//! 項 1 つごとに指数の並びのメモリを取り直し、木の節も作っていて、遅い行の時間の 4 割ほどがそれだった。
//! 今は、指数の並び [`Exps`] を項の中に置き（長いものだけ別に）、項を 1 本に続けて置く。読む順・同じかどうかの決まりは、前の木と同じ。
//! 読み書きの口の名前も `BTreeMap` にそろえてある

use super::num::Rat;
use std::cell::{Cell, OnceCell, RefCell};
use std::collections::BTreeMap;
use std::ops::{Deref, DerefMut, Index};
use std::rc::{Rc, Weak};

/// 項の中に置く指数の数（判定の変数の数 `judge::build::N` が入る）
const INLINE: usize = 18;

/// 変数ごとの指数。`[u32]` として読み書きする。大小は辞書式（`Vec<u32>` と同じ）
#[derive(Clone)]
pub struct Exps(Store);

#[derive(Clone)]
enum Store {
    Here(u8, [u32; INLINE]),
    Apart(Box<[u32]>),
}

impl Exps {
    /// 全部 0
    pub fn zeros(n: usize) -> Exps {
        if n <= INLINE { Exps(Store::Here(n as u8, [0; INLINE])) } else { Exps(Store::Apart(vec![0; n].into())) }
    }

    /// 変数ごとの和。あふれれば None
    pub fn plus(&self, o: &[u32]) -> Option<Exps> {
        let n = self.len().min(o.len());
        let mut out = Exps::zeros(n);
        for (k, v) in out.iter_mut().enumerate() {
            *v = self[k].checked_add(o[k])?;
        }
        Some(out)
    }
}

impl Deref for Exps {
    type Target = [u32];
    #[inline]
    fn deref(&self) -> &[u32] {
        match &self.0 {
            Store::Here(n, v) => &v[..usize::from(*n)],
            Store::Apart(v) => v,
        }
    }
}

impl DerefMut for Exps {
    #[inline]
    fn deref_mut(&mut self) -> &mut [u32] {
        match &mut self.0 {
            Store::Here(n, v) => &mut v[..usize::from(*n)],
            Store::Apart(v) => v,
        }
    }
}

impl AsRef<[u32]> for Exps {
    fn as_ref(&self) -> &[u32] {
        self
    }
}

impl From<&[u32]> for Exps {
    fn from(v: &[u32]) -> Exps {
        let mut out = Exps::zeros(v.len());
        out.copy_from_slice(v);
        out
    }
}

impl From<Vec<u32>> for Exps {
    fn from(v: Vec<u32>) -> Exps {
        if v.len() <= INLINE { v.as_slice().into() } else { Exps(Store::Apart(v.into())) }
    }
}

impl From<&Vec<u32>> for Exps {
    fn from(v: &Vec<u32>) -> Exps {
        v.as_slice().into()
    }
}

impl FromIterator<u32> for Exps {
    fn from_iter<I: IntoIterator<Item = u32>>(v: I) -> Exps {
        v.into_iter().collect::<Vec<u32>>().into()
    }
}

impl PartialEq for Exps {
    #[inline]
    fn eq(&self, o: &Exps) -> bool {
        **self == **o
    }
}

impl Eq for Exps {}

impl PartialOrd for Exps {
    fn partial_cmp(&self, o: &Exps) -> Option<std::cmp::Ordering> {
        Some(self.cmp(o))
    }
}

impl Ord for Exps {
    #[inline]
    fn cmp(&self, o: &Exps) -> std::cmp::Ordering {
        (**self).cmp(&**o)
    }
}

impl std::hash::Hash for Exps {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        (**self).hash(h);
    }
}

impl std::fmt::Debug for Exps {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        (**self).fmt(f)
    }
}

impl<'a> IntoIterator for &'a Exps {
    type Item = &'a u32;
    type IntoIter = std::slice::Iter<'a, u32>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// 指数の順に並んだ、重なりの無い項
#[derive(Clone, Default, PartialEq, Eq, Hash)]
pub struct Sorted(Vec<(Exps, Rat)>);

type Pair<'a> = fn(&'a (Exps, Rat)) -> (&'a Exps, &'a Rat);
pub type Iter<'a> = std::iter::Map<std::slice::Iter<'a, (Exps, Rat)>, Pair<'a>>;

impl Sorted {
    /// もう順に並んでいて、重なりの無い項から
    pub(super) fn ready(v: Vec<(Exps, Rat)>) -> Sorted {
        debug_assert!(v.windows(2).all(|w| w[0].0 < w[1].0));
        Sorted(v)
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn iter(&self) -> Iter<'_> {
        fn pair(t: &(Exps, Rat)) -> (&Exps, &Rat) {
            (&t.0, &t.1)
        }
        self.0.iter().map(pair as Pair)
    }

    pub fn keys(&self) -> impl DoubleEndedIterator<Item = &Exps> + ExactSizeIterator + Clone {
        self.0.iter().map(|t| &t.0)
    }

    pub fn values(&self) -> impl DoubleEndedIterator<Item = &Rat> + ExactSizeIterator + Clone {
        self.0.iter().map(|t| &t.1)
    }

    pub fn values_mut(&mut self) -> impl Iterator<Item = &mut Rat> {
        self.0.iter_mut().map(|t| &mut t.1)
    }

    /// 項の場所（無ければ、入れる場所）
    #[inline]
    fn place(&self, e: &[u32]) -> Result<usize, usize> {
        // 大きい項から順に足すことが多い
        match self.0.last() {
            None => return Err(0),
            Some(t) if *t.0 < *e => return Err(self.0.len()),
            _ => {}
        }
        self.0.binary_search_by(|t| (*t.0).cmp(e))
    }

    pub fn get(&self, e: &(impl AsRef<[u32]> + ?Sized)) -> Option<&Rat> {
        self.place(e.as_ref()).ok().map(|k| &self.0[k].1)
    }

    pub fn contains_key(&self, e: &(impl AsRef<[u32]> + ?Sized)) -> bool {
        self.place(e.as_ref()).is_ok()
    }

    pub fn first_key_value(&self) -> Option<(&Exps, &Rat)> {
        self.0.first().map(|t| (&t.0, &t.1))
    }

    pub fn last_key_value(&self) -> Option<(&Exps, &Rat)> {
        self.0.last().map(|t| (&t.0, &t.1))
    }

    pub fn insert(&mut self, e: impl Into<Exps>, c: Rat) -> Option<Rat> {
        let e = e.into();
        match self.place(&e) {
            Ok(k) => Some(std::mem::replace(&mut self.0[k].1, c)),
            Err(k) => {
                self.0.insert(k, (e, c));
                None
            }
        }
    }

    pub fn remove(&mut self, e: &(impl AsRef<[u32]> + ?Sized)) -> Option<Rat> {
        self.place(e.as_ref()).ok().map(|k| self.0.remove(k).1)
    }

    pub fn retain(&mut self, mut keep: impl FnMut(&Exps, &mut Rat) -> bool) {
        self.0.retain_mut(|t| keep(&t.0, &mut t.1));
    }

    /// 項の係数（無ければ 0 を入れてから）
    pub fn at(&mut self, e: impl Into<Exps>) -> &mut Rat {
        let e = e.into();
        let k = self.place(&e).unwrap_or_else(|k| {
            self.0.insert(k, (e, Rat::ZERO));
            k
        });
        &mut self.0[k].1
    }

    /// 項 $c\,x^e$ を `add` で足す（0 になれば消す）
    pub(super) fn join(&mut self, e: Exps, c: &Rat, add: impl Fn(&mut Rat, &Rat)) {
        match self.place(&e) {
            Ok(k) => {
                add(&mut self.0[k].1, c);
                if self.0[k].1.is_zero() {
                    self.0.remove(k);
                }
            }
            Err(k) => {
                if !c.is_zero() {
                    self.0.insert(k, (e, c.clone()));
                }
            }
        }
    }
}

impl<K: AsRef<[u32]>> Index<&K> for Sorted {
    type Output = Rat;
    fn index(&self, e: &K) -> &Rat {
        self.get(e).expect("項がありません")
    }
}

impl<K: Into<Exps>> Extend<(K, Rat)> for Sorted {
    fn extend<I: IntoIterator<Item = (K, Rat)>>(&mut self, pairs: I) {
        pairs.into_iter().for_each(|(e, c)| {
            self.insert(e, c);
        });
    }
}

/// 同じ指数は、後の組が残る（`BTreeMap` と同じ）
fn sorted(mut v: Vec<(Exps, Rat)>) -> Sorted {
    if v.windows(2).any(|w| w[0].0 >= w[1].0) {
        v.sort_by(|a, b| a.0.cmp(&b.0));
        let mut out: Vec<(Exps, Rat)> = Vec::with_capacity(v.len());
        for t in v {
            match out.last_mut() {
                Some(last) if last.0 == t.0 => *last = t,
                _ => out.push(t),
            }
        }
        return Sorted(out);
    }
    Sorted(v)
}

impl<K: Into<Exps>> FromIterator<(K, Rat)> for Sorted {
    fn from_iter<I: IntoIterator<Item = (K, Rat)>>(pairs: I) -> Sorted {
        sorted(pairs.into_iter().map(|(e, c)| (e.into(), c)).collect())
    }
}

impl<'a> IntoIterator for &'a Sorted {
    type Item = (&'a Exps, &'a Rat);
    type IntoIter = Iter<'a>;
    fn into_iter(self) -> Iter<'a> {
        self.iter()
    }
}

impl std::fmt::Debug for Sorted {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_map().entries(self).finish()
    }
}

/// 指数の並び → 係数
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Terms(Rc<Inner>);

/// 項と、項だけで決まる値の覚え（同じ式は、条件の中に何度も写される。どれも初めて聞かれたときに作り、書き換えると忘れる）
#[derive(Default)]
struct Inner {
    tree: Sorted,
    /// 変数ごとの、指数の最大（[`Terms::degree`]）
    degrees: OnceCell<Exps>,
    /// 符号を変えたもの（[`Terms::negated`]）と、自分がその符号を変えたものなら、元のもの
    negated: OnceCell<Terms>,
    from: RefCell<Weak<Inner>>,
    /// 係数が互いに素な整数と分かっている（[`Terms::coprime`]）
    coprime: Cell<bool>,
    /// 定数の項を除き、最後の係数を 1 にしたもの（[`Terms::monic`]）
    monic: OnceCell<Box<Monic>>,
}

/// 式 $p=kq+c$（$q$ は定数の項が無く、最後の項の係数が 1）の $q$・$-c/k$・$k>0$ か
pub struct Monic {
    pub q: Terms,
    pub bound: Rat,
    pub up: bool,
}

impl Clone for Inner {
    /// 覚えは写さない（写すのは、書き換えるとき）
    fn clone(&self) -> Inner {
        Inner { tree: self.tree.clone(), ..Inner::default() }
    }
}

impl std::fmt::Debug for Inner {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        self.tree.fmt(f)
    }
}

impl PartialEq for Inner {
    fn eq(&self, o: &Inner) -> bool {
        std::ptr::eq(self, o) || self.tree == o.tree
    }
}

impl Eq for Inner {}

impl std::hash::Hash for Inner {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        self.tree.hash(h);
    }
}

impl Terms {
    /// 変数 i の次数（項が無ければ 0）
    pub fn degree(&self, i: usize) -> u32 {
        let all = self.0.degrees.get_or_init(|| {
            let mut out = Exps::zeros(self.0.tree.keys().map(|e| e.len()).max().unwrap_or(0));
            for e in self.0.tree.keys() {
                out.iter_mut().zip(e).for_each(|(d, k)| *d = (*d).max(*k));
            }
            out
        });
        all.get(i).copied().unwrap_or(0)
    }

    /// 係数の符号を全部変えたもの
    pub fn negated(&self) -> Terms {
        if let Some(t) = self.0.from.borrow().upgrade() {
            return Terms(t);
        }
        self.0
            .negated
            .get_or_init(|| {
                let t: Terms = Sorted(self.0.tree.0.iter().map(|(e, c)| (e.clone(), -c.clone())).collect()).into();
                *t.0.from.borrow_mut() = Rc::downgrade(&self.0);
                t.0.coprime.set(self.0.coprime.get());
                t
            })
            .clone()
    }

    /// 係数が互いに素な整数と、もう分かっているか
    pub fn is_coprime(&self) -> bool {
        self.0.coprime.get()
    }

    /// 係数が互いに素な整数だと覚える
    pub fn note_coprime(&self) {
        self.0.coprime.set(true);
    }

    /// 定数の項を除いて、最後の項の係数を 1 にした形
    pub fn monic(&self) -> &Monic {
        self.0.monic.get_or_init(|| {
            let constant = |t: &(Exps, Rat)| t.0.iter().all(|k| *k == 0);
            let c = self.0.tree.0.first().filter(|t| constant(t)).map_or(Rat::ZERO, |t| t.1.clone());
            let rest: Vec<&(Exps, Rat)> = self.0.tree.0.iter().filter(|t| !constant(t)).collect();
            let k = rest.last().map_or(Rat::ONE, |t| t.1.clone());
            let by = Rat::ONE / &k;
            let one = k == Rat::ONE;
            let q = Sorted(rest.into_iter().map(|(e, v)| (e.clone(), if one { v.clone() } else { v * &by })).collect());
            Box::new(Monic { q: q.into(), bound: -c / &k, up: super::num::sign(&k) > 0 })
        })
    }
}

impl Deref for Terms {
    type Target = Sorted;
    fn deref(&self) -> &Sorted {
        &self.0.tree
    }
}

impl DerefMut for Terms {
    fn deref_mut(&mut self) -> &mut Sorted {
        // 覚えは、書き換える前のもの（共有していたものの写しには、初めから無い）
        let own = Rc::make_mut(&mut self.0);
        *own = Inner { tree: std::mem::take(&mut own.tree), ..Inner::default() };
        &mut own.tree
    }
}

impl From<Sorted> for Terms {
    fn from(t: Sorted) -> Terms {
        Terms(Rc::new(Inner { tree: t, ..Inner::default() }))
    }
}

impl<K: Into<Exps>> From<BTreeMap<K, Rat>> for Terms {
    fn from(t: BTreeMap<K, Rat>) -> Terms {
        Sorted::from_iter(t).into()
    }
}

impl<E: Into<Exps>, const K: usize> From<[(E, Rat); K]> for Terms {
    fn from(t: [(E, Rat); K]) -> Terms {
        Sorted::from_iter(t).into()
    }
}

impl<K: Into<Exps>> FromIterator<(K, Rat)> for Terms {
    fn from_iter<I: IntoIterator<Item = (K, Rat)>>(pairs: I) -> Terms {
        Sorted::from_iter(pairs).into()
    }
}

impl<'a> IntoIterator for &'a Terms {
    type Item = (&'a Exps, &'a Rat);
    type IntoIter = Iter<'a>;
    fn into_iter(self) -> Self::IntoIter {
        self.0.tree.iter()
    }
}

impl IntoIterator for Terms {
    type Item = (Exps, Rat);
    type IntoIter = std::vec::IntoIter<(Exps, Rat)>;
    fn into_iter(self) -> Self::IntoIter {
        Rc::unwrap_or_clone(self.0).tree.0.into_iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exact::num::Int;

    #[test]
    fn a_copy_keeps_its_terms_when_the_other_changes() {
        let mut a = Terms::from([(vec![1, 0], Rat::ONE)]);
        let b = a.clone();
        a.insert(vec![0, 1], Rat::ONE);
        a.values_mut().for_each(|c| *c = -c.clone());
        assert_eq!((a.len(), b.len()), (2, 1));
        assert_eq!(b.into_iter().collect::<Vec<_>>(), vec![(Exps::from(vec![1, 0]), Rat::ONE)]);
        assert_eq!(a[&vec![1, 0]], -Rat::ONE);
        // 次数は、書き換えた後に数え直す
        assert_eq!([0, 1, 2].map(|i| a.degree(i)), [1, 1, 0]);
        a.insert(vec![0, 7], Rat::ONE);
        assert_eq!([0, 1].map(|i| a.degree(i)), [1, 7]);
        a.retain(|e, _| e[0] == 0);
        assert_eq!([0, 1].map(|i| a.degree(i)), [0, 7]);
    }

    /// 前の `BTreeMap` と、でたらめな書き換えの後の並びが同じ（指数が項の中に入る長さと、入らない長さの両方で）
    #[test]
    fn the_same_as_a_tree_after_any_changes() {
        let mut seed = 5u64;
        let mut next = |n: u64| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (seed >> 33) % n
        };
        for n in [1, 3, INLINE, INLINE + 1, 40] {
            let (mut own, mut tree) = (Sorted::default(), BTreeMap::<Vec<u32>, Rat>::new());
            for _ in 0..600 {
                let mut e = vec![0; n];
                e[0] = next(5) as u32;
                e[n - 1] += next(6) as u32;
                let c = Rat::from(Int::from(next(7) as i64 - 3));
                match next(5) {
                    0 => assert_eq!(own.remove(&e), tree.remove(&e)),
                    1 => assert_eq!(own.insert(e.clone(), c.clone()), tree.insert(e, c)),
                    2 => *own.at(e.clone()) += &c,
                    _ => own.join(e.clone().into(), &c, |a, b| *a += b),
                }
                // 足した項は、木の側でも同じ書き換えに
                tree = own.iter().map(|(e, c)| (e.to_vec(), c.clone())).collect();
                assert_eq!(tree.len(), own.len());
                assert!(own.keys().map(|e| e.to_vec()).eq(tree.keys().cloned()));
                assert_eq!(own.last_key_value().map(|t| t.0.to_vec()), tree.keys().next_back().cloned());
            }
        }
        // 同じ指数は後の組が残る
        let pairs = [(vec![2], Rat::ONE), (vec![1], Rat::ONE), (vec![2], -Rat::ONE)];
        assert_eq!(Sorted::from_iter(pairs.clone()).iter().map(|(e, c)| (e.to_vec(), c.clone())).collect::<Vec<_>>(), BTreeMap::from(pairs).into_iter().collect::<Vec<_>>());
    }

    /// 覚えた値が、作り直したものと同じで、書き換えると忘れる
    #[test]
    fn remembered_forms_follow_the_terms() {
        let int = |k: i64| Rat::from(Int::from(k));
        let mut a = Terms::from([(vec![0, 0], int(6)), (vec![1, 0], int(-4)), (vec![0, 2], int(3))]);
        let back = a.negated().negated();
        assert_eq!(back, a);
        assert_eq!(a.negated().values().cloned().collect::<Vec<_>>(), vec![int(-6), int(-3), int(4)]);
        // 3y² − 4x + 6 = −4(x − 3/4 y²) + 6
        let m = a.monic();
        assert_eq!((m.bound.clone(), m.up), (int(3) / int(2), false));
        assert_eq!(m.q, Terms::from([(vec![0, 2], int(-3) / int(4)), (vec![1, 0], int(1))]));
        a.note_coprime();
        assert!(a.negated().is_coprime());
        let old = a.negated();
        a.insert(vec![0, 0], int(1));
        assert!(!a.is_coprime());
        assert_eq!(a.negated()[&vec![0, 0]], int(-1));
        assert_eq!(a.monic().bound, int(1) / int(4));
        // 符号を変えたほうを書き換えても、元は変わらない
        let mut b = old.clone();
        b.insert(vec![5, 0], int(2));
        assert_eq!((b.negated()[&vec![5, 0]].clone(), old.len()), (int(-2), 3));
    }

    #[test]
    fn exponents_add_without_overflow() {
        let a = Exps::from(vec![1, u32::MAX]);
        assert_eq!(a.plus(&[2, 0]).unwrap().to_vec(), vec![3, u32::MAX]);
        assert!(a.plus(&[0, 1]).is_none());
        assert!(Exps::from(vec![1, 2]) < Exps::from(vec![1, 3]) && Exps::from(vec![1]) < Exps::from(vec![1, 0]));
    }
}
