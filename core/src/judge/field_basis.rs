//! 有理数を動く文字と、根号の数の入った等式 $a+b\sqrt2=0$ を、有理数だけの等式の組 $a=0\land b=0$ に直す。
//!
//! 素数の分数乗の積 $\prod p^{e_p}$（$0\le e_p<1$）と、その $i$ 倍は、有理数の上で 1 次独立（[`crate::exact::radical_field`]）。
//! 等式の両辺の差を、有理数を動く文字の多項式として開き、根号ごとに係数をまとめれば、差が 0 なのは、どの係数も 0 のときだけ:
//!
//! - $\forall a,b\in\mathbb Q\ (a+b\sqrt2=0\Rightarrow a=0\land b=0)$（1 次独立の定義）
//! - $\exists u,v\in\mathbb Q\ (u+v\sqrt2)^2=3$: $u^2+2v^2=3\land2uv=0$ は、$u=0$ の場合と $v=0$ の場合に
//! - $\exists a,b\in\mathbb Q\ (\sqrt2+\sqrt3)^2+a(\sqrt2+\sqrt3)+b=0$（2 次の多項式の根か）
//!
//! 直した文は、元の文とちょうど同じ真偽。1 つでも実数を動く文字の入った等式は、そのままにする

use fieldnum::trees::CollectTree as _;
use std::cell::Cell;
use std::collections::BTreeMap;

use crate::eval::Params;
use crate::exact::num::Rat;
use crate::exact::radical_field::{Key, Rad};
use crate::parser::{BinOp, Chain, Expr, Formula, Rel, SetE};

/// 答えの注
pub(super) const WHY: &str = "素数の分数乗の積（√2・∛4・√6 など）は有理数の上で 1 次独立なので、根号ごとの係数がどれも 0 かで決めた";
const DEGREE: u32 = 8;
const TERMS: usize = 400;

/// 文字のべきの積 → 根号の数の係数
type Poly = BTreeMap<Vec<(String, u32)>, Rad>;

/// 等式を直した文。直す所が無ければ None
pub(super) fn rational(f: &Formula, params: &Params) -> Option<Formula> {
    let hit = Cell::new(false);
    let g = walk(f, &mut Vec::new(), params, &hit);
    hit.get().then(|| spread(g))
}

/// 「ある x で、A か B」を「ある x で A、か、ある x で B」に
fn spread(f: Formula) -> Formula {
    match f {
        Formula::Quant { exists: true, var, range, body } => match spread(*body) {
            Formula::Or(v) => Formula::Or(v.into_iter().map(|g| without(var.clone(), range.clone(), g)).collect()),
            g => without(var, range, g),
        },
        Formula::Not(a) => Formula::Not(Box::new(spread(*a))),
        f => f,
    }
}

/// 「ある `var` で `g`」。0 と決まった文字・使わない文字は、範囲に値があるので消す
fn without(var: String, range: Option<Box<SetE>>, g: Formula) -> Formula {
    let whole = matches!(range.as_deref(), Some(SetE::Numbers('ℚ' | 'ℤ')));
    let used = |g: &Formula| {
        let mut names = Vec::new();
        g.collect_vars(&mut names);
        names.contains(&var)
    };
    // 「かつ」の中の $v=0$ を外す（内側の、ほかの文字の「ある」の中も）
    fn dropped(f: &Formula, v: &str) -> Formula {
        let nil = |f: &Formula| matches!(f, Formula::Chain(c) if c.rels == [Rel::Eq] && matches!(c.exprs.as_slice(), [Expr::Var(n), Expr::Num(z)] if n == v && *z == 0.0));
        match f {
            Formula::Quant { exists: true, var, range, body } if var != v => Formula::Quant { exists: true, var: var.clone(), range: range.clone(), body: Box::new(dropped(body, v)) },
            Formula::And(all) if all.iter().any(nil) && !all.iter().all(nil) => {
                let mut rest: Vec<Formula> = all.iter().filter(|f| !nil(f)).cloned().collect();
                if rest.len() == 1 { rest.remove(0) } else { Formula::And(rest) }
            }
            f => f.clone(),
        }
    }
    let left = dropped(&g, &var);
    if whole && !used(&left) { left } else { Formula::Quant { exists: true, var, range, body: Box::new(g) } }
}

/// 有理数だけの範囲か
fn inside(s: &SetE) -> bool {
    match s {
        SetE::Numbers(c) => matches!(c, 'ℚ' | 'ℤ' | 'ℕ'),
        SetE::Inter(a, b) => inside(a) || inside(b),
        SetE::Diff(a, _) => inside(a),
        _ => false,
    }
}

fn walk(f: &Formula, names: &mut Vec<String>, params: &Params, hit: &Cell<bool>) -> Formula {
    let two = |a: &Formula, b: &Formula, names: &mut Vec<String>| (Box::new(walk(a, names, params, hit)), Box::new(walk(b, names, params, hit)));
    match f {
        Formula::Quant { exists, var, range, body } => {
            // 同じ名前の、外側の文字を隠す
            let hidden = names.iter().position(|n| n == var).map(|k| names.remove(k));
            let own = range.as_deref().is_some_and(inside);
            if own {
                names.push(var.clone());
            }
            let body = Box::new(walk(body, names, params, hit));
            if own {
                names.pop();
            }
            names.extend(hidden);
            Formula::Quant { exists: *exists, var: var.clone(), range: range.clone(), body }
        }
        Formula::Not(a) => Formula::Not(Box::new(walk(a, names, params, hit))),
        Formula::And(v) => Formula::And(v.iter().map(|g| walk(g, names, params, hit)).collect()),
        Formula::Or(v) => Formula::Or(v.iter().map(|g| walk(g, names, params, hit)).collect()),
        Formula::Implies(a, b) => {
            let (a, b) = two(a, b, names);
            Formula::Implies(a, b)
        }
        Formula::Iff(a, b) => {
            let (a, b) = two(a, b, names);
            Formula::Iff(a, b)
        }
        Formula::Ne(a, b) => match split(a, b, names, params) {
            Some(g) => {
                hit.set(true);
                Formula::Not(Box::new(g))
            }
            None => f.clone(),
        },
        Formula::Chain(c) if c.exprs.len() == 2 && c.rels[0] == Rel::Eq => match split(&c.exprs[0], &c.exprs[1], names, params) {
            Some(g) => {
                hit.set(true);
                g
            }
            None => f.clone(),
        },
        f => f.clone(),
    }
}

/// $a=b$ と同じ、有理数の係数の等式の組。根号が 1 つも残らなければ None
fn split(a: &Expr, b: &Expr, names: &[String], params: &Params) -> Option<Formula> {
    let gap = Expr::Bin(BinOp::Sub, Box::new(a.clone()), Box::new(b.clone()));
    if !names.iter().any(|n| gap.uses_var(n)) {
        return None;
    }
    let p = read(&super::induction::opened(&gap), names, params)?;
    let mut by: BTreeMap<Key, Vec<(Vec<(String, u32)>, Rat)>> = BTreeMap::new();
    for (m, c) in &p {
        for (k, q) in c.keyed_parts() {
            by.entry(k.clone()).or_default().push((m.clone(), q.clone()));
        }
    }
    if !by.keys().any(|k| *k != Key::default()) {
        return None;
    }
    let zero = |terms: &Vec<(Vec<(String, u32)>, Rat)>| {
        let sum = terms.iter().map(|(m, q)| {
            m.iter().fold(super::literal::written(q), |e, (v, k)| {
                let x = Expr::Var(v.clone());
                let x = if *k == 1 { x } else { Expr::Bin(BinOp::Pow, Box::new(x), Box::new(Expr::Num(f64::from(*k)))) };
                Expr::Bin(BinOp::Mul, Box::new(e), Box::new(x))
            })
        });
        let sum = sum.reduce(|a, b| Expr::Bin(BinOp::Add, Box::new(a), Box::new(b))).unwrap_or(Expr::Num(0.0));
        Formula::Chain(Chain { exprs: vec![sum, Expr::Num(0.0)], rels: vec![Rel::Eq], pos: vec![0; 2] })
    };
    let mut all: Vec<Formula> = by.values().map(zero).collect();
    // 項 1 つの $cuv=0$ は、文字のどれかが 0。その文字を消した組の「または」に
    if let Some(at) = by.values().position(|t| t.len() == 1 && t[0].0.len() > 1).filter(|_| all.len() > 1) {
        let letters: Vec<String> = by.values().nth(at)?.first()?.0.iter().map(|m| m.0.clone()).collect();
        all.remove(at);
        let nil = |v: &String| {
            let own = Formula::Chain(Chain { exprs: vec![Expr::Var(v.clone()), Expr::Num(0.0)], rels: vec![Rel::Eq], pos: vec![0; 2] });
            let rest = all.iter().map(|g| crate::logic::substitute(g, &|n: &str| (n == v).then_some(Expr::Num(0.0))));
            Formula::And([own].into_iter().chain(rest).collect())
        };
        return Some(Formula::Or(letters.iter().map(nil).collect()));
    }
    Some(if all.len() == 1 { all.remove(0) } else { Formula::And(all) })
}

fn constant(r: Rad) -> Poly {
    if r.is_zero() { Poly::new() } else { [(Vec::new(), r)].into_iter().collect_tree() }
}

fn times(a: &Poly, b: &Poly) -> Option<Poly> {
    let mut out = Poly::new();
    for (m, c) in a {
        for (n, d) in b {
            let mut k: BTreeMap<String, u32> = m.iter().cloned().collect_tree();
            n.iter().for_each(|(v, e)| *k.entry(v.clone()).or_default() += e);
            if k.values().sum::<u32>() > DEGREE {
                return None;
            }
            let e = out.entry(k.into_iter().collect()).or_default();
            *e = e.add(&c.mul(d));
        }
    }
    out.retain(|_, c| !c.is_zero());
    (out.len() <= TERMS).then_some(out)
}

fn read(e: &Expr, names: &[String], params: &Params) -> Option<Poly> {
    if !names.iter().any(|n| e.uses_var(n)) {
        // ほかの動く文字が残っていれば、値にならない
        let t = crate::exact::term_of(e, params)?;
        return Some(constant(Rad::of_term(&t)?));
    }
    match e {
        Expr::Var(v) => Some([(vec![(v.clone(), 1)], Rad::rational(Rat::ONE))].into_iter().collect_tree()),
        Expr::Neg(a) => Some(read(a, names, params)?.into_iter().map(|(m, c)| (m, c.scale(&-Rat::ONE))).collect_tree()),
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            let (mut p, q) = (read(a, names, params)?, read(b, names, params)?);
            let sign = if *op == BinOp::Add { Rat::ONE } else { -Rat::ONE };
            for (m, c) in q {
                let e = p.entry(m).or_default();
                *e = e.add(&c.scale(&sign));
            }
            p.retain(|_, c| !c.is_zero());
            Some(p)
        }
        Expr::Bin(BinOp::Mul, a, b) => times(&read(a, names, params)?, &read(b, names, params)?),
        Expr::Bin(BinOp::Div, a, b) if !names.iter().any(|n| b.uses_var(n)) => {
            let d = Rad::of_term(&crate::exact::term_of(b, params)?)?.inverse()?;
            Some(read(a, names, params)?.into_iter().map(|(m, c)| (m, c.mul(&d))).collect_tree())
        }
        Expr::Bin(BinOp::Pow, a, k) => {
            let Expr::Num(k) = **k else { return None };
            if k.fract() != 0.0 || !(1.0..=f64::from(DEGREE)).contains(&k) {
                return None;
            }
            let p = read(a, names, params)?;
            (1..k as u32).try_fold(p.clone(), |q, _| times(&q, &p))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_products_split_into_cases() {
        let f = crate::parser::parse_formula("@exists(u∈ℚ) @exists(v∈ℚ) (u+v*sqrt(2))^2=3", &[]).unwrap();
        let g = rational(&f, &Params::new()).unwrap();
        // u = 0 の場合と v = 0 の場合。消えた文字の「ある」は残らない
        let Formula::Or(v) = &g else { panic!("{g:?}") };
        assert_eq!(v.len(), 2);
        for one in v {
            let Formula::Quant { exists: true, body, .. } = one else { panic!("{one:?}") };
            assert!(matches!(**body, Formula::Chain(_)), "{one:?}");
        }
        assert_eq!(super::super::truth(&g, &Params::new()), Some(false));
    }
}
