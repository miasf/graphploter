//! 点の値を取る関数から作った数の式だけの行 $p(t)\cdot(1,0,0,0,1)$・$\lVert p(t)\rVert$（$p(t)=(\cos t,\sin t,\cos2t,\sin2t,t)$）。
//!
//! 媒介変数 $t$ だけの式は複素平面の曲線 $e^{it}$ と読むので、値が実数の内積・長さは、実軸の上の線分につぶれて値の変わり方が見えなかった。
//! 点（ベクトル）の内積・長さで値が実数と分かるときは、横が $t$・縦が値のグラフ $(t,\ p(t)\cdot v)$ にする。
//! $t+\cos t$ のような、点の出てこない実数の式は `equation.rs` の `real_graph` が同じグラフにする

use super::{Row, Shaped};
use crate::functions::Func;
use crate::parser::{BinOp, Expr};

/// 展開すると点（2 成分以上の組）か
fn point(e: &Expr, row: &Row) -> bool {
    matches!(crate::expand::isolated(|| crate::expand::expand(e, row.params)), Ok(Expr::Tuple(v)) if v.len() > 1)
}

/// 点の内積か長さ（と、その実数の四則・累乗）か。どこかに点があれば `found` を立てる
fn real(e: &Expr, row: &Row, found: &mut bool) -> bool {
    match e {
        Expr::Num(_) => true,
        Expr::Const(c) => !matches!(c, crate::parser::Constant::I),
        Expr::Var(n) => row.params.get(n).is_some_and(|v| v.im == 0.0) || crate::equation::is_param_var(n),
        Expr::Neg(a) => real(a, row, found),
        Expr::Op { op, args } if op == "norm" && args.len() == 1 || op == "dot" && args.len() == 2 => {
            let made = args.iter().all(|a| point(a, row));
            *found |= made;
            made
        }
        Expr::Call(Func::Abs, args) if args.len() == 1 && point(&args[0], row) => {
            *found = true;
            true
        }
        Expr::Bin(BinOp::Mul, a, b) if point(a, row) && point(b, row) => {
            *found = true;
            true
        }
        Expr::Bin(BinOp::Pow, a, k) => real(a, row, found) && matches!(**k, Expr::Num(k) if k.fract() == 0.0),
        Expr::Bin(_, a, b) => real(a, row, found) && real(b, row, found),
        _ => false,
    }
}

pub(crate) fn row(row: &Row) -> Result<Shaped, String> {
    let s = row.source;
    // 内積・長さの書き方の無い行は、すぐ帰る
    if !(s.contains(['*', '·']) || s.contains("@norm(") || s.contains("@dot(") || s.contains("abs(")) || s.contains(['=', '<', '>', '≤', '≥', '≠', '∈', '⦃', ';', '⇔', '⇒', '↦']) {
        return Ok(Shaped::No);
    }
    let Ok(e) = crate::parser::parse_with(s, &crate::expand::names()) else { return Ok(Shaped::No) };
    let mut free = Vec::new();
    e.collect_vars(&mut free);
    free.retain(|n| !row.params.contains_key(n) && !crate::expand::is_defined(n));
    let [t] = free.as_slice() else { return Ok(Shaped::No) };
    let mut found = false;
    if !crate::equation::is_param_var(t) || !real(&e, row, &mut found) || !found {
        return Ok(Shaped::No);
    }
    // 成分の数が合わない内積などは、今までの道の誤りで
    if !matches!(crate::expand::isolated(|| crate::expand::expand(&e, row.params)), Ok(v) if !matches!(v, Expr::Tuple(_) | Expr::Matrix { .. } | Expr::List(..))) {
        return Ok(Shaped::No);
    }
    let shown = crate::expand::screen_name(t).to_string();
    crate::expand::add_note(&format!("横が {shown}、縦が値のグラフ"));
    Ok(Shaped::Rewrite(format!("({},({s}))", super::written(t))))
}
