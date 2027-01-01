//! 剰余の類 $0,\dots,n-1$ など、有限個の整数を動く文 $\forall a,b,c\in\mathbb Z/1000\mathbb Z\ (ab)c=a(bc)$ を、多項式の計算で。
//!
//! 1. 合同の等式 $P\equiv0\pmod n$ の $P$ を展開して、係数が全部 n で割り切れれば、どの組でも成り立つ（結合則・分配則は、組を 1 つも調べずに真）
//! 2. 残りは、外の文字から順に値を入れて、余りのまま調べる（短い整数の計算だけなので、$10^6$ 組で 0.1 秒ほど）。
//!    組が多すぎて調べ終わらなければ何も言わない
//!
//! 組の少ない文は、今までの道がそのまま答える

use crate::eval::Params;
use crate::functions::Func;
use crate::parser::{BinOp, Chain, Expr, Formula, Rel, SetE};
use std::collections::BTreeMap;

/// これより少ない組は、今までの道で
const FEW: f64 = 4096.0;
/// 調べる比べの数の目安（時間の守り）
const MOST: u64 = 10_000_000;
/// 展開した多項式の項の数
const TERMS: usize = 2000;

/// 整数の式
enum X {
    Num(i64),
    /// 何番目の文字か
    Var(usize),
    Add(Box<X>, Box<X>),
    Sub(Box<X>, Box<X>),
    Mul(Box<X>, Box<X>),
    Pow(Box<X>, u32),
}

enum S {
    Known(bool),
    /// $P\equiv0\pmod n$
    Zero(X, i64),
    Compare(Rel, X, X),
    Not(Box<S>),
    And(Vec<S>),
    Or(Vec<S>),
    Iff(Box<S>, Box<S>),
    /// ∃ なら true・文字の番号・値
    Quant(bool, usize, Vec<i64>, Box<S>),
}

/// 組が調べきれない
struct Long;

struct Reader<'a> {
    params: &'a Params,
    /// 外から順の、束縛された文字
    bound: Vec<String>,
}

fn whole(v: f64) -> Option<i64> {
    (v.fract() == 0.0 && v.abs() < 1e9).then_some(v as i64)
}

impl Reader<'_> {
    fn number(&self, e: &Expr) -> Option<i64> {
        match self.value(e)? {
            X::Num(v) => Some(v),
            _ => None,
        }
    }

    /// 多項式の式。べきの指数は 0 以上の数だけ（文字の指数は、代表元の選び方で変わる）
    fn value(&self, e: &Expr) -> Option<X> {
        let two = |a: &Expr, b: &Expr| Some((Box::new(self.value(a)?), Box::new(self.value(b)?)));
        Some(match e {
            Expr::Num(v) => X::Num(whole(*v)?),
            Expr::Var(v) => match self.bound.iter().rposition(|b| b == v) {
                Some(k) => X::Var(k),
                None => X::Num(self.params.get(v).filter(|z| z.im == 0.0).and_then(|z| whole(z.re))?),
            },
            Expr::Neg(a) => match self.value(a)? {
                X::Num(v) => X::Num(-v),
                x => X::Sub(Box::new(X::Num(0)), Box::new(x)),
            },
            Expr::Bin(BinOp::Add, a, b) => two(a, b).map(|(a, b)| X::Add(a, b))?,
            Expr::Bin(BinOp::Sub, a, b) => two(a, b).map(|(a, b)| X::Sub(a, b))?,
            Expr::Bin(BinOp::Mul, a, b) => two(a, b).map(|(a, b)| X::Mul(a, b))?,
            Expr::Bin(BinOp::Pow, a, k) => {
                let Expr::Num(k) = **k else { return None };
                let k = whole(k).filter(|k| (0..=10_000).contains(k))?;
                X::Pow(Box::new(self.value(a)?), k as u32)
            }
            _ => return None,
        })
    }

    /// 有限個の整数の範囲
    fn range(&self, s: &SetE) -> Option<Vec<i64>> {
        match s {
            SetE::Finite(v) => {
                let mut out = Vec::with_capacity(v.len());
                for e in v {
                    let x = self.number(e)?;
                    if !out.contains(&x) {
                        out.push(x);
                    }
                }
                Some(out)
            }
            SetE::Inter(a, b) => {
                let (from, SetE::Interval { lo, hi, lo_open, hi_open }) = (match (&**a, &**b) {
                    (SetE::Numbers('ℤ'), i) | (i, SetE::Numbers('ℤ')) => (i64::MIN, i),
                    (SetE::Numbers('ℕ'), i) | (i, SetE::Numbers('ℕ')) => (1, i),
                    _ => return None,
                }) else {
                    return None;
                };
                let (lo, hi) = (self.number(lo)? + i64::from(*lo_open), self.number(hi)? - i64::from(*hi_open));
                let lo = lo.max(from);
                (hi.checked_sub(lo)? < 1_000_000).then(|| (lo..=hi).collect())
            }
            SetE::Diff(a, b) => {
                let out = self.range(b)?;
                Some(self.range(a)?.into_iter().filter(|v| !out.contains(v)).collect())
            }
            _ => None,
        }
    }

    fn compared(&self, a: &Expr, rel: Rel, b: &Expr) -> Option<S> {
        for (m, z) in [(a, b), (b, a)] {
            if let (Expr::Call(Func::Mod, v), Rel::Eq) = (m, rel) {
                let ([p, n], 0) = (v.as_slice(), self.number(z)?) else { return None };
                let n = self.number(n).filter(|n| (1..1 << 30).contains(n))?;
                let p = self.value(p)?;
                return Some(if let Some(t) = always(&p, n) { S::Known(t) } else { S::Zero(p, n) });
            }
        }
        Some(S::Compare(rel, self.value(a)?, self.value(b)?))
    }

    fn read(&mut self, f: &Formula) -> Option<S> {
        let not = |s: S| match s {
            S::Known(t) => S::Known(!t),
            s => S::Not(Box::new(s)),
        };
        Some(match f {
            Formula::True => S::Known(true),
            Formula::False => S::Known(false),
            Formula::Chain(Chain { exprs, rels, .. }) => {
                let v = rels.iter().enumerate().map(|(k, r)| self.compared(&exprs[k], *r, &exprs[k + 1])).collect::<Option<Vec<_>>>()?;
                both(v)
            }
            Formula::Ne(a, b) => not(self.compared(a, Rel::Eq, b)?),
            Formula::Not(a) => not(self.read(a)?),
            Formula::And(v) => both(v.iter().map(|g| self.read(g)).collect::<Option<Vec<_>>>()?),
            Formula::Or(v) => either(v.iter().map(|g| self.read(g)).collect::<Option<Vec<_>>>()?),
            Formula::Implies(a, b) => either(vec![not(self.read(a)?), self.read(b)?]),
            Formula::Iff(a, b) => S::Iff(Box::new(self.read(a)?), Box::new(self.read(b)?)),
            Formula::Quant { exists, var, range: Some(s), body } => {
                let values = self.range(s)?;
                self.bound.push(var.clone());
                let inner = self.read(body);
                self.bound.pop();
                match inner? {
                    // 範囲が空でなければ、どの値でも同じ
                    S::Known(t) if !values.is_empty() => S::Known(t),
                    inner => S::Quant(*exists, self.bound.len(), values, Box::new(inner)),
                }
            }
            _ => return None,
        })
    }
}

fn both(v: Vec<S>) -> S {
    if v.iter().any(|s| matches!(s, S::Known(false))) {
        return S::Known(false);
    }
    let mut left: Vec<S> = v.into_iter().filter(|s| !matches!(s, S::Known(_))).collect();
    match left.len() {
        0 => S::Known(true),
        1 => left.remove(0),
        _ => S::And(left),
    }
}

fn either(v: Vec<S>) -> S {
    if v.iter().any(|s| matches!(s, S::Known(true))) {
        return S::Known(true);
    }
    let mut left: Vec<S> = v.into_iter().filter(|s| !matches!(s, S::Known(_))).collect();
    match left.len() {
        0 => S::Known(false),
        1 => left.remove(0),
        _ => S::Or(left),
    }
}

/// 文字の（番号, 指数）の並びから、余りの係数へ
type Poly = BTreeMap<Vec<(usize, u32)>, i64>;

fn expanded(x: &X, n: i64) -> Option<Poly> {
    let sum = |mut a: Poly, b: Poly, sign: i64| {
        for (m, c) in b {
            let v = a.entry(m).or_insert(0);
            *v = (*v + sign * c).rem_euclid(n);
        }
        a.retain(|_, c| *c != 0);
        (a.len() <= TERMS).then_some(a)
    };
    let times = |a: &Poly, b: &Poly| {
        let mut out = Poly::new();
        for (p, c) in a {
            for (q, d) in b {
                let mut m = p.clone();
                for (v, k) in q {
                    match m.iter_mut().find(|f| f.0 == *v) {
                        Some(f) => f.1 += k,
                        None => m.push((*v, *k)),
                    }
                }
                m.sort_unstable();
                let v = out.entry(m).or_insert(0);
                *v = (*v + c * d) % n;
            }
            if out.len() > TERMS {
                return None;
            }
        }
        out.retain(|_, c| *c != 0);
        Some(out)
    };
    match x {
        X::Num(v) => sum(Poly::new(), BTreeMap::from([(Vec::new(), v.rem_euclid(n))]), 1),
        X::Var(k) => sum(Poly::new(), BTreeMap::from([(vec![(*k, 1)], 1 % n)]), 1),
        X::Add(a, b) => sum(expanded(a, n)?, expanded(b, n)?, 1),
        X::Sub(a, b) => sum(expanded(a, n)?, expanded(b, n)?, -1),
        X::Mul(a, b) => times(&expanded(a, n)?, &expanded(b, n)?),
        X::Pow(a, k) => {
            let base = expanded(a, n)?;
            if *k > 64 {
                return None;
            }
            let mut out = BTreeMap::from([(Vec::new(), 1 % n)]);
            for _ in 0..*k {
                out = times(&out, &base)?;
            }
            Some(out)
        }
    }
}

/// $P\equiv0\pmod n$ が、文字によらず真か偽か
fn always(p: &X, n: i64) -> Option<bool> {
    let p = expanded(p, n)?;
    match p.len() {
        0 => Some(true),
        1 if p.contains_key(&Vec::new()) => Some(false),
        _ => None,
    }
}

/// n で割った余り
fn residue(x: &X, at: &[i64], n: i64) -> i64 {
    match x {
        X::Num(v) => v.rem_euclid(n),
        X::Var(k) => at[*k].rem_euclid(n),
        X::Add(a, b) => (residue(a, at, n) + residue(b, at, n)) % n,
        X::Sub(a, b) => (residue(a, at, n) - residue(b, at, n)).rem_euclid(n),
        X::Mul(a, b) => residue(a, at, n) * residue(b, at, n) % n,
        X::Pow(a, k) => {
            let (mut base, mut k, mut out) = (residue(a, at, n), *k, 1 % n);
            while k > 0 {
                if k & 1 == 1 {
                    out = out * base % n;
                }
                base = base * base % n;
                k >>= 1;
            }
            out
        }
    }
}

/// 整数の値（桁があふれたら None）
fn exact(x: &X, at: &[i64]) -> Option<i128> {
    match x {
        X::Num(v) => Some(i128::from(*v)),
        X::Var(k) => Some(i128::from(at[*k])),
        X::Add(a, b) => exact(a, at)?.checked_add(exact(b, at)?),
        X::Sub(a, b) => exact(a, at)?.checked_sub(exact(b, at)?),
        X::Mul(a, b) => exact(a, at)?.checked_mul(exact(b, at)?),
        X::Pow(a, k) => exact(a, at)?.checked_pow(*k),
    }
}

struct Walk {
    at: Vec<i64>,
    left: u64,
}

impl Walk {
    /// 真偽と、∀ の反例・∃ の例（文字の番号と値）
    fn truth(&mut self, s: &S) -> Result<(bool, Vec<(usize, i64)>), Long> {
        let plain = |t: bool| Ok((t, Vec::new()));
        match s {
            S::Known(t) => plain(*t),
            S::Zero(p, n) => {
                self.step()?;
                plain(residue(p, &self.at, *n) == 0)
            }
            S::Compare(rel, a, b) => {
                self.step()?;
                let (a, b) = (exact(a, &self.at).ok_or(Long)?, exact(b, &self.at).ok_or(Long)?);
                plain(match rel {
                    Rel::Eq => a == b,
                    Rel::Lt => a < b,
                    Rel::Le => a <= b,
                    Rel::Gt => a > b,
                    Rel::Ge => a >= b,
                })
            }
            S::Not(a) => plain(!self.truth(a)?.0),
            S::And(v) => {
                for a in v {
                    let (t, shown) = self.truth(a)?;
                    if !t {
                        return Ok((false, shown));
                    }
                }
                plain(true)
            }
            S::Or(v) => {
                for a in v {
                    if self.truth(a)?.0 {
                        return plain(true);
                    }
                }
                plain(false)
            }
            S::Iff(a, b) => plain(self.truth(a)?.0 == self.truth(b)?.0),
            S::Quant(exists, k, values, body) => {
                for v in values {
                    self.at.truncate(*k);
                    self.at.push(*v);
                    let (t, mut shown) = self.truth(body)?;
                    if t == *exists {
                        shown.insert(0, (*k, *v));
                        return Ok((t, shown));
                    }
                }
                plain(!*exists)
            }
        }
    }

    fn step(&mut self) -> Result<(), Long> {
        self.left = self.left.checked_sub(1).ok_or(Long)?;
        Ok(())
    }
}

/// 真偽と、反例か例（名前と「= 値」）。受けない文・調べきれない文は None
pub(super) fn decide(f: &Formula, params: &Params) -> Option<(bool, Vec<(String, String)>)> {
    // 範囲の大きさは、書いた式の形だけで先に見る（ほとんどの文は、ここで外れる）
    let (mut names, mut size, mut at) = (Vec::new(), 1.0f64, f);
    let mut r = Reader { params, bound: Vec::new() };
    while let Formula::Quant { var, range: Some(s), body, .. } = at {
        size *= r.range(s)?.len() as f64;
        r.bound.push(var.clone());
        names.push(var.clone());
        at = body;
    }
    if names.is_empty() || size <= FEW {
        return None;
    }
    r.bound.clear();
    let s = r.read(f)?;
    if let S::Known(t) = s {
        return Some((t, Vec::new()));
    }
    let (t, shown) = Walk { at: Vec::new(), left: MOST }.truth(&s).ok()?;
    let shown = shown.into_iter().filter_map(|(k, v)| Some((names.get(k)?.clone(), format!("= {v}")))).collect();
    Some((t, shown))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn truth(text: &str) -> Option<(bool, Vec<(String, String)>)> {
        decide(&crate::parser::parse_formula(text, &[]).unwrap(), &Params::new())
    }

    /// 展開して 0 になる合同式は、組を調べずに真。違う式は、初めの反例
    #[test]
    fn identities_need_no_search() {
        let over = |n: i64, body: &str| ["a", "b", "c"].iter().map(|v| format!("@forall({v}∈(ℤ∩[0,{}])) ", n - 1)).collect::<String>() + body;
        assert_eq!(truth(&over(1000, "mod((a*b)*c-(a*(b*c)),1000)=0")), Some((true, Vec::new())));
        assert_eq!(truth(&over(100_003, "mod((a+b)^(3)-(a^(3)+3*a^(2)*b+3*a*b^(2)+b^(3)),100003)=0")), Some((true, Vec::new())));
        let at = |v: [i64; 3]| ["a", "b", "c"].iter().zip(v).map(|(n, v)| (n.to_string(), format!("= {v}"))).collect::<Vec<_>>();
        assert_eq!(truth(&over(1000, "mod((a-b)-c-(a-(b-c)),1000)=0")), Some((false, at([0, 0, 1]))));
    }

    /// 零因子: 素数の法なら無く、合成数の法ならある
    #[test]
    fn zero_divisors() {
        let none = |n: i64| truth(&format!("@forall(a∈(ℤ∩[0,{m}])) @forall(b∈(ℤ∩[0,{m}])) (mod(a*b,{n})=0⇒(a=0∨b=0))", m = n - 1)).map(|t| t.0);
        assert_eq!((none(997), none(1000)), (Some(true), Some(false)));
    }
}
