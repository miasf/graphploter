//! Σ・Π の添字の範囲を、正定値の 2 次式の条件から（文書 44 の CN5）: $\sum_{a^2+b^2\le4}$・$\sum_{\lvert a+bi\rvert\le2}$・$\sum_{a^2+ab+b^2=7}$。
//!
//! 条件 $g(v)\le R$（$g=v^TAv+b^Tv+c$、$A$ は正定値）なら $\lvert v_i-m_i\rvert\le\sqrt{(R-g(m))(A^{-1})_{ii}}$（$m=-\frac12A^{-1}b$）。
//! $\lvert\ell(v)\rvert\le R$（$\ell$ は複素数の係数の 1 次式）は $\lvert\ell\rvert^2\le R^2$ と同じ

use super::Expander;
use crate::functions::Func;
use crate::logic::{Lit, Op};
use crate::parser::{BinOp, Expr};
use num_complex::Complex64 as C;

/// `vars` の多項式としての次数（多項式と分からなければ None）
fn degree(e: &Expr, vars: &[String]) -> Option<u32> {
    if !vars.iter().any(|v| e.uses_var(v)) {
        return Some(0);
    }
    match e {
        Expr::Var(_) => Some(1),
        Expr::Neg(a) => degree(a, vars),
        Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => Some(degree(a, vars)?.max(degree(b, vars)?)),
        Expr::Bin(BinOp::Mul, a, b) => Some(degree(a, vars)? + degree(b, vars)?),
        Expr::Bin(BinOp::Div, a, b) if degree(b, vars) == Some(0) => degree(a, vars),
        Expr::Call(Func::Conj, a) => degree(a.first()?, vars),
        // |ℓ|² は 2 次式
        Expr::Bin(BinOp::Pow, a, n) if matches!((&**a, &**n), (Expr::Call(Func::Abs, _), Expr::Num(2.0))) => match &**a {
            Expr::Call(_, a) => Some(2 * degree(a.first()?, vars)?),
            _ => None,
        },
        Expr::Bin(BinOp::Pow, a, n) => match **n {
            Expr::Num(n) if (0.0..=2.0).contains(&n) && n.fract() == 0.0 => Some(degree(a, vars)? * n as u32),
            _ => None,
        },
        _ => None,
    }
}

/// 式の中の $\lvert\ell(v)\rvert$（$\ell$ は複素数の係数の 1 次式。$\lvert a+bi\rvert$）を、実数の式 $\sqrt{(\mathrm{Re}\,\ell)^2+(\mathrm{Im}\,\ell)^2}$ に。
/// 区間演算が範囲を出せるようにする
pub(crate) fn real_sizes(e: &Expr, vars: &[String], params: &crate::eval::Params) -> Expr {
    let names: Vec<&str> = vars.iter().map(String::as_str).collect();
    let bin = |op, a: Expr, b: Expr| Expr::Bin(op, Box::new(a), Box::new(b));
    let opened = |a: &Expr| -> Option<Expr> {
        if !crate::parser::uses_i(a) || degree(a, vars)? > 1 {
            return None;
        }
        let p = crate::eval::Program::compile_with(a, &names, params).ok()?;
        let at = |k: Option<usize>| {
            let v: Vec<f64> = (0..vars.len()).map(|j| f64::from(u8::from(k == Some(j)))).collect();
            let columns: Vec<&[f64]> = v.iter().map(std::slice::from_ref).collect();
            let mut out = [C::new(0.0, 0.0)];
            p.eval_batch(&columns, &mut out);
            out[0]
        };
        let c = at(None);
        let steps: Vec<C> = (0..vars.len()).map(|k| at(Some(k)) - c).collect();
        if !steps.iter().chain([&c]).all(|v| v.re.is_finite() && v.im.is_finite()) {
            return None;
        }
        let part = |take: fn(&C) -> f64| {
            let line = steps.iter().zip(vars).filter(|(s, _)| take(s) != 0.0).fold(Expr::Num(take(&c)), |sum, (s, v)| bin(BinOp::Add, sum, bin(BinOp::Mul, Expr::Num(take(s)), Expr::Var(v.clone()))));
            bin(BinOp::Pow, line, Expr::Num(2.0))
        };
        Some(Expr::Call(Func::Sqrt, vec![bin(BinOp::Add, part(|v| v.re), part(|v| v.im))]))
    };
    e.rewrite(&|x| match x {
        Expr::Call(Func::Abs, a) => opened(a.first()?),
        _ => None,
    })
}

/// 逆行列。正定値でなければ None（コレスキーの対角が正か）
fn inverse(a: &[Vec<f64>]) -> Option<Vec<Vec<f64>>> {
    let n = a.len();
    let size = a.iter().enumerate().map(|(i, r)| r[i].abs()).fold(0.0, f64::max);
    let mut m: Vec<Vec<f64>> = (0..n).map(|i| a[i].iter().copied().chain((0..n).map(|j| f64::from(u8::from(i == j)))).collect()).collect();
    for k in 0..n {
        // 枢軸の入れ替えの要らない消去の対角が全部正 ⇔ 正定値
        let p = m[k][k];
        if p <= 1e-9 * size {
            return None;
        }
        let row: Vec<f64> = m[k].iter().map(|v| v / p).collect();
        for (i, r) in m.iter_mut().enumerate() {
            let f = r[k];
            for (x, y) in r.iter_mut().zip(&row) {
                *x = if i == k { *y } else { *x - f * y };
            }
        }
    }
    Some(m.into_iter().map(|r| r[n..].to_vec()).collect())
}

/// $v^k\mid N$（`mod(N, v^k) = 0`）の (N, v, k)
pub(super) fn power_divisor(l: &Lit) -> Option<(&Expr, &str, f64)> {
    let (Expr::Call(Func::Mod, a), Op::Eq, Expr::Num(0.0)) = (&l.l, l.op, &l.r) else { return None };
    let [whole, Expr::Bin(BinOp::Pow, v, k)] = a.as_slice() else { return None };
    match (&**v, &**k) {
        (Expr::Var(v), Expr::Num(k)) if *k >= 1.0 && k.fract() == 0.0 && !whole.uses_var(v) => Some((whole, v, *k)),
        _ => None,
    }
}

/// 添字 1 つずつの、0 から離れるほど増える項の和 $\lvert a\rvert+\lvert b\rvert\le2$・$a^4+b^2=n$ の、添字ごとの範囲
fn separate(x: &mut Expander, vars: &[String], g: &Expr, r: &Expr) -> Option<Vec<(f64, f64)>> {
    const MOST: f64 = 1e9;
    fn terms<'a>(e: &'a Expr, out: &mut Vec<&'a Expr>) {
        match e {
            Expr::Bin(BinOp::Add, a, b) => [a, b].into_iter().for_each(|e| terms(e, out)),
            e => out.push(e),
        }
    }
    // |v|・v² か、その自然数のべき・0 より大きい数の倍
    fn grows(e: &Expr, v: &str) -> bool {
        match e {
            Expr::Call(Func::Abs, a) => matches!(a.as_slice(), [Expr::Var(n)] if n == v),
            Expr::Bin(BinOp::Pow, a, k) => matches!(**k, Expr::Num(k) if k >= 1.0 && k.fract() == 0.0 && (grows(a, v) || k % 2.0 == 0.0 && matches!(&**a, Expr::Var(n) if n == v))),
            Expr::Bin(BinOp::Mul, c, a) => matches!(**c, Expr::Num(c) if c > 0.0) && grows(a, v),
            _ => false,
        }
    }
    if vars.iter().any(|v| r.uses_var(v)) {
        return None;
    }
    let r = x.scalar(r).ok()?;
    let r = x.const_value(&r, "Σ・Π の条件").ok()?;
    let mut parts = Vec::new();
    terms(g, &mut parts);
    let mut out = vec![None; vars.len()];
    for p in parts {
        let k = vars.iter().position(|v| p.uses_var(v))?;
        if !grows(p, &vars[k]) || out[k].is_some() {
            return None;
        }
        let e = x.scalar(p).ok()?;
        let f = crate::eval::Program::compile_with(&e, &[&vars[k]], x.params).ok()?;
        let holds = |t: f64| {
            let mut o = [C::new(0.0, 0.0)];
            f.eval_batch(&[&[t]], &mut o);
            o[0].re <= r + 1e-9 * (1.0 + r.abs())
        };
        if !holds(0.0) {
            return Some(vec![(0.0, -1.0); vars.len()]);
        }
        let mut top = 1.0;
        while holds(top) {
            top *= 2.0;
            if top > MOST {
                return None;
            }
        }
        let mut low = 0.0;
        while top - low > 1.0 {
            let m = ((top + low) / 2.0f64).floor();
            if holds(m) { low = m } else { top = m }
        }
        out[k] = Some((-low, low));
    }
    out.into_iter().collect()
}

/// 条件の 1 かたまりから決まる、添字ごとの範囲
pub(super) fn ranges(x: &mut Expander, vars: &[String], clause: &[Lit]) -> Option<Vec<(f64, f64)>> {
    clause.iter().find_map(|lit| {
        let sides = match lit.op {
            Op::Le | Op::Lt => vec![(&lit.l, &lit.r)],
            Op::Eq => vec![(&lit.l, &lit.r), (&lit.r, &lit.l)],
            Op::Ne => Vec::new(),
        };
        sides.into_iter().find_map(|(g, r)| within(x, vars, g, r).or_else(|| separate(x, vars, g, r)))
    })
}

/// `vars` のどれについても（0 以上で）減らない式か: 足し算・掛け算・自然数のべきと、0 以上の数だけでできている
fn rising(x: &mut Expander, e: &Expr, vars: &[String]) -> bool {
    if !vars.iter().any(|v| e.uses_var(v)) {
        return x.scalar(e).ok().and_then(|e| x.const_value(&e, "Σ・Π の条件").ok()).is_some_and(|v| v >= 0.0);
    }
    match e {
        Expr::Var(_) => true,
        Expr::Bin(BinOp::Add | BinOp::Mul, a, b) => rising(x, a, vars) && rising(x, b, vars),
        Expr::Bin(BinOp::Div, a, b) => !vars.iter().any(|v| b.uses_var(v)) && rising(x, a, vars) && rising(x, b, vars),
        Expr::Bin(BinOp::Pow, a, n) => matches!(**n, Expr::Num(n) if n >= 0.0) && rising(x, a, vars),
        _ => false,
    }
}

/// 下の端 $l\ge0$ が決まっている添字の、増える式の条件 $a+b=n$・$ab\le n$・$2a+3b\le n$ から決まる上の端: ほかの添字を下の端に置いて、
/// 条件が成り立ついちばん大きい整数
pub(super) fn ceilings(x: &mut Expander, vars: &[String], low: &[f64], clause: &[Lit]) -> Vec<f64> {
    const MOST: f64 = 1e9;
    let mut out = vec![f64::INFINITY; vars.len()];
    for lit in clause {
        let sides = match lit.op {
            Op::Le | Op::Lt => vec![(&lit.l, &lit.r)],
            Op::Eq => vec![(&lit.l, &lit.r), (&lit.r, &lit.l)],
            Op::Ne => Vec::new(),
        };
        for (g, r) in sides {
            let used: Vec<usize> = (0..vars.len()).filter(|&k| g.uses_var(&vars[k])).collect();
            if used.is_empty() || used.iter().any(|&k| !(low[k] >= 0.0 && low[k].is_finite())) || vars.iter().any(|v| r.uses_var(v)) || !rising(x, g, vars) {
                continue;
            }
            let Some(r) = x.scalar(r).ok().and_then(|r| x.const_value(&r, "Σ・Π の条件").ok()) else { continue };
            let names: Vec<&str> = used.iter().map(|&k| vars[k].as_str()).collect();
            let Some(p) = x.scalar(g).ok().and_then(|e| crate::eval::Program::compile_with(&e, &names, x.params).ok()) else { continue };
            for (i, &k) in used.iter().enumerate() {
                let holds = |t: f64| {
                    let v: Vec<f64> = used.iter().enumerate().map(|(j, &m)| if j == i { t } else { low[m] }).collect();
                    let columns: Vec<&[f64]> = v.iter().map(std::slice::from_ref).collect();
                    let mut o = [C::new(0.0, 0.0)];
                    p.eval_batch(&columns, &mut o);
                    o[0].re <= r + 1e-9 * (1.0 + r.abs())
                };
                let start = low[k].ceil();
                if !holds(start) {
                    out[k] = out[k].min(start - 1.0);
                    continue;
                }
                let mut step = 1.0;
                while step < MOST && holds(start + step) {
                    step *= 2.0;
                }
                if step >= MOST {
                    continue;
                }
                // start は成り立ち、start + step は成り立たない
                let (mut a, mut b) = (start, start + step);
                while b - a > 1.0 {
                    let m = ((a + b) / 2.0).floor();
                    if holds(m) { a = m } else { b = m }
                }
                out[k] = out[k].min(a);
            }
        }
    }
    out
}

/// 正定値の 2 次式 $g=v^TAv+b^Tv+c$ の、いちばん小さい所 $m$・そこでの値・$(A^{-1})_{ii}$。`g` が $\lvert\ell\rvert$ なら $\lvert\ell\rvert^2$ のもの（`squared`）
struct Bowl {
    middle: Vec<f64>,
    least: f64,
    spread: Vec<f64>,
    squared: bool,
    whole: bool,
}

fn bowl(x: &mut Expander, vars: &[String], g: &Expr) -> Option<Bowl> {
    if vars.iter().any(|v| !g.uses_var(v)) {
        return None;
    }
    let (inner, squared) = match g {
        Expr::Call(Func::Abs, a) => (a.first()?, true),
        g => (g, false),
    };
    if degree(inner, vars)? > if squared { 1 } else { 2 } {
        return None;
    }
    let e = x.scalar(inner).ok()?;
    let names: Vec<&str> = vars.iter().map(String::as_str).collect();
    let p = crate::eval::Program::compile_with(&e, &names, x.params).ok()?;
    let n = vars.len();
    let at = |v: &[f64]| -> Option<f64> {
        let columns: Vec<&[f64]> = v.iter().map(std::slice::from_ref).collect();
        let mut out = [C::new(0.0, 0.0)];
        p.eval_batch(&columns, &mut out);
        let v = if squared { out[0].norm_sqr() } else { out[0].re };
        (v.is_finite() && (squared || out[0].im.abs() <= 1e-12 * (1.0 + v.abs()))).then_some(v)
    };
    let unit = |i: usize, s: f64| {
        let mut v = vec![0.0; n];
        v[i] = s;
        v
    };
    let c = at(&vec![0.0; n])?;
    let (mut a, mut b) = (vec![vec![0.0; n]; n], vec![0.0; n]);
    for i in 0..n {
        let (up, down) = (at(&unit(i, 1.0))?, at(&unit(i, -1.0))?);
        a[i][i] = (up + down) / 2.0 - c;
        b[i] = (up - down) / 2.0;
    }
    let mut whole = !squared && c.fract() == 0.0 && (0..n).all(|i| a[i][i].fract() == 0.0 && b[i].fract() == 0.0);
    for i in 0..n {
        for j in 0..i {
            let mut v = unit(i, 1.0);
            v[j] = 1.0;
            let cross = at(&v)? - c - a[i][i] - a[j][j] - b[i] - b[j];
            whole &= cross.fract() == 0.0;
            (a[i][j], a[j][i]) = (cross / 2.0, cross / 2.0);
        }
    }
    let inv = inverse(&a)?;
    let middle: Vec<f64> = (0..n).map(|i| -0.5 * (0..n).map(|j| inv[i][j] * b[j]).sum::<f64>()).collect();
    // いちばん小さい値 g(m) = c + b·m/2
    let least = c + 0.5 * (0..n).map(|i| b[i] * middle[i]).sum::<f64>();
    Some(Bowl { middle, least, spread: (0..n).map(|i| inv[i][i]).collect(), squared, whole })
}

fn within(x: &mut Expander, vars: &[String], g: &Expr, r: &Expr) -> Option<Vec<(f64, f64)>> {
    if vars.iter().any(|v| r.uses_var(v)) {
        return None;
    }
    let shape = bowl(x, vars, g)?;
    let r = x.scalar(r).ok()?;
    let r = x.const_value(&r, "Σ・Π の条件").ok()?;
    if shape.squared && r < 0.0 {
        return None;
    }
    let bound = if shape.squared { r * r } else { r };
    let room = bound - shape.least;
    let slack = 1e-9 * (1.0 + bound.abs() + shape.least.abs());
    if room < -slack {
        // どの組も合わない
        return Some(vec![(0.0, -1.0); vars.len()]);
    }
    Some(
        shape
            .middle
            .iter()
            .zip(&shape.spread)
            .map(|(m, s)| {
                let d = ((room.max(0.0) + slack) * s).sqrt() * (1.0 + 1e-9);
                ((m - d).ceil(), (m + d).floor())
            })
            .collect(),
    )
}

/// 反対の辺 `r` に座標のある条件 $a^2+b^2=x$・$a+b\le x$（$a,b\ge0$）から決まる、添字ごとの範囲の条件（座標の式。広めに取り、元の条件は別に確かめる）と、
/// 整数でなければならない式（整数の係数の等式の相手）
pub(super) fn moving(x: &mut Expander, vars: &[String], lits: &[Lit]) -> (Vec<Vec<Lit>>, Vec<Expr>) {
    let bin = |op, a: Expr, b: Expr| Expr::Bin(op, Box::new(a), Box::new(b));
    let num = Expr::Num;
    let (mut out, mut whole) = (vec![Vec::new(); vars.len()], Vec::new());
    // 数で書いた下の端
    let mut low = vec![f64::NEG_INFINITY; vars.len()];
    for l in lits {
        if let (Expr::Var(v), Some(k)) = (&l.r, vars.iter().position(|v| matches!(&l.r, Expr::Var(n) if n == v))) {
            debug_assert_eq!(*v, vars[k]);
            if let Some(c) = (!vars.iter().any(|v| l.l.uses_var(v))).then(|| x.const_value(&l.l, "Σ・Π の条件").ok()).flatten() {
                match l.op {
                    Op::Le => low[k] = low[k].max(c.ceil()),
                    Op::Lt => low[k] = low[k].max(c.floor() + 1.0),
                    _ => {}
                }
            }
        }
    }
    for l in lits {
        if let Some((n, v, k)) = power_divisor(l) {
            if let Some(i) = vars.iter().position(|w| w == v).filter(|_| !vars.iter().any(|v| n.uses_var(v))) {
                let size = Expr::Call(Func::Abs, vec![n.clone()]);
                out[i].push(Lit { l: Expr::Var(v.into()), op: Op::Le, r: bin(BinOp::Add, bin(BinOp::Pow, size, num(1.0 / k)), num(1e-6)) });
                whole.push(n.clone());
            }
            continue;
        }
        let sides = match l.op {
            Op::Le | Op::Lt => vec![(&l.l, &l.r)],
            Op::Eq => vec![(&l.l, &l.r), (&l.r, &l.l)],
            Op::Ne => Vec::new(),
        };
        for (g, r) in sides {
            if vars.iter().any(|v| r.uses_var(v)) || !vars.iter().any(|v| g.uses_var(v)) {
                continue;
            }
            if let Some(shape) = bowl(x, vars, g) {
                let bound = if shape.squared { bin(BinOp::Pow, r.clone(), num(2.0)) } else { r.clone() };
                let room = Expr::Call(Func::Max, vec![bin(BinOp::Sub, bound, num(shape.least)), num(0.0)]);
                for (k, v) in vars.iter().enumerate() {
                    let d = bin(BinOp::Add, Expr::Call(Func::Sqrt, vec![bin(BinOp::Mul, num(shape.spread[k] * (1.0 + 1e-9)), room.clone())]), num(1e-6));
                    out[k].push(Lit { l: bin(BinOp::Sub, num(shape.middle[k]), d.clone()), op: Op::Le, r: Expr::Var(v.clone()) });
                    out[k].push(Lit { l: Expr::Var(v.clone()), op: Op::Le, r: bin(BinOp::Add, num(shape.middle[k]), d) });
                }
                if l.op == Op::Eq && shape.whole {
                    whole.push(r.clone());
                }
                continue;
            }
            let used: Vec<usize> = (0..vars.len()).filter(|&k| g.uses_var(&vars[k])).collect();
            if used.iter().any(|&k| !(low[k] >= 0.0)) || !rising(x, g, vars) {
                continue;
            }
            let names: Vec<&str> = used.iter().map(|&k| vars[k].as_str()).collect();
            let Some(p) = x.scalar(g).ok().and_then(|e| crate::eval::Program::compile_with(&e, &names, x.params).ok()) else { continue };
            let at = |i: usize, step: f64| {
                let v: Vec<f64> = used.iter().enumerate().map(|(j, &k)| low[k] + if j == i { step } else { 0.0 }).collect();
                let columns: Vec<&[f64]> = v.iter().map(std::slice::from_ref).collect();
                let mut o = [C::new(0.0, 0.0)];
                p.eval_batch(&columns, &mut o);
                o[0].re
            };
            let base = at(0, 0.0);
            let mut integral = base.fract() == 0.0;
            for (i, &k) in used.iter().enumerate() {
                let slope = at(i, 1.0) - base;
                integral &= slope.fract() == 0.0 && degree(g, vars).is_some_and(|d| d <= 1);
                // その添字の 1 次式で、増えるものだけ
                if slope > 0.0 && (at(i, 2.0) - base - 2.0 * slope).abs() <= 1e-9 * slope && (at(i, 7.0) - base - 7.0 * slope).abs() <= 1e-9 * slope {
                    let top = bin(BinOp::Add, bin(BinOp::Div, bin(BinOp::Sub, r.clone(), num(base)), num(slope)), num(low[k] + 1e-6));
                    out[k].push(Lit { l: Expr::Var(vars[k].clone()), op: Op::Le, r: top });
                }
            }
            if l.op == Op::Eq && integral {
                whole.push(r.clone());
            }
        }
    }
    (out, whole)
}
