//! 文字の入った極限の閉じた形（[`super::families`] の続き）: $\forall a,b>0\ \lim_{n\to\infty}\sqrt[n]{a^n+b^n}=\max(a,b)$・
//! $\lim_{x\to0}\left(\frac{a^x+b^x}2\right)^{1/x}=\sqrt{ab}$。
//!
//! 1. $n\to\infty$: 式を $c\,n^p\lambda^n$ の形の主な部分で追う（[`grow`]）。和は $\lambda$（同じなら $p$）の大きい方。大小が文字の範囲から
//!    決まらなくても、どちらの係数も正なら、$n$ 乗根の極限は $\max(\lambda_1,\lambda_2)$。$\binom nk\sim\frac{n^k}{k!}$・$\sum_{k=1}^nk^p\sim\frac{n^{p+1}}{p+1}$ も
//! 2. ほかは、正の文字を $a=e^\alpha$ と書いて、級数展開の道（[`crate::exact::limit`]）で。展開は文字をどの値とも見ないので、文字が 1 のとき・
//!    等しいとき・逆数のときに、同じ値になることも確かめる
//!
//! 上極限・下極限は、$(-1)^n$・$\sin\frac{n\pi}2$ などの周期で番号を類に分けて、類ごとの極限の最大・最小

use super::families::{linear, Ask};
use crate::diff::{add, div, mul, neg, pow, sub};
use crate::eval::Params;
use crate::exact::convert::Converter;
use crate::exact::limit::{limit, Lim, Point};
use crate::exact::num;
use crate::exact::term::Term;
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr, Formula, Rel, SetE};

fn n(v: f64) -> Expr {
    Expr::Num(v)
}

fn is(e: &Expr, v: f64) -> bool {
    matches!(e, Expr::Num(x) if *x == v)
}

/// 主な部分 $c\,n^p\lambda^n$。`c` が None なら、正の 2 つの数の間を動く係数
#[derive(Clone)]
struct Lead {
    c: Option<Expr>,
    p: Expr,
    base: Expr,
    /// 係数が正と分かるか
    positive: bool,
}

/// 大きい順に並べて、重なりを除いた max・min
fn extreme(f: Func, parts: Vec<Expr>) -> Expr {
    fn flat(f: Func, e: Expr, all: &mut Vec<Expr>) {
        match e {
            Expr::Call(g, v) if g == f => v.into_iter().for_each(|e| flat(f, e, all)),
            e => all.push(e),
        }
    }
    let mut all: Vec<Expr> = Vec::new();
    parts.into_iter().for_each(|p| flat(f, p, &mut all));
    all.sort_by_key(|e| format!("{e:?}"));
    all.dedup();
    all.into_iter().reduce(|a, b| Expr::Call(f, vec![a, b])).unwrap_or(n(0.0))
}

/// $n\to\infty$ での主な部分
fn grow(e: &Expr, v: &str, ask: &Ask) -> Option<Lead> {
    let go = |e: &Expr| grow(e, v, ask);
    if !e.uses_var(v) {
        // 0 かもしれない係数は、主な部分にしない
        let positive = (ask.positive)(e);
        return (positive || (ask.nonzero)(e)).then(|| Lead { c: Some(e.clone()), p: n(0.0), base: n(1.0), positive });
    }
    let times = |a: Lead, b: Lead, up: bool| -> Option<Lead> {
        let (m, d): (fn(Expr, Expr) -> Expr, fn(Expr, Expr) -> Expr) = if up { (mul, add) } else { (div, sub) };
        Some(Lead { c: a.c.zip(b.c).map(|(x, y)| m(x, y)), p: d(a.p, b.p), base: m(a.base, b.base), positive: a.positive && b.positive })
    };
    match e {
        Expr::Var(_) => Some(Lead { c: Some(n(1.0)), p: n(1.0), base: n(1.0), positive: true }),
        Expr::Neg(a) => {
            let a = go(a)?;
            Some(Lead { c: Some(neg(a.c?)), positive: false, ..a })
        }
        Expr::Bin(BinOp::Mul, a, b) => times(go(a)?, go(b)?, true),
        Expr::Bin(BinOp::Div, a, b) => times(go(a)?, go(b)?, false),
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            let (a, mut b) = (go(a)?, go(b)?);
            if *op == BinOp::Sub {
                b = Lead { c: Some(neg(b.c?)), positive: false, ..b };
            }
            let gap = |x: &Expr, y: &Expr| sub(x.clone(), y.clone());
            // 大きい方の 1 つ（係数が 0 にならないものだけを持っている）
            let larger = |x: &Expr, y: &Expr| {
                if (ask.same)(x, y) {
                    Some(std::cmp::Ordering::Equal)
                } else if (ask.positive)(&gap(x, y)) {
                    Some(std::cmp::Ordering::Greater)
                } else if (ask.positive)(&gap(y, x)) {
                    Some(std::cmp::Ordering::Less)
                } else {
                    None
                }
            };
            use std::cmp::Ordering::{Equal, Greater, Less};
            match larger(&a.base, &b.base) {
                Some(Greater) => return Some(a),
                Some(Less) => return Some(b),
                Some(Equal) => match larger(&a.p, &b.p) {
                    Some(Greater) => return Some(a),
                    Some(Less) => return Some(b),
                    Some(Equal) => {
                        let both = a.positive && b.positive;
                        let c = match (a.c, b.c) {
                            (Some(x), Some(y)) => Some(add(x, y)),
                            _ => None,
                        };
                        let sure = both || c.as_ref().is_some_and(|c| (ask.nonzero)(c));
                        let positive = both || c.as_ref().is_some_and(|c| (ask.positive)(c));
                        return (sure && (c.is_some() || both)).then_some(Lead { c, positive, ..Lead { c: None, p: a.p, base: a.base, positive } });
                    }
                    None => {}
                },
                None => {}
            }
            // 大小が決まらなくても、正どうしなら n 乗根は分かる（n^p の違いは n 乗根で 1 に近づく）
            (a.positive && b.positive && is(&a.p, 0.0) && is(&b.p, 0.0)).then(|| Lead { c: None, p: n(0.0), base: extreme(Func::Max, vec![a.base, b.base]), positive: true })
        }
        // b^{sn + d}
        Expr::Bin(BinOp::Pow, b, k) if !b.uses_var(v) => {
            let (s, d) = linear(k, v).or_else(|| {
                // b^{1/n} → 1
                let l = go(k)?;
                (is(&l.base, 1.0) && (ask.positive)(&neg(l.p))).then(|| (n(0.0), n(0.0)))
            })?;
            if !(ask.positive)(b) {
                return None;
            }
            Some(Lead { c: Some(pow((**b).clone(), d)), p: n(0.0), base: pow((**b).clone(), s), positive: true })
        }
        Expr::Bin(BinOp::Pow, a, k) if !k.uses_var(v) => {
            let a = go(a)?;
            let whole = matches!(**k, Expr::Num(k) if k.fract() == 0.0);
            // 0 乗は 1
            (a.positive || whole).then_some(())?;
            let up = |e: Expr| pow(e, (**k).clone());
            Some(Lead { c: a.c.map(up), p: mul(a.p, (**k).clone()), base: up(a.base), positive: a.positive })
        }
        // (c n^p λ^n)^{s/n} → λ^s
        Expr::Bin(BinOp::Pow, a, k) => rooted(go(a)?, &mul((**k).clone(), Expr::Var(v.into())), v, ask),
        Expr::Call(Func::Surd, w) => rooted(go(&w[0])?, &div(Expr::Var(v.into()), w[1].clone()), v, ask).or_else(|| {
            let a = go(&w[0])?;
            (!w[1].uses_var(v) && a.positive).then(|| {
                let up = |e: Expr| pow(e, div(n(1.0), w[1].clone()));
                Lead { c: a.c.map(up), p: div(a.p, w[1].clone()), base: up(a.base), positive: true }
            })
        }),
        Expr::Call(Func::Sqrt, w) => go(&pow(w[0].clone(), div(n(1.0), n(2.0)))),
        // C(n + c, k) ~ n^k/k!
        Expr::Call(Func::NCr, w) if !w[1].uses_var(v) && (ask.counts)(&w[1]) => {
            let (s, _) = linear(&w[0], v)?;
            is(&s, 1.0).then(|| Lead { c: Some(div(n(1.0), Expr::Call(Func::Gamma, vec![add(w[1].clone(), n(1.0))]))), p: w[1].clone(), base: n(1.0), positive: true })
        }
        // Σ_{k=1}^n k^p ~ n^{p+1}/(p+1)
        Expr::Binder { op, var, args, body } if op == "sum" => {
            let [lo, Expr::Var(hi)] = args.as_slice() else { return None };
            let p = match &**body {
                Expr::Var(k) if k == var => n(1.0),
                Expr::Bin(BinOp::Pow, k, p) if matches!(&**k, Expr::Var(k) if k == var) && !p.uses_var(var) && !p.uses_var(v) => (**p).clone(),
                _ => return None,
            };
            let q = add(p, n(1.0));
            (hi == v && matches!(lo, Expr::Num(a) if *a >= 1.0) && (ask.positive)(&q)).then(|| Lead { c: Some(div(n(1.0), q.clone())), p: q, base: n(1.0), positive: true })
        }
        _ => None,
    }
}

/// $(c\,n^p\lambda^n)^{s/n}\to\lambda^s$。`s` は指数に n を掛けたもの
fn rooted(a: Lead, s: &Expr, v: &str, ask: &Ask) -> Option<Lead> {
    let s = without(s, v)?;
    if !a.positive || !(ask.positive)(&a.base) || !(ask.real)(&s) {
        return None;
    }
    Some(Lead { c: Some(pow(a.base, s)), p: n(0.0), base: n(1.0), positive: true })
}

/// 計算すると `v` の消える式
fn without(e: &Expr, v: &str) -> Option<Expr> {
    let mut free = Vec::new();
    e.collect_vars(&mut free);
    let defs = crate::expand::current_defs();
    let t = Converter::new(&defs, &Params::new()).with_letters(&free, &[], e).ok()?;
    let e = super::closed::expr(&crate::exact::commands::expand(&t))?;
    (!e.uses_var(v)).then_some(e)
}

/// 主な部分から決まる極限
fn from_lead(l: Lead, ask: &Ask) -> Option<Expr> {
    if (ask.same)(&l.base, &n(1.0)) {
        if (ask.same)(&l.p, &n(0.0)) {
            return l.c;
        }
        return (ask.positive)(&neg(l.p)).then(|| n(0.0));
    }
    (ask.positive)(&sub(n(1.0), l.base)).then(|| n(0.0))
}

/// 番号の周期で決まる因子: $(-1)^{n+c}$・$\sin\left(\frac{pn}q\pi+c\right)$・$\cos$ の周期の最小公倍数。1 つも無ければ None
fn period(e: &Expr, v: &str) -> Option<i64> {
    let found = std::cell::Cell::new(1i64);
    let hit = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        if let Some(p) = own_period(x, v) {
            let (mut a, mut b) = (found.get(), p);
            while b != 0 {
                (a, b) = (b, a % b);
            }
            found.set(found.get() / a * p);
            hit.set(true);
        }
        None
    });
    (hit.get() && found.get() <= 24).then(|| found.get())
}

fn own_period(x: &Expr, v: &str) -> Option<i64> {
    match x {
        Expr::Bin(BinOp::Pow, b, k) if b.is_minus_one() && k.uses_var(v) => {
            let (c, d) = linear(k, v)?;
            matches!((c, d), (Expr::Num(c), Expr::Num(d)) if c.fract() == 0.0 && d.fract() == 0.0).then_some(2)
        }
        Expr::Call(Func::Sin | Func::Cos, u) if u[0].uses_var(v) => {
            // 角の傾きが 2π の p/q 倍なら、周期 q
            let (c, _) = linear(&u[0], v)?;
            let q = without(&div(c, mul(n(2.0), Expr::Const(Constant::Pi))), v)?;
            let q = super::rational(&q)?;
            i64::try_from(num::Int::from(q.denominator().clone())).ok().filter(|q| *q <= 24)
        }
        _ => None,
    }
}

/// 番号を周期 `p` で割った余りが `r` のときの、周期で決まる因子の値を入れた式
fn residue(e: &Expr, v: &str, r: i64) -> Expr {
    e.rewrite(&|x| {
        own_period(x, v)?;
        let at = |k: &Expr| crate::bound::put(k, v, &n(r as f64));
        match x {
            Expr::Bin(BinOp::Pow, _, k) => {
                let (c, d) = linear(k, v)?;
                let (Expr::Num(c), Expr::Num(d)) = (c, d) else { return None };
                Some(n(if (c * r as f64 + d).rem_euclid(2.0) == 0.0 { 1.0 } else { -1.0 }))
            }
            Expr::Call(f, u) => {
                let value = Expr::Call(*f, vec![at(&u[0])]);
                Some(term(&value).and_then(|t| super::closed::expr(&t)).unwrap_or(value))
            }
            _ => None,
        }
    })
}

/// 文字を残した極限の値
pub(super) fn closed(op: &str, v: &str, args: &[Expr], body: &Expr, ask: &Ask) -> Option<Expr> {
    crate::diff::exactly(|| {
        let up = match args {
            [to] => to.infinity_sign(),
            _ => None,
        };
        // 番号の列（文字の名前で）
        let whole = op == "seqlim" || matches!(v, "i" | "j" | "k" | "l" | "m" | "n" | "N" | "K" | "M");
        if up == Some(1) && whole {
            if let Some(p) = period(body, v) {
                let all = (0..p).map(|r| at(&residue(body, v, r), v, args, ask)).collect::<Option<Vec<_>>>()?;
                return match op {
                    "limsup" => Some(extreme(Func::Max, all)),
                    "liminf" => Some(extreme(Func::Min, all)),
                    _ => all.windows(2).all(|w| (ask.same)(&w[0], &w[1])).then(|| all[0].clone()),
                };
            }
        }
        // 極限があれば、上極限・下極限も同じ
        at(body, v, args, ask)
    })
}

fn at(body: &Expr, v: &str, args: &[Expr], ask: &Ask) -> Option<Expr> {
    if !body.uses_var(v) {
        return (ask.real)(body).then(|| body.clone());
    }
    if let [to] = args {
        if let Some(sign) = to.infinity_sign() {
            let turned = if sign > 0 { body.clone() } else { crate::bound::put(body, v, &neg(Expr::Var(v.into()))) };
            // 絶対値の中が 0 に近づくなら 0（$|r|<1$ の $r^n$）
            if vanishing(&turned, v, ask) {
                return Some(n(0.0));
            }
            if let Some(found) = grow(&turned, v, ask).and_then(|l| from_lead(l, ask)) {
                return Some(found);
            }
        }
    }
    expanded(body, v, args, ask)
}

/// 積の因子 $r^{n}$（$|r|<1$）と、有界と分かる因子だけの式
fn vanishing(e: &Expr, v: &str, ask: &Ask) -> bool {
    match e {
        Expr::Neg(a) => vanishing(a, v, ask),
        Expr::Call(Func::Abs, a) => vanishing(&a[0], v, ask),
        Expr::Bin(BinOp::Mul, a, b) => vanishing(a, v, ask) && !b.uses_var(v) || !a.uses_var(v) && vanishing(b, v, ask),
        Expr::Bin(BinOp::Div, a, b) => vanishing(a, v, ask) && !b.uses_var(v),
        Expr::Bin(BinOp::Pow, r, k) if !r.uses_var(v) => {
            linear(k, v).is_some_and(|(s, _)| matches!(s, Expr::Num(s) if s >= 1.0 && s.fract() == 0.0)) && (ask.positive)(&sub(n(1.0), (**r).clone())) && (ask.positive)(&add(n(1.0), (**r).clone()))
        }
        _ => false,
    }
}

/// 文字を残した極限の定義の文 $\forall r\in(-1,1)\ \forall\varepsilon>0\ \exists N\ \forall n\ge N\ |r^n|<\varepsilon$ を、
/// $\forall r\in(-1,1)\ \lim_{n\to\infty}r^n=0$ に（極限が閉じた形で求まるときだけ、上の道が答える）
pub(super) fn tails(f: &Formula, _: &Params) -> Option<Formula> {
    let Formula::Quant { exists: false, var, range, body } = f else { return None };
    let wrap = |g: Formula| Formula::Quant { exists: false, var: var.clone(), range: range.clone(), body: Box::new(g) };
    if let Some(inner) = tail(body) {
        return Some(wrap(inner));
    }
    tails(body, &Params::new()).map(wrap)
}

fn tail(f: &Formula) -> Option<Formula> {
    let Formula::Quant { exists: false, var: e, range: outer, body } = f else { return None };
    let Formula::Quant { exists: true, var: d, range: near, body } = &**body else { return None };
    let Formula::Quant { exists: false, var: x, range: moving, body } = &**body else { return None };
    if !super::limit_forms::positive(outer.as_deref(), false) || !matches!(near.as_deref(), Some(SetE::Numbers('ℕ' | 'ℤ'))) || !super::tails::from(moving.as_deref()?, d) {
        return None;
    }
    let Formula::Chain(c) = &**body else { return None };
    let (small, large) = match (c.exprs.as_slice(), c.rels.as_slice()) {
        ([a, b], [Rel::Lt | Rel::Le]) => (a, b),
        ([a, b], [Rel::Gt | Rel::Ge]) => (b, a),
        _ => return None,
    };
    let inside = match small {
        Expr::Call(Func::Abs, v) => &v[0],
        _ => return None,
    };
    if !matches!(large, Expr::Var(v) if v == e) || inside.uses_var(e) || inside.uses_var(d) {
        return None;
    }
    let limit = Expr::Binder { op: "seqlim".into(), var: x.clone(), args: vec![Expr::Num(f64::INFINITY)], body: Box::new(inside.clone()) };
    Some(Formula::Chain(crate::parser::Chain { exprs: vec![limit, Expr::Num(0.0)], rels: vec![Rel::Eq], pos: vec![0; 2] }))
}

/// 正の文字 2 つの大小で値の変わる極限の文 $\forall a,b>0\ \lim_{n\to\infty}\frac{a^{n+1}+b^{n+1}}{a^n+b^n}=\max(a,b)$ を、$a>b$・$a<b$・$a=b$ の 3 つに
pub(super) fn orders(f: &Formula, _: &Params) -> Option<Formula> {
    let Formula::Quant { exists: false, var: a, range: ra, body } = f else { return None };
    let Formula::Quant { exists: false, var: b, range: rb, body } = &**body else { return None };
    let Formula::Chain(c) = &**body else { return None };
    let ray = |r: &Option<Box<SetE>>| matches!(r.as_deref(), Some(SetE::Interval { lo: Expr::Num(v), hi, lo_open: true, .. }) if *v == 0.0 && hi.infinity_sign() == Some(1));
    let limits = |e: &Expr| {
        let hit = std::cell::Cell::new(false);
        e.rewrite(&|x| {
            hit.set(hit.get() || matches!(x, Expr::Binder { op, body, .. } if matches!(op.as_str(), "lim" | "seqlim") && body.uses_var(a) && body.uses_var(b)));
            None
        });
        hit.get()
    };
    if !ray(ra) || !ray(rb) || !c.exprs.iter().any(limits) {
        return None;
    }
    let above = |low: Expr| SetE::Interval { lo: low, hi: Expr::Num(f64::INFINITY), lo_open: true, hi_open: true };
    let all = |v: &str, r: SetE, g: Formula| Formula::Quant { exists: false, var: v.into(), range: Some(Box::new(r)), body: Box::new(g) };
    let order = |low: &str, high: &str| all(low, above(n(0.0)), all(high, above(Expr::Var(low.into())), (**body).clone()));
    let same = crate::logic::substitute(body, &|v| (v == b).then(|| Expr::Var(a.clone())));
    Some(Formula::And(vec![order(b, a), order(a, b), all(a, above(n(0.0)), same)]))
}

pub(super) const ORDERS: &str = "2 つの文字の大小の場合に分けて確かめました";

pub(super) const TAILS: &str = "極限の定義の文なので、文字を残した極限の値で決めました";

/// 正の文字を $e^\alpha$ と書いて、級数展開の道で
fn expanded(body: &Expr, v: &str, args: &[Expr], ask: &Ask) -> Option<Expr> {
    let mut letters = Vec::new();
    body.collect_vars(&mut letters);
    letters.retain(|x| x != v);
    if letters.is_empty() || letters.len() > 4 || args.iter().any(|a| letters.iter().any(|x| a.uses_var(x))) {
        return None;
    }
    let log = |x: &str| format!("{x}ǀlog");
    let positive: Vec<String> = letters.iter().filter(|x| (ask.positive)(&Expr::Var((*x).clone()))).cloned().collect();
    let opened = body.substitute(&|x| positive.iter().any(|p| p == x).then(|| pow(Expr::Const(Constant::E), Expr::Var(log(x)))));
    // surd(u, n) は、正の u の u^{1/n}
    let opened = opened.rewrite(&|x| match x {
        Expr::Call(Func::Surd, w) if w[1].uses_var(v) => Some(pow(w[0].clone(), div(n(1.0), w[1].clone()))),
        _ => None,
    });
    let point = match args {
        [to] | [to, _] => match to.infinity_sign() {
            Some(1) => Point::PlusInf,
            Some(_) => Point::MinusInf,
            None => Point::Finite(term(to)?),
        },
        _ => return None,
    };
    let side = match args {
        [_, s] if s.is_minus_one() => -1,
        [_, _] => 1,
        _ => 0,
    };
    // $u^{g}$（どちらも動く）は $e^{g\ln u}$ の肩の極限で。1 に近づかない底の $\left(\frac{a^x+b^x}3\right)^{1/x}$ で、展開を長く続けない
    let power = match &opened {
        Expr::Bin(BinOp::Pow, u, g) if u.uses_var(v) && g.uses_var(v) => Some(mul((**g).clone(), Expr::Call(Func::Ln, vec![(**u).clone()]))),
        _ => None,
    };
    let opened = power.clone().unwrap_or(opened);
    let run = |e: &Expr| -> Option<Term> {
        let mut free = Vec::new();
        e.collect_vars(&mut free);
        let defs = crate::expand::current_defs();
        let work = || {
            let t = Converter::new(&defs, &Params::new()).with_letters(&free, &[], e).ok().filter(|t| !t.has_division_by_zero())?;
            match limit(&t, v, &point, side).ok()? {
                Lim::Value(t) => Some(crate::exact::commands::expand(&t)),
                _ => None,
            }
        };
        crate::exact::with_work_limit(crate::exact::DEFAULT_WORK / 20, work).0
    };
    let found = run(&opened).filter(|t| power.is_none() || !crate::exact::term::has_i(t))?;
    let names: Vec<String> = letters.iter().map(|x| if positive.contains(x) { log(x) } else { x.clone() }).collect();
    let value = super::closed::expr(&found)?;
    // 展開が 0 でないとした式が 0 になりうる値で、同じ極限になるか（値の無い式になる所は、もとの式にも値が無い）
    // 範囲の外の値（q > 1 の q = 1 など）は除く
    let mut special: Vec<(usize, Expr)> = Vec::new();
    let letter = |j: usize| Expr::Var(letters[j].clone());
    let known = |j: usize| positive.contains(&letters[j]);
    let apart = |a: Expr, b: Expr| (ask.positive)(&sub(a.clone(), b.clone())) || (ask.positive)(&sub(b, a));
    for (j, _) in names.iter().enumerate() {
        if !apart(letter(j), n(if known(j) { 1.0 } else { 0.0 })) {
            special.push((j, n(0.0)));
        }
        for i in (0..j).filter(|i| known(*i) == known(j)) {
            if !apart(letter(j), letter(i)) {
                special.push((j, Expr::Var(names[i].clone())));
            }
            let turned = if known(j) { apart(mul(letter(i), letter(j)), n(1.0)) } else { apart(letter(j), neg(letter(i))) };
            if !turned {
                special.push((j, neg(Expr::Var(names[i].clone()))));
            }
        }
    }
    for (j, to) in &special {
        let set = |e: &Expr| crate::bound::put(e, &names[*j], to);
        let inside = set(&opened);
        let (Some(there), Some(told)) = (run(&inside).or_else(|| (!inside.uses_var(v)).then(|| term(&inside)).flatten()), term(&set(&value))) else {
            // 範囲の中にある値で決まらなければ、答えない
            return None;
        };
        if !crate::exact::commands::expand(&crate::exact::term::sub(there, told)).is_zero() {
            return None;
        }
    }
    if power.is_some() {
        // 肩から戻す
        let whole = crate::exact::term::pow(Term::Atom(crate::exact::term::Atom::E), found);
        return back(&whole, &positive, &log);
    }
    back(&found, &positive, &log)
}

fn term(e: &Expr) -> Option<Term> {
    let mut free = Vec::new();
    e.collect_vars(&mut free);
    let defs = crate::expand::current_defs();
    Converter::new(&defs, &Params::new()).with_letters(&free, &[], e).ok().filter(|t| !t.has_division_by_zero())
}

/// $e^{\frac{\alpha+\beta}2}$ を $a^{1/2}b^{1/2}$ に、残った $\alpha$ を $\ln a$ に
fn back(t: &Term, positive: &[String], log: &dyn Fn(&str) -> String) -> Option<Expr> {
    fn powers(t: &Term, positive: &[String], log: &dyn Fn(&str) -> String) -> Option<Expr> {
        let e = match t {
            Term::Pow(b, e) if **b == Term::Atom(crate::exact::term::Atom::E) => (**e).clone(),
            _ => return None,
        };
        let e = crate::exact::commands::expand(&e);
        let (mut out, mut rest) = (n(1.0), Vec::new());
        for part in if let Term::Add(v) = e { v } else { vec![e] } {
            let (c, sym) = crate::exact::term::split_coeff(&part);
            match positive.iter().find(|p| sym == Term::Sym(log(p))) {
                Some(p) => {
                    let q = super::closed::expr(&Term::Num(c.clone()))?;
                    let whole = num::as_int(&c).is_some();
                    let power = if num::sign(&c) < 0 && whole { div(n(1.0), pow(Expr::Var(p.clone()), super::closed::expr(&Term::Num(-c))?)) } else { pow(Expr::Var(p.clone()), q) };
                    out = mul(out, power);
                }
                None => rest.push(part),
            }
        }
        if rest.is_empty() {
            return Some(out);
        }
        let rest = go(&crate::exact::term::add(rest), positive, log)?;
        Some(mul(out, pow(Expr::Const(Constant::E), rest)))
    }
    fn go(t: &Term, positive: &[String], log: &dyn Fn(&str) -> String) -> Option<Expr> {
        if let Some(e) = powers(t, positive, log) {
            return Some(e);
        }
        match t {
            Term::Add(v) => v.iter().map(|t| go(t, positive, log)).collect::<Option<Vec<_>>>()?.into_iter().reduce(add),
            Term::Mul(v) => v.iter().map(|t| go(t, positive, log)).collect::<Option<Vec<_>>>()?.into_iter().reduce(mul),
            t => {
                let e = super::closed::expr(t)?;
                Some(e.substitute(&|x| positive.iter().find(|p| log(p) == x).map(|p| Expr::Call(Func::Ln, vec![Expr::Var(p.clone())]))))
            }
        }
    }
    go(t, positive, log)
}
