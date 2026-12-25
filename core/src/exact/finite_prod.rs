//! 端が文字の有限の積の閉じた形（計画 `docs/plan-ellipsis.md` = 文書 19 の EL12。決めたことの D24）。
//!
//! $\prod_{k=a}^{n} t(k)$ の端が文字のとき、その文字の式で閉じた形を出す（有限和の閉じた形 `finite_sum.rs` の積の版）。手順:
//! 1. 項を掛け算の因子に分ける。$k$ を含まない因子 $c$ は $c^{n-a+1}$、指数の形 $c^{f(k)}$ は $c^{\sum f(k)}$
//!    （和は `finite_sum::closed_form`）、残りは $k$ の有理関数にまとめる
//! 2. 有理関数は約してから、最高次の係数の比 $\ell$ を $\ell^{n-a+1}$ に出し、モニックな既約な因数に分ける。
//!    範囲の中に項の 0・分母の 0 になる整数 $k \ge a$ があれば見つからないにする（端が文字なので場合分けしない）
//! 3. 2 次以上の因数は、ずらすと重なる組（分子 $f$・分母 $f(k+m)$）だけ打ち消す
//!    （$\prod_{k=a}^{n}\frac{f(k)}{f(k+m)} = \frac{f(a)\cdots f(a+m-1)}{f(n+1)\cdots f(n+m)}$。`infinite_prod.rs` の 1 と同じ）。残れば見つからない
//! 4. 1 次の因数 $k + \alpha$ は $\prod_{k=a}^{n}(k+\alpha) = \frac{\Gamma(n+1+\alpha)}{\Gamma(a+\alpha)}$。ガンマ関数を
//!    「文字の部分」と「定数の小数部分」でまとめ、分子と分母で組にして多項式に直す（$\frac{\Gamma(n+2)}{\Gamma(n+1)} = n+1$）
//! 5. 答えの形（D24）: 残ったガンマ関数の引数が「文字 + 整数」なら階乗（$\Gamma(n+1) = n!$）、
//!    「文字 + 半整数」なら $\Gamma(M+\frac12) = \frac{(2M)!\sqrt\pi}{4^{M} M!}$（$\sqrt\pi$ は定数の $\Gamma(\frac12)$ と打ち消し合う）、
//!    ほかは $\Gamma$ のまま。同じ底の累乗は指数を足す（$4^{M}$ は $2^{2M}$ にそろえる）
//! 6. 確かめ: 端の文字に数を入れた 15 通り以上で、項を 1 つずつ厳密に掛けた値と同じ（通らなければ答えを出さない）

use super::finite_sum::{self, Closed};
use super::infinite_prod::{monic_factors, reduced, shift_between};
use super::latex::to_engine;
use super::num::{self, Int, Nat, Rat};
use super::poly::{self, Poly};
use super::term::{add, call, mul, neg, pow, Atom, Term};
use super::{ball, Budget, Stop};
use crate::functions::Func;

fn nf(msg: impl Into<String>) -> Stop {
    Stop::NotFound(msg.into())
}

fn ri(n: i64) -> Rat {
    Rat::from(Int::from(n))
}

fn has(t: &Term, x: &str) -> bool {
    match t {
        Term::Sym(s) => s == x,
        Term::Num(_) | Term::Atom(_) => false,
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) | Term::Tuple(v) | Term::List(v) | Term::Matrix(_, _, v) => v.iter().any(|a| has(a, x)),
        Term::Pow(b, e) => has(b, x) || has(e, x),
    }
}

fn factors_of(t: &Term) -> Vec<Term> {
    match t {
        Term::Mul(v) => v.clone(),
        other => vec![other.clone()],
    }
}

/// 小数部分（$b - \lfloor b\rfloor$）
fn frac(b: &Rat) -> Rat {
    b.clone() - Rat::from(b.clone().floor())
}

fn is_half_integer(q: &Rat) -> bool {
    *q.denominator() == Nat::from(2u8)
}

/// 式を「数でない部分 + 有理数」に分ける
fn split_const(t: &Term) -> (Term, Rat) {
    match t {
        Term::Num(q) => (Term::zero(), q.clone()),
        Term::Add(v) => {
            let (c, rest): (Vec<Term>, Vec<Term>) = v.iter().cloned().partition(|a| a.as_rat().is_some());
            let c = c.iter().filter_map(|a| a.as_rat().cloned()).fold(Rat::ZERO, |acc, q| acc + q);
            (add(rest), c)
        }
        other => (other.clone(), Rat::ZERO),
    }
}

/// 多項式 `f`（変数 `k`）に式 `x` を入れた値
fn poly_at(f: &Poly, k: &str, x: &Term) -> Term {
    super::diff::subst(&poly::from_poly(f, k), k, x)
}

/// 正の整数 $m$ の $(m-1)! = \Gamma(m)$
fn gamma_int(m: &Int, budget: &Budget) -> Result<Rat, Stop> {
    let m = u64::try_from(&(m.clone() - Int::ONE)).map_err(|_| nf("ガンマ関数の引数が大きすぎます"))?;
    if m > 100_000 {
        return Err(nf("ガンマ関数の引数が大きすぎます"));
    }
    Ok(Rat::from(num::factorial(m, budget).map_err(|_| Stop::TimeUp)?))
}

/// 半整数 $c$ の $\Gamma(c) / \sqrt\pi$（有理数）
fn gamma_half_over_sqrt_pi(c: &Rat, budget: &Budget) -> Result<Rat, Stop> {
    // c = j + 1/2。j ≥ 0: (2j)! / (4^j j!)、j < 0（m = −j）: (−4)^m m! / (2m)!
    let j = i64::try_from(&(c.clone() - Rat::from_parts(Int::ONE, Nat::from(2u8))).floor()).map_err(|_| nf("ガンマ関数の引数が大きすぎます"))?;
    if j.abs() > 50_000 {
        return Err(nf("ガンマ関数の引数が大きすぎます"));
    }
    let fact = |m: u64| num::factorial(m, budget).map_err(|_| Stop::TimeUp);
    Ok(if j >= 0 {
        let j = j as u64;
        Rat::from_parts_signed(fact(2 * j)?, Int::from(4).pow(j as usize) * fact(j)?)
    } else {
        let m = (-j) as u64;
        Rat::from_parts_signed(Int::from(-4).pow(m as usize) * fact(m)?, fact(2 * m)?)
    })
}

/// 掛け合わせる材料
struct Parts {
    /// 有理数の係数
    coef: Rat,
    /// 端の文字の有理式の因子
    rational: Vec<Term>,
    /// 累乗（底, 指数）
    powers: Vec<(Term, Term)>,
    /// ガンマ関数（引数, 冪 ±1）
    gammas: Vec<(Term, i64)>,
}

/// 有理関数 $\frac{n(k)}{d(k)}$ の部分（手順の 2〜4）
fn rational_part(n: &Poly, d: &Poly, k: &str, lo: &Term, hi: &Term, count: &Term, parts: &mut Parts, rules: &mut Vec<&'static str>, budget: &Budget) -> Result<(), Stop> {
    if n.is_zero() {
        return Err(nf("項が 0 なので、積は端によって 0 か 1 です（端が文字なので場合分けしません）"));
    }
    // 範囲の中の 0: 下端が数ならそれ以上の整数の根、文字なら整数の根があるだけで見つからないにする
    let lo_int = lo.as_rat().and_then(num::as_int);
    for (p, what) in [(n, "項が 0"), (d, "項の分母が 0")] {
        let roots = poly::rational_roots(p, budget).map_err(|_| Stop::TimeUp)?;
        if roots.iter().filter_map(num::as_int).any(|r| lo_int.as_ref().is_none_or(|a| r >= *a)) {
            return Err(nf(format!("{what} になる k が範囲に入ることがあるので、閉じた形は出しません（端が文字なので場合分けしません）")));
        }
    }
    // 最高次の係数の比 ℓ は ℓ^{n−a+1}
    let lc = n.lc() / d.lc();
    if lc != Rat::ONE {
        if num::sign(&lc) < 0 {
            parts.powers.push((Term::int(-1), count.clone()));
        }
        let abs = if num::sign(&lc) < 0 { -lc } else { lc };
        if abs != Rat::ONE {
            parts.powers.push((Term::Num(abs), count.clone()));
        }
    }
    let (n, d) = (n.monic(), d.monic());
    let (Some(mut top), Some(mut bottom)) = (monic_factors(&n, budget), monic_factors(&d, budget)) else {
        return Err(nf("項の分子・分母を因数分解できません"));
    };
    // 3. 2 次以上の因数で、ずらすと重なる組
    let upper = add(vec![hi.clone(), Term::one()]);
    let mut i = 0;
    while i < top.len() {
        if top[i].deg() < 2 {
            i += 1;
            continue;
        }
        let Some((j, m)) = bottom.iter().enumerate().find_map(|(j, g)| shift_between(&top[i], g).filter(|m| *m != 0 && m.abs() <= 200).map(|m| (j, m))) else {
            i += 1;
            continue;
        };
        let f = top.remove(i);
        bottom.remove(j);
        // m > 0: Π f(k)/f(k+m) = f(a)…f(a+m−1) / (f(n+1)…f(n+m))。m < 0（p = −m）: f(n)…f(n−p+1) / (f(a−1)…f(a−p))
        let p = m.abs();
        for s in 0..p {
            let (up, down) = if m > 0 {
                (add(vec![lo.clone(), Term::int(s)]), add(vec![upper.clone(), Term::int(s)]))
            } else {
                (add(vec![hi.clone(), Term::int(-s)]), add(vec![lo.clone(), Term::int(-s - 1)]))
            };
            parts.rational.push(poly_at(&f, k, &up));
            parts.rational.push(pow(poly_at(&f, k, &down), Term::int(-1)));
        }
        rules.push("ずらすと重なる因数を打ち消した（望遠鏡の形）");
    }
    if top.iter().chain(&bottom).any(|f| f.deg() != 1) {
        return Err(nf("項の分子・分母に、ずらしても消えない 2 次以上の因数があるので、まだ求められません"));
    }
    // 4. Π_{k=a}^{n}(k + α) = Γ(n + 1 + α) / Γ(a + α)
    for (list, sign) in [(&top, 1i64), (&bottom, -1i64)] {
        for f in list.iter() {
            let alpha = f.0[0].clone();
            parts.gammas.push((add(vec![upper.clone(), Term::Num(alpha.clone())]), sign));
            parts.gammas.push((add(vec![lo.clone(), Term::Num(alpha)]), -sign));
        }
    }
    if !top.is_empty() || !bottom.is_empty() {
        rules.push("1 次の因数ごとにガンマ関数の比 Γ(n+1+α)/Γ(a+α)");
    }
    Ok(())
}

/// 底をそろえる（$\frac1m$ は $m^{-e}$、$4^{e}$ は $2^{2e}$）
fn normal_base(b: Term, e: Term) -> (Term, Term) {
    let Some(q) = b.as_rat().filter(|q| num::sign(q) > 0).cloned() else { return (b, e) };
    let (mut base, mut e) = if *q.numerator() == Int::ONE && *q.denominator() != Nat::ONE {
        (Int::from(q.denominator().clone()), neg(e))
    } else if let Some(i) = num::as_int(&q) {
        (i, e)
    } else {
        return (b, e);
    };
    if base > Int::ONE {
        for j in (2..=64usize).rev() {
            if let Some(r) = num::exact_root(&base, j).filter(|r| *r > Int::ONE) {
                base = r;
                e = mul(vec![Term::int(j as i64), e]);
                break;
            }
        }
    }
    (Term::Num(Rat::from(base)), e)
}

/// 端の文字 1 つの多項式・有理式なら (係数, 因数分解した形)
fn factored_in(t: &Term, syms: &[String], budget: &Budget) -> (Rat, Term) {
    let [n] = syms else { return (Rat::ONE, t.clone()) };
    match poly::to_rational(t, n) {
        Some((p, q)) if !p.is_zero() => finite_sum::factored(&p, &q, n, budget),
        _ => (Rat::ONE, t.clone()),
    }
}

/// 文字の部分 $S$ のガンマ関数 $\Gamma(S + c)^{pw}$ の並びを、組 ($S$, $c$ の小数部分) ごとに 1 つの $\Gamma(S + c_0)^{\sum pw}$ にまとめる。
/// $\Gamma(S + c) = \Gamma(S + c_0)(S + c_0)(S + c_0 + 1)\cdots(S + c - 1)$ の多項式は `rational` に入れる。
/// $c_0$ はいちばん小さい $c$（整数の組で 1 以上の $c$ があれば 1 以上にそろえる。$n! = \Gamma(n+1)$ と書けるように）
fn merge_gammas(items: Vec<(Term, Rat, i64)>, rational: &mut Vec<Term>) -> Result<Vec<(Term, Rat, i64)>, Stop> {
    let mut groups: Vec<(Term, Rat, Vec<(Rat, i64)>)> = Vec::new();
    for (s, c, pw) in items {
        let fr = frac(&c);
        match groups.iter_mut().find(|(ss, ff, _)| *ss == s && *ff == fr) {
            Some(g) => g.2.push((c, pw)),
            None => groups.push((s, fr, vec![(c, pw)])),
        }
    }
    let mut out = Vec::new();
    for (s, fr, list) in groups {
        let min = list.iter().map(|(c, _)| c.clone()).min().unwrap();
        let c0 = if fr.is_zero() && min < Rat::ONE && list.iter().any(|(c, _)| *c >= Rat::ONE) { Rat::ONE } else { min };
        let mut net = 0i64;
        for (c, pw) in list {
            net += pw;
            let m = num::as_int(&(c.clone() - &c0)).and_then(|m| i64::try_from(&m).ok()).filter(|m| m.abs() <= 10_000).ok_or_else(|| nf("ガンマ関数の引数の差が大きすぎます"))?;
            // m ≥ 0: Γ(S+c) = Γ(S+c0)·(S+c0)…(S+c−1)、m < 0: Γ(S+c) = Γ(S+c0) / ((S+c)…(S+c0−1))
            let (start, e) = if m >= 0 { (c0.clone(), pw) } else { (c.clone(), -pw) };
            for j in 0..m.abs() {
                rational.push(pow(add(vec![s.clone(), Term::Num(start.clone() + ri(j))]), Term::int(e)));
            }
        }
        if net != 0 {
            out.push((s, c0, net));
        }
    }
    Ok(out)
}

/// 単一の端の文字 `n` で、$\Gamma(S + c)^{\pm1}$ に有理式の因子 $S + c$ などを入れる（$(n+1)\,n! = (n+1)!$。`finite_sum.rs` の `absorb_gamma` と同じ考え）
fn absorb(kernels: &mut [(Term, Rat, i64)], p: &mut Poly, q: &mut Poly, n: &str) {
    for (s, c, pw) in kernels.iter_mut() {
        if pw.abs() != 1 || !c.denominator().is_one() {
            continue;
        }
        let Some(sp) = poly::to_poly(s, n).filter(|sp| sp.deg() == 1) else { continue };
        let lin = |c: &Rat| sp.add(&Poly::constant(c.clone()));
        let divides = |x: &Poly, d: &Poly| x.divrem(d).1.is_zero();
        for _ in 0..64 {
            let (at, below) = (lin(c), lin(&(c.clone() - Rat::ONE)));
            // Γ(S+c)·(S+c) = Γ(S+c+1)、Γ(S+c)/(S+c−1) = Γ(S+c−1)（階乗と書ける 1 以上の間だけ下げる）
            let (up_from, down_from) = if *pw > 0 { (&mut *p, &mut *q) } else { (&mut *q, &mut *p) };
            if divides(up_from, &at) {
                *up_from = up_from.divrem(&at).0;
                *c += Rat::ONE;
            } else if *c > Rat::ONE && divides(down_from, &below) {
                *down_from = down_from.divrem(&below).0;
                *c -= Rat::ONE;
            } else {
                break;
            }
        }
    }
}

/// 材料を 1 つの式に（手順の 4・5）
fn assemble(mut parts: Parts, syms: &[String], budget: &Budget) -> Result<Term, Stop> {
    let mut sqrt_pi = 0i64;
    let mut symbolic = Vec::new();
    let mut others = Vec::new();
    for (arg, pw) in std::mem::take(&mut parts.gammas) {
        let (s, c) = split_const(&arg);
        if !s.is_zero() {
            symbolic.push((s, c, pw));
            continue;
        }
        // 定数のガンマ関数: 正の整数は階乗、半整数は 有理数 × √π
        if let Some(m) = num::as_int(&c) {
            if m <= Int::ZERO {
                return Err(nf("ガンマ関数の極に当たります"));
            }
            let v = gamma_int(&m, budget)?;
            parts.coef = if pw > 0 { parts.coef.clone() * v } else { parts.coef.clone() / v };
        } else if is_half_integer(&c) {
            let v = gamma_half_over_sqrt_pi(&c, budget)?;
            parts.coef = if pw > 0 { parts.coef.clone() * v } else { parts.coef.clone() / v };
            sqrt_pi += pw;
        } else {
            others.push((c, pw));
        }
    }
    // 定数の Γ(1/3) などは約してから残す
    let mut consts: Vec<(Rat, i64)> = Vec::new();
    for (c, pw) in others {
        match consts.iter_mut().find(|(cc, _)| *cc == c) {
            Some(e) => e.1 += pw,
            None => consts.push((c, pw)),
        }
    }
    // 文字のガンマ関数をまとめ、半整数は 2 倍の公式で階乗に:
    // Γ(M + 1/2) = √π Γ(2M + 1) / (4^M Γ(M + 1))、M = S + j が 1 以上ずれていれば Γ(M + 1/2) = 2^{1−2M} √π Γ(2M) / Γ(M)
    let merged = merge_gammas(symbolic, &mut parts.rational)?;
    let mut ints = Vec::new();
    for (s, c, pw) in merged {
        if !is_half_integer(&c) {
            ints.push((s, c, pw));
            continue;
        }
        let j = c - Rat::from_parts(Int::ONE, Nat::from(2u8));
        let big_m = add(vec![s.clone(), Term::Num(j.clone())]);
        let two_m = mul(vec![Term::int(2), s.clone()]);
        if j >= Rat::ONE {
            ints.push((two_m, j.clone() * ri(2), pw));
            ints.push((s, j, -pw));
            parts.powers.push((Term::int(2), mul(vec![Term::int(pw), add(vec![Term::one(), mul(vec![Term::int(-2), big_m])])])));
        } else {
            ints.push((two_m, j.clone() * ri(2) + Rat::ONE, pw));
            ints.push((s, j + Rat::ONE, -pw));
            parts.powers.push((Term::int(4), mul(vec![Term::int(-pw), big_m])));
        }
        sqrt_pi += pw;
    }
    let mut kernels = merge_gammas(ints, &mut parts.rational)?;
    if sqrt_pi != 0 {
        parts.powers.push((Term::Atom(Atom::Pi), Term::rat(sqrt_pi, 2)));
    }
    // 有理式（端の文字 1 つなら、階乗に入る因子を入れてから因数分解）
    let rational = mul(std::mem::take(&mut parts.rational));
    let (c, rational) = match syms {
        [n] => match poly::to_rational(&rational, n) {
            Some((mut p, mut q)) if !p.is_zero() => {
                absorb(&mut kernels, &mut p, &mut q, n);
                finite_sum::factored(&p, &q, n, budget)
            }
            _ => (Rat::ONE, rational),
        },
        _ => (Rat::ONE, rational),
    };
    let mut coef = parts.coef * c;
    // 同じ底の累乗をまとめる
    let mut merged: Vec<(Term, Vec<Term>)> = Vec::new();
    for (b, e) in std::mem::take(&mut parts.powers) {
        let (b, e) = normal_base(b, e);
        match merged.iter_mut().find(|(bb, _)| *bb == b) {
            Some(m) => m.1.push(e),
            None => merged.push((b, vec![e])),
        }
    }
    let mut powers = Vec::new();
    for (b, es) in merged {
        let mut e = add(es);
        if e.is_zero() || b.is_one() {
            continue;
        }
        // 係数の中の底を指数に入れる（2 · 2^{n} → 2^{n+1}。指数が文字を含むときだけ）
        if let Some(bi) = b.as_rat().and_then(num::as_int).filter(|v| *v > Int::ONE && !e.is_number()) {
            let bq = Rat::from(bi.clone());
            for _ in 0..64 {
                if coef.is_zero() || !(coef.numerator().clone() % bi.clone()).is_zero() {
                    break;
                }
                coef = coef / bq.clone();
                e = add(vec![e, Term::one()]);
            }
            for _ in 0..64 {
                if !(Int::from(coef.denominator().clone()) % bi.clone()).is_zero() {
                    break;
                }
                coef = coef * bq.clone();
                e = add(vec![e, Term::int(-1)]);
            }
        }
        let (ce, re) = factored_in(&e, syms, budget);
        powers.push(pow(b, finite_sum::pack_with(ce, re, Term::one())));
    }
    let mut out = vec![Term::Num(coef), rational];
    out.extend(powers);
    out.extend(kernels.into_iter().map(|(s, c, pw)| pow(call(Func::Gamma, vec![add(vec![s, Term::Num(c)])]), Term::int(pw))));
    out.extend(consts.into_iter().filter(|(_, pw)| *pw != 0).map(|(c, pw)| pow(call(Func::Gamma, vec![Term::Num(c)]), Term::int(pw))));
    Ok(mul(out))
}

/// 引数の差が小さい整数のガンマ関数（階乗）を、いちばん小さい引数のものにそろえる: $(n+1)!=(n+1)\,n!$。両方が決まる所では、いつも等しい
pub(crate) fn common_gamma(t: &Term) -> Term {
    const FAR: i64 = 20;
    fn arguments(t: &Term, out: &mut Vec<(Term, Rat)>) {
        match t {
            Term::Fn(f, v) => {
                if let (Func::Gamma, [a]) = (f, v.as_slice()) {
                    out.push(split_const(a));
                }
                v.iter().for_each(|x| arguments(x, out));
            }
            Term::Add(v) | Term::Mul(v) => v.iter().for_each(|x| arguments(x, out)),
            Term::Pow(b, e) => {
                arguments(b, out);
                arguments(e, out);
            }
            _ => {}
        }
    }
    fn lower(t: &Term, all: &[(Term, Rat)]) -> Term {
        let each = |v: &[Term]| v.iter().map(|x| lower(x, all)).collect::<Vec<_>>();
        match t {
            Term::Fn(Func::Gamma, a) if a.len() == 1 => {
                let (s, c) = split_const(&a[0]);
                let steps = |low: &Rat| num::as_int(&(c.clone() - low)).and_then(|m| i64::try_from(&m).ok());
                let low = all.iter().filter(|(t, low)| *t == s && steps(low).is_some_and(|m| (0..=FAR).contains(&m))).map(|(_, low)| low).min();
                match low.and_then(|low| steps(low).map(|m| (low, m))) {
                    Some((low, m)) if !s.is_zero() && m > 0 => {
                        let at = |j: i64| add(vec![s.clone(), Term::Num(low.clone() + ri(j))]);
                        mul((0..m).map(at).chain([call(Func::Gamma, vec![at(0)])]).collect())
                    }
                    _ => t.clone(),
                }
            }
            Term::Fn(f, v) => call(*f, each(v)),
            Term::Add(v) => add(each(v)),
            Term::Mul(v) => mul(each(v)),
            Term::Pow(b, e) => pow(lower(b, all), lower(e, all)),
            other => other.clone(),
        }
    }
    let mut all = Vec::new();
    arguments(t, &mut all);
    if all.len() < 2 { t.clone() } else { lower(t, &all) }
}

/// 確かめのため、正の整数の引数のガンマ関数を階乗に
fn gamma_values(t: &Term, budget: &Budget) -> Term {
    match t {
        Term::Fn(Func::Gamma, a) if a.len() == 1 => {
            if let Some(m) = a[0].as_rat().and_then(num::as_int).filter(|m| *m > Int::ZERO && *m <= Int::from(100_000)) {
                if let Ok(v) = gamma_int(&m, budget) {
                    return Term::Num(v);
                }
            }
            t.clone()
        }
        Term::Add(v) => add(v.iter().map(|x| gamma_values(x, budget)).collect()),
        Term::Mul(v) => mul(v.iter().map(|x| gamma_values(x, budget)).collect()),
        Term::Pow(b, e) => pow(gamma_values(b, budget), gamma_values(e, budget)),
        Term::Fn(f, v) => call(*f, v.iter().map(|x| gamma_values(x, budget)).collect()),
        other => other.clone(),
    }
}

/// 端の文字に数を入れて、項を 1 つずつ厳密に掛けた値と比べる
fn value_check(t: &Term, k: &str, lo: &Term, hi: &Term, s: &Term, syms: &[String], budget: &Budget) -> Result<(), String> {
    let mut ok = 0;
    for j in 0..200usize {
        if ok >= 20 {
            break;
        }
        // 文字ごとに 0..24 の値（2 つ以上なら 25 進の桁）
        let mut rest = j;
        let point: Vec<(String, Term)> = syms
            .iter()
            .map(|x| {
                let v = rest % 25;
                rest /= 25;
                (x.clone(), Term::int(v as i64))
            })
            .collect();
        let put = |u: &Term| point.iter().fold(u.clone(), |acc, (x, v)| super::diff::subst(&acc, x, v));
        let int = |u: Term| u.as_rat().and_then(num::as_int).and_then(|i| i64::try_from(&i).ok());
        let (Some(a), Some(b)) = (int(put(lo)), int(put(hi))) else { continue };
        if b < a || b - a > 300 {
            continue;
        }
        if budget.charge(((b - a + 1) as u64) * 20).is_err() {
            return Err("時間切れ".into());
        }
        let body = put(t);
        let mut factors = Vec::new();
        let mut defined = true;
        for m in a..=b {
            match super::diff::subst_checked(&body, k, &Term::int(m)) {
                Ok(v) if !finite_sum::undefined(&v) && v.is_number() => factors.push(v),
                _ => {
                    defined = false;
                    break;
                }
            }
        }
        if !defined {
            continue;
        }
        let direct = mul(factors);
        let mut closed = s.clone();
        for (x, v) in &point {
            closed = super::diff::subst_checked(&closed, x, v).map_err(|()| format!("{} で閉じた形が 0 で割ります", finite_sum::describe(&point)))?;
        }
        let closed = gamma_values(&closed, budget);
        if finite_sum::undefined(&closed) || !closed.is_number() {
            return Err(format!("{} で閉じた形が値を持ちません", finite_sum::describe(&point)));
        }
        let d = add(vec![closed, neg(direct)]);
        if !(d.is_zero() || ball::is_zero(&d, &mut Vec::new()) == Some(true)) {
            return Err(format!("{} で項を掛けた値と違います（閉じた形 {}）", finite_sum::describe(&point), to_engine(s)));
        }
        ok += 1;
    }
    if ok < 15 {
        return Err("確かめられる点が足りません".into());
    }
    Ok(())
}

// ---------------------------------------------------------------- 入口

/// $\prod_{k=lo}^{hi}$ `term` の閉じた形（端の文字の式）。閉じた形が無いと示せたら `Ok(None)`、扱えない形は `Err`
pub fn closed_form(term: &Term, k: &str, lo: &Term, hi: &Term, budget: &Budget) -> Result<Option<Term>, Stop> {
    Ok(closed_form_traced(term, k, lo, hi, budget)?.ok().map(|c| c.value))
}

/// [`closed_form`] の、規則の名前つきの版。閉じた形が無ければ `Ok(Err(理由))`
pub fn closed_form_traced(term: &Term, k: &str, lo: &Term, hi: &Term, budget: &Budget) -> Result<Result<Closed, String>, Stop> {
    let mut syms = Vec::new();
    super::solve::collect_syms(lo, &mut syms);
    super::solve::collect_syms(hi, &mut syms);
    if syms.iter().any(|s| s == k) {
        return Err(nf("積の端に添字の文字が入っています"));
    }
    if syms.is_empty() {
        return Err(nf("積の端が文字ではありません"));
    }
    // 添字を含まない因子の、端の文字でない文字 a（$\prod_{k=1}^{n}ak$）は、$a^{n-a+1}$ を外に出してから
    let letters = |t: &Term| {
        let mut v = Vec::new();
        super::solve::collect_syms(t, &mut v);
        v
    };
    let (outer, inner): (Vec<Term>, Vec<Term>) = factors_of(term).into_iter().partition(|f| letters(f).iter().any(|v| !syms.contains(v)) && !has(f, k));
    if !outer.is_empty() {
        let power = pow(mul(outer), add(vec![hi.clone(), neg(lo.clone()), Term::one()]));
        if inner.is_empty() {
            return Ok(Ok(Closed { value: power, rules: vec!["同じ数を項の数だけ掛ける"] }));
        }
        return Ok(closed_form_traced(&mul(inner), k, lo, hi, budget)?.map(|c| Closed { value: mul(vec![power, c.value]), rules: c.rules }));
    }
    let tv = letters(term);
    if let Some(v) = tv.iter().find(|v| *v != k && !syms.contains(v)) {
        return Err(nf(format!("項に端の文字でない文字 {v} があります（まだ扱いません）")));
    }
    let count = add(vec![hi.clone(), neg(lo.clone()), Term::one()]);
    let mut parts = Parts { coef: Rat::ONE, rational: Vec::new(), powers: Vec::new(), gammas: Vec::new() };
    let mut rules = Vec::new();
    let mut rat_factors = Vec::new();
    for f in factors_of(term) {
        if !has(&f, k) {
            // 添字を含まない因子 c は c^{n−a+1}
            parts.powers.push((f, count.clone()));
            continue;
        }
        if let Term::Pow(b, e) = &f {
            if !has(b, k) {
                // 指数の形 c^{f(k)} は c^{Σ f(k)}
                let Some(s) = finite_sum::closed_form(e, k, lo, hi, budget)? else {
                    return Ok(Err("指数の和の閉じた形が見つかりません".into()));
                };
                parts.powers.push(((**b).clone(), s));
                rules.push("指数の形 c^{f(k)} は c^{Σf(k)}（有限和の閉じた形）");
                continue;
            }
        }
        rat_factors.push(f);
    }
    if !rat_factors.is_empty() {
        let (n, d) = reduced(&mul(rat_factors), k).ok_or_else(|| nf("この形の積はまだ求められません（項が k の有理関数と c^{f(k)} の積のものだけ）"))?;
        rational_part(&n, &d, k, lo, hi, &count, &mut parts, &mut rules, budget)?;
    }
    let value = assemble(parts, &syms, budget)?;
    if let Err(why) = value_check(term, k, lo, hi, &value, &syms, budget) {
        return Err(nf(format!("閉じた形の確かめに失敗しました（{why}）")));
    }
    rules.push("端の文字に 20 通りの数を入れ、項を掛けた値と比べた");
    Ok(Ok(Closed { value, rules }))
}
