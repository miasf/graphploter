//! 終わりの無い数列と、その作用素。
//!
//! 数列は「初めの何項か（1 つずつ）＋ その先の一般項（$n$ の式）」で持つ。項の式の中の $a_{n+1}$・$a_3$ は文字のまま（[`Letter`]）なので、
//! 作用素を何回重ねても、決まっていない $a$ のまま計算が進み、等式は**全部の番号**について式の一致で決まる。
//!
//! - 値が $a$ の項の 1 次式なら、行と列の終わりの無い行列（斜めの帯）として読める（[`Banded`]）。随伴・核・像・固有値・有界かは、ここから決める
//! - 決められないことは [`None`] で返す（呼ぶ側は言わない）

use fieldnum::trees::CollectTree as _;
use std::collections::{BTreeMap, BTreeSet};

use crate::exact::assume::{Assumptions, Props};
use crate::exact::commands;
use crate::exact::diff::{diff, subst_checked};
use crate::exact::num::{self, Rat};
use crate::exact::solve::collect_syms;
use crate::exact::term::{add, mul, sub, Term};
use crate::exact::vanish::{self, Zero};

use super::coef::{whole, Coef, Growth, Zeros};

/// 反例・初めの項を 1 つずつ見る番号の数
const LOOK: i64 = 12;

/// 項の文字: 数列の名前と、番号（`Ok(3)` は $a_3$、`Err(1)` は $a_{n+1}$）
pub(super) type Letter = (String, Result<i64, i64>);

pub(super) fn letter(name: &str, at: Result<i64, i64>) -> Term {
    Term::Sym(match at {
        Ok(k) => format!("{name}_({k})"),
        Err(0) => format!("{name}_(n)"),
        Err(j) if j > 0 => format!("{name}_(n+{j})"),
        Err(j) => format!("{name}_(n-{})", -j),
    })
}

pub(super) fn letter_of(sym: &str) -> Option<Letter> {
    let (name, at) = sym.strip_suffix(')')?.rsplit_once("_(")?;
    let at = match at.strip_prefix('n') {
        Some("") => Err(0),
        Some(j) => Err(j.trim_start_matches('+').parse().ok()?),
        None => Ok(at.parse().ok()?),
    };
    Some((name.into(), at))
}

pub(super) fn letters(t: &Term) -> Vec<(String, Letter)> {
    let mut v = Vec::new();
    collect_syms(t, &mut v);
    v.into_iter().filter_map(|s| letter_of(&s).map(|l| (s, l))).collect()
}

pub(super) fn index() -> Assumptions {
    Assumptions::new().with("n", Props::NATURAL)
}

/// 同じ番号の文字を、まとめて別の式に
fn replace(t: &Term, f: &dyn Fn(&Letter) -> Option<Term>) -> Result<Term, String> {
    // 置き換えた先の文字を、もう一度置き換えないように、いったん別の名前に
    let mut out = t.clone();
    let found: Vec<(String, Term)> = letters(t).into_iter().filter_map(|(s, l)| f(&l).map(|v| (s, v))).collect();
    let hide = |k: usize| format!("#{k}");
    let bad = |_| "0 で割る項があります".to_string();
    for (k, (s, _)) in found.iter().enumerate() {
        out = subst_checked(&out, s, &Term::Sym(hide(k))).map_err(bad)?;
    }
    for (k, (_, v)) in found.iter().enumerate() {
        out = subst_checked(&out, &hide(k), v).map_err(bad)?;
    }
    Ok(out)
}

/// 数列 1 つ。番号は `start` から
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Seq {
    pub start: i64,
    pub head: Vec<Term>,
    /// `start + head.len()` 以上の n での一般項
    pub tail: Term,
}

/// 等式の答え
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Verdict {
    True,
    /// 外れる番号・そこでの左右の値・そのときの数列（名前と、有限個だけ 0 でない項）
    False { at: i64, left: Term, right: Term, example: Vec<(String, BTreeMap<i64, Rat>)> },
    Unknown,
}

impl Seq {
    pub fn generic(name: &str, start: i64) -> Seq {
        Seq { start, head: Vec::new(), tail: letter(name, Err(0)) }
    }

    pub fn zero(start: i64) -> Seq {
        Seq { start, head: Vec::new(), tail: Term::zero() }
    }

    /// 一般項の始まる番号
    pub fn from(&self) -> i64 {
        self.start + self.head.len() as i64
    }

    /// k 番目の項
    pub fn at(&self, k: i64) -> Result<Term, String> {
        if k < self.start {
            return Err(format!("{k} 番目の項はありません（番号は {} から）", self.start));
        }
        if let Some(t) = self.head.get((k - self.start) as usize) {
            return Ok(t.clone());
        }
        let t = replace(&self.tail, &|(name, at)| at.err().map(|j| letter(name, Ok(k + j))))?;
        subst_checked(&t, "n", &Term::int(k)).map_err(|()| format!("{k} 番目の項が決まりません（0 で割っています）"))
    }

    /// 番号を j だけ進めた一般項 $(\cdot)_{n+j}$
    pub fn ahead(&self, j: i64) -> Result<Term, String> {
        let t = replace(&self.tail, &|(name, at)| at.err().map(|i| letter(name, Err(i + j))))?;
        subst_checked(&t, "n", &add(vec![Term::Sym("n".into()), Term::int(j)])).map_err(|()| "一般項が決まりません".into())
    }

    /// 初めの項を h 個に増やす
    pub fn grown(&self, h: usize) -> Result<Seq, String> {
        let mut out = self.clone();
        for k in self.head.len()..h {
            out.head.push(self.at(self.start + k as i64)?);
        }
        Ok(out)
    }

    /// 2 つの数列から、項ごとに
    pub fn zip(&self, o: &Seq, f: &dyn Fn(Term, Term) -> Term) -> Result<Seq, String> {
        let h = self.head.len().max(o.head.len());
        let (a, b) = (self.grown(h)?, o.grown(h)?);
        Ok(Seq { start: self.start, head: a.head.into_iter().zip(b.head).map(|(x, y)| commands::expand(&f(x, y))).collect(), tail: commands::expand(&f(a.tail, b.tail)) }.trimmed())
    }

    pub fn map(&self, f: &dyn Fn(Term) -> Term) -> Seq {
        Seq { start: self.start, head: self.head.iter().map(|t| commands::expand(&f(t.clone()))).collect(), tail: commands::expand(&f(self.tail.clone())) }.trimmed()
    }

    /// 一般項を、公比と分数式の形 $\sum\rho^nR(n)$ にそろえる（$\frac12\cdot2^{2-n}$ を $2(\frac12)^n$ に）
    pub fn neat(mut self) -> Seq {
        if let Some(c) = Coef::read(&self.tail, "n").filter(|_| letters(&self.tail).is_empty()) {
            self.tail = c.term("n");
        }
        self
    }

    /// 決まらない（0 で割る）項の番号。係数が分数式の形なら、全部の番号から
    pub fn broken(&self) -> Option<i64> {
        let t = commands::expand(&self.tail);
        let mut parts = Vec::new();
        let mut rest = t.clone();
        for (s, _) in letters(&t) {
            parts.extend(diff(&t, &s).ok());
            rest = subst_checked(&rest, &s, &Term::zero()).unwrap_or(Term::zero());
        }
        parts.push(rest);
        let far = parts.iter().filter_map(|c| Coef::read(c, "n")?.poles(self.from())?.first().copied()).min();
        (self.start..self.from() + LOOK).find(|k| self.at(*k).is_err()).or(far)
    }

    /// 一般項と同じ、初めの項を外す
    pub fn trimmed(mut self) -> Seq {
        while let Some(last) = self.head.last() {
            let short = Seq { head: self.head[..self.head.len() - 1].to_vec(), ..self.clone() };
            // 番号の無い項 a_0 が要るなら、一般項では書けない
            match short.at(short.from()) {
                Ok(t) if commands::expand(&t) == commands::expand(last) && letters(&t).iter().all(|l| l.1 .1.is_ok_and(|k| k >= self.start)) => self = short,
                _ => break,
            }
        }
        self
    }

    /// 文字の数列を、決まった数列に替える
    pub fn put(&self, name: &str, value: &Seq) -> Result<Seq, String> {
        // 一般項の a_{n+j} が、値の一般項の範囲に入る所から
        let low = letters(&self.tail).iter().filter(|(_, l)| l.0 == name).filter_map(|(_, l)| l.1.err()).min().unwrap_or(0);
        let h = self.head.len().max((value.from() - low - self.start).max(0) as usize);
        let own = self.grown(h)?;
        let fill = |t: &Term| -> Result<Term, String> {
            let fault = std::cell::RefCell::new(None);
            let out = replace(t, &|(n, at)| {
                if n != name {
                    return None;
                }
                let v = match at {
                    Ok(k) => value.at(*k),
                    Err(j) => value.ahead(*j),
                };
                v.map_err(|e| *fault.borrow_mut() = Some(e)).ok()
            })?;
            fault.into_inner().map_or(Ok(out), Err)
        };
        Ok(Seq { start: self.start, head: own.head.iter().map(fill).collect::<Result<_, _>>()?, tail: fill(&own.tail)? })
    }

    /// 差が 0 か（全部の番号・全部の数列で）
    pub fn same(&self, o: &Seq) -> Result<Verdict, String> {
        let h = self.head.len().max(o.head.len());
        let (a, b) = (self.grown(h)?, o.grown(h)?);
        let d = Seq { start: a.start, head: a.head.iter().zip(&b.head).map(|(x, y)| sub(x.clone(), y.clone())).collect(), tail: sub(a.tail.clone(), b.tail.clone()) };
        let mut open = false;
        for t in &d.head {
            open |= !matches!(vanish::decide(t, &index(), &[], &Default::default()), Zero::Always(_));
        }
        open |= !vanishes(&d.tail);
        if !open {
            return Ok(Verdict::True);
        }
        // 外れる例: 番号の小さい所から、1 つの項だけ 1 の数列・全部 1 の数列で
        for k in d.start..d.from() + LOOK {
            let Ok(t) = d.at(k) else { continue };
            let t = commands::expand(&t);
            if t.is_zero() {
                continue;
            }
            let own = letters(&t);
            let names: BTreeSet<&String> = own.iter().map(|(_, l)| &l.0).collect();
            let mut tries: Vec<Vec<(String, BTreeMap<i64, Rat>)>> = Vec::new();
            if own.is_empty() {
                tries.push(Vec::new());
            }
            for v in [1, 2, -1] {
                for (_, (name, at)) in &own {
                    let Ok(i) = at else { continue };
                    tries.push(names.iter().map(|n| ((*n).clone(), if *n == name { BTreeMap::from([(*i, whole(v))]) } else { BTreeMap::new() })).collect());
                }
                tries.push(names.iter().map(|n| ((*n).clone(), own.iter().filter(|(_, l)| l.0 == **n).filter_map(|(_, l)| l.1.ok()).map(|i| (i, whole(v))).collect_tree())).collect());
            }
            for example in tries {
                let fill = |t: &Term| {
                    replace(t, &|(n, at)| {
                        let k = at.ok()?;
                        example.iter().find(|e| e.0 == *n).map(|e| Term::Num(e.1.get(&k).cloned().unwrap_or(Rat::ZERO)))
                    })
                };
                let (Ok(l), Ok(r)) = (a.at(k).and_then(|t| fill(&t)), b.at(k).and_then(|t| fill(&t))) else { continue };
                if matches!(vanish::decide(&sub(l.clone(), r.clone()), &index(), &[], &Default::default()), Zero::Never(..)) {
                    return Ok(Verdict::False { at: k, left: l, right: r, example });
                }
            }
        }
        Ok(Verdict::Unknown)
    }

    pub fn names(&self) -> BTreeSet<String> {
        self.head.iter().chain([&self.tail]).flat_map(letters).map(|l| l.1 .0).collect()
    }

    /// 文字 `name` についての、帯の行列。1 次式でない・定数の項があれば None
    pub fn banded(&self, name: &str) -> Option<Banded> {
        let row = |t: &Term| -> Option<BTreeMap<Result<i64, i64>, Coef>> {
            let t = commands::expand(t);
            let mut out = BTreeMap::new();
            let mut rest = t.clone();
            for (s, (n, at)) in letters(&t) {
                if n != name {
                    return None;
                }
                let c = diff(&t, &s).ok()?;
                if !letters(&c).is_empty() {
                    return None;
                }
                rest = subst_checked(&rest, &s, &Term::zero()).ok()?;
                let c = Coef::read(&c, "n")?;
                if !c.is_zero() {
                    out.insert(at, c);
                }
            }
            commands::expand(&rest).is_zero().then_some(out)
        };
        let head = self.head.iter().map(|t| row(t)?.into_iter().map(|(k, c)| Some((k.ok()?, c.at(0)?))).collect::<Option<BTreeMap<i64, Rat>>>()).collect::<Option<Vec<_>>>()?;
        // 一般項に a_1 のような決まった番号の項があれば、帯ではない
        let tail = row(&self.tail)?.into_iter().map(|(k, c)| Some((k.err()?, c))).collect::<Option<BTreeMap<i64, Coef>>>()?;
        Some(Banded { start: self.start, head, tail })
    }
}

/// 一般項の差が、全部の番号で 0 か
fn vanishes(t: &Term) -> bool {
    let t = commands::expand(t);
    if t.is_zero() {
        return true;
    }
    // 1 次式なら、係数ごとに（公比と分数式の形なら、もれなく決まる）
    let own = letters(&t);
    let parts: Option<Vec<Term>> = (|| {
        let mut rest = t.clone();
        let mut out = Vec::new();
        for (s, _) in &own {
            let c = diff(&t, s).ok()?;
            if !letters(&c).is_empty() {
                return None;
            }
            rest = subst_checked(&rest, s, &Term::zero()).ok()?;
            out.push(c);
        }
        out.push(rest);
        Some(out)
    })();
    let zero = |t: &Term| match Coef::read(t, "n") {
        // 公比と分数式の形は 1 通りなので、0 でなければ 0 にならない番号がある
        Some(c) => c.is_zero(),
        None => matches!(vanish::decide(t, &index(), &[], &Default::default()), Zero::Always(_)),
    };
    parts.unwrap_or_else(|| vec![t]).iter().all(zero)
}

/// 斜めの帯の行列: 初めの行は 1 つずつ（列の番号 → 成分）、その先は $c_j(n)$（$n$ 行目の $n+j$ 列目）
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Banded {
    pub start: i64,
    pub head: Vec<BTreeMap<i64, Rat>>,
    pub tail: BTreeMap<i64, Coef>,
}

/// 数列の全部の空間での、作用素の性質（分かったものだけ）
#[derive(Debug, Clone, Default, PartialEq)]
pub(super) struct Facts {
    /// 核の次元と、有限個だけ 0 でない核の元
    pub kernel: Option<(usize, Vec<BTreeMap<i64, Rat>>)>,
    /// 像に入らない向きの次元
    pub missing: Option<usize>,
}

/// 固有値について分かったこと
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Eigen {
    /// どの数も固有値でない
    Nothing,
    /// $n$ 番目の対角の成分の全部
    Diagonal(Coef),
    /// $(1,\lambda,\lambda^2,\dots)$ が、どの λ でも固有ベクトル（$\ell^2$ なら $|\lambda|<1$）
    Powers,
}

impl Banded {
    pub fn from(&self) -> i64 {
        self.start + self.head.len() as i64
    }

    /// n 行 m 列の成分
    pub fn entry(&self, n: i64, m: i64) -> Option<Rat> {
        if n < self.from() {
            return Some(self.head.get((n - self.start) as usize)?.get(&m).cloned().unwrap_or(Rat::ZERO));
        }
        self.tail.get(&(m - n)).map_or(Some(Rat::ZERO), |c| c.at(n))
    }

    /// 転置（実数の随伴）
    pub fn transpose(&self) -> Option<Seq> {
        let high = self.tail.keys().copied().max().unwrap_or(0);
        let wide = self.head.iter().filter_map(|r| r.keys().copied().max()).max().unwrap_or(self.start - 1);
        // m 列目に届くのが一般項だけになる所: m − j ≥ from
        let from = (self.from() + high).max(wide + 1).max(self.start);
        let name = "b";
        let mut head = Vec::new();
        for m in self.start..from {
            let mut sum = Vec::new();
            for n in self.start..=self.from().max(m - self.tail.keys().copied().min().unwrap_or(0)) {
                let c = self.entry(n, m)?;
                sum.push(mul(vec![Term::Num(c), letter(name, Ok(n))]));
            }
            head.push(add(sum));
        }
        let mut sum = Vec::new();
        for (j, c) in &self.tail {
            let c = subst_checked(&c.term("n"), "n", &add(vec![Term::Sym("n".into()), Term::int(-j)])).ok()?;
            sum.push(mul(vec![c, letter(name, Err(-j))]));
        }
        Some(Seq { start: self.start, head, tail: commands::expand(&add(sum)) }.trimmed())
    }

    /// 一番先の列の係数が 0 にならない番号から先を、項を順に決める式と見て、核と像の次元を数える
    pub fn facts(&self) -> Facts {
        let Some((&top, lead)) = self.tail.last_key_value() else { return Facts::default() };
        let Zeros::Few(z) = lead.zeros(self.from()) else { return Facts::default() };
        // ここから先の行は、a_{n+top} を、前の項から決める
        let wide = self.head.iter().filter_map(|r| r.keys().copied().max()).max().unwrap_or(self.start - 1);
        let from = z.last().map_or(self.from(), |k| k + 1).max(wide - top + 1).max(self.start - top);
        if from - self.start > 60 {
            return Facts::default();
        }
        let rows: Vec<i64> = (self.start..from).collect();
        let cols: Vec<i64> = (self.start..from + top).collect();
        let Some(m) = rows.iter().map(|n| cols.iter().map(|m| self.entry(*n, *m)).collect::<Option<Vec<_>>>()).collect::<Option<Vec<_>>>() else { return Facts::default() };
        let (rank, null) = eliminate(m, cols.len());
        // 核の元を、その先の行で延ばす。すぐ 0 が続けば、有限個だけ 0 でない元
        let band = top - self.tail.keys().next().copied().unwrap_or(0);
        let mut found = Vec::new();
        for v in &null {
            let mut a: BTreeMap<i64, Rat> = cols.iter().zip(v).filter(|(_, x)| !x.is_zero()).map(|(m, x)| (*m, x.clone())).collect_tree();
            let mut whole = true;
            for n in from..from + band + LOOK {
                let s = self.tail.iter().filter(|(j, _)| **j != top).try_fold(Rat::ZERO, |s, (j, c)| Some(s + c.at(n)? * a.get(&(n + j)).cloned().unwrap_or(Rat::ZERO)));
                let (Some(c), Some(s)) = (lead.at(n).filter(|c| !c.is_zero()), s) else {
                    whole = false;
                    break;
                };
                if !s.is_zero() {
                    a.insert(n + top, -s / c);
                }
            }
            // 帯の幅だけ 0 が続けば、その先もずっと 0
            if whole && a.keys().last().is_none_or(|k| from + band + LOOK - 1 + top - k >= band.max(1)) {
                found.push(a);
            }
        }
        let missing = rows.len() - rank;
        Facts { kernel: Some((null.len(), found)), missing: Some(missing) }
    }

    /// $\ell^2$ で有界か。係数が全部有界なら真、1 つでも限りなく大きくなれば偽
    pub fn bounded(&self) -> Option<bool> {
        let g: Vec<Growth> = self.tail.values().map(Coef::growth).collect::<Option<_>>()?;
        Some(!g.contains(&Growth::Unbounded))
    }

    /// 帯が 1 本で、係数の大きさがいつも同じ数 c なら、c
    pub fn steady(&self) -> Option<Rat> {
        let (_, c) = self.single()?;
        let size = |r: Rat| if num::sign(&r) < 0 { -r } else { r };
        let at = size(c.at(self.from())?);
        let square = Coef::read(&crate::exact::assume::refine(&mul(vec![c.term("n"), c.term("n")]), &index()), "n")?;
        (square == Coef::constant(&at * &at)).then_some(at)
    }

    /// 帯が 1 本で、初めの行がすべて 0 なら、そのずれと係数
    pub fn single(&self) -> Option<(i64, &Coef)> {
        let mut it = self.tail.iter();
        let (j, c) = it.next()?;
        (it.next().is_none() && self.head.iter().all(BTreeMap::is_empty)).then_some((*j, c))
    }

    /// 対角の作用素の、$n$ 番目の成分（初めの行も同じ式のときだけ）
    pub fn diagonal(&self) -> Option<&Coef> {
        self.single().filter(|(j, _)| *j == 0 && self.head.is_empty()).map(|s| s.1)
    }

    pub fn eigen(&self) -> Option<Eigen> {
        if let Some(c) = self.diagonal() {
            return Some(Eigen::Diagonal(c.clone()));
        }
        let (j, c) = self.single()?;
        // 右へずらす: T a = λa の 1 番目から順に、λ ≠ 0 なら a_1 = 0, a_2 = 0, … 。λ = 0 は核
        if j < 0 {
            return (self.facts().kernel?.0 == 0).then_some(Eigen::Nothing);
        }
        (j == 1 && self.head.is_empty() && *c == Coef::constant(Rat::ONE)).then_some(Eigen::Powers)
    }

    /// 行と列の並び（左上の size × size）
    pub fn corner(&self, size: usize) -> Option<Vec<Vec<Rat>>> {
        let n = size as i64;
        (0..n).map(|i| (0..n).map(|j| self.entry(self.start + i, self.start + j)).collect()).collect()
    }
}

/// 行の並びの階数と、核の基底
pub(super) fn eliminate(mut m: Vec<Vec<Rat>>, cols: usize) -> (usize, Vec<Vec<Rat>>) {
    let mut pivots = Vec::new();
    let mut r = 0;
    for c in 0..cols {
        let Some(k) = (r..m.len()).find(|k| !m[*k][c].is_zero()) else { continue };
        m.swap(r, k);
        let p = m[r][c].clone();
        m[r].iter_mut().for_each(|x| *x = x.clone() / p.clone());
        let row = m[r].clone();
        for (k, other) in m.iter_mut().enumerate() {
            if k != r && !other[c].is_zero() {
                let f = other[c].clone();
                other.iter_mut().zip(&row).for_each(|(x, y)| *x = x.clone() - f.clone() * y.clone());
            }
        }
        pivots.push(c);
        r += 1;
    }
    let null = (0..cols).filter(|c| !pivots.contains(c)).map(|free| {
        let mut v = vec![Rat::ZERO; cols];
        v[free] = Rat::ONE;
        for (k, p) in pivots.iter().enumerate() {
            v[*p] = -m[k][free].clone();
        }
        v
    }).collect();
    (r, null)
}

/// 符号の決まった一般項の絶対値（決められなければ None）。`from` 以上の全部の番号で正しいもの
pub(super) fn absolute(t: &Term, from: i64) -> Option<Term> {
    use crate::exact::assume::{sign, Sign};
    let a = index();
    match sign(t, &a) {
        Sign::Pos | Sign::NonNeg | Sign::Zero => return Some(t.clone()),
        Sign::Neg | Sign::NonPos => return Some(mul(vec![Term::int(-1), t.clone()])),
        _ => {}
    }
    // c·r^n·残り に分けて、因子ごとに
    if let Term::Mul(v) = t {
        return v.iter().map(|x| absolute(x, from)).collect::<Option<Vec<_>>>().map(mul);
    }
    if let Term::Pow(b, e) = t {
        if b.as_rat().is_some_and(|r| num::sign(r) < 0) && crate::exact::assume::is_integer(e, &a) {
            return Some(crate::exact::term::pow(mul(vec![Term::int(-1), (**b).clone()]), (**e).clone()));
        }
        let own = absolute(b, from)?;
        return match e.as_rat().and_then(super::coef::small) {
            Some(k) => Some(crate::exact::term::pow(own, Term::int(k))),
            // √ などは、中が 0 以上のとき
            None => (own == **b && crate::exact::assume::is_real(e, &a)).then(|| t.clone()),
        };
    }
    if let Term::Fn(crate::functions::Func::Ln, v) = t {
        // ln u は、u が 1 より大きければ正、小さければ負
        let c = Coef::read(&sub(v[0].clone(), Term::one()), "n")?;
        // ln 1 = 0 で始まってもよい
        let first = c.at(from).is_some_and(|v| v.is_zero());
        let sign = c.steady_sign(if first { from + 1 } else { from })?;
        return Some(if sign > 0 { t.clone() } else { mul(vec![Term::int(-1), t.clone()]) });
    }
    match Coef::read(t, "n")?.steady_sign(from)? {
        1 => Some(t.clone()),
        _ => Some(mul(vec![Term::int(-1), t.clone()])),
    }
}
