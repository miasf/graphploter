//! 整数の集合が有限か無限か（文書 32 の BA6）: $\{A\subseteq\mathbb N\mid|A|<\infty\lor|\mathbb N\setminus A|<\infty\}$ に $\{2n\mid n\in\mathbb N\}$ が
//! 入るか、を決めるため。
//!
//! 整数の集合を、遠く（$+\infty$ の側と $-\infty$ の側）で周期を持つ形 [`Tail`] で持つ。$\mathbb N$・$\mathbb Z$・有限集合・区間・余りの条件
//! $\operatorname{mod}(n,3)=1$・大小の条件・1 次式の像 $\{2n+1\mid n\in\mathbb N\}$ と、その ∪・∩・∖・補集合は、どれもこの形になる。
//! 遠くで 1 つも入らなければ有限、どこかの余りが入れば無限。この形に書けない集合は決めない（None）

use super::super::setmath::number;
use crate::functions::Func;
use crate::parser::{BinOp, Expr, Formula, Rel, SetE};

/// 遠くでの形: 余り `r`（`period` で割った）の整数が、遠くで入るか
#[derive(Debug, Clone)]
struct Tail {
    period: u64,
    up: Vec<bool>,
    down: Vec<bool>,
    /// 整数だけの集合か（区間や補集合は、整数でない数も含む）
    whole: bool,
}

/// 周期の上限（これより長い周期は調べない）
const LONGEST: u64 = 100_000;

impl Tail {
    fn flat(up: bool, down: bool, whole: bool) -> Tail {
        Tail { period: 1, up: vec![up], down: vec![down], whole }
    }

    fn with(&self, o: &Tail, whole: bool, f: impl Fn(bool, bool) -> bool) -> Option<Tail> {
        let period = lcm(self.period, o.period)?;
        let side = |a: &[bool], b: &[bool]| (0..period).map(|r| f(a[(r % self.period) as usize], b[(r % o.period) as usize])).collect();
        Some(Tail { period, up: side(&self.up, &o.up), down: side(&self.down, &o.down), whole })
    }

    fn not(&self) -> Tail {
        let flip = |v: &[bool]| v.iter().map(|b| !b).collect();
        Tail { period: self.period, up: flip(&self.up), down: flip(&self.down), whole: false }
    }

    fn endless(&self) -> bool {
        self.up.iter().chain(&self.down).any(|b| *b)
    }
}

fn lcm(a: u64, b: u64) -> Option<u64> {
    let (mut x, mut y) = (a, b);
    while y > 0 {
        (x, y) = (y, x % y);
    }
    Some(a / x * b).filter(|p| *p <= LONGEST)
}

/// 文字の無い式の値
fn constant(e: &Expr) -> Option<f64> {
    number(&crate::expand::expand(e, &crate::expand::sliders()).ok()?).map(|n| n.v)
}

/// 区間の端（±∞ も）
fn endpoint(e: &Expr) -> Option<f64> {
    match e {
        Expr::Num(v) if v.is_infinite() => Some(*v),
        Expr::Neg(a) => endpoint(a).map(|v| -v),
        _ => constant(e),
    }
}

fn whole(v: f64) -> Option<i64> {
    (v.fract() == 0.0 && v.abs() < 1e9).then_some(v as i64)
}

/// 1 次式 $av+b$ の a と b
fn affine(e: &Expr, v: &str) -> Option<(f64, f64)> {
    if !e.uses_var(v) {
        return Some((0.0, constant(e)?));
    }
    match e {
        Expr::Var(_) => Some((1.0, 0.0)),
        Expr::Neg(a) => affine(a, v).map(|(a, b)| (-a, -b)),
        Expr::Bin(op, l, r) => {
            let ((a, b), (c, d)) = (affine(l, v)?, affine(r, v)?);
            match op {
                BinOp::Add => Some((a + c, b + d)),
                BinOp::Sub => Some((a - c, b - d)),
                BinOp::Mul if a == 0.0 => Some((b * c, b * d)),
                BinOp::Mul if c == 0.0 => Some((a * d, b * d)),
                BinOp::Div if c == 0.0 && d != 0.0 => Some((a / d, b / d)),
                _ => None,
            }
        }
        _ => None,
    }
}

/// 整数の余りだけで決まる式 $\operatorname{mod}(2v+1,3)$ の周期
fn period(e: &Expr, v: &str) -> Option<u64> {
    if !e.uses_var(v) {
        return Some(1);
    }
    match e {
        Expr::Neg(a) => period(a, v),
        Expr::Bin(_, a, b) => lcm(period(a, v)?, period(b, v)?),
        Expr::Call(Func::Mod, args) => {
            let [n, m] = &args[..] else { return None };
            let (a, b) = affine(n, v)?;
            whole(a).zip(whole(b))?;
            let m = whole(constant(m).filter(|_| !m.uses_var(v))?)?;
            (m != 0).then_some(m.unsigned_abs()).filter(|m| *m <= LONGEST)
        }
        _ => None,
    }
}

/// 比べる 2 つの式の、遠くでの答え
fn compared(l: &Expr, r: &Expr, v: &str, holds: impl Fn(f64) -> bool) -> Option<Tail> {
    if let (Some((a, b)), Some((c, d))) = (affine(l, v), affine(r, v)) {
        let far = |s: f64| if a == c { b - d } else { (a - c) * s };
        return Some(Tail::flat(holds(far(1.0)), holds(far(-1.0)), false));
    }
    let p = lcm(period(l, v)?, period(r, v)?)?;
    let at = |e: &Expr, k: u64| constant(&e.substitute(&|n: &str| (n == v).then_some(Expr::Num(k as f64))));
    let side: Vec<bool> = (0..p).map(|k| Some(holds(at(l, k)? - at(r, k)?))).collect::<Option<_>>()?;
    Some(Tail { period: p, up: side.clone(), down: side, whole: false })
}

fn condition(f: &Formula, v: &str) -> Option<Tail> {
    let all = |list: &[Formula], and: bool| {
        list.iter().try_fold(Tail::flat(and, and, false), |t, f| {
            let o = condition(f, v)?;
            t.with(&o, if and { t.whole || o.whole } else { false }, |a, b| if and { a && b } else { a || b })
        })
    };
    match f {
        Formula::True => Some(Tail::flat(true, true, false)),
        Formula::False => Some(Tail::flat(false, false, true)),
        Formula::And(list) => all(list, true),
        Formula::Or(list) => all(list, false),
        Formula::Not(f) => condition(f, v).map(|t| t.not()),
        Formula::In(Expr::Var(n), s) if n == v => tail(s),
        Formula::Ne(l, r) => compared(l, r, v, |d| d != 0.0),
        Formula::Chain(c) => {
            let mut out = Tail::flat(true, true, false);
            for (k, rel) in c.rels.iter().enumerate() {
                let one = compared(&c.exprs[k], &c.exprs[k + 1], v, |d| match rel {
                    Rel::Eq => d == 0.0,
                    Rel::Lt => d < 0.0,
                    Rel::Le => d <= 0.0,
                    Rel::Gt => d > 0.0,
                    Rel::Ge => d >= 0.0,
                })?;
                out = out.with(&one, false, |a, b| a && b)?;
            }
            Some(out)
        }
        _ => None,
    }
}

fn tail(s: &SetE) -> Option<Tail> {
    let two = |a: &SetE, b: &SetE| tail(a).zip(tail(b));
    match s {
        SetE::Empty | SetE::Finite(_) => Some(Tail::flat(false, false, true)),
        SetE::Numbers('ℕ') => Some(Tail::flat(true, false, true)),
        SetE::Numbers('ℤ') => Some(Tail::flat(true, true, true)),
        SetE::Numbers('ℝ' | 'ℚ') => Some(Tail::flat(true, true, false)),
        SetE::Interval { lo, hi, .. } => Some(Tail::flat(endpoint(hi)? == f64::INFINITY, endpoint(lo)? == f64::NEG_INFINITY, false)),
        SetE::Named(n) => tail(&crate::expand::set_def(n)?),
        SetE::Union(a, b) => two(a, b).and_then(|(a, b)| a.with(&b, a.whole && b.whole, |x, y| x || y)),
        SetE::Inter(a, b) => two(a, b).and_then(|(a, b)| a.with(&b, a.whole || b.whole, |x, y| x && y)),
        SetE::Diff(a, b) => two(a, b).and_then(|(a, b)| a.with(&b, a.whole, |x, y| x && !y)),
        SetE::SymDiff(a, b) => two(a, b).and_then(|(a, b)| a.with(&b, a.whole && b.whole, |x, y| x != y)),
        SetE::Complement(a) => tail(a).map(|t| t.not()),
        SetE::Builder { point: Expr::Var(v), cond } => condition(cond, v),
        SetE::Builder { point, cond } => {
            let mut names = Vec::new();
            point.collect_vars(&mut names);
            names.sort();
            names.dedup();
            names.retain(|n| !crate::expand::sliders().contains_key(n) && !crate::expand::is_defined(n));
            let [v] = &names[..] else { return None };
            let t = condition(cond, v).filter(|t| t.whole)?;
            let (a, b) = affine(point, v)?;
            let (a, b) = (whole(a)?, whole(b)?);
            if a == 0 {
                return Some(Tail::flat(false, false, true));
            }
            let p = a.unsigned_abs().checked_mul(t.period).filter(|p| *p <= LONGEST)?;
            let mut out = Tail { period: p, up: vec![false; p as usize], down: vec![false; p as usize], whole: true };
            for r in 0..t.period {
                let at = (a * r as i64 + b).rem_euclid(p as i64) as usize;
                let (up, down) = if a > 0 { (t.up[r as usize], t.down[r as usize]) } else { (t.down[r as usize], t.up[r as usize]) };
                out.up[at] |= up;
                out.down[at] |= down;
            }
            Some(out)
        }
        _ => None,
    }
}

/// 整数の集合が無限か（決められなければ None）
pub(super) fn infinite(s: &SetE) -> Option<bool> {
    tail(s).filter(|t| t.whole).map(|t| t.endless())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn far_ends() {
        let at = |t: &str| infinite(&crate::parser::parse_set(t, &[]).unwrap_or_else(|e| panic!("{t}: {e}")));
        for t in ["ℕ", "ℤ", "ℕ∖⦃1,2⦄", "⦃2n∣n∈ℕ⦄", "ℕ∖⦃2n∣n∈ℕ⦄", "⦃n∣(n∈ℤ)∧( mod (n,3)=1)⦄", "⦃1-3n∣n∈ℕ⦄", "ℤ∖ℕ", "⦃n∣(n∈ℤ)∧(n<4)⦄", "⦃2n∣n∈ℕ⦄∩⦃3n∣n∈ℕ⦄", "ℤ∩[1,∞)"] {
            assert_eq!(at(t), Some(true), "{t}");
        }
        for t in ["⦃1,2⦄", "∅", "ℕ∖ℤ", "⦃n∣(n∈ℕ)∧(n<4)⦄", "⦃2n∣n∈ℕ⦄∩⦃2n+1∣n∈ℕ⦄", "ℕ∩(-∞,5]", "ℕ∖(⦃2n∣n∈ℕ⦄∪⦃2n-1∣n∈ℕ⦄)", "⦃n∣(n∈ℤ)∧( mod (n,3)=5)⦄"] {
            assert_eq!(at(t), Some(false), "{t}");
        }
        // 整数でない数の入る集合・平方数は決めない
        for t in ["[0,1]", "ℝ", "⦃n^(2)∣n∈ℕ⦄", "⦃((n)/(2))∣n∈ℕ⦄"] {
            assert_eq!(at(t), None, "{t}");
        }
    }
}
