//! 接続・曲率の成分の整理: 座標とスライダーの有理式に $\sin$・$\cos$・$\sinh$・$\cosh$・$e^x$ の入った式を、約分した分数にする。
//!
//! 曲率は、同じ分母の項をたくさん足して打ち消し合う。形を探して短くする道（[`crate::exact::simplify`]）では遅く、残りも出るので、
//! 式を**多項式の分数**に直して、最大公約数で約す。
//!
//! - 文字（座標・スライダー・決まっていない関数の印）と、角 $u$ ごとの $S=\sin u$・$C=\cos u$ を、別々の文字と見る。$\sin nu$・$\cos nu$ は $S,C$ の多項式に
//! - $S^2+C^2=1$（双曲線関数は $C^2-S^2=1$）で、$S^2$ か $C^2$ を消す。どちらを消すかで約せる形が違うので、見せる式は両方を試して短いほうにする（[`shown`]）
//! - 直せない部分（根号・$\ln$ など）は、そのままの 1 文字として扱う。大きくなりすぎたら None（呼ぶ側は今までの道で整理する）

use fieldnum::trees::CollectTree as _;
use std::collections::BTreeMap;

use crate::exact::num::{self, Int, Rat};
use crate::exact::solve::contains;
use crate::exact::term::{add, call, mul, pow, split_coeff, Atom, Term};
use crate::functions::Func;

/// 項の数・次数の上限（超えたら、この道では整理しない）
const TERMS: usize = 4000;
const HIGH: i64 = 60;

/// 多項式: 指数の並び → 係数（0 の項は無い）
type Key = Vec<u16>;
#[derive(Clone, PartialEq, Debug, Default)]
struct Poly(BTreeMap<Key, Rat>);

#[derive(Clone, Debug)]
struct Frac {
    top: Poly,
    under: Poly,
}

/// 文字 1 つ
#[derive(Clone, PartialEq, Debug)]
enum Letter {
    /// 文字・直せない部分
    Plain(Term),
    Sin(Term),
    Cos(Term),
    Sinh(Term),
    Cosh(Term),
    /// $e^u$
    Exp(Term),
}

impl Poly {
    fn number(n: usize, q: Rat) -> Poly {
        let mut m = BTreeMap::new();
        if !q.is_zero() {
            m.insert(vec![0; n], q);
        }
        Poly(m)
    }

    fn letter(n: usize, k: usize) -> Poly {
        let mut e = vec![0; n];
        e[k] = 1;
        Poly([(e, Rat::ONE)].into())
    }

    fn is_zero(&self) -> bool {
        self.0.is_empty()
    }

    fn put(&mut self, k: Key, q: Rat) {
        let now = self.0.entry(k.clone()).or_insert(Rat::ZERO);
        *now = &*now + q;
        if now.is_zero() {
            self.0.remove(&k);
        }
    }

    fn plus(&self, o: &Poly) -> Poly {
        let mut out = self.clone();
        o.0.iter().for_each(|(k, q)| out.put(k.clone(), q.clone()));
        out
    }

    fn scaled(&self, q: &Rat) -> Poly {
        if q.is_zero() { Poly::default() } else { Poly(self.0.iter().map(|(k, c)| (k.clone(), c * q)).collect_tree()) }
    }

    fn minus(&self, o: &Poly) -> Poly {
        self.plus(&o.scaled(&-Rat::ONE))
    }

    fn times(&self, o: &Poly) -> Option<Poly> {
        if self.0.len() * o.0.len() > 40 * TERMS {
            return None;
        }
        let mut out = Poly::default();
        for (a, p) in &self.0 {
            for (b, q) in &o.0 {
                out.put(a.iter().zip(b).map(|(x, y)| x + y).collect(), p * q);
            }
        }
        (out.0.len() <= TERMS).then_some(out)
    }

    fn power(&self, k: u32) -> Option<Poly> {
        let n = self.0.keys().next().map_or(0, Vec::len);
        (0..k).try_fold(Poly::number(n, Rat::ONE), |a, _| a.times(self))
    }

    fn degree(&self, v: usize) -> u16 {
        self.0.keys().map(|k| k[v]).max().unwrap_or(0)
    }

    /// 文字 `v` の多項式と見た係数（低い次数から）
    fn columns(&self, v: usize) -> Vec<Poly> {
        let mut out = vec![Poly::default(); usize::from(self.degree(v)) + 1];
        for (k, q) in &self.0 {
            let mut e = k.clone();
            e[v] = 0;
            out[usize::from(k[v])].put(e, q.clone());
        }
        out
    }

    fn raised(&self, v: usize, by: u16) -> Poly {
        Poly(self.0.iter().map(|(k, q)| {
            let mut e = k.clone();
            e[v] += by;
            (e, q.clone())
        }).collect_tree())
    }

    /// 割り切れる割り算
    fn over(&self, o: &Poly) -> Option<Poly> {
        let (lead, c) = o.0.last_key_value()?;
        let (mut rest, mut out) = (self.clone(), Poly::default());
        while let Some((k, q)) = rest.0.last_key_value() {
            let e: Key = k.iter().zip(lead).map(|(a, b)| a.checked_sub(*b)).collect::<Option<_>>()?;
            let part = Poly([(e, q / c)].into());
            rest = rest.minus(&part.times(o)?);
            out = out.plus(&part);
            if out.0.len() > TERMS {
                return None;
            }
        }
        Some(out)
    }

    /// いちばん後ろの文字（出てくるもの）
    fn last_letter(&self) -> Option<usize> {
        let n = self.0.keys().next()?.len();
        (0..n).rev().find(|v| self.degree(*v) > 0)
    }

    /// 係数を互いに素な整数に（先頭は正）
    fn primitive(&self) -> Poly {
        let Some((_, lead)) = self.0.last_key_value() else { return self.clone() };
        let (mut top, mut under) = (Int::ZERO, Int::ONE);
        for q in self.0.values() {
            top = num::gcd(&top, q.numerator());
            under = num::lcm(&under, &Int::from(q.denominator().clone()));
        }
        let mut c = Rat::from(under) / Rat::from(top);
        if *lead < Rat::ZERO {
            c = -c;
        }
        self.scaled(&c)
    }
}

/// 最大公約数（数の倍を除く）
fn common(a: &Poly, b: &Poly, depth: usize) -> Option<Poly> {
    if a.is_zero() || b.is_zero() {
        return Some(if a.is_zero() { b.primitive() } else { a.primitive() });
    }
    let n = a.0.keys().next()?.len();
    let v = match (a.last_letter(), b.last_letter()) {
        (None, _) | (_, None) => return Some(Poly::number(n, Rat::ONE)),
        (Some(p), Some(q)) => p.max(q),
    };
    if depth > 40 {
        return None;
    }
    let content = |p: &Poly| -> Option<Poly> { p.columns(v).iter().filter(|c| !c.is_zero()).try_fold(Poly::default(), |g, c| common(&g, c, depth + 1)) };
    let (ca, cb) = (content(a)?, content(b)?);
    let c = common(&ca, &cb, depth + 1)?;
    let (mut p, mut q) = (a.over(&ca)?, b.over(&cb)?);
    if p.degree(v) < q.degree(v) {
        std::mem::swap(&mut p, &mut q);
    }
    // 擬似の割り算の余りを、係数の共通因数で割りながら
    while !q.is_zero() {
        if q.degree(v) == 0 {
            return Some(c.primitive());
        }
        let lead = q.columns(v).pop()?;
        let mut r = p;
        while !r.is_zero() && r.degree(v) >= q.degree(v) {
            let top = r.columns(v).pop()?;
            let by = r.degree(v) - q.degree(v);
            r = r.times(&lead)?.minus(&q.times(&top)?.raised(v, by));
        }
        p = q;
        q = if r.is_zero() { r } else { r.over(&content(&r)?)?.primitive() };
    }
    c.times(&p.over(&content(&p)?)?).map(|g| g.primitive())
}

/// 同じ因子ごとに分ける $p=c\prod p_i^i$（数の係数と、因子と重なり）
fn squarefree(p: &Poly) -> Option<(Rat, Vec<(Poly, u32)>)> {
    let mut out: Vec<(Poly, u32)> = Vec::new();
    let mut rest = p.primitive();
    let c = p.0.last_key_value()?.1 / rest.0.last_key_value()?.1;
    let mut left = rest.clone();
    while let Some(v) = left.last_letter() {
        // v の無い因子は後で
        let content = left.columns(v).iter().filter(|c| !c.is_zero()).try_fold(Poly::default(), |g, c| common(&g, c, 0))?;
        let mut a = left.over(&content)?.primitive();
        let slope = |p: &Poly| Poly(p.0.iter().filter(|(k, _)| k[v] > 0).map(|(k, q)| {
            let mut e = k.clone();
            e[v] -= 1;
            (e, q * Rat::from(Int::from(k[v])))
        }).collect_tree());
        let mut times = 1;
        let mut g = common(&a, &slope(&a), 0)?;
        let mut w = a.over(&g)?.primitive();
        while w.last_letter().is_some() {
            let y = common(&w, &g, 0)?;
            let own = w.over(&y)?.primitive();
            if own.last_letter().is_some() {
                out.push((own, times));
            }
            g = g.over(&y)?;
            w = y;
            times += 1;
            if times > 200 {
                return None;
            }
        }
        a = content;
        left = a.primitive();
    }
    rest = out.iter().try_fold(Poly::number(p.0.keys().next()?.len(), Rat::ONE), |a, (q, k)| a.times(&q.power(*k)?))?;
    // 数の倍まで元と同じか
    let c = if rest.primitive() == p.primitive() { p.0.last_key_value()?.1 / rest.0.last_key_value()?.1 } else { c };
    (rest.scaled(&c) == *p).then_some((c, out))
}

struct Maker {
    letters: Vec<Letter>,
    /// 角の並び: 単位の角と、双曲線関数か
    angles: Vec<(Term, bool)>,
    /// e の指数の単位
    exps: Vec<Term>,
}

/// 角 `t` を、整数倍 × 単位に
fn multiple(t: &Term, unit: &Term) -> Option<i64> {
    let ((a, p), (b, q)) = (split_coeff(t), split_coeff(unit));
    if p != q {
        return None;
    }
    let k = num::as_int(&(a / b))?;
    i64::try_from(k).ok().filter(|k| k.abs() <= HIGH)
}

/// 単位の並びに角を足す（同じ形なら、両方が整数倍になる単位に）
fn unite(units: &mut Vec<Term>, t: &Term) {
    let (a, p) = split_coeff(t);
    for u in units.iter_mut() {
        let (b, q) = split_coeff(u);
        if p == q {
            // gcd(a, b)
            let d = Rat::from(num::lcm(&Int::from(a.denominator().clone()), &Int::from(b.denominator().clone())));
            let whole = |x: &Rat| num::as_int(&(x * &d)).unwrap_or(Int::ONE);
            let g = Rat::from(num::gcd(&whole(&a), &whole(&b))) / d;
            *u = mul(vec![Term::Num(g), p]);
            return;
        }
    }
    let a = if a < Rat::ZERO { -a } else { a };
    units.push(mul(vec![Term::Num(a), p]));
}

fn round(f: Func) -> Option<bool> {
    match f {
        Func::Sin | Func::Cos | Func::Tan | Func::Cot | Func::Sec | Func::Csc => Some(false),
        Func::Sinh | Func::Cosh | Func::Tanh => Some(true),
        _ => None,
    }
}

impl Maker {
    fn new(t: &Term) -> Maker {
        fn walk(t: &Term, round_angles: &mut Vec<Term>, wide: &mut Vec<Term>, exps: &mut Vec<Term>, plain: &mut Vec<Term>) {
            match t {
                Term::Add(v) | Term::Mul(v) => v.iter().for_each(|x| walk(x, round_angles, wide, exps, plain)),
                Term::Num(_) => {}
                Term::Pow(b, e) if e.as_rat().and_then(num::as_int).is_some() => walk(b, round_angles, wide, exps, plain),
                Term::Pow(b, e) if matches!(&**b, Term::Atom(Atom::E)) => match &**e {
                    Term::Add(v) => v.iter().for_each(|x| unite(exps, x)),
                    e => unite(exps, e),
                },
                Term::Fn(f, a) if round(*f).is_some() && a.len() == 1 => unite(if round(*f) == Some(true) { wide } else { round_angles }, &a[0]),
                t => {
                    if !plain.contains(t) {
                        plain.push(t.clone());
                    }
                }
            }
        }
        let (mut a, mut w, mut e, mut p) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        walk(t, &mut a, &mut w, &mut e, &mut p);
        let mut letters: Vec<Letter> = p.into_iter().map(Letter::Plain).collect();
        letters.extend(e.iter().cloned().map(Letter::Exp));
        let angles: Vec<(Term, bool)> = a.into_iter().map(|t| (t, false)).chain(w.into_iter().map(|t| (t, true))).collect();
        for (u, wide) in &angles {
            letters.push(if *wide { Letter::Sinh(u.clone()) } else { Letter::Sin(u.clone()) });
            letters.push(if *wide { Letter::Cosh(u.clone()) } else { Letter::Cos(u.clone()) });
        }
        Maker { letters, angles, exps: e }
    }

    fn at(&self, l: &Letter) -> Option<usize> {
        self.letters.iter().position(|x| x == l)
    }

    fn number(&self, q: Rat) -> Frac {
        let n = self.letters.len();
        Frac { top: Poly::number(n, q), under: Poly::number(n, Rat::ONE) }
    }

    fn whole(&self, p: Poly) -> Frac {
        Frac { top: p, under: Poly::number(self.letters.len(), Rat::ONE) }
    }

    /// $(\sin ku,\cos ku)$ を $S,C$ で
    fn angle(&self, t: &Term, wide: bool) -> Option<(Poly, Poly)> {
        let (u, k) = self.angles.iter().filter(|a| a.1 == wide).find_map(|(u, _)| Some((u.clone(), multiple(t, u)?)))?;
        let n = self.letters.len();
        let (s, c) = if wide { (Letter::Sinh(u.clone()), Letter::Cosh(u)) } else { (Letter::Sin(u.clone()), Letter::Cos(u)) };
        let (s, c) = (Poly::letter(n, self.at(&s)?), Poly::letter(n, self.at(&c)?));
        // (cos, sin) を k 回足す
        let sign = if wide { Rat::ONE } else { -Rat::ONE };
        let (mut p, mut q) = (Poly::number(n, Rat::ONE), Poly::default());
        for _ in 0..k.unsigned_abs() {
            let next = p.times(&c)?.plus(&q.times(&s)?.scaled(&sign));
            q = q.times(&c)?.plus(&p.times(&s)?);
            p = next;
        }
        Some((if k < 0 { q.scaled(&-Rat::ONE) } else { q }, p))
    }

    fn made(&self, t: &Term) -> Option<Frac> {
        let n = self.letters.len();
        Some(match t {
            Term::Num(q) => self.number(q.clone()),
            Term::Add(v) => {
                let parts = v.iter().map(|x| self.made(x)).collect::<Option<Vec<_>>>()?;
                let mut out = self.number(Rat::ZERO);
                for p in parts {
                    // 同じ分母はそのまま、違えば最小公倍に
                    if p.under == out.under {
                        out.top = out.top.plus(&p.top);
                        continue;
                    }
                    let g = common(&out.under, &p.under, 0)?;
                    let (a, b) = (out.under.over(&g)?, p.under.over(&g)?);
                    out = Frac { top: out.top.times(&b)?.plus(&p.top.times(&a)?), under: out.under.times(&b)? };
                }
                out
            }
            Term::Mul(v) => v.iter().try_fold(self.number(Rat::ONE), |a, x| {
                let b = self.made(x)?;
                Some(Frac { top: a.top.times(&b.top)?, under: a.under.times(&b.under)? })
            })?,
            Term::Pow(b, e) if e.as_rat().and_then(num::as_int).is_some() => {
                let k = i64::try_from(num::as_int(e.as_rat()?)?).ok().filter(|k| k.abs() <= HIGH)?;
                let f = self.made(b)?;
                let f = if k < 0 { Frac { top: f.under, under: f.top } } else { f };
                if f.under.is_zero() {
                    return None;
                }
                let k = k.unsigned_abs() as u32;
                Frac { top: f.top.power(k)?, under: f.under.power(k)? }
            }
            Term::Pow(b, e) if matches!(&**b, Term::Atom(Atom::E)) => {
                let items = if let Term::Add(v) = &**e { v.clone() } else { vec![(**e).clone()] };
                items.iter().try_fold(self.number(Rat::ONE), |a, x| {
                    let (u, k) = self.exps.iter().find_map(|u| Some((u.clone(), multiple(x, u)?)))?;
                    let p = Poly::letter(n, self.at(&Letter::Exp(u))?).power(k.unsigned_abs() as u32)?;
                    Some(if k < 0 { Frac { top: a.top, under: a.under.times(&p)? } } else { Frac { top: a.top.times(&p)?, under: a.under } })
                })?
            }
            Term::Fn(f, a) if round(*f).is_some() && a.len() == 1 => {
                let (s, c) = self.angle(&a[0], round(*f)?)?;
                let one = Poly::number(n, Rat::ONE);
                let (top, under) = match f {
                    Func::Sin | Func::Sinh => (s, one),
                    Func::Cos | Func::Cosh => (c, one),
                    Func::Tan | Func::Tanh => (s, c),
                    Func::Cot => (c, s),
                    Func::Sec => (one, c),
                    _ => (one, s),
                };
                (!under.is_zero()).then_some(Frac { top, under })?
            }
            t => self.whole(Poly::letter(n, self.at(&Letter::Plain(t.clone()))?)),
        })
    }

    /// 角ごとに、$S^2$ を消すか（偽なら $C^2$）
    fn reduced(&self, p: &Poly, drop_sine: &[bool]) -> Option<Poly> {
        let n = self.letters.len();
        let mut p = p.clone();
        for ((u, wide), sine) in self.angles.iter().zip(drop_sine) {
            let (s, c) = if *wide { (Letter::Sinh(u.clone()), Letter::Cosh(u.clone())) } else { (Letter::Sin(u.clone()), Letter::Cos(u.clone())) };
            let (s, c) = (self.at(&s)?, self.at(&c)?);
            let (gone, kept) = if *sine { (s, c) } else { (c, s) };
            // S² = 1 − C²・C² = 1 − S²・sinh² = cosh² − 1・cosh² = 1 + sinh²
            let square = Poly::letter(n, kept).power(2)?;
            let one = Poly::number(n, Rat::ONE);
            let to = match (*wide, *sine) {
                (false, _) => one.minus(&square),
                (true, true) => square.minus(&one),
                (true, false) => square.plus(&one),
            };
            while p.degree(gone) >= 2 {
                let mut out = Poly::default();
                for (k, q) in p.columns(gone).into_iter().enumerate() {
                    out = out.plus(&q.times(&to.power((k / 2) as u32)?)?.raised(gone, (k % 2) as u16));
                }
                p = out;
            }
        }
        (p.0.len() <= TERMS).then_some(p)
    }

    fn cut(&self, f: &Frac, drop_sine: &[bool]) -> Option<Frac> {
        let (top, under) = (self.reduced(&f.top, drop_sine)?, self.reduced(&f.under, drop_sine)?);
        if under.is_zero() {
            return None;
        }
        if top.is_zero() {
            return Some(self.number(Rat::ZERO));
        }
        let g = common(&top, &under, 0)?;
        Some(Frac { top: top.over(&g)?, under: under.over(&g)? })
    }

    fn letter(&self, k: usize) -> Term {
        let e = |t: &Term| pow(Term::Atom(Atom::E), t.clone());
        match &self.letters[k] {
            Letter::Plain(t) => t.clone(),
            Letter::Sin(t) => call(Func::Sin, vec![t.clone()]),
            Letter::Cos(t) => call(Func::Cos, vec![t.clone()]),
            Letter::Sinh(t) => call(Func::Sinh, vec![t.clone()]),
            Letter::Cosh(t) => call(Func::Cosh, vec![t.clone()]),
            Letter::Exp(t) => e(t),
        }
    }

    fn sum(&self, p: &Poly) -> Term {
        add(p.0.iter().map(|(k, q)| mul(std::iter::once(Term::Num(q.clone())).chain(k.iter().enumerate().filter(|x| *x.1 > 0).map(|(j, e)| pow(self.letter(j), Term::int(i64::from(*e))))).collect())).collect())
    }

    /// 約した分数の式。`split` なら、分子と分母を同じ因子ごとの累乗に
    fn term(&self, f: &Frac, split: bool) -> Option<Term> {
        if f.top.is_zero() {
            return Some(Term::zero());
        }
        // 分母の先頭を正の整数の係数に
        let lead = f.under.primitive();
        let c = f.under.0.last_key_value()?.1 / lead.0.last_key_value()?.1;
        let top = f.top.scaled(&(Rat::ONE / c));
        let power = |p: &Poly, sign: i64| -> Option<Vec<Term>> {
            if !split {
                return Some(vec![pow(self.sum(p), Term::int(sign))]);
            }
            let (c, parts) = squarefree(p)?;
            Some(std::iter::once(pow(Term::Num(c), Term::int(sign))).chain(parts.iter().map(|(q, k)| pow(self.sum(q), Term::int(sign * i64::from(*k))))).collect())
        };
        Some(mul(power(&top, 1)?.into_iter().chain(power(&lead, -1)?).collect()))
    }
}

/// 整理した式。0 なら必ず 0 になる（有理式と三角関数だけの式のとき）。直せなければ None
pub(in crate::derivatives) fn normal(t: &Term) -> Option<Term> {
    if t.is_number() || t.has_division_by_zero() || crate::exact::term::has_i(t) || matches!(t, Term::Tuple(_) | Term::List(_) | Term::Matrix(..)) {
        return None;
    }
    let m = Maker::new(t);
    let f = m.made(t)?;
    // S² を消して 0 か確かめ、約せる形（C² を消す）も見て、短いほう
    let first = m.cut(&f, &vec![true; m.angles.len()])?;
    if first.top.is_zero() || m.angles.is_empty() {
        return m.term(&first, true);
    }
    let other = m.cut(&f, &vec![false; m.angles.len()])?;
    let size = |f: &Frac| f.top.0.len() + f.under.0.len() + f.top.0.keys().chain(f.under.0.keys()).map(|k| k.iter().map(|e| usize::from(*e)).sum::<usize>()).sum::<usize>();
    m.term(if size(&other) < size(&first) { &other } else { &first }, true)
}

/// 見せる式の候補: 角ごとの消し方と、展開した形・因子に分けた形
pub(in crate::derivatives) fn shown(t: &Term) -> Vec<Term> {
    if t.is_number() || crate::exact::term::has_i(t) {
        return Vec::new();
    }
    let m = Maker::new(t);
    let Some(f) = m.made(t) else { return Vec::new() };
    let n = m.angles.len().min(3);
    let mut out = Vec::new();
    for bits in 0..1usize << n {
        let choice: Vec<bool> = (0..m.angles.len()).map(|k| bits >> k.min(n.saturating_sub(1)) & 1 == 0).collect();
        let Some(c) = m.cut(&f, &choice) else { continue };
        for split in [true, false] {
            if let Some(t) = m.term(&c, split).filter(|t| !out.contains(t)) {
                out.push(t);
            }
        }
    }
    out
}

/// 値が同じか、有理数の点 3 つで確かめる（整理の計算の見張り）。値の出ない点は飛ばす
pub(in crate::derivatives) fn agrees(a: &Term, b: &Term, names: &[String]) -> bool {
    let value = |t: &Term, shift: i64| -> Option<f64> {
        let t = names.iter().enumerate().filter(|(_, n)| contains(t, n)).fold(t.clone(), |t, (k, n)| crate::exact::diff::subst(&t, n, &Term::rat(11 + 7 * k as i64 + 5 * shift, 10 + k as u64)));
        crate::exact::ball::eval(&t, 100).ok().map(|v| v.to_f64()).filter(|v| v.1.abs() < 1e-20).map(|v| v.0)
    };
    (0..3).all(|k| match (value(a, k), value(b, k)) {
        (Some(x), Some(y)) => (x - y).abs() <= 1e-9 * (1.0 + x.abs()),
        _ => true,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exact::latex::{to_latex, Style};
    use crate::exact::vanish;

    fn read(t: &str) -> Term {
        vanish::term_with(t, &Default::default(), &["r".into(), "v".into(), "m".into(), "b".into(), "x".into(), "y".into()]).expect("式").0
    }

    fn short(t: &str) -> String {
        let all = shown(&read(t));
        all.iter().for_each(|x| assert!(agrees(&read(t), x, &["r", "v", "m", "b", "x", "y"].map(String::from)), "{t}: {x:?}"));
        all.iter().map(|t| to_latex(t, &Style { decimal: false, input: false })).min_by_key(String::len).expect("候補")
    }

    /// 読んだだけで数になった式（sin² + cos² − 1）は、整理する所が無い
    fn zero(t: &str) -> bool {
        let t = read(t);
        t.is_zero() || normal(&t).is_some_and(|n| n.is_zero())
    }

    #[test]
    fn fractions_are_reduced() {
        assert!(zero("(x^(2)-y^(2))/(x-y)-x-y"));
        assert!(zero("sin(v)^(2)+cos(v)^(2)-1"));
        assert!(zero("sin(2v)-2sin(v)cos(v)"));
        assert!(zero("cosh(x)^(2)-sinh(x)^(2)-1"));
        assert!(zero("e^(2x)/e^(x)-e^(x)"));
        assert!(zero("1/(1-2m/r)+2m/(2m-r)-1"));
        assert!(!zero("1/(1-2m/r)+2m/(2m-r)"));
    }

    #[test]
    fn short_forms() {
        assert_eq!(short("sin(2v)/(2sin(v)^(2))"), r"\frac{\cos v}{\sin v}");
        assert_eq!(short("(sin(2v)^(2)-4sin(v)^(2)cos(2v))/(4sin(v)^(4))"), "1");
        assert_eq!(short("(x^(2)+2x y+y^(2))/(x^(2)-y^(2))"), r"\frac{x+y}{x-y}");
        assert_eq!(short("(cos(v)^(2)+3cos(v))/(cos(v)^(2)+6cos(v)+9)"), r"\frac{\cos v}{\cos v+3}");
    }
}
