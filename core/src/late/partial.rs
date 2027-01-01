//! 添字で書いた偏微分方程式 $\forall x,t\ u_t+uu_x+u_{xxx}=0$（$u(x,t)$ は上の行で決めた式）の反例。
//!
//! 3 階の導関数を式のまま簡約すると長くかかるので、先に、わかりやすい点の値を区間演算で囲む。左 − 右が 0 を含まなければ偽。
//! どの点でも 0 を含むとき（解かもしれない）は、何も言わずに今までの道へ

use super::{sides, unwrapped, Ask, Found};
use crate::diff::sub;
use crate::eval::Program;
use crate::expand::Def;
use crate::interval::{Dec, Interval};
use crate::parser::{Expr, SetE};

/// 添字 $xxt$ の文字の並び（積 $x\cdot x\cdot t$ と読まれる）
fn letters(e: &Expr) -> Option<Vec<String>> {
    match e {
        Expr::Var(v) if v.chars().count() == 1 => Some(vec![v.clone()]),
        Expr::Bin(crate::parser::BinOp::Mul, a, b) => {
            let mut v = letters(a)?;
            v.extend(letters(b)?);
            Some(v)
        }
        _ => None,
    }
}

/// $u$・$u_{xx}$ を、決めた式に。添字の文字が引数でなければ None
fn opened(e: &Expr, name: &str, args: &[String], body: &Expr) -> Option<Expr> {
    let failed = std::cell::Cell::new(false);
    let found = std::cell::Cell::new(false);
    let out = e.rewrite(&|x| match x {
        Expr::Var(v) if v == name => Some(body.clone()),
        Expr::Apply { name: n, primes: 0, args: a } if n == name && a.len() == args.len() && a.iter().zip(args).all(|(a, v)| matches!(a, Expr::Var(w) if w == v)) => Some(body.clone()),
        Expr::Index { name: n, index } if n == name => {
            let by = letters(index).filter(|b| b.iter().all(|v| args.contains(v)));
            let slope = by.and_then(|b| b.iter().try_fold(body.clone(), |f, v| crate::diff::diff(&f, v).ok()));
            failed.set(failed.get() || slope.is_none());
            found.set(true);
            slope
        }
        _ => None,
    });
    (found.get() && !failed.get()).then_some(out)
}

pub(super) fn refuted(ask: &Ask) -> Option<Found> {
    if !ask.source.contains("_(") {
        return None;
    }
    let (names, body) = unwrapped(ask.formula?);
    let (l, r) = sides(body)?;
    // 長くかかるのは、3 階以上の導関数のある式だけ
    let high = |e: &Expr| super::any(e, &|e| matches!(e, Expr::Index { index, .. } if letters(index).is_some_and(|v| v.len() > 2)));
    if !high(l) && !high(r) || names.len() < 2 || names.iter().any(|(_, s)| s.is_some_and(|s| *s != SetE::Numbers('ℝ'))) {
        return None;
    }
    let defs = crate::expand::current_defs();
    let gap = sub(l.clone(), r.clone());
    let (args, e) = crate::expand::names().into_iter().find_map(|n| match defs.get(&n) {
        Some(Def::Function { args, body }) if args.len() >= 2 && args.iter().all(|a| names.iter().any(|x| x.0 == a)) => {
            let body = crate::expand::expand(body, ask.params).ok()?;
            Some((args.clone(), opened(&gap, &n, args, &body)?))
        }
        _ => None,
    })?;
    let e = crate::expand::expand(&e, ask.params).ok()?;
    let own: Vec<&str> = args.iter().map(String::as_str).collect();
    let p = Program::compile_with(&e, &own, ask.params).ok().filter(Program::supports_interval)?;
    for base in [[1.0, 0.0], [1.0, 1.0], [0.5, 0.25], [2.0, 0.5], [-1.0, 0.5]] {
        let point: Vec<f64> = (0..args.len()).map(|k| base[k % 2] + (k / 2) as f64).collect();
        let v = p.eval_interval_dec(&point.iter().map(|v| Interval::point(*v)).collect::<Vec<_>>());
        if v.dec < Dec::Def || v.is_empty() || !v.bounded() {
            continue;
        }
        let (lo, hi) = (v.lo, v.hi);
        if lo > 1e-9 || hi < -1e-9 {
            let at = own.iter().zip(&point).map(|(n, v)| format!("{n} = {}", crate::critical::num_text(*v))).collect::<Vec<_>>().join("、");
            return Found::no(format!("反例: {at} で 左 − 右 = {}", crate::critical::num_text((lo + hi) / 2.0)));
        }
    }
    None
}
