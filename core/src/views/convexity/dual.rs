//! 極集合 $A^\circ=\{y\mid\forall a\in A,\ a\cdot y\le1\}=\{y\mid h_A(y)\le1\}$（文書 30 の DF10）。
//!
//! 多角形・半平面の共通部分は頂点ごとの半平面、円・楕円・放物線は 2 次の不等式 1 つ（原点が中なら楕円、縁の上なら放物線、外なら双曲線の
//! 片側）、ほかは $h_A(x,y)\le1$ の不等式のまま。作った条件と形を覚えておき、もう一度 $\operatorname{polar}$ に渡すと、
//! $A$ と原点の凸包（閉じたもの）に正確に戻る

use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::VecDeque;

use super::body::{self, dot, joined, points, Blob, Conic, Found, Kind, Round, Shape, Toward};
use super::touch::{touch, unit};
use crate::diff::{mul, sub};
use crate::functions::Func;
use crate::logic::{lit_formula, Lit, Op};
use crate::parser::{BinOp, Expr, Formula, SetE};
use crate::views::setmath::convex::{Body, Half, Num, P2};
use crate::views::setmath::shape;

/// 覚えておく形の数（古いものから忘れる）
const KEPT: usize = 256;

thread_local! {
    /// 作った条件・その形・（極集合なら）もとの形と、もとの集合
    static MADE: RefCell<VecDeque<(Formula, Made)>> = const { RefCell::new(VecDeque::new()) };
}

#[derive(Clone)]
struct Made {
    /// 閉じた形で分かるなら、それ
    found: Option<Found>,
    /// もとの形
    of: Found,
    set: SetE,
}

fn keep(cond: &Formula, made: Made) {
    MADE.with(|m| {
        let mut m = m.borrow_mut();
        m.retain(|(f, _)| f != cond);
        m.push_back((cond.clone(), made));
        if m.len() > KEPT {
            m.pop_front();
        }
    });
}

fn made(cond: &Formula) -> Option<Made> {
    MADE.with(|m| m.borrow().iter().find(|(f, _)| f == cond).map(|(_, v)| v.clone()))
}

/// 極集合として作った条件なら、その形
pub fn known(cond: &Formula) -> Option<Found> {
    let m = made(cond)?;
    Some(m.found.unwrap_or_else(|| traced(&m.of)))
}

/// 極集合の縁を 1 周なぞった細かい多角形（閉じた形の無いもの）
fn traced(of: &Found) -> Found {
    let (mut v, mut rays) = (Vec::new(), Vec::new());
    const STEPS: usize = 1440;
    let mut angles: Vec<f64> = (0..STEPS).map(|k| std::f64::consts::TAU * k as f64 / STEPS as f64).collect();
    angles.extend(super::touch::around(&of.shape).edges);
    let reach = |t: f64| touch(&of.shape, unit(t)).map(|x| x.h);
    let free = |t: f64| reach(t).is_some_and(|h| h <= 1e-12);
    for t in &angles {
        let u = unit(*t);
        match reach(*t) {
            Some(h) if h > 1e-9 => v.push([Num::of(u[0] / h), Num::of(u[1] / h)]),
            Some(_) => rays.push([Num::of(u[0]), Num::of(u[1])]),
            None => {}
        }
    }
    v.push([Num::whole(0), Num::whole(0)]);
    // 限りなく伸びる向きの端を、細かく
    for k in 0..STEPS {
        let (a, b) = (angles[k], angles[k] + std::f64::consts::TAU / STEPS as f64);
        if free(a) != free(b) {
            let (mut yes, mut no) = if free(a) { (a, b) } else { (b, a) };
            for _ in 0..50 {
                let mid = 0.5 * (yes + no);
                if free(mid) { yes = mid } else { no = mid }
            }
            let u = unit(yes);
            rays.push([Num::of(u[0]), Num::of(u[1])]);
        }
    }
    let Shape::Hull { blobs, .. } = points(v) else { unreachable!() };
    Found { shape: Shape::Hull { blobs, rays }, convex: Some(true), rough: true, open: false }
}

fn xy() -> [Expr; 2] {
    [Expr::Var("x".into()), Expr::Var("y".into())]
}

/// 係数 × 式。係数が 0・1 でも、分母の大きい分数でも、式の形を変えない（スライダーで係数が変わるとき、画素ごとの描き方を作り直さないように）
fn term(c: &Num, v: Expr) -> Expr {
    let e = c.expr();
    let number = |e: &Expr| matches!(e, Expr::Num(_));
    let short = number(&e) || matches!(&e, Expr::Bin(BinOp::Div, a, b) if number(a) && number(b));
    let e = if c.q.is_some() && !short { Expr::Num(c.v) } else { e };
    Expr::Bin(BinOp::Mul, Box::new(e), Box::new(v))
}

fn plus(a: Expr, b: Expr) -> Expr {
    Expr::Bin(BinOp::Add, Box::new(a), Box::new(b))
}

/// $ax+by$
fn linear(n: &P2) -> Expr {
    let [x, y] = xy();
    plus(term(&n[0], x), term(&n[1], y))
}

fn at_most(l: Expr, r: Expr) -> Formula {
    lit_formula(Lit { l, op: Op::Le, r })
}

fn builder(cond: Formula) -> SetE {
    SetE::Builder { point: Expr::Tuple(xy().to_vec()), cond: Box::new(cond) }
}

/// 「かつ」で並べる不等式の数（これより多ければ、最大の式 1 本に）
const MANY: usize = 8;

fn all_halves(halves: &[Half]) -> Formula {
    if halves.len() > MANY {
        let v = halves.iter().map(|h| sub(linear(&h.n), h.c.expr())).collect();
        if let Some(e) = crate::views::setmath::paired(v, Func::Max) {
            return at_most(e, Expr::Num(0.0));
        }
    }
    let mut v: Vec<Formula> = halves.iter().map(|h| at_most(linear(&h.n), h.c.expr())).collect();
    if v.len() == 1 { v.remove(0) } else { Formula::And(v) }
}

fn plane() -> SetE {
    SetE::Product(vec![SetE::Numbers('ℝ'), SetE::Numbers('ℝ')])
}

/// 2 次の不等式 $q\le0$
fn quadratic(q: &[Num; 6]) -> Formula {
    let [x, y] = xy();
    let square = |v: &Expr| Expr::Bin(BinOp::Pow, Box::new(v.clone()), Box::new(Expr::Num(2.0)));
    let second = plus(plus(term(&q[3], square(&x)), term(&q[4], mul(x.clone(), y.clone()))), term(&q[5], square(&y)));
    at_most(plus(plus(second, term(&q[1], x)), term(&q[2], y)), q[0].neg().expr())
}

/// 円・楕円 1 つの極集合の 2 次式: $(c\cdot u)+\sqrt{u^TMu}\le1$ の 2 乗をほどいたもの
fn of_ellipse(at: &P2, m: &[Num; 3]) -> [Num; 6] {
    let two = Num::whole(2);
    [
        Num::whole(-1),
        two.mul(&at[0]),
        two.mul(&at[1]),
        m[0].sub(&at[0].mul(&at[0])),
        two.mul(&m[1].sub(&at[0].mul(&at[1]))),
        m[2].sub(&at[1].mul(&at[1])),
    ]
}

/// 2 次式の判別 $ad-b^2$ の符号
fn bend(q: &[Num; 6]) -> Ordering {
    let b = q[4].div(&Num::whole(2));
    q[3].mul(&q[5]).sub(&b.mul(&b)).sign_at((q[3].v * q[5].v).abs().max(b.v * b.v))
}

/// 集合 `set` の極集合。空集合なら平面の全体
pub fn polar(set: &SetE) -> Result<SetE, String> {
    // もう一度: A° の極集合は、A と原点の凸包（閉じたもの）
    if let Some(m) = again(set) {
        return m;
    }
    let Some(of) = body::read(set)? else { return Ok(plane()) };
    super::tell(&of, "極集合は、凸包の極集合と同じ");
    let make = |cond: Formula, found: Option<Found>| {
        keep(&cond, Made { found, of: of.clone(), set: set.clone() });
        Ok(builder(cond))
    };
    let exact = |shape: Shape| Found { shape, convex: Some(true), rough: of.rough, open: false };
    match &of.shape {
        Shape::Hull { blobs, rays } if blobs.iter().all(|b| matches!(b.round, Round::Point)) => {
            let zero = |p: &P2| p.iter().all(Num::is_zero);
            let mut halves: Vec<Half> = blobs.iter().filter(|b| !zero(&b.at)).map(|b| Half { n: b.at.clone(), c: Num::whole(1), strict: false }).collect();
            halves.extend(rays.iter().map(|d| Half { n: d.clone(), c: Num::whole(0), strict: false }));
            if halves.is_empty() {
                return Ok(plane());
            }
            let found = body::polyhedron(&halves).map(exact);
            if let Some(Found { shape: Shape::Hull { blobs, rays }, .. }) = &found {
                // 潰れた形（点・線分）は、点と線分の集合で
                if rays.is_empty() && blobs.len() < 3 {
                    return Ok(Body::hull(blobs.iter().map(|b| b.at.clone()).collect()).map_or(SetE::Empty, |b| shape::plane_set(vec![b])));
                }
            }
            make(all_halves(&halves), found)
        }
        Shape::Hull { blobs, rays } if blobs.len() == 1 && rays.is_empty() => {
            let Blob { at, round } = &blobs[0];
            let m = match round {
                Round::Disk(r) => {
                    let r2 = r.mul(r);
                    [r2.clone(), Num::whole(0), r2]
                }
                Round::Ellipse(m) => m.clone(),
                Round::Point => unreachable!(),
            };
            conic(of_ellipse(at, &m), Half { n: at.clone(), c: Num::whole(1), strict: false }, make)
        }
        Shape::Cut(c) if c.halves.is_empty() && c.conics.len() == 1 => {
            let Conic { kind: Kind::Parabola { dual, axis }, .. } = &c.conics[0] else { return general(&of, make) };
            let [a, b, d, e, f] = dual;
            // h = uBu/(2w)、w = (e,f)·u は、軸と逆の向きで符号が決まる
            let down = [axis[0].neg(), axis[1].neg()];
            let s = Num::whole(if dot(&[e.clone(), f.clone()], &down).v < 0.0 { -1 } else { 1 });
            let two = Num::whole(2);
            let q = [Num::whole(0), two.mul(e).neg(), two.mul(f).neg(), a.clone(), two.mul(b), d.clone()].map(|v| v.mul(&s));
            conic(q, Half { n: axis.clone(), c: Num::whole(0), strict: false }, make)
        }
        _ => general(&of, make),
    }
}

/// 2 次の不等式 1 つで書ける極集合。双曲線になるときは、`branch` の側の片方だけ
fn conic(q: [Num; 6], branch: Half, make: impl Fn(Formula, Option<Found>) -> Result<SetE, String>) -> Result<SetE, String> {
    let cond = quadratic(&q);
    if bend(&q) == Ordering::Less {
        return make(Formula::And(vec![cond, at_most(linear(&branch.n), branch.c.expr())]), None);
    }
    // 楕円・放物線は、条件から読める
    let set = builder(cond.clone());
    let found = body::read(&set)?;
    make(cond, found)
}

/// 式 $h_A(x,y)\le1$ のまま
fn general(of: &Found, make: impl Fn(Formula, Option<Found>) -> Result<SetE, String>) -> Result<SetE, String> {
    let h = body::support(&of.shape, &Toward::vector(xy())).ok_or("この集合の極集合は、まだ計算できません")?;
    // 限りなく伸びる向きの条件は、丸めの分を見込まずに、はっきり書く
    let mut rays = Vec::new();
    let shape = without_rays(&of.shape, &mut rays);
    if !rays.is_empty() {
        let h = body::support(&shape, &Toward::vector(xy())).unwrap_or(h);
        let mut v: Vec<Formula> = rays.iter().map(|d| at_most(linear(d), Expr::Num(0.0))).collect();
        v.push(at_most(h, Expr::Num(1.0)));
        return make(Formula::And(v), None);
    }
    make(at_most(h, Expr::Num(1.0)), None)
}

/// 伸びる向きを別に取り出した形（[`Shape::Hull`] の合併だけ。放物線の入る形はそのまま）
fn without_rays(s: &Shape, out: &mut Vec<P2>) -> Shape {
    match s {
        Shape::Hull { blobs, rays } => {
            out.extend(rays.iter().cloned());
            Shape::Hull { blobs: blobs.clone(), rays: Vec::new() }
        }
        Shape::Join(v) => Shape::Join(v.iter().map(|s| without_rays(s, out)).collect()),
        Shape::Sum(v) => Shape::Sum(v.iter().map(|s| without_rays(s, out)).collect()),
        s => s.clone(),
    }
}

/// 極集合の極集合
fn again(set: &SetE) -> Option<Result<SetE, String>> {
    let mut s = set.clone();
    for _ in 0..16 {
        let SetE::Named(n) = &s else { break };
        s = crate::expand::set_def(n)?;
    }
    let SetE::Builder { cond, .. } = &s else { return None };
    let m = made(cond)?;
    if m.found.as_ref().is_some_and(|f| !f.rough) {
        // 閉じた形の分かる極集合は、ふつうの道で
        return None;
    }
    // 原点が凸包の中にあれば、もとの集合の凸包そのもの
    let holds = (0..1440).all(|k| touch(&m.of.shape, unit(f64::from(k) * std::f64::consts::PI / 720.0)).is_none_or(|t| t.h >= -1e-12));
    if holds && m.of.convex == Some(true) {
        return Some(Ok(if m.of.open { SetE::Closure(Box::new(m.set.clone())) } else { m.set.clone() }));
    }
    let origin = Found { shape: points(vec![[Num::whole(0), Num::whole(0)]]), convex: Some(true), rough: false, open: false };
    let f = joined(vec![m.of.clone(), origin])?;
    Some(filled(&f.shape))
}

/// 形を、縁の触れる所をつないだ細かい多角形の集合に
fn filled(s: &Shape) -> Result<SetE, String> {
    const STEPS: usize = 720;
    let around = super::touch::around(s);
    let mut angles: Vec<f64> = (0..STEPS).map(|k| std::f64::consts::TAU * k as f64 / STEPS as f64).collect();
    angles.extend(&around.edges);
    let v: Vec<P2> = angles.iter().filter_map(|t| touch(s, unit(*t))).flat_map(|t| t.ends).map(|p| p.map(Num::of)).collect();
    if angles.iter().any(|t| touch(s, unit(*t)).is_none()) {
        return Err("限りなく伸びる集合の、極集合の極集合は、まだ計算できません".into());
    }
    crate::expand::add_note("もとの集合と原点の凸包を、細かい多角形で近似した図");
    Ok(Body::hull(v).map_or(SetE::Empty, |b| shape::plane_set(vec![b])))
}
