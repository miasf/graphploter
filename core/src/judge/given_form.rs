//! 漸化式で決めた数列が、書いた式と同じこと $\forall n\ C_n=\frac1{n+1}\binom{2n}n$（$C_0=1,\ C_{n+1}=\sum_{k=0}^nC_kC_{n-k}$）を、強い帰納法で。
//!
//! 式 $g(n)$ が、決めた初めの項で数列と同じで、漸化式の中の項 $C_j$ を $g(j)$ に替えた等式がどの番号でも成り立てば、数列は $g$ と同じ。
//! 替えた等式には数列が残らないので、和の等式の今までの道（[`super::creative`] など）が調べる。
//!
//! 漸化式が使う項は、決めた初めの番号から、次の項の 1 つ前までの番号だけ（和の番号の範囲から確かめる）

use super::literal::exact;
use super::recurring::first;
use crate::eval::Params;
use crate::parser::{BinOp, Chain, Expr, Formula, Rel, SetE};

pub(super) const WHY: &str = "初めの項が同じで、漸化式の項を書いた式に替えた等式がどの番号でも成り立つことから（強い帰納法）";

/// `e` = n + d
fn shift(e: &Expr, n: &str) -> Option<i64> {
    let whole = |e: &Expr| matches!(e, Expr::Num(v) if v.fract() == 0.0 && v.abs() < 1e6);
    match e {
        Expr::Var(v) if v == n => Some(0),
        Expr::Bin(BinOp::Add, a, b) | Expr::Bin(BinOp::Add, b, a) if whole(b) => if let Expr::Num(v) = **b { Some(shift(a, n)? + v as i64) } else { None },
        Expr::Bin(BinOp::Sub, a, b) if whole(b) => if let Expr::Num(v) = **b { Some(shift(a, n)? - v as i64) } else { None },
        _ => None,
    }
}

/// 漸化式の右辺が使う番号の全部が、`low` から `n + left − 1` までか。`inner` は和の番号（名前・下の端・上の端の n からのずれ）
fn inside(e: &Expr, name: &str, n: &str, left: i64, low: i64, inner: &mut Vec<(String, i64, i64)>) -> bool {
    match e {
        Expr::Index { name: own, index } if own == name => {
            // n + d
            if let Some(d) = shift(index, n) {
                return d < left && d >= 0;
            }
            // k + d（l ≤ k ≤ n + h）
            inner.iter().any(|(k, l, h)| {
                if let Some(d) = shift(index, k) {
                    return l + d >= low && h + d < left;
                }
                // n + c − k は n + c − (n + h) = c − h から n + c − l まで
                let flipped = |e: &Expr| -> Option<i64> {
                    if let Expr::Bin(BinOp::Sub, a, b) = e {
                        if let Some(d) = shift(b, k) {
                            return Some(shift(a, n)? - d);
                        }
                    }
                    None
                };
                flipped(index).is_some_and(|c| c - h >= low && c - l < left)
            })
        }
        Expr::Binder { op, var, args, body } if op == "sum" && args.len() == 2 && var != n => {
            let Expr::Num(l) = args[0] else { return !mentions(e, name) };
            let Some(h) = shift(&args[1], n) else { return !mentions(e, name) };
            inner.push((var.clone(), l as i64, h));
            let ok = l.fract() == 0.0 && inside(body, name, n, left, low, inner);
            inner.pop();
            ok
        }
        Expr::Neg(a) => inside(a, name, n, left, low, inner),
        Expr::Bin(_, a, b) => inside(a, name, n, left, low, inner) && inside(b, name, n, left, low, inner),
        Expr::Call(_, v) => v.iter().all(|a| inside(a, name, n, left, low, inner)),
        e => !mentions(e, name),
    }
}

fn mentions(e: &Expr, name: &str) -> bool {
    let hit = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        hit.set(hit.get() || matches!(x, Expr::Index { name: own, .. } if own == name));
        None
    });
    hit.get()
}

/// 一般項で決めた数列が漸化式を満たすこと。項を一般項に替えて、終わりの無い和の等式として（[`super::endless_swap`]）。
/// 別に決めた初めの項があれば、一般項の値と厳密に同じときだけ
pub(super) fn kept(f: &Formula, params: &Params) -> bool {
    let Formula::Quant { exists: false, body, .. } = f else { return false };
    let Formula::Chain(c) = &**body else { return false };
    let Some(Expr::Index { name, .. }) = c.exprs.first() else { return false };
    let fixed: Vec<(i64, f64)> = params.iter().filter_map(|(p, v)| {
        let (head, digits) = crate::expand::split_subscript(p)?;
        (head == name).then(|| Some((digits.parse().ok()?, if v.im == 0.0 { v.re } else { f64::NAN })))?
    }).collect();
    let agrees = |(k, v): &(i64, f64)| {
        let term = super::induction::opened(&Expr::Index { name: name.clone(), index: Box::new(Expr::Num(*k as f64)) });
        let gap = Expr::Bin(BinOp::Sub, Box::new(term), Box::new(Expr::Num(*v)));
        exact(*v).is_some() && !mentions(&gap, name) && crate::complex_rows::term_of(&gap, &[], params).is_ok_and(|t| crate::exact::vanish::vanishes(&crate::exact::commands::expand(&t)))
    };
    fixed.iter().all(agrees) && super::endless_swap::shown(&super::induction::unfolded(f), params)
}

/// 式の中の和・積・積分の番号を、`taken` に無い文字に付け替える（番号の付いた項 $C_k$ に $g(k)$ を入れるとき、$g$ の中の $\sum_k$ と混ざらないように）
fn apart(e: &Expr, taken: &mut Vec<String>) -> Option<Expr> {
    let failed = std::cell::Cell::new(false);
    let names = std::cell::RefCell::new(std::mem::take(taken));
    let out = e.rewrite(&|x| {
        let Expr::Binder { op, var, args, body } = x else { return None };
        let free = ["m", "j", "l", "q", "p", "s", "u", "v", "h"].into_iter().find(|c| !names.borrow().iter().any(|n| n == c));
        let Some(new) = free else {
            failed.set(true);
            return None;
        };
        names.borrow_mut().push(new.to_string());
        let renamed = body.substitute(&|v| (v == var).then(|| Expr::Var(new.into())));
        let mut inner = names.borrow().clone();
        let body = apart(&renamed, &mut inner);
        *names.borrow_mut() = inner;
        failed.set(failed.get() || body.is_none());
        Some(Expr::Binder { op: op.clone(), var: new.into(), args: args.clone(), body: Box::new(body?) })
    });
    *taken = names.into_inner();
    (!failed.get()).then_some(out)
}

/// 式の中の番号の文字の全部（束縛した文字も）
fn letters(e: &Expr, out: &mut Vec<String>) {
    let bound = std::cell::RefCell::new(Vec::new());
    e.rewrite(&|x| {
        if let Expr::Binder { var, args, body, .. } = x {
            bound.borrow_mut().push(var.clone());
            let mut inner = Vec::new();
            args.iter().chain(std::iter::once(&**body)).for_each(|a| letters(a, &mut inner));
            bound.borrow_mut().extend(inner);
        }
        None
    });
    out.extend(bound.into_inner());
    e.collect_vars(out);
}

/// 示せたか（偽とは言わない）
pub(super) fn shown(f: &Formula, params: &Params) -> bool {
    read(f, params).unwrap_or(false)
}

fn read(f: &Formula, params: &Params) -> Option<bool> {
    let Formula::Quant { exists: false, var, range, body } = f else { return None };
    let Formula::Chain(c) = &**body else { return None };
    let ([l, r], [Rel::Eq]) = (c.exprs.as_slice(), c.rels.as_slice()) else { return None };
    let from = first(range.as_deref())?;
    let term = |e: &Expr| if let Expr::Index { name, index } = e { Some((name.clone(), shift(index, var)?)) } else { None };
    let ((name, d), g) = term(l).map(|t| (t, r)).or_else(|| term(r).map(|t| (t, l)))?;
    if mentions(g, &name) {
        return None;
    }
    let def = crate::expand::seq_def(&name)?;
    let (n, left, rule) = def.single_step()?;
    // 決めた初めの項
    let mut starts: Vec<(i64, f64)> = params.iter().filter_map(|(p, v)| {
        let (head, digits) = crate::expand::split_subscript(p)?;
        (head == name && v.im == 0.0).then(|| digits.parse().ok().map(|k| (k, v.re)))?
    }).collect();
    starts.sort_by_key(|s| s.0);
    let low = starts.first()?.0;
    // 初めの項は、low から続いた番号に、ちょうど漸化式が要る個数だけ
    let next = starts.last()?.0 + 1;
    if starts.len() as i64 != next - low || !inside(rule, &name, n, left, low, &mut Vec::new()) {
        return None;
    }
    let mut taken: Vec<String> = params.keys().cloned().chain(crate::expand::names()).chain([var.clone(), n.to_string()]).collect();
    letters(g, &mut taken);
    letters(rule, &mut taken);
    let g = &apart(g, &mut taken)?;
    // a_{m} = g(m − d)
    let at = |m: &Expr| g.substitute(&|v| (v == var).then(|| if d == 0 { m.clone() } else { Expr::Bin(BinOp::Sub, Box::new(m.clone()), Box::new(Expr::Num(d as f64))) }));
    // 決めた番号より前の項は、値が無い
    if from + d < low {
        return None;
    }
    let equal = |a: Expr, b: Expr| Formula::Chain(Chain { exprs: vec![a, b], rels: vec![Rel::Eq], pos: vec![0; 2] });
    for (k, v) in &starts {
        exact(*v)?;
        // 終わりの無い和の値（1/e Σ 1/k! = 1）も、式の計算で
        let gap = Expr::Bin(BinOp::Sub, Box::new(at(&Expr::Num(*k as f64))), Box::new(Expr::Num(*v)));
        let zero = crate::complex_rows::term_of(&gap, &[], params).is_ok_and(|t| crate::exact::vanish::vanishes(&crate::exact::commands::expand(&t)));
        if !zero && super::holds(&equal(at(&Expr::Num(*k as f64)), Expr::Num(*v)), params) != Some(true) {
            return None;
        }
    }
    let put = |e: &Expr| e.rewrite(&|x| match x {
        Expr::Index { name: own, index } if *own == name => Some(at(index)),
        _ => None,
    });
    let head = Expr::Bin(BinOp::Add, Box::new(Expr::Var(n.to_string())), Box::new(Expr::Num(left as f64)));
    let step = Formula::Quant {
        exists: false,
        var: n.to_string(),
        range: Some(Box::new(SetE::Inter(Box::new(SetE::Numbers('ℤ')), Box::new(SetE::Interval { lo: Expr::Num((next - left) as f64), hi: Expr::Num(f64::INFINITY), lo_open: false, hi_open: true })))),
        body: Box::new(equal(at(&head), put(rule))),
    };
    let known = || crate::expand::isolated(|| super::decide(&step, params)).is_some_and(|a| matches!(a.0, super::Answer::Known(true, _)));
    Some(super::endless_swap::shown(&step, params) || known())
}
