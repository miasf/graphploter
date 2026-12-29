//! 独立な正規分布の乱数の 1 次式だけでできた条件の確率: $M=\frac1{36}\sum_{k=1}^{36}X_k$ の $P(|M-2|\le\frac14)$。
//!
//! どの条件も同じ 1 次式 $L=\sum d_iX_i$ の定数倍と数の和なら、$L\sim N(\sum d_i\mu_i,\sum d_i^2\sigma_i^2)$ の乱数 1 つの条件に直せる
//! （独立な正規分布の和は正規分布）。後は、乱数 1 つの区間の道が答える

use super::*;

/// 条件の中の 1 次式と、それをくるむ絶対値
struct Side {
    rest: Expr,
    /// 絶対値の係数（絶対値が無ければ None）
    around: Option<(Expr, f64)>,
    terms: Vec<(Expr, f64)>,
}

fn side(margin: &Expr, params: &Params) -> Option<Side> {
    let is_abs = |e: &Expr| matches!(e, Expr::Call(Func::Abs, a) if random(&a[0]));
    let l = linear(margin, params, &|e| is_draw(e) || is_abs(e))?;
    match l.terms.as_slice() {
        [(Expr::Call(Func::Abs, a), d)] => {
            let inner = linear(&a[0], params, &is_draw)?;
            Some(Side { rest: inner.rest, around: Some((l.rest, *d)), terms: inner.terms })
        }
        t if t.iter().all(|(n, _)| is_draw(n)) => Some(Side { rest: l.rest, around: None, terms: l.terms }),
        _ => None,
    }
}

/// 2 つ以上の乱数の 1 次式の条件を、乱数 1 つの条件に（直せなければ None）
pub(super) fn merged(margins: &[(Expr, bool)], params: &Params) -> Option<Vec<(Expr, bool)>> {
    let sides: Vec<Side> = margins.iter().map(|m| side(&m.0, params)).collect::<Option<_>>()?;
    let base = &sides.first()?.terms;
    if base.len() < 2 || base.iter().any(|t| t.1 == 0.0) {
        return None;
    }
    let (mut mean, mut var) = (0.0, 0.0);
    for (node, d) in base {
        let (Dist::Normal { mean: m, var: v }, _) = law_of_node(node)? else { return None };
        mean += d * m;
        var += d * d * v;
    }
    let Expr::Call(Func::RandAt, first) = &base[0].0 else { return None };
    let mut args = first.clone();
    // 値（標本）は引かない。分布だけの節
    (args[1], args[2]) = (num(mean), num(var));
    let one = Expr::Call(Func::RandAt, args);
    sides
        .iter()
        .zip(margins)
        .map(|(s, (_, strict))| {
            if s.terms.len() != base.len() {
                return None;
            }
            let of = |n: &Expr| s.terms.iter().find(|t| t.0 == *n).map(|t| t.1);
            let r = of(&base[0].0)? / base[0].1;
            if !base.iter().all(|(n, d)| of(n).is_some_and(|c| (c - r * d).abs() <= 1e-12 * c.abs())) {
                return None;
            }
            let inside = add(s.rest.clone(), mul(num(r), one.clone()));
            Some((
                match &s.around {
                    None => inside,
                    Some((rest, d)) => add(rest.clone(), mul(num(*d), call(Func::Abs, vec![inside]))),
                },
                *strict,
            ))
        })
        .collect()
}
