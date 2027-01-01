//! 文字の条件つきの答え: $\int_1^\infty x^{-s}dx$ は $s>1$ のとき $\frac1{s-1}$、ほかは $+\infty$。
//!
//! 1. 中身を展開して「係数 × 指数 × べき」の積の和にし、端での増え方が入れ替わる文字の値（境目）を**全部**求める（[`critical`]）:
//!    指数の係数が 0・べきの指数が $-1$（積分・級数）か $0$（極限）・公比が $\pm1$ と $0$・係数が 0。この形に分けられない式は受けない
//! 2. 境目の間では増え方の順が変わらないので、間の 1 つの数を入れた状態（[`super::eval`] の道）が、間の全部の状態
//! 3. 有限の間は、文字のままの式を作り、間の 2 つの数で、数を入れて求めた値と同じことを確かめる。合わなければ「有限の値」とだけ言う
//! 4. 境目そのものは、その値を入れて求める。隣と同じなら 1 つの範囲にまとめる

use super::eval::{way, Reader, Way};
use super::State;
use crate::exact::assume::{Assumptions, Props};
use crate::exact::commands::expand;
use crate::exact::definite::{cmp_points, sort_exact};
use crate::exact::diff::{diff, subst, subst_checked};
use crate::exact::integrate::has;
use crate::exact::limit::Point;
use crate::exact::num::{self, Int, Rat};
use crate::exact::series::Map;
use crate::exact::term::{add, call, mul, neg, pow, Atom, Term};
use crate::exact::{ball, multiple, series, solve, Budget, Stop};
use crate::functions::Func;
use crate::parser::Expr;
use std::cmp::Ordering;

fn nf(m: &str) -> Stop {
    Stop::NotFound(m.to_string())
}

/// 文字の範囲（端を含むか）と、そこでの状態（求まらなければ None）
#[derive(Debug, Clone)]
pub(crate) struct Range {
    pub lo: Option<(Term, bool)>,
    pub hi: Option<(Term, bool)>,
    pub state: Option<State>,
}

impl Range {
    fn is_point(&self) -> bool {
        matches!((&self.lo, &self.hi), (Some((a, true)), Some((b, true))) if a == b)
    }

    /// 1 点だけの範囲なら、その値
    pub(super) fn point(&self) -> Option<&Term> {
        self.lo.as_ref().filter(|_| self.is_point()).map(|(t, _)| t)
    }

    /// `c` を含むか
    pub(crate) fn contains(&self, c: &Term) -> bool {
        let p = Point::Finite(c.clone());
        let order = |t: &Term| cmp_points(&Point::Finite(t.clone()), &p);
        let above = self.lo.as_ref().is_none_or(|(t, closed)| match order(t) {
            Some(Ordering::Less) => true,
            Some(Ordering::Equal) => *closed,
            _ => false,
        });
        above && self.hi.as_ref().is_none_or(|(t, closed)| match order(t) {
            Some(Ordering::Greater) => true,
            Some(Ordering::Equal) => *closed,
            _ => false,
        })
    }

    /// `c` のすぐ右（`side` = 1）・左（−1）・両側（0）を含むか
    pub(crate) fn holds_near(&self, c: &Term, side: i32) -> bool {
        let p = Point::Finite(c.clone());
        let order = |t: &Term| cmp_points(&Point::Finite(t.clone()), &p);
        let right = self.lo.as_ref().is_none_or(|(t, _)| matches!(order(t), Some(Ordering::Less | Ordering::Equal))) && self.hi.as_ref().is_none_or(|(t, _)| order(t) == Some(Ordering::Greater));
        let left = self.lo.as_ref().is_none_or(|(t, _)| order(t) == Some(Ordering::Less)) && self.hi.as_ref().is_none_or(|(t, _)| matches!(order(t), Some(Ordering::Greater | Ordering::Equal)));
        (side < 0 || right) && (side > 0 || left)
    }

    /// 条件の文（s > 1・−1 < r ≤ 1・r = 1）
    pub(super) fn condition(&self, letter: &str) -> String {
        let say = super::say::term;
        if self.is_point() {
            return self.lo.as_ref().map_or_else(String::new, |(t, _)| format!("{letter} = {}", say(t)));
        }
        let sign = |closed: bool| if closed { "≤" } else { "<" };
        match (&self.lo, &self.hi) {
            (Some((a, c)), Some((b, d))) => format!("{} {} {letter} {} {}", say(a), sign(*c), sign(*d), say(b)),
            (Some((a, c)), None) => format!("{letter} {} {}", if *c { "≥" } else { ">" }, say(a)),
            (None, Some((b, d))) => format!("{letter} {} {}", sign(*d), say(b)),
            (None, None) => String::new(),
        }
    }
}

/// 場合の文（「s > 1 のとき 1/(s − 1)、s ≤ 1 のとき +∞」）
pub(crate) fn text(list: &[Range], letter: &str) -> String {
    let say = |r: &Range| {
        let s = r.state.as_ref().map_or_else(|| "まだ決められません".to_string(), State::told);
        format!("{} のとき {s}", r.condition(letter))
    };
    if let [r @ Range { lo: None, hi: None, .. }] = list {
        return format!("{letter} がいくつでも {}", r.state.as_ref().map_or_else(String::new, State::told));
    }
    list.iter().rev().map(say).collect::<Vec<_>>().join("、")
}

/// 掛け算の因子
fn factors(t: &Term) -> Vec<Term> {
    match t {
        Term::Mul(v) => v.clone(),
        o => vec![o.clone()],
    }
}

fn products(t: &Term) -> Vec<Vec<Term>> {
    match expand(t) {
        Term::Add(v) => v.iter().map(factors).collect(),
        o => vec![factors(&o)],
    }
}

/// `v` の多項式の、いちばん高い次数と係数（係数はほかの文字を含んでよい）
fn top(t: &Term, v: &str) -> Option<(i64, Term)> {
    let mut d = expand(t);
    let mut fact = 1i64;
    for k in 0..=6 {
        if !has(&d, v) {
            return Some((k, mul(vec![d, Term::rat(1, fact as u64)])));
        }
        d = expand(&diff(&d, v).ok()?);
        fact *= k + 1;
    }
    None
}

/// $e(s)=c$ になる $s$（$e$ が $s$ を含まなければ空）
pub(super) fn roots(e: &Term, c: i64, s: &str, out: &mut Vec<Term>) -> Result<(), Stop> {
    if !has(e, s) {
        return Ok(());
    }
    let r = solve::solve(e, &Term::int(c), s, &Budget::new(200_000)).map_err(|_| nf("文字の条件の境目を求められません"))?;
    if r.all || !r.families.is_empty() {
        return Err(nf("文字の条件の境目が、並べきれません"));
    }
    out.extend(r.points.into_iter().filter(|p| ball::value(p, 64).is_ok_and(|b| b.is_real())));
    Ok(())
}

/// 積 1 つの、端での増え方。`v` は動く変数（$\to\infty$ か、有限の端）、`s` は文字
struct Growth {
    /// 指数の、いちばん高い次数の係数（$e^{\beta v^d}$ の $\beta$）か、公比
    rate: Vec<Term>,
    base: Vec<Term>,
    /// べきの指数の和
    power: Term,
    /// `v` を含まない因子
    front: Term,
}

/// 端 `p` での増え方に分ける。分けられない形は Err
fn growth(fs: &[Term], v: &str, s: &str, p: &Point) -> Result<Growth, Stop> {
    let refuse = || nf("文字の入り方が、条件を分けられる形ではありません");
    let far = !matches!(p, Point::Finite(_));
    let map = match p {
        Point::PlusInf => Map::Infinite(1),
        Point::MinusInf => Map::Infinite(-1),
        Point::Finite(c) => Map::Finite(c.clone(), 1),
    };
    let mut g = Growth { rate: Vec::new(), base: Vec::new(), power: Term::zero(), front: Term::one() };
    let (mut front, mut power, mut plain) = (Vec::new(), Vec::new(), Vec::new());
    for f in fs {
        if !has(f, v) {
            front.push(f.clone());
            continue;
        }
        if !has(f, s) && !matches!(f, Term::Pow(b, _) if !has(b, v)) {
            plain.push(f.clone());
            continue;
        }
        let Term::Pow(b, e) = f else { return Err(refuse()) };
        match (has(b, v), has(e, v)) {
            // 指数・公比
            (false, true) => {
                let (d, c) = top(e, v).ok_or_else(refuse)?;
                if !far {
                    // 有限の端では、指数の因子は 0 でない値になるだけ
                    continue;
                }
                if **b == Term::Atom(Atom::E) || (!has(b, s) && super::apart(b) == Some(true)) {
                    g.rate.push(c);
                } else if d == 1 && !has(&c, s) {
                    g.base.push(pow((**b).clone(), c));
                } else {
                    return Err(refuse());
                }
            }
            // べき（底は v の 1 次式）
            (true, false) => {
                let (1, c) = top(b, v).ok_or_else(refuse)? else { return Err(refuse()) };
                if has(b, s) || has(&c, s) {
                    return Err(refuse());
                }
                match p {
                    Point::Finite(at) => {
                        if super::same_value(&subst(b, v, at), &Term::zero()) == Some(true) {
                            power.push((**e).clone());
                        }
                    }
                    _ => power.push((**e).clone()),
                }
            }
            _ => return Err(refuse()),
        }
    }
    if !plain.is_empty() {
        // 文字の無い残り（1/(1+x²)・ln x など）は、展開の先頭の次数
        let (q, _) = series::leading(&mul(plain), v, &map).map_err(|_| refuse())?;
        power.push(Term::Num(if far { -q } else { q }));
    }
    g.power = add(power);
    g.front = mul(front);
    Ok(g)
}

/// 積分の区間を中身の特異点・折れ目で分けた、間ごとの点 1 つ
pub(crate) fn midpoints(f: &Term, x: &str, a: &Point, b: &Point) -> Result<Vec<Term>, Stop> {
    let (lo, hi) = match cmp_points(a, b) {
        Some(Ordering::Less) => (a, b),
        Some(Ordering::Greater) => (b, a),
        Some(Ordering::Equal) => return Ok(Vec::new()),
        None => return Err(nf("積分の端の大小が決まりません")),
    };
    let term = |p: &Point| match p {
        Point::Finite(t) => Some(t.clone()),
        _ => None,
    };
    let cuts = crate::exact::definite::cuts(f, x, lo, hi)?;
    cuts.points.windows(2).map(|w| between(term(&w[0].at).as_ref(), term(&w[1].at).as_ref()).map(|v| v[0].clone())).collect()
}

/// 文字 `s` の境目（増え方が入れ替わる値。小さい順）。`ends` は調べる端、`edges` は境目になるべきの指数
fn critical(t: &Term, v: &str, s: &str, ends: &[Point], edges: &[i64]) -> Result<Vec<Term>, Stop> {
    let mut out = Vec::new();
    for fs in products(t) {
        for p in ends {
            let g = growth(&fs, v, s, p)?;
            roots(&g.front, 0, s, &mut out)?;
            // 指数・公比・べきが 2 つ以上重なると、境目の並びが 1 つずつでは決まらない
            if g.rate.len() + g.base.len() > 1 {
                return Err(nf("指数の因子が重なっているので、条件を分けられません"));
            }
            for r in &g.rate {
                roots(r, 0, s, &mut out)?;
            }
            for b in &g.base {
                for c in [-1, 0, 1] {
                    roots(b, c, s, &mut out)?;
                }
            }
            for &edge in edges {
                roots(&g.power, edge, s, &mut out)?;
            }
            // 係数の分母（$\frac1{s-1}$）
            denominators(&g.front, s, &mut out)?;
        }
    }
    sort_exact(&mut out)?;
    Ok(out)
}

fn denominators(t: &Term, s: &str, out: &mut Vec<Term>) -> Result<(), Stop> {
    for f in factors(t) {
        if let Term::Pow(b, e) = &f {
            if e.as_rat().is_some_and(|q| num::sign(q) < 0) {
                roots(b, 0, s, out)?;
            }
        }
    }
    Ok(())
}

/// 開区間の中の、書きやすい有理数を 2 つ
pub(super) fn between(lo: Option<&Term>, hi: Option<&Term>) -> Result<[Term; 2], Stop> {
    let f = |t: &Term| ball::value(t, 64).map(|b| b.to_f64().0).map_err(|_| nf("条件の境目の値が決まりません"));
    let ok = |v: &Rat| {
        let p = Point::Finite(Term::Num(v.clone()));
        let above = lo.is_none_or(|l| cmp_points(&Point::Finite(l.clone()), &p) == Some(Ordering::Less));
        above && hi.is_none_or(|h| cmp_points(&p, &Point::Finite(h.clone())) == Some(Ordering::Less))
    };
    let (a, b) = match (lo, hi) {
        (Some(l), Some(h)) => (f(l)?, f(h)?),
        (Some(l), None) => (f(l)?, f(l)? + 4.0),
        (None, Some(h)) => (f(h)? - 4.0, f(h)?),
        (None, None) => (-2.0, 2.0),
    };
    // 幅が f64 の刻みより狭く見える・整数の番号に入らない、とても大きい境目 10^30 の近く
    if a.abs().max(b.abs()) > 1e12 {
        let (a, b) = if lo.is_none() { (b - b.abs(), b) } else if hi.is_none() { (a, a + a.abs()) } else { (a, b) };
        let near = (1..8).filter_map(|j| crate::exact::num::rat_of_literal((a + (b - a) * f64::from(j) / 8.0).round())).filter(|q| ok(q) && !q.is_zero());
        let mut near: Vec<Term> = near.map(Term::Num).collect();
        near.dedup();
        return match near.as_slice() {
            [x, y, ..] => Ok([x.clone(), y.clone()]),
            _ => Err(nf("条件の境目が近すぎます")),
        };
    }
    // 分母の小さい順に探す
    let mut found: Vec<Term> = Vec::new();
    for d in 1..=4096i64 {
        crate::effort::pay(50).map_err(|_| Stop::TimeUp)?;
        let (mut n, last) = ((a * d as f64).floor() as i64, (b * d as f64).ceil() as i64);
        while n <= last {
            let q = Rat::from_parts_signed(Int::from(n), Int::from(d));
            let t = Term::Num(q.clone());
            if ok(&q) && !found.contains(&t) && !t.is_zero() {
                found.push(t);
                if let [x, y] = found.as_slice() {
                    return Ok([x.clone(), y.clone()]);
                }
            }
            n += 1;
        }
    }
    Err(nf("条件の境目が近すぎます"))
}

/// 記法 1 つ `e`（積分・級数・$\infty$ への極限）の、文字 `s` の全部の値での状態
pub(crate) fn of_binder(r: &mut Reader, e: &Expr, s: &str) -> Result<Vec<Range>, Stop> {
    let Expr::Binder { op, var, args, body } = e else { return Err(nf("文字の条件は、積分・級数・極限 1 つの式だけ調べられます")) };
    if var == s {
        return Err(nf("動く変数と同じ文字です"));
    }
    let old = r.c.hold(s, Term::Sym(s.to_string()), Props::REAL);
    let read = Shape::read(r, op, var, args, body, s);
    r.c.release(s, old);
    let (shape, cuts) = read?;
    let mut at = |v: &Term| -> Option<State> {
        let old = r.c.hold(s, v.clone(), Props::NONE);
        let out = r.state(e);
        r.c.release(s, old);
        out.ok()
    };
    let mut list: Vec<Range> = Vec::new();
    for k in 0..=cuts.len() {
        let (lo, hi) = (k.checked_sub(1).map(|i| &cuts[i]), cuts.get(k));
        let samples = between(lo, hi)?;
        let state = match at(&samples[0]) {
            Some(State::Value(first)) => {
                let second = at(&samples[1]);
                let formula = shape.formula(s, &samples[0]).filter(|f| {
                    let agrees = |v: &Term, want: &State| {
                        let State::Value(w) = want else { return false };
                        subst_checked(f, s, v).is_ok_and(|g| super::same_value(&g, w) == Some(true))
                    };
                    agrees(&samples[0], &State::Value(first.clone())) && second.as_ref().is_some_and(|w| agrees(&samples[1], w))
                });
                Some(formula.map_or(State::Finite, State::Value))
            }
            Some(State::Finite) => Some(shape.formula(s, &samples[0]).map_or(State::Finite, State::Value)),
            o => o,
        };
        if let Some(l) = lo {
            list.push(Range { lo: Some((l.clone(), true)), hi: Some((l.clone(), true)), state: at(l) });
        }
        list.push(Range { lo: lo.map(|t| (t.clone(), false)), hi: hi.map(|t| (t.clone(), false)), state });
    }
    Ok(merged(list, s))
}

/// ラプラス変換の形 $\int_0^\infty f(t)e^{-st}dt$ の、変換の表で決まる範囲 $s>\sigma$（振動する $f=\cos t$ などは、端での増え方では分けられない）
pub(crate) fn transform(r: &mut Reader, e: &Expr, s: &str) -> Option<Vec<Range>> {
    let Expr::Binder { op, var, args, body } = e else { return None };
    let ("int", [lo, hi]) = (op.as_str(), args.as_slice()) else { return None };
    if var == s || hi.infinity_sign() != Some(1) || !r.c.term(lo).ok()?.is_zero() {
        return None;
    }
    let old = r.c.hold(s, Term::Sym(s.to_string()), Props::REAL);
    let f = r.c.under(var, Props::REAL, |c| c.symbol_body(var, body));
    r.c.release(s, old);
    let (x, t) = (Term::Sym(s.to_string()), Term::Sym(var.clone()));
    // f(t) = 中身 · e^{st} に s が残らなければ、変換の形
    let f = expand(&mul(vec![f.ok()?, pow(Term::Atom(Atom::E), mul(vec![x, t]))]));
    if has(&f, s) {
        return None;
    }
    let found = crate::exact::laplace::forward(&f, var, s)?;
    Some(vec![Range { lo: Some((Term::Num(found.sigma), false)), hi: None, state: Some(State::Value(found.value)) }])
}

/// 隣と同じ状態の範囲をまとめる
pub(super) fn merged(list: Vec<Range>, s: &str) -> Vec<Range> {
    let joins = |a: &Range, b: &Range| -> bool {
        let (point, wide) = if a.is_point() { (a, b) } else { (b, a) };
        match (&point.state, &wide.state) {
            (Some(State::Value(p)), Some(State::Value(f))) => {
                if !point.is_point() {
                    return p == f;
                }
                let Some((at, _)) = &point.lo else { return false };
                subst_checked(f, s, at).is_ok_and(|v| !v.has_division_by_zero() && super::same_value(&v, p) == Some(true))
            }
            (Some(State::Finite), Some(State::Finite)) => true,
            // 境目だけ値が式で書けても、両側と同じ「有限の値」にまとめる
            (Some(State::Value(_)), Some(State::Finite)) => point.is_point(),
            (Some(a), Some(b)) => !matches!(a, State::Finite | State::Value(_)) && a == b,
            _ => false,
        }
    };
    let mut out: Vec<Range> = Vec::new();
    for r in list {
        match out.last_mut() {
            Some(last) if joins(last, &r) => {
                if last.is_point() {
                    last.state = r.state;
                }
                last.hi = r.hi;
            }
            _ => out.push(r),
        }
    }
    out
}

/// 場合ごとの範囲のうち、開区間 $(a,b)$ に掛かるもの（点は除く）
pub(crate) fn inside(list: &[Range], a: &Point, b: &Point) -> Result<Vec<(Point, Point, State)>, Stop> {
    let unclear = || nf("場合の境目と、積分の端の大小が決まりません");
    let mut out = Vec::new();
    for r in list.iter().filter(|r| !r.is_point()) {
        let lo = r.lo.as_ref().map_or(Point::MinusInf, |(t, _)| Point::Finite(t.clone()));
        let hi = r.hi.as_ref().map_or(Point::PlusInf, |(t, _)| Point::Finite(t.clone()));
        let lo = if cmp_points(&lo, a).ok_or_else(unclear)? == Ordering::Less { a.clone() } else { lo };
        let hi = if cmp_points(b, &hi).ok_or_else(unclear)? == Ordering::Less { b.clone() } else { hi };
        if cmp_points(&lo, &hi).ok_or_else(unclear)? == Ordering::Less {
            out.push((lo, hi, r.state.clone().ok_or_else(|| nf("中身の値が決まらない所があります"))?));
        }
    }
    Ok(out)
}

/// 記法の中身と、有限のときの式の作り方
enum Shape {
    Integral { f: Term, x: String, a: Point, b: Point, asm: Assumptions },
    Series { t: Term, n: String, from: Int },
    Limit { t: Term, n: String },
    /// 三角関数とガウス関数の積（端が無限）
    Waved { f: Term, x: String, a: Point, b: Point, asm: Assumptions },
}

impl Shape {
    /// 中身（文字 `s` を残した式）と、境目
    fn read(r: &mut Reader, op: &str, var: &str, args: &[Expr], body: &Expr, s: &str) -> Result<(Shape, Vec<Term>), Stop> {
        match (op, args) {
            (_, [lo, hi]) if way(op) == Some(Way::Improper) => {
                let ends = [lo, hi].map(|e| match e.infinity_sign() {
                    Some(k) => Ok(if k > 0 { Point::PlusInf } else { Point::MinusInf }),
                    None => r.c.term(e).map(Point::Finite),
                });
                let [a, b] = ends;
                let (a, b) = (a?, b?);
                if [&a, &b].iter().any(|p| matches!(p, Point::Finite(t) if !t.is_number())) {
                    return Err(nf("端に文字のある積分の条件は、まだ分けられません"));
                }
                let range = [multiple::Step::Range(var.to_string(), a.clone(), b.clone())];
                let f = r.c.under(var, Props::REAL, |c| multiple::with_outer(&range, || c.symbol_body(var, body)))?;
                no_inner_poles(&f, var, s, &a, &b)?;
                let asm = r.c.assume.clone();
                // $\cos(ax)e^{-bx^2}$ は、肩の $x^2$ の係数の符号で分かれる
                let waved = crate::exact::fourier::waved(&f, var, &asm.clone().with(var, Props::REAL).with(s, Props::REAL)).filter(|w| has(&w.0, s) || !w.0.is_zero());
                if let Some((top, slopes)) = waved {
                    let mut cuts = Vec::new();
                    roots(&top, 0, s, &mut cuts)?;
                    slopes.iter().try_for_each(|t| roots(t, 0, s, &mut cuts))?;
                    sort_exact(&mut cuts)?;
                    return Ok((Shape::Waved { f, x: var.into(), a, b, asm }, cuts));
                }
                let cuts = critical(&f, var, s, &[a.clone(), b.clone()], &[-1])?;
                Ok((Shape::Integral { f, x: var.into(), a, b, asm }, cuts))
            }
            ("sum", [lo, hi]) if hi.infinity_sign() == Some(1) => {
                let from = r.c.integer(lo, "Σ の下端")?;
                let t = r.c.under(var, Props::INTEGER, |c| c.symbol_body(var, body))?;
                // 符号の入れ替わる級数は、項が 0 に近づくか（指数 0）でも分かれる
                let cuts = critical(&t, var, s, &[Point::PlusInf], &[-1, 0])?;
                Ok((Shape::Series { t, n: var.into(), from }, cuts))
            }
            ("lim" | "seqlim", [to]) if to.infinity_sign() == Some(1) => {
                let sequence = op == "seqlim" || var == "n";
                let t = r.limit_body(var, &Point::PlusInf, 0, sequence, body)?;
                let cuts = critical(&t, var, s, &[Point::PlusInf], &[0])?;
                Ok((Shape::Limit { t, n: var.into() }, cuts))
            }
            _ => Err(nf("この記法の文字の条件は、まだ分けられません")),
        }
    }

    /// 境目の間（中の数が `inside`）での、文字のままの値
    fn formula(&self, s: &str, inside: &Term) -> Option<Term> {
        let v = match self {
            Shape::Integral { f, x, a, b, asm } => gamma_form(f, x, a, b).or_else(|| {
                let g = crate::exact::integrate::antiderivative_with(f, x, asm).ok().flatten().or_else(|| power_anti(f, x))?;
                Some(add(vec![end_of(&g, x, s, b, inside)?, neg(end_of(&g, x, s, a, inside)?)]))
            }).or_else(|| {
                // 収束が文字の符号で分かれるガウス積分 $\int_{-\infty}^\infty e^{-bx^2}dx=\sqrt{\pi/b}$
                let c = crate::exact::fourier::closed(f, x, a, b, &asm.clone().with(x, Props::REAL).with(s, Props::REAL)).filter(|c| !c.positive.is_empty())?;
                c.positive.iter().all(|t| subst_checked(t, s, inside).is_ok_and(|v| super::apart(&v) == Some(true))).then_some(c.value).filter(|_| c.nonzero.is_empty())
            })?,
            Shape::Series { t, n, from } => crate::exact::infinite_sum::symbolic_sum(t, n, from).ok().or_else(|| zeta_form(t, n, from))?,
            Shape::Limit { t, n } => end_of(t, n, s, &Point::PlusInf, inside)?,
            Shape::Waved { f, x, a, b, asm } => {
                let c = crate::exact::fourier::waved_closed(f, x, a, b, &asm.clone().with(x, Props::REAL).with(s, Props::REAL))?;
                let holds = |t: &Term| subst_checked(t, s, inside).is_ok_and(|v| super::apart(&v) == Some(true));
                // 文字の残る条件は、間の数で成り立つものだけ（境目で分けてあるので、間の全部で同じ）
                c.positive.iter().all(holds).then_some(c.value).filter(|_| c.nonzero.is_empty())?
            }
        };
        let v = tidy(&v);
        (!v.has_division_by_zero()).then_some(v)
    }
}

pub(super) fn tidy(t: &Term) -> Term {
    crate::exact::simplify::simplify(t, &Assumptions::new(), crate::exact::simplify::Prefer::Any, &Budget::new(100_000))
}

/// 区間の中に、文字の掛かったべきの 0 があれば受けない（両側の条件が要る）
fn no_inner_poles(f: &Term, x: &str, s: &str, a: &Point, b: &Point) -> Result<(), Stop> {
    let plain = subst(f, s, &Term::rat(1, 3));
    let (inner, _) = crate::exact::definite::split_points(&plain, x, a, b)?;
    if inner.is_empty() { Ok(()) } else { Err(nf("区間の中に特異点のある積分の条件は、まだ分けられません")) }
}

/// 積の和の式の、端での値: 消える積は 0、変わらない積は係数。発散する積・形の合わない積があれば None
fn end_of(g: &Term, v: &str, s: &str, p: &Point, inside: &Term) -> Option<Term> {
    let value = |t: &Term| {
        let t = subst_checked(t, s, inside).ok()?;
        if t.is_zero() { Some(0) } else { super::apart(&t).map(|up| if up { 1 } else { -1 }) }
    };
    let mut out = Vec::new();
    for fs in products(g) {
        let whole = mul(fs.clone());
        if !has(&whole, v) {
            out.push(whole);
            continue;
        }
        let k = growth(&fs, v, s, p).ok()?;
        let decays = match (k.rate.first(), k.base.first()) {
            (Some(r), _) => match value(r)? {
                0 => None,
                up => Some(up < 0),
            },
            (_, Some(b)) => {
                let size = ball::value(&subst(b, s, inside), 64).ok()?.to_f64();
                Some(size.0.hypot(size.1) < 1.0)
            }
            _ => None,
        };
        let power = value(&k.power)?;
        let decays = decays.or(match (power, matches!(p, Point::Finite(_))) {
            (0, _) => None,
            (up, near) => Some((up > 0) == near),
        });
        match decays {
            Some(true) => {}
            Some(false) => return None,
            None => match p {
                Point::Finite(c) => out.push(subst_checked(&whole, v, c).ok()?),
                _ if k.power.is_zero() && k.rate.is_empty() && k.base.is_empty() && fs.iter().filter(|f| has(f, v)).count() == 0 => out.push(k.front),
                _ => return None,
            },
        }
    }
    Some(add(out))
}

/// 1 次式のべきの和の原始関数 $\sum c\frac{u^{q+1}}{a(q+1)}$（$u=ax+b$。$q=-1$ になる文字の値は、境目として別に求める）
fn power_anti(f: &Term, x: &str) -> Option<Term> {
    let one = |fs: Vec<Term>| -> Option<Term> {
        let (free, moving): (Vec<Term>, Vec<Term>) = fs.into_iter().partition(|t| !has(t, x));
        let (u, q) = match moving.as_slice() {
            [Term::Pow(b, e)] if !has(e, x) => ((**b).clone(), (**e).clone()),
            [u] => (u.clone(), Term::one()),
            _ => return None,
        };
        let (1, a) = top(&u, x)? else { return None };
        let up = add(vec![q, Term::one()]);
        Some(mul([free, vec![pow(u, up.clone()), pow(mul(vec![a, up]), Term::int(-1))]].concat()))
    };
    products(f).into_iter().map(one).collect::<Option<Vec<_>>>().map(add)
}

/// $\int_0^\infty c\,x^{q}e^{-\beta x^m}dx=\frac{c\,\Gamma\left(\frac{q+1}m\right)}{m\,\beta^{(q+1)/m}}$
fn gamma_form(f: &Term, x: &str, a: &Point, b: &Point) -> Option<Term> {
    if !matches!(a, Point::Finite(t) if t.is_zero()) || !matches!(b, Point::PlusInf) {
        return None;
    }
    let (mut front, mut q, mut rate) = (Vec::new(), Vec::new(), None);
    for t in factors(f) {
        match &t {
            _ if !has(&t, x) => front.push(t),
            Term::Sym(_) => q.push(Term::one()),
            Term::Pow(b, e) if **b == Term::Sym(x.into()) && !has(e, x) => q.push((**e).clone()),
            Term::Pow(b, e) if **b == Term::Atom(Atom::E) && rate.is_none() => {
                let (m, c) = top(e, x)?;
                // 指数は 1 つのべきだけ
                if !crate::exact::term::sub(expand(e), mul(vec![c.clone(), pow(Term::Sym(x.into()), Term::int(m))])).is_zero() {
                    return None;
                }
                rate = Some((m, neg(c)));
            }
            _ => return None,
        }
    }
    let (m, beta) = rate?;
    let k = mul(vec![add(vec![add(q), Term::one()]), Term::rat(1, u64::try_from(m).ok()?)]);
    front.extend([Term::rat(1, u64::try_from(m).ok()?), call(Func::Gamma, vec![k.clone()]), pow(beta, neg(k))]);
    Some(mul(front))
}

/// $\sum_{n\ge a}c\,n^{-p}=c\left(\zeta(p)-\sum_{n<a}n^{-p}\right)$
fn zeta_form(t: &Term, n: &str, from: &Int) -> Option<Term> {
    let (mut front, mut p) = (Vec::new(), Vec::new());
    for f in factors(t) {
        match &f {
            _ if !has(&f, n) => front.push(f),
            Term::Sym(_) => p.push(Term::int(-1)),
            Term::Pow(b, e) if **b == Term::Sym(n.into()) && !has(e, n) => p.push(neg((**e).clone())),
            _ => return None,
        }
    }
    let p = add(p);
    let from = i64::try_from(from).ok().filter(|k| (1..=8).contains(k))?;
    let mut parts = vec![call(Func::Zeta, vec![p.clone()])];
    parts.extend((1..from).map(|k| neg(pow(Term::int(k), neg(p.clone())))));
    front.push(add(parts));
    Some(mul(front))
}
