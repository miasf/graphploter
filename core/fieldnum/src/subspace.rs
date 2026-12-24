//! 部分空間の計算の芯（文書 37 の LN5）: 張る空間・和・共通部分・像・核・逆像・零化空間・商の座標・基底の延長・小行列式の行列 $\Lambda^kA$・$A\otimes B$。
//!
//! - 成分の種類も、空間の種類（数の組・多項式・行列）も知らない。元は、決まった基底での座標の行（長さ n）
//! - 部分空間は、行を簡約した階段形の基底で持つ（[`Span`]）。同じ空間なら基底も同じなので、`==` で比べてよい
//! - `None` は桁あふれ（計算が大きすぎる）。「無い」とは別

use crate::elimination::{det, kernel, reduce, solve, Arith, Goal, Grid};

/// $K^n$ の部分空間
#[derive(Debug, Clone, PartialEq)]
pub struct Span<E> {
    pub n: usize,
    /// 簡約した階段形の、0 でない行
    pub basis: Vec<Vec<E>>,
}

type Rows<E> = Vec<Vec<E>>;

fn grid<E: Clone + PartialEq>(rows: &[Vec<E>], n: usize) -> Grid<E> {
    Grid::new(rows.len(), n, rows.concat())
}

/// $\sum c_iv_i$
fn combine<F: Arith>(f: &F, c: &[F::E], rows: &[Vec<F::E>], n: usize) -> Option<Vec<F::E>> {
    let mut out = vec![f.zero(); n];
    for (c, v) in c.iter().zip(rows) {
        for (o, x) in out.iter_mut().zip(v) {
            *o = f.add(o, &f.mul(c, x)?)?;
        }
    }
    Some(out)
}

/// $Av$（`a` は行の順）
pub fn apply<F: Arith>(f: &F, a: &Grid<F::E>, v: &[F::E]) -> Option<Vec<F::E>> {
    (0..a.rows).map(|i| a.row(i).iter().zip(v).try_fold(f.zero(), |s, (x, y)| f.add(&s, &f.mul(x, y)?))).collect()
}

pub fn times<F: Arith>(f: &F, a: &Grid<F::E>, b: &Grid<F::E>) -> Option<Grid<F::E>> {
    let columns: Rows<F::E> = (0..b.cols).map(|j| apply(f, a, &b.column(j))).collect::<Option<_>>()?;
    Some(grid(&columns, a.rows).transpose())
}

impl<E: Clone + PartialEq + std::fmt::Debug> Span<E> {
    pub fn zero(n: usize) -> Span<E> {
        Span { n, basis: Vec::new() }
    }

    pub fn whole<F: Arith<E = E>>(f: &F, n: usize) -> Span<E> {
        let i = Grid::identity(f, n);
        Span { n, basis: (0..n).map(|k| i.row(k).to_vec()).collect() }
    }

    pub fn dim(&self) -> usize {
        self.basis.len()
    }

    /// 張る空間
    pub fn of<F: Arith<E = E>>(f: &F, rows: &[Vec<E>], n: usize) -> Option<Span<E>> {
        if rows.is_empty() || n == 0 {
            return Some(Span::zero(n));
        }
        let red = reduce(f, &grid(rows, n), n, Goal::Reduced)?;
        Some(Span { n, basis: (0..red.pivots.len()).map(|i| red.grid.row(i).to_vec()).collect() })
    }

    /// 1 次式 `rows` が全部 0 になる所
    pub fn vanishing<F: Arith<E = E>>(f: &F, rows: &[Vec<E>], n: usize) -> Option<Span<E>> {
        if rows.is_empty() {
            return Some(Span::whole(f, n));
        }
        if n == 0 {
            return Some(Span::zero(0));
        }
        let red = reduce(f, &grid(rows, n), n, Goal::Reduced)?;
        Span::of(f, &kernel(f, &red.grid, &red.pivots, n), n)
    }

    /// この空間で 0 になる 1 次式の全部（零化空間。双対の座標。ふつうの内積なら直交補空間と同じ座標）
    pub fn annihilator<F: Arith<E = E>>(&self, f: &F) -> Option<Span<E>> {
        Span::vanishing(f, &self.basis, self.n)
    }

    pub fn sum<F: Arith<E = E>>(&self, f: &F, o: &Span<E>) -> Option<Span<E>> {
        Span::of(f, &[self.basis.clone(), o.basis.clone()].concat(), self.n)
    }

    pub fn meet<F: Arith<E = E>>(&self, f: &F, o: &Span<E>) -> Option<Span<E>> {
        let rows = [self.annihilator(f)?.basis, o.annihilator(f)?.basis].concat();
        Span::vanishing(f, &rows, self.n)
    }

    /// `v` を、この空間の基底で割った余り（0 なら `v` は空間の元）。商の代表に使う
    pub fn residue<F: Arith<E = E>>(&self, f: &F, v: &[E]) -> Option<Vec<E>> {
        let mut out = v.to_vec();
        for b in &self.basis {
            let at = b.iter().position(|x| !f.is_zero(x))?;
            let k = f.neg(&out[at]);
            for (o, x) in out.iter_mut().zip(b) {
                *o = f.add(o, &f.mul(&k, x)?)?;
            }
        }
        Some(out)
    }

    pub fn has<F: Arith<E = E>>(&self, f: &F, v: &[E]) -> Option<bool> {
        Some(self.residue(f, v)?.iter().all(|x| f.is_zero(x)))
    }

    pub fn inside<F: Arith<E = E>>(&self, f: &F, o: &Span<E>) -> Option<bool> {
        for v in &self.basis {
            if !o.has(f, v)? {
                return Some(false);
            }
        }
        Some(true)
    }

    /// 写像 `a`（行が値の成分）の像
    pub fn image<F: Arith<E = E>>(&self, f: &F, a: &Grid<E>) -> Option<Span<E>> {
        Span::of(f, &self.basis.iter().map(|v| apply(f, a, v)).collect::<Option<Vec<_>>>()?, a.rows)
    }

    /// 写像 `a` の逆像
    pub fn preimage<F: Arith<E = E>>(&self, f: &F, a: &Grid<E>) -> Option<Span<E>> {
        let t = a.transpose();
        Span::vanishing(f, &self.annihilator(f)?.basis.iter().map(|w| apply(f, &t, w)).collect::<Option<Vec<_>>>()?, a.cols)
    }

    /// この空間の基底に、`o` の基底から足して、`o` の基底にするベクトル（足した分だけ。`o` ⊇ self のとき、商 `o`/self の基底の代表）
    pub fn extend<F: Arith<E = E>>(&self, f: &F, o: &Span<E>) -> Option<Rows<E>> {
        let (mut now, mut out) = (self.clone(), Vec::new());
        for v in &o.basis {
            if !now.has(f, v)? {
                out.push(v.clone());
                now = Span::of(f, &[now.basis, vec![v.clone()]].concat(), self.n)?;
            }
        }
        Some(out)
    }
}

/// 並び `basis` での `v` の座標。並びが独立でなければ `Err(true)`、張る空間に無ければ `Err(false)`
pub fn coordinates<F: Arith>(f: &F, basis: &[Vec<F::E>], v: &[F::E]) -> Option<Result<Vec<F::E>, bool>> {
    if basis.is_empty() {
        return Some(if v.iter().all(|x| f.is_zero(x)) { Ok(Vec::new()) } else { Err(false) });
    }
    let s = solve(f, &grid(basis, v.len()).transpose(), &Grid::new(v.len(), 1, v.to_vec()))?;
    Some(match s.particular {
        _ if !s.kernel.is_empty() => Err(true),
        Some(x) => Ok(x.a),
        None => Err(false),
    })
}

/// 1 次関係の空間 $\{c\mid\sum c_jv_j=0\}$
pub fn relations<F: Arith>(f: &F, v: &[Vec<F::E>], n: usize) -> Option<Span<F::E>> {
    let t = grid(v, n).transpose();
    Span::vanishing(f, &(0..n).map(|i| t.row(i).to_vec()).collect::<Vec<_>>(), v.len())
}

/// 写像 `a` の、基底 `from`・`to` での表現行列（列が $[T(b_j)]_{to}$）。どちらかが基底でないか、値が `to` の張る空間を出れば、その理由の番号
/// （0: `from` が基底でない、1: `to` が基底でない）
pub fn represent<F: Arith>(f: &F, a: &Grid<F::E>, from: &[Vec<F::E>], to: &[Vec<F::E>]) -> Option<Result<Grid<F::E>, usize>> {
    for (k, (b, n)) in [(from, a.cols), (to, a.rows)].into_iter().enumerate() {
        if b.len() != n || Span::of(f, b, n)?.dim() != n {
            return Some(Err(k));
        }
    }
    let mut columns = Vec::new();
    for b in from {
        match coordinates(f, to, &apply(f, a, b)?)? {
            Ok(c) => columns.push(c),
            Err(_) => return Some(Err(1)),
        }
    }
    Some(Ok(grid(&columns, to.len()).transpose()))
}

/// 双対基底（行 i が $b_i^*$ の係数。$b_i^*(b_j)=\delta_{ij}$）。基底でなければ None
pub fn dual_basis<F: Arith>(f: &F, basis: &[Vec<F::E>]) -> Option<Option<Rows<F::E>>> {
    let n = basis.len();
    if basis.iter().any(|b| b.len() != n) || Span::of(f, basis, n)?.dim() != n {
        return Some(None);
    }
    // 列が b_j の行列 B の逆の行
    let s = solve(f, &grid(basis, n).transpose(), &Grid::identity(f, n))?;
    Some(s.particular.map(|x| (0..n).map(|i| x.row(i).to_vec()).collect()))
}

/// 0, …, n−1 から k 個を選んだ、小さい順の組の全部（辞書順）
pub fn choices(n: usize, k: usize) -> Vec<Vec<usize>> {
    if k > n {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut at: Vec<usize> = (0..k).collect();
    loop {
        out.push(at.clone());
        let Some(i) = (0..k).rev().find(|&i| at[i] < n - k + i) else { return out };
        at[i] += 1;
        for j in i + 1..k {
            at[j] = at[j - 1] + 1;
        }
    }
}

/// $\Lambda^kA$: 行と列を k 個ずつ選んだ小行列式を、辞書順に並べた行列
pub fn wedge_power<F: Arith>(f: &F, a: &Grid<F::E>, k: usize) -> Option<Grid<F::E>> {
    let (rows, cols) = (choices(a.rows, k), choices(a.cols, k));
    let mut out = Vec::new();
    for r in &rows {
        for c in &cols {
            let minor = Grid::new(k, k, r.iter().flat_map(|i| c.iter().map(move |j| a.at(*i, *j).clone())).collect());
            out.push(if k == 0 { f.one() } else { det(f, &minor)? });
        }
    }
    Some(Grid::new(rows.len(), cols.len(), out))
}

/// $v_1\wedge\cdots\wedge v_k$ の座標（組の辞書順）
pub fn wedge<F: Arith>(f: &F, v: &[Vec<F::E>]) -> Option<Vec<F::E>> {
    let n = v.first()?.len();
    Some(wedge_power(f, &grid(v, n), v.len())?.a)
}

pub fn combination<F: Arith>(f: &F, c: &[F::E], rows: &[Vec<F::E>], n: usize) -> Option<Vec<F::E>> {
    combine(f, c, rows, n)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elimination::Mod;

    struct Pick(u64);

    impl Pick {
        fn below(&mut self, n: usize) -> usize {
            self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((self.0 >> 33) % n as u64) as usize
        }

        fn rows(&mut self, k: usize, n: usize, p: u64) -> Vec<Vec<u64>> {
            (0..k).map(|_| (0..n).map(|_| self.below(p as usize) as u64).collect()).collect()
        }
    }

    /// $\mathbb F_p^n$ の元の全部
    fn all(n: usize, p: u64) -> Vec<Vec<u64>> {
        (0..(p as usize).pow(n as u32)).map(|mut k| (0..n).map(|_| { let r = k as u64 % p; k /= p as usize; r }).collect()).collect()
    }

    /// 係数を全部入れて作った、張る空間の元
    fn listed(f: &Mod, rows: &[Vec<u64>], n: usize) -> Vec<Vec<u64>> {
        let mut out: Vec<Vec<u64>> = all(rows.len(), f.0).iter().map(|c| combine(f, c, rows, n).unwrap()).collect();
        out.sort();
        out.dedup();
        out
    }

    fn elements(f: &Mod, s: &Span<u64>) -> Vec<Vec<u64>> {
        let out = listed(f, &s.basis, s.n);
        assert_eq!(out.len(), (f.0 as usize).pow(s.dim() as u32), "基底が独立でない");
        out
    }

    /// $\mathbb F_2$・$\mathbb F_3$ の元を全部並べた答えと比べる
    #[test]
    fn spaces_agree_with_listing_every_element() {
        let mut r = Pick(7);
        for round in 0..160 {
            let f = Mod(if round % 2 == 0 { 2 } else { 3 });
            let n = 2 + r.below(3);
            let (i, j) = (r.below(4), r.below(4));
            let (a, b) = (r.rows(i, n, f.0), r.rows(j, n, f.0));
            let (u, w) = (Span::of(&f, &a, n).unwrap(), Span::of(&f, &b, n).unwrap());
            let (lu, lw) = (listed(&f, &a, n), listed(&f, &b, n));
            assert_eq!(elements(&f, &u), lu);
            assert_eq!(elements(&f, &u.meet(&f, &w).unwrap()), lu.iter().filter(|v| lw.contains(v)).cloned().collect::<Vec<_>>());
            assert_eq!(elements(&f, &u.sum(&f, &w).unwrap()), listed(&f, &[a.clone(), b.clone()].concat(), n));
            assert_eq!(u.inside(&f, &w).unwrap(), lu.iter().all(|v| lw.contains(v)));
            let dot = |x: &[u64], y: &[u64]| x.iter().zip(y).map(|(a, b)| a * b).sum::<u64>() % f.0;
            let zero: Vec<_> = { let mut v: Vec<_> = all(n, f.0).into_iter().filter(|x| lu.iter().all(|y| dot(x, y) == 0)).collect(); v.sort(); v };
            assert_eq!(elements(&f, &u.annihilator(&f).unwrap()), zero);
            // 写像の像・逆像
            let m = 1 + r.below(3);
            let t = Grid::new(m, n, r.rows(m, n, f.0).concat());
            let mut image: Vec<_> = lu.iter().map(|v| apply(&f, &t, v).unwrap()).collect();
            image.sort();
            image.dedup();
            assert_eq!(elements(&f, &u.image(&f, &t).unwrap()), image);
            let k = r.below(3);
            let target = Span::of(&f, &r.rows(k, m, f.0), m).unwrap();
            let into = elements(&f, &target);
            let mut back: Vec<_> = all(n, f.0).into_iter().filter(|v| into.contains(&apply(&f, &t, v).unwrap())).collect();
            back.sort();
            assert_eq!(elements(&f, &target.preimage(&f, &t).unwrap()), back);
            // 基底の延長
            let big = u.sum(&f, &w).unwrap();
            let more = u.extend(&f, &big).unwrap();
            assert_eq!(more.len(), big.dim() - u.dim());
            assert_eq!(Span::of(&f, &[u.basis.clone(), more].concat(), n).unwrap(), big);
            // 1 次関係
            if !a.is_empty() {
                let mut free: Vec<_> = all(a.len(), f.0).into_iter().filter(|c| combine(&f, c, &a, n).unwrap().iter().all(|x| *x == 0)).collect();
                free.sort();
                assert_eq!(elements(&f, &relations(&f, &a, n).unwrap()), free);
            }
        }
    }

    #[test]
    fn bases_and_representations() {
        let f = Mod(101);
        let mut r = Pick(3);
        for _ in 0..60 {
            let (n, m) = (1 + r.below(4), 1 + r.below(4));
            let a = Grid::new(m, n, r.rows(m, n, f.0).concat());
            let (from, to) = (r.rows(n, n, f.0), r.rows(m, m, f.0));
            let Ok(rep) = represent(&f, &a, &from, &to).unwrap() else { continue };
            // Q R = A P（P・Q は、列が基底の行列）
            let (p, q) = (grid(&from, n).transpose(), grid(&to, m).transpose());
            assert_eq!(times(&f, &q, &rep).unwrap(), times(&f, &a, &p).unwrap());
            let dual = dual_basis(&f, &from).unwrap().unwrap();
            assert_eq!(times(&f, &grid(&dual, n), &p).unwrap(), Grid::identity(&f, n));
        }
        // 基底でない並び
        let a = Grid::new(2, 2, vec![1, 0, 0, 1]);
        assert_eq!(represent(&f, &a, &[vec![1, 2], vec![2, 4]], &[vec![1, 0], vec![0, 1]]).unwrap(), Err(0));
        assert_eq!(represent(&f, &a, &[vec![1, 0], vec![0, 1]], &[vec![1, 0]]).unwrap(), Err(1));
        assert_eq!(dual_basis(&f, &[vec![1, 2], vec![2, 4]]).unwrap(), None);
        assert_eq!(coordinates(&f, &[vec![1, 1, 0]], &[0, 0, 1]).unwrap(), Err(false));
        assert_eq!(coordinates(&f, &[vec![1, 1], vec![2, 2]], &[3, 3]).unwrap(), Err(true));
    }

    /// $\Lambda^k(AB)=\Lambda^kA\,\Lambda^kB$（コーシー・ビネ）と、入れ替えの符号
    #[test]
    fn wedges() {
        let f = Mod(101);
        let mut r = Pick(11);
        for _ in 0..40 {
            let (l, m, n) = (1 + r.below(4), 1 + r.below(4), 1 + r.below(4));
            let (a, b) = (Grid::new(l, m, r.rows(l, m, 101).concat()), Grid::new(m, n, r.rows(m, n, 101).concat()));
            for k in 0..=l.min(m).min(n) {
                let left = wedge_power(&f, &times(&f, &a, &b).unwrap(), k).unwrap();
                assert_eq!(left, times(&f, &wedge_power(&f, &a, k).unwrap(), &wedge_power(&f, &b, k).unwrap()).unwrap());
            }
        }
        // (1,2,0)∧(0,1,3): e₁₂ = 1, e₁₃ = 3, e₂₃ = 6
        assert_eq!(wedge(&f, &[vec![1, 2, 0], vec![0, 1, 3]]).unwrap(), [1, 3, 6]);
        assert_eq!(wedge(&f, &[vec![0, 1, 3], vec![1, 2, 0]]).unwrap(), [100, 98, 95]);
        assert_eq!(choices(4, 2).len(), 6);
        assert!(choices(2, 3).is_empty());
    }
}
