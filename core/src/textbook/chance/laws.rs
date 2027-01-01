//! 母数が文字の分布の、積率 $E[X^k]$ の式

use super::poly::{Frac, Poly};
use crate::exact::num::Rat;

/// 母数の動く範囲（反例を探すとき）
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Role {
    /// 確率
    Share,
    /// 自然数
    Count,
    /// 正の数
    Positive,
    /// どの実数でも
    Real,
}

#[derive(Clone)]
pub(super) struct Law {
    pub name: &'static str,
    pub args: Vec<Frac>,
}

fn one() -> Frac {
    Frac::of(Poly::num(Rat::ONE))
}

fn int(n: u32) -> Frac {
    Frac::of(Poly::num(Rat::from(n)))
}

/// 第 2 種スターリング数
fn stirling(n: u32, k: u32) -> u32 {
    match (n, k) {
        (0, 0) => 1,
        (0, _) | (_, 0) => 0,
        _ => k * stirling(n - 1, k) + stirling(n - 1, k - 1),
    }
}

/// 分布の日本語の名前
pub(super) fn title(name: &str) -> &'static str {
    match name {
        "N" => "正規分布",
        "U" => "一様分布",
        "Bin" => "二項分布",
        "Ber" => "ベルヌーイ分布",
        "Geom" => "幾何分布",
        "Poisson" => "ポアソン分布",
        "Exp" => "指数分布",
        "Beta" => "ベータ分布",
        "Gamma" => "ガンマ分布",
        LATEST => "指数分布の最大値",
        _ => "カイ二乗分布",
    }
}

/// 独立な 2 つの指数分布の大きいほう（母数は 2 つの λ）。名前では書けない
pub(super) const LATEST: &str = "最大";

/// 分布の行の右の、名前と母数の文
pub(super) fn row(right: &str) -> Option<(&'static str, Vec<String>)> {
    let t = right.trim();
    match t.strip_prefix(LATEST).and_then(|r| r.strip_prefix('(')).and_then(|r| r.strip_suffix(')')) {
        Some(inner) => Some((LATEST, crate::views::set_of_sets::split(inner, |c| c == ',').into_iter().map(String::from).collect())),
        None => crate::views::random_law(t),
    }
}

impl Law {
    pub fn new(name: &'static str, args: Vec<Frac>) -> Option<Law> {
        let want = match name {
            "N" | "U" | "Bin" | "Beta" | "Gamma" | LATEST => 2,
            "Exp" | "Poisson" | "Ber" | "Geom" | "χ²" => 1,
            _ => return None,
        };
        (args.len() == want).then_some(Law { name, args })
    }

    pub fn roles(&self) -> Vec<Role> {
        match self.name {
            "N" => vec![Role::Real, Role::Positive],
            "U" => vec![Role::Real, Role::Real],
            "Bin" => vec![Role::Count, Role::Share],
            "Ber" | "Geom" => vec![Role::Share],
            "χ²" => vec![Role::Count],
            _ => vec![Role::Positive; self.args.len()],
        }
    }

    /// 母数の値が、分布の決まりに合うか
    pub fn fits(&self, v: &[f64]) -> bool {
        self.roles().iter().zip(v).all(|(r, v)| match r {
            Role::Share => *v > 0.0 && *v < 1.0,
            Role::Count => *v > 0.0 && v.fract() == 0.0,
            Role::Positive => *v > 0.0,
            Role::Real => true,
        }) && (self.name != "U" || v[0] < v[1])
    }

    /// 階乗積率 $E[X(X-1)\cdots(X-r+1)]$ の決まる分布
    fn falling(&self, r: u32) -> Option<Frac> {
        let a = &self.args[0];
        if r == 0 {
            return Some(one());
        }
        match self.name {
            "Poisson" => a.pow(r),
            "Ber" => Some(if r == 1 { a.clone() } else { int(0) }),
            "Bin" => {
                let mut out = self.args[1].pow(r)?;
                for k in 0..r {
                    out = out.mul(&a.sub(&int(k))?)?;
                }
                Some(out)
            }
            // 初めて当たるまでの回数: r! (1−p)^{r−1} / p^r
            "Geom" => {
                let rest = one().sub(a)?.pow(r - 1)?;
                int((1..=r).product()).mul(&rest)?.div(&a.pow(r)?)
            }
            _ => None,
        }
    }

    /// $E[X^k]$
    pub fn moment(&self, k: u32) -> Option<Frac> {
        if k == 0 {
            return Some(one());
        }
        let a = &self.args[0];
        // 形 s の、s(s+1)…(s+k−1)
        let rising = |s: &Frac| (0..k).try_fold(one(), |p, i| p.mul(&s.add(&int(i))?));
        match self.name {
            "N" => {
                let (mut before, mut now) = (one(), a.clone());
                for i in 1..k {
                    let next = a.mul(&now)?.add(&int(i).mul(&self.args[1])?.mul(&before)?)?;
                    before = now;
                    now = next;
                }
                Some(now)
            }
            // (b^{k+1} − a^{k+1}) / ((k+1)(b−a)) = Σ a^i b^{k−i} / (k+1)
            "U" => {
                let mut sum = int(0);
                for i in 0..=k {
                    sum = sum.add(&a.pow(i)?.mul(&self.args[1].pow(k - i)?)?)?;
                }
                sum.div(&int(k + 1))
            }
            "Exp" => int((1..=k).product()).div(&a.pow(k)?),
            // max^k = X^k + Y^k − min^k
            LATEST => {
                let b = &self.args[1];
                let part = |r: &Frac| int((1..=k).product()).div(&r.pow(k)?);
                part(a)?.add(&part(b)?)?.sub(&part(&a.add(b)?)?)
            }
            "Gamma" => rising(a)?.mul(&self.args[1].pow(k)?),
            "χ²" => rising(&a.div(&int(2))?)?.mul(&int(2).pow(k)?),
            "Beta" => rising(a)?.div(&rising(&a.add(&self.args[1])?)?),
            _ => (1..=k).try_fold(int(0), |s, r| s.add(&int(stirling(k, r)).mul(&self.falling(r)?)?)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 分布を並べて足した値と、積率の式
    #[test]
    fn moments_agree_with_sums() {
        let half = Frac::of(Poly::num(Rat::from(1) / Rat::from(3)));
        let value = |f: Frac| f.eval(&|_| None).unwrap().to_f64().value();
        let coin = Law::new("Bin", vec![int(5), half.clone()]).unwrap();
        let first = Law::new("Geom", vec![half.clone()]).unwrap();
        let rare = Law::new("Poisson", vec![int(2)]).unwrap();
        let p = 1.0 / 3.0;
        for k in 1..=4u32 {
            let choose = [1.0, 5.0, 10.0, 10.0, 5.0, 1.0];
            let want: f64 = (0..=5).map(|j| choose[j] * f64::powi(p, j as i32) * f64::powi(1.0 - p, 5 - j as i32) * (j as f64).powi(k as i32)).sum();
            assert!((value(coin.moment(k).unwrap()) - want).abs() < 1e-9, "二項 {k}");
            let want: f64 = (1..400).map(|j| p * f64::powi(1.0 - p, j - 1) * f64::from(j).powi(k as i32)).sum();
            assert!((value(first.moment(k).unwrap()) - want).abs() < 1e-6 * want, "幾何 {k}");
            let mut mass = (-2.0f64).exp();
            let mut want = 0.0;
            for j in 1..60 {
                mass *= 2.0 / f64::from(j);
                want += mass * f64::from(j).powi(k as i32);
            }
            assert!((value(rare.moment(k).unwrap()) - want).abs() < 1e-8, "ポアソン {k}");
        }
        // 積分で分かる値: N(1,4) の E[X³]=13・E[X⁴]=73、U(0,2) の E[X³]=2、Exp(2) の E[X²]=1/2、Beta(2,1) の E[X²]=1/2、Gamma(2,3) の E[X²]=54、χ²(3) の E[X²]=15
        for (name, args, k, want) in [("N", vec![1, 4], 3, 13.0), ("N", vec![1, 4], 4, 73.0), ("U", vec![0, 2], 3, 2.0), ("Exp", vec![2], 2, 0.5), ("Beta", vec![2, 1], 2, 0.5), ("Gamma", vec![2, 3], 2, 54.0), ("χ²", vec![3], 2, 15.0)] {
            let law = Law::new(name, args.into_iter().map(int).collect()).unwrap();
            assert!((value(law.moment(k).unwrap()) - want).abs() < 1e-12, "{name} {k}");
        }
    }
}
