//! 大きい番号で項の様子が変わる無限級数。
//!
//! $\sum_{n\ge1}\frac1{1+(n-5000)^2}$ の山は $n=5000$、$\sum\begin{cases}3&(n=10^5)\\0\end{cases}$ の項は $n=10^5$ にだけある。
//! 部分和の外挿は始めの項から残りを見積もるので、後ろの山を見落とす。式から分かる山・境目の番号までは 1 つずつ足し、
//! その先だけを今までの方法で足す。

use crate::accurate::Sum;
use crate::eval::{Params, Program};
use crate::functions::Func;
use crate::parser::{BinOp, Expr};
use num_complex::Complex64 as C;

/// 始めのこの個数までの山は、今までの方法が項をそのまま見ている
const SEEN: f64 = 48.0;
/// 1 つずつ足す項の数の上限（これより後ろの山・境目があれば、値を出さない）
const MOST: f64 = 4e6;

/// 級数 $\sum_{n\ge a}$ `g` の値を、今までの方法の答え `early` が後ろの項を見落としているときだけ、足し直す。直さなくてよければ None
pub(super) fn sum(g: &Expr, var: &str, a: i64, params: &Params, early: &Result<f64, String>) -> Option<Result<f64, String>> {
    let start = a as f64;
    let prog = Program::compile_with(g, &[var], params).ok()?;
    let at = |p: &Program, xs: &[f64]| -> Vec<f64> {
        let mut out = vec![C::default(); xs.len()];
        p.eval_batch(&[xs], &mut out);
        out.into_iter().map(crate::eval::as_real).collect()
    };
    // 場合分けの境目は、そのそばの項が 0 でも、先の項が変わる
    let steps = borders(g, var, params);
    let scale = early.as_ref().map_or(0.0, |v| v.abs());
    let matters = |c: f64| {
        let near: Vec<f64> = (-2..=3).map(|k| c.floor() + f64::from(k)).filter(|x| *x >= start).collect();
        steps.iter().any(|s| (s - c).abs() < 1.0) || at(&prog, &near).iter().any(|t| t.is_finite() && t.abs() > 1e-15 * scale)
    };
    let last = crate::breakpoints::centers(g, var, params).into_iter().chain(steps.iter().copied()).filter(|c| c.is_finite() && *c > start + SEEN && matters(*c)).fold(f64::NEG_INFINITY, f64::max);
    if last == f64::NEG_INFINITY {
        return None;
    }
    if last - start > MOST {
        return Some(Err("Σ が収束するかを確かめられません（項が大きい番号で変わる式なので、調べた番号までの値からは決められません）".into()));
    }
    let m = last.ceil() + 64.0;
    let mut head = Sum::default();
    let mut from = start;
    while from <= m {
        let xs: Vec<f64> = (0..4096).map(|k| from + f64::from(k)).take_while(|x| *x <= m).collect();
        for t in at(&prog, &xs) {
            if !t.is_finite() {
                return None;
            }
            head.add(t);
        }
        from += 4096.0;
    }
    // 残りは、番号を 1 から付け直して（外挿は 1/番号 のべきで見積もる）
    let moved = Expr::Bin(BinOp::Add, Box::new(Expr::Var(var.into())), Box::new(Expr::Num(m)));
    let rest = crate::limit::settled::pieces(g, var, f64::INFINITY, params).substitute(&|n: &str| (n == var).then(|| moved.clone()));
    let tail = if matches!(rest, Expr::Num(v) if v == 0.0) {
        Ok(0.0)
    } else {
        super::sum_to_infinity(&Program::compile_with(&rest, &[var], params).ok()?, 1, Some((&rest, params)))
    };
    match tail {
        Ok(t) => {
            head.add(t);
            let v = head.value();
            let same = early.as_ref().is_ok_and(|e| (e - v).abs() <= 1e-9 * v.abs());
            (!same && v.is_finite()).then_some(Ok(v))
        }
        // 境目の先の級数が収束しない。山だけの式は、今までの方法（加速）の答えのまま
        Err(e) => (!steps.is_empty()).then_some(Err(e)),
    }
}

/// 無限積 $\prod_{n\ge a}$ `g` の、大きい番号の山までの積と、その最後の番号。山が無ければ None
pub(super) fn head_of_product(g: &Expr, var: &str, a: i64, prog: &Program, params: &Params) -> Option<(f64, f64)> {
    let start = a as f64;
    let at = |xs: &[f64]| -> Vec<f64> {
        let mut out = vec![C::default(); xs.len()];
        prog.eval_batch(&[xs], &mut out);
        out.into_iter().map(crate::eval::as_real).collect()
    };
    let far = crate::breakpoints::centers(g, var, params).into_iter().filter(|c| c.is_finite() && *c > start + SEEN && *c - start <= MOST);
    let last = far.filter(|c| at(&[c.floor(), c.floor() + 1.0]).iter().any(|t| (t - 1.0).abs() > 1e-12)).fold(f64::NEG_INFINITY, f64::max);
    if last == f64::NEG_INFINITY {
        return None;
    }
    let m = last.ceil() + 64.0;
    let factors = at(&(0..=(m - start) as usize).map(|k| start + k as f64).collect::<Vec<_>>());
    let head = crate::accurate::product(&factors);
    (head.is_finite() && head != 0.0).then_some((head, m))
}

/// 場合分けの条件の差（番号の 1 次式）が 0 になる番号
fn borders(g: &Expr, var: &str, params: &Params) -> Vec<f64> {
    let out = std::cell::RefCell::new(Vec::new());
    g.rewrite(&|e| {
        if let Expr::Call(Func::Piece, args) = e {
            for m in args.iter().filter(|m| m.uses_var(var)) {
                if crate::solve::form::degree(m, &[var], &[var], params) == Some(1) {
                    out.borrow_mut().extend(crate::breakpoints::centers(m, var, params).into_iter().filter(|c| *c > 0.0));
                }
            }
        }
        None
    });
    out.into_inner()
}
