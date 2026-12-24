//! 番号の式が、ある番号から先でずっと増える（減る）ことの証明: 増える部分と減る部分が混ざった $(1+\frac1n)^n$・$\sqrt[n]n$・$\frac{n!}{n^n}$・
//! $\frac{\ln n}n$ など（文書 33 の残りの組 2）。1 つの向きの部品からできた式は [`crate::logic::endless`] の `trend` が先に読む。
//!
//! 式（正の積なら、その対数）を $\sum_iA_i(x)\ln B_i(x)+C(x)$（$A_i$・$B_i$・$C$ は有理数の係数の分数式）に直し、傾き（階乗があれば
//! 隣の番号との差）の符号を、**数を試さずに**決める:
//!
//! 1. 対数が無ければ、分子と分母の多項式の符号
//! 2. 対数があれば、$A_1$ で割って微分すると対数が 1 つ減る。その符号（向き）と、$x\to\infty$ の厳密な極限から決まる:
//!    増えていって極限が 0 以下なら、いつも負。極限が正なら、正になる初めの整数を探す

use crate::belongs;
use crate::diff::{add, div, mul, sub};
use crate::eval::Params;
use crate::exact::num::{self, Int, Rat};
use crate::exact::poly::{gcd, rational_roots, Poly};
use crate::exact::Budget;
use crate::functions::Func;
use crate::logic::endless::{fraction, ratio, settled};
use crate::parser::{BinOp, Constant, Expr};

/// 符号の決まる番号を探す限り
const FAR: i64 = 60;
/// 多項式の次数の限り
const DEGREE: i64 = 40;

/// 分数式
#[derive(Clone, Debug)]
struct Q(Poly, Poly);

fn whole(k: i64) -> Rat {
    Rat::from(Int::from(k))
}

impl Q {
    fn constant(c: Rat) -> Q {
        Q(Poly::constant(c), Poly::constant(Rat::ONE))
    }

    fn zero() -> Q {
        Q::constant(Rat::ZERO)
    }

    fn reduced(p: Poly, q: Poly) -> Option<Q> {
        if p.is_zero() {
            return Some(Q::zero());
        }
        let g = gcd(&p, &q);
        let (p, q) = (p.divrem(&g).0, q.divrem(&g).0);
        (p.deg() <= DEGREE && q.deg() <= DEGREE).then_some(Q(p, q))
    }

    fn add(&self, o: &Q) -> Option<Q> {
        Q::reduced(self.0.mul(&o.1).add(&o.0.mul(&self.1)), self.1.mul(&o.1))
    }

    fn mul(&self, o: &Q) -> Option<Q> {
        Q::reduced(self.0.mul(&o.0), self.1.mul(&o.1))
    }

    fn over(&self, o: &Q) -> Option<Q> {
        if o.0.is_zero() { None } else { self.mul(&Q(o.1.clone(), o.0.clone())) }
    }

    fn slope(&self) -> Option<Q> {
        Q::reduced(self.0.deriv().mul(&self.1).sub(&self.0.mul(&self.1.deriv())), self.1.mul(&self.1))
    }

    /// x を a だけ進めた式
    fn shifted(&self, a: i64) -> Q {
        let go = |p: &Poly| {
            let step = Poly::new(vec![whole(a), Rat::ONE]);
            p.0.iter().rev().fold(Poly::zero(), |s, c| s.mul(&step).add(&Poly::constant(c.clone())))
        };
        Q(go(&self.0), go(&self.1))
    }

    fn is_zero(&self) -> bool {
        self.0.is_zero()
    }

    fn sign(&self, from: i64) -> Option<(i64, i32)> {
        if self.is_zero() {
            return Some((from, 0));
        }
        let (a, s) = settled(&self.0, from, false)?;
        let (b, t) = settled(&self.1, a, false)?;
        Some((b, s * t))
    }

    fn expr(&self, x: &str) -> Option<Expr> {
        let poly = |p: &Poly| {
            p.0.iter().rev().try_fold(Expr::Num(0.0), |s, c| Some(add(mul(s, Expr::Var(x.into())), fraction(c)?)))
        };
        Some(div(poly(&self.0)?, poly(&self.1)?))
    }
}

/// $\sum A\ln B+C$ と、階乗の対数 $c\ln\Gamma(kx+a)$
#[derive(Clone, Debug)]
struct Logs {
    /// 係数と、中身（正と分かった、1 次式・多項式・素数）
    logs: Vec<(Q, Poly)>,
    gammas: Vec<(Rat, i64, i64)>,
    rest: Q,
}

impl Logs {
    fn of(rest: Q) -> Logs {
        Logs { logs: Vec::new(), gammas: Vec::new(), rest }
    }

    fn push(&mut self, c: Q, b: Poly) -> Option<()> {
        match self.logs.iter_mut().find(|l| l.1 == b) {
            Some(l) => l.0 = l.0.add(&c)?,
            None => self.logs.push((c, b)),
        }
        self.logs.retain(|l| !l.0.is_zero());
        Some(())
    }

    /// $c\ln p$（p は x ≧ from で正と分かった多項式）を、1 次式と素数に分けて足す
    fn log(&mut self, c: &Q, p: &Poly, from: i64) -> Option<()> {
        let mut left = p.clone();
        for r in rational_roots(p, &Budget::new(100_000)).ok()? {
            let one = Poly::new(vec![-r.clone(), Rat::ONE]);
            // 1 次式が正の所だけ
            if num::sign(&(whole(from) - &r)) <= 0 {
                break;
            }
            loop {
                let (q, rem) = left.divrem(&one);
                if !rem.is_zero() {
                    break;
                }
                left = q;
                self.push(c.clone(), one.clone())?;
            }
        }
        let lead = left.lc();
        if left.deg() > 0 {
            self.push(c.clone(), left.scale(&(Rat::ONE / lead.clone())))?;
        }
        if num::sign(&lead) <= 0 {
            return None;
        }
        for (n, up) in [(lead.numerator().clone(), true), (Int::from(lead.denominator().clone()), false)] {
            let mut n = i64::try_from(n).ok()?;
            let signed = if up { c.clone() } else { c.mul(&Q::constant(-Rat::ONE))? };
            let mut d = 2;
            while n > 1 {
                if d * d > n {
                    d = n;
                }
                if n % d == 0 {
                    self.push(signed.clone(), Poly::constant(whole(d)))?;
                    n /= d;
                } else {
                    d += 1;
                }
                if d > 100_000 && n > 1 && d * d <= n {
                    return None;
                }
            }
        }
        Some(())
    }

    fn plus(mut self, o: Logs, minus: bool) -> Option<Logs> {
        let o = if minus { o.times(&Q::constant(-Rat::ONE))? } else { o };
        for (c, b) in o.logs {
            self.push(c, b)?;
        }
        self.gammas.extend(o.gammas);
        self.rest = self.rest.add(&o.rest)?;
        Some(self)
    }

    fn times(self, c: &Q) -> Option<Logs> {
        let mut out = Logs::of(self.rest.mul(c)?);
        for (a, b) in self.logs {
            out.push(a.mul(c)?, b)?;
        }
        if !self.gammas.is_empty() {
            let k = c.0.lc() / c.1.lc();
            if c.0.deg() > 0 || c.1.deg() > 0 {
                return None;
            }
            out.gammas = self.gammas.into_iter().map(|(g, a, b)| (g * &k, a, b)).collect();
        }
        Some(out)
    }

    /// 傾き（階乗があれば、隣の番号との差）
    fn slope(&self, from: i64) -> Option<Logs> {
        if self.gammas.is_empty() {
            let mut out = Logs::of(self.rest.slope()?);
            for (a, b) in &self.logs {
                out.push(a.slope()?, b.clone())?;
                out.rest = out.rest.add(&a.mul(&Q::reduced(b.deriv(), b.clone())?)?)?;
            }
            return Some(out);
        }
        let minus = Q::constant(-Rat::ONE);
        let mut out = Logs::of(self.rest.shifted(1).add(&self.rest.mul(&minus)?)?);
        for (a, b) in &self.logs {
            let next = Q(b.clone(), Poly::constant(Rat::ONE)).shifted(1).0;
            if b.deg() > 0 {
                out.log(&a.shifted(1), &next, from)?;
            } else {
                out.push(a.shifted(1), b.clone())?;
            }
            out.push(a.mul(&minus)?, b.clone())?;
        }
        // Γ(k(x+1)+a) / Γ(kx+a) = (kx+a)(kx+a+1)⋯(kx+a+k−1)
        for (c, k, a) in &self.gammas {
            for j in 0..*k {
                out.log(&Q::constant(c.clone()), &Poly::new(vec![whole(a + j), whole(*k)]), from)?;
            }
        }
        Some(out)
    }

    fn expr(&self, x: &str) -> Option<Expr> {
        self.logs.iter().try_fold(self.rest.expr(x)?, |s, (a, b)| {
            let b = Q(b.clone(), Poly::constant(Rat::ONE)).expr(x)?;
            Some(add(s, mul(a.expr(x)?, Expr::Call(Func::Ln, vec![b]))))
        })
    }

    /// 返す番号から先（実数で）の符号
    fn sign(&self, from: i64, params: &Params) -> Option<(i64, i32)> {
        const X: &str = "#x";
        let Some((first, _)) = self.logs.first() else { return self.rest.sign(from) };
        let (from, lead) = first.sign(from)?;
        // A₁ で割って微分すると、初めの対数が消える
        let mut g = Logs::of(self.rest.over(first)?);
        for (a, b) in &self.logs {
            g.push(a.over(first)?, b.clone())?;
        }
        let (from, way) = g.slope(from)?.sign(from, params)?;
        let e = g.expr(X)?;
        let at = |k: i64| belongs::order(&e.substitute(&|v: &str| (v == X).then(|| Expr::Num(k as f64))), &Expr::Num(0.0), params);
        if way == 0 {
            return at(from).map(|s| (from, s * lead));
        }
        let end = match crate::views::measure::limit_at_infinity(&e, X, params)? {
            Err(s) => s,
            Ok(l) => belongs::order(&l, &Expr::Num(0.0), params)?,
        };
        // 増えていって 0 以下に近づくなら、いつも負（減っていくときは、その逆）
        if end * way <= 0 {
            return Some((from, -way * lead));
        }
        let k = (from..from + FAR).map(|k| at(k).map(|s| (k, s))).find(|r| r.is_none_or(|(_, s)| s * way >= 0))??;
        Some((if k.1 == 0 { k.0 + 1 } else { k.0 }, way * lead))
    }
}

/// 読む道具
struct Reader<'a> {
    n: &'a str,
    /// これから先の番号で考える
    from: i64,
    params: &'a Params,
}

impl Reader<'_> {
    fn quotient(&self, e: &Expr) -> Option<Q> {
        let (p, q) = ratio(e, self.n, self.params)?;
        Q::reduced(p, q)
    }

    /// 式そのもの
    fn value(&mut self, e: &Expr) -> Option<Logs> {
        if let Some(q) = self.quotient(e) {
            return Some(Logs::of(q));
        }
        match e {
            Expr::Neg(a) => self.value(a)?.times(&Q::constant(-Rat::ONE)),
            Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
                let (a, b) = (self.value(a)?, self.value(b)?);
                a.plus(b, *op == BinOp::Sub)
            }
            Expr::Bin(BinOp::Mul, a, b) => {
                let (q, l) = match self.quotient(a) {
                    Some(q) => (q, b),
                    None => (self.quotient(b)?, a),
                };
                self.value(l)?.times(&q)
            }
            Expr::Bin(BinOp::Div, a, b) => {
                let q = Q::constant(Rat::ONE).over(&self.quotient(b)?)?;
                self.value(a)?.times(&q)
            }
            Expr::Call(Func::Ln, a) if a.len() == 1 => self.log(&a[0]),
            _ => None,
        }
    }

    /// 正と分かる式の対数
    fn log(&mut self, e: &Expr) -> Option<Logs> {
        if matches!(e, Expr::Const(Constant::E)) {
            return Some(Logs::of(Q::constant(Rat::ONE)));
        }
        if let Some(Q(p, q)) = self.quotient(e) {
            let (a, s) = settled(&p, self.from, false)?;
            let (b, t) = settled(&q, a, false)?;
            if s != t {
                return None;
            }
            self.from = b;
            let (one, sign) = (Q::constant(Rat::ONE), whole(i64::from(s)));
            let mut out = Logs::of(Q::zero());
            out.log(&one, &p.scale(&sign), b)?;
            out.log(&Q::constant(-Rat::ONE), &q.scale(&sign), b)?;
            return Some(out);
        }
        match e {
            Expr::Bin(op @ (BinOp::Mul | BinOp::Div), a, b) => {
                let (a, b) = (self.log(a)?, self.log(b)?);
                a.plus(b, *op == BinOp::Div)
            }
            Expr::Bin(BinOp::Pow, a, k) => {
                let k = self.quotient(k)?;
                self.log(a)?.times(&k)
            }
            Expr::Call(Func::Exp, a) if a.len() == 1 => Some(Logs::of(self.quotient(&a[0])?)),
            Expr::Call(Func::Sqrt, a) if a.len() == 1 => self.log(&a[0])?.times(&Q::constant(Rat::ONE / whole(2))),
            Expr::Call(Func::Surd, a) if a.len() == 2 => {
                let k = Q::constant(Rat::ONE).over(&self.quotient(&a[1])?)?;
                self.log(&a[0])?.times(&k)
            }
            Expr::Call(Func::Gamma, a) if a.len() == 1 => {
                let Q(p, q) = self.quotient(&a[0])?;
                let small = |c: &Rat| num::as_int(c).and_then(|c| i64::try_from(c).ok());
                if q.deg() > 0 || p.deg() != 1 {
                    return None;
                }
                let (b, k) = (small(&(p.0[0].clone() / q.lc()))?, small(&(p.lc() / q.lc()))?);
                if !(1..=8).contains(&k) || k * self.from + b < 1 {
                    return None;
                }
                let mut out = Logs::of(Q::zero());
                out.gammas.push((Rat::ONE, k, b));
                Some(out)
            }
            _ => None,
        }
    }
}

/// 番号の式の動き
pub(crate) struct Course {
    /// この番号から先で
    pub from: i64,
    /// 増えるだけ（1）・減るだけ（−1）・変わらない（0）
    pub way: i32,
    /// 近づく先（±∞ なら符号）
    pub goal: Result<Expr, i32>,
}

/// `from` 以上の番号の式の動き。証明できなければ None
pub(crate) fn course(e: &Expr, n: &str, from: i64, params: &Params) -> Option<Course> {
    let mut r = Reader { n, from, params };
    let (form, power) = match r.value(e) {
        Some(f) if !f.logs.is_empty() => (f, false),
        _ => (r.log(e)?, true),
    };
    let slope = form.slope(r.from)?;
    let (from, way) = slope.sign(r.from, params)?;
    let goal = crate::views::measure::limit_at_infinity(e, n, params).or_else(|| {
        // 隣との比の極限が 1 より小さければ 0 に、大きければ ∞ に
        let step = Some(&slope).filter(|_| power && !form.gammas.is_empty())?.expr(n)?;
        match crate::views::measure::limit_at_infinity(&step, n, params)? {
            Err(s) => Some(s),
            Ok(l) => belongs::order(&l, &Expr::Num(0.0), params),
        }
        .and_then(|s| match s {
            -1 => Some(Ok(Expr::Num(0.0))),
            1 => Some(Err(1)),
            _ => None,
        })
    })?;
    Some(Course { from, way, goal })
}

/// 差 a − b の符号（正確に決まるときだけ）
pub(super) fn compare(a: &Expr, b: &Expr, params: &Params) -> Option<i32> {
    belongs::order(a, b, params).or_else(|| belongs::order(&sub(a.clone(), b.clone()), &Expr::Num(0.0), params))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn way(src: &str) -> Option<(i64, i32, String)> {
        let params = Params::new();
        let e = crate::expand::without_param("n", || crate::expand::expand(&crate::parser::parse(src).unwrap(), &params)).unwrap();
        course(&e, "n", 1, &params).map(|c| {
            (c.from, c.way, match c.goal {
                Err(s) => if s > 0 { "∞".into() } else { "-∞".into() },
                Ok(e) => format!("{:.4}", crate::views::setmath::number(&e).unwrap().v),
            })
        })
    }

    /// 向きは、手で確かめたもの。始まりの番号は、証明できた所（本当の始まりより後ろでもよい）
    #[test]
    fn mixed_terms_have_a_proved_direction() {
        for (src, last, dir, goal) in [
            ("(1+1/n)^n", 1, 1, "2.7183"),
            // (1 + 1/n)^{n+1} は e へ減る。(1 + 1/n)^{n+1/2} も減る。(1 + 1/n)^{n+2/5} は 1 → 2 で減ってから増える
            ("(1+1/n)^(n+1)", 1, -1, "2.7183"),
            ("(1+1/n)^(n+1/2)", 1, -1, "2.7183"),
            ("(1+1/n)^(n+2/5)", 8, 1, "2.7183"),
            ("(1-1/(n+1))^n", 1, -1, "0.3679"),
            ("(1+2/n)^n", 1, 1, "7.3891"),
            ("n^(1/n)", 3, -1, "1.0000"),
            ("n/2^n", 2, -1, "0.0000"),
            ("n^2/3^n", 2, -1, "0.0000"),
            ("ln(n)/n", 3, -1, "0.0000"),
            ("ln(n)-n", 1, -1, "-∞"),
            ("ln(n+1)-ln(n)", 1, -1, "0.0000"),
            ("n!/n^n", 1, -1, "0.0000"),
            ("2^n/n!", 1, -1, "0.0000"),
            ("n!/2^n", 1, 1, "∞"),
            ("n*ln(1+1/n)", 1, 1, "1.0000"),
        ] {
            let (from, d, g) = way(src).unwrap_or_else(|| panic!("{src}"));
            assert!(d == dir && g == goal && from <= last + 3, "{src}: {from} {d} {g}");
        }
        // 読めない式は、答えない
        for src in ["sin(n)", "(1+sin(n)/n)^n", "n^pi/2^n"] {
            assert!(way(src).is_none(), "{src}");
        }
    }
}
