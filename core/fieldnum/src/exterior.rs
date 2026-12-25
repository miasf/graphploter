//! 外積代数 $\Lambda(V)=T(V)/\langle v\otimes v\rangle$ の計算の芯（文書 40）。
//!
//! 行列式・小行列式・$\Lambda^kT$・微分形式の $\wedge$・評価・引き戻し・$\iota_X$・星は、どれもここの同じ演算で計算する。
//!
//! - 元は「小さい順の番号の組 → 係数」。0 の係数は持たない。次数の混じった元 $1+e_1$ も同じ形
//! - 係数は [`Ring`]（整数・有理数・$\mathbb F_p$・多項式・式）。**割り算をしない**ので、標数 2 でも、文字で割った所が 0 になる場合も正しい。
//!   割り算が要るのは [`factors`]（1 枚の平面に戻す）だけ
//! - 並べ替えの符号は 1 か所（[`merge`]）でだけ決める
//! - 評価の約束は $(e^1\wedge e^2)(e_1,e_2)=1$（階乗を掛けない。[`pair`]）。$\iota_\alpha$ は先頭に入れる
//! - ベクトルの側 $\Lambda V$ と、測る側 $\Lambda V^*$ の区別・基底の名前・点は、使う側が型として持つ（ここは番号だけ）
//! - 項の数が増えすぎる計算は、使う側の [`Ring::stopped`] で途中でやめて `None`

use crate::canonical::{Field, Ring};
use std::collections::BTreeMap;

pub mod clifford;
pub mod letters;
pub mod tensor;

/// 小さい順の番号の組
pub type Key = Vec<usize>;

/// 外積代数の元
#[derive(Clone, Debug, PartialEq)]
pub struct Ext<E> {
    pub terms: BTreeMap<Key, E>,
}

impl<E> Default for Ext<E> {
    fn default() -> Self {
        Ext { terms: BTreeMap::new() }
    }
}

/// 小さい順の 2 つの組をつないで並べ直した組と、入れ替えの回数が奇数か。同じ番号があれば `None`（$e_i\wedge e_i=0$）
pub fn merge(a: &[usize], b: &[usize]) -> Option<(Key, bool)> {
    let mut out = Vec::with_capacity(a.len() + b.len());
    let (mut i, mut j, mut odd) = (0, 0, false);
    while i < a.len() && j < b.len() {
        if a[i] == b[j] {
            return None;
        }
        if a[i] < b[j] {
            out.push(a[i]);
            i += 1;
        } else {
            // b[j] は、残っている a の全部を飛び越す
            odd ^= (a.len() - i) % 2 == 1;
            out.push(b[j]);
            j += 1;
        }
    }
    out.extend_from_slice(&a[i..]);
    out.extend_from_slice(&b[j..]);
    Some((out, odd))
}

/// 書いた順の番号の組を小さい順に直した組と、置換が奇か。同じ番号があれば `None`
pub fn sorted(written: &[usize]) -> Option<(Key, bool)> {
    let mut out = Vec::new();
    let mut odd = false;
    for k in written {
        let (next, o) = merge(&out, &[*k])?;
        out = next;
        odd ^= o;
    }
    Some((out, odd))
}

/// 0..n の中の、小さい順の k 個の組を、辞書の順に全部（基底 $e_I$ の並び）。`limit` 個を超えるなら `None`
pub fn keys(n: usize, k: usize, limit: usize) -> Option<Vec<Key>> {
    if binomial(n, k)? > limit as u128 {
        return None;
    }
    let mut out = Vec::new();
    if k > n {
        return Some(out);
    }
    let mut at: Key = (0..k).collect();
    loop {
        out.push(at.clone());
        let Some(i) = (0..k).rev().find(|&i| at[i] < n - k + i) else { return Some(out) };
        at[i] += 1;
        for j in i + 1..k {
            at[j] = at[j - 1] + 1;
        }
    }
}

/// $\dim\Lambda^k(K^n)=\binom nk$（$k>n$ なら 0。$\binom00=1$）。桁があふれたら `None`
pub fn binomial(n: usize, k: usize) -> Option<u128> {
    if k > n {
        return Some(0);
    }
    let k = k.min(n - k) as u128;
    (0..k).try_fold(1u128, |c, i| Some(c.checked_mul(n as u128 - i)? / (i + 1)))
}

fn signed<R: Ring>(r: &R, odd: bool, c: R::E) -> R::E {
    if odd { r.neg(&c) } else { c }
}

impl<E: Clone + PartialEq> Ext<E> {
    pub fn zero() -> Self {
        Self::default()
    }

    /// 0 次の元（数）
    pub fn scalar<R: Ring<E = E>>(r: &R, c: E) -> Self {
        Self::term(r, Vec::new(), c)
    }

    /// $c\,e_I$（`key` は小さい順）
    pub fn term<R: Ring<E = E>>(r: &R, key: Key, c: E) -> Self {
        let mut out = Self::zero();
        out.put(r, key, c);
        out
    }

    /// $\sum v_ie_i$
    pub fn vector<R: Ring<E = E>>(r: &R, v: &[E]) -> Self {
        let mut out = Self::zero();
        v.iter().enumerate().for_each(|(i, c)| out.put(r, vec![i], c.clone()));
        out
    }

    /// 項を足す（消えた項は残さない）
    pub fn put<R: Ring<E = E>>(&mut self, r: &R, key: Key, c: E) {
        let c = match self.terms.get(&key) {
            Some(old) => r.add(old, &c),
            None => c,
        };
        if r.is_zero(&c) {
            self.terms.remove(&key);
        } else {
            self.terms.insert(key, c);
        }
    }

    pub fn is_zero(&self) -> bool {
        self.terms.is_empty()
    }

    /// 係数（無い項は 0）
    pub fn at<R: Ring<E = E>>(&self, r: &R, key: &[usize]) -> E {
        self.terms.get(key).cloned().unwrap_or_else(|| r.zero())
    }

    /// 次数。0 は `Some(None)`（どの次数の 0 とも読める）、次数の混じった元は `None`
    pub fn degree(&self) -> Option<Option<usize>> {
        let mut all = self.terms.keys().map(Vec::len);
        let Some(first) = all.next() else { return Some(None) };
        all.all(|k| k == first).then_some(Some(first))
    }

    /// 次数 k の部分
    pub fn grade(&self, k: usize) -> Self {
        Ext { terms: self.terms.iter().filter(|(i, _)| i.len() == k).map(|(i, c)| (i.clone(), c.clone())).collect() }
    }

    pub fn add<R: Ring<E = E>>(&self, r: &R, o: &Self) -> Self {
        let mut out = self.clone();
        o.terms.iter().for_each(|(k, c)| out.put(r, k.clone(), c.clone()));
        out
    }

    pub fn neg<R: Ring<E = E>>(&self, r: &R) -> Self {
        Ext { terms: self.terms.iter().map(|(k, c)| (k.clone(), r.neg(c))).collect() }
    }

    pub fn sub<R: Ring<E = E>>(&self, r: &R, o: &Self) -> Self {
        self.add(r, &o.neg(r))
    }

    pub fn scale<R: Ring<E = E>>(&self, r: &R, by: &E) -> Self {
        let mut out = Self::zero();
        self.terms.iter().for_each(|(k, c)| out.put(r, k.clone(), r.mul(by, c)));
        out
    }

    /// $\alpha\wedge\beta$。左の係数を左から掛ける
    pub fn wedge<R: Ring<E = E>>(&self, r: &R, o: &Self) -> Option<Self> {
        let mut out = Self::zero();
        for (a, x) in &self.terms {
            if r.stopped() {
                return None;
            }
            for (b, y) in &o.terms {
                if let Some((key, odd)) = merge(a, b) {
                    out.put(r, key, signed(r, odd, r.mul(x, y)));
                }
            }
        }
        Some(out)
    }

    /// $\alpha^m=\alpha\wedge\cdots\wedge\alpha$（$m=0$ は 1）
    pub fn power<R: Ring<E = E>>(&self, r: &R, m: usize) -> Option<Self> {
        (0..m).try_fold(Self::scalar(r, r.one()), |out, _| out.wedge(r, self))
    }

    /// 縮約 $\iota_\alpha$: 組の先頭に 1 次の元を入れる。$\Lambda V$ に余ベクトル・$\Lambda V^*$ にベクトル、のどちらにも使う
    pub fn contract<R: Ring<E = E>>(&self, r: &R, with: &[E]) -> Option<Self> {
        let mut out = Self::zero();
        for (key, c) in &self.terms {
            if r.stopped() {
                return None;
            }
            for (at, i) in key.iter().enumerate() {
                let Some(v) = with.get(*i).filter(|v| !r.is_zero(v)) else { continue };
                let rest = key.iter().copied().filter(|j| j != i).collect();
                out.put(r, rest, signed(r, at % 2 == 1, r.mul(v, c)));
            }
        }
        Some(out)
    }
}

/// $\langle\omega,\xi\rangle=\sum_I\omega_I\xi_I$（次数の違う項どうしは 0）。$\langle\alpha_1\wedge\cdots\wedge\alpha_k,v_1\wedge\cdots\wedge v_k\rangle=\det[\alpha_i(v_j)]$
pub fn pair<R: Ring>(r: &R, form: &Ext<R::E>, vector: &Ext<R::E>) -> R::E {
    form.terms.iter().filter_map(|(k, c)| Some(r.mul(c, vector.terms.get(k)?))).fold(r.zero(), |s, c| r.add(&s, &c))
}

/// ベクトルを左から順に掛けた $v_1\wedge\cdots\wedge v_k$（0 本なら 1）
pub fn product<R: Ring>(r: &R, vectors: &[Vec<R::E>]) -> Option<Ext<R::E>> {
    vectors.iter().try_fold(Ext::scalar(r, r.one()), |out, v| out.wedge(r, &Ext::vector(r, v)))
}

/// 斉次の形式の値 $\omega(v_1,\ldots,v_k)$。本数が次数と違えば `Err`
pub fn evaluate<R: Ring>(r: &R, form: &Ext<R::E>, vectors: &[Vec<R::E>]) -> Result<Option<R::E>, String> {
    match form.degree() {
        None => return Err("次数の混じった形式は、次数ごとに分けて値を取ってください".into()),
        Some(Some(k)) if k != vectors.len() => return Err(format!("{k} 次の形式には、ベクトルを {k} 本渡してください（{} 本です）", vectors.len())),
        _ => {}
    }
    Ok(product(r, vectors).map(|v| pair(r, form, &v)))
}

/// 行ごとに書いた行列（$m\times n$。$j$ 列目が $Te_j$）。0 行・0 列でも大きさが分かるように、列の数を別に持つ
#[derive(Clone, Debug, PartialEq)]
pub struct Matrix<E> {
    pub rows: Vec<Vec<E>>,
    pub cols: usize,
}

impl<E: Clone> Matrix<E> {
    pub fn new(rows: Vec<Vec<E>>, cols: usize) -> Self {
        assert!(rows.iter().all(|r| r.len() == cols), "行の長さがそろっていない");
        Matrix { rows, cols }
    }

    pub fn column(&self, j: usize) -> Vec<E> {
        self.rows.iter().map(|r| r[j].clone()).collect()
    }

    pub fn transposed(&self) -> Self {
        Matrix { rows: (0..self.cols).map(|j| self.column(j)).collect(), cols: self.rows.len() }
    }
}

/// 写像が誘導する $\Lambda T$: $e_{j_1}\wedge\cdots\wedge e_{j_k}\mapsto Te_{j_1}\wedge\cdots\wedge Te_{j_k}$（次数の混じった元にも使える）
pub fn induced<R: Ring>(r: &R, t: &Matrix<R::E>, x: &Ext<R::E>) -> Option<Ext<R::E>> {
    let mut out = Ext::zero();
    // 小さい順に並んだ組は、前の組と頭が同じことが多いので、頭の積を使い回す
    let mut heads: Vec<(usize, Ext<R::E>)> = Vec::new();
    for (key, c) in &x.terms {
        let same = heads.iter().zip(key).take_while(|((j, _), k)| j == *k).count();
        heads.truncate(same);
        for j in &key[same..] {
            let column = Ext::vector(r, &t.column(*j));
            let next = match heads.last() {
                Some((_, head)) => head.wedge(r, &column)?,
                None => column,
            };
            heads.push((*j, next));
        }
        let image = heads.last().map_or_else(|| Ext::scalar(r, r.one()), |(_, w)| w.clone());
        out = out.add(r, &image.scale(r, c));
    }
    Some(out)
}

/// 引き戻し $T^*\omega$（形式の側。$\langle T^*\omega,\xi\rangle=\langle\omega,\Lambda T\,\xi\rangle$）。係数を移した点で計算するのは使う側
pub fn pullback<R: Ring>(r: &R, t: &Matrix<R::E>, form: &Ext<R::E>) -> Option<Ext<R::E>> {
    induced(r, &t.transposed(), form)
}

/// 複合行列 $C_k(A)$（$[\Lambda^kA]$ の成分 $\det A_{I,J}$）。行・列は [`keys`] の順。成分が `limit` 個を超えるなら `None`
pub fn compound<R: Ring>(r: &R, a: &Matrix<R::E>, k: usize, limit: usize) -> Option<Matrix<R::E>> {
    let (rows, cols) = (keys(a.rows.len(), k, limit)?, keys(a.cols, k, limit)?);
    if rows.len().checked_mul(cols.len())? > limit {
        return None;
    }
    let images: Vec<Ext<R::E>> = cols.iter().map(|j| induced(r, a, &Ext::term(r, j.clone(), r.one()))).collect::<Option<_>>()?;
    Some(Matrix { rows: rows.iter().map(|i| images.iter().map(|w| w.at(r, i)).collect()).collect(), cols: cols.len() })
}

/// 行列式: 最高次の $\Lambda^nT$ の倍率（0 次なら 1）。正方行列でなければ `Err`。項は $2^n$ 個まで増えるので、大きい行列は割り算のある道で
pub fn determinant<R: Ring>(r: &R, a: &Matrix<R::E>) -> Result<Option<R::E>, String> {
    let n = a.rows.len();
    if n != a.cols {
        return Err(format!("行列式は正方行列で使えます（{n}×{} の行列です）", a.cols));
    }
    let top: Key = (0..n).collect();
    Ok(induced(r, a, &Ext::term(r, top.clone(), r.one())).map(|w| w.at(r, &top)))
}

/// 微分としての作用 $D_A(v_1\wedge\cdots\wedge v_k)=\sum_iv_1\wedge\cdots\wedge Av_i\wedge\cdots\wedge v_k$（$\Lambda^kA$ とは別。最高次での倍率はトレース）
pub fn derivation<R: Ring>(r: &R, a: &Matrix<R::E>, x: &Ext<R::E>) -> Option<Ext<R::E>> {
    let mut out = Ext::zero();
    for (key, c) in &x.terms {
        for (at, j) in key.iter().enumerate() {
            let head = Ext::term(r, key[..at].to_vec(), c.clone());
            let tail = Ext::term(r, key[at + 1..].to_vec(), r.one());
            out = out.add(r, &head.wedge(r, &Ext::vector(r, &a.column(*j)))?.wedge(r, &tail)?);
        }
    }
    Some(out)
}

/// [`derivation`] の、基底 $e_J$ についての行列（加法的な複合行列 $A^{[k]}=\left.\frac{d}{dt}\Lambda^k(I+tA)\right|_{t=0}$）。並びと上限は [`compound`] と同じ
pub fn additive_compound<R: Ring>(r: &R, a: &Matrix<R::E>, k: usize, limit: usize) -> Option<Matrix<R::E>> {
    let all = keys(a.cols, k, limit)?;
    if all.len().checked_mul(all.len())? > limit {
        return None;
    }
    let images: Vec<Ext<R::E>> = all.iter().map(|j| derivation(r, a, &Ext::term(r, j.clone(), r.one()))).collect::<Option<_>>()?;
    Some(Matrix { rows: all.iter().map(|i| images.iter().map(|w| w.at(r, i)).collect()).collect(), cols: all.len() })
}

/// 星 $\star$: $\alpha\wedge\star\beta=\langle\alpha,\beta\rangle\,v\,e_1\wedge\cdots\wedge e_n$。
/// `inner` は、この元の側の内積の表（形式なら $G^{-1}$）、`volume` は体積の係数 $v$（正の向きの座標で $\sqrt{|\det G|}$）
pub fn star<R: Ring>(r: &R, inner: &Matrix<R::E>, volume: &R::E, x: &Ext<R::E>) -> Option<Ext<R::E>> {
    let n = inner.cols;
    // 内積の表を掛けた係数 ⟨e_I, β⟩
    let lowered = induced(r, inner, x)?;
    let mut out = Ext::zero();
    for (key, c) in &lowered.terms {
        let rest: Key = (0..n).filter(|i| !key.contains(i)).collect();
        let (_, odd) = merge(key, &rest)?;
        out.put(r, rest, signed(r, odd, r.mul(volume, c)));
    }
    Some(out)
}

/// パフィアン。$b$ は交代行列（対角が 0・$b_{ji}=-b_{ij}$。標数 2 でも対角を見る）で、奇数次なら 0。階乗で割らない
pub fn pfaffian<R: Ring>(r: &R, b: &Matrix<R::E>) -> Result<Option<R::E>, String> {
    let n = b.rows.len();
    let alternating = n == b.cols && (0..n).all(|i| r.is_zero(&b.rows[i][i]) && (0..i).all(|j| b.rows[i][j] == r.neg(&b.rows[j][i])));
    if !alternating {
        return Err("パフィアンは交代行列（対角が 0 で、転置すると符号が変わる行列）で使えます".into());
    }
    fn go<R: Ring>(r: &R, b: &Matrix<R::E>, left: &[usize], seen: &mut BTreeMap<Key, R::E>) -> Option<R::E> {
        let Some((first, rest)) = left.split_first() else { return Some(r.one()) };
        if rest.len() % 2 == 0 {
            return Some(r.zero());
        }
        if let Some(v) = seen.get(left) {
            return Some(v.clone());
        }
        if r.stopped() {
            return None;
        }
        let mut sum = r.zero();
        for (at, j) in rest.iter().enumerate() {
            if r.is_zero(&b.rows[*first][*j]) {
                continue;
            }
            let others: Key = rest.iter().copied().filter(|k| k != j).collect();
            sum = r.add(&sum, &signed(r, at % 2 == 1, r.mul(&b.rows[*first][*j], &go(r, b, &others, seen)?)));
        }
        seen.insert(left.to_vec(), sum.clone());
        Some(sum)
    }
    Ok(go(r, b, &(0..n).collect::<Vec<_>>(), &mut BTreeMap::new()))
}

/// 1 枚の平面に戻した答え
#[derive(Clone, Debug, PartialEq)]
pub enum Plane<E> {
    /// $\xi=c\,u_1\wedge\cdots\wedge u_k$（$u_s$ は、選んだ番号の成分が単位行列になる組）
    Simple { by: E, along: Vec<Vec<E>> },
    /// 分けられない。組み立て直した元と違う係数の番号
    Mixed { at: Key },
}

/// 番号 `pivot` のまわりから組み立てた $k$ 本 $w_s=\sum_j\xi_{I[s\to j]}e_j$（$n$ は空間の次元）。$\xi$ が分けられれば $\xi_I^{k-1}\xi=w_1\wedge\cdots\wedge w_k$
pub fn around<R: Ring>(r: &R, x: &Ext<R::E>, pivot: &[usize], n: usize) -> Vec<Vec<R::E>> {
    let entry = |s: usize, j: usize| {
        let mut written = pivot.to_vec();
        written[s] = j;
        // 並べ直した組の係数に、並べ直しの符号を付ける。同じ番号が 2 つなら 0
        sorted(&written).map_or_else(|| r.zero(), |(key, odd)| signed(r, odd, x.at(r, &key)))
    };
    (0..pivot.len()).map(|s| (0..n).map(|j| entry(s, j)).collect()).collect()
}

/// 1 枚の平面に戻せるための関係式 $\xi_I^{k-1}\xi-w_1\wedge\cdots\wedge w_k$（$k\ge1$ 次。割り算をしない）。
///
/// $\xi_I\ne0$ なら、これが 0 であることと $\xi=u_1\wedge\cdots\wedge u_k$ と書けることは同じ。分けられる元では $\xi_I=0$ でも 0 になるので、
/// 係数に文字があって $\xi_I$ が 0 になりうるときは、$\xi$ に出てくる全部の $I$ の関係式を合わせると、必要十分になる
pub fn relations<R: Ring>(r: &R, x: &Ext<R::E>, pivot: &[usize], n: usize) -> Option<Ext<R::E>> {
    let c = x.at(r, pivot);
    let scale = (1..pivot.len()).fold(r.one(), |p, _| r.mul(&p, &c));
    Some(x.scale(r, &scale).sub(r, &product(r, &around(r, x, pivot, n))?))
}

/// 斉次の元を $c\,u_1\wedge\cdots\wedge u_k$ と書く（$n$ は空間の次元）。0・次数の混じった元は `Err`（平面が決まらない）。
/// 自乗が 0 かどうかでは決めない（3 次から上では、自乗が 0 でも分けられない元がある）
pub fn factors<F: Field>(f: &F, x: &Ext<F::E>, n: usize) -> Result<Option<Plane<F::E>>, String> {
    let k = match x.degree() {
        Some(Some(k)) => k,
        Some(None) => return Err("0 には、張る平面がありません".into()),
        None => return Err("次数の混じった元は、1 枚の平面では表せません".into()),
    };
    let Some((pivot, by)) = x.terms.iter().next() else { return Err("0 には、張る平面がありません".into()) };
    if k == 0 {
        return Ok(Some(Plane::Simple { by: by.clone(), along: Vec::new() }));
    }
    let inverse = f.inv(by);
    let along: Vec<Vec<F::E>> = around(f, x, pivot, n).into_iter().map(|w| w.iter().map(|c| f.mul(c, &inverse)).collect()).collect();
    let Some(built) = product(f, &along) else { return Ok(None) };
    let gap = x.sub(f, &built.scale(f, by));
    Ok(Some(match gap.terms.into_iter().next() {
        None => Plane::Simple { by: by.clone(), along },
        Some((at, _)) => Plane::Mixed { at },
    }))
}

#[cfg(test)]
mod tests;
