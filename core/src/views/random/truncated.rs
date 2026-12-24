//! 端に座標の入った条件つきの平均 $y=E[Z\mid Z>x]$・$E[X^2\mid X<x]$・$E[X\mid a<X<b]$ を、x の式に（文書 36 の RG9）。
//!
//! $E[g(N)\mid N\in I]=\dfrac{E[g(N)\mathbf 1_I]}{P(N\in I)}$ で、g が N の多項式なら、分子はべきごとの切り取った積率 $E[N^k\mathbf 1_{N>v}]$ の和。これは
//! 分布ごとに閉じた式がある（[`above`]・[`below`]）:
//!
//! - 正規: $u=\frac{v-m}s$ と置くと $J_0=Q(u)$・$J_1=\varphi(u)$・$J_k=u^{k-1}\varphi(u)+(k-1)J_{k-2}$（部分積分）
//! - 一様: べきの差。ガンマ（指数・カイ二乗も）・ベータ: べきを掛けると、母数をずらした同じ種類の分布の裾
//! - 書き並べた値: 値ごとの場合分けの和
//!
//! 作れない形（2 つ以上の乱数・多項式でない量・ほかの分布）は `None`（今までの、点ごとの標本の平均）

use fieldnum::dist::{ln_gamma, Dist};

use super::closed::polynomial;
use super::expect::{atoms_of, nodes};
use super::*;

/// 場合分けの和にする値の数の目安
const VALUES: usize = 64;

fn pow(e: &Expr, k: usize) -> Expr {
    match k {
        0 => num(1.0),
        1 => e.clone(),
        k => bin(BinOp::Pow, e.clone(), num(k as f64)),
    }
}

fn scaled(c: f64, e: Expr) -> Expr {
    if c == 1.0 { e } else { mul(num(c), e) }
}

fn binomial(n: usize, k: usize) -> f64 {
    (0..k).fold(1.0, |b, j| b * (n - j) as f64 / (j + 1) as f64)
}

/// 標準正規の $E[U^k\mathbf 1_{U>u}]$
fn normal_above(k: usize, u: &Expr) -> Expr {
    let phi = || mul(num(0.398_942_280_401_432_7), call(Func::Exp, vec![mul(num(-0.5), pow(u, 2))]));
    match k {
        0 => mul(num(0.5), call(Func::Erfc, vec![mul(num(std::f64::consts::FRAC_1_SQRT_2), u.clone())])),
        1 => phi(),
        k => add(mul(pow(u, k - 1), phi()), scaled((k - 1) as f64, normal_above(k - 2, u))),
    }
}

/// 正規分布 $m+sU$ の切り取った積率（`up` なら $U>u$、でなければ $U<u$）
fn normal(k: usize, mean: f64, sd: f64, v: &Expr, up: bool) -> Expr {
    let u = div(sub(v.clone(), num(mean)), num(sd));
    // U < u は −U > −u
    let side = if up { u } else { Expr::Neg(Box::new(u)) };
    (0..=k)
        .filter_map(|j| {
            let sign = if !up && j % 2 == 1 { -1.0 } else { 1.0 };
            let c = binomial(k, j) * mean.powi((k - j) as i32) * sd.powi(j as i32) * sign;
            (c != 0.0).then(|| scaled(c, normal_above(j, &side)))
        })
        .reduce(add)
        .unwrap_or(num(0.0))
}

/// $E[N^k\mathbf 1_{N>v}]$（`up`。`strict` でなければ $N\ge v$）か $E[N^k\mathbf 1_{N<v}]$
fn moment(node: &Expr, k: usize, (v, strict): &(Expr, bool), up: bool) -> Option<Expr> {
    let Some((law, _)) = law_of_node(node) else {
        // 書き並べた値
        let atoms = atoms_of(node).filter(|a| a.len() <= VALUES)?;
        let term = |(at, p): &(f64, f64)| {
            let gap = if up { sub(num(*at), v.clone()) } else { sub(v.clone(), num(*at)) };
            // 端の値を含むかは、丸めの幅の半分だけずらして決める
            let slack = 1e-9 * at.abs().max(1.0);
            when(add(gap, num(if *strict { -slack } else { slack })), num(p * at.powi(k as i32)), num(0.0))
        };
        return atoms.iter().map(term).reduce(add);
    };
    let positive = |e: Expr| call(Func::Max, vec![e, num(0.0)]);
    let clamp = |e: Expr, a: f64, b: f64| call(Func::Min, vec![call(Func::Max, vec![e, num(a)]), num(b)]);
    let gamma = |k0: f64, theta: f64| {
        let s = k0 + k as f64;
        let c = theta.powi(k as i32) * (ln_gamma(s) - ln_gamma(k0)).exp();
        scaled(c, call(if up { Func::GammaRegQ } else { Func::GammaRegP }, vec![num(s), div(positive(v.clone()), num(theta))]))
    };
    Some(match law {
        Dist::Normal { mean, var } if var > 0.0 => normal(k, mean, var.sqrt(), v, up),
        Dist::Uniform { a, b } => {
            let c = clamp(v.clone(), a, b);
            let n = (k + 1) as f64;
            let (hi, lo) = if up { (num(b.powi(k as i32 + 1)), pow(&c, k + 1)) } else { (pow(&c, k + 1), num(a.powi(k as i32 + 1))) };
            div(sub(hi, lo), num(n * (b - a)))
        }
        Dist::Exp { rate } => gamma(1.0, 1.0 / rate),
        Dist::Gamma { k, theta } => gamma(k, theta),
        Dist::Beta { a, b } => {
            let c = (0..k).fold(1.0, |c, j| c * (a + j as f64) / (a + b + j as f64));
            let x = clamp(v.clone(), 0.0, 1.0);
            let s = a + k as f64;
            scaled(c, if up { call(Func::BetaReg, vec![sub(num(1.0), x), num(b), num(s)]) } else { call(Func::BetaReg, vec![x, num(s), num(b)]) })
        }
        _ => return None,
    })
}

/// 条件つきの平均（`spread` なら分散）の式
pub(super) fn conditional(g: &Expr, cond: &Expr, spread: bool, params: &Params) -> Option<Expr> {
    // 乱数 1 つと、その 1 次の不等式だけ
    let (mut node, mut low, mut high): (Option<Expr>, Option<(Expr, bool)>, Option<(Expr, bool)>) = (None, None, None);
    for (margin, strict) in events_of(cond)? {
        let l = linear(&margin, params, &is_draw)?;
        let [(n, d)] = l.terms.as_slice() else { return None };
        if *d == 0.0 || node.as_ref().is_some_and(|m| m != n) {
            return None;
        }
        node = Some(n.clone());
        let edge = div(Expr::Neg(Box::new(l.rest)), num(*d));
        let (side, f) = if *d > 0.0 { (&mut low, Func::Max) } else { (&mut high, Func::Min) };
        *side = Some(match side.take() {
            None => (edge, strict),
            Some((e, s)) if s == strict => (call(f, vec![e, edge]), s),
            Some(_) => return None,
        });
    }
    let node = node?;
    if nodes(g)?.iter().any(|n| *n != node) || !free_vars(g, params).is_empty() {
        return None;
    }
    // 1 次式の係数は、そのまま。ほかは差分から読んだ多項式
    let coefficients = match linear(g, params, &is_draw).and_then(|l| Some((constant(&l.rest, params)?, l.terms))) {
        Some((c, t)) if t.len() == 1 => vec![c, t[0].1],
        _ => polynomial(&g.rewrite(&|n: &Expr| (*n == node).then(|| Expr::Var(super::closed::V.into()))), params)?,
    };
    let share = |k: usize| -> Option<Expr> {
        match (&low, &high) {
            (Some(l), None) => moment(&node, k, l, true),
            (None, Some(h)) => moment(&node, k, h, false),
            (Some(l), Some(h)) => {
                // 上の裾どうし・下の裾どうしの差のうち、桁の落ちないほう
                let outside = |e: &(Expr, bool)| (e.0.clone(), !e.1);
                let upper = sub(moment(&node, k, l, true)?, moment(&node, k, &outside(h), true)?);
                let lower = sub(moment(&node, k, h, false)?, moment(&node, k, &outside(l), false)?);
                let middle = law_of_node(&node).map_or(0.0, |(_, m)| m);
                let both = when(sub(l.0.clone(), num(middle)), upper, lower);
                Some(when(sub(h.0.clone(), l.0.clone()), both, num(0.0)))
            }
            _ => None,
        }
    };
    let of = |c: &[f64]| -> Option<Expr> {
        let mut out: Option<Expr> = None;
        for (k, c) in c.iter().enumerate().filter(|c| *c.1 != 0.0) {
            let t = scaled(*c, share(k)?);
            out = Some(out.take().map_or(t.clone(), |o| add(o, t)));
        }
        out.or(Some(num(0.0)))
    };
    let whole = share(0)?;
    let mean = div(of(&coefficients)?, whole.clone());
    if !spread {
        return Some(mean);
    }
    let mut square = vec![0.0; 2 * coefficients.len() - 1];
    for (i, a) in coefficients.iter().enumerate() {
        coefficients.iter().enumerate().for_each(|(j, b)| square[i + j] += a * b);
    }
    Some(sub(div(of(&square)?, whole), bin(BinOp::Pow, mean, num(2.0))))
}
