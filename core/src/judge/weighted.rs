//! 重みつきの相加相乗平均と、それから出る不等式を、指数の文字を残したまま。
//!
//! | 文 | 示し方 |
//! |---|---|
//! | $\frac1p+\frac1q=1\Rightarrow ab\le\frac{a^p}p+\frac{b^q}q$・$xyz=1\Rightarrow x+y+z\ge3$・$e^{\frac{x+y}2}\le\frac{e^x+e^y}2$ | $\sum c_im_i\ge\prod\left(\frac{c_i}{w_i}\right)^{w_i}m_i^{w_i}$（$w_i\ge0,\ \sum w_i=1$）: 指数が合う重み $w_i$ を連立一次方程式で求める |
//! | $\sum_ja_jb_j\le\left(\sum a_j^p\right)^{\frac1p}\left(\sum b_j^q\right)^{\frac1q}$・$(ac+bd)^2\le(a^2+b^2)(c^2+d^2)$ | ヘルダー: $\sum_j\prod_im_{ij}^{w_i}\le\prod_i\left(\sum_jm_{ij}\right)^{w_i}$ |
//! | $\left(\sum_j\lvert u_j+v_j\rvert^p\right)^{\frac1p}\le\left(\sum\lvert u_j\rvert^p\right)^{\frac1p}+\left(\sum\lvert v_j\rvert^p\right)^{\frac1p}$ | ミンコフスキー（$p\ge1$）: 左辺の成分が、右辺の成分の和 |
//!
//! 条件の等式は、先に 1 つの文字について解いて代入する（[`eliminated`]。$q=\frac p{p-1}$・$z=\frac1{xy}$）。
//! 範囲の端（$a=0$・$t=1$）は、両辺がそこまで連続なので、端を除いた範囲で示せば足りる。
//! どれも「真」と示すだけで、示せなくても偽とは言わない

use super::canon::{Canon, Mono, DIM};
use super::monotone::{chain, quant};
use crate::diff::{add, div, mul, neg, sub};
use crate::eval::Params;
use crate::exact::mpoly::{Frac, MPoly};
use crate::exact::num::Rat;
use crate::functions::Func;
use crate::parser::{BinOp, Chain, Constant, Expr, Formula, Rel, SetE};

/// 項・因子の数の目安
const PARTS: usize = 6;

pub(super) type Letter = (String, Option<SetE>);

/// ∀ と条件をほどいた文: 文字と範囲・条件・結論
pub(super) struct Page {
    pub letters: Vec<Letter>,
    pub given: Vec<Formula>,
    pub core: Formula,
}

pub(super) fn read(f: &Formula) -> Option<Page> {
    let (mut letters, mut given, mut at) = (Vec::<Letter>::new(), Vec::new(), f);
    loop {
        match at {
            Formula::Quant { exists: false, var, range, body } => {
                if letters.iter().any(|l| l.0 == *var) {
                    return None;
                }
                let range = match range.as_deref() {
                    None | Some(SetE::Numbers('ℝ')) => None,
                    Some(s @ SetE::Interval { .. }) => Some(s.clone()),
                    _ => return None,
                };
                letters.push((var.clone(), range));
                at = body;
            }
            Formula::Implies(p, q) => {
                given.extend(crate::logic::conjuncts(p).into_iter().cloned());
                at = q;
            }
            _ => break,
        }
    }
    (!letters.is_empty()).then(|| Page { letters, given, core: at.clone() })
}

impl Page {
    pub(super) fn back(&self) -> Formula {
        self.stated(self.core.clone())
    }

    /// 同じ文字・条件の下の、別の結論
    fn stated(&self, core: Formula) -> Formula {
        let mut given = self.given.clone();
        let body = match given.len() {
            0 => core,
            1 => Formula::Implies(Box::new(given.remove(0)), Box::new(core)),
            _ => Formula::Implies(Box::new(Formula::And(given)), Box::new(core)),
        };
        self.letters.iter().rev().fold(body, |b, (v, r)| quant(v, r.as_ref(), b))
    }

    /// 結論に出る文字だけの条件で、いつも成り立つか（条件を落とすと強い文になるので、真ならそのまま真）
    pub(super) fn ask(&self, core: Formula, params: &Params) -> bool {
        let mut used = Vec::new();
        core.collect_vars(&mut used);
        // 条件でつながる文字も
        loop {
            let before = used.len();
            for g in &self.given {
                let mut v = Vec::new();
                g.collect_vars(&mut v);
                if v.iter().any(|n| used.contains(n)) {
                    v.into_iter().for_each(|n| if !used.contains(&n) { used.push(n) });
                }
            }
            if used.len() == before {
                break;
            }
        }
        let inside = |f: &Formula| {
            let mut v = Vec::new();
            f.collect_vars(&mut v);
            v.iter().any(|n| used.contains(n))
        };
        let small = Page {
            letters: self.letters.iter().filter(|l| used.contains(&l.0)).cloned().collect(),
            given: self.given.iter().filter(|g| inside(g)).cloned().collect(),
            core,
        };
        super::holds(&small.back(), params) == Some(true)
    }

    /// 条件を満たす値が無いと分かるか（文字の有理式の条件だけ）
    fn never(&self, params: &Params) -> bool {
        let plain = |g: &Formula| matches!(g, Formula::Chain(c) if c.exprs.iter().all(rational_form)) || matches!(g, Formula::Ne(a, b) if rational_form(a) && rational_form(b));
        if !self.given.iter().all(plain) {
            return false;
        }
        let mut used = Vec::new();
        self.given.iter().for_each(|g| g.collect_vars(&mut used));
        let core = if self.given.len() == 1 { self.given[0].clone() } else { Formula::And(self.given.clone()) };
        let none = self.letters.iter().filter(|l| used.contains(&l.0)).rev().fold(Formula::Not(Box::new(core)), |b, (v, r)| quant(v, r.as_ref(), b));
        super::holds(&none, params) == Some(true)
    }

    fn ask_sign(&self, e: &Expr, rel: Rel, params: &Params) -> bool {
        if let Some(q) = super::rational(e) {
            return match rel {
                Rel::Gt => q > Rat::ZERO,
                Rel::Ge => q >= Rat::ZERO,
                Rel::Lt => q < Rat::ZERO,
                Rel::Le => q <= Rat::ZERO,
                Rel::Eq => q.is_zero(),
            };
        }
        self.ask(chain(e.clone(), rel, num(0.0)), params)
    }

    /// 開いた範囲の中で正か（形から。分からなければ、文字の有理式だけを問う）
    fn positive(&self, e: &Expr, params: &Params) -> bool {
        let go = |e: &Expr| self.positive(e, params);
        match e {
            Expr::Num(v) => *v > 0.0,
            Expr::Const(c) => matches!(c, Constant::E | Constant::Pi),
            Expr::Var(v) => match self.letters.iter().find(|l| l.0 == *v) {
                Some((_, Some(SetE::Interval { lo: Expr::Num(lo), lo_open, .. }))) if *lo > 0.0 || *lo == 0.0 && *lo_open => true,
                Some(_) => self.ask_sign(e, Rel::Gt, params),
                None => params.get(v).is_some_and(|c| c.im == 0.0 && c.re > 0.0),
            },
            Expr::Call(Func::Exp, _) => true,
            Expr::Call(Func::Sqrt | Func::Cbrt, a) => go(&a[0]),
            Expr::Bin(BinOp::Add | BinOp::Mul | BinOp::Div, a, b) if go(a) && go(b) => true,
            Expr::Bin(BinOp::Pow, a, _) if go(a) => true,
            e => rational_form(e) && self.ask_sign(e, Rel::Gt, params),
        }
    }
}

fn num(v: f64) -> Expr {
    Expr::Num(v)
}

fn pow(a: Expr, b: Expr) -> Expr {
    Expr::Bin(BinOp::Pow, Box::new(a), Box::new(b))
}

fn one() -> Frac {
    Frac::constant(DIM, Rat::ONE)
}

/// 文字と数の、足す・引く・掛ける・割る・整数乗だけの式か
fn rational_form(e: &Expr) -> bool {
    match e {
        Expr::Num(v) => v.is_finite(),
        Expr::Var(_) => true,
        Expr::Neg(a) => rational_form(a),
        Expr::Bin(BinOp::Pow, a, k) => rational_form(a) && matches!(**k, Expr::Num(n) if n.fract() == 0.0),
        Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div, a, b) => rational_form(a) && rational_form(b),
        _ => false,
    }
}

// ---------------------------------------------------------------- 条件の等式を解く

/// 円周率を、文字として扱うときの名前
pub(super) const PI: &str = "#pi";

/// 文字の有理式（円周率も 1 つの文字）
pub(super) fn fraction(e: &Expr, names: &[String]) -> Option<Frac> {
    let n = names.len();
    Some(match e {
        Expr::Num(_) => Frac::constant(n, super::rational(e)?),
        Expr::Const(Constant::Pi) => Frac::of(MPoly::var(n, names.iter().position(|m| m == PI)?)),
        Expr::Var(v) => Frac::of(MPoly::var(n, names.iter().position(|m| m == v)?)),
        Expr::Neg(a) => {
            let a = fraction(a, names)?;
            Frac { num: a.num.neg(), den: a.den }
        }
        Expr::Bin(op, a, b) => {
            let a = fraction(a, names)?;
            if *op == BinOp::Pow {
                let k = super::rational(b).filter(Rat::is_int)?;
                return a.pow(i64::try_from(k.numerator()).ok().filter(|k| k.abs() <= 12)?).ok()?;
            }
            let b = fraction(b, names)?;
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

fn rat_expr(q: &Rat) -> Expr {
    super::literal::written(q)
}

/// 多項式を式に
pub(super) fn poly_expr(p: &MPoly, names: &[String]) -> Expr {
    let mut out: Option<Expr> = None;
    for (e, c) in p.t.iter().rev() {
        let minus = *c < Rat::ZERO;
        let size = if minus { -c.clone() } else { c.clone() };
        let mut m = if size == Rat::ONE { None } else { Some(rat_expr(&size)) };
        for (i, k) in e.iter().enumerate().filter(|(_, k)| **k > 0) {
            let v = if names[i] == PI { Expr::Const(Constant::Pi) } else { Expr::Var(names[i].clone()) };
            let v = if *k == 1 { v } else { pow(v, num(f64::from(*k))) };
            m = Some(match m {
                Some(m) => mul(m, v),
                None => v,
            });
        }
        let m = m.unwrap_or(num(1.0));
        out = Some(match (out, minus) {
            (None, false) => m,
            (None, true) => neg(m),
            (Some(o), false) => add(o, m),
            (Some(o), true) => sub(o, m),
        });
    }
    out.unwrap_or(num(0.0))
}

fn frac_expr(f: &Frac, names: &[String]) -> Expr {
    match f.den.as_constant() {
        Some(c) if c == Rat::ONE => poly_expr(&f.num, names),
        _ => div(poly_expr(&f.num, names), poly_expr(&f.den, names)),
    }
}

/// 文字 `i` の 1 次式 $Av+B$ の $(A,B)$
fn linear_in(p: &MPoly, i: usize) -> Option<(MPoly, MPoly)> {
    let (mut a, mut b) = (MPoly::zero(p.n), MPoly::zero(p.n));
    for (e, c) in &p.t {
        match e[i] {
            0 => b.t.insert(e.clone(), c.clone()),
            1 => {
                let mut e = e.clone();
                e[i] = 0;
                a.t.insert(e, c.clone())
            }
            _ => return None,
        };
    }
    (!a.is_zero()).then_some((a, b))
}

/// 等式の条件を、1 つの文字について解いて代入した、同じ真偽の文: $\frac1p+\frac1q=1$ なら $q=\frac p{p-1}$（$q$ の範囲は条件に残す）
pub(super) fn eliminated(f: &Formula, params: &Params) -> Option<Formula> {
    let mut page = read(f)?;
    let mut hit = false;
    // a = b = c は 2 つの等式
    page.given = page
        .given
        .iter()
        .flat_map(|g| match g {
            Formula::Chain(c) if c.rels.len() > 1 && c.rels.iter().all(|r| *r == Rel::Eq) => c.exprs.windows(2).map(|w| chain(w[0].clone(), Rel::Eq, w[1].clone())).collect(),
            g => vec![g.clone()],
        })
        .collect();
    while let Some(next) = solved(&page, params) {
        page = next;
        hit = true;
    }
    (hit && !page.letters.is_empty()).then(|| page.back())
}

fn solved(page: &Page, params: &Params) -> Option<Page> {
    let names: Vec<String> = page.letters.iter().map(|l| l.0.clone()).chain([PI.to_string()]).collect();
    let uses = |s: &Option<SetE>, v: &str| s.as_ref().is_some_and(|s| {
        let mut n = Vec::new();
        s.collect_vars(&mut n);
        n.iter().any(|n| n == v)
    });
    for (at, g) in page.given.iter().enumerate() {
        let Formula::Chain(Chain { exprs, rels, .. }) = g else { continue };
        let ([l, r], [Rel::Eq]) = (&exprs[..], &rels[..]) else { continue };
        let Some(gap) = fraction(&sub(l.clone(), r.clone()), &names) else { continue };
        let rest = Page {
            letters: page.letters.clone(),
            given: page.given.iter().enumerate().filter(|(k, _)| *k != at).map(|(_, g)| g.clone()).collect(),
            core: Formula::True,
        };
        let nonzero = |p: &MPoly| p.as_constant().is_some_and(|c| !c.is_zero()) || rest.ask(Formula::Ne(poly_expr(p, &names), num(0.0)), params);
        // 等式の両辺に、いつも値がある
        if !nonzero(&gap.den) {
            continue;
        }
        // 後ろの文字から（条件つきの文の x + y + z = 1 なら z）
        for (i, (v, range)) in page.letters.iter().enumerate().rev() {
            if page.letters.iter().any(|(_, r)| uses(r, v)) {
                continue;
            }
            let Some((a, b)) = linear_in(&gap.num, i) else { continue };
            let mut more = Vec::new();
            if !nonzero(&a) {
                // A = 0 のときは、等式が成り立たないこと（B ≠ 0）が言えれば、A ≠ 0 を条件に足す
                let zero = chain(poly_expr(&a, &names), Rel::Eq, num(0.0));
                let never = Formula::Implies(Box::new(zero), Box::new(Formula::Ne(poly_expr(&b, &names), num(0.0))));
                if !rest.ask(never, params) {
                    continue;
                }
                more.push(Formula::Ne(poly_expr(&a, &names), num(0.0)));
            }
            // B/A の、先頭の符号をそろえて
            let lead = a.t.iter().next_back().is_some_and(|(_, c)| *c < Rat::ZERO);
            let (up, down) = if lead { (b, a.neg()) } else { (b.neg(), a) };
            let value = match down.as_constant() {
                Some(c) => poly_expr(&up.scale(&(Rat::ONE / c)), &names),
                None => div(poly_expr(&up, &names), poly_expr(&down, &names)),
            };
            let put = |f: &Formula| crate::logic::substitute(f, &|n| (n == v).then(|| value.clone()));
            let mut given: Vec<Formula> = rest.given.iter().map(put).collect();
            if let Some(SetE::Interval { lo, hi, lo_open, hi_open }) = range {
                if lo.infinity_sign().is_none() {
                    given.push(chain(value.clone(), if *lo_open { Rel::Gt } else { Rel::Ge }, lo.clone()));
                }
                if hi.infinity_sign().is_none() {
                    given.push(chain(value.clone(), if *hi_open { Rel::Lt } else { Rel::Le }, hi.clone()));
                }
            }
            given.extend(more);
            let letters: Vec<Letter> = page.letters.iter().filter(|l| l.0 != *v).cloned().collect();
            return Some(Page { letters, given, core: put(&page.core) });
        }
    }
    None
}

// ---------------------------------------------------------------- 示し方

pub(super) const WHY: &str = "重みつきの相加相乗平均の不等式の形に直して確かめました";
const EMPTY: &str = "条件を満たす値が無いので、「ならば」の文は成り立ちます";
const HOLDER: &str = "ヘルダーの不等式（コーシー・シュワルツの不等式を含む）の形に直して確かめました";
const MINKOWSKI: &str = "ミンコフスキーの不等式（ノルムの三角不等式）の形に直して確かめました";

/// 真と示せたら、その注
pub(super) fn shown(f: &Formula, params: &Params) -> Option<&'static str> {
    let page = read(f)?;
    if let Some(why) = jensen(&page, params) {
        return Some(why);
    }
    if super::convexity::means(&page, params) {
        return Some(super::convexity::WHY);
    }
    if !page.given.is_empty() && page.never(params) {
        return Some(EMPTY);
    }
    let Formula::Chain(Chain { exprs, rels, .. }) = &page.core else { return None };
    let ([l, r], [rel]) = (&exprs[..], &rels[..]) else { return None };
    let (low, high) = match rel {
        Rel::Le => (l, r),
        Rel::Ge => (r, l),
        _ => return None,
    };
    if page.letters.len() < 2 || page.letters.len() > DIM {
        return None;
    }
    let open = |e: &Expr| {
        let e = crate::expand::expand(e, params).ok()?;
        // √u = u^{1/2}・e^u
        Some(super::monotone::exponentials(&roots(&e)))
    };
    let (low, high) = (open(low)?, open(high)?);
    // この道に関わる形（べき・指数関数）か、条件のある積だけ
    if !raised(&low) && !raised(&high) && page.given.len() != 1 {
        return None;
    }
    let page = page.opened(&low, &high, params)?;
    if !raised(&low) && !raised(&high) {
        return (constrained(&page, &low, &high, params) == Some(true)).then_some(WHY);
    }
    if constrained(&page, &low, &high, params) == Some(true) {
        return Some(WHY);
    }
    if normed(&page, &low, &high, params) {
        return Some(MINKOWSKI);
    }
    let (page, low, high) = page.sizes(low, high, params)?;
    let names: Vec<String> = page.letters.iter().map(|l| l.0.clone()).collect();
    let value = |n: &str| params.get(n).filter(|c| c.im == 0.0).and_then(|c| super::literal::exact(c.re));
    let positive = |e: &Expr| page.positive(e, params);
    let canon = Canon { names: &names, value: &value, positive: &positive };
    if super::convexity::shown(&page, &low, &high, &canon, params) {
        return Some(super::convexity::WHY);
    }
    let way = Way { page: &page, names: &names, canon: &canon, params };
    if way.hoelder(&low, &high) == Some(true) {
        return Some(HOLDER);
    }
    (way.means(&low, &high) == Some(true)).then_some(WHY)
}

/// 根号を分数乗に
fn roots(e: &Expr) -> Expr {
    e.rewrite(&|x| match x {
        Expr::Call(Func::Sqrt, a) => Some(pow(roots(&a[0]), num(0.5))),
        Expr::Call(Func::Cbrt, a) => Some(pow(roots(&a[0]), div(num(1.0), num(3.0)))),
        Expr::Call(Func::Surd, a) if a.len() == 2 => Some(pow(roots(&a[0]), div(num(1.0), a[1].clone()))),
        _ => None,
    })
}

/// 整数乗・分数乗・文字の指数・文字の分母があるか
fn raised(e: &Expr) -> bool {
    let hit = std::cell::Cell::new(false);
    let _ = e.rewrite(&|x| {
        hit.set(hit.get() || matches!(x, Expr::Bin(BinOp::Pow, ..) | Expr::Call(Func::Exp | Func::Ln, _)) || matches!(x, Expr::Bin(BinOp::Div, _, b) if !matches!(**b, Expr::Num(_))));
        None
    });
    hit.get()
}

/// 式の中の `v` の偶奇: `v` の符号を変えて、値が同じなら 0、符号だけ変わるなら 1
fn parity(e: &Expr, v: &str) -> Option<u8> {
    if !e.uses_var(v) {
        return Some(0);
    }
    match e {
        Expr::Var(_) => Some(1),
        Expr::Neg(a) => parity(a, v),
        Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => parity(a, v).filter(|k| parity(b, v) == Some(*k)),
        Expr::Bin(BinOp::Mul | BinOp::Div, a, b) => Some((parity(a, v)? + parity(b, v)?) % 2),
        Expr::Bin(BinOp::Pow, a, k) if !k.uses_var(v) => match (parity(a, v)?, &**k) {
            (0, _) => Some(0),
            (1, Expr::Num(n)) if n.fract() == 0.0 => Some(n.rem_euclid(2.0) as u8),
            _ => None,
        },
        Expr::Call(Func::Abs, a) => parity(&a[0], v).map(|_| 0),
        _ => None,
    }
}

impl Page {
    /// 端を除いた範囲の文に（両辺が端まで連続で、条件が 1 次式のとき）
    fn opened(&self, low: &Expr, high: &Expr, params: &Params) -> Option<Page> {
        let mut shut = Vec::new();
        let mut letters = Vec::new();
        for (v, r) in &self.letters {
            letters.push((v.clone(), match r {
                Some(SetE::Interval { lo, hi, lo_open, hi_open }) => {
                    if !lo_open && lo.infinity_sign().is_none() || !hi_open && hi.infinity_sign().is_none() {
                        shut.push(v.clone());
                    }
                    Some(SetE::Interval { lo: lo.clone(), hi: hi.clone(), lo_open: true, hi_open: true })
                }
                r => r.clone(),
            }));
        }
        let mut given = Vec::new();
        for g in &self.given {
            match g {
                Formula::Chain(c) if c.rels.iter().all(|r| *r != Rel::Eq) => {
                    let mut c = c.clone();
                    if c.rels.iter().any(|r| matches!(r, Rel::Le | Rel::Ge)) {
                        g.collect_vars(&mut shut);
                        // 1 次式の条件の集まりは凸なので、内側の点があれば、内側の閉包に全部が入る
                        let names: Vec<String> = self.letters.iter().map(|l| l.0.clone()).collect();
                        let flat = |e: &Expr| fraction(e, &names).is_some_and(|f| f.den.as_constant().is_some() && f.num.t.keys().all(|k| k.iter().sum::<u32>() <= 1));
                        if !c.exprs.iter().all(flat) {
                            return None;
                        }
                    }
                    c.rels.iter_mut().for_each(|r| *r = if matches!(r, Rel::Le | Rel::Lt) { Rel::Lt } else { Rel::Gt });
                    given.push(Formula::Chain(c));
                }
                g @ (Formula::Chain(_) | Formula::Ne(..)) => given.push(g.clone()),
                // 使わない条件（落とすと強い文になる）
                _ => {}
            }
        }
        let page = Page { letters, given, core: Formula::True };
        if shut.is_empty() {
            return Some(page);
        }
        // 等式の条件が残っていると、端を除いた範囲の閉包に全部は入らない
        if page.given.iter().any(|g| matches!(g, Formula::Chain(c) if c.rels.contains(&Rel::Eq))) {
            return None;
        }
        if ![low, high].iter().all(|e| page.reaches(e, &shut, self, params)) {
            return None;
        }
        // 端を除くと空になる条件では、何も言えない
        let wide = |r: &Option<SetE>| match r {
            Some(SetE::Interval { lo, hi, .. }) => {
                let end = |e: &Expr| crate::logic::end_value(e, params).or(e.infinity_sign().map(|s| f64::from(s) * f64::INFINITY));
                matches!((end(lo), end(hi)), (Some(a), Some(b)) if a < b)
            }
            _ => true,
        };
        if !page.letters.iter().all(|l| wide(&l.1)) {
            return None;
        }
        if page.given.is_empty() {
            return Some(page);
        }
        let core = if page.given.len() == 1 { page.given[0].clone() } else { Formula::And(page.given.clone()) };
        let some = page.letters.iter().rev().fold(core, |b, (v, r)| Formula::Quant { exists: true, var: v.clone(), range: r.clone().map(Box::new), body: Box::new(b) });
        (super::holds(&some, params) == Some(true)).then_some(page)
    }

    /// 端のある文字 `shut` の、端まで連続な式か（`whole` は、端の入った元の文）
    fn reaches(&self, e: &Expr, shut: &[String], whole: &Page, params: &Params) -> bool {
        let uses = |e: &Expr| shut.iter().any(|v| e.uses_var(v));
        let go = |e: &Expr| self.reaches(e, shut, whole, params);
        if !uses(e) {
            return true;
        }
        match e {
            Expr::Var(_) => true,
            Expr::Neg(a) => go(a),
            Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => go(a) && go(b),
            Expr::Bin(BinOp::Div, a, b) => go(a) && (!uses(b) || rational_form(b) && whole.ask_sign(b, Rel::Gt, params)),
            // 底が端で 0 になりうるなら指数は正の定まった数、指数が端まで動くなら底は端の無い正の数
            Expr::Bin(BinOp::Pow, a, k) => {
                if uses(k) {
                    // 底が 0 になりうるなら、指数は端まで正（$a^p$ は $a\ge0,\ p\ge1$ で連続）
                    go(a) && go(k) && (whole.positive(a, params) || whole.positive(k, params) && whole.ask_sign(a, Rel::Ge, params))
                } else {
                    go(a) && self.positive(k, params)
                }
            }
            Expr::Call(Func::Exp | Func::Abs, a) => go(&a[0]),
            _ => false,
        }
    }

    /// 範囲の無い文字の、大きさだけの文に: 左辺を項ごとの絶対値で上から押さえ、右辺がどの文字の符号にもよらないとき、文字を正の数として示せば足りる
    fn sizes(self, low: Expr, high: Expr, params: &Params) -> Option<(Page, Expr, Expr)> {
        let exponent_only = |v: &str| {
            let bare = |e: &Expr| e.rewrite(&|x| matches!(x, Expr::Call(Func::Exp, _)).then(|| num(1.0)));
            !bare(&low).uses_var(v) && !bare(&high).uses_var(v)
        };
        let free: Vec<String> = self.letters.iter().filter(|l| l.1.is_none() && !exponent_only(&l.0)).map(|l| l.0.clone()).collect();
        if free.is_empty() {
            return Some((self, low, high));
        }
        if self.given.iter().any(|g| {
            let mut v = Vec::new();
            g.collect_vars(&mut v);
            v.iter().any(|n| free.contains(n))
        }) || !free.iter().all(|v| parity(&high, v) == Some(0)) {
            return None;
        }
        let low = if free.iter().all(|v| parity(&low, v) == Some(0)) { low } else { above(&low)? };
        // どの文字の符号にもよらない式の中の |m| は、文字が正なら m（m が文字の積のとき）
        let bare = |e: &Expr| e.rewrite(&|x| match x {
            Expr::Call(Func::Abs, a) if product(&a[0]) => Some(plain(&a[0])),
            _ => None,
        });
        let positive = SetE::Interval { lo: num(0.0), hi: num(f64::INFINITY), lo_open: true, hi_open: true };
        let letters = self.letters.iter().map(|(v, r)| (v.clone(), if free.contains(v) { Some(positive.clone()) } else { r.clone() })).collect();
        // 0 の所は、連続なので
        let up = |k: &Expr| self.positive(k, params);
        if !(bounded(&low, &free, &up) && bounded(&high, &free, &up)) {
            return None;
        }
        Some((Page { letters, ..self }, bare(&low), bare(&high)))
    }
}

/// 文字と数の積（符号つき）か
fn product(e: &Expr) -> bool {
    match e {
        Expr::Num(_) | Expr::Var(_) => true,
        Expr::Neg(a) => product(a),
        Expr::Bin(BinOp::Mul, a, b) => product(a) && product(b),
        Expr::Bin(BinOp::Div, a, b) => product(a) && matches!(**b, Expr::Num(v) if v != 0.0),
        _ => false,
    }
}

/// 積の、符号を除いた大きさ
fn plain(e: &Expr) -> Expr {
    e.rewrite(&|x| match x {
        Expr::Neg(a) => Some(plain(a)),
        Expr::Num(v) if *v < 0.0 => Some(num(-v)),
        _ => None,
    })
}

/// 項ごとの絶対値で上から押さえた式（和・積・整数乗・絶対値だけ）
fn above(e: &Expr) -> Option<Expr> {
    Some(match e {
        Expr::Num(v) => num(v.abs()),
        Expr::Var(_) => e.clone(),
        Expr::Neg(a) => above(a)?,
        Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => add(above(a)?, above(b)?),
        Expr::Bin(BinOp::Mul, a, b) => mul(above(a)?, above(b)?),
        Expr::Bin(BinOp::Div, a, b) if matches!(**b, Expr::Num(v) if v != 0.0) => div(above(a)?, above(b)?),
        Expr::Bin(BinOp::Pow, a, k) if matches!(**k, Expr::Num(n) if n.fract() == 0.0 && n > 0.0) => pow(above(a)?, (**k).clone()),
        Expr::Call(Func::Abs, a) => above(&a[0])?,
        _ => return None,
    })
}

/// 文字が 0 でも値のある、連続な式か（割る式・指数に文字が無く、指数は正の数か、ほかの文字）
fn bounded(e: &Expr, free: &[String], up: &dyn Fn(&Expr) -> bool) -> bool {
    let uses = |e: &Expr| free.iter().any(|v| e.uses_var(v));
    let go = |e: &Expr| bounded(e, free, up);
    match e {
        _ if !uses(e) => true,
        Expr::Var(_) => true,
        Expr::Neg(a) => go(a),
        Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => go(a) && go(b),
        Expr::Bin(BinOp::Div, a, b) => go(a) && !uses(b),
        Expr::Bin(BinOp::Pow, a, k) => go(a) && !uses(k) && up(k),
        Expr::Call(Func::Abs, a) => go(&a[0]),
        _ => false,
    }
}

struct Way<'a> {
    page: &'a Page,
    names: &'a [String],
    canon: &'a Canon<'a>,
    params: &'a Params,
}

impl Way<'_> {
    fn mono(&self, m: &Mono) -> Option<Expr> {
        m.expr(&|f| frac_expr(f, self.names))
    }

    fn sign(&self, e: &Expr, rel: Rel) -> bool {
        self.page.ask_sign(e, rel, self.params)
    }

    /// 係数の符号
    fn coefficient(&self, m: &Mono, rel: Rel) -> bool {
        self.sign(&frac_expr(&m.r, self.names), rel)
    }

    /// 重みつきの相加相乗平均
    fn means(&self, low: &Expr, high: &Expr) -> Option<bool> {
        let all = self.pieces(&sub(high.clone(), low.clone()))?;
        if all.is_empty() {
            return Some(true);
        }
        if !(2..=PARTS + 1).contains(&all.len()) || !all.iter().all(Mono::positive_bases) {
            return None;
        }
        let mut minus = Vec::new();
        let mut parts = Vec::new();
        for m in all {
            if self.coefficient(&m, Rel::Ge) {
                parts.push(m);
            } else if minus.len() < PARTS && self.coefficient(&m, Rel::Le) {
                minus.push(m.negated());
            } else {
                return None;
            }
        }
        let target = match minus.as_slice() {
            [] => return Some(true),
            [one] => one.clone(),
            // 引く項が 2 つ以上なら、足す項を分け合って
            many => return self.shared(&parts, many),
        };
        // 指数にだけ出る文字は 1 次の係数を、ほかの文字はべきの指数を比べる
        let (bases, ups) = self.roles(parts.iter().chain([&target]));
        let split = |m: &Mono| m.split(&bases, &ups);
        let parts = parts.iter().map(split).collect::<Option<Vec<_>>>()?;
        let (goal, c0) = split(&target)?;
        // 係数そのものが重みか
        let sum = |w: &[Frac]| w.iter().try_fold(Frac::constant(DIM, Rat::ZERO), |s, x| super::canon::plus(&s, x));
        let fits = |w: &[Frac]| -> Option<bool> {
            if !super::canon::same(&sum(w)?, &one()) {
                return Some(false);
            }
            for k in 0..goal.len() {
                let got = w.iter().zip(&parts).map(|(w, p)| super::canon::times(w, &p.0[k])).collect::<Option<Vec<_>>>()?;
                if !super::canon::same(&sum(&got)?, &goal[k]) {
                    return Some(false);
                }
            }
            Some(true)
        };
        let own: Option<Vec<Frac>> = parts.iter().map(|p| p.1.plain()).collect();
        let weights = match own {
            Some(w) if fits(&w) == Some(true) => w,
            _ => self.weights(&parts.iter().map(|p| p.0.clone()).collect::<Vec<_>>(), &goal)?,
        };
        if fits(&weights) != Some(true) {
            return None;
        }
        // 重みが 0 の項は、使わない（0 以上の項なので、右辺に残っていてよい）
        let used: Vec<(&Frac, &Mono)> = weights.iter().zip(&parts).filter(|(w, _)| !w.num.is_zero()).map(|(w, p)| (w, &p.1)).collect();
        if !used.iter().all(|(w, _)| self.sign(&frac_expr(w, self.names), Rel::Ge)) {
            return None;
        }
        let ratio = |w: &Frac, c: &Mono| c.times(&Mono::of(super::canon::lowest(w.inv()?)));
        let each = used.iter().map(|(w, c)| ratio(w, c)).collect::<Option<Vec<_>>>()?;
        let equal = |a: &Mono, b: &Mono| super::canon::gathered(vec![a.clone(), b.negated()]).is_some_and(|v| v.is_empty());
        let bound = if each.windows(2).all(|w| equal(&w[0], &w[1])) {
            each.first()?.clone()
        } else {
            if !used.iter().all(|(w, _)| self.sign(&frac_expr(w, self.names), Rel::Gt)) {
                return None;
            }
            each.iter().zip(&used).try_fold(Mono::of(one()), |p, (k, (w, _))| p.times(&k.power(w)?))?
        };
        if equal(&bound, &c0) {
            return Some(true);
        }
        let (a, b) = (self.mono(&c0)?, self.mono(&bound)?);
        Some(self.page.ask(chain(a, Rel::Le, b), self.params))
    }

    /// 引く項 $d_jm_j$ ごとの重み $w_{ij}$（指数から 1 通りに決まる）で $d_jm_j\le\sum_id_jw_{ij}m_i$ と押さえ、足す項の係数が足りるか
    fn shared(&self, parts: &[Mono], minus: &[Mono]) -> Option<bool> {
        let (bases, ups) = self.roles(parts.iter().chain(minus));
        let split = |m: &Mono| m.split(&bases, &ups);
        let parts = parts.iter().map(split).collect::<Option<Vec<_>>>()?;
        let minus = minus.iter().map(split).collect::<Option<Vec<_>>>()?;
        let rows: Vec<Vec<Frac>> = parts.iter().map(|p| p.0.clone()).collect();
        let mut left = parts.iter().map(|p| p.1.plain()).collect::<Option<Vec<_>>>()?;
        for (goal, d) in &minus {
            let d = d.plain()?;
            for (w, c) in self.weights(&rows, goal)?.iter().zip(left.iter_mut()) {
                if !self.sign(&frac_expr(w, self.names), Rel::Ge) {
                    return None;
                }
                *c = super::canon::plus(c, &super::canon::minus(&super::canon::times(w, &d)?))?;
            }
        }
        Some(left.iter().all(|c| self.sign(&frac_expr(c, self.names), Rel::Ge)))
    }

    /// 式を開いた項の和。係数の有理式も、底にだけ出る文字の単項式ごとに分ける
    fn pieces(&self, e: &Expr) -> Option<Vec<Mono>> {
        let all = self.canon.terms(e)?;
        let (bases, _) = self.roles(all.iter());
        let mut out = Vec::new();
        for m in all {
            out.extend(m.by_letters(&bases)?);
        }
        Some(out)
    }

    /// べきの底にだけ出る文字と、e の指数にだけ 1 次で出る文字
    fn roles<'b>(&self, all: impl Iterator<Item = &'b Mono>) -> (Vec<usize>, Vec<usize>) {
        let all: Vec<&Mono> = all.collect();
        let mut inside = vec![false; self.names.len()];
        let mut above = vec![false; self.names.len()];
        let mut below = vec![false; self.names.len()];
        for m in &all {
            m.places(&mut below, &mut above, &mut inside);
        }
        let of = |want: &dyn Fn(usize) -> bool| (0..self.names.len()).filter(|i| want(*i)).collect::<Vec<_>>();
        (of(&|i| below[i] && !above[i] && !inside[i]), of(&|i| above[i] && !below[i] && !inside[i]))
    }

    /// $\sum w_i=1$ と、文字ごとの $\sum w_ie_{ik}=g_k$ の、ただ 1 つの解
    fn weights(&self, rows: &[Vec<Frac>], goal: &[Frac]) -> Option<Vec<Frac>> {
        use super::canon::{lowest, minus, plus, times};
        let n = rows.len();
        // 式の並び: 係数 n 個と右辺
        let mut m: Vec<Vec<Frac>> = vec![(0..=n).map(|_| one()).collect()];
        for (k, g) in goal.iter().enumerate() {
            m.push(rows.iter().map(|r| r[k].clone()).chain([g.clone()]).collect());
        }
        let zero = |f: &Frac| f.num.is_zero();
        for c in 0..n {
            let at = (c..m.len()).find(|r| !zero(&m[*r][c]))?;
            m.swap(c, at);
            let by = lowest(m[c][c].inv()?);
            m[c] = m[c].iter().map(|x| times(x, &by)).collect::<Option<_>>()?;
            for r in 0..m.len() {
                if r != c && !zero(&m[r][c]) {
                    let k = minus(&m[r][c]);
                    let row = m[c].clone();
                    m[r] = m[r].iter().zip(&row).map(|(x, y)| plus(x, &times(y, &k)?)).collect::<Option<_>>()?;
                }
            }
        }
        if m[n..].iter().any(|r| !zero(&r[n])) {
            return None;
        }
        Some(m[..n].iter().map(|r| r[n].clone()).collect())
    }

    /// ヘルダー
    fn hoelder(&self, low: &Expr, high: &Expr) -> Option<bool> {
        // 左辺の外側のべき P^m
        let (inner, outer) = match low {
            Expr::Bin(BinOp::Pow, a, k) if self.pieces(a).is_some_and(|t| t.len() > 1) => ((**a).clone(), (**k).clone()),
            e => (e.clone(), num(1.0)),
        };
        if !self.page.positive(&outer, self.params) {
            return None;
        }
        let left = self.pieces(&inner)?;
        if !(2..=4).contains(&left.len()) || !left.iter().all(Mono::positive_bases) || !left.iter().all(|m| self.coefficient(m, Rel::Ge)) {
            return None;
        }
        let mut factors = Vec::new();
        self.factors(high, &num(1.0), &mut factors)?;
        let outer = self.canon.plain(&outer)?;
        let down = super::canon::lowest(outer.inv()?);
        // 単項式の因子は、まとめて定数倍に
        let mut constant = Mono::of(one());
        let mut sums: Vec<(Vec<Mono>, Frac)> = Vec::new();
        for (e, k) in factors {
            let t = self.pieces(&e)?;
            let k = super::canon::times(&self.canon.plain(&k)?, &down)?;
            match t.as_slice() {
                [m] if m.positive_bases() => constant = constant.times(&m.power(&k)?)?,
                _ => sums.push((t, k)),
            }
        }
        if !(1..=3).contains(&sums.len()) || sums.iter().any(|(t, _)| t.len() < left.len() || t.len() > 4 || !t.iter().all(Mono::positive_bases) || !t.iter().all(|m| self.coefficient(m, Rel::Gt))) {
            return None;
        }
        let total = sums.iter().try_fold(Frac::constant(DIM, Rat::ZERO), |s, (_, k)| super::canon::plus(&s, k))?;
        if !super::canon::same(&total, &one()) || !sums.iter().all(|(_, k)| self.sign(&frac_expr(k, self.names), Rel::Ge)) {
            return None;
        }
        // 右辺の項の w 乗を先に作り、左辺の項 1 つずつに、違う番号の組を割り当てる
        let powers = sums.iter().map(|(t, k)| t.iter().map(|m| m.power(k)).collect::<Option<Vec<_>>>()).collect::<Option<Vec<_>>>()?;
        let mut taken: Vec<Vec<bool>> = powers.iter().map(|p| vec![false; p.len()]).collect();
        Some(assign(&left, &constant, &powers, &mut taken))
    }

    /// 積の因子と、その指数
    fn factors(&self, e: &Expr, k: &Expr, out: &mut Vec<(Expr, Expr)>) -> Option<()> {
        match e {
            Expr::Bin(BinOp::Mul, a, b) => {
                self.factors(a, k, out)?;
                self.factors(b, k, out)
            }
            Expr::Bin(BinOp::Div, a, b) if self.pieces(b).is_some_and(|t| t.len() == 1) => {
                self.factors(a, k, out)?;
                out.push(((**b).clone(), neg(k.clone())));
                Some(())
            }
            Expr::Bin(BinOp::Pow, a, p) if self.page.positive(a, self.params) => self.factors(a, &mul(k.clone(), (**p).clone()), out),
            e => {
                out.push((e.clone(), k.clone()));
                (out.len() <= PARTS).then_some(())
            }
        }
    }
}

/// 左辺の項を、右辺の和の、番号の違う項の積に割り当てられるか
fn assign(left: &[Mono], constant: &Mono, powers: &[Vec<Mono>], taken: &mut [Vec<bool>]) -> bool {
    let Some((first, rest)) = left.split_first() else { return true };
    fn pick(at: usize, now: Mono, first: &Mono, rest: &[Mono], constant: &Mono, powers: &[Vec<Mono>], taken: &mut [Vec<bool>]) -> bool {
        if at == powers.len() {
            let same = super::canon::gathered(vec![now, first.negated()]).is_some_and(|v| v.is_empty());
            return same && assign(rest, constant, powers, taken);
        }
        for j in 0..powers[at].len() {
            if taken[at][j] {
                continue;
            }
            taken[at][j] = true;
            let hit = now.times(&powers[at][j]).is_some_and(|m| pick(at + 1, m, first, rest, constant, powers, taken));
            taken[at][j] = false;
            if hit {
                return true;
            }
        }
        false
    }
    // 割り当てを探す間、前の項が使った番号は `taken` に残っている
    pick(0, constant.clone(), first, rest, constant, powers, taken)
}

// ---------------------------------------------------------------- 和の決まった項の積

/// 条件 $\sum c_im_i=C$（$\le C$。項は文字の単項式で、どれも 0 以上）の下での、単項式の上限: $t=\prod m_i^{\alpha_i}$ なら
/// $\lvert t\rvert\le\prod\left(\frac{C\alpha_i}{\alpha c_i}\right)^{\alpha_i}$（$\alpha=\sum\alpha_i$）。$x^2+y^2+z^2=3\Rightarrow xyz\le1$
fn constrained(page: &Page, low: &Expr, high: &Expr, params: &Params) -> Option<bool> {
    let [Formula::Chain(Chain { exprs, rels, .. })] = page.given.as_slice() else { return None };
    let ([l, r], [rel]) = (&exprs[..], &rels[..]) else { return None };
    let (sum, total) = match rel {
        Rel::Eq | Rel::Lt | Rel::Le => (l, r),
        Rel::Gt | Rel::Ge => (r, l),
    };
    let most = supremum(page, sum, total, low, params).or_else(|| dual(page, sum, total, low, params))?;
    Some(page.ask(chain(most, Rel::Le, high.clone()), params))
}

/// 条件 $\sum c_jx_j^k=C$（$\le C$。$c_j>0$）の下での $\sum d_jx_j^m$（$0<m<k$）の上限: ヘルダーの不等式から
/// $C^{\frac mk}\left(\sum\lvert d_j\rvert^{\frac k{k-m}}c_j^{-\frac m{k-m}}\right)^{\frac{k-m}k}$。$x^2+y^2=25\Rightarrow3x+4y\le25$・$x^3+y^3=2\Rightarrow x+y\le2$
fn dual(page: &Page, sum: &Expr, total: &Expr, term: &Expr, params: &Params) -> Option<Expr> {
    let names: Vec<String> = page.letters.iter().map(|l| l.0.clone()).collect();
    let poly = |e: &Expr| {
        let f = fraction(&crate::expand::expand(e, params).ok()?, &names)?;
        let c = f.den.as_constant().filter(|c| !c.is_zero())?;
        Some(f.num.scale(&(Rat::ONE / c)))
    };
    let total = poly(total)?.as_constant().filter(|c| *c > Rat::ZERO)?;
    // 文字ごとの、同じべきの係数
    let pure = |p: &MPoly| -> Option<(u32, Vec<Rat>)> {
        let (mut up, mut c) = (None, vec![Rat::ZERO; names.len()]);
        for (e, a) in &p.t {
            let i = e.iter().position(|k| *k > 0)?;
            if e.iter().sum::<u32>() != e[i] || *up.get_or_insert(e[i]) != e[i] {
                return None;
            }
            c[i] = a.clone();
        }
        Some((up?, c))
    };
    let ((k, c), (m, d)) = (pure(&poly(sum)?)?, pure(&poly(term)?)?);
    let positive = |i: usize| matches!(&page.letters[i].1, Some(SetE::Interval { lo: Expr::Num(lo), .. }) if *lo >= 0.0);
    if m >= k || (0..names.len()).any(|i| c[i] < Rat::ZERO || c[i].is_zero() && !d[i].is_zero() || !c[i].is_zero() && k % 2 == 1 && !positive(i)) {
        return None;
    }
    let ratio = |a: u32, b: u32| rat_expr(&(Rat::from(a) / Rat::from(b)));
    let raise = |q: &Rat, a: u32| (0..a).fold(Rat::ONE, |x, _| x * q);
    let used: Vec<(Rat, &Rat)> = d.iter().zip(&c).filter(|(d, _)| !d.is_zero()).map(|(d, c)| (if *d < Rat::ZERO { -d.clone() } else { d.clone() }, c)).collect();
    // 指数が整数か、係数がどれも 1 なら、1 つの根号に
    if k - m == 1 || used.iter().all(|(d, c)| *d == Rat::ONE && **c == Rat::ONE) {
        let all = used.iter().fold(Rat::ZERO, |s, (d, c)| s + raise(d, if k - m == 1 { k } else { 1 }) / raise(c, if k - m == 1 { m } else { 1 }));
        return Some(pow(rat_expr(&(raise(&total, m) * raise(&all, k - m))), ratio(1, k)));
    }
    let all = used.iter().map(|(d, c)| div(pow(rat_expr(d), ratio(k, k - m)), pow(rat_expr(c), ratio(m, k - m)))).reduce(add)?;
    Some(mul(pow(rat_expr(&total), ratio(m, k)), pow(all, ratio(k - m, k))))
}

fn supremum(page: &Page, sum: &Expr, total: &Expr, term: &Expr, params: &Params) -> Option<Expr> {
    let names: Vec<String> = page.letters.iter().map(|l| l.0.clone()).collect();
    let total = fraction(&crate::expand::expand(total, params).ok()?, &names)?.num.as_constant().filter(|c| *c > Rat::ZERO)?;
    let poly = |e: &Expr| {
        let f = fraction(&crate::expand::expand(e, params).ok()?, &names)?;
        let c = f.den.as_constant().filter(|c| !c.is_zero())?;
        Some(f.num.scale(&(Rat::ONE / c)))
    };
    let (sum, term) = (poly(sum)?, poly(term)?);
    let (goal, k) = term.t.iter().next().filter(|_| term.len() == 1)?;
    let positive = |i: usize| matches!(&page.letters[i].1, Some(SetE::Interval { lo: Expr::Num(lo), .. }) if *lo >= 0.0);
    // どの項も 0 以上（正の係数の、偶数乗か 0 以上の文字の単項式）
    let parts: Vec<(&crate::exact::terms::Exps, &Rat)> = sum.t.iter().collect();
    if parts.len() > PARTS || !parts.iter().all(|(e, c)| **c > Rat::ZERO && e.iter().enumerate().all(|(i, k)| k % 2 == 0 || positive(i))) {
        return None;
    }
    // Σ α_i e_i = goal の、ただ 1 つの解
    let n = parts.len();
    let mut rows: Vec<Vec<Rat>> = (0..names.len()).map(|v| parts.iter().map(|(e, _)| Rat::from(e[v])).chain([Rat::from(goal[v])]).collect()).collect();
    for c in 0..n {
        let at = (c..rows.len()).find(|r| !rows[*r][c].is_zero())?;
        rows.swap(c, at);
        let by = rows[c][c].clone();
        rows[c].iter_mut().for_each(|x| *x /= &by);
        for r in 0..rows.len() {
            if r != c && !rows[r][c].is_zero() {
                let k = rows[r][c].clone();
                let row = rows[c].clone();
                rows[r].iter_mut().zip(&row).for_each(|(x, y)| *x -= k.clone() * y);
            }
        }
    }
    if rows[n..].iter().any(|r| !r[n].is_zero()) {
        return None;
    }
    let alpha: Vec<Rat> = rows[..n].iter().map(|r| r[n].clone()).collect();
    if alpha.iter().any(|a| *a < Rat::ZERO) {
        return None;
    }
    let all = alpha.iter().fold(Rat::ZERO, |s, a| s + a);
    if all.is_zero() {
        return None;
    }
    let size = if *k < Rat::ZERO { -k.clone() } else { k.clone() };
    let mut out = rat_expr(&size);
    for (a, (_, c)) in alpha.iter().zip(&parts).filter(|(a, _)| !a.is_zero()) {
        out = mul(out, pow(rat_expr(&(total.clone() * a / (all.clone() * *c))), rat_expr(a)));
    }
    Some(out)
}

/// $\exists x,y,z\,(x^2+y^2+z^2=3\land xyz=\frac32)$ が、積の上限から偽と分かるか
pub(super) fn out_of_reach(f: &Formula, params: &Params) -> bool {
    let go = || -> Option<bool> {
        let (mut letters, mut at) = (Vec::<Letter>::new(), f);
        while let Formula::Quant { exists: true, var, range, body } = at {
            let range = match range.as_deref() {
                None | Some(SetE::Numbers('ℝ')) => None,
                Some(s @ SetE::Interval { .. }) => Some(s.clone()),
                _ => return None,
            };
            letters.push((var.clone(), range));
            at = body;
        }
        let parts = crate::logic::conjuncts(at);
        let sides: Vec<(&Expr, &Expr)> = parts
            .iter()
            .filter_map(|g| match g {
                Formula::Chain(Chain { exprs, rels, .. }) if rels == &[Rel::Eq] => Some((&exprs[0], &exprs[1])),
                _ => None,
            })
            .collect();
        if letters.len() < 2 || sides.len() < 2 {
            return None;
        }
        let page = Page { letters, given: Vec::new(), core: Formula::True };
        for (i, (sum, total)) in sides.iter().enumerate() {
            for (j, (a, b)) in sides.iter().enumerate() {
                if i == j {
                    continue;
                }
                for (term, value) in [(a, b), (b, a)] {
                    let Some(most) = supremum(&page, sum, total, term, params) else { continue };
                    let size = Expr::Call(Func::Abs, vec![(*value).clone()]);
                    if crate::belongs::holds(&chain(most, Rel::Lt, size), params) == Some(true) {
                        return Some(true);
                    }
                }
            }
        }
        None
    };
    go() == Some(true)
}

// ---------------------------------------------------------------- イェンセン

const JENSEN: &str = "重みの和が 1 で、関数が範囲で下に凸（上に凸）なので、イェンセンの不等式から";

/// 名前の付いた関数の $f(\sum w_ix_i)\le\sum w_if(x_i)$（$w_i\ge0,\ \sum w_i=1$）
fn jensen(page: &Page, params: &Params) -> Option<&'static str> {
    let Formula::Chain(Chain { exprs, rels, .. }) = &page.core else { return None };
    let ([l, r], [rel]) = (&exprs[..], &rels[..]) else { return None };
    let (curve, chord, down) = match (l, r, rel) {
        (c @ Expr::Apply { primes: 0, .. }, s, Rel::Le) => (c, s, true),
        (c @ Expr::Apply { primes: 0, .. }, s, Rel::Ge) => (c, s, false),
        (s, c @ Expr::Apply { primes: 0, .. }, Rel::Ge) => (c, s, true),
        (s, c @ Expr::Apply { primes: 0, .. }, Rel::Le) => (c, s, false),
        _ => return None,
    };
    let Expr::Apply { name, args, .. } = curve else { return None };
    let [middle] = args.as_slice() else { return None };
    let mut terms = Vec::new();
    flat_sum(chord, &mut terms);
    // w f(x)
    let each = terms
        .iter()
        .map(|t| {
            let own = |e: &Expr| match e {
                Expr::Apply { name: n, primes: 0, args } if n == name && args.len() == 1 => Some(args[0].clone()),
                _ => None,
            };
            if let Some(x) = own(t) {
                return Some((num(1.0), x));
            }
            match t {
                Expr::Bin(BinOp::Mul, a, b) => own(b).map(|x| ((**a).clone(), x)).or_else(|| own(a).map(|x| ((**b).clone(), x))),
                Expr::Bin(BinOp::Div, a, b) => own(a).map(|x| (div(num(1.0), (**b).clone()), x)),
                _ => None,
            }
        })
        .collect::<Option<Vec<_>>>()?;
    if each.len() < 2 {
        return None;
    }
    let names: Vec<String> = page.letters.iter().map(|l| l.0.clone()).collect();
    // 点はどれも、同じ範囲を動く文字
    let ranges: Vec<Option<SetE>> = each.iter().map(|(_, x)| if let Expr::Var(v) = x { page.letters.iter().find(|l| l.0 == *v).map(|l| l.1.clone()) } else { None }).collect::<Option<_>>()?;
    if ranges.windows(2).any(|w| w[0] != w[1]) {
        return None;
    }
    // 重みの和が 1 と、中の点が重みつきの平均。条件の等式 1 つの倍まで
    let total = each.iter().map(|x| x.0.clone()).reduce(add)?;
    let mean = each.iter().map(|(w, x)| mul(w.clone(), x.clone())).reduce(add)?;
    if !fraction(&sub(middle.clone(), mean), &names)?.num.is_zero() {
        return None;
    }
    let gap = fraction(&sub(total.clone(), num(1.0)), &names)?.num;
    let given = |g: &Formula| matches!(g, Formula::Chain(c) if c.rels == [Rel::Eq] && fraction(&sub(c.exprs[0].clone(), c.exprs[1].clone()), &names).is_some_and(|f| f.den.as_constant().is_some() && (f.num == gap || f.num == gap.neg())));
    if !gap.is_zero() && !page.given.iter().any(given) {
        return None;
    }
    if !each.iter().all(|(w, _)| page.ask_sign(w, Rel::Ge, params)) {
        return None;
    }
    let v = "x′";
    let g = super::monotone::exponentials(&crate::expand::expand(&Expr::Apply { name: name.clone(), primes: 0, args: vec![Expr::Var(v.into())] }, params).ok()?);
    let range = ranges[0].clone();
    if !super::monotone::smooth(&g, v, range.as_ref(), params) {
        return None;
    }
    let bend = super::monotone::exponentials(&crate::diff::diff_n(&g, v, 2).ok()?);
    let rel = if down { Rel::Ge } else { Rel::Le };
    (super::monotone::told(&quant(v, range.as_ref(), chain(bend, rel, num(0.0))), params) == Some(true)).then_some(JENSEN)
}

// ---------------------------------------------------------------- ミンコフスキー

/// $\left(\sum_j\lvert B_j\rvert^p\right)^{\frac1p}$ の、成分 $B_j$ と $p$（$\lvert B\rvert$ は成分 1 つ・$p=1$）
struct Norm {
    parts: Vec<Expr>,
    p: Expr,
}

fn flat_sum(e: &Expr, out: &mut Vec<Expr>) {
    match e {
        Expr::Bin(BinOp::Add, a, b) => {
            flat_sum(a, out);
            flat_sum(b, out);
        }
        e => out.push(e.clone()),
    }
}

fn norm(e: &Expr, page: &Page, params: &Params) -> Option<Norm> {
    let (sum, outer) = match e {
        Expr::Bin(BinOp::Pow, a, k) => (&**a, (**k).clone()),
        _ => return None,
    };
    let mut terms = Vec::new();
    flat_sum(sum, &mut terms);
    let mut p: Option<Expr> = None;
    let mut parts = Vec::new();
    for t in terms {
        let Expr::Bin(BinOp::Pow, b, k) = &t else { return None };
        if *p.get_or_insert((**k).clone()) != **k {
            return None;
        }
        let even = matches!(**k, Expr::Num(n) if n.rem_euclid(2.0) == 0.0);
        let size = match &**b {
            Expr::Call(Func::Abs, a) => a[0].clone(),
            b if even || page.positive(b, params) => b.clone(),
            _ => return None,
        };
        parts.push(size);
    }
    let p = p?;
    let names: Vec<String> = page.letters.iter().map(|l| l.0.clone()).collect();
    let back = fraction(&sub(mul(outer, p.clone()), num(1.0)), &names)?;
    (back.num.is_zero() && (1..=3).contains(&parts.len())).then_some(Norm { parts, p })
}

fn normed(page: &Page, low: &Expr, high: &Expr, params: &Params) -> bool {
    let go = || -> Option<bool> {
        let mut terms = Vec::new();
        flat_sum(high, &mut terms);
        if !(2..=3).contains(&terms.len()) {
            return None;
        }
        let left = norm(low, page, params)?;
        let right = terms.iter().map(|t| norm(t, page, params)).collect::<Option<Vec<_>>>()?;
        if right.iter().any(|n| n.p != left.p || n.parts.len() != left.parts.len()) || !page.ask_sign(&sub(left.p.clone(), num(1.0)), Rel::Ge, params) {
            return None;
        }
        let names: Vec<String> = page.letters.iter().map(|l| l.0.clone()).collect();
        let of = |e: &Expr| fraction(e, &names);
        let goal = left.parts.iter().map(of).collect::<Option<Vec<_>>>()?;
        let given = right.iter().map(|n| n.parts.iter().map(of).collect::<Option<Vec<_>>>()).collect::<Option<Vec<_>>>()?;
        // 左辺の成分 1 つずつに、右辺のどれかの成分を（符号も選んで）
        let signs = 1usize << given.len();
        let fits = |g: &Frac, pick: &[&Frac]| {
            (0..signs).any(|s| {
                let sum = pick.iter().enumerate().try_fold(Frac { num: g.num.neg(), den: g.den.clone() }, |a, (k, f)| {
                    a.add(&if s >> k & 1 == 1 { Frac { num: f.num.neg(), den: f.den.clone() } } else { (*f).clone() }).ok()
                });
                sum.is_some_and(|f| f.num.is_zero())
            })
        };
        let n = goal.len();
        let orders: Vec<Vec<usize>> = match n {
            1 => vec![vec![0]],
            2 => vec![vec![0, 1], vec![1, 0]],
            _ => vec![vec![0, 1, 2], vec![0, 2, 1], vec![1, 0, 2], vec![1, 2, 0], vec![2, 0, 1], vec![2, 1, 0]],
        };
        let ways = orders.len().pow(given.len() as u32);
        Some((0..ways).any(|w| {
            (0..n).all(|j| {
                let pick: Vec<&Frac> = given.iter().enumerate().map(|(k, v)| &v[orders[w / orders.len().pow(k as u32) % orders.len()][j]]).collect();
                fits(&goal[j], &pick)
            })
        }))
    };
    go() == Some(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(s: &str) -> bool {
        let f = crate::parser::parse_formula(s, &[]).unwrap_or_else(|e| panic!("{s}: {}", e.message));
        let p = Params::default();
        let g = eliminated(&f, &p).unwrap_or(f);
        shown(&g, &p).is_some()
    }

    #[test]
    fn weighted_means_and_their_children() {
        let pos = |v: &str| v.chars().map(|c| format!("@forall({c}∈(0,∞)) ")).collect::<String>();
        let pq = "@forall(p∈(1,∞)) @forall(q∈(1,∞)) ";
        for (head, s, want) in [
            (format!("{pq}{}", pos("ab")), "1/p+1/q=1⇒a*b<=a^p/p+b^q/q", true),
            (format!("{pq}{}", pos("ab")), "1/p+1/q=1⇒a*b<=a^p/p+b^q/(2q)", false),
            (format!("{pq}{}", pos("ab")), "1/p+1/q=1⇒2*a*b<=a^p/p+b^q/q", false),
            (pos("xyz"), "x*y*z=1⇒x+y+z>=3", true),
            (pos("xyz"), "x*y*z=1⇒x+y+z>=4", false),
            (pos("ab"), "a^(1/3)*b^(2/3)<=(a+2b)/3", true),
            (pos("ab"), "a^(1/3)*b^(2/3)<=(2a+b)/3", false),
            (format!("@forall(t∈[0,1]) {}", pos("ab")), "a^t*b^(1-t)<=t*a+(1-t)*b", true),
            (format!("@forall(t∈[0,1]) {}", pos("ab")), "a^t*b^(1-t)<=t*b+(1-t)*a", false),
            ("@forall(x) @forall(y) ".into(), "e^((x+y)/2)<=(e^x+e^y)/2", true),
            ("@forall(x) @forall(y) ".into(), "e^((x+y)/2)<=(e^x+e^y)/3", false),
            (format!("{pq}{}", pos("abcd")), "1/p+1/q=1⇒a*c+b*d<=(a^p+b^p)^(1/p)*(c^q+d^q)^(1/q)", true),
            (format!("{pq}{}", pos("abcd")), "1/p+1/q=1⇒a*c+b*d<=(a^p+b^p)^(1/p)*(c^p+d^p)^(1/p)", false),
            ("@forall(a) @forall(b) @forall(c) @forall(d) ".into(), "(a*c+b*d)^2<=(a^2+b^2)*(c^2+d^2)", true),
            ("@forall(a) @forall(b) @forall(c) @forall(d) ".into(), "(a*c+b*d)^2<=(a^2+b^2)*(c^2+2d)", false),
            (format!("@forall(p∈[1,∞)) {}", pos("abcd")), "((a+c)^p+(b+d)^p)^(1/p)<=(a^p+b^p)^(1/p)+(c^p+d^p)^(1/p)", true),
            (format!("@forall(p∈(0,1)) {}", pos("abcd")), "((a+c)^p+(b+d)^p)^(1/p)<=(a^p+b^p)^(1/p)+(c^p+d^p)^(1/p)", false),
        ] {
            assert_eq!(told(&format!("{head}{s}")), want, "{head}{s}");
        }
    }
}
