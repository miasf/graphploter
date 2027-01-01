//! 1 点を抜く仮定 $\forall a>0\ (a\ne1\Rightarrow\varphi)$ を、その点の両側の区間に分けて。
//!
//! 範囲で抜いた $\forall a\in(0,\infty)\setminus\{1\}\ \varphi$・$\forall a\in(0,1)\cup(1,\infty)\ \varphi$ も同じ。
//! 対数の底 $\log_ab=\frac{\ln b}{\ln a}$ のように、抜いた点だけで値が無い式は、両側ではどこでも値がある

use super::Answer;
use crate::eval::Params;
use crate::functions::Func;
use crate::parser::{Expr, Formula, SetE};

/// 抜く点の数の上限（区間の組は 2 のべき）
const MOST: usize = 3;

/// 点を 1 つ抜いた範囲の、抜く前の範囲と点
fn punctured(range: &SetE) -> Option<(SetE, Expr)> {
    match range {
        SetE::Diff(a, b) => match (&**a, &**b) {
            (SetE::Interval { .. } | SetE::Numbers('ℝ'), SetE::Finite(points)) if points.len() == 1 => Some(((**a).clone(), points[0].clone())),
            _ => None,
        },
        SetE::Union(a, b) => match (&**a, &**b) {
            (SetE::Interval { lo, hi: c, lo_open, hi_open: true }, SetE::Interval { lo: d, hi, lo_open: true, hi_open }) if c == d => Some((SetE::Interval { lo: lo.clone(), hi: hi.clone(), lo_open: *lo_open, hi_open: *hi_open }, c.clone())),
            _ => None,
        },
        _ => None,
    }
}

pub(super) fn decide(f: &Formula, params: &Params) -> Option<Answer> {
    let (mut heads, mut at) = (Vec::new(), f);
    let mut holes: Vec<(usize, Expr)> = Vec::new();
    while let Formula::Quant { exists: false, var, range, body } = at {
        let whole = range.as_deref().and_then(punctured).filter(|(_, c)| super::rational(c).is_some());
        if let Some((_, c)) = &whole {
            holes.push((heads.len(), c.clone()));
        }
        heads.push((var.clone(), whole.map(|w| w.0).or_else(|| range.as_deref().cloned())));
        at = body;
    }
    let (given, then) = match at {
        Formula::Implies(given, then) => ((**given).clone(), then.clone()),
        _ if !holes.is_empty() => (Formula::True, Box::new(at.clone())),
        _ => return None,
    };
    // 対数のある式だけ（多項式は、代数の道がそのまま答える）
    let logs = std::cell::Cell::new(false);
    let _ = then.rewrite_exprs(&|e| {
        logs.set(logs.get() || matches!(e, Expr::Call(Func::Ln | Func::Log10, _)) || matches!(e, Expr::Op { op, .. } if op.starts_with("log")) || matches!(e, Expr::Binder { op, .. } if op.starts_with("log")));
        None
    });
    if !logs.get() {
        return None;
    }
    let mut rest = Vec::new();
    for g in crate::logic::conjuncts(&given).into_iter().filter(|g| !matches!(g, Formula::True)) {
        let hole = match g {
            Formula::Ne(Expr::Var(v), c) | Formula::Ne(c, Expr::Var(v)) if super::rational(c).is_some() => heads.iter().position(|h| h.0 == *v).map(|k| (k, c.clone())),
            _ => None,
        };
        match hole {
            Some(h) if !holes.iter().any(|o| o.0 == h.0) => holes.push(h),
            Some(_) => return None,
            None => rest.push(g.clone()),
        }
    }
    if holes.is_empty() || holes.len() > MOST {
        return None;
    }
    let body = match rest.len() {
        0 => (*then).clone(),
        1 => Formula::Implies(Box::new(rest.remove(0)), then.clone()),
        _ => Formula::Implies(Box::new(Formula::And(rest)), then.clone()),
    };
    for way in 0..1usize << holes.len() {
        let mut heads = heads.clone();
        for (j, (k, c)) in holes.iter().enumerate() {
            let far = crate::parser::parse("∞").ok()?;
            let (lo, hi, lo_open, hi_open) = match &heads[*k].1 {
                None | Some(SetE::Numbers('ℝ')) => (Expr::Neg(Box::new(far.clone())), far, true, true),
                Some(SetE::Interval { lo, hi, lo_open, hi_open }) => (lo.clone(), hi.clone(), *lo_open, *hi_open),
                _ => return None,
            };
            let below = way >> j & 1 == 0;
            // 抜く点が範囲の内側にあるときだけ
            let c0 = super::rational(c)?;
            if lo.infinity_sign().is_none() && super::rational(&lo)? >= c0 || hi.infinity_sign().is_none() && super::rational(&hi)? <= c0 {
                return None;
            }
            heads[*k].1 = Some(if below { SetE::Interval { lo, hi: c.clone(), lo_open, hi_open: true } } else { SetE::Interval { lo: c.clone(), hi, lo_open: true, hi_open } });
        }
        let whole = heads.into_iter().rev().fold(body.clone(), |f, (var, range)| Formula::Quant { exists: false, var, range: range.map(Box::new), body: Box::new(f) });
        match super::decide(&whole, params)?.0 {
            Answer::Known(true, _) => {}
            found @ Answer::Known(false, _) => return Some(found),
            Answer::Open { .. } => return None,
        }
    }
    Some(Answer::Known(true, Vec::new()))
}
