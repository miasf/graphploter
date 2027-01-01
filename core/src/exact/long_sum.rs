//! 端が数の、項の多い和 $\sum_{k=1}^{10^9}k^3$・$\sum_{k=1}^{10^9}\frac1{k(k+1)}$・$\sum_{k=0}^{10^6}2^{-k}$ の厳密値。
//! 積 $\prod_{k=2}^{10^5}(1-\frac1{k^2})$ も同じ。
//!
//! 1 項ずつ足さずに、上の端を文字にした閉じた形（[`super::finite_sum`]）へ端の数を入れる。閉じた形は、項に値のある番号でだけ
//! 和と等しいので、先に、項の分母が範囲の中の整数で 0 にならないことを確かめる（$\sum_{k=1}^{10^6}\frac1{(k-500)(k-501)}$ には値が無い）

use super::num::{self, Int, Rat};
use super::term::Term;
use super::{finite_prod, finite_sum, poly, Budget};

/// 閉じた形の、上の端の文字
const END: &str = "N";

/// 和（`sum`）か積の値。閉じた形が無い・分母が 0 になりうるなら None
pub(super) fn total(t: &Term, k: &str, a: &Int, b: &Int, sum: bool) -> Option<Term> {
    if k == END || mentions(t, END) {
        return None;
    }
    let budget = Budget::new(super::DEFAULT_WORK / 5);
    if !defined(t, k, a, b, &budget) {
        return None;
    }
    let end = Term::Sym(END.into());
    let whole = |v: &Int| Term::Num(Rat::from(v.clone()));
    let value = |t: &Term, a: &Int, b: &Int| -> Option<Term> {
        let (low, high) = (whole(a), whole(b));
        let closed = if sum { finite_sum::closed_form(t, k, &low, &end, &budget) } else { finite_prod::closed_form(t, k, &low, &end, &budget) }.ok()??;
        super::diff::subst_checked(&closed, END, &high).ok().filter(|v| !v.has_division_by_zero())
    };
    // 範囲の外の番号で分母が 0 になる項は、初めの番号を 0 にずらして
    value(t, a, b).or_else(|| {
        let moved = super::diff::subst_checked(t, k, &super::term::add(vec![Term::Sym(k.into()), whole(a)])).ok()?;
        value(&moved, &Int::ZERO, &(b.clone() - a.clone()))
    })
}

fn mentions(t: &Term, name: &str) -> bool {
    let mut names = Vec::new();
    super::solve::collect_syms(t, &mut names);
    names.iter().any(|n| n == name)
}

/// 項の、番号 k の入った分母がどれも有理数の係数の多項式で、a から b までの整数で 0 にならないか
fn defined(t: &Term, k: &str, a: &Int, b: &Int, budget: &Budget) -> bool {
    let inside = |v: &[Term]| v.iter().all(|u| defined(u, k, a, b, budget));
    match t {
        Term::Sym(_) | Term::Num(_) | Term::Atom(_) => true,
        Term::Add(v) | Term::Mul(v) => inside(v),
        Term::Pow(base, e) => {
            if !defined(base, k, a, b, budget) || !defined(e, k, a, b, budget) {
                return false;
            }
            if !mentions(base, k) {
                // rᵏ: 0 のべきは番号で値が変わる
                return !base.is_zero();
            }
            let Some(power) = e.as_rat().and_then(num::as_int) else { return false };
            if power >= Int::ZERO {
                return true;
            }
            let Some(p) = poly::to_poly(base, k) else { return false };
            let Ok(roots) = poly::rational_roots(&p, budget) else { return false };
            !roots.iter().filter_map(num::as_int).any(|r| *a <= r && r <= *b)
        }
        // 階乗・三角関数などは、ここでは扱わない（番号が無ければ、ただの係数）
        t => !mentions(t, k),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exact::term::{add, mul, pow};

    fn whole(v: i64) -> Int {
        Int::from(v)
    }

    /// 1/(k(k+1)) の和は 1 − 1/(n+1)。1/((k−50)(k−51)) は、範囲に 50 があれば答えない
    #[test]
    fn telescoping_sums_need_every_term() {
        let k = || Term::Sym("k".into());
        let under = |a: i64, b: i64| mul(vec![pow(add(vec![k(), Term::int(a)]), Term::int(-1)), pow(add(vec![k(), Term::int(b)]), Term::int(-1))]);
        let n = 1_000_000_000i64;
        let want = Rat::ONE - Rat::from_parts(Int::ONE, (n as u64 + 1).into());
        assert_eq!(total(&under(0, 1), "k", &whole(1), &whole(n), true).and_then(|t| t.as_rat().cloned()), Some(want));
        assert_eq!(total(&under(-50, -51), "k", &whole(1), &whole(n), true), None);
        assert!(total(&under(-50, -51), "k", &whole(52), &whole(n), true).is_some());
    }
}
