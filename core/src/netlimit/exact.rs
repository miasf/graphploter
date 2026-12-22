//! 量が近づく極限の厳密値: 今の厳密な極限（1 変数・多変数）に直せる形だけを直す。直せなければ「見つからない」。
//!
//! 1. 中身が量 $q$ だけの式なら $\lim_{t \to q_0} F(t)$（$q$ が 0 以上と分かる形なら $t \to 0^+$）。全部の $t$ で決まるので、$X$ が何でも同じ値
//! 2. 数列の項: $a_n \to q_0$ を厳密に確かめてから $n \to \infty$ の極限
//! 3. $q$ が平方の和・ノルム（0 になる点が 1 つだけ）なら、その点での多変数の極限
//! 4. 数 $x$ の $|x| \to \infty$ なら、$x \to \pm\infty$ の 2 つが同じとき
//!
//! $q \to q_0$ となる $X$ があることは、照らし合わせの相手（今の道の値）が確かめている（無ければ値が出ず、答えも捨てられる）

use super::{terms, Form};
use crate::exact::convert::Converter;
use crate::exact::term::Term;
use crate::exact::Stop;
use crate::expand::Expander;
use crate::functions::Func;
use crate::parser::{BinOp, Expr, MLIM, MLIM_INNER};

/// 記法の表（`exact/convert.rs`）から呼ばれる
pub fn handler(c: &mut Converter, var: &str, args: &[Expr], body: &Expr) -> Result<Term, Stop> {
    let none = || Stop::NotFound("→ の左が式の極限は、この形ではまだ厳密に計算できません".into());
    let (defs, params) = c.context();
    // 分割の幅の極限: どの選び方でも同じなら、和を ∫ に替えた式
    if let Some(e) = super::partitions::exact_form(defs, params, var, args, body) {
        return c.term(&e);
    }
    let x = Expander::new(defs, params);
    let form = Form::read(&x, var, args, body).ok().flatten().ok_or_else(none)?;
    let limit = |c: &mut Converter, e: &Expr, v: &str, to: Expr, side: i8| {
        let mut args = vec![to];
        if side != 0 {
            args.push(Expr::Num(f64::from(side)));
        }
        c.term(&Expr::Binder { op: "lim".into(), var: v.into(), args, body: Box::new(e.clone()) })
    };
    let to = form.to[0].clone();
    // 1. 量だけの式
    let mut names = Vec::new();
    form.body.collect_vars(&mut names);
    let t = ["t", "s", "u", "v", "w"].into_iter().find(|t| !names.iter().any(|n| n == t) && !params.contains_key(*t)).unwrap_or("τ");
    if let Some(e) = form.by_quantity(t) {
        let side = if form.side != 0 { form.side } else { i8::from(form.targets[0] == 0.0 && positive(&form.lefts[0])) };
        if let Ok(v) = limit(c, &e, t, to.clone(), side) {
            return Ok(v);
        }
    }
    let inf = || Expr::Num(f64::INFINITY);
    // 2. 数列
    if form.sequence {
        let n = form.vars[0].clone();
        let open = |e: &Expr| terms::closed(e, &x, 0).ok_or_else(none);
        let (a, e) = (open(&form.lefts[0])?, open(&form.body)?);
        if form.targets[0].is_finite() {
            let (reached, want) = (limit(c, &a, &n, inf(), 0)?, c.term(&to)?);
            if reached != want {
                return Err(none());
            }
        }
        return limit(c, &e, &n, inf(), 0);
    }
    // 3. 平方の和・ノルムが 0 に近づく
    if form.lefts.len() == 1 && form.targets[0] == 0.0 {
        if let Some(at) = zero_of(&form.lefts[0], &form.vars) {
            if form.vars.len() == 1 {
                return limit(c, &form.body, &form.vars[0], at[0].clone(), 0);
            }
            let mut inner = form.body.clone();
            for v in form.vars[1..].iter().rev() {
                inner = Expr::Binder { op: MLIM_INNER.into(), var: v.clone(), args: Vec::new(), body: Box::new(inner) };
            }
            return c.term(&Expr::Binder { op: MLIM.into(), var: form.vars[0].clone(), args: at, body: Box::new(inner) });
        }
    }
    // 4. |x| → ∞
    if form.vars.len() == 1 && form.lefts.len() == 1 && form.targets[0] == f64::INFINITY && magnitude(&form.lefts[0], &form.vars[0]) {
        let right = limit(c, &form.body, &form.vars[0], inf(), 0)?;
        let left = limit(c, &form.body, &form.vars[0], Expr::Neg(Box::new(inf())), 0)?;
        if right == left {
            return Ok(right);
        }
        return Err(Stop::NotExist("$x \\to \\infty$ と $x \\to -\\infty$ で違う値に近づきます".into()));
    }
    Err(none())
}

fn even(e: &Expr) -> bool {
    matches!(e, Expr::Num(p) if *p > 0.0 && p % 2.0 == 0.0)
}

/// 0 以上と分かる形か（平方・絶対値・ノルム・平方根と、その和・正の数の倍）
fn positive(e: &Expr) -> bool {
    match e {
        Expr::Num(v) => *v >= 0.0,
        Expr::Bin(BinOp::Pow, _, p) => even(p),
        Expr::Bin(BinOp::Add | BinOp::Mul | BinOp::Div, a, b) => positive(a) && positive(b),
        Expr::Call(Func::Abs | Func::Sqrt, _) => true,
        Expr::Op { op, .. } => op == "norm",
        _ => false,
    }
}

/// $|x|$・$\lVert x\rVert$・$x^2$ の形か（$\infty$ に行くのは $x \to \pm\infty$ だけ）
fn magnitude(e: &Expr, var: &str) -> bool {
    let is = |e: &Expr| matches!(e, Expr::Var(v) if v == var);
    match e {
        Expr::Call(Func::Abs, a) => a.len() == 1 && is(&a[0]),
        Expr::Op { op, args } => op == "norm" && args.len() == 1 && is(&args[0]),
        Expr::Bin(BinOp::Pow, a, p) => is(a) && even(p),
        _ => false,
    }
}

/// 平方（偶数乗・絶対値）の和・ノルムで、全部の変数が 1 回ずつ $v - c$ の形で出るなら、0 になるただ 1 つの点
fn zero_of(e: &Expr, vars: &[String]) -> Option<Vec<Expr>> {
    let mut at: Vec<Option<Expr>> = vec![None; vars.len()];
    // v・v − c・v + c（c は変数を使わない）
    let mut shifted = |e: &Expr| -> Option<()> {
        let index = |e: &Expr| if let Expr::Var(v) = e { vars.iter().position(|w| w == v) } else { None };
        let constant = |e: &Expr| !vars.iter().any(|v| e.uses_var(v));
        let (i, c) = match e {
            Expr::Bin(BinOp::Sub, a, b) if constant(b) => (index(a)?, (**b).clone()),
            Expr::Bin(BinOp::Add, a, b) if constant(b) => (index(a)?, Expr::Neg(b.clone())),
            e => (index(e)?, Expr::Num(0.0)),
        };
        at[i].is_none().then(|| at[i] = Some(c))
    };
    let mut parts = vec![e];
    if let Expr::Call(Func::Sqrt, a) = e {
        parts = a.iter().collect();
    }
    while let Some(p) = parts.pop() {
        match p {
            Expr::Bin(BinOp::Add, a, b) => parts.extend([&**a, &**b]),
            Expr::Bin(BinOp::Mul, k, a) if matches!(**k, Expr::Num(v) if v > 0.0) => parts.push(a),
            Expr::Bin(BinOp::Pow, a, p) if even(p) => shifted(a)?,
            Expr::Call(Func::Abs, a) | Expr::Op { args: a, .. } => match a.as_slice() {
                [Expr::Tuple(items)] if matches!(p, Expr::Call(..)) || matches!(p, Expr::Op { op, .. } if op == "norm") => items.iter().try_for_each(&mut shifted)?,
                [v] if matches!(p, Expr::Call(..)) => shifted(v)?,
                _ => return None,
            },
            _ => return None,
        }
    }
    at.into_iter().collect()
}
