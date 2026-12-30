//! 指数法則 $a^ma^n=a^{m+n}$・$(a^m)^n=a^{mn}$・$(ab)^n=a^nb^n$ の形の等式を、底ごとの指数を比べて。
//!
//! 両辺を「底の累乗の積」に直し、底ごとの指数が式として等しければ真。法則が使えるのは
//! - 指数が全部 0 以上の整数（底は 0 や負でもよい。$0^0=1$）。$n\in\mathbb N$ の $x^{n-1}$ も
//! - 底が正（指数は実数でよい）
//!
//! のときだけ。割り算と、整数でない指数は、底が正と分かるときに限る。等しくなければ、偽とは言わずに「この道では言えない」

use crate::diff::{add, mul, neg};
use crate::eval::Params;
use crate::exact::num::Rat;
use crate::functions::Func;
use crate::parser::{BinOp, Chain, Constant, Expr, Formula, Rel, SetE};

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Natural,
    Positive,
    Real,
}

struct Laws<'a> {
    letters: Vec<(String, Kind)>,
    params: &'a Params,
}

/// 底と指数
type Factors = Vec<(Expr, Expr)>;

impl Laws<'_> {
    fn kind(&self, v: &str) -> Option<Kind> {
        self.letters.iter().find(|l| l.0 == v).map(|l| l.1)
    }

    /// 0 以上の整数か
    fn natural(&self, e: &Expr) -> bool {
        self.least(e).is_some_and(|k| k >= 0.0)
    }

    /// 整数の値の式の、下からの評価
    fn least(&self, e: &Expr) -> Option<f64> {
        match e {
            Expr::Num(n) => (n.fract() == 0.0 && n.abs() < 1e9).then_some(*n),
            Expr::Var(v) => (self.kind(v) == Some(Kind::Natural)).then_some(1.0),
            Expr::Bin(BinOp::Add, a, b) => Some(self.least(a)? + self.least(b)?),
            Expr::Bin(BinOp::Sub, a, b) => match &**b {
                Expr::Num(k) if k.fract() == 0.0 && k.abs() < 1e9 => Some(self.least(a)? - k),
                _ => None,
            },
            Expr::Bin(BinOp::Mul, a, b) => Some(self.least(a)? * self.least(b)?).filter(|_| self.natural(a) && self.natural(b)),
            _ => None,
        }
    }

    fn positive(&self, e: &Expr) -> bool {
        match e {
            Expr::Num(n) => *n > 0.0,
            Expr::Const(Constant::E | Constant::Pi) => true,
            Expr::Var(v) => match self.kind(v) {
                Some(k) => k != Kind::Real,
                None => self.params.get(v).is_some_and(|c| c.im == 0.0 && c.re > 0.0),
            },
            Expr::Bin(BinOp::Add | BinOp::Mul | BinOp::Div, a, b) => self.positive(a) && self.positive(b),
            Expr::Bin(BinOp::Pow, a, k) => self.positive(a) && self.real(k),
            Expr::Call(Func::Exp, a) => self.real(&a[0]),
            Expr::Call(Func::Sqrt, a) => self.positive(&a[0]),
            _ => false,
        }
    }

    /// どこでも値のある実数の式
    fn real(&self, e: &Expr) -> bool {
        match e {
            Expr::Num(_) | Expr::Const(Constant::E | Constant::Pi) => true,
            Expr::Var(v) => self.kind(v).is_some() || self.params.get(v).is_some_and(|c| c.im == 0.0),
            Expr::Neg(a) => self.real(a),
            Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => self.real(a) && self.real(b),
            Expr::Bin(BinOp::Div, a, b) => self.real(a) && self.positive(b),
            _ => false,
        }
    }

    /// $e^k$ を、底と指数の積に。法則が使えなければ None
    fn open(&self, e: &Expr, k: &Expr, out: &mut Factors) -> Option<()> {
        let whole = self.natural(k);
        match e {
            Expr::Bin(BinOp::Mul, a, b) if whole || self.positive(a) && self.positive(b) => {
                self.open(a, k, out)?;
                self.open(b, k, out)
            }
            Expr::Bin(BinOp::Div, a, b) if self.positive(b) && (whole || self.positive(a)) => {
                self.open(a, k, out)?;
                self.open(b, &neg(k.clone()), out)
            }
            Expr::Bin(BinOp::Pow, a, p) if whole && self.natural(p) || self.positive(a) && self.real(p) => self.open(a, &mul((**p).clone(), k.clone()), out),
            Expr::Call(Func::Exp, u) if self.real(&u[0]) => {
                out.push((Expr::Const(Constant::E), mul(u[0].clone(), k.clone())));
                Some(())
            }
            Expr::Call(Func::Sqrt, u) if self.positive(&u[0]) => self.open(&u[0], &crate::diff::div(k.clone(), Expr::Num(2.0)), out),
            Expr::Num(n) if *n > 0.0 => {
                let q = super::rational(e)?;
                for (part, up) in [(q.numerator().to_string(), true), (q.denominator().to_string(), false)] {
                    let mut rest: u64 = part.parse().ok()?;
                    let mut d = 2;
                    while rest > 1 {
                        if d * d > rest {
                            d = rest;
                        }
                        if d > 1 << 20 && d != rest {
                            return None;
                        }
                        while rest % d == 0 {
                            rest /= d;
                            out.push((Expr::Num(d as f64), if up { k.clone() } else { neg(k.clone()) }));
                        }
                        d += 1;
                    }
                }
                Some(())
            }
            Expr::Num(_) | Expr::Neg(_) => None,
            e if (whole && self.real(e)) || self.positive(e) => {
                out.push((e.clone(), k.clone()));
                Some(())
            }
            _ => None,
        }
    }

    fn same(&self, a: &Expr, b: &Expr) -> Option<bool> {
        let (mut p, mut q) = (Vec::new(), Vec::new());
        self.open(a, &Expr::Num(1.0), &mut p)?;
        self.open(b, &Expr::Num(1.0), &mut q)?;
        let mut sums: Vec<(Expr, Expr)> = Vec::new();
        for (base, k) in p.into_iter().chain(q.into_iter().map(|(b, k)| (b, neg(k)))) {
            match sums.iter_mut().find(|s| s.0 == base) {
                Some(s) => s.1 = add(s.1.clone(), k),
                None => sums.push((base, k)),
            }
        }
        let names: Vec<String> = self.letters.iter().map(|l| l.0.clone()).collect();
        Some(sums.iter().all(|(_, k)| crate::discrete::letters::proved(k, &Expr::Num(0.0), &names, &[], self.params)))
    }
}

/// 1 階の導関数 $(x^n)'$ を $n\,x^{n-1}$ に開く
fn derived(e: &Expr) -> Expr {
    e.rewrite(&|x| match x {
        Expr::Binder { op, var, args, body } if op == "diff" && args.is_empty() => crate::diff::diff(&derived(body), var).ok(),
        _ => None,
    })
}

/// 累乗を含む式か（指数に文字があるもの）
fn raised(e: &Expr, names: &[(String, Kind)]) -> bool {
    let found = std::cell::Cell::new(false);
    let _ = e.rewrite(&|x| {
        if let Expr::Bin(BinOp::Pow, _, k) = x {
            found.set(found.get() || names.iter().any(|n| k.uses_var(&n.0)));
        }
        None
    });
    found.get()
}

pub(super) fn shown(f: &Formula, params: &Params) -> bool {
    let go = || -> Option<bool> {
        let (mut letters, mut at) = (Vec::new(), f);
        while let Formula::Quant { exists: false, var, range, body } = at {
            let above = |lo: &Expr, open: bool| super::rational(lo).is_some_and(|l| l > Rat::ZERO || l == Rat::ZERO && open);
            let kind = match range.as_deref() {
                None | Some(SetE::Numbers('ℝ' | 'ℚ' | 'ℤ')) => Kind::Real,
                Some(SetE::Numbers('ℕ')) => Kind::Natural,
                Some(SetE::Interval { lo, lo_open, .. }) if lo.infinity_sign().is_none() && above(lo, *lo_open) => Kind::Positive,
                Some(SetE::Interval { .. }) => Kind::Real,
                _ => return None,
            };
            if letters.iter().any(|(v, _): &(String, Kind)| v == var) {
                return None;
            }
            letters.push((var.clone(), kind));
            at = body;
        }
        let Formula::Chain(Chain { exprs, rels, .. }) = at else { return None };
        if letters.is_empty() || rels.iter().any(|r| *r != Rel::Eq) || !exprs.iter().any(|e| raised(e, &letters)) {
            return None;
        }
        let laws = Laws { letters, params };
        let sides: Vec<Expr> = exprs.iter().map(|e| derived(&super::induction::opened(e))).collect();
        Some(sides.windows(2).all(|w| laws.same(&w[0], &w[1]) == Some(true)))
    };
    go() == Some(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn laws_of_exponents() {
        let told = |s: &str| shown(&crate::parser::parse_formula(s, &[]).unwrap(), &Params::default());
        for s in [
            "@forall(m∈ℕ) @forall(n∈ℕ) @forall(a) a^(m)*a^(n)=a^(m+n)",
            "@forall(m∈ℕ) @forall(n∈ℕ) @forall(a) (a^(m))^(n)=a^(m n)",
            "@forall(n∈ℕ) @forall(a) @forall(b) (a b)^(n)=a^(n)*b^(n)",
            "@forall(n∈ℕ) 2^(n)*3^(n)=6^(n)",
            "@forall(a∈(0,∞)) @forall(x) @forall(y) (a^(x))^(y)=a^(x y)",
            "@forall(a∈(0,∞)) @forall(x) @forall(y) (a^(x))/(a^(y))=a^(x-y)",
            "@forall(n∈ℕ) @forall(x) (e^(x))^(n)=e^(n x)",
            "@forall(a∈(0,∞)) @forall(n∈ℕ) sqrt(a)^(n)=a^(n/2)",
            "@forall(x) @forall(n∈ℕ) x^(n)=x*x^(n-1)",
            "@forall(x) @forall(n∈ℕ) @diff(x) x^(n)=n*x^(n-1)",
        ] {
            assert!(told(s), "{s}");
        }
        for s in [
            "@forall(m∈ℕ) @forall(n∈ℕ) @forall(a) a^(m)*a^(n)=a^(m n)",
            "@forall(n∈ℕ) 2^(n)*3^(n)=5^(n)",
            "@forall(x) @forall(n∈ℕ) @diff(x) x^(n)=n*x^(n)",
            "@forall(x) @forall(n∈ℕ) x^(n)=x^(2)*x^(n-2)",
            "@forall(x) @forall(n∈ℕ) @forall(m∈ℕ) x^(n)=x^(m)*x^(n-m)",
            // 底が負なら (a²)^{1/2} = |a|、指数が負なら a = 0 で値が無い
            "@forall(a) @forall(x) @forall(y) (a^(x))^(y)=a^(x y)",
            "@forall(m∈ℤ) @forall(n∈ℤ) @forall(a) a^(m)*a^(n)=a^(m+n)",
            "@forall(n∈ℕ) @forall(a) @forall(b) (a/b)^(n)=(a^(n))/(b^(n))",
        ] {
            assert!(!told(s), "{s}");
        }
    }
}
