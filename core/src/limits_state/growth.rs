//! 増え方の順番 $\ln t\prec t^p\prec e^{ct}\prec t!$ で決まる極限を、指数に文字を残したまま。
//!
//! $C\,\Gamma(t+\cdot)^{g}\,e^{ct}\,t^p(\ln t)^q$ は、$(g,c,p,q)$ の、はじめに 0 でないものが負なら 0 に近づく。
//! $\frac{\ln x}{x^a}$・$x^ke^{-x}$・$\frac n{a^n}$（$a>1$）・$x^a\ln x$（$x\to0^+$）など。符号は、文字の範囲の**どこでも**同じと分かるときだけ使う。

use super::each_letter::Letter;
use super::families::sign_everywhere;
use super::pointwise::{order, End, LETTER};
use crate::eval::Params;
use crate::exact::assume::Props;
use crate::exact::circle::uses;
use crate::exact::convert::Converter;
use crate::exact::term::{add, mul, neg, Atom, Term};
use crate::functions::Func;
use crate::parser::{BinOp, Expr};
use std::cmp::Ordering;

/// 極限 `whole` が、範囲のどの値でも 0 と示せるか
pub(super) fn vanishes(whole: &Expr, lo: &End, hi: &End, params: &Params) -> bool {
    crate::exact::with_work_limit(crate::exact::DEFAULT_WORK / 5, || falling(whole, lo, hi, params)).0 == Some(true)
}

fn falling(whole: &Expr, lo: &End, hi: &End, params: &Params) -> Option<bool> {
    let Expr::Binder { op, var, args, body } = whole else { return None };
    if !matches!(op.as_str(), "lim" | "seqlim") || var == LETTER {
        return None;
    }
    let defs = crate::expand::current_defs();
    let to = args.first()?;
    // ∞ へ。0 へ右から近づくときは t = 1/x
    let endless = to.infinity_sign() == Some(1);
    let at_zero = Converter::new(&defs, params).with_letters(&[], &[], to).is_ok_and(|t| t.is_zero()) && matches!(args.get(1), Some(Expr::Num(s)) if *s > 0.0);
    if !endless && !at_zero {
        return None;
    }
    let letters = [Letter { name: LETTER.into(), lo: lo.clone(), hi: hi.clone(), whole: false }];
    let mut c = Converter::new(&defs, params);
    let above = matches!(lo, Some((t, shut)) if match order(t, &Term::zero()) { Some(Ordering::Greater) => true, Some(Ordering::Equal) => !shut, _ => false });
    c.hold(LETTER, Term::Sym(LETTER.into()), if above { Props::POSITIVE } else { Props::REAL });
    c.hold(var, Term::Sym(var.clone()), Props::POSITIVE);
    // 極限の変数の無い分母 1/(a−1) は、値の無い a があるかもしれない
    let split = std::cell::Cell::new(false);
    body.rewrite(&|e| {
        if let Expr::Bin(BinOp::Div, _, d) = e {
            split.set(split.get() || d.uses_var(LETTER) && !d.uses_var(var) && !(above && matches!(&**d, Expr::Var(_))));
        }
        None
    });
    if split.get() {
        return None;
    }
    let t = c.term(body).ok().filter(|t| !t.has_division_by_zero())?;
    let own = Term::Sym(var.clone());
    let letter = Term::Sym(LETTER.into());
    // 1 と比べた、文字の範囲（aᵗ の底）
    let base = || -> Option<i32> {
        let one = Term::one();
        let up = matches!(lo, Some((t, shut)) if match order(t, &one) { Some(Ordering::Greater) => true, Some(Ordering::Equal) => !shut, _ => false });
        let down = above && matches!(hi, Some((t, shut)) if match order(t, &one) { Some(Ordering::Less) => true, Some(Ordering::Equal) => !shut, _ => false });
        if up { Some(1) } else if down { Some(-1) } else { None }
    };
    let (mut factorial, mut rate, mut power, mut log) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for f in if let Term::Mul(v) = &t { v.clone() } else { vec![t.clone()] } {
        if !uses(&f, var) {
            // 前の係数は、どの値でも決まった数か、文字の累乗
            let plain = match &f {
                f if !uses(f, LETTER) => true,
                Term::Sym(_) => true,
                Term::Pow(b, e) => matches!(**b, Term::Sym(_)) && (above || e.as_rat().is_some_and(|q| q.is_int() && crate::exact::num::sign(q) > 0)),
                _ => false,
            };
            if !plain {
                return None;
            }
            continue;
        }
        let (b, e) = if let Term::Pow(b, e) = &f { ((**b).clone(), (**e).clone()) } else { (f.clone(), Term::one()) };
        if !uses(&e, var) {
            match &b {
                b if *b == own => power.push(e),
                Term::Fn(Func::Ln, u) if u.as_slice() == [own.clone()] => log.push(e),
                Term::Fn(Func::Gamma, u) if endless && u.first().is_some_and(|u| !uses(&add(vec![u.clone(), neg(own.clone())]), var)) => factorial.push(e),
                _ => return None,
            }
            continue;
        }
        if !endless {
            return None;
        }
        // 底が t によらない、t の 1 次式の指数
        let slope = crate::exact::diff::diff(&e, var).ok()?;
        if uses(&slope, var) {
            return None;
        }
        if b == Term::Atom(Atom::E) {
            rate.push(slope);
        } else if let Some(q) = b.as_rat().filter(|q| crate::exact::num::sign(q) > 0) {
            let way = i64::from(crate::exact::num::sign(&(q.clone() - crate::exact::num::Rat::ONE)));
            rate.push(mul(vec![Term::int(way), slope]));
        } else if b == letter && slope.is_number() {
            rate.push(mul(vec![Term::int(base()?.into()), slope]));
        } else {
            return None;
        }
    }
    // 指数が 2 つ以上あれば、向きが同じときだけ（底の違うものは、符号だけでは比べられない）
    if rate.len() > 1 && !same_way(&rate, &letters) {
        return None;
    }
    for (k, part) in [factorial, rate, power, log].into_iter().enumerate() {
        let sum = add(part);
        if sum.is_zero() {
            continue;
        }
        // x = 1/t では、x の累乗の向きだけが逆になる
        let way = sign_everywhere(&sum, &letters)?;
        return Some(if k == 2 && at_zero { way > 0 } else { way < 0 });
    }
    None
}

/// どの指数も同じ向きか
fn same_way(rate: &[Term], letters: &[Letter]) -> bool {
    let ways: Vec<_> = rate.iter().map(|t| sign_everywhere(t, letters)).collect();
    ways.iter().all(|w| w.is_some() && *w == ways[0])
}

/// 0 と示せたときの、右辺の確かめ
pub(super) fn is_zero(other: &Expr, params: &Params) -> bool {
    let defs = crate::expand::current_defs();
    Converter::new(&defs, params).with_letters(&[LETTER.to_string()], &[], other).is_ok_and(|t| t.is_zero())
}
