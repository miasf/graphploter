//! 整数の点の集合の範囲を、1 次でない条件から決める（検算 qa9。1 次の不等式は [`crate::integer_ranges`]）。
//!
//! 整数だけの理由で有限個に決まるもの。どれも、入る点を外さない広めの箱を返す:
//!
//! - 1 つの積だけの等式 $cx^ay^b=n$（$n\ne0$）: どの文字も $\lvert n/c\rvert$ 以下
//! - 2 次形式の等式 $Ax^2+Bxy+Cy^2=n$（$n\ne0$）で、判別式 $D=B^2-4AC$ が平方数か負: $4An=(2Ax+By)^2-Dy^2$ は、
//!   $D=s^2$ なら 0 でない整数の積 $(2Ax+By+sy)(2Ax+By-sy)$ なので、どちらも $\lvert4An\rvert$ 以下。$D<0$ なら 0 以上の 2 つの和
//!   （$x^2-2y^2=1$ のような、平方数でない正の判別式は、限りなく解があるかもしれないので何も言わない）
//! - 0 以上の項の和 $x^2+y^2+z^2=28$・$\lvert x\rvert\le15$・$3x+5y=7$（$x,y\ge0$）: どの項も右辺以下
//! - 2 つの文字の $Bxy+Dx+Ey+F=0$（$\frac1x+\frac1y=\frac18$ の分母を払ったものなど）: $(Bx+E)(By+D)=DE-BF\ne0$ は 0 でない整数の積
//! - 1 つの文字のほかは、もう範囲の決まった等式 $x^2-14y^2=1$（$\lvert x\rvert\le15$）

use fieldnum::trees::CollectTree as _;
use crate::functions::Func;
use crate::logic::Op;
use crate::parser::{BinOp, Expr};
use std::collections::BTreeMap;

/// 係数の大きさの目安（ここまでの整数の計算は、丸めが無い）
const LARGE: f64 = 1e15;

/// 多項式: 文字ごとの指数（後ろの半分は $\lvert v\rvert$ の指数）→ 係数
type Terms = BTreeMap<Vec<u32>, f64>;

fn terms(e: &Expr, vars: &[String], value: &dyn Fn(&str) -> Option<f64>) -> Option<Terms> {
    let n = vars.len();
    let one = |k: usize| {
        let mut m = vec![0; 2 * n];
        m[k] = 1;
        Some(BTreeMap::from([(m, 1.0)]))
    };
    let number = |v: f64| (v.is_finite() && v.abs() < LARGE).then(|| if v == 0.0 { Terms::new() } else { BTreeMap::from([(vec![0; 2 * n], v)]) });
    let place = |v: &str| vars.iter().position(|w| w == v);
    let times = |a: &Terms, b: &Terms| {
        let mut out = Terms::new();
        for (p, x) in a {
            for (q, y) in b {
                let c = out.entry(p.iter().zip(q).map(|(i, j)| i + j).collect()).or_insert(0.0);
                *c += x * y;
                if c.abs() > LARGE {
                    return None;
                }
            }
        }
        out.retain(|_, c| *c != 0.0);
        (out.len() <= 200).then_some(out)
    };
    match e {
        Expr::Num(v) => number(*v),
        Expr::Var(v) => match place(v) {
            Some(k) => one(k),
            None => number(value(v)?),
        },
        Expr::Call(Func::Abs, a) => match a.as_slice() {
            [Expr::Var(v)] => one(n + place(v)?),
            _ => None,
        },
        Expr::Neg(a) => Some(terms(a, vars, value)?.into_iter().map(|(m, c)| (m, -c)).collect_tree()),
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            let (mut a, b) = (terms(a, vars, value)?, terms(b, vars, value)?);
            for (m, c) in b {
                *a.entry(m).or_insert(0.0) += if *op == BinOp::Add { c } else { -c };
            }
            a.retain(|_, c| *c != 0.0);
            a.values().all(|c| c.abs() < LARGE).then_some(a)
        }
        Expr::Bin(BinOp::Mul, a, b) => times(&terms(a, vars, value)?, &terms(b, vars, value)?),
        Expr::Bin(BinOp::Pow, a, k) => {
            let k = match terms(k, vars, value)?.iter().next() {
                None => 0.0,
                Some((m, c)) if m.iter().all(|d| *d == 0) => *c,
                _ => return None,
            };
            if k.fract() != 0.0 || !(0.0..=12.0).contains(&k) {
                return None;
            }
            let a = terms(a, vars, value)?;
            (0..k as u32).try_fold(number(1.0)?, |s, _| times(&s, &a))
        }
        _ => None,
    }
}

/// 0 でない整数 N を割り切る 1 つの項 $cx^ay^b$ の、文字と大きさの端 $\lvert x\rvert\le\lvert N/c\rvert^{1/a}$（`size` は $\lvert N\rvert$）
pub(crate) fn divisor_ends(e: &Expr, size: f64, vars: &[String], value: &dyn Fn(&str) -> Option<f64>) -> Vec<(usize, f64)> {
    let Some(t) = terms(e, vars, value) else { return Vec::new() };
    let mut parts = t.iter();
    let (Some((m, c)), None) = (parts.next(), parts.next()) else { return Vec::new() };
    if c.fract() != 0.0 {
        return Vec::new();
    }
    let n = vars.len();
    (0..n).map(|k| (k, m[k] + m[n + k])).filter(|p| p.1 > 0).map(|(k, d)| (k, wide((size / c.abs()).powf(1.0 / f64::from(d))))).collect()
}

/// 整数の係数の 1 次式の、文字ごとの係数と定数
pub(crate) fn linear(e: &Expr, vars: &[String], value: &dyn Fn(&str) -> Option<f64>) -> Option<(Vec<i128>, i128)> {
    let n = vars.len();
    let mut out = (vec![0i128; n], 0i128);
    for (m, c) in terms(e, vars, value)? {
        if c.fract() != 0.0 || m[n..].iter().any(|d| *d > 0) {
            return None;
        }
        match m[..n].iter().sum::<u32>() {
            0 => out.1 = c as i128,
            1 => out.0[m.iter().position(|d| *d == 1)?] = c as i128,
            _ => return None,
        }
    }
    Some(out)
}

/// 分数式の、分子と分母。等式 $\frac pq=0$ の解は $p=0$ の解に入る
fn fraction(e: &Expr, vars: &[String], value: &dyn Fn(&str) -> Option<f64>) -> Option<(Terms, Terms)> {
    let n = vars.len();
    if let Some(t) = terms(e, vars, value) {
        return Some((t, BTreeMap::from([(vec![0; 2 * n], 1.0)])));
    }
    let times = |a: &Terms, b: &Terms| {
        let mut out = Terms::new();
        for (p, x) in a {
            for (q, y) in b {
                *out.entry(p.iter().zip(q).map(|(i, j)| i + j).collect()).or_insert(0.0) += x * y;
            }
        }
        out.retain(|_, c| *c != 0.0);
        (out.len() <= 200 && out.values().all(|c| c.abs() < LARGE)).then_some(out)
    };
    match e {
        Expr::Neg(a) => fraction(a, vars, value).map(|(p, q)| (p.into_iter().map(|(m, c)| (m, -c)).collect_tree(), q)),
        Expr::Bin(op, a, b) => {
            let ((p, q), (r, s)) = (fraction(a, vars, value)?, fraction(b, vars, value)?);
            match op {
                BinOp::Add | BinOp::Sub => {
                    let mut out = times(&p, &s)?;
                    for (m, c) in times(&r, &q)? {
                        *out.entry(m).or_insert(0.0) += if *op == BinOp::Add { c } else { -c };
                    }
                    out.retain(|_, c| *c != 0.0);
                    Some((out, times(&q, &s)?))
                }
                BinOp::Mul => Some((times(&p, &r)?, times(&q, &s)?)),
                BinOp::Div if !r.is_empty() => Some((times(&p, &s)?, times(&q, &r)?)),
                _ => None,
            }
        }
        _ => None,
    }
}

/// $Bxy+Dx+Ey+F=0$ の、文字と大きさの端
fn hyperbola(t: &Terms, n: usize) -> Vec<(usize, f64)> {
    let own: Vec<usize> = (0..n).filter(|k| t.keys().any(|m| m[*k] > 0)).collect();
    let [i, j] = own[..] else { return Vec::new() };
    if t.keys().any(|m| m[n..].iter().any(|d| *d > 0) || m[i] > 1 || m[j] > 1) {
        return Vec::new();
    }
    let at = |a: u32, b: u32| t.iter().find(|(m, _)| m[i] == a && m[j] == b).map_or(0.0, |p| *p.1);
    let (b, d, e, f) = (at(1, 1), at(1, 0), at(0, 1), at(0, 0));
    let m = d * e - b * f;
    if b == 0.0 || m == 0.0 || m.abs() > LARGE {
        return Vec::new();
    }
    // |Bx + E| ≤ |m|、|By + D| ≤ |m|
    vec![(i, (m.abs() + e.abs()) / b.abs()), (j, (m.abs() + d.abs()) / b.abs())]
}

/// 端の数を、丸めの分だけ広めの整数に
fn wide(v: f64) -> f64 {
    (v * (1.0 + 1e-12) + 1e-9).floor()
}

/// `gap op 0` の条件で、文字ごとの範囲 `frame`（整数の点だけを見る）を狭める
pub(crate) fn tighten(gaps: &[(Expr, Op)], vars: &[String], value: &dyn Fn(&str) -> Option<f64>, frame: &mut [(f64, f64)]) {
    let n = vars.len();
    let list: Vec<(Terms, bool)> = gaps.iter().filter(|g| matches!(g.1, Op::Eq | Op::Le | Op::Lt)).filter_map(|(e, op)| Some((if *op == Op::Eq { fraction(e, vars, value)?.0 } else { terms(e, vars, value)? }, *op == Op::Eq))).filter(|t| t.0.values().all(|c| c.fract() == 0.0)).collect();
    let size = |f: &(f64, f64)| f.0.abs().max(f.1.abs());
    for _ in 0..n + 2 {
        let before = frame.to_vec();
        let mut cap = |k: usize, m: f64| {
            let m = wide(m.max(0.0));
            frame[k] = (frame[k].0.max(-m), frame[k].1.min(m));
        };
        for (t, equal) in &list {
            let free = vec![0; 2 * n];
            let c0 = t.get(&free).copied().unwrap_or(0.0);
            let parts: Vec<(&Vec<u32>, f64)> = t.iter().filter(|(m, _)| **m != free).map(|(m, c)| (m, *c)).collect();
            // 文字 k の指数（|v| の分も）
            let degree = |m: &[u32], k: usize| m[k] + m[n + k];
            if parts.is_empty() {
                continue;
            }
            // cxᵃyᵇ = n
            if let (true, [(m, c)], true) = (*equal, parts.as_slice(), c0 != 0.0) {
                (0..n).filter(|k| degree(m, *k) > 0).for_each(|k| cap(k, (c0 / c).abs().powf(1.0 / f64::from(degree(m, k)))));
            }
            // Ax² + Bxy + Cy² = n
            if *equal && c0 != 0.0 {
                quadratic(&parts, n, -c0).into_iter().for_each(|(k, m)| cap(k, m));
            }
            if *equal {
                hyperbola(t, n).into_iter().for_each(|(k, m)| cap(k, m));
            }
            // 0 以上の項の和
            for sign in if *equal { &[1.0, -1.0][..] } else { &[1.0] } {
                let good = |(m, c): &(&Vec<u32>, f64)| c * sign > 0.0 && (0..n).all(|k| m[k] % 2 == 0 || before[k].0 >= 0.0);
                if !parts.iter().all(good) {
                    continue;
                }
                let most = -c0 * sign;
                for (m, c) in &parts {
                    let own: Vec<usize> = (0..n).filter(|k| degree(m, *k) > 0).collect();
                    if let [k] = own.as_slice() {
                        cap(*k, (most.max(0.0) / c.abs()).powf(1.0 / f64::from(degree(m, *k))));
                    }
                }
            }
            // 1 つの文字のほかは範囲が決まっている
            if *equal {
                for k in 0..n {
                    let with: Vec<&(&Vec<u32>, f64)> = parts.iter().filter(|(m, _)| degree(m, k) > 0).collect();
                    let [(m, c)] = with.as_slice() else { continue };
                    if (0..n).any(|j| j != k && degree(m, j) > 0) {
                        continue;
                    }
                    let rest = parts.iter().filter(|(q, _)| degree(q, k) == 0).fold(c0.abs(), |s, (q, a)| s + a.abs() * (0..n).map(|j| size(&before[j]).powi(degree(q, j) as i32)).product::<f64>());
                    if rest < LARGE {
                        cap(k, (rest / c.abs()).powf(1.0 / f64::from(degree(m, k))));
                    }
                }
            }
        }
        if before == frame {
            break;
        }
    }
}

/// 2 つの文字の 2 次形式 $Ax^2+Bxy+Cy^2=n$（$n\ne0$）の、文字と大きさの端
fn quadratic(parts: &[(&Vec<u32>, f64)], n: usize, value: f64) -> Vec<(usize, f64)> {
    let mut own: Vec<usize> = (0..n).filter(|k| parts.iter().any(|(m, _)| m[*k] > 0)).collect();
    own.dedup();
    let [i, j] = own[..] else { return Vec::new() };
    if parts.iter().any(|(m, _)| m[n..].iter().any(|d| *d > 0) || m[i] + m[j] != 2) {
        return Vec::new();
    }
    let at = |a: u32, b: u32| parts.iter().find(|(m, _)| m[i] == a && m[j] == b).map_or(0.0, |p| p.1);
    let (a, b, c) = (at(2, 0), at(1, 1), at(0, 2));
    let d = b * b - 4.0 * a * c;
    let s = d.max(0.0).sqrt().round();
    if d.abs() > LARGE || d == 0.0 || d > 0.0 && s * s != d {
        return Vec::new();
    }
    // y の端は 4An、x の端は 4Cn から。D = s² で A = 0 なら y(Bx + Cy) = n
    let end = |lead: f64| {
        let m = (4.0 * lead * value).abs();
        if d < 0.0 {
            (m / -d).sqrt()
        } else if lead == 0.0 {
            value.abs()
        } else {
            // 積が ±m の 0 でない整数 2 つの差 2sy は m + 1 以下
            (m + 1.0) / (2.0 * s)
        }
    };
    vec![(i, end(c)), (j, end(a))]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(gaps: &[(&str, Op)], low: &[f64]) -> Vec<(f64, f64)> {
        let vars: Vec<String> = ["x", "y", "z"][..low.len()].iter().map(ToString::to_string).collect();
        let gaps: Vec<(Expr, Op)> = gaps.iter().map(|(t, op)| (crate::parser::parse(t).unwrap(), *op)).collect();
        let mut f: Vec<(f64, f64)> = low.iter().map(|l| (*l, f64::INFINITY)).collect();
        tighten(&gaps, &vars, &|_| None, &mut f);
        f
    }

    const NO: f64 = f64::NEG_INFINITY;

    #[test]
    fn finitely_many_points() {
        assert_eq!(frame(&[("x*y-12", Op::Eq)], &[NO, NO]), [(-12.0, 12.0), (-12.0, 12.0)]);
        assert_eq!(frame(&[("x^(2)+y^(2)+z^(2)-28", Op::Eq)], &[NO, NO, NO]), [(-5.0, 5.0); 3]);
        assert_eq!(frame(&[("5x+9y-13", Op::Eq)], &[0.0, 0.0]), [(0.0, 2.0), (0.0, 1.0)]);
        // |x| ≤ 15 から 14y² = x² − 1 ≤ 226
        assert_eq!(frame(&[("x^(2)-14y^(2)-1", Op::Eq), ("abs(x)-15", Op::Le)], &[NO, NO]), [(-15.0, 15.0), (-4.0, 4.0)]);
        // (x − 4y)(x + 4y) = 1
        let f = frame(&[("x^(2)-16y^(2)-1", Op::Eq)], &[1.0, 1.0]);
        assert!(f.iter().all(|p| p.1 < 10.0), "{f:?}");
        // 1/x + 1/y = 1/8 → (x − 8)(y − 8) = 64
        let f = frame(&[("1/x+1/y-1/8", Op::Eq)], &[1.0, 1.0]);
        assert!(f.iter().all(|p| p.1 >= 72.0 && p.1 < 200.0), "{f:?}");
        // x² + xy + y² = 7 は (−3, 1)・(−3, 2) まで
        let f = frame(&[("x^(2)+x*y+y^(2)-7", Op::Eq)], &[NO, NO]);
        assert!(f.iter().all(|p| p.1 >= 3.0 && p.1 < 4.0 && p.0 == -p.1), "{f:?}");
    }

    #[test]
    fn divisors_are_bounded() {
        let vars = ["d".to_string(), "k".to_string()];
        let ends = |t: &str, n: f64| divisor_ends(&crate::parser::parse(t).unwrap(), n, &vars, &|_| None);
        assert_eq!(ends("d^(2)", 87.0), [(0, 9.0)]);
        assert_eq!(ends("3*d*k", 60.0), [(0, 20.0), (1, 20.0)]);
        assert!(ends("d+1", 87.0).is_empty() && ends("5", 87.0).is_empty());
    }

    #[test]
    fn nothing_is_said_about_endless_sets() {
        for g in ["x^(2)-2y^(2)-1", "x*y", "3x+5y-7", "x^(2)-y^(2)", "x^(3)+y^(3)-1"] {
            assert_eq!(frame(&[(g, Op::Eq)], &[NO, NO]), [(NO, f64::INFINITY); 2], "{g}");
        }
        assert_eq!(frame(&[("12-x*y", Op::Le)], &[NO, NO]), [(NO, f64::INFINITY); 2]);
    }
}
