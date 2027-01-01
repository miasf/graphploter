//! 象限・範囲の条件のある三角関数の値: $\sin\theta=\frac35$ と $\frac\pi2<\theta<\pi$ の下の $\cos\theta=-\frac45$。
//!
//! [`super::angle_equations`] が、等式だけからは決められなかった行に使う。角ごとに、$s=\sin,\ c=\cos$ の連立方程式を厳密に解き、
//! 範囲の条件（$0<\theta<\pi$・$\theta\in(0,\pi)$・$\cos\theta<0$）を満たす点だけを残して、どの点でも成り立つか・どの点でも成り立たないかを見る

use std::collections::BTreeMap;
use std::f64::consts::PI;

use super::chance::poly::{Frac, Poly};
use super::coefficients::{constant, Truth};
use super::Sheet;
use crate::exact::ball;
use crate::exact::num::Rat;
use crate::exact::term::{add, mul, pow, Term};
use crate::exact::Budget;
use crate::parser::{BinOp, Expr};

/// 角の範囲 (下端, 上端, 端の数そのものを除くか)。符号の条件は、左辺の文
pub(super) enum Limit {
    Between(f64, f64),
    /// 三角関数の式の符号: 差・正か・0 も許すか
    Sign(Frac, bool, bool),
}

/// 範囲の条件の行 $0<\theta<\pi$・$\theta>0$・$\theta\in[0,\pi)$ を読む
pub(super) fn between(row: &str, n: &str, sheet: &Sheet) -> Option<Limit> {
    let value = |t: &str| -> Option<f64> {
        let t = t.trim();
        if t.contains('∞') {
            return Some(if t.starts_with('-') { f64::NEG_INFINITY } else { f64::INFINITY });
        }
        crate::equation::eval_constant_with(t, sheet.params).ok().map(|v| v.0)
    };
    let angle = |t: &str| crate::views::unwritten(t.trim()) == n;
    if let Some((l, r)) = row.split_once('∈') {
        let inside = r.trim().strip_prefix(['(', '['])?.strip_suffix([')', ']'])?;
        let (a, b) = inside.split_once(',').filter(|(_, b)| !b.contains(','))?;
        return angle(l).then_some(Limit::Between(value(a)?, value(b)?));
    }
    let text = row.replace("<=", "<").replace(">=", ">").replace('≤', "<").replace('≥', ">");
    let (parts, up) = if text.contains('<') && !text.contains('>') { (text.split('<').collect::<Vec<_>>(), true) } else if text.contains('>') && !text.contains('<') { (text.split('>').collect::<Vec<_>>(), false) } else { return None };
    let at = parts.iter().position(|p| angle(p))?;
    let before = if at > 0 { Some(value(parts[at - 1])?) } else { None };
    let after = if at + 1 < parts.len() { Some(value(parts[at + 1])?) } else { None };
    let (lo, hi) = if up { (before, after) } else { (after, before) };
    Some(Limit::Between(lo.unwrap_or(f64::NEG_INFINITY), hi.unwrap_or(f64::INFINITY)))
}

fn expr(p: &Poly) -> Option<Expr> {
    let num = |r: &Rat| -> Option<Expr> {
        let part = |t: String| t.parse::<f64>().ok().filter(|v| v.abs() < 9e15).map(Expr::Num);
        Some(Expr::Bin(BinOp::Div, Box::new(part(r.numerator().to_string())?), Box::new(part(r.denominator().to_string())?)))
    };
    let mut out = Expr::Num(0.0);
    for (k, c) in &p.0 {
        let mut one = num(c)?;
        for (n, e) in k {
            one = Expr::Bin(BinOp::Mul, Box::new(one), Box::new(Expr::Bin(BinOp::Pow, Box::new(Expr::Var(n.clone())), Box::new(Expr::Num(f64::from(*e))))));
        }
        out = Expr::Bin(BinOp::Add, Box::new(out), Box::new(one));
    }
    Some(out)
}

fn at(p: &Poly, point: &BTreeMap<String, Term>) -> Option<Term> {
    let mut all = Vec::new();
    for (k, c) in &p.0 {
        let mut one = vec![Term::Num(c.clone())];
        for (n, e) in k {
            one.push(pow(point.get(n)?.clone(), Term::int(i64::from(*e))));
        }
        all.push(mul(one));
    }
    Some(add(all))
}

fn number(t: &Term) -> Option<f64> {
    ball::value(t, 64).ok().map(|v| v.to_f64().0)
}

/// 1 つの角の、条件を満たす $(\sin,\cos)$ と、$\sqrt3$ などの文字の値
type Point = BTreeMap<String, Term>;

/// 角 n の条件を満たす点の全部。有限個と分からなければ None
fn points(n: &str, times: i64, given: &[&Frac], circle: &Poly, roots: &[Poly], limits: &[&Limit]) -> Option<Vec<Point>> {
    let (s, c) = (format!("#s{n}"), format!("#c{n}"));
    let mut names = vec![s.clone(), c.clone()];
    for p in roots {
        let used = given.iter().any(|f| f.0.letters().iter().chain(&f.1.letters()).any(|m| p.letters().contains(m)));
        let more: Vec<String> = p.letters().into_iter().filter(|m| used && !names.contains(m)).collect();
        names.extend(more);
    }
    let known = |p: &Poly| p.letters().iter().all(|m| names.contains(m));
    if names.len() > 3 || given.is_empty() || !given.iter().all(|f| known(&f.0) && known(&f.1)) {
        return None;
    }
    let eqs: Vec<Expr> = given.iter().map(|f| &f.0).chain([circle]).chain(roots.iter().filter(|p| known(p))).map(expr).collect::<Option<_>>()?;
    let refs: Vec<&str> = names.iter().map(String::as_str).collect();
    let found = crate::groebner::solve_exact(&eqs, &refs, &Default::default(), &Budget::new(400_000))?;
    let mut out = Vec::new();
    for p in found {
        let point: Point = names.iter().cloned().zip(p).collect();
        // √ の文字は正。条件の分母は 0 でない
        if names[2..].iter().any(|r| number(&point[r]).is_none_or(|v| v < 0.0)) {
            continue;
        }
        if given.iter().map(|f| zero(&f.1, &point)).collect::<Option<Vec<_>>>()?.contains(&true) {
            continue;
        }
        let whole = times as f64;
        let turn = number(&point[&s])?.atan2(number(&point[&c])?) * whole;
        let round = 2.0 * PI * whole;
        let mut inside = true;
        // 範囲の中にある値
        let (mut lo, mut hi) = (f64::NEG_INFINITY, f64::INFINITY);
        for l in limits {
            match l {
                Limit::Between(a, b) => {
                    lo = lo.max(*a);
                    hi = hi.min(*b);
                }
                Limit::Sign(f, positive, zero_too) => {
                    let (a, b) = (at(&f.0, &point)?, at(&f.1, &point)?);
                    if ball::is_zero(&b, &mut Vec::new())? {
                        inside = false;
                        continue;
                    }
                    if ball::is_zero(&a, &mut Vec::new())? {
                        inside &= zero_too;
                        continue;
                    }
                    inside &= (number(&a)? * number(&b)? > 0.0) == *positive;
                }
            }
        }
        if lo.is_finite() || hi.is_finite() {
            const NEAR: f64 = 1e-9;
            let first = if lo.is_finite() { ((lo - turn) / round).floor() } else { ((hi - turn) / round).floor() - 1.0 };
            let values: Vec<f64> = (0..3).map(|k| turn + round * (first + f64::from(k))).collect();
            // 端にある点は、端を含むかで変わる
            if values.iter().any(|v| (v - lo).abs() < NEAR || (v - hi).abs() < NEAR) && !values.iter().any(|v| *v > lo + NEAR && *v < hi - NEAR) {
                return None;
            }
            inside &= values.iter().any(|v| *v > lo && *v < hi);
        }
        if inside {
            out.push(point);
        }
    }
    Some(out)
}

fn zero(q: &Poly, point: &Point) -> Option<bool> {
    ball::is_zero(&at(q, point)?, &mut Vec::new())
}

/// 等式 `given`（= 0）と範囲の条件の下の、差 `own` が 0 かどうか。角が 2 つ以上なら、条件がどれも 1 つの角だけのとき
pub(super) fn settle(own: &Frac, given: &[Frac], circles: &[Poly], roots: &[Poly], unit: &BTreeMap<String, i64>, limits: &[(String, Limit)]) -> Option<Truth> {
    if limits.is_empty() || given.is_empty() || unit.len() > 3 {
        return None;
    }
    let of = |f: &Frac, n: &str| f.letters().iter().any(|m| *m == format!("#s{n}") || *m == format!("#c{n}"));
    if given.iter().any(|f| unit.keys().filter(|n| of(f, n)).count() != 1) {
        return None;
    }
    let mut all: Vec<Point> = vec![Point::new()];
    for (n, times) in unit {
        let mine: Vec<&Frac> = given.iter().filter(|f| of(f, n)).collect();
        let circle = circles.iter().find(|p| p.letters().contains(&format!("#s{n}")))?;
        let within: Vec<&Limit> = limits.iter().filter(|l| l.0 == *n).map(|l| &l.1).collect();
        let found = points(n, *times, &mine, circle, roots, &within)?;
        if found.is_empty() {
            return Some(Truth::Clash);
        }
        all = all.iter().flat_map(|p| found.iter().map(|q| p.iter().chain(q).map(|(k, v)| (k.clone(), v.clone())).collect::<Point>())).collect();
        if all.len() > 64 {
            return None;
        }
    }
    let (mut yes, mut no) = (false, false);
    for p in &mut all {
        // 主張だけにある √2
        for r in roots {
            if let [n] = r.letters().as_slice() {
                if !p.contains_key(n) {
                    let c = constant(&r.put(&|_| Some(Poly::num(Rat::ZERO)))?)?;
                    p.insert(n.clone(), crate::exact::term::rational_power(&-c, &(Rat::ONE / Rat::from(2))));
                }
            }
        }
        // 主張の分母が 0 の点は、値が無い
        if zero(&own.1, p)? {
            return None;
        }
        if zero(&own.0, p)? { yes = true } else { no = true }
    }
    Some(match (yes, no) {
        (true, false) => Truth::True,
        (false, true) => Truth::False,
        _ => Truth::Depends,
    })
}
