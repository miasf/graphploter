//! 指数・三角関数の方程式の解の全体と、等差に並ぶ点の比べ（$\{z\in\mathbb C\mid e^z=1\}=\{2\pi in\mid n\in\mathbb Z\}$・$\{x\mid\sin x=0\}=\{\pi n\mid n\in\mathbb Z\}$）。
//!
//! 方程式が $w=e^{\alpha z}$ の分数式なら、解は $w$ の解 $w_k\ne0$ ごとの $\frac{\operatorname{Log}w_k}\alpha+Pm$（$P=\frac{2\pi i}\alpha$、$m\in\mathbb Z$）で全部。
//! 見えている範囲の点を並べずに、1 周期の中の点を比べる。
//!
//! - 真: 並んだ点が 1 周期の分だけ厳密に解で、周期も厳密に合い、数えた解の全体がその点のどれかに重なるとき
//! - 偽: 重ならない点が（丸めよりはっきり）あるとき。その点を書く
//! - どちらとも言えなければ None（今までの道へ）

use std::f64::consts::TAU;

use super::{add, decimal, nice, polynomial_roots, product, trimmed, union_text, C, ZERO};
use crate::eval::{Params, Program};
use crate::functions::Func;
use crate::logic::conjuncts;
use crate::parser::{BinOp, Constant, Expr, Formula, Rel, SetE};

/// 1 周期の中で調べる点の数の上限
const ROUND: usize = 48;
/// $w$ の次数の上限
const POWER: i64 = 60;

/// 方程式の解の集合
struct Zeros {
    z: String,
    d: Expr,
    real: bool,
}

/// 点の列 $g(n)$（$n\in\mathbb Z$）
struct Steps {
    n: String,
    g: Expr,
    start: C,
    step: C,
}

/// 包含 A ⊆ B が決まれば、その真偽と、偽なら A にあって B に無い点の文
pub(crate) fn subset(a: &SetE, b: &SetE, params: &Params) -> Option<(bool, Option<String>)> {
    if let (Some(z), Some(s)) = (zeros(a, 0), steps(b, 0, params)) {
        return Wave::new(&z, params)?.inside(&s);
    }
    let (z, s) = (zeros(b, 0)?, steps(a, 0, params)?);
    Wave::new(&z, params)?.holds_at(&s)
}

fn zeros(s: &SetE, depth: usize) -> Option<Zeros> {
    match s {
        SetE::Named(n) if depth < super::super::DEPTH => zeros(&crate::expand::set_def_written(n)?, depth + 1),
        SetE::Builder { point: Expr::Var(z), cond } => {
            let (mut real, mut d) = (true, None);
            for f in conjuncts(cond) {
                match f {
                    Formula::In(Expr::Var(n), SetE::Numbers(k @ ('ℂ' | 'ℝ'))) if n == z => real = *k == 'ℝ',
                    Formula::Chain(c) if d.is_none() && c.exprs.len() == 2 && c.rels == [Rel::Eq] => {
                        d = Some(Expr::Bin(BinOp::Sub, Box::new(c.exprs[0].clone()), Box::new(c.exprs[1].clone())));
                    }
                    _ => return None,
                }
            }
            d.filter(|d| d.uses_var(z)).map(|d| Zeros { z: z.clone(), d, real })
        }
        _ => None,
    }
}

fn steps(s: &SetE, depth: usize, params: &Params) -> Option<Vec<Steps>> {
    match s {
        SetE::Named(n) if depth < super::super::DEPTH => steps(&crate::expand::set_def_written(n)?, depth + 1, params),
        SetE::Union(a, b) => {
            let mut v = steps(a, depth, params)?;
            v.extend(steps(b, depth, params)?);
            Some(v)
        }
        SetE::Builder { point, cond } => {
            let Formula::In(Expr::Var(n), SetE::Numbers('ℤ')) = &**cond else { return None };
            let g = crate::expand::expand(point, params).ok()?;
            let (step, start) = affine(&g, n, params)?;
            (step.norm() > 1e-9).then(|| vec![Steps { n: n.clone(), g, start, step }])
        }
        _ => None,
    }
}

fn number(v: f64) -> Expr {
    if v < 0.0 { Expr::Neg(Box::new(Expr::Num(-v))) } else { Expr::Num(v) }
}

fn complex(z: C) -> Expr {
    let i = Expr::Bin(BinOp::Mul, Box::new(Expr::Const(Constant::I)), Box::new(number(z.im)));
    Expr::Bin(BinOp::Add, Box::new(number(z.re)), Box::new(i))
}

fn put(e: &Expr, name: &str, v: &Expr) -> Expr {
    e.substitute(&|n: &str| (n == name).then(|| v.clone()))
}

fn constant(e: &Expr, params: &Params) -> Option<C> {
    let p = Program::compile_with(e, &[], params).ok()?;
    crate::expand::note_params(p.used_params());
    let mut out = [ZERO];
    p.eval_batch(&[], &mut out);
    Some(out[0]).filter(|v| v.re.is_finite() && v.im.is_finite())
}

/// `name` の 1 次式の (傾き, 定数)
fn affine(e: &Expr, name: &str, params: &Params) -> Option<(C, C)> {
    if !e.uses_var(name) {
        return Some((ZERO, constant(e, params)?));
    }
    let go = |e: &Expr| affine(e, name, params);
    match e {
        Expr::Var(_) => Some((C::new(1.0, 0.0), ZERO)),
        Expr::Neg(a) => go(a).map(|(a, b)| (-a, -b)),
        Expr::Bin(BinOp::Add, a, b) => go(a).zip(go(b)).map(|(p, q)| (p.0 + q.0, p.1 + q.1)),
        Expr::Bin(BinOp::Sub, a, b) => go(a).zip(go(b)).map(|(p, q)| (p.0 - q.0, p.1 - q.1)),
        Expr::Bin(BinOp::Mul, a, b) if !a.uses_var(name) => go(b).zip(constant(a, params)).map(|(p, k)| (p.0 * k, p.1 * k)),
        Expr::Bin(BinOp::Mul, a, b) if !b.uses_var(name) => go(a).zip(constant(b, params)).map(|(p, k)| (p.0 * k, p.1 * k)),
        Expr::Bin(BinOp::Div, a, b) if !b.uses_var(name) => go(a).zip(constant(b, params)).map(|(p, k)| (p.0 / k, p.1 / k)),
        _ => None,
    }
}

/// 指数か三角関数の、`(指数にする式, i を掛けるか)`
fn exponent(e: &Expr) -> Option<(&Expr, bool)> {
    match e {
        Expr::Call(Func::Exp | Func::Sinh | Func::Cosh | Func::Tanh, v) if v.len() == 1 => Some((&v[0], false)),
        Expr::Call(Func::Sin | Func::Cos | Func::Tan, v) if v.len() == 1 => Some((&v[0], true)),
        Expr::Bin(BinOp::Pow, a, b) if matches!(**a, Expr::Const(Constant::E)) => Some((b, false)),
        _ => None,
    }
}

fn near_whole(v: C, eps: f64) -> bool {
    v.im.abs() <= eps && (v.re - v.re.round()).abs() <= eps
}

pub(super) struct Wave<'a> {
    z: &'a str,
    d: Expr,
    real: bool,
    /// 指数・三角関数の中の式（$i$ を掛けたものも）
    inner: Vec<Expr>,
    base: C,
    /// 1 周期の中の解
    roots: Vec<C>,
    period: C,
    params: &'a Params,
}

impl<'a> Wave<'a> {
    /// 指数・三角関数の分数式の方程式 $d(z)=0$ の、1 周期の中の解と周期
    pub(super) fn of(z: &str, d: Expr, params: &Params) -> Option<(Vec<C>, C)> {
        let s = Zeros { z: z.to_string(), d, real: false };
        let w = Wave::new(&s, params)?;
        Some((w.roots, w.period))
    }

    fn new(s: &'a Zeros, params: &'a Params) -> Option<Wave<'a>> {
        let d = crate::expand::expand(&s.d, params).ok()?;
        let mut w = Wave { z: &s.z, d, real: s.real, inner: Vec::new(), base: ZERO, roots: Vec::new(), period: ZERO, params };
        let mut slopes: Vec<C> = Vec::new();
        w.collect(&w.d.clone(), &mut slopes)?;
        // どの傾きも base の整数倍
        let least = slopes.iter().copied().min_by(|a, b| a.norm().total_cmp(&b.norm()))?;
        let parts = (1..=12).find(|k| slopes.iter().all(|c| near_whole(c / least * f64::from(*k), 1e-10)))?;
        w.base = least / f64::from(parts);
        w.period = C::new(0.0, TAU) / w.base;
        let (p, q) = w.fraction(&w.d)?;
        let p = trimmed(p);
        if p.len() <= 1 {
            return None;
        }
        let pole = |v: C| {
            let (mut sum, mut size, mut power) = (ZERO, 0.0, C::new(1.0, 0.0));
            for c in &q {
                sum += c * power;
                size += (c * power).norm();
                power *= v;
            }
            sum.norm() <= 1e-9 * size
        };
        let top = p.iter().map(|c| c.norm()).fold(0.0, f64::max);
        let p: Vec<C> = p.iter().map(|c| if c.norm() <= 1e-13 * top { ZERO } else { *c }).collect();
        w.roots = polynomial_roots(&p)?.into_iter().filter(|v| v.norm() > 0.0 && !pole(*v)).map(|v| v.ln() / w.base).collect();
        if w.real {
            // 実数の解だけ: 周期が実数のときだけ、同じ間隔で並ぶ
            if w.period.im.abs() > 1e-12 * w.period.norm() {
                return None;
            }
            w.period.im = 0.0;
            if w.roots.iter().any(|v| v.im.abs() > 1e-7 && v.im.abs() < 1e-4) {
                return None;
            }
            w.roots.retain(|v| v.im.abs() <= 1e-7);
            w.roots.iter_mut().for_each(|v| v.im = 0.0);
        }
        Some(w)
    }

    /// 指数・三角関数の中が z の 1 次式で、その外に z が無いことを確かめ、傾きを集める
    fn collect(&mut self, e: &Expr, slopes: &mut Vec<C>) -> Option<()> {
        if !e.uses_var(self.z) {
            return Some(());
        }
        if let Some((arg, turn)) = exponent(e) {
            let (a, _) = affine(arg, self.z, self.params)?;
            if a.norm() < 1e-9 {
                return None;
            }
            let i = Expr::Const(Constant::I);
            self.inner.push(if turn { Expr::Bin(BinOp::Mul, Box::new(i), Box::new(arg.clone())) } else { arg.clone() });
            slopes.push(if turn { a * C::new(0.0, 1.0) } else { a });
            return Some(());
        }
        match e {
            Expr::Neg(a) => self.collect(a, slopes),
            Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div, a, b) => {
                self.collect(a, slopes)?;
                self.collect(b, slopes)
            }
            Expr::Bin(BinOp::Pow, a, b) if !b.uses_var(self.z) => self.collect(a, slopes),
            _ => None,
        }
    }

    /// $w=e^{\text{base}\cdot z}$ の分数式の (分子, 分母)
    fn fraction(&self, e: &Expr) -> Option<(Vec<C>, Vec<C>)> {
        let one = || vec![C::new(1.0, 0.0)];
        if !e.uses_var(self.z) {
            return Some((vec![constant(e, self.params)?], one()));
        }
        let sum = |(p, q): (Vec<C>, Vec<C>), (r, s): (Vec<C>, Vec<C>), sign: f64| {
            let r: Vec<C> = r.iter().map(|c| c * sign).collect();
            if q == s { (add(&p, &r), q) } else { (add(&product(&p, &s), &product(&r, &q)), product(&q, &s)) }
        };
        let ok = |(p, q): (Vec<C>, Vec<C>)| (p.len() <= POWER as usize && q.len() <= POWER as usize).then_some((p, q));
        if let Some((arg, turn)) = exponent(e) {
            let (a, b) = affine(arg, self.z, self.params)?;
            let turn = if turn { C::new(0.0, 1.0) } else { C::new(1.0, 0.0) };
            let k = (a * turn / self.base).re.round() as i64;
            if k.abs() > POWER {
                return None;
            }
            let wave = |k: i64, c: C| {
                let mut v = vec![ZERO; k.unsigned_abs() as usize + 1];
                *v.last_mut()? = C::new(1.0, 0.0);
                Some(if k >= 0 { (v.iter().map(|x| x * c).collect(), one()) } else { (vec![c], v) })
            };
            let (up, down) = (wave(k, (b * turn).exp())?, wave(-k, (-b * turn).exp())?);
            let over = |(p, q): (Vec<C>, Vec<C>), c: C| (p.iter().map(|x| x / c).collect::<Vec<C>>(), q);
            let ratio = |c: C| {
                let ((p, q), (r, s)) = (sum(up.clone(), down.clone(), -1.0), sum(up.clone(), down.clone(), 1.0));
                over((product(&p, &s), product(&q, &r)), c)
            };
            return ok(match e {
                Expr::Call(Func::Sin, _) => over(sum(up, down, -1.0), C::new(0.0, 2.0)),
                Expr::Call(Func::Cos | Func::Cosh, _) => over(sum(up, down, 1.0), C::new(2.0, 0.0)),
                Expr::Call(Func::Sinh, _) => over(sum(up, down, -1.0), C::new(2.0, 0.0)),
                Expr::Call(Func::Tan, _) => ratio(C::new(0.0, 1.0)),
                Expr::Call(Func::Tanh, _) => ratio(C::new(1.0, 0.0)),
                _ => up,
            });
        }
        match e {
            Expr::Neg(a) => self.fraction(a).map(|(p, q)| (p.iter().map(|c| -c).collect(), q)),
            Expr::Bin(BinOp::Add, a, b) => ok(sum(self.fraction(a)?, self.fraction(b)?, 1.0)),
            Expr::Bin(BinOp::Sub, a, b) => ok(sum(self.fraction(a)?, self.fraction(b)?, -1.0)),
            Expr::Bin(BinOp::Mul, a, b) => {
                let ((p, q), (r, s)) = (self.fraction(a)?, self.fraction(b)?);
                ok((product(&p, &r), product(&q, &s)))
            }
            Expr::Bin(BinOp::Div, a, b) => {
                let ((p, q), (r, s)) = (self.fraction(a)?, self.fraction(b)?);
                ok((product(&p, &s), product(&q, &r)))
            }
            Expr::Bin(BinOp::Pow, a, b) => {
                let n = constant(b, self.params)?;
                if n.im != 0.0 || n.re.fract() != 0.0 || !(1.0..=12.0).contains(&n.re) {
                    return None;
                }
                let base = self.fraction(a)?;
                let mut out = (one(), one());
                for _ in 0..n.re as usize {
                    out = ok((product(&out.0, &base.0), product(&out.1, &base.1)))?;
                }
                Some(out)
            }
            _ => None,
        }
    }

    /// 点が解か: Some(true) は厳密に、Some(false) は値がはっきり 0 でないとき
    fn is_zero(&self, at: &Expr, z: C) -> Option<bool> {
        if self.real && z.im.abs() > 1e-9 {
            return Some(false);
        }
        match constant(&put(&self.d, self.z, &complex(z)), self.params) {
            Some(v) if v.norm() <= 1e-6 => crate::belongs::is_exact_zero(&put(&self.d, self.z, at), self.params).then_some(true),
            // 値の無い所（$\tan\frac\pi2$）も、解でない
            _ => Some(false),
        }
    }

    /// 点の列が `turns` 個で 1 周期に戻ることが、厳密に言えるか
    fn returns(&self, s: &Steps, turns: usize) -> bool {
        let at = |n: usize| put(&s.g, &s.n, &Expr::Num(n as f64));
        self.inner.iter().all(|e| {
            let moved = Expr::Bin(BinOp::Sub, Box::new(put(e, self.z, &at(turns))), Box::new(put(e, self.z, &at(0))));
            let once = Expr::Bin(BinOp::Sub, Box::new(Expr::Call(Func::Exp, vec![moved])), Box::new(Expr::Num(1.0)));
            crate::belongs::is_exact_zero(&once, self.params)
        })
    }

    /// 点の列の全部が解か
    fn holds_at(&self, all: &[Steps]) -> Option<(bool, Option<String>)> {
        let mut sure = true;
        for s in all {
            let turns = (1..=ROUND).find(|k| near_whole(s.step * *k as f64 / self.period, 1e-9));
            // 0 に近い番号から
            let count = turns.unwrap_or(ROUND) as i64;
            for k in 0..count {
                let n = if k % 2 == 1 { (k + 1) / 2 } else { -k / 2 };
                let z = s.start + s.step * n as f64;
                match self.is_zero(&put(&s.g, &s.n, &number(n as f64)), z) {
                    Some(true) => {}
                    Some(false) => return Some((false, Some(named(z)))),
                    None => sure = false,
                }
            }
            sure &= turns.is_some_and(|t| self.returns(s, t));
        }
        sure.then_some((true, None))
    }

    /// 解の全体が、点の列のどれかにあるか
    fn inside(&self, all: &[Steps]) -> Option<(bool, Option<String>)> {
        let rounds = (1..=ROUND).find(|k| all.iter().all(|s| near_whole(self.period * *k as f64 / s.step, 1e-9)))?;
        let mut sure = true;
        let mut lost: Option<C> = None;
        for root in &self.roots {
            for m in 0..rounds as i64 {
                let m = m - rounds as i64 / 2;
                let z = root + self.period * m as f64;
                let n = |s: &Steps| (z - s.start) / s.step;
                match all.iter().find(|s| near_whole(n(s), 1e-6)) {
                    Some(s) => {
                        let at = put(&s.g, &s.n, &number(n(s).re.round()));
                        sure &= self.is_zero(&at, s.start + s.step * n(s).re.round()) == Some(true);
                    }
                    None if all.iter().any(|s| near_whole(n(s), 1e-4)) => return None,
                    None => {
                        if lost.is_none_or(|l| z.norm() < l.norm() - 1e-9) {
                            lost = Some(z);
                        }
                    }
                }
            }
        }
        if let Some(z) = lost {
            return Some((false, Some(named(z))));
        }
        // 解の列が 1 周期で戻ること（戻る数は、列ごとに違ってよい）
        sure &= all.iter().all(|s| {
            let turns = (self.period * rounds as f64 / s.step).re.round().abs() as usize;
            self.returns(s, turns)
        });
        sure.then_some((true, None))
    }
}

/// 点の文（$\pi$・分数で書けなければ小数）
fn named(z: C) -> String {
    let z = super::tidy(z);
    match (nice(z.re), nice(z.im)) {
        (Some(a), Some(b)) => union_text(&a.text, &b.text),
        _ => decimal(z),
    }
}
