//! 面積・体積が 0 の集合の大きさ $\lvert A\rvert$: 「大きさ 0」と「有限個と分からない」を分ける。
//!
//! - 空と示せれば 0 個（$\{(x,y)\mid x^2+y^2=-1\}$）
//! - 条件の 1 つが、点 $p$ だけで 0 になる 2 次式（$x^2+y^2\le0$・$(x-1)^2+y^2=0$）なら、$p$ がほかの条件に合うかで 1 個か 0 個
//! - ほか（円・線分・曲線）は、個数を言わずに断る。面積の 0 は $\operatorname{area}(A)$・$\lambda(A)$ が答える

use crate::claim::is_vacant;
use crate::diff;
use crate::eval::Params;
use crate::logic::{conjuncts, substitute, tuple_of};
use crate::parser::{Expr, Formula, Rel, SetE};

pub(super) enum Size {
    Points(usize),
    /// 決められない理由
    Unknown(String),
}

pub(super) fn size(s: &SetE, dims: usize, params: &Params) -> Size {
    let names: Vec<String> = (0..dims).map(|k| format!("#flat{k}")).collect();
    let point = tuple_of(names.iter().map(|n| Expr::Var(n.clone())).collect());
    let cond = crate::logic::member(&point, s, &crate::expand::set_def).ok();
    if is_vacant(s, dims, params) {
        return Size::Points(0);
    }
    if let Some(cond) = &cond {
        let some = names.iter().rev().fold(cond.clone(), |f, n| Formula::Quant { exists: true, var: n.clone(), range: None, body: Box::new(f) });
        if crate::expand::trial(|| crate::judge::holds(&some, params)) == Some(false) {
            return Size::Points(0);
        }
        if let Some(n) = conjuncts(cond).into_iter().find_map(|f| lowest(f, &names, params)).and_then(|low| at_most_one(low, cond, &names, params)) {
            return Size::Points(n);
        }
    }
    let what = match dims {
        2 => "面積は 0 ですが、空集合とも有限個の点とも分からないので、個数を決められません（面積なら area(A)、曲線の長さなら length(A) と書いてください）",
        3 => "体積は 0 ですが、空集合とも有限個の点とも分からないので、個数を決められません（体積なら volume(A) と書いてください）",
        _ => "長さは 0 ですが、空集合とも有限個の点とも分からないので、個数を決められません（長さなら length(A) と書いてください）",
    };
    Size::Unknown(what.into())
}

/// 条件 `q ≤ 0`・`q = 0` の、下に凸な 2 次式 q の、いちばん低い点と、そこでの値の符号
struct Lowest {
    at: Vec<Expr>,
    sign: i32,
}

/// 1 つの等式・不等式から
fn lowest(f: &Formula, names: &[String], params: &Params) -> Option<Lowest> {
    let Formula::Chain(c) = f else { return None };
    let ([l, r], [rel]) = (c.exprs.as_slice(), c.rels.as_slice()) else { return None };
    let (l, r) = match rel {
        Rel::Eq | Rel::Le | Rel::Lt => (l, r),
        Rel::Ge | Rel::Gt => (r, l),
    };
    let ways = if *rel == Rel::Eq { vec![diff::sub(l.clone(), r.clone()), diff::sub(r.clone(), l.clone())] } else { vec![diff::sub(l.clone(), r.clone())] };
    ways.into_iter().find_map(|q| bottom(&q, names, params))
}

/// 2 次式 q が下に凸なら、その底。係数は、原点・軸の点での値から決め、ほかの点の値で 2 次式だと確かめる
fn bottom(q: &Expr, names: &[String], params: &Params) -> Option<Lowest> {
    let n = names.len();
    let at = |p: &[f64]| -> Option<f64> { super::number(&q.substitute(&|v: &str| names.iter().position(|m| m == v).map(|k| Expr::Num(p[k]))), params).filter(|v| v.is_finite()) };
    let unit = |list: &[(usize, f64)]| -> Vec<f64> {
        let mut p = vec![0.0; n];
        list.iter().for_each(|(k, v)| p[*k] += v);
        p
    };
    let zero = at(&unit(&[]))?;
    let (mut h, mut g) = (vec![vec![0.0; n]; n], vec![0.0; n]);
    for i in 0..n {
        let (a, b) = (at(&unit(&[(i, 1.0)]))?, at(&unit(&[(i, -1.0)]))?);
        h[i][i] = a + b - 2.0 * zero;
        g[i] = (a - b) / 2.0;
    }
    for i in 0..n {
        for j in 0..i {
            let v = at(&unit(&[(i, 1.0), (j, 1.0)]))? - zero - g[i] - g[j] - (h[i][i] + h[j][j]) / 2.0;
            (h[i][j], h[j][i]) = (v, v);
        }
    }
    let value = |p: &[f64]| -> f64 { zero + (0..n).map(|i| g[i] * p[i] + 0.5 * (0..n).map(|j| h[i][j] * p[i] * p[j]).sum::<f64>()).sum::<f64>() };
    for p in [[2.5, -1.25, 3.0], [-3.0, 4.5, -2.0], [0.5, 7.0, 1.5], [-6.0, -0.75, 5.0]] {
        let (want, got) = (at(&p[..n])?, value(&p[..n]));
        if (want - got).abs() > 1e-9 * (1.0 + want.abs()) {
            return None;
        }
    }
    // H p = −g を、正定値と確かめながら（消去の対角がどれも正）
    let mut m: Vec<Vec<f64>> = (0..n).map(|i| h[i].iter().copied().chain([-g[i]]).collect()).collect();
    for k in 0..n {
        if m[k][k] <= 1e-9 {
            return None;
        }
        for i in 0..n {
            if i != k {
                let by = m[i][k] / m[k][k];
                for j in k..=n {
                    let v = m[k][j];
                    m[i][j] -= by * v;
                }
            }
        }
    }
    // 底の座標は、書いた式と同じだと確かめられる簡単な分数だけ
    let at = (0..n).map(|k| fraction(m[k][n] / m[k][k])).collect::<Option<Vec<Expr>>>()?;
    let sign = crate::belongs::order(&put(q, names, &at), &Expr::Num(0.0), params)?;
    Some(Lowest { at, sign })
}

fn put(e: &Expr, names: &[String], at: &[Expr]) -> Expr {
    e.substitute(&|v: &str| names.iter().position(|n| n == v).map(|k| at[k].clone()))
}

/// 分母の小さい分数（そうでなければ None）
fn fraction(v: f64) -> Option<Expr> {
    let d = (1..=1000u32).map(f64::from).find(|d| (v * d - (v * d).round()).abs() <= 1e-10 * (1.0 + (v * d).abs()))?;
    let n = (v * d).round() + 0.0;
    let whole = if n < 0.0 { Expr::Neg(Box::new(Expr::Num(-n))) } else { Expr::Num(n) };
    Some(if d == 1.0 { whole } else { diff::div(whole, Expr::Num(d)) })
}

/// 底で値がちょうど 0 なら、集合の点は底だけ（底がほかの条件に合えば 1 個）。底で正なら空。負なら点は 1 つでない
fn at_most_one(low: Lowest, cond: &Formula, names: &[String], params: &Params) -> Option<usize> {
    match low.sign {
        1 => Some(0),
        0 => {
            let here = substitute(cond, &|v: &str| names.iter().position(|n| n == v).map(|k| low.at[k].clone()));
            crate::belongs::holds(&here, params).map(usize::from)
        }
        _ => None,
    }
}
