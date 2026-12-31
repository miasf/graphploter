//! 全部の整数の上の和の恒等式 $\sum_{k\in\mathbb Z}\frac1{(z-k)^2}=\frac{\pi^2}{\sin^2\pi z}$・$\sum_{k\in\mathbb Z}\frac1{z-k}=\pi\cot\pi z$ の行。
//!
//! 和を打ち切った式で図を描くと、恒等式でも両辺の差が 0 にならず、面を探し続けて終わらない。和を留数で閉じた形にして
//! （[`crate::exact::two_sided`]）、残りの等式を文字のまま比べる。両辺に同じ文字がある等式だけ（$\sum\frac1{(x-k)^2}=10$ は x の方程式で、図を描く）

use super::complex_letters::{complex_text, same, value};
use crate::eval::Params;
use crate::exact::two_sided::{self, Closed};
use crate::parser::{Expr, Rel};
use crate::scene::Scene;
use crate::views::{Row, Shaped};
use num_complex::Complex64 as C;

/// 全部の整数を動く和なら、(添字, 項)
pub(crate) fn whole_sum(e: &Expr, params: &Params) -> Option<(String, Expr)> {
    match e {
        Expr::Binder { op, var, args, body } if op == "sum" => match args.as_slice() {
            [lo, hi] if lo.infinity_sign() == Some(-1) && hi.infinity_sign() == Some(1) => Some((var.clone(), (**body).clone())),
            _ => None,
        },
        Expr::Op { op, args } if op == "sumset" => {
            let [vars, Expr::Cond(cond), body] = args.as_slice() else { return None };
            match crate::expand::index_set(true, vars, cond, params).ok()? {
                (names, crate::expand::IndexSet::Below { to: None }) if names.len() == 1 => Some((names[0].clone(), body.clone())),
                _ => None,
            }
        }
        _ => None,
    }
}

/// $\sum_{k\in\mathbb Z}$ の閉じた形の式
pub(crate) fn closed(var: &str, body: &Expr, params: &Params) -> Option<(Expr, Closed)> {
    let defs = crate::expand::current_defs();
    let mut free = Vec::new();
    body.collect_vars(&mut free);
    free.retain(|n| n != var && !params.contains_key(n) && !crate::expand::is_defined(n));
    free.sort();
    free.dedup();
    let found = crate::exact::with_work_limit(crate::exact::DEFAULT_WORK / 5, || {
        let mut c = crate::exact::convert::Converter::new(&defs, params);
        let all: Vec<String> = free.iter().cloned().chain([var.to_string()]).collect();
        let t = c.with_letters(&all, &[var.to_string()], body).ok()?;
        two_sided::closed(&t, var)
    })
    .0?;
    let e = crate::parser::parse(&crate::exact::latex::to_engine(&found.value)).ok()?;
    Some((e, found))
}

/// 文字に入れて試す値（整数・半整数を避ける）
const RE: [f64; 5] = [0.37, -1.28, 2.61, 0.83, -0.46];
const IM: [f64; 5] = [0.21, -0.34, 0.17, 0.52, -0.11];

pub(super) fn row(row: &Row) -> Option<Shaped> {
    let s = row.source;
    if !s.contains('=') || !(s.contains('ℤ') && s.contains("@sumset(") || s.contains("@sum(") && s.contains("-∞")) || s.contains(|c| "⇔⇒∧∨¬⦃≠<>≤≥".contains(c)) {
        return None;
    }
    let chains = crate::parser::parse_system_with(s, &crate::expand::names()).ok()?;
    let [chain] = chains.as_slice() else { return None };
    let ([left, right], [Rel::Eq]) = (chain.exprs.as_slice(), chain.rels.as_slice()) else { return None };
    let sides = [left, right];
    let letters = |e: &Expr| {
        let mut names = Vec::new();
        e.collect_vars(&mut names);
        names.retain(|n| !row.params.contains_key(n) && !crate::expand::is_defined(n));
        names.sort();
        names.dedup();
        names
    };
    // 和を閉じた形に。1 つでもできなければ、今までの道
    let (missing, symmetric, many) = (std::cell::Cell::new(false), std::cell::Cell::new(false), std::cell::Cell::new(0));
    let shut = |e: &Expr| {
        e.rewrite(&|x| {
            let (var, body) = whole_sum(x, row.params)?;
            many.set(many.get() + 1);
            match closed(&var, &body, row.params) {
                Some((v, c)) => {
                    symmetric.set(symmetric.get() || c.symmetric);
                    Some(v)
                }
                None => {
                    missing.set(true);
                    Some(Expr::Num(0.0))
                }
            }
        })
    };
    let (a, b) = (shut(sides[0]), shut(sides[1]));
    if missing.get() || many.get() == 0 {
        return None;
    }
    // 文字は、和を閉じた後の式で数える（@sumset の節は、添字も文字として数えてしまう）
    let free = letters(&a);
    if free.is_empty() || free.len() > 2 || free != letters(&b) {
        return None;
    }
    let complex = |n: &String| matches!(n.trim_end_matches(|c: char| c.is_ascii_digit()), "z" | "w" | "zeta" | "s");
    let title = |n: &String| crate::expand::screen_name(n).to_string();
    let mut seen = 0;
    let mut broken = None;
    for k in 0..RE.len() {
        let at: Vec<(String, C)> =
            free.iter().enumerate().map(|(j, n)| (n.clone(), C::new(RE[(k + 2 * j) % 5], if complex(n) { IM[(k + 3 * j) % 5] } else { 0.0 }))).collect();
        let mut own = row.params.clone();
        own.extend(at.iter().cloned());
        let (Some(p), Some(q)) = (value(&a, &own), value(&b, &own)) else { continue };
        seen += 1;
        if (p.0 - q.0).norm() > 1e-7 * p.0.norm().max(q.0.norm()).max(1.0) {
            broken = Some((at, p.0, q.0));
            break;
        }
    }
    if seen < 2 && broken.is_none() {
        return None;
    }
    crate::views::note_sliders(s, row.params);
    let how = if symmetric.get() { "。和は、対称に足した極限 lim Σ（|k| ≤ N）として" } else { "" };
    let kind = match broken {
        Some((at, p, q)) => {
            let when = at.iter().map(|(n, v)| format!("{} = {}", title(n), complex_text(*v))).collect::<Vec<_>>().join("、");
            format!("いつでも成り立つ式ではありません（偽）。反例: {when} のとき、左辺 {}・右辺 {}{how}", complex_text(p), complex_text(q))
        }
        None if same(&a, &b, &free, row.params) => {
            let about = free.iter().map(|n| format!("{} {}", if complex(n) { "複素数" } else { "実数" }, title(n))).collect::<Vec<_>>().join("・");
            format!("成り立つ（真）。どの項も値を持つどの {about} でも（ℤ の上の和を留数で閉じた形にして、文字のまま比べた）{how}")
        }
        // 文字の範囲を補って（$\sum_{n\in\mathbb Z}\frac1{n^2+a^2}=\frac\pi a\coth\pi a$ は a > 0）
        None if !free.iter().any(complex) => super::letters::ranged(&[left.clone(), right.clone()], &free, &[], row.params).map(|k| k + how).unwrap_or_else(|| format!("調べた {seen} 個の値では成り立つ（すべてで成り立つかは決められません）{how}")),
        None => format!("調べた {seen} 個の値では成り立つ（すべてで成り立つかは決められません）{how}"),
    };
    Some(Shaped::Scene(Scene::new(kind)))
}
