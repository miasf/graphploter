//! 係数に文字のある 1 次の不定方程式 $\forall a,b\in\mathbb Z\ \exists x,y\in\mathbb Z\ ax+by=\gcd(a,b)$（ベズーの等式）。
//!
//! $\exists x,y\in\mathbb Z\ Ax+By=C\iff\gcd(A,B)\mid C$（$A=B=0$ なら $C=0$）で、x・y の無い文に。係数が数だけの文は
//! [`super::presburger`] が決める

use crate::eval::Params;
use crate::functions::Func;
use crate::parser::{BinOp, Chain, Expr, Formula, Rel, SetE};

pub(super) const WHY: &str = "ax + by = c が整数で解けるのは、gcd(a, b) が c を割り切るとき、で確かめました";

fn integer_range(r: Option<&SetE>) -> bool {
    match r {
        Some(SetE::Numbers('ℤ' | 'ℕ')) => true,
        Some(SetE::Inter(a, b)) => matches!(**a, SetE::Numbers('ℤ')) || matches!(**b, SetE::Numbers('ℤ')),
        _ => false,
    }
}

/// 整数の文字 `letters` の、いつも整数の式か
fn integral(e: &Expr, letters: &[&str]) -> bool {
    match e {
        Expr::Num(v) => v.fract() == 0.0,
        Expr::Var(v) => letters.contains(&v.as_str()),
        Expr::Neg(a) => integral(a, letters),
        Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => integral(a, letters) && integral(b, letters),
        Expr::Bin(BinOp::Pow, a, k) => integral(a, letters) && matches!(**k, Expr::Num(k) if k.fract() == 0.0 && k >= 0.0),
        Expr::Call(Func::Gcd | Func::Lcm, args) => args.iter().all(|a| integral(a, letters)),
        _ => false,
    }
}

/// `e = A x + B y + C` の A・B・C
fn parts(e: &Expr, x: &str, y: &str) -> Option<[Expr; 3]> {
    use crate::diff::{add, mul, neg, sub};
    let num = Expr::Num;
    if !e.uses_var(x) && !e.uses_var(y) {
        return Some([num(0.0), num(0.0), e.clone()]);
    }
    match e {
        Expr::Var(v) => Some([num(f64::from(u8::from(v == x))), num(f64::from(u8::from(v == y))), num(0.0)]),
        Expr::Neg(a) => parts(a, x, y).map(|p| p.map(neg)),
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            let [a1, b1, c1] = parts(a, x, y)?;
            let [a2, b2, c2] = parts(b, x, y)?;
            let join = |p, q| if *op == BinOp::Add { add(p, q) } else { sub(p, q) };
            Some([join(a1, a2), join(b1, b2), join(c1, c2)])
        }
        Expr::Bin(BinOp::Mul, a, b) => {
            let (free, moving) = if !a.uses_var(x) && !a.uses_var(y) { (a, b) } else { (b, a) };
            if free.uses_var(x) || free.uses_var(y) {
                return None;
            }
            Some(parts(moving, x, y)?.map(|p| mul((**free).clone(), p)))
        }
        _ => None,
    }
}

fn equal(a: Expr, b: Expr) -> Formula {
    Formula::Chain(Chain { exprs: vec![a, b], rels: vec![Rel::Eq], pos: vec![0; 2] })
}

/// 符号を外した式（$\gcd(m,-n)=\gcd(m,n)$）
fn bare(e: &Expr) -> &Expr {
    match e {
        Expr::Neg(a) => bare(a),
        Expr::Bin(BinOp::Mul, m, a) if matches!(**m, Expr::Num(v) if v == -1.0) => bare(a),
        e => e,
    }
}

/// どの項にも a か b があるので、$\gcd(a,b)$ で割り切れる式
fn covered(e: &Expr, a: &Expr, b: &Expr) -> bool {
    let go = |e: &Expr| covered(e, a, b);
    if matches!(e, Expr::Num(0.0)) || e == bare(a) || e == bare(b) {
        return true;
    }
    match e {
        Expr::Neg(p) => go(p),
        Expr::Bin(BinOp::Add | BinOp::Sub, p, q) => go(p) && go(q),
        Expr::Bin(BinOp::Mul, p, q) => go(p) || go(q),
        Expr::Bin(BinOp::Pow, p, k) => matches!(**k, Expr::Num(k) if k >= 1.0) && go(p),
        Expr::Call(Func::Gcd, args) => args.iter().all(go),
        _ => false,
    }
}

/// 仮定 $\gcd(a,b)=d$（d は 0 でない数）の a・b・d
fn known(f: &Formula, out: &mut Vec<(Expr, Expr, f64)>) {
    match f {
        Formula::And(v) => v.iter().for_each(|f| known(f, out)),
        Formula::Chain(c) => {
            if let ([l, r], [Rel::Eq]) = (c.exprs.as_slice(), c.rels.as_slice()) {
                for (g, d) in [(l, r), (r, l)] {
                    if let (Expr::Call(Func::Gcd, args), Expr::Num(d)) = (g, d) {
                        if let ([a, b], true) = (args.as_slice(), *d != 0.0) {
                            out.push((a.clone(), b.clone(), *d));
                        }
                    }
                }
            }
        }
        _ => {}
    }
}

fn solvable(f: &Formula, letters: &[&str], given: &[(Expr, Expr, f64)]) -> Option<Formula> {
    let Formula::Quant { exists: true, var: x, range: r1, body } = f else { return None };
    let Formula::Quant { exists: true, var: y, range: r2, body } = &**body else { return None };
    let (Some(SetE::Numbers('ℤ')), Some(SetE::Numbers('ℤ'))) = (r1.as_deref(), r2.as_deref()) else { return None };
    let Formula::Chain(c) = &**body else { return None };
    let ([l, r], [Rel::Eq]) = (c.exprs.as_slice(), c.rels.as_slice()) else { return None };
    let [a, b, d] = parts(l, x, y)?;
    let [a2, b2, d2] = parts(r, x, y)?;
    let (a, b, c) = (crate::diff::sub(a, a2), crate::diff::sub(b, b2), crate::diff::sub(d2, d));
    // 係数が数だけなら、今までの道
    let lettered = |e: &Expr| letters.iter().any(|v| e.uses_var(v));
    if !(lettered(&a) || lettered(&b)) || ![&a, &b, &c].iter().all(|e| integral(e, letters)) {
        return None;
    }
    let zero = || Expr::Num(0.0);
    if covered(&c, &a, &b) {
        return Some(equal(zero(), zero()));
    }
    let pair = |p: &Expr, q: &Expr| (bare(p) == bare(&a) && bare(q) == bare(&b)) || (bare(p) == bare(&b) && bare(q) == bare(&a));
    if let Some((_, _, d)) = given.iter().find(|g| pair(&g.0, &g.1)) {
        return Some(equal(Expr::Call(Func::Mod, vec![c, Expr::Num(*d)]), zero()));
    }
    let none = Formula::And(vec![equal(a.clone(), zero()), equal(b.clone(), zero())]);
    let divides = equal(Expr::Call(Func::Mod, vec![c.clone(), Expr::Call(Func::Gcd, vec![a, b])]), zero());
    Some(Formula::Or(vec![Formula::And(vec![none.clone(), equal(c, zero())]), Formula::And(vec![Formula::Not(Box::new(none)), divides])]))
}

pub(super) fn opened(f: &Formula, _: &Params) -> Option<Formula> {
    fn walk<'a>(f: &'a Formula, letters: &mut Vec<&'a str>, given: &mut Vec<(Expr, Expr, f64)>) -> Option<Formula> {
        if let Some(g) = solvable(f, letters, given) {
            return Some(g);
        }
        match f {
            Formula::Quant { exists, var, range, body } => {
                if integer_range(range.as_deref()) {
                    letters.push(var);
                }
                let inner = walk(body, letters, given)?;
                Some(Formula::Quant { exists: *exists, var: var.clone(), range: range.clone(), body: Box::new(inner) })
            }
            Formula::Implies(a, b) => {
                known(a, given);
                Some(Formula::Implies(a.clone(), Box::new(walk(b, letters, given)?)))
            }
            // gcd(a, b) = 1 ⇔ ∃x, y ax + by = 1
            Formula::Iff(a, b) => match (walk(a, letters, given), walk(b, letters, given)) {
                (None, None) => None,
                (p, q) => Some(Formula::Iff(Box::new(p.unwrap_or_else(|| (**a).clone())), Box::new(q.unwrap_or_else(|| (**b).clone())))),
            },
            _ => None,
        }
    }
    walk(f, &mut Vec::new(), &mut Vec::new())
}
