//! ベクトルの全体を動く 2 次形式の符号と、関数の一次独立の文。
//!
//! | 文 | 決め方 |
//! |---|---|
//! | $\forall x\in\mathbb R^n\ (x\ne0\Rightarrow x^{\mathsf T}Ax>0)$・$\forall x\in\mathbb R^n\ x^{\mathsf T}Ax\ge0$ | 2 次形式の対称な行列を、正確な数の掃き出しで正定値・半正定値か調べる |
//! | $\forall a,b\ ((\forall x\ af(x)+bg(x)=0)\Rightarrow a=b=0)$ | $x$ にいくつかの数を入れた値の行列式が 0 でなければ、係数はすべて 0（真だけを言う） |

use crate::eval::Params;
use crate::exact::matrix::{self, EMat};
use crate::exact::term::{add, mul, neg, Term};
use crate::exact::{ball, commands, diff, term_in, vanish};
use crate::parser::{Chain, Expr, Formula, Rel, SetE};
use crate::views::matrix_order::{definite, Order};

pub(super) fn decide(f: &Formula, params: &Params) -> Option<bool> {
    let Formula::Quant { exists: false, .. } = f else { return None };
    quadratic(f, params).or_else(|| independent(f, params))
}

fn whole(s: &SetE) -> bool {
    match s {
        SetE::Numbers('ℝ') => true,
        SetE::Interval { lo, hi, .. } => lo.infinity_sign() == Some(-1) && hi.infinity_sign() == Some(1),
        SetE::Product(v) => v.iter().all(whole),
        _ => false,
    }
}

fn zero(e: &Expr) -> bool {
    match e {
        Expr::Num(v) => *v == 0.0,
        Expr::Tuple(v) => v.iter().all(zero),
        _ => false,
    }
}

/// 2 次形式の文
fn quadratic(f: &Formula, params: &Params) -> Option<bool> {
    let Formula::Quant { var, range: Some(r), body, .. } = f else { return None };
    let n = super::dims(Some(r));
    if n < 2 || !whole(r) {
        return None;
    }
    let is_var = |e: &Expr| matches!(e, Expr::Var(v) if v == var);
    let (apart, claim) = match &**body {
        Formula::Implies(p, c) => {
            let away = match &**p {
                Formula::Ne(a, b) => is_var(a) && zero(b) || is_var(b) && zero(a),
                _ => false,
            };
            away.then_some(())?;
            (true, &**c)
        }
        c => (false, c),
    };
    let Formula::Chain(Chain { exprs, rels, .. }) = claim else { return None };
    let ([l, r], [rel]) = (exprs.as_slice(), rels.as_slice()) else { return None };
    let letters: Vec<String> = (0..n).map(|k| format!("q\u{2032}{k}")).collect();
    let point = Expr::Tuple(letters.iter().map(|v| Expr::Var(v.clone())).collect());
    let value = |e: &Expr| {
        let at = super::fill(&Formula::Chain(Chain { exprs: vec![e.clone()], rels: Vec::new(), pos: vec![0] }), var, &point);
        let Formula::Chain(Chain { exprs, .. }) = at else { return None };
        let e = crate::expand::expand(exprs.first()?, params).ok()?;
        term_in(&e, params, &letters)
    };
    let gap = add(vec![value(l)?, neg(value(r)?)]);
    let (gap, strict) = match rel {
        Rel::Gt | Rel::Ge => (gap, *rel == Rel::Gt),
        Rel::Lt | Rel::Le => (neg(gap), *rel == Rel::Lt),
        Rel::Eq => return None,
    };
    // 係数の行列 H/2 と、もとの式が同じ 2 次形式か
    let half = Term::rat(1, 2);
    let mut a = Vec::new();
    for p in &letters {
        let first = diff::diff(&gap, p).ok()?;
        for q in &letters {
            let c = vanish::simple_kept(&commands::expand(&mul(vec![half.clone(), diff::diff(&first, q).ok()?])));
            c.is_number().then_some(())?;
            a.push(c);
        }
    }
    let form: Vec<Term> = (0..n * n).map(|k| mul(vec![a[k].clone(), Term::Sym(letters[k / n].clone()), Term::Sym(letters[k % n].clone())])).collect();
    vanish::vanishes(&commands::expand(&add(vec![gap, neg(add(form))]))).then_some(())?;
    // x = 0 も入る「> 0」は、いつも偽
    if strict && !apart {
        return Some(false);
    }
    match definite(EMat { rows: n, cols: n, a }, strict)? {
        Order::Yes => Some(true),
        Order::No => Some(false),
        Order::Lopsided => None,
    }
}

/// 関数の一次独立の文
fn independent(f: &Formula, params: &Params) -> Option<bool> {
    let mut c = Vec::new();
    let mut g = f;
    while let Formula::Quant { exists: false, var, range, body } = g {
        range.as_deref().is_none_or(whole).then_some(())?;
        c.push(var.clone());
        g = body;
    }
    let Formula::Implies(premise, claim) = g else { return None };
    let mut x = Vec::new();
    let mut p = &**premise;
    while let Formula::Quant { exists: false, var, range, body } = p {
        range.as_deref().is_none_or(whole).then_some(())?;
        x.push(var.clone());
        p = body;
    }
    let Formula::Chain(Chain { exprs, rels, .. }) = p else { return None };
    let ([l, r], [Rel::Eq]) = (exprs.as_slice(), rels.as_slice()) else { return None };
    (!x.is_empty() && !c.is_empty() && x.iter().all(|v| !c.contains(v))).then_some(())?;
    // 結論が、係数がすべて 0
    fn zeros(f: &Formula, out: &mut Vec<String>) -> bool {
        match f {
            Formula::And(v) => v.iter().all(|f| zeros(f, out)),
            Formula::Chain(Chain { exprs, rels, .. }) if rels.iter().all(|r| *r == Rel::Eq) => {
                let names = exprs.iter().filter_map(|e| if let Expr::Var(v) = e { Some(v.clone()) } else { None }).collect::<Vec<_>>();
                let fine = names.len() + 1 == exprs.len() && exprs.iter().any(zero);
                out.extend(names);
                fine
            }
            _ => false,
        }
    }
    let mut named = Vec::new();
    (zeros(claim, &mut named) && c.iter().all(|v| named.contains(v)) && named.iter().all(|v| c.contains(v))).then_some(())?;
    let letters: Vec<String> = c.iter().chain(&x).cloned().collect();
    let mut free = params.clone();
    free.retain(|n, _| !letters.contains(n));
    let value = |e: &Expr| term_in(&crate::expand::expand(e, &free).ok()?, &free, &letters);
    let sum = add(vec![value(l)?, neg(value(r)?)]);
    let functions: Vec<Term> = c.iter().map(|v| diff::diff(&sum, v).ok().map(|t| vanish::simple_kept(&commands::expand(&t)))).collect::<Option<_>>()?;
    let own = |t: &Term| {
        let mut v = Vec::new();
        crate::exact::solve::collect_syms(t, &mut v);
        v.iter().all(|s| x.contains(s))
    };
    functions.iter().all(own).then_some(())?;
    let whole_sum = add(functions.iter().zip(&c).map(|(f, v)| mul(vec![Term::Sym(v.clone()), f.clone()])).collect());
    vanish::vanishes(&commands::expand(&add(vec![sum, neg(whole_sum)]))).then_some(())?;
    // 値を入れる点。どの点でも値が決まること
    let n = c.len();
    let at = |k: usize| -> Option<Vec<Term>> {
        functions
            .iter()
            .map(|f| {
                let mut t = f.clone();
                for (i, v) in x.iter().enumerate() {
                    let steps = [0, 1, -1, 2, 3, -2, 5, 4, -3, 7];
                    t = diff::subst_checked(&t, v, &Term::int(steps[(k * (i + 1) + k / 10 * i) % 10] + (k / 10) as i64 * 7)).ok()?;
                }
                (t.is_number() && !t.has_division_by_zero()).then_some(t)
            })
            .collect()
    };
    for start in 0..6 {
        let rows: Vec<Vec<Term>> = (start..start + n).map(at).collect::<Option<_>>()?;
        let d = matrix::det(&EMat { rows: n, cols: n, a: rows.concat() }).ok()?;
        if ball::is_zero(&d, &mut Vec::new()) == Some(false) {
            crate::expand::add_note(&format!("{n} 個の点での値の行列式が 0 でないので、係数はすべて 0 になります"));
            return Some(true);
        }
    }
    None
}
