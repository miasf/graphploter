//! 格子の上の $k^{-s}$（$s=\sigma+it$）を、行と列で 1 回ずつだけ計算する（`docs/perf/frames.md`）。
//!
//! $k^{-s}=e^{-\sigma\ln k}\,(\cos(-t\ln k)+i\sin(-t\ln k))$ の、大きさは $\sigma$ だけ、向きは $t$ だけで決まる。図の格子では同じ $\sigma$・同じ $t$ の点が
//! 何十も並ぶので、$\zeta(s)$ の和の指数関数・三角関数を、点ごとでなく格子の線ごとに計算する。
//! 掛け算の順は [`num_complex::Complex::exp`] と同じで、値は**ビットまで同じ**（下のテスト）。
//! 格子に乗らない点でも、覚える手間（配列への書き込み）だけで、計算の回数は増えない。

use num_complex::Complex64 as C;
use std::cell::RefCell;

/// 覚えておく線の数（σ・t のそれぞれ）。1 本は項の数（50〜100 ほど）だけの数
const SLOTS: usize = 512;

/// 線 1 本: 座標と項の数・k ごとの値
struct Line<T> {
    at: (u64, usize),
    values: Vec<T>,
}

struct Lines {
    sizes: Vec<Line<f64>>,
    turns: Vec<Line<(f64, f64)>>,
}

thread_local! {
    static LINES: RefCell<Lines> = const { RefCell::new(Lines { sizes: Vec::new(), turns: Vec::new() }) };
}

/// 覚えてあれば使い、無ければ計算して同じ場所に書く
fn line<'a, T>(lines: &'a mut Vec<Line<T>>, v: f64, ln: &[f64], make: impl Fn(f64) -> T) -> &'a [T] {
    if lines.is_empty() {
        lines.extend((0..SLOTS).map(|_| Line { at: (0, 0), values: Vec::new() }));
    }
    let at = (v.to_bits(), ln.len());
    // 等間隔の座標が同じ場所に重ならないように、桁を混ぜる
    let slot = &mut lines[(at.0.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 55) as usize];
    if slot.at != at || slot.values.is_empty() {
        slot.at = at;
        slot.values.clear();
        slot.values.extend(ln.iter().map(|l| make(v * l)));
    }
    &slot.values
}

/// `f(k, (k + 1)^(−s))` を k の順に呼ぶ。`ln` は ln(k + 1) の表
pub(super) fn each(s: C, ln: &[f64], mut f: impl FnMut(usize, C)) {
    // 有限でない s の約束は、複素数の指数関数に任せる
    if !(s.re.is_finite() && s.im.is_finite()) {
        ln.iter().enumerate().for_each(|(k, l)| f(k, (-s * *l).exp()));
        return;
    }
    LINES.with(|l| {
        let l = &mut *l.borrow_mut();
        let sizes = line(&mut l.sizes, -s.re, ln, f64::exp);
        let turns = line(&mut l.turns, -s.im, ln, |a| (a.cos(), a.sin()));
        for (k, (r, (c, s))) in sizes.iter().zip(turns).enumerate() {
            f(k, C::new(r * c, r * s));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_bits_as_the_complex_exponential() {
        let ln: Vec<f64> = (0..97).map(|k| f64::from(k + 1).ln()).collect();
        // 格子（2 回目は覚えた線）と、格子に乗らない点
        let mut points: Vec<C> = Vec::new();
        for _ in 0..2 {
            for i in 0..40 {
                for j in 0..40 {
                    points.push(C::new(0.5 + 0.173 * f64::from(i), -19.3 + 0.97 * f64::from(j)));
                }
            }
        }
        points.extend((0..3000).map(|k| C::new(0.5 + (f64::from(k) * 0.7321).sin().abs() * 30.0, (f64::from(k) * 1.37).cos() * 40.0)));
        points.extend([C::new(0.5, 0.0), C::new(1.0, -0.0), C::new(600.0, 3.0)]);
        for s in points {
            each(s, &ln, |k, got| {
                let want = (-s * ln[k]).exp();
                assert_eq!((got.re.to_bits(), got.im.to_bits()), (want.re.to_bits(), want.im.to_bits()), "s={s} k={k}");
            });
        }
    }
}
