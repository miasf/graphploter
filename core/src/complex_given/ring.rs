//! 共役のある等式の証明: $z$ と $\bar z$ を別の文字と見た、有理数係数の多項式にする。
//!
//! - $i$ は $i^2+1=0$ の文字、$\lvert u\rvert$ は $m^2=u\bar u$ の文字 $m$、$\cos\theta,\sin\theta$ は $c^2+s^2=1$ の文字
//! - 条件の等式 $p=0$ には、共役を取った $\bar p=0$ も足す。条件 $u\ne0$ と分母には、逆数の文字
//! - 条件の式と $tq=1$ がどの複素数でも同時に成り立たない（イデアルが 1 を含む）なら、条件の下で $q=0$
//!
//! $z$ と $\bar z$ を無関係の文字と見ても条件からの結論が出るので、真は正しい。出ないときは、何も言わない。
//! 両辺とも $\lvert\ \rvert$ の積の等式は、平方どうしを比べる（$m$ の符号が残らない）

use std::cell::RefCell;
use std::collections::BTreeMap;

use super::{Ask, Atom, Kind, Sign};
use crate::exact::num::{rat_of_literal, Rat};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};
use crate::textbook::chance::poly::{Frac, Poly};
use crate::textbook::given_equations::apart;

/// 累乗の指数の目安
const HIGHEST: u32 = 12;

fn one() -> Poly {
    Poly::num(Rat::ONE)
}

fn two() -> Frac {
    Frac::of(Poly::num(Rat::from(2)))
}

pub(super) struct Page<'a> {
    pub(super) ask: &'a Ask<'a>,
    /// 大きさの文字 $m$ と、$m^2$ の分子・分母
    sizes: RefCell<Vec<(Poly, Poly)>>,
    /// 角の文字
    angles: RefCell<Vec<Expr>>,
}

fn bar(n: &str) -> String {
    format!("{n}~")
}

impl<'a> Page<'a> {
    pub(super) fn new(ask: &'a Ask<'a>) -> Page<'a> {
        Page { ask, sizes: RefCell::default(), angles: RefCell::default() }
    }

    fn real(&self, e: &Expr) -> bool {
        let mut names = Vec::new();
        e.collect_vars(&mut names);
        !crate::parser::uses_i(e) && names.iter().all(|n| self.ask.kind(n).is_some_and(|k| !matches!(k, Kind::Complex | Kind::Either)))
    }

    /// 番号の文字の入った指数 $n+2$ を、番号ごとの係数と数に
    fn index(&self, k: &Expr) -> Option<(Vec<(String, i64)>, i64)> {
        let leaf = |n: &str| matches!(self.ask.kind(n), Some(Kind::Whole | Kind::Integer)).then(|| Frac::of(Poly::var(n)));
        let f = crate::textbook::chance::poly::read(k, &leaf)?;
        if !f.1.letters().is_empty() {
            return None;
        }
        let below = f.1.eval(&|_| None)?;
        let (mut all, mut rest) = (Vec::new(), 0);
        for (key, c) in &f.0 .0 {
            let c: i64 = crate::exact::num::as_int(&(c.clone() / below.clone()))?.try_into().ok()?;
            match key.iter().collect::<Vec<_>>().as_slice() {
                [] => rest = c,
                [(n, 1)] => all.push(((*n).clone(), c)),
                _ => return None,
            }
        }
        Some((all, rest))
    }

    /// 条件に $z^m=1$ があれば、$z$ の大きい指数を $m$ で割った余りに
    fn round(&self, base: &Expr, k: i64) -> i64 {
        if k.unsigned_abs() <= u64::from(HIGHEST) || !matches!(base, Expr::Var(_)) {
            return k;
        }
        self.ask.given.iter().filter(|a| a.sign == Sign::Eq).find_map(|a| match (&a.l, &a.r) {
            (Expr::Bin(BinOp::Pow, u, m), Expr::Num(1.0)) | (Expr::Num(1.0), Expr::Bin(BinOp::Pow, u, m)) if **u == *base => match **m {
                Expr::Num(m) if m >= 1.0 && m.fract() == 0.0 && m <= f64::from(HIGHEST) => Some(k.rem_euclid(m as i64)),
                _ => None,
            },
            _ => None,
        }).unwrap_or(k)
    }

    fn raise(&self, f: &Frac, k: i64) -> Option<Frac> {
        let n = u32::try_from(k.unsigned_abs()).ok().filter(|n| *n <= HIGHEST)?;
        let p = f.pow(n)?;
        if k < 0 { Frac::of(one()).div(&p) } else { Some(p) }
    }

    /// 式（`turned` なら、その共役）を、文字とその共役の分数に
    pub(super) fn read(&self, e: &Expr, turned: bool) -> Option<Frac> {
        let go = |e: &Expr| self.read(e, turned);
        Some(match e {
            Expr::Num(v) => Frac::of(Poly::num(rat_of_literal(*v)?)),
            Expr::Const(Constant::I) => {
                let i = Frac::of(Poly::var("#i"));
                if turned { i.neg() } else { i }
            }
            Expr::Const(c) => Frac::of(Poly::var(&format!("#{c:?}"))),
            Expr::Var(n) => match self.ask.kind(n)? {
                Kind::Complex | Kind::Either if turned => Frac::of(Poly::var(&bar(n))),
                _ => Frac::of(Poly::var(n)),
            },
            Expr::Neg(a) => go(a)?.neg(),
            Expr::Bin(BinOp::Add, a, b) => go(a)?.add(&go(b)?)?,
            Expr::Bin(BinOp::Sub, a, b) => go(a)?.sub(&go(b)?)?,
            Expr::Bin(BinOp::Mul, a, b) => go(a)?.mul(&go(b)?)?,
            Expr::Bin(BinOp::Div, a, b) => go(a)?.div(&go(b)?)?,
            Expr::Bin(BinOp::Pow, a, k) => {
                let (names, rest) = self.index(k)?;
                let rest = self.round(a, rest);
                if let (true, Expr::Call(Func::Abs, u)) = (names.is_empty() && rest % 2 == 0, &**a) {
                    // |u|² は u ū
                    return self.raise(&self.read(&u[0], false)?.mul(&self.read(&u[0], true)?)?, rest / 2);
                }
                let base = go(a)?;
                let mut out = self.raise(&base, rest)?;
                for (n, c) in names {
                    // zⁿ は 1 つの文字
                    let Expr::Var(v) = &**a else { return None };
                    let plane = matches!(self.ask.kind(v)?, Kind::Complex | Kind::Either);
                    let name = format!("{v}^{n}");
                    let power = Frac::of(Poly::var(&if turned && plane { bar(&name) } else { name }));
                    out = out.mul(&self.raise(&power, c)?)?;
                }
                out
            }
            Expr::Call(Func::Conj, a) => self.read(&a[0], !turned)?,
            Expr::Call(Func::Re, a) => self.read(&a[0], false)?.add(&self.read(&a[0], true)?)?.div(&two())?,
            Expr::Call(Func::Im, a) => {
                let i = Frac::of(Poly::var("#i"));
                self.read(&a[0], false)?.sub(&self.read(&a[0], true)?)?.div(&two().mul(&i)?)?
            }
            Expr::Call(Func::Abs, a) => self.size(&a[0])?,
            Expr::Call(f @ (Func::Cos | Func::Sin), a) if self.real(&a[0]) => {
                let mut all = self.angles.borrow_mut();
                let k = all.iter().position(|x| *x == a[0]).unwrap_or_else(|| {
                    all.push(a[0].clone());
                    all.len() - 1
                });
                Frac::of(Poly::var(&format!("#{}{k}", if *f == Func::Cos { 'c' } else { 's' })))
            }
            Expr::Call(Func::Sqrt, a) if matches!(a[0], Expr::Num(v) if v > 0.0) => {
                let f = self.read(&a[0], false)?;
                self.root(f.0, f.1)
            }
            _ => return None,
        })
    }

    /// $m^2=\frac pq$ の文字 $m\ge0$
    fn root(&self, p: Poly, q: Poly) -> Frac {
        let mut all = self.sizes.borrow_mut();
        let k = all.iter().position(|s| s.0 == p && s.1 == q).unwrap_or_else(|| {
            all.push((p, q));
            all.len() - 1
        });
        Frac::of(Poly::var(&format!("#m{k}")))
    }

    /// 大きさ。積・商・累乗は因子ごとに
    fn size(&self, e: &Expr) -> Option<Frac> {
        Some(match e {
            Expr::Num(v) => Frac::of(Poly::num(rat_of_literal(v.abs())?)),
            Expr::Const(Constant::I) => Frac::of(one()),
            Expr::Neg(a) => self.size(a)?,
            Expr::Call(Func::Conj | Func::Abs, a) => self.size(&a[0])?,
            Expr::Bin(BinOp::Mul, a, b) => self.size(a)?.mul(&self.size(b)?)?,
            Expr::Bin(BinOp::Div, a, b) => self.size(a)?.div(&self.size(b)?)?,
            Expr::Bin(BinOp::Pow, a, k) => {
                let (names, rest) = self.index(k)?;
                if !names.is_empty() {
                    return None;
                }
                self.raise(&self.size(a)?, rest)?
            }
            Expr::Var(n) if self.ask.kind(n) == Some(Kind::Positive) => Frac::of(Poly::var(n)),
            e => {
                let f = self.read(e, false)?.mul(&self.read(e, true)?)?;
                self.root(f.0, f.1)
            }
        })
    }

    /// 0 以上の式（$\lvert\ \rvert$ と正の数の積）なら、その平方
    pub(super) fn square(&self, e: &Expr) -> Option<Frac> {
        Some(match e {
            Expr::Num(v) if *v >= 0.0 => {
                let f = Frac::of(Poly::num(rat_of_literal(*v)?));
                f.mul(&f)?
            }
            Expr::Var(n) if self.ask.kind(n) == Some(Kind::Positive) => {
                let f = Frac::of(Poly::var(n));
                f.mul(&f)?
            }
            Expr::Call(Func::Abs, a) => self.read(&a[0], false)?.mul(&self.read(&a[0], true)?)?,
            Expr::Call(Func::Sqrt, a) if matches!(a[0], Expr::Num(v) if v >= 0.0) => self.read(&a[0], false)?,
            Expr::Bin(BinOp::Mul, a, b) => self.square(a)?.mul(&self.square(b)?)?,
            Expr::Bin(BinOp::Div, a, b) => self.square(a)?.div(&self.square(b)?)?,
            Expr::Bin(BinOp::Pow, a, k) => {
                let (names, rest) = self.index(k)?;
                if !names.is_empty() {
                    return None;
                }
                self.raise(&self.square(a)?, rest)?
            }
            _ => return None,
        })
    }

    /// 条件から出る「= 0」の多項式。`need` は分母と、0 でない式。多項式に直せない条件は使わない（使わなくても、出た真は正しい）
    fn conditions(&self, need: &mut Vec<Poly>) -> Vec<Poly> {
        let mut out = Vec::new();
        for a in &self.ask.given {
            let (mut own, mut apart) = (Vec::new(), Vec::new());
            if self.condition(a, &mut own, &mut apart).is_some() {
                out.extend(own);
                need.extend(apart);
            }
        }
        out
    }

    fn condition(&self, a: &Atom, out: &mut Vec<Poly>, need: &mut Vec<Poly>) -> Option<()> {
        match a.sign {
            Sign::Eq => {
                let squares = self.square(&a.l).zip(self.square(&a.r));
                if let Some((l, r)) = &squares {
                    let d = l.sub(r)?;
                    need.push(d.1);
                    out.push(d.0);
                }
                for turned in [false, true] {
                    // 大きさの文字 m が残る式は、平方で足りる
                    let Some(d) = self.read(&a.l, turned).zip(self.read(&a.r, turned)).and_then(|(l, r)| l.sub(&r)) else { continue };
                    if squares.is_some() && d.0.letters().iter().any(|n| n.starts_with("#m")) {
                        continue;
                    }
                    need.push(d.1);
                    out.push(d.0);
                }
                // uᵏ の大きさが 1 なら、u の大きさも 1
                for (l, r) in [(&a.l, &a.r), (&a.r, &a.l)] {
                    let unit = matches!(r, Expr::Num(1.0) | Expr::Const(Constant::I)) || matches!(r, Expr::Neg(x) if matches!(**x, Expr::Num(1.0) | Expr::Const(Constant::I)));
                    if let (true, Expr::Bin(BinOp::Pow, u, k)) = (unit, l) {
                        if matches!(**k, Expr::Num(n) if n >= 1.0) || matches!(&**k, Expr::Var(n) if self.ask.kind(n) == Some(Kind::Whole)) {
                            let d = self.read(u, false)?.mul(&self.read(u, true)?)?;
                            need.push(d.1.clone());
                            out.push(d.0.sub(&d.1));
                        }
                    }
                }
                // uᵏ = vᵏ なら、大きさは同じ
                if let (Expr::Bin(BinOp::Pow, u, k), Expr::Bin(BinOp::Pow, v, j)) = (&a.l, &a.r) {
                    if k == j && (matches!(**k, Expr::Num(n) if n >= 1.0) || matches!(&**k, Expr::Var(n) if self.ask.kind(n) == Some(Kind::Whole))) {
                        let size = |e: &Expr| self.read(e, false)?.mul(&self.read(e, true)?);
                        let d = size(u)?.sub(&size(v)?)?;
                        need.push(d.1);
                        out.push(d.0);
                    }
                }
                (!out.is_empty()).then_some(())
            }
            Sign::Ne => {
                for turned in [false, true] {
                    let d = self.read(&a.l, turned)?.sub(&self.read(&a.r, turned)?)?;
                    need.push(d.0);
                    need.push(d.1);
                }
                Some(())
            }
            // 大小の条件は使わない
            _ => None,
        }
    }

    /// `more` と条件・文字どうしの関係が、同時に成り立つことは無いか
    fn impossible(&self, more: Vec<Poly>, mut need: Vec<Poly>, conditions: &[Poly]) -> Option<bool> {
        let mut ps: Vec<Poly> = conditions.iter().cloned().chain(more).filter(|p| !p.is_zero()).collect();
        need.retain(|p| !p.letters().is_empty());
        let mut seen: BTreeMap<String, Poly> = BTreeMap::new();
        for p in need {
            seen.insert(format!("{p:?}"), p);
        }
        for (k, d) in seen.values().enumerate() {
            ps.push(d.mul(&Poly::var(&format!("#u{k}")))?.sub(&one()));
        }
        // 出てくる文字の関係
        let mut told: Vec<String> = Vec::new();
        loop {
            let names: Vec<String> = ps.iter().flat_map(|p| p.letters()).collect();
            let Some(n) = names.into_iter().find(|n| !told.contains(n)) else { break };
            told.push(n.clone());
            let v = Poly::var(&n);
            if n == "#i" {
                ps.push(v.mul(&v)?.add(&one()));
            } else if let Some(k) = n.strip_prefix("#m").and_then(|k| k.parse::<usize>().ok()) {
                let (p, q) = self.sizes.borrow()[k].clone();
                ps.push(v.mul(&v)?.mul(&q)?.sub(&p));
            } else if let Some(k) = n.strip_prefix("#c").or_else(|| n.strip_prefix("#s")) {
                let (c, s) = (Poly::var(&format!("#c{k}")), Poly::var(&format!("#s{k}")));
                let circle = c.mul(&c)?.add(&s.mul(&s)?).sub(&one());
                if !ps.contains(&circle) {
                    ps.push(circle);
                }
            }
        }
        // ある条件の共役は、ほかの条件と同じことがある
        let mut once: Vec<Poly> = Vec::new();
        for p in ps {
            if !once.contains(&p) && !once.contains(&Poly::num(Rat::ZERO).sub(&p)) {
                once.push(p);
            }
        }
        let mut names: Vec<String> = once.iter().flat_map(|p| p.letters()).collect();
        names.sort();
        names.dedup();
        match names.len() {
            0 => Some(once.iter().any(|p| !p.is_zero())),
            1..=8 => apart::<8>(&once, &names),
            9..=12 => apart::<12>(&once, &names),
            13..=16 => apart::<16>(&once, &names),
            _ => None,
        }
    }

    fn follows(&self, a: &Atom) -> Option<bool> {
        // ≤・≥ は、等しいと示せれば足りる
        if !matches!(a.sign, Sign::Eq | Sign::Le | Sign::Ge) {
            return None;
        }
        let mut need = Vec::new();
        let squares = self.square(&a.l).zip(self.square(&a.r));
        let d = match squares {
            Some((l, r)) => l.sub(&r)?,
            None => self.read(&a.l, false)?.sub(&self.read(&a.r, false)?)?,
        };
        if d.0.is_zero() {
            return Some(true);
        }
        need.push(d.1);
        let conditions = self.conditions(&mut need);
        self.impossible(vec![d.0.mul(&Poly::var("#t"))?.sub(&one())], need, &conditions)
    }
}

/// 条件の下で、どの結論も成り立つか
pub(super) fn proved(ask: &Ask) -> Option<String> {
    let page = Page::new(ask);
    ask.claim.iter().all(|a| page.follows(a) == Some(true)).then(|| if ask.given.is_empty() { "共役を別の文字と見て、両辺を展開した式が同じ".to_string() } else { "共役を別の文字と見て、条件の等式から文字を消して確かめました".to_string() })
}

/// 条件を満たすどの値でも、結論のどれかが成り立たないか
pub(super) fn never(ask: &Ask) -> Option<bool> {
    let page = Page::new(ask);
    let mut need = Vec::new();
    let conditions = page.conditions(&mut need);
    let mut more = Vec::new();
    for a in ask.claim.iter().filter(|a| a.sign == Sign::Eq) {
        if let Some((l, r)) = page.square(&a.l).zip(page.square(&a.r)) {
            more.push(l.sub(&r)?.0);
        }
        for turned in [false, true] {
            let d = page.read(&a.l, turned)?.sub(&page.read(&a.r, turned)?)?;
            need.push(d.1);
            more.push(d.0);
        }
    }
    page.impossible(more, need, &conditions)
}

/// 条件を同時に満たす値が無いか
pub(super) fn empty(ask: &Ask) -> Option<bool> {
    let page = Page::new(ask);
    let mut need = Vec::new();
    let conditions = page.conditions(&mut need);
    page.impossible(Vec::new(), need, &conditions)
}
