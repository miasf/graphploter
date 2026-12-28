//! 積の表 $e_ie_j=\sum_kC^k_{ij}e_k$ と、その法則。行の書き方は知らない（読むのは [`super::read`]）。
//!
//! 法則はどれも**基底の組だけ**で調べる。積は 2 つの引数のどちらについても線形（分配法則と $(\lambda x)y=x(\lambda y)=\lambda(xy)$）なので、
//! 交換法則の差 $xy-yx$・結合法則の差 $(xy)z-x(yz)$ も、どの引数についても線形で、基底で 0 なら全部の元で 0 になる。
//! 決めていない積は、0 でなく**未定**（[`Table::at`] が None）。未定の積を使わずに決まる所だけを答える

use crate::exact::matrix::{rref, EMat};
use crate::exact::term::{add, mul, sub, Term};
use crate::exact::vanish::vanishes;

/// 元: 基底ごとの係数
pub(crate) type Element = Vec<Term>;

/// 積の表
#[derive(Debug, Clone)]
pub(crate) struct Table {
    /// 基底の元の書き方（画面の文と LaTeX）
    pub names: Vec<[String; 2]>,
    /// $e_ie_j$ の $e_k$ の係数。並びは $i,j,k$ の順（後ろがいちばん速い）
    cells: Vec<Option<Term>>,
}

/// 調べた結果
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Law<T> {
    Holds,
    /// 壊れる最初の組
    Fails(T),
    /// 時間が足りない・未定の積がある・式の差が決まらない
    Open(Why),
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Why {
    /// 決めていない積（1 つ目）
    Missing(usize, usize),
    Late,
    /// 係数の差が 0 か決まらない組
    Coefficient(Vec<usize>),
}

/// 片側の単位元
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Unit {
    None,
    One(Element),
    /// 2 つ以上ある: 1 つの例と、自由に選べる数
    Many(Element, usize),
    Open(Why),
}

/// 係数の差が 0 か（決まらなければ None）。文字の入った式は、恒等的に 0 のときだけ「はい」、数でなければ「決まらない」
fn same(a: &Term, b: &Term) -> Option<bool> {
    if a == b {
        return Some(true);
    }
    let d = crate::exact::commands::expand(&sub(a.clone(), b.clone()));
    if vanishes(&d) {
        return Some(true);
    }
    if d.as_rat().is_some() {
        return Some(false);
    }
    if d.is_number() {
        return match crate::exact::ball::is_zero(&d, &mut Vec::new()) {
            Some(z) => Some(z),
            None => None,
        };
    }
    None
}

/// 元どうしが等しいか
pub(crate) fn equal(a: &[Term], b: &[Term]) -> Option<bool> {
    let mut sure = Some(true);
    for (x, y) in a.iter().zip(b) {
        match same(x, y) {
            Some(true) => {}
            Some(false) => return Some(false),
            None => sure = None,
        }
    }
    sure
}

impl Table {
    pub fn new(names: Vec<[String; 2]>) -> Table {
        let n = names.len();
        Table { names, cells: vec![None; n * n * n] }
    }

    pub fn dim(&self) -> usize {
        self.names.len()
    }

    /// 係数 $C^k_{ij}$（番号は 0 から）。決めていなければ None
    pub fn at(&self, i: usize, j: usize, k: usize) -> Option<&Term> {
        let n = self.dim();
        self.cells[(i * n + j) * n + k].as_ref()
    }

    pub fn set(&mut self, i: usize, j: usize, k: usize, v: Term) {
        let n = self.dim();
        self.cells[(i * n + j) * n + k] = Some(v);
    }

    /// $e_ie_j$。係数が 1 つでも未定なら None
    pub fn product(&self, i: usize, j: usize) -> Option<Element> {
        (0..self.dim()).map(|k| self.at(i, j, k).cloned()).collect()
    }

    /// 決めていない積の組
    pub fn missing(&self) -> Vec<(usize, usize)> {
        let n = self.dim();
        (0..n * n).map(|p| (p / n, p % n)).filter(|&(i, j)| (0..n).any(|k| self.at(i, j, k).is_none())).collect()
    }

    /// 係数を全部 `f` で替えた表（スライダーの今の値を入れるなど）
    pub fn map(&self, f: impl Fn(&Term) -> Option<Term>) -> Option<Table> {
        let cells = self.cells.iter().map(|c| c.as_ref().map(&f)).map(|c| if let Some(None) = c { None } else { Some(c.flatten()) }).collect::<Option<_>>()?;
        Some(Table { names: self.names.clone(), cells })
    }

    /// 係数の全部（未定は除く）
    pub fn coefficients(&self) -> impl Iterator<Item = &Term> {
        self.cells.iter().flatten()
    }

    /// 2 つの元の積。使う所に未定があれば、その組
    pub fn times(&self, a: &[Term], b: &[Term]) -> Result<Element, (usize, usize)> {
        let n = self.dim();
        let mut out: Vec<Vec<Term>> = vec![Vec::new(); n];
        for (i, x) in a.iter().enumerate().filter(|x| !x.1.is_zero()) {
            for (j, y) in b.iter().enumerate().filter(|y| !y.1.is_zero()) {
                for (k, o) in out.iter_mut().enumerate() {
                    let c = self.at(i, j, k).ok_or((i, j))?;
                    if !c.is_zero() {
                        o.push(mul(vec![x.clone(), y.clone(), c.clone()]));
                    }
                }
            }
        }
        Ok(out.into_iter().map(|v| crate::exact::commands::expand(&add(v))).collect())
    }

    pub fn unit_vector(&self, i: usize) -> Element {
        (0..self.dim()).map(|k| if k == i { Term::one() } else { Term::zero() }).collect()
    }

    /// 交換法則 $e_ie_j=e_je_i$
    pub fn commutative(&self) -> Law<(usize, usize)> {
        let n = self.dim();
        let mut open = None;
        for i in 0..n {
            for j in i + 1..n {
                let (Some(a), Some(b)) = (self.product(i, j), self.product(j, i)) else {
                    let gone = if self.product(i, j).is_none() { (i, j) } else { (j, i) };
                    open.get_or_insert(Why::Missing(gone.0, gone.1));
                    continue;
                };
                match equal(&a, &b) {
                    Some(true) => {}
                    Some(false) => return Law::Fails((i, j)),
                    None => {
                        open.get_or_insert(Why::Coefficient(vec![i, j]));
                    }
                }
            }
        }
        open.map_or(Law::Holds, Law::Open)
    }

    /// 結合法則 $(e_ie_j)e_k=e_i(e_je_k)$。左の係数は $\sum_lC^l_{ij}C^m_{lk}$、右は $\sum_lC^m_{il}C^l_{jk}$
    pub fn associative(&self) -> Law<[usize; 3]> {
        let n = self.dim();
        let job = crate::timing::job();
        let mut open = None;
        for i in 0..n {
            for j in 0..n {
                let ij = self.product(i, j);
                for k in 0..n {
                    if job.out_of_time() {
                        return Law::Open(Why::Late);
                    }
                    let (Some(ij), Some(jk)) = (&ij, self.product(j, k)) else {
                        let gone = if ij.is_none() { (i, j) } else { (j, k) };
                        open.get_or_insert(Why::Missing(gone.0, gone.1));
                        continue;
                    };
                    match (self.times(ij, &self.unit_vector(k)), self.times(&self.unit_vector(i), &jk)) {
                        (Ok(a), Ok(b)) => match equal(&a, &b) {
                            Some(true) => {}
                            Some(false) => return Law::Fails([i, j, k]),
                            None => {
                                open.get_or_insert(Why::Coefficient(vec![i, j, k]));
                            }
                        },
                        (Err(p), _) | (_, Err(p)) => {
                            open.get_or_insert(Why::Missing(p.0, p.1));
                        }
                    }
                }
            }
        }
        open.map_or(Law::Holds, Law::Open)
    }

    /// ヤコビの恒等式 $[x,[y,z]]+[y,[z,x]]+[z,[x,y]]=0$。左辺はどの引数についても線形なので、基底の 3 つで調べる
    pub fn jacobi(&self) -> Law<[usize; 3]> {
        let n = self.dim();
        let job = crate::timing::job();
        let mut open = None;
        for i in 0..n {
            for j in 0..n {
                for k in 0..n {
                    if job.out_of_time() {
                        return Law::Open(Why::Late);
                    }
                    match self.jacobiator([i, j, k]) {
                        Ok(v) => match equal(&v, &vec![Term::zero(); n]) {
                            Some(true) => {}
                            Some(false) => return Law::Fails([i, j, k]),
                            None => {
                                open.get_or_insert(Why::Coefficient(vec![i, j, k]));
                            }
                        },
                        Err(p) => {
                            open.get_or_insert(Why::Missing(p.0, p.1));
                        }
                    }
                }
            }
        }
        open.map_or(Law::Holds, Law::Open)
    }

    /// ヤコビの恒等式の左辺
    pub fn jacobiator(&self, [i, j, k]: [usize; 3]) -> Result<Element, (usize, usize)> {
        let one = |a: usize, b: usize, c: usize| self.times(&self.unit_vector(a), &self.product(b, c).ok_or((b, c))?);
        let (x, y, z) = (one(i, j, k)?, one(j, k, i)?, one(k, i, j)?);
        Ok(x.into_iter().zip(y).zip(z).map(|((a, b), c)| crate::exact::commands::expand(&add(vec![a, b, c]))).collect())
    }

    /// $[x,x]=0$ と $[x,y]=-[y,x]$ が壊れる最初の組
    pub fn alternating(&self) -> Law<(usize, usize)> {
        let n = self.dim();
        let mut open = None;
        for i in 0..n {
            for j in i..n {
                let (Some(a), Some(b)) = (self.product(i, j), self.product(j, i)) else {
                    open.get_or_insert(Why::Missing(i, j));
                    continue;
                };
                let b: Element = b.into_iter().map(crate::exact::term::neg).collect();
                match equal(&a, &b) {
                    Some(true) => {}
                    Some(false) => return Law::Fails((i, j)),
                    None => {
                        open.get_or_insert(Why::Coefficient(vec![i, j]));
                    }
                }
            }
        }
        open.map_or(Law::Holds, Law::Open)
    }

    /// 基底の元のうち、両側の単位元と分かるもの（ほかの積が未定でもよい）。両側の単位元は 1 つしかない（$u=uv=v$）
    pub fn basis_unit(&self) -> Option<usize> {
        let n = self.dim();
        let keeps = |i: usize, j: usize, to: usize| self.product(i, j).is_some_and(|v| equal(&v, &self.unit_vector(to)) == Some(true));
        (0..n).find(|&i| (0..n).all(|j| keeps(i, j, j) && keeps(j, i, j)))
    }

    /// 左の単位元（`left` が真: $ue_j=e_j$）・右の単位元（$e_ju=e_j$）。1 次方程式 $\sum_iu_iC^k_{ij}=\delta_{jk}$ を解く
    pub fn unit(&self, left: bool) -> Unit {
        let n = self.dim();
        if let Some(i) = self.basis_unit() {
            return Unit::One(self.unit_vector(i));
        }
        if let Some(&(i, j)) = self.missing().first() {
            return Unit::Open(Why::Missing(i, j));
        }
        let mut a = Vec::with_capacity(n * n * (n + 1));
        for j in 0..n {
            for k in 0..n {
                for i in 0..n {
                    let c = if left { self.at(i, j, k) } else { self.at(j, i, k) };
                    a.push(c.cloned().unwrap_or_else(Term::zero));
                }
                a.push(if j == k { Term::one() } else { Term::zero() });
            }
        }
        // 文字の入った係数では、軸に選んだ数が 0 になる場合がある
        if a.iter().any(|t| !t.is_number()) {
            return Unit::Open(Why::Coefficient(Vec::new()));
        }
        let (r, pivots) = rref(&EMat { rows: n * n, cols: n + 1, a });
        if pivots.contains(&n) {
            return Unit::None;
        }
        let mut u = vec![Term::zero(); n];
        for (row, &p) in pivots.iter().enumerate() {
            u[p] = r.at(row, n).clone();
        }
        if pivots.len() == n { Unit::One(u) } else { Unit::Many(u, n - pivots.len()) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(n: usize) -> Vec<[String; 2]> {
        (1..=n).map(|k| [format!("e{k}"), format!("e_{{{k}}}")]).collect()
    }

    /// `(i, j, k, c)`: $e_ie_j$ の $e_k$ の係数。書かなかった所は 0
    fn table(n: usize, list: &[(usize, usize, usize, i64)]) -> Table {
        let mut t = Table::new(named(n));
        (0..n * n * n).for_each(|p| t.set(p / n / n, p / n % n, p % n, Term::zero()));
        list.iter().for_each(|&(i, j, k, c)| t.set(i - 1, j - 1, k - 1, Term::int(c)));
        t
    }

    fn ints(v: &[i64]) -> Element {
        v.iter().map(|x| Term::int(*x)).collect()
    }

    /// 複素数: 1 が単位元で、交換も結合もする
    #[test]
    fn complex_numbers() {
        let t = table(2, &[(1, 1, 1, 1), (1, 2, 2, 1), (2, 1, 2, 1), (2, 2, 1, -1)]);
        assert_eq!(t.unit(true), Unit::One(ints(&[1, 0])));
        assert_eq!(t.unit(false), Unit::One(ints(&[1, 0])));
        assert_eq!((t.commutative(), t.associative()), (Law::Holds, Law::Holds));
        assert_eq!(t.times(&ints(&[1, 2]), &ints(&[3, -1])), Ok(ints(&[5, 5])));
    }

    /// $e_ie_j=e_j$: どの $\sum u_i=1$ も左の単位元で、右の単位元は無い
    #[test]
    fn one_sided_units() {
        let t = table(2, &[(1, 1, 1, 1), (1, 2, 2, 1), (2, 1, 1, 1), (2, 2, 2, 1)]);
        assert_eq!(t.unit(true), Unit::Many(ints(&[1, 0]), 1));
        assert_eq!(t.unit(false), Unit::None);
        assert_eq!(t.commutative(), Law::Fails((0, 1)));
        assert_eq!(t.associative(), Law::Holds);
    }

    /// 外積の積は結合しない。初めに壊れるのは $(e_1e_1)e_2=0$ と $e_1(e_1e_2)=-e_2$
    #[test]
    fn cross_product_breaks() {
        let t = table(3, &[(1, 2, 3, 1), (2, 1, 3, -1), (2, 3, 1, 1), (3, 2, 1, -1), (3, 1, 2, 1), (1, 3, 2, -1)]);
        assert_eq!(t.associative(), Law::Fails([0, 0, 1]));
        assert_eq!(t.commutative(), Law::Fails((0, 1)));
        assert_eq!((t.unit(true), t.unit(false)), (Unit::None, Unit::None));
    }

    /// 未定の積は 0 と言わない。未定を使わずに壊れる組があれば、偽と言える
    #[test]
    fn undecided_products() {
        let mut t = Table::new(named(2));
        t.set(0, 0, 0, Term::one());
        t.set(0, 0, 1, Term::zero());
        assert_eq!(t.missing(), vec![(0, 1), (1, 0), (1, 1)]);
        assert_eq!(t.commutative(), Law::Open(Why::Missing(0, 1)));
        assert_eq!(t.unit(true), Unit::Open(Why::Missing(0, 1)));
        [(0, 1, 0), (0, 1, 1), (1, 0, 0), (1, 0, 1)].iter().for_each(|&(i, j, k)| t.set(i, j, k, Term::int(i64::from(i == 0 && k == 1))));
        assert_eq!(t.commutative(), Law::Fails((0, 1)));
    }
}
