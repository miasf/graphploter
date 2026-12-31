//! 端が番号の和どうしの等式 $\sum_{k=1}^n\frac{(-1)^{k+1}}k\binom nk=\sum_{k=1}^n\frac1k$ を、番号の帰納法で。
//!
//! 右の和の中身 $h(k)$ に $n$ が無ければ、$n$ を 1 増やしたときの増え方は $h(n+1)$。左の和 $\sum_{k=a}^nt(n,k)$ の増え方は
//! $\sum_{k=a}^n(t(n+1,k)-t(n,k))+t(n+1,n+1)$。だから、初めの番号 $n=a$ での等式と、和 1 つの等式
//! $\sum_{k=a}^n(t(n+1,k)-t(n,k))=h(n+1)-t(n+1,n+1)$ を示せばよい（和 1 つの等式は [`super::creative`]）

use crate::bound::put;
use crate::diff::{add, sub};
use crate::eval::Params;
use crate::parser::{Expr, Formula};

/// $\sum_{k=a}^n$（a は数）の、番号・a・中身
fn upto<'e>(e: &'e Expr, n: &str) -> Option<(&'e str, f64, &'e Expr)> {
    let Expr::Binder { op, var, args, body } = e else { return None };
    match args.as_slice() {
        [Expr::Num(a), Expr::Var(v)] if op == "sum" && v == n && a.fract() == 0.0 => Some((var, *a, body)),
        _ => None,
    }
}

/// `first` は、番号 `n` の範囲の下の端
pub(super) fn proved(l: &Expr, r: &Expr, free: &[String], whole: &[String], first: f64, sure: &dyn Fn(Formula) -> bool, params: &Params) -> bool {
    let [n] = whole else { return false };
    let one = |l: &Expr, r: &Expr| -> Option<bool> {
        let ((k, a, t), (j, b, h)) = (upto(l, n)?, upto(r, n)?);
        // 右の中身には n が無い。番号の範囲は、どちらの和も空でない所
        if a != b || first < a || h.uses_var(n) || !t.uses_var(n) || k == n || j == n {
            return None;
        }
        let next = add(Expr::Var(n.clone()), Expr::Num(1.0));
        let later = put(t, n, &next);
        // 初めの番号では、どちらも 1 項
        let start = |e: &Expr, v: &str| put(&put(e, v, &Expr::Num(a)), n, &Expr::Num(a));
        let reals: Vec<String> = free.iter().filter(|v| *v != n).cloned().collect();
        if !crate::discrete::letters::proved(&start(t, k), &start(h, j), &reals, &[], params) {
            return Some(false);
        }
        let grown = Expr::Binder { op: "sum".into(), var: k.into(), args: vec![Expr::Num(a), Expr::Var(n.clone())], body: Box::new(sub(later.clone(), t.clone())) };
        let rest = sub(put(h, j, &next), put(&later, k, &next));
        Some(super::creative::proved(&grown, &rest, free, whole, true, sure, params).is_some_and(|p| p.needs.is_empty()))
    };
    one(l, r).or_else(|| one(r, l)) == Some(true)
}
