//! 条件の曲線を、実数の文字で書いて入れる: $\lvert z\rvert=r$ は $z=re^{i\varphi}$、$z+\frac1z=2\cos\theta$ は $z=e^{\pm i\theta}$、
//! $z^n=1$ は $z=e^{2\pi ik/n}$、$z+\bar z=0$ は $z=iy$。残った実数の文字の等式を、文字のままの計算（[`crate::discrete`]）で示す。
//!
//! 条件の全部を書き切れたときだけ使う。どの置き方も条件を満たす点の全部を表すので、真は正しい

use super::{Ask, Atom, Kind, Sign};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};

fn i() -> Expr {
    Expr::Const(Constant::I)
}

fn var(n: &str) -> Expr {
    Expr::Var(n.into())
}

fn turn(size: Expr, angle: Expr) -> Expr {
    let e = Expr::Bin(BinOp::Pow, Box::new(Expr::Const(Constant::E)), Box::new(crate::diff::mul(i(), angle)));
    if size == Expr::Num(1.0) { e } else { crate::diff::mul(size, e) }
}

/// 条件 1 つの表す、文字 1 つの値（場合ごと）と、新しく使った文字
fn placed(a: &Atom, ask: &Ask, fresh: &mut Vec<&'static str>) -> Option<(String, Vec<Expr>)> {
    if a.sign != Sign::Eq {
        return None;
    }
    let plane = |e: &Expr| match e {
        Expr::Var(n) if matches!(ask.kind(n), Some(Kind::Complex | Kind::Either)) => Some(n.clone()),
        _ => None,
    };
    // 大きさの式: 正の数と、正の文字・実数の文字（|z| = s なら s ≥ 0）
    let size = |e: &Expr| match e {
        Expr::Num(v) => *v > 0.0,
        Expr::Var(n) => ask.kind(n) == Some(Kind::Positive),
        _ => false,
    };
    for (l, r) in [(&a.l, &a.r), (&a.r, &a.l)] {
        match l {
            Expr::Call(Func::Abs, u) if size(r) => {
                if let Some(n) = plane(&u[0]) {
                    return Some((n, vec![turn(r.clone(), var(fresh.pop()?))]));
                }
            }
            // z + 1/z = 2cos θ
            Expr::Bin(BinOp::Add, z, w) => {
                let n = plane(z).or_else(|| plane(w))?;
                let other = if plane(z).is_some() { w } else { z };
                let turned = matches!(&**other, Expr::Bin(BinOp::Div, one, u) if **one == Expr::Num(1.0) && **u == var(&n));
                let Expr::Bin(BinOp::Mul, two, c) = r else { continue };
                let Expr::Call(Func::Cos, t) = &**c else { continue };
                if turned && **two == Expr::Num(2.0) && !t[0].uses_var(&n) {
                    return Some((n, vec![turn(Expr::Num(1.0), t[0].clone()), turn(Expr::Num(1.0), crate::diff::neg(t[0].clone()))]));
                }
            }
            // zⁿ = 1
            Expr::Bin(BinOp::Pow, z, k) if *r == Expr::Num(1.0) => {
                let n = plane(z)?;
                let whole = matches!(&**k, Expr::Num(v) if *v >= 1.0 && v.fract() == 0.0) || matches!(&**k, Expr::Var(m) if ask.kind(m) == Some(Kind::Whole));
                let j = ["k", "j", "m", "l"].into_iter().find(|j| ask.kind(j).is_none())?;
                if whole {
                    let angle = crate::diff::div(crate::diff::mul(crate::diff::mul(Expr::Num(2.0), Expr::Const(Constant::Pi)), var(j)), (**k).clone());
                    return Some((n, vec![turn(Expr::Num(1.0), angle)]));
                }
            }
            _ => {}
        }
    }
    None
}

pub(super) fn proved(ask: &Ask) -> Option<String> {
    let mut fresh: Vec<&'static str> = ["tau", "psi", "varphi", "phi"].into_iter().filter(|n| ask.kind(n).is_none()).collect();
    let mut cases: Vec<Vec<(String, Expr)>> = vec![Vec::new()];
    for a in &ask.given {
        if a.sign != Sign::Eq {
            // 狭める条件は使わなくてよい
            continue;
        }
        let (n, all) = placed(a, ask, &mut fresh)?;
        if cases[0].iter().any(|(m, _)| *m == n) {
            return None;
        }
        cases = cases.iter().flat_map(|c| all.iter().map(|e| { let mut c = c.clone(); c.push((n.clone(), e.clone())); c }).collect::<Vec<_>>()).collect();
    }
    // まだ複素数の文字が残れば、この道ではない
    let gone = |n: &str| cases[0].iter().any(|(m, _)| m == n);
    if ask.letters.iter().any(|l| matches!(l.kind, Kind::Complex | Kind::Either) && !gone(&l.name)) {
        return None;
    }
    // 正の文字は、正の数と読まれる名前に
    let mut sizes: Vec<&str> = ["rho", "R", "r"].into_iter().filter(|n| ask.kind(n).is_none()).collect();
    let renamed: Vec<(String, Expr)> = ask.of(|k| k == Kind::Positive).into_iter().filter(|n| !matches!(*n, "r" | "R" | "rho")).filter_map(|n| Some((n.to_string(), var(sizes.pop()?)))).collect();
    let fine = cases.iter().all(|c| {
        ask.claim.iter().all(|a| {
            if a.sign != Sign::Eq {
                return false;
            }
            let a = a.map(&|e| e.substitute(&|n: &str| c.iter().find(|(m, _)| m == n).map(|(_, e)| e.clone())).substitute(&|n: &str| renamed.iter().find(|(m, _)| m == n).map(|(_, e)| e.clone())));
            let mut names: Vec<String> = [&a.l, &a.r].into_iter().flat_map(|e| super::free(e, ask.params)).collect();
            names.sort();
            names.dedup();
            let whole: Vec<String> = names.iter().filter(|n| ask.kind(n) == Some(Kind::Whole) || matches!(n.as_str(), "k" | "j" | "m" | "l")).cloned().collect();
            // 枝の選び方のある関数は、角の段で
            crate::discrete::complex_letters::same(&a.l, &a.r, &names, ask.params) || single(&a.l) && single(&a.r) && crate::discrete::letters::proved(&a.l, &a.r, &names, &whole, ask.params)
        })
    });
    fine.then(|| if ask.given.is_empty() { "決めた式を入れて、両辺を別々に計算した式が同じ".to_string() } else { "条件の点を極形式で書いて、両辺を計算した式が同じ".to_string() })
}

/// 枝の選び方のある関数・整数でない累乗が無いか
fn single(e: &Expr) -> bool {
    let bad = std::cell::Cell::new(false);
    let _ = e.rewrite(&|x| {
        bad.set(
            bad.get()
                || match x {
                    Expr::Call(Func::Arg | Func::Ln | Func::Sqrt | Func::Atan | Func::Asin | Func::Acos, v) => !matches!(v[0], Expr::Num(_)),
                    Expr::Bin(BinOp::Pow, a, k) => matches!(&**k, Expr::Num(v) if v.fract() != 0.0) && !matches!(**a, Expr::Const(Constant::E)) || matches!(**k, Expr::Bin(BinOp::Div, ..)) && !matches!(**a, Expr::Const(Constant::E)),
                    _ => false,
                },
        );
        None
    });
    !bad.get()
}
