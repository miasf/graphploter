//! 決めていない数列の上極限・下極限の等式 $\limsup_{n\to\infty}a_n=\lim_{n\to\infty}\sup_{k\ge n}a_k$・$\limsup_{n\to\infty}(-a_n)=-\liminf_{n\to\infty}a_n$。
//!
//! 定義の式 $\lim_n\sup_{k\ge n}$・$\inf_n\sup_{k\ge n}$ は、前の段（`textbook/nested_bounds.rs`）が $\limsup$ に直している。両辺を
//! 「符号・上か下か・中身」にして、$\limsup(-u)=-\liminf u$ でそろえて比べる。中身が同じで上と下が違えば、$a_n=(-1)^n$ が反例

use super::any_sequence::term;
use crate::parser::{Expr, Rel};
use crate::scene::Scene;
use crate::views::{Row, Shaped};

/// 符号（正なら真）・上極限か・中身（番号は同じ名前に）
fn read(e: &Expr) -> Option<(bool, bool, Expr)> {
    match e {
        Expr::Neg(a) => read(a).map(|(s, up, u)| (!s, up, u)),
        Expr::Binder { op, var, args, body } if matches!(op.as_str(), "limsup" | "liminf") && matches!(args.as_slice(), [to] if to.infinity_sign() == Some(1)) => {
            let u = crate::bound::put(body, var, &Expr::Var("ǀk".into()));
            let up = op == "limsup";
            Some(match u {
                Expr::Neg(u) => (false, !up, *u),
                u => (true, up, u),
            })
        }
        _ => None,
    }
}

pub(super) fn row(row: &Row) -> Option<Shaped> {
    let s = row.source;
    if !s.contains('=') || !s.contains("_(") || !(s.contains("@limsup(") || s.contains("@liminf(")) {
        return None;
    }
    let chains = crate::parser::parse_system_with(s, &crate::expand::names()).ok()?;
    let [chain] = chains.as_slice() else { return None };
    let ([l, r], [Rel::Eq]) = (chain.exprs.as_slice(), chain.rels.as_slice()) else { return None };
    let ((s1, up1, u1), (s2, up2, u2)) = (read(l)?, read(r)?);
    // 中身に、決めていない数列があること
    let names = std::cell::RefCell::new(Vec::new());
    let _ = u1.rewrite(&|x| {
        if let Some((n, _)) = term(x, row.params) {
            names.borrow_mut().push(n);
        }
        None
    });
    let names = names.into_inner();
    // 集合の列 A_n（大文字）と、ほかの行で決めた列（集合の列・漸化式）は、決めていない数の列ではない
    let defs = crate::expand::current_defs();
    let written = |n: &String| defs.views.lines().iter().any(|l| l.trim() != s.trim() && l.trim_start().strip_prefix(n.as_str()).is_some_and(|r| r.trim_start().starts_with("_(")));
    if names.is_empty() || names.iter().any(|n| n.starts_with(char::is_uppercase) || written(n)) || u1 != u2 || s1 != s2 {
        return None;
    }
    let name = crate::expand::screen_name(&names[0]);
    let kind = if up1 == up2 {
        format!("成り立つ（真）。どの数列 {name} でも（上極限・下極限の定義の式）")
    } else if matches!(u1, Expr::Index { .. }) {
        let v = |s: bool, up: bool| if s == up { "1" } else { "−1" };
        format!("いつでも成り立つ式ではありません（偽）。反例: {name}_n = (−1)^n のとき、左辺 {}・右辺 {}", v(s1, up1), v(s2, up2))
    } else {
        return None;
    };
    Some(Shaped::Scene(Scene::new(kind)))
}
