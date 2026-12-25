//! $p$ 進の絶対値と付値の計算（文書 42 の ST9）。式と図は知らない。
//!
//! $v_p(x)$ は $x\ne0$ が $p$ で割れる回数（分母にあれば負）、$v_p(0)=\infty$。$\lvert x\rvert_p=p^{-v_p(x)}$、$\lvert0\rvert_p=0$。
//! 値は分数のまま扱い、丸めない

use crate::exact::num::{is_prime_certain, mod_inverse, modulo, Int, Rat};

/// $v_p(x)$（$x=0$ なら None = ∞）
pub(crate) fn valuation(x: &Rat, p: &Int) -> Option<i64> {
    let times = |mut n: Int| {
        let mut k = 0;
        while (&n % p).is_zero() {
            n /= p;
            k += 1;
        }
        k
    };
    (!x.is_zero()).then(|| times(x.numerator().clone()) - times(Int::from(x.denominator().clone())))
}

/// $b^k$（$k$ は負でもよい。$b\ne0$）
pub(crate) fn power(b: &Rat, k: i64) -> Rat {
    let up = (0..k.unsigned_abs()).fold(Rat::ONE, |r, _| r * b);
    if k < 0 { Rat::ONE / up } else { up }
}

/// $\lvert x\rvert_p$
pub(crate) fn norm(x: &Rat, p: &Int) -> Rat {
    valuation(x, p).map_or(Rat::ZERO, |v| power(&Rat::from(p.clone()), -v))
}

/// 素数か。素数でなければ、その理由
pub(crate) fn prime(p: &Rat) -> Result<Int, String> {
    let n = crate::exact::num::as_int(p).filter(|n| is_prime_certain(n) == Some(true));
    n.ok_or_else(|| {
        let t = p.to_string().replace('-', "−");
        format!("|x|_p・v_p(x) の p は素数だけです（{t} は素数ではありません）。ベクトルのノルムなら ‖x‖_{t}、ふつうの絶対値なら添字を付けずに書いてください")
    })
}

/// $x$ を $p^k$ で割った余り（$\lvert x\rvert_p\le1$ のときだけ）
pub(crate) fn residue(x: &Rat, p: &Int, k: u32) -> Option<Int> {
    let m = p.pow(k as usize);
    let inverse = if m == Int::ONE { Int::ZERO } else { mod_inverse(&Int::from(x.denominator().clone()), &m)? };
    Some(modulo(&(x.numerator() * inverse), &m))
}

/// $\lvert e\rvert_p\le c$（`strict` なら $<$）と同じになる、割れる回数の下の端。None は $e=0$ だけ（$c=0$）、`Err` は、いつも偽
pub(crate) fn least_power(c: &Rat, p: &Int, strict: bool) -> Result<Option<i64>, ()> {
    if *c < Rat::ZERO || strict && c.is_zero() {
        return Err(());
    }
    if c.is_zero() {
        return Ok(None);
    }
    let base = Rat::from(p.clone());
    let fits = |k: i64| {
        let v = power(&base, -k);
        if strict { v < *c } else { v <= *c }
    };
    let mut k = 0;
    while !fits(k) {
        k += 1;
    }
    while fits(k - 1) {
        k -= 1;
    }
    Ok(Some(k))
}

/// $\sum_{n\ge a}cr^n$ の $p$ 進の和（$\lvert r\rvert_p<1$ のときだけ）
pub(crate) fn geometric(c: &Rat, r: &Rat, a: i64, p: &Int) -> Option<Rat> {
    (norm(r, p) < Rat::ONE).then(|| if r.is_zero() { if a <= 0 { c.clone() } else { Rat::ZERO } } else { c * power(r, a) / (Rat::ONE - r) })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn q(a: i64, b: u64) -> Rat {
        Rat::from_parts(Int::from(a), crate::exact::num::Nat::from(b))
    }

    #[test]
    fn values() {
        let two = Int::from(2);
        for (x, v) in [(q(12, 1), 2), (q(-12, 1), 2), (q(3, 8), -3), (q(5, 7), 0), (q(1024, 3), 10)] {
            assert_eq!(valuation(&x, &two), Some(v));
        }
        assert_eq!(valuation(&Rat::ZERO, &two), None);
        assert_eq!(norm(&q(12, 1), &two), q(1, 4));
        assert_eq!(norm(&q(2, 9), &Int::from(3)), q(9, 1));
        assert_eq!(norm(&Rat::ZERO, &two), Rat::ZERO);
        assert!(prime(&q(7, 1)).is_ok() && prime(&q(4, 1)).is_err() && prime(&q(1, 1)).is_err() && prime(&q(7, 2)).is_err());
    }

    /// 1/3 = 11 (mod 32)（3·11 = 33）、−1 = 31 (mod 32)
    #[test]
    fn residues() {
        let two = Int::from(2);
        assert_eq!(residue(&q(1, 3), &two, 5), Some(Int::from(11)));
        assert_eq!(residue(&q(-1, 1), &two, 5), Some(Int::from(31)));
        assert_eq!(residue(&q(1, 2), &two, 3), None);
    }

    #[test]
    fn thresholds() {
        let three = Int::from(3);
        assert_eq!(least_power(&q(1, 9), &three, false), Ok(Some(2)));
        assert_eq!(least_power(&q(1, 9), &three, true), Ok(Some(3)));
        assert_eq!(least_power(&q(1, 10), &three, false), Ok(Some(3)));
        assert_eq!(least_power(&q(5, 1), &three, false), Ok(Some(-1)));
        assert_eq!(least_power(&Rat::ZERO, &three, false), Ok(None));
        assert_eq!(least_power(&Rat::ZERO, &three, true), Err(()));
    }

    #[test]
    fn sums() {
        assert_eq!(geometric(&Rat::ONE, &q(2, 1), 0, &Int::from(2)), Some(q(-1, 1)));
        assert_eq!(geometric(&Rat::ONE, &q(2, 1), 0, &Int::from(3)), None);
        assert_eq!(geometric(&q(3, 1), &q(10, 1), 1, &Int::from(5)), Some(q(-10, 3)));
    }
}
