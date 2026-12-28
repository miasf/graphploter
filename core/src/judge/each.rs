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
