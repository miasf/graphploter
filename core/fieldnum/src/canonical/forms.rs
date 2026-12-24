//! 標準形: スミス・エルミート・有理標準形・ジョルダン鎖。どれも、変換の行列も返す（掛け戻して確かめられるように）。

use super::{apply, identity, kernel, mul, rank, rref, trim, Euclid, Field, Mat, Polys, Ring};

/// スミス標準形 $UMV=D$（D は対角で $d_1\mid d_2\mid\cdots$、U・V は逆行列も同じ環に入る）
pub struct Smith<E> {
    pub d: Mat<E>,
    pub u: Mat<E>,
    pub v: Mat<E>,
    /// $U^{-1}$
    pub u_inv: Mat<E>,
}

impl<E: Clone> Smith<E> {
    /// 対角の並び（0 も）
    pub fn diagonal(&self) -> Vec<E> {
        (0..self.d.rows.min(self.d.cols)).map(|i| self.d.at(i, i).clone()).collect()
    }
}

/// 行 i に行 k の c 倍を足す
fn add_row<R: Ring>(r: &R, m: &mut Mat<R::E>, i: usize, k: usize, c: &R::E) {
    for j in 0..m.cols {
        if !r.is_zero(m.at(k, j)) {
            m.a[i * m.cols + j] = r.add(m.at(i, j), &r.mul(c, m.at(k, j)));
        }
    }
}

/// 列 j に列 k の c 倍を足す
fn add_col<R: Ring>(r: &R, m: &mut Mat<R::E>, j: usize, k: usize, c: &R::E) {
    for i in 0..m.rows {
        if !r.is_zero(m.at(i, k)) {
            m.a[i * m.cols + j] = r.add(m.at(i, j), &r.mul(m.at(i, k), c));
        }
    }
}

fn swap_rows<E>(m: &mut Mat<E>, i: usize, k: usize) {
    for j in 0..m.cols {
        m.a.swap(i * m.cols + j, k * m.cols + j);
    }
}

fn swap_cols<E>(m: &mut Mat<E>, j: usize, k: usize) {
    for i in 0..m.rows {
        m.a.swap(i * m.cols + j, i * m.cols + k);
    }
}

/// スミス標準形（仕事の量を使い切ったら None）
pub fn smith<R: Euclid>(r: &R, m: &Mat<R::E>) -> Option<Smith<R::E>> {
    let mut d = m.clone();
    let (mut u, mut v, mut w) = (identity(r, m.rows), identity(r, m.cols), identity(r, m.rows));
    for t in 0..m.rows.min(m.cols) {
        loop {
            if r.stopped() {
                return None;
            }
            // 残りの中で、いちばん小さい 0 でない成分を角へ
            let mut best: Option<(usize, usize)> = None;
            for i in t..m.rows {
                for j in t..m.cols {
                    if !r.is_zero(d.at(i, j)) && best.is_none_or(|(p, q)| r.smaller(d.at(i, j), d.at(p, q))) {
                        best = Some((i, j));
                    }
                }
            }
            let Some((i, j)) = best else { return Some(Smith { d, u, v, u_inv: w }) };
            swap_rows(&mut d, i, t);
            swap_rows(&mut u, i, t);
            swap_cols(&mut w, i, t);
            swap_cols(&mut d, j, t);
            swap_cols(&mut v, j, t);
            let corner = d.at(t, t).clone();
            let mut clean = true;
            for i in t + 1..m.rows {
                if r.is_zero(d.at(i, t)) {
                    continue;
                }
                let q = r.divrem(d.at(i, t), &corner).0;
                let c = r.neg(&q);
                add_row(r, &mut d, i, t, &c);
                add_row(r, &mut u, i, t, &c);
                add_col(r, &mut w, t, i, &q);
                clean &= r.is_zero(d.at(i, t));
            }
            for j in t + 1..m.cols {
                if r.is_zero(d.at(t, j)) {
                    continue;
                }
                let c = r.neg(&r.divrem(d.at(t, j), &corner).0);
                add_col(r, &mut d, j, t, &c);
                add_col(r, &mut v, j, t, &c);
                clean &= r.is_zero(d.at(t, j));
            }
            if !clean {
                continue;
            }
            // 残りの成分を割り切らなければ、その行を足してやり直す（角が小さくなる）
            let odd = (t + 1..m.rows).find(|&i| (t + 1..m.cols).any(|j| !r.is_zero(d.at(i, j)) && !r.is_zero(&r.divrem(d.at(i, j), &corner).1)));
            let Some(i) = odd else { break };
            add_row(r, &mut d, t, i, &r.one());
            add_row(r, &mut u, t, i, &r.one());
            add_col(r, &mut w, i, t, &r.neg(&r.one()));
        }
        let (unit, back) = r.unit(d.at(t, t));
        for j in 0..m.cols {
            d.a[t * m.cols + j] = r.mul(&unit, d.at(t, j));
        }
        for j in 0..m.rows {
            u.a[t * m.rows + j] = r.mul(&unit, u.at(t, j));
            w.a[j * m.rows + t] = r.mul(w.at(j, t), &back);
        }
    }
    Some(Smith { d, u, v, u_inv: w })
}

/// 行のエルミート標準形 $UM=H$（階段の形で、主成分は代表の形、主成分の上は主成分で割った余り）: (U, H)
pub fn hermite<R: Euclid>(r: &R, m: &Mat<R::E>) -> Option<(Mat<R::E>, Mat<R::E>)> {
    let (mut h, mut u) = (m.clone(), identity(r, m.rows));
    let mut t = 0;
    for c in 0..m.cols {
        if t == m.rows {
            break;
        }
        // この列の t 行目から下を、互除法で 1 つにする
        loop {
            if r.stopped() {
                return None;
            }
            let mut best: Option<usize> = None;
            let mut count = 0;
            for i in t..m.rows {
                if !r.is_zero(h.at(i, c)) {
                    count += 1;
                    if best.is_none_or(|p| r.smaller(h.at(i, c), h.at(p, c))) {
                        best = Some(i);
                    }
                }
            }
            let Some(p) = best else { break };
            swap_rows(&mut h, p, t);
            swap_rows(&mut u, p, t);
            if count == 1 {
                break;
            }
            for i in t + 1..m.rows {
                if !r.is_zero(h.at(i, c)) {
                    let q = r.neg(&r.divrem(h.at(i, c), h.at(t, c)).0);
                    add_row(r, &mut h, i, t, &q);
                    add_row(r, &mut u, i, t, &q);
                }
            }
        }
        if r.is_zero(h.at(t, c)) {
            continue;
        }
        let unit = r.unit(h.at(t, c)).0;
        for j in 0..m.cols {
            h.a[t * m.cols + j] = r.mul(&unit, h.at(t, j));
        }
        for j in 0..m.rows {
            u.a[t * m.rows + j] = r.mul(&unit, u.at(t, j));
        }
        for i in 0..t {
            let q = r.neg(&r.divrem(h.at(i, c), h.at(t, c)).0);
            if !r.is_zero(&q) {
                add_row(r, &mut h, i, t, &q);
                add_row(r, &mut u, i, t, &q);
            }
        }
        t += 1;
    }
    Some((u, h))
}

/// 有理標準形 $AP=PC$（C は不変因子 $d_1\mid d_2\mid\cdots$ の同伴行列を対角に並べたもの）
pub struct Rational<E> {
    /// 1 でない不変因子（モニック。係数は低い次数から）
    pub factors: Vec<Vec<E>>,
    pub p: Mat<E>,
    pub c: Mat<E>,
}

/// 有理標準形。$tI-A$ のスミス標準形 $U(tI-A)V=D$ から、$U^{-1}$ の列が巡回部分空間の生成元を与える
/// （$K\[t\]^n/(tI-A)K\[t\]^n\simeq K^n$ で、$t$ は A を掛けること）
pub fn rational<F: Field>(f: &F, a: &Mat<F::E>) -> Option<Rational<F::E>> {
    let n = a.rows;
    let entries = (0..n * n).map(|k| if k / n == k % n { vec![f.neg(&a.a[k]), f.one()] } else { trim(f, vec![f.neg(&a.a[k])]) }).collect();
    let s = smith(&Polys(f), &Mat { rows: n, cols: n, a: entries })?;
    let mut factors = Vec::new();
    let mut cols: Vec<Vec<F::E>> = Vec::new();
    let mut c = Mat { rows: n, cols: n, a: vec![f.zero(); n * n] };
    for (i, d) in s.diagonal().into_iter().enumerate().filter(|(_, d)| d.len() > 1) {
        // 生成元 Σ_j (U⁻¹)_{ji}(A) e_j
        let top = (0..n).map(|j| s.u_inv.at(j, i).len()).max().unwrap_or(0);
        let mut g = vec![f.zero(); n];
        for k in (0..top).rev() {
            g = apply(f, a, &g);
            for (j, x) in g.iter_mut().enumerate() {
                if let Some(e) = s.u_inv.at(j, i).get(k) {
                    *x = f.add(x, e);
                }
            }
        }
        let (at, len) = (cols.len(), d.len() - 1);
        for k in 0..len {
            if k > 0 {
                c.a[(at + k) * n + at + k - 1] = f.one();
            }
            c.a[(at + k) * n + at + len - 1] = f.neg(&d[k]);
            cols.push(g.clone());
            g = apply(f, a, &g);
        }
        factors.push(d);
    }
    Some(Rational { factors, p: Mat::of_cols(&cols), c })
}

/// 核の次元の列 $\dim\ker N,\dim\ker N^2,\ldots$（増えなくなるまで。最後の値は 1 度だけ）
pub fn nullities<F: Field>(f: &F, n: &Mat<F::E>) -> Vec<usize> {
    let mut out = vec![n.cols - rank(f, n)];
    let mut p = n.clone();
    loop {
        p = mul(f, &p, n);
        let k = n.cols - rank(f, &p);
        if k == out[out.len() - 1] {
            return out;
        }
        out.push(k);
    }
}

/// 固有値 λ（$N=A-\lambda I$）の一般固有空間の、ジョルダン鎖。長い鎖から。鎖は \[固有ベクトル $N^{j-1}c$, …, $c$\]
pub fn jordan_basis<F: Field>(f: &F, n: &Mat<F::E>) -> Vec<Vec<Vec<F::E>>> {
    let mut kers: Vec<Vec<Vec<F::E>>> = vec![Vec::new(), kernel(f, n)];
    let mut p = n.clone();
    loop {
        p = mul(f, &p, n);
        let k = kernel(f, &p);
        if k.len() == kers[kers.len() - 1].len() {
            break;
        }
        kers.push(k);
    }
    let top = kers.len() - 1;
    // levels[j]: もう選んだ鎖の、高さ j のベクトル
    let mut levels: Vec<Vec<Vec<F::E>>> = vec![Vec::new(); top + 1];
    let mut chains = Vec::new();
    for j in (1..=top).rev() {
        let mut base = kers[j - 1].clone();
        base.extend(levels[j].iter().cloned());
        // [前のもの | 核の基底] の主成分の列のうち、後ろの側が新しい鎖の頭
        let old = base.len();
        base.extend(kers[j].iter().cloned());
        for head in rref(f, &Mat::of_cols(&base)).1.into_iter().filter(|&c| c >= old) {
            let mut chain = vec![base[head].clone()];
            for h in (1..j).rev() {
                let next = apply(f, n, &chain[chain.len() - 1]);
                levels[h].push(next.clone());
                chain.push(next);
            }
            chain.reverse();
            chains.push(chain);
        }
    }
    chains
}
