//! 素数を動く文 $\forall p\in\mathbb P\ (p>3\Rightarrow24\mid p^2-1)$ を、余りの類で。
//!
//! 文の中の余り・整除の周期を $M$、比べている数の一番大きいものを $c$ とする。$L=\max(c,M)$ までの素数は 1 つずつ入れて調べる。
//! それより大きい素数は $M$ と互いに素なので、$\gcd(r,M)=1$ の類 $p=Mk+r>L$ の全部の**整数**で文が成り立てば、どの素数でも成り立つ。
//! これは十分条件（素数でない数でも成り立つことを使う）なので、示せなければ答えない。反例は、素数を順に入れる今までの道が見つける

use super::monotone::told;
use super::periodic;
use crate::eval::Params;
use crate::parser::{Chain, Expr, Formula, Rel, SetE};

/// 1 つずつ調べる素数と、類の数の上限
const MOST: i128 = 3000;

/// 決められれば真偽
pub(super) fn decide(f: &Formula, params: &Params) -> Option<bool> {
    // 「p は素数」を仮定に書いた ∀p (p は素数 ⇒ φ)・∃p (p は素数 ∧ φ) も、素数を動く文
    let named = prime_letter(f);
    let f = named.as_ref().unwrap_or(f);
    let Formula::Quant { exists, var, range: Some(range), body } = f else { return None };
    if !matches!(&**range, SetE::Named(n) if matches!(n.as_str(), "vec_P" | "bb_P") && crate::expand::set_def(n).is_none()) {
        return None;
    }
    // ∃p φ は ¬∀p ¬φ
    let body = if *exists { Formula::Not(body.clone()) } else { (**body).clone() };
    // 大きい素数の全部で成り立たない文は偽（素数は無限にある）
    if far(&body, var, &mut 1, params) == Some(Formula::False) {
        return Some(*exists);
    }
    every(&body, var, params).then_some(!exists)
}

/// $\forall p\,(p\text{ は素数}\Rightarrow\varphi)$ を $\forall p\in\mathbb P\ \varphi$ に
fn prime_letter(f: &Formula) -> Option<Formula> {
    let Formula::Quant { exists, var, range, body } = f else { return None };
    if !matches!(range.as_deref(), None | Some(SetE::Numbers('ℝ' | 'ℚ' | 'ℤ' | 'ℕ'))) || crate::expand::set_def("bb_P").is_some() {
        return None;
    }
    let prime = |g: &Formula| {
        let Formula::Chain(Chain { exprs, rels, .. }) = g else { return false };
        matches!((exprs.as_slice(), rels.as_slice()), ([Expr::Call(crate::functions::Func::IsPrime, a), Expr::Num(n)], [Rel::Eq]) if *n == 1.0 && matches!(a.as_slice(), [Expr::Var(v)] if v == var))
    };
    let (given, rest) = match (&**body, exists) {
        (Formula::Implies(a, b), false) => (crate::logic::conjuncts(a), vec![(**b).clone()]),
        (Formula::And(v), true) => (v.iter().collect(), Vec::new()),
        _ => return None,
    };
    let at = given.iter().position(|g| prime(g))?;
    let mut others: Vec<Formula> = given.iter().enumerate().filter(|(k, _)| *k != at).map(|(_, g)| (*g).clone()).collect();
    let body = match (others.len(), rest.into_iter().next()) {
        (0, Some(b)) => b,
        (_, Some(b)) => Formula::Implies(Box::new(if others.len() == 1 { others.remove(0) } else { Formula::And(others) }), Box::new(b)),
        (0, None) => Formula::True,
        (1, None) => others.remove(0),
        _ => Formula::And(others),
    };
    Some(Formula::Quant { exists: *exists, var: var.clone(), range: Some(Box::new(SetE::Named("bb_P".into()))), body: Box::new(body) })
}

fn num(n: i128) -> Expr {
    Expr::Num(n as f64)
}

/// どの素数 `p` でも `body` か
fn every(body: &Formula, p: &str, params: &Params) -> bool {
    let mut bound = 1;
    let Some(large) = far(body, p, &mut bound, params) else { return false };
    let Some((period, at)) = periodic::classes(&large, p) else { return false };
    let limit = bound.max(period);
    if limit > MOST {
        return false;
    }
    let put = |f: &Formula, to: &Expr| crate::logic::substitute(f, &|v: &str| (v == p).then(|| to.clone()));
    let prime = |n: i128| (2..).take_while(|d| d * d <= n).all(|d| n % d != 0);
    let small = (2..=limit).filter(|n| prime(*n)).all(|q| told(&put(body, &num(q)), params) == Some(true));
    let k = "k′";
    let gcd = |mut a: i128, mut b: i128| {
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a
    };
    small
        && (0..period).filter(|r| gcd(*r, period) == 1).all(|r| {
            let place = crate::diff::add(crate::diff::mul(num(period), Expr::Var(k.into())), num(r));
            let beyond = Formula::Chain(Chain { exprs: vec![place.clone(), num(limit)], rels: vec![Rel::Gt], pos: vec![0; 2] });
            let inner = match put(&at(r), &place) {
                Formula::True => return true,
                inner => Formula::Implies(Box::new(beyond), Box::new(inner)),
            };
            told(&Formula::Quant { exists: false, var: k.into(), range: Some(Box::new(SetE::Numbers('ℤ'))), body: Box::new(inner) }, params) == Some(true)
        })
}

/// $p$ が `bound` より大きいときの文: $p$ と数の大小・等しさを、真偽に
fn far(f: &Formula, p: &str, bound: &mut i128, params: &Params) -> Option<Formula> {
    let me = |e: &Expr| matches!(e, Expr::Var(v) if v == p);
    // 文字の無い数（10^6 など）
    let whole = |e: &Expr| crate::logic::end_value(e, params).filter(|v| v.abs() < 1e9 && !e.uses_var(p)).map(|v| v.ceil() as i128);
    let list = |v: &[Formula], bound: &mut i128| v.iter().map(|g| far(g, p, bound, params)).collect::<Option<Vec<_>>>();
    Some(match f {
        Formula::Chain(Chain { exprs, rels, .. }) => {
            let mut left = Vec::new();
            for (i, rel) in rels.iter().enumerate() {
                let (a, b) = (&exprs[i], &exprs[i + 1]);
                let holds = match (me(a), me(b), whole(a), whole(b)) {
                    (true, _, _, Some(n)) => {
                        *bound = (*bound).max(n);
                        Some(matches!(rel, Rel::Gt | Rel::Ge))
                    }
                    (_, true, Some(n), _) => {
                        *bound = (*bound).max(n);
                        Some(matches!(rel, Rel::Lt | Rel::Le))
                    }
                    _ => None,
                };
                match holds {
                    Some(true) => {}
                    Some(false) => return Some(Formula::False),
                    None => left.push(Formula::Chain(Chain { exprs: vec![a.clone(), b.clone()], rels: vec![*rel], pos: vec![0; 2] })),
                }
            }
            match left.len() {
                0 => Formula::True,
                1 => left.remove(0),
                _ => Formula::And(left),
            }
        }
        Formula::Ne(a, b) => match (me(a), me(b), whole(a), whole(b)) {
            (true, _, _, Some(n)) | (_, true, Some(n), _) => {
                *bound = (*bound).max(n);
                Formula::True
            }
            _ => f.clone(),
        },
        Formula::Not(a) => match far(a, p, bound, params)? {
            Formula::True => Formula::False,
            Formula::False => Formula::True,
            g => Formula::Not(Box::new(g)),
        },
        Formula::And(v) => {
            let v = list(v, bound)?;
            if v.contains(&Formula::False) {
                return Some(Formula::False);
            }
            let v: Vec<Formula> = v.into_iter().filter(|g| *g != Formula::True).collect();
            if v.is_empty() { Formula::True } else { Formula::And(v) }
        }
        Formula::Or(v) => {
            let v = list(v, bound)?;
            if v.contains(&Formula::True) {
                return Some(Formula::True);
            }
            let v: Vec<Formula> = v.into_iter().filter(|g| *g != Formula::False).collect();
            if v.is_empty() { Formula::False } else { Formula::Or(v) }
        }
        Formula::Implies(a, b) => match (far(a, p, bound, params)?, far(b, p, bound, params)?) {
            (Formula::False, _) | (_, Formula::True) => Formula::True,
            (Formula::True, b) => b,
            (a, b) => Formula::Implies(Box::new(a), Box::new(b)),
        },
        // 中に別の量化があるときも、大小を直さずにそのまま（p の値の条件は、類の文が見る）
        f => f.clone(),
    })
}
