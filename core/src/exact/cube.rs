//! 有限集合の直積のすべての点の上の和 $\sum_{x\in\{0,1\}^n}f(x)$（点が多くて並べられないとき）。
//!
//! 点を並べずに、成分の文字を 1 つずつ消す: $\sum_{x_1\in S_1}\cdots\sum_{x_n\in S_n}f=\sum_{x_2}\cdots\sum_{x_n}\bigl(\sum_{v\in S_1}f(v,x_2,\dots,x_n)\bigr)$。
//! 消すたびに展開して同じ項をまとめるので、$\sum_ix_i$・$(\sum_ix_i)^2$・$\prod_i(1+x_i)$ のような式なら、
//! 手間は点の個数 $2^n$ でなく、途中の項の数で決まる。まとまらない式は、仕事の量の上限で時間切れにする。

use super::convert::Converter;
use super::diff::subst_checked;
use super::integrate::has;
use super::term::{add, mul, Term};
use super::Stop;
use crate::eval::Params;
use crate::parser::{Expr, Formula, SetE};

/// 条件が、番号ごとの有限集合の要素であることだけなら、番号ごとの集合の要素（同じ数は 1 つに）
pub(crate) fn sides(names: &[String], cond: &Formula) -> Option<Vec<Vec<Expr>>> {
    fn items(s: &SetE, depth: usize) -> Option<Vec<Expr>> {
        match s {
            SetE::Finite(v) => {
                let mut out: Vec<Expr> = Vec::new();
                for e in v {
                    // 値の同じ要素が残ると 2 度数えるので、整数だけを受ける
                    let e = match e {
                        Expr::Neg(a) => if let Expr::Num(v) = **a { Expr::Num(-v + 0.0) } else { return None },
                        e => e.clone(),
                    };
                    if !matches!(e, Expr::Num(v) if v.fract() == 0.0 && v.abs() < 1e15) {
                        return None;
                    }
                    if !out.contains(&e) {
                        out.push(e);
                    }
                }
                Some(out)
            }
            SetE::Named(n) if depth < 32 => {
                let set = crate::expand::set_def(n)?;
                crate::expand::note_used(n);
                items(&set, depth + 1)
            }
            _ => None,
        }
    }
    fn put(p: &Expr, s: &SetE, names: &[String], out: &mut [Option<Vec<Expr>>], depth: usize) -> Option<()> {
        match (p, s) {
            (Expr::Var(v), s) => {
                let at = &mut out[names.iter().position(|n| n == v)?];
                if at.is_some() {
                    return None;
                }
                *at = Some(items(s, 0)?);
                Some(())
            }
            (Expr::Tuple(p), SetE::Product(s)) if p.len() == s.len() => p.iter().zip(s).try_for_each(|(p, s)| put(p, s, names, out, depth)),
            (p, SetE::Named(n)) if depth < 32 => put(p, &crate::expand::set_def(n)?, names, out, depth + 1),
            _ => None,
        }
    }
    let mut parts = Vec::new();
    crate::relation::conjuncts(cond, &mut parts);
    let mut out = vec![None; names.len()];
    for f in &parts {
        let Formula::In(p, s) = f else { return None };
        put(p, s, names, &mut out, 0)?;
    }
    out.into_iter().collect()
}

/// 点の総数
fn points(sides: &[Vec<Expr>]) -> f64 {
    sides.iter().map(|s| s.len() as f64).product()
}

/// 点が `most` 個までなら、すべての点（はじめの番号がいちばんゆっくり変わる）
pub(crate) fn listed(names: &[String], cond: &Formula, most: usize) -> Option<Vec<Vec<f64>>> {
    let sides = sides(names, cond).filter(|s| points(s) <= most as f64)?;
    let mut out: Vec<Vec<f64>> = vec![Vec::with_capacity(names.len())];
    for side in &sides {
        let values: Vec<f64> = side.iter().filter_map(|e| if let Expr::Num(v) = e { Some(*v) } else { None }).collect();
        out = out.iter().flat_map(|p| values.iter().map(move |v| p.iter().copied().chain([*v]).collect())).collect();
    }
    Some(out)
}

/// 直積の上の和。和でないもの・直積でない条件は None
pub(crate) fn total(c: &mut Converter, sum: bool, vars: &Expr, cond: &Formula, body: &Expr) -> Option<Result<Term, Stop>> {
    let names: Vec<String> = match vars {
        Expr::Var(v) => vec![v.clone()],
        Expr::Tuple(v) => v.iter().map(|e| if let Expr::Var(v) = e { Some(v.clone()) } else { None }).collect::<Option<_>>()?,
        _ => return None,
    };
    let sides = sides(&names, cond).filter(|_| sum)?;
    Some(eliminated(c, &names, &sides, body))
}

fn eliminated(c: &mut Converter, names: &[String], sides: &[Vec<Expr>], body: &Expr) -> Result<Term, Stop> {
    let mut t = c.term_with(names.iter().map(|n| (n.clone(), Term::Sym(n.clone()))).collect(), body)?;
    if matches!(t, Term::Tuple(_) | Term::List(_) | Term::Matrix(..)) {
        return Err(Stop::NotFound("値が数でない項の、点の多い和は、まだ計算できません".into()));
    }
    for (n, side) in names.iter().zip(sides) {
        let values = side.iter().map(|v| c.term(v)).collect::<Result<Vec<_>, _>>()?;
        t = summed(&t, n, &values)?;
        if t.has_division_by_zero() {
            return Err(Stop::NotFound("0 で割る項があります".into()));
        }
    }
    Ok(t)
}

/// $\sum_{x\in S}t$: 和は項ごとに、積は $x$ の無い因子を外に出して足す（$\prod_i(1+x_i)$ を展開しない）
fn summed(t: &Term, x: &str, values: &[Term]) -> Result<Term, Stop> {
    if super::exhausted() {
        return Err(Stop::TimeUp);
    }
    if !has(t, x) {
        return Ok(mul(vec![Term::int(values.len() as i64), t.clone()]));
    }
    let (free, own): (Vec<Term>, Vec<Term>) = match t {
        Term::Add(v) => return Ok(add(v.iter().map(|u| summed(u, x, values)).collect::<Result<_, _>>()?)),
        Term::Mul(v) => v.iter().cloned().partition(|f| !has(f, x)),
        t => (Vec::new(), vec![t.clone()]),
    };
    let own = mul(own);
    let parts = values.iter().map(|v| subst_checked(&own, x, v)).collect::<Result<Vec<_>, _>>().map_err(|()| Stop::NotFound("0 で割る項があります".into()))?;
    let mut s = add(parts);
    // $(\sum_ix_i)^2$ は、足すたびに冪の数が倍になる。展開すれば、次数で決まる数の単項式にまとまる
    if matches!(s, Term::Add(_)) {
        s = super::commands::expand(&s);
    }
    Ok(mul(free.into_iter().chain([s]).collect()))
}

/// 直積の点が、条件を「または」で分けるには多すぎるとき、その個数
pub(crate) fn large(names: &[String], cond: &Formula) -> Option<f64> {
    sides(names, cond).map(|s| points(&s)).filter(|n| *n > 64.0)
}

/// [`total`] の f64 の値（実数の数になるときだけ）
pub(crate) fn value(defs: &crate::expand::Defs, params: &Params, names: &[String], cond: &Formula, body: &Expr) -> Option<f64> {
    let sides = sides(names, cond)?;
    let t = super::with_work_limit(super::DEFAULT_WORK, || eliminated(&mut Converter::new(defs, params), names, &sides, body)).0.ok()?;
    if !t.is_number() {
        return None;
    }
    let (re, im) = super::ball::value(&t, 80).ok()?.to_f64();
    (im == 0.0 && re.is_finite()).then_some(re)
}
