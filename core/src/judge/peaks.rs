//! 1 変数の関数の上限・下限を、臨界点と端での値で: $\max_{x\ge0}xe^{-x}=\frac1e$・$\forall x\ge1\ \frac{\ln x}x\le\frac1e$。
//!
//! 範囲の内側のどこでも微分できる $f$ の上限は、導関数の零点（漏れなく求めたもの）での値と、両端での値か極限の、いちばん大きいもの。
//! 候補を 1 つずつ厳密に比べる。零点が正確な式にならないもの・端の極限が分からないものは、何も言わない

use super::calculus::toward;
use super::crossing::opened;
use super::monotone::{chain, exponentials, smooth};
use crate::eval::Params;
use crate::exact::limit::Lim;
use crate::functions::Func;
use crate::parser::{BinOp, Expr, Formula, Rel, SetE};
use std::cmp::Ordering;

/// 上限（`up` でなければ下限）と `c` の大小。`Equal` のときは、その値を取る点があるか
pub(crate) fn compare(up: bool, var: &str, range: Option<&SetE>, f: &Expr, c: &Expr, params: &Params) -> Option<(Ordering, bool)> {
    // 1 つの波の最大・最小は、点を求めずに
    if endless(range) {
        if let Some((level, size)) = harmonic(f, var, params).filter(|_| !c.uses_var(var)) {
            let top = Expr::Bin(if up { BinOp::Add } else { BinOp::Sub }, Box::new(level), Box::new(size));
            return Some((order(&top, c, params)?, true));
        }
    }
    located(up, var, range, f, c, params).map(|(o, at)| (o, at.is_some()))
}

/// 範囲が実数の全体か
fn endless(range: Option<&SetE>) -> bool {
    match range {
        None | Some(SetE::Numbers('ℝ')) => true,
        Some(SetE::Interval { lo, hi, .. }) => lo.infinity_sign() == Some(-1) && hi.infinity_sign() == Some(1),
        _ => false,
    }
}

/// 指数に文字のある累乗 $u^v$（$u>0$）を $e^{v\ln u}$ に
fn by_logarithm(e: &Expr, var: &str, range: &SetE, params: &Params) -> Expr {
    e.rewrite(&|x| match x {
        Expr::Bin(BinOp::Pow, a, k) if k.uses_var(var) && a.uses_var(var) && super::monotone::told(&super::monotone::quant(var, Some(range), chain((**a).clone(), Rel::Gt, Expr::Num(0.0))), params) == Some(true) => {
            let (a, k) = (by_logarithm(a, var, range, params), by_logarithm(k, var, range, params));
            Some(Expr::Call(Func::Exp, vec![crate::diff::mul(k, Expr::Call(Func::Ln, vec![a]))]))
        }
        _ => None,
    })
}

/// [`compare`] と同じ大小と、`c` と同じ値を取る点
fn located(up: bool, var: &str, range: Option<&SetE>, f: &Expr, c: &Expr, params: &Params) -> Option<(Ordering, Option<Expr>)> {
    if c.uses_var(var) || !f.uses_var(var) {
        return None;
    }
    let far = |s: f64| Expr::Num(s * f64::INFINITY);
    let whole = endless(range);
    // 周期のある関数は、実数の全体でなく 1 周期で
    let turn = if whole { period(f, var, params) } else { None };
    let (lo, hi, shut) = match range {
        _ if turn.is_some() => (Expr::Num(0.0), turn?, [true; 2]),
        None | Some(SetE::Numbers('ℝ')) => (far(-1.0), far(1.0), [false; 2]),
        Some(SetE::Interval { lo, hi, lo_open, hi_open }) => (lo.clone(), hi.clone(), [!lo_open && lo.infinity_sign().is_none(), !hi_open && hi.infinity_sign().is_none()]),
        _ => return None,
    };
    // 端の順が分かる、空でない範囲だけ
    if lo.infinity_sign().is_none() && hi.infinity_sign().is_none() && crate::claim::sign_of_difference(&lo, &hi, params) != Some(Ordering::Less) {
        return None;
    }
    if cut_off(f, var, params) {
        return None;
    }
    let inside = SetE::Interval { lo: lo.clone(), hi: hi.clone(), lo_open: true, hi_open: true };
    let f = by_logarithm(&exponentials(&opened(f, var, params)?), var, &inside, params);
    if !smooth(&f, var, Some(&inside), params) {
        return None;
    }
    // 導関数に掛かった、どこでも正の指数関数は、零点を変えない
    let slope = without_growth(&exponentials(&crate::diff::diff(&f, var).ok()?));
    let at = |x: &Expr| f.substitute(&|v| (v == var).then(|| x.clone()));
    let zeros = |e: Expr| super::real_zeros::solutions(var, Some(&inside), &chain(e, Rel::Eq, Expr::Num(0.0)), params);
    let roots = match one_logarithm(&slope, var, params) {
        Some(e) => zeros(e),
        None => None,
    };
    let roots = roots.or_else(|| zeros(slope))?;
    let mut sure = true;
    let (mut best, mut taken) = (Ordering::Less, None::<Expr>);
    let mut see = |value: &Expr, own: Option<&Expr>| match order(value, c, params).map(|o| if up { o } else { o.reverse() }) {
        Some(Ordering::Greater) => best = Ordering::Greater,
        Some(Ordering::Equal) => {
            taken = taken.take().or(own.cloned());
            best = best.max(Ordering::Equal);
        }
        Some(Ordering::Less) => {}
        None => sure = false,
    };
    for r in roots {
        let x = r.exact?;
        see(&at(&x), Some(&x));
    }
    for (end, side, shut) in [(&lo, 1, shut[0]), (&hi, -1, shut[1])] {
        match toward(&f, var, end, side, params)? {
            Lim::Value(t) => {
                let v = super::closed::expr(&t)?;
                // 端の値が、内側からの極限と同じ（端でも連続）
                if shut && order(&at(end), &v, params) != Some(Ordering::Equal) {
                    return None;
                }
                see(&v, shut.then_some(end));
            }
            Lim::PlusInf | Lim::MinusInf if shut => return None,
            Lim::PlusInf if up => return Some((Ordering::Greater, None)),
            Lim::MinusInf if !up => return Some((Ordering::Less, None)),
            Lim::PlusInf | Lim::MinusInf => {}
        }
    }
    if best != Ordering::Greater && !sure {
        return None;
    }
    let order = if up { best } else { best.reverse() };
    Some((order, taken))
}

/// 文字の残る ∞ までの和・積があるか。展開すると、表示範囲で決めた所で打ち切った式になるので、その上限・下限は元の式のものではない
/// （$\sum\frac{\sin nx}n$ を 2,000 項で切ると、導関数の零点が 2,000 個あり、全部を求めるのに何分もかかった）
fn cut_off(f: &Expr, var: &str, params: &Params) -> bool {
    if !f.has_notation() && !crate::expand::mentions_defs(f) {
        return false;
    }
    let mut near = params.clone();
    near.remove(var);
    crate::expand::isolated(|| crate::expand::expand(f, &near).is_ok() && crate::expand::take_series_stage())
}

/// 1 つの波 $a\sin\theta+b\cos\theta+d$（$\theta=kx+c$、$k\ne0$、a・b・d は数）の、$d$ と振幅 $\sqrt{a^2+b^2}$
fn harmonic(f: &Expr, var: &str, params: &Params) -> Option<(Expr, Expr)> {
    let f = opened(f, var, params)?;
    let angle = std::cell::RefCell::new(None::<Expr>);
    let same = std::cell::Cell::new(true);
    let (s, c) = ("sin′", "cos′");
    let flat = f.rewrite(&|e| match e {
        Expr::Call(g @ (Func::Sin | Func::Cos), v) if v.len() == 1 && v[0].uses_var(var) => {
            let mut known = angle.borrow_mut();
            same.set(same.get() && known.as_ref().is_none_or(|a| *a == v[0]));
            *known = Some(v[0].clone());
            Some(Expr::Var(if *g == Func::Sin { s } else { c }.into()))
        }
        _ => None,
    });
    // 四則だけの式か（$x-\lfloor x\rfloor$ は微分が 1 でも、1 次式ではない）
    fn plain(e: &Expr, names: &[&str]) -> bool {
        match e {
            e if !names.iter().any(|n| e.uses_var(n)) => true,
            Expr::Var(_) => true,
            Expr::Neg(a) => plain(a, names),
            Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => plain(a, names) && plain(b, names),
            Expr::Bin(BinOp::Div, a, b) => plain(a, names) && !names.iter().any(|n| b.uses_var(n)),
            _ => false,
        }
    }
    let angle = angle.into_inner().filter(|a| same.get() && !flat.uses_var(var) && plain(a, &[var]) && plain(&flat, &[s, c]))?;
    let turn = crate::diff::diff(&angle, var).ok().filter(|k| !k.uses_var(var))?;
    if crate::claim::sign_of_difference(&turn, &Expr::Num(0.0), params)? == Ordering::Equal {
        return None;
    }
    let slope = |v: &str| crate::diff::diff(&flat, v).ok().filter(|k| !k.uses_var(s) && !k.uses_var(c));
    let (a, b) = (slope(s)?, slope(c)?);
    let level = flat.substitute(&|v| (v == s || v == c).then_some(Expr::Num(0.0)));
    let square = |e: Expr| Expr::Bin(BinOp::Pow, Box::new(e), Box::new(Expr::Num(2.0)));
    Some((level, Expr::Call(Func::Sqrt, vec![Expr::Bin(BinOp::Add, Box::new(square(a)), Box::new(square(b)))])))
}

/// 変数が $\sin(kx+c)$・$\cos(kx+c)$（k は分数）の中だけにある式の、周期の 1 つ $2\pi L$（L は k の分母の最小公倍数）
fn period(f: &Expr, var: &str, params: &Params) -> Option<Expr> {
    let f = opened(f, var, params)?;
    let turns = std::cell::RefCell::new(Vec::new());
    let rest = f.rewrite(&|e| match e {
        Expr::Call(Func::Sin | Func::Cos, v) if v.len() == 1 && v[0].uses_var(var) => {
            turns.borrow_mut().push(crate::diff::diff(&v[0], var).ok().filter(|k| !k.uses_var(var)).and_then(|k| super::rational(&k)));
            Some(Expr::Num(1.0))
        }
        _ => None,
    });
    let turns = turns.into_inner();
    if rest.uses_var(var) || turns.is_empty() {
        return None;
    }
    let mut common = crate::exact::num::Int::ONE;
    for k in turns {
        common = crate::exact::num::lcm(&common, &crate::exact::num::Int::from(k?.denominator().clone()));
    }
    let common: i64 = i64::try_from(&common).ok().filter(|l| *l <= 12)?;
    Some(Expr::Bin(BinOp::Mul, Box::new(Expr::Num(2.0 * common as f64)), Box::new(Expr::Const(crate::parser::Constant::Pi))))
}

/// 対数の 1 次式 $\sum r_kc\ln u_k+d=0$（$r_k$ は小さい整数・$c$ と $d$ は定数）を、対数の無い式 $\prod u_k^{r_k}=e^{-d/c}$ に（分母を払った差）。
/// $f$ が範囲の内側で滑らかと分かっているので、どの $u_k$ も正
fn one_logarithm(slope: &Expr, var: &str, params: &Params) -> Option<Expr> {
    use crate::exact::term::{add, mul, neg, pow, sub, Atom, Term};
    let defs = crate::expand::current_defs();
    let (up, down) = crate::exact::with_work_limit(200_000, || {
        let mut c = crate::exact::convert::Converter::new(&defs, params);
        let t = crate::exact::commands::expand(&c.term_with(vec![(var.to_string(), Term::Sym(var.to_string()))], slope).ok()?);
        let moving = |t: &Term| crate::exact::infinite_sum::has(t, var);
        let (mut logs, mut rest) = (Vec::new(), Vec::new());
        for t in if let Term::Add(v) = t { v } else { vec![t] } {
            let parts = if let Term::Mul(v) = &t { v.clone() } else { vec![t.clone()] };
            let (own, front): (Vec<Term>, Vec<Term>) = parts.into_iter().partition(|f| moving(f) && matches!(f, Term::Fn(Func::Ln, _)));
            if own.is_empty() {
                rest.push(t);
                continue;
            }
            let [Term::Fn(Func::Ln, u)] = own.as_slice() else { return None };
            logs.push((mul(front), u.first()?.clone()));
        }
        let unit = logs.first()?.0.clone();
        // どの項にも掛かっている x の累乗は、ln x のある（x > 0 の）ときだけ割ってよい: $x^{-3}-2x^{-3}\ln x$
        let x = Term::Sym(var.to_string());
        let power = |f: &Term| *f == x || matches!(f, Term::Pow(b, k) if **b == x && !moving(k));
        let fronts = if let Term::Mul(v) = &unit { v.clone() } else { vec![unit.clone()] };
        if fronts.iter().any(|f| moving(f) && !power(f)) || moving(&unit) && !logs.iter().any(|l| l.1 == x) {
            return None;
        }
        let over = |t: Term| crate::exact::commands::expand(&mul(vec![t, pow(unit.clone(), Term::int(-1))]));
        let level = over(add(rest));
        if moving(&level) {
            return None;
        }
        let (mut up, mut down) = (vec![pow(Term::Atom(Atom::E), Term::zero())], vec![pow(Term::Atom(Atom::E), neg(level))]);
        for (k, u) in logs {
            let r = over(k).as_rat().and_then(crate::exact::num::as_int).and_then(|r| i64::try_from(&r).ok()).filter(|r| r.abs() <= 6)?;
            if r > 0 { &mut up } else { &mut down }.push(pow(u, Term::int(r.abs())));
        }
        Some((mul(up), mul(down)))
    })
    .0?;
    super::closed::expr(&crate::exact::commands::expand(&sub(up, down)))
}

/// 2 つの数の大小。$\ln e^{a}$ は $a$ にしてから比べる
fn order(a: &Expr, b: &Expr, params: &Params) -> Option<Ordering> {
    let plain = |e: &Expr| {
        e.rewrite(&|x| match x {
            Expr::Call(Func::Ln, v) => match v.as_slice() {
                [Expr::Call(Func::Exp, u)] if u.len() == 1 && super::rational(&u[0]).is_some() => Some(u[0].clone()),
                _ => None,
            },
            _ => None,
        })
    };
    let (a, b) = (plain(a), plain(b));
    crate::claim::sign_of_difference(&a, &b, params).or_else(|| crate::claim::proofs::order_of_values(&a, &b, params))
}

/// どの項にも掛かっている $e^{u}$ を外した式（$e^{-x}-xe^{-x}$ の $1-x$）。無ければ、そのまま
fn without_growth(e: &Expr) -> Expr {
    /// 掛けた因子（符号と、割る側は 1/… のまま 1 つの因子に）
    fn factors(e: &Expr, minus: &mut bool, out: &mut Vec<Expr>) {
        match e {
            Expr::Neg(a) => {
                *minus = !*minus;
                factors(a, minus, out);
            }
            Expr::Bin(BinOp::Mul, a, b) => {
                factors(a, minus, out);
                factors(b, minus, out);
            }
            Expr::Bin(BinOp::Div, a, b) => {
                factors(a, minus, out);
                out.push(Expr::Bin(BinOp::Div, Box::new(Expr::Num(1.0)), b.clone()));
            }
            e => out.push(e.clone()),
        }
    }
    fn terms(e: &Expr, minus: bool, out: &mut Vec<(bool, Vec<Expr>)>) {
        match e {
            Expr::Bin(o @ (BinOp::Add | BinOp::Sub), a, b) => {
                terms(a, minus, out);
                terms(b, minus != (*o == BinOp::Sub), out);
            }
            Expr::Neg(a) if matches!(**a, Expr::Bin(BinOp::Add | BinOp::Sub, ..) | Expr::Neg(_)) => terms(a, !minus, out),
            e => {
                let (mut sign, mut v) = (minus, Vec::new());
                factors(e, &mut sign, &mut v);
                out.push((sign, v));
            }
        }
    }
    let mut rows = Vec::new();
    terms(e, false, &mut rows);
    let Some(common) = rows.first().and_then(|(_, v)| v.iter().find(|x| matches!(x, Expr::Call(Func::Exp, _)) && rows.iter().all(|(_, w)| w.contains(x))).cloned()) else {
        return e.clone();
    };
    let row = |(minus, mut v): (bool, Vec<Expr>)| {
        if let Some(k) = v.iter().position(|x| *x == common) {
            v.remove(k);
        }
        let product = v.into_iter().reduce(|a, b| Expr::Bin(BinOp::Mul, Box::new(a), Box::new(b))).unwrap_or(Expr::Num(1.0));
        if minus { Expr::Neg(Box::new(product)) } else { product }
    };
    rows.into_iter().map(row).reduce(|a, b| Expr::Bin(BinOp::Add, Box::new(a), Box::new(b))).unwrap_or(Expr::Num(0.0))
}

/// $\forall x\in I\ F(x)\le G(x)$（$<$ も）: 差 $G-F$ の下限を 0 と比べる。真のときだけ言う（偽は、反例を見せる道で）
pub(super) fn shown(f: &Formula, params: &Params) -> bool {
    let Formula::Quant { exists: false, var, range, body } = f else { return false };
    let Formula::Chain(c) = &**body else { return false };
    !c.rels.is_empty()
        && c.exprs.windows(2).zip(&c.rels).all(|(w, r)| {
            let (low, high, strict) = match r {
                Rel::Lt | Rel::Le => (&w[0], &w[1], *r == Rel::Lt),
                Rel::Gt | Rel::Ge => (&w[1], &w[0], *r == Rel::Gt),
                Rel::Eq => return false,
            };
            let gap = Expr::Bin(BinOp::Sub, Box::new(high.clone()), Box::new(low.clone()));
            match compare(false, var, range.as_deref(), &gap, &Expr::Num(0.0), params) {
                Some((Ordering::Greater, _)) => true,
                Some((Ordering::Equal, taken)) => !(strict && taken),
                _ => false,
            }
        })
}

/// 狭い不等号の、ちょうど等しくなる点（$xe^{-x^2}<\frac1{\sqrt{2e}}$ の $x=\frac1{\sqrt2}$）。反例の文字と値
pub(super) fn touched(f: &Formula, params: &Params) -> Option<(String, Expr)> {
    let Formula::Quant { exists: false, var, range, body } = f else { return None };
    let Formula::Chain(c) = &**body else { return None };
    let ([a, b], [rel]) = (&c.exprs[..], &c.rels[..]) else { return None };
    let (low, high) = match rel {
        Rel::Lt => (a, b),
        Rel::Gt => (b, a),
        _ => return None,
    };
    let gap = Expr::Bin(BinOp::Sub, Box::new(high.clone()), Box::new(low.clone()));
    match located(false, var, range.as_deref(), &gap, &Expr::Num(0.0), params)? {
        (Ordering::Equal, Some(at)) => Some((var.clone(), at)),
        _ => None,
    }
}
