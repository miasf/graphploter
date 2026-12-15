//! $\infty$ までの積の厳密値（計画 `docs/plan-exact-areas.md` の LM5）。
//!
//! 項が $k$ の有理関数 $\frac{n(k)}{d(k)}$ のものだけ。項が 1 に近づくのは次数と最高次の係数が等しいときで、モニックにして
//! $n = \prod_i (k + \alpha_i)$、$d = \prod_j (k + \beta_j)$（$\alpha$・$\beta$ は複素数でもよい）と書くと、項は $1 + \frac{\sum\alpha_i - \sum\beta_j}{k} + O(\frac{1}{k^2})$ なので、
//! 積が 0 でない値に収束するのは $\sum\alpha_i = \sum\beta_j$（$k^{\deg - 1}$ の係数が等しい）のとき。そのとき
//! $\prod_{k \ge a} = \frac{\prod_j \Gamma(a + \beta_j)}{\prod_i \Gamma(a + \alpha_i)}$（部分積 $\prod_{k=a}^{N}\frac{k+\alpha}{k+\beta} = \frac{\Gamma(N+1+\alpha)\Gamma(a+\beta)}{\Gamma(a+\alpha)\Gamma(N+1+\beta)}$ と
//! $\frac{\Gamma(N+\alpha)}{\Gamma(N+\beta)} \sim N^{\alpha-\beta}$ から）。これを有理数の上の既約な因数で使う:
//! 1. 分子の因数 $f$ と、ずらすと重なる分母の因数 $g(k) = f(k + m)$ の組は $f(a)f(a+1)\cdots f(a+m-1)$（2 次以上の因数もこれで消える。$\frac{k^3-1}{k^3+1}$）
//! 2. 残りが 1 次の因数だけなら $\Gamma$ の比。和が整数の組は相補の公式 $\Gamma(x)\Gamma(1-x) = \frac{\pi}{\sin\pi x}$ で
//!    （$\prod_{k\ge1}\left(1 - \frac{1}{9k^2}\right) = \frac{3\sqrt3}{2\pi}$）
//!
//! 数値の道（今の道）の $\prod$ の $\infty$ は `expand.rs` の `product_to_infinity`。そこで使う「項 − 1」の式も、ここで作る（[`minus_one`]）

use super::num::{self, Int, Rat};
use super::poly::{self, Poly};
use super::term::{call, mul, pow, Atom, Term};
use super::{Budget, Stop};
use crate::functions::Func;

fn nf(msg: &str) -> Stop {
    Stop::NotFound(msg.to_string())
}

/// 項の分子・分母（共通の因数を約したもの。端が文字の有限の積 `finite_prod.rs` でも使う）
pub(super) fn reduced(t: &Term, k: &str) -> Option<(Poly, Poly)> {
    let (n, d) = poly::to_rational(t, k)?;
    if d.is_zero() {
        return None;
    }
    if n.is_zero() {
        return Some((n, Poly::constant(Rat::ONE)));
    }
    let g = poly::gcd(&n, &d);
    Some((n.divrem(&g).0, d.divrem(&g).0))
}

/// 多項式の、`lo` 以上の整数の根（いちばん小さいもの）
pub(super) fn integer_root_from(p: &Poly, lo: &Int, budget: &Budget) -> Result<Option<Int>, Stop> {
    let roots = poly::rational_roots(p, budget).map_err(|_| nf("根を求める手間が多すぎます"))?;
    Ok(roots.iter().filter_map(num::as_int).filter(|r| r >= lo).min())
}

/// 既約な因数（モニック）を重なりの数だけ並べたもの。分解しきれなければ None
pub(super) fn monic_factors(p: &Poly, budget: &Budget) -> Option<Vec<Poly>> {
    let f = poly::factor(p, budget);
    if !f.complete {
        return None;
    }
    let mut out = Vec::new();
    for (q, m) in &f.factors {
        for _ in 0..*m {
            out.push(q.monic());
        }
    }
    Some(out)
}

/// $f(k + m)$
fn shifted(f: &Poly, m: &Rat) -> Poly {
    let lin = Poly::new(vec![m.clone(), Rat::ONE]);
    let mut acc = Poly::zero();
    for (i, c) in f.0.iter().enumerate() {
        acc = acc.add(&lin.pow(i as u32).scale(c));
    }
    acc
}

/// $g(k) = f(k + m)$ となる整数 $m$（$|m| \le 10000$）。どちらもモニックで次数が同じこと
pub(super) fn shift_between(f: &Poly, g: &Poly) -> Option<i64> {
    let d = f.deg();
    if d < 1 || g.deg() != d {
        return None;
    }
    // f(k + m) の k^{d−1} の係数は f_{d−1} + d m
    let m = (g.0[d as usize - 1].clone() - &f.0[d as usize - 1]) / Rat::from(Int::from(d));
    let m = i64::try_from(&num::as_int(&m)?).ok()?;
    (m.abs() <= 10_000 && shifted(f, &Rat::from(Int::from(m))) == *g).then_some(m)
}

/// $\prod_{k \ge lo}^{\infty} t$
pub fn infinite_prod(t: &Term, k: &str, lo: &Int) -> Result<Term, Stop> {
    let (n, d) = reduced(t, k).ok_or_else(|| nf("この形の積はまだ求められません（項が k の有理関数のものだけ）"))?;
    let budget = Budget::new(5_000_000);
    if n.is_zero() {
        return Ok(Term::zero());
    }
    // 範囲の中に分母の 0 があれば値は無い。分子の 0 があれば、そこから先の部分積は全部 0
    if integer_root_from(&d, lo, &budget)?.is_some() {
        return Err(nf("項の分母が 0 になる k があります"));
    }
    if integer_root_from(&n, lo, &budget)?.is_some() {
        return Ok(Term::zero());
    }
    if n.deg() != d.deg() || n.lc() != d.lc() {
        return Err(Stop::NotExist("項が 1 に近づかないので、∞ までの積は収束しません".into()));
    }
    let (n, d) = (n.monic(), d.monic());
    let deg = n.deg() as usize;
    if deg == 0 {
        return Ok(Term::one());
    }
    // モニックな分子 Π(k + α_i) の k^{deg−1} の係数は Σα_i
    match num::sign(&(n.0[deg - 1].clone() - &d.0[deg - 1])) {
        1 => return Err(Stop::NotExist("項が 1 + c/k（c > 0）の形なので、∞ までの積は ∞ に発散します".into())),
        -1 => return Err(Stop::NotExist("項が 1 − c/k（c > 0）の形なので、∞ までの積は 0 に発散します".into())),
        _ => {}
    }
    let (Some(mut top), Some(mut bottom)) = (monic_factors(&n, &budget), monic_factors(&d, &budget)) else {
        return Err(nf("項の分子・分母を因数分解できません"));
    };
    let a = Rat::from(lo.clone());
    // 1. ずらすと重なる因数の組 f（分子）・g(k) = f(k + m)（分母）: Π_{k≥a} f(k)/f(k+m) の部分は f(a)f(a+1)…f(a+m−1)（m < 0 なら g の積の逆数）。
    //    1 次の因数では Γ(a + α + m)/Γ(a + α)。既約な 2 次以上の因数（(k³ − 1)/(k³ + 1) の k² + k + 1 と k² − k + 1）もここで消える
    let mut coef = Rat::ONE;
    let mut i = 0;
    while i < top.len() {
        let Some((j, m)) = bottom.iter().enumerate().find_map(|(j, g)| shift_between(&top[i], g).map(|m| (j, m))) else {
            i += 1;
            continue;
        };
        let (f, g) = (top.remove(i), bottom.remove(j));
        let (p, count, up) = if m >= 0 { (f, m, true) } else { (g, -m, false) };
        let mut prod = Rat::ONE;
        let mut x = a.clone();
        for _ in 0..count {
            prod *= p.eval(&x);
            x += Rat::ONE;
        }
        coef = if up { coef * prod } else { coef / prod };
    }
    // 2. 残りは 1 次の因数 k + α だけなら Γ(a + β_j) / Γ(a + α_i)
    if top.iter().chain(&bottom).any(|f| f.deg() != 1) {
        return Err(nf("項の分子・分母に、ずらしても消えない 2 次以上の因数があるので、まだ求められません"));
    }
    let args = |v: &[Poly]| -> Vec<Rat> { v.iter().map(|f| a.clone() + &f.0[0]).collect() };
    let (mut num_args, mut den_args) = (args(&bottom), args(&top));
    // 3. 相補の組 Γ(x)Γ(1 − x + m) = (1 − x)(2 − x)…(m − x) · π / sin(πx)（x が整数でないとき。m < 0 なら割る）
    let mut sines: Vec<(Rat, bool)> = Vec::new();
    for (list, upper) in [(&mut num_args, true), (&mut den_args, false)] {
        let mut i = 0;
        while i < list.len() {
            let x = list[i].clone();
            let partner = (num::as_int(&x).is_none())
                .then(|| (i + 1..list.len()).find_map(|j| num::as_int(&(x.clone() + &list[j] - Rat::ONE)).and_then(|m| i64::try_from(&m).ok()).filter(|m| m.abs() <= 10_000).map(|m| (j, m))))
                .flatten();
            let Some((j, m)) = partner else {
                i += 1;
                continue;
            };
            list.remove(j);
            list.remove(i);
            // Γ(1 − x + m) = Γ(1 − x) · (1 − x)(2 − x)…(m − x)（m ≥ 0）、Γ(1 − x) / ((1 − x + m)…(−x))（m < 0）
            let mut p = Rat::ONE;
            let mut y = if m >= 0 { Rat::ONE - &x } else { Rat::ONE - &x + Rat::from(Int::from(m)) };
            for _ in 0..m.abs() {
                p *= &y;
                y += Rat::ONE;
            }
            let poch_up = (m >= 0) == upper;
            coef = if poch_up { coef * p } else { coef / p };
            sines.push((x, upper));
        }
    }
    let gamma = |r: Rat| call(Func::Gamma, vec![Term::Num(r)]);
    let mut parts = vec![Term::Num(coef)];
    parts.extend(num_args.into_iter().map(gamma));
    parts.extend(den_args.into_iter().map(|r| pow(gamma(r), Term::int(-1))));
    for (x, upper) in sines {
        let e = Term::int(if upper { 1 } else { -1 });
        let sin = call(Func::Sin, vec![mul(vec![Term::Num(x), Term::Atom(Atom::Pi)])]);
        parts.push(pow(Term::Atom(Atom::Pi), e.clone()));
        parts.push(pow(sin, mul(vec![Term::int(-1), e])));
    }
    Ok(mul(parts))
}

/// 今の道の $\prod$ の $\infty$ で、$\ln a_k$ を桁落ちなく計算するための「項 − 1」の式（項が有理関数のときだけ）。
/// $a_k = \frac{n}{d}$ なら $\frac{n - d}{d}$（$\frac{4k^2}{4k^2-1} - 1 = \frac{1}{4k^2-1}$。$a_k$ を計算してから 1 を引くと、大きな $k$ で下の桁が消える）
pub fn minus_one(body: &crate::parser::Expr, var: &str, params: &crate::eval::Params) -> Option<Term> {
    let (r, _) = super::with_work_limit(200_000, || -> Option<Term> {
        let defs = crate::expand::current_defs();
        let mut c = super::convert::Converter::new(&defs, params);
        let t = c.term_with(vec![(var.to_string(), Term::Sym(var.to_string()))], body).ok()?;
        let (n, d) = reduced(&t, var)?;
        let h = n.sub(&d);
        Some(mul(vec![poly::from_poly(&h, var), pow(poly::from_poly(&d, var), Term::int(-1))]))
    });
    r
}

/// 今の道の $\prod$ の $\infty$ で、項 $a_k$ の $k \to \infty$ の極限が 1 か（文書 19 の EL10。#284）。$\pm\infty$ も 1 でない。
/// 求まらなければ None。f64 で項が 1 に丸まる積（$(1+2^{-k})^{2^k} \to e$）を、数値の判定の代わりに見分ける。
/// 実数の $k$ の極限なので、整数の $k$ の列の極限と同じ（極限が無い $(-1)^k$ などは None）
pub fn term_limit_is_one(body: &crate::parser::Expr, var: &str, params: &crate::eval::Params) -> Option<bool> {
    let (r, _) = super::with_work_limit(200_000, || -> Option<bool> {
        let defs = crate::expand::current_defs();
        let mut c = super::convert::Converter::new(&defs, params);
        let t = c.term_with(vec![(var.to_string(), Term::Sym(var.to_string()))], body).ok()?;
        match super::limit::limit(&t, var, &super::limit::Point::PlusInf, 0).ok()? {
            super::limit::Lim::Value(v) => super::ball::is_zero(&super::term::sub(v, Term::int(1)), &mut Vec::new()),
            super::limit::Lim::PlusInf | super::limit::Lim::MinusInf => Some(false),
        }
    });
    r
}
