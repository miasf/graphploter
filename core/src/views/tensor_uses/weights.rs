//! 注意の重み: `softmax`（行ごと）と、指数の和で割る式を溢れさせない形
//!
//! $\operatorname{softmax}(s)_i=\dfrac{e^{s_i}}{\sum_ke^{s_k}}=\dfrac1{\sum_ke^{s_k-s_i}}$。右の形なら、$s$ の成分が 1000 でも
//! $\infty/\infty$ にならず、全部の成分に同じ数を足しても式ごと同じになる

use crate::diff::{add, sub};
use crate::exact::matrix::EMat;
use crate::exact::term::{self, Atom, Term};
use crate::exact::Stop;
use crate::expand::linalg::Mat;
use crate::expand::{Expander, Val};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};

pub(crate) const NAME: &str = "softmax";
/// これより大きい（小さい）指数は、f64 で $\infty$（0）になりうる
const EDGE: f64 = 700.0;

const WHAT: &str = "softmax には、数を並べたベクトルか、行列（行ごと）を書いてください";

/// 読んだ引数。ベクトルは、横に並べた 1 行と同じ
fn rows(v: &Expr) -> Option<Mat> {
    match v {
        Expr::Tuple(items) | Expr::List(items, _) if items.len() > 1 => Some(Mat { rows: 1, cols: items.len(), items: items.clone() }),
        Expr::Matrix { rows, cols, items } => Some(Mat { rows: *rows, cols: *cols, items: items.clone() }),
        _ => None,
    }
}

/// `softmax(S)`・`softmax(s)`・`softmax(1,2,3)`
pub(crate) fn softmax(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let v = match args {
        [a] => x.scalar(a)?,
        several => Expr::Tuple(several.iter().map(|a| x.scalar(a)).collect::<Result<_, _>>()?),
    };
    let m = rows(&v).ok_or(WHAT)?;
    if m.items.iter().any(|e| matches!(e, Expr::Tuple(_) | Expr::Matrix { .. } | Expr::List(..))) {
        return Err(WHAT.into());
    }
    let mut items = Vec::with_capacity(m.items.len());
    for row in m.items.chunks(m.cols) {
        for a in row {
            let whole = row.iter().map(|b| Expr::Call(Func::Exp, vec![sub(b.clone(), a.clone())])).reduce(add).ok_or(WHAT)?;
            items.push(Expr::Bin(BinOp::Div, Box::new(Expr::Num(1.0)), Box::new(whole)));
        }
    }
    let vector = !matches!(v, Expr::Matrix { .. });
    crate::expand::add_note(if vector { "softmax: 成分ごとの e^s を、その和で割ったもの（足すと 1）" } else { "softmax は行ごと（どの行も足すと 1）" });
    Ok(Val::S(if vector { Expr::Tuple(items) } else { Expr::Matrix { rows: m.rows, cols: m.cols, items } }))
}

/// 1 行の重み（式のまま）
pub(crate) fn exact_row(row: &[Term]) -> Vec<Term> {
    row.iter()
        .map(|a| {
            let whole = term::add(row.iter().map(|b| term::pow(Term::Atom(Atom::E), term::sub(b.clone(), a.clone()))).collect());
            term::pow(whole, Term::int(-1))
        })
        .collect()
}

/// 厳密値の道の `softmax`
pub(crate) fn exact(args: Vec<Term>) -> Result<Term, Stop> {
    let no = || Stop::NotFound(WHAT.into());
    let v = if args.len() == 1 { args.into_iter().next().ok_or_else(no)? } else { Term::Tuple(args) };
    match &v {
        Term::Tuple(items) | Term::List(items) if items.len() > 1 => Ok(Term::Tuple(exact_row(items))),
        Term::Matrix(rows, cols, a) => Ok(EMat { rows: *rows, cols: *cols, a: a.chunks(*cols).flat_map(exact_row).collect() }.into_term()),
        _ => Err(no()),
    }
}

/// $e^u$ の $u$（$e^u$ のべきか、`exp`）
fn exponent(e: &Expr) -> Option<&Expr> {
    match e {
        Expr::Bin(BinOp::Pow, b, u) if matches!(**b, Expr::Const(Constant::E)) => Some(u),
        Expr::Call(Func::Exp, a) => a.first(),
        _ => None,
    }
}

/// 項 $c\,e^u$・$e^u$ の、係数（無ければ 1）と u
fn scaled(e: &Expr) -> Option<(Option<&Expr>, &Expr)> {
    if let Some(u) = exponent(e) {
        return Some((None, u));
    }
    match e {
        Expr::Bin(BinOp::Mul, a, b) => exponent(b).map(|u| (Some(&**a), u)).or_else(|| exponent(a).map(|u| (Some(&**b), u))),
        _ => None,
    }
}

fn terms<'a>(e: &'a Expr, out: &mut Vec<&'a Expr>) {
    match e {
        Expr::Bin(BinOp::Add, a, b) => {
            terms(a, out);
            terms(b, out);
        }
        e => out.push(e),
    }
}

/// $\dfrac{c\,e^a}{\sum_kc_ke^{b_k}}$ の指数が f64 の範囲を超えるとき、いちばん大きい指数を全部から引いた、同じ値の式。
/// 超えない・指数が数でない・この形でないなら None（今までの式のまま）
pub(crate) fn steady(x: &Expander, top: &Expr, bottom: &Expr) -> Option<Expr> {
    if !matches!(bottom, Expr::Bin(BinOp::Add, ..)) {
        return None;
    }
    let first = scaled(top)?;
    let mut list = Vec::new();
    terms(bottom, &mut list);
    // 数の項（1 など）は e^0 の係数
    let zero = Expr::Num(0.0);
    let list: Vec<(Option<&Expr>, &Expr)> = list.into_iter().map(|t| scaled(t).or_else(|| matches!(t, Expr::Num(v) if *v > 0.0).then_some((Some(t), &zero)))).collect::<Option<_>>()?;
    let value = |e: &Expr| x.constant_value(e).filter(|v| v.im == 0.0).map(|v| v.re);
    let all = list.iter().chain([&first]).map(|t| value(t.1)).collect::<Option<Vec<f64>>>()?;
    let most = all[..list.len()].iter().copied().fold(f64::NEG_INFINITY, f64::max);
    if all.iter().all(|v| *v < EDGE) && most > -EDGE {
        return None;
    }
    let lower = |(c, u): (Option<&Expr>, &Expr)| {
        let e = Expr::Call(Func::Exp, vec![Expr::Num(value(u).unwrap_or(f64::NAN) - most)]);
        match c {
            Some(c) => Expr::Bin(BinOp::Mul, Box::new(c.clone()), Box::new(e)),
            None => e,
        }
    };
    Some(Expr::Bin(BinOp::Div, Box::new(lower(first)), Box::new(list.into_iter().map(lower).reduce(add)?)))
}

/// 積の形 $e^a\left(\sum_kc_ke^{b_k}\right)^{-1}$（厳密値から戻した式）の、[`steady`] と同じ式
pub(crate) fn steady_product(x: &Expander, a: &Expr, b: &Expr) -> Option<Expr> {
    let inverse = |e: &Expr| match e {
        Expr::Bin(BinOp::Pow, s, p) if matches!(&**p, Expr::Num(v) if *v == -1.0) || matches!(&**p, Expr::Neg(v) if matches!(**v, Expr::Num(v) if v == 1.0)) => Some((**s).clone()),
        _ => None,
    };
    inverse(b).and_then(|s| steady(x, a, &s)).or_else(|| inverse(a).and_then(|s| steady(x, b, &s)))
}

/// 名前も記号も使わない式・スライダーだけの式の中の割り算を、[`steady`] の形に（変わらなければ None）
pub(crate) fn steadied(e: &Expr, params: &crate::eval::Params) -> Option<Expr> {
    let split = |e: &Expr| matches!(e, Expr::Bin(BinOp::Div, a, b) if matches!(**b, Expr::Bin(BinOp::Add, ..)) && scaled(a).is_some());
    if !crate::expand::has(e, &split) {
        return None;
    }
    let defs = crate::expand::current_defs();
    let x = Expander::new(&defs, params);
    let hit = std::cell::Cell::new(false);
    let out = e.rewrite(&|n| match n {
        Expr::Bin(BinOp::Div, a, b) if split(n) => {
            let made = steady(&x, a, b);
            hit.set(hit.get() || made.is_some());
            made
        }
        _ => None,
    });
    hit.get().then_some(out)
}
