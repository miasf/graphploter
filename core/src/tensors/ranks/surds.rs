//! 成分の数: 有理数と根号（$\frac1{\sqrt2}$ など）・虚数単位の体 [`Rad`] を、`fieldnum::tensor_ranks` の手順に通す。
//!
//! 0 の判定も符号もちょうど。逆数が表せないほど大きな体になるか、掛け算の量が [`WORK`] を超えたら [`Surds::stopped`] が真になり、
//! 手順は答えを返さない（時計でなく仕事の量で止めるので、同じ入力ならいつでも同じ答え）

use std::cell::Cell;

use fieldnum::canonical::{Field, Ring};
use fieldnum::tensor_ranks::Number;

use crate::exact::num::{Int, Nat, Rat};
use crate::exact::radical_field::Rad;

/// 掛け算の量の上限（有理数の掛け算で数秒）
const WORK: u64 = 20_000_000;

#[derive(Default)]
pub(crate) struct Surds {
    failed: Cell<bool>,
    spent: Cell<u64>,
}

impl Ring for Surds {
    type E = Rad;
    fn zero(&self) -> Rad {
        Rad::default()
    }
    fn one(&self) -> Rad {
        Rad::rational(Rat::ONE)
    }
    fn add(&self, a: &Rad, b: &Rad) -> Rad {
        a.add(b)
    }
    fn neg(&self, a: &Rad) -> Rad {
        a.scale(&-Rat::ONE)
    }
    fn mul(&self, a: &Rad, b: &Rad) -> Rad {
        self.spent.set(self.spent.get() + 1 + (a.parts().count() * b.parts().count()) as u64);
        a.mul(b)
    }
    fn is_zero(&self, a: &Rad) -> bool {
        a.is_zero()
    }
    fn stopped(&self) -> bool {
        self.failed.get() || self.spent.get() > WORK
    }
}

impl Field for Surds {
    fn inv(&self, a: &Rad) -> Rad {
        a.inverse().unwrap_or_else(|| {
            self.failed.set(true);
            Rad::rational(Rat::ONE)
        })
    }
}

/// 根号 1 つ $\prod p^{n/d}$ の $2^k$ 倍の整数部分（誤差は 1 未満）
fn scaled(e: &[(Int, u32, u32)], k: usize) -> Int {
    let gcd = |mut a: u32, mut b: u32| {
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a
    };
    let whole = e.iter().fold(1, |l, x| l / gcd(l, x.2) * x.2) as usize;
    let inside = e.iter().fold(Nat::ONE, |a, (p, n, d)| a * p.clone().into_parts().1.pow(*n as usize * whole / *d as usize));
    Int::from((inside << (k * whole)).nth_root(whole))
}

/// 実数の符号（虚部があれば None）。0 は書き方だけで決まるので、桁を増やせば必ず決まる
pub(crate) fn sign(a: &Rad) -> Option<i32> {
    if !a.real() {
        return None;
    }
    if a.is_zero() {
        return Some(0);
    }
    if let Some(q) = a.as_rational() {
        return Some(crate::exact::num::sign(&q));
    }
    let mut k = 64;
    loop {
        // 誤差は、係数の大きさの和より小さい
        let (sum, wrong) = a.parts().fold((Rat::ZERO, Rat::ZERO), |(s, w), (_, e, q)| (s + q * Rat::from(scaled(e, k)), w + if *q < Rat::ZERO { -q.clone() } else { q.clone() }));
        if sum > wrong {
            return Some(1);
        }
        if sum < -wrong {
            return Some(-1);
        }
        k *= 2;
    }
}

pub(crate) fn approx(a: &Rad) -> (f64, f64) {
    a.parts().fold((0.0, 0.0), |(x, y), (i, e, q)| {
        let v = q.to_f64().value() * e.iter().map(|(p, n, d)| p.to_f64().value().powf(f64::from(*n) / f64::from(*d))).product::<f64>();
        if i { (x, y + v) } else { (x + v, y) }
    })
}

impl Number for Surds {
    fn sign(&self, a: &Rad) -> Option<i32> {
        sign(a)
    }
    fn root(&self, a: &Rad) -> Option<Rad> {
        a.sqrt()
    }
    fn approx(&self, a: &Rad) -> (f64, f64) {
        approx(a)
    }
    fn int(&self, n: i64) -> Rad {
        Rad::rational(Rat::from(n))
    }
}
