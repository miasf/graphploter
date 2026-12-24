//! 内積・直交化・二次形式・最小二乗・分解の芯（文書 37 の LN6）。
//!
//! 数の種類を知らない手順（[`Scalar`]）と、小数だけの手順（特異値分解・エルミート行列の固有値・誤差の実験）に分ける。
//! 分数・根号の式・小数・複素数・式の木は、使う側が [`Scalar`] を付けて同じ手順に通す。
//!
//! - **直交化は、ベクトルの並びと内積 1 つだけを受け取る**（[`orthogonalize`]）。重みつきの内積 $x^*Gy$ でも、関数の内積でもよい
//!   （関数は「渡した関数の係数」の並びをベクトルにし、内積の表 $G_{ij}=H(f_i,f_j)$ で $c^*Gd$ と計算する。[`table`]）。
//!   QR 分解は、残った方向と、かけた倍率 [`Orth::r`] から読む
//! - 平方根は取らない。長さの 2 乗 [`Orth::d`] だけを返すので、分数の入力なら最後まで分数のまま
//! - 0 か・正か負かが決まらない数（[`Scalar::is_zero`]・[`Scalar::sign`] が `None`）に当たったら [`Fault::Undecided`]。0 とみなして進めない

use crate::matrices::Z;

/// 手順に通せる数
pub trait Scalar: Clone {
    fn zero() -> Self;
    fn one() -> Self;
    fn add(&self, o: &Self) -> Self;
    fn sub(&self, o: &Self) -> Self;
    fn mul(&self, o: &Self) -> Self;
    /// 割り算（`o` は 0 でないと確かめてから呼ぶ）
    fn div(&self, o: &Self) -> Self;
    fn conj(&self) -> Self;
    /// 0 か。小数は、大きさ `size` の `tol` 倍以下を 0 とみなす。正確な数は `size`・`tol` を見ない。決められなければ None
    fn is_zero(&self, size: &Self, tol: f64) -> Option<bool>;
    /// 実数の符号。実数でない・決められないなら None
    fn sign(&self) -> Option<i8>;
}

/// 手順を続けられない理由
#[derive(Debug, Clone, PartialEq)]
pub enum Fault {
    /// 0 か・正かが決まらない数があった
    Undecided,
    /// 長さの 2 乗が負（内積になっていない）。番号は 0 から
    Negative(usize),
    /// 0 でないベクトルの長さが 0（内積が正定値でない）
    Null(usize),
    /// $a_{ij}\ne\overline{a_{ji}}$
    NotHermitian(usize, usize),
}

type Vector<S> = Vec<S>;

/// 平方根の取れる数（長さを 1 にそろえる所だけで使う）
pub trait Root: Scalar {
    /// 0 以上の数の平方根
    fn root(&self) -> Self;
}

/// 直交化の結果
#[derive(Debug, Clone, PartialEq)]
pub struct Orth<S> {
    /// 残ったベクトル（互いに直交。長さはそろえない）
    pub w: Vec<Vector<S>>,
    /// 残ったベクトルの長さの 2 乗（正）
    pub d: Vec<S>,
    /// 残ったベクトルの、もとの番号
    pub kept: Vec<usize>,
    /// 倍率: もとの $v_j=\sum_k r_{kj}w_k$（$k$ は残ったベクトルの番号。残ったベクトル自身の所は 1）
    pub r: Vec<Vector<S>>,
}

/// $c^*Gd$ の形の内積。`g` は $n\times n$ の表（行の順）
pub fn table<S: Scalar>(g: &[S], n: usize) -> impl Fn(&[S], &[S]) -> S + '_ {
    move |x, y| {
        let mut s = S::zero();
        for i in 0..n {
            let mut row = S::zero();
            for j in 0..n {
                row = row.add(&g[i * n + j].mul(&y[j]));
            }
            s = s.add(&x[i].conj().mul(&row));
        }
        s
    }
}

/// ふつうの内積 $x^*y$
pub fn standard<S: Scalar>(x: &[S], y: &[S]) -> S {
    x.iter().zip(y).fold(S::zero(), |s, (a, b)| s.add(&a.conj().mul(b)))
}

/// グラム・シュミットの直交化。前のベクトルの 1 次結合は除く。
/// 小数の丸めのために、引き算は 2 回する（正確な数では 2 回目の射影が 0）。
/// `tol` は、残りの長さが元の長さの何倍以下なら 1 次結合とみなすか。
/// `vectors`: 並びが本物の座標か。真なら、0 でないベクトルの長さが 0 のとき [`Fault::Null`]。
/// 偽（関数の係数。$1,\sin^2,\cos^2$ のように、係数が 0 でなくても 0 の関数がある）なら、長さが 0 のものは 0 とみなす
pub fn orthogonalize<S: Scalar>(vs: &[Vector<S>], inner: &dyn Fn(&[S], &[S]) -> S, tol: f64, vectors: bool) -> Result<Orth<S>, Fault> {
    let mut out = Orth { w: Vec::new(), d: Vec::new(), kept: Vec::new(), r: Vec::new() };
    for (k, v) in vs.iter().enumerate() {
        let size = inner(v, v);
        let mut w = v.clone();
        let mut column = vec![S::zero(); out.w.len()];
        for _ in 0..2 {
            let mut moved = false;
            for (j, q) in out.w.iter().enumerate() {
                let p = inner(q, &w);
                if p.is_zero(&S::zero(), 0.0) == Some(true) {
                    continue;
                }
                moved = true;
                let c = p.div(&out.d[j]);
                w = w.iter().zip(q).map(|(a, b)| a.sub(&c.mul(b))).collect();
                column[j] = column[j].add(&c);
            }
            if !moved {
                break;
            }
        }
        let d = inner(&w, &w);
        let gone = vectors && standard(&w, &w).is_zero(&standard(v, v), tol * tol).ok_or(Fault::Undecided)?;
        let null = gone || d.is_zero(&size, tol * tol).ok_or(Fault::Undecided)?;
        if null && !gone && vectors {
            return Err(Fault::Null(k));
        }
        // 関数の並びで長さが 0 なのに、ほかとの内積が 0 でないものは、0 の関数ではない（正定値の内積ではない）
        if null && !vectors {
            for u in vs {
                let c = inner(&w, u);
                let all = size.mul(&inner(u, u));
                if !c.mul(&c.conj()).is_zero(&all, tol).ok_or(Fault::Undecided)? {
                    return Err(Fault::Null(k));
                }
            }
        }
        for (row, c) in out.r.iter_mut().zip(column) {
            row.push(c);
        }
        if null {
            continue;
        }
        if d.sign().ok_or(Fault::Undecided)? < 0 {
            return Err(Fault::Negative(k));
        }
        let mut row = vec![S::zero(); k];
        row.push(S::one());
        out.r.push(row);
        out.w.push(w);
        out.d.push(d);
        out.kept.push(k);
    }
    Ok(out)
}

/// $a_{ij}=\overline{a_{ji}}$ か（`tol` は、小数のときの相対のずれ）
pub fn check_hermitian<S: Scalar>(n: usize, a: &[S], tol: f64) -> Result<(), Fault> {
    for i in 0..n {
        for j in 0..=i {
            let (x, y) = (&a[i * n + j], a[j * n + i].conj());
            let size = x.mul(&x.conj()).add(&S::one());
            if !x.sub(&y).is_zero(&size, tol).ok_or(Fault::Undecided)? {
                return Err(Fault::NotHermitian(j, i));
            }
        }
    }
    Ok(())
}

/// $A=LDL^*$（$L$ は対角が 1 の下三角、$D$ は 0 以上）。半正定値も分ける（$D$ の 0 の所の $L$ の列は、対角の 1 だけ）。
/// 負の $D$ が出れば [`Fault::Negative`]、対角が 0 なのに列が 0 でなければ [`Fault::Null`]（どちらも、半正定値でない証拠）
pub fn ldl<S: Scalar>(n: usize, a: &[S], tol: f64) -> Result<(Vec<S>, Vec<S>), Fault> {
    check_hermitian(n, a, tol)?;
    let mut m = a.to_vec();
    let mut l: Vec<S> = (0..n * n).map(|k| if k / n == k % n { S::one() } else { S::zero() }).collect();
    let mut d = Vec::with_capacity(n);
    for k in 0..n {
        let size = &a[k * n + k];
        let p = m[k * n + k].clone();
        if p.is_zero(size, tol).ok_or(Fault::Undecided)? {
            for i in k + 1..n {
                let size = a[i * n + i].add(size);
                if !m[i * n + k].is_zero(&size, tol.sqrt()).ok_or(Fault::Undecided)? {
                    return Err(Fault::Null(k));
                }
            }
            d.push(S::zero());
            continue;
        }
        if p.sign().ok_or(Fault::Undecided)? < 0 {
            return Err(Fault::Negative(k));
        }
        for i in k + 1..n {
            let f = m[i * n + k].div(&p);
            for j in k + 1..n {
                m[i * n + j] = m[i * n + j].sub(&f.mul(&m[k * n + j]));
            }
            l[i * n + k] = f;
        }
        d.push(p);
    }
    Ok((l, d))
}

/// 合同変換で対角に: $P^*AP=D$。$x=Py$ と置き換えると、二次形式が $\sum d_ky_k^2$ になる（平方完成）。正確な数で使う
pub fn congruence<S: Scalar>(n: usize, a: &[S]) -> Result<(Vec<S>, Vec<S>), Fault> {
    check_hermitian(n, a, 0.0)?;
    let zero = |x: &S| x.is_zero(&S::one(), 0.0).ok_or(Fault::Undecided);
    let mut m = a.to_vec();
    let mut p: Vec<S> = (0..n * n).map(|k| if k / n == k % n { S::one() } else { S::zero() }).collect();
    for k in 0..n {
        let mut at = None;
        for j in k..n {
            if !zero(&m[j * n + j])? {
                at = Some(j);
                break;
            }
        }
        if let Some(j) = at.filter(|j| *j != k) {
            for i in 0..n {
                m.swap(i * n + j, i * n + k);
                p.swap(i * n + j, i * n + k);
            }
            for i in 0..n {
                m.swap(j * n + i, k * n + i);
            }
        }
        if at.is_none() {
            // 残りの対角が全部 0: 0 でない成分 c = m_ij を探し、i 列に c̄ 倍の j 列を足すと、対角が 2|c|² になる
            let mut found = None;
            'search: for i in k..n {
                for j in i + 1..n {
                    if !zero(&m[i * n + j])? {
                        found = Some((i, j));
                        break 'search;
                    }
                }
            }
            let Some((i, j)) = found else { break };
            let t = m[i * n + j].conj();
            for r in 0..n {
                m[r * n + i] = m[r * n + i].add(&t.mul(&m[r * n + j]));
                p[r * n + i] = p[r * n + i].add(&t.mul(&p[r * n + j]));
            }
            for r in 0..n {
                m[i * n + r] = m[i * n + r].add(&t.conj().mul(&m[j * n + r]));
            }
            if i != k {
                for r in 0..n {
                    m.swap(r * n + i, r * n + k);
                    p.swap(r * n + i, r * n + k);
                }
                for r in 0..n {
                    m.swap(i * n + r, k * n + r);
                }
            }
        }
        let d = m[k * n + k].clone();
        for j in k + 1..n {
            let f = m[k * n + j].div(&d);
            for r in 0..n {
                m[r * n + j] = m[r * n + j].sub(&f.mul(&m[r * n + k]));
                p[r * n + j] = p[r * n + j].sub(&f.mul(&p[r * n + k]));
            }
            for r in 0..n {
                m[j * n + r] = m[j * n + r].sub(&f.conj().mul(&m[k * n + r]));
            }
        }
    }
    Ok((p, (0..n).map(|k| m[k * n + k].clone()).collect()))
}

/// 対角の符号の数（正・負・0）。シルベスターの慣性法則で、対角にする仕方に依らない
pub fn inertia<S: Scalar>(d: &[S]) -> Result<[usize; 3], Fault> {
    let mut out = [0; 3];
    for x in d {
        if x.is_zero(&S::one(), 0.0).ok_or(Fault::Undecided)? {
            out[2] += 1;
        } else if x.sign().ok_or(Fault::Undecided)? > 0 {
            out[0] += 1;
        } else {
            out[1] += 1;
        }
    }
    Ok(out)
}

/// 列を並べた行列（行の順）
pub fn from_columns<S: Scalar>(columns: &[Vector<S>], rows: usize) -> Vec<S> {
    (0..rows).flat_map(|i| columns.iter().map(move |c| c[i].clone())).collect()
}

/// 行列（行の順）の列
pub fn columns<S: Scalar>(rows: usize, cols: usize, a: &[S]) -> Vec<Vector<S>> {
    (0..cols).map(|j| (0..rows).map(|i| a[i * cols + j].clone()).collect()).collect()
}

/// $A=QR$ の $Q$ の列（内積について長さ 1）と、$R$（行の順。残った本数 × もとの本数。対角は正）
pub fn unit_columns<S: Root>(o: &Orth<S>, count: usize) -> (Vec<Vector<S>>, Vec<S>) {
    let len: Vec<S> = o.d.iter().map(Root::root).collect();
    let q = o.w.iter().zip(&len).map(|(w, l)| w.iter().map(|c| c.div(l)).collect()).collect();
    let r = o.r.iter().zip(&len).flat_map(|(row, l)| (0..count).map(move |j| row[j].mul(l))).collect();
    (q, r)
}

/// コレスキー分解 $A=LL^*$ の $L$（対角は 0 以上。半正定値なら 0 の列が出る）
pub fn cholesky<S: Root>(n: usize, a: &[S], tol: f64) -> Result<Vec<S>, Fault> {
    let (l, d) = ldl(n, a, tol)?;
    let mut scale = Vec::with_capacity(n);
    for x in &d {
        let zero = x.is_zero(&S::one(), 0.0).ok_or(Fault::Undecided)?;
        scale.push(if zero { S::zero() } else { x.root() });
    }
    Ok((0..n * n).map(|k| l[k].mul(&scale[k % n])).collect())
}

/// $u$ の、`onto` の張る空間への影（内積 `inner` で直角に落とす）。`onto` は 1 次従属でもよい
pub fn project<S: Scalar>(u: &[S], onto: &[Vector<S>], inner: &dyn Fn(&[S], &[S]) -> S, tol: f64) -> Result<Vector<S>, Fault> {
    let o = orthogonalize(onto, inner, tol, true)?;
    let mut rest = u.to_vec();
    for (w, d) in o.w.iter().zip(&o.d) {
        let c = inner(w, &rest).div(d);
        rest = rest.iter().zip(w).map(|(p, q)| p.sub(&c.mul(q))).collect();
    }
    Ok(u.iter().zip(&rest).map(|(p, q)| p.sub(q)).collect())
}

/// 最小二乗の答え
#[derive(Debug, Clone, PartialEq)]
pub struct Fit<S> {
    /// 誤差がいちばん小さい $x$ のうち、いちばん短いもの
    pub x: Vec<S>,
    /// $x$ に足しても誤差の変わらない向き（列が 1 次独立なら空。互いに直交）
    pub free: Vec<Vector<S>>,
    /// 影 $Ax$
    pub shadow: Vec<S>,
    /// 誤差 $b-Ax$
    pub rest: Vec<S>,
    /// 誤差の 2 乗 $(b-Ax)^*W(b-Ax)$
    pub error: S,
}

/// 重み $W$ の最小二乗: $(b-Ax)^*W(b-Ax)$ をいちばん小さくする $x$（`a` は m 行 n 列）。
/// 列を $W$ の内積で直交化して、$b$ の影の倍率を逆にたどる。正規方程式を作らないので、小数でも桁が落ちにくい
pub fn least_squares<S: Scalar>(m: usize, n: usize, a: &[S], w: Option<&[S]>, b: &[S], tol: f64) -> Result<Fit<S>, Fault> {
    let columns = columns(m, n, a);
    let weighted = w.map(|w| table(w, m));
    let inner = |x: &[S], y: &[S]| weighted.as_ref().map_or_else(|| standard(x, y), |f| f(x, y));
    let q = orthogonalize(&columns, &inner, tol, true)?;
    let r = q.w.len();
    // Σ_j r_kj x_j = <w_k, b>/d_k。除いた列の x を 0 にした答えと、除いた列ごとの核の向き
    let solve = |mut y: Vec<S>| -> Vec<S> {
        let mut x = vec![S::zero(); n];
        for k in (0..r).rev() {
            let at = q.kept[k];
            x[at] = y[k].clone();
            for i in 0..k {
                y[i] = y[i].sub(&q.r[i][at].mul(&x[at]));
            }
        }
        x
    };
    let mut rest = b.to_vec();
    let mut y = Vec::with_capacity(r);
    for k in 0..r {
        let c = inner(&q.w[k], &rest).div(&q.d[k]);
        rest = rest.iter().zip(&q.w[k]).map(|(u, v)| u.sub(&c.mul(v))).collect();
        y.push(c);
    }
    let mut x = solve(y);
    let mut free = Vec::new();
    for j in (0..n).filter(|j| !q.kept.contains(j)) {
        let mut v = solve((0..r).map(|k| S::zero().sub(&q.r[k][j])).collect());
        v[j] = S::one();
        free.push(v);
    }
    let free = orthogonalize(&free, &standard, tol, true)?;
    for (v, d) in free.w.iter().zip(&free.d) {
        let c = standard(v, &x).div(d);
        x = x.iter().zip(v).map(|(p, q)| p.sub(&c.mul(q))).collect();
    }
    let error = inner(&rest, &rest);
    let shadow = b.iter().zip(&rest).map(|(p, q)| p.sub(q)).collect();
    Ok(Fit { x, free: free.w, shadow, rest, error })
}

// ---------------------------------------------------------------------------
// 小数
// ---------------------------------------------------------------------------

/// 複素数の小数
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct C(pub f64, pub f64);

impl Scalar for C {
    fn zero() -> C {
        C(0.0, 0.0)
    }
    fn one() -> C {
        C(1.0, 0.0)
    }
    fn add(&self, o: &C) -> C {
        C(self.0 + o.0, self.1 + o.1)
    }
    fn sub(&self, o: &C) -> C {
        C(self.0 - o.0, self.1 - o.1)
    }
    fn mul(&self, o: &C) -> C {
        C(self.0 * o.0 - self.1 * o.1, self.0 * o.1 + self.1 * o.0)
    }
    fn div(&self, o: &C) -> C {
        if o.1 == 0.0 {
            return C(self.0 / o.0, self.1 / o.0);
        }
        let d = o.0.hypot(o.1);
        let (c, s) = (o.0 / d, o.1 / d);
        C((self.0 * c + self.1 * s) / d, (self.1 * c - self.0 * s) / d)
    }
    fn conj(&self) -> C {
        C(self.0, -self.1)
    }
    fn is_zero(&self, size: &C, tol: f64) -> Option<bool> {
        let (v, s) = (self.0.hypot(self.1), size.0.hypot(size.1));
        (v.is_finite() && s.is_finite()).then_some(v <= tol * s)
    }
    fn sign(&self) -> Option<i8> {
        if self.0 > 0.0 {
            Some(1)
        } else if self.0 < 0.0 {
            Some(-1)
        } else {
            (self.0 == 0.0).then_some(0)
        }
    }
}

impl Root for C {
    fn root(&self) -> C {
        C(self.0.max(0.0).sqrt(), 0.0)
    }
}

/// 特異値分解 $A=U\Sigma V^*$。$U$ は $m\times m$、$V$ は $n\times n$（どちらも列が正規直交。行の順）、特異値は大きい順
#[derive(Debug, Clone, PartialEq)]
pub struct Svd {
    pub u: Vec<C>,
    pub s: Vec<f64>,
    pub v: Vec<C>,
}

/// 正規直交な並びに、標準の向きから足して `n` 本にする
fn complete(mut q: Vec<Vec<C>>, n: usize) -> Vec<Vec<C>> {
    while q.len() < n {
        // 残りがいちばん長い標準の向きを選ぶ
        let mut best: Option<(f64, Vec<C>)> = None;
        for k in 0..n {
            let mut e = vec![C::zero(); n];
            e[k] = C::one();
            for _ in 0..2 {
                for v in &q {
                    let c = standard(v, &e);
                    e = e.iter().zip(v).map(|(a, b)| a.sub(&c.mul(b))).collect();
                }
            }
            let len = standard(&e, &e).0.sqrt();
            if best.as_ref().is_none_or(|b| len > b.0 + 1e-9) {
                best = Some((len, e));
            }
        }
        let Some((len, e)) = best else { break };
        q.push(e.iter().map(|c| C(c.0 / len, c.1 / len)).collect());
    }
    q
}

/// 特異値分解（片側ヤコビ法）。有限でない成分があれば None
pub fn svd(m: usize, n: usize, a: &[C]) -> Option<Svd> {
    if a.iter().any(|z| !(z.0.is_finite() && z.1.is_finite())) {
        return None;
    }
    if m < n {
        // 転置で計算して、U と V を入れ替える
        let t: Vec<C> = (0..n).flat_map(|j| (0..m).map(move |i| a[i * n + j].conj())).collect();
        let r = svd(n, m, &t)?;
        return Some(Svd { u: r.v, s: r.s, v: r.u });
    }
    // 大きすぎる・小さすぎる成分の 2 乗であふれないように
    let top = a.iter().map(|z| z.0.hypot(z.1)).fold(0.0, f64::max);
    let unit = if top > 0.0 { top } else { 1.0 };
    let mut w: Vec<Vec<C>> = (0..n).map(|j| (0..m).map(|i| C(a[i * n + j].0 / unit, a[i * n + j].1 / unit)).collect()).collect();
    let mut v: Vec<Vec<C>> = (0..n).map(|j| (0..n).map(|i| if i == j { C::one() } else { C::zero() }).collect()).collect();
    for _ in 0..60 {
        let mut turned = false;
        for p in 0..n {
            for q in p + 1..n {
                let (alpha, beta) = (standard(&w[p], &w[p]).0, standard(&w[q], &w[q]).0);
                let gamma = standard(&w[p], &w[q]);
                let g = gamma.0.hypot(gamma.1);
                if g <= 1e-15 * (alpha * beta).sqrt() || g < 1e-300 {
                    continue;
                }
                turned = true;
                let zeta = (beta - alpha) / (2.0 * g);
                let t = if zeta >= 0.0 { 1.0 } else { -1.0 } / (zeta.abs() + (1.0 + zeta * zeta).sqrt());
                let c = 1.0 / (1.0 + t * t).sqrt();
                let s = c * t;
                let phase = C(gamma.0 / g, -gamma.1 / g);
                for list in [&mut w, &mut v] {
                    for i in 0..list[p].len() {
                        let (x, y) = (list[p][i], list[q][i].mul(&phase));
                        list[p][i] = C(c * x.0 - s * y.0, c * x.1 - s * y.1);
                        list[q][i] = C(s * x.0 + c * y.0, s * x.1 + c * y.1);
                    }
                }
            }
        }
        if !turned {
            break;
        }
    }
    let lengths: Vec<f64> = w.iter().map(|c| standard(c, c).0.sqrt()).collect();
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|a, b| lengths[*b].total_cmp(&lengths[*a]));
    let biggest = order.first().map_or(0.0, |k| lengths[*k]);
    let mut u = Vec::new();
    for &k in &order {
        // 丸めの残りだけの列は、向きを持たない（後で直交する向きを足す）
        if lengths[k] > 1e-14 * biggest * m as f64 && lengths[k] > 0.0 {
            u.push(w[k].iter().map(|c| C(c.0 / lengths[k], c.1 / lengths[k])).collect());
        }
    }
    let kept = u.len();
    let s = order.iter().enumerate().map(|(i, &k)| if i < kept { lengths[k] * unit } else { 0.0 }).collect();
    let v: Vec<Vec<C>> = order.iter().map(|&k| v[k].clone()).collect();
    Some(Svd { u: from_columns(&complete(u, m), m), s, v: from_columns(&v, n) })
}

/// エルミート行列（実数なら対称行列）の固有値と、正規直交な固有ベクトル（列）。固有値は大きい順。2 × 2 の回転をくり返す（ヤコビ法）
pub fn hermitian_eigen(n: usize, a: &[C]) -> Option<(Vec<f64>, Vec<C>)> {
    if a.iter().any(|z| !(z.0.is_finite() && z.1.is_finite())) {
        return None;
    }
    let mut m = a.to_vec();
    let mut v: Vec<C> = (0..n * n).map(|k| if k / n == k % n { C::one() } else { C::zero() }).collect();
    let size = m.iter().map(|z| z.0.hypot(z.1)).fold(0.0, f64::max);
    for _ in 0..100 {
        let mut turned = false;
        for p in 0..n {
            for q in p + 1..n {
                let h = m[p * n + q];
                let g = h.0.hypot(h.1);
                if g <= 1e-17 * size {
                    continue;
                }
                turned = true;
                let theta = (m[q * n + q].0 - m[p * n + p].0) / (2.0 * g);
                let t = if theta >= 0.0 { 1.0 } else { -1.0 } / (theta.abs() + (1.0 + theta * theta).sqrt());
                let c = 1.0 / (1.0 + t * t).sqrt();
                let s = c * t;
                // q の列に位相を掛けて、成分を正の実数にしてから回す
                let phase = C(h.0 / g, -h.1 / g);
                for list in [&mut m, &mut v] {
                    for i in 0..n {
                        let (x, y) = (list[i * n + p], list[i * n + q].mul(&phase));
                        list[i * n + p] = C(c * x.0 - s * y.0, c * x.1 - s * y.1);
                        list[i * n + q] = C(s * x.0 + c * y.0, s * x.1 + c * y.1);
                    }
                }
                for j in 0..n {
                    let (x, y) = (m[p * n + j], m[q * n + j].mul(&phase.conj()));
                    m[p * n + j] = C(c * x.0 - s * y.0, c * x.1 - s * y.1);
                    m[q * n + j] = C(s * x.0 + c * y.0, s * x.1 + c * y.1);
                }
            }
        }
        if !turned {
            break;
        }
    }
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|a, b| m[*b * n + *b].0.total_cmp(&m[*a * n + *a].0));
    let values = order.iter().map(|&k| m[k * n + k].0).collect();
    let vectors = (0..n).flat_map(|i| order.iter().map(|&k| v[i * n + k]).collect::<Vec<_>>()).collect();
    Some((values, vectors))
}

/// 極分解 $A=QS$（$m\ge n$）: $S=V\Sigma V^*$ は半正定値、$Q=UV^*$ は列が正規直交。階数が落ちていると $Q$ は 1 つに決まらない（ここでは 1 つを選ぶ）
pub fn polar(m: usize, n: usize, f: &Svd) -> (Vec<C>, Vec<C>) {
    let one = Svd { u: f.u.clone(), s: vec![1.0; f.s.len()], v: f.v.clone() };
    let mut s = vec![C::zero(); n * n];
    for p in 0..f.s.len() {
        for i in 0..n {
            for j in 0..n {
                let c = f.v[i * n + p].mul(&f.v[j * n + p].conj());
                s[i * n + j] = s[i * n + j].add(&C(c.0 * f.s[p], c.1 * f.s[p]));
            }
        }
    }
    (low_rank(m, n, &one, n), s)
}

/// 大きさの順の `k` 段までで作った行列 $\sum_{i<k}\sigma_iu_iv_i^*$（いちばん近い階数 k の行列）
pub fn low_rank(m: usize, n: usize, f: &Svd, k: usize) -> Vec<C> {
    let mut out = vec![C::zero(); m * n];
    for p in 0..k.min(f.s.len()) {
        for i in 0..m {
            for j in 0..n {
                let c = f.u[i * m + p].mul(&f.v[j * n + p].conj());
                out[i * n + j] = out[i * n + j].add(&C(c.0 * f.s[p], c.1 * f.s[p]));
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------
// 誤差の実験と、くり返し
// ---------------------------------------------------------------------------

/// 10 進 `digits` 桁に丸める
pub fn round_to(v: f64, digits: usize) -> f64 {
    if v == 0.0 || !v.is_finite() {
        return v;
    }
    format!("{:.*e}", digits.max(1) - 1, v).parse().unwrap_or(v)
}

/// 計算を 1 回するたびに 10 進 `digits` 桁に丸める消去で $Ax=b$ を解く。`choose` なら、枢軸にその列でいちばん大きい成分を選ぶ。
/// 枢軸が 0 になれば None
pub fn rounded_solve(n: usize, a: &[f64], b: &[f64], digits: usize, choose: bool) -> Option<Vec<f64>> {
    let r = |v: f64| round_to(v, digits);
    let mut m: Vec<Vec<f64>> = (0..n).map(|i| (0..n).map(|j| r(a[i * n + j])).chain([r(b[i])]).collect()).collect();
    for c in 0..n {
        if choose {
            let p = (c..n).fold(c, |p, i| if m[i][c].abs() > m[p][c].abs() { i } else { p });
            m.swap(c, p);
        }
        if m[c][c] == 0.0 {
            return None;
        }
        for i in c + 1..n {
            let f = r(m[i][c] / m[c][c]);
            for j in c..=n {
                m[i][j] = if j == c { 0.0 } else { r(m[i][j] - r(f * m[c][j])) };
            }
        }
    }
    let mut x = vec![0.0; n];
    for i in (0..n).rev() {
        let mut s = m[i][n];
        for j in i + 1..n {
            s = r(s - r(m[i][j] * x[j]));
        }
        x[i] = r(s / m[i][i]);
    }
    Some(x)
}

/// べき乗法の 1 歩: $v\mapsto Av/\lVert Av\rVert$ と、レイリー商 $v^\top Av$（$\lVert v\rVert=1$）。$Av=0$ なら None
pub fn power_step(n: usize, a: &[f64], v: &[f64]) -> Option<(Vec<f64>, f64)> {
    let w: Vec<f64> = (0..n).map(|i| (0..n).map(|j| a[i * n + j] * v[j]).sum()).collect();
    let len = w.iter().fold(0.0f64, |s, x| s.hypot(*x));
    let rayleigh = v.iter().zip(&w).map(|(x, y)| x * y).sum();
    (len > 0.0 && len.is_finite()).then(|| (w.iter().map(|x| x / len).collect(), rayleigh))
}

/// $Ax=b$ の近似を 1 歩進める。`seidel` なら、直した成分をすぐ使う（ガウス・ザイデル法）、偽なら一度に直す（ヤコビ法）。対角に 0 があれば None
pub fn relax_step(n: usize, a: &[f64], b: &[f64], x: &[f64], seidel: bool) -> Option<Vec<f64>> {
    let mut out = x.to_vec();
    for i in 0..n {
        if a[i * n + i] == 0.0 {
            return None;
        }
        let from = if seidel { &out } else { x };
        let s: f64 = (0..n).filter(|j| *j != i).map(|j| a[i * n + j] * from[j]).sum();
        out[i] = (b[i] - s) / a[i * n + i];
    }
    Some(out)
}

/// 特異値・固有値の計算に渡す形へ
pub fn pairs(a: &[C]) -> Vec<Z> {
    a.iter().map(|c| (c.0, c.1)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 小さな分数（テスト用。約分つき）
    #[derive(Debug, Clone, Copy, PartialEq)]
    struct Q(i128, i128);

    fn q(n: i128, d: i128) -> Q {
        fn gcd(a: i128, b: i128) -> i128 {
            if b == 0 { a.abs() } else { gcd(b, a % b) }
        }
        let g = gcd(n, d).max(1) * d.signum();
        Q(n / g, d / g)
    }

    impl Scalar for Q {
        fn zero() -> Q {
            Q(0, 1)
        }
        fn one() -> Q {
            Q(1, 1)
        }
        fn add(&self, o: &Q) -> Q {
            q(self.0 * o.1 + o.0 * self.1, self.1 * o.1)
        }
        fn sub(&self, o: &Q) -> Q {
            q(self.0 * o.1 - o.0 * self.1, self.1 * o.1)
        }
        fn mul(&self, o: &Q) -> Q {
            q(self.0 * o.0, self.1 * o.1)
        }
        fn div(&self, o: &Q) -> Q {
            q(self.0 * o.1, self.1 * o.0)
        }
        fn conj(&self) -> Q {
            *self
        }
        fn is_zero(&self, _: &Q, _: f64) -> Option<bool> {
            Some(self.0 == 0)
        }
        fn sign(&self) -> Option<i8> {
            Some(self.0.signum() as i8)
        }
    }

    fn whole(a: &[i128]) -> Vec<Q> {
        a.iter().map(|v| Q(*v, 1)).collect()
    }

    fn real(a: &[f64]) -> Vec<C> {
        a.iter().map(|v| C(*v, 0.0)).collect()
    }

    fn times<S: Scalar>(a: &[S], b: &[S], m: usize, k: usize, n: usize) -> Vec<S> {
        (0..m * n).map(|t| (0..k).fold(S::zero(), |s, r| s.add(&a[t / n * k + r].mul(&b[r * n + t % n])))).collect()
    }

    fn star<S: Scalar>(a: &[S], m: usize, n: usize) -> Vec<S> {
        (0..n * m).map(|t| a[t % m * n + t / m].conj()).collect()
    }

    fn close(a: &[C], b: &[C], tol: f64) {
        assert_eq!(a.len(), b.len());
        for (x, y) in a.iter().zip(b) {
            assert!((x.0 - y.0).hypot(x.1 - y.1) <= tol, "{a:?} と {b:?}");
        }
    }

    #[test]
    fn orthogonalizing_gives_back_the_input() {
        let vs = [whole(&[1, 1, 0]), whole(&[1, 0, 1]), whole(&[2, 1, 1]), whole(&[0, 1, 1])];
        let o = orthogonalize(&vs, &standard, 0.0, true).unwrap();
        // 3 本目は 1 本目と 2 本目の和
        assert_eq!(o.kept, [0, 1, 3]);
        assert_eq!(o.w[1], [q(1, 2), q(-1, 2), q(1, 1)]);
        assert_eq!(o.d, [q(2, 1), q(3, 2), q(4, 3)]);
        for (j, v) in vs.iter().enumerate() {
            let back = (0..3).fold(vec![Q::zero(); 3], |s, k| s.iter().zip(&o.w[k]).map(|(a, b)| a.add(&o.r[k][j].mul(b))).collect());
            assert_eq!(&back, v, "{j}");
        }
        for i in 0..3 {
            for j in 0..i {
                assert_eq!(standard(&o.w[i], &o.w[j]), Q::zero());
            }
        }
    }

    #[test]
    fn functions_go_through_their_table() {
        // 1, t, t², t³ を ∫_{-1}^1 で: t² − 1/3、t³ − 3t/5
        let g: Vec<Q> = (0..16).map(|k| k / 4 + k % 4).map(|s: i128| if s % 2 == 0 { q(2, s + 1) } else { Q::zero() }).collect();
        let e: Vec<Vec<Q>> = (0..4).map(|k| (0..4).map(|j| if j == k { Q::one() } else { Q::zero() }).collect()).collect();
        let o = orthogonalize(&e, &table(&g, 4), 0.0, false).unwrap();
        assert_eq!(o.w[2], [q(-1, 3), Q::zero(), Q::one(), Q::zero()]);
        assert_eq!(o.w[3], [Q::zero(), q(-3, 5), Q::zero(), Q::one()]);
        assert_eq!(o.d[2], q(8, 45));
    }

    #[test]
    fn bad_inner_products_are_told_apart() {
        let e = [whole(&[1, 0]), whole(&[0, 1])];
        // 負の向き・長さ 0 の向き
        assert_eq!(orthogonalize(&e, &table(&whole(&[1, 0, 0, -1]), 2), 0.0, true), Err(Fault::Negative(1)));
        assert_eq!(orthogonalize(&e, &table(&whole(&[1, 1, 1, 1]), 2), 0.0, true), Err(Fault::Null(1)));
        assert!(orthogonalize(&e, &table(&whole(&[2, 1, 1, 2]), 2), 0.0, true).is_ok());
        // 関数の係数でも、長さ 0 なのに、ほかとの内積が残れば断る（∫ fg t dt の 1 と t）
        assert_eq!(orthogonalize(&e, &table(&whole(&[0, 1, 1, 0]), 2), 0.0, false), Err(Fault::Null(0)));
        assert_eq!(orthogonalize(&e, &table(&whole(&[0, 0, 0, 1]), 2), 0.0, false).unwrap().kept, [1]);
        // 0 のベクトルは、除くだけ
        assert_eq!(orthogonalize(&[whole(&[0, 0]), whole(&[0, 2])], &standard, 0.0, true).unwrap().kept, [1]);
    }

    #[test]
    fn nearly_parallel_decimals_stay_orthogonal() {
        // ヒルベルト行列の列（ふつうの 1 回の引き算では、直交から 10⁻¹ くらい外れる）
        let n = 8;
        let vs: Vec<Vec<C>> = (0..n).map(|j| (0..n).map(|i| C(1.0 / (i + j + 1) as f64, 0.0)).collect()).collect();
        let o = orthogonalize(&vs, &standard, 1e-12, true).unwrap();
        for i in 0..o.w.len() {
            for j in 0..i {
                let c = standard(&o.w[i], &o.w[j]).0 / (o.d[i].0 * o.d[j].0).sqrt();
                assert!(c.abs() < 1e-13, "{i} {j} {c}");
            }
        }
    }

    #[test]
    fn ldl_multiplies_back_and_refuses() {
        let a = whole(&[4, 2, -2, 2, 5, 1, -2, 1, 6]);
        let (l, d) = ldl(3, &a, 0.0).unwrap();
        assert_eq!(d, [q(4, 1), q(4, 1), q(4, 1)]);
        let ld: Vec<Q> = (0..9).map(|k| l[k].mul(&d[k % 3])).collect();
        assert_eq!(times(&ld, &star(&l, 3, 3), 3, 3, 3), a);
        // 半正定値（階数 1）は分かれる
        assert_eq!(ldl(2, &whole(&[1, 2, 2, 4]), 0.0).unwrap().1, [Q::one(), Q::zero()]);
        assert_eq!(ldl(2, &whole(&[1, 2, 2, 3]), 0.0), Err(Fault::Negative(1)));
        // 先頭の小行列式が 0, 0 でも、半正定値とは限らない
        assert_eq!(ldl(2, &whole(&[0, 0, 0, -1]), 0.0), Err(Fault::Negative(1)));
        assert_eq!(ldl(2, &whole(&[0, 1, 1, 0]), 0.0), Err(Fault::Null(0)));
        assert_eq!(ldl(2, &whole(&[1, 2, 3, 9]), 0.0), Err(Fault::NotHermitian(0, 1)));
    }

    #[test]
    fn signs_do_not_depend_on_the_basis() {
        for (a, want) in [
            (vec![0, 1, 1, 0], [1, 1, 0]),
            (vec![0, 0, 0, -1], [0, 1, 1]),
            (vec![2, 1, 1, 2], [2, 0, 0]),
            (vec![1, 2, 2, 4], [1, 0, 1]),
            (vec![0, 0, 0, 0], [0, 0, 2]),
        ] {
            let a = whole(&a);
            let (p, d) = congruence(2, &a).unwrap();
            assert_eq!(inertia(&d).unwrap(), want, "{a:?}");
            // 掛け戻す
            let back = times(&times(&star(&p, 2, 2), &a, 2, 2, 2), &p, 2, 2, 2);
            assert_eq!(back, [d[0], Q::zero(), Q::zero(), d[1]]);
            // 基底を取り替えても同じ
            let s = whole(&[2, 1, -1, 3]);
            let b = times(&times(&star(&s, 2, 2), &a, 2, 2, 2), &s, 2, 2, 2);
            assert_eq!(inertia(&congruence(2, &b).unwrap().1).unwrap(), want);
        }
        // xy + yz + zx（対角が全部 0）: 正 1・負 2
        let (p, d) = congruence(3, &whole(&[0, 1, 1, 1, 0, 1, 1, 1, 0])).unwrap();
        assert_eq!(inertia(&d).unwrap(), [1, 2, 0]);
        let back = times(&times(&star(&p, 3, 3), &whole(&[0, 1, 1, 1, 0, 1, 1, 1, 0]), 3, 3, 3), &p, 3, 3, 3);
        assert!((0..9).all(|k| back[k] == if k / 3 == k % 3 { d[k / 3] } else { Q::zero() }));
    }

    #[test]
    fn least_squares_by_hand() {
        // (0,1),(1,2),(2,2) に y = c + mx: c = 7/6、m = 1/2、誤差の 2 乗 1/6
        let a = whole(&[1, 0, 1, 1, 1, 2]);
        let b = whole(&[1, 2, 2]);
        let f = least_squares(3, 2, &a, None, &b, 0.0).unwrap();
        assert_eq!((f.x, f.error), (vec![q(7, 6), q(1, 2)], q(1, 6)));
        // 重み (1, 1, 4): 正規方程式 6c + 9m = 11、9c + 17m = 18
        let w = whole(&[1, 0, 0, 0, 1, 0, 0, 0, 4]);
        assert_eq!(least_squares(3, 2, &a, Some(&w), &b, 0.0).unwrap().x, [q(25, 21), q(3, 7)]);
        // 列が従属: (1,2)・(2,4) に b = (1,1)。影は (3/5, 6/5)、いちばん短い x は (3/25, 6/25)
        let f = least_squares(2, 2, &whole(&[1, 2, 2, 4]), None, &whole(&[1, 1]), 0.0).unwrap();
        assert_eq!(f.x, [q(3, 25), q(6, 25)]);
        assert_eq!(f.shadow, [q(3, 5), q(6, 5)]);
        assert_eq!(f.free.len(), 1);
        // 横長: x + 2y + 2z = 9 のいちばん短い答え
        assert_eq!(least_squares(1, 3, &whole(&[1, 2, 2]), None, &whole(&[9]), 0.0).unwrap().x, whole(&[1, 2, 2]));
    }

    fn check_svd(m: usize, n: usize, a: &[C]) {
        let f = svd(m, n, a).unwrap();
        let one = |k: usize| (0..k * k).map(|t| if t / k == t % k { C::one() } else { C::zero() }).collect::<Vec<_>>();
        close(&times(&star(&f.u, m, m), &f.u, m, m, m), &one(m), 1e-13);
        close(&times(&star(&f.v, n, n), &f.v, n, n, n), &one(n), 1e-13);
        close(&low_rank(m, n, &f, m.min(n)), a, 1e-12);
        assert!(f.s.windows(2).all(|w| w[0] >= w[1]) && f.s.len() == m.min(n));
    }

    #[test]
    fn svd_multiplies_back() {
        check_svd(2, 2, &real(&[3.0, 0.0, 4.0, 5.0]));
        check_svd(3, 2, &real(&[1.0, 2.0, 2.0, 4.0, 3.0, 6.0]));
        check_svd(2, 4, &real(&[1.0, 0.0, 2.0, -1.0, 0.0, 3.0, 1.0, 1.0]));
        check_svd(2, 2, &real(&[0.0; 4]));
        check_svd(2, 2, &[C(1.0, 2.0), C(0.0, -1.0), C(3.0, 0.0), C(1.0, 1.0)]);
        let f = svd(2, 2, &real(&[3.0, 0.0, 4.0, 5.0])).unwrap();
        assert!((f.s[0] - 45f64.sqrt()).abs() < 1e-14 && (f.s[1] - 5f64.sqrt()).abs() < 1e-14);
        // 階数 1 で近似したときの誤差（作用素ノルム）は、次の特異値
        let near = low_rank(2, 2, &f, 1);
        let gap: Vec<C> = near.iter().zip(real(&[3.0, 0.0, 4.0, 5.0])).map(|(x, y)| x.sub(&y)).collect();
        assert!((crate::matrices::singular_values(2, 2, &pairs(&gap))[0] - 5f64.sqrt()).abs() < 1e-14);
        assert_eq!(svd(1, 1, &[C(f64::NAN, 0.0)]), None);
    }

    #[test]
    fn unit_columns_cholesky_and_polar_multiply_back() {
        // 3 本目が従属の 3 × 3
        let a = real(&[3.0, 1.0, 4.0, 4.0, 2.0, 6.0, 0.0, 5.0, 5.0]);
        let o = orthogonalize(&columns(3, 3, &a), &standard, 1e-9, true).unwrap();
        let (q, r) = unit_columns(&o, 3);
        assert_eq!((q.len(), o.kept.as_slice()), (2, [0, 1].as_slice()));
        close(&times(&from_columns(&q, 3), &r, 3, 2, 3), &a, 1e-13);
        let s = real(&[4.0, 2.0, 2.0, 5.0]);
        let l = cholesky(2, &s, 1e-12).unwrap();
        close(&l, &real(&[2.0, 0.0, 1.0, 2.0]), 1e-15);
        let b = real(&[1.0, 2.0, 3.0, 4.0, 5.0, 7.0]);
        let (q, s) = polar(3, 2, &svd(3, 2, &b).unwrap());
        close(&times(&q, &s, 3, 2, 2), &b, 1e-13);
        close(&times(&star(&q, 3, 2), &q, 2, 3, 2), &real(&[1.0, 0.0, 0.0, 1.0]), 1e-13);
    }

    #[test]
    fn shadows_with_a_weight() {
        // (2, 0) の (1, 1) への影: ふつうは (1, 1)、重み diag(3, 1) では 6/4 倍の (3/2, 3/2)
        let (u, v) = (whole(&[2, 0]), [whole(&[1, 1]), whole(&[2, 2])]);
        assert_eq!(project(&u, &v, &standard, 0.0).unwrap(), whole(&[1, 1]));
        assert_eq!(project(&u, &v, &table(&whole(&[3, 0, 0, 1]), 2), 0.0).unwrap(), [q(3, 2), q(3, 2)]);
        assert_eq!(project(&u, &[whole(&[0, 0])], &standard, 0.0).unwrap(), whole(&[0, 0]));
    }

    #[test]
    fn hermitian_eigenvectors() {
        // (2, i; −i, 2) は 3 と 1
        let a = [C(2.0, 0.0), C(0.0, 1.0), C(0.0, -1.0), C(2.0, 0.0)];
        let (d, v) = hermitian_eigen(2, &a).unwrap();
        assert!((d[0] - 3.0).abs() < 1e-14 && (d[1] - 1.0).abs() < 1e-14);
        let av = times(&a, &v, 2, 2, 2);
        close(&av, &(0..4).map(|k| C(v[k].0 * d[k % 2], v[k].1 * d[k % 2])).collect::<Vec<_>>(), 1e-14);
    }

    #[test]
    fn small_pivots_spoil_the_answer() {
        // 0.0001x + y = 1、x + y = 2 を 3 桁で。枢軸を選ばないと x = 0、選ぶと x = y = 1
        let (a, b) = ([0.0001, 1.0, 1.0, 1.0], [1.0, 2.0]);
        assert_eq!(rounded_solve(2, &a, &b, 3, false).unwrap(), [0.0, 1.0]);
        assert_eq!(rounded_solve(2, &a, &b, 3, true).unwrap(), [1.0, 1.0]);
        assert_eq!(rounded_solve(2, &[0.0, 1.0, 1.0, 0.0], &[2.0, 3.0], 3, false), None);
        assert_eq!(rounded_solve(2, &[0.0, 1.0, 1.0, 0.0], &[2.0, 3.0], 3, true).unwrap(), [3.0, 2.0]);
        assert_eq!((round_to(1.2345, 3), round_to(-98765.0, 2), round_to(0.0, 3)), (1.23, -99000.0, 0.0));
    }

    #[test]
    fn iterations_settle_or_not() {
        let a = [2.0, 1.0, 1.0, 2.0];
        let mut v = vec![1.0, 0.0];
        let mut r = 0.0;
        for _ in 0..40 {
            (v, r) = power_step(2, &a, &v).unwrap();
        }
        assert!((r - 3.0).abs() < 1e-12 && (v[0] - v[1]).abs() < 1e-12);
        assert_eq!(power_step(2, &[0.0; 4], &[1.0, 0.0]), None);
        // 4x + y = 6、x + 3y = 7（答え (1, 2)）。ザイデルの方が速い
        let (a, b) = ([4.0, 1.0, 1.0, 3.0], [6.0, 7.0]);
        let (mut x, mut y) = (vec![0.0, 0.0], vec![0.0, 0.0]);
        for _ in 0..8 {
            x = relax_step(2, &a, &b, &x, false).unwrap();
            y = relax_step(2, &a, &b, &y, true).unwrap();
        }
        let gap = |v: &[f64]| (v[0] - 1.0f64).hypot(v[1] - 2.0);
        assert!(gap(&y) < gap(&x) && gap(&x) < 1e-3);
        assert_eq!(relax_step(2, &[0.0, 1.0, 1.0, 0.0], &b, &[0.0, 0.0], false), None);
    }
}
