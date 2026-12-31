//! 行列・ベクトルの未知数 1 つの等式の、解の個数: $\exists!\,B\in M_2(\mathbb R)\ AB=I$・$\exists!\,X\ X^2=I$。
//!
//! - 等式が、未知数の成分について 1 次（係数は有理数）なら、消去法で解の個数が決まる。0 個・1 個・無数のどれか
//! - 1 次でなければ、簡単な行列を入れて、違う解が 2 つ見つかれば「ただ 1 つ」は偽
//!
//! もう 1 つ、仮定の $\forall B\ (AB=BA)$ のように、どの行列 $B$ でも成り立つ **$B$ について 1 次の同次の等式** は、
//! 行列単位 $E_{ij}$ について成り立つことと同じなので、その有限個の等式に直す（[`by_units`]）

use super::matrices::{built, placed, pool, space, told, valued};
use crate::eval::Params;
use crate::exact::num::{self, Rat};
use crate::parser::{BinOp, Chain, Expr, Formula, Rel};

/// 1 次式: 定数と、未知数の係数
#[derive(Clone, PartialEq)]
struct Line {
    c: Rat,
    v: Vec<Rat>,
}

impl Line {
    fn constant(c: Rat, n: usize) -> Line {
        Line { c, v: vec![Rat::ZERO; n] }
    }

    fn still(&self) -> bool {
        self.v.iter().all(|x| *x == Rat::ZERO)
    }

    fn join(&self, o: &Line, k: &Rat) -> Line {
        Line { c: &self.c + &(&o.c * k), v: self.v.iter().zip(&o.v).map(|(a, b)| a + &(b * k)).collect() }
    }

    fn scaled(&self, k: &Rat) -> Line {
        Line { c: &self.c * k, v: self.v.iter().map(|a| a * k).collect() }
    }
}

/// 成分の式を 1 次式に。1 次でなければ None
fn line(e: &Expr, names: &[String]) -> Option<Line> {
    let n = names.len();
    let go = |e: &Expr| line(e, names);
    let minus = Rat::from(-1);
    match e {
        Expr::Num(v) => Some(Line::constant(num::rat_of_literal(*v)?, n)),
        Expr::Var(x) => {
            let k = names.iter().position(|m| m == x)?;
            let mut out = Line::constant(Rat::ZERO, n);
            out.v[k] = Rat::ONE;
            Some(out)
        }
        Expr::Neg(a) => Some(go(a)?.scaled(&minus)),
        Expr::Bin(BinOp::Add, a, b) => Some(go(a)?.join(&go(b)?, &Rat::ONE)),
        Expr::Bin(BinOp::Sub, a, b) => Some(go(a)?.join(&go(b)?, &minus)),
        Expr::Bin(BinOp::Mul, a, b) => {
            let (a, b) = (go(a)?, go(b)?);
            if a.still() { Some(b.scaled(&a.c)) } else if b.still() { Some(a.scaled(&b.c)) } else { None }
        }
        Expr::Bin(BinOp::Div, a, b) => {
            let (a, b) = (go(a)?, go(b)?);
            (b.still() && b.c != Rat::ZERO).then(|| a.scaled(&(Rat::ONE / b.c.clone())))
        }
        Expr::Bin(BinOp::Pow, a, k) => {
            let a = go(a)?;
            match **k {
                Expr::Num(1.0) => Some(a),
                Expr::Num(p) if a.still() && (0.0..=8.0).contains(&p) && p.fract() == 0.0 => Some(Line::constant((0..p as usize).fold(Rat::ONE, |x, _| x * a.c.clone()), n)),
                _ => None,
            }
        }
        _ => None,
    }
}

/// 解の個数
enum Count {
    None,
    One(Vec<Rat>),
    Many(Vec<Rat>, Vec<Rat>),
}

fn eliminated(mut rows: Vec<Line>, n: usize) -> Count {
    let (mut top, mut pivots) = (0, Vec::new());
    for j in 0..n {
        let Some(p) = (top..rows.len()).find(|k| rows[*k].v[j] != Rat::ZERO) else { continue };
        rows.swap(p, top);
        let lead = rows[top].scaled(&(Rat::ONE / rows[top].v[j].clone()));
        rows[top] = lead.clone();
        for (k, row) in rows.iter_mut().enumerate() {
            if k != top && row.v[j] != Rat::ZERO {
                *row = row.join(&lead, &(Rat::from(-1) * row.v[j].clone()));
            }
        }
        pivots.push(j);
        top += 1;
    }
    if rows[top..].iter().any(|r| r.c != Rat::ZERO) {
        return Count::None;
    }
    let at = |free: Option<usize>| -> Vec<Rat> {
        let mut x = vec![Rat::ZERO; n];
        if let Some(f) = free {
            x[f] = Rat::ONE;
        }
        for (k, j) in pivots.iter().enumerate() {
            let rest = free.map_or(Rat::ZERO, |f| rows[k].v[f].clone());
            x[*j] = Rat::from(-1) * (&rows[k].c + &rest);
        }
        x
    };
    match (0..n).find(|j| !pivots.contains(j)) {
        None => Count::One(at(None)),
        Some(f) => Count::Many(at(None), at(Some(f))),
    }
}

/// 等式だけの条件（かつ）
fn equations<'a>(f: &'a Formula, out: &mut Vec<(&'a Expr, &'a Expr)>) -> bool {
    match f {
        Formula::And(v) => v.iter().all(|g| equations(g, out)),
        Formula::Chain(c) if c.rels.iter().all(|r| *r == Rel::Eq) => {
            out.extend(c.exprs.windows(2).map(|w| (&w[0], &w[1])));
            true
        }
        _ => false,
    }
}

/// 条件 `body` の、未知数 `name`（r × c）に値を入れた、左右の差の成分
fn gaps(body: &Formula, name: &str, (r, c): (usize, usize), value: Expr, params: &Params) -> Option<Vec<Expr>> {
    let mut pairs = Vec::new();
    if !equations(body, &mut pairs) {
        return None;
    }
    let mut out = Vec::new();
    for (a, b) in pairs {
        let open = |e: &Expr| {
            let (v, near) = crate::expand::isolated(|| crate::expand::expand_exactly(&placed(e, name, (r, c), &value), params));
            v.ok().filter(|_| !near)
        };
        let (a, b) = (open(a)?, open(b)?);
        let list = match super::matrices::paired(&a, &b, params).ok()? {
            Some((_, _, list)) => list,
            None => vec![(a, b)],
        };
        out.extend(list.into_iter().map(|(p, q)| Expr::Bin(BinOp::Sub, Box::new(p), Box::new(q))));
    }
    Some(out)
}

/// $\exists!\,X\ \varphi(X)$（解析器が「ある」と「2 つ無い」の「かつ」に直したもの）の答え
pub(super) fn unique(f: &Formula, params: &Params) -> Option<(bool, Vec<(String, String)>, String)> {
    let Formula::And(v) = f else { return None };
    let [Formula::Quant { exists: true, var, range: Some(range), body }, Formula::Quant { exists: false, var: again, body: rest, .. }] = v.as_slice() else { return None };
    let twice = matches!(&**rest, Formula::Quant { exists: false, var: other, .. } if *other == crate::parser::other_name(var));
    if again != var || !twice {
        return None;
    }
    let (r, c) = space(range, params)?.ok()?;
    let n = r * c;
    let names: Vec<String> = (0..n).map(|k| format!("{var}″{k}")).collect();
    let list = gaps(body, var, (r, c), built(r, c, names.iter().map(|x| Expr::Var(x.clone())).collect()), params)?;
    let shown = crate::expand::screen_name(var);
    if let Some(rows) = list.iter().map(|e| line(e, &names)).collect::<Option<Vec<_>>>() {
        return Some(match eliminated(rows, n) {
            Count::None => (false, Vec::new(), format!("成分の 1 次方程式に解がないので、そのような {shown} はありません")),
            Count::One(x) => (true, vec![(var.clone(), format!("= {}", told((r, c), &x)))], "成分の 1 次方程式の解が、ちょうど 1 つ".into()),
            Count::Many(x, y) => (false, Vec::new(), format!("解が 2 つ以上あります: {shown} = {}、{}", told((r, c), &x), told((r, c), &y))),
        });
    }
    // 1 次でない等式: 違う解を 2 つ探す
    let mut found: Vec<Vec<Rat>> = Vec::new();
    for v in pool((r, c)) {
        let Some(list) = gaps(body, var, (r, c), valued((r, c), &v), params) else { continue };
        let hit = list.iter().map(|e| line(e, &[])).collect::<Option<Vec<_>>>().is_some_and(|v| v.iter().all(|x| x.c == Rat::ZERO));
        if hit && !found.contains(&v) {
            found.push(v);
            if let [x, y] = found.as_slice() {
                return Some((false, Vec::new(), format!("解が 2 つ以上あります: {shown} = {}、{}", told((r, c), x), told((r, c), y))));
            }
        }
    }
    None
}

/// 式の、行列 `name` についての次数（どの項も同じときだけ）。0 は、いくつでもよい（`None` の内側）
fn degree(e: &Expr, name: &str) -> Option<Option<usize>> {
    let go = |e: &Expr| degree(e, name);
    let join = |a: Option<usize>, b: Option<usize>| match (a, b) {
        (None, x) | (x, None) => Some(x),
        (Some(a), Some(b)) => (a == b).then_some(Some(a)),
    };
    match e {
        Expr::Num(0.0) => Some(None),
        Expr::Var(v) if v == name => Some(Some(1)),
        e if !e.uses_var(name) => Some(if matches!(e, Expr::Var(v) if v == "O") { None } else { Some(0) }),
        Expr::Neg(a) => go(a),
        Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => join(go(a)?, go(b)?),
        Expr::Bin(BinOp::Mul, a, b) => Some(match (go(a)?, go(b)?) {
            (Some(a), Some(b)) => Some(a + b),
            _ => None,
        }),
        Expr::Bin(BinOp::Div, a, b) if !b.uses_var(name) => go(a),
        Expr::Bin(BinOp::Pow, a, t) if matches!(&**t, Expr::Var(t) if t == "T") => go(a),
        Expr::Op { op, args } if args.len() == 1 && matches!(op.as_str(), "tr" | "transpose") => go(&args[0]),
        _ => None,
    }
}

/// $\forall B\in M_n\ (\ell(B)=r(B))$（両辺が B について 1 次の同次式）を、行列単位についての等式に
pub(super) fn by_units(f: &Formula, params: &Params) -> Formula {
    let go = |f: &Formula| by_units(f, params);
    let each = |a: &Formula, b: &Formula| (Box::new(go(a)), Box::new(go(b)));
    match f {
        Formula::Not(a) => Formula::Not(Box::new(go(a))),
        Formula::And(v) => Formula::And(v.iter().map(go).collect()),
        Formula::Or(v) => Formula::Or(v.iter().map(go).collect()),
        Formula::Implies(a, b) => {
            let (a, b) = (Box::new(units(a, params).unwrap_or_else(|| go(a))), Box::new(go(b)));
            Formula::Implies(a, b)
        }
        Formula::Iff(a, b) => match (units(a, params), units(b, params)) {
            (None, None) => {
                let (a, b) = each(a, b);
                Formula::Iff(a, b)
            }
            (x, y) => Formula::Iff(Box::new(x.unwrap_or_else(|| go(a))), Box::new(y.unwrap_or_else(|| go(b)))),
        },
        Formula::Quant { exists, var, range, body } => Formula::Quant { exists: *exists, var: var.clone(), range: range.clone(), body: Box::new(go(body)) },
        f => f.clone(),
    }
}

/// どの項も `name` について 1 次か（0 も）
pub(super) fn linear(e: &Expr, name: &str) -> bool {
    matches!(degree(e, name), Some(None | Some(1)))
}

fn units(f: &Formula, params: &Params) -> Option<Formula> {
    let Formula::Quant { exists: false, var, range: Some(range), body } = f else { return None };
    let (r, c) = space(range, params)?.ok()?;
    let Formula::Chain(Chain { exprs, rels, .. }) = &**body else { return None };
    if r * c > 9 || !rels.iter().all(|x| *x == Rel::Eq) || !exprs.iter().all(|e| linear(e, var)) {
        return None;
    }
    let unit = |k: usize| built(r, c, (0..r * c).map(|j| Expr::Num(f64::from(u8::from(j == k)))).collect());
    Some(Formula::And((0..r * c).map(|k| crate::logic::substitute(body, &|n| (n == var.as_str()).then(|| unit(k)))).collect()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ask(text: &str) -> Option<bool> {
        let f = crate::parser::parse_formula(text, &[]).unwrap();
        unique(&f, &Params::new()).map(|x| x.0)
    }

    #[test]
    fn solutions_are_counted() {
        assert_eq!(ask("@unique(X∈M_2(ℝ)) ⟦2,1;1,1⟧ X=I"), Some(true));
        assert_eq!(ask("@unique(X∈M_2(ℝ)) ⟦2,1;4,2⟧ X=I"), Some(false));
        assert_eq!(ask("@unique(X∈M_2(ℝ)) ⟦2,1;4,2⟧ X=O"), Some(false));
        assert_eq!(ask("@unique(X∈M_2(ℝ)) X^(2)=I"), Some(false));
        assert_eq!(ask("@unique(X∈M_2(ℝ)) X+X=I"), Some(true));
    }
}
