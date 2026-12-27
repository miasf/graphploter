//! 閉じた曲面 $\{F=0\}$（球面・楕円面・$x^4+y^4+z^4=1$ など、中が有界な領域）の上の、多項式の面積分を、中の領域の積分の公式で。
//!
//! - 流束 $\iint_S\mathbf F\cdot d\mathbf S=\iiint_V\operatorname{div}\mathbf F\,dV$（発散定理。多項式の場は $V$ の全部でなめらかなので、いつも使える）
//! - 球面の上の $\iint_Sg\,dS$: 法線 $\frac{\mathbf x-\mathbf m}R$ に沿った場 $g\,\frac{\mathbf x-\mathbf m}R$ の流束と同じなので、
//!   $\frac1R\iiint_V\operatorname{div}(g\,(\mathbf x-\mathbf m))\,dV$
//!
//! 中の領域の積分は [`super::dirichlet::moments`]。曲面を細かく切って積む数値の道・媒介変数に直す厳密値の道と同じ値を、すぐに出す。
//! 向きは今までと同じ $\nabla F$ の向き（$F$ は左辺 − 右辺）。当てはまらない曲面・多項式でない中身は None（今までの道へ）

use super::commands::expand;
use super::diff::diff;
use super::solve::poly_in;
use super::term::{add, mul, neg, pow, sub, Term};
use super::values::real_sign;

/// 積む量
pub(crate) enum Body<'a> {
    Flux(&'a [Term]),
    Area(&'a Term),
}

/// 変数 `names` の多項式で、ほかの文字の無い式か
fn polynomial(t: &Term, names: &[String]) -> bool {
    match names.split_first() {
        None => t.is_number(),
        Some((v, rest)) => poly_in(t, v).is_some_and(|c| c.iter().all(|c| polynomial(c, rest))),
    }
}

/// 球 $c\lvert\mathbf x-\mathbf m\rvert^2=cR^2$ の、中心と半径
fn sphere(f: &Term, names: &[String]) -> Option<(Vec<Term>, Term)> {
    let mut center = Vec::new();
    let mut lead: Option<Term> = None;
    let mut rest = expand(f);
    for v in names {
        let c = poly_in(&rest, v)?;
        let [c0, c1, c2] = c.as_slice() else { return None };
        if !c1.is_number() || !c2.is_number() || lead.as_ref().is_some_and(|l| !sub(l.clone(), c2.clone()).is_zero()) {
            return None;
        }
        lead = Some(c2.clone());
        center.push(expand(&mul(vec![Term::rat(-1, 2), c1.clone(), pow(c2.clone(), Term::int(-1))])));
        rest = c0.clone();
    }
    let lead = lead.filter(|l| !l.is_zero())?;
    let square = add(center.iter().map(|m| mul(vec![m.clone(), m.clone()])).chain([neg(mul(vec![rest, pow(lead, Term::int(-1))]))]).collect());
    let square = expand(&square);
    (real_sign(&square) == Some(1)).then(|| (center, pow(square, Term::rat(1, 2))))
}

/// 曲面 $f=0$（変数 `names` は 3 つ）の上の積分
pub(crate) fn value(f: &Term, names: &[String], body: &Body) -> Option<Term> {
    if names.len() != 3 || !polynomial(f, names) {
        return None;
    }
    let field: Vec<Term> = match body {
        Body::Flux(v) if v.len() == 3 => v.to_vec(),
        Body::Flux(_) => return None,
        Body::Area(g) => {
            let (m, r) = sphere(f, names)?;
            let by = pow(r, Term::int(-1));
            names.iter().zip(m).map(|(v, m)| mul(vec![by.clone(), (*g).clone(), sub(Term::Sym(v.clone()), m)])).collect()
        }
    };
    if !field.iter().all(|t| polynomial(t, names)) {
        return None;
    }
    let divergence = expand(&add(field.iter().zip(names).map(|(t, v)| diff(t, v).ok()).collect::<Option<Vec<_>>>()?));
    let inside = |need: Term| if divergence.is_zero() { super::dirichlet::moments(&Term::one(), names, &[need]).map(|_| Term::zero()) } else { super::dirichlet::moments(&divergence, names, &[need]) };
    // {f < 0} が中なら ∇f は外向き、{f > 0} が中なら内向き（面積には向きが無い）
    let value = match inside(expand(&neg(f.clone()))) {
        Some(v) => v,
        None => {
            let v = inside(expand(f))?;
            if matches!(body, Body::Flux(_)) { neg(v) } else { v }
        }
    };
    (value.is_number() && !value.has_division_by_zero()).then_some(value)
}
