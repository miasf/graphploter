//! 媒介変数で書ける経路の複素積分 $\int_Cf\,dz=\int_a^bf(\gamma(t))\,\gamma'(t)\,dt$・$\int_Cf\,\lvert dz\rvert$ の厳密な値。
//!
//! 留数（[`super::residue`]）は閉じた経路の正則な中身だけなので、$\bar z$・$\operatorname{Re}z$・$\lvert z\rvert$ の入った中身・弧・線分・折れ線はここで計算する。
//!
//! 1. [`route`]: 経路の書き方（円・線分・折れ線・$\{\gamma(t)\mid a\le t\le b\}$・名前 $\gamma(t)=\dots$・名前の付いた円）を、$\gamma(t)$ と範囲に。どの書き方も同じ [`Leg`] になる
//! 2. [`Pull`]: 中身の $z$ に $\gamma(t)$ を入れる。$t$ は実数なので $\overline{\gamma(t)}$ は $i\to-i$、$\operatorname{Re}=\frac{\gamma+\bar\gamma}2$、
//!    $\lvert\gamma\rvert=\sqrt{\gamma\bar\gamma}$。枝のある関数（$\sqrt z$・$\ln z$・$\arg z$）は、経路に沿って続けた値（README）と主値が違うので、ここでは計算しない
//! 3. 中身が $\sum c\,t^ne^{\lambda t}$（三角関数は指数関数に）なら、項ごとの原始関数で（[`moments`]）。どの経路でも決まる
//! 4. そうでなければ: 閉じた経路の有理型の中身は回転数と留数（[`closed`]）、整関数は原始関数 $F(\gamma(b))-F(\gamma(a))$、残りは実部と虚部の定積分
//!
//! どの道でも決まらなければ、計算できないと言う（近似の値を厳密な値として返さない）

use super::convert::Converter;
use super::limit::Point;
use super::num::{self, Int, Rat};
use super::residue;
use super::term::{add, call, div, mul, neg, pow, sub, Atom, Term};
use super::{assume, ball, diff, Stop};
use crate::contour::COMPLEX_VAR;
use crate::expand::Def;
use crate::functions::Func;
use crate::parser::Expr;

/// 経路の媒介変数（利用者の書けない名前）
const T: &str = "#t";

fn nf(m: &str) -> Stop {
    Stop::NotFound(m.to_string())
}

fn i() -> Term {
    Term::Atom(Atom::I)
}

fn t() -> Term {
    Term::Sym(T.into())
}

fn has(u: &Term, x: &str) -> bool {
    super::solve::contains(u, x)
}

fn exp(u: Term) -> Term {
    pow(Term::Atom(Atom::E), u)
}

/// 0 と分かるか（式の形で。形で決まらなければ、1024 ビットまで見て 0 を含むか）
fn vanishes(u: &Term) -> bool {
    u.is_zero() || ball::is_zero(u, &mut Vec::new()) == Some(true)
}

/// 文字に数を入れる（0 で割るなら、計算できない）
fn put(u: &Term, x: &str, v: &Term) -> Result<Term, Stop> {
    diff::subst_checked(u, x, v).map_err(|()| nf("0 で割っています"))
}

/// 経路の 1 片 $\gamma(t)$、$t$ は $a$ から $b$ まで
#[derive(Debug, Clone)]
struct Leg {
    gamma: Term,
    a: Term,
    b: Term,
}

impl Leg {
    fn at(&self, v: &Term) -> Result<Term, Stop> {
        put(&self.gamma, T, v)
    }

    fn segment(p: &Term, q: &Term) -> Leg {
        Leg { gamma: add(vec![p.clone(), mul(vec![t(), sub(q.clone(), p.clone())])]), a: Term::zero(), b: Term::one() }
    }
}

/// 読んだ経路
enum Route {
    Legs(Vec<Leg>),
    /// 名前の付いた曲線の等式・集合を、$z$ の条件に開いたもの
    Conditions(Vec<Expr>),
}

fn two_pi() -> Term {
    mul(vec![Term::int(2), Term::Atom(Atom::Pi)])
}

/// 媒介変数の式 `e` の、文字 `v` を $t$ にしたもの
fn moving(c: &mut Converter, v: &str, e: &Expr) -> Result<Term, Stop> {
    c.under(T, assume::Props::REAL, |c| c.term_with(vec![(v.to_string(), t())], e))
}

/// `@intset(点, 条件…; …)` の点と条件を経路に。複素平面の経路の書き方でなければ None
fn route(c: &mut Converter, over: &Expr, conds: &[Expr]) -> Result<Option<Route>, Stop> {
    let number = |c: &mut Converter, e: &Expr| -> Result<Term, Stop> { c.term(e).and_then(|u| if u.is_number() { Ok(u) } else { Err(nf("経路の点が数になりません")) }) };
    let relation = |e: &Expr| if let Expr::Op { op, args } = e { op.strip_prefix("rel:").map(|r| (r.to_string(), args.clone())) } else { None };
    Ok(match over {
        Expr::List(points, ..) if conds.is_empty() && points.len() > 1 => {
            let ps = points.iter().map(|p| number(c, p)).collect::<Result<Vec<_>, _>>()?;
            Some(Route::Legs(ps.windows(2).map(|w| Leg::segment(&w[0], &w[1])).collect()))
        }
        Expr::Var(v) if v == COMPLEX_VAR => {
            let [one] = conds else { return Ok(None) };
            match relation(one) {
                Some((r, args)) if r == "=" => residue::circle(c, &args, COMPLEX_VAR)?.map(|(center, rad)| Route::Legs(vec![Leg { gamma: add(vec![center, mul(vec![rad, exp(mul(vec![i(), t()]))])]), a: Term::zero(), b: two_pi() }])),
                Some((r, args)) if r.chars().all(|r| matches!(r, '<' | '≤')) && args.len() == 3 && args[1] == *over => {
                    Some(Route::Legs(vec![Leg::segment(&number(c, &args[0])?, &number(c, &args[2])?)]))
                }
                _ => None,
            }
        }
        Expr::Var(name) if conds.is_empty() => {
            if let Some(Def::Function { args, .. }) = c.context().0.get(name) {
                if args.len() != 1 {
                    return Ok(None);
                }
                let gamma = moving(c, T, &Expr::Apply { name: name.clone(), primes: 0, args: vec![Expr::Var(T.into())] })?;
                let leg = Leg { gamma, a: Term::zero(), b: two_pi() };
                // 範囲を書いていない経路は、1 周して戻るときだけ（今の道の `complex_path` と同じ）
                return if vanishes(&sub(leg.at(&leg.a)?, leg.at(&leg.b)?)) { Ok(Some(Route::Legs(vec![leg]))) } else { Err(nf("経路の範囲が決まっていません")) };
            }
            // 点の並び C = [0, 1, 1 + i] の行は、その場に並べた折れ線と同じ
            if let Some(Def::Value(list @ Expr::List(..))) = c.context().0.get(name) {
                let list = list.clone();
                return route(c, &list, &[]);
            }
            crate::expand::level_conditions(name).map(Route::Conditions)
        }
        Expr::Tuple(_) | Expr::List(..) => None,
        e => {
            let [one] = conds else { return Ok(None) };
            let Some((r, args)) = relation(one).filter(|(r, args)| r.chars().all(|r| matches!(r, '<' | '≤')) && args.len() == 3) else { return Ok(None) };
            let Expr::Var(v) = &args[1] else { return Ok(None) };
            if r.is_empty() || !e.uses_var(v) || args[0].uses_var(v) || args[2].uses_var(v) {
                return Ok(None);
            }
            let (a, b) = (number(c, &args[0])?, number(c, &args[2])?);
            Some(Route::Legs(vec![Leg { gamma: moving(c, v, e)?, a, b }]))
        }
    })
}

/// 中身に $\gamma(t)$ を入れる計算（$t$ は実数）
struct Pull<'a> {
    z: &'a str,
    leg: &'a Leg,
    /// 原点のまわりを回る片なら、その偏角
    turn: Option<&'a Turn>,
}

/// $\bar u$（文字は実数の $t$ だけ）
fn conjugate(u: &Term) -> Option<Term> {
    if u.is_number() && !super::term::has_i(u) && super::term::is_real_number(u) {
        return Some(u.clone());
    }
    Some(match u {
        Term::Num(_) | Term::Sym(_) => u.clone(),
        Term::Atom(Atom::I) => neg(i()),
        Term::Atom(_) => u.clone(),
        Term::Add(v) => add(v.iter().map(conjugate).collect::<Option<_>>()?),
        Term::Mul(v) => mul(v.iter().map(conjugate).collect::<Option<_>>()?),
        Term::Pow(b, e) if e.as_rat().and_then(num::as_int).is_some() => pow(conjugate(b)?, (**e).clone()),
        Term::Pow(b, e) if super::term::is_positive_number(b) => pow((**b).clone(), conjugate(e)?),
        // ほかの累乗は、[`size`] の作った $\sqrt{\lvert u\rvert^2}$ だけ（0 以上の実数）
        Term::Pow(b, _) if conjugate(b).as_ref() == Some(b) => u.clone(),
        Term::Fn(f @ (Func::Sin | Func::Cos | Func::Tan | Func::Sinh | Func::Cosh | Func::Tanh | Func::Exp), v) if v.len() == 1 => call(*f, vec![conjugate(&v[0])?]),
        _ => return None,
    })
}

/// $\lvert u\rvert^2=u\bar u$
fn square(u: &Term) -> Option<Term> {
    // cos² + sin² の打ち消しが効くように、指数関数に直して
    Some(powers(&mul(vec![u.clone(), conjugate(u)?])))
}

/// $\lvert u\rvert$。$\lvert u\rvert^2$ が数か $ct^{2k}$（$a\le t\le b$ で符号の決まる $t$）なら、根号の外へ
fn size(u: &Term, leg: &Leg) -> Option<Term> {
    let q = square(u)?;
    let root = || pow(q.clone(), Term::rat(1, 2));
    if !has(&q, T) {
        return Some(root());
    }
    let (k, rest) = monomial(&q)?;
    if k > 0 && k % 2 == 0 && !has(&rest, T) {
        let sign = if super::values::real_sign(&leg.a).is_some_and(|s| s >= 0) || leg.a.is_zero() {
            1
        } else if super::values::real_sign(&leg.b).is_some_and(|s| s <= 0) || leg.b.is_zero() {
            -1
        } else {
            return Some(root());
        };
        let step = if sign > 0 { t() } else { neg(t()) };
        return Some(mul(vec![pow(rest, Term::rat(1, 2)), pow(step, Term::int(k / 2))]));
    }
    Some(root())
}

/// $u=ct^k\cdot(\text{残り})$ の k と残り
fn monomial(u: &Term) -> Option<(i64, Term)> {
    let fs = if let Term::Mul(v) = u { v.clone() } else { vec![u.clone()] };
    let mut k = 0;
    let mut rest = Vec::new();
    for f in fs {
        match &f {
            Term::Sym(s) if s == T => k += 1,
            Term::Pow(b, e) if **b == t() => k += i64::try_from(&num::as_int(e.as_rat()?)?).ok()?,
            _ => rest.push(f),
        }
    }
    Some((k, mul(rest)))
}

/// 原点のまわりを回る経路 $Ae^{i\kappa t}$ の、偏角（$t$ の 1 次式）
#[derive(Debug, Clone)]
struct Turn {
    /// 主値 $\operatorname{Arg}z\in(-\pi,\pi]$
    principal: Term,
    /// 始めの点の主値から、経路に沿って続けた値
    followed: Term,
}

/// 1 片が原点のまわりを回る円弧なら、偏角の主値が跳ぶ所（負の実軸）で分けた片と、その偏角
fn turning(leg: &Leg) -> Option<Vec<(Leg, Turn)>> {
    let g = powers(&leg.gamma);
    let (c, 0, rate) = moment(&g)? else { return None };
    let speed = super::commands::expand(&mul(vec![neg(i()), rate]));
    if c.is_zero() || super::term::has_i(&speed) {
        return None;
    }
    let first = if super::values::real_sign(&c) == Some(1) { Term::zero() } else { call(Func::Arg, vec![c]) };
    let angle = |v: &Term| super::commands::expand(&add(vec![first.clone(), mul(vec![speed.clone(), v.clone()])]));
    let number = |u: &Term| ball::value(u, 64).ok().map(|v| v.to_f64()).filter(|v| v.1 == 0.0 && v.0.is_finite()).map(|v| v.0);
    let odd = |k: i64| mul(vec![Term::int(2 * k + 1), Term::Atom(Atom::Pi)]);
    let (from, to) = (number(&angle(&leg.a))?, number(&angle(&leg.b))?);
    let turns = |x: f64| (x / std::f64::consts::PI - 1.0) / 2.0;
    // 端がちょうど負の実軸の上か。近いだけで、ちょうどと確かめられなければやめる
    let on = |x: f64, v: &Term| -> Option<Option<i64>> {
        let k = turns(x).round();
        if (turns(x) - k).abs() > 1e-9 {
            return Some(None);
        }
        vanishes(&sub(angle(v), odd(k as i64))).then_some(Some(k as i64))
    };
    let (start, end) = (on(from, &leg.a)?, on(to, &leg.b)?);
    let up = to > from;
    let (low, high) = if up { (turns(from), turns(to)) } else { (turns(to), turns(from)) };
    if from == to || high - low > 200.0 {
        return None;
    }
    let mut ks: Vec<i64> = (low.floor() as i64..=high.ceil() as i64).filter(|k| (*k as f64) > low && (*k as f64) < high && Some(*k) != start && Some(*k) != end).collect();
    if !up {
        ks.reverse();
    }
    let mut marks = vec![leg.a.clone()];
    marks.extend(ks.iter().map(|k| super::commands::expand(&div(sub(odd(*k), first.clone()), speed.clone()))));
    marks.push(leg.b.clone());
    let back = |k: i64| super::commands::expand(&add(vec![angle(&t()), neg(mul(vec![Term::int(2 * k), Term::Atom(Atom::Pi)]))]));
    // 始めの点の主値は (−π, π]
    let home = start.unwrap_or_else(|| turns(from).ceil() as i64);
    let mut out = Vec::new();
    for w in marks.windows(2) {
        let middle = 0.5 * (number(&angle(&w[0]))? + number(&angle(&w[1]))?);
        let piece = Leg { gamma: leg.gamma.clone(), a: w[0].clone(), b: w[1].clone() };
        out.push((piece, Turn { principal: back(turns(middle).ceil() as i64), followed: back(home) }));
    }
    Some(out)
}

impl Pull<'_> {
    fn of(&self, u: &Term) -> Option<Term> {
        if !has(u, self.z) {
            return Some(u.clone());
        }
        Some(match u {
            Term::Sym(_) => self.leg.gamma.clone(),
            Term::Add(v) => add(v.iter().map(|a| self.of(a)).collect::<Option<_>>()?),
            Term::Mul(v) => mul(v.iter().map(|a| self.of(a)).collect::<Option<_>>()?),
            Term::Pow(b, e) => match (e.as_rat().and_then(num::as_int), &**b) {
                // |u|^{2k} は根号を通さない
                (Some(k), Term::Fn(Func::Abs, a)) if a.len() == 1 && (k.clone() % Int::from(2)) == Int::ZERO => pow(square(&self.of(&a[0])?)?, Term::Num(Rat::from(k / Int::from(2)))),
                (Some(_), b) => pow(self.of(b)?, (**e).clone()),
                (None, b) if super::term::is_positive_number(b) => pow(b.clone(), self.of(e)?),
                _ => return None,
            },
            Term::Fn(f, a) if a.len() == 1 => {
                let p = self.of(&a[0])?;
                match f {
                    Func::Conj => conjugate(&p)?,
                    Func::Re => mul(vec![Term::rat(1, 2), add(vec![p.clone(), conjugate(&p)?])]),
                    Func::Im => mul(vec![Term::rat(-1, 2), i(), sub(p.clone(), conjugate(&p)?)]),
                    Func::Abs => size(&p, self.leg)?,
                    Func::Arg if a[0] == Term::Sym(self.z.into()) => self.turn.as_ref()?.principal.clone(),
                    Func::Ln if a[0] == Term::Sym(self.z.into()) => add(vec![call(Func::Ln, vec![size(&p, self.leg)?]), mul(vec![i(), self.turn.as_ref()?.followed.clone()])]),
                    // 正の数の対数 ln|z|
                    Func::Ln if matches!(&a[0], Term::Fn(Func::Abs, _)) => call(Func::Ln, vec![p]),
                    Func::Exp => exp(p),
                    Func::Sin | Func::Cos | Func::Tan | Func::Sec | Func::Csc | Func::Cot | Func::Sinh | Func::Cosh | Func::Tanh => call(*f, vec![p]),
                    _ => return None,
                }
            }
            _ => return None,
        })
    }
}

/// $t$ の入った三角関数・双曲線関数を指数関数に直し、展開する（$c\,t^ne^{\lambda t}$ の和にするため）
fn powers(u: &Term) -> Term {
    fn go(u: &Term) -> Term {
        if !has(u, T) {
            return u.clone();
        }
        match u {
            Term::Add(v) => add(v.iter().map(go).collect()),
            Term::Mul(v) => mul(v.iter().map(go).collect()),
            Term::Pow(b, e) => pow(go(b), super::commands::expand(&go(e))),
            Term::Fn(f @ (Func::Sin | Func::Cos | Func::Sinh | Func::Cosh), a) if a.len() == 1 => {
                let w = go(&a[0]);
                let w = super::commands::expand(&if matches!(f, Func::Sin | Func::Cos) { mul(vec![i(), w]) } else { w });
                let (p, m) = (exp(w.clone()), exp(neg(w)));
                match f {
                    Func::Cos | Func::Cosh => mul(vec![Term::rat(1, 2), add(vec![p, m])]),
                    Func::Sin => mul(vec![Term::rat(-1, 2), i(), sub(p, m)]),
                    _ => mul(vec![Term::rat(1, 2), sub(p, m)]),
                }
            }
            _ => u.clone(),
        }
    }
    super::commands::expand(&go(u))
}

/// 項 $c\,t^ne^{\lambda t}$ の (c, n, λ)
fn moment(u: &Term) -> Option<(Term, usize, Term)> {
    let fs = if let Term::Mul(v) = u { v.clone() } else { vec![u.clone()] };
    let (mut c, mut n, mut rate) = (Vec::new(), 0usize, Vec::new());
    for f in fs {
        match &f {
            f if !has(f, T) => c.push(f.clone()),
            Term::Sym(_) => n += 1,
            Term::Pow(b, e) if **b == t() => n += usize::try_from(&num::as_int(e.as_rat()?)?).ok()?,
            Term::Pow(b, e) if super::term::is_positive_number(b) && !has(b, T) => {
                let p = super::solve::poly_in(e, T).filter(|p| p.len() == 2)?;
                let base = if **b == Term::Atom(Atom::E) { Term::one() } else { call(Func::Ln, vec![(**b).clone()]) };
                c.push(pow((**b).clone(), p[0].clone()));
                rate.push(mul(vec![p[1].clone(), base]));
            }
            _ => return None,
        }
    }
    Some((mul(c), n, add(rate)))
}

/// $\int_a^bg\,dt$（g が $c\,t^ne^{\lambda t}$ の和のとき）
fn moments(g: &Term, leg: &Leg) -> Result<Option<Term>, Stop> {
    let g = powers(g);
    let terms = if let Term::Add(v) = &g { v.clone() } else { vec![g] };
    let mut out = Vec::new();
    for u in &terms {
        let Some((c, n, rate)) = moment(u) else { return Ok(None) };
        if n > 200 {
            return Ok(None);
        }
        let (a, b) = (&leg.a, &leg.b);
        if rate.is_zero() {
            let k = Term::int(n as i64 + 1);
            out.push(mul(vec![c, pow(k.clone(), Term::int(-1)), sub(pow(b.clone(), k.clone()), pow(a.clone(), k))]));
            continue;
        }
        if vanishes(&rate) {
            return Ok(None);
        }
        // F(t) = e^{λt} Σ_k (−1)^k n!/(n−k)! t^{n−k}/λ^{k+1}
        let at = |v: &Term| {
            let mut falling = Rat::ONE;
            let mut sum = Vec::new();
            for k in 0..=n {
                sum.push(mul(vec![Term::Num(falling.clone()), pow(v.clone(), Term::int((n - k) as i64)), pow(rate.clone(), Term::int(-(k as i64) - 1))]));
                falling = -falling * Rat::from(Int::from(n - k));
            }
            mul(vec![exp(super::commands::expand(&mul(vec![rate.clone(), v.clone()]))), add(sum)])
        };
        out.push(mul(vec![c, sub(at(b), at(a))]));
    }
    Ok(Some(super::commands::expand(&add(out))))
}

/// 円を回る経路 $\gamma(t)=c+Ae^{i\kappa t}$ なら、中心・半径・反時計回りの回数
fn turns(leg: &Leg) -> Option<(Term, Term, i64)> {
    let g = powers(&leg.gamma);
    let terms = if let Term::Add(v) = &g { v.clone() } else { vec![g] };
    let (rest, moving): (Vec<Term>, Vec<Term>) = terms.into_iter().partition(|u| !has(u, T));
    let [one] = moving.as_slice() else { return None };
    let (c, 0, rate) = moment(one)? else { return None };
    let count = div(mul(vec![rate, sub(leg.b.clone(), leg.a.clone())]), mul(vec![i(), two_pi()]));
    let n = i64::try_from(&num::as_int(count.as_rat()?)?).ok().filter(|n| *n != 0)?;
    let rad = call(Func::Abs, vec![c]);
    (super::values::real_sign(&rad) == Some(1) && !super::term::has_i(&rad)).then(|| (add(rest), rad, n))
}

/// 円 $\lvert z-c\rvert=r$ の上だけで同じ値の、$\bar z$ の無い式（$\bar z=\bar c+\frac{r^2}{z-c}$）。$\lvert z\rvert$ の奇数乗など、書き直せなければ None
fn on_circle(u: &Term, c: &Term, r: &Term) -> Option<Term> {
    let z = COMPLEX_VAR;
    if !has(u, z) {
        return Some(u.clone());
    }
    let go = |u: &Term| on_circle(u, c, r);
    // 書き直した式の共役
    fn bar(u: &Term, zbar: &Term) -> Option<Term> {
        if !has(u, COMPLEX_VAR) {
            return conjugate(u);
        }
        Some(match u {
            Term::Sym(_) => zbar.clone(),
            Term::Add(v) => add(v.iter().map(|a| bar(a, zbar)).collect::<Option<_>>()?),
            Term::Mul(v) => mul(v.iter().map(|a| bar(a, zbar)).collect::<Option<_>>()?),
            Term::Pow(b, e) if e.as_rat().and_then(num::as_int).is_some() => pow(bar(b, zbar)?, (**e).clone()),
            Term::Pow(b, e) if super::term::is_positive_number(b) => pow((**b).clone(), bar(e, zbar)?),
            _ => return None,
        })
    }
    let zbar = add(vec![conjugate(c)?, mul(vec![r.clone(), r.clone(), pow(sub(Term::Sym(z.into()), c.clone()), Term::int(-1))])]);
    let bar = |u: &Term| bar(u, &zbar);
    Some(match u {
        Term::Sym(_) => u.clone(),
        Term::Add(v) => add(v.iter().map(go).collect::<Option<_>>()?),
        Term::Mul(v) => mul(v.iter().map(go).collect::<Option<_>>()?),
        Term::Pow(b, e) => match (e.as_rat().and_then(num::as_int), &**b) {
            (Some(k), Term::Fn(Func::Abs, a)) if a.len() == 1 && (k.clone() % Int::from(2)) == Int::ZERO => {
                let p = go(&a[0])?;
                pow(mul(vec![p.clone(), bar(&p)?]), Term::Num(Rat::from(k / Int::from(2))))
            }
            (Some(_), b) => pow(go(b)?, (**e).clone()),
            (None, b) if super::term::is_positive_number(b) => pow(b.clone(), go(e)?),
            _ => return None,
        },
        Term::Fn(f, a) if a.len() == 1 => {
            let p = go(&a[0])?;
            match f {
                Func::Conj => bar(&p)?,
                Func::Re => mul(vec![Term::rat(1, 2), add(vec![p.clone(), bar(&p)?])]),
                Func::Im => mul(vec![Term::rat(-1, 2), i(), sub(p.clone(), bar(&p)?)]),
                Func::Abs | Func::Arg | Func::Ln => return None,
                f => call(*f, vec![p]),
            }
        }
        _ => return None,
    })
}

/// 閉じた経路の、有理型の中身の積分（留数）。閉じていないか、有理型でなければ None
fn closed(c: &mut Converter, legs: &[Leg], f: &Term, over: &Expr, conds: &[Expr]) -> Result<Option<Term>, Stop> {
    if !residue::meromorphic(f, COMPLEX_VAR) {
        // 円の上では、z̄ を z の式に直してから
        let Some((center, rad, n)) = (if let [one] = legs { turns(one) } else { None }) else { return Ok(None) };
        let Some(g) = on_circle(f, &center, &rad).filter(|g| residue::meromorphic(g, COMPLEX_VAR)) else { return Ok(None) };
        return residue::around(&g, COMPLEX_VAR, &center, &rad).map(|v| Some(mul(vec![Term::int(n), v])));
    }
    for (k, leg) in legs.iter().enumerate() {
        let next = &legs[(k + 1) % legs.len()];
        if !vanishes(&sub(leg.at(&leg.b)?, next.at(&next.a)?)) {
            return Ok(None);
        }
    }
    if let [one] = legs {
        if let Some((center, rad, n)) = turns(one) {
            return residue::around(f, COMPLEX_VAR, &center, &rad).map(|v| Some(mul(vec![Term::int(n), v])));
        }
    }
    let path = c.numeric_path(over, conds).ok_or_else(|| nf("経路を数でたどれません"))?;
    residue::traced(c, &path, f).map(Some)
}

/// 円の上の弧長の積分 $\oint_{\lvert z-c\rvert=r}f\,\lvert dz\rvert$。円の上では $\lvert dz\rvert=\frac{r\,dz}{i(z-c)}$（反時計回り）なので、留数で。
/// 長さは回る向きに依らないので、時計回りの経路は符号を戻す
fn around_by_length(legs: &[Leg], f: &Term) -> Result<Option<Term>, Stop> {
    let Some((center, rad, n)) = (if let [one] = legs { turns(one) } else { None }) else { return Ok(None) };
    let Some(g) = on_circle(f, &center, &rad) else { return Ok(None) };
    let turned = mul(vec![g, rad.clone(), pow(mul(vec![i(), sub(Term::Sym(COMPLEX_VAR.into()), center.clone())]), Term::int(-1))]);
    let (top, bottom) = one_fraction(&turned);
    let turned = mul(vec![top, pow(bottom, Term::int(-1))]);
    if !residue::meromorphic(&turned, COMPLEX_VAR) {
        return Ok(None);
    }

    residue::around(&turned, COMPLEX_VAR, &center, &rad).map(|v| Some(mul(vec![Term::int(n.abs()), v])))
}

/// $z$ の式を、分子と分母に（$\bigl(\frac4z-1\bigr)^{-1}=\frac z{4-z}$。分母の極を、因数ごとの多項式の根で求めるため、積は開かない）
fn one_fraction(u: &Term) -> (Term, Term) {
    if !has(u, COMPLEX_VAR) {
        return (u.clone(), Term::one());
    }
    match u {
        Term::Mul(v) => {
            let (top, bottom): (Vec<Term>, Vec<Term>) = v.iter().map(one_fraction).unzip();
            (mul(top), mul(bottom))
        }
        Term::Pow(b, e) => match e.as_rat().and_then(num::as_int) {
            Some(k) => {
                let (top, bottom) = one_fraction(b);
                let size = Term::Num(Rat::from(if k < Int::ZERO { -k.clone() } else { k.clone() }));
                let (top, bottom) = (pow(top, size.clone()), pow(bottom, size));
                if k < Int::ZERO { (bottom, top) } else { (top, bottom) }
            }
            None => (u.clone(), Term::one()),
        },
        Term::Add(v) => {
            let (top, bottom) = v
                .iter()
                .map(one_fraction)
                .reduce(|(a, b), (c, d)| {
                    if b == d {
                        return (super::commands::expand(&add(vec![a, c])), b);
                    }
                    (super::commands::expand(&add(vec![mul(vec![a, d.clone()]), mul(vec![c, b.clone()])])), mul(vec![b, d]))
                })
                .unwrap_or_else(|| (Term::zero(), Term::one()));
            (monic_line(&top).unwrap_or(top), bottom)
        }
        u => (u.clone(), Term::one()),
    }
}

/// $z$ の 1 次式 $az+b$（$a$ は実数でない）を $a(z+\frac ba)$ に。割り算は、$a$ の共役を掛けて済ませる
fn monic_line(u: &Term) -> Option<Term> {
    let z = Term::Sym(COMPLEX_VAR.into());
    let slope = super::commands::expand(&diff::diff(u, COMPLEX_VAR).ok()?);
    if has(&slope, COMPLEX_VAR) || !super::term::has_i(&slope) {
        return None;
    }
    let bar = conjugate(&slope)?;
    let size = super::commands::expand(&mul(vec![slope.clone(), bar.clone()]));
    let shift = super::commands::expand(&div(super::commands::expand(&mul(vec![diff::subst(u, COMPLEX_VAR, &Term::zero()), bar])), size));
    Some(mul(vec![slope, add(vec![z, shift])]))
}

/// $z$ の整関数（多項式と $e^u$・$\sin u$・$\cos u$・$\sinh u$・$\cosh u$ の組み合わせ）か
fn entire(u: &Term, z: &str) -> bool {
    if !has(u, z) {
        return true;
    }
    match u {
        Term::Sym(_) => true,
        Term::Add(v) | Term::Mul(v) => v.iter().all(|a| entire(a, z)),
        Term::Pow(b, e) if has(e, z) => super::term::is_positive_number(b) && entire(e, z),
        Term::Pow(b, e) => e.as_rat().and_then(num::as_int).is_some_and(|k| k > Int::ZERO) && entire(b, z),
        Term::Fn(Func::Exp | Func::Sin | Func::Cos | Func::Sinh | Func::Cosh, a) => a.len() == 1 && entire(&a[0], z),
        _ => false,
    }
}

/// 整関数の積分 $F(\text{終点})-F(\text{始点})$。原始関数も整関数の形のときだけ
fn primitive(f: &Term, legs: &[Leg]) -> Result<Option<Term>, Stop> {
    let z = COMPLEX_VAR;
    if !entire(f, z) || legs.windows(2).any(|w| !matches!((w[0].at(&w[0].b), w[1].at(&w[1].a)), (Ok(a), Ok(b)) if vanishes(&sub(a.clone(), b.clone())))) {
        return Ok(None);
    }
    let (Some(first), Some(last)) = (legs.first(), legs.last()) else { return Ok(None) };
    let Some(g) = super::integrate::antiderivative(f, z)?.filter(|g| entire(g, z)) else { return Ok(None) };
    if !matches!(super::zero_test::derivative_is(&g, f, z), super::zero_test::Verdict::Zero) {
        return Ok(None);
    }
    Ok(Some(sub(put(&g, z, &last.at(&last.b)?)?, put(&g, z, &first.at(&first.a)?)?)))
}

/// 実部と虚部の定積分
fn halves(g: &Term, leg: &Leg) -> Result<Option<Term>, Stop> {
    let (re, im) = if let Some(parts) = residue::rational_parts(g, T) {
        parts
    } else {
        let Some(bar) = conjugate(g) else { return Ok(None) };
        (super::commands::expand(&mul(vec![Term::rat(1, 2), add(vec![g.clone(), bar.clone()])])), super::commands::expand(&mul(vec![Term::rat(-1, 2), i(), sub(g.clone(), bar)])))
    };
    if super::term::has_i(&re) || super::term::has_i(&im) {
        return Ok(None);
    }
    let asm = assume::Assumptions::new().with(T, assume::Props::REAL);
    let (a, b) = (Point::Finite(leg.a.clone()), Point::Finite(leg.b.clone()));
    let one = |u: &Term| if u.is_zero() { Ok(Term::zero()) } else { super::definite::definite(u, T, &a, &b, &asm) };
    match (one(&re), one(&im)) {
        (Ok(x), Ok(y)) if x.is_number() && y.is_number() => Ok(Some(add(vec![x, mul(vec![i(), y])]))),
        (Err(Stop::TimeUp), _) | (_, Err(Stop::TimeUp)) => Err(Stop::TimeUp),
        _ => Ok(None),
    }
}

/// 複素平面の経路の上の積分か（印 `{d_z}`・`{absd_z}` が 1 つだけの `@intset`）。長さ $\lvert dz\rvert$ なら Some(true)
pub(crate) fn mark(args: &[Expr]) -> Option<bool> {
    let marks: Vec<&str> = args.iter().filter_map(|a| if let Expr::Op { op, .. } = a { op.strip_prefix("mode:") } else { None }).collect();
    match marks[..] {
        ["d_z"] => Some(false),
        ["absd_z"] => Some(true),
        _ => None,
    }
}

/// `@intset(点, 条件…; {d_z}) f` の値。複素平面の経路の書き方でなければ None
pub(crate) fn value(c: &mut Converter, args: &[Expr]) -> Result<Option<Term>, Stop> {
    let Some(length) = mark(args) else { return Ok(None) };
    let ([over, conds @ ..], Some(body)) = (&args[..args.len() - 1], args.last()) else { return Ok(None) };
    let conds: Vec<Expr> = conds.iter().filter(|a| !matches!(a, Expr::Op { op, .. } if op.starts_with("mode:"))).cloned().collect();
    along(c, over, &conds, length, body)
}

/// 端が複素数の積分 $\int_p^qf(z)\,dz$（線分）
pub(crate) fn segment(c: &mut Converter, var: &str, p: &Term, q: &Term, body: &Expr) -> Result<Option<Term>, Stop> {
    let f = c.integrand(var, body)?;
    let f = if var == COMPLEX_VAR { f } else { diff::subst(&f, var, &Term::Sym(COMPLEX_VAR.into())) };
    let leg = Leg::segment(p, q);
    c.analytic = true;
    let leg = std::slice::from_ref(&leg);
    match over_legs(&f, leg, false, true)? {
        None => match primitive(&f, leg)? {
            None => over_legs(&f, leg, false, false),
            v => Ok(v),
        },
        v => Ok(v),
    }
}

/// 片ごとの積分の和。`simple` なら、項ごとの原始関数で決まるときだけ
fn over_legs(f: &Term, legs: &[Leg], length: bool, simple: bool) -> Result<Option<Term>, Stop> {
    let mut sum = Vec::new();
    // 偏角・対数は、原点のまわりを回る 1 つの円弧の上だけ（続けた値は、始めの点から決まる）
    let turned = |want: Func| residue::has_fn(f, want);
    let pieces: Vec<(Leg, Option<Turn>)> = match legs {
        [one] if turned(Func::Arg) || turned(Func::Ln) => match turning(one) {
            Some(v) => v.into_iter().map(|(l, t)| (l, Some(t))).collect(),
            None => vec![(one.clone(), None)],
        },
        _ => legs.iter().map(|l| (l.clone(), None)).collect(),
    };
    for (leg, turn) in &pieces {
        let slope = diff::diff(&leg.gamma, T)?;
        let slope = if length { size(&slope, leg) } else { Some(slope) };
        let Some(g) = slope.zip(Pull { z: COMPLEX_VAR, leg, turn: turn.as_ref() }.of(f)).map(|(d, g)| mul(vec![g, d])) else { return Ok(None) };
        if g.has_division_by_zero() {
            return Err(nf("経路の上に特異点があります"));
        }
        let v = match moments(&g, leg)? {
            None if !simple => halves(&g, leg)?,
            v => v,
        };
        let Some(v) = v else { return Ok(None) };
        sum.push(v);
    }
    Ok(Some(add(sum)))
}

fn along(c: &mut Converter, over: &Expr, conds: &[Expr], length: bool, body: &Expr) -> Result<Option<Term>, Stop> {
    let legs = match route(c, over, conds)? {
        Some(Route::Legs(legs)) => legs,
        Some(Route::Conditions(conds)) => {
            let z = Expr::Var(COMPLEX_VAR.into());
            return match along(c, &z, &conds, length, body)? {
                None if !length => residue::curve(c, &conds, body).map(Some),
                v => Ok(v),
            };
        }
        None => return Ok(None),
    };
    // 主値と書いた Log は、続ける ln と分ける
    let body = &crate::contour::principal::opened_within(body, c.context().0);
    let f = c.integrand(COMPLEX_VAR, body)?;
    let known = diff::subst(&f, COMPLEX_VAR, &Term::int(2)).is_number();
    if !known || legs.iter().any(|l| !(l.a.is_number() && l.b.is_number())) {
        return Err(nf("経路の積分の中身に、決まっていない文字があります"));
    }
    c.analytic = true;
    // 項ごとの原始関数で決まるなら、それで
    if let Some(v) = over_legs(&f, &legs, length, true)? {
        return Ok(Some(v));
    }
    if !length {
        if let Some(v) = closed(c, &legs, &f, over, conds)? {
            return Ok(Some(v));
        }
        if let Some(v) = primitive(&f, &legs)? {
            return Ok(Some(v));
        }
    }
    if length {
        if let Some(v) = around_by_length(&legs, &f)? {
            return Ok(Some(v));
        }
    }
    match over_legs(&f, &legs, length, false)? {
        Some(v) => Ok(Some(v)),
        None => Err(nf("この経路の複素積分はまだ厳密に計算できません（中身が、項ごとに積分できる形でも、留数で決まる形でもない）")),
    }
}
