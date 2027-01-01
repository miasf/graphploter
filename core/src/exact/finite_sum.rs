//! 有限和の閉じた形（計画 `docs/plan-exact-areas.md` の DM1）。
//!
//! $\sum_{k=a}^{n} t(k)$ の端が文字のとき、その文字の式で閉じた形を出す。手順:
//! 1. 二項係数 $\binom{n}{k}$（上の数が和の上端）を含む定和で、$k$ が 0 から上端まで動くものは表で:
//!    $\sum_k\binom{n}{k}r^kP(k) = \sum_j d_j\,n^{\underline j}r^j(1+r)^{n-j}$（$P = \sum_j d_j k^{\underline j}$、下降階乗）、
//!    $\sum_k\binom{n}{k}^2 = \binom{2n}{n}$。Zeilberger のアルゴリズムは作らない（計画の「やらないこと」）
//! 2. 項を展開し、和の項ごとに「核」（等比 $r^k$ とガンマ関数 $\Gamma(ak+b)^m$ の積）と残り（$k$ の有理関数）に分けて、
//!    核ごとにまとめる。ガンマ関数は同じ組（$a$ と、$b$ の小数部分）の中でいちばん小さい $b$ にそろえる（$(k+1)! = (k+1)\,k!$）
//! 3. 核ごとに不定和 $T(k)$（$T(k+1) - T(k) = t(k)$）を求める:
//!    - 核なし・多項式: Faulhaber（ベルヌーイ数）。係数は上端の文字を含んでもよい
//!    - 核なし・有理関数: 多項式の部分は Faulhaber、真分数の部分は部分分数で望遠鏡のように消える形
//!      （分母の 1 次の因数のずれが整数の組ごとに、係数の和が 0）。$\frac{1}{k+a}$ の係数の和が 0 でなければ調和数 $H_n$ が残るので
//!      「閉じた形は見つかりません」。分母が有理数の 1 次の因数に分かれなければ Gosper
//!    - 等比 × 多項式（公比は数でも文字でもよい）: $T = r^k q(k)$、$r\,q(k+1) - q(k) = P(k)$ を未定係数で（上の次数から順に決まる）
//!    - そのほか（ガンマ関数を含む・等比 × 有理関数）: Gosper のアルゴリズム（項の比が有理数の係数の有理関数のとき）。
//!      多項式の解が無ければ、超幾何項の不定和は無いと示せたので「閉じた形は見つかりません」
//! 4. $\sum_{k=a}^{n} t(k) = T(n+1) - T(a)$。$T(a)$ が値を持たなければ（0 で割る）、初めの項を足して下端をずらす
//! 5. 確かめ（どちらも通らなければ答えを出さない。(1) は示せないことがあるので、そのときは (2) だけ）:
//!    (1) $T(k+1) - T(k) - t(k)$ が記号で 0（[`super::zero_test`]。ガンマ関数はずらしてそろえてから）。Gosper は証拠の有理関数でも確かめる
//!    (2) 端の文字に数を入れた 20 通りで、項を 1 つずつ厳密に足した値と同じ
//! 6. 形: 等比・ガンマ関数の核ごとに係数を因数分解し、核の無い部分は 1 本の分数にして因数分解する
//!    （$\frac{n(n+1)(2n+1)}{6}$、$(n-1)2^{n+1} + 2$、$\frac{n}{n+1}$、$(n+1)! - 1$）

use super::assume::{self, Props};
use super::latex::{to_engine, to_latex, Style};
use super::num::{self, Int, Rat};
use super::poly::{self, Poly};
use super::term::{add, call, mul, neg, pow, Term};
use super::{ball, Budget, Outcome, Report, Stop};
use crate::eval::Params;
use crate::functions::Func;
use crate::parser::Expr;

fn nf(msg: impl Into<String>) -> Stop {
    Stop::NotFound(msg.into())
}

fn ri(n: i64) -> Rat {
    Rat::from(Int::from(n))
}

fn charge(b: &Budget, n: u64) -> Result<(), Stop> {
    b.charge(n).map_err(|_| Stop::TimeUp)
}

fn has(t: &Term, x: &str) -> bool {
    match t {
        Term::Sym(s) => s == x,
        Term::Num(_) | Term::Atom(_) => false,
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) | Term::Tuple(v) | Term::List(v) | Term::Matrix(_, _, v) => v.iter().any(|a| has(a, x)),
        Term::Pow(b, e) => has(b, x) || has(e, x),
    }
}

fn has_any(t: &Term, xs: &[String]) -> bool {
    xs.iter().any(|x| has(t, x))
}

fn factors_of(t: &Term) -> Vec<Term> {
    match t {
        Term::Mul(v) => v.clone(),
        other => vec![other.clone()],
    }
}

fn terms_of(t: &Term) -> Vec<Term> {
    match t {
        Term::Add(v) => v.clone(),
        other if other.is_zero() => Vec::new(),
        other => vec![other.clone()],
    }
}

fn sym(k: &str) -> Term {
    Term::Sym(k.to_string())
}

fn int_of(q: &Rat) -> Option<i64> {
    num::as_int(q).and_then(|i| i64::try_from(&i).ok())
}

/// $e = a k + b$ なら (a, b)（a, b は k を含まない）
fn linear_in(e: &Term, k: &str) -> Option<(Term, Term)> {
    let a = super::diff::diff(e, k).ok()?;
    if has(&a, k) {
        return None;
    }
    Some((a, super::diff::subst(e, k, &Term::zero())))
}

/// $e = a k + b$（a, b は有理数）
fn linear_rat(e: &Term, k: &str) -> Option<(Rat, Rat)> {
    let (a, b) = linear_in(e, k)?;
    Some((a.as_rat()?.clone(), b.as_rat()?.clone()))
}

/// 小数部分（$b - \lfloor b\rfloor$）
fn frac(b: &Rat) -> Rat {
    b.clone() - Rat::from(b.clone().floor())
}

// ---------------------------------------------------------------- 多項式の道具

fn coef(p: &Poly, i: usize) -> Rat {
    p.0.get(i).cloned().unwrap_or(Rat::ZERO)
}

/// $p(x + s)$
fn shift(p: &Poly, s: &Rat) -> Poly {
    let lin = Poly::new(vec![s.clone(), Rat::ONE]);
    let mut acc = Poly::zero();
    for c in p.0.iter().rev() {
        acc = acc.mul(&lin).add(&Poly::constant(c.clone()));
    }
    acc
}

/// $p(x+s)$（比べる和ではさむ判定 [`crate::judge`] が使う）
pub(crate) fn shifted(p: &Poly, s: &Rat) -> Poly {
    shift(p, s)
}

/// 超幾何項の、隣の項との比 $\frac{t(k+1)}{t(k)}$ の (分子, 分母)。超幾何項でなければ None
pub(crate) fn step_ratio(t: &Term, k: &str) -> Option<(Poly, Poly)> {
    let t = canon(t, k).ok()?;
    let (kern, rest) = classify(&t, k).ok()?;
    let (kn, kd) = kern.ratio()?;
    let (rn, rd) = poly::to_rational(&rest, k)?;
    let (rn, rd) = reduce(&rn, &rd);
    let (n, d) = (kn.mul(&shift(&rn, &Rat::ONE)).mul(&rd), kd.mul(&shift(&rd, &Rat::ONE)).mul(&rn));
    if n.is_zero() || d.is_zero() {
        return None;
    }
    Some(reduce(&n, &d))
}

fn binom(n: usize, k: usize) -> Rat {
    if k > n {
        return Rat::ZERO;
    }
    let mut r = Rat::ONE;
    for i in 0..k {
        r = r * ri((n - i) as i64) / ri((i + 1) as i64);
    }
    r
}

/// ベルヌーイ数 $B_0, \ldots, B_m$（$B_1 = -\frac12$）
fn bernoulli(m: usize) -> Vec<Rat> {
    let mut b = vec![Rat::ONE];
    for j in 1..=m {
        let mut s = Rat::ZERO;
        for (i, bi) in b.iter().enumerate() {
            s += binom(j + 1, i) * bi.clone();
        }
        b.push(-s / ri(j as i64 + 1));
    }
    b
}

/// Faulhaber: $F_p(k) = \sum_{j=0}^{k-1} j^p = \frac{1}{p+1}\sum_{j=0}^{p}\binom{p+1}{j}B_j k^{p+1-j}$（$F_p(k+1) - F_p(k) = k^p$）
fn faulhaber(p: usize, b: &[Rat]) -> Poly {
    let mut c = vec![Rat::ZERO; p + 2];
    for (j, bj) in b.iter().enumerate().take(p + 1) {
        c[p + 1 - j] += binom(p + 1, j) * bj.clone() / ri(p as i64 + 1);
    }
    Poly::new(c)
}

/// 係数が式の多項式の和 $\sum_{k=a}^{b}\sum_p c_p k^p$（$a\le b$。項の数によらない）
pub(super) fn power_total(cs: &[Term], a: &Int, b: &Int) -> Term {
    let numbers = bernoulli(cs.len());
    let (from, to) = (Rat::from(a.clone()), Rat::from(b + Int::ONE));
    add(cs
        .iter()
        .enumerate()
        .filter(|(_, c)| !c.is_zero())
        .map(|(p, c)| {
            let f = faulhaber(p, &numbers);
            mul(vec![c.clone(), Term::Num(f.eval(&to) - f.eval(&from))])
        })
        .collect())
}

/// 係数が式の多項式 $\sum_p c_p k^p$ の不定和 $\sum_p c_p F_p(k)$
fn faulhaber_terms(cs: &[Term], k: &str) -> Term {
    let b = bernoulli(cs.len());
    let mut out = Vec::new();
    for (p, c) in cs.iter().enumerate() {
        if c.is_zero() {
            continue;
        }
        out.push(mul(vec![c.clone(), poly::from_poly(&faulhaber(p, &b), k)]));
    }
    add(out)
}

/// k の多項式（係数は k を含まない式）なら、低い次数からの係数
fn term_poly(t: &Term, k: &str) -> Option<Vec<Term>> {
    let e = super::commands::expand(t);
    let mut cs: Vec<Vec<Term>> = Vec::new();
    for piece in terms_of(&e) {
        let mut deg = 0usize;
        let mut rest = Vec::new();
        for f in factors_of(&piece) {
            match &f {
                Term::Sym(s) if s == k => deg += 1,
                Term::Pow(b, e) if matches!(&**b, Term::Sym(s) if s == k) => {
                    let d = e.as_rat().and_then(int_of)?;
                    if !(0..=200).contains(&d) {
                        return None;
                    }
                    deg += d as usize;
                }
                _ if has(&f, k) => return None,
                _ => rest.push(f),
            }
        }
        if cs.len() <= deg {
            cs.resize(deg + 1, Vec::new());
        }
        cs[deg].push(mul(rest));
    }
    if cs.is_empty() {
        return Some(vec![Term::zero()]);
    }
    Some(cs.into_iter().map(add).collect())
}

/// 有理数の連立 1 次方程式（解が無ければ None。解が多ければ自由な変数を 0 にした 1 つ）
fn solve_linear(mut a: Vec<Vec<Rat>>, mut b: Vec<Rat>) -> Option<Vec<Rat>> {
    let rows = a.len();
    let cols = a.first().map_or(0, |r| r.len());
    let mut pivots = Vec::new();
    let mut r = 0;
    for c in 0..cols {
        if r == rows {
            break;
        }
        let Some(p) = (r..rows).find(|&i| !a[i][c].is_zero()) else { continue };
        a.swap(r, p);
        b.swap(r, p);
        let inv = Rat::ONE / a[r][c].clone();
        for j in c..cols {
            a[r][j] = a[r][j].clone() * &inv;
        }
        b[r] = b[r].clone() * &inv;
        for i in 0..rows {
            if i != r && !a[i][c].is_zero() {
                let m = a[i][c].clone();
                for j in c..cols {
                    let v = a[r][j].clone() * &m;
                    a[i][j] -= v;
                }
                let v = b[r].clone() * &m;
                b[i] -= v;
            }
        }
        pivots.push(c);
        r += 1;
    }
    if (r..rows).any(|i| !b[i].is_zero()) {
        return None;
    }
    let mut out = vec![Rat::ZERO; cols];
    for (i, c) in pivots.iter().enumerate() {
        out[*c] = b[i].clone();
    }
    Some(out)
}

fn rational_term(n: &Poly, d: &Poly, k: &str) -> Term {
    mul(vec![poly::from_poly(n, k), pow(poly::from_poly(d, k), Term::int(-1))])
}

/// 分子と分母を約す
fn reduce(n: &Poly, d: &Poly) -> (Poly, Poly) {
    let g = poly::gcd(n, d);
    if g.deg() <= 0 {
        return (n.clone(), d.clone());
    }
    (n.divrem(&g).0, d.divrem(&g).0)
}

// ---------------------------------------------------------------- Gosper のアルゴリズム

/// 項の比 $\rho(k) = \frac{t(k+1)}{t(k)} = \frac{f(k)}{g(k)}$ から、$y(k+1)\rho(k) - y(k) = 1$ となる有理関数 $y = \frac{y_n}{y_d}$。
/// 無ければ None（超幾何項の不定和は無い）。不定和は $T(k) = y(k)\,t(k)$
fn gosper(f: &Poly, g: &Poly, budget: &Budget) -> Result<Option<(Poly, Poly)>, Stop> {
    let (f, g) = reduce(f, g);
    if f.is_zero() {
        return Ok(None);
    }
    // Gosper の形: ρ(k) = a(k)/b(k) · c(k+1)/c(k)、どの h ≥ 0 でも gcd(a(k), b(k+h)) = 1
    let fa = poly::factor(&f, budget);
    let fb = poly::factor(&g, budget);
    if !fa.complete || !fb.complete {
        return Err(nf("項の比の因数分解が終わりません"));
    }
    let mut hs: Vec<i64> = Vec::new();
    for (pa, _) in &fa.factors {
        for (pb, _) in &fb.factors {
            let d = pa.deg();
            if d < 1 || d != pb.deg() {
                continue;
            }
            let (ma, mb) = (pa.monic(), pb.monic());
            let du = d as usize;
            let h = (coef(&ma, du - 1) - coef(&mb, du - 1)) / ri(d);
            let Some(h) = int_of(&h) else { continue };
            if h < 0 || h > 1000 {
                continue;
            }
            if shift(&mb, &ri(h)) == ma && !hs.contains(&h) {
                hs.push(h);
            }
        }
    }
    hs.sort();
    let (mut a, mut b, mut c) = (f.clone(), g.clone(), Poly::constant(Rat::ONE));
    for h in hs {
        charge(budget, 100 * (h as u64 + 1))?;
        let gg = poly::gcd(&a, &shift(&b, &ri(h)));
        if gg.deg() < 1 {
            continue;
        }
        a = a.divrem(&gg).0;
        b = b.divrem(&shift(&gg, &ri(-h))).0;
        for i in 1..=h {
            c = c.mul(&shift(&gg, &ri(-i)));
        }
    }
    // a(k) x(k+1) − b(k−1) x(k) = c(k) の多項式の解 x
    let big_a = a.clone();
    let big_b = shift(&b, &ri(-1));
    let (da, db, dc) = (big_a.deg(), big_b.deg(), c.deg());
    let mut bound = if da != db || big_a.lc() != big_b.lc() {
        dc - da.max(db)
    } else {
        dc - da + 1
    };
    if da == db && big_a.lc() == big_b.lc() && da >= 1 {
        let du = da as usize;
        let m0 = (coef(&big_b, du - 1) - coef(&big_a, du - 1)) / big_a.lc();
        if let Some(m0) = int_of(&m0) {
            bound = bound.max(m0);
        }
    }
    if bound < 0 {
        return Ok(None);
    }
    if bound > 300 {
        return Err(nf("Gosper の方程式の次数が大きすぎます"));
    }
    let m = bound as usize;
    charge(budget, (m as u64 + 1).pow(2) * 20)?;
    // 基底 x = k^j ごとの左辺
    let cols: Vec<Poly> = (0..=m)
        .map(|j| {
            let xj = Poly::new((0..=j).map(|i| if i == j { Rat::ONE } else { Rat::ZERO }).collect());
            big_a.mul(&shift(&xj, &Rat::ONE)).sub(&big_b.mul(&xj))
        })
        .collect();
    let rows = cols.iter().map(|p| p.deg()).max().unwrap_or(0).max(dc).max(0) as usize + 1;
    let mat: Vec<Vec<Rat>> = (0..rows).map(|i| cols.iter().map(|p| coef(p, i)).collect()).collect();
    let rhs: Vec<Rat> = (0..rows).map(|i| coef(&c, i)).collect();
    let Some(x) = solve_linear(mat, rhs) else { return Ok(None) };
    let x = Poly::new(x);
    if x.is_zero() {
        return Ok(None);
    }
    let (yn, yd) = reduce(&big_b.mul(&x), &c);
    // 証拠の確かめ: y(k+1) f(k) y_d(k) − y_n(k) g(k) y_d(k+1) = g(k) y_d(k) y_d(k+1)
    let (yn1, yd1) = (shift(&yn, &Rat::ONE), shift(&yd, &Rat::ONE));
    let lhs = yn1.mul(&f).mul(&yd).sub(&yn.mul(&g).mul(&yd1));
    if lhs != g.mul(&yd).mul(&yd1) {
        return Err(nf("Gosper の答えの確かめに失敗しました"));
    }
    Ok(Some((yn, yd)))
}

// ---------------------------------------------------------------- 項を核に分ける

/// ガンマ関数の組（$\Gamma(ak + b)$ の a と、b の小数部分）ごとの、いちばん小さい b
struct GammaMins(Vec<(Rat, Rat, Rat)>);

impl GammaMins {
    fn collect(t: &Term, k: &str, out: &mut GammaMins) -> Result<(), Stop> {
        match t {
            Term::Fn(Func::Gamma, a) if a.len() == 1 && has(&a[0], k) => {
                let (aa, b) = linear_rat(&a[0], k).ok_or_else(|| nf("ガンマ関数（階乗）の中が k の 1 次式ではありません"))?;
                if num::as_int(&aa).is_none() {
                    return Err(nf("ガンマ関数（階乗）の中の k の係数が整数ではありません"));
                }
                let fr = frac(&b);
                match out.0.iter_mut().find(|(x, y, _)| *x == aa && *y == fr) {
                    Some(e) => {
                        if b < e.2 {
                            e.2 = b;
                        }
                    }
                    None => out.0.push((aa, fr, b)),
                }
                Ok(())
            }
            Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) => v.iter().try_for_each(|x| GammaMins::collect(x, k, out)),
            Term::Pow(b, e) => {
                GammaMins::collect(b, k, out)?;
                GammaMins::collect(e, k, out)
            }
            _ => Ok(()),
        }
    }

    fn min(&self, a: &Rat, b: &Rat) -> Option<Rat> {
        let fr = frac(b);
        self.0.iter().find(|(x, y, _)| x == a && *y == fr).map(|e| e.2.clone())
    }
}

/// 子から作り直し、`f` を当てる
fn rebuild(t: &Term, f: &dyn Fn(Term) -> Term) -> Term {
    let t = match t {
        Term::Add(v) => add(v.iter().map(|x| rebuild(x, f)).collect()),
        Term::Mul(v) => mul(v.iter().map(|x| rebuild(x, f)).collect()),
        Term::Pow(b, e) => pow(rebuild(b, f), rebuild(e, f)),
        Term::Fn(g, a) => call(*g, a.iter().map(|x| rebuild(x, f)).collect()),
        other => other.clone(),
    };
    f(t)
}

fn gamma_of(a: &Rat, b: &Rat, k: &str) -> Term {
    call(Func::Gamma, vec![add(vec![mul(vec![Term::Num(a.clone()), sym(k)]), Term::Num(b.clone())])])
}

/// 形をそろえる: 二項係数 → ガンマ関数、$B^{ak+c}$（c は整数）→ $B^c \cdot B^{ak}$、ガンマ関数を組のいちばん小さい b に
fn canon(t: &Term, k: &str) -> Result<Term, Stop> {
    let step1 = rebuild(t, &|u| match &u {
        Term::Fn(Func::NCr, a) if a.len() == 2 && (has(&a[0], k) || has(&a[1], k)) => {
            if linear_in(&a[0], k).is_none() || linear_in(&a[1], k).is_none() {
                return u;
            }
            let g = |x: Term| call(Func::Gamma, vec![add(vec![x, Term::one()])]);
            mul(vec![g(a[0].clone()), pow(g(a[1].clone()), Term::int(-1)), pow(g(add(vec![a[0].clone(), neg(a[1].clone())])), Term::int(-1))])
        }
        Term::Pow(b, e) if !has(b, k) && has(e, k) => {
            // 底 1/m は m^{-…} に（2^{-k} と (1/2)^k を同じ核にする）
            let (b, e) = match b.as_rat() {
                Some(q) if *q.numerator() == Int::ONE && *q.denominator() != num::Nat::ONE => (Term::Num(Rat::from(Int::from(q.denominator().clone()))), neg((**e).clone())),
                _ => ((**b).clone(), (**e).clone()),
            };
            match linear_in(&e, k) {
                Some((a, c)) if c.as_rat().is_some_and(|q| num::as_int(q).is_some()) && !c.is_zero() => mul(vec![pow(b.clone(), c), pow(b, mul(vec![a, sym(k)]))]),
                _ => pow(b, e),
            }
        }
        _ => u,
    });
    let mut mins = GammaMins(Vec::new());
    GammaMins::collect(&step1, k, &mut mins)?;
    if mins.0.is_empty() {
        return Ok(step1);
    }
    Ok(rebuild(&step1, &|u| match &u {
        Term::Fn(Func::Gamma, a) if a.len() == 1 && has(&a[0], k) => {
            let Some((aa, b)) = linear_rat(&a[0], k) else { return u };
            let Some(b0) = mins.min(&aa, &b) else { return u };
            let Some(m) = int_of(&(b.clone() - b0.clone())) else { return u };
            if m <= 0 || m > 200 {
                return u;
            }
            let mut fs = vec![gamma_of(&aa, &b0, k)];
            for i in 0..m {
                fs.push(add(vec![mul(vec![Term::Num(aa.clone()), sym(k)]), Term::Num(b0.clone() + ri(i))]));
            }
            mul(fs)
        }
        _ => u,
    }))
}

/// 核: 公比 r と、ガンマ関数の (a, b, 重なり m)
#[derive(Clone, PartialEq)]
struct Kernel {
    r: Term,
    gammas: Vec<(Rat, Rat, i64)>,
}

impl Kernel {
    fn trivial(&self) -> bool {
        self.r.is_one() && self.gammas.is_empty()
    }

    fn term(&self, k: &str) -> Term {
        let mut fs = vec![pow(self.r.clone(), sym(k))];
        for (a, b, m) in &self.gammas {
            fs.push(pow(gamma_of(a, b, k), Term::int(*m)));
        }
        mul(fs)
    }

    /// $K(k+1)/K(k)$ の (分子, 分母)（公比が有理数のときだけ）
    fn ratio(&self) -> Option<(Poly, Poly)> {
        let r = self.r.as_rat()?.clone();
        let (mut n, mut d) = (Poly::constant(r), Poly::constant(Rat::ONE));
        for (a, b, m) in &self.gammas {
            let ai = int_of(a)?;
            let mut p = Poly::constant(Rat::ONE);
            if ai > 0 {
                for i in 0..ai {
                    p = p.mul(&Poly::new(vec![b.clone() + ri(i), a.clone()]));
                }
            } else {
                for i in 1..=-ai {
                    p = p.mul(&Poly::new(vec![b.clone() - ri(i), a.clone()]));
                }
            }
            let up = (ai > 0) == (*m > 0);
            let pm = p.pow(m.unsigned_abs() as u32);
            if up {
                n = n.mul(&pm);
            } else {
                d = d.mul(&pm);
            }
        }
        Some((n, d))
    }
}

/// 和の項 1 つを、核と残りに分ける
fn classify(piece: &Term, k: &str) -> Result<(Kernel, Term), Stop> {
    let mut r = Vec::new();
    let mut gammas: Vec<(Rat, Rat, i64)> = Vec::new();
    let mut rest = Vec::new();
    let mut put_gamma = |arg: &Term, m: i64| -> Result<(), Stop> {
        let (a, b) = linear_rat(arg, k).ok_or_else(|| nf("ガンマ関数（階乗）の中が k の 1 次式ではありません"))?;
        match gammas.iter_mut().find(|(x, y, _)| *x == a && *y == b) {
            Some(e) => e.2 += m,
            None => gammas.push((a, b, m)),
        }
        Ok(())
    };
    for f in factors_of(piece) {
        if !has(&f, k) {
            rest.push(f);
            continue;
        }
        match &f {
            Term::Pow(b, e) if !has(b, k) => {
                let (a, c) = linear_in(e, k).ok_or_else(|| nf("指数が k の 1 次式でない項はまだ扱いません"))?;
                r.push(pow((**b).clone(), a));
                rest.push(pow((**b).clone(), c));
            }
            Term::Fn(Func::Gamma, a) if a.len() == 1 => put_gamma(&a[0], 1)?,
            Term::Pow(b, e) if matches!(&**b, Term::Fn(Func::Gamma, a) if a.len() == 1) => {
                let Term::Fn(_, a) = &**b else { unreachable!() };
                let m = e.as_rat().and_then(int_of).ok_or_else(|| nf("ガンマ関数（階乗）の整数でないべきはまだ扱いません"))?;
                put_gamma(&a[0], m)?;
            }
            Term::Fn(..) => return Err(nf("項に k の関数があり、超幾何項ではありません")),
            Term::Pow(b, e) if has(b, k) && has(e, k) => return Err(nf("項に k^k のような形があり、超幾何項ではありません")),
            _ => rest.push(f),
        }
    }
    gammas.retain(|g| g.2 != 0);
    gammas.sort();
    Ok((Kernel { r: mul(r), gammas }, mul(rest)))
}

// ---------------------------------------------------------------- 核ごとの不定和

/// 有理関数の真分数 $\frac{n}{d}$ の、望遠鏡のように消える不定和。分母が有理数の 1 次の因数に分かれなければ None。
/// 消えなければ Err（理由）
fn telescoping(n: &Poly, d: &Poly, k: &str, budget: &Budget) -> Result<Option<Result<Term, String>>, Stop> {
    let fac = poly::factor(d, budget);
    if !fac.complete || fac.factors.iter().any(|(f, _)| f.deg() != 1) {
        return Ok(None);
    }
    let Some((q, parts)) = poly::apart_factored(n, d, &fac) else { return Ok(None) };
    if !q.is_zero() {
        return Ok(None);
    }
    // c / (k + a)^j を、(j, a の小数部分) の組に
    let mut groups: Vec<(u32, Rat, Vec<(Rat, Rat)>)> = Vec::new();
    for (numer, factor, j) in &parts {
        let a = coef(factor, 0) / coef(factor, 1);
        let c = coef(numer, 0) / coef(factor, 1).pow(*j as isize);
        let fr = frac(&a);
        match groups.iter_mut().find(|(jj, f, _)| jj == j && *f == fr) {
            Some(g) => g.2.push((a, c)),
            None => groups.push((*j, fr, vec![(a, c)])),
        }
    }
    let mut out = Vec::new();
    for (j, _, items) in &groups {
        let total = items.iter().fold(Rat::ZERO, |s, (_, c)| s + c.clone());
        if !total.is_zero() {
            return Ok(Some(Err(if *j == 1 {
                "閉じた形は見つかりません（部分分数にすると 1/(k + a) の係数の和が 0 にならず、調和数 H_n の形が残ります）".into()
            } else {
                "閉じた形は見つかりません（部分分数にすると 1/(k + a)^j の係数の和が 0 にならず、一般の調和数（ポリガンマ関数）の形が残ります）".into()
            })));
        }
        let a0 = items.iter().map(|(a, _)| a.clone()).min().unwrap();
        // Σ c_a f(k + m_a)（f(k) = 1/(k + a0)^j、Σ c_a = 0）の不定和は Σ c_a Σ_{i<m_a} f(k + i)
        for (a, c) in items {
            let m = int_of(&(a.clone() - a0.clone())).unwrap_or(0);
            for i in 0..m {
                crate::effort::pay(500).map_err(|_| Stop::TimeUp)?;
                out.push(mul(vec![Term::Num(c.clone()), pow(add(vec![sym(k), Term::Num(a0.clone() + ri(i))]), Term::int(-(*j as i64)))]));
            }
        }
    }
    Ok(Some(Ok(add(out))))
}

/// 等比 × 多項式: $T = K(k)\,q(k)$、$r\,q(k+1) - q(k) = P(k)$（r ≠ 1）
fn geometric(r: &Term, p: &[Term]) -> Vec<Term> {
    let m = p.len() - 1;
    let mut q = vec![Term::zero(); m + 1];
    let r1 = add(vec![r.clone(), Term::int(-1)]);
    for i in (0..=m).rev() {
        let mut s = vec![p[i].clone()];
        for (j, qj) in q.iter().enumerate().skip(i + 1) {
            s.push(neg(mul(vec![r.clone(), Term::Num(binom(j, i)), qj.clone()])));
        }
        q[i] = mul(vec![add(s), pow(r1.clone(), Term::int(-1))]);
    }
    q
}

/// 不定和の結果: 不定和、または閉じた形が無い理由
enum Anti {
    Found(Term),
    None(String),
}

/// 核 1 つ（項は $K(k)\,R(k)$）の不定和
fn kernel_anti(kern: &Kernel, rest: &Term, k: &str, rules: &mut Vec<&'static str>, budget: &Budget) -> Result<Anti, Stop> {
    let kt = kern.term(k);
    if kern.trivial() {
        if let Some(cs) = term_poly(rest, k) {
            rules.push("多項式の和: Faulhaber の公式（ベルヌーイ数）");
            return Ok(Anti::Found(faulhaber_terms(&cs, k)));
        }
        let (rn, rd) = poly::to_rational(rest, k).ok_or_else(|| nf("項が k の有理関数ではありません（係数に端の文字が入った有理関数はまだ扱いません）"))?;
        let (rn, rd) = reduce(&rn, &rd);
        let (q, rem) = rn.divrem(&rd);
        let mut parts = vec![faulhaber_terms(&q.0.iter().map(|c| Term::Num(c.clone())).collect::<Vec<_>>(), k)];
        if !q.is_zero() {
            rules.push("多項式の和: Faulhaber の公式（ベルヌーイ数）");
        }
        if !rem.is_zero() {
            match telescoping(&rem, &rd, k, budget)? {
                Some(Ok(t)) => {
                    rules.push("部分分数で望遠鏡のように消える和");
                    parts.push(t);
                }
                Some(Err(why)) => return Ok(Anti::None(why)),
                None => {
                    // 分母が 1 次の因数に分かれない: Gosper
                    let ratio_n = shift(&rem, &Rat::ONE).mul(&rd);
                    let ratio_d = shift(&rd, &Rat::ONE).mul(&rem);
                    match gosper(&ratio_n, &ratio_d, budget)? {
                        Some((yn, yd)) => {
                            rules.push("Gosper のアルゴリズム");
                            let (tn, td) = reduce(&yn.mul(&rem), &yd.mul(&rd));
                            parts.push(rational_term(&tn, &td, k));
                        }
                        None => return Ok(Anti::None("閉じた形は見つかりません（Gosper のアルゴリズムで、超幾何項の不定和が無いことを示しました）".into())),
                    }
                }
            }
        }
        return Ok(Anti::Found(add(parts)));
    }
    if kern.gammas.is_empty() {
        if let Some(cs) = term_poly(rest, k) {
            rules.push("等比 × 多項式の和: 差分の逆を未定係数で");
            let q = geometric(&kern.r, &cs);
            let qt = add(q.into_iter().enumerate().map(|(j, c)| mul(vec![c, pow(sym(k), Term::int(j as i64))])).collect());
            return Ok(Anti::Found(mul(vec![kt, qt])));
        }
    }
    let (kn, kd) = kern.ratio().ok_or_else(|| nf("公比が有理数でない項の Gosper のアルゴリズムはまだ扱いません"))?;
    let (rn, rd) = poly::to_rational(rest, k).ok_or_else(|| nf("項の比が k の有理関数になりません"))?;
    let (rn, rd) = reduce(&rn, &rd);
    // ρ = K(k+1)/K(k) · R(k+1)/R(k)
    let ratio_n = kn.mul(&shift(&rn, &Rat::ONE)).mul(&rd);
    let ratio_d = kd.mul(&shift(&rd, &Rat::ONE)).mul(&rn);
    match gosper(&ratio_n, &ratio_d, budget)? {
        Some((yn, yd)) => {
            rules.push("Gosper のアルゴリズム");
            let (tn, td) = reduce(&yn.mul(&rn), &yd.mul(&rd));
            Ok(Anti::Found(mul(vec![kt, rational_term(&tn, &td, k)])))
        }
        None => Ok(Anti::None("閉じた形は見つかりません（Gosper のアルゴリズムで、超幾何項の不定和が無いことを示しました）".into())),
    }
}

/// 不定和 $T(k)$（$T(k+1) - T(k) = t(k)$）
fn indefinite(t: &Term, k: &str, rules: &mut Vec<&'static str>, budget: &Budget) -> Result<Anti, Stop> {
    let t = canon(&super::commands::expand(&canon(t, k)?), k)?;
    let mut groups: Vec<(Kernel, Vec<Term>)> = Vec::new();
    for piece in terms_of(&t) {
        charge(budget, 50)?;
        let (kern, rest) = classify(&piece, k)?;
        match groups.iter_mut().find(|(g, _)| *g == kern) {
            Some(g) => g.1.push(rest),
            None => groups.push((kern, vec![rest])),
        }
    }
    let mut out = Vec::new();
    for (kern, rests) in &groups {
        match kernel_anti(kern, &add(rests.clone()), k, rules, budget)? {
            Anti::Found(a) => out.push(a),
            none => return Ok(none),
        }
    }
    Ok(Anti::Found(add(out)))
}

// ---------------------------------------------------------------- 表の定和（二項係数）

/// 第 2 種スターリング数の表 S(p, j)（p ≤ m）
fn stirling_table(m: usize) -> Vec<Vec<Rat>> {
    let mut s = vec![vec![Rat::ZERO; m + 1]; m + 1];
    s[0][0] = Rat::ONE;
    for p in 1..=m {
        for j in 1..=p {
            s[p][j] = ri(j as i64) * s[p - 1][j].clone() + s[p - 1][j - 1].clone();
        }
    }
    s
}

/// $\sum_{k=L}^{n}\binom{n}{k}\cdots$（上の数が上端と同じ二項係数を含む定和）。当てはまらなければ None
fn binomial_table(t: &Term, k: &str, lo: &Term, hi: &Term, syms: &[String]) -> Result<Option<Term>, Stop> {
    let ncr = Term::Fn(Func::NCr, vec![hi.clone(), sym(k)]);
    let contains = |u: &Term| factors_of(u).iter().any(|f| *f == ncr || matches!(f, Term::Pow(b, _) if **b == ncr));
    if !contains(t) {
        return Ok(None);
    }
    let Some(l) = lo.as_rat().and_then(int_of).filter(|l| (0..=10).contains(l)) else { return Ok(None) };
    // 初めの項（k < L）を引く。$\binom{n}{j}$（j は小さな整数）は $\frac{n(n-1)\cdots(n-j+1)}{j!}$ に
    let small = |u: Term| match &u {
        Term::Fn(Func::NCr, a) if a.len() == 2 && !a[0].is_number() => match a[1].as_rat().and_then(int_of).filter(|j| (0..=10).contains(j)) {
            Some(j) => {
                let mut fs: Vec<Term> = (0..j).map(|i| add(vec![a[0].clone(), Term::int(-i)])).collect();
                fs.push(Term::Num(Rat::ONE / (1..=j).fold(Rat::ONE, |p, i| p * ri(i))));
                mul(fs)
            }
            None => u,
        },
        _ => u,
    };
    let head = add((0..l).map(|j| rebuild(&super::diff::subst(t, k, &Term::int(j)), &small)).collect());
    // Σ C(n,k)^2 = C(2n, n)
    let m2 = mul(vec![t.clone(), pow(ncr.clone(), Term::int(-2))]);
    if !has(&m2, k) && !has_any(&m2, syms) {
        let v = mul(vec![m2, call(Func::NCr, vec![mul(vec![Term::int(2), hi.clone()]), hi.clone()])]);
        return Ok(Some(add(vec![v, neg(head)])));
    }
    // Σ C(n,k) r^k P(k) = Σ_j d_j r^j n(n−1)…(n−j+1) (1 + r)^{n−j}
    let m = mul(vec![t.clone(), pow(ncr.clone(), Term::int(-1))]);
    if contains(&m) {
        return Ok(None);
    }
    let mut r = Vec::new();
    let mut rest = Vec::new();
    for f in factors_of(&m) {
        match &f {
            Term::Pow(b, e) if !has(b, k) && !has_any(b, syms) && has(e, k) => {
                let Some((a, c)) = linear_in(e, k) else { return Ok(None) };
                r.push(pow((**b).clone(), a));
                rest.push(pow((**b).clone(), c));
            }
            _ => rest.push(f),
        }
    }
    let r = mul(r);
    if r == Term::int(-1) {
        return Ok(None);
    }
    let Some(cs) = term_poly(&mul(rest), k) else { return Ok(None) };
    let st = stirling_table(cs.len());
    let mut out = Vec::new();
    for j in 0..cs.len() {
        let dj = add(cs.iter().enumerate().map(|(p, c)| mul(vec![Term::Num(st[p][j].clone()), c.clone()])).collect());
        if dj.is_zero() {
            continue;
        }
        let mut fs = vec![dj, pow(r.clone(), Term::int(j as i64)), pow(add(vec![Term::one(), r.clone()]), add(vec![hi.clone(), Term::int(-(j as i64))]))];
        for i in 0..j {
            fs.push(add(vec![hi.clone(), Term::int(-(i as i64))]));
        }
        out.push(mul(fs));
    }
    out.push(neg(head));
    Ok(Some(add(out)))
}

// ---------------------------------------------------------------- 確かめ・形

/// 値を持たない（0 で割る・ガンマ関数の極）
pub(super) fn undefined(t: &Term) -> bool {
    fn pole(t: &Term) -> bool {
        match t {
            Term::Fn(Func::Gamma, a) if a.len() == 1 => a[0].as_rat().is_some_and(|q| num::as_int(q).is_some_and(|i| i <= Int::ZERO)) || pole(&a[0]),
            Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) => v.iter().any(pole),
            Term::Pow(b, e) => pole(b) || pole(e),
            _ => false,
        }
    }
    t.has_division_by_zero() || pole(t)
}

/// (1) $T(k+1) - T(k) = t(k)$ を記号で
fn symbolic_check(anti: &Term, t: &Term, k: &str) -> bool {
    let up = super::diff::subst(anti, k, &add(vec![sym(k), Term::one()]));
    let z = add(vec![up, neg(anti.clone()), neg(t.clone())]);
    let Ok(z) = canon(&z, k) else { return false };
    super::zero_test::is_zero(&z, k) == super::zero_test::Verdict::Zero
}

/// (2) 端の文字に数を入れて、項を 1 つずつ厳密に足した値と比べる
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
        let (Some(a), Some(b)) = (put(lo).as_rat().and_then(int_of), put(hi).as_rat().and_then(int_of)) else { continue };
        if b < a || b - a > 300 {
            continue;
        }
        if budget.charge(((b - a + 1) as u64) * 20).is_err() {
            return Err("時間切れ".into());
        }
        let body = put(t);
        let mut terms = Vec::new();
        let mut defined = true;
        for m in a..=b {
            match super::diff::subst_checked(&body, k, &Term::int(m)) {
                Ok(v) if !undefined(&v) && v.is_number() => terms.push(v),
                _ => {
                    defined = false;
                    break;
                }
            }
        }
        if !defined {
            continue;
        }
        let direct = add(terms);
        let mut closed = s.clone();
        for (x, v) in &point {
            closed = super::diff::subst_checked(&closed, x, v).map_err(|()| format!("{} で閉じた形が 0 で割ります", describe(&point)))?;
        }
        if undefined(&closed) || !closed.is_number() {
            return Err(format!("{} で閉じた形が値を持ちません", describe(&point)));
        }
        let d = add(vec![closed, neg(direct)]);
        if !(d.is_zero() || ball::is_zero(&d, &mut Vec::new()) == Some(true)) {
            return Err(format!("{} で項を足した値と違います", describe(&point)));
        }
        ok += 1;
    }
    if ok < 15 {
        return Err("確かめられる点が足りません".into());
    }
    Ok(())
}

pub(super) fn describe(point: &[(String, Term)]) -> String {
    point.iter().map(|(x, v)| format!("{x} = {}", to_engine(v))).collect::<Vec<_>>().join(", ")
}

/// 多項式の分数を (有理数の係数, 因数分解した式) に
pub(super) fn factored(n: &Poly, d: &Poly, x: &str, budget: &Budget) -> (Rat, Term) {
    let (n, d) = reduce(n, d);
    let (cn, pn) = n.primitive();
    let (cd, pd) = d.primitive();
    let mut c = cn / cd;
    let mut fs = Vec::new();
    for (p, sign) in [(pn, 1i64), (pd, -1i64)] {
        if p.deg() < 1 {
            if let Some(v) = p.0.first() {
                c = if sign > 0 { c * v.clone() } else { c / v.clone() };
            }
            continue;
        }
        let f = poly::factor(&p, budget);
        c = if sign > 0 { c * f.unit.clone() } else { c / f.unit.clone() };
        for (g, m) in &f.factors {
            // 最高次の係数を正に
            let (g, flip) = if num::sign(&g.lc()) < 0 { (g.scale(&ri(-1)), *m % 2 == 1) } else { (g.clone(), false) };
            if flip {
                c = -c;
            }
            fs.push(pow(poly::from_poly(&g, x), Term::int(sign * *m as i64)));
        }
    }
    (c, Term::Mul(fs))
}

/// 核が $\Gamma(n + b)^{\pm1}$ だけなら、係数の分子・分母の $n + b$ などの因数をガンマ関数に入れる
/// （$\frac{n+2}{(n+2)!} = \frac{1}{(n+1)!}$、$(n+1)\,n! = (n+1)!$）
fn absorb_gamma(mut p: Poly, mut q: Poly, key: Term, n: &str) -> (Poly, Poly, Term) {
    let (arg, m) = match &key {
        Term::Fn(Func::Gamma, a) if a.len() == 1 => (a[0].clone(), 1),
        Term::Pow(g, e) if matches!(&**g, Term::Fn(Func::Gamma, a) if a.len() == 1) && e.as_rat().is_some_and(|q| *q == ri(-1)) => {
            let Term::Fn(_, a) = &**g else { unreachable!() };
            (a[0].clone(), -1)
        }
        _ => return (p, q, key),
    };
    let Some((a, mut b)) = linear_rat(&arg, n) else { return (p, q, key) };
    if a != Rat::ONE {
        return (p, q, key);
    }
    let lin = |c: &Rat| Poly::new(vec![c.clone(), Rat::ONE]);
    let divides = |x: &Poly, d: &Poly| x.divrem(d).1.is_zero();
    for _ in 0..64 {
        // Γ(n+b) = (n+b−1) Γ(n+b−1)
        let below = lin(&(b.clone() - Rat::ONE));
        let at = lin(&b);
        if m < 0 && divides(&p, &below) {
            p = p.divrem(&below).0;
            b -= Rat::ONE;
        } else if m < 0 && divides(&q, &at) {
            q = q.divrem(&at).0;
            b += Rat::ONE;
        } else if m > 0 && divides(&p, &at) {
            p = p.divrem(&at).0;
            b += Rat::ONE;
        } else if m > 0 && divides(&q, &below) {
            q = q.divrem(&below).0;
            b -= Rat::ONE;
        } else {
            break;
        }
    }
    let g = gamma_of(&Rat::ONE, &b, n);
    (p, q, if m > 0 { g } else { pow(g, Term::int(-1)) })
}

/// 係数 × 因数分解した式 × 核（1 回の `mul` で作る。係数と和 1 つだけを先に掛けると、係数が和に配られてしまう）
pub(super) fn pack_with(c: Rat, rest: Term, kern: Term) -> Term {
    let mut v = vec![Term::Num(c)];
    v.extend(factors_of(&rest).into_iter().filter(|f| !f.is_one()));
    if !kern.is_one() {
        v.push(kern);
    }
    mul(v)
}

/// 答えの形を整える（端の文字 1 つのときだけ）
fn tidy(s: &Term, syms: &[String], budget: &Budget) -> Term {
    let [n] = syms else { return s.clone() };
    if let Some((p, q)) = poly::to_rational(s, n) {
        let (c, rest) = factored(&p, &q, n, budget);
        return pack_with(c, rest, Term::one());
    }
    let rational = |u: &Term| poly::to_rational(u, n).is_some();
    let mut plain = Vec::new();
    // (核の底 B と指数の n の係数、または核そのもの) → (係数, 指数の定数) の並び
    let mut exps: Vec<(Term, Term, Vec<(Term, Rat)>)> = Vec::new();
    let mut others: Vec<(Term, Vec<Term>)> = Vec::new();
    for piece in terms_of(s) {
        let (kern, coef): (Vec<Term>, Vec<Term>) = factors_of(&piece).into_iter().partition(|f| has(f, n) && !rational(f));
        if kern.is_empty() {
            plain.push(piece);
            continue;
        }
        if let [Term::Pow(b, e)] = kern.as_slice() {
            if b.as_rat().is_some_and(|q| num::sign(q) > 0 || *q == ri(-1)) {
                if let Some((a, c)) = linear_in(e, n) {
                    if let Some(c) = c.as_rat().filter(|q| num::as_int(q).is_some()) {
                        let entry = match exps.iter_mut().position(|(bb, aa, _)| *bb == **b && *aa == a) {
                            Some(i) => &mut exps[i],
                            None => {
                                exps.push(((**b).clone(), a.clone(), Vec::new()));
                                exps.last_mut().unwrap()
                            }
                        };
                        entry.2.push((mul(coef), c.clone()));
                        continue;
                    }
                }
            }
        }
        let key = mul(kern);
        match others.iter_mut().find(|(kk, _)| *kk == key) {
            Some(o) => o.1.push(mul(coef)),
            None => others.push((key, vec![mul(coef)])),
        }
    }
    let mut out = Vec::new();
    for (b, a, items) in exps {
        let c0 = items.iter().map(|(_, c)| c.clone()).min().unwrap();
        let total = add(items.into_iter().map(|(t, c)| mul(vec![t, pow(b.clone(), Term::Num(c - c0.clone()))])).collect());
        let Some((p, q)) = poly::to_rational(&total, n) else {
            out.push(mul(vec![total, pow(b.clone(), add(vec![mul(vec![a.clone(), sym(n)]), Term::Num(c0)]))]));
            continue;
        };
        if p.is_zero() {
            continue;
        }
        let (mut c, rest) = factored(&p, &q, n, budget);
        let mut c0 = c0;
        // (−1)^{n+1} = −(−1)^{n}: 指数の定数を 0 に
        if *b.as_rat().unwrap() == ri(-1) {
            if int_of(&c0).is_some_and(|v| v.rem_euclid(2) == 1) {
                c = -c;
            }
            let e = mul(vec![a.clone(), sym(n)]);
            out.push(pack_with(c, rest, pow(b.clone(), e)));
            continue;
        }
        // 係数の中の底を指数に入れる（2 · 2^{n} → 2^{n+1}、2 · 2^{-n-1} → 2^{-n}）。底が 1/m なら m^{-…} と書く
        let bq = b.as_rat().unwrap().clone();
        let (base, inv) = if *bq.numerator() == Int::ONE && *bq.denominator() != num::Nat::ONE {
            (Rat::from(Int::from(bq.denominator().clone())), true)
        } else {
            (bq.clone(), false)
        };
        if let Some(bi) = num::as_int(&base).filter(|v| *v > Int::ONE) {
            let step = if inv { -Rat::ONE } else { Rat::ONE };
            // 分子が底で割り切れる間: c · B^{E} = (c / B) · B^{E+1}
            for _ in 0..64 {
                if c.is_zero() || !(c.numerator().clone() % bi.clone()).is_zero() {
                    break;
                }
                c = c / Rat::from(bi.clone());
                c0 += step.clone();
            }
            // 分母が底で割り切れる間: c · B^{E} = (c · B) · B^{E−1}
            for _ in 0..64 {
                if !(Int::from(c.denominator().clone()) % bi.clone()).is_zero() {
                    break;
                }
                c = c * Rat::from(bi.clone());
                c0 -= step.clone();
            }
        }
        let e = add(vec![mul(vec![a.clone(), sym(n)]), Term::Num(c0)]);
        let kern = if inv { pow(Term::Num(base), neg(e)) } else { pow(b.clone(), e) };
        out.push(pack_with(c, rest, kern));
    }
    for (key, coefs) in others {
        let total = add(coefs);
        match poly::to_rational(&total, n) {
            Some((p, q)) if !p.is_zero() => {
                let (p, q, key) = absorb_gamma(p, q, key, n);
                let (c, rest) = factored(&p, &q, n, budget);
                out.push(pack_with(c, rest, key));
            }
            Some(_) => {}
            None => out.push(mul(vec![total, key])),
        }
    }
    let plain = add(plain);
    if let Some((p, q)) = poly::to_rational(&plain, n) {
        if !p.is_zero() {
            let (c, rest) = factored(&p, &q, n, budget);
            out.push(pack_with(c, rest, Term::one()));
        }
    } else {
        out.push(plain);
    }
    add(out)
}

// ---------------------------------------------------------------- 入口

/// 閉じた形と、使った規則
#[derive(Debug, Clone)]
pub struct Closed {
    pub value: Term,
    pub rules: Vec<&'static str>,
}

/// $\sum_{k=lo}^{hi}$ `term` の閉じた形（端の文字の式）。閉じた形が無いと示せたら `Ok(None)`、扱えない形は `Err`
pub fn closed_form(term: &Term, k: &str, lo: &Term, hi: &Term, budget: &Budget) -> Result<Option<Term>, Stop> {
    Ok(closed_form_traced(term, k, lo, hi, budget)?.ok().map(|c| c.value))
}

/// [`closed_form`] の、規則の名前つきの版。閉じた形が無ければ `Ok(Err(理由))`
pub fn closed_form_traced(term: &Term, k: &str, lo: &Term, hi: &Term, budget: &Budget) -> Result<Result<Closed, String>, Stop> {
    let mut syms = Vec::new();
    super::solve::collect_syms(lo, &mut syms);
    super::solve::collect_syms(hi, &mut syms);
    if syms.iter().any(|s| s == k) {
        return Err(nf("和の端に添字の文字が入っています"));
    }
    if syms.is_empty() {
        return Err(nf("和の端が文字ではありません"));
    }
    let others = |t: &Term| {
        let mut v = Vec::new();
        super::solve::collect_syms(t, &mut v);
        v.retain(|v| v != k && !syms.contains(v));
        v
    };
    // ほかの文字が係数だけに入る $\sum_{k=1}^{n}(ak+b)$ は、項ごとに係数を外に出して
    let left = others(term);
    if !left.is_empty() {
        let open = super::commands::expand(term);
        let pieces = if let Term::Add(v) = open { v } else { vec![open] };
        let split = |p: &Term| -> (Vec<Term>, Vec<Term>) {
            let factors = if let Term::Mul(v) = p { v.clone() } else { vec![p.clone()] };
            factors.into_iter().partition(|f| !others(f).is_empty())
        };
        let mentions = |t: &Term| {
            let mut v = Vec::new();
            super::solve::collect_syms(t, &mut v);
            v.iter().any(|v| v == k)
        };
        let pieces: Vec<_> = pieces.iter().map(split).collect();
        if !pieces.iter().any(|(outer, _)| outer.iter().any(mentions)) {
            let mut value = Vec::with_capacity(pieces.len());
            let mut rules = Vec::new();
            for (outer, inner) in pieces {
                match closed_form_traced(&mul(inner), k, lo, hi, budget)? {
                    Ok(c) => {
                        value.push(mul(vec![mul(outer), c.value]));
                        rules.extend(c.rules);
                    }
                    Err(why) => return Ok(Err(why)),
                }
            }
            rules.dedup();
            return Ok(Ok(Closed { value: add(value), rules }));
        }
    }
    // 項の文字は、添字と端の文字だけ
    if let Some(v) = left.first() {
        return Err(nf(format!("項に端の文字でない文字 {v} があります（まだ扱いません）")));
    }
    let mut rules = Vec::new();
    let value = match binomial_table(term, k, lo, hi, &syms)? {
        Some(v) => {
            rules.push("二項係数の定和の表（二項定理と下降階乗）");
            v
        }
        None => {
            let anti = match indefinite(term, k, &mut rules, budget)? {
                Anti::Found(a) => a,
                Anti::None(why) => return Ok(Err(why)),
            };
            // (1) 記号の確かめ
            if symbolic_check(&anti, term, k) {
                rules.push("T(k+1) − T(k) が項になることを記号で確かめた");
            }
            // Σ_{k=lo}^{hi} t = T(hi + 1) − T(lo)。T(lo) が値を持たなければ初めの項を足して下端をずらす
            let upper = super::diff::subst(&anti, k, &add(vec![hi.clone(), Term::one()]));
            let mut start = lo.clone();
            let mut head = Vec::new();
            let mut lower = None;
            for _ in 0..8 {
                match super::diff::subst_checked(&anti, k, &start) {
                    Ok(v) if !undefined(&v) => {
                        lower = Some(v);
                        break;
                    }
                    _ => {
                        let first = super::diff::subst_checked(term, k, &start).map_err(|()| nf("和の初めの項が 0 で割ります"))?;
                        head.push(first);
                        start = add(vec![start, Term::one()]);
                    }
                }
            }
            let lower = lower.ok_or_else(|| nf("不定和が下端のそばで値を持ちません"))?;
            let mut parts = vec![upper, neg(lower)];
            parts.extend(head);
            add(parts)
        }
    };
    let value = tidy(&value, &syms, budget);
    // (2) 値の確かめ
    if let Err(why) = value_check(term, k, lo, hi, &value, &syms, budget) {
        return Err(nf(format!("{MISMATCH}（{why}）")));
    }
    rules.push("端の文字に 20 通りの数を入れ、項を足した値と比べた");
    Ok(Ok(Closed { value, rules }))
}

/// 閉じた形が、項を足した値と合わなかったときの理由の頭
const MISMATCH: &str = "閉じた形の確かめに失敗しました";

/// 座標・媒介変数の文字か
fn coordinate(s: &str) -> bool {
    crate::equation::coord_index(s).is_some() || matches!(s, "t" | "u" | "v")
}

/// 行がまるごと、端が文字の $\sum$（`@sum(k, 1, n) k^2`）か $\prod$（`@prod(k, 1, n) k`。文書 19 の EL12）なら、閉じた形の答え。そうでなければ None（ほかの道に任せる）。
/// 端の文字はスライダーでも、定義の無い名前でもよい（スライダーの今の値は使わず、文字のまま答える）。
/// 項の中のほかのスライダーは今の値。項に座標があれば None
/// 名前の値の成分 $v_i$ を、和の番号 `var` で引くか
fn picks(e: &Expr, var: &str, defs: &crate::expand::Defs) -> bool {
    let here = matches!(e, Expr::Index { name, index } if index.uses_var(var) && matches!(defs.get(name), Some(crate::expand::Def::Value(_))));
    here || crate::ellipsis::children(e).into_iter().any(|x| picks(x, var, defs))
}

pub fn report(source: &str, params: &Params, work: u64) -> Option<Report> {
    let defs = crate::expand::current_defs();
    let names = defs.names();
    let e = crate::parser::parse_with(source, &names).ok()?;
    let Expr::Binder { op, var, args, body } = &e else { return None };
    let [lo, hi] = args.as_slice() else { return None };
    if (op != "sum" && op != "prod") || lo.infinity_sign().is_some() || hi.infinity_sign().is_some() {
        return None;
    }
    let mut syms = Vec::new();
    lo.collect_vars(&mut syms);
    hi.collect_vars(&mut syms);
    if syms.is_empty() || syms.iter().any(|s| coordinate(s) || s == var) {
        return None;
    }
    let mut used = Vec::new();
    body.collect_vars(&mut used);
    if used.iter().any(|v| v != var && !syms.contains(v) && coordinate(v)) {
        return None;
    }
    // ベクトルの成分 $\sum_{i=1}^nv_i$ は、番号の式にならない。端のスライダーの値で、1 項ずつ足す道へ
    if picks(body, var, &defs) {
        return None;
    }
    let (r, work_used) = super::with_work_limit(work, || -> Result<(Result<Closed, String>, bool), Stop> {
        let mut c = super::convert::Converter::new(&defs, params);
        let binds: Vec<(String, Term)> = syms.iter().map(|s| (s.clone(), Term::Sym(s.clone()))).collect();
        let lo_t = c.term_with(binds.clone(), lo)?;
        let hi_t = c.term_with(binds.clone(), hi)?;
        // 端が整数にならない $\sum_{k=1}^{n/2}$・整数でないスライダーでは、閉じた形は階段の値と違う（bg1）
        if !c.whole_letters(&lo_t) || !c.whole_letters(&hi_t) {
            return Err(nf("端が整数とは限らないので、閉じた形は使えません"));
        }
        for s in &syms {
            c.assume.set(s, Props::INTEGER);
        }
        let props = lo_t.as_rat().and_then(num::as_int).map_or(Props::INTEGER, |a| assume::index_props(&a));
        c.assume.set(var, props);
        let mut all = binds;
        all.push((var.clone(), Term::Sym(var.clone())));
        let t = c.term_with(all, body)?;
        let t = assume::refine(&t, &c.assume);
        let budget = Budget::new(work);
        let closed = if op == "sum" { closed_form_traced(&t, var, &lo_t, &hi_t, &budget)? } else { super::finite_prod::closed_form_traced(&t, var, &lo_t, &hi_t, &budget)? };
        Ok((closed, c.decimal))
    });
    let mut rep = Report::new(Outcome::NotFound(String::new()));
    rep.work = work_used;
    match r {
        Ok((Ok(closed), decimal)) => {
            rep.decimal = decimal;
            rep.latex = to_latex(&closed.value, &Style { decimal, input: false });
            rep.input_latex = to_latex(&closed.value, &Style { decimal, input: true });
            rep.engine = to_engine(&closed.value);
            rep.rules = closed.rules;
            rep.outcome = Outcome::Found(closed.value);
        }
        Ok((Err(why), _)) => rep.outcome = Outcome::NotFound(why),
        Err(Stop::NotFound(s)) => rep.outcome = Outcome::NotFound(s),
        Err(Stop::NotExist(s)) => rep.outcome = Outcome::NotExist(s),
        Err(Stop::TimeUp) => rep.outcome = Outcome::NotFound("時間切れ".into()),
    }
    // 閉じた形が文字の値で分かれる $\sum_{j=0}^{n-1}e^{2\pi ijk/n}$ は、文字が全部スライダーなら、今の値で 1 項ずつ足す道へ
    if matches!(&rep.outcome, Outcome::NotFound(why) if why.starts_with(MISMATCH)) && syms.iter().all(|s| params.contains_key(s)) {
        return None;
    }
    Some(rep)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn faulhaber_matches_powers() {
        let b = bernoulli(8);
        for p in 0..8 {
            let f = faulhaber(p, &b);
            for k in 0..6i64 {
                let d = f.eval(&ri(k + 1)) - f.eval(&ri(k));
                assert_eq!(d, ri(k.pow(p as u32)), "p = {p}, k = {k}");
            }
        }
    }

    #[test]
    fn shift_moves_the_variable() {
        // (x + 1)^2 を 2 ずらすと (x + 3)^2
        let p = Poly::new(vec![ri(1), ri(2), ri(1)]);
        assert_eq!(shift(&p, &ri(2)), Poly::new(vec![ri(9), ri(6), ri(1)]));
    }
}
