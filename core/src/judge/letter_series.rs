//! 文字の入った無限級数・無限積の閉じた形（[`super::families`] の続き）。
//!
//! 級数の項を、隣どうしの比 $\frac{t_{k+1}}{t_k}=z\prod\frac{k+\alpha_i}{k+\beta_j}$ の形に読む（階乗・二項係数・べき・1 次の因子）。読めたら
//!
//! | 比 | 和 | 条件 |
//! |---|---|---|
//! | $\frac{k+\alpha}{k+1}z$ | $(1-z)^{-\alpha}$（$\binom ak x^k$・$\binom{2k}kx^k$・$\binom{k+r}kx^k$） | $\lvert z\rvert<1$（$\alpha<1$ なら $z=-1$ も） |
//! | $\frac z{k+1}$ | $e^z$ | — |
//! | $\frac{k+\alpha}{k+m}z$（$m\ge2$） | 番号を $m-1$ ずらした上の和 | $z\ne0$・$\alpha$ は $1,\dots,m-1$ でない |
//!
//! 整数だけ違う $\alpha,\beta$ の組は $k$ の多項式として、下降階乗で書き直す。
//!
//! 有理式の級数は、$t_{-k}=t_k$ なら全部の整数の上の和（留数。[`crate::exact::two_sided`]）の半分から、分母の根が整数だけ違うなら、部分分数の望遠鏡和
//! $\sum_{k\ge0}\left(\frac1{k+a}-\frac1{k+a+m}\right)=\sum_{j=0}^{m-1}\frac1{a+j}$ で（$m$ は番号の文字でもよい）。
//!
//! 積は $\prod\left(1-\frac{w^2}{k^2}\right)=\frac{\sin\pi w}{\pi w}$・$\prod_{k\ge0}\left(1-\frac{w^2}{(k+1/2)^2}\right)=\cos\pi w$（$+$ なら双曲線関数）・
//! $\prod_{k\ge0}(1+y^{2^k})=\frac1{1-y}$（$\lvert y\rvert<1$）。
//!
//! 条件は [`Ask`] に問い、言えなければ直さない

use super::families::{linear, stirling, Ask};
use crate::diff::{add, div, mul, neg, pow, sub};
use crate::eval::Params;
use crate::exact::convert::Converter;
use crate::exact::num::{self, Rat};
use crate::exact::term::Term;
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr, Formula, Rel, SetE};

fn n(v: f64) -> Expr {
    Expr::Num(v)
}

fn is(e: &Expr, v: f64) -> bool {
    matches!(e, Expr::Num(x) if *x == v)
}

fn call(f: Func, a: Expr) -> Expr {
    Expr::Call(f, vec![a])
}

fn exp(e: Expr) -> Expr {
    if is(&e, 0.0) { n(1.0) } else { pow(Expr::Const(Constant::E), e) }
}

fn pi() -> Expr {
    Expr::Const(Constant::Pi)
}

fn put(e: &Expr, k: &str, to: &Expr) -> Expr {
    crate::bound::put(e, k, to)
}

/// 文字を残した式
fn term(e: &Expr) -> Option<Term> {
    let mut free = Vec::new();
    e.collect_vars(&mut free);
    let defs = crate::expand::current_defs();
    let t = Converter::new(&defs, &Params::new()).with_letters(&free, &[], e).ok()?;
    let t = crate::exact::commands::expand(&t);
    (!t.has_division_by_zero()).then_some(t)
}

/// 文字が消える式の、分数の値
fn constant(e: &Expr) -> Option<Rat> {
    if let Expr::Num(v) = e {
        if v.fract() == 0.0 && v.abs() < 1e9 {
            return Some(Rat::from(num::Int::from(*v as i64)));
        }
    }
    term(e)?.as_rat().cloned()
}

fn integer(e: &Expr) -> Option<i64> {
    num::as_int(&constant(e)?).and_then(|v| i64::try_from(&v).ok())
}

/// 中身が番号によらない終わりの無い積・和（1 の積・0 の和）を、その値に
pub(super) fn settled(e: &Expr) -> Expr {
    e.rewrite(&|x| {
        let Expr::Binder { op, args, body, .. } = x else { return None };
        let value = match op.as_str() {
            "prod" => 1.0,
            "sum" => 0.0,
            _ => return None,
        };
        (args.last()?.infinity_sign().is_some() && constant(body)? == Rat::from(num::Int::from(value as i64))).then(|| n(value))
    })
}

/// 積の因子（`true` は分子）。整数のべきは開く。$k$ の多項式の 1 次でない分子は `None`（先に展開する）
fn factors(e: &Expr, k: &str, up: bool, out: &mut Vec<(Expr, bool)>) {
    match e {
        Expr::Bin(BinOp::Mul, a, b) => {
            factors(a, k, up, out);
            factors(b, k, up, out);
        }
        Expr::Bin(BinOp::Div, a, b) => {
            factors(a, k, up, out);
            factors(b, k, !up, out);
        }
        Expr::Neg(a) => {
            out.push((n(-1.0), true));
            factors(a, k, up, out);
        }
        Expr::Bin(BinOp::Pow, a, p) if a.uses_var(k) => match &**p {
            Expr::Num(v) if v.fract() == 0.0 && v.abs() <= 12.0 => (0..v.abs() as u32).for_each(|_| factors(a, k, up == (*v > 0.0), out)),
            _ => out.push((e.clone(), up)),
        },
        // (ab)^k = a^k b^k（k は整数）
        Expr::Bin(BinOp::Pow, a, p) if p.uses_var(k) => match &**a {
            Expr::Bin(BinOp::Mul, x, y) => [x, y].into_iter().for_each(|x| factors(&pow((**x).clone(), (**p).clone()), k, up, out)),
            Expr::Bin(BinOp::Div, x, y) => {
                factors(&pow((**x).clone(), (**p).clone()), k, up, out);
                factors(&pow((**y).clone(), (**p).clone()), k, !up, out);
            }
            _ => out.push((e.clone(), up)),
        },
        e => out.push((e.clone(), up)),
    }
}

/// 比で書いた項: $c\,z^k\prod\frac{(\alpha_i)_k}{(\beta_j)_k}$
struct Ratio {
    front: Expr,
    z: Expr,
    tops: Vec<Expr>,
    bottoms: Vec<Expr>,
}

/// 項が $k=0$ で 0 になる（因子 $k$ がある）
enum Read {
    Ratio(Ratio),
    Zero,
}

fn read(body: &Expr, k: &str, ask: &Ask) -> Option<Read> {
    let mut all = Vec::new();
    factors(body, k, true, &mut all);
    let mut r = Ratio { front: n(1.0), z: n(1.0), tops: Vec::new(), bottoms: Vec::new() };
    let mut zero = false;
    for (e, up) in all {
        // 分子のものを、分母なら逆に
        let front = |r: &mut Ratio, v: Expr| r.front = if up { mul(r.front.clone(), v) } else { div(r.front.clone(), v) };
        let z = |r: &mut Ratio, v: Expr| r.z = if up { mul(r.z.clone(), v) } else { div(r.z.clone(), v) };
        let rise = |r: &mut Ratio, v: Expr, high: bool| if up == high { r.tops.push(v) } else { r.bottoms.push(v) };
        if !e.uses_var(k) {
            if !up && !(ask.nonzero)(&e) {
                return None;
            }
            front(&mut r, e);
            continue;
        }
        match &e {
            Expr::Bin(BinOp::Pow, b, p) if !b.uses_var(k) => {
                let (c, d) = linear(p, k)?;
                let natural = matches!(**b, Expr::Const(Constant::E));
                let safe = |e: &Expr| natural || (ask.positive)(e);
                match integer(&c) {
                    Some(c) => {
                        if (c < 0 || !up) && !natural && !(ask.nonzero)(b) {
                            return None;
                        }
                        z(&mut r, if c < 0 { div(n(1.0), pow((**b).clone(), n(-c as f64))) } else { pow((**b).clone(), n(c as f64)) });
                    }
                    None if safe(b) => z(&mut r, pow((**b).clone(), c)),
                    None => return None,
                }
                match integer(&d) {
                    Some(0) => {}
                    Some(d) if (d > 0 && up) || natural || (ask.nonzero)(b) => front(&mut r, if d < 0 { div(n(1.0), pow((**b).clone(), n(-d as f64))) } else { pow((**b).clone(), n(d as f64)) }),
                    None if safe(b) || up && (ask.counts)(&d) => front(&mut r, pow((**b).clone(), d)),
                    _ => return None,
                }
            }
            Expr::Call(Func::Exp, v) => {
                let (c, d) = linear(&v[0], k)?;
                z(&mut r, exp(c));
                front(&mut r, exp(d));
            }
            Expr::Call(Func::Gamma, v) if v.len() == 1 => {
                let (c, d) = linear(&v[0], k)?;
                if !(ask.positive)(&d) {
                    return None;
                }
                match integer(&c)? {
                    1 => rise(&mut r, d.clone(), true),
                    2 => {
                        z(&mut r, n(4.0));
                        rise(&mut r, div(d.clone(), n(2.0)), true);
                        rise(&mut r, div(add(d.clone(), n(1.0)), n(2.0)), true);
                    }
                    _ => return None,
                }
                front(&mut r, match integer(&d) {
                    Some(d) if d <= 18 => n((1..d).map(|j| j as f64).product()),
                    _ => call(Func::Gamma, d),
                });
            }
            Expr::Call(Func::NCr, v) => {
                let ((a, p), (b, q)) = (linear(&v[0], k)?, linear(&v[1], k)?);
                let (a, b) = (integer(&a)?, integer(&b)?);
                let rest = sub(p.clone(), q.clone());
                let one = |e: &Expr| add(e.clone(), n(1.0));
                let count = |e: &Expr| integer(e).map_or_else(|| (ask.counts)(e), |v| v >= 0);
                match (a, b) {
                    // C(p, k + q) = C(p, q)·(q − p)_k (−1)^k/(q + 1)_k（p はどの実数でも）
                    (0, 1) if count(&q) => {
                        z(&mut r, n(-1.0));
                        rise(&mut r, neg(rest.clone()), true);
                        rise(&mut r, one(&q), false);
                    }
                    (1, 0) if count(&q) && count(&rest) => {
                        rise(&mut r, one(&p), true);
                        rise(&mut r, one(&rest), false);
                    }
                    (1, 1) if count(&q) && count(&p) => {
                        rise(&mut r, one(&p), true);
                        rise(&mut r, one(&q), false);
                    }
                    (2, 1) if count(&q) && count(&rest) => {
                        z(&mut r, n(4.0));
                        rise(&mut r, div(one(&p), n(2.0)), true);
                        rise(&mut r, div(add(p.clone(), n(2.0)), n(2.0)), true);
                        rise(&mut r, one(&q), false);
                        rise(&mut r, one(&rest), false);
                    }
                    _ => return None,
                }
                if !(is(&q, 0.0) || integer(&rest) == Some(0)) {
                    front(&mut r, Expr::Call(Func::NCr, vec![p, q]));
                }
            }
            e => {
                let (c, d) = linear(e, k)?;
                if integer(&d) == Some(0) {
                    if !up {
                        return None;
                    }
                    zero = true;
                    continue;
                }
                let a = if is(&c, 1.0) { d.clone() } else { div(d.clone(), c.clone()) };
                // 分母の因子は、どの番号でも 0 でないこと
                if up && !((ask.nonzero)(&d) && (ask.nonzero)(&c)) || !up && !(ask.positive)(&a) {
                    return None;
                }
                front(&mut r, d);
                rise(&mut r, add(a.clone(), n(1.0)), true);
                rise(&mut r, a, false);
            }
        }
    }
    Some(if zero { Read::Zero } else { Read::Ratio(r) })
}

/// 項の和に分けたもの（1 次より高い因子だけを開く）
fn spread(e: &Expr, k: &str) -> Vec<Expr> {
    let own = |e: &Expr| e.uses_var(k) && linear(e, k).is_none();
    match e {
        Expr::Bin(BinOp::Add, a, b) if own(e) => [spread(a, k), spread(b, k)].concat(),
        Expr::Bin(BinOp::Sub, a, b) if own(e) => [spread(a, k), spread(b, k).into_iter().map(neg).collect()].concat(),
        Expr::Neg(a) => spread(a, k).into_iter().map(neg).collect(),
        Expr::Bin(BinOp::Mul, a, b) => {
            let (a, b) = (spread(a, k), spread(b, k));
            a.iter().flat_map(|x| b.iter().map(move |y| mul(x.clone(), y.clone()))).collect()
        }
        Expr::Bin(BinOp::Div, a, b) => spread(a, k).into_iter().map(|x| div(x, (**b).clone())).collect(),
        e => vec![e.clone()],
    }
}

/// 条件で書いた $\sum_{n\ge0}$・$\prod_{n\in\mathbb N}$ を、$\sum_{n=0}^\infty$ の形に
pub(crate) fn from_conditions(e: &Expr) -> Expr {
    e.rewrite(&|x| {
        let Expr::Op { op, args } = x else { return None };
        let (kind, [Expr::Var(v), Expr::Cond(f), body]) = (match op.as_str() {
            "sumset" => "sum",
            "prodset" => "prod",
            _ => return None,
        }, args.as_slice()) else { return None };
        let own = |e: &Expr| matches!(e, Expr::Var(w) if w == v);
        let next = |e: &Expr, open: bool| if open { add(e.clone(), n(1.0)) } else { e.clone() };
        let lo = match &**f {
            Formula::Chain(c) => match (c.exprs.as_slice(), c.rels.as_slice()) {
                ([a, b], [r @ (Rel::Ge | Rel::Gt)]) if own(a) && !b.uses_var(v) => next(b, *r == Rel::Gt),
                ([a, b], [r @ (Rel::Le | Rel::Lt)]) if own(b) && !a.uses_var(v) => next(a, *r == Rel::Lt),
                _ => return None,
            },
            Formula::In(a, SetE::Numbers('ℕ')) if own(a) => n(1.0),
            Formula::In(a, SetE::Numbers('ℤ')) if own(a) => n(f64::NEG_INFINITY),
            _ => return None,
        };
        Some(Expr::Binder { op: kind.into(), var: v.clone(), args: vec![lo, n(f64::INFINITY)], body: Box::new(from_conditions(body)) })
    })
}

/// $\sum_{k=lo}^\infty$ の、文字を残した閉じた形
pub(super) fn sum(k: &str, lo: &Expr, body: &Expr, ask: &Ask) -> Option<Expr> {
    crate::diff::exactly(|| {
        if lo.infinity_sign() == Some(-1) {
            let mut all = Vec::new();
            factors(body, k, true, &mut all);
            let safe = all.iter().all(|(e, up)| *up || !e.uses_var(k) || never_zero(e, k, ask));
            return if safe { both_ways(k, body) } else { None };
        }
        if integer(lo).is_none() && !(ask.counts)(lo) {
            return None;
        }
        let from_zero = put(body, k, &if is(lo, 0.0) { Expr::Var(k.into()) } else { add(Expr::Var(k.into()), lo.clone()) });
        if let Some(v) = rational(k, lo, body, &from_zero, ask) {
            return Some(v);
        }
        // 初めの何項かに値があれば、0 からの和から引く
        if let Some(from) = integer(lo).filter(|v| (1..=12).contains(v)) {
            let first: Vec<Expr> = (0..from).map(|j| put(body, k, &n(j as f64))).collect();
            if first.iter().all(|e| (ask.real)(e)) {
                if let Some(all) = hyper(k, body.clone(), ask) {
                    // C(a,0)x⁰ は 1
                    let choose = |x: &Expr| match x {
                        Expr::Call(Func::NCr, v) if is(&v[1], 0.0) => Some(n(1.0)),
                        Expr::Call(Func::NCr, v) if is(&v[1], 1.0) => Some(v[0].clone()),
                        _ => None,
                    };
                    let short = |e: Expr| term(&e.rewrite(&choose)).and_then(|t| super::closed::expr(&t)).unwrap_or(e);
                    return Some(first.into_iter().map(short).fold(all, sub));
                }
            }
        }
        hyper(k, from_zero, ask)
    })
}

/// $\sum_{k=0}^\infty$ を、項の比から
fn hyper(k: &str, body: Expr, ask: &Ask) -> Option<Expr> {
    let mut total = n(0.0);
    let mut rest = spread(&body, k);
    let mut turns = 0;
    while let Some(e) = rest.pop() {
        turns += 1;
        if turns > 60 {
            return None;
        }
        match read(&e, k, ask)? {
            Read::Zero => rest.push(put(&e, k, &add(Expr::Var(k.into()), n(1.0)))),
            Read::Ratio(r) => total = add(total, ratio_sum(r, ask)?),
        }
    }
    Some(total)
}

/// 同じもの・整数だけ違うものを消した比の、級数の和
fn ratio_sum(mut r: Ratio, ask: &Ask) -> Option<Expr> {
    // (b + m)_k/(b)_k は k の多項式
    let mut poly = vec![n(1.0)];
    let times = |p: &[Expr], a: &Expr| {
        // (k + a)·p
        let mut out = vec![n(0.0); p.len() + 1];
        for (j, c) in p.iter().enumerate() {
            out[j] = add(out[j].clone(), mul(c.clone(), a.clone()));
            out[j + 1] = add(out[j + 1].clone(), c.clone());
        }
        out
    };
    let mut j = 0;
    while j < r.tops.len() {
        let found = r.bottoms.iter().enumerate().filter_map(|(i, b)| integer(&sub(r.tops[j].clone(), b.clone())).filter(|m| (0..=12).contains(m)).map(|m| (m, i))).min();
        let Some((m, i)) = found else {
            j += 1;
            continue;
        };
        let b = r.bottoms.remove(i);
        r.tops.remove(j);
        for s in 0..m {
            let a = add(b.clone(), n(s as f64));
            if !(ask.nonzero)(&a) {
                return None;
            }
            poly = times(&poly, &a);
            r.front = div(r.front, a);
        }
    }
    let z = r.z.clone();
    let whole = |b: &Expr| integer(b).filter(|m| (1..=12).contains(m));
    if r.bottoms.is_empty() {
        r.tops.push(n(1.0));
        r.bottoms.push(n(1.0));
    }
    let [b] = r.bottoms.as_slice() else { return None };
    let m = whole(b)?;
    let alpha = match r.tops.as_slice() {
        [] => None,
        [a] => Some(a.clone()),
        _ => return None,
    };
    if alpha.is_some() && !inside(&z, alpha.as_ref().filter(|_| poly.len() == 1), ask) {
        return None;
    }
    // 1 − (−x) は 1 + x
    let plain = |e: Expr| term(&e).and_then(|t| super::closed::expr(&t)).unwrap_or(e);
    let less = plain(sub(n(1.0), z.clone()));
    let base = |shift: i64| -> Option<Expr> {
        // Σ_k (α + shift)_k z^k/k!
        Some(match &alpha {
            None => exp(z.clone()),
            Some(a) => pow(less.clone(), plain(neg(if shift == 0 { a.clone() } else { add(a.clone(), n(shift as f64)) }))),
        })
    };
    let rising = |a: &Expr, m: i64| (0..m).fold(n(1.0), |p, i| mul(p, if i == 0 { a.clone() } else { add(a.clone(), n(i as f64)) }));
    let value = if m == 1 {
        // k^s = Σ_j S(s, j) k(k−1)…(k−j+1)
        let degree = poly.len();
        let mut out = n(0.0);
        for j in 0..degree {
            let c = (j..degree).fold(n(0.0), |c, s| add(c, mul(poly[s].clone(), n(stirling(s as u32, j as u32)))));
            if is(&c, 0.0) {
                continue;
            }
            let lead = alpha.as_ref().map_or(n(1.0), |a| rising(a, j as i64));
            out = add(out, mul(c, mul(mul(lead, pow(z.clone(), n(j as f64))), base(j as i64)?)));
        }
        out
    } else {
        // Σ (α)_k z^k/(m)_k = (m−1)!/((α−m+1)_{m−1} z^{m−1}) (Σ_j (α−m+1)_j z^j/j! − はじめの m − 1 項)
        if poly.len() > 1 || !(ask.nonzero)(&z) {
            return None;
        }
        let back = alpha.as_ref().map(|a| sub(a.clone(), n(m as f64 - 1.0)));
        let low = |j: i64| back.as_ref().map_or(n(1.0), |a| rising(a, j));
        let lead = low(m - 1);
        if !(ask.nonzero)(&lead) {
            return None;
        }
        let mut out = base(1 - m)?;
        let mut factorial = 1.0;
        for j in 0..m - 1 {
            if j > 0 {
                factorial *= j as f64;
            }
            out = sub(out, div(mul(low(j), pow(z.clone(), n(j as f64))), n(factorial)));
        }
        div(mul(n((1..m).map(|j| j as f64).product()), out), mul(lead, pow(z.clone(), n(m as f64 - 1.0))))
    };
    Some(mul(r.front, value))
}

/// $\lvert z\rvert<1$（多項式の掛からない $\alpha<1$ の級数は、$z=-1$ でも収束し、アーベルの定理で同じ値）
fn inside(z: &Expr, alpha: Option<&Expr>, ask: &Ask) -> bool {
    if let Some(v) = constant(z) {
        return v.clone() * &v < Rat::ONE;
    }
    // z = 1 でも、α < 0 なら収束して 0
    let below = sub(n(1.0), z.clone());
    if !(ask.positive)(&below) && !alpha.is_some_and(|a| (ask.positive)(&neg(a.clone())) && (ask.nonnegative)(&below)) {
        return false;
    }
    let up = add(n(1.0), z.clone());
    (ask.positive)(z) || (ask.positive)(&up) || alpha.is_some_and(|a| (ask.positive)(&sub(n(1.0), a.clone()))) && (ask.nonnegative)(&up)
}

/// 級数の項の比の大きさの極限 $\lvert z\rvert$ と、項が途中で 0 になって終わる条件の文字 $\alpha_i$（どれかが 0 以下の整数）。発散する点を探すため
pub(super) fn growth(k: &str, lo: &Expr, body: &Expr) -> Option<(Expr, Vec<Expr>)> {
    let yes = |_: &Expr| true;
    let ask = Ask { positive: &yes, nonzero: &yes, real: &yes, same: &|a, b| a == b, counts: &yes, nonnegative: &yes };
    crate::diff::exactly(|| {
        let mut e = put(body, k, &add(Expr::Var(k.into()), lo.clone()));
        for _ in 0..12 {
            match read(&e, k, &ask)? {
                Read::Zero => e = put(&e, k, &add(Expr::Var(k.into()), n(1.0))),
                // 階乗が残れば、比は 0 か ∞ に近づく
                Read::Ratio(r) => return (r.tops.len() == r.bottoms.len()).then_some((r.z, r.tops)),
            }
        }
        None
    })
}

/// $\lvert z\rvert<1$ が $\lvert x\rvert<r$ と同じになる分数 r（$z=cx^m$ で、$r$ が分数のとき）
pub(super) fn reach(z: &Expr, x: &str) -> Option<Expr> {
    let c = crate::expand::polynomial_coefficients(z, x)?;
    let m = c.len() - 1;
    if m == 0 || c[..m].iter().any(|c| !is(c, 0.0)) {
        return None;
    }
    let q = constant(&c[m])?;
    let q = if num::sign(&q) < 0 { -q } else { q };
    let r = (Rat::ONE / q).to_f64().value().powf(1.0 / m as f64);
    // 分数の根になるか
    let (a, b) = (1..=64u32).map(f64::from).find_map(|b| ((r * b).round() > 0.0 && (r * b - (r * b).round()).abs() < 1e-12).then(|| ((r * b).round(), b)))?;
    let shown = div(n(a), n(b));
    let back = mul(c[m].clone(), pow(shown.clone(), n(m as f64)));
    constant(&back).is_some_and(|v| v == Rat::ONE || v == -Rat::ONE).then_some(shown)
}

/// 2 次以下の因子の係数（低い順）
fn quadratic(e: &Expr, k: &str) -> Option<[Expr; 3]> {
    let mut c = crate::expand::polynomial_coefficients(e, k).filter(|c| c.len() <= 3)?;
    c.resize(3, n(0.0));
    c.try_into().ok()
}

/// 隣り合う整数（小さいもの）の間にあるか
fn between(e: &Expr, ask: &Ask) -> bool {
    (0..4).any(|m| (ask.positive)(&sub(e.clone(), n(f64::from(m)))) && (ask.positive)(&sub(n(f64::from(m + 1)), e.clone())))
}

/// 分母の因子が、どの整数 $k$ でも 0 でないか
fn never_zero(e: &Expr, k: &str, ask: &Ask) -> bool {
    let Some([c, b, a]) = quadratic(e, k) else { return false };
    if is(&a, 0.0) {
        let root = div(c, b);
        return between(&root, ask) || between(&neg(root), ask);
    }
    if (ask.positive)(&sub(mul(n(4.0), mul(a.clone(), c.clone())), pow(b.clone(), n(2.0)))) {
        return true;
    }
    if !is(&b, 0.0) {
        return false;
    }
    // k² = q の q が、隣り合う平方数の間
    let q = neg(div(c, a));
    (0..4).any(|m| (ask.positive)(&sub(q.clone(), n(f64::from(m * m)))) && (ask.positive)(&sub(n(f64::from((m + 1) * (m + 1))), q.clone())))
}

/// 全部の整数の上の和（分母はどの整数でも 0 でないとする）
fn both_ways(k: &str, body: &Expr) -> Option<Expr> {
    let mut free = Vec::new();
    body.collect_vars(&mut free);
    let defs = crate::expand::current_defs();
    let t = Converter::new(&defs, &Params::new()).with_letters(&free, &[], body).ok()?;
    let all = crate::exact::two_sided::closed(&t, k).filter(|c| !c.symmetric)?;
    super::closed::expr(&all.value)
}

/// 終わりの無い和・積か極限があるか
fn endless(e: &Expr) -> bool {
    let hit = std::cell::Cell::new(false);
    from_conditions(&super::induction::opened(e)).rewrite(&|x| {
        hit.set(hit.get() || matches!(x, Expr::Binder { op, args, .. } if matches!(op.as_str(), "lim" | "seqlim" | "limsup" | "liminf") || matches!(op.as_str(), "sum" | "prod") && args.last().is_some_and(|e| e.infinity_sign().is_some())));
        None
    });
    hit.get()
}

/// 前の条件 $\forall x\,(|x|<1\Rightarrow\sum\dots)$・$\forall a,b\,(0<a\le b\Rightarrow\lim\dots)$ を、∀ の範囲 $\forall x\in(-1,1)$・$\forall a>0\,\forall b\ge a$ に。
/// 終わりの無い和・積と極限のある等式だけ
pub(super) fn premise(f: &Formula, _: &Params) -> Option<Formula> {
    let (mut heads, mut at) = (Vec::new(), f);
    while let Formula::Quant { exists: false, var, range, body } = at {
        heads.push((var.clone(), range.clone()));
        at = body;
    }
    let Formula::Implies(p, q) = at else { return None };
    let Formula::Chain(c) = &**q else { return None };
    if heads.is_empty() || !c.exprs.iter().any(endless) {
        return None;
    }
    let mut placed: Vec<(String, Option<Box<SetE>>)> = Vec::new();
    let parts: Vec<&Formula> = if let Formula::And(v) = &**p { v.iter().collect() } else { vec![&**p] };
    for part in parts {
        let Formula::Chain(p) = part else { return None };
        // 小さい順に
        let up = p.rels.iter().all(|r| matches!(r, Rel::Lt | Rel::Le));
        if !up && !p.rels.iter().all(|r| matches!(r, Rel::Gt | Rel::Ge)) {
            return None;
        }
        let (mut e, mut open): (Vec<Expr>, Vec<bool>) = (p.exprs.clone(), p.rels.iter().map(|r| matches!(r, Rel::Lt | Rel::Gt)).collect());
        if !up {
            e.reverse();
            open.reverse();
        }
        // |x| < r は −r < x < r
        if let [Expr::Call(Func::Abs, u), r] = e.as_slice() {
            (e, open) = (vec![neg(r.clone()), u[0].clone(), r.clone()], vec![open[0]; 2]);
        }
        // 範囲の無い ∀ の文字だけを動かす
        let own = |e: &Expr| matches!(e, Expr::Var(v) if heads.iter().any(|(n, r)| n == v && matches!(r.as_deref(), None | Some(SetE::Numbers('ℝ')))) && !placed.iter().any(|(n, _)| n == v));
        let letters: Vec<bool> = e.iter().map(own).collect();
        let names: Vec<String> = e.iter().zip(&letters).filter_map(|(e, l)| if let (Expr::Var(v), true) = (e, l) { Some(v.clone()) } else { None }).collect();
        let tangled = e.iter().zip(&letters).any(|(e, l)| !l && names.iter().any(|v| e.uses_var(v)));
        // 文字の無い条件が残る形・まだ動く範囲を決めていない文字を使う端は、読まない
        let loose = |e: &Expr| heads.iter().any(|(n, r)| e.uses_var(n) && r.is_none() && !placed.iter().any(|(m, _)| m == n));
        if names.is_empty() || tangled || (0..open.len()).any(|k| !letters[k] && !letters[k + 1]) || e.iter().zip(&letters).any(|(e, l)| !l && loose(e)) {
            return None;
        }
        let mut new = Vec::new();
        for (k, x) in e.iter().enumerate().filter(|(k, _)| letters[*k]) {
            let Expr::Var(v) = x else { return None };
            let (lo, lo_open) = if k > 0 { (e[k - 1].clone(), open[k - 1]) } else { (neg(n(f64::INFINITY)), true) };
            let (hi, hi_open) = if k + 1 < e.len() && !letters[k + 1] { (e[k + 1].clone(), open[k]) } else { (n(f64::INFINITY), true) };
            new.push((v.clone(), Some(Box::new(SetE::Interval { lo, hi, lo_open, hi_open }))));
        }
        placed.extend(new);
    }
    // 範囲の書いてある文字は先に（端に使える）。その範囲が、条件で決めた文字を使うなら読まない
    let rest: Vec<(String, Option<Box<SetE>>)> = heads.into_iter().filter(|(n, _)| !placed.iter().any(|(m, _)| m == n)).collect();
    let uses = |r: &SetE| {
        let mut v = Vec::new();
        Formula::Set(r.clone()).collect_vars(&mut v);
        v.iter().any(|v| placed.iter().any(|(m, _)| m == v))
    };
    if rest.iter().any(|(_, r)| r.as_deref().is_some_and(uses)) {
        return None;
    }
    let all: Vec<(String, Option<Box<SetE>>)> = rest.into_iter().chain(placed.iter().cloned()).collect();
    Some(all.into_iter().rev().fold((**q).clone(), |g, (var, range)| Formula::Quant { exists: false, var, range, body: Box::new(g) }))
}

/// ∀ を略した $0<a\le b\Rightarrow\lim_{n\to\infty}\sqrt[n]{a^n+b^n}=b$ の、文字の ∀ を補ったもの。座標の x・y・z のある行は、平面の領域なので読まない
pub(super) fn generalized(source: &str, params: &Params) -> Option<String> {
    if !source.contains('⇒') || !["∞", "@lim("].iter().any(|w| source.contains(w)) || ["@forall", "@exists", "@unique", "⇔"].iter().any(|w| source.contains(w)) {
        return None;
    }
    let f = crate::parser::parse_formula(source, &crate::expand::names()).ok()?;
    let Formula::Implies(p, _) = &f else { return None };
    let mut free = Vec::new();
    p.collect_vars(&mut free);
    let mut all = Vec::new();
    f.collect_vars(&mut all);
    let known = |v: &String| params.contains_key(v) || crate::expand::is_defined(v);
    free.retain(|v| !known(v));
    if free.is_empty() || all.iter().any(|v| !known(v) && crate::equation::coord_index(v).is_some()) || free.iter().any(|v| v.chars().count() > 1) {
        return None;
    }
    let heads: String = free.iter().map(|v| format!("@forall({v}) ")).collect();
    Some(format!("{heads}({source})"))
}

/// 有理式（と $(-1)^k$）の級数
fn rational(k: &str, lo: &Expr, body: &Expr, from_zero: &Expr, ask: &Ask) -> Option<Expr> {
    let mut all = Vec::new();
    factors(body, k, true, &mut all);
    let minus = |e: &Expr| matches!(e, Expr::Bin(BinOp::Pow, b, p) if b.is_minus_one() && linear(p, k).is_some());
    let below: Vec<&Expr> = all.iter().filter(|(e, up)| !up && e.uses_var(k)).map(|p| &p.0).collect();
    if below.is_empty() || all.iter().any(|(e, _)| e.uses_var(k) && !minus(e) && crate::expand::polynomial_coefficients(e, k).is_none()) {
        return None;
    }
    let at = |j: i64| put(body, k, &n(j as f64));
    // $t_{c-k}=t_k$ となる c（$k^2+a^2$ は 0、$(2k+1)^2+a^2$ は −1、$(2k-1)^2+a^2$ は 1）
    let middle = below.iter().find_map(|e| match quadratic(e, k) {
        Some([_, b, a]) if !is(&a, 0.0) => integer(&neg(div(b, a))).filter(|c| (-1..=1).contains(c)),
        _ => None,
    }).unwrap_or(0);
    let turned = put(body, k, &sub(n(middle as f64), Expr::Var(k.into())));
    let even = || {
        // k は整数（(−1)^{−k} = (−1)^k）
        let gap = sub(body.clone(), turned.clone());
        let mut free = Vec::new();
        gap.collect_vars(&mut free);
        (ask.same)(body, &turned) || crate::discrete::letters::proved(&gap, &n(0.0), &free, &[k.to_string()], &Params::new())
    };
    if let Some(lo) = integer(lo).filter(|lo| (0..=12).contains(lo)) {
        if below.iter().all(|e| never_zero(e, k, ask)) && even() {
            if let Some(all) = both_ways(k, body) {
                // 半分の始まり: c = 0 は 0 から（k = 0 の項は半分ずつ）、c = −1 は 0 から、c = 1 は 1 から
                let start = i64::from(middle == 1);
                let half = div(if middle == 0 { add(all, at(0)) } else { all }, n(2.0));
                let less = (start..lo).fold(half, |s, j| sub(s, at(j)));
                return Some((lo..start).fold(less, |s, j| add(s, at(j))));
            }
        }
    }
    telescope(k, from_zero, ask)
}

/// 分母が、根の差が整数の 1 次の因子の積（重根なし）。$k$ は 0 から
fn telescope(k: &str, body: &Expr, ask: &Ask) -> Option<Expr> {
    let mut all = Vec::new();
    factors(body, k, true, &mut all);
    let (mut top, mut roots, mut degree) = (n(1.0), Vec::new(), 0);
    for (e, up) in &all {
        if up == &true {
            degree += crate::expand::polynomial_coefficients(e, k)?.len() - 1;
            top = mul(top, e.clone());
        } else if e.uses_var(k) {
            let (c, d) = linear(e, k)?;
            top = div(top, c.clone());
            roots.push(if is(&c, 1.0) { d } else { div(d, c) });
        } else {
            top = div(top, e.clone());
        }
    }
    if roots.len() < 2 || degree + 2 > roots.len() {
        return None;
    }
    // 根の差（1 + k − 1 は k）
    let gap = |b: &Expr, a: &Expr| {
        let d = sub(b.clone(), a.clone());
        term(&d).and_then(|t| super::closed::expr(&t)).unwrap_or(d)
    };
    let count = |e: &Expr| integer(e).map_or_else(|| (ask.counts)(e) && (ask.positive)(e), |v| v > 0);
    // いちばん小さい根を基準に
    let first = (0..roots.len()).find(|i| (0..roots.len()).all(|j| j == *i || count(&gap(&roots[j], &roots[*i]))))?;
    let a = roots.swap_remove(first);
    if !(ask.positive)(&a) {
        return None;
    }
    let whole: Vec<Expr> = std::iter::once(a.clone()).chain(roots.iter().cloned()).collect();
    let mut total = n(0.0);
    for (i, b) in roots.iter().enumerate() {
        let below = whole.iter().enumerate().filter(|(j, _)| *j != i + 1).fold(n(1.0), |p, (_, c)| mul(p, sub(c.clone(), b.clone())));
        // 2 つの根が同じなら、部分分数が違う形になる
        if !(ask.nonzero)(&below) {
            return None;
        }
        let c = div(put(&top, k, &neg(b.clone())), below);
        let m = gap(b, &a);
        // −c Σ_{j=0}^{m−1} 1/(a + j)
        let head = match integer(&m).filter(|m| *m <= 40) {
            Some(m) => (0..m).fold(n(0.0), |s, j| add(s, div(n(1.0), add(a.clone(), n(j as f64))))),
            None => {
                let j = "jǀ".to_string();
                let less = sub(a.clone(), n(1.0));
                let less = integer(&less).map_or(less, |v| n(v as f64));
                Expr::Binder { op: "sum".into(), var: j.clone(), args: vec![n(1.0), m], body: Box::new(div(n(1.0), add(Expr::Var(j), less))) }
            }
        };
        total = sub(total, mul(c, head));
    }
    Some(total)
}

/// 平方の式の根（符号はどちらでも）
fn root(e: &Expr) -> Option<Expr> {
    let r = match e {
        Expr::Bin(BinOp::Pow, a, p) if matches!(**p, Expr::Num(v) if v == 2.0) => (**a).clone(),
        Expr::Bin(op @ (BinOp::Mul | BinOp::Div), a, b) => Expr::Bin(*op, Box::new(root(a)?), Box::new(root(b)?)),
        Expr::Num(v) if *v > 0.0 && v.sqrt().fract() == 0.0 => n(v.sqrt()),
        _ => return None,
    };
    Some(r)
}

/// $\prod_{k=lo}^\infty$ の、文字を残した閉じた形
pub(super) fn prod(k: &str, lo: &Expr, body: &Expr, ask: &Ask) -> Option<Expr> {
    crate::diff::exactly(|| {
        let lo = integer(lo).filter(|v| (0..=12).contains(v))?;
        let (up, rest) = match body {
            Expr::Bin(BinOp::Add, a, b) if is(a, 1.0) => (true, &**b),
            Expr::Bin(BinOp::Add, a, b) if is(b, 1.0) => (true, &**a),
            Expr::Bin(BinOp::Sub, a, b) if is(a, 1.0) => (false, &**b),
            _ => return None,
        };
        // 1 + y^{2^k}
        if let (Expr::Bin(BinOp::Pow, y, p), true) = (rest, up) {
            if let Expr::Bin(BinOp::Pow, two, e) = &**p {
                if is(two, 2.0) && matches!(&**e, Expr::Var(v) if v == k) && !y.uses_var(k) {
                    let y = if lo == 0 { (**y).clone() } else { pow((**y).clone(), n(2f64.powi(lo as i32))) };
                    return inside(&y, None, ask).then(|| div(n(1.0), sub(n(1.0), y)));
                }
            }
        }
        let mut all = Vec::new();
        factors(rest, k, true, &mut all);
        let (mut q, mut places, mut lead) = (n(1.0), Vec::new(), n(1.0));
        for (e, up) in &all {
            if !e.uses_var(k) {
                q = if *up { mul(q, e.clone()) } else { div(q, e.clone()) };
            } else if !up {
                let (c, d) = linear(e, k)?;
                lead = mul(lead, c.clone());
                places.push(constant(&div(d, c))?);
            } else {
                return None;
            }
        }
        let [p, r] = places.as_slice() else { return None };
        if p != r {
            return None;
        }
        // Π_{k≥lo}(1 ∓ w²/(k + p)²)
        let w = root(&div(q, lead))?;
        let start = p.clone() + Rat::from(num::Int::from(lo));
        let twice = num::as_int(&(start * Rat::from(num::Int::from(2)))).and_then(|v| i64::try_from(&v).ok()).filter(|v| (1..=40).contains(v))?;
        let angle = mul(pi(), w.clone());
        let whole = twice % 2 == 0;
        let value = match (whole, up) {
            (true, false) => call(Func::Sin, angle.clone()),
            (true, true) => call(Func::Sinh, angle.clone()),
            (false, false) => call(Func::Cos, angle.clone()),
            (false, true) => call(Func::Cosh, angle.clone()),
        };
        if whole && !(ask.nonzero)(&w) {
            return None;
        }
        let value = if whole { div(value, angle) } else { value };
        // 始まりより前の因子で割る
        let mut out = value;
        let mut j = if whole { 2 } else { 1 };
        while j < twice {
            let part = div(pow(w.clone(), n(2.0)), div(n((j * j) as f64), n(4.0)));
            let f = if up { add(n(1.0), part) } else { sub(n(1.0), part) };
            if !(ask.nonzero)(&f) {
                return None;
            }
            out = div(out, f);
            j += 2;
        }
        Some(out)
    })
}
