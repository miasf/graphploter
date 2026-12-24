//! 0 以上の波の掛かった積分 $\int_a^\infty g(x)\,w(x)\,dx$（$w$ は $\lvert\sin x\rvert$・$\sin^2x$・$1-\cos x$ など。文書 41 の CG9）。
//!
//! 折れ目が限りなくあるので、原始関数も端の極限も使えない。周期 $T$ ごとにまとめて、波の無い $\int^\infty g\,dx$ と比べる:
//!
//! - $0\le w\le M$ なので、$\int^\infty\lvert g\rvert dx<\infty$ なら収束する
//! - $\frac{xg'}g$ が有限の値に近づけば $\frac{g(x+s)}{g(x)}\to1$（$0\le s\le T$ で一様）なので、1 つの周期の積分は
//!   $g(kT)\int_0^Tw\,dx$ の半分より大きい。$\int_0^Tw\,dx>0$ だから、$\int^\infty g\,dx=\infty$ なら発散する。$\frac{xg'}g\to+\infty$ なら $\lvert g\rvert$ は増えるだけで、同じ
//! - $g=ce^{-\lambda x}$（$\lambda>0$）なら $\int_a^\infty=\frac1{1-e^{-\lambda T}}\int_a^{a+T}$ で、値も式で決まる
//!
//! 部分和の数の近さは使わない。どれでもない形は答えない

use super::ends::{self, Tail};
use super::{apart, State};
use crate::exact::assume::Assumptions;
use crate::exact::definite;
use crate::exact::diff::{diff, subst};
use crate::exact::integrate::has;
use crate::exact::limit::{limit, Lim, Point};
use crate::exact::num::{self, Rat};
use crate::exact::term::{add, call, div, mul, neg, pow, sub, Atom, Term};
use crate::exact::Stop;
use crate::functions::Func;

/// $\sin$・$\cos$ の多項式の、大きさの上限（引数は `x` の 1 次式。その傾きを `slopes` に集める）。ほかの形なら None
fn bound(t: &Term, x: &str, slopes: &mut Vec<Term>) -> Option<Term> {
    if !has(t, x) {
        return t.is_number().then(|| call(Func::Abs, vec![t.clone()]));
    }
    match t {
        Term::Fn(Func::Sin | Func::Cos, a) if a.len() == 1 => {
            let d = diff(&crate::exact::commands::expand(&a[0]), x).ok()?;
            if has(&d, x) || !d.is_number() {
                return None;
            }
            slopes.push(d);
            Some(Term::one())
        }
        Term::Add(v) => v.iter().map(|t| bound(t, x, slopes)).collect::<Option<Vec<_>>>().map(add),
        Term::Mul(v) => v.iter().map(|t| bound(t, x, slopes)).collect::<Option<Vec<_>>>().map(mul),
        Term::Pow(b, e) => {
            let n = e.as_rat().and_then(num::as_int).filter(|n| *n > num::Int::ZERO)?;
            bound(b, x, slopes).map(|b| pow(b, Term::Num(Rat::from(n))))
        }
        _ => None,
    }
}

/// 単項式（sin・cos の積）の大きさか。どの角も半回転の倍数だけ進めば、大きさは変わらない
fn even(t: &Term) -> bool {
    match t {
        Term::Fn(Func::Abs, a) if a.len() == 1 => even(&a[0]),
        Term::Fn(Func::Sin | Func::Cos, _) | Term::Num(_) | Term::Atom(_) => true,
        Term::Mul(v) => v.iter().all(even),
        Term::Pow(b, e) => e.is_number() && even(b),
        _ => false,
    }
}

/// 0 以上で、恒等的に 0 ではない波か（傾きを `slopes` に集める）
fn wave(t: &Term, x: &str, slopes: &mut Vec<Term>) -> bool {
    // sin・cos の多項式は、1 点で 0 でなければ、離れた点のほかでは 0 でない
    let alive = |t: &Term| [(3i64, 10u64), (17, 10), (41, 10)].iter().any(|(n, d)| apart(&subst(t, x, &Term::rat(*n, *d))).is_some());
    match t {
        Term::Fn(Func::Abs, a) if a.len() == 1 => bound(&a[0], x, slopes).is_some() && alive(&a[0]),
        Term::Pow(b, e) => {
            let Some(p) = e.as_rat().filter(|p| num::sign(p) > 0) else { return false };
            let even = num::as_int(p).is_some_and(|n| (&n % num::Int::from(2)) == num::Int::ZERO);
            if even && bound(b, x, slopes).is_some() { alive(b) } else { wave(b, x, slopes) }
        }
        // 1 − cos x・2 + sin x: 定数が、残りの大きさの上限以上
        Term::Add(v) => {
            let (moves, still): (Vec<Term>, Vec<Term>) = v.iter().cloned().partition(|t| has(t, x));
            let Some(most) = bound(&add(moves), x, slopes) else { return false };
            let rest = sub(add(still), most);
            (rest.is_zero() || apart(&rest) == Some(true)) && alive(t)
        }
        _ => false,
    }
}

/// 中身を、波（0 以上）と、残り $g$ に分ける。波が無ければ None。3 つ目は、どの波も [`even`] か
fn split(f: &Term, x: &str) -> Option<(Term, Vec<Term>, bool)> {
    let factors = match f {
        Term::Mul(v) => v.clone(),
        t => vec![t.clone()],
    };
    let (mut g, mut slopes, mut found, mut half) = (Vec::new(), Vec::new(), false, true);
    let mut todo = factors;
    while let Some(t) = todo.pop() {
        // |sin x / x| = |sin x|·|1/x|
        if let Term::Fn(Func::Abs, a) = &t {
            if let [Term::Mul(v)] = a.as_slice() {
                todo.extend(v.iter().map(|t| call(Func::Abs, vec![t.clone()])));
                continue;
            }
        }
        let mut own = Vec::new();
        if has(&t, x) && wave(&t, x, &mut own) {
            slopes.extend(own);
            found = true;
            half &= even(&t);
        } else {
            g.push(t);
        }
    }
    (found && !slopes.is_empty()).then(|| (mul(g), slopes, half))
}

/// 波の全部に共通の周期（傾きの比が有理数のとき）
fn period(slopes: &[Term]) -> Option<Term> {
    let first = slopes.iter().find(|s| !s.is_zero())?;
    let base = if apart(first)? { first.clone() } else { neg(first.clone()) };
    let mut turns = num::Int::ONE;
    for s in slopes {
        let q = div(s.clone(), base.clone()).as_rat().cloned()?;
        turns = num::lcm(&turns, &num::Int::from(q.denominator().clone()));
    }
    Some(div(mul(vec![Term::int(2), Term::Num(Rat::from(turns)), Term::Atom(Atom::Pi)]), base))
}

fn nf(m: &str) -> Stop {
    Stop::NotFound(m.to_string())
}

fn tidy(t: &Term) -> Term {
    crate::exact::simplify::simplify(t, &Assumptions::new(), crate::exact::simplify::Prefer::Any, &crate::exact::Budget::new(200_000))
}

/// $\int_a^\infty f\,dx$ の状態
fn upward(f: &Term, x: &str, a: &Term, asm: &Assumptions) -> Result<State, Stop> {
    let unclear = || nf("波の掛かった積分の、端の近くの振る舞いが、式では分かりません");
    let (g, slopes, half) = split(f, x).ok_or_else(unclear)?;
    let period = period(&slopes).map(|t| if half { div(t, Term::int(2)) } else { t }).ok_or_else(unclear)?;
    let start = Point::Finite(a.clone());
    let cuts = definite::cuts(&g, x, &start, &Point::PlusInf)?;
    // 定数の倍を除いた g が e^{−λx} なら、周期ごとに同じ倍率
    let u = Term::Sym(x.to_string());
    if has(&g, x) {
        let rate = tidy(&div(diff(&g, x)?, g.clone()));
        if !has(&rate, x) && rate.is_number() && apart(&rate) == Some(false) {

            let end = Point::Finite(add(vec![a.clone(), period.clone()]));
            let ratio = call(Func::Exp, vec![mul(vec![rate, period])]);
            return Ok(match super::parts::improper(f, x, &start, &end, asm) {
                Ok(State::Value(v)) => State::Value(tidy(&div(v, sub(Term::one(), ratio)))),
                Err(Stop::TimeUp) => return Err(Stop::TimeUp),
                _ => State::Finite,
            });
        }
    }
    // 特異点のある所までは、今までの道で
    let last = cuts.points.iter().filter(|c| c.singular).filter_map(|c| if let Point::Finite(t) = &c.at { Some(t.clone()) } else { None }).next_back();
    let near = match last {
        Some(t) => super::parts::improper(f, x, &start, &Point::Finite(add(vec![t, Term::one()])), asm)?,
        None => State::Finite,
    };
    let far = match ends::converges(&g, x)? {
        Tail::Converges => State::Finite,
        Tail::Diverges(up) => {
            let steady = !has(&g, x)
                || match limit(&div(mul(vec![u, diff(&g, x)?]), g.clone()), x, &Point::PlusInf, 0)? {
                    Lim::Value(_) | Lim::PlusInf => true,
                    _ => false,
                };
            if !steady {
                return Err(unclear());
            }
            State::Infinite(up)
        }
    };
    Ok(near.plus(far))
}

/// 端に ∞ のある $\int_a^bf\,dx$ の、波をまとめた答え
pub(super) fn improper(f: &Term, x: &str, a: &Point, b: &Point, asm: &Assumptions) -> Result<State, Stop> {
    let turned = || subst(f, x, &neg(Term::Sym(x.to_string())));
    match (a, b) {
        (Point::Finite(a), Point::PlusInf) => upward(f, x, a, asm),
        (Point::MinusInf, Point::Finite(b)) => upward(&turned(), x, &neg(b.clone()), asm),
        (Point::MinusInf, Point::PlusInf) => Ok(upward(f, x, &Term::zero(), asm)?.plus(upward(&turned(), x, &Term::zero(), asm)?)),
        _ => Err(nf("端が有限です")),
    }
}
