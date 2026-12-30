//! 各点での極限の主張 $\forall x\in X,\ \lim_{n\to\infty}f_n(x)=0$（級数・広義積分も）。
//!
//! 文字 x の範囲ごとの値（[`super::row::of_letter`]。$x^n$ なら $-1<x<1$ で 0・$x=1$ で 1）を、X の区間と重ねて比べる。
//! 1 点でも値が違うか、値の無い所があれば偽（その点を反例に）。範囲が決まらない所が残れば、答えない。

use super::cases::{between, Range};
use super::{exceptions, State};
use crate::eval::Params;
use crate::exact::{definite::cmp_points, diff::subst_checked, limit::Point, term::{sub, Term}, zero_test};
use crate::parser::{Expr, Formula, Rel, SetE};
use std::cmp::Ordering;

/// 範囲の文字の、計算の中での名前（x は座標なので、そのままでは文字として残らない）
pub(crate) const LETTER: &str = "#p";

pub(super) type End = Option<(Term, bool)>;
/// 区間の下と上の端（None は無限大。印は端が入るか）
pub(crate) type Ends = (End, End);

/// 範囲 1 つでの、各点の極限
pub(crate) struct Piece {
    pub lo: End,
    pub hi: End,
    /// 極限の式（文字は [`LETTER`]）。値が無ければ None
    pub value: Option<Term>,
    pub told: String,
}

impl Piece {
    pub(crate) fn is_point(&self) -> bool {
        matches!((&self.lo, &self.hi), (Some(a), Some(b)) if a.0 == b.0)
    }
}

/// 集合の内側の点と、入っている端
pub(crate) fn samples(s: &SetE, params: &Params) -> Vec<Term> {
    let Some((lo, hi)) = interval(s, params, 0) else { return Vec::new() };
    let mut out = between(lo.as_ref().map(|e| &e.0), hi.as_ref().map(|e| &e.0)).map_or_else(|_| Vec::new(), Vec::from);
    out.extend([lo, hi].into_iter().flatten().filter(|e| e.1).map(|e| e.0));
    out
}

/// 数直線の区間 1 つの集合か
pub(crate) fn on_line(s: &SetE, params: &Params) -> bool {
    interval(s, params, 0).is_some()
}

pub(crate) fn ends(s: &SetE, params: &Params) -> Option<Ends> {
    interval(s, params, 0)
}

/// $\lim_{n\to\infty}f_n(x)$ の、集合 `set` の中の x の範囲ごとの答え（小さい順）。決まらない所があれば None
pub(crate) fn pieces(limit: &str, var: &str, set: &SetE, params: &Params) -> Option<Vec<Piece>> {
    let e = crate::parser::parse_with(limit, &crate::expand::names()).ok()?;
    let e = crate::views::with_members(&crate::expand::current_defs(), params, &e).substitute(&|v| (v == var).then(|| Expr::Var(LETTER.into())));
    let (lo, hi) = interval(set, params, 0)?;
    let mut out = Vec::new();
    let known = |r: &Range| matches!(&r.state, Some(State::Value(_))) || r.state.as_ref().is_some_and(valueless);
    let list = super::row::of_letter(&e, LETTER, params).and_then(|l| refined(&e, l, &lo, &hi, params)).filter(|l| l.iter().all(known));
    for part in list.or_else(|| super::each_letter::by_signs(&e, &lo, &hi, params))? {
        if meeting(&part, &lo, &hi).ok()?.is_none() {
            continue;
        }
        let (value, told) = match &part.state {
            Some(State::Value(v)) => (Some(v.clone()), String::new()),
            Some(s) if valueless(s) => (None, s.told()),
            _ => return None,
        };
        out.push(Piece { lo: inner(&part.lo, &lo, true)?, hi: inner(&part.hi, &hi, false)?, value, told });
    }
    (!out.is_empty()).then_some(out)
}

/// 集合を、区間 1 つに（名前は定義をたどる）
fn interval(s: &SetE, params: &Params, depth: usize) -> Option<(End, End)> {
    match s {
        SetE::Named(n) if depth < 8 => interval(&crate::expand::set_def(n)?, params, depth + 1),
        SetE::Numbers('ℝ') => Some((None, None)),
        // 画面の区間の行 X = [0,1] は {x ∣ x ∈ [0,1]}
        SetE::Builder { point: Expr::Var(v), cond } => match &**cond {
            Formula::In(Expr::Var(p), s) if p == v => interval(s, params, depth + 1),
            _ => None,
        },
        SetE::Interval { lo, hi, lo_open, hi_open } => {
            let defs = crate::expand::current_defs();
            let end = |e: &Expr, open: bool| -> Option<End> {
                if e.infinity_sign().is_some() {
                    return Some(None);
                }
                let t = crate::exact::convert::Converter::new(&defs, params).with_letters(&[], &[], e).ok()?;
                Some(Some((t, !open)))
            };
            Some((end(lo, *lo_open)?, end(hi, *hi_open)?))
        }
        _ => None,
    }
}

pub(super) fn order(a: &Term, b: &Term) -> Option<Ordering> {
    cmp_points(&Point::Finite(a.clone()), &Point::Finite(b.clone()))
}

/// 2 つの端の、内側のほう（`up` は下の端どうし）
pub(super) fn inner(a: &End, b: &End, up: bool) -> Option<End> {
    let (Some(p), Some(q)) = (a, b) else { return Some(a.clone().or_else(|| b.clone())) };
    Some(Some(match order(&p.0, &q.0)? {
        Ordering::Equal => (p.0.clone(), p.1 && q.1),
        o if (o == Ordering::Greater) == up => p.clone(),
        _ => q.clone(),
    }))
}

/// 範囲と区間の重なりの中の、試す点（空なら None）。大小が決まらなければ Err
pub(super) fn meeting(r: &Range, lo: &End, hi: &End) -> Result<Option<Term>, ()> {
    let (a, b) = (inner(&r.lo, lo, true).ok_or(())?, inner(&r.hi, hi, false).ok_or(())?);
    if let (Some((p, c)), Some((q, d))) = (&a, &b) {
        match order(p, q).ok_or(())? {
            Ordering::Greater => return Ok(None),
            Ordering::Equal => return Ok((*c && *d).then(|| p.clone())),
            Ordering::Less => {}
        }
    }
    between(a.as_ref().map(|e| &e.0), b.as_ref().map(|e| &e.0)).map(|v| Some(v[0].clone())).map_err(|_| ())
}

/// 値が無いと決まっているか
fn valueless(s: &State) -> bool {
    matches!(s, State::Infinite(_) | State::Oscillates | State::Cancels | State::Sides(..))
}

/// 端から、区間の式
pub(super) fn span(lo: &End, hi: &End) -> Option<SetE> {
    let far = |up: bool| crate::parser::parse("∞").ok().map(|e| if up { e } else { Expr::Neg(Box::new(e)) });
    let end = |e: &End, up: bool| match e {
        Some((t, _)) => crate::judge::closed::expr(t),
        None => far(up),
    };
    let open = |e: &End| e.as_ref().is_none_or(|e| !e.1);
    Some(SetE::Interval { lo: end(lo, false)?, hi: end(hi, true)?, lo_open: open(lo), hi_open: open(hi) })
}

/// 文字のままの計算では見落とす、例外の値（$\frac{nx^2}{nx^2+1}$ の $x=0$）を、1 点の範囲に分ける。挙げきれなければ None
fn refined(whole: &Expr, list: Vec<Range>, lo: &End, hi: &End, params: &Params) -> Option<Vec<Range>> {
    let limit = matches!(whole, Expr::Binder { op, .. } if matches!(op.as_str(), "lim" | "seqlim"));
    let defs = crate::expand::current_defs();
    let mut list = list;
    let set = span(lo, hi)?;
    for at in if limit { exceptions::points(whole, &set, params)? } else { exceptions::inside(whole, &set, params)? } {
        let p = crate::exact::convert::Converter::new(&defs, params).with_letters(&[], &[], &at).ok()?;
        let state = exceptions::state_at(whole, &at, params);
        let here = Some((p.clone(), true));
        let mut next = Vec::new();
        for r in list {
            if meeting(&r, &here, &here).ok()?.is_none() || matches!((&r.lo, &r.hi), (Some(a), Some(b)) if a.0 == b.0) {
                next.push(r);
                continue;
            }
            let same = matches!((&r.state, &state), (Some(State::Value(v)), Some(State::Value(w))) if subst_checked(v, LETTER, &p).is_ok_and(|v| super::shown_zero(&sub(v, w.clone()))));
            if same {
                next.push(r);
                continue;
            }
            let end = |e: &End| e.as_ref().is_some_and(|e| order(&e.0, &p) == Some(Ordering::Equal));
            if !end(&r.lo) {
                next.push(Range { lo: r.lo.clone(), hi: Some((p.clone(), false)), state: r.state.clone() });
            }
            next.push(Range { lo: here.clone(), hi: here.clone(), state: state.clone() });
            if !end(&r.hi) {
                next.push(Range { lo: Some((p.clone(), false)), hi: r.hi.clone(), state: r.state.clone() });
            }
        }
        list = next;
    }
    Some(list)
}

/// 行の答えの文。この形でないか、決まらなければ None
pub(crate) fn answer(source: &str, params: &Params) -> Option<String> {
    if !source.trim_start().starts_with("@forall(") || !["@lim(", "@seqlim(", "@int(", "∞"].iter().any(|m| source.contains(m)) {
        return None;
    }
    judged(&crate::parser::parse_formula(source, &crate::expand::names()).ok()?, params)
}

/// [`answer`] の、読んだ文から
pub(crate) fn judged(f: &Formula, params: &Params) -> Option<String> {
    let Formula::Quant { exists: false, var, range, body } = f else { return None };
    // 範囲の無い ∀x は、どの実数でも
    let set = range.as_deref().unwrap_or(&SetE::Numbers('ℝ'));
    // 番号の文は、実数の x ≥ 1 で真なら真
    if matches!(set, SetE::Numbers('ℕ')) {
        let up = SetE::Interval { lo: Expr::Num(1.0), hi: crate::parser::parse("∞").ok()?, lo_open: false, hi_open: true };
        let wide = Formula::Quant { exists: false, var: var.clone(), range: Some(Box::new(up)), body: body.clone() };
        return judged(&wide, params).filter(|t| t.starts_with("成り立つ（真）")).or_else(|| numbered_miss(var, body, params));
    }
    let Formula::Chain(chain) = &**body else { return None };
    let ([l, r], [Rel::Eq]) = (chain.exprs.as_slice(), chain.rels.as_slice()) else { return None };
    let defs = crate::expand::current_defs();
    // 番号つきの関数 f_n(x) は、定義の式に開いてから、x を文字に
    let opened = |e: &Expr| {
        let e = crate::views::with_members(&defs, params, e);
        e.substitute(&|v| (v == var).then(|| Expr::Var(LETTER.into())))
    };
    let (l, r) = (opened(l), opened(r));
    let limit = |e: &Expr| matches!(e, Expr::Binder { .. }) && super::eval::endless(e);
    let (whole, other, swapped) = match (limit(&l), limit(&r)) {
        (true, false) if !super::eval::endless(&r) => (&l, &r, false),
        (false, true) if !super::eval::endless(&l) => (&r, &l, true),
        _ => return None,
    };
    let x = crate::expand::screen_name(var);
    let holds = format!("成り立つ（真）。{}どの {x} でも", if range.is_some() { "範囲の" } else { "" });
    let (lo, hi) = interval(set, params, 0)?;
    let letter = [LETTER.to_string()];
    // 対数・累乗・指数・階乗の、増え方の順番で
    if super::growth::is_zero(other, params) && super::growth::vanishes(whole, &lo, &hi, params) {
        return Some(holds);
    }
    // ベキ級数の展開は、微分方程式と 0 での値で
    if super::taylor::shown(whole, other, &lo, &hi, params) {
        return Some(holds);
    }
    // 範囲に分けなくても、式のままの計算ではどの x でも等しい（文字は実数）
    let everywhere = || crate::discrete::letters::proved(whole, other, &letter, &[], params) || squeezed(whole, other, params);
    let g = crate::exact::convert::Converter::new(&defs, params).with_letters(&letter, &[], other).ok();
    let parts = super::row::of_letter(whole, LETTER, params);
    // 値の決まった範囲だけなら、それで。そうでなければ、式のままの計算で
    let plain = || everywhere().then(|| vec![Range { lo: None, hi: None, state: g.clone().map(State::Value) }]);
    let settled = |r: &Range| match &r.state {
        Some(State::Value(v)) => g.as_ref().is_some_and(|g| super::shown_zero(&sub(v.clone(), g.clone())) || super::apart(&sub(v.clone(), g.clone())).is_some()),
        Some(s) => valueless(s),
        None => false,
    };
    let found = if parts.as_ref().is_some_and(|l| l.iter().all(settled)) { parts } else { plain().or(parts) };
    let Some(list) = found.and_then(|l| refined(whole, l, &lo, &hi, params)) else {
        // 範囲ごとの値が出なくても、1 点で違えば偽
        let ends = [&lo, &hi].map(|e| e.as_ref().filter(|e| e.1).map(|e| e.0.clone()));
        let inside = between(lo.as_ref().map(|e| &e.0), hi.as_ref().map(|e| &e.0)).map_or_else(|_| Vec::new(), Vec::from);
        // 様子の変わりやすい 0・±1 と、その間の 1/2 も
        let usual = [Term::zero(), Term::one(), Term::int(-1), Term::rat(1, 2)].into_iter().filter(|t| {
            let here = Range { lo: Some((t.clone(), true)), hi: Some((t.clone(), true)), state: None };
            matches!(meeting(&here, &lo, &hi), Ok(Some(_)))
        });
        return inside.into_iter().chain(ends.into_iter().flatten()).chain(usual).find_map(|at| {
            let here = |e: &Expr| crate::judge::closed::expr(&at).map(|p| e.substitute(&|v| (v == LETTER).then(|| p.clone())));
            // 極限の値が無い点
            if let (true, Some(s)) = (limit_of(whole), exceptions::state_at(whole, &crate::judge::closed::expr(&at)?, params)) {
                if valueless(&s) {
                    let right = match super::eval::of_expr(&here(other)?, params, super::eval::WORK).0 {
                        Ok(State::Value(v)) if v.is_number() => super::number(&v),
                        _ => return None,
                    };
                    let [a, b] = if swapped { [right, s.told()] } else { [s.told(), right] };
                    return Some(format!("成り立たない（偽）。反例: {x} = {}（左 {a}、右 {b}）", super::number(&at)));
                }
            }
            let value = |e: &Expr| match super::eval::of_expr(&here(e)?, params, super::eval::WORK).0 {
                Ok(State::Value(v)) if v.is_number() => Some(v),
                _ => None,
            };
            let (a, b) = (value(whole)?, value(other)?);
            super::apart(&sub(a.clone(), b.clone()))?;
            let [a, b] = if swapped { [b, a] } else { [a, b] };
            Some(format!("成り立たない（偽）。反例: {x} = {}（左 {}、右 {}）", super::number(&at), super::number(&a), super::number(&b)))
        });
    };
    let g = g?;
    // 右辺に値の無い x があれば、真とは言わない
    let mut unsettled = match exceptions::gaps(other, &span(&lo, &hi)?, params) {
        Some(at) => at.iter().any(|at| !matches!(exceptions::state_at(other, at, params), Some(State::Value(_)))),
        None => true,
    };
    for part in &list {
        let Ok(at) = meeting(part, &lo, &hi) else {
            unsettled = true;
            continue;
        };
        let Some(at) = at else { continue };
        let right = subst_checked(&g, LETTER, &at).ok();
        let told = |value: String| {
            let right = right.as_ref().map_or_else(|| "値なし".to_string(), super::number);
            let [a, b] = if swapped { [right, value] } else { [value, right] };
            format!("成り立たない（偽）。反例: {x} = {}（左 {a}、右 {b}）", super::number(&at))
        };
        match &part.state {
            Some(State::Value(v)) => {
                let d = sub(v.clone(), g.clone());
                if d.is_zero() || zero_test::is_zero(&d, LETTER) == zero_test::Verdict::Zero {
                    continue;
                }
                let v = subst_checked(v, LETTER, &at).ok()?;
                let Some(right) = &right else { return Some(told(super::number(&v))) };
                match super::apart(&sub(v.clone(), right.clone())) {
                    Some(_) => return Some(told(super::number(&v))),
                    None => unsettled = true,
                }
            }
            Some(s) if valueless(s) => return Some(told(s.told())),
            _ => unsettled = true,
        }
    }
    (!unsettled).then_some(holds)
}

/// 番号の文 $\forall k\in\mathbb N\ \lim_{x\to\infty}\frac{e^x}{x^k}=0$ の反例を、小さい番号で
fn numbered_miss(var: &str, body: &Formula, params: &Params) -> Option<String> {
    let Formula::Chain(chain) = body else { return None };
    let ([l, r], [Rel::Eq]) = (chain.exprs.as_slice(), chain.rels.as_slice()) else { return None };
    if !limit_of(l) && !limit_of(r) {
        return None;
    }
    let defs = crate::expand::current_defs();
    let [l, r] = [l, r].map(|e| crate::views::with_members(&defs, params, e).substitute(&|v| (v == var).then(|| Expr::Var(LETTER.into()))));
    (1..=3).find_map(|k| {
        let at = Expr::Num(f64::from(k));
        let [a, b] = [exceptions::state_at(&l, &at, params)?, exceptions::state_at(&r, &at, params)?];
        let miss = match (&a, &b) {
            (State::Value(p), State::Value(q)) => super::apart(&sub(p.clone(), q.clone())).is_some(),
            (State::Value(_), s) | (s, State::Value(_)) => valueless(s),
            _ => false,
        };
        let told = |s: &State| if let State::Value(v) = s { super::number(v) } else { s.told() };
        miss.then(|| format!("成り立たない（偽）。反例: {} = {k}（左 {}、右 {}）", crate::expand::screen_name(var), told(&a), told(&b)))
    })
}

/// 1 つの極限の式か
fn limit_of(e: &Expr) -> bool {
    matches!(e, Expr::Binder { op, .. } if matches!(op.as_str(), "lim" | "seqlim"))
}

/// 有界な振動 $\sin u$・$\cos u$（u は実数）を掛けた項ばかりで、残りの因子が全部 0 に近づくか（$\frac{\sin nx}n\to0$。はさみうち）
fn squeezed(whole: &Expr, other: &Expr, params: &Params) -> bool {
    use crate::functions::Func;
    let Expr::Binder { op, var, args, body } = whole else { return false };
    if !matches!(op.as_str(), "lim" | "seqlim") || args.len() != 1 || args[0].infinity_sign() != Some(1) || var == LETTER {
        return false;
    }
    let defs = crate::expand::current_defs();
    let work = || -> Option<bool> {
        let term = |e: &Expr| crate::exact::convert::Converter::new(&defs, params).with_letters(&[LETTER.to_string(), var.clone()], &[], e).ok();
        if !term(other)?.is_zero() {
            return Some(false);
        }
        let t = crate::exact::commands::expand(&term(body)?);
        // 実数の文字と実数の係数だけなら、sin・cos の値は −1 以上 1 以下
        if crate::exact::term::has_i(&t) {
            return Some(false);
        }
        let parts = if let Term::Add(v) = t { v } else { vec![t] };
        Some(parts.into_iter().all(|p| {
            let factors = if let Term::Mul(v) = p { v } else { vec![p] };
            let plain = |f: &Term| matches!(f, Term::Fn(Func::Sin | Func::Cos, u) if u.len() == 1 && polynomial(&u[0]));
            let bounded = |f: &Term| plain(f) || matches!(f, Term::Pow(b, e) if plain(b) && e.as_rat().is_some_and(|q| q.is_int() && crate::exact::num::sign(q) > 0));
            let rest = crate::exact::term::mul(factors.into_iter().filter(|f| !bounded(f)).collect());
            matches!(crate::exact::limit::limit(&rest, var, &Point::PlusInf, 0), Ok(crate::exact::limit::Lim::Value(z)) if z.is_zero())
        }))
    };
    crate::exact::with_work_limit(crate::exact::DEFAULT_WORK / 5, work).0 == Some(true)
}

/// 文字の多項式か（文字が実数なら、値はいつも実数）
fn polynomial(t: &Term) -> bool {
    match t {
        Term::Num(_) | Term::Sym(_) => true,
        Term::Add(v) | Term::Mul(v) => v.iter().all(polynomial),
        Term::Pow(b, e) => polynomial(b) && e.as_rat().is_some_and(|q| q.is_int() && crate::exact::num::sign(q) > 0),
        _ => t.is_number() && crate::exact::ball::value(t, 64).is_ok_and(|b| b.is_real()),
    }
}
