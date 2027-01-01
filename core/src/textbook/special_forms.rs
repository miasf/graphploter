//! 特殊関数になる積分・級数・$n$ 回の導関数の表（[`super::special_rules`] が使う）。中身を因数に分けて形を見るので、項の順・係数・文字の名前によらない。
//!
//! | 形 | 値 |
//! |---|---|
//! | $\int_0^\infty\frac{x^{s-1}}{e^x\mp1}dx$ | $\Gamma(s)\zeta(s)$・$\Gamma(s)\eta(s)$ |
//! | $\int_0^1x^a(1-x)^bdx$・$\int_0^\infty\frac{x^a}{(1+x)^c}dx$・$\int_0^{\pi/2}\sin^a\theta\cos^b\theta\,d\theta$ | ガンマ関数の比 |
//! | $\int_0^{\pi/2}(1-m\sin^2\theta)^{\mp1/2}d\theta$ | 完全楕円積分 $K$・$E$ |
//! | $\int_0^xe^{-t^2}dt$・$\int_0^x\frac{\sin t}tdt$・$\int_0^\pi\cos(n\theta-x\sin\theta)d\theta$ | $\operatorname{erf}$・$\operatorname{Si}$・$J_n$ |
//! | 直交する多項式の積の積分 | $c_n\delta_{mn}$ |
//! | $\sum_kk^{-s}$・$\sum_k(-1)^{k-1}k^{-s}$・$\prod_p(1-p^{-s})^{-1}$ | $\zeta$・$\eta$ |
//! | $\sum_k\frac{(-1)^k}{k!\,\Gamma(k+\nu+1)}\left(\frac x2\right)^{2k+\nu}$ | $J_\nu(x)$（隣り合う項の比で見分ける） |
//! | $\sum_nP_n(x)t^n$・$\sum_n\frac{H_n(x)}{n!}t^n$・$\sum_{n\in\mathbb Z}J_n(x)t^n$ など | 母関数 |
//! | $\frac{d^n}{dx^n}(x^2-1)^n$・$\frac{d^n}{dx^n}e^{-x^2}$・$\frac{d^n}{dx^n}(x^ne^{-x})$ | $P_n$・$H_n$・$L_n$（ロドリゲスの公式） |
//!
//! 値は、積分・級数が収束する所で成り立つ

use super::special_rules::{add, call, div, mul, neg, num, pow, sub, Rules};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};

/// 因数: 底と指数
type Factor = (Expr, Expr);

fn pi() -> Expr {
    Expr::Const(Constant::Pi)
}

fn e_to(k: Expr) -> Expr {
    pow(&Expr::Const(Constant::E), &k)
}

/// 積を、底と指数の並びに（$e^{\cdot}$ は底 $e$ にまとめる）
fn split(e: &Expr, k: &Expr, out: &mut Vec<Factor>) {
    match e {
        Expr::Num(v) if *v == 1.0 => {}
        Expr::Neg(a) => {
            out.push((num(-1.0), k.clone()));
            split(a, k, out);
        }
        Expr::Bin(BinOp::Mul, a, b) => {
            split(a, k, out);
            split(b, k, out);
        }
        Expr::Bin(BinOp::Div, a, b) => {
            split(a, k, out);
            split(b, &neg(k), out);
        }
        Expr::Bin(BinOp::Pow, a, p) => split(a, &mul(k, p), out),
        Expr::Call(Func::Exp, v) => out.push((Expr::Const(Constant::E), mul(k, &v[0]))),
        Expr::Call(Func::Sqrt, v) => split(&v[0], &mul(k, &num(0.5)), out),
        _ => out.push((e.clone(), k.clone())),
    }
}

fn join(v: &[Factor]) -> Expr {
    v.iter().fold(num(1.0), |s, (b, k)| mul(&s, &pow(b, k)))
}

struct Product {
    /// 積分・和の文字の無い因数
    outside: Vec<Factor>,
    inside: Vec<Factor>,
}

fn product(e: &Expr, x: &str) -> Product {
    let mut all = Vec::new();
    split(e, &num(1.0), &mut all);
    let (inside, outside) = all.into_iter().partition(|(b, k)| b.uses_var(x) || k.uses_var(x));
    Product { outside, inside }
}

impl Product {
    /// 底が `b` の因数を全部取り、指数の和を返す
    fn take(&mut self, r: &Rules, b: &Expr) -> Expr {
        let mut sum = num(0.0);
        self.inside.retain(|(c, k)| {
            let hit = r.same(c, b);
            if hit {
                sum = add(&sum, k);
            }
            !hit
        });
        sum
    }

    fn scaled(&self, v: Expr) -> Expr {
        mul(&join(&self.outside), &v)
    }
}

fn gamma(u: Expr) -> Expr {
    call(Func::Gamma, vec![u])
}

fn beta(a: Expr, b: Expr) -> Expr {
    div(&mul(&gamma(a.clone()), &gamma(b.clone())), &gamma(add(&a, &b)))
}

/// 直交する多項式 $F_m(x)$
fn polynomial(e: &Expr, x: &str) -> Option<(Func, Expr)> {
    match e {
        Expr::Call(f @ (Func::LegendreP | Func::HermiteH | Func::LaguerreL | Func::ChebyshevT | Func::ChebyshevU), v) if v.len() == 2 && matches!(&v[1], Expr::Var(n) if n == x) && !v[0].uses_var(x) => Some((*f, v[0].clone())),
        _ => None,
    }
}

pub(super) fn integral(r: &Rules, x: &str, lo: &Expr, hi: &Expr, body: &Expr) -> Option<Expr> {
    let var = Expr::Var(x.into());
    let half = num(0.5);
    let (from, to) = (lo.infinity_sign(), hi.infinity_sign());
    let zero = from.is_none() && r.same(lo, &num(0.0));
    let at = |v: &Expr| to.is_none() && r.same(hi, v);
    let sin = call(Func::Sin, vec![var.clone()]);
    let cos = call(Func::Cos, vec![var.clone()]);

    // 直交性
    if let Some(v) = orthogonal(r, x, (lo, hi), body) {
        return Some(v);
    }
    // ∫_0^∞ erfc(ax)dx・∫_0^∞ J_n(ax)dx・∫_0^∞ e^{-ax}J_0(bx)dx
    if zero && to == Some(1) {
        let mut q = product(body, x);
        let scale = |u: &Expr| {
            let a = crate::bound::put(u, x, &num(1.0));
            r.same(u, &mul(&a, &var)).then_some(a)
        };
        let held = q.inside.iter().position(|(b, k)| matches!(b, Expr::Call(Func::Erfc | Func::BesselJ, _)) && r.same(k, &num(1.0)));
        if let Some(j) = held {
            let (Expr::Call(f, v), _) = q.inside.remove(j) else { return None };
            let a = scale(v.last()?)?;
            let plain = q.inside.is_empty();
            return match (f, v.as_slice(), q.inside.as_slice()) {
                (Func::Erfc, _, _) if plain => Some(q.scaled(div(&num(1.0), &mul(&a, &call(Func::Sqrt, vec![pi()]))))),
                (Func::BesselJ, [n, _], _) if plain && !n.uses_var(x) => Some(q.scaled(div(&num(1.0), &a))),
                (Func::BesselJ, [n, _], [(Expr::Const(Constant::E), k)]) if r.same(n, &num(0.0)) => {
                    let b = scale(&neg(k))?;
                    Some(q.scaled(div(&num(1.0), &call(Func::Sqrt, vec![add(&pow(&a, &num(2.0)), &pow(&b, &num(2.0)))]))))
                }
                _ => None,
            };
        }
    }
    let mut p = product(body, x);
    if zero && to == Some(1) {
        let s = add(&p.take(r, &var), &num(1.0));
        let grown = e_to(var.clone());
        for (sign, f) in [(-1.0, Func::Zeta), (1.0, Func::Eta)] {
            let mut q = Product { outside: p.outside.clone(), inside: p.inside.clone() };
            let k = q.take(r, &add(&grown, &num(sign)));
            if q.inside.is_empty() && r.same(&k, &num(-1.0)) {
                return Some(p.scaled(mul(&gamma(s.clone()), &call(f, vec![s]))));
            }
        }
        let k = p.take(r, &add(&num(1.0), &var));
        if p.inside.is_empty() && !matches!(k, Expr::Num(v) if v == 0.0) {
            // x^{s-1}(1+x)^{-c}
            return Some(p.scaled(beta(s.clone(), sub(&neg(&k), &s))));
        }
        return None;
    }
    if zero && at(&num(1.0)) {
        let s = add(&p.take(r, &var), &num(1.0));
        let t = add(&p.take(r, &sub(&num(1.0), &var)), &num(1.0));
        return p.inside.is_empty().then(|| p.scaled(beta(s, t)));
    }
    if zero && at(&div(&pi(), &num(2.0))) {
        // 楕円積分
        if let [(b, k)] = p.inside.as_slice() {
            let root = [(-0.5, Func::EllipticK), (0.5, Func::EllipticE)].into_iter().find(|(v, _)| r.same(k, &num(*v)));
            if let Some((_, f)) = root {
                // 1 − m sin²θ・1 − m cos²θ
                let m = sub(&num(1.0), &crate::bound::put(b, x, &div(&pi(), &num(2.0))));
                let (at_zero, at_end) = (crate::bound::put(b, x, &num(0.0)), sub(&num(1.0), &m));
                let (m, wave) = if r.same(&at_zero, &num(1.0)) { (m, &sin) } else if r.same(&at_end, &num(1.0)) { (sub(&num(1.0), &at_zero), &cos) } else { return None };
                let want = sub(&num(1.0), &mul(&m, &pow(wave, &num(2.0))));
                return r.same(b, &want).then(|| p.scaled(call(f, vec![m])));
            }
        }
        let a = p.take(r, &sin);
        let b = p.take(r, &cos);
        let up = |k: &Expr| mul(&half, &add(k, &num(1.0)));
        return p.inside.is_empty().then(|| p.scaled(mul(&half, &beta(up(&a), up(&b)))));
    }
    if zero && at(&pi()) {
        if let [(Expr::Call(Func::Cos, v), k)] = p.inside.as_slice() {
            if r.same(k, &num(1.0)) {
                // cos(nθ − z sin θ)・cos(z cos θ)
                let u = &v[0];
                for (wave, place) in [(&sin, div(&pi(), &num(2.0))), (&cos, num(0.0))] {
                    for s in [1.0, -1.0] {
                        // u = s(nθ − z·波)
                        let of = |v: &Expr| mul(&num(s), &crate::bound::put(u, x, v));
                        let n = if wave == &sin { r.tidy(&div(&of(&pi()), &pi())) } else { num(0.0) };
                        let z = r.tidy(&sub(&mul(&n, &place), &of(&place)));
                        let want = sub(&mul(&n, &var), &mul(&z, wave));
                        if !z.uses_var(x) && r.same(&mul(&num(s), u), &want) && (r.whole(&n)) {
                            return Some(p.scaled(mul(&pi(), &call(Func::BesselJ, vec![n, z]))));
                        }
                    }
                }
            }
        }
        let a = p.take(r, &sin);
        return p.inside.is_empty().then(|| p.scaled(beta(mul(&half, &add(&a, &num(1.0))), half.clone())));
    }
    // 端が動く積分
    let square = pow(&var, &num(2.0));
    if let [(Expr::Const(Constant::E), k)] = p.inside.as_slice() {
        if r.same(k, &neg(&square)) {
            let c = div(&call(Func::Sqrt, vec![pi()]), &num(2.0));
            let whole = |v: &Expr, sign: Option<i32>| match sign {
                Some(s) => num(f64::from(s)),
                None => call(Func::Erf, vec![v.clone()]),
            };
            return Some(p.scaled(mul(&c, &sub(&whole(hi, to), &whole(lo, from)))));
        }
    }
    if let [(Expr::Call(Func::Sin, v), k), (b, j)] | [(b, j), (Expr::Call(Func::Sin, v), k)] = p.inside.as_slice() {
        if zero && v[0] == var && *b == var && r.same(k, &num(1.0)) && r.same(j, &num(-1.0)) && to.is_none() {
            return Some(p.scaled(call(Func::SinInt, vec![hi.clone()])));
        }
    }
    None
}

fn orthogonal(r: &Rules, x: &str, (lo, hi): (&Expr, &Expr), body: &Expr) -> Option<Expr> {
    let var = Expr::Var(x.into());
    let mut p = product(body, x);
    let mut found: Vec<(Func, Expr)> = Vec::new();
    p.inside.retain(|(b, k)| {
        let times = match k { Expr::Num(v) if *v == 1.0 || *v == 2.0 => *v as usize, _ => 0 };
        match polynomial(b, x).filter(|_| times > 0) {
            Some(f) => {
                found.extend(vec![f; times]);
                false
            }
            None => true,
        }
    });
    let [(f, m), (g, n)] = found.as_slice() else { return None };
    if f != g || !r.whole(m) || !r.whole(n) {
        return None;
    }
    let (from, to) = (lo.infinity_sign(), hi.infinity_sign());
    let unit = || from.is_none() && to.is_none() && r.same(lo, &num(-1.0)) && r.same(hi, &num(1.0));
    let weight = |want: &Expr| r.same(&join(&p.inside), want);
    let factorial = gamma(add(n, &num(1.0)));
    let (fits, value) = match f {
        Func::LegendreP => (unit() && p.inside.is_empty(), div(&num(2.0), &add(&mul(&num(2.0), n), &num(1.0)))),
        Func::HermiteH => (from == Some(-1) && to == Some(1) && weight(&e_to(neg(&pow(&var, &num(2.0))))), mul(&mul(&pow(&num(2.0), n), &factorial), &call(Func::Sqrt, vec![pi()]))),
        Func::LaguerreL => (from.is_none() && r.same(lo, &num(0.0)) && to == Some(1) && weight(&e_to(neg(&var))), num(1.0)),
        Func::ChebyshevU => (unit() && weight(&call(Func::Sqrt, vec![sub(&num(1.0), &pow(&var, &num(2.0)))])), div(&pi(), &num(2.0))),
        // T_0 だけ π
        Func::ChebyshevT => (unit() && weight(&pow(&sub(&num(1.0), &pow(&var, &num(2.0))), &num(-0.5))) && matches!(n, Expr::Num(v) if *v > 0.0), div(&pi(), &num(2.0))),
        _ => return None,
    };
    let same = if m == n { num(1.0) } else { crate::discrete::kronecker::node(m.clone(), n.clone()) };
    fits.then(|| p.scaled(mul(&value, &same)))
}

/// 級数 $\sum_{k=lo}^\infty$（`lo` が無ければ整数の全体）
pub(super) fn series(r: &Rules, k: &str, lo: &Expr, body: &Expr) -> Option<Expr> {
    let var = Expr::Var(k.into());
    let mut p = product(body, k);
    let start = |v: f64| lo.infinity_sign().is_none() && r.same(lo, &num(v));
    // 母関数 Σ F_n(x) t^n
    let held = p.inside.iter().position(|(b, e)| matches!(b, Expr::Call(Func::LegendreP | Func::HermiteH | Func::LaguerreL | Func::ChebyshevT | Func::ChebyshevU | Func::BesselJ, v) if v[0] == var) && matches!(e, Expr::Num(v) if *v == 1.0));
    if let Some(j) = held {
        let (Expr::Call(f, v), _) = p.inside.remove(j) else { return None };
        let x = v[1].clone();
        let over = p.take(r, &gamma(add(&var, &num(1.0))));
        // 残りは t^n
        let t = crate::bound::put(&join(&p.inside), k, &num(1.0));
        if x.uses_var(k) || !p.inside.iter().all(|(b, e)| !b.uses_var(k) && r.same(e, &mul(&var, &crate::bound::put(e, k, &num(1.0))))) {
            return None;
        }
        let plain = matches!(over, Expr::Num(v) if v == 0.0);
        let bottom = add(&sub(&num(1.0), &mul(&num(2.0), &mul(&x, &t))), &pow(&t, &num(2.0)));
        let value = match f {
            Func::LegendreP if plain && start(0.0) => div(&num(1.0), &call(Func::Sqrt, vec![bottom])),
            Func::ChebyshevU if plain && start(0.0) => div(&num(1.0), &bottom),
            Func::ChebyshevT if plain && start(0.0) => div(&sub(&num(1.0), &mul(&x, &t)), &bottom),
            Func::LaguerreL if plain && start(0.0) => div(&e_to(neg(&div(&mul(&x, &t), &sub(&num(1.0), &t)))), &sub(&num(1.0), &t)),
            Func::HermiteH if r.same(&over, &num(-1.0)) && start(0.0) => e_to(sub(&mul(&num(2.0), &mul(&x, &t)), &pow(&t, &num(2.0)))),
            Func::BesselJ if plain && lo.infinity_sign() == Some(-1) => e_to(mul(&div(&x, &num(2.0)), &sub(&t, &div(&num(1.0), &t)))),
            _ => return None,
        };
        return Some(p.scaled(value));
    }
    // Σ k^{-s}・Σ (−1)^{k−1} k^{-s}
    if start(1.0) && !matches!(body, Expr::Num(_)) {
        let mut q = Product { outside: p.outside.clone(), inside: p.inside.clone() };
        let s = neg(&q.take(r, &var));
        if !s.uses_var(k) && !matches!(s, Expr::Num(_)) {
            if q.inside.is_empty() {
                return Some(q.scaled(call(Func::Zeta, vec![s])));
            }
            let sign = join(&q.inside);
            if [1.0, 2.0, 3.0].iter().all(|j| r.same(&crate::bound::put(&sign, k, &num(*j)), &num(if j % 2.0 == 1.0 { 1.0 } else { -1.0 }))) && q.inside.iter().all(|(b, _)| r.same(b, &num(-1.0))) {
                return Some(q.scaled(call(Func::Eta, vec![s])));
            }
            if q.inside.iter().all(|(b, _)| r.same(b, &num(-1.0))) && [1.0, 2.0, 3.0].iter().all(|j| r.same(&crate::bound::put(&sign, k, &num(*j)), &num(if j % 2.0 == 1.0 { -1.0 } else { 1.0 }))) {
                return Some(q.scaled(neg(&call(Func::Eta, vec![s]))));
            }
        }
    }
    // J_ν: 隣り合う項の比 −(x/2)²/((k+1)(k+ν+1))
    if start(0.0) {
        let mut letters = Vec::new();
        body.collect_vars(&mut letters);
        letters.retain(|n| n != k);
        let orders: Vec<Expr> = letters.iter().filter(|n| matches!(n.as_str(), "n" | "m" | "nu" | "alpha")).map(|n| Expr::Var(n.clone())).chain((0..4).map(|v| num(f64::from(v)))).collect();
        let at = |e: &Expr| crate::bound::put(body, k, e);
        let first = at(&num(0.0));
        // 隣の項との比（同じ底の指数を引く）
        let ratio = {
            let mut all = Vec::new();
            split(&at(&add(&var, &num(1.0))), &num(1.0), &mut all);
            split(body, &num(-1.0), &mut all);
            let mut merged: Vec<Factor> = Vec::new();
            for (b, k) in all {
                match merged.iter_mut().find(|m| m.0 == b) {
                    Some(m) => m.1 = add(&m.1, &k),
                    None => merged.push((b, k)),
                }
            }
            merged.iter().fold(num(1.0), |s, (b, k)| mul(&s, &pow(b, &r.tidy(k))))
        };
        let one = add(&var, &num(1.0));
        for x in letters.iter().filter(|n| matches!(n.as_str(), "x" | "z" | "t" | "r" | "s" | "u" | "a")) {
            let x = Expr::Var(x.clone());
            let z = div(&pow(&x, &num(2.0)), &num(4.0));
            for (sign, f) in [(-1.0, Func::BesselJ), (1.0, Func::BesselI)] {
                for nu in &orders {
                    // c_{k+1}(k+1)(k+ν+1) = ∓z c_k
                    let gap = sub(&mul(&ratio, &mul(&one, &add(&one, nu))), &mul(&num(sign), &z));
                    if !r.reduced(&gap) {
                        continue;
                    }
                    let base = div(&pow(&div(&x, &num(2.0)), nu), &gamma(add(nu, &num(1.0))));
                    return Some(mul(&div(&first, &base), &call(f, vec![nu.clone(), x])));
                }
            }
        }
    }
    None
}

/// 素数の上の積 $\prod_p\frac1{1-p^{-s}}$
pub(super) fn primes(r: &Rules, p: &str, body: &Expr) -> Option<Expr> {
    let mut s = None;
    let mut all = Vec::new();
    split(body, &num(1.0), &mut all);
    for (b, k) in &all {
        let one = sub(&num(1.0), b);
        let mut q = product(&r.tidy(&one), p);
        let e = neg(&q.take(r, &Expr::Var(p.into())));
        if !q.inside.is_empty() || e.uses_var(p) || !r.same(&join(&q.outside), &num(1.0)) || s.is_some() {
            return None;
        }
        s = Some(pow(&call(Func::Zeta, vec![e]), &neg(k)));
    }
    s
}

/// $\frac{d^n}{dx^n}$ の、$n$ が文字のとき
pub(super) fn rodrigues(r: &Rules, x: &str, n: &Expr, body: &Expr) -> Option<Expr> {
    let var = Expr::Var(x.into());
    let p = product(body, x);
    let inside = join(&p.inside);
    let square = pow(&var, &num(2.0));
    let sign = pow(&num(-1.0), n);
    let factorial = gamma(add(n, &num(1.0)));
    let of = |f: Func| call(f, vec![n.clone(), var.clone()]);
    let scale = mul(&pow(&num(2.0), n), &factorial);
    let table = [
        (pow(&sub(&square, &num(1.0)), n), mul(&scale, &of(Func::LegendreP))),
        (pow(&sub(&num(1.0), &square), n), mul(&mul(&sign, &scale), &of(Func::LegendreP))),
        (e_to(neg(&square)), mul(&mul(&sign, &e_to(neg(&square))), &of(Func::HermiteH))),
        (mul(&pow(&var, n), &e_to(neg(&var))), mul(&mul(&factorial, &e_to(neg(&var))), &of(Func::LaguerreL))),
    ];
    table.into_iter().find(|(b, _)| r.same(&inside, b)).map(|(_, v)| p.scaled(v))
}
