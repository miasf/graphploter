//! 形の推定（計画 `docs/plan-exact-core.md` の EX11）。
//!
//! 厳密値が見つからなかった問題の、元の問題の高い精度の値（EX10 の [`HiValue`]）から、形を推定する（D8: 画面では「？（推定）」）。
//!
//! - 整数の関係の探索は PSLQ（Ferguson–Bailey。mpmath の `pslq` と同じ 1 段の版を、dashu の整数の固定小数点で）
//! - 探す形（順に試し、最初に通ったもの）:
//!   1. 代数的数（値の 1〜4 乗の整数の関係。Wolfram の `RootApproximant`）。式にするのは、1 次・2 次と、$ax^d + b$（$d = 3, 4$）と
//!      複 2 次式（$ax^4 + bx^2 + c$。入れ子の根号は正規化が外す: $\sqrt{5 + 2\sqrt6} = \sqrt2 + \sqrt3$）だけ
//!   2. 定数の 1 次結合: 基本 $\{1, \pi, \pi^2, \ln 2, \sqrt2, \sqrt3, \gamma, G, \zeta(3)\}$ から、記法の種類で 6 個ずつの組を選ぶ
//!   3. 積の形: $\ln\lvert v\rvert$ と $\{\ln\pi, \ln 2, \ln 3\}$ の関係（$\frac{2\sqrt3\,\pi}{9}$・$\frac{\sqrt\pi}{2}$ など）
//!   4. 3 次・4 次の代数的数、5. 1 次分数の形 $\frac{a + b c_0}{c + d c_0}$（$c_0 \in \{e, \pi, \sqrt2, \sqrt3\}$。文書 19 の D14。連分数の値の $\frac{1}{e-1}$）
//! - 受け入れの基準（計画の EX11 の 4）: 値を 50 桁に丸めて関係を見つけ、100 桁の値でも成り立つ
//!   （推定した式と値の差が $10^{-95}\max(1, \lvert v\rvert)$ 未満）。係数の絶対値は $10^4$ まで。値が 100 桁なければ推定しない
//!
//! 推定は証明ではない。照らし合わせ（計画の 2.4）とは別の物で、通っても「推定」のまま出す。

use super::ball::{self, Ball, Mag, F};
use super::hiprec::HiValue;
use super::num::{Int, Rat};
use super::term::{self, Atom, Term};
use super::Budget;
use crate::functions::Func;
use dashu::base::{Abs, BitTest, UnsignedAbs};

/// 関係を探す桁（計画の EX11 の 4: 50 桁で見つける）
pub const FIND_DIGITS: u32 = 50;
/// 確かめる桁（100 桁でも成り立つこと）。元の問題の値はこの桁が要る
pub const CHECK_DIGITS: u32 = 100;
/// 元の問題の高い精度の数値（EX10）に頼む桁。`hiprec` は頼んだ桁 + 約 5 桁（`bits_for` の余り）まで収束を確かめるので、
/// 収束すれば [`CHECK_DIGITS`] 桁に届く
pub const HI_DIGITS: u32 = 96;
/// 確かめるときの差の上限の桁（$10^{-95}$）
pub const RESIDUAL_DIGITS: u32 = 95;
/// 係数の絶対値の上限
pub const MAX_COEFF: u64 = 10_000;
/// PSLQ の繰り返しの上限
const MAX_STEPS: usize = 2000;

/// 問題の記法の種類（基本の組を選ぶのに使う）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Area {
    Integral,
    Sum,
    Limit,
    Other,
}

impl Area {
    /// エンジンの文字列から（Σ・Π → 和、積分 → 積分、極限 → 極限。いくつもあれば、この順で先のもの）
    pub fn of_source(source: &str) -> Area {
        if source.contains("@sum") || source.contains("@prod") {
            Area::Sum
        } else if source.contains("@int") {
            Area::Integral
        } else if source.contains("lim") {
            Area::Limit
        } else {
            Area::Other
        }
    }
}

// ---------------------------------------------------------------- 固定小数点の整数

/// x · 2^prec の整数（切り捨て）
fn to_fixed(x: &F, prec: usize) -> Int {
    let r = x.repr();
    let s = r.significand().clone();
    let e = r.exponent() + prec as isize;
    if e >= 0 {
        s << e as usize
    } else {
        s >> (-e) as usize
    }
}

/// 0 以上の整数の平方根（切り捨て。ニュートン法）
fn isqrt(n: &Int) -> Int {
    if *n <= Int::ZERO {
        return Int::ZERO;
    }
    let bits = n.clone().unsigned_abs().bit_len();
    let mut x = Int::ONE << (bits / 2 + 1);
    loop {
        let y = (&x + n / &x) >> 1;
        if y >= x {
            return x;
        }
        x = y;
    }
}

/// a / b のいちばん近い整数（b ≠ 0）
fn nint(a: &Int, b: &Int) -> Int {
    let (a, b) = if *b < Int::ZERO { (-a.clone(), -b.clone()) } else { (a.clone(), b.clone()) };
    // floor((2a + b) / 2b)
    let num = (a << 1) + &b;
    let den = b << 1;
    let q = &num / &den;
    if (&num % &den) < Int::ZERO {
        q - Int::ONE
    } else {
        q
    }
}

fn abs(x: &Int) -> Int {
    x.clone().abs()
}

/// 整数の関係の探索（PSLQ。Ferguson–Bailey–Arno の 1 段の版。mpmath の `pslq` と同じ手順）。
/// `x` は `bits` ビットの精度の値（全部 0 でないこと）。$\sum c_i x_i \approx 0$（$\lvert\sum c_i x_i\rvert < 2^{-3\,\text{bits}/4}$）で、
/// 係数の絶対値が `max_coeff` 以下の整数 $c$ を返す。見つからない・係数の大きさの下限が上限を超えた・予算切れなら None
pub fn pslq(x: &[F], bits: usize, max_coeff: u64, budget: &Budget) -> Option<Vec<Int>> {
    let n = x.len();
    if n < 2 || bits < 53 {
        return None;
    }
    let target = bits * 3 / 4;
    let prec = bits + 60;
    let tol = Int::ONE << (prec - target);
    let xs: Vec<Int> = x.iter().map(|v| to_fixed(v, prec)).collect();
    let minx = xs.iter().map(abs).min()?;
    if minx.is_zero() || minx < &tol / Int::from(100) {
        return None;
    }
    let one = Int::ONE << prec;
    let max_c = Int::from(max_coeff);
    // 1 回の繰り返しの仕事（n² 個の大きな整数の掛け算）
    let step_cost = (n * n) as u64 * ((prec / 64) as u64 + 1);
    // γ = √(4/3)（固定小数点）。選ぶときに γ^i |H_ii| を比べる
    let g = isqrt(&((Int::from(4) << (2 * prec)) / Int::from(3)));
    let mut gpow = vec![one.clone()];
    for i in 1..n {
        let next = (&gpow[i - 1] * &g) >> prec;
        gpow.push(next);
    }
    // B（整数）と H（固定小数点）。添字は 0 から
    let mut b: Vec<Vec<Int>> = (0..n).map(|i| (0..n).map(|j| if i == j { Int::ONE } else { Int::ZERO }).collect()).collect();
    let mut h: Vec<Vec<Int>> = vec![vec![Int::ZERO; n]; n];
    // s_k = √(Σ_{j ≥ k} x_j²)、y = x / s_0、s = s / s_0
    let mut s = vec![Int::ZERO; n];
    for k in 0..n {
        let mut t = Int::ZERO;
        for xj in &xs[k..] {
            t += (xj * xj) >> prec;
        }
        s[k] = isqrt(&(t << prec));
    }
    let t0 = s[0].clone();
    if t0.is_zero() {
        return None;
    }
    let mut y: Vec<Int> = xs.iter().map(|v| (v.clone() << prec) / &t0).collect();
    for sk in s.iter_mut() {
        *sk = (sk.clone() << prec) / &t0;
    }
    for i in 0..n {
        if i < n - 1 {
            h[i][i] = if s[i].is_zero() { Int::ZERO } else { (s[i + 1].clone() << prec) / &s[i] };
        }
        for j in 0..i.min(n - 1) {
            let sjj = &s[j] * &s[j + 1];
            h[i][j] = if sjj.is_zero() { Int::ZERO } else { (-(&y[i] * &y[j]) << prec) / &sjj };
        }
    }
    budget.charge(step_cost).ok()?;
    // 全部の簡約
    for i in 1..n {
        for j in (0..i).rev() {
            if h[j][j].is_zero() {
                continue;
            }
            let t = nint(&h[i][j], &h[j][j]);
            reduce(&mut y, &mut h, &mut b, i, j, &t);
        }
    }
    for _ in 0..MAX_STEPS {
        budget.charge(step_cost).ok()?;
        // 1. γ^i |H_ii| がいちばん大きい m
        let mut m = 0;
        let mut best = Int::from(-1);
        for i in 0..n - 1 {
            let sz = &gpow[i + 1] * abs(&h[i][i]);
            if sz > best {
                best = sz;
                m = i;
            }
        }
        // 2. 入れ替え
        y.swap(m, m + 1);
        h.swap(m, m + 1);
        for row in b.iter_mut() {
            row.swap(m, m + 1);
        }
        // 3. 角を回して下三角に戻す
        if m + 2 < n {
            let t0 = isqrt(&(&h[m][m] * &h[m][m] + &h[m][m + 1] * &h[m][m + 1]));
            if t0.is_zero() {
                return None;
            }
            let t1 = (h[m][m].clone() << prec) / &t0;
            let t2 = (h[m][m + 1].clone() << prec) / &t0;
            for row in h.iter_mut().skip(m) {
                let (t3, t4) = (row[m].clone(), row[m + 1].clone());
                row[m] = (&t1 * &t3 + &t2 * &t4) >> prec;
                row[m + 1] = (&t1 * &t4 - &t2 * &t3) >> prec;
            }
        }
        // 4. 簡約
        for i in m + 1..n {
            for j in (0..(i).min(m + 2)).rev() {
                if h[j][j].is_zero() {
                    return None;
                }
                let t = nint(&h[i][j], &h[j][j]);
                reduce(&mut y, &mut h, &mut b, i, j, &t);
            }
        }
        // 5. y のどれかがほぼ 0 なら、B のその列が関係
        for i in 0..n {
            if abs(&y[i]) < tol {
                let v: Vec<Int> = (0..n).map(|k| b[k][i].clone()).collect();
                if v.iter().all(|c| abs(c) <= max_c) && v.iter().any(|c| !c.is_zero()) {
                    return Some(v);
                }
            }
        }
        // 関係の大きさの下限 1 / max|H|。上限を超えたら、係数の小さい関係は無い
        let rec = h.iter().flatten().map(abs).max().unwrap_or(Int::ZERO);
        if rec.is_zero() {
            return None;
        }
        let norm = (Int::ONE << (2 * prec)) / rec >> prec;
        if norm / Int::from(100) >= max_c {
            return None;
        }
        // 係数が大きくなりすぎた（精度を使い切った）
        if b.iter().flatten().any(|c| c.clone().unsigned_abs().bit_len() > prec / 2) {
            return None;
        }
    }
    None
}

/// 行 i から行 j の t 倍を引く簡約（y_j += t y_i、H_ik −= t H_jk、B の列 j += t × 列 i）
fn reduce(y: &mut [Int], h: &mut [Vec<Int>], b: &mut [Vec<Int>], i: usize, j: usize, t: &Int) {
    if t.is_zero() {
        return;
    }
    let ti = t * &y[i];
    y[j] += ti;
    for k in 0..=j {
        let d = t * &h[j][k];
        h[i][k] -= d;
    }
    for row in b.iter_mut() {
        let d = t * &row[i];
        row[j] += d;
    }
}

// ---------------------------------------------------------------- 推定

/// 推定の結果
#[derive(Debug, Clone)]
pub struct Guessed {
    pub term: Term,
    /// どの形で見つけたか（`Report::rules` に入れる）
    pub how: &'static str,
}

/// 関係を探すビット数（50 桁）
fn find_bits() -> usize {
    (FIND_DIGITS as f64 * std::f64::consts::LOG2_10).ceil() as usize
}

/// 確かめるときの作業の精度
const CHECK_PREC: usize = 420;

/// 基本の定数
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Basis {
    One,
    Pi,
    Pi2,
    Ln2,
    Sqrt2,
    Sqrt3,
    Gamma,
    Catalan,
    Zeta3,
}

impl Basis {
    fn term(self) -> Term {
        let pi = Term::Atom(Atom::Pi);
        match self {
            Basis::One => Term::one(),
            Basis::Pi => pi,
            Basis::Pi2 => term::pow(pi, Term::int(2)),
            Basis::Ln2 => Term::Fn(Func::Ln, vec![Term::int(2)]),
            Basis::Sqrt2 => term::pow(Term::int(2), Term::rat(1, 2)),
            Basis::Sqrt3 => term::pow(Term::int(3), Term::rat(1, 2)),
            Basis::Gamma => Term::Atom(Atom::EulerGamma),
            Basis::Catalan => Term::Atom(Atom::Catalan),
            Basis::Zeta3 => Term::Fn(Func::Zeta, vec![Term::int(3)]),
        }
    }
}

/// 記法の種類で選ぶ 1 次結合の基本の組（どれも 6 個まで）
fn linear_sets(area: Area) -> Vec<Vec<Basis>> {
    use Basis::*;
    let first = match area {
        Area::Sum | Area::Integral => vec![One, Pi, Pi2, Ln2, Catalan, Zeta3],
        Area::Limit | Area::Other => vec![One, Pi, Pi2, Ln2, Gamma, Zeta3],
    };
    vec![first, vec![One, Pi, Pi2, Sqrt2, Sqrt3, Ln2], vec![One, Pi, Pi2, Gamma, Catalan, Zeta3]]
}

/// 高い精度の値から形を推定する（計画の EX11）。値が [`CHECK_DIGITS`] 桁なければ推定しない。
/// 実部と虚部を別に推定する（虚部が誤差の中なら 0）
pub fn guess(v: &HiValue, area: Area, budget: &Budget) -> Option<Guessed> {
    if v.digits < CHECK_DIGITS {
        return None;
    }
    let p = CHECK_PREC;
    let re = Ball::real(v.re.clone().with_precision(p).value(), v.err, p);
    let im = Ball::real(v.im.clone().with_precision(p).value(), v.err, p);
    let (gr, how) = guess_real(&re, area, budget)?;
    if im.contains_zero() {
        return Some(Guessed { term: gr, how });
    }
    let (gi, how_i) = guess_real(&im, area, budget)?;
    let how = if matches!(gr, Term::Num(_)) { how_i } else { how };
    Some(Guessed { term: term::add(vec![gr, term::mul(vec![gi, Term::Atom(Atom::I)])]), how })
}

/// 推定した式 t が値 x と 100 桁で合うか（差が $10^{-95}\max(1, |x|)$ 未満）
fn agrees(t: &Term, x: &Ball) -> bool {
    let Ok(b) = ball::value(t, CHECK_PREC) else { return false };
    let d = ball::add(&b, &ball::neg(x));
    let scale = if x.mag().lt(&Mag::from_f64(1.0)) { Mag::from_f64(1.0) } else { x.mag() };
    let bound = scale.mul(Mag::from_f64(10f64.powi(-(RESIDUAL_DIGITS as i32))));
    d.abs_upper().lt(&bound)
}

/// 50 桁に丸めた値
fn rounded(x: &Ball) -> F {
    x.re.clone().with_precision(find_bits()).value()
}

/// 実数の値 x の推定
fn guess_real(x: &Ball, area: Area, budget: &Budget) -> Option<(Term, &'static str)> {
    if x.contains_zero() {
        // 100 桁の精度で 0（誤差は 10^{-100} 以下）
        return Some((Term::zero(), "値が 100 桁で 0"));
    }
    // 1. 有理数・2 次の無理数
    for deg in 1..=2 {
        if let Some(t) = algebraic(x, deg, budget) {
            return Some((t, if deg == 1 { "有理数（PSLQ）" } else { "2 次の無理数（PSLQ）" }));
        }
    }
    // 2. 定数の 1 次結合
    let fx = rounded(x);
    for set in linear_sets(area) {
        let mut vals = vec![fx.clone()];
        for b in &set {
            let v = ball::value(&b.term(), find_bits() + 32).ok()?;
            vals.push(v.re.with_precision(find_bits()).value());
        }
        if let Some(c) = pslq(&vals, find_bits(), MAX_COEFF, budget) {
            if c[0].is_zero() {
                continue;
            }
            let c0 = c[0].clone();
            let parts: Vec<Term> = set.iter().zip(&c[1..]).map(|(b, ci)| term::mul(vec![Term::Num(Rat::from_parts(-ci.clone(), c0.clone().unsigned_abs()) * sign_rat(&c0)), b.term()])).collect();
            let t = term::add(parts);
            if agrees(&t, x) {
                return Some((t, "定数の 1 次結合（PSLQ）"));
            }
        }
    }
    // 3. 積の形: ln|x| と ln π・ln 2・ln 3
    if let Some(t) = product_form(x, budget) {
        return Some((t, "定数の積（ln をとって PSLQ）"));
    }
    // 4. 3 次・4 次の代数的数（式にできる形だけ）
    for deg in 3..=4 {
        if let Some(t) = algebraic(x, deg, budget) {
            return Some((t, "代数的数（最小多項式を PSLQ で推定）"));
        }
    }
    // 5. 1 次分数の形（文書 19 の D14。連分数の値に多い。今の形で見つからないときだけ）
    if let Some(t) = linear_fraction(x, budget) {
        return Some((t, "定数の 1 次分数（PSLQ）"));
    }
    None
}

/// 1 次分数の形 $\frac{a + b c_0}{c + d c_0}$（$c_0 \in \{e, \pi, \sqrt2, \sqrt3\}$。$\frac{1}{e-1}$・$\frac{4}{\pi}$ など）。
/// $[1, c_0, x, x c_0]$ の整数の関係 $a + b c_0 + c x + d x c_0 = 0$ から $x = -\frac{a + b c_0}{c + d c_0}$。分母の $c_0$ の係数
/// （無ければ定数）を正にする
fn linear_fraction(x: &Ball, budget: &Budget) -> Option<Term> {
    let fb = find_bits();
    let fx = rounded(x);
    let sqrt = |k: i64| term::pow(Term::int(k), Term::rat(1, 2));
    for c0 in [Term::Atom(Atom::E), Term::Atom(Atom::Pi), sqrt(2), sqrt(3)] {
        let cv = ball::value(&c0, fb + 32).ok()?.re.with_precision(fb).value();
        let xc = (fx.clone() * cv.clone()).with_precision(fb).value();
        let vals = vec![F::ONE.with_precision(fb).value(), cv, fx.clone(), xc];
        let Some(c) = pslq(&vals, fb, MAX_COEFF, budget) else { continue };
        let (a, b, cc, d) = (&c[0], &c[1], &c[2], &c[3]);
        // x を含まない関係・x が有理数になる関係（1. で見つかるはず）は使わない
        if (cc.is_zero() && d.is_zero()) || (b.is_zero() && d.is_zero()) {
            continue;
        }
        let flip = if d.is_zero() { *cc < Int::ZERO } else { *d < Int::ZERO };
        let s = Int::from(if flip { -1 } else { 1 });
        let q = |k: &Int| Term::Num(Rat::from(k.clone() * s.clone()));
        let num = term::add(vec![q(&-a.clone()), term::mul(vec![q(&-b.clone()), c0.clone()])]);
        let den = term::add(vec![q(cc), term::mul(vec![q(d), c0.clone()])]);
        let t = term::div(num, den);
        if agrees(&t, x) {
            return Some(t);
        }
    }
    None
}

/// 符号（±1）の有理数
fn sign_rat(c: &Int) -> Rat {
    if *c < Int::ZERO {
        Rat::from(-1)
    } else {
        Rat::from(1)
    }
}

/// 値 x の `deg` 次の整数係数の多項式（係数は定数項から。$\sum c_k x^k = 0$）を PSLQ で探し、100 桁で確かめる。
/// Wolfram の `RootApproximant` にあたる
pub fn min_poly(x: &Ball, deg: usize, budget: &Budget) -> Option<Vec<Int>> {
    let fx = rounded(x);
    let fb = find_bits();
    let mut vals = vec![F::ONE.with_precision(fb).value()];
    for k in 1..=deg {
        let next = (vals[k - 1].clone() * fx.clone()).with_precision(fb).value();
        vals.push(next);
    }
    let c = pslq(&vals, fb, MAX_COEFF, budget)?;
    if c[deg].is_zero() {
        return None;
    }
    // 100 桁で確かめる: |Σ c_k x^k| < 10^{-95} max(1, |x|)^deg
    let mut sum = Ball::exact_real(F::ZERO.with_precision(CHECK_PREC).value(), CHECK_PREC);
    let mut pw = Ball::exact_real(F::ONE.with_precision(CHECK_PREC).value(), CHECK_PREC);
    for ck in &c {
        sum = ball::add(&sum, &ball::mul(&pw, &Ball::rat(&Rat::from(ck.clone()), CHECK_PREC)));
        pw = ball::mul(&pw, x);
    }
    let m = if x.mag().lt(&Mag::from_f64(1.0)) { Mag::from_f64(1.0) } else { x.mag() };
    let mut scale = Mag::from_f64(10f64.powi(-(RESIDUAL_DIGITS as i32)));
    for _ in 0..deg {
        scale = scale.mul(m);
    }
    sum.abs_upper().lt(&scale).then_some(c)
}

/// `deg` 次の代数的数として推定し、根号の式にする（1 次・2 次・$ax^d + b$・複 2 次式）。式にできなければ None
fn algebraic(x: &Ball, deg: usize, budget: &Budget) -> Option<Term> {
    let c = min_poly(x, deg, budget)?;
    let q = |k: usize| Rat::from(c[k].clone());
    let sqrt = |t: Term| term::pow(t, Term::rat(1, 2));
    let candidates: Vec<Term> = match deg {
        1 => vec![Term::Num(-q(0) / q(1))],
        2 => {
            // (−b ± √(b² − 4ac)) / 2a
            let (a, b, cc) = (q(2), q(1), q(0));
            let disc = &b * &b - Rat::from(4) * &a * &cc;
            if disc < Rat::from(0) {
                return None;
            }
            let r = sqrt(Term::Num(disc));
            let two_a = Rat::from(2) * &a;
            [1, -1].iter().map(|s| term::mul(vec![Term::Num(Rat::from(1) / two_a.clone()), term::add(vec![Term::Num(-b.clone()), term::mul(vec![Term::int(*s), r.clone()])])])).collect()
        }
        _ if (1..deg).all(|k| c[k].is_zero()) => {
            // a x^d + b = 0: x = ±(−b/a)^{1/d}
            let r = -q(0) / q(deg);
            if r < Rat::from(0) {
                if deg % 2 == 0 {
                    return None;
                }
                vec![term::neg(term::pow(Term::Num(-r), Term::rat(1, deg as u64)))]
            } else {
                let root = term::pow(Term::Num(r), Term::rat(1, deg as u64));
                vec![root.clone(), term::neg(root)]
            }
        }
        4 if c[1].is_zero() && c[3].is_zero() => {
            // a y² + b y + c = 0（y = x²）: x = ±√y
            let (a, b, cc) = (q(4), q(2), q(0));
            let disc = &b * &b - Rat::from(4) * &a * &cc;
            if disc < Rat::from(0) {
                return None;
            }
            let r = sqrt(Term::Num(disc));
            let two_a = Rat::from(2) * &a;
            let mut out = Vec::new();
            for s in [1, -1] {
                let yv = term::mul(vec![Term::Num(Rat::from(1) / two_a.clone()), term::add(vec![Term::Num(-b.clone()), term::mul(vec![Term::int(s), r.clone()])])]);
                let rt = sqrt(yv);
                out.push(rt.clone());
                out.push(term::neg(rt));
            }
            out
        }
        _ => return None,
    };
    candidates.into_iter().find(|t| agrees(t, x))
}

/// 積の形 $\lvert x\rvert = \pi^a 2^b 3^c$（a, b, c は有理数）。$\ln\lvert x\rvert$ と $\ln\pi$・$\ln 2$・$\ln 3$ の整数の関係から
fn product_form(x: &Ball, budget: &Budget) -> Option<Term> {
    let neg = x.re.sign() == dashu::base::Sign::Negative;
    let ax = if neg { ball::neg(x) } else { x.clone() };
    let lx = ball::ln(&ax).ok()?;
    let fb = find_bits();
    let pi = Term::Atom(Atom::Pi);
    let bases = [pi.clone(), Term::int(2), Term::int(3)];
    let mut vals = vec![lx.re.clone().with_precision(fb).value()];
    for b in &bases {
        let v = ball::value(&Term::Fn(Func::Ln, vec![b.clone()]), fb + 32).ok()?;
        vals.push(v.re.with_precision(fb).value());
    }
    let c = pslq(&vals, fb, MAX_COEFF, budget)?;
    if c[0].is_zero() {
        return None;
    }
    let c0 = c[0].clone();
    let factors: Vec<Term> = bases.iter().zip(&c[1..]).map(|(b, ci)| term::pow(b.clone(), Term::Num(Rat::from_parts(-ci.clone(), c0.clone().unsigned_abs()) * sign_rat(&c0)))).collect();
    let mut t = term::mul(factors);
    if neg {
        t = term::neg(t);
    }
    agrees(&t, x).then_some(t)
}
