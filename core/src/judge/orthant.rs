//! 正の数の文字が 2 つから 5 つの不等式 $\frac a{b+c}+\frac b{c+a}+\frac c{a+b}\ge\frac32$・$\frac{a+b+c}3\ge\sqrt[3]{abc}$ を、大小の順に分けて。
//!
//! 根号の中が単項式なら、$a=x^N$ と置いて根号を外し、分母を払って多項式 $P\ge0$ にする。係数が全部 0 以上なら真。
//! そうでなければ、文字の大小の順ごとに $x_1=t_1,\ x_2=t_1+t_2,\ x_3=t_1+t_2+t_3,\dots$（$t_i\ge0$）と置き、同じことをくり返す。
//! どの順でも係数が 0 以上になれば真。ならなければ、偽とは言わずに「この道では言えない」

use fieldnum::trees::CollectTree as _;
use std::collections::{BTreeSet};

use crate::eval::Params;
use crate::exact::mpoly::{Frac, MPoly};
use crate::exact::num::Rat;
use crate::functions::Func;
use crate::parser::{BinOp, Chain, Expr, Formula, Rel, SetE};

/// 置き換えをくり返す深さ・見る多項式の数・項の数
const DEEP: usize = 6;
const MANY: usize = 4000;
const TERMS: usize = 4000;

/// 根号の番号の公倍数を集める。単項式でない根号があれば None
fn indices(e: &Expr, vars: &[String], n: &mut u32) -> Option<()> {
    let mut join = |k: i64| -> Option<()> {
        let k = u32::try_from(k).ok().filter(|k| (1..=12).contains(k))?;
        let gcd = |mut a: u32, mut b: u32| {
            while b != 0 {
                (a, b) = (b, a % b);
            }
            a
        };
        *n = *n / gcd(*n, k) * k;
        (*n <= 24).then_some(())
    };
    match e {
        Expr::Num(_) | Expr::Var(_) => {}
        Expr::Neg(a) => indices(a, vars, n)?,
        Expr::Bin(BinOp::Pow, a, k) => {
            let k = super::rational(k)?;
            if !k.is_int() {
                join(i64::try_from(k.denominator()).ok()?)?;
            }
            indices(a, vars, n)?;
        }
        Expr::Bin(_, a, b) => {
            indices(a, vars, n)?;
            indices(b, vars, n)?;
        }
        Expr::Call(Func::Sqrt, a) => {
            join(2)?;
            indices(&a[0], vars, n)?;
        }
        Expr::Call(Func::Cbrt, a) => {
            join(3)?;
            indices(&a[0], vars, n)?;
        }
        Expr::Call(Func::Surd, a) if a.len() == 2 => {
            join(super::rational(&a[1]).filter(Rat::is_int).and_then(|k| i64::try_from(k.numerator()).ok())?)?;
            indices(&a[0], vars, n)?;
        }
        _ => return None,
    }
    Some(())
}

struct Reader<'a> {
    vars: &'a [String],
    params: &'a Params,
    /// $a=x^N$ の N
    n: u32,
}

impl Reader<'_> {
    fn constant(&self, c: Rat) -> Frac {
        Frac::constant(self.vars.len(), c)
    }

    /// 係数 1 の単項式の q 乗（指数が割り切れるときだけ）
    fn power(&self, a: &Frac, up: u32, down: u32) -> Option<Frac> {
        let root = |p: &MPoly| -> Option<MPoly> {
            let (e, c) = p.t.iter().next().filter(|_| p.t.len() == 1)?;
            if *c != Rat::ONE {
                return None;
            }
            let e = e.iter().map(|k| (k * up % down == 0).then(|| k * up / down)).collect::<Option<Vec<u32>>>()?;
            Some(MPoly { n: p.n, t: [(e, Rat::ONE)].into() })
        };
        Some(Frac { num: root(&a.num)?, den: root(&a.den)? })
    }

    fn read(&self, e: &Expr) -> Option<Frac> {
        Some(match e {
            Expr::Num(_) => self.constant(super::rational(e)?),
            Expr::Var(v) => match self.vars.iter().position(|w| w == v) {
                Some(i) => Frac::of(MPoly::var(self.vars.len(), i).pow(self.n).ok()?),
                None => {
                    let c = self.params.get(v).filter(|c| c.im == 0.0)?;
                    self.constant(super::rational(&Expr::Num(c.re))?)
                }
            },
            Expr::Neg(a) => {
                let a = self.read(a)?;
                Frac { num: a.num.neg(), den: a.den }
            }
            Expr::Bin(BinOp::Pow, a, k) => {
                let k = super::rational(k)?;
                let a = self.read(a)?;
                if k.is_int() {
                    let k = i64::try_from(k.numerator()).ok().filter(|k| k.abs() <= 24)?;
                    return a.pow(k).ok()?;
                }
                let a = if k < Rat::ZERO { a.inv()? } else { a };
                let up: i64 = i64::try_from(k.numerator()).ok()?;
                self.power(&a, u32::try_from(up.unsigned_abs()).ok()?, u32::try_from(k.denominator()).ok()?)?
            }
            Expr::Call(f @ (Func::Sqrt | Func::Cbrt), a) => self.power(&self.read(&a[0])?, 1, if *f == Func::Sqrt { 2 } else { 3 })?,
            Expr::Call(Func::Surd, a) if a.len() == 2 => {
                let k = super::rational(&a[1])?;
                self.power(&self.read(&a[0])?, 1, u32::try_from(k.numerator()).ok()?)?
            }
            Expr::Bin(op, a, b) => {
                let (a, b) = (self.read(a)?, self.read(b)?);
                match op {
                    BinOp::Add => a.add(&b).ok()?,
                    BinOp::Sub => a.add(&Frac { num: b.num.neg(), den: b.den }).ok()?,
                    BinOp::Mul => a.mul(&b).ok()?,
                    BinOp::Div => a.mul(&b.inv()?).ok()?,
                    _ => return None,
                }
            }
            _ => return None,
        })
    }
}

fn plain(p: &MPoly) -> bool {
    p.t.values().all(|c| *c >= Rat::ZERO)
}

/// 文字の並べ方の全部
fn orders(n: usize) -> Vec<Vec<usize>> {
    if n == 0 {
        return vec![Vec::new()];
    }
    orders(n - 1)
        .into_iter()
        .flat_map(|o| {
            (0..n).map(move |k| {
                let mut o = o.clone();
                o.insert(k, n - 1);
                o
            })
        })
        .collect()
}

/// 0 以上の数を入れたとき、いつも 0 以上か
fn grows(first: MPoly) -> Option<bool> {
    let n = first.n;
    let orders = orders(n);
    let mut seen = BTreeSet::new();
    let mut now = vec![first];
    for _ in 0..=DEEP {
        now.retain(|p| !plain(p));
        if now.is_empty() {
            return Some(true);
        }
        let mut next = Vec::new();
        for p in now {
            // 1 文字だけの項の、いちばん高い次数の係数が負なら、その文字を大きくすると負になる
            for i in 0..n {
                let lead = p.t.iter().filter(|(e, _)| e.iter().enumerate().all(|(j, k)| j == i || *k == 0)).max_by_key(|(e, _)| e[i]);
                let alone = lead.is_some_and(|(e, c)| *c < Rat::ZERO && (e[i] > 0 || p.t.len() == 1));
                if alone {
                    return Some(false);
                }
            }
            for o in &orders {
                // x_{o[0]} = t_{o[0]}、x_{o[1]} = t_{o[0]} + t_{o[1]}、…
                let mut to = vec![MPoly::zero(n); n];
                let mut sum = MPoly::zero(n);
                for &i in o {
                    sum = sum.add(&MPoly::var(n, i)).ok()?;
                    to[i] = sum.clone();
                }
                let mut q = MPoly::zero(n);
                for (e, c) in &p.t {
                    let mut m = MPoly::constant(n, c.clone());
                    for (i, k) in e.iter().enumerate().filter(|(_, k)| **k > 0) {
                        m = m.mul(&to[i].pow(*k).ok()?).ok()?;
                    }
                    q = q.add(&m).ok()?;
                    if q.len() > TERMS {
                        return None;
                    }
                }
                // 文字の番号を並べ直した同じ形は、1 度だけ
                let key = MPoly { n, t: q.t.iter().map(|(e, c)| (o.iter().map(|&i| e[i]).collect::<crate::exact::terms::Exps>(), c.clone())).collect_tree().into() };
                if seen.insert(key.t.clone().into_iter().collect::<Vec<_>>()) {
                    next.push(key);
                }
                if seen.len() > MANY {
                    return None;
                }
            }
        }
        now = next;
    }
    None
}

/// 真と示せたか
pub(super) fn shown(f: &Formula, params: &Params) -> bool {
    let go = || -> Option<bool> {
        let (mut vars, mut at, mut open) = (Vec::new(), f, true);
        while let Formula::Quant { exists: false, var, range, body } = at {
            let Some(SetE::Interval { lo: Expr::Num(lo), hi, lo_open, .. }) = range.as_deref() else { return None };
            if *lo != 0.0 || hi.infinity_sign() != Some(1) || vars.contains(var) {
                return None;
            }
            open &= *lo_open;
            vars.push(var.clone());
            at = body;
        }
        let Formula::Chain(Chain { exprs, rels, .. }) = at else { return None };
        if !(2..=5).contains(&vars.len()) || rels.contains(&Rel::Eq) {
            return None;
        }
        for (w, rel) in exprs.windows(2).zip(rels) {
            let (low, high) = if matches!(rel, Rel::Le | Rel::Lt) { (&w[0], &w[1]) } else { (&w[1], &w[0]) };
            let gap = Expr::Bin(BinOp::Sub, Box::new(high.clone()), Box::new(low.clone()));
            let gap = super::induction::opened(&gap);
            let mut n = 1;
            indices(&gap, &vars, &mut n)?;
            let g = Reader { vars: &vars, params, n }.read(&gap)?;
            // 分母は、正の数でいつも正（0 も入る範囲では、文字の無い分母だけ）
            if g.den.is_zero() || !plain(&g.den) || !open && g.den.as_constant().is_none() {
                return None;
            }
            if matches!(rel, Rel::Lt | Rel::Gt) {
                if !open || g.num.is_zero() || !plain(&g.num) {
                    return None;
                }
            } else if !grows(g.num)? {
                return None;
            }
        }
        Some(true)
    };
    go() == Some(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(s: &str) -> bool {
        shown(&crate::parser::parse_formula(s, &[]).unwrap(), &Params::default())
    }

    #[test]
    fn positive_letters() {
        let head = |v: &str| v.chars().map(|c| format!("@forall({c}∈(0,∞)) ")).collect::<String>();
        for (v, s) in [
            ("abc", "(a+b+c)/3≥surd(abc,3)"),
            ("abcd", "(a+b+c+d)/4≥surd(abcd,4)"),
            ("abc", "a/(b+c)+b/(c+a)+c/(a+b)≥3/2"),
            ("abc", "(a+b+c)*(1/a+1/b+1/c)≥9"),
            ("ab", "2/(1/a+1/b)≤sqrt(ab)"),
            ("abc", "a^3+b^3+c^3≥3abc"),
            ("abc", "a^2/b+b^2/c+c^2/a≥a+b+c"),
        ] {
            assert!(told(&(head(v) + s)), "{s}");
        }
        for (v, s) in [
            ("abc", "(a+b+c)/3≥surd(abc,3)+1/100"),
            ("abc", "a/(b+c)+b/(c+a)+c/(a+b)≥8/5"),
            ("abc", "(a+b+c)*(1/a+1/b+1/c)≥10"),
            // a = b = c で等しい
            ("abc", "a/(b+c)+b/(c+a)+c/(a+b)>3/2"),
        ] {
            assert!(!told(&(head(v) + s)), "{s}");
        }
    }
}
