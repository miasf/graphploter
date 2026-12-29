//! 正則か有理型の関数の、1 点のまわりの展開から決まる値（検算 q11）: 除去できる点での値・極の位数・留数。
//!
//! 点のまわりの標本は、$0/0$ の桁落ち（$\frac{d^2}{dz^2}\frac{(z-a)^3g(z)}{(z-a)^3}$）で乱れて「存在しない」ように見えることがある。
//! ローラン展開（[`super::series`]）の先頭なら、桁に頼らずに決まる

use super::convert::Converter;
use super::num;
use super::residue::{residue, single};
use super::series::{self, Map};
use super::term::{Atom, Term};
use super::{ball, Budget};
use crate::eval::Params;
use crate::parser::Expr;
use num_complex::Complex64 as C;

/// 点での様子
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum At {
    /// 正則か、値を決めれば正則（除去できる）。位数は零点の位数
    Regular(Term, i64),
    /// $k$ 位の極
    Pole(i64),
}

/// $z=a$ のまわりの展開の先頭から
pub(crate) fn at(f: &Term, z: &str, a: &Term) -> Option<At> {
    if !a.is_number() || !single(f, z, a) {
        return None;
    }
    let (e, c) = series::leading(f, z, &Map::Finite(a.clone(), 1)).ok().or_else(|| rational(f, z, a))?;
    if super::infinite_sum::has(&c, series::LOG_H) {
        return None;
    }
    let k = i64::try_from(&num::as_int(&e)?).ok()?;
    Some(match k {
        0 => At::Regular(c, 0),
        k if k > 0 => At::Regular(Term::zero(), k),
        k => At::Pole(-k),
    })
}

/// 分数式の、点のまわりの展開の先頭: 分子と分母を $z-a$ の多項式に直し、係数がちょうど 0 かを
/// [`super::separation`] で決める（$a=2+i$ のまわりの $\frac{(z-a)^3g}{(z-a)^3}$ の 2 階の導関数など、打ち消し合いの多い式）
fn rational(f: &Term, z: &str, a: &Term) -> Option<(super::num::Rat, Term)> {
    use super::term::{add, mul, pow};
    let (n, d) = crate::discrete::complex_fractions::fraction(f, z)?;
    let first = |p: &Term| {
        let near = super::commands::expand(&super::diff::subst(p, z, &add(vec![a.clone(), Term::Sym(z.into())])));
        let v = super::solve::poly_in(&near, z)?;
        for (k, c) in v.into_iter().enumerate() {
            if !super::separation::zero(&c)? {
                return Some((k as i64, c));
            }
        }
        None
    };
    let ((p, u), (q, v)) = (first(&n)?, first(&d)?);
    Some((num::Int::from(p - q).into(), super::commands::expand(&mul(vec![u, pow(v, Term::int(-1))]))))
}

/// $Ae^{\alpha z+\beta}+B=0$ の根のうち、円の近くのものを `out` に足す。この形でない・多すぎるときは false
pub(super) fn exponential_zeros(b: &Term, z: &str, center: &Term, rad: &Term, out: &mut Vec<Term>) -> bool {
    use super::term::{add, call, mul, neg, pow};
    use crate::functions::Func;
    let find = || {
        let Term::Add(v) = b else { return None };
        let (own, rest): (Vec<Term>, Vec<Term>) = v.iter().cloned().partition(|t| super::infinite_sum::has(t, z));
        let [t] = own.as_slice() else { return None };
        let factors = if let Term::Mul(v) = t { v.clone() } else { vec![t.clone()] };
        let (moving, front): (Vec<Term>, Vec<Term>) = factors.into_iter().partition(|t| super::infinite_sum::has(t, z));
        let up = match moving.as_slice() {
            [Term::Pow(b, e)] if **b == Term::Atom(Atom::E) => (**e).clone(),
            [Term::Fn(Func::Exp, v)] if v.len() == 1 => v[0].clone(),
            _ => return None,
        };
        let line = super::solve::poly_in(&up, z).filter(|c| c.len() == 2 && c.iter().all(Term::is_number))?;
        // αz + β = ln(−B/A) + 2πik
        let base = call(Func::Ln, vec![super::commands::expand(&neg(mul(vec![add(rest), pow(mul(front), Term::int(-1))])))]);
        let (alpha, first) = (number(&line[1])?, number(&add(vec![base.clone(), neg(line[0].clone())]))?);
        let (c, r) = (number(center)?, number(rad)?.re);
        let (size, turn) = (alpha.norm() * r, std::f64::consts::TAU);
        let middle = (alpha * c - first).im / turn;
        let (lo, hi) = ((middle - size / turn).floor() as i64 - 1, (middle + size / turn).ceil() as i64 + 1);
        if alpha.norm() == 0.0 || !size.is_finite() || !middle.is_finite() || hi - lo > 400 {
            return None;
        }
        Some((lo..=hi).map(|k| {
            let round = mul(vec![Term::int(2 * k), Term::Atom(Atom::Pi), Term::Atom(Atom::I)]);
            super::commands::expand(&mul(vec![add(vec![base.clone(), round, neg(line[0].clone())]), pow(line[1].clone(), Term::int(-1))]))
        }).collect::<Vec<_>>())
    };
    find().map(|v| out.extend(v)).is_some()
}

/// $a$ が真性特異点か: $f$ が、$\frac1{(z-a)^m}$ の多項式と $z$ の多項式の指数・三角関数で、展開の主要部が尽きないとき
pub(crate) fn essential(f: &Term, z: &str, a: &Term) -> bool {
    use super::term::{add, pow};
    use crate::functions::Func;
    if !super::residue::outside_regular(f, z, a) {
        return false;
    }
    // e^{p(1/(z−a))}・sin(p(1/(z−a))) が 1 つでもあり、f がその多項式の積 1 つなら、主要部は無限に続く
    let turned = super::diff::subst(f, z, &add(vec![a.clone(), pow(Term::Sym("#w".into()), Term::int(-1))]));
    let factors = if let Term::Mul(v) = &turned { v.clone() } else { vec![turned.clone()] };
    let grows = |u: &Term| super::poly::to_rational(u, "#w").is_some_and(|(n, d)| n.deg() > d.deg());
    let wild = |t: &Term| match t {
        Term::Pow(b, e) => **b == Term::Atom(Atom::E) && grows(e),
        Term::Fn(Func::Exp | Func::Sin | Func::Cos | Func::Sinh | Func::Cosh, v) => v.len() == 1 && grows(&v[0]),
        _ => false,
    };
    let (own, rest): (Vec<Term>, Vec<Term>) = factors.into_iter().partition(wild);
    own.len() == 1 && rest.iter().all(|t| super::poly::to_rational(t, "#w").is_some_and(|(n, _)| !n.is_zero()))
}

fn number(t: &Term) -> Option<C> {
    let (re, im) = ball::value(t, 80).ok()?.to_f64();
    (re.is_finite() && im.is_finite()).then(|| C::new(re, im))
}

/// 展開した後の式 `f`（変数 `z`）と点 `a` を、厳密値の道の式に
fn terms(f: &Expr, z: &str, a: &Expr, params: &Params) -> Option<(Term, Term)> {
    let defs = crate::expand::current_defs();
    let mut c = Converter::new(&defs, params);
    let a = c.term(a).ok()?;
    Some((c.term_with(vec![(z.to_string(), Term::Sym(z.to_string()))], f).ok()?, a))
}

const WORK: u64 = 2_000_000;

/// 除去できる点での値 $\lim_{z\to a}f(z)$（有限のときだけ）
pub(crate) fn limit(f: &Expr, z: &str, a: &Expr, params: &Params) -> Option<C> {
    use crate::functions::Func;
    // 中身の極限があれば、実部・虚部の極限はその実部・虚部
    if let Expr::Call(part @ (Func::Re | Func::Im), v) = f {
        let [g] = v.as_slice() else { return None };
        return limit(g, z, a, params).map(|w| C::new(if *part == Func::Re { w.re } else { w.im }, 0.0));
    }
    let (found, _) = super::with_work_limit(WORK, || {
        let (f, a) = terms(f, z, a, params)?;
        // (z−a)³·g/(z−a)³ の 2 階の導関数がちょうど 0 など、z の消えた式は、その値
        if f.is_number() {
            return number(&f);
        }
        match at(&f, z, &a)? {
            At::Regular(v, _) => number(&v),
            At::Pole(_) => None,
        }
    });
    found
}

/// 留数の値
pub(crate) fn residue_value(f: &Expr, z: &str, a: &Expr, params: &Params) -> Option<C> {
    let (found, _) = super::with_work_limit(WORK, || {
        let (f, a) = terms(f, z, a, params)?;
        number(&residue(&f, z, &a, &Budget::new(WORK)).ok()??)
    });
    found
}

/// $a$ から $f$ の最も近い特異点までの距離（除去できる点は数えない。特異点が無ければ `Some(None)`）。特異点を全部は求められなければ None
pub(crate) fn nearest(f: &Term, z: &str, a: &Term) -> Option<Option<Term>> {
    use super::term::{add, call, neg};
    use crate::functions::Func;
    if !matches!(at(f, z, a)?, At::Regular(..)) {
        return Some(Some(Term::zero()));
    }
    for r in [4i64, 64, 1024] {
        let mut found: Vec<(f64, Term)> = Vec::new();
        for p in super::residue::singular_points(f, z, a, &Term::int(r))? {
            if matches!(at(f, z, &p), Some(At::Regular(..))) {
                continue;
            }
            let d = call(Func::Abs, vec![super::commands::expand(&add(vec![p, neg(a.clone())]))]);
            let v = number(&d)?.re;
            found.push((v, d));
        }
        let least = found.into_iter().min_by(|p, q| p.0.total_cmp(&q.0));
        // 円の外の極は、数え漏れがあるかもしれない（sin の零点は円の近くだけ）
        match least {
            Some((v, d)) if v <= r as f64 => return Some(Some(d)),
            _ if super::poly::to_rational(f, z).is_some_and(|(_, d)| d.deg() == 0) => return Some(None),
            _ => {}
        }
    }
    None
}
