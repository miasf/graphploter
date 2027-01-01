//! べき級数で決めた関数 $J(x)=\sum_{k\ge0}c_kx^{ak+b}$ の、係数を比べる証明。
//!
//! - 微分方程式 $xJ''+J'+xJ=0$（係数は $x$ の多項式、$J$ について 1 次）: 両辺の $x^N$ の係数を全部の $N$ で比べる
//! - 中心での値 $J(0)=1$・$J''(0)=-\frac12$: $x^0$ の項だけが残る
//!
//! 受ける項は $c_k=\prod r^{\alpha k+\beta}\prod(\alpha k+\beta)^m\prod((\alpha k+\beta)!)^m$ だけ。この形では、番号を $K$ とした係数の式は
//! $c_K$ と有理式 $R(K)$ の積になる。$R$ の分子の次数を上から押さえ、それより多くの $K$ で 0 なら、$R$ は恒等的に 0（標本の一致ではなく証明）

use super::{free, sides, unwrapped, Ask, Found};
use crate::exact::num::{self, Int, Rat};
use crate::expand::Def;
use crate::functions::Func;
use crate::parser::{BinOp, Expr, SetE};

/// 1 次の因数の零点の大きさの上限。これより先まで数を入れて確かめる
const ROOT: i64 = 64;
/// 受ける微分の回数と、係数の多項式の次数の上限（それより大きい式は、ほかの道へ）
const HIGH: usize = 12;

/// 係数の因数
#[derive(Debug, Clone)]
enum Factor {
    Const(Rat),
    /// $r^{\alpha k+\beta}$
    Power(Rat, i64, i64),
    /// $(\alpha k+\beta)^m$
    Linear(i64, i64, i64),
    /// $((\alpha k+\beta)!)^m$
    Factorial(i64, i64, i64),
}

/// 級数 $\sum_{k\ge lo}c_kx^{ak+b}$
#[derive(Debug, Clone)]
pub(super) struct Series {
    factors: Vec<Factor>,
    a: i64,
    b: i64,
    lo: i64,
}

fn rat(k: i64) -> Rat {
    Rat::from(Int::from(k))
}

fn power(r: &Rat, n: i64) -> Option<Rat> {
    if n.abs() > 100_000 || n < 0 && r.is_zero() {
        return None;
    }
    let p = (0..n.unsigned_abs()).fold(Rat::ONE, |p, _| p * r.clone());
    Some(if n < 0 { Rat::ONE / p } else { p })
}

fn factorial(n: i64) -> Option<Rat> {
    (0..=4000).contains(&n).then(|| rat(1) * (2..=n).fold(Rat::ONE, |p, k| p * rat(k)))
}

impl Factor {
    fn at(&self, k: i64) -> Option<Rat> {
        match self {
            Factor::Const(c) => Some(c.clone()),
            Factor::Power(r, a, b) => power(r, a * k + b),
            Factor::Linear(a, b, m) => power(&rat(a * k + b), *m),
            Factor::Factorial(a, b, m) => power(&factorial(a * k + b)?, *m),
        }
    }

    /// 番号を `s` 進めた比の、分子と分母の次数の和の上限
    fn degree(&self, s: i64) -> i64 {
        match self {
            Factor::Const(_) | Factor::Power(..) => 0,
            Factor::Linear(_, _, m) => 2 * m.abs(),
            Factor::Factorial(a, _, m) => a * m.abs() * s,
        }
    }
}

impl Series {
    fn at(&self, k: i64) -> Option<Rat> {
        self.factors.iter().try_fold(Rat::ONE, |p, f| Some(p * f.at(k)?))
    }

    fn exponent(&self, k: i64) -> i64 {
        self.a * k + self.b
    }

    /// 収束する幅（$\infty$ もある）。0 なら None
    fn radius(&self) -> Option<f64> {
        let order: i64 = self.factors.iter().map(|f| if let Factor::Factorial(a, _, m) = f { a * m } else { 0 }).sum();
        if order != 0 {
            return (order < 0).then_some(f64::INFINITY);
        }
        // 比 |c_{k+1}/c_k| の極限
        let ratio: f64 = self
            .factors
            .iter()
            .map(|f| match f {
                Factor::Power(r, a, _) => r.to_f64().value().abs().powi(*a as i32),
                Factor::Factorial(a, _, m) => (*a as f64).powi((a * m) as i32),
                _ => 1.0,
            })
            .product();
        (ratio.is_finite() && ratio > 0.0).then(|| (1.0 / ratio).powf(1.0 / self.a as f64))
    }

    /// $x=0$ での `p` 回微分の値
    pub(super) fn at_center(&self, p: u32) -> Option<Rat> {
        let p = i64::from(p);
        let k = p - self.b;
        if k % self.a != 0 || k / self.a < self.lo {
            return Some(rat(0));
        }
        Some(self.at(k / self.a)? * factorial(p)?)
    }
}

/// 数の単項式 $rx^d$
fn monomial(e: &Expr, x: &str) -> Option<(Rat, i64)> {
    Some(match e {
        Expr::Num(v) => (num::rat_of_literal(*v)?, 0),
        Expr::Var(v) if v == x => (Rat::ONE, 1),
        Expr::Neg(a) => monomial(a, x).map(|(r, d)| (-r, d))?,
        Expr::Bin(BinOp::Mul, a, b) => {
            let (p, q) = (monomial(a, x)?, monomial(b, x)?);
            (p.0 * q.0, p.1 + q.1)
        }
        Expr::Bin(BinOp::Div, a, b) => {
            let (p, q) = (monomial(a, x)?, monomial(b, x)?);
            if q.0.is_zero() {
                return None;
            }
            (p.0 / q.0, p.1 - q.1)
        }
        Expr::Bin(BinOp::Pow, a, n) => {
            let (r, d) = monomial(a, x)?;
            let n = super::integer(n)?;
            (power(&r, n)?, d * n)
        }
        _ => return None,
    })
}

struct Reader<'a> {
    k: &'a str,
    x: &'a str,
    factors: Vec<Factor>,
    /// $x$ の指数 $(a,b)$
    power: (i64, i64),
}

impl Reader<'_> {
    /// 因数 $e^m$ を読む
    fn read(&mut self, e: &Expr, m: i64) -> Option<()> {
        if !e.uses_var(self.k) {
            if let Some((r, d)) = monomial(e, self.x) {
                self.factors.push(Factor::Const(power(&r, m)?));
                self.power.1 += d * m;
                return Some(());
            }
        }
        match e {
            Expr::Neg(a) => {
                self.factors.push(Factor::Const(power(&rat(-1), m)?));
                self.read(a, m)
            }
            Expr::Bin(BinOp::Mul, a, b) => {
                self.read(a, m)?;
                self.read(b, m)
            }
            Expr::Bin(BinOp::Div, a, b) => {
                self.read(a, m)?;
                self.read(b, -m)
            }
            Expr::Bin(BinOp::Pow, b, n) => {
                if let Some(n) = super::integer(n) {
                    return self.read(b, m * n);
                }
                let (c, d) = crate::judge::index_form(n, self.k)?;
                if b.uses_var(self.k) {
                    return None;
                }
                let (r, by) = monomial(b, self.x)?;
                if r.is_zero() {
                    return None;
                }
                self.factors.push(Factor::Power(r, c * m, d * m));
                self.power.0 += by * c * m;
                self.power.1 += by * d * m;
                Some(())
            }
            Expr::Call(Func::Gamma, v) if v.len() == 1 => {
                let (a, b) = crate::judge::index_form(&v[0], self.k)?;
                let b = b - 1;
                (a > 0 && b.abs() <= ROOT).then(|| self.factors.push(Factor::Factorial(a, b, m)))
            }
            e => {
                let (a, b) = crate::judge::index_form(e, self.k)?;
                (a != 0 && b.abs() <= ROOT * a.abs()).then(|| self.factors.push(Factor::Linear(a, b, m)))
            }
        }
    }
}

/// 式 $\sum_{k=lo}^\infty c_kx^{ak+b}$（前に数の係数があってもよい）
fn of_expr(e: &Expr, x: &str) -> Option<Series> {
    match e {
        Expr::Binder { op, var, args, body } if op == "sum" && args.len() == 2 && args[1].infinity_sign() == Some(1) && var != x => {
            let lo = super::integer(&args[0]).filter(|n| (0..=ROOT).contains(n))?;
            let mut r = Reader { k: var, x, factors: Vec::new(), power: (0, 0) };
            r.read(body, 1)?;
            let (a, b) = r.power;
            let s = Series { factors: r.factors, a, b, lo };
            // 階乗の中身が負の番号・負のべきの項は無い
            let inside = s.factors.iter().all(|f| !matches!(f, Factor::Factorial(a, b, _) if a * lo + b < 0));
            (a > 0 && s.exponent(lo) >= 0 && inside).then_some(s)
        }
        Expr::Bin(BinOp::Mul, c, s) if !c.uses_var(x) => {
            let c = monomial(c, x)?.0;
            let mut s = of_expr(s, x)?;
            s.factors.push(Factor::Const(c));
            Some(s)
        }
        _ => None,
    }
}

/// べき級数で決めた関数
pub(super) fn defined(name: &str) -> Option<Series> {
    let defs = crate::expand::current_defs();
    let Some(Def::Function { args, body }) = defs.get(name) else { return None };
    let [x] = args.as_slice() else { return None };
    of_expr(body, x)
}

/// $\sum_jP_j(x)F_j^{(p_j)}(x)+P(x)$: 多項式は、次数の小さいほうからの係数
#[derive(Default, Clone)]
struct Linear {
    own: Vec<Rat>,
    of: Vec<(String, u32, Vec<Rat>)>,
}

fn plus(a: &[Rat], b: &[Rat]) -> Vec<Rat> {
    (0..a.len().max(b.len())).map(|k| a.get(k).cloned().unwrap_or(rat(0)) + b.get(k).cloned().unwrap_or(rat(0))).collect()
}

fn times(a: &[Rat], b: &[Rat]) -> Vec<Rat> {
    let mut out = vec![rat(0); (a.len() + b.len()).saturating_sub(1)];
    for (i, p) in a.iter().enumerate() {
        for (j, q) in b.iter().enumerate() {
            out[i + j] += p.clone() * q.clone();
        }
    }
    out
}

impl Linear {
    fn scaled(&self, p: &[Rat]) -> Linear {
        Linear { own: times(&self.own, p), of: self.of.iter().map(|(n, k, q)| (n.clone(), *k, times(q, p))).collect() }
    }

    fn plus(mut self, other: Linear) -> Linear {
        self.own = plus(&self.own, &other.own);
        for (n, k, q) in other.of {
            match self.of.iter_mut().find(|t| t.0 == n && t.1 == k) {
                Some(t) => t.2 = plus(&t.2, &q),
                None => self.of.push((n, k, q)),
            }
        }
        self
    }
}

fn linear(e: &Expr, x: &str, deep: u8) -> Option<Linear> {
    let own = |v: Vec<Rat>| Some(Linear { own: v, of: Vec::new() });
    match e {
        Expr::Num(v) => own(vec![num::rat_of_literal(*v)?]),
        Expr::Var(v) if v == x => own(vec![rat(0), rat(1)]),
        Expr::Neg(a) => Some(linear(a, x, deep)?.scaled(&[rat(-1)])),
        Expr::Bin(BinOp::Add, a, b) => Some(linear(a, x, deep)?.plus(linear(b, x, deep)?)),
        Expr::Bin(BinOp::Sub, a, b) => Some(linear(a, x, deep)?.plus(linear(b, x, deep)?.scaled(&[rat(-1)]))),
        Expr::Bin(BinOp::Mul, a, b) => {
            let (a, b) = (linear(a, x, deep)?, linear(b, x, deep)?);
            match (a.of.is_empty(), b.of.is_empty()) {
                (true, _) => Some(b.scaled(&a.own)),
                (_, true) => Some(a.scaled(&b.own)),
                _ => None,
            }
        }
        Expr::Bin(BinOp::Div, a, b) => {
            let b = linear(b, x, deep)?;
            let ([c], true) = (b.own.as_slice(), b.of.is_empty()) else { return None };
            (!c.is_zero()).then_some(())?;
            Some(linear(a, x, deep)?.scaled(&[Rat::ONE / c.clone()]))
        }
        Expr::Bin(BinOp::Pow, a, n) => {
            let n = super::integer(n).filter(|n| (0..=HIGH as i64).contains(n))?;
            let a = linear(a, x, deep)?;
            a.of.is_empty().then_some(())?;
            own((0..n).fold(vec![rat(1)], |p, _| times(&p, &a.own)))
        }
        Expr::Apply { name, primes, args } if matches!(args.as_slice(), [Expr::Var(v)] if v == x) => {
            if defined(name).is_some() {
                return Some(Linear { own: Vec::new(), of: vec![(name.clone(), u32::from(*primes), vec![rat(1)])] });
            }
            let defs = crate::expand::current_defs();
            let Some(Def::Function { args: formal, body }) = defs.get(name) else { return None };
            if *primes > 0 || deep > 3 || formal.len() != 1 {
                return None;
            }
            linear(&body.substitute(&|v: &str| (v == formal[0]).then(|| Expr::Var(x.into()))), x, deep + 1)
        }
        Expr::Binder { op, var, args, body } if op == "diff" && var == x => {
            let n = if args.is_empty() { 1 } else { super::integer(args.first()?).filter(|n| (1..=HIGH as i64).contains(n))? };
            let inner = linear(body, x, deep)?;
            // 1 つの関数の、数の係数の微分だけ
            let ([(name, k, c)], true) = (inner.of.as_slice(), inner.own.iter().all(Rat::is_zero)) else { return None };
            let [c] = c.as_slice() else { return None };
            Some(Linear { own: Vec::new(), of: vec![(name.clone(), k + n as u32, vec![c.clone()])] })
        }
        _ => None,
    }
}

/// 級数の微分 $F^{(p)}$ に $x^m$ を掛けた項: $x^{ak+b-p+m}$ の係数は $c_k(ak+b)(ak+b-1)\cdots$
struct Part {
    s: Series,
    p: i64,
    m: i64,
    c: Rat,
}

impl Part {
    /// $x^n$ の係数
    fn at(&self, n: i64) -> Option<Rat> {
        let k = n - self.m + self.p - self.s.b;
        if k % self.s.a != 0 || k / self.s.a < self.s.lo {
            return Some(rat(0));
        }
        let k = k / self.s.a;
        let e = self.s.exponent(k);
        let falling = (0..self.p).fold(Rat::ONE, |t, j| t * rat(e - j));
        if falling.is_zero() {
            return Some(rat(0));
        }
        Some(self.c.clone() * self.s.at(k)? * falling)
    }
}

/// 範囲が、収束する区間の中か
fn covered(range: Option<&SetE>, radius: f64, ask: &Ask) -> bool {
    if radius == f64::INFINITY {
        return range.is_none_or(|s| matches!(s, SetE::Numbers('ℝ' | 'ℚ' | 'ℤ' | 'ℕ') | SetE::Interval { .. }));
    }
    let Some(SetE::Interval { lo, hi, lo_open, hi_open }) = range else { return false };
    let value = |e: &Expr| super::value_at(e, &[], ask.params);
    let fits = |v: f64, open: bool| v.abs() < radius * (1.0 - 1e-9) || open && v.abs() <= radius * (1.0 + 1e-12);
    matches!((value(lo), value(hi)), (Some(a), Some(b)) if fits(a, *lo_open) && fits(b, *hi_open))
}

/// 級数で決めた関数の、1 次の微分方程式
pub(super) fn equation(ask: &Ask) -> Option<Found> {
    let (names, body) = unwrapped(ask.formula?);
    let (l, r) = sides(body)?;
    let (x, range) = match names.as_slice() {
        [(x, range)] => (x.to_string(), *range),
        [] => {
            let mut v = free(l, ask.params);
            v.extend(free(r, ask.params));
            v.dedup();
            (v.first().filter(|x| v.iter().all(|y| y == *x))?.clone(), None)
        }
        _ => return None,
    };
    let gap = linear(l, &x, 0)?.plus(linear(r, &x, 0)?.scaled(&[rat(-1)]));
    if gap.of.is_empty() || gap.own.len() > HIGH || gap.of.iter().any(|t| t.1 as usize > HIGH || t.2.len() > HIGH) {
        return None;
    }
    let mut parts = Vec::new();
    for (name, p, c) in &gap.of {
        let s = defined(name)?;
        if !covered(range, s.radius()?, ask) {
            return None;
        }
        for (m, c) in c.iter().enumerate().filter(|(_, c)| !c.is_zero()) {
            parts.push(Part { s: s.clone(), p: i64::from(*p), m: m as i64, c: c.clone() });
        }
    }
    let first = &parts.first()?.s;
    // 係数の比が有理式になるのは、1 つの関数だけのとき
    if gap.of.iter().any(|t| t.0 != gap.of[0].0) {
        return None;
    }
    let a = first.a;
    // 番号のずれの幅と、有理式の次数の上限
    let shift = parts.iter().map(|t| (t.m - t.p).abs() / a + 1).max()? * 2;
    let degree: i64 = parts.iter().map(|t| t.p + t.s.factors.iter().map(|f| f.degree(shift)).sum::<i64>()).sum();
    let count = degree.max(ROOT) + shift + first.lo + HIGH as i64 + 2;
    if count > 2000 {
        return None;
    }
    let shown = |n: i64, v: &Rat| format!("x^{n} の係数を比べると、左辺 − 右辺の係数は {} で、0 になりません", fraction(v)).replace("x^", &format!("{x}^"));
    for n in 0..(count * a + HIGH as i64) {
        let own = gap.own.get(n as usize).cloned().unwrap_or(rat(0));
        let total = parts.iter().try_fold(own, |t, p| Some(t + p.at(n)?))?;
        if !total.is_zero() {
            // 範囲が 1 点に縮んでいなければ、べき級数は係数で決まる
            let wide = range.is_none_or(|s| matches!(s, SetE::Numbers('ℝ') | SetE::Interval { .. }));
            return if wide { Found::no(shown(n, &total)) } else { None };
        }
    }
    Found::yes("級数の係数を、どの次数でも比べて確かめた（係数の比は番号の有理式なので、次数より多くの番号で 0 なら、いつも 0）")
}

/// 分数の見せ方
pub(super) fn fraction(v: &Rat) -> String {
    let (p, q) = (v.numerator().to_string().replace('-', "−"), v.denominator().to_string());
    if q == "1" { p } else { format!("{p}/{q}") }
}

/// $J(0)=1$・$J''(0)=-\frac12$: 中心での値と、数の比べ
pub(super) fn at_zero(ask: &Ask) -> Option<Found> {
    let (l, r) = sides(ask.formula?)?;
    let value = |e: &Expr| {
        let (name, p, at) = super::theorems::called(e)?;
        (super::integer(at) == Some(0)).then(|| defined(&name)?.at_center(p)).flatten()
    };
    let (v, other) = match (value(l), value(r)) {
        (Some(v), None) => (v, r),
        (None, Some(v)) => (v, l),
        _ => return None,
    };
    let truth = crate::belongs::equal(&crate::judge::literal::written(&v), other, ask.params)?;
    Some(Found { truth, why: format!("べき級数の中心での値は、x⁰ の項だけで決まり {} です", fraction(&v)) })
}
