//! 集合の計算（文書 26 の SN18）で、集合を閉じた形（数直線の区間の並び・平面の太らせた凸多角形の並び）に読む所と、形から集合を作る所。
//! 読めない集合は None（閉じた形でない道が受ける）

use std::cmp::Ordering;

use super::convex::{Body, Half, Num, P2};
use crate::diff;
use crate::expand::set_def;
use crate::functions::Func;
use crate::line_set::Span;
use crate::logic::{components, lit_formula, standard_point, tuple_of, Lit, Op};
use crate::parser::{BinOp, Expr, Formula, SetE};

const DEEP: usize = 32;

fn x() -> Expr {
    Expr::Var("x".into())
}

fn y() -> Expr {
    Expr::Var("y".into())
}

// ---------------------------------------------------------------------------
// 数直線
// ---------------------------------------------------------------------------

/// 区間 1 つ（端は値と、含まないか。None は ∞）
#[derive(Debug, Clone)]
pub struct Seg {
    pub lo: Option<(Num, bool)>,
    pub hi: Option<(Num, bool)>,
}

impl Seg {
    pub fn point(v: Num) -> Seg {
        Seg { lo: Some((v.clone(), false)), hi: Some((v, false)) }
    }

    pub fn of_span(s: &Span) -> Seg {
        let end = |v: f64, open: bool| v.is_finite().then(|| (Num::of(v), open));
        Seg { lo: end(s.lo, s.lo_open), hi: end(s.hi, s.hi_open) }
    }

    fn is_empty(&self) -> bool {
        match (&self.lo, &self.hi) {
            (Some((a, p)), Some((b, q))) => match a.cmp(b) {
                Ordering::Less => false,
                Ordering::Equal => *p || *q,
                Ordering::Greater => true,
            },
            _ => false,
        }
    }

    pub fn as_point(&self) -> Option<&Num> {
        match (&self.lo, &self.hi) {
            (Some((a, false)), Some((b, false))) if a.cmp(b) == Ordering::Equal => Some(a),
            _ => None,
        }
    }

    /// $\{cx+q\}$（$c\ne0$）
    pub fn moved(&self, c: &Num, q: &Num) -> Seg {
        let end = |e: &Option<(Num, bool)>| e.as_ref().map(|(v, open)| (v.mul(c).add(q), *open));
        if c.v > 0.0 { Seg { lo: end(&self.lo), hi: end(&self.hi) } } else { Seg { lo: end(&self.hi), hi: end(&self.lo) } }
    }

    pub fn sum(&self, o: &Seg) -> Seg {
        let end = |a: &Option<(Num, bool)>, b: &Option<(Num, bool)>| a.as_ref().zip(b.as_ref()).map(|((a, p), (b, q))| (a.add(b), *p || *q));
        Seg { lo: end(&self.lo, &o.lo), hi: end(&self.hi, &o.hi) }
    }

    fn meet(&self, o: &Seg) -> Seg {
        let tighter = |a: &Option<(Num, bool)>, b: &Option<(Num, bool)>, side: Ordering| match (a, b) {
            (None, e) | (e, None) => e.clone(),
            (Some(a), Some(b)) => Some(match a.0.cmp(&b.0) {
                Ordering::Equal => (a.0.clone(), a.1 || b.1),
                c if c == side => a.clone(),
                _ => b.clone(),
            }),
        };
        Seg { lo: tighter(&self.lo, &o.lo, Ordering::Greater), hi: tighter(&self.hi, &o.hi, Ordering::Less) }
    }

    /// 全部を含む最小の区間（端は、取られれば含む）
    pub fn hull(segs: &[Seg]) -> Option<Seg> {
        segs.iter().cloned().reduce(|a, b| {
            let wider = |a: &Option<(Num, bool)>, b: &Option<(Num, bool)>, side: Ordering| {
                let (a, b) = (a.as_ref()?, b.as_ref()?);
                Some(match a.0.cmp(&b.0) {
                    Ordering::Equal => (a.0.clone(), a.1 && b.1),
                    c if c == side => a.clone(),
                    _ => b.clone(),
                })
            };
            Seg { lo: wider(&a.lo, &b.lo, Ordering::Less), hi: wider(&a.hi, &b.hi, Ordering::Greater) }
        })
    }

    fn set(&self) -> SetE {
        let end = |e: &Option<(Num, bool)>, inf: f64| e.as_ref().map_or((Expr::Num(inf), true), |(v, open)| (v.expr(), *open));
        let ((lo, lo_open), (hi, hi_open)) = (end(&self.lo, f64::NEG_INFINITY), end(&self.hi, f64::INFINITY));
        if self.lo.is_none() && self.hi.is_none() {
            return SetE::Numbers('ℝ');
        }
        SetE::Interval { lo, hi, lo_open, hi_open }
    }
}

/// 集合の合併（入れ子が深くならないように、半分ずつ）
pub fn union(mut v: Vec<SetE>) -> SetE {
    match v.len() {
        0 => SetE::Empty,
        1 => v.remove(0),
        n => {
            let right = v.split_off(n / 2);
            SetE::Union(Box::new(union(v)), Box::new(union(right)))
        }
    }
}

/// 区間の並び（重なり・順は自由）の集合。点はまとめて書き並べた有限集合に、重なる区間は 1 つにする
pub fn line_set(segs: Vec<Seg>) -> SetE {
    let out = merged(segs);
    let points: Vec<Expr> = out.iter().filter_map(|s| s.as_point().map(Num::expr)).collect();
    let mut sets: Vec<SetE> = if points.is_empty() { Vec::new() } else { vec![SetE::Finite(points)] };
    sets.extend(out.iter().filter(|s| s.as_point().is_none()).map(Seg::set));
    union(sets)
}

/// 区間の並びの補集合
pub fn complement(segs: Vec<Seg>) -> Vec<Seg> {
    let mut out = Vec::new();
    // 前の区間の右の端（None は −∞ から始まる）
    let mut from: Option<Option<(Num, bool)>> = Some(None);
    for s in merged(segs) {
        if let (Some(lo), Some((v, open))) = (from.take(), &s.lo) {
            out.push(Seg { lo, hi: Some((v.clone(), !open)) });
        }
        from = s.hi.map(|(v, open)| Some((v, !open)));
    }
    out.extend(from.map(|lo| Seg { lo, hi: None }));
    out.retain(|s| !s.is_empty());
    out
}

/// 2 つの区間の並びの共通部分（どちらも並べ替えてから、端をたどる）
pub fn common(a: &[Seg], b: &[Seg]) -> Vec<Seg> {
    let (a, b) = (merged(a.to_vec()), merged(b.to_vec()));
    let (mut i, mut j) = (0, 0);
    let mut out = Vec::new();
    while let (Some(p), Some(q)) = (a.get(i), b.get(j)) {
        out.push(p.meet(q));
        // 右の端が先に来る方を進める
        let first = match (&p.hi, &q.hi) {
            (None, _) => false,
            (_, None) => true,
            (Some(x), Some(y)) => match x.0.cmp(&y.0) {
                Ordering::Equal => x.1 || !y.1,
                c => c == Ordering::Less,
            },
        };
        if first { i += 1 } else { j += 1 }
    }
    out.retain(|s| !s.is_empty());
    out
}

/// a が b に含まれるか（どちらも [`merged`] の並び）
pub fn within(a: &[Seg], b: &[Seg]) -> bool {
    common(a, &complement(b.to_vec())).is_empty()
}

/// 重なり・つながる区間を 1 つにして、小さい順に
pub fn merged(mut segs: Vec<Seg>) -> Vec<Seg> {
    segs.retain(|s| !s.is_empty());
    let below = |a: &Seg, b: &Seg| match (&a.lo, &b.lo) {
        (None, None) => Ordering::Equal,
        (None, _) => Ordering::Less,
        (_, None) => Ordering::Greater,
        (Some(a), Some(b)) => a.0.cmp(&b.0).then(a.1.cmp(&b.1)),
    };
    segs.sort_by(below);
    let mut out: Vec<Seg> = Vec::new();
    for s in segs {
        if let Some(last) = out.last_mut() {
            // つながるか: 前の右の端が、次の左の端より右か、同じでどちらかが含む
            let joined = match (&last.hi, &s.lo) {
                (Some((h, p)), Some((l, q))) => match l.cmp(h) {
                    Ordering::Less => true,
                    Ordering::Equal => !(*p && *q),
                    Ordering::Greater => false,
                },
                _ => true,
            };
            if joined {
                last.hi = match (&last.hi, &s.hi) {
                    (Some(a), Some(b)) => Some(match a.0.cmp(&b.0) {
                        Ordering::Equal => (a.0.clone(), a.1 && b.1),
                        Ordering::Greater => a.clone(),
                        Ordering::Less => b.clone(),
                    }),
                    _ => None,
                };
                continue;
            }
        }
        out.push(s);
    }
    out
}

/// 数直線の集合を、区間の並びに読む
pub fn segments(s: &SetE) -> Option<Vec<Seg>> {
    segments_at(s, 0)
}

fn segments_at(s: &SetE, depth: usize) -> Option<Vec<Seg>> {
    if depth > DEEP {
        return None;
    }
    let mut out = match s {
        SetE::Empty => Vec::new(),
        SetE::Finite(v) => v.iter().map(|e| super::number(e).map(Seg::point)).collect::<Option<_>>()?,
        SetE::Interval { lo, hi, lo_open, hi_open } => {
            // 向きが逆の ∞ は空
            if lo.infinity_sign() == Some(1) || hi.infinity_sign() == Some(-1) {
                return Some(Vec::new());
            }
            let end = |e: &Expr, open: bool| if e.infinity_sign().is_some() { Some(None) } else { super::number(e).map(|v| Some((v, open))) };
            vec![Seg { lo: end(lo, *lo_open)?, hi: end(hi, *hi_open)? }]
        }
        SetE::Numbers('ℝ') => vec![Seg { lo: None, hi: None }],
        SetE::Named(n) => segments_at(&set_def(n)?, depth + 1)?,
        SetE::Union(a, b) => {
            let mut v = segments_at(a, depth + 1)?;
            v.extend(segments_at(b, depth + 1)?);
            v
        }
        SetE::Inter(a, b) => {
            let (a, b) = (segments_at(a, depth + 1)?, segments_at(b, depth + 1)?);
            a.iter().flat_map(|p| b.iter().map(|q| p.meet(q))).collect()
        }
        SetE::Builder { point: Expr::Var(v), cond } => {
            if let Formula::In(Expr::Var(w), s) = &**cond {
                if v == w {
                    return segments_at(s, depth + 1);
                }
            }
            let mut out = Vec::new();
            for c in clauses(cond, std::slice::from_ref(v))? {
                let mut here = Seg { lo: None, hi: None };
                for l in c {
                    // a + b v の符号
                    let [k, b, zero @ ..] = poly(&difference(&l)?, [v, ""])?;
                    if !zero.iter().all(Num::is_zero) {
                        return None;
                    }
                    if b.is_zero() {
                        let s = k.sign_at(1.0);
                        if s == Ordering::Greater || s == Ordering::Equal && l.op == Op::Lt || s != Ordering::Equal && l.op == Op::Eq {
                            here = Seg { lo: Some((Num::whole(1), true)), hi: Some((Num::whole(0), true)) };
                        }
                        continue;
                    }
                    let at = Some((k.neg().div(&b), l.op == Op::Lt));
                    let (lo, hi) = match l.op {
                        Op::Eq => (at.clone(), at),
                        _ if b.v > 0.0 => (None, at),
                        _ => (at, None),
                    };
                    here = here.meet(&Seg { lo, hi });
                }
                out.push(here);
            }
            out
        }
        _ => return None,
    };
    out.retain(|s| !s.is_empty());
    Some(out)
}

// ---------------------------------------------------------------------------
// 条件を読む道具
// ---------------------------------------------------------------------------

/// 条件の選言標準形（量化・位相・≠ のあるものは None）
pub fn clauses(cond: &Formula, vars: &[String]) -> Option<Vec<Vec<Lit>>> {
    if crate::logic::has_quantifier(cond, &set_def) || crate::logic::has_topology(cond, &set_def) {
        return None;
    }
    // 外の名前（束縛でない名前）を座標と取り違えない
    let out = crate::logic::clauses(cond, vars, &set_def).ok()?;
    out.iter().flatten().all(|l| l.op != Op::Ne).then_some(out)
}

/// 左 − 右（展開したもの）
pub fn difference(l: &Lit) -> Option<Expr> {
    let sliders = crate::expand::sliders();
    let part = |e: &Expr| crate::expand::expand(e, &sliders).ok();
    Some(diff::sub(part(&l.l)?, part(&l.r)?))
}

/// 変数 2 つの 2 次以下の多項式の係数 [1, x, y, x², xy, y²]
pub fn poly(e: &Expr, vars: [&str; 2]) -> Option<[Num; 6]> {
    let zero = || std::array::from_fn::<Num, 6, _>(|_| Num::whole(0));
    if !vars.iter().any(|v| !v.is_empty() && e.uses_var(v)) {
        let mut p = zero();
        p[0] = super::number(e)?;
        return Some(p);
    }
    let map = |a: [Num; 6], f: &dyn Fn(&Num) -> Num| std::array::from_fn(|k| f(&a[k]));
    let constant = |a: &[Num; 6]| a[1..].iter().all(Num::is_zero);
    let product = |a: &[Num; 6], b: &[Num; 6]| -> Option<[Num; 6]> {
        const DEGREE: [(usize, usize); 6] = [(0, 0), (1, 0), (0, 1), (2, 0), (1, 1), (0, 2)];
        let mut out = zero();
        for (i, p) in a.iter().enumerate().filter(|(_, p)| !p.is_zero()) {
            for (j, q) in b.iter().enumerate().filter(|(_, q)| !q.is_zero()) {
                let d = (DEGREE[i].0 + DEGREE[j].0, DEGREE[i].1 + DEGREE[j].1);
                let k = DEGREE.iter().position(|e| *e == d)?;
                out[k] = out[k].add(&p.mul(q));
            }
        }
        Some(out)
    };
    match e {
        Expr::Var(v) => {
            let mut p = zero();
            p[1 + vars.iter().position(|w| w == v)?] = Num::whole(1);
            Some(p)
        }
        Expr::Neg(a) => Some(map(poly(a, vars)?, &Num::neg)),
        Expr::Bin(op, a, b) => {
            let p = poly(a, vars)?;
            match op {
                BinOp::Add | BinOp::Sub => {
                    let q = poly(b, vars)?;
                    Some(std::array::from_fn(|k| if *op == BinOp::Add { p[k].add(&q[k]) } else { p[k].sub(&q[k]) }))
                }
                BinOp::Mul => product(&p, &poly(b, vars)?),
                BinOp::Div => {
                    let q = poly(b, vars)?;
                    (constant(&q) && !q[0].is_zero()).then(|| map(p, &|c| c.div(&q[0])))
                }
                BinOp::Pow => match super::number(b)?.v {
                    1.0 => Some(p),
                    2.0 => product(&p, &p),
                    _ => None,
                },
            }
        }
        _ => None,
    }
}

/// 式を「多項式の最大」に分ける（|u| は u と −u の最大）。できなければ None
pub fn largest(e: &Expr, vars: [&str; 2]) -> Option<Vec<[Num; 6]>> {
    if let Some(p) = poly(e, vars) {
        return Some(vec![p]);
    }
    let scale = |v: Vec<[Num; 6]>, c: &Num| -> Option<Vec<[Num; 6]>> {
        (c.v >= 0.0 || v.len() == 1).then(|| v.into_iter().map(|p| std::array::from_fn(|k| p[k].mul(c))).collect())
    };
    let sums = |a: Vec<[Num; 6]>, b: Vec<[Num; 6]>| -> Option<Vec<[Num; 6]>> {
        (a.len() * b.len() <= 64).then(|| a.iter().flat_map(|p| b.iter().map(move |q| std::array::from_fn(|k| p[k].add(&q[k])))).collect())
    };
    match e {
        Expr::Neg(a) => scale(largest(a, vars)?, &Num::whole(-1)),
        Expr::Bin(BinOp::Add, a, b) => sums(largest(a, vars)?, largest(b, vars)?),
        Expr::Bin(BinOp::Sub, a, b) => sums(largest(a, vars)?, scale(largest(b, vars)?, &Num::whole(-1))?),
        Expr::Bin(BinOp::Mul, a, b) => match (super_number(a, vars), super_number(b, vars)) {
            (Some(c), _) => scale(largest(b, vars)?, &c),
            (_, Some(c)) => scale(largest(a, vars)?, &c),
            _ => None,
        },
        Expr::Bin(BinOp::Div, a, b) => scale(largest(a, vars)?, &Num::whole(1).div(&super_number(b, vars).filter(|c| !c.is_zero())?)),
        Expr::Bin(BinOp::Pow, a, b) if super::number(b).is_some_and(|k| k.v == 1.0) => largest(a, vars),
        Expr::Call(Func::Abs, a) => {
            let [p] = largest(a.first()?, vars)?.try_into().ok()?;
            Some(vec![std::array::from_fn(|k| p[k].neg()), p])
        }
        Expr::Call(Func::Max, a) => a.iter().map(|a| largest(a, vars)).collect::<Option<Vec<_>>>().map(|v| v.into_iter().flatten().collect()),
        _ => None,
    }
}

fn super_number(e: &Expr, vars: [&str; 2]) -> Option<Num> {
    if vars.iter().any(|v| !v.is_empty() && e.uses_var(v)) { None } else { super::number(e) }
}

// ---------------------------------------------------------------------------
// 平面
// ---------------------------------------------------------------------------

/// 円の内側 $xx(x^2+y^2)+\dots\le0$ の (中心, 半径の 2 乗)
pub fn circle(p: &[Num; 6]) -> Option<(P2, Num)> {
    let a = &p[3];
    if a.v <= 0.0 || a.cmp(&p[5]) != Ordering::Equal || !p[4].is_zero() {
        return None;
    }
    let two = Num::whole(2).mul(a);
    let c = [p[1].neg().div(&two), p[2].neg().div(&two)];
    let r2 = c[0].mul(&c[0]).add(&c[1].mul(&c[1])).sub(&p[0].div(a));
    Some((c, r2))
}

/// 条件が 2 次以下の等式・不等式 1 つなら、その $g$（$g=0$・$g\le0$）と、等式か
pub fn single(cond: &Formula, vars: [&str; 2]) -> Option<([Num; 6], bool)> {
    let c = clauses(cond, &[vars[0].into(), vars[1].into()])?;
    let [lits] = c.as_slice() else { return None };
    let [l] = lits.as_slice() else { return None };
    Some((poly(&difference(l)?, vars)?, l.op == Op::Eq))
}

pub fn half(p: &[Num; 6], strict: bool) -> Option<Half> {
    p[3..].iter().all(Num::is_zero).then(|| Half { n: [p[1].clone(), p[2].clone()], c: p[0].neg(), strict })
}

/// 「かつ」のかたまり 1 つの形: 半平面だけの有界な多角形・円板 1 つ・空。ほかは None
fn clause_body(lits: &[Lit], vars: [&str; 2]) -> Option<Option<Body>> {
    let (mut halves, mut disks) = (Vec::new(), Vec::new());
    for l in lits {
        let mut e = difference(l)?;
        // √u ≤ c は u ≤ c²（c ≥ 0）
        if let Expr::Bin(BinOp::Sub, a, b) = &e {
            if let (Expr::Call(Func::Sqrt, u), Some(c)) = (&**a, super_number(b, vars)) {
                if c.v < 0.0 || c.is_zero() && l.op == Op::Lt {
                    return Some(None);
                }
                e = diff::sub(u.first()?.clone(), c.mul(&c).expr());
            }
        }
        let parts = largest(&e, vars)?;
        for p in &parts {
            if let Some(h) = half(p, l.op == Op::Lt) {
                if l.op == Op::Eq {
                    let [_] = parts.as_slice() else { return None };
                    halves.push(Half { n: [h.n[0].neg(), h.n[1].neg()], c: h.c.neg(), strict: false });
                }
                halves.push(h);
            } else {
                let (c, r2) = circle(p).filter(|_| l.op != Op::Eq)?;
                disks.push((c, r2, l.op == Op::Lt));
            }
        }
    }
    match (halves.is_empty(), disks.as_slice()) {
        (false, []) => Body::of_halves(&halves),
        (true, [(c, r2, strict)]) => Some(match r2.sign_at(1.0) {
            Ordering::Greater => Some(Body::disk(c.clone(), r2.sqrt(), !strict)),
            Ordering::Equal if !strict => Some(Body::point(c.clone())),
            _ => None,
        }),
        _ => None,
    }
}

/// 平面の集合を、太らせた凸多角形の並びに読む
pub fn bodies(s: &SetE) -> Option<Vec<Body>> {
    bodies_at(s, 0)
}

fn bodies_at(s: &SetE, depth: usize) -> Option<Vec<Body>> {
    if depth > DEEP {
        return None;
    }
    Some(match s {
        SetE::Empty => Vec::new(),
        SetE::Named(n) => bodies_at(&set_def(n)?, depth + 1)?,
        SetE::Finite(_) => points(s)?.into_iter().map(|p| p.try_into().ok().map(Body::point)).collect::<Option<_>>()?,
        SetE::Union(a, b) => {
            let mut v = bodies_at(a, depth + 1)?;
            v.extend(bodies_at(b, depth + 1)?);
            v
        }
        SetE::Product(parts) => {
            let [a, b] = parts.as_slice() else { return None };
            let (a, b) = (segments(a)?, segments(b)?);
            let axis = |s: &Seg, flip: bool| -> Option<Body> {
                let ((lo, p), (hi, q)) = (s.lo.clone()?, s.hi.clone()?);
                let at = |v: Num| if flip { [Num::whole(0), v] } else { [v, Num::whole(0)] };
                Body::segment(at(lo), at(hi), !p, !q)
            };
            let (a, b) = (a.iter().map(|s| axis(s, false)).collect::<Option<Vec<_>>>()?, b.iter().map(|s| axis(s, true)).collect::<Option<Vec<_>>>()?);
            a.iter().flat_map(|p| b.iter().map(|q| p.sum(q))).collect()
        }
        SetE::Builder { point, cond } => {
            if let Some(v) = crate::bound::distinct_names(point).filter(|v| v.len() == 2) {
                if let Formula::In(p, s) = &**cond {
                    if p == point {
                        return bodies_at(s, depth + 1);
                    }
                }
                if let Some(b) = rounded(cond) {
                    return Some(b);
                }
                let names = [v[0].to_string(), v[1].to_string()];
                let mut out = Vec::new();
                for c in clauses(cond, &names)? {
                    out.extend(clause_body(&c, [v[0], v[1]])?);
                }
                return Some(out);
            }
            vec![line(point, cond)?]
        }
        _ => return None,
    })
}

/// 線分 {(a + bt, c + dt) ∣ t ∈ 区間}
fn line(point: &Expr, cond: &Formula) -> Option<Body> {
    let qs = components(point);
    let mut vars = Vec::new();
    qs.iter().for_each(|q| q.collect_vars(&mut vars));
    let bound = crate::bound::names(point, cond, &crate::expand::is_slider);
    vars.retain(|v| bound.contains(v));
    let ([_, _], [t]) = (qs.as_slice(), vars.as_slice()) else { return None };
    let on = segments(&SetE::Builder { point: Expr::Var(t.clone()), cond: Box::new(cond.clone()) })?;
    let [Seg { lo: Some((lo, p)), hi: Some((hi, q)) }] = on.as_slice() else { return None };
    let sliders = crate::expand::sliders();
    let mut ends = [Vec::new(), Vec::new()];
    for e in &qs {
        let [k, b, rest @ ..] = poly(&crate::expand::expand(e, &sliders).ok()?, [t, ""])?;
        if !rest.iter().all(Num::is_zero) {
            return None;
        }
        ends[0].push(k.add(&b.mul(lo)));
        ends[1].push(k.add(&b.mul(hi)));
    }
    let [a, b] = ends;
    Body::segment(a.try_into().ok()?, b.try_into().ok()?, !p, !q)
}

/// 有限集合の点（成分の値）
pub fn points(s: &SetE) -> Option<Vec<Vec<Num>>> {
    match s {
        SetE::Finite(v) => v
            .iter()
            .map(|e| {
                let e = match e {
                    Expr::Var(n) => crate::expand::defined_point(n).unwrap_or_else(|| e.clone()),
                    _ => e.clone(),
                };
                components(&e).iter().map(super::number).collect()
            })
            .collect(),
        SetE::Named(n) => points(&set_def(n)?),
        SetE::Builder { point, cond } => match &**cond {
            Formula::In(p, s) if p == point => points(s),
            _ => None,
        },
        SetE::Union(a, b) => {
            let mut v = points(a)?;
            v.extend(points(b)?);
            Some(v)
        }
        _ => segments(s).filter(|_| matches!(s, SetE::Interval { .. }))?.iter().map(|s| s.as_point().map(|v| vec![v.clone()])).collect(),
    }
}

/// 直積の因子
pub fn factors(s: &SetE) -> Option<Vec<SetE>> {
    match s {
        SetE::Product(v) => {
            let mut out = Vec::new();
            for p in v {
                match factors(p) {
                    Some(q) => out.extend(q),
                    None => out.push(p.clone()),
                }
            }
            Some(out)
        }
        SetE::Named(n) => factors(&set_def(n)?),
        SetE::Builder { point, cond } => match &**cond {
            Formula::In(p, s) if p == point => factors(s),
            _ => None,
        },
        _ => None,
    }
}

/// 集合が空か（決められなければ None）
pub fn is_empty(s: &SetE) -> Option<bool> {
    match crate::logic::arity(s, &set_def).ok()? {
        0 => Some(true),
        1 => segments(s).map(|v| v.is_empty()),
        2 => bodies(s).map(|v| v.is_empty()),
        _ => points(s).map(|v| v.is_empty()),
    }
}

// ---------------------------------------------------------------------------
// 形から集合を作る
// ---------------------------------------------------------------------------

/// $a x+b y$
fn linear(n: &P2) -> Expr {
    diff::add(diff::mul(n[0].expr(), x()), diff::mul(n[1].expr(), y()))
}

fn compare(l: Expr, strict: bool, r: Expr) -> Formula {
    lit_formula(Lit { l, op: if strict { Op::Lt } else { Op::Le }, r })
}

fn half_condition(h: &Half) -> Formula {
    compare(linear(&h.n), h.strict, h.c.expr())
}

fn square(e: Expr) -> Expr {
    Expr::Bin(BinOp::Pow, Box::new(e), Box::new(Expr::Num(2.0)))
}

fn disk_condition(c: &P2, r: &Num, strict: bool) -> Formula {
    let l = diff::add(square(diff::sub(x(), c[0].expr())), square(diff::sub(y(), c[1].expr())));
    compare(l, strict, r.mul(r).expr())
}

/// 「かつ」「または」を並べる数（これより多ければ、最大・最小の式 1 本にまとめる）
const MANY: usize = 8;

/// 半平面の外へ出た量 $n\cdot p-c$
fn beyond(h: &Half) -> Expr {
    diff::sub(linear(&h.n), h.c.expr())
}

/// たくさんの形の合併を、不等式 1 本にまとめたもの（縁の全部が入るか、全部入らないとき）
fn gathered(bodies: &[&Body]) -> Option<Formula> {
    let rim = bodies.first()?.uniform()?;
    if bodies.iter().any(|b| b.uniform() != Some(rim)) {
        return None;
    }
    let at = [x(), y()];
    let out = |b: &&Body| {
        if b.v.len() > 2 && b.r.is_zero() {
            return super::dist::paired(b.halves().iter().map(beyond).collect(), Func::Max);
        }
        let core = Body { r: Num::whole(0), rim: true, ..(*b).clone() };
        Some(diff::sub(super::dist::to_body(&at, &core), b.r.expr()))
    };
    let all: Vec<Expr> = bodies.iter().map(out).collect::<Option<_>>()?;
    Some(compare(super::dist::paired(all, Func::Min)?, !rim, Expr::Num(0.0)))
}

/// 太らせた凸多角形の条件: 中の多角形・辺ごとの長方形・頂点ごとの円板の「または」。頂点が 1 つなら円板、半径 0 なら多角形
fn conditions(b: &Body) -> Vec<Formula> {
    let n = b.v.len();
    if n == 1 {
        return vec![disk_condition(&b.v[0], &b.r, !b.rim)];
    }
    if b.r.is_zero() {
        if n <= MANY {
            return vec![Formula::And(b.halves().iter().map(half_condition).collect())];
        }
        // 辺の多い多角形は、辺ごとの不等式を最大 1 つにまとめる（入る辺・入らない辺ごとに）
        let sides = |strict: bool| {
            let v: Vec<Expr> = b.halves().iter().filter(|h| h.strict == strict).map(beyond).collect();
            super::dist::paired(v, Func::Max).map(|e| compare(e, strict, Expr::Num(0.0)))
        };
        return vec![Formula::And([sides(false), sides(true)].into_iter().flatten().collect())];
    }
    // 縁の全部が入るか・全部入らないなら、多角形までの距離の不等式（式が軽く、縁の継ぎ目も出ない）。長方形・線分のほかは、辺までの距離と中の多角形
    let inner = || Formula::And(b.halves().into_iter().map(|h| half_condition(&Half { strict: false, ..h })).collect());
    if let Some(rim) = b.uniform() {
        let core = Body { r: Num::whole(0), rim: true, ..b.clone() };
        let at = [x(), y()];
        if n == 2 || b.axis_box().is_some() {
            return vec![compare(super::dist::to_body(&at, &core), !rim, b.r.expr())];
        }
        return vec![compare(super::dist::to_edges(&at, &core), !rim, b.r.expr()), inner()];
    }
    let mut out = Vec::new();
    for h in 0..n {
        // 辺の外側の長方形（線分は両側）
        let (p, q) = (&b.v[h], &b.v[(h + 1) % n]);
        let d = super::convex::minus(q, p);
        let out_of = [d[1].clone(), d[0].neg()];
        let len = d[0].mul(&d[0]).add(&d[1].mul(&d[1])).sqrt();
        let along = |p: &P2| d[0].mul(&p[0]).add(&d[1].mul(&p[1]));
        let base = out_of[0].mul(&p[0]).add(&out_of[1].mul(&p[1]));
        let top = base.add(&b.r.mul(&len));
        out.push(Formula::And(vec![
            compare(base.expr(), false, linear(&out_of)),
            compare(linear(&out_of), !(b.ein[h] && b.rim), top.expr()),
            compare(along(p).expr(), !b.vin[h], linear(&d)),
            compare(linear(&d), !b.vin[(h + 1) % n], along(q).expr()),
        ]));
    }
    out.extend(b.v.iter().zip(&b.vin).map(|(v, inside)| disk_condition(v, &b.r, !(*inside && b.rim))));
    if n > 2 {
        out.push(inner());
    }
    out
}

/// [`plane_set`] が作った条件なら、その形（計算した形を、また足すとき・距離を測るときに、条件から読み戻さないため）
fn rounded(cond: &Formula) -> Option<Vec<Body>> {
    MADE.with(|m| m.borrow().iter().find(|(f, _)| f == cond).map(|(_, b)| b.clone()))
}

/// 覚えておく形の数（古いものから忘れる。忘れても、閉じた形でない道が受ける）
const KEPT: usize = 4096;

thread_local! {
    /// [`plane_set`] が作った条件と、その形
    static MADE: std::cell::RefCell<std::collections::VecDeque<(Formula, Vec<Body>)>> = const { std::cell::RefCell::new(std::collections::VecDeque::new()) };
}

/// 形の並びの合併
pub fn plane_set(bodies: Vec<Body>) -> SetE {
    let mut points: Vec<Vec<Num>> = Vec::new();
    let mut sets = Vec::new();
    let region = |cond: Formula, from: Vec<Body>| {
        MADE.with(|m| {
            let mut m = m.borrow_mut();
            m.retain(|(f, _)| *f != cond);
            m.push_back((cond.clone(), from));
            if m.len() > KEPT {
                m.pop_front();
            }
        });
        SetE::Builder { point: Expr::Tuple(vec![x(), y()]), cond: Box::new(cond) }
    };
    let flat = |b: &Body| b.v.len() == 2 && b.r.is_zero();
    let wide: Vec<&Body> = bodies.iter().filter(|b| !b.is_point() && !flat(b)).collect();
    let together = if wide.len() > MANY { gathered(&wide) } else { None };
    let gather = together.is_some();
    sets.extend(together.map(|c| region(c, wide.iter().map(|b| (*b).clone()).collect())));
    for b in &bodies {
        if gather && !b.is_point() && !flat(b) {
            continue;
        }
        if b.is_point() {
            let p = b.v[0].to_vec();
            if !points.iter().any(|q| q.iter().zip(&p).all(|(a, b)| a.cmp(b) == Ordering::Equal)) {
                points.push(p);
            }
            continue;
        }
        let set = if flat(b) {
            // 線分は、端の開閉のある像で
            let t = || Expr::Var("t".into());
            let at = |k: usize| diff::add(b.v[0][k].expr(), diff::mul(b.v[1][k].sub(&b.v[0][k]).expr(), t()));
            let range = SetE::Interval { lo: Expr::Num(0.0), hi: Expr::Num(1.0), lo_open: !b.vin[0], hi_open: !b.vin[1] };
            SetE::Builder { point: Expr::Tuple(vec![at(0), at(1)]), cond: Box::new(Formula::In(t(), range)) }
        } else {
            let mut c = conditions(b);
            region(if c.len() == 1 { c.remove(0) } else { Formula::Or(c) }, vec![b.clone()])
        };
        if !sets.contains(&set) {
            sets.push(set);
        }
    }
    if !points.is_empty() {
        sets.insert(0, SetE::Finite(points.iter().map(|p| tuple_of(p.iter().map(Num::expr).collect())).collect()));
    }
    union(sets)
}

/// $\{cp+q\mid p\in S\}$（$c\ne0$）。曲線などの像は像の式を、ほかは所属の式を書き直す
pub fn moved(s: &SetE, c: &Num, q: &[Num]) -> SetE {
    let two = |a: &SetE, b: &SetE| (Box::new(moved(a, c, q)), Box::new(moved(b, c, q)));
    let put = |e: &Expr, q: &Num| diff::add(diff::mul(c.expr(), e.clone()), q.expr());
    match s {
        SetE::Empty => return SetE::Empty,
        SetE::Union(a, b) => {
            let (a, b) = two(a, b);
            return SetE::Union(a, b);
        }
        SetE::Inter(a, b) => {
            let (a, b) = two(a, b);
            return SetE::Inter(a, b);
        }
        SetE::Diff(a, b) => {
            let (a, b) = two(a, b);
            return SetE::Diff(a, b);
        }
        SetE::SymDiff(a, b) => {
            let (a, b) = two(a, b);
            return SetE::SymDiff(a, b);
        }
        SetE::Complement(a) => return SetE::Complement(Box::new(moved(a, c, q))),
        SetE::Boundary(a) => return SetE::Boundary(Box::new(moved(a, c, q))),
        SetE::Closure(a) => return SetE::Closure(Box::new(moved(a, c, q))),
        SetE::Interior(a) => return SetE::Interior(Box::new(moved(a, c, q))),
        SetE::Exterior(a) => return SetE::Exterior(Box::new(moved(a, c, q))),
        _ => {}
    }
    if let Some(points) = points(s) {
        return SetE::Finite(points.iter().map(|p| tuple_of(p.iter().zip(q).map(|(a, b)| a.mul(c).add(b).expr()).collect())).collect());
    }
    if q.len() == 1 {
        if let Some(v) = segments(s) {
            return line_set(v.iter().map(|s| s.moved(c, &q[0])).collect());
        }
    }
    if q.len() == 2 {
        if let Some(v) = bodies(s) {
            let to = Body::point([q[0].clone(), q[1].clone()]);
            return plane_set(v.iter().map(|b| b.scale(c).sum(&to)).collect());
        }
    }
    match s {
        SetE::Named(n) => {
            if let Some(s) = set_def(n) {
                return moved(&s, c, q);
            }
        }
        // 像 {(cos t, sin t) ∣ …} は、像の式をずらす
        SetE::Builder { point, cond } if crate::bound::distinct_names(point).is_none() => {
            let qs = components(point);
            if qs.len() == q.len() {
                return SetE::Builder { point: tuple_of(qs.iter().zip(q).map(|(e, q)| put(e, q)).collect()), cond: cond.clone() };
            }
        }
        _ => {}
    }
    let Ok(at) = standard_point(q.len()) else { return s.clone() };
    let one = c.cmp(&Num::whole(1)) == Ordering::Equal;
    let shown = components(&at);
    let back = shown.iter().zip(q).map(|(e, q)| {
        let d = diff::sub(e.clone(), q.expr());
        if one { d } else { Expr::Bin(BinOp::Div, Box::new(d), Box::new(c.expr())) }
    });
    let back: Vec<Expr> = back.collect();
    let cond = Formula::In(tuple_of(back), s.clone());
    SetE::Builder { point: at, cond: Box::new(cond) }
}

/// 条件が 1 次の不等式 1 つの半平面なら、それ
pub fn half_plane(s: &SetE) -> Option<Half> {
    match s {
        SetE::Named(n) => half_plane(&set_def(n)?),
        SetE::Builder { point, cond } => {
            let v = crate::bound::distinct_names(point).filter(|v| v.len() == 2)?;
            let c = clauses(cond, &[v[0].into(), v[1].into()])?;
            let [lits] = c.as_slice() else { return None };
            let [l] = lits.as_slice() else { return None };
            let h = half(&poly(&difference(l)?, [v[0], v[1]])?, l.op == Op::Lt)?;
            (l.op != Op::Eq && !h.n.iter().all(Num::is_zero)).then_some(h)
        }
        _ => None,
    }
}

/// 半平面と形の和: 縁の直線を、形がいちばん外向きに出ている分だけ動かす（縁が入るのは、どちらの縁の点も入るとき）
pub fn half_plane_sum(h: &Half, b: &Body) -> SetE {
    let out = |p: &P2| h.n[0].mul(&p[0]).add(&h.n[1].mul(&p[1]));
    let mut top = out(&b.v[0]);
    for p in &b.v[1..] {
        let q = out(p);
        if q.cmp(&top) == Ordering::Greater {
            top = q;
        }
    }
    let on: Vec<bool> = b.v.iter().map(|p| out(p).cmp(&top) == Ordering::Equal).collect();
    let n = b.v.len();
    let inside = (0..n).any(|k| on[k] && (b.vin[k] || on[(k + 1) % n] && n > 1 && b.ein[k]));
    let len = h.n[0].mul(&h.n[0]).add(&h.n[1].mul(&h.n[1])).sqrt();
    let c = h.c.add(&top).add(&b.r.mul(&len));
    let moved = Half { n: h.n.clone(), c, strict: h.strict || !inside || !b.rim };
    SetE::Builder { point: Expr::Tuple(vec![x(), y()]), cond: Box::new(half_condition(&moved)) }
}

/// 閉じた形にならない和: $\{p\mid\exists q\in B,\ p-q\in A\}$。平面では、片方が 1 つの文字で書いた曲線のときだけ
/// （領域どうしは、2 文字の ∃ の等分点の近似が粗く、違う図になるので計算しない）
pub fn swept(a: &SetE, b: &SetE, k: usize, text: &str) -> Result<SetE, String> {
    let undecided = || format!("{} は、閉じた形にも、1 つの文字の ∃ にも直せないので、まだ計算できません", super::mark::shown(text));
    let at = standard_point(k)?;
    let image = |s: &SetE| match s {
        SetE::Builder { point, cond } if crate::bound::distinct_names(point).is_none() => {
            let mut vars = Vec::new();
            point.collect_vars(&mut vars);
            let bound = crate::bound::names(point, cond, &crate::expand::is_slider);
            vars.iter().filter(|v| bound.contains(v)).count() == 1
        }
        _ => false,
    };
    let (a, b) = if image(a) && !image(b) { (b, a) } else { (a, b) };
    if k > 1 && !image(b) {
        return Err(undecided());
    }
    let holes = crate::logic::placeholders(k);
    let less = components(&at).iter().zip(&holes).map(|(p, q)| diff::sub(p.clone(), q.clone())).collect();
    let cond = if k == 1 {
        crate::logic::exists_over(&holes, Some(b.clone()), Formula::In(tuple_of(less), a.clone()))?
    } else {
        crate::logic::exists_over(&holes, None, Formula::And(vec![Formula::In(tuple_of(holes.clone()), b.clone()), Formula::In(tuple_of(less), a.clone())]))?
    };
    // ∃ が消せるかを先に見て、書いた式の言葉で伝える。数直線では、近似になるものも計算しない
    let names: Vec<String> = components(&at).iter().filter_map(|e| if let Expr::Var(v) = e { Some(v.clone()) } else { None }).collect();
    let view = crate::expand::view_box();
    let options = crate::logic::QuantOptions { samples: 16, view: (view[0], view[1]), coords: names, ranges: Vec::new() };
    let (_, notes) = crate::logic::eliminate(&cond, &crate::expand::sliders(), &options, &set_def).map_err(|_| undecided())?;
    if k == 1 && !notes.is_empty() {
        return Err(undecided());
    }
    Ok(SetE::Builder { point: at, cond: Box::new(cond) })
}
