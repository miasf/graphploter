//! 媒介変数を消して、軌跡の方程式を出す（`docs/plan-locus-complex-integral.md` の L4）。
//!
//! 1. 点の成分 X_k(t) を、1 つの文字 u の有理関数 P_k(u) / Q_k(u)（係数は有理数。既約）にする:
//!    - t の多項式・有理式はそのまま（u = t）
//!    - 三角関数 cos(a t)・sin(a t)・tan(a t) など（a は有理数。足す定数は π/2 の整数倍まで）は、周波数の最大公約数 g で θ = g t とし、
//!      s = tan(θ/2) で cos kθ + i sin kθ = (1 + i s)^{2k} / (1 + s²)^k（u = s）。cos 2t などの倍角もこの式に入っている
//!    - 指数関数 e^{a t}・cosh・sinh・tanh は u = e^{g t}
//!    - t そのものと三角関数・指数関数が混ざる式・√ など、有理関数に直せない式は諦める（`Err` に理由）
//! 2. Q_k(u) x_k − P_k(u) と、分母が 0 でない条件 w·lcm(Q_k) − 1（ラビノビッチの変数 w）から、辞書式順序 w > u > x > y > z の
//!    グレブナー基底を求め、w・u を含まない元を取り出す（消去定理）。w の式で分母が 0 の所を除いてあるので、イデアルは曲線の
//!    グラフの素イデアルで、消去イデアルも素（平面の曲線なら、既約な多項式 1 つ）
//! 3. 確かめ（余分な因子・退化の成分を見逃さない）:
//!    (a) 出した多項式に P_k / Q_k を代入して、u の有理関数として 0 になる（厳密）
//!    (b) 平面の曲線は、多項式の次数が (deg_x f, deg_y f) = (deg Y / k, deg X / k)（k は u から点への写像の次数 [Q(u) : Q(X, Y)]）と同じ。
//!        余分な因子・重なりがあると次数が大きくなる。合わなければ、その次数の箱の中の未定係数の 1 次方程式（曲線に乗る多項式は
//!        定数倍を除いて 1 つ）で作り直す（余分な因子を捨てるのと同じ）
//!    (c) 元の式（三角関数のまま）で計算した曲線の点を代入して、相対的に 10⁻⁹ 以内。三角関数の置き換えの誤りも、ここで見つかる
//!
//! 方程式は「媒介変数がすべての複素数を動いたとき」の図形（ザリスキ閉包）。範囲の制限で届かない所は L5 で調べる（[`excluded`]）。

pub mod envelope;
pub mod excluded;

use crate::eval::{Params, Program};
use crate::exact::num::{self, Int, Nat, Rat};
use crate::exact::poly::{self, Poly as UPoly};
use crate::exact::Budget;
use crate::functions::Func;
use crate::groebner::Terms;
use crate::parser::{BinOp, Constant, Expr};
use dashu::base::{Abs, BitTest, Signed};
use num_complex::Complex64 as C;
use std::cell::RefCell;

/// 軌跡の方程式
#[derive(Clone, Debug)]
pub struct Equation {
    /// 方程式の多項式（座標 x, y, z の指数と整数の係数。原始的で、先頭の係数は正）。平面の曲線は 1 つ、空間の曲線は連立
    pub polys: Vec<Vec<([u16; 3], Int)>>,
    /// LaTeX（「… = 0」。連立は「,\quad」で区切る）
    pub latex: String,
    /// 読みやすい形（円の平方完成・y = … など）の LaTeX。無ければ None
    pub alt: Option<String>,
    /// 計算エンジンの文字列（多項式。連立は改行で区切る。テストと、行に足す用）
    pub text: String,
    /// 媒介変数の置き換え（除く所 [`excluded`] で使う。平面の曲線で、1 点でないときだけ）
    param: Option<Param>,
}

/// 媒介変数の置き換え（L4 の 1. の結果。除く所（L5）が、媒介変数の範囲を u の範囲に直して使う）
#[derive(Clone, Debug)]
struct Param {
    /// 成分の u の有理関数
    xs: Vec<RatFn>,
    mode: Mode,
    /// 基本の周波数 g（三角関数は θ = g t で u = tan(θ/2)、指数関数は u = e^{g t}）
    base: f64,
    /// u から曲線の点への写像の次数 k
    degree: i64,
}

/// 消去の手間の上限（作った項の数と係数の 64 ビットの語の数の和）。ネイティブで約 0.5 秒（交点の [`crate::groebner::SOLVE_WORK`] の 5 倍）
pub const ELIMINATE_WORK: u64 = 10_000_000;

/// 成分の有理関数の次数の上限（cos 40t などは基底が大きくなりすぎるので、はじめから諦める）
const MAX_DEGREE: i64 = 48;

/// 変数の番号（グレブナー基底の単項式 [w, u, x, y, z]）
const W: usize = 0;
const U: usize = 1;
const COORD: usize = 2;

type T5 = Terms<5>;

fn ri(n: i64) -> Rat {
    Rat::from(Int::from(n))
}

// ---- 1. 有理関数にする ----

/// u の有理関数（既約で、分母はモニック）
#[derive(Clone, Debug)]
struct RatFn {
    num: UPoly,
    den: UPoly,
}

impl RatFn {
    fn constant(c: Rat) -> RatFn {
        RatFn { num: UPoly::constant(c), den: UPoly::constant(Rat::ONE) }
    }
    fn of(num: UPoly, den: UPoly) -> Option<RatFn> {
        if den.is_zero() {
            return None;
        }
        let g = poly::gcd(&num, &den);
        let (num, den) = if g.deg() > 0 { (num.divrem(&g).0, den.divrem(&g).0) } else { (num, den) };
        let inv = Rat::ONE / den.lc();
        let r = RatFn { num: num.scale(&inv), den: den.scale(&inv) };
        (r.degree() <= MAX_DEGREE).then_some(r)
    }
    fn u() -> RatFn {
        RatFn { num: UPoly::x(), den: UPoly::constant(Rat::ONE) }
    }
    /// 有理関数の次数 max(deg P, deg Q)（リューロートの定理の [Q(u) : Q(X)]）
    fn degree(&self) -> i64 {
        self.num.deg().max(self.den.deg())
    }
    fn add(&self, o: &RatFn) -> Option<RatFn> {
        RatFn::of(self.num.mul(&o.den).add(&o.num.mul(&self.den)), self.den.mul(&o.den))
    }
    fn neg(&self) -> RatFn {
        RatFn { num: self.num.scale(&-Rat::ONE), den: self.den.clone() }
    }
    fn sub(&self, o: &RatFn) -> Option<RatFn> {
        self.add(&o.neg())
    }
    fn mul(&self, o: &RatFn) -> Option<RatFn> {
        RatFn::of(self.num.mul(&o.num), self.den.mul(&o.den))
    }
    fn div(&self, o: &RatFn) -> Option<RatFn> {
        if o.num.is_zero() {
            return None;
        }
        RatFn::of(self.num.mul(&o.den), self.den.mul(&o.num))
    }
    fn powi(&self, n: i64) -> Option<RatFn> {
        if n.unsigned_abs() > MAX_DEGREE as u64 {
            return None;
        }
        let base = if n < 0 { RatFn::constant(Rat::ONE).div(self)? } else { self.clone() };
        let mut r = RatFn::constant(Rat::ONE);
        for _ in 0..n.unsigned_abs() {
            r = r.mul(&base)?;
        }
        Some(r)
    }
    fn is_constant(&self) -> bool {
        self.degree() <= 0
    }
}

/// 媒介変数の入り方
#[derive(Clone, Copy, PartialEq, Debug)]
enum Mode {
    /// t の有理式（u = t）
    Plain,
    /// 三角関数（u = tan(g t / 2)）
    Trig,
    /// 指数関数・双曲線関数（u = e^{g t}）
    Exp,
}

/// a t + b + c π（a・b・c は有理数）
#[derive(Clone, Debug)]
struct Affine {
    a: Rat,
    b: Rat,
    c: Rat,
}

/// 小さい分母の分数（分母 10⁴ まで、ずれは相対的に 10⁻¹²）。cos(π/3) = 0.5000000000000001 を 1/2 と読む
fn small_rational(v: f64) -> Option<Rat> {
    if !v.is_finite() {
        return None;
    }
    let (mut h0, mut h1, mut k0, mut k1) = (0i64, 1i64, 1i64, 0i64);
    let mut x = v;
    for _ in 0..30 {
        let a = x.floor();
        if a.abs() > 1e12 {
            return None;
        }
        let ai = a as i64;
        let (h2, k2) = (ai.checked_mul(h1)?.checked_add(h0)?, ai.checked_mul(k1)?.checked_add(k0)?);
        if k2 > 10_000 {
            return None;
        }
        (h0, h1, k0, k1) = (h1, h2, k1, k2);
        if (h1 as f64 / k1 as f64 - v).abs() <= 1e-12 * (1.0 + v.abs()) {
            return Some(Rat::from_parts_signed(Int::from(h1), Int::from(k1)));
        }
        let frac = x - a;
        if frac == 0.0 {
            break;
        }
        x = 1.0 / frac;
    }
    None
}

/// 打った数・スライダーの値の分数（有限桁の小数はそのまま。だめなら小さい分母の分数。それもだめなら、
/// 元の値に戻る一番短い小数の表記（2.9087654321098765 など）を、そのまま分数にする）。
/// 15 桁以上の小数は足し算の誤差（▶ の後の 1.0750500000000003・2.8784999999940437 など）とみて、11 桁に丸めると 9 桁以下の小数になるなら
/// その小数（1.07505）、分母 10⁴ までの分数に近ければその分数（0.3333333333333333 → 1/3）を先に使う
fn rational_of(v: f64) -> Option<Rat> {
    let text = format!("{v}");
    let significant = text.bytes().filter(u8::is_ascii_digit).skip_while(|&b| b == b'0').count();
    if significant >= 15 {
        if let Some(q) = rounded_decimal(v).or_else(|| small_rational(v)) {
            return Some(q);
        }
    }
    crate::groebner::Rat::from_f64(v).map(|r| r.0).or_else(|| small_rational(v)).or_else(|| shortest_decimal(v))
}

/// v を有効数字 11 桁に丸めて、末尾の 0 を除くと 9 桁以下になるなら、その小数の分数（ずれは相対的に 5 × 10⁻¹¹ まで。
/// ▶ で往復した後の誤差は 10⁻¹² 程度。でたらめな 17 桁の値が当たるのは 100 個に 1 個で、そのときも曲線との差は見えない）
fn rounded_decimal(v: f64) -> Option<Rat> {
    if !v.is_finite() || v == 0.0 {
        return None;
    }
    let text = format!("{v:.10e}");
    let (mant, exp) = text.split_once('e')?;
    let exp: i64 = exp.parse().ok()?;
    let neg = mant.starts_with('-');
    let digits: String = mant.chars().filter(char::is_ascii_digit).collect();
    let digits = digits.trim_end_matches('0');
    if digits.is_empty() || digits.len() > 9 {
        return None;
    }
    // 値 = digits × 10^(exp + 1 − 桁数)
    let shift = exp + 1 - digits.len() as i64;
    let m: Int = digits.parse().ok()?;
    let m = if neg { -m } else { m };
    let ten = |k: i64| Nat::from(10u8).pow(k.unsigned_abs() as usize);
    Some(if shift >= 0 { Rat::from(m * Int::from(ten(shift))) } else { Rat::from_parts(m, ten(shift)) })
}

/// f64 の一番短い小数の表記（Rust の `{}` は指数を使わず、元の値に戻る一番短い桁）を分数にする。桁が 40 を超えれば None
fn shortest_decimal(v: f64) -> Option<Rat> {
    if !v.is_finite() {
        return None;
    }
    let text = format!("{v}");
    let (neg, body) = match text.strip_prefix('-') {
        Some(b) => (true, b),
        None => (false, text.as_str()),
    };
    let (whole, frac) = body.split_once('.').unwrap_or((body, ""));
    let digits = format!("{whole}{frac}");
    if digits.len() > 40 || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let n: Int = digits.parse().ok()?;
    let q = Rat::from_parts(if neg { -n } else { n }, Nat::from(10u8).pow(frac.len()));
    Some(q)
}

const IRRATIONAL: &str = "係数に √2・π など有理数でない数があるので、方程式は求められません";

struct Convert<'a> {
    var: &'a str,
    params: &'a Params,
    mode: Option<Mode>,
    /// 三角関数・指数関数の周波数（t の係数）
    freqs: Vec<Rat>,
    /// 基本の周波数 g（2 回目の走査で使う）
    base: Rat,
}

impl Convert<'_> {
    fn set_mode(&mut self, m: Mode) -> Result<(), String> {
        match self.mode {
            Some(old) if old != m => Err(format!("{} そのものと三角関数・指数関数が混ざった式は、方程式にできません", self.var)),
            _ => {
                self.mode = Some(m);
                Ok(())
            }
        }
    }

    /// 媒介変数を含まない式の値（有理数でなければ None）
    fn constant(&self, e: &Expr) -> Option<Rat> {
        match e {
            Expr::Num(v) => rational_of(*v),
            Expr::Var(n) => {
                let c = self.params.get(n)?;
                (c.im == 0.0).then_some(())?;
                rational_of(c.re)
            }
            Expr::Neg(a) => Some(-self.constant(a)?),
            Expr::Bin(BinOp::Add, a, b) => Some(self.constant(a)? + self.constant(b)?),
            Expr::Bin(BinOp::Sub, a, b) => Some(self.constant(a)? - self.constant(b)?),
            Expr::Bin(BinOp::Mul, a, b) => Some(self.constant(a)? * self.constant(b)?),
            Expr::Bin(BinOp::Div, a, b) => {
                let d = self.constant(b)?;
                (!d.is_zero()).then_some(())?;
                Some(self.constant(a)? / d)
            }
            _ => {
                // 関数・定数を使う式（cos(π/3)・√4 など）は数値で計算して、小さい分母の分数になるときだけ
                let p = Program::compile_with(e, &[], self.params).ok()?;
                let mut o = [C::new(0.0, 0.0)];
                p.eval_batch(&[], &mut o);
                (o[0].im.abs() <= 1e-12 * (1.0 + o[0].re.abs())).then_some(())?;
                small_rational(o[0].re)
            }
        }
    }

    /// 整数の指数
    fn integer(&self, e: &Expr) -> Option<i64> {
        let r = self.constant(e)?;
        let n = num::as_int(&r)?;
        i64::try_from(&n).ok()
    }

    /// a t + b + c π の形
    fn affine(&self, e: &Expr) -> Option<Affine> {
        let zero = || Affine { a: Rat::ZERO, b: Rat::ZERO, c: Rat::ZERO };
        Some(match e {
            Expr::Var(n) if n == self.var => Affine { a: Rat::ONE, ..zero() },
            Expr::Const(Constant::Pi) => Affine { c: Rat::ONE, ..zero() },
            Expr::Neg(x) => {
                let x = self.affine(x)?;
                Affine { a: -x.a, b: -x.b, c: -x.c }
            }
            Expr::Bin(op @ (BinOp::Add | BinOp::Sub), x, y) => {
                let (x, y) = (self.affine(x)?, self.affine(y)?);
                let s = if *op == BinOp::Add { Rat::ONE } else { -Rat::ONE };
                Affine { a: x.a + y.a * &s, b: x.b + y.b * &s, c: x.c + y.c * &s }
            }
            Expr::Bin(BinOp::Mul, x, y) => {
                let (x, y) = (self.affine(x)?, self.affine(y)?);
                // 片方は数だけ
                let (k, v) = if x.a.is_zero() && x.c.is_zero() { (x.b, y) } else if y.a.is_zero() && y.c.is_zero() { (y.b, x) } else { return None };
                Affine { a: v.a * &k, b: v.b * &k, c: v.c * &k }
            }
            Expr::Bin(BinOp::Div, x, y) => {
                let (x, y) = (self.affine(x)?, self.affine(y)?);
                if !(y.a.is_zero() && y.c.is_zero()) || y.b.is_zero() {
                    return None;
                }
                Affine { a: x.a / &y.b, b: x.b / &y.b, c: x.c / &y.b }
            }
            _ if !e.uses_var(self.var) => Affine { b: self.constant(e)?, ..zero() },
            _ => return None,
        })
    }

    /// 1 回目の走査: 媒介変数の入り方と周波数を集める
    fn scan(&mut self, e: &Expr) -> Result<(), String> {
        if !e.uses_var(self.var) {
            return Ok(());
        }
        let var = self.var.to_string();
        match e {
            Expr::Var(_) => self.set_mode(Mode::Plain),
            Expr::Neg(a) => self.scan(a),
            Expr::Bin(BinOp::Pow, base, ex) => {
                if ex.uses_var(&var) {
                    if !matches!(**base, Expr::Const(Constant::E)) {
                        return Err(format!("{var} を指数に使う式（e^{var} 以外）は、方程式にできません"));
                    }
                    self.exp_freq(ex)
                } else {
                    self.integer(ex).ok_or_else(|| format!("{var} の式の累乗は、整数の指数だけ方程式にできます"))?;
                    self.scan(base)
                }
            }
            Expr::Bin(_, a, b) => {
                self.scan(a)?;
                self.scan(b)
            }
            Expr::Call(f, args) if args.len() == 1 => match f {
                Func::Sin | Func::Cos | Func::Tan | Func::Sec | Func::Csc | Func::Cot => {
                    let af = self.affine(&args[0]).ok_or_else(|| format!("三角関数の中は {var} の 1 次式（係数は有理数）にしてください"))?;
                    // 足す定数は π/2 の整数倍だけ（cos(t + 1) の cos 1 は有理数でない）
                    let quarter = af.c.clone() * ri(2);
                    if !af.b.is_zero() || num::as_int(&quarter).is_none() {
                        return Err(IRRATIONAL.into());
                    }
                    self.set_mode(Mode::Trig)?;
                    self.freqs.push(af.a);
                    Ok(())
                }
                Func::Exp | Func::Sinh | Func::Cosh | Func::Tanh => self.exp_freq(&args[0]),
                _ => Err(format!("{var} を √・絶対値などの関数の中に使う式は、方程式にできません（多項式・有理式・三角関数・指数関数だけ）")),
            },
            _ => Err(format!("{var} の使い方が方程式にできない形です")),
        }
    }

    fn exp_freq(&mut self, arg: &Expr) -> Result<(), String> {
        let af = self.affine(arg).ok_or_else(|| format!("指数関数の中は {} の 1 次式（係数は有理数）にしてください", self.var))?;
        if !af.b.is_zero() || !af.c.is_zero() {
            return Err(IRRATIONAL.into());
        }
        self.set_mode(Mode::Exp)?;
        self.freqs.push(af.a);
        Ok(())
    }

    /// 周波数 a の、基本の周波数 g の倍数 k = a / g（整数）
    fn multiple(&self, a: &Rat) -> Option<i64> {
        let k = num::as_int(&(a.clone() / &self.base))?;
        let k = i64::try_from(&k).ok()?;
        (k.unsigned_abs() <= 24).then_some(k)
    }

    /// cos kθ・sin kθ（s = tan(θ/2)。(1 + i s)^{2k} / (1 + s²)^k の実部と虚部）
    fn trig(k: i64) -> Option<(RatFn, RatFn)> {
        let n = 2 * k.unsigned_abs() as usize;
        let (mut re, mut im) = (vec![Rat::ZERO; n + 1], vec![Rat::ZERO; n + 1]);
        let mut binom = Int::ONE;
        for j in 0..=n {
            let c = Rat::from(binom.clone());
            match j % 4 {
                0 => re[j] = c,
                1 => im[j] = c,
                2 => re[j] = -c,
                _ => im[j] = -c,
            }
            binom = binom * Int::from(n - j) / Int::from(j + 1);
        }
        let den = UPoly::new(vec![Rat::ONE, Rat::ZERO, Rat::ONE]).pow(k.unsigned_abs() as u32);
        let c = RatFn::of(UPoly::new(re), den.clone())?;
        let s = RatFn::of(UPoly::new(im), den)?;
        Some(if k < 0 { (c, s.neg()) } else { (c, s) })
    }

    /// 2 回目の走査: u の有理関数にする
    fn to_fn(&self, e: &Expr) -> Result<RatFn, String> {
        let big = || "式の次数が高すぎるので、方程式は求められません".to_string();
        if !e.uses_var(self.var) {
            if let Some(c) = self.constant(e) {
                return Ok(RatFn::constant(c));
            }
            let mut vars = Vec::new();
            e.collect_vars(&mut vars);
            if let Some(v) = vars.iter().find(|v| !self.params.contains_key(*v)) {
                return Err(format!("{v} の値が 1 つに決まっていないので、方程式は求められません"));
            }
            return Err(IRRATIONAL.into());
        }
        match e {
            Expr::Var(_) => Ok(RatFn::u()),
            Expr::Neg(a) => Ok(self.to_fn(a)?.neg()),
            Expr::Bin(BinOp::Pow, base, ex) if ex.uses_var(self.var) => {
                let af = self.affine(ex).ok_or_else(big)?;
                let k = self.multiple(&af.a).ok_or_else(big)?;
                RatFn::u().powi(k).ok_or_else(big)
            }
            Expr::Bin(BinOp::Pow, base, ex) => {
                let n = self.integer(ex).ok_or_else(big)?;
                self.to_fn(base)?.powi(n).ok_or_else(big)
            }
            Expr::Bin(op, a, b) => {
                let (fa, fb) = (self.to_fn(a)?, self.to_fn(b)?);
                match op {
                    BinOp::Add => fa.add(&fb),
                    BinOp::Sub => fa.sub(&fb),
                    BinOp::Mul => fa.mul(&fb),
                    BinOp::Div => fa.div(&fb),
                    BinOp::Pow => None,
                }
                .ok_or_else(big)
            }
            Expr::Call(f, args) => {
                let af = args.first().and_then(|a| self.affine(a)).ok_or_else(big)?;
                let k = self.multiple(&af.a).ok_or_else(big)?;
                match f {
                    Func::Exp => RatFn::u().powi(k).ok_or_else(big),
                    Func::Sinh | Func::Cosh | Func::Tanh => {
                        let (p, m) = (RatFn::u().powi(k).ok_or_else(big)?, RatFn::u().powi(-k).ok_or_else(big)?);
                        let half = RatFn::constant(Rat::from_parts(Int::ONE, Nat::from(2u8)));
                        let ch = p.add(&m).and_then(|v| v.mul(&half)).ok_or_else(big)?;
                        let sh = p.sub(&m).and_then(|v| v.mul(&half)).ok_or_else(big)?;
                        match f {
                            Func::Cosh => Ok(ch),
                            Func::Sinh => Ok(sh),
                            _ => sh.div(&ch).ok_or_else(big),
                        }
                    }
                    _ => {
                        let (mut c, mut s) = Self::trig(k).ok_or_else(big)?;
                        // 位相 qπ/2: cos(x + π/2) = −sin x、sin(x + π/2) = cos x
                        let q = num::as_int(&(af.c.clone() * ri(2))).and_then(|q| i64::try_from(&q).ok()).ok_or_else(big)?;
                        for _ in 0..q.rem_euclid(4) {
                            (c, s) = (s.neg(), c);
                        }
                        let one = RatFn::constant(Rat::ONE);
                        match f {
                            Func::Cos => Some(c),
                            Func::Sin => Some(s),
                            Func::Tan => s.div(&c),
                            Func::Cot => c.div(&s),
                            Func::Sec => one.div(&c),
                            _ => one.div(&s),
                        }
                        .ok_or_else(big)
                    }
                }
            }
            _ => Err(big()),
        }
    }
}

/// 成分を、1 つの文字 u の有理関数にする（と、媒介変数の入り方・基本の周波数 g）
fn rationalize(items: &[Expr], var: &str, params: &Params) -> Result<(Vec<RatFn>, Mode, Rat), String> {
    let cv = converter(items, var, params)?;
    let fns = items.iter().map(|e| cv.to_fn(e)).collect::<Result<Vec<_>, _>>()?;
    Ok((fns, cv.mode.unwrap_or(Mode::Plain), cv.base))
}

/// 成分が三角関数だけで媒介変数を使う（周期的な）とき、その周期 2π/g（g は周波数の最大公約数）。そうでなければ None
/// （包絡線の接点の曲線を、実数全体ではなく 1 周期で描く。文書 6 の L6）
pub fn period(items: &[Expr], var: &str, params: &Params) -> Option<f64> {
    let cv = converter(items, var, params).ok()?;
    let g = cv.base.to_f64().value().abs();
    (cv.mode == Some(Mode::Trig) && g > 0.0).then(|| 2.0 * std::f64::consts::PI / g)
}

/// 式の並びを走査して、媒介変数の入り方と基本の周波数を決めた置き換え（[`rationalize`]・包絡線の族 [`envelope::Family`]）
fn converter<'a>(items: &[Expr], var: &'a str, params: &'a Params) -> Result<Convert<'a>, String> {
    let mut cv = Convert { var, params, mode: None, freqs: Vec::new(), base: Rat::ONE };
    for e in items {
        cv.scan(e)?;
    }
    // 基本の周波数: 周波数（有理数）の最大公約数（cos 2t・sin 2t だけなら θ = 2t で、s の次数が半分になる）
    if !cv.freqs.is_empty() {
        let mut n = Int::ZERO;
        let mut d = Int::ONE;
        for a in &cv.freqs {
            if a.is_zero() {
                continue;
            }
            n = num::gcd(&n, &Int::from(a.numerator().clone()));
            d = num::lcm(&d, &Int::from(a.denominator().clone()));
        }
        if n == Int::ZERO {
            return Err(format!("{var} を使っていない式です"));
        }
        cv.base = Rat::from_parts_signed(n, d);
    }
    Ok(cv)
}

// ---- 2. 消去 ----

/// 有理数の係数の 1 変数の多項式の、係数の分母の最小公倍数
fn den_lcm(ps: &[&UPoly]) -> Int {
    let mut l = Int::ONE;
    for p in ps {
        for c in &p.0 {
            l = num::lcm(&l, &Int::from(c.denominator().clone()));
        }
    }
    l
}

fn mono(w: u16, u: u16, coord: Option<usize>) -> [u16; 5] {
    let mut m = [0; 5];
    m[W] = w;
    m[U] = u;
    if let Some(c) = coord {
        m[COORD + c] = 1;
    }
    m
}

/// グレブナー基底に渡す式: Q_k(u) x_k − P_k(u) と、w·lcm(Q_k) − 1
fn ideal(xs: &[RatFn]) -> Vec<T5> {
    let mut out = Vec::new();
    let mut l = UPoly::constant(Rat::ONE);
    for (c, x) in xs.iter().enumerate() {
        let scale = Rat::from(den_lcm(&[&x.num, &x.den]));
        let mut t: T5 = Vec::new();
        for (j, q) in x.den.0.iter().enumerate() {
            if !q.is_zero() {
                t.push((mono(0, j as u16, Some(c)), num::as_int(&(q.clone() * &scale)).unwrap()));
            }
        }
        for (j, p) in x.num.0.iter().enumerate() {
            if !p.is_zero() {
                t.push((mono(0, j as u16, None), -num::as_int(&(p.clone() * &scale)).unwrap()));
            }
        }
        out.push(t);
        let g = poly::gcd(&l, &x.den);
        l = l.mul(&x.den).divrem(&g).0;
    }
    if l.deg() > 0 {
        let scale = Rat::from(den_lcm(&[&l]));
        let mut t: T5 = l.0.iter().enumerate().filter(|(_, c)| !c.is_zero()).map(|(j, c)| (mono(1, j as u16, None), num::as_int(&(c.clone() * &scale)).unwrap())).collect();
        t.push(([0; 5], -num::as_int(&scale).unwrap()));
        out.push(t);
    }
    out
}

/// 座標だけの多項式（[x, y, z] の指数）
type CPoly = Vec<([u16; 3], Int)>;

fn coords_only(p: &T5) -> Option<CPoly> {
    p.iter().map(|(m, c)| (m[W] == 0 && m[U] == 0).then(|| ([m[2], m[3], m[4]], c.clone()))).collect()
}

/// u から曲線の点への写像の次数 k = [Q(u) : Q(X, Y, …)]: 一般の点 v₀ と同じ点に行く u の数
/// （P(u)Q(v₀) − P(v₀)Q(u) の共通の根の数）。v₀ が特別な点（曲線の交わる点）だと大きく出るので、3 つの v₀ の最小
fn map_degree(xs: &[RatFn]) -> Option<i64> {
    let mut best: Option<i64> = None;
    for (a, b) in [(3, 7), (-5, 11), (13, 17)] {
        let v0 = Rat::from_parts_signed(Int::from(a), Int::from(b));
        if xs.iter().any(|x| x.den.eval(&v0).is_zero()) {
            continue;
        }
        let mut g = UPoly::zero();
        for x in xs {
            let h = x.num.scale(&x.den.eval(&v0)).sub(&x.den.scale(&x.num.eval(&v0)));
            g = poly::gcd(&g, &h);
        }
        if g.is_zero() {
            return None;
        }
        best = Some(best.map_or(g.deg(), |b| b.min(g.deg())));
    }
    best
}

fn degree_in(p: &CPoly, k: usize) -> u16 {
    p.iter().map(|t| t.0[k]).max().unwrap_or(0)
}

/// (a) 厳密な確かめ: 多項式に X_k = P_k / Q_k を代入して 0 になるか（分母を払って u の多項式で）
fn vanishes_exactly(f: &CPoly, xs: &[RatFn]) -> bool {
    let n = xs.len();
    let degs: Vec<u16> = (0..n).map(|k| degree_in(f, k)).collect();
    if (n..3).any(|k| degree_in(f, k) > 0) {
        return false;
    }
    let mut acc = UPoly::zero();
    for (m, c) in f {
        let mut t = UPoly::constant(Rat::from(c.clone()));
        for k in 0..n {
            t = t.mul(&xs[k].num.pow(m[k] as u32)).mul(&xs[k].den.pow((degs[k] - m[k]) as u32));
        }
        acc = acc.add(&t);
    }
    acc.is_zero()
}

/// 係数を 2^shift で割った f64（係数が大きくても比を保つ）
fn scaled(c: &Int, shift: usize) -> f64 {
    Rat::from_parts(c.clone(), Nat::ONE << shift).to_f64().value()
}

/// (c) 数値の確かめ: 元の式の曲線の点が、多項式の上に乗るか（|f(p)| ≤ 10⁻⁹ Σ|項|）。確かめた点の数
fn fits_points(f: &CPoly, pts: &[Vec<f64>]) -> Result<usize, String> {
    let top = f.iter().map(|t| t.1.bit_len()).max().unwrap_or(0).saturating_sub(60);
    let cs: Vec<f64> = f.iter().map(|t| scaled(&t.1, top)).collect();
    let mut used = 0;
    for p in pts {
        if p.iter().any(|v| !v.is_finite()) {
            continue;
        }
        let (mut v, mut s) = (0.0, 0.0);
        for ((m, _), c) in f.iter().zip(&cs) {
            let term = c * (0..p.len()).map(|k| p[k].powi(m[k] as i32)).product::<f64>();
            v += term;
            s += term.abs();
        }
        if v.abs() > 1e-9 * s {
            return Err(format!("曲線の点 {p:?} が方程式に乗りません（{v:e} / {s:e}）"));
        }
        used += 1;
    }
    Ok(used)
}

/// 未定係数で、次数の箱 (deg_x ≤ dx, deg_y ≤ dy) の中の、平面の曲線に乗る多項式を求める（定数倍を除いて 1 つのときだけ）。
/// 消去の結果に余分な因子があったときの作り直し
fn by_coefficients(xs: &[RatFn], dx: u16, dy: u16, budget: &Budget, deadline: f64) -> Option<CPoly> {
    let cols: Vec<(u16, u16)> = (0..=dx).flat_map(|i| (0..=dy).map(move |j| (i, j))).collect();
    // 行の数（u の次数 + 1）の上限。行列が大きすぎると、有理数の消去に何秒もかかる（cos 7t・sin 11t は 617 × 345）
    let bound = dx as i64 * xs[0].degree() + dy as i64 * xs[1].degree() + 1;
    if cols.len() as i64 * bound > 30_000 {
        return None;
    }
    // 列 (i, j): P₁^i Q₁^{dx−i} P₂^j Q₂^{dy−j} の係数（べきは 1 回ずつ作っておく）
    let powers = |p: &UPoly, n: u16| -> Vec<UPoly> {
        let mut v = vec![UPoly::constant(Rat::ONE)];
        for _ in 0..n {
            let next = v.last().unwrap().mul(p);
            v.push(next);
        }
        v
    };
    let (p1, q1, p2, q2) = (powers(&xs[0].num, dx), powers(&xs[0].den, dx), powers(&xs[1].num, dy), powers(&xs[1].den, dy));
    let mut polys: Vec<UPoly> = Vec::with_capacity(cols.len());
    for &(i, j) in &cols {
        if deadline.is_finite() && crate::timing::now_ms() > deadline {
            return None;
        }
        let (i, j) = (i as usize, j as usize);
        polys.push(p1[i].mul(&q1[dx as usize - i]).mul(&p2[j]).mul(&q2[dy as usize - j]));
    }
    let sol = null_vector(&polys, budget, deadline)?;
    let l = sol.iter().fold(Int::ONE, |l, c| num::lcm(&l, &Int::from(c.denominator().clone())));
    let ints: Vec<Int> = sol.iter().map(|c| num::as_int(&(c.clone() * Rat::from(l.clone()))).unwrap()).collect();
    let f: CPoly = cols.iter().zip(ints).filter(|(_, c)| *c != Int::ZERO).map(|(&(i, j), c)| ([i, j, 0], c)).collect();
    Some(normalize(f))
}

/// 1 変数の多項式の列 `polys`（列ごと）の 1 次結合で 0 になる係数（定数倍を除いて 1 つに決まるときだけ。自由な列を 1 にした解）。
/// 未定係数の 1 次方程式（[`by_coefficients`]、除く所の ψ（`excluded.rs`））
fn null_vector(polys: &[UPoly], budget: &Budget, deadline: f64) -> Option<Vec<Rat>> {
    let rows = polys.iter().map(|p| p.0.len()).max().unwrap_or(0);
    let mut a: Vec<Vec<Rat>> = (0..rows).map(|r| polys.iter().map(|p| p.0.get(r).cloned().unwrap_or(Rat::ZERO)).collect()).collect();
    // 行の簡約形（ガウスの消去）
    let n = polys.len();
    let mut pivots: Vec<usize> = Vec::new();
    let mut r = 0;
    for c in 0..n {
        if deadline.is_finite() && crate::timing::now_ms() > deadline {
            return None;
        }
        let Some(p) = (r..rows).find(|&i| !a[i][c].is_zero()) else { continue };
        a.swap(r, p);
        let inv = Rat::ONE / a[r][c].clone();
        for v in a[r].iter_mut() {
            *v = v.clone() * &inv;
        }
        for i in 0..rows {
            if i != r && !a[i][c].is_zero() {
                let f = a[i][c].clone();
                for j in c..n {
                    let d = a[r][j].clone() * &f;
                    a[i][j] -= d;
                }
                budget.charge((n - c) as u64).ok()?;
            }
        }
        pivots.push(c);
        r += 1;
    }
    let free: Vec<usize> = (0..n).filter(|c| !pivots.contains(c)).collect();
    let [fc] = free.as_slice() else { return None };
    // 自由な列を 1 にした解
    let mut sol = vec![Rat::ZERO; n];
    sol[*fc] = Rat::ONE;
    for (row, &pc) in pivots.iter().enumerate() {
        sol[pc] = -a[row][*fc].clone();
    }
    Some(sol)
}

/// 項を表示の順（全体の次数の高い順、x・y・z の次数の高い順）に並べ、係数の最大公約数で割り、先頭を正にする
fn normalize(mut f: CPoly) -> CPoly {
    f.sort_by(|a, b| {
        let da: u16 = a.0.iter().sum();
        let db: u16 = b.0.iter().sum();
        db.cmp(&da).then(b.0.cmp(&a.0))
    });
    let mut g = Int::ZERO;
    for (_, c) in &f {
        g = num::gcd(&g, c);
    }
    if f.first().is_some_and(|t| t.1 < Int::ZERO) {
        g = -g;
    }
    if g != Int::ZERO && g != Int::ONE {
        for t in &mut f {
            t.1 = &t.1 / &g;
        }
    }
    f
}

// ---- 3. 文字にする ----

const NAMES: [&str; 3] = ["x", "y", "z"];

fn mono_latex(m: &[u16; 3]) -> String {
    let mut s = String::new();
    for k in 0..3 {
        match m[k] {
            0 => {}
            1 => s.push_str(NAMES[k]),
            e if e < 10 => s.push_str(&format!("{}^{e}", NAMES[k])),
            e => s.push_str(&format!("{}^{{{e}}}", NAMES[k])),
        }
    }
    s
}

fn mono_text(m: &[u16; 3]) -> String {
    (0..3).filter(|&k| m[k] > 0).map(|k| if m[k] == 1 { NAMES[k].to_string() } else { format!("{}^{}", NAMES[k], m[k]) }).collect::<Vec<_>>().join("*")
}

/// 有理数の LaTeX（符号は別。絶対値だけ）
fn rat_latex(r: &Rat) -> String {
    let n = Int::from(r.numerator().clone()).abs();
    let d = r.denominator().clone();
    if d == Nat::ONE { n.to_string() } else { format!("\\frac{{{n}}}{{{d}}}") }
}

/// 項の並び（係数は有理数）を LaTeX の和にする（係数 1 は書かない）
fn sum_latex(terms: &[(String, Rat)]) -> String {
    let mut s = String::new();
    for (k, (m, c)) in terms.iter().enumerate() {
        let neg = c.is_negative();
        if neg {
            s.push('-');
        } else if k > 0 {
            s.push('+');
        }
        let a = rat_latex(c);
        if m.is_empty() {
            s.push_str(&a);
        } else {
            if a != "1" {
                s.push_str(&a);
            }
            s.push_str(m);
        }
    }
    if s.is_empty() { "0".into() } else { s }
}

fn poly_latex(f: &CPoly) -> String {
    sum_latex(&f.iter().map(|(m, c)| (mono_latex(m), Rat::from(c.clone()))).collect::<Vec<_>>())
}

fn poly_text(f: &CPoly) -> String {
    let mut s = String::new();
    for (k, (m, c)) in f.iter().enumerate() {
        let neg = *c < Int::ZERO;
        s.push_str(if neg { "-" } else if k > 0 { "+" } else { "" });
        let a = c.clone().abs().to_string();
        let mt = mono_text(m);
        s.push_str(&match (mt.is_empty(), a == "1") {
            (true, _) => a,
            (false, true) => mt,
            (false, false) => format!("{a}*{mt}"),
        });
    }
    if s.is_empty() { "0".into() } else { s }
}

/// (x − p)² の LaTeX（p = 0 なら x²）
fn shifted_square(name: &str, p: &Rat) -> String {
    if p.is_zero() {
        format!("{name}^2")
    } else if p.is_negative() {
        format!("\\left({name}+{}\\right)^2", rat_latex(p))
    } else {
        format!("\\left({name}-{}\\right)^2", rat_latex(p))
    }
}

/// 平面の曲線の読みやすい形: 円・楕円・双曲線は平方完成、y（x）の 1 次なら y = …（x = …）
fn alt_form(f: &CPoly) -> Option<String> {
    let coef = |i: u16, j: u16| f.iter().find(|t| t.0 == [i, j, 0]).map_or(Rat::ZERO, |t| Rat::from(t.1.clone()));
    let deg = f.iter().map(|t| t.0[0] + t.0[1]).max().unwrap_or(0);
    let (a, b, xy) = (coef(2, 0), coef(0, 2), coef(1, 1));
    // 2 次式で xy の項が無く、x²・y² の両方がある: a(x − p)² + b(y − q)² = r
    if deg == 2 && xy.is_zero() && !a.is_zero() && !b.is_zero() {
        let p = -coef(1, 0) / (ri(2) * &a);
        let q = -coef(0, 1) / (ri(2) * &b);
        let r = a.clone() * &p * &p + b.clone() * &q * &q - coef(0, 0);
        if r.is_zero() {
            return None;
        }
        let (sx, sy) = (shifted_square("x", &p), shifted_square("y", &q));
        if a == b {
            let rr = r / &a;
            return (!rr.is_negative()).then(|| format!("{sx}+{sy}={}", rat_latex(&rr)));
        }
        // 楕円・双曲線: (x − p)²/(r/a) + (y − q)²/(r/b) = 1
        let (ea, eb) = (r.clone() / &a, r / &b);
        if ea.is_negative() && eb.is_negative() {
            return None;
        }
        let part = |s: &str, d: &Rat| if d.clone().abs() == Rat::ONE { s.to_string() } else { format!("\\frac{{{s}}}{{{}}}", rat_latex(d)) };
        let (px, py) = (part(&sx, &ea), part(&sy, &eb));
        return Some(match (ea.is_negative(), eb.is_negative()) {
            (false, false) => format!("{px}+{py}=1"),
            (false, true) => format!("{px}-{py}=1"),
            _ => format!("{py}-{px}=1"),
        });
    }
    // y の 1 次で、y の係数が定数: y = −(残り)/c
    for (k, name) in [(1usize, "y"), (0usize, "x")] {
        let lin: Vec<&([u16; 3], Int)> = f.iter().filter(|t| t.0[k] > 0).collect();
        if let [t] = lin.as_slice() {
            if t.0[k] == 1 && t.0[1 - k] == 0 {
                let c = Rat::from(t.1.clone());
                let other = if k == 1 { "x" } else { "y" };
                let rest: Vec<(String, Rat)> = f
                    .iter()
                    .filter(|s| s.0[k] == 0)
                    .map(|s| {
                        let e = s.0[1 - k];
                        let m = match e {
                            0 => String::new(),
                            1 => other.to_string(),
                            e if e < 10 => format!("{other}^{e}"),
                            e => format!("{other}^{{{e}}}"),
                        };
                        (m, -Rat::from(s.1.clone()) / &c)
                    })
                    .collect();
                return Some(format!("{name}={}", sum_latex(&rest)));
            }
        }
    }
    None
}

fn equation_of(polys: Vec<CPoly>, plane: bool, param: Option<Param>) -> Equation {
    let latex = polys.iter().map(|f| format!("{}=0", poly_latex(f))).collect::<Vec<_>>().join(",\\quad ");
    let alt = if plane { polys.first().and_then(alt_form) } else { None };
    let text = polys.iter().map(poly_text).collect::<Vec<_>>().join("\n");
    Equation { polys, latex, alt, text, param }
}

/// 点の成分 `items`（座標の順。`given` 個は書いた成分。平面の曲線は 2、空間は 3）の媒介変数 `var` を消した方程式。
/// `samples` は元の式で計算した曲線の点（数値の確かめに使う。成分は `items` と同じ順）。消せない・確かめで合わないときは、理由
pub fn eliminate(items: &[Expr], var: &str, params: &Params, samples: &[Vec<f64>], deadline: f64) -> Result<Equation, String> {
    let n = items.len();
    if !(2..=3).contains(&n) {
        return Err("方程式は、平面と空間の曲線だけ求めます".into());
    }
    let (xs, mode, base) = rationalize(items, var, params)?;
    let budget = Budget::new(ELIMINATE_WORK);
    // 1 点（どの成分も媒介変数によらない）
    if xs.iter().all(RatFn::is_constant) {
        let polys: Vec<CPoly> = xs
            .iter()
            .enumerate()
            .map(|(k, x)| {
                let c = x.num.0.first().cloned().unwrap_or(Rat::ZERO);
                let mut m = [0u16; 3];
                m[k] = 1;
                let d = Rat::from(c.denominator().clone());
                normalize(vec![(m, num::as_int(&d).unwrap()), ([0; 3], -num::as_int(&(c * d)).unwrap())])
            })
            .collect();
        return Ok(equation_of(polys, false, None));
    }
    let big = || "計算が大きすぎるので、方程式は求められません".to_string();
    let basis = crate::groebner::reduced_basis(ideal(&xs), &budget, deadline, 200);
    // 時刻を過ぎて諦めたなら、作り直し（写像の次数・未定係数）もしない
    if basis.is_none() && deadline.is_finite() && crate::timing::now_ms() > deadline {
        return Err(big());
    }
    let elim: Vec<CPoly> = basis.iter().flatten().filter_map(coords_only).map(normalize).collect();
    let mut degree = 1;
    let polys = if n == 2 {
        // 平面の曲線: 消去イデアルは素で単項（既約な多項式 1 つ）。次数で余分な因子が無いことを確かめ、合わなければ作り直す
        let k = map_degree(&xs).ok_or_else(|| "媒介変数を消せませんでした".to_string())?;
        degree = k;
        let (deg_x, deg_y) = (xs[0].degree(), xs[1].degree());
        if k <= 0 || deg_x % k != 0 || deg_y % k != 0 {
            return Err("媒介変数を消せませんでした（写像の次数が合いません）".into());
        }
        let (dx, dy) = ((deg_y / k) as u16, (deg_x / k) as u16);
        let fits = |f: &CPoly| f.iter().all(|t| t.0[2] == 0) && degree_in(f, 0) == dx && degree_in(f, 1) == dy && vanishes_exactly(f, &xs);
        let f = match elim.iter().find(|f| fits(f)) {
            Some(f) => f.clone(),
            // 余分な因子があった（次数が合わない）・基底が大きすぎた: 次数の箱の中の未定係数で作り直す
            None => {
                let f = by_coefficients(&xs, dx, dy, &Budget::new(ELIMINATE_WORK), deadline)
                    .ok_or_else(|| if basis.is_none() { big() } else { "余分な因子を除けませんでした".to_string() })?;
                if !fits(&f) {
                    return Err("余分な因子を除けませんでした".into());
                }
                f
            }
        };
        vec![f]
    } else {
        // 空間の曲線: 消去イデアルの基底を全部連立にする（どれも曲線に乗ることを厳密に確かめる）
        if basis.is_none() {
            return Err(big());
        }
        if elim.is_empty() {
            return Err("媒介変数を消せませんでした".into());
        }
        if !elim.iter().all(|f| vanishes_exactly(f, &xs)) {
            return Err("消去の結果が曲線に乗りません".into());
        }
        elim
    };
    let mut checked = 0;
    for f in &polys {
        checked = fits_points(f, samples)?;
    }
    if checked < 8 {
        return Err("曲線の点が少ないので、方程式を確かめられません".into());
    }
    let param = (n == 2).then(|| Param { xs, mode, base: base.to_f64().value(), degree });
    Ok(equation_of(polys, n == 2, param))
}

// ---- 覚えておく（同じ式・同じスライダーの値なら計算し直さない。動かしている間はここだけ見る）----

thread_local! {
    static MEMO: RefCell<Vec<(String, Result<Equation, String>)>> = const { RefCell::new(Vec::new()) };
}

/// 覚えておく数
const MEMO_SIZE: usize = 16;

/// 覚える鍵: 成分の式・媒介変数・式が使うパラメータの値
pub fn memo_key(items: &[Expr], var: &str, params: &Params) -> String {
    let mut vars = Vec::new();
    for e in items {
        e.collect_vars(&mut vars);
    }
    let vals: Vec<String> = vars.iter().filter(|v| *v != var).filter_map(|v| params.get(v).map(|c| format!("{v}={:?},{:?}", c.re, c.im))).collect();
    format!("{items:?}|{var}|{}", vals.join(";"))
}

thread_local! {
    /// 除く所（L5）の覚えた答え（方程式の鍵と範囲で）
    static MEMO_EXCLUDED: RefCell<Vec<(String, Option<Result<excluded::Excluded, String>>)>> = const { RefCell::new(Vec::new()) };
}

/// 除く所の覚えた答え（覚えていなければ None。求めて「平面の曲線でない」なら Some(None)）
pub fn recall_excluded(key: &str) -> Option<Option<Result<excluded::Excluded, String>>> {
    MEMO_EXCLUDED.with(|m| m.borrow().iter().find(|(k, _)| k == key).map(|(_, v)| v.clone()))
}

pub fn remember_excluded(key: String, value: Option<Result<excluded::Excluded, String>>) {
    if crate::effort::over() {
        return;
    }
    MEMO_EXCLUDED.with(|m| {
        let mut m = m.borrow_mut();
        m.retain(|(k, _)| *k != key);
        if m.len() >= MEMO_SIZE {
            drop(m.remove(0));
        }
        m.push((key, value));
    });
}

pub fn recall(key: &str) -> Option<Result<Equation, String>> {
    MEMO.with(|m| m.borrow().iter().find(|(k, _)| k == key).map(|(_, v)| v.clone()))
}

pub fn remember(key: String, value: Result<Equation, String>) {
    if crate::effort::over() {
        return;
    }
    MEMO.with(|m| {
        let mut m = m.borrow_mut();
        m.retain(|(k, _)| *k != key);
        if m.len() >= MEMO_SIZE {
            drop(m.remove(0));
        }
        m.push((key, value));
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse;

    /// 成分の式（媒介変数 t）の方程式と、その確かめ（元の式の 64 点）
    fn eq(srcs: &[&str]) -> Result<Equation, String> {
        let items: Vec<Expr> = srcs.iter().map(|s| parse(s).unwrap()).collect();
        let progs: Vec<Program> = items.iter().map(|e| Program::compile_with(e, &["t"], &Params::new()).unwrap()).collect();
        let samples: Vec<Vec<f64>> = (0..64)
            .map(|k| {
                let t = -3.0 + 6.0 * k as f64 / 63.0 + 0.0123;
                progs
                    .iter()
                    .map(|p| {
                        let mut o = [C::new(0.0, 0.0)];
                        p.eval_batch(&[&[t][..]], &mut o);
                        o[0].re
                    })
                    .collect()
            })
            .collect();
        eliminate(&items, "t", &Params::new(), &samples, f64::INFINITY)
    }

    fn text(srcs: &[&str]) -> String {
        eq(srcs).unwrap_or_else(|e| panic!("{srcs:?}: {e}")).text
    }

    #[test]
    fn textbook_curves() {
        assert_eq!(text(&["cos(t)", "sin(t)"]), "x^2+y^2-1");
        assert_eq!(text(&["(2 + cos(t))/2", "sin(t)/2"]), "4*x^2+4*y^2-8*x+3");
        assert_eq!(text(&["t^2", "t^4"]), "x^2-y");
        assert_eq!(text(&["-t", "t - t^2"]), "x^2+x+y");
        assert_eq!(text(&["(1-t^2)/(1+t^2)", "2t/(1+t^2)"]), "x^2+y^2-1");
        // 倍角: cos 2t = 1 − 2 sin² t（周波数の最大公約数で θ = t）
        assert_eq!(text(&["sin(t)", "cos(2t)"]), "2*x^2+y-1");
        // cos 2t・sin 2t だけなら θ = 2t（s の次数が半分）
        assert_eq!(text(&["cos(2t)", "sin(2t)"]), "x^2+y^2-1");
        // 楕円・双曲線
        assert_eq!(text(&["3cos(t)", "2sin(t)"]), "4*x^2+9*y^2-36");
        assert_eq!(text(&["cosh(t)", "sinh(t)"]), "x^2-y^2-1");
        assert_eq!(text(&["e^t", "e^(-t)"]), "x*y-1");
        // 位相 π/2 の整数倍
        assert_eq!(text(&["cos(t + pi/2)", "sin(t)"]), "x+y");
        // 直線・縦の直線
        assert_eq!(text(&["1", "t"]), "x-1");
        assert_eq!(text(&["t", "2t+1"]), "2*x-y+1");
        // 3 次の曲線（尖点）と、アステロイド
        assert_eq!(text(&["t^2", "t^3"]), "x^3-y^2");
        let astroid = text(&["cos(t)^3", "sin(t)^3"]);
        assert_eq!(astroid.lines().count(), 1);
        assert!(astroid.starts_with("x^6+3*x^4*y^2+3*x^2*y^4+y^6"), "{astroid}");
    }

    #[test]
    fn space_curves() {
        // z が定数の円: x² + y² = 1/4 と z = 1
        let e = eq(&["cos(t)/2", "sin(t)/2", "1"]).unwrap();
        assert_eq!(e.polys.len(), 2, "{}", e.text);
        assert!(e.text.contains("4*x^2+4*y^2-1") && e.text.contains("z-1"), "{}", e.text);
        // ねじれた 3 次曲線 (t, t², t³)
        let e = eq(&["t", "t^2", "t^3"]).unwrap();
        assert!(e.polys.len() >= 2, "{}", e.text);
        // (cos t, sin t, cos 2t) は円柱と双曲放物面の交わり
        let e = eq(&["cos(t)", "sin(t)", "cos(2t)"]).unwrap();
        assert!(e.text.contains("x^2+y^2-1") || e.text.contains("2*x^2"), "{}", e.text);
    }

    #[test]
    fn gives_up_with_reasons() {
        assert!(eq(&["t", "e^t"]).unwrap_err().contains("混ざった"));
        assert!(eq(&["t", "sqrt(t)"]).is_err());
        assert!(eq(&["cos(t)", "sin(sqrt(2) t)"]).is_err());
        assert!(eq(&["cos(t + 1)", "sin(t)"]).unwrap_err().contains("有理数でない"));
        assert!(eq(&["pi t", "t^2"]).unwrap_err().contains("有理数でない"));
        assert!(eq(&["t", "abs(t)"]).is_err());
    }

    /// 余分な因子があっても（次数が合わなくても）、未定係数で曲線に乗る多項式だけを作り直す
    #[test]
    fn extra_factor_is_dropped() {
        let (xs, _, _) = rationalize(&[parse("(2 + cos(t))/2").unwrap(), parse("sin(t)/2").unwrap()], "t", &Params::new()).unwrap();
        assert_eq!(map_degree(&xs), Some(1));
        let budget = Budget::new(ELIMINATE_WORK);
        let f = by_coefficients(&xs, 2, 2, &budget, f64::INFINITY).unwrap();
        assert_eq!(poly_text(&f), "4*x^2+4*y^2-8*x+3");
        // 箱が大きすぎる（余分な因子が入る余地がある）と、解が 1 つに決まらないので None
        assert!(by_coefficients(&xs, 3, 3, &budget, f64::INFINITY).is_none());
        // 余分な因子 (x + 1) を掛けた多項式は、次数の確かめで外れる
        let mut g: CPoly = Vec::new();
        for (m, c) in &f {
            g.push(([m[0] + 1, m[1], 0], c.clone()));
            g.push((*m, c.clone()));
        }
        assert!(degree_in(&g, 0) != 2 && vanishes_exactly(&g, &xs));
    }

    /// 媒介変数の写像の次数: (t², t⁴) は ±t が同じ点で 2、円は 1
    #[test]
    fn map_degrees() {
        let k = |srcs: &[&str]| {
            let items: Vec<Expr> = srcs.iter().map(|s| parse(s).unwrap()).collect();
            map_degree(&rationalize(&items, "t", &Params::new()).unwrap().0)
        };
        assert_eq!(k(&["t^2", "t^4"]), Some(2));
        assert_eq!(k(&["cos(t)", "sin(t)"]), Some(1));
        assert_eq!(k(&["t^2", "t^3"]), Some(1));
    }

    /// 打った数・スライダーの値の分数
    #[test]
    fn slider_values() {
        let q = |n: i64, d: i64| Rat::from_parts_signed(Int::from(n), Int::from(d));
        assert_eq!(rational_of(0.1), Some(q(1, 10)));
        assert_eq!(rational_of(-2.5), Some(q(-5, 2)));
        assert_eq!(rational_of(1e15), Some(q(1_000_000_000_000_000, 1)));
        // 足し算の誤差が付いた値
        assert_eq!(rational_of(0.1 + 0.2), Some(q(3, 10)));
        assert_eq!(rational_of(1.0750500000000003), Some(q(21501, 20000)));
        assert_eq!(rational_of(-2.8784999999940437), Some(q(-5757, 2000)));
        assert_eq!(rational_of(1.0 / 3.0), Some(q(1, 3)));
        assert_eq!(rational_of(0.0012345000000000001), Some(q(12345, 10_000_000)));
        // 近い短い小数・分数が無い値は、一番短い小数の表記のまま
        let v = 2.9087654321098765;
        let text = format!("{v}");
        let frac = text.split_once('.').unwrap().1.len() as u32;
        assert!(frac >= 15, "{text}");
        assert_eq!(rational_of(v), Some(q(text.replace('.', "").parse().unwrap(), 10i64.pow(frac))));
    }

    #[test]
    fn readable_forms() {
        assert_eq!(eq(&["(2 + cos(t))/2", "sin(t)/2"]).unwrap().alt.as_deref(), Some("\\left(x-1\\right)^2+y^2=\\frac{1}{4}"));
        assert_eq!(eq(&["-t", "t - t^2"]).unwrap().alt.as_deref(), Some("y=-x^2-x"));
        assert_eq!(eq(&["3cos(t)", "2sin(t)"]).unwrap().alt.as_deref(), Some("\\frac{x^2}{9}+\\frac{y^2}{4}=1"));
        assert_eq!(eq(&["cosh(t)", "sinh(t)"]).unwrap().alt.as_deref(), Some("x^2-y^2=1"));
        assert_eq!(eq(&["(2 + cos(t))/2", "sin(t)/2"]).unwrap().latex, "4x^2+4y^2-8x+3=0");
    }
}
