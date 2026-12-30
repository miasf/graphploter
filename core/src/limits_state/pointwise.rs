//! 各点での極限の主張 $\forall x\in X,\ \lim_{n\to\infty}f_n(x)=0$（級数・広義積分も）。
//!
//! 文字 x の範囲ごとの値（[`super::row::of_letter`]。$x^n$ なら $-1<x<1$ で 0・$x=1$ で 1）を、X の区間と重ねて比べる。
//! 1 点でも値が違うか、値の無い所があれば偽（その点を反例に）。範囲が決まらない所が残れば、答えない。

use super::cases::{between, Range};
use super::State;
use crate::eval::Params;
use crate::exact::{definite::cmp_points, diff::subst_checked, limit::Point, term::{sub, Term}, zero_test};
use crate::parser::{Expr, Formula, Rel, SetE};
use std::cmp::Ordering;

/// 範囲の文字の、計算の中での名前（x は座標なので、そのままでは文字として残らない）
pub(crate) const LETTER: &str = "#p";

type End = Option<(Term, bool)>;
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
    for part in super::row::of_letter(&e, LETTER, params)? {
        if meeting(&part, &lo, &hi).ok()?.is_none() {
            continue;
        }
        let (value, told) = match &part.state {
            Some(State::Value(v)) => (Some(v.clone()), String::new()),
            Some(s @ (State::Infinite(_) | State::Oscillates | State::Cancels)) => (None, s.told()),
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

fn order(a: &Term, b: &Term) -> Option<Ordering> {
    cmp_points(&Point::Finite(a.clone()), &Point::Finite(b.clone()))
}

/// 2 つの端の、内側のほう（`up` は下の端どうし）
fn inner(a: &End, b: &End, up: bool) -> Option<End> {
    let (Some(p), Some(q)) = (a, b) else { return Some(a.clone().or_else(|| b.clone())) };
    Some(Some(match order(&p.0, &q.0)? {
        Ordering::Equal => (p.0.clone(), p.1 && q.1),
        o if (o == Ordering::Greater) == up => p.clone(),
        _ => q.clone(),
    }))
}

/// 範囲と区間の重なりの中の、試す点（空なら None）。大小が決まらなければ Err
fn meeting(r: &Range, lo: &End, hi: &End) -> Result<Option<Term>, ()> {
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

/// 行の答えの文。この形でないか、決まらなければ None
pub(crate) fn answer(source: &str, params: &Params) -> Option<String> {
    if !source.trim_start().starts_with("@forall(") || !["@lim(", "@seqlim(", "∞"].iter().any(|m| source.contains(m)) {
        return None;
    }
    judged(&crate::parser::parse_formula(source, &crate::expand::names()).ok()?, params)
}

/// [`answer`] の、読んだ文から
pub(crate) fn judged(f: &Formula, params: &Params) -> Option<String> {
    let Formula::Quant { exists: false, var, range: Some(set), body } = f else { return None };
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
    let holds = format!("成り立つ（真）。範囲のどの {x} でも");
    let (lo, hi) = interval(set, params, 0)?;
    let letter = [LETTER.to_string()];
    let Some(list) = super::row::of_letter(whole, LETTER, params) else {
        if crate::discrete::letters::proved(whole, other, &letter, &[], params) {
            return Some(holds);
        }
        // 範囲ごとの値が出なくても、1 点で違えば偽
        let ends = [&lo, &hi].map(|e| e.as_ref().filter(|e| e.1).map(|e| e.0.clone()));
        let inside = between(lo.as_ref().map(|e| &e.0), hi.as_ref().map(|e| &e.0)).map_or_else(|_| Vec::new(), Vec::from);
        return inside.into_iter().chain(ends.into_iter().flatten()).find_map(|at| {
            let here = |e: &Expr| crate::judge::closed::expr(&at).map(|p| e.substitute(&|v| (v == LETTER).then(|| p.clone())));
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
    let g = crate::exact::convert::Converter::new(&defs, params).with_letters(&letter, &[], other).ok()?;
    let mut unsettled = false;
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
            Some(s @ (State::Infinite(_) | State::Oscillates | State::Cancels)) => return Some(told(s.told())),
            _ => unsettled = true,
        }
    }
    (!unsettled).then_some(holds)
}
