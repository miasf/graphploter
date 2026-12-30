//! 番号を付けた文字 $\forall a_1,a_2,b_1,b_2\in\mathbb R$ を動く文の中の、番号の和 $\sum_{i=1}^2a_ib_i$。
//!
//! 量化した文字 $a_1$ は 1 つの名前 `a1`、和の中の $a_i$ は番号つきの名前なので、範囲が数の和・積を項に開いてから、
//! $a_{(1)}$ を量化した文字にそろえる。数列・ベクトルとして決めた名前は、その定義のまま

use crate::parser::{Expr, Formula};

/// 名前 `a1`・`a_1` の、文字と番号
fn numbered(name: &str) -> Option<(String, usize)> {
    let digits = name.chars().rev().take_while(char::is_ascii_digit).count();
    let (base, k) = name.split_at(name.len() - digits);
    let base = base.trim_end_matches('_');
    (digits > 0 && !base.is_empty()).then(|| Some((base.to_string(), k.parse().ok()?)))?
}

fn letters(f: &Formula, out: &mut Vec<(String, String, usize)>) {
    match f {
        Formula::Quant { var, body, .. } => {
            if let Some((base, k)) = numbered(var) {
                out.push((var.clone(), base, k));
            }
            letters(body, out);
        }
        Formula::Not(a) => letters(a, out),
        Formula::And(v) | Formula::Or(v) => v.iter().for_each(|f| letters(f, out)),
        Formula::Implies(a, b) | Formula::Iff(a, b) => {
            letters(a, out);
            letters(b, out);
        }
        _ => {}
    }
}

/// 番号の和を項に開いた文。番号の付いた文字を動く量化が無ければ None
pub(super) fn opened(f: &Formula) -> Option<Formula> {
    let mut all = Vec::new();
    letters(f, &mut all);
    all.retain(|(_, base, _)| !crate::expand::is_defined(base));
    if all.is_empty() {
        return None;
    }
    let bases: Vec<(String, Vec<Expr>)> = all.iter().map(|x| (x.1.clone(), Vec::new())).collect();
    let put = |e: &Expr| match e {
        Expr::Index { name, index } => {
            let Expr::Num(k) = **index else { return None };
            all.iter().find(|(_, base, n)| base == name && *n as f64 == k).map(|(v, ..)| Expr::Var(v.clone()))
        }
        _ => None,
    };
    let out = f.rewrite_exprs(&|e| matches!(e, Expr::Binder { .. }).then(|| crate::views::point_letters::unrolled(e, &bases)).filter(|o| o != e)).rewrite_exprs(&put);
    (out != *f).then_some(out)
}
