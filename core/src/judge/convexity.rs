//! 凸関数から出る不等式を、関数の名前が無くても、式の形から。
//!
//! | 文 | 示し方 |
//! |---|---|
//! | $\left(\frac{a+b}2\right)^p\le\frac{a^p+b^p}2$・$\ln\left(\sum w_ix_i\right)\ge\sum w_i\ln x_i$・$x\ln x+y\ln y\ge(x+y)\ln\frac{x+y}2$ | [`averages`]: 片側が $g(\sum w_ix_i)$ で、もう片側が $\sum w_ig(x_i)$（イェンセン）。$g$ は $X^p$・$e^X$・$\ln X$・$X\ln X$ |
//! | $(a+b)^p\le a^p+b^p\ (0<p\le1)$ | [`sums`]: 正の数の和のべき |
//! | $x^2+y^2=1\Rightarrow x^3+y^3\ge\frac1{\sqrt2}$ | [`means`]: べき平均。$\sum x_i^r=C$ なら $\sum x_i^s\ge n\left(\frac Cn\right)^{s/r}$（$s\ge r$） |

use super::canon::Canon;
use super::monotone::chain;
use super::weighted::{fraction, poly_expr, Page};
use crate::diff::{add, div, mul, sub};
use crate::eval::Params;
use crate::exact::mpoly::MPoly;
use crate::exact::num::Rat;
use crate::functions::Func;
use crate::parser::{BinOp, Chain, Constant, Expr, Formula, Rel, SetE};

pub(super) const WHY: &str = "べき・指数・対数の凹凸から、イェンセンの不等式（べき平均の不等式）で確かめました";

fn num(v: f64) -> Expr {
    Expr::Num(v)
}

fn pow(a: Expr, b: Expr) -> Expr {
    Expr::Bin(BinOp::Pow, Box::new(a), Box::new(b))
}

fn ln(a: Expr) -> Expr {
    Expr::Call(Func::Ln, vec![a])
}

/// 凹凸の分かっている関数
enum Shape {
    Power(Expr),
    Exponential,
    Log,
    Entropy,
}

impl Shape {
    fn at(&self, x: Expr) -> Expr {
        match self {
            Shape::Power(p) => pow(x, p.clone()),
            Shape::Exponential => Expr::Call(Func::Exp, vec![x]),
            Shape::Log => ln(x),
            Shape::Entropy => mul(x.clone(), ln(x)),
        }
    }

    /// 下に凸（`Some(true)`）・上に凸（`Some(false)`）
    fn convex(&self, page: &Page, params: &Params) -> Option<bool> {
        match self {
            Shape::Exponential | Shape::Entropy => Some(true),
            Shape::Log => Some(false),
            Shape::Power(p) => {
                let ask = |a: Expr, r: Rel, b: f64| page.ask(chain(a, r, num(b)), params);
                if ask(p.clone(), Rel::Ge, 1.0) || ask(p.clone(), Rel::Le, 0.0) {
                    return Some(true);
                }
                (ask(p.clone(), Rel::Ge, 0.0) && ask(p.clone(), Rel::Le, 1.0)).then_some(false)
            }
        }
    }

    /// 正の数の上だけの関数か
    fn half(&self) -> bool {
        !matches!(self, Shape::Exponential)
    }
}

/// 式の形 $k\,g(M)$ の、$g$・$M$・$k$
fn outer(e: &Expr, names: &[String]) -> Option<(Shape, Expr, Expr)> {
    let one = || num(1.0);
    match e {
        Expr::Bin(BinOp::Pow, a, k) if matches!(**a, Expr::Const(Constant::E)) => Some((Shape::Exponential, (**k).clone(), one())),
        Expr::Bin(BinOp::Pow, a, k) => Some((Shape::Power((**k).clone()), (**a).clone(), one())),
        Expr::Call(Func::Exp, v) => Some((Shape::Exponential, v[0].clone(), one())),
        Expr::Call(Func::Ln, v) => Some((Shape::Log, v[0].clone(), one())),
        // U ln M（U = kM）
        Expr::Bin(BinOp::Mul, u, l) => {
            let Expr::Call(Func::Ln, v) = &**l else { return None };
            let k = fraction(&div((**u).clone(), v[0].clone()), names)?;
            // 約分して数になるか
            let (a, b) = (k.num.t.iter().next()?, k.den.t.iter().next()?);
            let c = a.1.clone() / b.1;
            k.num.sub(&k.den.scale(&c)).ok()?.is_zero().then(|| (Shape::Entropy, v[0].clone(), super::literal::written(&c)))
        }
        _ => None,
    }
}

/// 文字の範囲が、正の数（0 は端として入ってよい）か
fn positive(page: &Page, v: &str) -> bool {
    matches!(page.letters.iter().find(|l| l.0 == v), Some((_, Some(SetE::Interval { lo: Expr::Num(lo), .. }))) if *lo >= 0.0)
}

/// 示せたか。`page` は端を除いた文、`low`・`high` は開いた両辺
pub(super) fn shown(page: &Page, low: &Expr, high: &Expr, canon: &Canon, params: &Params) -> bool {
    let go = || averages(page, low, high, true, canon, params).or_else(|| averages(page, high, low, false, canon, params)).or_else(|| sums(page, low, high, canon, params));
    go() == Some(true)
}

/// イェンセン。`below` は、曲線の側（$g$ の中が平均）が小さいほうか
fn averages(page: &Page, curve: &Expr, chord: &Expr, below: bool, canon: &Canon, params: &Params) -> Option<bool> {
    let names: Vec<String> = page.letters.iter().map(|l| l.0.clone()).collect();
    let (g, middle, k) = outer(curve, &names)?;
    let mean = fraction(&middle, &names)?;
    // 平均に 1 次で出る文字が点、係数が重み
    let bound = |v: &str| matches!(&g, Shape::Power(p) if p.uses_var(v));
    let mut points: Vec<(String, Expr)> = Vec::new();
    let mut rest = mean.num.clone();
    // ほかの点と掛け合わさらない文字だけ（重みの文字は、点に掛かる）
    let chosen: Vec<usize> = (0..names.len()).filter(|&i| mean.num.deg_in(i) == 1 && mean.den.deg_in(i) == 0 && !bound(&names[i]) && outside(chord, &names[i], &g)).collect();
    for &i in &chosen {
        let mut a = MPoly::zero(names.len());
        for (e, c) in rest.t.iter().filter(|(e, _)| e[i] == 1) {
            if chosen.iter().any(|&j| j != i && e[j] > 0) {
                return None;
            }
            let mut e = e.clone();
            e[i] = 0;
            a.t.insert(e, c.clone());
        }
        rest.t.retain(|e, _| e[i] == 0);
        points.push((names[i].clone(), div(poly_expr(&a, &names), poly_expr(&mean.den, &names))));
    }
    if points.len() < 2 || !rest.is_zero() || g.half() && !points.iter().all(|(v, _)| positive(page, v)) {
        return None;
    }
    // 重みは 0 以上で、和が 1
    let total = points.iter().map(|p| p.1.clone()).reduce(add)?;
    if !fraction(&sub(total, num(1.0)), &names)?.num.is_zero() || !points.iter().all(|(_, w)| page.ask(chain(w.clone(), Rel::Ge, num(0.0)), params)) {
        return None;
    }
    let want = points.iter().map(|(v, w)| mul(w.clone(), g.at(Expr::Var(v.clone())))).reduce(add)?;
    if !canon.vanishes(&sub(chord.clone(), mul(k.clone(), want))) || !page.ask(chain(k, Rel::Gt, num(0.0)), params) {
        return None;
    }
    Some(g.convex(page, params)? == below)
}

/// 弦の側で、文字 `v` が $g(v)$ の中に出るか
fn outside(chord: &Expr, v: &str, g: &Shape) -> bool {
    let hit = std::cell::Cell::new(false);
    let own = Expr::Var(v.into());
    let _ = chord.rewrite(&|x| {
        let found = match (g, x) {
            (Shape::Power(_), Expr::Bin(BinOp::Pow, a, _)) => **a == own,
            (Shape::Exponential, Expr::Call(Func::Exp, a)) => a[0].uses_var(v),
            (Shape::Exponential, Expr::Bin(BinOp::Pow, a, k)) => matches!(**a, Expr::Const(Constant::E)) && k.uses_var(v),
            (Shape::Log | Shape::Entropy, Expr::Call(Func::Ln, a)) => a[0] == own,
            _ => false,
        };
        hit.set(hit.get() || found);
        None
    });
    hit.get()
}

/// $\left(\sum x_i\right)^p\le\sum x_i^p$（$0<p\le1$）と、その逆（$p\ge1$）
fn sums(page: &Page, low: &Expr, high: &Expr, canon: &Canon, params: &Params) -> Option<bool> {
    let names: Vec<String> = page.letters.iter().map(|l| l.0.clone()).collect();
    for (whole, parts, below) in [(low, high, true), (high, low, false)] {
        let Expr::Bin(BinOp::Pow, a, p) = whole else { continue };
        let Some(sum) = fraction(a, &names).filter(|f| f.den.as_constant() == Some(Rat::ONE)) else { continue };
        let letters: Option<Vec<usize>> = sum.num.t.iter().map(|(e, c)| (*c == Rat::ONE && e.iter().sum::<u32>() == 1).then(|| e.iter().position(|k| *k == 1)).flatten()).collect();
        let Some(letters) = letters.filter(|l| l.len() >= 2 && l.iter().all(|&i| positive(page, &names[i]))) else { continue };
        let want = letters.iter().map(|&i| pow(Expr::Var(names[i].clone()), (**p).clone())).reduce(add)?;
        if !canon.vanishes(&sub(parts.clone(), want)) {
            continue;
        }
        let ask = |r: Rel, b: f64| page.ask(chain((**p).clone(), r, num(b)), params);
        return Some(if below { ask(Rel::Gt, 0.0) && ask(Rel::Le, 1.0) } else { ask(Rel::Ge, 1.0) });
    }
    None
}

/// 全部の文字の、同じべきの和 $c\sum x_i^r$ の $(c,r)$
fn pure(e: &Expr, names: &[String]) -> Option<(Rat, u32)> {
    let f = fraction(e, names)?;
    let down = f.den.as_constant().filter(|c| !c.is_zero())?;
    let mut found: Option<(Rat, u32)> = None;
    let mut seen = vec![false; names.len()];
    for (e, c) in &f.num.t {
        let i = e.iter().position(|k| *k > 0)?;
        if e.iter().sum::<u32>() != e[i] || std::mem::replace(&mut seen[i], true) {
            return None;
        }
        let now = (c.clone() / down.clone(), e[i]);
        if *found.get_or_insert_with(|| now.clone()) != now {
            return None;
        }
    }
    seen.iter().all(|s| *s).then_some(found).flatten()
}

/// べき平均: 条件が $c\sum x_i^r=C$、結論が $d\sum x_i^s$ の上下
pub(super) fn means(page: &Page, params: &Params) -> bool {
    let go = || -> Option<bool> {
        let [Formula::Chain(Chain { exprs, rels, .. })] = page.given.as_slice() else { return None };
        let ([l, r], [Rel::Eq]) = (&exprs[..], &rels[..]) else { return None };
        let Formula::Chain(Chain { exprs, rels, .. }) = &page.core else { return None };
        let ([a, b], [rel]) = (&exprs[..], &rels[..]) else { return None };
        let names: Vec<String> = page.letters.iter().map(|l| l.0.clone()).collect();
        if names.len() < 2 || !names.iter().all(|v| positive(page, v)) {
            return None;
        }
        let open = |e: &Expr| crate::expand::expand(e, params).ok();
        let fixed = |e: &Expr| !names.iter().any(|v| e.uses_var(v));
        let (sum, total) = if fixed(r) { (open(l)?, open(r)?) } else { (open(r)?, open(l)?) };
        let (power, bound, up) = match rel {
            Rel::Ge | Rel::Gt if fixed(b) => (open(a)?, open(b)?, true),
            Rel::Le | Rel::Lt if fixed(a) => (open(b)?, open(a)?, true),
            Rel::Le | Rel::Lt if fixed(b) => (open(a)?, open(b)?, false),
            Rel::Ge | Rel::Gt if fixed(a) => (open(b)?, open(a)?, false),
            _ => return None,
        };
        let ((c, r), (d, s)) = (pure(&sum, &names)?, pure(&power, &names)?);
        if c <= Rat::ZERO || d <= Rat::ZERO || r == s || (s > r) != up || !fixed(&total) {
            return None;
        }
        // n·d·(C/(n c))^{s/r}
        let n = names.len() as f64;
        let mean = div(total, mul(num(n), super::literal::written(&c)));
        let edge = mul(mul(num(n), super::literal::written(&d)), pow(mean, div(num(f64::from(s)), num(f64::from(r)))));
        let strict = matches!(rel, Rel::Lt | Rel::Gt);
        let rel = match (up, strict) {
            (true, true) => Rel::Gt,
            (true, false) => Rel::Ge,
            (false, true) => Rel::Lt,
            (false, false) => Rel::Le,
        };
        crate::belongs::holds(&chain(edge, rel, bound), params)
    };
    go() == Some(true)
}
