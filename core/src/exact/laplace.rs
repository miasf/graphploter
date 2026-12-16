//! ラプラス変換と逆変換（計画 `docs/plan-exact-areas.md` の OD1）。行 `@laplace(t) f`・`@ilaplace(s) F`
//! （LaTeX は $\mathcal L\left[f\right]$・$\mathcal L^{-1}\left[F\right]$）。
//!
//! - **変換**: f を「定数 × $t^q$ × 指数多項式」の項に分け（[`super::ode_linear::factor_exppoly`]）、
//!   $\mathcal L\left[t^k e^{\lambda t}\right] = \frac{k!}{(s-\lambda)^{k+1}}$・$\mathcal L\left[t^q\right] = \frac{\Gamma(q+1)}{s^{q+1}}$。
//!   指数の組（と重複度）が同じ項は 1 つの分数にまとめ、指数の中心 $a$（実部の平均）で $u = s - a$ の形にする
//!   （移動定理の形 $\frac{s+2}{(s+2)^2+9}$）
//! - **逆変換**: F が s の真の有理関数なら、分母を特性多項式とする同次の線形微分方程式の解。初期値
//!   $f^{(k)}(0)$ は F の ∞ での展開 $F = \sum_k f^{(k)}(0)/s^{k+1}$ の係数（[`super::ode_linear::char_units`]。
//!   実数の根の組 $\pm c$ は $\cosh$・$\sinh$ にまとめる）
//!
//! 照らし合わせ: どちらも $\int_0^\infty e^{-st}f(t)\,dt$ を今の道の数値積分で 3 点（収束の境の右）。
//! 逆変換は、答えを変換し直して記号で同じかも確かめる（変換できる形のとき）

use super::algebraic::QRad;
use super::num::{self, Int, Rat};
use super::ode_linear::{self as ol, ExpPoly, Root, Unit, G};
use super::poly::{self, Poly};
use super::term::{add, call, div, mul, pow, split_coeff, sub, Atom, Term};
use super::zero_test::{self, Verdict};
use super::{latex, Budget, Outcome, Report, Stop};
use crate::functions::Func;
use crate::parser::Expr;

fn nf(s: impl Into<String>) -> Stop {
    Stop::NotFound(s.into())
}

fn rat(n: i64) -> Rat {
    Rat::from(Int::from(n))
}

fn fact(n: usize) -> Rat {
    (1..=n).fold(Rat::ONE, |a, k| a * rat(k as i64))
}

fn has(t: &Term, x: &str) -> bool {
    super::integrate::has(t, x)
}

/// ヘヴィサイド関数・デルタ関数を含むか
pub(crate) fn has_step(t: &Term) -> bool {
    match t {
        Term::Fn(Func::Heaviside | Func::Dirac, _) => true,
        Term::Num(_) | Term::Atom(_) | Term::Sym(_) => false,
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) | Term::Tuple(v) | Term::List(v) | Term::Matrix(_, _, v) => v.iter().any(has_step),
        Term::Pow(b, e) => has_step(b) || has_step(e),
    }
}

/// デルタ関数を含むか
fn has_dirac(t: &Term) -> bool {
    match t {
        Term::Fn(Func::Dirac, _) => true,
        Term::Num(_) | Term::Atom(_) | Term::Sym(_) => false,
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) | Term::Tuple(v) | Term::List(v) | Term::Matrix(_, _, v) => v.iter().any(has_dirac),
        Term::Pow(b, e) => has_dirac(b) || has_dirac(e),
    }
}

// ---------------------------------------------------------------- ガウスの有理数の多項式（低い次数から）

fn gp_mul(a: &[G], b: &[G]) -> Vec<G> {
    let mut out = vec![G::zero(); a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            out[i + j] = out[i + j].add(&x.mul(y));
        }
    }
    out
}

fn gp_add(a: &[G], b: &[G]) -> Vec<G> {
    let n = a.len().max(b.len());
    (0..n).map(|i| a.get(i).cloned().unwrap_or_else(G::zero).add(&b.get(i).cloned().unwrap_or_else(G::zero))).collect()
}

/// $(u - \mu)^m$
fn gp_linear_pow(mu: &G, m: usize) -> Vec<G> {
    let mut acc = vec![G::one()];
    for _ in 0..m {
        acc = gp_mul(&acc, &[mu.neg(), G::one()]);
    }
    acc
}

/// 実数の係数なら有理数の多項式に
fn gp_real(a: &[G]) -> Option<Poly> {
    a.iter().all(|g| g.im.is_zero()).then(|| Poly::new(a.iter().map(|g| g.re.clone()).collect()))
}

// ---------------------------------------------------------------- 変換

/// 変換の項: 定数 × $t^{q}$（q は整数でない有理数。整数なら 0）× 指数多項式
struct Piece {
    konst: Term,
    frac: Rat,
    ep: ExpPoly,
}

/// f を項に分ける（書けなければ None）
fn pieces(f: &Term, t: &str) -> Option<Vec<Piece>> {
    let e = super::commands::expand(f);
    let terms = match &e {
        Term::Add(v) => v.clone(),
        o => vec![o.clone()],
    };
    let ts = Term::Sym(t.into());
    let mut out = Vec::new();
    for term in terms {
        if term.is_zero() {
            continue;
        }
        let (q, rest) = split_coeff(&term);
        let fs = match &rest {
            Term::Mul(v) => v.clone(),
            o => vec![o.clone()],
        };
        let mut konst = vec![Term::Num(q)];
        let mut frac = Rat::ZERO;
        let mut ep = ExpPoly::one();
        for g in fs {
            if g.is_one() {
                continue;
            }
            if !has(&g, t) {
                konst.push(g);
                continue;
            }
            if let Term::Pow(b, e) = &g {
                if **b == ts {
                    if let Some(r) = e.as_rat() {
                        if num::as_int(r).is_none() {
                            frac = frac + r;
                            continue;
                        }
                    }
                }
            }
            let (p, c) = ol::factor_exppoly(&g, t, false)?;
            if let Some(c) = c {
                konst.push(c);
            }
            ep = ep.mul(&p);
        }
        out.push(Piece { konst: mul(konst), frac, ep });
    }
    Some(out)
}

/// 変換の結果: F と収束の境（指数の実部の最大）
pub(crate) struct Transform {
    pub value: Term,
    pub sigma: Rat,
}

/// $\Gamma(p)$（p > 0 の有理数。半整数は $\sqrt\pi$ の式に）
fn gamma_of(p: &Rat) -> Term {
    if let Some(n) = num::as_int(p).and_then(|n| i64::try_from(&n).ok()) {
        return Term::Num(fact((n - 1).max(0) as usize));
    }
    let twice = p.clone() * rat(2);
    if let Some(m) = num::as_int(&twice).and_then(|n| i64::try_from(&n).ok()) {
        // Γ(n + 1/2) = (2n)! √π / (4^n n!)
        let n = ((m - 1) / 2) as usize;
        let c = fact(2 * n) / (fact(n) * (0..n).fold(Rat::ONE, |a, _| a * rat(4)));
        return mul(vec![Term::Num(c), pow(Term::Atom(Atom::Pi), Term::rat(1, 2))]);
    }
    call(Func::Gamma, vec![Term::Num(p.clone())])
}

/// $u = s - a$ の式
fn shifted_var(s: &str, a: &Rat) -> Term {
    if a.is_zero() {
        Term::Sym(s.into())
    } else {
        add(vec![Term::Sym(s.into()), Term::Num(-a.clone())])
    }
}

/// 有理数の係数の多項式 P(u) の式（u は式で、展開しない）
fn poly_in(p: &Poly, u: &Term) -> Term {
    add(p.0.iter().enumerate().filter(|(_, c)| !c.is_zero()).map(|(k, c)| mul(vec![Term::Num(c.clone()), pow(u.clone(), Term::int(k as i64))])).collect())
}

/// 指数の組（中心 a からのずれ μ と重複度）が同じ項のまとまり 1 つを、$\frac{N(u)}{D(u)}$（$u = s - a$）の式に
fn group_term(s: &str, a: &Rat, mus: &[(G, usize)], parts: &[(Term, Vec<G>)]) -> Option<Term> {
    // D(u) = Π (u − μ)^m
    let mut d = vec![G::one()];
    for (mu, m) in mus {
        d = gp_mul(&d, &gp_linear_pow(mu, *m));
    }
    let dq = gp_real(&d)?;
    // 定数の式ごとの分子（有理数の多項式）
    let mut nums: Vec<(Term, Poly)> = Vec::new();
    for (k, n) in parts {
        let nq = gp_real(n)?;
        match nums.iter_mut().find(|e| e.0 == *k) {
            Some(e) => e.1 = e.1.add(&nq),
            None => nums.push((k.clone(), nq)),
        }
    }
    nums.retain(|e| !e.1.is_zero());
    if nums.is_empty() {
        return Some(Term::zero());
    }
    // 共通の約分
    let mut g = dq.clone();
    for (_, n) in &nums {
        g = poly::gcd(&g, n);
    }
    let (dq, nums): (Poly, Vec<(Term, Poly)>) = if g.deg() > 0 {
        (dq.divrem(&g).0, nums.iter().map(|(k, n)| (k.clone(), n.divrem(&g).0)).collect())
    } else {
        (dq, nums)
    };
    let lc = dq.lc();
    let dq = dq.monic();
    let nums: Vec<(Term, Poly)> = nums.into_iter().map(|(k, n)| (k, n.scale(&(Rat::ONE / lc.clone())))).collect();
    let u = shifted_var(s, a);
    // 分母: μ の組ごとの因子（0 → u、±c → u² − c²、共役 → u² − 2αu + |μ|²）の重複度を、約分の後の D で数える
    let mut cands: Vec<Poly> = Vec::new();
    let mut used = vec![false; mus.len()];
    for i in 0..mus.len() {
        if used[i] {
            continue;
        }
        used[i] = true;
        let mu = &mus[i].0;
        let partner = (0..mus.len()).find(|&j| !used[j] && ((mus[j].0 == mu.conj() && !mu.im.is_zero()) || (mus[j].0 == mu.neg() && mu.im.is_zero() && !mu.re.is_zero())));
        let f = match partner {
            Some(j) => {
                used[j] = true;
                gp_real(&gp_mul(&gp_linear_pow(mu, 1), &gp_linear_pow(&mus[j].0, 1)))?
            }
            None => gp_real(&gp_linear_pow(mu, 1))?,
        };
        cands.push(f);
    }
    let mut rest = dq.clone();
    let mut den_parts = Vec::new();
    for c in &cands {
        let mut m = 0;
        loop {
            let (q, r) = rest.divrem(c);
            if !r.is_zero() {
                break;
            }
            rest = q;
            m += 1;
        }
        if m > 0 {
            den_parts.push(pow(poly_in(c, &u), Term::int(m)));
        }
    }
    let den = if rest.deg() == 0 { mul(den_parts) } else { poly_in(&dq, &u) };
    // 分子: 項が 1 つ（c u^k）なら u のまま、そうでなければ s で展開する
    let mut coef_terms: Vec<Term> = Vec::new();
    let deg = nums.iter().map(|e| e.1.deg()).max().unwrap_or(0).max(0) as usize;
    for k in 0..=deg {
        coef_terms.push(add(nums.iter().map(|(kt, n)| mul(vec![kt.clone(), Term::Num(n.0.get(k).cloned().unwrap_or(Rat::ZERO))])).collect()));
    }
    let nonzero: Vec<usize> = (0..coef_terms.len()).filter(|&k| !coef_terms[k].is_zero()).collect();
    let numer = if nonzero.len() == 1 {
        let k = nonzero[0];
        mul(vec![coef_terms[k].clone(), pow(u.clone(), Term::int(k as i64))])
    } else {
        // Σ c_k (s − a)^k を s の多項式に（c_k は定数の式）
        let sv = Term::Sym(s.into());
        let mut by_pow: Vec<Term> = vec![Term::zero(); coef_terms.len()];
        for (k, c) in coef_terms.iter().enumerate() {
            for (j, slot) in by_pow.iter_mut().enumerate().take(k + 1) {
                let binom = fact(k) / (fact(j) * fact(k - j));
                let w = binom * (0..k - j).fold(Rat::ONE, |acc, _| acc * -a.clone());
                *slot = add(vec![slot.clone(), mul(vec![Term::Num(w), c.clone()])]);
            }
        }
        add(by_pow.into_iter().enumerate().map(|(j, c)| mul(vec![c, pow(sv.clone(), Term::int(j as i64))])).collect())
    };
    Some(div(numer, den))
}

/// 1 次式 $ct + b$（c ≠ 0、c・b は有理数）なら (c, b)
fn linear_in(arg: &Term, t: &str) -> Option<(Rat, Rat)> {
    let (n, d) = poly::to_rational(arg, t)?;
    if d.deg() != 0 || n.deg() != 1 {
        return None;
    }
    let d0 = d.0[0].clone();
    Some((n.0[1].clone() / d0.clone(), n.0[0].clone() / d0))
}

/// $e^{-as}$
fn exp_shift(a: &Rat, s: &str) -> Term {
    pow(Term::Atom(Atom::E), mul(vec![Term::Num(-a.clone()), Term::Sym(s.into())]))
}

/// 和の項に分ける
fn terms_of(t: &Term) -> Vec<Term> {
    match t {
        Term::Add(v) => v.clone(),
        o => vec![o.clone()],
    }
}

/// 項の因子に分ける
fn factors_of(t: &Term) -> Vec<Term> {
    match t {
        Term::Mul(v) => v.clone(),
        o => vec![o.clone()],
    }
}

/// $\mathcal L[f](s)$（書けなければ None）。ヘヴィサイド関数 $H(t - a)$ の掛かった項は第 2 移動定理
/// $\mathcal L[H(t-a)g(t)] = e^{-as}\mathcal L[g(t+a)]$、デルタ関数の項は $\mathcal L[g(t)\delta(t-a)] = g(a)e^{-as}$（$a \ge 0$）
pub(crate) fn forward(f: &Term, t: &str, s: &str) -> Option<Transform> {
    if !has_step(f) {
        return forward_plain(f, t, s);
    }
    let e = super::commands::expand(f);
    let mut plain: Vec<Term> = Vec::new();
    let mut shifted: Vec<(Rat, Vec<Term>)> = Vec::new();
    let mut impulse: Vec<Term> = Vec::new();
    for term in terms_of(&e) {
        if term.is_zero() {
            continue;
        }
        let fs = factors_of(&term);
        let is_step = |g: &Term, which: Func| matches!(g, Term::Fn(h, a) if *h == which && a.len() == 1 && has(&a[0], t));
        let deltas: Vec<&Term> = fs.iter().filter(|g| is_step(g, Func::Dirac)).collect();
        if !deltas.is_empty() {
            // g(t)δ(ct + b) = g(a)δ(t − a)/|c|、a = −b/c
            let [Term::Fn(_, arg)] = deltas.as_slice() else { return None };
            let (c, b) = linear_in(&arg[0], t)?;
            let a = -b / c.clone();
            if num::sign(&a) < 0 {
                continue;
            }
            let rest = mul(fs.iter().filter(|g| !is_step(g, Func::Dirac)).cloned().collect());
            let at = super::diff::subst(&rest, t, &Term::Num(a.clone()));
            if has(&at, t) || has_step(&at) {
                return None;
            }
            impulse.push(mul(vec![at, Term::Num(Rat::ONE / if num::sign(&c) < 0 { -c } else { c }), exp_shift(&a, s)]));
            continue;
        }
        // H の因子を「1」「H(t − a)」「1 − H(t − a)」にして展開する（t > 0 だけを見る）
        let mut combos: Vec<(i64, Option<Rat>)> = vec![(1, None)];
        let mut rest: Vec<Term> = Vec::new();
        for g in &fs {
            let Term::Fn(Func::Heaviside, arg) = g else {
                rest.push(g.clone());
                continue;
            };
            if !is_step(g, Func::Heaviside) {
                rest.push(g.clone());
                continue;
            }
            let (c, b) = linear_in(&arg[0], t)?;
            let a = -b / c.clone();
            let late = num::sign(&a) > 0;
            let up = |cs: &[(i64, Option<Rat>)]| -> Vec<(i64, Option<Rat>)> {
                cs.iter().map(|(k, m)| (*k, Some(m.clone().map_or(a.clone(), |m| if m > a { m } else { a.clone() })))).collect()
            };
            if num::sign(&c) > 0 {
                // H(t − a): a ≤ 0 なら t > 0 で 1
                if late {
                    combos = up(&combos);
                }
            } else if late {
                // H(a − t) = 1 − H(t − a)
                let mut next = combos.clone();
                next.extend(up(&combos).into_iter().map(|(k, m)| (-k, m)));
                combos = next;
            } else {
                // t > 0 で 0
                combos.clear();
            }
        }
        let rest = mul(rest);
        for (k, m) in combos {
            let piece = mul(vec![Term::int(k), rest.clone()]);
            match m {
                None => plain.push(piece),
                Some(a) => match shifted.iter_mut().find(|e| e.0 == a) {
                    Some(e) => e.1.push(piece),
                    None => shifted.push((a, vec![piece])),
                },
            }
        }
    }
    let mut out: Vec<Term> = Vec::new();
    let mut sigma: Option<Rat> = None;
    let mut bump = |r: Rat| {
        if sigma.as_ref().map_or(true, |m| r > *m) {
            sigma = Some(r);
        }
    };
    let plain = add(plain);
    if !plain.is_zero() {
        let tr = forward_plain(&plain, t, s)?;
        bump(tr.sigma);
        out.push(tr.value);
    }
    shifted.sort_by(|x, y| x.0.cmp(&y.0));
    for (a, items) in shifted {
        // g(t + a)
        let moved = super::diff::subst(&add(items), t, &add(vec![Term::Sym(t.into()), Term::Num(a.clone())]));
        if moved.is_zero() {
            continue;
        }
        let tr = forward_plain(&moved, t, s)?;
        bump(tr.sigma);
        out.push(mul(vec![exp_shift(&a, s), tr.value]));
    }
    out.extend(impulse);
    Some(Transform { value: add(out), sigma: sigma.unwrap_or(Rat::ZERO) })
}

/// ヘヴィサイド関数・デルタ関数の無い f の変換
fn forward_plain(f: &Term, t: &str, s: &str) -> Option<Transform> {
    let ps = pieces(f, t)?;
    let mut sigma: Option<Rat> = None;
    let mut bump = |r: &Rat| {
        if sigma.as_ref().map_or(true, |m| r > m) {
            sigma = Some(r.clone());
        }
    };
    let mut out: Vec<Term> = Vec::new();
    // 整数のべきの項は、指数の組（λ, 最大の次数）ごとにまとめる
    type Key = Vec<(G, u32)>;
    let mut groups: Vec<(Key, Vec<(Term, ExpPoly)>)> = Vec::new();
    for p in ps {
        for (_, l, _) in &p.ep.0 {
            bump(&l.re);
        }
        if p.ep.0.is_empty() {
            continue;
        }
        if !p.frac.is_zero() {
            // t^{k+q} e^{λt} → Γ(k+q+1)/(s−λ)^{k+q+1}（λ は実数だけ）
            for (k, l, c) in &p.ep.0 {
                if !l.im.is_zero() || !c.im.is_zero() {
                    return None;
                }
                let e = rat(*k as i64) + &p.frac + Rat::ONE;
                if num::sign(&e) <= 0 {
                    return None;
                }
                out.push(mul(vec![p.konst.clone(), Term::Num(c.re.clone()), gamma_of(&e), pow(shifted_var(s, &l.re), Term::Num(-e))]));
            }
            continue;
        }
        let mut key: Key = Vec::new();
        for l in p.ep.rates() {
            let k = p.ep.0.iter().filter(|e| e.1 == l).map(|e| e.0).max().unwrap_or(0);
            key.push((l, k));
        }
        key.sort_by(|a, b| a.0.re.cmp(&b.0.re).then(a.0.im.cmp(&b.0.im)).then(a.1.cmp(&b.1)));
        match groups.iter_mut().find(|g| g.0 == key) {
            Some(g) => g.1.push((p.konst, p.ep)),
            None => groups.push((key, vec![(p.konst, p.ep)])),
        }
    }
    for (key, items) in groups {
        let n = rat(key.len() as i64);
        let a = key.iter().fold(Rat::ZERO, |acc, e| acc + &e.0.re) / n;
        let mus: Vec<(G, usize)> = key.iter().map(|(l, k)| (l.sub(&G::real(a.clone())), *k as usize + 1)).collect();
        let mut parts: Vec<(Term, Vec<G>)> = Vec::new();
        for (konst, ep) in &items {
            // Σ c k! (u − μ)^{m_μ − k − 1} Π_{ν ≠ μ} (u − ν)^{m_ν}
            let mut numer = vec![G::zero()];
            for (k, l, c) in &ep.0 {
                let mu = l.sub(&G::real(a.clone()));
                let mut tpoly = vec![c.scale(&fact(*k as usize))];
                for (nu, m) in &mus {
                    let e = if *nu == mu { m - *k as usize - 1 } else { *m };
                    tpoly = gp_mul(&tpoly, &gp_linear_pow(nu, e));
                }
                numer = gp_add(&numer, &tpoly);
            }
            parts.push((konst.clone(), numer));
        }
        out.push(group_term(s, &a, &mus, &parts)?);
    }
    Some(Transform { value: add(out), sigma: sigma.unwrap_or(Rat::ZERO) })
}

// ---------------------------------------------------------------- 逆変換

/// 実数の根の組 ±c（c は 0 でない有理数、重複度が同じ）を双曲線関数の 1 つに
fn merge_hyperbolic(units: Vec<Unit>) -> Vec<Unit> {
    let mut out: Vec<Unit> = Vec::new();
    let mut skip = vec![false; units.len()];
    for i in 0..units.len() {
        if skip[i] {
            continue;
        }
        if let Root::Real(c) = &units[i].root {
            if !c.is_zero() && c.sign() > 0 {
                let partner = (i + 1..units.len()).find(|&j| !skip[j] && units[j].mult == units[i].mult && matches!(&units[j].root, Root::Real(d) if d.add(c).is_zero()));
                if let Some(j) = partner {
                    skip[j] = true;
                    out.push(Unit { root: Root::Hyper(QRad::rational(Rat::ZERO), c.clone()), mult: units[i].mult });
                    continue;
                }
            }
        }
        out.push(units[i].clone());
    }
    out
}

/// 逆変換の結果: f(t)（式と LaTeX）と、F の極の実部の最大。
/// `impulse` はデルタ関数の項の変換 $\sum c_k e^{-a_k s}$（照らし合わせの数値積分から外す）、`smooth` は f からデルタ関数の項を除いたもの
pub(crate) struct Inverse {
    pub value: Term,
    pub latex: String,
    pub sigma: f64,
    pub impulse: Term,
    pub smooth: Term,
}

/// 和の LaTeX をつなぐ（後ろが − で始まらなければ +）
fn join_latex(parts: &[String]) -> String {
    let mut out = String::new();
    for p in parts {
        if !out.is_empty() && !p.starts_with('-') {
            out.push('+');
        }
        out.push_str(p);
    }
    out
}

/// $\mathcal L^{-1}[F](t)$。F は $\sum_k e^{-a_k s}R_k(s)$（$a_k \ge 0$ は有理数、$R_k$ は s の有理関数）。
/// $R_k$ の多項式の部分は定数だけ（デルタ関数 $c\,\delta(t - a_k)$）、真の有理関数の部分は $H(t - a_k)\,r_k(t - a_k)$（第 2 移動定理）
pub(crate) fn inverse(f: &Term, s: &str, t: &str, st: &latex::Style, budget: &Budget) -> Result<Inverse, Stop> {
    // e^{−as} の因子で項を分ける
    let mut groups: Vec<(Rat, Vec<Term>)> = Vec::new();
    fn has_exp(x: &Term, s: &str) -> bool {
        match x {
            Term::Pow(b, e) if **b == Term::Atom(Atom::E) && has(e, s) => true,
            Term::Pow(b, e) => has_exp(b, s) || has_exp(e, s),
            Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) => v.iter().any(|y| has_exp(y, s)),
            _ => false,
        }
    }
    let terms = if !has_exp(f, s) { vec![f.clone()] } else { terms_of(&super::commands::expand(f)) };
    for term in terms {
        let mut a = Rat::ZERO;
        let mut rest: Vec<Term> = Vec::new();
        for g in factors_of(&term) {
            match &g {
                Term::Pow(b, e) if **b == Term::Atom(Atom::E) && has(e, s) => {
                    let Some((c, b0)) = linear_in(e, s) else {
                        return Err(nf("逆ラプラス変換は、s の有理関数に e^{−as} を掛けた形だけ計算できます"));
                    };
                    a -= c;
                    if !b0.is_zero() {
                        rest.push(pow(Term::Atom(Atom::E), Term::Num(b0)));
                    }
                }
                _ => rest.push(g),
            }
        }
        if num::sign(&a) < 0 {
            return Err(nf("e^{as}（a > 0）の掛かった項は、t < 0 に値のある関数なので逆変換できません"));
        }
        let rest = mul(rest);
        match groups.iter_mut().find(|e| e.0 == a) {
            Some(e) => e.1.push(rest),
            None => groups.push((a, vec![rest])),
        }
    }
    groups.sort_by(|x, y| x.0.cmp(&y.0));
    let tv = Term::Sym(t.into());
    let (mut values, mut texs, mut impulses, mut smooth) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut sigma = f64::NEG_INFINITY;
    for (a, items) in groups {
        let Some((n, d)) = poly::to_rational(&add(items), s) else {
            return Err(nf("逆ラプラス変換は、s の有理関数（と e^{−as} を掛けた形）だけ計算できます"));
        };
        if n.is_zero() {
            continue;
        }
        let g = poly::gcd(&n, &d);
        let (n, d) = if g.deg() > 0 { (n.divrem(&g).0, d.divrem(&g).0) } else { (n, d) };
        let (q, r) = n.divrem(&d);
        if q.deg() > 0 {
            return Err(nf("分子の次数が分母の次数より 2 つ以上大きいので、デルタ関数の微分が要ります（逆変換できません）"));
        }
        let at = if a.is_zero() { tv.clone() } else { add(vec![tv.clone(), Term::Num(-a.clone())]) };
        if !q.is_zero() {
            let c = q.0[0].clone();
            let dl = mul(vec![Term::Num(c.clone()), call(Func::Dirac, vec![at.clone()])]);
            texs.push(latex::to_latex(&dl, st));
            values.push(dl);
            impulses.push(mul(vec![Term::Num(c), exp_shift(&a, s)]));
        }
        if r.is_zero() {
            continue;
        }
        let p = inverse_proper(r, d, t, st, budget)?;
        sigma = sigma.max(p.sigma);
        if a.is_zero() {
            texs.push(p.latex);
            smooth.push(p.value.clone());
            values.push(p.value);
        } else {
            let v = mul(vec![call(Func::Heaviside, vec![at.clone()]), super::diff::subst(&p.value, t, &at)]);
            texs.push(latex::to_latex(&v, st));
            smooth.push(v.clone());
            values.push(v);
        }
    }
    if values.is_empty() {
        return Ok(Inverse { value: Term::zero(), latex: "0".into(), sigma: 0.0, impulse: Term::zero(), smooth: Term::zero() });
    }
    // デルタ関数の項は、同じ位置の滑らかな項の前に
    Ok(Inverse { value: add(values), latex: join_latex(&texs), sigma, impulse: add(impulses), smooth: add(smooth) })
}

/// 真の有理関数 n/d の逆変換（分母を特性多項式とする同次の線形微分方程式の解）
fn inverse_proper(n: Poly, d: Poly, t: &str, st: &latex::Style, budget: &Budget) -> Result<Inverse, Stop> {
    let lc = d.lc();
    let (n, d) = (n.scale(&(Rat::ONE / lc)), d.monic());
    let deg = d.deg() as usize;
    // ∞ での展開の係数 a_j = f^{(j)}(0)
    let mut a: Vec<Rat> = Vec::new();
    for j in 0..deg {
        let mut v = n.0.get(deg - 1 - j).cloned().unwrap_or(Rat::ZERO);
        for i in 1..=j {
            v -= d.0[deg - i].clone() * &a[j - i];
        }
        a.push(v);
    }
    let Some(units) = ol::char_units(&d, true, budget)? else {
        return Err(nf("分母の根を根号で表せません"));
    };
    let units = merge_hyperbolic(units);
    let m0 = ol::basis_matrix(&units, deg);
    let Some(inv) = ol::qrad_inverse(&m0) else {
        return Err(nf("係数を決められません"));
    };
    let coefs: Vec<Term> = inv.iter().map(|row| add(row.iter().zip(&a).filter(|(q, v)| !q.is_zero() && !v.is_zero()).map(|(q, v)| mul(vec![q.to_term(), Term::Num(v.clone())])).collect())).collect();
    let combo = ol::Combo { coefs: ol::split_coefs(&units, &coefs), extra: Term::zero() };
    let ind = ol::Ind::new(false, t, None);
    let value = ol::combo_term(&units, &combo, &ind);
    let latex = ol::combo_latex(&units, &combo, &ind, st);
    let sigma = units
        .iter()
        .map(|u| match &u.root {
            Root::Real(l) => l.approx(),
            Root::Complex(re, _) => re.approx(),
            Root::Hyper(re, c) => re.approx() + c.approx().abs(),
        })
        .fold(f64::NEG_INFINITY, f64::max);
    Ok(Inverse { smooth: value.clone(), value, latex, sigma, impulse: Term::zero() })
}

// ---------------------------------------------------------------- 行を読む

/// 行が `@laplace(t) f`・`@ilaplace(s) F`（と、曲線で描く形 `y=@laplace(t) f`）なら (逆か, 変数, 中身, 左辺の名前)
fn parse(source: &str) -> Option<(bool, String, Expr, Option<String>)> {
    if !source.contains("laplace") {
        return None;
    }
    let defs = crate::expand::current_defs();
    let names = defs.names();
    let binder = |e: Expr| match e {
        Expr::Binder { op, var, args, body } if (op == "laplace" || op == "ilaplace") && args.is_empty() => Some((op == "ilaplace", var, *body)),
        _ => None,
    };
    if let Ok(e) = crate::parser::parse_with(source, &names) {
        return binder(e).map(|(i, v, b)| (i, v, b, None));
    }
    // y = 𝓛[…]（式だけの行は z の値の塗り分けなので、曲線で描くときはこの形）
    let Ok(crate::parser::Formula::Chain(c)) = crate::parser::parse_formula(source, &names) else { return None };
    if c.rels != [crate::parser::Rel::Eq] || c.exprs.len() != 2 {
        return None;
    }
    let Expr::Var(head) = &c.exprs[0] else { return None };
    if head != "y" {
        return None;
    }
    binder(c.exprs[1].clone()).map(|(i, v, b)| (i, v, b, Some(head.clone())))
}

/// 中身を厳密値の道の式に（変数は文字のまま。スライダーは値を入れる）
fn body_term(body: &Expr, var: &str, params: &crate::eval::Params) -> Result<(Term, bool), Stop> {
    let defs = crate::expand::current_defs();
    let mut c = super::convert::Converter::new(&defs, params);
    let t = c.term_with(vec![(var.to_string(), Term::Sym(var.to_string()))], body)?;
    Ok((t, c.decimal))
}

/// $\int_0^T e^{-s_0 t}f(t)\,dt$ を今の道で（f は今の道の式。t の名前は `var`）。
/// $\infty$ まででなく $T$ で切るのは、$e^{-s_0 t}$ と $f$ の指数関数が別々に溢れて $0 \cdot \infty$ にならないように（残りは呼ぶ側で小さくする）
fn numeric_transform(f: &Expr, var: &str, params: &crate::eval::Params, s0: f64, upper: f64) -> Option<f64> {
    let mut p = params.clone();
    p.remove(var);
    let expanded = crate::expand::expand(f, &p).ok()?;
    let prog = crate::eval::Program::compile_with(&expanded, &[var], &p).ok()?;
    let budget = crate::quad::Budget::new(400_000);
    let mut bad = false;
    let mut g = |ts: &[f64], out: &mut [f64]| {
        let mut c = vec![num_complex::Complex64::new(0.0, 0.0); ts.len()];
        prog.eval_batch(&[ts], &mut c);
        for ((o, v), t) in out.iter_mut().zip(&c).zip(ts) {
            if v.im.abs() > 1e-9 * v.re.abs().max(1.0) {
                bad = true;
            }
            *o = (-s0 * t).exp() * v.re;
        }
    };
    let v = crate::quad::integrate(&mut g, 0.0, upper, crate::quad::Tol { rel: 1e-11, panels: 400, ends: true }, &budget);
    (!bad && !budget.rough.get() && v.is_finite()).then_some(v)
}

/// f の大きさ: t = 0.05〜10 の 200 点での |f(t)| の最大（1 まで）。測れなければ（0・有限でない値だけ）None
fn size_of(f: &Expr, var: &str, params: &crate::eval::Params) -> Option<f64> {
    let mut p = params.clone();
    p.remove(var);
    let expanded = crate::expand::expand(f, &p).ok()?;
    let prog = crate::eval::Program::compile_with(&expanded, &[var], &p).ok()?;
    let ts: Vec<f64> = (1..=200).map(|k| 0.05 * k as f64).collect();
    let mut c = vec![num_complex::Complex64::new(0.0, 0.0); ts.len()];
    prog.eval_batch(&[&ts], &mut c);
    let m = c.iter().map(|v| v.norm()).filter(|v| v.is_finite()).fold(0.0f64, f64::max);
    (m > 0.0).then_some(m.min(1.0))
}

/// 3 点 $s_0 = \sigma + 1, \sigma + 2, \sigma + 3.5$（σ が大きいときは間を広げる）で、数値積分と F の値が合うか
fn check_points(f: &Expr, var: &str, params: &crate::eval::Params, value: &Term, s: &str, sigma: f64) -> bool {
    let base = sigma.ceil();
    let step = (sigma.abs() / 5.0).ceil().max(1.0) as i64;
    let points: Vec<(Rat, Option<f64>)> = [(1, 1), (2, 1), (7, 2), (3, 2), (5, 2), (3, 1), (9, 2)]
        .into_iter()
        .map(|(n, d)| {
            let s0 = Rat::from(Int::from(base as i64)) + Rat::from(Int::from(n * step)) / Rat::from(Int::from(d));
            let exact = super::ode::real_value(&super::diff::subst(value, s, &Term::Num(s0.clone())));
            (s0, exact)
        })
        .collect();
    // 大きさの目安: f の大きさ（1 まで）。小さい係数の式（L[10⁻⁷] = 10⁻⁷/s）も、この大きさに比べて照らし合わせる（#314）
    let unit = size_of(f, var, params).unwrap_or(1.0);
    let mut ok = 0;
    for (s0, exact) in points {
        if ok == 3 {
            break;
        }
        let Some(exact) = exact else { return false };
        // 値が 0 の点（L[t cos 2t] の s = 2）は、数値積分の相対誤差が決まらないので別の点で
        if exact.abs() < 1e-6 * unit || exact == 0.0 {
            continue;
        }
        let s0f = s0.to_f64().value();
        // 中身は $e^{-(s_0 - \sigma)t}$ と多項式の積ほどで減るので、$(s_0 - \sigma)T = 60$ まで積分すれば残りは小さい。
        // ただし $e^{700}$ の手前まで（$e^{-s_0 t}$ と中身の指数関数が別々に溢れないように）。振動する中身でも区間が長くなりすぎない
        let upper = (60.0 / (s0f - sigma)).min(700.0 / s0f.abs().max(sigma.abs()).max(1.0));
        if (s0f - sigma) * upper < 40.0 {
            return false;
        }
        let Some(v) = numeric_transform(f, var, params, s0f, upper) else { return false };
        if (exact - v).abs() > 1e-7 * exact.abs().max(v.abs()).max(unit) {
            return false;
        }
        ok += 1;
    }
    ok == 3
}

/// 答えの s・t を x にした式（「行に追加」と、今の道で描くとき）
fn on_axis(t: &Term, var: &str) -> Term {
    super::diff::subst(t, var, &Term::Sym("x".into()))
}

/// ラプラス変換・逆変換の行なら、その答え。そうでなければ None（ほかの道に任せる）
pub fn report(source: &str, params: &crate::eval::Params, work: u64) -> Option<Report> {
    let (inv, var, body, _head) = parse(source)?;
    let out_var = if inv { "t" } else { "s" };
    let (r, used) = super::with_work_limit(work, || -> Result<(Term, String, Vec<&'static str>, bool), Stop> {
        let (f, decimal) = body_term(&body, &var, params)?;
        if has(&f, out_var) {
            return Err(nf(format!("中身に {out_var} があります（答えの変数と重なります）")));
        }
        let st = latex::Style { decimal, input: false };
        let budget = Budget::new(work);
        let mut rules: Vec<&'static str> = Vec::new();
        if !inv {
            let Some(tr) = forward(&f, &var, out_var) else {
                return Err(nf("ラプラス変換は、多項式・指数関数・三角関数・双曲線関数の積の和（と t の分数のべき、ヘヴィサイド関数 H(t − a)・デルタ関数 δ(t − a) を掛けた形）だけ計算できます"));
            };
            rules.push("ラプラス変換: 表 k!/(s − λ)^{k+1} と移動定理");
            if has_step(&f) {
                rules.push("ラプラス変換: 第 2 移動定理 𝓛[H(t − a)g(t)] = e^{−as}𝓛[g(t + a)]・𝓛[g(t)δ(t − a)] = g(a)e^{−as}");
            }
            // デルタ関数の項は数値積分できないので、照らし合わせはそれを除いた部分で
            let (fexpr, want) = if has_dirac(&f) {
                let (dl, sm): (Vec<Term>, Vec<Term>) = terms_of(&super::commands::expand(&f)).into_iter().partition(has_dirac);
                let dl = forward(&add(dl), &var, out_var).ok_or_else(|| nf("デルタ関数の項を変換できません"))?;
                let sm = add(sm);
                if sm.is_zero() {
                    (None, Term::zero())
                } else {
                    let e = crate::parser::parse(&latex::to_engine(&sm)).map_err(|_| nf("中身を読み直せません"))?;
                    (Some(e), sub(tr.value.clone(), dl.value))
                }
            } else {
                (Some(body.clone()), tr.value.clone())
            };
            if let Some(fexpr) = fexpr {
                if !check_points(&fexpr, &var, params, &want, out_var, tr.sigma.to_f64().value()) {
                    return Err(Stop::NotFound("答えを数値積分と照らし合わせられません".into()));
                }
                rules.push("ラプラス変換: ∫_0^∞ e^{−st} f(t) dt の数値積分と 3 点で照らし合わせた");
            }
            let tex = latex::to_latex(&tr.value, &st);
            Ok((tr.value, tex, rules, decimal))
        } else {
            let res = inverse(&f, &var, out_var, &st, &budget)?;
            rules.push("逆ラプラス変換: 分母を特性多項式とする微分方程式（初期値は ∞ での展開）");
            if has_step(&res.value) {
                rules.push("逆ラプラス変換: e^{−as} は第 2 移動定理で H(t − a)、多項式の部分はデルタ関数");
            }
            // 変換し直して同じか（記号で）
            let mut same = false;
            if let Some(back) = forward(&res.value, out_var, &var) {
                if zero_test::is_zero(&sub(back.value, f.clone()), &var) == Verdict::Zero {
                    rules.push("逆ラプラス変換: 答えを変換し直して記号で同じ");
                    same = true;
                }
            }
            // デルタ関数の項は数値積分できないので、それを除いた部分を F − Σ c e^{−as} と比べる
            if res.smooth.is_zero() {
                if !same {
                    return Err(Stop::NotFound("答えを照らし合わせられません".into()));
                }
            } else {
                let engine = latex::to_engine(&res.smooth);
                let fexpr = crate::parser::parse(&engine).map_err(|_| nf("答えの式を読み直せません"))?;
                let sigma = if res.sigma.is_finite() { res.sigma } else { 0.0 };
                if !check_points(&fexpr, out_var, params, &sub(f.clone(), res.impulse.clone()), &var, sigma) {
                    return Err(Stop::NotFound("答えを数値積分と照らし合わせられません".into()));
                }
                rules.push("逆ラプラス変換: 答えの数値積分と 3 点で照らし合わせた");
            }
            Ok((res.value, res.latex, rules, decimal))
        }
    });
    let mut rep = Report { work: used, ..Report::new(Outcome::NotFound(String::new())) };
    match r {
        Ok((value, tex, rules, decimal)) => {
            let axis = on_axis(&value, out_var);
            rep.latex = tex;
            rep.decimal = decimal;
            rep.rules = rules;
            // 「行に追加」は y = F(x) の形（曲線で描く）
            rep.engine = format!("y={}", latex::to_engine(&axis));
            rep.input_latex = format!("y={}", latex::to_latex(&axis, &latex::Style { decimal, input: true }));
            rep.outcome = Outcome::Found(value);
        }
        Err(Stop::TimeUp) => rep.outcome = Outcome::NotFound("時間切れ".into()),
        Err(Stop::NotFound(s)) => rep.outcome = Outcome::NotFound(s),
        Err(Stop::NotExist(s)) => rep.outcome = Outcome::NotExist(s),
    }
    Some(rep)
}

/// 今の道（`expand.rs`）で描くための式: 変換・逆変換の答えを x の式にしたもの（変換は x > σ だけで値を出す）。
/// 計算できなければ None（変換は今の道の数値積分に、逆変換はエラーに）
pub fn numeric_form(body: &Expr, var: &str, inverse_op: bool, params: &crate::eval::Params) -> Option<(Term, Option<Rat>)> {
    let (r, _) = super::with_work_limit(200_000, || -> Result<(Term, Option<Rat>), Stop> {
        let (f, _) = body_term(body, var, params)?;
        if has(&f, "x") {
            return Err(nf("x"));
        }
        if !inverse_op {
            let tr = forward(&f, var, "x").ok_or_else(|| nf(""))?;
            Ok((tr.value, Some(tr.sigma)))
        } else {
            let st = latex::Style { decimal: false, input: false };
            let res = inverse(&f, var, "x", &st, &Budget::new(200_000))?;
            Ok((res.value, None))
        }
    });
    r.ok()
}
