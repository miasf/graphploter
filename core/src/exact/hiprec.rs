//! 元の問題の高い精度の数値（計画 `docs/plan-exact-core.md` の EX10）。
//!
//! 厳密値の規則（原始関数・極限の規則・和の公式）を使わずに、元の定積分・∞ までの和・極限を数値で 60 桁ほど計算する。
//! 照らし合わせ（計画の 2.4）の強い相手に使う（推定（EX11）の入力・50 桁の表示（D9）にも使える）。
//!
//! - 中身は `Term` の値（EX3 のボール）。積分の変数・Σ の添字・極限の変数に数を入れて [`ball::with_values`] で評価する。
//!   記法（積分・Σ・極限）の部分だけをこの数値の道で計算し、その外の四則・関数は `Term` のまま（[`Prog`]）
//! - 積分: 二重指数型。有限区間は tanh-sinh。片側が ∞ はまず指数のように減る中身の形 $x = a + e^{t - e^{-t}}$、両側が ∞ は $x = \sinh t$ で、
//!   端で値が減らなければ exp-sinh・sinh-sinh（$\frac{1}{x^2}$ のようにゆっくり減る中身）。exp-sinh は $e^{-x}$ のような中身で
//!   点が 8 倍ほど要るため。端に近い点は端からの距離で作り、点の値は端からの距離が消えない精度で持つ（端の特異点 $\frac{1}{\sqrt{1-x}}$ で
//!   桁が落ちないように。ただし、丸めた点で計算して値の幅が十分小さければそれを使う）。刻みを半分にして前の刻みとの差を誤差とみなし、
//!   差が目標より小さく、その前の差も目標の 1/3 乗より小さい（桁が倍に増えている）ときだけ採る（mpmath の `quadts` と同じ考え）。
//!   桁の増え方が遅く（中身に角がある $|x - 1|$ など）、最も細かい刻みまでに届かない見込みなら早めに諦める
//! - ∞ までの和: 項が等比より速く減る → そのまま足し、項の比で残りを押さえる。交代級数 → Cohen–Rodriguez Villegas–Zagier の加速
//!   （項が 0 に近づくことも外挿で確かめる）。同じ符号でゆっくり減る → 部分和を $\frac1N$ の多項式とみなす Richardson の外挿
//! - 極限: $\frac1n$（$n = 60〜120$）で近づけて $\frac1n$ の多項式とみなす外挿（mpmath の `limit` と同じ）と、$2^{-j}$ で近づけた Romberg の表。
//!   関数の極限は割り切れない倍率 [`C`] を掛けた点で近づける（$\sin 2\pi x$ が整数の点だけで 0 になるような見かけの収束を避ける）
//! - どれも「2 つの深さ（2 つの次数・2 つの刻み）の差 × 2」を誤差の見積もりとし、ボールの半径に入れて返す。
//!   見積もりが目標に届かなければ値を出さない（[`Fail::NotConverged`]）。発散する $\sum\frac1k$・$\sum\frac{1}{k\ln k}$ は値を出さない
//!
//! 誤差の見積もりは数値の性質（収束の速さ）に頼っていて、証明ではない。テスト（`core/tests/exact_hiprec.rs`）で、
//! 真の値が分かっている問題で「見積もった誤差 ≥ 実際の誤差」を確かめている。

use super::ball::{self, Ball, Mag, F};
use super::num::{Int, Rat};
use super::term::{Atom, Term};
use super::Budget;
use crate::eval::Params;
use crate::functions::Func;
use crate::expand::{Def, Defs};
use crate::parser::Expr;
use dashu::base::{Approximation, BitTest, UnsignedAbs};
use std::cell::Cell;

/// 計画の EX10 の目標の桁（60 桁ほど）
pub const DIGITS: u32 = 60;

/// 照らし合わせの相手として使う最低の桁（計画の 2.4: 高い精度の相手とは $10^{-30}$ で比べるので、その 100 倍の余裕）
pub const MIN_DIGITS: u32 = 32;

/// 関数の極限で近づける点の倍率（割り切れない 2 進の小数。整数の点・2 の累乗の点だけで起きる見かけの収束を避ける）
pub const C: f64 = 0.873_456_789_123_456_7;

/// 高い精度の値と誤差の見積もり
#[derive(Debug, Clone)]
pub struct HiValue {
    pub re: F,
    pub im: F,
    /// 誤差の見積もり（絶対値。収束の速さからの見積もりで、証明ではない）
    pub err: Mag,
    /// 信用できる桁: err ≤ $10^{-\text{digits}}\max(1, |値|)$
    pub digits: u32,
}

impl HiValue {
    pub fn to_f64(&self) -> (f64, f64) {
        (self.re.to_f64().value(), self.im.to_f64().value())
    }

    /// 10 進の文字列（実部、有効 `digits` 桁）
    pub fn decimal(&self, digits: usize) -> String {
        ball::to_decimal(&self.re, digits)
    }
}

/// 高い精度の値が無い理由
#[derive(Debug, Clone, PartialEq)]
pub enum Fail {
    /// 数値の道の無い記法・書き方（微分・不定積分など）
    Unsupported(String),
    /// 値を計算できない点があった（定義域の外・0 で割る・精度が足りない）
    NoValue(String),
    /// 収束を確かめられない（発散・振動・収束が遅すぎる・誤差の見積もりが目標に届かない）
    NotConverged(String),
    /// 予算を使い切った
    TimeUp,
}

impl From<ball::Undecided> for Fail {
    fn from(u: ball::Undecided) -> Fail {
        Fail::NoValue(format!("{u:?}"))
    }
}

impl From<super::TimeUp> for Fail {
    fn from(_: super::TimeUp) -> Fail {
        Fail::TimeUp
    }
}

/// 積分の端・極限の行き先
#[derive(Debug, Clone)]
pub enum End {
    Finite(Ball),
    PlusInf,
    MinusInf,
}

/// 記法の種類（`convert::numeric_notation` の表）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Notation {
    Sum,
    Prod,
    Integral,
    Limit,
    SeqLimit,
}

// ---------------------------------------------------------------- 小さな部品

/// `digits` 桁に要るビット数（少し余裕を足す）
pub fn bits_for(digits: u32) -> usize {
    (digits as f64 * std::f64::consts::LOG2_10).ceil() as usize + 16
}

pub(super) fn sub(a: &Ball, b: &Ball) -> Ball {
    ball::add(a, &ball::neg(b))
}

fn one(p: usize) -> Ball {
    Ball::exact_real(ball::fl_int(&Int::ONE, p), p)
}

/// $k \cdot 2^{-s}$（ちょうど）
fn dyadic(k: i64, s: usize, p: usize) -> F {
    F::from_parts(Int::from(k), -(s as isize)).with_precision(p.max(64)).value()
}

fn rat_ball(n: i64, d: u64, p: usize) -> Ball {
    Ball::rat(&Rat::from_parts(Int::from(n), dashu::integer::UBig::from(d)), p)
}

/// 整数 `k` のちょうどのボール
pub(super) fn int_ball(k: &Int, p: usize) -> Ball {
    Ball::exact_real(ball::fl_int(k, p.max(k.clone().unsigned_abs().bit_len() + 1)), p)
}

fn mag_max(a: Mag, b: Mag) -> Mag {
    if a.lt(&b) {
        b
    } else {
        a
    }
}

/// max(1, |b|) の上限
pub(super) fn scale_of(b: &Ball) -> Mag {
    mag_max(Mag::from_f64(1.0), b.mag())
}

/// 積分・和の収束の基準の大きさ。ふつうは max(1, |値|)。標本の絶対値の和 `sampled` が $2^{-20}$ より小さいときは `sampled` 自身:
/// 標本が全部とても小さいのは、山（$e^{-(x-100)^2}$）を見落としたときで、絶対の基準では「0 に収束した」になる。
/// 見落としていれば、刻みを細かくすると山に当たって値が桁違いに変わるので、相対の基準では収束しない。
/// 標本が丸めの誤差 `noise` だけ（中身が恒等的に 0）なら、ふつうの基準のまま（$2^{-2000}$ より小さい誤差は、丸めでなく、$e^{-10^8}$ のように
/// 値を持てずに 0 になった標本なので、これには入れない）
fn scale_seen(value: &Ball, sampled: Mag, noise: Mag) -> Mag {
    if sampled.is_zero() || !sampled.lt(&Mag::pow2(-20)) || (sampled.lt(&noise.scale(8.0)) && Mag::pow2(-2000).lt(&noise)) {
        return scale_of(value);
    }
    mag_max(sampled, value.mag())
}

/// `e ≤ 2^{-bits} · scale` か
pub(super) fn small_enough(e: Mag, bits: usize, scale: Mag) -> bool {
    !scale.mul(Mag::pow2(-(bits as i64))).lt(&e)
}

/// 実数のボールにする（虚部の中心が半径より小さければ、虚部を半径に入れる）。実数でなければ None
fn as_real(b: &Ball) -> Option<Ball> {
    if b.is_real() {
        return Some(b.clone());
    }
    let im = ball::mag_of(&b.im);
    if im.lt(&b.rad.scale(2.0)) || b.rad.is_zero() && im.is_zero() {
        let p = b.prec();
        return Some(Ball::real(b.re.clone(), b.rad.add(im), p));
    }
    None
}

/// 中心が 0 でなく、半径より大きい（符号が決まる）実数の符号（1・−1）。決まらなければ None
fn real_sign(b: &Ball) -> Option<i32> {
    let r = as_real(b)?;
    if r.contains_zero() {
        return None;
    }
    Some(if r.re.sign() == dashu::base::Sign::Positive { 1 } else { -1 })
}

/// 整数のボールの値（ちょうどの整数でなければ誤り）
fn integer(b: &Ball) -> Result<Int, Fail> {
    if !b.is_real() || !b.rad.is_zero() || !ball::mag_of(&b.re).lt(&Mag::pow2(62)) {
        return Err(Fail::NoValue("Σ の範囲が整数になりません".into()));
    }
    match b.re.to_int() {
        Approximation::Exact(k) => Ok(k),
        _ => Err(Fail::NoValue("Σ の範囲が整数になりません".into())),
    }
}

/// 点 a + y（y は a からのずれ）を、ずれ y に比べて $2^{-p-8}$ の誤差で作る。a に近い点（端の特異点・極限の行き先のそば）で、
/// a との差が丸めで消えないように、a と y の大きさの差の分だけ精度を上げる。点と、その精度を返す。精度が `max_prec` を超えたら None
fn near_add(a: &F, y: &F, p: usize, max_prec: usize) -> Option<(F, usize)> {
    let top = |x: &F| ball::mag_of(x).log2().ceil() as i64;
    if y.repr().significand().is_zero() {
        return Some((a.clone().with_precision(p).value(), p));
    }
    let gap = if a.repr().significand().is_zero() { 0 } else { (top(a) - top(y)).max(0) as usize };
    let q = p + gap + 8;
    if q > max_prec {
        return None;
    }
    Some((a.clone().with_precision(q).value() + y.clone().with_precision(q).value(), q))
}

/// 点 x（精度 q）での値。
///
/// q が作業の精度 p より大きい（端のそばの点）ときは、まず x を p ビットに丸めて、丸めの誤差を半径に入れたボールで計算し、
/// 値の相対の半径が $2^{-	ext{bits}-16}$ 以下ならそれを使う（端で特異でない中身は、端のそばでも高い精度が要らない）。
/// だめなら精度 q の x で計算する。丸めの誤差で値が出なければ（$e^x - 1$ の x が 0 のそばなど）、精度を 2 倍にしてやり直す（`max_prec` まで）
fn value_at(f: &dyn Fn(&Ball) -> Result<Ball, Fail>, x: F, q: usize, p: usize, bits: usize, max_prec: usize) -> Result<Ball, Fail> {
    if q > p + 64 {
        let xr = x.clone().with_precision(p).value();
        let xb = Ball::real(xr.clone(), ball::mag_of(&xr).mul(Mag::pow2(1 - p as i64)), p);
        match f(&xb) {
            Ok(v) if !v.mag().is_zero() && small_enough(v.rad, bits + 16, v.mag()) => return Ok(v),
            Err(Fail::TimeUp) => return Err(Fail::TimeUp),
            _ => {}
        }
    }
    let mut q = q;
    loop {
        let xb = Ball::exact_real(x.clone().with_precision(q).value(), q);
        match f(&xb) {
            Err(Fail::NoValue(_)) if q < max_prec => q = (2 * q).min(max_prec),
            r => return r,
        }
    }
}

/// 仕事の量: 式の節の数 × 精度の 2 乗に比べた重み（EX5 の予算と同じ単位。ネイティブで 1 秒に約 500 万）
pub(super) fn cost(size: usize, p: usize) -> u64 {
    let w = (p as u64 * p as u64) / 4096;
    size as u64 * w.max(1) / 2 + 1
}

/// 点 $(h_i, v_i)$ を通る多項式の $h = 0$ での値の表（Neville）。`table[k][i]` は点 $i..=i+k$ を通る $k$ 次式の値
pub(super) fn neville_table(h: &[Ball], v: &[Ball], budget: &Budget) -> Result<Vec<Vec<Ball>>, Fail> {
    let n = h.len();
    let mut table = vec![v.to_vec()];
    for k in 1..n {
        let prev = &table[k - 1];
        let mut row = Vec::with_capacity(n - k);
        for i in 0..n - k {
            // P = (h_{i+k} P_i − h_i P_{i+1}) / (h_{i+k} − h_i)
            let num = sub(&ball::mul(&h[i + k], &prev[i]), &ball::mul(&h[i], &prev[i + 1]));
            let den = sub(&h[i + k], &h[i]);
            row.push(ball::mul(&num, &ball::inv(&den)?));
        }
        budget.charge(cost(4 * (n - k), v[0].prec()))?;
        table.push(row);
    }
    Ok(table)
}

// ---------------------------------------------------------------- 積分

#[derive(Clone)]
enum Range {
    /// [a, b]（r = (b − a)/2）。tanh-sinh: $x = \frac{a+b}{2} + r\tanh(\frac\pi2\sinh t)$
    Finite { a: F, b: F, r: Ball },
    /// [a, ∞)。exp-sinh: $x = a + e^{\frac\pi2\sinh t}$
    Right(F),
    /// (−∞, b]
    Left(F),
    /// (−∞, ∞)。sinh-sinh: $x = \sinh(\frac\pi2\sinh t)$
    Whole,
    /// [a, ∞) で指数のように減る中身: $x = a + e^{t - e^{-t}}$（exp-sinh より点がずっと少なくて済む）
    RightExp(F),
    /// (−∞, b] で指数のように減る中身
    LeftExp(F),
    /// (−∞, ∞) で指数のように減る中身: $x = \sinh t$
    WholeSinh,
}

impl Range {
    /// 指数のように減る中身の形なら、代わりに試す形（exp-sinh・sinh-sinh）
    fn fallback(&self) -> Option<Range> {
        match self {
            Range::RightExp(a) => Some(Range::Right(a.clone())),
            Range::LeftExp(b) => Some(Range::Left(b.clone())),
            Range::WholeSinh => Some(Range::Whole),
            _ => None,
        }
    }
}

/// 二重指数型の点 (x, x の精度) と重み（刻みを掛ける前）。点が端に近すぎて作れなければ None。
/// `t` = |t|、`et` = $e^{|t|}$、`k` は t の符号（0 なら t = 0）
fn node(range: &Range, k: i64, t: &Ball, et: &Ball, p: usize, half_pi: &Ball) -> Result<Option<((F, usize), Ball)>, Fail> {
    let max_prec = 8 * p;
    let half = rat_ball(1, 2, p);
    let (t, et, iet) = {
        let inv = ball::inv(et)?;
        if k >= 0 { (t.clone(), et.clone(), inv) } else { (ball::neg(t), inv, et.clone()) }
    };
    // s = π/2 sinh t、cs = π/2 cosh t
    let s_cs = || (ball::mul(half_pi, &ball::mul(&sub(&et, &iet), &half)), ball::mul(half_pi, &ball::mul(&ball::add(&et, &iet), &half)));
    Ok(match range {
        Range::Finite { a, b, r } => {
            let (s, cs) = s_cs();
            if k == 0 {
                let Some((m, q)) = near_add(a, b, p, max_prec) else { return Ok(None) };
                let m = m * dyadic(1, 1, 2);
                return Ok(Some(((m, q), ball::mul(&cs, r))));
            }
            // 端からの距離 d = 1 − tanh|s| = 2q/(1+q)、重み sech² s = 4q/(1+q)²（q = e^{−2|s|}）
            let abs_s = if k > 0 { s } else { ball::neg(&s) };
            let q = ball::exp(&ball::neg(&ball::add(&abs_s, &abs_s)))?;
            let oq = ball::add(&one(p), &q);
            let d = ball::mul(&ball::add(&q, &q), &ball::inv(&oq)?);
            let sech2 = ball::mul(&ball::mul(&q, &rat_ball(4, 1, p)), &ball::inv(&ball::mul(&oq, &oq))?);
            let rd = &r.re * &d.re;
            let x = if k > 0 { near_add(b, &-rd, p, max_prec) } else { near_add(a, &rd, p, max_prec) };
            x.map(|x| (x, ball::mul(&ball::mul(&cs, &sech2), r)))
        }
        Range::Right(a) | Range::Left(a) => {
            let (s, cs) = s_cs();
            let e = ball::exp(&s)?;
            let y = if matches!(range, Range::Right(_)) { e.re.clone() } else { -e.re.clone() };
            near_add(a, &y, p, max_prec).map(|x| (x, ball::mul(&cs, &e)))
        }
        Range::Whole => {
            let (s, cs) = s_cs();
            let e = ball::exp(&s)?;
            let ie = ball::inv(&e)?;
            let x = ball::mul(&sub(&e, &ie), &half);
            let ch = ball::mul(&ball::add(&e, &ie), &half);
            Some(((x.re, p), ball::mul(&cs, &ch)))
        }
        Range::RightExp(a) | Range::LeftExp(a) => {
            // x = a ± e^u、u = t − e^{−t}、重み e^u (1 + e^{−t})
            let eu = ball::exp(&sub(&t, &iet))?;
            let w = ball::mul(&eu, &ball::add(&one(p), &iet));
            let y = if matches!(range, Range::RightExp(_)) { eu.re.clone() } else { -eu.re.clone() };
            near_add(a, &y, p, max_prec).map(|x| (x, w))
        }
        Range::WholeSinh => {
            let x = ball::mul(&sub(&et, &iet), &half);
            let ch = ball::mul(&ball::add(&et, &iet), &half);
            Some(((x.re, p), ch))
        }
    })
}

/// 定積分 $\int_a^b f(x)\,dx$（二重指数型）。`bits` は目標の精度。返すボールの半径は誤差の見積もり。
/// `f` は点のボールの精度（`x.prec()`）で値を出す
pub fn integral(f: &dyn Fn(&Ball) -> Result<Ball, Fail>, a: &End, b: &End, bits: usize, budget: &Budget) -> Result<Ball, Fail> {
    let p = bits + 48;
    let real_center = |e: &Ball| -> Result<(F, Mag), Fail> {
        let r = as_real(e).ok_or_else(|| Fail::Unsupported("積分の端が実数ではありません".into()))?;
        Ok((r.re.clone(), r.rad))
    };
    let mut end_rad = Mag::ZERO;
    let (range, flip) = match (a, b) {
        (End::Finite(a), End::Finite(b)) => {
            let ((ac, ra), (bc, rb)) = (real_center(a)?, real_center(b)?);
            end_rad = ra.add(rb);
            // r = (b − a)/2 を作業の精度に丸める（端の高い精度がすべての点の計算に移らないように）
            let rc = ((&bc - &ac) * dyadic(1, 1, 2)).with_precision(p).value();
            let r = Ball::real(rc.clone(), ball::mag_of(&rc).mul(Mag::pow2(2 - p as i64)), p);
            (Range::Finite { a: ac, b: bc, r }, false)
        }
        (End::Finite(a), End::PlusInf) | (End::PlusInf, End::Finite(a)) => {
            let (ac, ra) = real_center(a)?;
            end_rad = ra;
            (Range::RightExp(ac), matches!(b, End::Finite(_)))
        }
        (End::MinusInf, End::Finite(b)) | (End::Finite(b), End::MinusInf) => {
            let (bc, rb) = real_center(b)?;
            end_rad = rb;
            (Range::LeftExp(bc), matches!(a, End::Finite(_)))
        }
        (End::MinusInf, End::PlusInf) => (Range::WholeSinh, false),
        (End::PlusInf, End::MinusInf) => (Range::WholeSinh, true),
        _ => return Err(Fail::Unsupported("両端が同じ向きの ∞ です".into())),
    };
    // 無限区間は、まず指数のように減る中身の形で、端で値が減らなければ exp-sinh・sinh-sinh で
    let out = match de_sum(f, &range, end_rad, bits, p, budget) {
        Err(Fail::NotConverged(m)) => match range.fallback() {
            Some(r) => de_sum(f, &r, end_rad, bits, p, budget),
            None => Err(Fail::NotConverged(m)),
        },
        r => r,
    }?;
    Ok(if flip { ball::neg(&out) } else { out })
}

/// 刻みの最も細かい段（$h = 2^{-\text{MAX\_LEVEL}}$）
const MAX_LEVEL: usize = 9;

/// 二重指数型の和。刻みを半分にして 2 回の値の差で誤差を見積もる
fn de_sum(f: &dyn Fn(&Ball) -> Result<Ball, Fail>, range: &Range, end_rad: Mag, bits: usize, p: usize, budget: &Budget) -> Result<Ball, Fail> {
    let half_pi = ball::mul(&ball::eval(&Term::Atom(Atom::Pi), p)?, &rat_ball(1, 2, p));
    let max_f = Cell::new(Mag::ZERO);
    let sum_abs = Cell::new(Mag::ZERO);
    let sum_rad = Cell::new(Mag::ZERO);
    // 0 でない値の標本があったか（全部が、小さすぎて値を持てない e^{−10^{13}} のような 0 なら、和は決まらない）
    let seen = Cell::new(false);
    // 点の値と重みの積。点が端に近すぎて作れない・値が出ないときは None。k は t の符号、t = |t|、et = e^{|t|}
    let term = |k: i64, t: &Ball, et: &Ball| -> Result<Option<Ball>, Fail> {
        let Some(((x, q), w)) = node(range, k, t, et, p, &half_pi)? else { return Ok(None) };
        budget.charge(cost(24, p))?;
        let v = match value_at(f, x, q, p, bits, 8 * p) {
            Ok(v) => v,
            Err(Fail::NoValue(_)) => return Ok(None),
            Err(e) => return Err(e),
        };
        max_f.set(mag_max(max_f.get(), v.abs_upper()));
        let tv = ball::mul(&v, &w);
        sum_abs.set(sum_abs.get().add(tv.abs_upper()));
        sum_rad.set(sum_rad.get().add(tv.rad));
        if !tv.mag().is_zero() {
            seen.set(true);
        }
        Ok(Some(tv))
    };
    let no_point = || Fail::NotConverged("積分の端に近すぎる点まで値が減りません".into());
    // 刻み 1: 0 から外へ、項が目標より十分小さくなるまで（二重指数で減るので、そこから先は無視できる）。
    // 小さい項が 2 つ続くか、小さい項の次の点が端に近すぎて作れない（その先の項は二重指数でもっと小さい）まで。
    // 細かい刻みでは、小さい項の 1 つ目（kcut）より外の点は計算しない（その分は打ち切りの誤差 tail に入れる）
    let e1 = ball::exp(&one(p))?;
    let center = term(0, &Ball::exact_real(dyadic(0, 0, p), p), &one(p))?.ok_or_else(no_point)?;
    let mut total = center.clone();
    let mut level0: Vec<(usize, i64, Ball)> = Vec::new();
    let mut kcut = [0i64; 2];
    let mut tail = Mag::ZERO;
    for (di, dir) in [1i64, -1].into_iter().enumerate() {
        let mut small = 0;
        let mut k = 1;
        let mut et = e1.clone();
        loop {
            if k > 7 {
                // 最後の点がもう小さければ、その先は二重指数でもっと小さい（$x^{100}e^{-x}$ は 7 番目で初めて小さくなる）
                if small >= 1 {
                    kcut[di] = k - 1;
                    break;
                }
                return Err(Fail::NotConverged("積分の端で値が減りません".into()));
            }
            if k > 1 {
                et = ball::mul(&et, &e1);
            }
            let Some(v) = term(dir, &Ball::exact_real(dyadic(k, 0, p), p), &et)? else {
                if small >= 1 {
                    kcut[di] = k - 1;
                    break;
                }
                return Err(no_point());
            };
            total = ball::add(&total, &v);
            level0.push((di, k, v.clone()));
            if small_enough(v.abs_upper(), bits + 24, scale_seen(&total, sum_abs.get(), sum_rad.get())) {
                small += 1;
                tail = tail.add(v.abs_upper());
            } else {
                small = 0;
                tail = Mag::ZERO;
            }
            if small >= 2 {
                kcut[di] = k - 1;
                break;
            }
            k += 1;
        }
    }
    // 刻み 1 の和から、kcut より外の点を除く（細かい刻みの和と同じ点の集まりにする）
    let mut prev: Option<Ball> = None;
    let mut prev_e: Option<Mag> = None;
    let mut level_sum = center;
    for (di, k, v) in &level0 {
        if *k <= kcut[*di] {
            level_sum = ball::add(&level_sum, v);
        }
    }
    if !seen.get() && !sum_rad.get().is_zero() && !Mag::pow2(-2000).lt(&sum_rad.get()) {
        return Err(Fail::NotConverged("中身の値がどこでも小さすぎて、0 と区別できません".into()));
    }
    for level in 0..=MAX_LEVEL {
        if level >= 1 {
            let first = ball::exp(&Ball::exact_real(dyadic(1, level, p), p))?;
            let step = ball::mul(&first, &first);
            for (di, dir) in [1i64, -1].into_iter().enumerate() {
                let n = kcut[di] << level;
                let mut et = first.clone();
                for j in (1..n).step_by(2) {
                    if j > 1 {
                        et = ball::mul(&et, &step);
                    }
                    let v = term(dir, &Ball::exact_real(dyadic(j, level, p), p), &et)?.ok_or_else(no_point)?;
                    level_sum = ball::add(&level_sum, &v);
                }
            }
        }
        let s = ball::mul(&level_sum, &Ball::exact_real(dyadic(1, level, p), p));
        if let Some(prev) = &prev {
            let e = sub(&s, prev).mag();
            let h = Mag::pow2(-(level as i64));
            let scale = scale_seen(&s, sum_abs.get().mul(h), sum_rad.get().mul(h));
            if let Some(pe) = prev_e {
                if level >= 2 && small_enough(e, bits, scale) && small_enough(pe, bits / 3, scale) {
                    // 誤差: 前の刻みとの差 × 2 ＋ 打ち切った端の分 × 2 ＋ 点を丸めた分 ＋ 端の値の半径の分
                    let floor = sum_abs.get().mul(h).mul(Mag::pow2(8 - p as i64));
                    let rad = s.rad.add(e.scale(2.0)).add(tail.scale(2.0)).add(floor).add(end_rad.mul(max_f.get()));
                    return Ok(Ball::new(s.re.clone(), s.im.clone(), rad, p));
                }
                // 二重指数型は刻みを半分にするたびに合う桁がおよそ倍になる。中身に角（|x − 1|）などがあって、
                // 合う桁の増え方のままでは MAX_LEVEL までに目標に届かないなら、そこで諦める（予算を使い切らない）
                let digits = |m: Mag| scale.log2() - m.log2();
                let (d, dp) = (digits(e), digits(pe));
                if level >= 4 && d.is_finite() && dp > 0.0 && d < bits as f64 {
                    let ratio = d / dp;
                    let need = if ratio > 1.05 { ((bits as f64 / d).ln() / ratio.ln()).ceil() as usize } else { usize::MAX };
                    if level.saturating_add(need) > MAX_LEVEL {
                        return Err(Fail::NotConverged("積分の刻みを細かくしても値が定まりません（合う桁の増え方が遅い）".into()));
                    }
                }
            }
            prev_e = Some(e);
        }
        prev = Some(s);
    }
    Err(Fail::NotConverged("積分の刻みを細かくしても値が定まりません".into()))
}

// ---------------------------------------------------------------- ∞ までの和

/// 部分和の外挿の点（N = 60 から 60 個）
const RICH_N: usize = 60;
const RICH_M: usize = 60;

/// $\sum_{k \ge \text{from}} t(k)$。`t(k, p)` は精度 `p` で項の値を出す。返すボールの半径は誤差の見積もり
pub fn series(t: &dyn Fn(&Int, usize) -> Result<Ball, Fail>, from: &Int, bits: usize, budget: &Budget) -> Result<Ball, Fail> {
    let p = bits + 48;
    let mut terms: Vec<Ball> = Vec::new();
    let get = |terms: &mut Vec<Ball>, j: usize| -> Result<Ball, Fail> {
        while terms.len() <= j {
            let k = from + Int::from(terms.len());
            terms.push(t(&k, p)?);
        }
        Ok(terms[j].clone())
    };
    // 1. 等比より速く減る
    match ratio_sum(&mut terms, &get, bits) {
        Ok(b) => return Ok(b),
        Err(Fail::NotConverged(_)) => {}
        Err(e) => return Err(e),
    }
    // 2. 交代級数
    let n1 = ((bits + 24) as f64 / 2.54).ceil() as usize + 2;
    for j in 0..n1 {
        get(&mut terms, j)?;
    }
    let signs: Vec<Option<i32>> = terms[..n1].iter().map(real_sign).collect();
    if signs.iter().all(Option::is_some) && signs.windows(2).all(|w| w[0] != w[1]) {
        return cvz_sum(&terms[..n1], bits, budget);
    }
    // 3. 同じ符号でゆっくり減る: 部分和の外挿（外挿で 2^{182} 倍ほど丸めの誤差が増えるので、精度を上げて項を計算し直す）
    let ph = bits + 240;
    let count = RICH_N + RICH_M;
    let mut hi = Vec::with_capacity(count);
    for j in 0..count {
        let k = from + Int::from(j);
        hi.push(as_real(&t(&k, ph)?).ok_or_else(|| Fail::NotConverged("項が実数ではありません".into()))?);
    }
    let s0 = real_sign(&hi[20]);
    if s0.is_none() || hi[20..].iter().any(|x| real_sign(x) != s0) {
        return Err(Fail::NotConverged("項の符号が決まりません（交代級数でも、同じ符号でもありません）".into()));
    }
    let mut partial = Vec::with_capacity(RICH_M + 1);
    let mut acc = Ball::exact_real(ball::fl_int(&Int::ZERO, ph), ph);
    for (j, x) in hi.iter().enumerate() {
        acc = ball::add(&acc, x);
        // 項の数 n = j + 1
        if j + 1 >= RICH_N {
            partial.push(acc.clone());
        }
    }
    let h: Vec<Ball> = (0..=RICH_M).map(|i| rat_ball(1, (RICH_N + i) as u64, ph)).collect();
    let v = &partial[..=RICH_M];
    let table = neville_table(&h, v, budget)?;
    // 部分和が全部とても小さいのは、項の山（$e^{-(n-1000)^2}$）が先にあるとき（[`scale_seen`]）
    let top = v.iter().fold(Mag::ZERO, |m, x| mag_max(m, x.mag()));
    let b = extrapolated(&table, bits, "部分和の外挿")?;
    if !small_enough(b.rad, bits, scale_seen(&b, top, v[RICH_M].rad)) {
        return Err(Fail::NotConverged("項がどれもとても小さく、0 と区別できません".into()));
    }
    Ok(b)
}

/// Neville の表の最後の 3 つの次数（点を後ろから 1 つずつ減らしたもの）で値と誤差の見積もりを作る
fn extrapolated(table: &[Vec<Ball>], bits: usize, what: &str) -> Result<Ball, Fail> {
    let m = table.len() - 1;
    let (a, b, c) = (&table[m][0], &table[m - 1][0], &table[m - 2][0]);
    let e = mag_max(sub(a, b).mag(), sub(b, c).mag()).scale(2.0);
    let rad = a.rad.add(e);
    if !small_enough(rad, bits, scale_of(a)) {
        return Err(Fail::NotConverged(format!("{what}が定まりません")));
    }
    Ok(Ball::new(a.re.clone(), a.im.clone(), rad, a.prec()))
}

/// 項が等比より速く減るなら、そのまま足して、項の比で残りを押さえる
fn ratio_sum(terms: &mut Vec<Ball>, get: &dyn Fn(&mut Vec<Ball>, usize) -> Result<Ball, Fail>, bits: usize) -> Result<Ball, Fail> {
    const W: usize = 10;
    let mut s = get(terms, 0)?;
    // 項の比が下がり続けている（1000ⁿ/n! の 1000/n）なら、比が 1 を割るまで待つ。前に見たときの比（log2）
    let mut before = f64::INFINITY;
    for j in 1..4000 {
        let x = get(terms, j)?;
        s = ball::add(&s, &x);
        if j + 1 < W + 2 {
            continue;
        }
        // 窓の中の項の大きさ（log2）。0 でない項どうしの比の最大を r とする
        let win = &terms[j + 1 - W..=j];
        let mut logs: Vec<(usize, f64)> = Vec::new();
        for (i, y) in win.iter().enumerate() {
            let m = y.mag();
            if m.is_zero() {
                continue;
            }
            if !y.rad.lt(&m.scale(0.25)) {
                return Err(Fail::NotConverged("項が丸めの誤差に埋もれています".into()));
            }
            logs.push((i, m.log2()));
        }
        if logs.len() < 5 {
            return Err(Fail::NotConverged("0 の項が多すぎます".into()));
        }
        let slope = logs.windows(2).map(|w| (w[1].1 - w[0].1) / (w[1].0 - w[0].0) as f64).fold(f64::NEG_INFINITY, f64::max);
        let limit = 0.9f64.log2();
        if slope > limit {
            if j >= 40 && j % 40 == 0 {
                // 残りの項の数で limit まで下がる速さか（べきで減る項・等比の項は、比が下がらない）
                let falls = before - slope;
                if !(before.is_infinite() || falls * (4000 - j) as f64 / 40.0 > slope - limit) || (before.is_infinite() && slope <= 0.0) {
                    return Err(Fail::NotConverged("項が等比より速く減りません".into()));
                }
                before = slope;
            }
            continue;
        }
        // 残り ≤ |最後の 0 でない項| r^{(j − i)} / (1 − r) の 4 倍
        let r = 2f64.powf(slope);
        let (li, _) = *logs.last().unwrap();
        let last = win[li].abs_upper();
        let tail = last.scale(r.powi((W - 1 - li) as i32 + 1) / (1.0 - r) * 4.0);
        if small_enough(tail, bits + 4, scale_seen(&s, s.mag(), s.rad)) {
            let p = s.prec();
            return Ok(Ball::new(s.re.clone(), s.im.clone(), s.rad.add(tail), p));
        }
    }
    Err(Fail::NotConverged("項が多すぎます".into()))
}

/// 交代級数 $\sum (-1)^k a_k$ の Cohen–Rodriguez Villegas–Zagier の加速（アルゴリズム 1）。
/// 2 つの深さ（n と n − 8）の差 × 2 を誤差とする。$a_k \to 0$ も外挿で確かめる（$\sum(-1)^k$ のような発散に値を出さない）
fn cvz_sum(terms: &[Ball], bits: usize, budget: &Budget) -> Result<Ball, Fail> {
    let n1 = terms.len();
    let p = terms[0].prec();
    let a: Vec<Ball> = terms.iter().enumerate().map(|(k, x)| if k % 2 == 0 { as_real(x).unwrap() } else { ball::neg(&as_real(x).unwrap()) }).collect();
    // a_k → 0: 後ろ半分を 1/(k+1) の多項式とみなして k → ∞ へ外挿した値が、|a| の最大の 2^{−40} 以下
    let half = n1 / 2;
    let h: Vec<Ball> = (half..n1).map(|k| rat_ball(1, k as u64 + 1, p)).collect();
    let table = neville_table(&h, &a[half..], budget)?;
    let m = table.len() - 1;
    let lim = &table[m][0];
    let lim2 = &table[m - 1][0];
    let amax = a.iter().fold(Mag::ZERO, |acc, x| mag_max(acc, x.mag()));
    let bound = lim.abs_upper().add(sub(lim, lim2).mag());
    if amax.mul(Mag::pow2(-40)).lt(&bound) {
        return Err(Fail::NotConverged("交代級数の項が 0 に近づきません".into()));
    }
    let run = |n: usize| -> Result<Ball, Fail> {
        // d = ((3+√8)^n + (3+√8)^{−n})/2, b = −1, c = −d, s = 0
        let r8 = ball::eval(&Term::Pow(Box::new(Term::int(8)), Box::new(Term::rat(1, 2))), p)?;
        let base = ball::add(&rat_ball(3, 1, p), &r8);
        let dn = ball::powi(&base, n as i64)?;
        let d = ball::mul(&ball::add(&dn, &ball::inv(&dn)?), &rat_ball(1, 2, p));
        let mut b = rat_ball(-1, 1, p);
        let mut c = ball::neg(&d);
        let mut s = Ball::exact_real(ball::fl_int(&Int::ZERO, p), p);
        for (k, ak) in a.iter().enumerate().take(n) {
            c = sub(&b, &c);
            s = ball::add(&s, &ball::mul(&c, ak));
            // b = (k+n)(k−n) b / ((k+½)(k+1)) = 2(k+n)(k−n) b / ((2k+1)(k+1))
            let (k, n) = (k as i64, n as i64);
            let num = 2 * (k + n) * (k - n);
            let den = ((2 * k + 1) * (k + 1)) as u64;
            b = ball::mul(&b, &rat_ball(num, den, p));
        }
        budget.charge(cost(6 * n, p))?;
        Ok(ball::mul(&s, &ball::inv(&d)?))
    };
    let s1 = run(n1)?;
    let s2 = run(n1 - 8)?;
    let e = sub(&s1, &s2).mag().scale(2.0);
    let rad = s1.rad.add(e);
    if !small_enough(rad, bits, scale_of(&s1)) {
        return Err(Fail::NotConverged("交代級数の加速が定まりません".into()));
    }
    Ok(Ball::new(s1.re.clone(), s1.im.clone(), rad, p))
}

// ---------------------------------------------------------------- 極限

/// 等間隔の外挿（n = 60〜120）の点
const LIN_N: usize = 60;
const LIN_M: usize = 60;
/// 2^{−j} で近づけるときの j の上限
const GEO_J: usize = 24;

#[derive(Clone, Copy, Debug)]
enum Sampling {
    /// $h = \frac1n$（$n = 60〜120$）。外挿で丸めの誤差が $2^{182}$ 倍ほど増えるので精度を上げる
    Linear,
    /// $h = 2^{-j}$（$j = 1〜24$）。後ろの点ほど行き先に近い
    Geometric,
}

/// 極限 $\lim f(x)$。`to` が有限なら `side`（1: 右から、−1: 左から、0: 両側。両側は左右が一致するときだけ）。
/// `sequence` なら変数は整数（数列の極限。行き先は +∞）。返すボールの半径は誤差の見積もり
pub fn limit(f: &dyn Fn(&Ball) -> Result<Ball, Fail>, to: &End, side: i32, sequence: bool, bits: usize, budget: &Budget) -> Result<Ball, Fail> {
    // 試す順: 数列は等間隔（値が安い）、関数は 2^{−j}（点が少ない）から。だめならもう一方
    let order = if sequence { [Sampling::Linear, Sampling::Geometric] } else { [Sampling::Geometric, Sampling::Linear] };
    let attempt = |a: Option<&F>, s: i32| -> Result<Ball, Fail> {
        let mut last = Fail::NotConverged("極限が定まりません".into());
        for samp in order {
            match approach(f, a, s, sequence, samp, bits, budget).and_then(|b| {
                if matches!(samp, Sampling::Geometric) && !CHECKED.with(Cell::get) {
                    off_powers(f, a, s, sequence, &b, budget)?;
                }
                Ok(b)
            }) {
                Ok(b) => return Ok(b),
                Err(Fail::TimeUp) => return Err(Fail::TimeUp),
                Err(e) => last = e,
            }
        }
        Err(last)
    };
    match to {
        End::Finite(a) => {
            if sequence {
                return Err(Fail::Unsupported("数列の極限は +∞ への極限だけです".into()));
            }
            let a = as_real(a).ok_or_else(|| Fail::Unsupported("極限の値が実数ではありません".into()))?;
            if side != 0 {
                return attempt(Some(&a.re), side.signum());
            }
            let r = attempt(Some(&a.re), 1)?;
            let l = attempt(Some(&a.re), -1)?;
            let d = sub(&r, &l);
            if d.mag().lt(&d.rad) || d.mag().is_zero() {
                let rad = r.rad.add(l.rad).add(d.mag());
                return Ok(Ball::new(r.re.clone(), r.im.clone(), rad, r.prec()));
            }
            Err(Fail::NotConverged("左右の極限が違います".into()))
        }
        End::PlusInf => attempt(None, 1),
        End::MinusInf => {
            if sequence {
                return Err(Fail::Unsupported("数列の極限は +∞ への極限だけです".into()));
            }
            attempt(None, -1)
        }
    }
}

thread_local! {
    /// [`off_powers`] の確かめを飛ばすか（[`evaluate_again`]）
    static CHECKED: Cell<bool> = const { Cell::new(false) };
}

/// [`evaluate_full`] の、同じ問題が少ない桁で確かめてある版（推定の 100 桁の計算）。極限の [`off_powers`] の確かめを繰り返さない
/// （1 問の予算を使い切らないため。呼び出し側が、少ない桁の値と一致することを見る）
pub fn evaluate_again(source: &str, params: &Params, digits: u32, budget: &Budget) -> Result<HiValue, Fail> {
    CHECKED.with(|c| c.set(true));
    let r = evaluate_full(source, params, digits, budget);
    CHECKED.with(|c| c.set(false));
    r
}

/// $2^{-j}$ の列（[`Sampling::Geometric`]）で出た値 `v` を、その列の外の点でも確かめる。2 のべきだけを見ると、
/// 偶奇・3 で割った余りの周期（$(-1)^n$・$\cos\frac{2\pi n}{3}$）と、$\log_2 x$ の周期（$\sin(2\pi\log_2 x)$）がどれも「一定の値」に見える。
///
/// - 続いた 24 個の添字（関数なら 1 オクターブの中の 12 点）を、手前と奥の 2 か所で見る。`v` からの離れ方が、奥で手前の半分より縮んでいなければ値にしない
/// - ゆっくり縮む項に隠れた小さい振動のために、別の列（$2^j + 1$・$3\cdot2^j + 2$・$3\cdot2^j + 3$。関数なら別の倍率）でも低い精度で外挿し、
///   値が出て `v` と違えば値にしない（余りごとに係数の違う $e^{\cos(2\pi n/3)/n}$ は外挿できないことがあるので、出なければ上の縮み方だけで見る）
fn off_powers(f: &dyn Fn(&Ball) -> Result<Ball, Fail>, a: Option<&F>, s: i32, sequence: bool, v: &Ball, budget: &Budget) -> Result<(), Fail> {
    const BITS: usize = 80;
    let differs = || Fail::NotConverged("2 のべきの点だけで値がそろいます（振動）".into());
    let p = BITS + 3 * GEO_J + 64;
    let scale = scale_of(v);
    let sign = |x: F| if s < 0 { -x } else { x };
    // 点 (2^j の i 番目のずれ) の値の、v からの離れ方
    let off = |j: usize, i: usize, p: usize| -> Result<Mag, Fail> {
        let (x, q) = if sequence {
            (ball::fl_int(&Int::from((1i64 << j) + i as i64 + 1), p), p)
        } else {
            let c = F::try_from(C * (1.0 + 0.0793 * (i as f64 + 1.0))).unwrap().with_precision(p).value();
            match a {
                None => (sign(c * dyadic(1 << j, 0, p)), p),
                Some(a) => near_add(a, &sign(c * dyadic(1, j, p)), p, 8 * p).ok_or_else(|| Fail::NoValue("点を作れません".into()))?,
            }
        };
        let y = value_at(f, x, q, q, BITS, 4 * p)?;
        Ok(sub(&y, v).abs_upper())
    };
    let count = if sequence { 24 } else { 12 };
    let widest = |j: usize| -> Result<Mag, Fail> {
        let mut m = Mag::ZERO;
        for i in 0..count {
            let mut d = off(j, i, p)?;
            // 桁落ちで離れ方が決まらなければ精度を上げる（$\frac{\sin x - x}{x^3}$ の 0 のそば）
            for up in [2, 4] {
                if small_enough(d, BITS / 2, scale) {
                    break;
                }
                let e = off(j, i, up * p)?;
                let settled = !e.lt(&d.scale(0.5));
                d = e;
                if settled {
                    break;
                }
            }
            m = mag_max(m, d);
        }
        Ok(m)
    };
    // 奥の点で値が出ない（定義域・項の数の上限）なら、出る所まで手前へ
    let mut last = Fail::NotConverged("極限が定まりません".into());
    let mut ends = None;
    for (near, far) in [(8, 22), (6, 16), (4, 9)] {
        match widest(near).and_then(|n| Ok((n, widest(far)?))) {
            Ok(e) => {
                ends = Some(e);
                break;
            }
            Err(Fail::TimeUp) => return Err(Fail::TimeUp),
            Err(e) => last = e,
        }
    }
    let (near, far) = ends.ok_or(last)?;
    if !small_enough(far, BITS - 8, scale) && !far.lt(&near.scale(0.5)) {
        return Err(differs());
    }
    let others: &[(f64, i64)] = if sequence { &[(1.0, 1), (3.0, 2), (3.0, 3)] } else { &[(1.37, 0)] };
    for &(c, r) in others {
        match geometric(f, a, s, sequence, (c, r), BITS, budget) {
            Ok(w) => {
                let d = sub(&w, v);
                if !small_enough(d.mag(), BITS - 8, scale) && d.rad.add(v.rad).scale(4.0).lt(&d.mag()) {
                    return Err(differs());
                }
            }
            Err(Fail::TimeUp) => return Err(Fail::TimeUp),
            Err(_) => {}
        }
    }
    Ok(())
}

/// [`approach`] の $2^{-j}$ の列を、倍率と添字のずれ `shift` = (c, r) を変えて（関数なら $C c 2^j$、数列なら $c 2^j + r$）
fn geometric(f: &dyn Fn(&Ball) -> Result<Ball, Fail>, a: Option<&F>, s: i32, sequence: bool, shift: (f64, i64), bits: usize, budget: &Budget) -> Result<Ball, Fail> {
    approach_shifted(f, a, s, sequence, Sampling::Geometric, shift, bits, budget)
}

/// 点の列で近づけて、$h \to 0$ へ外挿する。`a` が Some なら有限の点 a へ向き `s` から（$x = a + s h$）、
/// None なら $s \cdot \infty$ へ（$x = s C / h$。数列なら $x = 1/h$ の整数）
fn approach(f: &dyn Fn(&Ball) -> Result<Ball, Fail>, a: Option<&F>, s: i32, sequence: bool, samp: Sampling, bits: usize, budget: &Budget) -> Result<Ball, Fail> {
    approach_shifted(f, a, s, sequence, samp, (1.0, 0), bits, budget)
}

/// [`approach`] の、$2^{-j}$ の列の倍率と添字のずれを決めた版（[`geometric`]。ほかの列では使わない）
#[allow(clippy::too_many_arguments)]
fn approach_shifted(
    f: &dyn Fn(&Ball) -> Result<Ball, Fail>, a: Option<&F>, s: i32, sequence: bool, samp: Sampling, shift: (f64, i64), bits: usize, budget: &Budget,
) -> Result<Ball, Fail> {
    let p = match samp {
        Sampling::Linear => bits + 240,
        Sampling::Geometric => bits + 3 * GEO_J + 64,
    };
    let c = F::try_from(C * shift.0).unwrap().with_precision(p).value();
    let sign = |x: F| if s < 0 { -x } else { x };
    let count = match samp {
        Sampling::Linear => LIN_M + 1,
        Sampling::Geometric => GEO_J,
    };
    let mut hs = Vec::with_capacity(count);
    let mut vs = Vec::with_capacity(count);
    for i in 0..count {
        // h（外挿の変数）と x（関数に入れる点）とその精度
        let (h, x, q) = match (samp, a) {
            (Sampling::Linear, None) => {
                let n = (LIN_N + i) as i64;
                let x = if sequence { ball::fl_int(&Int::from(n), p) } else { sign(&c * ball::fl_int(&Int::from(n), p)) };
                (rat_ball(1, n as u64, p), x, p)
            }
            (Sampling::Linear, Some(a)) => {
                let n = (LIN_N + i) as i64;
                let hc = (&c / ball::fl_int(&Int::from(n), p)).with_precision(p).value();
                let Some((x, q)) = near_add(a, &sign(hc.clone()), p, 8 * p) else { return Err(Fail::NoValue("点を作れません".into())) };
                (Ball::exact_real(hc, p), x, q)
            }
            (Sampling::Geometric, None) => {
                let j = i + 1;
                let x = if sequence { ball::fl_int(&Int::from(shift.0 as i64 * (1i64 << j) + shift.1), p) } else { sign(&c * dyadic(1 << j, 0, p)) };
                (Ball::exact_real(dyadic(1, j, p), p), x, p)
            }
            (Sampling::Geometric, Some(a)) => {
                let j = i + 1;
                let hc = &c * dyadic(1, j, p);
                let Some((x, q)) = near_add(a, &sign(hc.clone()), p, 8 * p) else { break };
                (Ball::exact_real(hc, p), x, q)
            }
        };
        // 極限の外挿は丸めの誤差を大きくするので、丸めた点では試さない（p に q を渡す）
        match value_at(f, x, q, q, bits, 4 * p) {
            Ok(v) => {
                hs.push(h);
                vs.push(v);
            }
            Err(Fail::TimeUp) => return Err(Fail::TimeUp),
            // 2^{−j} では、行き先に近すぎて値が出ない点から先を使わない
            Err(_) if matches!(samp, Sampling::Geometric) && vs.len() >= 8 => break,
            Err(e) => return Err(e),
        }
    }
    let table = neville_table(&hs, &vs, budget)?;
    match samp {
        Sampling::Linear => extrapolated(&table, bits, "極限の外挿"),
        Sampling::Geometric => {
            // 後ろ k+1 点の k 次の外挿 E_k を、1 つ前にずらした k+1 点の E'_k と、後ろ k 点の E''_k と比べ、
            // 差 × 2 の小さい k を選ぶ（k = 0 はそのままの値の収束）
            let n = vs.len();
            let mut best: Option<(Mag, Ball)> = None;
            for k in 0..=(n - 2).min(18) {
                let e = &table[k][n - 1 - k];
                let e1 = &table[k][n - 2 - k];
                let mut d = sub(e, e1).mag();
                if k >= 1 {
                    d = mag_max(d, sub(e, &table[k - 1][n - k]).mag());
                }
                let est = d.scale(2.0).add(e.rad);
                if best.as_ref().is_none_or(|(b, _)| est.lt(b)) {
                    best = Some((est, e.clone()));
                }
            }
            let (est, e) = best.ok_or_else(|| Fail::NotConverged("点が足りません".into()))?;
            if !small_enough(est, bits, scale_of(&e)) {
                return Err(Fail::NotConverged("極限の外挿が定まりません".into()));
            }
            Ok(Ball::new(e.re.clone(), e.im.clone(), est, p))
        }
    }
}

// ---------------------------------------------------------------- 式から数値の計算の組み立て

/// 数値で計算する式: 記法（積分・Σ・極限）の所を文字 `#h0`・`#h1`… に置き換えた `Term` と、その文字の計算
struct Prog {
    term: Term,
    /// 1 回の計算の仕事の量の重み（節の数 ＋ 超越関数の重み）
    weight: usize,
    holes: Vec<(String, Hole)>,
}

/// 式の中の超越関数の重み（節 1 つの何倍か。256 ビットで測った dashu の時間から: exp・sin・cos は 30、ln は 100、
/// arctan などは 250、根号は 5、整数でない文字のべき（ln と exp）は 130）
pub(super) fn heavy_calls(t: &Term, ints: &[String]) -> usize {
    let heavy_calls = |t: &Term| heavy_calls(t, ints);
    match t {
        Term::Fn(f, args) => {
            let w = match f {
                Func::Exp | Func::Sin | Func::Cos => 30,
                Func::Tan | Func::Sinh | Func::Cosh | Func::Tanh => 60,
                Func::Sqrt | Func::Cbrt | Func::Surd => 5,
                Func::Abs => 2,
                Func::Ln | Func::Log10 => 100,
                Func::Atan | Func::Asin | Func::Acos => 250,
                _ => 100,
            };
            w + args.iter().map(heavy_calls).sum::<usize>()
        }
        Term::Pow(b, e) => {
            let w = match (&**b, &**e) {
                (_, Term::Num(q)) if *q.denominator() == dashu::integer::UBig::ONE => 0,
                (_, Term::Num(_)) => 5,
                // Σ の添字の整数乗（(-1)^k・x^k）は整数乗で計算する
                (_, e) if integer_valued(e, ints) => 0,
                (Term::Atom(Atom::E), _) => 30,
                _ => 130,
            };
            w + heavy_calls(b) + heavy_calls(e)
        }
        Term::Add(v) | Term::Mul(v) => v.iter().map(heavy_calls).sum(),
        _ => 0,
    }
}

/// 整数の値の式か（整数の数と Σ の添字の和・積）
fn integer_valued(t: &Term, ints: &[String]) -> bool {
    match t {
        Term::Num(q) => *q.denominator() == dashu::integer::UBig::ONE,
        Term::Sym(s) => ints.contains(s),
        Term::Add(v) | Term::Mul(v) => v.iter().all(|x| integer_valued(x, ints)),
        _ => false,
    }
}

enum EndProg {
    Finite(Prog),
    PlusInf,
    MinusInf,
}

enum Hole {
    /// Σ・Π（`hi` が None なら ∞ までの和）
    Sum { var: String, lo: Prog, hi: Option<Prog>, body: Prog, prod: bool },
    Integral { var: String, lo: EndProg, hi: EndProg, body: Prog },
    Limit { var: String, to: EndProg, side: i32, sequence: bool, body: Prog },
    /// 入れ子の … の極限 `@seqlim(m, ∞) #nest(…)`（文書 19 の EL5。[`super::nest::limit`]）。
    /// 文脈は穴 `#T` と番号 `#j`、種は `#j`、前置きは `#T` の式。`mobius` は文脈の 1 次分数の係数 $[a, b, c, d]$（`#j` の式）
    Nest { step: Prog, seed: Prog, prefix: Option<Prog>, mobius: Option<[Prog; 4]>, progressive: bool },
}

struct Builder<'a> {
    defs: &'a Defs,
    params: &'a Params,
    count: usize,
    /// 積分・∞ までの和・極限を含む（これが無ければ、厳密値の道と同じ計算なので相手にならない）
    analytic: bool,
    /// 今いる所の Σ・Π の添字（整数の値の文字）
    ints: Vec<String>,
}

impl Builder<'_> {
    /// 式（束縛された文字 `scope`）を、数値で計算する形にする
    fn prog(&mut self, e: &Expr, scope: &[String]) -> Result<Prog, Fail> {
        let mut holes = Vec::new();
        let lifted = self.lift(e, scope, &mut holes)?;
        let mut vars: Vec<(String, Term)> = scope.iter().map(|s| (s.clone(), Term::Sym(s.clone()))).collect();
        vars.extend(holes.iter().map(|(n, _)| (n.clone(), Term::Sym(n.clone()))));
        let mut c = super::convert::Converter::new(self.defs, self.params);
        let term = c.term_with(vars, &lifted).map_err(|s| match s {
            super::Stop::TimeUp => Fail::TimeUp,
            super::Stop::NotFound(m) | super::Stop::NotExist(m) => Fail::Unsupported(m),
        })?;
        let weight = term.size() + heavy_calls(&term, &self.ints);
        Ok(Prog { term, weight, holes })
    }

    fn end(&mut self, e: &Expr, scope: &[String]) -> Result<EndProg, Fail> {
        Ok(match e.infinity_sign() {
            Some(1) => EndProg::PlusInf,
            Some(_) => EndProg::MinusInf,
            None => EndProg::Finite(self.prog(e, scope)?),
        })
    }

    /// 記法の部分木を文字に置き換えた式（記法は `holes` へ）
    fn lift(&mut self, e: &Expr, scope: &[String], holes: &mut Vec<(String, Hole)>) -> Result<Expr, Fail> {
        let each = |this: &mut Self, v: &[Expr], holes: &mut Vec<(String, Hole)>| -> Result<Vec<Expr>, Fail> { v.iter().map(|x| this.lift(x, scope, holes)).collect() };
        Ok(match e {
            Expr::Binder { op, var, args, body } => {
                let hole = self.hole(op, var, args, body, scope)?;
                let name = format!("#h{}", self.count);
                self.count += 1;
                holes.push((name.clone(), hole));
                Expr::Var(name)
            }
            Expr::Neg(a) => Expr::Neg(Box::new(self.lift(a, scope, holes)?)),
            Expr::Bin(op, a, b) => Expr::Bin(*op, Box::new(self.lift(a, scope, holes)?), Box::new(self.lift(b, scope, holes)?)),
            Expr::Call(f, v) => Expr::Call(*f, each(self, v, holes)?),
            Expr::Apply { name, primes, args } => {
                if let Some(Def::Function { body, .. }) = self.defs.get(name) {
                    if self.has_binder(body, 0) {
                        return Err(Fail::Unsupported("定義した関数の中の積分・和・極限はまだ数値で計算できません".into()));
                    }
                }
                Expr::Apply { name: name.clone(), primes: *primes, args: each(self, args, holes)? }
            }
            Expr::Var(name) if !scope.contains(name) => {
                if let Some(Def::Value(body)) = self.defs.get(name) {
                    if self.has_binder(body, 0) {
                        return Err(Fail::Unsupported("定義の中の積分・和・極限はまだ数値で計算できません".into()));
                    }
                }
                e.clone()
            }
            other => {
                if self.has_binder(other, 0) {
                    return Err(Fail::Unsupported("この書き方の中の積分・和・極限はまだ数値で計算できません".into()));
                }
                other.clone()
            }
        })
    }

    /// 式（定義の本体も含めて）に記法があるか
    fn has_binder(&self, e: &Expr, depth: usize) -> bool {
        if depth > 32 {
            return true;
        }
        match e {
            Expr::Binder { .. } => true,
            Expr::Neg(a) => self.has_binder(a, depth),
            Expr::Bin(_, a, b) => self.has_binder(a, depth) || self.has_binder(b, depth),
            Expr::Call(_, v) | Expr::Tuple(v) | Expr::List(v, ..) | Expr::Op { args: v, .. } | Expr::Matrix { items: v, .. } => v.iter().any(|x| self.has_binder(x, depth)),
            Expr::Apply { name, args, .. } => {
                args.iter().any(|x| self.has_binder(x, depth))
                    || match self.defs.get(name) {
                        Some(Def::Function { body, .. }) | Some(Def::Value(body)) => self.has_binder(body, depth + 1),
                        _ => false,
                    }
            }
            Expr::Var(name) => matches!(self.defs.get(name), Some(Def::Value(body)) if self.has_binder(body, depth + 1)),
            Expr::Index { index, .. } => self.has_binder(index, depth),
            _ => false,
        }
    }

    fn hole(&mut self, op: &str, var: &str, args: &[Expr], body: &Expr, scope: &[String]) -> Result<Hole, Fail> {
        use Notation::*;
        if op == "seqlim" {
            if let Some(h) = self.nest_hole(var, body, scope)? {
                return Ok(h);
            }
        }
        let mut inner: Vec<String> = scope.to_vec();
        inner.push(var.to_string());
        let kind = super::convert::numeric_notation(op).ok_or_else(|| Fail::Unsupported(format!("記法 {op} は数値で計算できません")))?;
        Ok(match (kind, args) {
            (Sum | Prod, [lo, hi]) => {
                let lo = self.prog(lo, scope)?;
                let hi = match hi.infinity_sign() {
                    Some(1) => {
                        self.analytic = true;
                        None
                    }
                    Some(_) => return Err(Fail::Unsupported("−∞ までの和・積は数値で計算できません".into())),
                    None => Some(self.prog(hi, scope)?),
                };
                self.ints.push(var.to_string());
                let body = self.prog(body, &inner);
                self.ints.pop();
                Hole::Sum { var: var.to_string(), lo, hi, body: body?, prod: kind == Prod }
            }
            (Integral, [lo, hi]) => {
                self.analytic = true;
                let (lo, hi) = (self.end(lo, scope)?, self.end(hi, scope)?);
                Hole::Integral { var: var.to_string(), lo, hi, body: self.prog(body, &inner)? }
            }
            (Limit | SeqLimit, [to, rest @ ..]) if rest.len() <= 1 => {
                self.analytic = true;
                let side = match rest {
                    [s] => if s.is_minus_one() { -1 } else { 1 },
                    _ => 0,
                };
                let to = self.end(to, scope)?;
                let sequence = kind == SeqLimit || (var == "n" && matches!(to, EndProg::PlusInf));
                Hole::Limit { var: var.to_string(), to, side, sequence, body: self.prog(body, &inner)? }
            }
            _ => return Err(Fail::Unsupported(format!("記法 {op} の書き方は数値で計算できません"))),
        })
    }

    /// 入れ子の … を書き直した数列の極限（`@seqlim(m, ∞) #nest(m, 文脈, 種, 前置き, 確かめ)`）。中身が `#nest` でなければ None
    fn nest_hole(&mut self, var: &str, body: &Expr, scope: &[String]) -> Result<Option<Hole>, Fail> {
        use crate::nest::{HOLE, INDEX, OP};
        let Expr::Op { op, args } = body else { return Ok(None) };
        let [Expr::Var(m), context, seed, prefix, _] = args.as_slice() else { return Ok(None) };
        if op != OP || m != var {
            return Ok(None);
        }
        self.analytic = true;
        let with = |names: &[&str]| -> Vec<String> { scope.iter().cloned().chain(names.iter().map(|s| s.to_string())).collect() };
        self.ints.push(INDEX.into());
        let step = self.prog(context, &with(&[HOLE, INDEX]));
        let start = self.prog(seed, &with(&[INDEX]));
        self.ints.pop();
        let (step, start) = (step?, start?);
        let prefix = match prefix {
            Expr::Var(v) if v == HOLE => None,
            e => Some(self.prog(e, &with(&[HOLE]))?),
        };
        let ints = [INDEX.to_string()];
        let mobius = if step.holes.is_empty() {
            super::nest::mobius(&step.term).map(|c| c.map(|term| Prog { weight: term.size() + heavy_calls(&term, &ints), term, holes: Vec::new() }))
        } else {
            None
        };
        let progressive = context.uses_var(INDEX) || seed.uses_var(INDEX);
        Ok(Some(Hole::Nest { step, seed: start, prefix, mobius, progressive }))
    }
}

/// 数値の計算（積分・和・極限の所は上の方法で）
struct Evaluator<'a> {
    budget: &'a Budget,
}

/// 有限の Σ・Π の項の数の上限
const MAX_FINITE_TERMS: i64 = 1_000_000;

impl Evaluator<'_> {
    fn value(&self, prog: &Prog, p: usize) -> Result<Ball, Fail> {
        let mut vals = Vec::with_capacity(prog.holes.len());
        for (name, h) in &prog.holes {
            vals.push((name.clone(), self.hole(h, p)?));
        }
        self.budget.charge(cost(prog.weight, p))?;
        Ok(ball::with_values(vals, || ball::eval(&prog.term, p))?)
    }

    /// 文字 `var` に `x` を入れた中身の値
    fn at(&self, body: &Prog, var: &str, x: Ball, p: usize) -> Result<Ball, Fail> {
        ball::with_values(vec![(var.to_string(), x)], || self.value(body, p))
    }

    /// 端の値（積分の端の誤差が効かないように、精度を上げて計算する）
    fn end(&self, e: &EndProg, p: usize) -> Result<End, Fail> {
        Ok(match e {
            EndProg::PlusInf => End::PlusInf,
            EndProg::MinusInf => End::MinusInf,
            EndProg::Finite(prog) => End::Finite(self.value(prog, 4 * p)?),
        })
    }

    fn hole(&self, h: &Hole, p: usize) -> Result<Ball, Fail> {
        let bits = p.saturating_sub(32).max(64);
        match h {
            Hole::Sum { var, lo, hi, body, prod } => {
                let a = integer(&self.value(lo, p)?)?;
                let Some(hi) = hi else {
                    if *prod {
                        // ∞ までの積（文書 8 の LM5）: 項の対数の和の指数。項が正の数のときだけ（0・負の項があれば値を出さない）
                        let s = series(&|k, q| Ok(ball::ln(&self.at(body, var, int_ball(k, q), q)?)?), &a, bits, self.budget)?;
                        return Ok(ball::exp(&s)?);
                    }
                    return series(&|k, q| self.at(body, var, int_ball(k, q), q), &a, bits, self.budget);
                };
                let b = integer(&self.value(hi, p)?)?;
                let count = &b - &a + Int::ONE;
                if count > Int::from(MAX_FINITE_TERMS) {
                    return Err(Fail::Unsupported("項が多すぎます".into()));
                }
                let mut acc = Ball::exact_real(ball::fl_int(&Int::from(*prod as i64), p), p);
                let mut k = a;
                while k <= b {
                    let v = self.at(body, var, int_ball(&k, p), p)?;
                    acc = if *prod { ball::mul(&acc, &v) } else { ball::add(&acc, &v) };
                    k += Int::ONE;
                }
                Ok(acc)
            }
            Hole::Integral { var, lo, hi, body } => {
                let (a, b) = (self.end(lo, p)?, self.end(hi, p)?);
                integral(&|x| self.at(body, var, x.clone(), x.prec()), &a, &b, bits, self.budget)
            }
            Hole::Limit { var, to: to_prog, side, sequence, body } => {
                let to = self.end(to_prog, p)?;
                let r = limit(&|x| self.at(body, var, x.clone(), x.prec()), &to, *side, *sequence, bits, self.budget);
                let s = match to_prog {
                    EndProg::PlusInf => 1,
                    EndProg::MinusInf => -1,
                    EndProg::Finite(_) => return r,
                };
                match r {
                    // 対数の速さでしか近づかない ∞ での極限（$\frac{\ln\ln x}{\ln x}$・$n^{1/n}$）: $x = \pm e^t$・$\pm e^{e^t}$ と置き換えた式で
                    // $t \to +\infty$ を試す（置き換えは恒等式だけ。文書 8 の LM2）。数列も関数として近づける（厳密値の道も関数の極限を使う）
                    Err(Fail::NotConverged(m)) if body.holes.is_empty() => {
                        for times in 1..=2 {
                            let term = super::gruntz::moved_up(&body.term, var, s, times);
                            let moved = Prog { weight: term.size() + heavy_calls(&term, &[]), term, holes: Vec::new() };
                            // t は 1024 まで（e^t の三角関数・e^{e^t} のような巨大な点を作らない。t e^{−t} はそこで十分に小さい）。
                            // 点は t + 16 に入れる（極限は同じ。Γ(e^t) をスターリングで計算できる大きさ 2^{21} 以上にするため）
                            let f = |t: &Ball| {
                                if Mag::from_f64(1024.0).lt(&t.mag()) {
                                    return Err(Fail::NoValue("置き換えた変数が大きすぎます".into()));
                                }
                                let x = ball::add(t, &rat_ball(16, 1, t.prec()));
                                self.at(&moved, var, x, t.prec())
                            };
                            match limit(&f, &End::PlusInf, 1, false, bits, self.budget) {
                                Ok(v) => return Ok(v),
                                Err(Fail::TimeUp) => return Err(Fail::TimeUp),
                                Err(_) => {}
                            }
                        }
                        Err(Fail::NotConverged(m))
                    }
                    r => r,
                }
            }
            Hole::Nest { step, seed, prefix, mobius, progressive } => {
                use crate::nest::{HOLE, INDEX};
                let j_ball = |j: i64, q: usize| int_ball(&Int::from(j), q);
                let step_f = |t: &Ball, j: i64, q: usize| ball::with_values(vec![(HOLE.into(), t.clone()), (INDEX.into(), j_ball(j, q))], || self.value(step, q));
                let seed_f = |j: i64, q: usize| ball::with_values(vec![(INDEX.into(), j_ball(j, q))], || self.value(seed, q));
                let prefix_f = |t: &Ball, q: usize| match prefix {
                    Some(pr) => ball::with_values(vec![(HOLE.into(), t.clone())], || self.value(pr, q)),
                    None => Ok(t.clone()),
                };
                let mobius_f = |j: i64, q: usize| -> Result<[Ball; 4], Fail> {
                    let Some(m) = mobius else { return Err(Fail::Unsupported("1 次分数ではありません".into())) };
                    let v = ball::with_values(vec![(INDEX.into(), j_ball(j, q))], || m.iter().map(|c| self.value(c, q)).collect::<Result<Vec<_>, _>>())?;
                    Ok([v[0].clone(), v[1].clone(), v[2].clone(), v[3].clone()])
                };
                let parts = super::nest::Parts {
                    step: &step_f,
                    seed: &seed_f,
                    prefix: &prefix_f,
                    mobius: mobius.as_ref().map(|_| &mobius_f as &dyn Fn(i64, usize) -> Result<[Ball; 4], Fail>),
                    progressive: *progressive,
                };
                super::nest::limit(&parts, bits, self.budget)
            }
        }
    }
}

/// 式の文字列（定義は今入っているもの）の高い精度の値。積分・∞ までの和・極限を含まない式、数値の道の無い記法を含む式、
/// 誤差の見積もりが [`MIN_DIGITS`] 桁に届かない式は None
pub fn evaluate(source: &str, params: &Params, digits: u32, budget: &Budget) -> Option<HiValue> {
    evaluate_full(source, params, digits, budget).ok().filter(|v| v.digits >= MIN_DIGITS)
}

/// [`evaluate`] の、桁の足りない値と理由も返す版
pub fn evaluate_full(source: &str, params: &Params, digits: u32, budget: &Budget) -> Result<HiValue, Fail> {
    let defs = crate::expand::current_defs();
    let names = defs.names();
    let e = crate::parser::parse_with(source, &names).map_err(|e| Fail::Unsupported(format!("式を読めません: {e}")))?;
    evaluate_expr(&e, params, digits, budget)
}

/// [`evaluate_full`] の、読んだ式から計算する版
pub(crate) fn evaluate_expr(e: &crate::parser::Expr, params: &Params, digits: u32, budget: &Budget) -> Result<HiValue, Fail> {
    let defs = crate::expand::current_defs();
    // デルタ関数は点の値で積分できない（今の道が定義どおりに計算する）
    if crate::expand::has_dirac(e) {
        return Err(Fail::Unsupported("デルタ関数を含みます".into()));
    }
    let mut b = Builder { defs: &defs, params, count: 0, analytic: false, ints: Vec::new() };
    let (prog, used) = super::with_work_limit(budget.remaining(), || b.prog(e, &[]));
    budget.charge(used)?;
    let prog = prog?;
    if !b.analytic {
        return Err(Fail::Unsupported("積分・∞ までの和・極限を含みません（厳密値の道と同じ計算になります）".into()));
    }
    let bits = bits_for(digits);
    let v = Evaluator { budget }.value(&prog, bits + 32)?;
    Ok(hi_value(&v, bits + 32))
}

/// ボールを、誤差の見積もりと信用できる桁にする
pub(super) fn hi_value(v: &Ball, p: usize) -> HiValue {
    let scale = scale_of(v);
    let max_digits = (p as f64 * std::f64::consts::LOG10_2).floor();
    let digits = if v.rad.is_zero() { max_digits } else { ((scale.log2() - v.rad.log2()) * std::f64::consts::LOG10_2).floor().clamp(0.0, max_digits) };
    HiValue { re: v.re.clone(), im: v.im.clone(), err: v.rad, digits: digits as u32 }
}
