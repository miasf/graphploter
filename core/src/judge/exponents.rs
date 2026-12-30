//! 累乗 $2^x$・$4^x$・$e^{2x}$ だけでできた文を、$u=2^x$（$u>0$）の多項式の文に置き換える。
//!
//! $x\mapsto b^x$（$b>1$）は、実数の全体から正の数の全体への増加する 1 対 1 なので、直した文の真偽は元の文とちょうど同じ:
//!
//! - $\forall x\in\mathbb R\ 4^x-2^{x+1}+1\ge0$ は $\forall u>0\ u^2-2u+1\ge0$
//! - $\forall x\in\mathbb R\ (4^x-3\cdot2^x+2=0\Leftrightarrow x=0\lor x=1)$ は $\forall u>0\ (u^2-3u+2=0\Leftrightarrow u=1\lor u=2)$
//!
//! 底は、1 つの数 $b$ の整数乗に書ける正の分数だけか、$e$ だけ。$x$ が累乗の外にある等式・不等式は、$x$ と数だけを比べるもの（$x>3$ は $u>8$）だけ

use crate::eval::Params;
use crate::exact::term::{pow, Atom, Term};
use crate::exact::num::{as_int, Int, Rat};
use crate::functions::Func;
use crate::parser::{BinOp, Chain, Constant, Expr, Formula, Rel, SetE};

/// 答えの注
pub(super) const WHY: &str = "2^x のような累乗を 1 つの正の文字 u に置き換えて調べました（x ↦ 2^x は増加する 1 対 1）";

/// 置き換えの底
#[derive(Clone, PartialEq)]
enum Base {
    E,
    /// 1 より大きい分数。ほかの分数の整数乗では書けない
    Number(Rat),
}

struct Put<'a> {
    var: &'a str,
    new: String,
    base: Base,
    /// $u=b^{x/D}$ の D
    step: i64,
}

fn small(q: &Rat) -> Option<i64> {
    as_int(q).and_then(|k| i64::try_from(k).ok()).filter(|k| k.abs() <= 24)
}

/// 分数の係数の 1 次式 kx + d の (k, d)
fn line(e: &Expr, x: &str) -> Option<(Rat, Rat)> {
    if !e.uses_var(x) {
        return Some((Rat::ZERO, super::rational(e)?));
    }
    let number = |e: &Expr| if e.uses_var(x) { None } else { super::rational(e) };
    Some(match e {
        Expr::Var(_) => (Rat::ONE, Rat::ZERO),
        Expr::Neg(a) => {
            let (k, d) = line(a, x)?;
            (-k, -d)
        }
        Expr::Bin(BinOp::Add, a, b) => {
            let (p, q) = (line(a, x)?, line(b, x)?);
            (p.0 + q.0, p.1 + q.1)
        }
        Expr::Bin(BinOp::Sub, a, b) => {
            let (p, q) = (line(a, x)?, line(b, x)?);
            (p.0 - q.0, p.1 - q.1)
        }
        Expr::Bin(BinOp::Mul, a, b) => {
            let (c, e) = number(a).map(|c| (c, b)).or_else(|| number(b).map(|c| (c, a)))?;
            let (k, d) = line(e, x)?;
            (k * c.clone(), d * c)
        }
        Expr::Bin(BinOp::Div, a, b) => {
            let c = number(b).filter(|c| !c.is_zero())?;
            let (k, d) = line(a, x)?;
            (k / c.clone(), d / c)
        }
        _ => return None,
    })
}

/// 正の分数 q（≠ 1）を $b^m$ に（b > 1 は、ほかの分数の累乗でない）
fn primitive(q: &Rat) -> Option<(Rat, i64)> {
    let part = |t: String| t.parse::<u64>().ok().filter(|n| *n > 0);
    let (mut up, mut down) = (part(q.numerator().to_string())?, part(q.denominator().to_string())?);
    let mut powers: Vec<(u64, i64)> = Vec::new();
    let mut p = 2;
    while up > 1 || down > 1 {
        if p > 1000 {
            return None;
        }
        let mut k = 0;
        while up % p == 0 {
            (up, k) = (up / p, k + 1);
        }
        while down % p == 0 {
            (down, k) = (down / p, k - 1);
        }
        if k != 0 {
            powers.push((p, k));
        }
        p += 1;
    }
    let gcd = |mut a: i64, mut b: i64| {
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a.abs()
    };
    let m = powers.iter().fold(0, |g, (_, k)| gcd(g, *k));
    if m == 0 {
        return None;
    }
    let m = if *q > Rat::ONE { m } else { -m };
    let mut b = Rat::ONE;
    for (p, k) in &powers {
        for _ in 0..(k / m).abs() {
            b = if k / m > 0 { b * Rat::from(Int::from(*p)) } else { b / Rat::from(Int::from(*p)) };
        }
    }
    Some((b, m))
}

/// 累乗 `底^(kx+d)` の底・底の指数 m・k・残りの数 底^d
fn power(e: &Expr, x: &str) -> Option<(Base, i64, Rat, Expr)> {
    let (q, up) = match e {
        Expr::Bin(BinOp::Pow, b, up) if up.uses_var(x) && !b.uses_var(x) => (if **b == Expr::Const(Constant::E) { None } else { Some(super::rational(b).filter(|q| *q > Rat::ZERO && *q != Rat::ONE)?) }, &**up),
        Expr::Call(Func::Exp, v) if v.len() == 1 && v[0].uses_var(x) => (None, &v[0]),
        _ => return None,
    };
    let (k, d) = line(up, x)?;
    let shift = |t: Term| super::closed::expr(&t);
    let front = match (&q, d.is_zero()) {
        (_, true) => Expr::Num(1.0),
        (None, _) => Expr::Call(Func::Exp, vec![shift(Term::Num(d))?]),
        (Some(q), _) => shift(pow(Term::Num(q.clone()), Term::Num(d)))?,
    };
    Some(match q {
        None => (Base::E, 1, k, front),
        Some(q) => {
            let (b, m) = primitive(&q)?;
            (Base::Number(b), m, k, front)
        }
    })
}

impl Put<'_> {
    /// 数 c の $b^{c/D}$
    fn image(&self, c: &Expr) -> Option<Expr> {
        if let (Base::E, Expr::Call(Func::Ln, v)) = (&self.base, c) {
            return (self.step == 1 && v.len() == 1 && super::rational(&v[0]).is_some_and(|q| q > Rat::ZERO)).then(|| v[0].clone());
        }
        let c = super::rational(c)? / Rat::from(Int::from(self.step));
        let base = match &self.base {
            Base::E => Term::Atom(Atom::E),
            Base::Number(b) => Term::Num(b.clone()),
        };
        small(&c).or_else(|| (c.denominator().to_string().len() <= 2).then_some(0))?;
        super::closed::expr(&pow(base, Term::Num(c)))
    }

    /// 等式・不等式の並び
    fn chain(&self, exprs: &[Expr]) -> Option<Vec<Expr>> {
        let u = || Expr::Var(self.new.clone());
        let own = |e: &Expr| matches!(e, Expr::Var(v) if v == self.var);
        if exprs.iter().any(own) && exprs.iter().all(|e| own(e) || !e.uses_var(self.var)) {
            return exprs.iter().map(|e| if own(e) { Some(u()) } else { self.image(e) }).collect();
        }
        exprs
            .iter()
            .map(|e| {
                let out = e.rewrite(&|e| {
                    let (_, m, k, front) = power(e, self.var)?;
                    let n = small(&(k * Rat::from(Int::from(m)) * Rat::from(Int::from(self.step))))?;
                    let raised = match n {
                        1 => u(),
                        n if n > 0 => Expr::Bin(BinOp::Pow, Box::new(u()), Box::new(Expr::Num(n as f64))),
                        n => Expr::Bin(BinOp::Div, Box::new(Expr::Num(1.0)), Box::new(Expr::Bin(BinOp::Pow, Box::new(u()), Box::new(Expr::Num(-n as f64))))),
                    };
                    Some(if front == Expr::Num(1.0) { raised } else { Expr::Bin(BinOp::Mul, Box::new(front), Box::new(raised)) })
                });
                (!out.uses_var(self.var)).then_some(out)
            })
            .collect()
    }

    /// $x\in S$ を $u$ の文に（$x\in(3,\infty)$ は $u>8$、$x\in\{0,1\}$ は $u=1\lor u=2$）
    fn member(&self, s: &SetE) -> Option<Formula> {
        let compare = |a: Expr, rel: Rel, b: Expr| Formula::Chain(Chain { exprs: vec![a, b], rels: vec![rel], pos: vec![0, 0] });
        let u = || Expr::Var(self.new.clone());
        Some(match s {
            SetE::Numbers('ℝ') => Formula::True,
            SetE::Empty => Formula::False,
            SetE::Finite(items) => Formula::Or(items.iter().map(|e| Some(compare(u(), Rel::Eq, self.image(e)?))).collect::<Option<_>>()?),
            SetE::Interval { lo, hi, lo_open, hi_open } => {
                let side = |open: &bool| if *open { Rel::Lt } else { Rel::Le };
                let mut all = Vec::new();
                match lo.infinity_sign() {
                    Some(k) if k > 0 => return Some(Formula::False),
                    Some(_) => {}
                    None => all.push(compare(self.image(lo)?, side(lo_open), u())),
                }
                match hi.infinity_sign() {
                    Some(k) if k < 0 => return Some(Formula::False),
                    Some(_) => {}
                    None => all.push(compare(u(), side(hi_open), self.image(hi)?)),
                }
                if all.is_empty() { Formula::True } else { Formula::And(all) }
            }
            _ => return None,
        })
    }

    fn formula(&self, f: &Formula) -> Option<Formula> {
        let go = |f: &Formula| self.formula(f).map(Box::new);
        Some(match f {
            Formula::True | Formula::False => f.clone(),
            Formula::Chain(c) => Formula::Chain(Chain { exprs: self.chain(&c.exprs)?, rels: c.rels.clone(), pos: c.pos.clone() }),
            Formula::Ne(a, b) => {
                let [a, b] = <[Expr; 2]>::try_from(self.chain(&[a.clone(), b.clone()])?).ok()?;
                Formula::Ne(a, b)
            }
            Formula::Not(a) => Formula::Not(go(a)?),
            Formula::And(v) => Formula::And(v.iter().map(|f| self.formula(f)).collect::<Option<_>>()?),
            Formula::Or(v) => Formula::Or(v.iter().map(|f| self.formula(f)).collect::<Option<_>>()?),
            Formula::Iff(a, b) => Formula::Iff(go(a)?, go(b)?),
            Formula::Implies(a, b) => Formula::Implies(go(a)?, go(b)?),
            Formula::In(Expr::Var(v), s) if v == self.var => self.member(s)?,
            _ => return None,
        })
    }
}

/// $x\in A\cap\{t\mid\dots\}$ を、集合の決め方で開いた文。区間・有限集合・$\mathbb R$ への所属は残す
pub(super) fn opened(f: &Formula, x: &str, depth: usize) -> Option<Formula> {
    let go = |f: &Formula| opened(f, x, depth + 1);
    let bx = |f: &Formula| go(f).map(Box::new);
    if depth > 24 {
        return None;
    }
    Some(match f {
        Formula::And(v) => Formula::And(v.iter().map(go).collect::<Option<_>>()?),
        Formula::Or(v) => Formula::Or(v.iter().map(go).collect::<Option<_>>()?),
        Formula::Not(a) => Formula::Not(bx(a)?),
        Formula::Iff(a, b) => Formula::Iff(bx(a)?, bx(b)?),
        Formula::Implies(a, b) => Formula::Implies(bx(a)?, bx(b)?),
        Formula::In(Expr::Var(v), s) if v == x => {
            let of = |s: &SetE| go(&Formula::In(Expr::Var(v.clone()), s.clone()));
            match s {
                SetE::Named(n) => of(&crate::expand::set_def(n)?)?,
                SetE::Inter(a, b) => Formula::And(vec![of(a)?, of(b)?]),
                SetE::Union(a, b) => Formula::Or(vec![of(a)?, of(b)?]),
                SetE::Diff(a, b) => Formula::And(vec![of(a)?, Formula::Not(Box::new(of(b)?))]),
                SetE::Complement(a) => Formula::Not(Box::new(of(a)?)),
                SetE::Builder { point: Expr::Var(p), cond } => go(&cond.rewrite_exprs(&|e| matches!(e, Expr::Var(v) if v == p).then(|| Expr::Var(x.into()))))?,
                _ => f.clone(),
            }
        }
        f => f.clone(),
    })
}

/// 対数だけの文の答えの注
pub(super) const LOGS: &str = "対数を 1 つの文字 u に置き換えて調べました（x ↦ ln x は、正の数の全体から実数の全体への増加する 1 対 1）";

/// $\ln x$・$\log_bx$ だけでできた文 $\forall x>0\ (\ln x>1\Leftrightarrow x>e)$ を、$u=\ln x$ の文に（$x$ が対数の外にある所は、$x$ と数だけの比べ）
pub(super) fn logarithm(f: &Formula, _: &Params) -> Option<Formula> {
    let Formula::Quant { exists, var, range, body } = f else { return None };
    let body = &opened(body, var, 0)?;
    let mut names = Vec::new();
    body.collect_vars(&mut names);
    if names.iter().any(|n| n != var) {
        return None;
    }
    let own = |e: &Expr| matches!(e, Expr::Var(v) if v == var);
    let is_log = |e: &Expr| matches!(e, Expr::Call(Func::Ln, v) if v.len() == 1 && own(&v[0]));
    // 底のある対数 ln x/ln b の底と、底の無い ln x
    let (bases, plain) = (std::cell::RefCell::new(Vec::new()), std::cell::Cell::new(false));
    let _ = body.rewrite_exprs(&|e| match e {
        Expr::Bin(BinOp::Div, a, b) if is_log(a) => match &**b {
            Expr::Call(Func::Ln, q) if q.len() == 1 && !q[0].uses_var(var) => {
                bases.borrow_mut().push(super::rational(&q[0]).as_ref().and_then(primitive));
                Some(Expr::Num(0.0))
            }
            _ => None,
        },
        e if is_log(e) => {
            plain.set(true);
            None
        }
        _ => None,
    });
    let bases: Vec<(Rat, i64)> = bases.into_inner().into_iter().collect::<Option<_>>()?;
    let base = match (bases.first(), plain.get()) {
        (None, true) => Base::E,
        (Some((b, _)), false) if bases.iter().all(|c| c.0 == *b) => Base::Number(b.clone()),
        _ => return None,
    };
    let new = if var == "u" { "v" } else { "u" };
    let u = || Expr::Var(new.into());
    // 数 c > 0 の対数
    let image = |c: &Expr| -> Option<Expr> {
        let by_e = |c: &Expr| match c {
            Expr::Const(Constant::E) => Some(Expr::Num(1.0)),
            Expr::Call(Func::Exp, v) if v.len() == 1 => Some(v[0].clone()),
            Expr::Bin(BinOp::Pow, a, k) if **a == Expr::Const(Constant::E) => Some((**k).clone()),
            _ => None,
        };
        let q = super::rational(c);
        if q.as_ref().is_some_and(|q| *q == Rat::ONE) {
            return Some(Expr::Num(0.0));
        }
        match &base {
            Base::E => by_e(c).or_else(|| q.filter(|q| *q > Rat::ZERO).map(|_| Expr::Call(Func::Ln, vec![c.clone()]))),
            Base::Number(b) => {
                let q = q.filter(|q| *q > Rat::ZERO)?;
                match primitive(&q) {
                    Some((p, k)) if p == *b => Some(Expr::Num(k as f64)),
                    _ => {
                        let ln = |e: Expr| Expr::Call(Func::Ln, vec![e]);
                        Some(Expr::Bin(BinOp::Div, Box::new(ln(c.clone())), Box::new(ln(super::closed::expr(&Term::Num(b.clone()))?))))
                    }
                }
            }
        }
    };
    let side = |exprs: &[Expr]| -> Option<Vec<Expr>> {
        if exprs.iter().any(own) && exprs.iter().all(|e| own(e) || !e.uses_var(var)) {
            return exprs.iter().map(|e| if own(e) { Some(u()) } else { image(e) }).collect();
        }
        exprs
            .iter()
            .map(|e| {
                let out = e.rewrite(&|e| match e {
                    Expr::Bin(BinOp::Div, a, b) if is_log(a) => match &**b {
                        Expr::Call(Func::Ln, q) if q.len() == 1 && !q[0].uses_var(var) => {
                            let (_, m) = primitive(&super::rational(&q[0])?)?;
                            Some(if m == 1 { u() } else { Expr::Bin(BinOp::Div, Box::new(u()), Box::new(Expr::Num(m as f64))) })
                        }
                        _ => None,
                    },
                    e if is_log(e) => Some(u()),
                    _ => None,
                });
                (!out.uses_var(var)).then_some(out)
            })
            .collect()
    };
    fn walk(f: &Formula, side: &dyn Fn(&[Expr]) -> Option<Vec<Expr>>) -> Option<Formula> {
        let go = |f: &Formula| walk(f, side);
        let bx = |f: &Formula| go(f).map(Box::new);
        Some(match f {
            Formula::True | Formula::False => f.clone(),
            Formula::Chain(c) => Formula::Chain(Chain { exprs: side(&c.exprs)?, rels: c.rels.clone(), pos: c.pos.clone() }),
            Formula::Ne(a, b) => {
                let [a, b] = <[Expr; 2]>::try_from(side(&[a.clone(), b.clone()])?).ok()?;
                Formula::Ne(a, b)
            }
            Formula::Not(a) => Formula::Not(bx(a)?),
            Formula::And(v) => Formula::And(v.iter().map(go).collect::<Option<_>>()?),
            Formula::Or(v) => Formula::Or(v.iter().map(go).collect::<Option<_>>()?),
            Formula::Iff(a, b) => Formula::Iff(bx(a)?, bx(b)?),
            Formula::Implies(a, b) => Formula::Implies(bx(a)?, bx(b)?),
            _ => return None,
        })
    }
    // 範囲は正の数の中だけ
    let Some(SetE::Interval { lo, hi, lo_open, hi_open }) = range.as_deref() else { return None };
    let zero = super::rational(lo).is_some_and(|q| q.is_zero());
    if zero && !lo_open {
        return None;
    }
    let low = if zero { Expr::Num(f64::NEG_INFINITY) } else { image(lo)? };
    let high = if hi.infinity_sign() == Some(1) { Expr::Num(f64::INFINITY) } else { image(hi)? };
    let range = SetE::Interval { lo: low, hi: high, lo_open: zero || *lo_open, hi_open: hi.infinity_sign().is_some() || *hi_open };
    Some(Formula::Quant { exists: *exists, var: new.into(), range: Some(Box::new(range)), body: Box::new(walk(body, &side)?) })
}

/// 累乗を 1 文字に置き換えた文。当てはまらなければ None
pub(super) fn substituted(f: &Formula, _: &Params) -> Option<Formula> {
    let Formula::Quant { exists, var, range, body } = f else { return None };
    let body = &opened(body, var, 0)?;
    let mut names = Vec::new();
    body.collect_vars(&mut names);
    if names.iter().any(|n| n != var) {
        return None;
    }
    let found = std::cell::RefCell::new(Vec::new());
    let _ = body.rewrite_exprs(&|e| {
        let p = power(e, var)?;
        found.borrow_mut().push((p.0, p.1, p.2));
        Some(Expr::Num(0.0))
    });
    let found = found.into_inner();
    let base = found.first()?.0.clone();
    if found.iter().any(|p| p.0 != base) {
        return None;
    }
    let step = (1..=12).find(|d| found.iter().all(|(_, m, k)| small(&(k.clone() * Rat::from(Int::from(*m)) * Rat::from(Int::from(*d)))).is_some()))?;
    let put = Put { var, new: if var == "u" { "v".into() } else { "u".into() }, base, step };
    let end = |e: &Expr| match e.infinity_sign() {
        Some(s) if s > 0 => Some(Expr::Num(f64::INFINITY)),
        Some(_) => Some(Expr::Num(0.0)),
        None => put.image(e),
    };
    let range = match range.as_deref() {
        None | Some(SetE::Numbers('ℝ')) => SetE::Interval { lo: Expr::Num(0.0), hi: Expr::Num(f64::INFINITY), lo_open: true, hi_open: true },
        Some(SetE::Interval { lo, hi, lo_open, hi_open }) => SetE::Interval { lo: end(lo)?, hi: end(hi)?, lo_open: *lo_open || lo.infinity_sign().is_some(), hi_open: *hi_open || hi.infinity_sign().is_some() },
        _ => return None,
    };
    Some(Formula::Quant { exists: *exists, var: put.new.clone(), range: Some(Box::new(range)), body: Box::new(put.formula(body)?) })
}
