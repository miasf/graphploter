//! 特殊関数（複素数対応）。今後ここに増やしていく。

mod bessel;
mod elliptic;
mod expint;
mod gamma_ext;
mod grid_powers;
mod hyper;
mod ortho;
mod weierstrass_p;

pub use bessel::*;
pub use elliptic::*;
pub use expint::*;
pub use gamma_ext::*;
pub use hyper::*;
pub use ortho::*;
pub use weierstrass_p::*;

use num_complex::Complex64 as C;
use std::f64::consts::PI;

/// Lanczos 近似の係数（g = 7, n = 9）。倍精度でおよそ 15 桁の精度。
const LANCZOS_G: f64 = 7.0;
const LANCZOS_P: [f64; 9] = [
    0.999_999_999_999_809_9,
    676.520_368_121_885_1,
    -1_259.139_216_722_402_8,
    771.323_428_777_653_1,
    -176.615_029_162_140_6,
    12.507_343_278_686_905,
    -0.138_571_095_265_720_12,
    9.984_369_578_019_572e-6,
    1.505_632_735_149_311_6e-7,
];

/// ガンマ関数 Γ(z)。複素数全体で計算できる（極 z = 0, -1, -2, ... では無限大）。
///
/// - Re z < 1/2 では相反公式 Γ(z)Γ(1-z) = π / sin(πz) を使う
/// - それ以外は Lanczos 近似
pub fn gamma(z: C) -> C {
    // 実数なら実数だけで計算する（同じ式を複素数で計算するより何倍も速い。nCr・nPr・x! のグラフで効く）。
    // 極・桁あふれ（値が有限でない）ときは、今までどおり複素数で計算する
    if z.im == 0.0 {
        if let Some(v) = gamma_real(z.re) {
            return C::new(v, 0.0);
        }
        // 実数で桁あふれ（Γ(172)・100000!）: +∞（複素数の道では ∞ + NaN i・NaN + NaN i になり、画面が「値が実数になりません」と言っていた。#263）
        if z.re > 171.0 {
            return C::new(f64::INFINITY, 0.0);
        }
    }
    if z.re < 0.5 {
        // 極（0 以下の整数）。sin(πz) は丸め誤差でぴったり 0 にならないので先に判定する
        if z.im == 0.0 && z.re == z.re.round() {
            return C::new(f64::INFINITY, 0.0);
        }
        return PI / ((PI * z).sin() * gamma(1.0 - z));
    }
    let z = z - 1.0;
    let mut x = C::new(LANCZOS_P[0], 0.0);
    for (k, p) in LANCZOS_P.iter().enumerate().skip(1) {
        x += *p / (z + k as f64);
    }
    let t = z + LANCZOS_G + 0.5;
    let pw = t.powc(z + 0.5);
    if pw.re.is_finite() && pw.im.is_finite() {
        return (2.0 * PI).sqrt() * pw * (-t).exp() * x;
    }
    // t^(z + 1/2) だけが桁あふれする（Re z が 143 くらいから。Γ そのものは 171.6 くらいまで有限）: 半分の累乗に分けて、
    // e^(−t) で小さくしてから掛ける
    let half = t.powc((z + 0.5) / 2.0);
    (2.0 * PI).sqrt() * half * ((-t).exp() * half) * x
}

/// Γ(x)（実数）。[`gamma`] と同じ計算（相反公式と Lanczos 近似）を実数で行う。値が有限でなければ None
fn gamma_real(x: f64) -> Option<f64> {
    let v = if x < 0.5 {
        if x == x.round() {
            return None; // 極
        }
        match gamma_real(1.0 - x) {
            Some(g) => PI / ((PI * x).sin() * g),
            // Γ(1 − x) が桁あふれする（x < −170 くらい）: |Γ(x)| は 10⁻³⁰⁸ より小さく、0 になる
            None if 1.0 - x > 171.0 => 0.0,
            None => return None,
        }
    } else {
        let z = x - 1.0;
        let mut s = LANCZOS_P[0];
        for (k, p) in LANCZOS_P.iter().enumerate().skip(1) {
            s += *p / (z + k as f64);
        }
        let t = z + LANCZOS_G + 0.5;
        let pw = t.powf(z + 0.5);
        if pw.is_finite() {
            (2.0 * PI).sqrt() * pw * (-t).exp() * s
        } else {
            // t^(z + 1/2) だけが桁あふれする（[`gamma`] と同じ）
            let half = t.powf((z + 0.5) / 2.0);
            (2.0 * PI).sqrt() * half * ((-t).exp() * half) * s
        }
    };
    v.is_finite().then_some(v)
}

/// 1 / Γ(z)（極では 0）
pub fn rgamma(z: C) -> C {
    if z.re < 0.5 && z.im == 0.0 && z.re == z.re.round() {
        return C::new(0.0, 0.0);
    }
    // Γ が大きいと、複素数の割り算 1 / Γ が桁あふれで 0 や NaN になる（|Γ| > 10¹⁵⁴）ので、桁あふれしない割り算で。
    // Γ そのものが桁あふれする所は e^(−ln Γ)
    let g = gamma(z);
    if g.re.is_finite() && g.im.is_finite() {
        return crate::eval::div(C::new(1.0, 0.0), g);
    }
    (-gamma_ext::log_gamma(z)).exp()
}

/// 実数の整数なら、その値を返す
fn as_integer(z: C) -> Option<f64> {
    (z.im == 0.0 && z.re.fract() == 0.0 && z.re.abs() < 1e15).then_some(z.re)
}

/// 整数の積 (a+1)(a+2)…(a+k) / (1·2·…·k)^div をそのまま計算する（k が小さいとき用）
fn falling_product(n: f64, k: f64, divide_by_factorial: bool) -> f64 {
    let mut r = 1.0;
    let mut i = 1.0;
    while i <= k {
        r *= n - k + i;
        if divide_by_factorial {
            r /= i;
        }
        i += 1.0;
    }
    r
}

/// 整数 $0\le k\le n$ の二項係数を、整数の計算で正確に（`u128` に入る大きさだけ）
pub(crate) fn whole_binomial(n: u64, k: u64) -> Option<u128> {
    let k = k.min(n.checked_sub(k)?);
    let mut r: u128 = 1;
    for i in 1..=k {
        // 続いた i 個の整数の積は i! で割り切れるので、割り算はいつもちょうど
        r = r.checked_mul((n - k + i) as u128)? / i as u128;
    }
    Some(r)
}

/// 整数で直接掛け算する上限（これより大きいときはガンマ関数で計算する）
const DIRECT_LIMIT: f64 = 2000.0;

/// 二項係数 nCr = n! / (r! (n−r)!)。整数なら掛け算で正確に、それ以外はガンマ関数で計算する。
pub fn binomial(n: C, r: C) -> C {
    if let (Some(ni), Some(ri)) = (as_integer(n), as_integer(r)) {
        if ri < 0.0 {
            return C::new(0.0, 0.0);
        }
        if ni >= 0.0 {
            if ri > ni {
                return C::new(0.0, 0.0);
            }
            let k = ri.min(ni - ri);
            if k <= DIRECT_LIMIT {
                let v = falling_product(ni, k, true).round();
                // 掛け算の途中で 2^53 を超えうる大きさなら、小数の丸めで下の桁がずれるので、整数で
                if v * ni >= 9007199254740992.0 && ni < 9007199254740992.0 {
                    if let Some(v) = whole_binomial(ni as u64, k as u64) {
                        return C::new(v as f64, 0.0);
                    }
                }
                return C::new(v, 0.0);
            }
        } else {
            // n が負の整数: nCr = (−1)^r · (r−n−1)Cr
            let sign = if ri % 2.0 == 0.0 { 1.0 } else { -1.0 };
            return sign * binomial(C::new(ri - ni - 1.0, 0.0), r);
        }
    }
    // r が大きい整数なら、ガンマ関数が桁あふれする（nCr(1/2, 171) が 0 になる）ので、定義の積 n(n−1)…(n−r+1)/r! で
    if let Some(k) = as_integer(r).filter(|k| (140.0..=DIRECT_LIMIT).contains(k)) {
        return (0..k as usize).fold(C::new(1.0, 0.0), |v, j| v * (n - j as f64) / (j as f64 + 1.0));
    }
    // 実数なら、割り算も実数で（複素数の割り算は遅く、途中で桁あふれしやすい）。有限でなければ複素数で計算し直す
    if n.im == 0.0 && r.im == 0.0 {
        let v = gamma(n + 1.0).re / (gamma(r + 1.0).re * gamma(n - r + 1.0).re);
        if v.is_finite() {
            return C::new(v, 0.0);
        }
    }
    gamma(n + 1.0) * rgamma(r + 1.0) * rgamma(n - r + 1.0)
}

/// 順列の数 nPr = n! / (n−r)!。整数なら掛け算で正確に、それ以外はガンマ関数で計算する。
pub fn permutation(n: C, r: C) -> C {
    if let (Some(ni), Some(ri)) = (as_integer(n), as_integer(r)) {
        if ni >= 0.0 && ri >= 0.0 {
            if ri > ni {
                return C::new(0.0, 0.0);
            }
            if ri <= DIRECT_LIMIT {
                return C::new(falling_product(ni, ri, false), 0.0);
            }
        }
    }
    if n.im == 0.0 && r.im == 0.0 {
        let v = gamma(n + 1.0).re / gamma(n - r + 1.0).re;
        if v.is_finite() {
            return C::new(v, 0.0);
        }
    }
    gamma(n + 1.0) * rgamma(n - r + 1.0)
}

// ---------------------------------------------------------------------------
// ベータ関数・ディガンマ関数
// ---------------------------------------------------------------------------

/// ベータ関数 B(a, b) = Γ(a) Γ(b) / Γ(a + b)。
/// 実数は実数で（Γ(a) / Γ(a + b) を先に割って、桁あふれを避ける）、Γ が桁あふれする所（B(100, 100) = 2.2×10⁻⁶¹）は
/// exp(ln Γ(a) + ln Γ(b) − ln Γ(a + b))。複素数の割り算は桁あふれしない割り算で（#148。Γ(100) / Γ(101) が NaN になっていた）
pub fn beta(a: C, b: C) -> C {
    if a.im == 0.0 && b.im == 0.0 {
        let (x, y) = (a.re, b.re);
        if let (Some(gx), Some(gy), Some(gxy)) = (gamma_real(x), gamma_real(y), gamma_real(x + y)) {
            let v = if gx.abs() >= gy.abs() { gx / gxy * gy } else { gy / gxy * gx };
            if v.is_finite() && v != 0.0 {
                return C::new(v, 0.0);
            }
        }
        if x > 0.0 && y > 0.0 {
            let l = gamma_ext::log_gamma(a).re + gamma_ext::log_gamma(b).re - gamma_ext::log_gamma(a + b).re;
            return C::new(l.exp(), 0.0);
        }
    }
    let v = crate::eval::div(gamma(a) * gamma(b), gamma(a + b));
    if v.re.is_finite() && v.im.is_finite() && v != C::new(0.0, 0.0) {
        return v;
    }
    (gamma_ext::log_gamma(a) + gamma_ext::log_gamma(b) - gamma_ext::log_gamma(a + b)).exp()
}

/// ディガンマ関数 ψ(z) = Γ'(z) / Γ(z)。
/// Re z < 1/2 は相反公式 ψ(1 − z) − ψ(z) = π cot(πz)、それ以外は ψ(z) = ψ(z + 1) − 1/z で
/// z を大きくしてから漸近展開 ψ(z) ≈ ln z − 1/(2z) − Σ B₂ₖ / (2k z²ᵏ) を使う。
pub fn digamma(z: C) -> C {
    if z.re < 0.5 {
        if z.im == 0.0 && z.re == z.re.round() {
            return C::new(f64::NAN, f64::NAN); // 極（0 以下の整数）
        }
        return digamma(1.0 - z) - gamma_ext::reflection(z).0;
    }
    let mut z = z;
    let mut acc = C::new(0.0, 0.0);
    while z.norm_sqr() < 100.0 {
        acc -= 1.0 / z;
        z += 1.0;
    }
    let inv = crate::eval::div(C::new(1.0, 0.0), z);
    let z2 = inv * inv;
    // B₂/2, B₄/4, B₆/6, B₈/8, B₁₀/10, B₁₂/12
    let series = z2
        * (1.0 / 12.0
            - z2 * (1.0 / 120.0 - z2 * (1.0 / 252.0 - z2 * (1.0 / 240.0 - z2 * (1.0 / 132.0 - z2 * (691.0 / 32760.0))))));
    acc + z.ln() - 0.5 * inv - series
}

// ---------------------------------------------------------------------------
// 誤差関数
// ---------------------------------------------------------------------------

/// 誤差関数 erf(z) = (2/√π) ∫₀ᶻ e^(−t²) dt
pub fn erf(z: C) -> C {
    if use_erf_series(z) {
        erf_series(z)
    } else if z.re >= 0.0 {
        1.0 - erfc_cf(z)
    } else {
        -(1.0 - erfc_cf(-z))
    }
}

/// 相補誤差関数 erfc(z) = 1 − erf(z)
pub fn erfc(z: C) -> C {
    if use_erf_series(z) {
        1.0 - erf_series(z)
    } else if z.re >= 0.0 {
        erfc_cf(z)
    } else {
        2.0 - erfc_cf(-z)
    }
}

/// 級数を使うかどうか。級数の桁落ちはおよそ e^(2 (Re z)²) 倍なので、|Re z| が小さければ
/// |z| が大きくても級数を使う（虚軸の近くでは連分数の収束が悪い）
fn use_erf_series(z: C) -> bool {
    z.norm() <= 3.0 || z.re.abs() <= 2.5
}

/// erf の級数 (2/√π) Σ (−1)ⁿ z²ⁿ⁺¹ / (n! (2n + 1))（|z| が小さいとき）
fn erf_series(z: C) -> C {
    let z2 = z * z;
    let mut term = z; // (−1)ⁿ z²ⁿ⁺¹ / n!
    let mut sum = z;
    for n in 1..5000 {
        term *= -z2 / n as f64;
        let t = term / (2 * n + 1) as f64;
        sum += t;
        if t.norm() < 1e-17 * sum.norm() {
            break;
        }
    }
    sum * (2.0 / PI.sqrt())
}

/// erfc の連分数（Re z > 0 で |z| が大きいとき）:
/// erfc z = e^(−z²)/√π · 1 / (z + (1/2) / (z + 1 / (z + (3/2) / (z + 2 / (z + …)))))
fn erfc_cf(z: C) -> C {
    // 後ろから計算する（項の数は十分大きく取る）
    let mut f = z;
    for k in (1..300).rev() {
        f = z + (k as f64 / 2.0) / f;
    }
    (-z * z).exp() / (PI.sqrt() * f)
}

// ---------------------------------------------------------------------------
// ゼータ関数
// ---------------------------------------------------------------------------

/// sin(πz)。実部を最も近い整数 n との差 r（|r| ≤ 1/2。引き算は丸めなし）にしてから計算するので、
/// z が整数に近くても相対誤差が大きくならず、整数ではぴったり 0 になる。
/// sin(π(a + ib)) = sin(πa) cosh(πb) + i cos(πa) sinh(πb)、sin(πa) = (−1)ⁿ sin(πr)
pub(crate) fn sin_pi(z: C) -> C {
    let n = z.re.round();
    let r = z.re - n;
    let sign = if n.rem_euclid(2.0) == 0.0 { 1.0 } else { -1.0 };
    let (s, c) = ((PI * r).sin() * sign, (PI * r).cos() * sign);
    if z.im == 0.0 {
        return C::new(s, 0.0);
    }
    let b = PI * z.im;
    C::new(s * b.cosh(), c * b.sinh())
}

/// リーマンのゼータ関数 ζ(s)。
/// Re s ≥ 1/2 はボーウェインの方法（交代級数 η(s) を速く収束させる）、Re s < 1/2 は関数等式
/// ζ(s) = 2ˢ πˢ⁻¹ sin(πs/2) Γ(1 − s) ζ(1 − s) を使う。s = 1 は極。
pub fn zeta(s: C) -> C {
    if s == C::new(1.0, 0.0) {
        return C::new(f64::INFINITY, 0.0);
    }
    if s == C::new(0.0, 0.0) {
        return C::new(-0.5, 0.0); // 関数等式では 0 × ∞ になるので、値を直接返す
    }
    // 虚部が大きい所（臨界線の Im s = 200 など。#150）は、オイラー・マクローリンの和公式（フルヴィッツの ζ(s, 1)）。
    // ボーウェインの方法は係数が大きくなりすぎて NaN になり、関数等式も sin(πs/2) が桁あふれする
    if s.im.abs() > 40.0 {
        return gamma_ext::hurwitz_zeta(s, C::new(1.0, 0.0));
    }
    if s.re < 0.5 {
        // 負の偶数は自明な零点。Γ(1 − s) が桁あふれする所（s < −170 くらい）でも 0 × ∞ にしない
        if s.im == 0.0 && s.re / 2.0 == (s.re / 2.0).round() {
            return C::new(0.0, 0.0);
        }
        let two = C::new(2.0, 0.0);
        let pi = C::new(PI, 0.0);
        // sin(πs/2) は sin_pi で計算する。(PI * s / 2.0).sin() は π の丸め誤差が s/2 倍され、負の偶数の近くで
        // 0 からずれる（s = −40 で 10⁻¹⁵ ほど）。それに Γ(1 − s) ζ(1 − s) の大きな値が掛かる（#149）
        return two.powc(s) * pi.powc(s - 1.0) * sin_pi(s / 2.0) * gamma(1.0 - s) * zeta(1.0 - s);
    }
    // 項の数は、虚部が大きいほど増やす（ボーウェインの誤差の見積もりによる）
    let n = (50.0 + 1.3 * s.im.abs()).min(400.0) as usize;
    BORWEIN.with(|cache| {
        let mut cache = cache.borrow_mut();
        let (d, ln_k) = cache.entry(n).or_insert_with(|| borwein_coefficients(n));
        let dn = d[n];
        let mut sum = C::new(0.0, 0.0);
        // (k + 1)^(−s) = e^(−s ln(k + 1))
        grid_powers::each(s, ln_k, |k, power| {
            let sign = if k % 2 == 0 { 1.0 } else { -1.0 };
            sum += sign * (d[k] - dn) * power;
        });
        -sum / (dn * (1.0 - C::new(2.0, 0.0).powc(1.0 - s)))
    })
}

/// 項の数 n → (係数 d, ln(k + 1) の表)
type BorweinCache = std::collections::HashMap<usize, (Vec<f64>, Vec<f64>)>;

thread_local! {
    /// ボーウェインの方法の係数（項の数 n ごとに1回だけ計算して使い回す）
    static BORWEIN: std::cell::RefCell<BorweinCache> = std::cell::RefCell::new(BorweinCache::new());
}

/// 係数 d_k = n Σ_{i=0}^{k} (n + i − 1)! 4ⁱ / ((n − i)! (2i)!)（k = 0..n）と、ln(k + 1)（k = 0..n−1）。
/// 桁あふれを防ぐため対数で計算する
fn borwein_coefficients(n: usize) -> (Vec<f64>, Vec<f64>) {
    // ln(m!) の表
    let mut lf = vec![0.0f64; 2 * n + 1];
    for m in 1..lf.len() {
        lf[m] = lf[m - 1] + (m as f64).ln();
    }
    let mut d = vec![0.0f64; n + 1];
    let mut sum_i = 0.0f64;
    for (i, slot) in d.iter_mut().enumerate() {
        let log_t = lf[n + i - 1] - lf[n - i] - lf[2 * i] + i as f64 * 4f64.ln();
        sum_i += log_t.exp();
        *slot = n as f64 * sum_i;
    }
    let ln_k = (0..n).map(|k| ((k + 1) as f64).ln()).collect();
    (d, ln_k)
}

// ---------------------------------------------------------------------------
// ベッセル関数
// ---------------------------------------------------------------------------

/// 第1種ベッセル関数 J_ν(z)（ν も z も複素数でよい）
pub fn bessel_j(nu: C, z: C) -> C {
    bessel_series(nu, z, -1.0)
}

/// 第1種変形ベッセル関数 I_ν(z)
pub fn bessel_i(nu: C, z: C) -> C {
    // 虚軸の近く（|Im z| > |Re z|）では I は振動する J と同じなので、I_ν(z) = e^(±iνπ/2) J_ν(∓iz)（±Im z > 0）。
    // 級数は |z| が大きいと e^|z| ほどの項の打ち消し合いになる（I₄₀(−3 + 50i) が 10⁻³ ずれていた）
    if z.im.abs() > z.re.abs() && z.norm() > 10.0 {
        let s = z.im.signum();
        let i = C::new(0.0, 1.0);
        return (s * i * nu * (PI / 2.0)).exp() * bessel_j(nu, -s * i * z);
    }
    bessel_series(nu, z, 1.0)
}

/// J_ν（sign = −1）と I_ν（sign = +1）の共通の計算。
/// |z| が小さいときは級数 Σ (sign)ᵏ (z/2)^(2k+ν) / (k! Γ(k + ν + 1))、
/// J で |z| が大きいときは漸近展開を使う
fn bessel_series(nu: C, z: C, sign: f64) -> C {
    // ν が負の整数: J₋ₙ = (−1)ⁿ Jₙ、I₋ₙ = Iₙ
    if nu.im == 0.0 && nu.re < 0.0 && nu.re == nu.re.round() {
        let n = -nu.re;
        let f = if sign < 0.0 && n % 2.0 == 1.0 { -1.0 } else { 1.0 };
        return f * bessel_series(-nu, z, sign);
    }
    // 次数が大きく、級数の項がほとんど打ち消し合わない所（J₁₀₀(20)、J₁₀₀(1 + 30i)）は級数（#152）。
    // シュレーフリの積分は、答え（10⁻⁵⁹ や 10⁻⁴⁰）よりずっと大きい値の打ち消し合いで、丸め誤差だけが残っていた
    if nu.im == 0.0 && nu.re >= 2.0 && z.norm() <= 4.0 * (nu.re + 1.0).sqrt() + 4.0 {
        if let Some(v) = checked_series(nu, z, sign) {
            return v;
        }
    }
    // |z| ≤ ν の J は、ミラーの方法（下向きの漸化式。J は漸化式の劣勢な解なので、下向きは安定）。
    // 答えが小さい所では、シュレーフリの積分は絶対誤差 10⁻¹⁶ ほどしかない（J₁₀₀(45) ≈ 10⁻¹⁶ の相対誤差が 10⁻¹ だった）
    if sign < 0.0 && nu.im == 0.0 && nu.re >= 2.0 && nu.re <= 10_000.0 && z.norm() <= nu.re && z != C::new(0.0, 0.0) {
        if let Some(v) = bessel_j_miller(nu.re, z) {
            return v;
        }
    }
    if sign < 0.0 && z.re < 0.0 && z.norm() > 10.0 {
        // J_ν(w e^(iπs)) = e^(iπνs) J_ν(w)
        let (w, s) = bessel::reflect(z);
        return (C::new(0.0, PI * s) * nu).exp() * bessel_series(nu, w, sign);
    }
    // 虚軸の近くでは級数の項がほぼ同じ向き。積分の振動する尾を避ける。
    let near_imaginary = nu.im == 0.0 && nu.re.abs() <= 4.0 && z.re.abs() <= 0.5 * z.im.abs() && z.norm_sqr() <= 32.0 * 32.0;
    if sign < 0.0 && !near_imaginary && bessel::use_schlafli(nu, z) {
        // ν, z が実数なら実数だけで計算する（値が有限でなければ複素数で計算し直す）
        if nu.im == 0.0 && z.im == 0.0 {
            let j = bessel::schlafli(nu.re, z.re).0;
            if j.is_finite() {
                return C::new(j, 0.0);
            }
        }
        return bessel::schlafli(nu, z).0;
    }
    if sign < 0.0 && bessel::use_asymptotic(nu, z) {
        return bessel_j_asymptotic(nu, z);
    }
    if z == C::new(0.0, 0.0) {
        return if nu == C::new(0.0, 0.0) { C::new(1.0, 0.0) } else { C::new(0.0, 0.0) };
    }
    // ν が実数で z が正の実数なら、級数も実数だけで足す（値が有限でなければ複素数で計算し直す）
    if nu.im == 0.0 && z.im == 0.0 && z.re > 0.0 {
        let (nu, h) = (nu.re, z.re / 2.0);
        let h2 = sign * h * h;
        let mut term = power_over_gamma(C::new(h, 0.0), C::new(nu, 0.0)).re;
        let mut sum = term;
        for k in 1..500 {
            term *= h2 / (k as f64 * (nu + k as f64));
            sum += term;
            if term.abs() < 1e-17 * sum.abs() && k > 2 {
                break;
            }
        }
        if sum.is_finite() {
            return C::new(sum, 0.0);
        }
    }
    let h = z / 2.0;
    let h2 = sign * h * h;
    let mut term = power_over_gamma(h, nu);
    let mut sum = term;
    for k in 1..500 {
        term *= h2 / (k as f64 * (nu + k as f64));
        sum += term;
        if term.norm() < 1e-17 * sum.norm() && k > 2 {
            break;
        }
    }
    sum
}

/// ミラーの方法での J_ν(z)（実数の ν ≥ 2）。十分大きい次数 N から J_{k−1} = (2k/z) J_k − J_{k+1} で下げた列を、
/// μ = ν − ⌊ν⌋ の J_μ(z)・J_{μ+1}(z)（小さい次数なので、ふつうの計算で精度よく求まる）に合わせる
fn bessel_j_miller(nu: f64, z: C) -> Option<C> {
    let n = nu.floor();
    let mu = nu - n;
    let top = (nu + z.norm() + 30.0 + (40.0 * nu).sqrt()).ceil();
    let steps = (top - mu) as usize;
    // 次数 μ + k（k = steps..0）を下げていく。桁あふれしないよう、大きくなったら全体を縮める
    let (mut next, mut cur) = (C::new(0.0, 0.0), C::new(1e-300, 0.0));
    let mut at_nu = C::new(0.0, 0.0);
    let target = n as usize;
    if steps == target {
        at_nu = cur;
    }
    for k in (1..=steps).rev() {
        let order = mu + k as f64;
        let prev = 2.0 * order / z * cur - next;
        next = cur;
        cur = prev;
        if k - 1 == target {
            at_nu = cur;
        }
        if cur.norm() > 1e250 {
            cur /= 1e250;
            next /= 1e250;
            at_nu /= 1e250;
        }
    }
    // cur = 次数 μ、next = 次数 μ + 1 の（定数倍された）値。最小二乗で倍率を決める
    let (j0, j1) = (bessel_j(C::new(mu, 0.0), z), bessel_j(C::new(mu + 1.0, 0.0), z));
    let den = cur.norm_sqr() + next.norm_sqr();
    if !(den.is_finite() && den > 0.0) {
        return None;
    }
    let scale = (j0 * cur.conj() + j1 * next.conj()) / den;
    let v = scale * at_nu;
    (v.re.is_finite() && v.im.is_finite()).then_some(v)
}

/// J_ν（sign = −1）・I_ν（sign = +1）の級数。項の絶対値の和が答えの 10³ 倍を超える（打ち消し合いで桁が消える）なら None
fn checked_series(nu: C, z: C, sign: f64) -> Option<C> {
    let h = z / 2.0;
    let h2 = sign * h * h;
    let mut term = power_over_gamma(h, nu);
    let (mut sum, mut size) = (term, term.norm());
    for k in 1..1000 {
        term *= h2 / (k as f64 * (nu + k as f64));
        sum += term;
        size += term.norm();
        if term.norm() < 1e-17 * sum.norm() && k > 2 {
            break;
        }
    }
    (sum.re.is_finite() && sum.im.is_finite() && sum != C::new(0.0, 0.0) && size <= 1e3 * sum.norm()).then_some(sum)
}

/// h^ν / Γ(ν + 1)（ベッセル関数の級数の最初の項）。どちらかが桁あふれする所（ν = 100、h = 15i）は対数で
/// （#152。複素数の割り算が桁あふれして、I₁₀₀(1 + 30i) が 0 になっていた）
fn power_over_gamma(h: C, nu: C) -> C {
    let p = if nu.im == 0.0 && nu.re.fract() == 0.0 && nu.re.abs() <= 1024.0 { h.powi(nu.re as i32) } else { h.powc(nu) };
    let v = p * rgamma(nu + 1.0);
    if v.re.is_finite() && v.im.is_finite() && v != C::new(0.0, 0.0) {
        return v;
    }
    if h == C::new(0.0, 0.0) {
        return v;
    }
    (nu * h.ln() - gamma_ext::log_gamma(nu + 1.0)).exp()
}

/// J_ν(z) の漸近展開（|z| が大きいとき）
fn bessel_j_asymptotic(nu: C, z: C) -> C {
    let (p, q) = bessel::hankel_pq(nu, z);
    let w = z - nu * (PI / 2.0) - PI / 4.0;
    (2.0 / (PI * z)).sqrt() * (w.cos() * p - w.sin() * q)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: C, b: C, tol: f64) -> bool {
        (a - b).norm() <= tol * b.norm().max(1.0)
    }

    #[test]
    fn integer_zeta_recurrence_and_poles() {
        for m in 2..=4 {
            let s = C::new(m as f64, 0.0);
            for x in [0.0, -1.0, -16.0, -1e12] {
                assert!(!hurwitz_zeta(s, C::new(x, 0.0)).re.is_finite());
            }
            for x in [-1e6 - 0.5, -16.125, -0.25, 0.499, 0.5, 11.99, 12.0] {
                for y in [0.0, 0.01, -2.0, 240.0] {
                    let z = C::new(x, y);
                    let v = hurwitz_zeta(s, z);
                    let expected = hurwitz_zeta(s, z + 1.0) + 1.0 / z.powi(m);
                    assert!(close(v, expected, 2e-13), "{m} {z}: {v} {expected}");
                    assert!(close(v.conj(), hurwitz_zeta(s, z.conj()), 1e-14));
                }
            }
        }
        let one = C::new(1.0, 0.0);
        assert!(close(polygamma(one, one), one * (PI * PI / 6.0), 1e-15));
        let d = 2.0_f64.powi(-45);
        let near = C::new(-16.0 + d, 0.0);
        assert!(close(polygamma(one, near) * d * d, one, 1e-14));
        assert!(close(digamma(near) * d, -one, 2e-13));
        assert!(digamma(C::new(-100.5, 500.0)).re.is_finite());
    }

    #[test]
    fn decaying_hankel_half_order() {
        for y in [2.0, 12.0, 28.0, 400.0] {
            for x in [-1.0, 0.0, 1.0] {
                let z = C::new(x, y);
                let expected = -C::i() * (2.0 / (PI * z)).sqrt() * (C::i() * z).exp();
                let v = hankel(C::new(0.5, 0.0), z, 1.0);
                assert!((v - expected).norm() < 2e-13 * expected.norm());
                assert_eq!(v.conj(), hankel(C::new(0.5, 0.0), z.conj(), -1.0));
            }
        }
    }

    #[test]
    fn gamma_real() {
        // Γ(n) = (n-1)!
        assert!(close(gamma(C::new(5.0, 0.0)), C::new(24.0, 0.0), 1e-12));
        assert!(close(gamma(C::new(0.5, 0.0)), C::new(PI.sqrt(), 0.0), 1e-12));
        // Γ(-1/2) = -2√π
        assert!(close(gamma(C::new(-0.5, 0.0)), C::new(-2.0 * PI.sqrt(), 0.0), 1e-12));
    }

    #[test]
    fn gamma_complex() {
        // Γ(i) ≈ -0.15494982830181 - 0.49801566811836 i
        let g = gamma(C::new(0.0, 1.0));
        assert!(close(g, C::new(-0.154_949_828_301_810_7, -0.498_015_668_118_356), 1e-12));
    }

    #[test]
    fn combinatorics() {
        let r = |x: f64| C::new(x, 0.0);
        assert_eq!(binomial(r(5.0), r(2.0)), r(10.0));
        assert_eq!(binomial(r(52.0), r(5.0)), r(2_598_960.0));
        assert_eq!(binomial(r(3.0), r(5.0)), r(0.0));
        assert_eq!(binomial(r(-2.0), r(3.0)), r(-4.0)); // (−2)(−3)(−4)/3! = −4
        assert!(close(binomial(r(0.5), r(2.0)), r(-0.125), 1e-12));
        assert_eq!(permutation(r(5.0), r(2.0)), r(20.0));
        assert_eq!(permutation(r(5.0), r(0.0)), r(1.0));
        assert_eq!(permutation(r(2.0), r(5.0)), r(0.0));
        assert!(close(permutation(r(4.5), r(1.0)), r(4.5), 1e-12));
    }

    #[test]
    fn beta_digamma() {
        let r = |x: f64| C::new(x, 0.0);
        assert!(close(beta(r(2.0), r(3.0)), r(1.0 / 12.0), 1e-12));
        assert!(close(digamma(r(1.0)), r(-0.577_215_664_901_532_9), 1e-12));
        assert!(close(digamma(r(0.5)), r(-1.963_510_026_021_423_5), 1e-12));
        assert!(close(digamma(r(-0.5)), r(0.036_489_973_978_576_52), 1e-11));
        assert!(close(digamma(C::new(0.0, 1.0)), C::new(0.094_650_320_622_476_97, 2.076_674_047_468_581), 1e-11));
    }

    #[test]
    fn error_function() {
        let r = |x: f64| C::new(x, 0.0);
        assert!(close(erf(r(0.5)), r(0.520_499_877_813_046_5), 1e-13));
        assert!(close(erf(r(3.5)), r(0.999_999_256_901_627_7), 1e-13));
        assert!(close(erf(r(-4.0)), r(-0.999_999_984_582_742_1), 1e-13));
        assert!(close(erfc(r(5.0)), r(1.537_459_794_428_034_8e-12), 1e-10));
        assert!(close(erf(C::new(1.0, 1.0)), C::new(1.316_151_281_697_947_7, 0.190_453_469_237_834_7), 1e-12));
        assert!(close(erf(C::new(3.0, 2.0)), C::new(0.998_963_278_856_817_3, -0.000_011_546_724_379_290_6), 1e-11));
    }

    #[test]
    fn zeta_function() {
        let r = |x: f64| C::new(x, 0.0);
        assert!(close(zeta(r(2.0)), r(PI * PI / 6.0), 1e-12));
        assert!(close(zeta(r(3.0)), r(1.202_056_903_159_594_2), 1e-12));
        assert!(close(zeta(r(0.0)), r(-0.5), 1e-12));
        assert!(close(zeta(r(-1.0)), r(-1.0 / 12.0), 1e-11));
        assert!(close(zeta(r(0.5)), r(-1.460_354_508_809_586_8), 1e-11));
        // 最初の非自明な零点 1/2 + 14.1347…i
        assert!(zeta(C::new(0.5, 14.134_725_141_734_693)).norm() < 1e-8);
        assert!(!zeta(r(1.0)).norm().is_finite());
    }

    #[test]
    fn bessel() {
        let r = |x: f64| C::new(x, 0.0);
        assert!(close(bessel_j(r(0.0), r(1.0)), r(0.765_197_686_557_966_6), 1e-13));
        assert!(close(bessel_j(r(1.0), r(2.5)), r(0.497_094_102_464_274_1), 1e-13));
        assert!(close(bessel_j(r(0.0), r(10.0)), r(-0.245_935_764_451_348_3), 1e-11));
        assert!(close(bessel_j(r(0.0), r(30.0)), r(-0.086_367_983_581_040_2), 1e-7));
        assert!(close(bessel_j(r(0.5), r(1.0)), r((2.0 / PI).sqrt() * 1f64.sin()), 1e-13));
        assert!(close(bessel_j(r(-1.0), r(2.5)), r(-0.497_094_102_464_274_1), 1e-13));
        assert!(close(bessel_i(r(0.0), r(1.0)), r(1.266_065_877_752_008_4), 1e-13));
        assert!(close(bessel_j(r(2.0), r(0.0)), r(0.0), 1e-15));
    }

    #[test]
    fn gamma_pole() {
        assert!(!gamma(C::new(-2.0, 0.0)).norm().is_finite());
    }
}
