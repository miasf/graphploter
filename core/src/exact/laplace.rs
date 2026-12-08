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

/// $\mathcal L[f](s)$（書けなければ None）
pub(crate) fn forward(f: &Term, t: &str, s: &str) -> Option<Transform> {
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

/// 逆変換の結果: f(t)（式と LaTeX）と、F の極の実部の最大
pub(crate) struct Inverse {
    pub value: Term,
    pub latex: String,
    pub sigma: f64,
}

/// $\mathcal L^{-1}[F](t)$（F は s の真の有理関数）
pub(crate) fn inverse(f: &Term, s: &str, t: &str, st: &latex::Style, budget: &Budget) -> Result<Inverse, Stop> {
    let Some((n, d)) = poly::to_rational(f, s) else {
        return Err(nf("逆ラプラス変換は、s の有理関数だけ計算できます"));
    };
    if n.is_zero() {
        return Ok(Inverse { value: Term::zero(), latex: "0".into(), sigma: 0.0 });
    }
    let g = poly::gcd(&n, &d);
    let (n, d) = if g.deg() > 0 { (n.divrem(&g).0, d.divrem(&g).0) } else { (n, d) };
    if n.deg() >= d.deg() {
        return Err(nf("分子の次数が分母の次数以上なので、デルタ関数が要ります（まだ逆変換できません）"));
    }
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
    Ok(Inverse { value, latex, sigma })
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

/// 3 点 $s_0 = \sigma + 1, \sigma + 2, \sigma + 3.5$（σ が大きいときは間を広げる）で、数値積分と F の値が合うか
fn check_points(f: &Expr, var: &str, params: &crate::eval::Params, value: &Term, s: &str, sigma: f64) -> bool {
    let base = sigma.ceil();
    let step = (sigma.abs() / 5.0).ceil().max(1.0) as i64;
    let mut ok = 0;
    for (n, d) in [(1, 1), (2, 1), (7, 2), (3, 2), (5, 2), (3, 1), (9, 2)] {
        if ok == 3 {
            break;
        }
        let s0 = Rat::from(Int::from(base as i64)) + Rat::from(Int::from(n * step)) / Rat::from(Int::from(d));
        let Some(exact) = super::ode::real_value(&super::diff::subst(value, s, &Term::Num(s0.clone()))) else { return false };
        // 値が 0 の点（L[t cos 2t] の s = 2）は、数値積分の相対誤差が決まらないので別の点で
        if exact.abs() < 1e-6 {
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
        if (exact - v).abs() > 1e-7 * exact.abs().max(1.0) {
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
                return Err(nf("ラプラス変換は、多項式・指数関数・三角関数・双曲線関数の積の和（と t の分数のべき）だけ計算できます"));
            };
            rules.push("ラプラス変換: 表 k!/(s − λ)^{k+1} と移動定理");
            if !check_points(&body, &var, params, &tr.value, out_var, tr.sigma.to_f64().value()) {
                return Err(Stop::NotFound("答えを数値積分と照らし合わせられません".into()));
            }
            rules.push("ラプラス変換: ∫_0^∞ e^{−st} f(t) dt の数値積分と 3 点で照らし合わせた");
            let tex = latex::to_latex(&tr.value, &st);
            Ok((tr.value, tex, rules, decimal))
        } else {
            let res = inverse(&f, &var, out_var, &st, &budget)?;
            rules.push("逆ラプラス変換: 分母を特性多項式とする微分方程式（初期値は ∞ での展開）");
            // 変換し直して同じか（記号で）
            if let Some(back) = forward(&res.value, out_var, &var) {
                if zero_test::is_zero(&sub(back.value, f.clone()), &var) == Verdict::Zero {
                    rules.push("逆ラプラス変換: 答えを変換し直して記号で同じ");
                }
            }
            let engine = latex::to_engine(&res.value);
            let fexpr = crate::parser::parse(&engine).map_err(|_| nf("答えの式を読み直せません"))?;
            let sigma = if res.sigma.is_finite() { res.sigma } else { 0.0 };
            if !check_points(&fexpr, out_var, params, &f, &var, sigma) {
                return Err(Stop::NotFound("答えを数値積分と照らし合わせられません".into()));
            }
            rules.push("逆ラプラス変換: 答えの数値積分と 3 点で照らし合わせた");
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
