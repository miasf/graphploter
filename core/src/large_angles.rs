//! 大きな角（$\lvert x\rvert\ge2^{20}$）の $\sin$・$\cos$（WASM だけ。`docs/perf/frames.md`）。
//!
//! $\sum_na^n\cos(b^n\pi x)$・$\sin\frac1x$ のように角がとても大きくなる式では、標準の数学関数の、角を $\frac\pi2$ の倍数だけ減らす計算
//! （24 ビットずつの掛け算を何度も重ねる）が時間の 7 割だった。ここでは $\frac2\pi$ の 2 進展開のうち、答えに効く 320 ビットとの積を、
//! 64 ビットずつ 5 回の掛け算で求める。減らした後の多項式は標準の関数（musl・FreeBSD の msun）と同じ。
//!
//! 誤差は 1 ulp 以内（下のテスト）。減らした角は 100 ビット以上の精度で持つので、角が $\frac\pi2$ の倍数のすぐそばでも桁は落ちない。
//! ネイティブの版は、OS の数学関数がもう速いので使わない。

use std::f64::consts::FRAC_PI_2;

/// これより小さい角は、標準の関数のまま（そちらも速い道を通る）
const LARGE: f64 = 1048576.0;

/// $\frac2\pi$ の小数部分の 2 進展開（64 ビットずつ、上から）
const TWO_OVER_PI: [u64; 24] = [
    0xa2f9836e4e441529, 0xfc2757d1f534ddc0, 0xdb6295993c439041, 0xfe5163abdebbc561, 0xb7246e3a424dd2e0, 0x06492eea09d1921c, 0xfe1deb1cb129a73e, 0xe88235f52ebb4484,
    0xe99c7026b45f7e41, 0x3991d639835339f4, 0x9c845f8bbdf9283b, 0x1ff897ffde05980f, 0xef2f118b5a0a6d1f, 0x6d367ecf27cb09b7, 0x4f463f669e5fea2d, 0x7527bac7ebe5f17b,
    0x3d0739f78a5292ea, 0x6bfb5fb11f8d5d08, 0x56033046fc7b6bab, 0xf0cfbc209af4361d, 0xa9e391615ee61b08, 0x6599855f14a06840, 0x8dffd8804d732731, 0x06061556ca73a8c9,
];
/// $\frac\pi2$ の、倍精度で入りきらない残り
const FRAC_PI_2_TAIL: f64 = 6.123233995736766e-17;

/// 2 つの数の積と、その丸めの誤差（FMA を使わない。WASM に無い）
fn product(a: f64, b: f64) -> (f64, f64) {
    let split = |v: f64| {
        let t = 134217729.0 * v;
        let hi = t - (t - v);
        (hi, v - hi)
    };
    let p = a * b;
    let ((ah, al), (bh, bl)) = (split(a), split(b));
    (p, ((ah * bh - p) + ah * bl + al * bh) + al * bl)
}

/// $x=n\frac\pi2+y_0+y_1$、$\lvert y_0\rvert\le\frac\pi4$ の n（4 で割った余り）と y。x は有限で $\lvert x\rvert\ge2^{20}$
fn reduce(x: f64) -> (u32, f64, f64) {
    let bits = x.to_bits();
    let k = ((bits >> 52) & 0x7ff) as i32 - 1075;
    let m = (bits & ((1 << 52) - 1)) | (1 << 52);
    // m·2^k·(2/π) を 4 で割った余り。2/π の初めの k − 2 ビットは、4 の倍数にしかならないので飛ばす
    let skip = (k - 2).max(0) as usize;
    let (word, shift) = (skip / 64, skip % 64);
    let at = |i: usize| TWO_OVER_PI.get(i).copied().unwrap_or(0);
    let window = |i: usize| if shift == 0 { at(word + i) } else { at(word + i) << shift | at(word + i + 1) >> (64 - shift) };
    // 積の下 320 ビット + 上（下の桁から）
    let mut p = [0u64; 6];
    let mut carry = 0u64;
    for i in 0..5 {
        let t = m as u128 * window(4 - i) as u128 + carry as u128;
        p[i] = t as u64;
        carry = (t >> 64) as u64;
    }
    p[5] = carry;
    // 整数の部分の下の 2 ビットが、p[4] の上の 2 ビットに来るようにずらす
    let down = (2 - k).max(0) as u32;
    let top = |i: usize| if down == 0 { p[i] } else { p[i] >> down | p[i + 1] << (64 - down) };
    let (a, b, c) = (top(4), top(3), top(2));
    let mut n = (a >> 62) as u32;
    // 小数の部分（上から 190 ビット）
    let mut f = [a << 2 | b >> 62, b << 2 | c >> 62, c << 2];
    let over = f[0] >> 63 == 1;
    if over {
        // 1/2 以上なら、次の倍数から負の側に測る
        n = (n + 1) & 3;
        let (z, more) = (!f[2]).overflowing_add(1);
        let (y, more) = (!f[1]).overflowing_add(u64::from(more));
        f = [(!f[0]).wrapping_add(u64::from(more)), y, z];
    }
    // 初めの 0 のビットを詰めて、53 ビットずつ 2 つの数に
    let mut lead = 0u32;
    while f[0] == 0 && lead < 128 {
        f = [f[1], f[2], 0];
        lead += 64;
    }
    let z = f[0].leading_zeros().min(63);
    if z > 0 {
        f = [f[0] << z | f[1] >> (64 - z), f[1] << z | f[2] >> (64 - z), f[2] << z];
    }
    let scale = f64::from_bits(((1023 - 64 - (lead + z) as i64) as u64) << 52);
    let hi = (f[0] >> 11) as f64 * 2048.0;
    let lo = ((f[0] & 0x7ff) << 42 | f[1] >> 22) as f64 * 2f64.powi(-42);
    let (q, rest) = product(hi, FRAC_PI_2);
    let tail = rest + (hi * FRAC_PI_2_TAIL + lo * FRAC_PI_2);
    let y0 = q + tail;
    let y1 = tail - (y0 - q);
    let sign = if over != (x < 0.0) { -scale } else { scale };
    (if x < 0.0 { n.wrapping_neg() & 3 } else { n }, y0 * sign, y1 * sign)
}

/// $\cos(x+y)$、$\lvert x\rvert\le\frac\pi4$（msun の `__cos`）
fn cos_near(x: f64, y: f64) -> f64 {
    const C: [f64; 6] = [4.16666666666666019037e-02, -1.38888888888741095749e-03, 2.48015872894767294178e-05, -2.75573143513906633035e-07, 2.08757232129817482790e-09, -1.13596475577881948265e-11];
    let z = x * x;
    let w = z * z;
    let r = z * (C[0] + z * (C[1] + z * C[2])) + w * w * (C[3] + z * (C[4] + z * C[5]));
    let half = 0.5 * z;
    let w = 1.0 - half;
    w + (((1.0 - w) - half) + (z * r - x * y))
}

/// $\sin(x+y)$、$\lvert x\rvert\le\frac\pi4$（msun の `__sin`）
fn sin_near(x: f64, y: f64) -> f64 {
    const S: [f64; 6] = [-1.66666666666666324348e-01, 8.33333333332248946124e-03, -1.98412698298579493134e-04, 2.75573137070700676789e-06, -2.50507602534068634195e-08, 1.58969099521155010221e-10];
    let z = x * x;
    let w = z * z;
    let r = S[1] + z * (S[2] + z * S[3]) + z * w * (S[4] + z * S[5]);
    let v = z * x;
    x - ((z * (0.5 * y - v * r) - y) - v * S[0])
}

/// 大きな角の (sin, cos)
fn pair(x: f64) -> (f64, f64) {
    let (n, y0, y1) = reduce(x);
    let (s, c) = (sin_near(y0, y1), cos_near(y0, y1));
    match n {
        0 => (s, c),
        1 => (c, -s),
        2 => (-s, -c),
        _ => (-c, s),
    }
}

const ON: bool = cfg!(target_arch = "wasm32");

/// [`f64::sin`]
#[inline]
pub(crate) fn sin(x: f64) -> f64 {
    if ON && x.abs() >= LARGE && x.is_finite() { pair(x).0 } else { x.sin() }
}

/// [`f64::cos`]
#[inline]
pub(crate) fn cos(x: f64) -> f64 {
    if ON && x.abs() >= LARGE && x.is_finite() { pair(x).1 } else { x.cos() }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 最後の桁いくつ分の差か
    fn ulps(a: f64, b: f64) -> u64 {
        let key = |v: f64| if v < 0.0 { -((v.to_bits() & !(1 << 63)) as i64) } else { v.to_bits() as i64 };
        key(a).abs_diff(key(b))
    }

    #[test]
    fn within_one_ulp_of_the_standard_functions() {
        let mut seed = 1u64;
        let mut next = || {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            seed
        };
        let mut xs: Vec<f64> = vec![LARGE, 1e22, f64::MAX, -f64::MAX, 2f64.powi(53), 2f64.powi(120), -2f64.powi(1000), 1e300];
        // どの大きさの角でも
        for e in 1043..2047u64 {
            for _ in 0..40 {
                let r = next();
                xs.push(f64::from_bits((r & (1 << 63)) | e << 52 | r >> 12));
            }
        }
        // π/2 の倍数にとても近い角（桁が落ちやすい。Muller の本の最悪の例 6381956970095103·2^797 も）
        xs.push(6381956970095103.0 * 2f64.powi(797));
        xs.extend((0..20_000).map(|k| ((700_000 + 977 * k) as f64) * FRAC_PI_2));
        for x in xs {
            let (s, c) = pair(x);
            // 0 のすぐそばでは、比べる側（OS の関数）の角の誤差 10⁻³³ ほどが見える
            let near = |a: f64, b: f64| ulps(a, b) <= 1 || (a - b).abs() < 1e-30;
            assert!(near(s, x.sin()) && near(c, x.cos()), "{x:e}: {s:e} {:e}, {c:e} {:e}", x.sin(), x.cos());
        }
    }

    #[test]
    fn values_known_to_many_digits() {
        // sin(10²²) = −0.8522008497671888…、cos(10²²) = 0.5232147853951389…
        let (s, c) = pair(1e22);
        assert!((s + 0.852_200_849_767_188_8).abs() < 2e-16 && (c - 0.523_214_785_395_138_9).abs() < 2e-16);
        assert_eq!((pair(-1e22).0, pair(-1e22).1), (-s, c));
        // π/2 の倍数に倍精度でいちばん近い角 6381956970095103·2⁷⁹⁷ の cos（高い精度で計算した値）
        assert!(ulps(pair(6381956970095103.0 * 2f64.powi(797)).1, -4.687_165_924_254_627_6e-19) <= 1);
    }
}
