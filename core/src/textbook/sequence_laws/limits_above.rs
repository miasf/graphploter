//! 上の行の条件から決まる極限と、違う値を書いた主張: $\sum a_n=3$ の下の $\lim a_n=3$（本当は 0）・$\lim a_n=3,\ \lim b_n=2$ の下の $\lim a_nb_n=5$（本当は 6）。
//!
//! $\lim a_n=4$ のような行は、条件を並べている途中かもしれないので、反例が 1 つあるだけでは偽と言わない。
//! 条件から極限が別の値に決まるときは、どの数列でも成り立たないので、偽と言える。
//!
//! 極限の値は、式の中の数列を条件の極限（和の収束する級数の項は 0）に替えた式を候補にし、**本当にその値に収束することを、真の主張と同じ証明で確かめる**

use super::{counts, judged, sequences, Atom, Found};
use crate::parser::{Expr, Rel};

/// 番号を ∞ にする極限の、中身と変数
fn endless_limit(e: &Expr) -> Option<(&Expr, &String)> {
    match e {
        Expr::Binder { op, var, body, .. } if op == "lim" && counts(var) => Some((body, var)),
        _ => None,
    }
}

/// 条件から分かる、数列 `name` の極限
fn limit_of(name: &str, hyps: &[Atom]) -> Option<Expr> {
    hyps.iter().find_map(|h| {
        let Atom::Chain(es, rels, None) = h else { return None };
        let ([l, r], [Rel::Eq]) = (es.as_slice(), rels.as_slice()) else { return None };
        let own = |e: &Expr| matches!(e, Expr::Index { name: n, index } if n == name && matches!(&**index, Expr::Var(v) if counts(v)));
        if !sequences(r).is_empty() {
            return None;
        }
        match l {
            Expr::Binder { op, body, .. } if op == "sum" && super::trial::endless(l) && own(body) => Some(Expr::Num(0.0)),
            _ => endless_limit(l).filter(|(b, _)| own(b)).map(|_| r.clone()),
        }
    })
}

/// 条件から決まる極限の値が、主張の値と違えば、その値の文
pub(super) fn other_value(hyps: &[Atom], goal: &[Atom]) -> Option<String> {
    let [Atom::Chain(es, rels, None)] = goal else { return None };
    let ([l, r], [Rel::Eq]) = (es.as_slice(), rels.as_slice()) else { return None };
    let (body, var) = endless_limit(l)?;
    let none = crate::eval::Params::new();
    let plain = |e: &Expr| {
        let mut v = Vec::new();
        e.collect_vars(&mut v);
        v.is_empty() && sequences(e).is_empty()
    };
    if !plain(r) {
        return None;
    }
    let missing = std::cell::Cell::new(false);
    let value = body.rewrite(&|e| match e {
        Expr::Index { name, .. } => limit_of(name, hyps).or_else(|| {
            missing.set(true);
            None
        }),
        _ => None,
    });
    if missing.get() || value.uses_var(var) || !plain(&value) || crate::belongs::equal(&value, r, &none) != Some(false) {
        return None;
    }
    let real = Atom::Chain(vec![l.clone(), value.clone()], vec![Rel::Eq], None);
    matches!(judged(hyps, &[real]), Found::True(_)).then(|| crate::late::value_at(&value, &[], &none).map_or_else(|| crate::judge::text(&value), crate::critical::num_text))
}
