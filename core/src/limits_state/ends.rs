//! 端の近くの振る舞いを、式の極限で調べる。
//!
//! - [`limit_state`]: 極限の状態。左右・振動・$\pm\infty$ を分ける
//! - [`tail`]: 積分 $\int^{p}f\,dx$ が端 $p$ で収束するか、どちら向きに発散するか。端を $u\to+\infty$ に写した中身 $g(u)$ を
//!   $\frac1u$・$\frac1{u\ln u}$・$\frac1{u^{1+\varepsilon}}$ と比べる（比の極限を式で求める）
//! - 振動は、行き先の違う部分列を 2 つ見せられたときだけ言う（[`wobbles`]・[`classes`]）

use super::State;
use crate::exact::assume::{self, Assumptions, Props};
use crate::exact::diff::subst;
use crate::exact::integrate::has;
use crate::exact::limit::{limit, Lim, Point};
use crate::exact::num::{self, Rat};
use crate::exact::term::{add, call, div, mul, neg, pow, Atom, Term};
use crate::exact::Stop;
use crate::functions::Func;

fn nf(m: &str) -> Stop {
    Stop::NotFound(m.to_string())
}

pub(crate) fn of_lim(l: Lim) -> State {
    match l {
        Lim::Value(t) => State::Value(t),
        Lim::PlusInf => State::Infinite(true),
        Lim::MinusInf => State::Infinite(false),
    }
}

/// $p$ へ近づく `x` を、$+\infty$ へ行く同じ名前の変数の式に（$p\pm\frac1u$・$-u$）
fn mover(x: &str, p: &Point, side: i32) -> Term {
    let u = Term::Sym(x.to_string());
    match p {
        Point::PlusInf => u,
        Point::MinusInf => neg(u),
        Point::Finite(c) => add(vec![c.clone(), mul(vec![Term::int(i64::from(side)), pow(u, Term::int(-1))])]),
    }
}

/// 極限の状態。`side` は 0（両側）・1（右から）・−1（左から）、`sequence` は番号の列
pub(crate) fn limit_state(t: &Term, x: &str, p: &Point, side: i32, sequence: bool) -> Result<State, Stop> {
    let whole = match limit(t, x, p, side) {
        Ok(l) => return Ok(of_lim(l)),
        Err(Stop::TimeUp) => return Err(Stop::TimeUp),
        Err(e) => e,
    };
    if sequence {
        if crate::exact::dense::wanders(t, x) {
            return Ok(State::Oscillates);
        }
        return classes(t, x).ok_or(match whole {
            Stop::NotExist(_) => nf("関数の極限は無いが、番号の列の極限は分かりません"),
            e => e,
        });
    }
    if let (Point::Finite(_), 0) = (p, side) {
        let (r, l) = (limit_state(t, x, p, 1, false)?, limit_state(t, x, p, -1, false)?);
        if r == State::Oscillates || l == State::Oscillates {
            return Ok(State::Oscillates);
        }
        return match super::same(&l, &r) {
            Some(true) => Ok(r),
            Some(false) => Ok(State::Sides(Box::new(l), Box::new(r))),
            None => Err(whole),
        };
    }
    if matches!(whole, Stop::NotExist(_)) || wobbles(t, x, p, if side == 0 { 1 } else { side }) {
        return Ok(State::Oscillates);
    }
    Err(whole)
}

/// 番号の列の極限を、番号を $n=pm+r$ の類に分けて求める。有限個の類で全部の番号を覆うので、類ごとの行き先が全部同じなら、それが極限、
/// 違うものがあれば振動。どれかの類で決まらなければ None
fn classes(t: &Term, n: &str) -> Option<State> {
    let natural = Assumptions::new().with(n, Props::NATURAL);
    'period: for p in [2i64, 3, 4, 6] {
        let mut seen: Vec<State> = Vec::new();
        for r in 0..p {
            let at = add(vec![mul(vec![Term::int(p), Term::Sym(n.to_string())]), Term::int(r)]);
            let part = plain_signs(&crate::exact::commands::expand(&subst(t, n, &at)), n, &natural);
            let part = assume::refine(&crate::exact::commands::expand(&part), &natural);
            match limit(&part, n, &Point::PlusInf, 0) {
                Ok(l) => seen.push(of_lim(l)),
                Err(_) => continue 'period,
            }
        }
        let first = seen.first()?.clone();
        let same: Vec<Option<bool>> = seen[1..].iter().map(|s| super::same(&first, s)).collect();
        if same.contains(&Some(false)) {
            return Some(State::Oscillates);
        }
        if same.iter().all(|s| *s == Some(true)) {
            return Some(first);
        }
    }
    None
}

/// $0^{n+1}$ を 0 に（番号 `from` から先の全部で、肩が正のものだけ）
pub(crate) fn no_zero_powers(t: &Term, n: &str, from: i64) -> Term {
    let go = |v: &[Term]| v.iter().map(|y| no_zero_powers(y, n, from)).collect::<Vec<_>>();
    match t {
        Term::Add(v) => add(go(v)),
        Term::Mul(v) => mul(go(v)),
        Term::Fn(f, a) => call(*f, go(a)),
        Term::Pow(b, e) if b.is_zero() && has(e, n) => {
            let up = crate::exact::diff::diff(e, n).is_ok_and(|d| d.as_rat().is_some_and(|q| num::sign(q) > 0));
            let first = subst(e, n, &Term::int(from));
            if up && first.as_rat().is_some_and(|q| num::sign(q) > 0) { Term::zero() } else { t.clone() }
        }
        _ => t.clone(),
    }
}

/// 番号の大きい所だけを見る式に: $0^{n+1}$ は 0
pub(crate) fn far_terms(t: &Term, n: &str) -> Term {
    let natural = Assumptions::new().with(n, Props::NATURAL);
    crate::exact::commands::expand(&plain_signs(t, n, &natural))
}

/// 負の数・0 の、番号のべきを開く: $(-2)^{2n+1}=-2\cdot4^n$ の形に（肩は $an+b$、$a$ は偶数）、$0^{an+b}=0$（$a>0$）
fn plain_signs(t: &Term, n: &str, natural: &Assumptions) -> Term {
    let go = |v: &[Term]| v.iter().map(|y| plain_signs(y, n, natural)).collect::<Vec<_>>();
    match t {
        Term::Add(v) => add(go(v)),
        Term::Mul(v) => mul(go(v)),
        Term::Fn(f, a) => call(*f, go(a)),
        Term::Pow(b, e) if has(e, n) && !has(b, n) => {
            let whole = |t: &Term| t.as_rat().and_then(num::as_int).and_then(|k| i64::try_from(&k).ok());
            let slope = crate::exact::diff::diff(e, n).ok().as_ref().and_then(whole);
            let start = whole(&subst(e, n, &Term::zero()));
            match (slope, start) {
                (Some(a), Some(_)) if a > 0 && b.is_zero() => Term::zero(),
                (Some(a), Some(c)) if a % 2 == 0 && b.as_rat().is_some_and(|q| num::sign(q) < 0) => {
                    let size = neg((**b).clone());
                    let per = pow(size.clone(), Term::int(a));
                    let turned = mul(vec![pow(size, Term::int(c)), pow(per, Term::Sym(n.to_string()))]);
                    if c % 2 == 0 { turned } else { neg(turned) }
                }
                _ => t.clone(),
            }
        }
        _ => t.clone(),
    }
}

/// $\sin$・$\cos$ の中身（`x` を含むもの）を集める
fn waves(t: &Term, x: &str, out: &mut Vec<Term>) {
    match t {
        Term::Fn(f, a) => {
            if matches!(f, Func::Sin | Func::Cos) && a.len() == 1 && has(&a[0], x) && !out.contains(&a[0]) {
                out.push(a[0].clone());
            }
            a.iter().for_each(|y| waves(y, x, out));
        }
        Term::Add(v) | Term::Mul(v) => v.iter().for_each(|y| waves(y, x, out)),
        Term::Pow(b, e) => {
            waves(b, x, out);
            waves(e, x, out);
        }
        _ => {}
    }
}

/// 波の中身を決まった角に、残りの `x` を遠くへ行く点に置き換える
fn at_phase(t: &Term, x: &str, angle: &dyn Fn(&Term) -> Option<Term>, far: &Term) -> Term {
    let go = |v: &[Term]| v.iter().map(|y| at_phase(y, x, angle, far)).collect::<Vec<_>>();
    match t {
        Term::Sym(s) if s == x => far.clone(),
        Term::Fn(f @ (Func::Sin | Func::Cos), a) if a.len() == 1 && has(&a[0], x) => match angle(&a[0]) {
            Some(p) => call(*f, vec![p]),
            None => call(*f, go(a)),
        },
        Term::Fn(f, a) => call(*f, go(a)),
        Term::Add(v) => add(go(v)),
        Term::Mul(v) => mul(go(v)),
        Term::Pow(b, e) => pow(at_phase(b, x, angle, far), at_phase(e, x, angle, far)),
        _ => t.clone(),
    }
}

/// 端の近くで振動するか: 波の中身がどれも $\omega_iu+\varphi_i$（$\omega_i$ の比は有理数）なら、周期ごとに同じ角の点の列
/// $u_m=\frac{2\pi Lm+\theta}\omega$ の上の極限を、角 $\theta$ を変えて比べる。違う行き先が 2 つ見つかれば真
fn wobbles(t: &Term, x: &str, p: &Point, side: i32) -> bool {
    let g = subst(t, x, &mover(x, p, side));
    let mut args = Vec::new();
    waves(&g, x, &mut args);
    let slope = |a: &Term| {
        let open = crate::exact::commands::expand(a);
        let d = crate::exact::diff::diff(&open, x).ok()?;
        (!has(&d, x) && d.is_number() && !d.is_zero()).then_some(d)
    };
    let Some(slopes) = args.iter().map(slope).collect::<Option<Vec<_>>>() else { return false };
    let Some(first) = slopes.first().cloned() else { return false };
    let base = if super::apart(&first) == Some(true) { first } else { neg(first) };
    let Some(ratios) = slopes.iter().map(|s| div(s.clone(), base.clone()).as_rat().cloned()).collect::<Option<Vec<Rat>>>() else { return false };
    let turns = ratios.iter().fold(num::Int::ONE, |l, q| num::lcm(&l, &num::Int::from(q.denominator().clone())));
    let turns = Term::Num(Rat::from(turns));
    let pi = Term::Atom(Atom::Pi);
    let mut seen: Vec<State> = Vec::new();
    for (n, d) in [(1i64, 2u64), (3, 2), (0, 1), (1, 1), (1, 3), (5, 4)] {
        let theta = mul(vec![Term::rat(n, d), turns.clone(), pi.clone()]);
        let angle = |a: &Term| {
            let k = args.iter().position(|b| b == a)?;
            let rest = subst(&crate::exact::commands::expand(a), x, &Term::zero());
            Some(add(vec![mul(vec![Term::Num(ratios[k].clone()), theta.clone()]), rest]))
        };
        let far = div(add(vec![mul(vec![Term::int(2), pi.clone(), turns.clone(), Term::Sym(x.to_string())]), theta.clone()]), base.clone());
        let Ok(l) = limit(&at_phase(&g, x, &angle, &far), x, &Point::PlusInf, 0) else { continue };
        let s = of_lim(l);
        if seen.iter().any(|o| super::same(o, &s) == Some(false)) {
            return true;
        }
        seen.push(s);
    }
    false
}

/// 符号の入れ替わる級数 $\sum(-1)^nb(n)$（$b$ は $r^n$ と番号の式の積）: $\lvert b\rvert$ が遠くで単調なら、0 に近づくとき収束（ライプニッツ）、
/// 近づかなければ振動（1 つおきの部分和が、反対の向きに動くか、違う値に近づく）。当てはまらなければ None
pub(crate) fn alternating(t: &Term, n: &str) -> Option<bool> {
    let (c, r, rest) = crate::exact::infinite_sum::split_geometric(t, n);
    let r = r.as_rat().filter(|r| num::sign(r) < 0)?.clone();
    if !c.is_number() || c.is_zero() {
        return None;
    }
    let u = Term::Sym(n.to_string());
    let size = mul(vec![rest, pow(Term::Num(-r), u.clone())]);
    let far = |t: &Term| limit(t, n, &Point::PlusInf, 0).ok();
    // 単調: 導関数の符号が、遠くで決まる
    let slope = crate::exact::diff::diff(&size, n).ok()?;
    let nonzero = |l: Lim| match l {
        Lim::Value(v) => super::apart(&v).is_some(),
        _ => true,
    };
    let steady = [
        div(mul(vec![u.clone(), slope.clone()]), size.clone()),
        mul(vec![slope.clone(), pow(u.clone(), Term::int(2))]),
        mul(vec![slope, pow(u, Term::int(3))]),
    ];
    if !steady.iter().any(|t| far(t).is_some_and(nonzero)) {
        return None;
    }
    match far(&size)? {
        Lim::Value(v) if v.is_zero() => Some(true),
        Lim::Value(v) => super::apart(&v).map(|_| false),
        _ => Some(false),
    }
}

/// 積分の端の様子
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Tail {
    Converges,
    /// 発散。真なら $+\infty$ の向き（左から右へ積んだときの符号）
    Diverges(bool),
}

/// 調べる $\varepsilon$（$u^{1+\varepsilon}g(u)$ が有限の値に近づけば収束）
const MARGINS: [(i64, u64); 5] = [(1, 1), (1, 2), (1, 10), (1, 100), (1, 1000)];

/// $\int f\,dx$ の、端 `p`（`side` は区間の側。下の端なら 1、上の端なら −1）の様子
pub(crate) fn tail(f: &Term, x: &str, p: &Point, side: i32) -> Result<Tail, Stop> {
    let u = Term::Sym(x.to_string());
    let mut g = vec![subst(f, x, &mover(x, p, side))];
    if matches!(p, Point::Finite(_)) {
        g.push(pow(u, Term::int(-2)));
    }
    converges(&mul(g), x)
}

/// $\int^\infty g\,du$（$\sum g(n)$ も）が収束するか
pub(crate) fn converges(g: &Term, x: &str) -> Result<Tail, Stop> {
    let u = Term::Sym(x.to_string());
    let times = |w: Vec<Term>| limit(&mul([vec![g.clone()], w].concat()), x, &Point::PlusInf, 0);
    let unclear = || nf("端の近くの振る舞いが、式では分かりません");
    for w in [vec![u.clone()], vec![u.clone(), call(Func::Ln, vec![u.clone()])]] {
        match times(w) {
            Ok(Lim::PlusInf) => return Ok(Tail::Diverges(true)),
            Ok(Lim::MinusInf) => return Ok(Tail::Diverges(false)),
            Ok(Lim::Value(c)) if !c.is_zero() => {
                return match super::apart(&c) {
                    Some(up) if crate::exact::term::is_real_number(&c) => Ok(Tail::Diverges(up)),
                    _ => Err(unclear()),
                }
            }
            Err(Stop::TimeUp) => return Err(Stop::TimeUp),
            _ => {}
        }
    }
    for (n, d) in MARGINS {
        match times(vec![pow(u.clone(), Term::rat(n + d as i64, d))]) {
            Ok(Lim::Value(_)) => return Ok(Tail::Converges),
            Err(Stop::TimeUp) => return Err(Stop::TimeUp),
            _ => {}
        }
    }
    // $\frac1{u(\ln u)^{1+\varepsilon}}$ との比べ
    for (n, d) in [(1i64, 1u64), (1, 2), (1, 10)] {
        match times(vec![u.clone(), pow(call(Func::Ln, vec![u.clone()]), Term::rat(n + d as i64, d))]) {
            Ok(Lim::Value(_)) => return Ok(Tail::Converges),
            Err(Stop::TimeUp) => return Err(Stop::TimeUp),
            _ => {}
        }
    }
    Err(unclear())
}
