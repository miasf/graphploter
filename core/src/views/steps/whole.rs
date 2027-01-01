//! 関数の列の、多項式の段の積分を分数の係数のまま行う: $f_{n+1}(x)=\int_0^x f_n(t)\,dt$・$F_n(a)=\int_0^a nx^{n-1}\,dx$。
//!
//! 段の右辺は、前の段が短い式ならそのまま入っている（`steps.rs` の `INLINE`）。中身と両端が、引数・スライダーの多項式なら、
//! 積分も多項式で、次の段にもそのまま入る。数の表に移らないので、段が増えても値は正確で、`g_{30}(1)=1` の真偽も式で決まる。

use fieldnum::trees::CollectTree as _;
use std::collections::BTreeMap;

use crate::exact::num::{as_int, rat_of_literal, Int, Nat, Rat};
use crate::functions::Func;
use crate::parser::{BinOp, Expr};

/// 項の数・次数・約分した係数のビット数の上限（超えたら読まない。今までの道が計算する）
const TERMS: usize = 400;
const DEGREE: u32 = 1024;
const BITS: usize = 12_000;
/// 値が、項の大きさの和の何分の 1 までなら、小数の計算でも桁が残るとみるか
const LOSS: f64 = 1e6;

/// 単項式（文字と指数。文字の順。指数は 1 以上）
type Mono = Vec<(String, u32)>;

/// 分数の係数の多項式
#[derive(Clone, PartialEq, Debug, Default)]
pub(super) struct Poly(BTreeMap<Mono, Rat>);

fn bits(r: &Rat) -> usize {
    use dashu::base::BitTest;
    r.numerator().bit_len().max(r.denominator().bit_len())
}

fn joined(a: &Mono, b: &Mono) -> Option<Mono> {
    let mut all: BTreeMap<&str, u32> = a.iter().map(|(v, k)| (v.as_str(), *k)).collect_tree();
    b.iter().for_each(|(v, k)| *all.entry(v).or_default() += k);
    (all.values().sum::<u32>() <= DEGREE).then(|| all.into_iter().map(|(v, k)| (v.to_string(), k)).collect())
}

impl Poly {
    fn constant(c: Rat) -> Poly {
        Poly::default().with(Vec::new(), c)
    }

    fn with(mut self, m: Mono, c: Rat) -> Poly {
        self.add(m, c);
        self
    }

    fn add(&mut self, m: Mono, c: Rat) {
        let sum = self.0.remove(&m).map_or(c.clone(), |old| old + c);
        if sum != Rat::ZERO {
            self.0.insert(m, sum);
        }
    }

    fn fits(self) -> Option<Poly> {
        (self.0.len() <= TERMS && self.0.values().all(|c| bits(c) <= BITS)).then_some(self)
    }

    fn plus(mut self, o: &Poly, sign: &Rat) -> Option<Poly> {
        o.0.iter().for_each(|(m, c)| self.add(m.clone(), c * sign));
        self.fits()
    }

    fn times(&self, o: &Poly) -> Option<Poly> {
        if self.0.len() * o.0.len() > 40 * TERMS {
            return None;
        }
        let mut out = Poly::default();
        for (a, c) in &self.0 {
            for (b, d) in &o.0 {
                out.add(joined(a, b)?, c * d);
            }
        }
        out.fits()
    }

    fn power(&self, k: u32) -> Option<Poly> {
        let mut out = Poly::constant(Rat::ONE);
        for _ in 0..k {
            out = out.times(self)?;
        }
        Some(out)
    }

    /// 文字の無い多項式の値
    fn number(&self) -> Option<Rat> {
        match self.0.len() {
            0 => Some(Rat::ZERO),
            1 => self.0.get(&Vec::new()).cloned(),
            _ => None,
        }
    }

    /// 0 以上の整数の値
    fn count(&self, most: u32) -> Option<u32> {
        let k: u32 = as_int(&self.number()?)?.try_into().ok()?;
        (k <= most).then_some(k)
    }

    /// 式の多項式（`letter` の文字だけ）。多項式でなければ `None`
    pub fn read(e: &Expr, letter: &dyn Fn(&str) -> bool) -> Option<Poly> {
        match e {
            // 2⁵³ 以上の数は、丸めた後の値かもしれない
            Expr::Num(v) if v.abs() < 9_007_199_254_740_992.0 => Some(Poly::default().with(Vec::new(), rat_of_literal(*v)?)),
            Expr::Var(v) if letter(v) => Some(Poly::default().with(vec![(v.clone(), 1)], Rat::ONE)),
            Expr::Neg(a) => Poly::default().plus(&Poly::read(a, letter)?, &-Rat::ONE),
            Expr::Bin(op, a, b) => {
                let (p, q) = (Poly::read(a, letter)?, Poly::read(b, letter)?);
                match op {
                    BinOp::Add => p.plus(&q, &Rat::ONE),
                    BinOp::Sub => p.plus(&q, &-Rat::ONE),
                    BinOp::Mul => p.times(&q),
                    BinOp::Div => {
                        let d = q.number().filter(|d| *d != Rat::ZERO)?;
                        p.times(&Poly::constant(Rat::ONE / d))
                    }
                    BinOp::Pow => p.power(q.count(DEGREE)?),
                    #[allow(unreachable_patterns)]
                    _ => None,
                }
            }
            // 階乗 n! は Γ(n+1)
            Expr::Call(Func::Gamma, args) => {
                let k = Poly::read(args.first()?, letter)?.count(500)?;
                (k >= 1).then(|| Poly::constant(Rat::from((1..k).fold(Int::ONE, |a, j| a * Int::from(j)))))
            }
            _ => None,
        }
    }

    /// $\int_{lo}^{hi}$ この多項式 $d$`var`
    fn integral(&self, var: &str, lo: &Poly, hi: &Poly) -> Option<Poly> {
        let mut parts: BTreeMap<u32, Poly> = BTreeMap::new();
        for (m, c) in &self.0 {
            let k = m.iter().find(|v| v.0 == var).map_or(0, |v| v.1);
            let rest: Mono = m.iter().filter(|v| v.0 != var).cloned().collect();
            parts.entry(k).or_default().add(rest, c / Rat::from(k + 1));
        }
        let (mut at, mut low, mut high) = (0, Poly::constant(Rat::ONE), Poly::constant(Rat::ONE));
        let mut out = Poly::default();
        for (k, p) in parts {
            while at <= k {
                (low, high) = (low.times(lo)?, high.times(hi)?);
                at += 1;
            }
            out = out.plus(&p.times(&high.clone().plus(&low, &-Rat::ONE)?)?, &Rat::ONE)?;
        }
        Some(out)
    }

    /// 小数で計算しても桁が残るか: どの広さの点でも、値の大きさが、項の大きさの和に比べて小さすぎない。
    /// （チェビシェフの多項式のように、大きい項が打ち消し合うものは `false`）
    fn steady(&self) -> bool {
        use dashu::base::Approximation;
        let float = |r: &Rat| match r.to_f64() {
            Approximation::Exact(v) | Approximation::Inexact(v, _) => v,
        };
        let terms: Vec<(&Mono, f64)> = self.0.iter().map(|(m, c)| (m, float(c))).collect();
        if terms.len() < 3 {
            return true;
        }
        let mut names: Vec<&str> = terms.iter().flat_map(|t| t.0.iter().map(|v| v.0.as_str())).collect();
        names.sort_unstable();
        names.dedup();
        (-4..=4).all(|e| {
            let r = 2f64.powi(e);
            let whole: f64 = terms.iter().map(|(m, c)| c.abs() * r.powi(m.iter().map(|v| v.1 as i32).sum())).sum();
            let most = (0..64)
                .map(|j| {
                    // 向きごとに散らばった点（無理数の倍数の小数部分）
                    let at = |n: &str| {
                        let k = names.iter().position(|v| *v == n).unwrap_or(0) as f64;
                        r * (2.0 * ((f64::from(j) + 0.5) * (0.618_033_988_749_894_9 + 0.414_213_562_373_095 * k)).fract() - 1.0)
                    };
                    terms.iter().map(|(m, c)| c * m.iter().map(|v| at(&v.0).powi(v.1 as i32)).product::<f64>()).sum::<f64>().abs()
                })
                .fold(0.0, f64::max);
            !whole.is_finite() || whole <= LOSS * most
        })
    }

    /// 多項式の式。小数で正確に書けない大きな数は、小さい約数の積か 2⁵² 進の和で書くので、厳密な計算でも同じ数になる
    pub fn expr(&self) -> Option<Expr> {
        let bin = |op, a, b| Expr::Bin(op, Box::new(a), Box::new(b));
        let mut out = Vec::new();
        for (m, c) in &self.0 {
            let negative = *c < Rat::ZERO;
            let top: Nat = if negative { (-c.numerator()).try_into().ok()? } else { c.numerator().clone().try_into().ok()? };
            let mut factors: Vec<Expr> = if top == Nat::ONE && !m.is_empty() { Vec::new() } else { chunks(top)? };
            factors.extend(m.iter().map(|(v, k)| if *k == 1 { Expr::Var(v.clone()) } else { bin(BinOp::Pow, Expr::Var(v.clone()), Expr::Num(f64::from(*k))) }));
            let mut term = factors.into_iter().reduce(|a, b| bin(BinOp::Mul, a, b))?;
            if *c.denominator() != Nat::ONE {
                for d in chunks(c.denominator().clone())? {
                    term = bin(BinOp::Div, term, d);
                }
            }
            out.push(if negative { Expr::Neg(Box::new(term)) } else { term });
        }
        Some(crate::expand::balanced(out, BinOp::Add))
    }
}

/// 正の整数を、積がその数になる式の並びに（2⁵³ 未満の約数をまとめたもの）。小さい素因数だけの数（階乗など）は、どの因子も小数で正確に書ける
fn chunks(mut n: Nat) -> Option<Vec<Expr>> {
    // 2⁵³ からの整数は、厳密の道が「丸めた数かもしれない」と読む
    const FIT: u64 = (1 << 53) - 1;
    let (mut out, mut now) = (Vec::new(), 1u64);
    let small = |n: &Nat| u64::try_from(n).ok().filter(|v| *v <= FIT);
    let mut p = 2u64;
    while small(&n).is_none() && p < 2000 {
        while small(&n).is_none() && &n % p == 0 {
            n /= p;
            if now > FIT / p {
                out.push(Expr::Num(now as f64));
                now = 1;
            }
            now *= p;
        }
        p += if p == 2 { 1 } else { 2 };
    }
    if now > 1 {
        out.push(Expr::Num(now as f64));
    }
    match small(&n) {
        Some(1) if !out.is_empty() => {}
        Some(v) => out.push(Expr::Num(v as f64)),
        None => out.push(spelled(&n)?),
    }
    Some(out)
}

/// 大きな整数を $h\cdot2^{52}+l$ の形で
fn spelled(n: &Nat) -> Option<Expr> {
    use dashu::base::BitTest;
    if n.bit_len() > 1000 {
        return None;
    }
    let base = 1u64 << 52;
    let low = (n % base) as f64;
    let high = n / base;
    if high == Nat::ZERO {
        return Some(Expr::Num(low));
    }
    let up = Expr::Bin(BinOp::Mul, Box::new(spelled(&high)?), Box::new(Expr::Num(base as f64)));
    Some(Expr::Bin(BinOp::Add, Box::new(up), Box::new(Expr::Num(low))))
}

/// 中身と両端が多項式の積分の、値の多項式の式。`letter` は、積分の変数のほかに使ってよい文字
pub(super) fn integral(body: &Expr, var: &str, ends: [&Expr; 2], letter: &dyn Fn(&str) -> bool) -> Option<Expr> {
    let inner = Poly::read(body, &|v| v == var || letter(v))?;
    let [lo, hi] = [Poly::read(ends[0], letter)?, Poly::read(ends[1], letter)?];
    let p = inner.integral(var, &lo, &hi)?;
    p.steady().then(|| p.expr())?
}

/// 分数の式。短い小数で正確に書ける数は、その小数（$0.9^4=0.6561$）
pub(super) fn number(q: Rat) -> Option<Expr> {
    use dashu::base::Approximation;
    let v = match q.to_f64() {
        Approximation::Exact(v) | Approximation::Inexact(v, _) => v,
    };
    // 分母が 2 の冪（1/16）は分数で
    let halves = *q.denominator() == Nat::ONE << q.denominator().trailing_zeros()?;
    if !halves && v.abs() > 1e-6 && rat_of_literal(v).is_some_and(|l| l == q) {
        return Some(Expr::Num(v));
    }
    Poly::constant(q).expr()
}

/// 多項式か
pub(super) fn polynomial(e: &Expr, letter: &dyn Fn(&str) -> bool) -> bool {
    Poly::read(e, letter).is_some()
}

/// 小数で正確に書けない階乗と、大きな分母の打ち消し合う多項式 $30!\cdot x^{30}/30!$ を、約した形に。多項式でないか、短くならなければ `None`
pub(super) fn reduced(e: &Expr, letter: &dyn Fn(&str) -> bool) -> Option<Expr> {
    let mut large = false;
    super::super::random::walk(e, &mut |e| {
        large |= matches!(e, Expr::Call(Func::Gamma, a) if a.first().and_then(|a| Poly::read(a, &|_| false)?.count(500)).is_some_and(|k| k > 18));
        large
    });
    if !large {
        return None;
    }
    let p = Poly::read(e, letter)?;
    let out = p.steady().then(|| p.expr())??;
    (out.node_count() < e.node_count()).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn poly(t: &str) -> Poly {
        Poly::read(&crate::parser::parse(t).unwrap(), &|_| true).unwrap_or_else(|| panic!("{t}"))
    }

    #[test]
    fn repeated_integrals_keep_their_fractions() {
        let mut f = Expr::Num(1.0);
        for _ in 0..180 {
            let g = f.substitute(&|v| (v == "x").then(|| Expr::Var("s".into())));
            f = integral(&g, "s", [&Expr::Num(0.0), &Expr::Var("x".into())], &|v| v == "x").unwrap();
        }
        let whole = Expr::Bin(BinOp::Mul, Box::new(crate::parser::parse("180!").unwrap()), Box::new(f));
        assert_eq!(reduced(&whole, &|v| v == "x"), Some(crate::parser::parse("x^(180)").unwrap()));
    }

    #[test]
    fn integrals_between_letters() {
        let at = |body: &str, lo: &str, hi: &str| {
            let e = |t: &str| crate::parser::parse(t).unwrap();
            integral(&e(body), "s", [&e(lo), &e(hi)], &|v| v != "s").map(|e| Poly::read(&e, &|_| true).unwrap())
        };
        assert_eq!(at("a s^2+x", "x", "1").unwrap(), poly("a/3-a x^3/3+x-x^2"));
        assert_eq!(at("0.5s", "0", "x").unwrap(), poly("x^2/4"));
        assert_eq!(at("s", "2", "1").unwrap(), poly("-3/2"));
        assert_eq!(at("0", "2", "1").unwrap(), Poly::default());
        // 多項式でないもの
        for t in ["1/s", "sin(s)", "s^x", "s^(1/2)", "s^(-1)"] {
            assert_eq!(at(t, "0", "x"), None, "{t}");
        }
        assert_eq!(at("s", "0", "s"), None);
    }

    #[test]
    fn large_numbers_are_written_exactly() {
        for n in ["7", "9007199254740993", "265252859812191058636308480000000", "170141183460469231731687303715884105727"] {
            let n: Nat = n.parse().unwrap();
            let e = chunks(n.clone()).unwrap().into_iter().reduce(|a, b| Expr::Bin(BinOp::Mul, Box::new(a), Box::new(b))).unwrap();
            assert_eq!(Poly::read(&e, &|_| false).unwrap().number(), Some(Rat::from(n)));
        }
    }

    #[test]
    fn cancelling_terms_are_left_to_the_tables() {
        assert!(poly("1+x+x^2/2+x^3/6").steady());
        // T_24 は [−1, 1] で 1 以下なのに、係数は 10⁸ ほど
        let (mut a, mut b) = (poly("1"), poly("x"));
        for _ in 1..24 {
            let c = poly("2x").times(&b).unwrap().plus(&a, &-Rat::ONE).unwrap();
            (a, b) = (b, c);
        }
        assert!(!b.steady());
    }
}
