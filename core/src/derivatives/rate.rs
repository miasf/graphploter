//! 距離微分 $|\dot\gamma|(t)=\lim_{s\to t}\frac{d(\gamma(s),\gamma(t))}{|s-t|}$ の、記号と定義の極限。
//!
//! - **記号** $|\dot\gamma|(1)$・$|\dot\gamma|$・$\left|\frac{d\gamma}{dt}\right|$ は $|\gamma'(1)|$・$|\gamma'(t)|$（$t$ は、積分の中ならその文字、外なら $\gamma$ の行の引数）
//! - **定義**は、近づく点が文字のままでも決める。分母が $|s-t|$ なので、分子を $|s-t|$ の 1 次の大きさだけで比べる（[`leading`]）:
//!
//! | 分子の形（$u$ は $s=t$ のそばでなめらか） | $\lvert s-t\rvert$ の係数 |
//! |---|---|
//! | $\lvert u\rvert$（$u(t)=0$） | $\lvert u'(t)\rvert$ |
//! | $\sqrt u$（$u(t)=u'(t)=0$） | $\sqrt{u''(t)/2}$。2 乗の和なら、係数の 2 乗の和の根号 |
//! | $\operatorname{arcosh}u$（$u(t)=1,\ u'(t)=0$） | $\sqrt{u''(t)}$（$\cosh r=1+\frac{r^2}2+\cdots$） |
//! | 和・$\max$・$\min$・0 でない式との積 | 係数の和・$\max$・$\min$・積 |
//!
//! どれかの形に当てはまらなければ何も言わない（数を並べて推し量らない）

use super::calc::Calc;
use super::{function, taken};
use crate::exact::num;
use crate::exact::term::{add, call, mul, neg, pow, Term};
use crate::functions::Func;
use crate::generic::Scan;
use crate::parser::Tok;
use crate::textbook::{Read, Sheet};

struct Near<'a, 'b> {
    calc: &'a Calc<'b>,
    h: &'a str,
    at: &'a Term,
}

impl Near<'_, '_> {
    fn value(&self, t: &Term) -> Option<Term> {
        self.calc.put(t, self.h, self.at).ok().map(|v| self.calc.simple(&v))
    }

    fn zero(&self, t: &Term) -> bool {
        self.calc.zero(t)
    }

    fn slope(&self, t: &Term, n: usize) -> Option<Term> {
        self.value(&self.calc.diff_n(t, self.h, n).ok()?)
    }

    /// 近づく点のそばで、何回でも微分できる式か
    fn smooth(&self, t: &Term) -> bool {
        if !self.calc.moves(t, self.h) {
            return true;
        }
        match t {
            Term::Sym(_) => !self.calc.marked(t),
            Term::Add(v) | Term::Mul(v) => v.iter().all(|t| self.smooth(t)),
            Term::Pow(b, e) => {
                let whole = e.as_rat().and_then(num::as_int);
                if whole.as_ref().is_some_and(|k| *k >= num::Int::ZERO) {
                    return self.smooth(b);
                }
                let regular = |b: &Term| self.smooth(b) && self.value(b).is_some_and(|v| !self.zero(&v));
                if self.calc.moves(e, self.h) { self.smooth(e) && (matches!(**b, Term::Atom(crate::exact::term::Atom::E)) || crate::exact::term::is_positive_number(b)) } else { regular(b) }
            }
            Term::Fn(Func::Sin | Func::Cos | Func::Exp | Func::Sinh | Func::Cosh | Func::Tanh | Func::Atan | Func::Asinh, v) => v.iter().all(|t| self.smooth(t)),
            Term::Fn(Func::Ln, v) => self.smooth(&v[0]) && self.value(&v[0]).is_some_and(|v| !self.zero(&v)),
            _ => false,
        }
    }

    /// $\lim\frac{t}{|s-a|}$
    fn first(&self, t: &Term) -> Option<Term> {
        if !self.calc.moves(t, self.h) {
            return self.zero(t).then(Term::zero);
        }
        match t {
            Term::Add(v) => {
                // なめらかな項は、まとめて 2 次以上に小さいとき
                let (smooth, rest): (Vec<Term>, Vec<Term>) = v.iter().cloned().partition(|t| self.smooth(t));
                let whole = add(smooth);
                let small = self.zero(&self.value(&whole)?) && self.zero(&self.slope(&whole, 1)?);
                let rest = rest.iter().map(|t| self.first(t)).collect::<Option<Vec<_>>>()?;
                small.then(|| add(rest))
            }
            Term::Mul(v) => {
                let mut small = None;
                let mut by = Vec::new();
                for f in v {
                    if let Some(c) = self.value(f).filter(|c| !self.zero(c) && self.smooth(f)) {
                        by.push(c);
                    } else if small.replace(f).is_some() {
                        return None;
                    }
                }
                by.push(self.first(small?)?);
                Some(mul(by))
            }
            Term::Fn(Func::Abs, v) => {
                let u = &v[0];
                if self.smooth(u) {
                    return self.zero(&self.value(u)?).then(|| Some(call(Func::Abs, vec![self.slope(u, 1)?])))?;
                }
                Some(call(Func::Abs, vec![self.first(u)?]))
            }
            Term::Fn(f @ (Func::Max | Func::Min), v) => Some(call(*f, v.iter().map(|t| self.first(t)).collect::<Option<Vec<_>>>()?)),
            Term::Fn(Func::Acosh, v) => {
                let u = add(vec![v[0].clone(), Term::int(-1)]);
                let flat = self.smooth(&u) && self.zero(&self.value(&u)?) && self.zero(&self.slope(&u, 1)?);
                flat.then(|| Some(pow(self.slope(&u, 2)?, Term::rat(1, 2))))?
            }
            // f(0) = 0, f'(0) = 1 の関数
            Term::Fn(Func::Asinh | Func::Sinh | Func::Tanh | Func::Atan | Func::Sin, v) => self.first(&v[0]),
            Term::Pow(b, e) if e.as_rat() == Term::rat(1, 2).as_rat() => Some(pow(self.second(b)?, Term::rat(1, 2))),
            _ => (self.smooth(t) && self.zero(&self.value(t)?) && self.zero(&self.slope(t, 1)?)).then(Term::zero),
        }
    }

    /// $\lim\frac{t}{(s-a)^2}$
    fn second(&self, t: &Term) -> Option<Term> {
        if self.smooth(t) {
            let flat = self.zero(&self.value(t)?) && self.zero(&self.slope(t, 1)?);
            return flat.then(|| Some(mul(vec![Term::rat(1, 2), self.slope(t, 2)?])))?;
        }
        match t {
            Term::Add(v) => Some(add(v.iter().map(|t| self.second(t)).collect::<Option<Vec<_>>>()?)),
            Term::Pow(b, e) if e.as_rat() == Term::int(2).as_rat() => Some(pow(self.first(b)?, Term::int(2))),
            _ => None,
        }
    }

    /// 因子が $|c(s-a)|^{-1}$ なら、その $|c|$
    fn below(&self, f: &Term) -> Option<Term> {
        let Term::Pow(b, e) = f else { return None };
        let Term::Fn(Func::Abs, w) = &**b else { return None };
        let c = self.calc.diff(&w[0], self.h).ok()?;
        let fits = e.as_rat() == Term::int(-1).as_rat() && !self.calc.moves(&c, self.h) && !self.zero(&c) && self.zero(&self.value(&w[0])?);
        fits.then(|| call(Func::Abs, vec![c]))
    }

    fn quotient(&self, t: &Term) -> Option<Term> {
        if let Term::Add(v) = t {
            // 項ごとに分かれた分子。どの項にも |s − a| の分母がある
            return Some(add(v.iter().map(|t| self.quotient(t)).collect::<Option<Vec<_>>>()?));
        }
        let Term::Mul(v) = t else { return None };
        let k = v.iter().position(|f| self.below(f).is_some())?;
        let c = self.below(&v[k])?;
        let top = mul(v.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, f)| f.clone()).collect());
        Some(mul(vec![self.first(&top)?, pow(c, Term::int(-1))]))
    }
}

/// $\lim_{h\to a}t$ の $t$ が $\frac{N}{|h-a|}$ の形のときの値。形に当てはまらなければ None
pub(super) fn leading(calc: &Calc, t: &Term, h: &str, at: &Term) -> Option<Term> {
    if calc.marked(t) {
        return None;
    }
    let near = Near { calc, h, at };
    near.quotient(t).map(|v| calc.simple(&real_sizes(&v)))
}

/// 実数の文字だけの式の $\sqrt{u^2}$ と、$|u^2|$・$|c\,u^2|$ を、絶対値のいらない形に（文字は、近づく点の実数）
pub(super) fn real_sizes(t: &Term) -> Term {
    let own = |v: &[Term]| v.iter().map(real_sizes).collect::<Vec<_>>();
    match t {
        Term::Add(v) => add(own(v)),
        Term::Mul(v) => mul(own(v)),
        Term::Pow(b, e) => pow(real_sizes(b), real_sizes(e)),
        Term::Fn(Func::Abs, v) => {
            let u = crate::exact::commands::expand(&real_sizes(&v[0]));
            if positive(&u) {
                return u;
            }
            let m = neg(u.clone());
            if positive(&m) {
                return m;
            }
            // |c u| = |c| |u|
            let (c, rest) = crate::exact::term::split_coeff(&u);
            mul(vec![call(Func::Abs, vec![Term::Num(c)]), call(Func::Abs, vec![rest])])
        }
        Term::Fn(f, v) => call(*f, own(v)),
        t => t.clone(),
    }
}

/// 形から 0 以上と分かる式か（偶数乗・指数関数・正の数の、和と積）
fn positive(t: &Term) -> bool {
    use crate::exact::term::Atom;
    match t {
        Term::Num(n) => num::sign(n) >= 0,
        Term::Add(v) | Term::Mul(v) => v.iter().all(positive),
        Term::Pow(b, e) => matches!(**b, Term::Atom(Atom::E)) || e.as_rat().and_then(num::as_int).is_some_and(|k| k % num::Int::from(2) == num::Int::ZERO) || positive(b),
        Term::Fn(Func::Abs, _) => true,
        _ => false,
    }
}

/// 字句 `k` を囲む、いちばん内側の積分・和の文字
pub(super) fn bound(s: &Scan, k: usize) -> Option<String> {
    let around = s.around(k);
    around.iter().find_map(|&open| {
        // `@int(t,a,b)(…)` の 2 つ目の括弧
        let head = open.checked_sub(1).filter(|j| s.tok(*j) == Some(&Tok::RParen))?;
        let first = (0..head).rev().find(|j| s.tok(*j) == Some(&Tok::LParen) && s.close(*j) == Some(head))?;
        match (first.checked_sub(1).and_then(|j| s.tok(j)), s.tok(first + 1)) {
            (Some(Tok::Op(o)), Some(Tok::Var(v))) if o == "int" => Some(v.clone()),
            _ => None,
        }
    })
}

/// 字句 `k` からの $|\gamma'|(a)$・$|\gamma'|$・$|\frac{d\gamma}{dt}|$
fn speed(s: &Scan, k: usize, sheet: &Sheet) -> Option<(String, usize)> {
    let sized = matches!(s.tok(k)?, Tok::Func(Func::Abs)) || matches!(s.tok(k)?, Tok::Op(o) if o == "norm");
    let close = (sized && s.tok(k + 1) == Some(&Tok::LParen)).then(|| s.close(k + 1))??;
    let is = |j: usize, n: &str| matches!(s.tok(j), Some(Tok::Var(v)) if v == n);
    let path = |j: usize| match s.tok(j) {
        Some(Tok::Var(g)) => function(sheet, g).filter(|(l, _)| l.len() == 1).map(|(l, _)| (g.clone(), l[0].clone())),
        _ => None,
    };
    let (g, own, primes) = if let Some((g, own)) = path(k + 2).filter(|_| s.after_primes(k + 2) == close) {
        (g, own, close - k - 3)
    } else {
        // ((dγ)/(dt))
        let inner = (k + 2..close).filter(|j| s.tok(*j) != Some(&Tok::LParen) && s.tok(*j) != Some(&Tok::RParen)).collect::<Vec<_>>();
        let [d, g, slash, e, t] = inner[..] else { return None };
        let (g, own) = path(g).filter(|p| is(d, "d") && is(e, "d") && s.tok(slash) == Some(&Tok::Slash) && is(t, &p.1) && !taken(sheet, "d"))?;
        (g, own, 1)
    };
    if primes == 0 {
        return None;
    }
    let (at, end) = match s.tok(close + 1) {
        Some(Tok::LParen) => {
            let e = s.close(close + 1)?;
            let [a] = s.arguments(close + 1, e).try_into().ok()?;
            (a, e)
        }
        _ => (bound(s, k).unwrap_or(own), close),
    };
    Some((format!("abs({}{}({at}))", crate::views::written(&g), "'".repeat(primes)), end))
}

/// 座標と同じ名前の関数 $x(t)$・$y(t)$ を、極限の中でその式に。同じ行に $x(s)$ があれば、裸の $x$・$x'$ は $x(t)$・$x'(t)$
fn coordinates(line: &str, sheet: &Sheet) -> Option<String> {
    if !line.contains("@lim(") {
        return None;
    }
    let s = Scan::new(line)?;
    let called = |c: &str| s.uses(c).any(|k| s.tok(k + 1) == Some(&Tok::LParen));
    let known: Vec<(String, String, String)> = ["x", "y", "z"].into_iter().filter(|c| called(c)).filter_map(|c| function(sheet, c).filter(|f| f.0.len() == 1).map(|(l, b)| (c.to_string(), l[0].clone(), b))).collect();
    let mut any = false;
    let new = super::ratio::replaced(line, &mut Vec::new(), |_| "", |s, k| {
        let Tok::Var(c) = s.tok(k)? else { return None };
        let (_, own, body) = known.iter().find(|f| f.0 == *c)?;
        let next = s.after_primes(k);
        let (at, end) = match s.tok(next) {
            Some(Tok::LParen) => {
                let e = s.close(next)?;
                let [a] = s.arguments(next, e).try_into().ok()?;
                (a, e)
            }
            _ => (own.clone(), next - 1),
        };
        any = true;
        let n = next - k - 1;
        Some((if n == 0 { format!("(@at(({body}),{own},{at}))") } else { format!("(@at((@diff({own},{n}) ({body})),{own},{at}))") }, end, 0))
    })?;
    any.then_some(new)
}

/// 極限の値が文字の近づく点でも決まるので、数の近づく点での $\operatorname{arcosh}$ の商も、値にしておく（数値の収束の確かめは桁落ちする）
fn hyperbolic(line: &str, sheet: &Sheet) -> Option<String> {
    if !line.contains("@lim(") || !line.contains("arcosh") {
        return None;
    }
    let mut from = 0;
    let mut out = String::new();
    let s = Scan::new(line)?;
    for k in 0..s.len_tokens() {
        if !matches!(s.tok(k), Some(Tok::Op(o)) if o == "lim") || s.start(k) < from {
            continue;
        }
        let e = s.close(k + 1)?;
        // 近づく点が文字の極限は、等式として見る（[`super::moving`]）
        if s.arguments(k + 1, e).get(1).is_none_or(|a| Scan::new(a).is_none_or(|a| a.names().iter().any(|n| !taken(sheet, n)))) {
            continue;
        }
        let end = super::ratio::body_end(&s, e + 1).checked_sub(1).filter(|j| *j > e)?;
        let text = s.chars(s.start(k), s.end(end));
        let value = super::with_definitions(sheet, || {
            let calc = Calc::new(sheet.params, Default::default());
            let t = super::formula::read(&text, &calc).ok()?;
            t.is_number().then(|| calc.engine(&t))?
        })?;
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&format!("({value})"));
        from = s.end(end);
    }
    (from > 0).then(|| out + &s.chars(from, s.len()))
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let mut now: Option<String> = None;
    if (line.contains('\'') || line.contains("/(d")) && (line.contains("abs(") || line.contains("@norm(")) {
        now = super::ratio::replaced(line, notes, |_| "", |s, k| speed(s, k, sheet).map(|(t, e)| (t, e, 0)));
    }
    if let Some(t) = coordinates(now.as_deref().unwrap_or(line), sheet) {
        now = Some(t);
    }
    if let Some(t) = hyperbolic(now.as_deref().unwrap_or(line), sheet) {
        now = Some(t);
    }
    Ok(now)
}
