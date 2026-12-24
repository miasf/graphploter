//! 行列の標準形の計算の芯（文書 37 の LN4）: 固有多項式・最小多項式・有理標準形・スミス標準形・エルミート標準形・ジョルダン鎖。
//!
//! 数の種類を知らない形で書く。計算の規則は [`Ring`]・[`Field`]・[`Euclid`] を実装した値が持ち、元はただの値:
//! 有理数（core が大きな分数で実装する）・$\mathbb F_p$（[`Fp`]）・体の上の多項式（[`Polys`]）・整数で同じ手順を使う。
//! 0 の判定はちょうどなので、小数は入れない（小数で書いた行列のシュア分解は [`schur`]）。
//!
//! 重い所は、使う側が [`Ring::mul`] の中で仕事の量を数え、[`Ring::stopped`] で止める（ここで時計は読まない）。

mod forms;
mod poly;
pub mod schur;
#[cfg(test)]
mod tests;

pub use forms::{hermite, jordan_basis, nullities, rational, smith, Rational, Smith};
pub use poly::{divrem, eval, gcd, inverse_polynomial, lcm, monic, power_mod, roots_mod_p, trim, Polys};

/// 可換環の計算の規則
pub trait Ring {
    type E: Clone + PartialEq + std::fmt::Debug;
    fn zero(&self) -> Self::E;
    fn one(&self) -> Self::E;
    fn add(&self, a: &Self::E, b: &Self::E) -> Self::E;
    fn neg(&self, a: &Self::E) -> Self::E;
    fn mul(&self, a: &Self::E, b: &Self::E) -> Self::E;
    fn sub(&self, a: &Self::E, b: &Self::E) -> Self::E {
        self.add(a, &self.neg(b))
    }
    fn is_zero(&self, a: &Self::E) -> bool {
        *a == self.zero()
    }
    /// 使う側が決めた仕事の量を使い切ったか。真なら、長い計算は途中でやめて `None` を返す
    fn stopped(&self) -> bool {
        false
    }
}

/// 体
pub trait Field: Ring {
    /// 0 でない元の逆元
    fn inv(&self, a: &Self::E) -> Self::E;
}

/// 割り算と余りのある環（整数・1 変数の多項式）
pub trait Euclid: Ring {
    /// $a = qb + r$（r は 0 か、b より小さい）。$b\ne0$
    fn divrem(&self, a: &Self::E, b: &Self::E) -> (Self::E, Self::E);
    /// 大きさ（整数は絶対値、多項式は次数）で a が b より小さいか。0 は渡さない
    fn smaller(&self, a: &Self::E, b: &Self::E) -> bool;
    /// 0 でない a を代表の形（正の整数・モニック）にする単元 u と、その逆元
    fn unit(&self, a: &Self::E) -> (Self::E, Self::E);
}

/// $\mathbb F_p$（p は素数。元は 0..p）
#[derive(Clone, Copy, Debug)]
pub struct Fp(pub u64);

impl Ring for Fp {
    type E = u64;
    fn zero(&self) -> u64 {
        0
    }
    fn one(&self) -> u64 {
        1
    }
    fn add(&self, a: &u64, b: &u64) -> u64 {
        ((*a as u128 + *b as u128) % self.0 as u128) as u64
    }
    fn neg(&self, a: &u64) -> u64 {
        if *a == 0 { 0 } else { self.0 - a }
    }
    fn mul(&self, a: &u64, b: &u64) -> u64 {
        ((*a as u128 * *b as u128) % self.0 as u128) as u64
    }
}

impl Field for Fp {
    fn inv(&self, a: &u64) -> u64 {
        // a^(p−2)
        let (mut out, mut base, mut e) = (1, *a, self.0 - 2);
        while e > 0 {
            if e & 1 == 1 {
                out = self.mul(&out, &base);
            }
            base = self.mul(&base, &base);
            e >>= 1;
        }
        out
    }
}

/// 素数か（$\mathbb F_p$ の p を確かめる。割って試すので $10^{12}$ くらいまで）
pub fn is_prime(p: u64) -> bool {
    p >= 2 && (2..).take_while(|d: &u64| d * d <= p).all(|d| p % d != 0)
}

/// 行列（行の順）
#[derive(Clone, Debug, PartialEq)]
pub struct Mat<E> {
    pub rows: usize,
    pub cols: usize,
    pub a: Vec<E>,
}

impl<E: Clone> Mat<E> {
    pub fn new(rows: usize, cols: usize, a: Vec<E>) -> Mat<E> {
        debug_assert_eq!(a.len(), rows * cols);
        Mat { rows, cols, a }
    }
    pub fn at(&self, i: usize, j: usize) -> &E {
        &self.a[i * self.cols + j]
    }
    /// 列の並びから
    pub fn of_cols(cols: &[Vec<E>]) -> Mat<E> {
        let rows = cols.first().map_or(0, Vec::len);
        Mat { rows, cols: cols.len(), a: (0..rows).flat_map(|i| cols.iter().map(move |c| c[i].clone())).collect() }
    }
    pub fn map<F>(&self, f: impl Fn(&E) -> F) -> Mat<F> {
        Mat { rows: self.rows, cols: self.cols, a: self.a.iter().map(f).collect() }
    }
}

pub fn identity<R: Ring>(r: &R, n: usize) -> Mat<R::E> {
    Mat { rows: n, cols: n, a: (0..n * n).map(|k| if k / n == k % n { r.one() } else { r.zero() }).collect() }
}

pub fn mul<R: Ring>(r: &R, x: &Mat<R::E>, y: &Mat<R::E>) -> Mat<R::E> {
    let mut a = Vec::with_capacity(x.rows * y.cols);
    for i in 0..x.rows {
        for j in 0..y.cols {
            let mut s = r.zero();
            for k in 0..x.cols {
                if !r.is_zero(x.at(i, k)) && !r.is_zero(y.at(k, j)) {
                    s = r.add(&s, &r.mul(x.at(i, k), y.at(k, j)));
                }
            }
            a.push(s);
        }
    }
    Mat { rows: x.rows, cols: y.cols, a }
}

pub fn apply<R: Ring>(r: &R, x: &Mat<R::E>, v: &[R::E]) -> Vec<R::E> {
    mul(r, x, &Mat { rows: v.len(), cols: 1, a: v.to_vec() }).a
}

/// $x - c\,I$
pub fn shifted<R: Ring>(r: &R, x: &Mat<R::E>, c: &R::E) -> Mat<R::E> {
    let mut out = x.clone();
    for i in 0..x.rows {
        out.a[i * x.cols + i] = r.sub(x.at(i, i), c);
    }
    out
}

/// 簡約された階段形と、主成分の列
pub fn rref<F: Field>(f: &F, m: &Mat<F::E>) -> (Mat<F::E>, Vec<usize>) {
    let mut m = m.clone();
    let (rows, cols) = (m.rows, m.cols);
    let mut pivots = Vec::new();
    for c in 0..cols {
        let r = pivots.len();
        if r == rows {
            break;
        }
        let Some(p) = (r..rows).find(|&i| !f.is_zero(m.at(i, c))) else { continue };
        for j in 0..cols {
            m.a.swap(p * cols + j, r * cols + j);
        }
        let inv = f.inv(m.at(r, c));
        for j in c..cols {
            m.a[r * cols + j] = f.mul(m.at(r, j), &inv);
        }
        for i in (0..rows).filter(|&i| i != r) {
            let k = m.at(i, c).clone();
            if f.is_zero(&k) {
                continue;
            }
            for j in c..cols {
                m.a[i * cols + j] = f.sub(m.at(i, j), &f.mul(&k, m.at(r, j)));
            }
        }
        pivots.push(c);
    }
    (m, pivots)
}

/// 核の基底（自由変数の 1 つを 1、ほかの自由変数を 0 にした解）
pub fn kernel<F: Field>(f: &F, m: &Mat<F::E>) -> Vec<Vec<F::E>> {
    let (r, piv) = rref(f, m);
    (0..m.cols)
        .filter(|c| !piv.contains(c))
        .map(|free| {
            let mut v = vec![f.zero(); m.cols];
            v[free] = f.one();
            for (i, &p) in piv.iter().enumerate() {
                v[p] = f.neg(r.at(i, free));
            }
            v
        })
        .collect()
}

pub fn rank<F: Field>(f: &F, m: &Mat<F::E>) -> usize {
    rref(f, m).1.len()
}

/// 逆行列（無ければ None）
pub fn inverse<F: Field>(f: &F, m: &Mat<F::E>) -> Option<Mat<F::E>> {
    let n = m.rows;
    if n != m.cols {
        return None;
    }
    let mut a = Vec::with_capacity(2 * n * n);
    for i in 0..n {
        a.extend((0..n).map(|j| m.at(i, j).clone()));
        a.extend((0..n).map(|j| if i == j { f.one() } else { f.zero() }));
    }
    let (r, piv) = rref(f, &Mat { rows: n, cols: 2 * n, a });
    (piv.len() == n && piv.iter().all(|&c| c < n)).then(|| Mat { rows: n, cols: n, a: (0..n * n).map(|k| r.at(k / n, n + k % n).clone()).collect() })
}

/// 固有多項式 $\det(tI-A)$ の係数（低い次数から）。割り算をしない（バーコウィッツの方法）ので、成分が多項式でも、標数が小さい体でも同じ手順
pub fn charpoly<R: Ring>(r: &R, a: &Mat<R::E>) -> Vec<R::E> {
    // c は高い次数から
    let mut c = vec![r.one()];
    for k in 0..a.rows {
        let mut q = vec![r.one(), r.neg(a.at(k, k))];
        // −R M^j S（R は k 行目、S は k 列目、M は左上の k 次）
        let mut s: Vec<R::E> = (0..k).map(|i| a.at(i, k).clone()).collect();
        for _ in 0..k {
            q.push(r.neg(&(0..k).fold(r.zero(), |t, i| r.add(&t, &r.mul(a.at(k, i), &s[i])))));
            s = (0..k).map(|i| (0..k).fold(r.zero(), |t, l| r.add(&t, &r.mul(a.at(i, l), &s[l])))).collect();
        }
        c = (0..k + 2).map(|i| (0..=i.min(k)).fold(r.zero(), |t, j| r.add(&t, &r.mul(&q[i - j], &c[j])))).collect();
    }
    c.reverse();
    c
}

/// ベクトル v の最小多項式（$p(A)v=0$ となるモニックで次数の一番低い p。係数は低い次数から）。$v=0$ なら 1
pub fn vector_minpoly<F: Field>(f: &F, a: &Mat<F::E>, v: &[F::E]) -> Vec<F::E> {
    let mut seq = vec![v.to_vec()];
    loop {
        // 前までは独立なので、初めて従属になったときの核は 1 次元で、最後の成分が 1
        if let Some(rel) = kernel(f, &Mat::of_cols(&seq)).into_iter().next() {
            return rel;
        }
        seq.push(apply(f, a, &seq[seq.len() - 1]));
    }
}

/// 最小多項式（座標のベクトルの最小多項式の最小公倍数）
pub fn minpoly<F: Field>(f: &F, a: &Mat<F::E>) -> Vec<F::E> {
    let n = a.rows;
    let mut m = vec![f.one()];
    let mut value = identity(f, n);
    for j in 0..n {
        // いまの m で e_j が消えるなら、新しい因数は出ない
        if (0..n).all(|i| f.is_zero(value.at(i, j))) {
            continue;
        }
        let e: Vec<F::E> = (0..n).map(|i| if i == j { f.one() } else { f.zero() }).collect();
        m = lcm(f, &m, &vector_minpoly(f, a, &e));
        value = at_matrix(f, &m, a);
    }
    m
}

/// 多項式（係数は低い次数から）に行列を入れた $p(A)$
pub fn at_matrix<R: Ring>(r: &R, p: &[R::E], a: &Mat<R::E>) -> Mat<R::E> {
    let n = a.rows;
    let mut out = Mat { rows: n, cols: n, a: vec![r.zero(); n * n] };
    for c in p.iter().rev() {
        out = mul(r, &out, a);
        for i in 0..n {
            out.a[i * n + i] = r.add(out.at(i, i), c);
        }
    }
    out
}
