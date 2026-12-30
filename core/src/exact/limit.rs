//! 極限（計画 `docs/plan-exact-areas.md` の LM1）。
//!
//! 1. 片側ずつ、級数展開（[`super::series`]）の先頭の項 $c h^p$ で決める: $p > 0$ なら 0、$p = 0$ なら $c$、$p < 0$ なら $c$ の符号の $\pm\infty$。
//!    係数に $\ln h$（ℓ）があれば、$h \to 0^+$ で ℓ → −∞ として決める（$x\ln x \to 0$ は $p = 1 > 0$）
//! 2. 両側（有限の点）は、右（$x = a + h$）と左（$x = a - h$）を別に求め、違えば「存在しません（左 …、右 …）」。
//!    片側の値が実数にならない（$\sqrt x$・$x^x$ の左）なら、定義域が片側だけとして、もう片側の値にする
//! 3. 振動: 三角関数の中身が発散する形（$\sin\frac1x$）だけ「存在しません」と言う（中身が ±∞ に行くので、どんな値にも近づかない）。
//!    それ以外で展開できなければ Gruntz のアルゴリズム（[`super::gruntz`]。$\frac{x^{100}}{e^x}$ のような ∞ での指数と対数の混ざり。LM2）
//! 4. はさみうち（LM4）: 展開でも Gruntz でも求まらず、振動する有界な因子があるとき（[`squeeze`]）。
//!    積 $g \cdot f$ で $g$ が有界と分かり（[`bound`] の表）、$f \to 0$ が 1〜3 で示せれば 0（$\lvert g f\rvert \le M\lvert f\rvert$）。
//!    和は項ごとの極限の和（有界な項 + ±∞ は ±∞）、$e^{a}$・$b^{q}$ は中身の極限から。示した理由は [`take_notes`] で取り出す。
//!    $x\sin x$（$x \to \infty$）のように残りが 0 に行かなければ何も言わない（「見つからない」のまま）

use super::num::{self, Rat};
use super::series::{leading, Map, LOG_H};
use super::term::{add, call, mul, neg, pow, Atom, Term};
use super::{latex, Stop};
use crate::functions::Func;
use std::cell::RefCell;

thread_local! {
    /// はさみうちで示した理由の文（[`take_notes`]。LM4）
    static NOTES: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// これまでの極限で、はさみうちで示した理由の文（「$\lvert\sin\frac1x\rvert \le 1$ と $x^2 \to 0$ から（はさみうち）」の LaTeX）を取り出す（空にする）
pub fn take_notes() -> Vec<String> {
    NOTES.with(|n| std::mem::take(&mut *n.borrow_mut()))
}

fn note(s: String) {
    NOTES.with(|n| {
        let mut n = n.borrow_mut();
        if !n.contains(&s) {
            n.push(s);
        }
    });
}

fn notes_len() -> usize {
    NOTES.with(|n| n.borrow().len())
}

fn notes_back_to(k: usize) {
    NOTES.with(|n| n.borrow_mut().truncate(k));
}

/// 極限の結果
#[derive(Debug, Clone, PartialEq)]
pub enum Lim {
    Value(Term),
    PlusInf,
    MinusInf,
}

/// 近づく先
#[derive(Debug, Clone)]
pub enum Point {
    Finite(Term),
    PlusInf,
    MinusInf,
}

fn has_log(t: &Term) -> bool {
    match t {
        Term::Sym(s) => s == LOG_H,
        Term::Num(_) | Term::Atom(_) => false,
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) | Term::Tuple(v) | Term::List(v) | Term::Matrix(_, _, v) => v.iter().any(has_log),
        Term::Pow(b, e) => has_log(b) || has_log(e),
    }
}

/// 係数 c（ℓ の 1 次式 c₁ℓ + c₀ のときだけ）を (c₁, c₀) に分ける
fn split_log(c: &Term) -> Option<(Term, Term)> {
    let l = super::diff::diff(c, LOG_H).ok()?;
    if has_log(&l) {
        return None;
    }
    let c0 = super::diff::subst(c, LOG_H, &Term::zero());
    Some((l, c0))
}

fn sign(t: &Term) -> Option<i32> {
    super::values::real_sign(t)
}

fn is_real(t: &Term) -> bool {
    super::term::re_im(t).is_some_and(|(_, im)| im.is_zero())
}

/// 片側の極限（`map` は $h \to 0^+$）。展開で求まらなければ（∞ で指数と対数が混ざる・本質的特異点・対数の入れ子）、
/// $x$ を $+\infty$ へ行く変数に置き換えて Gruntz のアルゴリズム（LM2）で求める。どちらでも求まらなければはさみうち（LM4）
fn one_sided(t: &Term, x: &str, map: &Map) -> Result<Lim, Stop> {
    one_sided_at(t, x, map, 0)
}

/// [`one_sided`]（`depth` ははさみうちの入れ子の深さ）
fn one_sided_at(t: &Term, x: &str, map: &Map, depth: usize) -> Result<Lim, Stop> {
    let reason = match by_series(t, x, map) {
        Err(Stop::NotFound(r)) if !r.starts_with("振動") => match super::gruntz::limit_inf(&to_infinity(t, x, map), x) {
            Ok(l) => return Ok(l),
            Err(Stop::TimeUp) => return Err(Stop::TimeUp),
            Err(_) => r,
        },
        Err(Stop::NotFound(r)) => r,
        other => return other,
    };
    if let Some(s) = leading_exponential(&to_infinity(t, x, map), x) {
        if let Ok(l) = by_series(&s, x, &Map::Infinite(1)).or_else(|_| super::gruntz::limit_inf(&s, x)) {
            return Ok(l);
        }
    }
    match squeeze(t, x, map, depth) {
        Some(r) => r,
        None => Err(Stop::NotFound(reason)),
    }
}

/// 和 $2^x+3^x$ の、いちばん大きい指数をくくり出した式 $3^x\left(1+\left(\frac23\right)^x\right)$（$x\to+\infty$。$(2^x+3^x)^{1/x}\to3$）。底は正の分数だけ。くくる所が無ければ None
fn leading_exponential(t: &Term, x: &str) -> Option<Term> {
    use super::num::Rat;
    let all = |v: &[Term]| {
        let new: Vec<Option<Term>> = v.iter().map(|a| leading_exponential(a, x)).collect();
        new.iter().any(Option::is_some).then(|| new.into_iter().zip(v).map(|(n, o)| n.unwrap_or_else(|| o.clone())).collect::<Vec<_>>())
    };
    // 項 = 残り × 底^x
    let split = |t: &Term| -> Option<(Rat, Vec<Term>)> {
        let factors = if let Term::Mul(v) = t { v.clone() } else { vec![t.clone()] };
        let (mut base, mut rest) = (Rat::ONE, Vec::new());
        for f in factors {
            let k = match &f {
                Term::Pow(b, e) if matches!(&**b, Term::Num(q) if *q > Rat::ZERO) => match &**e {
                    Term::Sym(s) if s == x => 1,
                    Term::Mul(v) => match v.as_slice() {
                        [Term::Num(k), Term::Sym(s)] if s == x => i64::try_from(super::num::as_int(k)?).ok().filter(|k| k.abs() <= 64)?,
                        _ => return None,
                    },
                    _ => return None,
                },
                _ => 0,
            };
            match (&f, k) {
                (Term::Pow(b, _), k) if k != 0 => {
                    let Term::Num(q) = &**b else { return None };
                    for _ in 0..k.abs() {
                        base = if k > 0 { base * q.clone() } else { base / q.clone() };
                    }
                }
                _ => rest.push(f),
            }
        }
        Some((base, rest))
    };
    match t {
        Term::Add(v) => {
            let parts: Option<Vec<_>> = v.iter().map(split).collect();
            if let Some(parts) = parts {
                let top = parts.iter().map(|p| p.0.clone()).max()?;
                if top != Rat::ONE {
                    let power = |q: Rat| if q == Rat::ONE { Term::one() } else { pow(Term::Num(q), Term::Sym(x.into())) };
                    let inner = parts.into_iter().map(|(b, rest)| mul(rest.into_iter().chain([power(b / top.clone())]).collect())).collect();
                    return Some(mul(vec![power(top), add(inner)]));
                }
            }
            all(v).map(add)
        }
        Term::Mul(v) => all(v).map(mul),
        Term::Pow(b, e) => match (leading_exponential(b, x), leading_exponential(e, x)) {
            (None, None) => None,
            (p, q) => Some(pow(p.unwrap_or_else(|| (**b).clone()), q.unwrap_or_else(|| (**e).clone()))),
        },
        Term::Fn(f, v) => all(v).map(|v| super::term::call(*f, v)),
        _ => None,
    }
}

// ---------------------------------------------------------------- はさみうち（LM4）

/// はさみうちの入れ子の深さの上限（積の残り・和の項・べきの底の極限で 1 段ずつ深くなる）
const SQUEEZE_DEPTH: usize = 6;

/// 有界な振動の関数（実数の中身で値が有界）
fn bounded_fn(f: Func) -> bool {
    matches!(f, Func::Sin | Func::Cos | Func::Atan | Func::Tanh | Func::Erf | Func::Erfc | Func::Sign | Func::Heaviside | Func::Sinc | Func::FresnelS | Func::FresnelC)
}

/// 中身が `x` を含む、有界な関数を含むか（はさみうちを試す式か）
fn has_bounded_fn(t: &Term, x: &str) -> bool {
    match t {
        Term::Fn(f, a) if bounded_fn(*f) && a.iter().any(|y| uses(y, x)) => true,
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) => v.iter().any(|y| has_bounded_fn(y, x)),
        Term::Pow(b, e) => has_bounded_fn(b, x) || has_bounded_fn(e, x),
        _ => false,
    }
}

/// はさみうち。展開でも Gruntz でも求まらないときだけ呼ぶ。当てはまらなければ None
fn squeeze(t: &Term, x: &str, map: &Map, depth: usize) -> Option<Result<Lim, Stop>> {
    if depth >= SQUEEZE_DEPTH || !has_bounded_fn(t, x) {
        return None;
    }
    // 実数の変数の極限だけ（複素数の点のそばでは sin も有界でない）
    if let Map::Finite(a, _) = map {
        if !is_real(a) {
            return None;
        }
    }
    if super::exhausted() {
        return Some(Err(Stop::TimeUp));
    }
    let mark = notes_len();
    let r = match t {
        Term::Mul(v) => squeeze_mul(t, v, x, map, depth),
        Term::Add(v) => squeeze_add(v, x, map, depth),
        Term::Pow(b, e) => squeeze_pow(b, e, x, map, depth),
        _ => None,
    };
    if !matches!(r, Some(Ok(_))) {
        // 途中の項で示した理由は、全体が求まらなければ捨てる
        notes_back_to(mark);
    }
    r
}

/// 積: 極限の分からない有界な因子 $g$（上界 $M$）と残り $f$ に分け、$f \to 0$ なら 0。
/// 当てはまらず、和の因子があれば展開して項ごとに（$\frac{x^2\sin\frac1x + x}{x}$）
fn squeeze_mul(t: &Term, v: &[Term], x: &str, map: &Map, depth: usize) -> Option<Result<Lim, Stop>> {
    let mut wobbly = Vec::new();
    let mut bounds = Vec::new();
    let mut rest = Vec::new();
    for f in v {
        if uses(f, x) {
            if let Some(m) = bound(f, x, map) {
                // 極限の分かる有界な因子（x → ∞ の arctan x）は残りに入れる
                if by_series(f, x, map).is_err() {
                    wobbly.push(f.clone());
                    bounds.push(m);
                    continue;
                }
            }
        }
        rest.push(f.clone());
    }
    if !wobbly.is_empty() {
        let r = mul(rest);
        if uses(&r, x) {
            match one_sided_at(&r, x, map, depth + 1) {
                Ok(Lim::Value(z)) if z.is_zero() => {
                    let st = latex::Style::default();
                    note(format!(
                        "$\\lvert {}\\rvert \\le {}$ と ${} \\to 0$ から（はさみうち）",
                        latex::to_latex(&mul(wobbly), &st),
                        latex::to_latex(&mul(bounds), &st),
                        latex::to_latex(&r, &st)
                    ));
                    return Some(Ok(Lim::Value(Term::zero())));
                }
                Err(Stop::TimeUp) => return Some(Err(Stop::TimeUp)),
                _ => {}
            }
        }
    }
    if v.iter().any(|f| matches!(f, Term::Add(_)) && uses(f, x)) {
        if let Term::Add(w) = super::commands::expand(t) {
            return squeeze_add(&w, x, map, depth);
        }
    }
    None
}

/// 和: 項ごとの極限の和。極限の分からない項が有界で、ほかの和が ±∞ に行くなら ±∞
fn squeeze_add(v: &[Term], x: &str, map: &Map, depth: usize) -> Option<Result<Lim, Stop>> {
    let mut values = Vec::new();
    let mut inf = 0;
    let mut wobbly = Vec::new();
    for term in v {
        if !uses(term, x) {
            values.push(term.clone());
            continue;
        }
        match one_sided_at(term, x, map, depth + 1) {
            Ok(Lim::Value(c)) => values.push(c),
            Ok(Lim::PlusInf) if inf >= 0 => inf = 1,
            Ok(Lim::MinusInf) if inf <= 0 => inf = -1,
            // +∞ と −∞ が混ざる
            Ok(_) => return None,
            Err(Stop::TimeUp) => return Some(Err(Stop::TimeUp)),
            Err(_) => match bound(term, x, map) {
                Some(m) => wobbly.push((term.clone(), m)),
                None => return None,
            },
        }
    }
    if inf == 0 {
        return wobbly.is_empty().then(|| Ok(Lim::Value(add(values))));
    }
    if !wobbly.is_empty() {
        let st = latex::Style::default();
        let terms: Vec<String> = wobbly.iter().map(|(t, m)| format!("$\\lvert {}\\rvert \\le {}$", latex::to_latex(t, &st), latex::to_latex(m, &st))).collect();
        note(format!("有界な項（{}）を足しても ${}$ に発散（はさみうち）", terms.join("、"), if inf > 0 { "+\\infty" } else { "-\\infty" }));
    }
    Some(Ok(if inf > 0 { Lim::PlusInf } else { Lim::MinusInf }))
}

/// べき: $e^{a}$ は $a$ の極限から（$-\infty$ なら 0）。$b^{q}$（$q$ は有理数）は、$b \to \pm\infty$ で $q < 0$ なら 0、
/// $b \to 0$ で $q > 0$ なら 0、$b \to +\infty$ で $q > 0$ なら $+\infty$、$b \to L$（$q$ が整数か $L > 0$）なら $L^q$
fn squeeze_pow(b: &Term, e: &Term, x: &str, map: &Map, depth: usize) -> Option<Result<Lim, Stop>> {
    if *b == Term::Atom(Atom::E) {
        return match one_sided_at(e, x, map, depth + 1) {
            Ok(Lim::MinusInf) => Some(Ok(Lim::Value(Term::zero()))),
            Ok(Lim::PlusInf) => Some(Ok(Lim::PlusInf)),
            Ok(Lim::Value(a)) => Some(Ok(Lim::Value(pow(Term::Atom(Atom::E), a)))),
            Err(Stop::TimeUp) => Some(Err(Stop::TimeUp)),
            Err(_) => None,
        };
    }
    if uses(e, x) {
        return None;
    }
    let q = e.as_rat()?;
    let s = num::sign(q);
    match one_sided_at(b, x, map, depth + 1) {
        Ok(Lim::PlusInf | Lim::MinusInf) if s < 0 => Some(Ok(Lim::Value(Term::zero()))),
        Ok(Lim::PlusInf) if s > 0 => Some(Ok(Lim::PlusInf)),
        Ok(Lim::Value(l)) if l.is_zero() => (s > 0).then(|| Ok(Lim::Value(Term::zero()))),
        Ok(Lim::Value(l)) if num::as_int(q).is_some() || (is_real(&l) && sign(&l) == Some(1)) => Some(Ok(Lim::Value(pow(l, e.clone())))),
        Err(Stop::TimeUp) => Some(Err(Stop::TimeUp)),
        _ => None,
    }
}

/// 数の絶対値（実数の数）
fn abs_number(t: &Term) -> Term {
    match sign(t) {
        Some(-1) => neg(t.clone()),
        Some(_) => t.clone(),
        None if t.is_zero() => Term::zero(),
        None => call(Func::Abs, vec![t.clone()]),
    }
}

/// 近づく先のそばで有界と分かる式なら、$\lvert t\rvert$ の上界 $M$（性質で決める表）。
/// $\sin$・$\cos$・$\tanh$・$\operatorname{erf}$・符号・$H$・$\operatorname{sinc}$・フレネル積分は 1、$\arctan$ は $\frac{\pi}{2}$、$\operatorname{erfc}$ は 2
/// （どれも中身が実数のとき）。有界な式の和・積・正の整数乗・絶対値、$e^{a}$（$a$ は有界な実数）は $e^{M}$、
/// $\frac{1}{(c + d)^{k}}$（$c > 0$ の数、$d \ge 0$ と分かる式。$\frac{1}{1 + u^2}$）は $c^{-k}$。`x` を含まない実数はその絶対値
fn bound(t: &Term, x: &str, map: &Map) -> Option<Term> {
    if !uses(t, x) {
        return (t.is_number() && is_real(t)).then(|| abs_number(t));
    }
    match t {
        Term::Fn(Func::Abs, a) if a.len() == 1 => bound(&a[0], x, map),
        Term::Fn(f, a) if bounded_fn(*f) && a.len() == 1 && real_near(&a[0], x, map) => Some(match f {
            Func::Atan => mul(vec![Term::rat(1, 2), Term::Atom(Atom::Pi)]),
            Func::Erfc => Term::int(2),
            _ => Term::one(),
        }),
        Term::Add(v) => Some(add(v.iter().map(|y| bound(y, x, map)).collect::<Option<Vec<_>>>()?)),
        Term::Mul(v) => Some(mul(v.iter().map(|y| bound(y, x, map)).collect::<Option<Vec<_>>>()?)),
        Term::Pow(b, e) if **b == Term::Atom(Atom::E) => {
            if !real_near(e, x, map) {
                return None;
            }
            Some(pow(Term::Atom(Atom::E), bound(e, x, map)?))
        }
        Term::Pow(b, e) => {
            let q = e.as_rat()?;
            let k = num::as_int(q);
            if num::sign(q) > 0 && k.is_some() {
                return Some(pow(bound(b, x, map)?, (**e).clone()));
            }
            if num::sign(q) < 0 {
                // 底が c + (0 以上の式)（c > 0 の数）なら、底 ≥ c > 0
                let Term::Add(v) = &**b else { return None };
                let (consts, others): (Vec<Term>, Vec<Term>) = v.iter().cloned().partition(|y| !uses(y, x));
                let c = add(consts);
                if c.is_number() && is_real(&c) && sign(&c) == Some(1) && others.iter().all(|y| nonnegative(y, x, map)) {
                    return Some(pow(c, (**e).clone()));
                }
            }
            None
        }
        _ => None,
    }
}

/// 近づく先のそばで 0 以上と分かる式（実数の偶数乗・$e^{a}$・絶対値・$\cosh$、それらの正の数倍と和）
fn nonnegative(t: &Term, x: &str, map: &Map) -> bool {
    if !uses(t, x) {
        return t.is_number() && is_real(t) && (t.is_zero() || sign(t) == Some(1));
    }
    match t {
        Term::Pow(b, e) if **b == Term::Atom(Atom::E) => real_near(e, x, map),
        Term::Pow(b, e) => e.as_rat().and_then(num::as_int).is_some_and(|k| (k % num::Int::from(2)).is_zero()) && real_near(b, x, map),
        Term::Fn(Func::Abs, a) => a.len() == 1,
        Term::Fn(Func::Cosh, a) => a.len() == 1 && real_near(&a[0], x, map),
        Term::Mul(v) | Term::Add(v) => v.iter().all(|y| nonnegative(y, x, map)),
        _ => false,
    }
}

/// 近づく先のそば（片側）で実数の値になる式か（`x` は実数。対数・根号・分数べきは中身が正と分かるときだけ）
fn real_near(u: &Term, x: &str, map: &Map) -> bool {
    if !uses(u, x) {
        return u.is_number() && is_real(u);
    }
    match u {
        Term::Sym(_) => true,
        Term::Add(v) | Term::Mul(v) => v.iter().all(|y| real_near(y, x, map)),
        Term::Pow(b, e) if **b == Term::Atom(Atom::E) => real_near(e, x, map),
        Term::Pow(b, e) => {
            let integer = e.as_rat().and_then(num::as_int).is_some();
            real_near(b, x, map) && real_near(e, x, map) && (integer || eventually_positive(b, x, map))
        }
        Term::Fn(f, a) => {
            let all = a.iter().all(|y| real_near(y, x, map));
            match f {
                Func::Sin | Func::Cos | Func::Tan | Func::Sec | Func::Csc | Func::Cot | Func::Atan | Func::Sinh | Func::Cosh | Func::Tanh | Func::Asinh
                | Func::Exp | Func::Abs | Func::Sign | Func::Heaviside | Func::Erf | Func::Erfc | Func::Erfi | Func::Dawson | Func::Sinc | Func::FresnelS
                | Func::FresnelC | Func::Floor | Func::Ceil | Func::Round | Func::Surd => all,
                Func::Ln | Func::Log10 | Func::Sqrt => all && a.len() == 1 && eventually_positive(&a[0], x, map),
                _ => false,
            }
        }
        _ => false,
    }
}

/// 近づく先のそば（片側）で正か（展開の先頭の項 $c h^p$ の $c$ の符号。$c$ に $\ln h$ があれば $\ln h \to -\infty$ として）
fn eventually_positive(b: &Term, x: &str, map: &Map) -> bool {
    if !uses(b, x) {
        return b.is_number() && is_real(b) && sign(b) == Some(1);
    }
    let Ok((_, c)) = leading(b, x, map) else { return false };
    if !has_log(&c) {
        return sign(&c) == Some(1);
    }
    match split_log(&c) {
        Some((c1, c0)) if c1.is_zero() => sign(&c0) == Some(1),
        Some((c1, _)) => sign(&c1) == Some(-1),
        None => false,
    }
}

/// $x$ が $+\infty$ へ行くように置き換えた式（$x \to -\infty$ は $-x$、$x \to a \pm 0$ は $a \pm \frac1x$）
fn to_infinity(t: &Term, x: &str, map: &Map) -> Term {
    let xs = Term::Sym(x.to_string());
    let v = match map {
        Map::Infinite(1) => return t.clone(),
        Map::Infinite(_) => super::term::neg(xs),
        Map::Finite(a, s) => super::term::add(vec![a.clone(), super::term::mul(vec![Term::int(*s as i64), super::term::pow(xs, Term::int(-1))])]),
    };
    super::diff::subst(t, x, &v)
}

fn by_series(t: &Term, x: &str, map: &Map) -> Result<Lim, Stop> {
    let (p, c) = match leading(t, x, map) {
        Ok(v) => v,
        Err(Stop::NotFound(r)) if r.starts_with("振動") => return Err(Stop::NotFound(r)),
        Err(e) => return Err(e),
    };
    if has_log(&c) {
        let (c1, c0) = split_log(&c).ok_or_else(|| Stop::NotFound("対数の入れ子の極限はまだ求められません".into()))?;
        if num::sign(&p) > 0 {
            return Ok(Lim::Value(Term::zero()));
        }
        // ℓ → −∞: c₁ℓ の符号は −c₁ の符号
        if c1.is_zero() {
            return classify(&p, &c0);
        }
        // c₀ が実数でない（左の ln(−h) = ℓ + iπ）なら、虚部も発散するので ±∞ ではない（#322）
        if !is_real(&c0) {
            return Err(Stop::NotFound("実数の値になりません（定義域の外の側）".into()));
        }
        let s = sign(&c1).ok_or_else(|| Stop::NotFound("符号の決まらない係数".into()))?;
        return Ok(if s > 0 { Lim::MinusInf } else { Lim::PlusInf });
    }
    classify(&p, &c)
}

fn classify(p: &Rat, c: &Term) -> Result<Lim, Stop> {
    match num::sign(p) {
        1 => Ok(Lim::Value(Term::zero())),
        0 => Ok(Lim::Value(c.clone())),
        _ => {
            let s = sign(c).ok_or_else(|| Stop::NotFound("発散の向きが決まりません".into()))?;
            Ok(if s > 0 { Lim::PlusInf } else { Lim::MinusInf })
        }
    }
}

fn text(l: &Lim) -> String {
    match l {
        // 値は $…$ で囲む（画面の理由の欄が数式で出す。ExactValue.svelte）
        Lim::Value(t) => format!("${}$", latex::to_latex(t, &latex::Style::default())),
        Lim::PlusInf => "+∞".into(),
        Lim::MinusInf => "−∞".into(),
    }
}

fn same(a: &Lim, b: &Lim) -> bool {
    match (a, b) {
        (Lim::Value(x), Lim::Value(y)) => {
            if x == y {
                return true;
            }
            let d = super::term::add(vec![x.clone(), super::term::neg(y.clone())]);
            let mut rules = Vec::new();
            super::ball::is_zero(&d, &mut rules) == Some(true)
        }
        _ => a == b,
    }
}

/// 三角関数の中身が発散する形（いちばん外が sin・cos）なら振動
fn oscillates(t: &Term, x: &str, map: &Map) -> bool {
    if let Term::Fn(Func::Sin | Func::Cos, a) = t {
        if let [arg] = a.as_slice() {
            if let Ok((p, c)) = leading(arg, x, map) {
                if num::sign(&p) != 0 || !uses(&c, x) && !has_log(&c) {
                    return num::sign(&p) < 0;
                }
            }
            // 対数の速さで遠くへ行く中身（$\sin\ln x$・$\sin\ln\ln x$）
            return real_near(arg, x, map) && matches!(one_sided_at(arg, x, map, SQUEEZE_DEPTH), Ok(Lim::PlusInf | Lim::MinusInf));
        }
    }
    false
}

/// 近づく先のそば（片側）で負と分かるか（[`eventually_positive`] の裏。先頭の係数が実数で負、$\ln h$ があれば $\ln h \to -\infty$ として）
fn eventually_negative(b: &Term, x: &str, map: &Map) -> bool {
    if !uses(b, x) {
        return b.is_number() && is_real(b) && sign(b) == Some(-1);
    }
    let Ok((_, c)) = leading(b, x, map) else { return false };
    if !has_log(&c) {
        return is_real(&c) && sign(&c) == Some(-1);
    }
    match split_log(&c) {
        Some((c1, c0)) if c1.is_zero() => is_real(&c0) && sign(&c0) == Some(-1),
        Some((c1, _)) => is_real(&c1) && sign(&c1) == Some(1),
        None => false,
    }
}

/// 近づく先のそば（片側）が実数の定義域の外と分かるか: 中身が負になる $\ln$・$\log_{10}$・$\sqrt{\ }$・整数でないべき
/// （`x^(1/3)` は主値なので負の側は実数でない。実数の根は `surd`）、中身が $[-1, 1]$ の外の $\arcsin$・$\arccos$、1 より小さい $\operatorname{arccosh}$
/// を含む（#322・#323。$\frac{\ln x}{x}$・$\frac{1}{\sqrt x}$ の左、$\arcsin x$ の 1 の右）
fn outside_domain(t: &Term, x: &str, map: &Map) -> bool {
    if !uses(t, x) {
        return false;
    }
    let here = match t {
        Term::Fn(Func::Ln | Func::Log10 | Func::Sqrt, a) if a.len() == 1 => eventually_negative(&a[0], x, map),
        // arcsin・arccos は中身が [−1, 1] の外（1 − u か 1 + u が負）、arccosh は 1 より小さい中身で実数でない
        Term::Fn(Func::Asin | Func::Acos, a) if a.len() == 1 => {
            eventually_negative(&add(vec![Term::one(), neg(a[0].clone())]), x, map) || eventually_negative(&add(vec![Term::one(), a[0].clone()]), x, map)
        }
        Term::Fn(Func::Acosh, a) if a.len() == 1 => eventually_negative(&add(vec![a[0].clone(), Term::int(-1)]), x, map),
        Term::Pow(b, e) if **b != Term::Atom(Atom::E) && uses(b, x) => {
            let integer = !uses(e, x) && e.as_rat().and_then(num::as_int).is_some();
            !integer && eventually_negative(b, x, map)
        }
        _ => false,
    };
    here || match t {
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) => v.iter().any(|y| outside_domain(y, x, map)),
        Term::Pow(b, e) => outside_domain(b, x, map) || outside_domain(e, x, map),
        _ => false,
    }
}

/// 近づく先のそばで符号の決まる $|u|$ を $\pm u$ に直した式（無ければ None）
fn without_abs(t: &Term, x: &str, map: &Map) -> Option<Term> {
    fn go(t: &Term, x: &str, map: &Map, hit: &mut bool) -> Term {
        let mut all = |v: &[Term]| -> Vec<Term> { v.iter().map(|u| go(u, x, map, hit)).collect() };
        match t {
            Term::Fn(Func::Abs, a) if a.len() == 1 && uses(&a[0], x) => {
                let u = go(&a[0], x, map, hit);
                if eventually_negative(&u, x, map) {
                    *hit = true;
                    neg(u)
                } else if eventually_negative(&neg(u.clone()), x, map) {
                    *hit = true;
                    u
                } else {
                    call(Func::Abs, vec![u])
                }
            }
            Term::Add(v) => add(all(v)),
            Term::Mul(v) => mul(all(v)),
            Term::Fn(f, v) => call(*f, all(v)),
            Term::Pow(b, e) => pow(go(b, x, map, hit), go(e, x, map, hit)),
            _ => t.clone(),
        }
    }
    let mut hit = false;
    let out = go(t, x, map, &mut hit);
    hit.then_some(out)
}

/// 式の中の max・min を全部、絶対値の式に
pub fn plain_max(t: &Term) -> Term {
    let go = plain_max;
    match t {
        Term::Fn(f @ (Func::Max | Func::Min), a) if !a.is_empty() => {
            let s = if *f == Func::Max { 1 } else { -1 };
            a.iter().map(go).reduce(|p, q| {
                let gap = call(Func::Abs, vec![add(vec![p.clone(), neg(q.clone())])]);
                mul(vec![Term::rat(1, 2), add(vec![p, q, mul(vec![Term::int(s), gap])])])
            }).unwrap_or_else(Term::zero)
        }
        Term::Add(v) => add(v.iter().map(go).collect()),
        Term::Mul(v) => mul(v.iter().map(go).collect()),
        Term::Fn(f, v) => call(*f, v.iter().map(go).collect()),
        Term::Pow(b, e) => pow(go(b), go(e)),
        _ => t.clone(),
    }
}

/// $\max(a,b)=\frac{a+b+|a-b|}2$・$\min(a,b)=\frac{a+b-|a-b|}2$ に直した式（`x` を含む max・min が無ければ None）
fn without_max(t: &Term, x: &str) -> Option<Term> {
    fn has(t: &Term, x: &str) -> bool {
        match t {
            Term::Fn(Func::Max | Func::Min, a) => a.iter().any(|y| uses(y, x)),
            Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) => v.iter().any(|y| has(y, x)),
            Term::Pow(b, e) => has(b, x) || has(e, x),
            _ => false,
        }
    }
    has(t, x).then(|| plain_max(t))
}

/// 極限。`side` は 0（両側）・1（右）・−1（左）
pub fn limit(t: &Term, x: &str, to: &Point, side: i32) -> Result<Lim, Stop> {
    // 変数を含まない式（正規化で消えた sin²x + cos²x − 1 など）の極限は、その式そのもの
    if !uses(t, x) {
        return Ok(Lim::Value(t.clone()));
    }
    // max・min は |a − b| の式に（絶対値の展開は、片側ごとに符号で決まる）
    let opened = without_max(t, x);
    let t = opened.as_ref().unwrap_or(t);
    let mut maps: Vec<(Map, &str)> = match to {
        Point::PlusInf => vec![(Map::Infinite(1), "")],
        Point::MinusInf => vec![(Map::Infinite(-1), "")],
        Point::Finite(a) => match side {
            1 => vec![(Map::Finite(a.clone(), 1), "右")],
            -1 => vec![(Map::Finite(a.clone(), -1), "左")],
            _ => vec![(Map::Finite(a.clone(), 1), "右"), (Map::Finite(a.clone(), -1), "左")],
        },
    };
    // 両側（実数の点）で、片側だけが実数の定義域の外（ln x・√x の左）なら、定義域は片側だけなので、もう片側の値にする（#322・#323）
    if let (Point::Finite(a), 2) = (to, maps.len()) {
        if is_real(a) {
            let out: Vec<bool> = maps.iter().map(|(m, _)| outside_domain(t, x, m)).collect();
            if out[0] != out[1] {
                maps.retain(|(m, _)| !outside_domain(t, x, m));
            }
        }
    }
    for (m, _) in &maps {
        if oscillates(t, x, m) {
            return Err(Stop::NotExist("振動します（三角関数の中身が発散します）".into()));
        }
    }
    let mut results = Vec::new();
    for (m, name) in &maps {
        // |u| は、近づく先のそばでの u の符号で外す（|h| − |−h| が 0 とわかるように）
        let settled = without_abs(t, x, m);
        let t = settled.as_ref().unwrap_or(t);
        results.push((if uses(t, x) { one_sided(t, x, m) } else { Ok(Lim::Value(t.clone())) }, *name));
    }
    if results.len() == 1 {
        return results.pop().unwrap().0;
    }
    let (right, left) = (&results[0].0, &results[1].0);
    match (right, left) {
        (Ok(r), Ok(l)) => {
            // 片側の値が実数にならないなら、定義域が片側だけ
            let real = |v: &Lim| match v {
                Lim::Value(t) => is_real(t),
                _ => true,
            };
            match (real(r), real(l)) {
                (true, false) => return Ok(r.clone()),
                (false, true) => return Ok(l.clone()),
                _ => {}
            }
            if same(r, l) {
                Ok(r.clone())
            } else {
                Err(Stop::NotExist(format!("左からは {}、右からは {} に近づきます", text(l), text(r))))
            }
        }
        (Err(Stop::TimeUp), _) | (_, Err(Stop::TimeUp)) => Err(Stop::TimeUp),
        (Ok(r), Err(_)) => Err(Stop::NotFound(format!("左からの極限が求められません（右からは {}）", text(r)))),
        (Err(e), _) => Err(e.clone()),
    }
}

/// 定数の点の値として、π などを含む有限の値か
pub fn finite_point(t: &Term) -> bool {
    t.is_number() && !matches!(t, Term::Atom(Atom::I))
}


fn uses(t: &Term, x: &str) -> bool {
    match t {
        Term::Sym(s) => s == x,
        Term::Num(_) | Term::Atom(_) => false,
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) | Term::Tuple(v) | Term::List(v) | Term::Matrix(_, _, v) => v.iter().any(|a| uses(a, x)),
        Term::Pow(a, b) => uses(a, x) || uses(b, x),
    }
}

/// 振動して極限が無いときの、下極限と上極限。中身の発散する $\sin\theta$・$\cos\theta$ の $\theta$ が 1 種類で、$t$ がその多項式のときだけ。
///
/// $\theta(x)$ は近づく先のそばで連続に $\pm\infty$ へ行くので、どんなに近くでも全部の角度を通る。だから $t=P(\sin\theta,\cos\theta;x)$ の
/// 係数が極限を持てば、上極限は $P$ の円周 $s^2+c^2=1$ の上での最大（標本ではなく、式から決まる）
pub fn swing(t: &Term, x: &str, to: &Point, side: i32) -> Option<(Lim, Lim)> {
    if side == 0 && matches!(to, Point::Finite(_)) {
        let ((l1, h1), (l2, h2)) = (swing(t, x, to, 1)?, swing(t, x, to, -1)?);
        return Some((extreme(l1, l2, false)?, extreme(h1, h2, true)?));
    }
    let map = match to {
        Point::PlusInf => Map::Infinite(1),
        Point::MinusInf => Map::Infinite(-1),
        Point::Finite(a) => Map::Finite(a.clone(), side),
    };
    if let Ok(l) = one_sided(t, x, &map) {
        return Some((l.clone(), l));
    }
    let t = super::commands::expand(t);
    let mut angle: Option<Term> = None;
    if !angles(&t, x, &map, &mut angle) {
        return None;
    }
    let angle = angle?;
    let (s, c) = ("#sin", "#cos");
    let flat = super::commands::expand(&put_waves(&t, &angle, s, c));
    // 単項式ごとの係数の極限
    let items = match &flat {
        Term::Add(v) => v.clone(),
        _ => vec![flat.clone()],
    };
    let mut parts: std::collections::BTreeMap<(i64, i64), Vec<Term>> = Default::default();
    for item in items {
        let (mut i, mut j, mut rest) = (0, 0, Vec::new());
        for f in if let Term::Mul(v) = &item { v.clone() } else { vec![item.clone()] } {
            let (b, n) = match &f {
                Term::Pow(b, e) => (&**b, e.as_rat().and_then(num::as_int).and_then(|n| i64::try_from(n).ok())),
                _ => (&f, Some(1)),
            };
            match (b, n) {
                (Term::Sym(v), Some(n)) if v == s && n > 0 => i += n,
                (Term::Sym(v), Some(n)) if v == c && n > 0 => j += n,
                _ => rest.push(f.clone()),
            }
        }
        parts.entry((i, j)).or_default().push(mul(rest));
    }
    let mut wild = Vec::new();
    let mut fixed: Vec<((i64, i64), Term)> = Vec::new();
    for (at, v) in parts {
        let f = add(v);
        if uses(&f, s) || uses(&f, c) {
            return None;
        }
        match if uses(&f, x) { one_sided(&f, x, &map).ok()? } else { Lim::Value(f) } {
            Lim::Value(v) if is_real(&v) => fixed.push((at, v)),
            Lim::Value(_) => return None,
            _ => wild.push(at),
        }
    }
    match wild[..] {
        [] => {}
        // 大きくなる係数が 1 つで、sinθ（cosθ）の奇数乗なら、上にも下にも限りない
        [(i, 0)] | [(0, i)] if i % 2 == 1 => return Some((Lim::MinusInf, Lim::PlusInf)),
        _ => return None,
    }
    fixed.retain(|(_, v)| !v.is_zero());
    let of = |i, j| fixed.iter().find(|p| p.0 == (i, j)).map_or_else(Term::zero, |p| p.1.clone());
    let ends = |low: Term, high: Term| Some((Lim::Value(low), Lim::Value(high)));
    if fixed.iter().all(|((i, j), _)| i + j <= 1) {
        // c + a sinθ + b cosθ は c ± √(a²+b²)
        let r = pow(add(vec![mul(vec![of(1, 0), of(1, 0)]), mul(vec![of(0, 1), of(0, 1)])]), Term::rat(1, 2));
        return ends(add(vec![of(0, 0), neg(r.clone())]), add(vec![of(0, 0), r]));
    }
    let one_wave = fixed.iter().all(|((i, _), _)| *i == 0) || fixed.iter().all(|((_, j), _)| *j == 0);
    if !one_wave || fixed.iter().any(|((i, j), _)| i + j > 3) {
        return None;
    }
    // 1 種類の波の 3 次までの多項式: 区間 [−1, 1] の端と、導関数の 0 で決まる
    let k = |n: i64| if fixed.iter().all(|((i, _), _)| *i == 0) { of(0, n) } else { of(n, 0) };
    let p = |u: &Term| add((0..=3).map(|n| mul(vec![k(n), pow(u.clone(), Term::int(n))])).collect());
    let mut at = vec![Term::int(-1), Term::one()];
    let (a, b, d) = (mul(vec![Term::int(3), k(3)]), mul(vec![Term::int(2), k(2)]), k(1));
    if a.is_zero() {
        at.push(mul(vec![neg(d), pow(b, Term::int(-1))]));
    } else {
        let disc = add(vec![mul(vec![b.clone(), b.clone()]), mul(vec![Term::int(-4), a.clone(), d])]);
        if sign(&disc).is_some_and(|s| s >= 0) {
            let r = pow(disc, Term::rat(1, 2));
            at.extend([r.clone(), neg(r)].map(|r| mul(vec![add(vec![neg(b.clone()), r]), pow(mul(vec![Term::int(2), a.clone()]), Term::int(-1))])));
        }
    }
    let inside = |u: &Term| super::ball::eval(u, 80).is_ok_and(|v| v.to_f64().0.abs() <= 1.0);
    let values: Vec<Term> = at.iter().filter(|u| inside(u)).map(p).collect();
    let mut out = (Lim::Value(values[0].clone()), Lim::Value(values[0].clone()));
    for v in &values[1..] {
        out = (extreme(out.0, Lim::Value(v.clone()), false)?, extreme(out.1, Lim::Value(v.clone()), true)?);
    }
    Some(out)
}

/// 2 つの値の、大きい方（`up`）か小さい方
fn extreme(a: Lim, b: Lim, up: bool) -> Option<Lim> {
    let first = match (&a, &b) {
        (Lim::PlusInf, _) | (_, Lim::MinusInf) => true,
        (_, Lim::PlusInf) | (Lim::MinusInf, _) => false,
        (Lim::Value(p), Lim::Value(q)) => {
            let d = add(vec![p.clone(), neg(q.clone())]);
            d.is_zero() || sign(&d)? >= 0
        }
    };
    Some(if first == up { a } else { b })
}

/// 中身の発散する sin・cos の中身を集める。2 種類以上・sin と cos のほかの発散する有界な関数があれば偽
fn angles(t: &Term, x: &str, map: &Map, out: &mut Option<Term>) -> bool {
    match t {
        Term::Fn(Func::Sin | Func::Cos, a) if a.len() == 1 && oscillates(t, x, map) => {
            real_near(&a[0], x, map) && match out {
                Some(o) => *o == a[0],
                None => {
                    *out = Some(a[0].clone());
                    true
                }
            }
        }
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) => v.iter().all(|u| angles(u, x, map, out)),
        Term::Pow(b, e) => angles(b, x, map, out) && angles(e, x, map, out),
        Term::Num(_) | Term::Atom(_) | Term::Sym(_) => true,
        _ => false,
    }
}

fn put_waves(t: &Term, angle: &Term, s: &str, c: &str) -> Term {
    let go = |u: &Term| put_waves(u, angle, s, c);
    match t {
        Term::Fn(Func::Sin, a) if a[0] == *angle => Term::Sym(s.into()),
        Term::Fn(Func::Cos, a) if a[0] == *angle => Term::Sym(c.into()),
        Term::Fn(f, a) => call(*f, a.iter().map(go).collect()),
        Term::Add(v) => add(v.iter().map(go).collect()),
        Term::Mul(v) => mul(v.iter().map(go).collect()),
        Term::Pow(b, e) => pow(go(b), go(e)),
        _ => t.clone(),
    }
}

/// 上極限（`up`）・下極限の値の文「上極限は 1、下極限は −1」
pub fn swing_text(t: &Term, x: &str, to: &Point, side: i32) -> Option<String> {
    let (low, high) = swing(t, x, to, side)?;
    Some(format!("上極限は {}、下極限は {}", text(&high), text(&low)))
}
