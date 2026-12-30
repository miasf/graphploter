//! 書き並べた有限集合を動く ∀・∃ の文 $\forall m,n\in\{0,1,2,3\}\,(m\ne n\Rightarrow\int_{-1}^{1}P_mP_n\,dx=0)$ を、元を 1 つずつ入れた文で決める。
//!
//! ほかの道は、量化の中の積分・和を先に近似の数にするので、等しいとは言えずに終わる。元を入れてからなら、積分は厳密値の道で決まる。
//! ∀ は全部が真と決まったときだけ真、1 つでも偽と決まれば偽。1 つでも決まらなければ（偽が見つからない限り）決めない。∃ はその逆

use crate::eval::Params;
use crate::parser::{Expr, Formula, SetE};

/// 文 `f` の真偽と、それを決めた元（∀ の反例・∃ の例）
pub(super) fn decide(f: &Formula, params: &Params) -> Option<(bool, Vec<(String, String)>)> {
    // 量化が 1 つも無いか、集合を書き並べていなければ、この道ではない
    let Formula::Quant { range: Some(r), .. } = f else { return None };
    if !matches!(**r, SetE::Finite(_)) || !integrates(f) {
        return None;
    }
    let job = crate::timing::job();
    go(f, params, &job)
}

/// 並べた数を動く量化の下に、終わりの無い範囲の量化が残る文 $\forall a\in\{1,\dots,6\}\ \exists k\in\mathbb N\ 3^k\equiv a\pmod7$ を、
/// 数を 1 つずつ入れた文で決める。ほかの道は文字 1 つずつの周期しか見ないので、2 つの文字が混ざると決まらない
pub(super) fn listed(f: &Formula, params: &Params) -> Option<(bool, Vec<(String, String)>)> {
    let job = crate::timing::job();
    listed_from(f, params, &job, &mut 2_000)
}

fn listed_from(f: &Formula, params: &Params, job: &crate::timing::Job, left: &mut usize) -> Option<(bool, Vec<(String, String)>)> {
    let Formula::Quant { exists, var, range: Some(range), body } = f else { return None };
    if !super::quantified(body) {
        return None;
    }
    let items = members(range, params)?;
    let mut open = false;
    for v in items {
        *left = left.checked_sub(1)?;
        if job.out_of_time() {
            return None;
        }
        let x = if v < 0 { Expr::Neg(Box::new(Expr::Num(-v as f64))) } else { Expr::Num(v as f64) };
        let g = super::fill(body, var, &x);
        let known = listed_from(&g, params, job, left).or_else(|| match super::decide(&g, params)?.0 {
            super::Answer::Known(t, _) => Some((t, Vec::new())),
            super::Answer::Open { .. } => None,
        });
        match known {
            Some((t, mut found)) if t == *exists => {
                found.insert(0, (var.clone(), format!("= {}", v.to_string().replace('-', "−"))));
                return Some((t, found));
            }
            Some(_) => {}
            // 1 つ決まらなくても、例・反例はほかの数にあるかもしれない
            None if !open => open = true,
            None => return None,
        }
    }
    (!open).then_some((!*exists, Vec::new()))
}

/// 書き並べた整数・端の決まった整数の範囲
pub(super) fn members(s: &SetE, params: &Params) -> Option<Vec<i64>> {
    let end = |e: &Expr| super::residues::exact(e, params).filter(|q| q.1 == 1).and_then(|q| i64::try_from(q.0).ok()).filter(|v| v.abs() < 1 << 50);
    match s {
        SetE::Finite(v) => v.iter().map(end).collect(),
        SetE::Named(n) => members(&crate::expand::set_def(n)?, params),
        SetE::Inter(a, b) => match (&**a, &**b) {
            (SetE::Numbers(c @ ('ℤ' | 'ℕ')), SetE::Interval { lo, hi, lo_open, hi_open }) | (SetE::Interval { lo, hi, lo_open, hi_open }, SetE::Numbers(c @ ('ℤ' | 'ℕ'))) => {
                let (lo, hi) = (end(lo)? + i64::from(*lo_open), end(hi)? - i64::from(*hi_open));
                let lo = if *c == 'ℕ' { lo.max(1) } else { lo };
                (hi - lo < 1_000).then(|| (lo..=hi).collect())
            }
            _ => None,
        },
        _ => None,
    }
}

/// 積分の入った文か（ほかの文は、今までの道の答えのまま）
fn integrates(f: &Formula) -> bool {
    let found = std::cell::Cell::new(false);
    let _ = f.rewrite_exprs(&|e| {
        found.set(found.get() || matches!(e, Expr::Binder { op, .. } if op == "int"));
        None
    });
    found.get()
}

fn go(f: &Formula, params: &Params, job: &crate::timing::Job) -> Option<(bool, Vec<(String, String)>)> {
    let Formula::Quant { exists, var, range, body } = f else {
        return if job.out_of_time() { None } else { crate::belongs::holds(f, params).map(|t| (t, Vec::new())) };
    };
    let Some(SetE::Finite(items)) = range.as_deref() else { return None };
    let mut open = false;
    for x in items {
        // 元が数のときだけ（文字の元は、ほかの道）
        let number = match x {
            Expr::Num(v) => *v,
            Expr::Neg(a) => match **a {
                Expr::Num(v) => -v,
                _ => return None,
            },
            _ => return None,
        };
        match go(&super::fill(body, var, x), params, job) {
            Some((t, mut found)) if t == *exists => {
                found.insert(0, (var.clone(), format!("= {}", crate::equation::format_number(number).replace('-', "−"))));
                return Some((t, found));
            }
            Some(_) => {}
            None => open = true,
        }
    }
    (!open).then_some((!*exists, Vec::new()))
}
