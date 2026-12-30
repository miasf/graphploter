//! 量化の無い、値どうしの等式のうち、中の関数が積分で決まるもの:
//! $\int_{-\infty}^\infty\lvert f(x)\rvert^2dx=\frac1{2\pi}\int_{-\infty}^\infty\lvert\hat f(\xi)\rvert^2d\xi$（$\hat f(\xi)=\int f(x)e^{-i\xi x}dx$ の行）・$(f*f)(0)=\sqrt{\frac\pi2}$・
//! $\int_0^{2\pi}e^{e^{it}}i\,dt=2\pi i$。
//!
//! 入れ子の積分を点ごとの近似で求めると、等しいとは言えずに終わる（遅くもある）。内側の積分を、文字（実数）を残した式 $\hat f(\xi)=\frac2{1+\xi^2}$ に直してから、
//! 外側を厳密値の道で計算して比べる。直した式は、文字に数を入れた 2 点で、数の積分と同じことを確かめる

use crate::equation::Plot;
use crate::eval::Params;
use crate::exact::assume::Props;
use crate::exact::convert::Converter;
use crate::exact::multiple::{with_outer, Step};
use crate::exact::limit::Point;
use crate::exact::term::{neg, Term};
use crate::expand::Def;
use crate::parser::{BinOp, Chain, Expr, Rel};
use std::cell::Cell;

const WORK: u64 = 4_000_000;

fn integral(e: &Expr) -> bool {
    let hit = Cell::new(false);
    let _ = e.rewrite(&|x| {
        hit.set(hit.get() || matches!(x, Expr::Binder { op, .. } if op == "int"));
        None
    });
    hit.get()
}

/// 積分で決めた 1 変数の関数の値 $g(u)$ を、$u$ を実数の文字とした式に
fn closed(name: &str, params: &Params) -> Option<(String, Expr)> {
    let defs = crate::expand::current_defs();
    let Some(Def::Function { args, body }) = defs.get(name) else { return None };
    let [v] = args.as_slice() else { return None };
    if !integral(body) {
        return None;
    }
    let body = super::induction::opened(body);
    let letter = "ϑ";
    let put = |to: &Expr| body.substitute(&|n: &str| (n == v).then(|| to.clone()));
    let term = |e: &Expr, range: Option<(Point, Props)>| {
        crate::exact::with_work_limit(WORK, || {
            let mut c = Converter::new(&defs, params);
            let outer: Vec<Step> = range.iter().map(|(lo, _)| Step::Range(letter.into(), lo.clone(), Point::PlusInf)).collect();
            if let Some((_, p)) = &range {
                c.hold(letter, Term::Sym(letter.into()), *p);
            }
            with_outer(&outer, || c.term(e)).ok().filter(|t| !t.has_division_by_zero())
        })
        .0
    };
    let open = put(&Expr::Var(letter.into()));
    let real = || term(&open, Some((Point::MinusInf, Props::REAL)));
    // 符号で場合が分かれる積分は、正の側と負の側が同じ式になるときだけ
    let sided = || {
        let right = term(&open, Some((Point::Finite(Term::zero()), Props::POSITIVE)))?;
        let turned = term(&put(&crate::diff::neg(Expr::Var(letter.into()))), Some((Point::Finite(Term::zero()), Props::POSITIVE)))?;
        let gap = crate::exact::term::add(vec![turned, neg(crate::exact::diff::subst(&right, letter, &neg(Term::Sym(letter.into()))))]);
        crate::exact::commands::expand(&gap).is_zero().then_some(right)
    };
    // 1/(1−iu) + 1/(1+iu) は、1 つの分数 2/(1+u²) に
    let t = crate::complex_rows::analytic::one_fraction(&real().or_else(sided)?);
    let same = [Expr::Num(0.75), Expr::Neg(Box::new(Expr::Num(1.25)))].iter().all(|x| {
        let (Some(a), Some(b)) = (term(&put(x), None), term(x, None).map(|x| crate::exact::diff::subst(&t, letter, &x))) else { return false };
        matches!((crate::complex_rows::number(&a), crate::complex_rows::number(&b)), (Some(p), Some(q)) if (p - q).norm() <= 1e-9 * (1.0 + p.norm()))
    });
    same.then(|| super::closed::expr(&t)).flatten().map(|e| (letter.to_string(), e))
}

/// 畳み込みの値 $(f*g)(a)$ を積分に
fn convolved(e: &Expr) -> Option<Expr> {
    // 関数の側と値の積の形で読まれる（[`crate::parser`] の CONVOLVE）
    let Expr::Bin(BinOp::Mul, op, at) = e else { return None };
    let Expr::Op { op, args } = &**op else { return None };
    let ([Expr::Var(f), Expr::Var(g)], true) = (args.as_slice(), op == crate::parser::CONVOLVE) else { return None };
    let s = "s′";
    let own = Expr::Var(s.into());
    let call = |n: &str, a: Expr| Expr::Apply { name: n.into(), primes: 0, args: vec![a] };
    let body = Expr::Bin(BinOp::Mul, Box::new(call(f, own.clone())), Box::new(call(g, Expr::Bin(BinOp::Sub, Box::new((**at).clone()), Box::new(own)))));
    let far = Expr::Num(f64::INFINITY);
    Some(Expr::Binder { op: "int".into(), var: s.into(), args: vec![Expr::Neg(Box::new(far.clone())), far], body: Box::new(body) })
}

/// 積分の中に、積分で決めた関数の値があるか（点ごとの近似では、時間がかかって決まらない）
fn nested(e: &Expr) -> bool {
    let defs = crate::expand::current_defs();
    let hit = Cell::new(false);
    let _ = e.rewrite(&|x| {
        if let Expr::Binder { op, body, .. } = x {
            let _ = body.rewrite(&|y| {
                let own = matches!(y, Expr::Apply { name, primes: 0, .. } if matches!(defs.get(name), Some(Def::Function { body, .. }) if integral(body)));
                hit.set(hit.get() || op == "int" && own);
                None
            });
        }
        None
    });
    hit.get()
}

/// 行の答え。受けない・決まらない行は None。`early` は、近似で試す前（積分で決めた関数の積分だけを受ける）
pub(super) fn row(source: &str, params: &Params, early: bool) -> Option<Result<Plot, String>> {
    let chains = crate::parser::parse_system_with(source, &crate::expand::names()).ok()?;
    let [Chain { exprs, rels, .. }] = &chains[..] else { return None };
    let ([l, r], [Rel::Eq]) = (&exprs[..], &rels[..]) else { return None };
    // 名前の定義の行は、文でない
    if matches!(l, Expr::Var(_) | Expr::Index { .. }) {
        return None;
    }
    if early && !nested(l) && !nested(r) {
        return None;
    }
    let mut free = Vec::new();
    l.collect_vars(&mut free);
    r.collect_vars(&mut free);
    if free.iter().any(|n| !params.contains_key(n) && !crate::expand::is_defined(n)) {
        return None;
    }
    let hit = Cell::new(false);
    let simple = |e: &Expr| {
        e.rewrite(&|x| {
            if let Some(v) = convolved(x) {
                hit.set(true);
                return Some(v);
            }
            let Expr::Apply { name, primes: 0, args } = x else { return None };
            let [a] = args.as_slice() else { return None };
            let (v, body) = closed(name, params)?;
            hit.set(true);
            Some(body.substitute(&|n: &str| (n == v).then(|| a.clone())))
        })
    };
    let sides = crate::expand::isolated(|| {
        let (a, b) = (simple(l), simple(r));
        // 1 周の複素数の積分は、単位円の上の積分に
        let turned = [&a, &b].iter().any(|e| integral(e) && crate::parser::uses_i(e));
        if !hit.get() && !turned {
            return None;
        }
        if let Some(t) = crate::complex_rows::analytic::equal(&a, &b, params) {
            return Some(t);
        }
        if !hit.get() {
            return None;
        }
        let defs = crate::expand::current_defs();
        crate::exact::with_work_limit(WORK, || {
            let term = |e: &Expr| Converter::new(&defs, params).term(e).ok().filter(|t: &Term| !t.has_division_by_zero());
            let gap = crate::exact::term::add(vec![term(&a)?, neg(term(&b)?)]);
            if gap.is_zero() || crate::exact::ball::is_zero(&crate::exact::commands::expand(&gap), &mut Vec::new()) == Some(true) {
                return Some(true);
            }
            crate::complex_rows::number(&gap).filter(|v| v.norm() > 1e-9).map(|_| false)
        })
        .0
    })?;
    crate::expand::clear_notes();
    crate::expand::add_note("内側の積分を、文字を残した式に直してから、両辺を正確に計算して比べました");
    super::report(super::Answer::Known(sides, Vec::new()), &crate::expand::reached_by(&crate::parser::Formula::Chain(chains[0].clone()), params), params)
}
