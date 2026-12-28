//! 分数の直接の計算: 四則・整数乗・有限の和と積・有理数の行列だけの式を、書いてあるとおりに分数で計算する。
//!
//! 照らし合わせ（計画の 2.4）の相手。f64 の道は、桁落ちする式（$\sum(-1)^k\binom{60}{k}$ が −156、$\begin{pmatrix}1&1\\1&1+10^{-12}\end{pmatrix}^{-1}$ が
//! 相対 $10^{-4}$ ずれる）で正しい厳密値を捨てさせていた。ここでは式の変形も簡約も使わず（`Term` を通らない）、行列は行の掃き出しだけで計算するので、
//! 厳密値の道とは別の計算になる。1 つでも分数で書けないもの（√・π・極限など）があれば None

use super::num::{self, Int, Nat, Rat};
use super::Budget;
use crate::eval::Params;
use crate::expand::Def;
use crate::functions::Func;
use crate::parser::{BinOp, Expr};
use dashu::base::{BitTest, UnsignedAbs};

/// 分数の値（数・行列。組は縦に並べた行列）
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Number(Rat),
    Matrix(usize, usize, Vec<Rat>),
}

/// 足す項の数の上限・仕事の量の上限
const MAX_TERMS: i64 = 20_000;
const WORK: u64 = 2_000_000;
/// 分子・分母のビット数の上限
const MAX_BITS: usize = 200_000;

struct Reader<'a> {
    params: &'a Params,
    bound: Vec<(String, Rat)>,
    budget: Budget,
    depth: usize,
}

/// 式の文字列（定義は今入っているもの）の分数の値
pub fn value(source: &str, params: &Params) -> Option<Value> {
    let e = crate::parser::parse_with(source, &crate::expand::current_defs().names()).ok()?;
    Reader { params, bound: Vec::new(), budget: Budget::new(WORK), depth: 0 }.value(&e)
}

/// 式の分数の値
pub(crate) fn of_expr(e: &Expr, params: &Params) -> Option<Value> {
    Reader { params, bound: Vec::new(), budget: Budget::new(WORK), depth: 0 }.value(e)
}

fn small(q: &Rat) -> Option<i64> {
    num::as_int(q).and_then(|k| i64::try_from(&k).ok())
}

impl Reader<'_> {
    fn charge(&self, q: Rat) -> Option<Rat> {
        let bits = q.numerator().unsigned_abs().bit_len() + q.denominator().bit_len();
        self.budget.charge(1 + (bits / 64) as u64).ok()?;
        (bits <= MAX_BITS).then_some(q)
    }

    fn number(&mut self, e: &Expr) -> Option<Rat> {
        match self.value(e)? {
            Value::Number(q) => Some(q),
            Value::Matrix(..) => None,
        }
    }

    fn power(&self, a: &Rat, k: i64) -> Option<Rat> {
        if k < 0 && a.is_zero() {
            return None;
        }
        let bits = (a.numerator().unsigned_abs().bit_len() + a.denominator().bit_len()) as u64 * k.unsigned_abs();
        if bits > MAX_BITS as u64 {
            return None;
        }
        self.budget.charge(1 + bits / 64).ok()?;
        self.charge(a.pow(isize::try_from(k).ok()?))
    }

    fn value(&mut self, e: &Expr) -> Option<Value> {
        self.budget.charge(1).ok()?;
        Some(match e {
            Expr::Num(v) => {
                // 2^53 以上の整数の字句は、下の桁が分からない
                if v.fract() == 0.0 && v.abs() >= 9_007_199_254_740_992.0 {
                    return None;
                }
                Value::Number(num::rat_of_literal(*v)?)
            }
            Expr::Var(name) => {
                if let Some((_, q)) = self.bound.iter().rev().find(|(n, _)| n == name) {
                    return Some(Value::Number(q.clone()));
                }
                if let Some(c) = self.params.get(name) {
                    return (c.im == 0.0).then(|| num::rat_of_literal(c.re)).flatten().map(Value::Number);
                }
                let defs = crate::expand::current_defs();
                let Some(Def::Value(body)) = defs.get(name) else { return None };
                if self.depth > 16 || !self.bound.is_empty() {
                    return None;
                }
                self.depth += 1;
                let v = self.value(body);
                self.depth -= 1;
                v?
            }
            // 自分で決めた関数 g(1): 引数を先に計算し、中身では引数の名前だけが見える
            Expr::Apply { name, primes: 0, args } => {
                let defs = crate::expand::current_defs();
                let Some(Def::Function { args: names, body }) = defs.get(name) else { return None };
                if self.depth > 16 || names.len() != args.len() {
                    return None;
                }
                let given = names.iter().cloned().zip(args.iter().map(|a| self.number(a)).collect::<Option<Vec<_>>>()?).collect();
                let outer = std::mem::replace(&mut self.bound, given);
                self.depth += 1;
                let v = self.value(body);
                self.depth -= 1;
                self.bound = outer;
                v?
            }
            Expr::Neg(a) => scale(self.value(a)?, &Rat::from(Int::from(-1))),
            Expr::Bin(op, a, b) => self.bin(*op, a, b)?,
            Expr::Call(f, args) => Value::Number(self.call(*f, args)?),
            Expr::Tuple(items) => Value::Matrix(items.len(), 1, items.iter().map(|a| self.number(a)).collect::<Option<_>>()?),
            Expr::Matrix { rows, cols, items } => Value::Matrix(*rows, *cols, items.iter().map(|a| self.number(a)).collect::<Option<_>>()?),
            Expr::Op { op, args } => {
                let [a] = args.as_slice() else { return None };
                let Value::Matrix(r, c, m) = self.value(a)? else { return None };
                match op.as_str() {
                    "inv" => self.inverse(r, c, m)?,
                    "det" if r == c => Value::Number(self.sweep(r, c, m)?.1),
                    "rank" => Value::Number(Rat::from(Int::from(self.sweep(r, c, m)?.0))),
                    "transpose" => Value::Matrix(c, r, (0..c).flat_map(|j| (0..r).map(move |i| (i, j))).map(|(i, j)| m[i * c + j].clone()).collect()),
                    _ => return None,
                }
            }
            Expr::Binder { op, var, args, body } if matches!(op.as_str(), "sum" | "prod") => {
                let [lo, hi] = args.as_slice() else { return None };
                if hi.infinity_sign().is_some() || lo.infinity_sign().is_some() {
                    return None;
                }
                let (a, b) = (small(&self.number(lo)?)?, small(&self.number(hi)?)?);
                if b.checked_sub(a)? > MAX_TERMS {
                    return None;
                }
                let sum = op == "sum";
                let mut acc = if sum { Rat::ZERO } else { Rat::ONE };
                for k in a..=b {
                    self.bound.push((var.clone(), Rat::from(Int::from(k))));
                    let t = self.number(body);
                    self.bound.pop();
                    acc = self.charge(if sum { acc + t? } else { acc * t? })?;
                }
                Value::Number(acc)
            }
            _ => return None,
        })
    }

    fn bin(&mut self, op: BinOp, a: &Expr, b: &Expr) -> Option<Value> {
        let (x, y) = (self.value(a)?, self.value(b)?);
        Some(match (op, x, y) {
            (BinOp::Pow, Value::Number(x), Value::Number(k)) => Value::Number(self.power(&x, small(&k)?)?),
            (BinOp::Pow, Value::Matrix(r, c, m), Value::Number(k)) => {
                let k = small(&k)?;
                if r != c || k.unsigned_abs() > 64 {
                    return None;
                }
                let base = if k < 0 { self.inverse(r, c, m)? } else { Value::Matrix(r, c, m) };
                let mut acc = Value::Matrix(r, r, (0..r * r).map(|i| if i % (r + 1) == 0 { Rat::ONE } else { Rat::ZERO }).collect());
                for _ in 0..k.unsigned_abs() {
                    acc = self.product(&acc, &base)?;
                }
                acc
            }
            (BinOp::Add | BinOp::Sub, Value::Number(x), Value::Number(y)) => Value::Number(self.charge(if op == BinOp::Add { x + y } else { x - y })?),
            (BinOp::Add | BinOp::Sub, Value::Matrix(r, c, m), Value::Matrix(s, d, n)) if (r, c) == (s, d) => {
                Value::Matrix(r, c, m.into_iter().zip(n).map(|(x, y)| self.charge(if op == BinOp::Add { x + y } else { x - y })).collect::<Option<_>>()?)
            }
            (BinOp::Mul, Value::Number(x), Value::Number(y)) => Value::Number(self.charge(x * y)?),
            (BinOp::Mul, Value::Number(x), m) | (BinOp::Mul, m, Value::Number(x)) => scale(m, &x),
            (BinOp::Mul, x, y) => self.product(&x, &y)?,
            (BinOp::Div, x, Value::Number(y)) if !y.is_zero() => scale(x, &(Rat::ONE / y)),
            _ => return None,
        })
    }

    fn call(&mut self, f: Func, args: &[Expr]) -> Option<Rat> {
        let v: Vec<Rat> = args.iter().map(|a| self.number(a)).collect::<Option<_>>()?;
        Some(match (f, v.as_slice()) {
            (Func::Abs, [x]) => if num::sign(x) < 0 { -x.clone() } else { x.clone() },
            (Func::Floor, [x]) => Rat::from(x.floor()),
            (Func::Ceil, [x]) => Rat::from(x.ceil()),
            (Func::Sign, [x]) => Rat::from(Int::from(num::sign(x))),
            // k! = Γ(k + 1)
            (Func::Gamma, [x]) => {
                let k = small(x).filter(|k| (1..=5000).contains(k))?;
                Rat::from(num::factorial(k as u64 - 1, &self.budget).ok()?)
            }
            (Func::NCr, [n, k]) => {
                let (n, k) = (small(n)?, small(k)?);
                if !(0..=20_000).contains(&n) || k < 0 || k > n {
                    return None;
                }
                Rat::from(num::binomial(&Int::from(n), &Int::from(k), &self.budget).ok()?)
            }
            (Func::Mod, [a, m]) if !m.is_zero() => a.clone() - m.clone() * Rat::from((a.clone() / m.clone()).floor()),
            _ => return None,
        })
    }

    fn product(&self, x: &Value, y: &Value) -> Option<Value> {
        let (Value::Matrix(r, c, a), Value::Matrix(s, d, b)) = (x, y) else { return None };
        if c != s {
            return None;
        }
        let mut out = Vec::with_capacity(r * d);
        for i in 0..*r {
            for j in 0..*d {
                let mut t = Rat::ZERO;
                for k in 0..*c {
                    t = self.charge(t + a[i * c + k].clone() * b[k * d + j].clone())?;
                }
                out.push(t);
            }
        }
        Some(Value::Matrix(*r, *d, out))
    }

    /// 行の掃き出し: (階数, 正方なら行列式)
    fn sweep(&self, r: usize, c: usize, mut m: Vec<Rat>) -> Option<(usize, Rat)> {
        let (mut rank, mut det) = (0, Rat::ONE);
        for j in 0..c {
            let Some(p) = (rank..r).find(|&i| !m[i * c + j].is_zero()) else {
                det = Rat::ZERO;
                continue;
            };
            if p != rank {
                (0..c).for_each(|k| m.swap(p * c + k, rank * c + k));
                det = -det;
            }
            let pivot = m[rank * c + j].clone();
            det = self.charge(det * pivot.clone())?;
            for i in rank + 1..r {
                let f = m[i * c + j].clone() / pivot.clone();
                if f.is_zero() {
                    continue;
                }
                for k in j..c {
                    let t = f.clone() * m[rank * c + k].clone();
                    m[i * c + k] = self.charge(m[i * c + k].clone() - t)?;
                }
            }
            rank += 1;
        }
        Some((rank, det))
    }

    /// 逆行列（単位行列を右に並べて掃き出す）
    fn inverse(&self, r: usize, c: usize, m: Vec<Rat>) -> Option<Value> {
        if r != c {
            return None;
        }
        let w = 2 * r;
        let mut a: Vec<Rat> = (0..r).flat_map(|i| (0..w).map(move |j| (i, j))).map(|(i, j)| if j < r { m[i * r + j].clone() } else if j - r == i { Rat::ONE } else { Rat::ZERO }).collect();
        for j in 0..r {
            let p = (j..r).find(|&i| !a[i * w + j].is_zero())?;
            (0..w).for_each(|k| a.swap(p * w + k, j * w + k));
            let pivot = a[j * w + j].clone();
            for k in 0..w {
                a[j * w + k] = a[j * w + k].clone() / pivot.clone();
            }
            for i in (0..r).filter(|&i| i != j) {
                let f = a[i * w + j].clone();
                if f.is_zero() {
                    continue;
                }
                for k in 0..w {
                    let t = f.clone() * a[j * w + k].clone();
                    a[i * w + k] = self.charge(a[i * w + k].clone() - t)?;
                }
            }
        }
        Some(Value::Matrix(r, r, (0..r).flat_map(|i| (r..w).map(move |j| (i, j))).map(|(i, j)| a[i * w + j].clone()).collect()))
    }
}

fn scale(v: Value, k: &Rat) -> Value {
    match v {
        Value::Number(q) => Value::Number(q * k.clone()),
        Value::Matrix(r, c, m) => Value::Matrix(r, c, m.into_iter().map(|q| q * k.clone()).collect()),
    }
}

/// $2^{53}$ 以上の整数の字句（f64 にした時点で下の桁が丸まる）を、ちょうど持てる数の式 $(a\cdot10^{15} + b)$ に書き直した文。無ければ None
pub fn long_integers(source: &str) -> Option<String> {
    let chars: Vec<char> = source.chars().collect();
    let mut out = String::with_capacity(source.len());
    let (mut i, mut changed) = (0, false);
    while i < chars.len() {
        if !chars[i].is_ascii_digit() {
            out.push(chars[i]);
            i += 1;
            continue;
        }
        let end = (i..chars.len()).find(|&j| !chars[j].is_ascii_digit()).unwrap_or(chars.len());
        let digits: String = chars[i..end].iter().collect();
        // 名前の一部（a_12…）・小数の一部は、そのまま
        let name = i > 0 && (chars[i - 1].is_alphanumeric() || matches!(chars[i - 1], '_' | '.' | '\'')) || i > 1 && chars[i - 1] == '(' && chars[i - 2] == '_';
        let point = chars.get(end) == Some(&'.');
        let bare = digits.trim_start_matches('0');
        if name || point || bare.len() < 16 || bare.parse::<Nat>().ok().is_none_or(|v| v < (Nat::ONE << 53)) {
            out.push_str(&digits);
        } else {
            // 前から 15 桁ずつ
            let first = (bare.len() - 1) % 15 + 1;
            let plain = |s: &str| { let t = s.trim_start_matches('0'); if t.is_empty() { "0".to_string() } else { t.to_string() } };
            let mut t = bare[..first].to_string();
            let mut at = first;
            while at < bare.len() {
                t = format!("({t}*10^15+{})", plain(&bare[at..at + 15]));
                at += 15;
            }
            out.push_str(&t);
            changed = true;
        }
        i = end;
    }
    changed.then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_integers_are_split() {
        assert_eq!(long_integers("mod(9007199254740993,2)").as_deref(), Some("mod((9*10^15+7199254740993),2)"));
        assert_eq!(long_integers("9007199254740991+1.2345678901234567890+x_12345678901234567890"), None);
        assert_eq!(long_integers("1000000000000000000000000000000001").as_deref(), Some("((1000*10^15+0)*10^15+1)"));
    }
}
