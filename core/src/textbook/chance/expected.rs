//! 平均・分散・標準偏差・相関・条件つき平均・確率の入った式を、文字のままの決まった形（多項式の比）にそろえる。
//!
//! 文字は [`Atom`] の表に登録した名前。どの分布でも成り立つ次の決まりだけを使うので、そろえた形が同じなら、両辺はいつも等しい。
//!
//! - 平均の線形性。積の平均 `⟨X^1·Y^1⟩` は 1 つの文字。独立な組なら積に分ける
//! - $E[h(Y)\,U\mid Y]=h(Y)\,E[U\mid Y]$・$E[E[U\mid Y]\,h(Y)]=E[U\,h(Y)]$（条件の入れ子は粗い方へ）
//! - 確率は、起こったことの印（1 か 0）の平均。印は 2 乗しても同じで、$1_{u<0}=1-1_{u>0}-1_{u=0}$
//! - 分布を書いた確率変数の積率は、分布の式（[`super::laws`]）。独立で同じ分布の $X_1,\dots,X_n$（[`Sample`]）は、べきの和 $S_p=\sum X_i^p$ を文字にし、
//!   $E[S_pS_q]=nE[X^{p+q}]+n(n-1)E[X^p]E[X^q]$（同じ番号になる組の分け方ごとの和）で個数の文字のまま開く
//! - $\lvert ab\rvert=\lvert a\rvert\lvert b\rvert$・$\sqrt u^2=u$・$e^{a+b}=e^ae^b$

use fieldnum::trees::CollectTree as _;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};

use super::finite::Range;
use super::laws::Law;
use super::poly::{Frac, Key, Poly};
use super::tree::{index, number, Given, Head, Link, Tree};
use crate::exact::num::{as_int, rat_of_literal, Rat};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr, Rel};

/// 名前 1 つの中身
#[derive(Clone, Debug)]
pub(super) enum Atom {
    /// 積の平均（`by` が空でなければ、その文字を条件にした平均で、確率変数）
    Mean { key: Key, by: BTreeSet<String> },
    Abs(Poly),
    Root(Poly),
    Inverse(Poly),
    /// 指数関数と、その逆数の名前
    Exp(String),
    Ln(Frac),
    /// $u>0$ の印
    Above(Poly),
    /// $u=0$ の印
    At(Poly),
    /// $\sum_iX_i^p$
    Power(u32),
    Other,
}

/// 独立で同じ分布の $X_1,\dots,X_n$
#[derive(Clone)]
pub(super) struct Sample {
    /// $X$
    pub letter: String,
    /// $n$
    pub count: String,
}

/// 虚数単位（特性関数 $E[e^{itX}]$）
pub(super) const UNIT: &str = "ⅈ";

struct Info {
    atom: Atom,
    /// 中で使う確率変数（空なら、ただの数）
    letters: BTreeSet<String>,
}

pub(super) struct Page<'a> {
    pub tree: &'a Tree,
    pub random: BTreeMap<String, Range>,
    pub fixed: BTreeMap<String, Range>,
    pub values: BTreeMap<String, Rat>,
    pub apart: BTreeSet<(String, String)>,
    /// 組の独立でなく、全部まとめて独立か（別々に書いた分布）
    pub together: bool,
    pub bound: Vec<(String, u32, Expr)>,
    /// 分布の決まった確率変数（母数は文字でもよい）
    pub laws: BTreeMap<String, Law>,
    pub sample: Option<Sample>,
    /// 正と決めた式（条件 $a<b$ の $b-a$）
    pub positives: Vec<Poly>,
    /// いま中にいる和の番号
    open: RefCell<Vec<String>>,
    table: RefCell<BTreeMap<String, Info>>,
    steps: Cell<usize>,
}

fn int(n: i64) -> Poly {
    Poly::num(Rat::from(n))
}

fn whole(p: Poly) -> Frac {
    Frac::of(p)
}

/// 多項式の、決まった書き方
fn written(p: &Poly) -> String {
    p.0.iter().map(|(k, c)| format!("{c}{}", k.iter().map(|(n, e)| format!("*{n}^{e}")).collect::<String>())).collect::<Vec<_>>().join("+")
}

/// 多項式の 2 乗なら、その多項式
fn square_root(p: &Poly) -> Option<Poly> {
    let names = p.letters();
    // 文字の順の辞書式で、いちばん大きい項
    let top = |p: &Poly| {
        p.0.iter().max_by(|a, b| names.iter().map(|n| a.0.get(n).copied().unwrap_or(0)).cmp(names.iter().map(|n| b.0.get(n).copied().unwrap_or(0)))).map(|(k, c)| (k.clone(), c.clone()))
    };
    let (k, c) = top(p)?;
    if k.values().any(|e| e % 2 == 1) || c <= Rat::ZERO {
        return None;
    }
    let part = |n: crate::exact::num::Int| crate::exact::num::exact_root(&n, 2);
    let lead = Rat::from(part(c.numerator().clone())?) / Rat::from(part(c.denominator().clone().into())?);
    let first: Key = k.iter().map(|(n, e)| (n.clone(), e / 2)).collect_tree();
    let mut out = Poly(BTreeMap::from([(first.clone(), lead.clone())]));
    for _ in 0..12 {
        let rest = p.sub(&out.mul(&out)?);
        let Some((k, c)) = top(&rest) else { return Some(out) };
        let mut next = Key::new();
        for n in &names {
            let (e, f) = (k.get(n).copied().unwrap_or(0), first.get(n).copied().unwrap_or(0));
            let e = e.checked_sub(f)?;
            if e > 0 {
                next.insert(n.clone(), e);
            }
        }
        out = out.add(&Poly(BTreeMap::from([(next, c / (lead.clone() * Rat::from(2)))])));
    }
    None
}

/// 共通の因子: 初めの項の係数の大きさ・どの項にもある文字・残り
pub(super) fn content(p: &Poly) -> Option<(Rat, Key, Poly)> {
    let (first, lead) = p.0.iter().next()?;
    let scale = if *lead < Rat::ZERO { -lead.clone() } else { lead.clone() };
    let mut common = first.clone();
    for k in p.0.keys() {
        common = common.into_iter().filter_map(|(n, e)| k.get(&n).map(|f| (n, e.min(*f)))).collect_tree();
    }
    let rest = p.0.iter().map(|(k, c)| {
        let k = k.iter().filter_map(|(n, e)| Some((n.clone(), e - common.get(n).copied().unwrap_or(0))).filter(|t| t.1 > 0)).collect_tree();
        (k, c.clone() / scale.clone())
    });
    Some((scale.clone(), common.clone(), Poly(rest.collect_tree())))
}

impl<'a> Page<'a> {
    pub fn new(tree: &'a Tree) -> Page<'a> {
        Page { tree, random: BTreeMap::new(), fixed: BTreeMap::new(), values: BTreeMap::new(), apart: BTreeSet::new(), together: false, bound: Vec::new(), laws: BTreeMap::new(), sample: None, positives: Vec::new(), open: RefCell::new(Vec::new()), table: RefCell::new(BTreeMap::new()), steps: Cell::new(0) }
    }

    /// 同じ条件で、別の木を読む
    pub fn with<'b>(&self, tree: &'b Tree) -> Page<'b> {
        Page { tree, random: self.random.clone(), fixed: self.fixed.clone(), values: self.values.clone(), apart: self.apart.clone(), together: self.together, bound: self.bound.clone(), laws: self.laws.clone(), sample: self.sample.clone(), positives: self.positives.clone(), open: RefCell::new(Vec::new()), table: RefCell::new(BTreeMap::new()), steps: Cell::new(0) }
    }

    pub fn atom(&self, name: &str) -> Option<Atom> {
        self.table.borrow().get(name).map(|i| i.atom.clone())
    }

    fn put(&self, name: String, atom: Atom, letters: BTreeSet<String>) -> Poly {
        let p = Poly::var(&name);
        self.table.borrow_mut().entry(name).or_insert(Info { atom, letters });
        p
    }

    /// 名前が使う確率変数
    pub fn uses(&self, name: &str) -> BTreeSet<String> {
        if let Some(i) = self.table.borrow().get(name) {
            return i.letters.clone();
        }
        if self.random.contains_key(name) { BTreeSet::from([name.to_string()]) } else { BTreeSet::new() }
    }

    fn uses_all<'b>(&self, names: impl IntoIterator<Item = &'b String>) -> BTreeSet<String> {
        names.into_iter().flat_map(|n| self.uses(n)).collect()
    }

    fn uses_poly(&self, p: &Poly) -> BTreeSet<String> {
        self.uses_all(&p.letters())
    }

    /// いつも 0 以上の名前か
    pub fn never_negative(&self, name: &str) -> bool {
        if let Some(i) = self.table.borrow().get(name) {
            return match &i.atom {
                Atom::Abs(_) | Atom::Root(_) | Atom::Exp(_) | Atom::Above(_) | Atom::At(_) => true,
                Atom::Mean { key, .. } => key.iter().all(|(n, e)| e % 2 == 0 || self.never_negative(n)),
                Atom::Inverse(p) => p.0.len() == 1 && p.letters().iter().all(|n| self.declared(n)),
                _ => false,
            };
        }
        self.declared(name)
    }

    /// 0 以上と決めた文字か
    fn declared(&self, name: &str) -> bool {
        name == "π" || self.random.get(name).or_else(|| self.fixed.get(name)).is_some_and(|r| !matches!(r, Range::Real | Range::Negative))
    }

    /// 式が正（1）か負（−1）か、条件から分かれば
    fn sign_of(&self, p: &Poly) -> Option<i32> {
        let strict = |p: &Poly| !p.is_zero() && self.plainly(p) && p.0.keys().any(|k| k.iter().all(|(n, _)| self.fixed.get(n).is_some_and(|r| matches!(r, Range::Positive | Range::Natural))));
        let known = |p: &Poly| {
            strict(p) || self.positives.iter().any(|q| {
                let Some((k, c)) = q.0.iter().next() else { return false };
                p.0.get(k).is_some_and(|v| {
                    let s = v.clone() / c.clone();
                    s > Rat::ZERO && *p == q.scale(&s)
                })
            })
        };
        if known(p) {
            Some(1)
        } else if known(&p.scale(&-Rat::ONE)) {
            Some(-1)
        } else {
            None
        }
    }

    /// 係数と文字の符号だけで、いつも 0 以上と分かるか
    pub fn plainly(&self, p: &Poly) -> bool {
        p.0.iter().all(|(k, c)| *c >= Rat::ZERO && k.iter().all(|(n, e)| e % 2 == 0 || self.never_negative(n)))
    }

    /// 2 乗した根号・絶対値などを消す
    pub fn tidy(&self, p: &Poly) -> Option<Poly> {
        let mut p = p.clone();
        'again: for _ in 0..200 {
            for (k, c) in &p.0 {
                let Some((rest, by)) = self.rule(k) else { continue };
                let one = Poly(BTreeMap::from([(rest, c.clone())])).mul(&by)?;
                let mut left = p.clone();
                left.0.remove(k);
                p = left.add(&one);
                continue 'again;
            }
            return Some(p);
        }
        None
    }

    fn rule(&self, key: &Key) -> Option<(Key, Poly)> {
        let table = self.table.borrow();
        let less = |n: &String, by: u32| {
            let mut k = key.clone();
            match k.get(n).copied() {
                Some(e) if e > by => k.insert(n.clone(), e - by),
                _ => k.remove(n),
            };
            k
        };
        for (n, e) in key {
            if n == UNIT && *e >= 2 {
                return Some((less(n, 2), int(-1)));
            }
            let Some(info) = table.get(n) else { continue };
            match &info.atom {
                Atom::Abs(u) if *e >= 2 => return Some((less(n, 2), u.mul(u)?)),
                Atom::Root(u) if *e >= 2 => return Some((less(n, 2), u.clone())),
                Atom::Above(_) | Atom::At(_) if *e >= 2 => return Some((less(n, e - 1), int(1))),
                Atom::Above(u) | Atom::At(u) => {
                    let above = matches!(info.atom, Atom::Above(_));
                    for m in key.keys().filter(|m| *m != n) {
                        let (v, other) = match table.get(m).map(|i| &i.atom) {
                            Some(Atom::Above(v)) => (v, true),
                            Some(Atom::At(v)) => (v, false),
                            _ => continue,
                        };
                        // 同じ量の、0 より大きいと 0 に等しい
                        if u == v && above != other {
                            return Some((Key::new(), int(0)));
                        }
                        // u − v が正の数: v > 0・v = 0 なら u > 0
                        let gap = u.sub(v);
                        if gap.letters().iter().any(|l| !matches!(table.get(l), None) || self.random.contains_key(l)) {
                            continue;
                        }
                        match (above, other, self.sign_of(&gap)) {
                            (true, _, Some(1)) => return Some((less(n, *e), int(1))),
                            (true, false, Some(-1)) | (false, false, Some(_)) => return Some((Key::new(), int(0))),
                            _ => {}
                        }
                    }
                }
                Atom::Exp(other) if key.contains_key(other) && other != n => {
                    let mut k = less(n, 1);
                    match k.get(other).copied() {
                        Some(f) if f > 1 => k.insert(other.clone(), f - 1),
                        _ => k.remove(other),
                    };
                    return Some((k, int(1)));
                }
                Atom::Inverse(u) => {
                    if let (1, Some((k1, _))) = (u.0.len(), u.0.iter().next()) {
                        if let Some(m) = k1.keys().next().filter(|m| k1.len() == 1 && k1[*m] == 1 && key.contains_key(*m)) {
                            let mut k = less(n, 1);
                            match k.get(m).copied() {
                                Some(f) if f > 1 => k.insert(m.clone(), f - 1),
                                _ => k.remove(m),
                            };
                            return Some((k, int(1)));
                        }
                    }
                }
                _ => {}
            }
        }
        None
    }

    fn tidied(&self, f: &Frac) -> Option<Frac> {
        Some(Frac(self.tidy(&f.0)?, self.tidy(&f.1)?))
    }

    fn times(&self, a: &Frac, b: &Frac) -> Option<Frac> {
        self.tidied(&a.mul(b)?)
    }

    /// $\frac ab$。確率変数で割るところは、逆数の文字に
    fn over(&self, a: &Frac, b: &Frac) -> Option<Frac> {
        let inverse = Frac(b.1.clone(), b.0.clone());
        (!inverse.1.is_zero()).then_some(())?;
        if self.uses_poly(&inverse.1).is_empty() {
            return self.times(a, &inverse);
        }
        let (scale, common, rest) = content(&inverse.1)?;
        let mut by = Poly::num(Rat::ONE / scale);
        let mut below = Poly::num(Rat::ONE);
        for (n, e) in &common {
            for _ in 0..*e {
                match self.atom(n) {
                    Some(Atom::Exp(other)) => by = by.mul(&Poly::var(&other))?,
                    _ if self.uses(n).is_empty() => below = below.mul(&Poly::var(n))?,
                    _ => by = by.mul(&self.put(format!("inv[{n}]"), Atom::Inverse(Poly::var(n)), self.uses(n)))?,
                }
            }
        }
        if rest != int(1) {
            by = by.mul(&self.put(format!("inv[{}]", written(&rest)), Atom::Inverse(rest.clone()), self.uses_poly(&rest)))?;
        }
        self.times(a, &self.times(&Frac(inverse.0, Poly::num(Rat::ONE)), &Frac(by, below))?)
    }

    fn abs_poly(&self, p: &Poly) -> Option<Poly> {
        if p.is_zero() {
            return Some(p.clone());
        }
        let (scale, common, rest) = content(p)?;
        let mut out = Poly::num(scale);
        for (n, e) in &common {
            let base = Poly::var(n);
            for _ in 0..e - e % 2 {
                out = out.mul(&base)?;
            }
            if e % 2 == 1 {
                let minus = self.fixed.get(n) == Some(&Range::Negative) || self.random.get(n) == Some(&Range::Negative);
                let one = if minus { base.scale(&-Rat::ONE) } else if self.never_negative(n) { base } else { self.put(format!("abs[{n}]"), Atom::Abs(Poly::var(n)), self.uses(n)) };
                out = out.mul(&one)?;
            }
        }
        let turned = rest.0.values().next().is_some_and(|c| *c < Rat::ZERO);
        let rest = if turned { rest.scale(&-Rat::ONE) } else { rest };
        if self.plainly(&rest) {
            return out.mul(&rest);
        }
        match self.sign_of(&rest) {
            Some(1) => return out.mul(&rest),
            Some(_) => return out.mul(&rest.scale(&-Rat::ONE)),
            None => {}
        }
        out.mul(&self.put(format!("abs[{}]", written(&rest)), Atom::Abs(rest.clone()), self.uses_poly(&rest)))
    }

    /// $\lvert f\rvert$
    pub fn abs(&self, f: &Frac) -> Option<Frac> {
        self.tidied(&Frac(self.abs_poly(&f.0)?, self.abs_poly(&f.1)?))
    }

    /// 0 以上の多項式の平方根
    fn root_poly(&self, p: &Poly) -> Option<Poly> {
        if p.is_zero() {
            return Some(p.clone());
        }
        // 定数 × 多項式の 2 乗
        if p.0.len() > 1 {
            for c in p.0.values().filter(|c| **c > Rat::ZERO) {
                if let Some(half) = square_root(&p.scale(&(Rat::ONE / c.clone()))) {
                    return self.root_poly(&Poly::num(c.clone()))?.mul(&self.abs_poly(&half)?);
                }
            }
        }
        let (scale, common, mut rest) = content(p)?;
        // √(p/q) = √(pq)/q
        let (top, bottom) = (Rat::from(scale.numerator().clone()), Rat::from(crate::exact::num::Int::from(scale.denominator().clone())));
        let mut inner = top * bottom.clone();
        let mut out = Rat::ONE / bottom;
        for d in [2u32, 3, 5, 7, 11, 13] {
            let square = Rat::from(d * d);
            while (inner.clone() / square.clone()).is_int() {
                inner = inner / square.clone();
                out *= Rat::from(d);
            }
        }
        let mut out = Poly::num(out);
        if inner != Rat::ONE {
            out = out.mul(&self.put(format!("root[{inner}]"), Atom::Root(Poly::num(inner)), BTreeSet::new()))?;
        }
        for (n, e) in &common {
            for _ in 0..e / 2 {
                out = out.mul(&self.abs_poly(&Poly::var(n))?)?;
            }
            if e % 2 == 1 {
                if self.never_negative(n) {
                    out = out.mul(&self.put(format!("root[{n}]"), Atom::Root(Poly::var(n)), self.uses(n)))?;
                } else {
                    rest = rest.mul(&Poly::var(n))?;
                }
            }
        }
        if rest == int(1) {
            return Some(out);
        }
        if let Some(half) = square_root(&rest) {
            return out.mul(&self.abs_poly(&half)?);
        }
        out.mul(&self.put(format!("root[{}]", written(&rest)), Atom::Root(rest.clone()), self.uses_poly(&rest)))
    }

    pub fn root(&self, f: &Frac) -> Option<Frac> {
        self.tidied(&Frac(self.root_poly(&f.0)?, self.root_poly(&f.1)?))
    }

    /// いつも 0 以上と、形から分かる式か
    pub fn positive_form(&self, e: &Expr) -> bool {
        match e {
            Expr::Num(v) => *v >= 0.0,
            Expr::Const(_) => true,
            Expr::Var(n) => match index(n).and_then(|k| self.tree.nodes.get(k)) {
                Some(node) => match node.head {
                    Head::Var | Head::Dev | Head::Prob => true,
                    Head::Mean => self.positive_form(&node.parts[0]),
                    _ => false,
                },
                None => self.declared(n),
            },
            Expr::Bin(BinOp::Add | BinOp::Mul | BinOp::Div, a, b) => self.positive_form(a) && self.positive_form(b),
            Expr::Bin(BinOp::Pow, a, k) => number(k).is_some_and(|k| k % 2.0 == 0.0) || matches!(**a, Expr::Const(_)) || self.positive_form(a),
            Expr::Call(Func::Abs | Func::Sqrt | Func::Exp, _) => true,
            _ => false,
        }
    }

    fn root_of(&self, e: &Expr) -> Option<Frac> {
        match e {
            Expr::Bin(op @ (BinOp::Mul | BinOp::Div), a, b) if self.positive_form(a) && self.positive_form(b) => {
                let (a, b) = (self.root_of(a)?, self.root_of(b)?);
                if *op == BinOp::Mul { self.times(&a, &b) } else { self.over(&a, &b) }
            }
            Expr::Bin(BinOp::Pow, a, k) if number(k).is_some_and(|k| k > 0.0 && k % 2.0 == 0.0 && k <= 12.0) => {
                let half = (number(k)? / 2.0) as u32;
                let base = self.abs(&self.value(a)?)?;
                self.power(&base, half)
            }
            e => self.root(&self.value(e)?),
        }
    }

    fn power(&self, f: &Frac, n: u32) -> Option<Frac> {
        (0..n).try_fold(whole(int(1)), |out, _| self.times(&out, f))
    }

    /// $e^f$
    fn exp(&self, f: &Frac) -> Option<Frac> {
        let mut out = whole(int(1));
        let steady = f.1.letters().is_empty();
        let down = if steady { f.1.eval(&|_| None)? } else { Rat::ONE };
        let below = if steady { String::new() } else { format!("/({})", written(&f.1)) };
        for (k, c) in &f.0 .0 {
            let c = c.clone() / down.clone();
            // $e^{k\ln u}=u^k$
            if let (1, true, Some((n, 1))) = (k.len(), steady, k.iter().next().map(|(n, e)| (n, *e))) {
                if let (Some(Atom::Ln(u)), Some(m)) = (self.atom(n), as_int(&c).and_then(|m| i64::try_from(m).ok()).filter(|m| m.abs() <= 12)) {
                    let p = self.power(&u, m.unsigned_abs() as u32)?;
                    out = if m < 0 { self.over(&out, &p)? } else { self.times(&out, &p)? };
                    continue;
                }
            }
            let inner = Poly(BTreeMap::from([(k.clone(), Rat::ONE)]));
            let letters = &self.uses_poly(&inner) | &self.uses_poly(&f.1);
            let size = if c < Rat::ZERO { -c.clone() } else { c.clone() };
            let (count, size) = match as_int(&size).and_then(|m| u32::try_from(m).ok()).filter(|m| *m <= 12) {
                Some(m) => (m, Rat::ONE),
                None => (1, size),
            };
            let name = |sign: &str| format!("exp[{sign}{size}*{}{below}]", written(&inner));
            let (one, other) = if c < Rat::ZERO { (name("-"), name("+")) } else { (name("+"), name("-")) };
            self.put(other.clone(), Atom::Exp(one.clone()), letters.clone());
            let p = self.put(one, Atom::Exp(other), letters);
            for _ in 0..count {
                out = self.times(&out, &whole(p.clone()))?;
            }
        }
        Some(out)
    }

    fn ln(&self, f: &Frac) -> Option<Frac> {
        // $\ln e^u=u$ は、e の累乗の積だけのとき
        let named = format!("ln[{}/{}]", written(&f.0), written(&f.1));
        let letters = &self.uses_poly(&f.0) | &self.uses_poly(&f.1);
        if f.0 == f.1 {
            return Some(whole(int(0)));
        }
        Some(whole(self.put(named, Atom::Ln(f.clone()), letters)))
    }

    /// 関係の印（1 か 0）
    fn mark(&self, (a, rel, b): &Link) -> Option<Frac> {
        let d = self.value(a)?.sub(&self.value(b)?)?;
        let p = if d.1.letters().is_empty() { d.0.scale(&(Rat::ONE / d.1.eval(&|_| None)?)) } else if self.plainly(&d.1) { d.0 } else { self.tidy(&d.0.mul(&d.1)?)? };
        if p.letters().is_empty() {
            let v = p.eval(&|_| None)?;
            let on = match rel {
                Rel::Eq => v == Rat::ZERO,
                Rel::Lt => v < Rat::ZERO,
                Rel::Le => v <= Rat::ZERO,
                Rel::Gt => v > Rat::ZERO,
                Rel::Ge => v >= Rat::ZERO,
            };
            return Some(whole(int(i64::from(on))));
        }
        let lead = p.0.values().next()?.clone();
        let u = p.scale(&(Rat::ONE / lead.clone()));
        let up = lead > Rat::ZERO;
        let name = written(&u);
        let letters = self.uses_poly(&u);
        let above = self.put(format!("above[{name}]"), Atom::Above(u.clone()), letters.clone());
        let at = self.put(format!("at[{name}]"), Atom::At(u.clone()), letters);
        let one = int(1);
        Some(whole(match (rel, up) {
            (Rel::Eq, _) => at,
            (Rel::Gt, true) | (Rel::Lt, false) => above,
            (Rel::Ge, true) | (Rel::Le, false) => above.add(&at),
            (Rel::Lt, true) | (Rel::Gt, false) => one.sub(&above).sub(&at),
            (Rel::Le, true) | (Rel::Ge, false) => one.sub(&above),
        }))
    }

    pub fn marks(&self, links: &[Link]) -> Option<Frac> {
        links.iter().try_fold(whole(int(1)), |p, l| self.times(&p, &self.mark(l)?))
    }

    /// 独立な 2 組か。組ごとの独立しか分からないときは、1 文字と 1 文字だけ
    fn separate(&self, a: &BTreeSet<String>, b: &BTreeSet<String>) -> bool {
        let pair = |x: &String, y: &String| self.apart.contains(&(x.clone(), y.clone())) || self.apart.contains(&(y.clone(), x.clone()));
        (self.together || a.len() == 1 && b.len() == 1) && a.iter().all(|x| b.iter().all(|y| pair(x, y)))
    }

    /// 積の、`by` を条件にした平均
    fn product(&self, key: &Key, by: &BTreeSet<String>) -> Option<Frac> {
        self.steps.set(self.steps.get() + 1);
        (self.steps.get() < 20_000).then_some(())?;
        // 条件で決まる因子は外へ
        let (out, rest): (Key, Key) = key.clone().into_iter().partition(|(n, _)| self.uses(n).is_subset(by));
        let front = whole(Poly(BTreeMap::from([(out, Rat::ONE)])));
        if rest.is_empty() {
            return Some(front);
        }
        let single = |k: Key| Poly(BTreeMap::from([(k, Rat::ONE)]));
        if let Some(total) = self.totals(&rest, by) {
            return self.times(&front, &total?);
        }
        // 条件つき平均の入った積
        let inner: Vec<(String, Key, BTreeSet<String>)> = rest
            .keys()
            .filter_map(|n| match self.atom(n) {
                Some(Atom::Mean { key, by }) if !by.is_empty() => Some((n.clone(), key, by)),
                _ => None,
            })
            .collect();
        if let Some((name, key, fine)) = inner.iter().find(|i| by.is_subset(&i.2)) {
            let (known, other): (Key, Key) = rest.clone().into_iter().partition(|(n, _)| self.uses(n).is_subset(fine));
            if !other.is_empty() {
                // ほかの因子を、先に細かい条件で平均する
                let f = self.times(&whole(single(known)), &self.product(&other, fine)?)?;
                return self.times(&front, &self.mean(&f, by)?);
            }
            if rest[name] == 1 && inner.iter().filter(|i| i.0 != *name).count() == 0 {
                let mut all = known;
                all.remove(name);
                let f = self.times(&whole(single(all)), &whole(single(key.clone())))?;
                return self.times(&front, &self.mean(&f, by)?);
            }
        }
        let letters = self.uses_all(rest.keys());
        // 条件と独立なら、条件は要らない
        let by = if !by.is_empty() && self.separate(&letters, by) { BTreeSet::new() } else { by.clone() };
        // 独立な組に分ける（条件があるときは分けない）
        let mut groups: Vec<Key> = Vec::new();
        if by.is_empty() {
            for (n, e) in &rest {
                let (tied, free): (Vec<Key>, Vec<Key>) = groups.into_iter().partition(|g| !self.separate(&self.uses(n), &self.uses_all(g.keys())));
                let mut joined = Key::from([(n.clone(), *e)]);
                tied.into_iter().for_each(|g| joined.extend(g));
                groups = free;
                groups.push(joined);
            }
            // 組ごとの独立だけでは、3 つ以上の文字の積は分けられない
            if groups.len() > 1 && letters.len() > 2 && !self.together {
                groups = vec![rest.clone()];
            }
        } else {
            groups.push(rest.clone());
        }
        let mut value = front;
        for g in groups {
            // 分布の積率
            if let (true, Some((n, e)), 1) = (by.is_empty(), g.iter().next(), g.len()) {
                if let Some(law) = self.laws.get(n) {
                    value = self.times(&value, &law.moment(*e)?)?;
                    continue;
                }
            }
            let text = g.iter().map(|(n, e)| format!("{n}^{e}")).collect::<Vec<_>>().join("·");
            let name = if by.is_empty() { format!("⟨{text}⟩") } else { format!("⟨{text}|{}⟩", by.iter().cloned().collect::<Vec<_>>().join(",")) };
            value = self.times(&value, &whole(self.put(name, Atom::Mean { key: g, by: by.clone() }, by.clone())))?;
        }
        Some(value)
    }

    /// べきの和の積 $S_pS_q\cdots$ の平均。べきの和が無ければ None、ほかの確率変数と混ざっていれば Some(None)
    fn totals(&self, key: &Key, by: &BTreeSet<String>) -> Option<Option<Frac>> {
        let powers: Vec<(Option<u32>, u32)> = key.iter().map(|(n, e)| (if let Some(Atom::Power(p)) = self.atom(n) { Some(p) } else { None }, *e)).collect();
        if powers.iter().all(|p| p.0.is_none()) {
            return None;
        }
        // 番号 1 つの X_i が掛かっていれば、その番号を別に数える
        let single = self.sample.as_ref().and_then(|s| key.get(&s.letter)).copied();
        let list: Option<Vec<u32>> = key.iter().zip(&powers).filter(|((n, _), _)| self.sample.as_ref().is_none_or(|s| s.letter != **n)).try_fold(Vec::new(), |mut v, (_, (p, e))| {
            v.extend(vec![(*p)?; *e as usize]);
            Some(v)
        });
        let Some((list, sample)) = list.filter(|l| l.len() <= 6 && by.is_empty()).zip(self.sample.as_ref()) else { return Some(None) };
        // 番号の一致のしかたごとに: 組の数 b なら n(n−1)…(n−b+1) 通り
        let mut ways: Vec<Vec<u32>> = vec![single.into_iter().collect()];
        for p in list {
            ways = ways
                .into_iter()
                .flat_map(|w| {
                    (0..=w.len()).map(move |k| {
                        let mut w = w.clone();
                        if k == w.len() { w.push(p) } else { w[k] += p }
                        w
                    })
                })
                .collect();
        }
        let n = Poly::var(&sample.count);
        let one = |w: Vec<u32>| -> Option<Frac> {
            let mut out = whole(int(1));
            for (k, p) in w.iter().enumerate() {
                let m = self.product(&Key::from([(sample.letter.clone(), *p)]), &BTreeSet::new())?;
                out = self.times(&out, &m)?;
                if k > 0 || single.is_none() {
                    out = out.mul(&whole(n.sub(&int(k as i64))))?;
                }
            }
            Some(out)
        };
        Some(ways.into_iter().try_fold(whole(int(0)), |sum, w| sum.add(&one(w)?)))
    }

    pub fn total(&self, p: u32) -> Option<Poly> {
        let s = self.sample.as_ref()?;
        Some(if p == 0 { Poly::var(&s.count) } else { self.put(format!("Σ{}^{p}", s.letter), Atom::Power(p), BTreeSet::from([s.letter.clone()])) })
    }

    /// $\sum_{i=1}^n$ の中身
    fn summed(&self, i: &str, body: &Expr) -> Option<Frac> {
        self.open.borrow_mut().push(i.to_string());
        let f = self.value(body);
        self.open.borrow_mut().pop();
        let f = f?;
        let own = format!("each:{i}");
        let hidden = |p: &Poly| p.letters().iter().any(|n| n != &own && n.contains(&own));
        if hidden(&f.0) || hidden(&f.1) || f.1.letters().contains(&own) {
            return None;
        }
        let mut out = int(0);
        for (k, c) in &f.0 .0 {
            let mut k = k.clone();
            let p = k.remove(&own).unwrap_or(0);
            out = out.add(&Poly(BTreeMap::from([(k, c.clone())])).mul(&self.total(p)?)?);
        }
        self.tidied(&Frac(out, f.1))
    }

    /// 和と、番号の付いた文字。その形でなければ None
    fn numbered(&self, e: &Expr) -> Option<Option<Frac>> {
        let sample = self.sample.as_ref()?;
        let same = |n: &str| n == sample.letter;
        match e {
            Expr::Binder { op, var, args, body } if op == "sum" => match args.as_slice() {
                [Expr::Num(a), Expr::Var(n)] if *a == 1.0 && *n == sample.count => Some(self.summed(var, body)),
                _ => Some(None),
            },
            Expr::Op { op, args } if op == "sumset" => match args.as_slice() {
                [Expr::Var(i), Expr::Cond(c), body] if matches!(**c, crate::parser::Formula::True) => Some(self.summed(i, body)),
                _ => Some(None),
            },
            Expr::Index { name, index } if same(name) => match &**index {
                Expr::Var(i) if self.open.borrow().contains(i) => Some(Some(whole(self.put(format!("each:{i}"), Atom::Other, BTreeSet::from([name.clone()]))))),
                // 番号 1 つだけの $X_i$ は、どれも同じ分布
                Expr::Var(_) => Some(Some(whole(Poly::var(name)))),
                _ => Some(None),
            },
            Expr::Call(Func::Conj, v) if matches!(v.as_slice(), [Expr::Var(n)] if same(n)) => Some(self.total(1).and_then(|s| whole(s).div(&whole(Poly::var(&sample.count))))),
            Expr::Var(n) if n.strip_prefix("bar_").is_some_and(|x| same(x) || x.strip_prefix(sample.letter.as_str()).is_some_and(|r| r.trim_start_matches('_') == sample.count)) => Some(self.total(1).and_then(|s| whole(s).div(&whole(Poly::var(&sample.count))))),
            _ => None,
        }
    }

    /// 文字に数を入れた値（平均の文字・確率変数が残っていれば None）
    pub fn number(&self, f: &Frac, at: &dyn Fn(&str) -> Option<f64>) -> Option<f64> {
        let (a, b) = (self.number_of(&f.0, at)?, self.number_of(&f.1, at)?);
        Some(a / b).filter(|v| v.is_finite())
    }

    fn number_of(&self, p: &Poly, at: &dyn Fn(&str) -> Option<f64>) -> Option<f64> {
        let mut sum = 0.0;
        for (k, c) in &p.0 {
            let mut t = c.to_f64().value();
            for (n, e) in k {
                let v = match self.atom(n) {
                    None if n == "π" => std::f64::consts::PI,
                    None => at(n)?,
                    Some(Atom::Abs(u)) => self.number_of(&u, at)?.abs(),
                    Some(Atom::Root(u)) => self.number_of(&u, at)?.sqrt(),
                    Some(Atom::Ln(u)) => self.number(&u, at)?.ln(),
                    Some(_) => return None,
                };
                t *= v.powi(*e as i32);
            }
            sum += t;
        }
        Some(sum).filter(|v| v.is_finite())
    }

    /// $E[f\mid\cdot]$
    pub fn mean(&self, f: &Frac, by: &BTreeSet<String>) -> Option<Frac> {
        self.uses_poly(&f.1).is_empty().then_some(())?;
        let mut sum = whole(int(0));
        for (k, c) in &f.0 .0 {
            let (moving, fixed): (Key, Key) = k.clone().into_iter().partition(|(n, _)| !self.uses(n).is_empty());
            let fixed = whole(Poly(BTreeMap::from([(fixed, c.clone())])));
            sum = sum.add(&self.times(&fixed, &self.product(&moving, by)?)?)?;
        }
        self.tidied(&sum.div(&whole(f.1.clone()))?)
    }

    /// 条件（起こったことも）のもとでの平均
    fn under(&self, f: &Frac, given: &Given) -> Option<Frac> {
        let by: BTreeSet<String> = given.by.iter().map(|e| if let Expr::Var(n) = e { self.random.contains_key(n).then(|| n.clone()) } else { None }).collect::<Option<_>>()?;
        if given.event.is_empty() {
            return self.mean(f, &by);
        }
        let on = self.marks(&given.event)?;
        self.over(&self.mean(&self.times(f, &on)?, &by)?, &self.mean(&on, &by)?)
    }

    pub fn cov(&self, a: &Frac, b: &Frac, given: &Given) -> Option<Frac> {
        let both = self.under(&self.times(a, b)?, given)?;
        self.tidied(&both.sub(&self.times(&self.under(a, given)?, &self.under(b, given)?)?)?)
    }

    fn node(&self, k: usize) -> Option<Frac> {
        let node = self.tree.nodes.get(k)?;
        let parts: Vec<Frac> = node.parts.iter().map(|p| self.value(p)).collect::<Option<_>>()?;
        let given = &node.given;
        match node.head {
            Head::Mean => self.under(&parts[0], given),
            Head::Var => self.cov(&parts[0], &parts[0], given),
            Head::Cov => self.cov(&parts[0], &parts[1], given),
            Head::Dev => self.root(&self.cov(&parts[0], &parts[0], given)?),
            Head::Corr => {
                let size = self.times(&self.root(&self.cov(&parts[0], &parts[0], given)?)?, &self.root(&self.cov(&parts[1], &parts[1], given)?)?)?;
                self.over(&self.cov(&parts[0], &parts[1], given)?, &size)
            }
            Head::Prob => self.under(&self.marks(&node.event)?, given),
            Head::Density => None,
        }
    }

    /// 式の、そろえた形
    pub fn value(&self, e: &Expr) -> Option<Frac> {
        if let Some(f) = self.numbered(e) {
            return f;
        }
        Some(match e {
            Expr::Num(v) => whole(Poly::num(rat_of_literal(*v)?)),
            Expr::Const(Constant::Pi) => whole(Poly::var("π")),
            Expr::Const(Constant::I) => whole(Poly::var(UNIT)),
            Expr::Const(Constant::E) => self.exp(&whole(int(1)))?,
            Expr::Var(n) => match index(n) {
                Some(k) => self.node(k)?,
                None => {
                    if let Some((_, power, e)) = self.bound.iter().find(|b| b.0 == *n) {
                        self.steps.set(self.steps.get() + 50);
                        (self.steps.get() < 20_000).then_some(())?;
                        return if *power == 2 { self.root_of(e) } else { self.value(e) };
                    }
                    self.values.get(n).map_or_else(|| whole(Poly::var(n)), |v| whole(Poly::num(v.clone())))
                }
            },
            Expr::Neg(a) => self.value(a)?.neg(),
            Expr::Bin(BinOp::Pow, a, b) => {
                if matches!(**a, Expr::Const(Constant::E)) {
                    return self.exp(&self.value(b)?);
                }
                match number(b) {
                    Some(k) if k.fract() == 0.0 && k.abs() <= 12.0 => {
                        let p = self.power(&self.value(a)?, k.abs() as u32)?;
                        if k < 0.0 { self.over(&whole(int(1)), &p)? } else { p }
                    }
                    Some(k) if (2.0 * k).fract() == 0.0 && k.abs() <= 6.0 => {
                        let p = self.power(&self.root_of(a)?, (2.0 * k.abs()) as u32)?;
                        if k < 0.0 { self.over(&whole(int(1)), &p)? } else { p }
                    }
                    _ => {
                        let base = self.value(a)?;
                        self.uses_poly(&base.0).is_empty().then_some(())?;
                        self.exp(&self.times(&self.value(b)?, &self.ln(&base)?)?)?
                    }
                }
            }
            Expr::Bin(op, a, b) => {
                let (a, b) = (self.value(a)?, self.value(b)?);
                match op {
                    BinOp::Add => self.tidied(&a.add(&b)?)?,
                    BinOp::Sub => self.tidied(&a.sub(&b)?)?,
                    BinOp::Mul => self.times(&a, &b)?,
                    _ => self.over(&a, &b)?,
                }
            }
            Expr::Call(f, v) => {
                let one = v.first()?;
                match f {
                    Func::Exp => self.exp(&self.value(one)?)?,
                    Func::Abs => self.abs(&self.value(one)?)?,
                    Func::Sqrt => self.root_of(one)?,
                    Func::Ln => self.ln(&self.value(one)?)?,
                    // max(a,b) = (a+b+|a−b|)/2
                    Func::Min | Func::Max if v.len() == 2 => {
                        let (a, b) = (self.value(&v[0])?, self.value(&v[1])?);
                        let gap = self.abs(&self.tidied(&a.sub(&b)?)?)?;
                        let sum = a.add(&b)?;
                        let both = if *f == Func::Max { sum.add(&gap)? } else { sum.sub(&gap)? };
                        self.tidied(&both.div(&whole(int(2)))?)?
                    }
                    Func::Sin | Func::Cos => {
                        let f0 = self.value(one)?;
                        let letters = &self.uses_poly(&f0.0) | &self.uses_poly(&f0.1);
                        whole(self.put(format!("{f:?}[{}/{}]", written(&f0.0), written(&f0.1)), Atom::Other, letters))
                    }
                    _ => return None,
                }
            }
            _ => return None,
        })
    }

    /// いつも等しいか（分からなければ false）
    pub fn same(&self, a: &Frac, b: &Frac) -> Option<bool> {
        Some(self.tidy(&a.0.mul(&b.1)?.sub(&b.0.mul(&a.1)?))?.is_zero())
    }
}
