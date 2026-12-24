//! 集合の式 → 形（文書 34 の NS3）。条件は、答えがちょうど書けるものだけを読む:
//!
//! - 1 次の関係、有理数の係数の多項式の関係（有理数の根と、残りが 2 次以下のもの）
//! - $\lfloor u\rfloor$・$\lceil u\rceil$・$u\bmod m$・$\lvert u\rvert$・$\gcd(u,m)$・$\sin$・$\cos$・$\tan$ の関係（$u$ は 1 次式。三角関数は、値が
//!   $\frac\pi{12}$ の倍数の角で取るものの等式）
//! - 1 次式が、形に直せる集合に入る条件（$3k+1\in A$・$\frac{x-1}2\in\mathbb Z$）と、その ∧・∨・¬
//!
//! ほかの条件（$\ln x>0$）が 1 つでもあれば None

use super::coset::{self, Coset, Primes};
use super::{sums, Form, Pt, Seg};
use crate::eval::Params;
use crate::exact::num::{self, Int, Rat};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr, Formula, Rel, SetE};
use dashu::base::Abs;
use std::cmp::Ordering;

pub(super) fn form(s: &SetE, params: &Params) -> Option<Form> {
    Reader { params }.set(s, 0)
}

pub(super) struct Reader<'a> {
    pub params: &'a Params,
}

/// 1 次式 $ax+b$ と、関数の呼び出し 1 種類の定数倍
pub(super) struct Linear {
    pub a: Pt,
    pub b: Pt,
    call: Option<(Pt, Expr)>,
}

pub(super) fn is_var(e: &Expr, v: &str) -> bool {
    matches!(e, Expr::Var(n) if n == v)
}

fn turned(r: Rel) -> Rel {
    match r {
        Rel::Lt => Rel::Gt,
        Rel::Le => Rel::Ge,
        Rel::Gt => Rel::Lt,
        Rel::Ge => Rel::Le,
        Rel::Eq => Rel::Eq,
    }
}

/// s 比べ 0
fn holds(s: i32, rel: Rel) -> bool {
    match rel {
        Rel::Eq => s == 0,
        Rel::Lt => s < 0,
        Rel::Le => s <= 0,
        Rel::Gt => s > 0,
        Rel::Ge => s >= 0,
    }
}

fn truth(b: bool) -> Form {
    if b { Form::all() } else { Form::empty() }
}

/// x 比べ p
fn ray(rel: Rel, p: Pt) -> Form {
    Form::Segs(vec![match rel {
        Rel::Eq => Seg::point(p),
        Rel::Lt | Rel::Le => Seg::below(p, rel == Rel::Lt),
        Rel::Gt | Rel::Ge => Seg::above(p, rel == Rel::Gt),
    }])
}

impl Linear {
    pub fn plain(&self) -> bool {
        self.call.is_none()
    }
}

/// 値の無い所（整数でない数の最大公約数・$\tan\frac\pi2$）のある関係を含むか。「でない」の真偽が決まらないので、補集合にしない
fn partial(f: &Formula) -> bool {
    let found = std::cell::Cell::new(false);
    f.rewrite_exprs(&|e| {
        e.rewrite(&|x| {
            found.set(found.get() || matches!(x, Expr::Call(Func::Gcd | Func::Tan, _)) || x.has_notation());
            None
        });
        Some(e.clone())
    });
    found.get()
}

impl Reader<'_> {
    pub fn set(&self, s: &SetE, depth: usize) -> Option<Form> {
        if depth > crate::expand::cycles::MAX_NESTING {
            return None;
        }
        let go = |s: &SetE| self.set(s, depth + 1);
        Some(match s {
            SetE::Empty => Form::empty(),
            SetE::Named(n) => go(&crate::expand::set_def(n)?)?,
            SetE::Numbers('ℝ') => Form::all(),
            SetE::Numbers('ℚ') => Form::Grid(Coset::rationals()),
            SetE::Numbers('ℤ') => Form::Grid(Coset::integers()),
            SetE::Numbers('ℕ') => Form::Grid(Coset::integers()).and(Form::Segs(vec![Seg::above(Pt::whole(1), false)])),
            SetE::Finite(v) => Form::Segs(v.iter().map(|e| Pt::new(e, self.params).map(Seg::point)).collect::<Option<_>>()?),
            SetE::Interval { lo, hi, lo_open, hi_open } => {
                let [lo, hi] = [lo, hi].map(|e| super::super::sets::expanded(e, self.params).map(|x| (e.clone(), x)).ok());
                let (lo, hi) = (lo?, hi?);
                if lo.1.infinity_sign() == Some(1) || hi.1.infinity_sign() == Some(-1) {
                    return Some(Form::empty());
                }
                let end = |e: &(Expr, Expr), open: bool| match e.1.infinity_sign() {
                    Some(_) => Some(None),
                    None => Pt::new(&e.0, self.params).map(|p| Some((p, open))),
                };
                Form::Segs(vec![Seg { lo: end(&lo, *lo_open)?, hi: end(&hi, *hi_open)? }])
            }
            SetE::Union(a, b) => Form::Or(vec![go(a)?, go(b)?]),
            SetE::Inter(a, b) => go(a)?.and(go(b)?),
            SetE::Diff(a, b) => go(a)?.minus(go(b)?),
            SetE::SymDiff(a, b) => {
                let (a, b) = (go(a)?, go(b)?);
                Form::Or(vec![a.clone().minus(b.clone()), b.minus(a)])
            }
            SetE::Complement(a) => go(a)?.not(),
            SetE::Closure(a) => go(a)?.closure(self.params)?,
            SetE::Interior(a) => go(a)?.interior(self.params)?,
            SetE::Exterior(a) => go(a)?.closure(self.params)?.not(),
            SetE::Boundary(a) => {
                let a = go(a)?;
                a.closure(self.params)?.minus(a.interior(self.params)?)
            }
            SetE::Builder { point, cond } => {
                let (point, cond) = crate::bound::imaginary_element(point, cond).unwrap_or_else(|| (point.clone(), (**cond).clone()));
                self.builder(&point, &cond, depth)?
            }
            _ => return None,
        })
    }

    // ------------------------------------------------------------ 条件

    /// 条件の成り立つ所（変数 v。ほかの束縛した名前が残れば None）
    pub fn cond(&self, f: &Formula, v: &str, depth: usize) -> Option<Form> {
        let go = |f: &Formula| self.cond(f, v, depth);
        let all = |fs: &[Formula]| fs.iter().map(go).collect::<Option<Vec<_>>>();
        let two = |a: &Formula, b: &Formula| Some((go(a)?, go(b)?));
        let same = |a: Form, b: Form| Form::Or(vec![a.clone().and(b.clone()), a.not().and(b.not())]);
        if matches!(f, Formula::Not(_) | Formula::Xor(..) | Formula::Iff(..) | Formula::Implies(..) | Formula::Nand(..) | Formula::Nor(..)) && partial(f) {
            return None;
        }
        Some(match f {
            Formula::True => Form::all(),
            Formula::False => Form::empty(),
            Formula::And(fs) => Form::And(all(fs)?),
            Formula::Or(fs) => Form::Or(all(fs)?),
            Formula::Not(a) => match &**a {
                Formula::Chain(c) if matches!(c.rels.as_slice(), [Rel::Eq]) => self.relation(&c.exprs[0], None, &c.exprs[1], v)?,
                Formula::Chain(c) if c.rels.len() == 1 => {
                    let back = match c.rels[0] {
                        Rel::Lt => Rel::Ge,
                        Rel::Le => Rel::Gt,
                        Rel::Gt => Rel::Le,
                        _ => Rel::Lt,
                    };
                    self.relation(&c.exprs[0], Some(back), &c.exprs[1], v)?
                }
                Formula::Ne(l, r) => self.relation(l, Some(Rel::Eq), r, v)?,
                Formula::Chain(_) => return None,
                a => go(a)?.not(),
            },
            Formula::Xor(a, b) => two(a, b).map(|(a, b)| same(a, b).not())?,
            Formula::Iff(a, b) => two(a, b).map(|(a, b)| same(a, b))?,
            Formula::Implies(a, b) => Form::Or(vec![go(&Formula::Not(a.clone()))?, go(b)?]),
            Formula::Nand(a, b) => two(a, b).map(|(a, b)| a.and(b).not())?,
            Formula::Nor(a, b) => two(a, b).map(|(a, b)| Form::Or(vec![a, b]).not())?,
            Formula::Chain(c) => {
                let each = c.rels.iter().enumerate().map(|(k, r)| self.relation(&c.exprs[k], Some(*r), &c.exprs[k + 1], v));
                Form::And(each.collect::<Option<_>>()?)
            }
            Formula::Ne(a, b) => self.relation(a, None, b, v)?,
            Formula::In(p, s) => {
                let set = self.set(s, depth + 1)?;
                if is_var(p, v) {
                    return Some(set);
                }
                let l = self.linear(p, v).filter(|l| l.call.is_none())?;
                self.back(&set, &l)?
            }
            Formula::Set(_) | Formula::Big { .. } | Formula::Quant { .. } => return None,
        })
    }

    /// $ax+b\in S$ になる x
    fn back(&self, s: &Form, l: &Linear) -> Option<Form> {
        if l.a.sign()? == 0 {
            return None;
        }
        let one = Pt::whole(1);
        let a = one.both(&l.a, BinOp::Div, self.params)?;
        let b = Pt::whole(0).both(&l.b, BinOp::Sub, self.params)?.both(&l.a, BinOp::Div, self.params)?;
        s.moved(&a, &b, self.params)
    }

    /// $\{ax+b\mid x\in S\}$
    pub fn scaled(&self, s: &Form, l: &Linear) -> Option<Form> {
        if l.a.sign()? == 0 {
            return None;
        }
        s.moved(&l.a, &l.b, self.params)
    }

    fn number(&self, e: &Expr) -> Option<Pt> {
        Pt::new(e, self.params)
    }

    pub fn linear(&self, e: &Expr, v: &str) -> Option<Linear> {
        let zero = || Pt::whole(0);
        if !e.uses_var(v) {
            return Some(Linear { a: zero(), b: self.number(e)?, call: None });
        }
        let p = self.params;
        let add = |x: Linear, y: Linear, op: BinOp| -> Option<Linear> {
            let call = match (x.call, y.call) {
                (c, None) => c,
                (None, Some((k, f))) => Some((zero().both(&k, op, p)?, f)),
                (Some((j, f)), Some((k, g))) if f == g => Some((j.both(&k, op, p)?, f)),
                _ => return None,
            };
            Some(Linear { a: x.a.both(&y.a, op, p)?, b: x.b.both(&y.b, op, p)?, call })
        };
        let scale = |x: Linear, k: &Pt, op: BinOp| -> Option<Linear> {
            let call = match x.call {
                Some((c, f)) => Some((c.both(k, op, p)?, f)),
                None => None,
            };
            Some(Linear { a: x.a.both(k, op, p)?, b: x.b.both(k, op, p)?, call })
        };
        match e {
            Expr::Var(_) => Some(Linear { a: Pt::whole(1), b: zero(), call: None }),
            Expr::Neg(a) => scale(self.linear(a, v)?, &Pt::whole(-1), BinOp::Mul),
            Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => add(self.linear(a, v)?, self.linear(b, v)?, *op),
            Expr::Bin(BinOp::Mul, a, b) if !a.uses_var(v) => scale(self.linear(b, v)?, &self.number(a)?, BinOp::Mul),
            Expr::Bin(BinOp::Mul, a, b) if !b.uses_var(v) => scale(self.linear(a, v)?, &self.number(b)?, BinOp::Mul),
            Expr::Bin(BinOp::Div, a, b) if !b.uses_var(v) => scale(self.linear(a, v)?, &self.number(b)?, BinOp::Div),
            Expr::Bin(BinOp::Pow, a, k) if matches!(**k, Expr::Num(1.0)) => self.linear(a, v),
            Expr::Call(..) => Some(Linear { a: zero(), b: zero(), call: Some((Pt::whole(1), e.clone())) }),
            e if e.has_notation() => {
                let open = super::super::sets::expanded(e, p).ok()?;
                if open.has_notation() { None } else { self.linear(&open, v) }
            }
            _ => None,
        }
    }

    /// 関係 l 比べ r（`rel` が None なら ≠）
    fn relation(&self, l: &Expr, rel: Option<Rel>, r: &Expr, v: &str) -> Option<Form> {
        if matches!(l, Expr::Tuple(_)) || matches!(r, Expr::Tuple(_)) {
            return None;
        }
        // x < ∞
        let sign = |e: &Expr| if e.uses_var(v) { None } else { super::super::sets::expanded(e, self.params).ok()?.infinity_sign() };
        match (sign(l), sign(r)) {
            (None, None) => {}
            (None, Some(s)) if self.linear(l, v).is_some_and(|l| l.call.is_none()) => return Some(truth(rel.is_none_or(|r| holds(-s, r)))),
            (Some(s), None) if self.linear(r, v).is_some_and(|l| l.call.is_none()) => return Some(truth(rel.is_none_or(|r| holds(s, r)))),
            _ => return None,
        }
        let d = Expr::Bin(BinOp::Sub, Box::new(l.clone()), Box::new(r.clone()));
        if let Some(line) = self.linear(&d, v) {
            let how = rel.unwrap_or(Rel::Eq);
            let found = match &line.call {
                None => self.first_order(&line, how),
                Some((k, Expr::Call(f, args))) if k.sign()? != 0 => self.call(&line, k, *f, args, how, rel.is_none(), v),
                Some(_) => None,
            };
            if let Some(f) = found {
                return Some(if rel.is_none() { f.not() } else { f });
            }
        }
        let f = self.polynomial(&d, rel.unwrap_or(Rel::Eq), v)?;
        Some(if rel.is_none() { f.not() } else { f })
    }

    fn first_order(&self, l: &Linear, rel: Rel) -> Option<Form> {
        // 0 かどうかがちょうど分からない係数には答えない
        let sign = |p: &Pt| p.sign().or_else(|| p.cmp(&Pt::whole(0), self.params).map(|o| o as i32));
        Some(match sign(&l.a)? {
            0 => truth(holds(sign(&l.b)?, rel)),
            s => {
                let at = Pt::whole(0).both(&l.b, BinOp::Sub, self.params)?.both(&l.a, BinOp::Div, self.params)?;
                ray(if s > 0 { rel } else { turned(rel) }, at)
            }
        })
    }

    /// $k\,f(u)+ax+b$ 比べ 0。`other` は、この後で補集合を取るか（≠）
    #[allow(clippy::too_many_arguments)]
    fn call(&self, l: &Linear, k: &Pt, f: Func, args: &[Expr], rel: Rel, other: bool, v: &str) -> Option<Form> {
        let p = self.params;
        let u = self.linear(args.first()?, v).filter(|u| u.call.is_none())?;
        let alone = l.a.sign()? == 0;
        // f(u) 比べ c
        let c = || Pt::whole(0).both(&l.b, BinOp::Sub, p)?.both(k, BinOp::Div, p);
        let rel = if k.sign()? > 0 { rel } else { turned(rel) };
        match f {
            Func::Floor | Func::Ceil if args.len() == 1 => {
                // ⌈u⌉ = −⌊−u⌋
                let (u, k, rel) = if f == Func::Ceil {
                    let minus = |q: &Pt| Pt::whole(0).both(q, BinOp::Sub, p);
                    (Linear { a: minus(&u.a)?, b: minus(&u.b)?, call: None }, minus(k)?, turned(rel))
                } else {
                    (u, k.clone(), rel)
                };
                if alone {
                    let c = Pt::whole(0).both(&l.b, BinOp::Sub, p)?.both(&k, BinOp::Div, p)?.q?;
                    let (down, one) = (Rat::from(coset::floor(&c)), Rat::ONE);
                    let up = if coset::whole(&c) { c.clone() } else { &down + &one };
                    let at = |q: Rat| Pt::rational(q);
                    let s = match rel {
                        Rel::Eq if coset::whole(&c) => Form::Segs(vec![Seg { lo: Some((at(c.clone()), false)), hi: Some((at(&c + one), true)) }]),
                        Rel::Eq => Form::empty(),
                        Rel::Lt => ray(Rel::Lt, at(up)),
                        Rel::Le => ray(Rel::Lt, at(down + one)),
                        Rel::Gt => ray(Rel::Ge, at(down + one)),
                        Rel::Ge => ray(Rel::Ge, at(up)),
                    };
                    return self.back(&s, &u);
                }
                // k(⌊u⌋ − u) + δ = 0
                let whole = l.a.both(&k.both(&u.a, BinOp::Mul, p)?, BinOp::Add, p)?;
                if rel != Rel::Eq || whole.q.as_ref().is_none_or(|q| !q.is_zero()) {
                    return None;
                }
                let r = l.b.both(&k.both(&u.b, BinOp::Mul, p)?, BinOp::Add, p)?.both(&k, BinOp::Div, p)?.q?;
                if num::sign(&r) < 0 || r >= Rat::ONE {
                    return Some(Form::empty());
                }
                self.back(&Form::Grid(Coset::new(r, Rat::ONE, Primes::none())?), &u)
            }
            Func::Mod if alone && rel == Rel::Eq => {
                let (m, c) = (self.number(args.get(1).filter(|m| !m.uses_var(v))?)?.q?, c()?.q?);
                if num::sign(&m) <= 0 {
                    return None;
                }
                if num::sign(&c) < 0 || c >= m {
                    return Some(Form::empty());
                }
                self.back(&Form::Grid(Coset::new(c, m, Primes::none())?), &u)
            }
            Func::Abs if alone => {
                let c = c()?;
                let minus = Pt::whole(0).both(&c, BinOp::Sub, p)?;
                let s = c.sign().or_else(|| c.cmp(&Pt::whole(0), p).map(|o| o as i32))?;
                let both = |r: Rel| (ray(r, c.clone()), ray(turned(r), minus.clone()));
                let set = match rel {
                    _ if s < 0 => truth(matches!(rel, Rel::Gt | Rel::Ge)),
                    Rel::Eq => Form::Segs(vec![Seg::point(c.clone()), Seg::point(minus.clone())]),
                    Rel::Lt | Rel::Le => both(rel).0.and(both(rel).1),
                    _ => Form::Or(vec![both(rel).0, both(rel).1]),
                };
                self.back(&set, &u)
            }
            // 整数でない数の最大公約数は、値が無い
            Func::Gcd if alone && rel == Rel::Eq && !other => {
                let (x, m) = if args[0].uses_var(v) { (u, &args[1]) } else { (self.linear(&args[1], v).filter(|u| u.call.is_none())?, &args[0]) };
                if m.uses_var(v) {
                    return None;
                }
                let m = num::as_int(&self.number(m)?.q?)?.abs();
                let g = c()?.q.as_ref().and_then(num::as_int)?;
                let turns = i64::try_from(&m).ok().filter(|m| (1..=1000).contains(m))?;
                let each = (0..turns).filter(|k| num::gcd(&Int::from(*k), &m) == g);
                let grids = each.map(|k| Coset::new(Rat::from(k), Rat::from(m.clone()), Primes::none()).map(Form::Grid)).collect::<Option<Vec<_>>>()?;
                self.back(&Form::Or(grids), &x)
            }
            Func::Sin | Func::Cos | Func::Tan if alone && rel == Rel::Eq && !(other && f == Func::Tan) => {
                // u = π(ax + b)
                let pi = Pt { e: Expr::Const(Constant::Pi), v: std::f64::consts::PI, q: None };
                let u = Linear { a: u.a.both(&pi, BinOp::Div, p)?, b: u.b.both(&pi, BinOp::Div, p)?, call: None };
                (u.a.q.is_some() && u.b.q.is_some()).then_some(())?;
                let c = c()?;
                if f != Func::Tan {
                    let size = Pt::new(&Expr::Call(Func::Abs, vec![c.e.clone()]), p)?;
                    if size.cmp(&Pt::whole(1), p)? == Ordering::Greater {
                        return Some(Form::empty());
                    }
                }
                let angle = match f {
                    Func::Cos => c.v.acos(),
                    Func::Sin => c.v.asin(),
                    _ => c.v.atan(),
                } / std::f64::consts::PI;
                let n = (angle * 12.0).round();
                let t = Rat::from(n as i64) / Rat::from(12);
                let there = Expr::Call(f, vec![Expr::Bin(BinOp::Mul, Box::new(super::fraction_expr(&t)), Box::new(pi.e.clone()))]);
                if Pt::new(&there, p)?.cmp(&c, p)? != Ordering::Equal {
                    return None;
                }
                let (starts, turn) = match f {
                    Func::Sin => (vec![t.clone(), Rat::ONE - &t], Rat::from(2)),
                    Func::Cos => (vec![t.clone(), -t.clone()], Rat::from(2)),
                    _ => (vec![t], Rat::ONE),
                };
                let grids = starts.into_iter().map(|s| Coset::new(s, turn.clone(), Primes::none()).map(Form::Grid)).collect::<Option<Vec<_>>>()?;
                self.back(&Form::Or(grids), &u)
            }
            _ => None,
        }
    }

    /// 有理数の係数の多項式の関係 d 比べ 0。根がちょうど書けるものだけ
    fn polynomial(&self, d: &Expr, rel: Rel, v: &str) -> Option<Form> {
        let p = trimmed(self.coefficients(d, v)?);
        let roots = self.roots(&p)?;
        let value = |x: &Rat| p.iter().rev().fold(Rat::ZERO, |s, c| s * x + c);
        if p.len() < 2 {
            return Some(truth(holds(num::sign(&value(&Rat::ZERO)), rel)));
        }
        let mut out: Vec<Seg> = Vec::new();
        if holds(0, rel) {
            out.extend(roots.iter().cloned().map(Seg::point));
        }
        if rel != Rel::Eq {
            for k in 0..=roots.len() {
                let (lo, hi) = (k.checked_sub(1).map(|k| &roots[k]), roots.get(k));
                let near = |p: &Pt| p.q.clone().or_else(|| Rat::try_from(p.v).ok());
                let x = match (lo, hi) {
                    (Some(l), Some(h)) => (near(l)? + near(h)?) / Rat::from(2),
                    (Some(l), None) => near(l)? + Rat::ONE,
                    (None, Some(h)) => near(h)? - Rat::ONE,
                    (None, None) => Rat::ZERO,
                };
                if holds(num::sign(&value(&x)), rel) {
                    let end = |p: Option<&Pt>| p.map(|p| (p.clone(), true));
                    out.push(Seg { lo: end(lo), hi: end(hi) });
                }
            }
        }
        Some(Form::Segs(out))
    }

    /// 多項式の係数（低い次数から）。8 次まで
    fn coefficients(&self, e: &Expr, v: &str) -> Option<Vec<Rat>> {
        const TOP: usize = 8;
        if !e.uses_var(v) {
            return Some(vec![self.number(e)?.q?]);
        }
        let go = |e: &Expr| self.coefficients(e, v);
        let mul = |a: &[Rat], b: &[Rat]| {
            let mut out = vec![Rat::ZERO; a.len() + b.len() - 1];
            for (i, x) in a.iter().enumerate() {
                for (j, y) in b.iter().enumerate() {
                    out[i + j] += x * y;
                }
            }
            (out.len() <= TOP + 1).then_some(out)
        };
        let add = |a: Vec<Rat>, b: Vec<Rat>, s: i32| {
            let at = |v: &[Rat], k: usize| v.get(k).cloned().unwrap_or(Rat::ZERO);
            (0..a.len().max(b.len())).map(|k| at(&a, k) + at(&b, k) * Rat::from(s)).collect::<Vec<Rat>>()
        };
        match e {
            Expr::Var(_) => Some(vec![Rat::ZERO, Rat::ONE]),
            Expr::Neg(a) => Some(add(vec![Rat::ZERO], go(a)?, -1)),
            Expr::Bin(BinOp::Add, a, b) => Some(add(go(a)?, go(b)?, 1)),
            Expr::Bin(BinOp::Sub, a, b) => Some(add(go(a)?, go(b)?, -1)),
            Expr::Bin(BinOp::Mul, a, b) => mul(&go(a)?, &go(b)?),
            Expr::Bin(BinOp::Div, a, b) if !b.uses_var(v) => {
                let k = self.number(b)?.q.filter(|k| !k.is_zero())?;
                Some(go(a)?.into_iter().map(|c| c / &k).collect())
            }
            Expr::Bin(BinOp::Pow, a, k) => {
                let Expr::Num(k) = **k else { return None };
                if k.fract() != 0.0 || !(0.0..=TOP as f64).contains(&k) {
                    return None;
                }
                let a = go(a)?;
                (0..k as usize).try_fold(vec![Rat::ONE], |s, _| mul(&s, &a))
            }
            e if e.has_notation() => {
                let open = super::super::sets::expanded(e, self.params).ok()?;
                if open.has_notation() { None } else { self.coefficients(&open, v) }
            }
            _ => None,
        }
    }

    /// 実数の根の全部（小さい順）。有理数の根を割り、残りが 2 次以下でなければ None
    fn roots(&self, p: &[Rat]) -> Option<Vec<Pt>> {
        let mut p = p.to_vec();
        let mut out: Vec<Pt> = Vec::new();
        while p.len() > 1 && p[0].is_zero() {
            p.remove(0);
            if out.is_empty() {
                out.push(Pt::whole(0));
            }
        }
        while p.len() > 3 {
            let r = rational_root(&p)?;
            // p を (x − r) で割る
            let mut q = vec![Rat::ZERO; p.len() - 1];
            let mut carry = Rat::ZERO;
            for k in (1..p.len()).rev() {
                carry = &p[k] + carry * &r;
                q[k - 1] = carry.clone();
            }
            p = q;
            out.push(Pt::rational(r));
        }
        match p.as_slice() {
            [b, a] => out.push(Pt::rational(-(b / a))),
            [c, b, a] => {
                let d = b * b - a * c * Rat::from(4);
                let (mid, half) = (-(b / a) / Rat::from(2), Rat::ONE / (a * Rat::from(2)).abs());
                if num::sign(&d) >= 0 {
                    for s in [-1, 1] {
                        // mid ± half·√d
                        let root = Expr::Call(Func::Sqrt, vec![super::fraction_expr(&(&d * &half * &half))]);
                        let e = Expr::Bin(if s > 0 { BinOp::Add } else { BinOp::Sub }, Box::new(super::fraction_expr(&mid)), Box::new(root));
                        out.push(Pt::new(&e, self.params)?);
                    }
                }
            }
            _ => {}
        }
        let mut sorted: Vec<Pt> = Vec::new();
        for r in out {
            let mut k = 0;
            let mut same = false;
            while k < sorted.len() {
                match r.cmp(&sorted[k], self.params)? {
                    Ordering::Less => break,
                    Ordering::Equal => {
                        same = true;
                        break;
                    }
                    Ordering::Greater => k += 1,
                }
            }
            if !same {
                sorted.insert(k, r);
            }
        }
        Some(sorted)
    }

    /// 空でないか（部品の並びから）
    pub fn pieces(&self, f: &Form) -> Option<Vec<sums::Piece>> {
        sums::pieces(f, self.params)
    }
}

fn trimmed(mut p: Vec<Rat>) -> Vec<Rat> {
    while p.len() > 1 && p.last().is_some_and(Rat::is_zero) {
        p.pop();
    }
    p
}

/// 0 でない有理数の根を 1 つ（分子は定数の項・分母は最高次の係数の約数）
fn rational_root(p: &[Rat]) -> Option<Rat> {
    let l = p.iter().fold(Int::ONE, |l, c| num::lcm(&l, &coset::den(c)));
    let whole = |c: &Rat| num::as_int(&(c * Rat::from(l.clone())));
    let divisors = |n: Int| -> Option<Vec<Int>> {
        let (f, rest) = num::factor_int(&n, &crate::exact::Budget::new(200_000)).ok()?;
        if rest.is_some() {
            return None;
        }
        let mut out = vec![Int::ONE];
        for (p, e) in f {
            let mut power = Int::ONE;
            let base = out.clone();
            for _ in 0..e {
                power *= &p;
                out.extend(base.iter().map(|d| d * &power));
            }
            if out.len() > 2000 {
                return None;
            }
        }
        Some(out)
    };
    let (tops, bottoms) = (divisors(whole(p.first()?)?)?, divisors(whole(p.last()?)?)?);
    if tops.len() * bottoms.len() > 20_000 {
        return None;
    }
    let zero = |x: &Rat| p.iter().rev().fold(Rat::ZERO, |s, c| s * x + c).is_zero();
    tops.iter().flat_map(|t| bottoms.iter().map(move |b| Rat::from(t.clone()) / Rat::from(b.clone()))).flat_map(|x| [x.clone(), -x]).find(zero)
}
