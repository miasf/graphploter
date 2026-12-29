//! 指数の肩が 1 次式・2 次式の広義積分を、文字のまま（文書 44 の CN5）。フーリエ変換・ラプラス変換の、よく出る形の全部:
//!
//! - $\int_{-\infty}^{\infty}P(x)\,e^{-cx^2+bx+d}dx=e^{d+b^2/4c}\sum_jp_{2j}\,\Gamma(j+\frac12)\,c^{-j-\frac12}$（$\mathrm{Re}\,c>0$。$b$ は複素数でもよい。
//!   整関数なので積分の道を $\mu=\frac b{2c}$ だけずらせる。$p$ は $P(x+\mu)$ の係数）
//! - $\int_0^\infty P(x)\,e^{-\lambda x+d}dx=e^d\sum_np_n\,n!\,\lambda^{-n-1}$（$\mathrm{Re}\,\lambda>0$）と、$\int_0^\infty P(x)e^{-cx^2+d}dx$
//! - $\int_{-\infty}^\infty\frac{P(x)}{D(x)^n}e^{i\omega x}dx$（$D$ は実数の根の無い 2 次式、$n=1,2$）。$\frac1{u^2+s^2}$ なら $\frac\pi s\,e^{-s\lvert\omega\rvert}$
//! - $\int_0^\infty x^pe^{-\lambda x}dx=\Gamma(p+1)\lambda^{-p-1}$・$\int_0^\infty x^pe^{-cx^2}dx$（$p$ は文字でもよい。$p>-1$）
//! - $\int_0^\infty\frac{x^p}{c+dx^n}dx=\frac{\pi}{nc}\left(\frac cd\right)^{(p+1)/n}\frac1{\sin(\pi(p+1)/n)}$（$0<p+1<n$、$c,d>0$。$n$ か $p$ が文字のとき）
//! - $\int_0^\infty\frac{\sin\omega x}xdx=\frac\pi2\operatorname{sgn}\omega$・$\int_0^\infty\frac{\sin^2\omega x}{x^2}dx=\frac\pi2\lvert\omega\rvert$
//! - $\cos$・$\sin$・$\cosh$・$\sinh$ は指数に開き、$\lvert x\rvert$ は 0 で分ける
//!
//! 文字は実数とする。収束に要る条件 $\mathrm{Re}\,c>0$ のうち、文字の性質だけでは決まらないものは、答えと一緒に返す

use super::assume::{self, Assumptions, Sign};
use super::commands::expand;
use super::diff::{diff, subst};
use super::integrate::has;
use super::limit::Point;
use super::term::{add, call, mul, neg, pow, Atom, Term};
use crate::functions::Func;

/// 答えと、正でなければならない式・0 であってはならない式
pub(crate) struct Closed {
    pub value: Term,
    pub positive: Vec<Term>,
    pub nonzero: Vec<Term>,
}

/// 掛け算の因子が多すぎる展開はしない
const MOST: usize = 64;

fn e_to(t: Term) -> Term {
    pow(Term::Atom(Atom::E), t)
}

/// `x` を含む $\cos u$・$\sin u$・$\cosh u$・$\sinh u$ を指数に
pub(crate) fn opened(t: &Term, dep: &dyn Fn(&Term) -> bool) -> Term {
    let go = |t: &Term| opened(t, dep);
    match t {
        Term::Fn(f @ (Func::Cos | Func::Sin | Func::Cosh | Func::Sinh), v) if dep(t) && v.len() == 1 => {
            let i = Term::Atom(Atom::I);
            let u = go(&v[0]);
            let u = if matches!(f, Func::Cos | Func::Sin) { mul(vec![i.clone(), u]) } else { u };
            let (p, q) = (e_to(expand(&u)), e_to(expand(&neg(u))));
            match f {
                Func::Cos | Func::Cosh => mul(vec![Term::rat(1, 2), add(vec![p, q])]),
                Func::Sinh => mul(vec![Term::rat(1, 2), add(vec![p, neg(q)])]),
                _ => mul(vec![Term::rat(-1, 2), i, add(vec![p, neg(q)])]),
            }
        }
        Term::Add(v) => add(v.iter().map(go).collect()),
        Term::Mul(v) => mul(v.iter().map(go).collect()),
        Term::Pow(b, e) => pow(go(b), go(e)),
        t => t.clone(),
    }
}

/// $x>0$ での $\lvert cx\rvert=\lvert c\rvert x$（$c$ は数）
fn unfolded(t: &Term, x: &str) -> Option<Term> {
    let all = |v: &[Term]| v.iter().map(|t| unfolded(t, x)).collect::<Option<Vec<_>>>();
    Some(match t {
        t if !has(t, x) => t.clone(),
        Term::Fn(Func::Abs, v) => {
            let c = expand(&mul(vec![v[0].clone(), pow(Term::Sym(x.into()), Term::int(-1))]));
            if !c.is_number() {
                return None;
            }
            mul(vec![call(Func::Abs, vec![c]), Term::Sym(x.into())])
        }
        Term::Fn(f, v) => call(*f, all(v)?),
        Term::Add(v) => add(all(v)?),
        Term::Mul(v) => mul(all(v)?),
        Term::Pow(b, e) => pow(unfolded(b, x)?, unfolded(e, x)?),
        Term::Sym(_) => t.clone(),
        _ => return None,
    })
}

fn folded(t: &Term, x: &str) -> bool {
    match t {
        Term::Fn(f, v) => *f == Func::Abs && has(t, x) || v.iter().any(|t| folded(t, x)),
        Term::Add(v) | Term::Mul(v) => v.iter().any(|t| folded(t, x)),
        Term::Pow(a, b) => folded(a, x) || folded(b, x),
        _ => false,
    }
}

/// `x` の多項式の係数（ほかの文字を含んでよい）。`most` 次までで終わらなければ None
fn coefficients(t: &Term, x: &str, most: usize) -> Option<Vec<Term>> {
    let mut d = expand(t);
    let mut out = Vec::new();
    let mut factorial = 1u64;
    for k in 0..=most {
        if !has(&d, x) {
            out.push(mul(vec![d, Term::rat(1, factorial)]));
            return Some(out);
        }
        out.push(mul(vec![subst(&d, x, &Term::zero()), Term::rat(1, factorial)]));
        d = expand(&diff(&d, x).ok()?);
        factorial *= k as u64 + 1;
    }
    None
}

/// 実部（文字は `asm` で実数）
fn real_part(t: &Term, asm: &Assumptions) -> Option<Term> {
    Some(expand(&mul(vec![Term::rat(1, 2), add(vec![t.clone(), assume::conjugate(t, asm)?])])))
}

struct Work<'a> {
    x: &'a str,
    asm: &'a Assumptions,
    positive: Vec<Term>,
    nonzero: Vec<Term>,
}

/// $P(x+\mu)$ の係数（ホーナーの組み立て除法を繰り返す）
fn moved(mut a: Vec<Term>, mu: &Term) -> Vec<Term> {
    for k in 0..a.len() {
        for i in (k..a.len().saturating_sub(1)).rev() {
            a[i] = expand(&add(vec![a[i].clone(), mul(vec![a[i + 1].clone(), mu.clone()])]));
        }
    }
    a
}

impl Work<'_> {
    /// $\mathrm{Re}\,t>0$ を使う。数で正でなければ None、文字の性質で決まらなければ条件に足す
    fn need(&mut self, t: &Term) -> Option<()> {
        let re = real_part(t, self.asm)?;
        if assume::sign(&re, self.asm) == Sign::Pos {
            return Some(());
        }
        if re.is_number() {
            return super::term::is_positive_number(&re).then_some(());
        }
        if !self.positive.contains(&re) {
            self.positive.push(re);
        }
        Some(())
    }

    /// 項に分けて積む。`whole` は $(-\infty,\infty)$、でなければ $(0,\infty)$
    fn over(&mut self, f: &Term, whole: bool) -> Option<Term> {
        let x = self.x;
        let raw = expand(f);
        if let Some(v) = self.sine(&raw).or_else(|| if whole { None } else { self.powers(&raw) }) {
            return Some(if whole { mul(vec![Term::int(2), v]) } else { v });
        }
        let f = expand(&opened(f, &|t| has(t, x)));
        let terms = match f {
            Term::Add(v) => v,
            t => vec![t],
        };
        if terms.len() > MOST {
            return None;
        }
        terms.iter().map(|t| self.one(t, whole)).collect::<Option<Vec<_>>>().map(add)
    }

    /// 掛け算 1 つの項を、x の無い因子とある因子に
    fn split(&self, t: &Term) -> (Vec<Term>, Vec<Term>) {
        let v = if let Term::Mul(v) = t { v.clone() } else { vec![t.clone()] };
        v.into_iter().partition(|t| !has(t, self.x))
    }

    /// $a\cdot x$ の a
    fn slope(&self, t: &Term) -> Option<Term> {
        let v = coefficients(t, self.x, 1)?;
        match v.as_slice() {
            [zero, a] if zero.is_zero() && assume::is_real(a, self.asm) => Some(a.clone()),
            _ => None,
        }
    }

    /// $\int_0^\infty\frac{\sin\omega x}xdx$・$\int_0^\infty\frac{\sin^2\omega x}{x^2}dx$
    fn sine(&mut self, t: &Term) -> Option<Term> {
        let (mut out, parts) = self.split(t);
        let [a, b] = parts.as_slice() else { return None };
        let (over, wave) = if matches!(a, Term::Pow(b, _) if **b == Term::Sym(self.x.into())) { (a, b) } else { (b, a) };
        let power = |n: i64| pow(Term::Sym(self.x.into()), Term::int(n));
        let angle = |t: &Term| if let Term::Fn(Func::Sin, v) = t { self.slope(&v[0]) } else { None };
        out.push(Term::rat(1, 2));
        out.push(Term::Atom(Atom::Pi));
        out.push(match wave {
            t @ Term::Fn(..) if *over == power(-1) => call(Func::Sign, vec![angle(t)?]),
            Term::Pow(b, e) if **e == Term::int(2) && *over == power(-2) => call(Func::Abs, vec![angle(b)?]),
            _ => return None,
        });
        Some(mul(out))
    }

    /// 文字か分数の肩の $x^p$ のある、$x^pe^{-\lambda x}$・$x^pe^{-cx^2}$・$\frac{x^p}{c+dx^n}$ の $(0,\infty)$ の積分
    fn powers(&mut self, t: &Term) -> Option<Term> {
        let x = Term::Sym(self.x.into());
        let (mut out, parts) = self.split(t);
        let (mut p, mut exponent, mut bottom) = (Vec::new(), Vec::new(), None);
        for t in parts {
            match t {
                t if t == x => p.push(Term::one()),
                Term::Pow(b, e) if *b == x && !has(&e, self.x) => p.push(*e),
                Term::Pow(b, e) if *b == Term::Atom(Atom::E) => exponent.push(*e),
                Term::Pow(b, e) if *e == Term::int(-1) && bottom.is_none() => bottom = Some(*b),
                _ => return None,
            }
        }
        let p1 = expand(&add(p.into_iter().chain([Term::one()]).collect()));
        let whole_number = |t: &Term| t.as_rat().and_then(super::num::as_int).is_some();
        if let Some(d) = bottom {
            if !exponent.is_empty() {
                return None;
            }
            let Term::Add(v) = &d else { return None };
            let (fixed, moving): (Vec<Term>, Vec<Term>) = v.iter().cloned().partition(|t| !has(t, self.x));
            let ([m], c) = (moving.as_slice(), add(fixed)) else { return None };
            let (front, tail) = self.split(m);
            let n = match tail.as_slice() {
                [Term::Pow(b, e)] if **b == x && !has(e, self.x) => (**e).clone(),
                _ => return None,
            };
            // 数だけのものは、今までの厳密な積分へ
            if whole_number(&n) && whole_number(&p1) {
                return None;
            }
            let front = mul(front);
            for t in [&c, &front, &p1, &expand(&add(vec![n.clone(), neg(p1.clone())]))] {
                self.need(t)?;
            }
            let share = mul(vec![p1, pow(n.clone(), Term::int(-1))]);
            let ratio = mul(vec![c.clone(), pow(front, Term::int(-1))]);
            let sine = call(Func::Sin, vec![mul(vec![Term::Atom(Atom::Pi), share.clone()])]);
            out.extend([Term::Atom(Atom::Pi), pow(n, Term::int(-1)), pow(c, Term::int(-1)), pow(ratio, share), pow(sine, Term::int(-1))]);
            return Some(mul(out));
        }
        if exponent.is_empty() || whole_number(&p1) {
            return None;
        }
        let mut q = coefficients(&add(exponent), self.x, 2)?;
        q.resize(3, Term::zero());
        out.push(e_to(q[0].clone()));
        let (slope, c) = (expand(&neg(q[1].clone())), expand(&neg(q[2].clone())));
        self.need(&p1)?;
        if c.is_zero() {
            self.need(&slope)?;
            out.extend([call(Func::Gamma, vec![p1.clone()]), pow(slope, neg(p1))]);
        } else if slope.is_zero() {
            self.need(&c)?;
            let half = expand(&mul(vec![Term::rat(1, 2), p1]));
            out.extend([Term::rat(1, 2), call(Func::Gamma, vec![half.clone()]), pow(c, neg(half))]);
        } else {
            return None;
        }
        Some(mul(out))
    }

    /// $\int_{-\infty}^\infty\frac{P(x)}{D(x)^n}e^{qx}dx$（$q=i\omega$、$n$ は 1 か、`square` なら 2）。$x=u+\mu$ と置いて $D=A(u^2+s^2)$
    fn rational(&mut self, p: &Term, d: &Term, square: bool, q: &Term) -> Option<Term> {
        let (x, asm) = (self.x, self.asm);
        let d = coefficients(d, x, 2)?;
        let [c, b, a] = d.as_slice() else { return None };
        let omega = expand(&mul(vec![Term::int(-1), Term::Atom(Atom::I), q.clone()]));
        if ![a, b, c, &omega].iter().all(|t| assume::is_real(t, asm)) {
            return None;
        }
        let over_a = pow(a.clone(), Term::int(-1));
        let mu = expand(&mul(vec![Term::rat(-1, 2), b.clone(), over_a.clone()]));
        let s2 = expand(&add(vec![mul(vec![c.clone(), over_a.clone()]), neg(pow(mu.clone(), Term::int(2)))]));
        self.need(&s2)?;
        let s = assume::refine(&pow(s2.clone(), Term::rat(1, 2)), asm);
        let p = moved(coefficients(p, x, 3)?, &mu);
        // いちばん高い次数は、振動があるときだけ収束する
        if p.len() > if square { 3 } else { 2 } {
            return None;
        }
        if !square && p.len() == 2 {
            if omega.is_zero() {
                return None;
            }
            if !omega.is_number() && !self.nonzero.contains(&omega) {
                self.nonzero.push(omega.clone());
            }
        }
        // |−k| と |k| を同じ形に
        let front = if let Term::Add(v) = &omega { v[0].clone() } else { omega.clone() };
        let negative = super::num::sign(&super::term::split_coeff(&front).0) < 0;
        let size = call(Func::Abs, vec![if negative { expand(&neg(omega.clone())) } else { omega.clone() }]);
        let (i, pi, turns) = (Term::Atom(Atom::I), Term::Atom(Atom::Pi), mul(vec![s.clone(), size.clone()]));
        let over = |k: i64| pow(s.clone(), Term::int(-k));
        let moments = if square {
            vec![
                mul(vec![Term::rat(1, 2), pi.clone(), over(3), add(vec![Term::one(), turns.clone()])]),
                mul(vec![Term::rat(1, 2), i, pi.clone(), over(1), omega.clone()]),
                mul(vec![Term::rat(1, 2), pi, over(1), add(vec![Term::one(), neg(turns.clone())])]),
            ]
        } else {
            vec![mul(vec![pi.clone(), over(1)]), mul(vec![i, pi, call(Func::Sign, vec![omega])])]
        };
        let sum = add(p.into_iter().zip(moments).map(|(p, m)| mul(vec![p, m])).collect());
        let scale = if square { pow(over_a, Term::int(2)) } else { over_a };
        Some(mul(vec![scale, sum, e_to(expand(&mul(vec![q.clone(), mu]))), e_to(neg(turns))]))
    }

    fn one(&mut self, t: &Term, whole: bool) -> Option<Term> {
        let x = self.x;
        let factors = match t {
            Term::Mul(v) => v.clone(),
            t => vec![t.clone()],
        };
        let (mut exponent, mut rest, mut out) = (Vec::new(), Vec::new(), Vec::new());
        for t in factors {
            match t {
                t if !has(&t, x) => out.push(t),
                Term::Pow(b, e) if *b == Term::Atom(Atom::E) => exponent.push(*e),
                t => rest.push(t),
            }
        }
        let mut q = coefficients(&add(exponent), x, 2)?;
        q.resize(3, Term::zero());
        if whole && q[2].is_zero() {
            if let Some(k) = rest.iter().position(|t| matches!(t, Term::Pow(_, e) if **e == Term::int(-1) || **e == Term::int(-2))) {
                let Term::Pow(d, n) = rest.remove(k) else { return None };
                out.push(e_to(q[0].clone()));
                out.push(self.rational(&mul(rest), &d, *n == Term::int(-2), &q[1])?);
                return Some(mul(out));
            }
        }
        let p = coefficients(&mul(rest), x, 12)?;
        let c = expand(&neg(q[2].clone()));
        let half = |k: usize| Term::rat(k as i64 + 1, 2);
        let gamma = |k: usize| call(Func::Gamma, vec![half(k)]);
        let sum = if whole {
            if c.is_zero() {
                return None;
            }
            self.need(&c)?;
            let mu = mul(vec![q[1].clone(), Term::rat(1, 2), pow(c.clone(), Term::int(-1))]);
            let a = moved(p, &mu);
            out.push(e_to(expand(&add(vec![q[0].clone(), mul(vec![pow(q[1].clone(), Term::int(2)), Term::rat(1, 4), pow(c.clone(), Term::int(-1))])]))));
            a.into_iter().enumerate().step_by(2).map(|(k, v)| mul(vec![v, gamma(k), pow(c.clone(), neg(half(k)))])).collect()
        } else if c.is_zero() {
            let slope = expand(&neg(q[1].clone()));
            if slope.is_zero() {
                return None;
            }
            self.need(&slope)?;
            out.push(e_to(q[0].clone()));
            let mut factorial = Term::one();
            let mut sum = Vec::new();
            for (n, v) in p.into_iter().enumerate() {
                factorial = mul(vec![factorial, Term::int(n.max(1) as i64)]);
                sum.push(mul(vec![v, factorial.clone(), pow(slope.clone(), Term::int(-(n as i64) - 1))]));
            }
            sum
        } else {
            // 1 次の項があると、誤差関数の要る値になる
            if !q[1].is_zero() {
                return None;
            }
            self.need(&c)?;
            out.push(e_to(q[0].clone()));
            p.into_iter().enumerate().map(|(k, v)| mul(vec![v, Term::rat(1, 2), gamma(k), pow(c.clone(), neg(half(k)))])).collect()
        };
        out.push(add(sum));
        Some(mul(out))
    }
}

/// 指数の肩が `x` の 1 次か 2 次の式で、係数に有理数でない数（$\pi$・$\sqrt2$）がある $e^{-\pi x^2}$・$x\,e^{-\sqrt2x}$ の形か
pub(crate) fn irrational_rate(f: &Term, x: &str) -> bool {
    let factors = if let Term::Mul(v) = f { v.as_slice() } else { std::slice::from_ref(f) };
    let raised = factors.iter().filter_map(|t| match t {
        Term::Pow(b, e) if **b == Term::Atom(Atom::E) && has(e, x) => Some((**e).clone()),
        _ => None,
    });
    let q = add(raised.collect());
    has(&q, x) && super::poly::to_poly(&expand(&q), x).is_none() && coefficients(&q, x, 2).is_some()
}

/// $\int_a^bf\,dx$。文字は `asm` で実数と分かっているものだけ
pub(crate) fn closed(f: &Term, x: &str, a: &Point, b: &Point, asm: &Assumptions) -> Option<Closed> {
    let mut w = Work { x, asm, positive: Vec::new(), nonzero: Vec::new() };
    let xs = Term::Sym(x.into());
    let mirrored = |f: &Term| subst(f, x, &neg(xs.clone()));
    let shifted = |f: &Term, p: &Term| if p.is_zero() { f.clone() } else { subst(f, x, &add(vec![xs.clone(), p.clone()])) };
    let value = match (a, b) {
        (Point::MinusInf, Point::PlusInf) if folded(f, x) => {
            let (right, left) = (unfolded(f, x)?, unfolded(&mirrored(f), x)?);
            add(vec![w.over(&right, false)?, w.over(&left, false)?])
        }
        (Point::MinusInf, Point::PlusInf) => w.over(f, true)?,
        (Point::Finite(p), Point::PlusInf) => w.over(&unfolded(&shifted(f, p), x)?, false)?,
        (Point::MinusInf, Point::Finite(p)) => w.over(&unfolded(&mirrored(&shifted(f, p)), x)?, false)?,
        _ => return None,
    };
    (!value.has_division_by_zero()).then_some(Closed { value, positive: w.positive, nonzero: w.nonzero })
}

/// 端が無限の、$P(x)\cos(\dots)\,e^{q(x)}$（$q$ は実数の 2 次式。三角関数は 1 次式の、0 以上の整数のべきの積）の、肩の $x^2$ の係数。
/// この形でなければ None
pub(crate) fn waved_top(f: &Term, x: &str, asm: &Assumptions) -> Option<Term> {
    waved(f, x, asm).map(|w| w.0)
}

/// [`waved_top`] と、三角関数の角の $x$ の係数（0 になる文字の値でも、振る舞いが変わる）
pub(crate) fn waved(f: &Term, x: &str, asm: &Assumptions) -> Option<(Term, Vec<Term>)> {
    let factors = if let Term::Mul(v) = f { v.clone() } else { vec![f.clone()] };
    let (mut exponent, mut slopes) = (Vec::new(), Vec::new());
    for t in factors.into_iter().filter(|t| has(t, x)) {
        let base = match &t {
            Term::Pow(b, e) if **b == Term::Atom(Atom::E) => {
                exponent.push((**e).clone());
                continue;
            }
            Term::Pow(b, e) => {
                e.as_rat().and_then(super::num::as_int).and_then(|k| u32::try_from(&k).ok()).filter(|k| *k <= 8)?;
                (**b).clone()
            }
            t => t.clone(),
        };
        match &base {
            Term::Fn(Func::Cos | Func::Sin, v) if v.len() == 1 => {
                let angle = coefficients(&v[0], x, 1)?;
                if !angle.iter().all(|c| assume::is_real(c, asm)) {
                    return None;
                }
                slopes.extend(angle.get(1).cloned());
            }
            p => {
                coefficients(p, x, 12)?;
            }
        }
    }
    let q = coefficients(&add(exponent), x, 2)?;
    let top = q.get(2).cloned()?;
    (!slopes.is_empty() && q.iter().all(|t| assume::is_real(t, asm))).then_some((top, slopes))
}

/// $\sum c\,i^ke^{p+iq}$（$c,p,q$ は実数）の実部 $\sum c\,e^p\cos q$・$-\sum c\,e^p\sin q$
fn real_exponentials(t: &Term, asm: &Assumptions) -> Option<Term> {
    let i = Term::Atom(Atom::I);
    let parts = match expand(t) {
        Term::Add(v) => v,
        t => vec![t],
    };
    let mut out = Vec::new();
    for t in parts {
        let (mut front, mut turned, mut exponent) = (Vec::new(), false, Vec::new());
        for f in if let Term::Mul(v) = t { v } else { vec![t] } {
            match f {
                f if f == i => turned = !turned,
                Term::Pow(b, e) if *b == Term::Atom(Atom::E) => exponent.push(*e),
                f if assume::is_real(&f, asm) => front.push(f),
                _ => return None,
            }
        }
        let terms = match expand(&add(exponent)) {
            Term::Add(v) => v,
            t => vec![t],
        };
        let (angle, size): (Vec<Term>, Vec<Term>) = terms.into_iter().partition(super::term::has_i);
        let angle = expand(&mul(vec![Term::int(-1), i.clone(), add(angle)]));
        if !assume::is_real(&angle, asm) || !size.iter().all(|t| assume::is_real(t, asm)) {
            return None;
        }
        front.push(e_to(add(size)));
        front.push(if turned { neg(call(Func::Sin, vec![angle])) } else { call(Func::Cos, vec![angle]) });
        out.push(mul(front));
    }
    Some(add(out))
}

/// 三角関数とガウス関数の積の、$(-\infty,\infty)$ か、偶関数の片側の積分（文字のまま。条件つき）
pub(crate) fn waved_closed(f: &Term, x: &str, a: &Point, b: &Point, asm: &Assumptions) -> Option<Closed> {
    let zero = |p: &Point| matches!(p, Point::Finite(t) if t.is_zero());
    let share = match (a, b) {
        (Point::MinusInf, Point::PlusInf) => Term::one(),
        (Point::MinusInf, p) | (p, Point::PlusInf) if zero(p) => {
            let mirrored = subst(f, x, &neg(Term::Sym(x.into())));
            expand(&add(vec![f.clone(), neg(mirrored)])).is_zero().then(|| Term::rat(1, 2))?
        }
        _ => return None,
    };
    let c = closed(f, x, &Point::MinusInf, &Point::PlusInf, asm)?;
    // 中身は実数なので、値は実部（$\frac{e^i+e^{-i}}2$ は $\cos1$）
    let real = if super::term::has_i(&c.value) { real_exponentials(&c.value, asm)? } else { c.value };
    Some(Closed { value: mul(vec![share, real]), ..c })
}

/// 三角関数とガウス関数の積 $\int\cos(ax)e^{-bx^2}dx$ の、数の値。この形でなければ None
pub(crate) fn waved_gauss(f: &Term, x: &str, a: &Point, b: &Point, asm: &Assumptions) -> Option<Result<Term, super::Stop>> {
    if matches!((a, b), (Point::Finite(_), Point::Finite(_))) || f.is_zero() {
        return None;
    }
    let real = asm.clone().with(x, assume::Props::REAL);
    let top = waved_top(f, x, &real)?;
    if !top.is_number() || top.is_zero() {
        return None;
    }
    if super::term::is_positive_number(&top) {
        // 振れ幅が限りなく大きくなり、1 回の振れごとの積分も大きくなる
        return Some(Err(super::Stop::NotExist("発散します（中身の振れ幅が限りなく大きくなります）".into())));
    }
    let c = waved_closed(f, x, a, b, &real).filter(|c| c.positive.is_empty() && c.nonzero.is_empty())?;
    Some(Ok(c.value))
}
