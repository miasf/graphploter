//! 独立な正規分布の乱数の 1 次式だけでできた条件の確率: $M=\frac1{36}\sum_{k=1}^{36}X_k$ の $P(|M-2|\le\frac14)$。
//!
//! どの条件も同じ 1 次式 $L=\sum d_iX_i$ の定数倍と数の和なら、$L\sim N(\sum d_i\mu_i,\sum d_i^2\sigma_i^2)$ の乱数 1 つの条件に直せる
//! （独立な正規分布の和は正規分布）。後は、乱数 1 つの区間の道が答える。
//!
//! 値が有限個の整数の乱数（二項・超幾何など）を 3 つ以上足した $P(\sum_{k=1}^{12}X_k\ge13)$ は、値ごとの確率を 1 つずつ畳み込む（[`lattice`]）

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

/// とびとびの値の乱数の 1 次式だけの条件の確率（どの条件も同じ 1 次式の定数倍と数の和で、係数の比が整数のとき）
pub(super) fn lattice(margins: &[(Expr, bool)], params: &Params) -> Option<f64> {
    /// 畳み込みの足し算の回数の目安（時間の守り）
    const WORK: f64 = 2e7;
    let sides: Vec<Side> = margins.iter().map(|m| side(&m.0, params)).collect::<Option<_>>()?;
    let base = &sides.first()?.terms;
    if base.len() < 3 {
        return None;
    }
    let unit = base[0].1;
    // 値 low, low + 1, … の確率
    let (mut low, mut chance, mut work) = (0i64, vec![1.0f64], 0.0);
    for (node, d) in base {
        let c = d / unit;
        if c == 0.0 || (c - c.round()).abs() > 1e-9 || c.abs() > 1000.0 {
            return None;
        }
        let c = c.round() as i64;
        let law = law_of_node(node)?.0;
        let last = match law {
            Dist::Binomial { n, .. } => n,
            Dist::Hypergeometric { drawn, .. } => drawn,
            _ => return None,
        };
        let one: Vec<f64> = (0..=last as i64).map(|k| law.pdf(k as f64)).collect();
        let step = c.unsigned_abs() as usize;
        let mut next = vec![0.0; chance.len() + step * (one.len() - 1)];
        work += chance.len() as f64 * one.len() as f64;
        if work > WORK || next.len() > 1_000_000 {
            return None;
        }
        for (i, p) in chance.iter().enumerate() {
            for (k, q) in one.iter().enumerate() {
                // 負の係数は、大きい値の側から
                next[i + step * if c > 0 { k } else { one.len() - 1 - k }] += p * q;
            }
        }
        low += if c > 0 { 0 } else { c * last as i64 };
        chance = next;
    }
    // 条件ごとの、和 s（unit を 1 とした値）での余裕
    let holds: Vec<(f64, f64, Option<(f64, f64)>, bool)> = sides
        .iter()
        .zip(margins)
        .map(|(s, (_, strict))| {
            let of = |n: &Expr| s.terms.iter().find(|t| t.0 == *n).map(|t| t.1);
            let r = of(&base[0].0)? / unit;
            let same = s.terms.len() == base.len() && base.iter().all(|(n, d)| of(n).is_some_and(|c| (c - r * d).abs() <= 1e-12 * c.abs()));
            let around = match &s.around {
                Some((rest, d)) => Some((constant(rest, params)?, *d)),
                None => None,
            };
            same.then_some((constant(&s.rest, params)?, r * unit, around, *strict))
        })
        .collect::<Option<_>>()?;
    let inside = |s: f64| {
        holds.iter().all(|(rest, r, around, strict)| {
            let v = rest + r * s;
            let (v, size) = around.map_or((v, rest.abs() + (r * s).abs()), |(a, d)| (a + d * v.abs(), a.abs() + rest.abs() + (r * s).abs()));
            // 境目の値は、丸めを除いて等号かどうかで
            if v.abs() <= 1e-9 * (1.0 + size) { !strict } else { v > 0.0 }
        })
    };
    // 小さいほうから足す（とても小さい確率の桁を残す）
    let mut kept: Vec<f64> = chance.iter().enumerate().filter(|(k, _)| inside((low + *k as i64) as f64)).map(|(_, p)| *p).collect();
    kept.sort_by(f64::total_cmp);
    Some(kept.iter().sum::<f64>().min(1.0))
}
