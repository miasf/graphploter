//! 番号の文字の式の体: 有理数の係数の分数式で、$k$・$a$ のような文字のほかに、$2^k$・$a^k$・$(-1)^k$・$x_{k+1}$ も 1 つの文字（[`Atom`]）とみなす。
//!
//! - 底は素数・既約な多項式・$-1$ にばらすので、$6^k$ と $2^k3^k$ は同じ形になる。番号の関数として、これらは代数的に独立（$(-1)^k$ は 2 乗が 1）なので、
//!   **形が同じ ⇔ いつも等しい**
//! - 桁があふれる・書けない式は `None`（近い値で続けない）

use std::cell::RefCell;
use std::collections::BTreeMap;

use crate::elimination::letters::{self, Poly};

/// 1 つの計算で使える文字の数
pub const N: usize = 20;

/// べき $b^k$ の底
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Base {
    Minus,
    Prime(i128),
    /// 番号を含まない既約な多項式（文字の番号は [`Table`] のもの）
    Poly(Poly),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Atom {
    Letter(String),
    /// $b^k$
    Power(Base, String),
    /// 数列の項 $x_{k+c}$・$x_c$
    Seq(String, Lin),
}

/// 整数の係数の 1 次式
#[derive(Debug, Clone, PartialEq, Eq, Default, PartialOrd, Ord)]
pub struct Lin {
    pub of: BTreeMap<String, i64>,
    pub c: i64,
}

impl Lin {
    pub fn int(c: i64) -> Lin {
        Lin { of: BTreeMap::new(), c }
    }

    pub fn var(v: &str) -> Lin {
        Lin { of: [(v.to_string(), 1)].into(), c: 0 }
    }

    /// $v+c$
    pub fn shifted(v: &str, c: i64) -> Lin {
        Lin { c, ..Lin::var(v) }
    }

    pub fn get(&self, v: &str) -> i64 {
        self.of.get(v).copied().unwrap_or(0)
    }

    /// 数だけか
    pub fn number(&self) -> Option<i64> {
        self.of.is_empty().then_some(self.c)
    }
}

/// 約した分数式（分母のいちばん高い項の係数は正。分母に $(-1)^k$ は残さない）
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct F {
    pub p: Poly,
    pub q: Poly,
}

/// 文字の表。`whole` は整数を動く文字（べきの指数・数列の番号に使える）
#[derive(Debug, Default)]
pub struct Table {
    atoms: RefCell<Vec<Atom>>,
    whole: Vec<String>,
}

fn primes(mut v: i128) -> Vec<(i128, i64)> {
    let mut out = Vec::new();
    let mut d = 2;
    while d * d <= v && d < 100_000 {
        let mut k = 0;
        while v % d == 0 {
            v /= d;
            k += 1;
        }
        if k > 0 {
            out.push((d, k));
        }
        d += 1;
    }
    if v > 1 {
        out.push((v, 1));
    }
    out
}

impl Table {
    pub fn new(whole: &[&str]) -> Table {
        Table { atoms: RefCell::default(), whole: whole.iter().map(|s| s.to_string()).collect() }
    }

    pub fn is_whole(&self, v: &str) -> bool {
        self.whole.iter().any(|w| w == v)
    }

    pub fn atom(&self, k: usize) -> Atom {
        self.atoms.borrow()[k].clone()
    }

    pub fn len(&self) -> usize {
        self.atoms.borrow().len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn slot(&self, a: Atom) -> Option<usize> {
        let mut atoms = self.atoms.borrow_mut();
        if let Some(k) = atoms.iter().position(|x| *x == a) {
            return Some(k);
        }
        (atoms.len() < N).then(|| {
            atoms.push(a);
            atoms.len() - 1
        })
    }

    fn of(&self, a: Atom) -> Option<F> {
        Some(F { p: Poly::var(N, self.slot(a)?), q: Poly::constant(N, 1) })
    }

    pub fn int(&self, v: i128) -> F {
        F { p: Poly::constant(N, v), q: Poly::constant(N, 1) }
    }

    pub fn ratio(&self, a: i128, b: i128) -> Option<F> {
        self.make(Poly::constant(N, a), Poly::constant(N, b))
    }

    pub fn letter(&self, v: &str) -> Option<F> {
        self.of(Atom::Letter(v.into()))
    }

    pub fn seq(&self, name: &str, at: Lin) -> Option<F> {
        self.of(Atom::Seq(name.into(), at))
    }

    /// $(-1)^k$ の文字の番号
    fn signs(&self) -> Vec<usize> {
        self.atoms.borrow().iter().enumerate().filter(|(_, a)| matches!(a, Atom::Power(Base::Minus, _))).map(|(k, _)| k).collect()
    }

    /// $((-1)^k)^2=1$ で次数を下げる
    fn lowered(&self, p: Poly, signs: &[usize]) -> Option<Poly> {
        if signs.iter().all(|s| p.degree(*s) < 2) {
            return Some(p);
        }
        Poly::of_terms(N, p.terms().into_iter().map(|(e, c)| {
            let mut e = e.to_vec();
            signs.iter().for_each(|s| e[*s] %= 2);
            (e, c)
        }))
        .ok()
    }

    fn make(&self, p: Poly, q: Poly) -> Option<F> {
        let signs = self.signs();
        let (mut p, mut q) = (self.lowered(p, &signs)?, self.lowered(q, &signs)?);
        // 分母の (-1)^k を、(a+bs)(a-bs) = a²-b² で消す
        for &s in &signs {
            if q.degree(s) > 0 {
                let other = Poly::of_terms(N, q.terms().into_iter().map(|(e, c)| (e.to_vec(), if e[s] == 1 { -c } else { c }))).ok()?;
                p = self.lowered(p.mul(&other).ok()?, &signs)?;
                q = self.lowered(q.mul(&other).ok()?, &signs)?;
            }
        }
        if q.is_zero() {
            return None;
        }
        let (p, q) = letters::ratio(&p, &q).ok()?;
        // 大きくなりすぎた式は続けない
        (p.terms().len() + q.terms().len() < 400).then_some(F { p, q })
    }

    pub fn add(&self, a: &F, b: &F) -> Option<F> {
        if a.q == b.q {
            return self.make(a.p.add(&b.p).ok()?, a.q.clone());
        }
        self.make(a.p.mul(&b.q).ok()?.add(&b.p.mul(&a.q).ok()?).ok()?, a.q.mul(&b.q).ok()?)
    }

    pub fn neg(&self, a: &F) -> F {
        F { p: a.p.neg(), q: a.q.clone() }
    }

    pub fn sub(&self, a: &F, b: &F) -> Option<F> {
        self.add(a, &self.neg(b))
    }

    pub fn mul(&self, a: &F, b: &F) -> Option<F> {
        self.make(a.p.mul(&b.p).ok()?, a.q.mul(&b.q).ok()?)
    }

    pub fn div(&self, a: &F, b: &F) -> Option<F> {
        self.make(a.p.mul(&b.q).ok()?, a.q.mul(&b.p).ok()?)
    }

    pub fn pow(&self, a: &F, k: i64) -> Option<F> {
        let m = u16::try_from(k.unsigned_abs()).ok().filter(|m| *m < 400)?;
        // 項の多い式の高いべきは広げない
        if m > 12 && a.p.terms().len() + a.q.terms().len() > 2 {
            return None;
        }
        let (p, q) = (a.p.pow(m).ok()?, a.q.pow(m).ok()?);
        if k < 0 { self.make(q, p) } else { self.make(p, q) }
    }

    pub fn sum(&self, list: &[F]) -> Option<F> {
        list.iter().try_fold(self.int(0), |s, x| self.add(&s, x))
    }

    pub fn is_zero(&self, a: &F) -> bool {
        a.p.is_zero()
    }

    pub fn is_one(&self, a: &F) -> bool {
        a.p.as_constant() == Some(1) && a.q.as_constant() == Some(1)
    }

    /// 文字の無い式の値（分子, 分母）
    pub fn number(&self, a: &F) -> Option<(i128, i128)> {
        Some((a.p.as_constant()?, a.q.as_constant()?))
    }

    /// 整数の係数の 1 次式（番号の文字だけ）
    pub fn lin(&self, a: &F) -> Option<Lin> {
        if a.q.as_constant() != Some(1) {
            return None;
        }
        let mut out = Lin::default();
        for (e, c) in a.p.terms() {
            let c = i64::try_from(c).ok()?;
            match e.iter().sum::<u16>() {
                0 => out.c = c,
                1 => match self.atom(e.iter().position(|k| *k == 1)?) {
                    Atom::Letter(v) if self.is_whole(&v) => {
                        out.of.insert(v, c);
                    }
                    _ => return None,
                },
                _ => return None,
            }
        }
        Some(out)
    }

    pub fn of_lin(&self, l: &Lin) -> Option<F> {
        let mut out = self.int(l.c as i128);
        for (v, c) in &l.of {
            out = self.add(&out, &self.mul(&self.letter(v)?, &self.int(*c as i128))?)?;
        }
        Some(out)
    }

    /// 使っている文字（べきの指数・数列の番号も）
    pub fn letters(&self, a: &F) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        let mut put = |v: &str| {
            if !out.iter().any(|x| x == v) {
                out.push(v.into());
            }
        };
        for k in a.p.vars().into_iter().chain(a.q.vars()) {
            self.names(&self.atom(k), &mut put);
        }
        out
    }

    fn names(&self, a: &Atom, put: &mut impl FnMut(&str)) {
        match a {
            Atom::Letter(v) => put(v),
            Atom::Power(b, v) => {
                put(v);
                if let Base::Poly(p) = b {
                    for k in p.vars() {
                        let inner = self.atom(k);
                        match inner {
                            Atom::Letter(v) => put(&v),
                            Atom::Seq(n, _) => put(&n),
                            Atom::Power(..) => {}
                        }
                    }
                }
            }
            Atom::Seq(n, l) => {
                put(n);
                l.of.keys().for_each(|v| put(v));
            }
        }
    }

    pub fn uses(&self, a: &F, v: &str) -> bool {
        self.letters(a).iter().any(|x| x == v)
    }

    /// 既約な因子と重なり（符号と整数の因子は別に返す）
    pub fn factored(&self, p: &Poly) -> Option<(i128, Vec<(Poly, i64)>)> {
        if p.is_zero() {
            return None;
        }
        let mut rest = p.clone();
        let mut out = Vec::new();
        if p.as_constant().is_none() {
            for f in letters::factors(p).ok()? {
                let mut k = 0;
                while let Some(q) = rest.quotient(&f).ok()? {
                    rest = q;
                    k += 1;
                }
                if k > 0 {
                    out.push((f, k));
                }
            }
        }
        // 分けきれずに残った式は、そのまま 1 つの因子に
        match rest.as_constant() {
            Some(c) => Some((c, out)),
            None => {
                let whole = rest.primitive();
                let c = rest.quotient(&whole).ok()??.as_constant()?;
                out.push((whole, 1));
                Some((c, out))
            }
        }
    }

    /// $a^{e}$（e は番号の 1 次式）。a が 0 か、動く番号を含む式で e が数でなければ None（大きさの $n^{n-1}$ は書ける）
    pub fn power(&self, a: &F, e: &Lin) -> Option<F> {
        if let Some(k) = e.number() {
            return self.pow(a, k);
        }
        if self.letters(a).iter().any(|v| self.is_whole(v) && ![super::S, super::P].contains(&v.as_str())) {
            return None;
        }
        let mut out = self.int(1);
        for (poly, side) in [(&a.p, 1), (&a.q, -1)] {
            let (c, factors) = self.factored(poly)?;
            let mut bases: Vec<(Base, i64)> = Vec::new();
            if c < 0 {
                bases.push((Base::Minus, 1));
            }
            bases.extend(primes(c.abs()).into_iter().map(|(p, k)| (Base::Prime(p), k)));
            bases.extend(factors.into_iter().map(|(f, k)| (Base::Poly(f), k)));
            for (b, k) in bases {
                out = self.mul(&out, &self.based(&b, e, k * side)?)?;
            }
        }
        Some(out)
    }

    /// $b^{k e}$
    pub fn based(&self, b: &Base, e: &Lin, k: i64) -> Option<F> {
        let own = match b {
            Base::Minus => self.int(-1),
            Base::Prime(p) => self.int(*p),
            Base::Poly(p) => F { p: p.clone(), q: Poly::constant(N, 1) },
        };
        let mut out = self.pow(&own, e.c.checked_mul(k)?)?;
        for (v, c) in &e.of {
            let x = self.of(Atom::Power(b.clone(), v.clone()))?;
            let k = if *b == Base::Minus { (c * k).rem_euclid(2) } else { c * k };
            out = self.mul(&out, &self.pow(&x, k)?)?;
        }
        Some(out)
    }

    /// 文字 `v` に `by` を入れた式
    pub fn put(&self, a: &F, v: &str, by: &F) -> Option<F> {
        if !self.uses(a, v) {
            return Some(a.clone());
        }
        let mut memo: BTreeMap<usize, F> = BTreeMap::new();
        for k in a.p.vars().into_iter().chain(a.q.vars()) {
            if memo.contains_key(&k) {
                continue;
            }
            let new = match self.atom(k) {
                Atom::Letter(l) if l == v => by.clone(),
                Atom::Power(b, l) => {
                    let e = if l == v { self.lin(by)? } else { Lin::var(&l) };
                    match &b {
                        Base::Poly(p) => {
                            let base = F { p: p.clone(), q: Poly::constant(N, 1) };
                            self.power(&self.put(&base, v, by)?, &e)?
                        }
                        _ => self.based(&b, &e, 1)?,
                    }
                }
                Atom::Seq(n, l) if l.get(v) != 0 => {
                    let mut rest = l.clone();
                    let c = rest.of.remove(v)?;
                    let at = self.add(&self.of_lin(&rest)?, &self.mul(by, &self.int(c as i128))?)?;
                    self.seq(&n, self.lin(&at)?)?
                }
                _ => F { p: Poly::var(N, k), q: Poly::constant(N, 1) },
            };
            memo.insert(k, new);
        }
        let side = |p: &Poly| -> Option<F> {
            let mut out = self.int(0);
            for (e, c) in p.terms() {
                let mut t = self.int(c);
                for (k, d) in e.iter().enumerate().filter(|x| *x.1 > 0) {
                    t = self.mul(&t, &self.pow(&memo[&k], *d as i64)?)?;
                }
                out = self.add(&out, &t)?;
            }
            Some(out)
        };
        let (p, q) = (side(&a.p)?, side(&a.q)?);
        self.div(&p, &q)
    }

    /// 番号をずらした式 $a(v+c)$
    pub fn shift(&self, a: &F, v: &str, c: i64) -> Option<F> {
        self.put(a, v, &self.of_lin(&Lin::shifted(v, c))?)
    }

    pub fn at(&self, a: &F, v: &str, k: i64) -> Option<F> {
        self.put(a, v, &self.int(k as i128))
    }

    /// `v` が `from` 以上の整数のとき 0 にならないか。ほかの文字が入っていれば、その文字の式として 0 でなければよい
    /// （行列式は文字の多項式なので、文字のほとんどの値で成り立つ等式は、いつも成り立つ）
    pub fn never_zero(&self, p: &Poly, v: &str, from: i64) -> Option<bool> {
        let (_, factors) = self.factored(p)?;
        for (f, _) in factors {
            let own: Vec<Atom> = f.vars().into_iter().map(|k| self.atom(k)).collect();
            let only_index = own.iter().all(|a| match a {
                Atom::Letter(l) => self.is_whole(l) && l == v,
                Atom::Power(Base::Poly(_), _) | Atom::Seq(..) => false,
                Atom::Power(_, l) => l == v,
            });
            if !only_index {
                continue;
            }
            if let [Atom::Power(..)] = own.as_slice() {
                if f.terms().len() == 1 {
                    continue;
                }
            }
            if own.len() > 1 || !matches!(own.first(), Some(Atom::Letter(_))) {
                // $2^k-k$ のような混ざった式は、ここでは決めない
                return None;
            }
            // 整数の根は、いちばん低い項の約数。係数の比で押さえた範囲を全部見る
            let k = f.vars()[0];
            let top = f.terms().iter().map(|(_, c)| c.abs()).max()?;
            let bound = i64::try_from(top).ok().filter(|b| *b < 100_000)? + 1;
            let mut at = vec![0.0; N];
            for x in from..=bound.max(from) {
                at[k] = x as f64;
                if f.eval(&at).abs() < 0.5 {
                    return Some(false);
                }
            }
        }
        Some(true)
    }

    /// $\sum_{k=lo}^{hi}f(k)$（$hi\ge lo-1$）。分母に k が（べきの単項式のほかに）入る式は None
    pub fn total(&self, f: &F, k: &str, lo: &F, hi: &F) -> Option<F> {
        let up = self.add(hi, &self.int(1))?;
        let prim = self.primitive(f, k)?;
        self.sub(&self.put(&prim, k, &up)?, &self.put(&prim, k, lo)?)
    }

    /// $g(k+1)-g(k)=f(k)$ となる g
    fn primitive(&self, f: &F, k: &str) -> Option<F> {
        // 分母の因子のうち、k を含むのは単項のべき b^k だけ
        let (_, below) = self.factored(&f.q)?;
        let mut common = F { p: Poly::constant(N, 1), q: Poly::constant(N, 1) };
        for (g, m) in below {
            let own = F { p: g.clone(), q: Poly::constant(N, 1) };
            if !self.uses(&own, k) {
                continue;
            }
            let [v] = g.vars()[..] else { return None };
            if g.terms().len() != 1 || !matches!(self.atom(v), Atom::Power(_, l) if l == k) {
                return None;
            }
            common = self.mul(&common, &self.pow(&own, m)?)?;
        }
        let free = self.mul(f, &common)?;
        // 分子を、k の次数と、k のべきの組ごとに分ける
        type Key = (u16, Vec<(usize, i64)>);
        let mut groups: BTreeMap<Key, F> = BTreeMap::new();
        let below: Vec<(usize, i64)> = common.p.terms().first().map(|(e, _)| e.iter().enumerate().filter(|x| *x.1 > 0).map(|(i, d)| (i, -(*d as i64))).collect()).unwrap_or_default();
        for (e, c) in free.p.terms() {
            let mut degree = 0;
            let mut powers: BTreeMap<usize, i64> = below.iter().copied().collect();
            let mut rest = self.int(c);
            for (i, d) in e.iter().enumerate().filter(|x| *x.1 > 0) {
                match self.atom(i) {
                    Atom::Letter(l) if l == k => degree = *d,
                    Atom::Power(_, l) if l == k => *powers.entry(i).or_default() += *d as i64,
                    Atom::Seq(_, l) if l.get(k) != 0 => return None,
                    _ => rest = self.mul(&rest, &self.pow(&F { p: Poly::var(N, i), q: Poly::constant(N, 1) }, *d as i64)?)?,
                }
            }
            powers.retain(|_, d| *d != 0);
            let slot = groups.entry((degree, powers.into_iter().collect())).or_insert_with(|| self.int(0));
            *slot = self.add(slot, &rest)?;
        }
        let mut out = self.int(0);
        for ((degree, powers), c) in groups {
            // R: k を 1 増やしたときの、べきの部分の倍率
            let (mut r, mut own) = (self.int(1), self.int(1));
            for (i, d) in &powers {
                let x = F { p: Poly::var(N, *i), q: Poly::constant(N, 1) };
                own = self.mul(&own, &self.pow(&x, *d)?)?;
                r = self.mul(&r, &self.pow(&self.at(&x, k, 1)?, *d)?)?;
            }
            let g = self.power_sum(degree as usize, &r, k)?;
            out = self.add(&out, &self.mul(&self.mul(&own, &g)?, &c)?)?;
        }
        self.div(&out, &F { p: free.q.clone(), q: Poly::constant(N, 1) })
    }

    /// $R\,g(k+1)-g(k)=k^m$ となる多項式 g
    fn power_sum(&self, m: usize, r: &F, k: &str) -> Option<F> {
        let flat = self.is_one(r);
        let top = if flat { m + 1 } else { m };
        let binom = |a: usize, b: usize| (0..b).fold(1i128, |s, t| s * (a - t) as i128 / (t as i128 + 1));
        let mut g = vec![self.int(0); top + 1];
        for d in (0..=m).rev() {
            // k^d の係数: R Σ_{e≥d} g_e C(e,d) − g_d = [d=m]
            let (own, start) = if flat { (d + 1, d + 2) } else { (d, d + 1) };
            let mut rest = self.int(i128::from(d == m));
            for (e, x) in g.iter().enumerate().skip(start) {
                rest = self.sub(&rest, &self.mul(&self.mul(r, x)?, &self.int(binom(e, d)))?)?;
            }
            let lead = if flat { self.int(binom(d + 1, d)) } else { self.sub(r, &self.int(1))? };
            g[own] = self.div(&rest, &lead)?;
        }
        let x = self.letter(k)?;
        let mut out = self.int(0);
        for c in g.iter().rev() {
            out = self.add(&self.mul(&out, &x)?, c)?;
        }
        Some(out)
    }
}
