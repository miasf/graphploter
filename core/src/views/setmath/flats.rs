//! 点と、平面・直線・半空間（1 次の等式を並べた集合・1 次の不等式 1 つ・$\{q+td\mid t\in\mathbb R\}$）の距離。成分の数は決めない。
//!
//! - 等式の並び $n_i\cdot x=c_i$: 法線を直交化して、$d(p,H)^2=\sum_i\frac{(n_i'\cdot p-c_i')^2}{\lVert n_i'\rVert^2}$。食い違う等式なら空集合
//! - 不等式 1 つ $n\cdot x\le c$: 中なら 0、外なら $\frac{n\cdot p-c}{\lVert n\rVert}$
//! - 直線 $q+td$: 足 $q+\frac{(p-q)\cdot d}{d\cdot d}d$ までの長さ

use super::convex::Num;
use super::{dist, shape};
use crate::diff;
use crate::functions::Func;
use crate::logic::Op;
use crate::parser::{Expr, SetE};

/// 1 次式の係数 $(n_1,\ldots,n_k)$ と定数（1 次でなければ None）
fn linear(e: &Expr, vars: &[String]) -> Option<(Vec<Num>, Num)> {
    let mut n = Vec::with_capacity(vars.len());
    for v in vars {
        let d = diff::diff(e, v).ok()?;
        if vars.iter().any(|w| d.uses_var(w)) {
            return None;
        }
        n.push(super::number(&d)?);
    }
    let at = e.substitute(&|v: &str| vars.iter().any(|w| w == v).then_some(Expr::Num(0.0)));
    Some((n, super::number(&at)?))
}

fn inner(a: &[Num], b: &[Num]) -> Num {
    a.iter().zip(b).fold(Num::whole(0), |s, (x, y)| s.add(&x.mul(y)))
}

/// $n\cdot p+c$
fn at(n: &[Num], c: &Num, p: &[Expr]) -> Expr {
    n.iter().zip(p).filter(|(k, _)| !k.is_zero()).fold(c.expr(), |s, (k, x)| diff::add(s, diff::mul(k.expr(), x.clone())))
}

fn root(e: Expr) -> Expr {
    Expr::Call(Func::Sqrt, vec![e])
}

/// 距離の式。この形でなければ None、空集合なら `Some(None)`
pub(super) fn closed(p: &[Expr], s: &SetE) -> Option<Option<Expr>> {
    let SetE::Builder { point, cond } = s else { return None };
    let Some(vars) = crate::bound::distinct_names(point).filter(|v| v.len() == p.len()) else { return line(p, s) };
    let vars: Vec<String> = vars.iter().map(|v| v.to_string()).collect();
    let whole = shape::clauses(cond, &vars)?;
    let [lits] = whole.as_slice() else { return None };
    if let [l] = lits.as_slice() {
        if l.op != Op::Eq {
            // g ≤ 0 の半空間
            let (n, c) = linear(&shape::difference(l)?, &vars)?;
            let size = inner(&n, &n);
            if size.is_zero() {
                return None;
            }
            return Some(Some(Expr::Call(Func::Max, vec![Expr::Num(0.0), diff::div(at(&n, &c, p), size.sqrt().expr())])));
        }
    }
    let mut kept: Vec<(Vec<Num>, Num, Num)> = Vec::new();
    for l in lits {
        if l.op != Op::Eq {
            return None;
        }
        let (mut n, mut c) = linear(&shape::difference(l)?, &vars)?;
        for (m, d, size) in &kept {
            let k = inner(&n, m).div(size);
            n = n.iter().zip(m).map(|(a, b)| a.sub(&k.mul(b))).collect();
            c = c.sub(&k.mul(d));
        }
        let size = inner(&n, &n);
        if size.is_zero() {
            if !c.is_zero() {
                return Some(None);
            }
            continue;
        }
        kept.push((n, c, size));
    }
    Some(Some(match kept.as_slice() {
        [] => Expr::Num(0.0),
        [(n, c, size)] => diff::div(Expr::Call(Func::Abs, vec![at(n, c, p)]), size.sqrt().expr()),
        many => root(many.iter().map(|(n, c, size)| {
            let g = at(n, c, p);
            diff::div(diff::mul(g.clone(), g), size.expr())
        }).reduce(diff::add)?),
    }))
}

/// 直線 $\{q+td\mid t\in\mathbb R\}$
fn line(p: &[Expr], s: &SetE) -> Option<Option<Expr>> {
    let SetE::Builder { point, cond } = s else { return None };
    let parts = crate::logic::components(point);
    if parts.len() != p.len() {
        return None;
    }
    let mut names = Vec::new();
    parts.iter().for_each(|q| q.collect_vars(&mut names));
    let bound = crate::bound::names(point, cond, &crate::expand::is_slider);
    names.retain(|v| bound.contains(v));
    let [t] = names.as_slice() else { return None };
    // t がどの実数でも動く
    let range = shape::segments(&SetE::Builder { point: Expr::Var(t.clone()), cond: cond.clone() })?;
    let [shape::Seg { lo: None, hi: None }] = range.as_slice() else { return None };
    let vars = [t.clone()];
    let sliders = crate::expand::sliders();
    let lines: Vec<(Num, Num)> = parts.iter().map(|q| linear(&crate::expand::expand(q, &sliders).ok()?, &vars).map(|(n, c)| (n[0].clone(), c))).collect::<Option<_>>()?;
    let d: Vec<Num> = lines.iter().map(|l| l.0.clone()).collect();
    let size = inner(&d, &d);
    if size.is_zero() {
        return None;
    }
    let from: Vec<Expr> = p.iter().zip(&lines).map(|(a, l)| diff::sub(a.clone(), l.1.expr())).collect();
    let along = diff::div(at(&d, &Num::whole(0), &from), size.expr());
    Some(Some(dist::length(&from.iter().zip(&d).map(|(w, k)| diff::sub(w.clone(), diff::mul(k.expr(), along.clone()))).collect::<Vec<_>>())))
}
