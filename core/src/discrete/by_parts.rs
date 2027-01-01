//! 積分で決めた数列の、部分積分で出る漸化式: $I_n=\int_0^1x^ne^x\,dx$ の下の $I_n=e-nI_{n-1}$・
//! $I_n=\int_0^{\pi/4}\tan^nx\,dx$ の下の $I_n+I_{n-2}=\frac1{n-1}$。
//!
//! 両辺の差を $\sum_jc_j(n)I_{n-j}+R(n)$ と読み、中身の和 $S(x)=\sum_jc_j(n)f_{n-j}(x)$ の原始関数 $G$ を
//! $\kappa(n)\,h(x)\,f_{n-k}(x)$ の形から探す。$G'=S$ と $G(b)-G(a)+R(n)=0$ を、$n$ も $x$ も文字のまま示せたときだけ真
//! （数を入れた値は、候補を減らすためだけに使う）。見つからなければ何も言わない

use super::letters::proved;
use crate::diff::{add, diff, mul, sub};
use crate::eval::{Params, Program};
use crate::functions::Func;
use crate::parser::{BinOp, Expr};

/// 番号のずれの上限
const DEEP: i64 = 3;

fn num(v: f64) -> Expr {
    Expr::Num(v)
}

fn div(a: Expr, b: Expr) -> Expr {
    Expr::Bin(BinOp::Div, Box::new(a), Box::new(b))
}

fn put(e: &Expr, v: &str, to: &Expr) -> Expr {
    e.substitute(&|n| (n == v).then(|| to.clone()))
}

fn value(e: &Expr, at: &[(&str, f64)], params: &Params) -> Option<f64> {
    let names: Vec<&str> = at.iter().map(|a| a.0).collect();
    let p = Program::compile_with(&crate::expand::expand(e, params).ok()?, &names, params).ok()?;
    let columns: Vec<[f64; 1]> = at.iter().map(|a| [a.1]).collect();
    let point: Vec<&[f64]> = columns.iter().map(|c| c.as_slice()).collect();
    let mut out = [num_complex::Complex64::new(0.0, 0.0)];
    p.eval_batch(&point, &mut out);
    (out[0].re.is_finite() && out[0].im.abs() < 1e-9).then_some(out[0].re)
}

/// 番号 $n-j$ の $j$
fn back(index: &Expr, n: &str) -> Option<i64> {
    let at = |v: f64| value(index, &[(n, v)], &Params::new());
    let (a, b) = (at(10.0)?, at(17.0)?);
    (b - a == 7.0 && a.fract() == 0.0).then_some(10 - a as i64).filter(|j| (0..=DEEP).contains(j))
}

/// 端での値。底が 0 の累乗 $0^{n-k}$（指数は正）は 0
fn at_end(e: &Expr, x: &str, end: &Expr, n: &str) -> Expr {
    put(e, x, end).rewrite(&|t| match t {
        Expr::Bin(BinOp::Pow, b, k) if k.uses_var(n) && !b.uses_var(n) && value(b, &[], &Params::new()).is_some_and(|v| v.abs() < 1e-14) => {
            proved(b, &num(0.0), &[], &[], &Params::new()).then(|| num(0.0))
        }
        _ => None,
    })
}

/// 等式 `l = r` が、番号の文字 `n` のどの（両辺の積分が決まる）整数でも成り立つと示せるか
pub(super) fn holds(l: &Expr, r: &Expr, n: &str, params: &Params) -> bool {
    crate::expand::isolated(|| shown(l, r, n, params)).is_some()
}

fn shown(l: &Expr, r: &Expr, n: &str, params: &Params) -> Option<()> {
    // 使う数列は 1 つだけ
    let found = std::cell::RefCell::new(Vec::<(String, i64)>::new());
    let odd = std::cell::Cell::new(false);
    for e in [l, r] {
        let _ = e.rewrite(&|t| {
            if let Expr::Index { name, index } = t {
                match back(index, n) {
                    Some(j) => found.borrow_mut().push((name.clone(), j)),
                    None => odd.set(true),
                }
            }
            None
        });
    }
    let mut found = found.into_inner();
    found.sort();
    found.dedup();
    let name = found.first()?.0.clone();
    if odd.get() || found.len() > DEEP as usize + 1 || found.iter().any(|f| f.0 != name) {
        return None;
    }
    let last = found.iter().map(|f| f.1).max()?;
    let defs = crate::expand::current_defs();
    let (own, shift, body) = defs.seq(&name)?.first_rule()?;
    let Expr::Binder { op, var: x, args, body } = body else { return None };
    let [a, b] = args.as_slice() else { return None };
    if op != "int" || shift != 0 || [a, b].iter().any(|e| e.uses_var(own) || e.infinity_sign().is_some()) || x == n {
        return None;
    }
    let index = |j: i64| if j == 0 { Expr::Var(n.into()) } else { sub(Expr::Var(n.into()), num(j as f64)) };
    let f = |j: i64| put(body, own, &index(j));
    // 差は、項について 1 次
    let gap = |to: &dyn Fn(i64) -> Expr| sub(l.clone(), r.clone()).rewrite(&|t| if let Expr::Index { index, .. } = t { Some(to(back(index, n)?)) } else { None });
    let rest = gap(&|_| num(0.0));
    let one = |j: i64| sub(gap(&|k| num(f64::from(u8::from(k == j)))), rest.clone());
    let letters: Vec<String> = found.iter().map(|f| format!("i{}", f.1)).chain([n.to_string()]).collect();
    let sum = found.iter().fold(rest.clone(), |t, f| add(t, mul(one(f.1), Expr::Var(format!("i{}", f.1)))));
    if !proved(&gap(&|k| Expr::Var(format!("i{k}"))), &sum, &letters, &letters[letters.len() - 1..], params) {
        return None;
    }
    let whole = found.iter().fold(num(0.0), |t, g| add(t, mul(one(g.1), f(g.1))));
    let own_x = Expr::Var(x.clone());
    let call = |g: Func| Expr::Call(g, vec![own_x.clone()]);
    let square = mul(own_x.clone(), own_x.clone());
    let heads = [
        num(1.0),
        own_x.clone(),
        add(num(1.0), own_x.clone()),
        sub(num(1.0), own_x.clone()),
        add(num(1.0), square.clone()),
        sub(num(1.0), square.clone()),
        mul(own_x.clone(), add(num(1.0), square)),
        call(Func::Sin),
        call(Func::Cos),
        call(Func::Tan),
        mul(call(Func::Sin), call(Func::Cos)),
        div(call(Func::Sin), call(Func::Cos)),
        div(call(Func::Cos), call(Func::Sin)),
    ];
    let letter = || Expr::Var(n.into());
    let scales = [num(1.0), letter(), sub(letter(), num(1.0)), add(letter(), num(1.0)), div(num(1.0), letter()), div(num(1.0), sub(letter(), num(1.0))), div(num(1.0), add(letter(), num(1.0)))];
    // 端の間の点
    let (p, q) = (value(a, &[], params)?, value(b, &[], params)?);
    let spots: Vec<f64> = [0.31, 0.57, 0.83].iter().map(|t| p + (q - p) * t).collect();
    let free = [x.clone(), n.to_string()];
    for k in 0..=last + 1 {
        for h in &heads {
            let g = mul(h.clone(), f(k));
            let Ok(slope) = diff(&g, x) else { continue };
            // 比が x によらず、候補のどれかか
            let ratio = |m: f64, at: f64| Some(value(&whole, &[(x, at), (n, m)], params)? / value(&slope, &[(x, at), (n, m)], params)?);
            let near = |u: f64, v: f64| (u - v).abs() <= 1e-9 * (1.0 + u.abs());
            let steady = |m: f64| {
                let v: Option<Vec<f64>> = spots.iter().map(|s| ratio(m, *s)).collect();
                v.filter(|v| v.iter().all(|u| u.is_finite() && near(*u, v[0]))).map(|v| v[0])
            };
            let (Some(u), Some(v)) = (steady(5.0), steady(8.0)) else { continue };
            for s in &scales {
                let (Some(su), Some(sv)) = (value(s, &[(n, 5.0)], params), value(s, &[(n, 8.0)], params)) else { continue };
                let c = u / su;
                if su == 0.0 || !near(v / sv, c) || (c * 12.0 - (c * 12.0).round()).abs() > 1e-7 {
                    continue;
                }
                let scale = mul(div(num((c * 12.0).round()), num(12.0)), s.clone());
                let primitive = mul(scale.clone(), g.clone());
                let ends = add(sub(at_end(&primitive, x, b, n), at_end(&primitive, x, a, n)), rest.clone());
                if proved(&mul(scale, slope.clone()), &whole, &free, &free[1..], params) && proved(&ends, &num(0.0), &free[1..], &free[1..], params) {
                    return Some(());
                }
            }
        }
    }
    None
}
