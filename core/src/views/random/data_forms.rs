//! 数の並び（データ）の平均・分散・標準偏差・共分散・相関係数・中央値の、分数と平方根の式: $\operatorname{mean}([7,4,0,6,5,-2])=\frac{10}3$。
//! 値の欄は f64 で計算するので、$=\frac{10}3$ と等しいことは、この式で言う（分散は、値と同じく個数 n で割ったもの）

use super::*;

/// 並びの要素の式（乱数・文字の入った並び、並びでないものは None）
fn items(x: &mut Expander, e: &Expr) -> Option<Vec<Expr>> {
    if named_in(e) {
        return None;
    }
    let v: Vec<Expr> = match x.val(e).ok()? {
        Val::S(Expr::List(items, ..)) => items,
        Val::S(e) if crate::equation::first_list(&e).is_some() => crate::equation::expand_lists(&[e]).ok()?.into_iter().flatten().collect(),
        _ => return None,
    };
    let plain = |e: &Expr| !random(e) && !matches!(e, Expr::Tuple(_) | Expr::List(..) | Expr::Matrix { .. }) && !crate::belongs::has_rounded_number(e) && free_vars(e, x.params).is_empty();
    (!v.is_empty() && v.iter().all(plain)).then_some(v)
}

/// 和（深くならないように 2 つずつ）
fn total(mut v: Vec<Expr>) -> Expr {
    while v.len() > 1 {
        v = v.chunks(2).map(|p| if let [a, b] = p { add(a.clone(), b.clone()) } else { p[0].clone() }).collect();
    }
    v.pop().unwrap_or(num(0.0))
}

fn average(v: Vec<Expr>) -> Expr {
    let n = v.len() as f64;
    div(total(v), num(n))
}

fn cross(a: &[Expr], b: &[Expr]) -> Expr {
    let both = a.iter().zip(b).map(|(p, q)| mul(p.clone(), q.clone())).collect();
    sub(average(both), mul(average(a.to_vec()), average(b.to_vec())))
}

/// 命令 `op` の値の式。データの命令でなければ None、データだが式にできなければ誤り
pub(super) fn form(defs: &crate::expand::Defs, params: &Params, op: &str, args: &[Expr]) -> Option<Result<Expr, String>> {
    let mut x = Expander::new(defs, params);
    let square = |v: &[Expr]| cross(v, v);
    Some(Ok(match (op, args) {
        ("mean", [a]) => average(items(&mut x, a)?),
        ("var", [a]) => square(&items(&mut x, a)?),
        ("std", [a]) => call(Func::Sqrt, vec![square(&items(&mut x, a)?)]),
        ("median", [a]) => {
            let mut v = items(&mut x, a)?.into_iter().map(|e| Some((constant(&e, params)?, e))).collect::<Option<Vec<_>>>()?;
            v.sort_by(|a, b| a.0.total_cmp(&b.0));
            let n = v.len();
            if n % 2 == 1 { v.swap_remove(n / 2).1 } else { div(add(v[n / 2 - 1].1.clone(), v[n / 2].1.clone()), num(2.0)) }
        }
        ("cov" | "Cov" | "corr", [a, b]) => {
            let (a, b) = (items(&mut x, a)?, items(&mut x, b)?);
            if a.len() != b.len() {
                return Some(Err("2 つの並びの個数が違います".into()));
            }
            if op == "corr" { div(cross(&a, &b), call(Func::Sqrt, vec![mul(square(&a), square(&b))])) } else { cross(&a, &b) }
        }
        _ => return None,
    }))
}
