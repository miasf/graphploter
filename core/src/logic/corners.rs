//! 箱を動く ∀・∃ を、箱の角だけの条件に: $\forall y\in[-1,1]^2,\ x\cdot y\le1$ は、4 つの角 $y=(\pm1,\pm1)$ の「かつ」。
//!
//! 中身の差（左 − 右）が、動く文字の 1 つずつについて 1 次式（∀ なら、下に凸な折れ線でも）なら、箱の上の最大はどれかの角で取る。
//! 2 つ以上の文字が続けて動くときだけ開く（1 つだけの ∀・∃ は、今までの消し方がちょうどの答えを出す。続けて消すと、入る縁の点が
//! 「入らない」になっていた: $(\frac14,\frac34)$ は $|x_1|+|x_2|\le1$ に入る）。
//!
//! 角の座標は書いてある端の式のまま入れるので、端がスライダーでも、動かすたびに式の形は変わらない

use crate::parser::{Expr, Formula, Rel, SetE};
use crate::views::choice::linear::bends;

/// 開いた角の数の限り
const MOST: usize = 256;

/// 端を含む区間・数を並べた集合の、端か要素の式（凸な式の最大は、このどれかで取る）
fn ends(s: &SetE) -> Option<Vec<Expr>> {
    match s {
        SetE::Interval { lo, hi, lo_open: false, hi_open: false } => {
            let (a, b) = (crate::views::setmath::number(lo)?, crate::views::setmath::number(hi)?);
            (a.v.is_finite() && b.v.is_finite() && a.v <= b.v).then(|| vec![lo.clone(), hi.clone()])
        }
        SetE::Finite(items) if !items.is_empty() && !items.iter().any(|e| matches!(e, Expr::Tuple(_) | Expr::Var(_))) => Some(items.clone()),
        _ => None,
    }
}

/// 中身が、角だけで決まる形か
fn decided(f: &Formula, vars: &[String], exists: bool) -> bool {
    match f {
        // ∀ は「かつ」のそれぞれに分けられる（∃ は分けられない）
        Formula::And(v) => !exists && v.iter().all(|g| decided(g, vars, exists)),
        Formula::Chain(c) => {
            (!exists || c.rels.len() == 1)
                && c.rels.iter().enumerate().all(|(k, r)| {
                    let gap = |a: &Expr, b: &Expr| {
                        let sliders = crate::expand::sliders();
                        let (a, b) = (crate::expand::expand(a, &sliders).ok()?, crate::expand::expand(b, &sliders).ok()?);
                        Some(crate::diff::sub(a, b))
                    };
                    let (a, b) = (&c.exprs[k], &c.exprs[k + 1]);
                    let e = match r {
                        Rel::Le | Rel::Lt => gap(a, b),
                        Rel::Ge | Rel::Gt => gap(b, a),
                        Rel::Eq => return false,
                    };
                    // ∀ は差の最大、∃ は差の最小
                    e.is_some_and(|e| vars.iter().all(|v| bends(&e, std::slice::from_ref(v), !exists)))
                })
        }
        _ => false,
    }
}

/// 条件の「かつ」「または」の中の、開ける ∀・∃ を全部開いた文
pub(crate) fn everywhere(f: Formula) -> Formula {
    match f {
        Formula::And(v) => Formula::And(v.into_iter().map(everywhere).collect()),
        Formula::Or(v) => Formula::Or(v.into_iter().map(everywhere).collect()),
        Formula::Not(a) => Formula::Not(Box::new(everywhere(*a))),
        f => opened(&f).unwrap_or(f),
    }
}

/// 続けて箱を動く ∀・∃ なら、角の条件に開いた文
pub(crate) fn opened(f: &Formula) -> Option<Formula> {
    let Formula::Quant { exists, .. } = f else { return None };
    let mut vars: Vec<String> = Vec::new();
    let mut corners: Vec<Vec<Expr>> = vec![Vec::new()];
    let mut body = f;
    while let Formula::Quant { exists: e, var, range: Some(range), body: inner } = body {
        if e != exists || vars.contains(var) {
            return None;
        }
        let all = ends(range)?;
        if corners.len() * all.len() > MOST {
            return None;
        }
        corners = corners.iter().flat_map(|c| all.iter().map(move |v| [c.as_slice(), std::slice::from_ref(v)].concat())).collect();
        vars.push(var.clone());
        body = inner;
    }
    // 端の式が、外側の ∀ の文字を使っていれば（∀a∈[0,1] ∀b∈[0,a]）、箱ではない
    let boxed = corners.iter().flatten().all(|e| !vars.iter().any(|v| e.uses_var(v)));
    if vars.len() < 2 || !boxed || !decided(body, &vars, *exists) {
        return None;
    }
    let parts = corners.iter().map(|c| super::substitute(body, &|n| vars.iter().position(|v| v == n).map(|k| c[k].clone()))).collect();
    Some(if *exists { Formula::Or(parts) } else { Formula::And(parts) })
}
