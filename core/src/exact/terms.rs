//! 多項式の項の並び [`Terms`]: 写しを作っても、書き換えるまでは同じものを指す `BTreeMap`。
//!
//! 量化を式の計算で消す判定（`judge/algebra.rs`・`judge/simplify.rs`）は、同じ多項式を条件の中に何度も写す。写すたびに項の木と係数を
//! 作り直していて、遅い行の時間の 4 分の 1 ほどが、木を作ることと捨てることだった。
//! 読むときは `BTreeMap` のまま使え、初めて書き換えるときにだけ、ほかと共有している分を写す

use super::num::Rat;
use std::cell::OnceCell;
use std::collections::{btree_map, BTreeMap};
use std::ops::{Deref, DerefMut};
use std::rc::Rc;

type Tree = BTreeMap<Vec<u32>, Rat>;

/// 指数の並び → 係数
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Terms(Rc<Inner>);

#[derive(Clone, Default)]
struct Inner {
    tree: Tree,
    /// 変数ごとの、指数の最大（[`Terms::degree`] が初めて数える）
    degrees: OnceCell<Vec<u32>>,
}

impl std::fmt::Debug for Inner {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        self.tree.fmt(f)
    }
}

impl PartialEq for Inner {
    fn eq(&self, o: &Inner) -> bool {
        self.tree == o.tree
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
            let mut out: Vec<u32> = Vec::new();
            for e in self.0.tree.keys() {
                out.resize(out.len().max(e.len()), 0);
                out.iter_mut().zip(e).for_each(|(d, k)| *d = (*d).max(*k));
            }
            out
        });
        all.get(i).copied().unwrap_or(0)
    }
}

impl Deref for Terms {
    type Target = Tree;
    fn deref(&self) -> &Tree {
        &self.0.tree
    }
}

impl DerefMut for Terms {
    fn deref_mut(&mut self) -> &mut Tree {
        let own = Rc::make_mut(&mut self.0);
        own.degrees.take();
        &mut own.tree
    }
}

impl From<Tree> for Terms {
    fn from(t: Tree) -> Terms {
        Terms(Rc::new(Inner { tree: t, degrees: OnceCell::new() }))
    }
}

impl<const K: usize> From<[(Vec<u32>, Rat); K]> for Terms {
    fn from(t: [(Vec<u32>, Rat); K]) -> Terms {
        Tree::from(t).into()
    }
}

impl FromIterator<(Vec<u32>, Rat)> for Terms {
    fn from_iter<I: IntoIterator<Item = (Vec<u32>, Rat)>>(pairs: I) -> Terms {
        Tree::from_iter(pairs).into()
    }
}

impl<'a> IntoIterator for &'a Terms {
    type Item = (&'a Vec<u32>, &'a Rat);
    type IntoIter = btree_map::Iter<'a, Vec<u32>, Rat>;
    fn into_iter(self) -> Self::IntoIter {
        self.0.tree.iter()
    }
}

impl IntoIterator for Terms {
    type Item = (Vec<u32>, Rat);
    type IntoIter = btree_map::IntoIter<Vec<u32>, Rat>;
    fn into_iter(self) -> Self::IntoIter {
        Rc::unwrap_or_clone(self.0).tree.into_iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_copy_keeps_its_terms_when_the_other_changes() {
        let mut a = Terms::from([(vec![1, 0], Rat::ONE)]);
        let b = a.clone();
        a.insert(vec![0, 1], Rat::ONE);
        a.values_mut().for_each(|c| *c = -c.clone());
        assert_eq!((a.len(), b.len()), (2, 1));
        assert_eq!(b.into_iter().collect::<Vec<_>>(), vec![(vec![1, 0], Rat::ONE)]);
        assert_eq!(a[&vec![1, 0]], -Rat::ONE);
        // 次数は、書き換えた後に数え直す
        assert_eq!([0, 1, 2].map(|i| a.degree(i)), [1, 1, 0]);
        a.insert(vec![0, 7], Rat::ONE);
        assert_eq!([0, 1].map(|i| a.degree(i)), [1, 7]);
        a.retain(|e, _| e[0] == 0);
        assert_eq!([0, 1].map(|i| a.degree(i)), [0, 7]);
    }
}
