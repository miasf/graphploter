//! 集合が凸だという文を、定義のまま: $\forall p,q\in C,\ \forall t\in[0,1],\ (1-t)p+tq\in C$。
//!
//! 5 つ以上の数を動く文なので、量化を 1 つずつ消す道では仕事が多すぎる。$C$ が条件 $g\le h$・$g<h$・1 次の等式の「かつ」なら、
//! 境の差 $g-h$ が凸関数のとき $C$ は凸。連続な関数は、真ん中の値が両端の平均を超えなければ凸なので、
//! $\forall p,q\ (g-h)\left(\frac{p+q}2\right)\le\frac{(g-h)(p)+(g-h)(q)}2$ を [`super::decide`] に問う。
//! これは十分条件なので、示せなければ答えない（凸でない集合の反例は、点を入れて調べる道が見つける）。

use super::{Answer, Params};
use crate::parser::{BinOp, Chain, Expr, Formula, Rel, SetE};

/// 文が「C は凸」の定義で、C の条件から凸と示せれば真
pub(super) fn decide(f: &Formula, params: &Params) -> Option<bool> {
    let (mut points, mut weight, mut at) = (Vec::new(), None, f);
    while let Formula::Quant { exists: false, var, range: Some(range), body } = at {
        match &**range {
            SetE::Interval { lo: Expr::Num(a), hi: Expr::Num(b), .. } if *a == 0.0 && *b == 1.0 && weight.is_none() => weight = Some(var),
            set => points.push((var, set)),
        }
        at = body;
    }
    let (weight, [(p, a), (q, b)], Formula::In(value, c)) = (weight?, points.as_slice(), at) else { return None };
    if a != b || *a != c || between(value, p, q, weight, params).is_none() {
        return None;
    }
    let lookup = crate::expand::set_def;
    let dim = crate::logic::arity(c, &lookup).ok().filter(|k| (1..=3).contains(k))?;
    let names = |tag: &str| (1..=dim).map(|k| Expr::Var(format!("{tag}{k}"))).collect::<Vec<_>>();
    let (x, y) = (names("cvxp"), names("cvxq"));
    let middle: Vec<Expr> = x.iter().zip(&y).map(|(a, b)| half(a.clone(), b.clone())).collect();
    let member = |v: &[Expr]| {
        let mut out = Vec::new();
        parts(&crate::logic::member(&crate::logic::tuple_of(v.to_vec()), c, &lookup).ok()?, &mut out)?;
        Some(out)
    };
    let (at_x, at_y, at_middle) = (member(&x)?, member(&y)?, member(&middle)?);
    let free: Vec<&Expr> = x.iter().chain(&y).collect();
    let convex = at_x.iter().zip(&at_y).zip(&at_middle).all(|((a, b), m)| {
        let rel = if a.1 { Rel::Eq } else { Rel::Le };
        let body = Formula::Chain(Chain { exprs: vec![m.0.clone(), half(a.0.clone(), b.0.clone())], rels: vec![rel], pos: vec![0, 0] });
        let all = free.iter().fold(body, |body, v| match v {
            Expr::Var(n) => Formula::Quant { exists: false, var: n.clone(), range: Some(Box::new(SetE::Numbers('ℝ'))), body: Box::new(body) },
            _ => body,
        });
        matches!(super::decide(&all, params), Some((Answer::Known(true, _), _)))
    });
    (convex && !at_x.is_empty()).then_some(true)
}

fn op(o: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(o, Box::new(a), Box::new(b))
}

/// $(a+b)/2$
fn half(a: Expr, b: Expr) -> Expr {
    op(BinOp::Div, op(BinOp::Add, a, b), Expr::Num(2.0))
}

/// 値が $(1-t)p+tq$（`true`）か $tp+(1-t)q$（`false`）か（数を入れて比べる。p・q・t の 1 次どうしの積なので、点を 8 つ入れれば決まる）
pub(super) fn between(e: &Expr, p: &str, q: &str, t: &str, params: &Params) -> Option<bool> {
    let value = |a: f64, b: f64, w: f64| {
        let put = e.substitute(&|n: &str| match n {
            n if n == p => Some(Expr::Num(a)),
            n if n == q => Some(Expr::Num(b)),
            n if n == t => Some(Expr::Num(w)),
            _ => None,
        });
        crate::expand::expand(&put, params).ok().and_then(|e| crate::logic::end_value(&e, params))
    };
    let tries = [(3.0, 5.0, 0.25), (-2.0, 7.0, 0.5), (1.0, 0.0, 0.75), (0.0, 1.0, 0.125), (4.0, 4.0, 0.3), (1.0, 0.0, 0.0), (0.0, 1.0, 1.0), (-6.0, 11.0, 0.625)];
    let same = |first: bool| {
        tries.iter().all(|&(a, b, w)| {
            let want = if first { (1.0 - w) * a + w * b } else { w * a + (1.0 - w) * b };
            value(a, b, w).is_some_and(|v| (v - want).abs() < 1e-12)
        })
    };
    [true, false].into_iter().find(|first| same(*first))
}

/// 条件を「差 ≤ 0（か = 0）」の並びに。「かつ」と大小・等式だけのとき（印は等式か）
fn parts(f: &Formula, out: &mut Vec<(Expr, bool)>) -> Option<()> {
    match f {
        Formula::True => Some(()),
        Formula::And(v) => v.iter().try_for_each(|g| parts(g, out)),
        Formula::Set(_) | Formula::In(..) => None,
        Formula::Chain(c) => {
            for (k, rel) in c.rels.iter().enumerate() {
                let (l, r) = (c.exprs[k].clone(), c.exprs[k + 1].clone());
                let (small, large) = match rel {
                    Rel::Lt | Rel::Le | Rel::Eq => (l, r),
                    Rel::Gt | Rel::Ge => (r, l),
                };
                out.push((op(BinOp::Sub, small, large), *rel == Rel::Eq));
            }
            Some(())
        }
        _ => None,
    }
}
