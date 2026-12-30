//! 辺に値の無い点のある ∀ の文。
//!
//! $\forall x\in\mathbb R\ \frac{x^2-1}{x-1}=x+1$ は、$x=1$ で左辺に値が無いので成り立たない（極限の主張と同じ決まり）。
//! 割り算の分母が 0・対数の中身が 0 以下・根号の中身が負になる点を、書きやすい数の中か、方程式の正確な解で探す。
//! 正確な計算で「値が無い」と言える点だけを反例にする。見つからなければ、何も言わない

use super::real_zeros;
use crate::eval::Params;
use crate::functions::Func;
use crate::parser::{BinOp, Chain, Constant, Expr, Formula, Rel, SetE};

fn chain(l: &Expr, r: Rel) -> Formula {
    Formula::Chain(Chain { exprs: vec![l.clone(), Expr::Num(0.0)], rels: vec![r], pos: vec![0; 2] })
}

fn var(v: &str) -> Expr {
    Expr::Var(v.into())
}

/// 値の無い点（∀ の文字の値の全部）と、値の無い辺の番号
pub(crate) fn decide(f: &Formula, params: &Params) -> Option<(Vec<(String, Expr)>, usize)> {
    let f = &super::induction::unfolded(f);
    // 複素数の文では、負の数の対数・根号にも値がある
    if format!("{f:?}").contains("Const(I)") {
        return None;
    }
    let mut heads: Vec<(&str, Option<&SetE>)> = Vec::new();
    let mut body = f;
    while let Formula::Quant { exists: false, var, range, body: inner } = body {
        heads.push((var, range.as_deref()));
        body = inner;
    }
    // 仮定つきの文 v ≠ 0 ⇒ … は、仮定の成り立つ点で
    let (given, body) = match body {
        Formula::Implies(a, b) => (Some(&**a), &**b),
        b => (None, b),
    };
    let Formula::Chain(Chain { exprs, .. }) = body else { return None };
    let names: Vec<&str> = heads.iter().map(|h| h.0).collect();
    for (k, e) in exprs.iter().enumerate() {
        let mut bad = Vec::new();
        parts(e, &names, &mut bad);
        for (inside, rel) in bad {
            let found = match heads.as_slice() {
                [(v, range)] if super::dims(*range) == 1 => point(&inside, rel, v, *range, given, params).map(|x| vec![x]),
                _ => points(&inside, rel, &heads, given, params),
            };
            if let Some(at) = found {
                return Some((names.iter().map(|n| n.to_string()).zip(at).collect(), k));
            }
        }
    }
    None
}

/// 文字が 2 つ以上（またはベクトル）のとき: 書きやすい値の組から
fn points(inside: &Expr, rel: Rel, heads: &[(&str, Option<&SetE>)], given: Option<&Formula>, params: &Params) -> Option<Vec<Expr>> {
    /// 調べる組の数の上限
    const MOST: usize = 400;
    let minus = |v: f64| Expr::Neg(Box::new(Expr::Num(v)));
    let pools: Vec<Vec<Expr>> = heads
        .iter()
        .map(|(v, range)| {
            let n = super::dims(*range);
            // 条件に出ない文字は、値を 1 つだけ
            let numbers = vec![Expr::Num(1.0), Expr::Num(0.0), minus(1.0), Expr::Num(2.0)];
            let all: Vec<Expr> = if n == 1 {
                numbers
            } else {
                let unit = |k: usize| Expr::Tuple((0..n).map(|i| Expr::Num(if i == k { 1.0 } else { 0.0 })).collect());
                vec![unit(0), unit(n), unit(1)]
            };
            let inside_range = |x: &Expr| match range {
                None | Some(SetE::Numbers('ℝ')) => true,
                Some(s) => crate::belongs::holds(&super::fill(&Formula::In(var(v), (*s).clone()), v, x), params) == Some(true),
            };
            let mut all: Vec<Expr> = all.into_iter().filter(inside_range).collect();
            if !inside.uses_var(v) && given.is_none() {
                all.truncate(1);
            }
            all
        })
        .collect();
    let total = pools.iter().map(Vec::len).product::<usize>();
    (0..total.min(MOST)).find_map(|mut code| {
        let at: Vec<Expr> = pools
            .iter()
            .map(|p| {
                let x = p[code % p.len()].clone();
                code /= p.len();
                x
            })
            .collect();
        let put = |e: &Expr| e.substitute(&|n| heads.iter().position(|h| h.0 == n).map(|k| at[k].clone()));
        let meant = given.is_none_or(|g| crate::belongs::holds(&heads.iter().zip(&at).fold(g.clone(), |g, (h, x)| super::fill(&g, h.0, x)), params) == Some(true));
        (meant && hollow(&put(inside), rel, params)).then_some(at)
    })
}

/// 数の式の条件「u rel 0」が、正確な計算で成り立つか
fn hollow(u: &Expr, rel: Rel, params: &Params) -> bool {
    match rel {
        Rel::Eq => crate::belongs::is_exact_zero(u, params),
        r => crate::belongs::holds(&chain(u, r), params) == Some(true),
    }
}

/// 値が無くなる条件「中身 rel 0」を全部。文字 `v` の全部のほかに束縛された文字のある所（積分・和の中）は見ない
fn parts(e: &Expr, v: &[&str], out: &mut Vec<(Expr, Rel)>) {
    if !v.iter().any(|v| e.uses_var(v)) {
        return;
    }
    match e {
        Expr::Neg(a) => parts(a, v, out),
        Expr::Bin(op, a, b) => {
            parts(a, v, out);
            parts(b, v, out);
            match op {
                BinOp::Div => out.push(((**b).clone(), Rel::Eq)),
                BinOp::Pow if matches!(&**b, Expr::Num(k) if *k < 0.0) || matches!(&**b, Expr::Neg(k) if matches!(**k, Expr::Num(k) if k > 0.0)) => out.push(((**a).clone(), Rel::Eq)),
                _ => {}
            }
        }
        Expr::Call(f, args) => {
            args.iter().for_each(|a| parts(a, v, out));
            let [u] = args.as_slice() else { return };
            match f {
                Func::Ln | Func::Log10 => out.push((u.clone(), Rel::Le)),
                Func::Sqrt => out.push((u.clone(), Rel::Lt)),
                Func::Tan | Func::Sec => out.push((Expr::Call(Func::Cos, vec![u.clone()]), Rel::Eq)),
                Func::Cot | Func::Csc => out.push((Expr::Call(Func::Sin, vec![u.clone()]), Rel::Eq)),
                _ => {}
            }
        }
        // 積分の中の、積分の文字を含まない分母（$\int_{-1}^1\frac xa\,dx$ の a = 0）
        Expr::Binder { op, var, args, body } if op == "int" && !v.contains(&var.as_str()) => {
            args.iter().for_each(|a| parts(a, v, out));
            let mut inner = Vec::new();
            parts(body, v, &mut inner);
            out.extend(inner.into_iter().filter(|(e, r)| *r == Rel::Eq && !e.uses_var(var)));
        }
        _ => {}
    }
}

/// 範囲の中の、条件に合う点。書きやすい数から
fn point(inside: &Expr, rel: Rel, v: &str, range: Option<&SetE>, given: Option<&Formula>, params: &Params) -> Option<Expr> {
    let half = |n: f64| Expr::Bin(BinOp::Div, Box::new(Expr::Num(n)), Box::new(Expr::Num(2.0)));
    let pi = |n: f64| Expr::Bin(BinOp::Div, Box::new(Expr::Const(Constant::Pi)), Box::new(Expr::Num(n)));
    let mut tries = vec![Expr::Num(0.0), Expr::Num(1.0), Expr::Neg(Box::new(Expr::Num(1.0))), Expr::Num(2.0), Expr::Neg(Box::new(Expr::Num(2.0))), half(1.0), Expr::Neg(Box::new(half(1.0))), pi(2.0), pi(1.0), pi(4.0)];
    if rel == Rel::Eq {
        tries.extend(real_zeros::solutions(v, range, &chain(inside, Rel::Eq), params).unwrap_or_default().into_iter().filter_map(|r| r.exact));
    }
    let at = |e: &Expr, x: &Expr| e.substitute(&|n| (n == v).then(|| x.clone()));
    tries.into_iter().find(|x| {
        let member = match range {
            None => true,
            Some(SetE::Numbers('ℝ')) => true,
            Some(s) => crate::belongs::holds(&super::fill(&Formula::In(var(v), s.clone()), v, x), params) == Some(true),
        };
        let meant = given.is_none_or(|g| crate::belongs::holds(&super::fill(g, v, x), params) == Some(true));
        member && meant && hollow(&at(inside, x), rel, params)
    })
}
