//! 等式 1 つの条件の下の不等式 $\forall x,y\ (x^3+y^3=2\Rightarrow x+y\le2)$ を、曲線を縦の線で切って。
//!
//! 反例の集まり $\{p=0,\ q>0\}$ は、曲線 $p=0$ の上の開いた所。曲線に特異点（$p=p_x=p_y=0$）と縦の直線が無ければ、曲線は点ごとに左右へ続くので、
//! 反例があれば $x$ の幅のある弧がある。$p$ の根の数と $q$ の符号は、判別式・終結式・最高次の係数の根の間では変わらないから、
//! その区間ごとに有理数の $x$ を 1 つ選び、縦の線の上の $p$ の根の全部で $q$ の符号を見れば足りる（分数の計算と根の分離だけ）

use super::open_cells::{between, cases, eliminated, minus, simple, Plane};
use crate::eval::Params;
use crate::exact::mpoly::MPoly;
use crate::exact::num::{self, Rat};
use crate::exact::poly::{self, Poly};
use crate::exact::{roots, Budget};
use crate::parser::{Formula, Rel, SetE};

pub(super) const WHY: &str = "条件の曲線を縦の線で切って、どの弧の上でも（分数の計算で）成り立つことを確かめた";

/// 縦の線 $x$ の上の 1 変数の多項式
fn down(p: &MPoly, x: &Rat) -> Poly {
    let mut v = vec![Rat::ZERO; p.deg_in(1) as usize + 1];
    for (e, c) in &p.t {
        v[e[1] as usize] += (0..e[0]).fold(c.clone(), |s, _| s * x.clone());
    }
    Poly::new(v)
}

/// 文字 k での導関数
fn slope(p: &MPoly, k: usize) -> MPoly {
    let t = p.t.iter().filter(|(e, _)| e[k] > 0).map(|(e, c)| {
        let mut e2 = e.clone();
        e2[k] -= 1;
        (e2, c.clone() * Rat::from(e[k]))
    });
    MPoly { n: p.n, t: t.collect() }
}

/// $y^j$ の係数
fn coefficient(p: &MPoly, j: u32) -> Poly {
    let mut v = vec![Rat::ZERO; p.deg_in(0) as usize + 1];
    p.t.iter().filter(|(e, _)| e[1] == j).for_each(|(e, c)| v[e[0] as usize] = c.clone());
    Poly::new(v)
}

/// 特異点も縦の直線も無いか
fn smooth(p: &MPoly, budget: &Budget) -> Option<bool> {
    let content = (0..=p.deg_in(1)).map(|j| coefficient(p, j)).filter(|c| !c.is_zero()).reduce(|a, b| poly::gcd(&a, &b))?;
    if content.deg() > 0 {
        return Some(false);
    }
    let mut shared: Option<Poly> = None;
    for d in [slope(p, 0), slope(p, 1)] {
        if d.is_zero() {
            continue;
        }
        if d.as_constant().is_some() {
            return Some(true);
        }
        let r = eliminated(p, Some(&d), &down)?;
        if r.is_zero() {
            return Some(false);
        }
        shared = Some(shared.map_or(r.clone(), |s| poly::gcd(&s, &r)));
    }
    let shared = shared?;
    Some(shared.deg() < 1 || roots::isolate(&simple(&shared), budget).ok()?.is_empty())
}

/// `p` の根のそれぞれで、`q` の符号（−1・1）。同じ根を持てば None
fn signs(p: &Poly, q: &Poly, budget: &Budget) -> Option<Vec<i32>> {
    let own = roots::isolate(p, budget).ok()?;
    if q.deg() < 1 {
        return Some(own.iter().map(|_| num::sign(&q.eval(&Rat::ZERO))).collect());
    }
    let q0 = simple(q);
    let others = roots::isolate(&q0, budget).ok()?;
    own.into_iter().map(|mut a| {
        for mut b in others.iter().cloned() {
            let mut width = Rat::ONE;
            for _ in 0..200 {
                if a.hi < b.lo || b.hi < a.lo {
                    break;
                }
                width = width / Rat::from(2);
                a = roots::refine(p, &a, &width, budget).ok()?;
                b = roots::refine(&q0, &b, &width, budget).ok()?;
            }
            (a.hi < b.lo || b.hi < a.lo).then_some(())?;
        }
        Some(num::sign(&q.eval(&((a.lo.clone() + a.hi.clone()) / Rat::from(2)))))
    }).collect()
}

/// 文の真偽。形が違う・前提が言えなければ None
pub(super) fn decide(f: &Formula, params: &Params) -> Option<bool> {
    let mut names = Vec::new();
    let mut now = f;
    while let Formula::Quant { exists: false, var, range, body } = now {
        let whole = matches!(range.as_deref(), None | Some(SetE::Numbers('ℝ')));
        if !whole || names.contains(var) || params.contains_key(var) {
            return None;
        }
        names.push(var.clone());
        now = body;
    }
    let Formula::Implies(a, b) = now else { return None };
    let Formula::Chain(c) = &**a else { return None };
    let ([l, r], [Rel::Eq]) = (c.exprs.as_slice(), c.rels.as_slice()) else { return None };
    if names.len() != 2 {
        return None;
    }
    let [claim] = <[_; 1]>::try_from(cases(b, 0)?).ok()?;
    if claim.is_empty() || claim.iter().any(|l| l.open) {
        return None;
    }
    let plane = Plane { names: &names, params };
    let budget = Budget::new(20_000_000);
    let p = plane.poly(&minus(l, r))?;
    if p.deg_in(0) == 0 || p.deg_in(1) == 0 || !smooth(&p, &budget)? {
        return None;
    }
    let claims: Vec<MPoly> = claim.iter().map(|l| plane.poly(&minus(&l.small, &l.large))).collect::<Option<_>>()?;
    let mut walls = vec![coefficient(&p, p.deg_in(1))];
    if p.deg_in(1) > 1 {
        walls.push(eliminated(&p, None, &down)?);
    }
    for q in claims.iter().filter(|q| q.as_constant().is_none()) {
        walls.push(eliminated(&p, Some(q), &down)?);
    }
    if walls.iter().any(Poly::is_zero) {
        return None;
    }
    let wall = walls.iter().filter(|w| w.deg() > 0).fold(Poly::constant(Rat::ONE), |a, w| {
        let w = simple(w);
        let g = poly::gcd(&a, &w);
        a.mul(&w.divrem(&g).0)
    });
    for x in between(&wall, &budget)? {
        let line = down(&p, &x);
        for q in &claims {
            if signs(&line, &down(q, &x), &budget)?.contains(&1) {
                return Some(false);
            }
        }
    }
    Some(true)
}
