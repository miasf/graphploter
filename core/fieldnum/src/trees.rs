//! 組の列から `BTreeMap` を作る口。**`.collect()` と同じ結果**で、組み立てが軽い。
//!
//! 標準の `collect::<BTreeMap<_, _>>()` は、組を 1 本の `Vec` に集め、鍵で並べ替えてから木にする。その並べ替えの比較が、元の反復子の型
//! （＝呼ぶ所ごとの閉包）を名前に含むので、**呼ぶ所ごとに並べ替え 1 式（最適化した版で 8 KB ほど）の写しができる**。
//! 先に `Vec` に集めてから渡せば、並べ替えは鍵と値の型ごとに 1 つで済む。することの順は標準と同じなので、遅くならない。

use std::collections::BTreeMap;

/// 鍵と値の組の反復子を `BTreeMap` に集める
pub trait CollectTree<K, V>: Iterator<Item = (K, V)> + Sized {
    /// `collect::<BTreeMap<K, V>>()` と同じ（同じ鍵は後の組が残る）
    fn collect_tree(self) -> BTreeMap<K, V>
    where
        K: Ord,
    {
        tree_of(self.collect())
    }
}

impl<K, V, I: Iterator<Item = (K, V)>> CollectTree<K, V> for I {}

#[inline(never)]
fn tree_of<K: Ord, V>(pairs: Vec<(K, V)>) -> BTreeMap<K, V> {
    pairs.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_as_collect() {
        let pairs = [(3, 'a'), (1, 'b'), (3, 'c'), (2, 'd'), (1, 'e')];
        for n in 0..=pairs.len() {
            let own = pairs[..n].iter().copied().collect_tree();
            assert_eq!(own, pairs[..n].iter().copied().collect::<BTreeMap<_, _>>());
        }
        // 同じ鍵は後の組が残る
        assert_eq!(pairs.iter().copied().collect_tree(), BTreeMap::from([(1, 'e'), (2, 'd'), (3, 'c')]));
    }
}
