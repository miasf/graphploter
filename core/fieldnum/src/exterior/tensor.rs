//! テンソル代数 $T(V)=\bigoplus_rV^{\otimes r}$ の元と、斉次の関係で割った商 $T(V)/I$（文書 40 の D7）。
//!
//! - 元は「書いた順の番号の並び（語）→ 係数」。$e_1\otimes e_2$ と $e_2\otimes e_1$ は別の語
//! - 商は、無限の直和を展開せず、**次数ごと**に $I_r=\sum_{i+d+j=r}V^{\otimes i}\otimes R_d\otimes V^{\otimes j}$ で割る（[`Quotient`]）。
//!   関係が何かは決めつけない（$v\otimes v$ なら外積代数、$u\otimes v-v\otimes u$ なら対称代数が出てくる）
//! - [`Tensor::alternated`] は $T(V)\to\Lambda(V)$。$I=\langle v\otimes v\rangle$ の商と同じになることは、テストで別の道（次数ごとの割り算）と比べる
//! - [`flaw`] は、多重線型写像の値の表が交代か。交代でなければ、破れる番号の組を返す

use crate::trees::CollectTree as _;
use super::{sorted, Ext};
use crate::canonical::{rref, Field, Mat, Ring};
use std::collections::BTreeMap;

/// 書いた順の番号の並び
pub type Word = Vec<usize>;

/// テンソル代数の元
#[derive(Clone, Debug, PartialEq)]
pub struct Tensor<E> {
    pub terms: BTreeMap<Word, E>,
}

impl<E> Default for Tensor<E> {
    fn default() -> Self {
        Tensor { terms: BTreeMap::new() }
    }
}

impl<E: Clone + PartialEq> Tensor<E> {
    pub fn put<R: Ring<E = E>>(&mut self, r: &R, word: Word, c: E) {
        let c = match self.terms.get(&word) {
            Some(old) => r.add(old, &c),
            None => c,
        };
        if r.is_zero(&c) {
            self.terms.remove(&word);
        } else {
            self.terms.insert(word, c);
        }
    }

    pub fn scalar<R: Ring<E = E>>(r: &R, c: E) -> Self {
        let mut out = Self::default();
        out.put(r, Vec::new(), c);
        out
    }

    pub fn vector<R: Ring<E = E>>(r: &R, v: &[E]) -> Self {
        let mut out = Self::default();
        v.iter().enumerate().for_each(|(i, c)| out.put(r, vec![i], c.clone()));
        out
    }

    pub fn is_zero(&self) -> bool {
        self.terms.is_empty()
    }

    /// 次数（[`Ext::degree`] と同じ約束）
    pub fn degree(&self) -> Option<Option<usize>> {
        let mut all = self.terms.keys().map(Vec::len);
        let Some(first) = all.next() else { return Some(None) };
        all.all(|k| k == first).then_some(Some(first))
    }

    pub fn add<R: Ring<E = E>>(&self, r: &R, o: &Self) -> Self {
        let mut out = self.clone();
        o.terms.iter().for_each(|(k, c)| out.put(r, k.clone(), c.clone()));
        out
    }

    pub fn scale<R: Ring<E = E>>(&self, r: &R, by: &E) -> Self {
        let mut out = Self::default();
        self.terms.iter().for_each(|(k, c)| out.put(r, k.clone(), r.mul(by, c)));
        out
    }

    /// $\sigma\otimes\tau$（語をつなぐ）。並べ替えない
    pub fn product<R: Ring<E = E>>(&self, r: &R, o: &Self) -> Option<Self> {
        let mut out = Self::default();
        for (a, x) in &self.terms {
            if r.stopped() {
                return None;
            }
            for (b, y) in &o.terms {
                out.put(r, [a.as_slice(), b].concat(), r.mul(x, y));
            }
        }
        Some(out)
    }

    /// $v_1\otimes\cdots\otimes v_r\mapsto v_1\wedge\cdots\wedge v_r$
    pub fn alternated<R: Ring<E = E>>(&self, r: &R) -> Ext<E> {
        let mut out = Ext::zero();
        for (word, c) in &self.terms {
            if let Some((key, odd)) = sorted(word) {
                out.put(r, key, if odd { r.neg(c) } else { c.clone() });
            }
        }
        out
    }
}

/// 0..n の番号を `len` 個並べた語の全部（辞書の順）。`limit` 個を超えるなら `None`
pub fn words(n: usize, len: usize, limit: usize) -> Option<Vec<Word>> {
    let count = (0..len).try_fold(1usize, |c, _| c.checked_mul(n).filter(|c| *c <= limit))?;
    Some(
        (0..count)
            .map(|k| {
                let mut rest = k;
                let mut word: Word = (0..len).map(|_| { let d = rest % n; rest /= n; d }).collect();
                word.reverse();
                word
            })
            .collect(),
    )
}

/// 交代でない証拠。番号は引数の位置（0 から）と、基本のベクトルの番号の並び
#[derive(Clone, Debug, PartialEq)]
pub enum Flaw {
    /// 位置 `at` の 2 つに同じ $e_i$ を入れた値が 0 でない
    Same { at: (usize, usize), word: Word },
    /// 位置 `at` の 2 つを入れ替えた値の和が 0 でない（同じ $e_i+e_j$ を入れると 0 にならない）
    Swap { at: (usize, usize), word: Word },
}

/// 多重線型写像の値の表 $f(e_{i_1},\dots,e_{i_k})$（無い項は 0）が交代か。隣どうしだけでなく、どの 2 か所も見る
pub fn flaw<R: Ring>(r: &R, values: &Tensor<R::E>) -> Option<Flaw> {
    // 同じものを入れると 0 にならない組を先に（いちばん分かりやすい反例）
    let pairs = |word: &Word| (0..word.len()).flat_map(|i| (i + 1..word.len()).map(move |j| (i, j))).collect::<Vec<_>>();
    for word in values.terms.keys() {
        if let Some(at) = pairs(word).into_iter().find(|(i, j)| word[*i] == word[*j]) {
            return Some(Flaw::Same { at, word: word.clone() });
        }
    }
    for (word, c) in &values.terms {
        for (i, j) in pairs(word) {
            let mut turned = word.clone();
            turned.swap(i, j);
            let other = values.terms.get(&turned).cloned().unwrap_or_else(|| r.zero());
            if !r.is_zero(&r.add(c, &other)) {
                return Some(Flaw::Swap { at: (i, j), word: word.clone() });
            }
        }
    }
    None
}

/// 斉次の関係（次数 1 以上）で生成した両側イデアルで割った商 $T(K^n)/\langle R\rangle$
#[derive(Clone, Debug, PartialEq)]
pub struct Quotient<E> {
    pub n: usize,
    pub relations: Vec<Tensor<E>>,
}

impl<E: Clone + PartialEq + std::fmt::Debug> Quotient<E> {
    /// 次数 `len` の部分のイデアル $I_r$ の、簡約した階段形（列は語の、辞書の**逆順**。小さい語が残るように）と主成分の列
    fn ideal<F: Field<E = E>>(&self, f: &F, len: usize, limit: usize) -> Option<(Vec<Word>, Mat<E>, Vec<usize>)> {
        let mut columns = words(self.n, len, limit)?;
        columns.reverse();
        let place: BTreeMap<&Word, usize> = columns.iter().enumerate().map(|(k, w)| (w, k)).collect_tree();
        // 前からの主成分だけを持って 1 行ずつ足す（行の数は、語の数の何倍にもなる）
        let mut rows: Vec<(usize, Vec<E>)> = Vec::new();
        for rel in &self.relations {
            let Some(Some(d)) = rel.degree() else { continue };
            if d > len {
                continue;
            }
            for i in 0..=len - d {
                for head in words(self.n, i, limit)? {
                    for tail in words(self.n, len - d - i, limit)? {
                        if f.stopped() {
                            return None;
                        }
                        let mut row = vec![f.zero(); columns.len()];
                        for (w, c) in &rel.terms {
                            row[place[&[head.as_slice(), w, &tail].concat()]] = c.clone();
                        }
                        for (p, old) in &rows {
                            if !f.is_zero(&row[*p]) {
                                let by = row[*p].clone();
                                row.iter_mut().zip(old).for_each(|(x, y)| *x = f.sub(x, &f.mul(&by, y)));
                            }
                        }
                        if let Some(p) = row.iter().position(|c| !f.is_zero(c)) {
                            let by = f.inv(&row[p]);
                            row.iter_mut().for_each(|x| *x = f.mul(&by, x));
                            rows.push((p, row));
                        }
                    }
                }
            }
        }
        let count = rows.len();
        let whole = Mat { rows: count, cols: columns.len(), a: rows.into_iter().flat_map(|r| r.1).collect() };
        let (m, pivots) = rref(f, &whole);
        Some((columns, m, pivots))
    }

    /// 次数 `len` の部分の次元。語が `limit` 個を超えるなら `None`
    pub fn dimension<F: Field<E = E>>(&self, f: &F, len: usize, limit: usize) -> Option<usize> {
        let (columns, _, pivots) = self.ideal(f, len, limit)?;
        Some(columns.len() - pivots.len())
    }

    /// 類の代表（同じ類なら同じ元になる）。$[x]=[y]$ は、代表が等しいこと
    pub fn reduced<F: Field<E = E>>(&self, f: &F, x: &Tensor<E>, limit: usize) -> Option<Tensor<E>> {
        let mut out = x.clone();
        let mut lengths: Vec<usize> = x.terms.keys().map(Vec::len).collect();
        lengths.sort_unstable();
        lengths.dedup();
        for len in lengths {
            let (columns, m, pivots) = self.ideal(f, len, limit)?;
            for (i, p) in pivots.iter().enumerate() {
                let Some(c) = out.terms.get(&columns[*p]).cloned() else { continue };
                let by = f.neg(&c);
                for (j, w) in columns.iter().enumerate() {
                    out.put(f, w.clone(), f.mul(&by, m.at(i, j)));
                }
            }
        }
        Some(out)
    }

    /// この関係が $v\otimes v$ の全部と同じものを生成するか（商が外積代数か）。2 次の部分の比べ合わせで決まる
    pub fn is_exterior<F: Field<E = E>>(&self, f: &F, limit: usize) -> Option<bool> {
        let two = |r: &Tensor<E>| r.degree() == Some(Some(2));
        if !self.relations.iter().all(|r| r.is_zero() || two(r)) {
            return Some(false);
        }
        // 小さすぎないか: 次元が合い、大きすぎないか: どの関係も Λ² で 0
        let inside = self.relations.iter().all(|r| r.alternated(f).is_zero());
        Some(inside && self.dimension(f, 2, limit)? == self.n * self.n.saturating_sub(1) / 2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canonical::Fp;
    use crate::exterior::binomial;

    const LIMIT: usize = 5000;

    fn t(terms: &[(&[usize], u64)]) -> Tensor<u64> {
        Tensor { terms: terms.iter().map(|(w, c)| (w.iter().map(|k| k - 1).collect(), *c)).collect() }
    }

    /// $v\otimes v$ を、$v$ が $K^n$ の全部を動くだけ
    fn squares(p: u64, n: usize) -> Vec<Tensor<u64>> {
        let f = Fp(p);
        words(p as usize, n, 1000).unwrap().iter().map(|v| {
            let v: Vec<u64> = v.iter().map(|c| *c as u64).collect();
            let v = Tensor::vector(&f, &v);
            v.product(&f, &v).unwrap()
        }).collect()
    }

    #[test]
    fn dividing_by_squares_gives_the_exterior_algebra() {
        // 全部の v⊗v で割った次元が二項係数・代表の一致が、並べ直した元の一致と同じ
        for p in [2, 3] {
            let f = Fp(p);
            for n in 1..=3 {
                let q = Quotient { n, relations: squares(p, n) };
                assert_eq!(q.is_exterior(&f, LIMIT), Some(true));
                for r in 0..=n + 1 {
                    assert_eq!(q.dimension(&f, r, LIMIT).map(|d| d as u128), binomial(n, r), "n={n} r={r} p={p}");
                }
                let one = |w: &Word| Tensor { terms: BTreeMap::from([(w.clone(), 1)]) };
                let kinds: Vec<_> = words(n, 3, LIMIT).unwrap().iter().map(|w| (q.reduced(&f, &one(w), LIMIT).unwrap(), one(w).alternated(&f))).collect();
                for x in &kinds {
                    for y in &kinds {
                        assert_eq!(x.0 == y.0, x.1 == y.1, "n={n} p={p}");
                    }
                }
            }
        }
    }

    #[test]
    fn other_relations_give_other_algebras() {
        let swap = |n: usize, sign: u64| -> Vec<Tensor<u64>> {
            (1..=n).flat_map(|i| (1..=n).map(move |j| (i, j))).filter(|(i, j)| i < j).map(|(i, j)| t(&[(&[i, j], 1), (&[j, i], sign)])).collect()
        };
        // 入れ替えて同じ: 対称代数。次元は重複組合せ
        let q = Quotient { n: 3, relations: swap(3, 6) };
        assert_eq!(q.is_exterior(&Fp(7), LIMIT), Some(false));
        assert_eq!((0..=3).map(|r| q.dimension(&Fp(7), r, LIMIT).unwrap()).collect::<Vec<_>>(), [1, 3, 6, 10]);
        // 入れ替えると −: v⊗v の無い分だけでは足りない（どの標数でも、e_i⊗e_i が残る）
        for p in [2, 7] {
            let q = Quotient { n: 2, relations: swap(2, 1) };
            assert_eq!(q.is_exterior(&Fp(p), LIMIT), Some(false));
            assert_eq!(q.dimension(&Fp(p), 2, LIMIT), Some(3));
            // e_i² も入れれば外積代数
            let mut all = swap(2, 1);
            all.extend([t(&[(&[1, 1], 1)]), t(&[(&[2, 2], 1)])]);
            assert_eq!(Quotient { n: 2, relations: all }.is_exterior(&Fp(p), LIMIT), Some(true));
        }
        // 関係が無ければ、テンソルのまま
        assert_eq!(Quotient { n: 2, relations: vec![] }.dimension(&Fp(5), 3, LIMIT), Some(8));
    }

    #[test]
    fn a_map_that_is_not_alternating_gives_the_pair() {
        let f = Fp(7);
        assert_eq!(flaw(&f, &t(&[(&[1, 2], 3), (&[2, 1], 4)])), None);
        // 内積
        assert_eq!(flaw(&f, &t(&[(&[1, 1], 1), (&[2, 2], 1)])), Some(Flaw::Same { at: (0, 1), word: vec![0, 0] }));
        assert_eq!(flaw(&f, &t(&[(&[1, 2], 3), (&[2, 1], 3)])), Some(Flaw::Swap { at: (0, 1), word: vec![0, 1] }));
        // 1 つ目と 3 つ目だけで破れる: 隣どうしの入れ替えは調べても、同じものは離れた所に入る
        assert!(matches!(flaw(&f, &t(&[(&[1, 2, 1], 1)])), Some(Flaw::Same { at: (0, 2), .. })));
        // 𝔽₂ では、入れ替えて同じ = 入れ替えると −。それでも対角があれば交代でない
        assert_eq!(flaw(&Fp(2), &t(&[(&[1, 2], 1), (&[2, 1], 1)])), None);
        assert!(matches!(flaw(&Fp(2), &t(&[(&[1, 2], 1), (&[2, 1], 1), (&[2, 2], 1)])), Some(Flaw::Same { .. })));
    }

    #[test]
    fn tensors_keep_the_order() {
        let f = Fp(7);
        let (u, v) = (Tensor::vector(&f, &[3, 1]), Tensor::vector(&f, &[1, 2]));
        let uv = u.product(&f, &v).unwrap();
        assert_eq!(uv, t(&[(&[1, 1], 3), (&[1, 2], 6), (&[2, 1], 1), (&[2, 2], 2)]));
        assert_ne!(uv, v.product(&f, &u).unwrap());
        assert_eq!(uv.alternated(&f).terms, BTreeMap::from([(vec![0, 1], 5)]));
        assert_eq!(words(3, 2, 8), None);
        assert_eq!(words(0, 0, 8), Some(vec![vec![]]));
    }
}
