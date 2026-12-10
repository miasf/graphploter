//! 高い精度の浮動小数点数（文書 3 docs/plan-fractal-hyperbolic.md の K1）。
//!
//! 深い拡大では、表示範囲の中心を何百桁の数で持つ（ふつうの数（倍精度）は 16 桁ほどなので、幅 $10^{-13}$ より細かいと隣の画素が同じ数になる）。
//! 数そのものは自作せず、文書 7（`plan-exact-core.md`）の D1 のとおり dashu-float の `FBig`（2 進）を包む。
//! 丸めは全部「0 に向かって切り捨て」（`Zero`）で統一する（四則の結果は、正確な値を精度のビット数に切り捨てたもの。`core/tests/deep_zoom.rs` で確かめる）。
//! 割り算は持たない（多項式の漸化式（K2）には要らない）。
//!
//! 10 進の文字列との変換は、整数（`IBig`）の正確な計算で行う（`FBig` の 10 進への変換は丸め方が違うので使わない）:
//! 文字列 → 数は $N \cdot 10^{E}$ を精度のビット数に切り捨て、数 → 文字列は小数点以下 `digits` 桁に四捨五入（0 から遠い方へ）。

use dashu::base::{BitTest, Sign, Signed, UnsignedAbs};
use dashu::float::round::mode::Zero;
use dashu::float::{Context, FBig};
use dashu::integer::{IBig, UBig};
use std::cmp::Ordering;

type F = FBig<Zero, 2>;

/// 精度の下限（ビット）。f64 の 53 ビットより多く、ずれの計算で桁が落ちないように
pub const MIN_BITS: usize = 64;
/// 精度の上限（ビット）。深さに上限は付けない（文書 3 の K4。2026-12-11 に利用者が決めた。K1 では 4,096 ビット = 幅 $10^{-1213}$ ほど）ので、
/// ビット数の計算があふれない守りだけ（$2^{30}$ ビットは 3 億桁ほど。wasm32 の `usize` に収まる）。深いほど基準の軌道の計算が重くなることは画面が知らせる
pub const MAX_BITS: usize = 1 << 30;

/// 高い精度の浮動小数点数。値は $m \cdot 2^{e}$（$m$ は精度のビット数以下の整数）
#[derive(Clone, Debug)]
pub struct BigFloat(F);

/// 精度 `bits` の文脈（切り捨て）
fn ctx(bits: usize) -> Context<Zero> {
    Context::new(bits.clamp(1, MAX_BITS))
}

/// 整数 $m \cdot 2^{e}$ を `bits` ビットに切り捨てた数
fn from_parts_bits(m: IBig, e: isize, bits: usize) -> F {
    let f = F::from_parts(m, e);
    if f.precision() > bits {
        f.with_precision(bits).value()
    } else {
        // 精度を bits にそろえる（精度の小さい数どうしの演算で、結果の精度が落ちないように）
        F::from_repr(f.into_repr(), ctx(bits))
    }
}

/// 演算の結果を `bits` ビットに切り捨てる。dashu の足し算・引き算は、ちょうどでないとき精度より 1 桁多い「guard digit」を残して返す
/// （`dashu_float::Repr` の説明）ので、もう一度切り捨てる（切り捨ての重ねは切り捨て）。無限大などの誤りは 0（有限の数どうしでは起きない）
fn fit(r: Result<dashu::base::Approximation<F, dashu::float::round::Rounding>, dashu::float::FpError>, bits: usize) -> BigFloat {
    match r {
        Ok(a) => {
            let f = a.value();
            if f.repr().digits() > bits {
                let r = f.into_repr();
                BigFloat(from_parts_bits(r.significand().clone(), r.exponent(), bits))
            } else {
                BigFloat(f)
            }
        }
        Err(_) => BigFloat::zero(bits),
    }
}

impl BigFloat {
    /// 0（精度 `bits`）
    pub fn zero(bits: usize) -> Self {
        BigFloat(from_parts_bits(IBig::ZERO, 0, bits))
    }

    /// f64 の値（`bits` が 53 以上ならちょうど）。NaN・無限大は 0
    pub fn from_f64(x: f64, bits: usize) -> Self {
        match F::try_from(x) {
            Ok(f) if x.is_finite() => {
                let r = f.into_repr();
                BigFloat(from_parts_bits(r.significand().clone(), r.exponent(), bits))
            }
            _ => Self::zero(bits),
        }
    }

    /// $m \cdot 2^{e}$ を `bits` ビットに切り捨てた数
    pub fn from_parts(m: IBig, e: isize, bits: usize) -> Self {
        BigFloat(from_parts_bits(m, e, bits))
    }

    /// 10 進の文字列（`-0.7436438870371587`・`1.5e-20`・`+3`。負の記号は `−` も可）を、`bits` ビットに切り捨てて読む
    pub fn parse(s: &str, bits: usize) -> Result<Self, String> {
        let bad = || format!("数として読めません: {s}");
        let t = s.trim().replace('−', "-");
        let (neg, body) = match t.strip_prefix('-') {
            Some(b) => (true, b),
            None => (false, t.strip_prefix('+').unwrap_or(&t)),
        };
        let (num, exp) = match body.find(['e', 'E']) {
            Some(i) => (&body[..i], body[i + 1..].parse::<i64>().map_err(|_| bad())?),
            None => (body, 0),
        };
        let (int, frac) = num.split_once('.').unwrap_or((num, ""));
        if int.is_empty() && frac.is_empty() || !int.bytes().chain(frac.bytes()).all(|b| b.is_ascii_digit()) {
            return Err(bad());
        }
        // 値 = N · 10^E（N は小数点を取った数字の並び）
        let digits = format!("{int}{frac}");
        let n = UBig::from_str_radix(if digits.is_empty() { "0" } else { &digits }, 10).map_err(|_| bad())?;
        // 書いた指数（`e` の後）だけを見る（小数点以下の桁の数は文字列の長さで決まるので、桁の多い中心（K4）はそのまま読む）。
        // 指数が大きすぎる書き方（1e-999999999）で 10 の累乗を作って止まらないように
        if !(-10_000_000..=10_000_000).contains(&exp) {
            return Err(format!("指数が大きすぎます: {s}"));
        }
        let e10 = exp - frac.len() as i64;
        let bits = bits.clamp(1, MAX_BITS);
        let (mag, e2) = if e10 >= 0 {
            (n * UBig::from(10u8).pow(e10 as usize), 0isize)
        } else {
            // N / 10^k を、精度より 2 ビット多く取れるまでずらしてから割る（整数の割り算は切り捨て。切り捨ての重ねは切り捨て）
            let d = UBig::from(10u8).pow((-e10) as usize);
            let shift = (bits + 2 + d.bit_len()).saturating_sub(n.bit_len());
            ((n << shift) / d, -(shift as isize))
        };
        let m = IBig::from(mag);
        Ok(BigFloat(from_parts_bits(if neg { -m } else { m }, e2, bits)))
    }

    /// 10 進の文字列（小数点以下 `digits` 桁。四捨五入は 0 から遠い方へ。指数の形は使わない。負の数は `-`）
    pub fn to_decimal(&self, digits: usize) -> String {
        let r = self.0.repr();
        let neg = r.significand().sign() == Sign::Negative;
        let m = r.significand().clone().unsigned_abs();
        let e = r.exponent();
        let scaled = m * UBig::from(10u8).pow(digits);
        // |値| · 10^digits を整数に四捨五入
        let q = if e >= 0 {
            scaled << e as usize
        } else {
            let s = (-e) as usize;
            let half = (scaled >> (s - 1)) + UBig::ONE;
            half >> 1
        };
        let mut t = q.to_string();
        if t.len() <= digits {
            t = format!("{}{t}", "0".repeat(digits + 1 - t.len()));
        }
        let (a, b) = t.split_at(t.len() - digits);
        let body = if digits == 0 { a.to_string() } else { format!("{a}.{b}") };
        if neg && q != UBig::ZERO {
            format!("-{body}")
        } else {
            body
        }
    }

    /// 精度（ビット）
    pub fn bits(&self) -> usize {
        self.0.precision()
    }

    /// 仮数と指数（値 = 仮数 · 2^指数。テスト用）
    pub fn parts(&self) -> (IBig, isize) {
        let r = self.0.repr();
        (r.significand().clone(), r.exponent())
    }

    /// 2 つの精度の大きいほう
    fn prec(&self, o: &Self) -> usize {
        self.bits().max(o.bits())
    }

    /// 和（精度は 2 つの大きいほう。切り捨て）
    pub fn add(&self, o: &Self) -> Self {
        let p = self.prec(o);
        fit(ctx(p).add(self.0.repr(), o.0.repr()), p)
    }

    /// 差
    pub fn sub(&self, o: &Self) -> Self {
        let p = self.prec(o);
        fit(ctx(p).sub(self.0.repr(), o.0.repr()), p)
    }

    /// 積
    pub fn mul(&self, o: &Self) -> Self {
        let p = self.prec(o);
        fit(ctx(p).mul(self.0.repr(), o.0.repr()), p)
    }

    /// 2 乗
    pub fn sqr(&self) -> Self {
        let p = self.bits();
        fit(ctx(p).sqr(self.0.repr()), p)
    }

    /// 符号を変える（ちょうど）
    pub fn neg(&self) -> Self {
        BigFloat(-self.0.clone())
    }

    /// 比べる
    pub fn cmp(&self, o: &Self) -> Ordering {
        self.0.cmp(&o.0)
    }

    /// 0 か
    pub fn is_zero(&self) -> bool {
        self.0.repr().significand().is_zero()
    }

    /// 負か
    pub fn is_negative(&self) -> bool {
        self.0.repr().significand().is_negative()
    }

    /// f64 に（0 に向かって切り捨て。f64 の範囲の外は ±無限大・0）
    pub fn to_f64(&self) -> f64 {
        self.0.to_f64().value()
    }

    /// 指数を分けた形 $(m, e)$: 値 $= m \cdot 2^{e}$、$\lvert m\rvert \in [0.5, 1)$（0 なら (0, 0)）。f64 の範囲を超える深さでも指数があふれない（K2・K3）
    pub fn to_fexp(&self) -> (f64, i64) {
        let r = self.0.repr();
        let s = r.significand();
        if s.is_zero() {
            return (0.0, 0);
        }
        let a = s.clone().unsigned_abs();
        let len = a.bit_len();
        // 上の 53 ビットだけを f64 に（大きさで切り捨て。53 ビットなら f64 にちょうど入り、1 に丸め上がらない。符号は後で付ける）
        let (top, drop) = if len > 53 { (a >> (len - 53), len - 53) } else { (a, 0) };
        let m = u64::try_from(top).unwrap_or(0) as f64 / 2f64.powi(len.min(53) as i32);
        let m = if s.is_negative() { -m } else { m };
        (m, r.exponent() as i64 + drop as i64 + len.min(53) as i64)
    }
}

/// 幅 $w = m \cdot 10^{k}$ の表示範囲の中心を持つのに要るビット数: $\left\lceil \log_2 \frac{\max(\lvert c\rvert, 1)}{w} \right\rceil + 64$
/// （`center_log2` は $\log_2 \max(\lvert c\rvert, 1)$。0 でよい）
pub fn bits_for_width(width_mant: f64, width_exp: i32, center_log2: f64) -> usize {
    let lw = (width_mant.abs().max(1e-300)).log2() + f64::from(width_exp) * std::f64::consts::LOG2_10;
    let need = (center_log2.max(0.0) - lw).ceil();
    let need = if need.is_finite() { need.max(0.0) as usize } else { 0 };
    (need + MIN_BITS).clamp(MIN_BITS, MAX_BITS)
}

/// 幅 $w = m \cdot 10^{k}$ の位（$\lfloor \log_{10} w \rfloor$）。中心の文字列の小数点以下の桁数はここから決める
pub fn width_place(width_mant: f64, width_exp: i32) -> i64 {
    let m = width_mant.abs();
    if !(m > 0.0 && m.is_finite()) {
        return i64::from(width_exp);
    }
    i64::from(width_exp) + m.log10().floor() as i64
}

/// 中心の文字列の、幅の位より下に足す桁数（丸めの差は幅の $5 \times 10^{-7}$ 倍以下で、1 画素よりずっと小さい）
pub const CENTER_EXTRA_DIGITS: i64 = 6;

/// 小数の文字列の末尾の 0（と小数点）を消す（値は変わらない）
pub fn trim_zeros(s: &str) -> String {
    if !s.contains('.') {
        return s.to_string();
    }
    let t = s.trim_end_matches('0').trim_end_matches('.');
    if t == "-0" { "0".into() } else { t.to_string() }
}

/// 深い拡大の中心 (re, im) を、幅 $w = m \cdot 10^{k}$ を 1 とした量 (dx, dy) だけ動かした中心の 10 進の文字列（[`crate::deep_move`]）。
/// 小数点以下の桁数は幅の位 + [`CENTER_EXTRA_DIGITS`]（末尾の 0 は消す）
pub fn move_center(re: &str, im: &str, width_mant: f64, width_exp: i32, dx: f64, dy: f64) -> Result<(String, String), String> {
    if !(width_mant > 0.0 && width_mant.is_finite()) {
        return Err("幅が正の数ではありません".into());
    }
    // 中心の大きさ（ビット数を決める）は f64 の見当で足りる
    let big = re.trim().replace('−', "-").parse::<f64>().unwrap_or(0.0).abs().max(im.trim().replace('−', "-").parse::<f64>().unwrap_or(0.0).abs());
    let bits = bits_for_width(width_mant, width_exp, big.max(1.0).log2());
    let w = BigFloat::parse(&format!("{width_mant}e{width_exp}"), bits)?;
    let digits = (CENTER_EXTRA_DIGITS - width_place(width_mant, width_exp)).max(0) as usize;
    let one = |s: &str, d: f64| -> Result<String, String> {
        let c = BigFloat::parse(s, bits)?;
        let moved = if d == 0.0 || !d.is_finite() { c } else { c.add(&BigFloat::from_f64(d, bits).mul(&w)) };
        Ok(trim_zeros(&moved.to_decimal(digits)))
    };
    Ok((one(re, dx)?, one(im, dy)?))
}

/// 中心の文字列を、幅 $w$ の画面に出す桁数（小数点以下 = 幅の位 + `extra`）に四捨五入した文字列（[`crate::deep_format`]）
pub fn format_center(s: &str, width_mant: f64, width_exp: i32, extra: i64) -> Result<String, String> {
    let big = s.trim().replace('−', "-").parse::<f64>().unwrap_or(0.0).abs();
    let bits = bits_for_width(width_mant, width_exp, big.max(1.0).log2());
    let digits = (extra - width_place(width_mant, width_exp)).max(0) as usize;
    Ok(BigFloat::parse(s, bits)?.to_decimal(digits))
}
