//! 群の言葉（部分群・位数・巡回など）の無い、$\mathbb Z/n\mathbb Z$ の余りの多項式だけの文 $\forall a,b\in\mathbb Z/1000\mathbb Z\ ab=ba$ の見分け。
//!
//! そのような文は、群の行として見せるものが無く、答えは整数の文の道（`textbook/residue_sets.rs` と `judge/residue_grid.rs`）が出す。
//! ここで元の組を全部調べると、捨てるだけの計算に何秒もかかる

use super::read::E;

/// 法がこれより小さければ、調べるのもすぐなので、今までどおり
const SMALL: i64 = 16;

/// 余りの多項式の式か（文字は `bound` のもの。べきの指数は 0 以上の数）
fn polynomial(e: &E, bound: &[&str]) -> bool {
    match e {
        E::Num(_) => true,
        E::Name(n) => bound.contains(&n.as_str()),
        E::Neg(a) => polynomial(a, bound),
        E::Bin('+' | '-' | '*', a, b) => polynomial(a, bound) && polynomial(b, bound),
        E::Bin('^', a, k) => matches!(**k, E::Num(k) if k >= 0) && polynomial(a, bound),
        // a(b+c)
        E::Call(a, v) => v.len() == 1 && polynomial(a, bound) && polynomial(&v[0], bound),
        _ => false,
    }
}

fn statement<'a>(e: &'a E, bound: &mut Vec<&'a str>) -> bool {
    match e {
        E::Rel('=' | '≠', a, b) => polynomial(a, bound) && polynomial(b, bound),
        E::And(v) | E::Or(v) => v.iter().all(|e| statement(e, bound)),
        E::Imp(a, b) | E::Iff(a, b) => statement(a, bound) && statement(b, bound),
        E::Not(a) => statement(a, bound),
        E::Quant('∀' | '∃', v, over, body) => {
            let whole = |e: &E| matches!(e, E::Residues(n) if matches!(**n, E::Num(n) if n > SMALL));
            // ℤ/nℤ∖{0} も
            let most = |e: &E| matches!(e, E::Bin('∖', a, b) if whole(a) && matches!(&**b, E::List(v) if v.iter().all(|e| polynomial(e, &[]))));
            if !whole(over) && !most(over) {
                return false;
            }
            bound.push(v);
            let ok = statement(body, bound);
            bound.pop();
            ok
        }
        _ => false,
    }
}

/// 全部の文字が大きい $\mathbb Z/n\mathbb Z$ を動く、余りの多項式の等式だけの文か
pub(super) fn residues_only(e: &E) -> bool {
    matches!(e, E::Quant(..)) && statement(e, &mut Vec::new())
}
