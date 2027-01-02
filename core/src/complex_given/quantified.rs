//! ∀ を省いた、文字の残る周回積分・留数・級数の等式 $\operatorname{Res}_{z=n\pi}\cot z=1$・$\oint_{\lvert z-a\rvert=r}\frac{dz}{z-a}=2\pi i$。
//!
//! 文字の範囲（a・b は複素数、r・R は正、n は整数か自然数）と、上の行の条件・積分の外の分母が 0 でないことを補って、
//! 文字を残した積分・留数の道（[`crate::complex_rows::analytic`]）に渡す

use super::{Ask, Atom, Found, Kind, Sign};
use crate::parser::{BinOp, Chain, Expr, Formula, Rel, SetE};

fn relation(a: &Atom) -> Formula {
    let rel = match a.sign {
        Sign::Ne => return Formula::Ne(a.l.clone(), a.r.clone()),
        Sign::Eq => Rel::Eq,
        Sign::Lt => Rel::Lt,
        Sign::Le => Rel::Le,
        Sign::Gt => Rel::Gt,
        Sign::Ge => Rel::Ge,
    };
    Formula::Chain(Chain { exprs: vec![a.l.clone(), a.r.clone()], rels: vec![rel], pos: vec![0; 2] })
}

/// 積分・留数・和の外の分母
pub(super) fn denominators(e: &Expr, out: &mut Vec<Expr>) {
    match e {
        Expr::Bin(op, a, b) => {
            if *op == BinOp::Div {
                let mut names = Vec::new();
                b.collect_vars(&mut names);
                if !names.is_empty() && !out.contains(b) {
                    out.push((**b).clone());
                }
            }
            denominators(a, out);
            denominators(b, out);
        }
        Expr::Neg(a) => denominators(a, out),
        _ => {}
    }
}

/// 円 $\lvert z-c\rvert=\rho$ の上の $\lvert dz\rvert$ は $\frac{\rho\,dz}{i(z-c)}$
fn lengths(e: &Expr) -> Expr {
    use crate::functions::Func;
    e.rewrite(&|x| {
        let Expr::Op { op, args } = x else { return None };
        let [Expr::Var(z), Expr::Op { op: rel, args: ends }, Expr::Op { op: mode, args: rest }, body] = args.as_slice() else { return None };
        if op != "intset" || rel != "rel:=" || mode != "mode:absd_z" {
            return None;
        }
        let [Expr::Call(Func::Abs, u), r] = ends.as_slice() else { return None };
        let line = crate::diff::mul(Expr::Const(crate::parser::Constant::I), u[0].clone());
        let apart = matches!(&u[0], Expr::Var(n) if n == z) || matches!(&u[0], Expr::Bin(BinOp::Sub, n, c) if matches!(&**n, Expr::Var(n) if n == z) && !c.uses_var(z));
        apart.then(|| Expr::Op {
            op: op.clone(),
            args: vec![args[0].clone(), args[1].clone(), Expr::Op { op: "mode:d_z".into(), args: rest.clone() }, crate::diff::div(crate::diff::mul(body.clone(), r.clone()), line)],
        })
    })
}

pub(super) fn decide(ask: &Ask) -> Option<Found> {
    let special = |e: &Expr| {
        let hit = std::cell::Cell::new(false);
        let _ = e.rewrite(&|x| {
            hit.set(hit.get() || match x {
                Expr::Op { op, .. } => op == "intset",
                Expr::Binder { op, args, .. } => op == "res" || op == "int" || op == "sum" && args.last().is_some_and(|a| a.infinity_sign() == Some(1)),
                _ => false,
            });
            None
        });
        hit.get()
    };
    if ask.letters.is_empty() || !ask.claim.iter().all(|a| a.sign == Sign::Eq) || !ask.claim.iter().any(|a| special(&a.l) || special(&a.r)) {
        return None;
    }
    let mut given: Vec<Formula> = ask.given.iter().map(relation).collect();
    let mut below = Vec::new();
    ask.claim.iter().for_each(|a| {
        denominators(&a.l, &mut below);
        denominators(&a.r, &mut below);
    });
    for b in below {
        // 番号だけの分母 n! は 0 にならない
        let mut names = Vec::new();
        b.collect_vars(&mut names);
        if names.iter().any(|n| ask.kind(n).is_some_and(|k| !matches!(k, Kind::Whole | Kind::Positive))) {
            given.push(Formula::Ne(b, Expr::Num(0.0)));
        }
    }
    let claim = match ask.claim.as_slice() {
        [a] => relation(&a.map(&lengths)),
        all => Formula::And(all.iter().map(|a| relation(&a.map(&lengths))).collect()),
    };
    let run = |whole: char, from: Option<f64>| {
        let mut given = given.clone();
        if let Some(from) = from {
            given.extend(ask.letters.iter().filter(|l| l.kind == Kind::Whole).map(|l| relation(&Atom { l: Expr::Var(l.name.clone()), sign: Sign::Ge, r: Expr::Num(from) })));
        }
        let core = match given.len() {
            0 => claim.clone(),
            1 => Formula::Implies(Box::new(given[0].clone()), Box::new(claim.clone())),
            _ => Formula::Implies(Box::new(Formula::And(given.clone())), Box::new(claim.clone())),
        };
        let f = ask.letters.iter().rev().fold(core, |g, l| {
            let s = match l.kind {
                Kind::Complex | Kind::Either => SetE::Numbers('ℂ'),
                Kind::Real => SetE::Numbers('ℝ'),
                Kind::Positive => SetE::Interval { lo: Expr::Num(0.0), hi: Expr::Num(f64::INFINITY), lo_open: true, hi_open: true },
                Kind::Integer => SetE::Numbers('ℤ'),
                Kind::Whole => SetE::Numbers(whole),
            };
            Formula::Quant { exists: false, var: l.name.clone(), range: Some(Box::new(s)), body: Box::new(g) }
        });
        crate::expand::isolated(|| crate::complex_rows::analytic::formula(&f, ask.params))
    };
    let whole = ask.letters.iter().any(|l| l.kind == Kind::Whole);
    // 整数で成り立てば、そう言う。n! のように自然数だけの式は、自然数で
    if whole {
        if let Some((true, _)) = run('ℤ', None) {
            return Some(Found::True("番号は整数。積分・留数・級数を、文字を残した式に直して比べました".into()));
        }
    }
    let found = run('ℕ', None);
    if whole && !matches!(found, Some((true, _))) {
        // n = 0 だけが外れる
        if let Some((true, _)) = run('ℕ', Some(1.0)) {
            return Some(Found::True("番号は 1 以上の自然数。積分・留数・級数を、文字を残した式に直して比べました".into()));
        }
    }
    let Some((truth, at)) = found else {
        // 番号だけの文字なら、数を入れた留数の値で反例を探す
        let only = ask.given.is_empty() && ask.letters.iter().all(|l| l.kind == Kind::Whole);
        return only.then(|| super::points::search(ask)).flatten().and_then(|s| s.broken).map(Found::Broken);
    };
    Some(if truth {
        Found::True(format!("{}積分・留数・級数を、文字を残した式に直して比べました", if whole { "番号は自然数。" } else { "" }))
    } else {
        Found::Broken(at.iter().map(|(n, v)| format!("{} {v}", crate::expand::screen_name(n))).collect::<Vec<_>>().join("、"))
    })
}
