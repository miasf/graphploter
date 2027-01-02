//! もとの集合の式に、値の決まっていない文字が残る冪集合 $A=\{k\in\mathbb Z\mid1\le k\le n\}$・$\mathcal P(A)$。
//!
//! $n$ の行をまだ打っていないとき、要素を並べられないことを「無限個」と言わない（$n$ が決まれば有限個）

use super::{Set, SetE};

/// 集合 `set` のもとの集合の式に残る、値の決まっていない文字（無ければ None）
pub(super) fn of(set: &Set) -> Option<String> {
    let region = match set {
        Set::Power(base) => return of(base),
        Set::Region(r) => r,
        _ => return None,
    };
    let mut s = region.set.clone();
    for _ in 0..32 {
        let SetE::Named(n) = &s else { break };
        s = crate::expand::set_def(n)?;
    }
    crate::expand::cycles::names_in_set(&s).into_iter().find(|n| super::free_letter(n)).map(|n| crate::expand::screen_name(&n))
}
