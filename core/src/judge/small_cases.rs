//! 整数の文の反例を、小さい数から順に入れて探す。値は整数・分数のまま計算する（読めない式・値の無い組は飛ばす）。
//!
//! 見つかった組では、仮定が全部成り立ち、結論だけが成り立たないので、確かな反例。見つからなくても、真とは言わない

use super::prime_powers::{divides, Ground};
use crate::eval::Params;
use crate::exact::num::{as_int, binomial, factorial, gcd, is_prime, lcm, rat_of_literal, stirling1, stirling2, totient, Int, Rat};
use crate::exact::Budget;
use crate::functions::Func;
use crate::parser::{BinOp, Expr, Formula, Rel, SetE};

/// 1 つの式の計算の量と、入れる組の数の上限
const WORK: u64 = 200_000;
const MOST: usize = 6_000;
/// 累乗の指数・階乗の上限
const HIGH: i64 = 200;

pub(super) struct Cases<'a> {
    pub params: &'a Params,
    pub at: Vec<(String, Rat)>,
}

fn small(r: &Rat) -> Option<i64> {
    i64::try_from(as_int(r)?).ok()
}

fn floor(r: &Rat) -> Int {
    let (n, d): (Int, Int) = (r.numerator().clone(), r.denominator().clone().into());
    let q = &n / &d;
    if &n % &d < Int::ZERO { q - Int::ONE } else { q }
}

impl Cases<'_> {
    pub fn value(&mut self, e: &Expr) -> Option<Rat> {
        Some(match e {
            Expr::Num(v) => rat_of_literal(*v)?,
            Expr::Var(n) => match self.at.iter().rev().find(|(m, _)| m == n) {
                Some((_, v)) => v.clone(),
                None => rat_of_literal(self.params.get(n).filter(|c| c.im == 0.0)?.re)?,
            },
            Expr::Neg(a) => -self.value(a)?,
            Expr::Bin(op, a, b) => {
                let (x, y) = (self.value(a)?, self.value(b)?);
                match op {
                    BinOp::Add => x + y,
                    BinOp::Sub => x - y,
                    BinOp::Mul => x * y,
                    BinOp::Div => if y == Rat::ZERO { return None } else { x / y },
                    BinOp::Pow => {
                        let k = small(&y).filter(|k| k.abs() <= HIGH)?;
                        if k < 0 && x == Rat::ZERO || k == 0 && x == Rat::ZERO {
                            return None;
                        }
                        let base = if k < 0 { Rat::ONE / x } else { x };
                        (0..k.abs()).fold(Rat::ONE, |t, _| t * base.clone())
                    }
                }
            }
            Expr::Call(f, v) => {
                let all: Vec<Rat> = v.iter().map(|a| self.value(a)).collect::<Option<_>>()?;
                let whole = |k: usize| all.get(k).and_then(as_int);
                let count = |k: usize| all.get(k).and_then(small).filter(|n| (0..=HIGH).contains(n)).map(|n| n as u64);
                let budget = Budget::new(WORK);
                match (f, all.as_slice()) {
                    (Func::Mod, [a, m]) => if *m == Rat::ZERO { return None } else { a.clone() - m.clone() * Rat::from(floor(&(a.clone() / m.clone()))) },
                    (Func::Floor, [a]) => floor(a).into(),
                    (Func::Ceil, [a]) => (-floor(&-a.clone())).into(),
                    (Func::Abs, [a]) => a.clone().max(-a.clone()),
                    (Func::Max, [a, b]) => a.clone().max(b.clone()),
                    (Func::Min, [a, b]) => a.clone().min(b.clone()),
                    (Func::Gcd, [_, _]) => gcd(&whole(0)?, &whole(1)?).into(),
                    (Func::Lcm, [_, _]) => lcm(&whole(0)?, &whole(1)?).into(),
                    (Func::Gamma, [_]) => factorial(count(0)?.checked_sub(1)?, &budget).ok()?.into(),
                    (Func::NCr, [_, _]) => {
                        let (n, k) = (whole(0)?, whole(1)?);
                        if n < Int::ZERO {
                            return None;
                        }
                        if k < Int::ZERO || k > n { Rat::ZERO } else { binomial(&n, &k, &budget).ok()?.into() }
                    }
                    (Func::Totient, [_]) => totient(&whole(0).filter(|n| *n >= Int::ONE)?, &budget).ok()?.into(),
                    (Func::Stirling2, [_, _]) => stirling2(count(0)?, count(1)?, &budget).ok()?.into(),
                    (Func::Stirling1, [_, _]) => stirling1(count(0)?, count(1)?, &budget).ok()?.into(),
                    (Func::IsPrime, [_]) => if is_prime(&whole(0)?) { Rat::ONE } else { Rat::ZERO },
                    (Func::Moebius | Func::PrimeOmega | Func::PrimeBigOmega, [n]) => rat_of_literal(crate::arith::call(*f, &[small(n)? as f64])?)?,
                    (Func::DivisorSigma | Func::LegendreSymbol | Func::JacobiSymbol, [a, b]) => {
                        let v = crate::arith::call(*f, &[small(a)? as f64, small(b)? as f64])?;
                        rat_of_literal(v).filter(|_| v.abs() < 1e15)?
                    }
                    _ => return None,
                }
            }
            // 番号の範囲の和・積
            Expr::Binder { op, var, args, body } if matches!(op.as_str(), "sum" | "prod") && args.len() == 2 => {
                let (lo, hi) = (small(&self.value(&args[0])?)?, small(&self.value(&args[1])?)?);
                if hi - lo > HIGH {
                    return None;
                }
                let mut out = if op == "sum" { Rat::ZERO } else { Rat::ONE };
                for k in lo..=hi {
                    self.at.push((var.clone(), Rat::from(k)));
                    let v = self.value(body);
                    self.at.pop();
                    if op == "sum" { out += v? } else { out *= v? }
                }
                out
            }
            Expr::Index { name, index } => {
                let k = small(&self.value(index)?).filter(|k| k.abs() <= HIGH)?;
                super::term(name, k, self.params)?
            }
            _ => return None,
        })
    }

    pub fn holds(&mut self, f: &Formula) -> Option<bool> {
        // d ∣ n
        if let Some((d, n)) = divides(f) {
            let (d, n) = (as_int(&self.value(d)?)?, as_int(&self.value(n)?)?);
            return Some(if d == Int::ZERO { n == Int::ZERO } else { n % d == Int::ZERO });
        }
        Some(match f {
            Formula::True => true,
            Formula::False => false,
            Formula::Chain(c) => {
                let v: Vec<Rat> = c.exprs.iter().map(|e| self.value(e)).collect::<Option<_>>()?;
                v.windows(2).zip(&c.rels).all(|(w, r)| match r {
                    Rel::Eq => w[0] == w[1],
                    Rel::Lt => w[0] < w[1],
                    Rel::Le => w[0] <= w[1],
                    Rel::Gt => w[0] > w[1],
                    Rel::Ge => w[0] >= w[1],
                })
            }
            Formula::Ne(a, b) => self.value(a)? != self.value(b)?,
            Formula::Not(a) => !self.holds(a)?,
            Formula::And(v) => {
                let mut all = Some(true);
                for g in v {
                    match self.holds(g) {
                        Some(false) => return Some(false),
                        None => all = None,
                        _ => {}
                    }
                }
                all?
            }
            Formula::Or(v) => {
                let mut none = Some(false);
                for g in v {
                    match self.holds(g) {
                        Some(true) => return Some(true),
                        None => none = None,
                        _ => {}
                    }
                }
                none?
            }
            Formula::Implies(a, b) => match self.holds(a)? {
                true => self.holds(b)?,
                false => true,
            },
            Formula::Iff(a, b) => self.holds(a)? == self.holds(b)?,
            Formula::Xor(a, b) => self.holds(a)? != self.holds(b)?,
            Formula::In(e, s) => {
                let v = self.value(e)?;
                match s {
                    SetE::Numbers('ℤ') => as_int(&v).is_some(),
                    SetE::Numbers('ℕ') => as_int(&v).is_some_and(|n| n >= Int::ONE),
                    SetE::Numbers('ℚ' | 'ℝ') => true,
                    s if super::prime_powers::ground(s) == Some(Ground::Prime) => as_int(&v).is_some_and(|n| is_prime(&n)),
                    _ => return None,
                }
            }
            _ => return None,
        })
    }
}

/// 小さい数の並び
fn pool(g: Ground, many: usize) -> Vec<i64> {
    let size = [60, 60, 22, 11, 7, 5][many.min(5)];
    match g {
        Ground::Prime => (2..200).filter(|n| (2..*n).take_while(|d| d * d <= *n).all(|d| n % d != 0)).take(size.min(14)).collect(),
        Ground::Natural => (1..=size as i64).collect(),
        Ground::Whole => (0..size as i64).map(|k| if k % 3 == 2 { -(k + 1) / 3 } else { (2 * k + 2) / 3 + 1 }).chain([0]).collect(),
    }
}

/// 成り立たない組。見つからなければ None
pub(super) fn against(letters: &[(String, Ground)], body: &Formula, params: &Params) -> Option<Vec<(String, String)>> {
    if letters.is_empty() || letters.len() > 6 {
        return None;
    }
    let pools: Vec<Vec<Rat>> = letters.iter().map(|(_, g)| pool(*g, letters.len()).into_iter().map(Rat::from).collect()).collect();
    search(&letters.iter().map(|l| l.0.clone()).collect::<Vec<_>>(), &pools, body, params)
}

/// 床のある文の反例: 実数の文字には、分母の小さい分数を入れる
pub(super) fn between(letters: &[(String, Option<Ground>)], body: &Formula, params: &Params) -> Option<Vec<(String, String)>> {
    if letters.is_empty() || letters.len() > 3 {
        return None;
    }
    let real = || -> Vec<Rat> { [(1, 2), (1, 3), (2, 3), (3, 2), (-1, 2), (0, 1), (1, 1), (5, 4), (7, 3), (-4, 3), (11, 4), (-7, 2), (2, 1), (-1, 1)].iter().map(|(a, b)| Rat::from(*a) / Rat::from(*b)).collect() };
    let pools: Vec<Vec<Rat>> = letters.iter().map(|(_, g)| g.map_or_else(real, |g| pool(g, 3).into_iter().take(10).map(Rat::from).collect())).collect();
    search(&letters.iter().map(|l| l.0.clone()).collect::<Vec<_>>(), &pools, body, params)
}

fn search(letters: &[String], pools: &[Vec<Rat>], body: &Formula, params: &Params) -> Option<Vec<(String, String)>> {
    let longest = pools.iter().map(Vec::len).max()?;
    let mut cases = Cases { params, at: Vec::new() };
    let (mut tried, mut failed) = (0, 0);
    // 小さい番号の組から: どれかの番号がちょうど s で、ほかは s 以下
    for s in 0..longest {
        let mut at = vec![0usize; letters.len()];
        'next: loop {
            if at.contains(&s) && at.iter().zip(pools).all(|(k, p)| *k < p.len()) {
                cases.at = letters.iter().zip(at.iter().zip(pools)).map(|(n, (k, p))| (n.clone(), p[*k].clone())).collect();
                match cases.holds(body) {
                    Some(false) => return Some(letters.iter().zip(at.iter().zip(pools)).map(|(n, (k, p))| (n.clone(), format!("= {}", p[*k]))).collect()),
                    Some(true) => {}
                    None => failed += 1,
                }
                tried += 1;
                // 読めない式は、初めの何組かで分かる
                if tried >= MOST || failed == tried && tried > 60 {
                    return None;
                }
            }
            for k in at.iter_mut() {
                *k += 1;
                if *k <= s {
                    continue 'next;
                }
                *k = 0;
            }
            break;
        }
    }
    None
}
