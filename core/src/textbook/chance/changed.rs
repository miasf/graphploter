//! 式で決めた確率変数の密度・分布関数: $X\sim U(0,1),\ Y=X^2$ の下の $f_Y(y)=\frac1{2\sqrt y}$・$F_Y(y)=\sqrt y$。
//!
//! $y=g(x)$ と置くと、単調な $g$ では $f_Y(g(x))\,\lvert g'(x)\rvert=f_X(x)$ が、$X$ の値の範囲のどの $x$ でも成り立つ（逆関数は求めない）。
//! 左右対称な分布と偶関数 $g$（$X\sim N(0,1)$ の $X^2$）では、$x>0$ で右辺が $2f_X(x)$ になる。
//!
//! 両辺を $x$ の式のまま比べて同じなら真、数を入れて違えば偽。どちらでもなければ答えない（今までの道へ）

use fieldnum::trees::CollectTree as _;
use std::collections::BTreeMap;

use super::expected::Page;
use super::finite::{shown, Range};
use super::poly::{self, Frac, Poly};
use super::tree::{number, Tree};
use super::Told;
use crate::exact::num::Rat;
use crate::functions::Func;
use crate::parser::{parse, BinOp, Constant, Expr};
use crate::textbook::Sheet;
use crate::views::set_of_sets::{name_of, outside, split};

fn num(v: f64) -> Expr {
    Expr::Num(v)
}

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

fn mul(a: Expr, b: Expr) -> Expr {
    match (number(&a), number(&b)) {
        (Some(v), _) if v == 1.0 => b,
        (_, Some(v)) if v == 1.0 => a,
        _ => bin(BinOp::Mul, a, b),
    }
}

fn call(f: Func, a: Expr) -> Expr {
    Expr::Call(f, vec![a])
}

/// 何を比べるか
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Density,
    Below,
}

/// `f_(Y)(y)`・`F_(Y)(y)`・`@prob(@cases(1,Y<=y;0))` だけの辺なら、種類・確率変数・値の文字
fn head(t: &str) -> Option<(Kind, String, String)> {
    let t = t.trim();
    for (h, kind) in [("f_(", Kind::Density), ("F_(", Kind::Below)] {
        if let Some(rest) = t.strip_prefix(h) {
            let (x, rest) = rest.split_once(')')?;
            let v = rest.trim().strip_prefix('(')?.strip_suffix(')')?;
            return Some((kind, name_of(x)?, v.trim().to_string()));
        }
    }
    let inner = t.strip_prefix("@prob(@cases(1,")?.strip_suffix(";0))")?;
    let (x, v) = inner.split_once("<=").or_else(|| inner.split_once('≤')).or_else(|| inner.split_once('<'))?;
    Some((Kind::Below, name_of(x)?, v.trim().to_string()))
}

/// いつも正なら 1、いつも負なら -1。`plus`: 正の数の文字
fn sign(e: &Expr, plus: &[String]) -> Option<i32> {
    match e {
        Expr::Num(v) if *v != 0.0 => Some(v.signum() as i32),
        Expr::Const(Constant::Pi | Constant::E) => Some(1),
        Expr::Var(n) => plus.contains(n).then_some(1),
        Expr::Neg(a) => sign(a, plus).map(|s| -s),
        Expr::Bin(BinOp::Mul | BinOp::Div, a, b) => Some(sign(a, plus)? * sign(b, plus)?),
        Expr::Bin(BinOp::Pow, a, _) => sign(a, plus).filter(|s| *s > 0),
        Expr::Call(Func::Sqrt, v) => sign(&v[0], plus).filter(|s| *s > 0),
        _ => None,
    }
}

/// 増える関数なら 1、減る関数なら -1、定数なら 0。`positive`: x は正の数だけを動く
fn trend(e: &Expr, x: &str, positive: bool, plus: &[String]) -> Option<i32> {
    let mut v = Vec::new();
    e.collect_vars(&mut v);
    if !v.iter().any(|n| n == x) {
        return Some(0);
    }
    let go = |e: &Expr| trend(e, x, positive, plus);
    match e {
        Expr::Var(_) => Some(1),
        Expr::Neg(a) => go(a).map(|s| -s),
        Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => {
            let (a, b) = (go(a)?, if matches!(e, Expr::Bin(BinOp::Sub, ..)) { -go(b)? } else { go(b)? });
            (a * b >= 0).then_some((a + b).signum())
        }
        Expr::Bin(BinOp::Mul, a, b) => match (sign(a, plus), sign(b, plus)) {
            (Some(c), _) => go(b).map(|s| s * c),
            (_, Some(c)) => go(a).map(|s| s * c),
            _ => None,
        },
        Expr::Bin(BinOp::Div, a, b) => match (sign(a, plus), sign(b, plus)) {
            (_, Some(c)) => go(a).map(|s| s * c),
            (Some(c), _) if positive && matches!(**b, Expr::Var(_)) => Some(-c),
            _ => None,
        },
        Expr::Bin(BinOp::Pow, a, k) => match (number(a), number(k)) {
            (Some(c), _) if c > 0.0 && c != 1.0 => go(k).map(|s| s * if c > 1.0 { 1 } else { -1 }),
            (_, Some(k)) if k != 0.0 && positive && matches!(**a, Expr::Var(_)) => Some(k.signum() as i32),
            (_, Some(k)) if k > 0.0 && k % 2.0 == 1.0 => go(a),
            _ if matches!(**a, Expr::Const(Constant::E)) => go(k),
            _ => None,
        },
        // 中の値の範囲は、数を入れて確かめる
        Expr::Call(Func::Exp | Func::Ln | Func::Sqrt, v) => go(&v[0]),
        _ => None,
    }
}

/// x を偶数乗・絶対値の中だけで使うか（$g(-x)=g(x)$）で、x > 0 では単調か
fn even(e: &Expr, x: &str) -> bool {
    match e {
        Expr::Var(n) => n != x,
        Expr::Num(_) | Expr::Const(_) => true,
        Expr::Neg(a) => even(a, x),
        Expr::Bin(BinOp::Pow, a, k) if matches!(&**a, Expr::Var(n) if n == x) => number(k).is_some_and(|k| k % 2.0 == 0.0),
        Expr::Bin(_, a, b) => even(a, x) && even(b, x),
        Expr::Call(Func::Abs, v) if matches!(&v[0], Expr::Var(n) if n == x) => true,
        Expr::Call(_, v) => v.iter().all(|a| even(a, x)),
        _ => false,
    }
}

/// x についての導関数（上の [`trend`] が読む形だけ）
fn slope(e: &Expr, x: &str) -> Option<Expr> {
    let mut v = Vec::new();
    e.collect_vars(&mut v);
    if !v.iter().any(|n| n == x) {
        return Some(num(0.0));
    }
    Some(match e {
        Expr::Var(_) => num(1.0),
        Expr::Neg(a) => Expr::Neg(Box::new(slope(a, x)?)),
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => bin(*op, slope(a, x)?, slope(b, x)?),
        Expr::Bin(BinOp::Mul, a, b) => bin(BinOp::Add, mul(slope(a, x)?, (**b).clone()), mul((**a).clone(), slope(b, x)?)),
        Expr::Bin(BinOp::Div, a, b) => bin(BinOp::Div, bin(BinOp::Sub, mul(slope(a, x)?, (**b).clone()), mul((**a).clone(), slope(b, x)?)), bin(BinOp::Pow, (**b).clone(), num(2.0))),
        Expr::Bin(BinOp::Pow, a, k) => match number(k) {
            Some(n) => mul(mul(num(n), bin(BinOp::Pow, (**a).clone(), num(n - 1.0))), slope(a, x)?),
            None if matches!(**a, Expr::Const(Constant::E)) => mul(e.clone(), slope(k, x)?),
            None => mul(mul(e.clone(), call(Func::Ln, (**a).clone())), slope(k, x)?),
        },
        Expr::Call(Func::Exp, v) => mul(e.clone(), slope(&v[0], x)?),
        Expr::Call(Func::Ln, v) => bin(BinOp::Div, slope(&v[0], x)?, v[0].clone()),
        Expr::Call(Func::Sqrt, v) => bin(BinOp::Div, slope(&v[0], x)?, mul(num(2.0), e.clone())),
        _ => return None,
    })
}

/// 分数 p/q の形の指数（小数の文字は読まない）
fn exponent(e: &Expr) -> Option<(f64, f64)> {
    match e {
        Expr::Neg(a) => exponent(a).map(|(p, q)| (-p, q)),
        Expr::Bin(BinOp::Div, a, b) => Some((number(a)?, number(b).filter(|b| *b > 0.0)?)),
        _ => number(e).map(|v| (v, 1.0)),
    }
    .filter(|(p, q)| p.fract() == 0.0 && q.fract() == 0.0)
}

/// 多項式の式
fn written(p: &Poly) -> Option<Expr> {
    let whole = |n: &crate::exact::num::Int| i64::try_from(n.clone()).ok().filter(|n| n.abs() < 1 << 50).map(|n| num(n as f64));
    let mut out: Option<Expr> = None;
    for (key, c) in &p.0 {
        let mut t = bin(BinOp::Div, whole(c.numerator())?, whole(&c.denominator().clone().into())?);
        for (n, e) in key {
            t = mul(t, bin(BinOp::Pow, Expr::Var(n.clone()), num(f64::from(*e))));
        }
        out = Some(out.map_or_else(|| t.clone(), |o| bin(BinOp::Add, o, t.clone())));
    }
    Some(out.unwrap_or_else(|| num(0.0)))
}

/// $\frac{(\sigma x)^2}{2\sigma^2}=\frac{x^2}2$: 四則だけの指数は、約した形にそろえる
fn even_exponent(k: &Expr) -> Expr {
    let short = || {
        let f = super::transforms::reduced(&poly::read(k, &|n| Some(Frac::of(Poly::var(n))))?)?;
        Some(bin(BinOp::Div, written(&f.0)?, written(&f.1)?))
    };
    short().unwrap_or_else(|| k.clone())
}

/// $(x^a)^{p/q}=x^{ap/q}$・$\ln e^u=u$・$e^{\ln u}=u$・$\sqrt{x^2}=x$（x は正。x の範囲が実数なら `positive` でなく、累乗はまとめない）
fn tame(e: &Expr, x: &str, positive: bool) -> Expr {
    let go = |e: &Expr| tame(e, x, positive);
    match e {
        Expr::Neg(a) => Expr::Neg(Box::new(go(a))),
        Expr::Bin(BinOp::Pow, a, k) => {
            let (a, k) = (go(a), go(k));
            if let Expr::Const(Constant::E) = &a {
                return logarithm(&k).unwrap_or_else(|| call(Func::Exp, even_exponent(&k)));
            }
            if let (true, Expr::Bin(BinOp::Pow, b, j), Some((p, q))) = (positive, &a, exponent(&k)) {
                if let (Expr::Var(n), Some(j)) = (&**b, number(j)) {
                    if n == x && (j * p / q).fract() == 0.0 {
                        return bin(BinOp::Pow, (**b).clone(), num(j * p / q));
                    }
                }
            }
            bin(BinOp::Pow, a, k)
        }
        // 分母の e^u は、分子の e^{-u} に
        Expr::Bin(BinOp::Div, a, b) => {
            let (mut up, mut down) = (go(a), None);
            for f in factors(&go(b)) {
                match &f {
                    Expr::Bin(BinOp::Pow, e, k) if matches!(**e, Expr::Const(Constant::E)) => up = mul(up, call(Func::Exp, Expr::Neg(k.clone()))),
                    Expr::Call(Func::Exp, v) => up = mul(up, call(Func::Exp, Expr::Neg(Box::new(v[0].clone())))),
                    _ => down = Some(down.map_or_else(|| f.clone(), |d| mul(d, f.clone()))),
                }
            }
            match down {
                Some(d) => bin(BinOp::Div, up, d),
                None => up,
            }
        }
        Expr::Bin(op, a, b) => bin(*op, go(a), go(b)),
        Expr::Call(Func::Ln, v) => match go(&v[0]) {
            Expr::Bin(BinOp::Pow, b, k) if matches!(*b, Expr::Const(Constant::E)) => *k,
            Expr::Call(Func::Exp, v) => v[0].clone(),
            a => call(Func::Ln, a),
        },
        Expr::Call(Func::Exp, v) => {
            let a = go(&v[0]);
            logarithm(&a).unwrap_or_else(|| call(Func::Exp, even_exponent(&a)))
        }
        Expr::Call(Func::Sqrt, v) => match go(&v[0]) {
            Expr::Bin(BinOp::Pow, b, k) if positive && matches!(&*b, Expr::Var(n) if n == x) && number(&k).is_some_and(|k| k % 2.0 == 0.0) => bin(BinOp::Pow, *b, num(number(&k).unwrap_or(0.0) / 2.0)),
            a => call(Func::Sqrt, a),
        },
        Expr::Call(f, v) => Expr::Call(*f, v.iter().map(go).collect()),
        e => e.clone(),
    }
}

/// 積の因子
fn factors(e: &Expr) -> Vec<Expr> {
    match e {
        Expr::Bin(BinOp::Mul, a, b) => factors(a).into_iter().chain(factors(b)).collect(),
        e => vec![e.clone()],
    }
}

/// $c\ln u$ の c と u
fn multiple(e: &Expr) -> Option<(Expr, Expr)> {
    match e {
        Expr::Call(Func::Ln, v) => Some((num(1.0), v[0].clone())),
        Expr::Neg(a) => multiple(a).map(|(c, u)| (Expr::Neg(Box::new(c)), u)),
        Expr::Bin(BinOp::Mul, a, b) => match (multiple(a), multiple(b)) {
            (Some((c, u)), None) => Some((bin(BinOp::Mul, c, (**b).clone()), u)),
            (None, Some((c, u))) => Some((bin(BinOp::Mul, (**a).clone(), c), u)),
            _ => None,
        },
        Expr::Bin(BinOp::Div, a, b) => multiple(a).map(|(c, u)| (bin(BinOp::Div, c, (**b).clone()), u)),
        _ => None,
    }
}

/// $k\ln u$（k は小さい整数。$-\lambda\cdot(-\frac1\lambda\ln u)$ も）なら $u^k$
fn logarithm(e: &Expr) -> Option<Expr> {
    let (c, u) = multiple(e)?;
    let c = poly::read(&c, &|n| Some(Frac::of(Poly::var(n))))?;
    let k = (-3..=3).find(|k| *k != 0 && c.same(&Frac::of(Poly::num(Rat::from(*k)))) == Some(true))?;
    Some(match k {
        1 => u,
        -1 => bin(BinOp::Div, num(1.0), u),
        k => bin(BinOp::Pow, u, num(f64::from(k))),
    })
}

/// 値。端の値 ±∞ もそのまま（決まらなければ NaN）
fn raw(e: &Expr, at: &BTreeMap<String, f64>) -> f64 {
    let go = |e: &Expr| raw(e, at);
    match e {
        Expr::Num(v) => *v,
        Expr::Const(Constant::Pi) => std::f64::consts::PI,
        Expr::Const(Constant::E) => std::f64::consts::E,
        Expr::Var(n) => at.get(n).copied().unwrap_or(f64::NAN),
        Expr::Neg(a) => -go(a),
        Expr::Bin(op, a, b) => {
            let (a, b) = (go(a), go(b));
            match op {
                BinOp::Add => a + b,
                BinOp::Sub => a - b,
                BinOp::Mul => a * b,
                BinOp::Div => a / b,
                BinOp::Pow => a.powf(b),
            }
        }
        Expr::Call(f, v) => {
            let a = v.first().map_or(f64::NAN, go);
            match f {
                Func::Exp => a.exp(),
                Func::Ln => a.ln(),
                Func::Sqrt => a.sqrt(),
                Func::Abs => a.abs(),
                Func::Sin => a.sin(),
                Func::Cos => a.cos(),
                _ => f64::NAN,
            }
        }
        _ => f64::NAN,
    }
}

fn value(e: &Expr, at: &BTreeMap<String, f64>) -> Option<f64> {
    Some(raw(e, at)).filter(|v| v.is_finite())
}

/// 右辺の後ろに書いた範囲 `@cases(f,0<y<1)`・`@cases(f,y>0;0)` を外した式と、範囲の両端
fn ranged(t: &str, letter: &str) -> Option<(String, Option<(Expr, Expr)>)> {
    let t = t.trim();
    let Some(inner) = t.strip_prefix("@cases(").and_then(|r| r.strip_suffix(')')) else { return Some((t.to_string(), None)) };
    let inner = match split(inner, |c| c == ';').as_slice() {
        [a] => a.to_string(),
        [a, z] if z.trim().trim_end_matches(',').trim() == "0" => a.to_string(),
        _ => return None,
    };
    let [f, cond] = split(&inner, |c| c == ',')[..] else { return None };
    let cond = crate::views::set_of_sets::bare(cond).replace("<=", "<").replace(">=", ">").replace('≤', "<").replace('≥', ">");
    let down = cond.contains('>');
    (!(down && cond.contains('<'))).then_some(())?;
    let mut sides: Vec<&str> = cond.split(['<', '>']).map(str::trim).collect();
    if down {
        sides.reverse();
    }
    let end = |t: &str| if t == "∞" { Some(num(f64::INFINITY)) } else { parse(t).ok() };
    let range = match sides.as_slice() {
        [lo, v, hi] if *v == letter => (end(lo)?, end(hi)?),
        [lo, v] if *v == letter => (end(lo)?, num(f64::INFINITY)),
        [v, hi] if *v == letter => (num(f64::NEG_INFINITY), end(hi)?),
        _ => return None,
    };
    Some((f.trim().to_string(), Some(range)))
}

pub(super) fn read(t: &str, sheet: &Sheet) -> Told {
    if !sheet.lines.iter().any(|l| l.contains('∼')) || !["f_(", "F_(", "@prob("].iter().any(|h| t.trim_start().starts_with(h)) {
        return None;
    }
    let signs = outside(t, |c| "=<>≤≥≠,;⇒⇔∧∨".contains(c));
    let [(at, '=')] = signs.as_slice() else { return None };
    let (kind, y, letter) = head(&t[..*at])?;
    let plain = |n: &str| n.len() == 1 && n.starts_with(|c: char| c.is_ascii_lowercase()) && n != "e" && n != "i";
    (plain(&letter) && !sheet.params.contains_key(&letter)).then_some(())?;
    let (claim, range) = ranged(&t[at + 1..], &letter)?;
    let claim = parse(&claim).ok()?;
    // Y=g(X) と、X の分布
    // X∼U(0,1), Y=X² と 1 行に並べてもよい
    let lines: Vec<&str> = sheet.lines.iter().map(|l| l.trim()).filter(|l| *l != t.trim()).flat_map(|l| if l.contains('∼') { split(l, |c| c == ',') } else { vec![l] }).map(str::trim).collect();
    let defines = |n: &str| lines.iter().filter_map(|l| l.split_once('=')).filter(|(h, _)| name_of(h).as_deref() == Some(n)).map(|x| x.1.to_string()).collect::<Vec<_>>();
    let bodies = defines(&y);
    let [body] = bodies.as_slice() else { return None };
    let body = parse(body).ok()?;
    let laws: Vec<(String, (&'static str, Vec<String>))> = lines.iter().filter_map(|l| l.split_once('∼')).filter_map(|(h, r)| Some((name_of(h)?, crate::views::random_law(r)?))).collect();
    let mut used = Vec::new();
    body.collect_vars(&mut used);
    let inside: Vec<&String> = used.iter().filter(|n| super::tree::random(n)).collect();
    let [x] = inside.as_slice() else { return None };
    let x = (*x).clone();
    // 同じ確率変数の分布を 2 回決めた一覧・条件の付いた一覧は読まない
    let own: Vec<_> = laws.iter().filter(|l| l.0 == x).collect();
    let [(_, (name, args))] = own.as_slice() else { return None };
    if laws.iter().any(|l| l.0 == y) || !defines(&x).is_empty() {
        return None;
    }
    let args: Vec<Expr> = args.iter().map(|a| parse(a).ok()).collect::<Option<_>>()?;
    // x の範囲・密度・分布関数・左右対称か
    let var = || Expr::Var("x".into());
    let infinite = || num(f64::INFINITY);
    // 終わりの 2 つは、値の範囲の両端と、数を入れて比べる範囲
    let (positive, density, below, mirrored, whole, tried): (bool, Expr, Option<Expr>, bool, (Expr, Expr), (f64, f64)) = match *name {
        "U" => {
            let (a, b) = (&args[0], &args[1]);
            // 端は数か 1 文字
            (args.iter().all(|e| number(e).is_some() || matches!(e, Expr::Var(_)))).then_some(())?;
            if let (Some(a), Some(b)) = (number(a), number(b)) {
                (a < b).then_some(())?;
            }
            let length = bin(BinOp::Sub, b.clone(), a.clone());
            let mirrored = number(a).is_some() && number(a) == number(b).map(|b| -b);
            (number(a).is_some_and(|a| a >= 0.0), bin(BinOp::Div, num(1.0), length.clone()), Some(bin(BinOp::Div, bin(BinOp::Sub, var(), a.clone()), length)), mirrored, (a.clone(), b.clone()), (0.0, 1.0))
        }
        "Exp" => {
            let l = args[0].clone();
            let tail = call(Func::Exp, Expr::Neg(Box::new(mul(l.clone(), var()))));
            (true, mul(l, tail.clone()), Some(bin(BinOp::Sub, num(1.0), tail)), false, (num(0.0), infinite()), (0.0, 6.0))
        }
        "N" => {
            // 標準偏差で割らない形で: 分散 v
            let v = args[1].clone();
            let m = number(&args[0]);
            let gap = if m == Some(0.0) { var() } else { bin(BinOp::Sub, var(), args[0].clone()) };
            let top = Expr::Neg(Box::new(bin(BinOp::Div, bin(BinOp::Pow, gap, num(2.0)), mul(num(2.0), v.clone()))));
            let root = call(Func::Sqrt, mul(mul(num(2.0), Expr::Const(Constant::Pi)), v));
            (false, bin(BinOp::Div, call(Func::Exp, top), root), None, m == Some(0.0), (Expr::Neg(Box::new(infinite())), infinite()), (-3.0, 3.0))
        }
        _ => return None,
    };
    let rename = |e: &Expr| e.substitute(&|n| (n == x).then(var));
    let g = rename(&body);
    let fold = mirrored && !positive && even(&g, "x");
    let positive = positive || fold;
    // 母数は正の数（平均と、一様分布の端は実数）。式に書いたほかの文字 λ・σ・a も正の数と読む
    let params: Vec<String> = {
        let mut v = Vec::new();
        args.iter().for_each(|a| a.collect_vars(&mut v));
        v
    };
    let more: Vec<String> = used.iter().filter(|n| **n != x && !params.contains(n) && *n != "e").cloned().collect();
    let conditioned = |n: &String| lines.iter().any(|l| !l.contains('∼') && l.split_once('=').is_none_or(|(h, _)| name_of(h).as_deref() != Some(&y)) && crate::generic::Scan::new(l).is_some_and(|s| s.names().contains(n)));
    if more.iter().any(|n| !super::claims::letter(n) || *n == letter || n == "x" || conditioned(n)) {
        return None;
    }
    let real = |n: &String| *name == "U" && number(&args[0]).is_none() || *name == "N" && matches!(&args[0], Expr::Var(m) if m == n);
    let plus: Vec<String> = params.iter().filter(|n| !real(n)).chain(&more).cloned().collect();
    let way = trend(&if fold { g.rewrite(&|e| matches!(e, Expr::Call(Func::Abs, _)).then(var)) } else { g.clone() }, "x", positive, &plus).filter(|s| *s != 0)?;
    let g = if fold { g.rewrite(&|e| matches!(e, Expr::Call(Func::Abs, v) if matches!(v[0], Expr::Var(_))).then(var)) } else { g };
    // 左辺（y=g(x) を入れた主張）と、正しい値
    let put = claim.substitute(&|n| (n == letter).then(|| g.clone()));
    let (left, right) = match kind {
        Kind::Density => {
            let d = slope(&g, "x")?;
            let d = if way > 0 { d } else { Expr::Neg(Box::new(d)) };
            (mul(put, d), if fold { mul(num(2.0), density) } else { density })
        }
        Kind::Below => {
            let f = below.filter(|_| !fold)?;
            (put, if way > 0 { f } else { bin(BinOp::Sub, num(1.0), f) })
        }
    };
    let mut free = Vec::new();
    left.collect_vars(&mut free);
    right.collect_vars(&mut free);
    free.sort();
    free.dedup();
    free.retain(|n| n != "x" && n != "e");
    // 値の決まった文字は、ほかの道で
    if free.iter().chain(&more).any(|n| !params.contains(n) && !more.contains(n) || sheet.params.contains_key(n) || !defines(n).is_empty()) {
        return None;
    }
    let tell = |kind: String| Some((kind, vec![x.clone(), y.clone()]));
    let what = if kind == Kind::Density { format!("{} の密度", crate::expand::screen_name(&y)) } else { format!("{} の分布関数", crate::expand::screen_name(&y)) };
    // 数を入れて比べる
    let order: Vec<&String> = params.iter().chain(&more).collect();
    for l in [1.0, 2.0, 0.5] {
        // 文字ごとに違う値（一様分布の端は a < b）
        let mut at: BTreeMap<String, f64> = order.iter().enumerate().map(|(k, n)| ((*n).clone(), l * (1.0 + k as f64 / 2.0))).collect_tree();
        let (lo, hi) = if *name == "U" { (raw(&whole.0, &at), raw(&whole.1, &at)) } else { tried };
        let lo = if fold { 0.0 } else { lo };
        // 書いた範囲が、Y の値の範囲と同じか
        if let Some((from, to)) = &range {
            let from_end = if fold { num(0.0) } else { whole.0.clone() };
            let ends: Vec<f64> = [&from_end, &whole.1].into_iter().map(|e| {
                let mut at = at.clone();
                at.insert("x".into(), raw(e, &at));
                raw(&g, &at)
            }).collect();
            let (a, b) = (ends[0].min(ends[1]), ends[0].max(ends[1]));
            let near = |p: f64, q: f64| p == q || (p - q).abs() <= 1e-9 * (1.0 + p.abs());
            let (from, to) = (raw(from, &at), raw(to, &at));
            // 値の範囲の外まで式が 0 でなければ、その点が反例。狭い範囲だけを書いた行は読まない
            let beyond = if to > b && !near(b, to) { Some((b, to.min(b + 2.0))) } else if from < a && !near(a, from) { Some((from.max(a - 2.0), a)) } else { None };
            if let Some((p, q)) = beyond.filter(|_| kind == Kind::Density) {
                let v = (p + q) / 2.0;
                at.insert(letter.clone(), v);
                let wrong = value(&claim, &at).filter(|w| w.abs() > 1e-6)?;
                return tell(format!("成り立たない（偽）。反例: {letter} = {} のとき、{what}は 0・右辺は {}", shown(v), shown(wrong)));
            }
            (near(a, from) && near(b, to)).then_some(())?;
        }
        for s in [0.25, 0.5, 0.75, 0.125, 0.9] {
            at.insert("x".into(), lo + s * (hi - lo));
            // 値の範囲の途中で決まらない関数 ln X（X は正規分布）は読まない
            value(&g, &at)?;
            let (Some(a), Some(b)) = (value(&left, &at), value(&right, &at)) else { continue };
            if (a - b).abs() <= 1e-6 * (1.0 + a.abs() + b.abs()) {
                continue;
            }
            let v = value(&g, &at)?;
            let d = if kind == Kind::Density { value(&slope(&g, "x")?, &at)?.abs() } else { 1.0 };
            let with: String = order.iter().map(|n| format!("{} = {}、", crate::expand::screen_name(n), shown(at[*n]))).collect();
            return tell(format!("成り立たない（偽）。反例: {with}{letter} = {} のとき、{what}は {}・右辺は {}", shown(v), shown(b / d), shown(a / d)));
        }
    }
    // 文字のまま同じか
    let tree = Tree::default();
    let mut page = Page::new(&tree);
    page.fixed.insert("x".into(), if positive { Range::Positive } else { Range::Real });
    for n in &free {
        page.fixed.insert(n.clone(), if real(n) { Range::Real } else { Range::Positive });
    }
    let (a, b) = (page.value(&tame(&left, "x", positive))?, page.value(&tame(&right, "x", positive))?);
    (page.same(&a, &b) == Some(true)).then_some(())?;
    let whom = if order.is_empty() { String::new() } else { format!("。母数・文字の範囲の、どの {} でも", order.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("、")) };
    tell(format!("成り立つ（真）{whom}（{} の値の範囲で、{letter} = {} と置いて、確率の密度・累積を比べました{}）", crate::expand::screen_name(&y), crate::expand::screen_name(&x), if more.is_empty() { String::new() } else { format!("。{} は正の数と読みました", more.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("、")) }))
}
