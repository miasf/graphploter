//! 積分の値を文字のまま求められない極限と、番号を直に使う漸化式の極限。
//!
//! - **集中する核**（[`concentrated`]）: $\lim_{n\to\infty}\int_a^bg(x)K_n(x)dx$ で、$K_n$ が $x=c$ に集中していくとき、$g(c)\cdot\lim\int K_n$
//!   （$c$ が端なら半分、$[a,b]$ の外なら 0）。$K_n$ は $h_ne^{-A_n(x-c)^2}$・$h_n(A_n(x-c)^2+B_n)^{-p}$（$p>\frac12$）・端に集中する $h_ne^{-A_nx}$。
//!   ほかに、いちばん大きい所へ集中する $h_nb(x)^{p_n}$（$b$ は 1 次か 2 次。$(n+1)x^n$・$\sqrt n(1-x^2)^n$。[`peaked`]）。
//!   $A_n\to\infty$（分数のほうは $A_n/B_n\to\infty$）と、$h_n$ × 核の全体の積分が有限の値に近づくことを確かめる。$g$ は $[a,b]$ で連続
//! - **相似変換**（[`scaled`]）: 条件が大きさ $r$ の同次式 $q(x-c)\le Cr^d$ の領域の上の積分は、$x=c+ru$ と置くと
//!   $r^n\int_{q(u)\le C}f(c+ru)\,du$。$f$ が多項式なら $r$ の多項式になり、連続なだけでも $r\to0$ で $r^n\lvert D_1\rvert(f(c)+o(1))$
//! - **部分和どうしの差** $a_{n+1}-a_n$（[`super::partial_sums`]）
//! - **番号を使う漸化式**（[`general_term`]）: $a_m=R(m)a_{m-1}+S(m)$ の一般項は、$P(m)=\prod R$ として
//!   $a_m=P(m)\left(a_{k_0}+\sum\frac{S(j)}{P(j)}\right)$。積と和が閉じた形になるときだけ。はじめの項を漸化式から計算した値と比べて確かめる

use super::assume::Props;
use super::convert::Converter;
use super::infinite_sum::has;
use super::limit::{limit, Lim, Point};
use super::num::{self, Int, Nat, Rat};
use super::term::{add, call, mul, neg, pow, sub, Atom, Term};
use super::{commands, definite, diff, separation, solve, Budget, Stop};
use crate::functions::Func;
use crate::parser::{BinOp, Expr};
use std::cell::{Cell, RefCell};

/// 積分を置く文字
const HELD: &str = "#J";
/// 0 に近づく正の数・限りなく大きくなる数の文字
const SMALL: &str = "#h";
const LARGE: &str = "#n";
/// 一般項を確かめる項の数
const CHECKED: i64 = 12;

/// 上の形の極限なら、その値
pub(crate) fn limit_of(c: &mut Converter, var: &str, args: &[Expr], body: &Expr) -> Option<Result<Term, Stop>> {
    let (to, side) = match args {
        [t] => (t, 0),
        [t, s] => (t, if s.is_minus_one() { -1 } else { 1 }),
        _ => return None,
    };
    if to.infinity_sign() == Some(1) {
        if let Some(open) = with_general_terms(c, var, body) {
            return Some(c.term(&Expr::Binder { op: "lim".into(), var: var.into(), args: args.to_vec(), body: Box::new(open) }));
        }
        // 部分和どうしの差 a_(n+1)−a_n
        if let Some(found) = super::partial_sums::telescoped(c, var, body) {
            return Some(found);
        }
        if let Some(open) = super::partial_sums::opened(c.context().0, var, body) {
            return Some(c.term(&Expr::Binder { op: "lim".into(), var: var.into(), args: args.to_vec(), body: Box::new(open) }));
        }
    }
    let (inside, linear) = one_integral(body)?;
    if !inside.uses_var(var) {
        return None;
    }
    // 両側からの極限は、片側ずつ
    let sides = match to.infinity_sign() {
        Some(s) => vec![s],
        None if side == 0 => vec![1, -1],
        None => vec![side],
    };
    let point = if to.infinity_sign().is_some() { None } else { Some(c.term(to).ok().filter(Term::is_number)?) };
    let mut found: Option<Term> = None;
    for s in sides {
        let v = match &inside {
            Expr::Binder { args, var: x, body: f, .. } => concentrated(c, var, point.as_ref(), s, (x, args, f), &linear)?,
            _ if point.as_ref().is_some_and(Term::is_zero) => scaled(c, var, s, &inside, &linear)?,
            _ => return None,
        };
        match &found {
            Some(old) if !commands::expand(&sub(old.clone(), v.clone())).is_zero() => return None,
            _ => found = Some(v),
        }
    }
    c.analytic = true;
    found.map(Ok)
}

/// 中身にただ 1 つある積分と、それを [`HELD`] に置き換えた式
fn one_integral(body: &Expr) -> Option<(Expr, Expr)> {
    let found: RefCell<Vec<Expr>> = RefCell::default();
    let rest = body.rewrite(&|e| {
        let own = matches!(e, Expr::Binder { op, args, .. } if op == "int" && args.len() == 2) || matches!(e, Expr::Op { op, .. } if op == "intset");
        own.then(|| {
            found.borrow_mut().push(e.clone());
            Expr::Var(HELD.into())
        })
    });
    let mut found = found.into_inner();
    (found.len() == 1).then(|| (found.remove(0), rest))
}

/// `HELD` の 1 次式 $AJ+B$ の (A, B)
fn linear_parts(c: &mut Converter, var: &str, linear: &Expr) -> Option<(Term, Term)> {
    let t = with_letters(c, &[(var, Props::REAL | Props::NONZERO), (HELD, Props::REAL)], linear)?;
    let a = diff::diff(&t, HELD).ok()?;
    if has(&a, HELD) {
        return None;
    }
    Some((a, diff::subst_checked(&t, HELD, &Term::zero()).ok()?))
}

fn with_letters(c: &mut Converter, letters: &[(&str, Props)], e: &Expr) -> Option<Term> {
    let old: Vec<_> = letters.iter().map(|(n, p)| c.hold(n, Term::Sym(n.to_string()), *p)).collect();
    let t = c.term(e);
    for ((n, _), o) in letters.iter().zip(old).rev() {
        c.release(n, o);
    }
    t.ok()
}

fn sign(t: &Term) -> Option<i32> {
    if t.is_zero() { Some(0) } else { separation::real_sign(t).or_else(|| super::values::real_sign(t)) }
}

fn far(t: &Term, n: &str) -> Option<Lim> {
    limit(&commands::expand(t), n, &Point::PlusInf, 0).ok()
}

// ---------------------------------------------------------------- 集中する核

/// 集中する核 $h\,K$ の、集中する点・幅の決まる速さ・$h\int K$
struct Kernel {
    at: Term,
    /// 端にだけ集中するか（$e^{-A(x-a)}$）
    edge: bool,
    /// 限りなく大きくなるはずの量
    rate: Term,
    mass: Term,
    /// 遠くで指数の速さで小さくなるか
    fast: bool,
}

fn factors(t: &Term) -> Vec<Term> {
    if let Term::Mul(v) = t { v.clone() } else { vec![t.clone()] }
}

/// 式のうち、文字 `n` のある項とない項
fn parted(t: &Term, n: &str) -> (Term, Term) {
    let t = commands::expand(t);
    let v = if let Term::Add(v) = t { v } else { vec![t] };
    let (a, b): (Vec<Term>, Vec<Term>) = v.into_iter().partition(|t| has(t, n));
    (add(a), add(b))
}

fn concentrated(c: &mut Converter, var: &str, to: Option<&Term>, side: i32, (x, ends, body): (&str, &[Expr], &Expr), linear: &Expr) -> Option<Term> {
    let [lo, hi] = ends else { return None };
    if x == var || lo.uses_var(var) || hi.uses_var(var) {
        return None;
    }
    let (front, rest) = linear_parts(c, var, linear)?;
    let f = with_letters(c, &[(var, Props::REAL | Props::NONZERO), (x, Props::REAL)], body)?;
    // 近づく変数を、限りなく大きくなる数の式に
    let own = |t: &Term| diff::subst_checked(t, var, &{
        let big = Term::Sym(LARGE.into());
        let s = Term::int(i64::from(side));
        match to {
            None => mul(vec![s, big]),
            Some(p) => add(vec![p.clone(), mul(vec![s, pow(big, Term::int(-1))])]),
        }
    }).ok();
    let (f, front, rest) = (own(&f)?, own(&front)?, own(&rest)?);
    let mut end = |e: &Expr| match e.infinity_sign() {
        Some(s) => Some(if s > 0 { Point::PlusInf } else { Point::MinusInf }),
        None => c.term(e).ok().filter(Term::is_number).map(Point::Finite),
    };
    let (a, b) = (end(lo)?, end(hi)?);
    if definite::cmp_points(&a, &b)? != std::cmp::Ordering::Less {
        return None;
    }
    let (mut h, mut g, mut kernel) = (vec![front], Vec::new(), None);
    for t in factors(&f) {
        match (has(&t, x), has(&t, LARGE)) {
            (false, _) => h.push(t),
            (true, false) => g.push(t),
            (true, true) if kernel.is_none() => kernel = Some(kernel_of(&t, x, &a, &b, &mut h, &mut g)?),
            _ => return None,
        }
    }
    let k = kernel?;
    if far(&k.rate, LARGE)? != Lim::PlusInf {
        return None;
    }
    let g = mul(g);
    continuous(&g, x, &a, &b, k.fast)?;
    h.push(k.mass);
    let Lim::Value(size) = far(&mul(h), LARGE)? else { return None };
    let Lim::Value(rest) = far(&rest, LARGE)? else { return None };
    let at = Point::Finite(k.at.clone());
    use std::cmp::Ordering::{Equal, Greater, Less};
    let share = match (definite::cmp_points(&a, &at)?, definite::cmp_points(&at, &b)?) {
        _ if k.edge => Term::one(),
        (Less, Less) => Term::one(),
        (Equal, _) | (_, Equal) => Term::rat(1, 2),
        (Greater, _) | (_, Greater) => Term::zero(),
    };
    let there = if share.is_zero() { Term::zero() } else { diff::subst_checked(&g, x, &k.at).ok()? };
    Some(commands::expand(&add(vec![mul(vec![size, share, there]), rest])))
}

/// 因子 `t`（`x` と [`LARGE`] の両方を含む）を、集中する核と、残り（`h` は番号だけ、`g` は x だけ）に
fn kernel_of(t: &Term, x: &str, a: &Point, b: &Point, h: &mut Vec<Term>, g: &mut Vec<Term>) -> Option<Kernel> {
    let e = |t: Term| pow(Term::Atom(Atom::E), t);
    let half = || Term::rat(1, 2);
    let inverse = |t: &Term| pow(t.clone(), Term::int(-1));
    let Term::Pow(base, power) = t else { return None };
    if **base == Term::Atom(Atom::E) {
        let (moving, fixed) = parted(power, LARGE);
        g.push(e(fixed));
        let v = solve::poly_in(&moving, x)?;
        return match v.as_slice() {
            [k0, k1, k2] => {
                let rate = commands::expand(&neg(k2.clone()));
                let at = commands::expand(&mul(vec![Term::rat(-1, 2), k1.clone(), inverse(k2)]));
                if has(&at, LARGE) {
                    return None;
                }
                h.push(e(commands::expand(&add(vec![k0.clone(), mul(vec![rate.clone(), at.clone(), at.clone()])]))));
                let mass = mul(vec![pow(Term::Atom(Atom::Pi), half()), pow(rate.clone(), Term::rat(-1, 2))]);
                Some(Kernel { at, edge: false, rate, mass, fast: true })
            }
            [k0, k1] => {
                let up = match far(k1, LARGE)? {
                    Lim::PlusInf => true,
                    Lim::MinusInf => false,
                    Lim::Value(_) => return None,
                };
                let Point::Finite(at) = (if up { b } else { a }) else { return None };
                let rate = if up { k1.clone() } else { neg(k1.clone()) };
                h.push(e(commands::expand(&add(vec![k0.clone(), mul(vec![k1.clone(), at.clone()])]))));
                Some(Kernel { at: at.clone(), edge: true, mass: inverse(&rate), rate, fast: true })
            }
            _ => None,
        };
    }
    if !has(base, LARGE) && has(power, LARGE) && !has(power, x) {
        return peaked(base, power, x, a, b, h);
    }
    // (A(x − c)² + B)^{−p}
    let p = -power.as_rat()?.clone();
    if p <= Rat::from_parts(Int::ONE, Nat::from(2u8)) {
        return None;
    }
    let v = solve::poly_in(&commands::expand(base), x)?;
    let [k0, k1, k2] = v.as_slice() else { return None };
    let at = commands::expand(&mul(vec![Term::rat(-1, 2), k1.clone(), inverse(k2)]));
    if has(&at, LARGE) {
        return None;
    }
    let low = commands::expand(&sub(k0.clone(), mul(vec![k2.clone(), at.clone(), at.clone()])));
    // どの番号でも（十分先で）B > 0、A > 0
    let positive = |t: &Term| super::gruntz::sign_at_infinity(t, LARGE).ok() == Some(1) || !has(t, LARGE) && sign(t) == Some(1);
    if !positive(&low) || !positive(k2) {
        return None;
    }
    let gamma = |q: Rat| call(Func::Gamma, vec![Term::Num(q)]);
    let less = p.clone() - Rat::from_parts(Int::ONE, Nat::from(2u8));
    let mass = mul(vec![
        pow(low.clone(), Term::Num(-less.clone())),
        pow(k2.clone(), Term::rat(-1, 2)),
        pow(Term::Atom(Atom::Pi), half()),
        gamma(less),
        inverse(&gamma(p)),
    ]);
    Some(Kernel { at, edge: false, rate: mul(vec![k2.clone(), inverse(&low)]), mass, fast: false })
}

/// $b(x)^{p}$（$p\to\infty$）の、$b$ がいちばん大きい所への集中。$b$ は $x$ の 1 次式か、上に凸でない頂点をもつ 2 次式で、$[a,b]$ で 0 以上
///
/// $M=\max b=b(c)$ として、$c$ が端で $b'(c)\ne0$ なら $\int b^p\sim\frac{M^{p+1}}{p\lvert b'(c)\rvert}$、$c$ が頂点（$b=M-k(x-c)^2$）なら $M^p\sqrt{\frac{\pi M}{pk}}$
fn peaked(base: &Term, power: &Term, x: &str, a: &Point, b: &Point, h: &mut Vec<Term>) -> Option<Kernel> {
    let (Point::Finite(p), Point::Finite(q)) = (a, b) else { return None };
    let v = solve::poly_in(&commands::expand(base), x)?;
    let at = |t: &Term| Some(commands::expand(&diff::subst_checked(base, x, t).ok()?));
    let (left, right) = (at(p)?, at(q)?);
    if sign(&left)? < 0 || sign(&right)? < 0 {
        return None;
    }
    let inverse = |t: Term| pow(t, Term::int(-1));
    let slope = commands::expand(&diff::diff(base, x).ok()?);
    let edge = |c: &Term, top: &Term, h: &mut Vec<Term>| -> Option<Kernel> {
        let s = commands::expand(&diff::subst_checked(&slope, x, c).ok()?);
        let s = match sign(&s)? { 0 => return None, 1 => s, _ => neg(s) };
        h.push(pow(top.clone(), add(vec![power.clone(), Term::one()])));
        Some(Kernel { at: c.clone(), edge: true, rate: power.clone(), mass: inverse(mul(vec![power.clone(), s])), fast: true })
    };
    match v.as_slice() {
        [_, k1] => if sign(k1)? > 0 { edge(q, &right, h) } else { edge(p, &left, h) },
        [_, k1, k2] => {
            // 下に凸（x²）は、頂点が区間の内側に無いときだけ（単調）
            let c = commands::expand(&mul(vec![Term::rat(-1, 2), k1.clone(), inverse(k2.clone())]));
            let (from, to) = (sign(&sub(c.clone(), p.clone()))?, sign(&sub(q.clone(), c.clone()))?);
            if from <= 0 || to <= 0 {
                // 単調な区間: 端の値の大きいほう。頂点が端で、そこがいちばん大きいときは下へ
                let up = sign(&sub(right.clone(), left.clone()))? > 0;
                let (end, top) = if up { (q, &right) } else { (p, &left) };
                if sign(&sub(end.clone(), c.clone()))? != 0 {
                    return edge(end, top, h);
                }
            }
            if sign(k2)? > 0 {
                return None;
            }
            let top = at(&c)?;
            (sign(&top)? > 0).then_some(())?;
            h.push(pow(top.clone(), power.clone()));
            let mass = pow(mul(vec![Term::Atom(Atom::Pi), top, inverse(mul(vec![power.clone(), neg(k2.clone())]))]), Term::rat(1, 2));
            Some(Kernel { at: c, edge: false, rate: power.clone(), mass, fast: true })
        }
        _ => None,
    }
}

/// `g` が $[a,b]$ で連続（無限の区間なら、核の減り方に負けない大きさ）か
fn continuous(g: &Term, x: &str, a: &Point, b: &Point, fast: bool) -> Option<()> {
    if !has(g, x) {
        return Some(());
    }
    if let (Point::Finite(p), Point::Finite(q)) = (a, b) {
        let (poles, _) = definite::split_points(g, x, a, b).ok()?;
        let fine = |at: &Term| diff::subst_checked(g, x, at).is_ok_and(|v| v.is_number() && !v.has_division_by_zero() && super::ball::value(&v, 64).is_ok_and(|v| v.is_real()));
        return (poles.is_empty() && fine(p) && fine(q) && smooth(g, x, true)).then_some(());
    }
    (smooth(g, x, false) && (fast || !unbounded(g, x))).then_some(())
}

/// どこでも連続な関数だけの式か。`near` なら、有限の区間で、特異点は別に調べてある
fn smooth(t: &Term, x: &str, near: bool) -> bool {
    if !has(t, x) {
        return true;
    }
    match t {
        Term::Sym(_) => true,
        Term::Add(v) | Term::Mul(v) => v.iter().all(|t| smooth(t, x, near)),
        // e の肩が有界なら（$e^{\sin x}$）、終わりの無い区間でも
        Term::Pow(b, e) if **b == Term::Atom(Atom::E) => (near || !unbounded(e, x)) && smooth(e, x, near),
        Term::Pow(b, e) => smooth(b, x, near) && e.as_rat().is_some_and(|q| near || q.is_int() && num::sign(q) > 0),
        Term::Fn(Func::Sin | Func::Cos | Func::Atan | Func::Tanh | Func::Abs, v) => v.iter().all(|t| smooth(t, x, near)),
        Term::Fn(Func::Exp, v) if !near => v.iter().all(|t| !unbounded(t, x) && smooth(t, x, near)),
        Term::Fn(Func::Exp | Func::Sinh | Func::Cosh | Func::Ln, v) => near && v.iter().all(|t| smooth(t, x, near)),
        _ => false,
    }
}

/// 有界と言えない式か（$\sin$・$\cos$・$\arctan$・$\tanh$ の多項式は有界）
fn unbounded(t: &Term, x: &str) -> bool {
    match t {
        t if !has(t, x) => false,
        Term::Add(v) | Term::Mul(v) => v.iter().any(|t| unbounded(t, x)),
        Term::Pow(b, e) => unbounded(b, x) || unbounded(e, x),
        Term::Fn(Func::Sin | Func::Cos | Func::Atan | Func::Tanh, _) => false,
        _ => true,
    }
}

// ---------------------------------------------------------------- 相似変換

/// 大きさ $r>0$ の領域の上の積分: $r$ の式と、条件に $r$ の偶数乗だけがあるか
pub(crate) struct Scaled {
    /// どの $r>0$ でも正しい値（中身が多項式のとき）
    pub exact: Option<Term>,
    /// $r^n$ の係数の、$r\to0$ の極限
    lead: Option<Term>,
    dims: i64,
    even: bool,
}

/// `@intset((x,y), 条件; dx,dy)(f)` の、条件が大きさ `r` の同次式のときの値。`c` の中で `r` は文字
pub(crate) fn by_scaling(c: &mut Converter, r: &str, region: &Expr) -> Option<Scaled> {
    let Expr::Op { op, args } = region else { return None };
    let (Some(point), Some(body)) = (args.first(), args.last()) else { return None };
    let names: Vec<String> = match point {
        Expr::Tuple(v) => v.iter().map(|e| if let Expr::Var(v) = e { Some(v.clone()) } else { None }).collect::<Option<_>>()?,
        _ => return None,
    };
    if op != "intset" || args.len() < 3 || names.iter().any(|n| n == r) {
        return None;
    }
    let letters: Vec<(&str, Props)> = names.iter().map(|n| (n.as_str(), Props::REAL)).chain([(r, Props::POSITIVE)]).collect();
    let (mut rows, mut marks) = (Vec::new(), Vec::new());
    for a in &args[1..args.len() - 1] {
        match a {
            Expr::Op { op, .. } if op.starts_with("mode:d_") => marks.push(a.clone()),
            Expr::Op { op, args } if op.starts_with("rel:") => {
                for (rel, w) in op["rel:".len()..].chars().zip(args.windows(2)) {
                    let gap = Expr::Bin(BinOp::Sub, Box::new(w[0].clone()), Box::new(w[1].clone()));
                    if !matches!(rel, '<' | '≤' | '>' | '≥') {
                        return None;
                    }
                    rows.push((rel, commands::expand(&with_letters(c, &letters, &gap)?)));
                }
            }
            Expr::Cond(f) => {
                for row in super::multiple::conditions(f, 0)? {
                    let Expr::Op { op, args } = &row else { return None };
                    for (rel, w) in op.strip_prefix("rel:")?.chars().zip(args.windows(2)) {
                        let gap = Expr::Bin(BinOp::Sub, Box::new(w[0].clone()), Box::new(w[1].clone()));
                        rows.push((rel, commands::expand(&with_letters(c, &letters, &gap)?)));
                    }
                }
            }
            _ => return None,
        }
    }
    if rows.is_empty() || !rows.iter().any(|(_, t)| has(t, r)) {
        return None;
    }
    let size = Term::Sym(r.into());
    let center = center(&rows, &names, r)?;
    // x = c + r u
    let put = |t: &Term| {
        let mut t = t.clone();
        for (n, at) in names.iter().zip(&center) {
            t = diff::subst(&t, n, &add(vec![at.clone(), mul(vec![size.clone(), Term::Sym(format!("#u{n}"))])]));
        }
        for n in &names {
            t = diff::subst(&t, &format!("#u{n}"), &Term::Sym(n.clone()));
        }
        commands::expand(&t)
    };
    let (mut conds, mut even) = (Vec::new(), true);
    for (rel, t) in &rows {
        let v = solve::poly_in(&put(t), r)?;
        let used: Vec<usize> = v.iter().enumerate().filter(|(_, t)| !t.is_zero()).map(|(k, _)| k).collect();
        let [d] = used.as_slice() else { return None };
        even &= d % 2 == 0;
        conds.push(Expr::Op { op: format!("rel:{rel}"), args: vec![crate::judge::closed::expr(&v[*d])?, Expr::Num(0.0)] });
    }
    let mut over = |f: &Term| -> Option<Term> {
        let args: Vec<Expr> = std::iter::once(point.clone()).chain(conds.iter().cloned()).chain(marks.iter().cloned()).chain([crate::judge::closed::expr(f)?]).collect();
        super::multiple::region(c, &args).ok().filter(|v| v.is_number() && !v.has_division_by_zero())
    };
    let volume = over(&Term::one())?;
    let dims = names.len() as i64;
    let f = with_letters(c, &letters, body)?;
    let f = put(&f);
    let mut over = |f: &Term| -> Option<Term> {
        let args: Vec<Expr> = std::iter::once(point.clone()).chain(conds.iter().cloned()).chain(marks.iter().cloned()).chain([crate::judge::closed::expr(f)?]).collect();
        super::multiple::region(c, &args).ok().filter(|v| v.is_number() && !v.has_division_by_zero())
    };
    let polynomial = names.iter().all(|n| solve::poly_in(&f, n).is_some());
    let exact = solve::poly_in(&f, r).filter(|_| polynomial).and_then(|v| {
        let mut all = Vec::new();
        for (k, t) in v.iter().enumerate().filter(|(_, t)| !t.is_zero()) {
            all.push(mul(vec![over(t)?, pow(size.clone(), Term::int(k as i64 + dims))]));
        }
        Some(add(all))
    });
    // 中身が中心のまわりで連続なら、r → 0 で f(c)
    let lead = names.iter().chain([&r.to_string()]).try_fold(f.clone(), |t, n| diff::subst_checked(&t, n, &Term::zero()).ok());
    let lead = lead.filter(|v| smooth_everywhere(&f, &names) && v.is_number()).map(|v| mul(vec![volume, v]));
    Some(Scaled { exact, lead, dims, even })
}

/// 有界な領域で連続な式か（指数関数も）
fn smooth_everywhere(t: &Term, names: &[String]) -> bool {
    match t {
        t if !names.iter().any(|n| has(t, n)) => true,
        Term::Sym(_) => true,
        Term::Add(v) | Term::Mul(v) => v.iter().all(|t| smooth_everywhere(t, names)),
        Term::Pow(b, e) if **b == Term::Atom(Atom::E) => smooth_everywhere(e, names),
        Term::Pow(b, e) => smooth_everywhere(b, names) && e.as_rat().is_some_and(|q| q.is_int() && num::sign(q) > 0),
        Term::Fn(Func::Sin | Func::Cos | Func::Atan | Func::Tanh | Func::Abs | Func::Exp, v) => v.iter().all(|t| smooth_everywhere(t, names)),
        _ => false,
    }
}

/// 条件の中心: 初めの 2 次の条件の、傾きが 0 の点。正の 2 乗の和のときだけ（領域が有界）
fn center(rows: &[(char, Term)], names: &[String], r: &str) -> Option<Vec<Term>> {
    rows.iter().find_map(|(rel, t)| {
        let up = matches!(rel, '<' | '≤');
        names.iter().map(|n| {
            let d = diff::diff(t, n).ok()?;
            let dd = commands::expand(&diff::diff(&d, n).ok()?);
            // 文字どうしの積の無い、2 乗の和
            let plain = !names.iter().chain([&r.to_string()]).any(|m| has(&dd, m)) && !names.iter().filter(|m| *m != n).any(|m| has(&commands::expand(&d), m));
            if !plain || sign(&dd) != Some(if up { 1 } else { -1 }) {
                return None;
            }
            let at = commands::expand(&neg(mul(vec![diff::subst(&d, n, &Term::zero()), pow(dd, Term::int(-1))])));
            (!has(&at, r)).then_some(at)
        }).collect()
    })
}

/// $r\to0$ の極限の中の、大きさ $r$ の領域の上の積分
fn scaled(c: &mut Converter, var: &str, side: i32, region: &Expr, linear: &Expr) -> Option<Term> {
    let s = by_scaling(c, var, region)?;
    if side < 0 && !s.even {
        return None;
    }
    let (a, b) = linear_parts(c, var, linear)?;
    // r → 0− は、r を −r に替えて右から（条件は r² だけなので、積分は同じ）
    let own = |t: &Term| if side < 0 { diff::subst(t, var, &neg(Term::Sym(SMALL.into()))) } else { diff::subst(t, var, &Term::Sym(SMALL.into())) };
    let zero = Point::Finite(Term::zero());
    let near = |t: &Term| match limit(&commands::expand(t), SMALL, &zero, 1).ok()? {
        Lim::Value(v) => Some(v),
        _ => None,
    };
    if let Some(v) = &s.exact {
        let v = diff::subst(v, var, &Term::Sym(SMALL.into()));
        return near(&add(vec![mul(vec![own(&a), v]), own(&b)]));
    }
    let front = near(&mul(vec![own(&a), pow(Term::Sym(SMALL.into()), Term::int(s.dims))]))?;
    Some(add(vec![mul(vec![front, s.lead?]), near(&own(&b))?]))
}

// ---------------------------------------------------------------- 番号を使う漸化式

/// 中身の、番号を直に使う漸化式の項 $a_n$・$a_{n+1}$ を、一般項の式に。1 つも無ければ None
pub(crate) fn with_general_terms(c: &mut Converter, var: &str, body: &Expr) -> Option<Expr> {
    let changed = Cell::new(false);
    let c = RefCell::new(c);
    let out = body.rewrite(&|e| {
        let Expr::Index { name, index } = e else { return None };
        if !index.uses_var(var) {
            return None;
        }
        // 番号が限りなく大きくなる 1 次式のときだけ
        crate::judge::index_form(index, var).filter(|(s, _)| *s >= 1)?;
        let (defs, params) = c.borrow().context();
        let (t, _) = general_term(defs, params, name)?;
        let t = crate::judge::closed::expr(&t)?;
        changed.set(true);
        Some(t.substitute(&|v| (v == INDEX).then(|| (**index).clone())))
    });
    changed.get().then_some(out)
}

/// 一般項の番号の文字
pub(crate) const INDEX: &str = "#m";

/// $a_{m}=R(m)a_{m-1}+S(m)$（R か S が番号を含む）で決まる数列の一般項（文字は [`INDEX`]）と、その式の正しい初めの番号
pub(crate) fn general_term(defs: &crate::expand::Defs, params: &crate::eval::Params, name: &str) -> Option<(Term, i64)> {
    let (n, shift, rule) = defs.seq(name)?.plain_step()?;
    let before = "#prev";
    let other = Cell::new(false);
    let rule = rule.rewrite(&|e| match e {
        Expr::Index { name: a, index } if a == name && crate::judge::index_form(index, n) == Some((1, shift - 1)) => Some(Expr::Var(before.into())),
        Expr::Index { .. } => {
            other.set(true);
            None
        }
        _ => None,
    });
    if other.get() || !rule.uses_var(before) || !rule.uses_var(n) {
        return None;
    }
    let from = crate::expand::first_term(name, params)?;
    // 途中の項を別に決めた数列は、初めの項だけでは決まらない
    if !defs.written_starts(name).is_empty() || params.keys().filter(|p| crate::expand::split_subscript(p).is_some_and(|(h, _)| h == name)).count() != 1 {
        return None;
    }
    let mut c = Converter::new(defs, params);
    let start = c.term(&Expr::Var(format!("{name}{from}"))).ok().filter(Term::is_number)?;
    let m = Term::Sym(INDEX.into());
    let bind = vec![(before.to_string(), Term::Sym(before.into())), (n.to_string(), add(vec![m.clone(), Term::int(-shift)]))];
    let t = c.term_with(bind, &rule).ok()?;
    let r = commands::expand(&diff::diff(&t, before).ok()?);
    if has(&r, before) || r.is_zero() {
        return None;
    }
    let s = diff::subst_checked(&t, before, &Term::zero()).ok()?;
    // 項をはじめから。0 で割る番号があれば、数列はそこで切れる
    let at = |t: &Term, k: i64| diff::subst_checked(t, INDEX, &Term::int(k)).ok().filter(|v| v.is_number() && !v.has_division_by_zero());
    if let Some((top, low)) = super::poly::to_rational(&r, INDEX) {
        let budget = Budget::new(400_000);
        let zero = |p| super::infinite_prod::integer_root_from(p, &Int::from(from + 1), &budget).ok();
        if zero(&low)?.is_some() {
            return None;
        }
        // 掛ける数が 0 になる番号から先は、ずっと 0
        if let Some(k) = zero(&top)? {
            return s.is_zero().then(|| i64::try_from(&k).ok().map(|k| (Term::zero(), k)))?;
        }
    } else {
        return None;
    }
    let budget = Budget::new(1_000_000);
    let lo = Term::int(from + 1);
    let j = "#j";
    let of = |t: &Term, v: &str| diff::subst(t, INDEX, &Term::Sym(v.into()));
    let product = super::finite_prod::closed_form(&of(&r, j), j, &lo, &m, &budget).ok()??;
    let sum = if s.is_zero() {
        Term::zero()
    } else {
        let item = mul(vec![s, pow(product.clone(), Term::int(-1))]);
        let item = super::simplify::simplify_full(&item, &super::assume::Assumptions::new().with(INDEX, Props::NATURAL), super::simplify::Prefer::Any, &budget).term;
        super::finite_sum::closed_form(&of(&item, j), j, &lo, &m, &budget).ok()??
    };
    let general = mul(vec![product, add(vec![start.clone(), sum])]);
    // 漸化式から計算した項と比べる
    let mut now = start;
    for k in from..from + CHECKED {
        if k > from {
            let v = diff::subst(&t, before, &now);
            now = commands::expand(&at(&v, k)?);
        }
        let gap = sub(at(&general, k)?, now.clone());
        if !gap.is_zero() && super::ball::is_zero(&gap, &mut Vec::new()) != Some(true) {
            return None;
        }
    }
    Some((general, from))
}
