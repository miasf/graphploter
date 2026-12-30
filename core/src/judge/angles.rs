//! 三角形の辺と角の文: 角の文字の三角関数を、多項式の条件の文字に置き換えて決める。
//!
//! | 角の文字の出方 | 置き換え |
//! |---|---|
//! | 1 つの角 $C\in(0,\pi)$ の $\cos C,\ \sin C$ だけ（余弦定理・面積） | $k=\cos C\in(-1,1),\ \sin C=\sqrt{1-k^2}$ |
//! | $A,B\in(0,\pi)$ の、整数の係数の和の三角関数 | $u=\tan\frac A2>0$: $\cos A=\frac{1-u^2}{1+u^2},\ \sin A=\frac{2u}{1+u^2}$ |
//!
//! $A+B+C=\pi$ は、先に $C=\pi-A-B$ と代入する（[`super::weighted::eliminated`]）。残る条件 $A+B<\pi$ は $uv<1$、$A+B>\frac\pi2$ は $u+v>1-uv$、
//! $A<\frac\pi2$ は $u<1$。どれも角と新しい文字が 1 対 1 なので、真偽は変わらない。
//! 等式は、差の分子が恒等的に 0 なら真。ほかは、三角関数の無くなった文を、これまでの判定へ。
//!
//! 角の和が決まった $\sin A+\sin B+\sin C\le\frac{3\sqrt3}2$ は、範囲で上に凸な関数のイェンセンの不等式で（[`fixed_sum`]）

use super::monotone::{chain, told};
use super::weighted::{fraction, read, Letter, Page};
use super::Answer;
use crate::diff::{add, div, mul, neg, sub};
use crate::eval::Params;
use crate::exact::num::{Int, Rat};
use crate::functions::Func;
use crate::parser::{BinOp, Chain, Constant, Expr, Formula, Rel, SetE};

pub(super) const WHY: &str = "角の三角関数を cos C や tan(A/2) の文字に置き換えた、多項式の条件で確かめました";
const JENSEN: &str = "角の和が決まっているので、範囲で上に凸（下に凸）な関数のイェンセンの不等式で押さえました";

fn num(v: f64) -> Expr {
    Expr::Num(v)
}

fn var(n: &str) -> Expr {
    Expr::Var(n.into())
}

fn square(e: Expr) -> Expr {
    Expr::Bin(BinOp::Pow, Box::new(e), Box::new(num(2.0)))
}

/// 角の 1 次式: 文字ごとの整数の係数と、$\pi$ の係数
#[derive(Clone, Debug, PartialEq)]
struct Angle {
    of: Vec<(String, i64)>,
    pi: Rat,
}

impl Angle {
    fn read(e: &Expr, names: &[String]) -> Option<Angle> {
        // 角の文字と π だけの、分数の係数の 1 次式
        let mut all = names.to_vec();
        all.push(super::weighted::PI.into());
        let f = fraction(e, &all)?;
        let by = f.den.as_constant().filter(|c| !c.is_zero())?;
        let mut out = Angle { of: Vec::new(), pi: Rat::ZERO };
        for (k, c) in &f.num.t {
            let c = c.clone() / by.clone();
            let at = k.iter().position(|n| *n == 1).filter(|_| k.iter().sum::<u32>() == 1)?;
            if at == names.len() {
                out.pi = c;
            } else {
                out.of.push((names[at].clone(), i64::try_from(crate::exact::num::as_int(&c)?).ok().filter(|n| n.abs() <= 4)?));
            }
        }
        Some(out)
    }
}

/// 三角関数の中身と、その外に出る文字
struct Seen {
    inside: Vec<Expr>,
    outside: Vec<String>,
}

fn seen(e: &Expr, out: &mut Seen) {
    match e {
        Expr::Call(Func::Sin | Func::Cos | Func::Tan | Func::Sec | Func::Csc | Func::Cot, v) if v.len() == 1 => {
            if !out.inside.contains(&v[0]) {
                out.inside.push(v[0].clone());
            }
        }
        Expr::Var(n) => {
            if !out.outside.contains(n) {
                out.outside.push(n.clone());
            }
        }
        Expr::Neg(a) => seen(a, out),
        Expr::Bin(_, a, b) => {
            seen(a, out);
            seen(b, out);
        }
        Expr::Call(_, v) => v.iter().for_each(|a| seen(a, out)),
        e => {
            // 開いていない記法の中の文字は、外に出たものと数える
            let mut v = Vec::new();
            e.collect_vars(&mut v);
            v.into_iter().for_each(|n| if !out.outside.contains(&n) { out.outside.push(n) });
        }
    }
}

fn each_expr(f: &Formula, go: &mut dyn FnMut(&Expr)) -> Option<()> {
    match f {
        Formula::Chain(c) => c.exprs.iter().for_each(go),
        Formula::Ne(a, b) => {
            go(a);
            go(b);
        }
        Formula::Not(a) => each_expr(a, go)?,
        Formula::And(v) | Formula::Or(v) => v.iter().try_for_each(|f| each_expr(f, go))?,
        Formula::Implies(a, b) | Formula::Iff(a, b) => {
            each_expr(a, go)?;
            each_expr(b, go)?;
        }
        _ => return None,
    }
    Some(())
}

/// 角の範囲の端（$\pi$ の何倍か）。∞ なら None
fn end(e: &Expr) -> Option<Option<Rat>> {
    if e.infinity_sign().is_some() {
        return Some(None);
    }
    if let Expr::Num(v) = e {
        return (*v == 0.0).then_some(Some(Rat::ZERO));
    }
    Angle::read(e, &[]).map(|a| Some(a.pi))
}

fn ratio(p: i64, q: i64) -> Rat {
    Rat::from(Int::from(p)) / Rat::from(Int::from(q))
}

/// 角の文字の置き換え
enum Way {
    /// 角 1 つ: $k=\cos$
    Cosine,
    /// 半角の正接
    Halves,
}

const HALF: &str = "'";

/// 三角関数の中の、角の文字の係数の分母の公倍数（$\sin\frac A2$ なら 2）
fn denominator(f: &Formula, names: &[String]) -> Option<i64> {
    let mut all = Seen { inside: Vec::new(), outside: Vec::new() };
    each_expr(f, &mut |e| seen(e, &mut all))?;
    let mut own = names.to_vec();
    own.push(super::weighted::PI.into());
    let mut out = 1i64;
    for e in &all.inside {
        let g = fraction(e, &own)?;
        let by = g.den.as_constant().filter(|c| !c.is_zero())?;
        for (k, c) in &g.num.t {
            if k.last() == Some(&0) && k.iter().any(|n| *n > 0) {
                let d = i64::try_from((c.clone() / by.clone()).denominator().clone()).ok()?;
                (1..=6).contains(&d).then_some(())?;
                while out % d != 0 {
                    out += 1;
                }
            }
        }
    }
    (out <= 6).then_some(out)
}

/// 半角のある文を、角を $d$ 倍に置き換えて、整数の倍角だけの文に
fn whole_turns(page: &Page) -> Option<Page> {
    let names: Vec<String> = page.letters.iter().map(|l| l.0.clone()).collect();
    let d = denominator(&page.core, &names)?;
    if d == 1 {
        return None;
    }
    let mut all = Seen { inside: Vec::new(), outside: Vec::new() };
    each_expr(&page.core, &mut |e| seen(e, &mut all))?;
    let turned: Vec<&String> = names.iter().filter(|n| all.inside.iter().any(|e| e.uses_var(n))).collect();
    if turned.iter().any(|n| all.outside.contains(n)) {
        return None;
    }
    let put = |f: &Formula| crate::logic::substitute(f, &|v: &str| turned.iter().any(|n| *n == v).then(|| mul(num(d as f64), var(v))));
    let letters = page.letters.iter().map(|(n, r)| {
        let r = match r {
            Some(SetE::Interval { lo, hi, lo_open, hi_open }) if turned.contains(&n) => {
                let part = |e: &Expr| if e.infinity_sign().is_some() || matches!(e, Expr::Num(z) if *z == 0.0) { e.clone() } else { div(e.clone(), num(d as f64)) };
                Some(SetE::Interval { lo: part(lo), hi: part(hi), lo_open: *lo_open, hi_open: *hi_open })
            }
            r => r.clone(),
        };
        (n.clone(), r)
    });
    Some(Page { letters: letters.collect(), given: page.given.iter().map(&put).collect(), core: put(&page.core) })
}

/// 三角関数の無い、同じ真偽の文（と、置き換えた文字の角）
fn opened(page: &Page, params: &Params) -> Option<(Page, Vec<(String, String)>)> {
    let expand = |f: &Formula| -> Option<Formula> {
        let failed = std::cell::Cell::new(false);
        let g = f.rewrite_exprs(&|e| {
            matches!(e, Expr::Apply { .. }).then(|| crate::expand::expand(e, params).unwrap_or_else(|_| {
                failed.set(true);
                e.clone()
            }))
        });
        (!failed.get()).then_some(g)
    };
    let core = expand(&page.core)?;
    let given = page.given.iter().map(expand).collect::<Option<Vec<_>>>()?;
    let names: Vec<String> = page.letters.iter().map(|l| l.0.clone()).collect();
    // 角だけの条件（A + B < π）と、ほかの条件
    let bare = |f: &Formula| -> Option<(Angle, Rel)> {
        let Formula::Chain(Chain { exprs, rels, .. }) = f else { return None };
        let ([l, r], [rel]) = (&exprs[..], &rels[..]) else { return None };
        if *rel == Rel::Eq {
            return None;
        }
        Angle::read(&sub(l.clone(), r.clone()), &names).map(|a| (a, *rel))
    };
    let mut all = Seen { inside: Vec::new(), outside: Vec::new() };
    each_expr(&core, &mut |e| seen(e, &mut all))?;
    // 角の文字は、三角関数の中に出る文字
    let trig = |f: &Formula| {
        let mut s = Seen { inside: Vec::new(), outside: Vec::new() };
        let _ = each_expr(f, &mut |e| seen(e, &mut s));
        !s.inside.is_empty()
    };
    for g in &given {
        if trig(g) || bare(g).is_none() {
            each_expr(g, &mut |e| seen(e, &mut all))?;
        }
    }
    let mut angles: Vec<String> = Vec::new();
    for e in &all.inside {
        let a = Angle::read(e, &names)?;
        a.of.iter().for_each(|(n, _)| if !angles.contains(n) { angles.push(n.clone()) });
    }
    // 角だけの条件でつながった角も
    for g in &given {
        if let Some((a, _)) = bare(g).filter(|_| !trig(g)) {
            if a.of.iter().any(|(n, _)| angles.contains(n)) {
                a.of.iter().for_each(|(n, _)| if !angles.contains(n) { angles.push(n.clone()) });
            }
        }
    }
    if all.inside.is_empty() || angles.len() > 2 || angles.iter().any(|n| all.outside.contains(n)) {
        return None;
    }
    // 角の範囲（0 < A < aπ）。上の端の無い角は、和の条件から
    let mut top: Vec<Rat> = Vec::new();
    let mut shut: Vec<(bool, bool)> = Vec::new();
    for n in &angles {
        let (_, r) = page.letters.iter().find(|l| l.0 == *n)?;
        let Some(SetE::Interval { lo, hi, lo_open, hi_open }) = r else { return None };
        if end(lo)? != Some(Rat::ZERO) {
            return None;
        }
        shut.push((!lo_open, !hi_open));
        let own = end(hi)?;
        let sum = given.iter().filter_map(|g| bare(g).filter(|_| !trig(g))).filter_map(|(a, rel)| {
            // n + … < cπ で、どの角の係数も正
            let (sign, rel) = if matches!(rel, Rel::Lt | Rel::Le) { (1, rel) } else { (-1, if rel == Rel::Gt { Rel::Lt } else { Rel::Le }) };
            let k = a.of.iter().find(|(m, _)| m == n).map(|x| x.1 * sign)?;
            (rel == Rel::Lt && k > 0 && a.of.iter().all(|x| x.1 * sign > 0)).then(|| -(a.pi.clone() * Rat::from(sign)) / Rat::from(k))
        });
        top.push(own.into_iter().chain(sum).min()?);
    }
    if top.iter().any(|t| *t > Rat::ONE || *t <= Rat::ZERO) {
        return None;
    }
    let plain = |a: &Angle, n: &str| a.of.is_empty() || a.pi.is_zero() && a.of == [(n.to_string(), 1)];
    let way = match angles.as_slice() {
        [n] if all.inside.iter().all(|e| Angle::read(e, &names).is_some_and(|a| plain(&a, n))) && !shut.iter().any(|s| s.0 || s.1) => Way::Cosine,
        _ if !shut.iter().any(|s| s.0 || s.1) => Way::Halves,
        _ => return None,
    };
    let fresh = |n: &str| format!("{n}{HALF}");
    // (cos, sin)
    let pair = |n: &str| match &way {
        Way::Cosine => (var(&fresh(n)), Expr::Call(Func::Sqrt, vec![sub(num(1.0), square(var(&fresh(n))))])),
        Way::Halves => {
            let u = square(var(&fresh(n)));
            let down = add(num(1.0), u.clone());
            (div(sub(num(1.0), u), down.clone()), div(mul(num(2.0), var(&fresh(n))), down))
        }
    };
    let turn = |(a, b): (Expr, Expr), (c, d): &(Expr, Expr)| (sub(mul(a.clone(), c.clone()), mul(b.clone(), d.clone())), add(mul(a, d.clone()), mul(b, c.clone())));
    let value = |e: &Expr| -> Option<(Expr, Expr)> {
        let a = Angle::read(e, &names)?;
        // π の倍数の部分
        let quarter = crate::exact::num::as_int(&(a.pi.clone() * Rat::from(2))).and_then(|k| i64::try_from(k).ok());
        let mut now = match quarter {
            Some(k) => {
                let (c, s) = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)][k.rem_euclid(4) as usize];
                (num(c), num(s))
            }
            None => {
                let at = mul(super::literal::written(&a.pi), Expr::Const(Constant::Pi));
                let exact = |f: Func| super::closed::exact_number(&Expr::Call(f, vec![at.clone()]), params);
                (exact(Func::Cos)?, exact(Func::Sin)?)
            }
        };
        for (n, k) in &a.of {
            let (c, s) = pair(n);
            let one = if *k < 0 { (c, neg(s)) } else { (c, s) };
            for _ in 0..k.unsigned_abs() {
                now = turn(now, &one);
            }
        }
        Some(now)
    };
    let failed = std::cell::Cell::new(false);
    let put = |f: &Formula| {
        f.rewrite_exprs(&|e| {
            let Expr::Call(g @ (Func::Sin | Func::Cos | Func::Tan | Func::Sec | Func::Csc | Func::Cot), v) = e else { return None };
            let Some((c, s)) = value(&v[0]) else {
                failed.set(true);
                return None;
            };
            Some(match g {
                Func::Sin => s,
                Func::Cos => c,
                Func::Tan => div(s, c),
                Func::Cot => div(c, s),
                Func::Sec => div(num(1.0), c),
                _ => div(num(1.0), s),
            })
        })
    };
    let mut out = Page { letters: Vec::new(), given: Vec::new(), core: put(&core) };
    for (n, r) in &page.letters {
        let Some(k) = angles.iter().position(|a| a == n) else {
            out.letters.push((n.clone(), r.clone()));
            continue;
        };
        let (lo, hi) = match &way {
            // cos は減るので、下の端は cos(aπ)
            Way::Cosine => {
                let at = mul(super::literal::written(&top[k]), Expr::Const(Constant::Pi));
                (super::closed::exact_number(&Expr::Call(Func::Cos, vec![at]), params)?, num(1.0))
            }
            Way::Halves if top[k] == Rat::ONE => (num(0.0), num(f64::INFINITY)),
            Way::Halves if top[k] == ratio(1, 2) => (num(0.0), num(1.0)),
            Way::Halves => {
                let at = mul(super::literal::written(&(top[k].clone() / Rat::from(2))), Expr::Const(Constant::Pi));
                (num(0.0), super::closed::exact_number(&Expr::Call(Func::Tan, vec![at]), params)?)
            }
        };
        out.letters.push((fresh(n), Some(SetE::Interval { lo, hi, lo_open: true, hi_open: true })) as Letter);
    }
    for g in &given {
        let Some((a, rel)) = bare(g).filter(|_| !trig(g)).filter(|(a, _)| a.of.iter().any(|(n, _)| angles.contains(n))) else {
            out.given.push(put(g));
            continue;
        };
        // 1 つの角の条件は、範囲（top）に入れてあるものだけ
        let up = matches!(rel, Rel::Lt | Rel::Le);
        let strict = matches!(rel, Rel::Lt | Rel::Gt);
        let sign = if a.of[0].1 < 0 { -1 } else { 1 };
        let (of, limit, up) = (a.of.iter().map(|(n, k)| (n.clone(), k * sign)).collect::<Vec<_>>(), -(a.pi.clone() * Rat::from(sign)), up == (sign > 0));
        match of.as_slice() {
            [(n, k)] => {
                let limit = limit / Rat::from(*k);
                let k = angles.iter().position(|m| m == n)?;
                if up && limit >= top[k] && strict || !up && limit <= Rat::ZERO {
                    continue;
                }
                return None;
            }
            // u v < 1（A + B < π）・u + v < 1 − u v（A + B < π/2）
            [(p, k), (q, m)] if k == m && matches!(way, Way::Halves) => {
                let limit = limit / Rat::from(*k);
                let (u, v) = (var(&fresh(p)), var(&fresh(q)));
                let (l, r) = if limit == Rat::ONE {
                    (mul(u, v), num(1.0))
                } else if limit == ratio(1, 2) {
                    (add(u.clone(), v.clone()), sub(num(1.0), mul(u, v)))
                } else {
                    return None;
                };
                let rel = match (up, strict) {
                    (true, true) => Rel::Lt,
                    (true, false) => Rel::Le,
                    (false, true) => Rel::Gt,
                    (false, false) => Rel::Ge,
                };
                out.given.push(chain(l, rel, r));
            }
            _ => return None,
        }
    }
    (!failed.get()).then(|| (out, angles.iter().map(|n| (fresh(n), n.clone())).collect()))
}

/// 真偽と、反例・注
pub(super) fn decide(f: &Formula, params: &Params) -> Option<(bool, Vec<(String, String)>, &'static str)> {
    let has = std::cell::Cell::new(false);
    let _ = f.rewrite_exprs(&|e| {
        has.set(has.get() || matches!(e, Expr::Call(Func::Sin | Func::Cos | Func::Tan | Func::Sec | Func::Csc | Func::Cot, _)));
        None
    });
    if !has.get() {
        return None;
    }
    let g = super::weighted::eliminated(f, params);
    let page = read(g.as_ref().unwrap_or(f))?;
    if page.letters.len() < 2 && page.given.is_empty() && g.is_none() {
        return None;
    }
    if let Some(page) = read(f) {
        if fixed_sum(&page, params) == Some(true) {
            return Some((true, Vec::new(), JENSEN));
        }
    }
    let page = whole_turns(&page).unwrap_or(page);
    let (page, named) = opened(&page, params)?;
    // 三角関数の値の入った辺・角を含む辺の等式は、1 次の文字について解く
    let plain = page.back();
    let whole = super::weighted::eliminated(&plain, params).unwrap_or_else(|| plain.clone());
    let page = read(&whole)?;
    if identical(&page, params) {
        return Some((true, Vec::new(), WHY));
    }
    let known = |f: &Formula| super::decide(f, params).map(|a| a.0).filter(|a| matches!(a, Answer::Known(..)));
    let Answer::Known(t, shown) = known(&whole).or_else(|| known(&plain))? else { return None };
    // 反例の値は、角に戻して
    let back = |(n, v): (String, String)| match named.iter().find(|x| x.0 == n) {
        Some((_, angle)) => {
            let x: f64 = crate::parser::parse(v.trim_start_matches(['=', '≈', ' '])).ok().and_then(|e| crate::logic::end_value(&e, params)).unwrap_or(f64::NAN);
            let cosine = matches!(&page.letters.iter().find(|l| l.0 == n), Some((_, Some(SetE::Interval { hi: Expr::Num(h), lo, .. }))) if *h == 1.0 && !matches!(lo, Expr::Num(z) if *z == 0.0));
            let a = if cosine { x.acos() } else { 2.0 * x.atan() };
            (angle.clone(), super::told(&super::Given::Near(a)))
        }
        None => (n, v),
    };
    Some((t, shown.into_iter().map(back).filter(|(_, v)| !v.contains("NaN")).collect(), WHY))
}

/// 等式の両辺が、条件の下でどの値でも有理式として同じか（どの分母も 0 にならない）
fn identical(page: &Page, params: &Params) -> bool {
    let Formula::Chain(Chain { exprs, rels, .. }) = &page.core else { return false };
    let ([l, r], [Rel::Eq]) = (&exprs[..], &rels[..]) else { return false };
    let names: Vec<String> = page.letters.iter().map(|l| l.0.clone()).collect();
    let Some(gap) = fraction(&sub(l.clone(), r.clone()), &names) else { return false };
    if !gap.num.is_zero() {
        return false;
    }
    let mut below = Vec::new();
    fn walk(e: &Expr, out: &mut Vec<Expr>) {
        match e {
            Expr::Neg(a) => walk(a, out),
            Expr::Bin(op, a, b) => {
                walk(a, out);
                walk(b, out);
                if *op == BinOp::Div && !matches!(**b, Expr::Num(_)) && !out.contains(b) {
                    out.push((**b).clone());
                }
            }
            _ => {}
        }
    }
    walk(l, &mut below);
    walk(r, &mut below);
    below.into_iter().all(|b| {
        // 分母の分子だけを（1 + u² は正）
        let up = fraction(&b, &names).map(|f| super::weighted::poly_expr(&f.num, &names));
        up.is_some_and(|up| page.ask(Formula::Ne(up, num(0.0)), params))
    })
}

/// 角の和が決まった $\sum_ig(X_i)\le R$（$\ge$）: $g$ が範囲で凹（凸）なら、$n\,g(\frac Sn)$ で押さえる
fn fixed_sum(page: &Page, params: &Params) -> Option<bool> {
    let names: Vec<String> = page.letters.iter().map(|l| l.0.clone()).collect();
    // 条件: Σ X_i = S だけ
    let [Formula::Chain(Chain { exprs, rels, .. })] = page.given.as_slice() else { return None };
    let ([l, r], [Rel::Eq]) = (&exprs[..], &rels[..]) else { return None };
    let sum = Angle::read(&sub(l.clone(), r.clone()), &names)?;
    let sign = sum.of.first()?.1;
    if sum.of.len() != names.len() || names.len() < 2 || sum.of.iter().any(|x| x.1 != sign) {
        return None;
    }
    let total = -(sum.pi.clone() / Rat::from(sign));
    // どの角も 0 < X < S
    let from_zero = |r: &Option<SetE>| matches!(r, Some(SetE::Interval { lo: Expr::Num(z), .. }) if *z == 0.0);
    if !page.letters.iter().all(|l| from_zero(&l.1)) || total <= Rat::ZERO {
        return None;
    }
    let Formula::Chain(Chain { exprs, rels, .. }) = &page.core else { return None };
    let ([l, r], [rel]) = (&exprs[..], &rels[..]) else { return None };
    let uses = |e: &Expr| names.iter().any(|n| e.uses_var(n));
    let (sums, bound, rel) = match (uses(l), uses(r)) {
        (true, false) => (l, r, *rel),
        (false, true) => (r, l, match rel {
            Rel::Lt => Rel::Gt,
            Rel::Le => Rel::Ge,
            Rel::Gt => Rel::Lt,
            Rel::Ge => Rel::Le,
            Rel::Eq => return None,
        }),
        _ => return None,
    };
    let sums = crate::expand::expand(sums, params).ok()?;
    fn flat(e: &Expr, by: BinOp, out: &mut Vec<Expr>) {
        match e {
            Expr::Bin(op, a, b) if *op == by => {
                flat(a, by, out);
                flat(b, by, out);
            }
            e => out.push(e.clone()),
        }
    }
    // 和か、正の関数の積
    let (terms, product) = [BinOp::Add, BinOp::Mul].into_iter().find_map(|by| {
        let mut terms = Vec::new();
        flat(&sums, by, &mut terms);
        (terms.len() == names.len()).then_some((terms, by == BinOp::Mul))
    })?;
    // 項は、どれも同じ関数
    let hole = "X'";
    let shape = |e: &Expr| -> Option<Expr> {
        let own: Vec<&String> = names.iter().filter(|n| e.uses_var(n)).collect();
        let [n] = own.as_slice() else { return None };
        Some(e.substitute(&|v: &str| (v == n.as_str()).then(|| var(hole))))
    };
    let g = shape(&terms[0])?;
    if !terms.iter().all(|t| shape(t).as_ref() == Some(&g)) || !names.iter().all(|n| terms.iter().any(|t| t.uses_var(n))) {
        return None;
    }
    let top = mul(super::literal::written(&total), Expr::Const(Constant::Pi));
    let range = SetE::Interval { lo: num(0.0), hi: top, lo_open: true, hi_open: true };
    if !super::monotone::smooth(&g, hole, Some(&range), params) {
        return None;
    }
    let bend = crate::diff::diff_n(&g, hole, 2).ok()?;
    let concave = matches!(rel, Rel::Lt | Rel::Le);
    if told(&super::monotone::quant(hole, Some(&range), chain(bend, if concave { Rel::Le } else { Rel::Ge }, num(0.0))), params) != Some(true) {
        return None;
    }
    // 積は、相加相乗平均で和から（$\prod g\le\left(\frac{\sum g}n\right)^n$。g は正）
    if product && (!concave || told(&super::monotone::quant(hole, Some(&range), chain(g.clone(), Rel::Ge, num(0.0))), params) != Some(true)) {
        return None;
    }
    let middle = mul(super::literal::written(&(total / Rat::from(names.len() as i64))), Expr::Const(Constant::Pi));
    let peak = g.substitute(&|v: &str| (v == hole).then(|| middle.clone()));
    let count = num(names.len() as f64);
    let most = if product { Expr::Bin(BinOp::Pow, Box::new(peak), Box::new(count)) } else { mul(count, peak) };
    crate::belongs::holds(&chain(most, rel, bound.clone()), params).filter(|t| *t)
}
