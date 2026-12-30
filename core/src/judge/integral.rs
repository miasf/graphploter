//! 文の中の定積分を、原始関数で正確に開く（文書 33 の TI15）: 積分する式が、積分の変数の多項式・$\sin$・$\cos$・指数関数・双曲線関数
//! （中は 1 次式）の定数倍と和なら、$\int_a^bf\,dt=F(b)-F(a)$。端と係数はほかの文字を含んでよい。
//! 奇関数の項と、$\sin mx\cos nx$ のような三角関数の積は [`crate::exact_zero`]。それ以外の積分は、そのまま残す

use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};

/// 開く次数の上限
const DEGREE: usize = 16;

fn num(v: f64) -> Expr {
    Expr::Num(v)
}

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

/// 式の中の、開ける定積分を全部開く。1 つも開かなければ None。`whole` は、整数の値だけを取る文字か
pub(super) fn closed(e: &Expr, whole: &dyn Fn(&str) -> bool) -> Option<Expr> {
    let hit = std::cell::Cell::new(false);
    let open = |e: &Expr| {
        e.rewrite(&|x| {
            let Expr::Binder { op, var, args, body } = x else { return None };
            let [lo, hi] = &args[..] else { return None };
            if op != "int" || lo.infinity_sign().is_some() || hi.infinity_sign().is_some() {
                return None;
            }
            // 内側の積分から
            let inner = closed(body, whole).unwrap_or_else(|| (**body).clone());
            let (lo, hi) = (closed(lo, whole).unwrap_or_else(|| lo.clone()), closed(hi, whole).unwrap_or_else(|| hi.clone()));
            let calc = crate::exact_zero::Calc::new(whole);
            // ∫ c e^{iθ} = ∫ c cos θ + i ∫ c sin θ
            if let Some((rest, angle)) = phase(&inner, var) {
                if angle == num(0.0) {
                    let whole_part = Expr::Binder { op: op.clone(), var: var.clone(), args: vec![lo.clone(), hi.clone()], body: Box::new(rest) };
                    let out = closed(&whole_part, whole)?;
                    hit.set(true);
                    return Some(out);
                }
                let part = |f: Func| {
                    let body = bin(BinOp::Mul, rest.clone(), Expr::Call(f, vec![angle.clone()]));
                    let whole_part = Expr::Binder { op: op.clone(), var: var.clone(), args: vec![lo.clone(), hi.clone()], body: Box::new(if rest == num(1.0) { Expr::Call(f, vec![angle.clone()]) } else { body }) };
                    closed(&whole_part, whole)
                };
                let (re, im) = (part(Func::Cos)?, part(Func::Sin)?);
                hit.set(true);
                return Some(if im == num(0.0) { re } else { bin(BinOp::Add, re, bin(BinOp::Mul, Expr::Const(Constant::I), im)) });
            }
            // 区間の中点について奇関数の項は 0
            let inner = calc.even_part(var, &lo, &hi, &inner).unwrap_or(inner);
            if inner == num(0.0) {
                hit.set(true);
                return Some(inner);
            }
            let Some(top) = primitive(&inner, var) else {
                let out = calc.integral(var, &lo, &hi, &inner)?;
                hit.set(true);
                return Some(out);
            };
            let at = |p: &Expr| top.substitute(&|v| (v == var).then(|| p.clone()));
            hit.set(true);
            Some(bin(BinOp::Sub, at(&hi), at(&lo)))
        })
    };
    let out = open(e);
    hit.get().then_some(out)
}

/// 式が $c\,e^{i\theta_1}e^{i\theta_2}\cdots$（θ は t を含む実数の式、共役 $\overline{e^{i\theta}}$ も）なら、c と θ の和
fn phase(e: &Expr, t: &str) -> Option<(Expr, Expr)> {
    fn has_i(e: &Expr) -> bool {
        let hit = std::cell::Cell::new(false);
        e.rewrite(&|x| {
            hit.set(hit.get() || matches!(x, Expr::Const(Constant::I)));
            None
        });
        hit.get()
    }
    /// 純虚数の式 iθ の θ
    fn over_i(e: &Expr) -> Option<Expr> {
        match e {
            Expr::Const(Constant::I) => Some(num(1.0)),
            Expr::Neg(a) => Some(Expr::Neg(Box::new(over_i(a)?))),
            Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => Some(bin(*op, over_i(a)?, over_i(b)?)),
            Expr::Bin(BinOp::Mul, a, b) => match (has_i(a), has_i(b)) {
                (true, false) => over_i(a).map(|a| if a == num(1.0) { (**b).clone() } else { bin(BinOp::Mul, a, (**b).clone()) }),
                (false, true) => over_i(b).map(|b| if b == num(1.0) { (**a).clone() } else { bin(BinOp::Mul, (**a).clone(), b) }),
                _ => None,
            },
            Expr::Bin(BinOp::Div, a, b) if !has_i(b) => Some(bin(BinOp::Div, over_i(a)?, (**b).clone())),
            _ => None,
        }
    }
    fn factors(e: &Expr, back: bool, rest: &mut Vec<Expr>, angles: &mut Vec<Expr>) -> Option<()> {
        let mut turn = |u: &Expr| {
            let u = over_i(u)?;
            angles.push(if back { Expr::Neg(Box::new(u)) } else { u });
            Some(())
        };
        match e {
            Expr::Bin(BinOp::Pow, a, u) if matches!(**a, Expr::Const(Constant::E)) && has_i(u) => turn(u),
            Expr::Call(Func::Exp, u) if u.len() == 1 && has_i(&u[0]) => turn(&u[0]),
            Expr::Call(Func::Conj, v) if v.len() == 1 => factors(&v[0], !back, rest, angles),
            Expr::Bin(BinOp::Mul, a, b) => {
                factors(a, back, rest, angles)?;
                factors(b, back, rest, angles)
            }
            e if has_i(e) => None,
            e => {
                rest.push(e.clone());
                Some(())
            }
        }
    }
    let (mut rest, mut angles) = (Vec::new(), Vec::new());
    factors(e, false, &mut rest, &mut angles)?;
    if angles.is_empty() || !e.uses_var(t) {
        return None;
    }
    // e^{ikt} とその共役の積は、角が打ち消し合う
    let mut k = 0;
    while k < angles.len() {
        let back = if let Expr::Neg(a) = &angles[k] { (**a).clone() } else { Expr::Neg(Box::new(angles[k].clone())) };
        match angles.iter().skip(k + 1).position(|a| *a == back) {
            Some(j) => {
                angles.remove(k + 1 + j);
                angles.remove(k);
            }
            None => k += 1,
        }
    }
    if angles.is_empty() {
        angles.push(num(0.0));
    }
    let angle = angles.into_iter().reduce(|a, b| match b {
        Expr::Neg(b) => bin(BinOp::Sub, a, *b),
        b => bin(BinOp::Add, a, b),
    })?;
    Some((rest.into_iter().reduce(|a, b| bin(BinOp::Mul, a, b)).unwrap_or(num(1.0)), collected(&angle, t)))
}

/// $mt-nt$ を $(m-n)t$ に
fn collected(e: &Expr, t: &str) -> Expr {
    if *e == num(0.0) {
        return e.clone();
    }
    match polynomial(e, t).as_deref() {
        Some([z, a]) if *z == num(0.0) => bin(BinOp::Mul, a.clone(), Expr::Var(t.into())),
        _ => e.clone(),
    }
}

/// 変数 `t` の原始関数
fn primitive(e: &Expr, t: &str) -> Option<Expr> {
    if let Some(c) = polynomial(e, t) {
        let mut out = num(0.0);
        for (k, c) in c.into_iter().enumerate() {
            let k = k as f64 + 1.0;
            let term = bin(BinOp::Div, bin(BinOp::Mul, c, bin(BinOp::Pow, Expr::Var(t.into()), num(k))), num(k));
            out = if out == num(0.0) { term } else { bin(BinOp::Add, out, term) };
        }
        return Some(out);
    }
    match e {
        Expr::Neg(a) => Some(Expr::Neg(Box::new(primitive(a, t)?))),
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => Some(bin(*op, primitive(a, t)?, primitive(b, t)?)),
        Expr::Bin(BinOp::Mul, a, b) if !a.uses_var(t) => Some(bin(BinOp::Mul, (**a).clone(), primitive(b, t)?)),
        Expr::Bin(BinOp::Mul | BinOp::Div, a, b) if !b.uses_var(t) => {
            let Expr::Bin(op, ..) = e else { return None };
            Some(bin(*op, primitive(a, t)?, (**b).clone()))
        }
        Expr::Bin(BinOp::Pow, a, b) if matches!(**a, Expr::Const(Constant::E)) => Some(bin(BinOp::Div, e.clone(), slope(b, t)?)),
        Expr::Call(f, a) if a.len() == 1 => {
            let k = slope(&a[0], t)?;
            let call = |f: Func| Expr::Call(f, a.clone());
            let top = match f {
                Func::Sin => Expr::Neg(Box::new(call(Func::Cos))),
                Func::Cos => call(Func::Sin),
                Func::Exp => call(Func::Exp),
                Func::Sinh => call(Func::Cosh),
                Func::Cosh => call(Func::Sinh),
                _ => return None,
            };
            Some(bin(BinOp::Div, top, k))
        }
        _ => None,
    }
}

/// $at+b$ の $a$（0 でない数）
fn slope(e: &Expr, t: &str) -> Option<Expr> {
    let c = polynomial(e, t)?;
    match &c[..] {
        [_, a] => value(a).filter(|v| *v != 0.0).map(num),
        _ => None,
    }
}

/// 整数だけの式の値
fn value(e: &Expr) -> Option<f64> {
    let v = match e {
        Expr::Num(v) => *v,
        Expr::Neg(a) => -value(a)?,
        Expr::Bin(op, a, b) => {
            let (a, b) = (value(a)?, value(b)?);
            match op {
                BinOp::Add => a + b,
                BinOp::Sub => a - b,
                BinOp::Mul => a * b,
                _ => return None,
            }
        }
        _ => return None,
    };
    (v.fract() == 0.0 && v.abs() < 1e9).then_some(v)
}

/// `t` の多項式の係数（定数の項から）
fn polynomial(e: &Expr, t: &str) -> Option<Vec<Expr>> {
    let zero = num(0.0);
    if !e.uses_var(t) {
        return Some(vec![e.clone()]);
    }
    let add = |a: Expr, b: Expr| if a == zero { b } else if b == zero { a } else { bin(BinOp::Add, a, b) };
    let times = |p: &[Expr], q: &[Expr]| -> Option<Vec<Expr>> {
        if p.len() + q.len() > DEGREE + 2 {
            return None;
        }
        let mut out = vec![zero.clone(); p.len() + q.len() - 1];
        for (i, a) in p.iter().enumerate() {
            for (j, b) in q.iter().enumerate() {
                let c = match (a, b) {
                    (x, _) | (_, x) if *x == zero => continue,
                    (Expr::Num(v), x) | (x, Expr::Num(v)) if *v == 1.0 => x.clone(),
                    _ => bin(BinOp::Mul, a.clone(), b.clone()),
                };
                out[i + j] = add(out[i + j].clone(), c);
            }
        }
        Some(out)
    };
    Some(match e {
        Expr::Var(v) if v == t => vec![zero, num(1.0)],
        Expr::Neg(a) => polynomial(a, t)?.into_iter().map(|c| if c == zero { c } else { Expr::Neg(Box::new(c)) }).collect(),
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            let (mut p, q) = (polynomial(a, t)?, polynomial(b, t)?);
            p.resize(p.len().max(q.len()), zero.clone());
            for (x, y) in p.iter_mut().zip(q) {
                let y = if *op == BinOp::Sub && y != zero { Expr::Neg(Box::new(y)) } else { y };
                *x = add(x.clone(), y);
            }
            p
        }
        Expr::Bin(BinOp::Mul, a, b) => times(&polynomial(a, t)?, &polynomial(b, t)?)?,
        Expr::Bin(BinOp::Div, a, b) if !b.uses_var(t) => polynomial(a, t)?.into_iter().map(|c| if c == zero { c } else { bin(BinOp::Div, c, (**b).clone()) }).collect(),
        Expr::Bin(BinOp::Pow, a, b) => {
            let Expr::Num(k) = **b else { return None };
            if k.fract() != 0.0 || !(1.0..=DEGREE as f64).contains(&k) {
                return None;
            }
            let p = polynomial(a, t)?;
            let mut out = p.clone();
            for _ in 1..k as usize {
                out = times(&out, &p)?;
            }
            out
        }
        _ => return None,
    })
}
