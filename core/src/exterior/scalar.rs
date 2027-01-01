//! 外積代数の係数（文書 40 の D1）: 有理数か $\mathbb F_p$ の上の、文字の多項式。計算の規則は [`fieldnum::exterior::letters`]。
//!
//! 文字 1 つは、スライダー・名前だけの定数・∀ で動く成分・式のままの塊（$\sqrt2$・$\sin t$。[`Letter::Text`]）のどれか。塊どうしの関係
//! （$\sqrt2^2=2$ など）はここでは知らないので、0 かどうかは、塊があれば厳密値の道（`exact/vanish.rs`）に渡して決める

use fieldnum::trees::CollectTree as _;
use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;

use fieldnum::canonical::{Field, Ring};
use fieldnum::exterior::letters::{Letters, Sum};

use crate::eval::Params;
use crate::exact::num::{self, Int, Nat, Rat};

/// 係数
pub(super) type C = Sum<Rat>;

/// 仕事の量（係数の掛け算の数）の上限。時計ではなく数で止めるので、機械の速さで答えは変わらない
const WORK: u64 = 1_500_000;

/// 係数の数の体: 有理数か $\mathbb F_p$
#[derive(Debug)]
pub(super) struct Base {
    pub p: Option<u64>,
    work: Cell<u64>,
}

impl Base {
    /// 数を、この体の元に（$\mathbb F_p$ で分母が 0 になるなら None）
    pub fn of(&self, q: &Rat) -> Option<Rat> {
        let Some(p) = self.p else { return Some(q.clone()) };
        let p = Int::from(p);
        let below = num::mod_inverse(&Int::from(q.denominator().clone()), &p)?;
        Some(Rat::from(num::modulo(&(q.numerator() * below), &p)))
    }
}

impl Ring for Base {
    type E = Rat;
    fn zero(&self) -> Rat {
        Rat::ZERO
    }
    fn one(&self) -> Rat {
        Rat::ONE
    }
    fn add(&self, a: &Rat, b: &Rat) -> Rat {
        self.of(&(a.clone() + b)).unwrap_or(Rat::ZERO)
    }
    fn neg(&self, a: &Rat) -> Rat {
        self.of(&-a.clone()).unwrap_or(Rat::ZERO)
    }
    fn mul(&self, a: &Rat, b: &Rat) -> Rat {
        self.work.set(self.work.get() + 1);
        self.of(&(a.clone() * b)).unwrap_or(Rat::ZERO)
    }
    fn is_zero(&self, a: &Rat) -> bool {
        a.is_zero()
    }
    fn stopped(&self) -> bool {
        self.work.get() > WORK
    }
}

impl Field for Base {
    fn inv(&self, a: &Rat) -> Rat {
        self.of(&(Rat::ONE / a)).unwrap_or(Rat::ZERO)
    }
}

/// 係数の中の文字
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Letter {
    /// スライダーか、決めていない名前
    Named(String),
    /// 式のままの塊（計算エンジンの文）
    Text(String),
    /// ∀ で動く文字の成分（字は見せるため）
    Moving(String),
    /// 二項係数 $\binom NK$（番号が文字のもの）
    Choose(Box<(C, C)>),
    /// $2^N$（指数が文字のもの）
    Two(Box<C>),
    /// $1/x$（$x$ と掛けて 1 になる文字。$x\ne0$ のとき。[`Scalars::cleared`]）
    Inverse(Box<C>),
}

/// 1 行を読む間の、係数の環と文字の表
#[derive(Debug)]
pub(super) struct Scalars {
    pub ring: Letters<Base>,
    letters: RefCell<Vec<Letter>>,
}

impl Scalars {
    pub fn new(p: Option<u64>) -> Scalars {
        // 𝔽_p の文字は、p 個の元を動く
        let frobenius = p.and_then(|p| u32::try_from(p).ok());
        Scalars { ring: Letters { base: Base { p, work: Cell::new(0) }, frobenius }, letters: RefCell::default() }
    }

    pub fn int(&self, n: i64) -> C {
        self.number(&Rat::from(Int::from(n))).unwrap_or_default()
    }

    pub fn number(&self, q: &Rat) -> Option<C> {
        Some(self.ring.number(self.ring.base.of(q)?))
    }

    pub fn letter(&self, l: Letter) -> C {
        let mut all = self.letters.borrow_mut();
        let k = all.iter().position(|x| *x == l).unwrap_or_else(|| {
            all.push(l);
            all.len() - 1
        });
        self.ring.letter(k as u32)
    }

    /// 使った文字の全部
    pub fn all(&self) -> Vec<Letter> {
        self.letters.borrow().clone()
    }

    pub fn name(&self, v: u32) -> Letter {
        self.letters.borrow()[v as usize].clone()
    }

    /// ∀ で動く文字か
    pub fn moves(&self, v: u32) -> bool {
        match self.name(v) {
            Letter::Moving(_) => true,
            Letter::Inverse(x) => x.letters().into_iter().any(|v| self.moves(v)),
            _ => false,
        }
    }

    /// 式に出てくる文字の名前（式のままの塊・動く文字は除く）
    pub fn named(&self, items: &[&C]) -> Vec<String> {
        let all: BTreeSet<u32> = items.iter().flat_map(|c| c.letters()).collect();
        all.into_iter().flat_map(|v| match self.name(v) {
            Letter::Named(n) => vec![n],
            Letter::Choose(x) => self.named(&[&x.0, &x.1]),
            Letter::Two(x) | Letter::Inverse(x) => self.named(&[&x]),
            _ => Vec::new(),
        }).collect::<BTreeSet<_>>().into_iter().collect()
    }

    /// 式のままの塊（$\sin t$）があるか
    pub fn opaque(&self, c: &C) -> bool {
        c.letters().into_iter().any(|v| matches!(self.name(v), Letter::Text(_) | Letter::Inverse(_)))
    }

    pub fn opaque_any(&self, items: &[&C]) -> bool {
        items.iter().any(|c| self.opaque(c))
    }

    /// 数なら、その数
    pub fn rational(&self, c: &C) -> Option<Rat> {
        c.number().map(|n| n.cloned().unwrap_or(Rat::ZERO))
    }

    /// スライダーの今の値を入れた式（実数でない値・読めない値のスライダーは None）
    pub fn at_sliders(&self, c: &C, params: &Params) -> Option<C> {
        let mut out = c.clone();
        for v in c.letters() {
            if let Letter::Inverse(x) = self.name(v) {
                let x = self.at_sliders(&x, params)?;
                let by = match self.rational(&x) {
                    Some(q) if q.is_zero() => return None,
                    Some(q) => self.number(&(Rat::ONE / q))?,
                    None => self.letter(Letter::Inverse(Box::new(x))),
                };
                out = self.ring.replace(&out, v, &by);
                continue;
            }
            let Letter::Named(n) = self.name(v) else { continue };
            let Some(x) = params.get(&n) else { continue };
            let q = num::rat_of_literal(x.re).filter(|_| x.im == 0.0)?;
            out = self.ring.replace(&out, v, &self.number(&q)?);
        }
        Some(out)
    }

    /// 整数の値（番号・次数・次元）。スライダーは今の値で読む
    pub fn whole(&self, c: &C, params: &Params) -> Option<i64> {
        let q = self.rational(&self.at_sliders(c, params)?)?;
        num::as_int(&q).and_then(|n| i64::try_from(n).ok())
    }

    /// $1/x$ の文字を、式の全体に $x$ のべきを掛けて消した式（$x\ne0$ のとき、0 かどうかは変わらない）
    pub fn cleared(&self, c: &C) -> C {
        let mut out = c.clone();
        // 1/x の x の中の文字は、いつも番号が小さい
        while let Some((v, x)) = out.letters().into_iter().rev().find_map(|v| if let Letter::Inverse(x) = self.name(v) { Some((v, *x)) } else { None }) {
            let parts = out.split(|w| w == v);
            let power = |m: &Vec<(u32, u32)>| m.first().map_or(0, |y| y.1);
            let top = parts.keys().map(power).max().unwrap_or(0);
            out = parts.iter().fold(self.ring.zero(), |sum, (m, rest)| {
                let whole = (power(m)..top).fold(rest.clone(), |p, _| self.ring.mul(&p, &x));
                self.ring.add(&sum, &whole)
            });
            // x が 1 文字なら、掛けて増えた分を割り戻す
            if let ([(m, _)], true) = (x.terms.iter().collect::<Vec<_>>().as_slice(), !out.terms.is_empty()) {
                for (l, _) in m.iter() {
                    let low = out.terms.keys().map(|m| m.iter().find(|y| y.0 == *l).map_or(0, |y| y.1)).min().unwrap_or(0);
                    out = C { terms: out.terms.into_iter().map(|(m, q)| (m.into_iter().map(|(w, k)| if w == *l { (w, k - low) } else { (w, k) }).filter(|y| y.1 > 0).collect(), q)).collect_tree() };
                }
            }
        }
        out
    }

    pub fn stopped(&self) -> bool {
        self.ring.stopped()
    }
}

/// 番号の値（$\mathbb F_p$ の上でも、割った余りにしない）
pub(super) fn plain(k: i64) -> C {
    let mut out = C::default();
    if k != 0 {
        out.terms.insert(Vec::new(), Rat::from(Int::from(k)));
    }
    out
}

/// $\binom nk$（桁があふれない）
pub(super) fn binomial(n: u64, k: u64) -> Int {
    if k > n {
        return Int::ZERO;
    }
    (0..k.min(n - k)).fold(Int::ONE, |c, i| c * Int::from(n - i) / Int::from(i + 1))
}

/// $b^n$
pub(super) fn power(b: u64, n: usize) -> Int {
    Int::from(Nat::from(b).pow(n))
}
