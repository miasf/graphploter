//! 条件で書いた関係の所属 $(x,y)\in R$・$R=\{(x,y)\in\mathbb N^2\mid x\mid y\}$ を、条件の文に開く。
//!
//! $x\in\mathbb N$ を動く文の中の $x\in\mathbb N$ は、いつも成り立つので外す。残るのは $x\mid y$ だけになり、
//! 割り切ることの決まりなど、関係を集合にしないで書いた文と同じ道が使える。意味は変わらない

use crate::parser::{Expr, Formula, SetE};

/// 開いた文。開く所が無ければ None
pub(super) fn unfolded(f: &Formula) -> Option<Formula> {
    let mut changed = false;
    let out = walk(f, &mut Vec::new(), &mut changed, 0);
    changed.then_some(out)
}

type Bound = Vec<(String, Option<SetE>)>;

fn walk(f: &Formula, bound: &mut Bound, changed: &mut bool, depth: usize) -> Formula {
    let mut go = |g: &Formula| walk(g, bound, changed, depth);
    match f {
        Formula::Quant { exists, var, range, body } => {
            bound.push((var.clone(), range.as_deref().cloned()));
            let body = walk(body, bound, changed, depth);
            bound.pop();
            Formula::Quant { exists: *exists, var: var.clone(), range: range.clone(), body: Box::new(body) }
        }
        Formula::Not(a) => match go(a) {
            Formula::True => Formula::False,
            Formula::False => Formula::True,
            a => Formula::Not(Box::new(a)),
        },
        Formula::And(v) => {
            let parts: Vec<Formula> = v.iter().map(go).filter(|p| *p != Formula::True).collect();
            joined(parts)
        }
        Formula::Or(v) => {
            let parts: Vec<Formula> = v.iter().map(go).collect();
            if parts.contains(&Formula::True) { Formula::True } else { Formula::Or(parts) }
        }
        Formula::Implies(a, b) => {
            let (a, b) = (go(a), go(b));
            match (a, b) {
                (_, Formula::True) => Formula::True,
                (Formula::True, b) => b,
                (a, b) => Formula::Implies(Box::new(a), Box::new(b)),
            }
        }
        Formula::Iff(a, b) => Formula::Iff(Box::new(go(a)), Box::new(go(b))),
        Formula::In(p, s) => member(p, s, bound, changed, depth).unwrap_or_else(|| f.clone()),
        f => f.clone(),
    }
}

fn joined(mut parts: Vec<Formula>) -> Formula {
    match parts.len() {
        0 => Formula::True,
        1 => parts.remove(0),
        _ => Formula::And(parts),
    }
}

/// 所属 1 つ
fn member(p: &Expr, s: &SetE, bound: &mut Bound, changed: &mut bool, depth: usize) -> Option<Formula> {
    // 動く文字の範囲そのもの
    if let Expr::Var(v) = p {
        if bound.iter().rev().find(|b| b.0 == *v).is_some_and(|b| b.1.as_ref() == Some(s)) {
            *changed = true;
            return Some(Formula::True);
        }
    }
    if depth > 6 {
        return None;
    }
    let open = match (p, s) {
        (Expr::Tuple(v), SetE::Product(sets)) if v.len() == sets.len() => Formula::And(v.iter().zip(sets).map(|(p, s)| Formula::In(p.clone(), s.clone())).collect()),
        (_, SetE::Named(n)) => Formula::In(p.clone(), crate::expand::set_def(n).filter(|d| matches!(d, SetE::Builder { .. }))?),
        (Expr::Tuple(_), SetE::Builder { .. }) => crate::logic::member(p, s, &crate::expand::set_def).ok()?,
        _ => return None,
    };
    if open == *f_in(p, s) {
        return None;
    }
    let out = walk(&open, bound, changed, depth + 1);
    *changed = true;
    Some(out)
}

fn f_in(p: &Expr, s: &SetE) -> Box<Formula> {
    Box::new(Formula::In(p.clone(), s.clone()))
}
