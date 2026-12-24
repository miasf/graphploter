//! 集合の列 $A_n$・集合の族 $A_t$ の端が、$n\to\infty$・$t\to a+$・$t\to a-$ で、どちら側からどこへ近づくか。
//!
//! 近づく側は、差の逆数の極限 $\lim\frac1{e-L}$ が $+\infty$ か $-\infty$ かで決める（厳密値の道）。$e-L$ が 0 に近づくので、逆数が $\pm\infty$ へ
//! 行くことと、ある所から先でいつも同じ側にあることは同じ。標本の値だけでは決めない（$1+\frac1{n^2}-\frac{10^{-9}}n$ は、番号 $10^9$ までは 1 より大きい）。
//! 標本は、$(-1)^{2m}$ のような変わらない式を見つけるためと、値が実数かを見るためにだけ使う

use super::exprs::{self, add, div, mul, num, sub, var};
use crate::eval::Params;
use crate::functions::Func;
use crate::parser::{BinOp, Expr};

/// 類の中の番号の文字
const STEP: &str = "#step";
/// 端の動きを見る、類の中の番号: 続いた所と、遠い所
pub(super) const NEAR: std::ops::Range<i64> = 1..100;
pub(super) const FAR: [f64; 6] = [1e3, 1e4, 1e5, 1e6, 3e6, 1e7];

/// 文字の動き方
#[derive(Debug, Clone)]
pub(in crate::views) enum Class {
    /// 番号 $n=pm+j$、$m\to\infty$
    Index { p: i64, j: i64 },
    /// 実数の文字 $t\to a+$（`side` が 1）・$t\to a-$（−1）。`to` は $\pm\infty$ でもよい
    Side { to: Expr, side: i32 },
}

/// 端の動き
#[derive(Debug, Clone)]
pub(super) enum Way {
    /// 変わらない
    Still(Expr),
    /// 値に、下から（−1）・上から（1）近づく。ちょうどは取らない
    Toward(Expr, i32),
    /// ±∞ へ
    Away(i32),
}

impl Class {
    /// 近づいていく標本の値
    pub(in crate::views) fn samples(&self, params: &Params) -> Option<Vec<f64>> {
        Some(match self {
            Class::Index { p, j } => {
                let at = |m: f64| *p as f64 * m + *j as f64;
                NEAR.map(|m| at(m as f64)).chain(FAR.iter().map(|m| at(*m))).collect()
            }
            Class::Side { to, side } => match to.infinity_sign() {
                Some(s) => (4..44).map(|k| f64::from(s) * 2f64.powi(k)).collect(),
                None => {
                    let a = exprs::value(to, params)?;
                    // 0 でない a では、a の丸めの大きさより近づけない
                    let last = if a == 0.0 { 40 } else { 28 };
                    (6..last).map(|k| a + f64::from(*side) * a.abs().max(1.0) * 2f64.powi(-k)).collect()
                }
            },
        })
    }
}

/// 類の中で符号の変わらない $(-1)^{pm+j}$ を、その値に（$\frac{(-1)^n}n$ の極限が求まるように）
pub(in crate::views) fn settled_signs(e: &Expr, n: &str, params: &Params) -> Expr {
    e.rewrite(&|x| {
        let Expr::Bin(BinOp::Pow, a, k) = x else { return None };
        if a.uses_var(n) || !k.uses_var(n) || exprs::value(a, params) != Some(-1.0) {
            return None;
        }
        let ks: Vec<f64> = NEAR.map(|m| m as f64).collect();
        let v = exprs::values(x, n, &ks, params)?;
        (v[0].abs() == 1.0 && v.iter().all(|s| *s == v[0])).then(|| num(v[0]))
    })
}

/// 文字が、$(-1)^n$・三角関数・余りの中にだけ出る式か。標本で変わらなければ、いつも同じ値とみなす
/// （$1+e^{-1000n}$ は、丸めで変わらなく見えるだけ）
fn periodic(e: &Expr, n: &str) -> bool {
    if !e.uses_var(n) {
        return true;
    }
    match e {
        Expr::Neg(a) => periodic(a, n),
        Expr::Bin(BinOp::Pow, a, k) if k.uses_var(n) => {
            let one = |e: &Expr| matches!(e, Expr::Num(v) if v.abs() == 1.0);
            one(a) || matches!(&**a, Expr::Neg(b) if one(b))
        }
        Expr::Bin(_, a, b) => periodic(a, n) && periodic(b, n),
        Expr::Call(Func::Sin | Func::Cos | Func::Mod, _) => true,
        Expr::Call(_, a) => a.iter().all(|a| periodic(a, n)),
        _ => false,
    }
}

/// 段のある関数・絶対値・大きいほうを、近づく側での式に（$\lfloor5/n\rfloor$ → 0、$\lvert t\rvert$ → $-t$）。決まらない所はそのまま
fn smoothed(e: &Expr, n: &str, class: &Class, params: &Params) -> Expr {
    e.rewrite(&|x| {
        let Expr::Call(f, args) = x else { return None };
        if !x.uses_var(n) {
            return None;
        }
        let go = |a: &Expr| smoothed(a, n, class, params);
        match (f, args.as_slice()) {
            (Func::Floor | Func::Ceil | Func::Sign | Func::Abs, [a]) => {
                let a = go(a);
                // 近づく先と、近づく側（変わらないなら 0）
                let (to, side) = match way(&a, n, class, params)? {
                    Way::Still(l) => (Some(l), 0),
                    Way::Toward(l, s) => (Some(l), s),
                    Way::Away(s) => (None, s),
                };
                let sign = |v: f64| if v == 0.0 { side } else { v.signum() as i32 };
                let v = to.as_ref().map(|l| exact(l, params)).map_or(Some(f64::from(side) * f64::INFINITY), |v| v)?;
                match f {
                    Func::Sign => Some(num(f64::from(sign(v)))),
                    Func::Abs => Some(if sign(v) < 0 { sub(num(0.0), a) } else { a }),
                    _ if v.is_infinite() => None,
                    Func::Floor => Some(num(if v.fract() == 0.0 && side < 0 { v - 1.0 } else { v.floor() })),
                    _ => Some(num(if v.fract() == 0.0 && side > 0 { v + 1.0 } else { v.ceil() })),
                }
            }
            (Func::Max | Func::Min, [a, b]) => {
                let (a, b) = (go(a), go(b));
                let v = match way(&sub(a.clone(), b.clone()), n, class, params)? {
                    Way::Still(l) => exact(&l, params)?,
                    Way::Toward(l, s) => Some(exact(&l, params)?).filter(|v| *v != 0.0).unwrap_or(f64::from(s)),
                    Way::Away(s) => f64::from(s),
                };
                Some(if (v >= 0.0) == (*f == Func::Max) { a } else { b })
            }
            _ => None,
        }
    })
}

/// 値。整数との差が丸めほどしか無ければ、有理数として読めるときだけ
fn exact(e: &Expr, params: &Params) -> Option<f64> {
    let v = exprs::value(e, params)?;
    if v.is_finite() && (v - v.round()).abs() < 1e-9 {
        let q = crate::belongs::exact_rational(e, params)?;
        let (whole, rest) = (q.floor(), q.clone());
        return Some(if crate::exact::num::Rat::from(whole) == rest { v.round() } else { v });
    }
    Some(v)
}

/// 端の式 `e`（文字 `n`）の動き
pub(super) fn way(e: &Expr, n: &str, class: &Class, params: &Params) -> Option<Way> {
    if !e.uses_var(n) {
        return Some(Way::Still(e.clone()));
    }
    if let Class::Index { .. } = class {
        let ks = class.samples(params)?;
        let v = exprs::values(e, n, &ks, params)?;
        if v.iter().any(|v| v.is_nan()) {
            return None;
        }
        if v.iter().all(|x| *x == v[0]) && periodic(e, n) {
            return Some(Way::Still(exprs::put(e, n, &num(ks[0]))));
        }
    }
    let e = crate::expand::expand(e, params).ok()?;
    let e = smoothed(&e, n, class, params);
    if !e.uses_var(n) {
        return Some(Way::Still(e));
    }
    let (inner, at) = match class {
        Class::Index { p, j } => {
            let inner = settled_signs(&exprs::put(&e, n, &add(mul(num(*p as f64), var(STEP)), num(*j as f64))), STEP, params);
            if !inner.uses_var(STEP) {
                return Some(Way::Still(inner));
            }
            (inner, STEP)
        }
        Class::Side { .. } => {
            let v = exprs::values(&e, n, &class.samples(params)?, params)?;
            if v[v.len() / 2..].iter().any(|v| v.is_nan()) {
                return None;
            }
            (e, n)
        }
    };
    let limit = |e: &Expr| match class {
        Class::Index { .. } => exprs::limit_at_infinity(e, at, params),
        Class::Side { to, side } => exprs::limit_at(e, at, to, *side, params),
    };
    match limit(&inner)? {
        Err(s) => Some(Way::Away(s)),
        Ok(l) => {
            exprs::value(&l, params).filter(|v| v.is_finite())?;
            let gap = sub(inner, l.clone());
            if exprs::is_zero(&gap, at, params) {
                return Some(Way::Still(l));
            }
            match limit(&div(num(1.0), gap))? {
                Err(s) => Some(Way::Toward(l, s)),
                Ok(_) => None,
            }
        }
    }
}

/// ある番号・ある所から先で、いつも正（1）・負（−1）と分かる式か
pub(in crate::views) fn sign_near(e: &Expr, n: &str, class: &Class, params: &Params) -> Option<i32> {
    let of = |v: f64| if v > 0.0 { 1 } else { -1 };
    match way(e, n, class, params)? {
        Way::Still(l) => exact(&l, params).map(|v| if v == 0.0 { 0 } else { of(v) }),
        Way::Toward(l, s) => exact(&l, params).map(|v| if v == 0.0 { s } else { of(v) }),
        Way::Away(s) => Some(s),
    }
}

/// 2 つの式の大きさ: $\lvert a/b\rvert$ が 0 へ（`Err(false)`）・∞ へ（`Err(true)`）・0 でない値へ（`Ok(値)`）
pub(in crate::views) fn compare_size(a: &Expr, b: &Expr, n: &str, class: &Class, params: &Params) -> Option<Result<Expr, bool>> {
    Some(match way(&div(a.clone(), b.clone()), n, class, params)? {
        Way::Away(_) => Err(true),
        Way::Still(l) | Way::Toward(l, _) => if exact(&l, params)? == 0.0 { Err(false) } else { Ok(l) },
    })
}
