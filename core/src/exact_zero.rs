//! 値がちょうど分かる定積分（文書 33 の「漸化式の ∀n と、ちょうど 0 の積分」）。数の近似は使わず、式の形だけで決める。
//!
//! - **対称性**（[`Calc::even_part`]）: 区間の中点を c として t = c + s と置き、s の奇関数の項を落とす。残りが無ければ 0
//! - **三角関数の積**（[`Calc::waves`]）: 多項式 × sin・cos の積の和を、積和で $\sum P_j(t)\cos\theta_j(t)$（$\theta_j$ は 1 次式）に直し、
//!   部分積分で開く。整数 k の $\sin k\pi=0$・$\cos k\pi=(-1)^k$ を使い、周波数が 0 になりうるときは場合分けにする
//!
//! どちらも、項の全部が積分の範囲で連続と式の形から分かるときだけ使う（[`Calc::range`]）。分からなければ None。
//! $\int_{-1}^1\frac{dx}x$ を 0 と言わないため。係数に入るほかの文字は、どんな実数でもよいと見る（値の無くなる 1/a などは受けない）。

use crate::exact::num::{self, Int, Rat};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};

/// 円周率の名前（多項式の文字として持つ。利用者の文字と重ならない）
const PI: &str = "#pi";
/// 多項式の項の数・次数・波の数の上限（超えたら、この方法では決めない）
const TERMS: usize = 200;
const DEGREE: u32 = 24;
const WAVES: usize = 64;

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

fn rat(n: i64) -> Rat {
    Rat::from(Int::from(n))
}

fn part(n: u32) -> Rat {
    rat(1) / rat(n as i64)
}

/// 有理数の係数の多項式。文字は、変数・π・それ以上開かない式（[`Calc::atoms`]）
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
struct Poly(BTreeMap<BTreeMap<String, u32>, Rat>);

impl Poly {
    fn constant(r: Rat) -> Poly {
        let mut p = Poly::default();
        p.push(BTreeMap::new(), r);
        p
    }

    fn var(name: &str) -> Poly {
        Poly(BTreeMap::from([(BTreeMap::from([(name.to_string(), 1)]), rat(1))]))
    }

    fn push(&mut self, m: BTreeMap<String, u32>, r: Rat) {
        let v = match self.0.remove(&m) {
            Some(old) => old + r,
            None => r,
        };
        if num::sign(&v) != 0 {
            self.0.insert(m, v);
        }
    }

    fn is_zero(&self) -> bool {
        self.0.is_empty()
    }

    /// 頭の項の符号（cos・sin の角の向きをそろえるのに使う）
    fn lead(&self) -> i64 {
        self.0.values().next_back().map_or(1, |r| num::sign(r) as i64)
    }

    fn add(&self, o: &Poly) -> Poly {
        let mut out = self.clone();
        o.0.iter().for_each(|(m, r)| out.push(m.clone(), r.clone()));
        out
    }

    fn scale(&self, k: &Rat) -> Poly {
        let mut out = Poly::default();
        self.0.iter().for_each(|(m, r)| out.push(m.clone(), r.clone() * k.clone()));
        out
    }

    fn sub(&self, o: &Poly) -> Poly {
        self.add(&o.scale(&rat(-1)))
    }

    fn mul(&self, o: &Poly) -> Option<Poly> {
        let mut out = Poly::default();
        for (a, x) in &self.0 {
            for (b, y) in &o.0 {
                let mut m = a.clone();
                b.iter().for_each(|(v, k)| *m.entry(v.clone()).or_default() += k);
                if m.values().sum::<u32>() > DEGREE {
                    return None;
                }
                out.push(m, x.clone() * y.clone());
            }
        }
        (out.0.len() <= TERMS).then_some(out)
    }

    fn pow(&self, k: u32) -> Option<Poly> {
        (0..k).try_fold(Poly::constant(rat(1)), |acc, _| acc.mul(self))
    }

    /// 文字の無い多項式の値
    fn value(&self) -> Option<Rat> {
        match self.0.len() {
            0 => Some(rat(0)),
            1 => self.0.get(&BTreeMap::new()).cloned(),
            _ => None,
        }
    }

    /// 文字 t の多項式と見た係数（定数の項から）
    fn by(&self, t: &str) -> Vec<Poly> {
        let mut out = vec![Poly::default()];
        for (m, r) in &self.0 {
            let mut m = m.clone();
            let k = m.remove(t).unwrap_or(0) as usize;
            if out.len() <= k {
                out.resize(k + 1, Poly::default());
            }
            out[k].push(m, r.clone());
        }
        out
    }

    /// 文字 t に多項式を入れる（入れる式の中の t は、外の文字として残る）
    fn put(&self, t: &str, p: &Poly) -> Option<Poly> {
        self.by(t).iter().rev().try_fold(Poly::default(), |acc, c| Some(acc.mul(p)?.add(c)))
    }

    /// t についての微分
    fn slope(&self, t: &str) -> Poly {
        let mut out = Poly::default();
        for (m, r) in &self.0 {
            let Some(&k) = m.get(t) else { continue };
            let mut m = m.clone();
            if k == 1 {
                m.remove(t);
            } else {
                m.insert(t.into(), k - 1);
            }
            out.push(m, r.clone() * rat(k as i64));
        }
        out
    }

    /// π の 1 次の項だけなら、π で割ったもの
    fn turns(&self) -> Option<Poly> {
        let mut out = Poly::default();
        for (m, r) in &self.0 {
            let mut m = m.clone();
            if m.remove(PI) != Some(1) {
                return None;
            }
            out.push(m, r.clone());
        }
        Some(out)
    }
}

/// 奇関数・偶関数
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Parity {
    Even,
    Odd,
}
use Parity::{Even, Odd};

/// $P(t)\cos\theta(t)$
struct Wave {
    size: Poly,
    angle: Poly,
}

pub(crate) struct Calc<'a> {
    /// 整数の値だけを取る文字か
    whole: &'a dyn Fn(&str) -> bool,
    /// これ以上開かない式（名前は式の文）
    atoms: RefCell<HashMap<String, Expr>>,
}

impl<'a> Calc<'a> {
    pub(crate) fn new(whole: &'a dyn Fn(&str) -> bool) -> Self {
        Calc { whole, atoms: Default::default() }
    }

    /// $\int_{lo}^{hi}$ `body` $dt$ のちょうどの値。分からなければ None
    pub(crate) fn integral(&self, t: &str, lo: &Expr, hi: &Expr, body: &Expr) -> Option<Expr> {
        match self.even_part(t, lo, hi, body) {
            Some(Expr::Num(v)) if v == 0.0 => Some(Expr::Num(0.0)),
            // 奇の項を落とした残りが定数
            Some(r) if !r.uses_var(t) => Some(bin(BinOp::Mul, bin(BinOp::Sub, hi.clone(), lo.clone()), r)),
            Some(r) => self.waves(t, lo, hi, &r),
            None => self.waves(t, lo, hi, body),
        }
    }

    /// 区間の中点について奇関数の項を落とした中身（1 つも落ちなければ None）。落とすのは、項の全部が連続なときだけ
    pub(crate) fn even_part(&self, t: &str, lo: &Expr, hi: &Expr, body: &Expr) -> Option<Expr> {
        let mid = self.end(lo)?.add(&self.end(hi)?).scale(&part(2));
        // 端の t は外の文字。中点に残ると、中身の t と見分けられない
        if mid.0.keys().any(|m| m.contains_key(t)) {
            return None;
        }
        let at = self.span(lo, hi);
        let mut terms = Vec::new();
        split(body, true, &mut terms);
        if !terms.iter().all(|(_, e)| self.range(e, t, at).is_some()) {
            return None;
        }
        let left: Vec<&(bool, &Expr)> = terms.iter().filter(|(_, e)| self.parity(e, t, &mid) != Some(Odd)).collect();
        if left.len() == terms.len() {
            return None;
        }
        Some(left.into_iter().fold(Expr::Num(0.0), |acc, (plus, e)| {
            let e = (*e).clone();
            match (acc == Expr::Num(0.0), plus) {
                (true, true) => e,
                (true, false) => Expr::Neg(Box::new(e)),
                (false, plus) => bin(if *plus { BinOp::Add } else { BinOp::Sub }, acc, e),
            }
        }))
    }

    /// 端の式（π はそのまま持つ。f64 の値では比べない）
    fn end(&self, e: &Expr) -> Option<Poly> {
        if e.infinity_sign().is_some() { None } else { self.poly(e, "") }
    }

    /// 積分の変数の動く範囲（端が数でなければ全部の実数）
    fn span(&self, lo: &Expr, hi: &Expr) -> (f64, f64) {
        let all = (f64::NEG_INFINITY, f64::INFINITY);
        match (self.range(lo, "", all), self.range(hi, "", all)) {
            (Some(a), Some(b)) => (a.0.min(b.0), a.1.max(b.1)),
            _ => all,
        }
    }

    /// 値のある範囲（少し広め）。t が `at` を動き、ほかの文字がどんな実数でも、式が連続で値を持つと形から分かるときだけ Some
    fn range(&self, e: &Expr, t: &str, at: (f64, f64)) -> Option<(f64, f64)> {
        let inf = f64::INFINITY;
        let of = |e: &Expr| self.range(e, t, at);
        let product = |x: (f64, f64), y: (f64, f64)| {
            let v = [x.0 * y.0, x.0 * y.1, x.1 * y.0, x.1 * y.1];
            if v.iter().any(|v| v.is_nan()) {
                return (-inf, inf);
            }
            (v.iter().copied().fold(inf, f64::min), v.iter().copied().fold(-inf, f64::max))
        };
        // 0 以上と形から分かる（端の丸めを見ない）
        let square = |e: &Expr| matches!(e, Expr::Bin(BinOp::Pow, _, k) if matches!(**k, Expr::Num(k) if k > 0.0 && k % 2.0 == 0.0));
        let (a, b) = match e {
            Expr::Num(v) if v.is_finite() => (*v, *v),
            Expr::Const(Constant::Pi) => (std::f64::consts::PI, std::f64::consts::PI),
            Expr::Const(Constant::E) => (std::f64::consts::E, std::f64::consts::E),
            Expr::Var(v) if v == t => at,
            Expr::Var(_) => (-inf, inf),
            Expr::Neg(a) => {
                let r = of(a)?;
                (-r.1, -r.0)
            }
            Expr::Bin(BinOp::Add, a, b) => {
                let (x, y) = (of(a)?, of(b)?);
                (x.0 + y.0, x.1 + y.1)
            }
            Expr::Bin(BinOp::Sub, a, b) => {
                let (x, y) = (of(a)?, of(b)?);
                (x.0 - y.1, x.1 - y.0)
            }
            Expr::Bin(BinOp::Mul, a, b) => product(of(a)?, of(b)?),
            Expr::Bin(BinOp::Div, a, b) => {
                let (x, y) = (of(a)?, of(b)?);
                // 分母が 0 から離れているか、0 にならない形（書いた数・指数関数）
                if y.0 > 1e-9 || y.1 < -1e-9 {
                    product(x, (1.0 / y.1, 1.0 / y.0))
                } else if never_zero(b) {
                    (-inf, inf)
                } else {
                    return None;
                }
            }
            Expr::Bin(BinOp::Pow, a, b) => {
                let base = of(a)?;
                let k = match &**b {
                    Expr::Num(k) => Some(*k),
                    Expr::Neg(k) => if let Expr::Num(k) = **k { Some(-k) } else { None },
                    _ => None,
                };
                match k {
                    Some(k) if k.fract() == 0.0 && (0.0..=1000.0).contains(&k) => {
                        let (x, y) = (base.0.powf(k), base.1.powf(k));
                        if k == 0.0 {
                            (1.0, 1.0)
                        } else if k % 2.0 == 1.0 {
                            (x, y)
                        } else if base.0 <= 0.0 && base.1 >= 0.0 {
                            (0.0, x.max(y))
                        } else {
                            (x.min(y), x.max(y))
                        }
                    }
                    _ if base.0 > 1e-9 => {
                        of(b)?;
                        (0.0, inf)
                    }
                    Some(k) if k.fract() == 0.0 && (base.1 < -1e-9 || never_zero(a)) => (-inf, inf),
                    _ => return None,
                }
            }
            Expr::Call(Func::Surd, v) if v.len() == 2 => {
                let r = of(&v[0])?;
                match v[1] {
                    Expr::Num(n) if n > 0.0 && n % 2.0 == 1.0 => (-inf, inf),
                    Expr::Num(n) if n > 0.0 && n.fract() == 0.0 && (r.0 > 1e-9 || square(&v[0])) => (0.0, inf),
                    _ => return None,
                }
            }
            Expr::Call(f, v) if v.len() == 1 => {
                let r = of(&v[0])?;
                match f {
                    Func::Sin | Func::Cos | Func::Tanh => (-1.0, 1.0),
                    Func::Atan => (-1.6, 1.6),
                    Func::Exp => (0.0, inf),
                    Func::Sinh | Func::Asinh => (-inf, inf),
                    Func::Cosh => (1.0, inf),
                    Func::Abs => (r.0.max(-r.1).max(0.0), r.0.abs().max(r.1.abs())),
                    Func::Sqrt if r.0 > 1e-9 || square(&v[0]) => (0.0, inf),
                    Func::Ln if r.0 > 1e-9 => (-inf, inf),
                    Func::Tan if r.0 > -1.57 && r.1 < 1.57 => (-inf, inf),
                    Func::Asin if r.0 > -1.0 && r.1 < 1.0 => (-1.6, 1.6),
                    _ => return None,
                }
            }
            _ => return None,
        };
        // 丸めの分だけ広げる。∞ − ∞ などは、分からない側に
        let (a, b) = (if a.is_nan() { -inf } else { a.min(f64::MAX) }, if b.is_nan() { inf } else { b.max(f64::MIN) });
        Some((a - a.abs() * 1e-14, b + b.abs() * 1e-14))
    }

    /// t = mid + s と置いた式の、s についての偶奇（[`Calc::range`] で値があると分かった式だけに使う）
    fn parity(&self, e: &Expr, t: &str, mid: &Poly) -> Option<Parity> {
        if !e.uses_var(t) {
            return Some(Even);
        }
        let shifted = |e: &Expr| self.poly(e, t).and_then(|p| p.put(t, &mid.add(&Poly::var(t)))).map(|p| p.by(t));
        // 多項式は、置き換えて次数を見る
        if let Some(by) = shifted(e) {
            let has = |k: usize| by.iter().skip(k).step_by(2).any(|c| !c.is_zero());
            return match (has(0), has(1)) {
                (_, false) => Some(Even),
                (false, true) => Some(Odd),
                _ => None,
            };
        }
        let of = |e: &Expr| self.parity(e, t, mid);
        match e {
            Expr::Neg(a) => of(a),
            Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => of(a).filter(|p| of(b) == Some(*p)),
            Expr::Bin(BinOp::Mul | BinOp::Div, a, b) => Some(if of(a)? == of(b)? { Even } else { Odd }),
            Expr::Bin(BinOp::Pow, a, b) => match (of(a)?, &**b) {
                (Even, b) => of(b).filter(|p| *p == Even),
                (Odd, Expr::Num(k)) if k.fract() == 0.0 => Some(if k % 2.0 == 0.0 { Even } else { Odd }),
                _ => None,
            },
            Expr::Call(Func::Surd, v) => of(&v[0]),
            Expr::Call(f, v) if v.len() == 1 => {
                if let (Func::Sin | Func::Cos | Func::Tan, Some(by)) = (f, shifted(&v[0])) {
                    // φ + (s の奇関数) の φ が π/2 の整数倍なら、偶奇が決まる
                    if by.iter().skip(2).step_by(2).all(Poly::is_zero) {
                        let half = by[0].turns()?.scale(&rat(2)).value().and_then(|v| num::as_int(&v))?;
                        let even = half % Int::from(2) == Int::ZERO;
                        return Some(if *f == Func::Tan || (*f == Func::Sin) == even { Odd } else { Even });
                    }
                }
                match (of(&v[0])?, f) {
                    (Even, _) => Some(Even),
                    (Odd, Func::Sin | Func::Tan | Func::Sinh | Func::Tanh | Func::Atan | Func::Asin | Func::Asinh) => Some(Odd),
                    (Odd, Func::Cos | Func::Cosh | Func::Abs) => Some(Even),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// 有理数の係数の多項式に直す。`t` を含まない式は、値があると分かるものだけ 1 つの文字にする
    fn poly(&self, e: &Expr, t: &str) -> Option<Poly> {
        let of = |e: &Expr| self.poly(e, t);
        let known = |e: &Expr| of(e).and_then(|p| p.value());
        let direct = match e {
            Expr::Num(v) => return crate::judge::plain_number(*v).map(Poly::constant),
            Expr::Var(v) => return Some(Poly::var(v)),
            Expr::Const(Constant::Pi) => return Some(Poly::var(PI)),
            Expr::Neg(a) => of(a).map(|p| p.scale(&rat(-1))),
            Expr::Bin(BinOp::Add, a, b) => of(a).zip(of(b)).map(|(a, b)| a.add(&b)),
            Expr::Bin(BinOp::Sub, a, b) => of(a).zip(of(b)).map(|(a, b)| a.sub(&b)),
            Expr::Bin(BinOp::Mul, a, b) => of(a).zip(of(b)).and_then(|(a, b)| a.mul(&b)),
            Expr::Bin(BinOp::Div, a, b) => of(a).zip(known(b).filter(|v| num::sign(v) != 0)).map(|(a, k)| a.scale(&(rat(1) / k))),
            Expr::Bin(BinOp::Pow, a, b) => match known(b).and_then(|k| num::as_int(&k)).and_then(|k| i32::try_from(k).ok()) {
                Some(k @ 0..=24) => of(a).and_then(|a| a.pow(k as u32)),
                // 10⁻¹² のような、数の整数乗
                Some(k @ -400..=400) => known(a).filter(|v| num::sign(v) != 0).map(|v| {
                    let v = if k < 0 { rat(1) / v } else { v };
                    Poly::constant((0..k.abs()).fold(rat(1), |acc, _| acc * v.clone()))
                }),
                _ => None,
            },
            _ => None,
        };
        if direct.is_some() || !t.is_empty() && e.uses_var(t) {
            return direct;
        }
        self.range(e, "", (0.0, 0.0))?;
        Some(self.atom(e.clone()))
    }

    fn atom(&self, e: Expr) -> Poly {
        let name = format!("#{e:?}");
        self.atoms.borrow_mut().insert(name.clone(), e);
        Poly::var(&name)
    }

    /// 多項式を式に戻す（f64 に収まらない分数があれば None）
    fn written(&self, p: &Poly) -> Option<Expr> {
        let small = |k: Int| i64::try_from(k).ok().filter(|k| k.abs() < 1 << 53).map(|k| Expr::Num(k as f64));
        let mut out: Option<Expr> = None;
        for (m, r) in &p.0 {
            let minus = num::sign(r) < 0;
            let top = if minus { -r.numerator().clone() } else { r.numerator().clone() };
            let (n, d) = (small(top)?, small(Int::from(r.denominator().clone()))?);
            let mut e = (n != Expr::Num(1.0) || m.is_empty()).then_some(n);
            for (v, k) in m {
                let x = if v == PI { Expr::Const(Constant::Pi) } else { self.atoms.borrow().get(v).cloned().unwrap_or_else(|| Expr::Var(v.clone())) };
                let x = if *k == 1 { x } else { bin(BinOp::Pow, x, Expr::Num(*k as f64)) };
                e = Some(match e {
                    Some(e) => bin(BinOp::Mul, e, x),
                    None => x,
                });
            }
            let e = e?;
            let e = if d == Expr::Num(1.0) { e } else { bin(BinOp::Div, e, d) };
            out = Some(match (out, minus) {
                (None, false) => e,
                (None, true) => Expr::Neg(Box::new(e)),
                (Some(o), false) => bin(BinOp::Add, o, e),
                (Some(o), true) => bin(BinOp::Sub, o, e),
            });
        }
        Some(out.unwrap_or(Expr::Num(0.0)))
    }

    /// 整数の値だけを取る多項式か
    fn is_whole(&self, p: &Poly) -> bool {
        p.0.iter().all(|(m, r)| num::as_int(r).is_some() && m.keys().all(|v| (self.whole)(v)))
    }

    /// $\cos\theta$。$\theta=\pi I+j\frac\pi2+r$（I は整数の式、j は整数）なら $(-1)^I\cos(j\frac\pi2+r)$
    fn cosine(&self, angle: &Poly) -> Option<Poly> {
        // 角を、π × 整数の式の偶奇（odd）・π/2 の個数（quarters）・残り（rest）に分ける
        let (mut odd, mut quarters, mut rest) = (Poly::default(), 0i64, Poly::default());
        for (m, r) in &angle.0 {
            let one = Poly(BTreeMap::from([(m.clone(), r.clone())]));
            let turns = one.turns();
            if let Some(half) = turns.as_ref().and_then(|k| k.value()).and_then(|v| num::as_int(&(v * rat(2)))) {
                quarters = i64::try_from((half % Int::from(4) + Int::from(4)) % Int::from(4)).ok()?;
            } else if let Some(k) = turns.filter(|k| self.is_whole(k)) {
                // 係数が偶数の項は、角を 2π の倍数だけ動かす
                if num::as_int(r)? % Int::from(2) != Int::ZERO {
                    odd = odd.add(&k.scale(&(rat(1) / r.clone())));
                }
            } else {
                rest = rest.add(&one);
            }
        }
        let out = if rest.is_zero() {
            Poly::constant(rat([1, 0, -1, 0][quarters as usize]))
        } else {
            // cos は偶関数・sin は奇関数なので、残りの頭の項を正にそろえる
            let lead = rest.lead();
            let arg = self.written(&rest.scale(&rat(lead)))?;
            let (f, sign) = [(Func::Cos, 1), (Func::Sin, -lead), (Func::Cos, -1), (Func::Sin, lead)][quarters as usize];
            self.atom(Expr::Call(f, vec![arg])).scale(&rat(sign))
        };
        if odd.is_zero() || out.is_zero() {
            return Some(out);
        }
        out.mul(&self.atom(bin(BinOp::Pow, Expr::Neg(Box::new(Expr::Num(1.0))), self.written(&odd)?)))
    }

    /// 整数 k の $\sin(k\pi+r)$・$\cos(k\pi+r)$ を簡単にした式（整数の文字が角に無ければ None）
    pub(crate) fn turn(&self, f: Func, arg: &Expr) -> Option<Expr> {
        let angle = self.poly(arg, "")?;
        let turns = |(m, r): (&BTreeMap<String, u32>, &Rat)| m.len() > 1 && Poly(BTreeMap::from([(m.clone(), r.clone())])).turns().is_some_and(|k| self.is_whole(&k));
        if !angle.0.iter().any(turns) {
            return None;
        }
        let angle = if f == Func::Sin { angle.sub(&quarter()) } else { angle };
        self.written(&self.cosine(&angle)?)
    }

    /// $\sum P_j(t)\cos\theta_j(t)$ に直す（$\theta_j$ は t の 1 次以下）
    fn unfold(&self, e: &Expr, t: &str) -> Option<Vec<Wave>> {
        if let Some(size) = self.poly(e, t) {
            return Some(vec![Wave { size, angle: Poly::default() }]);
        }
        let product = |a: Vec<Wave>, b: Vec<Wave>| -> Option<Vec<Wave>> {
            let mut out = Vec::new();
            for x in &a {
                for y in &b {
                    let size = x.size.mul(&y.size)?;
                    if x.angle.is_zero() || y.angle.is_zero() {
                        out.push(Wave { size, angle: x.angle.add(&y.angle) });
                    } else {
                        let size = size.scale(&part(2));
                        out.push(Wave { size: size.clone(), angle: x.angle.sub(&y.angle) });
                        out.push(Wave { size, angle: x.angle.add(&y.angle) });
                    }
                }
            }
            (out.len() <= WAVES).then_some(out)
        };
        let scaled = |v: Vec<Wave>, k: Rat| v.into_iter().map(|w| Wave { size: w.size.scale(&k), ..w }).collect::<Vec<_>>();
        match e {
            Expr::Neg(a) => Some(scaled(self.unfold(a, t)?, rat(-1))),
            Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
                let mut out = self.unfold(a, t)?;
                out.extend(scaled(self.unfold(b, t)?, rat(if *op == BinOp::Add { 1 } else { -1 })));
                (out.len() <= WAVES).then_some(out)
            }
            Expr::Bin(BinOp::Mul, a, b) => product(self.unfold(a, t)?, self.unfold(b, t)?),
            Expr::Bin(BinOp::Div, a, b) => {
                let k = self.poly(b, t)?.value().filter(|v| num::sign(v) != 0)?;
                Some(scaled(self.unfold(a, t)?, rat(1) / k))
            }
            Expr::Bin(BinOp::Pow, a, b) => {
                let Expr::Num(k) = **b else { return None };
                if k.fract() != 0.0 || !(1.0..=6.0).contains(&k) {
                    return None;
                }
                (1..k as usize).try_fold(self.unfold(a, t)?, |acc, _| product(acc, self.unfold(a, t)?))
            }
            Expr::Call(f @ (Func::Sin | Func::Cos), v) => {
                let angle = self.poly(&v[0], t)?;
                let angle = if *f == Func::Sin { angle.sub(&quarter()) } else { angle };
                (angle.by(t).len() <= 2).then(|| vec![Wave { size: Poly::constant(rat(1)), angle }])
            }
            _ => None,
        }
    }

    /// 多項式 × sin・cos の積の和の積分
    fn waves(&self, t: &str, lo: &Expr, hi: &Expr, body: &Expr) -> Option<Expr> {
        let (a, b) = (self.end(lo)?, self.end(hi)?);
        let waves = self.unfold(body, t)?;
        if waves.iter().all(|w| w.angle.is_zero()) {
            return None;
        }
        // 同じ角の波をまとめてから開く
        let mut sizes: BTreeMap<Poly, Poly> = BTreeMap::new();
        for w in waves {
            let e = sizes.entry(w.angle.scale(&rat(w.angle.lead()))).or_default();
            *e = e.add(&w.size);
        }
        let (mut total, mut cases) = (Poly::default(), Vec::new());
        for (angle, size) in &sizes {
            let by = angle.by(t);
            // 周波数が 0 のとき: 多項式の積分 × cos φ
            let still = || -> Option<Poly> {
                let mut out = Poly::default();
                for (c, k) in size.by(t).iter().zip(1u32..) {
                    out = out.add(&c.mul(&b.pow(k)?.sub(&a.pow(k)?))?.scale(&part(k)));
                }
                out.mul(&self.cosine(&by[0])?)
            };
            let Some(k) = by.get(1).filter(|k| !k.is_zero()) else {
                total = total.add(&still()?);
                continue;
            };
            let over = match k.value() {
                Some(v) => Poly::constant(rat(1) / v),
                None => self.atom(bin(BinOp::Div, Expr::Num(1.0), self.written(k)?)),
            };
            // P cos θ の原始関数は Σ_j (−1)^j P^(j) cos(θ − (j + 1)π/2) / k^(j+1)
            let (mut moving, mut p, mut scale, mut shift) = (Poly::default(), size.clone(), over.clone(), quarter());
            while !p.is_zero() {
                let at = |x: &Poly| -> Option<Poly> { p.put(t, x)?.mul(&self.cosine(&angle.put(t, x)?.sub(&shift))?) };
                moving = moving.add(&at(&b)?.sub(&at(&a)?).mul(&scale)?);
                (p, scale, shift) = (p.slope(t), scale.mul(&over)?.scale(&rat(-1)), shift.add(&quarter()));
            }
            if k.value().is_some() {
                total = total.add(&moving);
                continue;
            }
            // k が 0 になりうるので、場合分け
            let (up, down) = (self.written(k)?, self.written(&k.scale(&rat(-1)))?);
            let (moving, still) = (self.written(&moving)?, self.written(&still()?)?);
            if moving == still {
                total = total.add(&self.atom(moving));
                continue;
            }
            let n = Expr::Num;
            cases.push(Expr::Call(Func::Piece, vec![n(1.0), n(1.0), up, moving.clone(), n(1.0), n(1.0), down, moving, n(0.0), n(0.0), still]));
        }
        total.0.retain(|m, _| !m.contains_key("#Num(0.0)"));
        let total = self.written(&total)?;
        Some(cases.into_iter().fold(total, |acc, c| if acc == Expr::Num(0.0) { c } else { bin(BinOp::Add, acc, c) }))
    }
}

/// $\frac\pi2$
fn quarter() -> Poly {
    Poly::var(PI).scale(&part(2))
}

/// 0 にならない形の式か（指数関数・0 でない数）
fn never_zero(e: &Expr) -> bool {
    match e {
        Expr::Num(v) => *v != 0.0,
        Expr::Const(_) => true,
        Expr::Neg(a) => never_zero(a),
        Expr::Call(Func::Exp, _) => true,
        Expr::Bin(BinOp::Pow, a, _) => never_zero(a),
        Expr::Bin(BinOp::Mul | BinOp::Div, a, b) => never_zero(a) && never_zero(b),
        _ => false,
    }
}

/// 和を項に分ける（符号つき）
fn split<'e>(e: &'e Expr, plus: bool, out: &mut Vec<(bool, &'e Expr)>) {
    match e {
        Expr::Neg(a) => split(a, !plus, out),
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            split(a, plus, out);
            split(b, plus == (*op == BinOp::Add), out);
        }
        _ => out.push((plus, e)),
    }
}

/// 式の形で、いつも 0 と分かるか（虚数単位は、ただの文字と見る）
pub(crate) fn is_zero(e: &Expr) -> bool {
    let e = e.rewrite(&|x| matches!(x, Expr::Const(Constant::I)).then(|| Expr::Var("#i".into())));
    Calc::new(&|_| false).poly(&e, "").is_some_and(|p| p.is_zero())
}
