//! 「k 倍」を ∃ で書いた条件 $\exists k\in\mathbb Z\ x-y=3k$ を、余りの条件 $x-y\equiv0\pmod3$ に直して調べる。
//!
//! $c\,k=r$（$c$ は 0 でない整数、$r$ は $k$ を含まない）となる整数 $k$ があることは、$r$ がどの実数でも $r\bmod|c|=0$ と同じなので、
//! 真偽は変わらない。関係 $R=\{(x,y)\in\mathbb Z^2\mid\exists k\in\mathbb Z\ x-y=3k\}$ の対称律・推移律は、これで
//! 余りの文になる。所属 $(x,y)\in R$ は、条件に開いてから見る。ほかの道が決められなかった文にだけ使う

use super::{Answer, Params};
use crate::functions::Func;
use crate::parser::{BinOp, Chain, Expr, Formula, Rel, SetE};

/// 文字どうしの整除の性質として、式の計算だけで真と示せるか（反例を探す前に見る）
pub(super) fn shown(f: &Formula, params: &Params) -> bool {
    let mut at = f;
    while let Formula::Quant { exists: false, range: Some(range), body, .. } = at {
        if !matches!(**range, SetE::Numbers('ℤ' | 'ℕ')) && lattice(range).is_none() {
            return false;
        }
        at = body;
    }
    !std::ptr::eq(at, f) && super::divisors::decide(&opened(f, &std::cell::Cell::new(false)), params)
}

/// 直した文の答え（直す所が無いか、直しても決まらなければ None）
pub(super) fn decide(f: &Formula, params: &Params) -> Option<Answer> {
    let changed = std::cell::Cell::new(false);
    let g = opened(f, &changed);
    if !changed.get() {
        return None;
    }
    Some(super::remembered(&g, params)?.answer).filter(|a| matches!(a, Answer::Known(..)))
}

fn opened(f: &Formula, changed: &std::cell::Cell<bool>) -> Formula {
    let go = |f: &Formula| opened(f, changed);
    let two = |a: &Formula, b: &Formula| (Box::new(go(a)), Box::new(go(b)));
    match f {
        Formula::Not(a) => Formula::Not(Box::new(go(a))),
        Formula::And(v) => Formula::And(v.iter().map(go).collect()),
        Formula::Or(v) => Formula::Or(v.iter().map(go).collect()),
        Formula::Implies(a, b) => {
            let (a, b) = two(a, b);
            Formula::Implies(a, b)
        }
        Formula::Iff(a, b) => {
            let (a, b) = two(a, b);
            Formula::Iff(a, b)
        }
        // 3ℤ の元（$x/3\in\mathbb Z$ の形で持つ）も、余りの条件で
        Formula::In(p, s) if *s == SetE::Numbers('ℤ') && whole(p).is_some() => {
            changed.set(true);
            whole(p).unwrap_or_else(|| f.clone())
        }
        // 所属の条件の中にも「k 倍」があれば、開いた形で
        Formula::In(p, s) => {
            let inside = std::cell::Cell::new(false);
            let Ok(cond) = crate::logic::member(p, s, &crate::expand::set_def) else { return f.clone() };
            if matches!(&cond, Formula::In(q, t) if *t != SetE::Numbers('ℤ') || whole(q).is_none()) {
                return f.clone();
            }
            let cond = opened(&cond, &inside);
            // 自分で決めた関係 $a\sim b$ は、条件に開くだけでもよい
            if !inside.get() && !matches!(p, Expr::Tuple(_)) {
                return f.clone();
            }
            changed.set(true);
            cond
        }
        Formula::Quant { exists: true, var, range: Some(range), body } if **range == SetE::Numbers('ℤ') => match multiple(var, body) {
            Some(g) => {
                changed.set(true);
                g
            }
            None => Formula::Quant { exists: true, var: var.clone(), range: Some(range.clone()), body: Box::new(go(body)) },
        },
        // x ∈ 2ℤ+1 を動く文は、x を 2x+1 に替えて ℤ を動く文に
        Formula::Quant { exists, var, range: Some(range), body } if lattice(range).is_some() => {
            let Some((c, r)) = lattice(range) else { return f.clone() };
            changed.set(true);
            let x = Expr::Bin(BinOp::Mul, Box::new(Expr::Num(c)), Box::new(Expr::Var(var.clone())));
            let x = if r == Expr::Num(0.0) { x } else { Expr::Bin(BinOp::Add, Box::new(x), Box::new(r)) };
            let body = crate::logic::substitute(body, &|n: &str| (n == var).then(|| x.clone()));
            Formula::Quant { exists: *exists, var: var.clone(), range: Some(Box::new(SetE::Numbers('ℤ'))), body: Box::new(go(&body)) }
        }
        Formula::Quant { exists, var, range, body } => Formula::Quant { exists: *exists, var: var.clone(), range: range.clone(), body: Box::new(go(body)) },
        f => f.clone(),
    }
}

/// $c\mathbb Z+r$（$k$ で書いた $(k-r)/c\in\mathbb Z$。$c$・$r$ は整数）の $c$ と $r$
fn lattice(s: &SetE) -> Option<(f64, Expr)> {
    let SetE::Builder { point: Expr::Var(k), cond } = s else { return None };
    let Formula::In(Expr::Bin(BinOp::Div, x, c), t) = &**cond else { return None };
    let Expr::Bin(BinOp::Sub, x, r) = &**x else { return None };
    let integer = |e: &Expr| crate::views::setmath::number(e).map(|n| n.v).filter(|v| v.fract() == 0.0 && v.abs() < 1e9);
    let (c, _) = (integer(c).filter(|c| *c != 0.0)?, integer(r)?);
    (*t == SetE::Numbers('ℤ') && matches!(&**x, Expr::Var(v) if v == k)).then(|| (c, (**r).clone()))
}

/// $x/c\in\mathbb Z$（$c$ は 0 でない整数）を $x\bmod|c|=0$ に
fn whole(e: &Expr) -> Option<Formula> {
    let Expr::Bin(BinOp::Div, x, c) = e else { return None };
    let c = crate::views::setmath::number(c).map(|n| n.v.abs()).filter(|c| c.fract() == 0.0 && *c >= 1.0 && *c < 1e9)?;
    Some(residue((**x).clone(), c))
}

fn residue(x: Expr, c: f64) -> Formula {
    let x = match x {
        Expr::Bin(BinOp::Sub, a, z) if *z == Expr::Num(0.0) => *a,
        x => x,
    };
    Formula::Chain(Chain { exprs: vec![Expr::Call(Func::Mod, vec![x, Expr::Num(c)]), Expr::Num(0.0)], rels: vec![Rel::Eq], pos: vec![0, 0] })
}

/// $\exists k\in\mathbb Z\ (a=b)$ の $a-b=c\,k+r$ から、$r\bmod|c|=0$
fn multiple(k: &str, body: &Formula) -> Option<Formula> {
    let Formula::Chain(Chain { exprs, rels, .. }) = body else { return None };
    let ([a, b], [Rel::Eq]) = (exprs.as_slice(), rels.as_slice()) else { return None };
    let coefs = crate::expand::polynomial_coefficients(&crate::diff::sub(a.clone(), b.clone()), k)?;
    let [rest, c] = coefs.as_slice() else { return None };
    let c = crate::views::setmath::number(c).map(|n| n.v.abs()).filter(|c| c.fract() == 0.0 && *c >= 1.0 && *c < 1e9)?;
    Some(residue(rest.clone(), c))
}
