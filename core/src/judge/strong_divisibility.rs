//! フィボナッチ数列のような、強い整除列の文: $\gcd(F_m,F_n)=F_{\gcd(m,n)}$・$m\mid n\Rightarrow F_m\mid F_n$・$\gcd(F_n,F_{n+1})=1$。
//!
//! $u_0=0$、$u_1=1$、$u_{n+2}=Pu_{n+1}+Qu_n$（$P,Q$ は互いに素な整数）なら、$\gcd(u_m,u_n)=\lvert u_{\gcd(m,n)}\rvert$（$m,n\ge0$）。
//! $u_{m+n}=u_{m+1}u_n+Qu_mu_{n-1}$ と $\gcd(u_{n+1},u_n)=1$・$\gcd(u_n,Q)=1$ から、番号の互除法になるため。この等式を使って、
//! 最大公約数を番号の側へ移し、番号の最大公約数を計算して比べる。$P,Q\ge0$ なら $u_n\ge0$ なので、絶対値は要らない。
//!
//! 示せなければ、小さい番号を順に入れて反例を探す（[`super::small_cases`]）

use std::cell::Cell;

use super::prime_powers::{divides, ground, Ground};
use crate::eval::Params;
use crate::exact::num::{as_int, gcd, Int, Rat};
use crate::functions::Func;
use crate::parser::{Expr, Formula, Rel};

pub(super) const WHY: &str = "u_0 = 0、u_1 = 1 と、互いに素な 2 つの係数の 3 項間の漸化式で決まる数列では、gcd(u_m, u_n) = u_gcd(m, n) です（番号の互除法）";

/// 強い整除列か（係数は 0 以上）
fn strong(name: &str, params: &Params) -> bool {
    let at = |k: i64| super::term(name, k, params);
    let (Some((2, _)), Some(b), Some(c), Some(d)) = (super::recurring::shape(name, params), at(1), at(2), at(3)) else { return false };
    if b != Rat::ONE || at(0).is_some_and(|a| a != Rat::ZERO) {
        return false;
    }
    // u_0 = 0 なら u_2 = P、u_3 = P² + Q。初項を u_1・u_2 で書いた数列も、この P・Q の漸化式を満たせば u_0 = 0 と同じ
    let (Some(p), Some(d)) = (as_int(&c), as_int(&d)) else { return false };
    let q = d - &p * &p;
    // 階数 2 でも、番号の式の足された漸化式でないことを、先の項で確かめる
    let recurs = (1..8).all(|k| matches!((at(k), at(k + 1), at(k + 2)), (Some(x), Some(y), Some(z)) if z == y.clone() * Rat::from(p.clone()) + x.clone() * Rat::from(q.clone())));
    recurs && p >= Int::ZERO && q > Int::ZERO && gcd(&p, &q) == Int::ONE
}

fn index<'a>(e: &'a Expr, name: &str) -> Option<&'a Expr> {
    match e {
        Expr::Index { name: n, index } if n == name => Some(index),
        _ => None,
    }
}

/// $a^m-1$（$a$ は 2 以上の数か、文字）の $a$ と $m$
fn less_one(e: &Expr) -> Option<(&Expr, &Expr)> {
    let Expr::Bin(crate::parser::BinOp::Sub, p, one) = e else { return None };
    let Expr::Bin(crate::parser::BinOp::Pow, a, m) = &**p else { return None };
    (**one == Expr::Num(1.0) && matches!(&**a, Expr::Num(v) if *v >= 2.0 && v.fract() == 0.0)).then_some((&**a, &**m))
}

/// 1 と 0 の番号の項・$\gcd(u_a,u_b)$ を直した式
fn moved(e: &Expr, hit: &Cell<bool>, params: &Params) -> Expr {
    e.rewrite(&|x| {
        let Expr::Call(Func::Gcd, v) = x else { return None };
        if let (Some((p, i)), Some((q, j))) = (less_one(&v[0]), less_one(&v[1])) {
            // gcd(a^m − 1, a^n − 1) = a^{gcd(m, n)} − 1
            return (p == q).then(|| {
                hit.set(true);
                crate::diff::sub(Expr::Bin(crate::parser::BinOp::Pow, Box::new(p.clone()), Box::new(Expr::Call(Func::Gcd, vec![i.clone(), j.clone()]))), Expr::Num(1.0))
            });
        }
        let (a, b) = (moved(&v[0], hit, params), moved(&v[1], hit, params));
        let Expr::Index { name, index: i } = &a else { return None };
        let j = index(&b, name)?;
        strong(name, params).then(|| {
            hit.set(true);
            Expr::Index { name: name.clone(), index: Box::new(Expr::Call(Func::Gcd, vec![(**i).clone(), j.clone()])) }
        })
    })
}

/// 番号の文の判定
fn holds(heads: &[(String, crate::parser::SetE)], given: &[Formula], f: Formula, params: &Params) -> bool {
    let body = match given.len() {
        0 => f,
        1 => Formula::Implies(Box::new(given[0].clone()), Box::new(f)),
        _ => Formula::Implies(Box::new(Formula::And(given.to_vec())), Box::new(f)),
    };
    let whole = heads.iter().rev().fold(body, |b, (n, r)| Formula::Quant { exists: false, var: n.clone(), range: Some(Box::new(r.clone())), body: Box::new(b) });
    super::holds(&whole, params) == Some(true) || super::known(&whole, params).is_some_and(|k| k.0)
}

pub(super) fn decide(f: &Formula, params: &Params) -> Option<(bool, Vec<(String, String)>)> {
    // 番号つきの項の、最大公約数か整除のある文だけ
    let (terms, whole) = (Cell::new(false), Cell::new(false));
    let _ = f.rewrite_exprs(&|e| {
        let _ = e.rewrite(&|x| {
            if let Expr::Call(Func::Gcd | Func::Mod, v) = x {
                whole.set(whole.get() || v.iter().all(|e| matches!(e, Expr::Index { .. })) || v.iter().any(|e| matches!(e, Expr::Index { index, .. } if !matches!(**index, Expr::Num(_)))));
            }
            terms.set(terms.get() || matches!(x, Expr::Index { .. }));
            if matches!(x, Expr::Call(Func::Gcd, v) if v.iter().all(|e| less_one(e).is_some_and(|(_, m)| !matches!(m, Expr::Num(_))))) {
                terms.set(true);
                whole.set(true);
            }
            None
        });
        None
    });
    if !terms.get() || !whole.get() {
        return None;
    }
    let (mut heads, mut grounds, mut body) = (Vec::new(), Vec::new(), f);
    while let Formula::Quant { exists: false, var, range: Some(r), body: b } = body {
        grounds.push((var.clone(), ground(r).filter(|g| *g != Ground::Whole)?));
        heads.push((var.clone(), (**r).clone()));
        body = b;
    }
    // 合同式の e − 0 は e
    let plain = body.rewrite_exprs(&|e| Some(e.rewrite(&|x| match x {
        Expr::Call(Func::Mod, v) => match &v[0] {
            Expr::Bin(crate::parser::BinOp::Sub, a, z) if **z == Expr::Num(0.0) => Some(Expr::Call(Func::Mod, vec![(**a).clone(), v[1].clone()])),
            _ => None,
        },
        _ => None,
    })));
    let mut body = &plain;
    let claim = body;
    let mut given: Vec<Formula> = Vec::new();
    while let Formula::Implies(a, b) = body {
        match &**a {
            Formula::And(v) if divides(a).is_none() => given.extend(v.iter().cloned()),
            a => given.push(a.clone()),
        }
        body = b;
    }
    let same = |a: &Expr, b: &Expr| {
        let equal = |a: &Expr, b: &Expr| Formula::Chain(crate::parser::Chain { exprs: vec![a.clone(), b.clone()], rels: vec![Rel::Eq], pos: vec![0; 2] });
        // gcd(i, j) = i は、i ∣ j
        let quick = match (a, b) {
            (Expr::Call(Func::Gcd, v), b) if v[0] == *b => equal(&Expr::Call(Func::Mod, vec![v[1].clone(), b.clone()]), &Expr::Num(0.0)),
            _ => equal(a, b),
        };
        a == b || super::prime_powers::follows(&grounds, &given, &quick, params) || holds(&heads, &given, Formula::Chain(crate::parser::Chain { exprs: vec![a.clone(), b.clone()], rels: vec![Rel::Eq], pos: vec![0; 2] }), params)
    };
    let shown = if let Some((d, n)) = divides(body) {
        // m ∣ n なら u_m ∣ u_n
        match d {
            Expr::Index { name, index: i } if strong(name, params) => index(n, name).is_some_and(|j| same(&Expr::Call(Func::Gcd, vec![(**i).clone(), j.clone()]), i)),
            _ => false,
        }
    } else if let Formula::Chain(c) = body {
        let hit = Cell::new(false);
        let sides: Vec<Expr> = c.exprs.iter().map(|e| moved(e, &hit, params)).collect();
        hit.get() && c.rels.iter().all(|r| *r == Rel::Eq) && sides.windows(2).all(|w| match (&w[0], &w[1]) {
            (Expr::Index { name, index: i }, b) => match index(b, name) {
                Some(j) => same(i, j),
                // u_1 = 1 なので、番号の最大公約数が 1
                None => *b == Expr::Num(1.0) && (same(i, &Expr::Num(1.0)) || super::term(name, 2, params) == Some(Rat::ONE) && same(&Expr::Call(Func::Mod, vec![Expr::Num(2.0), (**i).clone()]), &Expr::Num(0.0))),
            },
            (a, Expr::Index { name, index: j }) => *a == Expr::Num(1.0) && same(j, &Expr::Num(1.0)) && super::term(name, 1, params) == Some(Rat::ONE),
            (a, b) => a == b || less_one(a).zip(less_one(b)).is_some_and(|((p, i), (q, j))| p == q && same(i, j)),
        })
    } else {
        false
    };
    if shown {
        return Some((true, Vec::new()));
    }
    super::small_cases::against(&grounds, claim, params).map(|at| (false, at))
}
