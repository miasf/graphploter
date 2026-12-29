//! 複素数の文字 1 つの分数式の等式 $\frac z{iz+1}=\frac{-iz}{z-i}$ を、分母を払った多項式の係数で比べる（検算 q11）。
//! 係数は代数的数で、0 かは [`crate::exact::separation`] がちょうど決める

use crate::eval::Params;
use crate::exact::convert::Converter;
use crate::exact::term::{add, mul, neg, pow, Term};
use crate::exact::{commands, num, separation, solve};
use crate::parser::Expr;

/// 分子と分母（どちらも文字の多項式）
pub(crate) fn fraction(t: &Term, z: &str) -> Option<(Term, Term)> {
    match t {
        Term::Add(v) => v.iter().try_fold((Term::zero(), Term::one()), |(n, d), x| {
            let (p, q) = fraction(x, z)?;
            Some((add(vec![mul(vec![n, q.clone()]), mul(vec![p, d.clone()])]), mul(vec![d, q])))
        }),
        Term::Mul(v) => v.iter().try_fold((Term::one(), Term::one()), |(n, d), x| {
            let (p, q) = fraction(x, z)?;
            Some((mul(vec![n, p]), mul(vec![d, q])))
        }),
        Term::Pow(b, e) if !b.is_number() => {
            let k = num::as_int(e.as_rat()?).and_then(|k| i64::try_from(&k).ok()).filter(|k| k.abs() <= 12)?;
            let (p, q) = fraction(b, z)?;
            let up = |t: Term| pow(t, Term::int(k.abs()));
            Some(if k < 0 { (up(q), up(p)) } else { (up(p), up(q)) })
        }
        Term::Sym(s) if s == z => Some((t.clone(), Term::one())),
        t if t.is_number() => Some((t.clone(), Term::one())),
        _ => None,
    }
}

/// 両辺が決まるどの $z$ でも等しいと示せるか
pub(super) fn same(a: &Expr, b: &Expr, free: &[String], params: &Params) -> bool {
    let [z] = free else { return false };
    let read = |e: &Expr| {
        let defs = crate::expand::current_defs();
        let t = Converter::new(&defs, params).term_with(vec![(z.clone(), Term::Sym(z.clone()))], e).ok()?;
        fraction(&t, z)
    };
    let (found, _) = crate::exact::with_work_limit(400_000, || {
        let ((p, q), (r, s)) = (read(a)?, read(b)?);
        // 0 で割る式どうしを「等しい」と言わない
        let solid = |t: &Term| solve::poly_in(&commands::expand(t), z).is_some_and(|v| v.iter().any(|c| separation::zero(c) == Some(false)));
        let gap = commands::expand(&add(vec![mul(vec![p, s.clone()]), neg(mul(vec![r, q.clone()]))]));
        let v = solve::poly_in(&gap, z)?;
        Some(solid(&q) && solid(&s) && v.iter().all(|c| separation::zero(c) == Some(true)))
    });
    found == Some(true)
}
