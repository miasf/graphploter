//! 順序数（$\varepsilon_0$ 未満）の計算（文書 42 の ST9）。式と図は知らない。
//!
//! カントールの標準形 $\omega^{\beta_1}c_1+\omega^{\beta_2}c_2+\cdots$（$\beta_1>\beta_2>\cdots$、$c_i$ は 1 以上の整数）で厳密に持つ。
//! 和は左の小さい項が消え（$1+\omega=\omega$）、積は右から分ける（$2\cdot\omega=\omega$、$\omega\cdot2=\omega+\omega$）

use std::cmp::Ordering;

/// 標準形の項の並び（大きい指数から。空なら 0）
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct Ordinal(Vec<(Ordinal, u64)>);

impl PartialOrd for Ordinal {
    fn partial_cmp(&self, o: &Ordinal) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

impl Ord for Ordinal {
    fn cmp(&self, o: &Ordinal) -> Ordering {
        for (a, b) in self.0.iter().zip(&o.0) {
            let c = a.0.cmp(&b.0).then(a.1.cmp(&b.1));
            if c != Ordering::Equal {
                return c;
            }
        }
        self.0.len().cmp(&o.0.len())
    }
}

/// 係数が大きすぎる
pub(crate) const LARGE: &str = "計算が大きすぎます（順序数の係数）";

impl Ordinal {
    pub(crate) fn whole(n: u64) -> Ordinal {
        Ordinal(if n == 0 { Vec::new() } else { vec![(Ordinal::default(), n)] })
    }

    pub(crate) fn omega() -> Ordinal {
        Ordinal::power_of(Ordinal::whole(1))
    }

    /// $\omega^e$
    pub(crate) fn power_of(e: Ordinal) -> Ordinal {
        Ordinal(vec![(e, 1)])
    }

    pub(crate) fn is_zero(&self) -> bool {
        self.0.is_empty()
    }

    /// 有限なら、その整数
    pub(crate) fn finite(&self) -> Option<u64> {
        match self.0.as_slice() {
            [] => Some(0),
            [(e, c)] if e.is_zero() => Some(*c),
            _ => None,
        }
    }

    /// 終わりの整数の部分
    fn tail(&self) -> u64 {
        self.0.last().filter(|t| t.0.is_zero()).map_or(0, |t| t.1)
    }

    /// 直前の数が無い（0 でない）
    pub(crate) fn is_limit(&self) -> bool {
        !self.is_zero() && self.tail() == 0
    }

    pub(crate) fn terms(&self) -> &[(Ordinal, u64)] {
        &self.0
    }

    pub(crate) fn add(&self, o: &Ordinal) -> Result<Ordinal, String> {
        let Some((lead, c)) = o.0.first() else { return Ok(self.clone()) };
        let mut out: Vec<(Ordinal, u64)> = self.0.iter().take_while(|t| t.0 > *lead).cloned().collect();
        let same = self.0.iter().find(|t| t.0 == *lead).map_or(0, |t| t.1);
        out.push((lead.clone(), same.checked_add(*c).ok_or(LARGE)?));
        out.extend(o.0[1..].iter().cloned());
        Ok(Ordinal(out))
    }

    pub(crate) fn mul(&self, o: &Ordinal) -> Result<Ordinal, String> {
        let Some((lead, c)) = self.0.first() else { return Ok(Ordinal::default()) };
        let mut out = Ordinal::default();
        for (e, k) in &o.0 {
            let part = if e.is_zero() {
                // 整数倍: 初めの項の係数だけが増える
                let mut t = self.0.clone();
                t[0].1 = c.checked_mul(*k).ok_or(LARGE)?;
                Ordinal(t)
            } else {
                Ordinal(vec![(lead.add(e)?, *k)])
            };
            out = out.add(&part)?;
        }
        Ok(out)
    }

    pub(crate) fn pow(&self, o: &Ordinal) -> Result<Ordinal, String> {
        if o.is_zero() {
            return Ok(Ordinal::whole(1));
        }
        match self.finite() {
            Some(0) => return Ok(Ordinal::default()),
            Some(1) => return Ok(Ordinal::whole(1)),
            _ => {}
        }
        let n = o.tail();
        let limit = Ordinal(o.0.iter().filter(|t| !t.0.is_zero()).cloned().collect());
        // 極限の部分 a^λ
        let mut out = if limit.is_zero() {
            Ordinal::whole(1)
        } else if self.finite().is_some() {
            // k^(ω·γ) = ω^γ: 指数を ω で左から割る
            let e = limit.0.iter().map(|(e, c)| {
                let less = match e.finite() {
                    Some(k) => Ordinal::whole(k - 1),
                    // 1 + e = e（e は無限）なので、そのまま
                    None => e.clone(),
                };
                (less, *c)
            });
            Ordinal::power_of(Ordinal(e.collect()))
        } else {
            Ordinal::power_of(self.0[0].0.mul(&limit)?)
        };
        if n > 4096 {
            return Err(LARGE.into());
        }
        for _ in 0..n {
            out = out.mul(self)?;
            if out.0.len() > 4096 {
                return Err(LARGE.into());
            }
        }
        Ok(out)
    }

    /// 同じ規則で増えていく列の、初めの数個から上限を（規則が読めなければ None）
    pub(crate) fn sup(v: &[Ordinal]) -> Option<Ordinal> {
        if v.len() < 3 || !v.windows(2).all(|w| w[0] < w[1]) {
            return None;
        }
        // 全部に共通の初めの項
        let shared = (0..).take_while(|k| v.iter().all(|a| a.0.get(*k).is_some() && a.0.get(*k) == v[0].0.get(*k))).count();
        // 初めの 1 つだけが短い ω, ω+1, ω+2, … も
        let first: Vec<(Ordinal, u64)> = v[0].0[..shared].to_vec();
        let rest: Vec<Option<&(Ordinal, u64)>> = v.iter().map(|a| a.0.get(shared)).collect();
        let rest: Vec<&(Ordinal, u64)> = if rest[0].is_none() { rest[1..].iter().copied().collect::<Option<_>>()? } else { rest.into_iter().collect::<Option<_>>()? };
        let bigger = if rest.len() >= 2 && rest.windows(2).all(|w| w[0].0 == w[1].0 && w[0].1 < w[1].1) {
            Ordinal::power_of(rest[0].0.add(&Ordinal::whole(1)).ok()?)
        } else {
            let e: Vec<Ordinal> = rest.iter().map(|t| t.0.clone()).collect();
            Ordinal::power_of(Ordinal::sup(&e)?)
        };
        Ordinal(first).add(&bigger).ok()
    }

    /// 説明の文 `ω²·3 + ω + 5`
    pub(crate) fn text(&self) -> String {
        if self.is_zero() {
            return "0".into();
        }
        let small = |n: u64| n.to_string().chars().map(|c| ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'][c as usize - '0' as usize]).collect::<String>();
        let one = |(e, c): &(Ordinal, u64)| {
            let base = match e.finite() {
                Some(0) => return c.to_string(),
                Some(1) => "ω".into(),
                Some(k) => format!("ω{}", small(k)),
                None => format!("ω^({})", e.text()),
            };
            if *c == 1 { base } else { format!("{base}·{c}") }
        };
        self.0.iter().map(one).collect::<Vec<_>>().join(" + ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(k: u64) -> Ordinal {
        Ordinal::whole(k)
    }

    #[test]
    fn sums_and_products() {
        let w = Ordinal::omega();
        assert_eq!(n(1).add(&w).unwrap(), w);
        assert_ne!(w.add(&n(1)).unwrap(), w);
        assert_eq!(n(2).mul(&w).unwrap(), w);
        assert_eq!(w.mul(&n(2)).unwrap(), w.add(&w).unwrap());
        // (ω + 1)·2 = ω·2 + 1、(ω + 1)·ω = ω²、2·(ω + 1) = ω + 2
        let a = w.add(&n(1)).unwrap();
        assert_eq!(a.mul(&n(2)).unwrap(), w.mul(&n(2)).unwrap().add(&n(1)).unwrap());
        assert_eq!(a.mul(&w).unwrap(), w.pow(&n(2)).unwrap());
        assert_eq!(n(2).mul(&a).unwrap(), w.add(&n(2)).unwrap());
        assert_eq!(w.mul(&n(0)).unwrap(), n(0));
    }

    #[test]
    fn powers() {
        let w = Ordinal::omega();
        // 2^ω = ω、2^(ω + 1) = ω·2、2^(ω²) = ω^ω、(ω + 1)² = ω² + ω + 1、(ω·2)^ω = ω^ω
        assert_eq!(n(2).pow(&w).unwrap(), w);
        assert_eq!(n(2).pow(&w.add(&n(1)).unwrap()).unwrap(), w.mul(&n(2)).unwrap());
        let ww = w.pow(&w).unwrap();
        assert_eq!(n(2).pow(&w.pow(&n(2)).unwrap()).unwrap(), ww);
        assert_eq!(w.add(&n(1)).unwrap().pow(&n(2)).unwrap().text(), "ω² + ω + 1");
        assert_eq!(w.mul(&n(2)).unwrap().pow(&w).unwrap(), ww);
        assert_eq!(ww.text(), "ω^(ω)");
        assert!(ww > w.pow(&n(9)).unwrap());
    }

    #[test]
    fn suprema() {
        let w = Ordinal::omega();
        let seq = |f: &dyn Fn(u64) -> Ordinal| Ordinal::sup(&(1..5).map(f).collect::<Vec<_>>());
        assert_eq!(seq(&n), Some(w.clone()));
        assert_eq!(seq(&|k| w.mul(&n(k)).unwrap()), Some(w.pow(&n(2)).unwrap()));
        assert_eq!(seq(&|k| w.pow(&n(k)).unwrap()), Some(w.pow(&w).unwrap()));
        assert_eq!(seq(&|k| w.add(&n(k - 1)).unwrap()), Some(w.mul(&n(2)).unwrap()));
        assert_eq!(seq(&|k| w.mul(&n(3)).unwrap().add(&n(k)).unwrap()), Some(w.mul(&n(4)).unwrap()));
        assert_eq!(seq(&|_| w.clone()), None);
    }
}
