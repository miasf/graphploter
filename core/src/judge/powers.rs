//! 指数法則 $a^ma^n=a^{m+n}$・$(a^m)^n=a^{mn}$・$(ab)^n=a^nb^n$ の形の等式を、底ごとの指数を比べて。
//!
//! 両辺を「底の累乗の積」に直し、底ごとの指数が式として等しければ真。法則が使えるのは
//! - 指数が全部 0 以上の整数（底は 0 や負でもよい。$0^0=1$）。$n\in\mathbb N$ の $x^{n-1}$ も
//! - 底が正（指数は実数でよい）
//!
//! のときだけ。$e^{i\pi w}$・$(-1)^w$・$i^w$・$\cos\pi w$（w は整数の文字の 1 次式）は、向きの角 $\pi w$ にまとめ、
//! 角の差がいつも $2\pi$ の整数倍なら等しい。割り算と、整数でない指数は、底が正と分かるときに限る。等しくなければ、偽とは言わずに「この道では言えない」

use crate::diff::{add, mul, neg};
use crate::eval::Params;
use crate::exact::num::Rat;
use crate::functions::Func;
use crate::parser::{BinOp, Chain, Constant, Expr, Formula, Rel, SetE};

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Natural,
    Whole,
    Positive,
    Real,
}

struct Laws<'a> {
    letters: Vec<(String, Kind)>,
    params: &'a Params,
}

/// 向きの角（π を単位に）を指数に入れる、名前だけの底
const TURN: &str = "#turn";

/// ±1・±i
fn unit(e: &Expr) -> bool {
    match e {
        Expr::Num(n) => n.abs() == 1.0,
        Expr::Const(Constant::I) => true,
        Expr::Neg(a) => unit(a),
        _ => false,
    }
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
            // 1 以上の整数の、0 以上の整数乗は 1 以上の整数
            Expr::Bin(BinOp::Pow, a, k) => Some(1.0).filter(|_| self.natural(k) && self.least(a).is_some_and(|l| l >= 1.0)),
            _ => None,
        }
    }

    /// 整数の値の式か（負でもよい）
    fn whole(&self, e: &Expr) -> bool {
        match e {
            Expr::Num(n) => n.fract() == 0.0 && n.abs() < 1e9,
            Expr::Var(v) => matches!(self.kind(v), Some(Kind::Natural | Kind::Whole)),
            Expr::Neg(a) => self.whole(a),
            Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => self.whole(a) && self.whole(b),
            Expr::Bin(BinOp::Pow, a, k) => self.whole(a) && self.natural(k),
            _ => false,
        }
    }

    /// $u=i\pi w$（`turned`）・$u=\pi w$ の $w$。$w$ が整数の文字の 1 次式（係数は分数）のときだけ
    fn turns(&self, u: &Expr, turned: bool) -> Option<Expr> {
        let named = u.rewrite(&|x| match x {
            Expr::Const(Constant::I) => Some(Expr::Var("#i".into())),
            Expr::Const(Constant::Pi) => Some(Expr::Var("#p".into())),
            _ => None,
        });
        let mut w = crate::diff::diff(&named, "#p").ok()?;
        if turned {
            w = crate::diff::diff(&w, "#i").ok()?;
        }
        let unit = if turned { mul(Expr::Var("#p".into()), Expr::Var("#i".into())) } else { Expr::Var("#p".into()) };
        let names: Vec<String> = self.letters.iter().map(|l| l.0.clone()).chain(["#p".into(), "#i".into()]).collect();
        let plain = !w.uses_var("#p") && !w.uses_var("#i") && self.linear(&w).is_some();
        (plain && crate::discrete::letters::proved(&named, &mul(unit, w.clone()), &names, &[], self.params)).then_some(w)
    }

    /// 整数の文字の 1 次式の、係数と定数項
    fn linear(&self, w: &Expr) -> Option<Vec<Rat>> {
        let mut out = Vec::new();
        for (v, kind) in &self.letters {
            if !w.uses_var(v) {
                continue;
            }
            if !matches!(kind, Kind::Natural | Kind::Whole) {
                return None;
            }
            out.push(super::rational(&crate::diff::diff(w, v).ok()?)?);
        }
        let zero = w.substitute(&|v| self.kind(v).map(|_| Expr::Num(0.0)));
        out.push(super::rational(&zero)?);
        Some(out)
    }

    fn positive(&self, e: &Expr) -> bool {
        match e {
            Expr::Num(n) => *n > 0.0,
            Expr::Const(Constant::E | Constant::Pi) => true,
            Expr::Var(v) => match self.kind(v) {
                Some(k) => matches!(k, Kind::Natural | Kind::Positive),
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
            Expr::Bin(BinOp::Pow, a, k) => self.positive(a) && self.real(k) || self.real(a) && self.natural(k),
            Expr::Call(Func::Exp, a) => self.real(&a[0]),
            _ => false,
        }
    }

    /// $e^k$ を、底と指数の積に。法則が使えなければ None
    fn open(&self, e: &Expr, k: &Expr, out: &mut Factors) -> Option<()> {
        let whole = self.natural(k);
        let turn = |w: Expr, out: &mut Factors| {
            out.push((Expr::Var(TURN.into()), w));
            Some(())
        };
        match e {
            // 1・−1・i の整数乗は、指数が負でもよい
            Expr::Bin(BinOp::Pow, a, p) if unit(a) && self.whole(p) && self.whole(k) => return self.open(a, &mul((**p).clone(), k.clone()), out),
            Expr::Num(n) if *n == -1.0 && self.whole(k) => return turn(k.clone(), out),
            Expr::Neg(a) if self.whole(k) => {
                self.open(a, k, out)?;
                return turn(k.clone(), out);
            }
            Expr::Const(Constant::I) if self.whole(k) => return turn(crate::diff::div(k.clone(), Expr::Num(2.0)), out),
            Expr::Call(Func::Exp, u) if self.whole(k) => {
                if let Some(w) = self.turns(&u[0], true) {
                    return turn(mul(w, k.clone()), out);
                }
            }
            Expr::Call(Func::Cos, u) if self.whole(k) => {
                if let Some(w) = self.turns(&u[0], false).filter(|w| self.linear(w).is_some_and(|c| c.iter().all(Rat::is_int))) {
                    return turn(mul(w, k.clone()), out);
                }
            }
            _ => {}
        }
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
            Expr::Num(_) => None,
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
        // 底ごとの、左辺の指数・右辺の指数
        let mut sums: Vec<(Expr, [Expr; 2])> = Vec::new();
        for (side, (base, k)) in p.into_iter().map(|f| (0, f)).chain(q.into_iter().map(|f| (1, f))) {
            let at = sums.iter().position(|s| s.0 == base).unwrap_or_else(|| {
                sums.push((base, [Expr::Num(0.0), Expr::Num(0.0)]));
                sums.len() - 1
            });
            sums[at].1[side] = add(sums[at].1[side].clone(), k);
        }
        let names: Vec<String> = self.letters.iter().map(|l| l.0.clone()).collect();
        // 角の差は、係数がどれも偶数なら、いつも 2π の整数倍
        let even = |k: &Expr| self.linear(k).is_some_and(|c| c.iter().all(|c| (c.clone() / Rat::from(2i64)).is_int()));
        Some(sums.iter().all(|(b, [l, r])| match b {
            Expr::Var(v) if v == TURN => even(&add(l.clone(), neg(r.clone()))),
            // 指数の中の累乗 $2\cdot2^{n-1}=2^n$ も、同じ法則で
            _ => crate::discrete::letters::proved(&add(l.clone(), neg(r.clone())), &Expr::Num(0.0), &names, &[], self.params) || raised(l, &self.letters) && self.same(l, r) == Some(true),
        }))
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
        let k = match x {
            Expr::Bin(BinOp::Pow, _, k) => Some(&**k),
            Expr::Call(Func::Exp, u) => u.first(),
            _ => None,
        };
        if let Some(k) = k {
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
                None | Some(SetE::Numbers('ℤ')) => Kind::Whole,
                Some(SetE::Numbers('ℝ' | 'ℚ')) => Kind::Real,
                Some(SetE::Numbers('ℕ')) => Kind::Natural,
                Some(SetE::Inter(a, b)) => match (&**a, &**b) {
                    (SetE::Numbers('ℤ' | 'ℕ'), SetE::Interval { lo, .. }) | (SetE::Interval { lo, .. }, SetE::Numbers('ℤ' | 'ℕ')) if above(lo, false) && lo.infinity_sign().is_none() => Kind::Natural,
                    (SetE::Numbers('ℤ' | 'ℕ'), SetE::Interval { .. }) | (SetE::Interval { .. }, SetE::Numbers('ℤ' | 'ℕ')) => Kind::Whole,
                    _ => return None,
                },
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
        let sides: Vec<Expr> = exprs.iter().map(|e| super::monotone::exponentials(&derived(&super::induction::opened(e)))).collect();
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
            "@forall(n∈ℕ) (2^(2^(n-1)))^(2)=2^(2^(n))",
            "@forall(n∈ℤ∩[1,∞)) (2^(2^(n-1)))^(2)=2^(2^(n))",
            "@forall(n∈ℕ) 4^(3^(n))=2^(2*3^(n))",
            "@forall(x) @forall(n∈ℕ) (x^(2^(n)))^(2)=x^(2^(n+1))",
        ] {
            assert!(told(s), "{s}");
        }
        for s in [
            "@forall(m∈ℕ) @forall(n∈ℕ) @forall(a) a^(m)*a^(n)=a^(m n)",
            "@forall(n∈ℕ) 2^(n)*3^(n)=5^(n)",
            "@forall(n∈ℕ) (2^(2^(n)))^(2)=2^(2^(n)+1)",
            "@forall(n∈ℕ) (2^(2^(n)))^(2)=2^(4^(n))",
            // 0^0・底が負の半分の指数
            "@forall(x) @forall(n∈ℤ) (x^(2^(n)))^(2)=x^(2^(n+1))",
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
