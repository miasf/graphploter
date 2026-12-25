//! 端が ∞ の複素数の積分 $\int_{-\infty}^{\infty}e^{-x^2}e^{-ikx}dx$ のうち、残る文字が座標（実数）だけのものを、文字のまま計算した式に置き換える
//! （文書 44。計算は [`crate::exact::fourier`]）。点ごとに積む節（[`crate::pointwise::integral`]）のグラフは、描くのに 10 秒ほどかかっていた。
//! 定義 $F(k)=\int\ldots$ の引数は、呼び出しで座標になってから見る。収束に条件が要るもの・計算できないものは、点ごとに積むまま

use super::Defs;
use crate::eval::Params;
use crate::exact::assume::{Assumptions, Props};
use crate::exact::convert::Converter;
use crate::exact::fourier;
use crate::exact::limit::Point;
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};

pub(super) const NOTE: &str = "端が ∞ の複素数の積分は、点ごとに積んだ近似です。誤差を確かめられない点は、値を出さずに描きません";

/// `point_parts` が作った、∞ までの積分の実部か虚部の節なら、(実部か虚部, 節)
fn part(e: &Expr) -> Option<(Func, &str, &[Expr], &Expr)> {
    let Expr::Binder { op, var, args, body } = e else { return None };
    let ([_, _, Expr::Num(1.0)], Expr::Call(f @ (Func::Re | Func::Im), g)) = (args.as_slice(), &**body) else { return None };
    (op == crate::pointwise::integral::OP).then_some((*f, var.as_str(), &args[..2], g.first()?))
}

pub(super) fn is_tail(e: &Expr) -> bool {
    part(e).is_some()
}

/// 残る文字（座標か定義の引数）が実数なら、式にできるか
pub(super) fn closable(e: &Expr, defs: &Defs, params: &Params) -> bool {
    let named = e.substitute(&|v: &str| super::is_argument(v).then(|| Expr::Var("x".into())));
    !super::has(&closed(&named, defs, params), &is_tail)
}

/// 節を、計算できたものだけ式に
pub(super) fn closed(e: &Expr, defs: &Defs, params: &Params) -> Expr {
    let whole = |a: &Expr, b: &Expr| match (part(a)?, b) {
        // 実部 + 虚部 × i
        ((Func::Re, v, ends, f), Expr::Bin(BinOp::Mul, b, i)) if **i == Expr::Const(Constant::I) => {
            (part(b)? == (Func::Im, v, ends, f)).then(|| value(v, ends, f, defs, params))?
        }
        _ => None,
    };
    e.rewrite(&|x| match x {
        Expr::Bin(BinOp::Add, a, b) => whole(a, b),
        x => {
            let (take, v, ends, f) = part(x)?;
            Some(Expr::Call(take, vec![value(v, ends, f, defs, params)?]))
        }
    })
}

fn value(var: &str, ends: &[Expr], f: &Expr, defs: &Defs, params: &Params) -> Option<Expr> {
    let mut names = Vec::new();
    ends.iter().chain([f]).for_each(|e| e.collect_vars(&mut names));
    names.retain(|n| n != var && !params.contains_key(n.as_str()));
    names.sort();
    names.dedup();
    if !names.iter().all(|n| matches!(n.as_str(), "x" | "y" | "z")) {
        return None;
    }
    let mut c = Converter::new(defs, params);
    let mut end = |e: &Expr| match e.infinity_sign() {
        Some(1) => Some(Point::PlusInf),
        Some(_) => Some(Point::MinusInf),
        None => c.with_letters(&names, &[], e).ok().map(Point::Finite),
    };
    let (a, b) = (end(&ends[0])?, end(&ends[1])?);
    let inside: Vec<String> = names.iter().cloned().chain([var.to_string()]).collect();
    let t = c.with_letters(&inside, &[], f).ok()?;
    let real = inside.iter().fold(Assumptions::new(), |a, n| a.with(n, Props::REAL));
    let Some(found) = fourier::closed(&t, var, &a, &b, &real) else {
        // 有理関数 × 振動（ラプラス逆変換の縦の直線など）は、留数で
        let budget = crate::exact::Budget::new(crate::exact::DEFAULT_WORK / 4);
        let whole = matches!((&a, &b), (Point::MinusInf, Point::PlusInf));
        return crate::judge::closed::expr(&whole.then(|| crate::exact::residue::line(&t, var, &budget).ok().flatten()).flatten()?);
    };
    if !found.positive.is_empty() || !found.nonzero.is_empty() {
        return None;
    }
    crate::judge::closed::expr(&found.value)
}
