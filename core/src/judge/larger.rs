//! $\max(a,b)$・$\min(a,b)$ の入った ∀ の文を、どちらが大きいかで分けた文に直す。
//!
//! $\forall x\ \max(0,x)\le\ln(1+e^x)$ は、$\forall x\,(x\le0\Rightarrow0\le\ln(1+e^x))$ と $\forall x\,(0\le x\Rightarrow x\le\ln(1+e^x))$ の両方。
//! 1 文字の条件 $x\le c$・$c\le x$ は、∀ の範囲に移す

use crate::eval::Params;
use crate::functions::Func;
use crate::parser::{Chain, Expr, Formula, Rel, SetE};

/// 答えの注
pub(super) const WHY: &str = "max・min の中のどちらが大きいかで、場合を分けて調べました";
/// 分ける回数の上限（場合の数は 2 の累乗）
const TIMES: usize = 4;

/// 中に max・min の無い、max・min の 1 つ
fn first(f: &Formula) -> Option<(Func, Expr, Expr)> {
    let found = std::cell::RefCell::new(None);
    let is = |e: &Expr| matches!(e, Expr::Call(Func::Max | Func::Min, v) if v.len() == 2);
    let _ = f.rewrite_exprs(&|e| {
        if let (true, Expr::Call(g, v)) = (is(e), e) {
            let inside = std::cell::Cell::new(false);
            v.iter().for_each(|a| {
                let _ = a.rewrite(&|e| {
                    inside.set(inside.get() || is(e));
                    None
                });
            });
            if !inside.get() && found.borrow().is_none() {
                *found.borrow_mut() = Some((*g, v[0].clone(), v[1].clone()));
            }
        }
        None
    });
    found.into_inner()
}

/// ∀ だけの文を、場合に分けて直す。当てはまらなければ None
pub(super) fn split(f: &Formula, params: &Params) -> Option<Formula> {
    let mut heads = Vec::new();
    let mut body = f;
    while let Formula::Quant { exists: false, var, range, body: b } = body {
        heads.push((var, range));
        body = b;
    }
    // 中の ∃・Σ・∫ で決めた文字が max の中に入る文は読まない
    if heads.is_empty() || !plain(body) {
        return None;
    }
    let letters: Vec<&String> = heads.iter().map(|h| h.0).collect();
    let mut cases: Vec<(Vec<Formula>, Formula)> = vec![(Vec::new(), body.clone())];
    for k in 0..=TIMES {
        let Some((func, a, b)) = cases.iter().find_map(|c| first(&c.1)) else { break };
        let mut free = Vec::new();
        a.collect_vars(&mut free);
        b.collect_vars(&mut free);
        if k == TIMES || free.iter().any(|n| !letters.contains(&n) && !params.contains_key(n)) {
            return None;
        }
        let whole = Expr::Call(func, vec![a.clone(), b.clone()]);
        let le = |a: &Expr, b: &Expr| Formula::Chain(Chain { exprs: vec![a.clone(), b.clone()], rels: vec![Rel::Le], pos: vec![0, 0] });
        cases = cases
            .into_iter()
            .flat_map(|(when, f)| {
                let (big, small) = if func == Func::Max { (&b, &a) } else { (&a, &b) };
                [(le(&a, &b), big.clone()), (le(&b, &a), small.clone())].map(|(c, to)| {
                    let mut when = when.clone();
                    when.push(c);
                    (when, f.rewrite_exprs(&|e| (*e == whole).then(|| to.clone())))
                })
            })
            .collect();
    }
    if cases.len() < 2 {
        return None;
    }
    let close = |(mut when, f): (Vec<Formula>, Formula)| {
        // 1 文字の文なら、x ≤ c・c ≤ x を範囲に
        let mut range = heads[heads.len() - 1].1.clone();
        if let [x] = letters.as_slice() {
            when.retain(|c| {
                let Formula::Chain(c) = c else { return true };
                let own = |e: &Expr| matches!(e, Expr::Var(v) if v == *x);
                let end = |e: &Expr| !e.uses_var(x);
                let side = match c.exprs.as_slice() {
                    [a, b] if own(a) && end(b) => SetE::Interval { lo: Expr::Num(f64::NEG_INFINITY), hi: b.clone(), lo_open: true, hi_open: false },
                    [a, b] if end(a) && own(b) => SetE::Interval { lo: a.clone(), hi: Expr::Num(f64::INFINITY), lo_open: false, hi_open: true },
                    _ => return true,
                };
                range = Some(Box::new(match range.take().map(|r| *r) {
                    None | Some(SetE::Numbers('ℝ')) => side,
                    Some(r) => SetE::Inter(Box::new(r), Box::new(side)),
                }));
                false
            });
        }
        let body = match when.len() {
            0 => f,
            1 => Formula::Implies(Box::new(when.remove(0)), Box::new(f)),
            _ => Formula::Implies(Box::new(Formula::And(when)), Box::new(f)),
        };
        heads.iter().rev().enumerate().fold(body, |f, (k, (v, r))| Formula::Quant { exists: false, var: (*v).clone(), range: if k == 0 { range.clone() } else { (*r).clone() }, body: Box::new(f) })
    };
    Some(Formula::And(cases.into_iter().map(close).collect()))
}

/// 量化・集合・Σ の無い、等式と不等式だけの文か
fn plain(f: &Formula) -> bool {
    let quiet = |e: &Expr| {
        let ok = std::cell::Cell::new(true);
        let _ = e.rewrite(&|e| {
            ok.set(ok.get() && !matches!(e, Expr::Binder { .. } | Expr::Cond(_)));
            None
        });
        ok.get()
    };
    match f {
        Formula::True | Formula::False => true,
        Formula::Chain(c) => c.exprs.iter().all(quiet),
        Formula::Ne(a, b) => quiet(a) && quiet(b),
        Formula::Not(a) => plain(a),
        Formula::And(v) | Formula::Or(v) => v.iter().all(plain),
        Formula::Iff(a, b) | Formula::Implies(a, b) => plain(a) && plain(b),
        _ => false,
    }
}
