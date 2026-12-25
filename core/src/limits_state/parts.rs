//! 積分の近づけ方の約束: 広義積分（端ごとに別々に近づける）・コーシーの主値（両側を同じ幅で）・アダマールの有限部分（書いたときだけ）。
//!
//! どれも、区間を特異点と折れ目で分け（[`crate::exact::definite::cuts`]）、分けた区間ごとの原始関数 $G$ の端の様子だけで決める:
//!
//! - 広義積分: 端ごとの $\pm\lim G$ を、状態として足す（[`improper`]）。原始関数が無い・極限が求まらない端は、中身の大きさで調べる（[`super::ends::tail`]）
//! - 主値: 中の特異点 $c$ は $\lim_{h\downarrow0}(G_-(c-h)-G_+(c+h))$、$(-\infty,\infty)$ は $\lim_{R\to\infty}(G(R)-G(-R))$（[`principal`]）
//! - 有限部分: 端のそばの $G$ を $h$ のべきと $\ln h$ で展開して、$h^0(\ln h)^0$ の係数を残す（[`finite_part`]）

use super::ends::{self, Tail};
use super::State;
use crate::exact::assume::{refine, Assumptions, Props};
use crate::exact::definite::{self, Cuts, Piece};
use crate::exact::limit::Point;
use crate::exact::num::Rat;
use crate::exact::series::{expand, Map, LOG_H};
use crate::exact::term::{add, neg, sub, Term};
use crate::exact::Stop;

fn nf(m: &str) -> Stop {
    Stop::NotFound(m.to_string())
}

/// 区間の端 1 つの寄与（積んだ符号つき）。`side` は下の端なら 1、上の端なら −1
fn edge(piece: Result<&Piece, &Stop>, f: &Term, x: &str, at: &(Point, bool), side: i32, other: &Point) -> Result<State, Stop> {
    let signed = |s: State| if side > 0 { s.negated() } else { s };
    // 中身の大きさの比べ。原始関数で「発散する」と出たときも、これと食い違えば答えない
    let by_size = || -> Result<State, Stop> {
        Ok(match ends::tail(f, x, &at.0, side)? {
            Tail::Converges => State::Finite,
            Tail::Diverges(up) => State::Infinite(up),
        })
    };
    if !at.1 && matches!(at.0, Point::Finite(_)) && piece.is_err() {
        return Ok(State::Finite);
    }
    let Ok(p) = piece else { return by_size() };
    match definite::end_value(&p.anti, x, &at.0, side, at.1, other) {
        Ok(t) => Ok(signed(State::Value(t))),
        Err(Stop::TimeUp) => Err(Stop::TimeUp),
        Err(Stop::NotExist(_)) => {
            let s = signed(ends::limit_state(&p.anti, x, &at.0, side, false)?);
            match (&s, by_size()) {
                (State::Infinite(_), Ok(t)) if t != s => Err(nf("発散の向きを、2 つの道で確かめられません")),
                _ => Ok(s),
            }
        }
        Err(e) => match ends::limit_state(&p.anti, x, &at.0, side, false) {
            Ok(State::Oscillates) => Ok(State::Oscillates),
            Err(Stop::TimeUp) => Err(Stop::TimeUp),
            _ => by_size().map_err(|_| e),
        },
    }
}

/// 広義積分 $\int_a^bf\,dx$（$a<b$、端は実数か ±∞）の状態
pub(crate) fn improper(f: &Term, x: &str, a: &Point, b: &Point, asm: &Assumptions) -> Result<State, Stop> {
    match by_pieces(f, x, a, b, asm) {
        // 折れ目が限りなくある |sin x| などは、周期ごとにまとめて
        Err(e @ Stop::NotFound(_)) => match super::waves::improper(f, x, a, b, asm) {
            Ok(s) => Ok(s),
            Err(Stop::TimeUp) => Err(Stop::TimeUp),
            Err(_) => Err(e),
        },
        s => s,
    }
}

fn by_pieces(f: &Term, x: &str, a: &Point, b: &Point, asm: &Assumptions) -> Result<State, Stop> {
    let cuts = definite::cuts(f, x, a, b)?;
    let mut total = State::Value(Term::zero());
    for w in cuts.points.windows(2) {
        let g = definite::integrand_between(f, x, &w[0], &w[1], &cuts);
        match definite::pieces(&g, x, &w[0], &w[1], &cuts, asm) {
            Ok(ps) => {
                for p in &ps {
                    total = total.plus(edge(Ok(p), &g, x, &p.a, 1, &p.b.0)?).plus(edge(Ok(p), &g, x, &p.b, -1, &p.a.0)?);
                }
            }
            Err(Stop::TimeUp) => return Err(Stop::TimeUp),
            Err(e) => {
                let [lo, hi] = [&w[0], &w[1]].map(|c| (c.at.clone(), c.singular));
                total = total.plus(edge(Err(&e), &g, x, &lo, 1, &hi.0)?).plus(edge(Err(&e), &g, x, &hi, -1, &lo.0)?);
            }
        }
    }
    Ok(total)
}

/// $x\to\frac1x$ で符号だけが変わるか（$f(x)+\frac{f(1/x)}{x^2}=0$。収束する $\int_0^\infty f\,dx$ は 0）
pub(crate) fn folds_to_zero(f: &Term, x: &str) -> bool {
    use crate::exact::term::{mul, pow};
    let u = Term::Sym(x.to_string());
    let turned = mul(vec![at(f, x, pow(u.clone(), Term::int(-1))), pow(u, Term::int(-2))]);
    let positive = Assumptions::new().with(x, Props::POSITIVE);
    let sum = add(vec![f.clone(), crate::exact::assume::expand_log(&refine(&turned, &positive), &positive)]);
    sum.is_zero() || crate::exact::zero_test::is_zero(&sum, x) == crate::exact::zero_test::Verdict::Zero
}

/// 分けた区間の全部の原始関数（主値・有限部分は、これが要る）
fn all_pieces(f: &Term, x: &str, cuts: &Cuts, asm: &Assumptions) -> Result<Vec<Piece>, Stop> {
    let mut out = Vec::new();
    for w in cuts.points.windows(2) {
        let g = definite::integrand_between(f, x, &w[0], &w[1], cuts);
        out.extend(definite::pieces(&g, x, &w[0], &w[1], cuts, asm)?);
    }
    Ok(out)
}

fn at(g: &Term, x: &str, v: Term) -> Term {
    crate::exact::diff::subst(g, x, &v)
}

/// コーシーの主値
pub(crate) fn principal(f: &Term, x: &str, a: &Point, b: &Point, asm: &Assumptions) -> Result<State, Stop> {
    let cuts = definite::cuts(f, x, a, b)?;
    let ps = all_pieces(f, x, &cuts, asm)?;
    let (Some(first), Some(last)) = (ps.first(), ps.last()) else { return Ok(State::Value(Term::zero())) };
    let h = Term::Sym(x.to_string());
    let zero = Point::Finite(Term::zero());
    let mut total = State::Value(Term::zero());
    for w in ps.windows(2) {
        let Point::Finite(c) = &w[0].b.0 else { return Err(nf("主値の分ける点が決まりません")) };
        let gap = sub(at(&w[0].anti, x, sub(c.clone(), h.clone())), at(&w[1].anti, x, add(vec![c.clone(), h.clone()])));
        // h は正
        let gap = refine(&gap, &Assumptions::new().with(x, Props::POSITIVE));
        total = total.plus(ends::limit_state(&gap, x, &zero, 1, false)?);
    }
    if let (Point::MinusInf, Point::PlusInf) = (a, b) {
        let gap = sub(last.anti.clone(), at(&first.anti, x, neg(h)));
        let gap = refine(&gap, &Assumptions::new().with(x, Props::POSITIVE));
        return Ok(total.plus(ends::limit_state(&gap, x, &Point::PlusInf, 0, false)?));
    }
    let g = |p: &Piece| p.f.clone();
    Ok(total.plus(edge(Ok(first), &g(first), x, &first.a, 1, &first.b.0)?).plus(edge(Ok(last), &g(last), x, &last.b, -1, &last.a.0)?))
}

/// 端のそばの $G$ の展開の、$h^0(\ln h)^0$ の係数
fn constant_term(g: &Term, x: &str, p: &(Point, bool), side: i32, other: &Point) -> Result<Term, Stop> {
    if let (Point::Finite(_), false) = (&p.0, p.1) {
        return definite::end_value(g, x, &p.0, side, false, other);
    }
    let map = match &p.0 {
        Point::Finite(c) => Map::Finite(c.clone(), side),
        Point::PlusInf => Map::Infinite(1),
        Point::MinusInf => Map::Infinite(-1),
    };
    let refuse = || nf("端の近くの大きさが、べきと対数の和の形ではないので、有限部分を決められません");
    let s = match expand(g, x, &map, &Rat::from(crate::exact::num::Int::from(4))) {
        Ok(s) => s,
        Err(Stop::TimeUp) => return Err(Stop::TimeUp),
        Err(_) => return Err(refuse()),
    };
    if s.order <= Rat::ZERO {
        return Err(refuse());
    }
    let c = s.terms.iter().find(|(e, _)| *e == Rat::ZERO).map_or_else(Term::zero, |(_, c)| c.clone());
    let c = crate::exact::diff::subst(&crate::exact::commands::expand(&c), LOG_H, &Term::zero());
    if !c.is_number() || c.has_division_by_zero() {
        return Err(refuse());
    }
    Ok(c)
}

/// アダマールの有限部分 $\mathrm{f.p.}\int_a^bf\,dx$
pub(crate) fn finite_part(f: &Term, x: &str, a: &Point, b: &Point, asm: &Assumptions) -> Result<State, Stop> {
    let cuts = definite::cuts(f, x, a, b)?;
    let mut total = Vec::new();
    for p in all_pieces(f, x, &cuts, asm).map_err(|e| match e {
        Stop::NotFound(_) => nf("中身の原始関数が式で求まらないので、有限部分を計算できません"),
        e => e,
    })? {
        total.push(constant_term(&p.anti, x, &p.b, -1, &p.a.0)?);
        total.push(neg(constant_term(&p.anti, x, &p.a, 1, &p.b.0)?));
    }
    let v = add(total);
    if !crate::exact::ball::value(&v, 64).is_ok_and(|b| b.is_real()) {
        return Err(nf("有限部分が実数になりません"));
    }
    Ok(State::Value(v))
}
