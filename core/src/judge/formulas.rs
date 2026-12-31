//! 範囲つきの文字の恒等式を、式の計算で示す: $\forall a,b>0\ \ln(ab)=\ln a+\ln b$・$\forall x\in[-1,1]\ \arcsin x+\arccos x=\frac\pi2$・
//! $\forall x\in(-\frac\pi2,\frac\pi2)\ 1+\tan^2x=\frac1{\cos^2x}$。三角関数の 1 次の和の上下（$\sin x+\cos x\le\sqrt2$）は振幅で。
//!
//! 真と言うのは、範囲のどこでも両辺に値があると示せて（対数の中は正・分母は 0 でない・$\arcsin$ の中は $[-1,1]$）、
//! 規則で開いた両辺の差が式の計算だけで 0 になるとき。偽と言うのは、範囲の中の分数の点で両辺の値がはっきり違うとき。
//! [`super::decide`] がほかの道で決められなかった文だけに使う

use super::{Answer, Params};
use crate::functions::Func;
use crate::parser::{BinOp, Chain, Constant, Expr, Formula, Rel, SetE};
use num_complex::Complex64 as C;

/// 動く文字と範囲
struct Letter {
    name: String,
    range: Option<SetE>,
    /// 整数だけを動くか
    whole: bool,
    /// 下の端の値と、そこが開いているか
    low: (f64, bool),
    high: (f64, bool),
}

struct Page<'a> {
    letters: Vec<Letter>,
    params: &'a Params,
}

pub(super) fn decide(f: &Formula, params: &Params) -> Option<Answer> {
    // 積分などを開いたときの注を、行に残さない
    crate::expand::isolated(|| judged(f, params, false, &std::cell::Cell::new(false)))
}

/// 番号を動く文字のある恒等式 $\forall m,n\in\mathbb N\ \frac{q^{m+n}}{q^m}=q^n$ も。ほかの道が決められなかったときだけ
pub(super) fn counted(f: &Formula, params: &Params) -> bool {
    crate::expand::isolated(|| judged(f, params, true, &std::cell::Cell::new(false))).is_some_and(|a| matches!(a, Answer::Known(true, _)))
}

/// 積分・無限和が閉じた形になって、両辺の値のはっきり違う点が見つかった文の、その点。項を足していく道は長い
pub(super) fn missed(f: &Formula, params: &Params) -> Option<Vec<(String, String)>> {
    let hit = std::cell::Cell::new(false);
    match crate::expand::isolated(|| judged(f, params, false, &hit)) {
        Some(Answer::Known(false, at)) if hit.get() && !at.is_empty() => Some(at),
        _ => None,
    }
}

fn judged(f: &Formula, params: &Params, any: bool, hit: &std::cell::Cell<bool>) -> Option<Answer> {
    let (mut letters, mut at): (Vec<Letter>, _) = (Vec::new(), f);
    while let Formula::Quant { exists: false, var, range, body } = at {
        let end = |e: &Expr| value(e, params).filter(|v| v.im == 0.0).map(|v| v.re);
        // 端がほかの文字のとき（t < λ）は、数の範囲は決めない
        let ends = |s: &SetE| -> Option<((f64, bool), (f64, bool))> {
            let SetE::Interval { lo, hi, lo_open, hi_open } = s else { return None };
            let moving = |e: &Expr| letters.iter().any(|l| e.uses_var(&l.name));
            let one = |e: &Expr, far: f64| if moving(e) { Some(far) } else { edge(e).or_else(|| end(e)) };
            Some(((one(lo, f64::NEG_INFINITY)?, *lo_open || moving(lo)), (one(hi, f64::INFINITY)?, *hi_open || moving(hi))))
        };
        let mut whole = true;
        let (low, high) = match range.as_deref() {
            None | Some(SetE::Numbers('ℝ')) => {
                whole = false;
                ((f64::NEG_INFINITY, true), (f64::INFINITY, true))
            }
            Some(s @ SetE::Interval { .. }) => {
                whole = false;
                ends(s)?
            }
            Some(SetE::Numbers('ℕ')) => ((1.0, false), (f64::INFINITY, true)),
            Some(SetE::Numbers('ℤ')) => ((f64::NEG_INFINITY, true), (f64::INFINITY, true)),
            Some(SetE::Inter(a, b)) => match (&**a, &**b) {
                (SetE::Numbers(c @ ('ℤ' | 'ℕ')), s) | (s, SetE::Numbers(c @ ('ℤ' | 'ℕ'))) => {
                    let (low, high) = ends(s)?;
                    (if *c == 'ℕ' && low.0 < 1.0 { (1.0, false) } else { low }, high)
                }
                _ => return None,
            },
            _ => return None,
        };
        if letters.iter().any(|l| l.name == *var) {
            return None;
        }
        letters.push(Letter { name: var.clone(), range: range.as_deref().cloned(), whole, low, high });
        at = body;
    }
    let Formula::Chain(c) = at else { return None };
    if letters.is_empty() || letters.len() > 4 || !c.exprs.iter().all(|e| super::literal::faithful(&endless(e))) {
        return None;
    }
    let page = Page { letters, params };
    if c.rels.iter().all(|r| *r == Rel::Eq) {
        if let Some(at) = page.diverges(&c.exprs).or_else(|| page.edges(&c.exprs)) {
            crate::expand::add_note("この値では、級数の項が 0 に近づかないので、和がありません");
            hit.set(true);
            return Some(Answer::Known(false, at));
        }
    }
    // 母数の文字の残った積分・和は、閉じた形に。番号を動く文字は、この直しをした文だけで受ける
    let sides: Vec<Expr> = c.exprs.iter().map(|e| match page.families(e).or_else(|| Some(page.rates(e)).filter(|x| x != e)) {
        Some(e) => {
            hit.set(true);
            e
        }
        None => e.clone(),
    }).collect();
    // 閉じた形にならない極限の等式は、文字に数を入れた、文字の無い等式で反例を探す
    if !hit.get() && c.rels.iter().all(|r| *r == Rel::Eq) && c.exprs.iter().any(|e| page.limits(e)) {
        if let Some(at) = page.refuted(c) {
            hit.set(true);
            return Some(Answer::Known(false, at));
        }
    }
    if !any && !hit.get() && page.letters.iter().any(|l| l.whole || l.range.as_ref().is_some_and(|r| page.letters.iter().any(|m| uses(r, &m.name)))) {
        return None;
    }
    // 終わりの無い和・積分が残れば、値は途中までの和なので、比べない
    if !sides.iter().all(super::literal::faithful) {
        return None;
    }
    // 番号の文字までの和 Σ_{j=1}^k 1/j は、開かずに残す
    let bound = std::cell::RefCell::new(Vec::new());
    let folded = |e: &Expr| {
        let hit = std::cell::Cell::new(false);
        e.rewrite(&|x| {
            if let Expr::Binder { op, var, args, .. } = x {
                if op == "sum" && page.letters.iter().any(|l| l.whole && args.iter().any(|a| a.uses_var(&l.name))) {
                    hit.set(true);
                    bound.borrow_mut().push(var.clone());
                }
            }
            None
        });
        hit.get()
    };
    let sides: Vec<Expr> = sides.iter().map(|e| if hit.get() && folded(e) { Some(e.clone()) } else { crate::expand::expand(e, params).ok() }).collect::<Option<_>>()?;
    let mut names = Vec::new();
    sides.iter().for_each(|e| e.collect_vars(&mut names));
    let bound = bound.into_inner();
    names.retain(|n| !bound.contains(n));
    if !names.iter().all(|n| params.contains_key(n) || page.letters.iter().any(|l| l.name == *n)) {
        return None;
    }
    if c.rels.iter().all(|r| *r == Rel::Eq) {
        // max・min の残る等式は、大小の場合に分けて調べる道に
        let split = std::cell::Cell::new(false);
        sides.iter().for_each(|e| {
            e.rewrite(&|x| {
                split.set(split.get() || matches!(x, Expr::Call(Func::Max | Func::Min, _)));
                None
            });
        });
        return page.identity(&sides).or_else(|| {
            let equal = Formula::Chain(Chain { exprs: sides.clone(), rels: c.rels.clone(), pos: vec![0; sides.len()] });
            (hit.get() && split.get() && page.ask(equal)).then(|| Answer::Known(true, Vec::new()))
        });
    }
    let all = c.rels.iter().zip(sides.windows(2)).all(|(r, p)| match r {
        Rel::Le => page.bounded(&p[0], &p[1], false),
        Rel::Lt => page.bounded(&p[0], &p[1], true),
        Rel::Ge => page.bounded(&p[1], &p[0], false),
        Rel::Gt => page.bounded(&p[1], &p[0], true),
        Rel::Eq => false,
    });
    all.then(|| Answer::Known(true, Vec::new()))
}

/// 積分・和の端の ±∞ を外した式。端の ∞ は書いたとおりの値なので、数の桁を見るときに数えない
fn endless(e: &Expr) -> Expr {
    e.rewrite(&|e| matches!(e, Expr::Num(v) if v.is_infinite()).then_some(Expr::Num(0.0)))
}

/// 文字 `var` が区間 `range` を動くときの、無限和・積分の残らない形
pub(crate) fn closed_near(e: &Expr, var: &str, range: (f64, f64), params: &Params) -> Option<Expr> {
    let set = SetE::Interval { lo: Expr::Num(range.0), hi: Expr::Num(range.1), lo_open: true, hi_open: true };
    let page = Page { letters: vec![Letter { name: var.into(), range: Some(set), whole: false, low: (range.0, true), high: (range.1, true) }], params };
    let out = page.families(e).unwrap_or_else(|| e.clone());
    let left = std::cell::Cell::new(false);
    out.rewrite(&|x| {
        left.set(left.get() || matches!(x, Expr::Binder { .. }));
        None
    });
    (!left.get()).then_some(out)
}

fn uses(s: &SetE, name: &str) -> bool {
    match s {
        SetE::Interval { lo, hi, .. } => lo.uses_var(name) || hi.uses_var(name),
        SetE::Inter(a, b) => uses(a, name) || uses(b, name),
        _ => false,
    }
}

fn edge(e: &Expr) -> Option<f64> {
    let far = |e: &Expr| matches!(e, Expr::Num(v) if *v == f64::INFINITY);
    match e {
        e if far(e) => Some(f64::INFINITY),
        Expr::Neg(a) if far(a) => Some(f64::NEG_INFINITY),
        Expr::Num(v) => Some(*v),
        _ => None,
    }
}

fn value(e: &Expr, params: &Params) -> Option<C> {
    let p = crate::eval::Program::compile_with(e, &[], params).ok()?;
    let mut out = [C::new(0.0, 0.0)];
    p.eval_batch(&[], &mut out);
    Some(out[0]).filter(|v| v.re.is_finite() && v.im.is_finite())
}

fn op(o: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(o, Box::new(a), Box::new(b))
}

fn call(f: Func, a: Expr) -> Expr {
    Expr::Call(f, vec![a])
}

fn is_e(e: &Expr) -> bool {
    matches!(e, Expr::Const(Constant::E))
}

/// $\sqrt{1+u^2}$
fn hypotenuse(u: &Expr) -> Expr {
    call(Func::Sqrt, op(BinOp::Add, Expr::Num(1.0), op(BinOp::Pow, u.clone(), Expr::Num(2.0))))
}

/// 逆三角関数の値の整数倍 $k\arccos x$ の、$k$（2 以上）と角
fn several(e: &Expr) -> Option<(usize, &Expr)> {
    let whole = |k: &Expr| matches!(k, Expr::Num(v) if v.fract() == 0.0 && (2.0..=16.0).contains(v)).then(|| if let Expr::Num(v) = k { *v as usize } else { 0 });
    let angle = |a: &Expr| matches!(a, Expr::Call(Func::Asin | Func::Acos | Func::Atan, _));
    match e {
        Expr::Bin(BinOp::Mul, k, a) if angle(a) => Some((whole(k)?, a)),
        Expr::Bin(BinOp::Mul, a, k) if angle(a) => Some((whole(k)?, a)),
        _ => None,
    }
}

/// $\cos kA=T_k(\cos A)$・$\sin kA=\sin A\,U_{k-1}(\cos A)$
fn multiple(cosine: bool, k: usize, angle: &Expr) -> Expr {
    let c = call(Func::Cos, angle.clone());
    let twice = op(BinOp::Mul, Expr::Num(2.0), c.clone());
    // T₀, T₁ か U₀, U₁ から、2c·P_j − P_{j−1}
    let (mut p, mut q) = (Expr::Num(1.0), if cosine { c } else { twice.clone() });
    for _ in 1..(if cosine { k } else { k - 1 }) {
        let next = op(BinOp::Sub, op(BinOp::Mul, twice.clone(), q.clone()), p);
        p = q;
        q = next;
    }
    if cosine { q } else { op(BinOp::Mul, call(Func::Sin, angle.clone()), q) }
}

impl Page<'_> {
    fn letter(&self, n: &str) -> Option<&Letter> {
        self.letters.iter().find(|l| l.name == n)
    }

    /// 積分・無限和・番号までの和の、母数の文字を残した閉じた形（[`super::families`]）
    fn families(&self, e: &Expr) -> Option<Expr> {
        let e = &self.rates(e);
        let e = &super::letter_series::from_conditions(&super::induction::opened(e));
        let hit = std::cell::Cell::new(false);
        e.rewrite(&|x| {
            hit.set(hit.get() || matches!(x, Expr::Binder { op, .. } if matches!(op.as_str(), "int" | "sum" | "prod" | "lim" | "seqlim" | "limsup" | "liminf")));
            None
        });
        // 値の決まる積分・和だけの辺は、厳密値の道が求める
        if !hit.get() || self.fixed(e) {
            return None;
        }
        self.closed(e)
    }

    /// いつも 0 以上の整数か
    fn count(&self, e: &Expr) -> bool {
        match e {
            Expr::Num(v) => v.fract() == 0.0 && *v >= 0.0,
            Expr::Var(n) => self.letter(n).is_some_and(|l| l.whole && l.low.0 >= 0.0),
            Expr::Bin(BinOp::Add | BinOp::Mul, a, b) => self.count(a) && self.count(b),
            _ => false,
        }
    }

    fn closed(&self, e: &Expr) -> Option<Expr> {
        let counts = |e: &Expr| self.count(e);
        let ask = super::families::Ask { positive: &|e| self.positive(e), nonzero: &|e| self.nonzero(e), real: &|e| self.real(e), same: &|a, b| self.equal(a, b), counts: &counts, nonnegative: &|e| self.nonnegative(e) };
        super::families::closed(e, &ask)
    }

    /// 母数の積分の導関数 $I'(a)$・$\frac d{da}\int_0^\infty e^{-ax}dx$ を、閉じた形 $\frac1a$ の導関数に。範囲の端が開いているときだけ
    /// （閉じた端の外では、閉じた形が変わるかもしれない）
    fn rates(&self, e: &Expr) -> Expr {
        e.rewrite(&|x| {
            let (w, body, times) = match x {
                Expr::Apply { name, primes, args } if *primes > 0 => {
                    let [Expr::Var(w)] = &args[..] else { return None };
                    let (v, body) = crate::views::leibniz::defined(name)?;
                    (w.clone(), crate::bound::put(&body, &v, &Expr::Var(w.clone())), usize::from(*primes))
                }
                Expr::Binder { op, var, args, body } if op == "diff" && crate::views::leibniz::integral(&crate::views::leibniz::inlined(body, 0)) => {
                    let times = match &args[..] {
                        [] => 1,
                        [Expr::Num(k)] if (1.0..=8.0).contains(k) && k.fract() == 0.0 => *k as usize,
                        _ => return None,
                    };
                    (var.clone(), (**body).clone(), times)
                }
                _ => return None,
            };
            let l = self.letter(&w)?;
            if l.whole || !(l.low.1 && l.high.1) {
                return None;
            }
            let shape = self.closed(&super::induction::opened(&body))?;
            let left = std::cell::Cell::new(false);
            shape.rewrite(&|x| {
                left.set(left.get() || matches!(x, Expr::Binder { .. }));
                None
            });
            if left.get() {
                return None;
            }
            let shape = crate::expand::expand(&shape, self.params).ok()?;
            (0..times).try_fold(shape, |g, _| crate::diff::diff(&g, &w).ok())
        })
    }

    /// 式の計算で同じか（文字の正・整数を使う）
    fn equal(&self, a: &Expr, b: &Expr) -> bool {
        use crate::exact::assume::{self, Props};
        use crate::exact::term::{add, neg};
        if a == b {
            return true;
        }
        let names: Vec<String> = self.letters.iter().map(|l| l.name.clone()).collect();
        // 正の数のべき・e のべき・Γ を、1 通りの形にそろえて
        let known = |n: &str| self.params.get(n).filter(|c| c.im == 0.0).and_then(|c| super::literal::exact(c.re));
        let canon = super::canon::Canon { names: &names, value: &known, positive: &|e| self.positive(e) };
        if canon.vanishes(&op(BinOp::Sub, a.clone(), b.clone())) {
            return true;
        }
        let free: Vec<String> = (0..names.len()).map(|k| format!("ϑ{k}")).collect();
        let put = |e: &Expr| e.substitute(&|n: &str| names.iter().position(|l| l == n).map(|k| Expr::Var(free[k].clone())));
        let (a, b) = (put(a), put(b));
        let defs = crate::expand::current_defs();
        crate::exact::with_work_limit(crate::exact::DEFAULT_WORK / 5, || {
            let mut c = crate::exact::convert::Converter::new(&defs, self.params);
            let whole: Vec<String> = free.iter().zip(&self.letters).filter(|(_, l)| l.whole).map(|(n, _)| n.clone()).collect();
            for (n, l) in free.iter().zip(&self.letters) {
                let mut p = if l.whole { Props::INTEGER } else { Props::REAL };
                if l.low.0 > 0.0 || l.low == (0.0, true) {
                    p = p | Props::POSITIVE;
                } else if l.low.0 == 0.0 {
                    p = p | Props::NONNEG;
                }
                c.assume.set(n, p);
            }
            let vars = || free.iter().map(|n| (n.clone(), crate::exact::term::Term::Sym(n.clone()))).collect();
            let (Ok(p), Ok(q)) = (c.term_with(vars(), &a), c.term_with(vars(), &b)) else { return false };
            if p.has_division_by_zero() || q.has_division_by_zero() {
                return false;
            }
            let gap = assume::refine(&crate::exact::commands::expand(&assume::refine(&add(vec![p, neg(q)]), &c.assume)), &c.assume);
            gap.is_zero() || crate::discrete::letters::vanishes(&gap, &free) || crate::exact::vanish::simple(&gap, &c.assume).is_zero() || crate::discrete::letters::proved(&a, &b, &free, &whole, self.params)
        })
        .0
    }

    /// 範囲の全部で成り立つか、ほかの道に問う
    fn everywhere(&self, small: Expr, rel: Rel, big: Expr) -> bool {
        self.ask(Formula::Chain(Chain { exprs: vec![small, big], rels: vec![rel], pos: vec![0, 0] }))
    }

    fn ask(&self, body: Formula) -> bool {
        let f = self.letters.iter().rev().fold(body, |body, l| Formula::Quant { exists: false, var: l.name.clone(), range: l.range.clone().map(Box::new), body: Box::new(body) });
        super::truth(&f, self.params) == Some(true)
    }

    fn fixed(&self, e: &Expr) -> bool {
        !self.letters.iter().any(|l| e.uses_var(&l.name))
    }

    /// 形だけで正と分かるか（`strict` でなければ 0 以上）
    fn sized(&self, e: &Expr, strict: bool) -> bool {
        if self.fixed(e) {
            return value(e, self.params).is_some_and(|v| v.im == 0.0 && if strict { v.re > 0.0 } else { v.re >= 0.0 });
        }
        let go = |e: &Expr| self.sized(e, strict);
        match e {
            Expr::Var(n) => self.letter(n).is_some_and(|l| l.low.0 > 0.0 || l.low.0 == 0.0 && (l.low.1 || !strict)),
            Expr::Bin(BinOp::Add, a, b) => self.sized(a, false) && go(b) || go(a) && self.sized(b, false),
            Expr::Bin(BinOp::Mul, a, b) => go(a) && go(b),
            Expr::Bin(BinOp::Div, a, b) => go(a) && self.sized(b, true),
            Expr::Bin(BinOp::Pow, a, p) => self.sized(a, true) && self.real(p) || !strict && matches!(&**p, Expr::Num(n) if n.rem_euclid(2.0) == 0.0) && self.real(a),
            Expr::Call(Func::Exp, v) => self.real(&v[0]),
            // 正の数でのガンマ関数の値は正
            Expr::Call(Func::Gamma, v) if v.len() == 1 => self.positive(&v[0]),
            Expr::Call(Func::Sqrt | Func::Surd, v) => go(&v[0]),
            Expr::Call(Func::Max, v) => v.iter().any(go),
            Expr::Call(Func::Min, v) => v.iter().all(go),
            Expr::Call(Func::Abs, v) => !strict && self.real(&v[0]),
            _ => false,
        }
    }

    fn positive(&self, e: &Expr) -> bool {
        self.sized(e, true) || self.real(e) && self.everywhere(Expr::Num(0.0), Rel::Lt, e.clone())
    }

    /// どこでも 0 以上か
    fn nonnegative(&self, e: &Expr) -> bool {
        self.sized(e, false) || self.real(e) && self.everywhere(Expr::Num(0.0), Rel::Le, e.clone())
    }

    fn nonzero(&self, e: &Expr) -> bool {
        match e {
            Expr::Bin(BinOp::Mul, a, b) => self.nonzero(a) && self.nonzero(b),
            Expr::Bin(BinOp::Pow, a, _) => self.nonzero(a),
            Expr::Neg(a) => self.nonzero(a),
            // 余弦の 0 でない範囲
            Expr::Call(Func::Cos, v) if matches!(&v[0], Expr::Var(_)) => {
                let Expr::Var(n) = &v[0] else { return false };
                let half = std::f64::consts::FRAC_PI_2;
                self.letter(n).is_some_and(|l| (l.low.0 > -half || l.low.1 && l.low.0 >= -half) && (l.high.0 < half || l.high.1 && l.high.0 <= half))
            }
            // 正弦の 0（$\pi$ の整数倍）の間
            Expr::Call(Func::Sin, v) if self.real(&v[0]) => {
                let turn = |m: f64| op(BinOp::Mul, Expr::Num(m), Expr::Const(Constant::Pi));
                (-3..3).any(|m| self.positive(&op(BinOp::Sub, v[0].clone(), turn(f64::from(m)))) && self.positive(&op(BinOp::Sub, turn(f64::from(m + 1)), v[0].clone())))
                    || self.ask(Formula::Ne(e.clone(), Expr::Num(0.0)))
            }
            e => self.sized(e, true) || self.real(e) && self.ask(Formula::Ne(e.clone(), Expr::Num(0.0))),
        }
    }

    /// 範囲のどこでも、実数の値があるか
    fn real(&self, e: &Expr) -> bool {
        let go = |e: &Expr| self.real(e);
        if self.fixed(e) {
            return value(e, self.params).is_some_and(|v| v.im == 0.0);
        }
        match e {
            Expr::Var(_) => true,
            Expr::Neg(a) => go(a),
            Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => go(a) && go(b),
            Expr::Bin(BinOp::Div, a, b) => go(a) && go(b) && self.nonzero(b),
            Expr::Bin(BinOp::Pow, a, p) if is_e(a) => go(p),
            // 番号の肩（$x^k$、k は 0 以上の整数）
            Expr::Bin(BinOp::Pow, a, p) if self.count(p) => go(a),
            Expr::Bin(BinOp::Pow, a, p) => match &**p {
                Expr::Num(n) if n.fract() == 0.0 && *n >= 1.0 => go(a),
                p => go(a) && go(p) && (self.positive(a) || self.positive(p) && self.nonnegative(a)),
            },
            Expr::Call(Func::Exp | Func::Sin | Func::Cos | Func::Sinh | Func::Cosh | Func::Tanh | Func::Atan | Func::Asinh | Func::Abs, v) => go(&v[0]),
            Expr::Call(Func::Erf | Func::Erfc, v) if v.len() == 1 => go(&v[0]),
            // 下が 0 以上の整数の二項係数は、上の多項式
            Expr::Call(Func::NCr, v) if v.len() == 2 && matches!(&v[1], Expr::Num(k) if k.fract() == 0.0 && *k >= 0.0) => go(&v[0]),
            // 上が 0 以上の整数の二項係数
            Expr::Call(Func::NCr, v) if v.len() == 2 => v.iter().all(|e| matches!(e, Expr::Var(n) if self.letter(n).is_some_and(|l| l.whole && l.low.0 >= 0.0)) || matches!(e, Expr::Num(k) if k.fract() == 0.0 && *k >= 0.0)),
            Expr::Call(Func::Ln | Func::Log10 | Func::Gamma, v) if v.len() == 1 => self.positive(&v[0]),
            Expr::Call(Func::Sqrt, v) => self.sized(&v[0], false) || go(&v[0]) && self.everywhere(Expr::Num(0.0), Rel::Le, v[0].clone()),
            Expr::Call(Func::Max | Func::Min, v) => v.iter().all(go),
            Expr::Call(Func::Surd, v) if v.len() == 2 => self.positive(&v[0]) && go(&v[1]) && self.nonzero(&v[1]),
            Expr::Call(Func::Cot, v) => go(&v[0]) && self.nonzero(&call(Func::Sin, v[0].clone())),
            // 番号までの和 $\sum_{j=1}^k\frac1j$
            Expr::Binder { op, var, args, body } if op == "sum" => match args.as_slice() {
                [Expr::Num(a), hi] if a.fract() == 0.0 && self.count(hi) && self.letter(var).is_none() => {
                    let range = SetE::Inter(Box::new(SetE::Numbers('ℤ')), Box::new(SetE::Interval { lo: Expr::Num(*a), hi: Expr::Num(f64::INFINITY), lo_open: false, hi_open: true }));
                    let own = Letter { name: var.clone(), range: Some(range), whole: true, low: (*a, false), high: (f64::INFINITY, true) };
                    let letters = self.letters.iter().map(|l| Letter { name: l.name.clone(), range: l.range.clone(), ..*l }).chain([own]).collect();
                    Page { letters, params: self.params }.real(body)
                }
                _ => false,
            },
            Expr::Call(Func::Tan, v) => go(&v[0]) && self.nonzero(&call(Func::Cos, v[0].clone())),
            Expr::Call(Func::Asin | Func::Acos, v) => match &v[0] {
                Expr::Var(n) => self.letter(n).is_some_and(|l| l.low.0 >= -1.0 && l.high.0 <= 1.0),
                u => go(u) && self.everywhere(call(Func::Abs, u.clone()), Rel::Le, Expr::Num(1.0)),
            },
            _ => false,
        }
    }

    /// 対数・逆三角関数・正接を開いた式。[`Page::real`] を確かめた式に使う
    fn opened(&self, e: &Expr) -> Expr {
        if self.fixed(e) {
            return e.clone();
        }
        match e {
            Expr::Neg(a) => Expr::Neg(Box::new(self.opened(a))),
            // 正の数どうしの積・商の累乗
            Expr::Bin(BinOp::Pow, a, p) if matches!(&**a, Expr::Bin(BinOp::Mul | BinOp::Div, x, y) if self.positive(x) && self.positive(y)) => {
                let Expr::Bin(o, x, y) = &**a else { return e.clone() };
                let power = |x: &Expr| self.opened(&op(BinOp::Pow, x.clone(), (**p).clone()));
                op(*o, power(x), power(y))
            }
            Expr::Bin(o, a, b) => op(*o, self.opened(a), self.opened(b)),
            Expr::Call(f, v) if v.len() == 1 => match (f, &v[0]) {
                (Func::Sin, Expr::Call(Func::Asin, u)) | (Func::Cos, Expr::Call(Func::Acos, u)) | (Func::Tan, Expr::Call(Func::Atan, u)) => self.opened(&u[0]),
                (Func::Cos, Expr::Call(Func::Asin, u)) | (Func::Sin, Expr::Call(Func::Acos, u)) => {
                    call(Func::Sqrt, op(BinOp::Sub, Expr::Num(1.0), op(BinOp::Pow, self.opened(&u[0]), Expr::Num(2.0))))
                }
                (Func::Cos, Expr::Call(Func::Atan, u)) => op(BinOp::Div, Expr::Num(1.0), hypotenuse(&self.opened(&u[0]))),
                (Func::Sin, Expr::Call(Func::Atan, u)) => {
                    let u = self.opened(&u[0]);
                    op(BinOp::Div, u.clone(), hypotenuse(&u))
                }
                // cos(3 arccos x) = 4x³ − 3x
                (Func::Cos | Func::Sin, u) if several(u).is_some() => {
                    let Some((k, angle)) = several(u) else { return e.clone() };
                    self.opened(&multiple(*f == Func::Cos, k, angle))
                }
                (Func::Acos, u) => op(BinOp::Sub, op(BinOp::Div, Expr::Const(Constant::Pi), Expr::Num(2.0)), call(Func::Asin, self.opened(u))),
                (Func::Tan, u) => {
                    let u = self.opened(u);
                    op(BinOp::Div, call(Func::Sin, u.clone()), call(Func::Cos, u))
                }
                (Func::Ln, u) => self.log(u),
                (Func::Log10, u) => op(BinOp::Div, self.log(u), call(Func::Ln, Expr::Num(10.0))),
                (_, u) => call(*f, self.opened(u)),
            },
            e => e.clone(),
        }
    }

    /// 正の数の対数
    fn log(&self, e: &Expr) -> Expr {
        let keep = || call(Func::Ln, self.opened(e));
        match e {
            Expr::Bin(BinOp::Mul, a, b) if self.positive(a) && self.positive(b) => op(BinOp::Add, self.log(a), self.log(b)),
            Expr::Bin(BinOp::Div, a, b) if self.positive(a) && self.positive(b) => op(BinOp::Sub, self.log(a), self.log(b)),
            Expr::Bin(BinOp::Pow, a, p) if is_e(a) => self.opened(p),
            Expr::Bin(BinOp::Pow, a, p) if self.positive(a) => op(BinOp::Mul, self.opened(p), self.log(a)),
            Expr::Call(Func::Exp, v) => self.opened(&v[0]),
            Expr::Call(Func::Sqrt, v) if self.positive(&v[0]) => op(BinOp::Div, self.log(&v[0]), Expr::Num(2.0)),
            Expr::Num(n) if *n == 1.0 => Expr::Num(0.0),
            _ => keep(),
        }
    }

    fn identity(&self, sides: &[Expr]) -> Option<Answer> {
        if let Some(at) = self.apart(sides) {
            return Some(Answer::Known(false, at));
        }
        if !sides.iter().all(|e| self.real(e)) {
            return None;
        }
        // 正の数の n 乗根は、累乗に
        let sides: Vec<Expr> = sides.iter().map(|e| e.rewrite(&|x| match x {
            Expr::Call(Func::Surd, v) if v.len() == 2 && self.positive(&v[0]) => Some(op(BinOp::Pow, v[0].clone(), op(BinOp::Div, Expr::Num(1.0), v[1].clone()))),
            _ => None,
        })).collect();
        // 両辺にある同じ形の和 Σ_{j=1}^k 1/j は、1 つの文字に
        let mut sums: Vec<Expr> = Vec::new();
        let mut swapped = Vec::new();
        for e in &sides {
            let seen = std::cell::RefCell::new(&mut sums);
            swapped.push(e.rewrite(&|x| {
                let Expr::Binder { op, var, args, body } = x else { return None };
                let own = Expr::Binder { op: op.clone(), var: "ǀ".into(), args: args.clone(), body: Box::new(crate::bound::put(body, var, &Expr::Var("ǀ".into()))) };
                let mut seen = seen.borrow_mut();
                let at = seen.iter().position(|s| *s == own).unwrap_or_else(|| {
                    seen.push(own);
                    seen.len() - 1
                });
                Some(Expr::Var(format!("ǀΣ{at}")))
            }));
        }
        if !sums.is_empty() {
            let more = (0..sums.len()).map(|k| Letter { name: format!("ǀΣ{k}"), range: None, whole: false, low: (f64::NEG_INFINITY, true), high: (f64::INFINITY, true) });
            let letters = self.letters.iter().map(|l| Letter { name: l.name.clone(), range: l.range.clone(), ..*l }).chain(more).collect();
            let page = Page { letters, params: self.params };
            if swapped.windows(2).all(|p| page.equal(&p[0], &p[1])) {
                return Some(Answer::Known(true, Vec::new()));
            }
        }
        // 名前から整数・正の数と読まれない文字に替えてから
        let free: Vec<String> = (0..self.letters.len()).map(|k| format!("ϑ{k}")).collect();
        let put = |e: &Expr| self.opened(e).substitute(&|n: &str| self.letters.iter().position(|l| l.name == n).map(|k| Expr::Var(free[k].clone())));
        let sides: Vec<Expr> = sides.iter().map(put).collect();
        let same = |a: &Expr, b: &Expr| crate::discrete::complex_letters::same(a, b, &free, self.params) || crate::discrete::letters::proved(a, b, &free, &[], self.params);
        let back: Vec<Expr> = sides.iter().map(|e| e.substitute(&|n: &str| free.iter().position(|f| f == n).map(|k| Expr::Var(self.letters[k].name.clone())))).collect();
        sides.windows(2).zip(back.windows(2)).all(|(p, q)| same(&p[0], &p[1]) || self.equal(&q[0], &q[1])).then(|| Answer::Known(true, Vec::new()))
    }

    /// 両辺の値がはっきり違う、範囲の中の分数の点
    fn apart(&self, sides: &[Expr]) -> Option<Vec<(String, String)>> {
        const POINTS: [f64; 11] = [1.0, 2.0, 0.5, 3.0, 0.25, 5.0, -0.5, -1.0, -2.0, -0.25, 0.0];
        let own: Vec<Vec<f64>> = self
            .letters
            .iter()
            .map(|l| {
                // 狭い範囲には、端の半分の点も
                let inner = [0.5 * l.high.0, 0.5 * l.low.0, 0.5 * (l.low.0 + l.high.0)].into_iter().filter(|v| v.is_finite() && !l.whole);
                POINTS.into_iter().chain(inner).filter(|v| (!l.whole || v.fract() == 0.0) && (*v > l.low.0 || *v == l.low.0 && !l.low.1) && (*v < l.high.0 || *v == l.high.0 && !l.high.1)).collect()
            })
            .collect();
        if own.iter().any(Vec::is_empty) {
            return None;
        }
        self.grid(&own).into_iter().find(|at| {
            let v = sides.iter().map(|e| value(&self.at(at, e), self.params).filter(|v| v.im == 0.0)).collect::<Option<Vec<C>>>();
            v.is_some_and(|v| v.windows(2).any(|p| (p[0] - p[1]).norm() > 1e-6 * (1.0 + p[0].norm() + p[1].norm())))
        }).map(|at| self.told(&at))
    }

    /// 級数・無限積を比べる相手の辺に、範囲の端（端も入るとき）で値が無い（分母が 0）
    fn edges(&self, sides: &[Expr]) -> Option<Vec<(String, String)>> {
        let [l] = self.letters.as_slice() else { return None };
        let endless = |e: &Expr| {
            let hit = std::cell::Cell::new(false);
            e.rewrite(&|x| {
                hit.set(hit.get() || matches!(x, Expr::Binder { .. } | Expr::Op { .. } | Expr::Apply { .. } | Expr::Index { .. }));
                None
            });
            hit.get()
        };
        let Some(SetE::Interval { lo, hi, lo_open, hi_open }) = &l.range else { return None };
        if !sides.iter().any(&endless) {
            return None;
        }
        [(lo, *lo_open), (hi, *hi_open)].into_iter().filter(|(e, open)| !open && e.infinity_sign().is_none()).find_map(|(at, _)| {
            let defs = crate::expand::current_defs();
            let zero = |e: &Expr| crate::exact::convert::Converter::new(&defs, self.params).with_letters(&[], &[], &crate::bound::put(e, &l.name, at)).is_ok_and(|t| t.is_zero());
            let hole = sides.iter().filter(|e| !endless(e)).any(|e| {
                let hit = std::cell::Cell::new(false);
                e.rewrite(&|x| {
                    hit.set(hit.get() || matches!(x, Expr::Bin(BinOp::Div, _, b) if zero(b)));
                    None
                });
                hit.get()
            });
            hole.then(|| vec![(l.name.clone(), super::told(&super::Given::Exact(at.clone())))])
        })
    }

    /// 文字の入った極限があるか
    fn limits(&self, e: &Expr) -> bool {
        let hit = std::cell::Cell::new(false);
        e.rewrite(&|x| {
            hit.set(hit.get() || matches!(x, Expr::Binder { op, .. } if matches!(op.as_str(), "lim" | "seqlim")) && !self.fixed(x));
            None
        });
        hit.get()
    }

    /// 文字に数を入れると、正確な計算で偽になる点（はじめの何点かだけ）
    fn refuted(&self, c: &Chain) -> Option<Vec<(String, String)>> {
        let own: Vec<Vec<f64>> = self
            .letters
            .iter()
            .map(|l| [2.0f64, 1.0, 0.5, 3.0, -1.0, -0.5].into_iter().filter(|v| (!l.whole || v.fract() == 0.0) && *v > l.low.0 && *v < l.high.0).collect())
            .collect();
        if own.iter().any(Vec::is_empty) {
            return None;
        }
        self.grid(&own).into_iter().take(3).find(|at| {
            // 値の状態（数・±∞・振動）で比べる
            let states = c.exprs.iter().map(|e| crate::expand::isolated(|| crate::limits_state::eval::of_expr(&self.at(at, e), self.params, crate::exact::DEFAULT_WORK / 20).0.ok())).collect::<Option<Vec<_>>>();
            states.is_some_and(|s| s.windows(2).any(|p| crate::limits_state::same(&p[0], &p[1]) == Some(false)))
        }).map(|at| self.told(&at))
    }

    /// 項の比の大きさが 1 を超えて、級数の辺に値の無い、範囲の中の点
    fn diverges(&self, sides: &[Expr]) -> Option<Vec<(String, String)>> {
        let found = std::cell::RefCell::new(Vec::new());
        for e in sides {
            let _ = super::letter_series::from_conditions(&super::induction::opened(e)).rewrite(&|x| {
                if let Expr::Binder { op, var, args, body } = x {
                    if op == "sum" && args.len() == 2 && args[1].infinity_sign() == Some(1) && !args[0].uses_var(var) && !self.letters.iter().any(|l| l.name == *var) {
                        if let Some(g) = super::letter_series::growth(var, &args[0], body) {
                            found.borrow_mut().push((g, var.clone(), args[0].clone(), (**body).clone()));
                        }
                    }
                }
                None
            });
        }
        let found = found.into_inner();
        if found.is_empty() {
            return None;
        }
        // 範囲の端の近くも
        let own: Vec<Vec<f64>> = self
            .letters
            .iter()
            .map(|l| {
                let near = [0.9 * l.high.0, 0.9 * l.low.0].into_iter().filter(|v| v.is_finite() && !l.whole);
                near.chain([2.0, 3.0, 1.0, 0.5, -2.0, -0.5]).filter(|v| (!l.whole || v.fract() == 0.0) && *v > l.low.0 && *v < l.high.0).collect()
            })
            .collect();
        if own.iter().any(Vec::is_empty) {
            return None;
        }
        self.grid(&own).into_iter().find(|at| {
            let real = |e: &Expr| value(&self.at(at, e), self.params).filter(|v| v.im == 0.0).map(|v| v.re);
            found.iter().any(|((z, tops), k, lo, body)| {
                // 途中で 0 になって終わる級数・項に値の無い点でない
                let endless = tops.iter().all(|a| real(a).is_some_and(|a| a > 0.0 || (a - a.round()).abs() > 1e-9));
                let term = |j: f64| real(&crate::bound::put(body, k, &op(BinOp::Add, lo.clone(), Expr::Num(j))));
                endless && real(z).is_some_and(|z| z.abs() > 1.0 + 1e-9) && [1.0, 2.0, 5.0].into_iter().all(|j| term(j).is_some_and(|t| t != 0.0))
            })
        }).map(|at| self.told(&at))
    }

    fn told(&self, at: &[f64]) -> Vec<(String, String)> {
        self.letters.iter().zip(at).map(|(l, v)| (l.name.clone(), format!("= {v}"))).collect()
    }

    /// 文字に数を入れた式
    fn at(&self, at: &[f64], e: &Expr) -> Expr {
        e.substitute(&|n: &str| {
            let v = at[self.letters.iter().position(|l| l.name == n)?];
            Some(if v < 0.0 { Expr::Neg(Box::new(Expr::Num(-v))) } else { Expr::Num(v) })
        })
    }

    /// 文字ごとの候補 `own` から作った、範囲の中の点
    fn grid(&self, own: &[Vec<f64>]) -> Vec<Vec<f64>> {
        let mut out = Vec::new();
        for k in 0..33 {
            // 文字ごとに、違う速さで回す
            let at: Vec<f64> = own.iter().enumerate().map(|(j, v)| v[(k / (3usize.pow(j as u32)).min(27) + j * k) % v.len()]).collect();
            let put = |e: &Expr| self.at(&at, e);
            let inside = |l: &Letter, v: f64| match &l.range {
                Some(s) => {
                    let ok = |a: &Expr, up: bool, open: bool| match a.infinity_sign() {
                        Some(_) => true,
                        None => value(&put(a), self.params).is_some_and(|e| if up { v < e.re || !open && v == e.re } else { v > e.re || !open && v == e.re }),
                    };
                    match s {
                        SetE::Interval { lo, hi, lo_open, hi_open } => ok(lo, false, *lo_open) && ok(hi, true, *hi_open),
                        _ => !self.letters.iter().any(|m| uses(s, &m.name)),
                    }
                }
                None => true,
            };
            if self.letters.iter().zip(&at).all(|(l, v)| inside(l, *v)) {
                out.push(at);
            }
        }
        out
    }

    /// $c+a\sin u+b\cos u$ の (c, a, b)。u は 1 種類
    fn wave(&self, e: &Expr, angle: &mut Option<Expr>) -> Option<[Expr; 3]> {
        let zero = || Expr::Num(0.0);
        if self.fixed(e) {
            return Some([e.clone(), zero(), zero()]);
        }
        let each = |v: [Expr; 3], f: &dyn Fn(Expr) -> Expr| v.map(f);
        match e {
            Expr::Neg(a) => Some(each(self.wave(a, angle)?, &|x| Expr::Neg(Box::new(x)))),
            Expr::Bin(o @ (BinOp::Add | BinOp::Sub), a, b) => {
                let ([c, s, t], [d, u, v]) = (self.wave(a, angle)?, self.wave(b, angle)?);
                Some([op(*o, c, d), op(*o, s, u), op(*o, t, v)])
            }
            Expr::Bin(BinOp::Mul, k, a) if self.fixed(k) => Some(each(self.wave(a, angle)?, &|x| op(BinOp::Mul, (**k).clone(), x))),
            Expr::Bin(o @ (BinOp::Mul | BinOp::Div), a, k) if self.fixed(k) => Some(each(self.wave(a, angle)?, &|x| op(*o, x, (**k).clone()))),
            Expr::Call(f @ (Func::Sin | Func::Cos), v) => {
                if angle.get_or_insert_with(|| v[0].clone()) != &v[0] {
                    return None;
                }
                let one = Expr::Num(1.0);
                Some(if *f == Func::Sin { [zero(), one, zero()] } else { [zero(), zero(), one] })
            }
            _ => None,
        }
    }

    /// `small` ≤ `big` が、振幅から言えるか
    fn bounded(&self, small: &Expr, big: &Expr, strict: bool) -> bool {
        let mut angle = None;
        let gap = op(BinOp::Sub, big.clone(), small.clone());
        let Some([c, a, b]) = self.wave(&gap, &mut angle) else { return false };
        if !angle.is_some_and(|u| self.real(&u)) {
            return false;
        }
        let two = |x: &Expr| op(BinOp::Pow, x.clone(), Expr::Num(2.0));
        let room = op(BinOp::Sub, two(&c), op(BinOp::Add, two(&a), two(&b)));
        let (Some(low), Some(left)) = (value(&c, self.params), value(&room, self.params)) else { return false };
        if low.im != 0.0 || left.im != 0.0 || low.re < 0.0 {
            return false;
        }
        left.re > 1e-9 * (1.0 + low.re * low.re) || !strict && crate::belongs::is_exact_zero(&room, self.params)
    }
}
