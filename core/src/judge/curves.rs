//! 等式 1 つの条件の下の不等式 $\forall x,y\ (x^3+y^3=2\Rightarrow x+y\le2)$ を、曲線を縦の線で切って。
//!
//! 反例の集まり $\{p=0,\ q>0\}$ は、曲線 $p=0$ の上の開いた所。縦の直線が無ければ、特異点（$p=p_x=p_y=0$。1 つずつ調べる）のほかでは、曲線は点ごとに左右へ続くので、
//! 反例があれば $x$ の幅のある弧がある。$p$ の根の数と $q$ の符号は、判別式・終結式・最高次の係数の根の間では変わらないから、
//! その区間ごとに有理数の $x$ を 1 つ選び、縦の線の上の $p$ の根の全部で $q$ の符号を見れば足りる（分数の計算と根の分離だけ）

use fieldnum::trees::CollectTree as _;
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
    MPoly { n: p.n, t: t.collect_tree().into() }
}

/// $y^j$ の係数
fn coefficient(p: &MPoly, j: u32) -> Poly {
    let mut v = vec![Rat::ZERO; p.deg_in(0) as usize + 1];
    p.t.iter().filter(|(e, _)| e[1] == j).for_each(|(e, c)| v[e[0] as usize] = c.clone());
    Poly::new(v)
}

/// 縦の直線の無い曲線の、特異点（$p=p_x=p_y=0$）の全部。有理点でない・決まらないなら None。
/// 特異点は曲線の弧の上に無いことがある（$y^2=x^3-x^2$ の $(0,0)$）ので、別に調べる
fn singular(p: &MPoly, budget: &Budget) -> Option<Vec<[Rat; 2]>> {
    let content = (0..=p.deg_in(1)).map(|j| coefficient(p, j)).filter(|c| !c.is_zero()).reduce(|a, b| poly::gcd(&a, &b))?;
    if content.deg() > 0 {
        return None;
    }
    let slopes = [slope(p, 0), slope(p, 1)];
    let mut shared: Option<Poly> = None;
    for d in slopes.iter().filter(|d| !d.is_zero()) {
        if d.as_constant().is_some() {
            return Some(Vec::new());
        }
        let r = eliminated(p, Some(d), &down)?;
        if r.is_zero() {
            return None;
        }
        shared = Some(shared.map_or(r.clone(), |s| poly::gcd(&s, &r)));
    }
    let rational = |f: &Poly| -> Option<Vec<Rat>> {
        if f.deg() < 1 {
            return Some(Vec::new());
        }
        let f = simple(f);
        let own = poly::rational_roots(&f, budget).ok()?;
        (own.len() == roots::isolate(&f, budget).ok()?.len()).then_some(own)
    };
    let mut out = Vec::new();
    for x in rational(&shared?)? {
        let line = slopes.iter().fold(down(p, &x), |g, d| poly::gcd(&g, &down(d, &x)));
        if line.is_zero() {
            return None;
        }
        out.extend(rational(&line)?.into_iter().map(|y| [x.clone(), y]));
    }
    Some(out)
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
    if p.deg_in(0) == 0 || p.deg_in(1) == 0 {
        return None;
    }
    let corners = singular(&p, &budget)?;
    let claims: Vec<MPoly> = claim.iter().map(|l| plane.poly(&minus(&l.small, &l.large))).collect::<Option<_>>()?;
    if corners.iter().any(|[x, y]| claims.iter().any(|q| num::sign(&down(q, x).eval(y)) > 0)) {
        return Some(false);
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inequalities_on_curves() {
        let says = |a: &str, b: &str| {
            let src = format!("@forall(x) @forall(y) ({a}⇒{b})");
            decide(&crate::parser::parse_formula(&src, &[]).unwrap(), &Params::new())
        };
        for (a, b, want) in [
            ("x^3+y^3=2", "x+y<=2", Some(true)),
            ("x^3+y^3=2", "x+y<=19/10", Some(false)),
            ("x^3+y^3=2", "x*y<=1", Some(true)),
            ("x^5+y^5=2", "x+y>=0", Some(true)),
            // 自分と交わる点のある曲線と、離れた 1 点のある曲線
            ("x^3-3*x*y+y^3=0", "x+y>=-1", Some(true)),
            ("x^3-3*x*y+y^3=0", "x+y>=0", Some(false)),
            ("y^2=x^3-x^2", "x>=1", Some(false)),
            ("y^2=x^3-x^2", "x>=0", Some(true)),
            // 縦の直線のある条件・狭い不等式は読まない
            ("x*(x^2+y^2-1)=0", "x<=1", None),
            ("x^3+y^3=2", "x+y<2", None),
        ] {
            assert_eq!(says(a, b), want, "{a} ⇒ {b}");
        }
    }
}
