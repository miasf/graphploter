//! 値がベクトル（組・行列）の等式 $\nabla f=\lambda\nabla g$・$(x,y)=t\,(1,2)$ を、成分ごとの等式に分ける。
//!
//! ∃ を消す段（[`super::eliminate`]）は等式を 1 つの文字について解く。両辺の値がベクトルのまま渡すと、$\lambda=\nabla f/\nabla g$ と
//! 割って「いつでも解がある」と答えていた。名前・関数・勾配を開いてはじめてベクトルと分かる式もあるので、式を展開して見る。

use crate::eval::Params;
use crate::parser::{Chain, Expr, Formula, Rel, SetE};

/// [`exactly`] と同じ。丸めた数が入るなら None（真偽を言い切る文で使う）
pub(crate) fn strictly(e: &Expr, params: &Params) -> Option<Expr> {
    crate::expand::isolated(|| match crate::expand::expand_exactly(e, params) {
        (Ok(e), false) => Some(e),
        _ => None,
    })
}

/// 式を展開したもの。√2 のような数は、丸めた小数にせず、書いたままの式で残す（残せない式は、丸めた数で）
pub(crate) fn exactly(e: &Expr, params: &Params) -> Option<Expr> {
    crate::expand::isolated(|| match crate::expand::expand_exactly(e, params) {
        (Ok(e), false) => Some(e),
        _ => crate::expand::expand(e, params).ok(),
    })
}

/// 辺の値の成分（数なら None）
fn parts(e: &Expr, params: &Params) -> Option<Vec<Expr>> {
    let of = |e: Expr| match e {
        Expr::Tuple(v) => Some(v),
        Expr::Matrix { items, .. } => Some(items),
        _ => None,
    };
    // ベクトルを作る部分（組・行列・演算・関数・決めた名前）が無ければ、数の式。(AB)_{12} は、行列の成分とも読めるので、ここでは分けない
    let (maybe, entry) = (std::cell::Cell::new(false), std::cell::Cell::new(false));
    e.rewrite(&|x| {
        entry.set(entry.get() || matches!(x, Expr::Op { op, .. } if op == "falling" || op == "submat") || matches!(x, Expr::Index { .. }));
        let vector = match x {
            Expr::Tuple(_) | Expr::Matrix { .. } | Expr::Op { .. } | Expr::Apply { .. } => true,
            Expr::Var(n) => crate::expand::is_defined(n),
            _ => false,
        };
        maybe.set(maybe.get() || vector);
        None
    });
    if !maybe.get() || entry.get() {
        return None;
    }
    exactly(e, params).and_then(of)
}

/// 分けた後の、成分の組。数の等式なら None
type Pairs = Option<Vec<(Expr, Expr)>>;

fn pairs(l: &Expr, r: &Expr, params: &Params) -> Pairs {
    let zero = |e: &Expr| matches!(e, Expr::Num(v) if *v == 0.0);
    match (parts(l, params), parts(r, params)) {
        // 平面の関数の ∇f は、空間の (2x, 2y, 0) と書いてあることがある。余りの成分が 0 でなければ、分けない（ほかの段の誤りで知らせる）
        (Some(a), Some(b)) => {
            let n = a.len().min(b.len());
            a[n..].iter().chain(&b[n..]).all(zero).then(|| a.into_iter().zip(b).collect())
        }
        // v = 0 の 0 は零ベクトル
        (Some(a), None) if zero(r) => Some(a.into_iter().map(|x| (x, Expr::Num(0.0))).collect()),
        (None, Some(b)) if zero(l) => Some(b.into_iter().map(|x| (Expr::Num(0.0), x)).collect()),
        _ => None,
    }
}

/// 勾配・偏微分・導関数の入った辺を開き、ベクトルの等式を成分に分けた文。開く所が無ければ None
pub(crate) fn opened(f: &Formula, params: &Params) -> Option<Formula> {
    let changed = std::cell::Cell::new(false);
    let side = |e: &Expr| -> Option<Expr> {
        let hit = std::cell::Cell::new(false);
        e.rewrite(&|x| {
            let derived = match x {
                Expr::Op { op, .. } => op == crate::parser::INDEXED || matches!(op.as_str(), "grad" | "lap" | "div" | "rot" | "curl" | "at" | "jacobian" | "hessian"),
                Expr::Apply { primes, .. } => *primes > 0,
                Expr::Binder { op, .. } => op == "diff",
                _ => false,
            };
            hit.set(hit.get() || derived);
            None
        });
        let new = hit.get().then(|| exactly(e, params)).flatten()?;
        changed.set(true);
        Some(new)
    };
    let g = sides(f, &side);
    if !changed.get() {
        return None;
    }
    Some(split(&g, params).unwrap_or(g))
}

/// 等式・不等式の辺だけを書き直す
fn sides(f: &Formula, put: &dyn Fn(&Expr) -> Option<Expr>) -> Formula {
    let bx = |g: &Formula| Box::new(sides(g, put));
    let new = |e: &Expr| put(e).unwrap_or_else(|| e.clone());
    match f {
        Formula::Chain(c) => Formula::Chain(Chain { exprs: c.exprs.iter().map(new).collect(), rels: c.rels.clone(), pos: c.pos.clone() }),
        Formula::Ne(a, b) => Formula::Ne(new(a), new(b)),
        Formula::Not(a) => Formula::Not(bx(a)),
        Formula::And(v) => Formula::And(v.iter().map(|g| sides(g, put)).collect()),
        Formula::Or(v) => Formula::Or(v.iter().map(|g| sides(g, put)).collect()),
        Formula::Implies(a, b) => Formula::Implies(bx(a), bx(b)),
        Formula::Iff(a, b) => Formula::Iff(bx(a), bx(b)),
        Formula::Xor(a, b) => Formula::Xor(bx(a), bx(b)),
        Formula::Quant { exists, var, range, body } => Formula::Quant { exists: *exists, var: var.clone(), range: range.clone(), body: bx(body) },
        Formula::Set(SetE::Builder { point, cond }) => Formula::Set(SetE::Builder { point: point.clone(), cond: bx(cond) }),
        f => f.clone(),
    }
}

fn equation(l: Expr, r: Expr) -> Formula {
    Formula::Chain(Chain { exprs: vec![l, r], rels: vec![Rel::Eq], pos: vec![0, 0] })
}

/// ベクトルの等式・≠ を成分に分けた文。分ける所が無ければ None
pub(crate) fn split(f: &Formula, params: &Params) -> Option<Formula> {
    let go = |g: &Formula| split(g, params);
    let both = |a: &Formula, b: &Formula| match (go(a), go(b)) {
        (None, None) => None,
        (p, q) => Some((Box::new(p.unwrap_or_else(|| a.clone())), Box::new(q.unwrap_or_else(|| b.clone())))),
    };
    let all = |v: &[Formula]| {
        let new: Vec<Option<Formula>> = v.iter().map(go).collect();
        new.iter().any(Option::is_some).then(|| new.into_iter().zip(v).map(|(n, old)| n.unwrap_or_else(|| old.clone())).collect::<Vec<_>>())
    };
    match f {
        Formula::Chain(c) if !c.rels.is_empty() && c.rels.iter().all(|r| *r == Rel::Eq) => {
            let split: Vec<Pairs> = c.exprs.windows(2).map(|w| pairs(&w[0], &w[1], params)).collect();
            if split.iter().all(Option::is_none) {
                return None;
            }
            let mut out = Vec::new();
            for (w, s) in c.exprs.windows(2).zip(split) {
                match s {
                    None => out.push(equation(w[0].clone(), w[1].clone())),
                    Some(v) => out.extend(v.into_iter().map(|(a, b)| equation(a, b))),
                }
            }
            Some(if out.len() == 1 { out.remove(0) } else { Formula::And(out) })
        }
        Formula::Ne(a, b) => pairs(a, b, params).map(|v| Formula::Or(v.into_iter().map(|(a, b)| Formula::Ne(a, b)).collect())),
        Formula::Not(a) => go(a).map(|a| Formula::Not(Box::new(a))),
        Formula::And(v) => all(v).map(Formula::And),
        Formula::Or(v) => all(v).map(Formula::Or),
        Formula::Implies(a, b) => both(a, b).map(|(a, b)| Formula::Implies(a, b)),
        Formula::Iff(a, b) => both(a, b).map(|(a, b)| Formula::Iff(a, b)),
        Formula::Xor(a, b) => both(a, b).map(|(a, b)| Formula::Xor(a, b)),
        Formula::Quant { exists, var, range, body } => go(body).map(|b| Formula::Quant { exists: *exists, var: var.clone(), range: range.clone(), body: Box::new(b) }),
        Formula::Set(SetE::Builder { point, cond }) => go(cond).map(|c| Formula::Set(SetE::Builder { point: point.clone(), cond: Box::new(c) })),
        _ => None,
    }
}
