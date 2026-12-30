//! 線形の漸化式の数列と等比の数列の比べ $\forall n\ F_n\le\left(\frac{1+\sqrt5}2\right)^{n-1}$（公比は無理数でもよい）を、強い帰納法で。
//!
//! 数列 $u_n$ が $u_{n+m}=\sum_ip_iu_{n+m-i}$（$p_i\ge0$ の定数）を満たし、$w_n=cr^n$（$r>0$）とする。
//!
//! - 続いた $m$ 個の番号で $u\le w$
//! - $\sum_ip_ir^{m-i}\le r^m$（つまり $w_{n+m}\ge\sum_ip_iw_{n+m-i}$）
//!
//! なら、その先のどの番号でも $u\le w$。$\ge$ は向きを反対に、$<$ は初めの $m$ 個が $<$ なら同じ。$r$ が特性方程式の根なら 2 つ目は等号で、
//! 0 かどうかは式の計算で決める（近似の値で比べない）。初めのほうで崩れれば、それが反例

use super::recurring::{first, System};
use crate::eval::Params;
use crate::exact::assume::Props;
use crate::exact::term::{add, mul, pow, sub, Term};
use crate::exact::{commands, solve, vanish};
use crate::parser::{Expr, Formula, Rel};

pub(super) const WHY: &str = "漸化式の係数が 0 以上なので、続いた項で成り立ち、比べる等比数列が同じ漸化式の不等式を満たすことから、その先のどの番号でも成り立つ（強い帰納法）";

/// 番号の文字（利用者の書けない名前）
const INDEX: &str = "n′";

/// 実数の式の符号（0 は、式として 0 のときだけ）
fn sign(t: &Term) -> Option<i32> {
    let t = commands::expand(t);
    if vanish::vanishes(&t) {
        return Some(0);
    }
    crate::exact::values::real_sign(&t).filter(|s| *s != 0)
}

/// $c\,r^n$ の (c, r)
fn geometric(e: &Expr, n: &str, params: &Params) -> Option<(Term, Term)> {
    let own = e.substitute(&|v| (v == n).then(|| Expr::Var(INDEX.into())));
    let t = crate::complex_rows::term_of(&own, &[(INDEX, Term::Sym(INDEX.into()), Props::NATURAL)], params).ok()?;
    let (mut c, mut r) = (Vec::new(), Vec::new());
    let factors = if let Term::Mul(v) = t { v } else { vec![t] };
    for f in factors {
        if !solve::contains(&f, INDEX) {
            c.push(f);
            continue;
        }
        let Term::Pow(b, k) = f else { return None };
        if solve::contains(&b, INDEX) {
            return None;
        }
        let line = solve::poly_in(&commands::expand(&k), INDEX)?;
        let [k0, k1] = line.as_slice() else { return None };
        // 底が正なら、b^(k₀ + k₁n) = b^(k₀) (b^(k₁))ⁿ
        (sign(&b)? > 0).then_some(())?;
        c.push(pow((*b).clone(), k0.clone()));
        r.push(pow((*b).clone(), k1.clone()));
    }
    (!r.is_empty()).then(|| (mul(c), mul(r)))
}

/// 真偽（偽なら反例の番号も）。当てはまらなければ None
pub(super) fn decide(f: &Formula, params: &Params) -> Option<(bool, Option<(String, i64)>)> {
    let Formula::Quant { exists: false, var, range, body } = f else { return None };
    let Formula::Chain(c) = &**body else { return None };
    let ([l, r], [rel]) = (c.exprs.as_slice(), c.rels.as_slice()) else { return None };
    let from = first(range.as_deref())?;
    // 数列の側を左に
    let holds_terms = |e: &Expr| {
        let hit = std::cell::Cell::new(false);
        e.rewrite(&|x| {
            hit.set(hit.get() || matches!(x, Expr::Index { .. }));
            None
        });
        hit.get()
    };
    let turned = match rel {
        Rel::Lt => Rel::Gt,
        Rel::Le => Rel::Ge,
        Rel::Gt => Rel::Lt,
        Rel::Ge => Rel::Le,
        Rel::Eq => return None,
    };
    let (u, w, rel) = match (holds_terms(l), holds_terms(r)) {
        (true, false) => (super::induction::opened(l), r, *rel),
        (false, true) => (super::induction::opened(r), l, turned),
        _ => return None,
    };
    let system = System::new(&[&u], params)?;
    let p = system.weights(&u, var)?;
    let (c, r) = geometric(w, var, params)?;
    let below = matches!(rel, Rel::Lt | Rel::Le);
    // rᵐ − Σ pᵢ rᵐ⁻ⁱ の符号
    let m = p.len() as i64;
    let mut gap = vec![pow(r.clone(), Term::int(m))];
    gap.extend(p.iter().enumerate().map(|(i, q)| mul(vec![Term::Num(-q.clone()), pow(r.clone(), Term::int(m - 1 - i as i64))])));
    let gap = sign(&add(gap));
    // u のずれ（12 まで）のぶんも、決めた初めの項より先に
    let start = from.max(system.pinned() + 1) + m + 12;
    for k in from..start + m {
        let at = Term::Num(system.value(&u, var, k)?);
        let s = sign(&sub(at, mul(vec![c.clone(), pow(r.clone(), Term::int(k))])))?;
        let fine = match rel {
            Rel::Lt => s < 0,
            Rel::Le => s <= 0,
            Rel::Gt => s > 0,
            _ => s >= 0,
        };
        if !fine {
            return Some((false, Some((var.clone(), k))));
        }
    }
    // w が漸化式の不等式を満たす向き（c > 0 でなければ、向きが変わる）
    let up = sign(&c)?;
    let step = gap? * up;
    (if below { step >= 0 } else { step <= 0 }).then_some((true, None))
}
