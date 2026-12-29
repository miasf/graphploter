//! 分数の格子 $c\,\mathbb Z[\frac1b]$（$b=1$ なら等間隔の点 $c\mathbb Z$）と $\mathbb Q$（文書 34 の NS2）。
//!
//! - 格子は「素数ごとの、分母に出てよい冪」で決まる（[`Lattice`]）。所属・包含・共通部分は素因数だけで正確に計算できる
//! - $\{\frac p{10^n}\mid p\in\mathbb Z,\ n\in\mathbb N\}$ のような内包が格子（と区間の条件）になるかは [`super::endless`] が読む
//! - 包含（[`subset`]）: 出てくる格子それぞれに「入る・入らない」を決めた組ごとに、残りの条件は数直線の区間になる。左から右を引いた残りに、
//!   その組の数があれば反例。無理数・格子の数はどの区間にも詰まっているので、幅のある残りには必ずある
//! - 組が空かどうか: 格子の共通部分 $M$ が、ほかの格子の 1 つに含まれるときだけ空（素数ごとに、$M$ のいちばん深い冪を同時に持つ数が取れるから）

use crate::belongs;
use crate::eval::Params;
use crate::exact::num::{self, Int, Rat};
use crate::exact::Budget;
use crate::functions::Func;
use crate::parser::{BinOp, Expr, Formula, SetE};

/// 素因数分解の仕事の量
const WORK: u64 = 200_000;
/// 一度に比べる格子の数（組は 2ᵏ 個）
const ATOMS: usize = 5;
/// 名前・定義の入れ子の深さ
const DEEP: usize = 24;

/// $c\,\mathbb Z[\frac1{p_1\cdots p_k}]$ か $\mathbb Q$
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Lattice {
    /// 分母に何乗でも出てよい素数（小さい順）。None は全部の素数（$\mathbb Q$）
    primes: Option<Vec<Int>>,
    /// $c>0$（`primes` の素数は約してある）
    scale: Rat,
}

fn factors(n: &Int) -> Option<Vec<(Int, i64)>> {
    if n.is_zero() {
        return None;
    }
    let (f, rest) = num::factor_int(n, &Budget::new(WORK)).ok()?;
    rest.is_none().then(|| f.into_iter().filter(|(p, _)| *p > Int::ONE).map(|(p, k)| (p, k as i64)).collect())
}

/// 有理数の素因数と指数
fn valuations(q: &Rat) -> Option<Vec<(Int, i64)>> {
    let mut out = factors(q.numerator())?;
    out.extend(factors(&Int::from(q.denominator().clone()))?.into_iter().map(|(p, k)| (p, -k)));
    Some(out)
}

fn power(p: &Int, k: i64) -> Rat {
    let v = Rat::from(p.pow(k.unsigned_abs() as usize));
    if k < 0 { Rat::ONE / v } else { v }
}

/// n から、b と共通の素因数を全部取り除いた残り
fn stripped(mut n: Int, b: &Int) -> Int {
    loop {
        let g = num::gcd(&n, b);
        if g <= Int::ONE {
            return n;
        }
        n /= g;
    }
}

impl Lattice {
    pub fn rationals() -> Lattice {
        Lattice { primes: None, scale: Rat::ONE }
    }

    pub fn integers() -> Lattice {
        Lattice { primes: Some(Vec::new()), scale: Rat::ONE }
    }

    /// $c\,\mathbb Z[\frac1b]$（$c\ne0$・$b\ne0$）
    pub fn new(c: &Rat, b: &Int) -> Option<Lattice> {
        let mut primes: Vec<Int> = factors(b)?.into_iter().map(|(p, _)| p).collect();
        primes.sort();
        primes.dedup();
        let free = |n: Int| stripped(n, b);
        let scale = Rat::from(free(c.numerator().clone())) / Rat::from(free(Int::from(c.denominator().clone())));
        let scale = if scale < Rat::ZERO { -scale } else { scale };
        Some(Lattice { primes: Some(primes), scale })
    }

    /// 分母に何乗でも出てよい素数の積
    fn base(&self) -> Option<Int> {
        self.primes.as_ref().map(|v| v.iter().fold(Int::ONE, |a, p| a * p))
    }

    /// どの区間にも詰まっているか（そうでなければ等間隔の点）
    pub fn dense(&self) -> bool {
        self.primes.as_ref().is_none_or(|v| !v.is_empty())
    }

    pub fn contains(&self, q: &Rat) -> bool {
        let Some(b) = self.base() else { return true };
        let r = q.clone() / self.scale.clone();
        stripped(Int::from(r.denominator().clone()), &b) == Int::ONE
    }

    /// `o` を含むか
    pub fn includes(&self, o: &Lattice) -> bool {
        match (&self.primes, &o.primes) {
            (None, _) => true,
            (_, None) => false,
            (Some(p), Some(q)) => q.iter().all(|x| p.contains(x)) && self.contains(&o.scale),
        }
    }

    /// 共通部分
    fn meet(&self, o: &Lattice) -> Option<Lattice> {
        let (Some(p), Some(q)) = (&self.primes, &o.primes) else { return Some(if self.primes.is_none() { o.clone() } else { self.clone() }) };
        let (a, b) = (valuations(&self.scale)?, valuations(&o.scale)?);
        let least = |v: &[(Int, i64)], x: &Int| v.iter().filter(|(y, _)| y == x).map(|(_, k)| *k).sum::<i64>();
        let mut all: Vec<Int> = a.iter().chain(&b).map(|(x, _)| x.clone()).collect();
        all.sort();
        all.dedup();
        let mut scale = Rat::ONE;
        for x in all {
            let k = match (p.contains(&x), q.contains(&x)) {
                (true, true) => continue,
                (true, false) => least(&b, &x),
                (false, true) => least(&a, &x),
                (false, false) => least(&a, &x).max(least(&b, &x)),
            };
            scale *= power(&x, k);
        }
        Some(Lattice { primes: Some(p.iter().filter(|x| q.contains(x)).cloned().collect()), scale })
    }

    /// 0 でない有理数の倍 $a L$
    pub fn times(&self, a: &Rat) -> Option<Lattice> {
        match self.base() {
            None => Some(self.clone()),
            Some(b) => Lattice::new(&(self.scale.clone() * a.clone()), &b),
        }
    }

    /// 2 つの格子の数の積を全部含む、いちばん狭い格子
    pub fn product(&self, o: &Lattice) -> Option<Lattice> {
        match (self.base(), o.base()) {
            (Some(a), Some(b)) => Lattice::new(&(self.scale.clone() * o.scale.clone()), &(a * b)),
            _ => Some(Lattice::rationals()),
        }
    }

    /// 集合の式
    pub fn set(&self) -> Option<SetE> {
        let Some(b) = self.base() else { return Some(SetE::Numbers('ℚ')) };
        if !self.dense() && self.scale == Rat::ONE {
            return Some(SetE::Numbers('ℤ'));
        }
        let var = |n: &str| Expr::Var(crate::bound::fresh(NAMES, n));
        let bin = |op, a: Expr, b: Expr| Expr::Bin(op, Box::new(a), Box::new(b));
        let k = bin(BinOp::Mul, super::endless::fraction(&self.scale)?, var("k"));
        let whole = |v: &str| Formula::In(var(v), SetE::Numbers('ℤ'));
        if !self.dense() {
            return Some(SetE::Builder { point: k, cond: Box::new(whole("k")) });
        }
        let b = super::endless::fraction(&Rat::from(b))?;
        let point = bin(BinOp::Div, k, bin(BinOp::Pow, b, var("n")));
        Some(SetE::Builder { point, cond: Box::new(Formula::And(vec![whole("k"), Formula::In(var("n"), SetE::Numbers('ℕ'))])) })
    }
}

/// 格子の式の束縛の名前の番号（[`crate::bound::fresh`]。行の付け替えの番号とぶつからない大きさ）
pub(super) const NAMES: usize = 9_000;

/// 数の式 e が格子に入るか（有理数かどうかが式から分からなければ None）
fn contains(l: &Lattice, e: &Expr, params: &Params) -> Option<bool> {
    if let Some(q) = belongs::exact_rational(e, params) {
        return Some(l.contains(&q));
    }
    match belongs::rational(e)? {
        Ok(false) => Some(false),
        Ok(true) if l.primes.is_none() => Some(true),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// 包含
// ---------------------------------------------------------------------------

pub(crate) enum Outcome {
    Holds,
    /// 左にあって右に無い数の文（分からなければ None）
    Fails(Option<String>),
    Unsure(String),
}

/// 集合に出てくる格子を集め、「入る・入らない」を決めた集合に書き直す
struct Cells<'a> {
    params: &'a Params,
    atoms: Vec<Lattice>,
}

const ROUNDED_END: &str = "区間の端が丸めた数で、端の点が入るかは数値では分かりません";

const EVERY: fn() -> SetE = || SetE::Numbers('ℝ');

impl Cells<'_> {
    fn atom(&mut self, l: Lattice) -> usize {
        if let Some(k) = self.atoms.iter().position(|m| *m == l) {
            return k;
        }
        self.atoms.push(l);
        self.atoms.len() - 1
    }

    /// `sigma` は格子ごとの真偽（None なら、集めるだけ）。読めなければ None
    fn set(&mut self, s: &SetE, sigma: Option<u32>, depth: usize) -> Option<SetE> {
        if depth > DEEP {
            return None;
        }
        if let Some((l, more)) = super::endless::lattice(s, self.params) {
            let inside = self.inside(l, sigma);
            return Some(match more {
                Formula::True => inside,
                f => SetE::Inter(Box::new(inside), Box::new(SetE::Builder { point: super::endless::element(), cond: Box::new(f) })),
            });
        }
        let mut two = |a: &SetE, b: &SetE| Some((Box::new(self.set(a, sigma, depth + 1)?), Box::new(self.set(b, sigma, depth + 1)?)));
        Some(match s {
            SetE::Named(n) => {
                let d = super::endless::judged(&crate::expand::set_def(n)?, self.params);
                self.set(&d, sigma, depth + 1)?
            }
            SetE::Numbers('ℤ') => self.inside(Lattice::integers(), sigma),
            SetE::Numbers('ℚ') => self.inside(Lattice::rationals(), sigma),
            SetE::Numbers('ℕ') => {
                let ray = SetE::Interval { lo: Expr::Num(1.0), hi: Expr::Num(f64::INFINITY), lo_open: false, hi_open: true };
                SetE::Inter(Box::new(self.inside(Lattice::integers(), sigma)), Box::new(ray))
            }
            SetE::Numbers('ℝ') | SetE::Empty | SetE::Finite(_) | SetE::Interval { .. } => s.clone(),
            SetE::Union(a, b) => two(a, b).map(|(a, b)| SetE::Union(a, b))?,
            SetE::Inter(a, b) => two(a, b).map(|(a, b)| SetE::Inter(a, b))?,
            SetE::Diff(a, b) => two(a, b).map(|(a, b)| SetE::Diff(a, b))?,
            SetE::SymDiff(a, b) => two(a, b).map(|(a, b)| SetE::SymDiff(a, b))?,
            SetE::Complement(a) => SetE::Complement(Box::new(self.set(a, sigma, depth + 1)?)),
            SetE::Builder { point: Expr::Var(v), cond } if !crate::expand::is_slider(v) => {
                SetE::Builder { point: Expr::Var(v.clone()), cond: Box::new(self.formula(cond, v, sigma, depth + 1)?) }
            }
            _ => return None,
        })
    }

    fn inside(&mut self, l: Lattice, sigma: Option<u32>) -> SetE {
        let k = self.atom(l);
        if sigma.is_none_or(|s| s >> k & 1 == 1) { EVERY() } else { SetE::Empty }
    }

    fn formula(&mut self, f: &Formula, v: &str, sigma: Option<u32>, depth: usize) -> Option<Formula> {
        if depth > DEEP {
            return None;
        }
        let mut go = |g: &Formula| self.formula(g, v, sigma, depth + 1);
        let mut pair = |a: &Formula, b: &Formula| Some((Box::new(go(a)?), Box::new(go(b)?)));
        Some(match f {
            Formula::Not(a) => Formula::Not(Box::new(self.formula(a, v, sigma, depth + 1)?)),
            Formula::And(w) => Formula::And(w.iter().map(|g| self.formula(g, v, sigma, depth + 1)).collect::<Option<_>>()?),
            Formula::Or(w) => Formula::Or(w.iter().map(|g| self.formula(g, v, sigma, depth + 1)).collect::<Option<_>>()?),
            Formula::Xor(a, b) => pair(a, b).map(|(a, b)| Formula::Xor(a, b))?,
            Formula::Iff(a, b) => pair(a, b).map(|(a, b)| Formula::Iff(a, b))?,
            Formula::Implies(a, b) => pair(a, b).map(|(a, b)| Formula::Implies(a, b))?,
            Formula::Nand(a, b) => pair(a, b).map(|(a, b)| Formula::Nand(a, b))?,
            Formula::Nor(a, b) => pair(a, b).map(|(a, b)| Formula::Nor(a, b))?,
            Formula::True | Formula::False => f.clone(),
            // 整数の条件 sin(πx) = 0（`logic.rs`）は、格子の条件として書かれていないので読まない
            Formula::Chain(c) => {
                let turned = c.exprs.iter().any(|e| matches!(e, Expr::Call(Func::Sin, a) if a.iter().any(|e| e.uses_var(v))));
                if turned {
                    return None;
                }
                f.clone()
            }
            Formula::Ne(..) => f.clone(),
            Formula::In(Expr::Var(p), s) if p == v => {
                let s = super::endless::judged(s, self.params);
                Formula::In(Expr::Var(p.clone()), self.set(&s, sigma, depth + 1)?)
            }
            // 2x ∈ ℤ・x/3 ∈ ℚ: x が格子の倍に入ること
            Formula::In(p, s) => {
                let l = match super::endless::judged(s, self.params) {
                    SetE::Numbers('ℤ') => Lattice::integers(),
                    SetE::Numbers('ℚ') => Lattice::rationals(),
                    s => super::endless::lattice(&s, self.params).filter(|(_, f)| *f == Formula::True)?.0,
                };
                let a = crate::diff::diff(&crate::expand::expand(p, self.params).ok()?, v).ok().filter(|a| !a.uses_var(v))?;
                let a = belongs::exact_rational(&a, self.params).filter(|a| !a.is_zero())?;
                let b = belongs::exact_rational(&p.substitute(&|n: &str| (n == v).then_some(Expr::Num(0.0))), self.params)?;
                if !l.contains(&b) {
                    return None;
                }
                Formula::In(Expr::Var(v.into()), self.inside(l.times(&(Rat::ONE / a))?, sigma))
            }
            _ => return None,
        })
    }
}

fn less(a: f64, b: f64) -> bool {
    b - a > 1e-11 * (1.0 + a.abs().max(b.abs()).min(1e300))
}

/// $x\subseteq y$。ℚ・詰まった格子も番号の消せる ⋃・⋂ も出てこないか、読めない形なら None（ほかの道へ）
pub(crate) fn subset(x: &SetE, y: &SetE, params: &Params) -> Option<Outcome> {
    let mut cells = Cells { params, atoms: Vec::new() };
    let (p, q) = (super::endless::judged(x, params), super::endless::judged(y, params));
    let erased = p != *x || q != *y;
    let (x, y) = (p, q);
    cells.set(&x, None, 0)?;
    cells.set(&y, None, 0)?;
    let n = cells.atoms.len();
    if n > ATOMS || !erased && !cells.atoms.iter().any(Lattice::dense) {
        return None;
    }
    let mut found: Vec<(f64, bool, Option<String>)> = Vec::new();
    let mut unsure = None;
    for sigma in 0..1u32 << n {
        let (mine, others): (Vec<usize>, Vec<usize>) = (0..n).partition(|k| sigma >> k & 1 == 1);
        // その組の数の全部（None は、どの格子にも入らない数。無理数は必ずある）
        let mut common: Option<Lattice> = None;
        for &k in &mine {
            common = Some(match common {
                None => cells.atoms[k].clone(),
                Some(m) => m.meet(&cells.atoms[k])?,
            });
        }
        if common.as_ref().is_some_and(|m| others.iter().any(|&j| cells.atoms[j].includes(m))) {
            continue;
        }
        let left = SetE::Diff(Box::new(cells.set(&x, Some(sigma), 0)?), Box::new(cells.set(&y, Some(sigma), 0)?));
        let spans = match crate::views::measure::spans(&left, params) {
            Ok(v) => v,
            Err(why) => {
                unsure = unsure.or(Some(why));
                continue;
            }
        };
        let others: Vec<&Lattice> = others.iter().map(|&j| &cells.atoms[j]).collect();
        for [lo, hi] in spans {
            let (a, b) = (lo.as_ref().map_or(f64::NEG_INFINITY, |e| e.value), hi.as_ref().map_or(f64::INFINITY, |e| e.value));
            let wide = less(a, b);
            if wide {
                match witness(common.as_ref(), &others, a, b) {
                    Seen::Number(v, plain, text) => found.push((v.abs(), !plain, Some(text))),
                    Seen::Some => found.push((f64::INFINITY, true, None)),
                    Seen::None => {}
                    Seen::Unknown => unsure = unsure.or(Some("等間隔の点が多すぎて、すべては調べきれません".into())),
                }
            }
            // 端の点: 幅のある区間なら両端、そうでなければ同じ点か（丸めの幅の中の細い区間は、式で見分ける）
            let ends: Vec<_> = if wide {
                [lo, hi].into_iter().flatten().filter(|e| !e.open).collect()
            } else {
                let (Some(p), Some(q)) = (lo, hi) else { continue };
                // 丸めた値が同じでも、式では違うことがある（1 と 1 + 10⁻²⁰）
                if !(p.exact && q.exact) || p.expr != q.expr && belongs::order(&p.expr, &q.expr, params) != Some(0) {
                    unsure = unsure.or(Some(ROUNDED_END.into()));
                    continue;
                }
                if p.open || q.open { Vec::new() } else { vec![p] }
            };
            for p in ends {
                if !p.exact {
                    unsure = unsure.or(Some(ROUNDED_END.into()));
                    continue;
                }
                // その組の数か
                let hit = (0..n).try_fold(true, |all, k| contains(&cells.atoms[k], &p.expr, params).map(|c| all && c == (sigma >> k & 1 == 1)));
                match hit {
                    Some(true) => {
                        let q = belongs::exact_rational(&p.expr, params);
                        found.push((p.value.abs(), q.is_none(), Some(q.map_or_else(|| crate::limit::number_text(p.value), |q| q.to_string()))));
                    }
                    Some(false) => {}
                    None => unsure = unsure.or(Some("区間の端の数が有理数かどうかが、式からは分かりません".into())),
                }
            }
        }
    }
    // 読みやすい反例: 有理数・0 に近いもの
    found.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.total_cmp(&b.0)));
    if let Some((.., text)) = found.into_iter().next() {
        return Some(Outcome::Fails(text));
    }
    Some(unsure.map_or(Outcome::Holds, Outcome::Unsure))
}

enum Seen {
    /// 値・有理数か・文
    Number(f64, bool, String),
    /// あるが、書けない
    Some,
    None,
    Unknown,
}

/// 開いた区間 (lo, hi) の中の、`common` に入り（None なら無理数でもよい）、`others` のどれにも入らない数
fn witness(common: Option<&Lattice>, others: &[&Lattice], lo: f64, hi: f64) -> Seen {
    let float = |q: &Rat| q.to_f64().value();
    let free = |q: &Rat| common.is_none_or(|m| m.contains(q)) && others.iter().all(|l| !l.contains(q));
    // 幅 step の点のうち、0 に近いものから
    let near = |step: &Rat, count: i64| -> Option<(f64, Rat)> {
        let s = float(step);
        let from = 0f64.clamp(lo.min(hi), hi.max(lo)) / s;
        if !(from.abs() < 1e15) {
            return None;
        }
        let k0 = from.round() as i64;
        (0..count).flat_map(|d| [k0 + d, k0 - d]).find_map(|k| {
            let q = step.clone() * Rat::from(Int::from(k));
            let v = float(&q);
            (v > lo && v < hi && free(&q)).then_some((v, q))
        })
    };
    let shown = |(v, q): (f64, Rat)| Seen::Number(v, true, q.to_string());
    if let Some(m) = common.filter(|m| !m.dense()) {
        let s = float(&m.scale);
        let most = ((hi - lo) / s).ceil() + 2.0;
        const MANY: f64 = 20_000.0;
        return match near(&m.scale, most.min(MANY) as i64) {
            Some(q) => shown(q),
            None if most <= MANY => Seen::None,
            None => Seen::Unknown,
        };
    }
    let step = |d: i64| {
        let d = Rat::from(Int::from(d));
        match common {
            Some(m) => m.scale.clone() / d,
            None => Rat::ONE / d,
        }
    };
    let narrow = [1i64, 10, 100, 1_000, 10_000, 1_000_000];
    let primes: Vec<i64> = (1..=60).chain(narrow.iter().flat_map(|k| [2, 3, 5, 7].map(|p| p * k))).collect();
    if let Some(q) = primes.iter().filter(|d| common.is_none_or(|m| m.contains(&step(**d)))).find_map(|d| near(&step(*d), 40)) {
        return shown(q);
    }
    // 無理数 k√2/d
    if common.is_none() {
        for d in primes {
            let s = std::f64::consts::SQRT_2 / d as f64;
            let k = (0f64.clamp(lo, hi) / s).round();
            for k in [k, k + 1.0, k - 1.0, k + 2.0, k - 2.0] {
                let v = k * s;
                if k != 0.0 && k.abs() < 1e9 && v > lo && v < hi {
                    let top = if k.abs() == 1.0 { format!("{}√2", if k < 0.0 { "−" } else { "" }) } else { format!("{k}√2").replace('-', "−") };
                    return Seen::Number(v, false, if d == 1 { top } else { format!("{top}/{d}") });
                }
            }
        }
    }
    Seen::Some
}

#[cfg(test)]
mod tests {
    use super::*;

    fn q(a: i64, b: i64) -> Rat {
        Rat::from(Int::from(a)) / Rat::from(Int::from(b))
    }

    fn l(a: i64, b: i64, base: i64) -> Lattice {
        Lattice::new(&q(a, b), &Int::from(base)).unwrap()
    }

    #[test]
    fn members_by_the_denominator() {
        let ten = l(1, 1, 10);
        assert!([(1, 8), (3, 1), (-7, 50), (0, 1)].iter().all(|(a, b)| ten.contains(&q(*a, *b))));
        assert!([(1, 3), (1, 6), (5, 7)].iter().all(|(a, b)| !ten.contains(&q(*a, *b))));
        // 3ℤ[1/2]: 3/8 は入り、1/8 は入らない
        assert!(l(3, 1, 2).contains(&q(3, 8)) && !l(3, 1, 2).contains(&q(1, 8)));
        // (4/3)ℤ[1/2] = (1/3)ℤ[1/2]
        assert_eq!(l(4, 3, 2), l(1, 3, 2));
    }

    #[test]
    fn inclusions_and_meets() {
        assert!(l(1, 1, 10).includes(&l(1, 1, 2)) && !l(1, 1, 2).includes(&l(1, 1, 10)));
        assert!(Lattice::rationals().includes(&l(1, 7, 3)) && !l(1, 7, 3).includes(&Lattice::rationals()));
        assert_eq!(l(1, 1, 10).meet(&l(1, 1, 6)).unwrap(), l(1, 1, 2));
        assert_eq!(l(2, 1, 1).meet(&l(3, 1, 1)).unwrap(), l(6, 1, 1));
        assert_eq!(l(1, 4, 1).meet(&l(1, 6, 1)).unwrap(), l(1, 2, 1));
        assert_eq!(l(6, 1, 1).meet(&l(1, 1, 2)).unwrap(), l(6, 1, 1));
        assert_eq!(l(1, 1, 2).product(&l(1, 3, 5)).unwrap(), l(1, 3, 10));
    }
}
