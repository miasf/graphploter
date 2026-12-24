//! 番号 $n$（整数）の係数 $\sum_\rho\rho^nR_\rho(n)$（$\rho$ は 0 でない有理数、$R_\rho$ は有理数の係数の分数式）。
//!
//! この形の式は、**全部の番号について** 0 か・0 になる番号はどれか・大きさがどう増えるかを、番号を試さずに決められる。
//! 数列の作用素の係数 $\frac1n$・$(-1)^nn$ と、多項式の作用素を $x^k$ に掛けた最高次の係数 $k(k-1)$・$2^k-1$ の両方が使う

use std::collections::BTreeMap;

use crate::exact::commands;
use crate::exact::infinite_sum::split_geometric;
use crate::exact::num::{self, as_int, Int, Rat};
use crate::exact::poly::{self, gcd, rational_roots, Poly};
use crate::exact::term::{add, mul, pow, Term};
use crate::exact::Budget;

/// 多項式の次数の限り
const DEGREE: i64 = 60;
/// 大きさの違う公比が混ざるとき、1 つずつ見る番号の限り
const FAR: i64 = 4000;

pub(super) fn whole(k: i64) -> Rat {
    Rat::from(Int::from(k))
}

pub(super) fn small(r: &Rat) -> Option<i64> {
    i64::try_from(as_int(r)?).ok()
}

fn size(r: &Rat) -> f64 {
    r.to_f64().value().abs()
}

/// 有理数の整数乗
pub(super) fn power(r: &Rat, k: i64) -> Option<Rat> {
    if k.unsigned_abs() > 100_000 {
        return None;
    }
    if k < 0 && r.is_zero() {
        return None;
    }
    match pow(Term::Num(r.clone()), Term::int(k)) {
        Term::Num(v) => Some(v),
        _ => None,
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub(super) struct Coef(BTreeMap<Rat, (Poly, Poly)>);

/// 0 になる番号
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Zeros {
    /// 有限個（小さい順）
    Few(Vec<i64>),
    /// 終わりなくある（$1+(-1)^n$ のように、偶数か奇数の全部など）
    Endless,
    Unknown,
}

/// $n\to\infty$ での大きさ
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Growth {
    /// いくらでも大きくなる
    Unbounded,
    /// 0 に近づく
    Vanishes,
    /// 有界で、0 には近づかない（1 つの値に近づくなら、その値）
    Bounded(Option<Rat>),
}

impl Coef {
    pub fn read(t: &Term, n: &str) -> Option<Coef> {
        let items = match commands::expand(t) {
            Term::Add(v) => v,
            t => vec![t],
        };
        let mut out = Coef::default();
        for item in items {
            let (c, r, rest) = split_geometric(&item, n);
            let (Some(c), Some(r)) = (c.as_rat(), r.as_rat()) else { return None };
            if r.is_zero() {
                return None;
            }
            let (p, q) = poly::to_rational(&rest, n)?;
            out = out.add(&Coef::quotient(r.clone(), p.scale(c), q))?;
        }
        Some(out)
    }

    /// $\rho^kP(k)$ 1 つ
    pub fn single(rho: Rat, p: Poly) -> Coef {
        let mut out = Coef(BTreeMap::from([(rho, (p, Poly::constant(Rat::ONE)))]));
        out.0.retain(|_, v| !v.0.is_zero());
        out
    }

    /// $\rho^k\frac{P(k)}{Q(k)}$ 1 つ
    pub fn quotient(rho: Rat, p: Poly, q: Poly) -> Coef {
        let g = gcd(&p, &q);
        if p.is_zero() { Coef::default() } else { Coef(BTreeMap::from([(rho, (p.divrem(&g).0, q.divrem(&g).0))])) }
    }

    pub fn constant(c: Rat) -> Coef {
        Coef::single(Rat::ONE, Poly::constant(c))
    }

    pub fn is_zero(&self) -> bool {
        self.0.is_empty()
    }

    pub fn add(&self, o: &Coef) -> Option<Coef> {
        let mut out = self.0.clone();
        for (r, (p, q)) in &o.0 {
            let (a, b) = out.remove(r).unwrap_or_else(|| (Poly::zero(), Poly::constant(Rat::ONE)));
            let (n, d) = (a.mul(q).add(&p.mul(&b)), b.mul(q));
            if n.is_zero() {
                continue;
            }
            let g = gcd(&n, &d);
            let (n, d) = (n.divrem(&g).0, d.divrem(&g).0);
            if n.deg() > DEGREE || d.deg() > DEGREE {
                return None;
            }
            out.insert(r.clone(), (n, d));
        }
        Some(Coef(out))
    }

    /// 番号 k での値（分母が 0 なら None）
    pub fn at(&self, k: i64) -> Option<Rat> {
        let x = whole(k);
        let mut s = Rat::ZERO;
        for (r, (p, q)) in &self.0 {
            let d = q.eval(&x);
            if d.is_zero() {
                return None;
            }
            s += power(r, k)? * p.eval(&x) / d;
        }
        Some(s)
    }

    /// 偶数の番号（`odd` なら奇数の番号）での、公比の大きさごとの分数式
    fn class(&self, odd: bool) -> Option<Vec<(Rat, (Poly, Poly))>> {
        let mut out = Coef::default();
        for (r, (p, q)) in &self.0 {
            let negative = num::sign(r) < 0;
            let p = if negative && odd { p.scale(&-Rat::ONE) } else { p.clone() };
            let r = if negative { -r.clone() } else { r.clone() };
            out = out.add(&Coef(BTreeMap::from([(r, (p, q.clone()))])))?;
        }
        Some(out.0.into_iter().collect())
    }

    /// `from` 以上の番号のうち、0 になるもの
    pub fn zeros(&self, from: i64) -> Zeros {
        let mut found = Vec::new();
        for odd in [false, true] {
            let Some(class) = self.class(odd) else { return Zeros::Unknown };
            let mine = |k: i64| k >= from && (k.rem_euclid(2) == 1) == odd;
            match class.as_slice() {
                [] => return Zeros::Endless,
                [(_, (p, _))] => {
                    let Ok(roots) = rational_roots(p, &Budget::new(400_000)) else { return Zeros::Unknown };
                    found.extend(roots.iter().filter_map(small).filter(|k| mine(*k)));
                }
                many => {
                    let Some(end) = settled(many, from) else { return Zeros::Unknown };
                    for k in (from..end).filter(|k| mine(*k)) {
                        match self.at(k) {
                            Some(v) if v.is_zero() => found.push(k),
                            Some(_) => {}
                            None => return Zeros::Unknown,
                        }
                    }
                }
            }
        }
        found.sort_unstable();
        found.dedup();
        Zeros::Few(found)
    }

    /// 分母が 0 になる、`from` 以上の番号
    pub fn poles(&self, from: i64) -> Option<Vec<i64>> {
        let mut out = Vec::new();
        for (_, q) in self.0.values() {
            out.extend(rational_roots(q, &Budget::new(400_000)).ok()?.iter().filter_map(small).filter(|k| *k >= from));
        }
        out.sort_unstable();
        out.dedup();
        Some(out)
    }

    /// $\sum_n|c(n)|^p$ が収束するか（偶数の番号と奇数の番号に分けて、それぞれ一番大きい公比と次数の差から）
    pub fn summable(&self, p: &Rat) -> Option<bool> {
        for odd in [false, true] {
            let class = self.class(odd)?;
            let Some((r, (a, b))) = class.last() else { continue };
            let converges = match r.cmp(&Rat::ONE) {
                std::cmp::Ordering::Greater => false,
                std::cmp::Ordering::Less => true,
                _ => p * whole(b.deg() - a.deg()) > Rat::ONE,
            };
            if !converges {
                return Some(false);
            }
        }
        Some(true)
    }

    /// `from` 以上の全部の番号で変わらない符号（±1。公比が正の 1 つのときだけ。0 になる・符号が変わるなら None）
    pub fn steady_sign(&self, from: i64) -> Option<i32> {
        let mut it = self.0.iter();
        let (Some((r, (p, q))), None) = (it.next(), it.next()) else { return None };
        if num::sign(r) < 0 {
            return None;
        }
        // 根は、全部この番号より前にある
        let bound = |p: &Poly| 2.0 + p.0.iter().map(|c| size(c) / size(&p.lc())).fold(0.0, f64::max);
        let end = bound(p).max(bound(q)).ceil();
        if end > FAR as f64 {
            return None;
        }
        let sign = num::sign(&self.at(from)?);
        (sign != 0 && (from..=(end as i64).max(from)).all(|k| self.at(k).is_some_and(|v| num::sign(&v) == sign))).then_some(sign)
    }

    pub fn growth(&self) -> Option<Growth> {
        let mut out: Vec<Growth> = Vec::new();
        for odd in [false, true] {
            let class = self.class(odd)?;
            // 公比の大きいものが勝つ（BTreeMap の順で最後）
            let Some((r, (p, q))) = class.last() else {
                out.push(Growth::Vanishes);
                continue;
            };
            let d = p.deg() - q.deg();
            out.push(match r.cmp(&Rat::ONE) {
                std::cmp::Ordering::Greater => Growth::Unbounded,
                std::cmp::Ordering::Less => Growth::Vanishes,
                _ if d > 0 => Growth::Unbounded,
                _ if d < 0 => Growth::Vanishes,
                _ => Growth::Bounded(Some(p.lc() / q.lc())),
            });
        }
        let [a, b] = [out[0].clone(), out[1].clone()];
        Some(match (a, b) {
            (Growth::Unbounded, _) | (_, Growth::Unbounded) => Growth::Unbounded,
            (Growth::Vanishes, Growth::Vanishes) => Growth::Vanishes,
            (Growth::Bounded(x), Growth::Bounded(y)) if x == y => Growth::Bounded(x),
            _ => Growth::Bounded(None),
        })
    }

    pub fn term(&self, n: &str) -> Term {
        add(self.0.iter().map(|(r, (p, q))| {
            let k = if *r == Rat::ONE { Term::one() } else { pow(Term::Num(r.clone()), Term::Sym(n.into())) };
            mul(vec![k, poly::from_poly(p, n), pow(poly::from_poly(q, n), Term::int(-1))])
        }).collect())
    }
}

/// 公比の大きい部分が、ほかの全部の和より大きいままになる番号。公比は正で、小さい順
fn settled(many: &[(Rat, (Poly, Poly))], from: i64) -> Option<i64> {
    let ((top, (p, q)), rest) = many.split_last()?;
    // |P(k)/Q(k)| を、k ≥ K で c·k^d の形に挟む: 最高次の項が、残りの和の 2 倍以上になる所から先
    let bound = |p: &Poly| -> f64 {
        let lead = size(&p.lc());
        1.0 + 2.0 * p.0.iter().rev().skip(1).map(|c| size(c) / lead).sum::<f64>()
    };
    let slack = |p: &Poly| (size(&p.lc()) * 0.5, size(&p.lc()) * 1.5);
    let mut k0 = bound(p).max(bound(q)).max(1.0);
    let low = (slack(p).0 / slack(q).1).ln();
    let mut need: Vec<(f64, f64, f64)> = Vec::new();
    for (r, (a, b)) in rest {
        k0 = k0.max(bound(a)).max(bound(b));
        let high = (slack(a).1 / slack(b).0).ln() + (rest.len() as f64).ln();
        let ratio = (size(top) / size(r)).ln();
        // ratio·k + d·ln k > high − low。左は k > −d/ratio で増える
        let d = ((p.deg() - q.deg()) - (a.deg() - b.deg())) as f64;
        k0 = k0.max(1.0 - d / ratio);
        need.push((ratio, d, high - low));
    }
    let mut k = k0.ceil().max(from as f64);
    while need.iter().any(|(r, d, h)| r * k + d * k.ln() <= h + 1e-6) {
        k = (k * 1.2).ceil() + 1.0;
        if k > FAR as f64 {
            return None;
        }
    }
    (k <= FAR as f64).then_some(k as i64)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(text: &str) -> Coef {
        let e = crate::parser::parse(text).unwrap();
        let defs = Default::default();
        let params = Default::default();
        let t = crate::exact::convert::Converter::new(&defs, &params).with_letters(&["n".into()], &["n".into()], &e);
        Coef::read(&t.unwrap_or_else(|_| panic!("{text}")), "n").unwrap_or_else(|| panic!("{text}"))
    }

    #[test]
    fn zeros_are_found_for_every_index() {
        for (text, from, want) in [
            ("1/n", 1, Zeros::Few(vec![])),
            ("n", 1, Zeros::Few(vec![])),
            ("n", 0, Zeros::Few(vec![0])),
            ("n-3", 1, Zeros::Few(vec![3])),
            ("(n-3)(n-7)/(n+1)", 4, Zeros::Few(vec![7])),
            ("2n-3", 1, Zeros::Few(vec![])),
            ("1+(-1)^n", 1, Zeros::Endless),
            ("2+(-1)^n", 1, Zeros::Few(vec![])),
            ("n-4+(-1)^n", 1, Zeros::Few(vec![3, 5])),
            ("2^n-1", 0, Zeros::Few(vec![0])),
            ("2^n-1", 1, Zeros::Few(vec![])),
            ("2^n-n^2", 1, Zeros::Few(vec![2, 4])),
            ("2^n-n-4", 1, Zeros::Few(vec![3])),
            ("3^n-2^n-1", 0, Zeros::Few(vec![1])),
        ] {
            assert_eq!(c(text).zeros(from), want, "{text}");
        }
        assert!(c("(n+1)^2-n^2-2n-1").is_zero());
        assert!(!c("(n+1)^2-n^2-2n").is_zero());
    }

    #[test]
    fn growth_is_decided_by_the_largest_ratio() {
        for (text, want) in [
            ("n", Growth::Unbounded),
            ("1/n", Growth::Vanishes),
            ("(2n+1)/(n+3)", Growth::Bounded(Some(whole(2)))),
            ("(-1)^n", Growth::Bounded(None)),
            ("2^n/n^5", Growth::Unbounded),
            ("n^5/2^n", Growth::Vanishes),
            ("(1+(-1)^n) n", Growth::Unbounded),
            ("3+n/2^n", Growth::Bounded(Some(whole(3)))),
        ] {
            assert_eq!(c(text).growth(), Some(want), "{text}");
        }
    }
}
