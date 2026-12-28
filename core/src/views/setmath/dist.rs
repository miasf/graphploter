//! 点と集合の距離 $d(p,A)=\inf_{a\in A}\lVert p-a\rVert$（文書 26 の SN18）。閉じた形の式を作る（点・線分・多角形・円板・円周・半平面・
//! 数直線の区間と、その合併）。1 つの文字で書いた曲線だけは、範囲の上の最小にする。端の開閉は、下限なので関係しない

use std::cmp::Ordering;

use super::convex::{Body, Num, P2};
use super::shape::{self, Seg};
use crate::diff;
use crate::expand::{Expander, Val};
use crate::functions::Func;
use crate::parser::{Expr, Formula, SetE};

const ONLY: &str = "この集合までの距離は、まだ計算できません（点・線分・多角形・円板・円・半平面・区間と、その合併、1 つの文字で書いた曲線、平面・直線・半空間だけ）";

fn call(f: Func, args: Vec<Expr>) -> Expr {
    Expr::Call(f, args)
}

fn num(v: f64) -> Expr {
    Expr::Num(v)
}

fn square(e: &Expr) -> Expr {
    Expr::Bin(crate::parser::BinOp::Pow, Box::new(e.clone()), Box::new(num(2.0)))
}

pub(super) fn length(d: &[Expr]) -> Expr {
    let sum = d.iter().map(square).reduce(diff::add).unwrap_or(num(0.0));
    call(Func::Sqrt, vec![sum])
}

/// 2 つずつ平衡のとれた木にまとめる（たくさんあっても、式の入れ子が深くならない）
pub fn paired(mut v: Vec<Expr>, f: Func) -> Option<Expr> {
    match v.len() {
        0 | 1 => v.pop(),
        n => {
            let right = v.split_off(n / 2);
            Some(call(f, vec![paired(v, f)?, paired(right, f)?]))
        }
    }
}

fn least(v: Vec<Expr>) -> Option<Expr> {
    paired(v, Func::Min)
}

fn positive(e: Expr) -> Expr {
    call(Func::Max, vec![num(0.0), e])
}

/// 区間の外へ出た長さ max(0, lo − x, x − hi)
fn beyond(x: &Expr, lo: Option<&Num>, hi: Option<&Num>) -> Expr {
    let below = lo.map(|v| diff::sub(v.expr(), x.clone()));
    let above = hi.map(|v| diff::sub(x.clone(), v.expr()));
    match (below, above) {
        (None, None) => num(0.0),
        (Some(a), None) | (None, Some(a)) => positive(a),
        (Some(a), Some(b)) => positive(call(Func::Max, vec![a, b])),
    }
}

fn to_seg(x: &Expr, s: &Seg) -> Expr {
    match s.as_point() {
        Some(p) => call(Func::Abs, vec![diff::sub(x.clone(), p.expr())]),
        None => beyond(x, s.lo.as_ref().map(|e| &e.0), s.hi.as_ref().map(|e| &e.0)),
    }
}

/// 線分 ab まで: 直線の上へ下ろした足を、線分の中に収める
fn to_segment(p: &[Expr; 2], a: &P2, b: &P2) -> Expr {
    let d = super::convex::minus(b, a);
    let size = d[0].mul(&d[0]).add(&d[1].mul(&d[1]));
    let from = [diff::sub(p[0].clone(), a[0].expr()), diff::sub(p[1].clone(), a[1].expr())];
    let along = diff::add(diff::mul(d[0].div(&size).expr(), from[0].clone()), diff::mul(d[1].div(&size).expr(), from[1].clone()));
    let t = call(Func::Min, vec![num(1.0), positive(along)]);
    length(&[0, 1].map(|k| diff::sub(from[k].clone(), diff::mul(d[k].expr(), t.clone()))))
}

/// 多角形の辺までの最小
pub fn to_edges(p: &[Expr; 2], b: &Body) -> Expr {
    let n = b.v.len();
    least((0..n).map(|k| to_segment(p, &b.v[k], &b.v[(k + 1) % n])).collect()).unwrap_or(num(0.0))
}

pub fn to_body(p: &[Expr; 2], b: &Body) -> Expr {
    let core = match b.v.as_slice() {
        [a] => length(&[0, 1].map(|k| diff::sub(p[k].clone(), a[k].expr()))),
        [a, c] => to_segment(p, a, c),
        _ => match b.axis_box() {
            Some((lo, hi)) => length(&[0, 1].map(|k| beyond(&p[k], Some(&lo[k]), Some(&hi[k])))),
            None => {
                // 中（どの辺の内側でもある）なら 0、外なら辺までの最小
                let n = b.v.len();
                let edges = to_edges(p, b);
                let mut args = vec![num(n as f64), num(0.0)];
                args.extend(b.halves().iter().map(|h| diff::sub(h.c.expr(), diff::add(diff::mul(h.n[0].expr(), p[0].clone()), diff::mul(h.n[1].expr(), p[1].clone())))));
                args.extend([num(0.0), num(0.0), num(0.0), edges]);
                call(Func::Piece, args)
            }
        },
    };
    if b.r.is_zero() { core } else { positive(diff::sub(core, b.r.expr())) }
}

/// 閉じた形の式。読めなければ None、空なら `Some(None)`
pub(super) fn closed(p: &[Expr], s: &SetE) -> Option<Option<Expr>> {
    match (p, s) {
        (_, SetE::Named(n)) => return closed(p, &crate::expand::set_def(n)?),
        ([x], SetE::Numbers('ℤ')) => return Some(Some(call(Func::Abs, vec![diff::sub(x.clone(), call(Func::Round, vec![x.clone()]))]))),
        ([x], _) => return shape::segments(s).map(|v| least(v.iter().map(|s| to_seg(x, s)).collect())),
        _ => {}
    }
    if let ([x, y], Some(v)) = (p, shape::bodies(s)) {
        let at = [x.clone(), y.clone()];
        return Some(least(v.iter().map(|b| to_body(&at, b)).collect()));
    }
    if let Some(points) = shape::points(s) {
        return Some(least(points.iter().map(|q| length(&p.iter().zip(q).map(|(a, b)| diff::sub(a.clone(), b.expr())).collect::<Vec<_>>())).collect()));
    }
    if let SetE::Union(a, b) = s {
        return Some(match (closed(p, a)?, closed(p, b)?) {
            (Some(a), Some(b)) => Some(call(Func::Min, vec![a, b])),
            (a, b) => a.or(b),
        });
    }
    let SetE::Builder { point, cond } = s else { return None };
    match (p, crate::bound::distinct_names(point)) {
        ([x, y], Some(v)) if v.len() == 2 => {
            if let Formula::In(q, s) = &**cond {
                if q == point {
                    return closed(p, s);
                }
            }
            // 円周・直線・半平面
            let (g, equal) = shape::single(cond, [v[0], v[1]])?;
            if let Some((c, r2)) = shape::circle(&g).filter(|_| equal) {
                let from = length(&[diff::sub(x.clone(), c[0].expr()), diff::sub(y.clone(), c[1].expr())]);
                return match r2.sign_at(1.0) {
                    Ordering::Less => Some(None),
                    _ => Some(Some(call(Func::Abs, vec![diff::sub(from, r2.sqrt().expr())]))),
                };
            }
            let size = g[1].mul(&g[1]).add(&g[2].mul(&g[2]));
            if !g[3..].iter().all(Num::is_zero) || size.is_zero() {
                return None;
            }
            let len = size.sqrt();
            let side = diff::add(diff::add(diff::mul(g[1].div(&len).expr(), x.clone()), diff::mul(g[2].div(&len).expr(), y.clone())), g[0].div(&len).expr());
            Some(Some(if equal { call(Func::Abs, vec![side]) } else { positive(side) }))
        }
        _ => None,
    }
}

/// 1 つの文字で書いた曲線 {(f(t), g(t)) ∣ t ∈ 区間}: 範囲の上の最小
fn along(x: &mut Expander, p: &[Expr], s: &SetE) -> Result<Option<Expr>, String> {
    let mut s = s.clone();
    while let SetE::Named(n) = &s {
        let Some(inner) = crate::expand::set_def(n) else { return Ok(None) };
        s = inner;
    }
    if let SetE::Union(a, b) = &s {
        let each = |x: &mut Expander, s: &SetE| match closed(p, s) {
            Some(e) => Ok(e),
            None => along(x, p, s),
        };
        return Ok(match (each(x, a)?, each(x, b)?) {
            (Some(a), Some(b)) => Some(call(Func::Min, vec![a, b])),
            _ => None,
        });
    }
    let SetE::Builder { point, cond } = &s else { return Ok(None) };
    let qs = crate::logic::components(point);
    let mut vars = Vec::new();
    qs.iter().for_each(|q| q.collect_vars(&mut vars));
    let bound = crate::bound::names(point, cond, &crate::expand::is_slider);
    vars.retain(|v| bound.contains(v));
    let [t] = vars.as_slice() else { return Ok(None) };
    let on = shape::segments(&SetE::Builder { point: Expr::Var(t.clone()), cond: cond.clone() });
    let Some([Seg { lo: Some((lo, _)), hi: Some((hi, _)) }]) = on.as_deref() else { return Ok(None) };
    // 点の式と同じ名前にならないように
    let own = "setdistance".to_string();
    let body = length(&p.iter().zip(&qs).map(|(a, q)| diff::sub(a.clone(), q.substitute(&|v: &str| (v == t).then(|| Expr::Var(own.clone()))))).collect::<Vec<_>>());
    let least = Expr::Binder { op: "min".into(), var: own, args: vec![lo.expr(), hi.expr()], body: Box::new(body) };
    x.scalar(&least).map(Some)
}

/// $\min_{t\in[lo,hi]}\sqrt{at^2+bt+c}$（$a>0$ は数）: 頂点 $-\frac b{2a}$ を範囲に収めた所の値。ほかの形は None
pub fn clamped(g: &Expr, var: &str, lo: &Expr, hi: &Expr) -> Option<Expr> {
    let Expr::Call(Func::Sqrt, args) = g else { return None };
    let q = args.first()?;
    let first = diff::diff(q, var).ok()?;
    let second = diff::diff(&first, var).ok()?;
    if second.uses_var(var) {
        return None;
    }
    let (a, lo, hi) = (super::number(&second)?, super::number(lo)?, super::number(hi)?);
    if !(a.v > 0.0) || lo.cmp(&hi) == Ordering::Greater {
        return None;
    }
    let slope = first.substitute(&|v: &str| (v == var).then(|| num(0.0)));
    let vertex = diff::neg(Expr::Bin(crate::parser::BinOp::Div, Box::new(slope), Box::new(a.expr())));
    let t = call(Func::Min, vec![hi.expr(), call(Func::Max, vec![lo.expr(), vertex])]);
    Some(g.substitute(&|v: &str| (v == var).then(|| t.clone())))
}

/// `@setdist(p,⟪A⟫)` の値
pub fn value(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let [p, Expr::Var(name)] = args else { return Err("距離は d(点, 集合) の形で書いてください".into()) };
    if matches!(p, Expr::Var(n) if super::content(n).is_some()) {
        return super::extent::gap_value(p, &args[1]);
    }
    let set = crate::expand::set_def(name).ok_or_else(|| super::reason(name).unwrap_or_default())?;
    let at = match x.val(p)? {
        Val::S(Expr::Tuple(v)) => v,
        Val::S(e) => vec![e],
        Val::Fn { .. } => return Err("距離は d(点, 集合) の形で書いてください".into()),
    };
    let k = super::dims(&set)?;
    let empty = "空集合までの距離はありません";
    if k == 0 {
        return Err(empty.into());
    }
    if k != at.len() {
        return Err(format!("距離の点の成分の数（{}）が、集合の点の成分の数（{k}）と違います", at.len()));
    }
    match closed(&at, &set) {
        Some(Some(e)) => Ok(Val::S(e)),
        Some(None) => Err(empty.into()),
        None => {
            let mut open = set.clone();
            while let SetE::Named(n) = &open {
                let Some(inner) = crate::expand::set_def(n) else { break };
                open = inner;
            }
            match super::flats::closed(&at, &open) {
                Some(Some(e)) => Ok(Val::S(e)),
                Some(None) => Err(empty.into()),
                None => along(x, &at, &set)?.map(Val::S).ok_or_else(|| ONLY.into()),
            }
        }
    }
}
