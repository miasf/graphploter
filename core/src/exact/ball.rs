//! 式の高い精度の値（誤差の幅つき）と 0 の判定（計画 `docs/plan-exact-core.md` の EX3）。
//!
//! 値は複素数のボール: 中心 `re + i·im`（dashu の `FBig`。正しく丸めた演算）と、半径 `rad`（真の値は中心から `rad` 以内）。
//! 半径は f64 では小さい値（$2^{-1024}$ など）があふれるので、仮数と 2 の指数の組 [`Mag`] で、いつも上向きに丸めて持つ。
//!
//! - 四則: 半径を伝える式（積なら $|a|r_b + |b|r_a + r_ar_b$）に、丸めの誤差（結果の大きさ × $2^{1-p}$）を足す
//! - 関数: 引数の半径を、導関数の大きさの上限で伝える（$\exp$ は $|e^z|(e^r - 1)$、$\ln$ は $\frac{r}{|z| - r}$、$\sin$ は実数なら $r$）
//! - 分岐のある関数（$\ln$・べき）は、ボールが分岐の切れ目（負の実軸）にかかったら「決まらない」
//! - 定数（$\gamma$・$G$・$\zeta(n)$・$\Gamma$・$\psi$）は [`consts`](super::consts) の方法で、誤差が $2^{-p}$ より小さくなるように計算する
//! - 文字は、[`with_values`] で値を入れたときだけ計算できる（EX10 の高い精度の数値: 積分の変数・Σ の添字に数を入れる）

use super::num::{Int, Rat};
use super::term::{Atom, Term};
use crate::functions::Func;
use dashu::base::{Abs, BitTest, Sign};
use dashu::float::round::mode::HalfEven;
use dashu::float::FBig;
use std::cell::RefCell;
use std::collections::HashMap;

pub type F = FBig<HalfEven, 2>;

/// 上向きに丸めた正の大きさ $m \cdot 2^e$（$0.5 \le m < 1$、または 0）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mag {
    m: f64,
    e: i64,
}

const UP: f64 = 1.0 + 4.0 * f64::EPSILON;

impl Mag {
    pub const ZERO: Mag = Mag { m: 0.0, e: 0 };

    fn norm(m: f64, e: i64) -> Mag {
        if m == 0.0 || !m.is_finite() {
            return if m.is_finite() { Mag::ZERO } else { Mag { m: 0.75, e: i64::MAX / 4 } };
        }
        let (fm, fe) = frexp(m);
        Mag { m: fm * UP, e: e + fe }
    }

    pub fn from_f64(x: f64) -> Mag {
        Mag::norm(x.abs(), 0)
    }

    /// $2^k$
    pub fn pow2(k: i64) -> Mag {
        Mag { m: 0.5, e: k + 1 }
    }

    pub fn is_zero(&self) -> bool {
        self.m == 0.0
    }

    pub fn add(self, o: Mag) -> Mag {
        if self.is_zero() {
            return o;
        }
        if o.is_zero() {
            return self;
        }
        let (a, b) = if self.e >= o.e { (self, o) } else { (o, self) };
        let d = a.e - b.e;
        let bm = if d > 1100 { f64::MIN_POSITIVE } else { b.m * 2f64.powi(-(d as i32)) };
        Mag::norm(a.m + bm, a.e)
    }

    pub fn mul(self, o: Mag) -> Mag {
        if self.is_zero() || o.is_zero() {
            return Mag::ZERO;
        }
        Mag::norm(self.m * o.m, self.e + o.e)
    }

    pub fn scale(self, k: f64) -> Mag {
        self.mul(Mag::from_f64(k))
    }

    /// 上向きの割り算 self / o（o は 0 でない下限として使う）
    pub fn div(self, o: Mag) -> Mag {
        if self.is_zero() {
            return Mag::ZERO;
        }
        if o.is_zero() {
            return Mag { m: 0.75, e: i64::MAX / 4 };
        }
        Mag::norm(self.m / o.m, self.e - o.e)
    }

    /// 下向きの比べ: self < o
    pub fn lt(&self, o: &Mag) -> bool {
        if self.is_zero() {
            return !o.is_zero();
        }
        if o.is_zero() {
            return false;
        }
        (self.e, self.m) < (o.e, o.m)
    }

    /// f64 にする（あふれたら ∞、小さすぎたら 0）
    pub fn to_f64(&self) -> f64 {
        if self.is_zero() {
            0.0
        } else if self.e > 1100 {
            f64::INFINITY
        } else if self.e < -1100 {
            0.0
        } else {
            self.m * 2f64.powi(self.e as i32)
        }
    }

    /// $\log_2$ の大きさ（おおよそ）
    pub fn log2(&self) -> f64 {
        if self.is_zero() {
            f64::NEG_INFINITY
        } else {
            self.e as f64 + self.m.log2()
        }
    }
}

fn frexp(x: f64) -> (f64, i64) {
    if x == 0.0 {
        return (0.0, 0);
    }
    let bits = x.to_bits();
    let exp = ((bits >> 52) & 0x7ff) as i64;
    if exp == 0 {
        // 非正規化数
        let (m, e) = frexp(x * 2f64.powi(64));
        return (m, e - 64);
    }
    let m = f64::from_bits((bits & !(0x7ff << 52)) | (1022 << 52));
    (m, exp - 1022)
}

/// FBig の大きさ（上向き）
pub fn mag_of(x: &F) -> Mag {
    let r = x.repr();
    let s = r.significand();
    if s.is_zero() {
        return Mag::ZERO;
    }
    let bits = s.clone().abs().bit_len() as i64;
    let shift = (bits - 60).max(0);
    let top: Int = Int::from(s.clone().abs()) >> shift as usize;
    // 切り捨てた下の桁があるときだけ 1 を足す（ちょうどの 2^k を 2 倍に見積もらない。f64 にする丸めは Mag::norm の UP が覆う。EX10）
    let topf = top.to_f64().value() + if shift > 0 { 1.0 } else { 0.0 };
    Mag::norm(topf, r.exponent() as i64 + shift)
}

/// 丸めの誤差の上限（|x| × 2^{1−p}）
fn round_err(x: &F, p: usize) -> Mag {
    mag_of(x).mul(Mag::pow2(1 - p as i64))
}

pub fn fl_int(n: &Int, p: usize) -> F {
    F::from(n.clone()).with_precision(p).value()
}

pub fn fl_rat(q: &Rat, p: usize) -> F {
    let n = fl_int(q.numerator(), p);
    let d = fl_int(&Int::from(q.denominator().clone()), p);
    n / d
}

fn zero(p: usize) -> F {
    F::ZERO.with_precision(p).value()
}

/// 決まらない理由
#[derive(Debug, Clone, PartialEq)]
pub enum Undecided {
    /// 分岐の切れ目にかかった
    Branch,
    /// 精度が足りない（0 で割りそう・半径が大きすぎる）
    Precision,
    /// 値を計算できない式（文字・まだ扱えない関数）
    Domain(String),
}

/// 複素数のボール
#[derive(Debug, Clone)]
pub struct Ball {
    pub re: F,
    pub im: F,
    pub rad: Mag,
    p: usize,
}

impl Ball {
    pub fn exact_real(x: F, p: usize) -> Ball {
        Ball { re: x, im: zero(p), rad: Mag::ZERO, p }
    }

    pub fn real(x: F, rad: Mag, p: usize) -> Ball {
        Ball { re: x, im: zero(p), rad, p }
    }

    /// 中心 `re + i·im`・半径 `rad` のボール（作業の精度 `p`）
    pub fn new(re: F, im: F, rad: Mag, p: usize) -> Ball {
        Ball { re, im, rad, p }
    }

    /// 有理数のボール
    pub fn rat(q: &Rat, p: usize) -> Ball {
        Ball::of_rat(q, p)
    }

    /// 作業の精度（丸めの誤差の見積もりに使うビット数）
    pub fn prec(&self) -> usize {
        self.p
    }

    /// 値の大きさの上限 |中心| + 半径
    pub fn abs_upper(&self) -> Mag {
        self.mag().add(self.rad)
    }

    fn of_rat(q: &Rat, p: usize) -> Ball {
        let x = fl_rat(q, p);
        let err = if *q.denominator() == dashu::integer::UBig::ONE && q.numerator().clone().abs().bit_len() <= p { Mag::ZERO } else { round_err(&x, p).scale(2.0) };
        Ball::real(x, err, p)
    }

    /// 中心の大きさの上限 |re| + |im|
    pub fn mag(&self) -> Mag {
        mag_of(&self.re).add(mag_of(&self.im))
    }

    /// 中心の大きさの下限（半径を引く前）: max(|re|, |im|) ≤ |中心|。mag_of は上向きなので 1 段下げる。
    /// f64 にしないのは、高い精度（1000 ビット超）で 2^{−1022} より小さい値が 0 になり、半径が消えるため
    pub(crate) fn mag_lower(&self) -> Mag {
        let (mr, mi) = (mag_of(&self.re), mag_of(&self.im));
        (if mr.lt(&mi) { mi } else { mr }).scale(0.5)
    }

    pub fn is_real(&self) -> bool {
        self.im.repr().significand().is_zero()
    }

    /// 0 を含むか
    pub fn contains_zero(&self) -> bool {
        // |中心| ≤ rad か（|中心| ≥ max(|re|, |im|) で下から比べる）
        let mr = mag_of(&self.re);
        let mi = mag_of(&self.im);
        let lower = if mr.lt(&mi) { mi } else { mr };
        // lower は上向きの値なので、1 段下げて下限として使う
        let lower = lower.scale(0.5);
        !self.rad.lt(&lower)
    }

    pub fn to_f64(&self) -> (f64, f64) {
        (self.re.to_f64().value(), self.im.to_f64().value())
    }

    /// 相対の誤差（log2）。値が 0 に近ければ半径そのもの
    pub fn rel_log2(&self) -> f64 {
        let m = self.mag();
        if m.is_zero() {
            return self.rad.log2();
        }
        self.rad.log2() - m.log2()
    }
}

pub fn add(a: &Ball, b: &Ball) -> Ball {
    let p = a.p.max(b.p);
    let re = &a.re + &b.re;
    let im = &a.im + &b.im;
    let rad = a.rad.add(b.rad).add(round_err(&re, p)).add(round_err(&im, p));
    Ball { re, im, rad, p }
}

pub fn neg(a: &Ball) -> Ball {
    Ball { re: -a.re.clone(), im: -a.im.clone(), rad: a.rad, p: a.p }
}

pub fn mul(a: &Ball, b: &Ball) -> Ball {
    let p = a.p.max(b.p);
    let re = &a.re * &b.re - &a.im * &b.im;
    let im = &a.re * &b.im + &a.im * &b.re;
    let rad = a.mag().mul(b.rad).add(b.mag().mul(a.rad)).add(a.rad.mul(b.rad)).add(a.mag().mul(b.mag()).mul(Mag::pow2(3 - p as i64)));
    Ball { re, im, rad, p }
}

pub fn inv(a: &Ball) -> Result<Ball, Undecided> {
    let p = a.p;
    if a.contains_zero() {
        return Err(Undecided::Precision);
    }
    let n2 = &a.re * &a.re + &a.im * &a.im;
    let re = &a.re / &n2;
    let im = -(&a.im / &n2);
    // |1/(m+δ) − 1/m| ≤ r / (|m|(|m| − r)) ≤ 2r / |m|²（r ≤ |m|/2）。|m| ≥ lower。半径は Mag のまま計算する
    let lower = a.mag_lower();
    let rad = if a.rad.is_zero() {
        Mag::ZERO
    } else if a.rad.lt(&lower.scale(0.5)) {
        a.rad.scale(2.0).div(lower.mul(lower))
    } else {
        return Err(Undecided::Precision);
    };
    let back = Ball { re: re.clone(), im: im.clone(), rad: Mag::ZERO, p };
    let rounding = back.mag().mul(Mag::pow2(4 - p as i64));
    Ok(Ball { re, im, rad: rad.add(rounding), p })
}

/// 整数乗（2 進の繰り返し 2 乗）
pub fn powi(a: &Ball, k: i64) -> Result<Ball, Undecided> {
    if k == 0 {
        return Ok(Ball::exact_real(fl_int(&Int::ONE, a.p), a.p));
    }
    let mut base = if k < 0 { inv(a)? } else { a.clone() };
    let mut n = k.unsigned_abs();
    let mut acc: Option<Ball> = None;
    while n > 0 {
        if n & 1 == 1 {
            acc = Some(match acc {
                None => base.clone(),
                Some(x) => mul(&x, &base),
            });
        }
        n >>= 1;
        if n > 0 {
            base = mul(&base, &base);
        }
    }
    Ok(acc.unwrap())
}

/// 実部の大きさがこれ以上の $e^z$ は dashu に渡さない（指数が WASM の 32 ビットの isize からあふれないように。EX10）
const EXP_HUGE_LOG2: i64 = 25;

/// $e^z$
pub fn exp(z: &Ball) -> Result<Ball, Undecided> {
    let p = z.p;
    if !mag_of(&z.re).lt(&Mag::pow2(EXP_HUGE_LOG2)) {
        // とても大きい: 値を持てない。とても小さい: 中心 0、半径は |e^{z+δ}| ≤ e^{Re z + r} の上限（2 の指数で上向き）
        if z.re.sign() == Sign::Positive {
            return Err(Undecided::Precision);
        }
        let x = z.re.to_f64().value() + z.rad.to_f64();
        if !(x < -1e6) {
            return Err(Undecided::Precision);
        }
        let k = (x * std::f64::consts::LOG2_E).max(-1e15).ceil() as i64 + 1;
        return Ok(Ball { re: zero(p), im: zero(p), rad: Mag::pow2(k), p });
    }
    // e^0 は精度の決まっていない 1 になるので、作業の精度にそろえる（決まっていない数どうしの割り算は dashu がパニックする）
    let ea = if z.re.repr().significand().is_zero() {
        fl_int(&Int::ONE, p)
    } else {
        let x = if z.re.precision() == 0 { z.re.clone().with_precision(p).value() } else { z.re.clone() };
        let v = DASHU.with(|c| x.context().exp(x.repr(), Some(&mut c.borrow_mut())));
        v.map_err(|_| Undecided::Precision)?.value().with_precision(p).value()
    };
    let (re, im) = if z.is_real() {
        (ea.clone(), zero(p))
    } else {
        let (s, c) = (z.im.sin(), z.im.cos());
        (&ea * c, &ea * s)
    };
    let r = z.rad.to_f64();
    if !(r < 1.0) && !z.rad.is_zero() {
        return Err(Undecided::Precision);
    }
    // |e^{z+δ} − e^z| ≤ |e^z| (e^{|δ|} − 1) ≤ |e^z| · |δ| · e^{|δ|}
    let ez = mag_of(&ea);
    let rad = ez.mul(z.rad).scale(std::f64::consts::E.powf(r.min(1.0)) * 1.01).add(ez.mul(Mag::pow2(4 - p as i64)));
    Ok(Ball { re, im, rad, p })
}

/// 主値の $\ln z$（負の実軸にかかったら決まらない）
pub fn ln(z: &Ball) -> Result<Ball, Undecided> {
    let p = z.p;
    if z.contains_zero() {
        return Err(Undecided::Precision);
    }
    let lower = z.mag_lower();
    if z.is_real() && z.re.sign() == Sign::Positive {
        let x = z.re.ln();
        // |ln(m+δ) − ln m| ≤ 2r/|m|（r ≤ |m|/2）
        let rad = if z.rad.is_zero() { Mag::ZERO } else if z.rad.lt(&lower.scale(0.5)) { z.rad.scale(2.0).div(lower) } else { return Err(Undecided::Precision) };
        let rad = rad.add(round_err(&x, p).scale(2.0)).add(Mag::pow2(2 - p as i64));
        return Ok(Ball::real(x, rad, p));
    }
    // 負の実軸の近く: 実部が負で、虚部が半径の中で 0 になりうるなら、切れ目にかかる（ちょうど負の実数なら主値 ln|x| + iπ）
    if z.re.sign() == Sign::Negative {
        let exact_real = z.is_real() && z.rad.is_zero();
        if !exact_real && !z.rad.lt(&mag_of(&z.im).scale(0.5)) {
            return Err(Undecided::Branch);
        }
    }
    let n2 = &z.re * &z.re + &z.im * &z.im;
    let half = fl_rat(&Rat::from_parts(Int::ONE, dashu::integer::UBig::from(2u8)), p);
    let re = n2.ln() * half;
    let im = z.im.atan2(&z.re);
    if !z.rad.lt(&lower.scale(0.5)) {
        return Err(Undecided::Precision);
    }
    let rad = z.rad.scale(2.0).div(lower).add(Mag::pow2(4 - p as i64));
    Ok(Ball { re, im, rad, p })
}

/// 実数の関数で、導関数の大きさが 1 以下のもの（sin・cos・atan）
fn real_lipschitz1(z: &Ball, f: impl Fn(&F) -> F) -> Result<Ball, Undecided> {
    if !z.is_real() {
        return Err(Undecided::Domain("複素数の引数".into()));
    }
    let x = f(&z.re);
    let rad = z.rad.add(round_err(&x, z.p).scale(2.0)).add(Mag::pow2(2 - z.p as i64));
    Ok(Ball::real(x, rad, z.p))
}

/// $\sin x$・$\cos x$ の値。同じ式の中の同じ角（導関数の $\cos^2x\sin x+\dots$ など）は、直前の何個かの値から選ぶ
/// （高い精度の三角関数は、掛け算の何百倍もかかる）
fn turned(sine: bool, x: &F) -> F {
    const KEPT: usize = 16;
    thread_local! {
        static LAST: RefCell<Vec<(bool, usize, F, F)>> = const { RefCell::new(Vec::new()) };
    }
    let p = x.precision();
    if let Some(v) = LAST.with(|l| l.borrow().iter().rev().find(|k| k.0 == sine && k.1 == p && k.2 == *x).map(|k| k.3.clone())) {
        return v;
    }
    let v = if sine { x.sin() } else { x.cos() };
    LAST.with(|l| {
        let mut l = l.borrow_mut();
        if l.len() >= KEPT {
            l.remove(0);
        }
        l.push((sine, p, x.clone(), v.clone()));
    });
    v
}

/// 中心だけを正しく丸めた値で置き換えたボール（半径は導関数の上限 `d` × 引数の半径）
fn real_with(z: &Ball, x: F, d: f64) -> Ball {
    let rad = z.rad.scale(d).add(round_err(&x, z.p).scale(2.0)).add(Mag::pow2(2 - z.p as i64));
    Ball::real(x, rad, z.p)
}

thread_local! {
    static CONSTS: RefCell<HashMap<(String, usize), F>> = RefCell::new(HashMap::new());
    /// dashu の定数（$\exp$ の引数を簡約する $\ln 2$ など）を覚えておく所（呼ぶたびに作り直さない。EX10）
    static DASHU: RefCell<dashu::float::ConstCache> = RefCell::new(dashu::float::ConstCache::new());
    /// 文字の値（[`with_values`] で入れる。後ろほど内側）
    static VALUES: RefCell<Vec<(String, Ball)>> = const { RefCell::new(Vec::new()) };
}

/// 文字 `vars` に値を入れて `f` を動かす（入れ子にしてよい。同じ名前は内側の値を使う）。`f` が終わったら外す
pub fn with_values<T>(vars: Vec<(String, Ball)>, f: impl FnOnce() -> T) -> T {
    struct Pop(usize);
    impl Drop for Pop {
        fn drop(&mut self) {
            VALUES.with(|v| {
                let mut v = v.borrow_mut();
                let len = v.len().saturating_sub(self.0);
                v.truncate(len);
            });
        }
    }
    let _pop = Pop(vars.len());
    VALUES.with(|v| v.borrow_mut().extend(vars));
    f()
}

fn value_of(name: &str) -> Option<Ball> {
    VALUES.with(|v| v.borrow().iter().rev().find(|(n, _)| n == name).map(|(_, b)| b.clone()))
}

/// 覚えておく定数の値
fn cached(key: &str, p: usize, f: impl FnOnce() -> F) -> F {
    if let Some(v) = CONSTS.with(|c| c.borrow().get(&(key.to_string(), p)).cloned()) {
        return v;
    }
    let v = f();
    CONSTS.with(|c| c.borrow_mut().insert((key.to_string(), p), v.clone()));
    v
}

fn constant(a: Atom, p: usize) -> Ball {
    match a {
        Atom::Pi => Ball::real(cached("pi", p, || F::pi(p)), Mag::pow2(3 - p as i64), p),
        Atom::E => Ball::real(cached("e", p, || F::e(p)), Mag::pow2(3 - p as i64), p),
        Atom::I => Ball { re: zero(p), im: fl_int(&Int::ONE, p), rad: Mag::ZERO, p },
        Atom::EulerGamma => Ball::real(cached("gamma", p, || super::consts::euler_gamma(p)), Mag::pow2(4 - p as i64), p),
        Atom::Catalan => Ball::real(cached("catalan", p, || super::consts::catalan(p)), Mag::pow2(4 - p as i64), p),
    }
}

/// 式の値を、作業の精度 `p` ビットで計算する
pub fn eval(t: &Term, p: usize) -> Result<Ball, Undecided> {
    crate::effort::pay(2 + p as u64 / 64).map_err(|_| Undecided::Precision)?;
    match t {
        Term::Num(q) => Ok(Ball::of_rat(q, p)),
        Term::Atom(a) => Ok(constant(*a, p)),
        Term::Sym(s) => value_of(s).ok_or_else(|| Undecided::Domain(format!("文字 {s}"))),
        Term::Add(v) => {
            let mut acc = eval(&v[0], p)?;
            for x in &v[1..] {
                acc = add(&acc, &eval(x, p)?);
            }
            Ok(acc)
        }
        Term::Mul(v) => {
            let mut acc = eval(&v[0], p)?;
            for x in &v[1..] {
                acc = mul(&acc, &eval(x, p)?);
            }
            Ok(acc)
        }
        Term::Pow(..) | Term::Fn(..) => {
            // 桁を増やした exp・ln は、桁の 2 乗ほどかかる
            crate::effort::charge((p as u64 * p as u64) >> 10);
            match t {
                Term::Pow(b, e) => pow(b, e, p),
                Term::Fn(f, args) => call(*f, args, p),
                _ => unreachable!(),
            }
        }
        Term::Tuple(_) | Term::List(_) | Term::Matrix(..) => Err(Undecided::Domain("組・リスト・行列".into())),
    }
}

fn pow(b: &Term, e: &Term, p: usize) -> Result<Ball, Undecided> {
    // e^x（ln e を計算しない）
    if matches!(b, Term::Atom(Atom::E)) {
        return exp(&eval(e, p)?);
    }
    if let Term::Num(q) = e {
        if *q.denominator() == dashu::integer::UBig::ONE {
            if let Ok(k) = i64::try_from(q.numerator()) {
                if k.unsigned_abs() <= 1 << 20 {
                    return powi(&eval(b, p)?, k);
                }
            }
        }
        // 正の有理数の底の有理数乗は n 乗根で（正しく丸める）
        if let Term::Num(bq) = b {
            if super::num::sign(bq) > 0 {
                if let (Ok(m), Ok(n)) = (i64::try_from(q.numerator()), usize::try_from(q.denominator())) {
                    if n <= 4096 && m.unsigned_abs() <= 1 << 20 {
                        let base = fl_rat(bq, p + 8);
                        let root = base.nth_root(n).with_precision(p).value();
                        let rb = Ball::real(root.clone(), round_err(&root, p).scale(4.0), p);
                        return powi(&rb, m);
                    }
                }
            }
        }
        // 正の実数の底の有理数乗は n 乗根の整数乗（ln・exp より速い。積分の中の √(1 − x²) など。EX10）
        if let (Ok(m), Ok(n)) = (i64::try_from(q.numerator()), usize::try_from(q.denominator())) {
            if n <= 64 && m.unsigned_abs() <= 1 << 20 {
                let z = eval(b, p)?;
                let lower = z.mag_lower();
                if z.is_real() && z.re.sign() == Sign::Positive && z.rad.lt(&lower.scale(0.5)) {
                    let c = if z.re.precision() == 0 { z.re.clone().with_precision(p).value() } else { z.re.clone() };
                    let root = if n == 2 { c.sqrt() } else { c.nth_root(n) }.with_precision(p).value();
                    // |(c+δ)^{1/n} − c^{1/n}| ≤ c^{1/n} · 2|δ/c| / n（|δ/c| ≤ 1/2）
                    let rad = mag_of(&root).mul(z.rad.div(lower)).scale(2.0 / n as f64).add(round_err(&root, p).scale(2.0)).add(mag_of(&root).mul(Mag::pow2(2 - p as i64)));
                    return powi(&Ball::real(root, rad, p), m);
                }
                return pow_general(b, e, p);
            }
        }
    }
    pow_general(b, e, p)
}

/// 一般のべき（指数がちょうどの整数なら整数乗、それ以外は主値の exp(e ln b)）
fn pow_general(b: &Term, e: &Term, p: usize) -> Result<Ball, Undecided> {
    let ev = eval(e, p)?;
    // 指数の値がちょうどの整数（文字に整数を入れた (-1)^k。EX10）なら整数乗（分岐の切れ目を通らない）
    if let Some(k) = small_int(&ev) {
        return powi(&eval(b, p)?, k);
    }
    // 一般: b^e = exp(e ln b)（主値）。数の底の対数は覚えておく（級数・極限は、同じ底の累乗を何千回も計算する）
    let lb = if let Term::Num(q) = b { ln_of_number(q, p)? } else { ln(&eval(b, p)?)? };
    exp(&mul(&ev, &lb))
}

/// 有理数の対数（覚えた値は、式と精度だけで決まる）
fn ln_of_number(q: &Rat, p: usize) -> Result<Ball, Undecided> {
    /// 覚えておく数
    const KEPT: usize = 16;
    thread_local! {
        static LOGS: RefCell<Vec<(Rat, usize, Ball)>> = const { RefCell::new(Vec::new()) };
    }
    if let Some(v) = LOGS.with(|l| l.borrow().iter().find(|k| k.1 == p && k.0 == *q).map(|k| k.2.clone())) {
        return Ok(v);
    }
    let v = ln(&eval(&Term::Num(q.clone()), p)?)?;
    LOGS.with(|l| {
        let mut l = l.borrow_mut();
        if l.len() >= KEPT {
            l.remove(0);
        }
        l.push((q.clone(), p, v.clone()));
    });
    Ok(v)
}

/// 値がちょうど $|k| \le 2^{20}$ の整数なら k（文字に整数を入れた値。EX10）
fn small_int(z: &Ball) -> Option<i64> {
    near_int(z).filter(|(_, r)| r.is_zero()).map(|(k, _)| k)
}

/// 中心が $|k| \le 2^{20}$ の整数で、半径が $2^{-20}$ 未満なら (k, 半径)（文字に整数を入れて 1 を足した値など。EX10）
/// $2^{20}$ 以上の正の実数 $z$ での $\ln\Gamma$・$\Gamma$・$\psi$（スターリングの漸近級数。文書 8 の LM2 の極限の数値の相手で、
/// $x = e^t$ と置き換えた $\Gamma(e^t)$ に使う）:
/// $\ln\Gamma(z) = (z - \frac12)\ln z - z + \frac12\ln 2\pi + \sum_{k=1}^{K}\frac{B_{2k}}{2k(2k-1)z^{2k-1}} + R$、
/// $\psi(z) = \ln z - \frac{1}{2z} - \sum_{k=1}^{K}\frac{B_{2k}}{2k\,z^{2k}} + R$。正の実数の $z$ では $\lvert R\rvert$ は最初に省いた項の絶対値以下
fn stirling(f: Func, z: &Ball, p: usize) -> Result<Ball, Undecided> {
    let big = z.is_real() && z.re.sign() == dashu::base::Sign::Positive && Mag::pow2(21).lt(&z.mag_lower()) && z.rad.lt(&z.mag_lower().mul(Mag::pow2(-10)));
    if !big || !matches!(f, Func::Gamma | Func::LogGamma | Func::Digamma) {
        return Err(Undecided::Domain(format!("{f:?} の引数が数でない")));
    }
    let digamma = f == Func::Digamma;
    let iz = inv(z)?;
    let iz2 = mul(&iz, &iz);
    let lnz = ln(z)?;
    let half = Ball::of_rat(&Rat::from_parts(Int::ONE, dashu::integer::UBig::from(2u8)), p);
    let mut acc = if digamma {
        add(&lnz, &neg(&mul(&half, &iz)))
    } else {
        let two_pi = mul(&Ball::of_rat(&Rat::from(Int::from(2)), p), &constant(Atom::Pi, p));
        let a = mul(&add(z, &neg(&half)), &lnz);
        add(&add(&a, &neg(z)), &mul(&half, &ln(&two_pi)?))
    };
    // 項 k の 1/z のべき: ln Γ は 2k − 1、ψ は 2k
    let mut pw = if digamma { iz2.clone() } else { iz.clone() };
    let iz_up = iz.abs_upper();
    for k in 1..=60usize {
        let b = super::num::bernoulli(2 * k);
        let c = if digamma { -b / Rat::from(Int::from(2 * k)) } else { b / Rat::from(Int::from(2 * k * (2 * k - 1))) };
        acc = add(&acc, &mul(&Ball::of_rat(&c, p), &pw));
        pw = mul(&pw, &iz2);
        // 次の項（省く項）の大きさの上限
        let k1 = k + 1;
        let bn = super::num::bernoulli(2 * k1).to_f64().value().abs();
        let cn = if digamma { bn / (2 * k1) as f64 } else { bn / ((2 * k1) * (2 * k1 - 1)) as f64 };
        let deg = if digamma { 2 * k1 } else { 2 * k1 - 1 };
        let mut tail = Mag::from_f64(cn);
        for _ in 0..deg {
            tail = tail.mul(iz_up);
        }
        let scale = if acc.mag().lt(&Mag::from_f64(1.0)) { Mag::from_f64(1.0) } else { acc.mag() };
        if tail.lt(&scale.mul(Mag::pow2(-(p as i64) - 8))) {
            let v = Ball::real(acc.re.clone(), acc.rad.add(tail), p);
            return if f == Func::Gamma { exp(&v) } else { Ok(v) };
        }
    }
    Err(Undecided::Precision)
}

fn near_int(z: &Ball) -> Option<(i64, Mag)> {
    if !(z.is_real() && z.rad.lt(&Mag::pow2(-20)) && mag_of(&z.re).lt(&Mag::pow2(21))) {
        return None;
    }
    let dashu::base::Approximation::Exact(k) = z.re.to_int() else { return None };
    i64::try_from(&k).ok().filter(|k| k.unsigned_abs() <= 1 << 20).map(|k| (k, z.rad))
}

fn call(f: Func, args: &[Term], p: usize) -> Result<Ball, Undecided> {
    let one = || -> Result<Ball, Undecided> {
        match args {
            [a] => eval(a, p),
            _ => Err(Undecided::Domain(format!("{f:?} の引数の数"))),
        }
    };
    match f {
        Func::Exp => exp(&one()?),
        Func::Ln => ln(&one()?),
        Func::Log10 => {
            let l = ln(&one()?)?;
            let l10 = ln(&Ball::exact_real(fl_int(&Int::from(10), p), p))?;
            Ok(mul(&l, &inv(&l10)?))
        }
        Func::Sqrt => pow(&args[0], &Term::rat(1, 2), p),
        // ヘヴィサイド関数・デルタ関数: 実数の引数が 0 を含まなければ 0 か 1（段差の上は決めない）
        Func::Heaviside | Func::Dirac => {
            let z = one()?;
            if !z.is_real() || z.contains_zero() {
                return Err(Undecided::Domain(format!("{f:?} の段差の上")));
            }
            let pos = z.re.to_f64().value() > 0.0;
            let v = if f == Func::Heaviside && pos { Rat::ONE } else { Rat::ZERO };
            Ok(Ball::of_rat(&v, p))
        }
        // n 乗根（#165）: n が 1 以上の奇数で中身が実数なら実数の根、それ以外は主値
        Func::Surd | Func::Cbrt => {
            let (x, n) = match args {
                [x] => (x.clone(), Term::int(3)),
                [x, n] => (x.clone(), n.clone()),
                _ => return Err(Undecided::Domain(format!("{f:?} の引数の数"))),
            };
            let Some(k) = super::term::odd_index(&n) else {
                return pow(&x, &super::term::div(Term::one(), n), p);
            };
            let e = Term::rat(1, k as u64);
            let z = eval(&x, p)?;
            if !z.is_real() {
                return pow(&x, &e, p);
            }
            if z.contains_zero() {
                return Err(Undecided::Precision);
            }
            if z.to_f64().0 < 0.0 { Ok(neg(&pow(&super::term::neg(x), &e, p)?)) } else { pow(&x, &e, p) }
        }
        Func::Sin | Func::Cos => {
            let z = one()?;
            // 引数の幅が 8 より広い（sin(e^x) の x → ∞ で作る e^{10^7} ほどの巨大な点。丸めの幅も巨大）: 値は [−1, 1] のどこかとしか言えない。
            // 中心の巨大な引数を簡約しない（π を引数の桁数まで求めることになり、仕事の量の上限で止まらなかった。#275）
            if z.is_real() && !z.rad.lt(&Mag::pow2(3)) {
                return Ok(Ball::real(zero(p), Mag::pow2(0), p));
            }
            if z.is_real() {
                return real_lipschitz1(&z, |x| turned(f == Func::Sin, x));
            }
            // sin z = (e^{iz} − e^{−iz}) / 2i、cos z = (e^{iz} + e^{−iz}) / 2
            let iz = mul(&z, &constant(Atom::I, p));
            let a = exp(&iz)?;
            let b = exp(&neg(&iz))?;
            let half = Ball::of_rat(&Rat::from_parts(Int::ONE, dashu::integer::UBig::from(2u8)), p);
            if f == Func::Cos {
                Ok(mul(&add(&a, &b), &half))
            } else {
                let minus_half_i = Ball { re: zero(p), im: -fl_rat(&Rat::from_parts(Int::ONE, dashu::integer::UBig::from(2u8)), p), rad: Mag::ZERO, p };
                Ok(mul(&add(&a, &neg(&b)), &minus_half_i))
            }
        }
        Func::Tan => {
            let s = call(Func::Sin, args, p)?;
            let c = call(Func::Cos, args, p)?;
            Ok(mul(&s, &inv(&c)?))
        }
        // sec・csc・cot（不定積分の中身に出る。文書 8 の IG0）
        Func::Sec => inv(&call(Func::Cos, args, p)?),
        Func::Csc => inv(&call(Func::Sin, args, p)?),
        Func::Cot => {
            let s = call(Func::Sin, args, p)?;
            let c = call(Func::Cos, args, p)?;
            Ok(mul(&c, &inv(&s)?))
        }
        Func::Atan => {
            let z = one()?;
            // |arctan′ t| = 1/(1 + t²) ≤ 1/d²（d = |x| − r ≥ |x|/2）。大きな引数（e^x の arctan の極限の数値。文書 8 の LM2）では半径を d² で割る
            let d = z.mag_lower().scale(0.5);
            if z.is_real() && z.rad.lt(&d) && Mag::from_f64(1.0).lt(&d) {
                let x = z.re.atan();
                let rad = z.rad.div(d.mul(d)).scale(1.02).add(round_err(&x, z.p).scale(2.0)).add(Mag::pow2(2 - z.p as i64));
                return Ok(Ball::real(x, rad, z.p));
            }
            real_lipschitz1(&z, |x| x.atan())
        }
        Func::Asin | Func::Acos => {
            let z = one()?;
            if !z.is_real() {
                return Err(Undecided::Domain("複素数の引数".into()));
            }
            let x = z.re.to_f64().value().abs();
            let r = z.rad.to_f64();
            if !(x + r < 1.0) {
                return Err(Undecided::Domain("|x| ≥ 1 の逆正弦".into()));
            }
            let d = 1.0 / (1.0 - (x + r) * (x + r)).sqrt() * 1.01;
            let v = if f == Func::Asin { z.re.asin() } else { z.re.acos() };
            Ok(real_with(&z, v, d))
        }
        Func::Sinh | Func::Cosh | Func::Tanh => {
            let z = one()?;
            let a = exp(&z)?;
            let b = exp(&neg(&z))?;
            let half = Ball::of_rat(&Rat::from_parts(Int::ONE, dashu::integer::UBig::from(2u8)), p);
            match f {
                Func::Sinh => Ok(mul(&add(&a, &neg(&b)), &half)),
                Func::Cosh => Ok(mul(&add(&a, &b), &half)),
                _ => Ok(mul(&add(&a, &neg(&b)), &inv(&add(&a, &b))?)),
            }
        }
        Func::Abs => {
            let z = one()?;
            let n = (&z.re * &z.re + &z.im * &z.im).sqrt();
            let rad = z.rad.add(round_err(&n, p).scale(2.0));
            Ok(Ball::real(n, rad, p))
        }
        Func::Gamma | Func::LogGamma | Func::Digamma | Func::Zeta => {
            // 引数は数。文字に整数を入れた値（和の k! = Γ(k+1) など。EX10）なら、その整数 k で計算し（覚えておかない）、
            // 引数の半径 r の分を導関数の上界で足す: |Γ'| ≤ |Γ(k)|(ln k + 2)·2、|(ln Γ)'| ≤ ln k + 2、|ψ'| ≤ 3、|ζ'| ≤ 1（k ≥ 1・r < 2^{−20}）
            let (q, keep, r) = match args {
                [Term::Num(q)] => (q.clone(), true, Mag::ZERO),
                [a] => {
                    let z = eval(a, p)?;
                    match near_int(&z) {
                        Some((k, r)) if k >= 1 || r.is_zero() => (Rat::from(Int::from(k)), false, r),
                        _ => return stirling(f, &z, p),
                    }
                }
                _ => return Err(Undecided::Domain(format!("{f:?} の引数の数"))),
            };
            let q = &q;
            let key = format!("{f:?}({q})");
            let memo = |g: &dyn Fn() -> F| if keep { cached(&key, p, g) } else { g() };
            let v = match f {
                Func::Gamma => memo(&|| super::consts::gamma(q, p)),
                Func::LogGamma => memo(&|| super::consts::ln_gamma(q, p)),
                Func::Digamma => memo(&|| super::consts::digamma(q, p)),
                _ => {
                    let n = super::num::as_int(q).and_then(|n| i64::try_from(&n).ok()).filter(|n| *n >= 2).ok_or_else(|| Undecided::Domain("ζ の引数".into()))?;
                    // ζ(n) − 1 ≈ 2^{−n} が、この精度では見えない。1 と答えると、厳密値の推定が「1」になる
                    if n > p as i64 {
                        return Err(Undecided::Precision);
                    }
                    memo(&|| super::consts::zeta(n as u64, p))
                }
            };
            if !v.repr().is_finite() {
                return Err(Undecided::Domain(format!("{f:?} の極")));
            }
            let mut rad = mag_of(&v).mul(Mag::pow2(6 - p as i64)).add(Mag::pow2(6 - p as i64));
            if !r.is_zero() {
                let lnk = Mag::from_f64(super::num::as_int(q).map_or(0.0, |k| (k.to_f64().value()).ln().max(0.0)) + 2.0);
                let d = match f {
                    Func::Gamma => mag_of(&v).mul(lnk).scale(2.0),
                    Func::LogGamma => lnk,
                    Func::Digamma => Mag::from_f64(3.0),
                    _ => Mag::from_f64(1.0),
                };
                rad = rad.add(d.mul(r).scale(2.0));
            }
            Ok(Ball::real(v.clone(), rad, p))
        }
        Func::NCr => {
            // 二項係数: 引数がちょうどの整数（文字に整数を入れた値。和の項 nCr(2k, k) など。EX11）なら、ちょうどの整数で計算する
            let [a, b] = args else { return Err(Undecided::Domain("nCr の引数の数".into())) };
            let (Some((n, rn)), Some((k, rk))) = (near_int(&eval(a, p)?), near_int(&eval(b, p)?)) else {
                return Err(Undecided::Domain("nCr の引数が整数でない".into()));
            };
            if n < 0 || k < 0 || k > n || n > 100_000 {
                return Err(Undecided::Domain("nCr の引数が 0 ≤ k ≤ n の整数でない".into()));
            }
            let c = super::num::binomial(&Int::from(n), &Int::from(k), &super::Budget::unlimited()).map_err(|_| Undecided::Precision)?;
            let b = Ball::of_rat(&Rat::from(c), p);
            // 引数の半径 r の分（Γ と同じく導関数の上界で）: |∂C/∂n|, |∂C/∂k| ≤ C·(ln n + 2)·2
            let r = rn.add(rk);
            if r.is_zero() {
                return Ok(b);
            }
            let d = b.mag().mul(Mag::from_f64(((n.max(1)) as f64).ln() + 2.0)).scale(2.0);
            Ok(Ball::real(b.re.clone(), b.rad.add(d.mul(r).scale(2.0)), p))
        }
        // 引数がどれも半径 r 以内で動くとき、max・min も r より多くは動かない
        Func::Max | Func::Min if !args.is_empty() => {
            let all = args.iter().map(|a| eval(a, p)).collect::<Result<Vec<_>, _>>()?;
            if all.iter().any(|z| !z.is_real()) {
                return Err(Undecided::Domain("複素数の大小".into()));
            }
            let mut best = all[0].re.clone();
            let mut rad = all[0].rad;
            for z in &all[1..] {
                if (z.re > best) == (f == Func::Max) {
                    best = z.re.clone();
                }
                if rad.lt(&z.rad) {
                    rad = z.rad;
                }
            }
            Ok(Ball::real(best, rad, p))
        }
        _ => Err(Undecided::Domain(format!("関数 {f:?} の高い精度の値はまだ計算できません"))),
    }
}

/// 相対の精度が `bits` ビットに届くまで、作業の精度を 2 倍にして計算する（最大 4096 ビット）
pub fn value(t: &Term, bits: usize) -> Result<Ball, Undecided> {
    let mut p = bits + 32;
    loop {
        let b = eval(t, p)?;
        if b.rel_log2() <= -(bits as f64) || b.rad.is_zero() {
            return Ok(b);
        }
        if p >= 4096 {
            return Ok(b);
        }
        p *= 2;
    }
}

/// 0 のはずの式（解を方程式に入れた残りなど）の値。0 を含まないと分かるか、640 ビットまで。[`value`] は相対の精度を求めるので、
/// ちょうど 0 の式では必ず 4096 ビットまで計算し、無理数の指数があると 1 点に 0.1 秒かかる
pub fn residue(t: &Term) -> Result<Ball, Undecided> {
    let mut p = 160;
    loop {
        let b = eval(t, p)?;
        if !b.contains_zero() || p >= 640 {
            return Ok(b);
        }
        p *= 2;
    }
}

/// 0 かどうか。構造で 0 なら真。256 ビットと 1024 ビットの両方で 0 を含めば真（数値で 0 とみなす。D12）。
/// どちらかで 0 を含まなければ偽。値が計算できなければ None
pub fn is_zero(t: &Term, rules: &mut Vec<&'static str>) -> Option<bool> {
    if t.is_zero() {
        return Some(true);
    }
    for p in [256, 1024] {
        let b = eval(t, p + 32).ok()?;
        if !b.contains_zero() {
            return Some(false);
        }
    }
    rules.push("数値で 0 とみなした");
    Some(true)
}

/// 10 進の文字列（有効 `digits` 桁）
pub fn to_decimal(x: &F, digits: usize) -> String {
    // (10¹⁰)! のような値は、10 進に直すのに 10¹¹ 桁の 2 のべきが要る。対数で 10 のべきを求めて d.dd…e… と書く
    const HUGE: usize = 1 << 24;
    let (s, e) = (x.repr().significand(), x.repr().exponent());
    if x.repr().is_finite() && *s != Int::ZERO && e.unsigned_abs() > HUGE {
        let p = 4 * digits + 128;
        let int = |v: &Int| fl_int(v, p);
        let ten = int(&Int::from(10)).ln();
        let size = if s.sign() == Sign::Negative { -s.clone() } else { s.clone() };
        let log = (int(&size).ln() + int(&Int::from(e)) * int(&Int::from(2)).ln()) / &ten;
        let whole = log.floor();
        let lead = ((log - &whole) * ten).exp().with_base_and_precision::<10>(digits).value();
        return format!("{}{lead}e{}", if s.sign() == Sign::Negative { "-" } else { "" }, whole.to_int().value());
    }
    let d = x.clone().with_base_and_precision::<10>(digits).value();
    format!("{d}")
}
