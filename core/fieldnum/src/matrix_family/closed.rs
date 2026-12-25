//! 答えの式。$f(n)\,b^{c\,n(n-1)/2}\,(n!)^a\,(\prod_{k<n}k!)^s\prod\cdots$ の形（[`H`]）にそろえるので、形が同じなら等しい。

use std::collections::BTreeMap;

use super::field::{Atom, Base, Lin, Table, F, N};
use super::pieces::{resolve, Region};
use super::{int_mod, inv_mod, mul_mod, pow_mod, Env, I, J, K, P, S, T};
use crate::elimination::letters::Poly;

/// 閉じた形にならずに残った積
#[derive(Debug, Clone, PartialEq)]
pub enum Prod {
    /// $\prod_{k=\text{from}}^nf(k)$
    Single { from: i64, f: F },
    /// $\prod_{1\le i<j\le n}f(i,j)$
    Pairs(F),
    /// $\prod_{1\le i<j\le2n}f(i,j)$（大きさ $2n$ のパフィアン）
    Doubled(F),
    /// $\prod_{i,j=1}^nf(i,j)$
    Grid(F),
    /// $\prod_{k=1}^n\sum_{d\mid k}\mu(k/d)f(d)$（f は番号 k の式）
    Divisors(F),
}

#[derive(Debug, Clone, PartialEq)]
pub struct H {
    pub f: F,
    /// $b^{c\,n(n-1)/2}$ の底と c（底は違うものだけ、c は 0 でない）
    pub tri: Vec<(Base, i64)>,
    /// $n!$ の指数
    pub fact: i64,
    /// $\prod_{k=1}^{n-1}k!$ の指数
    pub sup: i64,
    pub prods: Vec<Prod>,
}

/// 積に 0 の因子が入る: $n\ge$ この番号で 0
#[derive(Debug, Clone, PartialEq)]
pub enum Product {
    Is(Box<H>),
    ZeroFrom(i64),
}

impl H {
    pub fn of(f: F) -> H {
        H { f, tri: Vec::new(), fact: 0, sup: 0, prods: Vec::new() }
    }

    pub fn with(mut self, p: Prod) -> H {
        self.prods.push(p);
        self
    }

    pub fn mul(&self, tab: &Table, o: &H) -> Option<H> {
        let mut out = self.clone();
        out.f = tab.mul(&self.f, &o.f)?;
        o.tri.iter().for_each(|(b, c)| out.put_tri(b, *c));
        out.fact += o.fact;
        out.sup += o.sup;
        out.prods.extend(o.prods.iter().cloned());
        Some(out)
    }

    pub fn put_tri(&mut self, b: &Base, c: i64) {
        match self.tri.iter_mut().find(|x| x.0 == *b) {
            Some(x) => x.1 += c,
            None => self.tri.push((b.clone(), c)),
        }
        // n(n−1)/2 は整数なので、(−1) の c は偶奇だけ
        self.tri.iter_mut().filter(|x| x.0 == Base::Minus).for_each(|x| x.1 = x.1.rem_euclid(2));
        self.tri.retain(|x| x.1 != 0);
    }

    fn inverse(&self, tab: &Table) -> Option<H> {
        if !self.prods.is_empty() {
            return None;
        }
        let mut out = H::of(tab.div(&tab.int(1), &self.f)?);
        self.tri.iter().for_each(|(b, c)| out.put_tri(b, -c));
        out.fact = -self.fact;
        out.sup = -self.sup;
        Some(out)
    }

    pub fn residue(&self, tab: &Table, at: &Env) -> Option<u64> {
        let m = at.modulus;
        let n = *at.whole.get(S)?;
        let mut out = residue(tab, &self.f, at)?;
        let signed = |x: u64, k: i128| Some(pow_mod(if k < 0 { inv_mod(x, m)? } else { x }, k.unsigned_abs(), m));
        for (b, c) in &self.tri {
            out = mul_mod(out, signed(base(tab, b, at)?, (*c as i128) * (n * (n - 1) / 2) as i128)?, m);
        }
        let fact = |k: i64| (1..=k).fold(1, |s, x| mul_mod(s, x as u64, m));
        out = mul_mod(out, signed(fact(n), self.fact as i128)?, m);
        out = mul_mod(out, signed((1..n).fold(1, |s, k| mul_mod(s, fact(k), m)), self.sup as i128)?, m);
        for p in &self.prods {
            let mut each = |f: &F, at: &Env| -> Option<()> {
                out = mul_mod(out, residue(tab, f, at)?, m);
                Some(())
            };
            match p {
                Prod::Single { from, f } => (*from..=n).try_for_each(|k| each(f, &at.clone().with(K, k)))?,
                Prod::Pairs(f) => (1..=n).try_for_each(|j| (1..j).try_for_each(|i| each(f, &at.clone().with(I, i).with(J, j))))?,
                Prod::Doubled(f) => (1..=2 * n).try_for_each(|j| (1..j).try_for_each(|i| each(f, &at.clone().with(I, i).with(J, j))))?,
                Prod::Grid(f) => (1..=n).try_for_each(|j| (1..=n).try_for_each(|i| each(f, &at.clone().with(I, i).with(J, j))))?,
                Prod::Divisors(f) => {
                    for k in 1..=n {
                        let mut sum = 0;
                        for d in (1..=k).filter(|d| k % d == 0) {
                            sum = (sum + mul_mod(int_mod(mobius(k / d), m), residue(tab, f, &at.clone().with(K, d))?, m)) % m;
                        }
                        out = mul_mod(out, sum, m);
                    }
                }
            }
        }
        Some(out)
    }
}

/// メビウス関数
pub fn mobius(mut k: i64) -> i128 {
    let mut out = 1;
    let mut d = 2;
    while d * d <= k {
        if k % d == 0 {
            k /= d;
            if k % d == 0 {
                return 0;
            }
            out = -out;
        }
        d += 1;
    }
    if k > 1 { -out } else { out }
}

fn base(tab: &Table, b: &Base, at: &Env) -> Option<u64> {
    match b {
        Base::Minus => Some(at.modulus - 1),
        Base::Prime(p) => Some(int_mod(*p, at.modulus)),
        Base::Poly(p) => side(tab, p, at),
    }
}

fn side(tab: &Table, p: &Poly, at: &Env) -> Option<u64> {
    let m = at.modulus;
    let mut values: BTreeMap<usize, u64> = BTreeMap::new();
    for k in p.vars() {
        let v = match tab.atom(k) {
            Atom::Letter(v) => at.whole.get(&v).map_or_else(|| at.letter(&v), |k| int_mod(*k as i128, m)),
            Atom::Power(b, v) => {
                let (x, e) = (base(tab, &b, at)?, *at.whole.get(&v)?);
                pow_mod(if e < 0 { inv_mod(x, m)? } else { x }, e.unsigned_abs() as u128, m)
            }
            Atom::Seq(name, l) => {
                let k = l.of.iter().try_fold(l.c, |s, (v, c)| Some(s + c * at.whole.get(v)?))?;
                at.letter(&format!("{name}[{k}]"))
            }
        };
        values.insert(k, v);
    }
    Some(p.terms().into_iter().fold(0, |s, (e, c)| {
        let t = values.iter().fold(int_mod(c, m), |t, (k, v)| mul_mod(t, pow_mod(*v, e[*k] as u128, m), m));
        (s + t) % m
    }))
}

/// 式の値の余り
pub fn residue(tab: &Table, f: &F, at: &Env) -> Option<u64> {
    Some(mul_mod(side(tab, &f.p, at)?, inv_mod(side(tab, &f.q, at)?, at.modulus)?, at.modulus))
}

/// $\prod_{k=\text{from}}^nf(k)$ を閉じた形に（f は番号 [`K`] の式）
pub fn product(tab: &Table, f: &F, from: i64) -> Option<Product> {
    if tab.is_zero(f) {
        return Some(Product::ZeroFrom(from));
    }
    let count = Lin::shifted(S, 1 - from);
    let mut out = H::of(tab.int(1));
    let mut left: Vec<(Poly, i64)> = Vec::new();
    for (poly, sign) in [(&f.p, 1), (&f.q, -1)] {
        let (c, factors) = tab.factored(poly)?;
        out.f = tab.mul(&out.f, &tab.power(&tab.int(c), &scaled(&count, sign))?)?;
        for (g, m) in factors {
            let m = m * sign;
            let own = F { p: g.clone(), q: Poly::constant(N, 1) };
            if !tab.uses(&own, K) {
                out.f = tab.mul(&out.f, &tab.power(&own, &scaled(&count, m))?)?;
                continue;
            }
            let vars = g.vars();
            if let ([v], 1) = (vars.as_slice(), g.terms().len()) {
                match tab.atom(*v) {
                    Atom::Power(b, _) => {
                        // Σk = n(n−1)/2 + n − from(from−1)/2
                        out.put_tri(&b, m);
                        let e = Lin::shifted(S, -from * (from - 1) / 2);
                        out.f = tab.mul(&out.f, &tab.based(&b, &e, m)?)?;
                        continue;
                    }
                    Atom::Letter(_) => {}
                    Atom::Seq(..) => {
                        left.push((g, m));
                        continue;
                    }
                }
            }
            // k + β
            match tab.lin(&own).filter(|l| l.get(K) == 1 && l.of.len() == 1) {
                Some(l) => {
                    if l.c + from <= 0 {
                        return (m > 0).then_some(Product::ZeroFrom(-l.c));
                    }
                    out.fact += m;
                    let n = tab.letter(S)?;
                    let add = |c: i64| tab.add(&n, &tab.int(c as i128));
                    for t in 1..=l.c.max(0) {
                        out.f = tab.mul(&out.f, &tab.pow(&add(t)?, m)?)?;
                    }
                    for t in 0..(-l.c).max(0) {
                        out.f = tab.div(&out.f, &tab.pow(&add(-t)?, m)?)?;
                    }
                    let low = (1..from + l.c).try_fold(1i128, |s, t| s.checked_mul(t as i128))?;
                    out.f = tab.div(&out.f, &tab.pow(&tab.int(low), m)?)?;
                }
                None => left.push((g, m)),
            }
        }
    }
    // g(k+s)/g(k) は、端だけが残る
    'again: loop {
        for a in 0..left.len() {
            for b in 0..left.len() {
                if left[a].1 <= 0 || left[b].1 >= 0 {
                    continue;
                }
                let of = |p: &Poly| F { p: p.clone(), q: Poly::constant(N, 1) };
                let (top, low) = (of(&left[a].0), of(&left[b].0));
                for s in -4..=4i64 {
                    let Some(moved) = tab.shift(&low, K, s) else { continue };
                    let Some(c) = tab.number(&tab.div(&top, &moved)?).filter(|c| c.0 != 0) else { continue };
                    let m = left[a].1.min(-left[b].1);
                    let mut edge = tab.power(&tab.ratio(c.0, c.1)?, &count)?;
                    for t in 1..=s.abs() {
                        // s>0: Π low(n+t)/low(from+t−1)、s<0: Π low(from−t)/low(n+1−t)
                        let (up, down) = if s > 0 { (Lin::shifted(S, t), from + t - 1) } else { (Lin::shifted(S, 1 - t), from - t) };
                        let (x, y) = (tab.put(&low, K, &tab.of_lin(&up)?)?, tab.at(&low, K, down)?);
                        edge = if s > 0 { tab.div(&tab.mul(&edge, &x)?, &y)? } else { tab.div(&tab.mul(&edge, &y)?, &x)? };
                    }
                    out.f = tab.mul(&out.f, &tab.pow(&edge, m)?)?;
                    left[a].1 -= m;
                    left[b].1 += m;
                    left.retain(|x| x.1 != 0);
                    continue 'again;
                }
            }
        }
        break;
    }
    if !left.is_empty() {
        let mut rest = tab.int(1);
        for (g, m) in left {
            rest = tab.mul(&rest, &tab.pow(&F { p: g, q: Poly::constant(N, 1) }, m)?)?;
        }
        out.prods.push(Prod::Single { from, f: rest });
    }
    Some(Product::Is(Box::new(out)))
}

fn scaled(l: &Lin, m: i64) -> Lin {
    Lin { of: l.of.iter().map(|(v, c)| (v.clone(), c * m)).collect(), c: l.c * m }
}

/// 利用者が書いた、大きさ [`S`] だけの式を、答えの形に
pub fn read(tab: &Table, t: &T) -> Option<H> {
    if let Some(f) = resolve(tab, t, Region::Band(0)) {
        return Some(H::of(f));
    }
    match t {
        T::Mul(l) => l.iter().try_fold(H::of(tab.int(1)), |s, x| s.mul(tab, &read(tab, x)?)),
        T::Fact(a) => {
            let l = tab.lin(&resolve(tab, a, Region::Band(0))?).filter(|l| l.get(S) == 1 && l.of.len() == 1)?;
            let n = tab.letter(S)?;
            let mut out = H::of(tab.int(1));
            out.fact = 1;
            for t in 1..=l.c {
                out.f = tab.mul(&out.f, &tab.add(&n, &tab.int(t as i128))?)?;
            }
            for t in 0..-l.c {
                out.f = tab.div(&out.f, &tab.sub(&n, &tab.int(t as i128))?)?;
            }
            Some(out)
        }
        T::Pow(a, b) => {
            let e = resolve(tab, b, Region::Band(0))?;
            if let Some(k) = tab.lin(&e).and_then(|l| l.number()).filter(|k| k.abs() <= 8) {
                let one = read(tab, a)?;
                let one = if k < 0 { one.inverse(tab)? } else { one };
                return (0..k.abs()).try_fold(H::of(tab.int(1)), |s, _| s.mul(tab, &one));
            }
            // e = c·n(n−1)/2 + 1 次式
            let n = tab.letter(S)?;
            let step = tab.sub(&tab.shift(&e, S, 1)?, &e)?;
            let c = tab.number(&tab.sub(&tab.shift(&step, S, 1)?, &step)?).filter(|c| c.1 == 1)?.0 as i64;
            let half = tab.div(&tab.mul(&n, &tab.sub(&n, &tab.int(1))?)?, &tab.int(2))?;
            let rest = tab.lin(&tab.sub(&e, &tab.mul(&half, &tab.int(c as i128))?)?)?;
            let x = resolve(tab, a, Region::Band(0))?;
            H::of(tab.power(&x, &rest)?).mul(tab, &triangle(tab, &x, c)?)
        }
        _ => None,
    }
}

/// $x^{c\,n(n-1)/2}$（x に番号は入らない）
pub fn triangle(tab: &Table, x: &F, c: i64) -> Option<H> {
    // 底ごとに分けるのは、x^n を作って読む
    let own = tab.power(x, &Lin::var(S))?;
    let mut out = H::of(tab.int(1));
    for (p, sign) in [(&own.p, 1), (&own.q, -1)] {
        for (g, m) in tab.factored(p)?.1 {
            let Atom::Power(b, _) = tab.atom(*g.vars().first()?) else { return None };
            out.put_tri(&b, c * m * sign);
        }
    }
    Some(out)
}

// ---------------------------------------------------------------------------
// LaTeX
// ---------------------------------------------------------------------------

/// 文字の書き方
pub type Name<'a> = &'a dyn Fn(&str) -> String;

fn letter(v: &str, name: Name) -> String {
    match v {
        I => "i".into(),
        J => "j".into(),
        K => "k".into(),
        S | P => name(S),
        _ => name(v),
    }
}

fn signed(first: bool, minus: bool) -> &'static str {
    match (first, minus) {
        (true, true) => "-",
        (true, false) => "",
        (false, true) => "-",
        (false, false) => "+",
    }
}

pub fn lin_latex(l: &Lin, name: Name) -> String {
    let mut parts: Vec<(String, i64)> = l.of.iter().map(|(v, c)| (letter(v, name), *c)).collect();
    parts.sort_by_key(|p| p.1 < 0);
    let mut out = String::new();
    for (v, c) in parts {
        out += signed(out.is_empty(), c < 0);
        if c.abs() != 1 {
            out += &c.abs().to_string();
        }
        out += &v;
    }
    if l.c != 0 || out.is_empty() {
        out += signed(out.is_empty(), l.c < 0);
        out += &l.c.abs().to_string();
    }
    out
}

/// 積 1 つ: 整数・底ごとのべき・そのほかの因子
#[derive(Default)]
struct Parts {
    minus: bool,
    top: i128,
    low: i128,
    powers: Vec<(Base, Lin)>,
    others: Vec<(String, i64, bool)>,
    /// 符号を替えると負の項が減る 1 次式の因子: 今の文と、替えた文（外の − を、ここで消す）
    turned: Option<(String, String)>,
}

impl Parts {
    fn power(&mut self, b: &Base, l: &Lin, m: i64) {
        let k = match self.powers.iter().position(|x| x.0 == *b) {
            Some(k) => k,
            None => {
                self.powers.push((b.clone(), Lin::default()));
                self.powers.len() - 1
            }
        };
        let slot = &mut self.powers[k].1;
        slot.c += l.c * m;
        for (v, c) in &l.of {
            *slot.of.entry(v.clone()).or_default() += c * m;
        }
        slot.of.retain(|_, c| *c != 0);
    }

    /// 整数の中の素因数を、同じ底のべきへ
    fn gather(&mut self) {
        for (b, l) in &mut self.powers {
            match b {
                Base::Minus => {
                    if self.minus {
                        l.c += 1;
                        self.minus = false;
                    }
                    l.of.values_mut().for_each(|c| *c = c.rem_euclid(2));
                    l.of.retain(|_, c| *c != 0);
                    l.c = -l.c.rem_euclid(2);
                    if l.of.is_empty() {
                        self.minus = l.c != 0;
                        l.c = 0;
                    }
                }
                Base::Prime(p) => {
                    while self.top % *p == 0 && self.top != 0 {
                        self.top /= *p;
                        l.c += 1;
                    }
                    while self.low % *p == 0 {
                        self.low /= *p;
                        l.c -= 1;
                    }
                }
                Base::Poly(_) => {}
            }
        }
        self.powers.retain(|x| !x.1.of.is_empty() || x.1.c != 0);
    }

    fn write(mut self, tab: &Table, name: Name) -> (bool, String) {
        self.gather();
        if let Some((now, other)) = self.turned.take().filter(|_| self.minus) {
            if let Some(o) = self.others.iter_mut().find(|o| o.0 == now && o.1 % 2 != 0) {
                o.0 = other;
                self.minus = false;
            }
        }
        // (a+b)^n と (a+b)、a^n と a を 1 つに
        for k in 0..self.powers.len() {
            let Base::Poly(p) = &self.powers[k].0 else { continue };
            let t = poly(tab, p, name);
            while let Some(at) = self.others.iter().position(|o| o.0 == t) {
                self.powers[k].1.c += self.others.remove(at).1;
            }
        }
        // 符号・数・文字の順
        self.powers.sort_by_key(|x| match x.0 {
            Base::Minus => 0,
            Base::Prime(p) => p,
            Base::Poly(_) => i128::MAX,
        });
        let (mut top, mut low) = (Vec::new(), Vec::new());
        for (b, l) in &self.powers {
            let own = match b {
                Base::Minus => "(-1)".to_string(),
                Base::Prime(p) => p.to_string(),
                Base::Poly(p) => {
                    let t = poly(tab, p, name);
                    if p.terms().len() > 1 { format!("({t})") } else { t }
                }
            };
            // 指数の文字の係数が全部負なら、分母へ
            let down = l.of.values().all(|c| *c < 0) && (!l.of.is_empty() || l.c < 0);
            let e = if down { scaled(l, -1) } else { l.clone() };
            let e = lin_latex(&e, name);
            let text = if e == "1" { own } else { format!("{own}^{{{e}}}") };
            if down { &mut low } else { &mut top }.push((text, false));
        }
        for (t, m, sum) in &self.others {
            let own = if *sum && m.abs() != 1 { format!("({t})") } else { t.clone() };
            let text = if m.abs() == 1 { own } else { format!("{own}^{{{}}}", m.abs()) };
            if *m < 0 { &mut low } else { &mut top }.push((text, *sum && m.abs() == 1));
        }
        let minus = self.minus;
        let join = |k: i128, list: &[(String, bool)], alone: bool| {
            let mut out = if k != 1 || list.is_empty() { k.to_string() } else { String::new() };
            for (t, sum) in list {
                // 3·2^n のように、数の後ろに数が続くときは ·
                if out.ends_with(|c: char| c.is_ascii_digit()) && t.starts_with(|c: char| c.is_ascii_digit()) {
                    out += r"\cdot ";
                }
                // \lambda の後ろに文字が続くときは、間を空ける
                if out.rfind('\\').is_some_and(|k| out[k + 1..].chars().all(char::is_alphabetic)) && t.starts_with(char::is_alphabetic) {
                    out.push(' ');
                }
                out += &if *sum && (list.len() > 1 || k != 1 || alone) { format!("({t})") } else { t.clone() };
            }
            out
        };
        let whole = self.low == 1 && low.is_empty();
        let up = join(self.top, &top, whole && minus);
        let text = if whole { up } else { format!(r"\frac{{{up}}}{{{}}}", join(self.low, &low, false)) };
        (self.minus, text)
    }
}

/// 多項式を、項の和で
pub fn poly(tab: &Table, p: &Poly, name: Name) -> String {
    if p.is_zero() {
        return "0".into();
    }
    let mut terms: Vec<(bool, String)> = p
        .terms()
        .into_iter()
        .map(|(e, c)| {
            let mut parts = Parts { minus: c < 0, top: c.abs(), low: 1, ..Default::default() };
            atoms(tab, e, 1, &mut parts, name);
            parts.write(tab, name)
        })
        .collect();
    // 負の項から始めない
    if let Some(k) = terms.iter().position(|t| !t.0) {
        let t = terms.remove(k);
        terms.insert(0, t);
    }
    let mut out = String::new();
    for (minus, t) in terms {
        out += signed(out.is_empty(), minus);
        out += &t;
    }
    out
}

fn atoms(tab: &Table, e: &[u16], sign: i64, parts: &mut Parts, name: Name) {
    for (k, d) in e.iter().enumerate().filter(|x| *x.1 > 0) {
        let d = *d as i64 * sign;
        match tab.atom(k) {
            Atom::Power(b, v) => parts.power(&b, &Lin::var(&v), d),
            Atom::Letter(v) => parts.others.push((letter(&v, name), d, false)),
            Atom::Seq(n, l) => parts.others.push((format!("{}_{{{}}}", name(&n), lin_latex(&l, name)), d, false)),
        }
    }
}

fn parts_of(tab: &Table, f: &F, parts: &mut Parts, name: Name) {
    for (p, sign) in [(&f.p, 1), (&f.q, -1)] {
        let (c, factors) = tab.factored(p).unwrap_or((1, vec![(p.clone(), 1)]));
        if c < 0 {
            parts.minus = !parts.minus;
        }
        if sign > 0 { parts.top = c.abs() } else { parts.low = c.abs() }
        for (g, m) in factors {
            // 項が 1 つの因子は文字 1 つ。和は、同じ底のべきがあればまとめる
            if g.terms().len() == 1 {
                atoms(tab, g.terms()[0].0, m * sign, parts, name);
            } else {
                let t = poly(tab, &g, name);
                let minus = g.terms().iter().filter(|t| t.1 < 0).count();
                if 2 * minus > g.terms().len() && g.terms().iter().all(|t| t.0.iter().sum::<u16>() <= 1) {
                    parts.turned = Some((t.clone(), poly(tab, &g.neg(), name)));
                }
                parts.others.push((t, m * sign, true));
            }
        }
    }
}

pub fn latex(tab: &Table, f: &F, name: Name) -> String {
    if tab.is_zero(f) {
        return "0".into();
    }
    // 因子が 1 つだけの和は、符号を外へ出さない
    if f.q.as_constant() == Some(1) && tab.factored(&f.p).is_some_and(|(c, l)| c.abs() == 1 && l.len() == 1 && l[0].1 == 1) {
        return poly(tab, &f.p, name);
    }
    let mut parts = Parts { top: 1, low: 1, ..Default::default() };
    parts_of(tab, f, &mut parts, name);
    let (minus, t) = parts.write(tab, name);
    format!("{}{t}", if minus { "-" } else { "" })
}

impl H {
    pub fn latex(&self, tab: &Table, name: Name) -> String {
        let n = name(S);
        let mut parts = Parts { top: 1, low: 1, ..Default::default() };
        if tab.is_zero(&self.f) {
            return "0".into();
        }
        parts_of(tab, &self.f, &mut parts, name);
        for (b, c) in &self.tri {
            let own = match b {
                Base::Minus => "(-1)".to_string(),
                Base::Prime(p) => p.to_string(),
                Base::Poly(p) => {
                    let t = poly(tab, p, name);
                    if p.terms().len() > 1 { format!("({t})") } else { t }
                }
            };
            let e = match c.abs() {
                1 => format!(r"\frac{{{n}({n}-1)}}{{2}}"),
                2 => format!("{n}({n}-1)"),
                c if c % 2 == 0 => format!("{}{n}({n}-1)", c / 2),
                c => format!(r"\frac{{{c}{n}({n}-1)}}{{2}}"),
            };
            parts.others.push((format!("{own}^{{{e}}}"), c.signum(), false));
        }
        if self.fact != 0 {
            parts.others.push((if self.fact.abs() == 1 { format!("{n}!") } else { format!("({n}!)") }, self.fact, false));
        }
        let plain = |t: &str| !t.contains(['+', '-', '!']);
        let of = |f: &F| {
            let t = latex(tab, f, name);
            if plain(&t) || t.starts_with(r"\frac") { t } else { format!(r"\left({t}\right)") }
        };
        let mut tail = String::new();
        if self.sup != 0 {
            let p = format!(r"\prod_{{k=1}}^{{{n}-1}}k!");
            if self.sup < 0 || self.sup > 1 {
                parts.others.push((format!(r"\left({p}\right)"), self.sup, false));
            } else {
                tail += &p;
            }
        }
        for p in &self.prods {
            tail += &match p {
                Prod::Single { from, f } => format!(r"\prod_{{k={from}}}^{{{n}}}{}", of(f)),
                Prod::Pairs(f) => format!(r"\prod_{{1\le i<j\le {n}}}{}", of(f)),
                Prod::Doubled(f) => format!(r"\prod_{{1\le i<j\le 2{n}}}{}", of(f)),
                Prod::Grid(f) => format!(r"\prod_{{i,j=1}}^{{{n}}}{}", of(f)),
                // Σ_{d∣k} μ(k/d) d はオイラーの関数
                Prod::Divisors(f) if tab.letter(K).as_ref() == Some(f) => format!(r"\prod_{{k=1}}^{{{n}}}\varphi(k)"),
                Prod::Divisors(f) => format!(r"\prod_{{k=1}}^{{{n}}}\sum_{{d\mid k}}\mu\left(\frac{{k}}{{d}}\right){}", of(f).replace('k', "d")),
            };
        }
        let bare = parts.top == 1 && parts.low == 1 && parts.powers.is_empty() && parts.others.is_empty();
        let (minus, t) = parts.write(tab, name);
        let sign = if minus { "-" } else { "" };
        match (tail.is_empty(), bare) {
            (true, _) => format!("{sign}{t}"),
            (false, true) => format!("{sign}{tail}"),
            // 和の後ろに積が続くと、和の終わりの項だけに掛かって見える
            (false, false) if t.contains(['+', '-']) && !t.starts_with('\\') &&!t.starts_with("(-1)") => format!(r"{sign}\left({t}\right){tail}"),
            (false, false) => format!("{sign}{t}{tail}"),
        }
    }
}
