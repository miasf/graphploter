//! 偏角 $\theta$ の入った係数の計算。係数は $\sum_kc_ke^{i\alpha_k}$（$c_k$ は平方根の数の複素数、$\alpha_k$ は $\theta$ などの有理数倍と有理数の和）。
//!
//! 0 かどうかを丸めた小数で決めない:
//!
//! - 角が $\pi$ の有理数倍（15° の倍数）なら、$e^{i\alpha}$ は平方根の数なので $c_k$ に入る
//! - 0 でない有理数の角（スライダーの 0.7 など）は、違う有理数 $r_k$ の $e^{ir_k}$ が代数的数の上で 1 次独立
//!   （リンデマン・ワイエルシュトラスの定理）なので、項がまとめて消えるときだけ 0
//! - 決めていない文字のままの角は、文字の恒等式として 0 のときだけ 0

use fieldnum::trees::CollectTree as _;
use std::collections::BTreeMap;

use num_complex::Complex64 as C;

use crate::eval::Params;
use crate::exact::algebraic::QRad;
use crate::exact::num::{rat_of_literal, Rat};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};
use crate::varieties::field::{near, Field, Poly};
use crate::views::singular::numbers::Cx;

/// $\pi$ の有理数倍 + 有理数 + 決めていない文字の有理数倍
#[derive(Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Angle {
    turn: Rat,
    plain: Rat,
    letters: BTreeMap<String, Rat>,
}

impl Angle {
    fn is_zero(&self) -> bool {
        self.turn.is_zero() && self.plain.is_zero() && self.letters.is_empty()
    }

    fn add(&self, o: &Angle) -> Angle {
        let mut letters = self.letters.clone();
        for (n, q) in &o.letters {
            let v = letters.get(n).cloned().unwrap_or(Rat::ZERO) + q;
            if v.is_zero() {
                letters.remove(n);
            } else {
                letters.insert(n.clone(), v);
            }
        }
        Angle { turn: self.turn.clone() + &o.turn, plain: self.plain.clone() + &o.plain, letters }
    }

    fn scale(&self, q: &Rat) -> Angle {
        if q.is_zero() {
            return Angle::default();
        }
        Angle { turn: self.turn.clone() * q, plain: self.plain.clone() * q, letters: self.letters.iter().map(|(n, v)| (n.clone(), v.clone() * q)).collect_tree() }
    }
}

/// スライダーの値の角。$\pi$ の有理数倍を倍精度に丸めた数なら、その有理数倍
pub(super) fn angle_of(v: f64) -> Option<Angle> {
    let u = v / std::f64::consts::PI;
    for q in 1..=360u32 {
        let p = (u * f64::from(q)).round();
        if p == 0.0 || p.abs() > 1e6 {
            continue;
        }
        if (p * std::f64::consts::PI / f64::from(q) - v).abs() <= 4.0 * f64::EPSILON * v.abs() {
            return Some(Angle { turn: Rat::from(p as i64) / Rat::from(q), ..Angle::default() });
        }
    }
    Some(Angle { plain: rat_of_literal(v)?, ..Angle::default() })
}

/// $\sum c_ke^{i\alpha_k}$（鍵の `turn` は $[0,\frac1{12})$。残りは $c_k$ に入れてある）
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Wave(BTreeMap<Angle, Cx>);

impl Wave {
    pub fn of(c: Cx) -> Wave {
        Wave(if c.is_zero() { BTreeMap::new() } else { [(Angle::default(), c)].into() })
    }

    /// $e^{i\alpha}$
    pub fn unit(a: &Angle) -> Option<Wave> {
        let twelve = Rat::from(12);
        let k = (a.turn.clone() * &twelve).floor();
        let left = a.turn.clone() - Rat::from(k.clone()) / &twelve;
        let c = crate::varieties::angles::unit(&(Rat::from(k) / twelve))?;
        Some(Wave([(Angle { turn: left, ..a.clone() }, c)].into()))
    }

    pub fn conj(&self) -> Option<Wave> {
        let mut out = Wave::of(Cx::zero());
        for (a, c) in &self.0 {
            let c = Cx { re: c.re.clone(), im: c.im.neg() };
            out = out.plus(&Wave::unit(&a.scale(&Rat::from(-1)))?.times(&Wave::of(c)));
        }
        Some(out)
    }

    /// 角の無い数なら、その値
    pub fn exact(&self) -> Option<Cx> {
        match self.0.len() {
            0 => Some(Cx::zero()),
            1 => self.0.iter().next().filter(|(a, _)| a.is_zero()).map(|(_, c)| c.clone()),
            _ => None,
        }
    }

    /// 小数の値。決めていない文字には、特別でない値を入れる（比の見当を付けるだけに使う）
    pub fn sample(&self) -> C {
        self.0.iter().map(|(a, c)| {
            let free: f64 = a.letters.iter().map(|(n, q)| q.to_f64().value() * (0.739_085_1 + n.bytes().map(f64::from).sum::<f64>() * 0.013_7)).sum();
            let known = a.turn.to_f64().value() * std::f64::consts::PI + a.plain.to_f64().value();
            near(c) * C::from_polar(1.0, known + free)
        }).sum()
    }

    /// 決めていない文字 `letter` を $q\pi$ に
    pub fn put(&self, letter: &str, q: &Rat) -> Option<Wave> {
        let mut out = Wave::zero();
        for (a, c) in &self.0 {
            let mut b = a.clone();
            if let Some(k) = b.letters.remove(letter) {
                b.turn = b.turn.clone() + k * q;
            }
            out = out.plus(&Wave::unit(&b)?.times(&Wave::of(c.clone())));
        }
        Some(out)
    }

    /// 角の差 $(k_a-k_b)\theta$ が全部 $\pi$ の整数倍になる $\theta=\frac{j\pi}D$ の $D$（どの係数も実数倍の $e^{ik\theta}$ のとき）
    pub fn steps(g: &[Poly<Wave>], letter: &str) -> Option<u32> {
        let mut d: u32 = 0;
        for p in g {
            let mut first: Option<Rat> = None;
            for w in p.t.values() {
                let (a, c) = w.0.iter().next().filter(|_| w.0.len() == 1)?;
                if !c.is_real() || !a.turn.is_zero() || !a.plain.is_zero() || a.letters.keys().any(|n| n != letter) {
                    return None;
                }
                let k = a.letters.get(letter).cloned().unwrap_or(Rat::ZERO);
                let gap = first.get_or_insert_with(|| k.clone()).clone() - k;
                let gap = gap.denominator().is_one().then(|| i64::try_from(gap.numerator().clone()).ok()).flatten()?;
                let (mut x, mut y) = (d, u32::try_from(gap.unsigned_abs()).ok()?);
                while y > 0 {
                    (x, y) = (y, x % y);
                }
                d = x;
            }
        }
        (1..=12).contains(&d).then_some(d)
    }

    /// 0 か。言い切れなければ None
    pub fn is_zero(&self) -> Option<bool> {
        // 有理数の角・文字の並びが違う組は、互いに 1 次独立
        let mut groups: BTreeMap<(&Rat, &BTreeMap<String, Rat>), Vec<(&Rat, &Cx)>> = BTreeMap::new();
        for (a, c) in self.0.iter().filter(|x| !x.1.is_zero()) {
            groups.entry((&a.plain, &a.letters)).or_default().push((&a.turn, c));
        }
        let mut sure = true;
        for g in groups.values() {
            if let [_] = g[..] {
                return Some(false);
            }
            let terms: Vec<C> = g.iter().map(|(t, c)| near(c) * C::from_polar(1.0, t.to_f64().value() * std::f64::consts::PI)).collect();
            let size: f64 = terms.iter().map(|c| c.norm()).sum();
            if terms.iter().sum::<C>().norm() > 1e-10 * size {
                return Some(false);
            }
            sure = false;
        }
        sure.then_some(true)
    }

    fn part(&self, imaginary: bool) -> Option<Wave> {
        let other = self.conj()?;
        let half = Rat::ONE / Rat::from(2);
        let c = if imaginary { Cx { re: QRad::rational(Rat::ZERO), im: QRad::rational(-half) } } else { Cx::rational(half) };
        Some(self.plus(&if imaginary { other.minus_self() } else { other }).times(&Wave::of(c)))
    }

    pub fn re(&self) -> Option<Wave> {
        self.part(false)
    }

    pub fn im(&self) -> Option<Wave> {
        self.part(true)
    }
}

impl Field for Wave {
    fn zero() -> Wave {
        Wave(BTreeMap::new())
    }
    fn one() -> Wave {
        Wave::of(Cx::one())
    }
    fn plus(&self, o: &Wave) -> Wave {
        let mut out = self.0.clone();
        for (a, c) in &o.0 {
            let v = out.get(a).map_or_else(|| c.clone(), |x| x.add(c));
            if v.is_zero() {
                out.remove(a);
            } else {
                out.insert(a.clone(), v);
            }
        }
        Wave(out)
    }
    fn times(&self, o: &Wave) -> Wave {
        let mut out = Wave::zero();
        for (a, c) in &self.0 {
            for (b, d) in &o.0 {
                // 1/12 より小さい分どうしの和なので、単位は必ず書ける
                if let Some(u) = Wave::unit(&a.add(b)) {
                    out = out.plus(&Wave(u.0.into_iter().map(|(k, e)| (k, e.mul(&c.mul(d)))).collect_tree()));
                }
            }
        }
        out
    }
    fn minus_self(&self) -> Wave {
        Wave(self.0.iter().map(|(a, c)| (a.clone(), c.neg())).collect_tree())
    }
    fn inverse(&self) -> Option<Wave> {
        let (a, c) = self.0.iter().next().filter(|_| self.0.len() == 1)?;
        Some(Wave::unit(&a.scale(&Rat::from(-1)))?.times(&Wave::of(c.inverse()?)))
    }
    fn vanishes(&self) -> bool {
        self.0.is_empty()
    }
    fn of(q: &Rat) -> Wave {
        Wave::of(Cx::rational(q.clone()))
    }
}

pub(super) type Pw = Poly<Wave>;

/// 次数の目安（$z^{1000}$ を展開しない）
const DEGREE: u32 = 60;

/// 式を読む決まり: 動く文字・スライダーの値・値を決めずに角として残してよい文字
pub(super) struct Reader<'a> {
    pub names: &'a [String],
    pub params: &'a Params,
    /// 決めていない角の文字（見つけたら足す）
    pub open: &'a std::cell::RefCell<Vec<String>>,
}

impl Reader<'_> {
    fn constant(&self, c: Cx) -> Pw {
        Poly::constant(self.names.len(), Wave::of(c))
    }

    /// 実数の角と虚部 $a+bi$（$e^{(\dots)}$ の指数・三角関数の中）
    fn line(&self, e: &Expr) -> Option<[Angle; 2]> {
        let two = |a: &Expr, b: &Expr| Some((self.line(a)?, self.line(b)?));
        let real = |a: Angle| Some([a, Angle::default()]);
        // 数だけなら、その値
        let plain = |v: &[Angle; 2]| v.iter().all(|a| a.turn.is_zero() && a.letters.is_empty()).then(|| (v[0].plain.clone(), v[1].plain.clone()));
        let times = |v: &[Angle; 2], c: &(Rat, Rat)| [v[0].scale(&c.0).add(&v[1].scale(&-c.1.clone())), v[0].scale(&c.1).add(&v[1].scale(&c.0))];
        match e {
            Expr::Num(v) => real(Angle { plain: rat_of_literal(*v)?, ..Angle::default() }),
            Expr::Const(Constant::Pi) => real(Angle { turn: Rat::ONE, ..Angle::default() }),
            Expr::Const(Constant::I) => Some([Angle::default(), Angle { plain: Rat::ONE, ..Angle::default() }]),
            Expr::Var(v) if self.names.contains(v) => None,
            Expr::Var(v) => match self.params.get(v) {
                Some(c) => (c.im == 0.0).then(|| angle_of(c.re)).flatten().and_then(real),
                None => {
                    let mut open = self.open.borrow_mut();
                    if !open.contains(v) {
                        open.push(v.clone());
                    }
                    real(Angle { letters: [(v.clone(), Rat::ONE)].into(), ..Angle::default() })
                }
            },
            Expr::Neg(a) => Some(self.line(a)?.map(|x| x.scale(&Rat::from(-1)))),
            Expr::Bin(BinOp::Add, a, b) => two(a, b).map(|([a, b], [c, d])| [a.add(&c), b.add(&d)]),
            Expr::Bin(BinOp::Sub, a, b) => two(a, b).map(|([a, b], [c, d])| [a.add(&c.scale(&Rat::from(-1))), b.add(&d.scale(&Rat::from(-1)))]),
            Expr::Bin(BinOp::Mul, a, b) => {
                let (a, b) = two(a, b)?;
                match (plain(&a), plain(&b)) {
                    (Some(c), _) => Some(times(&b, &c)),
                    (_, Some(c)) => Some(times(&a, &c)),
                    _ => None,
                }
            }
            Expr::Bin(BinOp::Div, a, b) => {
                let (a, b) = two(a, b)?;
                let c = plain(&b).filter(|c| c.1.is_zero() && !c.0.is_zero())?;
                Some(times(&a, &(Rat::ONE / c.0, Rat::ZERO)))
            }
            _ => None,
        }
    }

    fn exponential(&self, e: &Expr) -> Option<Wave> {
        let [a, b] = self.line(e)?;
        a.is_zero().then(|| Wave::unit(&b)).flatten()
    }

    /// 文字 `names` の多項式（係数は角の入った数）
    pub fn read(&self, e: &Expr) -> Option<Pw> {
        let n = self.names.len();
        let sub = |e: &Expr| self.read(e);
        let small = |p: Pw| (p.degree() <= DEGREE).then_some(p);
        match e {
            Expr::Num(v) => Some(self.constant(Cx::rational(rat_of_literal(*v)?))),
            Expr::Const(Constant::I) => Some(self.constant(Cx { re: QRad::rational(Rat::ZERO), im: QRad::rational(Rat::ONE) })),
            Expr::Var(v) => match self.names.iter().position(|x| x == v) {
                Some(k) => Some(Poly::var(n, k)),
                None => {
                    let c = self.params.get(v)?;
                    Some(self.constant(Cx { re: QRad::rational(rat_of_literal(c.re)?), im: QRad::rational(rat_of_literal(c.im)?) }))
                }
            },
            Expr::Neg(a) => Some(sub(a)?.neg()),
            Expr::Bin(BinOp::Add, a, b) => Some(sub(a)?.add(&sub(b)?)),
            Expr::Bin(BinOp::Sub, a, b) => Some(sub(a)?.sub(&sub(b)?)),
            Expr::Bin(BinOp::Mul, a, b) => small(sub(a)?.mul(&sub(b)?)),
            Expr::Bin(BinOp::Div, a, b) => Some(sub(a)?.scale(&sub(b)?.as_constant()?.inverse()?)),
            Expr::Bin(BinOp::Pow, a, k) => {
                if matches!(**a, Expr::Const(Constant::E)) {
                    return Some(Poly::constant(n, self.exponential(k)?));
                }
                let k = sub(k)?.as_constant()?.exact()?.as_rational()?;
                let k: i64 = k.denominator().is_one().then(|| i64::try_from(k.numerator().clone()).ok()).flatten()?;
                let a = sub(a)?;
                let a = if k < 0 { Poly::constant(n, a.as_constant()?.inverse()?) } else { a };
                let k = u32::try_from(k.unsigned_abs()).ok().filter(|k| u64::from(*k) * u64::from(a.degree().max(1)) <= u64::from(DEGREE))?;
                Some(a.pow(k))
            }
            Expr::Call(Func::Exp, v) if v.len() == 1 => Some(Poly::constant(n, self.exponential(&v[0])?)),
            Expr::Call(f @ (Func::Cos | Func::Sin), v) if v.len() == 1 => {
                let [a, b] = self.line(&v[0])?;
                let w = b.is_zero().then(|| Wave::unit(&a)).flatten()?;
                Some(Poly::constant(n, if *f == Func::Cos { w.re()? } else { w.im()? }))
            }
            Expr::Call(Func::Sqrt, v) if v.len() == 1 => {
                let q = sub(&v[0])?.as_constant()?.exact()?.as_rational()?;
                let root = QRad::sqrt_rational(&if q < Rat::ZERO { -q.clone() } else { q.clone() })?;
                let zero = QRad::rational(Rat::ZERO);
                Some(self.constant(if q < Rat::ZERO { Cx { re: zero, im: root } } else { Cx { re: root, im: zero } }))
            }
            _ => None,
        }
    }

    /// 点の式 $p+\lambda v$・$(e^{i\theta}s,e^{i\theta}t)$ の成分
    pub fn vector(&self, e: &Expr) -> Option<Vec<Pw>> {
        let sub = |e: &Expr| self.vector(e);
        let scaled = |c: &Expr, v: &Expr| {
            let c = self.read(c)?;
            Some(sub(v)?.iter().map(|x| x.mul(&c)).collect::<Vec<_>>())
        };
        let zipped = |a: Vec<Pw>, b: Vec<Pw>| (a.len() == b.len()).then(|| a.iter().zip(&b).map(|(x, y)| x.add(y)).collect());
        match e {
            Expr::Tuple(v) => v.iter().map(|x| self.read(x)).collect(),
            // λ(1, i) は、λ の呼び出しと読まれていることがある
            Expr::Apply { name, primes: 0, args } if self.names.contains(name) && args.len() > 1 => scaled(&Expr::Var(name.clone()), &Expr::Tuple(args.clone())),
            Expr::Neg(a) => Some(sub(a)?.iter().map(Poly::neg).collect()),
            Expr::Bin(BinOp::Add, a, b) => zipped(sub(a)?, sub(b)?),
            Expr::Bin(BinOp::Sub, a, b) => zipped(sub(a)?, sub(b)?.iter().map(Poly::neg).collect()),
            Expr::Bin(BinOp::Mul, a, b) => scaled(a, b).or_else(|| scaled(b, a)),
            Expr::Bin(BinOp::Div, a, b) => {
                let c = self.read(b)?.as_constant()?.inverse()?;
                Some(sub(a)?.iter().map(|x| x.scale(&c)).collect())
            }
            _ => None,
        }
    }
}

/// 平方根の数の、計算エンジンの文
pub(super) fn engine(c: &Cx) -> String {
    let one = |q: &QRad| crate::exact::latex::to_engine(&q.to_term());
    match (c.re.is_zero(), c.im.is_zero()) {
        (_, true) => format!("({})", one(&c.re)),
        (true, _) => format!("(({})*i)", one(&c.im)),
        _ => format!("(({})+({})*i)", one(&c.re), one(&c.im)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wave(v: f64) -> Wave {
        Wave::unit(&angle_of(v).unwrap()).unwrap()
    }

    #[test]
    fn angles_are_settled_without_rounding() {
        use std::f64::consts::PI;
        // e^{iπ/2} = i・e^{iπ/4}² = i
        let i = Cx { re: QRad::rational(Rat::ZERO), im: QRad::rational(Rat::ONE) };
        assert_eq!(wave(PI / 2.0).exact(), Some(i.clone()));
        assert_eq!(wave(PI / 4.0).times(&wave(PI / 4.0)).exact(), Some(i));
        // e^{iπ/7} の 14 乗は 1
        assert_eq!((0..14).fold(Wave::one(), |p, _| p.times(&wave(PI / 7.0))).exact(), Some(Cx::one()));
        // sin 1.4 ≠ 0。1.57 は π/2 ではない
        assert_eq!(wave(1.4).im().unwrap().is_zero(), Some(false));
        assert_eq!(wave(1.57).re().unwrap().is_zero(), Some(false));
        // |e^{0.7i}|² = 1
        let w = wave(0.7);
        assert_eq!(w.times(&w.conj().unwrap()).exact(), Some(Cx::one()));
    }
}
