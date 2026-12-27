//! 集合の直径 $\operatorname{diam}A=\sup\{\lVert p-q\rVert\mid p,q\in A\}$ と、集合どうしの距離
//! $\operatorname{dist}(A,B)=\inf\{\lVert a-b\rVert\mid a\in A,\ b\in B\}$（文書 36 の RG4）。
//!
//! 値のほかに、取る（近づく）2 点と、その 2 点が本当に集合に入るか（上限・下限が取られるか）を答える。入るか分からなければ、そのことは言わない。
//!
//! - 直径: 数直線は両端、直積は因子ごとの直径の 2 乗の和、有限集合は全部の組、球（どの次元でも）は半径の 2 倍、平面の太らせた凸多角形の合併は
//!   頂点の組。ほかの平面の集合は、いちばん広い幅（凸包の幅の最大は直径に等しい）を向きを動かして探す。1 つの文字で書いた曲線は 2 点を動かす
//! - 距離: 区間・点・凸な形は組ごとの最小、片方までの距離が閉じた形の式になるなら、もう片方の上でその式の下限
//!
//! 文の `{diam}(A)`・`d(A,B)` は `words.rs` が `@setdiam(⟬A⟭)`・`@setdist(⟬A⟭,⟬B⟭)` に直す

use std::cmp::Ordering;

use super::convex::{minus, Body, Num, P2};
use super::shape::{self, Seg};
use crate::belongs::Answer;
use crate::expand::{Expander, Val};
use crate::parser::{Expr, Formula, SetE};
use crate::scene::{Label, Layer, Role, Scene, BREAK};
use crate::views::table::number_text;
use crate::views::{Row, Shaped};

/// 2 点の間の長さの上限か下限
#[derive(Debug, Clone)]
pub(super) struct Pair {
    /// 値（None は ∞）
    pub value: Option<Num>,
    /// 取る（近づく）2 点
    pub ends: Option<[Vec<Num>; 2]>,
    /// その 2 点が集合に入るか（決めていなければ None）
    pub taken: Option<bool>,
    /// 数値で探した値か
    pub rough: bool,
}

impl Pair {
    fn endless() -> Pair {
        Pair { value: None, ends: None, taken: Some(false), rough: false }
    }

    fn of(value: Num, ends: [Vec<Num>; 2], taken: Option<bool>) -> Pair {
        Pair { value: Some(value), ends: Some(ends), taken, rough: false }
    }

    /// 大きい（小さい）ほう。同じ値なら、取られるほう
    fn better(self, o: Pair, largest: bool) -> Pair {
        let order = match (&self.value, &o.value) {
            (None, None) => Ordering::Equal,
            (None, _) => Ordering::Greater,
            (_, None) => Ordering::Less,
            (Some(a), Some(b)) => a.cmp(b),
        };
        match if largest { order } else { order.reverse() } {
            Ordering::Greater => self,
            Ordering::Less => o,
            Ordering::Equal if self.taken == Some(true) => self,
            Ordering::Equal if o.taken == Some(true) => o,
            Ordering::Equal => Pair { taken: self.taken.and(o.taken), ..self },
        }
    }
}

fn length(d: &[Num]) -> Num {
    d.iter().map(|v| v.mul(v)).reduce(|a, b| a.add(&b)).map_or(Num::whole(0), |s| s.sqrt())
}

fn between(p: &[Num], q: &[Num]) -> Num {
    length(&p.iter().zip(q).map(|(a, b)| a.sub(b)).collect::<Vec<_>>())
}

/// 点が集合に入るか（決められなければ None）
fn inside(p: &[Num], s: &SetE) -> Option<bool> {
    let at = crate::logic::tuple_of(p.iter().map(Num::expr).collect());
    match crate::claim::line::belongs(&at, s, &crate::expand::sliders())? {
        (Answer::Yes, _) => Some(true),
        (Answer::No, _) => Some(false),
        _ => None,
    }
}

const EMPTY: &str = "空集合には、2 点の組が無いので、直径はありません";
const ONLY: &str = "この集合の直径は、まだ計算できません（区間・直積・有限集合・球・平面の集合・1 つの文字で書いた曲線だけ）";
const APART: &str = "この 2 つの集合の距離は、まだ計算できません（区間・有限集合・直積・多角形・円板と、片方が点・線分・多角形・円板・円・直線・半平面で、もう片方の近い点が決まるものだけ）";

// ---------------------------------------------------------------------------
// 直径
// ---------------------------------------------------------------------------

/// 数直線の集合の、いちばん左と右の端（取る・取らないも）
fn line(s: &SetE) -> Option<Option<Seg>> {
    if let Some(v) = shape::segments(s) {
        return Some(Seg::hull(&v));
    }
    // ℚ ∩ [0, 1]・ℤ の一部: 整数・有理数・無理数の所の、どれかの端
    let whole = crate::line_set::Span::new(f64::NEG_INFINITY, f64::INFINITY, true, true);
    let [mut integers, rational, irrational] = crate::views::measure::classes(s, whole, &crate::expand::sliders()).ok()?;
    for (lo, hi) in &mut integers {
        for (e, up) in [(lo, true), (hi, false)] {
            if let Some((v, open)) = e {
                let k = if up { v.v.ceil() } else { v.v.floor() };
                let k = if *open && k == v.v { k + if up { 1.0 } else { -1.0 } } else { k };
                *e = Some((Num::of(k), false));
            }
        }
    }
    integers.retain(|(lo, hi)| !matches!((lo, hi), (Some(a), Some(b)) if a.0.cmp(&b.0) == Ordering::Greater));
    let all: Vec<Seg> = integers.into_iter().chain(rational).chain(irrational).map(|(lo, hi)| Seg { lo, hi }).collect();
    let mut hull = Seg::hull(&all);
    if let Some(h) = &mut hull {
        for e in [&mut h.lo, &mut h.hi].into_iter().flatten() {
            e.1 = inside(std::slice::from_ref(&e.0), s) != Some(true);
        }
    }
    Some(hull)
}

/// 区間の並びに直せない集合（点の列 {1/n ∣ n ∈ ℕ} など）の両端: 上限・下限の正確な値と、それを取るか
fn bounds(s: &SetE) -> Option<Seg> {
    let params = crate::expand::sliders();
    let ask = |op: &str| {
        let e = crate::relation::order::exact_value(op, &[Expr::Cond(Box::new(Formula::Set(s.clone())))], &params)?;
        super::number(&e)
    };
    let (lo, hi) = (ask("infof")?, ask("supof")?);
    Some(Seg { lo: Some((lo, ask("minof").is_none())), hi: Some((hi, ask("maxof").is_none())) })
}

/// 直径。空集合なら誤り
pub(super) fn diameter(s: &SetE) -> Result<Pair, String> {
    let k = super::dims(s)?;
    if k == 0 {
        return Err(EMPTY.into());
    }
    if k == 1 {
        let hull = match line(s) {
            Some(h) => h.ok_or(EMPTY)?,
            None => bounds(s).ok_or(ONLY)?,
        };
        let (Some((lo, p)), Some((hi, q))) = (hull.lo, hull.hi) else { return Ok(Pair::endless()) };
        return Ok(Pair::of(hi.sub(&lo), [vec![lo], vec![hi]], Some(!p && !q)));
    }
    if let Some(v) = shape::points(s) {
        let first = v.first().ok_or(EMPTY)?;
        let mut best = Pair::of(Num::whole(0), [first.clone(), first.clone()], Some(true));
        for (i, p) in v.iter().enumerate() {
            for q in &v[..i] {
                best = best.better(Pair::of(between(p, q), [q.clone(), p.clone()], Some(true)), true);
            }
        }
        return Ok(best);
    }
    // 直積は、因子ごとの両端の組（箱の対角線）
    if let Some(parts) = shape::factors(s).filter(|v| v.len() > 1) {
        let each = parts.iter().map(diameter).collect::<Result<Vec<_>, _>>()?;
        if each.iter().any(|p| p.value.is_none()) {
            return Ok(Pair::endless());
        }
        let taken = each.iter().map(|p| p.taken).reduce(|a, b| if a == Some(false) || b == Some(false) { Some(false) } else { a.and(b) }).flatten();
        let side = |k: usize| -> Option<Vec<Num>> { Some(each.iter().map(|p| p.ends.as_ref().map(|e| e[k].clone())).collect::<Option<Vec<_>>>()?.concat()) };
        let value = length(&each.iter().filter_map(|p| p.value.clone()).collect::<Vec<_>>());
        return Ok(Pair { value: Some(value), ends: side(0).zip(side(1)).map(|(a, b)| [a, b]), taken, rough: each.iter().any(|p| p.rough) });
    }
    if let Some((at, r, closed)) = ball(s)? {
        // 横の向きの 2 点
        let end = |r: &Num| std::iter::once(at[0].add(r)).chain(at[1..].iter().cloned()).collect::<Vec<_>>();
        let taken = Some(closed || r.is_zero());
        return Ok(Pair::of(r.add(&r), [end(&r.neg()), end(&r)], taken));
    }
    if k == 2 {
        if let Some(v) = shape::bodies(s) {
            return widest(&v).ok_or_else(|| EMPTY.into());
        }
    }
    if let Some(p) = along(s, k) {
        return p;
    }
    if k == 2 { turning(s) } else { Err(ONLY.into()) }
}

/// 太らせた凸多角形の合併: 頂点の組
fn widest(v: &[Body]) -> Option<Pair> {
    let mut best: Option<Pair> = None;
    let mut put = |p: Pair| best = Some(match best.take() {
        Some(b) => b.better(p, true),
        None => p,
    });
    for (i, a) in v.iter().enumerate() {
        for b in &v[..=i] {
            for (p, x) in a.v.iter().zip(&a.vin) {
                for (q, y) in b.v.iter().zip(&b.vin) {
                    let far = between(p, q);
                    let d = minus(q, p);
                    let u: P2 = if far.is_zero() { [Num::whole(1), Num::whole(0)] } else { [d[0].div(&far), d[1].div(&far)] };
                    // 丸い縁の、反対の向きへ
                    let out = |at: &P2, r: &Num, sign: i32| [0, 1].map(|k| at[k].add(&u[k].mul(r).mul(&Num::whole(sign)))).to_vec();
                    let own = |b: &Body, corner: bool| if b.r.is_zero() { corner } else { b.rim };
                    put(Pair::of(far.add(&a.r).add(&b.r), [out(p, &a.r, -1), out(q, &b.r, 1)], Some(own(a, *x) && own(b, *y))));
                }
            }
        }
    }
    best
}

/// 球・球面 $\lVert p-c\rVert\le r$（$<$・$=$ も）の中心と半径・縁が入るか。ほかの形は None、空なら誤り
fn ball(s: &SetE) -> Result<Option<(Vec<Num>, Num, bool)>, String> {
    use crate::logic::Op;
    let read = || -> Option<(Vec<Num>, Num, bool, Op)> {
        let s = opened(s)?;
        let SetE::Builder { point, cond } = &s else { return None };
        let names: Vec<String> = crate::bound::distinct_names(point)?.into_iter().map(String::from).collect();
        let clauses = shape::clauses(cond, &names)?;
        let [clause] = clauses.as_slice() else { return None };
        let [lit] = clause.as_slice() else { return None };
        let (at, r2) = super::quadratic::ball(&shape::difference(lit)?, &names)?;
        Some((at, r2, matches!(lit.op, Op::Le | Op::Eq), lit.op))
    };
    let Some((at, r2, closed, op)) = read() else { return Ok(None) };
    match r2.sign_at(1.0) {
        Ordering::Less => Err(EMPTY.into()),
        Ordering::Equal if op == Op::Lt => Err(EMPTY.into()),
        _ => Ok(Some((at, r2.sqrt(), closed))),
    }
}

/// 名前・`{p ∣ p ∈ A}` を開いた集合
fn opened(s: &SetE) -> Option<SetE> {
    let mut s = s.clone();
    for _ in 0..32 {
        s = match &s {
            SetE::Named(n) => crate::expand::set_def(n)?,
            SetE::Builder { point, cond } => match &**cond {
                Formula::In(p, inner) if p == point => inner.clone(),
                _ => return Some(s),
            },
            _ => return Some(s),
        };
    }
    None
}

/// 1 つの文字で書いた曲線 $\{(f(t),g(t))\mid t\in S\}$: 2 つの t を動かす
fn along(s: &SetE, k: usize) -> Option<Result<Pair, String>> {
    let SetE::Builder { point, cond } = opened(s)? else { return None };
    if crate::bound::distinct_names(&point).is_some() {
        return None;
    }
    let names = crate::bound::names(&point, &cond, &crate::expand::is_slider);
    let [t] = names.as_slice() else { return None };
    let mark = ["farone", "fartwo"];
    let at = |i: usize| move |v: &str| (v == t.as_str()).then(|| Expr::Var(mark[i].into()));
    let ps = [0, 1].map(|i| crate::logic::components(&point.substitute(&at(i))));
    if ps[0].len() != k {
        return None;
    }
    let size = super::dist::length(&ps[0].iter().zip(&ps[1]).map(|(a, b)| crate::diff::sub(a.clone(), b.clone())).collect::<Vec<_>>());
    let both = Formula::And([0, 1].map(|i| crate::logic::substitute(&cond, &at(i))).to_vec());
    let params = crate::expand::sliders();
    let best = match crate::relation::optimum::over(&size, &both, &params, true, false)? {
        Ok(b) => b,
        Err(e) => return Some(Err(e)),
    };
    if best.open || best.value.is_infinite() {
        return Some(if best.value.is_infinite() { Ok(Pair::endless()) } else { Err(ONLY.into()) });
    }
    // 探した t は 1e-8 ほどずれる。範囲の端・短い小数に寄せて、値がほとんど変わらなければ、そちら
    let on = SetE::Builder { point: Expr::Var(t.clone()), cond: cond.clone() };
    let at: Vec<Num> = best.at.iter().map(|v| Num::of(crate::boundary::shortest(v - 1e-6 * (1.0 + v.abs()), v + 1e-6 * (1.0 + v.abs())))).collect();
    let here = |at: &[Num]| super::number(&size.substitute(&|n: &str| mark.iter().position(|m| *m == n).and_then(|i| at.get(i)).map(Num::expr)));
    let exact = here(&at).filter(|v| (v.v - best.value).abs() <= 1e-7 * (1.0 + best.value.abs()) && at.iter().all(|t| inside(std::slice::from_ref(t), &on) == Some(true)));
    let near: Vec<f64> = if exact.is_some() { at.iter().map(|v| v.v).collect() } else { best.at.clone() };
    let ends: Option<Vec<Vec<Num>>> = (0..2)
        .map(|i| {
            let v = *near.get(i)?;
            ps[i].iter().map(|e| super::number(&e.substitute(&|n: &str| (n == mark[i]).then_some(Expr::Num(v))))).collect()
        })
        .collect();
    let ends = ends.and_then(|v| <[Vec<Num>; 2]>::try_from(v).ok());
    let taken = match best.attained {
        crate::relation::judge::Tri::In => Some(true),
        crate::relation::judge::Tri::Out => Some(false),
        _ => None,
    };
    // 探した t が範囲の中なら、その値も本当に取る値なので、大きいほう。範囲から丸めの分はみ出していれば、寄せたほう
    let own = best.at.iter().all(|t| inside(&[Num::of(*t)], &on) == Some(true));
    let value = exact.filter(|v| !own || v.v >= best.value).unwrap_or_else(|| Num::of(tidy(best.value)));
    Some(Ok(Pair { value: Some(value), ends, taken, rough: true }))
}

/// 丸めだけの違いの、短い小数に
fn tidy(v: f64) -> f64 {
    crate::boundary::shortest(v - 1e-11 * (1.0 + v.abs()), v + 1e-11 * (1.0 + v.abs()))
}

/// 平面の集合の、いちばん広い幅
fn turning(s: &SetE) -> Result<Pair, String> {
    let Some(f) = crate::views::convexity::body::read(s)? else { return Err(EMPTY.into()) };
    let Some((w, [p, q])) = crate::views::convexity::widest(&f.shape) else { return Ok(Pair::endless()) };
    let ends = [p, q].map(|p| p.map(|v| Num::of(tidy(v))).to_vec());
    // 縁が全部入る（閉じて有界な）集合なら取られる。そうでなければ、その 2 点を調べる
    let taken = match (f.open, f.rough) {
        (false, false) => Some(true),
        (true, false) => ends.iter().map(|p| inside(p, s)).reduce(|a, b| if a == Some(false) || b == Some(false) { None } else { a.and(b) }).flatten(),
        _ => None,
    };
    Ok(Pair { value: Some(Num::of(tidy(w))), ends: Some(ends), taken, rough: true })
}

// ---------------------------------------------------------------------------
// 集合どうしの距離
// ---------------------------------------------------------------------------

/// 集合どうしの距離。空集合なら誤り
pub(super) fn gap(a: &SetE, b: &SetE) -> Result<Pair, String> {
    const NONE: &str = "空集合までの距離はありません";
    let (k, l) = (super::dims(a)?, super::dims(b)?);
    if k == 0 || l == 0 {
        return Err(NONE.into());
    }
    if k != l {
        return Err(format!("距離を測る 2 つの集合の、点の成分の数が違います（{k} 個と {l} 個）"));
    }
    let closest = |v: Vec<Pair>| v.into_iter().reduce(|a, b| a.better(b, false)).ok_or_else(|| NONE.to_string());
    if k == 1 {
        if let (Some(p), Some(q)) = (shape::segments(a), shape::segments(b)) {
            return closest(p.iter().flat_map(|p| q.iter().map(|q| segments(p, q))).collect());
        }
    }
    if let (Some(p), Some(q)) = (shape::points(a), shape::points(b)) {
        return closest(p.iter().flat_map(|p| q.iter().map(|q| Pair::of(between(p, q), [p.clone(), q.clone()], Some(true)))).collect());
    }
    if k == 2 {
        if let (Some(p), Some(q)) = (shape::bodies(a), shape::bodies(b)) {
            return closest(p.iter().flat_map(|p| q.iter().map(|q| nearest(p, q))).collect());
        }
    }
    // 直積どうしは、因子ごとの距離
    if let (Some(p), Some(q)) = (shape::factors(a), shape::factors(b)) {
        if p.len() == q.len() && p.len() > 1 && p.iter().zip(&q).all(|(p, q)| super::dims(p).ok() == super::dims(q).ok()) {
            let each = p.iter().zip(&q).map(|(p, q)| gap(p, q)).collect::<Result<Vec<_>, _>>()?;
            let taken = each.iter().map(|p| p.taken).reduce(|a, b| if a == Some(false) || b == Some(false) { Some(false) } else { a.and(b) }).flatten();
            let side = |k: usize| -> Option<Vec<Num>> { Some(each.iter().map(|p| p.ends.as_ref().map(|e| e[k].clone())).collect::<Option<Vec<_>>>()?.concat()) };
            let value = length(&each.iter().filter_map(|p| p.value.clone()).collect::<Vec<_>>());
            return Ok(Pair { value: Some(value), ends: side(0).zip(side(1)).map(|(a, b)| [a, b]), taken, rough: each.iter().any(|p| p.rough) });
        }
    }
    for (near, other) in [(a, b), (b, a)] {
        if let Some(p) = over(near, other, k) {
            return p;
        }
    }
    Err(APART.into())
}

/// 区間どうし
fn segments(p: &Seg, q: &Seg) -> Pair {
    let zero = |v: Num, taken: bool| Pair::of(Num::whole(0), [vec![v.clone()], vec![v]], Some(taken));
    let (first, second, swapped) = match (&p.lo, &q.lo) {
        (Some(a), Some(b)) if b.0.cmp(&a.0) == Ordering::Less => (q, p, true),
        (Some(_), None) => (q, p, true),
        _ => (p, q, false),
    };
    // 左のものの右の端から、右のものの左の端まで
    if let (Some((h, x)), Some((l, y))) = (&first.hi, &second.lo) {
        match l.cmp(h) {
            Ordering::Greater => {
                let ends = if swapped { [vec![l.clone()], vec![h.clone()]] } else { [vec![h.clone()], vec![l.clone()]] };
                return Pair::of(l.sub(h), ends, Some(!x && !y));
            }
            Ordering::Equal => return zero(h.clone(), !x && !y),
            Ordering::Less => {}
        }
    }
    // 重なる: 共通の区間の真ん中
    let common = shape::common(std::slice::from_ref(p), std::slice::from_ref(q));
    let at = match common.first() {
        Some(Seg { lo: Some((a, _)), hi: Some((b, _)) }) => a.add(b).div(&Num::whole(2)),
        Some(Seg { lo: Some((a, _)), .. }) => a.add(&Num::whole(1)),
        Some(Seg { hi: Some((b, _)), .. }) => b.sub(&Num::whole(1)),
        _ => Num::whole(0),
    };
    zero(at, !common.is_empty())
}

fn dot(a: &P2, b: &P2) -> Num {
    a[0].mul(&b[0]).add(&a[1].mul(&b[1]))
}

/// 向き a→b から見た p の側
fn side(a: &P2, b: &P2, p: &P2) -> Ordering {
    let (d, e) = (minus(b, a), minus(p, a));
    let (l, r) = (d[0].mul(&e[1]), d[1].mul(&e[0]));
    l.sub(&r).sign_at(l.v.abs().max(r.v.abs()))
}

/// 太らせた凸多角形どうし
fn nearest(p: &Body, q: &Body) -> Pair {
    let edges = |b: &Body| -> Vec<(usize, usize)> { if b.v.len() < 3 { vec![(0, b.v.len() - 1)] } else { (0..b.v.len()).map(|k| (k, (k + 1) % b.v.len())).collect() } };
    let same = |at: &P2, taken: Option<bool>| Pair::of(Num::whole(0), [at.to_vec(), at.to_vec()], taken);
    // 中に頂点がある
    for (a, b) in [(p, q), (q, p)] {
        if b.v.len() > 2 {
            let halves = b.halves();
            if let Some(v) = a.v.iter().find(|v| halves.iter().all(|h| h.side(v) == Ordering::Less)) {
                return same(v, Some(true));
            }
        }
    }
    // 辺が途中で交わる
    for (a, b) in edges(p) {
        for (c, d) in edges(q) {
            let (a, b, c, d) = (&p.v[a], &p.v[b], &q.v[c], &q.v[d]);
            let across = |x: Ordering, y: Ordering| x != Ordering::Equal && y == x.reverse();
            if across(side(a, b, c), side(a, b, d)) && across(side(c, d, a), side(c, d, b)) {
                let (u, v, w) = (minus(b, a), minus(d, c), minus(c, a));
                let cross = |a: &P2, b: &P2| a[0].mul(&b[1]).sub(&a[1].mul(&b[0]));
                let t = cross(&w, &v).div(&cross(&u, &v));
                return same(&[0, 1].map(|k| a[k].add(&u[k].mul(&t))), Some(true));
            }
        }
    }
    // 頂点から、相手の辺まで
    let mut best: Option<(Num, [P2; 2], [bool; 2])> = None;
    for (a, b, back) in [(p, q, false), (q, p, true)] {
        for (v, own) in a.v.iter().zip(&a.vin) {
            for (c, d) in edges(b) {
                let u = minus(&b.v[d], &b.v[c]);
                let size = dot(&u, &u);
                let t = if size.is_zero() { Num::whole(0) } else { dot(&minus(v, &b.v[c]), &u).div(&size) };
                let (foot, other) = if t.sign_at(1.0) != Ordering::Greater {
                    (b.v[c].clone(), b.vin[c])
                } else if t.cmp(&Num::whole(1)) != Ordering::Less {
                    (b.v[d].clone(), b.vin[d])
                } else {
                    ([0, 1].map(|k| b.v[c][k].add(&u[k].mul(&t))), b.ein[c])
                };
                let far = between(v, &foot);
                let (ends, inside) = if back { ([foot, v.clone()], [other, *own]) } else { ([v.clone(), foot], [*own, other]) };
                let nearer = best.as_ref().is_none_or(|b| match far.cmp(&b.0) {
                    Ordering::Less => true,
                    Ordering::Equal => inside == [true, true] && b.2 != [true, true],
                    Ordering::Greater => false,
                });
                if nearer {
                    best = Some((far, ends, inside));
                }
            }
        }
    }
    let Some((far, [a, b], inside)) = best else { return Pair::endless() };
    let own = |b: &Body, core: bool| if b.r.is_zero() { core } else { b.rim };
    let left = far.sub(&p.r).sub(&q.r);
    match left.sign_at(far.v.abs().max(p.r.v).max(q.r.v)) {
        Ordering::Greater => {
            let d = minus(&b, &a);
            let step = |at: &P2, r: &Num, sign: i32| if r.is_zero() { at.to_vec() } else { [0, 1].map(|k| at[k].add(&d[k].div(&far).mul(r).mul(&Num::whole(sign)))).to_vec() };
            Pair::of(left, [step(&a, &p.r, 1), step(&b, &q.r, -1)], Some(own(p, inside[0]) && own(q, inside[1])))
        }
        Ordering::Equal => {
            // 触れる所。ほかの共通の点が無いとまでは言わない
            let at = if far.is_zero() { a.clone() } else { [0, 1].map(|k| a[k].add(&minus(&b, &a)[k].div(&far).mul(&p.r))) };
            same(&at, (own(p, inside[0]) && own(q, inside[1])).then_some(true))
        }
        // 丸い縁の中まで重なる
        Ordering::Less => {
            let k = if far.is_zero() { Num::whole(0) } else { p.r.div(&p.r.add(&q.r)) };
            same(&[0, 1].map(|j| a[j].add(&minus(&b, &a)[j].mul(&k))), Some(true))
        }
    }
}

/// `near` までの距離の式の、`other` の上での下限
fn over(near: &SetE, other: &SetE, k: usize) -> Option<Result<Pair, String>> {
    let names: Vec<Expr> = (0..k).map(|i| Expr::Var(format!("gap{}", ["one", "two", "three"].get(i).copied().unwrap_or("more")))).collect();
    if k > 3 {
        return None;
    }
    let size = super::dist::closed(&names, near)??;
    let params = crate::expand::sliders();
    // 曲線の像は、その文字を動かす
    let (size, cond, curve) = match opened(other)? {
        SetE::Builder { point, cond } if crate::bound::distinct_names(&point).is_none() => {
            let at = crate::logic::components(&point);
            let put = |v: &str| names.iter().position(|n| matches!(n, Expr::Var(m) if m == v)).and_then(|i| at.get(i).cloned());
            (size.substitute(&put), (*cond).clone(), true)
        }
        s => (size, crate::logic::member(&crate::logic::tuple_of(names.clone()), &s, &crate::expand::set_def).ok()?, false),
    };
    let size = crate::expand::expand(&size, &params).ok()?;
    let best = match crate::relation::optimum::over(&size, &cond, &params, false, false)? {
        Ok(b) => b,
        Err(_) => return None,
    };
    if !best.value.is_finite() {
        return None;
    }
    let value = if best.value.abs() < 1e-9 { 0.0 } else { tidy(best.value) };
    // 近づくだけの下限は、探した値が下限そのものとは限らない
    if best.open && value != 0.0 {
        return None;
    }
    let touching = value == 0.0 && best.attained != crate::relation::judge::Tri::In;
    if touching {
        crate::expand::add_note("いくらでも近づくので 0 とみた、数値での値");
    }
    let at = (!curve && best.at.len() == k && !best.open).then(|| best.at.iter().map(|v| Num::of(tidy(*v))).collect::<Vec<_>>());
    // 相手の足は、距離の式の傾きの向き
    let foot = |p: &Vec<Num>| -> Option<Vec<Num>> {
        let d: Option<Vec<f64>> = names
            .iter()
            .map(|n| {
                let Expr::Var(n) = n else { return None };
                let e = crate::diff::diff(&size, n).ok()?;
                super::number(&e.substitute(&|v: &str| names.iter().position(|m| matches!(m, Expr::Var(m) if m == v)).map(|i| p[i].expr()))).map(|v| v.v)
            })
            .collect();
        let v: Vec<Num> = p.iter().zip(d?).map(|(p, d)| Num::of(tidy(p.v - value * d))).collect();
        v.iter().all(|v| v.v.is_finite()).then_some(v)
    };
    let ends = at.and_then(|p| foot(&p).map(|q| [q, p]));
    Some(Ok(Pair { value: Some(Num::of(value)), ends, taken: None, rough: true }))
}

// ---------------------------------------------------------------------------
// 命令の値
// ---------------------------------------------------------------------------

/// 引数の集合
pub(super) fn set_of(e: &Expr) -> Result<SetE, String> {
    let Expr::Var(name) = e else { return Err("diam の中は、集合にしてください".into()) };
    crate::expand::set_def(name).ok_or_else(|| super::reason(name).unwrap_or_default())
}

/// 点の文
fn point_text(p: &[Num]) -> String {
    let v: Vec<String> = p.iter().map(|v| number_text(v.v)).collect();
    if v.len() == 1 { v[0].clone() } else { format!("({})", v.join(", ")) }
}

/// 知らせる文
fn tell(p: &Pair, farthest: bool) {
    // 数値で探した点は、探した細かさまで
    let round = |v: &Num| if p.rough { Num::of((v.v * 1e5).round() / 1e5 + 0.0) } else { v.clone() };
    let point_text = |p: &[Num]| point_text(&p.iter().map(round).collect::<Vec<_>>());
    let note = crate::expand::add_note;
    if p.value.is_none() {
        note("有界でないので、直径は ∞");
        return;
    }
    if p.rough {
        crate::expand::mark_numeric();
    }
    let zero = p.value.as_ref().is_some_and(Num::is_zero);
    match (p.taken, &p.ends) {
        (Some(true), Some([a, b])) if farthest && !zero => note(&format!("{} と {} の 2 点で取る", point_text(a), point_text(b))),
        (Some(true), Some([a, b])) if !farthest && !zero => note(&format!("{} と {} の 2 点で取る", point_text(a), point_text(b))),
        (Some(true), Some([a, _])) if !farthest => note(&format!("共通の点 {} がある", point_text(a))),
        (Some(false), _) if farthest => note("上限で、取られない（端の点が集合に入らない）"),
        (Some(false), _) if zero => note("下限で、取られない（共通の点は無いが、いくらでも近づく）"),
        (Some(false), _) => note("下限で、取られない（端の点が集合に入らない）"),
        _ => {}
    }
}

fn answer(p: &Pair, farthest: bool) -> Expr {
    tell(p, farthest);
    p.value.as_ref().map_or(Expr::Num(f64::INFINITY), Num::expr)
}

/// `@setdiam(⟬A⟭)` の値
pub(super) fn value(args: &[Expr]) -> Result<Val, String> {
    let [set] = args else { return Err("直径は diam(A) の形で書いてください".into()) };
    Ok(Val::S(answer(&diameter(&set_of(set)?)?, true)))
}

/// `@setdist(⟬A⟭,⟬B⟭)` の値
pub(super) fn gap_value(a: &Expr, b: &Expr) -> Result<Val, String> {
    Ok(Val::S(answer(&gap(&set_of(a)?, &set_of(b)?)?, false)))
}

/// 直径・距離だけの行の絵: 取る（近づく）2 点を結ぶ線。端は、集合に入る点なら ●、入らなければ ○。
/// 名前でなくその場に書いた集合は、ほかの行に絵が無いので、集合もうすく描く
pub(super) fn row(row: &Row) -> Option<Result<Shaped, String>> {
    let farthest = row.source.starts_with("@setdiam(");
    if !farthest && !row.source.starts_with("@setdist(") {
        return None;
    }
    let e = crate::parser::parse_with(row.source, &crate::expand::names()).ok()?;
    let Expr::Op { op, args } = &e else { return None };
    let sets = match (op.as_str(), args.as_slice()) {
        ("setdiam", [a]) => set_of(a).map(|a| vec![a]),
        ("setdist", [a, b]) if matches!(a, Expr::Var(n) if super::is_made(n)) => set_of(a).and_then(|a| Ok(vec![a, set_of(b)?])),
        _ => return None,
    };
    let sets = match sets {
        Ok(v) => v,
        Err(e) => return Some(Err(e)),
    };
    let pair = match crate::expand::isolated(|| if farthest { diameter(&sets[0]) } else { gap(&sets[0], &sets[1]) }) {
        Ok(p) => p,
        Err(e) => return Some(Err(e)),
    };
    super::super::note_sliders(&shown(row.source), row.params);
    // 値は今までの道が出す。値の高さの平面・線の代わりに、この絵を見せる
    crate::expand::set_kind(if farthest { "集合の直径" } else { "集合どうしの距離" }.into());
    let mut scene = Scene { value_only: true, ..Default::default() };
    if let Some([p, q]) = &pair.ends {
        let at = |p: &[Num]| row.place(&p.iter().map(|v| v.v).collect::<Vec<_>>());
        let (a, b) = (at(p), at(q));
        if a != b {
            scene.line(Layer::new(Role::Result, &[a, b]));
        }
        let role = if pair.taken == Some(false) { Role::Open } else { Role::Closed };
        scene.point(Layer::new(role, &if a == b { vec![a] } else { vec![a, b] }));
        if let Some(v) = pair.value.as_ref().filter(|_| a != b) {
            // 線と重ならないように、中ほどから少し横に
            let mid = [0, 1, 2].map(|k| 0.5 * (a[k] + b[k]));
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let far = dx.hypot(dy).max(1e-300);
            let off = 0.03 * (row.view[1] - row.view[0]).abs();
            let side = if dx < 0.0 { -1.0 } else { 1.0 };
            let text = number_text((v.v * 1e6).round() / 1e6);
            scene.labels.push(Label { at: [mid[0] - side * off * dy / far, mid[1] + side * off * dx / far, mid[2]], text, role: Role::Result });
        }
    }
    let mut out = scene;
    // その場に書いた集合の縁
    if row.flat && row.draw {
        for (k, a) in args.iter().enumerate() {
            let own = matches!(a, Expr::Var(n) if super::shown_name(n).is_none());
            if own {
                outline(row, &sets[k], &mut out);
            }
        }
    }
    Some(Ok(Shaped::Over(out)))
}

/// 包んだ文を、読める文に（スライダーを数えるため）
fn shown(source: &str) -> String {
    let chars: Vec<char> = source.chars().collect();
    let mut out = String::new();
    let mut k = 0;
    while k < chars.len() {
        match (chars[k] == super::OPEN_VALUE).then(|| super::token(&chars, k)).flatten() {
            Some((name, end)) => {
                out.push_str(super::content(&name).unwrap_or_default());
                k = end + 1;
            }
            None => {
                out.push(chars[k]);
                k += 1;
            }
        }
    }
    out
}

/// 区間・太らせた凸多角形の縁
fn outline(row: &Row, s: &SetE, scene: &mut Scene) {
    let mut line: Vec<[f64; 3]> = Vec::new();
    let [x0, x1, y0, y1, ..] = row.view;
    if let Some(v) = shape::segments(s) {
        for p in v {
            let end = |e: &Option<(Num, bool)>, far: f64| e.as_ref().map_or(far, |e| e.0.v);
            line.extend([row.place(&[end(&p.lo, x0)]), row.place(&[end(&p.hi, x1)]), BREAK]);
        }
    } else if let Some(v) = shape::bodies(s) {
        for b in v {
            let n = b.v.len();
            let turn = std::f64::consts::TAU;
            // 太らせた縁は、支持線の触れる点を 1 周つなぐ
            let steps = if b.r.is_zero() { 0 } else { 180 };
            if steps == 0 {
                line.extend((0..=n).map(|k| row.place(&[b.v[k % n][0].v, b.v[k % n][1].v])));
            } else {
                line.extend((0..=steps).map(|k| {
                    let t = turn * f64::from(k) / f64::from(steps);
                    let (c, d) = (t.cos(), t.sin());
                    let far = b.v.iter().max_by(|p, q| (p[0].v * c + p[1].v * d).total_cmp(&(q[0].v * c + q[1].v * d)));
                    far.map_or(BREAK, |p| row.place(&[p[0].v + b.r.v * c, p[1].v + b.r.v * d]))
                }));
            }
            line.push(BREAK);
        }
    }
    let _ = (y0, y1);
    if !line.is_empty() {
        scene.line(Layer::new(Role::Aux, &line));
    }
}

/// 厳密値の道に渡す式（ここの命令でなければ None）
pub(crate) fn exact_form(x: &mut Expander, op: &str, args: &[Expr]) -> Option<Result<Expr, String>> {
    let ready = |p: Result<Pair, String>| {
        let p = p?;
        match &p.value {
            None => Err("値が ∞ です".into()),
            Some(_) if p.rough => Err("数値で探した値です".into()),
            Some(v) => Ok(v.expr()),
        }
    };
    match (op, args) {
        ("setdiam", [set]) => Some(ready(set_of(set).and_then(|s| diameter(&s)))),
        ("setdist", [a, b]) if matches!(a, Expr::Var(n) if super::is_made(n)) => Some(ready(set_of(a).and_then(|a| gap(&a, &set_of(b)?)))),
        ("setdist", [_, _]) => Some(match super::dist::value(x, args) {
            Ok(Val::S(e)) => Ok(e),
            Ok(_) => Err("距離の値が数になりません".into()),
            Err(e) => Err(e),
        }),
        _ => None,
    }
}
