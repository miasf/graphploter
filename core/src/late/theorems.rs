//! 和・積分・上限の公式で、値の分かる式に直してから比べる。
//!
//! | 式 | 直した式 |
//! |---|---|
//! | $J(0)$・$J''(0)$（$J$ はべき級数で決めた関数） | $x^0$ の項 |
//! | $K''(0)$（$K(t)=\ln\int_0^\infty e^{tx}e^{-x}dx$） | 積分を $t$ の式に直してから微分 |
//! | $\sum_{k\ge1}\frac{\mu(k)}{k^s}$・$\frac{\varphi(k)}{k^s}$・$\frac{\lvert\mu(k)\rvert}{k^s}$ | $\frac1{\zeta(s)}$・$\frac{\zeta(s-1)}{\zeta(s)}$・$\frac{\zeta(s)}{\zeta(2s)}$ |
//! | $\int_a^\infty g(\lfloor x\rfloor)\,dx$・$\int_a^\infty g(\lceil x\rceil)\,dx$（$a$ は整数） | $\sum_{n\ge a}g(n)$・$\sum_{n\ge a+1}g(n)$ |
//! | $\sup_{x\in\mathbb R}\lvert c\sin(ax+b)\rvert$（$a\ne0$、$c$ は $x$ によらない） | $\lvert c\rvert$ |
//! | $\int_0^1x^{cx}dx$ | $\sum_{n\ge1}\frac{(-c)^{n-1}}{n^n}$ |
//! | $\frac1\pi\int_0^\pi\cos(x\sin t)\,dt$ | $J_0(x)$（ベッセルの積分。[`super::figures`] も使う） |
//! | 積分の中の、番号つきの関数 $H_2(x)$ | 定義を開いた式 |

use super::{any, integer, sides, Ask, Found};
use crate::diff::{div, mul, neg, pow, sub};
use crate::eval::Params;
use crate::exact::vanish::{self, Zero};
use crate::expand::Def;
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr, Formula};
use std::cell::RefCell;

type Rule = fn(&Expr, &Params) -> Option<Expr>;
const RULES: &[(Rule, &str)] = &[
    (center, "べき級数で決めた関数の、中心での値（x⁰ の項）を使いました"),
    (moments, "積分を、文字の式に直してから微分しました"),
    (arithmetic, "ディリクレ級数の公式（ζ(s) の比）を使いました"),
    (floors, "⌊x⌋・⌈x⌉ は整数と次の整数の間で一定なので、積分を和に直しました"),
    (amplitude, "sin・cos の絶対値の、実数全体での上限は 1 なので、振幅に直しました"),
    (dream, "xˣ = e^(x ln x) を級数に展開して、項ごとに積分した式（Σ 1/nⁿ の形）に直しました"),
    (bessel, "ベッセルの積分 Jₙ(x) = (1/π)∫₀^π cos(nt − x sin t) dt を使いました"),
];

fn num(v: f64) -> Expr {
    Expr::Num(v)
}

fn call(f: Func, a: Expr) -> Expr {
    Expr::Call(f, vec![a])
}

/// 決めた関数の呼び出し $f^{(p)}(a)$。番号つきの名前 $J_0(0)$ は、`J0` の定義
pub(super) fn called(e: &Expr) -> Option<(String, u32, &Expr)> {
    match e {
        Expr::Apply { name, primes, args } => match args.as_slice() {
            [a] => Some((name.clone(), u32::from(*primes), a)),
            _ => None,
        },
        Expr::Op { op, args } if op == "#subcall" => match args.as_slice() {
            [Expr::Text(n), Expr::Num(k), Expr::Text(up), a] if up.is_empty() && k.fract() == 0.0 => Some((format!("{n}{k}"), 0, a)),
            _ => None,
        },
        _ => None,
    }
}

fn center(e: &Expr, _: &Params) -> Option<Expr> {
    let (name, p, at) = called(e)?;
    if integer(at) != Some(0) {
        return None;
    }
    super::series::defined(&name)?.at_center(p).map(|v| crate::judge::literal::written(&v))
}

/// $K^{(p)}(c)$: 定義の中の積分を、$c$ の近くの文字 $t$ の式に直す
fn moments(e: &Expr, params: &Params) -> Option<Expr> {
    use crate::exact::limit::Point;
    use crate::exact::term::Term;
    let (name, p, at) = called(e)?;
    let c = integer(at)?;
    if p == 0 {
        return None;
    }
    let defs = crate::expand::current_defs();
    let Some(Def::Function { args, body }) = defs.get(&name) else { return None };
    let [v] = args.as_slice() else { return None };
    if !any(body, &|x| matches!(x, Expr::Binder { op, .. } if op == "int")) {
        return None;
    }
    let letter = "ϑ";
    let body = body.substitute(&|n: &str| (n == v).then(|| Expr::Var(letter.into())));
    let near = |s: i64| Point::Finite(Term::rat(c * 2 + s, 2));
    // e^{tx}·3·e^{-3x} を 3·e^{(t−3)x} に
    let body = body.rewrite(&|x| {
        let Expr::Binder { op, var, args, body } = x else { return None };
        let (mut powers, mut by) = (Vec::new(), num(1.0));
        fn go(e: &Expr, x: &str, powers: &mut Vec<Expr>, by: &mut Expr) -> Option<()> {
            match e {
                Expr::Bin(BinOp::Mul, a, b) => {
                    go(a, x, powers, by)?;
                    go(b, x, powers, by)
                }
                Expr::Bin(BinOp::Pow, b, n) if **b == Expr::Const(Constant::E) => {
                    powers.push((**n).clone());
                    Some(())
                }
                e if !e.uses_var(x) => {
                    *by = mul(by.clone(), e.clone());
                    Some(())
                }
                _ => None,
            }
        }
        if op != "int" {
            return None;
        }
        go(body, var, &mut powers, &mut by)?;
        let whole = pow(Expr::Const(Constant::E), powers.into_iter().reduce(crate::diff::add)?);
        let body = if by == num(1.0) { whole } else { Expr::Bin(BinOp::Mul, Box::new(by), Box::new(whole)) };
        Some(Expr::Binder { op: op.clone(), var: var.clone(), args: args.clone(), body: Box::new(body) })
    });
    // ∫_0^∞ C e^{s(ϑ)x} dx = −C/s(ϑ)（ϑ が c の近くで s < 0 のとき）
    let body = body.rewrite(&|x| {
        let Expr::Binder { op, var, args, body } = x else { return None };
        if op != "int" || args.len() != 2 || integer(&args[0]) != Some(0) || args[1].infinity_sign() != Some(1) {
            return None;
        }
        let (by, wave) = match &**body {
            Expr::Bin(BinOp::Mul, a, b) if !a.uses_var(var) => ((**a).clone(), &**b),
            e => (num(1.0), e),
        };
        let Expr::Bin(BinOp::Pow, b, n) = wave else { return None };
        if **b != Expr::Const(Constant::E) || crate::expand::expand(&n.substitute(&|v: &str| (v == var).then(|| num(0.0))), params).ok().and_then(|e| super::value_at(&e, &[(letter, 0.3)], params)) != Some(0.0) {
            return None;
        }
        let rate = crate::diff::diff(n, var).ok().filter(|r| !r.uses_var(var))?;
        // 指数が x と ϑ のどちらについても 1 次で、ϑ = c ± 1/2 で負なら、その間でも負
        let flat = crate::diff::diff(&rate, letter).ok().filter(|r| !r.uses_var(letter)).is_some();
        let below = |s: f64| super::value_at(&rate, &[(letter, c as f64 + s)], params).is_some_and(|v| v < 0.0);
        (flat && below(-0.5) && below(0.5)).then(|| div(neg(by), rate))
    });
    let t = crate::exact::with_work_limit(2_000_000, || {
        let mut k = crate::exact::convert::Converter::new(&defs, params);
        let outer = vec![crate::exact::multiple::Step::Range(letter.into(), near(-1), near(1))];
        k.hold(letter, Term::Sym(letter.into()), crate::exact::assume::Props::REAL);
        let t = crate::exact::multiple::with_outer(&outer, || k.term(&body));
        t.ok().filter(|t| !t.has_division_by_zero())
    })
    .0?;
    let open = crate::judge::closed::expr(&t)?;
    if any(&open, &|x| matches!(x, Expr::Binder { .. })) {
        return None;
    }
    let slope = crate::diff::diff_n(&open, letter, p as usize).ok()?;
    Some(slope.substitute(&|n: &str| (n == letter).then(|| num(c as f64))))
}

/// 番号 `k` の数論の関数か
fn named(e: &Expr, k: &str) -> Option<&'static str> {
    let own = |a: &Expr| matches!(a, Expr::Var(v) if v == k);
    match e {
        Expr::Call(Func::Moebius, v) if own(v.first()?) => Some("mu"),
        Expr::Call(Func::Totient, v) if own(v.first()?) => Some("phi"),
        Expr::Op { op, args } if op == "#subcall" => match args.as_slice() {
            [Expr::Text(n), Expr::Text(a), Expr::Text(b), v] if a.is_empty() && b.is_empty() && own(v) && !crate::expand::is_defined(n) => match n.as_str() {
                "mu" => Some("mu"),
                "phi" | "varphi" => Some("phi"),
                _ => None,
            },
            _ => None,
        },
        _ => None,
    }
}

fn arithmetic(e: &Expr, _: &Params) -> Option<Expr> {
    let Expr::Binder { op, var, args, body } = e else { return None };
    if op != "sum" || args.len() != 2 || integer(&args[0]) != Some(1) || args[1].infinity_sign() != Some(1) {
        return None;
    }
    let Expr::Bin(BinOp::Div, top, bottom) = &**body else { return None };
    let s = match &**bottom {
        Expr::Bin(BinOp::Pow, b, s) if matches!(&**b, Expr::Var(v) if v == var) => integer(s)?,
        _ => return None,
    };
    let zeta = |s: i64| call(Func::Zeta, num(s as f64));
    match &**top {
        Expr::Call(Func::Abs, v) if named(v.first()?, var)? == "mu" && s >= 2 => Some(div(zeta(s), zeta(2 * s))),
        Expr::Bin(BinOp::Pow, b, n) if integer(n) == Some(2) && named(b, var)? == "mu" && s >= 2 => Some(div(zeta(s), zeta(2 * s))),
        t => match named(t, var)? {
            "mu" if s >= 2 => Some(div(num(1.0), zeta(s))),
            "phi" if s >= 3 => Some(div(zeta(s - 1), zeta(s))),
            _ => None,
        },
    }
}

fn floors(e: &Expr, _: &Params) -> Option<Expr> {
    let Expr::Binder { op, var, args, body } = e else { return None };
    let [lo, hi] = args.as_slice() else { return None };
    let from = integer(lo)?;
    let to = if hi.infinity_sign() == Some(1) { None } else { Some(integer(hi)?) };
    if op != "int" || to.is_some_and(|t| t <= from) {
        return None;
    }
    // n ≤ x < n+1 では ⌊x⌋ = n、端を除いて ⌈x⌉ = n+1
    let own = |v: &[Expr]| matches!(v, [Expr::Var(n)] if n == var);
    let open = body.rewrite(&|x| match x {
        Expr::Call(Func::Floor, v) if own(v) => Some(Expr::Var("n".into())),
        Expr::Call(Func::Ceil, v) if own(v) => Some(crate::diff::add(Expr::Var("n".into()), num(1.0))),
        _ => None,
    });
    // ⌊x⌋・⌈x⌉ のほかに x があれば、区間の中で一定でない
    if open.uses_var(var) || !open.uses_var("n") || body.uses_var("n") {
        return None;
    }
    Some(Expr::Binder { op: "sum".into(), var: "n".into(), args: vec![lo.clone(), to.map_or(hi.clone(), |t| num((t - 1) as f64))], body: Box::new(open) })
}

fn amplitude(e: &Expr, _: &Params) -> Option<Expr> {
    // 番号 n ≥ 1 を動く和の中の sup |c(n) sin nx|。n = 0 から始まる和の初めの項は 0 なので、直さない
    if let Expr::Binder { op, var, args, body } = e {
        if op == "sum" && args.len() == 2 && integer(&args[0]).is_some_and(|n| n >= 1) {
            let new = body.rewrite(&|x| wave_bound(x, Some(var)));
            return (new != **body).then(|| Expr::Binder { op: op.clone(), var: var.clone(), args: args.clone(), body: Box::new(new) });
        }
    }
    wave_bound(e, None)
}

/// $\sup_{x\in\mathbb R}\lvert c\sin(ax+b)\rvert$。`index` は、1 以上の番号の文字
fn wave_bound(e: &Expr, index: Option<&String>) -> Option<Expr> {
    let Expr::Binder { op, var, args, body } = e else { return None };
    if !matches!(op.as_str(), "sup" | "max") || args.len() < 2 || args[0].infinity_sign() != Some(-1) || args[1].infinity_sign() != Some(1) {
        return None;
    }
    let Expr::Call(Func::Abs, v) = &**body else { return None };
    /// 積の中の sin・cos 1 つと、残り
    fn split(e: &Expr, x: &str) -> Option<(Option<Expr>, Expr)> {
        Some(match e {
            e if !e.uses_var(x) => (None, e.clone()),
            Expr::Neg(a) => split(a, x)?,
            Expr::Call(Func::Sin | Func::Cos, v) => (Some(v.first()?.clone()), Expr::Num(1.0)),
            Expr::Bin(BinOp::Mul, a, b) => match (split(a, x)?, split(b, x)?) {
                ((Some(w), p), (None, q)) | ((None, q), (Some(w), p)) => (Some(w), mul(p, q)),
                _ => return None,
            },
            Expr::Bin(BinOp::Div, a, b) if !b.uses_var(x) => {
                let (w, p) = split(a, x)?;
                (w, div(p, (**b).clone()))
            }
            _ => return None,
        })
    }
    let (wave, size) = split(v.first()?, var)?;
    let wave = wave?;
    // 中身が x の 1 次式で、係数が 0 でない: 傾きは 1 以上の番号か、0 でない数
    let slope = crate::diff::diff(&wave, var).ok()?;
    let sure = match &slope {
        Expr::Num(v) => *v != 0.0,
        Expr::Var(v) => Some(v) == index,
        _ => false,
    };
    (sure && !slope.uses_var(var)).then(|| call(Func::Abs, size))
}

/// $\int_0^1x^{cx}dx$ の $c$
fn power_of_itself(e: &Expr) -> Option<f64> {
    let Expr::Binder { op, var, args, body } = e else { return None };
    if op != "int" || args.len() != 2 || integer(&args[0]) != Some(0) || integer(&args[1]) != Some(1) {
        return None;
    }
    let Expr::Bin(BinOp::Pow, b, n) = &**body else { return None };
    let own = |e: &Expr| matches!(e, Expr::Var(v) if v == var);
    if !own(b) {
        return None;
    }
    match &**n {
        n if own(n) => Some(1.0),
        Expr::Neg(n) if own(n) => Some(-1.0),
        Expr::Bin(BinOp::Mul, c, n) if own(n) => integer(c).map(|c| c as f64),
        _ => None,
    }
}

fn dream(e: &Expr, _: &Params) -> Option<Expr> {
    let c = power_of_itself(e)?;
    let n = || Expr::Var("n".into());
    let over = pow(n(), neg(n()));
    let body = if c == -1.0 { over } else { mul(pow(num(-c), sub(n(), num(1.0))), over) };
    Some(Expr::Binder { op: "sum".into(), var: "n".into(), args: vec![num(1.0), num(f64::INFINITY)], body: Box::new(body) })
}

pub(super) fn bessel(e: &Expr, _: &Params) -> Option<Expr> {
    // (1/π)·∫_0^π cos(nt − x sin t) dt
    let (by, whole) = match e {
        Expr::Bin(BinOp::Mul, a, b) => (&**a, &**b),
        _ => return None,
    };
    let Expr::Bin(BinOp::Div, one, pi) = by else { return None };
    if integer(one) != Some(1) || **pi != Expr::Const(Constant::Pi) {
        return None;
    }
    let Expr::Binder { op, var, args, body } = whole else { return None };
    if op != "int" || args.len() != 2 || integer(&args[0]) != Some(0) || args[1] != Expr::Const(Constant::Pi) {
        return None;
    }
    let Expr::Call(Func::Cos, v) = &**body else { return None };
    let wave = |e: &Expr| -> Option<Expr> {
        match e {
            Expr::Call(Func::Sin, v) if matches!(v.first(), Some(Expr::Var(n)) if n == var) => Some(num(1.0)),
            Expr::Bin(BinOp::Mul, a, b) if !a.uses_var(var) && matches!(&**b, Expr::Call(Func::Sin, v) if matches!(v.first(), Some(Expr::Var(n)) if n == var)) => Some((**a).clone()),
            _ => None,
        }
    };
    let times = |e: &Expr| match e {
        Expr::Var(n) if n == var => Some(1),
        Expr::Bin(BinOp::Mul, a, b) if matches!(&**b, Expr::Var(n) if n == var) => integer(a).filter(|n| *n >= 0),
        _ => None,
    };
    let (n, x) = match v.first()? {
        Expr::Bin(BinOp::Sub, a, b) => match (times(a), wave(b)) {
            (Some(n), Some(x)) => (n, x),
            // cos は偶関数
            _ => (times(b)?, wave(a)?),
        },
        e => (0, wave(e)?),
    };
    Some(Expr::Call(Func::BesselJ, vec![num(n as f64), x]))
}

/// 値どうしの等式・不等式が真か
fn truth(f: &Formula, params: &Params) -> Option<bool> {
    crate::expand::isolated(|| crate::belongs::holds(f, params)).or_else(|| crate::expand::isolated(|| crate::judge::known(f, params)).map(|k| k.0))
}

/// 直した両辺が、同じ範囲の級数で、項の式も同じか
fn same_series(f: &Formula, params: &Params) -> bool {
    let Some((l, r)) = sides(f) else { return false };
    let (Expr::Binder { op: p, var: m, args: a, body: f }, Expr::Binder { op: q, var: n, args: b, body: g }) = (l, r) else { return false };
    if p != "sum" || p != q || a != b {
        return false;
    }
    let g = g.substitute(&|v: &str| (v == n).then(|| Expr::Var(m.clone())));
    **f == g || vanish::expr_with(&sub((**f).clone(), g), params, std::slice::from_ref(m)).is_ok_and(|(t, a)| vanish::decide(&t, &a, &[], params) == Zero::Always(false))
}

pub(super) fn rewritten(ask: &Ask) -> Option<Found> {
    let f = ask.formula?;
    let used: RefCell<Vec<&str>> = RefCell::new(Vec::new());
    let open = f.rewrite_exprs(&|e| {
        Some(e.rewrite(&|x| {
            RULES.iter().find_map(|(rule, why)| {
                let new = rule(x, ask.params)?;
                let mut used = used.borrow_mut();
                if !used.contains(why) {
                    used.push(why);
                }
                Some(new)
            })
        }))
    });
    if !used.borrow().is_empty() {
        let truth = if same_series(&open, ask.params) { Some(true) } else { truth(&open, ask.params) };
        if let Some(t) = truth {
            return Some(Found { truth: t, why: used.borrow().join("。") });
        }
    }
    opened(f, ask.params)
}

/// 積分の中身の、番号つきの関数を開いて、もう一度
fn opened(f: &Formula, params: &Params) -> Option<Found> {
    let hit = std::cell::Cell::new(false);
    let open = f.rewrite_exprs(&|e| {
        Some(e.rewrite(&|x| {
            let Expr::Binder { op, var, args, body } = x else { return None };
            if op != "int" || args.len() != 2 || !any(body, &|b| matches!(b, Expr::Op { op, .. } if op == "#subcall" || op == crate::parser::INDEXED) || matches!(b, Expr::Apply { .. })) {
                return None;
            }
            let (inner, rounded) = crate::expand::expand_exactly(body, params);
            let inner = inner.ok().filter(|_| !rounded)?;
            let (t, a) = vanish::expr_with(&inner, params, std::slice::from_ref(var)).ok()?;
            // 2 乗を展開し、e^a·e^b を 1 つにまとめる
            let inner = crate::judge::closed::expr(&vanish::simple(&crate::exact::commands::expand(&vanish::simple(&t, &a)), &a))?;
            hit.set(true);
            // 項ごとの積分の和に（どの項も正確な値になったときだけ、後の比べが決まる）
            fn terms(e: &Expr, out: &mut Vec<Expr>) {
                match e {
                    Expr::Bin(BinOp::Add, a, b) => {
                        terms(a, out);
                        terms(b, out);
                    }
                    e => out.push(e.clone()),
                }
            }
            let mut parts = Vec::new();
            terms(&inner, &mut parts);
            parts.into_iter().map(|t| Expr::Binder { op: op.clone(), var: var.clone(), args: args.clone(), body: Box::new(t) }).reduce(crate::diff::add)
        }))
    });
    if !hit.get() {
        return None;
    }
    truth(&open, params).map(|t| Found { truth: t, why: "関数の定義を開いてから積分しました".into() })
}
