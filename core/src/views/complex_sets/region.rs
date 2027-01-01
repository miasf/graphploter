//! 複素数の集合 S への所属 $u+iv\in S$ を、実部 u と虚部 v の実数の条件に直す（文書 34 の NS4）。書き方が違っても同じ集合なら、
//! 条件は同じか、[`crate::judge`] が比べられる形になる。
//!
//! 式の集合 $\{f(t)\mid\text{条件}\}$ は、$f(t)=u+iv$ を解いて t を消す（どれも同値な書き換えだけ。近似はしない）:
//!
//! - **1 次**（[`linear`]）: f が実数の文字の 1 次式（$a+b(1+i)$・$\overline z$・$iz+1$）。2 つの文字について解き、条件へ入れる
//! - **極形式**（[`polar`]）: $f=c+C\,\rho\,e^{i\varphi}$（$re^{i\theta}$・$r(\cos\theta+i\sin\theta)$・$e^w$）。大きさと偏角に分ける
//! - **全部の値を取る関数**（[`onto`]）: 定数でない多項式・$\sin$・$\cos$ を $\mathbb C$ の全部で動かしたものは $\mathbb C$。$\tan$ は ±i だけを取らない
//! - **1 次分数式**（[`mobius`]）: $\frac{az+b}{cz+d}$ を z について解く
//!
//! どれでもなければ、∃ の付いた条件のまま（$\exists t\ (\text{条件}\wedge f(t)=u+iv)$）返す。

use super::condition::{and, chain, constant, wedge, square, squared};
use super::{im_name, is_complex, open, real_name, re_name, IMAGE, PLANE, ROOT};
use crate::expand::sliders;
use crate::functions::Func;
use crate::logic::{conjuncts, substitute};
use crate::parser::{uses_i, BinOp, Chain, Constant, Expr, Formula, Rel, SetE};
use crate::set_image::complex::{bin, call, is, neg, parts, ZERO};
use std::cell::Cell;
use std::f64::consts::PI;

/// 集合の入れ子の深さ
const DEPTH: usize = 24;

thread_local! {
    /// 付け替える名前の番号
    static FRESH: Cell<usize> = const { Cell::new(0) };
    static NESTED: Cell<usize> = const { Cell::new(0) };
}

fn var(n: &str) -> Expr {
    Expr::Var(n.into())
}

fn num(v: f64) -> Expr {
    if v < 0.0 { Expr::Neg(Box::new(Expr::Num(-v))) } else { Expr::Num(v) }
}

pub(super) fn or(v: Vec<Formula>) -> Formula {
    let mut out: Vec<Formula> = Vec::new();
    for f in v {
        match f {
            Formula::False => {}
            Formula::True => return Formula::True,
            Formula::Or(w) => out.extend(w),
            f => out.push(f),
        }
    }
    match out.len() {
        0 => Formula::False,
        1 => out.remove(0),
        _ => Formula::Or(out),
    }
}

pub(super) fn not(f: Formula) -> Formula {
    match f {
        Formula::True => Formula::False,
        Formula::False => Formula::True,
        Formula::Not(g) => *g,
        f => Formula::Not(Box::new(f)),
    }
}

fn eq(a: Expr, b: Expr) -> Formula {
    chain(a, Rel::Eq, b)
}

/// 数だけの式か（虚数単位も無い）
fn is_number(e: &Expr) -> bool {
    let mut names = Vec::new();
    e.collect_vars(&mut names);
    !uses_i(e) && names.iter().all(|n| crate::expand::is_slider(n))
}

/// 数だけの実数の式の符号（丸めた値の近さでしか分からなければ None）
fn sign(e: &Expr) -> Option<i32> {
    match e {
        Expr::Num(v) => Some(if *v > 0.0 { 1 } else if *v < 0.0 { -1 } else { 0 }),
        e if is_number(e) => crate::belongs::order(e, &ZERO, &sliders()),
        _ => None,
    }
}

/// 数だけの式で、値が整数なら、その数に
pub(super) fn fold(e: Expr) -> Expr {
    if matches!(e, Expr::Num(_) | Expr::Var(_)) || uses_i(&e) {
        return e;
    }
    let mut names = Vec::new();
    e.collect_vars(&mut names);
    if !names.is_empty() {
        return e;
    }
    match crate::belongs::exact_rational(&e, &sliders()).and_then(|r| crate::exact::num::as_int(&r)).and_then(|n| i64::try_from(n).ok()) {
        Some(n) if n.abs() < 1 << 52 => num(n as f64),
        _ => e,
    }
}

fn add(a: Expr, b: Expr) -> Expr {
    fold(match b {
        Expr::Neg(b) => bin(BinOp::Sub, a, *b),
        b => bin(BinOp::Add, a, b),
    })
}

fn sub(a: Expr, b: Expr) -> Expr {
    fold(match b {
        Expr::Neg(b) => bin(BinOp::Add, a, *b),
        b => bin(BinOp::Sub, a, b),
    })
}

fn mul(a: Expr, b: Expr) -> Expr {
    fold(match b {
        Expr::Neg(b) => neg(bin(BinOp::Mul, a, *b)),
        b => bin(BinOp::Mul, a, b),
    })
}

fn div(a: Expr, b: Expr) -> Expr {
    fold(match (a, b) {
        (a, Expr::Neg(b)) => neg(bin(BinOp::Div, a, *b)),
        (Expr::Neg(a), b) => neg(bin(BinOp::Div, *a, b)),
        (a, b) => bin(BinOp::Div, a, b),
    })
}

/// 実部・虚部から複素数の式に
pub(super) fn number(u: &Expr, v: &Expr) -> Expr {
    if is(v, 0.0) {
        return u.clone();
    }
    let im = Expr::Bin(BinOp::Mul, Box::new(Expr::Const(Constant::I)), Box::new(v.clone()));
    if is(u, 0.0) { im } else { Expr::Bin(BinOp::Add, Box::new(u.clone()), Box::new(im)) }
}

/// 式の実部と虚部
pub(crate) fn split(e: &Expr) -> (Expr, Expr) {
    // √2・√(x² + y²) のような、値が実数と分かる式の Re・Im は、書いたままの式と 0
    let real = |e: &Expr| {
        let mut names = Vec::new();
        e.collect_vars(&mut names);
        !uses_i(e) && if names.is_empty() { value(e).is_some() } else { surely_real(e) }
    };
    let tidy = |e: Expr| {
        e.rewrite(&|x| match x {
            Expr::Call(Func::Re, v) if v.len() == 1 && real(&v[0]) => Some(v[0].clone()),
            Expr::Call(Func::Im, v) if v.len() == 1 && real(&v[0]) => Some(ZERO),
            _ => None,
        })
    };
    let e = waves(&open(e));
    if real(&e) {
        return (e, ZERO);
    }
    let (a, b) = parts(&e, &real_name);
    let zero = |e: Expr| if vanishing(&e) { ZERO } else { e };
    (zero(tidy(a)), zero(tidy(b)))
}

/// 複素数の $\cos w$・$\sin w$・$\cosh w$・$\sinh w$ を、$e^{\pm iw}$・$e^{\pm w}$ の式に（実部と虚部に分けられるように）
fn waves(e: &Expr) -> Expr {
    e.rewrite(&|x| {
        let Expr::Call(f @ (Func::Cos | Func::Sin | Func::Cosh | Func::Sinh), v) = x else { return None };
        if v.len() != 1 || !uses_i(&v[0]) || crate::set_image::complex::always_real(&v[0], &real_name) {
            return None;
        }
        let i = || Expr::Const(Constant::I);
        let w = waves(&v[0]);
        let w = if matches!(f, Func::Cos | Func::Sin) { bin(BinOp::Mul, i(), w) } else { w };
        let (p, q) = (call(Func::Exp, w.clone()), call(Func::Exp, neg(w)));
        let sum = Expr::Bin(if matches!(f, Func::Cos | Func::Cosh) { BinOp::Add } else { BinOp::Sub }, Box::new(p), Box::new(q));
        let two = Expr::Num(2.0);
        Some(bin(BinOp::Div, sum, if *f == Func::Sin { bin(BinOp::Mul, two, i()) } else { two }))
    })
}

/// 根号の中が 0 以上と分かる √ も入れて、値がいつも実数と分かる式か
fn surely_real(e: &Expr) -> bool {
    fn nonnegative(e: &Expr) -> bool {
        match e {
            Expr::Num(v) => *v >= 0.0,
            Expr::Bin(BinOp::Pow, a, b) => matches!(**b, Expr::Num(n) if n > 0.0 && n % 2.0 == 0.0) && surely_real(a),
            Expr::Bin(BinOp::Add | BinOp::Mul, a, b) => nonnegative(a) && nonnegative(b),
            Expr::Call(Func::Abs, _) => true,
            Expr::Call(Func::Sqrt, v) => v.len() == 1 && nonnegative(&v[0]),
            _ => false,
        }
    }
    let plain = e.rewrite(&|x| match x {
        Expr::Call(Func::Sqrt, v) if v.len() == 1 && nonnegative(&v[0]) => Some(Expr::Num(1.0)),
        _ => None,
    });
    crate::set_image::complex::always_real(&plain, &real_name)
}

/// 0 を掛けた項だけの式か（Re・Im を直した後に残る √2·0 など）
fn vanishing(e: &Expr) -> bool {
    match e {
        Expr::Num(v) => *v == 0.0,
        Expr::Neg(a) => vanishing(a),
        Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => vanishing(a) && vanishing(b),
        Expr::Bin(BinOp::Mul, a, b) => (vanishing(a) && finite(b)) || (vanishing(b) && finite(a)),
        _ => false,
    }
}

/// どこでも値のある式（多項式と、数）
fn finite(e: &Expr) -> bool {
    match e {
        Expr::Num(v) => v.is_finite(),
        Expr::Var(_) | Expr::Const(_) => true,
        Expr::Neg(a) => finite(a),
        Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => finite(a) && finite(b),
        e => is_number(e) && value(e).is_some(),
    }
}

// ------------------------------------------------------------ 論理式

/// 複素数の入った論理式を、実数の式だけの論理式に（同値な書き換えだけ）。複素数を動く ∀・∃ は、実部と虚部の 2 つの ∀・∃ にする。
/// 直せない所があれば None
pub(super) fn lower(f: &Formula) -> Option<Formula> {
    let bx = |g: &Formula| lower(g).map(Box::new);
    let all = |v: &[Formula]| v.iter().map(lower).collect::<Option<Vec<_>>>();
    Some(match f {
        Formula::True | Formula::False => f.clone(),
        Formula::And(v) => and(all(v)?),
        Formula::Or(v) => or(all(v)?),
        Formula::Not(a) => not(lower(a)?),
        Formula::Xor(a, b) => Formula::Xor(bx(a)?, bx(b)?),
        Formula::Iff(a, b) => Formula::Iff(bx(a)?, bx(b)?),
        Formula::Implies(a, b) => match (lower(a)?, lower(b)?) {
            (Formula::True, b) => b,
            (Formula::False, _) | (_, Formula::True) => Formula::True,
            (a, Formula::False) => not(a),
            (a, b) => Formula::Implies(Box::new(a), Box::new(b)),
        },
        Formula::Nand(a, b) => not(and(vec![lower(a)?, lower(b)?])),
        Formula::Nor(a, b) => not(or(vec![lower(a)?, lower(b)?])),
        // 1 段で積むスタックを小さく（⇒ を何百もつないだ行は、ここを段の数だけ積む。depth.rs の LEVEL）
        _ => return lower_part(f),
    })
}

/// [`lower`] の、論理のつなぎでない所（比べ・所属・∀・∃）
#[inline(never)]
fn lower_part(f: &Formula) -> Option<Formula> {
    Some(match f {
        Formula::Chain(c) if c.exprs.iter().any(has_arg) => super::condition::sector(&Formula::Chain(Chain { exprs: c.exprs.iter().map(open).collect(), ..c.clone() }))?,
        Formula::Chain(c) => {
            let sides: Vec<(Expr, Expr)> = c.exprs.iter().map(split).collect();
            let mut out: Vec<Formula> = c.exprs.iter().map(defined).collect::<Option<_>>()?;
            for (k, rel) in c.rels.iter().enumerate() {
                let ((p, q), (r, s)) = (&sides[k], &sides[k + 1]);
                // |u| と |v|（0 以上の数）の比べは、2 乗どうしで
                if let (Some((a, x)), Some((b, y))) = (squared(&open(&c.exprs[k])), squared(&open(&c.exprs[k + 1]))) {
                    if x || y {
                        out.push(relation(a, *rel, b));
                        continue;
                    }
                }
                if *rel == Rel::Eq {
                    out.push(relation(p.clone(), Rel::Eq, r.clone()));
                    out.push(relation(q.clone(), Rel::Eq, s.clone()));
                } else {
                    // 大小は、両辺が実数のときだけ
                    out.push(relation(q.clone(), Rel::Eq, ZERO));
                    out.push(relation(s.clone(), Rel::Eq, ZERO));
                    out.push(relation(p.clone(), *rel, r.clone()));
                }
            }
            and(out)
        }
        Formula::Ne(a, b) => {
            let same = lower(&eq(a.clone(), b.clone()))?;
            and(vec![defined(a)?, defined(b)?, not(same)])
        }
        Formula::In(p, s) => member(p, s)?,
        Formula::Set(_) => return None,
        Formula::Big { or, vars: Expr::Var(n), cond, body } => {
            let inside = Formula::And(vec![(**cond).clone(), (**body).clone()]);
            let body = if *or { inside } else { Formula::Implies(cond.clone(), body.clone()) };
            lower(&Formula::Quant { exists: *or, var: n.clone(), range: Some(Box::new(SetE::Numbers('ℤ'))), body: Box::new(body) })?
        }
        Formula::Big { .. } => return None,
        Formula::Quant { var, .. } if crate::expand::is_slider(var) => lower(&hidden(f))?,
        Formula::Quant { exists, var: z, range, body } => {
            let given = match range {
                Some(s) => Some(((**s).clone(), (**body).clone())),
                None => complex_range(*exists, z, body),
            };
            // 外の複素数の実部・虚部の名前と、z を分けた名前が重なるなら、z の名前を変える
            let apart = given.as_ref().is_some_and(|(s, body)| {
                let mut outer = Vec::new();
                Formula::And(vec![Formula::Set(s.clone()), body.clone()]).collect_vars(&mut outer);
                is_complex(s) && outer.iter().any(|n| *n == re_name(z) || *n == im_name(z))
            });
            let (z, given) = if apart {
                let new = fresh(z);
                let body = given.map(|(s, body)| (s, substitute(&body, &|n: &str| (n == z).then(|| var(&new)))));
                (new, body)
            } else {
                (z.clone(), given)
            };
            let z = &z;
            // 要素を全部書ける集合は、1 つずつ入れる
            let few = given.as_ref().filter(|(s, _)| is_complex(s)).and_then(|(s, body)| super::statement::few(*exists, z, s, body));
            match given {
                Some((_, body)) if few.is_some() => {
                    let items = few?;
                    let each = items.iter().map(|e| lower(&substitute(&body, &|n: &str| (n == z).then(|| e.clone())))).collect::<Option<Vec<_>>>()?;
                    if *exists { or(each) } else { and(each) }
                }
                Some((s, body)) if is_complex(&s) => {
                    if let Some(f) = exists.then(|| solvable(z, &s, &body)).flatten() {
                        return Some(f);
                    }
                    // ∀z (f(z) ≠ c) は ¬∃z (f(z) = c)。値の無い z のある f は、[`solvable`] が読まない
                    let equal = match &body {
                        Formula::Ne(a, b) if !exists => Some(eq(a.clone(), b.clone())),
                        Formula::Not(g) if !exists && single(g).is_some() => Some((**g).clone()),
                        _ => None,
                    };
                    if let Some(f) = equal.and_then(|g| solvable(z, &s, &g)) {
                        return Some(not(f));
                    }
                    if let Some(f) = substituted(*exists, z, &s, &body) {
                        return Some(f);
                    }
                    let (x, y) = (re_name(z), im_name(z));
                    let at = number(&var(&x), &var(&y));
                    let body = lower(&substitute(&body, &|n: &str| (n == z).then(|| at.clone())))?;
                    let guard = region(&s, &var(&x), &var(&y))?;
                    quantify(*exists, &[x, y], guard, body)
                }
                _ => {
                    // 実数の集合の範囲は、中に複素数の集合があっても、所属の条件に直してから
                    let guard = match range {
                        Some(s) => match real_member(&var(z), s)? {
                            Formula::In(Expr::Var(_), _) | Formula::True => Formula::In(var(z), (**s).clone()),
                            f => f,
                        },
                        None => Formula::True,
                    };
                    quantify(*exists, std::slice::from_ref(z), guard, lower(body)?)
                }
            }
        }
        _ => return None,
    })
}

/// スライダーと同じ名前の ∀・∃ の変数（中身の ∀・∃ も）を、別の名前に。スライダーの値で符号などを決めないように
pub(super) fn hidden(f: &Formula) -> Formula {
    match f {
        Formula::Quant { exists, var, range, body } => {
            let body = hidden(body);
            let (var, body) = if crate::expand::is_slider(var) {
                let new = fresh(var);
                let body = substitute(&body, &|n: &str| (n == var).then(|| self::var(&new)));
                (new, body)
            } else {
                (var.clone(), body)
            };
            Formula::Quant { exists: *exists, var, range: range.clone(), body: Box::new(body) }
        }
        Formula::Not(a) => Formula::Not(Box::new(hidden(a))),
        Formula::And(v) => Formula::And(v.iter().map(hidden).collect()),
        Formula::Or(v) => Formula::Or(v.iter().map(hidden).collect()),
        Formula::Implies(a, b) => Formula::Implies(Box::new(hidden(a)), Box::new(hidden(b))),
        Formula::Iff(a, b) => Formula::Iff(Box::new(hidden(a)), Box::new(hidden(b))),
        f => f.clone(),
    }
}

/// [`fresh`] の付けた印を除いた、書いたままの名前
pub(super) fn plain_name(n: &str) -> String {
    n.split("′r").next().unwrap_or(n).to_string()
}

/// ∃z ∈ ℂ (f(z) = c)（c に z は無い。ほかの文字があってもよい）の、z の無い条件。f の値の全部が分かるとき（[`onto`]）だけ
fn solvable(z: &str, s: &SetE, body: &Formula) -> Option<Formula> {
    let (a, Rel::Eq, b) = single(body)? else { return None };
    if region(s, &var(&re_name(z)), &var(&im_name(z)))? != Formula::True {
        return None;
    }
    let (a, b) = (open(a), open(b));
    // 多項式 Σ c_k z^k = 0 の解があるのは、c_k ≠ 0 の k ≥ 1 があるか、c_0 も 0 のとき
    if let Some(c) = coefficients(&Expr::Bin(BinOp::Sub, Box::new(a.clone()), Box::new(b.clone())), z) {
        let zero = |c: &Expr| {
            let (p, q) = split(c);
            and(vec![relation(p, Rel::Eq, ZERO), relation(q, Rel::Eq, ZERO)])
        };
        return Some(or(c[1..].iter().rev().map(|c| not(zero(c))).chain([zero(&c[0])]).collect()));
    }
    let (f, c) = match (a.uses_var(z), b.uses_var(z)) {
        (true, false) => (a, b),
        (false, true) => (b, a),
        _ => return None,
    };
    let (u, v) = split(&c);
    Some(and(vec![defined(&c)?, onto(&f, z, &u, &v)?]))
}

/// 範囲を中身に書いた量化 ∃z (z ∈ S ∧ …)・∀z (z ∈ S ⇒ …) の、複素数の集合 S と残り
pub(super) fn complex_range(exists: bool, z: &str, body: &Formula) -> Option<(SetE, Formula)> {
    // 組 (z, w) ∈ S の z: S のその座標が複素数なら ℂ を動く（条件は残す）。残りの座標の量化は、間にはさまる
    let mut inner = body;
    while let Formula::Quant { exists: e, var, body, .. } = inner {
        if *e != exists || var == z {
            break;
        }
        inner = body;
    }
    let point = match inner {
        Formula::Implies(a, _) if !exists => conjuncts(a),
        f if exists => conjuncts(f),
        _ => Vec::new(),
    };
    let whole = point.iter().any(|f| match f {
        Formula::In(Expr::Tuple(p), s) => p.iter().position(|e| matches!(e, Expr::Var(n) if n == z)).is_some_and(|k| super::complex_axes(s).is_some_and(|a| a.len() == p.len() && a[k])),
        _ => false,
    });
    if whole {
        return Some((SetE::Numbers('ℂ'), body.clone()));
    }
    let (given, rest) = match body {
        Formula::Implies(a, b) if !exists => (&**a, Some(b)),
        f if exists => (f, None),
        _ => return None,
    };
    let mut items: Vec<Formula> = conjuncts(given).into_iter().cloned().collect();
    let k = items.iter().position(|f| matches!(f, Formula::In(Expr::Var(n), s) if n == z && is_complex(s)))?;
    let Formula::In(_, s) = items.remove(k) else { return None };
    let items = and(items);
    Some((s, match rest {
        None => items,
        Some(b) if items == Formula::True => (**b).clone(),
        Some(b) => Formula::Implies(Box::new(items), b.clone()),
    }))
}

fn has_arg(e: &Expr) -> bool {
    let found = Cell::new(false);
    open(e).rewrite(&|x| {
        found.set(found.get() || matches!(x, Expr::Call(Func::Arg, v) if v.iter().any(uses_i)));
        None
    });
    found.get()
}

/// ∃z ∈ S (方程式 ∧ 残り)・∀z ∈ S (方程式 ∧ 条件 ⇒ 残り) の方程式が z の 1 次式 $c_1z+c_0=0$ なら、z を消した条件:
/// $c_1\ne0$ なら $z=-c_0/c_1$ を入れ、$c_1=c_0=0$ なら方程式の無い同じ文
fn substituted(exists: bool, z: &str, s: &SetE, body: &Formula) -> Option<Formula> {
    let (given, rest) = match body {
        Formula::Implies(a, b) if !exists => (&**a, Some((**b).clone())),
        f if exists => (f, None),
        _ => return None,
    };
    let mut items: Vec<Formula> = conjuncts(given).into_iter().cloned().collect();
    let (k, c) = items.iter().enumerate().find_map(|(k, f)| {
        let (a, Rel::Eq, b) = single(f)? else { return None };
        let c = coefficients(&Expr::Bin(BinOp::Sub, Box::new(open(a)), Box::new(open(b))), z)?;
        (c.len() == 2).then_some((k, c))
    })?;
    items.remove(k);
    // ∀ は、反例のある条件の否定
    items.extend(rest.map(|f| Formula::Not(Box::new(f))));
    let zero = |c: &Expr| {
        let (p, q) = split(c);
        and(vec![relation(p, Rel::Eq, ZERO), relation(q, Rel::Eq, ZERO)])
    };
    let at = bin(BinOp::Div, neg(c[0].clone()), c[1].clone());
    let mut all = vec![not(zero(&c[1]))];
    let mut out = Vec::new();
    if all[0] != Formula::False {
        all.push(member(&at, s)?);
        for f in &items {
            all.push(lower(&substitute(f, &|n: &str| (n == z).then(|| at.clone())))?);
        }
        out.push(and(all));
    }
    let free = and(vec![zero(&c[1]), zero(&c[0])]);
    if free != Formula::False {
        let same = lower(&Formula::Quant { exists: true, var: z.into(), range: Some(Box::new(s.clone())), body: Box::new(and(items)) })?;
        out.push(and(vec![free, same]));
    }
    let found = or(out);
    Some(if exists { found } else { not(found) })
}

/// 名前 `names` を動かす ∃（`guard` かつ `body`）・∀（`guard` ならば `body`）。名前 1 つだけの所属は、量化の範囲にする
fn quantify(exists: bool, names: &[String], guard: Formula, body: Formula) -> Formula {
    match (&guard, &body) {
        (Formula::False, _) => return if exists { Formula::False } else { Formula::True },
        (_, Formula::False) if exists => return Formula::False,
        (_, Formula::True) if !exists => return Formula::True,
        (Formula::True, Formula::True | Formula::False) => return body,
        _ => {}
    }
    let mut items: Vec<Formula> = conjuncts(&guard).into_iter().cloned().collect();
    let ranges: Vec<Option<Box<SetE>>> = names
        .iter()
        .map(|n| {
            let k = items.iter().position(|f| matches!(f, Formula::In(Expr::Var(v), _) if v == n))?;
            let Formula::In(_, s) = items.remove(k) else { return None };
            Some(Box::new(s))
        })
        .collect();
    let guard = and(items);
    let inner = match (guard, exists) {
        (Formula::True, _) => body,
        (g, true) => and(vec![g, body]),
        (g, false) => Formula::Implies(Box::new(g), Box::new(body)),
    };
    names.iter().zip(ranges).rev().fold(inner, |body, (n, range)| Formula::Quant { exists, var: n.clone(), range, body: Box::new(body) })
}

/// 実数の式どうしの比べ（数だけなら、ここで決める）
fn relation(a: Expr, rel: Rel, b: Expr) -> Formula {
    if a == b {
        return if matches!(rel, Rel::Eq | Rel::Le | Rel::Ge) { Formula::True } else { Formula::False };
    }
    // スライダーの無い数どうし
    let fixed = |e: &Expr| {
        let mut names = Vec::new();
        e.collect_vars(&mut names);
        names.is_empty()
    };
    if let Some(k) = (fixed(&a) && fixed(&b)).then(|| sign(&sub(a.clone(), b.clone()))).flatten() {
        let holds = match rel {
            Rel::Eq => k == 0,
            Rel::Lt => k < 0,
            Rel::Le => k <= 0,
            Rel::Gt => k > 0,
            Rel::Ge => k >= 0,
        };
        return if holds { Formula::True } else { Formula::False };
    }
    chain(a, rel, b)
}

/// 複素数の値がある条件
fn defined(e: &Expr) -> Option<Formula> {
    match e {
        Expr::Num(v) if v.is_finite() => Some(Formula::True),
        Expr::Var(_) | Expr::Const(_) => Some(Formula::True),
        _ => {
            let mut out = Vec::new();
            for f in conjuncts(&crate::logic::complex_domain(&open(e))?) {
                out.push(match f {
                    Formula::Ne(a, b) => {
                        let ((p, q), (r, s)) = (split(a), split(b));
                        not(and(vec![relation(p, Rel::Eq, r), relation(q, Rel::Eq, s)]))
                    }
                    Formula::True | Formula::False => f.clone(),
                    f if !mentions_i(f) => f.clone(),
                    _ => return None,
                });
            }
            Some(and(out))
        }
    }
}

pub(super) fn mentions_i(f: &Formula) -> bool {
    let found = Cell::new(false);
    f.rewrite_exprs(&|e| {
        found.set(found.get() || uses_i(e));
        None
    });
    found.get()
}

/// p ∈ S（p は数か、実数の組）
fn member(p: &Expr, s: &SetE) -> Option<Formula> {
    if super::is_mark(p) {
        return Some(Formula::True);
    }
    let s = real_open(s);
    if let Expr::Tuple(items) = p {
        if let SetE::Product(sides) = &s {
            if sides.len() == items.len() {
                return Some(and(items.iter().zip(sides).map(|(e, s)| member(e, s)).collect::<Option<_>>()?));
            }
        }
        // 複素数の座標のある集合・点を並べた集合は、座標ごとの条件に開く
        if items.len() != 2 || super::complex_axes(&s).is_some() || matches!(s, SetE::Finite(_) | SetE::Empty) {
            return lower(&super::opened(items, &s, 0)?);
        }
        let [a, b] = items.as_slice() else { return None };
        let ((a, p), (b, q)) = (split(a), split(b));
        let inside = if is_complex(&s) { region(&s, &a, &b)? } else { Formula::In(Expr::Tuple(vec![a, b]), s.clone()) };
        return Some(and(vec![relation(p, Rel::Eq, ZERO), relation(q, Rel::Eq, ZERO), inside]));
    }
    let (u, v) = split(p);
    Some(and(vec![defined(p)?, region(&s, &u, &v)?]))
}

/// 直積につけた名前を開く
fn real_open(s: &SetE) -> SetE {
    match s {
        SetE::Named(n) => match crate::expand::set_def_written(n) {
            Some(d @ (SetE::Product(_) | SetE::Named(_))) => real_open(&d),
            _ => s.clone(),
        },
        _ => s.clone(),
    }
}

/// 実数の式 u ∈ S（S は数直線の集合）
fn real_member(u: &Expr, s: &SetE) -> Option<Formula> {
    Some(match s {
        SetE::Numbers('ℝ') => Formula::True,
        SetE::Interval { lo, hi, .. } if lo.infinity_sign().is_some() && hi.infinity_sign().is_some() => Formula::True,
        SetE::Empty => Formula::False,
        s if super::mentions(&Formula::Set(s.clone())) => return None,
        s => Formula::In(u.clone(), s.clone()),
    })
}

// ------------------------------------------------------------ 集合

/// u + iv ∈ S の条件（S は複素数の集合か、数直線の集合）。u・v は、値のある実数の式
pub(super) fn region(s: &SetE, u: &Expr, v: &Expr) -> Option<Formula> {
    let depth = NESTED.with(|c| c.replace(c.get() + 1));
    let out = if depth > DEPTH { None } else { region_in(s, u, v) };
    NESTED.with(|c| c.set(depth));
    out
}

fn region_in(s: &SetE, u: &Expr, v: &Expr) -> Option<Formula> {
    let go = |t: &SetE| region(t, u, v);
    let on_axis = || relation(v.clone(), Rel::Eq, ZERO);
    if !is_complex(s) {
        if !matches!(crate::logic::arity(s, &crate::expand::set_def), Ok(0 | 1)) {
            return None;
        }
        // 和・差などは、項の中に複素数の集合が無い
        return Some(and(vec![on_axis(), real_member(u, s)?]));
    }
    Some(match s {
        SetE::Numbers(_) => Formula::True,
        SetE::Named(n) => go(&crate::expand::set_def_written(n)?)?,
        SetE::Finite(items) => or(items
            .iter()
            .map(|e| {
                let (re, im) = split(e);
                and(vec![relation(u.clone(), Rel::Eq, re), relation(v.clone(), Rel::Eq, im)])
            })
            .collect()),
        SetE::Union(a, b) => or(vec![go(a)?, go(b)?]),
        SetE::Inter(a, b) => and(vec![go(a)?, go(b)?]),
        SetE::Diff(a, b) => and(vec![go(a)?, not(go(b)?)]),
        SetE::SymDiff(a, b) => {
            let (a, b) = (go(a)?, go(b)?);
            or(vec![and(vec![a.clone(), not(b.clone())]), and(vec![not(a), b])])
        }
        SetE::Complement(a) => not(go(a)?),
        SetE::Image(f, a) => {
            let z = var("z");
            go(&SetE::Builder { point: Expr::Apply { name: f.clone(), primes: 0, args: vec![z.clone()] }, cond: Box::new(Formula::In(z, (**a).clone())) })?
        }
        SetE::Preimage(f, b) => member(&Expr::Apply { name: f.clone(), primes: 0, args: vec![number(u, v)] }, b)?,
        SetE::Builder { point, cond } => builder(point, cond, u, v)?,
        _ => return None,
    })
}

/// 印だけの条件（いつも真）を除いた、条件の並び
fn given(cond: &Formula) -> Vec<Formula> {
    let mark = |f: &&Formula| matches!(f, Formula::In(Expr::Op { op, .. }, _) if op == ROOT || op == IMAGE || op == PLANE) || **f == Formula::True;
    conjuncts(cond).into_iter().filter(|f| !mark(f)).cloned().collect()
}

fn builder(point: &Expr, cond: &Formula, u: &Expr, v: &Expr) -> Option<Formula> {
    let mut items = given(cond);
    // 番号つきの和 {(x, y) ∣ ⋃ …} など、点の成分が名前だけの集合
    if let Expr::Tuple(at) = point {
        let [Expr::Var(a), Expr::Var(b)] = at.as_slice() else { return None };
        if let [Formula::Big { or, vars: Expr::Var(n), cond: range, body }] = items.as_slice() {
            // 番号の名前は、外の名前と重ならないものに
            let k = fresh(n);
            let to = |w: &str| (w == n).then(|| var(&k));
            let (range, body) = (substitute(range, &to), substitute(body, &to));
            // 番号の無い条件に直すときは、名前 x・y の点で考えて、後で u・v を入れる
            let at = |w: &str| if w == a { Some(var("x")) } else { (w == b).then(|| var("y")) };
            let body = lower(&substitute(&body, &at))?;
            let (range, whole) = (lower(&range)?, |f: &Formula| substitute(f, &|w: &str| if w == "x" { Some(u.clone()) } else { (w == "y").then(|| v.clone()) }));
            return Some(whole(&joined(*or, &k, &range, body)));
        }
        let all = items.iter().map(|f| lower(&substitute(f, &|w: &str| if w == a { Some(u.clone()) } else { (w == b).then(|| v.clone()) })));
        return Some(and(all.collect::<Option<_>>()?));
    }
    let point = open(point);
    // 要素が z だけ: 条件の z に入れる
    if let Expr::Var(z) = &point {
        let at = number(u, v);
        // {z ∣ z = a + bi, a ∈ ℝ, …}: 要素を右辺にした式の集合
        let others = crate::bound::names(&point, cond, &crate::expand::is_slider);
        if others.iter().any(|n| n != z) {
            let k = items.iter().position(|f| matches!(f, Formula::Chain(c) if c.rels == [Rel::Eq] && c.exprs[0] == point && !c.exprs[1].uses_var(z)))?;
            let Formula::Chain(c) = items.remove(k) else { return None };
            return builder(&c.exprs[1], &Formula::And(items.into_iter().map(|f| substitute(&f, &|n: &str| (n == z).then(|| c.exprs[1].clone()))).collect()), u, v);
        }
        return Some(and(items.iter().map(|f| lower(&substitute(f, &|n: &str| (n == z).then(|| at.clone())))).collect::<Option<_>>()?));
    }
    image(&point, cond, items, u, v)
}

/// 番号 k（整数）の ⋃（`or`）・⋂。端の動きから番号の無い条件に直せなければ、∃k・∀k のまま
fn joined(or: bool, k: &str, range: &Formula, body: Formula) -> Formula {
    let point = Expr::Tuple(vec![var("x"), var("y")]);
    let big = Formula::Big { or, vars: var(k), cond: Box::new(range.clone()), body: Box::new(body.clone()) };
    if is_closed(&body) {
        if let Some(SetE::Builder { cond, .. }) = crate::views::limits::opened(&point, &big, &sliders()) {
            return and(conjuncts(&cond).into_iter().cloned().collect());
        }
    }
    let whole = Formula::In(var(k), SetE::Numbers('ℤ'));
    quantify(or, &[k.to_string()], and(vec![whole, range.clone()]), body)
}

pub(super) fn fresh(n: &str) -> String {
    let k = FRESH.with(|c| c.replace(c.get() + 1));
    format!("{n}′r{k}")
}

/// 式の集合の、要素の式と条件（文字は実数。複素数の文字は実部と虚部に）
struct Image {
    /// 要素の式
    value: Expr,
    /// 実数の文字
    names: Vec<String>,
    /// 実数の条件
    items: Vec<Formula>,
}

/// 式の集合 {f(t) ∣ 条件} に u + iv が入る条件
fn image(point: &Expr, cond: &Formula, items: Vec<Formula>, u: &Expr, v: &Expr) -> Option<Formula> {
    let mut bound = crate::bound::names(point, cond, &crate::expand::is_slider);
    // 範囲を書いていない文字（{a + bi ∣ a² + b² ≤ 1}）も、要素と条件のどちらにもあって、決めていない名前なら、実数を動く
    let (mut shown, mut used) = (Vec::new(), Vec::new());
    point.collect_vars(&mut shown);
    cond.collect_vars(&mut used);
    bound.extend(shown.into_iter().filter(|n| used.contains(n) && !n.starts_with(' ') && !crate::expand::is_slider(n) && !crate::expand::is_defined(n)));
    let mut seen = Vec::new();
    bound.retain(|n| !seen.contains(n) && { seen.push(n.clone()); true });
    // 外の名前と重ならないように付け替える
    let renamed: Vec<(String, String)> = bound.iter().map(|n| (n.clone(), fresh(n))).collect();
    let to = |w: &str| renamed.iter().find(|(n, _)| n == w).map(|(_, m)| var(m));
    let point = point.substitute(&to);
    let items: Vec<Formula> = items.iter().map(|f| substitute(f, &to)).collect();
    // 複素数の文字 z ∈ S
    let mut complex: Vec<(String, SetE)> = Vec::new();
    let mut rest = Vec::new();
    for f in items {
        match f {
            Formula::In(Expr::Var(z), s) if is_complex(&s) && !complex.iter().any(|(w, _)| *w == z) => complex.push((z, s)),
            f => rest.push(f),
        }
    }
    if let ([(z, s)], 1) = (complex.as_slice(), renamed.len()) {
        if let Some(f) = one_input(&point, z, s, &rest, u, v) {
            return Some(f);
        }
    }
    let put = |w: &str| complex.iter().any(|(z, _)| z == w).then(|| number(&var(&re_name(w)), &var(&im_name(w))));
    let mut names = Vec::new();
    let mut items = Vec::new();
    for (_, n) in &renamed {
        match complex.iter().find(|(z, _)| z == n) {
            Some((z, s)) => {
                let (x, y) = (re_name(z), im_name(z));
                items.push(region(s, &var(&x), &var(&y))?);
                names.extend([x, y]);
            }
            None => names.push(n.clone()),
        }
    }
    for f in &rest {
        items.push(lower(&substitute(f, &put))?);
    }
    let items: Vec<Formula> = match and(items) {
        Formula::And(v) => v,
        Formula::True => Vec::new(),
        Formula::False => return Some(Formula::False),
        f => vec![f],
    };
    let value = point.substitute(&put);
    let there = defined(&value)?;
    let mut im = Image { value, names, items };
    if there != Formula::True {
        im.items.push(there);
    }
    if let Some(f) = linear(&im, u, v).or_else(|| polar(&im, u, v)) {
        return Some(f);
    }
    // 解けない: ∃ のまま
    let (p, q) = split(&im.value);
    let mut all = im.items;
    all.push(relation(p, Rel::Eq, u.clone()));
    all.push(relation(q, Rel::Eq, v.clone()));
    Some(exists(&im.names, all))
}

/// 文字が限り無く動く、広がりのある式の集合 {f(t) ∣ 条件} を、平面の条件の集合に。文字が有界・曲線や点の集合・解けない f は None
pub(super) fn endless_image(point: &Expr, cond: &Formula) -> Option<SetE> {
    if matches!(point, Expr::Tuple(_) | Expr::Var(_)) || conjuncts(cond).iter().any(|f| matches!(f, Formula::Quant { .. } | Formula::Big { .. })) {
        return None;
    }
    let s = SetE::Builder { point: point.clone(), cond: Box::new(cond.clone()) };
    if !is_complex(&s) || !endless(point, cond) {
        return None;
    }
    let (x, y) = (var(&re_name("z")), var(&im_name("z")));
    let f = region(&s, &x, &y).filter(|f| is_closed(f) && wide(f))?;
    Some(super::on_condition(x, y, f))
}

/// 広がりのある（曲線・点・格子でない）平面の集合の条件か: 「かつ」の中に、等式・数の集合への所属が無い
fn wide(f: &Formula) -> bool {
    match f {
        Formula::And(v) => v.iter().all(wide),
        Formula::Or(v) => v.iter().any(wide),
        Formula::Chain(c) => !c.rels.contains(&Rel::Eq),
        Formula::In(_, s) => matches!(s, SetE::Interval { .. } | SetE::Numbers('ℝ')),
        // 広がりのある集合の外（扇の外など）は、広がりがあるとは限らないので、比べ 1 つか、曲線・点の外だけ
        Formula::Not(g) => !wide(g) || matches!(**g, Formula::Chain(_)) || matches!(&**g, Formula::And(v) if v.iter().all(|h| matches!(h, Formula::Chain(_)))),
        Formula::Ne(..) | Formula::True => true,
        _ => false,
    }
}

/// 条件を満たしたまま、文字のどれかが限り無く大きくなれるか（遠くの点を入れて調べる。分からなければ偽）
fn endless(point: &Expr, cond: &Formula) -> bool {
    const FAR: f64 = 1e6;
    let mut names = Vec::new();
    let mut items = Vec::new();
    let bound = crate::bound::names(point, cond, &crate::expand::is_slider);
    let put = |w: &str| given(cond).iter().any(|f| matches!(f, Formula::In(Expr::Var(z), s) if z == w && is_complex(s))).then(|| number(&var(&re_name(w)), &var(&im_name(w))));
    for n in &bound {
        if put(n).is_some() { names.extend([re_name(n), im_name(n)]) } else { names.push(n.clone()) }
    }
    for f in given(cond) {
        let Some(f) = lower(&substitute(&f, &put)) else { return false };
        items.push(f);
    }
    let all = and(items);
    if names.is_empty() || names.len() > 3 {
        return false;
    }
    let near = [1.0, -1.0, 0.0, 0.5];
    (0..names.len()).any(|k| {
        [FAR, -FAR].iter().any(|far| {
            (0..near.len().pow(names.len() as u32 - 1)).any(|mut code| {
                let at: Vec<Expr> = (0..names.len())
                    .map(|j| {
                        if j == k {
                            return num(*far);
                        }
                        let v = near[code % near.len()];
                        code /= near.len();
                        num(v)
                    })
                    .collect();
                let f = substitute(&all, &|w: &str| names.iter().position(|n| n == w).map(|j| at[j].clone()));
                super::statement::exactly(&f, &sliders()) == Some(true)
            })
        })
    })
}

/// ∃names (items)。条件に出てこない名前は落とす
fn exists(names: &[String], items: Vec<Formula>) -> Formula {
    let mut used = Vec::new();
    items.iter().for_each(|f| f.collect_vars(&mut used));
    let names: Vec<String> = names.iter().filter(|n| used.contains(n)).cloned().collect();
    // その名前だけの、数の集合への所属は、範囲になる
    plain(quantify(true, &names, and(items), Formula::True))
}

/// ∃x ∈ ℤ ⊤ のように、いつも真の量化を ⊤ に
fn plain(f: Formula) -> Formula {
    match f {
        Formula::Quant { exists: true, var, range, body } => match (range, plain(*body)) {
            (None, Formula::True) => Formula::True,
            (Some(s), Formula::True) if matches!(*s, SetE::Numbers(_)) => Formula::True,
            (range, body) => Formula::Quant { exists: true, var, range, body: Box::new(body) },
        },
        f => f,
    }
}

// ------------------------------------------------------------ 1 次式

/// 実数の文字 `names` の 1 次式の（係数の並び, 定数項）。1 次でなければ None
fn affine(e: &Expr, names: &[String]) -> Option<(Vec<Expr>, Expr)> {
    let free = |e: &Expr| !names.iter().any(|n| e.uses_var(n));
    if free(e) {
        return Some((vec![ZERO; names.len()], fold(e.clone())));
    }
    let go = |e: &Expr| affine(e, names);
    let each = |(a, c): (Vec<Expr>, Expr), f: &dyn Fn(Expr) -> Expr| (a.into_iter().map(f).collect::<Vec<_>>(), f(c));
    Some(match e {
        Expr::Var(n) => (names.iter().map(|m| if m == n { Expr::Num(1.0) } else { ZERO }).collect(), ZERO),
        Expr::Neg(a) => each(go(a)?, &neg),
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            let ((a, c), (b, d)) = (go(a)?, go(b)?);
            let f = |x: Expr, y: Expr| if *op == BinOp::Add { add(x, y) } else { sub(x, y) };
            (a.into_iter().zip(b).map(|(x, y)| f(x, y)).collect(), f(c, d))
        }
        Expr::Bin(BinOp::Mul, a, b) if free(a) => each(go(b)?, &|x| mul((**a).clone(), x)),
        Expr::Bin(BinOp::Mul, a, b) if free(b) => each(go(a)?, &|x| mul((**b).clone(), x)),
        Expr::Bin(BinOp::Div, a, b) if free(b) => each(go(a)?, &|x| div(x, (**b).clone())),
        _ => return None,
    })
}

/// f が実数の文字の 1 次式のとき
fn linear(im: &Image, u: &Expr, v: &Expr) -> Option<Formula> {
    let (p, q) = split(&im.value);
    let ((a, c), (b, d)) = (affine(&p, &im.names)?, affine(&q, &im.names)?);
    if ![&a, &b].iter().all(|v| v.iter().all(is_number)) || !is_number(&c) || !is_number(&d) {
        return None;
    }
    let (x, y) = (sub(u.clone(), c), sub(v.clone(), d));
    let n = im.names.len();
    let mut line = None;
    for i in 0..n {
        for j in i + 1..n {
            let det = sub(mul(a[i].clone(), b[j].clone()), mul(a[j].clone(), b[i].clone()));
            if sign(&det)? == 0 {
                continue;
            }
            // ほかの文字は右辺へ
            let left = |k: &[Expr], x: &Expr| (0..n).filter(|m| *m != i && *m != j).fold(x.clone(), |x, m| sub(x, mul(k[m].clone(), var(&im.names[m]))));
            let (x, y) = (left(&a, &x), left(&b, &y));
            let s = div(sub(mul(b[j].clone(), x.clone()), mul(a[j].clone(), y.clone())), det.clone());
            let t = div(sub(mul(a[i].clone(), y), mul(b[i].clone(), x)), det);
            return solved(im, &[(i, s), (j, t)], Vec::new());
        }
        if line.is_none() && (sign(&a[i])? != 0 || sign(&b[i])? != 0) {
            line = Some(i);
        }
    }
    let Some(i) = line else { return solved(im, &[], vec![relation(x, Rel::Eq, ZERO), relation(y, Rel::Eq, ZERO)]) };
    // 1 本の直線の上: 1 つの文字について解き、残りの式は直線の式
    let other = |k: &[Expr], x: &Expr| (0..n).filter(|m| *m != i).fold(x.clone(), |x, m| sub(x, mul(k[m].clone(), var(&im.names[m]))));
    let s = if sign(&a[i])? != 0 { div(other(&a, &x), a[i].clone()) } else { div(other(&b, &y), b[i].clone()) };
    let on = relation(mul(b[i].clone(), x), Rel::Eq, mul(a[i].clone(), y));
    solved(im, &[(i, s)], vec![on])
}

/// 解いた文字を条件に入れ、残りの文字は ∃ に
fn solved(im: &Image, known: &[(usize, Expr)], mut extra: Vec<Formula>) -> Option<Formula> {
    let to = |w: &str| known.iter().find(|(k, _)| im.names[*k] == w).map(|(_, e)| e.clone());
    extra.extend(im.items.iter().map(|f| substitute(f, &to)));
    let rest: Vec<String> = im.names.iter().enumerate().filter(|(k, _)| !known.iter().any(|(i, _)| i == k)).map(|(_, n)| n.clone()).collect();
    Some(exists(&rest, extra))
}

// ------------------------------------------------------------ 極形式

/// $f=C\cdot g\cdot e^{A+iB}$（C は数、g は実数の因子、A・B は 1 次式になるもの）
struct Factors {
    constant: Expr,
    radial: Option<Expr>,
    power: Expr,
}

impl Factors {
    fn constant(e: Expr) -> Factors {
        Factors { constant: e, radial: None, power: ZERO }
    }

    fn times(self, o: Factors) -> Option<Factors> {
        let radial = match (self.radial, o.radial) {
            (Some(a), Some(b)) => Some(bin(BinOp::Mul, a, b)),
            (a, b) => a.or(b),
        };
        Some(Factors { constant: bin(BinOp::Mul, self.constant, o.constant), radial, power: bin(BinOp::Add, self.power, o.power) })
    }
}

/// 積の因子の並び
fn product(e: &Expr, out: &mut Vec<Expr>) {
    match e {
        Expr::Bin(BinOp::Mul, a, b) => {
            product(a, out);
            product(b, out);
        }
        Expr::Neg(a) => {
            out.push(Expr::Neg(Box::new(Expr::Num(1.0))));
            product(a, out);
        }
        e => out.push(e.clone()),
    }
}

/// $g\cos\varphi\pm i\,g\sin\varphi$ の（g の因子, ±φ）
fn turned(a: &Expr, b: &Expr, minus: bool) -> Option<(Vec<Expr>, Expr)> {
    let list = |e: &Expr| {
        let mut v = Vec::new();
        product(e, &mut v);
        v
    };
    let take = |mut v: Vec<Expr>, f: &dyn Fn(&Expr) -> bool| v.iter().position(f).map(|k| (v.remove(k), v));
    let cos = |e: &Expr| matches!(e, Expr::Call(Func::Cos, _));
    let sin = |e: &Expr| matches!(e, Expr::Call(Func::Sin, _));
    let (Expr::Call(_, x), g) = take(list(a), &cos)? else { return None };
    let (Expr::Call(_, y), h) = take(list(b), &sin)? else { return None };
    let (_, mut h) = take(h, &|e| matches!(e, Expr::Const(Constant::I)))?;
    let mut minus = minus;
    // 符号
    while let Some(k) = h.iter().position(|e| matches!(e, Expr::Neg(a) if is(a, 1.0))) {
        h.remove(k);
        minus = !minus;
    }
    for e in &g {
        let k = h.iter().position(|f| f == e)?;
        h.remove(k);
    }
    (h.is_empty() && x == y).then(|| (g, if minus { neg(x[0].clone()) } else { x[0].clone() }))
}

fn factors(e: &Expr, names: &[String]) -> Option<Factors> {
    let free = |e: &Expr| !names.iter().any(|n| e.uses_var(n));
    let go = |e: &Expr| factors(e, names);
    let one = || Expr::Num(1.0);
    if free(e) {
        return Some(Factors::constant(e.clone()));
    }
    match e {
        Expr::Neg(a) => go(a).map(|f| Factors { constant: neg(f.constant), ..f }),
        Expr::Bin(BinOp::Mul, a, b) => go(a)?.times(go(b)?),
        Expr::Bin(BinOp::Div, a, b) => {
            let b = go(b)?;
            if b.radial.is_some() {
                return None;
            }
            go(a)?.times(Factors { constant: bin(BinOp::Div, one(), b.constant), radial: None, power: neg(b.power) })
        }
        Expr::Bin(BinOp::Pow, a, b) if matches!(**a, Expr::Const(Constant::E)) => Some(Factors { constant: one(), radial: None, power: (**b).clone() }),
        Expr::Call(Func::Exp, v) if v.len() == 1 => Some(Factors { constant: one(), radial: None, power: v[0].clone() }),
        // aʷ = e^{w ln a}（a は正の数）
        Expr::Bin(BinOp::Pow, a, b) if free(a) && is_number(a) && sign(a) == Some(1) => Some(Factors { constant: one(), radial: None, power: bin(BinOp::Mul, call(Func::Ln, (**a).clone()), (**b).clone()) }),
        // (e^{iθ})ⁿ
        Expr::Bin(BinOp::Pow, a, b) if matches!(**b, Expr::Num(n) if n.fract() == 0.0 && n.abs() < 1e6) && uses_i(a) => {
            let f = go(a)?;
            (f.radial.is_none() && is(&f.constant, 1.0)).then(|| Factors { power: bin(BinOp::Mul, (**b).clone(), f.power.clone()), ..f })
        }
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            let minus = *op == BinOp::Sub;
            let found = turned(a, b, minus).or_else(|| if minus { None } else { turned(b, a, false) });
            match found {
                Some((g, phi)) => {
                    let power = bin(BinOp::Mul, Expr::Const(Constant::I), phi);
                    g.into_iter().try_fold(Factors { constant: one(), radial: None, power }, |f, e| f.times(go(&e)?))
                }
                None if !uses_i(e) && crate::set_image::complex::always_real(e, &real_name) => Some(Factors { constant: one(), radial: Some(e.clone()), power: ZERO }),
                None => None,
            }
        }
        e if !uses_i(e) && crate::set_image::complex::always_real(e, &real_name) => Some(Factors { constant: one(), radial: Some(e.clone()), power: ZERO }),
        _ => None,
    }
}

/// 定数項と、文字の入った項
fn off_center(e: &Expr, names: &[String]) -> (Expr, Expr) {
    let free = |e: &Expr| !names.iter().any(|n| e.uses_var(n));
    match e {
        e if free(e) => (e.clone(), ZERO),
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            let ((c, p), (d, q)) = (off_center(a, names), off_center(b, names));
            if is(&c, 0.0) && is(&d, 0.0) { (ZERO, e.clone()) } else { (bin(*op, c, d), bin(*op, p, q)) }
        }
        e => (ZERO, e.clone()),
    }
}

/// 1 つの文字だけの条件 `r rel 数`・`r ≠ 数`・`r ∈ S`
enum Limit {
    Order(Rel, Expr),
    Not(Expr),
    In(SetE),
}

fn flip(r: Rel) -> Rel {
    match r {
        Rel::Lt => Rel::Gt,
        Rel::Le => Rel::Ge,
        Rel::Gt => Rel::Lt,
        Rel::Ge => Rel::Le,
        Rel::Eq => Rel::Eq,
    }
}

/// 条件を、文字 `n` だけの条件の並びに（`r` を左に）。ほかの形なら None
fn limits(f: &Formula, n: &str) -> Option<Vec<Limit>> {
    let me = |e: &Expr| matches!(e, Expr::Var(v) if v == n);
    Some(match f {
        Formula::Chain(c) => {
            let mut out = Vec::new();
            for (k, rel) in c.rels.iter().enumerate() {
                let (a, b) = (&c.exprs[k], &c.exprs[k + 1]);
                out.push(if me(a) && is_number(b) {
                    Limit::Order(*rel, b.clone())
                } else if me(b) && is_number(a) {
                    Limit::Order(flip(*rel), a.clone())
                } else {
                    return None;
                });
            }
            out
        }
        Formula::Ne(a, b) if me(a) && is_number(b) => vec![Limit::Not(b.clone())],
        Formula::Ne(a, b) if me(b) && is_number(a) => vec![Limit::Not(a.clone())],
        Formula::Not(g) => match &**g {
            Formula::Chain(c) if c.rels == [Rel::Eq] => limits(&Formula::Ne(c.exprs[0].clone(), c.exprs[1].clone()), n)?,
            _ => return None,
        },
        Formula::In(p, s) if me(p) => match s {
            SetE::Interval { lo, hi, lo_open, hi_open } => {
                let mut out = Vec::new();
                if lo.infinity_sign().is_none() {
                    out.push(Limit::Order(if *lo_open { Rel::Gt } else { Rel::Ge }, lo.clone()));
                }
                if hi.infinity_sign().is_none() {
                    out.push(Limit::Order(if *hi_open { Rel::Lt } else { Rel::Le }, hi.clone()));
                }
                out
            }
            SetE::Numbers('ℝ') => Vec::new(),
            s => vec![Limit::In(s.clone())],
        },
        _ => return None,
    })
}

/// 1 次式 a·n + b（n は 1 つの文字）の (n, a, b)
fn one_name(e: &Expr, names: &[String]) -> Option<(String, Expr, Expr)> {
    let (a, b) = affine(e, names)?;
    let mut used = (0..names.len()).filter(|k| !is(&a[*k], 0.0));
    let (k, None) = (used.next()?, used.next()) else { return None };
    (is_number(&a[k]) && is_number(&b) && sign(&a[k])? != 0).then(|| (names[k].clone(), a[k].clone(), b))
}

/// f が極形式 $c+C\,\rho\,e^{i\varphi}$ のとき。大きさ ρ と偏角 φ は、別々の文字で決まるものだけ
fn polar(im: &Image, u: &Expr, v: &Expr) -> Option<Formula> {
    let (center, body) = off_center(&im.value, &im.names);
    let f = factors(&body, &im.names)?;
    let (grow, turn) = split(&f.power);
    let angle = one_name(&turn, &im.names);
    if angle.is_none() && !is_number(&turn) {
        return None;
    }
    let used = |e: &Expr| im.names.iter().any(|n| e.uses_var(n));
    // ρ = r²・r⁴ …（r は 1 つの文字）
    let (radial, squared) = match f.radial {
        Some(Expr::Bin(BinOp::Pow, a, b)) if matches!(*a, Expr::Var(_)) && matches!(*b, Expr::Num(n) if n > 0.0 && n % 2.0 == 0.0) => (Some(*a), true),
        g => (g, false),
    };
    // ρ の文字と、ρ = a r + b（`exp` なら e^{a r + b}）
    let (radius, exp, extra) = match (&radial, used(&grow)) {
        (Some(g), false) => (Some(one_name(g, &im.names)?), false, grow),
        (None, true) => (Some(one_name(&grow, &im.names)?), true, ZERO),
        (None, false) => (None, false, grow),
        _ => return None,
    };
    if let (Some(a), Some(b)) = (&radius, &angle) {
        if a.0 == b.0 {
            return None;
        }
    }
    // 条件を、文字ごとに分ける
    let mut items = im.items.clone();
    if let (Some((n, ..)), true) = (&radius, squared) {
        // r の範囲が全部のときだけ、r² を 0 以上の新しい文字とみなす
        if items.iter().any(|f| f_uses(f, n)) {
            return None;
        }
        items.push(chain(var(n), Rel::Ge, ZERO));
    }
    let (mut on_radius, mut on_angle, mut common) = (Vec::new(), Vec::new(), Vec::new());
    for f in &items {
        let mut names = Vec::new();
        f.collect_vars(&mut names);
        names.retain(|n| im.names.contains(n));
        names.dedup();
        let is = |r: &Option<(String, Expr, Expr)>| r.as_ref().is_some_and(|r| names.iter().all(|n| *n == r.0));
        if names.is_empty() {
            common.push(f.clone());
        } else if is(&radius) {
            on_radius.push(f.clone());
        } else if is(&angle) {
            on_angle.push(f.clone());
        } else {
            return None;
        }
    }
    let known = [&radius, &angle].iter().filter(|r| r.is_some()).count();
    if known != im.names.len() {
        return None;
    }
    // w' = (w − c)/(C e^{extra + i·turn の定数})
    let mut scale = f.constant.clone();
    if !is(&extra, 0.0) {
        scale = bin(BinOp::Mul, scale, call(Func::Exp, extra));
    }
    if angle.is_none() && !is(&turn, 0.0) {
        scale = bin(BinOp::Mul, scale, call(Func::Exp, bin(BinOp::Mul, Expr::Const(Constant::I), turn.clone())));
    }
    let (sr, si) = split(&scale);
    let size = add(mul(sr.clone(), sr.clone()), mul(si.clone(), si.clone()));
    if !is_number(&sr) || !is_number(&si) || sign(&size)? == 0 {
        return None;
    }
    let (cr, ci) = split(&center);
    let (p, q) = (sub(u.clone(), cr), sub(v.clone(), ci));
    let (x, y) = if is(&si, 0.0) {
        (div(p, sr.clone()), div(q, sr))
    } else {
        (div(add(mul(sr.clone(), p.clone()), mul(si.clone(), q.clone())), size.clone()), div(sub(mul(sr, q), mul(si, p)), size))
    };
    let zero = and(vec![relation(x.clone(), Rel::Eq, ZERO), relation(y.clone(), Rel::Eq, ZERO)]);
    // 条件は点 (p, q) で作り、後で x・y を入れる（原点でも同じ条件が正しければ、1 つにまとめる）
    let point = (x, y);
    let (x, y) = (var(" p"), var(" q"));
    let put = |f: &Formula, (a, b): &(Expr, Expr)| substitute(f, &|w: &str| if w == " p" { Some(a.clone()) } else { (w == " q").then(|| b.clone()) });
    let square_size = add(square(&x), square(&y));

    // 偏角: 値の範囲の端（None は全部の向き）
    let arc = match &angle {
        None => Arc::Ray,
        Some((n, m, b)) => {
            let mut list = Vec::new();
            for f in &on_angle {
                list.extend(limits(f, n)?);
            }
            Arc::of(list, m, b)?
        }
    };
    if matches!(arc, Arc::Empty) {
        return Some(Formula::False);
    }
    let toward = |back: bool, origin: bool| arc.contains(&x, &y, back, origin);

    // 大きさ
    let mut out = Vec::new();
    match &radius {
        None => out.push(put(&and(vec![relation(square_size, Rel::Eq, Expr::Num(1.0)), toward(false, false)?]), &point)),
        Some((n, a, b)) => {
            // ρ から r へ
            let back = |rho: Expr| div(sub(if exp { call(Func::Ln, rho) } else { rho }, b.clone()), a.clone());
            let forward = |r: Expr| {
                let g = add(mul(a.clone(), r), b.clone());
                if exp { fold(call(Func::Exp, g)) } else { g }
            };
            let up = sign(a)? > 0;
            let length = call(Func::Sqrt, square_size.clone());
            let at = |minus: bool| -> Option<Formula> {
                let mut all = Vec::new();
                for f in &on_radius {
                    let Some(list) = limits(f, n) else {
                        let r = back(if minus { neg(length.clone()) } else { length.clone() });
                        all.push(substitute(f, &|w: &str| (w == n).then(|| r.clone())));
                        continue;
                    };
                    for l in list {
                        // ρ > 0 の |w'| = ±ρ と、数 t の比べを、2 乗どうしで
                        let (rel, t) = match l {
                            Limit::In(s) => {
                                all.push(Formula::In(back(if minus { neg(length.clone()) } else { length.clone() }), s));
                                continue;
                            }
                            Limit::Not(t) => (None, forward(t)),
                            Limit::Order(rel, t) => (Some(if up { rel } else { flip(rel) }), forward(t)),
                        };
                        let (rel, t) = if minus { (rel.map(flip), neg(t)) } else { (rel, t) };
                        let positive = sign(&t)? > 0;
                        let near = || relation(square_size.clone(), Rel::Eq, square(&t));
                        all.push(match (rel, positive) {
                            (Some(Rel::Gt | Rel::Ge) | None, false) => Formula::True,
                            (_, false) => Formula::False,
                            (None, true) => not(near()),
                            (Some(rel), true) => relation(square_size.clone(), rel, square(&t)),
                        });
                    }
                }
                Some(and(all))
            };
            // ρ = 0
            let origin = if exp { Formula::False } else {
                let r = back(ZERO);
                settled(and(on_radius.iter().map(|f| substitute(f, &|w: &str| (w == n).then(|| r.clone()))).collect()))
            };
            let center = origin == Formula::True;
            let mut away = vec![and(vec![at(false)?, toward(false, center)?])];
            if !exp {
                away.push(and(vec![at(true)?, toward(true, center)?]));
            }
            let away = or(away);
            let same = settled(put(&away, &(ZERO, ZERO))) == origin;
            let away = put(&away, &point);
            match (&origin, &away) {
                // 原点を分けると「領域と点の和」になり、図の縁・抜けた線が塗りに隠れる
                _ if same => out.push(away),
                _ => {
                    out.push(and(vec![zero.clone(), origin]));
                    out.push(and(vec![not(zero), away]));
                }
            }
        }
    }
    common.push(or(out));
    Some(and(common))
}

fn f_uses(f: &Formula, n: &str) -> bool {
    let mut names = Vec::new();
    f.collect_vars(&mut names);
    names.iter().any(|m| m == n)
}

/// 数だけの条件なら、真か偽かに
fn settled(f: Formula) -> Formula {
    let mut names = Vec::new();
    f.collect_vars(&mut names);
    if !names.is_empty() || matches!(f, Formula::True | Formula::False) {
        return f;
    }
    match super::statement::exactly(&f, &sliders()) {
        Some(true) => Formula::True,
        Some(false) => Formula::False,
        None => f,
    }
}

/// 偏角の範囲
enum Arc {
    /// 決まった 1 つの向き（正の実軸に直したもの）
    Ray,
    /// 全部の向き
    Whole,
    Empty,
    /// 端の値・式・入るか
    Between((f64, Expr, bool), (f64, Expr, bool)),
}

impl Arc {
    /// 文字 θ の条件から、m θ + b の範囲を
    fn of(list: Vec<Limit>, m: &Expr, b: &Expr) -> Option<Arc> {
        let (mut lo, mut hi): (Option<(Expr, bool)>, Option<(Expr, bool)>) = (None, None);
        let order = |a: &Expr, b: &Expr| crate::belongs::order(a, b, &sliders());
        for l in list {
            let Limit::Order(rel, t) = l else { return None };
            if matches!(rel, Rel::Gt | Rel::Ge | Rel::Eq) {
                let closed = rel != Rel::Gt;
                lo = Some(match lo {
                    Some((s, c)) => match order(&t, &s)? {
                        0 => (s, c && closed),
                        1 => (t.clone(), closed),
                        _ => (s, c),
                    },
                    None => (t.clone(), closed),
                });
            }
            if matches!(rel, Rel::Lt | Rel::Le | Rel::Eq) {
                let closed = rel != Rel::Lt;
                hi = Some(match hi {
                    Some((s, c)) => match order(&t, &s)? {
                        0 => (s, c && closed),
                        -1 => (t, closed),
                        _ => (s, c),
                    },
                    None => (t, closed),
                });
            }
        }
        let (Some(lo), Some(hi)) = (lo, hi) else { return Some(Arc::Whole) };
        match order(&lo.0, &hi.0)? {
            1 => return Some(Arc::Empty),
            0 if !(lo.1 && hi.1) => return Some(Arc::Empty),
            _ => {}
        }
        let at = |(t, closed): (Expr, bool)| (add(mul(m.clone(), t), b.clone()), closed);
        let (lo, hi) = if sign(m)? > 0 { (at(lo), at(hi)) } else { (at(hi), at(lo)) };
        let round = Expr::Bin(BinOp::Mul, Box::new(Expr::Num(2.0)), Box::new(Expr::Const(Constant::Pi)));
        match order(&sub(hi.0.clone(), lo.0.clone()), &round)? {
            1 => return Some(Arc::Whole),
            0 if lo.1 || hi.1 => return Some(Arc::Whole),
            _ => {}
        }
        Some(Arc::Between((constant(&lo.0).or_else(|| value(&lo.0))?, lo.0, lo.1), (constant(&hi.0).or_else(|| value(&hi.0))?, hi.0, hi.1)))
    }

    /// 0 でない (x, y) の向きが入る条件（`back` なら、反対の向き。`origin` は [`wedge`]）
    fn contains(&self, x: &Expr, y: &Expr, back: bool, origin: bool) -> Option<Formula> {
        let (x, y) = if back { (neg(x.clone()), neg(y.clone())) } else { (x.clone(), y.clone()) };
        Some(match self {
            Arc::Whole => Formula::True,
            Arc::Empty => Formula::False,
            Arc::Ray => and(vec![relation(y, Rel::Eq, ZERO), relation(ZERO, Rel::Lt, x)]),
            Arc::Between(lo, hi) => {
                debug_assert!(hi.0 - lo.0 <= 2.0 * PI + 1e-9);
                wedge(&x, &y, (lo.0, &lo.1, lo.2), (hi.0, &hi.1, hi.2), origin)
            }
        })
    }
}

/// スライダーも入れた値
fn value(e: &Expr) -> Option<f64> {
    crate::expand::numbers(std::slice::from_ref(e), &sliders()).map(|v| v[0]).filter(|v| v.is_finite())
}

// ------------------------------------------------------------ 1 つの複素数の文字

/// {f(z) ∣ z ∈ S, 条件}（文字は z だけ）
fn one_input(f: &Expr, z: &str, s: &SetE, rest: &[Formula], u: &Expr, v: &Expr) -> Option<Formula> {
    let everywhere = || rest.is_empty() && region(s, &var(&re_name(z)), &var(&im_name(z))) == Some(Formula::True);
    if let Some(taken) = onto(f, z, u, v) {
        if everywhere() {
            return Some(taken);
        }
    }
    let [a, b, c, d] = mobius(f, z)?;
    // 1 次式は、実数の文字の 1 次式の道で
    if zero(&c)? || zero(&bin(BinOp::Sub, bin(BinOp::Mul, a.clone(), d.clone()), bin(BinOp::Mul, b.clone(), c.clone())))? {
        return None;
    }
    // w = (az + b)/(cz + d) ⇔ w ≠ a/c かつ z = (dw − b)/(a − cw)
    let w = number(u, v);
    let below = bin(BinOp::Sub, a, bin(BinOp::Mul, c, w.clone()));
    let at = bin(BinOp::Div, bin(BinOp::Sub, bin(BinOp::Mul, d, w), b), below.clone());
    let mut out = vec![lower(&Formula::Ne(below, ZERO))?, member(&at, s)?];
    for g in rest {
        out.push(lower(&substitute(g, &|n: &str| (n == z).then(|| at.clone())))?);
    }
    Some(and(out))
}

/// 数の式が 0 か
pub(super) fn zero(e: &Expr) -> Option<bool> {
    let (a, b) = split(e);
    Some(sign(&fold(a))? == 0 && sign(&fold(b))? == 0)
}

/// z が ℂ の全部を動くときの、f(z) の値の全部（u + iv が入る条件）
fn onto(f: &Expr, z: &str, u: &Expr, v: &Expr) -> Option<Formula> {
    if !f.uses_var(z) {
        return None;
    }
    // 定数でない多項式（代数学の基本定理）
    if polynomial(f, z).is_some_and(|c| c.len() > 1) {
        return Some(Formula::True);
    }
    // 外側の 1 次式をはがす
    let free = |e: &Expr| !e.uses_var(z);
    let undo = |g: &Expr, w: Expr| {
        let (p, q) = split(&w);
        onto(g, z, &p, &q)
    };
    let w = || number(u, v);
    match f {
        Expr::Neg(a) => return undo(a, bin(BinOp::Mul, num(-1.0), w())),
        Expr::Bin(BinOp::Add, a, b) if free(b) => return undo(a, bin(BinOp::Sub, w(), (**b).clone())),
        Expr::Bin(BinOp::Add, a, b) if free(a) => return undo(b, bin(BinOp::Sub, w(), (**a).clone())),
        Expr::Bin(BinOp::Sub, a, b) if free(b) => return undo(a, bin(BinOp::Add, w(), (**b).clone())),
        Expr::Bin(BinOp::Sub, a, b) if free(a) => return undo(b, bin(BinOp::Sub, (**a).clone(), w())),
        Expr::Bin(BinOp::Mul, a, b) if free(a) && !zero(a)? => return undo(b, bin(BinOp::Div, w(), (**a).clone())),
        Expr::Bin(BinOp::Mul, a, b) if free(b) && !zero(b)? => return undo(a, bin(BinOp::Div, w(), (**b).clone())),
        Expr::Bin(BinOp::Div, a, b) if free(b) && !zero(b)? => return undo(a, bin(BinOp::Mul, w(), (**b).clone())),
        _ => {}
    }
    let not_at = |points: &[(f64, f64)]| and(points.iter().map(|(a, b)| not(and(vec![relation(u.clone(), Rel::Eq, num(*a)), relation(v.clone(), Rel::Eq, num(*b))]))).collect());
    let inner = match f {
        Expr::Bin(BinOp::Pow, a, b) if matches!(**a, Expr::Const(Constant::E)) => (Func::Exp, &**b),
        // 1 でない正の数の累乗 aʷ = e^{w ln a}
        Expr::Bin(BinOp::Pow, a, b) if free(a) && is_number(a) && sign(a) == Some(1) && sign(&sub((**a).clone(), Expr::Num(1.0))).is_some_and(|k| k != 0) => (Func::Exp, &**b),
        Expr::Call(g, args) if args.len() == 1 => (*g, &args[0]),
        _ => return None,
    };
    polynomial(inner.1, z).filter(|c| c.len() > 1)?;
    Some(match inner.0 {
        Func::Exp => not_at(&[(0.0, 0.0)]),
        Func::Sin | Func::Cos | Func::Sinh | Func::Cosh => Formula::True,
        Func::Tan => not_at(&[(0.0, 1.0), (0.0, -1.0)]),
        Func::Tanh => not_at(&[(1.0, 0.0), (-1.0, 0.0)]),
        _ => return None,
    })
}

/// z の多項式の係数（低い次から。最高次の係数は 0 でない）。多項式でないか、係数が 0 か決められなければ None
pub(super) fn polynomial(e: &Expr, z: &str) -> Option<Vec<Expr>> {
    let mut v = coefficients(e, z)?;
    while v.len() > 1 && zero(&v[v.len() - 1])? {
        v.pop();
    }
    Some(v)
}

/// z の多項式の係数（低い次から。0 の係数が残ることもある）。係数には、どこでも値のある、ほかの文字の式も入る
pub(super) fn coefficients(e: &Expr, z: &str) -> Option<Vec<Expr>> {
    const DEGREE: usize = 24;
    let go = |e: &Expr| coefficients(e, z);
    let times = |a: &[Expr], b: &[Expr]| {
        let mut out = vec![ZERO; a.len() + b.len() - 1];
        for (i, x) in a.iter().enumerate() {
            for (j, y) in b.iter().enumerate() {
                out[i + j] = fold(bin(BinOp::Add, out[i + j].clone(), bin(BinOp::Mul, x.clone(), y.clone())));
            }
        }
        out
    };
    if !e.uses_var(z) {
        // ほかの文字が入ってもよいのは、値のある所を調べなくてよい式だけ
        return (is_number(e) || finite(e) || uses_i(e) && defined(e) == Some(Formula::True)).then(|| vec![e.clone()]);
    }
    match e {
        Expr::Var(_) => Some(vec![ZERO, Expr::Num(1.0)]),
        Expr::Neg(a) => Some(go(a)?.into_iter().map(neg).collect()),
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            let (a, b) = (go(a)?, go(b)?);
            let at = |v: &[Expr], k: usize| v.get(k).cloned().unwrap_or(ZERO);
            Some((0..a.len().max(b.len())).map(|k| fold(bin(*op, at(&a, k), at(&b, k)))).collect())
        }
        Expr::Bin(BinOp::Mul, a, b) => {
            let (a, b) = (go(a)?, go(b)?);
            (a.len() + b.len() <= DEGREE + 2).then(|| times(&a, &b))
        }
        Expr::Bin(BinOp::Div, a, b) if !b.uses_var(z) && !zero(b)? => Some(go(a)?.into_iter().map(|c| bin(BinOp::Div, c, (**b).clone())).collect()),
        Expr::Bin(BinOp::Pow, a, b) => {
            let Expr::Num(n) = **b else { return None };
            let a = go(a)?;
            if n.fract() != 0.0 || n < 1.0 || (a.len() - 1) as f64 * n > DEGREE as f64 {
                return None;
            }
            Some((1..n as usize).fold(a.clone(), |p, _| times(&p, &a)))
        }
        _ => None,
    }
}

/// (az + b)/(cz + d) の [a, b, c, d]
fn mobius(e: &Expr, z: &str) -> Option<[Expr; 4]> {
    let one = || Expr::Num(1.0);
    if !e.uses_var(z) {
        return Some([ZERO, e.clone(), ZERO, one()]);
    }
    let go = |e: &Expr| mobius(e, z);
    let (add, sub, mul) = (|a: Expr, b: Expr| bin(BinOp::Add, a, b), |a: Expr, b: Expr| bin(BinOp::Sub, a, b), |a: &Expr, b: &Expr| bin(BinOp::Mul, a.clone(), b.clone()));
    match e {
        Expr::Var(_) => Some([one(), ZERO, ZERO, one()]),
        Expr::Neg(a) => {
            let [a, b, c, d] = go(a)?;
            Some([neg(a), neg(b), c, d])
        }
        Expr::Bin(BinOp::Add | BinOp::Sub, p, q) => {
            let plus = matches!(e, Expr::Bin(BinOp::Add, ..));
            let ([a, b, c, d], [r, s, t, w]) = (go(p)?, go(q)?);
            let join = |x: Expr, y: Expr| if plus { add(x, y) } else { sub(x, y) };
            // 片方が数か、どちらも 1 次式
            if is(&t, 0.0) && (is(&r, 0.0) || is(&c, 0.0)) {
                return Some([join(mul(&a, &w), add(mul(&c, &s), mul(&d, &r))), join(mul(&b, &w), mul(&d, &s)), mul(&c, &w), mul(&d, &w)]);
            }
            if is(&a, 0.0) && is(&c, 0.0) {
                return Some([join(mul(&b, &t), mul(&d, &r)), join(mul(&b, &w), mul(&d, &s)), mul(&d, &t), mul(&d, &w)]);
            }
            None
        }
        Expr::Bin(BinOp::Mul, p, q) => {
            let (k, m) = if p.uses_var(z) { (q, p) } else { (p, q) };
            if k.uses_var(z) {
                return None;
            }
            let [a, b, c, d] = go(m)?;
            Some([mul(k, &a), mul(k, &b), c, d])
        }
        Expr::Bin(BinOp::Div, p, q) => {
            let ([a, b, c, d], [r, s, t, w]) = (go(p)?, go(q)?);
            // (az + b)/(rz + s)
            if is(&c, 0.0) && is(&t, 0.0) {
                return Some([mul(&a, &w), mul(&b, &w), mul(&d, &r), mul(&d, &s)]);
            }
            // k / ((rz + s)/(tz + w)) は、分母の極が抜けるので読まない
            None
        }
        Expr::Bin(BinOp::Pow, p, n) if matches!(&**n, Expr::Neg(n) if is(n, 1.0)) => go(&Expr::Bin(BinOp::Div, Box::new(one()), p.clone())),
        _ => None,
    }
}

/// 閉じた条件（∃・∀ の無い条件）か
pub(super) fn is_closed(f: &Formula) -> bool {
    match f {
        Formula::Quant { .. } | Formula::Big { .. } => false,
        Formula::Not(a) => is_closed(a),
        Formula::And(v) | Formula::Or(v) => v.iter().all(is_closed),
        Formula::Xor(a, b) | Formula::Iff(a, b) | Formula::Implies(a, b) | Formula::Nand(a, b) | Formula::Nor(a, b) => is_closed(a) && is_closed(b),
        _ => true,
    }
}

/// 1 つの関係 `a rel b`
pub(super) fn single(f: &Formula) -> Option<(&Expr, Rel, &Expr)> {
    match f {
        Formula::Chain(Chain { exprs, rels, .. }) => match (exprs.as_slice(), rels.as_slice()) {
            ([a, b], [r]) => Some((a, *r, b)),
            _ => None,
        },
        _ => None,
    }
}
