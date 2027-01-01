//! 割り切る番号の和 $\sum_{d\mid N}d$・$\prod_{d\mid N}d$・$\sum_{p\mid N}1$（p は素数）・$\sum_{d^2\mid N}\mu(d)$ の番号の候補。
//!
//! 1 から N までを 1 つずつ割ってみる代わりに、N を素因数分解して約数を並べる（$N=2^{31}$ でも 32 個）。
//! ほかの条件（大きさ・素数・互いに素）は、並べた約数を今までどおり 1 つずつ調べて選ぶ。

use super::lattice;
use crate::functions::Func;
use crate::logic::{Lit, Op};
use crate::parser::Expr;

/// 正確に書ける整数の上限 $2^{53}$
const SAFE: f64 = 9_007_199_254_740_992.0;
/// これより狭い範囲は、今までどおり全部を調べる
pub(super) const SHORT: f64 = 4096.0;

impl super::Expander<'_> {
    /// 条件のどのかたまりにも「v が N を割り切る」（$v^k\mid N$ も）があれば、N の約数（正と負）のうち [lo, hi] のもの。
    /// 無ければ None。約数が倍精度でちょうど書けない大きさなら、理由
    pub(super) fn divisor_candidates(&mut self, v: &str, clauses: &[Vec<Lit>], lo: f64, hi: f64) -> Option<Result<Vec<Vec<f64>>, String>> {
        let mut out: Vec<f64> = Vec::new();
        if clauses.is_empty() {
            return None;
        }
        for c in clauses {
            let whole = c.iter().find_map(|lit| {
                if let Some((n, _, _)) = lattice::power_divisor(lit).filter(|(n, name, _)| *name == v && !n.uses_var(v)) {
                    return Some(n.clone());
                }
                let (Expr::Call(Func::Mod, args), Op::Eq, Expr::Num(0.0)) = (&lit.l, lit.op, &lit.r) else { return None };
                match args.as_slice() {
                    [n, Expr::Var(name)] if name == v && !n.uses_var(v) => Some(n.clone()),
                    _ => None,
                }
            })?;
            let n = match self.whole_size(&whole)? {
                Ok(n) => n,
                Err(e) => return Some(Err(e)),
            };
            out.extend(divisors(n).into_iter().flat_map(|d| [-(d as f64), d as f64]));
        }
        out.retain(|d| (lo..=hi).contains(d));
        out.sort_by(f64::total_cmp);
        out.dedup();
        Some(Ok(out.into_iter().map(|d| vec![d]).collect()))
    }

    /// 0 でない整数 N の大きさ。倍精度に収まらなければ、分数の計算で確かめる
    fn whole_size(&mut self, e: &Expr) -> Option<Result<u64, String>> {
        let opened = self.scalar(e).ok()?;
        let x = self.const_value(&opened, "Σ・Π の条件").ok()?.abs();
        if x < SAFE {
            return (x != 0.0 && x.fract() == 0.0).then_some(Ok(x as u64));
        }
        // 2⁶⁰ のように、約数がどれもちょうど書ける数だけ
        let exact = crate::judge::fraction_of(e, self.params).and_then(|q| crate::exact::num::as_int(&q)).and_then(|n| i128::try_from(&n).ok());
        let fits = |d: u64| (d as f64) as u128 == u128::from(d);
        match exact.and_then(|n| u64::try_from(n.unsigned_abs()).ok()) {
            Some(n) if divisors(n).into_iter().all(fits) => Some(Ok(n)),
            _ => Some(Err("割り切られる数が大きすぎて、約数を正確に並べられません（2⁵³ ≈ 9.0×10¹⁵ までの数にしてください）".into())),
        }
    }
}

/// n の正の約数（小さい順）
pub(crate) fn divisors(n: u64) -> Vec<u64> {
    let mut out = vec![1u64];
    for (p, k) in crate::arith::factor(n) {
        let old = out.len();
        let mut power = 1u64;
        for _ in 0..k {
            power *= p;
            let more: Vec<u64> = out[..old].iter().map(|d| d * power).collect();
            out.extend(more);
        }
    }
    out.sort_unstable();
    out
}

#[cfg(test)]
mod tests {
    use super::divisors;

    /// 1 つずつ割って数えたものと同じ。大きい 2 のべき・大きい素数の積も
    #[test]
    fn divisors_match_trial_division() {
        for n in 1..=600u64 {
            assert_eq!(divisors(n), (1..=n).filter(|d| n % d == 0).collect::<Vec<_>>(), "{n}");
        }
        assert_eq!(divisors(1 << 40).len(), 41);
        assert_eq!(divisors(1_000_000_000_000).len(), 169);
        assert_eq!(divisors(1_000_003 * 999_983), vec![1, 999_983, 1_000_003, 1_000_003 * 999_983]);
    }
}
