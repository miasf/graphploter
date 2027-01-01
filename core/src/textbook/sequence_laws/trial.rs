//! 決まった数列を入れて、文の部品の真偽を調べる（反例を探す側）。値の決まらないもの・誤差に埋もれるものは None。

use super::germ::{End, Germ, Size, Turns, ONE};
use super::{Atom, Word};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr, Rel};

/// 反例に使う数列: 見せる式・偶数番と奇数番の大きさ・番号の値
pub(super) struct Sample {
    pub text: &'static str,
    turns: Turns,
    at: fn(f64) -> f64,
}

fn t(r: f64, p: f64, c: f64) -> Germ {
    Germ::term(Size { r, p, q: 0.0 }, c)
}

fn sign(n: f64) -> f64 {
    if n.rem_euclid(2.0) == 0.0 { 1.0 } else { -1.0 }
}

/// 反例に試す数列。よく使うものから
pub(super) fn samples() -> Vec<Sample> {
    let same = Turns::both;
    let turn = |p: f64| Turns(t(0.0, p, 1.0), t(0.0, p, -1.0));
    let half = 0.5f64.ln();
    let slow = Germ::index().at(1.0, 1.0).and_then(|n| n.mul(&n.ln()?).pow(-1.0)).unwrap_or_else(|| Germ::num(0.0));
    vec![
        Sample { text: "(−1)^n", turns: turn(0.0), at: sign },
        Sample { text: "1/n", turns: same(t(0.0, -1.0, 1.0)), at: |n| 1.0 / n },
        Sample { text: "(−1)^n/n", turns: turn(-1.0), at: |n| sign(n) / n },
        Sample { text: "(−1)^n/√n", turns: turn(-0.5), at: |n| sign(n) / n.sqrt() },
        Sample { text: "1", turns: same(Germ::num(1.0)), at: |_| 1.0 },
        Sample { text: "n", turns: same(Germ::index()), at: |n| n },
        Sample { text: "1/n²", turns: same(t(0.0, -2.0, 1.0)), at: |n| 1.0 / (n * n) },
        Sample { text: "−1", turns: same(Germ::num(-1.0)), at: |_| -1.0 },
        Sample { text: "−n", turns: same(t(0.0, 1.0, -1.0)), at: |n| -n },
        Sample { text: "−(−1)^n", turns: Turns(Germ::num(-1.0), Germ::num(1.0)), at: |n| -sign(n) },
        Sample { text: "1/2ⁿ", turns: same(t(half, 0.0, 1.0)), at: |n| 0.5f64.powf(n) },
        Sample { text: "1 + 1/n", turns: same(Germ::num(1.0).add(&t(0.0, -1.0, 1.0))), at: |n| 1.0 + 1.0 / n },
        Sample { text: "0", turns: same(Germ::num(0.0)), at: |_| 0.0 },
        Sample { text: "2", turns: same(Germ::num(2.0)), at: |_| 2.0 },
        Sample { text: "1/√n", turns: same(t(0.0, -0.5, 1.0)), at: |n| 1.0 / n.sqrt() },
        Sample { text: "−1/n", turns: same(t(0.0, -1.0, -1.0)), at: |n| -1.0 / n },
        Sample { text: "2 − 1/n", turns: same(Germ::num(2.0).add(&t(0.0, -1.0, -1.0))), at: |n| 2.0 - 1.0 / n },
        Sample { text: "1 − 1/(n + 1)", turns: same(Germ::index().at(1.0, 1.0).and_then(|n| n.pow(-1.0)).map_or_else(|| Germ::num(1.0), |g| Germ::num(1.0).add(&g.scale(-1.0)))), at: |n| 1.0 - 1.0 / (n + 1.0) },
        Sample { text: "√n", turns: same(t(0.0, 0.5, 1.0)), at: f64::sqrt },
        Sample { text: "(1 + (−1)^n)/2", turns: Turns(Germ::num(1.0), Germ::num(0.0)), at: |n| (1.0 + sign(n)) / 2.0 },
        Sample { text: "(1 − (−1)^n)/2", turns: Turns(Germ::num(0.0), Germ::num(1.0)), at: |n| (1.0 - sign(n)) / 2.0 },
        Sample { text: "(−1)^n n", turns: turn(1.0), at: |n| sign(n) * n },
        Sample { text: "1/((n+1) ln(n+1))", turns: same(slow), at: |n| 1.0 / ((n + 1.0) * (n + 1.0).ln()) },
        Sample { text: "2ⁿ", turns: same(t(-half, 0.0, 1.0)), at: |n| 2f64.powf(n) },
        Sample { text: "(−1/2)ⁿ", turns: Turns(t(half, 0.0, 1.0), t(half, 0.0, -1.0)), at: |n| sign(n) * 0.5f64.powf(n) },
        Sample { text: "2 + (−1)^n", turns: Turns(Germ::num(3.0), Germ::num(1.0)), at: |n| 2.0 + sign(n) },
    ]
}

/// 数列の名前 → 数列、文字 → 値
pub(super) struct Given<'a> {
    pub sequences: Vec<(&'a str, &'a Sample)>,
    pub letters: Vec<(String, f64)>,
}

/// 辺の値
#[derive(Debug, Clone, Copy, PartialEq)]
enum Val {
    At(End),
    /// 極限・和が無い
    Missing,
}

fn size(e: End) -> f64 {
    match e {
        End::At(v) => v,
        End::Up => f64::INFINITY,
        End::Down => f64::NEG_INFINITY,
    }
}

/// 番号 `n` の整数の 1 次式 $\lambda n+c$
pub(super) fn linear(e: &Expr, n: &str) -> Option<(i64, i64)> {
    Some(match e {
        Expr::Num(v) if v.fract() == 0.0 && v.abs() < 1e6 => (0, *v as i64),
        Expr::Var(v) if v == n => (1, 0),
        Expr::Neg(a) => linear(a, n).map(|(l, c)| (-l, -c))?,
        Expr::Bin(op, a, b) => {
            let ((l, c), (m, d)) = (linear(a, n)?, linear(b, n)?);
            match op {
                BinOp::Add => (l + m, c + d),
                BinOp::Sub => (l - m, c - d),
                BinOp::Mul if l == 0 => (c * m, c * d),
                BinOp::Mul if m == 0 => (l * d, c * d),
                _ => return None,
            }
        }
        _ => return None,
    })
}

impl Given<'_> {
    fn letter(&self, n: &str) -> Option<f64> {
        self.letters.iter().find(|l| l.0 == n).map(|l| l.1)
    }

    fn sample(&self, n: &str) -> Option<&Sample> {
        self.sequences.iter().find(|s| s.0 == n).map(|s| s.1)
    }

    /// 番号の値を決めた式の値
    fn number(&self, e: &Expr, at: &[(&str, f64)]) -> Option<f64> {
        let go = |e: &Expr| self.number(e, at);
        let v = match e {
            Expr::Num(v) => *v,
            Expr::Const(Constant::Pi) => std::f64::consts::PI,
            Expr::Const(Constant::E) => std::f64::consts::E,
            Expr::Var(v) => at.iter().rev().find(|a| a.0 == v).map(|a| a.1).or_else(|| self.letter(v))?,
            Expr::Neg(a) => -go(a)?,
            Expr::Bin(op, a, b) => {
                let (a, b) = (go(a)?, go(b)?);
                match op {
                    BinOp::Add => a + b,
                    BinOp::Sub => a - b,
                    BinOp::Mul => a * b,
                    BinOp::Div if b != 0.0 => a / b,
                    BinOp::Div => return None,
                    BinOp::Pow => a.powf(b),
                }
            }
            Expr::Call(f, v) => {
                let v: Vec<f64> = v.iter().map(go).collect::<Option<_>>()?;
                match (f, v.as_slice()) {
                    (Func::Abs, [a]) => a.abs(),
                    (Func::Sqrt, [a]) => a.sqrt(),
                    (Func::Surd, [a, k]) if *a >= 0.0 => a.powf(1.0 / k),
                    (Func::Ln, [a]) => a.ln(),
                    (Func::Exp, [a]) => a.exp(),
                    (Func::Sin, [a]) => a.sin(),
                    (Func::Cos, [a]) => a.cos(),
                    (Func::Max, [a, b]) => a.max(*b),
                    (Func::Min, [a, b]) => a.min(*b),
                    _ => return None,
                }
            }
            Expr::Index { name, index } => {
                let n = go(index)?;
                if n < 1.0 || n.fract() != 0.0 {
                    return None;
                }
                (self.sample(name)?.at)(n)
            }
            Expr::Binder { op, var, args, body } if op == "sum" => {
                let [lo, hi] = args.as_slice() else { return None };
                let (lo, hi) = (go(lo)?, go(hi)?);
                if !(hi - lo < 1e4) {
                    return None;
                }
                let mut total = 0.0;
                let mut k = lo;
                while k <= hi {
                    let mut at = at.to_vec();
                    at.push((var, k));
                    total += self.number(body, &at)?;
                    k += 1.0;
                }
                total
            }
            _ => return None,
        };
        v.is_finite().then_some(v)
    }

    /// 番号 `n` の式の、$n\to\infty$ での大きさ
    fn turns(&self, e: &Expr, n: &str) -> Option<Turns> {
        let go = |e: &Expr| self.turns(e, n);
        if !uses(e, n) {
            return self.number(e, &[]).or_else(|| self.finite(e)).map(|v| Turns::both(Germ::num(v)));
        }
        match e {
            Expr::Var(_) => Some(Turns::both(Germ::index())),
            Expr::Neg(a) => go(a)?.one(|g| Some(g.scale(-1.0))),
            Expr::Bin(op, a, b) => match op {
                BinOp::Add => go(a)?.two(&go(b)?, |x, y| Some(x.add(y))),
                BinOp::Sub => go(a)?.two(&go(b)?, |x, y| Some(x.add(&y.scale(-1.0)))),
                BinOp::Mul => go(a)?.two(&go(b)?, |x, y| Some(x.mul(y))),
                BinOp::Div => go(a)?.two(&go(b)?, |x, y| Some(x.mul(&y.pow(-1.0)?))),
                BinOp::Pow => {
                    if !uses(b, n) {
                        let k = self.number(b, &[])?;
                        return go(a)?.one(|g| g.pow(k));
                    }
                    if !uses(a, n) {
                        let base = self.number(a, &[])?;
                        if base < 0.0 {
                            let (l, c) = linear(b, n)?;
                            let size = Turns::both(Germ::index().scale(l as f64).add(&Germ::num(c as f64)).scale((-base).ln()).exp()?);
                            let odd = |k: i64| if (l * k + c).rem_euclid(2) == 0 { 1.0 } else { -1.0 };
                            return Some(Turns(size.0.scale(odd(0)), size.1.scale(odd(1))));
                        }
                        (base > 0.0).then_some(())?;
                        return go(b)?.one(|g| g.scale(base.ln()).exp());
                    }
                    go(a)?.two(&go(b)?, |x, y| x.ln()?.mul(y).exp())
                }
            },
            Expr::Call(f, v) => match (f, v.as_slice()) {
                (Func::Abs, [a]) => go(a)?.one(|g| Some(g.scale(f64::from(g.sign()?)))),
                (Func::Sqrt, [a]) => go(a)?.one(|g| if g.sign() == Some(-1) { None } else { g.pow(0.5) }),
                (Func::Surd, [a, k]) => {
                    let inner = go(a)?;
                    // 中身が 0 の番号は、根も 0
                    let zero = |g: &Germ| g.sign() == Some(0);
                    inner.two(&go(k)?, |g, k| if zero(g) { Some(Germ::num(0.0)) } else { g.ln()?.mul(&k.pow(-1.0)?).exp() })
                }
                (Func::Ln, [a]) => go(a)?.one(Germ::ln),
                (Func::Exp, [a]) => go(a)?.one(Germ::exp),
                (Func::Sin, [a]) => go(a)?.one(|g| g.smooth(|x| [x.sin(), x.cos(), -x.sin(), -x.cos(), x.sin()])),
                (Func::Cos, [a]) => go(a)?.one(|g| g.smooth(|x| [x.cos(), -x.sin(), -x.cos(), x.sin(), x.cos()])),
                (Func::Max | Func::Min, [a, b]) => go(a)?.two(&go(b)?, |x, y| {
                    let first = x.add(&y.scale(-1.0)).sign()? >= 0;
                    Some(if first == (*f == Func::Max) { x.clone() } else { y.clone() })
                }),
                _ => None,
            },
            Expr::Index { name, index } => {
                let (l, c) = linear(index, n)?;
                self.sample(name)?.turns.at(l, c)
            }
            Expr::Binder { op, var, args, body } if op == "sum" && !uses(body, n) => {
                let [lo, hi] = args.as_slice() else { return None };
                linear(lo, n).filter(|l| l.0 == 0)?;
                let (l, c) = linear(hi, n).filter(|h| h.0 > 0)?;
                partial(&self.turns(body, var)?)?.at(l, c)
            }
            _ => None,
        }
    }

    /// 番号の残らない辺の値
    fn value(&self, e: &Expr) -> Option<Val> {
        let at = |v: Option<f64>| v.map(|v| Val::At(End::At(v)));
        match e {
            Expr::Num(v) if v.is_infinite() => Some(Val::At(if *v > 0.0 { End::Up } else { End::Down })),
            Expr::Binder { op, var, args, body } if op == "lim" => {
                let t = self.turns(body, var)?;
                Some(match args.get(1) {
                    Some(s) => {
                        let (hi, lo) = t.ends()?;
                        Val::At(if matches!(s, Expr::Num(_)) { hi } else { lo })
                    }
                    None => t.limit()?.map_or(Val::Missing, Val::At),
                })
            }
            Expr::Binder { op, var, args, body } if op == "sum" && endless(e) => {
                let t = self.turns(body, var)?;
                let from = self.number(args.first()?, &[])?;
                if t.converges()? {
                    return at(self.total(body, var, from, &t));
                }
                Some(match t.sum_sign()? {
                    1 => Val::At(End::Up),
                    -1 => Val::At(End::Down),
                    _ => Val::Missing,
                })
            }
            Expr::Op { op, args } if op == "choicesup" || op == "choiceinf" => {
                let [Expr::Var(n), _, body] = args.as_slice() else { return None };
                let up = op == "choicesup";
                let (hi, lo) = self.turns(body, n)?.ends()?;
                let end = size(if up { hi } else { lo });
                let all: Vec<f64> = (1..=200).map(|k| self.number(body, &[(n, f64::from(k))])).collect::<Option<_>>()?;
                let best = all.into_iter().fold(end, |a, b| if up { a.max(b) } else { a.min(b) });
                Some(Val::At(if best == f64::INFINITY { End::Up } else if best == f64::NEG_INFINITY { End::Down } else { End::At(best) }))
            }
            Expr::Neg(a) => Some(match self.value(a)? {
                Val::At(End::At(v)) => Val::At(End::At(-v)),
                Val::At(End::Up) => Val::At(End::Down),
                Val::At(End::Down) => Val::At(End::Up),
                Val::Missing => Val::Missing,
            }),
            Expr::Bin(op, a, b) if holds_ends(e) => {
                let (Val::At(a), Val::At(b)) = (self.value(a)?, self.value(b)?) else { return Some(Val::Missing) };
                let (a, b) = (size(a), size(b));
                let v = match op {
                    BinOp::Add => a + b,
                    BinOp::Sub => a - b,
                    BinOp::Mul => a * b,
                    BinOp::Div if b == 0.0 => return Some(Val::Missing),
                    BinOp::Div => a / b,
                    BinOp::Pow => a.powf(b),
                };
                // ∞ − ∞・0·∞
                v.is_nan().then_some(Val::Missing).or(Some(Val::At(if v == f64::INFINITY { End::Up } else if v == f64::NEG_INFINITY { End::Down } else { End::At(v) })))
            }
            Expr::Call(Func::Abs, v) if holds_ends(e) => match self.value(&v[0])? {
                Val::At(x) => Some(Val::At(if size(x).is_infinite() { End::Up } else { End::At(size(x).abs()) })),
                Val::Missing => Some(Val::Missing),
            },
            _ if holds_ends(e) => None,
            _ => at(self.number(e, &[])),
        }
    }

    /// 番号の残らない式の、有限な値
    pub fn finite(&self, e: &Expr) -> Option<f64> {
        match self.value(e)? {
            Val::At(End::At(v)) => Some(v),
            _ => None,
        }
    }

    /// 数列の無い式の極限。値が ±∞ なら無限大、極限が無ければ Some(None)
    pub fn goes(&self, e: &Expr, n: &str) -> Option<Option<f64>> {
        Some(self.turns(e, n)?.limit()?.map(size))
    }

    /// 速く収束する級数の和（遅いものは None）
    fn total(&self, body: &Expr, n: &str, from: f64, t: &Turns) -> Option<f64> {
        let quick = t.one(|g| (g.end() == Some(End::At(0.0)) && g.scale(1.0).mul(&Germ::index().pow(30.0)?).end() == Some(End::At(0.0)) || g.sign() == Some(0)).then(|| g.clone())).is_some();
        quick.then_some(())?;
        (0..200).map(|k| self.number(body, &[(n, from + f64::from(k))])).sum::<Option<f64>>()
    }

    /// 部品の真偽
    pub fn holds(&self, a: &Atom) -> Option<bool> {
        match a {
            Atom::Chain(es, rels, n) => {
                let mut all = true;
                for (k, r) in rels.iter().enumerate() {
                    let pair = match n {
                        Some(n) => self.every(&es[k], *r, &es[k + 1], n),
                        None => self.compared(&es[k], *r, &es[k + 1]),
                    };
                    match pair {
                        Some(false) => return Some(false),
                        Some(true) => {}
                        None => all = false,
                    }
                }
                all.then_some(true)
            }
            Atom::Differ(a, b, Some(n)) => {
                let d = Expr::Bin(BinOp::Sub, Box::new(a.clone()), Box::new(b.clone()));
                for k in 1..=40 {
                    if self.number(&d, &[(n, f64::from(k))])?.abs() < 1e-12 {
                        return Some(false);
                    }
                }
                let t = self.turns(&d, n)?;
                Some(t.0.sign()? != 0 && t.1.sign()? != 0)
            }
            Atom::Differ(a, b, None) => self.compared(a, Rel::Eq, b).map(|t| !t),
            Atom::Said(e, n, word) => {
                let t = self.turns(e, n)?;
                let steps = |f: &dyn Fn(f64, f64) -> bool| -> Option<bool> {
                    let v: Vec<f64> = (1..=60).map(|k| self.number(e, &[(n, f64::from(k))])).collect::<Option<_>>()?;
                    Some(v.windows(2).all(|w| f(w[0], w[1])))
                };
                let tiny = |a: f64| 1e-13 * a.abs();
                match word {
                    Word::Converges => t.limit().map(|l| matches!(l, Some(End::At(_)))),
                    Word::Bounded | Word::Above | Word::Below => {
                        let (hi, lo) = t.ends()?;
                        Some((*word == Word::Below || hi != End::Up) && (*word == Word::Above || lo != End::Down))
                    }
                    Word::Up => steps(&|a, b| b >= a - tiny(a)),
                    Word::Down => steps(&|a, b| b <= a + tiny(a)),
                    Word::Sum => t.converges(),
                    Word::Absolute => t.absolutely(),
                    Word::Conditional => Some(t.converges()? && !t.absolutely()?),
                }
            }
            Atom::Not(a) => self.holds(a).map(|t| !t),
            Atom::Frequent(e, n) => {
                // 下極限 |e| = 0
                let t = self.turns(e, n)?.one(|g| Some(g.scale(f64::from(g.sign()?))))?;
                Some(t.ends()?.1 == End::At(0.0))
            }
            Atom::Finally(e, n) => {
                let t = self.turns(e, n)?;
                Some(t.0.sign()? == 0 && t.1.sign()? == 0)
            }
        }
    }

    /// 番号の残らない 2 つの辺。極限の無い辺があれば偽
    fn compared(&self, l: &Expr, r: Rel, e: &Expr) -> Option<bool> {
        let (a, b) = (self.value(l)?, self.value(e)?);
        let (Val::At(a), Val::At(b)) = (a, b) else {
            // 両辺が式のときの「極限が無い」は、成り立つとも成り立たないとも言わない
            let plain = |e: &Expr| !holds_ends(e);
            return (plain(l) || plain(e)).then_some(false);
        };
        let (a, b) = (size(a), size(b));
        if a.is_infinite() || b.is_infinite() {
            return Some(match r {
                Rel::Eq => a == b,
                Rel::Lt => a < b,
                Rel::Le => a <= b,
                Rel::Gt => a > b,
                Rel::Ge => a >= b,
            });
        }
        let gap = (a - b) / (1.0 + a.abs() + b.abs());
        let same = gap.abs() < 1e-9;
        (same || gap.abs() > 1e-6).then_some(match r {
            Rel::Eq => same,
            Rel::Lt => !same && gap < 0.0,
            Rel::Le => same || gap < 0.0,
            Rel::Gt => !same && gap > 0.0,
            Rel::Ge => same || gap > 0.0,
        })
    }

    /// どの番号でも `l r e` か: 初めの番号は値で、その先は大きさで
    fn every(&self, l: &Expr, r: Rel, e: &Expr, n: &str) -> Option<bool> {
        let d = Expr::Bin(BinOp::Sub, Box::new(l.clone()), Box::new(e.clone()));
        let fits = |s: i8| match r {
            Rel::Eq => s == 0,
            Rel::Lt => s < 0,
            Rel::Le => s <= 0,
            Rel::Gt => s > 0,
            Rel::Ge => s >= 0,
        };
        for k in 1..=40 {
            let at = [(n, f64::from(k))];
            let (a, b) = (self.number(l, &at)?, self.number(e, &at)?);
            let gap = a - b;
            let s = if gap.abs() <= 1e-12 * (a.abs() + b.abs()) { 0 } else if gap > 0.0 { 1 } else { -1 };
            if !fits(s) {
                return Some(false);
            }
        }
        let t = self.turns(&d, n)?;
        Some(fits(t.0.sign()?) && fits(t.1.sign()?))
    }
}

/// 部分和 $\sum_{k\le n}$ の大きさ（定数の分は分からないので、大きくなる和だけ）
fn partial(t: &Turns) -> Option<Turns> {
    let mean = t.0.add(&t.1).scale(0.5);
    let grown = mean.grown()?;
    let top = [&t.0, &t.1].iter().filter_map(|g| g.power()).fold(0.0f64, f64::max);
    Some(Turns::both(grown.add(&Germ::bounded_by(Size { p: top, ..ONE }))))
}

impl Germ {
    /// いちばん大きい項が $n^p$ の形なら p
    fn power(&self) -> Option<f64> {
        self.leading().filter(|s| s.0.r == 0.0).map(|s| s.0.p)
    }

    /// $\sum_{k\le n}ck^p$ の主な項
    fn grown(&self) -> Option<Germ> {
        let Some((s, c)) = self.leading() else { return Some(Germ::num(0.0)) };
        if s.r.abs() > 1e-12 || s.q != 0.0 {
            return (s.r < 0.0 || s.summable()).then(|| Germ::num(0.0));
        }
        if (s.p + 1.0).abs() < 1e-12 {
            return Some(Germ::term(Size { q: 1.0, ..ONE }, c));
        }
        if s.p < -1.0 {
            return Some(Germ::num(0.0));
        }
        let main = Germ::term(Size { p: s.p + 1.0, ..ONE }, c / (s.p + 1.0));
        // 次の項の和の大きさ
        let next = self.second().map_or(s.p - 1.0, |t| t.p);
        Some(if next > -1.0 { main.add(&Germ::bounded_by(Size { p: next + 1.0, ..ONE })) } else { main.add(&Germ::bounded_by(Size { q: 1.0, ..ONE })) })
    }
}

/// 中に極限・∞ までの和・上限があるか
pub(super) fn holds_ends(e: &Expr) -> bool {
    let hit = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        hit.set(hit.get() || endless(x));
        None
    });
    hit.get()
}

pub(super) fn endless(x: &Expr) -> bool {
    match x {
        Expr::Num(v) => v.is_infinite(),
        Expr::Binder { op, args, .. } => op == "lim" || op == "sum" && matches!(args.get(1), Some(Expr::Num(v)) if v.is_infinite()),
        Expr::Op { op, .. } => op == "choicesup" || op == "choiceinf",
        _ => false,
    }
}

/// 番号 `n` が、束縛されずに出てくるか
pub(super) fn uses(e: &Expr, n: &str) -> bool {
    e.uses_var(n)
}
