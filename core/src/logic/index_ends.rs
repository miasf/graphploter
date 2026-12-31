//! 実数の番号 $a$ が、片側の辺に単調に入るだけの条件から、量化を消す。
//!
//! $\bigcap_{a\in(0,\infty)}\{\lvert f\rvert\le a\}$ の $\forall a\in(0,\infty)\ \lvert f\rvert\le a$ は $\lvert f\rvert\le0$、つまり $f=0$。
//! $\bigcup_{r\in(0,1)}\{x^2+y^2\le r^2\}$ の $\exists r$ は $x^2+y^2<1$。
//!
//! $E$ に $a$ が無く、$\varphi$ が区間 $I$ で単調なとき:
//!
//! | 文 | 消した条件（$m=\inf_I\varphi$・$M=\sup_I\varphi$） |
//! |---|---|
//! | $\forall a\in I\ E\le\varphi(a)$ | $E\le m$ |
//! | $\forall a\in I\ E<\varphi(a)$ | $m$ が取られれば $E<m$、取られなければ $E\le m$ |
//! | $\exists a\in I\ E<\varphi(a)$ | $E<M$ |
//! | $\exists a\in I\ E\le\varphi(a)$ | $M$ が取られれば $E\le M$、取られなければ $E<M$ |
//!
//! 大小が逆の形は、上限と下限を入れ替える。区間が空かもしれないとき・端の値が決まらないときは、そのまま

use crate::functions::Func;
use crate::parser::{BinOp, Chain, Expr, Formula, Rel, SetE};

fn number(e: &Expr) -> Option<f64> {
    match e {
        Expr::Num(v) if v.is_finite() => Some(*v),
        Expr::Neg(a) => number(a).map(|v| -v),
        Expr::Bin(op, a, b) => {
            let (a, b) = (number(a)?, number(b)?);
            match op {
                BinOp::Add => Some(a + b),
                BinOp::Sub => Some(a - b),
                BinOp::Mul => Some(a * b),
                BinOp::Div if b != 0.0 => Some(a / b),
                _ => None,
            }
        }
        _ => None,
    }
}

/// `var` について増えていく式か（減っていくなら Some(false)）。`positive` は、`var` が 0 以上か
fn grows(e: &Expr, var: &str, positive: bool) -> Option<bool> {
    let free = |e: &Expr| !e.uses_var(var);
    match e {
        Expr::Var(v) if v == var => Some(true),
        Expr::Neg(a) => grows(a, var, positive).map(|u| !u),
        Expr::Bin(BinOp::Add, a, b) if free(b) => grows(a, var, positive),
        Expr::Bin(BinOp::Add, a, b) if free(a) => grows(b, var, positive),
        Expr::Bin(BinOp::Sub, a, b) if free(b) => grows(a, var, positive),
        Expr::Bin(BinOp::Sub, a, b) if free(a) => grows(b, var, positive).map(|u| !u),
        Expr::Bin(BinOp::Mul, a, b) => {
            let (k, own) = if let Some(k) = number(a) { (k, b) } else { (number(b)?, a) };
            (k != 0.0).then_some(())?;
            grows(own, var, positive).map(|u| u == (k > 0.0))
        }
        Expr::Bin(BinOp::Div, a, b) => {
            let k = number(b).filter(|k| *k != 0.0)?;
            grows(a, var, positive).map(|u| u == (k > 0.0))
        }
        // 0 以上の文字の、正のべき
        Expr::Bin(BinOp::Pow, a, k) if positive && matches!(&**a, Expr::Var(v) if v == var) => number(k).filter(|k| *k > 0.0).map(|_| true),
        _ => None,
    }
}

/// 端での値（∞ なら Err(符号)）
fn at_end(e: &Expr, var: &str, end: &Expr) -> Option<Result<Expr, i32>> {
    match end.infinity_sign() {
        None => Some(Ok(e.substitute(&|v| (v == var).then(|| end.clone())))),
        Some(s) => {
            // 1 次式と正のべきは、±∞ に行く
            let up = grows(e, var, s > 0)?;
            Some(Err(if up { s } else { -s }))
        }
    }
}

fn chain(a: Expr, rel: Rel, b: Expr) -> Formula {
    Formula::Chain(Chain { exprs: vec![a, b], rels: vec![rel], pos: vec![0; 2] })
}

/// $\lvert g\rvert\le0$ は $g=0$、$\lvert g\rvert<0$ は成り立たない
fn tidy(small: Expr, open: bool, large: Expr) -> Formula {
    if let (Expr::Call(Func::Abs, v), Some(0.0)) = (&small, number(&large)) {
        if v.len() == 1 {
            return if open { Formula::False } else { chain(v[0].clone(), Rel::Eq, Expr::Num(0.0)) };
        }
    }
    chain(small, if open { Rel::Lt } else { Rel::Le }, large)
}

/// 区間に点があると分かるか
fn inhabited(lo: &Expr, hi: &Expr, open: bool) -> bool {
    lo.infinity_sign() == Some(-1) && hi.infinity_sign() != Some(-1)
        || hi.infinity_sign() == Some(1) && lo.infinity_sign() != Some(1)
        || number(lo).zip(number(hi)).is_some_and(|(a, b)| a < b || a == b && !open)
}

/// 条件 1 つから番号を消したもの
fn one(body: &Formula, exists: bool, var: &str, (lo, hi): (&Expr, &Expr), (lo_open, hi_open): (bool, bool)) -> Option<Formula> {
    let Formula::Chain(c) = body else { return None };
    let ([l, r], [rel]) = (c.exprs.as_slice(), c.rels.as_slice()) else { return None };
    let (small, large, open) = match rel {
        Rel::Lt => (l, r, true),
        Rel::Le => (l, r, false),
        Rel::Gt => (r, l, true),
        Rel::Ge => (r, l, false),
        Rel::Eq => return None,
    };
    let above = large.uses_var(var);
    if above == small.uses_var(var) {
        return None;
    }
    let (fixed, moving) = if above { (small, large) } else { (large, small) };
    let positive = number(lo).is_some_and(|v| v >= 0.0);
    let up = grows(moving, var, positive)?;
    // いちばん厳しい端（∀）か、いちばん緩い端（∃）
    let far = exists == above;
    let last = up == far;
    let (end, missing) = if last { (hi, hi_open || hi.infinity_sign().is_some()) } else { (lo, lo_open || lo.infinity_sign().is_some()) };
    let value = match at_end(moving, var, end)? {
        Ok(v) => v,
        // E ≤ φ(a) で φ → +∞（∃ なら成り立つ。∀ なら、下限が −∞ のときだけここに来て、成り立たない）
        Err(s) => return Some(if (s > 0) == above { Formula::True } else { Formula::False }),
    };
    let open = if exists { open || missing } else { open && !missing };
    Some(if above { tidy(fixed.clone(), open, value) } else { tidy(value, open, fixed.clone()) })
}

/// 番号を消した条件。当てはまらなければ None
fn without(f: &Formula) -> Option<Formula> {
    let Formula::Quant { exists, var, range, body } = f else { return None };
    let Some(SetE::Interval { lo, hi, lo_open, hi_open }) = range.as_deref() else { return None };
    if !inhabited(lo, hi, *lo_open || *hi_open) {
        return None;
    }
    let free = |f: &Formula| {
        let mut names = Vec::new();
        f.collect_vars(&mut names);
        !names.contains(var)
    };
    let each = |f: &Formula| if free(f) { Some(f.clone()) } else { one(f, *exists, var, (lo, hi), (*lo_open, *hi_open)) };
    match &**body {
        // 「かつ」は、∀ なら条件ごとに。∃ は、番号の入る条件が 1 つのときだけ
        Formula::And(v) if !exists || v.iter().filter(|f| !free(f)).count() == 1 => v.iter().map(each).collect::<Option<Vec<_>>>().map(Formula::And),
        f => each(f),
    }
}

/// 文の中の、上の形の量化を全部消したもの（所属は条件に開いて見る）。1 つも無ければ None
pub(super) fn removed(f: &Formula, sets: super::SetLookup) -> Option<Formula> {
    let hit = std::cell::Cell::new(false);
    fn walk(f: &Formula, sets: super::SetLookup, hit: &std::cell::Cell<bool>, depth: usize) -> Formula {
        let go = |f: &Formula| walk(f, sets, hit, depth);
        let bx = |f: &Formula| Box::new(walk(f, sets, hit, depth));
        match f {
            Formula::Quant { exists, var, range, body } => {
                let open = match &**body {
                    Formula::In(p, s) => super::member(p, s, sets).unwrap_or_else(|_| (**body).clone()),
                    b => b.clone(),
                };
                let q = Formula::Quant { exists: *exists, var: var.clone(), range: range.clone(), body: bx(&open) };
                match without(&q) {
                    Some(g) => {
                        hit.set(true);
                        g
                    }
                    None => q,
                }
            }
            Formula::Not(a) => Formula::Not(bx(a)),
            Formula::And(v) => Formula::And(v.iter().map(go).collect()),
            Formula::Or(v) => Formula::Or(v.iter().map(go).collect()),
            Formula::Implies(a, b) => Formula::Implies(bx(a), bx(b)),
            Formula::Iff(a, b) => Formula::Iff(bx(a), bx(b)),
            // 量化のある集合の所属は、条件に
            Formula::In(p, s @ SetE::Builder { cond, .. }) if depth < 8 && matches!(**cond, Formula::Quant { .. }) => match super::member(p, s, sets) {
                Ok(g) if g != *f => walk(&g, sets, hit, depth + 1),
                _ => f.clone(),
            },
            Formula::Set(SetE::Builder { point, cond }) if matches!(**cond, Formula::Quant { .. }) => Formula::Set(SetE::Builder { point: point.clone(), cond: bx(cond) }),
            f => f.clone(),
        }
    }
    let g = walk(f, sets, &hit, 0);
    hit.get().then_some(g)
}
