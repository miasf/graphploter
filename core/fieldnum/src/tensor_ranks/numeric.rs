//! 小数の計算。成分は複素数の組（実数なら虚部 0。実数の入力からは、いつも実数だけが出る）。
//!
//! ここの結果は全部近似。階数の証明には使わない: 探した分解は [`Found`] に残差と回数を添え、上界の候補としてだけ出す

use super::{columns_of, index, unfolding, Simple};
use crate::canonical::Mat;
use crate::decompose::{self, low_rank, Scalar, Svd, C};
use crate::matrices::Z;

pub fn norm(a: &[C]) -> f64 {
    let top = a.iter().map(|z| z.0.hypot(z.1)).fold(0.0, f64::max);
    if top == 0.0 || !top.is_finite() { top } else { a.iter().map(|z| (z.0 / top).powi(2) + (z.1 / top).powi(2)).sum::<f64>().sqrt() * top }
}

pub fn distance(a: &[C], b: &[C]) -> f64 {
    norm(&a.iter().zip(b).map(|(x, y)| x.sub(y)).collect::<Vec<_>>())
}

/// 軸 `axis` に行列 `m`（新しい長さ × もとの長さ）を掛ける
pub fn along(shape: &[usize], items: &[C], axis: usize, m: &Mat<C>) -> (Vec<usize>, Vec<C>) {
    let mut to = shape.to_vec();
    to[axis] = m.rows;
    let after: usize = shape[axis + 1..].iter().product();
    let before: usize = shape[..axis].iter().product();
    let n = shape[axis];
    let mut out = vec![C::zero(); before * m.rows * after];
    for b in 0..before {
        for i in 0..m.rows {
            for j in 0..n {
                let c = m.at(i, j);
                for a in 0..after {
                    let k = (b * m.rows + i) * after + a;
                    out[k] = out[k].add(&c.mul(&items[(b * n + j) * after + a]));
                }
            }
        }
    }
    (to, out)
}

/// 共役転置
fn star(m: &Mat<C>) -> Mat<C> {
    Mat::new(m.cols, m.rows, (0..m.cols).flat_map(|j| (0..m.rows).map(move |i| (i, j))).map(|(i, j)| m.at(i, j).conj()).collect())
}

/// 展開ごとの特異値分解
pub fn singular(shape: &[usize], items: &[C]) -> Option<Vec<Svd>> {
    (0..shape.len()).map(|k| { let u = unfolding(shape, items, k); decompose::svd(u.rows, u.cols, &u.a) }).collect()
}

/// 左の特異ベクトルの始めの `k` 本
fn leading(n: usize, s: &Svd, k: usize) -> Mat<C> {
    Mat::new(n, k, (0..n).flat_map(|i| (0..k).map(move |j| (i, j))).map(|(i, j)| s.u[i * n + j]).collect())
}

/// 直交する因子と芯のテンソル $T=G\times_1U_1\times_2U_2\cdots$
#[derive(Debug, Clone)]
pub struct Tucker {
    pub factors: Vec<Mat<C>>,
    pub shape: Vec<usize>,
    pub core: Vec<C>,
    /// もとのテンソルとの差の長さ
    pub residual: f64,
    /// 交代の更新の回数（0 なら HOSVD のまま）
    pub rounds: usize,
}

impl Tucker {
    fn of(shape: &[usize], items: &[C], factors: Vec<Mat<C>>, rounds: usize) -> Tucker {
        let (mut at, mut core) = (shape.to_vec(), items.to_vec());
        for (k, u) in factors.iter().enumerate() {
            (at, core) = along(&at, &core, k, &star(u));
        }
        let mut t = Tucker { factors, shape: at, core, residual: 0.0, rounds };
        t.residual = distance(items, &t.back());
        t
    }

    /// 掛け戻したテンソル
    pub fn back(&self) -> Vec<C> {
        let (mut at, mut x) = (self.shape.clone(), self.core.clone());
        for (k, u) in self.factors.iter().enumerate() {
            (at, x) = along(&at, &x, k, u);
        }
        x
    }
}

/// HOSVD: 軸 k の因子は、展開 $T_{(k)}$ の左の特異ベクトルの始めの `ranks[k]` 本
pub fn hosvd(shape: &[usize], items: &[C], ranks: &[usize]) -> Option<Tucker> {
    let s = singular(shape, items)?;
    let factors = s.iter().zip(shape).zip(ranks).map(|((s, n), r)| leading(*n, s, (*r).min(*n))).collect();
    Some(Tucker::of(shape, items, factors, 0))
}

/// 展開の階数が `ranks` 以下のテンソルのうち近いもの。HOSVD と、決まった乱数の `starts` 個の出発点から、1 軸ずつ取り直す
/// （1 回ごとに残差は増えないが、出発点によっては、いちばん近くない所で止まる。例: $e_1e_1e_2+e_1e_2e_1+e_2e_1e_1$ の HOSVD は残差 $\sqrt2$ で
/// 止まり、本当は $\sqrt{5/3}$ まで近づける）。真の距離は [`distance_bound`] 以上
pub fn nearer(shape: &[usize], items: &[C], ranks: &[usize], starts: usize, rounds: usize) -> Option<Tucker> {
    let first = hosvd(shape, items, ranks)?;
    let whole = norm(items);
    let low = distance_bound(&singular(shape, items)?, ranks);
    let mut best = settle(shape, items, ranks, first, rounds)?;
    for start in 0..starts {
        if best.residual - low <= 1e-12 * whole {
            break;
        }
        let factors = shape.iter().zip(ranks).enumerate().map(|(k, (n, r))| {
            let r = (*r).min(*n);
            let a: Vec<C> = (0..n * r).map(|i| C(2.0 * crate::rng::unit(start as u64 + 101, k as u64, i as i64, 0, 0) - 1.0, 0.0)).collect();
            Some(leading(*n, &decompose::svd(*n, r, &a)?, r))
        });
        let next = settle(shape, items, ranks, Tucker::of(shape, items, factors.collect::<Option<Vec<_>>>()?, 0), rounds)?;
        if next.residual < best.residual {
            best = next;
        }
    }
    Some(best)
}

/// `best` から始めて、残差が減らなくなるまで 1 軸ずつ取り直す
fn settle(shape: &[usize], items: &[C], ranks: &[usize], mut best: Tucker, rounds: usize) -> Option<Tucker> {
    let mut factors = best.factors.clone();
    for n in 1..=rounds {
        for k in 0..shape.len() {
            let (mut at, mut x) = (shape.to_vec(), items.to_vec());
            for (j, u) in factors.iter().enumerate().filter(|(j, _)| *j != k) {
                (at, x) = along(&at, &x, j, &star(u));
            }
            let u = unfolding(&at, &x, k);
            let s = decompose::svd(u.rows, u.cols, &u.a)?;
            factors[k] = leading(shape[k], &s, ranks[k].min(shape[k]));
        }
        let next = Tucker::of(shape, items, factors.clone(), n);
        let gain = best.residual - next.residual;
        if next.residual < best.residual {
            best = next;
        }
        if gain <= 1e-13 * norm(items) {
            break;
        }
    }
    Some(best)
}

/// 展開の階数が `ranks` 以下のどのテンソルとも、これ以上は離れている: 軸ごとに、捨てた特異値の 2 乗の和の平方根の、いちばん大きいもの
pub fn distance_bound(singular: &[Svd], ranks: &[usize]) -> f64 {
    singular.iter().zip(ranks).map(|(s, r)| s.s.iter().skip(*r).map(|x| x * x).sum::<f64>().sqrt()).fold(0.0, f64::max)
}

/// ほとんど等しい特異値の塊の大きさ（大きい順。0 の塊は入れない）
pub fn clusters(s: &[f64], tol: f64) -> Vec<usize> {
    let top = s.first().copied().unwrap_or(0.0);
    let mut out: Vec<usize> = Vec::new();
    let mut last = f64::INFINITY;
    for x in s.iter().filter(|x| **x > tol * top && top > 0.0) {
        match out.last_mut() {
            Some(n) if last - x <= tol * top => *n += 1,
            _ => out.push(1),
        }
        last = *x;
    }
    out
}

/// 数値で探した CP 分解（上界の候補）
#[derive(Debug, Clone)]
pub struct Found {
    pub terms: Vec<Simple<C>>,
    /// 残差 $\lVert T-\sum\cdots\rVert$ を $\lVert T\rVert$ で割ったもの
    pub relative: f64,
    /// 使った出発点までの、更新の回数の合計
    pub rounds: usize,
    pub starts: usize,
    /// いちばん長い項の長さを $\lVert T\rVert$ で割ったもの（大きければ、低い階数で近づいているだけの疑い）
    pub largest: f64,
}

/// 交互の最小二乗で `r` 項の分解を探す。決まった出発点から始めるので、同じ入力ならいつでも同じ答え
pub fn search(shape: &[usize], items: &[C], r: usize, starts: usize, rounds: usize) -> Option<Found> {
    let whole = norm(items);
    if whole == 0.0 || r == 0 || !whole.is_finite() {
        return None;
    }
    let complex = items.iter().any(|z| z.1 != 0.0);
    let d = shape.len();
    let unfolded: Vec<Mat<C>> = (0..d).map(|k| unfolding(shape, items, k)).collect();
    let columns: Vec<Vec<Vec<usize>>> = (0..d).map(|k| columns_of(shape, k)).collect();
    let mut best: Option<Found> = None;
    let mut spent = 0;
    for start in 0..starts {
        let draw = |k: usize, n: usize, part: u32| 2.0 * crate::rng::unit(start as u64 + 1, k as u64, n as i64, 0, part) - 1.0;
        let mut a: Vec<Mat<C>> = (0..d).map(|k| Mat::new(shape[k], r, (0..shape[k] * r).map(|n| C(draw(k, n, 0), if complex { draw(k, n, 1) } else { 0.0 })).collect())).collect();
        let mut last = f64::INFINITY;
        for round in 0..rounds {
            spent += 1;
            for k in 0..d {
                // V = ⊙ A_jᵀ conj(A_j)、X = T_(k) conj(W)
                let mut v = vec![C::one(); r * r];
                for (_, m) in a.iter().enumerate().filter(|(j, _)| *j != k) {
                    for p in 0..r {
                        for q in 0..r {
                            let s = (0..m.rows).fold(C::zero(), |s, i| s.add(&m.at(i, p).mul(&m.at(i, q).conj())));
                            v[p * r + q] = v[p * r + q].mul(&s);
                        }
                    }
                }
                let size = (0..r).map(|p| v[p * r + p].0).fold(0.0, f64::max);
                (0..r).for_each(|p| v[p * r + p].0 += 1e-15 * size);
                let others: Vec<usize> = (0..d).filter(|j| *j != k).collect();
                let u = &unfolded[k];
                let mut x = vec![C::zero(); u.rows * r];
                for (c, at) in columns[k].iter().enumerate() {
                    for p in 0..r {
                        let w = others.iter().zip(at).fold(C::one(), |w, (j, i)| w.mul(&a[*j].at(i - 1, p).conj()));
                        (0..u.rows).for_each(|i| x[i * r + p] = x[i * r + p].add(&u.at(i, c).mul(&w)));
                    }
                }
                let Some(new) = right_solve(r, &v, &x) else { break };
                a[k] = Mat::new(shape[k], r, new);
                // 長さは最後の軸に集める
                if k + 1 < d {
                    for p in 0..r {
                        let len = norm(&(0..shape[k]).map(|i| *a[k].at(i, p)).collect::<Vec<_>>());
                        if len > 0.0 {
                            (0..shape[k]).for_each(|i| { let z = &mut a[k].a[i * r + p]; *z = C(z.0 / len, z.1 / len) });
                        }
                    }
                }
            }
            if round % 10 == 9 || round + 1 == rounds {
                let left = distance(items, &sum(shape, &terms_of(&a, r))) / whole;
                if left < 1e-13 || (last - left).abs() < 1e-12 * left {
                    break;
                }
                last = left;
            }
        }
        let terms = terms_of(&a, r);
        let relative = distance(items, &sum(shape, &terms)) / whole;
        let largest = terms.iter().map(|t| t.iter().map(|v| norm(v)).product::<f64>()).fold(0.0, f64::max) / whole;
        if relative.is_finite() && best.as_ref().is_none_or(|b| relative < b.relative) {
            best = Some(Found { terms, relative, rounds: spent, starts: start + 1, largest });
        }
        if best.as_ref().is_some_and(|b| b.relative < 1e-12) {
            break;
        }
    }
    best
}

fn terms_of(a: &[Mat<C>], r: usize) -> Vec<Simple<C>> {
    (0..r).map(|p| a.iter().map(|m| (0..m.rows).map(|i| *m.at(i, p)).collect()).collect()).collect()
}

pub fn sum(shape: &[usize], terms: &[Simple<C>]) -> Vec<C> {
    (0..shape.iter().product())
        .map(|n| {
            let at = index(shape, n);
            terms.iter().fold(C::zero(), |s, t| s.add(&t.iter().zip(&at).fold(C::one(), |p, (v, i)| p.mul(&v[*i]))))
        })
        .collect()
}

/// $XV^{-1}$（V は $r\times r$、X は行が何本でもよい）
fn right_solve(r: usize, v: &[C], x: &[C]) -> Option<Vec<C>> {
    // 列の向きにそろえて、軸を選びながら掃き出す: Vᵀ Yᵀ = Xᵀ
    let rows = x.len() / r;
    let mut m: Vec<Vec<C>> = (0..r).map(|p| (0..r).map(|q| v[q * r + p]).chain((0..rows).map(|i| x[i * r + p])).collect()).collect();
    for c in 0..r {
        let p = (c..r).max_by(|a, b| m[*a][c].0.hypot(m[*a][c].1).total_cmp(&m[*b][c].0.hypot(m[*b][c].1)))?;
        m.swap(c, p);
        let z = m[c][c];
        let size = z.0 * z.0 + z.1 * z.1;
        if size <= 0.0 || !size.is_finite() {
            return None;
        }
        let inv = C(z.0 / size, -z.1 / size);
        m[c].iter_mut().for_each(|e| *e = e.mul(&inv));
        for i in (0..r).filter(|i| *i != c) {
            let k = m[i][c];
            if k.0 != 0.0 || k.1 != 0.0 {
                let row = m[c].clone();
                m[i].iter_mut().zip(&row).for_each(|(e, y)| *e = e.sub(&k.mul(y)));
            }
        }
    }
    Some((0..rows).flat_map(|i| (0..r).map(move |p| (i, p))).map(|(i, p)| m[p][r + i]).collect())
}

/// TT 分解の部品 1 つ: 形 $r_{k-1}\times n_k\times r_k$、行優先
#[derive(Debug, Clone)]
pub struct Carriage {
    pub shape: [usize; 3],
    pub items: Vec<C>,
}

/// 左から順の特異値分解（`ranks` は内部の次元 $r_1,\dots,r_{d-1}$。もとの厳密な階数を渡せば、掛け戻すと元に戻る）
pub fn train(shape: &[usize], items: &[C], ranks: &[usize]) -> Option<Vec<Carriage>> {
    let mut out = Vec::new();
    let mut rest = items.to_vec();
    let mut left = 1;
    for (k, n) in shape.iter().enumerate() {
        if k + 1 == shape.len() {
            out.push(Carriage { shape: [left, *n, 1], items: rest.clone() });
            break;
        }
        let (m, cols) = (left * n, rest.len() / (left * n));
        let s = decompose::svd(m, cols, &rest)?;
        let r = ranks[k].min(s.s.len());
        out.push(Carriage { shape: [left, *n, r], items: leading(m, &s, r).a });
        rest = (0..r).flat_map(|p| (0..cols).map(move |j| (p, j))).map(|(p, j)| { let z = s.v[j * cols + p].conj(); C(z.0 * s.s[p], z.1 * s.s[p]) }).collect();
        left = r;
    }
    Some(out)
}

/// TT の部品を掛け戻す
pub fn joined(train: &[Carriage]) -> Vec<C> {
    let mut out = vec![C::one()];
    let mut left = 1;
    for c in train {
        let [r, n, s] = c.shape;
        debug_assert_eq!(r, left);
        let rows = out.len() / r;
        let mut next = vec![C::zero(); rows * n * s];
        for i in 0..rows {
            for p in 0..r {
                let z = out[i * r + p];
                for j in 0..n * s {
                    next[i * n * s + j] = next[i * n * s + j].add(&z.mul(&c.items[p * n * s + j]));
                }
            }
        }
        out = next;
        left = s;
    }
    out
}

/// 軸が 2 本（行列）の、いちばん近い階数 `k` の行列（エッカルト・ヤングの定理。こちらは本当にいちばん近い）
pub fn nearest_matrix(shape: [usize; 2], items: &[C], k: usize) -> Option<(Vec<C>, f64)> {
    let s = decompose::svd(shape[0], shape[1], items)?;
    let near = low_rank(shape[0], shape[1], &s, k);
    let left = s.s.iter().skip(k).map(|x| x * x).sum::<f64>().sqrt();
    Some((near, left))
}

/// 小数の並び（実部・虚部）から
pub fn numbers(a: &[Z]) -> Vec<C> {
    a.iter().map(|z| C(z.0, z.1)).collect()
}
