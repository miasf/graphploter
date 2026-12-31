//! 極限の定義の文 $\forall\varepsilon>0\ \exists\delta>0\ \forall x\ (0<|x-a|<\delta\Rightarrow|g(x)|<\varepsilon)$ を、極限の正確な値で決める。
//!
//! | 文 | 同じこと |
//! |---|---|
//! | $0<\lvert x-a\rvert<\delta\Rightarrow\lvert g\rvert<\varepsilon$（$0<x-a<\delta$ は右、$-\delta<x-a<0$ は左） | $\lim_{x\to a}g=0$ |
//! | $\lvert x-a\rvert<\delta\Rightarrow\lvert g\rvert<\varepsilon$ | $\lim_{x\to a}g=0$ で、$g(a)=0$ |
//! | $x>M\Rightarrow\lvert g\rvert<\varepsilon$・$\forall n\ge N\ \lvert g\rvert<\varepsilon$（$x<-M$ は $-\infty$） | $\lim_{x\to\infty}g=0$ |
//! | $\dots\Rightarrow g>K$（$\forall K>0$） | $\lim g=\infty$ |
//!
//! 極限がほかの値だと示せたら偽。極限が無い・求まらないときは答えない（番号の極限は、実数の極限が無くてもあり得る）

use super::Answer;
use crate::eval::Params;
use crate::functions::Func;
use crate::exact::convert::Converter;
use crate::exact::limit::{limit, Lim, Point};
use crate::exact::term::Term;
use crate::exact::{ball, values};
use crate::parser::{BinOp, Chain, Expr, Formula, Rel, SetE};

/// 近づき方: 先の点（None は ±∞ で `side` が符号）・側（0 は両側）・点そのものも入るか
struct Way {
    to: Option<Expr>,
    side: i32,
    at: bool,
}

/// 正の数の全部 $(0,\infty)$ か（$K$ には実数の全部・$(c,\infty)$ も）
pub(super) fn positive(range: Option<&SetE>, unbounded: bool) -> bool {
    match range {
        None | Some(SetE::Numbers('ℝ' | 'ℕ' | 'ℤ')) => unbounded,
        Some(SetE::Interval { lo, hi, lo_open, .. }) => hi.infinity_sign() == Some(1) && (unbounded || (*lo_open && matches!(lo, Expr::Num(v) if *v == 0.0))),
        _ => false,
    }
}

/// `f` を左から小さい順（< か ≤）に並べた項と、間の関係が全部 < か
fn rising(c: &Chain) -> Option<(Vec<Expr>, Vec<bool>)> {
    let mut items: Vec<Expr> = c.exprs.clone();
    let up = c.rels.iter().all(|r| matches!(r, Rel::Lt | Rel::Le));
    let down = c.rels.iter().all(|r| matches!(r, Rel::Gt | Rel::Ge));
    if !up && !down {
        return None;
    }
    let mut strict: Vec<bool> = c.rels.iter().map(|r| matches!(r, Rel::Lt | Rel::Gt)).collect();
    if down {
        items.reverse();
        strict.reverse();
    }
    Some((items, strict))
}

/// $x-a$ の形の $a$（$x$ だけなら 0）
fn center(e: &Expr, x: &str) -> Option<Expr> {
    let is_x = |e: &Expr| matches!(e, Expr::Var(v) if v == x);
    match e {
        e if is_x(e) => Some(Expr::Num(0.0)),
        Expr::Bin(BinOp::Sub, l, r) if is_x(l) && !r.uses_var(x) => Some((**r).clone()),
        Expr::Bin(BinOp::Sub, l, r) if is_x(r) && !l.uses_var(x) => Some((**l).clone()),
        Expr::Bin(BinOp::Add, l, r) if is_x(l) && !r.uses_var(x) => Some(Expr::Neg(r.clone())),
        _ => None,
    }
}

fn inside_abs(e: &Expr) -> Option<&Expr> {
    match e {
        Expr::Call(Func::Abs, v) if v.len() == 1 => v.first(),
        _ => None,
    }
}

/// 条件 `premise` の近づき方。`d` は ∃ の文字
fn way(premise: &Formula, x: &str, d: &str) -> Option<Way> {
    let Formula::Chain(c) = premise else { return None };
    let (items, _) = rising(c)?;
    let is = |e: &Expr, name: &str| matches!(e, Expr::Var(v) if v == name);
    let zero = |e: &Expr| matches!(e, Expr::Num(v) if *v == 0.0);
    let strict = |k: usize| matches!(c.rels[if matches!(c.rels[0], Rel::Lt | Rel::Le) { k } else { c.rels.len() - 1 - k }], Rel::Lt | Rel::Gt);
    let forward = |e: &Expr| matches!(e, Expr::Bin(BinOp::Sub, _, r) if is(r, x));
    match items.as_slice() {
        // M < x
        [m, v] if is(m, d) && is(v, x) => Some(Way { to: None, side: 1, at: false }),
        // x < −M
        [v, Expr::Neg(m)] if is(m, d) && is(v, x) => Some(Way { to: None, side: -1, at: false }),
        // |x − a| < δ
        [v, m] if is(m, d) => Some(Way { to: Some(center(inside_abs(v)?, x)?), side: 0, at: true }),
        // 0 < |x − a| < δ・0 < x − a < δ
        [z, v, m] if zero(z) && is(m, d) && strict(0) => match inside_abs(v) {
            Some(u) => Some(Way { to: Some(center(u, x)?), side: 0, at: false }),
            None => Some(Way { to: Some(center(v, x)?), side: if forward(v) { -1 } else { 1 }, at: false }),
        },
        // a < x < a + δ
        [a, v, Expr::Bin(BinOp::Add, b, m)] if is(v, x) && is(m, d) && a == &**b && strict(0) && !a.uses_var(x) => Some(Way { to: Some(a.clone()), side: 1, at: false }),
        // a − δ < x < a・−δ < x < 0
        [Expr::Bin(BinOp::Sub, b, m), v, a] if is(v, x) && is(m, d) && a == &**b && strict(1) && !a.uses_var(x) => Some(Way { to: Some(a.clone()), side: -1, at: false }),
        [Expr::Neg(m), v, z] if is(m, d) && zero(z) && strict(1) => Some(Way { to: Some(center(v, x)?), side: if forward(v) { 1 } else { -1 }, at: false }),
        _ => None,
    }
}

/// 結びの式と、$\infty$ への文か
fn goal<'a>(f: &'a Formula, e: &str) -> Option<(&'a Expr, bool)> {
    let Formula::Chain(c) = f else { return None };
    let ([l, r], [rel]) = (c.exprs.as_slice(), c.rels.as_slice()) else { return None };
    let (small, large) = match rel {
        Rel::Lt | Rel::Le => (l, r),
        Rel::Gt | Rel::Ge => (r, l),
        Rel::Eq => return None,
    };
    let is = |v: &Expr| matches!(v, Expr::Var(n) if n == e);
    if is(large) {
        return Some((inside_abs(small)?, false));
    }
    (is(small) && !large.uses_var(e)).then_some((large, true))
}

fn zero(t: &Term) -> Option<bool> {
    match values::real_sign(t) {
        Some(s) => Some(s == 0),
        None => ball::is_zero(t, &mut Vec::new()),
    }
}

/// 肩に文字のあるべき $(1+\frac1n)^n$ を含むか（代数の道では長くかかる）
pub(super) fn powers(f: &Formula) -> bool {
    let found = std::cell::Cell::new(false);
    let _ = f.rewrite_exprs(&|e| {
        if let Expr::Bin(BinOp::Pow, _, p) = e {
            let mut v = Vec::new();
            p.collect_vars(&mut v);
            found.set(found.get() || !v.is_empty());
        }
        None
    });
    found.get()
}

/// $|v|$ より小さい、きりのよい正の数（1 か、10 のべき）
fn below(v: &Term) -> Option<f64> {
    let size = ball::value(v, 64).ok()?.to_f64().0.abs();
    [1.0, 0.1, 0.01, 0.001, 0.0001, 1e-5, 1e-6].into_iter().find(|b| *b < 0.999 * size)
}

/// 部分和 $\sum_{k=1}^n$ の残る式の、$n\to\infty$ の極限（級数の値で）
pub(super) fn series(e: &Expr, n: &str, params: &Params) -> Option<Lim> {
    use crate::limits_state::{eval, State};
    let held = Expr::Binder { op: "lim".into(), var: n.into(), args: vec![Expr::Num(f64::INFINITY)], body: Box::new(e.clone()) };
    match eval::of_expr(&held, params, eval::LIGHT_WORK).0.ok()? {
        State::Value(v) => Some(Lim::Value(v)),
        State::Infinite(up) => Some(if up { Lim::PlusInf } else { Lim::MinusInf }),
        _ => None,
    }
}

pub(super) fn decide(f: &Formula, params: &Params) -> Option<Answer> {
    let Formula::Quant { exists: false, var: e, range: outer, body } = f else { return None };
    let Formula::Quant { exists: true, var: d, range: near, body } = &**body else { return None };
    let Formula::Quant { exists: false, var: x, range: moving, body } = &**body else { return None };
    let whole = matches!(near.as_deref(), Some(SetE::Numbers('ℕ' | 'ℤ')));
    let (way, end) = match &**body {
        Formula::Implies(premise, end) if matches!(moving.as_deref(), None | Some(SetE::Numbers('ℝ'))) || whole && matches!(moving.as_deref(), Some(SetE::Numbers('ℤ' | 'ℕ'))) => {
            let way = way(premise, x, d)?;
            if !positive(near.as_deref(), way.to.is_none()) || whole != moving.as_deref().is_some_and(|r| matches!(r, SetE::Numbers('ℤ' | 'ℕ'))) {
                return None;
            }
            (way, &**end)
        }
        end if whole && moving.as_deref().is_some_and(|r| super::tails::from(r, d)) => (Way { to: None, side: 1, at: false }, end),
        _ => return None,
    };
    let (g, far) = goal(end, e)?;
    if !positive(outer.as_deref(), far) || g.uses_var(e) || g.uses_var(d) {
        return None;
    }
    let defs = crate::expand::current_defs();
    let mut c = Converter::new(&defs, params);
    let own = vec![(x.clone(), Term::Sym(x.clone()))];
    let written = g;
    let g = c.term_with(own, written).ok();
    let point = match &way.to {
        Some(a) if a.uses_var(e) || a.uses_var(d) => return None,
        Some(a) => Point::Finite(c.term(a).ok()?),
        None if way.side > 0 => Point::PlusInf,
        None => Point::MinusInf,
    };
    let side = if way.to.is_some() { way.side } else { 0 };
    // 反例の ε は、極限の大きさより小さい数（K は、極限より大きい数）
    let found = g.and_then(|g| limit(&g, x, &point, side).ok()).or_else(|| if whole && way.to.is_none() && way.side > 0 { series(written, x, params) } else { None })?;
    let (truth, bound) = match (found, far) {
        (Lim::Value(v), false) => match &point {
            _ if !zero(&v)? => (false, Some(below(&v)?)),
            // 点そのものも条件に入る: g(a) も 0。g(a) が決まらなければ（0/0 など）答えない
            Point::Finite(_) if way.at => {
                let a = way.to.as_ref()?;
                let there = c.term(&written.substitute(&|v| (v == x.as_str()).then(|| a.clone()))).ok()?;
                if zero(&there)? { (true, None) } else { (false, Some(below(&there)?)) }
            }
            _ => (true, None),
        },
        (Lim::PlusInf, true) => (true, None),
        (Lim::Value(v), true) => (false, Some((ball::value(&v, 64).ok()?.to_f64().0.floor() + 1.0).max(1.0))),
        _ => (false, Some(1.0)),
    };
    crate::expand::add_note("極限の定義の文なので、極限の値で決めました");
    Some(Answer::Known(truth, bound.map(|v| (e.clone(), format!("= {v}"))).into_iter().collect()))
}
