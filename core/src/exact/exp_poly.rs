//! 指数関数の多項式としての 0 の判定: $\cos\theta$・$\sinh u$ などを全部 $e^{(\dots)}$ に直し、
//! $\sum c\,m\,e^{\ell}$（$c$ は有理数の複素数、$m$ は文字の単項式、$\ell$ は文字の 1 次結合）の形で係数を比べる。
//!
//! 文字が 2 つ以上ある恒等式 $(\cos\theta\sinh u\cos v+\sin\theta\cosh u\sin v)^2+\dots=\cosh^2u$ も、加法定理を選ばずに決まる。
//!
//! - **0 と言うのは、係数が全部 0 になったときだけ**（示せた 0）。ならなくても「0 でない」とは言わない
//!   （$e^{2\pi i/3}$ や根号のように、ほかの関係のある数を別の文字として扱うため）
//! - 割り算 $\frac1P$ は、最後に $P$ を掛けて払う。$\sqrt P$ は $(\sqrt P)^2=P$ だけを使う

use fieldnum::trees::CollectTree as _;
use std::collections::BTreeMap;

use super::num::Rat;
use super::term::{Atom, Term};
use crate::functions::Func;

/// 項の数の上限（大きくなる式は、調べずに帰る）
const TERMS: usize = 3000;

/// 複素数の有理数
#[derive(Clone, PartialEq)]
struct Q(Rat, Rat);

impl Q {
    fn int(v: i64) -> Q {
        Q(Rat::from(super::num::Int::from(v)), Rat::ZERO)
    }

    fn zero(&self) -> bool {
        self.0.is_zero() && self.1.is_zero()
    }

    fn add(&self, o: &Q) -> Q {
        Q(&self.0 + &o.0, &self.1 + &o.1)
    }

    fn mul(&self, o: &Q) -> Q {
        Q(&self.0 * &o.0 - &self.1 * &o.1, &self.0 * &o.1 + &self.1 * &o.0)
    }
}

/// 文字と、その整数の冪
type Mono = BTreeMap<String, i64>;
/// 指数: 単項式の文字 → 係数（実部・虚部の文）。係数の文は約分した分数なので、同じ指数は同じ文
type Expo = BTreeMap<Mono, (Rat, Rat)>;
type Poly = BTreeMap<(Vec<(Mono, String, String)>, Mono), Q>;

struct Work {
    /// 文字が全部、いつも実数の座標・媒介変数か（共役を、係数と指数の共役で計算してよいか）
    real: bool,
    /// 1/P・√P の名前と、中身
    inverse: BTreeMap<String, Poly>,
    root: BTreeMap<String, Poly>,
}

fn key(e: &Expo) -> Vec<(Mono, String, String)> {
    e.iter().filter(|(_, c)| !c.0.is_zero() || !c.1.is_zero()).map(|(m, c)| (m.clone(), c.0.to_string(), c.1.to_string())).collect()
}

fn constant(q: Q) -> Poly {
    let mut p = Poly::new();
    if !q.zero() {
        p.insert((Vec::new(), Mono::new()), q);
    }
    p
}

fn letter(name: String) -> Poly {
    Poly::from([((Vec::new(), Mono::from([(name, 1)])), Q::int(1))])
}

fn add(a: &Poly, b: &Poly) -> Poly {
    let mut out = a.clone();
    for (k, q) in b {
        let sum = out.get(k).map_or_else(|| q.clone(), |o| o.add(q));
        if sum.zero() {
            out.remove(k);
        } else {
            out.insert(k.clone(), sum);
        }
    }
    out
}

fn scale(a: &Poly, q: &Q) -> Poly {
    a.iter().map(|(k, c)| (k.clone(), c.mul(q))).filter(|(_, c)| !c.zero()).collect_tree()
}

fn read(t: &str) -> Option<Rat> {
    let (n, d) = t.split_once('/').unwrap_or((t, "1"));
    let (n, d): (super::num::Int, super::num::Int) = (n.trim().parse().ok()?, d.trim().parse().ok()?);
    Some(Rat::from(n) / Rat::from(d))
}

fn mul(a: &Poly, b: &Poly) -> Option<Poly> {
    if a.len() * b.len() > 40 * TERMS {
        return None;
    }
    let mut out = Poly::new();
    for ((ea, ma), qa) in a {
        for ((eb, mb), qb) in b {
            let mut e = Expo::new();
            for (m, re, im) in ea.iter().chain(eb) {
                let (re, im) = (read(re)?, read(im)?);
                let c = e.entry(m.clone()).or_insert((Rat::ZERO, Rat::ZERO));
                *c = (&c.0 + re, &c.1 + im);
            }
            let mut m = ma.clone();
            for (n, k) in mb {
                *m.entry(n.clone()).or_insert(0) += k;
            }
            m.retain(|_, k| *k != 0);
            let mut q = qa.mul(qb);
            quarter(&mut e, &mut q);
            let k = (key(&e), m);
            let sum = out.get(&k).map_or_else(|| q.clone(), |o| o.add(&q));
            if sum.zero() {
                out.remove(&k);
            } else {
                out.insert(k, sum);
            }
        }
    }
    (out.len() <= TERMS).then_some(out)
}

/// $e^{ik\pi/2}$ を $i^k$ に
fn quarter(e: &mut Expo, q: &mut Q) {
    let pi = Mono::from([("π".to_string(), 1)]);
    let Some((re, im)) = e.get(&pi).cloned() else { return };
    let twice = &im + &im;
    if !re.is_zero() || !twice.is_int() {
        return;
    }
    let four = Rat::from(super::num::Int::from(4));
    let k = &twice - Rat::from((&twice / &four).floor()) * &four;
    let turn = [Q::int(1), Q(Rat::ZERO, Rat::from(super::num::Int::from(1))), Q::int(-1), Q(Rat::ZERO, Rat::from(super::num::Int::from(-1)))];
    for (j, t) in turn.iter().enumerate() {
        if k == Rat::from(super::num::Int::from(j as i64)) {
            *q = q.mul(t);
        }
    }
    e.remove(&pi);
}

fn power(a: &Poly, n: u32) -> Option<Poly> {
    let mut out = constant(Q::int(1));
    for _ in 0..n {
        out = mul(&out, a)?;
    }
    Some(out)
}

/// $e^{p}$。指数の中に指数関数があれば None
fn exponential(p: &Poly) -> Option<Poly> {
    let mut e = Expo::new();
    for ((inner, m), q) in p {
        if !inner.is_empty() {
            return None;
        }
        e.insert(m.clone(), (q.0.clone(), q.1.clone()));
    }
    let mut q = Q::int(1);
    quarter(&mut e, &mut q);
    Some(Poly::from([((key(&e), Mono::new()), q)]))
}

fn name(p: &Poly) -> String {
    let text = p.iter().map(|((e, m), q)| format!("{e:?}{m:?}{}|{}", q.0, q.1)).collect::<Vec<_>>().join("+");
    if text.len() <= 512 {
        return text;
    }
    // 名前の中の名前は、引用符の印が 1 段ごとに倍に延びる（√ を 30 段重ねると何 GB にもなる）。長いものは指紋で見分ける
    format!("#{:016x}{:016x}", crate::timing::fingerprint(&[&text]), crate::timing::fingerprint(&[&"2", &text]))
}

impl Work {
    /// 実の文字の式の共役（1/P・√P の入った式はしない）
    fn conjugate(&self, p: &Poly) -> Option<Poly> {
        if !self.real {
            return None;
        }
        p.iter()
            .map(|((e, m), q)| {
                if m.keys().any(|n| self.inverse.contains_key(n) || self.root.contains_key(n)) {
                    return None;
                }
                let e: Option<Vec<_>> = e.iter().map(|(m, re, im)| Some((m.clone(), re.clone(), (-read(im)?).to_string()))).collect();
                Some(((e?, m.clone()), Q(q.0.clone(), -q.1.clone())))
            })
            .collect()
    }

    /// $(\sqrt P)^2$ を P にした式（外側の √ の名前が、同じ式なら同じになるように、その場で払う）
    fn settled(&self, mut p: Poly) -> Option<Poly> {
        for (n, inner) in &self.root {
            if p.keys().any(|k| k.1.get(n).is_some_and(|k| *k > 1)) && p.keys().all(|k| k.1.get(n).is_none_or(|k| *k >= 0)) {
                p = self.cleared(&p, n, inner, false)?;
            }
        }
        Some(p)
    }

    /// √P（P が 0・1 なら、その数）
    fn root_of(&mut self, p: &Poly) -> Option<Poly> {
        if p.is_empty() {
            return Some(Poly::new());
        }
        if p.len() == 1 && p.values().next() == Some(&Q::int(1)) && p.keys().next().is_some_and(|k| k.0.is_empty() && k.1.is_empty()) {
            return Some(constant(Q::int(1)));
        }
        let n = format!("√({})", name(p));
        self.root.insert(n.clone(), p.clone());
        Some(letter(n))
    }

    fn inverse_of(&mut self, p: &Poly) -> Option<Poly> {
        // 項が 1 つなら、冪の符号を変えるだけ
        if let [((e, m), q)] = p.iter().collect::<Vec<_>>()[..] {
            let size = &q.0 * &q.0 + &q.1 * &q.1;
            let inv = Q(&q.0 / &size, -(&q.1 / &size));
            let e: Option<Vec<_>> = e.iter().map(|(m, a, b)| Some((m.clone(), (-read(a)?).to_string(), (-read(b)?).to_string()))).collect();
            return Some(Poly::from([((e?, m.iter().map(|(n, k)| (n.clone(), -k)).collect_tree()), inv)]));
        }
        if p.is_empty() {
            return None;
        }
        let n = format!("1/({})", name(p));
        self.inverse.insert(n.clone(), p.clone());
        Some(letter(n))
    }

    fn all(&mut self, t: &Term) -> Option<Poly> {
        let i = || constant(Q(Rat::ZERO, Rat::from(super::num::Int::from(1))));
        Some(match t {
            Term::Num(q) => constant(Q(q.clone(), Rat::ZERO)),
            Term::Atom(Atom::I) => i(),
            Term::Atom(Atom::Pi) => letter("π".into()),
            Term::Atom(Atom::E) => exponential(&constant(Q::int(1)))?,
            Term::Sym(s) => letter(s.clone()),
            Term::Add(v) => {
                let mut out = Poly::new();
                for t in v {
                    out = add(&out, &self.all(t)?);
                }
                out
            }
            Term::Mul(v) => {
                let mut out = constant(Q::int(1));
                for t in v {
                    out = mul(&out, &self.all(t)?)?;
                }
                self.settled(out)?
            }
            Term::Pow(a, b) => {
                if matches!(**a, Term::Atom(Atom::E)) {
                    let b = self.all(b)?;
                    return exponential(&b);
                }
                let q = b.as_rat()?;
                let base = self.all(a)?;
                let whole = |q: &Rat| q.is_int().then(|| q.to_string().parse::<i64>().ok()).flatten().filter(|n| n.abs() <= 24);
                if let Some(n) = whole(q) {
                    let p = self.settled(power(&base, n.unsigned_abs() as u32)?)?;
                    return if n < 0 { self.inverse_of(&p) } else { Some(p) };
                }
                // 半分の冪だけ: P^{n/2} = P^{(n−1)/2} √P
                let n = whole(&(q + q))?;
                let root = self.root_of(&base)?;
                let rest = power(&base, ((n - 1) / 2).unsigned_abs() as u32)?;
                let rest = if n < 0 { let p = power(&base, ((1 - n) / 2) as u32)?; self.inverse_of(&p)? } else { rest };
                mul(&rest, &root)?
            }
            Term::Fn(f, v) => {
                let [a] = v.as_slice() else { return None };
                if matches!(f, Func::Re | Func::Im | Func::Conj | Func::Abs) {
                    let p = self.all(a)?;
                    let c = self.conjugate(&p)?;
                    let half = |q: Q| scale(&constant(q), &Q(Rat::from(super::num::Int::from(1)) / Rat::from(super::num::Int::from(2)), Rat::ZERO));
                    return match f {
                        Func::Conj => Some(c),
                        Func::Re => mul(&add(&p, &c), &half(Q::int(1))),
                        Func::Im => mul(&add(&p, &scale(&c, &Q::int(-1))), &half(Q(Rat::ZERO, Rat::from(super::num::Int::from(-1))))),
                        // |p| = √(p p̄)
                        _ => {
                            let q = mul(&p, &c)?;
                            self.root_of(&q)
                        }
                    };
                }
                if *f == Func::Sqrt {
                    return self.all(&Term::Pow(Box::new(a.clone()), Box::new(Term::rat(1, 2))));
                }
                let circular = matches!(f, Func::Sin | Func::Cos | Func::Tan | Func::Sec | Func::Csc | Func::Cot);
                if !circular && !matches!(f, Func::Exp | Func::Sinh | Func::Cosh | Func::Tanh) {
                    return None;
                }
                let a = self.all(a)?;
                if *f == Func::Exp {
                    return exponential(&a);
                }
                let a = if circular { mul(&a, &i())? } else { a };
                let (p, m) = (exponential(&a)?, exponential(&scale(&a, &Q::int(-1)))?);
                let half = |q: Q| scale(&constant(q), &Q(Rat::from(super::num::Int::from(1)) / Rat::from(super::num::Int::from(2)), Rat::ZERO));
                let even = mul(&add(&p, &m), &half(Q::int(1)))?;
                let odd = mul(&add(&p, &scale(&m, &Q::int(-1))), &half(if circular { Q(Rat::ZERO, Rat::from(super::num::Int::from(-1))) } else { Q::int(1) }))?;
                match f {
                    Func::Sin | Func::Sinh => odd,
                    Func::Cos | Func::Cosh => even,
                    Func::Tan | Func::Tanh => mul(&odd, &self.inverse_of(&even)?)?,
                    Func::Cot => mul(&even, &self.inverse_of(&odd)?)?,
                    Func::Sec => self.inverse_of(&even)?,
                    _ => self.inverse_of(&odd)?,
                }
            }
            _ => return None,
        })
    }

    /// 名前 `n` の付いた冪を、`lift` の決まりで払う
    fn cleared(&self, p: &Poly, n: &str, inner: &Poly, inverse: bool) -> Option<Poly> {
        let top = p.keys().filter_map(|k| k.1.get(n)).copied().max().unwrap_or(0);
        let low = p.keys().map(|k| k.1.get(n).copied().unwrap_or(0)).min().unwrap_or(0);
        let mut out = Poly::new();
        for ((e, m), q) in p {
            let mut m = m.clone();
            let k = m.remove(n).unwrap_or(0);
            let one = |m: Mono| Poly::from([((e.clone(), m), q.clone())]);
            let t = if inverse {
                // 全体に P^top を掛ける
                mul(&one(m), &power(inner, u32::try_from(top.max(0) - k).ok()?)?)?
            } else {
                // 全体に (√P)^{−low} を掛けて、(√P)² = P
                let k = k - low.min(0);
                if k % 2 == 1 {
                    m.insert(n.to_string(), 1);
                }
                mul(&one(m), &power(inner, u32::try_from(k / 2).ok()?)?)?
            };
            out = add(&out, &t);
        }
        Some(out)
    }
}

/// 項の数（大きすぎる式を先に外す）
fn size(t: &Term) -> usize {
    1 + match t {
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) => v.iter().map(size).sum(),
        Term::Pow(a, b) => size(a) + size(b),
        _ => 0,
    }
}

fn exponentials(t: &Term) -> bool {
    match t {
        Term::Add(v) | Term::Mul(v) => v.iter().any(exponentials),
        Term::Pow(a, b) => matches!(**a, Term::Atom(Atom::E)) || exponentials(a) || exponentials(b),
        Term::Fn(f, v) => matches!(f, Func::Exp | Func::Sin | Func::Cos | Func::Tan | Func::Sec | Func::Csc | Func::Cot | Func::Sinh | Func::Cosh | Func::Tanh) || v.iter().any(exponentials),
        _ => false,
    }
}

/// 文字が実数なら、いつも正と示せるか（$\cosh u$・$e^{u}+2$ のように、正の係数の $e^{(実数)}$ の和）
pub(crate) fn positive(t: &Term) -> bool {
    if size(t) > 20_000 {
        return false;
    }
    let mut w = Work { real: true, inverse: BTreeMap::new(), root: BTreeMap::new() };
    let Some(p) = w.all(t) else { return false };
    let zero = |t: &str| t == "0";
    !p.is_empty() && p.iter().all(|((e, m), q)| q.1.is_zero() && q.0 > Rat::ZERO && m.values().all(|k| k % 2 == 0) && m.keys().all(|n| !n.contains('/') && !n.contains('√')) && e.iter().all(|x| zero(&x.2)))
        && p.iter().any(|((_, m), _)| m.is_empty())
}

/// 実数の文字 `u` の式 P が $Q(u)^2$ で、Q がいつも正なら、その Q（$\cosh^2u\to\cosh u$・$\frac{(1+u^2)^2}4\to\frac{1+u^2}2$）。
/// $e^{ru}$ だけの和か、u の多項式のとき
pub(crate) fn positive_root(t: &Term, u: &str) -> Option<Term> {
    use super::term::{add as sum, mul as times, pow};
    if size(t) > 20_000 {
        return None;
    }
    let mut w = Work { real: true, inverse: BTreeMap::new(), root: BTreeMap::new() };
    let p = w.all(t)?;
    let own = Mono::from([(u.to_string(), 1)]);
    // 指数（e^{ru} の r か、u の次数）→ 係数
    let mut powers: BTreeMap<Rat, Rat> = BTreeMap::new();
    let mut plain = None;
    for ((e, m), q) in &p {
        if !q.1.is_zero() {
            return None;
        }
        let (k, kind) = match (&e[..], m.len()) {
            ([], 0) => (Rat::ZERO, None),
            ([], 1) => (Rat::from(super::num::Int::from(*m.get(u).filter(|k| **k > 0)?)), Some(true)),
            ([(m, re, im)], 0) if *m == own && im == "0" => (read(re)?, Some(false)),
            _ => return None,
        };
        if kind.is_some() && plain.is_some() && kind != plain {
            return None;
        }
        plain = kind.or(plain);
        powers.insert(k, q.0.clone());
    }
    let (low, high) = (powers.keys().next()?.clone(), powers.keys().next_back()?.clone());
    // 指数の間隔でそろえた多項式
    let step = powers.keys().zip(powers.keys().skip(1)).map(|(a, b)| b - a).min().unwrap_or(Rat::ONE);
    let place = |k: &Rat| -> Option<usize> { Some((k - &low) / &step).filter(|q| q.is_int()).and_then(|q| q.to_string().parse().ok()).filter(|n| *n <= 64) };
    let n = place(&high)?;
    let mut c = vec![Rat::ZERO; n + 1];
    for (k, q) in &powers {
        c[place(k)?] = q.clone();
    }
    if n % 2 == 1 {
        return None;
    }
    // 上の次数から順に、平方根の係数
    let half = n / 2;
    let square = |q: &Rat| -> Option<Rat> {
        let f = q.to_string();
        let (a, b) = f.split_once('/').unwrap_or((&f, "1"));
        let root = |t: &str| -> Option<i64> {
            let v: i64 = t.parse().ok().filter(|v: &i64| *v > 0)?;
            let r = (v as f64).sqrt().round() as i64;
            (r * r == v).then_some(r)
        };
        Some(Rat::from(super::num::Int::from(root(a)?)) / Rat::from(super::num::Int::from(root(b)?)))
    };
    let mut r = vec![Rat::ZERO; half + 1];
    r[half] = square(&c[n])?;
    for k in (0..half).rev() {
        let mut rest = c[half + k].clone();
        for j in k + 1..half {
            rest = rest - &r[j] * &r[half + k - j];
        }
        r[k] = rest / (&r[half] + &r[half]);
    }
    for (m, want) in c.iter().enumerate() {
        let got = (0..=half.min(m)).filter(|j| m - j <= half).fold(Rat::ZERO, |t, j| t + &r[j] * &r[m - j]);
        if got != *want {
            return None;
        }
    }
    let two = Rat::from(super::num::Int::from(2));
    let out = sum(
        r.into_iter()
            .enumerate()
            .filter(|(_, c)| !c.is_zero())
            .map(|(k, c)| {
                let e = Term::Num(&low / &two + &step * Rat::from(super::num::Int::from(k as i64)));
                let x = Term::Sym(u.into());
                times(vec![Term::Num(c), if plain == Some(true) { pow(x, e) } else { pow(Term::Atom(Atom::E), times(vec![e, x])) }])
            })
            .collect(),
    );
    positive(&out).then_some(out)
}

/// 指数関数・三角関数・双曲線関数の式が、恒等的に 0 と示せるか
pub(crate) fn zero(t: &Term) -> bool {
    if t.is_zero() {
        return true;
    }
    if size(t) > 20_000 || !exponentials(t) {
        return false;
    }
    let mut names = Vec::new();
    super::solve::collect_syms(t, &mut names);
    let real = names.iter().all(|n| matches!(n.as_str(), "u" | "v" | "x" | "y" | "t" | "r" | "theta" | "phi"));
    let mut w = Work { real, inverse: BTreeMap::new(), root: BTreeMap::new() };
    let Some(mut p) = w.all(t) else { return false };
    // 1/P の中にも √ があることがあるので、割り算から先に払い、√ は後で
    for _ in 0..4 {
        for (list, inverse) in [(&w.inverse, true), (&w.root, false)] {
            for (n, inner) in list {
                if p.keys().any(|k| k.1.get(n).is_some_and(|k| inverse || *k != 1 && *k != 0)) {
                    match w.cleared(&p, n, inner, inverse) {
                        Some(q) => p = q,
                        None => return false,
                    }
                }
            }
        }
    }
    p.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is(text: &str) -> bool {
        zero(&crate::exact::vanish::term(text, &Default::default()).unwrap().0)
    }

    #[test]
    fn roots_of_squares() {
        let root = |t: &str| positive_root(&crate::exact::vanish::term(t, &Default::default()).unwrap().0, "u");
        for (t, q) in [("cosh(u)^2", "cosh(u)"), ("(1+u^2)^2/4", "(1+u^2)/2"), ("(cos(1/2)cosh(u))^2+(sin(1/2)cosh(u))^2", "cosh(u)"), ("4", "2")] {
            let gap = super::super::term::sub(root(t).unwrap(), crate::exact::vanish::term(q, &Default::default()).unwrap().0);
            assert!(gap.is_zero() || zero(&gap) || crate::exact::vanish::vanishes(&crate::exact::commands::expand(&gap)), "{t}: {gap:?}");
        }
        // 符号の変わるもの・平方でないもの
        assert!(["sinh(u)^2", "u^2", "1+u^2", "cosh(u)", "2"].iter().all(|t| root(t).is_none()));
    }

    #[test]
    fn signs() {
        let is = |t: &str| positive(&crate::exact::vanish::term(t, &Default::default()).unwrap().0);
        assert!(["cosh(u)", "3", "e^u+2", "1+u^2+v^2", "(1+u^2)/2"].iter().all(|t| is(t)));
        assert!(!["sinh(u)", "cos(u)", "u", "u^2", "1-u^2", "-3", "0"].iter().any(|t| is(t)));
    }

    #[test]
    fn identities_in_several_letters() {
        for t in [
            "cosh(u)^2-sinh(u)^2-1",
            "(cos(theta) sinh(u) cos(v)+sin(theta) cosh(u) sin(v))^2+(cos(theta) sinh(u) sin(v)-sin(theta) cosh(u) cos(v))^2+cos(theta)^2-cosh(u)^2",
            "sin(u+v)-sin(u)cos(v)-cos(u)sin(v)",
            "tan(u)^2+1-1/cos(u)^2",
            "cos(1/2)^2+sin(1/2)^2-1",
            "sqrt(cos(u)^2+sin(u)^2)-1",
            "sin(u+pi/2)-cos(u)",
            "e^(u+v)-e^u e^v",
            "sqrt(abs(e^(i theta))^2+abs(2i e^(i theta))^2+1)-sqrt(6)",
            "sqrt((sqrt(3)cos(theta))^2+3sin(theta)^2)-sqrt(3)",
            "Re(e^(i theta))^2+Re(i e^(i theta))^2-1",
        ] {
            assert!(is(t), "{t}");
        }
        for t in ["cosh(u)^2-sinh(u)^2-2", "sin(u+v)-sin(u)cos(v)+cos(u)sin(v)", "tan(u)^2-1/cos(u)^2", "sqrt(cos(u)^2+2sin(u)^2)-1", "sin(u+pi/3)-cos(u)", "u-v"] {
            assert!(!is(t), "{t}");
        }
    }
}
