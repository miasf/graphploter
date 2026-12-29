//! 対称テンソルと斉次多項式、交代テンソルとプリュッカー関係式。
//!
//! - 対称テンソル（番号を入れ替えても成分が同じ）$T$ と斉次多項式 $f(x)=\sum t_{i_1\dots i_d}x_{i_1}\cdots x_{i_d}$ は 1 対 1。
//!   $x^\alpha$ の係数は、成分の多項係数倍（$2\times2\times2$ なら $t_{111}x^3+3t_{112}x^2y+3t_{122}xy^2+t_{222}y^3$）
//! - 軸が 2 本の交代テンソル $P=(p_{ij})$ が $u\otimes v-v\otimes u$ と書けることは、全部の 4 つの番号で
//!   $p_{ij}p_{kl}-p_{ik}p_{jl}+p_{il}p_{jk}=0$ と同じ（$\mathrm{Gr}(2,n)$ のプリュッカー関係式）

use std::collections::BTreeMap;

use super::{flat, index, Number};
use crate::canonical::Ring;

/// 軸を入れ替えて違う最初の成分 2 つ（0 始まりの添字）。`odd` なら、符号が変わるかを見る
fn uneven<R: Ring>(f: &R, shape: &[usize], items: &[R::E], odd: bool) -> Option<[Vec<usize>; 2]> {
    // 隣の軸の入れ替えで、全部の並べ替えが作れる
    (0..shape.len().saturating_sub(1)).find_map(|k| {
        (0..items.len()).find_map(|n| {
            let at = index(shape, n);
            let mut other = at.clone();
            other.swap(k, k + 1);
            let y = &items[flat(shape, &other)];
            let y = if odd { f.neg(y) } else { y.clone() };
            (!f.is_zero(&f.sub(&items[n], &y))).then_some([at, other])
        })
    })
}

/// どの軸の長さも同じか
pub fn cubical(shape: &[usize]) -> bool {
    shape.windows(2).all(|w| w[0] == w[1])
}

/// 対称か。違えば、合わない成分 2 つ。軸の長さが違えば `Err(None)`
pub fn symmetric<R: Ring>(f: &R, shape: &[usize], items: &[R::E]) -> Result<(), Option<[Vec<usize>; 2]>> {
    if !cubical(shape) {
        return Err(None);
    }
    uneven(f, shape, items, false).map_or(Ok(()), |x| Err(Some(x)))
}

/// 交代か
pub fn alternating<R: Ring>(f: &R, shape: &[usize], items: &[R::E]) -> Result<(), Option<[Vec<usize>; 2]>> {
    if !cubical(shape) {
        return Err(None);
    }
    uneven(f, shape, items, true).map_or(Ok(()), |x| Err(Some(x)))
}

/// 斉次多項式: 指数の並び（変数の順）→ 係数。0 の項は入れない
pub type Form<E> = BTreeMap<Vec<usize>, E>;

/// テンソルを、どの軸にも同じ $x$ を入れて斉次多項式に（対称でなくてもよい）
pub fn polynomial<R: Ring>(f: &R, shape: &[usize], items: &[R::E]) -> Form<R::E> {
    let mut out: Form<R::E> = BTreeMap::new();
    for (n, c) in items.iter().enumerate() {
        let mut e = vec![0; shape.first().copied().unwrap_or(0)];
        index(shape, n).iter().for_each(|i| e[*i] += 1);
        let old = out.remove(&e).unwrap_or_else(|| f.zero());
        out.insert(e, f.add(&old, c));
    }
    out.retain(|_, c| !f.is_zero(c));
    out
}

/// 斉次多項式の対称テンソル（`n` 変数・`d` 次）。次数の違う項があれば None
pub fn tensor<F: Number>(f: &F, n: usize, d: usize, p: &Form<F::E>) -> Option<Vec<F::E>> {
    if p.keys().any(|e| e.len() != n || e.iter().sum::<usize>() != d) {
        return None;
    }
    let shape = vec![n; d];
    let ways = |e: &[usize]| {
        // 多項係数 d!/(e_1!…e_n!) を、割り切れる順に
        let (mut out, mut used) = (1i64, 0i64);
        for k in e {
            for j in 1..=*k as i64 {
                used += 1;
                out = out * used / j;
            }
        }
        out
    };
    Some(
        (0..n.pow(d as u32))
            .map(|k| {
                let mut e = vec![0; n];
                index(&shape, k).iter().for_each(|i| e[*i] += 1);
                p.get(&e).map_or_else(|| f.zero(), |c| f.mul(c, &f.inv(&f.int(ways(&e)))))
            })
            .collect(),
    )
}

/// 3 次形式 $\alpha x^3+\beta x^2y+\gamma xy^2+\delta y^3$ の判別式 $\beta^2\gamma^2-4\alpha\gamma^3-4\beta^3\delta-27\alpha^2\delta^2+18\alpha\beta\gamma\delta$。
/// 対称な $2\times2\times2$ では $-27\operatorname{Det}(T)$
pub fn cubic_discriminant<F: Number>(f: &F, p: &Form<F::E>) -> F::E {
    let c = |i: usize| p.get(&vec![3 - i, i]).cloned().unwrap_or_else(|| f.zero());
    let v = [c(0), c(1), c(2), c(3)];
    [(1, [1, 1, 2, 2]), (-4, [0, 2, 2, 2]), (-4, [1, 1, 1, 3]), (-27, [0, 0, 3, 3]), (18, [0, 1, 2, 3])]
        .iter()
        .fold(f.zero(), |s, (k, at)| f.add(&s, &at.iter().fold(f.int(*k), |m, i| f.mul(&m, &v[*i]))))
}

/// 交代な行列 $P$（$n\times n$、行の順）のプリュッカー関係式で、0 でないもの: 4 つの番号（0 始まり）と左辺の値
pub fn pluecker<R: Ring>(f: &R, n: usize, p: &[R::E]) -> Option<([usize; 4], R::E)> {
    let at = |i: usize, j: usize| &p[i * n + j];
    for i in 0..n {
        for j in i + 1..n {
            for k in j + 1..n {
                for l in k + 1..n {
                    let v = f.add(&f.sub(&f.mul(at(i, j), at(k, l)), &f.mul(at(i, k), at(j, l))), &f.mul(at(i, l), at(j, k)));
                    if !f.is_zero(&v) {
                        return Some(([i, j, k, l], v));
                    }
                }
            }
        }
    }
    None
}

/// プリュッカー関係式を満たす交代な行列を $u\otimes v-v\otimes u$ に（0 なら None）
pub fn plane<F: Number>(f: &F, n: usize, p: &[F::E]) -> Option<(Vec<F::E>, Vec<F::E>)> {
    let k = p.iter().position(|x| !f.is_zero(x))?;
    let (i, j) = (k / n, k % n);
    // P = (P の i 行 ⊗ P の j 行 の交代) / p_ij、ただし符号: p_i ∧ p_j = p_ij P
    let row = |r: usize| p[r * n..(r + 1) * n].to_vec();
    let inv = f.inv(&p[k]);
    Some((row(i).iter().map(|x| f.mul(x, &inv)).collect(), row(j)))
}
