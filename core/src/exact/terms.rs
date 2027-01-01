//! 多項式の項の並び [`Terms`]: 写しを作っても、書き換えるまでは同じものを指す `BTreeMap`。
//!
//! 量化を式の計算で消す判定（`judge/algebra.rs`・`judge/simplify.rs`）は、同じ多項式を条件の中に何度も写す。写すたびに項の木と係数を
//! 作り直していて、遅い行の時間の 4 分の 1 ほどが、木を作ることと捨てることだった。
//! 読むときは `BTreeMap` のまま使え、初めて書き換えるときにだけ、ほかと共有している分を写す

use super::num::Rat;
use std::collections::{btree_map, BTreeMap};
use std::ops::{Deref, DerefMut};
use std::rc::Rc;

type Tree = BTreeMap<Vec<u32>, Rat>;

/// 指数の並び → 係数
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Terms(Rc<Tree>);

impl Deref for Terms {
    type Target = Tree;
    fn deref(&self) -> &Tree {
        &self.0
    }
}

impl DerefMut for Terms {
    fn deref_mut(&mut self) -> &mut Tree {
        Rc::make_mut(&mut self.0)
    }
}

impl From<Tree> for Terms {
    fn from(t: Tree) -> Terms {
        Terms(Rc::new(t))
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
        self.0.iter()
    }
}

impl IntoIterator for Terms {
    type Item = (Vec<u32>, Rat);
    type IntoIter = btree_map::IntoIter<Vec<u32>, Rat>;
    fn into_iter(self) -> Self::IntoIter {
        Rc::unwrap_or_clone(self.0).into_iter()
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
    }
}
