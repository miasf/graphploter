//! 番号が端と中身の両方に入った和・積の極限を、区分求積で定積分にする（文書 33）:
//! $\frac1n\sum_{k=1}^{n}g\left(\frac kn\right)\to\int_0^1g$、$\left(\prod_{k=1}^{n}g\left(\frac kn\right)\right)^{1/n}\to\exp\int_0^1\ln g$。
//!
//! - 中身 $h(k,n)$ が $k$・$n$ について同次（$h(xn,n)=n^{\alpha}h(x,1)$）かを、式の形をたどって決める。だから $\frac1{n+k}$・$\frac n{n^2+k^2}$ も
//!   同じ道で読める。数を入れて比べることはしない
//! - $g(x)=h(x,1)$ が、閉区間で連続（特異点が無い）なときだけ。積は、さらに $g>0$ のとき
//! - 和・積は $n^{\alpha+1}R_n$・$n^{\alpha N}e^{nR_n}$（$R_n\to\int g$・$\int\ln g$）に置き換える。残りの式が、$R_n$ だけの部分と $n$ だけの部分に分かれて、
//!   それぞれに極限があるときだけ答える（$n(R_n-I)$ のような打ち消し合う形は断る）

use super::convert::Converter;
use super::limit::{limit, Lim, Point};
use super::num::{self, Rat};
use super::solve::contains;
use super::term::{add, call, mul, pow, Atom, Term};
use super::{definite, diff, multiple, values, Stop};
use crate::functions::Func;
use crate::parser::Expr;
use std::cell::RefCell;

const R: &str = "#R";
const X: &str = "#x";

fn exp(t: Term) -> Term {
    pow(Term::Atom(Atom::E), t)
}

/// $k$・`n` についての同次の次数。同次でなければ None
fn degree(t: &Term, k: &str, n: &str) -> Option<Rat> {
    if !contains(t, k) && !contains(t, n) {
        return Some(Rat::ZERO);
    }
    let zero = |t: &Term| degree(t, k, n).is_some_and(|d| d.is_zero());
    match t {
        Term::Sym(s) if s == k || s == n => Some(Rat::ONE),
        Term::Add(v) => {
            let d = degree(&v[0], k, n)?;
            v[1..].iter().all(|x| degree(x, k, n).as_ref() == Some(&d)).then_some(d)
        }
        Term::Mul(v) => v.iter().try_fold(Rat::ZERO, |a, x| Some(a + degree(x, k, n)?)),
        Term::Pow(b, e) => match e.as_rat() {
            Some(q) => Some(degree(b, k, n)? * q),
            None => (zero(b) && zero(e)).then_some(Rat::ZERO),
        },
        Term::Fn(_, a) => a.iter().all(zero).then_some(Rat::ZERO),
        _ => None,
    }
}

/// $cn+d$ の $c$ と $d$
fn linear(t: &Term, n: &str) -> Option<(Rat, Rat)> {
    let p = super::poly::to_poly(t, n).filter(|p| p.deg() <= 1)?;
    let at = |k: usize| p.0.get(k).cloned().unwrap_or(Rat::ZERO);
    Some((at(1), at(0)))
}

/// 端と中身に `n` の入った和・積（いちばん外側）
fn folds(body: &Expr, n: &str) -> Vec<Expr> {
    let found = RefCell::new(Vec::new());
    body.rewrite(&|e| match e {
        Expr::Binder { op, args, body, .. } if matches!(op.as_str(), "sum" | "prod") && args.len() == 2 && args[1].uses_var(n) && (body.uses_var(n) || args[0].uses_var(n)) => {
            let mut v = found.borrow_mut();
            if !v.contains(e) {
                v.push(e.clone());
            }
            Some(Expr::Var(R.into()))
        }
        _ => None,
    });
    found.into_inner()
}

/// 形から正と分かる式（$n$・$e^R$・正の数と、その積・べき）
fn plainly(t: &Term) -> bool {
    match t {
        Term::Sym(s) => s != R,
        Term::Atom(Atom::E | Atom::Pi) => true,
        Term::Mul(v) => v.iter().all(plainly),
        Term::Pow(b, _) => plainly(b),
        t => t.is_number() && values::real_sign(t) == Some(1),
    }
}

/// 式の実数の対数（$b>0$ と分かっているもの）
fn log(b: &Term) -> Term {
    match b {
        Term::Pow(c, e) if **c == Term::Atom(Atom::E) => (**e).clone(),
        Term::Pow(c, e) => mul(vec![(**e).clone(), log(c)]),
        Term::Mul(v) if v.iter().all(plainly) => add(v.iter().map(log).collect()),
        b => call(Func::Ln, vec![b.clone()]),
    }
}

/// 正の式の対数を、因子・べきの中まで分けたもの
fn spread(t: &Term) -> Term {
    match t {
        Term::Mul(v) => add(v.iter().map(spread).collect()),
        Term::Pow(b, e) if **b != Term::Atom(Atom::E) => mul(vec![(**e).clone(), spread(b)]),
        t => log(t),
    }
}

/// $R_n\to I$・$n\to\infty$ の極限。$R$ と $n$ が混ざって分けられなければ None
fn joint(t: &Term, n: &str, value: &Term, depth: usize) -> Option<Term> {
    if depth > 16 {
        return None;
    }
    let (has_r, has_n) = (contains(t, R), contains(t, n));
    if !has_r {
        return match has_n {
            false => Some(t.clone()),
            true => match limit(t, n, &Point::PlusInf, 0).ok()? {
                Lim::Value(v) => Some(v),
                _ => None,
            },
        };
    }
    let below = |t: &Term| joint(t, n, value, depth + 1);
    match t {
        Term::Sym(_) => Some(value.clone()),
        Term::Add(v) => Some(add(v.iter().map(below).collect::<Option<_>>()?)),
        Term::Mul(v) => {
            // n に関係する因子を 1 つにまとめてから（n · (1/n) など）
            let (free, held): (Vec<Term>, Vec<Term>) = v.iter().cloned().partition(|f| !contains(f, R));
            let free = below(&mul(free));
            Some(mul(held.iter().map(below).chain([free]).collect::<Option<_>>()?))
        }
        Term::Pow(b, e) if !has_n || !contains(e, n) => {
            let b = below(b)?;
            let e = below(e)?;
            let known = e.as_rat().is_some_and(|q| num::as_int(q).is_some() && num::sign(q) > 0) || values::real_sign(&b) == Some(1) || (e.as_rat().is_some_and(|q| num::as_int(q).is_some()) && values::real_sign(&b) == Some(-1));
            known.then(|| pow(b, e))
        }
        // 底の対数を取ってから（(e^{nR})^{1/n}）
        Term::Pow(b, e) => {
            let up = super::commands::expand(&mul(vec![(**e).clone(), log(b)]));
            Some(exp(below(&up)?))
        }
        Term::Fn(Func::Surd, a) if a.len() == 2 => {
            let up = super::commands::expand(&mul(vec![pow(a[1].clone(), Term::int(-1)), log(&a[0])]));
            Some(exp(below(&up)?))
        }
        Term::Fn(Func::Ln, a) if a.len() == 1 => {
            let up = log(&a[0]);
            if up != *t {
                return below(&super::commands::expand(&up));
            }
            let v = below(&a[0])?;
            (values::real_sign(&v)? > 0).then(|| call(Func::Ln, vec![v]))
        }
        Term::Fn(f @ (Func::Sin | Func::Cos | Func::Atan | Func::Sinh | Func::Cosh | Func::Tanh | Func::Abs), a) if a.len() == 1 => Some(call(*f, vec![below(&a[0])?])),
        _ => None,
    }
}

/// 数列の極限 $\lim_{n\to\infty}$ の中身を、区分求積で計算する。当てはまらなければ None
pub fn limit_of(c: &mut Converter, n: &str, body: &Expr) -> Option<Result<Term, Stop>> {
    let found = folds(body, n);
    let [fold] = found.as_slice() else { return None };
    let Expr::Binder { op, var: k, args, body: inside } = fold else { return None };
    if k == n {
        return None;
    }
    let own = |v: &str| (v.to_string(), Term::Sym(v.into()));
    let h = c.term_with(vec![own(k), own(n)], inside).ok()?;
    let product = op == "prod";
    // 番号の入った指数 (1 + k/n)^{1/n} は、対数の和で
    let powered = product && matches!(&h, Term::Pow(b, e) if contains(e, n) && !contains(e, k) && degree(b, k, n).is_some_and(|d| d.is_zero()));
    let (h, base) = match &h {
        Term::Pow(b, e) if powered => (mul(vec![(**e).clone(), call(Func::Ln, vec![(**b).clone()])]), Some((**b).clone())),
        _ => (h.clone(), None),
    };
    let a = degree(&h, k, n)?;
    let (c0, d0) = linear(&c.term_with(vec![own(n)], &args[0]).ok()?, n)?;
    let (c1, d1) = linear(&c.term_with(vec![own(n)], &args[1]).ok()?, n)?;
    if num::sign(&c0) < 0 || c1 <= c0 {
        return None;
    }
    let g = diff::subst(&diff::subst(&h, n, &Term::one()), k, &Term::Sym(X.into()));
    let (lo, hi) = (Point::Finite(Term::Num(c0.clone())), Point::Finite(Term::Num(c1.clone())));
    let smooth = |t: &Term| definite::cuts(t, X, &lo, &hi).is_ok_and(|v| v.points.iter().all(|p| !p.singular));
    if !contains(&g, X) || !smooth(&g) {
        return None;
    }
    // 閉区間でいつも正か: 対数に特異点が無く、両端と真ん中で正
    let above = |g: &Term| {
        let middle = Term::Num((c0.clone() + &c1) / Rat::from(num::Int::from(2)));
        let at = [Term::Num(c0.clone()), Term::Num(c1.clone()), middle];
        at.iter().all(|e| values::real_sign(&diff::subst(g, X, e)) == Some(1)) && smooth(&call(Func::Ln, vec![g.clone()]))
    };
    if let Some(b) = &base {
        if !above(&diff::subst(&diff::subst(b, n, &Term::one()), k, &Term::Sym(X.into()))) {
            return None;
        }
    }
    let g = if product && !powered {
        if !above(&g) {
            return None;
        }
        call(Func::Ln, vec![g])
    } else {
        g
    };
    let value = match multiple::definite(&g, X, &lo, &hi, &c.assume) {
        Ok(v) => v,
        Err(Stop::TimeUp) => return Some(Err(Stop::TimeUp)),
        Err(_) => return None,
    };
    let (size, r) = (Term::Sym(n.into()), Term::Sym(R.into()));
    let whole = if powered {
        exp(mul(vec![pow(size.clone(), Term::Num(a + Rat::ONE)), r]))
    } else if product {
        let count = add(vec![mul(vec![Term::Num(c1 - &c0), size.clone()]), Term::Num(d1 - &d0 + Rat::ONE)]);
        mul(vec![pow(size.clone(), mul(vec![Term::Num(a), count])), exp(mul(vec![size.clone(), r]))])
    } else {
        mul(vec![pow(size.clone(), Term::Num(a + Rat::ONE)), r])
    };
    let outer = body.rewrite(&|e| (e == fold).then(|| Expr::Var("#W".into())));
    let t = c.term_with(vec![own(n), ("#W".into(), whole)], &outer).ok()?;
    // そのままで分けられなければ、対数を取ってから（$\frac1n(n^ne^{nR})^{1/n}$ の $\ln n$ が消える）
    let out = joint(&t, n, &value, 0).or_else(|| plainly(&t).then(|| joint(&super::commands::expand(&spread(&t)), n, &value, 0)).flatten().map(exp))?;
    (!out.has_division_by_zero() && out.is_number()).then_some(Ok(out))
}

#[cfg(test)]
mod tests {
    use super::super::term::{neg, sub};
    use super::*;

    #[test]
    fn homogeneous_degrees() {
        let (k, n) = (Term::Sym("k".into()), Term::Sym("n".into()));
        let q = |t: &Term| degree(t, "k", "n");
        let over = |a: &Term, b: &Term| super::super::term::div(a.clone(), b.clone());
        assert_eq!(q(&over(&k, &n)), Some(Rat::ZERO));
        assert_eq!(q(&add(vec![Term::one(), over(&k, &n)])), Some(Rat::ZERO));
        assert_eq!(q(&pow(add(vec![n.clone(), k.clone()]), Term::int(-1))), Some(-Rat::ONE));
        // 1 + k/n² は同次でない
        assert_eq!(q(&add(vec![Term::one(), over(&k, &mul(vec![n.clone(), n.clone()]))])), None);
        assert_eq!(q(&sub(k.clone(), neg(n))), Some(Rat::ONE));
        assert_eq!(q(&call(Func::Sin, vec![k])), None);
    }
}
