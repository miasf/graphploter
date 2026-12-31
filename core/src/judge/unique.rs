//! ∃・∃! の文を、範囲の幅と代入だけで決まる所から片付ける。
//!
//! - 長さが 1 の半開区間に整数はちょうど 1 つ: $\forall x\in\mathbb R\ \exists!\,n\in\mathbb Z\ n\le x<n+1$。
//!   $L\le n<U$ の $U-L$ が（ほかの文字によらない）数なら、いつでもあるか・多くても 1 つかが幅だけで決まる
//! - $\forall x\ (x=g\land A\Rightarrow B)$ は、$x$ に $g$ を入れた $A\Rightarrow B$ と同じ（$g$ が $x$ の範囲に入ることを条件に足す）:
//!   $\forall x\in\mathbb R\ \exists!\,y\in\mathbb R\ y^3=x$ の「1 つだけ」は $y^3=z^3\Rightarrow y=z$
//!
//! どちらも、元の文と同じ真偽の文への書き直し

use crate::eval::Params;
use crate::exact::assume::Props;
use crate::exact::term::{sub, Term};
use crate::parser::{BinOp, Chain, Expr, Formula, Rel, SetE};

/// 書き直した文。変わらなければ None
pub(super) fn simpler(f: &Formula, params: &Params) -> Option<Formula> {
    let out = walk(f, params);
    (out != *f).then_some(out)
}

fn walk(f: &Formula, params: &Params) -> Formula {
    match f {
        Formula::Quant { exists, var, range, body } => {
            if let Some(w) = Some(var).filter(|_| *exists && integers(range.as_deref())).and_then(|n| Window::read(body, n, params)) {
                if w.always_some() {
                    return Formula::True;
                }
            }
            if !exists {
                if at_most_one(f, params) {
                    return Formula::True;
                }
                if let Some(g) = put_in(var, range.as_deref(), body) {
                    return walk(&g, params);
                }
                // ∀x (A ∧ B) は (∀x A) ∧ (∀x B)。∃! の「ある」と「2 つ無い」を分ける
                if let Formula::And(v) = &**body {
                    let each = |g: &Formula| Formula::Quant { exists: false, var: var.clone(), range: range.clone(), body: Box::new(g.clone()) };
                    return walk(&Formula::And(v.iter().map(each).collect()), params);
                }
            }
            let body = walk(body, params);
            // 空の範囲では ∃ は偽なので、∀ のときだけ
            if body == Formula::True && !exists {
                return Formula::True;
            }
            Formula::Quant { exists: *exists, var: var.clone(), range: range.clone(), body: Box::new(body) }
        }
        Formula::And(v) => {
            let mut v: Vec<Formula> = v.iter().map(|g| walk(g, params)).filter(|g| *g != Formula::True).collect();
            match v.len() {
                0 => Formula::True,
                1 => v.remove(0),
                _ => Formula::And(v),
            }
        }
        Formula::Implies(a, b) => match walk(b, params) {
            Formula::True => Formula::True,
            b => Formula::Implies(a.clone(), Box::new(b)),
        },
        _ => f.clone(),
    }
}

fn integers(range: Option<&SetE>) -> bool {
    matches!(range, Some(SetE::Numbers('ℤ')))
}

/// 整数 n の範囲 $L\le n<U$ の、幅と、含まない端の数
struct Window {
    width: f64,
    open: u8,
}

impl Window {
    /// 条件が、n の下の端 1 つと上の端 1 つだけで、幅が数のとき
    fn read(body: &Formula, n: &str, params: &Params) -> Option<Window> {
        let mut letters = Vec::new();
        body.collect_vars(&mut letters);
        let mut known: Vec<(&str, Term, Props)> = Vec::new();
        for v in &letters {
            if v != n && !params.contains_key(v) && known.iter().all(|k| k.0 != v) {
                known.push((v, Term::Sym(v.clone()), Props::REAL));
            }
        }
        let (mut low, mut high): (Vec<(Term, bool)>, Vec<(Term, bool)>) = (Vec::new(), Vec::new());
        for g in crate::logic::conjuncts(body) {
            let Formula::Chain(Chain { exprs, rels, .. }) = g else { return None };
            for (w, r) in exprs.windows(2).zip(rels) {
                // 小さい側 ≤ 大きい側
                let (a, b, strict) = match r {
                    Rel::Le => (&w[0], &w[1], false),
                    Rel::Lt => (&w[0], &w[1], true),
                    Rel::Ge => (&w[1], &w[0], false),
                    Rel::Gt => (&w[1], &w[0], true),
                    Rel::Eq => return None,
                };
                let term = |e: Expr| crate::complex_rows::term_of(&e, &known, params).ok();
                let minus = |p: &Expr, q: &Expr| Expr::Bin(BinOp::Sub, Box::new(p.clone()), Box::new(q.clone()));
                // a が n + 残り なら n ≤ b − 残り
                match (rest(a, n), rest(b, n)) {
                    (Some(c), None) if !b.uses_var(n) => high.push((term(minus(b, &c))?, strict)),
                    (None, Some(c)) if !a.uses_var(n) => low.push((term(minus(a, &c))?, strict)),
                    _ => return None,
                }
            }
        }
        let ([(l, p)], [(u, q)]) = (low.as_slice(), high.as_slice()) else { return None };
        let width = crate::complex_rows::neat(&sub(u.clone(), l.clone())).as_rat()?.to_f64().value();
        Some(Window { width, open: u8::from(*p) + u8::from(*q) })
    }

    /// 端がどこにあっても、整数が入るか
    fn always_some(&self) -> bool {
        if self.open == 2 { self.width > 1.0 } else { self.width >= 1.0 }
    }

    /// 端がどこにあっても、整数は多くて 1 つか
    fn never_two(&self) -> bool {
        if self.open == 0 { self.width < 1.0 } else { self.width <= 1.0 }
    }
}

/// n + 残り の残り（n の係数は 1）
fn rest(e: &Expr, n: &str) -> Option<Expr> {
    let bin = |op, a: Expr, b: &Expr| Expr::Bin(op, Box::new(a), Box::new(b.clone()));
    match e {
        Expr::Var(v) if v == n => Some(Expr::Num(0.0)),
        Expr::Bin(BinOp::Add, a, b) if !b.uses_var(n) => Some(bin(BinOp::Add, rest(a, n)?, b)),
        Expr::Bin(BinOp::Add, a, b) if !a.uses_var(n) => Some(bin(BinOp::Add, rest(b, n)?, a)),
        Expr::Bin(BinOp::Sub, a, b) if !b.uses_var(n) => Some(bin(BinOp::Sub, rest(a, n)?, b)),
        _ => None,
    }
}

/// $\forall n,n'\in\mathbb Z\ (P(n)\land P(n')\Rightarrow n=n')$ の P が、幅だけで多くて 1 つと分かるか
fn at_most_one(f: &Formula, params: &Params) -> bool {
    let Formula::Quant { exists: false, var: a, range: r, body } = f else { return false };
    let Formula::Quant { exists: false, var: b, range: s, body } = &**body else { return false };
    let Formula::Implies(p, q) = &**body else { return false };
    let same = matches!(&**q, Formula::Chain(c) if c.rels == [Rel::Eq] && matches!(c.exprs.as_slice(), [Expr::Var(x), Expr::Var(y)] if (x == a && y == b) || (x == b && y == a)));
    if !same || !integers(r.as_deref()) || !integers(s.as_deref()) {
        return false;
    }
    let Formula::And(v) = &**p else { return false };
    let [p, q] = v.as_slice() else { return false };
    // 2 つ目は、1 つ目の文字を替えたもの
    crate::logic::substitute(p, &|v| (v == a).then(|| Expr::Var(b.clone()))) == *q && Window::read(p, a, params).is_some_and(|w| w.never_two())
}

/// $\forall x\ (\dots(x=g\land A\Rightarrow B))$ の x を消した文。間の ∀ の範囲が x を使わないときだけ
fn put_in(x: &str, range: Option<&SetE>, body: &Formula) -> Option<Formula> {
    // x の範囲に入る条件（ℝ は、g が実数の式なら要らない）
    let inside = |g: &Expr| match range {
        None => Some(None),
        Some(s @ SetE::Interval { .. }) => Some(Some(Formula::In(g.clone(), s.clone()))),
        _ => None,
    };
    match body {
        Formula::Quant { exists: false, var, range: inner, body } if var != x => {
            if inner.as_deref().is_some_and(|s| set_uses(s, x)) {
                return None;
            }
            let body = put_in(x, range, body)?;
            Some(Formula::Quant { exists: false, var: var.clone(), range: inner.clone(), body: Box::new(body) })
        }
        Formula::Implies(p, q) => {
            let parts = crate::logic::conjuncts(p);
            let (at, g) = parts.iter().enumerate().find_map(|(k, f)| {
                let Formula::Chain(c) = f else { return None };
                let ([a, b], [Rel::Eq]) = (c.exprs.as_slice(), c.rels.as_slice()) else { return None };
                match (a, b) {
                    (Expr::Var(v), g) | (g, Expr::Var(v)) if v == x && !g.uses_var(x) && polynomial(g) => Some((k, g.clone())),
                    _ => None,
                }
            })?;
            let put = |f: &Formula| crate::logic::substitute(f, &|v| (v == x).then(|| g.clone()));
            let mut rest: Vec<Formula> = parts.iter().enumerate().filter(|(k, _)| *k != at).map(|(_, f)| put(f)).collect();
            rest.extend(inside(&g)?);
            let q = put(q);
            Some(match rest.len() {
                0 => q,
                1 => Formula::Implies(Box::new(rest.remove(0)), Box::new(q)),
                _ => Formula::Implies(Box::new(Formula::And(rest)), Box::new(q)),
            })
        }
        _ => None,
    }
}

/// どの実数でも実数の値を持つ式か（値の無い所があると、代入で条件が変わる）
fn polynomial(e: &Expr) -> bool {
    use crate::functions::Func::*;
    match e {
        Expr::Num(_) | Expr::Var(_) => true,
        Expr::Const(c) => !matches!(c, crate::parser::Constant::I),
        Expr::Neg(a) => polynomial(a),
        Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => polynomial(a) && polynomial(b),
        Expr::Bin(BinOp::Div, a, b) => polynomial(a) && matches!(**b, Expr::Num(n) if n != 0.0),
        Expr::Bin(BinOp::Pow, a, b) => matches!(**b, Expr::Num(n) if n.fract() == 0.0 && n >= 0.0) && polynomial(a) || matches!(**a, Expr::Const(crate::parser::Constant::E)) && polynomial(b),
        Expr::Call(Sin | Cos | Exp | Abs | Sinh | Cosh | Tanh, v) => v.iter().all(polynomial),
        // 決めた関数は、中身で
        Expr::Apply { primes: 0, .. } => crate::expand::inlined(e).is_some_and(|b| polynomial(&b)),
        _ => false,
    }
}

fn set_uses(s: &SetE, x: &str) -> bool {
    let mut v = Vec::new();
    s.collect_vars(&mut v);
    v.iter().any(|n| n == x)
}
