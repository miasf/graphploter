//! 行列を動く文の中の、有限個の番号: $\forall A\ \operatorname{tr}A=\sum_{i=1}^2A_{ii}$・$\forall A\ \forall i,j\in\{1,2\}\ (A^{\mathsf T})_{ij}=A_{ji}$。
//!
//! 番号に数を入れて、和は項を並べた和に、∀・∃ は「かつ」・「または」に開く（成分の添字は、数になってから [`super::matrices`] が成分の文字に替える）。
//! 番号を成分の添字に使っていない和・量化は、そのまま

use crate::parser::{BinOp, Expr, Formula, SetE};

/// 開く組の数の目安（時間の守り）
const TERMS: usize = 400;

fn whole(e: &Expr) -> Option<i64> {
    match e {
        Expr::Num(v) if v.fract() == 0.0 && v.abs() < 1e6 => Some(*v as i64),
        Expr::Neg(a) => Some(-whole(a)?),
        Expr::Bin(o, a, b) => {
            let (a, b) = (whole(a)?, whole(b)?);
            match o { BinOp::Add => Some(a + b), BinOp::Sub => Some(a - b), BinOp::Mul => Some(a * b), _ => None }
        }
        _ => None,
    }
}

/// 番号 2 つの添字 $ij$（積の形）・`i,j`
fn pair(index: &Expr) -> Option<(&Expr, &Expr)> {
    match index {
        Expr::Bin(BinOp::Mul, i, j) => Some((i, j)),
        Expr::Tuple(v) => match v.as_slice() { [i, j] => Some((i, j)), _ => None },
        _ => None,
    }
}

/// 文字 `v` を、成分の添字に使っているか
fn indexes(e: &Expr, v: &str) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        found.set(found.get() || match x {
            Expr::Index { index, .. } => index.uses_var(v),
            Expr::Op { op, args } if op == "falling" && args.len() == 2 => args[1].uses_var(v),
            Expr::Op { op, args } if op == "submat" && args.len() == 3 => args[1].uses_var(v) || args[2].uses_var(v),
            _ => false,
        });
        None
    });
    found.get()
}

/// 番号 `v` に n を入れた式。数になった添字の組は、番号 2 つの書き方に
fn put(e: &Expr, v: &str, n: i64) -> Expr {
    settled(&with(e, v, n))
}

fn with(e: &Expr, v: &str, n: i64) -> Expr {
    e.substitute(&|x| (x == v).then(|| Expr::Num(n as f64)))
}

fn settled(e: &Expr) -> Expr {
    let two = |i: &Expr| -> Option<(i64, i64)> {
        let (i, j) = pair(i)?;
        Some((whole(i)?, whole(j)?))
    };
    e.rewrite(&|x| match x {
        Expr::Index { name, index } => {
            let new = match two(index) {
                Some((i, j)) => Expr::Tuple(vec![Expr::Num(i as f64), Expr::Num(j as f64)]),
                None if !matches!(**index, Expr::Num(_)) => Expr::Num(whole(index)? as f64),
                None => return None,
            };
            (new != **index).then(|| Expr::Index { name: name.clone(), index: Box::new(new) })
        }
        // (A^T)_{12} の 12 は、1 桁ずつの番号
        Expr::Op { op, args } if op == "falling" && args.len() == 2 => {
            let (i, j) = two(&args[1]).filter(|(i, j)| (1..=9).contains(i) && (1..=9).contains(j))?;
            Some(Expr::Op { op: op.clone(), args: vec![settled(&args[0]), Expr::Num((10 * i + j) as f64)] })
        }
        _ => None,
    })
}

/// 成分の番号を動かす最大・最小 $\max_{1\le i\le n}\lvert x_i\rvert$ を、書き並べた $\max(\lvert x_1\rvert,\dots,\lvert x_n\rvert)$ に
pub(super) fn extreme(x: &Expr) -> Option<Expr> {
    let Expr::Op { op, args } = x else { return None };
    let f = match op.as_str() {
        "maxof" | "supof" => crate::functions::Func::Max,
        "minof" | "infof" => crate::functions::Func::Min,
        _ => return None,
    };
    let [Expr::Cond(set)] = args.as_slice() else { return None };
    let Formula::Set(SetE::Builder { point, cond }) = &**set else { return None };
    let Formula::In(Expr::Var(var), range) = &**cond else { return None };
    let list = members(range).filter(|v| !v.is_empty() && indexes(point, var))?;
    list.iter().rev().map(|k| opened(&put(point, var, *k))).reduce(|rest, a| Expr::Call(f, vec![a, rest]))
}

/// 式の中の、成分の番号を動かす和・積を開く
fn opened(e: &Expr) -> Expr {
    let out = e.rewrite(&|x| {
        if let Some(e) = extreme(x) {
            return Some(e);
        }
        let Expr::Binder { op, var, args, body } = x else { return None };
        let (join, one) = match op.as_str() { "sum" => (BinOp::Add, 0.0), "prod" => (BinOp::Mul, 1.0), _ => return None };
        let [lo, hi] = args.as_slice() else { return None };
        let (lo, hi) = (whole(lo)?, whole(hi)?);
        if !indexes(body, var) || hi - lo >= TERMS as i64 {
            return None;
        }
        let terms = (lo..=hi).map(|k| opened(&put(body, var, k)));
        Some(terms.reduce(|a, b| Expr::Bin(join, Box::new(a), Box::new(b))).unwrap_or(Expr::Num(one)))
    });
    settled(&out)
}

/// 有限個の整数の範囲
fn members(s: &SetE) -> Option<Vec<i64>> {
    match s {
        SetE::Finite(v) => v.iter().map(whole).collect(),
        SetE::Inter(a, b) => match (&**a, &**b) {
            (SetE::Numbers('ℤ' | 'ℕ'), SetE::Interval { lo, hi, lo_open: false, hi_open: false }) | (SetE::Interval { lo, hi, lo_open: false, hi_open: false }, SetE::Numbers('ℤ' | 'ℕ')) => {
                let (lo, hi) = (whole(lo)?, whole(hi)?);
                (hi - lo < TERMS as i64).then(|| (lo..=hi).collect())
            }
            _ => None,
        },
        _ => None,
    }
}

/// 量化した名前の全部
fn moving(f: &Formula, out: &mut Vec<String>) {
    match f {
        Formula::Quant { var, body, .. } => {
            out.push(var.clone());
            moving(body, out);
        }
        Formula::Not(a) => moving(a, out),
        Formula::And(v) | Formula::Or(v) => v.iter().for_each(|g| moving(g, out)),
        Formula::Implies(a, b) | Formula::Iff(a, b) | Formula::Xor(a, b) | Formula::Nand(a, b) | Formula::Nor(a, b) => {
            moving(a, out);
            moving(b, out);
        }
        _ => {}
    }
}

/// 成分の番号を動かす和・量化を開いた文
pub(crate) fn unrolled(f: &Formula) -> Formula {
    // 動く行列の成分の累乗 A_{ij}^2 は、添字と上付きの引数を持つ関数 A_{ij}^{(2)} の形で届く
    let mut names = Vec::new();
    moving(f, &mut names);
    let f = f.rewrite_exprs(&|e| {
        Some(e.rewrite(&|x| match x {
            Expr::Op { op, args } if op == crate::parser::SUBCALL => match args.as_slice() {
                [Expr::Text(n), index, k] if names.contains(n) => Some(Expr::Bin(BinOp::Pow, Box::new(Expr::Index { name: n.clone(), index: Box::new(index.clone()) }), Box::new(k.clone()))),
                _ => None,
            },
            _ => None,
        }))
    });
    opened_out(&f)
}

fn opened_out(f: &Formula) -> Formula {
    let bx = |f: &Formula| Box::new(opened_out(f));
    match f {
        Formula::Not(a) => Formula::Not(bx(a)),
        Formula::And(v) => Formula::And(v.iter().map(opened_out).collect()),
        Formula::Or(v) => Formula::Or(v.iter().map(opened_out).collect()),
        Formula::Implies(a, b) => Formula::Implies(bx(a), bx(b)),
        Formula::Iff(a, b) => Formula::Iff(bx(a), bx(b)),
        Formula::Xor(a, b) => Formula::Xor(bx(a), bx(b)),
        Formula::Quant { exists, var, range, body } => {
            let used = std::cell::Cell::new(false);
            body.rewrite_exprs(&|e| {
                used.set(used.get() || indexes(e, var));
                None
            });
            match range.as_deref().and_then(members).filter(|v| used.get() && !v.is_empty() && v.len() <= TERMS) {
                Some(v) => {
                    let all = v.into_iter().map(|k| opened_out(&crate::logic::substitute(body, &|x| (x == var).then(|| Expr::Num(k as f64))))).collect();
                    if *exists { Formula::Or(all) } else { Formula::And(all) }
                }
                None => Formula::Quant { exists: *exists, var: var.clone(), range: range.clone(), body: bx(body) },
            }
        }
        f => f.rewrite_exprs(&|e| Some(opened(e))),
    }
}
