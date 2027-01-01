//! よく使う並べ替えの比較。
//!
//! `v.sort_by(|a, b| a.0.total_cmp(&b.0))` は、閉包が書いた所ごとに別の型なので、並べ替え 1 式（最適化した版で 8 KB ほど）も所ごとに写しができる。
//! 名前のある関数を渡せば、並べる中身の型ごとに 1 つで済む。比較は今までどおり埋め込まれるので、遅くならない。

use std::cmp::Ordering;

/// 組の 1 つ目の数の小さい順
pub fn by_first<A>(a: &(f64, A), b: &(f64, A)) -> Ordering {
    a.0.total_cmp(&b.0)
}

/// 組の 1 つ目の数の大きい順
pub fn by_first_down<A>(a: &(f64, A), b: &(f64, A)) -> Ordering {
    b.0.total_cmp(&a.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_by_the_first_number_and_keeps_ties() {
        let mut v = vec![(2.0, 'a'), (-1.0, 'b'), (2.0, 'c'), (0.0, 'd'), (-0.0, 'e')];
        v.sort_by(by_first);
        assert_eq!(v.iter().map(|x| x.1).collect::<String>(), "bedac");
        v.sort_by(by_first_down);
        assert_eq!(v.iter().map(|x| x.1).collect::<String>(), "acdeb");
    }
}
