//! 指数関数と三角関数の積の和（減衰する振動とそのエネルギーなど）の符号を、振幅と平均の比べ合いで決める。
//!
//! 式を $\sum_k t^{n}e^{\alpha t}(b\cos\omega t+c\sin\omega t)$ の形に正確に開く（積は和に直す。係数・$\alpha$・$\omega$ は分数か、$\pi$ の分数倍の和）。
//! $t^ne^{\alpha t}$ でくくった組ごとに、$n$ が偶数で、平均 $a$（$\omega=0$ の係数）が振幅の和 $\sum_\omega\sqrt{b_\omega^2+c_\omega^2}$ より小さくなければ、
//! その組はどの $t$ でも 0 以上。全部の組がそうなら式も 0 以上。1 つの振動が 0 にちょうど接すれば、$>0$ は偽。
//! ほかの決められない式は None。

use crate::eval::Params;
use crate::exact::num::{rat_of_literal, Rat};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr, Formula, Rel, SetE};
use std::collections::BTreeMap;

/// 開いた形の項の数の上限
const TERMS: usize = 160;
/// 開く累乗の上限
const POWER: f64 = 8.0;

/// $\pi$ の多項式（係数は分数。0 の項は持たない）
#[derive(Clone, Default, PartialEq, Eq, PartialOrd, Ord, Debug)]
struct Coef(BTreeMap<u32, Rat>);

impl Coef {
    fn rational(r: Rat) -> Coef {
        Coef(if r == Rat::ZERO { BTreeMap::new() } else { BTreeMap::from([(0, r)]) })
    }

    fn zero(&self) -> bool {
        self.0.is_empty()
    }

    fn add(&self, o: &Coef) -> Coef {
        let mut out = self.0.clone();
        for (k, v) in &o.0 {
            let sum = out.remove(k).unwrap_or(Rat::ZERO) + v.clone();
            if sum != Rat::ZERO {
                out.insert(*k, sum);
            }
        }
        Coef(out)
    }

    fn times(&self, o: &Coef) -> Coef {
        let mut out = Coef::default();
        for (a, x) in &self.0 {
            for (b, y) in &o.0 {
                out = out.add(&Coef(BTreeMap::from([(a + b, x.clone() * y.clone())])));
            }
        }
        out
    }

    fn scaled(&self, r: &Rat) -> Coef {
        self.times(&Coef::rational(r.clone()))
    }

    fn neg(&self) -> Coef {
        self.scaled(&-Rat::ONE)
    }

    fn value(&self) -> f64 {
        self.0.iter().map(|(k, r)| r.to_f64().value() * std::f64::consts::PI.powi(*k as i32)).sum()
    }

    /// 符号。0 に近すぎて小数では分からなければ None
    fn sign(&self) -> Option<i32> {
        if let Some(r) = self.0.get(&0).filter(|_| self.0.len() == 1) {
            return Some(crate::exact::num::sign(r));
        }
        let size: f64 = self.0.iter().map(|(k, r)| r.to_f64().value().abs() * std::f64::consts::PI.powi(*k as i32)).sum();
        let v = self.value();
        if self.zero() {
            Some(0)
        } else {
            (v.abs() > 1e-9 * size && v.is_finite()).then(|| if v > 0.0 { 1 } else { -1 })
        }
    }
}

/// $t^n e^{\alpha t}$
type Front = (u32, Coef);
/// $\omega$（0 以上）と、$\sin$ のほうか
type Wave = (Coef, bool);

#[derive(Clone, Default, Debug)]
struct Sum(BTreeMap<(Front, Wave), Coef>);

impl Sum {
    fn one(front: Front, wave: Wave, c: Coef) -> Option<Sum> {
        let mut s = Sum::default();
        s.put(front, wave, c)?;
        Some(s)
    }

    fn constant(c: Coef) -> Sum {
        Sum(if c.zero() { BTreeMap::new() } else { BTreeMap::from([(((0, Coef::default()), (Coef::default(), false)), c)]) })
    }

    /// 項を足す（$\omega<0$ は $\omega>0$ に直す）
    fn put(&mut self, front: Front, (freq, sine): Wave, c: Coef) -> Option<()> {
        let sign = freq.sign()?;
        if c.zero() || sine && sign == 0 {
            return Some(());
        }
        let (freq, c) = if sign < 0 { (freq.neg(), if sine { c.neg() } else { c }) } else { (freq, c) };
        let key = (front, (freq, sine));
        let sum = self.0.remove(&key).unwrap_or_default().add(&c);
        if !sum.zero() {
            self.0.insert(key, sum);
        }
        (self.0.len() <= TERMS).then_some(())
    }

    fn add(mut self, o: Sum, r: &Rat) -> Option<Sum> {
        for ((f, w), c) in o.0 {
            self.put(f, w, c.scaled(r))?;
        }
        Some(self)
    }

    fn times(&self, o: &Sum) -> Option<Sum> {
        let half = Rat::ONE / Rat::from(2);
        let mut out = Sum::default();
        for (((n, a), (p, s)), c) in &self.0 {
            for (((m, b), (q, t)), d) in &o.0 {
                let front = (n + m, a.add(b));
                let c = c.times(d).scaled(&half);
                let (sum, gap) = (p.add(q), p.add(&q.neg()));
                match (s, t) {
                    (false, false) => {
                        out.put(front.clone(), (gap, false), c.clone())?;
                        out.put(front, (sum, false), c)?;
                    }
                    (true, true) => {
                        out.put(front.clone(), (gap, false), c.clone())?;
                        out.put(front, (sum, false), c.neg())?;
                    }
                    (true, false) => {
                        out.put(front.clone(), (sum, true), c.clone())?;
                        out.put(front, (gap, true), c)?;
                    }
                    (false, true) => {
                        out.put(front.clone(), (sum, true), c.clone())?;
                        out.put(front, (gap, true), c.neg())?;
                    }
                }
            }
        }
        Some(out)
    }

    /// $\alpha t$ の $\alpha$
    fn slope(&self) -> Option<Coef> {
        match self.0.iter().collect::<Vec<_>>().as_slice() {
            [] => Some(Coef::default()),
            [(((1, a), (w, false)), c)] if a.zero() && w.zero() => Some((*c).clone()),
            _ => None,
        }
    }

    /// 1 つの項 $c\,e^{\alpha t}$（$c$ は 0 でない分数）の逆数
    fn inverse(&self) -> Option<Sum> {
        let [(((0, a), (w, false)), c)] = self.0.iter().collect::<Vec<_>>()[..] else { return None };
        let r = c.0.get(&0).filter(|_| c.0.len() == 1 && w.zero())?;
        Sum::one((0, a.neg()), (Coef::default(), false), Coef::rational(Rat::ONE / r.clone()))
    }

    fn read(e: &Expr, t: &str) -> Option<Sum> {
        let go = |e: &Expr| Sum::read(e, t);
        let wave = |a: &[Expr], sine: bool| {
            let [a] = a else { return None };
            Sum::one((0, Coef::default()), (go(a)?.slope()?, sine), Coef::rational(Rat::ONE))
        };
        let grown = |a: &Expr| Sum::one((0, go(a)?.slope()?), (Coef::default(), false), Coef::rational(Rat::ONE));
        match e {
            Expr::Num(v) if !crate::expand::unsure_number(*v) => Some(Sum::constant(Coef::rational(rat_of_literal(*v)?))),
            Expr::Const(Constant::Pi) => Some(Sum::constant(Coef(BTreeMap::from([(1, Rat::ONE)])))),
            Expr::Var(v) if v == t => Sum::one((1, Coef::default()), (Coef::default(), false), Coef::rational(Rat::ONE)),
            Expr::Neg(a) => Sum::default().add(go(a)?, &-Rat::ONE),
            Expr::Bin(BinOp::Add, a, b) => go(a)?.add(go(b)?, &Rat::ONE),
            Expr::Bin(BinOp::Sub, a, b) => go(a)?.add(go(b)?, &-Rat::ONE),
            Expr::Bin(BinOp::Mul, a, b) => go(a)?.times(&go(b)?),
            Expr::Bin(BinOp::Div, a, b) => go(a)?.times(&go(b)?.inverse()?),
            Expr::Bin(BinOp::Pow, a, k) => match (&**a, &**k) {
                (Expr::Const(Constant::E), k) => grown(k),
                (Expr::Call(Func::Exp, one), k) if one.as_slice() == [Expr::Num(1.0)] => grown(k),
                (a, Expr::Num(k)) if (0.0..=POWER).contains(k) && k.fract() == 0.0 => {
                    let base = go(a)?;
                    (0..*k as usize).try_fold(Sum::constant(Coef::rational(Rat::ONE)), |p, _| p.times(&base))
                }
                _ => None,
            },
            Expr::Call(Func::Exp, a) if a.len() == 1 => grown(&a[0]),
            // 導関数に残る ln e
            Expr::Call(Func::Ln, a) if matches!(a.as_slice(), [Expr::Const(Constant::E)]) => Some(Sum::constant(Coef::rational(Rat::ONE))),
            Expr::Call(Func::Sin, a) => wave(a, true),
            Expr::Call(Func::Cos, a) => wave(a, false),
            _ => None,
        }
    }

    /// $e^{\alpha t}(a+b\cos\omega t+c\sin\omega t)$ で、振幅と平均がちょうど等しい（0 に接する）か
    fn touches(&self) -> bool {
        let mut fronts: Vec<&Front> = self.0.keys().map(|(f, _)| f).collect();
        let mut freqs: Vec<&Coef> = self.0.keys().map(|(_, (w, _))| w).filter(|w| !w.zero()).collect();
        fronts.dedup();
        freqs.dedup();
        let part = |w: &Coef, sine: bool| self.0.iter().find(|((_, (v, s)), _)| v == w && *s == sine).map_or_else(Coef::default, |(_, c)| c.clone());
        let (&[(0, _)], &[w]) = (&fronts[..], &freqs[..]) else { return false };
        let (a, b, c) = (part(&Coef::default(), false), part(w, false), part(w, true));
        a.times(&a) == b.times(&b).add(&c.times(&c))
    }

    /// どの $t$ でも 0 以上か（`strict`: 0 より大きいか）。分からなければ false
    fn above(&self, strict: bool) -> bool {
        let mut groups: BTreeMap<&Front, BTreeMap<&Coef, (Coef, Coef)>> = BTreeMap::new();
        for ((front, (freq, sine)), c) in &self.0 {
            let at = groups.entry(front).or_default().entry(freq).or_default();
            *(if *sine { &mut at.1 } else { &mut at.0 }) = c.clone();
        }
        let mut over = false;
        for ((n, _), waves) in groups {
            let mean = waves.iter().find(|(w, _)| w.zero()).map_or_else(Coef::default, |(_, c)| c.0.clone());
            let squares: Vec<Coef> = waves.iter().filter(|(w, _)| !w.zero()).map(|(_, (b, c))| b.times(b).add(&c.times(c))).collect();
            let gap = match squares.as_slice() {
                [] => mean.sign(),
                // 振幅が 1 つなら、2 乗どうしを正確に比べる
                [one] => match mean.sign() {
                    Some(1) => mean.times(&mean).add(&one.neg()).sign(),
                    _ => None,
                },
                many => {
                    let (m, r) = (mean.value(), many.iter().map(|s| s.value().sqrt()).sum::<f64>());
                    (m > r * (1.0 + 1e-9)).then_some(1)
                }
            };
            match gap {
                Some(g) if n % 2 == 0 && g >= 0 => over |= g > 0 && *n == 0,
                _ => return false,
            }
        }
        over || !strict
    }
}

/// $\forall t$ の下の等式・不等式 1 つ（か、つないだもの）が、どの $t$ でも成り立つか。分からなければ None
pub(super) fn decide(f: &Formula, params: &Params) -> Option<bool> {
    let Formula::Quant { exists: false, var, range, body } = f else { return None };
    if !matches!(range.as_deref(), None | Some(SetE::Numbers('ℝ') | SetE::Interval { .. })) {
        return None;
    }
    let Formula::Chain(c) = &**body else { return None };
    let sides: Vec<Sum> = c.exprs.iter().map(|e| Sum::read(&crate::expand::expand(e, params).ok()?, var)).collect::<Option<_>>()?;
    let gaps: Vec<(Rel, Sum)> = c
        .rels
        .iter()
        .zip(sides.windows(2))
        .map(|(r, w)| {
            let (low, high) = if matches!(r, Rel::Gt | Rel::Ge) { (&w[1], &w[0]) } else { (&w[0], &w[1]) };
            Some((*r, high.clone().add(low.clone(), &-Rat::ONE)?))
        })
        .collect::<Option<_>>()?;
    let strict = |r: &Rel| matches!(r, Rel::Lt | Rel::Gt);
    // 0 に接する式は、数直線の全体では 0 になる点がある
    if !matches!(range.as_deref(), Some(SetE::Interval { .. })) && gaps.iter().any(|(r, d)| strict(r) && d.touches()) {
        return Some(false);
    }
    gaps.iter().all(|(r, d)| if *r == Rel::Eq { d.0.is_empty() } else { d.above(strict(r)) }).then_some(true)
}
