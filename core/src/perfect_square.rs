//! 展開した完全平方の等式 $c\,G^2=0$ を $G=0$ に直す（$x^2-2xy+y^2=0$ → $x-y=0$、$x^4+y^4=2x^2y^2$ → $x^2-y^2=0$）。
//!
//! $G^2$ は符号が変わらないので、格子の上の符号の変わり目からは曲線が見つからず、とびとびの点になっていた。
//! `(x − y)^2 = 0` のように 2 乗の形で書いた式は [`crate::equation::zero_set_reduced`] が直す。係数は有理数で計算し、
//! $G^2$ がもとの式に戻ることを確かめる（近い値での判定はしない）。
//!
//! $\cos u=\pm1$・$\sin u=\pm1$ も、山の頂上・谷の底に触れるだけで符号が変わらない。$1-\cos u=2\sin^2\frac u2$ などの恒等式で、
//! 符号の変わる $\sin\frac u2=0$ に直す（[`touching`]。解の集合は同じ）。
use fieldnum::trees::CollectTree as _;
use crate::exact::num::{rat_of_literal, Rat};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};
use std::collections::BTreeMap;

/// 変数の名前（`vars` の番号）ごとの指数 → 係数
type Poly = BTreeMap<Vec<u32>, Rat>;

/// 次数と項の数の上限（大きな式は触らない）
const DEGREE: u32 = 16;
const TERMS: usize = 60;

fn zero(c: &Rat) -> bool {
    *c == Rat::ZERO
}

fn add(a: &mut Poly, b: &Poly, k: &Rat) {
    for (m, c) in b {
        let v = a.remove(m).unwrap_or(Rat::ZERO) + c.clone() * k.clone();
        if !zero(&v) {
            a.insert(m.clone(), v);
        }
    }
}

fn mul(a: &Poly, b: &Poly) -> Option<Poly> {
    let mut out = Poly::new();
    for (m, c) in a {
        let shifted: Poly = b.iter().map(|(n, d)| (m.iter().zip(n).map(|(i, j)| i + j).collect(), d.clone())).collect_tree();
        add(&mut out, &shifted, c);
    }
    (out.len() <= TERMS && out.keys().all(|m| m.iter().sum::<u32>() <= DEGREE)).then_some(out)
}

fn poly(e: &Expr, vars: &[String]) -> Option<Poly> {
    let constant = |c: Rat| -> Poly { if zero(&c) { Poly::new() } else { [(vec![0; vars.len()], c)].into() } };
    Some(match e {
        Expr::Num(v) => constant(rat_of_literal(*v)?),
        Expr::Var(n) => {
            let k = vars.iter().position(|v| v == n)?;
            [((0..vars.len()).map(|i| u32::from(i == k)).collect(), Rat::ONE)].into()
        }
        Expr::Neg(a) => poly(a, vars)?.into_iter().map(|(m, c)| (m, -c)).collect_tree(),
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            let mut p = poly(a, vars)?;
            add(&mut p, &poly(b, vars)?, &if *op == BinOp::Add { Rat::ONE } else { -Rat::ONE });
            p
        }
        Expr::Bin(BinOp::Mul, a, b) => mul(&poly(a, vars)?, &poly(b, vars)?)?,
        Expr::Bin(BinOp::Div, a, b) => {
            let d = poly(b, vars)?;
            let k = d.get(&vec![0; vars.len()]).filter(|_| d.len() == 1)?.clone();
            poly(a, vars)?.into_iter().map(|(m, c)| (m, c / k.clone())).collect_tree()
        }
        Expr::Bin(BinOp::Pow, a, k) => {
            let Expr::Num(k) = **k else { return None };
            if k.fract() != 0.0 || !(0.0..=f64::from(DEGREE)).contains(&k) {
                return None;
            }
            let base = poly(a, vars)?;
            let mut p = constant(Rat::ONE);
            for _ in 0..k as u32 {
                p = mul(&p, &base)?;
            }
            p
        }
        _ => return None,
    })
}

/// p = c·G² となる G（最高の項の係数は 1）
fn root(p: &Poly) -> Option<Poly> {
    // 辞書式順序でいちばん大きい項
    let (top, lead) = p.last_key_value()?;
    if top.iter().any(|i| i % 2 == 1) || top.iter().all(|i| *i == 0) {
        return None;
    }
    let half: Vec<u32> = top.iter().map(|i| i / 2).collect();
    let mut g: Poly = [(half.clone(), Rat::ONE)].into();
    let mut rest = Poly::new();
    add(&mut rest, p, &(Rat::ONE / lead.clone()));
    let monic = rest.clone();
    add(&mut rest, &mul(&g, &g)?, &-Rat::ONE);
    for _ in 0..TERMS {
        let Some((m, c)) = rest.last_key_value() else { break };
        // 次の項: 残りの最高の項 ÷ (2 × G の最高の項)
        let next: Vec<u32> = m.iter().zip(&half).map(|(i, h)| i.checked_sub(*h)).collect::<Option<_>>()?;
        if next >= half || g.contains_key(&next) {
            return None;
        }
        g.insert(next, c.clone() / Rat::from(2));
        rest = monic.clone();
        add(&mut rest, &mul(&g, &g)?, &-Rat::ONE);
    }
    rest.is_empty().then_some(g)
}

fn number(c: &Rat) -> Option<Expr> {
    let v = |i: &crate::exact::num::Int| -> Option<f64> {
        let v = i.to_f64().value();
        (v.abs() < 9e15).then_some(v)
    };
    let (n, d) = (v(c.numerator())?, v(&c.denominator().clone().into())?);
    Some(if d == 1.0 { Expr::Num(n) } else { Expr::Bin(BinOp::Div, Box::new(Expr::Num(n)), Box::new(Expr::Num(d))) })
}

fn expr(p: &Poly, vars: &[String]) -> Option<Expr> {
    // 分母を払う（x − y/2 → 2x − y）。払えなければ分数のまま
    let den = p.values().fold(crate::exact::num::Int::ONE, |l, c| crate::exact::num::lcm(&l, &c.denominator().clone().into()));
    let mut sum: Option<Expr> = None;
    for (m, c) in p.iter().rev() {
        let c = c.clone() * Rat::from(den.clone());
        let minus = c < Rat::ZERO;
        let size = if minus { -c } else { c };
        let mut factors: Vec<Expr> = if size == Rat::ONE { Vec::new() } else { vec![number(&size)?] };
        for (v, &k) in vars.iter().zip(m).filter(|(_, k)| **k > 0) {
            let x = Expr::Var(v.clone());
            factors.push(if k == 1 { x } else { Expr::Bin(BinOp::Pow, Box::new(x), Box::new(Expr::Num(f64::from(k)))) });
        }
        let term = factors.into_iter().reduce(|a, b| Expr::Bin(BinOp::Mul, Box::new(a), Box::new(b))).unwrap_or(Expr::Num(1.0));
        sum = Some(match sum {
            None if minus => Expr::Neg(Box::new(term)),
            None => term,
            Some(s) => Expr::Bin(if minus { BinOp::Sub } else { BinOp::Add }, Box::new(s), Box::new(term)),
        });
    }
    sum
}

/// $k\,W+c$（$W$ は $\cos u$・$\sin u$ かその 2 乗）
struct Wave<'a> {
    k: f64,
    c: f64,
    wave: Option<(Func, &'a Expr, bool)>,
}

/// a ± b（三角関数は 1 つだけ）
fn joined<'a>(a: Wave<'a>, b: Wave<'a>, sign: f64) -> Option<Wave<'a>> {
    let (k, wave) = match (a.wave, b.wave) {
        (None, w) => (sign * b.k, w),
        (w, None) => (a.k, w),
        _ => return None,
    };
    Some(Wave { k, c: a.c + sign * b.c, wave })
}

fn wave(e: &Expr) -> Option<Wave<'_>> {
    Some(match e {
        Expr::Num(c) => Wave { k: 0.0, c: *c, wave: None },
        Expr::Call(f @ (Func::Sin | Func::Cos), a) if a.len() == 1 => Wave { k: 1.0, c: 0.0, wave: Some((*f, &a[0], false)) },
        Expr::Bin(BinOp::Pow, a, n) if matches!(**n, Expr::Num(n) if n == 2.0) => {
            let w = wave(a)?;
            let (f, u, square) = w.wave?;
            if square || w.c != 0.0 {
                return None;
            }
            Wave { k: w.k * w.k, c: 0.0, wave: Some((f, u, true)) }
        }
        Expr::Neg(a) => scaled(wave(a)?, -1.0),
        Expr::Bin(BinOp::Add, a, b) => joined(wave(a)?, wave(b)?, 1.0)?,
        Expr::Bin(BinOp::Sub, a, b) => joined(wave(a)?, wave(b)?, -1.0)?,
        Expr::Bin(BinOp::Mul, a, b) => match (&**a, &**b) {
            (Expr::Num(n), w) | (w, Expr::Num(n)) => scaled(wave(w)?, *n),
            _ => return None,
        },
        _ => return None,
    })
}

fn scaled(w: Wave<'_>, n: f64) -> Wave<'_> {
    Wave { k: w.k * n, c: w.c * n, wave: w.wave }
}

/// $\cos u=\pm1$・$\sin u=\pm1$・$\cos^2u=1$・$\sin^2u=1$ の、符号の変わる形。u に文字が 2 つ以上あるとき
fn touching(l: &Expr, r: &Expr) -> Option<Expr> {
    let (a, b) = (wave(l)?, wave(r)?);
    let (k, c, (f, u, square)) = match (a.wave, b.wave) {
        (Some(w), None) => (a.k, b.c - a.c, w),
        (None, Some(w)) => (b.k, a.c - b.c, w),
        _ => return None,
    };
    let mut vars = Vec::new();
    u.collect_vars(&mut vars);
    vars.sort();
    vars.dedup();
    if vars.len() < 2 || k == 0.0 || c.abs() != k.abs() {
        return None;
    }
    let call = |f: Func, u: Expr| Expr::Call(f, vec![u]);
    let half = |u: &Expr| Expr::Bin(BinOp::Div, Box::new(u.clone()), Box::new(Expr::Num(2.0)));
    let top = c == k;
    if square {
        // cos²u = 1 ⇔ sin u = 0（−1 になることは無い）
        return top.then(|| call(if f == Func::Cos { Func::Sin } else { Func::Cos }, u.clone()));
    }
    Some(if f == Func::Cos {
        call(if top { Func::Sin } else { Func::Cos }, half(u))
    } else {
        // 1 ∓ sin u = 2 sin²(u/2 ∓ π/4)
        let quarter = Expr::Bin(BinOp::Div, Box::new(Expr::Const(Constant::Pi)), Box::new(Expr::Num(4.0)));
        call(Func::Sin, Expr::Bin(if top { BinOp::Sub } else { BinOp::Add }, Box::new(half(u)), Box::new(quarter)))
    })
}

/// l = r が、有理数の係数の多項式の完全平方（の定数倍）= 0 なら、その G（零点の集合は同じ）
pub(crate) fn reduced(l: &Expr, r: &Expr) -> Option<Expr> {
    if let Some(g) = touching(l, r) {
        return Some(g);
    }
    let mut vars = Vec::new();
    l.collect_vars(&mut vars);
    r.collect_vars(&mut vars);
    vars.sort();
    vars.dedup();
    if vars.is_empty() || vars.len() > 6 {
        return None;
    }
    let mut p = poly(l, &vars)?;
    add(&mut p, &poly(r, &vars)?, &-Rat::ONE);
    // 大きすぎる係数の平方根を探す前に、最高の項だけで外す（ほとんどの曲線はここで終わる）
    let mut g = root(&p)?;
    while let Some(h) = root(&g) {
        g = h;
    }
    expr(&g, &vars)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn red(l: &str, r: &str) -> Option<Expr> {
        reduced(&crate::parser::parse(l).unwrap(), &crate::parser::parse(r).unwrap())
    }

    /// 2 つの式が、いくつかの点で同じ値の定数倍か
    fn same(l: &str, r: &str, want: &str) {
        let (got, want) = (red(l, r).unwrap_or_else(|| panic!("{l} = {r}")), crate::parser::parse(want).unwrap());
        let vars = ["x".to_string(), "y".to_string()];
        let (a, b) = (poly(&got, &vars).unwrap(), poly(&want, &vars).unwrap());
        let k = a.last_key_value().unwrap().1.clone() / b.last_key_value().unwrap().1.clone();
        let mut d = a;
        add(&mut d, &b, &-k);
        assert!(d.is_empty(), "{l} = {r}: {got:?}");
    }

    #[test]
    fn expanded_squares_become_their_roots() {
        same("x^2-2x y+y^2", "0", "x-y");
        same("x^2+y^2", "2x y", "x-y");
        same("x^2-4x y+4y^2", "0", "x-2y");
        same("4x^2-12x y+9y^2", "0", "2x-3y");
        same("x^2+y^2+1+2x y-2x-2y", "0", "x+y-1");
        same("x^4-2x^2 y^2+y^4", "0", "x^2-y^2");
        same("3x^2/4+3x y+3y^2", "0", "x+2y");
        same("-x^2+2x-1", "0", "x-1");
        same("x^4+y^4+1+2x^2 y^2-2x^2-2y^2", "0", "x^2+y^2-1");
        same("x^4-4x^3 y+6x^2 y^2-4x y^3+y^4", "0", "x-y");
    }

    /// 山の頂上・谷の底に触れる等式: 直した式は、もとの解の上で 0 で、そこを横切ると符号が変わる
    #[test]
    fn touching_waves_cross_zero() {
        for (l, r, at) in [
            ("cos(x+y)", "1", 0.0),
            ("1", "cos(x+y)", 0.0),
            ("cos(x+y)", "-1", std::f64::consts::PI),
            ("sin(x+y)", "1", std::f64::consts::FRAC_PI_2),
            ("sin(x+y)", "-1", -std::f64::consts::FRAC_PI_2),
            ("2cos(x+y)-2", "0", 0.0),
            ("3-3sin(x+y)", "0", std::f64::consts::FRAC_PI_2),
            ("cos(x+y)^2", "1", std::f64::consts::PI),
            ("sin(x+y)^2", "1", std::f64::consts::FRAC_PI_2),
        ] {
            let g = red(l, r).unwrap_or_else(|| panic!("{l} = {r}"));
            let p = crate::eval::Program::compile_with(&g, &["x", "y"], &Default::default()).unwrap();
            let f = |t: f64| {
                let mut out = [num_complex::Complex64::default()];
                p.eval_batch(&[&[0.3], &[t - 0.3]], &mut out);
                out[0].re
            };
            assert!(f(at).abs() < 1e-12 && f(at - 0.1) * f(at + 0.1) < 0.0, "{l} = {r}: {g:?}");
        }
        for (l, r) in [("cos(x+y)", "0.5"), ("cos(x+y)", "2"), ("cos(x+y)^2", "-1"), ("cos(x)", "1"), ("cos(x+y)+sin(x)", "1"), ("cos(x+y)", "x"), ("cos(x+y)^2", "0.25")] {
            assert_eq!(red(l, r), None, "{l} = {r}");
        }
    }

    #[test]
    fn other_equations_stay() {
        for (l, r) in [("x^2+y^2", "1"), ("x^2-2x y+y^2", "1"), ("x y", "0"), ("x^2 y", "0"), ("x^2+x y+y^2", "0"), ("y^2", "x^3"), ("sin(x)^2", "0"), ("x^2-2x y+1.0000001y^2", "0"), ("4", "0")] {
            assert_eq!(red(l, r), None, "{l} = {r}");
        }
    }
}
