//! 稠密な集合を動く文を、実数を動く文に。
//!
//! 有理数・無理数・二進有理数 $\frac m{2^n}$ はどれも数直線で稠密なので、$x$ の条件 $\varphi$ が開いた条件（連続な式の $<$・$>$・$\ne$ の「かつ・または」）なら
//! $\exists x\in\mathbb R\setminus\mathbb Q\ \varphi(x)\iff\exists x\in\mathbb R\ \varphi(x)$。$\forall$ は否定して、閉じた条件（$\le$・$\ge$・$=$）のとき。
//!
//! | 文 | 直した文 |
//! |---|---|
//! | $\exists x\in\mathbb R\setminus\mathbb Q\ (a<x<b)$ | $\exists x\in\mathbb R\ (a<x<b)$ |
//! | $\exists m\in\mathbb Z\ \exists n\in\mathbb N\ \lvert x-\frac m{2^n}\rvert<\varepsilon$ | $\exists u\in\mathbb R\ \lvert x-u\rvert<\varepsilon$ |
//! | $\forall x\in\mathbb R\ (x\notin\mathbb Q\Rightarrow\psi)$ で $\psi$ が $x$ によらず偽 | 偽（無理数はある） |

use crate::eval::Params;
use crate::parser::{BinOp, Expr, Formula, Rel, SetE};

pub(super) const WHY: &str = "有理数・無理数・分母が 2ⁿ などの分数は数直線で稠密なので、開いた条件では実数の全体を動く文と同じです";

/// 数直線で稠密で、内点の無い集合か（ℚ と、その補集合）
fn dense(s: &SetE) -> bool {
    match s {
        SetE::Numbers('ℚ') => true,
        SetE::Diff(a, b) => matches!(**a, SetE::Numbers('ℝ')) && matches!(**b, SetE::Numbers('ℚ')),
        SetE::Complement(a) => matches!(**a, SetE::Numbers('ℚ')),
        _ => false,
    }
}

/// `v` について連続な式か（どこでも値があって連続な形だけ）
fn smooth(e: &Expr, v: &str) -> bool {
    use crate::functions::Func::*;
    let go = |e: &Expr| smooth(e, v);
    if !e.uses_var(v) {
        return true;
    }
    match e {
        Expr::Var(_) => true,
        Expr::Neg(a) => go(a),
        Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => go(a) && go(b),
        Expr::Bin(BinOp::Div, a, b) => go(a) && !b.uses_var(v),
        Expr::Bin(BinOp::Pow, a, k) => go(a) && matches!(**k, Expr::Num(k) if k >= 0.0 && k.fract() == 0.0),
        Expr::Call(Abs | Sin | Cos | Exp | Atan | Sinh | Cosh | Tanh, a) => a.iter().all(go),
        _ => false,
    }
}

/// `v` の値の集合が開いている（`open`）・閉じている条件か
fn shaped(f: &Formula, v: &str, open: bool) -> bool {
    let mut names = Vec::new();
    f.collect_vars(&mut names);
    if !names.iter().any(|n| n == v) {
        return true;
    }
    match f {
        Formula::Chain(c) => {
            c.exprs.iter().all(|e| smooth(e, v)) && c.rels.iter().all(|r| if open { matches!(r, Rel::Lt | Rel::Gt) } else { matches!(r, Rel::Le | Rel::Ge | Rel::Eq) })
        }
        Formula::Ne(a, b) => open && smooth(a, v) && smooth(b, v),
        Formula::And(w) | Formula::Or(w) => w.iter().all(|f| shaped(f, v, open)),
        Formula::Not(a) => shaped(a, v, !open),
        Formula::Implies(a, b) => shaped(a, v, !open) && shaped(b, v, open),
        // 開いた条件の合併（∃）は開く。閉じた条件の共通部分（∀）は閉じる
        Formula::Quant { exists, var, range, body } => {
            let mut r = Vec::new();
            if let Some(s) = range {
                s.collect_vars(&mut r);
            }
            *exists == open && var != v && !r.iter().any(|n| n == v) && shaped(body, v, open)
        }
        _ => false,
    }
}

/// 無理数の全体か
fn irrational(s: &SetE) -> bool {
    dense(s) && !matches!(s, SetE::Numbers('ℚ'))
}

/// 無理数を動く文字の、多項式の等式 $E$ の入った $\exists x\,(E\land\dots)$・$\forall x\,(\text{…}\ne\text{…})$: 等式の有理数の解 $r_i$ を除いた、実数を動く文に
fn algebraic(exists: bool, v: &str, body: &Formula, params: &Params) -> Option<Formula> {
    let sides = |f: &Formula| match f {
        Formula::Chain(c) if exists && c.rels == [Rel::Eq] => Some((c.exprs[0].clone(), c.exprs[1].clone())),
        Formula::Ne(a, b) if !exists => Some((a.clone(), b.clone())),
        Formula::Not(a) if !exists => match &**a {
            Formula::Chain(c) if c.rels == [Rel::Eq] => Some((c.exprs[0].clone(), c.exprs[1].clone())),
            _ => None,
        },
        _ => None,
    };
    let (l, r) = if exists { crate::logic::conjuncts(body).into_iter().find_map(|f| sides(f)) } else { sides(body) }?;
    let mut names = Vec::new();
    l.collect_vars(&mut names);
    r.collect_vars(&mut names);
    if names.iter().any(|n| n != v) || !names.iter().any(|n| n == v) {
        return None;
    }
    let roots = crate::logic::endless::rational_solutions(&l, &r, v, params)?;
    let away: Vec<Formula> = roots.into_iter().map(|q| Formula::Ne(Expr::Var(v.into()), q)).collect();
    let inner = match (exists, away.is_empty()) {
        (_, true) => body.clone(),
        (true, _) => Formula::And(away.into_iter().chain([body.clone()]).collect()),
        (false, _) => Formula::Implies(Box::new(if away.len() == 1 { away[0].clone() } else { Formula::And(away) }), Box::new(body.clone())),
    };
    Some(Formula::Quant { exists, var: v.into(), range: None, body: Box::new(inner) })
}

/// 直した文。直す所が無ければ None
pub(super) fn widened(f: &Formula, params: &Params) -> Option<Formula> {
    let out = walk(f, params);
    (out != *f).then_some(out)
}

fn walk(f: &Formula, params: &Params) -> Formula {
    let bx = |f: &Formula| Box::new(walk(f, params));
    let walk = |f: &Formula| walk(f, params);
    match f {
        Formula::Quant { exists, var, range, body } => {
            let body = walk(body);
            if range.as_deref().is_some_and(dense) && shaped(&body, var, *exists) {
                return Formula::Quant { exists: *exists, var: var.clone(), range: None, body: Box::new(body) };
            }
            if let Some(g) = range.as_deref().filter(|s| irrational(s)).and_then(|_| algebraic(*exists, var, &body, params)) {
                return g;
            }
            // ∃x (x ∉ ℚ ∧ …)・∀x (x ∉ ℚ ⇒ …)
            if range.is_none() {
                if let Some(rest) = apart(&body, var, *exists).filter(|b| shaped(b, var, *exists)) {
                    return Formula::Quant { exists: *exists, var: var.clone(), range: None, body: Box::new(rest) };
                }
            }
            if let Some(g) = quotient(*exists, var, range.as_deref(), &body) {
                return g;
            }
            Formula::Quant { exists: *exists, var: var.clone(), range: range.clone(), body: Box::new(body) }
        }
        Formula::Not(a) => Formula::Not(bx(a)),
        Formula::And(v) => Formula::And(v.iter().map(&walk).collect()),
        Formula::Or(v) => Formula::Or(v.iter().map(&walk).collect()),
        Formula::Implies(a, b) => Formula::Implies(bx(a), bx(b)),
        Formula::Iff(a, b) => Formula::Iff(bx(a), bx(b)),
        f => f.clone(),
    }
}

/// `v ∈ ℚ`・`v ∉ ℚ`
fn belongs(f: &Formula, v: &str) -> bool {
    match f {
        Formula::In(Expr::Var(n), s) => n == v && dense(s),
        Formula::Not(a) => matches!(&**a, Formula::In(Expr::Var(n), SetE::Numbers('ℚ')) if n == v),
        _ => false,
    }
}

/// 稠密な集合に入るという条件を除いた残り
fn apart(body: &Formula, v: &str, exists: bool) -> Option<Formula> {
    let (parts, then) = match body {
        Formula::And(w) if exists => (w.clone(), None),
        Formula::Implies(a, b) if !exists => (crate::logic::conjuncts(a).into_iter().cloned().collect(), Some(b.clone())),
        _ => return None,
    };
    let mut rest: Vec<Formula> = parts.iter().filter(|f| !belongs(f, v)).cloned().collect();
    if rest.len() + 1 != parts.len() {
        return None;
    }
    let given = match rest.len() {
        0 => None,
        1 => Some(rest.remove(0)),
        _ => Some(Formula::And(rest)),
    };
    match (given, then) {
        (given, None) => given,
        (None, Some(b)) => Some(*b),
        (Some(a), Some(b)) => Some(Formula::Implies(Box::new(a), b)),
    }
}

/// $\exists m\in\mathbb Z\ \exists n\in\mathbb N$ の中身が、$m$・$n$ を $\frac m{b^n}$（$b\ge2$ の整数）か $\frac mn$ の形でだけ使うとき、その値を動く実数の文字に
fn quotient(exists: bool, m: &str, range: Option<&SetE>, body: &Formula) -> Option<Formula> {
    let whole = |s: Option<&SetE>| matches!(s, Some(SetE::Numbers('ℤ')));
    let counts = |s: Option<&SetE>| matches!(s, Some(SetE::Numbers('ℕ')));
    let Formula::Quant { exists: e, var: n, range: r, body } = body else { return None };
    if *e != exists {
        return None;
    }
    let (m, n) = if whole(range) && counts(r.as_deref()) {
        (m, n.as_str())
    } else if counts(range) && whole(r.as_deref()) {
        (n.as_str(), m)
    } else {
        return None;
    };
    let below = |b: &Expr| match b {
        Expr::Var(v) => v == n,
        Expr::Bin(BinOp::Pow, a, k) => matches!(**a, Expr::Num(b) if b >= 2.0 && b.fract() == 0.0) && matches!(&**k, Expr::Var(v) if v == n),
        _ => false,
    };
    let u = format!("{m}/{n}");
    let new = body.rewrite_exprs(&|x| match x {
        Expr::Bin(BinOp::Div, a, b) if matches!(&**a, Expr::Var(v) if v == m) && below(b) => Some(Expr::Var(u.clone())),
        _ => None,
    });
    let mut names = Vec::new();
    new.collect_vars(&mut names);
    if names.iter().any(|v| v == m || v == n) || !shaped(&new, &u, exists) {
        return None;
    }
    Some(Formula::Quant { exists, var: u, range: None, body: Box::new(new) })
}

/// $\forall x\ (x\notin\mathbb Q\Rightarrow\psi)$ で、$\psi$ がどの実数 $x$ でも偽なら偽、どの実数でも真なら真（$\exists$ も同じ）
pub(super) fn decide(f: &Formula, params: &Params) -> Option<bool> {
    let Formula::Quant { exists, var, range, body } = f else { return None };
    let inner = if range.as_deref().is_some_and(dense) {
        (**body).clone()
    } else {
        range.is_none().then(|| apart(body, var, *exists)).flatten()?
    };
    let all = |g: Formula| super::truth(&Formula::Quant { exists: false, var: var.clone(), range: None, body: Box::new(g) }, params) == Some(true);
    let inner = walk(&inner, params);
    if all(inner.clone()) {
        return Some(true);
    }
    all(negated(&inner)).then_some(false)
}

/// 量化の中まで入れた否定
fn negated(f: &Formula) -> Formula {
    match f {
        Formula::Quant { exists, var, range, body } => Formula::Quant { exists: !exists, var: var.clone(), range: range.clone(), body: Box::new(negated(body)) },
        Formula::Not(a) => (**a).clone(),
        f => Formula::Not(Box::new(f.clone())),
    }
}
