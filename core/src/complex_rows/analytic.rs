//! 文字の残る複素解析の等式の文: $\forall a\in\mathbb C\ \forall r>0\ \frac1{2\pi i}\oint_{\lvert z-a\rvert=r}\frac{f(z)}{z-a}dz=f(a)$。
//!
//! 両辺の中の、次の記法を、文字を残した式に直してから比べる:
//!
//! | 記法 | 直し方 |
//! |---|---|
//! | 円の上の $\oint$ | 中にある極の留数の和。円の上では $\bar z=\bar c+\frac{\rho^2}{z-c}$ なので、$\bar z$・$\lvert z\rvert^2$ の入った中身も同じ道 |
//! | $\operatorname{Res}_{z=p}$ | $(z-p)$ で割り切れる回数を位数として、$(m-1)$ 回微分 |
//! | 位数・番号が文字 $\frac1{(z-a)^{n+1}}$ | 残りの因子の、$n$ 次の展開の係数（指数関数・多項式・1 次の分母） |
//! | $e^{\alpha/z}z^{n-1}$（真性特異点） | 指数関数の級数の係数 |
//! | $\lim_{h\to0}$ | $h=tu$（$\lvert u\rvert=1$ は近づく向き）と置いて、約分とロピタルの定理。$u$ が残れば極限は無い |
//! | $\sum_{n}P(n)u^n$・$\sum\frac{P(n)u^n}{n!}$・$\sum\frac{u^n}{(2n)!}$ | 等比級数（$\lvert u\rvert<1$ のとき）・指数関数・双曲線関数 |
//! | $\int_0^{2\pi}G(e^{i\theta})d\theta$ | $w=e^{i\theta}$ と置いて、単位円の上の積分 |
//!
//! $\bar a$ は、$a$ と別の文字として計算する。極が円の中か外か・分母が 0 でないか・$\lvert u\rvert<1$ かは、文の条件から言えるときだけ使う。
//! 差が式の計算で 0 なら真。偽は、文字に数を入れて同じ道で計算し、両辺がはっきり違う点を見つけたときだけ

use std::cell::{Cell, RefCell};

use super::number;
use crate::equation::Plot;
use crate::eval::Params;
use crate::exact::assume::Props;
use crate::exact::commands::expand;
use crate::exact::convert::Converter;
use crate::exact::diff::{diff, subst};
use crate::exact::num;
use crate::exact::solve::{collect_syms, contains, poly_in};
use crate::exact::term::{add, call, mul, neg, pow, sub, Atom, Term};
use crate::functions::Func;
use crate::judge::{self, Answer};
use crate::parser::{BinOp, Chain, Constant, Expr, Formula, Rel, SetE};

mod periodic_poles;

/// 共役の文字の名前の頭
const BAR: &str = "#bar:";
/// 極限の、近づく向き（大きさ 1 の複素数）
const TURN: &str = "#u";
/// 極の位数・ロピタルの定理・多項式の次数の目安
const DEEP: usize = 8;
/// 偽を探すときに入れる数の組の数
const TRIES: usize = 90;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Complex,
    Real,
    /// 整数と、下の端
    Whole(Option<i64>),
}

#[derive(Clone)]
struct Letter {
    name: String,
    kind: Kind,
    range: Option<SetE>,
}

struct Page<'a> {
    letters: Vec<Letter>,
    given: Vec<Formula>,
    params: &'a Params,
    /// 0 でないと言えないといけない式
    nonzero: RefCell<Vec<Expr>>,
    /// 0 でないと言えなかった式
    unsure: RefCell<Vec<Expr>>,
}

fn i() -> Term {
    Term::Atom(Atom::I)
}

fn two_pi_i() -> Term {
    mul(vec![Term::int(2), Term::Atom(Atom::Pi), i()])
}

fn e(up: Term) -> Term {
    pow(Term::Atom(Atom::E), up)
}

fn inv(t: Term) -> Term {
    pow(t, Term::int(-1))
}

fn sym(n: &str) -> Term {
    Term::Sym(n.into())
}

fn integer(t: &Term) -> Option<i64> {
    t.as_rat().and_then(num::as_int).and_then(|k| i64::try_from(k).ok())
}

fn factors(t: &Term) -> Vec<Term> {
    if let Term::Mul(v) = t { v.clone() } else { vec![t.clone()] }
}

fn summands(t: &Term) -> Vec<Term> {
    if let Term::Add(v) = t { v.clone() } else { vec![t.clone()] }
}

/// 文の中に、この道の記法があるか
fn wanted(source: &str) -> bool {
    ["@intset(", "@res(", "@lim(", "@sum(", "@int("].iter().any(|m| source.contains(m))
        && (source.contains('ℂ') || source.contains("{d_") || source.contains("@res(") || source.contains('i') || source.contains("cos"))
}

/// 1 周の積分 $\int_0^{2\pi}\frac{dt}{a+\cos t}$ で、分母に三角関数があるか（単位円の上の積分に直すと、有理式の留数になる）
fn round(x: &Expr) -> bool {
    let Expr::Binder { op, var, body, .. } = x else { return false };
    let wave = |e: &Expr| {
        let hit = Cell::new(false);
        let _ = e.rewrite(&|x| {
            hit.set(hit.get() || matches!(x, Expr::Call(Func::Cos | Func::Sin, a) if a[0].uses_var(var)));
            None
        });
        hit.get()
    };
    let hit = Cell::new(false);
    let _ = body.rewrite(&|x| {
        hit.set(hit.get() || matches!(x, Expr::Bin(BinOp::Div, _, b) if wave(b)));
        None
    });
    op == "int" && hit.get()
}

/// この道で直す記法の節か
fn special(x: &Expr) -> bool {
    match x {
        Expr::Op { op, args } if op == "intset" => {
            args.len() == 4
                && matches!(&args[1], Expr::Op { op, .. } if op == "rel:=")
                && matches!(&args[2], Expr::Op { op, .. } if op == "mode:d_z" || op.starts_with(crate::contour::INNER))
        }
        Expr::Op { op, .. } => op == crate::parser::ORDERED_DERIVATIVE,
        Expr::Binder { op, args, .. } => match op.as_str() {
            "res" | "lim" => args.len() == 1 && args[0].infinity_sign().is_none(),
            "sum" => args.len() == 2 && args[1].infinity_sign() == Some(1),
            "int" => args.len() == 2,
            _ => false,
        },
        _ => false,
    }
}

/// 行の答え。この形でないか、決まらなければ None
pub(crate) fn row(source: &str, params: &Params) -> Option<Result<Plot, String>> {
    if !source.trim_start().starts_with("@forall(") || !wanted(source) {
        return None;
    }
    let f = crate::views::complex_sets::written(|| crate::parser::parse_formula(source, &crate::expand::names())).ok()?;
    let (t, at) = crate::expand::isolated(|| decide(&f, params, 0))?;
    crate::expand::add_note(if t { "積分・留数・極限・級数を、文字を残した式に直して比べました" } else { "文字に数を入れて、両辺の値が違うことを確かめました" });
    judge::report(Answer::Known(t, at), &crate::expand::reached_by(&f, params), params)
}

/// 量化した等式 $\forall a\in\mathbb C\ \dots$ の真偽と反例（[`crate::complex_given::functions`]）
pub(crate) fn formula(f: &Formula, params: &Params) -> Option<(bool, Vec<(String, String)>)> {
    decide(f, params, 0)
}

/// 文字の無い等式 $\int_0^{2\pi}e^{e^{it}}i\,dt=2\pi i$ の真偽。両辺を留数などで計算できなければ None
pub(crate) fn equal(l: &Expr, r: &Expr, params: &Params) -> Option<bool> {
    let has = Cell::new(false);
    [l, r].iter().for_each(|e| {
        let _ = e.rewrite(&|x| {
            has.set(has.get() || special(x));
            None
        });
    });
    if !has.get() {
        return None;
    }
    let page = Page { letters: Vec::new(), given: Vec::new(), params, nonzero: RefCell::default(), unsure: RefCell::default() };
    let (a, b) = (page.value(l)?, page.value(r)?);
    if !page.nonzero.borrow().iter().all(|x| page.sure(x)) {
        return None;
    }
    let gap = page.polar(&sub(a, b))?;
    if zero(&gap) {
        return Some(true);
    }
    number(&gap).filter(|v| v.norm() > 1e-9).map(|_| false)
}

/// 文の真偽と反例
fn decide(f: &Formula, params: &Params, depth: usize) -> Option<(bool, Vec<(String, String)>)> {
    // 書き並べた範囲の番号は、1 つずつ入れて
    if let Some(all) = listed(f, 0) {
        let mut sure = true;
        for (at, g) in all {
            match decide(&g, params, depth) {
                Some((false, mut more)) => {
                    more.insert(0, at);
                    return Some((false, more));
                }
                Some((true, _)) => {}
                None => sure = false,
            }
        }
        return sure.then(|| (true, Vec::new()));
    }
    let (letters, given, core) = read(f)?;
    let has = Cell::new(false);
    let complex = Cell::new(letters.iter().any(|l| l.kind == Kind::Complex));
    let _ = core.rewrite_exprs(&|x| {
        has.set(has.get() || special(x));
        complex.set(complex.get() || matches!(x, Expr::Const(Constant::I)) || matches!(x, Expr::Op { op, .. } if op == "intset") || matches!(x, Expr::Binder { op, .. } if op == "res") || round(x));
        None
    });
    // 定義の中の i・複素の関数
    if !complex.get() {
        let _ = core.rewrite_exprs(&|x| {
            if let Expr::Apply { .. } = x {
                complex.set(complex.get() || crate::expand::expand(x, params).is_ok_and(|e| crate::parser::uses_i(&e)));
            }
            None
        });
    }
    if !has.get() || !complex.get() {
        return None;
    }
    // 積分などが束縛する文字と同じ名前の文字があると、どちらか見分けられない
    let shadowed = Cell::new(false);
    let _ = core.rewrite_exprs(&|x| {
        let own = match x {
            Expr::Op { op, args } if op == "intset" => args.first().and_then(|a| if let Expr::Var(v) = a { Some(v.as_str()) } else { None }),
            Expr::Binder { var, .. } => Some(var.as_str()),
            _ => None,
        };
        shadowed.set(shadowed.get() || own.is_some_and(|v| letters.iter().any(|l| l.name == v)));
        None
    });
    if shadowed.get() {
        return None;
    }
    let page = Page { letters, given, params, nonzero: RefCell::default(), unsure: RefCell::default() };
    let sides: Vec<(Expr, Expr)> = match &core {
        Formula::And(v) => v.iter().map(equation).collect::<Option<_>>()?,
        f => vec![equation(f)?],
    };
    if sides.iter().all(|(l, r)| page.same(l, r) == Some(true)) {
        return Some((true, Vec::new()));
    }
    // 途中で止まった計算が控えた式も
    let unsure: Vec<Expr> = page.unsure.borrow().iter().chain(page.nonzero.borrow().iter()).cloned().collect();
    if let Some(at) = page.missed(&sides) {
        return Some((false, at));
    }
    // 0 と分からない式 a・a − b で割っただけなら、それが 0 の文と 0 でない文に分ける
    if depth >= 2 {
        return None;
    }
    let (letters, given, core) = read(f)?;
    let zero = Expr::Num(0.0);
    unsure.iter().find_map(|x| {
        letters.iter().filter(|l| matches!(l.kind, Kind::Real | Kind::Complex) && x.uses_var(&l.name)).find_map(|l| {
            // x = c·(l − w)
            let c = judge::rational(&crate::expand::expand(&crate::diff::diff(x, &l.name).ok()?, params).ok()?).filter(|c| !c.is_zero())?;
            let rest = x.substitute(&|n: &str| (n == l.name).then(|| zero.clone()));
            let place = plain_expr(&expand(&mul(vec![Term::int(-1), page.term(&rest, &[], &[])?, inv(Term::Num(c))])))?;
            let apart = Formula::Ne(Expr::Var(l.name.clone()), place.clone());
            if given.contains(&apart) {
                return None;
            }
            let mut more = given.clone();
            more.push(apart);
            let off = quantified(&letters, &more, core.clone());
            let left: Vec<Letter> = letters.iter().filter(|m| m.name != l.name).cloned().collect();
            let put = |g: &Formula| judge::fill(g, &l.name, &place);
            let mut held: Vec<Formula> = given.iter().map(put).collect();
            if let Some(s) = l.range.as_ref().filter(|s| !matches!(s, SetE::Numbers(_))) {
                held.push(Formula::In(place.clone(), s.clone()));
            }
            let on = quantified(&left, &held, put(&core));
            let known = |g: &Formula| if left.is_empty() { crate::belongs::holds(g, params).or_else(|| decide(g, params, depth + 1).map(|r| r.0)) } else { decide(g, params, depth + 1).map(|r| r.0) };
            (decide(&off, params, depth + 1)?.0 && known(&on) == Some(true)).then(|| (true, Vec::new()))
        })
    })
}

fn equation(f: &Formula) -> Option<(Expr, Expr)> {
    match f {
        Formula::Chain(Chain { exprs, rels, .. }) if rels == &[Rel::Eq] => Some((exprs[0].clone(), exprs[1].clone())),
        _ => None,
    }
}

/// 有限集合を動く ∀ を 1 つ開いた、値ごとの文
fn listed(f: &Formula, depth: usize) -> Option<Vec<((String, String), Formula)>> {
    let Formula::Quant { exists: false, var, range, body } = f else { return None };
    if let Some(SetE::Finite(items)) = range.as_deref() {
        return (depth < 6 && items.len() <= 32).then(|| items.iter().map(|x| ((var.clone(), format!("= {}", judge::text(x))), judge::fill(body, var, x))).collect());
    }
    let inner = listed(body, depth + 1)?;
    Some(inner.into_iter().map(|(at, g)| (at, Formula::Quant { exists: false, var: var.clone(), range: range.clone(), body: Box::new(g) })).collect())
}

type Read = (Vec<Letter>, Vec<Formula>, Formula);

fn read(f: &Formula) -> Option<Read> {
    let (mut letters, mut given, mut at): (Vec<Letter>, Vec<Formula>, &Formula) = (Vec::new(), Vec::new(), f);
    loop {
        match at {
            Formula::Quant { exists: false, var, range, body } => {
                if letters.iter().any(|l| l.name == *var) {
                    return None;
                }
                let kind = match range.as_deref() {
                    None | Some(SetE::Numbers('ℝ')) | Some(SetE::Interval { .. }) => Kind::Real,
                    Some(SetE::Numbers('ℂ')) => Kind::Complex,
                    s => Kind::Whole(judge::closed::whole_from(s)?),
                };
                letters.push(Letter { name: var.clone(), kind, range: range.as_deref().cloned() });
                at = body;
            }
            Formula::Implies(p, q) => {
                given.extend(crate::logic::conjuncts(p).into_iter().cloned());
                at = q;
            }
            _ => break,
        }
    }
    // n ≥ 1 の条件は、番号の下の端に
    for g in &given {
        let Formula::Chain(Chain { exprs, rels, .. }) = g else { continue };
        let ([a, b], [rel]) = (&exprs[..], &rels[..]) else { continue };
        let (v, k, rel) = match (a, b) {
            (Expr::Var(v), Expr::Num(k)) => (v, *k, *rel),
            (Expr::Num(k), Expr::Var(v)) => (v, *k, match rel {
                Rel::Lt => Rel::Gt,
                Rel::Le => Rel::Ge,
                _ => continue,
            }),
            _ => continue,
        };
        let low = match rel {
            Rel::Ge => k.ceil(),
            Rel::Gt => k.floor() + 1.0,
            _ => continue,
        };
        if let Some(Letter { kind: Kind::Whole(lo), .. }) = letters.iter_mut().find(|l| l.name == *v) {
            *lo = Some(lo.map_or(low as i64, |l| l.max(low as i64)));
        }
    }
    (letters.len() <= 6).then(|| (letters, given, at.clone()))
}

fn quantified(letters: &[Letter], given: &[Formula], core: Formula) -> Formula {
    let mut given = given.to_vec();
    let body = match given.len() {
        0 => core,
        1 => Formula::Implies(Box::new(given.remove(0)), Box::new(core)),
        _ => Formula::Implies(Box::new(Formula::And(given)), Box::new(core)),
    };
    letters.iter().rev().fold(body, |b, l| Formula::Quant { exists: false, var: l.name.clone(), range: l.range.clone().map(Box::new), body: Box::new(b) })
}

fn chain(a: Expr, rel: Rel, b: Expr) -> Formula {
    Formula::Chain(Chain { exprs: vec![a, b], rels: vec![rel], pos: vec![0; 2] })
}

/// 共役の文字を戻した式
fn plain_expr(t: &Term) -> Option<Expr> {
    let mut names = Vec::new();
    collect_syms(t, &mut names);
    let t = names.iter().filter_map(|n| n.strip_prefix(BAR).map(|m| (n, m))).fold(t.clone(), |t, (n, m)| subst(&t, n, &call(Func::Conj, vec![sym(m)])));
    judge::closed::expr(&t)
}

/// 分数の形にまとめた、分子と分母（展開済み。整数乗の分母だけ）
fn over(t: &Term) -> (Term, Term) {
    let mut parts: Vec<(Term, Vec<(Term, i64)>)> = Vec::new();
    let mut all: Vec<(Term, i64)> = Vec::new();
    for p in summands(&expand(t)) {
        let (mut up, mut down) = (Vec::new(), Vec::new());
        for f in factors(&p) {
            match &f {
                Term::Pow(b, k) if integer(k).is_some_and(|k| k < 0) => down.push(((**b).clone(), -integer(k).unwrap_or(0))),
                _ => up.push(f),
            }
        }
        for (b, k) in &down {
            match all.iter_mut().find(|(c, _)| c == b) {
                Some(o) => o.1 = o.1.max(*k),
                None => all.push((b.clone(), *k)),
            }
        }
        parts.push((mul(up), down));
    }
    let up = parts.into_iter().map(|(u, down)| {
        let rest = all.iter().map(|(b, k)| pow(b.clone(), Term::int(k - down.iter().find(|(c, _)| c == b).map_or(0, |d| d.1))));
        expand(&mul(rest.chain([u]).collect()))
    });
    let up = expand(&add(up.collect()));
    (up, mul(all.into_iter().map(|(b, k)| pow(b, Term::int(k))).collect()))
}

/// 分数の和を、1 つの分数に（分母は展開する）
pub(crate) fn one_fraction(t: &Term) -> Term {
    let (up, down) = over(t);
    mul(vec![up, inv(expand(&down))])
}

/// 恒等的に 0 か（文字は、どの複素数でも）
fn zero(t: &Term) -> bool {
    if t.is_zero() {
        return true;
    }
    if t.is_number() {
        return crate::exact::ball::is_zero(t, &mut Vec::new()) == Some(true);
    }
    let up = over(&exponentials(t)).0;
    // 入れ子の分数は、もう 1 度
    let up = if up.is_zero() { up } else { over(&up).0 };
    let mut names = Vec::new();
    collect_syms(&up, &mut names);
    up.is_zero() || crate::discrete::letters::vanishes(&up, &names)
}

/// 三角・双曲線関数を指数関数に
fn exponentials(t: &Term) -> Term {
    let go = |v: &[Term]| v.iter().map(exponentials).collect::<Vec<_>>();
    match t {
        Term::Add(v) => add(go(v)),
        Term::Mul(v) => mul(go(v)),
        Term::Pow(b, k) => pow(exponentials(b), exponentials(k)),
        Term::Fn(f, v) if v.len() == 1 && !v[0].is_number() => {
            let u = exponentials(&v[0]);
            let (a, b) = (e(mul(vec![i(), u.clone()])), e(neg(mul(vec![i(), u.clone()]))));
            let (c, d) = (e(u.clone()), e(neg(u.clone())));
            match f {
                Func::Sin => mul(vec![Term::rat(-1, 2), i(), sub(a, b)]),
                Func::Cos => mul(vec![Term::rat(1, 2), add(vec![a, b])]),
                Func::Sinh => mul(vec![Term::rat(1, 2), sub(c, d)]),
                Func::Cosh => mul(vec![Term::rat(1, 2), add(vec![c, d])]),
                Func::Exp => c,
                _ => call(*f, vec![u]),
            }
        }
        Term::Fn(f, v) => call(*f, go(v)),
        t => t.clone(),
    }
}

/// どこでも正則な式か
fn entire(t: &Term, z: &str) -> bool {
    if !contains(t, z) {
        return true;
    }
    match t {
        Term::Sym(_) => true,
        Term::Add(v) | Term::Mul(v) => v.iter().all(|t| entire(t, z)),
        Term::Pow(b, k) if **b == Term::Atom(Atom::E) => entire(k, z),
        Term::Pow(b, k) => entire(b, z) && integer(k).is_some_and(|k| k >= 0),
        Term::Fn(Func::Sin | Func::Cos | Func::Sinh | Func::Cosh | Func::Exp, v) => v.iter().all(|t| entire(t, z)),
        _ => false,
    }
}

/// 特異点の因子 $(z-p)^k$（k は負の整数か、番号の文字の式）
type Powers = Vec<(Term, Term)>;

/// 掛け算 1 つの、点ごとのべき・$e^{\alpha/(z-p)}$・残りの正則な因子
struct Split {
    powers: Powers,
    essential: Option<(Term, Term)>,
    rest: Term,
}

impl Page<'_> {
    fn letter(&self, n: &str) -> Option<&Letter> {
        self.letters.iter().find(|l| l.name == n)
    }

    /// 文の条件の下で、いつも成り立つか
    fn ask(&self, core: Formula) -> bool {
        let mut used = Vec::new();
        core.collect_vars(&mut used);
        let names = |f: &Formula| {
            let mut v = Vec::new();
            f.collect_vars(&mut v);
            v
        };
        let letters: Vec<Letter> = self.letters.iter().filter(|l| used.contains(&l.name) || self.given.iter().any(|g| names(g).contains(&l.name) && names(g).iter().any(|n| used.contains(n)))).cloned().collect();
        let given: Vec<Formula> = self.given.iter().filter(|g| names(g).iter().any(|n| used.contains(n))).cloned().collect();
        let f = quantified(&letters, &given, core);
        if letters.is_empty() {
            return crate::belongs::holds(&f, self.params) == Some(true);
        }
        if letters.iter().any(|l| l.kind == Kind::Complex) || crate::views::complex_sets::mentions(&f) {
            return crate::views::complex_sets::statement::decide(&f, self.params).is_some_and(|f| f.truth == Some(true));
        }
        judge::truth(&f, self.params) == Some(true)
    }

    /// $\lvert u\rvert$ が `size` より小さい（`Some(true)`）・大きい（`Some(false)`）と、いつも言えるか
    fn within(&self, u: &Term, size: &Term) -> Option<bool> {
        if zero(u) {
            return Some(true);
        }
        if let (Some(u), Some(r)) = (number(u), number(size)) {
            let gap = u.norm() - r.re;
            return (gap.abs() > 1e-9).then_some(gap < 0.0);
        }
        // |i·v| = |v|
        let turned = expand(&mul(vec![neg(i()), u.clone()]));
        let has_i = |t: &Term| plain_expr(t).is_some_and(|e| crate::parser::uses_i(&e));
        let u = if has_i(u) && !has_i(&turned) { &turned } else { u };
        let (u, r) = (Expr::Call(Func::Abs, vec![plain_expr(u)?]), plain_expr(size)?);
        if self.ask(chain(u.clone(), Rel::Lt, r.clone())) {
            return Some(true);
        }
        self.ask(chain(u, Rel::Gt, r)).then_some(false)
    }

    /// 番号の文字の 1 次式の、いちばん小さい値
    fn least(&self, t: &Term) -> Option<i64> {
        if let Some(k) = integer(t) {
            return Some(k);
        }
        let mut names = Vec::new();
        collect_syms(t, &mut names);
        let mut out = integer(&names.iter().fold(t.clone(), |t, n| subst(&t, n, &Term::zero())))?;
        for n in &names {
            let c = poly_in(&expand(t), n)?;
            let [_, k] = c.as_slice() else { return None };
            let Kind::Whole(Some(lo)) = self.letter(n)?.kind else { return None };
            let k = integer(k).filter(|k| *k > 0)?;
            out = out.checked_add(k.checked_mul(lo)?)?;
        }
        Some(out)
    }

    /// いつも負か（番号の文字の 1 次式）
    fn negative(&self, t: &Term) -> bool {
        self.least(&neg(t.clone())).is_some_and(|k| k > 0)
    }

    /// 共役。文字の共役は、別の文字
    fn bar(&self, t: &Term) -> Option<Term> {
        let all = |v: &[Term]| v.iter().map(|t| self.bar(t)).collect::<Option<Vec<_>>>();
        Some(match t {
            Term::Num(_) | Term::Atom(Atom::Pi | Atom::E) => t.clone(),
            Term::Atom(Atom::I) => neg(i()),
            Term::Sym(n) if n == TURN => inv(sym(TURN)),
            Term::Sym(n) => match (n.strip_prefix(BAR), self.letter(n)) {
                (Some(m), _) => sym(m),
                (None, Some(l)) if l.kind != Kind::Complex => t.clone(),
                _ => sym(&format!("{BAR}{n}")),
            },
            Term::Add(v) => add(all(v)?),
            Term::Mul(v) => mul(all(v)?),
            Term::Pow(b, k) if **b == Term::Atom(Atom::E) => e(self.bar(k)?),
            // 整数の指数
            Term::Pow(b, k) if integer(k).is_some() || self.whole(k) => pow(self.bar(b)?, (**k).clone()),
            Term::Fn(f @ (Func::Sin | Func::Cos | Func::Sinh | Func::Cosh | Func::Exp), v) => call(*f, all(v)?),
            t if t.is_number() && number(t).is_some_and(|v| v.im == 0.0) => t.clone(),
            _ => return None,
        })
    }

    /// 整数の値の式か
    fn whole(&self, t: &Term) -> bool {
        match t {
            Term::Sym(n) => self.letter(n).is_some_and(|l| matches!(l.kind, Kind::Whole(_))),
            Term::Add(v) | Term::Mul(v) => v.iter().all(|t| self.whole(t)),
            t => integer(t).is_some(),
        }
    }

    /// $\bar u$・$\operatorname{Re}$・$\operatorname{Im}$・$\lvert u\rvert^{2k}$ を、文字とその共役の有理式に。残った $\lvert u\rvert$ があれば None
    fn polar(&self, t: &Term) -> Option<Term> {
        let all = |v: &[Term]| v.iter().map(|t| self.polar(t)).collect::<Option<Vec<_>>>();
        Some(match t {
            Term::Num(_) | Term::Atom(_) | Term::Sym(_) => t.clone(),
            t if t.is_number() => t.clone(),
            Term::Add(v) => add(all(v)?),
            Term::Mul(v) => mul(all(v)?),
            Term::Pow(b, k) => match (&**b, integer(k)) {
                (Term::Fn(Func::Abs, v), Some(k)) if k % 2 == 0 => {
                    let u = self.polar(&v[0])?;
                    pow(mul(vec![u.clone(), self.bar(&u)?]), Term::int(k / 2))
                }
                _ => pow(self.polar(b)?, self.polar(k)?),
            },
            Term::Fn(Func::Conj, v) => self.bar(&self.polar(&v[0])?)?,
            Term::Fn(Func::Re, v) => {
                let u = self.polar(&v[0])?;
                mul(vec![Term::rat(1, 2), add(vec![u.clone(), self.bar(&u)?])])
            }
            Term::Fn(Func::Im, v) => {
                let u = self.polar(&v[0])?;
                mul(vec![Term::rat(-1, 2), i(), sub(u.clone(), self.bar(&u)?)])
            }
            Term::Fn(f @ (Func::Sin | Func::Cos | Func::Sinh | Func::Cosh | Func::Exp | Func::Gamma), v) => call(*f, all(v)?),
            _ => return None,
        })
    }

    /// 両辺が、文字のどの値でも同じと示せたか
    fn same(&self, l: &Expr, r: &Expr) -> Option<bool> {
        self.nonzero.borrow_mut().clear();
        let (a, b) = (self.value(l)?, self.value(r)?);
        let gap = sub(self.polar(&a)?, self.polar(&b)?);
        let equal = zero(&gap) || {
            let mut known = crate::exact::assume::Assumptions::new();
            for l in &self.letters {
                known.set(&l.name, props(l));
            }
            zero(&crate::exact::assume::refine(&expand(&gap), &known))
        };
        if !equal {
            return None;
        }
        let nonzero = std::mem::take(&mut *self.nonzero.borrow_mut());
        let left: Vec<Expr> = nonzero.into_iter().filter(|x| !self.sure(x)).collect();
        let sure = left.is_empty();
        self.unsure.borrow_mut().extend(left);
        sure.then_some(true)
    }

    /// 式が、いつも 0 でないと言えるか（積・べきは因子ごと）
    fn sure(&self, x: &Expr) -> bool {
        match x {
            Expr::Num(v) => *v != 0.0,
            Expr::Const(_) => true,
            Expr::Neg(a) => self.sure(a),
            Expr::Bin(BinOp::Mul | BinOp::Div, a, b) => self.sure(a) && self.sure(b),
            Expr::Bin(BinOp::Pow, a, _) if matches!(**a, Expr::Const(Constant::E)) => true,
            Expr::Bin(BinOp::Pow, a, _) => self.sure(a),
            Expr::Call(Func::Exp | Func::Gamma, _) => true,
            x => self.told_apart(x) || self.ask(Formula::Ne(x.clone(), Expr::Num(0.0))),
        }
    }

    /// 条件に書いてある $a\ne b$ から、式が 0 でないか（$a-b$ の、0 でない数の倍）
    fn told_apart(&self, x: &Expr) -> bool {
        let Some(t) = self.term(x, &[], &[]).map(|t| expand(&t)) else { return false };
        self.given.iter().any(|g| {
            let Formula::Ne(a, b) = g else { return false };
            let Some(d) = self.term(&crate::diff::sub(a.clone(), b.clone()), &[], &[]).map(|d| expand(&d)) else { return false };
            // 文字に数を入れた比が、差の倍か
            let mut names = Vec::new();
            collect_syms(&d, &mut names);
            let Some(v) = names.first() else { return false };
            let (Some(p), Some(q)) = (poly_in(&t, v), poly_in(&d, v)) else { return false };
            let ([_, p], [_, q]) = (&p[..], &q[..]) else { return false };
            q.is_number() && p.is_number() && zero(&sub(t.clone(), mul(vec![p.clone(), inv(q.clone()), d.clone()])))
        })
    }

    /// 0 でないといけない式を控える
    fn need(&self, t: &Term) -> Option<()> {
        if self.never_zero_plain(t) {
            return Some(());
        }
        // 積・べきは、因子ごとに
        match t {
            Term::Mul(v) => return v.iter().try_for_each(|t| self.need(t)),
            Term::Pow(b, _) => return self.need(b),
            _ => {}
        }
        let x = plain_expr(t)?;
        let mut all = self.nonzero.borrow_mut();
        if !all.contains(&x) {
            all.push(x);
        }
        Some(())
    }

    /// 形だけで 0 でないと分かるか
    fn never_zero_plain(&self, t: &Term) -> bool {
        t.is_number() && number(t).is_some_and(|v| v.norm() > 1e-12) || matches!(t, Term::Pow(b, _) if **b == Term::Atom(Atom::E))
    }

    /// 外側の式の分母と、負・文字の指数の底
    fn denominators(&self, x: &Expr) -> Option<()> {
        let uses = |x: &Expr| self.letters.iter().any(|l| x.uses_var(&l.name));
        let go = |x: &Expr| self.denominators(x);
        match x {
            _ if special(x) || !uses(x) => Some(()),
            Expr::Bin(op, a, b) => {
                go(a)?;
                go(b)?;
                let below = match op {
                    BinOp::Div => Some(b),
                    BinOp::Pow if matches!(**a, Expr::Const(Constant::E)) => None,
                    BinOp::Pow if matches!(**b, Expr::Num(k) if k >= 0.0 && k.fract() == 0.0) => None,
                    // 底が文字の、番号のべき（n ≥ 0 と分からなければ、底は 0 でないこと）
                    BinOp::Pow => (uses(a) && !matches!(&**b, Expr::Var(n) if matches!(self.letter(n), Some(Letter { kind: Kind::Whole(Some(0..)), .. })))).then_some(a),
                    _ => None,
                };
                if let Some(b) = below.filter(|b| uses(b)) {
                    // 中に積分などがあれば、分母にはできない
                    let inner = Cell::new(false);
                    let _ = b.rewrite(&|x| {
                        inner.set(inner.get() || special(x));
                        None
                    });
                    if inner.get() {
                        return None;
                    }
                    let mut all = self.nonzero.borrow_mut();
                    if !all.contains(b) {
                        all.push((**b).clone());
                    }
                }
                Some(())
            }
            Expr::Neg(a) => go(a),
            Expr::Call(Func::Ln | Func::Log10 | Func::Tan | Func::Sec | Func::Csc | Func::Cot, _) => None,
            Expr::Call(_, v) => v.iter().try_for_each(go),
            _ => Some(()),
        }
    }

    fn props(&self) -> Vec<(String, Props)> {
        self.letters.iter().map(|l| (l.name.clone(), props(l))).collect()
    }

    /// 文字を残した変換。`more` は、先に求めた部分
    fn term(&self, x: &Expr, bound: &[&str], more: &[(String, Term)]) -> Option<Term> {
        let defs = crate::expand::current_defs();
        crate::exact::with_work_limit(super::WORK, || {
            let mut c = Converter::new(&defs, self.params);
            for (n, p) in self.props() {
                if !bound.contains(&n.as_str()) {
                    c.hold(&n, sym(&n), p);
                }
            }
            for n in bound {
                c.hold(n, sym(n), Props::NONE);
            }
            for (n, t) in more {
                c.hold(n, t.clone(), Props::NONE);
            }
            c.term(x).ok().filter(|t| !t.has_division_by_zero())
        })
        .0
    }

    /// 辺の、文字を残した値
    fn value(&self, x: &Expr) -> Option<Term> {
        let x = unfolded(x);
        self.denominators(&x)?;
        self.closed(&x, &[])
    }

    /// 記法を内側から直した値。`bound` は外側の記法が束縛した文字
    fn closed(&self, x: &Expr, bound: &[&str]) -> Option<Term> {
        let found: RefCell<Vec<(String, Term)>> = RefCell::default();
        let failed = Cell::new(false);
        let rest = x.rewrite(&|x| {
            if failed.get() || !special(x) {
                return None;
            }
            match self.node(x, bound) {
                Some(v) => {
                    let mut all = found.borrow_mut();
                    let name = format!("#v{}", all.len());
                    all.push((name.clone(), v));
                    Some(Expr::Var(name))
                }
                None => {
                    failed.set(true);
                    Some(Expr::Num(0.0))
                }
            }
        });
        if failed.get() {
            return None;
        }
        self.term(&rest, bound, &found.into_inner())
    }

    fn node(&self, x: &Expr, bound: &[&str]) -> Option<Term> {
        // 外側の記法の文字の入った中身は、ここでは読まない
        if bound.iter().any(|b| x.uses_var(b)) {
            return None;
        }
        match x {
            Expr::Op { op, args } if op == "intset" => self.circle(args),
            Expr::Op { args, .. } => self.derivative(args),
            Expr::Binder { op, var, args, body } => {
                let body = judge::induction::opened(body);
                match op.as_str() {
                    "res" => self.residue(var, &args[0], &body),
                    "lim" => self.limit(var, &args[0], &body),
                    "sum" => self.series(var, &args[0], &body),
                    _ => self.turn(var, &args[0], &args[1], &body),
                }
            }
            _ => None,
        }
    }

    // ------------------------------------------------------------ 円の上の積分

    fn circle(&self, args: &[Expr]) -> Option<Term> {
        let [Expr::Var(z), Expr::Op { args: sides, .. }, _, body] = args else { return None };
        let (inner, radius) = match sides.as_slice() {
            [Expr::Call(Func::Abs, a), r] | [r, Expr::Call(Func::Abs, a)] if a.len() == 1 => (&a[0], r),
            _ => return None,
        };
        let line = expand(&self.term(inner, &[z], &[])?);
        let radius = self.term(radius, &[], &[])?;
        let c = poly_in(&line, z)?;
        let [q, p] = c.as_slice() else { return None };
        if !p.is_number() || p.is_zero() {
            return None;
        }
        let center = expand(&neg(mul(vec![q.clone(), inv(p.clone())])));
        let radius = mul(vec![radius, inv(call(Func::Abs, vec![p.clone()]))]);
        // 半径は正
        let sized = if let Some(r) = number(&radius) { r.re > 0.0 && r.im == 0.0 } else { self.ask(chain(plain_expr(&radius)?, Rel::Gt, Expr::Num(0.0))) };
        if !sized {
            return None;
        }
        let f = self.closed(&judge::induction::opened(body), &[z])?;
        self.around(&f, z, &center, &radius)
    }

    /// 円 $\lvert z-c\rvert=\rho$ の上の、反時計回りの積分
    fn around(&self, f: &Term, z: &str, center: &Term, radius: &Term) -> Option<Term> {
        let f = self.polar(f)?;
        // 円の上では z̄ = c̄ + ρ²/(z − c)
        let over = add(vec![self.bar(center)?, mul(vec![radius.clone(), radius.clone(), inv(sub(sym(z), center.clone()))])]);
        let f = expand(&exponentials(&subst(&f, &format!("{BAR}{z}"), &over)));
        let mut sum = Vec::new();
        for t in summands(&f) {
            let s = self.split(&t, z, Some((center, radius)))?;
            for (k, (p, up)) in s.powers.iter().enumerate() {
                // 真性特異点には、べきが 0 以上でも留数がある
                let plain = s.essential.as_ref().is_none_or(|(q, _)| !zero(&sub(q.clone(), p.clone())));
                let away = if center.is_zero() { p.clone() } else { expand(&sub(p.clone(), center.clone())) };
                if !self.within(&away, radius)? || plain && self.least(up).is_some_and(|k| k >= 0) {
                    continue;
                }
                // ほかの特異点とは、違う点
                for (j, (q, up)) in s.powers.iter().enumerate() {
                    // べきが 0 以上の点は、特異点でない
                    if j != k && !self.least(up).is_some_and(|k| k >= 0) {
                        self.need(&expand(&sub(p.clone(), q.clone())))?;
                    }
                }
                sum.push(self.residue_at(&s, k, z)?);
            }
        }
        Some(expand(&mul(vec![two_pi_i(), add(sum)])))
    }

    /// 掛け算 1 つを、点ごとのべきと正則な因子に
    /// `disc` があれば、その円板の上で 0 にならないと言える 1 次式の分母も、正則な因子に入れる
    fn split(&self, t: &Term, z: &str, disc: Option<(&Term, &Term)>) -> Option<Split> {
        let mut out = Split { powers: Vec::new(), essential: None, rest: Term::one() };
        let mut rest = Vec::new();
        let raise = |p: Term, k: Term, all: &mut Powers| match all.iter_mut().find(|q| zero(&sub(q.0.clone(), p.clone()))) {
            Some(q) => q.1 = expand(&add(vec![q.1.clone(), k])),
            None => all.push((p, expand(&k))),
        };
        // 底の中の分数 (1/z − ā)⁻¹ は、1 つの分数に
        let mut parts = Vec::new();
        for f in factors(t) {
            match &f {
                Term::Pow(b, k) if **b != Term::Atom(Atom::E) && contains(b, z) && !entire(b, z) && integer(k).is_some() => {
                    let (up, down) = over(b);
                    parts.extend(factors(&pow(up, (**k).clone())));
                    parts.extend(factors(&pow(down, neg((**k).clone()))));
                }
                _ => parts.push(f),
            }
        }
        for f in parts {
            if !contains(&f, z) {
                rest.push(f);
                continue;
            }
            match &f {
                // e^{α/(z−p) + β(z)}
                Term::Pow(b, up) if **b == Term::Atom(Atom::E) && !entire(up, z) => {
                    let mut still = Vec::new();
                    for u in summands(&expand(up)) {
                        if entire(&u, z) {
                            still.push(u);
                            continue;
                        }
                        let s = self.split(&u, z, None)?;
                        let [(p, k)] = s.powers.as_slice() else { return None };
                        if integer(k) != Some(-1) || contains(&s.rest, z) || out.essential.is_some() {
                            return None;
                        }
                        out.essential = Some((p.clone(), s.rest));
                    }
                    rest.push(e(add(still)));
                }
                Term::Pow(b, up) if !entire(&f, z) && **b != Term::Atom(Atom::E) => {
                    if contains(up, z) || integer(up).is_none() && !self.whole(up) {
                        return None;
                    }
                    let c = poly_in(b, z)?;
                    // c₀ + c₁z が円板の上で 0 にならない: |c₀ + c₁·中心| > |c₁|·半径
                    if let (Some((center, radius)), [c0, c1], false) = (disc, c.as_slice(), c.last().is_some_and(Term::is_number)) {
                        let middle = expand(&add(vec![c0.clone(), mul(vec![c1.clone(), center.clone()])]));
                        let size = |t: &Term| Some(Expr::Call(Func::Abs, vec![plain_expr(t)?]));
                        if self.ask(chain(size(&middle)?, Rel::Gt, Expr::Bin(BinOp::Mul, Box::new(size(c1)?), Box::new(plain_expr(radius)?)))) {
                            rest.push(f);
                            continue;
                        }
                    }
                    let (lead, roots) = self.roots(&c)?;
                    rest.push(pow(lead, (**up).clone()));
                    roots.into_iter().for_each(|r| raise(r, (**up).clone(), &mut out.powers));
                }
                _ if entire(&f, z) => rest.push(f),
                _ => return None,
            }
        }
        // 特異点と同じ所で 0 になる 1 次の因子 (z − p)^k は、べきに合わせる
        let (mut kept, mut merged) = (Vec::new(), Vec::new());
        for f in rest {
            let (b, k) = match &f {
                Term::Pow(b, k) if integer(k).is_some() => ((**b).clone(), (**k).clone()),
                f => (f.clone(), Term::one()),
            };
            let line = poly_in(&b, z).filter(|c| c.len() == 2 && contains(&f, z));
            let hit = line.and_then(|c| {
                let p = expand(&neg(mul(vec![c[0].clone(), inv(c[1].clone())])));
                (out.powers.iter().any(|q| zero(&sub(q.0.clone(), p.clone()))) || out.essential.as_ref().is_some_and(|q| zero(&sub(q.0.clone(), p.clone())))).then(|| (p, c[1].clone()))
            });
            match hit {
                Some((p, lead)) => {
                    kept.push(pow(lead, k.clone()));
                    merged.push((p, k));
                }
                None => kept.push(f),
            }
        }
        merged.into_iter().for_each(|(p, k)| raise(p, k, &mut out.powers));
        if let Some((p, _)) = &out.essential {
            if !out.powers.iter().any(|q| zero(&sub(q.0.clone(), p.clone()))) {
                out.powers.push((p.clone(), Term::zero()));
            }
        }
        out.rest = mul(kept);
        Some(out)
    }

    /// 多項式の、先頭の係数と根（1 次か、係数が数のもの）
    fn roots(&self, c: &[Term]) -> Option<(Term, Vec<Term>)> {
        let lead = c.last()?.clone();
        self.need(&lead)?;
        if let [q, p] = c {
            return Some((lead, vec![expand(&neg(mul(vec![q.clone(), inv(p.clone())])))]));
        }
        let z = "#z";
        let t = add(c.iter().enumerate().map(|(k, a)| mul(vec![a.clone(), pow(sym(z), Term::int(k as i64))])).collect());
        if let Some(p) = crate::exact::poly::to_poly(&t, z) {
            let r = crate::exact::complex::poly_roots(&p, &crate::exact::Budget::new(200_000)).ok()??;
            return (r.len() == c.len() - 1).then_some((lead, r));
        }
        // 2 次式の根 (−m ± √(m²−4pq))/2p
        let [q, m, p] = c else { return None };
        let square = expand(&sub(mul(vec![m.clone(), m.clone()]), mul(vec![Term::int(4), q.clone(), p.clone()])));
        // 平方でなければ、正の数の根号に（負なら i を外へ）
        let root = match (root_of(&square)?, plain_expr(&square)) {
            (Term::Pow(b, k), Some(x)) if *b == square && *k == Term::rat(1, 2) && self.ask(chain(x.clone(), Rel::Lt, Expr::Num(0.0))) => mul(vec![i(), pow(expand(&neg(square.clone())), Term::rat(1, 2))]),
            (root, _) => root,
        };
        let under = inv(mul(vec![Term::int(2), p.clone()]));
        let at = |r: Term| {
            let up = expand(&sub(r, m.clone()));
            // 根号の無い根は、展開した式（点どうしを比べるため）
            if contains_root(&up) { mul(vec![up, under.clone()]) } else { expand(&mul(vec![up, under.clone()])) }
        };
        Some((lead, vec![at(root.clone()), at(neg(root))]))
    }

    /// 点 `k` での留数
    fn residue_at(&self, s: &Split, k: usize, z: &str) -> Option<Term> {
        let (p, up) = &s.powers[k];
        let others = s.powers.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, (q, up))| pow(sub(sym(z), q.clone()), up.clone()));
        let g = mul(others.chain([s.rest.clone()]).collect());
        // (z−p)^k だけなら、k = −1 のときのほかは 0（番号 k の符号が決まらなくても）
        if s.essential.is_none() && !contains(&g, z) && integer(up).is_none() {
            let m = plain_expr(&expand(&add(vec![up.clone(), Term::one()])))?;
            if self.ask(Formula::Ne(m, Expr::Num(0.0))) {
                return Some(Term::zero());
            }
        }
        if let Some((q, a)) = &s.essential {
            if !zero(&sub(q.clone(), p.clone())) || contains(&g, z) {
                return None;
            }
            // (z−p)^k e^{α/(z−p)} の留数は α^{k+1}/(k+1)!
            let m = expand(&add(vec![up.clone(), Term::one()]));
            if self.negative(&m) {
                return Some(Term::zero());
            }
            return (self.least(&m)? >= 0).then(|| mul(vec![g, pow(a.clone(), m.clone()), inv(factorial(&m))]));
        }
        // g の (−k−1) 次の係数
        self.coefficient(&g, z, p, &expand(&sub(Term::int(-1), up.clone())))
    }

    /// $z=p$ のまわりの、$g$ の $n$ 次の係数（$n\ge0$ は番号の文字でもよい）
    fn coefficient(&self, g: &Term, z: &str, p: &Term, n: &Term) -> Option<Term> {
        if let Some(n) = integer(n) {
            if n < 0 {
                return Some(Term::zero());
            }
            if n as usize > 4 * DEEP {
                return None;
            }
            let (mut g, mut size) = (g.clone(), Term::one());
            for j in 1..=n {
                g = diff(&g, z).ok()?;
                size = mul(vec![size, Term::int(j)]);
            }
            return Some(mul(vec![inv(size), subst(&g, z, p)]));
        }
        if self.negative(n) {
            return Some(Term::zero());
        }
        if self.least(n)? < 0 {
            return None;
        }
        let w = "#w";
        let shifted = expand(&exponentials(&subst(&expand(&exponentials(g)), z, &add(vec![p.clone(), sym(w)]))));
        let mut sum = Vec::new();
        for t in summands(&shifted) {
            sum.push(self.tail(&t, w, n)?);
        }
        Some(add(sum))
    }

    /// 項 1 つの、$w$ の $n$ 次の係数（n は 0 以上の番号の文字の式）
    fn tail(&self, t: &Term, w: &str, n: &Term) -> Option<Term> {
        let (mut constant, mut poly, mut rate, mut poles) = (Vec::new(), vec![Term::one()], Term::zero(), Vec::new());
        for f in factors(t) {
            if !contains(&f, w) {
                constant.push(f);
                continue;
            }
            match &f {
                Term::Pow(b, up) if **b == Term::Atom(Atom::E) => {
                    let c = poly_in(&expand(up), w)?;
                    let [c0, c1] = c.as_slice() else { return None };
                    constant.push(e(c0.clone()));
                    rate = add(vec![rate, c1.clone()]);
                }
                Term::Pow(b, k) if integer(k).is_some_and(|k| k < 0) => {
                    let (lead, roots) = self.roots(&poly_in(b, w)?)?;
                    constant.push(pow(lead, (**k).clone()));
                    for r in roots {
                        self.need(&r)?;
                        (0..-integer(k)?).for_each(|_| poles.push(r.clone()));
                    }
                }
                f => {
                    let c = poly_in(f, w)?;
                    let mut out = vec![Vec::new(); poly.len() + c.len() - 1];
                    for (a, x) in poly.iter().enumerate() {
                        for (b, y) in c.iter().enumerate() {
                            out[a + b].push(mul(vec![x.clone(), y.clone()]));
                        }
                    }
                    poly = out.into_iter().map(add).collect();
                }
            }
        }
        let sum: Vec<Term> = if poles.is_empty() {
            if rate.is_zero() {
                // 次数より大きい番号の係数は 0
                if self.least(n)? < poly.len() as i64 {
                    return None;
                }
                return Some(Term::zero());
            }
            // Σ P_j b^{n−j}/(n−j)! = b^n/n! Σ P_j n(n−1)…(n−j+1)/b^j
            self.need(&rate)?;
            let falling = |j: usize| (0..j).map(|k| sub(n.clone(), Term::int(k as i64)));
            let inside = poly.iter().enumerate().map(|(j, a)| mul(falling(j).chain([a.clone(), pow(rate.clone(), Term::int(-(j as i64)))]).collect()));
            vec![mul(vec![pow(rate.clone(), n.clone()), inv(factorial(n)), add(inside.collect())])]
        } else {
            if !rate.is_zero() || poly.len() > poles.len() {
                return None;
            }
            let distinct = (0..poles.len()).all(|a| (0..a).all(|b| poles[a] != poles[b]));
            let at = |r: &Term| add(poly.iter().enumerate().map(|(j, a)| mul(vec![a.clone(), pow(r.clone(), Term::int(j as i64))])).collect());
            if distinct {
                // 部分分数 Σ c_r/(w−r) の係数は −c_r r^{−n−1}
                let mut out = Vec::new();
                for (a, r) in poles.iter().enumerate() {
                    let mut c = vec![Term::int(-1), at(r), pow(r.clone(), expand(&sub(Term::int(-1), n.clone())))];
                    for (b, q) in poles.iter().enumerate() {
                        if a != b {
                            let d = expand(&sub(r.clone(), q.clone()));
                            self.need(&d)?;
                            c.push(inv(d));
                        }
                    }
                    out.push(mul(c));
                }
                out
            } else {
                // 1 点だけの m 重の極: (w−r)^{−m} の係数は (−1)^m C(n+m−1, m−1) r^{−n−m}
                let m = poles.len() as i64;
                if poly.len() > 1 || poles.iter().any(|q| *q != poles[0]) {
                    return None;
                }
                let up = (1..m).map(|k| mul(vec![Term::rat(1, k as u64), add(vec![n.clone(), Term::int(k)])]));
                let sign = Term::int(if m % 2 == 0 { 1 } else { -1 });
                vec![mul(up.chain([sign, poly[0].clone(), pow(poles[0].clone(), expand(&sub(Term::int(-m), n.clone())))]).collect())]
            }
        };
        constant.push(add(sum));
        Some(mul(constant))
    }

    // ------------------------------------------------------------ 留数・導関数・極限

    fn residue(&self, z: &str, at: &Expr, body: &Expr) -> Option<Term> {
        let p = self.term(at, &[], &[])?;
        let f = expand(&exponentials(&self.polar(&self.closed(&periodic_poles::quotients(body), &[z])?)?));
        if contains(&f, &format!("{BAR}{z}")) {
            return None;
        }
        // 極の位数が多項式の次数から分からなければ、べき級数で（periodic_poles.rs）
        let before = self.nonzero.borrow().len();
        self.residue_at_roots(&f, z, &p).or_else(|| {
            self.nonzero.borrow_mut().truncate(before);
            self.residue_by_series(&f, z, &p).or_else(|| {
                self.nonzero.borrow_mut().truncate(before);
                self.residue_by_powers(&f, z, &p)
            })
        })
    }

    fn residue_at_roots(&self, f: &Term, z: &str, p: &Term) -> Option<Term> {
        // z = p + w で、w の −1 次の係数
        let w = "#w";
        let mut sum = Vec::new();
        for t in summands(f) {
            let (mut order, mut rest) = (0i64, Vec::new());
            for f in factors(&t) {
                let f = match &f {
                    Term::Pow(b, k) if **b != Term::Atom(Atom::E) && !entire(&f, z) => {
                        let k = integer(k)?;
                        let b = expand(&subst(b, z, &add(vec![p.clone(), sym(w)])));
                        // w で割れる回数
                        let c = poly_in(&b, w)?;
                        let low = c.iter().position(|a| !zero(a))?;
                        self.need(&c[low])?;
                        order += k * low as i64;
                        pow(add(c[low..].iter().enumerate().map(|(j, a)| mul(vec![a.clone(), pow(sym(w), Term::int(j as i64))])).collect()), Term::int(k))
                    }
                    f if entire(f, z) => subst(f, z, &add(vec![p.clone(), sym(w)])),
                    _ => return None,
                };
                rest.push(f);
            }
            if order < 0 {
                sum.push(self.coefficient(&mul(rest), w, &Term::zero(), &Term::int(-order - 1))?);
            }
        }
        Some(add(sum))
    }

    /// 回数が文字の導関数 $f^{(n)}(a)=n!\cdot(n\text{ 次の係数})$
    fn derivative(&self, args: &[Expr]) -> Option<Term> {
        let [Expr::Apply { name, primes: 0, args: at }, order] = args else { return None };
        let [at] = at.as_slice() else { return None };
        let (n, a) = (self.term(order, &[], &[])?, self.closed(&judge::induction::opened(at), &[])?);
        let z = "#x";
        let g = judge::induction::opened(&Expr::Apply { name: name.clone(), primes: 0, args: vec![Expr::Var(z.into())] });
        let g = self.polar(&self.closed(&g, &[z])?)?;
        if contains(&g, &format!("{BAR}{z}")) {
            return None;
        }
        Some(mul(vec![factorial(&n), self.coefficient(&g, z, &a, &n)?]))
    }

    /// 点 `to` での極限。近づく向きで変わるなら、[`TURN`] が残る
    fn limit(&self, h: &str, to: &Expr, body: &Expr) -> Option<Term> {
        let a = self.polar(&self.term(to, &[], &[])?)?;
        let real = self.letters.iter().all(|l| l.kind != Kind::Complex) && !crate::parser::uses_i(to) && !crate::parser::uses_i(body);
        if real {
            return None;
        }
        let g = self.polar(&self.closed(body, &[h])?)?;
        let bar = format!("{BAR}{h}");
        let t = "#t";
        // 向き e^{iθ} を式に書いた極限 (f(1+te^{iθ})−f(1))/t の t は、実数（正則でない関数でも、向きごとに値がある）
        let along = matches!(h, "t" | "s" | "r" | "u" | "v" | "x" | "y");
        let (g, turned) = if along {
            let to = add(vec![a.clone(), sym(t)]);
            (subst(&subst(&g, &bar, &add(vec![self.bar(&a)?, sym(t)])), h, &to), false)
        } else if contains(&g, &bar) {
            let g = subst(&g, &bar, &add(vec![self.bar(&a)?, mul(vec![sym(t), inv(sym(TURN))])]));
            (subst(&g, h, &add(vec![a, mul(vec![sym(t), sym(TURN)])])), true)
        } else {
            (subst(&g, h, &add(vec![a, sym(t)])), false)
        };
        let g = exponentials(&g);
        // 正則な関数の商だけ
        let (mut up, mut down) = over(&g);
        if !entire(&up, t) || !entire(&down, t) {
            return None;
        }
        for _ in 0..DEEP {
            let (p, q) = (expand(&subst(&up, t, &Term::zero())), expand(&subst(&down, t, &Term::zero())));
            if !zero(&q) {
                if !(turned && contains(&q, TURN)) {
                    self.need(&q)?;
                } else if factors(&q).iter().any(|f| contains(f, TURN) && !matches!(f, Term::Sym(_)) && !matches!(f, Term::Pow(b, _) if matches!(**b, Term::Sym(_)))) {
                    return None;
                }
                return Some(expand(&mul(vec![p, inv(q)])));
            }
            if !zero(&p) {
                return None;
            }
            up = expand(&diff(&up, t).ok()?);
            down = expand(&diff(&down, t).ok()?);
        }
        None
    }

    // ------------------------------------------------------------ 級数・θ の積分

    fn series(&self, n: &str, from: &Expr, body: &Expr) -> Option<Term> {
        let from = integer(&self.term(from, &[], &[])?)?;
        if from.unsigned_abs() as usize > 4 * DEEP {
            return None;
        }
        let whole = |t: &Term| -> Option<(i64, Term)> {
            // αn + β
            let c = poly_in(&expand(t), n)?;
            let [b, a] = c.as_slice() else { return None };
            Some((integer(a)?, b.clone()))
        };
        let g = {
            let defs = crate::expand::current_defs();
            crate::exact::with_work_limit(super::WORK, || {
                let mut c = Converter::new(&defs, self.params);
                for (n, p) in self.props() {
                    c.hold(&n, sym(&n), p);
                }
                c.hold(n, sym(n), Props::INTEGER);
                c.term(body).ok()
            })
            .0?
        };
        let g = expand(&self.polar(&g)?);
        let u = "#q";
        let mut sum = Vec::new();
        for t in summands(&g) {
            let (mut constant, mut poly, mut ratio, mut root, mut fact) = (Vec::new(), vec![Term::one()], Vec::new(), Vec::new(), None);
            for f in factors(&t) {
                if !contains(&f, n) {
                    constant.push(f);
                    continue;
                }
                match &f {
                    Term::Pow(b, k) if !contains(b, n) => {
                        let (a, k0) = whole(k)?;
                        constant.push(pow((**b).clone(), k0.clone()));
                        ratio.push(pow((**b).clone(), Term::int(a)));
                        // 0 の負の累乗は無い
                        if a < 0 || integer(&k0).is_none_or(|k0| k0 + a * from < 0) {
                            self.need(b)?;
                        }
                        root.push(match (integer(b), a % 2) {
                            (_, 0) => pow((**b).clone(), Term::int(a / 2)),
                            (Some(-1), _) => i(),
                            _ => pow(pow((**b).clone(), Term::int(a)), Term::rat(1, 2)),
                        });
                    }
                    Term::Pow(b, k) if integer(k) == Some(-1) && matches!(&**b, Term::Fn(Func::Gamma, v) if v.len() == 1) && fact.is_none() => {
                        let Term::Fn(_, v) = &**b else { return None };
                        let (a, b) = whole(&v[0])?;
                        fact = Some((a, integer(&b)? - 1));
                    }
                    f => {
                        let c = poly_in(f, n)?;
                        let mut out = vec![Vec::new(); poly.len() + c.len() - 1];
                        for (a, x) in poly.iter().enumerate() {
                            for (b, y) in c.iter().enumerate() {
                                out[a + b].push(mul(vec![x.clone(), y.clone()]));
                            }
                        }
                        poly = out.into_iter().map(add).collect();
                    }
                }
            }
            if poly.len() > DEEP {
                return None;
            }
            let q = mul(ratio);
            // Σ_{n≥0} P(n)uⁿ·c_n = P(u d/du) Σ c_n uⁿ
            let applied = |base: Term| -> Option<Term> {
                let (mut now, mut out) = (base, Vec::new());
                for (j, a) in poly.iter().enumerate() {
                    if j > 0 {
                        now = mul(vec![sym(u), diff(&now, u).ok()?]);
                    }
                    out.push(mul(vec![a.clone(), now.clone()]));
                }
                Some(subst(&add(out), u, &q))
            };
            let one = |k: i64, below: Term| mul(vec![add(poly.iter().enumerate().map(|(j, a)| mul(vec![a.clone(), if j == 0 { Term::one() } else { pow(Term::int(k), Term::int(j as i64)) }])).collect()), if k == 0 { Term::one() } else { pow(q.clone(), Term::int(k)) }, below]);
            let value = match fact {
                None => {
                    if !self.within(&q, &Term::one())? {
                        return None;
                    }
                    let all = applied(inv(sub(Term::one(), sym(u))))?;
                    if from < 0 {
                        self.need(&q)?;
                    }
                    let early = (0..from).map(|k| neg(one(k, Term::one()))).chain((from..0).map(|k| one(k, Term::one())));
                    add(std::iter::once(all).chain(early).collect())
                }
                Some((1, 0)) => {
                    // 負の番号の 1/n! は 0
                    let early = (0..from).map(|k| neg(one(k, inv(factorial(&Term::int(k))))));
                    add(std::iter::once(applied(e(sym(u)))?).chain(early).collect())
                }
                Some((2, b @ (0 | 1))) if poly.len() == 1 && from == 0 => {
                    let w = mul(root);
                    let (a, c) = (e(w.clone()), e(neg(w.clone())));
                    let v = if b == 0 { add(vec![a, c]) } else { mul(vec![sub(a, c), inv(w)]) };
                    mul(vec![Term::rat(1, 2), poly[0].clone(), v])
                }
                _ => return None,
            };
            constant.push(value);
            sum.push(mul(constant));
        }
        Some(add(sum))
    }

    /// 1 周の $\int G(e^{i\theta})d\theta=\oint_{\lvert w\rvert=1}\frac{G(w)}{iw}dw$
    fn turn(&self, theta: &str, lo: &Expr, hi: &Expr, body: &Expr) -> Option<Term> {
        let (a, b) = (number(&self.term(lo, &[], &[])?)?, number(&self.term(hi, &[], &[])?)?);
        if a.im != 0.0 || (b - a - std::f64::consts::TAU).norm() > 1e-12 {
            return None;
        }
        let mut c = body.clone();
        // θ は実数
        c = c.rewrite(&|x| matches!(x, Expr::Var(n) if n == theta).then(|| Expr::Var("#θ".into())));
        let mut page = Page { letters: self.letters.clone(), given: self.given.clone(), params: self.params, nonzero: RefCell::default(), unsure: RefCell::default() };
        page.letters.push(Letter { name: "#θ".into(), kind: Kind::Real, range: None });
        let g = page.polar(&page.closed(&c, &["#θ"])?)?;
        let w = "#ω";
        fn wound(t: &Term, theta: &str, w: &str) -> Option<Term> {
            if !contains(t, theta) {
                return Some(t.clone());
            }
            let all = |v: &[Term]| v.iter().map(|t| wound(t, theta, w)).collect::<Option<Vec<_>>>();
            match t {
                Term::Add(v) => Some(add(all(v)?)),
                Term::Mul(v) => Some(mul(all(v)?)),
                Term::Pow(b, k) if **b == Term::Atom(Atom::E) => {
                    let c = poly_in(&expand(k), theta);
                    if let Some([c0, c1]) = c.as_deref() {
                        let turns = integer(&mul(vec![c1.clone(), neg(i())]))?;
                        return Some(mul(vec![e(c0.clone()), pow(sym(w), Term::int(turns))]));
                    }
                    // e^{λre^{iθ}−iθ}: θ の 1 次の項は w の累乗
                    let (mut out, mut rest) = (Vec::new(), Vec::new());
                    for s in summands(&expand(k)) {
                        match poly_in(&s, theta).as_deref() {
                            Some([c0, c1]) if contains(&s, theta) => {
                                out.push(pow(sym(w), Term::int(integer(&mul(vec![c1.clone(), neg(i())]))?)));
                                rest.push(c0.clone());
                            }
                            _ => rest.push(wound(&s, theta, w)?),
                        }
                    }
                    out.push(e(add(rest)));
                    Some(mul(out))
                }
                Term::Pow(b, k) if !contains(k, theta) => Some(pow(wound(b, theta, w)?, (**k).clone())),
                _ => None,
            }
        }
        let g = wound(&exponentials(&g), "#θ", w)?;
        let out = self.around(&mul(vec![g, inv(mul(vec![i(), sym(w)]))]), w, &Term::zero(), &Term::one())?;
        page.nonzero.borrow().iter().for_each(|x| self.nonzero.borrow_mut().push(x.clone()));
        Some(out)
    }

    // ------------------------------------------------------------ 反例

    /// 文字に数を入れて、両辺の値が違う点
    fn missed(&self, sides: &[(Expr, Expr)]) -> Option<Vec<(String, String)>> {
        let int = |k: i64| if k < 0 { Expr::Neg(Box::new(Expr::Num(-k as f64))) } else { Expr::Num(k as f64) };
        let half = || Expr::Bin(BinOp::Div, Box::new(int(1)), Box::new(int(2)));
        let pool = |l: &Letter| -> Vec<Expr> {
            match l.kind {
                Kind::Complex => vec![int(1), Expr::Const(Constant::I), half(), Expr::Bin(BinOp::Div, Box::new(int(3)), Box::new(int(2))), int(2), Expr::Bin(BinOp::Div, Box::new(Expr::Const(Constant::I)), Box::new(int(3))), int(0), int(3)],
                Kind::Real => vec![int(1), int(2), half(), int(3), int(-1), int(0)],
                Kind::Whole(lo) => match lo {
                    Some(lo) => (lo..lo + 4).map(int).collect(),
                    None => [-1, 1, 0, 2, -2].into_iter().map(int).collect(),
                },
            }
        };
        let pools: Vec<Vec<Expr>> = self.letters.iter().map(pool).collect();
        let total: usize = pools.iter().map(Vec::len).product();
        let mut picks: Vec<Vec<usize>> = (0..total.min(4000))
            .map(|k| {
                let mut k = k;
                pools.iter().map(|p| { let j = k % p.len(); k /= p.len(); j }).collect()
            })
            .collect();
        picks.sort_by_key(|p: &Vec<usize>| p.iter().sum::<usize>());
        for pick in picks.into_iter().take(TRIES) {
            if crate::timing::overtime() {
                return None;
            }
            let at: Vec<(&Letter, &Expr)> = self.letters.iter().zip(&pools).zip(&pick).map(|((l, p), j)| (l, &p[*j])).collect();
            let put = |x: &Expr| x.substitute(&|n: &str| at.iter().find(|(l, _)| l.name == n).map(|(_, x)| (*x).clone()));
            let place = |f: &Formula| crate::logic::substitute(f, &|n: &str| at.iter().find(|(l, _)| l.name == n).map(|(_, x)| (*x).clone()));
            let ranged = at.iter().all(|(l, x)| match &l.range {
                Some(s @ SetE::Interval { .. }) => crate::belongs::holds(&Formula::In((*x).clone(), s.clone()), self.params) == Some(true),
                Some(s @ (SetE::Inter(..) | SetE::Diff(..) | SetE::Named(_))) => crate::belongs::holds(&Formula::In((*x).clone(), s.clone()), self.params) == Some(true),
                _ => true,
            });
            if !ranged || !self.given.iter().all(|g| crate::belongs::holds(&place(g), self.params) == Some(true)) {
                continue;
            }
            let bare = Page { letters: Vec::new(), given: Vec::new(), params: self.params, nonzero: RefCell::default(), unsure: RefCell::default() };
            for (l, r) in sides {
                let (Some(a), Some(b)) = (bare.value(&put(l)), bare.value(&put(r))) else { continue };
                if !bare.nonzero.borrow().iter().all(|x| bare.sure(x)) {
                    continue;
                }
                let turned = |t: &Term, u: Term| number(&subst(t, TURN, &u));
                let apart = |p: num_complex::Complex64, q: num_complex::Complex64| (p - q).norm() > 1e-6 * (1.0 + p.norm() + q.norm());
                // 近づく向きで値が変わる極限は無いので、等しくない
                let differs = [Term::one(), i()].into_iter().any(|u| matches!((turned(&a, u.clone()), turned(&b, u)), (Some(p), Some(q)) if apart(p, q)));
                if differs {
                    return Some(at.iter().map(|(l, x)| (l.name.clone(), format!("= {}", told(x)))).collect());
                }
            }
        }
        None
    }
}

/// 関数の行を開いた式。回数が文字の導関数 $f^{(n)}(a)$ の $f(a)$ は、開くと値になるので、そのまま
fn unfolded(x: &Expr) -> Expr {
    x.rewrite(&|x| match x {
        Expr::Op { op, .. } if op == crate::parser::ORDERED_DERIVATIVE => Some(x.clone()),
        Expr::Apply { .. } => Some(judge::induction::opened(x)),
        _ => None,
    })
}

/// 複素数の文字の残る周回積分・留数の等式で、ここでも、実部と虚部に直す道でも決まらなかったときの答え
pub(crate) fn undecided(source: &str, params: &Params) -> Option<Result<Plot, String>> {
    if !source.trim_start().starts_with("@forall(") || !source.contains('ℂ') || !(source.contains("@intset(") || source.contains("@res(")) {
        return None;
    }
    let f = crate::views::complex_sets::written(|| crate::parser::parse_formula(source, &crate::expand::names())).ok()?;
    let has = Cell::new(false);
    let _ = f.rewrite_exprs(&|x| {
        has.set(has.get() || special(x));
        None
    });
    has.get().then(|| {
        crate::expand::set_kind("真か偽か、この方法では決められません（積分・留数を、文字を残した式に直せませんでした。極が積分路の中か外かが条件から決まらない・円の上に来る値があるなど）".into());
        crate::expand::note_reached(&f, params);
        Ok(Plot::Multi(Vec::new()))
    })
}

/// 反例の値の文
fn told(x: &Expr) -> String {
    let (re, im) = crate::views::complex_sets::region::split(x);
    crate::views::complex_sets::statement::text(&(re, im))
}

fn props(l: &Letter) -> Props {
    match l.kind {
        Kind::Complex => Props::NONE,
        Kind::Whole(Some(1..)) => Props::INTEGER | Props::POSITIVE,
        Kind::Whole(Some(0)) => Props::INTEGER | Props::NONNEG,
        Kind::Whole(_) => Props::INTEGER,
        Kind::Real => match &l.range {
            Some(SetE::Interval { lo: Expr::Num(v), lo_open, .. }) if *v > 0.0 || *v == 0.0 && *lo_open => Props::REAL | Props::POSITIVE,
            Some(SetE::Interval { lo: Expr::Num(0.0), .. }) => Props::REAL | Props::NONNEG,
            _ => Props::REAL,
        },
    }
}

fn factorial(n: &Term) -> Term {
    call(Func::Gamma, vec![expand(&add(vec![n.clone(), Term::one()]))])
}

/// 1 文字の有理数係数の有理式が、数と平方の積なら、その平方根。平方でなければ、根号のまま
fn square_root(t: &Term) -> Option<Term> {
    let mut names = Vec::new();
    collect_syms(t, &mut names);
    let [v] = names.as_slice() else { return None };
    if v.starts_with(BAR) {
        return None;
    }
    let (up, down) = over(t);
    let part = |t: &Term| -> Option<(num::Rat, Option<Term>)> {
        let p = crate::exact::poly::to_poly(&expand(t), v)?;
        let all = crate::exact::poly::squarefree(&p);
        let root = all.iter().all(|(_, k)| k % 2 == 0).then(|| crate::exact::poly::from_poly(&all.iter().fold(crate::exact::poly::Poly::constant(num::Rat::ONE), |a, (g, k)| a.mul(&g.pow(k / 2))), v));
        Some((p.lc(), root))
    };
    let half = num::Rat::from_parts(num::Int::ONE, 2u8.into());
    let ((a, p), (b, q)) = (part(&up)?, part(&down)?);
    match (p, q) {
        (Some(p), Some(q)) => Some(mul(vec![crate::exact::term::rational_power(&(a / b), &half), p, inv(q)])),
        _ => Some(pow(t.clone(), Term::rat(1, 2))),
    }
}

/// 文字の入った根号があるか
fn contains_root(t: &Term) -> bool {
    match t {
        Term::Pow(b, k) => k.is_number() && integer(k).is_none() && !b.is_number() || contains_root(b),
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) => v.iter().any(contains_root),
        _ => false,
    }
}

/// 平方の形の式の、平方根の 1 つ（$-a^2$ なら $ia$）
fn root_of(t: &Term) -> Option<Term> {
    // 1 文字の有理式の平方 $\frac{(1-r^2)^2}{4r^2}$
    if let Some(root) = square_root(t) {
        return Some(root);
    }
    let mut out = Vec::new();
    for f in factors(t) {
        out.push(match &f {
            Term::Num(q) => crate::exact::term::rational_power(q, &num::Rat::from_parts(num::Int::ONE, 2u8.into())),
            Term::Pow(b, k) if integer(k).is_some_and(|k| k % 2 == 0) => pow((**b).clone(), Term::int(integer(k)? / 2)),
            f if f.is_number() => pow(f.clone(), Term::rat(1, 2)),
            _ => return None,
        });
    }
    Some(mul(out))
}
