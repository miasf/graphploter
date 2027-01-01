//! 特殊関数で書ける定積分と無限級数の閉じた形（検算 q11）。等式の判定（`claim.rs`）が、数値では合っているのに示せなかったときに使う。
//!
//! - $\int_0^{\pi/2}(1-m\sin^2\theta)^{\mp\frac12}d\theta=K(m),\,E(m)$（$\cos$ でも、係数が掛かっていても、$[0,\pi]$・$[0,2\pi]$ でも。$m<1$）
//! - $\int_a^be^{-ct^2}dt=\frac12\sqrt{\frac\pi c}\left(\operatorname{erf}(\sqrt c\,b)-\operatorname{erf}(\sqrt c\,a)\right)$（$c>0$。端は ±∞ でもよい）
//! - $\int_a^b\frac{\ln(1-ct)}tdt=\operatorname{Li}_2(ca)-\operatorname{Li}_2(cb)$（$ca,cb\le1$）
//! - $\int_0^\infty\frac{x^{s-1}}{e^{cx}-1}dx=\Gamma(s)\zeta(s)c^{-s}$・$\int_0^\infty\frac{\ln x}{x^2+c}dx=\frac{\pi\ln c}{4\sqrt c}$・$\sum\binom{2k}kr^k=\frac1{\sqrt{1-4r}}$
//! - $\int_0^{\pi/2}\ln\sin x\,dx=-\frac\pi2\ln2$・$\int_0^\pi\ln(p+q\cos x)\,dx=\pi\ln\frac{p+\sqrt{p^2-q^2}}2$（[`log_trig`]）
//! - $\int_a^b(t-a)^p(b-t)^qdt=(b-a)^{p+q+1}\frac{\Gamma(p+1)\Gamma(q+1)}{\Gamma(p+q+2)}$（$p,q>-1$ の分数。$\int_0^1\frac{dt}{\sqrt{t(1-t)}}=\pi$）
//! - $0^{ck+d}$ の入った級数は、指数が 0 の項だけ（べき級数の中心での値 $J_0(0)=1$）
//! - $\sum_{k\ge1}\frac{r^k}{k^s}=\operatorname{Li}_s(r)$（$\lvert r\rvert\le1$ の実数、$s\ge2$）
//! - $\sum_{k\ge0}\frac{x^k}{k!\,(k+n)!}=\lvert x\rvert^{-n/2}I_n(2\sqrt x)$（$x<0$ なら $J_n(2\sqrt{-x})$）
//!
//! どれも、被積分関数の形から $m$・$c$ を式のまま読む。形が違えば何も言わない

use super::convert::Converter;
use super::num::{self, Rat};
use super::term::{add, call, div, mul, neg, pow, sub, Atom, Term};
use super::{separation, solve};
use crate::eval::Params;
use crate::functions::Func;
use crate::parser::Expr;
use std::cell::RefCell;

/// 積分の端
enum End {
    At(Term),
    /// ±∞
    Far(i64),
}

fn end(c: &mut Converter, e: &Expr) -> Option<End> {
    match e.infinity_sign() {
        Some(s) => Some(End::Far(s.into())),
        None => c.term(e).ok().filter(Term::is_number).map(End::At),
    }
}

/// 定数倍と、変数の入った因子
fn split(f: &Term, x: &str) -> (Term, Vec<Term>) {
    let all = if let Term::Mul(v) = f { v.clone() } else { vec![f.clone()] };
    let (moving, fixed): (Vec<Term>, Vec<Term>) = all.into_iter().partition(|t| super::infinite_sum::has(t, x));
    (mul(fixed), moving)
}

/// $\int_a^bC\,e^{-cx^2}dx$
fn gaussian(f: &Term, x: &str, a: &End, b: &End) -> Option<Term> {
    let (front, moving) = split(f, x);
    let [Term::Pow(base, e)] = moving.as_slice() else { return None };
    if **base != Term::Atom(Atom::E) {
        return None;
    }
    let v = solve::poly_in(e, x)?;
    let [c0, c1, c2] = v.as_slice() else { return None };
    let c = neg(c2.clone());
    if !c1.is_zero() || !c.is_number() || super::values::real_sign(&c) != Some(1) {
        return None;
    }
    let root = pow(c.clone(), Term::rat(1, 2));
    let erf = |e: &End| match e {
        End::At(t) => call(Func::Erf, vec![mul(vec![root.clone(), t.clone()])]),
        End::Far(s) => Term::int(*s),
    };
    let size = mul(vec![Term::rat(1, 2), pow(Term::Atom(Atom::Pi), Term::rat(1, 2)), pow(root.clone(), Term::int(-1))]);
    Some(mul(vec![front, pow(Term::Atom(Atom::E), c0.clone()), size, sub(erf(b), erf(a))]))
}

/// $\int_a^bC(t-a)^p(b-t)^qdt$（ベータ関数）
fn beta(f: &Term, x: &str, a: &End, b: &End) -> Option<Term> {
    let (End::At(a), End::At(b)) = (a, b) else { return None };
    let same = |s: &Term, t: &Term| super::commands::expand(&sub(s.clone(), t.clone())).is_zero();
    let long = sub(b.clone(), a.clone());
    if separation::real_sign(&long) != Some(1) {
        return None;
    }
    let (front, moving) = split(f, x);
    let mut out = vec![front];
    let (mut p, mut q) = (Rat::ZERO, Rat::ZERO);
    for t in moving {
        let (base, e) = match &t {
            Term::Pow(b, e) => ((**b).clone(), e.as_rat()?.clone()),
            t => (t.clone(), Rat::ONE),
        };
        // 積の分数乗 (t(1−t))^{-1/2} も、多項式として
        let v = solve::poly_in(&super::commands::expand(&base), x)?;
        // 正の数 × (t−a)^e (b−t)^e の形に。符号が逆なら、整数乗だけ
        let scale = match v.as_slice() {
            [c0, c1] => {
                let root = div(neg(c0.clone()), c1.clone());
                if same(&root, a) {
                    p += e.clone();
                    c1.clone()
                } else if same(&root, b) {
                    q += e.clone();
                    neg(c1.clone())
                } else {
                    return None;
                }
            }
            [c0, c1, c2] if same(&div(c0.clone(), c2.clone()), &mul(vec![a.clone(), b.clone()])) && same(&div(neg(c1.clone()), c2.clone()), &add(vec![a.clone(), b.clone()])) => {
                p += e.clone();
                q += e.clone();
                neg(c2.clone())
            }
            _ => return None,
        };
        if !e.is_int() && separation::real_sign(&scale) != Some(1) {
            return None;
        }
        out.push(pow(scale, Term::Num(e)));
    }
    if p <= -Rat::ONE || q <= -Rat::ONE {
        return None;
    }
    let gamma = |r: Rat| call(Func::Gamma, vec![Term::Num(r)]);
    let (one, two) = (Rat::ONE, Rat::from(num::Int::from(2)));
    out.push(pow(long, Term::Num(p.clone() + q.clone() + one.clone())));
    out.push(gamma(p.clone() + one.clone()));
    out.push(gamma(q.clone() + one));
    out.push(pow(gamma(p + q + two), Term::int(-1)));
    Some(mul(out))
}

/// $0^{ck+d}$ の因子のある級数: 指数が 0 の項だけが残る
fn single_term(t: &Term, k: &str, lo: i64) -> Option<Term> {
    let factors = if let Term::Mul(v) = t { v.clone() } else { vec![t.clone()] };
    let power = factors.iter().find_map(|f| match f {
        Term::Pow(b, e) if b.is_zero() => super::infinite_sum::linear_in(e, k),
        _ => None,
    })?;
    let whole = |t: &Term| num::as_int(t.as_rat()?).and_then(|v| i64::try_from(&v).ok());
    let (c, d) = (whole(&power.0)?, whole(&power.1)?);
    // 負の指数の項があれば、値が無い
    if c <= 0 || c.checked_mul(lo)?.checked_add(d)? < 0 {
        return None;
    }
    if c * lo + d != 0 {
        return Some(Term::zero());
    }
    let rest = mul(factors.into_iter().filter(|f| !matches!(f, Term::Pow(b, _) if b.is_zero())).collect());
    super::diff::subst_checked(&rest, k, &Term::int(lo)).ok().filter(|t| t.is_number() && !t.has_division_by_zero())
}

/// $\int_0^{k\pi/2}C\,(p+q\sin^2x)^{\pm\frac12}dx$
fn elliptic(f: &Term, x: &str, a: &End, b: &End) -> Option<Term> {
    let (End::At(a), End::At(b)) = (a, b) else { return None };
    // 0 から π/2 の整数倍までの長さ
    let quarters = |t: &Term| num::as_int(&(super::values::as_pi_multiple(t)? * Rat::from(num::Int::from(2)))).and_then(|k| i64::try_from(&k).ok());
    let times = quarters(b)? - quarters(a)?;
    let (front, moving) = split(f, x);
    let [Term::Pow(base, e)] = moving.as_slice() else { return None };
    let half = Rat::from_parts(num::Int::ONE, num::Nat::from(2u8));
    let q = e.as_rat()?;
    let second = if *q == half { true } else if *q == -half { false } else { return None };
    // sin² を文字 s に、cos² を 1 − s に
    let s = Term::Sym("#s".into());
    let open = |t: &Term| -> Term {
        fn go(t: &Term, x: &str, s: &Term) -> Term {
            match t {
                Term::Add(v) => add(v.iter().map(|t| go(t, x, s)).collect()),
                Term::Mul(v) => mul(v.iter().map(|t| go(t, x, s)).collect()),
                Term::Pow(b, e) if e.as_rat() == Some(&Rat::from(num::Int::from(2))) => match &**b {
                    Term::Fn(Func::Sin, v) if v.as_slice() == [Term::Sym(x.into())] => s.clone(),
                    Term::Fn(Func::Cos, v) if v.as_slice() == [Term::Sym(x.into())] => sub(Term::one(), s.clone()),
                    _ => t.clone(),
                },
                _ => t.clone(),
            }
        }
        super::commands::expand(&go(t, x, &s))
    };
    let inner = open(base);
    if super::infinite_sum::has(&inner, x) {
        return None;
    }
    let v = solve::poly_in(&inner, "#s")?;
    let [p, q] = v.as_slice() else { return None };
    // p(1 − m sin²x)
    let m = neg(div(q.clone(), p.clone()));
    let fine = separation::real_sign(p) == Some(1) && separation::real_sign(&sub(Term::one(), m.clone()))? == 1;
    if !fine {
        return None;
    }
    let size = pow(p.clone(), if second { Term::rat(1, 2) } else { Term::rat(-1, 2) });
    Some(mul(vec![front, size, Term::int(times), call(if second { Func::EllipticE } else { Func::EllipticK }, vec![m])]))
}

/// $\int_0^\infty C\frac{\ln x}{x^2+c}dx=\frac{\pi\ln c}{4\sqrt c}C$（$x\mapsto\frac cx$ の対称から。$c>0$）
fn symmetric_logarithm(f: &Term, x: &str, a: &End, b: &End) -> Option<Term> {
    let (End::At(a), End::Far(1)) = (a, b) else { return None };
    let (front, moving) = split(f, x);
    let own = Term::Sym(x.into());
    let [p, q] = moving.as_slice() else { return None };
    let (log, low) = if matches!(p, Term::Fn(Func::Ln, _)) { (p, q) } else { (q, p) };
    let Term::Pow(base, e) = low else { return None };
    if !a.is_zero() || *log != Term::Fn(Func::Ln, vec![own]) || e.as_rat() != Some(&-Rat::ONE) {
        return None;
    }
    let v = solve::poly_in(base, x)?;
    let [c0, c1, c2] = v.as_slice() else { return None };
    let c = div(c0.clone(), c2.clone());
    if !c1.is_zero() || separation::real_sign(&c)? != 1 {
        return None;
    }
    Some(mul(vec![front, pow(c2.clone(), Term::int(-1)), Term::rat(1, 4), Term::Atom(Atom::Pi), call(Func::Ln, vec![c.clone()]), pow(c, Term::rat(-1, 2))]))
}

/// 対数の中が三角関数の定積分:
///
/// | 中身 | 範囲 | 値 |
/// |---|---|---|
/// | $\ln(p+q\cos x)$（$p\ge\lvert q\rvert$） | $[0,\pi]$・$[0,2\pi]$ | $\pi\ln\frac{p+\sqrt{p^2-q^2}}2$・その 2 倍 |
/// | $\ln(q\sin x)$（$q>0$） | $[0,\frac\pi2]$・$[0,\pi]$ | $\frac\pi2\ln\frac q2$・$\pi\ln\frac q2$ |
/// | $\ln(q\cos x)$ | $[0,\frac\pi2]$・$[-\frac\pi2,\frac\pi2]$ | 同じ |
/// | $\ln\tan x$ | $[0,\frac\pi2]$ | $0$ |
/// | $\ln(1+\tan x)$ | $[0,\frac\pi4]$ | $\frac\pi8\ln2$ |
///
/// 中の絶対値は付いていてもよい
fn log_trig(f: &Term, x: &str, a: &End, b: &End) -> Option<Term> {
    if let Term::Add(v) = f {
        return v.iter().map(|t| log_trig(t, x, a, b)).collect::<Option<Vec<_>>>().map(add);
    }
    let (End::At(a), End::At(b)) = (a, b) else { return None };
    let (front, moving) = split(f, x);
    let [Term::Fn(f @ (Func::Ln | Func::Log10), v)] = moving.as_slice() else { return None };
    let inside = match v.as_slice() {
        [Term::Fn(Func::Abs, w)] => w.first()?,
        [w] => w,
        _ => return None,
    };
    let own = Term::Sym(x.into());
    let wave = |g: Func| Term::Fn(g, vec![own.clone()]);
    // 中身を p + q·g(x) に
    let parts = if let Term::Add(v) = inside { v.clone() } else { vec![inside.clone()] };
    let (mut p, mut q, mut which) = (Term::zero(), Term::zero(), None);
    for t in parts {
        if !solve::contains(&t, x) {
            p = add(vec![p, t]);
            continue;
        }
        let (c, rest) = split(&t, x);
        // tan を sin/cos で持つ式も
        let tangent = rest.len() == 2 && rest.contains(&wave(Func::Sin)) && rest.contains(&pow(wave(Func::Cos), Term::int(-1)));
        let g = match rest.as_slice() {
            [Term::Fn(g @ (Func::Sin | Func::Cos | Func::Tan), v)] if *v == [own.clone()] => *g,
            _ if tangent => Func::Tan,
            _ => return None,
        };
        if which.replace(g).is_some() {
            return None;
        }
        q = add(vec![q, c]);
    }
    let pi = Term::Atom(Atom::Pi);
    let at = |t: &Term, n: i64, d: u64| sub(t.clone(), mul(vec![Term::rat(n, d), pi.clone()])).is_zero();
    let sign = |t: &Term| if t.is_zero() { Some(0) } else { super::values::real_sign(t) };
    let ln = |t: Term| call(*f, vec![t]);
    let value = match which? {
        Func::Tan if p.is_zero() && q.is_one() && a.is_zero() && at(b, 1, 2) => Term::zero(),
        Func::Tan if p.is_one() && q.is_one() && a.is_zero() && at(b, 1, 4) => mul(vec![Term::rat(1, 8), pi.clone(), ln(Term::int(2))]),
        g @ (Func::Sin | Func::Cos) if p.is_zero() => {
            let quarters = match g {
                _ if a.is_zero() && at(b, 1, 2) => 1,
                Func::Sin if a.is_zero() && at(b, 1, 1) => 2,
                Func::Cos if at(a, -1, 2) && at(b, 1, 2) => 2,
                _ => return None,
            };
            if sign(&q)? != 1 {
                return None;
            }
            mul(vec![Term::rat(quarters, 2), pi.clone(), ln(mul(vec![Term::rat(1, 2), q.clone()]))])
        }
        g @ (Func::Sin | Func::Cos) => {
            let halves = match g {
                Func::Cos if a.is_zero() && at(b, 1, 1) => 1,
                _ if a.is_zero() && at(b, 2, 1) || at(a, -1, 1) && at(b, 1, 1) => 2,
                _ => return None,
            };
            let under = sub(mul(vec![p.clone(), p.clone()]), mul(vec![q.clone(), q.clone()]));
            if sign(&p)? != 1 || sign(&under)? < 0 {
                return None;
            }
            let root = if under.is_zero() { Term::zero() } else { pow(under, Term::rat(1, 2)) };
            mul(vec![Term::int(halves), pi.clone(), ln(mul(vec![Term::rat(1, 2), add(vec![p.clone(), root])]))])
        }
        _ => return None,
    };
    Some(mul(vec![front, value]))
}

/// $\int_0^\infty C\frac{x^{s-1}}{e^{cx}\mp1}dx=C\,\Gamma(s)\zeta(s)c^{-s}$（$+$ なら $(1-2^{1-s})$ 倍。$c>0$、$s>1$）
fn planck(f: &Term, x: &str, a: &End, b: &End) -> Option<Term> {
    let (End::At(a), End::Far(1)) = (a, b) else { return None };
    let (front, moving) = split(f, x);
    let own = Term::Sym(x.into());
    let (mut s, mut low) = (Rat::ONE, None);
    for t in moving {
        match &t {
            Term::Sym(_) => s += Rat::ONE,
            Term::Pow(b, e) if **b == own => s += e.as_rat()?,
            Term::Pow(b, e) if e.as_rat() == Some(&-Rat::ONE) && low.is_none() => low = Some((**b).clone()),
            _ => return None,
        }
    }
    let Term::Add(v) = low? else { return None };
    let [Term::Pow(base, e), one] = v.as_slice() else { return None };
    let sign = num::as_int(one.as_rat()?).and_then(|k| i64::try_from(&k).ok()).filter(|k| k.abs() == 1)?;
    let c = solve::poly_in(e, x)?;
    if !a.is_zero() || **base != Term::Atom(Atom::E) || c.len() != 2 || !c[0].is_zero() || super::values::real_sign(&c[1])? != 1 || s <= Rat::ONE {
        return None;
    }
    let s = Term::Num(s);
    let eta = if sign > 0 { sub(Term::one(), pow(Term::int(2), sub(Term::one(), s.clone()))) } else { Term::one() };
    Some(mul(vec![front, eta, call(Func::Gamma, vec![s.clone()]), call(Func::Zeta, vec![s.clone()]), pow(c[1].clone(), neg(s))]))
}

/// $\int_a^bC\,\frac{\ln(1-cx)}xdx$
fn dilogarithm(f: &Term, x: &str, a: &End, b: &End) -> Option<Term> {
    let (End::At(a), End::At(b)) = (a, b) else { return None };
    let (front, moving) = split(f, x);
    let own = Term::Sym(x.into());
    let inverse = |t: &Term| matches!(t, Term::Pow(b, e) if **b == own && e.as_rat() == Some(&-Rat::ONE));
    let u = match moving.as_slice() {
        [Term::Fn(Func::Ln, v), t] | [t, Term::Fn(Func::Ln, v)] if inverse(t) => v.first()?,
        _ => return None,
    };
    let v = solve::poly_in(u, x)?;
    let [one, c] = v.as_slice() else { return None };
    if !one.is_one() || !c.is_number() {
        return None;
    }
    let at = |t: &Term| {
        let w = mul(vec![neg(c.clone()), t.clone()]);
        let fine = separation::real_sign(&sub(Term::one(), w.clone())).is_some_and(|s| s >= 0);
        fine.then(|| Term::Fn(Func::Polylog, vec![Term::int(2), w]))
    };
    Some(mul(vec![front, sub(at(a)?, at(b)?)]))
}

/// $\sum_{k\ge lo}t$
fn series(t: &Term, k: &str, lo: i64) -> Option<Term> {
    if !(0..=200).contains(&lo) {
        return None;
    }
    let (c, r, rest) = super::infinite_sum::split_geometric(t, k);
    if !r.is_number() || !c.is_number() || !separation::algebraic(&r) {
        return None;
    }
    let head = |f: &dyn Fn(i64) -> Term, from: i64| neg(add((from..lo).map(f).collect()));
    let factors = if let Term::Mul(v) = &rest { v.clone() } else { vec![rest.clone()] };
    // Σ C(2k,k) r^k = 1/√(1−4r)（|r| < 1/4）
    if let [Term::Fn(Func::NCr, v)] = factors.as_slice() {
        let own = Term::Sym(k.into());
        let four = |s: i64| separation::real_sign(&add(vec![Term::one(), mul(vec![Term::int(4 * s), r.clone()])]));
        if lo != 0 || *v != vec![mul(vec![Term::int(2), own.clone()]), own] || four(1)? != 1 || four(-1)? != 1 {
            return None;
        }
        return Some(mul(vec![c, pow(sub(Term::one(), mul(vec![Term::int(4), r])), Term::rat(-1, 2))]));
    }
    // 1/Γ(k+1)・1/Γ(k+n+1)
    let shift = |t: &Term| -> Option<(i64, i64)> {
        let Term::Pow(b, e) = t else { return None };
        let Term::Fn(Func::Gamma, v) = &**b else { return None };
        let (a, b) = super::infinite_sum::linear_in(v.first()?, k)?;
        let times = num::as_int(e.as_rat()?).and_then(|m| i64::try_from(&-m).ok())?;
        let b = num::as_int(b.as_rat()?).and_then(|b| i64::try_from(&b).ok())?;
        (a.is_one() && times > 0).then_some((b - 1, times))
    };
    if let Some(v) = factors.iter().map(shift).collect::<Option<Vec<_>>>() {
        let n = match v.as_slice() {
            [(0, 2)] => 0,
            [(0, 1), (n, 1)] | [(n, 1), (0, 1)] if *n > 0 => *n,
            _ => return None,
        };
        let sign = separation::real_sign(&r)?;
        let size = if sign < 0 { neg(r.clone()) } else { r.clone() };
        let root = pow(size.clone(), Term::rat(1, 2));
        let f = Term::Fn(if sign < 0 { Func::BesselJ } else { Func::BesselI }, vec![Term::int(n), mul(vec![Term::int(2), root.clone()])]);
        let fact = |m: i64| call(Func::Gamma, vec![Term::int(m + 1)]);
        let first = head(&|m| div(pow(r.clone(), Term::int(m)), mul(vec![fact(m), fact(m + n)])), 0);
        return (sign != 0).then(|| mul(vec![c, add(vec![mul(vec![pow(root, Term::int(-n)), f]), first])]));
    }
    // 1/k^s
    let [Term::Pow(b, e)] = factors.as_slice() else { return None };
    let s = num::as_int(e.as_rat()?).and_then(|m| i64::try_from(&-m).ok()).filter(|s| (2..=60).contains(s))?;
    let one = separation::real_sign(&sub(Term::one(), mul(vec![r.clone(), r.clone()])))?;
    if **b != Term::Sym(k.into()) || lo < 1 || one < 0 {
        return None;
    }
    let first = head(&|m| div(pow(r.clone(), Term::int(m)), pow(Term::int(m), Term::int(s))), 1);
    Some(mul(vec![c, add(vec![Term::Fn(Func::Polylog, vec![Term::int(s), r.clone()]), first])]))
}

/// 式 `e` の中の、上の形の積分・級数を閉じた形にした数の式。1 つも無いか、読めない積分・和が残れば None
pub(crate) fn opened(e: &Expr, params: &Params) -> Option<Term> {
    let defs = crate::expand::current_defs();
    let held: RefCell<Vec<(String, Term)>> = RefCell::default();
    let rest = e.rewrite(&|x| {
        let Expr::Binder { op, var, args, body } = x else { return None };
        let [lo, hi] = args.as_slice() else { return None };
        let endless = op == "sum" && hi.infinity_sign() == Some(1);
        if op != "int" && !endless {
            return None;
        }
        let mut c = Converter::new(&defs, params);
        let (a, b) = (end(&mut c, lo)?, end(&mut c, hi)?);
        let f = c.term_with(vec![(var.clone(), Term::Sym(var.clone()))], body).ok()?;
        let value = if endless {
            let End::At(from) = &a else { return None };
            let from = i64::try_from(&num::as_int(from.as_rat()?)?).ok()?;
            single_term(&f, var, from).or_else(|| series(&f, var, from))?
        } else {
            gaussian(&f, var, &a, &b).or_else(|| beta(&f, var, &a, &b)).or_else(|| elliptic(&f, var, &a, &b)).or_else(|| dilogarithm(&f, var, &a, &b)).or_else(|| symmetric_logarithm(&f, var, &a, &b)).or_else(|| log_trig(&f, var, &a, &b)).or_else(|| planck(&f, var, &a, &b))?
        };
        let mut held = held.borrow_mut();
        let name = format!("#int{}", held.len());
        held.push((name.clone(), value));
        Some(Expr::Var(name))
    });
    let held = held.into_inner();
    if held.is_empty() {
        return None;
    }
    Converter::new(&defs, params).term_with(held, &rest).ok().filter(Term::is_number)
}
