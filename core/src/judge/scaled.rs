//! 2 つの整数を動く、同次の文 $\forall p,q\in\mathbb N\ p^2\ne2q^2$ を、比 $r=p/q$ の 1 文字の文に直す（$\sqrt2$ が無理数であることの、教科書の書き方）。
//!
//! どの等式・不等式も両辺の次数が同じなら、$(p,q)$ を $k$ 倍しても真偽は変わらない。だから $q=1$ とした有理数 $r$ の文と、ちょうど同じ真偽:
//!
//! - $\forall p,q\in\mathbb N\ P(p,q)$ は $\forall r\in\mathbb Q,r>0\ P(r,1)$
//! - $\forall p,q\in\mathbb Z\ P(p,q)$（= と ≠ だけ）は $P(0,0)\land P(1,0)\land\forall r\in\mathbb Q\ P(r,1)$
//!
//! $\gcd(p,q)=1$ は、∃ の「かつ」の中では外してよい（公約数で割っても、残りの真偽は変わらない）

use crate::eval::Params;
use crate::parser::{BinOp, Expr, Formula, Rel, SetE};

/// 答えの注
pub(super) const WHY: &str = "両辺の次数が同じなので、比 r = p/q（有理数）の文に直して調べました";

/// 正の倍だけで変わらない（ℕ）か、0 でないどの倍でも変わらない（ℤ・ℚ）か
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Positive,
    Whole,
}

fn kind(range: Option<&SetE>) -> Option<Kind> {
    Some(match range? {
        SetE::Numbers('ℕ') => Kind::Positive,
        SetE::Numbers('ℤ' | 'ℚ') => Kind::Whole,
        SetE::Inter(a, b) => match (&**a, &**b) {
            (SetE::Numbers('ℤ' | 'ℕ'), SetE::Interval { lo: Expr::Num(lo), hi, lo_open, .. }) | (SetE::Interval { lo: Expr::Num(lo), hi, lo_open, .. }, SetE::Numbers('ℤ' | 'ℕ'))
                if hi.infinity_sign() == Some(1) && (*lo == 1.0 && !lo_open || *lo == 0.0 && *lo_open) =>
            {
                Kind::Positive
            }
            _ => return None,
        },
        _ => return None,
    })
}

/// 式の次数。`Some(None)` は 0（どの次数でもよい）、`None` は同次でない
fn degree(e: &Expr, p: &str, q: &str) -> Option<Option<i32>> {
    let go = |e: &Expr| degree(e, p, q);
    if !e.uses_var(p) && !e.uses_var(q) {
        return Some(if matches!(e, Expr::Num(v) if *v == 0.0) { None } else { Some(0) });
    }
    Some(match e {
        Expr::Var(_) => Some(1),
        Expr::Neg(a) => go(a)?,
        Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => match (go(a)?, go(b)?) {
            (None, d) | (d, None) => d,
            (Some(a), Some(b)) if a == b => Some(a),
            _ => return None,
        },
        Expr::Bin(BinOp::Mul, a, b) => match (go(a)?, go(b)?) {
            (Some(a), Some(b)) => Some(a + b),
            _ => None,
        },
        Expr::Bin(BinOp::Div, a, b) => match (go(a)?, go(b)?) {
            (a, Some(b)) => a.map(|a| a - b),
            _ => return None,
        },
        Expr::Bin(BinOp::Pow, a, k) => match &**k {
            Expr::Num(k) if k.fract() == 0.0 && (1.0..=64.0).contains(k) => go(a)?.map(|d| d * *k as i32),
            _ => return None,
        },
        _ => return None,
    })
}

/// どの等式・不等式も同次か
fn even(f: &Formula, p: &str, q: &str, kind: Kind) -> bool {
    let go = |f: &Formula| even(f, p, q, kind);
    let same = |a: &Expr, b: &Expr| match (degree(a, p, q), degree(b, p, q)) {
        (Some(Some(a)), Some(Some(b))) => a == b,
        (Some(_), Some(_)) => true,
        _ => false,
    };
    match f {
        Formula::True | Formula::False => true,
        Formula::Chain(c) => c.exprs.windows(2).zip(&c.rels).all(|(w, r)| (*r == Rel::Eq || kind == Kind::Positive) && same(&w[0], &w[1])),
        Formula::Ne(a, b) => same(a, b),
        Formula::Not(a) => go(a),
        Formula::And(v) | Formula::Or(v) => v.iter().all(go),
        Formula::Iff(a, b) | Formula::Implies(a, b) => go(a) && go(b),
        _ => false,
    }
}

/// $\gcd(p,q)=1$
fn coprime(f: &Formula, p: &str, q: &str) -> bool {
    let is = |e: &Expr, n: &str| matches!(e, Expr::Var(v) if v == n);
    let call = |e: &Expr| matches!(e, Expr::Call(crate::functions::Func::Gcd, v) if matches!(v.as_slice(), [a, b] if is(a, p) && is(b, q) || is(a, q) && is(b, p)));
    let one = |e: &Expr| matches!(e, Expr::Num(v) if *v == 1.0);
    matches!(f, Formula::Chain(c) if c.rels == [Rel::Eq] && (call(&c.exprs[0]) && one(&c.exprs[1]) || one(&c.exprs[0]) && call(&c.exprs[1])))
}

/// 比の文。当てはまらなければ None
pub(super) fn ratio(f: &Formula, params: &Params) -> Option<Formula> {
    if let Formula::Not(a) = f {
        return Some(Formula::Not(Box::new(ratio(a, params)?)));
    }
    let Formula::Quant { exists, var: p, range, body } = f else { return None };
    let Formula::Quant { exists: inner, var: q, range: second, body } = &**body else { return None };
    // p ∈ ℤ, q ∈ ℕ は、比が有理数の全体を動く
    let (a, b) = (kind(range.as_deref())?, kind(second.as_deref())?);
    if exists != inner || p == q || (a, b) == (Kind::Positive, Kind::Whole) {
        return None;
    }
    let k = if b == Kind::Whole { Kind::Whole } else { Kind::Positive };
    let mut body = (**body).clone();
    let mut together = false;
    if let (true, Formula::And(v)) = (*exists, &body) {
        let left: Vec<Formula> = v.iter().filter(|f| !coprime(f, p, q)).cloned().collect();
        together = left.len() < v.len();
        body = if left.is_empty() { return None } else { Formula::And(left) };
    }
    let mut names = Vec::new();
    body.collect_vars(&mut names);
    if !names.contains(p) || !names.contains(q) || !even(&body, p, q, k) {
        return None;
    }
    let r = ["r", "s", "t"].into_iter().find(|n| !names.iter().any(|m| m == n))?;
    let at = |a: Expr, b: Expr| body.rewrite_exprs(&|e| match e {
        Expr::Var(v) if v == p => Some(a.clone()),
        Expr::Var(v) if v == q => Some(b.clone()),
        _ => None,
    });
    let num = Expr::Num;
    let whole = Box::new(SetE::Numbers('ℚ'));
    let positive = || SetE::Interval { lo: num(0.0), hi: num(f64::INFINITY), lo_open: true, hi_open: true };
    let range = if a == Kind::Positive { SetE::Inter(whole, Box::new(positive())) } else { *whole };
    let line = Formula::Quant { exists: *exists, var: r.into(), range: Some(Box::new(range)), body: Box::new(at(Expr::Var(r.into()), num(1.0))) };
    if k == Kind::Positive {
        return Some(line);
    }
    let mut all = vec![at(num(1.0), num(0.0)), line];
    if !together {
        all.insert(0, at(num(0.0), num(0.0)));
    }
    Some(if *exists { Formula::Or(all) } else { Formula::And(all) })
}
