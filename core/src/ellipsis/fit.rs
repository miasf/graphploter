//! 族の当てはめ（計画 `docs/plan-ellipsis.md` の 2.3 の 2〜4・D4・D5・D6。EL2）。
//!
//! 番号 j = j₀, j₀ + 1, … の値の並びに、一定・等差・等比・べき・逆数の等差・階乗・くり返し・多項式（2 次・3 次）・交互の族を当てる。
//! 値は f64 から分数 [`Q`] に戻して（分母 10⁶ まで・相対 10⁻¹⁵）比べる（0.1 + 0.2 を 0.3 と読む。6 章の「小数の項」）。
//! 族ごとに「最初の自由な数の項で数を決め、残りの項で確かめる」。確かめの項が無い候補は返さない（D4。呼ぶ側が確かめの項 `extra` を足せる）。
//!
//! 族の式の番号はいつも j（0 から。書いた最初の項が j = 0）。式の文字への書き直し（k = j + k₀・2 項ずつまとめた番号）は
//! [`Family::expr`] が 1 次式の番号 [`Index`] で受ける。

use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};

// ---------------------------------------------------------------- 分数

/// 分数（分母は正・約分済み）。i128 であふれたら計算は None
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Q {
    pub n: i128,
    pub d: i128,
}

fn gcd(mut a: i128, mut b: i128) -> i128 {
    a = a.abs();
    b = b.abs();
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

impl Q {
    pub const ZERO: Q = Q { n: 0, d: 1 };
    pub const ONE: Q = Q { n: 1, d: 1 };

    pub fn new(n: i128, d: i128) -> Option<Q> {
        if d == 0 {
            return None;
        }
        let g = gcd(n, d).max(1);
        let (n, d) = (n / g, d / g);
        Some(if d < 0 { Q { n: n.checked_neg()?, d: d.checked_neg()? } } else { Q { n, d } })
    }
    pub fn int(n: i64) -> Q {
        Q { n: n as i128, d: 1 }
    }
    pub fn is_zero(self) -> bool {
        self.n == 0
    }
    pub fn to_f64(self) -> f64 {
        self.n as f64 / self.d as f64
    }
    pub fn add(self, o: Q) -> Option<Q> {
        Q::new(self.n.checked_mul(o.d)?.checked_add(o.n.checked_mul(self.d)?)?, self.d.checked_mul(o.d)?)
    }
    pub fn sub(self, o: Q) -> Option<Q> {
        self.add(o.neg()?)
    }
    pub fn mul(self, o: Q) -> Option<Q> {
        Q::new(self.n.checked_mul(o.n)?, self.d.checked_mul(o.d)?)
    }
    pub fn div(self, o: Q) -> Option<Q> {
        if o.is_zero() {
            return None;
        }
        Q::new(self.n.checked_mul(o.d)?, self.d.checked_mul(o.n)?)
    }
    pub fn neg(self) -> Option<Q> {
        Some(Q { n: self.n.checked_neg()?, d: self.d })
    }
    pub fn recip(self) -> Option<Q> {
        Q::ONE.div(self)
    }
    /// 整数乗（負の指数は逆数の累乗）
    pub fn pow(self, e: i64) -> Option<Q> {
        let base = if e < 0 { self.recip()? } else { self };
        let mut out = Q::ONE;
        for _ in 0..e.unsigned_abs() {
            out = out.mul(base)?;
        }
        Some(out)
    }
    /// 小数の値を分数に戻す（整数はそのまま、ほかは連分数で分母 10⁶ まで・相対 10⁻¹⁵ 以内）
    pub fn from_f64(v: f64) -> Option<Q> {
        if !v.is_finite() {
            return None;
        }
        if v == v.trunc() && v.abs() < 9.0e15 {
            return Some(Q { n: v as i128, d: 1 });
        }
        let (mut h0, mut h1, mut k0, mut k1) = (0i128, 1i128, 1i128, 0i128);
        let mut x = v;
        for _ in 0..64 {
            let a = x.floor();
            if a.abs() > 1e15 {
                return None;
            }
            let ai = a as i128;
            let (h2, k2) = (ai.checked_mul(h1)?.checked_add(h0)?, ai.checked_mul(k1)?.checked_add(k0)?);
            if k2 > 1_000_000 {
                return None;
            }
            (h0, h1, k0, k1) = (h1, h2, k1, k2);
            if (h1 as f64 / k1 as f64 - v).abs() <= 1e-15 * v.abs() {
                return Q::new(h1, k1);
            }
            let frac = x - a;
            if frac == 0.0 {
                break;
            }
            x = 1.0 / frac;
        }
        None
    }
    /// 整数なら i64
    pub fn as_i64(self) -> Option<i64> {
        (self.d == 1).then(|| i64::try_from(self.n).ok()).flatten()
    }
}

/// k!（34! 以上は i128 を超えるので None）
fn factorial(k: i64) -> Option<Q> {
    if !(0..=33).contains(&k) {
        return None;
    }
    let mut out: i128 = 1;
    for i in 2..=k as i128 {
        out = out.checked_mul(i)?;
    }
    Some(Q { n: out, d: 1 })
}

// ---------------------------------------------------------------- 式を作る道具

/// 分数の数の式（整数は Num、ほかは Num / Num。負は Neg）
pub fn q_expr(q: Q) -> Expr {
    if q.n < 0 {
        return Expr::Neg(Box::new(q_expr(Q { n: -q.n, d: q.d })));
    }
    if q.d == 1 {
        Expr::Num(q.n as f64)
    } else {
        Expr::Bin(BinOp::Div, Box::new(Expr::Num(q.n as f64)), Box::new(Expr::Num(q.d as f64)))
    }
}

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

fn call(f: Func, a: Expr) -> Expr {
    Expr::Call(f, vec![a])
}

/// a·x + b（a・b は分数）を、きれいな形の式にする（k、k + 1、2k − 1、\frac{k}{2}、\frac{k+1}{2}）
pub fn lin_expr(a: Q, x: &Expr, b: Q) -> Expr {
    if a.is_zero() {
        return q_expr(b);
    }
    // 分母をそろえる: (p x + r) / q
    let q = a.d.checked_mul(b.d).map(|m| m / gcd(a.d, b.d).max(1));
    if let Some(q) = q.filter(|&q| q > 1) {
        if let (Some(p), Some(r)) = (a.mul(Q { n: q, d: 1 }), b.mul(Q { n: q, d: 1 })) {
            let top = lin_expr(p, x, r);
            return bin(BinOp::Div, top, Expr::Num(q as f64));
        }
    }
    let ax = if a == Q::ONE {
        x.clone()
    } else if a == Q::int(-1) {
        Expr::Neg(Box::new(x.clone()))
    } else if a.n < 0 {
        Expr::Neg(Box::new(bin(BinOp::Mul, q_expr(a.neg().unwrap_or(a)), x.clone())))
    } else {
        bin(BinOp::Mul, q_expr(a), x.clone())
    };
    if b.is_zero() {
        ax
    } else if b.n < 0 {
        match ax {
            Expr::Neg(inner) => Expr::Neg(Box::new(bin(BinOp::Add, *inner, q_expr(b.neg().unwrap_or(b))))),
            ax => bin(BinOp::Sub, ax, q_expr(b.neg().unwrap_or(b))),
        }
    } else {
        match ax {
            Expr::Neg(inner) => bin(BinOp::Sub, q_expr(b), *inner),
            ax => bin(BinOp::Add, ax, q_expr(b)),
        }
    }
}

/// 族の番号 j を、式の文字 v の 1 次式 j = a·v + b で表したもの（k₀ のずらしは a = 1・b = −k₀、p 項ずつまとめた番号は a = p）
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Index {
    pub a: i64,
    pub b: i64,
}

impl Index {
    fn at(self, v: &Expr, c: i64) -> Expr {
        // a·v + b + c
        lin_expr(Q::int(self.a), v, Q::int(self.b + c))
    }
}

// ---------------------------------------------------------------- 族

/// 値の並びの族（2.3 の表）。番号は j（0 から）
#[derive(Clone, Debug, PartialEq)]
pub enum Family {
    /// c
    Const(Q),
    /// a + d j
    Arith { a: Q, d: Q },
    /// a r^j
    Geom { a: Q, r: Q },
    /// c (j + 1)^p（p は −6〜6 の 0 でない整数）
    Power { c: Q, p: i32 },
    /// 1 / (a + d j)
    RecipArith { a: Q, d: Q },
    /// c (j + b)! か c / (j + b)!（b は 0 か 1）
    Factorial { c: Q, b: i64, inverse: bool },
    /// a + d ⌊(j + s) / r⌋（r = 2, 3。同じ値を r 回ずつ）
    Repeat { a: Q, d: Q, r: i64, s: i64 },
    /// 多項式（j の係数。低い次数から。2 次・3 次）
    Poly(Vec<Q>),
    /// j を p で割った余りごとに別の族（番号は i = ⌊j / p⌋）
    Interleave(Vec<Family>),
}

impl Family {
    /// 自由な数（D4 の確かめの数）
    pub fn free(&self) -> usize {
        match self {
            Family::Const(_) | Family::Factorial { .. } => 1,
            Family::Arith { .. } | Family::Geom { .. } | Family::Power { .. } | Family::RecipArith { .. } | Family::Repeat { .. } => 2,
            Family::Poly(c) => c.len(),
            Family::Interleave(subs) => subs.iter().map(Family::free).sum(),
        }
    }

    /// 族の順（D6: 一定 < 等差 < 等比 < べき < 逆数の等差 < 階乗 < くり返し < 2 次 < 交互 < 3 次）。
    /// くり返し・交互は周期の小さいほうを先に（ウォリスの 2, 2, 4 は 2 回ずつ。3 回ずつ（2, 2, 4, 4, 4）より先）
    pub fn order(&self) -> u32 {
        match self {
            Family::Const(_) => 0,
            Family::Arith { .. } => 1,
            Family::Geom { .. } => 2,
            Family::Power { .. } => 3,
            Family::RecipArith { .. } => 4,
            Family::Factorial { .. } => 5,
            Family::Repeat { r, .. } => 5 + *r as u32,
            Family::Poly(c) if c.len() <= 3 => 9,
            Family::Interleave(subs) => 8 + subs.len() as u32,
            Family::Poly(_) => 12,
        }
    }

    /// 並べる鍵（自由な数, 族の順）
    pub fn key(&self) -> (usize, u32) {
        (self.free(), self.order())
    }

    /// 周期（くり返し・交互の族。ほかは 1）
    pub fn period(&self) -> i64 {
        match self {
            Family::Repeat { r, .. } => *r,
            Family::Interleave(subs) => subs.len() as i64,
            _ => 1,
        }
    }

    /// 番号 j の値（分数で。あふれたら None）
    pub fn value(&self, j: i64) -> Option<Q> {
        match self {
            Family::Const(c) => Some(*c),
            Family::Arith { a, d } => a.add(d.mul(Q::int(j))?),
            Family::Geom { a, r } => a.mul(r.pow(j)?),
            Family::Power { c, p } => {
                if j + 1 <= 0 {
                    return None;
                }
                c.mul(Q::int(j + 1).pow(*p as i64)?)
            }
            Family::RecipArith { a, d } => a.add(d.mul(Q::int(j))?)?.recip(),
            Family::Factorial { c, b, inverse } => {
                let f = factorial(j + b)?;
                if *inverse {
                    c.div(f)
                } else {
                    c.mul(f)
                }
            }
            Family::Repeat { a, d, r, s } => a.add(d.mul(Q::int((j + s).div_euclid(*r)))?),
            Family::Poly(c) => {
                let mut out = Q::ZERO;
                for q in c.iter().rev() {
                    out = out.mul(Q::int(j))?.add(*q)?;
                }
                Some(out)
            }
            Family::Interleave(subs) => {
                let p = subs.len() as i64;
                subs[j.rem_euclid(p) as usize].value(j.div_euclid(p))
            }
        }
    }

    /// 番号 j の値（f64。分数であふれる大きな j も）
    pub fn value_f64(&self, j: i64) -> f64 {
        if let Some(q) = self.value(j) {
            return q.to_f64();
        }
        let jf = j as f64;
        match self {
            Family::Const(c) => c.to_f64(),
            Family::Arith { a, d } => a.to_f64() + d.to_f64() * jf,
            Family::Geom { a, r } => a.to_f64() * r.to_f64().powf(jf),
            Family::Power { c, p } => c.to_f64() * (jf + 1.0).powi(*p),
            Family::RecipArith { a, d } => 1.0 / (a.to_f64() + d.to_f64() * jf),
            Family::Factorial { c, b, inverse } => {
                let f = crate::special::gamma(num_complex::Complex64::new(jf + *b as f64 + 1.0, 0.0)).re;
                if *inverse {
                    c.to_f64() / f
                } else {
                    c.to_f64() * f
                }
            }
            Family::Repeat { a, d, r, s } => a.to_f64() + d.to_f64() * (j + s).div_euclid(*r) as f64,
            Family::Poly(c) => c.iter().rev().fold(0.0, |acc, q| acc * jf + q.to_f64()),
            Family::Interleave(subs) => {
                let p = subs.len() as i64;
                subs[j.rem_euclid(p) as usize].value_f64(j.div_euclid(p))
            }
        }
    }

    /// 値 v になる番号 j（0 以上の整数。無ければ None）
    pub fn inverse(&self, v: Q, from: i64) -> Option<i64> {
        let check = |j: i64| (j >= from && self.value(j) == Some(v)).then_some(j);
        match self {
            Family::Const(_) => None,
            Family::Arith { a, d } => v.sub(*a)?.div(*d)?.as_i64().and_then(check),
            Family::RecipArith { a, d } => v.recip()?.sub(*a)?.div(*d)?.as_i64().and_then(check),
            Family::Geom { a, r } => {
                let ratio = v.div(*a)?.to_f64();
                let j = (ratio.abs().ln() / r.to_f64().abs().ln()).round();
                if !j.is_finite() || j.abs() > 4000.0 {
                    return None;
                }
                check(j as i64)
            }
            Family::Power { c, p } => {
                let base = v.div(*c)?.to_f64().abs().powf(1.0 / *p as f64);
                check(base.round() as i64 - 1)
            }
            _ => {
                // 単調でない族も含めて、小さい番号から探す（値が離れていくなら打ち切る）
                (from..from + 100_000).find(|&j| self.value(j) == Some(v))
            }
        }
    }

    /// 番号の式 j = a·v + b での値の式（v は和の文字）
    pub fn expr(&self, at: Index, v: &Expr) -> Expr {
        match self {
            Family::Const(c) => q_expr(*c),
            Family::Arith { a, d } => {
                // a + d(αv + β) = dα v + (a + dβ)
                let slope = d.mul(Q::int(at.a));
                let cons = d.mul(Q::int(at.b)).and_then(|x| x.add(*a));
                match (slope, cons) {
                    (Some(s), Some(c)) => lin_expr(s, v, c),
                    _ => bin(BinOp::Add, q_expr(*a), bin(BinOp::Mul, q_expr(*d), at.at(v, 0))),
                }
            }
            Family::Geom { a, r } => {
                // a r^(αv + β) = (a r^β) (r^α)^v
                let coef = r.pow(at.b).and_then(|x| x.mul(*a));
                let base = r.pow(at.a);
                match (coef, base) {
                    (Some(c), Some(b)) => geometric(c, b, v),
                    _ => bin(BinOp::Mul, q_expr(*a), bin(BinOp::Pow, q_expr(*r), at.at(v, 0))),
                }
            }
            Family::Power { c, p } => {
                let base = at.at(v, 1);
                let pw = if p.abs() == 1 { base } else { bin(BinOp::Pow, base, Expr::Num(p.abs() as f64)) };
                scaled(*c, pw, *p < 0)
            }
            Family::RecipArith { a, d } => {
                let inner = Family::Arith { a: *a, d: *d }.expr(at, v);
                bin(BinOp::Div, Expr::Num(1.0), inner)
            }
            Family::Factorial { c, b, inverse } => {
                // (αv + β + b)! = Γ(αv + β + b + 1)
                let g = call(Func::Gamma, at.at(v, b + 1));
                scaled(*c, g, *inverse)
            }
            Family::Repeat { a, d, r, s } => {
                // a + d ⌊(αv + β + s) / r⌋
                let r = *r;
                if at.a % r == 0 {
                    // r が α を割るなら ⌊…⌋ = (α/r) v + ⌊(β + s)/r⌋
                    let fl = (at.b + s).div_euclid(r);
                    return Family::Arith { a: *a, d: *d }.expr(Index { a: at.a / r, b: fl }, v);
                }
                let t = at.b + s;
                let (inner, shift) = if at.a == 1 && (t + 1).rem_euclid(r) == 0 {
                    // ⌊(v + t)/r⌋ = ⌈v/r⌉ + (t − r + 1)/r
                    (call(Func::Ceil, bin(BinOp::Div, v.clone(), Expr::Num(r as f64))), (t - r + 1).div_euclid(r))
                } else if at.a == 1 {
                    let m = t.rem_euclid(r);
                    let top = if m == 0 { v.clone() } else { bin(BinOp::Add, v.clone(), Expr::Num(m as f64)) };
                    (call(Func::Floor, bin(BinOp::Div, top, Expr::Num(r as f64))), t.div_euclid(r))
                } else {
                    (call(Func::Floor, bin(BinOp::Div, at.at(v, *s), Expr::Num(r as f64))), 0)
                };
                let a2 = d.mul(Q::int(shift)).and_then(|x| x.add(*a)).unwrap_or(*a);
                let dterm = if *d == Q::ONE { inner } else { bin(BinOp::Mul, q_expr(*d), inner) };
                if a2.is_zero() {
                    dterm
                } else {
                    bin(BinOp::Add, q_expr(a2), dterm)
                }
            }
            Family::Poly(c) => poly_expr(c, at, v),
            Family::Interleave(subs) => {
                let p = subs.len() as i64;
                if at.a % p == 0 {
                    // 余りは β で決まる: j = αv + β = p(α/p · v + ⌊β/p⌋) + (β mod p)
                    let m = at.b.rem_euclid(p);
                    return subs[m as usize].expr(Index { a: at.a / p, b: at.b.div_euclid(p) }, v);
                }
                interleave_raw(subs, at, v)
            }
        }
    }

    /// 次の `n` 項（番号 from, from + 1, …）の f64 の値（候補の食い違いを比べる。D6）
    pub fn next(&self, from: i64, n: usize) -> Vec<f64> {
        (0..n as i64).map(|i| self.value_f64(from + i)).collect()
    }
}

/// c · b^v（b = 1/q なら c / q^v）
fn geometric(c: Q, b: Q, v: &Expr) -> Expr {
    if b == Q::ONE {
        return q_expr(c);
    }
    if b.n.abs() == 1 && b.d > 1 {
        // (±1/q)^v = (±1)^v / q^v
        let den = bin(BinOp::Pow, Expr::Num(b.d as f64), v.clone());
        let top = if b.n < 0 {
            let s = bin(BinOp::Pow, Expr::Neg(Box::new(Expr::Num(1.0))), v.clone());
            if c == Q::ONE {
                s
            } else {
                bin(BinOp::Mul, q_expr(c), s)
            }
        } else {
            q_expr(c)
        };
        return bin(BinOp::Div, top, den);
    }
    let base = if b.d == 1 && b.n > 0 { Expr::Num(b.n as f64) } else { q_expr(b) };
    let p = bin(BinOp::Pow, base, v.clone());
    if c == Q::ONE {
        p
    } else if c == Q::int(-1) {
        Expr::Neg(Box::new(p))
    } else {
        bin(BinOp::Mul, q_expr(c), p)
    }
}

/// c · x か c / x（`inverse`）
fn scaled(c: Q, x: Expr, inverse: bool) -> Expr {
    if inverse {
        bin(BinOp::Div, q_expr(c), x)
    } else if c == Q::ONE {
        x
    } else if c == Q::int(-1) {
        Expr::Neg(Box::new(x))
    } else {
        bin(BinOp::Mul, q_expr(c), x)
    }
}

/// 多項式 Σ cᵢ jⁱ を j = αv + β で v の多項式にした式
fn poly_expr(c: &[Q], at: Index, v: &Expr) -> Expr {
    // v の係数: (αv + β)^i を二項展開して足す
    let n = c.len();
    let mut coef = vec![Some(Q::ZERO); n];
    for (i, ci) in c.iter().enumerate() {
        for m in 0..=i {
            // C(i, m) α^m β^(i−m)
            let binom = (0..m).fold(1i128, |acc, t| acc * (i - t) as i128 / (t + 1) as i128);
            let term = Q::int(at.a).pow(m as i64).and_then(|x| x.mul(Q::int(at.b).pow((i - m) as i64)?)).and_then(|x| x.mul(Q { n: binom, d: 1 })).and_then(|x| x.mul(*ci));
            coef[m] = coef[m].and_then(|acc| acc.add(term?));
        }
    }
    let Some(coef) = coef.into_iter().collect::<Option<Vec<Q>>>() else {
        return Expr::Num(f64::NAN);
    };
    let mut out: Option<Expr> = None;
    for (m, q) in coef.iter().enumerate().rev() {
        if q.is_zero() {
            continue;
        }
        let mono = match m {
            0 => None,
            1 => Some(v.clone()),
            _ => Some(bin(BinOp::Pow, v.clone(), Expr::Num(m as f64))),
        };
        let mag = q.neg().filter(|_| q.n < 0).unwrap_or(*q);
        let piece = match mono {
            None => q_expr(mag),
            Some(x) if mag == Q::ONE => x,
            Some(x) => bin(BinOp::Mul, q_expr(mag), x),
        };
        out = Some(match out {
            None if q.n < 0 => Expr::Neg(Box::new(piece)),
            None => piece,
            Some(acc) if q.n < 0 => bin(BinOp::Sub, acc, piece),
            Some(acc) => bin(BinOp::Add, acc, piece),
        });
    }
    out.unwrap_or(Expr::Num(0.0))
}

/// 交互の族を、余り m = mod(αv + β, p) と番号 i = (αv + β − m)/p の式で書く（p が α を割らないとき。有限の和）。
/// 余りごとの値は、余りの多項式（ラグランジュの基底）で選ぶ
fn interleave_raw(subs: &[Family], at: Index, v: &Expr) -> Expr {
    let p = subs.len() as i64;
    let j = at.at(v, 0);
    let m = Expr::Call(Func::Mod, vec![j.clone(), Expr::Num(p as f64)]);
    let i = bin(BinOp::Div, bin(BinOp::Sub, j, m.clone()), Expr::Num(p as f64));
    let mut out: Option<Expr> = None;
    for (r, f) in subs.iter().enumerate() {
        // 基底 L_r(m) = Π_{s ≠ r} (m − s)/(r − s)
        let mut basis: Option<Expr> = None;
        let mut den = 1i64;
        for s in 0..p {
            if s == r as i64 {
                continue;
            }
            den *= r as i64 - s;
            let factor = if s == 0 { m.clone() } else { bin(BinOp::Sub, m.clone(), Expr::Num(s as f64)) };
            basis = Some(match basis {
                None => factor,
                Some(b) => bin(BinOp::Mul, b, factor),
            });
        }
        let basis = bin(BinOp::Div, basis.unwrap_or(Expr::Num(1.0)), Expr::Num(den as f64));
        let value = f.expr_raw(&i);
        let piece = bin(BinOp::Mul, basis, value);
        out = Some(match out {
            None => piece,
            Some(acc) => bin(BinOp::Add, acc, piece),
        });
    }
    out.unwrap_or(Expr::Num(0.0))
}

impl Family {
    /// 番号が式 `j` のときの値の式（交互の族の中の、1 次式でない番号）
    fn expr_raw(&self, j: &Expr) -> Expr {
        let id = Index { a: 1, b: 0 };
        self.expr(id, j)
    }
}

// ---------------------------------------------------------------- 当てはめ

/// 値の並び（番号 j0, j0 + 1, …）に合う族を、(自由な数, 族の順) の小さい順に返す。
/// `extra` は値の外にある確かめ（呼ぶ側が式の値で確かめる項）の数で、値の数 + extra が自由な数より多い候補だけを返す（D4）
pub fn fit(values: &[Q], j0: i64, extra: usize) -> Vec<Family> {
    fit_with(values, j0, extra, true)
}

fn fit_with(values: &[Q], j0: i64, extra: usize, interleave: bool) -> Vec<Family> {
    let mut out = Vec::new();
    let m = values.len();
    let enough = |f: &Family| m >= f.free() && m + extra > f.free();
    let verified = |f: &Family| values.iter().enumerate().all(|(i, v)| f.value(j0 + i as i64) == Some(*v));
    let mut push = |f: Family| {
        if enough(&f) && verified(&f) && !out.contains(&f) {
            out.push(f);
        }
    };
    if m == 0 {
        return out;
    }
    let v0 = values[0];
    // 一定
    push(Family::Const(v0));
    if m >= 2 {
        let v1 = values[1];
        // 等差
        if let Some(d) = v1.sub(v0).filter(|d| !d.is_zero()) {
            if let Some(a) = d.mul(Q::int(j0)).and_then(|x| v0.sub(x)) {
                push(Family::Arith { a, d });
            }
        }
        // 等比（0 の項がある並びは、等比・べき・逆数を試さない）
        let nonzero = values.iter().all(|v| !v.is_zero());
        if nonzero {
            if let Some(r) = v1.div(v0).filter(|r| *r != Q::ONE) {
                if let Some(a) = r.pow(j0).and_then(|x| v0.div(x)) {
                    push(Family::Geom { a, r });
                }
            }
            // べき c (j+1)^p
            if j0 + 1 >= 1 {
                for p in (-6i32..=6).filter(|p| *p != 0) {
                    let Some(base) = Q::int(j0 + 1).pow(p as i64) else { continue };
                    let Some(c) = v0.div(base) else { continue };
                    push(Family::Power { c, p });
                }
            }
            // 逆数の等差
            if let (Some(r0), Some(r1)) = (v0.recip(), v1.recip()) {
                if let Some(d) = r1.sub(r0).filter(|d| !d.is_zero()) {
                    if let Some(a) = d.mul(Q::int(j0)).and_then(|x| r0.sub(x)) {
                        push(Family::RecipArith { a, d });
                    }
                }
            }
        }
        // 階乗 c (j+1)!・c/(j+1)!。0! から始めない（0! = 1! で値が 2 回続き、ウォリスの分子 2, 2, 4 を 2·k! と読んでしまう。
        // 1 + 1 + \frac{1}{2!} + ⋯ は、! を書けば型の窓（Γ の引数）で読める）
        if nonzero {
            let b = 1;
            if let Some(f) = factorial(j0 + b) {
                for inverse in [false, true] {
                    let c = if inverse { v0.mul(f) } else { v0.div(f) };
                    if let Some(c) = c {
                        push(Family::Factorial { c, b, inverse });
                    }
                }
            }
        }
        // くり返し a + d ⌊(j + s)/r⌋
        for r in 2..=3i64 {
            for s in 0..r {
                let fl: Vec<i64> = (0..m as i64).map(|i| (j0 + i + s).div_euclid(r)).collect();
                let Some(i2) = (1..m).find(|&i| fl[i] != fl[0]) else { continue };
                let Some(d) = values[i2].sub(v0).and_then(|x| x.div(Q::int(fl[i2] - fl[0]))).filter(|d| !d.is_zero()) else { continue };
                let Some(a) = d.mul(Q::int(fl[0])).and_then(|x| v0.sub(x)) else { continue };
                push(Family::Repeat { a, d, r, s });
            }
        }
    }
    // 多項式（2 次・3 次）
    for deg in 2..=3usize {
        if m < deg + 1 {
            continue;
        }
        if let Some(c) = poly_through(&values[..=deg], j0) {
            if c.last().is_some_and(|q| !q.is_zero()) {
                push(Family::Poly(c));
            }
        }
    }
    // 交互（余りごとの族）
    for p in 2..=3usize {
        if !interleave || m < p + 1 {
            continue;
        }
        let mut subs = Vec::new();
        for r in 0..p {
            // 余り r の並び（番号 i = ⌊j/p⌋）
            let idx: Vec<i64> = (0..m as i64).map(|i| j0 + i).filter(|j| j.rem_euclid(p as i64) == r as i64).collect();
            let vals: Vec<Q> = idx.iter().map(|j| values[(j - j0) as usize]).collect();
            let Some(&i0) = idx.first() else { break };
            let sub = fit_exact(&vals, i0.div_euclid(p as i64));
            match sub {
                Some(f) => subs.push(f),
                None => break,
            }
        }
        if subs.len() == p {
            push(Family::Interleave(subs));
        }
    }
    out.sort_by_key(Family::key);
    out
}

/// 交互の族の中の 1 つの余りの並び: 確かめの項が無くてもよい、自由な数がいちばん少ない基本の族
fn fit_exact(values: &[Q], i0: i64) -> Option<Family> {
    let all = fit_with(values, i0, usize::MAX / 2, false);
    all.into_iter().find(|f| matches!(f, Family::Const(_) | Family::Arith { .. } | Family::Geom { .. } | Family::Power { .. } | Family::RecipArith { .. } | Family::Factorial { .. }))
}

/// 点 (j0 + i, values[i]) を通る多項式の係数（低い次数から）
fn poly_through(values: &[Q], j0: i64) -> Option<Vec<Q>> {
    let n = values.len();
    // ニュートンの前進差分: f(j0 + t) = Σ Δ^i f(j0) · C(t, i)
    let mut diffs = vec![values[0]];
    let mut row = values.to_vec();
    for _ in 1..n {
        row = row.windows(2).map(|w| w[1].sub(w[0])).collect::<Option<Vec<_>>>()?;
        diffs.push(row[0]);
    }
    // C(t, i) = t(t−1)…(t−i+1)/i! を t の多項式に、t = j − j0 で j の多項式に
    let mut out = vec![Q::ZERO; n];
    for (i, d) in diffs.iter().enumerate() {
        // t(t−1)…(t−i+1)
        let mut p = vec![Q::ONE];
        for s in 0..i as i64 {
            // p · (t − s)
            let mut next = vec![Q::ZERO; p.len() + 1];
            for (e, c) in p.iter().enumerate() {
                next[e + 1] = next[e + 1].add(*c)?;
                next[e] = next[e].sub(c.mul(Q::int(s))?)?;
            }
            p = next;
        }
        let f = factorial(i as i64)?;
        for (e, c) in p.iter().enumerate() {
            out[e] = out[e].add(c.mul(*d)?.div(f)?)?;
        }
    }
    // t = j − j0 で j の多項式に
    let mut res = vec![Q::ZERO; n];
    for (e, c) in out.iter().enumerate() {
        for m in 0..=e {
            let binom = (0..m).fold(1i128, |acc, t| acc * (e - t) as i128 / (t + 1) as i128);
            let term = c.mul(Q { n: binom, d: 1 })?.mul(Q::int(-j0).pow((e - m) as i64)?)?;
            res[m] = res[m].add(term)?;
        }
    }
    Some(res)
}

// ---------------------------------------------------------------- 符号

/// 符号の並びの族（2.3 の表の「符号」。D8）
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Signs {
    /// いつも同じ符号
    Const(i8),
    /// j = 0 の符号から交互（(−1)^j）
    Alt(i8),
    /// 周期 3
    Period3([i8; 3]),
}

impl Signs {
    pub fn at(self, j: i64) -> i8 {
        match self {
            Signs::Const(s) => s,
            Signs::Alt(s) => if j.rem_euclid(2) == 0 { s } else { -s },
            Signs::Period3(p) => p[j.rem_euclid(3) as usize],
        }
    }
    fn free(self) -> usize {
        match self {
            Signs::Const(_) | Signs::Alt(_) => 1,
            Signs::Period3(_) => 3,
        }
    }
    /// 周期（まとめる数。交互は (−1)^k で書けるので 1）
    pub fn period(self) -> i64 {
        match self {
            Signs::Period3(_) => 3,
            _ => 1,
        }
    }

    /// 番号の式 j = a·v + b での符号の式（+1 なら None）
    pub fn expr(self, at: Index, v: &Expr) -> Option<Expr> {
        let minus_one = || Expr::Neg(Box::new(Expr::Num(1.0)));
        match self {
            Signs::Const(1) => None,
            Signs::Const(_) => Some(minus_one()),
            Signs::Alt(s0) => {
                // s0 (−1)^(αv + β): α が偶数なら定数
                let c = if at.b.rem_euclid(2) == 0 { s0 } else { -s0 };
                if at.a.rem_euclid(2) == 0 {
                    return (c < 0).then(minus_one);
                }
                let e = if c > 0 { v.clone() } else { bin(BinOp::Add, v.clone(), Expr::Num(1.0)) };
                Some(bin(BinOp::Pow, minus_one(), e))
            }
            Signs::Period3(p) => {
                if at.a % 3 == 0 {
                    let s = p[at.b.rem_euclid(3) as usize];
                    return (s < 0).then(minus_one);
                }
                // 余り m = mod(j, 3) の 2 次式 s0 + (s1 − s0) m + (s2 − 2 s1 + s0)/2 · m(m − 1)
                let j = at.at(v, 0);
                let m = Expr::Call(Func::Mod, vec![j, Expr::Num(3.0)]);
                let (s0, s1, s2) = (p[0] as f64, p[1] as f64, p[2] as f64);
                let a1 = s1 - s0;
                let a2 = (s2 - 2.0 * s1 + s0) / 2.0;
                let quad = bin(BinOp::Mul, m.clone(), bin(BinOp::Sub, m.clone(), Expr::Num(1.0)));
                let mut e = Expr::Num(s0);
                if a1 != 0.0 {
                    e = bin(BinOp::Add, e, bin(BinOp::Mul, Expr::Num(a1), m));
                }
                if a2 != 0.0 {
                    e = bin(BinOp::Add, e, bin(BinOp::Mul, Expr::Num(a2), quad));
                }
                Some(e)
            }
        }
    }
}

/// 符号の並び（最後は … の前の符号。D8 の確かめ）に合う族を、自由な数の小さい順に
pub fn fit_signs(signs: &[i8]) -> Vec<Signs> {
    let mut out = Vec::new();
    let m = signs.len();
    let ok = |s: Signs| m > s.free() && signs.iter().enumerate().all(|(j, x)| s.at(j as i64) == *x);
    for s in [Signs::Const(signs[0]), Signs::Alt(signs[0])] {
        if ok(s) {
            out.push(s);
        }
    }
    if m >= 3 {
        let s = Signs::Period3([signs[0], signs[1], signs[2]]);
        if ok(s) && !out.iter().any(|o| (0..12).all(|j| o.at(j) == s.at(j))) {
            out.push(s);
        }
    }
    out
}

/// 数の式か（窓の値として読める、文字を含まない部分木）
pub fn is_constant(e: &Expr) -> bool {
    match e {
        Expr::Num(_) => true,
        Expr::Const(c) => *c != Constant::I,
        Expr::Neg(a) => is_constant(a),
        Expr::Bin(_, a, b) => is_constant(a) && is_constant(b),
        Expr::Call(_, args) => !args.is_empty() && args.iter().all(is_constant),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn qs(v: &[f64]) -> Vec<Q> {
        v.iter().map(|x| Q::from_f64(*x).unwrap()).collect()
    }

    #[test]
    fn rationals_from_decimals() {
        assert_eq!(Q::from_f64(0.1 + 0.2), Q::new(3, 10));
        assert_eq!(Q::from_f64(1.0 / 3.0), Q::new(1, 3));
        assert_eq!(Q::from_f64(-0.25), Q::new(-1, 4));
        assert_eq!(Q::from_f64(std::f64::consts::PI), None);
        assert_eq!(Q::from_f64(1e15), Some(Q::int(1_000_000_000_000_000)));
    }

    #[test]
    fn families_in_order() {
        let first = |v: &[f64]| fit(&qs(v), 0, 0).into_iter().next();
        assert_eq!(first(&[2.0, 2.0, 2.0]), Some(Family::Const(Q::int(2))));
        assert_eq!(first(&[1.0, 3.0, 5.0]), Some(Family::Arith { a: Q::int(1), d: Q::int(2) }));
        assert_eq!(first(&[1.0, 0.5, 0.25]), Some(Family::Geom { a: Q::int(1), r: Q::new(1, 2).unwrap() }));
        assert_eq!(first(&[1.0, 4.0, 9.0]), Some(Family::Power { c: Q::int(1), p: 2 }));
        assert_eq!(first(&[1.0, 0.25, 1.0 / 9.0]), Some(Family::Power { c: Q::int(1), p: -2 }));
        assert_eq!(first(&[1.0, 1.0 / 3.0, 0.2]), Some(Family::RecipArith { a: Q::int(1), d: Q::int(2) }));
        assert_eq!(first(&[1.0, 0.5, 1.0 / 6.0]), Some(Family::Factorial { c: Q::int(1), b: 1, inverse: true }));
        // ウォリスの分子 2, 2, 4 は 2 回ずつ（3 回ずつより先）
        assert_eq!(first(&[2.0, 2.0, 4.0]), Some(Family::Repeat { a: Q::int(2), d: Q::int(2), r: 2, s: 0 }));
        assert_eq!(first(&[2.0, 6.0, 12.0, 20.0]), Some(Family::Poly(vec![Q::int(2), Q::int(3), Q::int(1)])));
        // e の連分数の 1, 2, 1, 1, 4, 1, 1, 6 は周期 3 の交互
        let e = first(&[1.0, 2.0, 1.0, 1.0, 4.0, 1.0, 1.0, 6.0]).unwrap();
        assert!(matches!(&e, Family::Interleave(s) if s.len() == 3), "{e:?}");
        assert_eq!(e.next(8, 3), vec![1.0, 1.0, 8.0]);
        // 確かめの項が無い・読めない
        assert_eq!(first(&[1.0]), None);
        // 2 項でも自由な数 1 の族なら確かめが 1 つある（1, 2 は k!。和・積・リストの 2 項は、呼ぶ側が先に等差か誤りにする: D4）
        assert_eq!(first(&[1.0, 2.0]), Some(Family::Factorial { c: Q::int(1), b: 1, inverse: false }));
        assert_eq!(first(&[2.0, 3.0, 5.0, 7.0, 11.0]), None);
        assert_eq!(first(&[1.0, 2.0, 4.0, 8.0, 16.0, 31.0]), None);
    }

    #[test]
    fn expressions_at_shifted_indices() {
        let k = Expr::Var("k".into());
        // 2k − 1（j = k − 1）
        let f = Family::Arith { a: Q::int(1), d: Q::int(2) };
        assert_eq!(f.expr(Index { a: 1, b: -1 }, &k), bin(BinOp::Sub, bin(BinOp::Mul, Expr::Num(2.0), k.clone()), Expr::Num(1.0)));
        // 2^k の k₀ = 0 と、1/2^k
        assert_eq!(Family::Geom { a: Q::ONE, r: Q::int(2) }.expr(Index { a: 1, b: 0 }, &k), bin(BinOp::Pow, Expr::Num(2.0), k.clone()));
        assert_eq!(Family::Geom { a: Q::ONE, r: Q::new(1, 2).unwrap() }.expr(Index { a: 1, b: 0 }, &k), bin(BinOp::Div, Expr::Num(1.0), bin(BinOp::Pow, Expr::Num(2.0), k.clone())));
        // ウォリスの分子 2 + 2⌊j/2⌋ を 2 項ずつ（j = 2k − 2, 2k − 1）: 2k
        let w = Family::Repeat { a: Q::int(2), d: Q::int(2), r: 2, s: 0 };
        let two_k = bin(BinOp::Mul, Expr::Num(2.0), k.clone());
        assert_eq!(w.expr(Index { a: 2, b: -2 }, &k), two_k);
        assert_eq!(w.expr(Index { a: 2, b: -1 }, &k), two_k);
        // 1 項ずつ（j = k − 1）: 2⌈k/2⌉
        assert_eq!(w.expr(Index { a: 1, b: -1 }, &k), bin(BinOp::Mul, Expr::Num(2.0), call(Func::Ceil, bin(BinOp::Div, k.clone(), Expr::Num(2.0)))));
    }

    #[test]
    fn inverse_finds_the_index() {
        let g = Family::Geom { a: Q::ONE, r: Q::int(2) };
        assert_eq!(g.inverse(Q::int(64), 0), Some(6));
        assert_eq!(g.inverse(Q::int(63), 0), None);
        let p = Family::Power { c: Q::ONE, p: 2 };
        assert_eq!(p.inverse(Q::int(100), 0), Some(9));
        let a = Family::Arith { a: Q::int(1), d: Q::int(2) };
        assert_eq!(a.inverse(Q::int(9), 0), Some(4));
        assert_eq!(a.inverse(Q::int(8), 0), None);
    }

    #[test]
    fn signs() {
        assert_eq!(fit_signs(&[1, -1, 1, -1]), vec![Signs::Alt(1)]);
        assert_eq!(fit_signs(&[1, 1, 1, 1]), vec![Signs::Const(1)]);
        // 周期 3 も 4 個目で確かめられる（… の前の符号との食い違い（D8）は、書いた項の符号だけで先に決める infer の側で）
        assert_eq!(fit_signs(&[1, -1, 1, 1]), vec![Signs::Period3([1, -1, 1])]);
        assert_eq!(fit_signs(&[1, -1, 1]), vec![Signs::Alt(1)]);
        assert_eq!(fit_signs(&[1, 1, -1, 1]), vec![Signs::Period3([1, 1, -1])]);
    }
}
