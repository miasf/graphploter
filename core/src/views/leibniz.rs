//! 端か中身に $x$ のある積分の微分を、式のまま開く（検算 q12。恒等式の判定 [`super::identities`] が使う）:
//! $\frac d{dx}\int_{a(x)}^{b(x)}g(t,x)\,dt=g(b,x)b'-g(a,x)a'+\int_a^b\partial_xg\,dt$。
//!
//! - $F(x)=\int_0^xg(t)\,dt$ と決めた行の $F'(x)$・$F''(x)$ も、右辺を開いて同じ規則で
//! - 中身に跳ぶ関数（床・符号・場合分けなど）があれば、開かない（端で微分できない所がある）
//! - どの $x$ でも発散する積分（$\int_0^x\frac{dt}t$）の等式を「真」と言わないように、[`converges`] で、値の決まる点があるかを見る

use crate::diff::{add, mul, sub};
use crate::eval::Params;
use crate::expand::Def;
use crate::functions::Func;
use crate::parser::Expr;

/// 開いた回数の上限の代わりに、定義をたどる深さだけを見る（自分自身を使う定義）
const DEEP: usize = 16;

/// 積分の無い式の導関数。`@diff(x)` の印のまま残すと、後から端を代入するときに、微分の文字と混ざる
fn slope(e: &Expr, x: &str, params: &Params) -> Option<Expr> {
    crate::diff::diff(&crate::expand::expand(e, params).ok()?, x).ok()
}

fn put(e: &Expr, v: &str, to: &Expr) -> Expr {
    crate::bound::put(e, v, to)
}

/// 節が 1 つでも `f` に当たるか
fn any(e: &Expr, f: &dyn Fn(&Expr) -> bool) -> bool {
    let found = std::cell::Cell::new(false);
    let _ = e.rewrite(&|x| {
        found.set(found.get() || f(x));
        None
    });
    found.get()
}

/// 端に文字のある積分か、積分の中に x のある式か
pub(crate) fn integral(e: &Expr) -> bool {
    any(e, &|x| matches!(x, Expr::Binder { op, args, .. } if op == "int" && args.len() == 2))
}

/// 中身が、どこでも滑らかと見てよいか（跳ぶ関数が無い。関数の名前は、右辺まで）
pub(crate) fn smooth(g: &Expr, params: &Params) -> bool {
    let Ok(open) = crate::expand::expand(g, params) else { return false };
    !any(&open, &|x| matches!(x, Expr::Call(Func::Floor | Func::Ceil | Func::Round | Func::Sign | Func::Heaviside | Func::Mod | Func::Piece | Func::Dirac, _)))
}

/// 式 `e` の x での微分を、積分の微分を開いて
fn derived(e: &Expr, x: &str, params: &Params) -> Option<Expr> {
    if !integral(e) {
        return slope(e, x, params);
    }
    Some(match e {
        Expr::Neg(a) => Expr::Neg(Box::new(derived(a, x, params)?)),
        Expr::Bin(op, a, b) => {
            use crate::parser::BinOp;
            match op {
                BinOp::Add => add(derived(a, x, params)?, derived(b, x, params)?),
                BinOp::Sub => sub(derived(a, x, params)?, derived(b, x, params)?),
                BinOp::Mul => add(mul(derived(a, x, params)?, (**b).clone()), mul((**a).clone(), derived(b, x, params)?)),
                _ => return None,
            }
        }
        Expr::Binder { op, var, args, body } if op == "int" => {
            let [lo, hi] = &args[..] else { return None };
            // 入れ子の束縛の文字が端に出れば、入れた式と混ざる
            let mixed = any(body, &|b| matches!(b, Expr::Binder { op, var, .. } if op != "diff" && (lo.uses_var(var) || hi.uses_var(var) || var == x)));
            if var == x {
                return derived(&crate::bound::renamed(e, &[x.to_string()]), x, params);
            }
            if mixed || !smooth(body, params) {
                return None;
            }
            // 積分の無い中身は、先に開く（中の微分の印の文字と、端の式が混ざらない）
            let body = &if integral(body) { (**body).clone() } else { crate::expand::expand(body, params).ok()? };
            let end = |b: &Expr| Some(if b.infinity_sign().is_some() || !b.uses_var(x) { Expr::Num(0.0) } else { mul(put(body, var, b), slope(b, x, params)?) });
            let inside = if body.uses_var(x) {
                Expr::Binder { op: "int".into(), var: var.clone(), args: args.clone(), body: Box::new(derived(body, x, params)?) }
            } else {
                Expr::Num(0.0)
            };
            add(sub(end(hi)?, end(lo)?), inside)
        }
        _ => return None,
    })
}

/// 積分を右辺に持つ関数の、引数の名前と式
pub(crate) fn defined(name: &str) -> Option<(String, Expr)> {
    let defs = crate::expand::current_defs();
    match defs.get(name)? {
        Def::Function { args, body } if args.len() == 1 && integral(body) && !defs.returns(name) => Some((args[0].clone(), body.clone())),
        _ => None,
    }
}

/// 積分を右辺に持つ関数の値 $F(u)$ を、右辺に
pub(crate) fn inlined(e: &Expr, depth: usize) -> Expr {
    e.rewrite(&|x| {
        let Expr::Apply { name, primes: 0, args } = x else { return None };
        let ([u], Some((v, body))) = (&args[..], defined(name).filter(|_| depth < DEEP)) else { return None };
        Some(inlined(&put(&body, &v, u), depth + 1))
    })
}

/// 積分のある式の x での導関数（関数の値 $F(u)$ は右辺に開く）。開けなければ None
pub(crate) fn rate(e: &Expr, x: &str, params: &Params) -> Option<Expr> {
    derived(&inlined(e, 0), x, params)
}

/// 関数の値を右辺に開き、積分の外と中身を、展開した式に
pub(crate) fn laid(e: &Expr, params: &Params) -> Option<Expr> {
    fn go(e: &Expr, params: &Params) -> Option<Expr> {
        if !integral(e) {
            return crate::expand::expand(e, params).ok();
        }
        Some(match e {
            Expr::Neg(a) => Expr::Neg(Box::new(go(a, params)?)),
            Expr::Bin(op, a, b) => Expr::Bin(*op, Box::new(go(a, params)?), Box::new(go(b, params)?)),
            Expr::Call(f, v) => Expr::Call(*f, v.iter().map(|a| go(a, params)).collect::<Option<_>>()?),
            Expr::Binder { op, var, args, body } if op == "int" => {
                Expr::Binder { op: op.clone(), var: var.clone(), args: args.iter().map(|a| if a.infinity_sign().is_some() { Some(a.clone()) } else { go(a, params) }).collect::<Option<_>>()?, body: Box::new(go(body, params)?) }
            }
            _ => return None,
        })
    }
    go(&inlined(e, 0), params)
}

/// 上端と下端の同じ積分を 0 に
pub(crate) fn emptied(e: &Expr, params: &Params) -> Expr {
    e.rewrite(&|x| match x {
        Expr::Binder { op, args, .. } if op == "int" && args.len() == 2 && args.iter().all(|a| a.infinity_sign().is_none()) && crate::belongs::is_exact_zero(&sub(args[1].clone(), args[0].clone()), params) => Some(Expr::Num(0.0)),
        _ => None,
    })
}

/// $\lim_{x\to\infty}\int_a^xg(t)\,dt=\int_a^\infty g(t)\,dt$（広義積分の定義）。x が、1 つの積分の上端のほかに出ない式だけ
fn to_the_end(e: &Expr, x: &str, end: &Expr) -> Option<Expr> {
    use crate::parser::BinOp;
    if !e.uses_var(x) {
        return Some(e.clone());
    }
    let go = |e: &Expr| to_the_end(e, x, end).map(Box::new);
    Some(match e {
        Expr::Neg(a) => Expr::Neg(go(a)?),
        // 発散する 2 つの積分の差を、∞ − ∞ にしない
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub | BinOp::Mul), a, b) if !(a.uses_var(x) && b.uses_var(x)) => Expr::Bin(*op, go(a)?, go(b)?),
        Expr::Bin(BinOp::Div, a, b) if !b.uses_var(x) => Expr::Bin(BinOp::Div, go(a)?, b.clone()),
        Expr::Binder { op, var, args, body } if op == "int" && var != x && !body.uses_var(x) => match &args[..] {
            [lo, Expr::Var(v)] if v == x && !lo.uses_var(x) && lo.infinity_sign() != Some(1) => Expr::Binder { op: op.clone(), var: var.clone(), args: vec![lo.clone(), end.clone()], body: body.clone() },
            _ => return None,
        },
        _ => return None,
    })
}

fn repeated(e: Expr, x: &str, times: u32, params: &Params) -> Option<Expr> {
    (0..times).try_fold(e, |e, _| derived(&e, x, params))
}

/// 積分の微分を全部開いた式。開くものが無いか、開けないものがあれば None
pub(crate) fn opened(e: &Expr, params: &Params) -> Option<Expr> {
    let (changed, failed) = (std::cell::Cell::new(false), std::cell::Cell::new(false));
    let out = e.rewrite(&|n| {
        let new = match n {
            Expr::Binder { op, var, args, body } if op == "lim" => {
                let end = args.first().filter(|a| args.len() == 1 && a.infinity_sign() == Some(1))?;
                let body = crate::bound::renamed(&inlined(body, 0), std::slice::from_ref(var));
                let new = to_the_end(&body, var, end).filter(|_| body.uses_var(var) && integral(&body))?;
                changed.set(true);
                return Some(new);
            }
            Expr::Binder { op, var, args, body } if op == "diff" => {
                let body = inlined(body, 0);
                if !integral(&body) {
                    return None;
                }
                let times = match &args[..] {
                    [] => 1,
                    [Expr::Num(k)] if *k >= 1.0 && k.fract() == 0.0 => *k as u32,
                    _ => {
                        failed.set(true);
                        return None;
                    }
                };
                repeated(body, var, times, params)
            }
            Expr::Apply { name, primes, args } if *primes > 0 => {
                let (v, body) = defined(name)?;
                let [u] = &args[..] else { return None };
                repeated(inlined(&body, 1), &v, u32::from(*primes), params).map(|d| match u {
                    Expr::Var(w) if *w == v => d,
                    _ => put(&d, &v, u),
                })
            }
            _ => return None,
        };
        match new {
            Some(new) => {
                changed.set(true);
                return Some(new);
            }
            None => failed.set(true),
        }
        None
    });
    (changed.get() && !failed.get()).then_some(out)
}

/// 辺の文 `text` の値が、x のどこかで決まるか（どの点でも発散する積分の等式を、真と言わない）
pub(super) fn converges(text: &str, letters: &[String], params: &Params) -> bool {
    [0.5, -0.5, 1.5, -1.5].iter().any(|v| {
        let mut p = params.clone();
        letters.iter().for_each(|l| {
            p.insert(l.clone(), num_complex::Complex64::new(*v, 0.0));
        });
        crate::equation::eval_constant_with(text, &p).is_ok()
    })
}

/// 和の項: 負か・積分（端・文字・中身。掛かる式は中へ入れる）か、ほかの式
fn terms(e: &Expr, minus: bool, out: &mut Vec<(bool, Expr)>) {
    use crate::parser::BinOp;
    match e {
        Expr::Neg(a) => terms(a, !minus, out),
        Expr::Bin(BinOp::Add, a, b) => {
            terms(a, minus, out);
            terms(b, minus, out);
        }
        Expr::Bin(BinOp::Sub, a, b) => {
            terms(a, minus, out);
            terms(b, !minus, out);
        }
        e => out.push((minus, e.clone())),
    }
}

/// 差 `e` の中の、端の同じ積分を 1 つにまとめた式。まとめた中身が 0 と示せれば、その積分は消える
/// （$\int_0^x\cos t^2\,dt$ のように、式で書けない積分どうしの等しさを見る）
pub(crate) fn gathered(e: &Expr, zero: &dyn Fn(&Expr) -> bool) -> Expr {
    let mut parts = Vec::new();
    terms(e, false, &mut parts);
    let mut rest = Expr::Num(0.0);
    let mut held: Vec<(String, Vec<Expr>, Expr)> = Vec::new();
    let signed = |minus: bool, a: Expr, b: Expr| if minus { sub(a, b) } else { add(a, b) };
    for (minus, p) in parts {
        // c·∫g = ∫c·g
        let (by, whole) = match &p {
            Expr::Bin(crate::parser::BinOp::Mul, a, b) if matches!(**b, Expr::Binder { .. }) && !integral(a) => (Some((**a).clone()), (**b).clone()),
            Expr::Bin(crate::parser::BinOp::Mul, a, b) if matches!(**a, Expr::Binder { .. }) && !integral(b) => (Some((**b).clone()), (**a).clone()),
            _ => (None, p.clone()),
        };
        let Expr::Binder { op, var, args, body } = &whole else {
            rest = signed(minus, rest, p);
            continue;
        };
        if op != "int" || args.len() != 2 || by.as_ref().is_some_and(|c| c.uses_var(var)) {
            rest = signed(minus, rest, p);
            continue;
        }
        let inner = by.map_or((**body).clone(), |c| mul(c, (**body).clone()));
        match held.iter_mut().find(|h| h.1 == *args && (h.0 == *var || !inner.uses_var(&h.0))) {
            Some(h) => h.2 = signed(minus, h.2.clone(), put(&inner, var, &Expr::Var(h.0.clone()))),
            None => held.push((var.clone(), args.clone(), signed(minus, Expr::Num(0.0), inner))),
        }
    }
    held.into_iter().filter(|h| !zero(&h.2)).fold(rest, |out, (var, args, body)| add(out, Expr::Binder { op: "int".into(), var, args, body: Box::new(body) }))
}
