//! 大きさが文字 $n$ の行列（行列族）の計算の芯（文書 37 の LN2）。成分は番号 $i,j$ の式 [`T`] で、行列の名前も画面も知らない。
//!
//! - [`field`]: 番号の文字の式の体（$2^k$・$a^k$・$x_k$ も入る。形が同じ ⇔ いつも等しい）
//! - [`pieces`]: 成分の式を、対角の下・対角の近く・対角の上の 3 つの式に分ける（max・min・絶対値・場合分け・mod が消える）
//! - [`closed`]: 答えの式 $f(n)\,n!^a\prod_k g(k)\cdots$ と、その比べ・LaTeX
//! - [`det`]: 証明のある規則だけで $\det$ を出す。どの規則も「大きさ $k$ の答えから $k+1$ の答えが出る」か、名前のある定理
//! - [`matrix`]: 積・逆行列・階数・トレース
//! - [`big`]: 大きさが数のときの、整数の行列式（素数ごとに掃き出して、値の上限を超えるまで足す）
//!
//! 規則で出た式も、$n=1,\dots,8$ の値と必ず照らし合わせる（[`check`]）。1 つでも違えば出さない

pub mod big;
pub mod closed;
pub mod det;
pub mod edge;
pub mod field;
pub mod matrix;
pub mod pieces;
pub mod wedge;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

use crate::multilinear::Rat;

/// 行の番号・列の番号・大きさ・歩みの番号・成分の中の大きさ・ずらしの文字（利用者の文字と重ならない名前）
pub const I: &str = "#i";
pub const J: &str = "#j";
pub const S: &str = "#n";
pub const K: &str = "#k";
pub const P: &str = "#N";
pub const X: &str = "#x";
/// 文字のままのべき $K_n^m$ の m（1 以上の整数。照らし合わせでは、値を決めていなければ 3 とみなす）
pub const M: &str = "#m";

/// 規則の答えを照らし合わせる大きさ
pub const CHECKED: i64 = 8;

/// 成分の式
#[derive(Debug, Clone, PartialEq)]
pub enum T {
    Num(i128, i128),
    /// 番号・大きさ・決まっていない文字
    Var(String),
    /// 数列の項 $x_{i+1}$（番号が 1 つ以上）
    Seq(String, Vec<T>),
    Add(Vec<T>),
    Mul(Vec<T>),
    Pow(Box<T>, Box<T>),
    Max(Vec<T>),
    Min(Vec<T>),
    Abs(Box<T>),
    Sign(Box<T>),
    Mod(Box<T>, Box<T>),
    Gcd(Box<T>, Box<T>),
    Lcm(Box<T>, Box<T>),
    Binom(Box<T>, Box<T>),
    Fact(Box<T>),
    /// 場合分け（上から見て、初めに成り立つもの）と、それ以外の値
    Cases(Vec<(C, T)>, Option<Box<T>>),
}

/// 成分の条件
#[derive(Debug, Clone, PartialEq)]
pub enum C {
    Cmp(Cmp, T, T),
    /// $a\mid b$
    Divides(T, T),
    And(Vec<C>),
    Or(Vec<C>),
    Not(Box<C>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cmp {
    Lt,
    Le,
    Eq,
    Ne,
}

pub fn num(v: i128) -> T {
    T::Num(v, 1)
}

pub fn var(v: &str) -> T {
    T::Var(v.into())
}

impl T {
    /// 文字を式に替える
    pub fn put(&self, v: &str, by: &T) -> T {
        let go = |t: &T| t.put(v, by);
        let all = |l: &[T]| l.iter().map(go).collect::<Vec<_>>();
        let two = |a: &T, b: &T| (Box::new(go(a)), Box::new(go(b)));
        match self {
            T::Num(..) => self.clone(),
            T::Var(x) => if x == v { by.clone() } else { self.clone() },
            T::Seq(n, l) => T::Seq(n.clone(), all(l)),
            T::Add(l) => T::Add(all(l)),
            T::Mul(l) => T::Mul(all(l)),
            T::Max(l) => T::Max(all(l)),
            T::Min(l) => T::Min(all(l)),
            T::Abs(a) => T::Abs(Box::new(go(a))),
            T::Sign(a) => T::Sign(Box::new(go(a))),
            T::Fact(a) => T::Fact(Box::new(go(a))),
            T::Pow(a, b) => two(a, b).into_pow(),
            T::Mod(a, b) => T::Mod(Box::new(go(a)), Box::new(go(b))),
            T::Gcd(a, b) => T::Gcd(Box::new(go(a)), Box::new(go(b))),
            T::Lcm(a, b) => T::Lcm(Box::new(go(a)), Box::new(go(b))),
            T::Binom(a, b) => T::Binom(Box::new(go(a)), Box::new(go(b))),
            T::Cases(l, e) => T::Cases(l.iter().map(|(c, t)| (c.put(v, by), go(t))).collect(), e.as_ref().map(|t| Box::new(go(t)))),
        }
    }

    /// 使っている文字（数列の名前は入れない）
    pub fn letters(&self, out: &mut Vec<String>) {
        match self {
            T::Num(..) => {}
            T::Var(v) => {
                if !out.contains(v) {
                    out.push(v.clone());
                }
            }
            T::Seq(_, l) | T::Add(l) | T::Mul(l) | T::Max(l) | T::Min(l) => l.iter().for_each(|t| t.letters(out)),
            T::Abs(a) | T::Sign(a) | T::Fact(a) => a.letters(out),
            T::Pow(a, b) | T::Mod(a, b) | T::Gcd(a, b) | T::Lcm(a, b) | T::Binom(a, b) => {
                a.letters(out);
                b.letters(out);
            }
            T::Cases(l, e) => {
                for (c, t) in l {
                    c.letters(out);
                    t.letters(out);
                }
                e.iter().for_each(|t| t.letters(out));
            }
        }
    }

    pub fn uses(&self, v: &str) -> bool {
        let mut out = Vec::new();
        self.letters(&mut out);
        out.iter().any(|x| x == v)
    }

    /// 節のどれかが条件に合うか
    pub fn any(&self, f: &impl Fn(&T) -> bool) -> bool {
        f(self) || match self {
            T::Num(..) | T::Var(_) => false,
            T::Seq(_, l) | T::Add(l) | T::Mul(l) | T::Max(l) | T::Min(l) => l.iter().any(|t| t.any(f)),
            T::Abs(a) | T::Sign(a) | T::Fact(a) => a.any(f),
            T::Pow(a, b) | T::Mod(a, b) | T::Gcd(a, b) | T::Lcm(a, b) | T::Binom(a, b) => a.any(f) || b.any(f),
            T::Cases(l, e) => l.iter().any(|(c, t)| c.any(f) || t.any(f)) || e.as_ref().is_some_and(|t| t.any(f)),
        }
    }

    /// 正確な値（番号・大きさの値を渡す。決まっていない文字があれば None）
    pub fn exact(&self, at: &Env) -> Option<Rat> {
        let all = |l: &[T]| l.iter().map(|t| t.exact(at)).collect::<Option<Vec<_>>>();
        let whole = |t: &T| t.exact(at).filter(|r| r.d == 1).map(|r| r.n);
        match self {
            T::Num(a, b) => Rat::new(*a, *b),
            T::Var(v) => at.whole.get(v).map(|k| Rat::int(*k as i128)),
            T::Seq(..) => None,
            T::Add(l) => all(l)?.into_iter().try_fold(Rat::ZERO, Rat::add),
            T::Mul(l) => all(l)?.into_iter().try_fold(Rat::ONE, Rat::mul),
            T::Pow(a, b) => {
                let (a, k) = (a.exact(at)?, whole(b)?);
                let a = if k < 0 { a.inv()? } else { a };
                let mut out = Rat::ONE;
                if a == Rat::ONE || a.is_zero() && k > 0 {
                    return Some(a);
                }
                if a == Rat::int(-1) {
                    return Some(if k % 2 == 0 { Rat::ONE } else { a });
                }
                for _ in 0..k.unsigned_abs().min(200) {
                    out = out.mul(a)?;
                }
                (k.unsigned_abs() <= 200).then_some(out)
            }
            T::Max(l) => all(l)?.into_iter().try_fold(None, |m: Option<Rat>, r| Some(Some(match m { Some(m) if less(r, m)? => m, _ => r })))?,
            T::Min(l) => all(l)?.into_iter().try_fold(None, |m: Option<Rat>, r| Some(Some(match m { Some(m) if less(m, r)? => m, _ => r })))?,
            T::Abs(a) => a.exact(at).map(|r| if r.n < 0 { r.neg() } else { r }),
            T::Sign(a) => a.exact(at).map(|r| Rat::int(r.n.signum())),
            T::Mod(a, b) => {
                let (a, b) = (whole(a)?, whole(b)?);
                (b != 0).then(|| Rat::int(a.rem_euclid(b)))
            }
            T::Gcd(a, b) => Some(Rat::int(gcd(whole(a)?, whole(b)?))),
            T::Lcm(a, b) => {
                let (a, b) = (whole(a)?, whole(b)?);
                if a == 0 || b == 0 { Some(Rat::ZERO) } else { (a / gcd(a, b)).checked_mul(b).map(|v| Rat::int(v.abs())) }
            }
            T::Binom(a, b) => {
                let (a, b) = (whole(a)?, whole(b)?);
                if b < 0 || a < 0 || b > a {
                    return (a >= 0).then_some(Rat::ZERO);
                }
                (0..b.min(a - b)).try_fold(Rat::ONE, |s, t| s.mul(Rat::new(a - t, t + 1)?))
            }
            T::Fact(a) => {
                let k = whole(a)?;
                (0..=33).contains(&k).then(|| Rat::int((1..=k).product()))
            }
            T::Cases(l, e) => {
                for (c, t) in l {
                    if c.holds(at)? {
                        return t.exact(at);
                    }
                }
                e.as_ref()?.exact(at)
            }
        }
    }

    /// 素数で割った余り。文字には、名前ごとに決まった値が入る（[`Env::letter`]）。条件と指数は、正確な値で
    pub fn residue(&self, at: &Env) -> Option<u64> {
        let m = at.modulus;
        let all = |l: &[T]| l.iter().map(|t| t.residue(at)).collect::<Option<Vec<_>>>();
        match self {
            T::Var(v) if !at.whole.contains_key(v) => Some(at.letter(v)),
            T::Seq(n, l) => {
                let key: Vec<String> = l.iter().map(|t| t.exact(at).filter(|r| r.d == 1).map(|r| r.n.to_string())).collect::<Option<_>>()?;
                Some(at.letter(&format!("{n}[{}]", key.join(","))))
            }
            T::Add(l) => Some(all(l)?.into_iter().fold(0, |s, x| (s + x) % m)),
            T::Mul(l) => Some(all(l)?.into_iter().fold(1, |s, x| mul_mod(s, x, m))),
            T::Pow(a, b) => {
                let k = b.exact(at).filter(|r| r.d == 1)?.n;
                let x = a.residue(at)?;
                let x = if k < 0 { inv_mod(x, m)? } else { x };
                Some(pow_mod(x, k.unsigned_abs(), m))
            }
            T::Cases(l, e) => {
                for (c, t) in l {
                    if c.holds(at)? {
                        return t.residue(at);
                    }
                }
                e.as_ref()?.residue(at)
            }
            _ => rat_mod(self.exact(at)?, m),
        }
    }
}

trait IntoPow {
    fn into_pow(self) -> T;
}

impl IntoPow for (Box<T>, Box<T>) {
    fn into_pow(self) -> T {
        T::Pow(self.0, self.1)
    }
}

impl C {
    pub fn put(&self, v: &str, by: &T) -> C {
        match self {
            C::Cmp(r, a, b) => C::Cmp(*r, a.put(v, by), b.put(v, by)),
            C::Divides(a, b) => C::Divides(a.put(v, by), b.put(v, by)),
            C::And(l) => C::And(l.iter().map(|c| c.put(v, by)).collect()),
            C::Or(l) => C::Or(l.iter().map(|c| c.put(v, by)).collect()),
            C::Not(c) => C::Not(Box::new(c.put(v, by))),
        }
    }

    fn letters(&self, out: &mut Vec<String>) {
        match self {
            C::Cmp(_, a, b) | C::Divides(a, b) => {
                a.letters(out);
                b.letters(out);
            }
            C::And(l) | C::Or(l) => l.iter().for_each(|c| c.letters(out)),
            C::Not(c) => c.letters(out),
        }
    }

    fn any(&self, f: &impl Fn(&T) -> bool) -> bool {
        match self {
            C::Cmp(_, a, b) | C::Divides(a, b) => a.any(f) || b.any(f),
            C::And(l) | C::Or(l) => l.iter().any(|c| c.any(f)),
            C::Not(c) => c.any(f),
        }
    }

    pub fn holds(&self, at: &Env) -> Option<bool> {
        Some(match self {
            C::Cmp(r, a, b) => {
                let (a, b) = (a.exact(at)?, b.exact(at)?);
                match r {
                    Cmp::Lt => less(a, b)?,
                    Cmp::Le => !less(b, a)?,
                    Cmp::Eq => a == b,
                    Cmp::Ne => a != b,
                }
            }
            C::Divides(a, b) => {
                let whole = |t: &T| t.exact(at).filter(|r| r.d == 1).map(|r| r.n);
                let (a, b) = (whole(a)?, whole(b)?);
                if a == 0 { b == 0 } else { b % a == 0 }
            }
            C::And(l) => {
                for c in l {
                    if !c.holds(at)? {
                        return Some(false);
                    }
                }
                true
            }
            C::Or(l) => {
                for c in l {
                    if c.holds(at)? {
                        return Some(true);
                    }
                }
                false
            }
            C::Not(c) => !c.holds(at)?,
        })
    }
}

fn less(a: Rat, b: Rat) -> Option<bool> {
    Some(a.n.checked_mul(b.d)? < b.n.checked_mul(a.d)?)
}

pub(crate) fn gcd(a: i128, b: i128) -> i128 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// 番号と大きさの値。余りで計算するときの素数と、文字の値の種
#[derive(Debug, Clone)]
pub struct Env {
    pub whole: BTreeMap<String, i64>,
    pub modulus: u64,
    pub seed: u64,
}

impl Env {
    pub fn new(whole: &[(&str, i64)]) -> Env {
        Env { whole: [(M.to_string(), 3)].into_iter().chain(whole.iter().map(|(n, v)| (n.to_string(), *v))).collect(), modulus: det::PRIME, seed: 1 }
    }

    pub fn with(mut self, v: &str, k: i64) -> Env {
        self.whole.insert(v.into(), k);
        self
    }

    /// 文字の値（名前ごとに決まる）
    pub fn letter(&self, name: &str) -> u64 {
        let h = name.bytes().fold(0xcbf2_9ce4_8422_2325u64 ^ self.seed.wrapping_mul(0x9e37_79b9_7f4a_7c15), |h, b| (h ^ b as u64).wrapping_mul(0x0100_0000_01b3));
        let h = (h ^ h >> 29).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        (h ^ h >> 32) % self.modulus
    }
}

pub fn mul_mod(a: u64, b: u64, m: u64) -> u64 {
    (a as u128 * b as u128 % m as u128) as u64
}

pub fn pow_mod(mut a: u64, mut k: u128, m: u64) -> u64 {
    let mut out = 1 % m;
    while k > 0 {
        if k & 1 == 1 {
            out = mul_mod(out, a, m);
        }
        a = mul_mod(a, a, m);
        k >>= 1;
    }
    out
}

pub fn inv_mod(a: u64, m: u64) -> Option<u64> {
    (a % m != 0).then(|| pow_mod(a, m as u128 - 2, m))
}

pub fn int_mod(v: i128, m: u64) -> u64 {
    v.rem_euclid(m as i128) as u64
}

fn rat_mod(r: Rat, m: u64) -> Option<u64> {
    Some(mul_mod(int_mod(r.n, m), inv_mod(int_mod(r.d, m), m)?, m))
}

/// 行列式の余り
pub fn det_mod(mut a: Vec<Vec<u64>>, m: u64) -> u64 {
    let n = a.len();
    let mut out = 1 % m;
    for c in 0..n {
        let Some(r) = (c..n).find(|r| a[*r][c] != 0) else { return 0 };
        if r != c {
            a.swap(r, c);
            out = (m - out) % m;
        }
        out = mul_mod(out, a[c][c], m);
        let Some(inv) = inv_mod(a[c][c], m) else { return 0 };
        let top = a[c].clone();
        for row in a.iter_mut().skip(c + 1) {
            let f = mul_mod(row[c], inv, m);
            if f != 0 {
                (c..n).for_each(|k| row[k] = (row[k] + m - mul_mod(f, top[k], m)) % m);
            }
        }
    }
    out
}

/// 大きさ n の行列の成分の余り（値の無い成分があれば None）
pub fn entries_mod(t: &T, rows: i64, cols: i64, at: &Env) -> Option<Vec<Vec<u64>>> {
    (1..=rows).map(|i| (1..=cols).map(|j| t.residue(&at.clone().with(I, i).with(J, j))).collect()).collect()
}

/// 大きさ n の行列の、正確な成分
pub fn entries(t: &T, rows: i64, cols: i64, n: i64) -> Option<Vec<Vec<Rat>>> {
    let at = Env::new(&[(S, n)]);
    (1..=rows).map(|i| (1..=cols).map(|j| t.exact(&at.clone().with(I, i).with(J, j))).collect()).collect()
}

/// 答えの式 `value(n の値)` が、大きさ `from`〜 [`CHECKED`] の行列式と一致するか（文字には 2 通りの値を入れる）
pub fn check(entry: &T, from: i64, value: &dyn Fn(&Env) -> Option<u64>) -> bool {
    (1..=2).all(|seed| {
        (from..=CHECKED.max(from + 3)).all(|n| {
            let at = Env { seed, ..Env::new(&[(S, n)]) };
            entries_mod(entry, n, n, &at).is_some_and(|m| value(&at) == Some(det_mod(m, at.modulus)))
        })
    })
}
