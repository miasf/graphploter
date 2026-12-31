//! 整数の文字 1 つの条件を、余りの周期と「ある番号から先は変わらない」ことで、残らず調べる。
//!
//! 余り $p(n)\bmod m$・割り切る・$a^n\bmod m$・$(-1)^n$・$\lfloor p(n)/c\rfloor\bmod m$ は、ある番号から先で周期を持つ。
//! 多項式・分数式・絶対値の大小は、どの根の外でも変わらない。だから「かつ・または・でない・ならば」でつないだ条件は、
//! 番号 `start` から先で周期 `period` を持ち、そこまでを 1 つずつ正確に（整数・分数のまま）調べれば、全部の整数で決まる:
//!
//! - ∀・∃・∃! の真偽（[`decide`]）: $\forall n\in\mathbb N\ (13\mid27^n-1)$・$\forall n\in\mathbb Z\ (13\mid n\land5\mid n\Leftrightarrow65\mid n)$
//! - 最小・最大の元（[`ends`]）: $\min\{x\in\mathbb N\mid40\mid x\land29\mid x\}=1160$・$\min\{k\in\mathbb N\mid 22^k\equiv1\pmod8\}$ は無い（空集合）
//!
//! 大きい累乗は余りを取りながら計算する（前は小数で計算して、桁が消えた 22¹² を 8 で割った余りを 1 と答えた）。
//! 読めない形・0 で割る番号のある条件は None（ほかの道に任せる）

use crate::eval::Params;
use crate::functions::Func;
use crate::parser::{BinOp, Chain, Expr, Formula, Rel, SetE};

/// 1 つの条件で調べる番号の数の目安（時間の守り）
const MOST: i128 = 500_000;

/// 分数（分母は正。途中が i128 に入らなければ None）
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Q(pub i128, pub i128);

fn gcd(a: i128, b: i128) -> i128 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

impl Q {
    pub(super) fn new(a: i128, b: i128) -> Option<Q> {
        if b == 0 {
            return None;
        }
        let g = gcd(a, b).max(1) * b.signum();
        Some(Q(a / g, b / g))
    }

    pub(super) fn add(self, o: Q) -> Option<Q> {
        Q::new(self.0.checked_mul(o.1)?.checked_add(o.0.checked_mul(self.1)?)?, self.1.checked_mul(o.1)?)
    }

    fn neg(self) -> Q {
        Q(-self.0, self.1)
    }

    pub(super) fn mul(self, o: Q) -> Option<Q> {
        Q::new(self.0.checked_mul(o.0)?, self.1.checked_mul(o.1)?)
    }

    fn pow(self, k: i128) -> Option<Q> {
        let k = u32::try_from(k).ok()?;
        Some(Q(self.0.checked_pow(k)?, self.1.checked_pow(k)?))
    }

    pub(super) fn whole(self) -> Option<i128> {
        (self.1 == 1).then_some(self.0)
    }
}

/// ある番号から先の形: 多項式の分数 P/D（低い次数から）
struct Far {
    up: Vec<Q>,
    down: Vec<Q>,
}

fn trim(mut p: Vec<Q>) -> Vec<Q> {
    while p.last().is_some_and(|c| c.0 == 0) {
        p.pop();
    }
    p
}

fn plus(a: &[Q], b: &[Q]) -> Option<Vec<Q>> {
    let at = |p: &[Q], k: usize| p.get(k).copied().unwrap_or(Q(0, 1));
    (0..a.len().max(b.len())).map(|k| at(a, k).add(at(b, k))).collect::<Option<Vec<_>>>().map(trim)
}

fn times(a: &[Q], b: &[Q]) -> Option<Vec<Q>> {
    let mut out = vec![Q(0, 1); (a.len() + b.len()).saturating_sub(1)];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            out[i + j] = out[i + j].add(x.mul(*y)?)?;
        }
    }
    Some(trim(out))
}

/// どの根より大きい番号（コーシーの限界）
fn beyond(p: &[Q]) -> Option<i128> {
    let lead = *p.last()?;
    let mut most = 0;
    for c in &p[..p.len() - 1] {
        let r = c.mul(Q::new(lead.1, lead.0)?)?;
        most = most.max(r.0.abs().checked_div(r.1)? + 1);
    }
    Some(most + 1)
}

/// 条件の、調べ終わる番号
struct Tail {
    start: i128,
    period: i128,
}

pub(super) struct Reader<'a> {
    name: &'a str,
    params: &'a Params,
    /// 向き（−1 なら n = −k と置いて、k の大きい所を見る）
    way: i128,
}

impl<'a> Reader<'a> {
    /// 動く文字の無い読み（文字の値は、全部 `params` に）
    pub(super) fn fixed(params: &'a Params) -> Reader<'a> {
        Reader { name: "", params, way: 1 }
    }

    /// 数とスライダーだけの式の値
    pub(super) fn constant(e: &Expr, params: &Params) -> Option<Q> {
        Reader { name: "", params, way: 1 }.value(e, 0)
    }

    /// 数の式（文字は n とスライダー）の、番号 n での正確な値
    fn value(&self, e: &Expr, n: i128) -> Option<Q> {
        Some(match e {
            Expr::Num(v) => number(*v)?,
            Expr::Var(v) if v == self.name => Q(n, 1),
            Expr::Var(v) => number(self.params.get(v).filter(|c| c.im == 0.0)?.re)?,
            Expr::Neg(a) => self.value(a, n)?.neg(),
            Expr::Bin(op, a, b) => {
                let x = self.value(a, n)?;
                let y = self.value(b, n)?;
                match op {
                    BinOp::Add => x.add(y)?,
                    BinOp::Sub => x.add(y.neg())?,
                    BinOp::Mul => x.mul(y)?,
                    BinOp::Div => x.mul(Q::new(y.1, y.0)?)?,
                    BinOp::Pow => {
                        let k = y.whole()?;
                        match x {
                            Q(1, 1) => x,
                            Q(-1, 1) => Q(if k % 2 == 0 { 1 } else { -1 }, 1),
                            _ if k >= 0 => x.pow(k)?,
                            _ => Q::new(x.1, x.0)?.pow(-k)?,
                        }
                    }
                }
            }
            Expr::Call(Func::Abs, a) if a.len() == 1 => {
                let v = self.value(&a[0], n)?;
                Q(v.0.abs(), v.1)
            }
            Expr::Call(Func::Floor, a) if a.len() == 1 => {
                let v = self.value(&a[0], n)?;
                Q(v.0.div_euclid(v.1), 1)
            }
            Expr::Call(Func::Ceil, a) if a.len() == 1 => {
                let v = self.value(&a[0], n)?;
                Q(-(-v.0).div_euclid(v.1), 1)
            }
            Expr::Call(Func::Mod, a) if a.len() == 2 => {
                // 法が 1 なら、整数はどれも 0（整数でない値は None）
                let m = self.value(&a[1], n)?.whole().filter(|m| *m >= 1)?;
                Q(self.rest(&a[0], n, m)?, 1)
            }
            Expr::Call(Func::Gcd, a) if !a.is_empty() => {
                let c = a.iter().filter(|x| !x.uses_var(self.name)).try_fold(0, |g, x| Some(gcd(g, self.value(x, n)?.whole()?)))?;
                Q(a.iter().filter(|x| x.uses_var(self.name)).try_fold(c, |g, x| Some(gcd(g, if c == 0 { self.value(x, n)?.whole()? } else { self.rest(x, n, c)? })))?, 1)
            }
            // 整数の引数で整数になる関数。値は整数のまま計算する（二項係数を小数で計算すると、10¹⁵ のあたりで 1 ずれる）
            Expr::Call(f @ (Func::Totient | Func::Moebius | Func::DivisorSigma | Func::PrimeOmega | Func::PrimeBigOmega | Func::IsPrime | Func::Lcm | Func::NCr | Func::LegendreSymbol | Func::JacobiSymbol | Func::Stirling2 | Func::Stirling1), a) => {
                let x = a.iter().map(|x| Some(crate::exact::num::Rat::from(self.value(x, n)?.whole().filter(|v| v.abs() < 1 << 40)? as i64))).collect::<Option<Vec<_>>>()?;
                let v = crate::exact::num::as_int(&crate::views::table::exact_call(*f, x)?)?;
                Q(i128::try_from(v).ok()?, 1)
            }
            _ => return None,
        })
    }

    /// 整数の式を m で割った余り（余りを取りながら。値が整数でなければ None）
    fn rest(&self, e: &Expr, n: i128, m: i128) -> Option<i128> {
        // i128 の掛け算に入る法だけ
        if m > 1 << 62 {
            return None;
        }
        Some(match e {
            Expr::Neg(a) => (-self.rest(a, n, m)?).rem_euclid(m),
            Expr::Bin(BinOp::Add, a, b) => (self.rest(a, n, m)? + self.rest(b, n, m)?).rem_euclid(m),
            Expr::Bin(BinOp::Sub, a, b) => (self.rest(a, n, m)? - self.rest(b, n, m)?).rem_euclid(m),
            Expr::Bin(BinOp::Mul, a, b) => (self.rest(a, n, m)? * self.rest(b, n, m)?).rem_euclid(m),
            Expr::Bin(BinOp::Pow, a, k) => {
                let mut k = self.value(k, n)?.whole().filter(|k| *k >= 0)?;
                let (mut p, mut out) = (self.rest(a, n, m)?, 1 % m);
                while k > 0 {
                    if k & 1 == 1 {
                        out = out * p % m;
                    }
                    p = p * p % m;
                    k >>= 1;
                }
                out
            }
            Expr::Call(Func::Floor, a) if a.len() == 1 => {
                let (top, c) = self.over(&a[0])?;
                self.rest(top, n, c.checked_mul(m)?)?.div_euclid(c).rem_euclid(m)
            }
            e => self.value(e, n)?.whole()?.rem_euclid(m),
        })
    }

    /// 床の中の「整数の式 ÷ 正の整数」
    fn over<'e>(&self, e: &'e Expr) -> Option<(&'e Expr, i128)> {
        let Expr::Bin(BinOp::Div, a, c) = e else { return None };
        (!c.uses_var(self.name)).then_some(())?;
        Some((a, self.value(c, 0)?.whole().filter(|c| *c > 0)?))
    }

    /// 番号 k = way·n の大きい所での、多項式の分数の形。境目は `t` に
    fn far(&self, e: &Expr, t: &mut Tail) -> Option<Far> {
        let one = || vec![Q(1, 1)];
        let whole = |up| Some(Far { up, down: vec![Q(1, 1)] });
        if !e.uses_var(self.name) {
            return whole(trim(vec![self.value(e, 0)?]));
        }
        match e {
            Expr::Var(_) => whole(vec![Q(0, 1), Q(self.way, 1)]),
            Expr::Neg(a) => {
                let a = self.far(a, t)?;
                Some(Far { up: times(&a.up, &[Q(-1, 1)])?, down: a.down })
            }
            Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
                let (a, b) = (self.far(a, t)?, self.far(b, t)?);
                let sign = [Q(if *op == BinOp::Add { 1 } else { -1 }, 1)];
                Some(Far { up: plus(&times(&a.up, &b.down)?, &times(&times(&b.up, &a.down)?, &sign)?)?, down: times(&a.down, &b.down)? })
            }
            Expr::Bin(BinOp::Mul, a, b) => {
                let (a, b) = (self.far(a, t)?, self.far(b, t)?);
                Some(Far { up: times(&a.up, &b.up)?, down: times(&a.down, &b.down)? })
            }
            Expr::Bin(BinOp::Div, a, b) => {
                let (a, b) = (self.far(a, t)?, self.far(b, t)?);
                (!b.up.is_empty()).then_some(())?;
                Some(Far { up: times(&a.up, &b.down)?, down: times(&a.down, &b.up)? })
            }
            Expr::Bin(BinOp::Pow, a, k) if !k.uses_var(self.name) => {
                let k = self.value(k, 0)?.whole().filter(|k| (0..=12).contains(k))?;
                let a = self.far(a, t)?;
                (0..k).try_fold(Far { up: one(), down: one() }, |p, _| Some(Far { up: times(&p.up, &a.up)?, down: times(&p.down, &a.down)? }))
            }
            Expr::Call(Func::Abs, a) if a.len() == 1 => {
                let a = self.far(&a[0], t)?;
                let Some(p) = a.up.last() else { return Some(a) };
                t.start = t.start.max(beyond(&a.up)?).max(beyond(&a.down)?);
                let sign = p.0.signum() * a.down.last()?.0.signum();
                Some(Far { up: times(&a.up, &[Q(sign, 1)])?, down: a.down })
            }
            _ => None,
        }
    }

    /// 番号で周期を持つ整数の値（余り・(−1)ⁿ・数との最大公約数と、その和・積）か。周期を `t` に足す
    fn repeats(&self, e: &Expr, t: &mut Tail) -> Option<()> {
        if !e.uses_var(self.name) {
            return Some(());
        }
        match e {
            Expr::Neg(a) => self.repeats(a, t),
            Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div, a, b) => {
                self.repeats(a, t)?;
                self.repeats(b, t)
            }
            Expr::Bin(BinOp::Pow, a, k) if !a.uses_var(self.name) && matches!(self.value(a, 0), Some(Q(1 | -1, 1))) => self.modulo(k, 2, t),
            Expr::Bin(BinOp::Pow, a, k) if !k.uses_var(self.name) => self.repeats(a, t),
            Expr::Call(Func::Abs, a) => a.iter().try_for_each(|a| self.repeats(a, t)),
            Expr::Call(Func::Mod, a) if a.len() == 2 && !a[1].uses_var(self.name) => {
                let m = self.value(&a[1], 0)?.whole().filter(|m| *m >= 1)?;
                self.modulo(&a[0], m, t)
            }
            // 記号 (a/p) は、a を p で割った余りだけで決まる
            Expr::Call(Func::LegendreSymbol | Func::JacobiSymbol, a) if a.len() == 2 && !a[1].uses_var(self.name) => {
                let m = self.value(&a[1], 0)?.whole().filter(|m| *m >= 1)?;
                self.modulo(&a[0], m, t)
            }
            Expr::Call(Func::Gcd, a) => {
                let c = a.iter().filter(|x| !x.uses_var(self.name)).try_fold(0, |g, x| Some(gcd(g, self.value(x, 0)?.whole()?)))?;
                (c > 0).then_some(())?;
                a.iter().filter(|x| x.uses_var(self.name)).try_for_each(|x| self.modulo(x, c, t))
            }
            _ => None,
        }
    }

    /// m で割った余りの周期
    fn modulo(&self, e: &Expr, m: i128, t: &mut Tail) -> Option<()> {
        if !e.uses_var(self.name) {
            return Some(());
        }
        match e {
            Expr::Var(_) => t.every(m),
            Expr::Neg(a) => self.modulo(a, m, t),
            Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => {
                self.modulo(a, m, t)?;
                self.modulo(b, m, t)
            }
            Expr::Bin(BinOp::Pow, a, k) if !k.uses_var(self.name) => self.modulo(a, m, t),
            Expr::Bin(BinOp::Pow, a, k) if !a.uses_var(self.name) => {
                // aᵏ は、k が大きい所で周期を持つ。k は 1 次式で、増えていくもの
                let far = self.far(k, t)?;
                let ([low, slope], [one]) = (far.up.as_slice(), far.down.as_slice()) else { return None };
                let (b, s) = (low.mul(Q::new(one.1, one.0)?)?.whole()?, slope.mul(Q::new(one.1, one.0)?)?.whole().filter(|s| *s > 0)?);
                let a = self.rest(a, 0, m)?;
                let (mut seen, mut p) = (std::collections::HashMap::new(), 1 % m);
                let (first, again) = loop {
                    let k = seen.len() as i128;
                    if let Some(first) = seen.insert(p, k) {
                        break (first, k);
                    }
                    (k < MOST).then_some(())?;
                    p = p * a % m;
                };
                t.start = t.start.max((first - b).div_euclid(s) + 1);
                t.every(again - first)
            }
            Expr::Call(Func::Floor, a) if a.len() == 1 => {
                let (top, c) = self.over(&a[0])?;
                self.modulo(top, c.checked_mul(m)?, t)
            }
            e => self.repeats(e, t),
        }
    }

    /// 条件の、調べ終わる番号
    fn tail(&self, f: &Formula, t: &mut Tail) -> Option<()> {
        match f {
            Formula::True | Formula::False => Some(()),
            Formula::Not(a) => self.tail(a, t),
            Formula::And(v) | Formula::Or(v) => v.iter().try_for_each(|g| self.tail(g, t)),
            Formula::Xor(a, b) | Formula::Iff(a, b) | Formula::Implies(a, b) | Formula::Nand(a, b) | Formula::Nor(a, b) => {
                self.tail(a, t)?;
                self.tail(b, t)
            }
            Formula::Chain(c) => (0..c.rels.len()).try_for_each(|k| self.pair(&c.exprs[k], &c.exprs[k + 1], t)),
            Formula::Ne(a, b) => self.pair(a, b, t),
            Formula::In(e, s) => {
                (!matches!(s, SetE::Numbers('ℤ' | 'ℕ')) || matches!(e, Expr::Var(v) if v == self.name)).then_some(())?;
                match s {
                    SetE::Numbers('ℤ' | 'ℕ' | 'ℚ' | 'ℝ') => self.pair(e, &Expr::Num(1.0), t),
                    SetE::Interval { lo, hi, .. } => [lo, hi].into_iter().filter(|b| b.infinity_sign().is_none()).try_for_each(|b| self.pair(e, b, t)),
                    SetE::Finite(v) => v.iter().try_for_each(|b| self.pair(e, b, t)),
                    SetE::Empty => Some(()),
                    SetE::Union(a, b) | SetE::Inter(a, b) | SetE::Diff(a, b) => [a, b].into_iter().try_for_each(|s| self.tail(&Formula::In(e.clone(), (**s).clone()), t)),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// 比べた 2 つの式の、大小が変わらなくなる番号と周期
    fn pair(&self, a: &Expr, b: &Expr, t: &mut Tail) -> Option<()> {
        let mut own = Tail { start: t.start, period: t.period };
        if self.repeats(a, &mut own).and_then(|()| self.repeats(b, &mut own)).is_some() {
            *t = own;
            return Some(());
        }
        let d = self.far(&crate::diff::sub(a.clone(), b.clone()), t)?;
        if !d.up.is_empty() {
            t.start = t.start.max(beyond(&d.up)?);
        }
        t.start = t.start.max(beyond(&d.down)?);
        Some(())
    }

    /// 番号 n での真偽（正確に）
    pub(super) fn holds(&self, f: &Formula, n: i128) -> Option<bool> {
        let cmp = |a: &Expr, r: Rel, b: &Expr| {
            let d = self.value(a, n)?.add(self.value(b, n)?.neg())?.0;
            Some(match r {
                Rel::Eq => d == 0,
                Rel::Lt => d < 0,
                Rel::Le => d <= 0,
                Rel::Gt => d > 0,
                Rel::Ge => d >= 0,
            })
        };
        Some(match f {
            Formula::True => true,
            Formula::False => false,
            Formula::Not(a) => !self.holds(a, n)?,
            // 範囲の外の番号で値の無い式は、見なくてよい（1 ≤ k ∧ 2^{k-1} …）
            Formula::And(v) => {
                let got: Vec<Option<bool>> = v.iter().map(|g| self.holds(g, n)).collect();
                if got.contains(&Some(false)) { false } else { got.into_iter().collect::<Option<Vec<_>>>().map(|_| true)? }
            }
            Formula::Or(v) => {
                let got: Vec<Option<bool>> = v.iter().map(|g| self.holds(g, n)).collect();
                if got.contains(&Some(true)) { true } else { got.into_iter().collect::<Option<Vec<_>>>().map(|_| false)? }
            }
            Formula::Xor(a, b) => self.holds(a, n)? != self.holds(b, n)?,
            Formula::Iff(a, b) => self.holds(a, n)? == self.holds(b, n)?,
            Formula::Implies(a, b) => match self.holds(a, n) {
                Some(false) => true,
                Some(true) => self.holds(b, n)?,
                None => self.holds(b, n).filter(|t| *t)?,
            },
            Formula::Nand(a, b) => !(self.holds(a, n)? && self.holds(b, n)?),
            Formula::Nor(a, b) => !(self.holds(a, n)? || self.holds(b, n)?),
            Formula::Chain(Chain { exprs, rels, .. }) => {
                for (k, r) in rels.iter().enumerate() {
                    if !cmp(&exprs[k], *r, &exprs[k + 1])? {
                        return Some(false);
                    }
                }
                true
            }
            Formula::Ne(a, b) => !cmp(a, Rel::Eq, b)?,
            Formula::In(e, s) => match s {
                SetE::Numbers('ℤ') => self.value(e, n)?.1 == 1,
                SetE::Numbers('ℕ') => self.value(e, n)?.whole().is_some_and(|v| v >= 1),
                SetE::Numbers('ℚ' | 'ℝ') => true,
                SetE::Interval { lo, hi, lo_open, hi_open } => {
                    (lo.infinity_sign().is_some() || cmp(lo, if *lo_open { Rel::Lt } else { Rel::Le }, e)?) && (hi.infinity_sign().is_some() || cmp(e, if *hi_open { Rel::Lt } else { Rel::Le }, hi)?)
                }
                SetE::Finite(v) => {
                    let got = v.iter().map(|b| cmp(e, Rel::Eq, b)).collect::<Option<Vec<_>>>()?;
                    got.contains(&true)
                }
                SetE::Empty => false,
                SetE::Union(a, b) => self.holds(&Formula::In(e.clone(), (**a).clone()), n)? || self.holds(&Formula::In(e.clone(), (**b).clone()), n)?,
                SetE::Inter(a, b) => self.holds(&Formula::In(e.clone(), (**a).clone()), n)? && self.holds(&Formula::In(e.clone(), (**b).clone()), n)?,
                SetE::Diff(a, b) => self.holds(&Formula::In(e.clone(), (**a).clone()), n)? && !self.holds(&Formula::In(e.clone(), (**b).clone()), n)?,
                _ => return None,
            },
            _ => return None,
        })
    }
}

impl Tail {
    fn every(&mut self, m: i128) -> Option<()> {
        self.period = (self.period / gcd(self.period, m)).checked_mul(m).filter(|p| *p <= MOST)?;
        Some(())
    }
}

/// 数の字句の正確な値（整数と、短い小数だけ）
pub(super) fn number(v: f64) -> Option<Q> {
    if !v.is_finite() || v.abs() >= 9e15 {
        return None;
    }
    if v.fract() == 0.0 {
        return Some(Q(v as i128, 1));
    }
    let text = format!("{v}");
    let (whole, part) = text.split_once('.')?;
    // 丸めた数（桁の多い小数）は、式の値と比べない
    if text.contains('e') || part.len() > 9 {
        return None;
    }
    Q::new(format!("{whole}{part}").parse().ok()?, 10i128.pow(part.len() as u32))
}

/// 整数 1 つの条件を調べた結果
struct Scan {
    /// 条件に合う番号のうち、小さい方の終わり・大きい方の終わり（None は、その向きに限りが無い）
    least: Option<i128>,
    greatest: Option<i128>,
    /// 合う番号の数（2 で止める）と、合わない番号があるか
    hits: usize,
    misses: bool,
    /// 0 に近い、合う番号と合わない番号
    hit: Option<i128>,
    miss: Option<i128>,
}

/// `natural` なら 1 以上の整数、ほかは整数の全体で、条件 `f` を残らず調べる
fn scan(name: &str, natural: bool, f: &Formula, params: &Params) -> Option<Scan> {
    let mut out = Scan { least: None, greatest: None, hits: 0, misses: false, hit: None, miss: None };
    let (mut below, mut above) = (false, false);
    let nearer = |old: Option<i128>, n: i128| if old.is_none_or(|o| n.abs() < o.abs()) { Some(n) } else { old };
    for way in if natural { &[1][..] } else { &[1, -1][..] } {
        let r = Reader { name, params, way: *way };
        let mut t = Tail { start: 1, period: 1 };
        r.tail(f, &mut t)?;
        let last = t.start.checked_add(t.period).filter(|n| *n <= MOST)?;
        for k in i128::from(natural || *way < 0)..last {
            let n = way * k;
            if r.holds(f, n)? {
                out.hits += 1;
                out.hit = nearer(out.hit, n);
                out.least = Some(out.least.map_or(n, |m| m.min(n)));
                out.greatest = Some(out.greatest.map_or(n, |m| m.max(n)));
                if k >= t.start {
                    if *way > 0 { above = true } else { below = true }
                }
            } else {
                out.misses = true;
                out.miss = nearer(out.miss, n);
            }
        }
    }
    if out.hits > 0 {
        out.least = out.least.filter(|_| !below);
        out.greatest = out.greatest.filter(|_| !above);
    }
    if above || below {
        out.hits = out.hits.max(2);
    }
    Some(out)
}

/// 整数の範囲の、自然数か・ほかの条件（文字は `var`）
fn whole_range(range: &SetE, var: &str, params: &Params, depth: usize) -> Option<(bool, Formula)> {
    match range {
        SetE::Numbers('ℕ') => Some((true, Formula::True)),
        SetE::Numbers('ℤ') => Some((false, Formula::True)),
        SetE::Named(n) if depth < 8 => whole_range(&crate::expand::set_def(n)?, var, params, depth + 1),
        SetE::Inter(a, b) => {
            let (own, other) = match (whole_range(a, var, params, depth + 1), whole_range(b, var, params, depth + 1)) {
                (Some(p), _) => (p, b),
                (None, Some(p)) => (p, a),
                _ => return None,
            };
            Some((own.0, Formula::And(vec![own.1, Formula::In(Expr::Var(var.into()), (**other).clone())])))
        }
        SetE::Builder { point: Expr::Var(v), cond } => {
            let mut parts = Vec::new();
            crate::relation::conjuncts(cond, &mut parts);
            let at = parts.iter().position(|p| matches!(p, Formula::In(Expr::Var(n), _) if n == v))?;
            let Formula::In(_, base) = parts.remove(at) else { return None };
            // 並べた整数の集合から選ぶものも、整数の条件
            let (natural, first) = match &base {
                SetE::Finite(items) if items.iter().all(|e| matches!(e, Expr::Num(v) if v.fract() == 0.0) || matches!(e, Expr::Neg(a) if matches!(**a, Expr::Num(v) if v.fract() == 0.0))) => {
                    (false, Formula::In(Expr::Var(var.into()), base.clone()))
                }
                s => whole_range(s, var, params, depth + 1)?,
            };
            let rest = Formula::And(parts);
            let mut used = Vec::new();
            rest.collect_vars(&mut used);
            if v != var && used.iter().any(|n| n == var) {
                return None;
            }
            let rest = crate::logic::substitute(&rest, &|n: &str| (n == v).then(|| Expr::Var(var.into())));
            Some((natural, Formula::And(vec![first, rest])))
        }
        _ => None,
    }
}

/// 文字の残らない式の、分数のままの値（分子と分母）
pub(super) fn exact(e: &Expr, params: &Params) -> Option<(i128, i128)> {
    let r = Reader { name: "", params, way: 1 };
    r.value(e, 0).map(|q| (q.0, q.1))
}

/// 番号で周期を持つ整数の式の、番号 `from` から先（`both` なら負の番号も）の値の全部（小さい順）と、周期
pub(crate) fn orbit(e: &Expr, name: &str, from: i128, both: bool, params: &Params) -> Option<(Vec<i128>, i128)> {
    let mut found = std::collections::BTreeSet::new();
    let mut period = 1;
    for way in if both { &[1, -1][..] } else { &[1] } {
        let r = Reader { name, params, way: *way };
        let mut t = Tail { start: from, period: 1 };
        r.repeats(e, &mut t)?;
        if t.start + t.period - from > MOST {
            return None;
        }
        for n in from..t.start + t.period {
            found.insert(r.value(e, way * n)?.whole()?);
        }
        period = t.period;
    }
    Some((found.into_iter().collect(), period))
}

/// 番号で並べた整数の集合 $\{3^k\bmod7\mid k\in\mathbb N\}$ を、値を書き並べた集合に。番号が限りなくあるときは、式が周期を持つと分かるものだけ
pub(crate) fn listed_image(s: &SetE, params: &Params) -> Option<SetE> {
    let SetE::Builder { point, cond } = s else { return None };
    let Formula::In(Expr::Var(k), range) = &**cond else { return None };
    if matches!(point, Expr::Var(_) | Expr::Tuple(_)) || !point.uses_var(k) {
        return None;
    }
    let mut names = Vec::new();
    point.collect_vars(&mut names);
    if names.iter().any(|n| n != k && !params.contains_key(n)) {
        return None;
    }
    let values: Vec<i128> = match super::recurring::first(Some(range)) {
        Some(from) => orbit(point, k, i128::from(from), false, params)?.0,
        None if *range == SetE::Numbers('ℤ') => orbit(point, k, 0, true, params)?.0,
        None => {
            let r = Reader { name: k, params, way: 1 };
            let mut v = super::each::members(range, params)?.into_iter().map(|n| r.value(point, i128::from(n))?.whole()).collect::<Option<Vec<_>>>()?;
            v.sort_unstable();
            v.dedup();
            v
        }
    };
    if values.is_empty() || values.len() > 2_000 || values.iter().any(|v| v.abs() >= 1 << 53) {
        return None;
    }
    crate::expand::note_params(&names.iter().filter(|n| *n != k).cloned().collect::<Vec<_>>());
    Some(SetE::Finite(values.into_iter().map(|v| if v < 0 { Expr::Neg(Box::new(Expr::Num(-v as f64))) } else { Expr::Num(v as f64) }).collect()))
}

/// 素数の全体 ℙ（自分で決めた名前でなければ）
fn all_primes(s: &SetE) -> bool {
    matches!(s, SetE::Named(n) if matches!(n.as_str(), "vec_P" | "bb_P") && crate::expand::set_def(n).is_none())
}

/// 素数を動かす文 $\forall p\in\mathbb P\,(p>3\Rightarrow24\mid p^2-1)$ の真偽と、例・反例の素数。
/// 番号 $t$ から先の答えが周期 $m$ でくり返すなら、$t+m$ までの素数を 1 つずつ見て、その先は $m$ と互いに素な余りの類だけを見ればよい
/// （$m$ と互いに素でない素数は $m$ 以下。互いに素な類には、素数が限りなくある — ディリクレの定理）
fn over_primes(exists: bool, var: &str, body: &Formula, params: &Params) -> Option<(bool, Option<i128>)> {
    let prime = |n: i128| i64::try_from(n).is_ok_and(crate::functions::is_prime);
    let r = Reader { name: var, params, way: 1 };
    let mut t = Tail { start: 1, period: 1 };
    r.tail(body, &mut t)?;
    let last = t.start.checked_add(t.period).filter(|n| *n <= MOST)?;
    for n in (2..last).filter(|n| prime(*n)) {
        if r.holds(body, n)? == exists {
            return Some((exists, Some(n)));
        }
    }
    for k in (t.start..last).filter(|k| gcd(*k, t.period) == 1) {
        if r.holds(body, k)? == exists {
            // 類の中のいちばん小さい素数（見つからなくても、あることは分かっている）
            return Some((exists, (1..10_000).filter_map(|j| k.checked_add(j * t.period)).find(|n| prime(*n))));
        }
    }
    Some((!exists, None))
}

/// 整数を 1 つ動かす文の真偽と、例・反例
pub(super) fn decide(f: &Formula, params: &Params) -> Option<(bool, Vec<(String, String)>)> {
    // 自分で決めた関数（指標 $\chi(n)=\left(\frac n7\right)$ など）は開いてから
    match &super::induction::unfolded(f) {
        Formula::Not(a) => decide(a, params).map(|(t, shown)| (!t, shown)),
        Formula::Quant { exists, var, range: Some(range), body } if all_primes(range) => {
            let (truth, at) = over_primes(*exists, var, body, params)?;
            Some((truth, at.map(|n| vec![(var.clone(), format!("= {n}"))]).unwrap_or_default()))
        }
        Formula::Quant { exists, var, range: Some(range), body } => {
            let (natural, own) = whole_range(range, var, params, 0)?;
            let all = if *exists { Formula::And(vec![own, (**body).clone()]) } else { Formula::Implies(Box::new(own), body.clone()) };
            let s = scan(var, natural, &all, params)?;
            let (truth, shown) = if *exists { (s.hits > 0, s.hit) } else { (!s.misses, s.miss) };
            Some((truth, shown.map(|n| vec![(var.clone(), format!("= {n}"))]).unwrap_or_default()))
        }
        _ => None,
    }
}

/// 余りの入った整数の集合の最小・最大の元を、点の並びとして（`up` なら最大。限りが無ければ `Err`）。読めなければ None
pub(crate) fn end_point(s: &SetE, up: bool, params: &Params) -> Option<Result<Vec<Vec<f64>>, ()>> {
    match ends(s, params)? {
        Ends::Empty => Some(Ok(Vec::new())),
        Ends::Whole { least, greatest } => Some(if up { greatest } else { least }.map(|v| vec![vec![v]]).ok_or(())),
    }
}

/// 整数の集合 $\{n\in\mathbb N\mid\cdots\}$ の、最小・最大の元
enum Ends {
    Empty,
    /// その向きの終わりの元（None は、限りが無い）
    Whole { least: Option<f64>, greatest: Option<f64> },
}

fn ends(s: &SetE, params: &Params) -> Option<Ends> {
    let named = if let SetE::Named(n) = s { crate::expand::set_def(n) } else { None };
    let SetE::Builder { point: Expr::Var(v), cond } = named.as_ref().unwrap_or(s) else { return None };
    let mut parts = Vec::new();
    crate::relation::conjuncts(cond, &mut parts);
    let own = |p: &Formula, c: char| matches!(p, Formula::In(Expr::Var(n), SetE::Numbers(d)) if n == v && *d == c);
    let natural = parts.iter().any(|p| own(p, 'ℕ'));
    if !natural && !parts.iter().any(|p| own(p, 'ℤ')) {
        return None;
    }
    // 余りの無い条件は、今までの道で
    let modular = std::cell::Cell::new(false);
    cond.rewrite_exprs(&|e| {
        modular.set(modular.get() || matches!(e, Expr::Call(Func::Mod | Func::Gcd, _)));
        None
    });
    if !modular.get() {
        return None;
    }
    let mut used = Vec::new();
    cond.collect_vars(&mut used);
    let s = scan(v, natural, cond, params)?;
    used.retain(|n| n != v && params.contains_key(n));
    crate::expand::note_params(&used);
    // 倍精度でそのまま表せる大きさ
    let end = |n: Option<i128>| n.map(|n| n as f64);
    Some(if s.hits == 0 { Ends::Empty } else { Ends::Whole { least: end(s.least), greatest: end(s.greatest) } })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn truth(text: &str) -> Option<bool> {
        let f = crate::parser::parse_formula(text, &[]).unwrap_or_else(|e| panic!("{text}: {}", e.message));
        decide(&f, &Params::new()).map(|d| d.0)
    }

    #[test]
    fn one_whole_letter_is_settled_by_its_period() {
        for (text, want) in [
            ("@forall(n∈ℕ) 13∣27^(n)-1", true),
            ("@forall(n∈ℕ) 13∣28^(n)-1", false),
            ("@forall(n∈ℤ) (13∣n∧5∣n)⇔65∣n", true),
            ("@forall(n∈ℤ) (6∣n∧4∣n)⇔24∣n", false),
            ("@exists(k∈ℕ) mod(22^(k)-1,8)=0", false),
            ("@exists(k∈ℕ) mod(3^(k)-1,1000)=0", true),
            // 2ⁿ mod 24 は 2, 4, 8, 16, 8, 16, …（前の部分が 2 つ）
            ("@exists(n∈ℕ) n>2∧mod(2^(n),24)=4", false),
            ("@exists(n∈ℕ) mod(2^(n),24)=4", true),
            ("@forall(n∈ℕ) mod(n,2)=0⇒(-1)^(n)=1", true),
            ("@forall(n∈ℤ) mod(floor((n)/(2)),3)=0⇒mod(n,6)<=1", true),
            ("@forall(n∈ℤ) mod(floor((n)/(2)),3)=0⇒mod(n,6)<1", false),
            // 大小は、根の外で変わらない
            ("@exists(n∈ℤ) n^(2)<50∧mod(n,8)=1", true),
            ("@exists(n∈ℤ) n^(2)<49∧mod(n,8)=7∧n>0", false),
            ("@exists(n∈ℤ) n^(2)<=49∧mod(n,8)=7∧n>0", true),
            ("@exists(n∈ℤ) abs(n+20)<3∧mod(n,7)=0", true),
            ("@exists(n∈ℤ) abs(n+17)<3∧mod(n,7)=0", false),
        ] {
            assert_eq!(truth(text), Some(want), "{text}");
        }
        // 0 で割る番号のある条件・法に番号のある条件は、答えない
        for text in ["@forall(n∈ℤ) (n+1)/n>0", "@forall(n∈ℕ) mod(12,n)=0"] {
            assert_eq!(truth(text), None, "{text}");
        }
    }
}
