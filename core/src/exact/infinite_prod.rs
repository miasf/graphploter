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
//! 3. 残った 2 次の既約な因数 $(k + h)^2 - Q$（根が複素数・無理数。$h$ が整数か半整数のとき）は、根の組 $\Gamma(n + \delta)\Gamma(n - \delta)$
//!    （$n = a + h$、$\delta^2 = Q$）を相補の公式で $\frac{\pi\delta}{\sin\pi\delta}$・$\frac{\pi}{\cos\pi\delta}$ にする。$Q < 0$ なら $\delta = is$ で
//!    $\sinh$・$\cosh$（$\prod_{k\ge1}\left(1+\frac{1}{k^2}\right) = \frac{\sinh\pi}{\pi}$。文書 19 の EL13 = D25 の 1）。3 次以上の既約な因数は求めない
//!
//! 項が有理関数でないときの形（文書 19 の EL13 = D25 の 2〜4）:
//! - パラメータの入る $1 - \frac{Q}{(k+\beta)^2}$（$Q$ は文字の式）: 3 の式で $\frac{\Gamma(n)^2}{\Gamma(n+\delta)\Gamma(n-\delta)}$（$\frac{\sin\pi c}{\pi c}$）
//! - 指数の形 $c^{f(k)}$（$c$ は正の数）: $c^{\sum f(k)}$（和は `infinite_sum`。SR1）
//! - 2 倍の打ち消し: $\prod_{k\ge1}\cos\frac{c}{2^k} = \frac{\sin c}{c}$（部分積 $\frac{\sin c}{2^N\sin(c/2^N)}$）、
//!   $\prod_{k\ge0}\left(1 + y^{2^k}\right) = \frac{1}{1-y}$（$\lvert y\rvert < 1$。部分積 $\frac{1 - y^{2^{N+1}}}{1-y}$）。下端のずれは $c$・$y$ に入れる
//!
//! どの形も、答えは呼び出し側（`exact::evaluate`）が数値の道と照らし合わせてから出す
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

// ---------------------------------------------------------------- 2 次の因数・パラメータ・指数の形・2 倍の打ち消し（文書 19 の EL13）

use super::term::{add, neg};

fn has_sym(t: &Term, x: &str) -> bool {
    let mut v = Vec::new();
    super::solve::collect_syms(t, &mut v);
    v.iter().any(|s| s == x)
}

fn factor_list(t: &Term) -> Vec<Term> {
    match t {
        Term::Mul(v) => v.clone(),
        other => vec![other.clone()],
    }
}

fn half() -> Rat {
    Rat::from_parts(Int::ONE, num::Nat::from(2u8))
}

/// $Q = r B^2$（$r$ は 0 でない有理数）に分ける。分けられなければ None
fn square_parts(q: &Term) -> Option<(Rat, Term)> {
    let mut r = Rat::ONE;
    let mut b = Vec::new();
    for f in factor_list(q) {
        match &f {
            Term::Num(c) => r *= c,
            Term::Pow(base, e) => {
                let e = e.as_rat().and_then(num::as_int).filter(|e| (e.clone() % Int::from(2)).is_zero())?;
                b.push(pow((**base).clone(), Term::Num(Rat::from(e / Int::from(2)))));
            }
            _ => return None,
        }
    }
    (!r.is_zero()).then(|| (r, mul(b)))
}

/// $\Gamma(n + \delta)\Gamma(n - \delta)$（$\delta^2 = Q$、$n$ は整数か半整数）。
/// $\Gamma(1+\delta)\Gamma(1-\delta) = \frac{\pi\delta}{\sin\pi\delta}$・$\Gamma(\frac12+\delta)\Gamma(\frac12-\delta) = \frac{\pi}{\cos\pi\delta}$ から $n$ までずらす。
/// ずらした分 $\prod_j\left((b_0+j)^2 - Q\right)$ は $\delta$ の符号によらない（$\delta$ を出さずに書ける）。
/// $Q = rB^2$ で $r < 0$ なら $\delta = isB$（$s = \sqrt{-r}$）で $\frac{\pi sB}{\sinh\pi sB}$・$\frac{\pi}{\cosh\pi sB}$
fn gamma_pair(n: &Rat, q: &Term) -> Result<Term, Stop> {
    let (r, b) = square_parts(q).ok_or_else(|| nf("2 次の因数の根を、平方根の形に書けません"))?;
    let integer = num::as_int(n).is_some();
    let b0 = if integer { Rat::ONE } else { half() };
    let m = num::as_int(&(n.clone() - &b0)).and_then(|m| i64::try_from(&m).ok()).filter(|m| m.abs() <= 10_000).ok_or_else(|| nf("2 次の因数のずれが大きすぎます"))?;
    let pi = Term::Atom(Atom::Pi);
    let (root, sin, cos) = if num::sign(&r) > 0 { (r, Func::Sin, Func::Cos) } else { (-r, Func::Sinh, Func::Cosh) };
    let d = mul(vec![pow(Term::Num(root), Term::Num(half())), b]);
    let pid = mul(vec![d.clone(), pi.clone()]);
    let base = if integer {
        mul(vec![pid.clone(), pow(call(sin, vec![pid]), Term::int(-1))])
    } else {
        mul(vec![pi, pow(call(cos, vec![pid]), Term::int(-1))])
    };
    // Γ(n ± δ) = Γ(b0 ± δ)·Π_{j=0}^{m−1}(b0 + j ± δ)（m ≥ 0）、Γ(b0 ± δ) / Π_{j=1}^{−m}(b0 − j ± δ)（m < 0）
    let mut shift = Vec::new();
    for j in 0..m.abs() {
        let x = if m >= 0 { b0.clone() + Rat::from(Int::from(j)) } else { b0.clone() - Rat::from(Int::from(j + 1)) };
        let f = add(vec![Term::Num(x.clone() * &x), neg(q.clone())]);
        shift.push(if m >= 0 { f } else { pow(f, Term::int(-1)) });
    }
    shift.push(base);
    Ok(mul(shift))
}

/// 2 次の既約な因数 $k^2 + bk + c$ の、$\Gamma(a + \beta_+)\Gamma(a + \beta_-)$（$\beta_\pm$ は $k^2 + bk + c = (k+\beta_+)(k+\beta_-)$ の根の符号を変えたもの）
fn quadratic_gammas(f: &Poly, a: &Rat) -> Result<Term, Stop> {
    let h = f.0[1].clone() * half();
    let q = h.clone() * &h - &f.0[0];
    let n = a.clone() + &h;
    if num::as_int(&(n.clone() * Rat::from(Int::from(2)))).is_none() {
        return Err(nf("2 次の因数の根の組が相補の公式の形にならない（k の係数が整数でない）ので、まだ求められません"));
    }
    gamma_pair(&n, &Term::Num(q))
}

/// 正の整数か半整数 $n$ の $\Gamma(n)^2$
fn gamma_squared(n: &Rat) -> Result<Term, Stop> {
    let integer = num::as_int(n).is_some();
    let b0 = if integer { Rat::ONE } else { half() };
    let m = num::as_int(&(n.clone() - &b0)).and_then(|m| i64::try_from(&m).ok()).filter(|m| m.abs() <= 10_000).ok_or_else(|| nf("ガンマ関数の引数が大きすぎます"))?;
    if integer && m < 0 {
        return Err(nf("ガンマ関数の極に当たります"));
    }
    // Γ(b0 + m) = Γ(b0)·b0(b0 + 1)…(b0 + m − 1)（m < 0 なら割る）
    let mut g = Rat::ONE;
    for j in 0..m.abs() {
        if m >= 0 {
            g *= b0.clone() + Rat::from(Int::from(j));
        } else {
            g /= b0.clone() - Rat::from(Int::from(j + 1));
        }
    }
    let g2 = Term::Num(g.clone() * &g);
    Ok(if integer { g2 } else { mul(vec![g2, Term::Atom(Atom::Pi)]) })
}

/// 指数の形 $\prod c^{f(k)} = c^{\sum f(k)}$（$c$ は正の数。ほかの因子があれば、その積と別々に求めて掛ける）
fn exponent_form(t: &Term, k: &str, lo: &Int) -> Option<Result<Term, Stop>> {
    let mut exps = Vec::new();
    let mut rest = Vec::new();
    for f in factor_list(t) {
        match &f {
            Term::Pow(b, e) if !has_sym(b, k) && has_sym(e, k) && super::term::is_positive_number(b) => exps.push(((**b).clone(), (**e).clone())),
            Term::Fn(Func::Exp, v) if v.len() == 1 && has_sym(&v[0], k) => exps.push((Term::Atom(Atom::E), v[0].clone())),
            _ => rest.push(f),
        }
    }
    if exps.is_empty() {
        return None;
    }
    // 因子が 1 つだけなら、和の発散はそのまま積の発散。ほかの因子と組なら、別々に発散しても全体は収束することがある（Π(1 + 1/k)e^{−1/k}）
    let alone = exps.len() == 1 && rest.is_empty();
    let mut out = Vec::new();
    for (b, e) in exps {
        match super::infinite_sum::infinite_sum(&e, k, lo) {
            Ok(s) => out.push(pow(b, s)),
            Err(Stop::TimeUp) => return Some(Err(Stop::TimeUp)),
            Err(Stop::NotExist(_)) if alone => return Some(Err(Stop::NotExist("指数の和 Σf(k) が収束しないので、∞ までの積 Πc^{f(k)} も収束しません".into()))),
            Err(_) => return Some(Err(nf("指数の和 Σf(k) が求められないので、まだ求められません"))),
        }
    }
    if !rest.is_empty() {
        match infinite_prod(&mul(rest), k, lo) {
            Ok(v) => out.push(v),
            Err(Stop::TimeUp) => return Some(Err(Stop::TimeUp)),
            Err(_) => return Some(Err(nf("指数の形の因子と残りの因子を別々には求められないので、まだ求められません"))),
        }
    }
    Some(Ok(mul(out)))
}

/// 添字に整数 $lo + j$ を入れた式
fn at(t: &Term, k: &str, lo: &Int, j: i64) -> Term {
    super::diff::subst(t, k, &Term::Num(Rat::from(lo.clone() + Int::from(j))))
}

/// $\prod_{k\ge a}\cos\frac{c}{2^k}$: 引数が $A, \frac{A}{2}, \frac{A}{4}, \dots$（$A$ は $k = a$ の引数）なら $\frac{\sin 2A}{2A}$
fn halving_cos(t: &Term, k: &str, lo: &Int) -> Option<Result<Term, Stop>> {
    let Term::Fn(Func::Cos, v) = t else { return None };
    let [arg] = v.as_slice() else { return None };
    if !has_sym(arg, k) {
        return None;
    }
    let a0 = at(arg, k, lo, 0);
    if has_sym(&a0, k) {
        return None;
    }
    // 引数が k ごとに半分になること（8 つの添字で、式として等しい）
    for j in 1..=8i64 {
        let want = mul(vec![a0.clone(), Term::Num(Rat::from_parts(Int::ONE, num::Nat::from(2u8).pow(j as usize)))]);
        if !add(vec![at(arg, k, lo, j), neg(want)]).is_zero() {
            return None;
        }
    }
    if a0.is_zero() {
        return Some(Ok(Term::one()));
    }
    // Π_{j≥0} cos(A/2^j) = cos A · sin A / A = sin 2A / (2A)
    let c = mul(vec![Term::int(2), a0]);
    Some(Ok(mul(vec![call(Func::Sin, vec![c.clone()]), pow(c, Term::int(-1))])))
}

/// $\prod_{k\ge a}(1 + X(k))$ で $X(k+1) = X(k)^2$: $y = X(a)$ が数で $\lvert y\rvert < 1$ なら $\frac{1}{1-y}$
fn halving_power(t: &Term, k: &str, lo: &Int) -> Option<Result<Term, Stop>> {
    let x = add(vec![t.clone(), Term::int(-1)]);
    if !has_sym(&x, k) {
        return None;
    }
    let y = at(&x, k, lo, 0);
    if !y.is_number() {
        return None;
    }
    // 2 乗になっていくこと（6 つの添字で、式として等しい）
    for j in 0..6i64 {
        if !add(vec![at(&x, k, lo, j + 1), neg(pow(at(&x, k, lo, j), Term::int(2)))]).is_zero() {
            return None;
        }
    }
    let (re, im) = super::ball::value(&y, 64).ok()?.to_f64();
    if !(re.hypot(im) < 1.0) {
        return None;
    }
    // 部分積 Π_{j=0}^{N}(1 + y^{2^j}) = (1 − y^{2^{N+1}})/(1 − y)
    Some(Ok(pow(add(vec![Term::one(), neg(y)]), Term::int(-1))))
}

/// パラメータの入る $\prod_{k\ge a}\left(1 - \frac{Q}{(k+\beta)^2}\right)$（$Q$ は添字を含まない文字の式）
fn parameter_form(t: &Term, k: &str, lo: &Int) -> Option<Result<Term, Stop>> {
    let mut syms = Vec::new();
    super::solve::collect_syms(t, &mut syms);
    syms.retain(|s| s != k);
    if syms.is_empty() {
        return None;
    }
    // 文字に有理数を入れた積がどれも (k + β)² − Q_s / (k + β)²（β は同じ）の形か
    let samples = [Rat::from_parts(Int::from(3), num::Nat::from(7u8)), Rat::from_parts(Int::from(-5), num::Nat::from(11u8)), Rat::from_parts(Int::from(2), num::Nat::from(13u8))];
    let put = |s: usize| -> Term {
        syms.iter().enumerate().fold(t.clone(), |acc, (i, x)| super::diff::subst(&acc, x, &Term::Num(samples[(s + i) % 3].clone() + Rat::from(Int::from(i as i64)))))
    };
    let mut beta: Option<Rat> = None;
    for s in 0..3 {
        let (n, d) = reduced(&put(s), k)?;
        if n.deg() != 2 || d.deg() != 2 || n.lc() != d.lc() {
            return None;
        }
        let (n, d) = (n.monic(), d.monic());
        let b = d.0[1].clone() * half();
        if d.0[0] != b.clone() * &b || n.0[1] != d.0[1] || beta.as_ref().is_some_and(|x| *x != b) {
            return None;
        }
        beta = Some(b);
    }
    let beta = beta?;
    let n0 = Rat::from(lo.clone()) + &beta;
    if num::as_int(&(n0.clone() * Rat::from(Int::from(2)))).is_none() {
        return Some(Err(nf("項の (k + β)² の β が整数でも半整数でもないので、まだ求められません")));
    }
    if num::as_int(&n0).is_some_and(|n| n <= Int::ZERO) {
        return Some(Err(nf("項の分母が 0 になる k があります")));
    }
    // Q = (1 − t(a))(a + β)²
    let q = mul(vec![add(vec![Term::one(), neg(at(t, k, lo, 0))]), Term::Num(n0.clone() * &n0)]);
    let value = (|| Ok::<Term, Stop>(mul(vec![gamma_squared(&n0)?, pow(gamma_pair(&n0, &q)?, Term::int(-1))])))();
    let value = match value {
        Ok(v) => v,
        Err(e) => return Some(Err(e)),
    };
    // 確かめ: 文字に有理数を入れた値が、有理関数の道（1 次の因数の Γ の比）と同じ
    for s in 0..3 {
        let direct = infinite_prod(&put(s), k, lo).ok()?;
        let closed = syms.iter().enumerate().fold(value.clone(), |acc, (i, x)| super::diff::subst(&acc, x, &Term::Num(samples[(s + i) % 3].clone() + Rat::from(Int::from(i as i64)))));
        let (Ok(u), Ok(w)) = (super::ball::value(&direct, 64), super::ball::value(&closed, 64)) else { return None };
        let ((ur, ui), (wr, wi)) = (u.to_f64(), w.to_f64());
        if (ur - wr).hypot(ui - wi) > 1e-12 * ur.hypot(ui).max(1.0) {
            return Some(Err(nf("パラメータの入る積の閉じた形の確かめに失敗しました")));
        }
    }
    Some(Ok(value))
}

/// 項が $k$ の有理関数でない積（パラメータ・指数の形・2 倍の打ち消し）
fn other_forms(t: &Term, k: &str, lo: &Int) -> Result<Term, Stop> {
    for form in [exponent_form, halving_cos, halving_power, parameter_form] {
        if let Some(r) = form(t, k, lo) {
            return r;
        }
    }
    Err(nf("この形の積はまだ求められません（項が k の有理関数・c^{f(k)}・cos(c/2^k)・1 + y^{2^k}・1 − Q/(k+β)² のものだけ）"))
}

/// $\prod_{k \ge lo}^{\infty} t$
pub fn infinite_prod(t: &Term, k: &str, lo: &Int) -> Result<Term, Stop> {
    let Some((n, d)) = reduced(t, k) else { return other_forms(t, k, lo) };
    let budget = Budget::new(5_000_000);
    if n.is_zero() {
        return Ok(Term::zero());
    }
    // 範囲の中に分母の 0 があれば値は無い。分子の 0 があれば、そこから先の部分積はすべて 0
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
        // 理由の一言は値の注と同じ（文書 22 の RC1・D12）
        -1 => return Err(Stop::NotExist(format!("項が 1 − c/k（c > 0）の形なので、∞ までの積は 0 に発散します（{}）", crate::product::PROD_ZERO_WHY))),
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
    // 2. 残りは 1 次の因数 k + α だけなら Γ(a + β_j) / Γ(a + α_i)。2 次の因数は根の組の Γ の積（文書 19 の EL13。分子の因数の Γ は分母に入る）
    if top.iter().chain(&bottom).any(|f| f.deg() > 2) {
        return Err(nf("項の分子・分母に、ずらしても消えない 3 次以上の因数があるので、まだ求められません"));
    }
    let mut quadratic = Vec::new();
    for (list, upper) in [(&mut top, false), (&mut bottom, true)] {
        for f in list.iter().filter(|f| f.deg() == 2) {
            let g = quadratic_gammas(f, &a)?;
            quadratic.push(if upper { g } else { pow(g, Term::int(-1)) });
        }
        list.retain(|f| f.deg() == 1);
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
    parts.extend(quadratic);
    Ok(mul(parts))
}

/// 素数全体の積の厳密値（文書 19 の EL14 = D25 の 5。オイラー積）。項 $a_p$ が $1 \pm p^{-s}$・$(1 \pm p^{-s})^{-1}$（$s \ge 2$ は整数）なら
/// $\prod_p \frac{1}{1 - p^{-s}} = \zeta(s)$、$\prod_p (1 + p^{-s}) = \frac{\zeta(s)}{\zeta(2s)}$、$\prod_p (1 - p^{-s}) = \frac{1}{\zeta(s)}$、
/// $\prod_p \frac{1}{1 + p^{-s}} = \frac{\zeta(2s)}{\zeta(s)}$（偶数の $s$ は $\zeta$ の値で $\frac{\pi^2}{6}$ など）。
/// 形は $p = 2, 3$ の値から $\pm$ と $s$ を決め、$p = 2, 3, 5, 7, 11, 13$ で $a_p^{\pm1} - 1 \mp p^{-s}$ が 0 になること（[`super::ball::is_zero`]）で確かめる。
/// `p` は項の添字の文字、`from` は素数の下の端（2 より大きいものは求めない）。素数の和（素数ゼータ関数）は見つからない。
/// 整数でない $s$（スライダーの 2.5 など）は、$\zeta(s)$ の高い精度の値が無く照らし合わせられないので求めない
pub fn euler_product(t: &Term, p: &str, from: i64, sum: bool) -> Result<Term, Stop> {
    use super::term::sub;
    if sum {
        return Err(nf("素数全体の和の閉じた形はまだ求められません（素数ゼータ関数）"));
    }
    if from > 2 {
        return Err(nf("2 より大きい素数から始まる積の閉じた形はまだ求められません"));
    }
    let at = |q: i64| super::diff::subst(t, p, &Term::int(q));
    let real = |x: &Term| super::ball::value(x, 128).ok().map(|b| b.to_f64()).filter(|(_, im)| *im == 0.0).map(|(re, _)| re);
    for m in [-1i64, 1] {
        // h(q) = a_q^m − 1（= ±q^{−s} のはず）
        let h = |q: i64| sub(pow(at(q), Term::int(m)), Term::one());
        let (Some(h2), Some(h3)) = (real(&h(2)), real(&h(3))) else { continue };
        if h2 == 0.0 || h2.signum() != h3.signum() || !h2.is_finite() || !h3.is_finite() {
            continue;
        }
        let s = -h2.abs().log2();
        if (s + h3.abs().ln() / 3f64.ln()).abs() > 1e-9 || (s - s.round()).abs() > 1e-9 || s.round() < 2.0 {
            continue;
        }
        let s = Rat::from(Int::from(s.round() as i64));
        let sign = if h2 > 0.0 { 1 } else { -1 };
        let mut rules = Vec::new();
        let agrees = [2, 3, 5, 7, 11, 13].iter().all(|&q| {
            let d = sub(h(q), mul(vec![Term::int(sign), pow(Term::int(q), Term::Num(-s.clone()))]));
            super::ball::is_zero(&d, &mut rules) == Some(true)
        });
        if !agrees {
            continue;
        }
        let zeta = |x: Rat| call(Func::Zeta, vec![Term::Num(x)]);
        let double = s.clone() * Rat::from(Int::from(2));
        let inv = |x: Term| pow(x, Term::int(-1));
        return Ok(match (m, sign) {
            (-1, -1) => zeta(s),
            (1, 1) => mul(vec![zeta(s), inv(zeta(double))]),
            (1, _) => inv(zeta(s)),
            _ => mul(vec![zeta(double), inv(zeta(s))]),
        });
    }
    Err(nf("素数全体の積の閉じた形は、項が 1 ± p^{−s}・1/(1 ± p^{−s})（s は 2 以上の整数）のものだけ求められます"))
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
