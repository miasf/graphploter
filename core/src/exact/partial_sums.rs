//! 部分和で決めた数列 $a_n=\sum_{k=1}^n g(k)$ の、$n\to\infty$ の極限。
//!
//! - 差 $a_{n+1}-a_n$・$a_{n+2}-a_n$ は、同じ部分和 $S_n$ に項を足し引きした式にそろえると、$S_n$ が消えて項だけの式になる（[`telescoped`]）
//! - $S_n$ が残る式は、無限級数の値で（[`super::convert::endless_sums`]。その前に $a_n$ を右辺に開く。[`opened`]）

use std::cell::{Cell, RefCell};

use super::convert::Converter;
use super::limit::{limit, Lim, Point};
use super::term::Term;
use super::Stop;
use crate::expand::Defs;
use crate::parser::{BinOp, Expr};

/// そろえるときに書き並べる項の数の上限
const SHIFT: i64 = 6;

/// 部分和・部分積で決めた数列の項 $a_{n+1}$ を、右辺の式に
pub(crate) fn opened(defs: &Defs, var: &str, body: &Expr) -> Option<Expr> {
    let changed = Cell::new(false);
    let out = body.rewrite(&|e| {
        let Expr::Index { name, index } = e else { return None };
        if !index.uses_var(var) {
            return None;
        }
        let (letter, term) = defs.seq(name)?.explicit()?;
        let partial = Cell::new(false);
        term.rewrite(&|e| {
            partial.set(partial.get() || matches!(e, Expr::Binder { op, args, .. } if matches!(op.as_str(), "sum" | "prod") && args.get(1).is_some_and(|h| h.uses_var(letter))));
            None
        });
        partial.get().then(|| {
            changed.set(true);
            crate::bound::put(term, letter, index)
        })
    });
    changed.get().then_some(out)
}

/// 部分和どうしが打ち消し合う極限 $\lim_{n\to\infty}(a_{n+1}-a_n)$。部分和が残れば None
pub(crate) fn telescoped(c: &Converter, var: &str, body: &Expr) -> Option<Result<Term, Stop>> {
    let (defs, params) = c.context();
    let body = &opened(defs, var, body).unwrap_or_else(|| body.clone());
    let held: RefCell<Vec<(String, Expr, Expr)>> = RefCell::default();
    let uses = Cell::new(0usize);
    let aligned = body.rewrite(&|e| {
        let Expr::Binder { op, var: k, args, body: g } = e else { return None };
        let [lo, hi] = args.as_slice() else { return None };
        if op != "sum" || k == var || lo.uses_var(var) || g.uses_var(var) || !hi.uses_var(var) {
            return None;
        }
        let (1, d) = crate::judge::index_form(hi, var)? else { return None };
        if d.abs() > SHIFT {
            return None;
        }
        uses.set(uses.get() + 1);
        let mut held = held.borrow_mut();
        let at = held.iter().position(|h| h.0 == *k && h.1 == *lo && h.2 == **g).unwrap_or_else(|| {
            held.push((k.clone(), lo.clone(), (**g).clone()));
            held.len() - 1
        });
        let mut out = Expr::Var(format!("#s{at}"));
        // S_{n+d} = S_n + g(n+1) + … + g(n+d)、S_{n-1} = S_n − g(n)
        for j in if d > 0 { 1..d + 1 } else { d + 1..1 } {
            let index = Expr::Bin(BinOp::Add, Box::new(Expr::Var(var.into())), Box::new(Expr::Num(j as f64)));
            out = Expr::Bin(if d > 0 { BinOp::Add } else { BinOp::Sub }, Box::new(out), Box::new(crate::bound::put(g, k, &index)));
        }
        Some(out)
    });
    let count = held.borrow().len();
    if uses.get() < 2 || count == 0 {
        return None;
    }
    let names: Vec<String> = (0..count).map(|k| format!("#s{k}")).collect();
    let letters: Vec<String> = std::iter::once(var.to_string()).chain(names.iter().cloned()).collect();
    let t = super::commands::expand(&Converter::new(defs, params).with_letters(&letters, &[], &aligned).ok()?);
    let mut left: Vec<String> = Vec::new();
    super::solve::collect_syms(&t, &mut left);
    if names.iter().any(|n| left.contains(n)) {
        return None;
    }
    Some(match limit(&t, var, &Point::PlusInf, 0).ok()? {
        Lim::Value(v) => Ok(v),
        Lim::PlusInf => Err(Stop::NotExist("+∞ に発散します".into())),
        Lim::MinusInf => Err(Stop::NotExist("−∞ に発散します".into())),
    })
}
