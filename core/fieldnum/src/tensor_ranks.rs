//! テンソルの階数と分解の計算の芯。テンソルは「形 `&[usize]` と、行優先（後ろの添字がいちばん速く動く）に並べた成分」で受ける。
//!
//! | ファイル | 中身 |
//! |---|---|
//! | ここ | 展開（軸ごとに広げた行列）・展開の階数・同じ階数の小さなテンソルへの切り詰め・CP 階数の上下の界 |
//! | [`pencil`] | 2 枚の行列の束 $sA+B$ の不変因子と、$2\times m\times n$ の CP 階数（ヤ・ヤの定理） |
//! | [`two`] | $2\times2\times2$: $\det(uA+vB)$・超行列式・階数 2 の分解・階数 2 で近づく列 |
//! | [`symmetric`] | 対称テンソルと斉次多項式、交代テンソルとプリュッカー関係式 |
//! | [`numeric`] | 小数の計算: 特異値・HOSVD・低い階数の近似・CP 分解の探索・TT 分解 |
//!
//! 階数（いろいろな種類がある）・軸の数・軸の長さは別のもの。関数の名前でも混ぜない: `shape.len()` が軸の数、
//! [`multilinear`] が展開の階数の並び、[`Bounds`] が CP 階数の界。
//! 0 の判定がちょうどの体だけを入れる（小数は [`numeric`]）。

use crate::canonical::{self as canon, Field, Mat, Ring};

pub mod numeric;
pub mod pencil;
pub mod symmetric;
#[cfg(test)]
mod tests;
pub mod two;

/// 符号・平方根・小数の値の分かる体（実数か複素数の部分体）
pub trait Number: Field {
    /// 実数なら符号（−1・0・1）、実数でなければ None
    fn sign(&self, a: &Self::E) -> Option<i32>;
    /// 平方根 1 つ（同じ書き方で表せるとき。負の数の平方根は、虚数単位を表せる体だけ）
    fn root(&self, a: &Self::E) -> Option<Self::E>;
    /// 小数の値（実部・虚部）
    fn approx(&self, a: &Self::E) -> (f64, f64);
    fn int(&self, n: i64) -> Self::E {
        let one = self.one();
        let mut out = self.zero();
        for bit in (0..64 - n.unsigned_abs().leading_zeros()).rev() {
            out = self.add(&out, &out);
            if n.unsigned_abs() >> bit & 1 == 1 {
                out = self.add(&out, &one);
            }
        }
        if n < 0 { self.neg(&out) } else { out }
    }
}

/// 成分の数。大きすぎて数えられなければ None
pub fn count(shape: &[usize]) -> Option<usize> {
    shape.iter().try_fold(1usize, |a, n| a.checked_mul(*n))
}

/// 平らな番号から添字（0 始まり）
pub fn index(shape: &[usize], mut flat: usize) -> Vec<usize> {
    let mut out = vec![0; shape.len()];
    for (k, n) in shape.iter().enumerate().rev() {
        out[k] = flat % n;
        flat /= n;
    }
    out
}

/// 添字（0 始まり）から平らな番号
pub fn flat(shape: &[usize], at: &[usize]) -> usize {
    shape.iter().zip(at).fold(0, |a, (n, i)| a * n + i)
}

/// 行に軸 `rows`・列に軸 `cols` を並べた行列（どちらも、書いた順の行優先）。`rows` と `cols` を合わせると全部の軸
pub fn matricize<E: Clone>(shape: &[usize], items: &[E], rows: &[usize], cols: &[usize]) -> Mat<E> {
    let part = |axes: &[usize]| axes.iter().map(|k| shape[*k]).collect::<Vec<_>>();
    let (rs, cs) = (part(rows), part(cols));
    let (m, n) = (rs.iter().product(), cs.iter().product());
    let mut a = Vec::with_capacity(items.len());
    let mut at = vec![0; shape.len()];
    for i in 0..m {
        index(&rs, i).iter().zip(rows).for_each(|(v, k)| at[*k] = *v);
        for j in 0..n {
            index(&cs, j).iter().zip(cols).for_each(|(v, k)| at[*k] = *v);
            a.push(items[flat(shape, &at)].clone());
        }
    }
    Mat::new(m, n, a)
}

/// 軸 `axis`（0 始まり）の展開: 行がその軸、列は残りの軸を元の順に並べた行優先
pub fn unfolding<E: Clone>(shape: &[usize], items: &[E], axis: usize) -> Mat<E> {
    let rest: Vec<usize> = (0..shape.len()).filter(|k| *k != axis).collect();
    matricize(shape, items, &[axis], &rest)
}

/// 展開の列の添字の並び（1 始まり。T_(1) なら (j, k) の順）
pub fn columns_of(shape: &[usize], axis: usize) -> Vec<Vec<usize>> {
    let rest: Vec<usize> = shape.iter().enumerate().filter(|(k, _)| *k != axis).map(|x| *x.1).collect();
    (0..rest.iter().product()).map(|j| index(&rest, j).iter().map(|i| i + 1).collect()).collect()
}

/// 展開の階数の並び $(r_1,\dots,r_d)$（多重線形階数）
pub fn multilinear<F: Field>(f: &F, shape: &[usize], items: &[F::E]) -> Vec<usize> {
    (0..shape.len()).map(|k| canon::rank(f, &unfolding(shape, items, k))).collect()
}

/// 軸を左の `k` 本と残りに分けた行列の階数（TT 分解の内部の次元。$k=1,\dots,d-1$）
pub fn train_ranks<F: Field>(f: &F, shape: &[usize], items: &[F::E]) -> Vec<usize> {
    let axes: Vec<usize> = (0..shape.len()).collect();
    (1..shape.len()).map(|k| canon::rank(f, &matricize(shape, items, &axes[..k], &axes[k..]))).collect()
}

/// 軸を 2 組に分けた展開の階数のうち、いちばん大きいもの。階数 1 の項は、どの分け方でも階数 1 の行列になるので、CP 階数の下界
pub fn split_bound<F: Field>(f: &F, shape: &[usize], items: &[F::E]) -> (usize, Vec<usize>) {
    let d = shape.len();
    let mut best = (0, Vec::new());
    // 0 番の軸を含む組だけ見れば、全部の分け方
    for mask in 0..1u64 << d.saturating_sub(1).min(62) {
        let (a, b): (Vec<usize>, Vec<usize>) = (0..d).partition(|k| *k == 0 || mask >> (k - 1) & 1 == 1);
        if d > 1 && b.is_empty() || f.stopped() {
            continue;
        }
        let r = canon::rank(f, &matricize(shape, items, &a, &b));
        // 同じ階数なら、行の軸が 1 本の分け方を残す
        if r > best.0 || r == best.0 && a.len() == 1 && best.1.len() != 1 {
            best = (r, a);
        }
    }
    best
}

/// 軸 `axis`（長さ m ≥ 3）のベクトル $e_i$ との $\wedge$ を取った行列の階数と、そこから出る下界。
///
/// $T=\sum_i e_i\otimes M_i$ から、$e_j\otimes y\mapsto\sum_i(e_i\wedge e_j)\otimes M_iy$ の行列を作る。階数 1 の項 $a\otimes b\otimes c$ からは
/// $(a\wedge\cdot)\otimes(b\otimes c)$ が出て、階数は $a\wedge\cdot$ の階数の m − 1。だから、項の数は（この行列の階数）/(m − 1) 以上。
/// 行列の階数は極限で増えないので、境界階数の下界でもある
pub fn wedge_bound<F: Field>(f: &F, shape: &[usize], items: &[F::E], axis: usize) -> Option<(usize, usize)> {
    let m = shape[axis];
    let long: Vec<usize> = (0..shape.len()).filter(|k| *k != axis && shape[*k] > 1).collect();
    let [p, q] = long[..] else { return None };
    if m < 3 {
        return None;
    }
    let rest: Vec<usize> = (0..shape.len()).filter(|k| *k != axis).collect();
    let slices = matricize(shape, items, &[axis], &rest);
    let (b, c) = (shape[p], shape[q]);
    let pairs: Vec<(usize, usize)> = (0..m).flat_map(|i| (i + 1..m).map(move |j| (i, j))).collect();
    let mut a = vec![f.zero(); pairs.len() * b * m * c];
    for (k, (i, j)) in pairs.iter().enumerate() {
        for y in 0..b {
            for z in 0..c {
                // e_i∧e_j の成分: 列 j から +M_i、列 i から −M_j
                let row = (k * b + y) * m * c;
                a[row + j * c + z] = slices.at(*i, y * c + z).clone();
                a[row + i * c + z] = f.neg(slices.at(*j, y * c + z));
            }
        }
    }
    let r = canon::rank(f, &Mat::new(pairs.len() * b, m * c, a));
    Some((r, r.div_ceil(m - 1)))
}

/// 切り詰めたテンソル: 軸ごとに 1 次独立な断面だけを残したもの。もとへは軸ごとの行列 `back[k]`（もとの長さ × 残した長さ）で戻る。
/// 戻す行列は単射なので、CP 階数も境界階数も変わらない
#[derive(Debug, Clone)]
pub struct Core<E> {
    pub shape: Vec<usize>,
    pub items: Vec<E>,
    /// 残した番号（0 始まり）
    pub kept: Vec<Vec<usize>>,
    pub back: Vec<Mat<E>>,
}

pub fn compress<F: Field>(f: &F, shape: &[usize], items: &[F::E]) -> Core<F::E> {
    let mut kept = Vec::new();
    let mut back = Vec::new();
    for k in 0..shape.len() {
        let u = unfolding(shape, items, k);
        // 転置の段の形: 軸になった列が、残す行の番号。段の形の成分が、ほかの行を書く係数
        let t = Mat::new(u.cols, u.rows, (0..u.cols).flat_map(|j| (0..u.rows).map(move |i| (i, j))).map(|(i, j)| u.at(i, j).clone()).collect());
        let (r, pivots) = canon::rref(f, &t);
        back.push(Mat::new(u.rows, pivots.len(), (0..u.rows).flat_map(|i| (0..pivots.len()).map(move |p| (p, i))).map(|(p, i)| r.at(p, i).clone()).collect()));
        kept.push(pivots);
    }
    let small: Vec<usize> = kept.iter().map(Vec::len).collect();
    let items = (0..small.iter().product()).map(|n| {
        let at: Vec<usize> = index(&small, n).iter().zip(&kept).map(|(i, k)| k[*i]).collect();
        items[flat(shape, &at)].clone()
    });
    Core { items: items.collect(), shape: small, kept, back }
}

/// 単純テンソルの和 1 項: 軸ごとのベクトル
pub type Simple<E> = Vec<Vec<E>>;

/// 項の和の成分
pub fn sum_of<R: Ring>(r: &R, shape: &[usize], terms: &[Simple<R::E>]) -> Vec<R::E> {
    (0..shape.iter().product())
        .map(|n| {
            let at = index(shape, n);
            terms.iter().fold(r.zero(), |s, t| r.add(&s, &t.iter().zip(&at).fold(r.one(), |p, (v, i)| r.mul(&p, &v[*i]))))
        })
        .collect()
}

/// 切り詰めたテンソルの項を、もとの形へ戻す
pub fn lifted<F: Field>(f: &F, core: &Core<F::E>, terms: &[Simple<F::E>]) -> Vec<Simple<F::E>> {
    terms.iter().map(|t| t.iter().zip(&core.back).map(|(v, b)| canon::apply(f, b, v)).collect()).collect()
}

/// 式の違う最初の成分（0 始まりの添字と、左右の値）
pub fn first_difference<R: Ring>(r: &R, shape: &[usize], a: &[R::E], b: &[R::E]) -> Option<(Vec<usize>, R::E, R::E)> {
    a.iter().zip(b).position(|(x, y)| !r.is_zero(&r.sub(x, y))).map(|k| (index(shape, k), a[k].clone(), b[k].clone()))
}

/// 行列（軸 2 本）まで断面に切って、断面を階数ちょうどの項に分けた和。切る軸の選び方のうち、項のいちばん少ないもの（どんな体でも作れる）
pub fn sliced<F: Field>(f: &F, shape: &[usize], items: &[F::E]) -> Vec<Simple<F::E>> {
    let long: Vec<usize> = (0..shape.len()).filter(|k| shape[*k] > 1).collect();
    if items.iter().all(|x| f.is_zero(x)) {
        return Vec::new();
    }
    let unit = |n: usize, i: usize| -> Vec<F::E> { (0..n).map(|j| if i == j { f.one() } else { f.zero() }).collect() };
    if long.len() <= 2 {
        // M = Σ (軸になった列) ⊗ (段の形の行)
        let (p, q) = (long.first().copied().unwrap_or(0), long.get(1).copied());
        let m = Mat::new(shape.get(p).copied().unwrap_or(1), q.map_or(1, |q| shape[q]), items.to_vec());
        let (r, pivots) = canon::rref(f, &m);
        return pivots
            .iter()
            .enumerate()
            .map(|(row, c)| {
                let axis = |k: usize| match k {
                    k if k == p => (0..m.rows).map(|i| m.at(i, *c).clone()).collect(),
                    k if Some(k) == q => (0..m.cols).map(|j| r.at(row, j).clone()).collect(),
                    _ => vec![f.one()],
                };
                (0..shape.len()).map(axis).collect()
            })
            .collect();
    }
    let along = |k: usize| -> Vec<Simple<F::E>> {
        let rest: Vec<usize> = (0..shape.len()).filter(|j| *j != k).collect();
        let part: Vec<usize> = rest.iter().map(|j| shape[*j]).collect();
        let m = matricize(shape, items, &[k], &rest);
        (0..m.rows)
            .flat_map(|i| {
                let mut terms = sliced(f, &part, &m.a[i * m.cols..(i + 1) * m.cols]);
                terms.iter_mut().for_each(|t| t.insert(k, unit(shape[k], i)));
                terms
            })
            .collect()
    };
    long.into_iter().map(along).min_by_key(Vec::len).unwrap_or_default()
}

/// CP 階数を考える体
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Over {
    Real,
    Complex,
}

/// CP 階数が決まった理由・界の理由
#[derive(Debug, Clone, PartialEq)]
pub enum Why {
    /// 0 のテンソル
    Zero,
    /// 展開の階数が全部 1
    Simple,
    /// 長さが 1 でない軸が 2 本以下（切り詰めた後）: 行列の階数
    Matrix,
    /// $2\times2\times2$ の超行列式の符号
    Hyperdeterminant(i32),
    /// $2\times2\times2$ で成分が複素数: 0 か、0 でないか
    HyperdeterminantComplex(bool),
    /// 2 枚の行列の束（切り詰めた形の m・n、ふつうの階数 r、重い不変因子の数 δ）
    Pencil { m: usize, n: usize, normal: usize, heavy: usize },
    /// 上の界が、書いてある分解（呼ぶ側がすべての成分で確かめたもの）の項の数
    Written,
    /// 上の界と下の界が一致した
    Squeezed,
    /// 一致しない
    Open,
}

/// CP 階数の界。`low == high` のときだけ「階数は r」
#[derive(Debug, Clone, PartialEq)]
pub struct Bounds {
    pub low: usize,
    pub high: usize,
    pub why: Why,
    /// 下界を出した展開の、行の軸（0 始まり）
    pub rows: Vec<usize>,
    /// 展開より良い下界を [`wedge_bound`] が出したなら、その軸（0 始まり）・行列の階数・割る数
    pub wedge: Option<(usize, usize, usize)>,
}

impl Bounds {
    pub fn exact(&self) -> Option<usize> {
        (self.low == self.high).then_some(self.low)
    }
}

/// 切り詰めたテンソルの、項の数の下界（境界階数の下界でもある）: 展開の階数と [`wedge_bound`] の大きいほう
pub fn low_bound<F: Field>(f: &F, core: &Core<F::E>) -> (usize, Vec<usize>, Option<(usize, usize, usize)>) {
    let (split, rows) = split_bound(f, &core.shape, &core.items);
    let best = (0..core.shape.len()).filter_map(|k| wedge_bound(f, &core.shape, &core.items, k).map(|(r, b)| (b, k, r))).max_by_key(|x| (x.0, std::cmp::Reverse(x.1)));
    match best {
        Some((b, k, r)) if b > split => (b, rows, Some((k, r, core.shape[k] - 1))),
        _ => (split, rows, None),
    }
}

/// CP 階数の界。`None` は、仕事を使い切ったか、実数の上の階数なのに成分に実数でないものがある
pub fn cp_bounds<F: Number>(f: &F, over: Over, shape: &[usize], items: &[F::E]) -> Option<Bounds> {
    let real = items.iter().all(|x| f.sign(x).is_some());
    if over == Over::Real && !real {
        return None;
    }
    let sure = |r: usize, why: Why, rows: Vec<usize>| Some(Bounds { low: r, high: r, why, rows, wedge: None });
    let core = compress(f, shape, items);
    if f.stopped() {
        return None;
    }
    if core.items.is_empty() {
        return sure(0, Why::Zero, Vec::new());
    }
    let long: Vec<usize> = (0..core.shape.len()).filter(|k| core.shape[*k] > 1).collect();
    match long.len() {
        0 => return sure(1, Why::Simple, Vec::new()),
        // 1 本だけ長いことはない（展開の行と列の階数は等しい）
        1 | 2 => return sure(core.shape[long[0]], Why::Matrix, vec![long[0]]),
        3 => {
            let sizes: Vec<usize> = long.iter().map(|k| core.shape[*k]).collect();
            if sizes == [2, 2, 2] {
                let d = two::hyperdeterminant(f, &core.items);
                return match (over, f.sign(&d)) {
                    (Over::Real, Some(s)) => sure(if s > 0 { 2 } else { 3 }, Why::Hyperdeterminant(s), Vec::new()),
                    (Over::Real, None) => None,
                    (Over::Complex, Some(s)) if real => sure(if s != 0 { 2 } else { 3 }, Why::Hyperdeterminant(s), Vec::new()),
                    _ => sure(if f.is_zero(&d) { 3 } else { 2 }, Why::HyperdeterminantComplex(f.is_zero(&d)), Vec::new()),
                };
            }
            if let Some(two) = sizes.iter().position(|n| *n == 2) {
                let rest: Vec<usize> = (0..3).filter(|k| *k != two).collect();
                let slices = matricize(&sizes, &core.items, &[two], &rest);
                let (m, n) = (sizes[rest[0]], sizes[rest[1]]);
                let part = |i: usize| Mat::new(m, n, slices.a[i * m * n..(i + 1) * m * n].to_vec());
                let p = pencil::invariants(f, &part(0), &part(1))?;
                let heavy = p.heavy(f, over)?;
                return sure(m + n - p.normal + heavy, Why::Pencil { m, n, normal: p.normal, heavy }, Vec::new());
            }
        }
        _ => {}
    }
    let (low, rows, wedge) = low_bound(f, &core);
    let high = sliced(f, &core.shape, &core.items).len();
    (!f.stopped()).then_some(Bounds { low, high, why: if low == high { Why::Squeezed } else { Why::Open }, rows, wedge })
}
