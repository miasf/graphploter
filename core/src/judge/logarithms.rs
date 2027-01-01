//! 対数の和と差だけの不等式・等式 $\ln\frac{x+y}2\ge\frac{\ln x+\ln y}2$ を、対数の無い文に。
//!
//! 両辺の差が $\sum c_j\ln u_j$（$c_j$ は分数）で、条件の下でどの $u_j$ も正なら、分母を払って
//! $\prod_{c_j>0}u_j^{c_j}\ \text{rel}\ \prod_{c_j<0}u_j^{-c_j}$ と同じ文になる（対数は増加するので、向きは変わらない）。
//!
//! 底が文字の $\log_ax<\log_ay$（$\frac{\ln x}{\ln a}<\frac{\ln y}{\ln a}$）は、条件から $a>1$ と分かれば $\ln a$ を払い、
//! $0<a<1$ と分かれば向きを変えて払う。どちらとも分からなければ、この道では何も言わない

use crate::eval::Params;
use crate::exact::num::Rat;
use crate::functions::Func;
use crate::parser::{BinOp, Chain, Expr, Formula, Rel};

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

fn has_log(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    let _ = e.rewrite(&|x| {
        found.set(found.get() || matches!(x, Expr::Call(Func::Ln, _)));
        None
    });
    found.get()
}

/// 対数で割っている式の、その対数の中身（底）
fn divided(e: &Expr) -> Option<Expr> {
    match e {
        Expr::Neg(a) => divided(a),
        Expr::Bin(BinOp::Div, a, b) => match &**b {
            Expr::Call(Func::Ln, v) if v.len() == 1 => Some(v[0].clone()),
            _ => divided(a),
        },
        Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => divided(a).or_else(|| divided(b)),
        _ => None,
    }
}

/// $\ln(\text{底})\,e$ の式（底の対数で割った項は分母を払い、数の項は底の対数を掛ける）。ほかの形の項があれば None
fn freed(e: &Expr, base: &Expr) -> Option<Expr> {
    let ln = || Expr::Call(Func::Ln, vec![base.clone()]);
    Some(match e {
        Expr::Neg(a) => Expr::Neg(Box::new(freed(a, base)?)),
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => bin(*op, freed(a, base)?, freed(b, base)?),
        Expr::Bin(BinOp::Div, a, b) if matches!(&**b, Expr::Call(Func::Ln, v) if v.len() == 1 && v[0] == *base) => (**a).clone(),
        Expr::Bin(BinOp::Mul, a, b) if super::rational(a).is_some() => bin(BinOp::Mul, (**a).clone(), freed(b, base)?),
        Expr::Bin(BinOp::Mul, a, b) if super::rational(b).is_some() => bin(BinOp::Mul, freed(a, base)?, (**b).clone()),
        Expr::Bin(BinOp::Div, a, b) if super::rational(b).is_some() => bin(BinOp::Div, freed(a, base)?, (**b).clone()),
        e if super::rational(e).is_some() => bin(BinOp::Mul, e.clone(), ln()),
        _ => return None,
    })
}

/// $k\cdot e$ を、対数の分数倍の和に。0 のほかの項があれば None
fn parts(e: &Expr, k: &Rat, out: &mut Vec<(Rat, Expr)>) -> Option<()> {
    match e {
        Expr::Num(n) if *n == 0.0 => Some(()),
        Expr::Neg(a) => parts(a, &-k.clone(), out),
        Expr::Bin(BinOp::Add, a, b) => {
            parts(a, k, out)?;
            parts(b, k, out)
        }
        Expr::Bin(BinOp::Sub, a, b) => {
            parts(a, k, out)?;
            parts(b, &-k.clone(), out)
        }
        Expr::Bin(BinOp::Mul, a, b) => match (super::rational(a), super::rational(b)) {
            (Some(q), _) => parts(b, &(k.clone() * q), out),
            (_, Some(q)) => parts(a, &(k.clone() * q), out),
            _ => None,
        },
        Expr::Bin(BinOp::Div, a, b) => {
            let q = super::rational(b).filter(|q| *q != Rat::ZERO)?;
            parts(a, &(k.clone() / q), out)
        }
        Expr::Call(Func::Ln, v) if v.len() == 1 && !has_log(&v[0]) => {
            out.push((k.clone(), v[0].clone()));
            Some(())
        }
        _ => None,
    }
}

/// 範囲を書いていない（実数全体の）∀ の文字が、結論の対数の底か。仮定のある文は、仮定が値の無い点を除くことが多いので数えない
pub(super) fn loose_base(f: &Formula) -> bool {
    let (mut loose, mut at) = (Vec::new(), f);
    while let Formula::Quant { exists: false, var, range, body } = at {
        if range.is_none() || matches!(range.as_deref(), Some(crate::parser::SetE::Numbers('ℝ'))) {
            loose.push(var);
        }
        at = body;
    }
    let Formula::Chain(c) = at else { return false };
    c.exprs.iter().filter_map(divided).any(|b| matches!(&b, Expr::Var(v) if loose.contains(&v)))
}

/// 外側の量化と仮定（対数を払ってよいかを確かめるときに付ける）
type Around<'a> = &'a dyn Fn(Formula) -> Formula;

/// 対数の無い、同じ真偽の文。結論のほか、仮定・同値の両側にある比べ $\log_ax<\log_ay\Leftrightarrow x<y$ も
pub(super) fn cleared(f: &Formula, params: &Params) -> Option<Formula> {
    let (mut letters, mut at) = (0, f);
    loop {
        match at {
            Formula::Quant { exists: false, body, .. } => {
                letters += 1;
                at = body;
            }
            Formula::Implies(_, b) => at = b,
            _ => break,
        }
    }
    if letters < 2 {
        return None;
    }
    let changed = std::cell::Cell::new(false);
    let out = within(f, &|c| c, params, &changed)?;
    changed.get().then_some(out)
}

/// 払えない対数が残れば None
fn within(f: &Formula, around: Around, params: &Params, changed: &std::cell::Cell<bool>) -> Option<Formula> {
    Some(match f {
        Formula::Quant { exists: false, var, range, body } => {
            let wrap = |c: Formula| Formula::Quant { exists: false, var: var.clone(), range: range.clone(), body: Box::new(c) };
            wrap(within(body, &|c| around(wrap(c)), params, changed)?)
        }
        Formula::Implies(a, b) => {
            let a = Box::new(compared(a, around, params, changed)?);
            let wrap = |c: Formula| Formula::Implies(a.clone(), Box::new(c));
            wrap(within(b, &|c| around(wrap(c)), params, changed)?)
        }
        f => compared(f, around, params, changed)?,
    })
}

/// 量化の無い文の、比べの 1 つずつ
fn compared(f: &Formula, around: Around, params: &Params, changed: &std::cell::Cell<bool>) -> Option<Formula> {
    let each = |v: &[Formula]| v.iter().map(|g| compared(g, around, params, changed)).collect::<Option<Vec<_>>>();
    Some(match f {
        Formula::Chain(c) if c.exprs.iter().any(has_log) => {
            let ([l, r], [rel]) = (&c.exprs[..], &c.rels[..]) else { return None };
            changed.set(true);
            freely(l, *rel, r, around, params)?
        }
        Formula::Ne(a, b) if has_log(a) || has_log(b) => return None,
        Formula::And(v) => Formula::And(each(v)?),
        Formula::Or(v) => Formula::Or(each(v)?),
        Formula::Iff(a, b) => Formula::Iff(Box::new(compared(a, around, params, changed)?), Box::new(compared(b, around, params, changed)?)),
        Formula::Chain(_) | Formula::Ne(..) | Formula::True | Formula::False => f.clone(),
        _ => return None,
    })
}

/// 比べ 1 つから対数を払う。条件の下で、底と真数の向きが決まらなければ None
fn freely(l: &Expr, rel: Rel, r: &Expr, around: Around, params: &Params) -> Option<Formula> {
    let chain = |a: Expr, rel: Rel, b: Expr| Formula::Chain(Chain { exprs: vec![a, b], rels: vec![rel], pos: vec![0; 2] });
    let given = |c: Formula| super::holds(&around(c), params) == Some(true);
    // 底の対数を払う
    let (l, r, rel) = match divided(l).or_else(|| divided(r)) {
        None => (l.clone(), r.clone(), rel),
        Some(base) => {
            let one = || Expr::Num(1.0);
            let (p, q) = (freed(l, &base)?, freed(r, &base)?);
            if given(chain(base.clone(), Rel::Gt, one())) {
                (p, q, rel)
            } else if given(chain(base.clone(), Rel::Lt, one())) && given(chain(base, Rel::Gt, Expr::Num(0.0))) {
                (q, p, rel)
            } else {
                return None;
            }
        }
    };
    let mut all = Vec::new();
    parts(&l, &Rat::ONE, &mut all)?;
    parts(&r, &-Rat::ONE, &mut all)?;
    // 分母を払う（小さい指数だけ）
    let scale = (1..=12i64).find(|m| all.iter().all(|(c, _)| (c.clone() * Rat::from(*m)).is_int()))?;
    let side = |up: bool| -> Option<Expr> {
        let mut out: Option<Expr> = None;
        for (c, u) in &all {
            let k = (c.clone() * Rat::from(scale)).to_f64().value();
            if k == 0.0 || (k > 0.0) != up {
                continue;
            }
            if k.abs() > 12.0 {
                return None;
            }
            let p = if k.abs() == 1.0 { u.clone() } else { bin(BinOp::Pow, u.clone(), Expr::Num(k.abs())) };
            out = Some(match out {
                Some(q) => bin(BinOp::Mul, q, p),
                None => p,
            });
        }
        Some(out.unwrap_or(Expr::Num(1.0)))
    };
    let new = chain(side(true)?, rel, side(false)?);
    all.iter().all(|(_, u)| given(chain(u.clone(), Rel::Gt, Expr::Num(0.0)))).then_some(new)
}
