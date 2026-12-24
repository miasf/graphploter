//! 性質だけで決めた写像の計算の芯（文書 35 の DT3）: 有理数の係数の多項式・係数の連立 1 次方程式・「どの引数で線型か」の導出。
//!
//! 写像を $D(u,v)=\sum T_{ij}u_iv_j$ と置くと、性質の行は $T$ の 1 次方程式になる。ここは式の文を知らず、行列式・内積・外積の区別も無い。
//!
//! - 数は全部正確な有理数。桁があふれたら `None`（近い値で続けない）
//! - [`System`] は 1 行ずつ足す連立方程式。前の式から出る・新しい・ぶつかる、を 1 行ごとに答える
//! - [`linearity`] は、恒等式 1 本から $D(x+y)=D(x)+D(y)$ と $D(cx)=cD(x)$ が**出るか**を、文字に 0・x・y・x+y などを入れた式の
//!   1 次結合で調べる。出ることを示せたときだけ真（示せなければ、線型と言わない）

use std::collections::{BTreeMap, BTreeSet};

fn gcd(mut a: i128, mut b: i128) -> i128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a.abs()
}

/// 正確な有理数（分母は正で、約分済み）
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Rat {
    pub n: i128,
    pub d: i128,
}

impl Rat {
    pub const ZERO: Rat = Rat { n: 0, d: 1 };
    pub const ONE: Rat = Rat { n: 1, d: 1 };

    pub fn int(n: i128) -> Rat {
        Rat { n, d: 1 }
    }

    pub fn new(n: i128, d: i128) -> Option<Rat> {
        if d == 0 || n == i128::MIN || d == i128::MIN {
            return None;
        }
        let g = gcd(n, d).max(1) * d.signum();
        Some(Rat { n: n / g, d: d / g })
    }

    pub fn is_zero(self) -> bool {
        self.n == 0
    }

    pub fn add(self, o: Rat) -> Option<Rat> {
        Rat::new(self.n.checked_mul(o.d)?.checked_add(o.n.checked_mul(self.d)?)?, self.d.checked_mul(o.d)?)
    }

    pub fn mul(self, o: Rat) -> Option<Rat> {
        Rat::new(self.n.checked_mul(o.n)?, self.d.checked_mul(o.d)?)
    }

    pub fn neg(self) -> Rat {
        Rat { n: -self.n, d: self.d }
    }

    pub fn inv(self) -> Option<Rat> {
        Rat::new(self.d, self.n)
    }

    pub fn value(self) -> f64 {
        self.n as f64 / self.d as f64
    }

    /// 小数で書いた数 `0.25`・`-3` を、書いたとおりの分数に
    pub fn decimal(text: &str) -> Option<Rat> {
        let (sign, t) = text.strip_prefix('-').map_or((1, text), |t| (-1, t));
        let (whole, part) = t.split_once('.').unwrap_or((t, ""));
        if whole.is_empty() || part.len() > 30 || !whole.bytes().chain(part.bytes()).all(|b| b.is_ascii_digit()) {
            return None;
        }
        Rat::new(sign * format!("{whole}{part}").parse::<i128>().ok()?, 10i128.checked_pow(part.len() as u32)?)
    }
}

/// 単項式: 変数の番号と、その次数（番号の小さい順。次数は 1 以上）
pub type Mono = Vec<(u32, u32)>;

/// 有理数の係数の多項式（0 の項は持たない）
#[derive(Debug, Clone, PartialEq, Eq, Default, PartialOrd, Ord)]
pub struct Poly(pub BTreeMap<Mono, Rat>);

impl Poly {
    pub fn zero() -> Poly {
        Poly::default()
    }

    pub fn constant(r: Rat) -> Poly {
        let mut p = Poly::default();
        if !r.is_zero() {
            p.0.insert(Vec::new(), r);
        }
        p
    }

    pub fn var(v: u32) -> Poly {
        Poly([(vec![(v, 1)], Rat::ONE)].into())
    }

    pub fn is_zero(&self) -> bool {
        self.0.is_empty()
    }

    /// 文字の無い式なら、その数
    pub fn number(&self) -> Option<Rat> {
        match self.0.len() {
            0 => Some(Rat::ZERO),
            1 => self.0.get(&Vec::new()).copied(),
            _ => None,
        }
    }

    fn put(&mut self, m: Mono, r: Rat) -> Option<()> {
        let sum = self.0.get(&m).copied().unwrap_or(Rat::ZERO).add(r)?;
        if sum.is_zero() {
            self.0.remove(&m);
        } else {
            self.0.insert(m, sum);
        }
        Some(())
    }

    pub fn add(&self, o: &Poly) -> Option<Poly> {
        let mut out = self.clone();
        for (m, r) in &o.0 {
            out.put(m.clone(), *r)?;
        }
        Some(out)
    }

    pub fn scale(&self, k: Rat) -> Option<Poly> {
        if k.is_zero() {
            return Some(Poly::zero());
        }
        Some(Poly(self.0.iter().map(|(m, r)| Some((m.clone(), r.mul(k)?))).collect::<Option<_>>()?))
    }

    pub fn sub(&self, o: &Poly) -> Option<Poly> {
        self.add(&o.scale(Rat::int(-1))?)
    }

    pub fn mul(&self, o: &Poly) -> Option<Poly> {
        let mut out = Poly::zero();
        for (a, r) in &self.0 {
            for (b, s) in &o.0 {
                out.put(times(a, b), r.mul(*s)?)?;
            }
        }
        Some(out)
    }

    /// 出てくる変数
    pub fn vars(&self) -> BTreeSet<u32> {
        self.0.keys().flatten().map(|p| p.0).collect()
    }

    /// 変数を式に替える（`f` が None を返す変数は、そのまま）
    pub fn replace(&self, f: &dyn Fn(u32) -> Option<Poly>) -> Option<Poly> {
        let mut out = Poly::zero();
        for (m, r) in &self.0 {
            let mut term = Poly::constant(*r);
            for &(v, k) in m {
                let by = f(v).unwrap_or_else(|| Poly::var(v));
                for _ in 0..k {
                    term = term.mul(&by)?;
                }
            }
            out = out.add(&term)?;
        }
        Some(out)
    }

    /// `picked` の変数についての係数ごとに分ける（恒等式なら、どの係数も 0）
    pub fn split(&self, picked: &dyn Fn(u32) -> bool) -> BTreeMap<Mono, Poly> {
        let mut out: BTreeMap<Mono, Poly> = BTreeMap::new();
        for (m, r) in &self.0 {
            let (a, b): (Mono, Mono) = m.iter().partition(|p| picked(p.0));
            out.entry(a).or_default().0.insert(b, *r);
        }
        out
    }
}

fn times(a: &Mono, b: &Mono) -> Mono {
    let mut out = a.clone();
    for &(v, k) in b {
        match out.binary_search_by_key(&v, |p| p.0) {
            Ok(at) => out[at].1 += k,
            Err(at) => out.insert(at, (v, k)),
        }
    }
    out
}

/// 1 本足した結果
#[derive(Debug, Clone, PartialEq)]
pub enum Added {
    /// 前の式から出る
    Follows,
    /// 新しいことを言っている
    New,
    /// 前の式とぶつかる（0 = この式、が残った）
    Clash(Poly),
}

/// 未知数 $T_0,T_1,\dots$ の連立 1 次方程式（係数は有理数、右辺は決まっていない定数の多項式）。未知数は番号の大きいほうから消すので、
/// 残る（自由な）未知数は番号の小さいもの
#[derive(Debug, Clone, Default)]
pub struct System {
    /// 消した未知数 → （その未知数 = 番号の小さい未知数の 1 次式 + 右辺）
    solved: BTreeMap<usize, (BTreeMap<usize, Rat>, Poly)>,
}

impl System {
    /// $\sum a_iT_i=r$ を足す
    pub fn add(&mut self, left: &BTreeMap<usize, Rat>, right: &Poly) -> Option<Added> {
        let mut left: BTreeMap<usize, Rat> = left.iter().filter(|p| !p.1.is_zero()).map(|(k, v)| (*k, *v)).collect();
        let mut right = right.clone();
        let mut below = usize::MAX;
        while let Some((&k, &a)) = left.range(..below).next_back() {
            below = k;
            let Some((by, rest)) = self.solved.get(&k) else { continue };
            left.remove(&k);
            for (j, b) in by {
                let sum = left.get(j).copied().unwrap_or(Rat::ZERO).add(a.mul(*b)?)?;
                if sum.is_zero() {
                    left.remove(j);
                } else {
                    left.insert(*j, sum);
                }
            }
            right = right.sub(&rest.scale(a)?)?;
        }
        let Some((k, a)) = left.pop_last() else {
            return Some(if right.is_zero() { Added::Follows } else { Added::Clash(right) });
        };
        let inv = a.inv()?;
        let by = left.iter().map(|(j, b)| Some((*j, b.mul(inv)?.neg()))).collect::<Option<_>>()?;
        self.solved.insert(k, (by, right.scale(inv)?));
        Some(Added::New)
    }

    /// 未知数 0〜n−1 の値。`free(i)` は、残った未知数 i を表す式。返すのは値と、残った未知数の番号
    pub fn solution(&self, n: usize, free: &dyn Fn(usize) -> Poly) -> Option<(Vec<Poly>, Vec<usize>)> {
        let mut values: Vec<Poly> = Vec::with_capacity(n);
        let mut left = Vec::new();
        for i in 0..n {
            values.push(match self.solved.get(&i) {
                Some((by, rest)) => by.iter().try_fold(rest.clone(), |sum, (j, b)| sum.add(&values[*j].scale(*b)?))?,
                None => {
                    left.push(i);
                    free(i)
                }
            });
        }
        Some((values, left))
    }
}

/// 引数 1 つ: 文字の 1 次結合（文字の番号 → 係数の式。0 の係数は持たない）
pub type Arg = BTreeMap<usize, Poly>;

/// 恒等式の項 1 つ: 係数 × D(引数, …)
#[derive(Debug, Clone, PartialEq)]
pub struct Term {
    pub times: Poly,
    pub args: Vec<Arg>,
}

/// 恒等式（項の和 = 0）。文字は 0〜`letters`−1、係数の変数は `scalars`。どれも、範囲の全部を動く
#[derive(Debug, Clone)]
pub struct Identity {
    pub terms: Vec<Term>,
    pub letters: usize,
    pub scalars: Vec<u32>,
}

/// 引数 1 つについて示せたこと
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Keeps {
    /// 和を保つ $D(x+y)=D(x)+D(y)$
    pub sum: bool,
    /// 定数倍を保つ $D(cx)=cD(x)$
    pub multiple: bool,
}

impl Keeps {
    pub fn both(self) -> bool {
        self.sum && self.multiple
    }
}

/// 示すときに使う定数 c の変数の番号
const C: u32 = u32::MAX;

/// 和にした引数（同じ引数の項はまとめ、0 の項は消す）
type Sum = BTreeMap<Vec<Arg>, Poly>;

fn put(sum: &mut Sum, args: Vec<Arg>, times: &Poly) -> Option<()> {
    let now = sum.remove(&args).unwrap_or_default().add(times)?;
    if !now.is_zero() {
        sum.insert(args, now);
    }
    Some(())
}

impl Identity {
    /// 文字と係数に値を入れた式
    fn at(&self, letters: &[&Arg], scalars: &BTreeMap<u32, Poly>) -> Option<Sum> {
        let of = |p: &Poly| p.replace(&|v| scalars.get(&v).cloned());
        let mut out = Sum::new();
        for t in &self.terms {
            let mut args = Vec::new();
            for a in &t.args {
                let mut arg = Arg::new();
                for (l, k) in a {
                    let k = of(k)?;
                    for (g, m) in letters[*l] {
                        let now = arg.remove(g).unwrap_or_default().add(&k.mul(m)?)?;
                        if !now.is_zero() {
                            arg.insert(*g, now);
                        }
                    }
                }
                args.push(arg);
            }
            put(&mut out, args, &of(&t.times)?)?;
        }
        Some(out)
    }

    /// 引数を並べ替えただけの等式 $D(z)=qD(z_\pi)$（$q\ne0$）なら、位置ごとの、相手の位置と q
    pub fn swap(&self) -> Option<(Vec<usize>, Rat)> {
        let [a, b] = self.terms.as_slice() else { return None };
        let names = |t: &Term| t.args.iter().map(|a| if a.len() == 1 { a.iter().next().filter(|p| p.1.number() == Some(Rat::ONE)).map(|p| *p.0) } else { None }).collect::<Option<Vec<usize>>>();
        let (x, y) = (names(a)?, names(b)?);
        if x == y || x.iter().collect::<BTreeSet<_>>().len() != x.len() {
            return None;
        }
        let to = x.iter().map(|l| y.iter().position(|m| m == l)).collect::<Option<Vec<_>>>()?;
        let q = b.times.number()?.neg().mul(a.times.number()?.inv()?)?;
        (!q.is_zero()).then_some((to, q))
    }

    /// 同じ文字を入れると 0 $D(u,u)=0$ なら、同じ文字の入った位置
    pub fn repeat(&self) -> Option<Vec<usize>> {
        let [t] = self.terms.as_slice() else { return None };
        t.times.number().filter(|r| !r.is_zero())?;
        let names: Vec<usize> = t.args.iter().map(|a| a.iter().next().filter(|p| a.len() == 1 && p.1.number() == Some(Rat::ONE)).map(|p| *p.0)).collect::<Option<_>>()?;
        let twice: Vec<usize> = (0..names.len()).filter(|&i| names.iter().filter(|m| **m == names[i]).count() > 1).collect();
        (!twice.is_empty() && twice.iter().all(|&i| names[i] == names[twice[0]])).then_some(twice)
    }

    /// 引数 `j` について、この恒等式だけから示せること
    fn keeps(&self, j: usize, arity: usize) -> Keeps {
        // 位置 i の文字は z_i（番号 2 + i）。位置 j だけ x・y（番号 0・1）を動かす
        let one = |g: usize| Arg::from([(g, Poly::constant(Rat::ONE))]);
        let whole = |arg: Arg| -> Vec<Arg> { (0..arity).map(|i| if i == j { arg.clone() } else { one(2 + i) }).collect() };
        let both: Arg = one(0).into_iter().chain(one(1)).collect();
        let many: Arg = [(0, Poly::var(C))].into();
        let minus = Poly::constant(Rat::int(-1));
        let unit = Poly::constant(Rat::ONE);
        let goal = |parts: &[(Arg, Poly)]| {
            let mut s = Sum::new();
            parts.iter().for_each(|(a, k)| {
                put(&mut s, whole(a.clone()), k);
            });
            s
        };
        let sum = goal(&[(both.clone(), unit.clone()), (one(0), minus.clone()), (one(1), minus.clone())]);
        let multiple = goal(&[(many.clone(), unit), (one(0), Poly::var(C).scale(Rat::int(-1)).unwrap_or_default())]);
        let used = |l: usize, i: usize| self.terms.iter().any(|t| t.args.get(i).is_some_and(|a| a.contains_key(&l)));
        let try_with = |values: &[Arg], scalars: &[Poly], goal: &Sum| -> Option<bool> {
            let picks: Vec<Vec<Arg>> = (0..self.letters)
                .map(|l| {
                    let mut v: Vec<Arg> = if used(l, j) { values.to_vec() } else { Vec::new() };
                    v.extend((0..arity).filter(|&i| i != j && used(l, i)).map(|i| one(2 + i)));
                    v
                })
                .collect();
            let size = picks.iter().map(Vec::len).chain(self.scalars.iter().map(|_| scalars.len())).try_fold(1usize, |a, b| a.checked_mul(b)).filter(|n| *n <= 20_000)?;
            let mut base = Base::default();
            for mut code in 0..size {
                let mut letters = Vec::new();
                for p in &picks {
                    letters.push(&p[code % p.len()]);
                    code /= p.len();
                }
                let mut at = BTreeMap::new();
                for s in &self.scalars {
                    at.insert(*s, scalars[code % scalars.len()].clone());
                    code /= scalars.len();
                }
                let row = self.at(&letters, &at)?;
                base.add(&row, &Poly::constant(Rat::ONE))?;
                base.add(&row, &Poly::var(C))?;
            }
            base.holds(goal)
        };
        let number = |n: i128| Poly::constant(Rat::int(n));
        let small = [number(0), number(1), number(-1)];
        let with_c = [number(0), number(1), Poly::var(C)];
        Keeps {
            sum: try_with(&[Arg::new(), one(0), one(1), both], &small, &sum) == Some(true),
            multiple: try_with(&[Arg::new(), one(0), many], &with_c, &multiple) == Some(true),
        }
    }
}

/// 示した等式の張る空間（掃き出した形）
#[derive(Default)]
struct Base {
    columns: BTreeMap<(Vec<Arg>, Mono), usize>,
    system: System,
}

impl Base {
    fn row(&mut self, sum: &Sum, times: &Poly) -> Option<BTreeMap<usize, Rat>> {
        let mut out = BTreeMap::new();
        for (args, k) in sum {
            for (m, r) in k.mul(times)?.0 {
                let next = self.columns.len();
                out.insert(*self.columns.entry((args.clone(), m)).or_insert(next), r);
            }
        }
        Some(out)
    }

    fn add(&mut self, sum: &Sum, times: &Poly) -> Option<()> {
        let row = self.row(sum, times)?;
        self.system.add(&row, &Poly::zero()).map(drop)
    }

    fn holds(&mut self, goal: &Sum) -> Option<bool> {
        let row = self.row(goal, &Poly::constant(Rat::ONE))?;
        Some(self.system.clone().add(&row, &Poly::zero())? == Added::Follows)
    }
}

/// 恒等式ごとに示せることと、全部を合わせて示せること（引数ごと）。引数の入れ替えの等式があれば、示せたことは入れ替えの先へ移る
pub fn linearity(rows: &[Identity], arity: usize) -> (Vec<Vec<Keeps>>, Vec<Keeps>) {
    let swaps: Vec<Vec<usize>> = rows.iter().filter_map(|r| r.swap().map(|s| s.0)).collect();
    let each: Vec<Vec<Keeps>> = rows
        .iter()
        .map(|r| if r.swap().is_some() || r.repeat().is_some() { vec![Keeps::default(); arity] } else { (0..arity).map(|j| r.keeps(j, arity)).collect() })
        .collect();
    let mut all = vec![Keeps::default(); arity];
    for row in &each {
        for (a, k) in all.iter_mut().zip(row) {
            a.sum |= k.sum;
            a.multiple |= k.multiple;
        }
    }
    loop {
        let before = all.clone();
        for to in &swaps {
            for (i, &j) in to.iter().enumerate() {
                let k = Keeps { sum: all[i].sum || all[j].sum, multiple: all[i].multiple || all[j].multiple };
                (all[i], all[j]) = (k, k);
            }
        }
        if all == before {
            return (each, all);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn num(n: i128) -> Poly {
        Poly::constant(Rat::int(n))
    }

    fn arg(parts: &[(usize, Poly)]) -> Arg {
        parts.iter().cloned().collect()
    }

    fn l(k: usize) -> Arg {
        arg(&[(k, num(1))])
    }

    fn row(letters: usize, scalars: &[u32], terms: Vec<(Poly, Vec<Arg>)>) -> Identity {
        Identity { terms: terms.into_iter().map(|(times, args)| Term { times, args }).collect(), letters, scalars: scalars.to_vec() }
    }

    fn told(rows: &[Identity], arity: usize) -> Vec<(bool, bool)> {
        linearity(rows, arity).1.iter().map(|k| (k.sum, k.multiple)).collect()
    }

    #[test]
    fn exact_numbers() {
        assert_eq!(Rat::decimal("-0.25"), Rat::new(-1, 4));
        assert_eq!(Rat::decimal("12"), Some(Rat::int(12)));
        assert_eq!(Rat::decimal("1e3"), None);
        assert_eq!(Rat::int(i128::MAX).add(Rat::ONE), None);
        assert_eq!(Rat::new(2, -4), Some(Rat { n: -1, d: 2 }));
    }

    #[test]
    fn polynomials() {
        // (a + b)² = a² + 2ab + b²
        let (a, b) = (Poly::var(0), Poly::var(1));
        let s = a.add(&b).unwrap();
        let want = a.mul(&a).unwrap().add(&a.mul(&b).unwrap().scale(Rat::int(2)).unwrap()).unwrap().add(&b.mul(&b).unwrap()).unwrap();
        assert_eq!(s.mul(&s).unwrap(), want);
        assert!(s.sub(&s).unwrap().is_zero());
        // a を 3 に: 9 + 6b + b²
        let at = want.replace(&|v| (v == 0).then(|| num(3))).unwrap();
        assert_eq!(at.split(&|v| v == 1)[&vec![(1, 1)]].number(), Some(Rat::int(6)));
    }

    #[test]
    fn equations_one_at_a_time() {
        let eq = |v: &[(usize, i128)]| v.iter().map(|(k, a)| (*k, Rat::int(*a))).collect::<BTreeMap<_, _>>();
        let mut s = System::default();
        // T0 = 0, T1 + T2 = 0, T3 = 0: 残るのは T1
        assert_eq!(s.add(&eq(&[(0, 1)]), &num(0)), Some(Added::New));
        assert_eq!(s.add(&eq(&[(1, 1), (2, 1)]), &num(0)), Some(Added::New));
        assert_eq!(s.add(&eq(&[(3, 2)]), &num(0)), Some(Added::New));
        assert_eq!(s.add(&eq(&[(1, 3), (2, 3), (0, 1)]), &num(0)), Some(Added::Follows));
        let (v, free) = s.solution(4, &|i| Poly::var(i as u32)).unwrap();
        assert_eq!(free, [1]);
        assert_eq!(v[2], Poly::var(1).scale(Rat::int(-1)).unwrap());
        // T2 = −1 で T1 = 1。T1 = 2 はぶつかる
        assert_eq!(s.add(&eq(&[(2, 1)]), &num(-1)), Some(Added::New));
        assert_eq!(s.solution(4, &|i| Poly::var(i as u32)).unwrap().0[1].number(), Some(Rat::ONE));
        assert_eq!(s.add(&eq(&[(1, 1)]), &num(1)), Some(Added::Follows));
        assert!(matches!(s.add(&eq(&[(1, 1)]), &num(2)), Some(Added::Clash(_))));
    }

    /// D(au+bv, w) − aD(u, w) − bD(v, w)。係数の変数は 7・8
    fn combined() -> Identity {
        let (a, b) = (Poly::var(7), Poly::var(8));
        row(3, &[7, 8], vec![(num(1), vec![arg(&[(0, a.clone()), (1, b.clone())]), l(2)]), (a.scale(Rat::int(-1)).unwrap(), vec![l(0), l(2)]), (b.scale(Rat::int(-1)).unwrap(), vec![l(1), l(2)])])
    }

    fn sum_row() -> Identity {
        row(3, &[], vec![(num(1), vec![arg(&[(0, num(1)), (1, num(1))]), l(2)]), (num(-1), vec![l(0), l(2)]), (num(-1), vec![l(1), l(2)])])
    }

    fn multiple_row(power: usize) -> Identity {
        let c = Poly::var(7);
        let k = if power == 2 { c.mul(&c).unwrap() } else { c.clone() };
        row(2, &[7], vec![(num(1), vec![arg(&[(0, c)]), l(1)]), (k.scale(Rat::int(-1)).unwrap(), vec![l(0), l(1)])])
    }

    fn swapped(q: i128) -> Identity {
        row(2, &[], vec![(num(1), vec![l(0), l(1)]), (num(-q), vec![l(1), l(0)])])
    }

    #[test]
    fn linear_only_when_it_follows() {
        let (yes, no) = ((true, true), (false, false));
        assert_eq!(told(&[combined()], 2), [yes, no]);
        // 和だけ・定数倍だけ・2 乗倍
        assert_eq!(told(&[sum_row()], 2), [(true, false), no]);
        assert_eq!(told(&[multiple_row(1)], 2), [(false, true), no]);
        assert_eq!(told(&[multiple_row(2)], 2), [no, no]);
        assert_eq!(told(&[sum_row(), multiple_row(1)], 2), [yes, no]);
        // 入れ替えの行で、2 つ目へ移る。D(u,u) = 0 では移らない
        assert_eq!(told(&[combined(), swapped(-1)], 2), [yes, yes]);
        assert_eq!(told(&[combined(), swapped(1)], 2), [yes, yes]);
        let zero = row(1, &[], vec![(num(1), vec![l(0), l(0)])]);
        assert_eq!(zero.repeat(), Some(vec![0, 1]));
        assert_eq!(told(&[combined(), zero], 2), [yes, no]);
    }

    #[test]
    fn other_ways_to_write_linear() {
        // D(u + cv, w) = D(u, w) + cD(v, w)
        let c = Poly::var(7);
        let minus = |p: &Poly| p.scale(Rat::int(-1)).unwrap();
        let one = row(3, &[7], vec![(num(1), vec![arg(&[(0, num(1)), (1, c.clone())]), l(2)]), (num(-1), vec![l(0), l(2)]), (minus(&c), vec![l(1), l(2)])]);
        assert_eq!(told(&[one], 2), [(true, true), (false, false)]);
        // D(u − v, w) = D(u, w) − D(v, w) は和を保つ。D(u − v, w) = D(u, w) + D(v, w) からも、D = 0 しか無いので出る
        let diff = |s: i128| row(3, &[], vec![(num(1), vec![arg(&[(0, num(1)), (1, num(-1))]), l(2)]), (num(-1), vec![l(0), l(2)]), (num(-s), vec![l(1), l(2)])]);
        assert_eq!(told(&[diff(-1)], 2)[0], (true, false));
        // D(u + v, w) = D(u, w) は、和を保つとは限らない … v = −u で D(u, w) = D(0, w)（定数）
        let shift = row(3, &[], vec![(num(1), vec![arg(&[(0, num(1)), (1, num(1))]), l(2)]), (num(-1), vec![l(0), l(2)])]);
        assert_eq!(told(&[shift], 2)[0], (false, false));
        // D(2u, v) = 2D(u, v) だけでは、定数倍を保つと言わない
        let twice = row(2, &[], vec![(num(1), vec![arg(&[(0, num(2))]), l(1)]), (num(-2), vec![l(0), l(1)])]);
        assert_eq!(told(&[twice], 2)[0], (false, false));
    }

    #[test]
    fn three_arguments() {
        // 1 つ目で線型。1↔2 の入れ替えだけなら、3 つ目は言えない。巡回なら全部
        let (a, b) = (Poly::var(7), Poly::var(8));
        let neg = |p: &Poly| p.scale(Rat::int(-1)).unwrap();
        let line = row(4, &[7, 8], vec![
            (num(1), vec![arg(&[(0, a.clone()), (1, b.clone())]), l(2), l(3)]),
            (neg(&a), vec![l(0), l(2), l(3)]),
            (neg(&b), vec![l(1), l(2), l(3)]),
        ]);
        let swap = row(3, &[], vec![(num(1), vec![l(0), l(1), l(2)]), (num(1), vec![l(1), l(0), l(2)])]);
        let turn = row(3, &[], vec![(num(1), vec![l(0), l(1), l(2)]), (num(-1), vec![l(1), l(2), l(0)])]);
        let yes = (true, true);
        assert_eq!(told(&[line.clone(), swap], 3), [yes, yes, (false, false)]);
        assert_eq!(told(&[line, turn], 3), [yes, yes, yes]);
    }
}
