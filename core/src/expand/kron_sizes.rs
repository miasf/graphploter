//! 大きさを書かない単位行列の入ったクロネッカー積 $A\otimes I+I\otimes B$（クロネッカー和）・$(A\otimes I)(I\otimes B)$。
//!
//! 積の大きさ $2p=3q$ だけからは $I$ の大きさは決まらない。教科書の約束どおり、同じ位置に並ぶ正方行列と同じ大きさにする
//! （$A$ が $n$ 次・$B$ が $m$ 次なら $A\otimes I_m+I_n\otimes B$）。どの積も同じ個数を掛けていて、どの位置にも大きさの分かる正方行列が
//! あるときだけ。そうでなければ None（大きさを書いてもらう）

use super::units::unsized_unit;
use crate::parser::{Expr, KRONECKER};

/// ⊗ で並べたもの（$A\otimes B\otimes C$ は 3 つ）
fn factors<'a>(e: &'a Expr, out: &mut Vec<&'a Expr>) {
    match e {
        Expr::Op { op, args } if op == KRONECKER => args.iter().for_each(|a| factors(a, out)),
        e => out.push(e),
    }
}

/// 式の中の、一番外の ⊗ の並びごとに `f`
fn each(e: &Expr, f: &mut dyn FnMut(&Expr)) {
    let f = std::cell::RefCell::new(f);
    e.rewrite(&|x| {
        let chain = matches!(x, Expr::Op { op, .. } if op == KRONECKER);
        chain.then(|| {
            (f.borrow_mut())(x);
            Expr::Num(0.0)
        })
    });
}

fn unsized_in(e: &Expr) -> bool {
    let mut names = Vec::new();
    e.collect_vars(&mut names);
    names.into_iter().any(|n| unsized_unit(&Expr::Var(n)).is_some())
}

/// 位置ごとの大きさ。⊗ の中に大きさを書かない $I$・$O$ が無いか、決まらなければ None
fn places(exprs: &[&Expr], of: &mut dyn FnMut(&Expr) -> Option<(usize, usize)>) -> Option<Vec<usize>> {
    let mut chains: Vec<Vec<Expr>> = Vec::new();
    for e in exprs {
        each(e, &mut |x| {
            let mut v = Vec::new();
            factors(x, &mut v);
            chains.push(v.into_iter().cloned().collect());
        });
    }
    let count = chains.first()?.len();
    if !chains.iter().flatten().any(unsized_in) || chains.iter().any(|c| c.len() != count) {
        return None;
    }
    let mut sizes = vec![None; count];
    for (k, e) in chains.iter().flat_map(|c| c.iter().enumerate()).filter(|(_, e)| !unsized_in(e)) {
        let (r, c) = of(e)?;
        if r != c || sizes[k].is_some_and(|n| n != r) {
            return None;
        }
        sizes[k] = Some(r);
    }
    sizes.into_iter().collect()
}

/// ⊗ の中の $I$・$O$ を、同じ位置の行列と同じ大きさの行列にした式の並び。使えなければ None
pub(crate) fn filled(exprs: &[&Expr], of: &mut dyn FnMut(&Expr) -> Option<(usize, usize)>) -> Option<Vec<Expr>> {
    let sizes = places(exprs, of)?;
    Some(exprs.iter().map(|e| put(e, &sizes)).collect())
}

fn put(e: &Expr, sizes: &[usize]) -> Expr {
    e.rewrite(&|x| {
        if !matches!(x, Expr::Op { op, .. } if op == KRONECKER) {
            return None;
        }
        let mut v = Vec::new();
        factors(x, &mut v);
        let v = v.into_iter().zip(sizes).map(|(f, n)| {
            f.substitute(&|name| unsized_unit(&Expr::Var(name.into())).map(|one| crate::views::matrix_words::unit(if one { "I" } else { "O" }, *n, *n)))
        });
        v.reduce(|a, b| Expr::Op { op: KRONECKER.into(), args: vec![a, b] })
    })
}

/// 大きさの決まらない $I$ の入った ⊗ があるか
pub(crate) fn unsettled(e: &Expr) -> bool {
    let mut found = false;
    each(e, &mut |x| found |= unsized_in(x));
    found
}
