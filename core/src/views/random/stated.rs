//! 乱数の行 $\forall x\in\mathbb R\ F_X(x)=\int_{-\infty}^xf_X(t)\,dt$・$E[X]=\sum_kkP(X=k)$・$\forall a>0\ P(X\ge a)\le\frac{E[X]}a$ を、
//! 乱数の無い文に開いて、文の判定（[`crate::judge`]）で真偽を決める [`decided`]。
//!
//! # 開き方
//!
//! 確率・平均・分散・密度・分布関数を、分布の**定義の式**（分数の母数のままの密度・確率関数・裾の式）に置き換える。値を f64 で計算しない。
//!
//! - 値が有限個の乱数は、値の組を全部並べた分数の和
//! - 1 次式の条件は、乱数 1 つの範囲の条件に。独立な乱数の和は、同じ分布の族で閉じるもの（正規・ポアソン・二項・ガンマなど）を 1 つの分布に
//! - 平均は、独立なものどうしの積に分けてから、密度の積分・確率関数の和
//!
//! # 場合の分かれる所
//!
//! 密度・確率は、値の範囲の外で 0 なので、文字の値で式が変わる。文字の動く範囲を覚えておき（[`Page::env`]）、余裕の式の符号がその範囲で
//! 決まるかを判定に問う（[`Page::settle`]）。決まらなければ、境目の値で範囲（∀・∃・積分・和）を分けて、初めから開き直す。
//! 終わったときには場合分けが残らないので、後の判定は、ふつうの式の等式・不等式になる。
//!
//! どこかで開けなければ `None`（今までの道の答えのまま）。標本は使わない

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, HashMap};

use super::expect::{atoms_of, nodes};
use super::*;
use crate::exact::num::{Int, Rat};
use crate::judge::literal::written as fraction;
use crate::parser::{Chain, Formula, Rel, SetE};

/// 並べる値の組・和の項・分けた範囲の数の目安
const GROUPS: usize = 20_000;
const LISTED: i64 = 400;
const PARTS: usize = 80;
/// 二項分布・超幾何分布を、値の並びとして扱う回数
const TRIALS: f64 = 60.0;

const OPS: [&str; 12] = ["prob", "mean", "var", "cov", "Cov", "corr", "std", "pdf", "pdfgiven", "pdfwithin", "meangiven", "vargiven"];

fn small(v: i64) -> Expr {
    if v < 0 { Expr::Neg(Box::new(num(-v as f64))) } else { num(v as f64) }
}

/// f64 の母数を、書いた分数に（分母 1000 までの分数が、ちょうどその f64 になるとき）
fn exactly(v: f64) -> Option<Rat> {
    if !v.is_finite() || v.abs() > 1e9 {
        return None;
    }
    (1..=1000i64).find(|q| (v * *q as f64).round() / *q as f64 == v).map(|q| Rat::from((v * q as f64).round() as i64) / Rat::from(q))
}

fn sign(r: &Rat) -> i32 {
    crate::exact::num::sign(r)
}

fn whole(r: &Rat) -> Option<i64> {
    crate::exact::num::as_int(r).and_then(|k| i64::try_from(k).ok())
}

fn e_to(up: Expr) -> Expr {
    bin(BinOp::Pow, Expr::Const(Constant::E), up)
}

fn minus(e: Expr) -> Expr {
    match e {
        Expr::Neg(a) => *a,
        Expr::Num(v) if v == 0.0 => num(0.0),
        e => Expr::Neg(Box::new(e)),
    }
}

fn is(e: &Expr, v: f64) -> bool {
    matches!(e, Expr::Num(x) if *x == v)
}

fn plus(a: Expr, b: Expr) -> Expr {
    if is(&a, 0.0) { b } else if is(&b, 0.0) { a } else { add(a, b) }
}

fn times(a: Expr, b: Expr) -> Expr {
    if is(&a, 0.0) || is(&b, 0.0) {
        num(0.0)
    } else if is(&a, 1.0) {
        b
    } else if is(&b, 1.0) {
        a
    } else {
        mul(a, b)
    }
}

fn over(a: Expr, b: Expr) -> Expr {
    if is(&b, 1.0) || is(&a, 0.0) { a } else { div(a, b) }
}

fn power(a: Expr, k: Expr) -> Expr {
    if is(&k, 0.0) { num(1.0) } else if is(&k, 1.0) { a } else { bin(BinOp::Pow, a, k) }
}

fn square(e: Expr) -> Expr {
    power(e, num(2.0))
}

/// $c+\sum a_iv_i$（係数は分数）
#[derive(Clone, PartialEq, Debug)]
struct Line {
    c: Rat,
    at: BTreeMap<String, Rat>,
}

impl Line {
    fn number(c: Rat) -> Line {
        Line { c, at: BTreeMap::new() }
    }

    fn plus(&self, o: &Line, k: &Rat) -> Line {
        let mut out = self.clone();
        out.c = &out.c + &(&o.c * k);
        for (v, a) in &o.at {
            let s = out.at.get(v).cloned().unwrap_or(Rat::ZERO) + a * k;
            if s.is_zero() { out.at.remove(v) } else { out.at.insert(v.clone(), s) };
        }
        out
    }

    fn times(&self, k: &Rat) -> Line {
        Line::number(Rat::ZERO).plus(self, k)
    }

    fn expr(&self) -> Expr {
        let mut out = if self.c.is_zero() && !self.at.is_empty() { None } else { Some(fraction(&self.c)) };
        for (v, a) in &self.at {
            let size = if sign(a) < 0 { -a.clone() } else { a.clone() };
            let t = times(fraction(&size), Expr::Var(v.clone()));
            out = Some(match out {
                None if sign(a) < 0 => minus(t),
                None => t,
                Some(o) if sign(a) < 0 => sub(o, t),
                Some(o) => add(o, t),
            });
        }
        out.unwrap_or(num(0.0))
    }
}

/// 値の決まる・範囲のある分布 1 つ
enum Law {
    /// 値と確率（値が有限個）
    Finite(Vec<(Rat, Rat)>),
    /// 整数の値 `lo` から先。確率と、裾 $P(X\ge k)$（$k\ge$ `lo`）
    Count { lo: i64, mass: Box<dyn Fn(&Expr) -> Expr>, tail: Option<Box<dyn Fn(&Expr) -> Expr>>, mean: Rat, var: Rat },
    /// 続いた値。端は数（None は無限）。裾 $P(X>v)$（端の中の v）
    Smooth { lo: Option<Rat>, hi: Option<Rat>, density: Box<dyn Fn(&Expr) -> Expr>, tail: Option<Box<dyn Fn(&Expr) -> Expr>>, mean: Option<(Rat, Rat)> },
}

fn choose(n: u32, k: u32) -> Rat {
    Rat::from((0..k).fold(Int::ONE, |c, t| c * Int::from(n - t) / Int::from(t + 1)))
}

/// 分布の族と、分数の母数
#[derive(Clone, PartialEq, Debug)]
enum Family {
    Normal(Rat, Rat),
    Uniform(Rat, Rat),
    /// 形と尺度の逆数（指数分布は形 1）
    Gamma(Rat, Rat),
    Beta(Rat, Rat),
    Cauchy(Rat, Rat),
    Binomial(u32, Rat),
    Poisson(Rat),
    /// r 回当たるまでの回数
    Waits(u32, Rat),
    Hyper(u32, u32, u32),
    Listed(Vec<(Rat, Rat)>),
}

fn family(node: &Expr) -> Option<Family> {
    if let Some((d, _)) = law_of_node(node) {
        let r = exactly;
        let count = |v: f64| (v.fract() == 0.0 && (0.0..=1e6).contains(&v)).then_some(v as u32);
        return Some(match d {
            Dist::Normal { mean, var } if var > 0.0 => Family::Normal(r(mean)?, r(var)?),
            Dist::Uniform { a, b } => Family::Uniform(r(a)?, r(b)?),
            Dist::Exp { rate } => Family::Gamma(Rat::ONE, r(rate)?),
            Dist::Gamma { k, theta } => Family::Gamma(r(k)?, Rat::ONE / r(theta).filter(|t| !t.is_zero())?),
            Dist::Beta { a, b } => Family::Beta(r(a)?, r(b)?),
            Dist::Cauchy { at, width } => Family::Cauchy(r(at)?, r(width)?),
            Dist::Binomial { n, p } => Family::Binomial(count(n)?, r(p)?),
            Dist::Poisson { rate } => Family::Poisson(r(rate)?),
            Dist::NegBinomial { r: times, p } => Family::Waits(count(times).filter(|t| *t >= 1)?, r(p).filter(|p| !p.is_zero())?),
            Dist::Hypergeometric { total, marked, drawn } => Family::Hyper(count(total)?, count(marked)?, count(drawn)?),
            _ => return None,
        });
    }
    // 表の乱数（有限個の値）
    let Expr::Call(_, args) = node else { return None };
    if args[0] != num(FROM_TABLE as f64) {
        return None;
    }
    let atoms = atoms_of(node)?;
    let list: Vec<(Rat, Rat)> = atoms.iter().map(|(v, p)| Some((exactly(*v)?, exactly(*p)?))).collect::<Option<_>>()?;
    (list.iter().fold(Rat::ZERO, |s, a| s + &a.1) == Rat::ONE).then_some(Family::Listed(list))
}

impl Family {
    /// 独立な 2 つの和が、同じ族で閉じるもの
    fn sum(&self, o: &Family) -> Option<Family> {
        Some(match (self, o) {
            (Family::Normal(m, v), Family::Normal(n, w)) => Family::Normal(m + n, v + w),
            (Family::Gamma(k, b), Family::Gamma(l, c)) if b == c => Family::Gamma(k + l, b.clone()),
            (Family::Cauchy(m, g), Family::Cauchy(n, h)) => Family::Cauchy(m + n, g + h),
            (Family::Poisson(a), Family::Poisson(b)) => Family::Poisson(a + b),
            (Family::Binomial(n, p), Family::Binomial(m, q)) if p == q => Family::Binomial(n + m, p.clone()),
            (Family::Waits(r, p), Family::Waits(s, q)) if p == q => Family::Waits(r + s, p.clone()),
            _ => return None,
        })
    }

    /// c 倍（続いた値の分布だけ）
    fn scaled(&self, c: &Rat) -> Option<Family> {
        let size = if sign(c) < 0 { -c.clone() } else { c.clone() };
        Some(match self {
            f if *c == Rat::ONE => f.clone(),
            Family::Normal(m, v) => Family::Normal(m * c, v * c * c),
            Family::Cauchy(m, g) => Family::Cauchy(m * c, g * &size),
            Family::Gamma(k, b) if sign(c) > 0 => Family::Gamma(k.clone(), b / c),
            Family::Uniform(a, b) if sign(c) > 0 => Family::Uniform(a * c, b * c),
            Family::Uniform(a, b) if sign(c) < 0 => Family::Uniform(b * c, a * c),
            _ => return None,
        })
    }

    fn law(&self) -> Option<Law> {
        let f = fraction;
        let one = || Rat::ONE;
        Some(match self.clone() {
            Family::Listed(v) => Law::Finite(v),
            Family::Binomial(n, p) if f64::from(n) <= TRIALS => {
                let q = one() - &p;
                Law::Finite((0..=n).map(|k| (Rat::from(k), choose(n, k) * p.pow(k as isize) * q.pow((n - k) as isize))).collect())
            }
            Family::Hyper(total, marked, drawn) if drawn <= marked.max(1) * 1000 && f64::from(drawn) <= TRIALS && total >= marked && total >= drawn => {
                let all = choose(total, drawn);
                let first = (marked + drawn).saturating_sub(total);
                Law::Finite((first..=drawn.min(marked)).map(|k| (Rat::from(k), choose(marked, k) * choose(total - marked, drawn - k) / &all)).collect())
            }
            Family::Poisson(rate) => {
                let l = f(&rate);
                Law::Count {
                    lo: 0,
                    mass: Box::new(move |k| over(times(power(l.clone(), k.clone()), e_to(minus(l.clone()))), call(Func::Gamma, vec![add(k.clone(), num(1.0))]))),
                    tail: None,
                    mean: rate.clone(),
                    var: rate,
                }
            }
            Family::Waits(r, p) => {
                let q = one() - &p;
                let (mean, var) = (Rat::from(r) / &p, Rat::from(r) * &q / (&p * &p));
                let (p, q) = (f(&p), f(&q));
                let base = q.clone();
                Law::Count {
                    lo: i64::from(r),
                    mass: Box::new(move |k| {
                        let miss = power(q.clone(), sub(k.clone(), num(f64::from(r))));
                        let ways = if r == 1 { num(1.0) } else { call(Func::NCr, vec![sub(k.clone(), num(1.0)), num(f64::from(r - 1))]) };
                        times(ways, times(power(p.clone(), num(f64::from(r))), miss))
                    }),
                    // 1 回目に当たるまで: k − 1 回続けて外れる
                    tail: (r == 1).then(|| Box::new(move |k: &Expr| power(base.clone(), sub(k.clone(), num(1.0)))) as Box<dyn Fn(&Expr) -> Expr>),
                    mean,
                    var,
                }
            }
            Family::Normal(m, v) => {
                let (centre, twice) = (f(&m), f(&(&v * Rat::from(2))));
                let (c, t) = (centre.clone(), twice.clone());
                let off = move |x: &Expr, c: &Expr| if is(c, 0.0) { x.clone() } else { sub(x.clone(), c.clone()) };
                Law::Smooth {
                    lo: None,
                    hi: None,
                    density: Box::new(move |x| over(e_to(minus(div(square(off(x, &centre)), twice.clone()))), call(Func::Sqrt, vec![mul(twice.clone(), Expr::Const(Constant::Pi))]))),
                    tail: Some(Box::new(move |x| div(call(Func::Erfc, vec![div(off(x, &c), call(Func::Sqrt, vec![t.clone()]))]), num(2.0)))),
                    mean: Some((m, v)),
                }
            }
            Family::Uniform(a, b) => {
                let wide = &b - &a;
                (sign(&wide) > 0).then_some(())?;
                let (high, w) = (f(&b), f(&wide));
                let flat = over(num(1.0), w.clone());
                let mean = (&a + &b) / Rat::from(2);
                Law::Smooth {
                    lo: Some(a),
                    hi: Some(b),
                    density: Box::new(move |_| flat.clone()),
                    tail: Some(Box::new(move |x| over(sub(high.clone(), x.clone()), w.clone()))),
                    mean: Some((mean, &wide * &wide / Rat::from(12))),
                }
            }
            Family::Gamma(k, b) => {
                (sign(&k) > 0 && sign(&b) > 0).then_some(())?;
                let (shape, rate) = (f(&k), f(&b));
                let lead = over(power(rate.clone(), shape.clone()), if k == one() { num(1.0) } else { call(Func::Gamma, vec![shape]) });
                let less = f(&(&k - one()));
                let (r, l) = (rate.clone(), whole(&k).filter(|k| *k <= 12));
                let tail = l.map(|k| {
                    // 形が整数なら Σ_{j<k} (bx)^j/j! e^{−bx}
                    Box::new(move |x: &Expr| {
                        let u = times(r.clone(), x.clone());
                        let mut below = 1.0;
                        let mut total = num(1.0);
                        for j in 1..k {
                            below *= j as f64;
                            total = add(total, over(power(u.clone(), num(j as f64)), num(below)));
                        }
                        times(total, e_to(minus(u)))
                    }) as Box<dyn Fn(&Expr) -> Expr>
                });
                Law::Smooth {
                    lo: Some(Rat::ZERO),
                    hi: None,
                    density: Box::new(move |x| times(times(lead.clone(), power(x.clone(), less.clone())), e_to(minus(times(rate.clone(), x.clone()))))),
                    tail,
                    mean: Some((&k / &b, &k / (&b * &b))),
                }
            }
            Family::Beta(a, b) => {
                (sign(&a) > 0 && sign(&b) > 0).then_some(())?;
                let all = &a + &b;
                let g = |v: &Rat| call(Func::Gamma, vec![f(v)]);
                let lead = over(g(&all), times(g(&a), g(&b)));
                let (p, q) = (f(&(&a - one())), f(&(&b - one())));
                Law::Smooth {
                    lo: Some(Rat::ZERO),
                    hi: Some(one()),
                    density: Box::new(move |x| times(lead.clone(), times(power(x.clone(), p.clone()), power(sub(num(1.0), x.clone()), q.clone())))),
                    tail: None,
                    mean: Some((&a / &all, &a * &b / (&all * &all * (&all + one())))),
                }
            }
            Family::Cauchy(m, w) => {
                (sign(&w) > 0).then_some(())?;
                let (at, wide) = (f(&m), f(&w));
                let off = move |x: &Expr, at: &Expr| if is(at, 0.0) { x.clone() } else { sub(x.clone(), at.clone()) };
                let (a, g) = (at.clone(), wide.clone());
                Law::Smooth {
                    lo: None,
                    hi: None,
                    density: Box::new(move |x| div(wide.clone(), mul(Expr::Const(Constant::Pi), add(square(wide.clone()), square(off(x, &at)))))),
                    tail: Some(Box::new(move |x| sub(div(num(1.0), num(2.0)), div(call(Func::Atan, vec![over(off(x, &a), g.clone())]), Expr::Const(Constant::Pi))))),
                    mean: None,
                }
            }
            _ => return None,
        })
    }
}

/// 文字の動く範囲の、分けた 1 つ
#[derive(Clone, Debug)]
enum Part {
    /// 区間（端の式・端を含まないか）
    Run(Expr, Expr, bool, bool),
    /// 整数 `lo` から先（終わりの式）
    Whole(Option<i64>, Expr),
    At(Expr),
    /// 分けられない範囲
    Other(SetE),
}

struct Page<'a> {
    params: &'a Params,
    /// 動く文字と範囲（外側から）
    env: RefCell<Vec<(String, SetE)>>,
    /// 符号の決まらなかった余裕
    asked: RefCell<Vec<Line>>,
    kept: RefCell<HashMap<String, Option<bool>>>,
    left: Cell<usize>,
}

fn random_op(e: &Expr) -> bool {
    matches!(e, Expr::Op { op, .. } if OPS.contains(&op.as_str()))
}

/// 確率・平均・密度か、乱数そのものが入った式か
fn touched(e: &Expr) -> bool {
    let hit = Cell::new(false);
    e.rewrite(&|x| {
        hit.set(hit.get() || random_op(x));
        None
    });
    hit.get()
}

fn touches(f: &Formula) -> bool {
    let hit = Cell::new(false);
    f.rewrite_exprs(&|x| {
        hit.set(hit.get() || random_op(x));
        None
    });
    hit.get()
}

fn chain(a: Expr, r: Rel, b: Expr) -> Formula {
    Formula::Chain(Chain { exprs: vec![a, b], rels: vec![r], pos: vec![0; 2] })
}

fn quantified(exists: bool, var: &str, range: SetE, body: Formula) -> Formula {
    Formula::Quant { exists, var: var.into(), range: Some(Box::new(range)), body: Box::new(body) }
}

fn interval(lo: Expr, hi: Expr, a: bool, b: bool) -> SetE {
    let (a, b) = (a || lo.infinity_sign().is_some(), b || hi.infinity_sign().is_some());
    SetE::Interval { lo, hi, lo_open: a, hi_open: b }
}

impl<'a> Page<'a> {
    fn new(params: &'a Params) -> Page<'a> {
        Page { params, env: RefCell::default(), asked: RefCell::default(), kept: RefCell::default(), left: Cell::new(200_000) }
    }

    // ---- 文字の範囲と符号 ----

    fn line(&self, e: &Expr) -> Option<Line> {
        Some(match e {
            Expr::Num(v) => Line::number(exactly(*v)?),
            Expr::Var(v) => match self.params.get(v).filter(|_| !self.env.borrow().iter().any(|(n, _)| n == v)) {
                Some(c) => {
                    crate::expand::note_params(std::slice::from_ref(v));
                    Line::number((c.im == 0.0).then(|| exactly(c.re)).flatten()?)
                }
                None => Line { c: Rat::ZERO, at: [(v.clone(), Rat::ONE)].into_iter().collect_tree() },
            },
            Expr::Neg(a) => self.line(a)?.times(&-Rat::ONE),
            Expr::Bin(BinOp::Add, a, b) => self.line(a)?.plus(&self.line(b)?, &Rat::ONE),
            Expr::Bin(BinOp::Sub, a, b) => self.line(a)?.plus(&self.line(b)?, &-Rat::ONE),
            Expr::Bin(BinOp::Mul, a, b) => {
                let (a, b) = (self.line(a)?, self.line(b)?);
                if a.at.is_empty() { b.times(&a.c) } else if b.at.is_empty() { a.times(&b.c) } else { return None }
            }
            Expr::Bin(BinOp::Div, a, b) => {
                let (a, b) = (self.line(a)?, self.line(b)?);
                (b.at.is_empty() && !b.c.is_zero()).then(|| a.times(&(Rat::ONE / b.c)))?
            }
            Expr::Bin(BinOp::Pow, a, k) => {
                let (a, k) = (self.line(a)?, self.line(k)?);
                let k = k.at.is_empty().then(|| whole(&k.c)).flatten().filter(|k| k.abs() <= 64)?;
                (a.at.is_empty() && (k >= 0 || !a.c.is_zero())).then(|| Line::number(a.c.pow(k as isize)))?
            }
            _ => return None,
        })
    }

    /// $m\ge0$（`strict` なら $>0$）が、いまの範囲でいつも成り立つか（`Some(true)`）・いつも成り立たないか。どちらでもなければ、覚えて None
    fn settle(&self, m: &Line, strict: bool) -> Option<bool> {
        if m.at.is_empty() {
            return Some(if strict { sign(&m.c) > 0 } else { sign(&m.c) >= 0 });
        }
        let rel = if strict { Rel::Gt } else { Rel::Ge };
        let e = m.expr();
        let env = self.env.borrow().clone();
        let key = format!("{env:?}{m:?}{strict}");
        if let Some(old) = self.kept.borrow().get(&key) {
            if old.is_none() {
                self.asked.borrow_mut().push(m.clone());
            }
            return *old;
        }
        let all = |body: Formula| {
            let f = env.iter().rev().filter(|(n, _)| m.at.contains_key(n) || env.iter().any(|(_, s)| mentions_letter(s, n))).fold(body, |f, (n, s)| quantified(false, n, s.clone(), f));
            crate::expand::isolated(|| crate::judge::truth(&f, self.params)) == Some(true)
        };
        let out = if all(chain(e.clone(), rel, num(0.0))) {
            Some(true)
        } else if all(chain(e, if strict { Rel::Le } else { Rel::Lt }, num(0.0))) {
            Some(false)
        } else {
            None
        };
        self.kept.borrow_mut().insert(key, out);
        if out.is_none() {
            self.asked.borrow_mut().push(m.clone());
        }
        out
    }

    /// 整数の値だけを取る 1 次式か
    fn integral(&self, l: &Line) -> bool {
        let env = self.env.borrow();
        let own = |n: &String| env.iter().rev().find(|(m, _)| m == n).is_some_and(|(_, s)| matches!(s, SetE::Numbers('ℤ' | 'ℕ')) || matches!(s, SetE::Inter(a, _) if matches!(**a, SetE::Numbers('ℤ' | 'ℕ'))));
        whole(&l.c).is_some() && l.at.iter().all(|(n, a)| whole(a).is_some() && own(n))
    }

    fn within<T>(&self, var: &str, range: SetE, f: impl FnOnce() -> Option<T>) -> Option<T> {
        self.env.borrow_mut().push((var.into(), range));
        let out = f();
        self.env.borrow_mut().pop();
        out
    }

    /// 開けなかった余裕のうち、`var` の 1 次式のものの根
    fn cut(&self, var: &str) -> Option<Line> {
        let asked = self.asked.borrow();
        asked.iter().find_map(|m| {
            let a = m.at.get(var)?.clone();
            let mut rest = m.clone();
            rest.at.remove(var);
            Some(rest.times(&(-Rat::ONE / a)))
        })
    }

    /// 範囲 `first` を、場合の分かれ目で分けながら `open` で開く。1 つずつの範囲と、開いた中身
    fn parts<T>(&self, var: &str, first: Part, open: &dyn Fn(&Part) -> Option<T>) -> Option<Vec<(Part, T)>> {
        let mut out = Vec::new();
        let mut todo = vec![first];
        while let Some(p) = todo.pop() {
            self.left.set(self.left.get().checked_sub(1)?);
            if out.len() + todo.len() > PARTS {
                return None;
            }
            self.asked.borrow_mut().clear();
            if let Some(t) = open(&p) {
                out.push((p, t));
                continue;
            }
            let r = self.cut(var)?;
            // 分かれ目がこの範囲の中か（外側の文字で決まらなければ、外側を分けてもらう）
            self.asked.borrow_mut().clear();
            match &p {
                Part::Run(lo, hi, a, b) => {
                    let inside = |e: &Expr, up: bool| match e.infinity_sign() {
                        Some(_) => Some(true),
                        None => {
                            let l = self.line(e)?;
                            self.settle(&if up { l.plus(&r, &-Rat::ONE) } else { r.plus(&l, &-Rat::ONE) }, true)
                        }
                    };
                    let (low, high) = (inside(lo, false)?, inside(hi, true)?);
                    let at = r.expr();
                    // 端がちょうど分かれ目なら、端の点を外す
                    let same = |e: &Expr| self.line(e).is_some_and(|l| l == r);
                    if low && high {
                        todo.push(Part::Run(at.clone(), hi.clone(), true, *b));
                        todo.push(Part::At(at.clone()));
                        todo.push(Part::Run(lo.clone(), at, *a, true));
                    } else if !low && same(lo) && !a {
                        todo.push(Part::Run(lo.clone(), hi.clone(), true, *b));
                        todo.push(Part::At(at));
                    } else if !high && same(hi) && !b {
                        todo.push(Part::At(at));
                        todo.push(Part::Run(lo.clone(), hi.clone(), *a, true));
                    } else {
                        return None;
                    }
                }
                Part::Whole(lo, hi) => {
                    let at = r.at.is_empty().then(|| i64::try_from(r.c.ceil()).ok()).flatten()?;
                    match lo {
                        Some(lo) if at >= *lo && at - lo <= LISTED && hi.infinity_sign() == Some(1) => {
                            todo.push(Part::Whole(Some(at + 1), hi.clone()));
                            (*lo..=at).rev().for_each(|k| todo.push(Part::At(small(k))));
                        }
                        _ => return None,
                    }
                }
                _ => return None,
            }
        }
        Some(out)
    }

    fn range_of(&self, s: Option<&SetE>) -> Part {
        let far = |v: f64| num(v * INF);
        match s {
            None | Some(SetE::Numbers('ℝ')) => Part::Run(far(-1.0), far(1.0), true, true),
            Some(SetE::Interval { lo, hi, lo_open, hi_open }) => Part::Run(lo.clone(), hi.clone(), *lo_open, *hi_open),
            Some(SetE::Numbers('ℕ')) => Part::Whole(Some(1), far(1.0)),
            Some(SetE::Numbers('ℤ')) => Part::Whole(None, far(1.0)),
            Some(SetE::Inter(a, b)) => {
                let part = match (&**a, &**b) {
                    (SetE::Numbers(c @ ('ℤ' | 'ℕ')), SetE::Interval { lo, hi, lo_open, .. }) | (SetE::Interval { lo, hi, lo_open, .. }, SetE::Numbers(c @ ('ℤ' | 'ℕ'))) if hi.infinity_sign() == Some(1) => {
                        self.line(lo).filter(|l| l.at.is_empty()).and_then(|l| {
                            let from = i64::try_from(l.c.ceil()).ok()?;
                            let from = if *lo_open && whole(&l.c).is_some() { from + 1 } else { from };
                            Some(Part::Whole(Some(if *c == 'ℕ' { from.max(1) } else { from }), hi.clone()))
                        })
                    }
                    _ => None,
                };
                part.unwrap_or_else(|| Part::Other(SetE::Inter(a.clone(), b.clone())))
            }
            Some(s) => Part::Other(s.clone()),
        }
    }

    fn set_of(p: &Part) -> SetE {
        match p {
            Part::Run(lo, hi, a, b) => interval(lo.clone(), hi.clone(), *a, *b),
            Part::Whole(None, _) => SetE::Numbers('ℤ'),
            Part::Whole(Some(1), hi) if hi.infinity_sign() == Some(1) => SetE::Numbers('ℕ'),
            Part::Whole(Some(k), hi) => SetE::Inter(Box::new(SetE::Numbers('ℤ')), Box::new(interval(small(*k), hi.clone(), false, false))),
            Part::At(e) => SetE::Finite(vec![e.clone()]),
            Part::Other(s) => s.clone(),
        }
    }

    // ---- 文 ----

    fn formula(&self, f: &Formula) -> Option<Formula> {
        let bx = |f: &Formula| self.formula(f).map(Box::new);
        if !touches(f) {
            return Some(f.clone());
        }
        Some(match f {
            Formula::Chain(c) => Formula::Chain(Chain { exprs: c.exprs.iter().map(|e| self.expr(e)).collect::<Option<_>>()?, rels: c.rels.clone(), pos: c.pos.clone() }),
            Formula::Ne(a, b) => Formula::Ne(self.expr(a)?, self.expr(b)?),
            Formula::Not(a) => Formula::Not(bx(a)?),
            Formula::And(v) => Formula::And(v.iter().map(|g| self.formula(g)).collect::<Option<_>>()?),
            Formula::Or(v) => Formula::Or(v.iter().map(|g| self.formula(g)).collect::<Option<_>>()?),
            Formula::Implies(a, b) => Formula::Implies(bx(a)?, bx(b)?),
            Formula::Iff(a, b) => Formula::Iff(bx(a)?, bx(b)?),
            Formula::Quant { exists, var, range, body } => {
                let join = |v: Vec<Formula>| if *exists { Formula::Or(v) } else { Formula::And(v) };
                let put = |e: &Expr| crate::logic::substitute(body, &|n: &str| (n == var).then(|| e.clone()));
                // 並べた数は、1 つずつ入れる
                if let Some(v) = self.listed(range.as_deref()) {
                    self.left.set(self.left.get().checked_sub(v.len())?);
                    return Some(join(v.iter().map(|k| self.formula(&put(&small(*k)))).collect::<Option<_>>()?));
                }
                let open = |p: &Part| match p {
                    Part::At(e) => self.formula(&put(e)),
                    p => self.within(var, Self::set_of(p), || self.formula(body)),
                };
                let mut all: Vec<Formula> = self
                    .parts(var, self.range_of(range.as_deref()), &open)?
                    .into_iter()
                    .map(|(p, g)| if matches!(p, Part::At(_)) { g } else { quantified(*exists, var, Self::set_of(&p), g) })
                    .collect();
                if all.len() == 1 { all.remove(0) } else { join(all) }
            }
            _ => return None,
        })
    }

    /// 書き並べた整数
    fn listed(&self, s: Option<&SetE>) -> Option<Vec<i64>> {
        let end = |e: &Expr| self.line(e).filter(|l| l.at.is_empty()).and_then(|l| whole(&l.c));
        match s? {
            SetE::Finite(v) => v.iter().map(end).collect(),
            SetE::Inter(a, b) => match (&**a, &**b) {
                (SetE::Numbers(c @ ('ℤ' | 'ℕ')), SetE::Interval { lo, hi, lo_open, hi_open }) | (SetE::Interval { lo, hi, lo_open, hi_open }, SetE::Numbers(c @ ('ℤ' | 'ℕ'))) => {
                    let (lo, hi) = (end(lo)? + i64::from(*lo_open), end(hi)? - i64::from(*hi_open));
                    let lo = if *c == 'ℕ' { lo.max(1) } else { lo };
                    (hi - lo <= LISTED).then(|| (lo..=hi).collect())
                }
                _ => None,
            },
            _ => None,
        }
    }

    // ---- 式 ----

    /// 乱数の無い、同じ値の式
    fn expr(&self, e: &Expr) -> Option<Expr> {
        self.left.set(self.left.get().checked_sub(1)?);
        if !touched(e) {
            return Some(e.clone());
        }
        let go = |e: &Expr| self.expr(e);
        Some(match e {
            Expr::Neg(a) => minus(go(a)?),
            Expr::Bin(op, a, b) => {
                let (a, b) = (go(a)?, go(b)?);
                match op {
                    BinOp::Mul => times(a, b),
                    BinOp::Add => plus(a, b),
                    _ => bin(*op, a, b),
                }
            }
            Expr::Call(f, v) => call(*f, v.iter().map(go).collect::<Option<_>>()?),
            Expr::Binder { op, var, args, body } => return self.binder(op, var, args, body),
            Expr::Op { op, args } if OPS.contains(&op.as_str()) => return self.value(op, args),
            _ => return None,
        })
    }

    fn binder(&self, op: &str, var: &str, args: &[Expr], body: &Expr) -> Option<Expr> {
        let put = |e: &Expr| body.substitute(&|n: &str| (n == var).then(|| e.clone()));
        match (op, args) {
            ("sum", [lo, hi]) => {
                let from = self.line(lo).filter(|l| l.at.is_empty()).and_then(|l| whole(&l.c))?;
                if hi.infinity_sign() != Some(1) {
                    let last = self.line(hi)?;
                    if let Some(to) = last.at.is_empty().then(|| whole(&last.c)).flatten() {
                        if to - from > LISTED {
                            return None;
                        }
                        return (from..=to).try_fold(num(0.0), |s, k| Some(plus(s, self.expr(&put(&small(k)))?)));
                    }
                    // 端が文字の和は、番号の範囲のまま
                    let range = SetE::Inter(Box::new(SetE::Numbers('ℤ')), Box::new(interval(lo.clone(), hi.clone(), false, false)));
                    let inner = self.within(var, range, || self.expr(body))?;
                    return Some(Expr::Binder { op: "sum".into(), var: var.into(), args: args.to_vec(), body: Box::new(inner) });
                }
                if let Some(e) = self.swapped(var, from, body) {
                    return Some(e);
                }
                let open = |p: &Part| match p {
                    Part::At(e) => self.expr(&put(e)),
                    p => self.within(var, Self::set_of(p), || self.expr(body)),
                };
                self.parts(var, Part::Whole(Some(from), hi.clone()), &open)?.into_iter().try_fold(num(0.0), |s, (p, e)| {
                    Some(plus(s, match p {
                        Part::At(_) => e,
                        _ if is(&e, 0.0) => e,
                        Part::Whole(Some(k), hi) => Expr::Binder { op: "sum".into(), var: var.into(), args: vec![small(k), hi], body: Box::new(e) },
                        _ => return None,
                    }))
                })
            }
            ("int", [lo, hi]) => {
                // 端の向きが決まるときだけ
                if lo.infinity_sign().is_none() && hi.infinity_sign().is_none() && !self.settle(&self.line(hi)?.plus(&self.line(lo)?, &-Rat::ONE), false)? {
                    return None;
                }
                let open = |p: &Part| match p {
                    // 1 点の上の積分は 0
                    Part::At(_) => Some(num(0.0)),
                    p => self.within(var, Self::set_of(p), || self.expr(body)),
                };
                self.parts(var, Part::Run(lo.clone(), hi.clone(), true, true), &open)?.into_iter().try_fold(num(0.0), |s, (p, e)| {
                    Some(plus(s, match p {
                        _ if is(&e, 0.0) => e,
                        Part::Run(a, b, ..) => Expr::Binder { op: "int".into(), var: var.into(), args: vec![a, b], body: Box::new(e) },
                        _ => return None,
                    }))
                })
            }
            // 文字の範囲の内側の点での微分（端では、片側しか見ていない）
            ("diff", []) => {
                let open = matches!(self.env.borrow().iter().rev().find(|(n, _)| n == var), Some((_, SetE::Interval { lo, hi, lo_open, hi_open })) if (*lo_open || lo.infinity_sign().is_some()) && (*hi_open || hi.infinity_sign().is_some()));
                if !open {
                    return None;
                }
                let inner = self.expr(body)?;
                crate::diff::diff(&inner, var).ok()
            }
            _ => None,
        }
    }

    /// $\sum_{k=a}^\infty P(X\ge k)$ は、値ごとに番号を数えて $\sum_jP(X=j)\max(0,j-a+1)$（項が 0 以上なので、順序を変えてよい）
    fn swapped(&self, var: &str, from: i64, body: &Expr) -> Option<Expr> {
        let Expr::Op { op, args } = body else { return None };
        let [event] = args.as_slice() else { return None };
        if op != "prob" {
            return None;
        }
        let parts = self.inner(&[event])?;
        let list = events_of(&parts[0])?;
        let [(m, strict)] = list.as_slice() else { return None };
        let (l, at) = self.linear(m)?;
        let [(node, c)] = l.as_slice() else { return None };
        // X − k + d ≥ 0
        let mut rest = at.clone();
        let slope = rest.at.remove(var)?;
        if *c != Rat::ONE || slope != -Rat::ONE || !rest.at.is_empty() {
            return None;
        }
        let law = family(node)?.law()?;
        let Law::Count { lo, mass, .. } = law else { return None };
        // k ≤ X + d（strict なら <）
        let d = whole(&rest.c)? - i64::from(*strict);
        let j = self.fresh(&[]);
        // j + d ≥ a から先
        let first = lo.max(from - d);
        let count = add(Expr::Var(j.clone()), small(d - from + 1));
        Some(Expr::Binder { op: "sum".into(), var: j.clone(), args: vec![small(first), num(INF)], body: Box::new(times(mass(&Expr::Var(j)), count)) })
    }

    /// 使っていない文字
    fn fresh(&self, near: &[&Expr]) -> String {
        let env = self.env.borrow();
        ["v", "u", "w", "s", "q", "h"].into_iter().find(|n| !env.iter().any(|(m, _)| m == n) && !self.params.contains_key(*n) && !near.iter().any(|e| e.uses_var(n))).unwrap_or("v").to_string()
    }

    // ---- 確率・平均・密度 ----

    /// 中の確率・平均を開いてから、乱数を節に開いた式。数は分数に直す
    fn inner(&self, args: &[&Expr]) -> Option<Vec<Expr>> {
        let opened: Vec<Expr> = args.iter().map(|a| self.nested(a)).collect::<Option<_>>()?;
        let refs: Vec<&Expr> = opened.iter().collect();
        let defs = current_defs();
        inner(&mut Expander::new(&defs, self.params), &refs).ok()
    }

    fn nested(&self, e: &Expr) -> Option<Expr> {
        let failed = Cell::new(false);
        let opened = |x: &Expr| -> Option<Expr> {
            match x {
                // Y で決まる乱数 E[X ∣ Y] は、乱数のまま
                Expr::Op { op, .. } if op == "meangiven" || op == "vargiven" => Some(x.clone()),
                x if random_op(x) => Some(self.expr(x).unwrap_or_else(|| {
                    failed.set(true);
                    num(0.0)
                })),
                _ => None,
            }
        };
        let out = match e {
            Expr::Op { op, args } if op == "cases" => Expr::Op {
                op: op.clone(),
                args: args.iter().map(|a| match a {
                    Expr::Cond(f) => Expr::Cond(Box::new(f.rewrite_exprs(&opened))),
                    a => a.rewrite(&opened),
                }).collect(),
            },
            e => e.rewrite(&opened),
        };
        (!failed.get()).then_some(out)
    }

    /// 乱数の 1 次式を、節ごとの係数と、残りの文字の 1 次式に
    fn linear(&self, e: &Expr) -> Option<(Vec<(Expr, Rat)>, Line)> {
        if !random(e) {
            return Some((Vec::new(), self.line(e)?));
        }
        if is_draw(e) {
            return Some((vec![(e.clone(), Rat::ONE)], Line::number(Rat::ZERO)));
        }
        let scaled = |(v, l): (Vec<(Expr, Rat)>, Line), k: &Rat| (v.into_iter().map(|(n, c)| (n, c * k)).collect::<Vec<_>>(), l.times(k));
        match e {
            Expr::Neg(a) => Some(scaled(self.linear(a)?, &-Rat::ONE)),
            Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
                let k = if *op == BinOp::Add { Rat::ONE } else { -Rat::ONE };
                let ((mut v, l), (w, m)) = (self.linear(a)?, self.linear(b)?);
                for (n, c) in w {
                    match v.iter_mut().find(|t| t.0 == n) {
                        Some(t) => t.1 = &t.1 + &(c * &k),
                        None => v.push((n, c * &k)),
                    }
                }
                v.retain(|t| !t.1.is_zero());
                Some((v, l.plus(&m, &k)))
            }
            Expr::Bin(BinOp::Mul, a, b) => {
                let (c, x) = if random(a) { (b, a) } else { (a, b) };
                let c = self.line(c).filter(|l| l.at.is_empty())?.c;
                Some(scaled(self.linear(x)?, &c))
            }
            Expr::Bin(BinOp::Div, a, b) => {
                let c = self.line(b).filter(|l| l.at.is_empty() && !l.c.is_zero())?.c;
                Some(scaled(self.linear(a)?, &(Rat::ONE / c)))
            }
            _ => None,
        }
    }

    /// 1 次式 $\sum c_iX_i$ の分布（独立な節）
    fn combined(&self, v: &[(Expr, Rat)]) -> Option<Law> {
        let all: Vec<Family> = v.iter().map(|(n, c)| {
            let f = family(n)?;
            f.scaled(c).or_else(|| {
                let Law::Finite(a) = f.law()? else { return None };
                Some(Family::Listed(a.into_iter().map(|(x, p)| (x * c, p)).collect()))
            })
        }).collect::<Option<_>>()?;
        let (first, rest) = all.split_first()?;
        if let Some(one) = rest.iter().try_fold(first.clone(), |a, b| a.sum(b)) {
            if let Some(l) = one.law() {
                return Some(l);
            }
        }
        // 値が有限個どうしは、値の組を全部
        let mut out: BTreeMap<Rat, Rat> = [(Rat::ZERO, Rat::ONE)].into_iter().collect_tree();
        for f in &all {
            let Law::Finite(a) = f.law()? else { return None };
            let mut next: BTreeMap<Rat, Rat> = BTreeMap::new();
            for (x, p) in &out {
                for (y, q) in &a {
                    let e = next.entry(x + y).or_insert(Rat::ZERO);
                    *e = &*e + &(p * q);
                }
            }
            (next.len() <= GROUPS).then_some(())?;
            out = next;
        }
        Some(Law::Finite(out.into_iter().collect()))
    }

    fn value(&self, op: &str, args: &[Expr]) -> Option<Expr> {
        let refs: Vec<&Expr> = args.iter().collect();
        match op {
            "std" => return Some(call(Func::Sqrt, vec![self.value("var", args)?])),
            "pdf" => {
                let Expr::Num(k) = args.first()? else { return None };
                let k = *k as usize;
                (args.len() == 2 * k + 1).then_some(())?;
                let q = self.inner(&refs[1..=k])?;
                let v: Vec<Expr> = args[k + 1..].iter().map(|e| self.expr(e)).collect::<Option<_>>()?;
                return self.density(&q, &v);
            }
            "pdfgiven" => {
                let (Expr::Num(k), Expr::Num(m)) = (args.first()?, args.get(1)?) else { return None };
                let (k, n) = (*k as usize, (*k + *m) as usize);
                (args.len() == 2 * n + 2).then_some(())?;
                let q = self.inner(&refs[2..2 + n])?;
                let v: Vec<Expr> = args[2 + n..].iter().map(|e| self.expr(e)).collect::<Option<_>>()?;
                let below = self.density(&q[k..], &v[k..])?;
                return (!is(&below, 0.0)).then(|| self.density(&q, &v).map(|top| over(top, below)))?;
            }
            _ => {}
        }
        let parts = self.inner(&refs)?;
        // 自分で決めた同時密度・確率の乱数は、分数のままの積分から
        if parts.iter().any(given::involved) {
            return self.given(op, &parts);
        }
        let square = |e: &Expr| bin(BinOp::Pow, e.clone(), num(2.0));
        let spread = |a: &Expr, b: &Expr, on: Option<&Expr>| -> Option<Expr> {
            if on.is_none() {
                if let Some(v) = self.covariance(a, b) {
                    return Some(v);
                }
            }
            let both = if a == b { square(a) } else { mul(a.clone(), b.clone()) };
            Some(sub(self.mean(&both, on)?, times(self.mean(a, on)?, self.mean(b, on)?)))
        };
        match (op, parts.as_slice()) {
            ("prob", [a]) => self.chance(&events_of(a)?),
            ("prob", [a, b]) => {
                let (a, b) = (events_of(a)?, events_of(b)?);
                let below = self.chance(&b)?;
                (!is(&below, 0.0)).then(|| self.chance(&[a, b].concat()).map(|top| over(top, below)))?
            }
            ("mean", [g]) => self.mean(g, None),
            ("mean", [g, c]) => self.mean(g, Some(c)),
            ("var", [g]) => spread(g, g, None),
            ("var", [g, c]) => spread(g, g, Some(c)),
            ("cov" | "Cov", [a, b]) => spread(a, b, None),
            ("corr", [a, b]) => Some(over(spread(a, b, None)?, call(Func::Sqrt, vec![times(spread(a, a, None)?, spread(b, b, None)?)]))),
            _ => None,
        }
    }

    /// 1 次式どうしの共分散（共通の乱数の分散から）
    fn covariance(&self, a: &Expr, b: &Expr) -> Option<Expr> {
        let ((p, _), (q, _)) = (self.linear(a)?, self.linear(b)?);
        let mut total = Rat::ZERO;
        // 無関係な乱数にも、分散があることを確かめる
        for (n, _) in p.iter().chain(&q) {
            self.moments(n)?;
        }
        for (n, c) in &p {
            for (_, d) in q.iter().filter(|t| t.0 == *n) {
                total += c * d * self.moments(n)?.1;
            }
        }
        Some(fraction(&total))
    }

    /// 節の平均と分散
    fn moments(&self, node: &Expr) -> Option<(Rat, Rat)> {
        Some(match family(node)?.law()? {
            Law::Finite(v) => {
                let m = v.iter().fold(Rat::ZERO, |s, (x, p)| s + x * p);
                let q = v.iter().fold(Rat::ZERO, |s, (x, p)| s + x * x * p);
                let var = q - &m * &m;
                (m, var)
            }
            Law::Count { mean, var, .. } => (mean, var),
            Law::Smooth { mean, .. } => mean?,
        })
    }

    /// 余裕の並び（かつ）を、重ならない場合に（$|L|\ge q$ は 2 つ）。余裕は乱数の 1 次式
    #[allow(clippy::type_complexity)]
    fn cases(&self, list: &[(Expr, bool)]) -> Option<Vec<Vec<(Vec<(Expr, Rat)>, Line, bool)>>> {
        let mut out: Vec<Vec<(Vec<(Expr, Rat)>, Line, bool)>> = vec![Vec::new()];
        for (m, strict) in list {
            // |L| の 1 次式
            let found = RefCell::new(None);
            m.rewrite(&|x| {
                if matches!(x, Expr::Call(Func::Abs, a) if random(&a[0])) && found.borrow().is_none() {
                    *found.borrow_mut() = Some(x.clone());
                }
                None
            });
            let Some(size) = found.into_inner() else {
                let (v, l) = self.linear(m)?;
                out.iter_mut().for_each(|c| c.push((v.clone(), l.clone(), *strict)));
                continue;
            };
            let Expr::Call(_, inside) = &size else { return None };
            const HOLE: &str = "#size";
            let line = {
                let e = m.rewrite(&|x| (*x == size).then(|| Expr::Var(HOLE.into())));
                (!random(&e)).then_some(())?;
                self.line(&e)?
            };
            let mut rest = line.clone();
            let c = rest.at.remove(HOLE)?;
            // c|L| + r ≥ 0 → |L| と q = −r/c
            let q = rest.times(&(-Rat::ONE / &c));
            let (v, l) = self.linear(&inside[0])?;
            let turned = |k: &Rat| (v.iter().map(|(n, a)| (n.clone(), a * k)).collect::<Vec<_>>(), l.times(k));
            let (up, down) = (turned(&Rat::ONE), turned(&-Rat::ONE));
            if sign(&c) > 0 {
                // |L| ≥ q: q ≤ 0 なら、いつも（strict なら q < 0）
                if !self.settle(&q, !strict)? {
                    continue;
                }
                let one = |s: &(Vec<(Expr, Rat)>, Line)| (s.0.clone(), s.1.plus(&q, &-Rat::ONE), *strict);
                let (a, b) = (one(&up), one(&down));
                out = out.into_iter().flat_map(|c| [&a, &b].map(|x| c.iter().cloned().chain([x.clone()]).collect::<Vec<_>>())).collect();
            } else {
                let one = |s: &(Vec<(Expr, Rat)>, Line)| (s.0.iter().map(|(n, a)| (n.clone(), -a.clone())).collect::<Vec<_>>(), q.plus(&s.1, &-Rat::ONE), *strict);
                let (a, b) = (one(&up), one(&down));
                out.iter_mut().for_each(|c| c.extend([a.clone(), b.clone()]));
            }
        }
        Some(out)
    }

    /// 条件（かつ）の確率
    fn chance(&self, list: &[(Expr, bool)]) -> Option<Expr> {
        // 値が有限個の乱数だけなら、値の組を全部（1 次式でない条件も）
        if let Some(v) = self.counted(&num(1.0), list) {
            return Some(v);
        }
        // 左右対称な分布の両側の裾は、同じ式の 2 倍に
        self.cases(list)?.iter().try_fold(num(0.0), |s, c| {
            // $\frac{1+a-1}s$ と $\frac{1-(1-a)}s$ を、同じ形に
            let one = self.each(c)?.rewrite(&|e| match e {
                Expr::Call(Func::Erfc, u) => match &u[0] {
                    Expr::Bin(BinOp::Div, a, s) => Some(call(Func::Erfc, vec![div(self.line(a)?.expr(), (**s).clone())])),
                    _ => None,
                },
                _ => None,
            });
            Some(if s == one && matches!(one, Expr::Bin(..)) { times(num(2.0), one) } else { plus(s, one) })
        })
    }

    /// 独立な一様分布の 1 次結合の、裾 $P(\sum c_iU_i>x)$ から。$[0,1]$ の一様分布 $n$ 個に直して、体積の包除
    /// $P(\sum w_iV_i\le y)=\frac1{n!\prod w_i}\sum_S(-1)^{|S|}(y-\sum_Sw_i)_+^n$（$w_i>0$）
    fn flat(&self, shape: &[(Expr, Rat)], ends: &[(Rat, Line, bool)]) -> Option<Expr> {
        if shape.len() < 2 || shape.len() > 10 {
            return None;
        }
        let (mut from, mut wide) = (Rat::ZERO, Vec::new());
        for (n, c) in shape {
            let Family::Uniform(a, b) = family(n)? else { return None };
            let (a, b) = if sign(c) > 0 { (&a * c, &b * c) } else { (&b * c, &a * c) };
            from += &a;
            wide.push(b - a);
        }
        let n = wide.len();
        let size = wide.iter().zip(1..).fold(Rat::ONE, |p, (w, k)| p * w * Rat::from(k));
        // y での分布関数。(·)_+ の中の符号が範囲で決まらなければ、範囲を分ける
        let below = |x: &Line| -> Option<Expr> {
            let y = x.plus(&Line::number(from.clone()), &-Rat::ONE);
            let top = Line::number(wide.iter().fold(Rat::ZERO, |s, w| s + w)).plus(&y, &-Rat::ONE);
            if self.settle(&top, false)? {
                let mut total = num(0.0);
                for set in 0..1usize << n {
                    let cut = wide.iter().enumerate().filter(|(i, _)| set >> i & 1 == 1).fold(Rat::ZERO, |s, (_, w)| s + w);
                    let l = y.plus(&Line::number(cut), &-Rat::ONE);
                    if self.settle(&l, true)? {
                        let one = if l.at.is_empty() { fraction(&l.c.pow(n as isize)) } else { power(l.expr(), num(n as f64)) };
                        total = if set.count_ones() % 2 == 0 { plus(total, one) } else { sub(total, one) };
                    }
                }
                return Some(over(total, fraction(&size)));
            }
            Some(num(1.0))
        };
        let (mut low, mut high): (Option<Line>, Option<Line>) = (None, None);
        for (c, r, _) in ends {
            let at = r.times(&(-Rat::ONE / c));
            let side = if sign(c) > 0 { &mut low } else { &mut high };
            *side = Some(match side.take() {
                None => at,
                Some(old) => if self.settle(&at.plus(&old, &-Rat::ONE), true)? == (sign(c) > 0) { at } else { old },
            });
        }
        if let (Some(a), Some(b)) = (&low, &high) {
            if !self.settle(&b.plus(a, &-Rat::ONE), true)? {
                return Some(num(0.0));
            }
        }
        let up = high.as_ref().map_or(Some(num(1.0)), &below)?;
        Some(match &low {
            None => up,
            Some(l) => sub(up, below(l)?),
        })
    }

    /// 1 次の条件の「かつ」の確率: 同じ 1 次式の範囲ごとに分けて、独立なものどうしの積
    fn each(&self, list: &[(Vec<(Expr, Rat)>, Line, bool)]) -> Option<Expr> {
        type Group = (Vec<(Expr, Rat)>, Vec<(Rat, Line, bool)>);
        let mut groups: Vec<Group> = Vec::new();
        for (v, l, strict) in list {
            let Some((_, lead)) = v.first() else {
                // 乱数の無い条件
                if self.settle(l, *strict)? { continue } else { return Some(num(0.0)) }
            };
            let lead = lead.clone();
            let shape: Vec<(Expr, Rat)> = v.iter().map(|(n, c)| (n.clone(), c / &lead)).collect();
            match groups.iter_mut().find(|g| g.0 == shape) {
                Some(g) => g.1.push((lead, l.clone(), *strict)),
                None => groups.push((shape, vec![(lead, l.clone(), *strict)])),
            }
        }
        // 違うまとまりが同じ乱数を使えば、独立でない
        for (i, g) in groups.iter().enumerate() {
            for h in &groups[i + 1..] {
                if g.0.iter().any(|a| h.0.iter().any(|b| a.0 == b.0)) {
                    return None;
                }
            }
        }
        groups.iter().try_fold(num(1.0), |p, (shape, ends)| {
            Some(times(p, match self.combined(shape) {
                Some(law) => self.between(&law, ends)?,
                None => self.flat(shape, ends)?,
            }))
        })
    }

    /// 分布 1 つが、条件 $c L+r\ge0$ の全部を満たす確率
    fn between(&self, law: &Law, ends: &[(Rat, Line, bool)]) -> Option<Expr> {
        if let Law::Finite(v) = law {
            let mut total = Rat::ZERO;
            for (x, p) in v {
                let mut inside = true;
                for (c, r, strict) in ends {
                    if !self.settle(&r.plus(&Line::number(x * c), &Rat::ONE), *strict)? {
                        inside = false;
                        break;
                    }
                }
                if inside {
                    total += p;
                }
            }
            return Some(fraction(&total));
        }
        // 下の端・上の端（値, 含まないか）。2 つあれば、きついほう
        let (mut low, mut high): (Option<(Line, bool)>, Option<(Line, bool)>) = (None, None);
        for (c, r, strict) in ends {
            let at = r.times(&(-Rat::ONE / c));
            let side = if sign(c) > 0 { &mut low } else { &mut high };
            *side = Some(match side.take() {
                None => (at, *strict),
                Some((old, s)) if old == at => (old, s || *strict),
                Some((old, s)) => {
                    let gap = at.plus(&old, &-Rat::ONE);
                    if self.settle(&gap, true)? == (sign(c) > 0) { (at, *strict) } else { (old, s) }
                }
            });
        }
        match law {
            Law::Finite(_) => None,
            Law::Count { lo, mass, tail, .. } => {
                // 整数の端に
                let near = |l: &Line, strict: bool, up: bool| -> Option<Line> {
                    if self.integral(l) {
                        return Some(if strict { l.plus(&Line::number(Rat::ONE), &if up { Rat::ONE } else { -Rat::ONE }) } else { l.clone() });
                    }
                    l.at.is_empty().then(|| Line::number(Rat::from(if up { l.c.ceil() } else { l.c.floor() })))
                };
                let from = low.map(|(l, s)| near(&l, s, true).ok_or(())).transpose().ok()?;
                let to = high.map(|(l, s)| near(&l, s, false).ok_or(())).transpose().ok()?;
                let start = Line::number(Rat::from(*lo));
                // 値の始まりより下の端は、始まりに
                let from = match from {
                    Some(l) if self.settle(&l.plus(&start, &-Rat::ONE), false)? => l,
                    _ => start.clone(),
                };
                if let Some(t) = &to {
                    if *t == from {
                        return if self.settle(&t.plus(&start, &-Rat::ONE), false)? { Some(mass(&t.expr())) } else { Some(num(0.0)) };
                    }
                    if !self.settle(&t.plus(&from, &-Rat::ONE), false)? {
                        return Some(num(0.0));
                    }
                }
                let upper = |k: &Line| -> Option<Expr> {
                    if *k == start {
                        return Some(num(1.0));
                    }
                    if let Some(t) = tail {
                        return Some(t(&k.expr()));
                    }
                    // 数の端は、有限個を引く
                    if let Some(k) = k.at.is_empty().then(|| whole(&k.c)).flatten().filter(|k| k - lo <= LISTED) {
                        return Some((*lo..k).fold(num(1.0), |s, j| sub(s, mass(&small(j)))));
                    }
                    let j = self.fresh(&[&k.expr()]);
                    Some(Expr::Binder { op: "sum".into(), var: j.clone(), args: vec![k.expr(), num(INF)], body: Box::new(mass(&Expr::Var(j))) })
                };
                match to {
                    None => upper(&from),
                    Some(t) => {
                        let (a, b) = (whole(&from.c).filter(|_| from.at.is_empty()), whole(&t.c).filter(|_| t.at.is_empty()));
                        if let (Some(a), Some(b)) = (a, b) {
                            return (b - a <= LISTED).then(|| (a..=b).fold(num(0.0), |s, j| plus(s, mass(&small(j)))));
                        }
                        let j = self.fresh(&[&from.expr(), &t.expr()]);
                        Some(Expr::Binder { op: "sum".into(), var: j.clone(), args: vec![from.expr(), t.expr()], body: Box::new(mass(&Expr::Var(j))) })
                    }
                }
            }
            Law::Smooth { lo, hi, density, tail, .. } => {
                // 端を、値の範囲に収める。None は値の範囲の端（か無限）
                let clamp = |l: Option<Line>| -> Option<Result<Option<Line>, bool>> {
                    let Some(l) = l else { return Some(Ok(None)) };
                    if let Some(a) = lo {
                        // 下の端より下
                        if !self.settle(&l.plus(&Line::number(a.clone()), &-Rat::ONE), false)? {
                            return Some(Err(false));
                        }
                    }
                    if let Some(b) = hi {
                        if !self.settle(&Line::number(b.clone()).plus(&l, &-Rat::ONE), false)? {
                            return Some(Err(true));
                        }
                    }
                    Some(Ok(Some(l)))
                };
                let from = match clamp(low.map(|l| l.0))? {
                    Err(true) => return Some(num(0.0)),
                    Err(false) => None,
                    Ok(l) => l,
                };
                let to = match clamp(high.map(|l| l.0))? {
                    Err(false) => return Some(num(0.0)),
                    Err(true) => None,
                    Ok(l) => l,
                };
                if let (Some(a), Some(b)) = (&from, &to) {
                    if a == b || !self.settle(&b.plus(a, &-Rat::ONE), false)? {
                        return Some(num(0.0));
                    }
                }
                if let Some(t) = tail {
                    let above = |l: &Option<Line>| l.as_ref().map(|l| t(&l.expr()));
                    return Some(match (above(&from), above(&to)) {
                        (None, None) => num(1.0),
                        (Some(a), None) => a,
                        (None, Some(b)) => mirrored(&b).unwrap_or_else(|| sub(num(1.0), b)),
                        (Some(a), Some(b)) => sub(a, b),
                    });
                }
                if from.is_none() && to.is_none() {
                    return Some(num(1.0));
                }
                let end = |l: &Option<Line>, far: &Option<Rat>, v: f64| l.as_ref().map(Line::expr).or_else(|| far.as_ref().map(fraction)).unwrap_or(num(v * INF));
                let (a, b) = (end(&from, lo, -1.0), end(&to, hi, 1.0));
                let j = self.fresh(&[&a, &b]);
                Some(Expr::Binder { op: "int".into(), var: j.clone(), args: vec![a, b], body: Box::new(density(&Expr::Var(j))) })
            }
        }
    }

    /// 値が有限個の乱数だけの $E[g\,\mathbf1_{\text{条件}}]$: 値の組を全部。条件に文字があれば、組ごとに符号を決める
    fn counted(&self, g: &Expr, list: &[(Expr, bool)]) -> Option<Expr> {
        let mut names = nodes(g)?;
        for (m, _) in list {
            for n in nodes(m)? {
                if !names.contains(&n) {
                    names.push(n);
                }
            }
        }
        if names.is_empty() {
            return None;
        }
        let lists: Vec<Vec<(Rat, Rat)>> = names.iter().map(|n| match family(n)?.law()? {
            Law::Finite(v) => Some(v),
            _ => None,
        }).collect::<Option<_>>()?;
        let size = lists.iter().map(Vec::len).fold(1, usize::saturating_mul);
        if size > GROUPS {
            return None;
        }
        let (mut total, mut terms) = (Rat::ZERO, Vec::new());
        'all: for k in 0..size {
            let mut rest = k;
            let at: Vec<&(Rat, Rat)> = lists.iter().map(|l| {
                let v = &l[rest % l.len()];
                rest /= l.len();
                v
            }).collect();
            let put = |e: &Expr| e.rewrite(&|n: &Expr| names.iter().position(|m| m == n).map(|j| fraction(&at[j].0)));
            for (m, strict) in list {
                let m = put(m);
                let inside = match self.line(&m) {
                    Some(l) => self.settle(&l, *strict)?,
                    None => {
                        let v = crate::judge::rational(&m)?;
                        if *strict { sign(&v) > 0 } else { sign(&v) >= 0 }
                    }
                };
                if !inside {
                    continue 'all;
                }
            }
            let weight = at.iter().fold(Rat::ONE, |p, a| p * &a.1);
            let v = put(g);
            match self.line(&v).filter(|l| l.at.is_empty()).map(|l| l.c).or_else(|| crate::judge::rational(&v)) {
                Some(r) => total += r * weight,
                None => terms.push(times(fraction(&weight), v)),
            }
        }
        if terms.len() > LISTED as usize {
            return None;
        }
        Some(terms.into_iter().fold(fraction(&total), plus))
    }

    /// 平均 $E[g\mid B]$
    fn mean(&self, g: &Expr, on: Option<&Expr>) -> Option<Expr> {
        let Some(on) = on else {
            // 1 次式は、分布の平均から
            if let Some((v, l)) = self.linear(g) {
                let mut l = l;
                for (n, c) in &v {
                    l.c = &l.c + &(c * &self.moments(n)?.0);
                }
                return Some(l.expr());
            }
            if let Some(v) = self.counted(g, &[]) {
                return Some(v);
            }
            // 積率母関数 E[e^{tX}]
            if !free_vars(g, self.params).is_empty() {
                return None;
            }
            // 独立なものどうしの積の和に
            return super::closed::separated(g)?.into_iter().try_fold(num(0.0), |s, (c, own)| {
                let one = own.iter().try_fold(c, |p, (n, e)| Some(times(p, self.single(e, n, &[])?)))?;
                Some(plus(s, one))
            });
        };
        let list = events_of(on)?;
        // 乱数 X の値を 1 つに決めた E[g(X, Y) ∣ X = x] は、独立なら x を入れた平均
        if let [(a, false), (b, false)] = list.as_slice() {
            if let (Some((v, l)), true) = (self.linear(a), *b == Expr::Neg(Box::new(a.clone()))) {
                if let [(n, c)] = v.as_slice() {
                    if matches!(family(n)?.law()?, Law::Smooth { .. }) {
                        let at = l.times(&(-Rat::ONE / c)).expr();
                        return self.mean(&g.rewrite(&|m: &Expr| (m == n).then(|| at.clone())), None);
                    }
                }
            }
        }
        if let (Some(top), Some(below)) = (self.counted(g, &list), self.counted(&num(1.0), &list)) {
            return (!is(&below, 0.0)).then(|| over(top, below));
        }
        // 乱数 1 つと、その範囲
        let names = nodes(&list.iter().fold(g.clone(), |s, (m, _)| add(s, m.clone())))?;
        let [n] = names.as_slice() else { return None };
        let below = self.chance(&list)?;
        (!is(&below, 0.0)).then(|| self.single(g, n, &list).map(|top| over(top, below)))?
    }

    /// 乱数 1 つの $E[g(X)\,\mathbf1_{\text{条件}}]$
    fn single(&self, g: &Expr, node: &Expr, list: &[(Expr, bool)]) -> Option<Expr> {
        if let Some(v) = self.counted(g, list) {
            return Some(v);
        }
        let law = family(node)?.law()?;
        let mut ends = Vec::new();
        for c in self.cases(list)?.as_slice() {
            // |X| ≥ q のような外側は、2 つに分かれるので扱わない
            if !ends.is_empty() {
                return None;
            }
            for (v, l, strict) in c {
                match v.as_slice() {
                    [] => {
                        if !self.settle(l, *strict)? {
                            return Some(num(0.0));
                        }
                    }
                    [(n, k)] if n == node => ends.push((k.clone(), l.clone(), *strict)),
                    _ => return None,
                }
            }
        }
        let v = self.fresh(&[g]);
        let at = g.rewrite(&|n: &Expr| (n == node).then(|| Expr::Var(v.clone())));
        if random(&at) {
            return None;
        }
        let bounds = |lo: Option<Rat>, hi: Option<Rat>, whole_values: bool| -> Option<(Option<Rat>, Option<Rat>)> {
            let (mut lo, mut hi) = (lo, hi);
            for (c, l, strict) in &ends {
                l.at.is_empty().then_some(())?;
                let mut x = -(&l.c / c);
                if sign(c) > 0 {
                    if whole_values {
                        x = if *strict && whole(&x).is_some() { x + Rat::ONE } else { Rat::from(x.ceil()) };
                    }
                    lo = Some(lo.map_or(x.clone(), |a| a.max(x.clone())));
                } else {
                    if whole_values {
                        x = if *strict && whole(&x).is_some() { x - Rat::ONE } else { Rat::from(x.floor()) };
                    }
                    hi = Some(hi.map_or(x.clone(), |b| b.min(x.clone())));
                }
            }
            Some((lo, hi))
        };
        let end = |e: &Option<Rat>, s: f64| e.as_ref().map_or(num(s * INF), fraction);
        match law {
            Law::Finite(_) => None,
            Law::Count { lo, mass, .. } => {
                let (lo, hi) = bounds(Some(Rat::from(lo)), None, true)?;
                Some(Expr::Binder { op: "sum".into(), var: v.clone(), args: vec![end(&lo, -1.0), end(&hi, 1.0)], body: Box::new(times(at, mass(&Expr::Var(v)))) })
            }
            Law::Smooth { lo, hi, density, .. } => {
                let (lo, hi) = bounds(lo, hi, false)?;
                if let (Some(a), Some(b)) = (&lo, &hi) {
                    if a >= b {
                        return Some(num(0.0));
                    }
                }
                Some(Expr::Binder { op: "int".into(), var: v.clone(), args: vec![end(&lo, -1.0), end(&hi, 1.0)], body: Box::new(times(at, density(&Expr::Var(v)))) })
            }
        }
    }

    /// 密度 $f_{Q_1,\dots}(v_1,\dots)$（離散の乱数なら確率）
    fn density(&self, q: &[Expr], v: &[Expr]) -> Option<Expr> {
        if q.iter().any(given::involved) {
            let defs = current_defs();
            let made = given::density(&mut Expander::new(&defs, self.params), q, v)?.ok()?;
            return self.resolved(&made);
        }
        // 独立な量は、1 つずつの積
        let own: Vec<Vec<Expr>> = q.iter().map(nodes).collect::<Option<_>>()?;
        for (i, a) in own.iter().enumerate() {
            if own[i + 1..].iter().flatten().any(|n| a.contains(n)) {
                return None;
            }
        }
        q.iter().zip(v).try_fold(num(1.0), |p, (q, v)| {
            let (terms, l) = self.linear(q)?;
            let law = self.combined(&terms)?;
            // q = L + l（L の分布で、値 v − l）
            let at = self.line(v)?.plus(&l, &-Rat::ONE);
            let one = match &law {
                Law::Smooth { lo, hi, density, .. } => {
                    let mut inside = true;
                    if let Some(a) = lo {
                        inside &= self.settle(&at.plus(&Line::number(a.clone()), &-Rat::ONE), false)?;
                    }
                    if let (true, Some(b)) = (inside, hi) {
                        inside &= self.settle(&Line::number(b.clone()).plus(&at, &-Rat::ONE), false)?;
                    }
                    if inside { density(&at.expr()) } else { num(0.0) }
                }
                law => self.between(law, &[(Rat::ONE, at.times(&-Rat::ONE), false), (-Rat::ONE, at.clone(), false)])?,
            };
            Some(times(p, one))
        })
    }

    /// 自分で決めた分布の乱数の、平均・確率
    fn given(&self, op: &str, parts: &[Expr]) -> Option<Expr> {
        let what = match op {
            "mean" => Statistic::Mean,
            "var" => Statistic::Var,
            "cov" | "Cov" => Statistic::Cov,
            "corr" => Statistic::Corr,
            "prob" => Statistic::Ratio,
            _ => return None,
        };
        if parts.iter().all(|p| free_vars(p, self.params).is_empty()) {
            if let Some(e) = given::form(what, parts, self.params)? {
                return Some(e);
            }
            // 成分 1 つの量 g(X) の平均は、その成分の密度で
            let (Statistic::Mean, [g]) = (what, parts) else { return None };
            return self.component(g);
        }
        // 値を 1 つに決めた条件つきの平均 E[Y ∣ X = x]: 同時密度の、残りの成分についての積分の比
        let (Statistic::Mean, [g, on]) = (what, parts) else { return None };
        let list = events_of(on)?;
        let [(a, false), (b, false)] = list.as_slice() else { return None };
        if *b != Expr::Neg(Box::new(a.clone())) {
            return None;
        }
        let (v, l) = self.linear(a)?;
        let [(x, c)] = v.as_slice() else { return None };
        // 量 g は、ほかの成分 1 つ
        let (w, r) = self.linear(g)?;
        let [(y, d)] = w.as_slice() else { return None };
        if y == x || !matches!((x, y), (Expr::Call(_, p), Expr::Call(_, q)) if p[0] == num(given::JOINT as f64) && q[0] == p[0] && p[1] == q[1]) {
            return None;
        }
        let at = l.times(&(-Rat::ONE / c)).expr();
        let t = self.fresh(&[&at]);
        let far = (num(-INF), num(INF));
        let over_y = |lead: Option<&str>| -> Option<Expr> {
            let open = |p: &Part| match p {
                Part::At(_) => Some(num(0.0)),
                p => self.within(&t, Self::set_of(p), || self.density(&[y.clone(), x.clone()], &[Expr::Var(t.clone()), at.clone()])),
            };
            self.parts(&t, Part::Run(far.0.clone(), far.1.clone(), true, true), &open)?.into_iter().try_fold(num(0.0), |s, (p, e)| {
                Some(plus(s, match p {
                    _ if is(&e, 0.0) => e,
                    Part::Run(a, b, ..) => Expr::Binder { op: "int".into(), var: t.clone(), args: vec![a, b], body: Box::new(lead.map_or(e.clone(), |n| times(Expr::Var(n.into()), e.clone()))) },
                    _ => return None,
                }))
            })
        };
        let (top, below) = (over_y(Some(t.as_str()))?, over_y(None)?);
        if is(&below, 0.0) {
            return None;
        }
        Some(plus(times(fraction(d), over(top, below)), r.expr()))
    }

    /// 同時密度の成分 1 つだけの量の平均 $\int g(t)f_X(t)\,dt$
    fn component(&self, g: &Expr) -> Option<Expr> {
        let found = RefCell::new(Vec::<Expr>::new());
        g.rewrite(&|n| {
            let hit = matches!(n, Expr::Call(Func::RandAt, _));
            if hit && !found.borrow().contains(n) {
                found.borrow_mut().push(n.clone());
            }
            hit.then(|| n.clone())
        });
        let nodes = found.into_inner();
        let [x] = nodes.as_slice() else { return None };
        let t = self.fresh(&[]);
        let at = g.rewrite(&|n| (n == x).then(|| Expr::Var(t.clone())));
        let open = |p: &Part| match p {
            Part::At(_) => Some(num(0.0)),
            p => self.within(&t, Self::set_of(p), || {
                let weight = self.density(std::slice::from_ref(x), &[Expr::Var(t.clone())])?;
                if is(&weight, 0.0) { Some(weight) } else { Some(times(self.resolved(&at)?, weight)) }
            }),
        };
        self.parts(&t, Part::Run(num(-INF), num(INF), true, true), &open)?.into_iter().try_fold(num(0.0), |s, (p, e)| {
            Some(plus(s, match p {
                _ if is(&e, 0.0) => e,
                Part::Run(a, b, ..) => Expr::Binder { op: "int".into(), var: t.clone(), args: vec![a, b], body: Box::new(e) },
                _ => return None,
            }))
        })
    }

    /// 場合分け・絶対値の残る式を、いまの範囲での 1 つの場合に
    fn resolved(&self, e: &Expr) -> Option<Expr> {
        let failed = Cell::new(false);
        let out = e.rewrite(&|x| match x {
            Expr::Num(v) if !v.is_infinite() && exactly(*v).is_none() => {
                failed.set(true);
                None
            }
            Expr::Call(Func::Piece, args) => {
                let picked = (|| {
                    let mut at = 0;
                    while at + 2 < args.len() {
                        let (Expr::Num(k), Expr::Num(strict)) = (&args[at], &args[at + 1]) else { return None };
                        let k = *k as usize;
                        let mut all = true;
                        for j in 0..k {
                            let m = args.get(at + 2 + j)?;
                            if !self.settle(&self.line(m)?, *strict as u64 >> j & 1 == 1)? {
                                all = false;
                                break;
                            }
                        }
                        if all {
                            return self.resolved(args.get(at + 2 + k)?);
                        }
                        at += 3 + k;
                    }
                    None
                })();
                if picked.is_none() {
                    failed.set(true);
                }
                Some(picked.unwrap_or(num(0.0)))
            }
            _ => None,
        });
        (!failed.get() && !random(&out)).then_some(out)
    }
}

/// $1-\frac{\mathrm{erfc}(u)}2=\frac{\mathrm{erfc}(-u)}2$（正規分布の下側の確率）
fn mirrored(tail: &Expr) -> Option<Expr> {
    let Expr::Bin(BinOp::Div, top, two) = tail else { return None };
    let Expr::Call(Func::Erfc, u) = &**top else { return None };
    let Expr::Bin(BinOp::Div, a, s) = &u[0] else { return None };
    let turned = match &**a {
        Expr::Bin(BinOp::Sub, x, c) => sub((**c).clone(), (**x).clone()),
        a => minus(a.clone()),
    };
    is(two, 2.0).then(|| div(call(Func::Erfc, vec![div(turned, (**s).clone())]), num(2.0)))
}

/// 範囲の端が、その文字を使っているか
fn mentions_letter(s: &SetE, n: &str) -> bool {
    match s {
        SetE::Interval { lo, hi, .. } => lo.uses_var(n) || hi.uses_var(n),
        SetE::Inter(a, b) => mentions_letter(a, n) || mentions_letter(b, n),
        _ => false,
    }
}

const INF: f64 = f64::INFINITY;

/// 乱数の行の真偽と、例・反例の文。開けない・決められない行は None
pub(super) fn decided(row: &Row) -> Option<(bool, String)> {
    let defs = current_defs();
    if defs.views.is_empty() || row.source.contains(['∼', '⟂']) || !row.source.contains(['=', '<', '>', '≤', '≥', '≠']) {
        return None;
    }
    let taken = |n: &str| words::taken(n, row.source, row.params, &defs.views, &defs.views.lines());
    let text = words::rewritten(row.source, &defs.views, &taken).unwrap_or_else(|| row.source.to_string());
    if !text.contains(['@', '\'']) {
        return None;
    }
    let f = crate::parser::parse_formula(&text, &crate::expand::names()).ok()?;
    // 名前を決める行 M = E[X] は、主張でない
    if let Formula::Chain(c) = &f {
        if matches!(c.exprs.first(), Some(Expr::Var(_) | Expr::Apply { primes: 0, .. } | Expr::Index { .. })) {
            return None;
        }
    }
    // 乱数を使う関数 M(t) = E[e^{tX}] は、本体に
    let f = f.rewrite_exprs(&|e| matches!(e, Expr::Apply { .. }).then(|| crate::judge::induction::opened(e)));
    let (f, sloped) = slopes(&f, row.params)?;
    if !sloped && !touches(&f) {
        return None;
    }
    let mut free = Vec::new();
    f.collect_vars(&mut free);
    free.retain(|v| !row.params.contains_key(v) && !random_claim(&defs.views, v) && !crate::judge::settled(v, row.params));
    // 密度の式の等式 f_X(x) = ∫ f_{X,Y}(x, y) dy は、どの x でも、の主張
    let f = match (&f, free.as_slice()) {
        (_, []) => f,
        (Formula::Chain(c), [x]) if crate::equation::coord_index(x).is_some() && c.rels.iter().all(|r| *r == Rel::Eq) && matches!(&c.exprs[0], Expr::Op { op, args } if op.starts_with("pdf") && args.last() == Some(&Expr::Var(x.clone()))) => {
            Formula::Quant { exists: false, var: x.clone(), range: None, body: Box::new(f.clone()) }
        }
        _ => return None,
    };
    let page = Page::new(row.params);
    let g = crate::expand::isolated(|| page.formula(&f))?;
    crate::expand::isolated(|| settled_truth(&g, row.params))
}

/// 乱数を使う関数の、数の点での微分係数 $M'(0)$。点のまわりで和・積分を閉じた形にしてから微分する（項ごとの微分はしない）。
/// 直した文と、直した所があったか。閉じた形にならなければ None
fn slopes(f: &Formula, params: &Params) -> Option<(Formula, bool)> {
    let (hit, failed) = (Cell::new(false), Cell::new(false));
    let one = |name: &str, primes: u8, at: &Expr| -> Option<Option<Expr>> {
        const T: &str = "τ";
        let body = crate::judge::induction::opened(&Expr::Apply { name: name.into(), primes: 0, args: vec![Expr::Var(T.into())] });
        if !touched(&body) {
            return Some(None);
        }
        let page = Page::new(params);
        let at = page.line(at).filter(|l| l.at.is_empty())?.c;
        let near = Rat::ONE / Rat::from(16);
        let (lo, hi) = (&at - &near, &at + &near);
        let plain = page.within(T, interval(fraction(&lo), fraction(&hi), true, true), || page.expr(&body))?;
        let ends = (lo.to_f64().value(), hi.to_f64().value());
        let mut e = crate::judge::formulas::closed_near(&plain, T, ends, params)?;
        for _ in 0..primes {
            e = crate::diff::diff(&e, T).ok()?;
        }
        Some(Some(e.substitute(&|v| (v == T).then(|| fraction(&at)))))
    };
    let out = f.rewrite_exprs(&|e| {
        let Expr::Apply { name, primes: primes @ 1..=4, args } = e else { return None };
        let [at] = args.as_slice() else { return None };
        match crate::expand::isolated(|| one(name, *primes, at)) {
            Some(made) => {
                hit.set(hit.get() || made.is_some());
                made
            }
            None => {
                failed.set(true);
                None
            }
        }
    });
    (!failed.get()).then(|| (out, hit.get()))
}

/// 乱数の無くなった文の真偽。分けた範囲の「かつ」・「または」は、1 つずつ
fn settled_truth(f: &Formula, params: &Params) -> Option<(bool, String)> {
    let each = |v: &[Formula], any: bool| -> Option<(bool, String)> {
        let mut sure = true;
        for g in v {
            match settled_truth(g, params) {
                Some((t, at)) if t == any => return Some((any, at)),
                Some(_) => {}
                None => sure = false,
            }
        }
        sure.then_some((!any, String::new()))
    };
    match f {
        Formula::And(v) => return each(v, false),
        Formula::Or(v) => return each(v, true),
        _ => {}
    }
    if let Some((crate::judge::Answer::Known(t, at), _)) = crate::judge::decide(f, params) {
        let shown = at.iter().map(|(n, v)| format!("{} {v}", crate::expand::screen_name(n))).collect::<Vec<_>>().join("、");
        return Some((t, shown));
    }
    // 整数の番号の全部については、実数の全部で成り立てば真
    if let Formula::Quant { exists: false, var, range: Some(range), body } = f {
        let wider = match &**range {
            SetE::Numbers('ℕ') => Some(interval(num(1.0), num(INF), false, true)),
            SetE::Inter(a, b) if matches!(**a, SetE::Numbers('ℤ')) && matches!(**b, SetE::Interval { .. }) => Some((**b).clone()),
            _ => None,
        };
        if let Some(r) = wider {
            let g = quantified(false, var, r, (**body).clone());
            if let Some((crate::judge::Answer::Known(true, _), _)) = crate::judge::decide(&g, params) {
                return Some((true, String::new()));
            }
        }
    }
    // 文字の無い等式は、厳密値の道で差が 0 か
    let Formula::Chain(c) = f else { return None };
    if !c.rels.iter().all(|r| *r == Rel::Eq) || c.exprs.iter().any(|e| !free_vars(e, params).is_empty()) {
        return None;
    }
    let same = c.exprs.windows(2).all(|w| {
        let gap = crate::exact::term_of(&sub(w[0].clone(), w[1].clone()), params);
        gap.is_some_and(|t| crate::exact::vanish::simple(&t, &Default::default()).is_zero())
    });
    same.then_some((true, String::new()))
}
