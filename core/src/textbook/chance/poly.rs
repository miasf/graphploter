//! 分数を係数とする多変数の多項式と、その比（確率・期待値の公式を文字のまま比べる）

use fieldnum::trees::CollectTree as _;
use std::collections::{btree_map::Entry, BTreeMap};

use crate::exact::num::{rat_of_literal, Rat};
use crate::parser::{BinOp, Expr};

/// 文字と次数の並び（文字の順）
pub(crate) type Key = BTreeMap<String, u32>;

/// 項の数の上限（これより増える式は読まない）
const TERMS: usize = 4_000;

thread_local! {
    /// 掛けてよい項の組の残り（[`within`] の中だけで数える）
    static LEFT: std::cell::Cell<u64> = const { std::cell::Cell::new(u64::MAX) };
}

/// 掛ける項の組の数を `work` までにして計算する。返すのは、使い切ったかと、答え
pub(crate) fn within<T>(work: u64, f: impl FnOnce() -> T) -> (bool, T) {
    let before = LEFT.replace(work);
    let out = f();
    (LEFT.replace(before) == 0, out)
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Poly(pub BTreeMap<Key, Rat>);

impl Poly {
    pub fn num(r: Rat) -> Poly {
        Poly(if r == Rat::ZERO { BTreeMap::new() } else { BTreeMap::from([(Key::new(), r)]) })
    }

    pub fn var(name: &str) -> Poly {
        Poly(BTreeMap::from([(Key::from([(name.to_string(), 1)]), Rat::ONE)]))
    }

    pub fn add(&self, o: &Poly) -> Poly {
        let mut out = self.clone();
        out.plus(o.clone());
        out
    }

    /// その場で足す（項を 1 つずつ足すときに、それまでの和を写し直さない）
    pub fn plus(&mut self, o: Poly) {
        for (k, c) in o.0 {
            match self.0.entry(k) {
                Entry::Vacant(v) => {
                    if c != Rat::ZERO {
                        v.insert(c);
                    }
                }
                Entry::Occupied(mut v) => {
                    *v.get_mut() += c;
                    if *v.get() == Rat::ZERO {
                        v.remove();
                    }
                }
            }
        }
    }

    pub fn scale(&self, by: &Rat) -> Poly {
        if *by == Rat::ZERO {
            return Poly(BTreeMap::new());
        }
        Poly(self.0.iter().map(|(k, c)| (k.clone(), c.clone() * by.clone())).collect_tree())
    }

    pub fn sub(&self, o: &Poly) -> Poly {
        self.add(&o.scale(&-Rat::ONE))
    }

    pub fn mul(&self, o: &Poly) -> Option<Poly> {
        let left = LEFT.get();
        if left != u64::MAX {
            LEFT.set(left.saturating_sub((self.0.len() * o.0.len()) as u64));
            if LEFT.get() == 0 {
                return None;
            }
        }
        let mut out: BTreeMap<Key, Rat> = BTreeMap::new();
        for (a, x) in &self.0 {
            for (b, y) in &o.0 {
                let mut k = a.clone();
                for (n, e) in b {
                    *k.entry(n.clone()).or_insert(0) += e;
                }
                let v = out.entry(k).or_insert(Rat::ZERO);
                *v += x * y;
            }
            if out.len() > TERMS {
                return None;
            }
        }
        out.retain(|_, c| *c != Rat::ZERO);
        Some(Poly(out))
    }

    pub fn is_zero(&self) -> bool {
        self.0.is_empty()
    }

    pub fn eval(&self, at: &dyn Fn(&str) -> Option<Rat>) -> Option<Rat> {
        let mut sum = Rat::ZERO;
        for (k, c) in &self.0 {
            let mut t = c.clone();
            for (n, e) in k {
                let v = at(n)?;
                for _ in 0..*e {
                    t *= v.clone();
                }
            }
            sum += t;
        }
        Some(sum)
    }

    /// 文字を式に置き換える（置き換えない文字は None）
    pub fn put(&self, by: &dyn Fn(&str) -> Option<Poly>) -> Option<Poly> {
        let mut out = Poly(BTreeMap::new());
        for (k, c) in &self.0 {
            let mut t = Poly::num(c.clone());
            for (n, e) in k {
                let v = by(n).unwrap_or_else(|| Poly::var(n));
                for _ in 0..*e {
                    t = t.mul(&v)?;
                }
            }
            out.plus(t);
        }
        Some(out)
    }

    pub fn letters(&self) -> Vec<String> {
        let mut out: Vec<String> = self.0.keys().flat_map(|k| k.keys().cloned()).collect();
        out.sort();
        out.dedup();
        out
    }
}

/// 多項式の比
#[derive(Clone, Debug)]
pub(crate) struct Frac(pub Poly, pub Poly);

impl Frac {
    pub fn of(p: Poly) -> Frac {
        Frac(p, Poly::num(Rat::ONE))
    }

    pub fn add(&self, o: &Frac) -> Option<Frac> {
        if self.1 == o.1 {
            return Some(Frac(self.0.add(&o.0), self.1.clone()));
        }
        Some(Frac(self.0.mul(&o.1)?.add(&o.0.mul(&self.1)?), self.1.mul(&o.1)?))
    }

    pub fn neg(&self) -> Frac {
        Frac(self.0.scale(&-Rat::ONE), self.1.clone())
    }

    pub fn sub(&self, o: &Frac) -> Option<Frac> {
        self.add(&o.neg())
    }

    pub fn mul(&self, o: &Frac) -> Option<Frac> {
        Some(Frac(self.0.mul(&o.0)?, self.1.mul(&o.1)?))
    }

    pub fn div(&self, o: &Frac) -> Option<Frac> {
        (!o.0.is_zero()).then_some(())?;
        Some(Frac(self.0.mul(&o.1)?, self.1.mul(&o.0)?))
    }

    pub fn pow(&self, n: u32) -> Option<Frac> {
        let mut out = Frac::of(Poly::num(Rat::ONE));
        for _ in 0..n {
            out = out.mul(self)?;
        }
        Some(out)
    }

    pub fn same(&self, o: &Frac) -> Option<bool> {
        Some(self.0.mul(&o.1)? == o.0.mul(&self.1)?)
    }

    pub fn eval(&self, at: &dyn Fn(&str) -> Option<Rat>) -> Option<Rat> {
        let d = self.1.eval(at)?;
        (d != Rat::ZERO).then_some(())?;
        Some(self.0.eval(at)? / d)
    }

    pub fn letters(&self) -> Vec<String> {
        let mut out = self.0.letters();
        out.extend(self.1.letters());
        out.sort();
        out.dedup();
        out
    }
}

/// 四則と整数乗だけの式を、比に。文字は `leaf` が決める
pub(crate) fn read(e: &Expr, leaf: &dyn Fn(&str) -> Option<Frac>) -> Option<Frac> {
    Some(match e {
        Expr::Num(v) => Frac::of(Poly::num(rat_of_literal(*v)?)),
        Expr::Var(n) => leaf(n)?,
        Expr::Neg(a) => read(a, leaf)?.neg(),
        Expr::Bin(op, a, b) => match op {
            BinOp::Add => read(a, leaf)?.add(&read(b, leaf)?)?,
            BinOp::Sub => read(a, leaf)?.sub(&read(b, leaf)?)?,
            BinOp::Mul => read(a, leaf)?.mul(&read(b, leaf)?)?,
            BinOp::Div => read(a, leaf)?.div(&read(b, leaf)?)?,
            BinOp::Pow => {
                let n = read(b, leaf)?;
                let n = n.letters().is_empty().then(|| n.eval(&|_| None)).flatten()?;
                let n: i64 = crate::exact::num::as_int(&n)?.try_into().ok()?;
                let p = read(a, leaf)?.pow(u32::try_from(n.unsigned_abs()).ok().filter(|n| *n <= 12)?)?;
                if n < 0 { Frac::of(Poly::num(Rat::ONE)).div(&p)? } else { p }
            }
        },
        _ => return None,
    })
}
