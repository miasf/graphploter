//! 有理型関数の恒等式: $\Gamma(s)\Gamma(1-s)=\frac\pi{\sin\pi s}$・$\Gamma(z)\Gamma(z+\frac12)=2^{1-2z}\sqrt\pi\,\Gamma(2z)$ と、
//! $\pi\cot\pi z=\frac1z+\sum\frac{2z}{z^2-n^2}$ のような部分分数・無限積。
//!
//! - $\Gamma$ と三角関数の積は、倍数公式・相反公式・$\Gamma(s+1)=s\Gamma(s)$・$\sin$ の倍角の積で、$\Gamma(s+c)$・$\sin\pi(s+c)$（$0\le c<1$）の累乗の形に直す。
//!   この形は 1 通りなので、等しいかどうかが決まる
//! - $\sum_{n=1}^\infty$・$\prod_{n=1}^\infty$ のある等式は、区間 $(0,\frac12)$ の実数で示せば、一致の定理から複素数でも成り立つ（両辺が有理型のときだけ）

use std::collections::BTreeMap;

use crate::eval::Params;
use crate::exact::num::{as_int, rat_of_literal, Rat};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};
use crate::textbook::chance::poly::{Frac, Poly};

type Exponents = BTreeMap<Rat, i64>;

/// $R(s)\,\pi^a\prod p^{\alpha s+\beta}\prod\Gamma(s+c)^k\prod\sin^k\pi(s+c)$
#[derive(Debug, Clone)]
struct Form {
    rational: Frac,
    pi: Rat,
    bases: BTreeMap<i64, (Rat, Rat)>,
    gammas: Exponents,
    sines: Exponents,
    /// $e^{p(s)}$ の p（$\gamma$ は文字 `#g`）
    exp: Poly,
}

const S: &str = "s";

fn half() -> Rat {
    Rat::ONE / Rat::from(2)
}

fn constant(r: Rat) -> Frac {
    Frac::of(Poly::num(r))
}

fn s_plus(c: &Rat) -> Frac {
    Frac::of(Poly::var(S).add(&Poly::num(c.clone())))
}

fn small(r: &Rat) -> Option<i64> {
    as_int(r)?.try_into().ok()
}

impl Form {
    fn of(rational: Frac) -> Form {
        Form { rational, pi: Rat::ZERO, bases: BTreeMap::new(), gammas: BTreeMap::new(), sines: BTreeMap::new(), exp: Poly::num(Rat::ZERO) }
    }

    fn times(mut self, o: &Form, k: i64) -> Option<Form> {
        let p = o.rational.pow(u32::try_from(k.unsigned_abs()).ok().filter(|k| *k <= 12)?)?;
        self.rational = if k < 0 { self.rational.div(&p)? } else { self.rational.mul(&p)? };
        self.pi += o.pi.clone() * Rat::from(k);
        self.exp = self.exp.add(&o.exp.scale(&Rat::from(k)));
        for (b, (x, y)) in &o.bases {
            let e = self.bases.entry(*b).or_insert((Rat::ZERO, Rat::ZERO));
            e.0 += x.clone() * Rat::from(k);
            e.1 += y.clone() * Rat::from(k);
        }
        for (mine, other) in [(&mut self.gammas, &o.gammas), (&mut self.sines, &o.sines)] {
            for (c, n) in other {
                *mine.entry(c.clone()).or_insert(0) += n * k;
            }
        }
        Some(self)
    }

    /// 正の整数 b の $b^{\alpha s+\beta}$
    fn power(mut self, b: i64, slope: &Rat, rest: &Rat) -> Option<Form> {
        let mut n = b;
        let mut p = 2;
        while n > 1 {
            while n % p == 0 {
                let e = self.bases.entry(p).or_insert((Rat::ZERO, Rat::ZERO));
                e.0 += slope.clone();
                e.1 += rest.clone();
                n /= p;
            }
            p += 1;
            if p > 10_000 {
                return None;
            }
        }
        Some(self)
    }

    /// $\Gamma(s+c)$
    fn gamma(c: &Rat) -> Option<Form> {
        // Γ(s+c) = (s+c−1)…(s+c₀) Γ(s+c₀)
        let whole = small(&floor(c)).filter(|k| k.unsigned_abs() <= 12)?;
        let low = c.clone() - Rat::from(whole);
        let mut out = Form::of(constant(Rat::ONE));
        for j in 0..whole.abs() {
            let f = s_plus(&(low.clone() + Rat::from(if whole > 0 { j } else { -1 - j })));
            out.rational = if whole > 0 { out.rational.mul(&f)? } else { out.rational.div(&f)? };
        }
        out.gammas.insert(low, 1);
        Some(out)
    }

    /// $\sin\pi(s+c)$
    fn sine(c: &Rat) -> Option<Form> {
        let whole = small(&floor(c))?;
        let mut out = Form::of(constant(Rat::from(if whole % 2 == 0 { 1 } else { -1 })));
        out.sines.insert(c.clone() - Rat::from(whole), 1);
        Some(out)
    }

    /// $\sin\pi(as+b)$（a は 0 でない整数）
    fn wave(a: i64, b: &Rat) -> Option<Form> {
        if a < 0 {
            return Form::of(constant(Rat::from(-1))).times(&Form::wave(-a, &-b.clone())?, 1);
        }
        // sin(mu) = 2^{m−1} Π sin(u + kπ/m)
        let mut out = Form::of(constant(Rat::from(2i64.checked_pow(u32::try_from(a - 1).ok().filter(|k| *k < 12)?)?)));
        for k in 0..a {
            out = out.times(&Form::sine(&((b.clone() + Rat::from(k)) / Rat::from(a)))?, 1)?;
        }
        Some(out)
    }

    /// $\Gamma(as+b)$（a は 0 でない整数）
    fn factorial(a: i64, b: &Rat) -> Option<Form> {
        if a < 0 {
            // Γ(1−u) = π/(sin πu Γ(u))
            let u = Rat::ONE - b.clone();
            let mut out = Form::of(constant(Rat::ONE));
            out.pi = Rat::ONE;
            return out.times(&Form::wave(-a, &u)?, -1)?.times(&Form::factorial(-a, &u)?, -1);
        }
        if a == 1 {
            return Form::gamma(b);
        }
        // Γ(mu) = (2π)^{(1−m)/2} m^{mu−1/2} Π Γ(u+k/m)、u = s + b/m
        let m = Rat::from(a);
        let low = Rat::from(1 - a) * half();
        let mut out = Form::of(constant(Rat::ONE));
        out.pi = low.clone();
        out = out.power(2, &Rat::ZERO, &low)?.power(a, &m, &(b.clone() - half()))?;
        for k in 0..a {
            out = out.times(&Form::gamma(&((b.clone() + Rat::from(k)) / m.clone()))?, 1)?;
        }
        Some(out)
    }

    /// 1 か（正の数の累乗・π・Γ・sin は、互いに打ち消し合わない）
    fn is_one(&self) -> Option<bool> {
        if !self.exp.is_zero() || self.pi != Rat::ZERO || self.gammas.values().chain(self.sines.values()).any(|k| *k != 0) {
            return Some(false);
        }
        let mut r = self.rational.clone();
        for (b, (x, y)) in &self.bases {
            if *x != Rat::ZERO || !y.is_int() {
                return Some(false);
            }
            let k = small(y).filter(|k| k.unsigned_abs() <= 200)?;
            for _ in 0..k.abs() {
                let b = constant(Rat::from(*b));
                r = if k > 0 { r.mul(&b)? } else { r.div(&b)? };
            }
        }
        r.same(&constant(Rat::ONE))
    }
}

fn floor(r: &Rat) -> Rat {
    Rat::from(r.clone().floor())
}

/// 1 次式 $as+b$。`circle` なら $\pi(as+b)$
fn line(e: &Expr, z: &str, circle: bool) -> Option<(Rat, Rat)> {
    let e = e.rewrite(&|x| matches!(x, Expr::Const(Constant::Pi)).then(|| Expr::Var("#pi".into())));
    let f = crate::textbook::chance::poly::read(&e, &|n| {
        if n == z { Some(Frac::of(Poly::var(S))) } else { (circle && n == "#pi").then(|| Frac::of(Poly::var("#pi"))) }
    })?;
    if !f.1.letters().is_empty() {
        return None;
    }
    let below = f.1.eval(&|_| None)?;
    let mut out = (Rat::ZERO, Rat::ZERO);
    for (key, c) in &f.0 .0 {
        let mut key = key.clone();
        if circle && key.remove("#pi") != Some(1) {
            return None;
        }
        let c = c.clone() / below.clone();
        match key.iter().collect::<Vec<_>>().as_slice() {
            [] => out.1 = c,
            [(n, 1)] if n.as_str() == S => out.0 = c,
            _ => return None,
        }
    }
    Some(out)
}

fn read(e: &Expr, z: &str) -> Option<Form> {
    let go = |e: &Expr| read(e, z);
    let one = || Form::of(constant(Rat::ONE));
    Some(match e {
        Expr::Num(v) => Form::of(constant(rat_of_literal(*v).filter(|v| *v != Rat::ZERO)?)),
        Expr::Const(Constant::Pi) => Form { pi: Rat::ONE, ..one() },
        Expr::Var(n) if n == z => Form::of(s_plus(&Rat::ZERO)),
        Expr::Neg(a) => Form::of(constant(Rat::from(-1))).times(&go(a)?, 1)?,
        Expr::Bin(BinOp::Mul, a, b) => go(a)?.times(&go(b)?, 1)?,
        Expr::Bin(BinOp::Div, a, b) => go(a)?.times(&go(b)?, -1)?,
        Expr::Bin(BinOp::Add | BinOp::Sub, ..) => {
            let f = crate::textbook::chance::poly::read(e, &|n| (n == z).then(|| Frac::of(Poly::var(S))))?;
            (!f.0.is_zero()).then(|| Form::of(f))?
        }
        Expr::Bin(BinOp::Pow, a, k) => {
            if let Expr::Num(k) = **k {
                if k.fract() == 0.0 && k.abs() <= 12.0 {
                    return one().times(&go(a)?, k as i64);
                }
            }
            if matches!(**a, Expr::Const(Constant::E)) {
                return Some(Form { exp: exponent(k, z)?, ..one() });
            }
            let Expr::Num(b) = **a else { return None };
            let (x, y) = line(k, z, false)?;
            one().power((b >= 2.0 && b.fract() == 0.0 && b < 1e6).then_some(b as i64)?, &x, &y)?
        }
        Expr::Binder { op, var, args, body } if op == "prod" && matches!(args.as_slice(), [Expr::Num(1.0), hi] if hi.infinity_sign() == Some(1)) => product(var, body, z)?,
        Expr::Call(Func::Sqrt, v) => match &v[0] {
            Expr::Const(Constant::Pi) => Form { pi: half(), ..one() },
            Expr::Num(b) if *b >= 2.0 && b.fract() == 0.0 && *b < 1e6 => one().power(*b as i64, &Rat::ZERO, &half())?,
            Expr::Bin(BinOp::Mul, a, b) if matches!(**b, Expr::Const(Constant::Pi)) => {
                let Expr::Num(a) = **a else { return None };
                Form { pi: half(), ..one() }.power((a >= 2.0 && a.fract() == 0.0 && a < 1e6).then_some(a as i64)?, &Rat::ZERO, &half())?
            }
            _ => return None,
        },
        Expr::Call(Func::Gamma, v) => {
            let (a, b) = line(&v[0], z, false)?;
            Form::factorial(small(&a).filter(|a| *a != 0 && a.unsigned_abs() <= 8)?, &b)?
        }
        Expr::Call(f @ (Func::Sin | Func::Cos | Func::Tan | Func::Cot | Func::Sec | Func::Csc), v) => {
            let (a, b) = line(&v[0], z, true)?;
            let a = small(&a).filter(|a| *a != 0 && a.unsigned_abs() <= 8)?;
            let (sin, cos) = (Form::wave(a, &b)?, Form::wave(a, &(b + half()))?);
            match f {
                Func::Sin => sin,
                Func::Cos => cos,
                Func::Tan => sin.times(&cos, -1)?,
                Func::Cot => cos.times(&sin, -1)?,
                Func::Sec => one().times(&cos, -1)?,
                _ => one().times(&sin, -1)?,
            }
        }
        _ => return None,
    })
}

/// 肩の多項式（$\gamma$ と s の）
fn exponent(k: &Expr, z: &str) -> Option<Poly> {
    let k = k.rewrite(&|x| matches!(x, Expr::Const(Constant::EulerGamma)).then(|| Expr::Var("#g".into())));
    let f = crate::textbook::chance::poly::read(&k, &|n| if n == z { Some(Frac::of(Poly::var(S))) } else { (n == "#g").then(|| Frac::of(Poly::var("#g"))) })?;
    f.1.letters().is_empty().then(|| Some(f.0.scale(&(Rat::ONE / f.1.eval(&|_| None)?))))?
}

/// 無限積 $\prod_{n\ge1}(1+\frac un)e^{-u/n}=\frac{e^{-\gamma u}}{\Gamma(1+u)}$・$\prod_{n\ge1}(1-\frac{u^2}{n^2})=\frac1{\Gamma(1+u)\Gamma(1-u)}$（u は s の 1 次式）
fn product(n: &str, body: &Expr, z: &str) -> Option<Form> {
    let leaf = |v: &str| if v == z { Some(Frac::of(Poly::var(S))) } else { (v == n).then(|| Frac::of(Poly::var("#n"))) };
    let read = |e: &Expr| crate::textbook::chance::poly::read(e, &leaf);
    let (factor, up) = match body {
        Expr::Bin(BinOp::Mul, a, b) => match (&**a, &**b) {
            (a, Expr::Bin(BinOp::Pow, e, k)) | (Expr::Bin(BinOp::Pow, e, k), a) if matches!(**e, Expr::Const(Constant::E)) => (a, Some(&**k)),
            _ => return None,
        },
        b => (b, None),
    };
    let rest = read(factor)?.sub(&constant(Rat::ONE))?;
    let index = Frac::of(Poly::var("#n"));
    // n を含まない s の 1 次式 u
    let one_line = |f: &Frac| -> Option<(Rat, Rat)> {
        let at = |s: i64, n: i64| f.eval(&|v| Some(Rat::from(if v == S { s } else { n })));
        let (b, a) = (at(0, 1)?, at(1, 1)? - at(0, 1)?);
        let u = Frac::of(Poly::var(S).scale(&a).add(&Poly::num(b.clone())));
        f.same(&u)?.then_some((a, b))
    };
    let gamma = |a: &Rat, b: &Rat| Form::factorial(small(a).filter(|a| *a != 0 && a.unsigned_abs() <= 8)?, &(Rat::ONE + b.clone()));
    let one = Form::of(constant(Rat::ONE));
    if let Some(k) = up {
        if !rest.add(&read(k)?)?.0.is_zero() {
            return None;
        }
        let (a, b) = one_line(&rest.mul(&index)?)?;
        let u = Poly::var(S).scale(&a).add(&Poly::num(b.clone()));
        let mut out = one.times(&gamma(&a, &b)?, -1)?;
        out.exp = Poly::num(Rat::ZERO).sub(&u.mul(&Poly::var("#g"))?);
        return Some(out);
    }
    // −u² = (因子 − 1) n²
    let square = rest.neg().mul(&index)?.mul(&index)?;
    let at = |s: i64| square.eval(&|v| Some(Rat::from(if v == S { s } else { 1 })));
    if at(0)? != Rat::ZERO {
        return None;
    }
    let a2 = at(1)?;
    let root = |r: &Rat| -> Option<Rat> {
        let (p, q): (i64, i64) = (r.numerator().clone().try_into().ok()?, crate::exact::num::Int::from(r.denominator().clone()).try_into().ok()?);
        let of = |v: i64| (v > 0).then(|| (v as f64).sqrt().round() as i64).filter(|w| w * w == v);
        Some(Rat::from(of(p)?) / Rat::from(of(q)?))
    };
    let a = root(&a2)?;
    let s = Poly::var(S);
    if !square.same(&Frac::of(s.mul(&s)?.scale(&a2)))? {
        return None;
    }
    one.times(&gamma(&a, &Rat::ZERO)?, -1)?.times(&gamma(&-a, &Rat::ZERO)?, -1)
}

/// 有理式を、計算エンジンの文に
fn written(f: &Frac, z: &str, n: &str) -> String {
    let side = |p: &Poly| {
        let all: Vec<String> = p.0.iter().map(|(key, c)| {
            let mut t = format!("({c})");
            for (v, k) in key {
                t.push_str(&format!("*{}^({k})", if v == S { z } else { n }));
            }
            t
        }).collect();
        all.join("+")
    };
    format!("(({})/({}))", side(&f.0), side(&f.1))
}

/// $\int_0^\infty\frac{x^{p-1}}{(1+x^m)^k}dx=\frac{\Gamma(p/m)\Gamma(k-p/m)}{m\,(k-1)!}$（p は s の 1 次式、$0<p<mk$）。s の範囲も
fn beta_integral(e: &Expr, z: &str) -> Option<(Form, Rat, Rat)> {
    let Expr::Binder { op, var, args, body } = e else { return None };
    let [Expr::Num(0.0), hi] = args.as_slice() else { return None };
    if op != "int" || hi.infinity_sign() != Some(1) {
        return None;
    }
    let Expr::Bin(BinOp::Div, up, below) = &**body else { return None };
    let is_x = |e: &Expr| matches!(e, Expr::Var(v) if v == var);
    let (a, b) = match &**up {
        Expr::Bin(BinOp::Pow, x, k) if is_x(x) => line(k, z, false)?,
        _ => return None,
    };
    let (sum, k) = match &**below {
        Expr::Bin(BinOp::Pow, s, k) if matches!(**s, Expr::Bin(BinOp::Add, ..)) => (&**s, if let Expr::Num(k) = **k { k } else { return None }),
        s => (s, 1.0),
    };
    let Expr::Bin(BinOp::Add, p, q) = sum else { return None };
    let other = if **p == Expr::Num(1.0) { q } else if **q == Expr::Num(1.0) { p } else { return None };
    let m = match &**other {
        x if is_x(x) => 1.0,
        Expr::Bin(BinOp::Pow, x, m) if is_x(x) => if let Expr::Num(m) = **m { m } else { return None },
        _ => return None,
    };
    if m < 1.0 || m.fract() != 0.0 || m > 8.0 || k < 1.0 || k.fract() != 0.0 || k > 8.0 || a <= Rat::ZERO {
        return None;
    }
    let (m, k) = (Rat::from(m as i64), k as i64);
    // p/m = (a s + b + 1)/m
    let (x, y) = (a.clone() / m.clone(), (b.clone() + Rat::ONE) / m.clone());
    let x = small(&x).filter(|x| x.unsigned_abs() <= 8)?;
    let below = (1..k).product::<i64>();
    let mut out = Form::of(constant(Rat::ONE / (m.clone() * Rat::from(below))));
    out = out.times(&Form::factorial(x, &y)?, 1)?.times(&Form::factorial(-x, &(Rat::from(k) - y))?, 1)?;
    let low = -(b + Rat::ONE) / a.clone();
    Some((out, low.clone(), low + m * Rat::from(k) / a))
}

fn has(e: &Expr, hit: &dyn Fn(&Expr) -> bool) -> bool {
    let found = std::cell::Cell::new(false);
    let _ = e.rewrite(&|x| {
        found.set(found.get() || hit(x));
        None
    });
    found.get()
}

/// 両辺が z の有理型関数の形か（$\Gamma$・三角関数・指数関数と四則、番号の和・積）
fn meromorphic(e: &Expr, z: &str) -> bool {
    // 番号の累乗 z^n は、収束する範囲が限られる。分母に階乗のある $\sum\frac1{n!z^n}$ は、どこでも収束する
    let factorial = has(e, &|x| matches!(x, Expr::Call(Func::Gamma, v) if !v[0].uses_var(z) && !matches!(v[0], Expr::Num(_))));
    !has(e, &|x| match x {
        Expr::Call(f, v) => v.iter().any(|a| a.uses_var(z)) && !matches!(f, Func::Gamma | Func::Sin | Func::Cos | Func::Tan | Func::Cot | Func::Sec | Func::Csc | Func::Sinh | Func::Cosh | Func::Tanh | Func::Exp),
        Expr::Bin(BinOp::Pow, a, k) => a.uses_var(z) && !(factorial && matches!(**k, Expr::Var(_))) && !matches!(&**k, Expr::Num(v) if v.fract() == 0.0) && !matches!(&**k, Expr::Neg(k) if matches!(**k, Expr::Num(v) if v.fract() == 0.0)),
        Expr::Apply { .. } | Expr::Cond(_) => true,
        Expr::Op { .. } => true,
        Expr::Binder { op, .. } => !matches!(op.as_str(), "sum" | "prod" | "lim"),
        _ => false,
    })
}

/// 文の中の名前 `from` を `to` に
pub(super) fn renamed(source: &str, from: &str, to: &str) -> Option<String> {
    let s = crate::generic::Scan::new(source)?;
    let mut out = String::new();
    for k in 0..s.len_tokens() {
        let text = s.chars(s.start(k), s.start(k + 1));
        if matches!(s.tok(k), Some(crate::parser::Tok::Var(n)) if n == from) {
            let gap = |c: Option<char>| c.is_some_and(char::is_alphabetic);
            out.push_str(if gap(out.chars().last()) { " " } else { "" });
            out.push_str(to);
            out.push(' ');
        } else {
            out.push_str(&text);
        }
    }
    Some(out)
}

/// $\lim_{N\to\infty}\sum_{n=-N}^Nf(n)$ を、$f(0)+\sum_{n=1}^\infty(f(n)+f(-n))$ に（左右を同じ速さで足す和の、定義のまま）
fn paired(source: &str) -> Option<String> {
    let at = source.find("@lim(")?;
    let s = crate::generic::Scan::new(&source[at..])?;
    let close = s.close(1)?;
    let heads = s.arguments(1, close);
    let [big, far] = heads.as_slice() else { return None };
    if far != "∞" || !matches!(s.tok(close + 1), Some(crate::parser::Tok::Op(o)) if o == "sum") {
        return None;
    }
    let end = s.close(close + 2)?;
    let args = s.arguments(close + 2, end);
    let [n, lo, hi] = args.as_slice() else { return None };
    if lo.replace(' ', "") != format!("-{big}") || hi != big {
        return None;
    }
    let body = s.from(end + 1);
    // 中身は、行の終わりまでの 1 つの項
    if crate::views::set_of_sets::split(&body, |c| matches!(c, '+' | '-' | '=')).len() > 1 {
        return None;
    }
    let (zero, minus) = (renamed(&body, n, "0")?, renamed(&body, n, &format!("(-{n})"))?);
    // 有理式なら、1 つの分数に
    let letters: Vec<String> = crate::generic::Scan::new(&body)?.names().into_iter().filter(|v| v != n).collect();
    let pair = match letters.as_slice() {
        [z] => {
            let leaf = |v: &str| if v == z { Some(Frac::of(Poly::var(S))) } else { (v == n).then(|| Frac::of(Poly::var("#n"))) };
            let side = |t: &str| crate::textbook::chance::poly::read(&crate::parser::parse(t).ok()?, &leaf);
            side(&body).zip(side(&minus)).and_then(|(a, b)| a.add(&b)).map(|f| written(&f, z, n))
        }
        _ => None,
    };
    let pair = pair.unwrap_or_else(|| format!("(({body})+({minus}))"));
    Some(format!("{}(({zero})+@sum({n},1,∞) {pair})", &source[..at]))
}

/// 片側が $\int_0^\infty\frac{x^{a-1}}{1+x}dx$ の形の等式
fn beta_row(source: &str, params: &Params) -> Option<(bool, String)> {
    if !source.contains("@int(") || !source.contains('∞') || source.contains(['<', '>', '≤', '≥', '≠', '⇒']) || source.matches('=').count() != 1 {
        return None;
    }
    let super::Formula::Chain(c) = super::formula(source)? else { return None };
    let [l, r] = c.exprs.as_slice() else { return None };
    let names = super::free(l, params);
    let [z] = names.as_slice() else { return None };
    if super::free(r, params) != names {
        return None;
    }
    let (f, lo, hi, other) = match (beta_integral(l, z), beta_integral(r, z)) {
        (Some((f, lo, hi)), None) => (f, lo, hi, r),
        (None, Some((f, lo, hi))) => (f, lo, hi, l),
        _ => return None,
    };
    let (name, range) = (crate::expand::screen_name(z), format!("{lo} < {} < {hi}", crate::expand::screen_name(z)));
    Some(if f.times(&read(other, z)?, -1)?.is_one()? {
        (true, format!("{range} のとき成り立つ（真）（積分はベータ関数の値。ほかの {name} では発散します）"))
    } else {
        (false, format!("成り立たない（偽）。積分の収束する {range} でも、両辺をガンマ関数で書いた式が違います"))
    })
}

/// 答え（真か、確かめ方）。この形でなければ None
pub(super) fn row(source: &str, params: &Params, judge: &dyn Fn(&str) -> Option<String>) -> Option<(bool, String)> {
    let endless = source.contains('∞') && ["@sum(", "@prod("].iter().any(|w| source.contains(w));
    if let Some(found) = beta_row(source, params) {
        return Some(found);
    }
    if !(endless || source.contains("gamma")) || source.contains(['<', '>', '≤', '≥', '≠', '⇒', ',']) && !endless || source.matches('=').count() != 1 {
        return None;
    }
    // Γ の隣の γ は、オイラーの定数
    let euler = source.contains("{gamma}") && !params.contains_key("gamma") && !crate::expand::is_defined("gamma");
    let written = if euler { source.replace("{gamma}", " eulergamma ") } else { source.to_string() };
    let source = &paired(&written).unwrap_or(written);
    let super::Formula::Chain(c) = super::formula(source)? else { return None };
    let [l, r] = c.exprs.as_slice() else { return None };
    let (a, b) = (super::free(l, params), super::free(r, params));
    // 文字の無い $\frac{\Gamma'(1)}{\Gamma(1)}=-\gamma$
    if euler && a.is_empty() && b.is_empty() {
        let kind = judge(source)?;
        return if kind.starts_with("成り立つ（真）") { Some((true, format!("{kind}。γ はオイラーの定数"))) } else { kind.starts_with("成り立たない（偽）").then(|| (false, format!("{kind}。γ はオイラーの定数"))) };
    }
    let [z] = a.as_slice() else { return None };
    if b != a && (endless || !b.is_empty()) || !matches!(z.as_str(), "z" | "s" | "w" | "x" | "a" | "t") || !meromorphic(l, z) || !meromorphic(r, z) {
        return None;
    }
    let name = crate::expand::screen_name(z);
    let gamma = [l, r].iter().any(|e| has(e, &|x| matches!(x, Expr::Call(Func::Gamma, _))));
    let series = [l, r].iter().any(|e| has(e, &|x| matches!(x, Expr::Binder { op, .. } if op == "sum" || op == "lim")));
    if let (false, true, Some(p), Some(q)) = (series, gamma || endless, read(l, z), read(r, z)) {
        return Some(if p.times(&q, -1)?.is_one()? {
            (true, format!("成り立つ（真）。両辺の値があるどの複素数 {name} でも（ガンマ関数の倍数公式・相反公式・無限積で、両辺を同じ形に直しました）"))
        } else if endless {
            // 無限積の値は数で出さない
            (false, "成り立たない（偽）。両辺をガンマ関数で同じ形に直すと、違う式になります".to_string())
        } else {
            let at = [0.5, 1.0 / 3.0, 0.25, 1.5].into_iter().find_map(|v| {
                let put = |e: &Expr| e.substitute(&|n: &str| (n == z).then_some(Expr::Num(v)));
                let (p, q) = (crate::discrete::complex_letters::value(&put(l), params)?.0, crate::discrete::complex_letters::value(&put(r), params)?.0);
                ((p - q).norm() > 1e-6 * (1.0 + p.norm() + q.norm())).then(|| format!("反例: {name} = {}（左 {}、右 {}）", crate::critical::num_text((v * 1e4).round() / 1e4), crate::critical::num_text((p.re * 1e6).round() / 1e6), crate::critical::num_text((q.re * 1e6).round() / 1e6)))
            })?;
            (false, format!("成り立たない（偽）。{at}"))
        });
    }
    if !endless {
        return None;
    }
    let own = renamed(source, z, "s")?;
    let kind = judge(&format!("@forall(s∈(0,1/2)) {own}"))?;
    if kind.starts_with("成り立つ（真）") {
        return Some((true, format!("成り立つ（真）。両辺の値があるどの複素数 {name} でも（実数の区間 (0, 1/2) で示しました。両辺とも有理型なので、一致の定理から複素数でも等しい）")));
    }
    let why = kind.strip_prefix("成り立たない（偽）。反例: ")?;
    // 値の無い点の「反例」は使わない
    let why = why.split('（').next().unwrap_or(why).split(" ‖").next().unwrap_or("").trim().to_string();
    let v = why.strip_prefix("s = ")?;
    let number = crate::equation::eval_constant_with(v, params).ok()?.0;
    let put = |e: &Expr| e.substitute(&|n: &str| (n == z).then_some(Expr::Num(number)));
    let (p, q) = (crate::discrete::complex_letters::value(&put(l), params)?.0, crate::discrete::complex_letters::value(&put(r), params)?.0);
    ((p - q).norm() > 1e-2 * (1.0 + p.norm() + q.norm())).then(|| (false, format!("成り立たない（偽）。反例: {name} = {v}")))
}
