//! 文字の入った定積分のうち、文字の式で書けるもの（[`super::each_letter`] の部品）。
//!
//! - **ガンマ**: $\int_0^\infty Cx^{p}e^{-cx^r}dx=\frac Crc^{-\frac{p+1}r}\Gamma\left(\frac{p+1}r\right)$（$c>0$、$p+1>0$）
//! - **ベータ**: $\int_0^1Cx^p(1-x)^qdx=C\frac{\Gamma(p+1)\Gamma(q+1)}{\Gamma(p+q+2)}$（$p+1>0$、$q+1>0$）
//! - **累乗**: $\int_\alpha^\beta Cx^pdx=C\frac{\beta^{p+1}-\alpha^{p+1}}{p+1}$（$p+1\ne0$。端が 0・∞ なら $p+1$ の符号も見る）
//! - **相似変換**: $x=a^ku$ と置くと $a$ が $a^m$ だけになるもの。$\int_{-\infty}^\infty\frac{dx}{x^2+a^2}=a^{-1}\int_{-\infty}^\infty\frac{du}{u^2+1}$
//!
//! 条件（$p+1>0$ など）は、文字の範囲の**どこでも**成り立つと分かるときだけ使う。

use super::each_letter::Letter;
use crate::eval::Params;
use crate::exact::assume::{sign, Assumptions, Props, Sign};
use crate::exact::convert::Converter;
use crate::exact::diff::subst_checked;
use crate::exact::num::{self, Rat};
use crate::exact::term::{add, call, mul, neg, pow, Atom, Term};
use crate::exact::{ball, circle::uses, vanish};
use crate::functions::Func;
use crate::parser::{BinOp, Expr};

/// 計算の中での、$a=s^2$ の s
const ROOT: &str = "#s";

/// 1 次式 `t` の、文字の範囲での符号（どこでも正なら 1、どこでも負なら −1）
fn sign_everywhere(t: &Term, letters: &[Letter]) -> Option<i32> {
    let t = crate::exact::commands::expand(t);
    let parts = if let Term::Add(v) = t { v } else { vec![t] };
    // 下限と上限（None は無限大）と、その値をとるか
    let (mut lo, mut hi) = (Some((Rat::ZERO, true)), Some((Rat::ZERO, true)));
    let plus = |a: &mut Option<(Rat, bool)>, b: Option<(Rat, bool)>| {
        *a = match (a.take(), b) {
            (Some((p, c)), Some((q, d))) => Some((p + q, c && d)),
            _ => None,
        };
    };
    for p in parts {
        let (c, rest) = crate::exact::term::split_coeff(&p);
        if rest.is_one() {
            plus(&mut lo, Some((c.clone(), true)));
            plus(&mut hi, Some((c, true)));
            continue;
        }
        let Term::Sym(n) = &rest else { return None };
        let l = letters.iter().find(|l| l.name == *n)?;
        let end = |e: &super::pointwise::End| -> Option<Option<(Rat, bool)>> {
            match e {
                None => Some(None),
                Some((t, shut)) => Some(Some((t.as_rat()?.clone() * &c, *shut))),
            }
        };
        let (mut a, mut b) = (end(&l.lo)?, end(&l.hi)?);
        if num::sign(&c) < 0 {
            std::mem::swap(&mut a, &mut b);
        }
        plus(&mut lo, a);
        plus(&mut hi, b);
    }
    let zero = |q: &Rat| num::sign(q) == 0;
    if lo.is_some_and(|(q, shut)| num::sign(&q) > 0 || zero(&q) && !shut) {
        return Some(1);
    }
    hi.is_some_and(|(q, shut)| num::sign(&q) < 0 || zero(&q) && !shut).then_some(-1)
}

/// 積の因子を、$C\,x^p\,(1-x)^q\,e^{-cx^r}$ に分ける
struct Parts {
    front: Term,
    power: Term,
    other: Term,
    rate: Option<(Term, Rat)>,
}

fn parts(t: &Term, x: &str) -> Option<Parts> {
    let factors = if let Term::Mul(v) = t { v.clone() } else { vec![t.clone()] };
    let own = Term::Sym(x.into());
    let rest = add(vec![Term::one(), neg(own.clone())]);
    let (mut front, mut power, mut other, mut rate) = (Vec::new(), Vec::new(), Vec::new(), None);
    for f in factors {
        let (base, index) = if let Term::Pow(b, e) = &f { ((**b).clone(), (**e).clone()) } else { (f.clone(), Term::one()) };
        if !uses(&f, x) {
            front.push(f);
        } else if base == own && !uses(&index, x) {
            power.push(index);
        } else if base == rest && !uses(&index, x) {
            other.push(index);
        } else if base == Term::Atom(Atom::E) && rate.is_none() {
            let inner = if let Term::Mul(v) = &index { v.clone() } else { vec![index.clone()] };
            let (with, without): (Vec<Term>, Vec<Term>) = inner.into_iter().partition(|t| uses(t, x));
            let r = match with.as_slice() {
                [t] if *t == own => Rat::ONE,
                [Term::Pow(b, e)] if **b == own => e.as_rat()?.clone(),
                _ => return None,
            };
            if num::sign(&r) <= 0 {
                return None;
            }
            rate = Some((neg(mul(without)), r));
        } else {
            return None;
        }
    }
    Some(Parts { front: mul(front), power: add(power), other: add(other), rate })
}

fn assumed(letters: &[Letter], props: &[Props]) -> Assumptions {
    let mut a = Assumptions::new();
    for (l, p) in letters.iter().zip(props) {
        a.set(&l.name, *p);
    }
    a
}

/// 定積分の値を、文字の式で（ガンマ・ベータ・累乗）
pub(super) fn closed(e: &Expr, letters: &[Letter], props: &[Props], params: &Params) -> Option<Term> {
    let Expr::Binder { op, var, args, body } = e else { return None };
    let [lo, hi] = args.as_slice() else { return None };
    if op != "int" || letters.iter().any(|l| l.name == *var) {
        return None;
    }
    let defs = crate::expand::current_defs();
    let read = |e: &Expr, inner: bool| {
        let mut c = Converter::new(&defs, params);
        for (l, p) in letters.iter().zip(props) {
            c.hold(&l.name, Term::Sym(l.name.clone()), *p);
        }
        if inner {
            c.hold(var, Term::Sym(var.clone()), Props::POSITIVE);
        }
        c.term(e).ok()
    };
    // 下の端は 0 以上の数、上の端はそれより大きい数か ∞
    let a = read(lo, false)?.as_rat()?.clone();
    let b = if hi.infinity_sign() == Some(1) { None } else { Some(read(hi, false)?.as_rat()?.clone()) };
    if num::sign(&a) < 0 || b.as_ref().is_some_and(|b| num::sign(&(b.clone() - &a)) <= 0) {
        return None;
    }
    let whole = crate::exact::commands::expand(&read(body, true)?);
    let one = |t: &Term| one_part(t, var, &a, b.as_ref(), letters, props);
    one(&read(body, true)?).or_else(|| if let Term::Add(v) = &whole { v.iter().map(one).collect::<Option<Vec<_>>>().map(add) } else { one(&whole) })
}

fn one_part(t: &Term, x: &str, a: &Rat, b: Option<&Rat>, letters: &[Letter], props: &[Props]) -> Option<Term> {
    let p = parts(t, x)?;
    let up = add(vec![p.power.clone(), Term::one()]);
    let positive = |t: &Term| sign_everywhere(t, letters) == Some(1);
    let gamma = |t: Term| call(Func::Gamma, vec![t]);
    let from_zero = num::sign(a) == 0;
    if let Some((c, r)) = &p.rate {
        if !from_zero || b.is_some() || !p.other.is_zero() || !positive(&up) || sign(c, &assumed(letters, props)) != Sign::Pos {
            return None;
        }
        let k = mul(vec![up, Term::Num(Rat::ONE / r)]);
        return Some(mul(vec![p.front, Term::Num(Rat::ONE / r), pow(c.clone(), neg(k.clone())), gamma(k)]));
    }
    if !p.other.is_zero() {
        let second = add(vec![p.other.clone(), Term::one()]);
        if !from_zero || b != Some(&Rat::ONE) || !positive(&up) || !positive(&second) {
            return None;
        }
        let all = add(vec![up.clone(), second.clone()]);
        return Some(mul(vec![p.front, gamma(up), gamma(second), pow(gamma(all), Term::int(-1))]));
    }
    let way = sign_everywhere(&up, letters)?;
    // 端の 0 では p+1 > 0、端の ∞ では p+1 < 0
    if from_zero && way < 0 || b.is_none() && way > 0 {
        return None;
    }
    let at = |q: &Rat| if *q == Rat::ONE { Term::one() } else { pow(Term::Num(q.clone()), up.clone()) };
    let top = b.map_or(Term::zero(), at);
    let bottom = if from_zero { Term::zero() } else { at(a) };
    Some(mul(vec![p.front, add(vec![top, neg(bottom)]), pow(up, Term::int(-1))]))
}

/// 相似変換 $x=a^ku$ で、正の文字 `a` を積分の外へ
pub(super) fn scaled(e: &Expr, a: &str, letters: &[Letter], props: &[Props], params: &Params) -> Option<Expr> {
    let Expr::Binder { op, var, args, body } = e else { return None };
    let [lo, hi] = args.as_slice() else { return None };
    if op != "int" || !e.uses_var(a) || letters.iter().any(|l| l.name == *var) {
        return None;
    }
    let defs = crate::expand::current_defs();
    let at_one = |e: &Expr| e.substitute(&|v| (v == a).then_some(Expr::Num(1.0)));
    let raised = |e: &Expr| e.substitute(&|v| (v == a).then(|| power(Expr::Var(ROOT.into()), 2.0)));
    let read = |e: &Expr| {
        let mut c = Converter::new(&defs, params);
        for (l, p) in letters.iter().zip(props).filter(|(l, _)| l.name != a) {
            c.hold(&l.name, Term::Sym(l.name.clone()), *p);
        }
        c.hold(ROOT, Term::Sym(ROOT.into()), Props::POSITIVE);
        c.hold(var, Term::Sym(var.clone()), Props::REAL);
        c.term(e).ok().filter(|t| !t.has_division_by_zero())
    };
    let mut known = assumed(letters, props);
    known.set(ROOT, Props::POSITIVE);
    known.set(var, Props::REAL);
    let same = |p: Term, q: Term| p == q || matches!(vanish::decide(&crate::exact::commands::expand(&add(vec![p, neg(q)])), &known, &[], &Params::new()), vanish::Zero::Always(false));
    let g = read(&at_one(body))?;
    let root = Term::Sym(ROOT.into());
    for j in [2i64, -2, 1, -1, 4] {
        let size = pow(root.clone(), Term::int(j));
        let end = |e: &Expr| e.infinity_sign().is_some() || matches!((read(&raised(e)), read(&at_one(e))), (Some(p), Some(q)) if same(p.clone(), mul(vec![q.clone(), size.clone()])));
        if !end(lo) || !end(hi) {
            continue;
        }
        let moved = body.substitute(&|v| (v == var).then(|| Expr::Bin(BinOp::Mul, Box::new(power(Expr::Var(ROOT.into()), j as f64)), Box::new(Expr::Var(var.clone())))));
        let Some(h) = read(&raised(&moved)) else { continue };
        let h = mul(vec![pulled(&h), size.clone()]);
        // s の指数を、数を入れて見当を付ける
        let ratio = |s: i64, u: Rat| -> Option<f64> {
            let put = |t: &Term| -> Option<f64> {
                let mut t = subst_checked(t, ROOT, &Term::int(s)).ok()?;
                t = subst_checked(&t, var, &Term::Num(u.clone())).ok()?;
                for (l, k) in letters.iter().filter(|l| l.name != a).zip(1i64..) {
                    t = subst_checked(&t, &l.name, &Term::int(k)).ok()?;
                }
                Some(ball::value(&t, 64).ok()?.to_f64().0)
            };
            Some((put(&h)? / put(&g)?).abs().ln() / (s as f64).ln())
        };
        let Some(m) = [Rat::ONE / Rat::from(3), Rat::from(2)].into_iter().find_map(|u| ratio(3, u).filter(|m| m.is_finite())) else { continue };
        let k = m.round();
        if (m - k).abs() > 1e-9 || k.abs() > 40.0 || !same(h.clone(), mul(vec![g.clone(), pow(root.clone(), Term::int(k as i64))])) {
            continue;
        }
        let rest = Expr::Binder { op: op.clone(), var: var.clone(), args: vec![at_one(lo), at_one(hi)], body: Box::new(at_one(body)) };
        let half = Expr::Bin(BinOp::Div, Box::new(Expr::Num(k)), Box::new(Expr::Num(2.0)));
        return Some(Expr::Bin(BinOp::Mul, Box::new(Expr::Bin(BinOp::Pow, Box::new(Expr::Var(a.into())), Box::new(half))), Box::new(rest)));
    }
    None
}

/// 累乗の底から、$s>0$ の累乗をくくり出す: $\sqrt{s^4-s^4u^2}=s^2\sqrt{1-u^2}$
fn pulled(t: &Term) -> Term {
    match t {
        Term::Add(v) => add(v.iter().map(pulled).collect()),
        Term::Mul(v) => mul(v.iter().map(pulled).collect()),
        Term::Pow(b, e) if uses(b, ROOT) && !matches!(&**b, Term::Sym(_)) => {
            let open = crate::exact::commands::expand(b);
            let parts = if let Term::Add(v) = &open { v.clone() } else { vec![open.clone()] };
            let root = Term::Sym(ROOT.into());
            // 項ごとの s の指数（どれも同じ整数のときだけ）
            let index = |t: &Term| -> Option<Rat> {
                let factors = if let Term::Mul(v) = t { v.clone() } else { vec![t.clone()] };
                let own: Vec<Rat> = factors.iter().filter(|f| uses(f, ROOT)).map(|f| match f {
                    f if *f == root => Some(Rat::ONE),
                    Term::Pow(b, k) if **b == root => k.as_rat().cloned(),
                    _ => None,
                }).collect::<Option<_>>()?;
                match own.as_slice() {
                    [] => Some(Rat::ZERO),
                    [k] => Some(k.clone()),
                    _ => None,
                }
            };
            let Some(d) = index(&parts[0]).filter(|d| num::sign(d) != 0 && parts.iter().all(|p| index(p).as_ref() == Some(d))) else { return t.clone() };
            let less = pow(root.clone(), Term::Num(-d.clone()));
            let rest = add(parts.iter().map(|p| mul(vec![p.clone(), less.clone()])).collect());
            mul(vec![pow(root, mul(vec![Term::Num(d), (**e).clone()])), pow(rest, (**e).clone())])
        }
        t => t.clone(),
    }
}

/// 引数の差が整数のガンマ関数を、いちばん小さい引数のものにそろえる: $\Gamma(a+1)=a\,\Gamma(a)$
pub(super) fn level(t: &Term) -> Term {
    /// 引数を、数でない部分と数に
    fn split(u: &Term) -> (Term, Rat) {
        let u = crate::exact::commands::expand(u);
        let parts = if let Term::Add(v) = u { v } else { vec![u] };
        let (numbers, rest): (Vec<Term>, Vec<Term>) = parts.into_iter().partition(|p| p.as_rat().is_some());
        (add(rest), numbers.iter().filter_map(Term::as_rat).fold(Rat::ZERO, |a, b| a + b))
    }
    fn walk(t: &Term, f: &mut dyn FnMut(&Term) -> Option<Term>) -> Term {
        if let Some(n) = f(t) {
            return n;
        }
        match t {
            Term::Add(v) => add(v.iter().map(|t| walk(t, f)).collect()),
            Term::Mul(v) => mul(v.iter().map(|t| walk(t, f)).collect()),
            Term::Pow(b, e) => pow(walk(b, f), walk(e, f)),
            t => t.clone(),
        }
    }
    let mut seen: Vec<(Term, Rat)> = Vec::new();
    walk(t, &mut |t| {
        if let Term::Fn(Func::Gamma, a) = t {
            seen.push(split(a.first()?));
        }
        None
    });
    walk(t, &mut |t| {
        let Term::Fn(Func::Gamma, a) = t else { return None };
        let (rest, c) = split(a.first()?);
        if rest.is_zero() {
            return None;
        }
        // 差が整数の仲間の中の、いちばん小さいもの
        let steps = seen.iter().filter(|(r, _)| *r == rest).filter_map(|(_, d)| num::as_int(&(c.clone() - d)).and_then(|k| i64::try_from(k).ok())).max()?;
        if !(1..=20).contains(&steps) {
            return None;
        }
        let low = c - Rat::from(steps);
        let at = |k: i64| add(vec![rest.clone(), Term::Num(low.clone() + Rat::from(k))]);
        Some(mul((0..steps).map(at).chain([call(Func::Gamma, vec![at(0)])]).collect()))
    })
}

fn power(b: Expr, k: f64) -> Expr {
    Expr::Bin(BinOp::Pow, Box::new(b), Box::new(Expr::Num(k)))
}
