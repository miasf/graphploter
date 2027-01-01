//! 底によらない対数の文 $\log\frac{a+b}2\ge\frac{\log a+\log b}2$ を、自然対数の文に。
//!
//! どの辺も、対数がちょうど 1 つずつ掛かった項の和（か 0）なら、$\log_{10}x=\frac{\ln x}{\ln10}$ の正の定数 $\frac1{\ln10}$ が全部の辺から同じに出るので、
//! $\log$ を $\ln$ に替えた文と同じ。凹凸・対数の法則の段は、自然対数の形で書いてある

use crate::functions::Func;
use crate::parser::{BinOp, Expr, Formula};

fn has_log(e: &Expr) -> bool {
    let hit = std::cell::Cell::new(false);
    let _ = e.rewrite(&|x| {
        hit.set(hit.get() || matches!(x, Expr::Call(Func::Log10 | Func::Ln, _)));
        None
    });
    hit.get()
}

/// 対数の次数。0 はどの次数とも合うので `Some(None)`。そろわなければ None
fn degree(e: &Expr) -> Option<Option<i32>> {
    if !has_log(e) {
        return Some(if *e == Expr::Num(0.0) { None } else { Some(0) });
    }
    match e {
        Expr::Call(Func::Log10, v) => v.iter().all(|a| !has_log(a)).then_some(Some(1)),
        Expr::Neg(a) => degree(a),
        Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => match (degree(a)?, degree(b)?) {
            (None, d) | (d, None) => Some(d),
            (a, b) => (a == b).then_some(a),
        },
        Expr::Bin(BinOp::Mul, a, b) => match (degree(a)?, degree(b)?) {
            (Some(a), Some(b)) => Some(Some(a + b)),
            _ => Some(None),
        },
        Expr::Bin(BinOp::Div, a, b) => match (degree(a)?, degree(b)?) {
            (Some(a), Some(b)) => Some(Some(a - b)),
            (None, _) => Some(None),
            _ => None,
        },
        Expr::Binder { op, body, args, .. } if op == "sum" => args.iter().all(|a| !has_log(a)).then(|| degree(body)).flatten(),
        _ => None,
    }
}

fn even(f: &Formula) -> bool {
    match f {
        Formula::Chain(c) => {
            let all: Option<Vec<Option<i32>>> = c.exprs.iter().map(degree).collect();
            all.is_some_and(|v| {
                let mut d: Vec<i32> = v.into_iter().flatten().collect();
                d.dedup();
                d.len() <= 1
            })
        }
        Formula::Ne(a, b) => matches!((degree(a), degree(b)), (Some(a), Some(b)) if a == b || a.is_none() || b.is_none()),
        Formula::And(v) | Formula::Or(v) => v.iter().all(even),
        Formula::Not(a) => even(a),
        Formula::Implies(a, b) | Formula::Iff(a, b) => even(a) && even(b),
        Formula::Quant { body, .. } => even(body),
        _ => false,
    }
}

/// 自然対数に直した文。底による文・$\ln$ もある文は None
pub(super) fn natural(source: &str) -> Option<String> {
    if !source.contains("log") || source.contains("ln") {
        return None;
    }
    // 命令の名前 `@logbase` の中は別
    let mut out = String::new();
    let mut rest = source;
    let mut hit = false;
    while let Some(k) = rest.find("log") {
        let before = rest[..k].chars().next_back();
        let after = rest[k + 3..].chars().next();
        out += &rest[..k];
        let whole = !before.is_some_and(|c| c.is_alphanumeric() || matches!(c, '@' | '_' | '{')) && matches!(after, Some(' ' | '('));
        out += if whole { "ln" } else { "log" };
        hit |= whole;
        rest = &rest[k + 3..];
    }
    out += rest;
    if !hit || out.contains("@log") {
        return None;
    }
    let f = crate::parser::parse_formula(source, &crate::expand::names()).ok()?;
    even(&f).then_some(out)
}
