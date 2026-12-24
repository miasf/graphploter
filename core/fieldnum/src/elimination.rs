//! 掃き出し（文書 37 の LN3）: 行の操作の記録・階段形・$PA=LU$・$LDL^{\mathsf T}$・階数分解 $A=CR$・左逆と右逆・$Ax=b$。
//!
//! 成分の種類を知らない: 足し算・掛け算・割り算・0 の判定を [`Arith`] から借りる。有理数は core の大きな分数、
//! $\mathbb F_p$ は [`Mod`]、小数は [`Floats`]（許す誤差つき。答えは近似）。文字の入った行列は、割った文字が 0 の場合を
//! 分けるので別の道（[`letters`]）。
//!
//! - 操作の列（[`Step`]）を順に当てれば、いつでも終わりの行列になる。途中の行列・基本行列・$\det$ の倍率は、列から作る（別に計算しない）
//! - `None` は桁あふれ（計算が大きすぎる）。「無い」とは別

pub mod letters;

/// 成分の計算。桁があふれたら None
pub trait Arith {
    type E: Clone + PartialEq + std::fmt::Debug;
    fn zero(&self) -> Self::E;
    fn one(&self) -> Self::E;
    fn add(&self, a: &Self::E, b: &Self::E) -> Option<Self::E>;
    fn mul(&self, a: &Self::E, b: &Self::E) -> Option<Self::E>;
    /// a/b（b は 0 でない）
    fn div(&self, a: &Self::E, b: &Self::E) -> Option<Self::E>;
    fn neg(&self, a: &Self::E) -> Self::E;
    fn is_zero(&self, a: &Self::E) -> bool;
    /// ピボットの好み（大きいほど先に選ぶ。0 でない成分だけが渡る）。正確な計算なら ±1 を先に、小数なら絶対値
    fn weight(&self, a: &Self::E) -> f64;
}

/// 行列（行の順）
#[derive(Debug, Clone, PartialEq)]
pub struct Grid<E> {
    pub rows: usize,
    pub cols: usize,
    pub a: Vec<E>,
}

impl<E: Clone + PartialEq> Grid<E> {
    pub fn new(rows: usize, cols: usize, a: Vec<E>) -> Grid<E> {
        assert_eq!(a.len(), rows * cols);
        Grid { rows, cols, a }
    }

    pub fn at(&self, i: usize, j: usize) -> &E {
        &self.a[i * self.cols + j]
    }

    fn set(&mut self, i: usize, j: usize, v: E) {
        self.a[i * self.cols + j] = v;
    }

    pub fn row(&self, i: usize) -> &[E] {
        &self.a[i * self.cols..(i + 1) * self.cols]
    }

    pub fn column(&self, j: usize) -> Vec<E> {
        (0..self.rows).map(|i| self.at(i, j).clone()).collect()
    }

    pub fn identity(f: &impl Arith<E = E>, n: usize) -> Grid<E> {
        Grid { rows: n, cols: n, a: (0..n * n).map(|k| if k / n == k % n { f.one() } else { f.zero() }).collect() }
    }

    pub fn transpose(&self) -> Grid<E> {
        Grid { rows: self.cols, cols: self.rows, a: (0..self.cols).flat_map(|j| self.column(j)).collect() }
    }

    /// 列を選んで並べた行列
    pub fn pick(&self, cols: &[usize]) -> Grid<E> {
        Grid { rows: self.rows, cols: cols.len(), a: (0..self.rows).flat_map(|i| cols.iter().map(move |&j| self.at(i, j).clone())).collect() }
    }

    /// 上から k 行
    pub fn top(&self, k: usize) -> Grid<E> {
        Grid { rows: k, cols: self.cols, a: self.a[..k * self.cols].to_vec() }
    }

    /// 右に並べた $[A\mid B]$（行の数が同じとき）
    pub fn beside(&self, o: &Grid<E>) -> Grid<E> {
        assert_eq!(self.rows, o.rows);
        Grid { rows: self.rows, cols: self.cols + o.cols, a: (0..self.rows).flat_map(|i| self.row(i).iter().chain(o.row(i)).cloned()).collect() }
    }

    pub fn times(&self, f: &impl Arith<E = E>, o: &Grid<E>) -> Option<Grid<E>> {
        assert_eq!(self.cols, o.rows);
        let mut a = Vec::with_capacity(self.rows * o.cols);
        for i in 0..self.rows {
            for j in 0..o.cols {
                let mut s = f.zero();
                for k in 0..self.cols {
                    s = f.add(&s, &f.mul(self.at(i, k), o.at(k, j))?)?;
                }
                a.push(s);
            }
        }
        Some(Grid { rows: self.rows, cols: o.cols, a })
    }
}

/// 行の操作 1 つ（行の番号は 0 から）
#[derive(Debug, Clone, PartialEq)]
pub enum Step<E> {
    /// 2 つの行を入れ替える
    Swap(usize, usize),
    /// 行を c 倍する（c は 0 でない）
    Scale(usize, E),
    /// 行 `to` に、行 `from` の c 倍を足す
    Add { to: usize, from: usize, c: E },
}

impl<E: Clone + PartialEq> Step<E> {
    /// 行列に当てる
    pub fn apply(&self, f: &impl Arith<E = E>, m: &mut Grid<E>) -> Option<()> {
        match self {
            Step::Swap(i, j) => (0..m.cols).for_each(|k| m.a.swap(i * m.cols + k, j * m.cols + k)),
            Step::Scale(i, c) => {
                for k in 0..m.cols {
                    let v = f.mul(m.at(*i, k), c)?;
                    m.set(*i, k, v);
                }
            }
            Step::Add { to, from, c } => {
                for k in 0..m.cols {
                    let v = f.add(m.at(*to, k), &f.mul(m.at(*from, k), c)?)?;
                    m.set(*to, k, v);
                }
            }
        }
        Some(())
    }

    /// 基本行列（左から掛けると、この操作になる）
    pub fn elementary(&self, f: &impl Arith<E = E>, n: usize) -> Option<Grid<E>> {
        let mut e = Grid::identity(f, n);
        self.apply(f, &mut e)?;
        Some(e)
    }

    /// $\det$ が何倍になるか
    pub fn factor(&self, f: &impl Arith<E = E>) -> E {
        match self {
            Step::Swap(i, j) if i != j => f.neg(&f.one()),
            Step::Scale(_, c) => c.clone(),
            _ => f.one(),
        }
    }

    /// 元に戻す操作
    pub fn undone(&self, f: &impl Arith<E = E>) -> Option<Step<E>> {
        Some(match self {
            Step::Swap(i, j) => Step::Swap(*i, *j),
            Step::Scale(i, c) => Step::Scale(*i, f.div(&f.one(), c)?),
            Step::Add { to, from, c } => Step::Add { to: *to, from: *from, c: f.neg(c) },
        })
    }

    /// 変わる行
    pub fn changed(&self) -> Vec<usize> {
        match self {
            Step::Swap(i, j) => vec![*i, *j],
            Step::Scale(i, _) => vec![*i],
            Step::Add { to, .. } => vec![*to],
        }
    }
}

/// どこまで掃き出すか
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Goal {
    /// 階段形（ピボットの下だけを 0 に。割り算をして 1 にはしない）
    Echelon,
    /// 簡約した階段形（ピボットを 1、その上も 0 に）。行列から 1 つに決まる
    Reduced,
}

/// 掃き出しの結果
#[derive(Debug, Clone)]
pub struct Reduction<E> {
    pub steps: Vec<Step<E>>,
    pub grid: Grid<E>,
    /// ピボットの列（上の行から順に）
    pub pivots: Vec<usize>,
}

/// 0 とみなす成分を、ちょうど 0 にする（小数の計算の残り）
fn settle<F: Arith>(f: &F, m: &mut Grid<F::E>, i: usize) {
    for k in 0..m.cols {
        if f.is_zero(m.at(i, k)) {
            m.set(i, k, f.zero());
        }
    }
}

/// `m` の初めの `lead` 列をピボットにして掃き出す（残りの列は右に並べた $b$・$I$）
pub fn reduce<F: Arith>(f: &F, m: &Grid<F::E>, lead: usize, goal: Goal) -> Option<Reduction<F::E>> {
    let mut out = Reduction { steps: Vec::new(), grid: m.clone(), pivots: Vec::new() };
    let go = |out: &mut Reduction<F::E>, s: Step<F::E>| -> Option<()> {
        s.apply(f, &mut out.grid)?;
        s.changed().into_iter().for_each(|i| settle(f, &mut out.grid, i));
        out.steps.push(s);
        Some(())
    };
    for c in 0..lead.min(m.cols) {
        let r = out.pivots.len();
        if r == m.rows {
            break;
        }
        // 同じ好みなら上の行（入れ替えない）
        let best = (r..m.rows).filter(|&i| !f.is_zero(out.grid.at(i, c))).fold(None, |b: Option<(usize, f64)>, i| {
            let w = f.weight(out.grid.at(i, c));
            if b.is_none_or(|(_, v)| w > v) { Some((i, w)) } else { b }
        });
        let Some((p, _)) = best else { continue };
        if p != r {
            go(&mut out, Step::Swap(r, p))?;
        }
        for i in r + 1..m.rows {
            if f.is_zero(out.grid.at(i, c)) {
                continue;
            }
            let k = f.neg(&f.div(out.grid.at(i, c), out.grid.at(r, c))?);
            go(&mut out, Step::Add { to: i, from: r, c: k })?;
            out.grid.set(i, c, f.zero());
        }
        out.pivots.push(c);
    }
    if goal == Goal::Reduced {
        for r in (0..out.pivots.len()).rev() {
            let c = out.pivots[r];
            if *out.grid.at(r, c) != f.one() {
                let k = f.div(&f.one(), out.grid.at(r, c))?;
                go(&mut out, Step::Scale(r, k))?;
                out.grid.set(r, c, f.one());
            }
            for i in 0..r {
                if f.is_zero(out.grid.at(i, c)) {
                    continue;
                }
                let k = f.neg(out.grid.at(i, c));
                go(&mut out, Step::Add { to: i, from: r, c: k })?;
                out.grid.set(i, c, f.zero());
            }
        }
    }
    Some(out)
}

pub fn rank<F: Arith>(f: &F, m: &Grid<F::E>) -> Option<usize> {
    Some(reduce(f, m, m.cols, Goal::Echelon)?.pivots.len())
}

/// 操作の全部の積 $E_k\cdots E_1$（`steps` の順に左から掛けたもの）
pub fn product<F: Arith>(f: &F, steps: &[Step<F::E>], n: usize) -> Option<Grid<F::E>> {
    let mut e = Grid::identity(f, n);
    for s in steps {
        s.apply(f, &mut e)?;
    }
    Some(e)
}

/// 行列式（階段形の対角の積を、操作の倍率で割り戻す）
pub fn det<F: Arith>(f: &F, m: &Grid<F::E>) -> Option<F::E> {
    assert_eq!(m.rows, m.cols);
    let red = reduce(f, m, m.cols, Goal::Echelon)?;
    if red.pivots.len() < m.rows {
        return Some(f.zero());
    }
    let mut d = f.one();
    for i in 0..m.rows {
        d = f.mul(&d, red.grid.at(i, i))?;
    }
    for s in &red.steps {
        d = f.div(&d, &s.factor(f))?;
    }
    Some(d)
}

// ---------------------------------------------------------------------------
// 分解
// ---------------------------------------------------------------------------

/// $PA=LU$。$L$ は対角が 1 の下三角（$m\times m$）、$U$ は階段形（$m\times n$）
#[derive(Debug, Clone)]
pub struct Lu<E> {
    /// $PA$ の i 行目は、$A$ の `perm[i]` 行目
    pub perm: Vec<usize>,
    pub l: Grid<E>,
    pub u: Grid<E>,
}

impl<E: Clone + PartialEq> Lu<E> {
    /// 置換の行列 $P$
    pub fn p(&self, f: &impl Arith<E = E>) -> Grid<E> {
        let n = self.perm.len();
        Grid { rows: n, cols: n, a: (0..n * n).map(|k| if self.perm[k / n] == k % n { f.one() } else { f.zero() }).collect() }
    }

    /// 行を入れ替えたか
    pub fn swapped(&self) -> bool {
        self.perm.iter().enumerate().any(|(i, p)| i != *p)
    }
}

/// $PA=LU$（いつでもできる）
pub fn plu<F: Arith>(f: &F, m: &Grid<F::E>) -> Option<Lu<F::E>> {
    let n = m.rows;
    let mut perm: Vec<usize> = (0..n).collect();
    let mut l = Grid::identity(f, n);
    let red = reduce(f, m, m.cols, Goal::Echelon)?;
    for s in &red.steps {
        match s {
            Step::Swap(i, j) => {
                perm.swap(*i, *j);
                // その時までの倍率（i・j より左の列）も入れ替える
                for k in 0..(*i).min(*j) {
                    l.a.swap(i * n + k, j * n + k);
                }
            }
            Step::Add { to, from, c } => l.set(*to, *from, f.neg(c)),
            Step::Scale(..) => unreachable!("階段形では行を何倍にもしない"),
        }
    }
    Some(Lu { perm, l, u: red.grid })
}

/// 行を入れ替えない $A=LU$ が無いこと
#[derive(Debug, Clone, PartialEq)]
pub enum Missing {
    /// どんな下三角・上三角でも無い（`k`: 初めの k 行 k 列の階数の条件が破れる）
    Never(usize),
    /// 対角が 1 の $L$ では見つからなかった（無いとは言えない）
    Unknown,
}

/// 行を入れ替えない $A=LU$（$L$ は対角が 1）
pub fn lu<F: Arith>(f: &F, m: &Grid<F::E>) -> Option<Result<Lu<F::E>, Missing>> {
    // 列を飛ばす階段形の作り方と、対角だけをピボットにする作り方。0 の列では倍率の選び方が自由なので、どちらかで見つかることがある
    for stairs in [true, false] {
        let (mut u, mut l) = (m.clone(), Grid::identity(f, m.rows));
        let (mut r, mut stuck) = (0, false);
        for c in 0..m.cols {
            if r >= m.rows {
                break;
            }
            if f.is_zero(u.at(r, c)) {
                if (r + 1..m.rows).any(|i| !f.is_zero(u.at(i, c))) {
                    stuck = true;
                    break;
                }
                if !stairs {
                    r += 1;
                }
                continue;
            }
            for i in r + 1..m.rows {
                if f.is_zero(u.at(i, c)) {
                    continue;
                }
                let k = f.div(u.at(i, c), u.at(r, c))?;
                Step::Add { to: i, from: r, c: f.neg(&k) }.apply(f, &mut u)?;
                settle(f, &mut u, i);
                u.set(i, c, f.zero());
                l.set(i, r, k);
            }
            r += 1;
        }
        if !stuck {
            return Some(Ok(Lu { perm: (0..m.rows).collect(), l, u }));
        }
    }
    // L が正則とは限らない LU でも、初めの k 行・k 列の階数の和は、小行列の階数 + k を超えない（正方行列）
    if m.rows == m.cols {
        let all: Vec<usize> = (0..m.cols).collect();
        for k in 1..=m.rows {
            let (rows, cols) = (m.top(k), m.pick(&all[..k]));
            if rank(f, &rows)? + rank(f, &cols)? > rank(f, &rows.pick(&all[..k]))? + k {
                return Some(Err(Missing::Never(k)));
            }
        }
    }
    Some(Err(Missing::Unknown))
}

/// $A=LDL^{\mathsf T}$ が無い理由
#[derive(Debug, Clone, PartialEq)]
pub enum NoLdl {
    /// 対称でない（違う成分）
    NotSymmetric(usize, usize),
    /// k 段目で対角が 0 なのに、その下の i 行目が 0 でない
    ZeroPivot(usize, usize),
}

/// 対称な $A=LDL^{\mathsf T}$（$L$ は対角が 1 の下三角、$D$ は対角）。答えは $L$ と $D$ の対角
#[allow(clippy::type_complexity)]
pub fn ldl<F: Arith>(f: &F, m: &Grid<F::E>) -> Option<Result<(Grid<F::E>, Vec<F::E>), NoLdl>> {
    let n = m.rows;
    for i in 0..n {
        for j in 0..i {
            if !f.is_zero(&f.add(m.at(i, j), &f.neg(m.at(j, i)))?) {
                return Some(Err(NoLdl::NotSymmetric(i, j)));
            }
        }
    }
    let (mut s, mut l, mut d) = (m.clone(), Grid::identity(f, n), Vec::with_capacity(n));
    for k in 0..n {
        let p = s.at(k, k).clone();
        if f.is_zero(&p) {
            // 前の段の選び方によらず、残りの行列は 1 つに決まるので、ここで止まれば本当に無い
            if let Some(i) = (k + 1..n).find(|&i| !f.is_zero(s.at(i, k))) {
                return Some(Err(NoLdl::ZeroPivot(k, i)));
            }
            d.push(f.zero());
            continue;
        }
        for i in k + 1..n {
            let c = f.div(s.at(i, k), &p)?;
            for j in k..n {
                let v = f.add(s.at(i, j), &f.neg(&f.mul(&c, s.at(k, j))?))?;
                s.set(i, j, if f.is_zero(&v) { f.zero() } else { v });
            }
            l.set(i, k, c);
        }
        d.push(p);
    }
    Some(Ok((l, d)))
}

/// 階数分解 $A=CR$: $C$ は $A$ のピボットの列、$R$ は簡約した階段形の 0 でない行。零行列なら None の中身
#[allow(clippy::type_complexity)]
pub fn cr<F: Arith>(f: &F, m: &Grid<F::E>) -> Option<Option<(Grid<F::E>, Grid<F::E>)>> {
    let red = reduce(f, m, m.cols, Goal::Reduced)?;
    let r = red.pivots.len();
    Some((r > 0).then(|| (m.pick(&red.pivots), red.grid.top(r))))
}

/// 左逆 $BA=I_n$（列が独立なときだけ。1 つとは限らない。ピボットに使った行だけから作る）。無ければ None の中身
pub fn left_inverse<F: Arith>(f: &F, m: &Grid<F::E>) -> Option<Option<Grid<F::E>>> {
    let red = reduce(f, &m.beside(&Grid::identity(f, m.rows)), m.cols, Goal::Reduced)?;
    if red.pivots.len() < m.cols {
        return Some(None);
    }
    let right: Vec<usize> = (m.cols..m.cols + m.rows).collect();
    Some(Some(red.grid.top(m.cols).pick(&right)))
}

/// 右逆 $AB=I_m$（行が独立なときだけ）
pub fn right_inverse<F: Arith>(f: &F, m: &Grid<F::E>) -> Option<Option<Grid<F::E>>> {
    Some(left_inverse(f, &m.transpose())?.map(|b| b.transpose()))
}

// ---------------------------------------------------------------------------
// 連立方程式と、4 つの基本部分空間
// ---------------------------------------------------------------------------

/// $AX=B$ の答え
#[derive(Debug, Clone)]
pub struct Solution<E> {
    /// 特解（自由な変数を 0 にしたもの。$B$ の列ごと）。解が無ければ None
    pub particular: Option<Grid<E>>,
    /// 核の基底（自由な変数の 1 つを 1、ほかを 0 に）
    pub kernel: Vec<Vec<E>>,
    /// 解が無いとき: $y^{\mathsf T}A=0$ なのに $y^{\mathsf T}B\ne0$ となる行の組み合わせ $y$
    pub contradiction: Option<Vec<E>>,
    pub rank: usize,
    /// $\operatorname{rank}[A\mid B]$
    pub augmented: usize,
}

/// 簡約した階段形から、核の基底
pub fn kernel<F: Arith>(f: &F, red: &Grid<F::E>, pivots: &[usize], n: usize) -> Vec<Vec<F::E>> {
    (0..n)
        .filter(|j| !pivots.contains(j))
        .map(|j| {
            let mut v = vec![f.zero(); n];
            v[j] = f.one();
            for (r, &c) in pivots.iter().enumerate() {
                v[c] = f.neg(red.at(r, j));
            }
            v
        })
        .collect()
}

pub fn solve<F: Arith>(f: &F, a: &Grid<F::E>, b: &Grid<F::E>) -> Option<Solution<F::E>> {
    let (m, n) = (a.rows, a.cols);
    let red = reduce(f, &a.beside(b).beside(&Grid::identity(f, m)), n, Goal::Reduced)?;
    let r = red.pivots.len();
    let right: Vec<usize> = (n..n + b.cols).collect();
    let below = Grid::new(m - r, red.grid.cols, red.grid.a[r * red.grid.cols..].to_vec()).pick(&right);
    let broken = (r..m).find(|&i| right.iter().any(|&j| !f.is_zero(red.grid.at(i, j))));
    let particular = broken.is_none().then(|| {
        let mut x = Grid::new(n, b.cols, vec![f.zero(); n * b.cols]);
        for (i, &c) in red.pivots.iter().enumerate() {
            for k in 0..b.cols {
                x.set(c, k, red.grid.at(i, n + k).clone());
            }
        }
        x
    });
    Some(Solution {
        particular,
        kernel: kernel(f, &red.grid, &red.pivots, n),
        contradiction: broken.map(|i| red.grid.row(i)[n + b.cols..].to_vec()),
        rank: r,
        augmented: r + rank(f, &below)?,
    })
}

/// 4 つの基本部分空間の基底
#[derive(Debug, Clone)]
pub struct Subspaces<E> {
    /// 行空間（簡約した階段形の 0 でない行）
    pub rows: Vec<Vec<E>>,
    /// 核
    pub kernel: Vec<Vec<E>>,
    /// 列空間（元の行列のピボットの列）
    pub columns: Vec<Vec<E>>,
    /// 左の核 $\{y\mid y^{\mathsf T}A=0\}$
    pub left: Vec<Vec<E>>,
}

pub fn subspaces<F: Arith>(f: &F, m: &Grid<F::E>) -> Option<Subspaces<F::E>> {
    let red = reduce(f, m, m.cols, Goal::Reduced)?;
    let t = m.transpose();
    let side = reduce(f, &t, t.cols, Goal::Reduced)?;
    Some(Subspaces {
        rows: (0..red.pivots.len()).map(|i| red.grid.row(i).to_vec()).collect(),
        kernel: kernel(f, &red.grid, &red.pivots, m.cols),
        columns: red.pivots.iter().map(|&j| m.column(j)).collect(),
        left: kernel(f, &side.grid, &side.pivots, t.cols),
    })
}

// ---------------------------------------------------------------------------
// 成分の種類
// ---------------------------------------------------------------------------

/// p で割った余りの数 $\mathbb F_p$（p は素数）
#[derive(Debug, Clone, Copy)]
pub struct Mod(pub u64);

impl Arith for Mod {
    type E = u64;
    fn zero(&self) -> u64 {
        0
    }
    fn one(&self) -> u64 {
        1 % self.0
    }
    fn add(&self, a: &u64, b: &u64) -> Option<u64> {
        Some(((*a as u128 + *b as u128) % self.0 as u128) as u64)
    }
    fn mul(&self, a: &u64, b: &u64) -> Option<u64> {
        Some((*a as u128 * *b as u128 % self.0 as u128) as u64)
    }
    fn div(&self, a: &u64, b: &u64) -> Option<u64> {
        // b^(p−2)
        let (mut out, mut base, mut e) = (1u64 % self.0, *b, self.0 - 2);
        while e > 0 {
            if e & 1 == 1 {
                out = self.mul(&out, &base)?;
            }
            base = self.mul(&base, &base)?;
            e >>= 1;
        }
        self.mul(a, &out)
    }
    fn neg(&self, a: &u64) -> u64 {
        (self.0 - a) % self.0
    }
    fn is_zero(&self, a: &u64) -> bool {
        *a == 0
    }
    fn weight(&self, a: &u64) -> f64 {
        if *a == 1 { 1.0 } else { 0.0 }
    }
}

/// 小数（`tol` より小さい成分を 0 とみなす。答えは近似）
#[derive(Debug, Clone, Copy)]
pub struct Floats {
    pub tol: f64,
}

impl Floats {
    /// 成分の最大の絶対値 × `rel` を 0 の境目にする
    pub fn of(a: &[f64], rel: f64) -> Floats {
        Floats { tol: a.iter().fold(0.0f64, |s, v| s.max(v.abs())) * rel }
    }
}

impl Arith for Floats {
    type E = f64;
    fn zero(&self) -> f64 {
        0.0
    }
    fn one(&self) -> f64 {
        1.0
    }
    fn add(&self, a: &f64, b: &f64) -> Option<f64> {
        Some(a + b).filter(|v| v.is_finite())
    }
    fn mul(&self, a: &f64, b: &f64) -> Option<f64> {
        Some(a * b).filter(|v| v.is_finite())
    }
    fn div(&self, a: &f64, b: &f64) -> Option<f64> {
        Some(a / b).filter(|v| v.is_finite())
    }
    fn neg(&self, a: &f64) -> f64 {
        0.0 - a
    }
    fn is_zero(&self, a: &f64) -> bool {
        a.abs() <= self.tol
    }
    fn weight(&self, a: &f64) -> f64 {
        a.abs()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 決まった順の乱数
    pub(super) struct Pick(pub u64);

    impl Pick {
        pub(super) fn below(&mut self, n: usize) -> usize {
            self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((self.0 >> 33) % n as u64) as usize
        }
    }

    /// テスト用の分数
    #[derive(Clone, Copy)]
    pub(super) struct Q;

    fn gcd(a: i128, b: i128) -> i128 {
        if b == 0 { a.abs() } else { gcd(b, a % b) }
    }

    pub(super) fn q(n: i128, d: i128) -> (i128, i128) {
        let g = gcd(n, d) * d.signum();
        (n / g, d / g)
    }

    impl Arith for Q {
        type E = (i128, i128);
        fn zero(&self) -> Self::E {
            (0, 1)
        }
        fn one(&self) -> Self::E {
            (1, 1)
        }
        fn add(&self, a: &Self::E, b: &Self::E) -> Option<Self::E> {
            Some(q(a.0.checked_mul(b.1)?.checked_add(b.0.checked_mul(a.1)?)?, a.1.checked_mul(b.1)?))
        }
        fn mul(&self, a: &Self::E, b: &Self::E) -> Option<Self::E> {
            Some(q(a.0.checked_mul(b.0)?, a.1.checked_mul(b.1)?))
        }
        fn div(&self, a: &Self::E, b: &Self::E) -> Option<Self::E> {
            self.mul(a, &q(b.1, b.0))
        }
        fn neg(&self, a: &Self::E) -> Self::E {
            (-a.0, a.1)
        }
        fn is_zero(&self, a: &Self::E) -> bool {
            a.0 == 0
        }
        fn weight(&self, a: &Self::E) -> f64 {
            if a.0.abs() == 1 && a.1 == 1 { 1.0 } else { 0.0 }
        }
    }

    fn ints(rows: usize, cols: usize, v: &[i128]) -> Grid<(i128, i128)> {
        Grid::new(rows, cols, v.iter().map(|n| (*n, 1)).collect())
    }

    /// 成分が小さい、階数の落ちやすい行列
    fn random(r: &mut Pick, rows: usize, cols: usize) -> Grid<(i128, i128)> {
        let mut m = ints(rows, cols, &(0..rows * cols).map(|_| r.below(5) as i128 - 2).collect::<Vec<_>>());
        if rows > 1 && r.below(2) == 0 {
            for j in 0..cols {
                let v = m.at(0, j).0 * 2;
                m.set(rows - 1, j, (v, 1));
            }
        }
        m
    }

    /// 置換の和の行列式（掃き出しと別の道）
    fn by_permutations(m: &Grid<(i128, i128)>) -> (i128, i128) {
        fn go(m: &Grid<(i128, i128)>, i: usize, used: &mut Vec<usize>) -> (i128, i128) {
            if i == m.rows {
                let turns = (0..used.len()).flat_map(|b| (0..b).map(move |a| (a, b))).filter(|(a, b)| used[*a] > used[*b]).count();
                return (if turns % 2 == 0 { 1 } else { -1 }, 1);
            }
            let mut s = (0, 1);
            for j in 0..m.cols {
                if !used.contains(&j) {
                    used.push(j);
                    s = Q.add(&s, &Q.mul(m.at(i, j), &go(m, i + 1, used)).unwrap()).unwrap();
                    used.pop();
                }
            }
            s
        }
        go(m, 0, &mut Vec::new())
    }

    fn is_reduced(m: &Grid<(i128, i128)>, pivots: &[usize]) -> bool {
        pivots.windows(2).all(|w| w[0] < w[1])
            && (0..m.rows).all(|i| match pivots.get(i) {
                Some(&c) => (0..c).all(|j| m.at(i, j).0 == 0) && (0..m.rows).all(|k| *m.at(k, c) == if k == i { (1, 1) } else { (0, 1) }),
                None => m.row(i).iter().all(|v| v.0 == 0),
            })
    }

    #[test]
    fn reduced_form_of_a_known_matrix() {
        // 手計算: (1 2 1; 2 4 0; 3 6 1) → (1 2 0; 0 0 1; 0 0 0)
        let r = reduce(&Q, &ints(3, 3, &[1, 2, 1, 2, 4, 0, 3, 6, 1]), 3, Goal::Reduced).unwrap();
        assert_eq!(r.grid, ints(3, 3, &[1, 2, 0, 0, 0, 1, 0, 0, 0]));
        assert_eq!(r.pivots, [0, 2]);
    }

    #[test]
    fn one_is_taken_as_the_pivot() {
        // 1 列目の 1 は 3 行目。先に選べば分数が出ない
        let r = reduce(&Q, &ints(3, 3, &[3, 1, 2, 2, 5, 1, 1, 1, 1]), 3, Goal::Echelon).unwrap();
        assert_eq!(r.steps[0], Step::Swap(0, 2));
        // 1 が 2 つあれば上の行
        let r = reduce(&Q, &ints(2, 2, &[-1, 1, 1, 3]), 2, Goal::Echelon).unwrap();
        assert_eq!(r.steps, [Step::Add { to: 1, from: 0, c: (1, 1) }]);
    }

    #[test]
    fn steps_replay_to_the_result() {
        let mut r = Pick(7);
        for k in 0..400 {
            let m = random(&mut r, 1 + k % 4, 1 + k / 4 % 5);
            let red = reduce(&Q, &m, m.cols, Goal::Reduced).unwrap();
            assert!(is_reduced(&red.grid, &red.pivots), "{m:?} → {:?}", red.grid);
            // 基本行列の積を左から掛けたもの
            let e = product(&Q, &red.steps, m.rows).unwrap();
            assert_eq!(e.times(&Q, &m).unwrap(), red.grid);
            let mut one_by_one = Grid::identity(&Q, m.rows);
            for s in &red.steps {
                one_by_one = s.elementary(&Q, m.rows).unwrap().times(&Q, &one_by_one).unwrap();
                assert_eq!(by_permutations(&s.elementary(&Q, m.rows).unwrap()), s.factor(&Q));
            }
            assert_eq!(e, one_by_one);
            // 元へ戻す
            let mut back = red.grid.clone();
            for s in red.steps.iter().rev() {
                s.undone(&Q).unwrap().apply(&Q, &mut back).unwrap();
            }
            assert_eq!(back, m);
            if m.rows == m.cols {
                assert_eq!(det(&Q, &m).unwrap(), by_permutations(&m));
            }
        }
    }

    fn lower_unit(l: &Grid<(i128, i128)>) -> bool {
        (0..l.rows).all(|i| *l.at(i, i) == (1, 1) && (i + 1..l.cols).all(|j| l.at(i, j).0 == 0))
    }

    fn upper(u: &Grid<(i128, i128)>) -> bool {
        (0..u.rows).all(|i| (0..i.min(u.cols)).all(|j| u.at(i, j).0 == 0))
    }

    #[test]
    fn factors_multiply_back() {
        let mut r = Pick(11);
        let (mut found, mut missing) = (0, 0);
        for k in 0..600 {
            let m = random(&mut r, 1 + k % 4, 1 + k / 4 % 4);
            let d = plu(&Q, &m).unwrap();
            assert!(lower_unit(&d.l) && upper(&d.u));
            assert_eq!(d.p(&Q).times(&Q, &m).unwrap(), d.l.times(&Q, &d.u).unwrap(), "{m:?}");
            match lu(&Q, &m).unwrap() {
                Ok(d) => {
                    found += 1;
                    assert!(!d.swapped() && lower_unit(&d.l) && upper(&d.u));
                    assert_eq!(m, d.l.times(&Q, &d.u).unwrap());
                }
                Err(_) => missing += 1,
            }
            match cr(&Q, &m).unwrap() {
                Some((c, b)) => {
                    assert_eq!(c.times(&Q, &b).unwrap(), m);
                    assert_eq!((c.cols, b.rows), (rank(&Q, &m).unwrap(), rank(&Q, &m).unwrap()));
                }
                None => assert!(m.a.iter().all(|v| v.0 == 0)),
            }
        }
        assert!(found > 100 && missing > 50, "{found} {missing}");
    }

    #[test]
    fn lu_without_exchanges_exists_or_not() {
        let missing = |v: &[i128], n: usize| lu(&Q, &ints(n, n, v)).unwrap().err();
        assert_eq!(missing(&[0, 1, 1, 0], 2), Some(Missing::Never(1)));
        assert_eq!(missing(&[1, 2, 3, 2, 4, 5, 1, 1, 1], 3), Some(Missing::Never(2)));
        // 対角に 0 があっても、入れ替えのいらないもの
        assert_eq!(missing(&[0, 1, 0, 2], 2), None);
        assert_eq!(missing(&[0, 0, 0, 1], 2), None);
        assert_eq!(missing(&[0, 1, 0, 0, 0, 1, 0, 1, 0], 3), None);
        assert_eq!(missing(&[0, 0, 0, 0], 2), None);
        // 「無い」と言うのは、本当に無いときだけ: F₃ の 2 × 2・F₂ の 3 × 3 を、L と U の全部の組と比べる
        for (p, n) in [(3u64, 2usize), (2, 3)] {
            let f = Mod(p);
            let cells = n * (n + 1) / 2;
            let count = p.pow(cells as u32);
            let digits = |mut k: u64| (0..cells).map(|_| { let d = k % p; k /= p; d }).collect::<Vec<_>>();
            let mut made = std::collections::BTreeSet::new();
            for a in 0..count {
                for b in 0..count {
                    let (x, y) = (digits(a), digits(b));
                    let (mut l, mut u) = (Grid::new(n, n, vec![0u64; n * n]), Grid::new(n, n, vec![0u64; n * n]));
                    let mut t = 0;
                    for i in 0..n {
                        for j in 0..=i {
                            l.set(i, j, x[t]);
                            u.set(j, i, y[t]);
                            t += 1;
                        }
                    }
                    made.insert(l.times(&f, &u).unwrap().a);
                }
            }
            for mut k in 0..p.pow((n * n) as u32) {
                let a: Vec<u64> = (0..n * n).map(|_| { let d = k % p; k /= p; d }).collect();
                match lu(&f, &Grid::new(n, n, a.clone())).unwrap() {
                    Ok(_) => assert!(made.contains(&a)),
                    Err(Missing::Never(_)) => assert!(!made.contains(&a), "{a:?} にはある"),
                    Err(Missing::Unknown) => {}
                }
            }
        }
    }

    #[test]
    fn symmetric_factors() {
        // 手計算: (4 2; 2 5) = (1 0; 1/2 1) diag(4, 4) (1 1/2; 0 1)
        let (l, d) = ldl(&Q, &ints(2, 2, &[4, 2, 2, 5])).unwrap().unwrap();
        assert_eq!((l.at(1, 0), d.as_slice()), (&(1, 2), &[(4, 1), (4, 1)][..]));
        assert_eq!(ldl(&Q, &ints(2, 2, &[0, 1, 1, 0])).unwrap(), Err(NoLdl::ZeroPivot(0, 1)));
        assert_eq!(ldl(&Q, &ints(2, 2, &[1, 2, 3, 4])).unwrap(), Err(NoLdl::NotSymmetric(1, 0)));
        // 半正定値: 対角の 0 の下も 0
        assert_eq!(ldl(&Q, &ints(2, 2, &[1, 1, 1, 1])).unwrap().unwrap().1, [(1, 1), (0, 1)]);
        let mut r = Pick(3);
        let mut found = 0;
        for k in 0..200 {
            let n = 1 + k % 4;
            let b = random(&mut r, n, n);
            let mut m = b.clone();
            for i in 0..n {
                for j in 0..n {
                    let v = Q.add(b.at(i, j), b.at(j, i)).unwrap();
                    m.set(i, j, v);
                }
            }
            if let Ok((l, d)) = ldl(&Q, &m).unwrap() {
                found += 1;
                let mut ld = l.clone();
                for i in 0..n {
                    for j in 0..n {
                        let v = Q.mul(l.at(i, j), &d[j]).unwrap();
                        ld.set(i, j, v);
                    }
                }
                assert!(lower_unit(&l));
                assert_eq!(ld.times(&Q, &l.transpose()).unwrap(), m);
            }
        }
        assert!(found > 50);
    }

    #[test]
    fn one_sided_inverses() {
        let tall = ints(3, 2, &[1, 0, 1, 1, 0, 2]);
        let b = left_inverse(&Q, &tall).unwrap().unwrap();
        assert_eq!(b.times(&Q, &tall).unwrap(), Grid::identity(&Q, 2));
        assert!(right_inverse(&Q, &tall).unwrap().is_none());
        let wide = tall.transpose();
        let b = right_inverse(&Q, &wide).unwrap().unwrap();
        assert_eq!(wide.times(&Q, &b).unwrap(), Grid::identity(&Q, 2));
        assert!(left_inverse(&Q, &wide).unwrap().is_none());
        // 列が従属なら、縦長でも左逆は無い
        assert!(left_inverse(&Q, &ints(3, 2, &[1, 2, 2, 4, 3, 6])).unwrap().is_none());
    }

    #[test]
    fn solutions_and_contradictions() {
        let mut r = Pick(23);
        let (mut some, mut none) = (0, 0);
        for k in 0..500 {
            let m = random(&mut r, 1 + k % 4, 1 + k / 4 % 4);
            let b = random(&mut r, m.rows, 1);
            let s = solve(&Q, &m, &b).unwrap();
            assert_eq!(s.kernel.len() + s.rank, m.cols);
            assert_eq!(s.augmented, rank(&Q, &m.beside(&b)).unwrap());
            for v in &s.kernel {
                assert!(m.times(&Q, &Grid::new(m.cols, 1, v.clone())).unwrap().a.iter().all(|v| v.0 == 0));
            }
            match (&s.particular, &s.contradiction) {
                (Some(x), None) => {
                    some += 1;
                    assert_eq!(m.times(&Q, x).unwrap(), b);
                    assert_eq!(s.rank, s.augmented);
                }
                (None, Some(y)) => {
                    none += 1;
                    let y = Grid::new(1, m.rows, y.clone());
                    assert!(y.times(&Q, &m).unwrap().a.iter().all(|v| v.0 == 0));
                    assert_ne!(y.times(&Q, &b).unwrap().a[0].0, 0);
                    assert_eq!(s.rank + 1, s.augmented);
                }
                other => panic!("{other:?}"),
            }
        }
        assert!(some > 100 && none > 100);
    }

    #[test]
    fn subspaces_are_orthogonal_and_fill_up() {
        let mut r = Pick(5);
        for k in 0..200 {
            let m = random(&mut r, 1 + k % 4, 1 + k / 4 % 4);
            let s = subspaces(&Q, &m).unwrap();
            assert_eq!((s.rows.len() + s.kernel.len(), s.columns.len() + s.left.len()), (m.cols, m.rows));
            let dot = |a: &[(i128, i128)], b: &[(i128, i128)]| a.iter().zip(b).fold((0, 1), |t, (x, y)| Q.add(&t, &Q.mul(x, y).unwrap()).unwrap());
            assert!(s.rows.iter().all(|a| s.kernel.iter().all(|b| dot(a, b).0 == 0)));
            assert!(s.columns.iter().all(|a| s.left.iter().all(|b| dot(a, b).0 == 0)));
        }
    }

    #[test]
    fn the_same_steps_work_over_other_fields() {
        // F₂ では 1 + 1 = 0 なので、階数が有理数と違う（(1 1; 1 −1) は 2、F₂ では 1）
        let m = Grid::new(2, 2, vec![1, 1, 1, 1]);
        assert_eq!(rank(&Mod(2), &m), Some(1));
        assert_eq!(rank(&Q, &ints(2, 2, &[1, 1, 1, -1])), Some(2));
        // F₇ の逆行列
        let f = Mod(7);
        let m = Grid::new(3, 3, vec![1, 2, 3, 0, 1, 4, 5, 6, 0]);
        let b = left_inverse(&f, &m).unwrap().unwrap();
        assert_eq!(b.times(&f, &m).unwrap(), Grid::identity(&f, 3));
        // 大きい行列（80 次）も
        let mut r = Pick(1);
        let f = Mod(1_000_003);
        let m = Grid::new(80, 80, (0..6400).map(|_| r.below(1_000_000) as u64).collect());
        let d = plu(&f, &m).unwrap();
        assert_eq!(d.p(&f).times(&f, &m).unwrap(), d.l.times(&f, &d.u).unwrap());
    }

    #[test]
    fn floats_use_the_largest_pivot() {
        let m = Grid::new(2, 2, vec![1e-20, 1.0, 1.0, 1.0]);
        let f = Floats { tol: 0.0 };
        let r = reduce(&f, &m, 2, Goal::Reduced).unwrap();
        assert_eq!(r.steps[0], Step::Swap(0, 1));
        assert_eq!(r.grid.a, [1.0, 0.0, 0.0, 1.0]);
        // √2 の倍の行は、丸めの残りを 0 とみなす
        let s = 2f64.sqrt();
        let a = vec![1.0, s, s, 2.0];
        assert_eq!(rank(&Floats::of(&a, 1e-9), &Grid::new(2, 2, a)), Some(1));
    }
}
