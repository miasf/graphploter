//! クリフォード代数 $\operatorname{Cl}(V,g)=T(V)/\langle v\otimes v-g(v,v)\rangle$ の積（文書 40 の EA6）。
//!
//! - 元は $\Lambda V$ と同じ入れ物 [`Ext`]（$e_I$ は小さい順の $e_{i_1}\wedge\cdots\wedge e_{i_k}$）。同じ入れ物に、別の積を入れる:
//!   ベクトル $v$ を左から掛けると $v\,\omega=v\wedge\omega+\iota_{g(v)}\omega$。並べ替えの符号は [`super::merge`]、縮約は [`Ext::contract`] のもの
//! - $g=0$ なら縮約が全部消えて、積は $\wedge$ そのもの
//! - $g$ は対角でなくてよい。直交していない基底では $e_1e_2=g_{12}+e_1\wedge e_2$ なので、並べて書いた積 $e_{i_1}\cdots e_{i_k}$ を基底にした
//!   書き方と行き来する（[`Form::to_products`]・[`Form::from_products`]）
//! - 割り算をしない。逆元は、使う側が $x\tilde x$ などの数で割る

use super::{keys, Ext, Key};
use crate::canonical::Ring;
use std::collections::BTreeMap;

/// 計量 $g_{ij}$（対称な正方行列）
#[derive(Clone, Debug, PartialEq)]
pub struct Form<E> {
    pub rows: Vec<Vec<E>>,
}

impl<E: Clone + PartialEq> Form<E> {
    /// 対角でないところがすべて 0 か
    pub fn diagonal<R: Ring<E = E>>(&self, r: &R) -> bool {
        self.rows.iter().enumerate().all(|(i, row)| row.iter().enumerate().all(|(j, c)| i == j || r.is_zero(c)))
    }

    /// $e_i\,x$
    fn left<R: Ring<E = E>>(&self, r: &R, i: usize, x: &Ext<E>) -> Option<Ext<E>> {
        let up = Ext::term(r, vec![i], r.one()).wedge(r, x)?;
        Some(up.add(r, &x.contract(r, &self.rows[i])?))
    }

    /// $e_I\,b$。$e_i\wedge\xi=e_i\xi-\iota_{g(e_i)}\xi$ を先頭からほどく
    fn times_basis<R: Ring<E = E>>(&self, r: &R, key: &[usize], b: &Ext<E>, known: &mut BTreeMap<Key, Ext<E>>) -> Option<Ext<E>> {
        let Some((i, rest)) = key.split_first() else { return Some(b.clone()) };
        if let Some(x) = known.get(key) {
            return Some(x.clone());
        }
        let tail = self.times_basis(r, rest, b, known)?;
        let mut out = self.left(r, *i, &tail)?;
        for (k, c) in Ext::term(r, rest.to_vec(), r.one()).contract(r, &self.rows[*i])?.terms {
            out = out.sub(r, &self.times_basis(r, &k, b, known)?.scale(r, &c));
        }
        known.insert(key.to_vec(), out.clone());
        Some(out)
    }

    /// 積 $ab$。番号が次元に収まることは、使う側が見ておく
    pub fn product<R: Ring<E = E>>(&self, r: &R, a: &Ext<E>, b: &Ext<E>) -> Option<Ext<E>> {
        let mut known = BTreeMap::new();
        let mut out = Ext::zero();
        for (key, c) in &a.terms {
            if r.stopped() {
                return None;
            }
            out = out.add(r, &self.times_basis(r, key, b, &mut known)?.scale(r, c));
        }
        (!r.stopped()).then_some(out)
    }

    /// 並べて書いた積 $e_{i_1}e_{i_2}\cdots$（番号の順は書いたとおり）
    pub fn word<R: Ring<E = E>>(&self, r: &R, word: &[usize]) -> Option<Ext<E>> {
        word.iter().rev().try_fold(Ext::scalar(r, r.one()), |x, i| self.left(r, *i, &x))
    }

    /// $\wedge$ の基底の係数を、小さい順の積 $e_{i_1}\cdots e_{i_k}$ の係数に
    pub fn to_products<R: Ring<E = E>>(&self, r: &R, x: &Ext<E>) -> Option<Ext<E>> {
        if self.diagonal(r) {
            return Some(x.clone());
        }
        let (mut rest, mut out) = (x.clone(), Ext::zero());
        // 積 e_I は e_I（∧）と、次数の低い項の和なので、次数の高い方から
        while let Some(key) = rest.terms.keys().max_by_key(|k| k.len()).cloned() {
            let c = rest.at(r, &key);
            rest = rest.sub(r, &self.word(r, &key)?.scale(r, &c));
            out.put(r, key, c);
            if r.stopped() {
                return None;
            }
        }
        Some(out)
    }

    /// 小さい順の積の係数を、$\wedge$ の基底の係数に
    pub fn from_products<R: Ring<E = E>>(&self, r: &R, x: &Ext<E>) -> Option<Ext<E>> {
        x.terms.iter().try_fold(Ext::zero(), |out, (k, c)| Some(out.add(r, &self.word(r, k)?.scale(r, c))))
    }

    /// 左から $x$ を掛ける写像の行列（基底 $e_I$ は、次数の順・辞書の順）。大きさ $2^n$ が `limit` を超えるなら `None`
    pub fn table<R: Ring<E = E>>(&self, r: &R, x: &Ext<E>, limit: usize) -> Option<(Vec<Key>, Vec<Vec<E>>)> {
        let n = self.rows.len();
        if 1usize.checked_shl(n as u32)? > limit {
            return None;
        }
        let all: Vec<Key> = (0..=n).map(|k| keys(n, k, limit)).collect::<Option<Vec<_>>>()?.concat();
        let images: Vec<Ext<E>> = all.iter().map(|k| self.product(r, x, &Ext::term(r, k.clone(), r.one()))).collect::<Option<_>>()?;
        let rows = all.iter().map(|i| images.iter().map(|w| w.at(r, i)).collect()).collect();
        Some((all, rows))
    }
}

/// 次数 k の部分に付ける符号の変換
fn graded<R: Ring>(r: &R, x: &Ext<R::E>, odd: impl Fn(usize) -> bool) -> Ext<R::E> {
    Ext { terms: x.terms.iter().map(|(k, c)| (k.clone(), super::signed(r, odd(k.len()), c.clone()))).collect() }
}

/// 逆順 $\tilde x$: $\widetilde{v_1v_2\cdots v_k}=v_k\cdots v_2v_1$（次数 k では $(-1)^{k(k-1)/2}$ 倍）
pub fn reversed<R: Ring>(r: &R, x: &Ext<R::E>) -> Ext<R::E> {
    graded(r, x, |k| k % 4 >= 2)
}

/// 共役 $\bar x$: 逆順にして、ベクトルの符号も変える（四元数では $\overline{a+bi+cj+dk}=a-bi-cj-dk$）
pub fn conjugate<R: Ring>(r: &R, x: &Ext<R::E>) -> Ext<R::E> {
    graded(r, x, |k| k % 4 == 1 || k % 4 == 2)
}
