//! 複素数の入った有限集合の要素の全部: $\{z\in G\mid z^2=1\}$・$\{(z,w)\in G\times G\mid zw=1\}$・$\{z\mid z^4=1\}\cap\mathbb R$・$\{z^2\mid z\in G\}$。
//!
//! 動く範囲が、並べた集合（$G=\{1,-1,i,-i\}$）か方程式の解の全部なら、要素を 1 つずつ条件に入れて正確に調べる。
//! 1 つでも決まらなければ None（個数を言わない）。実数だけの集合は、今までの道が数える

use super::region::lower;
use super::statement::{exactly, listed_in};
use crate::logic::{conjuncts, substitute, tuple_of};
use crate::parser::{uses_i, BinOp, Expr, Formula, SetE};

/// 調べる組の数の限り
const PAIRS: usize = 20_000;

type Points = Vec<Vec<Expr>>;

/// 複素数の入った有限集合の、違う要素の数。複素数が無い・有限個と決まらないなら None
pub(crate) fn count(s: &SetE) -> Option<usize> {
    points(s).map(|v| v.len())
}

/// 複素数の入った有限集合の、違う要素の全部
pub(crate) fn points(s: &SetE) -> Option<Points> {
    crate::expand::trial(|| {
        let all = distinct(listed(s, 0)?)?;
        // 書いてある集合に複素数が無ければ、今までの道の仕事
        (super::is_complex(s) || mentions(s, 0)).then_some(all)
    })
}

/// 集合の中（名前の先も）に虚数単位か複素数の集合があるか
fn mentions(s: &SetE, depth: usize) -> bool {
    if depth > super::DEPTH {
        return false;
    }
    let go = |s: &SetE| mentions(s, depth + 1);
    match s {
        SetE::Named(n) => crate::expand::set_def_written(n).is_some_and(|s| go(&s)),
        SetE::Finite(v) => v.iter().any(uses_i),
        SetE::Numbers(c) => *c == 'ℂ',
        SetE::Product(v) => v.iter().any(go),
        SetE::Union(a, b) | SetE::Inter(a, b) | SetE::Diff(a, b) | SetE::SymDiff(a, b) => go(a) || go(b),
        SetE::Builder { point, cond } => uses_i(point) || conjuncts(cond).into_iter().any(|f| matches!(f, Formula::In(_, s) if go(s))),
        _ => false,
    }
}

fn holds(f: &Formula) -> Option<bool> {
    exactly(&lower(f)?, &crate::expand::sliders())
}

fn items(e: &Expr) -> Vec<Expr> {
    if let Expr::Tuple(v) = e { v.clone() } else { vec![e.clone()] }
}

fn listed(s: &SetE, depth: usize) -> Option<Points> {
    if depth > super::DEPTH {
        return None;
    }
    let go = |s: &SetE| listed(s, depth + 1);
    let keep = |v: Points, s: &SetE, want: bool| -> Option<Points> {
        let mut out = Vec::new();
        for p in v {
            // 成分の数の違う集合とは比べない
            if holds(&Formula::In(tuple_of(p.clone()), s.clone()))? == want {
                out.push(p);
            }
        }
        Some(out)
    };
    match s {
        SetE::Empty => Some(Vec::new()),
        SetE::Named(n) => go(&crate::expand::set_def_written(n)?),
        SetE::Finite(v) => Some(v.iter().map(items).collect()),
        SetE::Product(v) => v.iter().try_fold(vec![Vec::new()], |acc: Points, s| {
            let next = go(s)?;
            (acc.len() * next.len() <= PAIRS).then(|| acc.iter().flat_map(|a| next.iter().map(move |b| a.iter().chain(b).cloned().collect())).collect())
        }),
        SetE::Union(a, b) => Some(go(a)?.into_iter().chain(go(b)?).collect()),
        SetE::Diff(a, b) => keep(go(a)?, b, false),
        SetE::Inter(a, b) => match go(a) {
            Some(v) => keep(v, b, true),
            None => keep(go(b)?, a, true),
        },
        SetE::SymDiff(a, b) => Some(keep(go(a)?, b, false)?.into_iter().chain(keep(go(b)?, a, false)?).collect()),
        SetE::Builder { point, cond } => match listed_in(s, depth) {
            Some(v) => Some(v.iter().map(items).collect()),
            None => chosen(point, cond, depth),
        },
        _ => None,
    }
}

/// 内包の、動く文字の範囲がどれも並べられるとき
fn chosen(point: &Expr, cond: &Formula, depth: usize) -> Option<Points> {
    let parts = conjuncts(cond);
    let mut ranges: Vec<(Vec<String>, Points)> = Vec::new();
    let mut rest: Vec<&Formula> = Vec::new();
    for f in parts {
        let names = match f {
            Formula::In(p, _) => items(p).into_iter().map(|e| if let Expr::Var(v) = e { Some(v) } else { None }).collect::<Option<Vec<String>>>(),
            _ => None,
        };
        let new = |v: &String| !ranges.iter().any(|r| r.0.contains(v)) && !crate::expand::is_slider(v);
        match (f, names.filter(|v| v.iter().all(new))) {
            (Formula::In(_, s), Some(v)) => match listed(s, depth + 1) {
                Some(all) if all.iter().all(|p| p.len() == v.len()) => ranges.push((v, all)),
                _ => rest.push(f),
            },
            _ => rest.push(f),
        }
    }
    let names: Vec<&String> = ranges.iter().flat_map(|r| &r.0).collect();
    let mut used = Vec::new();
    point.collect_vars(&mut used);
    if names.is_empty() || used.iter().any(|v| !names.contains(&v) && !crate::expand::is_slider(v)) {
        return None;
    }
    let total = ranges.iter().try_fold(1usize, |n, r| n.checked_mul(r.1.len()))?;
    if total > PAIRS {
        return None;
    }
    let mut out = Vec::new();
    for k in 0..total {
        let mut left = k;
        let mut at: Vec<(&String, &Expr)> = Vec::new();
        for (names, all) in &ranges {
            at.extend(names.iter().zip(&all[left % all.len()]));
            left /= all.len();
        }
        let put = |v: &str| at.iter().find(|x| x.0 == v).map(|x| x.1.clone());
        let mut inside = true;
        for f in &rest {
            if !holds(&substitute(f, &put))? {
                inside = false;
                break;
            }
        }
        if inside {
            out.push(items(&point.substitute(&put)));
        }
    }
    Some(out)
}

/// 同じ値の要素を 1 つに。値の近い 2 つが同じかどうか決まらなければ None
fn distinct(all: Points) -> Option<Points> {
    let params = crate::expand::sliders();
    let value = |e: &Expr| -> Option<num_complex::Complex64> {
        let e = crate::expand::expand(e, &params).ok()?;
        let p = crate::eval::with_real_strict(false, || crate::eval::Program::compile_with(&e, &[], &params)).ok()?;
        let mut v = [num_complex::Complex64::new(0.0, 0.0)];
        crate::eval::with_real_strict(false, || p.eval_batch(&[], &mut v));
        (v[0].re.is_finite() && v[0].im.is_finite()).then_some(v[0])
    };
    let mut out: Vec<(Vec<num_complex::Complex64>, Vec<Expr>)> = Vec::new();
    for p in all {
        let v: Vec<num_complex::Complex64> = p.iter().map(value).collect::<Option<_>>()?;
        let mut again = false;
        for (w, q) in out.iter().filter(|(w, _)| w.len() == v.len() && w.iter().zip(&v).all(|(a, b)| (a - b).norm() <= 1e-9 * (1.0 + a.norm()))) {
            debug_assert_eq!(w.len(), q.len());
            let mut same = true;
            for (a, b) in p.iter().zip(q) {
                let gap = Expr::Bin(BinOp::Sub, Box::new(a.clone()), Box::new(b.clone()));
                let chain = crate::parser::Chain { exprs: vec![gap, Expr::Num(0.0)], rels: vec![crate::parser::Rel::Eq], pos: vec![0, 0] };
                same &= holds(&Formula::Chain(chain))?;
            }
            again |= same;
        }
        if !again {
            out.push((v, p));
        }
    }
    Some(out.into_iter().map(|x| x.1).collect())
}

/// 並べた複素数の集合の上の文 $\forall z,w\in G\ (zw\in G)$ の反例・$\exists z\in G\ (z^2=1)$ の例「z = i、w = i」。
/// 外側から続く同じ向きの量化の、元の組を順に入れて探す
pub(crate) fn witness(source: &str) -> Option<String> {
    crate::expand::trial(|| {
        let mut f = super::written(|| crate::parser::parse_formula(source, &crate::expand::names())).ok()?;
        let Formula::Quant { exists: kind, .. } = f else { return None };
        let mut ranges: Vec<(String, Vec<Expr>)> = Vec::new();
        while let Formula::Quant { exists, var, range: Some(s), body } = &f {
            if *exists != kind {
                break;
            }
            let all: Vec<Expr> = listed(s, 0)?.into_iter().map(tuple_of).collect();
            ranges.push((var.clone(), all));
            f = (**body).clone();
        }
        let total = ranges.iter().try_fold(1usize, |n, r| n.checked_mul(r.1.len())).filter(|n| *n <= PAIRS)?;
        (0..total).find_map(|k| {
            let mut left = k;
            let mut at: Vec<(&str, &Expr)> = Vec::new();
            // 後ろの文字ほど速く回す
            for (v, all) in ranges.iter().rev() {
                at.push((v, &all[left % all.len()]));
                left /= all.len();
            }
            at.reverse();
            let here = substitute(&f, &|v: &str| at.iter().find(|x| x.0 == v).map(|x| x.1.clone()));
            let shown = |e: &Expr| super::statement::text(&super::region::split(e));
            (holds(&here)? == kind).then(|| at.iter().map(|(v, e)| format!("{} = {}", crate::bound::shown(v), shown(e))).collect::<Vec<_>>().join("、"))
        })
    })
}
