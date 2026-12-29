//! 項の中に番号のある和 $\sum_{j=0}^n\frac{n!}{j!}$・$\sum_{j=1}^n\frac{2^{n-j}}j$ の、和の文字を使わない因子を外へ出す
//! （$n!\sum\frac1{j!}$・$2^n\sum\frac1{2^jj}$）。帰納法（[`super::induction`]）は、項の中に番号の残る和をずらせない

use crate::parser::{BinOp, Expr, Formula};

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

/// 積・商の因子（割る側なら真）
fn factors(e: &Expr, under: bool, out: &mut Vec<(Expr, bool)>) {
    match e {
        Expr::Bin(BinOp::Mul, a, b) => {
            factors(a, under, out);
            factors(b, under, out);
        }
        Expr::Bin(BinOp::Div, a, b) => {
            factors(a, under, out);
            factors(b, !under, out);
        }
        Expr::Neg(a) => {
            out.push((Expr::Num(-1.0), under));
            factors(a, under, out);
        }
        e => out.push((e.clone(), under)),
    }
}

/// 和の形の指数 $n-j+1$ を、項（負なら真）に
fn terms(e: &Expr, minus: bool, out: &mut Vec<(Expr, bool)>) {
    match e {
        Expr::Bin(BinOp::Add, a, b) => {
            terms(a, minus, out);
            terms(b, minus, out);
        }
        Expr::Bin(BinOp::Sub, a, b) => {
            terms(a, minus, out);
            terms(b, !minus, out);
        }
        Expr::Neg(a) => terms(a, !minus, out),
        e => out.push((e.clone(), minus)),
    }
}

/// 因子の積（空なら 1）
fn product(parts: Vec<(Expr, bool)>) -> Expr {
    let side = |under: bool| parts.iter().filter(|p| p.1 == under).map(|p| p.0.clone()).reduce(|a, b| bin(BinOp::Mul, a, b));
    match (side(false), side(true)) {
        (a, None) => a.unwrap_or(Expr::Num(1.0)),
        (a, Some(b)) => bin(BinOp::Div, a.unwrap_or(Expr::Num(1.0)), b),
    }
}

fn sum(x: &Expr, n: &str) -> Option<Expr> {
    let Expr::Binder { op, var, args, body } = x else { return None };
    if op != "sum" || args.len() != 2 || var == n || args[0].uses_var(n) || matches!(&args[1], e if e.infinity_sign().is_some()) {
        return None;
    }
    let mut all = Vec::new();
    factors(body, false, &mut all);
    let (mut outside, mut inside, mut turned) = (Vec::new(), Vec::new(), false);
    for (f, under) in all {
        match (f.uses_var(n), f.uses_var(var)) {
            (true, false) => outside.push((f, under)),
            (own, _) => {
                // 0 でない数のべき 2^{n−j} = 2^n / 2^j
                let Expr::Bin(BinOp::Pow, base, p) = &f else {
                    if own {
                        return None;
                    }
                    inside.push((f, under));
                    continue;
                };
                if !matches!(**base, Expr::Num(v) if v != 0.0) {
                    if own {
                        return None;
                    }
                    inside.push((f, under));
                    continue;
                }
                let mut parts = Vec::new();
                terms(p, false, &mut parts);
                for (t, minus) in parts {
                    turned |= minus;
                    let power = (bin(BinOp::Pow, (**base).clone(), t.clone()), under != minus);
                    match (t.uses_var(n), t.uses_var(var)) {
                        (true, true) => return None,
                        (true, false) => outside.push(power),
                        _ => inside.push(power),
                    }
                }
            }
        }
    }
    (turned || !outside.is_empty()).then(|| bin(BinOp::Mul, product(outside), Expr::Binder { op: op.clone(), var: var.clone(), args: args.clone(), body: Box::new(product(inside)) }))
}

/// 番号 `n` だけの因子を、和の外へ出した文
pub(super) fn pulled(f: &Formula, n: &str) -> Formula {
    f.rewrite_exprs(&|x| sum(x, n))
}

/// 番号の動く二項係数 $\binom{2n}n$ を、階乗の式 $\frac{(2n)!}{n!\,n!}$ に（$n\ge0$ で、いつも $0\le K\le N$ と分かるものだけ）
pub(super) fn factorials(f: &Formula, n: &str) -> Formula {
    use crate::functions::Func;
    let one = |c: i64, d: i64| {
        let num = |k: i64| Expr::Num(k as f64);
        Expr::Call(Func::Gamma, vec![bin(BinOp::Add, bin(BinOp::Mul, num(c), Expr::Var(n.into())), num(d + 1))])
    };
    f.rewrite_exprs(&|x| {
        let Expr::Call(Func::NCr, v) = x else { return None };
        let [a, b] = v.as_slice() else { return None };
        let ((c, d), (p, q)) = (super::induction::linear(a, n)?, super::induction::linear(b, n)?);
        (0 < p && p < c && 0 <= q && q <= d).then(|| bin(BinOp::Div, one(c, d), bin(BinOp::Mul, one(p, q), one(c - p, d - q))))
    })
}
