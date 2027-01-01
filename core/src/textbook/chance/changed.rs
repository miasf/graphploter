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
use super::tree::{number, Tree};
use super::Told;
use crate::functions::Func;
use crate::parser::{parse, BinOp, Constant, Expr};
use crate::textbook::Sheet;
use crate::views::set_of_sets::{name_of, outside};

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

/// 増える関数なら 1、減る関数なら -1、定数なら 0。`positive`: x は正の数だけを動く
fn trend(e: &Expr, x: &str, positive: bool) -> Option<i32> {
    let mut v = Vec::new();
    e.collect_vars(&mut v);
    if !v.iter().any(|n| n == x) {
        return Some(0);
    }
    let go = |e: &Expr| trend(e, x, positive);
    match e {
        Expr::Var(_) => Some(1),
        Expr::Neg(a) => go(a).map(|s| -s),
        Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => {
            let (a, b) = (go(a)?, if matches!(e, Expr::Bin(BinOp::Sub, ..)) { -go(b)? } else { go(b)? });
            (a * b >= 0).then_some((a + b).signum())
        }
        Expr::Bin(BinOp::Mul, a, b) => match (number(a), number(b)) {
            (Some(c), _) if c != 0.0 => go(b).map(|s| s * c.signum() as i32),
            (_, Some(c)) if c != 0.0 => go(a).map(|s| s * c.signum() as i32),
            _ => None,
        },
        Expr::Bin(BinOp::Div, a, b) => match (number(a), number(b)) {
            (_, Some(c)) if c != 0.0 => go(a).map(|s| s * c.signum() as i32),
            (Some(c), _) if c != 0.0 && positive && matches!(**b, Expr::Var(_)) => Some(-(c.signum() as i32)),
            _ => None,
        },
        Expr::Bin(BinOp::Pow, a, k) => match (number(a), number(k)) {
            (Some(c), _) if c > 0.0 && c != 1.0 => go(k).map(|s| s * if c > 1.0 { 1 } else { -1 }),
            (_, Some(k)) if k != 0.0 && positive && matches!(**a, Expr::Var(_)) => Some(k.signum() as i32),
            (_, Some(k)) if k > 0.0 && k % 2.0 == 1.0 => go(a),
            _ if matches!(**a, Expr::Const(Constant::E)) => go(k),
            _ => None,
        },
        Expr::Call(Func::Exp, v) => go(&v[0]),
        Expr::Call(Func::Ln | Func::Sqrt, v) if positive && matches!(v[0], Expr::Var(_)) => Some(1),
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

/// $(x^a)^{p/q}=x^{ap/q}$・$\ln e^u=u$・$e^{\ln u}=u$・$\sqrt{x^2}=x$（x は正。x の範囲が実数なら `positive` でなく、累乗はまとめない）
fn tame(e: &Expr, x: &str, positive: bool) -> Expr {
    let go = |e: &Expr| tame(e, x, positive);
    match e {
        Expr::Neg(a) => Expr::Neg(Box::new(go(a))),
        Expr::Bin(BinOp::Pow, a, k) => {
            let (a, k) = (go(a), go(k));
            if let (Expr::Const(Constant::E), Some(u)) = (&a, logarithm(&k)) {
                return u;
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
            logarithm(&a).unwrap_or_else(|| call(Func::Exp, a))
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

/// $\ln u$ なら u、$-\ln u$・$-(-\ln u)$ も
fn logarithm(e: &Expr) -> Option<Expr> {
    match e {
        Expr::Call(Func::Ln, v) => Some(v[0].clone()),
        Expr::Neg(a) => match &**a {
            Expr::Neg(b) => logarithm(b),
            a => logarithm(a).map(|u| bin(BinOp::Div, num(1.0), u)),
        },
        _ => None,
    }
}

fn value(e: &Expr, at: &BTreeMap<String, f64>) -> Option<f64> {
    let v = match e {
        Expr::Num(v) => *v,
        Expr::Const(Constant::Pi) => std::f64::consts::PI,
        Expr::Const(Constant::E) => std::f64::consts::E,
        Expr::Var(n) => *at.get(n)?,
        Expr::Neg(a) => -value(a, at)?,
        Expr::Bin(op, a, b) => {
            let (a, b) = (value(a, at)?, value(b, at)?);
            match op {
                BinOp::Add => a + b,
                BinOp::Sub => a - b,
                BinOp::Mul => a * b,
                BinOp::Div => a / b,
                BinOp::Pow => a.powf(b),
            }
        }
        Expr::Call(f, v) => {
            let a = value(v.first()?, at)?;
            match f {
                Func::Exp => a.exp(),
                Func::Ln => a.ln(),
                Func::Sqrt => a.sqrt(),
                Func::Abs => a.abs(),
                Func::Sin => a.sin(),
                Func::Cos => a.cos(),
                _ => return None,
            }
        }
        _ => return None,
    };
    v.is_finite().then_some(v)
}

/// 右辺に書いた範囲 `y/2 (0<y<1)` は読まない
pub(super) fn read(t: &str, sheet: &Sheet) -> Told {
    if !sheet.lines.iter().any(|l| l.contains('∼')) || !["f_(", "F_(", "@prob("].iter().any(|h| t.trim_start().starts_with(h)) {
        return None;
    }
    let signs = outside(t, |c| "=<>≤≥≠,;⇒⇔∧∨".contains(c));
    let [(at, '=')] = signs.as_slice() else { return None };
    let (kind, y, letter) = head(&t[..*at])?;
    let plain = |n: &str| n.len() == 1 && n.starts_with(|c: char| c.is_ascii_lowercase()) && n != "e" && n != "i";
    (plain(&letter) && !sheet.params.contains_key(&letter)).then_some(())?;
    let claim = parse(t[at + 1..].trim()).ok()?;
    // Y=g(X) と、X の分布
    let lines: Vec<&str> = sheet.lines.iter().map(|l| l.trim()).filter(|l| *l != t.trim()).collect();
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
    let (positive, density, below, mirrored, ends): (bool, Expr, Option<Expr>, bool, (f64, f64)) = match *name {
        "U" => {
            let (a, b) = (number(&args[0])?, number(&args[1])?);
            (a < b).then_some(())?;
            (a >= 0.0, bin(BinOp::Div, num(1.0), num(b - a)), Some(bin(BinOp::Div, bin(BinOp::Sub, var(), num(a)), num(b - a))), a == -b, (a, b))
        }
        "Exp" => {
            let l = args[0].clone();
            let tail = call(Func::Exp, Expr::Neg(Box::new(mul(l.clone(), var()))));
            (true, mul(l, tail.clone()), Some(bin(BinOp::Sub, num(1.0), tail)), false, (0.0, 6.0))
        }
        "N" => {
            // 標準偏差で割らない形で: 分散 v
            let v = args[1].clone();
            let m = number(&args[0]);
            let gap = if m == Some(0.0) { var() } else { bin(BinOp::Sub, var(), args[0].clone()) };
            let top = Expr::Neg(Box::new(bin(BinOp::Div, bin(BinOp::Pow, gap, num(2.0)), mul(num(2.0), v.clone()))));
            let root = call(Func::Sqrt, mul(mul(num(2.0), Expr::Const(Constant::Pi)), v));
            (false, bin(BinOp::Div, call(Func::Exp, top), root), None, m == Some(0.0), (-3.0, 3.0))
        }
        _ => return None,
    };
    let rename = |e: &Expr| e.substitute(&|n| (n == x).then(var));
    let g = rename(&body);
    let fold = mirrored && !positive && even(&g, "x");
    let positive = positive || fold;
    let way = trend(&if fold { g.rewrite(&|e| matches!(e, Expr::Call(Func::Abs, _)).then(var)) } else { g.clone() }, "x", positive).filter(|s| *s != 0)?;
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
    // 母数は正の数（平均は実数）。値の決まった文字は、ほかの道で
    let params: Vec<String> = {
        let mut v = Vec::new();
        args.iter().for_each(|a| a.collect_vars(&mut v));
        v
    };
    if free.iter().any(|n| !params.contains(n) || sheet.params.contains_key(n) || !defines(n).is_empty()) {
        return None;
    }
    let tell = |kind: String| Some((kind, vec![x.clone(), y.clone()]));
    let what = if kind == Kind::Density { format!("{} の密度", crate::expand::screen_name(&y)) } else { format!("{} の分布関数", crate::expand::screen_name(&y)) };
    // 数を入れて比べる
    let (lo, hi) = if fold { (0.0, ends.1) } else { ends };
    for l in [1.0, 2.0, 0.5] {
        for s in [0.25, 0.5, 0.75, 0.125, 0.9] {
            let mut at: BTreeMap<String, f64> = free.iter().map(|n| (n.clone(), l)).collect_tree();
            at.insert("x".into(), lo + s * (hi - lo));
            let (Some(a), Some(b)) = (value(&left, &at), value(&right, &at)) else { continue };
            if (a - b).abs() <= 1e-6 * (1.0 + a.abs() + b.abs()) {
                continue;
            }
            let v = value(&g, &at)?;
            at.insert(letter.clone(), v);
            let d = if kind == Kind::Density { value(&slope(&g, "x")?, &at)?.abs() } else { 1.0 };
            let more: String = free.iter().map(|n| format!("{} = {}、", crate::expand::screen_name(n), shown(l))).collect();
            return tell(format!("成り立たない（偽）。反例: {more}{letter} = {} のとき、{what}は {}・右辺は {}", shown(v), shown(b / d), shown(a / d)));
        }
    }
    // 文字のまま同じか
    let tree = Tree::default();
    let mut page = Page::new(&tree);
    page.fixed.insert("x".into(), if positive { Range::Positive } else { Range::Real });
    for n in &free {
        page.fixed.insert(n.clone(), if *name == "N" && params.first() == Some(n) && number(&args[0]).is_none() { Range::Real } else { Range::Positive });
    }
    let (a, b) = (page.value(&tame(&left, "x", positive))?, page.value(&tame(&right, "x", positive))?);
    (page.same(&a, &b) == Some(true)).then_some(())?;
    let whom = if free.is_empty() { String::new() } else { format!("。母数の、どの {} でも", free.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("、")) };
    tell(format!("成り立つ（真）{whom}（{} の値の範囲で、{letter} = {} と置いて、確率の密度・累積を比べました）", crate::expand::screen_name(&y), crate::generic::body::written(&x)))
}
