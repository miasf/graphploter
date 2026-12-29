//! 場合分けの成分 $\begin{cases}A_{ij}&i\le2,\ j\le2\\0&\text{otherwise}\end{cases}$ の、今の番号に当てはまる場合。
//! 当てはまらない場合の成分 $A_{13}$ は無いことがあるので、読まない。

use super::calc::Env;
use crate::parser::{Expr, Formula, Rel};

/// 番号だけの式の値。ほかの文字があれば None
fn number(e: &Expr, env: &Env) -> Option<f64> {
    let e = e.substitute(&|v| env.iter().rev().find(|(x, _)| x == v).map(|(_, i)| Expr::Num(*i as f64)));
    let mut names = Vec::new();
    e.collect_vars(&mut names);
    let simple = names.is_empty();
    crate::expand::numbers(&[e], &crate::eval::Params::new()).filter(|_| simple).map(|v| v[0]).filter(|v| v.is_finite())
}

fn compared(a: f64, r: char, b: f64) -> bool {
    match r {
        '<' => a < b,
        '≤' => a <= b,
        '>' => a > b,
        '≥' => a >= b,
        _ => a == b,
    }
}

fn truth(f: &Formula, env: &Env) -> Option<bool> {
    Some(match f {
        Formula::True => true,
        Formula::False => false,
        Formula::Not(a) => !truth(a, env)?,
        Formula::And(v) => v.iter().map(|g| truth(g, env)).collect::<Option<Vec<_>>>()?.into_iter().all(|t| t),
        Formula::Or(v) => v.iter().map(|g| truth(g, env)).collect::<Option<Vec<_>>>()?.into_iter().any(|t| t),
        Formula::Ne(a, b) => number(a, env)? != number(b, env)?,
        Formula::Chain(c) => {
            let v = c.exprs.iter().map(|e| number(e, env)).collect::<Option<Vec<_>>>()?;
            c.rels.iter().zip(v.windows(2)).all(|(r, p)| {
                let sign = match r {
                    Rel::Eq => '=',
                    Rel::Lt => '<',
                    Rel::Le => '≤',
                    Rel::Gt => '>',
                    Rel::Ge => '≥',
                };
                compared(p[0], sign, p[1])
            })
        }
        _ => return None,
    })
}

/// 場合の並び `cases` のうち、番号が `env` のときに使う式。条件に番号でない文字があれば None
pub(super) fn chosen<'a>(cases: &'a [Expr], env: &Env) -> Option<&'a Expr> {
    for case in cases {
        let Expr::Op { args, .. } = case else { return None };
        let (value, conditions) = args.split_first()?;
        let mut all = true;
        for c in conditions {
            all &= match c {
                Expr::Cond(f) => truth(f, env)?,
                Expr::Op { op, args } => {
                    let v = args.iter().map(|e| number(e, env)).collect::<Option<Vec<_>>>()?;
                    op.strip_prefix("rel:")?.chars().zip(v.windows(2)).all(|(r, p)| compared(p[0], r, p[1]))
                }
                _ => return None,
            };
        }
        if all {
            return Some(value);
        }
    }
    None
}
