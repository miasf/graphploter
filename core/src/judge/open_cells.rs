//! 多項式の不等式の「ならば」$\forall x,y\ (x^4+y^4\le1\Rightarrow x^2+y^2\le2)$ を、次数によらず、平面を升目に分けて。
//!
//! 反例の集合は $S=\{A\ \text{が成り立ち、結論の 1 つ}\ q\le0\ \text{が崩れる}\}=A\cap\{q>0\}$。
//!
//! - 条件 $A$ のうち等号つきの $g\le0$ がどれも凸関数で、全部が $g<0$ になる点があるなら、$A$ の点はどれも、$g<0$ の点の極限になる。
//!   $\{q>0\}$ と、等号の無い条件は開いているので、$S$ が空でなければ、全部の不等式を $<$・$>$ にした**開いた集合**も空でない
//! - 開いた集合の点は、境の曲線の無い升目の中で探せば足りる: $x$ の側は、判別式・最高次の係数・終結式の根で分けた区間ごとに
//!   有理数を 1 つ、その縦の線の上でも根の間に有理数を 1 つ。その点での符号は分数の計算で正確に決まる
//!
//! 絶対値は、中身の符号の選び方ごとに外す（中身が 0 の所は薄いので、開いた集合が空かには関係しない）。どれかの前提が言えなければ答えない

use crate::eval::Params;
use crate::exact::mpoly::MPoly;
use crate::exact::num::{self, Rat};
use crate::exact::poly::{self, Poly};
use crate::exact::rational_int::resultant;
use crate::exact::{roots, Budget};
use crate::functions::Func;
use crate::parser::{BinOp, Expr, Formula, Rel, SetE};

pub(super) const WHY: &str = "境の曲線で平面を升目に分け、どの升目の点でも（分数の計算で）成り立つことを確かめた";

/// 不等式 `small < large`（`open` でなければ ≤）
#[derive(Clone, Debug)]
pub(super) struct Less {
    pub small: Expr,
    pub large: Expr,
    pub open: bool,
}

/// 調べる多項式の数・次数・絶対値の数の目安（時間の守り。超えれば決めない）
const POLYS: usize = 10;
const DEGREE: u32 = 14;
const FOLDS: usize = 4;

pub(super) fn minus(a: &Expr, b: &Expr) -> Expr {
    Expr::Bin(BinOp::Sub, Box::new(a.clone()), Box::new(b.clone()))
}

/// 「かつ」でつないだ不等式の並び（「または」は並びの並び）。ほかの形は None
pub(super) fn cases(f: &Formula, depth: usize) -> Option<Vec<Vec<Less>>> {
    if depth > 12 {
        return None;
    }
    let go = |f: &Formula| cases(f, depth + 1);
    Some(match f {
        Formula::True => vec![Vec::new()],
        Formula::Chain(c) => {
            let mut out = Vec::new();
            for (w, r) in c.exprs.windows(2).zip(&c.rels) {
                let (small, large) = match r {
                    Rel::Lt | Rel::Le => (&w[0], &w[1]),
                    Rel::Gt | Rel::Ge => (&w[1], &w[0]),
                    Rel::Eq => return None,
                };
                // ∞ との比べは、いつも成り立つ向きだけ
                if small.infinity_sign() == Some(-1) || large.infinity_sign() == Some(1) {
                    continue;
                }
                if small.infinity_sign().is_some() || large.infinity_sign().is_some() {
                    return None;
                }
                out.push(Less { small: small.clone(), large: large.clone(), open: matches!(r, Rel::Lt | Rel::Gt) });
            }
            vec![out]
        }
        Formula::And(v) => {
            let mut out = vec![Vec::new()];
            for f in v {
                let more = go(f)?;
                out = out.iter().flat_map(|a: &Vec<Less>| more.iter().map(move |b| [a.clone(), b.clone()].concat())).collect();
                (out.len() <= 16).then_some(())?;
            }
            out
        }
        Formula::Or(v) => v.iter().map(go).collect::<Option<Vec<_>>>()?.concat(),
        Formula::Not(g) => {
            let Formula::Chain(c) = &**g else { return None };
            let ([a, b], [r]) = (c.exprs.as_slice(), c.rels.as_slice()) else { return None };
            let r = match r {
                Rel::Lt => Rel::Ge,
                Rel::Le => Rel::Gt,
                Rel::Gt => Rel::Le,
                Rel::Ge => Rel::Lt,
                Rel::Eq => return None,
            };
            go(&Formula::Chain(crate::parser::Chain { exprs: vec![a.clone(), b.clone()], rels: vec![r], pos: vec![0; 2] }))?
        }
        Formula::In(p, s) => match (p, s) {
            (Expr::Tuple(v), SetE::Product(sets)) if v.len() == sets.len() => go(&Formula::And(v.iter().zip(sets).map(|(p, s)| Formula::In(p.clone(), s.clone())).collect()))?,
            (_, SetE::Numbers('ℝ')) => vec![Vec::new()],
            (p, SetE::Interval { lo, hi, lo_open, hi_open }) if !matches!(p, Expr::Tuple(_)) => {
                let rel = |open: bool| if open { Rel::Lt } else { Rel::Le };
                go(&Formula::Chain(crate::parser::Chain { exprs: vec![lo.clone(), p.clone(), hi.clone()], rels: vec![rel(*lo_open), rel(*hi_open)], pos: vec![0; 3] }))?
            }
            _ => {
                let open = crate::logic::member(p, s, &crate::expand::set_def).ok()?;
                (open != *f).then_some(())?;
                go(&open)?
            }
        },
        _ => return None,
    })
}

/// 式の中の絶対値の中身（内側から）
fn folds(e: &Expr, out: &mut Vec<Expr>) {
    fn walk(e: &Expr, out: &mut Vec<Expr>) {
        match e {
            Expr::Call(f, v) => {
                v.iter().for_each(|a| walk(a, out));
                if *f == Func::Abs && v.len() == 1 && !out.contains(&v[0]) {
                    out.push(v[0].clone());
                }
            }
            Expr::Neg(a) => walk(a, out),
            Expr::Bin(_, a, b) => {
                walk(a, out);
                walk(b, out);
            }
            _ => {}
        }
    }
    walk(e, out);
}

pub(super) struct Plane<'a> {
    pub names: &'a [String],
    pub params: &'a Params,
}

impl Plane<'_> {
    pub fn poly(&self, e: &Expr) -> Option<MPoly> {
        // 符号を使うので、係数はそのまま（最高次の係数で割って整えない）
        let p = crate::varieties::pieces::fraction(e, self.names, self.params)?.poly()?;
        let terms: Option<crate::exact::terms::Terms> = p.t.iter().map(|(e, c)| Some((e.clone(), c.as_rational()?))).collect();
        let p = MPoly { n: p.n, t: terms? };
        let low = p.t.keys().all(|e| e.iter().sum::<u32>() <= DEGREE);
        low.then_some(p)
    }

    /// 全部の多項式が負になる点があるか
    fn meets(&self, all: &[MPoly], budget: &Budget) -> Option<bool> {
        let mut list: Vec<MPoly> = Vec::new();
        for p in all {
            if let Some(c) = p.as_constant() {
                if num::sign(&c) >= 0 {
                    return Some(false);
                }
                continue;
            }
            if !list.contains(p) {
                list.push(p.clone());
            }
        }
        if list.is_empty() {
            return Some(true);
        }
        (list.len() <= POLYS).then_some(())?;
        // 縦の線の上の 1 変数の多項式（文字 0 に x）
        let down = |p: &MPoly, x: &Rat| -> Poly {
            let mut v = vec![Rat::ZERO; p.deg_in(1) as usize + 1];
            for (e, c) in &p.t {
                v[e[1] as usize] += (0..e[0]).fold(c.clone(), |s, _| s * x.clone());
            }
            Poly::new(v)
        };
        // x の区間を分ける多項式
        let mut walls: Vec<Poly> = Vec::new();
        let mut keep = |p: Poly| -> Option<()> {
            (!p.is_zero()).then_some(())?;
            if p.deg() > 0 {
                walls.push(p);
            }
            Some(())
        };
        let tall: Vec<&MPoly> = list.iter().filter(|p| p.deg_in(1) > 0).collect();
        for p in list.iter().filter(|p| p.deg_in(1) == 0) {
            let mut v = vec![Rat::ZERO; p.deg_in(0) as usize + 1];
            p.t.iter().for_each(|(e, c)| v[e[0] as usize] = c.clone());
            keep(Poly::new(v))?;
        }
        for (k, p) in tall.iter().enumerate() {
            let top = p.deg_in(1);
            let mut lead = vec![Rat::ZERO; p.deg_in(0) as usize + 1];
            p.t.iter().filter(|(e, _)| e[1] == top).for_each(|(e, c)| lead[e[0] as usize] = c.clone());
            keep(Poly::new(lead))?;
            if top > 1 {
                keep(eliminated(p, None, &down)?)?;
            }
            for q in &tall[k + 1..] {
                keep(eliminated(p, Some(q), &down)?)?;
            }
        }
        let wall = walls.iter().fold(Poly::constant(Rat::ONE), |a, p| {
            let p = simple(p);
            let g = poly::gcd(&a, &p);
            a.mul(&p.divrem(&g).0)
        });
        for x in between(&wall, budget)? {
            let lines: Vec<Poly> = list.iter().map(|p| down(p, &x)).collect();
            let wall = lines.iter().filter(|p| p.deg() > 0).fold(Poly::constant(Rat::ONE), |a, p| {
                let p = simple(p);
                let g = poly::gcd(&a, &p);
                a.mul(&p.divrem(&g).0)
            });
            for y in between(&wall, budget)? {
                if lines.iter().all(|p| num::sign(&p.eval(&y)) < 0) {
                    return Some(true);
                }
            }
        }
        Some(false)
    }
}

/// 重根を除いた多項式
pub(super) fn simple(p: &Poly) -> Poly {
    let g = poly::gcd(p, &p.deriv());
    if g.deg() > 0 { p.divrem(&g).0 } else { p.clone() }
}

/// 文字 1 を消した終結式（`q` が無ければ、導関数との終結式）。恒等的に 0 なら 0 の多項式
pub(super) fn eliminated(p: &MPoly, q: Option<&MPoly>, down: &dyn Fn(&MPoly, &Rat) -> Poly) -> Option<Poly> {
    let total = |p: &MPoly| p.t.keys().map(|e| e.iter().sum::<u32>()).max().unwrap_or(0) as usize;
    let most = total(p) * q.map_or(total(p), total);
    let (mut xs, mut ys, mut k) = (Vec::new(), Vec::new(), 0i64);
    while xs.len() <= most {
        let x = Rat::from(k);
        k = if k > 0 { -k } else { 1 - k };
        let a = down(p, &x);
        let b = q.map_or_else(|| a.deriv(), |q| down(q, &x));
        let high = q.map_or(p.deg_in(1) - 1, |q| q.deg_in(1));
        // 最高次の係数が 0 になる所では、終結式の値にならない
        if a.deg() == i64::from(p.deg_in(1)) && b.deg() == i64::from(high) {
            ys.push(resultant(&a, &b));
            xs.push(x);
        }
        (k.unsigned_abs() as usize <= 4 * most + 200).then_some(())?;
    }
    Some(poly::interpolate(&xs, &ys))
}

/// 実根で分けた開いた区間ごとの、有理数の点
pub(super) fn between(p: &Poly, budget: &Budget) -> Option<Vec<Rat>> {
    if p.deg() < 1 {
        return Some(vec![Rat::ZERO]);
    }
    let mut list = roots::isolate(p, budget).ok()?;
    list.sort_by(|a, b| a.lo.cmp(&b.lo));
    let two = Rat::from(2);
    let (Some(first), Some(last)) = (list.first().cloned(), list.last().cloned()) else { return Some(vec![Rat::ZERO]) };
    let mut out = vec![first.lo - Rat::ONE];
    for k in 1..list.len() {
        // 隣の根の区間が離れるまで縮める
        let mut width = Rat::ONE;
        let (mut a, mut b) = (list[k - 1].clone(), list[k].clone());
        for _ in 0..200 {
            if a.hi < b.lo {
                break;
            }
            width = width / two.clone();
            a = roots::refine(p, &a, &width, budget).ok()?;
            b = roots::refine(p, &b, &width, budget).ok()?;
        }
        (a.hi < b.lo).then_some(())?;
        out.push((a.hi + b.lo) / two.clone());
    }
    out.push(last.hi + Rat::ONE);
    Some(out)
}

/// 文が真と示せるか。当てはまらない・決まらないときは None（偽なら Some(false)）
pub(super) fn decide(f: &Formula, params: &Params) -> Option<bool> {
    let mut names = Vec::new();
    let mut now = f;
    while let Formula::Quant { exists: false, var, range, body } = now {
        let whole = matches!(range.as_deref(), None | Some(SetE::Numbers('ℝ'))) || matches!(range.as_deref(), Some(SetE::Interval { lo, hi, .. }) if lo.infinity_sign() == Some(-1) && hi.infinity_sign() == Some(1));
        if !whole || names.contains(var) || params.contains_key(var) {
            return None;
        }
        names.push(var.clone());
        now = body;
    }
    if names.len() != 2 {
        return None;
    }
    let (given, claim) = match now {
        Formula::Implies(a, b) => (cases(a, 0)?, cases(b, 0)?),
        _ => return None,
    };
    // 結論は「かつ」だけ
    let [claim] = <[Vec<Less>; 1]>::try_from(claim).ok()?;
    let plane = Plane { names: &names, params };
    let budget = Budget::new(20_000_000);
    for a in &given {
        let closed: Vec<&Less> = a.iter().filter(|l| !l.open).collect();
        let bends = |l: &Less| crate::claim::covered::bends(&l.small, &names, true) && crate::claim::covered::bends(&l.large, &names, false);
        if !closed.iter().all(|l| bends(l)) {
            return None;
        }
        // 絶対値の外し方ごとの、負であるべき多項式の並び
        let signed = |own: &[&Less]| -> Option<Vec<Vec<MPoly>>> {
            let mut inside = Vec::new();
            own.iter().for_each(|l| {
                folds(&l.small, &mut inside);
                folds(&l.large, &mut inside);
            });
            (inside.len() <= FOLDS).then_some(())?;
            (0..1u32 << inside.len()).map(|choice| {
                let turned = |k: usize, e: &Expr| if choice >> k & 1 == 1 { Expr::Neg(Box::new(e.clone())) } else { e.clone() };
                fn put(e: &Expr, inside: &[Expr], turned: &dyn Fn(usize, &Expr) -> Expr) -> Expr {
                    e.rewrite(&|x| match x {
                        Expr::Call(Func::Abs, v) if v.len() == 1 => inside.iter().position(|i| *i == v[0]).map(|k| turned(k, &put(&v[0], inside, turned))),
                        _ => None,
                    })
                }
                let mut out = Vec::new();
                for l in own {
                    out.push(plane.poly(&put(&minus(&l.small, &l.large), &inside, &turned))?);
                }
                for (k, e) in inside.iter().enumerate() {
                    out.push(plane.poly(&Expr::Neg(Box::new(turned(k, &put(e, &inside, &turned)))))?);
                }
                Some(out)
            }).collect()
        };
        let any = |own: &[&Less]| -> Option<bool> {
            for all in signed(own)? {
                if plane.meets(&all, &budget)? {
                    return Some(true);
                }
            }
            Some(false)
        };
        // 等号つきの条件の全部が < になる点
        if !closed.is_empty() && !any(&closed)? {
            return None;
        }
        for q in &claim {
            // 結論が q < 0 なら、q = 0 に触れる所も反例。条件が開いていて q が凸（定数でない）なら、内側で最大にならないので、触れない
            if q.open && !(closed.is_empty() && bends(q) && plane.poly(&minus(&q.small, &q.large)).is_some_and(|p| p.as_constant().is_none())) {
                return None;
            }
            let turned = Less { small: q.large.clone(), large: q.small.clone(), open: true };
            let mut own: Vec<&Less> = a.iter().collect();
            own.push(&turned);
            if any(&own)? {
                return Some(false);
            }
        }
    }
    Some(true)
}
