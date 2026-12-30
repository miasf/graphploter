//! 文の中の、数で求めるしかない部分を、正確な式に直す。
//!
//! - [`values`]: 変数を含まない無限和・極限・積分 $\sum\frac1{k^2}$・$\lim(1+\frac1n)^n$・$\int_0^\infty e^{-x^2}dx$ は、
//!   厳密値の道（[`crate::exact`]）の値 $\frac{\pi^2}6$・$e$・$\frac{\sqrt\pi}2$ に。厳密値は、別に求めた近似値とも比べる
//! - [`slider`]: 式で書いたスライダー $a=\sqrt2$ は、小数の値でなく、その式の値に
//! - [`sums`]: 端が量化の変数の和 $\sum_{k=1}^{n}\frac1{k(k+1)}$ は、部分分数でたたみ込んで閉じた形 $\frac n{n+1}$ になれば、それに
//!
//! どれも、直せないものはそのまま残す（決められないままになる）

use super::literal;
use crate::eval::{Params, Program};
use crate::exact::num::{self, Int, Rat};
use crate::exact::poly::to_rational;
use crate::exact::term::{Atom, Term};
use crate::exact::{ball, convert::Converter, finite_sum, Budget};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr, Formula, Rel, SetE};
use num_complex::Complex64 as C;
use std::cell::{Cell, RefCell};

/// 厳密値 1 つの仕事の量の上限
const WORK: u64 = 1_500_000;
/// 閉じた形 1 つの仕事の量の上限
const SUM_WORK: u64 = 300_000;
/// 厳密値と近似値の差の許し（近似の側の誤差。大きな規則の誤りを見つけるため）
const AGREE: f64 = 1e-6;
/// 覚えておく値の数
const KEPT: usize = 64;

fn num(v: f64) -> Expr {
    Expr::Num(v)
}

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

/// 厳密値の式を、文の判定が読む式に（数は桁を落とさない）。書けない形なら None
pub(crate) fn expr(t: &Term) -> Option<Expr> {
    let join = |v: &[Term], op: BinOp| -> Option<Expr> {
        let mut parts = v.iter().map(expr);
        let first = parts.next()??;
        parts.try_fold(first, |a, b| Some(bin(op, a, b?)))
    };
    Some(match t {
        Term::Num(q) => literal::written(q),
        Term::Atom(a) => Expr::Const(match a {
            Atom::Pi => Constant::Pi,
            Atom::E => Constant::E,
            Atom::I => Constant::I,
            Atom::EulerGamma => Constant::EulerGamma,
            Atom::Catalan => Constant::Catalan,
        }),
        Term::Sym(s) => Expr::Var(s.clone()),
        Term::Add(v) => join(v, BinOp::Add)?,
        Term::Mul(v) => join(v, BinOp::Mul)?,
        Term::Pow(b, e) => {
            let base = expr(b)?;
            let Some(q) = e.as_rat() else { return Some(bin(BinOp::Pow, base, expr(e)?)) };
            if num::sign(q) < 0 {
                return Some(bin(BinOp::Div, num(1.0), expr(&Term::Pow(b.clone(), Box::new(Term::Num(-q.clone()))))?));
            }
            // e の累乗は指数関数の読みに
            if **b == Term::Atom(Atom::E) || num::as_int(q).is_some() {
                return Some(bin(BinOp::Pow, base, literal::written(q)));
            }
            let n = u32::try_from(q.denominator().clone()).ok()?;
            let root = if n == 2 { Expr::Call(Func::Sqrt, vec![base]) } else { Expr::Call(Func::Surd, vec![base, num(f64::from(n))]) };
            if *q.numerator() == Int::ONE { root } else { bin(BinOp::Pow, root, literal::whole(q.numerator())) }
        }
        Term::Fn(f, args) if !f.names().is_empty() => Expr::Call(*f, args.iter().map(expr).collect::<Option<_>>()?),
        _ => return None,
    })
}

/// 文字の無い式の、正確な値の式（$\cos\frac\pi3=\frac12$）
pub(super) fn exact_number(e: &Expr, params: &Params) -> Option<Expr> {
    let defs = crate::expand::current_defs();
    let t = crate::exact::with_work_limit(SUM_WORK, || Converter::new(&defs, params).term(e).ok()).0?;
    real(&t)
}

/// 実数の値の式だけを
fn real(t: &Term) -> Option<Expr> {
    let b = ball::value(t, 64).ok()?;
    (t.is_number() && b.is_real()).then(|| expr(t))?
}

/// 式で書いたスライダーの値の式
pub(super) fn slider(name: &str, params: &Params) -> Option<Expr> {
    real(&crate::exact::convert::written_term(name, params)?)
}

/// 近似値でしか求まらない記法か
fn analytic(e: &Expr) -> bool {
    match e {
        Expr::Binder { op, args, .. } => match op.as_str() {
            "int" | "lim" | "seqlim" => true,
            "sum" | "prod" => args.iter().any(|a| a.infinity_sign().is_some()),
            _ => false,
        },
        _ => false,
    }
}

thread_local! {
    /// 求めた値（スライダーを動かす・数を入れてみるたびに求め直さないように）
    static VALUES: RefCell<Vec<(String, Option<Expr>)>> = const { RefCell::new(Vec::new()) };
}

/// 変数を含まない記法 1 つの、正確な値の式
fn value(e: &Expr, params: &Params) -> Option<Expr> {
    let mut vars = Vec::new();
    e.collect_vars(&mut vars);
    let written: Vec<Option<Term>> = vars.iter().map(|v| crate::exact::convert::written_term(v, params)).collect();
    let key = crate::timing::digest(&[&"closed value", e, params, &written, &crate::expand::current_defs()]);
    if let Some(old) = VALUES.with(|m| m.borrow().iter().find(|(k, _)| *k == key).map(|(_, v)| v.clone())) {
        return old;
    }
    // 小数になったスライダーは、元の数が分からない
    let known = vars.iter().zip(&written).all(|(v, w)| w.is_some() || params.get(v).is_none_or(|c| c.im == 0.0 && literal::exact(c.re).is_some()));
    let found = if known { crate::expand::isolated(|| exact_value(e, params)) } else { None };
    VALUES.with(|m| {
        let mut m = m.borrow_mut();
        if m.len() >= KEPT {
            m.remove(0);
        }
        m.push((key, found.clone()));
    });
    found
}

fn exact_value(e: &Expr, params: &Params) -> Option<Expr> {
    let defs = crate::expand::current_defs();
    let t = crate::exact::with_work_limit(WORK, || {
        let t = Converter::new(&defs, params).term(e).ok()?;
        (!crate::exact::exhausted()).then_some(t)
    })
    .0?;
    let out = real(&t)?;
    let (v, _) = ball::value(&t, 64).ok()?.to_f64();
    // 規則を使わない道の値と比べる
    let open = crate::expand::expand(e, params).ok()?;
    let mut near = [C::new(0.0, 0.0)];
    Program::compile_with(&open, &[], params).ok()?.eval_batch(&[], &mut near);
    ((near[0] - v).norm() <= AGREE * (1.0 + v.abs())).then_some(out)
}

/// 文の中で束縛する名前。内包・⋃ のある文は None（束縛の範囲が、読む所によって違う）
fn bound(f: &Formula, out: &mut Vec<String>) -> bool {
    fn plain(s: &SetE) -> bool {
        match s {
            SetE::Numbers(_) | SetE::Finite(_) | SetE::Interval { .. } | SetE::Empty | SetE::Named(_) => true,
            SetE::Union(a, b) | SetE::Inter(a, b) | SetE::Diff(a, b) => plain(a) && plain(b),
            SetE::Product(v) => v.iter().all(plain),
            _ => false,
        }
    }
    match f {
        Formula::True | Formula::False | Formula::Chain(_) | Formula::Ne(..) => true,
        Formula::Not(a) => bound(a, out),
        Formula::And(v) | Formula::Or(v) => v.iter().fold(true, |ok, g| bound(g, out) && ok),
        Formula::Xor(a, b) | Formula::Iff(a, b) | Formula::Implies(a, b) | Formula::Nand(a, b) | Formula::Nor(a, b) => {
            let one = bound(a, out);
            bound(b, out) && one
        }
        Formula::In(_, s) | Formula::Set(s) => plain(s),
        Formula::Quant { var, range, body, .. } => {
            out.push(var.clone());
            let one = range.as_deref().is_none_or(plain);
            bound(body, out) && one
        }
        Formula::Big { .. } => false,
    }
}

/// 変数を含まない無限和・極限・積分を正確な値にした文と、値に使ったスライダー
pub(super) fn values(f: &Formula, params: &Params) -> (Formula, Vec<String>) {
    let mut names = Vec::new();
    let simple = bound(f, &mut names);
    let used = RefCell::new(Vec::new());
    let done = f.rewrite_exprs(&|e| {
        if !analytic(e) {
            return None;
        }
        let mut vars = Vec::new();
        e.collect_vars(&mut vars);
        let free = |v: &String| simple && !names.contains(v) && (params.contains_key(v) || crate::expand::is_defined(v));
        if !vars.iter().all(free) {
            return None;
        }
        let out = value(e, params)?;
        used.borrow_mut().extend(vars.into_iter().filter(|v| params.contains_key(v)));
        Some(out)
    });
    (done, used.into_inner())
}

/// 整数の範囲の、分かっている下の端（ℤ は None を返さず、下の端の無い `None`）。整数の範囲でなければ外側が None
pub(crate) fn whole_from(s: Option<&SetE>) -> Option<Option<i64>> {
    match s? {
        SetE::Numbers('ℕ') => Some(Some(1)),
        SetE::Numbers('ℤ') => Some(None),
        SetE::Named(n) => whole_from(Some(&crate::expand::set_def(n)?)),
        SetE::Inter(a, b) => {
            let low = |s: &SetE| match s {
                SetE::Interval { lo: Expr::Num(v), lo_open, .. } if v.abs() < 1e9 => Some(if *lo_open { v.floor() as i64 + 1 } else { v.ceil() as i64 }),
                _ => None,
            };
            match (whole_from(Some(a)), whole_from(Some(b))) {
                (Some(x), Some(y)) => Some(x.max(y)),
                (Some(x), None) => Some(x.max(low(b))),
                (None, Some(y)) => Some(y.max(low(a))),
                (None, None) => None,
            }
        }
        SetE::Diff(a, _) => whole_from(Some(a)),
        _ => None,
    }
}

/// 端が量化の変数の和を閉じた形にした文。1 つも直せなければ None。
/// `plain` なら多項式の和も（1 次に入るだけの和は帰納法で決まるが、$(\sum k)^2$ のように和の 2 乗があると決まらない）
pub(super) fn sums(f: &Formula, plain: bool, params: &Params) -> Option<Formula> {
    let hit = Cell::new(false);
    let out = with_sums(f, &mut Vec::new(), plain, params, &hit);
    hit.get().then_some(out)
}

/// `whole` は、外側の整数の変数と、その下の端
fn with_sums(f: &Formula, whole: &mut Vec<(String, Option<Option<i64>>)>, plain: bool, params: &Params, hit: &Cell<bool>) -> Formula {
    match f {
        Formula::Quant { exists, var, range, body } => {
            whole.push((var.clone(), whole_from(range.as_deref())));
            let body = Box::new(with_sums(body, whole, plain, params, hit));
            whole.pop();
            Formula::Quant { exists: *exists, var: var.clone(), range: range.clone(), body }
        }
        Formula::Not(a) => Formula::Not(Box::new(with_sums(a, whole, plain, params, hit))),
        Formula::And(v) => Formula::And(v.iter().map(|g| with_sums(g, whole, plain, params, hit)).collect()),
        Formula::Or(v) => Formula::Or(v.iter().map(|g| with_sums(g, whole, plain, params, hit)).collect()),
        Formula::Implies(a, b) => Formula::Implies(Box::new(with_sums(a, whole, plain, params, hit)), Box::new(with_sums(b, whole, plain, params, hit))),
        Formula::Iff(a, b) => Formula::Iff(Box::new(with_sums(a, whole, plain, params, hit)), Box::new(with_sums(b, whole, plain, params, hit))),
        Formula::Chain(_) | Formula::Ne(..) => f.rewrite_exprs(&|e| {
            let open = super::induction::opened(e);
            let done = open.rewrite(&|x| {
                let Expr::Binder { op, var, args, body } = x else { return None };
                let ([lo, hi], "sum") = (&args[..], op.as_str()) else { return None };
                let out = closed_sum(var, lo, hi, body, whole, plain, params)?;
                hit.set(true);
                Some(out)
            });
            Some(done)
        }),
        f => f.clone(),
    }
}

/// $\sum_{k=lo}^{n+d}t(k)$（lo は整数、t は k だけの有理関数）の閉じた形。和が空の番号もあるなら、場合に分ける
fn closed_sum(k: &str, lo: &Expr, hi: &Expr, body: &Expr, whole: &[(String, Option<Option<i64>>)], plain: bool, params: &Params) -> Option<Expr> {
    let from = match lo {
        Expr::Num(v) if v.fract() == 0.0 && v.abs() < 1e6 => *v as i64,
        _ => return None,
    };
    let mut ends = Vec::new();
    hi.collect_vars(&mut ends);
    let [n] = &ends[..] else { return None };
    let least = whole.iter().rev().find(|w| w.0 == *n)?.1?;
    let mut inside = Vec::new();
    body.collect_vars(&mut inside);
    if n == k || inside.iter().any(|v| v != k) {
        return None;
    }
    let defs = crate::expand::current_defs();
    let budget = Budget::new(SUM_WORK);
    let (value, shift) = crate::exact::with_work_limit(SUM_WORK, || {
        let own = |v: &str| vec![(v.to_string(), Term::Sym(v.to_string()))];
        let mut c = Converter::new(&defs, params);
        let t = c.term_with(own(k), body).ok()?;
        let end = c.term_with(own(n), hi).ok()?;
        let shift = crate::exact::term::sub(end.clone(), Term::Sym(n.clone()));
        let shift = i64::try_from(num::as_int(shift.as_rat()?)?).ok()?;
        // `plain` でなければ、分母のある有理関数だけ（多項式・階乗の和は、帰納法で決まる）
        let (_, d) = to_rational(&t, k)?;
        if d.deg() < 1 && !plain || !defined_from(body, k, from, &mut c) {
            return None;
        }
        let out = finite_sum::closed_form_traced(&t, k, &Term::int(from), &end, &budget).ok()?.ok()?;
        out.rules.iter().any(|r| r.contains("記号で確かめた")).then_some((out.value, shift))
    })
    .0?;
    let value = expr(&value)?;
    // 番号がいつも lo − 1 以上なら、閉じた形だけ（lo − 1 では、空の和 0 と同じ値）
    if least.is_some_and(|m| m + shift >= from - 1) {
        return Some(value);
    }
    // n + d ≥ lo − 1 なら閉じた形、ほかは 0
    let above = bin(BinOp::Sub, hi.clone(), num((from - 1) as f64));
    Some(Expr::Call(Func::Piece, vec![num(1.0), num(0.0), above, value, num(0.0), num(0.0), num(0.0)]))
}

/// k = `from` から先の全部の整数で、割る式が 0 にならないか。書いた式の分母を 1 つずつ見る（約分で消える分母も）
pub(super) fn defined_from(e: &Expr, k: &str, from: i64, c: &mut Converter) -> bool {
    let mut all = |v: &[&Expr]| v.iter().all(|x| defined_from(x, k, from, c));
    match e {
        Expr::Num(_) | Expr::Const(_) | Expr::Var(_) => true,
        Expr::Neg(a) => all(&[a]),
        Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => all(&[a, b]),
        Expr::Bin(BinOp::Div, a, b) => all(&[a, b]) && never_zero(b, k, from, c),
        Expr::Bin(BinOp::Pow, a, b) => match (&**b, b.is_minus_one()) {
            (Expr::Num(v), _) if *v >= 0.0 && v.fract() == 0.0 => all(&[a]),
            (Expr::Num(_) | Expr::Neg(_), _) if !b.uses_var(k) => all(&[a]) && never_zero(a, k, from, c),
            _ => false,
        },
        _ => false,
    }
}

/// 整数 k ≥ `from` で 0 にならない多項式（の比）か
fn never_zero(e: &Expr, k: &str, from: i64, c: &mut Converter) -> bool {
    let Ok(t) = c.term_with(vec![(k.to_string(), Term::Sym(k.to_string()))], e) else { return false };
    let Some((p, _)) = to_rational(&t, k) else { return false };
    let Some(top) = p.0.last() else { return false };
    // 根の絶対値は 1 + max|c_i/c_n| 以下（コーシーの上界）
    let size = p.0.iter().map(|x| x.clone() / top.clone()).map(|q| if num::sign(&q) < 0 { -q } else { q }).max().unwrap_or(Rat::ZERO);
    let Some(last) = i64::try_from(size.ceil()).ok().and_then(|v| v.checked_add(2)).filter(|v| *v - from < 20_000) else { return false };
    (from..=last).all(|j| !p.eval(&Rat::from(Int::from(j))).is_zero())
}

/// ∀・∃ の無い、座標を使わない文 $1<2\land\sqrt2<2$ か（つなぐ記号のあるものだけ）
pub(super) fn joined(f: &Formula) -> bool {
    fn atoms(f: &Formula) -> bool {
        match f {
            Formula::Chain(c) => c.rels.iter().all(|r| matches!(r, Rel::Eq | Rel::Lt | Rel::Le | Rel::Gt | Rel::Ge)),
            Formula::Ne(..) | Formula::In(..) => true,
            Formula::Not(a) => atoms(a),
            Formula::And(v) | Formula::Or(v) => v.iter().all(atoms),
            Formula::Xor(a, b) | Formula::Iff(a, b) | Formula::Implies(a, b) | Formula::Nand(a, b) | Formula::Nor(a, b) => atoms(a) && atoms(b),
            _ => false,
        }
    }
    let connective = match f {
        Formula::Not(a) => !matches!(**a, Formula::In(..)),
        Formula::And(_) | Formula::Or(_) | Formula::Xor(..) | Formula::Iff(..) | Formula::Implies(..) | Formula::Nand(..) | Formula::Nor(..) => true,
        _ => false,
    };
    connective && atoms(f)
}
