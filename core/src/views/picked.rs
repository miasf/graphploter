//! 番号で成分を引く条件の集合 $\{k\in\{1,2,3,4\}\mid u_k=1\}$・$\{w_k\mid k\in I\}$ を、要素を並べた集合にする。
//!
//! $u_k$ は、k の値が決まってから引ける（k の式としては計算できない）ので、数直線の条件として解く道・点を入れて確かめる道では読めない。
//! 範囲が並べられる集合なら、要素の全部（[`super::set_size::elements`]。大きさ $\lvert A\rvert$ と同じもの）を並べた集合に替えて、
//! 図・等しさ・包含・所属をどれも同じ道に渡す。並べられなければ、そのまま

use crate::eval::Params;
use crate::parser::{Expr, Formula, SetE};

/// 式に、文字 `names` で成分を引く所 $u_k$ があるか
fn picks(e: &Expr, names: &[String]) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|e| {
        if let Expr::Index { index, .. } = e {
            found.set(found.get() || names.iter().any(|n| index.uses_var(n)));
        }
        None
    });
    found.get()
}

/// 集合の中の、番号で成分を引く内包を、要素を並べた集合に（無ければ None）
pub(crate) fn listed(s: &SetE, params: &Params) -> Option<SetE> {
    let two = |a: &SetE, b: &SetE| -> Option<(Box<SetE>, Box<SetE>)> {
        let (p, q) = (listed(a, params), listed(b, params));
        (p.is_some() || q.is_some()).then(|| (Box::new(p.unwrap_or_else(|| a.clone())), Box::new(q.unwrap_or_else(|| b.clone()))))
    };
    match s {
        SetE::Builder { point, cond } => {
            let names = crate::bound::names(point, cond, &crate::expand::is_slider);
            let found = std::cell::Cell::new(picks(point, &names));
            cond.rewrite_exprs(&|e| {
                found.set(found.get() || picks(e, &names));
                None
            });
            if !found.get() {
                return None;
            }
            let all = super::set_size::elements(s, params)?;
            Some(if all.is_empty() { SetE::Empty } else { SetE::Finite(all.iter().map(|p| crate::logic::tuple_of(p.iter().map(|n| n.expr()).collect())).collect()) })
        }
        SetE::Named(n) => listed(&crate::expand::set_def(n)?, params),
        SetE::Union(a, b) => two(a, b).map(|(a, b)| SetE::Union(a, b)),
        SetE::Inter(a, b) => two(a, b).map(|(a, b)| SetE::Inter(a, b)),
        SetE::Diff(a, b) => two(a, b).map(|(a, b)| SetE::Diff(a, b)),
        SetE::SymDiff(a, b) => two(a, b).map(|(a, b)| SetE::SymDiff(a, b)),
        SetE::Complement(a) => listed(a, params).map(|a| SetE::Complement(Box::new(a))),
        SetE::Product(v) => {
            let new: Vec<Option<SetE>> = v.iter().map(|s| listed(s, params)).collect();
            new.iter().any(Option::is_some).then(|| SetE::Product(new.into_iter().zip(v).map(|(n, s)| n.unwrap_or_else(|| s.clone())).collect()))
        }
        _ => None,
    }
}

/// 行の集合・所属の右の集合を [`listed`] に。条件に積分のある集合の行は、見えている範囲の区間に（[`super::integral_sets`]）
pub(crate) fn opened(f: Formula, params: &Params) -> Formula {
    match f {
        // 点の組 {(j, k) ∈ I² ∣ w_j < w_k} の図は、すべての点を調べる道が描く
        Formula::Set(SetE::Builder { point: point @ Expr::Tuple(_), cond }) => Formula::Set(SetE::Builder { point, cond }),
        Formula::Set(s) => Formula::Set(match listed(&s, params).or_else(|| super::integral_sets::seen(&s, params)) {
            Some(new) => SetE::Builder { point: Expr::Var("x".into()), cond: Box::new(Formula::In(Expr::Var("x".into()), new)) },
            None => s,
        }),
        Formula::In(p, s) => {
            let new = listed(&s, params);
            Formula::In(p, new.unwrap_or(s))
        }
        f => f,
    }
}
