//! 三角関数・指数関数の恒等式（文書 33 の TI11）: $\cos^2t+\sin^2t=1$・$\sin(a+b)=\dots$・$\cosh^2x-\sinh^2x=1$ を、式の計算だけで真と言うため。
//!
//! - 引数を項に分け、$\sin(2a+b)$ を $\sin a,\cos a,\sin b,\cos b$ の多項式に開く（加法定理。項の係数が分数 $p/q$ なら $a/q$ の $p$ 倍）。
//!   $\pi$ の倍数は $\frac\pi{12}$ の倍数だけ、正確な値で足す
//! - 指数関数は $e^{a+b}=e^ae^b$、双曲線関数は $\cosh x=\frac{e^x+e^{-x}}2$ で開く
//! - $\sin\frac t2$ と $\cos t$ が並ぶときのために 2 回読む: 1 回目で項ごとの分母を集め、2 回目はそろえた角で開く
//! - 差を読んだ後、$\sin^2$ を $1-\cos^2$ に、$(\sqrt3)^2$ を $3$ に替える。0 になれば、等式はいつも成り立つ

use super::*;

/// 開く角の倍数の上限（$\sin 12t$ まで）
const MULTIPLE: i64 = 12;

type Pair = (Fr, Fr);

impl Builder {
    /// 引数 `arg` の関数 `f` を、恒等式で開いた値。開けない引数なら None（ふつうに読む）
    pub(super) fn opened(&mut self, f: Func, arg: &Expr) -> R<Option<Cases>> {
        if !opens(f) {
            return Ok(None);
        }
        self.found = true;
        if matches!(f, Func::Sin | Func::Cos) {
            let Some((twelfths, rest)) = turns(arg) else { return Ok(None) };
            let mut acc = match self.twelfth(twelfths)? {
                Some(p) => p,
                None => return Ok(None),
            };
            if let Some(rest) = rest {
                let Some(terms) = self.split(&rest)? else { return Ok(None) };
                for (unit, k) in terms {
                    let c = self.aux(Fun::Cos, vec![unit.clone()])?;
                    let s = self.aux(Fun::Sin, vec![unit])?;
                    let mut turn = (Fr::int(0), Fr::int(1));
                    for _ in 0..k.abs() {
                        turn = joined(&turn, &(s.clone(), c.clone()))?;
                    }
                    if k < 0 {
                        turn.0 = turn.0.neg();
                    }
                    acc = joined(&acc, &turn)?;
                }
            }
            return Ok(Some(Self::one(if f == Func::Sin { acc.0 } else { acc.1 })));
        }
        let Some(terms) = self.split(arg)? else { return Ok(None) };
        let mut power = Fr::int(1);
        for (unit, k) in terms {
            let e = self.aux(Fun::Exp, vec![unit])?;
            let p = e.pow(k.unsigned_abs() as u32)?;
            power = power.mul(&if k < 0 { p.inv()?.ok_or(No::Unknown)? } else { p })?;
        }
        let under = power.inv()?.ok_or(No::Unknown)?;
        let half = |x: Fr| x.mul(&Fr::rat(Rat::ONE / Rat::from(Int::from(2))));
        let value = match f {
            Func::Exp => power,
            Func::Cosh => half(power.add(&under)?)?,
            Func::Sinh => half(power.sub(&under)?)?,
            _ => {
                let below = power.add(&under)?;
                power.sub(&under)?.mul(&below.inv()?.ok_or(No::Unknown)?)?
            }
        };
        Ok(Some(Self::one(value)))
    }

    /// 式を、項（頭の係数を除いたもの）の整数倍の和に。定数だけ・場合の分かれる式・分数式は None
    fn split(&mut self, e: &Expr) -> R<Option<Vec<(Fr, i64)>>> {
        let cases = self.term(e)?;
        let [(Cond::True, x)] = &cases[..] else { return Ok(None) };
        if !x.den.is_empty() {
            return Ok(None);
        }
        let mut out = Vec::new();
        for (e, c) in &x.num.t {
            // 同じ項の分母は、文の全体でそろえる（sin(t/2) と cos t は、どちらも t/2 の角で）
            let q = match self.units.iter_mut().find(|u| u.0[..] == e[..]) {
                Some(u) => {
                    u.1 = num::lcm(&u.1, &Int::from(c.denominator().clone()));
                    u.1.clone()
                }
                None => {
                    let q = Int::from(c.denominator().clone());
                    self.units.push((e.to_vec(), q.clone()));
                    q
                }
            };
            let Some(p) = num::as_int(&(c * Rat::from(q.clone()))).and_then(|p| i64::try_from(p).ok()) else { return Ok(None) };
            if p.abs() > MULTIPLE {
                return Ok(None);
            }
            let mut unit = MPoly::zero(N);
            unit.t.insert(e.clone(), Rat::ONE / Rat::from(q));
            out.push((Fr::of(unit), p));
        }
        Ok(Some(out))
    }

    /// $\sin\frac{k\pi}{12}$・$\cos\frac{k\pi}{12}$（$\frac\pi6$・$\frac\pi4$ の倍数だけ）
    fn twelfth(&mut self, k: i64) -> R<Option<Pair>> {
        let mut value = |k: i64| -> R<Option<Fr>> {
            // sin(kπ/12)
            let k = k.rem_euclid(24);
            let (k, sign) = if k > 12 { (k - 12, -1) } else { (k, 1) };
            let root = |me: &mut Self, n: f64| -> R<Fr> {
                let mut v = me.term(&Expr::Call(Func::Sqrt, vec![Expr::Num(n)]))?;
                Ok(v.remove(0).1.mul(&Fr::rat(Rat::ONE / Rat::from(Int::from(2))))?)
            };
            let v = match k.min(12 - k) {
                0 => Fr::int(0),
                2 => Fr::rat(Rat::ONE / Rat::from(Int::from(2))),
                3 => root(self, 2.0)?,
                4 => root(self, 3.0)?,
                6 => Fr::int(1),
                _ => return Ok(None),
            };
            Ok(Some(if sign < 0 { v.neg() } else { v }))
        };
        let (s, c) = (value(k)?, value(k + 6)?);
        Ok(s.zip(c))
    }

    /// 差 `d` を、$\sin^2\to1-\cos^2$・$(\sqrt n)^2\to n$ で小さくする
    pub(super) fn normal(&self, d: Fr) -> R<Fr> {
        let mut num = d.num;
        for a in &self.live {
            match a.fun {
                Fun::Sin => {
                    if let Some(c) = self.live.iter().find(|c| c.fun == Fun::Cos && c.args == a.args) {
                        let c = MPoly::var(N, c.var);
                        num = num.reduce(a.var, 2, &MPoly::one(N).sub(&c.mul(&c)?)?)?;
                    }
                }
                Fun::Root(n) => {
                    if let Some(v) = a.args[0].constant().filter(|v| num::sign(v) > 0) {
                        num = num.reduce(a.var, n, &MPoly::constant(N, v))?;
                    }
                }
                _ => {}
            }
        }
        Ok(Fr { num, den: d.den })
    }
}

/// 恒等式で開ける関数か
pub(super) fn opens(f: Func) -> bool {
    matches!(f, Func::Sin | Func::Cos | Func::Exp | Func::Sinh | Func::Cosh | Func::Tanh)
}

/// 角の和の（sin, cos）
fn joined(a: &Pair, b: &Pair) -> R<Pair> {
    Ok((a.0.mul(&b.1)?.add(&a.1.mul(&b.0)?)?, a.1.mul(&b.1)?.sub(&a.0.mul(&b.0)?)?))
}

/// 和の中の $\pi$ の倍数（$\frac\pi{12}$ を 1 とした整数）と、残り。$\pi$ がほかの形で入っていれば None
fn turns(e: &Expr) -> Option<(i64, Option<Expr>)> {
    let uses_pi = |e: &Expr| {
        let found = std::cell::Cell::new(false);
        e.rewrite(&|x| {
            if matches!(x, Expr::Const(Constant::Pi)) {
                found.set(true);
            }
            None
        });
        found.get()
    };
    if !uses_pi(e) {
        return Some((0, Some(e.clone())));
    }
    let put = |a: Option<Expr>, b: Option<Expr>, op: BinOp| match (a, b) {
        (a, None) => a,
        (None, Some(b)) => Some(if op == BinOp::Sub { Expr::Neg(Box::new(b)) } else { b }),
        (Some(a), Some(b)) => Some(Expr::Bin(op, Box::new(a), Box::new(b))),
    };
    match e {
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            let ((j, a), (k, b)) = (turns(a)?, turns(b)?);
            Some((if *op == BinOp::Sub { j - k } else { j + k }, put(a, b, *op)))
        }
        Expr::Neg(a) => {
            let (k, a) = turns(a)?;
            Some((-k, a.map(|a| Expr::Neg(Box::new(a)))))
        }
        _ => {
            // 近い倍数に丸めない（sin(x + 10⁻¹¹π) は sin x と違う）
            let k = num::as_int(&(share(e)? * Rat::from(Int::from(12))))?;
            i64::try_from(k).ok().filter(|k| k.abs() < 1_000_000).map(|k| (k, None))
        }
    }
}

/// $\pi$ の有理数倍の、その倍率
fn share(e: &Expr) -> Option<Rat> {
    let number = |e: &Expr| if let Expr::Num(v) = e { crate::judge::literal::exact(*v) } else { None };
    match e {
        Expr::Const(Constant::Pi) => Some(Rat::ONE),
        Expr::Neg(a) => Some(-share(a)?),
        Expr::Bin(BinOp::Mul, a, b) => match (&**a, &**b) {
            (k @ Expr::Num(_), b) => Some(number(k)? * share(b)?),
            (a, k @ Expr::Num(_)) => Some(number(k)? * share(a)?),
            (Expr::Bin(BinOp::Div, p, q), b) => Some(number(p)? / number(q).filter(|q| *q != Rat::ZERO)? * share(b)?),
            _ => None,
        },
        Expr::Bin(BinOp::Div, a, b) => Some(share(a)? / number(b).filter(|k| *k != Rat::ZERO)?),
        _ => None,
    }
}
