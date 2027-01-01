//! 文字の法 $n$・素数 $p$ で割った余りの、累乗・階乗・二項係数の文: $a^p\equiv a\pmod p$・$(p-1)!\equiv-1\pmod p$・
//! $(a+b)^p\equiv a^p+b^p\pmod p$・$\gcd(a,n)=1\Rightarrow a^{\varphi(n)+1}\equiv a\pmod n$・$p\mid ab\Rightarrow p\mid a\lor p\mid b$。
//!
//! # 真（[`Ring`]）
//!
//! 式を「文字の累乗の積」の和にし、指数（文字の多項式）を小さくして比べる:
//!
//! | 規則 | 条件 |
//! |---|---|
//! | $x^{(p-1)Q+r}\equiv x^r$ | $p$ は素数。$p\nmid x$ か、$Q\ge0$ かつ $r\ge1$ |
//! | $x^{\varphi(n)Q+r}\equiv x^r$ | $\gcd(x,n)=1$ |
//! | $(p-1)!\equiv-1$・$(p-2)!\equiv1$（ウィルソン） | $p$ は素数 |
//! | $\binom pk\equiv0$（$0<k<p$）・$\binom{p-1}k\equiv(-1)^k$ | $p$ は素数 |
//! | $\left(\frac xp\right)\equiv x^{\frac{p-1}2}$（オイラーの規準） | $p$ は奇素数 |
//!
//! 仮定の $x\equiv y$ は代入し、$p\mid xy$ は $p\nmid y$ のとき $p\mid x$ にする（ユークリッドの補題）。$-1$ の累乗の符号は、指数の偶奇を余りの類で全部調べる。
//!
//! # 偽（[`super::small_cases`]）
//!
//! 小さい数を順に入れて、仮定を全部満たし結論だけが成り立たない組。整数のまま計算するので、確かな反例

use std::collections::BTreeMap;

use crate::eval::Params;
use crate::exact::num::{as_int, rat_of_literal, Int, Rat};
use crate::functions::Func;
use crate::parser::{BinOp, Expr, Formula, Rel, SetE};
use crate::textbook::chance::poly::Poly;

/// 答えの注
pub(super) const WHY: &str = "素数・互いに素な数の累乗の余り（フェルマーの小定理・オイラーの定理・ウィルソンの定理）で、両辺を同じ形に直しました";
/// 指数の中の $\varphi(n)$ の仮の名前
const PHI: &str = "φ(法)";
/// 式の項の数・展開する累乗の上限
const TERMS: usize = 400;
const OPEN: i64 = 8;

/// 文字の動く範囲
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Ground {
    Whole,
    Natural,
    Prime,
}

/// 範囲の集合から
pub(super) fn ground(r: &SetE) -> Option<Ground> {
    match r {
        SetE::Numbers('ℤ') => Some(Ground::Whole),
        SetE::Numbers('ℕ') => Some(Ground::Natural),
        SetE::Named(n) if matches!(n.as_str(), "vec_P" | "bb_P") && crate::expand::set_def(n).is_none() => Some(Ground::Prime),
        _ => None,
    }
}

/// 「d は n を割り切る」・合同式の (d, n)。構文の作る形（`parser.rs` の `divides`）を、文字の法でも読む
pub(super) fn divides(f: &Formula) -> Option<(&Expr, &Expr)> {
    let residue = |f: &'_ Formula| -> bool { matches!(f, Formula::Chain(c) if c.rels == [Rel::Eq] && matches!(c.exprs.as_slice(), [Expr::Call(Func::Mod, v), Expr::Num(z)] if v.len() == 2 && *z == 0.0)) };
    fn parts(f: &Formula) -> Option<(&Expr, &Expr)> {
        let Formula::Chain(c) = f else { return None };
        let Expr::Call(_, v) = &c.exprs[0] else { return None };
        Some((&v[1], &v[0]))
    }
    match f {
        f if residue(f) => parts(f),
        Formula::And(v) => match v.as_slice() {
            // 数で割り切る mod(n, 6) = 0 ∧ 1 ≤ 6
            [m, Formula::Chain(c)] if residue(m) && c.rels == [Rel::Le] && c.exprs[0] == Expr::Num(1.0) => parts(m).filter(|(d, _)| c.exprs[1] == **d),
            [m, Formula::Ne(e, z)] if residue(m) && *z == Expr::Num(0.0) => parts(m).filter(|(d, _)| *d == e),
            _ => None,
        },
        Formula::Or(v) => match v.as_slice() {
            [a @ Formula::And(_), Formula::And(w)] if w.len() == 2 && w.iter().all(|g| matches!(g, Formula::Not(h) if matches!(&**h, Formula::Ne(_, z) if *z == Expr::Num(0.0)))) => divides(a),
            _ => None,
        },
        _ => None,
    }
}

/// 仮定から分かること
#[derive(Clone)]
struct Facts<'a> {
    params: &'a Params,
    ground: Vec<(String, Ground)>,
    /// 文字の下の端
    low: BTreeMap<String, i64>,
    /// 法と互いに素な式
    units: Vec<(Expr, Expr)>,
    /// 法で割り切れる式
    zeros: Vec<(Expr, Expr)>,
    /// 1 ≤ a < p と分かっている文字の組
    less: Vec<(String, String)>,
    /// 0 ≤ r < d と分かっている組
    rests: Vec<(Expr, Expr)>,
}

fn int(k: i64) -> Poly {
    Poly::num(Rat::from(k))
}

fn constant(p: &Poly) -> Option<Rat> {
    match p.0.len() {
        0 => Some(Rat::ZERO),
        1 => p.0.iter().next().filter(|(k, _)| k.is_empty()).map(|(_, c)| c.clone()),
        _ => None,
    }
}

fn small(r: &Rat) -> Option<i64> {
    i64::try_from(as_int(r)?).ok()
}

impl Facts<'_> {
    fn is(&self, n: &str, g: Ground) -> bool {
        self.ground.iter().any(|(m, k)| m == n && *k == g)
    }

    /// 指数・階乗の中の、文字の多項式。$\varphi(法)$ は [`PHI`]
    fn poly(&self, e: &Expr, modulus: &str) -> Option<Poly> {
        Some(match e {
            Expr::Num(v) => Poly::num(rat_of_literal(*v)?),
            Expr::Var(n) => match self.params.get(n) {
                Some(c) => Poly::num(rat_of_literal(c.re).filter(|_| c.im == 0.0)?),
                None => {
                    self.ground.iter().find(|(m, _)| m == n)?;
                    Poly::var(n)
                }
            },
            Expr::Neg(a) => self.poly(a, modulus)?.scale(&-Rat::ONE),
            Expr::Bin(op, a, b) => {
                let (x, y) = (self.poly(a, modulus)?, self.poly(b, modulus)?);
                match op {
                    BinOp::Add => x.add(&y),
                    BinOp::Sub => x.sub(&y),
                    BinOp::Mul => x.mul(&y)?,
                    BinOp::Div => x.scale(&(Rat::ONE / constant(&y).filter(|c| *c != Rat::ZERO)?)),
                    BinOp::Pow => {
                        let k = small(&constant(&y)?).filter(|k| (0..=6).contains(k))?;
                        let mut out = int(1);
                        for _ in 0..k {
                            out = out.mul(&x)?;
                        }
                        out
                    }
                }
            }
            Expr::Call(Func::Totient, v) => match v.as_slice() {
                [Expr::Var(n)] if self.is(n, Ground::Prime) => Poly::var(n).sub(&int(1)),
                [Expr::Var(n)] if n == modulus => Poly::var(PHI),
                _ => return None,
            },
            _ => return None,
        })
    }

    /// 下の端から、いつも k 以上と言えるか（文字を「下の端 ＋ 0 以上の数」に直して、係数の符号を見る）
    fn at_least(&self, p: &Poly, k: i64) -> bool {
        let low = |n: &str| if n == PHI { Some(1) } else { self.low.get(n).copied() };
        let shifted = p.put(&|n| Some(Poly::var(n).add(&int(low(n)?))));
        shifted.is_some_and(|q| p.letters().iter().all(|n| low(n).is_some()) && {
            let q = q.sub(&int(k));
            q.0.values().all(|c| *c >= Rat::ZERO)
        })
    }

    /// 奇数の素数か
    fn odd(&self, p: &str) -> bool {
        self.is(p, Ground::Prime) && self.low.get(p).is_some_and(|l| *l >= 3)
    }

    /// 文字の多項式の値の偶奇。いつも偶数なら Some(false)、いつも奇数なら Some(true)。変わるか、整数でない値があれば None
    fn parity(&self, p: &Poly) -> Option<bool> {
        let table = self.parities(p)?;
        table.iter().all(|b| *b == table[0]).then(|| table[0])
    }

    /// 余りの類ごとの偶奇（文字は名前の順）
    fn parities(&self, p: &Poly) -> Option<Vec<bool>> {
        let letters = p.letters();
        if letters.len() > 2 || letters.iter().any(|n| n == PHI) {
            return None;
        }
        // 分母が D なら、2D ずらしても偶奇は変わらない
        let mut d = Int::ONE;
        for c in p.0.values() {
            d = crate::exact::num::lcm(&d, &c.denominator().clone().into());
        }
        let period = 2 * i64::try_from(d).ok().filter(|d| *d <= 24)?;
        let values = |n: &str| -> Vec<i64> { (0..period).filter(|r| !self.odd(n) || r % 2 == 1).collect() };
        let pools: Vec<Vec<i64>> = letters.iter().map(|n| values(n)).collect();
        let mut out = Vec::new();
        for code in 0..pools.iter().map(Vec::len).product::<usize>() {
            let mut c = code;
            let at: Vec<i64> = pools.iter().map(|v| {
                let x = v[c % v.len()];
                c /= v.len();
                x
            }).collect();
            let v = as_int(&p.eval(&|n| letters.iter().position(|m| m == n).map(|k| Rat::from(at[k])))?)?;
            out.push(&v % Int::from(2) != Int::ZERO);
        }
        Some(out)
    }

    fn bound(&mut self, n: &str, k: i64) {
        let at = self.low.entry(n.to_string()).or_insert(k);
        *at = (*at).max(k);
        // 素数の下の端は、その次の素数まで
        if self.is(n, Ground::Prime) {
            let prime = |n: i64| n > 1 && (2..).take_while(|d| d * d <= n).all(|d| n % d != 0);
            if let Some(l) = self.low.get_mut(n).filter(|l| **l < 100_000) {
                *l = (*l..).find(|v| prime(*v)).unwrap_or(*l);
            }
        }
    }

    fn assume(&mut self, f: &Formula) {
        if let Some((m, e)) = divides(f) {
            self.zeros.push((e.clone(), m.clone()));
            // 積で割り切れれば、どの因数でも割り切れる
            if let Expr::Bin(BinOp::Mul, a, b) = m {
                // ka ≡ kb (mod km)、k ≥ 1 なら a ≡ b (mod m)
                for (k, m) in [(a, b), (b, a)] {
                    if matches!(&**k, Expr::Var(n) if self.low.get(n).is_some_and(|l| *l >= 1)) {
                        self.zeros.extend(without(e, k).map(|e| (e, (**m).clone())));
                    }
                }
            }
            let mut left = vec![m];
            while let Some(Expr::Bin(BinOp::Mul, a, b)) = left.pop() {
                for x in [&**a, &**b] {
                    self.zeros.push((e.clone(), x.clone()));
                    left.push(x);
                }
            }
            return;
        }
        match f {
            Formula::And(v) => v.iter().for_each(|g| self.assume(g)),
            Formula::Not(g) => {
                // n ≠ 1
                if let Formula::Chain(c) = &**g {
                    if let ([a, b], [Rel::Eq]) = (c.exprs.as_slice(), c.rels.as_slice()) {
                        self.assume(&Formula::Ne(a.clone(), b.clone()));
                    }
                }
                if let Some((m, e)) = divides(g) {
                    if matches!(m, Expr::Var(p) if self.is(p, Ground::Prime)) {
                        self.units.push((e.clone(), m.clone()));
                    }
                }
                if let Formula::Or(v) = &**g {
                    v.iter().for_each(|h| self.assume(&Formula::Not(Box::new(h.clone()))));
                }
            }
            Formula::Ne(Expr::Var(p), Expr::Num(v)) | Formula::Ne(Expr::Num(v), Expr::Var(p)) if self.low.get(p).is_some_and(|l| *l as f64 == *v) => self.bound(p, *v as i64 + 1),
            // 違う素数は互いに素
            Formula::Ne(Expr::Var(p), Expr::Var(q)) if self.is(p, Ground::Prime) && self.is(q, Ground::Prime) => {
                let (p, q) = (Expr::Var(p.clone()), Expr::Var(q.clone()));
                self.units.push((p.clone(), q.clone()));
                self.units.push((q, p));
            }
            // mod(a, p) ≠ 0
            Formula::Ne(Expr::Call(Func::Mod, v), z) if *z == Expr::Num(0.0) => {
                if matches!(&v[1], Expr::Var(p) if self.is(p, Ground::Prime)) {
                    self.units.push((v[0].clone(), v[1].clone()));
                }
            }
            Formula::Chain(c) => {
                // 0 ≤ r < d
                if let ([Expr::Num(z), r, d], [Rel::Le, Rel::Lt]) = (c.exprs.as_slice(), c.rels.as_slice()) {
                    if *z == 0.0 {
                        self.rests.push((r.clone(), d.clone()));
                    }
                }
                for (w, rel) in c.exprs.windows(2).zip(&c.rels) {
                    let (a, b) = (&w[0], &w[1]);
                    match (a, b, rel) {
                        (Expr::Call(Func::Gcd, v), Expr::Num(o), Rel::Eq) | (Expr::Num(o), Expr::Call(Func::Gcd, v), Rel::Eq) if *o == 1.0 && v.len() == 2 => {
                            self.units.push((v[0].clone(), v[1].clone()));
                            self.units.push((v[1].clone(), v[0].clone()));
                        }
                        (Expr::Var(n), Expr::Num(v), Rel::Gt) | (Expr::Num(v), Expr::Var(n), Rel::Lt) => self.bound(n, v.floor() as i64 + 1),
                        (Expr::Var(n), Expr::Num(v), Rel::Ge) | (Expr::Num(v), Expr::Var(n), Rel::Le) => self.bound(n, v.ceil() as i64),
                        // 1 ≤ a < p
                        (Expr::Var(a), Expr::Var(p), Rel::Lt) | (Expr::Var(p), Expr::Var(a), Rel::Gt) if self.is(p, Ground::Prime) => {
                            let natural = self.low.get(a).is_some_and(|l| *l >= 1) || c.exprs.windows(2).zip(&c.rels).any(|(w, r)| matches!((&w[0], &w[1], r), (Expr::Num(v), Expr::Var(b), Rel::Lt) if b == a && *v >= 0.0) || matches!((&w[0], &w[1], r), (Expr::Num(v), Expr::Var(b), Rel::Le) if b == a && *v >= 1.0));
                            if natural {
                                self.units.push((Expr::Var(a.clone()), Expr::Var(p.clone())));
                                self.less.push((a.clone(), p.clone()));
                            }
                        }
                        // 整数の等式は、どの法でも
                        (a, b, Rel::Eq) => self.zeros.push((crate::diff::sub(a.clone(), b.clone()), Expr::Num(0.0))),
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }
}

/// 文字の累乗の積と係数。文字の名前の順
type Term = (Vec<(String, Poly)>, Int);
type Sum = Vec<Term>;

/// 法 `n`（文字）で割った余りの計算
struct Ring<'a, 'b> {
    f: &'b Facts<'a>,
    n: String,
    prime: bool,
    /// 互いに素な文字・数
    units: Vec<String>,
    /// 仮定からの代入
    put: Vec<(String, Sum)>,
}

/// 符号の文字の頭（後ろに、文字の名前と偶奇の表）
const SIGN: char = '±';

impl<'a, 'b> Ring<'a, 'b> {
    fn new(f: &'b Facts<'a>, n: &str) -> Ring<'a, 'b> {
        let mut out = Ring { f, n: n.to_string(), prime: f.is(n, Ground::Prime), units: Vec::new(), put: Vec::new() };
        let same = |m: &Expr| matches!(m, Expr::Var(v) if v == n);
        for (e, _) in f.units.iter().filter(|(_, m)| same(m)) {
            // 積が互いに素なら、どの因数も
            if let Some([(bases, _)]) = out.read(e).as_deref() {
                let more: Vec<String> = bases.iter().filter(|b| f.at_least(&b.1, 1)).map(|b| b.0.clone()).collect();
                out.units.extend(more);
            }
        }
        for _ in 0..3 {
            for (e, _) in f.zeros.iter().filter(|(_, m)| same(m) || *m == Expr::Num(0.0)) {
                let Some(s) = out.read(e) else { continue };
                out.solve(s);
            }
        }
        out
    }

    /// $s\equiv0$ を、1 つの文字の代入に
    fn solve(&mut self, s: Sum) {
        // 1 つの積なら、素数の法では因数のどれかが 0
        if let [(bases, c)] = s.as_slice() {
            let left: Vec<&(String, Poly)> = bases.iter().filter(|b| !self.units.contains(&b.0)).collect();
            if self.prime && (*c == Int::ONE || *c == -Int::ONE || self.number_is_unit(c)) {
                if let [b] = left.as_slice() {
                    if self.f.at_least(&b.1, 1) && !b.0.starts_with(SIGN) && !b.0.starts_with(|c: char| c.is_ascii_digit()) {
                        let name = b.0.clone();
                        self.put.push((name, Vec::new()));
                    }
                }
            }
            return;
        }
        // ほかの項に出てこない、係数が ±1 の文字
        let one = int(1);
        for (k, (bases, c)) in s.iter().enumerate() {
            let [(x, e)] = bases.as_slice() else { continue };
            let letter = self.f.ground.iter().any(|(n, _)| n == x) && *x != self.n;
            let unit = *c == Int::ONE || *c == -Int::ONE;
            if !letter || !unit || *e != one || s.iter().enumerate().any(|(j, t)| j != k && t.0.iter().any(|b| b.0 == *x || b.1.letters().contains(x))) {
                continue;
            }
            let rest: Sum = s.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, (b, d))| (b.clone(), -d.clone() * c.clone())).collect();
            let unit = self.units.contains(x);
            if let ([(only, d)], true) = (rest.as_slice(), unit) {
                if *d == Int::ONE || *d == -Int::ONE {
                    self.units.extend(only.iter().map(|b| b.0.clone()));
                }
            }
            self.put.push((x.clone(), rest));
            return;
        }
    }

    /// 数 c が法と互いに素か（素数の法より小さい正の数。下の端から）
    fn number_is_unit(&self, c: &Int) -> bool {
        let c = c.clone().max(-c.clone());
        c == Int::ONE || self.prime && c > Int::ZERO && self.f.low.get(&self.n).is_some_and(|l| c < Int::from(*l)) || self.units.contains(&c.to_string())
    }

    fn unit(&self, base: &str) -> bool {
        self.units.iter().any(|u| u == base) || base.starts_with(SIGN) || base.parse::<i64>().is_ok_and(|v| self.number_is_unit(&Int::from(v)))
    }

    /// 指数を小さくする。変わらない形まで
    fn exponent(&self, e: &Poly, unit: bool) -> Option<Poly> {
        let f = self.f;
        let mut e = e.clone();
        if unit {
            // φ(n) の係数は整数（文字は整数）
            let whole = e.0.iter().filter(|(k, _)| k.contains_key(PHI)).all(|(_, c)| as_int(c).is_some());
            if whole {
                e.0.retain(|k, _| !k.contains_key(PHI));
            }
        }
        if !self.prime || !e.letters().contains(&self.n) {
            return Some(e);
        }
        let rest = e.put(&|n| (n == self.n).then(|| int(1)))?;
        // e = rest + (p − 1) Q。p^j − 1 = (p − 1)(1 + p + … + p^{j−1})
        let mut q = int(0);
        for (k, c) in &e.0 {
            let Some(j) = k.get(&self.n).copied() else { continue };
            let mut k = k.clone();
            k.remove(&self.n);
            let other = Poly(BTreeMap::from([(k, c.clone())]));
            let mut sum = int(0);
            for i in 0..j {
                let mut t = int(1);
                for _ in 0..i {
                    t = t.mul(&Poly::var(&self.n))?;
                }
                sum = sum.add(&t);
            }
            q = q.add(&other.mul(&sum)?);
        }
        let fine = unit || f.at_least(&rest, 1) && f.at_least(&q, 0);
        if !fine {
            return Some(e);
        }
        if q.0.values().all(|c| as_int(c).is_some()) {
            return Some(rest);
        }
        // 半分の (p − 1)/2 が残る
        let twice = q.scale(&Rat::from(2));
        if !f.odd(&self.n) {
            return Some(e);
        }
        Some(match f.parity(&twice) {
            Some(false) => rest,
            Some(true) => rest.add(&Poly::var(&self.n).sub(&int(1)).scale(&(Rat::ONE / Rat::from(2)))),
            None => e,
        })
    }

    /// −1 の累乗
    fn sign(&self, e: &Poly) -> Option<Term> {
        // 法が 2 なら符号は関係ないので、素数の法の文字は奇数としてよい（そのときだけ、指数は整数の係数）
        let table = if let Some(t) = self.f.parities(e) { t } else { return None };
        if table.iter().all(|b| !b) {
            return Some((Vec::new(), Int::ONE));
        }
        if table.iter().all(|b| *b) {
            return Some((Vec::new(), -Int::ONE));
        }
        if self.prime && e.0.values().all(|c| as_int(c).is_some()) {
            // p を奇数にしたときの偶奇
            let odd = e.put(&|n| (n == self.n).then(|| int(1)))?;
            if odd != *e {
                return self.sign(&odd);
            }
        }
        let text: String = table.iter().map(|b| if *b { '-' } else { '+' }).collect();
        Some((vec![(format!("{SIGN}{}:{text}", e.letters().join(",")), int(1))], Int::ONE))
    }

    /// 同じ文字をまとめ、指数を小さくする
    fn neat(&self, t: Term) -> Option<Term> {
        let (mut bases, c): Term = (Vec::new(), t.1);
        for (b, e) in t.0 {
            match bases.iter_mut().find(|x| x.0 == b) {
                Some(x) if !b.starts_with(SIGN) => x.1 = x.1.add(&e),
                // 符号は 2 回で消える
                Some(_) => bases.retain(|x| x.0 != b),
                None => bases.push((b, e)),
            }
        }
        let mut out = Vec::new();
        for (b, e) in bases {
            let e = if b.starts_with(SIGN) { e } else { self.exponent(&e, self.unit(&b))? };
            if !e.is_zero() {
                out.push((b, e));
            }
        }
        out.sort_by(|a, b| a.0.cmp(&b.0));
        Some((out, c))
    }

    fn gather(&self, v: impl IntoIterator<Item = Term>) -> Option<Sum> {
        let mut out: Sum = Vec::new();
        for t in v {
            let t = self.neat(t)?;
            match out.iter_mut().find(|x| x.0 == t.0) {
                Some(x) => x.1 += t.1,
                None => out.push(t),
            }
            if out.len() > TERMS {
                return None;
            }
        }
        out.retain(|t| t.1 != Int::ZERO);
        Some(out)
    }

    fn times(&self, a: &Sum, b: &Sum) -> Option<Sum> {
        self.gather(a.iter().flat_map(|x| b.iter().map(move |y| (x.0.iter().chain(&y.0).cloned().collect(), x.1.clone() * y.1.clone()))))
    }

    fn power(&self, b: &Sum, e: &Poly) -> Option<Sum> {
        if b.is_empty() {
            return self.f.at_least(e, 1).then(Vec::new);
        }
        if let [(bases, c)] = b.as_slice() {
            let mut out: Term = (Vec::new(), Int::ONE);
            let size = c.clone().max(-c.clone());
            if *c < Int::ZERO {
                let s = self.sign(e)?;
                out.0.extend(s.0);
                out.1 = s.1;
            }
            let plain = constant(e).and_then(|k| small(&k));
            if size != Int::ONE {
                match plain.filter(|k| (0..=64).contains(k)) {
                    Some(k) => out.1 *= size.pow(k as usize),
                    None => out.0.push((size.to_string(), e.clone())),
                }
            }
            for (b, k) in bases {
                // 符号の文字の累乗は、偶奇だけ
                if b.starts_with(SIGN) {
                    if self.f.parity(e)? {
                        out.0.push((b.clone(), int(1)));
                    }
                } else {
                    out.0.push((b.clone(), k.mul(e)?));
                }
            }
            return self.gather([out]);
        }
        // 和の累乗: 整数の値の 1 つとして指数を小さくしてから、開く
        let k = small(&constant(&self.exponent(e, false)?)?).filter(|k| (0..=OPEN).contains(k))?;
        let mut out: Sum = vec![(Vec::new(), Int::ONE)];
        for _ in 0..k {
            out = self.times(&out, b)?;
        }
        Some(out)
    }

    /// 代入した式の中の文字に、後から決まった代入も入れる
    fn settled(&self, s: &Sum, depth: usize) -> Option<Sum> {
        let moved = |b: &(String, Poly)| self.put.iter().find(|(m, _)| *m == b.0).map(|(_, s)| s);
        if depth == 0 || !s.iter().any(|t| t.0.iter().any(|b| moved(b).is_some())) {
            return self.gather(s.iter().cloned());
        }
        let mut out: Sum = Vec::new();
        for (bases, c) in s {
            let mut t: Sum = vec![(Vec::new(), c.clone())];
            for b in bases {
                let v = match moved(b) {
                    Some(s) => self.power(&self.settled(s, depth - 1)?, &b.1)?,
                    None => vec![(vec![b.clone()], Int::ONE)],
                };
                t = self.times(&t, &v)?;
            }
            out = self.gather(out.into_iter().chain(t))?;
        }
        Some(out)
    }

    fn number(k: i64) -> Sum {
        if k == 0 { Vec::new() } else { vec![(Vec::new(), Int::from(k))] }
    }

    fn read(&self, e: &Expr) -> Option<Sum> {
        let p = || Poly::var(&self.n);
        Some(match e {
            Expr::Num(v) if v.fract() == 0.0 && v.abs() < 1e15 => Self::number(*v as i64),
            Expr::Var(n) if *n == self.n => Vec::new(),
            Expr::Var(n) => match self.f.params.get(n) {
                Some(c) => Self::number(Some(c.re).filter(|v| c.im == 0.0 && v.fract() == 0.0 && v.abs() < 1e15)? as i64),
                None => match self.put.iter().find(|(m, _)| m == n) {
                    Some((_, s)) => self.settled(s, 8)?,
                    None => {
                        self.f.ground.iter().find(|(m, _)| m == n)?;
                        vec![(vec![(n.clone(), int(1))], Int::ONE)]
                    }
                },
            },
            Expr::Neg(a) => self.read(a)?.into_iter().map(|(b, c)| (b, -c)).collect(),
            Expr::Bin(BinOp::Add, a, b) => self.gather(self.read(a)?.into_iter().chain(self.read(b)?))?,
            Expr::Bin(BinOp::Sub, a, b) => self.gather(self.read(a)?.into_iter().chain(self.read(b)?.into_iter().map(|(b, c)| (b, -c))))?,
            Expr::Bin(BinOp::Mul, a, b) => self.times(&self.read(a)?, &self.read(b)?)?,
            Expr::Bin(BinOp::Pow, a, k) => {
                let k = self.f.poly(k, &self.n)?;
                let a = self.read(a)?;
                // 整数の累乗だけ（負の指数は、互いに素な底の逆元）
                let unit = matches!(a.as_slice(), [(b, c)] if (*c == Int::ONE || *c == -Int::ONE || self.number_is_unit(c)) && b.iter().all(|b| self.unit(&b.0)));
                if !unit && !self.f.at_least(&k, 0) {
                    return None;
                }
                self.power(&a, &k)?
            }
            Expr::Call(Func::Mod, v) if v.len() == 2 && matches!(&v[1], Expr::Var(n) if *n == self.n) => self.read(&v[0])?,
            // k! = Γ(k + 1)
            Expr::Call(Func::Gamma, v) if v.len() == 1 => {
                let k = self.f.poly(&v[0], &self.n)?.sub(&int(1));
                if let Some(k) = constant(&k) {
                    let k = small(&k).filter(|k| (0..=15).contains(k))?;
                    return Some(Self::number((1..=k).product()));
                }
                let gap = constant(&p().sub(&k)).and_then(|c| small(&c));
                match gap {
                    Some(1) if self.prime => Self::number(-1),
                    Some(2) if self.prime => Self::number(1),
                    Some(g) if g <= 0 => Vec::new(),
                    _ => return None,
                }
            }
            Expr::Call(Func::NCr, v) if v.len() == 2 && self.prime => {
                let (n, k) = (self.f.poly(&v[0], &self.n)?, self.f.poly(&v[1], &self.n)?);
                let below = matches!(&v[1], Expr::Var(k) if self.f.less.iter().any(|(a, p)| a == k && *p == self.n));
                let inside = |lo: i64| below || self.f.at_least(&k, lo) && self.f.at_least(&p().sub(&k), 1);
                if n == p() && inside(1) {
                    Vec::new()
                } else if n == p().sub(&int(1)) && inside(0) {
                    self.power(&Self::number(-1), &k)?
                } else if n == p().scale(&Rat::from(2)) && k == p() {
                    Self::number(2)
                } else {
                    return None;
                }
            }
            Expr::Call(Func::LegendreSymbol, v) if v.len() == 2 && matches!(&v[1], Expr::Var(n) if *n == self.n) && self.f.odd(&self.n) => {
                let half = p().sub(&int(1)).scale(&(Rat::ONE / Rat::from(2)));
                let a = self.read(&v[0])?;
                if a == Self::number(2) {
                    // 第 2 補充法則
                    let k = p().mul(&p())?.sub(&int(1)).scale(&(Rat::ONE / Rat::from(8)));
                    return self.power(&Self::number(-1), &k);
                }
                self.power(&a, &half)?
            }
            _ => return None,
        })
    }

    fn zero(&self, e: &Expr) -> bool {
        self.read(e).is_some_and(|s| self.vanishes(&s))
    }

    /// 0 か、0 と分かっている式の整数倍か
    fn vanishes(&self, s: &Sum) -> bool {
        if s.is_empty() {
            return true;
        }
        let same = |m: &Expr| matches!(m, Expr::Var(v) if *v == self.n) || *m == Expr::Num(0.0);
        self.f.zeros.iter().filter(|(_, m)| same(m)).any(|(e, _)| {
            let Some(z) = self.read(e).filter(|z| !z.is_empty() && z.len() == s.len()) else { return false };
            let Some(first) = s.iter().find(|t| t.0 == z[0].0) else { return false };
            if &first.1 % &z[0].1 != Int::ZERO {
                return false;
            }
            let k = &first.1 / &z[0].1;
            z.iter().all(|t| s.iter().any(|u| u.0 == t.0 && u.1 == t.1.clone() * k.clone()))
        })
    }

    /// 法と互いに素か
    fn coprime(&self, e: &Expr) -> bool {
        self.read(e).is_some_and(|s| matches!(s.as_slice(), [(b, c)] if self.number_is_unit(c) && b.iter().all(|b| self.unit(&b.0))))
    }
}

/// 値が −1・0・1 のどれかの式（ルジャンドルの記号と −1 の累乗の積）か
fn signed(e: &Expr) -> bool {
    match e {
        Expr::Num(v) => matches!(v.abs(), 0.0 | 1.0),
        Expr::Neg(a) => signed(a),
        Expr::Bin(BinOp::Mul, a, b) => signed(a) && signed(b),
        Expr::Bin(BinOp::Pow, a, _) => signed(a),
        Expr::Call(Func::LegendreSymbol, _) => true,
        _ => false,
    }
}

/// $e$ が、整数の文字 $a,b$ の整数倍の和か（どの項にも $a$ か $b$ がある、整数の係数の多項式）
fn combination(e: &Expr, a: &Expr, b: &Expr, f: &Facts) -> bool {
    let (Expr::Var(a), Expr::Var(b)) = (a, b) else { return false };
    f.poly(e, "").is_some_and(|p| p.0.iter().all(|(k, c)| as_int(c).is_some() && (k.contains_key(a) || k.contains_key(b))))
}

/// 互いに素な $a,b$ の 1 次式 $u=\alpha a+\beta b$・$v=\gamma a+\delta b$ の $\alpha\delta-\beta\gamma$。$\gcd(u,v)$ は、これに $a$・$b$ を掛けた数を
/// 割り切るので、これ自身を割り切る
fn determinant(u: &Expr, v: &Expr, f: &Facts) -> Option<i64> {
    let (u, v) = (f.poly(u, "")?, f.poly(v, "")?);
    f.units.iter().find_map(|(a, b)| {
        let (Expr::Var(a), Expr::Var(b)) = (a, b) else { return None };
        let linear = |p: &Poly| -> Option<(i64, i64)> {
            let mut out = (0, 0);
            for (k, c) in &p.0 {
                let (n, e) = k.iter().next().filter(|_| k.len() == 1)?;
                let c = small(c).filter(|_| *e == 1)?;
                if n == a { out.0 = c } else if n == b { out.1 = c } else { return None }
            }
            Some(out)
        };
        let ((p, q), (r, s)) = (linear(&u)?, linear(&v)?);
        Some(p.checked_mul(s)? - q.checked_mul(r)?)
    })
}

/// 共通の素因数があるとした、仮の素数の名前
const COMMON: &str = "℘";

/// $\gcd(u,v)=1$: $u$ と $v$ を割り切る素数があるとすると、仮定の「互いに素」に反するか
fn no_common_prime(u: &Expr, v: &Expr, f: &Facts) -> bool {
    let mut f = f.clone();
    f.ground.push((COMMON.into(), Ground::Prime));
    f.bound(COMMON, 2);
    let p = Expr::Var(COMMON.into());
    f.zeros.push((u.clone(), p.clone()));
    f.zeros.push((v.clone(), p));
    impossible(&f, 5)
}

fn impossible(f: &Facts, depth: usize) -> bool {
    let p = Expr::Var(COMMON.into());
    // ℘ ∣ m、m ∣ e なら ℘ ∣ e
    let mut more = f.clone();
    more.zeros.extend({
        let ring = Ring::new(f, COMMON);
        let under = |m: &Expr| ring.zero(m) || matches!(m, Expr::Call(Func::Gcd, v) if v.iter().all(|e| ring.zero(e)));
        f.zeros.iter().filter(|(e, m)| *m != p && *m != Expr::Num(0.0) && under(m) && !ring.zero(e)).map(|(e, _)| (e.clone(), p.clone())).collect::<Vec<_>>()
    });
    let f = &more;
    let ring = Ring::new(f, COMMON);
    if f.units.iter().any(|(a, b)| *a != p && *b != p && ring.zero(a) && ring.zero(b)) {
        return true;
    }
    if depth == 0 {
        return false;
    }
    for (e, _) in f.zeros.iter().filter(|(_, m)| *m == p) {
        let Some(s) = ring.read(e) else { continue };
        let [(bases, c)] = s.as_slice() else { continue };
        // 割り切れない数が割り切れることになる
        if *c != Int::ONE && *c != -Int::ONE {
            continue;
        }
        if bases.is_empty() {
            return true;
        }
        if !bases.iter().all(|b| f.ground.iter().any(|(n, _)| *n == b.0) && f.at_least(&b.1, 1)) {
            continue;
        }
        // 素数が積を割り切れば、どれかの因数を割り切る
        return bases.iter().all(|b| {
            let mut f = f.clone();
            f.zeros.push((Expr::Var(b.0.clone()), p.clone()));
            impossible(&f, depth - 1)
        });
    }
    false
}

/// 因数 $k$ を 1 つ除いた式（書いてある形のまま。無ければ None）
fn without(e: &Expr, k: &Expr) -> Option<Expr> {
    match e {
        Expr::Num(v) if *v == 0.0 => Some(e.clone()),
        Expr::Neg(a) => Some(Expr::Neg(Box::new(without(a, k)?))),
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => Some(Expr::Bin(*op, Box::new(without(a, k)?), Box::new(without(b, k)?))),
        Expr::Bin(BinOp::Mul, a, b) => {
            if **a == *k {
                return Some((**b).clone());
            }
            if **b == *k {
                return Some((**a).clone());
            }
            without(a, k).map(|a| crate::diff::mul(a, (**b).clone())).or_else(|| without(b, k).map(|b| crate::diff::mul((**a).clone(), b)))
        }
        _ => None,
    }
}

/// $m$ が $e$ を割り切ると示せるか
fn divisible(m: &Expr, e: &Expr, f: &Facts) -> bool {
    {
        match m {
            // 互いに素な 2 つの法・両辺に共通の因数
            Expr::Bin(BinOp::Mul, a, b) => {
                f.units.iter().any(|(x, y)| *x == **a && *y == **b) && divisible(a, e, f) && divisible(b, e, f) || [(a, b), (b, a)].iter().any(|(k, m)| without(e, k).is_some_and(|e| divisible(m, &e, f)))
            }
            // n/gcd(n, k) ∣ n
            Expr::Bin(BinOp::Div, n, d) if **n == *e && matches!(&**d, Expr::Call(Func::Gcd, v) if v.contains(n)) => true,
            Expr::Call(Func::Gcd, v) if matches!(e, Expr::Call(Func::Lcm, w) if v.iter().any(|x| w.contains(x))) => true,
            Expr::Var(n) => Ring::new(f, n).zero(e) || matches!(e, Expr::Call(Func::Lcm, v) if v.contains(m)),
            Expr::Num(v) if *v == 1.0 => true,
            // 最小公倍数が割り切るのは、両方が割り切るとき
            Expr::Call(Func::Lcm, v) if v.len() == 2 => v.iter().all(|m| match m {
                Expr::Var(n) => Ring::new(f, n).zero(e),
                _ => false,
            }),
            Expr::Call(Func::Gcd, v) if v.len() == 2 => combination(e, &v[0], &v[1], f) || matches!(e, Expr::Num(k) if determinant(&v[0], &v[1], f).is_some_and(|d| d != 0 && k.fract() == 0.0 && *k as i64 % d == 0)) || f.units.iter().any(|(a, b)| *a == v[0] && *b == v[1]) || no_common_prime(&v[0], &v[1], f),
            _ => false,
        }
    }
}

fn prove(g: &Formula, f: &Facts) -> bool {
    if let Some((m, e)) = divides(g) {
        return divisible(m, e, f);
    }
    match g {
        Formula::And(v) => !v.is_empty() && v.iter().all(|g| prove(g, f)),
        Formula::Implies(a, b) => {
            let cases: Vec<&Formula> = match &**a {
                Formula::Or(v) if divides(a).is_none() => v.iter().collect(),
                a => vec![a],
            };
            cases.iter().all(|a| {
                let mut f = f.clone();
                // gcd(a, b) = d なら a = d a′、b = d b′、gcd(a′, b′) = 1
                if let Some((x, y, d)) = common(a) {
                    let next = |x: &str| format!("{x}′");
                    let turned = b.rewrite_exprs(&|e| Some(e.rewrite(&|t| match t {
                        Expr::Bin(BinOp::Div, t, by) if **by == Expr::Var(d.clone()) => match &**t {
                            Expr::Var(n) if *n == x || *n == y => Some(Expr::Var(next(n))),
                            _ => None,
                        },
                        Expr::Var(n) if *n == x || *n == y => Some(crate::diff::mul(Expr::Var(d.clone()), Expr::Var(next(n)))),
                        _ => None,
                    })));
                    [&x, &y].iter().for_each(|n| f.ground.push((next(n), Ground::Whole)));
                    let (p, q) = (Expr::Var(next(&x)), Expr::Var(next(&y)));
                    f.units.push((p.clone(), q.clone()));
                    f.units.push((q, p));
                    return prove(&turned, &f);
                }
                f.assume(a);
                prove(b, &f)
            })
        }
        Formula::Iff(a, b) => [(a, b), (b, a)].iter().all(|(a, b)| prove(&Formula::Implies((*a).clone(), (*b).clone()), f)),
        Formula::Or(v) => {
            // ほかが全部成り立たないとして、どれか 1 つ
            let others = (0..v.len()).any(|k| {
                let mut f = f.clone();
                v.iter().enumerate().filter(|(j, _)| *j != k).for_each(|(_, g)| f.assume(&Formula::Not(Box::new(g.clone()))));
                prove(&v[k], &f)
            });
            // 素数の法で、差の積が 0
            others || {
                let parts: Option<Vec<(&Expr, &Expr)>> = v.iter().map(divides).collect();
                parts.is_some_and(|p| match p.first() {
                    Some((Expr::Var(n), _)) if f.is(n, Ground::Prime) && p.iter().all(|q| q.0 == p[0].0) => {
                        let ring = Ring::new(f, n);
                        let all: Option<Vec<Sum>> = p.iter().map(|q| ring.read(q.1)).collect();
                        all.and_then(|v| v.iter().try_fold(Ring::number(1), |a, b| ring.times(&a, b))).is_some_and(|s| ring.vanishes(&s))
                    }
                    _ => false,
                })
            }
        }
        Formula::Not(h) => divides(h).is_some_and(|(m, e)| matches!(m, Expr::Var(n) if f.is(n, Ground::Prime) && Ring::new(f, n).coprime(e))),
        Formula::Ne(Expr::Call(Func::Mod, v), z) if *z == Expr::Num(0.0) => matches!(&v[1], Expr::Var(n) if f.is(n, Ground::Prime) && Ring::new(f, n).coprime(&v[0])),
        Formula::Chain(c) if c.rels.iter().all(|r| *r == Rel::Eq) => c.exprs.windows(2).all(|w| equal(&w[0], &w[1], f)),
        // 正の数の約数は、その数以下
        Formula::Chain(c) => match (c.exprs.as_slice(), c.rels.as_slice()) {
            ([d, n], [Rel::Le]) | ([n, d], [Rel::Ge]) => part_of(d, n, f),
            _ => false,
        },
        _ => false,
    }
}

/// 正の文字 $n$ と、その正の約数 $d$（文字か、最大公約数）か。$n$ が最小公倍数なら、$d$ はその片方
fn part_of(d: &Expr, n: &Expr, f: &Facts) -> bool {
    let positive = |e: &Expr| matches!(e, Expr::Var(n) if f.low.get(n).is_some_and(|l| *l >= 1));
    match (d, n) {
        (Expr::Var(m), Expr::Var(_)) => positive(n) && Ring::new(f, m).zero(n),
        (Expr::Call(Func::Gcd, v), Expr::Var(_)) => positive(n) && v.contains(n),
        (Expr::Var(_), Expr::Call(Func::Lcm, v)) => v.iter().all(positive) && v.contains(d),
        (Expr::Call(Func::Gcd, v), Expr::Call(Func::Lcm, w)) => v.iter().chain(w).all(positive) && v.iter().any(|x| w.contains(x)),
        // 約数は 1 から n まで、約数の和は n 自身を含む
        (Expr::Call(Func::DivisorSigma, v), Expr::Var(_)) => v[0] == Expr::Num(0.0) && v[1] == *n && positive(n),
        (Expr::Var(_), Expr::Call(Func::DivisorSigma, v)) => v[0] == Expr::Num(1.0) && v[1] == *d && positive(d),
        _ => false,
    }
}

/// 数だけの等式と、自然数の文字 $=0$ を真偽にして、「かつ・または・でない」を短くした文
fn settled(f: &Formula, facts: &Facts) -> Formula {
    let natural = |e: &Expr| matches!(e, Expr::Var(n) if facts.low.get(n).is_some_and(|l| *l >= 1));
    if divides(f).is_some() {
        return f.clone();
    }
    match f {
        Formula::Chain(c) => match (c.exprs.as_slice(), c.rels.as_slice()) {
            ([Expr::Num(a), Expr::Num(b)], [Rel::Eq]) => if a == b { Formula::True } else { Formula::False },
            ([a, Expr::Num(0.0)] | [Expr::Num(0.0), a], [Rel::Eq]) if natural(a) => Formula::False,
            _ => f.clone(),
        },
        Formula::Not(a) => match settled(a, facts) {
            Formula::True => Formula::False,
            Formula::False => Formula::True,
            a => Formula::Not(Box::new(a)),
        },
        Formula::And(v) | Formula::Or(v) => {
            let all = matches!(f, Formula::And(_));
            let (stop, skip) = if all { (Formula::False, Formula::True) } else { (Formula::True, Formula::False) };
            let mut v: Vec<Formula> = v.iter().map(|g| settled(g, facts)).collect();
            if v.contains(&stop) {
                return stop;
            }
            v.retain(|g| *g != skip);
            match v.len() {
                0 => skip,
                1 => v.remove(0),
                _ => if all { Formula::And(v) } else { Formula::Or(v) },
            }
        }
        Formula::Implies(a, b) => Formula::Implies(Box::new(settled(a, facts)), Box::new(settled(b, facts))),
        Formula::Iff(a, b) => Formula::Iff(Box::new(settled(a, facts)), Box::new(settled(b, facts))),
        f => f.clone(),
    }
}

/// 条件 $\gcd(a,b)=d$（どれも違う文字）
fn common(f: &Formula) -> Option<(String, String, String)> {
    let Formula::Chain(c) = f else { return None };
    let ([p, q], [Rel::Eq]) = (c.exprs.as_slice(), c.rels.as_slice()) else { return None };
    let ((Expr::Call(Func::Gcd, v), Expr::Var(d)) | (Expr::Var(d), Expr::Call(Func::Gcd, v))) = (p, q) else { return None };
    match v.as_slice() {
        [Expr::Var(a), Expr::Var(b)] if a != b && a != d && b != d => Some((a.clone(), b.clone(), d.clone())),
        _ => None,
    }
}

fn equal(a: &Expr, b: &Expr, f: &Facts) -> bool {
    for (g, o) in [(a, b), (b, a)] {
        // gcd(x, p) = 1
        if let (Expr::Call(Func::Gcd, v), Expr::Num(1.0)) = (g, o) {
            return (0..2).any(|k| matches!(&v[k], Expr::Var(n) if Ring::new(f, n).coprime(&v[1 - k]))) || determinant(&v[0], &v[1], f).is_some_and(|d| d.abs() == 1) || no_common_prime(&v[0], &v[1], f);
        }
        // m ∣ n なら gcd(m, n) = m、lcm(m, n) = n
        if let (Expr::Call(w @ (Func::Gcd | Func::Lcm), v), Expr::Var(n)) = (g, o) {
            let positive = |e: &Expr| matches!(e, Expr::Var(n) if f.low.get(n).is_some_and(|l| *l >= 1));
            if let Some(k) = (0..v.len()).find(|k| v.len() == 2 && v[*k] == *o) {
                let other = &v[1 - k];
                return v.iter().all(positive) && match (w, other) {
                    (Func::Gcd, other) => Ring::new(f, n).zero(other),
                    (_, Expr::Var(m)) => Ring::new(f, m).zero(o),
                    _ => false,
                };
            }
        }
        // 素数 p の約数 d ≥ 2 は p
        if let (Expr::Var(d), Expr::Var(p)) = (g, o) {
            if f.is(p, Ground::Prime) && f.low.get(d).is_some_and(|l| *l >= 2) && f.zeros.iter().any(|(e, m)| e == o && m == g) {
                return true;
            }
        }
        // 自然数 c = 1: c を割り切る素数が無い
        if let (Expr::Var(n), Expr::Num(1.0)) = (g, o) {
            return f.low.get(n).is_some_and(|l| *l >= 1) && !f.is(n, Ground::Prime) && no_common_prime(g, g, f);
        }
        // n = qd + r、0 ≤ r < d なら n mod d = r
        if let Expr::Call(Func::Mod, v) = g {
            if f.rests.iter().any(|(r, d)| r == o && *d == v[1]) {
                return matches!(&v[1], Expr::Var(n) if Ring::new(f, n).zero(&crate::diff::sub(v[0].clone(), o.clone())));
            }
        }
        // 余りの値 a^p mod p = a mod p
        if let (Expr::Call(Func::Mod, v), Expr::Call(Func::Mod, w)) = (g, o) {
            if v[1] != w[1] {
                return false;
            }
            return matches!(&v[1], Expr::Var(n) if f.low.get(n).is_some_and(|l| *l >= 1) && Ring::new(f, n).zero(&crate::diff::sub(v[0].clone(), w[0].clone())));
        }
    }
    // −1・0・1 のどれかどうしなら、奇素数の法で比べてよい
    if !signed(a) || !signed(b) {
        return false;
    }
    let mut bottoms: Vec<String> = Vec::new();
    for e in [a, b] {
        e.rewrite(&|_| None);
        primes_of(e, &mut bottoms);
    }
    match bottoms.as_slice() {
        [p] if f.odd(p) => Ring::new(f, p).zero(&crate::diff::sub(a.clone(), b.clone())),
        [p, q] if f.odd(p) && f.odd(q) => reciprocal(a, b, p, q, f),
        _ => false,
    }
}

/// ルジャンドルの記号の下の文字
fn primes_of(e: &Expr, out: &mut Vec<String>) {
    match e {
        Expr::Call(Func::LegendreSymbol, v) => match v.get(1) {
            Some(Expr::Var(p)) if !out.contains(p) => out.push(p.clone()),
            Some(Expr::Var(_)) => {}
            _ => out.extend(["?".to_string(), "?".to_string(), "?".to_string()]),
        },
        Expr::Neg(a) => primes_of(a, out),
        Expr::Bin(_, a, b) => [a, b].into_iter().for_each(|e| primes_of(e, out)),
        _ => {}
    }
}

/// 平方剰余の相互法則: $\left(\frac qp\right)\left(\frac pq\right)=(-1)^{\frac{p-1}2\cdot\frac{q-1}2}$（$p\ne q$ は奇素数）
fn reciprocal(a: &Expr, b: &Expr, p: &str, q: &str, f: &Facts) -> bool {
    /// 記号の個数（(p/q)・(q/p)）と、−1 の指数
    fn read(e: &Expr, p: &str, q: &str, f: &Facts) -> Option<(i64, i64, Poly)> {
        let var = |e: &Expr, n: &str| matches!(e, Expr::Var(v) if v == n);
        Some(match e {
            Expr::Num(v) if *v == 1.0 => (0, 0, int(0)),
            Expr::Num(v) if *v == -1.0 => (0, 0, int(1)),
            Expr::Neg(a) => {
                let (x, y, s) = read(a, p, q, f)?;
                (x, y, s.add(&int(1)))
            }
            Expr::Bin(BinOp::Mul, a, b) => {
                let ((x, y, s), (u, v, t)) = (read(a, p, q, f)?, read(b, p, q, f)?);
                (x + u, y + v, s.add(&t))
            }
            Expr::Bin(BinOp::Pow, a, k) => {
                let (0, 0, s) = read(a, p, q, f)? else { return None };
                (0, 0, s.mul(&f.poly(k, "")?)?)
            }
            Expr::Call(Func::LegendreSymbol, v) if var(&v[0], p) && var(&v[1], q) => (1, 0, int(0)),
            Expr::Call(Func::LegendreSymbol, v) if var(&v[0], q) && var(&v[1], p) => (0, 1, int(0)),
            _ => return None,
        })
    }
    // 違う素数という条件が要る
    let apart = [(p, q), (q, p)].iter().any(|(a, b)| f.units.iter().any(|(x, y)| matches!((x, y), (Expr::Var(x), Expr::Var(y)) if x == a && y == b)));
    let (Some((x, y, s)), Some((u, v, t))) = (read(a, p, q, f), read(b, p, q, f)) else { return false };
    if !apart && (x + y + u + v) % 2 != 0 || !apart {
        return false;
    }
    // (q/p) = (p/q)·(−1)^{…}
    let half = |n: &str| Poly::var(n).sub(&int(1)).scale(&(Rat::ONE / Rat::from(2)));
    let Some(turn) = half(p).mul(&half(q)) else { return false };
    let sign = s.add(&t).add(&turn.scale(&Rat::from(y + v)));
    (x + y + u + v) % 2 == 0 && f.parity(&sign) == Some(false)
}

/// この道で読む文か: 整数・素数の ∀ の中の、文字の法の累乗・階乗・素数の整除など
fn concerned(f: &Formula) -> bool {
    let mut body = f;
    while let Formula::Quant { exists: false, range: Some(r), body: b, .. } = body {
        if ground(r).is_none() {
            return false;
        }
        body = b;
    }
    if std::ptr::eq(f, body) || super::quantified(body) {
        return false;
    }
    let (modular, special) = (std::cell::Cell::new(false), std::cell::Cell::new(false));
    // 最大公約数の条件の下の、最大公約数の文
    if let Formula::Implies(a, b) = body {
        let gcd = |f: &Formula| {
            let hit = std::cell::Cell::new(false);
            let _ = f.rewrite_exprs(&|e| {
                let _ = e.rewrite(&|x| {
                    hit.set(hit.get() || matches!(x, Expr::Call(Func::Gcd, v) if v.iter().any(|e| !matches!(e, Expr::Num(_)))));
                    None
                });
                None
            });
            hit.get()
        };
        let one = matches!(&**b, Formula::Chain(c) if matches!(c.exprs.as_slice(), [Expr::Var(_), Expr::Num(1.0)]));
        special.set(gcd(a) && (gcd(b) || one));
    }
    let ordered = matches!(body, Formula::Chain(c) if c.rels.iter().any(|r| *r != Rel::Eq));
    let _ = body.rewrite_exprs(&|e| {
        let _ = e.rewrite(&|x| {
            match x {
                Expr::Call(Func::DivisorSigma, v) if ordered && matches!(v.get(1), Some(Expr::Var(_))) => special.set(true),
                Expr::Call(Func::Mod, v) if matches!(v.get(1), Some(Expr::Var(_))) => modular.set(true),
                // 文字の積の法
                Expr::Call(Func::Mod, v) if matches!(v.get(1), Some(Expr::Bin(BinOp::Mul, a, b)) if [a, b].iter().any(|x| matches!(***x, Expr::Var(_)))) => modular.set(true),
                Expr::Call(Func::Mod, v) if matches!(v.get(1), Some(Expr::Call(Func::Gcd | Func::Lcm, _))) => special.set(true),
                Expr::Call(Func::LegendreSymbol, _) => special.set(true),
                Expr::Call(Func::Gcd | Func::Lcm, v) if v.iter().any(|e| !matches!(e, Expr::Num(_))) => special.set(true),
                _ => {}
            }
            None
        });
        None
    });
    special.get() || modular.get()
}

/// 整数の文字の条件 `given` から `claim` が出るか（番号の整除・最大公約数）
pub(super) fn follows(letters: &[(String, Ground)], given: &[Formula], claim: &Formula, params: &Params) -> bool {
    let mut facts = Facts { params, ground: letters.to_vec(), low: BTreeMap::new(), units: Vec::new(), zeros: Vec::new(), less: Vec::new(), rests: Vec::new() };
    for (n, g) in letters {
        match g {
            Ground::Prime => facts.bound(n, 2),
            Ground::Natural => facts.bound(n, 1),
            Ground::Whole => {}
        }
    }
    given.iter().for_each(|g| facts.assume(g));
    prove(claim, &facts)
}

/// 小さい数での反例だけ
pub(super) fn refuted(f: &Formula, params: &Params) -> Option<Vec<(String, String)>> {
    let opened = f.rewrite_exprs(&|e| Some(crate::expand::with_arithmetic(e, params)));
    let (mut letters, mut body) = (Vec::new(), &opened);
    while let Formula::Quant { exists: false, var, range: Some(r), body: b } = body {
        letters.push((var.clone(), ground(r)?));
        body = b;
    }
    super::small_cases::against(&letters, body, params)
}

/// 真偽と反例（例の並び）。読めない文は None
pub(super) fn decide(f: &Formula, params: &Params) -> Option<(bool, Vec<(String, String)>)> {
    if !concerned(f) {
        return None;
    }
    let opened = f.rewrite_exprs(&|e| Some(crate::expand::with_arithmetic(e, params)));
    let mut facts = Facts { params, ground: Vec::new(), low: BTreeMap::new(), units: Vec::new(), zeros: Vec::new(), less: Vec::new(), rests: Vec::new() };
    let mut body = &opened;
    while let Formula::Quant { exists: false, var, range: Some(r), body: b } = body {
        let g = ground(r)?;
        facts.ground.push((var.clone(), g));
        match g {
            Ground::Prime => facts.bound(var, 2),
            Ground::Natural => facts.bound(var, 1),
            Ground::Whole => {}
        }
        body = b;
    }
    let body = &settled(body, &facts);
    if prove(body, &facts) {
        return Some((true, Vec::new()));
    }
    super::small_cases::against(&facts.ground, body, params).map(|at| (false, at))
}
