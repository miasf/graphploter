//! 分数のままの計算と、範囲の計算（文書 26 の SN9）。有限の入力の像で、同じ値・条件の = と < を丸めなしに決める。

use crate::eval::Params;
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};

/// 既約の分数（分母は正）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) struct Q {
    n: i128,
    d: i128,
}

/// 式の値: 分数・値が無い（0 で割るなど）・分数では計算できない（√2・大きすぎる数）
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Value {
    Exact(Q),
    Undefined,
    Unknown,
}

use Value::{Exact, Undefined, Unknown};

fn gcd(a: i128, b: i128) -> i128 {
    let (mut a, mut b) = (a.unsigned_abs(), b.unsigned_abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a as i128
}

/// 桁あふれは「計算できない」
fn known(v: Option<Q>) -> Value {
    v.map_or(Unknown, Exact)
}

impl Q {
    pub fn int(n: i64) -> Q {
        Q { n: i128::from(n), d: 1 }
    }

    fn new(n: i128, d: i128) -> Option<Q> {
        if n == i128::MIN || d == i128::MIN || d == 0 {
            return None;
        }
        let g = gcd(n, d) * d.signum();
        Some(Q { n: n / g, d: d / g })
    }

    /// 書いた小数（0.1 → 1/10）
    pub fn literal(v: f64) -> Option<Q> {
        if v.fract() == 0.0 && v.abs() < 1e18 {
            return Some(Q { n: v as i128, d: 1 });
        }
        if !v.is_finite() || v.abs() >= 1e18 || v.abs() < 1e-15 {
            return None;
        }
        let text = format!("{v}");
        let (whole, rest) = text.split_once('.')?;
        Q::new(format!("{whole}{rest}").parse().ok()?, 10i128.checked_pow(rest.len() as u32)?)
    }

    pub fn is_integer(self) -> bool {
        self.d == 1
    }

    pub fn to_f64(self) -> f64 {
        self.n as f64 / self.d as f64
    }

    pub fn cmp(self, o: Q) -> Option<std::cmp::Ordering> {
        if self.d == o.d {
            return Some(self.n.cmp(&o.n));
        }
        Some(self.n.checked_mul(o.d)?.cmp(&o.n.checked_mul(self.d)?))
    }

    fn add(self, o: Q) -> Option<Q> {
        if self.d == 1 && o.d == 1 {
            return Some(Q { n: self.n.checked_add(o.n)?, d: 1 });
        }
        Q::new(self.n.checked_mul(o.d)?.checked_add(o.n.checked_mul(self.d)?)?, self.d.checked_mul(o.d)?)
    }

    fn neg(self) -> Q {
        Q { n: -self.n, d: self.d }
    }

    fn mul(self, o: Q) -> Option<Q> {
        let n = self.n.checked_mul(o.n)?;
        if self.d == 1 && o.d == 1 {
            return Some(Q { n, d: 1 });
        }
        Q::new(n, self.d.checked_mul(o.d)?)
    }

    fn div(self, o: Q) -> Option<Q> {
        Q::new(self.n.checked_mul(o.d)?, self.d.checked_mul(o.n)?)
    }

    fn floor(self) -> Q {
        Q { n: self.n.div_euclid(self.d), d: 1 }
    }

    /// 分数の平方数の平方根
    fn sqrt(self) -> Option<Q> {
        let root = |v: i128| {
            let r = (v as f64).sqrt().round() as i128;
            (r.checked_mul(r) == Some(v)).then_some(r)
        };
        Some(Q { n: root(self.n)?, d: root(self.d)? })
    }

    fn pow(self, e: Q) -> Value {
        if !e.is_integer() {
            // x^(1/2) は平方数だけ
            return if e == (Q { n: 1, d: 2 }) && self.n >= 0 { known(self.sqrt()) } else { Unknown };
        }
        if self.n == 0 && e.n <= 0 {
            return if e.n < 0 { Undefined } else { Unknown };
        }
        let Ok(k) = u32::try_from(e.n.unsigned_abs()) else { return Unknown };
        let (Some(n), Some(d)) = (self.n.checked_pow(k), self.d.checked_pow(k)) else { return Unknown };
        known(if e.n >= 0 { Q::new(n, d) } else { Q::new(d, n) })
    }
}

/// 名前を番号にした式
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Node {
    Number(Q),
    /// 分数でない定数（π・e・√2 の値）
    Real(f64),
    Var(usize),
    Neg(Box<Node>),
    Bin(BinOp, Box<Node>, Box<Node>),
    Call(Func, Vec<Node>),
    /// 分数でも範囲でも計算しない式
    Other,
}

/// 下の端と上の端（±∞ でもよい）
pub(super) type Range = (f64, f64);

const ALL: Range = (f64::NEG_INFINITY, f64::INFINITY);

/// 丸めの分だけ外へ広げる。NaN（∞ − ∞ など）は、その側の端が分からない
fn wide(lo: f64, hi: f64) -> Range {
    let pad = |x: f64| 1e-12 * x.abs() + f64::MIN_POSITIVE;
    (
        if lo.is_nan() { f64::NEG_INFINITY } else if lo.is_finite() { lo - pad(lo) } else { lo },
        if hi.is_nan() { f64::INFINITY } else if hi.is_finite() { hi + pad(hi) } else { hi },
    )
}

impl Node {
    pub fn new(e: &Expr, names: &[String], params: &Params) -> Node {
        let go = |e: &Expr| Node::new(e, names, params);
        let number = |v: f64| Q::literal(v).map_or(Node::Real(v), Node::Number);
        match e {
            Expr::Num(v) => number(*v),
            Expr::Const(Constant::Pi) => Node::Real(std::f64::consts::PI),
            Expr::Const(Constant::E) => Node::Real(std::f64::consts::E),
            Expr::Var(n) => match (names.iter().position(|m| m == n), params.get(n)) {
                (Some(k), _) => Node::Var(k),
                (None, Some(v)) if v.im == 0.0 => number(v.re),
                _ => Node::Other,
            },
            Expr::Neg(a) => Node::Neg(Box::new(go(a))),
            Expr::Bin(op, a, b) => Node::Bin(*op, Box::new(go(a)), Box::new(go(b))),
            Expr::Call(f, args) => Node::Call(*f, args.iter().map(go).collect()),
            _ => Node::Other,
        }
    }

    /// 分数の値。`at` は変数の値（分数でなければ None）
    pub fn value(&self, at: &[Option<Q>]) -> Value {
        let two = |a: &Node, b: &Node| match (a.value(at), b.value(at)) {
            (Exact(a), Exact(b)) => Ok((a, b)),
            (Undefined, _) | (_, Undefined) => Err(Undefined),
            _ => Err(Unknown),
        };
        match self {
            Node::Number(q) => Exact(*q),
            Node::Var(k) => known(at[*k]),
            Node::Neg(a) => match a.value(at) {
                Exact(a) => Exact(a.neg()),
                v => v,
            },
            Node::Bin(op, a, b) => {
                let (a, b) = match two(a, b) {
                    Ok(v) => v,
                    Err(v) => return v,
                };
                match op {
                    BinOp::Add => known(a.add(b)),
                    BinOp::Sub => known(a.add(b.neg())),
                    BinOp::Mul => known(a.mul(b)),
                    BinOp::Div if b.n == 0 => Undefined,
                    BinOp::Div => known(a.div(b)),
                    BinOp::Pow => a.pow(b),
                }
            }
            Node::Call(f, args) => match args.as_slice() {
                [a] => {
                    let a = match a.value(at) {
                        Exact(a) => a,
                        v => return v,
                    };
                    match f {
                        Func::Abs => Exact(Q { n: a.n.abs(), d: a.d }),
                        Func::Floor => Exact(a.floor()),
                        Func::Ceil => Exact(a.neg().floor().neg()),
                        Func::Sign => Exact(Q { n: a.n.signum(), d: 1 }),
                        Func::Sqrt if a.n < 0 => Unknown,
                        Func::Sqrt => known(a.sqrt()),
                        _ => Unknown,
                    }
                }
                [a, b] => {
                    let (a, b) = match two(a, b) {
                        Ok(v) => v,
                        Err(v) => return v,
                    };
                    let less = || a.cmp(b).map(|o| o.is_lt());
                    match f {
                        Func::Min => less().map_or(Unknown, |l| Exact(if l { a } else { b })),
                        Func::Max => less().map_or(Unknown, |l| Exact(if l { b } else { a })),
                        Func::Mod if b.n == 0 => Undefined,
                        // a − b⌊a/b⌋
                        Func::Mod => known(a.div(b).and_then(|q| a.add(b.mul(q.floor())?.neg()))),
                        Func::Gcd if a.is_integer() && b.is_integer() => Exact(Q { n: gcd(a.n, b.n), d: 1 }),
                        Func::Lcm if a.is_integer() && b.is_integer() => {
                            let g = gcd(a.n, b.n);
                            if g == 0 { Exact(Q { n: 0, d: 1 }) } else { known((a.n / g).checked_mul(b.n).and_then(|n| Q::new(n.checked_abs()?, 1))) }
                        }
                        _ => Unknown,
                    }
                }
                _ => Unknown,
            },
            Node::Real(_) | Node::Other => Unknown,
        }
    }

    /// 変数が範囲 `at` の中を動くときの、値の範囲（広めでよい。分からなければ全部）
    pub fn range(&self, at: &[Range]) -> Range {
        let mul = |a: Range, b: Range| {
            // 0 · ∞ は 0（端が ∞ でも、変数の値はいつも有限）
            let p = |x: f64, y: f64| if x == 0.0 || y == 0.0 { 0.0 } else { x * y };
            let v = [p(a.0, b.0), p(a.0, b.1), p(a.1, b.0), p(a.1, b.1)];
            wide(v.iter().copied().fold(f64::INFINITY, f64::min), v.iter().copied().fold(f64::NEG_INFINITY, f64::max))
        };
        match self {
            Node::Number(q) => {
                let v = q.to_f64();
                if q.is_integer() && v.abs() < 9e15 { (v, v) } else { wide(v, v) }
            }
            Node::Real(v) => wide(*v, *v),
            Node::Var(k) => at[*k],
            Node::Neg(a) => {
                let (lo, hi) = a.range(at);
                (-hi, -lo)
            }
            Node::Bin(op, a, b) => {
                let (x, y) = (a.range(at), b.range(at));
                match op {
                    BinOp::Add => wide(x.0 + y.0, x.1 + y.1),
                    BinOp::Sub => wide(x.0 - y.1, x.1 - y.0),
                    // u·u は 2 乗（$\lvert z\rvert$ を実部と虚部に開いた形。別の量の積とみると、負にもなる）
                    BinOp::Mul if a == b => {
                        let (p, q) = (mul((x.0, x.0), (x.0, x.0)), mul((x.1, x.1), (x.1, x.1)));
                        (if x.0 <= 0.0 && x.1 >= 0.0 { 0.0 } else { p.0.min(q.0) }, p.1.max(q.1))
                    }
                    BinOp::Mul => mul(x, y),
                    BinOp::Div if y.0 > 0.0 || y.1 < 0.0 => mul(x, wide(1.0 / y.1, 1.0 / y.0)),
                    BinOp::Div => ALL,
                    BinOp::Pow => match **b {
                        Node::Number(k) if k.is_integer() && (1..=64).contains(&k.n) => {
                            let (p, q) = (x.0.powi(k.n as i32), x.1.powi(k.n as i32));
                            if k.n % 2 == 1 || x.0 >= 0.0 {
                                wide(p, q)
                            } else if x.1 <= 0.0 {
                                wide(q, p)
                            } else {
                                (0.0, wide(0.0, p.max(q)).1)
                            }
                        }
                        // 正の底の指数関数
                        _ if x.0 > 0.0 && x.0 == x.1 => {
                            let (p, q) = (x.0.powf(y.0), x.0.powf(y.1));
                            wide(p.min(q), p.max(q))
                        }
                        _ => ALL,
                    },
                }
            }
            Node::Call(f, args) => match args.as_slice() {
                [a] => {
                    let (lo, hi) = a.range(at);
                    match f {
                        Func::Abs if lo >= 0.0 => (lo, hi),
                        Func::Abs if hi <= 0.0 => (-hi, -lo),
                        Func::Abs => (0.0, hi.max(-lo)),
                        Func::Sqrt if lo >= 0.0 => wide(lo.sqrt(), hi.sqrt()),
                        Func::Exp => wide(lo.exp(), hi.exp()),
                        Func::Floor | Func::Ceil | Func::Round => (lo - 1.0, hi + 1.0),
                        Func::Sin | Func::Cos => (-1.0, 1.0),
                        _ => ALL,
                    }
                }
                [a, b] => {
                    let (x, y) = (a.range(at), b.range(at));
                    match f {
                        Func::Min => (x.0.min(y.0), x.1.min(y.1)),
                        Func::Max => (x.0.max(y.0), x.1.max(y.1)),
                        Func::Mod if y.0 > 0.0 => (0.0, y.1),
                        Func::Gcd => (0.0, x.1.max(-x.0).max(y.1).max(-y.0)),
                        _ => ALL,
                    }
                }
                _ => ALL,
            },
            Node::Other => ALL,
        }
    }
}
