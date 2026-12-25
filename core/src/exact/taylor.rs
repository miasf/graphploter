//! 終わりの無い和の中の、回数が文字の導関数 $\sum_{k=0}^{\infty}\frac{f^{(k)}(a)}{k!}(x-a)^k$（文書 33）。
//!
//! $f^{(k)}(a)$ を $k$ の式で書ければ、和を、今までの級数の道が読める和に書き直す。$u=x-a$ として、$f$ を
//! 「初めの有限個の係数」と「$\sum_j c(j)\,u^{mj+r}$ の形の部品」の和に分ける。部品にできるのは:
//!
//! - $e^{c+eu^m}$・$\sin$・$\cos$・$\sinh$・$\cosh$（中は $c+eu^m$）
//! - 有理関数（$u$ か $u^2$ の 1 次の因数だけの分母）・$(c+eu^m)^p$（$c>0$）
//! - 上の 2 つを微分に持つ $\ln$・$\arctan$・$\arcsin$ など（係数を $\frac1k$ 倍する）
//! - 多項式倍（どこでも収束する部品と有理関数だけ。端の収束が打ち消し合いで変わるものは、分けた和では言えないため）と、和
//!
//! 書き直した係数は、本当に微分した初めの 6 個の値と比べる。書けないものは断る（途中までの項の和で済ませない）

use super::convert::Converter;
use super::diff::{diff, subst, subst_checked};
use super::num::{self, Int, Rat};
use super::poly::{self, Poly};
use super::solve::{contains, poly_in};
use super::term::{add, call, div, mul, neg, pow, sub, Atom, Term};
use super::{ball, values, Budget};
use crate::functions::Func;
use crate::parser::{BinOp, Expr, ORDERED_DERIVATIVE};
use std::cell::{Cell, RefCell};

const U: &str = "#u";
const J: &str = "#j";
/// 微分した値と比べる係数の数
const CHECKED: i64 = 6;

fn j() -> Term {
    Term::Sym(J.into())
}

fn whole(k: i64) -> Rat {
    Rat::from(Int::from(k))
}

/// $j!$
fn factorial(t: Term) -> Term {
    call(Func::Gamma, vec![add(vec![t, Term::one()])])
}

fn is_zero(t: &Term) -> bool {
    t.is_zero() || ball::is_zero(t, &mut Vec::new()) == Some(true)
}

/// 部品 $\sum_{j\ge0}c(j)\,u^{mj+r}$
#[derive(Debug, Clone)]
struct Part {
    m: i64,
    r: i64,
    c: Term,
    /// 端の収束が、ほかの部品との打ち消し合いで変わらない（どこでも収束するか、端で項が 0 に近づかない）
    firm: bool,
}

#[derive(Debug, Clone, Default)]
struct Parts {
    /// 有限個の係数（$u$ の次数, 係数）
    few: Vec<(i64, Term)>,
    all: Vec<Part>,
}

impl Parts {
    fn scaled(mut self, by: &Term) -> Parts {
        self.few.iter_mut().for_each(|c| c.1 = mul(vec![c.1.clone(), by.clone()]));
        self.all.iter_mut().for_each(|p| p.c = mul(vec![p.c.clone(), by.clone()]));
        self
    }

    fn shifted(mut self, by: i64) -> Parts {
        self.few.iter_mut().for_each(|c| c.0 += by);
        self.all.iter_mut().for_each(|p| p.r += by);
        self
    }

    fn join(mut self, other: Parts) -> Parts {
        self.few.extend(other.few);
        self.all.extend(other.all);
        self
    }

    /// $\int_0^u$ と、$u=0$ の値
    fn integral(self, start: Term) -> Parts {
        let over = |c: Term, k: Term| div(c, k);
        let few = self.few.into_iter().map(|(k, c)| (k + 1, over(c, Term::int(k + 1)))).chain([(0, start)]).collect();
        let all = self.all.into_iter().map(|p| Part { r: p.r + 1, c: over(p.c, add(vec![mul(vec![Term::int(p.m), j()]), Term::int(p.r + 1)])), firm: false, ..p }).collect();
        Parts { few, all }
    }

    /// $u^k$ の係数
    fn at(&self, k: i64) -> Term {
        let few = self.few.iter().filter(|c| c.0 == k).map(|c| c.1.clone());
        let all = self.all.iter().filter(|p| k >= p.r && (k - p.r) % p.m == 0).map(|p| subst(&p.c, J, &Term::int((k - p.r) / p.m)));
        add(few.chain(all).collect())
    }
}

/// $c+eu^m$（$c$・$e$ は数、$m\ge1$）
fn single(t: &Term) -> Option<(Term, Term, i64)> {
    let c = poly_in(t, U)?;
    let mut hit = None;
    for (k, v) in c.iter().enumerate().skip(1).filter(|(_, v)| !v.is_zero()) {
        if hit.is_some() || !v.is_number() {
            return None;
        }
        hit = Some((k as i64, v.clone()));
    }
    let (m, e) = hit?;
    c[0].is_number().then(|| (c[0].clone(), e, m))
}

fn parts(t: &Term, depth: usize) -> Option<Parts> {
    if depth > 12 {
        return None;
    }
    if !contains(t, U) {
        return Some(Parts { few: vec![(0, t.clone())], ..Parts::default() });
    }
    if let Some(c) = poly_in(t, U).filter(|c| c.iter().all(Term::is_number)) {
        return Some(Parts { few: c.into_iter().enumerate().filter(|(_, v)| !v.is_zero()).map(|(k, v)| (k as i64, v)).collect(), ..Parts::default() });
    }
    if let Some((p, q)) = poly::to_rational(t, U) {
        return rational(&p, &q);
    }
    match t {
        Term::Add(v) => v.iter().try_fold(Parts::default(), |a, x| Some(a.join(parts(x, depth + 1)?))),
        Term::Mul(v) => {
            // 多項式 × 部品
            let (plain, rest): (Vec<Term>, Vec<Term>) = v.iter().cloned().partition(|x| poly_in(x, U).is_some_and(|c| c.iter().all(Term::is_number)));
            if plain.is_empty() {
                return None;
            }
            let by = poly_in(&mul(plain), U)?;
            let inner = parts(&mul(rest), depth + 1)?;
            let count = by.iter().filter(|c| !c.is_zero()).count();
            if count > 1 && !inner.all.iter().all(|p| p.firm) {
                return None;
            }
            Some(by.iter().enumerate().filter(|(_, c)| !c.is_zero()).fold(Parts::default(), |a, (k, c)| a.join(inner.clone().scaled(c).shifted(k as i64))))
        }
        Term::Pow(b, e) if **b == Term::Atom(Atom::E) || (!contains(b, U) && values::real_sign(b) == Some(1)) => {
            let e = if **b == Term::Atom(Atom::E) { (**e).clone() } else { mul(vec![(**e).clone(), call(Func::Ln, vec![(**b).clone()])]) };
            let (c, e, m) = single(&e)?;
            let c = mul(vec![pow(Term::Atom(Atom::E), c), pow(e, j()), pow(factorial(j()), Term::int(-1))]);
            Some(Parts { all: vec![Part { m, r: 0, c, firm: true }], ..Parts::default() })
        }
        Term::Pow(b, p) if p.as_rat().is_some_and(|q| num::as_int(q).is_none()) => {
            let (c, e, m) = single(b)?;
            if values::real_sign(&c)? <= 0 {
                return None;
            }
            // $\binom pj=\frac{(-1)^j\,\Gamma(j-p)}{\Gamma(-p)\,j!}$
            let p = (**p).clone();
            let q = neg(div(e, c.clone()));
            let ratio = div(call(Func::Gamma, vec![sub(j(), p.clone())]), mul(vec![call(Func::Gamma, vec![neg(p.clone())]), factorial(j())]));
            Some(Parts { all: vec![Part { m, r: 0, c: mul(vec![pow(c, p), ratio, pow(q, j())]), firm: false }], ..Parts::default() })
        }
        Term::Fn(f @ (Func::Sin | Func::Cos | Func::Sinh | Func::Cosh), a) if a.len() == 1 => {
            let (c, e, m) = single(&a[0])?;
            let round = matches!(f, Func::Sin | Func::Cos);
            let (s, k) = if round { (Func::Sin, Func::Cos) } else { (Func::Sinh, Func::Cosh) };
            let (s, k) = (call(s, vec![c.clone()]), call(k, vec![c]));
            // 偶数回・奇数回の微分の値
            let (even, odd) = match f {
                Func::Sin | Func::Sinh => (s, k),
                Func::Cos => (k, neg(s)),
                _ => (k, s),
            };
            let square = mul(vec![e.clone(), e.clone()]);
            let base = if round { neg(square) } else { square };
            let twice = mul(vec![Term::int(2), j()]);
            let all = [(0, even, twice.clone()), (1, mul(vec![odd, e]), add(vec![twice, Term::one()]))]
                .into_iter()
                .filter(|(_, v, _)| !is_zero(v))
                .map(|(r, v, n)| Part { m: 2 * m, r: r * m, c: mul(vec![v, pow(base.clone(), j()), pow(factorial(n), Term::int(-1))]), firm: true })
                .collect();
            Some(Parts { all, ..Parts::default() })
        }
        Term::Fn(Func::Ln | Func::Atan | Func::Asin | Func::Acos | Func::Asinh | Func::Atanh, a) if a.len() == 1 => {
            let start = subst_checked(t, U, &Term::zero()).ok()?;
            if !ball::value(&start, 64).ok()?.is_real() {
                return None;
            }
            let slope = super::commands::expand(&diff(t, U).ok()?);
            Some(parts(&slope, depth + 1).or_else(|| parts(&diff(t, U).ok()?, depth + 1))?.integral(start))
        }
        _ => None,
    }
}

/// 有理関数の部品。分母が $u$ の 1 次の因数か、$u^2$ の 1 次の因数だけに分かれるとき
fn rational(p: &Poly, q: &Poly) -> Option<Parts> {
    let g = poly::gcd(p, q);
    let (p, q) = (p.divrem(&g).0, q.divrem(&g).0);
    // u = 0 で値が無い
    if q.eval(&Rat::ZERO).is_zero() {
        return None;
    }
    if let Some(v) = split(&p, &q, 1, 0) {
        return Some(v);
    }
    let odd = |p: &Poly, r: usize| Poly::new(p.0.iter().skip(r).step_by(2).cloned().collect());
    if !odd(&q, 1).is_zero() {
        return None;
    }
    let even = odd(&q, 0);
    Some(split(&odd(&p, 0), &even, 2, 0)?.join(split(&odd(&p, 1), &even, 2, 1)?))
}

/// $u^r\,\frac{p(w)}{q(w)}$（$w=u^m$）の部分分数。分母が有理数の 1 次の因数に分かれなければ None
fn split(p: &Poly, q: &Poly, m: i64, r: i64) -> Option<Parts> {
    let mut out = Parts::default();
    if p.is_zero() {
        return Some(out);
    }
    let (whole_part, pieces) = poly::apart(p, q, &Budget::new(200_000))?;
    out.few.extend(whole_part.0.iter().enumerate().filter(|(_, c)| !c.is_zero()).map(|(k, c)| (m * k as i64 + r, Term::Num(c.clone()))));
    for (top, base, n) in pieces {
        if base.deg() != 1 || top.deg() > 0 {
            return None;
        }
        if top.is_zero() {
            continue;
        }
        // $\frac{A}{(b_1w+b_0)^n}=\frac A{b_0^n}\sum_j\binom{j+n-1}{n-1}\left(-\frac{b_1}{b_0}\right)^jw^j$
        let (b0, b1) = (base.0[0].clone(), base.0[1].clone());
        let mut c = vec![Term::Num(top.0[0].clone()), pow(Term::Num(b0.clone()), Term::int(-i64::from(n))), pow(Term::Num(-b1 / b0), j())];
        for i in 1..i64::from(n) {
            c.push(div(add(vec![j(), Term::int(i)]), Term::int(i)));
        }
        out.all.push(Part { m, r, c: mul(c), firm: true });
    }
    Some(out)
}

/// $f$ の、$a$ のまわりの部品。`f` は [`U`] の式
fn checked(f: &Term) -> Option<Parts> {
    let found = parts(f, 0)?;
    // 初めの係数を、本当に微分した値と比べる
    let mut now = f.clone();
    let mut over = Rat::ONE;
    for k in 0..CHECKED {
        let value = subst_checked(&now, U, &Term::zero()).ok()?;
        let gap = sub(mul(vec![value, Term::Num(over.clone())]), found.at(k));
        let near = ball::value(&gap, 128).ok()?;
        if !gap.is_zero() && !near.contains_zero() {
            return None;
        }
        now = diff(&now, U).ok()?;
        over = over / whole(k + 1);
    }
    Some(found)
}

/// 中身に、和の文字 `k` が回数の導関数があるか
fn orders(body: &Expr, k: &str) -> Vec<Expr> {
    let found = RefCell::new(Vec::new());
    body.rewrite(&|e| {
        if let Expr::Op { op, args } = e {
            if op == ORDERED_DERIVATIVE && args.last().is_some_and(|n| n.uses_var(k)) {
                let mut v = found.borrow_mut();
                if !v.contains(e) {
                    v.push(e.clone());
                }
            }
        }
        None
    });
    found.into_inner()
}

/// 終わりの無い和 $\sum_{k=lo}^{\infty}$ の中に $f^{(k)}(a)$ があれば、$k$ の式で書いた和にする。無ければ None
pub(crate) fn opened(c: &mut Converter, k: &str, args: &[Expr], body: &Expr) -> Option<Result<Expr, String>> {
    let [lo, hi] = args else { return None };
    if hi.infinity_sign() != Some(1) {
        return None;
    }
    let found = orders(body, k);
    let first = found.first()?;
    Some(rewritten(c, k, lo, body, first, found.len()))
}

fn rewritten(c: &mut Converter, k: &str, lo: &Expr, body: &Expr, first: &Expr, count: usize) -> Result<Expr, String> {
    let Expr::Op { args, .. } = first else { return Err("内部エラー: 導関数の形".into()) };
    let [Expr::Apply { name, args: at, .. }, order] = args.as_slice() else { return Err("内部エラー: 導関数の形".into()) };
    let shown = crate::expand::pretty_name(name);
    let refuse = |why: &str| format!("終わりの無い和の中の {shown}⁽ᵏ⁾ は、{why}。Σ の上の端を数にすれば計算できます");
    if count > 1 || *order != Expr::Var(k.into()) {
        return Err(refuse("1 種類で、回数が和の文字そのものの形だけ使えます"));
    }
    let [at] = at.as_slice() else { return Err(refuse("1 変数の関数だけ使えます")) };
    if at.uses_var(k) {
        return Err(refuse("点が和の文字で動く形は使えません"));
    }
    let start = match lo {
        Expr::Num(v) if v.fract() == 0.0 && *v >= 0.0 && *v < 1e6 => *v as i64,
        _ => return Err(refuse("和の始まりが 0 以上の整数のときだけ使えます")),
    };
    let centre = c.term(at).ok().filter(Term::is_number).ok_or_else(|| refuse("微分する点が数のときだけ使えます"))?;
    let point = add(vec![Term::Sym(U.into()), centre]);
    let f = c.term_with(vec![(U.into(), point)], &Expr::Apply { name: name.clone(), primes: 0, args: vec![Expr::Var(U.into())] });
    let f = f.map_err(|_| refuse("関数の式を読めませんでした"))?;
    if subst_checked(&f, U, &Term::zero()).is_err() {
        return Err(refuse("その点で関数の値がありません（0 で割るなど）"));
    }
    let f = super::commands::expand(&f);
    let found = checked(&f).ok_or_else(|| refuse("k の式で書けませんでした（多項式・指数・三角・対数・逆三角・1 次の因数の分数式・その累乗の組み合わせで書ける関数だけ）"))?;
    let num = |v: i64| Expr::Num(v as f64);
    let bin = |op, a: Expr, b: Expr| Expr::Bin(op, Box::new(a), Box::new(b));
    // 中身に、番号と、f^{(k)}(a) = k!·c を入れて、約分する
    let failed = Cell::new(false);
    let mut fill = |index: &Term, coefficient: &Term| -> Option<Expr> {
        let value = mul(vec![factorial(index.clone()), coefficient.clone()]);
        let e = body.rewrite(&|e| (e == first).then(|| Expr::Var("#f".into())));
        let mut free = Vec::new();
        e.collect_vars(&mut free);
        let own = free.iter().filter(|v| crate::equation::coord_index(v).is_some() || v.starts_with('#')).map(|v| (v.clone(), Term::Sym(v.clone())));
        let own: Vec<(String, Term)> = own.filter(|(v, _)| v != "#f" && v != k).chain([("#f".to_string(), value), (k.to_string(), index.clone())]).collect();
        let t = c.term_with(own, &e).ok()?;
        if t.has_division_by_zero() {
            failed.set(true);
        }
        let e = crate::judge::closed::expr(&t)?;
        Some(e.substitute(&|v| (v == J).then(|| Expr::Var(k.into()))))
    };
    let mut out: Vec<Expr> = Vec::new();
    for (n, v) in &found.few {
        if *n >= start && !is_zero(v) {
            out.push(fill(&Term::int(*n), v).ok_or_else(|| refuse("和の項を書き直せませんでした"))?);
        }
    }
    for p in &found.all {
        let from = if start <= p.r { 0 } else { (start - p.r + p.m - 1) / p.m };
        let index = add(vec![mul(vec![Term::int(p.m), j()]), Term::int(p.r)]);
        let term = fill(&index, &p.c).ok_or_else(|| refuse("和の項を書き直せませんでした"))?;
        out.push(Expr::Binder { op: "sum".into(), var: k.into(), args: vec![num(from), Expr::Num(f64::INFINITY)], body: Box::new(term) });
    }
    if failed.get() {
        return Err(refuse("途中の項で 0 で割ります"));
    }
    Ok(out.into_iter().reduce(|a, b| bin(BinOp::Add, a, b)).unwrap_or(num(0)))
}
