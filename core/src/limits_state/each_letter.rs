//! $\forall a\in A$ の付いた等式で、文字を残したままの値の要るもの。
//!
//! - **極限**（[`limits`]）: $\lim_{n\to\infty}\arctan nx$ のように、主な項の符号で値が変わるもの。値の変わりうる x（[`exceptions::points`]）で
//!   範囲を分け、その間では $\arctan u$（$u\to\pm\infty$）を $\pm\frac\pi2$ に近づく有界な量として扱う。右辺の場合分け・$\operatorname{sgn}$ の境目でも分ける
//! - **積分**（[`integrals`]）: $\forall a>0\ \int_0^\infty\frac{\sin ax}xdx=\frac\pi2$・$\forall r>0\ \iint_{x^2+y^2\le r^2}f=\cdots$。
//!   文字の符号だけを使って両辺を文字の式にし、差が恒等的に 0 なら真。範囲の中の点で、値を入れて計算した両辺が違えば偽

use super::cases::{between, Range};
use super::pointwise::{ends, inner, meeting, order, span, End, LETTER};
use super::{exceptions, State};
use crate::eval::Params;
use crate::exact::assume::{interval_props, Props, Sign};
use crate::exact::convert::Converter;
use crate::exact::diff::subst_checked;
use crate::exact::limit::{limit, Lim, Point};
use crate::exact::term::{add, mul, neg, pow, sub, Atom, Term};
use crate::functions::Func;
use crate::parser::{BinOp, Chain, Expr, Formula, Rel, SetE};
use std::cell::{Cell, RefCell};
use std::cmp::Ordering;

/// 行の答えの文。この形でないか、決まらなければ None
pub(super) fn answer(source: &str, params: &Params) -> Option<String> {
    if !source.trim_start().starts_with("@forall(") {
        return None;
    }
    let written = ["@lim(", "@seqlim(", "@int(", "@intset("].iter().any(|m| source.contains(m));
    if !written && !source.contains('=') {
        return None;
    }
    let f = crate::parser::parse_formula(source, &crate::expand::names()).ok()?;
    // 積分で決めた関数の値 F(s) は、その積分に開いて
    let f = match crate::judge::unfolds::functions(&f, params) {
        Some(g) => g,
        None if written => f,
        None => return None,
    };
    crate::expand::isolated(|| limits(&f, params).or_else(|| integrals(&f, params)))
}

fn chain_of(f: &Formula) -> Option<(&Expr, &Expr)> {
    let Formula::Chain(c) = f else { return None };
    match (c.exprs.as_slice(), c.rels.as_slice()) {
        ([l, r], [Rel::Eq]) => Some((l, r)),
        _ => None,
    }
}

// ---------------------------------------------------------------- 極限

/// $n\to\infty$ の極限 `whole`（[`LETTER`] を含む）の、集合の中の値の範囲。間の値は文字の式
pub(super) fn by_signs(whole: &Expr, lo: &End, hi: &End, params: &Params) -> Option<Vec<Range>> {
    let Expr::Binder { op, args, .. } = whole else { return None };
    if !matches!(op.as_str(), "lim" | "seqlim") || !matches!(args.as_slice(), [to] if to.infinity_sign() == Some(1)) {
        return None;
    }
    let defs = crate::expand::current_defs();
    let mut at = Vec::new();
    for p in exceptions::points(whole, &span(lo, hi)?, params)? {
        at.push(Converter::new(&defs, params).with_letters(&[], &[], &p).ok()?);
    }
    crate::exact::definite::sort_exact(&mut at).ok()?;
    let mut out = Vec::new();
    let mut left = lo.clone();
    let gap = |a: &End, b: &End, out: &mut Vec<Range>| -> Option<()> {
        let open = |e: &End| e.as_ref().map(|e| (e.0.clone(), false));
        let samples = between(a.as_ref().map(|e| &e.0), b.as_ref().map(|e| &e.0)).ok()?;
        let v = between_values(whole, &samples, params)?;
        out.push(Range { lo: if a == lo { a.clone() } else { open(a) }, hi: if b == hi { b.clone() } else { open(b) }, state: Some(State::Value(v)) });
        Some(())
    };
    for p in &at {
        let here = Some((p.clone(), true));
        // 端と重なる点
        let first = left.as_ref().map(|e| order(&e.0, p)).map_or(Some(Ordering::Less), |o| o)?;
        if first == Ordering::Greater {
            continue;
        }
        if first == Ordering::Less {
            gap(&left, &Some((p.clone(), false)), &mut out)?;
        }
        out.push(Range { lo: here.clone(), hi: here.clone(), state: Some(exceptions::state_at(whole, &crate::judge::closed::expr(p)?, params)?) });
        left = Some((p.clone(), false));
    }
    let done = match (&left, hi) {
        (Some(a), Some(b)) => order(&a.0, &b.0)? != Ordering::Less,
        _ => false,
    };
    if !done {
        gap(&left, hi, &mut out)?;
    }
    Some(out)
}

/// 例外の点の無い範囲での、文字の式のままの極限。範囲の 2 点で、値を入れて求めた極限と同じことも確かめる
fn between_values(whole: &Expr, samples: &[Term; 2], params: &Params) -> Option<Term> {
    let Expr::Binder { var, body, .. } = whole else { return None };
    let defs = crate::expand::current_defs();
    let work = || -> Option<Term> {
        let t = Converter::new(&defs, params).with_letters(&[LETTER.to_string(), var.clone()], &[], body).ok()?;
        let direction = |u: &Term| {
            let at = subst_checked(u, LETTER, &samples[0]).ok()?;
            match limit(&at, var, &Point::PlusInf, 0).ok()? {
                Lim::PlusInf => Some(1),
                Lim::MinusInf => Some(-1),
                Lim::Value(_) => None,
            }
        };
        // $\arctan u=\pm\frac\pi2-\arctan\frac1u$ と書いて、そのまま（$n\left(\frac\pi2-\arctan nx\right)$ も）
        let opened = replaced(&t, &|f| {
            let Term::Fn(Func::Atan, u) = f else { return None };
            let up = direction(u.first()?)?;
            let rest = crate::exact::term::call(Func::Atan, vec![pow(u[0].clone(), Term::int(-1))]);
            Some(sub(mul(vec![Term::rat(up, 2), Term::Atom(Atom::Pi)]), rest))
        });
        if let Ok(Lim::Value(v)) = limit(&crate::exact::commands::expand(&opened), var, &Point::PlusInf, 0) {
            return Some(v);
        }
        // 限りなく大きくなる u の arctan u・tanh u・erf u は、行き先の決まった有界な量
        let goals: RefCell<Vec<Term>> = RefCell::default();
        let held = replaced(&t, &|f| {
            let Term::Fn(g @ (Func::Atan | Func::Tanh | Func::Erf), u) = f else { return None };
            let up = direction(u.first()?)?;
            let goal = if *g == Func::Atan { mul(vec![Term::rat(up, 2), Term::Atom(Atom::Pi)]) } else { Term::int(up) };
            let mut goals = goals.borrow_mut();
            goals.push(goal);
            Some(Term::Sym(format!("#f{}", goals.len() - 1)))
        });
        let goals = goals.into_inner();
        let opened = crate::exact::commands::expand(&held);
        let parts = if let Term::Add(v) = opened { v } else { vec![opened] };
        let mut out = Vec::new();
        for p in parts {
            let factors = if let Term::Mul(v) = p { v } else { vec![p] };
            let (mut known, mut rest) = (Vec::new(), Vec::new());
            for f in factors {
                let own = |t: &Term| if let Term::Sym(s) = t { s.strip_prefix("#f").and_then(|k| k.parse::<usize>().ok()).and_then(|k| goals.get(k)).cloned() } else { None };
                match &f {
                    Term::Pow(b, e) if own(b).is_some() && e.as_rat().is_some_and(|q| q.is_int() && crate::exact::num::sign(q) > 0) => known.push(pow(own(b)?, (**e).clone())),
                    f => match own(f) {
                        Some(g) => known.push(g),
                        None => rest.push(f.clone()),
                    },
                }
            }
            let rest = mul(rest);
            // 残りも有限の値に近づくときだけ、極限の積（0 × ∞ の形は断る）
            if (0..goals.len()).any(|k| crate::exact::circle::uses(&rest, &format!("#f{k}"))) {
                return None;
            }
            let Lim::Value(v) = limit(&rest, var, &Point::PlusInf, 0).ok()? else { return None };
            known.push(v);
            out.push(mul(known));
        }
        Some(crate::exact::commands::expand(&add(out)))
    };
    let v = crate::exact::with_work_limit(crate::exact::DEFAULT_WORK / 5, work).0?;
    let same = |at: &Term| -> Option<bool> {
        let State::Value(w) = exceptions::state_at(whole, &crate::judge::closed::expr(at)?, params)? else { return None };
        super::same_value(&subst_checked(&v, LETTER, at).ok()?, &w)
    };
    samples.iter().all(|at| same(at) == Some(true)).then_some(v)
}

fn replaced(t: &Term, f: &dyn Fn(&Term) -> Option<Term>) -> Term {
    if let Some(n) = f(t) {
        return n;
    }
    match t {
        Term::Add(v) => add(v.iter().map(|t| replaced(t, f)).collect()),
        Term::Mul(v) => mul(v.iter().map(|t| replaced(t, f)).collect()),
        Term::Pow(b, e) => pow(replaced(b, f), replaced(e, f)),
        t => t.clone(),
    }
}

/// 場合分けの辺の（条件, 値）。$\operatorname{sgn}u$・$\lvert u\rvert$ を含む式は、$u$ の符号で 3 つに
fn branches(e: &Expr) -> Option<Vec<(Vec<Expr>, Expr)>> {
    if let Expr::Op { op, args } = e {
        if op == "cases" {
            return args.iter().map(|a| match a {
                Expr::Op { op, args } if op == "case" => args.split_first().map(|(v, c)| (c.to_vec(), v.clone())),
                _ => None,
            }).collect();
        }
    }
    let inside = RefCell::new(None);
    e.rewrite(&|x| {
        if let Expr::Call(Func::Sign | Func::Abs, v) = x {
            inside.borrow_mut().get_or_insert_with(|| v[0].clone());
        }
        None
    });
    let Some(u) = inside.into_inner() else { return Some(vec![(Vec::new(), e.clone())]) };
    let with = |s: f64, rel: Rel| {
        let v = e.rewrite(&|x| match x {
            Expr::Call(Func::Sign, v) if v[0] == u => Some(Expr::Num(s)),
            Expr::Call(Func::Abs, v) if v[0] == u => Some(if s < 0.0 { Expr::Neg(Box::new(u.clone())) } else { u.clone() }),
            _ => None,
        });
        let cond = crate::parser::rel_of_chain(Chain { exprs: vec![u.clone(), Expr::Num(0.0)], rels: vec![rel], pos: vec![0; 2] });
        (vec![cond], v)
    };
    Some(vec![with(1.0, Rel::Gt), with(0.0, Rel::Eq), with(-1.0, Rel::Lt)])
}

/// $\forall x\in X,\ \lim_{n\to\infty}f_n(x)=g(x)$
fn limits(f: &Formula, params: &Params) -> Option<String> {
    let Formula::Quant { exists: false, var, range, body } = f else { return None };
    let (l, r) = chain_of(body)?;
    let set = range.as_deref().unwrap_or(&SetE::Numbers('ℝ'));
    let (lo, hi) = ends(set, params)?;
    let defs = crate::expand::current_defs();
    let opened = |e: &Expr| crate::views::with_members(&defs, params, e).substitute(&|v| (v == var).then(|| Expr::Var(LETTER.into())));
    let (l, r) = (opened(l), opened(r));
    let is_limit = |e: &Expr| matches!(e, Expr::Binder { op, .. } if matches!(op.as_str(), "lim" | "seqlim"));
    let (whole, other, swapped) = match (is_limit(&l), is_limit(&r)) {
        (true, false) if !super::eval::endless(&r) => (&l, &r, false),
        (false, true) if !super::eval::endless(&l) => (&r, &l, true),
        _ => return None,
    };
    let list = by_signs(whole, &lo, &hi, params)?;
    let sides = branches(other)?;
    let letter = [LETTER.to_string()];
    // 右辺の場合の境目
    let mut cuts: Vec<Term> = list.iter().flat_map(|r| [&r.lo, &r.hi]).flatten().map(|e| e.0.clone()).collect();
    for cond in sides.iter().flat_map(|b| &b.0) {
        let Expr::Op { op, args } = cond else { return None };
        op.strip_prefix("rel:")?;
        for w in args.windows(2) {
            let gap = Expr::Bin(BinOp::Sub, Box::new(w[0].clone()), Box::new(w[1].clone()));
            let d = Converter::new(&defs, params).with_letters(&letter, &[], &gap).ok()?;
            super::cases::roots(&crate::exact::commands::expand(&d), 0, LETTER, &mut cuts).ok()?;
        }
    }
    crate::exact::definite::sort_exact(&mut cuts).ok()?;
    cuts.dedup();
    // 境目の点と、その間
    let mut cells: Vec<(End, End)> = Vec::new();
    for k in 0..=cuts.len() {
        let before = k.checked_sub(1).map(|i| (cuts[i].clone(), false));
        if let Some((p, _)) = &before {
            cells.push((Some((p.clone(), true)), Some((p.clone(), true))));
        }
        cells.push((before, cuts.get(k).map(|t| (t.clone(), false))));
    }
    let name = crate::expand::screen_name(var);
    for (a, b) in cells {
        let point = matches!((&a, &b), (Some(p), Some(q)) if p.1 && q.1);
        let cell = Range { lo: a.clone(), hi: b.clone(), state: None };
        let Some(at) = meeting(&cell, &lo, &hi).ok()? else { continue };
        let range = list.iter().find(|r| r.contains(&at))?;
        let mut chosen = None;
        for (conds, v) in &sides {
            let mut c = Converter::new(&defs, params);
            let old = c.hold(LETTER, at.clone(), Props::NONE);
            let all = conds.iter().map(|x| c.condition(x).ok().flatten()).collect::<Option<Vec<_>>>();
            c.release(LETTER, old);
            if all?.into_iter().all(|t| t) {
                chosen = Some(v);
                break;
            }
        }
        let told = |v: String, right: String| {
            let [a, b] = if swapped { [right, v] } else { [v, right] };
            Some(format!("成り立たない（偽）。反例: {name} = {}（左 {a}、右 {b}）", super::number(&at)))
        };
        let state = range.state.as_ref()?;
        let g = chosen?;
        let right = exceptions::state_at(g, &crate::judge::closed::expr(&at)?, params);
        let Some(State::Value(right)) = right else { return None };
        let State::Value(v) = state else {
            return matches!(state, State::Infinite(_) | State::Oscillates | State::Cancels | State::Sides(..)).then(|| told(state.told(), super::number(&right)))?;
        };
        let here = subst_checked(v, LETTER, &at).ok()?;
        if super::same_value(&here, &right)? {
            if !point {
                // 1 点だけでなく、間の全部で同じ式で、右辺に値の無い所が無いこと
                let (a, b) = (inner(&a, &lo, true)?, inner(&b, &hi, false)?);
                let g_term = Converter::new(&defs, params).with_letters(&letter, &[], g).ok()?;
                let gap = sub(v.clone(), g_term);
                if !gap.is_zero() && !crate::exact::vanish::vanishes(&gap) {
                    return None;
                }
                if !exceptions::gaps(g, &span(&a, &b)?, params)?.is_empty() {
                    return None;
                }
            }
            continue;
        }
        return told(super::number(&here), super::number(&right));
    }
    Some(format!("成り立つ（真）。{}どの {name} でも", if range.is_some() { "範囲の" } else { "" }))
}

// ---------------------------------------------------------------- 積分

/// 文字の範囲（文字・端・自然数の文字か）
pub(super) struct Letter {
    pub name: String,
    pub lo: End,
    pub hi: End,
    pub whole: bool,
}

/// $\forall a\in A\ \forall b\in B\ L(a,b)=R(a,b)$ の、文字と両辺
fn parted<'a>(f: &'a Formula, params: &Params) -> Option<(Vec<Letter>, &'a Expr, &'a Expr)> {
    let mut letters: Vec<Letter> = Vec::new();
    let mut now = f;
    while let Formula::Quant { exists: false, var, range, body } = now {
        let range = range.as_deref().unwrap_or(&SetE::Numbers('ℝ'));
        let whole = matches!(range, SetE::Numbers('ℕ'));
        let (lo, hi) = if whole { (Some((Term::one(), true)), None) } else { ends(range, params)? };
        if letters.iter().any(|l| l.name == *var) {
            return None;
        }
        letters.push(Letter { name: var.clone(), lo, hi, whole });
        now = body;
    }
    let (l, r) = chain_of(now)?;
    (!letters.is_empty() && letters.len() <= 4).then_some((letters, l, r))
}

/// [`parted`] の文（積分を含む）の答え
fn integrals(f: &Formula, params: &Params) -> Option<String> {
    let (letters, l, r) = parted(f, params)?;
    if let Some(told) = over_letters(&letters, l, r, params) {
        return Some(told);
    }
    // 0 をまたぐ範囲は、負・0・正に分けて
    let [one] = letters.as_slice() else { return None };
    let zero = Some((Term::zero(), false));
    let here = Range { lo: Some((Term::zero(), true)), hi: Some((Term::zero(), true)), state: None };
    meeting(&here, &one.lo, &one.hi).ok()??;
    let yes = |t: &String| t.starts_with("成り立つ（真）");
    let half = |lo: End, hi: End| over_letters(&[Letter { name: one.name.clone(), lo, hi, whole: false }], l, r, params).filter(yes);
    // 負の側は、文字の符号を替えて正の側に（大きさの文字 r の 2 乗だけの領域）
    let turned = |e: &Expr| e.substitute(&|v| (v == one.name).then(|| Expr::Neg(Box::new(Expr::Var(v.into())))));
    let flipped = |e: &End| e.as_ref().map(|(t, shut)| (neg(t.clone()), *shut));
    let below_zero = || {
        let side = Letter { name: one.name.clone(), lo: zero.clone(), hi: flipped(&one.lo), whole: false };
        half(one.lo.clone(), zero.clone()).or_else(|| over_letters(&[side], &turned(l), &turned(r), params).filter(yes))
    };
    let below = matches!(&one.lo, Some((t, _)) if t.is_zero());
    let above = matches!(&one.hi, Some((t, _)) if t.is_zero());
    let left = if below { None } else { Some(below_zero()?) };
    let right = if above { None } else { Some(half(zero.clone(), one.hi.clone())?) };
    let defs = crate::expand::current_defs();
    let at_zero = |e: &Expr| {
        let e = crate::views::with_members(&defs, params, e).substitute(&|v| (v == one.name).then_some(Expr::Num(0.0)));
        match super::eval::of_expr(&e, params, super::eval::WORK).0 {
            Ok(State::Value(v)) if v.is_number() => Some(v),
            _ => None,
        }
    };
    (super::same_value(&at_zero(l)?, &at_zero(r)?) == Some(true)).then(|| right.or(left))?
}

/// 文字の範囲から分かる性質
fn props_of(letters: &[Letter]) -> Vec<Props> {
    let sign = |e: &End, far: Sign| match e {
        None => far,
        Some((t, _)) => match crate::exact::values::real_sign(t) {
            Some(1) => Sign::Pos,
            Some(-1) => Sign::Neg,
            Some(_) => Sign::Zero,
            None => Sign::Unknown,
        },
    };
    letters.iter().map(|l| {
        let p = interval_props(sign(&l.lo, Sign::Neg), sign(&l.hi, Sign::Pos));
        // 0 が端で、端が開いていれば 0 でない
        let open = |e: &End| matches!(e, Some((t, false)) if t.is_zero());
        let p = if open(&l.lo) || open(&l.hi) { p | Props::NONZERO } else { p };
        if l.whole { p | Props::INTEGER } else { p }
    }).collect()
}

/// 積分がどれも公式（[`super::families::closed`]）で文字の式になる等式で、真と示せるか。番号を 1 つずつ入れる長い道より先に見る
pub(crate) fn shown(f: &Formula, params: &Params) -> bool {
    let Some((letters, l, r)) = parted(f, params) else { return false };
    let defs = crate::expand::current_defs();
    let props = props_of(&letters);
    let (some, all) = (Cell::new(false), Cell::new(true));
    for e in [l, r] {
        crate::views::with_members(&defs, params, e).rewrite(&|x| {
            if matches!(x, Expr::Binder { op, .. } if op == "int") {
                some.set(true);
                all.set(all.get() && super::families::closed(x, &letters, &props, params).is_some());
                return Some(Expr::Num(0.0));
            }
            None
        });
    }
    some.get() && all.get() && crate::judge::holes::decide(f, params).is_none() && over_letters(&letters, l, r, params).is_some_and(|t| t.starts_with("成り立つ（真）"))
}

/// 範囲の中の文字の値で、積分の発散する組と、その辺の番号。式の計算は、端の間の極を見ない
/// （$\int_a^b\frac{dx}{x^2}=\frac1a-\frac1b$ は、$a<0<b$ で成り立たない）ので、端が離れた組・中身の数をはさむ組を試す
fn divergent(letters: &[Letter], sides: [&Expr; 2], params: &Params) -> Option<(String, usize)> {
    // 多重積分・領域の積分は、端の間の極よりも計算の重さのほうが問題になる
    let nested = Cell::new(false);
    for e in sides {
        e.rewrite(&|x| {
            let inner = |b: &Expr| {
                let hit = Cell::new(false);
                b.rewrite(&|y| {
                    hit.set(hit.get() || matches!(y, Expr::Binder { op, .. } if op == "int"));
                    None
                });
                hit.get()
            };
            nested.set(nested.get() || matches!(x, Expr::Op { op, .. } if op == "intset") || matches!(x, Expr::Binder { op, body, .. } if op == "int" && inner(body)));
            None
        });
    }
    if nested.get() {
        return None;
    }
    let marks = RefCell::new(vec![0.0]);
    for e in sides {
        e.rewrite(&|x| {
            if let Expr::Num(v) = x {
                let mut m = marks.borrow_mut();
                if v.abs() < 1e3 && !m.contains(v) && m.len() < 4 {
                    m.push(*v);
                }
            }
            None
        });
    }
    let mut tries = vec![-10.0, -1.0, 1.0, 10.0];
    for m in marks.into_inner() {
        for v in [m - 0.5, m + 0.5, -m - 0.5, -m + 0.5] {
            if !tries.contains(&v) {
                tries.push(v);
            }
        }
    }
    let own: Vec<Vec<f64>> = letters.iter().map(|l| {
        let end = |e: &End, far: f64| e.as_ref().map_or(Some(far), |e| crate::complex_rows::number(&e.0).map(|c| c.re));
        let (Some(lo), Some(hi)) = (end(&l.lo, f64::NEG_INFINITY), end(&l.hi, f64::INFINITY)) else { return Vec::new() };
        if l.whole {
            return tries.iter().map(|v| v.round()).filter(|v| lo < *v && *v < hi).collect();
        }
        let mut v: Vec<f64> = tries.iter().copied().filter(|v| lo < *v && *v < hi).collect();
        if lo.is_finite() && hi.is_finite() {
            v.extend([0.125, 0.5, 0.875].map(|t| lo + (hi - lo) * t));
        }
        v
    }).collect();
    let count = own.iter().map(Vec::len).try_fold(1usize, usize::checked_mul)?;
    // 組が多いときは、とびとびに
    const MOST: usize = 160;
    let step = count.div_ceil(MOST).max(1);
    (0..count).step_by(if step > 1 { step | 1 } else { 1 }).find_map(|k| {
        let mut k = k;
        let at: Vec<(&str, f64)> = letters.iter().zip(&own).map(|(l, v)| {
            let x = v[k % v.len()];
            k /= v.len();
            (l.name.as_str(), x)
        }).collect();
        let side = sides.iter().position(|e| {
            let put = e.substitute(&|n| at.iter().find(|a| a.0 == n).map(|a| Expr::Num(a.1)));
            matches!(crate::expand::isolated(|| crate::expand::expand(&put, params)), Err(why) if why.contains("発散します"))
        })?;
        let told = at.iter().map(|(n, v)| format!("{} = {v}", crate::expand::screen_name(n))).collect::<Vec<_>>().join("、");
        Some((told, side + 1))
    })
}

/// 文字の符号だけを使った、両辺の比べ
fn over_letters(letters: &[Letter], l: &Expr, r: &Expr, params: &Params) -> Option<String> {
    let defs = crate::expand::current_defs();
    let [l, r] = [l, r].map(|e| crate::views::with_members(&defs, params, e));
    let holds = |e: &Expr| {
        let found = Cell::new(false);
        e.rewrite(&|x| {
            found.set(found.get() || matches!(x, Expr::Binder { op, .. } if op == "int") || matches!(x, Expr::Op { op, .. } if op == "intset"));
            None
        });
        found.get()
    };
    if !holds(&l) && !holds(&r) {
        return None;
    }
    let used = |e: &Expr| letters.iter().all(|l| !e.uses_var(&l.name));
    if used(&l) && used(&r) {
        return None;
    }
    let props = props_of(letters);
    let far = |e: &End, p: Point| e.as_ref().map_or(p, |e| Point::Finite(e.0.clone()));
    let ranges: Vec<_> = letters.iter().map(|l| crate::exact::multiple::Step::Range(l.name.clone(), far(&l.lo, Point::MinusInf), far(&l.hi, Point::PlusInf))).collect();
    let term = |e: &Expr| -> Option<Term> {
        let mut c = Converter::new(&defs, params);
        for (l, p) in letters.iter().zip(&props) {
            c.hold(&l.name, Term::Sym(l.name.clone()), *p);
        }
        // ガンマ・ベータ・累乗の形と、正の文字の相似変換は、公式で
        let values: RefCell<Vec<(String, Term)>> = RefCell::default();
        let turned = Cell::new(false);
        let opened = e.rewrite(&|x| {
            if let Some(v) = super::families::closed(x, letters, &props, params) {
                let mut all = values.borrow_mut();
                let name = format!("#family{}", all.len());
                all.push((name.clone(), v));
                return Some(Expr::Var(name));
            }
            // 領域の積分は、文字を 1 つずつ外へ（残らなければ、数の領域）
            if matches!(x, Expr::Op { op, .. } if op == "intset") {
                let mut now = x.clone();
                let mut front: Vec<Expr> = Vec::new();
                for (l, _) in letters.iter().zip(&props).filter(|(l, p)| p.has(Props::POSITIVE) && x.uses_var(&l.name)) {
                    let Expr::Bin(BinOp::Mul, size, rest) = super::families::stretched(&now, &l.name, letters, &props, params)? else { return None };
                    front.push(*size);
                    now = *rest;
                }
                if front.is_empty() || letters.iter().any(|l| now.uses_var(&l.name)) {
                    return None;
                }
                turned.set(true);
                return Some(front.into_iter().fold(now, |e, f| Expr::Bin(BinOp::Mul, Box::new(f), Box::new(e))));
            }
            let mut now = x.clone();
            for (l, _) in letters.iter().zip(&props).filter(|(_, p)| p.has(Props::REAL)) {
                now = super::families::shifted(&now, &l.name, letters, &props, params).unwrap_or(now);
            }
            let moved = now != *x;
            let out = letters.iter().zip(&props).filter(|(_, p)| p.has(Props::POSITIVE)).find_map(|(l, _)| super::families::scaled(&now, &l.name, letters, &props, params));
            let out = out.or(moved.then_some(now))?;
            turned.set(true);
            Some(out)
        });
        let values = values.into_inner();
        if turned.get() || !values.is_empty() {
            let v = crate::exact::multiple::with_outer(&ranges, || c.term_with(values, &opened)).ok();
            if v.is_some() {
                return v;
            }
        }
        // 中の積分の答えは、範囲の中の数を文字に入れて確かめる
        let first = crate::exact::multiple::with_outer(&ranges, || c.term(e)).ok();
        if first.is_some() {
            return first;
        }
        // 大きさの文字のある領域は、相似変換で
        let regions: RefCell<Vec<(String, Term)>> = RefCell::default();
        let failed = Cell::new(false);
        let c = RefCell::new(c);
        let rest = e.rewrite(&|x| {
            if !matches!(x, Expr::Op { op, .. } if op == "intset") {
                return None;
            }
            let value = letters.iter().zip(&props).filter(|(l, p)| p.has(Props::POSITIVE) && x.uses_var(&l.name)).find_map(|(l, _)| crate::exact::limit_methods::by_scaling(&mut c.borrow_mut(), &l.name, x)?.exact);
            let Some(v) = value else {
                failed.set(true);
                return None;
            };
            let mut all = regions.borrow_mut();
            let name = format!("#region{}", all.len());
            all.push((name.clone(), v));
            Some(Expr::Var(name))
        });
        let regions = regions.into_inner();
        if failed.get() || regions.is_empty() {
            return None;
        }
        let mut c = c.into_inner();
        crate::exact::multiple::with_outer(&ranges, || c.term_with(regions, &rest)).ok()
    };
    let numbers = |e: &Expr, at: &[(String, Term)]| -> Option<Term> {
        let e = at.iter().try_fold(e.clone(), |e, (n, v)| crate::judge::closed::expr(v).map(|p| e.substitute(&|w| (w == n).then(|| p.clone()))))?;
        match super::eval::of_expr(&e, params, super::eval::WORK).0 {
            Ok(State::Value(v)) if v.is_number() => Some(v),
            _ => None,
        }
    };
    // 範囲の中の点を 2 つ（端の入る範囲は端も）
    let mut points: Vec<Vec<(String, Term)>> = vec![Vec::new(), Vec::new()];
    for l in letters {
        let two = if l.whole { [Term::int(2), Term::int(3)] } else { between(l.lo.as_ref().map(|e| &e.0), l.hi.as_ref().map(|e| &e.0)).ok()? };
        points.iter_mut().zip(two).for_each(|(p, v)| p.push((l.name.clone(), v)));
    }
    if let [l] = letters {
        points.extend([&l.lo, &l.hi].into_iter().flatten().filter(|e| e.1).map(|e| vec![(l.name.clone(), e.0.clone())]));
        // 範囲の中の 0
        let zero = Term::zero();
        let here = Range { lo: Some((zero.clone(), true)), hi: Some((zero.clone(), true)), state: None };
        if matches!(meeting(&here, &l.lo, &l.hi), Ok(Some(_))) {
            points.push(vec![(l.name.clone(), zero)]);
        }
    }
    let mut agreed = true;
    for at in &points {
        let (Some(a), Some(b)) = (numbers(&l, at), numbers(&r, at)) else {
            agreed = false;
            continue;
        };
        if super::apart(&sub(a.clone(), b.clone())).is_some() {
            let told = at.iter().map(|(n, v)| format!("{} = {}", crate::expand::screen_name(n), super::number(v))).collect::<Vec<_>>().join("、");
            return Some(format!("成り立たない（偽）。反例: {told}（左 {}、右 {}）", super::number(&a), super::number(&b)));
        }
        agreed &= super::same_value(&a, &b) == Some(true);
    }
    // 文字の符号だけから、文字の式で。符号の決まらない範囲（0 をまたぐ）は、点の確かめだけでは言わない
    let (p, q) = crate::exact::with_work_limit(crate::exact::DEFAULT_WORK, || Some((term(&l)?, term(&r)?))).0?;
    let gap = add(vec![p, neg(q)]);
    let mut asm = crate::exact::assume::Assumptions::new();
    for (l, p) in letters.iter().zip(&props) {
        asm.set(&l.name, *p);
    }
    let zero = crate::exact::vanish::decide(&crate::exact::commands::expand(&super::families::level(&gap)), &asm, &[], &Params::new());
    if !agreed || !matches!(zero, crate::exact::vanish::Zero::Always(false)) {
        return None;
    }
    if let Some((told, side)) = divergent(letters, [&l, &r], params) {
        return Some(format!("成り立たない（偽）。反例: {told}（この値では、{side} つ目の辺の積分が発散します）"));
    }
    let names = letters.iter().map(|l| crate::expand::screen_name(&l.name)).collect::<Vec<_>>().join("、");
    Some(format!("成り立つ（真）。範囲のどの {names} でも（積分を、{names} を残した式で計算した）"))
}
