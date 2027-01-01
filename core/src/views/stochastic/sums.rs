//! 確率積分の計算の芯（文書 41 の CG5）: 「単項式 × 指数関数」の有限和 [`Sum`]。係数は有理数（複素。$\cos$・$\sin$ は $e^{\pm i\cdot}$ の和）、
//! 指数の中は多項式。足し算・掛け算・微分・原始関数・正規分布の平均が、この形の中で閉じるので、丸めの無い計算で両辺を比べられる。
//!
//! 1 通りの形なので、文字がどれも独立なら「項が残らない」ことが恒等的に 0 と同じ。独立と限らない文字は [`OPAQUE`] の印を付け、
//! 残った項の値が本当に 0 でないかを数で確かめてから「違う」と言う（[`Sum::at`]）

use fieldnum::trees::CollectTree as _;
use std::collections::BTreeMap;

use num_complex::Complex64;

use crate::eval::Params;
use crate::exact::num::{rat_of_literal, Int, Nat, Rat};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};

/// 素数の文字 `#2`（分数の累乗だけを持つ。$\sqrt2=2^{1/2}$）
const PRIME: char = '#';
/// ほかの文字と独立と限らない定数の文字 `?番号`（$\ln 2$ など。中身は [`Sum::at`] に渡す表）
pub(super) const OPAQUE: char = '?';
/// 円周率の文字
const PI: &str = "?pi";

/// 計算できない理由
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Fail {
    /// 積分が発散する
    Endless,
    /// この形では書けない
    Shape,
}

pub(super) type Got<T> = Result<T, Fail>;

/// 有理数の複素数
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Cq {
    pub re: Rat,
    pub im: Rat,
}

impl Cq {
    fn real(re: Rat) -> Cq {
        Cq { re, im: Rat::ZERO }
    }

    fn is_zero(&self) -> bool {
        self.re == Rat::ZERO && self.im == Rat::ZERO
    }

    fn plus(&self, o: &Cq) -> Cq {
        Cq { re: self.re.clone() + o.re.clone(), im: self.im.clone() + o.im.clone() }
    }

    fn times(&self, o: &Cq) -> Cq {
        let p = |a: &Rat, b: &Rat| a.clone() * b.clone();
        Cq { re: p(&self.re, &o.re) - p(&self.im, &o.im), im: p(&self.re, &o.im) + p(&self.im, &o.re) }
    }

    fn inverse(&self) -> Cq {
        let n = self.re.clone() * self.re.clone() + self.im.clone() * self.im.clone();
        Cq { re: self.re.clone() / n.clone(), im: -self.im.clone() / n }
    }

    fn value(&self) -> Complex64 {
        Complex64::new(self.re.to_f64().value(), self.im.to_f64().value())
    }
}

/// 文字と指数（0 でないものだけ）
type Mono = BTreeMap<String, Rat>;
/// 指数関数の中の多項式
type Arg = BTreeMap<Mono, Cq>;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Default)]
struct Key {
    mono: Mono,
    arg: Arg,
}

/// 項の和（係数が 0 の項は持たない）
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Default)]
pub(super) struct Sum(BTreeMap<Key, Cq>);

pub(super) fn rat(n: i64, d: u64) -> Rat {
    Rat::from_parts(Int::from(n), Nat::from(d))
}

fn whole(q: &Rat) -> Option<i64> {
    crate::exact::num::as_int(q).and_then(|v| i64::try_from(v).ok())
}

/// 切り捨て
fn floor(q: &Rat) -> Option<i64> {
    i64::try_from(q.floor()).ok()
}

fn joined(a: &Mono, b: &Mono) -> Mono {
    let mut out = a.clone();
    for (n, k) in b {
        let e = out.remove(n).unwrap_or(Rat::ZERO) + k.clone();
        if e != Rat::ZERO {
            out.insert(n.clone(), e);
        }
    }
    out
}

fn arg_add(a: &Arg, b: &Arg) -> Arg {
    let mut out = a.clone();
    for (m, c) in b {
        let v = out.remove(m).map_or(c.clone(), |o| o.plus(c));
        if !v.is_zero() {
            out.insert(m.clone(), v);
        }
    }
    out
}

impl Sum {
    pub fn zero() -> Sum {
        Sum::default()
    }

    pub fn number(q: Rat) -> Sum {
        Sum::term(Key::default(), Cq::real(q))
    }

    pub fn int(n: i64) -> Sum {
        Sum::number(rat(n, 1))
    }

    pub fn letter(name: &str) -> Sum {
        Sum::term(Key { mono: Mono::from([(name.to_string(), rat(1, 1))]), arg: Arg::new() }, Cq::real(rat(1, 1)))
    }

    fn term(key: Key, c: Cq) -> Sum {
        let mut out = Sum::zero();
        out.put(key, c);
        out
    }

    /// 項を足す。素数の文字の指数は 0 以上 1 未満にそろえる
    fn put(&mut self, mut key: Key, mut c: Cq) {
        let primes: Vec<(String, Rat)> = key.mono.iter().filter(|(n, _)| n.starts_with(PRIME)).map(|(n, k)| (n.clone(), k.clone())).collect();
        for (n, k) in primes {
            let (Some(f), Ok(p)) = (floor(&k), n[PRIME.len_utf8()..].parse::<i64>()) else { continue };
            if f != 0 {
                let step = if f > 0 { rat(p, 1) } else { rat(1, p as u64) };
                (0..f.unsigned_abs()).for_each(|_| c = c.times(&Cq::real(step.clone())));
                let left = k - rat(f, 1);
                if left == Rat::ZERO { key.mono.remove(&n) } else { key.mono.insert(n, left) };
            }
        }
        let v = self.0.remove(&key).map_or(c.clone(), |o| o.plus(&c));
        if !v.is_zero() {
            self.0.insert(key, v);
        }
    }

    pub fn is_zero(&self) -> bool {
        self.0.is_empty()
    }

    pub fn plus(&self, o: &Sum) -> Sum {
        let mut out = self.clone();
        o.0.iter().for_each(|(k, c)| out.put(k.clone(), c.clone()));
        out
    }

    pub fn scaled(&self, q: Rat) -> Sum {
        self.times(&Sum::number(q))
    }

    pub fn minus(&self, o: &Sum) -> Sum {
        self.plus(&o.scaled(rat(-1, 1)))
    }

    pub fn times(&self, o: &Sum) -> Sum {
        let mut out = Sum::zero();
        for (a, x) in &self.0 {
            for (b, y) in &o.0 {
                out.put(Key { mono: joined(&a.mono, &b.mono), arg: arg_add(&a.arg, &b.arg) }, x.times(y));
            }
        }
        out
    }

    pub fn power(&self, n: u32) -> Sum {
        (0..n).fold(Sum::int(1), |p, _| p.times(self))
    }

    /// 項の数
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// 1 つずつの項（係数つき）
    pub fn terms(&self) -> Vec<Sum> {
        self.0.iter().map(|(k, c)| Sum::term(k.clone(), c.clone())).collect()
    }

    pub fn uses(&self, name: &str) -> bool {
        self.0.keys().any(|k| k.mono.contains_key(name) || k.arg.keys().any(|m| m.contains_key(name)))
    }

    /// 使っている文字
    pub fn letters(&self) -> Vec<String> {
        let mut out: Vec<String> = self.0.keys().flat_map(|k| k.mono.keys().chain(k.arg.keys().flat_map(|m| m.keys()))).cloned().collect();
        out.sort();
        out.dedup();
        out
    }

    /// 指数関数の中に出てくる文字か
    pub fn in_exponent(&self, name: &str) -> bool {
        self.0.keys().any(|k| k.arg.keys().any(|m| m.contains_key(name)))
    }

    /// 文字 `name` の指数のいちばん大きいもの（指数関数の中は見ない。負なら 0）
    pub fn degree(&self, name: &str) -> Rat {
        self.0.keys().filter_map(|k| k.mono.get(name)).cloned().fold(Rat::ZERO, |a, b| if b > a { b } else { a })
    }

    /// 文字 `name` の指数が、どの項でも 0 以上の整数か（指数関数の中も）
    pub fn whole_powers(&self, name: &str) -> bool {
        let fine = |m: &Mono| m.get(name).is_none_or(|k| whole(k).is_some_and(|k| k >= 0));
        self.0.keys().all(|k| fine(&k.mono) && k.arg.keys().all(fine))
    }

    /// 数だけの和なら、その有理数
    pub fn as_rat(&self) -> Option<Rat> {
        match self.0.iter().collect::<Vec<_>>().as_slice() {
            [] => Some(Rat::ZERO),
            [(k, c)] if **k == Key::default() && c.im == Rat::ZERO => Some(c.re.clone()),
            _ => None,
        }
    }

    /// 係数がどれも正で、指数関数の無い和か（文字が正なら、値も正）
    pub fn plainly_positive(&self) -> bool {
        !self.is_zero() && self.0.iter().all(|(k, c)| k.arg.is_empty() && c.im == Rat::ZERO && c.re > Rat::ZERO)
    }

    /// 指数関数 $e^{\text{self}}$（中に指数関数があれば書けない）
    pub fn exp(&self) -> Got<Sum> {
        let mut arg = Arg::new();
        for (k, c) in &self.0 {
            if !k.arg.is_empty() {
                return Err(Fail::Shape);
            }
            arg.insert(k.mono.clone(), c.clone());
        }
        Ok(Sum::term(Key { mono: Mono::new(), arg }, Cq::real(rat(1, 1))))
    }

    /// 虚数倍 $i\cdot$self
    fn turned(&self) -> Sum {
        self.times(&Sum::term(Key::default(), Cq { re: Rat::ZERO, im: rat(1, 1) }))
    }

    /// 項 1 つの和の有理数乗。整数でない指数は、正の係数で、文字が `rootable` のときだけ
    pub fn raised(&self, q: &Rat, rootable: &dyn Fn(&str) -> bool) -> Got<Sum> {
        if let Some(n) = whole(q).filter(|n| (0..=64).contains(n)) {
            if self.0.len() as f64 * n as f64 > 4000.0 {
                return Err(Fail::Shape);
            }
            return Ok(self.power(n as u32));
        }
        let mut it = self.0.iter();
        let (Some((k, c)), None) = (it.next(), it.next()) else {
            // 0 の正の累乗は 0、負の累乗は値なし
            return if self.is_zero() { if *q > Rat::ZERO { Ok(Sum::zero()) } else { Err(Fail::Endless) } } else { Err(Fail::Shape) };
        };
        let arg: Arg = k.arg.iter().map(|(m, c)| (m.clone(), c.times(&Cq::real(q.clone())))).collect_tree();
        let mut mono: Mono = k.mono.iter().map(|(n, e)| (n.clone(), e.clone() * q.clone())).collect_tree();
        if let Some(n) = whole(q) {
            let mut v = Cq::real(rat(1, 1));
            let b = if n < 0 { c.inverse() } else { c.clone() };
            if n.unsigned_abs() > 64 {
                return Err(Fail::Shape);
            }
            (0..n.unsigned_abs()).for_each(|_| v = v.times(&b));
            return Ok(Sum::term(Key { mono, arg }, v));
        }
        // e^{iθ} の分数乗は、枝を決められない
        let real = k.arg.values().all(|c| c.im == Rat::ZERO);
        if !real || c.im != Rat::ZERO || c.re <= Rat::ZERO || !k.mono.keys().all(|n| n.starts_with(PRIME) || rootable(n)) {
            return Err(Fail::Shape);
        }
        for (part, sign) in [(Rat::from(Int::from(c.re.numerator().clone())), 1), (Rat::from(Int::from(c.re.denominator().clone())), -1)] {
            let mut left = whole(&part).ok_or(Fail::Shape)?;
            let mut p = 2;
            while left > 1 {
                if p * p > left {
                    p = left;
                }
                if p > 1_000_000 {
                    return Err(Fail::Shape);
                }
                while left % p == 0 {
                    left /= p;
                    mono = joined(&mono, &Mono::from([(format!("{PRIME}{p}"), q.clone() * rat(sign, 1))]));
                }
                p += 1;
            }
        }
        Ok(Sum::term(Key { mono, arg }, Cq::real(rat(1, 1))))
    }

    /// 文字 `name` に `v` を入れる
    pub fn put_in(&self, name: &str, v: &Sum) -> Got<Sum> {
        let mono = |m: &Mono| -> Got<(Mono, Sum)> {
            let mut rest = m.clone();
            match rest.remove(name) {
                Some(k) => Ok((rest, v.raised(&k, &|_| true)?)),
                None => Ok((rest, Sum::int(1))),
            }
        };
        let mut out = Sum::zero();
        for (k, c) in &self.0 {
            if !k.mono.contains_key(name) && !k.arg.keys().any(|m| m.contains_key(name)) {
                out.put(k.clone(), c.clone());
                continue;
            }
            let mut inside = Sum::zero();
            for (m, a) in &k.arg {
                let (rest, p) = mono(m)?;
                inside = inside.plus(&p.times(&Sum::term(Key { mono: rest, arg: Arg::new() }, a.clone())));
            }
            let (rest, p) = mono(&k.mono)?;
            out = out.plus(&Sum::term(Key { mono: rest, arg: Arg::new() }, c.clone()).times(&p).times(&inside.exp()?));
        }
        Ok(out)
    }

    /// 文字 `name` での微分
    pub fn slope(&self, name: &str) -> Sum {
        let of = |m: &Mono| -> Option<(Mono, Rat)> {
            let k = m.get(name)?.clone();
            Some((joined(m, &Mono::from([(name.to_string(), rat(-1, 1))])), k))
        };
        let mut out = Sum::zero();
        for (k, c) in &self.0 {
            if let Some((m, q)) = of(&k.mono) {
                out.put(Key { mono: m, arg: k.arg.clone() }, c.times(&Cq::real(q)));
            }
            for (m, a) in &k.arg {
                if let Some((m, q)) = of(m) {
                    out.put(Key { mono: joined(&k.mono, &m), arg: k.arg.clone() }, c.times(a).times(&Cq::real(q)));
                }
            }
        }
        out
    }

    /// 指数関数の中を、`name` の 1 次の係数と残りに分ける（2 次以上・分数乗なら書けない）
    fn linear(arg: &Arg, name: &str) -> Got<(Sum, Arg)> {
        let (mut slope, mut rest) = (Sum::zero(), Arg::new());
        for (m, c) in arg {
            match m.get(name) {
                None => {
                    rest.insert(m.clone(), c.clone());
                }
                Some(k) if *k == rat(1, 1) => {
                    let mut m = m.clone();
                    m.remove(name);
                    slope.put(Key { mono: m, arg: Arg::new() }, c.clone());
                }
                Some(_) => return Err(Fail::Shape),
            }
        }
        Ok((slope, rest))
    }

    /// 文字 `name` についての原始関数。`Endless` は $\int\frac{dt}t$ のように、0 で発散する $\ln$ になるもの
    pub fn primitive(&self, name: &str) -> Got<Sum> {
        let mut out = Sum::zero();
        for (k, c) in &self.0 {
            let (slope, _) = Sum::linear(&k.arg, name)?;
            let mut rest = k.mono.clone();
            let power = rest.remove(name).unwrap_or(Rat::ZERO);
            let with = |p: Rat| -> Key {
                let own = if p == Rat::ZERO { Mono::new() } else { Mono::from([(name.to_string(), p)]) };
                Key { mono: joined(&rest, &own), arg: k.arg.clone() }
            };
            if slope.is_zero() {
                let up = power + rat(1, 1);
                if up == Rat::ZERO {
                    return Err(Fail::Endless);
                }
                out.put(with(up.clone()), c.times(&Cq::real(rat(1, 1) / up)));
                continue;
            }
            // ∫ v^k e^{λv} = e^{λv} Σ_j (−1)^j k!/(k−j)! v^{k−j} λ^{−j−1}
            let n = whole(&power).filter(|n| (0..=60).contains(n)).ok_or(Fail::Shape)?;
            let inverse = slope.raised(&rat(-1, 1), &|_| true)?;
            let (mut factor, mut scale) = (rat(1, 1), inverse.clone());
            for j in 0..=n {
                let mut own = Sum::zero();
                own.put(with(rat(n - j, 1)), c.times(&Cq::real(factor.clone())));
                out = out.plus(&own.times(&scale));
                factor = factor * rat(-(n - j), 1);
                scale = scale.times(&inverse);
            }
        }
        Ok(out)
    }

    /// 文字 `name` での `a` から `b` までの積分。端で発散すれば `Endless`
    pub fn integral(&self, name: &str, a: &Sum, b: &Sum) -> Got<Sum> {
        // 1 項ずつ: 発散する項どうしが打ち消し合うことは、この形では起こらない
        let f = self.primitive(name)?;
        Ok(f.put_in(name, b)?.minus(&f.put_in(name, a)?))
    }

    /// $E[f(m+\sqrt s\,Z)]$（`name` の所に正規分布 $N(m,s)$ を入れた平均）
    pub fn gauss(&self, name: &str, mean: &Sum, var: &Sum) -> Got<Sum> {
        let mut out = Sum::zero();
        for (k, c) in &self.0 {
            let (a, rest) = Sum::linear(&k.arg, name)?;
            let mut mono = k.mono.clone();
            let n = whole(&mono.remove(name).unwrap_or(Rat::ZERO)).filter(|n| (0..=60).contains(n)).ok_or(Fail::Shape)?;
            // e^{am + a²s/2} E[(m + as + √s Z)^n]
            let middle = mean.plus(&a.times(var));
            let mut moment = Sum::zero();
            let (mut choose, mut spread) = (rat(1, 1), Sum::int(1));
            for j in 0..=n / 2 {
                moment = moment.plus(&spread.times(&middle.power((n - 2 * j) as u32)).scaled(choose.clone()));
                // C(n, 2j)(2j−1)!! → 次の j
                choose = choose * rat((n - 2 * j) * (n - 2 * j - 1), 2 * (j as u64 + 1));
                spread = spread.times(var);
            }
            let lift = a.times(mean).plus(&a.power(2).times(var).scaled(rat(1, 2))).exp()?;
            out = out.plus(&Sum::term(Key { mono, arg: rest }, c.clone()).times(&moment).times(&lift));
        }
        Ok(out)
    }

    /// 項 1 つの和を、文字 `own` を含まない因子と、残りに分ける
    pub fn split_factor(&self, own: &[&str]) -> Option<(Sum, Sum)> {
        let mut it = self.0.iter();
        let (Some((k, c)), None) = (it.next(), it.next()) else { return None };
        let (mine, free): (Mono, Mono) = k.mono.clone().into_iter().partition(|(n, _)| own.contains(&n.as_str()));
        let (inside, outside): (Arg, Arg) = k.arg.clone().into_iter().partition(|(m, _)| own.iter().any(|n| m.contains_key(*n)));
        Some((Sum::term(Key { mono: free, arg: outside }, c.clone()), Sum::term(Key { mono: mine, arg: inside }, Cq::real(rat(1, 1)))))
    }

    /// 文字の値を入れた値。値の分からない文字があれば `None`
    pub fn at(&self, value: &dyn Fn(&str) -> Option<f64>) -> Option<Complex64> {
        let of = |n: &str| if n == PI { Some(std::f64::consts::PI) } else { n.strip_prefix(PRIME).map_or_else(|| value(n), |p| p.parse().ok()) };
        let mono = |m: &Mono| m.iter().try_fold(1.0, |p, (n, k)| Some(p * of(n)?.powf(k.to_f64().value())));
        self.0.iter().try_fold(Complex64::new(0.0, 0.0), |s, (k, c)| {
            let inside = k.arg.iter().try_fold(Complex64::new(0.0, 0.0), |s, (m, c)| Some(s + c.value() * mono(m)?))?;
            Some(s + c.value() * mono(&k.mono)? * inside.exp())
        })
    }

    /// 式に直す。`name` は文字の書き方
    pub fn expr(&self, name: &dyn Fn(&str) -> Expr) -> Expr {
        use crate::diff::{add, mul, neg, sub};
        let number = |q: &Rat| -> Expr {
            let part = |v: Int| Expr::Num(i64::try_from(v.clone()).map_or_else(|_| Rat::from(v).to_f64().value(), |v| v as f64));
            let top = part(Int::from(q.numerator().clone()));
            let bottom = Int::from(q.denominator().clone());
            if bottom == Int::from(1) { top } else { Expr::Bin(BinOp::Div, Box::new(top), Box::new(part(bottom))) }
        };
        let letter = |n: &str| -> Expr {
            if n == PI {
                return Expr::Const(Constant::Pi);
            }
            n.strip_prefix(PRIME).and_then(|p| p.parse().ok()).map_or_else(|| name(n), Expr::Num)
        };
        let mono = |c: Rat, m: &Mono| -> Expr {
            let positive = if c < Rat::ZERO { -c.clone() } else { c.clone() };
            let mut out = Expr::Num(1.0);
            let mut under = Expr::Num(1.0);
            for (n, k) in m {
                let (place, k) = if *k < Rat::ZERO { (&mut under, -k.clone()) } else { (&mut out, k.clone()) };
                let factor = if k == rat(1, 1) {
                    letter(n)
                } else if k == rat(1, 2) {
                    Expr::Call(Func::Sqrt, vec![letter(n)])
                } else {
                    Expr::Bin(BinOp::Pow, Box::new(letter(n)), Box::new(number(&k)))
                };
                *place = mul(place.clone(), factor);
            }
            let mut e = if positive == rat(1, 1) { out } else { mul(number(&positive), out) };
            if under != Expr::Num(1.0) {
                e = crate::diff::div(e, under);
            }
            if c < Rat::ZERO { neg(e) } else { e }
        };
        let line = |a: &[(&Mono, Rat)]| a.iter().fold(Expr::Num(0.0), |s, (m, c)| add(s, mono(c.clone(), m)));
        let mut out = Expr::Num(0.0);
        for (k, c) in &self.0 {
            let real: Vec<(&Mono, Rat)> = k.arg.iter().filter(|(_, c)| c.re != Rat::ZERO).map(|(m, c)| (m, c.re.clone())).collect();
            let turn: Vec<(&Mono, Rat)> = k.arg.iter().filter(|(_, c)| c.im != Rat::ZERO).map(|(m, c)| (m, c.im.clone())).collect();
            let grow = if real.is_empty() { Expr::Num(1.0) } else { Expr::Call(Func::Exp, vec![line(&real)]) };
            let mut push = |c: Rat, f: Expr| {
                if c != Rat::ZERO {
                    let negative = c < Rat::ZERO;
                    let t = mul(mul(mono(if negative { -c } else { c }, &k.mono), grow.clone()), f);
                    out = if negative { if out == Expr::Num(0.0) { neg(t) } else { sub(out.clone(), t) } } else { add(out.clone(), t) };
                }
            };
            match turn.first() {
                None => push(c.re.clone(), Expr::Num(1.0)),
                // c e^{iβ} + c̄ e^{−iβ} = 2 Re c cos β − 2 Im c sin β。β の符号が負の方は、組の相手で書いた
                Some((_, first)) if *first > Rat::ZERO => {
                    let b = line(&turn);
                    push(c.re.clone() * rat(2, 1), Expr::Call(Func::Cos, vec![b.clone()]));
                    push(c.im.clone() * rat(-2, 1), Expr::Call(Func::Sin, vec![b]));
                }
                Some(_) => {}
            }
        }
        out
    }
}

/// 式を [`Sum`] に直すときの、文字の意味
pub(super) struct Reading<'a> {
    pub params: &'a Params,
    /// スライダーの今の値を入れるか（そうでなければ、文字のまま）
    pub now: bool,
    /// 0 以上の文字か（分数乗を取ってよい）
    pub nonnegative: &'a dyn Fn(&str) -> bool,
    /// 特別な節（ブラウン運動の値・積分）
    pub node: &'a dyn Fn(&Expr) -> Option<Got<Sum>>,
    /// 決まった数の、読み換えられない式（$\ln2$ など）
    pub opaque: &'a std::cell::RefCell<Vec<Expr>>,
}

impl Reading<'_> {
    fn constant(&self, e: &Expr) -> Got<Sum> {
        let mut vars = Vec::new();
        e.collect_vars(&mut vars);
        if !vars.is_empty() && !(self.now && vars.iter().all(|v| self.params.contains_key(v))) {
            return Err(Fail::Shape);
        }
        super::super::random::constant(e, self.params).ok_or(Fail::Shape)?;
        let mut known = self.opaque.borrow_mut();
        let k = known.iter().position(|o| o == e).unwrap_or_else(|| {
            known.push(e.clone());
            known.len() - 1
        });
        Ok(Sum::letter(&format!("{OPAQUE}{k}")))
    }

    pub fn read(&self, e: &Expr) -> Got<Sum> {
        if let Some(s) = (self.node)(e) {
            return s;
        }
        match e {
            Expr::Num(v) => rat_of_literal(*v).map(Sum::number).ok_or(Fail::Shape),
            Expr::Const(Constant::Pi) => Ok(Sum::letter(PI)),
            Expr::Const(Constant::E) => Sum::int(1).exp(),
            Expr::Var(v) if self.now && self.params.contains_key(v) => {
                let c = self.params[v];
                rat_of_literal(c.re).filter(|_| c.im == 0.0).map(Sum::number).ok_or(Fail::Shape)
            }
            Expr::Var(v) => Ok(Sum::letter(v)),
            Expr::Neg(a) => Ok(self.read(a)?.scaled(rat(-1, 1))),
            Expr::Bin(BinOp::Add, a, b) => Ok(self.read(a)?.plus(&self.read(b)?)),
            Expr::Bin(BinOp::Sub, a, b) => Ok(self.read(a)?.minus(&self.read(b)?)),
            Expr::Bin(BinOp::Mul, a, b) => {
                let (a, b) = (self.read(a)?, self.read(b)?);
                if a.len() * b.len() > 20_000 { Err(Fail::Shape) } else { Ok(a.times(&b)) }
            }
            Expr::Bin(BinOp::Div, a, b) => Ok(self.read(a)?.times(&self.read(b)?.raised(&rat(-1, 1), self.nonnegative)?)),
            Expr::Bin(BinOp::Pow, a, b) => {
                let up = self.read(b)?;
                if **a == Expr::Const(Constant::E) {
                    return up.exp();
                }
                let base = self.read(a)?;
                match up.as_rat() {
                    Some(q) => base.raised(&q, self.nonnegative),
                    // 2^{W}: 底が正の数なら e^{W ln 2}
                    None if base.as_rat().is_some_and(|q| q > Rat::ZERO) => up.times(&self.constant(&Expr::Call(Func::Ln, vec![(**a).clone()]))?).exp(),
                    None => Err(Fail::Shape),
                }
            }
            Expr::Call(f, args) => {
                let [a] = args.as_slice() else { return self.constant(e) };
                let half = |a: Sum, b: Sum| a.plus(&b).scaled(rat(1, 2));
                match f {
                    Func::Exp => self.read(a)?.exp(),
                    Func::Sqrt => self.read(a).and_then(|s| s.raised(&rat(1, 2), self.nonnegative)).or_else(|_| self.constant(e)),
                    Func::Cosh | Func::Sinh => {
                        let u = self.read(a)?;
                        let back = u.scaled(rat(-1, 1)).exp()?;
                        Ok(half(u.exp()?, if *f == Func::Cosh { back } else { back.scaled(rat(-1, 1)) }))
                    }
                    Func::Cos | Func::Sin => {
                        // 数の角（cos 1・sin(π/3)）は、値の決まった数のまま
                        if let Ok(s) = self.constant(e) {
                            return Ok(s);
                        }
                        let u = self.read(a)?.turned();
                        let back = u.scaled(rat(-1, 1)).exp()?;
                        let u = u.exp()?;
                        Ok(if *f == Func::Cos { half(u, back) } else { half(u, back.scaled(rat(-1, 1))).turned().scaled(rat(-1, 1)) })
                    }
                    _ => self.constant(e),
                }
            }
            _ => self.constant(e),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(text: &str) -> Got<Sum> {
        let e = crate::parser::parse(text).unwrap();
        let p = Params::new();
        Reading { params: &p, now: false, nonnegative: &|n| n == "t", node: &|_| None, opaque: &Default::default() }.read(&e)
    }

    fn same(a: &str, b: &str) -> bool {
        read(a).unwrap().minus(&read(b).unwrap()).is_zero()
    }

    #[test]
    fn one_form_for_one_function() {
        for (a, b) in [
            ("(x+1)^(2)", "x^(2)+2x+1"),
            ("e^(x)e^(-x)", "1"),
            ("sin(x)^(2)+cos(x)^(2)", "1"),
            ("sin(2x)", "2sin(x)cos(x)"),
            ("cosh(x)^(2)-sinh(x)^(2)", "1"),
            ("sqrt(t)sqrt(t)", "t"),
            ("sqrt(8)", "2sqrt(2)"),
            ("sqrt(2/3)", "sqrt(6)/3"),
            ("0.3x", "3x/10"),
        ] {
            assert!(same(a, b), "{a} = {b}");
        }
        for (a, b) in [("(x+1)^(2)", "x^(2)+x+1"), ("sin(x)", "cos(x)"), ("sqrt(2)", "7/5"), ("e^(x)", "e^(2x)")] {
            assert!(!same(a, b), "{a} ≠ {b}");
        }
        // √(x²) = |x| を x と読まない
        assert_eq!(read("sqrt(x^(2))"), Err(Fail::Shape));
    }

    #[test]
    fn integrals_and_gaussian_means() {
        let (x, t) = (Sum::letter("x"), Sum::letter("t"));
        for (f, want) in [("x^(3)", "t^(4)/4"), ("x e^(x)", "(t-1)e^(t)+1"), ("cos(x)", "sin(t)"), ("sqrt(x)", "2t^(3/2)/3")] {
            // √x は、x が 0 以上の文字のときだけ
            let f = read(&f.replace('x', "t").replace("e^(t)", "e^(t)")).unwrap().put_in("t", &x).unwrap();
            assert_eq!(f.integral("x", &Sum::zero(), &t).unwrap(), read(want).unwrap(), "{want}");
        }
        assert_eq!(read("1/t").unwrap().integral("t", &Sum::zero(), &x), Err(Fail::Endless));
        assert_eq!(read("t^(-2)").unwrap().integral("t", &Sum::zero(), &x), Err(Fail::Endless));
        // Z ~ N(0, t): E Z⁴ = 3t²、E e^Z = e^{t/2}、E cos Z = e^{−t/2}、E Z e^Z = t e^{t/2}
        for (f, want) in [("x^(4)", "3t^(2)"), ("e^(x)", "e^(t/2)"), ("cos(x)", "e^(-t/2)"), ("x e^(x)", "t e^(t/2)"), ("x^(3)", "0"), ("x^(6)", "15t^(3)")] {
            assert_eq!(read(f).unwrap().gauss("x", &Sum::zero(), &t).unwrap(), read(want).unwrap(), "{f}");
        }
        assert_eq!(read("e^(x^(2))").unwrap().gauss("x", &Sum::zero(), &t), Err(Fail::Shape));
    }
}
