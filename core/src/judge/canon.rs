//! 正の数の文字のべき・指数関数・ガンマ関数の入った式を、1 通りの形にそろえて比べる。
//! $\frac1{\sqrt{2\pi\sigma^2}}\cdot\sqrt{2\pi}\,\sigma=1$・$\frac{\lambda^a}{\Gamma(a)}\Gamma(a)\lambda^{-a}=1$・$e^{-\frac{\mu^2}{2\sigma^2}+\frac{\mu^2}{2\sigma^2}}=1$ など、
//! 母数の文字を残した積分の閉じた形（[`super::families`]）を、教科書の右辺と比べるのに使う。
//!
//! 式を、項 $R\cdot e^E\cdot\prod b_i^{E_i}$ の和に開く。$R,E,E_i$ は文字の有理式、$b_i$ は正の数・素数・$\pi$・$\Gamma(L)$・開けない部分:
//!
//! - $b^{E}$ の $E$ の定数の整数の部分は $R$ に移す（$\sigma^{a-1}=\sigma^a\cdot\frac1\sigma$）
//! - 正の数の積の累乗は分ける。数は素因数に、$\Gamma(L+k)$ は $\Gamma(L)$ と多項式に
//! - 同じ $E,b_i^{E_i}$ の項の $R$ を足して、全部 0 なら式は 0
//!
//! 使う規則は、文字が正（と、呼ぶ側が言う）なら、どれも値を変えない。0 と示せるときだけ答え、違うとは言わない

use fieldnum::trees::CollectTree as _;
use super::creative::{gcd, quotient};
use crate::exact::mpoly::{Frac, MPoly};
use crate::exact::num::{self, as_int, Int, Rat};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};

/// 文字の数の上限（[`super::creative`] の割り算と同じ）
pub(super) const DIM: usize = 10;
const TERMS: usize = 60;
/// $\Gamma$ のずれ・べきの上限
const FAR: i64 = 40;

#[derive(Clone, Debug)]
pub(super) enum Base {
    Pi,
    Prime(Int),
    /// 正の多項式（先頭の係数が 1）
    Poly(MPoly),
    Gamma(Frac),
    /// 開いた和（正の数）
    Sum(Vec<Mono>),
    /// ほかの部分（関数と、その引数）
    Other(Func, Vec<Vec<Mono>>),
}

#[derive(Clone, Debug)]
pub(super) struct Mono {
    pub(super) r: Frac,
    up: Frac,
    of: Vec<(Base, Frac)>,
}

pub(super) struct Canon<'a> {
    pub names: &'a [String],
    /// 名前の付いた数の値（スライダー）
    pub value: &'a dyn Fn(&str) -> Option<Rat>,
    /// 範囲の全部で正か
    pub positive: &'a dyn Fn(&Expr) -> bool,
}

fn zero() -> Frac {
    Frac::constant(DIM, Rat::ZERO)
}

fn one() -> Frac {
    Frac::constant(DIM, Rat::ONE)
}

/// 約分した分数
pub(super) fn lowest(f: Frac) -> Frac {
    if f.num.is_zero() {
        return zero();
    }
    if f.den.as_constant().is_some() {
        return f;
    }
    let g = gcd(&f.num, &f.den);
    let (n, d) = if g.as_constant().is_some() { (f.num.clone(), f.den.clone()) } else {
        match (quotient(&f.num, &g), quotient(&f.den, &g)) {
            (Some(n), Some(d)) => (n, d),
            _ => (f.num.clone(), f.den.clone()),
        }
    };
    // 分母の先頭の係数を 1 に
    let lead = Rat::ONE / d.t.iter().next_back().map_or(Rat::ONE, |t| t.1.clone());
    let (n, d) = (n.scale(&lead), d.scale(&lead));
    match d.as_constant() {
        Some(c) if !c.is_zero() => Frac::of(n.scale(&(Rat::ONE / c))),
        _ => Frac { num: n, den: d },
    }
}

pub(super) fn plus(a: &Frac, b: &Frac) -> Option<Frac> {
    a.add(b).ok().map(lowest)
}

pub(super) fn times(a: &Frac, b: &Frac) -> Option<Frac> {
    a.mul(b).ok().map(lowest)
}

pub(super) fn minus(a: &Frac) -> Frac {
    Frac { num: a.num.neg(), den: a.den.clone() }
}

pub(super) fn same(a: &Frac, b: &Frac) -> bool {
    match (a.num.mul(&b.den), b.num.mul(&a.den)) {
        (Ok(x), Ok(y)) => x.sub(&y).is_ok_and(|d| d.is_zero()),
        _ => false,
    }
}

fn constant(f: &Frac) -> Option<Rat> {
    Some(f.num.as_constant()? / f.den.as_constant().filter(|d| !d.is_zero())?)
}

/// 定数の項（分母が数のとき）
fn free_part(f: &Frac) -> Rat {
    match f.den.as_constant() {
        Some(d) if !d.is_zero() => f.num.t.get(&vec![0; DIM]).cloned().unwrap_or(Rat::ZERO) / d,
        _ => Rat::ZERO,
    }
}

fn same_sum(a: &[Mono], b: &[Mono]) -> bool {
    a.len() == b.len() && gathered(a.iter().cloned().chain(b.iter().map(|m| Mono { r: minus(&m.r), ..m.clone() })).collect()).is_some_and(|v| v.is_empty())
}

fn same_base(a: &Base, b: &Base) -> bool {
    match (a, b) {
        (Base::Pi, Base::Pi) => true,
        (Base::Prime(p), Base::Prime(q)) => p == q,
        (Base::Poly(p), Base::Poly(q)) => p.sub(q).is_ok_and(|d| d.is_zero()),
        (Base::Gamma(p), Base::Gamma(q)) => same(p, q),
        (Base::Sum(p), Base::Sum(q)) => same_sum(p, q),
        (Base::Other(f, p), Base::Other(g, q)) => f == g && p.len() == q.len() && p.iter().zip(q).all(|(a, b)| same_sum(a, b)),
        _ => false,
    }
}

/// 同じ $e^E\prod b_i^{E_i}$ か
fn alike(a: &Mono, b: &Mono) -> bool {
    a.of.len() == b.of.len() && same(&a.up, &b.up) && a.of.iter().all(|(x, e)| b.of.iter().any(|(y, f)| same_base(x, y) && same(e, f)))
}

pub(super) fn gathered(v: Vec<Mono>) -> Option<Vec<Mono>> {
    let mut out: Vec<Mono> = Vec::new();
    for m in v {
        match out.iter_mut().find(|o| alike(o, &m)) {
            Some(o) => o.r = plus(&o.r, &m.r)?,
            None => out.push(m),
        }
    }
    out.retain(|m| !m.r.num.is_zero());
    (out.len() <= TERMS).then_some(out)
}

impl Mono {
    pub(super) fn of(r: Frac) -> Mono {
        Mono { r, up: zero(), of: Vec::new() }
    }

    pub(super) fn times(&self, o: &Mono) -> Option<Mono> {
        let mut out = Mono { r: times(&self.r, &o.r)?, up: plus(&self.up, &o.up)?, of: self.of.clone() };
        for (b, e) in &o.of {
            out.raise(b.clone(), e.clone())?;
        }
        Some(out)
    }

    /// $b^e$ を掛ける。指数の、定数の整数の部分は係数に
    fn raise(&mut self, b: Base, e: Frac) -> Option<()> {
        let old = self.of.iter().position(|(c, _)| same_base(c, &b));
        let e = match old {
            Some(i) => plus(&self.of.remove(i).1, &e)?,
            None => e,
        };
        // 有理式の底だけ、整数のべきを係数に移せる
        let plain = match &b {
            Base::Prime(p) => Some(MPoly::constant(DIM, Rat::from(p.clone()))),
            Base::Poly(p) => Some(p.clone()),
            _ => None,
        };
        let e = match plain {
            Some(p) => {
                let k = Int::from(free_part(&e).floor());
                let n = i64::try_from(k.clone()).ok().filter(|n| n.abs() <= FAR)?;
                if n != 0 {
                    self.r = times(&self.r, &Frac::of(p).pow(n).ok()??)?;
                }
                plus(&e, &Frac::constant(DIM, -Rat::from(k)))?
            }
            None => e,
        };
        if !e.num.is_zero() {
            self.of.push((b, e));
        }
        Some(())
    }

    /// 正の項の `e` 乗
    pub(super) fn power(&self, e: &Frac) -> Option<Mono> {
        let mut out = Mono { r: one(), up: times(&self.up, e)?, of: Vec::new() };
        for (b, k) in &self.of {
            out.raise(b.clone(), times(k, e)?)?;
        }
        for (p, sign) in [(&self.r.num, false), (&self.r.den, true)] {
            let e = if sign { minus(e) } else { e.clone() };
            for (b, k) in factors(p)? {
                out.raise(b, times(&e, &Frac::constant(DIM, Rat::from(k)))?)?;
            }
        }
        Some(out)
    }
}

/// 正の多項式を、素数・文字・残りの多項式の積に
fn factors(p: &MPoly) -> Option<Vec<(Base, i64)>> {
    let mut out = Vec::new();
    let mut rest = p.clone();
    for i in 0..DIM {
        let k = rest.t.keys().map(|e| e[i]).min()?;
        if k > 0 {
            out.push((Base::Poly(MPoly::var(DIM, i)), i64::from(k)));
            rest.t = rest.t.into_iter().map(|(mut e, c)| {
                e[i] -= k;
                (e, c)
            }).collect_tree().into();
        }
    }
    let lead = rest.t.iter().next_back()?.1.clone();
    let monic = rest.scale(&(Rat::ONE / &lead));
    if monic.as_constant().is_none() {
        // 先頭が負でも、多項式の全体が正なら、−1 をまとめて外せない
        if num::sign(&lead) < 0 {
            let flipped = rest.scale(&(-Rat::ONE / &lead));
            out.push((Base::Poly(flipped), 1));
            out.extend(primes(&-lead)?);
            return Some(out);
        }
        out.push((Base::Poly(monic), 1));
    }
    (num::sign(&lead) > 0).then_some(())?;
    out.extend(primes(&lead)?);
    Some(out)
}

fn primes(q: &Rat) -> Option<Vec<(Base, i64)>> {
    let mut out = Vec::new();
    for (v, sign) in [(q.numerator().clone(), 1), (Int::from(q.denominator().clone()), -1)] {
        let mut v = i64::try_from(v).ok().filter(|v| (1..1_000_000_000).contains(v))?;
        let mut p = 2;
        while v > 1 {
            if p * p > v {
                p = v;
            }
            let mut k = 0;
            while v % p == 0 {
                v /= p;
                k += 1;
            }
            if k > 0 {
                out.push((Base::Prime(Int::from(p)), sign * k));
            }
            p += 1;
        }
    }
    Some(out)
}

impl Canon<'_> {
    /// 式の値が、文字のどの値でも 0 と示せるか
    pub(super) fn vanishes(&self, e: &Expr) -> bool {
        self.names.len() <= DIM && self.sum(e).is_some_and(|v| v.is_empty())
    }

    fn number(&self, q: Rat) -> Vec<Mono> {
        if q.is_zero() { Vec::new() } else { vec![Mono::of(Frac::constant(DIM, q))] }
    }

    /// 式を開いた項の和
    pub(super) fn terms(&self, e: &Expr) -> Option<Vec<Mono>> {
        (self.names.len() <= DIM).then(|| self.sum(e))?
    }

    /// 有理式だけの式
    pub(super) fn plain(&self, e: &Expr) -> Option<Frac> {
        let v = self.sum(e)?;
        v.iter().try_fold(zero(), |s, m| if m.of.is_empty() && m.up.num.is_zero() { plus(&s, &m.r) } else { None })
    }

    /// `m`（正の数）の `e` 乗
    fn raised(&self, v: Vec<Mono>, e: &Frac) -> Option<Vec<Mono>> {
        if let [m] = v.as_slice() {
            return Some(vec![m.power(e)?]);
        }
        // 有理式の和は 1 つの分数に
        if v.iter().all(|m| m.of.is_empty() && m.up.num.is_zero()) {
            let r = v.iter().try_fold(zero(), |s, m| plus(&s, &m.r))?;
            return Some(vec![Mono::of(r).power(e)?]);
        }
        let mut m = Mono::of(one());
        m.raise(Base::Sum(v), e.clone())?;
        Some(vec![m])
    }

    fn sum(&self, e: &Expr) -> Option<Vec<Mono>> {
        let product = |a: &[Mono], b: &[Mono]| -> Option<Vec<Mono>> {
            (a.len() * b.len() <= TERMS * 4).then_some(())?;
            gathered(a.iter().flat_map(|x| b.iter().map(move |y| x.times(y))).collect::<Option<_>>()?)
        };
        match e {
            Expr::Num(v) => Some(self.number(super::literal::exact(*v)?)),
            Expr::Const(Constant::Pi) => {
                let mut m = Mono::of(one());
                m.raise(Base::Pi, one())?;
                Some(vec![m])
            }
            Expr::Const(Constant::E) => Some(vec![Mono { up: one(), ..Mono::of(one()) }]),
            Expr::Var(n) => match self.names.iter().position(|m| m == n) {
                Some(i) => Some(vec![Mono::of(Frac::of(MPoly::var(DIM, i)))]),
                None => Some(self.number((self.value)(n)?)),
            },
            Expr::Neg(a) => Some(self.sum(a)?.into_iter().map(|m| Mono { r: minus(&m.r), ..m }).collect()),
            Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => {
                let sign = matches!(e, Expr::Bin(BinOp::Sub, ..));
                let mut v = self.sum(a)?;
                v.extend(self.sum(b)?.into_iter().map(|m| if sign { Mono { r: minus(&m.r), ..m } } else { m }));
                gathered(v)
            }
            Expr::Bin(BinOp::Mul, a, b) => product(&self.sum(a)?, &self.sum(b)?),
            Expr::Bin(BinOp::Div, a, b) => {
                let below = self.sum(b)?;
                let back = if below.iter().all(|m| m.of.is_empty() && m.up.num.is_zero()) {
                    let r = below.iter().try_fold(zero(), |s, m| plus(&s, &m.r))?;
                    vec![Mono::of(lowest(r.inv()?))]
                } else if let [m] = below.as_slice() {
                    // 係数の符号は、割り算では変わらない
                    let mut out = Mono { r: lowest(m.r.inv()?), up: minus(&m.up), of: Vec::new() };
                    for (b, k) in &m.of {
                        out.raise(b.clone(), minus(k))?;
                    }
                    vec![out]
                } else {
                    let mut m = Mono::of(one());
                    m.raise(Base::Sum(below), minus(&one()))?;
                    vec![m]
                };
                product(&self.sum(a)?, &back)
            }
            Expr::Bin(BinOp::Pow, a, k) => {
                if matches!(**a, Expr::Const(Constant::E)) {
                    return self.exponential(k);
                }
                let up = self.plain(k)?;
                if let Some(n) = constant(&up).and_then(|c| as_int(&c)).and_then(|n| i64::try_from(n).ok()).filter(|n| (0..=12).contains(n)) {
                    let base = self.sum(a)?;
                    return (0..n).try_fold(self.number(Rat::ONE), |p, _| product(&p, &base));
                }
                (self.positive)(a).then(|| self.raised(self.sum(a)?, &up))?
            }
            Expr::Call(Func::Exp, v) => self.exponential(&v[0]),
            Expr::Call(Func::Sqrt, v) => (self.positive)(&v[0]).then(|| self.raised(self.sum(&v[0])?, &Frac::constant(DIM, Rat::ONE / Rat::from(2))))?,
            Expr::Call(Func::Gamma, v) => self.gamma(&v[0]),
            Expr::Call(f, v) if v.len() == 1 => {
                let mut m = Mono::of(one());
                m.of.push((Base::Other(*f, vec![self.sum(&v[0])?]), one()));
                Some(vec![m])
            }
            _ => None,
        }
    }

    fn exponential(&self, e: &Expr) -> Option<Vec<Mono>> {
        Some(vec![Mono { up: self.plain(e)?, ..Mono::of(one()) }])
    }

    /// $\Gamma(L)$（引数は正）: 定数の項を 0 以上 1 未満（整数だけなら階乗）にそろえる
    fn gamma(&self, e: &Expr) -> Option<Vec<Mono>> {
        (self.positive)(e).then_some(())?;
        let l = self.plain(e)?;
        let half = Rat::ONE / Rat::from(2);
        let mut m = Mono::of(one());
        let c = free_part(&l);
        let whole = constant(&l);
        let k = i64::try_from(Int::from(c.floor())).ok().filter(|k| k.abs() <= FAR)?;
        // 数だけなら Γ(1)・Γ(1/2) まで下げる
        let down = if whole.is_some() && Rat::from(k) == c { k - 1 } else { k };
        let base = plus(&l, &Frac::constant(DIM, -Rat::from(down)))?;
        // Γ(b + d) = b(b+1)…(b+d−1) Γ(b)、d < 0 なら割る
        for i in 0..down.abs() {
            let at = if down > 0 { i } else { -i - 1 };
            let f = plus(&base, &Frac::constant(DIM, Rat::from(at)))?;
            m.r = times(&m.r, &if down > 0 { f } else { lowest(f.inv()?) })?;
        }
        match constant(&base) {
            Some(b) if b == Rat::ONE => {}
            Some(b) if b == half => m.raise(Base::Pi, Frac::constant(DIM, half))?,
            _ => m.of.push((Base::Gamma(base), one())),
        }
        Some(vec![m])
    }
}

/// 文字 `i` の 1 文字だけの底か
fn letter_of(b: &Base) -> Option<usize> {
    let Base::Poly(p) = b else { return None };
    (0..DIM).find(|i| *p == MPoly::var(DIM, *i))
}

fn uses(f: &Frac, i: usize) -> bool {
    f.num.deg_in(i) > 0 || f.den.deg_in(i) > 0
}

/// 相加相乗平均の道（[`super::weighted`]）のための、項の読み
impl Mono {
    pub(super) fn negated(&self) -> Mono {
        Mono { r: minus(&self.r), ..self.clone() }
    }

    /// 係数のほかの因子が、どれも正の数と分かるか（$\sin x$ などの関数が無い）
    pub(super) fn positive_bases(&self) -> bool {
        !self.of.iter().any(|(b, _)| matches!(b, Base::Other(..)))
    }

    /// 係数（有理式）だけなら、その式
    pub(super) fn plain(&self) -> Option<Frac> {
        (self.of.is_empty() && self.up.num.is_zero()).then(|| self.r.clone())
    }

    /// 文字が、べきの底（係数を含む）・e の指数・べきの指数のどこに出るか
    pub(super) fn places(&self, below: &mut [bool], above: &mut [bool], inside: &mut [bool]) {
        for i in 0..below.len() {
            below[i] |= uses(&self.r, i);
            above[i] |= uses(&self.up, i);
            for (b, e) in &self.of {
                inside[i] |= uses(e, i);
                match (letter_of(b), b) {
                    (Some(j), _) => below[i] |= i == j,
                    (None, Base::Poly(p)) => inside[i] |= p.deg_in(i) > 0,
                    (None, Base::Pi | Base::Prime(_)) => {}
                    // ほかの部分は、文字を見分けない
                    _ => inside[i] = true,
                }
            }
        }
    }

    /// 係数の分子を、`bases` の文字の単項式ごとに分けた項（分母は、その文字の単項式だけのとき）
    pub(super) fn by_letters(&self, bases: &[usize]) -> Option<Vec<Mono>> {
        let mut groups: Vec<(Vec<u32>, MPoly)> = Vec::new();
        for (e, c) in &self.r.num.t {
            let key: Vec<u32> = bases.iter().map(|&i| e[i]).collect();
            match groups.iter_mut().find(|g| g.0 == key) {
                Some(g) => {
                    g.1.t.insert(e.clone(), c.clone());
                }
                None => {
                    let mut p = MPoly::zero(DIM);
                    p.t.insert(e.clone(), c.clone());
                    groups.push((key, p));
                }
            }
        }
        let plain = bases.iter().all(|&i| self.r.den.t.keys().all(|e| e[i] == self.r.den.deg_in(i)));
        (plain || groups.len() == 1).then(|| groups.into_iter().map(|(_, num)| Mono { r: lowest(Frac { num, den: self.r.den.clone() }), ..self.clone() }).collect())
    }

    /// `bases` の文字の指数・`ups` の文字の、e の指数での 1 次の係数と、残りの項
    pub(super) fn split(&self, bases: &[usize], ups: &[usize]) -> Option<(Vec<Frac>, Mono)> {
        let mut out = Vec::new();
        let mut rest = self.clone();
        for &i in bases {
            let mut k = zero();
            if let Some(at) = rest.of.iter().position(|(b, _)| letter_of(b) == Some(i)) {
                k = rest.of.remove(at).1;
            }
            // 係数の分子・分母は、どの項も文字の同じべきを持つときだけ
            for (up, sign) in [(true, 1i64), (false, -1)] {
                let p = if up { &mut rest.r.num } else { &mut rest.r.den };
                let d = p.deg_in(i);
                if p.t.keys().any(|e| e[i] != d) {
                    return None;
                }
                p.t = std::mem::take(&mut p.t).into_iter().map(|(mut e, c)| {
                    e[i] = 0;
                    (e, c)
                }).collect_tree().into();
                k = plus(&k, &Frac::constant(DIM, Rat::from(sign * i64::from(d))))?;
            }
            out.push(k);
        }
        rest.r = lowest(rest.r);
        for &i in ups {
            if rest.up.den.deg_in(i) > 0 {
                return None;
            }
            let mut c = MPoly::zero(DIM);
            for (e, v) in &rest.up.num.t {
                match e[i] {
                    0 => {}
                    1 if ups.iter().all(|&j| j == i || e[j] == 0) => {
                        let mut e = e.clone();
                        e[i] = 0;
                        c.t.insert(e, v.clone());
                    }
                    _ => return None,
                }
            }
            out.push(lowest(Frac { num: c, den: rest.up.den.clone() }));
        }
        rest.up.num.t.retain(|e, _| ups.iter().all(|&i| e[i] == 0));
        rest.up = lowest(rest.up);
        Some((out, rest))
    }

    /// 式に戻したもの（Γ などの底は戻さない）
    pub(super) fn expr(&self, name: &dyn Fn(&Frac) -> Expr) -> Option<Expr> {
        use crate::diff::mul;
        let power = |a: Expr, k: &Frac| Expr::Bin(BinOp::Pow, Box::new(a), Box::new(name(k)));
        let mut out = name(&self.r);
        if !self.up.num.is_zero() {
            out = mul(out, power(Expr::Const(Constant::E), &self.up));
        }
        for (b, e) in &self.of {
            let b = match b {
                Base::Pi => Expr::Const(Constant::Pi),
                Base::Prime(p) => name(&Frac::constant(DIM, Rat::from(p.clone()))),
                Base::Poly(p) => name(&Frac::of(p.clone())),
                _ => return None,
            };
            out = mul(out, power(b, e));
        }
        Some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn zero(text: &str) -> bool {
        let names: Vec<String> = ["a", "b", "s", "m", "p"].map(String::from).to_vec();
        let e = crate::parser::parse(text).unwrap_or_else(|e| panic!("{text}: {}", e.message));
        Canon { names: &names, value: &|_| None, positive: &|_| true }.vanishes(&e)
    }

    #[test]
    fn powers_of_positive_letters() {
        for text in [
            "1/(sqrt(2*pi*s^2))*sqrt(2*pi)*s-1",
            "s^a/gamma(a)*gamma(a)/s^a-1",
            "gamma(a+2)-a*(a+1)*gamma(a)",
            "gamma(5/2)-3*sqrt(pi)/4",
            "e^(-m^2/(2*s^2))*e^((m/s^2)^2/(4*(1/(2*s^2))))-1",
            "(a+b)^p/(a+b)^(p-2)-(a+b)^2",
            "(4*s)^a-2^(2*a)*s^a",
            "a*(1/a+1/b)-(a+b)/b",
            "gamma(6)-120",
        ] {
            assert!(zero(text), "{text}");
        }
        for text in ["1/(sqrt(2*pi*s))*sqrt(2*pi)*s-1", "gamma(a+2)-a*gamma(a)", "e^(-m^2/s)-1", "(4*s)^a-4*s^a"] {
            assert!(!zero(text), "{text}");
        }
    }
}
