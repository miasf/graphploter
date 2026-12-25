//! 交点 `@meet` の厳密な値（文書 33）。描く道の [`crate::expand::geometry::meet_with`] と同じ曲線（直線は 2 点か等式、円・2 次曲線は等式）で、
//! 交点の並びの順も同じ（$s=\frac{-B\pm\sqrt{B^2-4AC}}{2A}$ の + が先）。
//!
//! 描く道は、式が 2 次式かどうかを決まった点の値で確かめる。こちらは微分した係数が数になるかと、残りがちょうど 0 かで決める

use super::convert::Converter;
use super::diff::{diff, subst};
use super::term::{add, mul, neg, pow, sub, Term};
use super::{ball, Stop};
use crate::parser::Expr;

fn nf(m: &str) -> Stop {
    Stop::NotFound(m.into())
}

fn div(a: Term, b: Term) -> Term {
    mul(vec![a, pow(b, Term::int(-1))])
}

fn times(a: &Term, b: &Term) -> Term {
    mul(vec![a.clone(), b.clone()])
}

/// 平面の曲線
enum Curve {
    /// 点 p を通る向き v の直線
    Line([Term; 2], [Term; 2]),
    /// $ax^2+bxy+cy^2+dx+ey+f=0$
    Conic([Term; 6]),
}

fn zero(t: &Term) -> Result<bool, Stop> {
    if t.is_zero() {
        return Ok(true);
    }
    ball::is_zero(t, &mut Vec::new()).ok_or_else(|| nf("交点の式の係数が 0 かどうかを決められません"))
}

fn at(t: &Term, p: &[Term; 2]) -> Term {
    subst(&subst(t, "x", &p[0]), "y", &p[1])
}

/// $F(x,y)=0$ の係数（x², xy, y², x, y, 定数）
fn coefficients(f: &Term) -> Result<[Term; 6], Stop> {
    let half = Term::rat(1, 2);
    let (fx, fy) = (diff(f, "x")?, diff(f, "y")?);
    let origin = [Term::zero(), Term::zero()];
    let c = [times(&half, &diff(&fx, "x")?), diff(&fx, "y")?, times(&half, &diff(&fy, "y")?), at(&fx, &origin), at(&fy, &origin), at(f, &origin)]
        .map(|t| super::commands::expand(&t));
    if !c.iter().all(Term::is_number) {
        return Err(nf("交点は、直線（1 次式）と 2 次曲線（2 次式）の等式で求められます"));
    }
    Ok(c)
}

fn curve(c: [Term; 6]) -> Result<Curve, Stop> {
    if !(zero(&c[0])? && zero(&c[1])? && zero(&c[2])?) {
        return Ok(Curve::Conic(c));
    }
    let [.., d, e, f] = c;
    if zero(&d)? && zero(&e)? {
        return Err(nf("交点の等式が x, y を使っていません"));
    }
    // 向き (e, −d)、原点からの垂線の足
    let n = add(vec![times(&d, &d), times(&e, &e)]);
    let foot = |k: &Term| neg(div(times(&f, k), n.clone()));
    Ok(Curve::Line([foot(&d), foot(&e)], [e.clone(), neg(d)]))
}

/// 直線の上の、曲線の点の並び。`F` は 2 次式の係数
fn on_line(p: &[Term; 2], v: &[Term; 2], c: &[Term; 6]) -> Result<Vec<Term>, Stop> {
    let square = |a: &Term, b: &Term| add(vec![mul(vec![c[0].clone(), a.clone(), a.clone()]), mul(vec![c[1].clone(), a.clone(), b.clone()]), mul(vec![c[2].clone(), b.clone(), b.clone()])]);
    let slope = |k: usize| match k {
        0 => add(vec![mul(vec![Term::int(2), c[0].clone(), p[0].clone()]), times(&c[1], &p[1]), c[3].clone()]),
        _ => add(vec![times(&c[1], &p[0]), mul(vec![Term::int(2), c[2].clone(), p[1].clone()]), c[4].clone()]),
    };
    let tidy = |t: Term| super::commands::expand(&t);
    let a = tidy(square(&v[0], &v[1]));
    let b = tidy(add(vec![times(&slope(0), &v[0]), times(&slope(1), &v[1])]));
    let k = tidy(add(vec![square(&p[0], &p[1]), times(&c[3], &p[0]), times(&c[4], &p[1]), c[5].clone()]));
    let point = |s: Term| Term::Tuple((0..2).map(|i| tidy(add(vec![p[i].clone(), times(&s, &v[i])]))).collect());
    if zero(&a)? {
        if zero(&b)? {
            return Err(nf("直線と曲線の交点が 1 つに決まりません"));
        }
        return Ok(vec![point(neg(div(k, b)))]);
    }
    let disc = tidy(sub(times(&b, &b), mul(vec![Term::int(4), a.clone(), k])));
    if !zero(&disc)? && super::values::real_sign(&disc).ok_or_else(|| nf("判別式の符号が決まりません"))? < 0 {
        return Err(Stop::NotExist("2 つの曲線は交わりません（実数の交点が無い）".into()));
    }
    let root = pow(disc, Term::rat(1, 2));
    let half = div(Term::one(), mul(vec![Term::int(2), a]));
    Ok([root.clone(), neg(root)].into_iter().map(|r| point(times(&sub(r, b.clone()), &half))).collect())
}

/// 等式の曲線を書いた交点 `@meet(x^2+y^2=4, y=x)`・`@meet(A, B, x^2+y^2=4)`。交点が 2 つなら点の並び
pub fn meet(c: &mut Converter, args: &[Expr]) -> Result<Term, Stop> {
    let mut found = Vec::new();
    let mut rest = args.iter();
    while let Some(a) = rest.next() {
        if let Expr::Op { op, args } = a {
            if let ("rel:=", [l, r]) = (op.as_str(), args.as_slice()) {
                let free = || ["x", "y"].map(|n| (n.to_string(), Term::Sym(n.into()))).to_vec();
                let f = sub(c.term_with(free(), l)?, c.term_with(free(), r)?);
                found.push(curve(coefficients(&f)?)?);
                continue;
            }
        }
        let (Term::Tuple(p), Some(q)) = (c.term(a)?, rest.next()) else { return Err(nf("交点の直線は、点を 2 つ続けて書いてください")) };
        let Term::Tuple(q) = c.term(q)? else { return Err(nf("交点の直線は、点を 2 つ続けて書いてください")) };
        let (Ok([a, b]), Ok([d, e])) = (<[Term; 2]>::try_from(p), <[Term; 2]>::try_from(q)) else { return Err(nf("交点は、平面の点と曲線で求められます")) };
        found.push(Curve::Line([a.clone(), b.clone()], [sub(d, a), sub(e, b)]));
    }
    let Ok([one, two]) = <[Curve; 2]>::try_from(found) else { return Err(nf("交点には曲線を 2 つ書いてください")) };
    let mut points = match (one, two) {
        (Curve::Line(p, v), Curve::Line(q, u)) => {
            let cross = |a: &[Term; 2], b: &[Term; 2]| sub(times(&a[0], &b[1]), times(&a[1], &b[0]));
            let den = cross(&v, &u);
            if zero(&den)? {
                return Err(Stop::NotExist("2 直線は平行で、交点が 1 つに決まりません".into()));
            }
            let s = div(cross(&[sub(q[0].clone(), p[0].clone()), sub(q[1].clone(), p[1].clone())], &u), den);
            vec![Term::Tuple((0..2).map(|i| add(vec![p[i].clone(), times(&s, &v[i])])).collect())]
        }
        (Curve::Line(p, v), Curve::Conic(k)) | (Curve::Conic(k), Curve::Line(p, v)) => on_line(&p, &v, &k)?,
        (Curve::Conic(k), Curve::Conic(m)) => {
            // 2 次の部分が比例するときだけ（円どうし）。引いた式が直線（根軸）になる
            let minor = |i: usize, j: usize| zero(&sub(times(&k[i], &m[j]), times(&k[j], &m[i])));
            if !(minor(0, 1)? && minor(0, 2)? && minor(1, 2)?) {
                return Err(nf("2 次曲線どうしの交点は、円どうしだけ求められます"));
            }
            let mut j = 0;
            while zero(&m[j])? {
                j += 1;
            }
            let axis: Vec<Term> = (0..6).map(|i| super::commands::expand(&sub(times(&m[j], &k[i]), times(&k[j], &m[i])))).collect();
            let axis = <[Term; 6]>::try_from(axis).map_err(|_| nf("内部エラー: 根軸の形"))?;
            match curve(axis)? {
                Curve::Line(p, v) => on_line(&p, &v, &k)?,
                Curve::Conic(_) => return Err(nf("内部エラー: 根軸が直線でない")),
            }
        }
    };
    Ok(if points.len() == 1 { points.remove(0) } else { Term::List(points) })
}

/// 点の並びを、成分の並びに開いたもの（数の組だけでできた並びでなければ None）
pub fn flat(items: &[Term]) -> Option<Vec<Term>> {
    let mut out = Vec::new();
    for t in items {
        match t {
            Term::Tuple(v) if v.iter().all(Term::is_number) => out.extend(v.iter().cloned()),
            _ => return None,
        }
    }
    (!out.is_empty()).then_some(out)
}
