//! 拡張した複素平面 ℂ̂ = ℂ ∪ {∞} の上の写像の宣言 `T:ℂ∪⦃∞⦄→ℂ∪⦃∞⦄`（[`crate::textbook::spheres`]）。
//!
//! ∞ は数の集合の元として調べられないので、値の入る所・単射・全射を、標本の点からは言わない。式が 1 次分数変換
//! (az + b)/(cz + d)（ad − bc ≠ 0）なら全単射と言い、ほかの式では何も決めつけない

use crate::exact::assume::Props;
use crate::exact::commands::expand;
use crate::exact::convert::Converter;
use crate::exact::num::{self, Int};
use crate::exact::solve::poly_in;
use crate::exact::term::{add, mul, neg, pow, sub, Term};
use crate::parser::Expr;
use crate::scene::Scene;

const Z: &str = "#z";

/// 式の分子と分母
fn ratio(t: &Term) -> Option<(Term, Term)> {
    match t {
        Term::Add(v) => v.iter().map(ratio).try_fold((Term::zero(), Term::one()), |(n, d), r| {
            let (p, q) = r?;
            Some((add(vec![mul(vec![n, q.clone()]), mul(vec![p, d.clone()])]), mul(vec![d, q])))
        }),
        Term::Mul(v) => v.iter().map(ratio).try_fold((Term::one(), Term::one()), |(n, d), r| {
            let (p, q) = r?;
            Some((mul(vec![n, p]), mul(vec![d, q])))
        }),
        Term::Pow(b, e) if crate::exact::integrate::has(t, Z) => {
            let k = e.as_rat().and_then(num::as_int).filter(|k| *k != Int::ZERO)?;
            let (n, d) = ratio(b)?;
            let size = if k < Int::ZERO { neg(e.as_ref().clone()) } else { e.as_ref().clone() };
            let (n, d) = (pow(n, size.clone()), pow(d, size));
            Some(if k < Int::ZERO { (d, n) } else { (n, d) })
        }
        t => Some((t.clone(), Term::one())),
    }
}

/// 写像 `name` が 1 次分数変換か（(az + b)/(cz + d)、ad − bc ≠ 0）
fn moebius(name: &str) -> Option<bool> {
    let defs = crate::expand::current_defs();
    let params = crate::expand::sliders();
    let mut c = Converter::new(&defs, &params);
    let old = c.hold(Z, Term::Sym(Z.into()), Props::NONE);
    let t = c.term(&Expr::Apply { name: name.into(), primes: 0, args: vec![Expr::Var(Z.into())] });
    c.release(Z, old);
    let (n, d) = ratio(&t.ok()?)?;
    let line = |t: &Term| {
        let mut c = poly_in(&expand(t), Z)?;
        c.resize(c.len().max(2), Term::zero());
        <[Term; 2]>::try_from(c).ok().filter(|c| c.iter().all(Term::is_number))
    };
    let ([b, a], [d, c]) = (line(&n)?, line(&d)?);
    let det = expand(&sub(mul(vec![a, d]), mul(vec![b, c])));
    crate::exact::ball::is_zero(&det, &mut Vec::new()).map(|zero| !zero).or_else(|| (!crate::exact::ball::value(&expand(&neg(det)), 64).ok()?.contains_zero()).then_some(true))
}

/// 宣言の行。どちらの側も ℂ̂ でなければ None
pub(super) fn declared(name: &str, head: &str, from: &str, to: &str) -> Option<Scene> {
    let whole = [from, to].map(crate::textbook::spheres::extended);
    if whole == [false, false] {
        return None;
    }
    let shown = crate::expand::pretty_name(name);
    let mut s = if whole == [true, true] && moebius(name) == Some(true) {
        let mut s = Scene::new(format!("写像 {head}（全単射）"));
        s.note("○ 1 次分数変換 (az + b)/(cz + d)（ad − bc ≠ 0）は、ℂ ∪ {∞} の全単射");
        s
    } else {
        let mut s = Scene::new(format!("写像の宣言 {head}"));
        s.note("単射か・全射かは、∞ の入る集合では調べていません");
        s
    };
    s.note(format!("∞ も値になるので、{shown}(a) = ∞ や {shown}(∞) = b の行の真偽を言えます"));
    Some(s)
}
