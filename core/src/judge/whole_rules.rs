//! 整数の文を、定理でもっと簡単な文に直す:
//!
//! | 書き方 | 直した文 |
//! |---|---|
//! | 素数 $p$ の $\varphi(p^k)$・$\sigma(p^k)$・$\tau(p^k)$・$\mu(p)$、違う素数の $\varphi(pq)$（[`at_primes`]） | $p^k-p^{k-1}$・$\frac{p^{k+1}-1}{p-1}$・$k+1$・$-1$、素数べきごとの積 |
//! | $\exists x\in\mathbb Z\ (x\equiv a\pmod m\land x\equiv b\pmod n)$（[`remainders`]） | $\gcd(m,n)\mid a-b$（中国剰余定理の、互いに素でない法への一般化） |
//! | $a\bmod n$・$\lceil x\rceil$・$\lfloor\lfloor x\rfloor/n\rfloor$・$\lfloor x+k\rfloor$（[`floors`]） | $a-n\lfloor\frac an\rfloor$・$-\lfloor-x\rfloor$・$\lfloor x/n\rfloor$・$\lfloor x\rfloor+k$ |

use std::cell::{Cell, RefCell};

use super::prime_powers::{divides, ground, Ground};
use crate::eval::Params;
use crate::exact::num::{as_int, Rat};
use crate::functions::Func;
use crate::parser::{BinOp, Chain, Expr, Formula, Rel, SetE};
use crate::textbook::chance::poly::{read as fraction, Frac, Poly};

pub(super) const AT_PRIMES: &str = "素数べきでの値 φ(p^k) = p^k − p^(k−1)、σ(p^k) = (p^(k+1) − 1)/(p − 1) などと、乗法的関数であることを使いました";
pub(super) const REMAINDERS: &str = "x ≡ a (mod m)、x ≡ b (mod n) を満たす整数 x があるのは、gcd(m, n) が a − b を割り切るとき（中国剰余定理）、で確かめました";
pub(super) const FLOORS: &str = "⌊x + k⌋ = ⌊x⌋ + k（k は整数）、⌊⌊x⌋/n⌋ = ⌊x/n⌋（n は自然数）などの規則で、両辺を同じ式に直しました";

fn num(v: f64) -> Expr {
    Expr::Num(v)
}

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

/// 素数べきの積 $p^E\cdots$ の、底と指数。ほかの文字があれば None
fn prime_power(e: &Expr, primes: &[String], out: &mut Vec<(String, Expr)>) -> Option<()> {
    match e {
        Expr::Num(v) if *v == 1.0 => Some(()),
        Expr::Var(p) if primes.contains(p) => {
            out.push((p.clone(), num(1.0)));
            Some(())
        }
        Expr::Bin(BinOp::Mul, a, b) => {
            prime_power(a, primes, out)?;
            prime_power(b, primes, out)
        }
        Expr::Bin(BinOp::Pow, a, k) => match &**a {
            Expr::Var(p) if primes.contains(p) => {
                out.push((p.clone(), (**k).clone()));
                Some(())
            }
            _ => None,
        },
        _ => None,
    }
}

/// 文の頭の ∀ の文字と範囲、中身
fn heads(f: &Formula) -> (Vec<(&String, &SetE)>, &Formula) {
    let (mut out, mut f) = (Vec::new(), f);
    while let Formula::Quant { exists: false, var, range: Some(r), body } = f {
        out.push((var, &**r));
        f = body;
    }
    (out, f)
}

/// $\varphi(n^k)=n^{k-1}\varphi(n)$（$k$ は 2 以上の数）で開き、残った $\varphi(n)$ を、$1\le t\le n$ で、$n\ge2$ なら $t<n$、$n\ge3$ なら偶数の、
/// どの自然数 $t$ でもの文に替えたもの。替えた文が真なら、元の文も真
pub(super) fn totient_powers(f: &Formula) -> Option<Formula> {
    let (letters, _) = heads(f);
    let natural: Vec<String> = letters.iter().filter(|(_, r)| ground(r) == Some(Ground::Natural)).map(|(n, _)| (*n).clone()).collect();
    let used = RefCell::new(Vec::<String>::new());
    let other = Cell::new(false);
    let fresh = |n: &str| format!("#phi{n}");
    let one = |n: &String| {
        if !used.borrow().contains(n) {
            used.borrow_mut().push(n.clone());
        }
        Expr::Var(fresh(n))
    };
    let out = f.rewrite_exprs(&|e| {
        Some(e.rewrite(&|x| {
            let Expr::Call(Func::Totient, v) = x else { return None };
            match v.as_slice() {
                [Expr::Var(n)] if natural.contains(n) => Some(one(n)),
                [Expr::Bin(BinOp::Pow, a, k)] => match (&**a, &**k) {
                    (Expr::Var(n), Expr::Num(k)) if natural.contains(n) && k.fract() == 0.0 && *k >= 2.0 => {
                        Some(bin(BinOp::Mul, bin(BinOp::Pow, Expr::Var(n.clone()), num(k - 1.0)), one(n)))
                    }
                    _ => {
                        other.set(true);
                        None
                    }
                },
                _ => {
                    other.set(true);
                    None
                }
            }
        }))
    });
    let used = used.into_inner();
    // $\varphi(2n)$ などの残る文・動く文字が多い文は、ほかの道へ
    if other.get() || used.is_empty() || used.len() > 2 {
        return None;
    }
    let chain = |exprs: Vec<Expr>, rels: Vec<Rel>| {
        let pos = vec![0; exprs.len()];
        Formula::Chain(Chain { exprs, rels, pos })
    };
    let body = {
        let mut g = &out;
        while let Formula::Quant { exists: false, body, .. } = g {
            g = body;
        }
        g.clone()
    };
    let facts = used.iter().flat_map(|n| {
        let (n, t) = (Expr::Var(n.clone()), Expr::Var(fresh(n)));
        let from = |k: f64| chain(vec![n.clone(), num(k)], vec![Rel::Ge]);
        [
            chain(vec![num(1.0), t.clone(), n.clone()], vec![Rel::Le, Rel::Le]),
            Formula::Implies(Box::new(from(2.0)), Box::new(chain(vec![t.clone(), n.clone()], vec![Rel::Lt]))),
            Formula::Implies(Box::new(from(3.0)), Box::new(chain(vec![Expr::Call(Func::Mod, vec![t, num(2.0)]), num(0.0)], vec![Rel::Eq]))),
        ]
    });
    let all = Formula::Implies(Box::new(Formula::And(facts.collect())), Box::new(body));
    let inner = used.iter().fold(all, |f, n| Formula::Quant { exists: false, var: fresh(n), range: Some(Box::new(SetE::Numbers('ℕ'))), body: Box::new(f) });
    // 元の頭（∀n∈ℕ …）を付け直す
    fn headed(f: &Formula, inner: Formula) -> Formula {
        match f {
            Formula::Quant { exists: false, var, range, body } => Formula::Quant { exists: false, var: var.clone(), range: range.clone(), body: Box::new(headed(body, inner)) },
            _ => inner,
        }
    }
    Some(headed(f, inner))
}

/// 素数の文字での乗法的関数の値を開いた文。素数の範囲は 2 以上の整数に広げる（広げた文が真なら、元の文も真）
pub(super) fn at_primes(f: &Formula, params: &Params) -> Option<Formula> {
    let (letters, body) = heads(f);
    let primes: Vec<String> = letters.iter().filter(|(_, r)| ground(r) == Some(Ground::Prime)).map(|(n, _)| (*n).clone()).collect();
    let natural: Vec<&String> = letters.iter().filter(|(_, r)| ground(r) == Some(Ground::Natural)).map(|(n, _)| *n).collect();
    if primes.is_empty() {
        return None;
    }
    // p ≠ q と分かっている組
    let apart = RefCell::new(Vec::<(String, String)>::new());
    let mut now = body;
    while let Formula::Implies(a, b) = now {
        let all = if let Formula::And(v) = &**a { v.as_slice() } else { std::slice::from_ref(&**a) };
        for g in all {
            if let Formula::Ne(Expr::Var(p), Expr::Var(q)) = g {
                apart.borrow_mut().push((p.clone(), q.clone()));
            }
        }
        now = b;
    }
    let (hit, bad) = (Cell::new(false), Cell::new(false));
    // 1 以上と分かる指数: 自然数の文字か、1 以上の数
    let positive = |k: &Expr| matches!(k, Expr::Num(v) if v.fract() == 0.0 && *v >= 1.0) || matches!(k, Expr::Var(n) if natural.contains(&n));
    let value = |f: Func, before: Option<f64>, arg: &Expr| -> Option<Expr> {
        let mut parts = Vec::new();
        prime_power(arg, &primes, &mut parts)?;
        let distinct = parts.iter().enumerate().all(|(j, a)| parts[j + 1..].iter().all(|b| apart.borrow().iter().any(|(p, q)| *p == a.0 && *q == b.0 || *p == b.0 && *q == a.0)));
        if !distinct || !parts.iter().all(|(_, k)| positive(k)) {
            return None;
        }
        let one = |p: &str, k: &Expr| -> Option<Expr> {
            let p = Expr::Var(p.into());
            let single = *k == num(1.0);
            let more = |d: f64| bin(BinOp::Add, k.clone(), num(d));
            Some(match (f, before) {
                (Func::Totient, _) if single => bin(BinOp::Sub, p, num(1.0)),
                (Func::Totient, _) => bin(BinOp::Sub, bin(BinOp::Pow, p.clone(), k.clone()), bin(BinOp::Pow, p, more(-1.0))),
                (Func::DivisorSigma, Some(0.0)) => if single { num(2.0) } else { more(1.0) },
                (Func::DivisorSigma, Some(1.0)) if single => bin(BinOp::Add, p, num(1.0)),
                (Func::DivisorSigma, Some(s)) => {
                    let base = if s == 1.0 { p } else { bin(BinOp::Pow, p, num(s)) };
                    bin(BinOp::Div, bin(BinOp::Sub, bin(BinOp::Pow, base.clone(), more(1.0)), num(1.0)), bin(BinOp::Sub, base, num(1.0)))
                }
                (Func::Moebius, _) => match k {
                    Expr::Num(v) if *v == 1.0 => num(-1.0),
                    Expr::Num(_) => num(0.0),
                    _ => return None,
                },
                _ => return None,
            })
        };
        parts.iter().map(|(p, k)| one(p, k)).collect::<Option<Vec<_>>>()?.into_iter().reduce(|a, b| bin(BinOp::Mul, a, b))
    };
    let body = body.rewrite_exprs(&|e| {
        Some(crate::expand::with_arithmetic(e, params).rewrite(&|x| {
            let Expr::Call(f @ (Func::Totient | Func::DivisorSigma | Func::Moebius), v) = x else { return None };
            let (before, arg) = match v.as_slice() {
                [a] => (None, a),
                [Expr::Num(s), a] if *s >= 0.0 && s.fract() == 0.0 => (Some(*s), a),
                _ => {
                    bad.set(true);
                    return None;
                }
            };
            match value(*f, before, arg) {
                Some(v) => {
                    hit.set(true);
                    Some(v)
                }
                None => {
                    // 素数でない所の値は残ってもよいが、素数の文字を使っていれば広げられない
                    bad.set(bad.get() || primes.iter().any(|p| arg.uses_var(p)));
                    None
                }
            }
        }))
    });
    if !hit.get() || bad.get() {
        return None;
    }
    let wide = |r: &SetE| -> SetE {
        if ground(r) != Some(Ground::Prime) {
            return r.clone();
        }
        let end = crate::parser::parse("∞").unwrap_or(Expr::Num(f64::INFINITY));
        SetE::Inter(Box::new(SetE::Numbers('ℤ')), Box::new(SetE::Interval { lo: num(2.0), hi: end, lo_open: false, hi_open: true }))
    };
    Some(letters.iter().rev().fold(body, |b, (n, r)| Formula::Quant { exists: false, var: (*n).clone(), range: Some(Box::new(wide(r))), body: Box::new(b) }))
}

/// $\prod_{p\mid n}(1-\frac1p)$ を $\frac{\varphi(n)}n$ に（オイラーの積の式）
pub(super) fn euler_product(f: &Formula, _: &Params) -> Option<Formula> {
    let hit = Cell::new(false);
    let g = f.rewrite_exprs(&|e| {
        Some(e.rewrite(&|x| {
            let Expr::Binder { op, var, args, body } = x else { return None };
            if !op.starts_with("prod") {
                return None;
            }
            let n = args.iter().find_map(|a| match a {
                Expr::Cond(c) => {
                    let parts = if let Formula::And(v) = &**c { v.clone() } else { vec![(**c).clone()] };
                    let found = divides(c).or_else(|| parts.iter().find_map(divides)).map(|(d, n)| (d.clone(), n.clone()))?;
                    (found.0 == Expr::Var(var.clone())).then_some(found.1)
                }
                _ => None,
            })?;
            let want = fraction(body, &|n| Some(Frac::of(Poly::var(n))))?;
            let p = Frac::of(Poly::var(var));
            let one = Frac::of(Poly::num(Rat::ONE));
            (want.same(&one.sub(&one.div(&p)?)?) == Some(true)).then(|| {
                hit.set(true);
                bin(BinOp::Div, Expr::Call(Func::Totient, vec![n.clone()]), n.clone())
            })
        }))
    });
    hit.get().then_some(g)
}

/// 文字の累乗 $p^{k+c}$ を $p^k\cdot p^c$ に分けると、両辺が同じ有理式になる等式か（条件は使わない）
pub(super) fn same_powers(f: &Formula, params: &Params) -> bool {
    let (_, mut body) = heads(f);
    while let Formula::Implies(_, b) = body {
        body = b;
    }
    let Formula::Chain(c) = body else { return false };
    let split = |e: &Expr| -> Option<Frac> {
        let bad = Cell::new(false);
        let e = e.rewrite(&|x| {
            let Expr::Bin(BinOp::Pow, b, k) = x else { return None };
            let mut v = Vec::new();
            k.collect_vars(&mut v);
            if v.is_empty() {
                return None;
            }
            let (Expr::Var(b), Some(k)) = (&**b, fraction(k, &|n| Some(Frac::of(Poly::var(n))))) else {
                bad.set(true);
                return None;
            };
            let d = k.1 .0.values().next().filter(|_| k.1.letters().is_empty())?.clone();
            let k = k.0.scale(&(Rat::ONE / d));
            let mut out = num(1.0);
            for (m, c) in &k.0 {
                let Some(c) = as_int(c).and_then(|c| i32::try_from(c).ok()).filter(|c| c.abs() <= 40) else {
                    bad.set(true);
                    return None;
                };
                let base = if m.is_empty() { b.clone() } else { format!("{b}^{m:?}") };
                let power = bin(BinOp::Pow, Expr::Var(base), num(f64::from(c.abs())));
                out = bin(if c < 0 { BinOp::Div } else { BinOp::Mul }, out, power);
            }
            Some(out)
        });
        if bad.get() {
            return None;
        }
        fraction(&e, &|n| (!params.contains_key(n)).then(|| Frac::of(Poly::var(n))))
    };
    let sides: Option<Vec<Frac>> = c.exprs.iter().map(split).collect();
    c.rels.iter().all(|r| *r == Rel::Eq) && sides.is_some_and(|v| v.windows(2).all(|w| w[0].same(&w[1]) == Some(true)))
}

/// 一般項で決めた数列の項を開いて [`same_powers`]。指数は自然数の文字の式で、どの番号でも 0 以上のものだけ（底が 0 でも値がある）
pub(super) fn same_terms(f: &Formula, params: &Params) -> bool {
    let (letters, body) = heads(f);
    let natural: Vec<&String> = letters.iter().filter(|(_, r)| super::recurring::first(Some(*r)).is_some_and(|k| k >= 1)).map(|(n, _)| *n).collect();
    if natural.is_empty() || !matches!(body, Formula::Chain(_)) {
        return false;
    }
    let (hit, bad) = (Cell::new(false), Cell::new(false));
    let g = f.rewrite_exprs(&|e| {
        let e = super::induction::opened(e);
        let _ = e.rewrite(&|x| {
            match x {
                Expr::Bin(BinOp::Pow, _, k) if !matches!(**k, Expr::Num(_)) => {
                    hit.set(true);
                    let fine = fraction(k, &|n| natural.iter().any(|m| *m == n).then(|| Frac::of(Poly::var(n)))).is_some_and(|p| {
                        let one = p.eval(&|_| Some(Rat::ONE));
                        p.1.letters().is_empty() && p.0 .0.iter().all(|(m, c)| m.is_empty() || *c >= Rat::ZERO) && one.is_some_and(|v| v >= Rat::ZERO)
                    });
                    bad.set(bad.get() || !fine);
                }
                // 文字の分母があれば、値の無い所がある
                Expr::Bin(BinOp::Div, _, d) if !matches!(**d, Expr::Num(_)) => bad.set(true),
                Expr::Binder { .. } | Expr::Index { .. } => bad.set(true),
                _ => {}
            }
            None
        });
        Some(e)
    });
    hit.get() && !bad.get() && same_powers(&g, params)
}

/// 余りの条件だけの $\exists x\in\mathbb Z$ を、法の最大公約数の条件に
pub(super) fn remainders(f: &Formula, _: &Params) -> Option<Formula> {
    let hit = Cell::new(false);
    fn go(f: &Formula, hit: &Cell<bool>) -> Formula {
        let all = |v: &[Formula]| v.iter().map(|g| go(g, hit)).collect::<Vec<_>>();
        let two = |a: &Formula, b: &Formula| (Box::new(go(a, hit)), Box::new(go(b, hit)));
        match f {
            Formula::Quant { exists: true, var, range: Some(r), body } if matches!(&**r, SetE::Numbers('ℤ')) => {
                if let Some(g) = solved(var, body) {
                    hit.set(true);
                    return g;
                }
                f.clone()
            }
            Formula::Quant { exists, var, range, body } => Formula::Quant { exists: *exists, var: var.clone(), range: range.clone(), body: Box::new(go(body, hit)) },
            Formula::And(v) => Formula::And(all(v)),
            Formula::Or(v) => Formula::Or(all(v)),
            Formula::Not(a) => Formula::Not(Box::new(go(a, hit))),
            Formula::Implies(a, b) => {
                let (a, b) = two(a, b);
                Formula::Implies(a, b)
            }
            Formula::Iff(a, b) => {
                let (a, b) = two(a, b);
                Formula::Iff(a, b)
            }
            f => f.clone(),
        }
    }
    let g = go(f, &hit);
    hit.get().then_some(g)
}

/// $\bigwedge_i c_ix\equiv a_i\pmod{m_i}$ を満たす整数 $x$ がある条件
fn solved(x: &str, body: &Formula) -> Option<Formula> {
    let all = match body {
        Formula::And(v) if divides(body).is_none() => v.as_slice(),
        f => std::slice::from_ref(f),
    };
    // (法, x の係数, x の無い部分)
    let parts: Vec<(Expr, i64, Expr)> = all.iter().map(|g| {
        let (m, e) = divides(g)?;
        (!m.uses_var(x)).then_some(())?;
        let (c, rest) = linear(e, x)?;
        Some((m.clone(), c, rest))
    }).collect::<Option<_>>()?;
    let zero = |m: Expr, e: Expr| Formula::Chain(Chain { exprs: vec![Expr::Call(Func::Mod, vec![e, m]), num(0.0)], rels: vec![Rel::Eq], pos: vec![0; 2] });
    let gcd = |a: Expr, b: Expr| Expr::Call(Func::Gcd, vec![a, b]);
    if let [(m, c, rest)] = parts.as_slice() {
        // cx + r ≡ 0 (mod m) ⇔ gcd(c, m) ∣ r
        return Some(if c.abs() == 1 { Formula::True } else { zero(gcd(num(c.abs() as f64), m.clone()), rest.clone()) });
    }
    if parts.iter().any(|p| p.1.abs() != 1) {
        return None;
    }
    // x ≡ −c·r
    let value = |p: &(Expr, i64, Expr)| if p.1 == 1 { Expr::Neg(Box::new(p.2.clone())) } else { p.2.clone() };
    let mut out = Vec::new();
    for (k, a) in parts.iter().enumerate() {
        for b in &parts[k + 1..] {
            out.push(zero(gcd(a.0.clone(), b.0.clone()), bin(BinOp::Sub, value(a), value(b))));
        }
    }
    Some(if out.len() == 1 { out.remove(0) } else { Formula::And(out) })
}

/// $cx+r$ の $c$（数）と $r$
fn linear(e: &Expr, x: &str) -> Option<(i64, Expr)> {
    if !e.uses_var(x) {
        return Some((0, e.clone()));
    }
    Some(match e {
        Expr::Var(_) => (1, num(0.0)),
        Expr::Neg(a) => {
            let (c, r) = linear(a, x)?;
            (-c, Expr::Neg(Box::new(r)))
        }
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            let ((c, r), (d, s)) = (linear(a, x)?, linear(b, x)?);
            (if *op == BinOp::Add { c + d } else { c - d }, bin(*op, r, s))
        }
        Expr::Bin(BinOp::Mul, a, b) => match (&**a, &**b) {
            (Expr::Num(v), e) | (e, Expr::Num(v)) if v.fract() == 0.0 && v.abs() < 1e6 => {
                let (c, r) = linear(e, x)?;
                (c * *v as i64, bin(BinOp::Mul, num(*v), r))
            }
            _ => return None,
        },
        _ => return None,
    })
}

/// 床・天井・余りの等式を、規則で同じ形に直して比べる
struct Floors<'a> {
    whole: Vec<&'a String>,
    natural: Vec<&'a String>,
    atoms: RefCell<Vec<(Frac, String)>>,
}

impl Floors<'_> {
    /// いつも整数の多項式か
    fn integral(&self, p: &Poly) -> bool {
        p.0.iter().all(|(k, c)| as_int(c).is_some() && k.keys().all(|n| n.starts_with('⌊') || self.whole.iter().any(|w| *w == n)))
    }

    fn atom(&self, u: Frac) -> Option<Poly> {
        let mut all = self.atoms.borrow_mut();
        if let Some((_, n)) = all.iter().find(|(v, _)| v.same(&u) == Some(true)) {
            return Some(Poly::var(n));
        }
        let n = format!("⌊{}", all.len());
        all.push((u, n.clone()));
        Some(Poly::var(&n))
    }

    /// $\lfloor u\rfloor$
    fn floor(&self, u: Frac) -> Option<Poly> {
        // 分母が数なら、分子の整数の項を分けて外へ
        if let Some(d) = Some(&u.1).filter(|d| d.letters().is_empty()) {
            let d = d.0.values().next()?.clone();
            let p = u.0.scale(&(Rat::ONE / d));
            let (mut out, mut left) = (Poly::num(Rat::ZERO), Poly::num(Rat::ZERO));
            for (k, c) in &p.0 {
                let t = Poly(std::collections::BTreeMap::from([(k.clone(), c.clone())]));
                if k.is_empty() {
                    // 定数は、整数の部分だけ
                    let n: crate::exact::num::Int = c.numerator().clone();
                    let m: crate::exact::num::Int = c.denominator().clone().into();
                    let mut q = &n / &m;
                    if &n % &m < crate::exact::num::Int::ZERO {
                        q -= crate::exact::num::Int::ONE;
                    }
                    out = out.add(&Poly::num(Rat::from(q.clone())));
                    left = left.add(&Poly::num(c.clone() - Rat::from(q)));
                } else if self.integral(&t) {
                    out = out.add(&t);
                } else {
                    left = left.add(&t);
                }
            }
            if left.letters().is_empty() {
                // 残りは 0 以上 1 未満の定数
                return Some(out);
            }
            return Some(out.add(&self.atom(self.inside(Frac::of(left))?)?));
        }
        self.atom(self.inside(u)?)
    }

    /// 床の中の $\frac{\lfloor v\rfloor}n$（n は自然数）は $\frac vn$
    fn inside(&self, u: Frac) -> Option<Frac> {
        let single = |p: &Poly| -> Option<(String, Rat)> {
            let (k, c) = p.0.iter().next().filter(|_| p.0.len() == 1)?;
            let (n, e) = k.iter().next().filter(|_| k.len() == 1)?;
            (*e == 1 && n.starts_with('⌊')).then(|| (n.clone(), c.clone()))
        };
        let Some((n, c)) = single(&u.0) else { return Some(u) };
        // c/d が 1/（自然数）の形か
        let natural = match (u.1.letters().as_slice(), u.1 .0.iter().next()) {
            ([], Some((_, d))) => as_int(&(d.clone() / c.clone())).is_some_and(|v| v >= crate::exact::num::Int::ONE),
            (names, Some((_, d))) => u.1 .0.len() == 1 && names.iter().all(|n| self.natural.iter().any(|m| *m == n)) && as_int(&(d.clone() / c.clone())).is_some_and(|v| v >= crate::exact::num::Int::ONE),
            _ => false,
        };
        if !natural {
            return Some(u);
        }
        let v = self.atoms.borrow().iter().find(|(_, m)| *m == n).map(|(v, _)| v.clone())?;
        v.mul(&Frac(Poly::num(c), u.1))
    }

    fn read(&self, e: &Expr) -> Option<Frac> {
        // 床・余りを、中から順に新しい文字へ
        let failed = Cell::new(false);
        let plain = e.rewrite(&|x| {
            let Expr::Call(f @ (Func::Floor | Func::Ceil | Func::Mod), v) = x else { return None };
            let out = (|| {
                let u = self.read(&v[0])?;
                Some(match f {
                    Func::Floor => Frac::of(self.floor(u)?),
                    Func::Ceil => Frac::of(self.floor(u.neg())?.scale(&-Rat::ONE)),
                    _ => {
                        let m = self.read(&v[1])?;
                        let q = Frac::of(self.floor(u.div(&m)?)?);
                        u.sub(&m.mul(&q)?)?
                    }
                })
            })();
            match out {
                Some(p) => Some(expression(&p)),
                None => {
                    failed.set(true);
                    None
                }
            }
        });
        if failed.get() {
            return None;
        }
        fraction(&plain, &|n| Some(Frac::of(Poly::var(n))))
    }
}

/// 比を式に戻す
fn expression(f: &Frac) -> Expr {
    let poly = |p: &Poly| {
        p.0.iter().map(|(k, c)| {
            let n: f64 = c.numerator().to_string().parse().unwrap_or(f64::NAN);
            let d: f64 = c.denominator().to_string().parse().unwrap_or(f64::NAN);
            let c = if d == 1.0 { num(n) } else { bin(BinOp::Div, num(n), num(d)) };
            k.iter().fold(c, |t, (n, e)| bin(BinOp::Mul, t, if *e == 1 { Expr::Var(n.clone()) } else { bin(BinOp::Pow, Expr::Var(n.clone()), num(f64::from(*e))) }))
        }).reduce(|a, b| bin(BinOp::Add, a, b)).unwrap_or(num(0.0))
    };
    if f.1 == Poly::num(Rat::ONE) { poly(&f.0) } else { bin(BinOp::Div, poly(&f.0), poly(&f.1)) }
}

/// 床・天井・余りの等式が、どの値でも成り立つと示せれば真、分数を入れて違えば偽と反例
pub(super) fn floors(f: &Formula, params: &Params) -> Option<(bool, Vec<(String, String)>)> {
    let (letters, body) = heads(f);
    let Formula::Chain(c) = body else { return None };
    if c.rels.iter().any(|r| *r != Rel::Eq) || letters.len() > 4 {
        return None;
    }
    let found = Cell::new(false);
    c.exprs.iter().for_each(|e| {
        let _ = e.rewrite(&|x| {
            found.set(found.get() || matches!(x, Expr::Call(Func::Floor | Func::Ceil, _)));
            None
        });
    });
    let mut free = Vec::new();
    c.exprs.iter().for_each(|e| e.collect_vars(&mut free));
    if !found.get() || free.iter().any(|n| params.contains_key(n) || !letters.iter().any(|(m, _)| *m == n)) || !letters.iter().all(|(_, r)| ground(r).is_some() || matches!(r, SetE::Numbers('ℝ'))) {
        return None;
    }
    let pick = |g: &dyn Fn(&SetE) -> bool| letters.iter().filter(|(_, r)| g(r)).map(|(n, _)| *n).collect::<Vec<_>>();
    let r = Floors {
        whole: pick(&|r| ground(r).is_some()),
        natural: pick(&|r| matches!(ground(r), Some(Ground::Natural | Ground::Prime))),
        atoms: RefCell::new(Vec::new()),
    };
    let sides: Option<Vec<Frac>> = c.exprs.iter().map(|e| r.read(e)).collect();
    if sides.is_some_and(|v| v.windows(2).all(|w| w[0].same(&w[1]) == Some(true))) {
        return Some((true, Vec::new()));
    }
    let letters: Vec<(String, Option<Ground>)> = letters.iter().map(|(n, r)| ((*n).clone(), ground(r))).collect();
    super::small_cases::between(&letters, body, params).map(|at| (false, at))
}
