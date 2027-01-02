//! 根号・三角関数・双曲線関数・指数関数の混ざった式が、恒等的に 0 かを、有理式の計算で示す。
//!
//! 曲率・捩率・ガウス曲率・フレネの式の定義には $\lvert\gamma'(t)\rvert=\sqrt{\cdots}$ が何重にも入る。
//! $\sin u,\cos u,\cosh u,\sinh u,e^u$ と根号 1 つずつを文字に置き、
//!
//! - $\sin^2u=1-\cos^2u$・$\sinh^2u=\cosh^2u-1$・$r^2=R$（$r=\sqrt R$）で次数を下げる
//! - 角の和 $\sin(u+v)$・倍角 $\sin2u$ は、加法定理で開く
//! - $R$ が完全平方 $P^2$ で、$P$ がいつも正なら $r=P$（$\sqrt{1+\sinh^2u}=\cosh u$）
//!
//! として分子を計算する。分子が 0 になれば恒等的に 0。0 にならないときは何も言わない（根号どうしの関係を全部は知らないため）

use fieldnum::trees::CollectTree as _;
use super::mpoly::{Big, Frac, MPoly};
use super::num::{Int, Nat, Rat};
use super::term::{Atom, Term};
use crate::functions::Func;

/// 文字の数の上限
const NV: usize = 24;
/// 倍角・べきの上限
const TIMES: i64 = 12;

#[derive(Debug, Clone, PartialEq)]
enum Gen {
    /// 文字・π・ほかの関数の値
    Plain(Term),
    I,
    Sin(Term),
    Cos(Term),
    Sinh(Term),
    Cosh(Term),
    Exp(Term),
    /// 根号 √R（R は、番号の小さい文字だけの多項式）
    Root(MPoly),
}

struct Field {
    gens: Vec<Gen>,
    /// 角・指数の中の単項式と、その係数の最大公約数
    steps: Vec<(Term, Rat)>,
}

type Out<T> = Result<T, Big>;

/// 和の項を、係数と単項式に
fn monomials(u: &Term) -> Vec<(Rat, Term)> {
    let terms = if let Term::Add(v) = u { v.clone() } else { vec![u.clone()] };
    terms
        .into_iter()
        .map(|t| match &t {
            Term::Num(q) => (q.clone(), Term::one()),
            Term::Mul(v) => match &v[0] {
                Term::Num(q) => (q.clone(), super::term::mul(v[1..].to_vec())),
                _ => (Rat::ONE, t),
            },
            _ => (Rat::ONE, t),
        })
        .collect()
}

fn rat_gcd(a: &Rat, b: &Rat) -> Rat {
    let n = super::num::gcd(&(a.numerator() * Int::from(b.denominator().clone())), &(b.numerator() * Int::from(a.denominator().clone())));
    Rat::from(n) / (Rat::from(Int::from(a.denominator().clone())) * Rat::from(Int::from(b.denominator().clone())))
}

/// 根号の中が有理数のとき: √q = a√k（k は平方因子の小さい整数）
fn split_square(q: &Rat) -> Option<(Rat, Nat)> {
    if *q < Rat::ZERO {
        return None;
    }
    let mut k = (q.numerator() * Int::from(q.denominator().clone())).unsigned_abs_nat()?;
    let mut out = Nat::ONE;
    for p in 2u32..200 {
        let s = Nat::from(p * p);
        while !k.is_zero() && (&k % &s).is_zero() {
            k = &k / &s;
            out *= Nat::from(p);
        }
    }
    let root = k.nth_root(2);
    if &root * &root == k {
        out *= root;
        k = Nat::ONE;
    }
    Some((Rat::from(Int::from(out)) / Rat::from(Int::from(q.denominator().clone())), k))
}

trait Unsigned {
    fn unsigned_abs_nat(self) -> Option<Nat>;
}

impl Unsigned for Int {
    fn unsigned_abs_nat(self) -> Option<Nat> {
        Nat::try_from(self).ok()
    }
}

impl Field {
    fn new(t: &Term) -> Field {
        let mut f = Field { gens: Vec::new(), steps: Vec::new() };
        f.scan(t);
        f
    }

    /// 角・指数の中の単項式を集める
    fn scan(&mut self, t: &Term) {
        let mut angle = |u: &Term| {
            for (q, m) in monomials(u) {
                if q.is_zero() {
                    continue;
                }
                match self.steps.iter_mut().find(|s| s.0 == m) {
                    Some(s) => s.1 = rat_gcd(&s.1, &q),
                    None => self.steps.push((m, if q < Rat::ZERO { -q } else { q })),
                }
            }
        };
        match t {
            Term::Fn(Func::Sin | Func::Cos | Func::Tan | Func::Sinh | Func::Cosh | Func::Tanh, a) if a.len() == 1 => {
                angle(&a[0]);
                self.scan(&a[0]);
            }
            Term::Pow(b, e) if **b == Term::Atom(Atom::E) => {
                angle(e);
                self.scan(e);
            }
            Term::Pow(b, e) => {
                self.scan(b);
                self.scan(e);
            }
            Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) => v.iter().for_each(|x| self.scan(x)),
            _ => {}
        }
    }

    fn var(&mut self, g: Gen) -> Out<MPoly> {
        let k = match self.gens.iter().position(|h| *h == g) {
            Some(k) => k,
            None if self.gens.len() < NV => {
                self.gens.push(g);
                self.gens.len() - 1
            }
            None => return Err(Big),
        };
        Ok(MPoly::var(NV, k))
    }

    /// 関係 $\sin^2=1-\cos^2$・$r^2=R$ で次数を下げる
    fn reduce(&mut self, p: &MPoly) -> Out<MPoly> {
        let one = MPoly::one(NV);
        let mut out = p.clone();
        for k in (0..self.gens.len()).rev() {
            if out.deg_in(k) < 2 {
                continue;
            }
            let rule = match self.gens[k].clone() {
                Gen::Sin(u) => {
                    let c = self.var(Gen::Cos(u))?;
                    one.sub(&c.mul(&c)?)?
                }
                Gen::Sinh(u) => {
                    let c = self.var(Gen::Cosh(u))?;
                    c.mul(&c)?.sub(&one)?
                }
                Gen::I => one.neg(),
                // |sin u|² = sin²u は、sin² のままにしない
                Gen::Root(r) => if r.t.len() == 1 && r.as_constant().is_none() { self.reduce_below(k, &r)? } else { r },
                _ => continue,
            };
            out = out.reduce(k, 2, &rule)?;
        }
        Ok(out)
    }

    /// 根号の中 `r` 自身を、番号の小さい文字の関係で
    fn reduce_below(&mut self, k: usize, r: &MPoly) -> Out<MPoly> {
        if r.deg_in(k) > 0 { Ok(r.clone()) } else { self.reduce(r) }
    }

    fn tidy(&mut self, f: Frac) -> Out<Frac> {
        let (num, den) = (self.reduce(&f.num)?, self.reduce(&f.den)?);
        Ok(self.cancel(Frac { num, den }))
    }

    /// 分子と分母に共通の、文字のべきと、同じ多項式を約す
    fn cancel(&self, mut f: Frac) -> Frac {
        if f.num.is_zero() {
            return Frac::constant(NV, Rat::ZERO);
        }
        if let Some(q) = divided(&f.num, &f.den) {
            return Frac::of(q);
        }
        for k in 0..self.gens.len() {
            while let (Some(a), Some(b)) = (f.num.div_var(k), f.den.div_var(k)) {
                f = Frac { num: a, den: b };
            }
        }
        if let Some(q) = divided(&f.den, &f.num) {
            return Frac { num: MPoly::one(NV), den: q };
        }
        f
    }

    /// 角の和の (sin, cos) か (sinh, cosh)
    fn angle(&mut self, u: &Term, round: bool) -> Out<(MPoly, MPoly)> {
        let sign = if round { -Rat::ONE } else { Rat::ONE };
        let (mut s, mut c) = (MPoly::zero(NV), MPoly::one(NV));
        for (q, m) in monomials(u) {
            if q.is_zero() {
                continue;
            }
            let (base, k) = self.step(&q, &m)?;
            let pair = if round { (Gen::Sin(base.clone()), Gen::Cos(base)) } else { (Gen::Sinh(base.clone()), Gen::Cosh(base)) };
            let (s1, c1) = (self.var(pair.0)?, self.var(pair.1)?);
            let (mut sk, mut ck) = (MPoly::zero(NV), MPoly::one(NV));
            for _ in 0..k.abs() {
                let next = (sk.mul(&c1)?.add(&ck.mul(&s1)?)?, ck.mul(&c1)?.add(&sk.mul(&s1)?.scale(&sign))?);
                sk = self.reduce(&next.0)?;
                ck = self.reduce(&next.1)?;
            }
            if k < 0 {
                sk = sk.neg();
            }
            let next = (s.mul(&ck)?.add(&c.mul(&sk)?)?, c.mul(&ck)?.add(&s.mul(&sk)?.scale(&sign))?);
            s = self.reduce(&next.0)?;
            c = self.reduce(&next.1)?;
        }
        Ok((s, c))
    }

    /// 係数 q の単項式 m を、いちばん小さい刻みの何倍かに
    fn step(&self, q: &Rat, m: &Term) -> Out<(Term, i64)> {
        let step = self.steps.iter().find(|s| s.0 == *m).map(|s| s.1.clone()).ok_or(Big)?;
        let k = super::num::as_int(&(q.clone() / step.clone())).and_then(|k| i64::try_from(k).ok()).filter(|k| k.abs() <= TIMES).ok_or(Big)?;
        Ok((super::term::mul(vec![Term::Num(step), m.clone()]), k))
    }

    fn conv(&mut self, t: &Term) -> Out<Frac> {
        if super::exhausted() {
            return Err(Big);
        }
        let f = match t {
            Term::Num(q) => return Ok(Frac::constant(NV, q.clone())),
            Term::Atom(Atom::I) => Frac::of(self.var(Gen::I)?),
            Term::Sym(_) | Term::Atom(_) => Frac::of(self.var(Gen::Plain(t.clone()))?),
            Term::Add(v) => {
                let mut acc = Frac::constant(NV, Rat::ZERO);
                for a in v {
                    let x = self.conv(a)?;
                    acc = acc.add(&x)?;
                    acc = self.tidy(acc)?;
                }
                return Ok(acc);
            }
            Term::Mul(v) => {
                let mut acc = Frac::constant(NV, Rat::ONE);
                for a in v {
                    let x = self.conv(a)?;
                    acc = acc.mul(&x)?;
                    acc = self.tidy(acc)?;
                }
                return Ok(acc);
            }
            Term::Pow(b, e) if **b == Term::Atom(Atom::E) => {
                let mut acc = Frac::constant(NV, Rat::ONE);
                for (q, m) in monomials(e) {
                    let (base, k) = self.step(&q, &m)?;
                    let x = Frac::of(self.var(Gen::Exp(base))?);
                    acc = acc.mul(&x.pow(k)?.ok_or(Big)?)?;
                }
                acc
            }
            Term::Pow(b, e) => match &**e {
                Term::Num(q) => self.power(b, q)?,
                _ => Frac::of(self.var(Gen::Plain(t.clone()))?),
            },
            Term::Fn(Func::Abs, a) if a.len() == 1 => {
                let x = self.conv(&a[0])?;
                let s = x.mul(&x)?;
                let s = self.tidy(s)?;
                self.root(&s)?
            }
            Term::Fn(f @ (Func::Sin | Func::Cos | Func::Tan | Func::Sinh | Func::Cosh | Func::Tanh), a) if a.len() == 1 => {
                let (s, c) = self.angle(&a[0], matches!(f, Func::Sin | Func::Cos | Func::Tan))?;
                match f {
                    Func::Sin | Func::Sinh => Frac::of(s),
                    Func::Cos | Func::Cosh => Frac::of(c),
                    _ => Frac { num: s, den: c },
                }
            }
            Term::Fn(..) => Frac::of(self.var(Gen::Plain(t.clone()))?),
            _ => return Err(Big),
        };
        self.tidy(f)
    }

    fn power(&mut self, b: &Term, q: &Rat) -> Out<Frac> {
        let base = self.conv(b)?;
        let small = |k: Int| i64::try_from(k).ok().filter(|k| k.abs() <= 2 * TIMES).ok_or(Big);
        let of = |f: Frac, k: i64| -> Out<Frac> { f.pow(k)?.ok_or(Big) };
        if let Some(k) = super::num::as_int(q) {
            return of(base, small(k)?);
        }
        let k = super::num::as_int(&(q.clone() * Rat::from(2))).ok_or(Big)?;
        let r = self.root(&base)?;
        of(r, small(k)?)
    }

    /// √f
    fn root(&mut self, f: &Frac) -> Out<Frac> {
        // √(n/d) = √(nd)/√(d²)
        let whole = f.den.as_constant().is_some();
        let (top, low) = if whole { (f.num.scale(&(Rat::ONE / f.den.as_constant().ok_or(Big)?)), Frac::constant(NV, Rat::ONE)) } else { (f.num.mul(&f.den)?, self.square_root(&f.den)?) };
        let top = self.reduce(&top)?;
        let top = self.root_of(&top)?;
        top.mul(&low.inv().ok_or(Big)?)
    }

    /// √(p²) = |p|
    fn square_root(&mut self, p: &MPoly) -> Out<Frac> {
        if self.positive(p) {
            return Ok(Frac::of(p.clone()));
        }
        if self.positive(&p.neg()) {
            return Ok(Frac::of(p.neg()));
        }
        let s = self.reduce(&p.mul(p)?)?;
        self.root_of(&s)
    }

    /// √p（p は次数を下げた多項式）
    fn root_of(&mut self, p: &MPoly) -> Out<Frac> {
        if p.is_zero() {
            return Ok(Frac::constant(NV, Rat::ZERO));
        }
        // 係数の最大公約数（符号は中に残す）
        let content = p.t.values().fold(Rat::ZERO, |g, c| if g.is_zero() { if *c < Rat::ZERO { -c.clone() } else { c.clone() } } else { rat_gcd(&g, c) });
        let inner = p.scale(&(Rat::ONE / content.clone()));
        let (a, k) = split_square(&content).ok_or(Big)?;
        let mut out = Frac::constant(NV, a);
        if k != Nat::ONE {
            out = out.mul(&Frac::of(self.var(Gen::Root(MPoly::constant(NV, Rat::from(Int::from(k)))))?))?;
        }
        if let Some(c) = inner.as_constant() {
            // 1 か −1
            return if c > Rat::ZERO { Ok(out) } else { out.mul(&Frac::of(self.var(Gen::I)?)) };
        }
        if let Some(q) = square(&inner) {
            if self.positive(&q) {
                return out.mul(&Frac::of(q));
            }
            if self.positive(&q.neg()) {
                return out.mul(&Frac::of(q.neg()));
            }
        }
        // √(c²·q) = |c| √q（c は文字 1 つ。√(cos²t − cos⁴t) = |cos t| |sin t|）
        for k in 0..self.gens.len() {
            let least = inner.t.keys().map(|e| e[k]).min().unwrap_or(0);
            if least < 2 || matches!(self.gens[k], Gen::I) {
                continue;
            }
            let rest = MPoly { n: NV, t: inner.t.iter().map(|(e, c)| { let mut e = e.clone(); e[k] -= 2; (e, c.clone()) }).collect_tree().into() };
            let g = MPoly::var(NV, k);
            let size = if self.positive(&g) { Frac::of(g) } else { Frac::of(self.var(Gen::Root(g.mul(&g)?))?) };
            let rest = self.root_of(&rest)?;
            return out.mul(&size)?.mul(&rest);
        }
        // 1 − cos² は sin²
        for k in 0..self.gens.len() {
            let Gen::Cos(u) = self.gens[k].clone() else { continue };
            let c = MPoly::var(NV, k);
            if inner == MPoly::one(NV).sub(&c.mul(&c)?)? {
                let s = self.var(Gen::Sin(u))?;
                return out.mul(&Frac::of(self.var(Gen::Root(s.mul(&s)?))?));
            }
        }
        out.mul(&Frac::of(self.var(Gen::Root(inner))?))
    }

    /// 実数の文字のどの値でも正と、係数の符号と $\lvert\sin\rvert,\lvert\cos\rvert\le1$ だけで分かるか（$5+4\cos t$）
    fn positive(&self, p: &MPoly) -> bool {
        let mut sure = false;
        // 定数の項から、符号の決まらない sin・cos の項の大きさを引いた残り
        let mut spare = Rat::ZERO;
        let waves = |e: &[u32]| e.iter().enumerate().all(|(k, d)| *d == 0 || matches!(self.gens[k], Gen::Sin(_) | Gen::Cos(_)));
        for (e, c) in &p.t {
            if waves(e) {
                if e.iter().all(|d| *d == 0) {
                    spare = spare + c.clone();
                } else if *c < Rat::ZERO {
                    spare = spare + c.clone();
                } else if e.iter().any(|d| d % 2 == 1) {
                    spare = spare - c.clone();
                }
                continue;
            }
            if *c <= Rat::ZERO {
                return false;
            }
            let mut strict = true;
            for (k, d) in e.iter().enumerate().filter(|(_, d)| **d > 0) {
                match &self.gens[k] {
                    Gen::Cosh(_) | Gen::Exp(_) => {}
                    Gen::Root(r) if r.as_constant().is_some() || self.positive(r) => {}
                    Gen::Root(_) => strict = false,
                    Gen::I => return false,
                    _ if d % 2 == 0 => strict = false,
                    _ => return false,
                }
            }
            sure |= strict;
        }
        spare > Rat::ZERO || spare == Rat::ZERO && sure
    }

    fn term(&self, p: &MPoly) -> Term {
        use super::term::{add, call, mul, pow};
        add(p.t
            .iter()
            .map(|(e, c)| {
                let mut v = vec![Term::Num(c.clone())];
                for (k, d) in e.iter().enumerate().filter(|(_, d)| **d > 0) {
                    let g = match &self.gens[k] {
                        Gen::Plain(t) => t.clone(),
                        Gen::I => Term::Atom(Atom::I),
                        Gen::Sin(u) => call(Func::Sin, vec![u.clone()]),
                        Gen::Cos(u) => call(Func::Cos, vec![u.clone()]),
                        Gen::Sinh(u) => call(Func::Sinh, vec![u.clone()]),
                        Gen::Cosh(u) => call(Func::Cosh, vec![u.clone()]),
                        Gen::Exp(u) => pow(Term::Atom(Atom::E), u.clone()),
                        Gen::Root(r) => match square(r) {
                            Some(q) => call(Func::Abs, vec![self.term(&q)]),
                            None => pow(self.term(r), Term::rat(1, 2)),
                        },
                    };
                    v.push(pow(g, Term::int(i64::from(*d))));
                }
                mul(v)
            })
            .collect())
    }
}

/// 多項式の割り算 a / b が割り切れるなら、その商
fn divided(a: &MPoly, b: &MPoly) -> Option<MPoly> {
    let (lead, c) = b.t.last_key_value()?;
    let (mut rest, mut out) = (a.clone(), MPoly::zero(a.n));
    for _ in 0..400 {
        let Some((e, d)) = rest.t.last_key_value() else { return Some(out) };
        let e: Vec<u32> = e.iter().zip(lead).map(|(x, y)| x.checked_sub(*y)).collect::<Option<_>>()?;
        let q = MPoly { n: a.n, t: [(e, d.clone() / c.clone())].into() };
        rest = rest.sub(&q.mul(b).ok()?).ok()?;
        out = out.add(&q).ok()?;
    }
    None
}

/// 完全平方 p = q² なら q（いちばん大きい項の係数が正の側）
fn square(p: &MPoly) -> Option<MPoly> {
    let (e, c) = p.t.last_key_value()?;
    if e.iter().any(|d| d % 2 == 1) {
        return None;
    }
    let (a, k) = split_square(c)?;
    if k != Nat::ONE {
        return None;
    }
    let lead = MPoly { n: p.n, t: [(e.iter().map(|d| d / 2).collect::<crate::exact::terms::Exps>(), a)].into() };
    let twice = lead.scale(&Rat::from(2));
    let mut out = lead;
    for _ in 0..200 {
        let rest = p.sub(&out.mul(&out).ok()?).ok()?;
        let Some((e, c)) = rest.t.last_key_value() else { return Some(out) };
        let (l, k) = twice.t.last_key_value()?;
        let e: Vec<u32> = e.iter().zip(l).map(|(x, y)| x.checked_sub(*y)).collect::<Option<_>>()?;
        out = out.add(&MPoly { n: p.n, t: [(e, c.clone() / k.clone())].into() }).ok()?;
    }
    None
}

/// 仕事の量の上限（ここで使い切っても、ほかの計算の分は減らない）
const WORK: u64 = 400_000;

/// 式が恒等的に 0 と示せるか（文字は実数）
pub(crate) fn zero(t: &Term) -> bool {
    // 作るときに約分されて、もう 0 になっている式
    if t.is_zero() {
        return true;
    }
    let mut vars = Vec::new();
    super::solve::collect_syms(t, &mut vars);
    if vars.is_empty() || vars.len() > 8 {
        return false;
    }
    super::with_work_limit(WORK, || {
        let mut f = Field::new(t);
        let Ok(r) = f.conv(t) else { return false };
        // 複素数の式では、√(n/d) = √(nd)/√(d²) が言えない
        let mixed = f.gens.contains(&Gen::I) && f.gens.iter().any(|g| matches!(g, Gen::Root(r) if r.as_constant().is_none()));
        !mixed && r.num.is_zero() && !super::exhausted()
    })
    .0
}

/// 虚数単位の入った式か
fn imaginary(t: &Term) -> bool {
    match t {
        Term::Atom(Atom::I) => true,
        Term::Pow(b, e) => imaginary(b) || imaginary(e),
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) => v.iter().any(imaginary),
        _ => false,
    }
}

/// 根号の中が、正の式の完全平方になる根号 $\sqrt{1+\sinh^2x}$ を $\cosh x$ に開いた式。開く所が無ければ None
pub(crate) fn opened(t: &Term) -> Option<Term> {
    use super::term::{add, call, mul, pow};
    let all = |v: &[Term]| {
        let new: Vec<Option<Term>> = v.iter().map(opened).collect();
        new.iter().any(Option::is_some).then(|| new.into_iter().zip(v).map(|(n, o)| n.unwrap_or_else(|| o.clone())).collect::<Vec<_>>())
    };
    match t {
        Term::Pow(b, e) => {
            // |u|² は u²（積分・極限の文字は実数）
            if let (Term::Fn(Func::Abs, u), Term::Num(q)) = (&**b, &**e) {
                if super::num::as_int(&(q.clone() / Rat::from(2))).is_some() && u.len() == 1 && !imaginary(&u[0]) {
                    return Some(pow(u[0].clone(), (**e).clone()));
                }
            }
            if let Term::Num(q) = &**e {
                if super::num::as_int(&(q.clone() * Rat::from(2))).is_some() && super::num::as_int(q).is_none() && matches!(**b, Term::Add(_)) {
                    let mut f = Field::new(b);
                    let base = f.conv(b).ok()?;
                    let r = f.root(&base).ok()?;
                    let made = |p: &MPoly| p.t.keys().all(|e| e.iter().enumerate().all(|(k, d)| *d == 0 || !matches!(&f.gens[k], Gen::Root(r) if r.as_constant().is_none() && square(r).is_none())));
                    if made(&r.num) && made(&r.den) {
                        let whole = super::term::div(f.term(&r.num), f.term(&r.den));
                        return Some(pow(whole, Term::Num(q.clone() * Rat::from(2))));
                    }
                }
            }
            match (opened(b), opened(e)) {
                (None, None) => None,
                (x, y) => Some(pow(x.unwrap_or_else(|| (**b).clone()), y.unwrap_or_else(|| (**e).clone()))),
            }
        }
        Term::Add(v) => all(v).map(add),
        Term::Mul(v) => all(v).map(mul),
        Term::Fn(f, v) => all(v).map(|v| call(*f, v)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exact::term::{add, call, mul, neg, pow};

    fn s(n: &str) -> Term {
        Term::Sym(n.into())
    }

    fn root(t: Term) -> Term {
        pow(t, Term::rat(1, 2))
    }

    #[test]
    fn identities_with_radicals() {
        let u = || s("u");
        let sq = |t: Term| pow(t, Term::int(2));
        let (sh, ch) = (call(Func::Sinh, vec![u()]), call(Func::Cosh, vec![u()]));
        assert!(zero(&add(vec![root(add(vec![Term::one(), sq(sh.clone())])), neg(ch.clone())])));
        // √(cosh² − 1) は |sinh|
        assert!(!zero(&add(vec![root(add(vec![Term::int(-1), sq(ch)])), neg(sh)])));
        // √(x²) は x でない
        assert!(!zero(&add(vec![root(sq(u())), neg(u())])));
        // 1/√(1+u²) + u²/√(1+u²) = √(1+u²)（くくった形は、作るときに約分されてただの 0 になる）
        let r = add(vec![Term::one(), sq(u())]);
        let over = pow(r.clone(), Term::rat(-1, 2));
        assert!(zero(&add(vec![over.clone(), mul(vec![sq(u()), over]), neg(root(r.clone()))])));
        assert!(!zero(&add(vec![root(r), neg(Term::one())])));
        // √((5cos t + 4)² + 9 sin²t) = 5 + 4cos t。4 + 5cos t は負にもなる
        let c = call(Func::Cos, vec![u()]);
        let line = |a: i64, b: i64| add(vec![Term::int(a), mul(vec![Term::int(b), c.clone()])]);
        let far = add(vec![sq(line(4, 5)), mul(vec![Term::int(9), sq(call(Func::Sin, vec![u()]))])]);
        assert!(zero(&add(vec![root(far), neg(line(5, 4))])));
        assert!(!zero(&add(vec![root(sq(line(4, 5))), neg(line(4, 5))])));
        // √8 = 2√2
        assert!(zero(&add(vec![mul(vec![root(Term::int(8)), u()]), neg(mul(vec![Term::int(2), root(Term::int(2)), u()]))])));
    }

    #[test]
    fn perfect_squares_are_opened() {
        let x = || s("x");
        let t = root(add(vec![Term::one(), pow(call(Func::Sinh, vec![x()]), Term::int(2))]));
        assert_eq!(opened(&t), Some(call(Func::Cosh, vec![x()])));
        let t = root(add(vec![Term::one(), pow(x(), Term::int(2))]));
        assert_eq!(opened(&t), None);
    }
}
