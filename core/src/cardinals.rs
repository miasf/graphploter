//! 濃度の計算（文書 42 の ST9）。集合の読み方と図は知らない。
//!
//! 選択公理つきの集合論（ZFC）で決まることだけを答える。無限の濃度は、$\beth_0=\aleph_0$・$\beth_{k+1}=2^{\beth_k}$（$\beth_1=\mathfrak c$）と
//! $\aleph_k$ の 2 つの列で持つ。$\aleph_1=2^{\aleph_0}$ のように、この公理からは真とも偽とも決まらないものは [`Fact::Independent`]

use std::cmp::Ordering;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Card {
    Finite(u64),
    /// $\beth_k$（0 は $\aleph_0$、1 は $2^{\aleph_0}=\mathfrak c$）
    Beth(u32),
    /// $\aleph_k$（$k\ge1$）
    Aleph(u32),
}

/// 比べた答え
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Fact {
    Yes,
    No,
    /// この公理からは決まらない
    Independent,
}

use Card::{Aleph, Beth, Finite};

pub(crate) const UNKNOWN: &str = "この濃度の計算は、この公理からは 1 つに決まらないか、まだ計算できません";

impl Card {
    pub(crate) fn aleph(k: u32) -> Card {
        if k == 0 { Beth(0) } else { Aleph(k) }
    }

    pub(crate) fn infinite(self) -> bool {
        !matches!(self, Finite(_))
    }

    /// 決まっている大小（決まらなければ None）
    fn order(self, o: Card) -> Option<Ordering> {
        match (self, o) {
            (Finite(a), Finite(b)) => Some(a.cmp(&b)),
            (Finite(_), _) => Some(Ordering::Less),
            (_, Finite(_)) => Some(Ordering::Greater),
            (Beth(a), Beth(b)) | (Aleph(a), Aleph(b)) => Some(a.cmp(&b)),
            (Beth(0), Aleph(_)) => Some(Ordering::Less),
            (Aleph(_), Beth(0)) => Some(Ordering::Greater),
            // ℵ_k ≤ ℶ_k < ℶ_j（k < j）。ほかは決まらない
            (Aleph(k), Beth(j)) => (k < j).then_some(Ordering::Less),
            (Beth(j), Aleph(k)) => (k < j).then_some(Ordering::Greater),
        }
    }

    /// $\kappa\le\lambda$
    pub(crate) fn at_most(self, o: Card) -> Fact {
        match (self.order(o), self, o) {
            (Some(c), _, _) => if c.is_le() { Fact::Yes } else { Fact::No },
            // ℵ_k ≤ ℶ_k は、いつも
            (None, Aleph(k), Beth(j)) if k <= j => Fact::Yes,
            _ => Fact::Independent,
        }
    }

    pub(crate) fn equals(self, o: Card) -> Fact {
        match self.order(o) {
            Some(Ordering::Equal) => Fact::Yes,
            Some(_) => Fact::No,
            None => Fact::Independent,
        }
    }

    pub(crate) fn below(self, o: Card) -> Fact {
        match self.order(o) {
            Some(Ordering::Less) => Fact::Yes,
            Some(_) => Fact::No,
            None => Fact::Independent,
        }
    }

    fn larger(self, o: Card) -> Result<Card, String> {
        if self.at_most(o) == Fact::Yes {
            Ok(o)
        } else if o.at_most(self) == Fact::Yes {
            Ok(self)
        } else {
            Err(UNKNOWN.into())
        }
    }

    pub(crate) fn add(self, o: Card) -> Result<Card, String> {
        match (self, o) {
            (Finite(a), Finite(b)) => a.checked_add(b).map(Finite).ok_or_else(|| "計算が大きすぎます".into()),
            _ => self.larger(o),
        }
    }

    pub(crate) fn mul(self, o: Card) -> Result<Card, String> {
        match (self, o) {
            (Finite(a), Finite(b)) => a.checked_mul(b).map(Finite).ok_or_else(|| "計算が大きすぎます".into()),
            (Finite(0), _) | (_, Finite(0)) => Ok(Finite(0)),
            _ => self.larger(o),
        }
    }

    pub(crate) fn pow(self, o: Card) -> Result<Card, String> {
        match (self, o) {
            (_, Finite(0)) => Ok(Finite(1)),
            (Finite(0), _) => Ok(Finite(0)),
            (Finite(1), _) => Ok(Finite(1)),
            (Finite(a), Finite(b)) => u32::try_from(b).ok().and_then(|b| a.checked_pow(b)).map(Finite).ok_or_else(|| "計算が大きすぎます".into()),
            (k, Finite(_)) => Ok(k),
            // 2 ≤ κ ≤ 2^λ なら κ^λ = 2^λ
            (_, Beth(j)) if self.at_most(Beth(j + 1)) == Fact::Yes => Ok(Beth(j + 1)),
            // ℶ_k^λ = 2^(ℶ_(k−1)·λ)
            (Beth(k), Beth(j)) if k > j + 1 => Ok(Beth(k)),
            _ => Err(UNKNOWN.into()),
        }
    }

    pub(crate) fn text(self) -> String {
        match self {
            Finite(n) => n.to_string(),
            Beth(0) => "ℵ₀（可算無限）".into(),
            Beth(1) => "2^ℵ₀ = 𝔠（非可算）".into(),
            Beth(k) => format!("{}（非可算）", (1..k).fold("2^𝔠".to_string(), |t, j| if j == 1 { t } else { format!("2^({t})") })),
            Aleph(k) => format!("ℵ{}（非可算）", char::from_u32('₀' as u32 + k).map_or(format!("_{k}"), String::from)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arithmetic() {
        let (a0, c) = (Beth(0), Beth(1));
        assert_eq!(a0.add(Finite(3)), Ok(a0));
        assert_eq!(a0.mul(a0), Ok(a0));
        assert_eq!(a0.mul(Finite(0)), Ok(Finite(0)));
        assert_eq!(Finite(2).pow(a0), Ok(c));
        assert_eq!(a0.pow(a0), Ok(c));
        assert_eq!(c.pow(a0), Ok(c));
        assert_eq!(a0.pow(Finite(3)), Ok(a0));
        assert_eq!(Finite(2).pow(c), Ok(Beth(2)));
        assert_eq!(c.pow(c), Ok(Beth(2)));
        assert_eq!(Beth(3).pow(a0), Ok(Beth(3)));
        assert_eq!(Aleph(1).add(c), Ok(c));
        assert!(Aleph(2).add(c).is_err() && Finite(2).pow(Aleph(1)).is_err());
    }

    /// 連続体仮説は決まらない。ℵ₁ ≤ 𝔠 と、ℵ₁ < 2^𝔠 は決まる
    #[test]
    fn what_the_axioms_decide() {
        let c = Beth(1);
        assert_eq!(Beth(0).below(c), Fact::Yes);
        assert_eq!(Aleph(1).equals(c), Fact::Independent);
        assert_eq!(Aleph(1).below(c), Fact::Independent);
        assert_eq!(Aleph(1).at_most(c), Fact::Yes);
        assert_eq!(c.at_most(Aleph(1)), Fact::Independent);
        assert_eq!(Aleph(2).at_most(c), Fact::Independent);
        assert_eq!(Aleph(1).below(Beth(2)), Fact::Yes);
        assert_eq!(Aleph(1).equals(Beth(0)), Fact::No);
        assert_eq!(Aleph(1).below(Aleph(2)), Fact::Yes);
    }
}
