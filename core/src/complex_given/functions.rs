//! 決めていない正則関数 $f$ の公式: $f(a)=\frac1{2\pi i}\oint_{\lvert z-a\rvert=r}\frac{f(z)}{z-a}dz$・平均値の性質・高階の式。
//!
//! 両辺がどちらも $f$ について 1 次（項ごとに $f$ がちょうど 1 回、分母には無い）なら、$f(z)=e^{\lambda z}$ を全部の $\lambda$ で入れて比べればよい:
//! 整関数は $e^{\lambda z}$ の 1 次結合で、円とその内側の近くで正則な関数は多項式で、どちらも一様に近似でき、両辺は $f$ について連続だから。
//! 入れた文は、文字を残した積分・留数の道（[`crate::complex_rows::analytic`]）が判定する。
//! $\oint_{\lvert z\rvert=R}$ の中の点 a の場所が書かれていなければ、円の内側と読んで、注に書く

use std::cell::{Cell, RefCell};

use crate::derivatives::{answer, Answer};
use crate::generic::Scan;
use crate::parser::{BinOp, Chain, Constant, Expr, Formula, Rel, SetE, Tok};
use crate::textbook::{Read, Sheet};

const NAMES: [&str; 5] = ["f", "g", "h", "F", "G"];

/// 行の中の、決めていない関数の名前
fn unknown(line: &str, sheet: &Sheet) -> Option<String> {
    let s = Scan::new(line)?;
    let called = |k: usize| matches!(s.tok(k + 1), Some(Tok::LParen | Tok::Prime | Tok::Caret));
    let mut found: Vec<String> = (0..s.len_tokens()).filter_map(|k| match s.tok(k) {
        Some(Tok::Var(n)) if NAMES.contains(&n.as_str()) && called(k) => Some(n.clone()),
        _ => None,
    }).collect();
    found.dedup();
    let [f] = found.as_slice() else { return None };
    // ほかの行で決めていないこと
    let decided = sheet.lines.iter().filter(|l| l.trim() != line.trim()).any(|l| l.trim_start().starts_with(f.as_str()) && l.contains('='));
    (!decided && !sheet.params.contains_key(f)).then(|| f.clone())
}

fn calls(e: &Expr, f: &str) -> bool {
    let hit = Cell::new(false);
    let _ = e.rewrite(&|x| {
        hit.set(hit.get() || matches!(x, Expr::Apply { name, .. } if name == f));
        None
    });
    hit.get()
}

/// $f$ についての次数が、どの項でも 1 か（0 なら、$f$ が無い）
fn degree(e: &Expr, f: &str) -> Option<u8> {
    if !calls(e, f) {
        return Some(0);
    }
    match e {
        Expr::Apply { name, args, .. } if name == f => args.iter().all(|a| !calls(a, f)).then_some(1),
        Expr::Op { op, args } if op == crate::parser::ORDERED_DERIVATIVE => degree(&args[0], f),
        Expr::Op { op, args } if op == "intset" => args[..args.len() - 1].iter().all(|a| !calls(a, f)).then(|| degree(args.last()?, f))?,
        Expr::Neg(a) => degree(a, f),
        Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => (degree(a, f)? == degree(b, f)?).then_some(1),
        Expr::Bin(BinOp::Mul, a, b) => Some(degree(a, f)? + degree(b, f)?).filter(|d| *d <= 1),
        Expr::Bin(BinOp::Div, a, b) => (!calls(b, f)).then(|| degree(a, f))?,
        Expr::Binder { op, args, body, .. } if matches!(op.as_str(), "int" | "res") => args.iter().all(|a| !calls(a, f)).then(|| degree(body, f))?,
        _ => None,
    }
}

const RATE: &str = "lambda";

/// $f$ を $e^{\lambda z}$ に
fn put(e: &Expr, f: &str) -> Expr {
    let rate = || Expr::Var(RATE.into());
    let power = |a: &Expr| Expr::Bin(BinOp::Pow, Box::new(Expr::Const(Constant::E)), Box::new(Expr::Bin(BinOp::Mul, Box::new(rate()), Box::new(a.clone()))));
    e.rewrite(&|x| match x {
        Expr::Op { op, args } if op == crate::parser::ORDERED_DERIVATIVE => match args.as_slice() {
            [Expr::Apply { name, args: at, .. }, n] if name == f => Some(crate::diff::mul(Expr::Bin(BinOp::Pow, Box::new(rate()), Box::new(n.clone())), power(&at[0]))),
            _ => None,
        },
        Expr::Apply { name, primes, args } if name == f => {
            let e = power(&args[0]);
            Some(match primes {
                0 => e,
                1 => crate::diff::mul(rate(), e),
                k => crate::diff::mul(Expr::Bin(BinOp::Pow, Box::new(rate()), Box::new(Expr::Num(f64::from(*k)))), e),
            })
        }
        _ => None,
    })
}

fn size(e: Expr) -> Expr {
    Expr::Call(crate::functions::Func::Abs, vec![e])
}

fn less(a: Expr, b: Expr) -> Formula {
    Formula::Chain(Chain { exprs: vec![a, b], rels: vec![Rel::Lt], pos: vec![0; 2] })
}

/// 円の中心と半径
fn circles(e: &Expr) -> Vec<(String, Expr, Expr)> {
    let found = RefCell::new(Vec::new());
    let _ = e.rewrite(&|x| {
        if let Expr::Op { op, args } = x {
            if let (true, [Expr::Var(z), Expr::Op { args: ends, .. }, _, body]) = (op == "intset", args.as_slice()) {
                if let [Expr::Call(crate::functions::Func::Abs, u), r] = ends.as_slice() {
                    let center = match &u[0] {
                        Expr::Var(n) if n == z => Some(Expr::Num(0.0)),
                        Expr::Bin(BinOp::Sub, n, c) if matches!(&**n, Expr::Var(n) if n == z) && !c.uses_var(z) => Some((**c).clone()),
                        _ => None,
                    };
                    if let Some(c) = center {
                        // 分母の z − a の a
                        let _ = body.rewrite(&|x| {
                            if let Expr::Bin(BinOp::Sub, n, a) = x {
                                if matches!(&**n, Expr::Var(n) if n == z) && !a.uses_var(z) && **a != c {
                                    found.borrow_mut().push((z.clone(), (**a).clone(), if c == Expr::Num(0.0) { size((**a).clone()) } else { size(crate::diff::sub((**a).clone(), c.clone())) }));
                                    found.borrow_mut().push((z.clone(), (**a).clone(), r.clone()));
                                }
                            }
                            None
                        });
                    }
                }
            }
        }
        None
    });
    found.into_inner()
}

fn told(line: &str, sheet: &Sheet) -> Option<String> {
    if !(line.contains("@intset(") || line.contains("@int(") || line.contains("@res(")) || !line.contains('=') || line.contains(['⇒', '∈', '≠', '<', '>', '≤', '≥', '⦃']) {
        return None;
    }
    let f = unknown(line, sheet)?;
    // 平均値の性質の e^{iθ} か、複素数の積分か
    if !line.contains("{d_") && !line.contains("@res(") && !line.contains("e^(i") {
        return None;
    }
    let names = vec![f.clone()];
    let Formula::Chain(Chain { exprs, rels, .. }) = crate::views::complex_sets::written(|| crate::parser::parse_formula(line, &names)).ok()? else { return None };
    let ([l, r], [Rel::Eq]) = (exprs.as_slice(), rels.as_slice()) else { return None };
    let (a, b) = (degree(l, &f)?, degree(r, &f)?);
    let zero = |e: &Expr| *e == Expr::Num(0.0);
    if !(a == 1 && b == 1 || a == 1 && zero(r) || b == 1 && zero(l)) {
        return None;
    }
    let (l, r) = (put(l, &f), put(r, &f));
    let mut free: Vec<String> = Vec::new();
    [&l, &r].iter().for_each(|e| free.extend(super::free(e, sheet.params)));
    free.retain(|n| n != RATE && !sheet.params.contains_key(n));
    free.sort();
    free.dedup();
    let positive = || SetE::Interval { lo: Expr::Num(0.0), hi: Expr::Num(f64::INFINITY), lo_open: true, hi_open: true };
    let range = |n: &str| match n {
        "a" | "b" | "c" | "w" | "z" | "zeta" | "alpha" | "beta" => Some(SetE::Numbers('ℂ')),
        "z0" | "z1" | "z2" | "w0" => Some(SetE::Numbers('ℂ')),
        "r" | "R" | "rho" | "epsilon" | "varepsilon" | "delta" => Some(positive()),
        "n" | "m" | "k" => Some(SetE::Numbers('ℕ')),
        _ => None,
    };
    let mut ranges = free.iter().map(|n| Some((n.clone(), range(n)?))).collect::<Option<Vec<_>>>()?;
    ranges.push((RATE.into(), SetE::Numbers('ℂ')));
    // 円の中の点。上の行に |a| < R があれば、それも同じ条件
    let inner = circles(&l).into_iter().chain(circles(&r)).collect::<Vec<_>>();
    let mut given: Vec<Formula> = Vec::new();
    for p in inner.chunks(2) {
        let [(_, _, away), (_, _, r)] = p else { continue };
        let g = less(away.clone(), r.clone());
        if !given.contains(&g) {
            given.push(g);
        }
    }
    // 積分の外の分母 a − b は 0 でない
    let mut below = Vec::new();
    [&l, &r].iter().for_each(|e| super::quantified::denominators(e, &mut below));
    given.extend(below.into_iter().filter(|b| free.iter().any(|n| matches!(n.as_str(), "a" | "b" | "c" | "w" | "z") && b.uses_var(n))).map(|b| match b {
        Expr::Bin(BinOp::Sub, a, b) => Formula::Ne(*a, *b),
        b => Formula::Ne(b, Expr::Num(0.0)),
    }));
    let claim = Formula::Chain(Chain { exprs: vec![l, r], rels: vec![Rel::Eq], pos: vec![0; 2] });
    let core = match given.len() {
        0 => claim,
        1 => Formula::Implies(Box::new(given[0].clone()), Box::new(claim)),
        _ => Formula::Implies(Box::new(Formula::And(given.clone())), Box::new(claim)),
    };
    let all = ranges.into_iter().rev().fold(core, |g, (n, s)| Formula::Quant { exists: false, var: n, range: Some(Box::new(s)), body: Box::new(g) });
    let found = crate::expand::isolated(|| crate::complex_rows::analytic::formula(&all, sheet.params));
    let Some((truth, at)) = found else {
        // ほかの段は f を数の文字と読むので、渡さない
        return Some(answer(Answer { kind: format!("真か偽か、この方法では決められません（{f} は決めていない正則関数。積分・留数を、文字を残した式に直せませんでした）"), latex: String::new() }));
    };
    let inside = if inner.is_empty() { "" } else { "。分母が 0 になる点は、積分路の内側と読みました" };
    Some(answer(Answer {
        kind: if truth {
            format!("成り立つ（真）。積分路とその内側で正則な、どの関数 {f} でも（両辺は {f} について 1 次なので、{f}(z) = e^{{λz}} をどの λ でも比べれば足ります{inside}）")
        } else {
            let at: Vec<String> = at.iter().map(|(n, v)| format!("{} {v}", crate::expand::screen_name(n))).collect();
            format!("成り立たない（偽）。反例: {f}(z) = e^{{λz}}、{}{inside}", at.join("、"))
        },
        latex: String::new(),
    }))
}

pub(crate) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    Ok(told(line.trim(), sheet))
}
