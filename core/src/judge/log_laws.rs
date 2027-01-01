//! 対数の公式 $\log_a(uv)=\log_au+\log_av$・$\log_au^k=k\log_au$・$a^{\log_ab}=b$・$a^{\log_bc}=c^{\log_ba}$ の形の等式。
//!
//! 条件の下で正の底と真数だけなら、どの対数も、文字ごとの対数 $\ln a,\ln b,\dots$ の四則の式に開ける。
//! 両辺（累乗の形なら、両辺の対数）が、$\ln a$ などを文字と見た式として同じなら真。割る対数は 0 でないと言えるもの
//! （1 を含まない範囲の底・1 でない正の数）だけ。同じでなければ、偽とは言わずに「この道では言えない」

use crate::eval::Params;
use crate::exact::num::Rat;
use crate::functions::Func;
use crate::parser::{BinOp, Chain, Constant, Expr, Formula, Rel, SetE};
use crate::textbook::chance::poly::{Frac, Poly};

struct Letter {
    name: String,
    /// いつも正
    positive: bool,
    /// いつも正で、1 にならない
    apart: bool,
}

struct Page(Vec<Letter>);

fn number(r: Rat) -> Frac {
    Frac::of(Poly::num(r))
}

impl Page {
    fn letter(&self, e: &Expr) -> Option<&Letter> {
        if let Expr::Var(v) = e { self.0.iter().find(|l| l.name == *v) } else { None }
    }

    fn positive(&self, e: &Expr) -> bool {
        match e {
            Expr::Num(n) => *n > 0.0,
            Expr::Const(Constant::E | Constant::Pi) => true,
            Expr::Var(_) => self.letter(e).is_some_and(|l| l.positive),
            Expr::Bin(BinOp::Add | BinOp::Mul | BinOp::Div, a, b) => self.positive(a) && self.positive(b),
            Expr::Bin(BinOp::Pow, a, k) => self.positive(a) && self.value(k).is_some(),
            Expr::Call(Func::Exp, a) => self.value(&a[0]).is_some(),
            Expr::Call(Func::Sqrt, a) => self.positive(&a[0]),
            _ => false,
        }
    }

    /// 0 にならない式か
    fn apart(&self, e: &Expr) -> bool {
        match e {
            Expr::Num(n) => *n != 0.0,
            Expr::Neg(a) => self.apart(a),
            Expr::Bin(BinOp::Mul | BinOp::Div, a, b) => self.apart(a) && self.apart(b),
            Expr::Call(Func::Ln, u) => self.turned(&u[0]),
            _ => self.positive(e),
        }
    }

    /// 正で、1 にならない式か
    fn turned(&self, e: &Expr) -> bool {
        match e {
            Expr::Num(n) => *n > 0.0 && *n != 1.0,
            Expr::Const(Constant::E | Constant::Pi) => true,
            Expr::Var(_) => self.letter(e).is_some_and(|l| l.apart),
            Expr::Bin(BinOp::Pow, a, k) => self.turned(a) && self.value(k).is_some() && self.apart(k),
            Expr::Bin(BinOp::Div, a, b) => **a == Expr::Num(1.0) && self.turned(b),
            Expr::Call(Func::Sqrt, a) => self.turned(&a[0]),
            _ => false,
        }
    }

    /// 式を、文字と対数の四則に
    fn value(&self, e: &Expr) -> Option<Frac> {
        Some(match e {
            Expr::Num(_) => number(super::rational(e)?),
            Expr::Var(v) => {
                self.letter(e)?;
                Frac::of(Poly::var(v))
            }
            Expr::Neg(a) => self.value(a)?.neg(),
            Expr::Bin(BinOp::Add, a, b) => self.value(a)?.add(&self.value(b)?)?,
            Expr::Bin(BinOp::Sub, a, b) => self.value(a)?.sub(&self.value(b)?)?,
            Expr::Bin(BinOp::Mul, a, b) => self.value(a)?.mul(&self.value(b)?)?,
            Expr::Bin(BinOp::Div, a, b) if self.apart(b) => self.value(a)?.div(&self.value(b)?)?,
            Expr::Bin(BinOp::Pow, a, k) => match **k {
                Expr::Num(k) if k.fract() == 0.0 && (1.0..=8.0).contains(&k) => self.value(a)?.pow(k as u32)?,
                _ => return None,
            },
            Expr::Call(Func::Ln, u) => self.log(&u[0])?,
            Expr::Call(Func::Log10, u) => self.log(&u[0])?.div(&self.log(&Expr::Num(10.0))?)?,
            _ => return None,
        })
    }

    /// 正の式 `e` の対数
    fn log(&self, e: &Expr) -> Option<Frac> {
        if !self.positive(e) {
            return None;
        }
        Some(match e {
            Expr::Const(Constant::E) => number(Rat::ONE),
            Expr::Num(_) => {
                let q = super::rational(e)?;
                let mut out = Poly::num(Rat::ZERO);
                for (part, sign) in [(q.numerator().to_string(), Rat::ONE), (q.denominator().to_string(), -Rat::ONE)] {
                    let mut rest: u64 = part.parse().ok().filter(|n| *n < 1 << 40)?;
                    let mut d = 2;
                    while rest > 1 {
                        if d * d > rest {
                            d = rest;
                        }
                        while rest % d == 0 {
                            rest /= d;
                            out = out.add(&Poly::var(&format!("ln {d}")).scale(&sign));
                        }
                        d += 1;
                    }
                }
                Frac::of(out)
            }
            Expr::Bin(BinOp::Mul, a, b) => self.log(a)?.add(&self.log(b)?)?,
            Expr::Bin(BinOp::Div, a, b) => self.log(a)?.sub(&self.log(b)?)?,
            Expr::Bin(BinOp::Pow, a, k) => self.log(a)?.mul(&self.value(k)?)?,
            Expr::Call(Func::Exp, u) => self.value(&u[0])?,
            Expr::Call(Func::Sqrt, u) => self.log(&u[0])?.mul(&number(Rat::from_parts(1.into(), 2u8.into())))?,
            // 文字・π・正の和は、そのまま
            e => Frac::of(Poly::var(&format!("ln {e:?}"))),
        })
    }

    fn same(&self, a: &Expr, b: &Expr) -> bool {
        let plain = || self.value(a)?.same(&self.value(b)?);
        let powers = || self.log(a)?.same(&self.log(b)?);
        plain() == Some(true) || powers() == Some(true)
    }
}

pub(super) const WHY: &str = "底と真数がどれも正で、割る対数が 0 にならないので、対数を文字ごとに開いて比べました";

pub(super) fn shown(f: &Formula, _: &Params) -> bool {
    let (mut letters, mut at) = (Vec::<Letter>::new(), f);
    while let Formula::Quant { exists: false, var, range, body } = at {
        let end = |e: &Expr| if e.infinity_sign().is_some() { None } else { super::rational(e) };
        let (positive, apart) = match range.as_deref() {
            None | Some(SetE::Numbers('ℝ' | 'ℚ' | 'ℤ')) => (false, false),
            Some(SetE::Numbers('ℕ')) => (true, false),
            Some(SetE::Interval { lo, hi, lo_open, hi_open }) => {
                let positive = end(lo).is_some_and(|l| l > Rat::ZERO || l == Rat::ZERO && *lo_open);
                let above = end(lo).is_some_and(|l| l > Rat::ONE || l == Rat::ONE && *lo_open);
                let below = end(hi).is_some_and(|h| h < Rat::ONE || h == Rat::ONE && *hi_open);
                (positive, positive && (above || below))
            }
            Some(SetE::Inter(a, b)) => match (&**a, &**b) {
                (SetE::Numbers('ℤ' | 'ℕ'), SetE::Interval { lo, lo_open, .. }) => {
                    let least = end(lo).is_some_and(|l| l > Rat::ZERO || l == Rat::ZERO && *lo_open);
                    (least, end(lo).is_some_and(|l| l > Rat::ONE || l == Rat::ONE && *lo_open))
                }
                _ => return false,
            },
            _ => return false,
        };
        if letters.iter().any(|l| l.name == *var) {
            return false;
        }
        letters.push(Letter { name: var.clone(), positive, apart });
        at = body;
    }
    let Formula::Chain(Chain { exprs, rels, .. }) = at else { return false };
    let logs = std::cell::Cell::new(false);
    exprs.iter().for_each(|e| {
        let _ = e.rewrite(&|x| {
            logs.set(logs.get() || matches!(x, Expr::Call(Func::Ln | Func::Log10, _)));
            None
        });
    });
    if letters.is_empty() || !logs.get() || rels.iter().any(|r| *r != Rel::Eq) {
        return false;
    }
    let page = Page(letters);
    exprs.windows(2).all(|w| page.same(&w[0], &w[1]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn laws_of_logarithms() {
        let told = |s: &str| shown(&crate::parser::parse_formula(s, &[]).unwrap(), &Params::default());
        for s in [
            "@forall(a∈(1,∞)) @forall(u∈(0,∞)) @forall(v∈(0,∞)) @logbase(a) (u v)=@logbase(a) u+@logbase(a) v",
            "@forall(a∈(0,1)) @forall(u∈(0,∞)) @forall(k) @logbase(a) (u^(k))=k @logbase(a) u",
            "@forall(a∈(1,∞)) @forall(b∈(0,∞)) a^(@logbase(a) b)=b",
            "@forall(b∈(1,∞)) @forall(a∈(0,∞)) @forall(c∈(0,∞)) a^(@logbase(b) c)=c^(@logbase(b) a)",
            "@forall(a∈(1,∞)) @forall(b∈(0,∞)) @logbase(a^(2)) b=(@logbase(a) b)/2",
            "@forall(a∈(1,∞)) @forall(b∈(0,1)) @logbase(a) b*@logbase(b) a=1",
            "@forall(u∈(0,∞)) log(100u)=2+log u",
        ] {
            assert!(told(s), "{s}");
        }
        for s in [
            "@forall(a∈(1,∞)) @forall(u∈(0,∞)) @forall(v∈(0,∞)) @logbase(a) (u v)=@logbase(a) u*@logbase(a) v",
            // 底が 1 のとき・真数が負のときは、値が無い
            "@forall(a∈(0,∞)) @forall(b∈(0,∞)) a^(@logbase(a) b)=b",
            "@forall(a∈(1,∞)) @forall(u) @forall(v) @logbase(a) (u v)=@logbase(a) u+@logbase(a) v",
            "@forall(a∈(1,∞)) @forall(b∈(0,∞)) @logbase(a) b*@logbase(b) a=1",
            "@forall(u) ln(u^(2))=2 ln u",
        ] {
            assert!(!told(s), "{s}");
        }
    }
}
