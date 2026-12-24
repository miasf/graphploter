//! 分数の格子 $b+c\,\mathbb Z[D^{-1}]$（文書 34 の NS3）: $b+c\frac pq$（$p\in\mathbb Z$、$q$ は素数の集まり $D$ だけでできた正の整数）。
//!
//! $D=\varnothing$ が等間隔の点 $b+c\mathbb Z$、$D$ = 全部の素数が $\mathbb Q$、$D=\{2,5\}$ が 10 進の有限小数。
//! 2 つの共通部分は空か、同じ種類の格子（素数ごとに見ると、$D$ に無い素数での割り切れ方の条件 1 つ）なので、有限回の gcd だけでちょうど計算できる

use crate::exact::num::{self, Int, Rat};
use dashu::base::Abs;
use std::collections::BTreeSet;

/// 素数の集まり: 有限個か、有限個を除いた全部
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Primes {
    Only(BTreeSet<Int>),
    AllBut(BTreeSet<Int>),
}

impl Primes {
    pub fn none() -> Primes {
        Primes::Only(BTreeSet::new())
    }

    pub fn all() -> Primes {
        Primes::AllBut(BTreeSet::new())
    }

    /// n を割る素数。素因数分解が終わらなければ None
    pub fn of(n: &Int) -> Option<Primes> {
        factors(n).map(Primes::Only)
    }

    /// n を割らない素数の全部
    pub fn prime_to(n: &Int) -> Option<Primes> {
        factors(n).map(Primes::AllBut)
    }

    pub fn is_empty(&self) -> bool {
        matches!(self, Primes::Only(s) if s.is_empty())
    }

    pub fn union(&self, o: &Primes) -> Primes {
        use Primes::{AllBut, Only};
        match (self, o) {
            (Only(a), Only(b)) => Only(a | b),
            (AllBut(a), AllBut(b)) => AllBut(a & b),
            (AllBut(a), Only(b)) | (Only(b), AllBut(a)) => AllBut(a - b),
        }
    }

    pub fn inter(&self, o: &Primes) -> Primes {
        use Primes::{AllBut, Only};
        match (self, o) {
            (Only(a), Only(b)) => Only(a & b),
            (AllBut(a), AllBut(b)) => AllBut(a | b),
            (AllBut(a), Only(b)) | (Only(b), AllBut(a)) => Only(b - a),
        }
    }

    /// 正の整数 n を（この集まりの素数の部分, 残り）に
    fn split(&self, n: &Int) -> (Int, Int) {
        let (Primes::Only(s) | Primes::AllBut(s)) = self;
        let (mut listed, mut rest) = (Int::ONE, n.clone());
        for p in s {
            while (&rest % p).is_zero() {
                rest /= p;
                listed *= p;
            }
        }
        if matches!(self, Primes::Only(_)) { (listed, rest) } else { (rest, listed) }
    }

    /// この集まりの素数だけでできた、2 以上の小さい数（反例を探すときの分母）
    pub fn small(&self) -> Int {
        match self {
            Primes::Only(s) => s.first().cloned().unwrap_or(Int::ONE),
            Primes::AllBut(s) => (2u32..).map(Int::from).find(|p| num::is_prime(p) && !s.contains(p)).unwrap_or(Int::ONE),
        }
    }
}

fn factors(n: &Int) -> Option<BTreeSet<Int>> {
    let (f, rest) = num::factor_int(n, &crate::exact::Budget::new(200_000)).ok()?;
    rest.is_none().then(|| f.into_iter().map(|p| p.0).collect())
}

pub(super) fn den(q: &Rat) -> Int {
    Int::from(q.denominator().clone())
}

pub(super) fn whole(q: &Rat) -> bool {
    num::as_int(q).is_some()
}

pub(super) fn floor(q: &Rat) -> Int {
    let (n, d) = (q.numerator().clone(), den(q));
    let r = num::modulo(&n, &d);
    (n - r) / d
}

fn fraction(n: Int, d: Int) -> Rat {
    Rat::from(n) / Rat::from(d)
}

/// 正の分数どうしの最大公約数（a ℤ + b ℤ を作る数）
pub(super) fn gcd(a: &Rat, b: &Rat) -> Rat {
    let l = num::lcm(&den(a), &den(b));
    let up = |q: &Rat| num::as_int(&(q * Rat::from(l.clone()))).unwrap_or(Int::ONE);
    fraction(num::gcd(&up(a), &up(b)), l.clone())
}

/// 正の分数どうしの最小公倍数
fn lcm(a: &Rat, b: &Rat) -> Rat {
    a * b / gcd(a, b)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Coset {
    /// 基準の点（同じ集合なら同じ値にそろえてある）
    pub b: Rat,
    /// 間（正。`d` の素数を含まない）
    pub c: Rat,
    pub d: Primes,
}

impl Coset {
    /// $b+c\,\mathbb Z[D^{-1}]$。c = 0 なら None
    pub fn new(b: Rat, c: Rat, d: Primes) -> Option<Coset> {
        if c.is_zero() {
            return None;
        }
        let c = c.abs();
        let c = fraction(d.split(c.numerator()).1, d.split(&den(&c)).1);
        // b/c = m/(n₁n₂)（n₁ は D の素数、n₂ は残り）を、ℤ[1/D] を法として r/n₂（0 ≤ r < n₂）に
        let t = &b / &c;
        let (n1, n2) = d.split(&den(&t));
        let r = num::modulo(&(t.numerator() * num::mod_inverse(&num::modulo(&n1, &n2), &n2)?), &n2);
        Some(Coset { b: fraction(r, n2) * &c, c, d })
    }

    pub fn integers() -> Coset {
        Coset { b: Rat::ZERO, c: Rat::ONE, d: Primes::none() }
    }

    pub fn rationals() -> Coset {
        Coset { b: Rat::ZERO, c: Rat::ONE, d: Primes::all() }
    }

    pub fn is_group(&self) -> bool {
        self.b.is_zero()
    }

    /// どの区間にも詰まっているか（等間隔の点でないか）
    pub fn dense(&self) -> bool {
        !self.d.is_empty()
    }

    pub fn contains(&self, x: &Rat) -> bool {
        self.d.split(&den(&((x - &self.b) / &self.c))).1 == Int::ONE
    }

    pub fn meet(&self, o: &Coset) -> Option<Coset> {
        let delta = &o.b - &self.b;
        let (left, both) = (|c: &Rat, d: &Primes| (d.split(c.numerator()), d.split(&den(c))), self.d.inter(&o.d));
        // b₁ + (c₁/s) u = b₂ + (c₂/t) w
        let n = den(&delta);
        let (s, t) = (self.d.split(&n).0, o.d.split(&n).0);
        let (a, b) = (&self.c / Rat::from(s), &o.c / Rat::from(t));
        let x = if delta.is_zero() {
            self.b.clone()
        } else {
            let g = gcd(&a, &b);
            let k = num::as_int(&(&delta / &g))?;
            let (p, m) = (num::as_int(&(&a / &g))?, num::as_int(&(&b / &g))?);
            let u = num::modulo(&(k * num::mod_inverse(&num::modulo(&p, &m), &m)?), &m);
            &self.b + a * Rat::from(u)
        };
        // 間: 両方に無い素数は大きいほう、片方だけにある素数はもう片方のまま
        let ((n1, n2), (d1, d2)) = left(&self.c, &o.d);
        let ((m1, m2), (e1, e2)) = left(&o.c, &self.d);
        let c = lcm(&fraction(n2, d2), &fraction(m2, e2)) * fraction(n1, d1) * fraction(m1, e1);
        Coset::new(x, c, both)
    }

    /// o に含まれるか
    pub fn within(&self, o: &Coset) -> bool {
        self.meet(o).as_ref() == Some(self)
    }

    /// 自分の中の、o ⊆ self の剰余類の数（有限でなければ None）
    pub fn index_of(&self, o: &Coset) -> Option<Int> {
        if self.d != o.d {
            return None;
        }
        num::as_int(&(&o.c / &self.c))
    }

    /// $\{x+y\}$
    pub fn sum(&self, o: &Coset) -> Option<Coset> {
        let d = self.d.union(&o.d);
        let strip = |c: &Rat| fraction(d.split(c.numerator()).1, d.split(&den(c)).1);
        let c = gcd(&strip(&self.c), &strip(&o.c));
        Coset::new(&self.b + &o.b, c, d)
    }

    /// $\{ax+q\}$（a ≠ 0）
    pub fn moved(&self, a: &Rat, q: &Rat) -> Option<Coset> {
        Coset::new(&self.b * a + q, &self.c * a, self.d.clone())
    }

    /// 番号 k の点（$b+ck$）
    pub fn at(&self, k: &Int) -> Rat {
        &self.b + &self.c * Rat::from(k.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn q(n: i64, d: i64) -> Rat {
        fraction(Int::from(n), Int::from(d))
    }

    fn coset(b: Rat, c: Rat, d: &[i64], but: bool) -> Coset {
        let s = d.iter().map(|p| Int::from(*p)).collect();
        Coset::new(b, c, if but { Primes::AllBut(s) } else { Primes::Only(s) }).unwrap()
    }

    /// 共通部分・和・標準の形を、小さい分数の全部で定義どおりに確かめる
    #[test]
    fn meets_and_sums_agree_with_membership() {
        let mut all = Vec::new();
        for (d, but) in [(&[][..], false), (&[2][..], false), (&[2, 5][..], false), (&[][..], true), (&[2, 3][..], true), (&[3][..], true)] {
            for (b, c) in [(q(0, 1), q(1, 1)), (q(1, 1), q(3, 1)), (q(1, 3), q(2, 1)), (q(-1, 2), q(5, 6)), (q(2, 9), q(4, 3))] {
                all.push(coset(b, c, d, but));
            }
        }
        let points: Vec<Rat> = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 15, 18, 21, 36, 45, 63, 90, 126].iter().flat_map(|d| (-60..60).map(move |n| q(n, *d))).collect();
        let within = |a: &Coset, b: &Coset| points.iter().filter(|x| a.contains(x)).all(|x| b.contains(x));
        for a in &all {
            assert!(a.contains(&a.b) && a.contains(&a.at(&Int::from(-7))), "{a:?}");
            for b in &all {
                let m = a.meet(b);
                for x in &points {
                    let want = a.contains(x) && b.contains(x);
                    assert_eq!(m.as_ref().is_some_and(|m| m.contains(x)), want, "{a:?} ∩ {b:?} = {m:?}, x = {x}");
                }
                assert_eq!(m, b.meet(a));
                assert_eq!(a.within(b), within(a, b), "{a:?} ⊆ {b:?}");
                let s = a.sum(b).unwrap();
                for k in -5..5 {
                    assert!(s.contains(&(a.at(&Int::from(k)) + b.at(&Int::from(2 * k + 1)))));
                }
            }
        }
    }

    #[test]
    fn same_set_same_form() {
        assert_eq!(coset(q(5, 4), q(6, 1), &[2], false), coset(q(-7, 4), q(3, 1), &[2], false));
        assert_eq!(coset(q(7, 1), q(-3, 1), &[], false), coset(q(1, 1), q(3, 1), &[], false));
        assert_eq!(coset(q(22, 7), q(5, 9), &[], true), Coset::rationals());
        let (a, b) = (coset(q(0, 1), q(4, 1), &[], false), coset(q(0, 1), q(6, 1), &[], false));
        assert_eq!(a.sum(&b).unwrap(), coset(q(0, 1), q(2, 1), &[], false));
        assert_eq!(a.meet(&b).unwrap(), coset(q(0, 1), q(12, 1), &[], false));
        assert_eq!(a.meet(&coset(q(1, 1), q(2, 1), &[], false)), None);
        assert_eq!(Coset::integers().index_of(&a), Some(Int::from(4)));
    }
}
