//! 命令 1 つを、点の列でまとめて計算する所（[`super::Code`] の CHUNK の計算が使う）。
//!
//! 点ごとの分岐（べきの指数・四則の種類・割る数が実数か）を、列の外で 1 回だけ決める。
//! どれも、1 点ずつ計算する [`super::binop`] と**ビットまで同じ値**（足す順・掛ける順を変えない。FMA も使わない）。
//! `docs/perf/eval.md`、確かめは下のテスト

use super::{div, pow, real_integer_pow, C};
use crate::functions::Func;
use crate::parser::BinOp;

/// 整数の定数の指数か（べきを掛け算にする範囲。[`super::pow`] と同じ）
pub(super) fn whole_exponent(e: C) -> Option<i32> {
    (e.im == 0.0 && e.re.fract() == 0.0 && e.re.abs() <= 1024.0).then_some(e.re as i32)
}

/// 実数の列の整数乗（|e| ≤ 1024）。`powi`（compiler-rt の `__powidf2`）と同じ順で掛ける。
/// `powi` は関数の呼び出しになり、まとめて計算できない
pub(super) fn powi_real(a: &[f64], dst: &mut [f64], e: i32) {
    #[inline(always)]
    fn run<const N: usize>(x: &[f64; N], e: i32) -> [f64; N] {
        let mut square = *x;
        let mut out = [1.0; N];
        let mut left = e.unsigned_abs();
        loop {
            if left & 1 == 1 {
                for k in 0..N {
                    out[k] *= square[k];
                }
            }
            left >>= 1;
            if left == 0 {
                break;
            }
            for s in &mut square {
                *s *= *s;
            }
        }
        if e < 0 {
            for o in &mut out {
                *o = 1.0 / *o;
            }
        }
        out
    }
    let (xs, rest) = a.as_chunks::<8>();
    let (ds, tail) = dst.as_chunks_mut::<8>();
    for (d, x) in ds.iter_mut().zip(xs) {
        *d = run(x, e);
    }
    for (d, x) in tail.iter_mut().zip(rest) {
        [*d] = run(&[*x], e);
    }
}

/// 実数の列の、定数のべき（指数は [`whole_exponent`] でないもの）。底が負で実数にならない点があれば偽。
/// `partial` なら、そういう点だけ NaN にして続ける（[`super::mixed`]）
pub(super) fn pow_real(a: &[f64], dst: &mut [f64], e: f64, partial: bool) -> bool {
    if e.fract() == 0.0 {
        for (d, &x) in dst.iter_mut().zip(a) {
            *d = real_integer_pow(x, e);
        }
        return true;
    }
    // 底が 1 つでも負なら、ほかの点の powf（1 点 40 ns ほど）を計算する前にやめる
    if !partial && a.iter().any(|&x| !(x >= 0.0)) {
        return false;
    }
    let mut last = (u64::MAX, f64::NAN);
    for (d, &x) in dst.iter_mut().zip(a) {
        if x.to_bits() != last.0 {
            last = (x.to_bits(), if x >= 0.0 { x.powf(e) } else { f64::NAN });
        }
        *d = last.1;
    }
    true
}

/// 複素数の列の整数乗。`powi`（num-complex）と同じ順で掛ける
fn powi_complex(a: &[C], dst: &mut [C], e: i32) {
    macro_rules! each {
        ($f:expr) => {
            for (d, &z) in dst.iter_mut().zip(a) {
                *d = $f(z);
            }
        };
    }
    match e {
        0 => dst.fill(C::new(1.0, 0.0)),
        1 => dst.copy_from_slice(a),
        2 => each!(|z: C| z * z),
        3 => each!(|z: C| z * (z * z)),
        4 => each!(|z: C| {
            let s = z * z;
            s * s
        }),
        5 => each!(|z: C| {
            let s = z * z;
            z * (s * s)
        }),
        6 => each!(|z: C| {
            let s = z * z;
            s * (s * s)
        }),
        -1 => each!(|z: C| z.inv()),
        -2 => each!(|z: C| {
            let z = z.inv();
            z * z
        }),
        _ => each!(|z: C| z.powi(e)),
    }
}

/// 複素数の列の四則とべき。`fixed` は、`b` の列が全部同じ定数のときの、その値
pub(super) fn bin_complex(o: BinOp, a: &[C], b: &[C], fixed: Option<C>, dst: &mut [C]) {
    macro_rules! each {
        ($f:expr) => {
            for ((d, &x), &y) in dst.iter_mut().zip(a).zip(b) {
                *d = $f(x, y);
            }
        };
    }
    match (o, fixed) {
        (BinOp::Add, _) => each!(|x: C, y: C| x + y),
        (BinOp::Sub, _) => each!(|x: C, y: C| x - y),
        (BinOp::Mul, _) => each!(|x: C, y: C| x * y),
        (BinOp::Div, Some(c)) if c.im == 0.0 && c.re != 0.0 => each!(|x: C, _| C::new(x.re / c.re, x.im / c.re)),
        (BinOp::Div, _) => each!(div),
        (BinOp::Pow, Some(c)) if whole_exponent(c).is_some() => powi_complex(a, dst, c.re as i32),
        (BinOp::Pow, _) => each!(pow),
    }
}

/// 列ごとの計算と、[`super::all_finite`] の確かめを 1 回の走査でする（別の走査にすると、四則では確かめのほうが重かった）。
/// 値が全部有限なら真。有限でない値があっても、列は最後まで計算する。
/// 8 個を手元の配列に作ってから書く: 列に 1 つずつ書くと、大きな関数に埋め込まれたとき、書く先と読む列が重なるかもしれないと見て
/// 1 つずつの計算になる（前より 1 割遅かった）
#[inline(always)]
pub(super) fn map2_finite(a: &[f64], b: &[f64], dst: &mut [f64], f: impl Fn(f64, f64) -> f64) -> bool {
    let mut acc = [0.0f64; 8];
    let ((xs, x_rest), (ys, y_rest)) = (a.as_chunks::<8>(), b.as_chunks::<8>());
    let (ds, d_rest) = dst.as_chunks_mut::<8>();
    for ((d, x), y) in ds.iter_mut().zip(xs).zip(ys) {
        let v: [f64; 8] = std::array::from_fn(|k| f(x[k], y[k]));
        for k in 0..8 {
            acc[k] += v[k] * 0.0;
        }
        *d = v;
    }
    for (((d, &x), &y), s) in d_rest.iter_mut().zip(x_rest).zip(y_rest).zip(&mut acc) {
        *d = f(x, y);
        *s += *d * 0.0;
    }
    !acc.iter().sum::<f64>().is_nan()
}

/// 複素数の列の |z|・Re・Im（点ごとに関数を見分けない）。ほかの関数なら何もせずに偽。
/// 虚部の −0 は +0 とみなす（[`crate::functions::Func::call`] と同じ）
pub(super) fn call_complex(f: Func, a: &[C], dst: &mut [C]) -> bool {
    macro_rules! each {
        ($f:expr) => {
            for (d, z) in dst.iter_mut().zip(a) {
                *d = C::new($f(z), 0.0);
            }
        };
    }
    match f {
        Func::Abs => each!(|z: &C| z.norm()),
        Func::Re => each!(|z: &C| z.re),
        Func::Im => each!(|z: &C| z.im + 0.0),
        _ => return false,
    }
    true
}

/// 実数とみなせない値（[`super::real_ish`] でない、虚部が NaN でない数）が 1 つでもあるか
pub(super) fn any_unreal(vals: &[C]) -> bool {
    let mut found = false;
    for z in vals {
        found |= z.im.abs() > 1e-9 * z.re.abs().max(1.0);
    }
    found
}

/// [`map2_finite`] の、引数が 1 つの形
#[inline(always)]
pub(super) fn map1_finite(a: &[f64], dst: &mut [f64], f: impl Fn(f64) -> f64) -> bool {
    let mut acc = [0.0f64; 8];
    let ((xs, x_rest), (ds, d_rest)) = (a.as_chunks::<8>(), dst.as_chunks_mut::<8>());
    for (d, x) in ds.iter_mut().zip(xs) {
        let v: [f64; 8] = std::array::from_fn(|k| f(x[k]));
        for k in 0..8 {
            acc[k] += v[k] * 0.0;
        }
        *d = v;
    }
    for ((d, &x), s) in d_rest.iter_mut().zip(x_rest).zip(&mut acc) {
        *d = f(x);
        *s += *d * 0.0;
    }
    !acc.iter().sum::<f64>().is_nan()
}

#[cfg(test)]
mod tests {
    use super::super::{all_finite, binop, real_ish};
    use super::*;

    /// 端の値（±0・非正規数・あふれる手前・±∞・NaN）と、ふつうの値
    const SPECIAL: [f64; 21] = [
        0.0, -0.0, 1.0, -1.0, 0.5, -2.0, 3.7, -0.1, 1e-5, -7e3, 1e-200, -3e-310, 5e-324, 1e154, -2e200, f64::MAX, f64::MIN, 1.0000000000000002, f64::INFINITY,
        f64::NEG_INFINITY, f64::NAN,
    ];

    /// ビットまで同じか（NaN どうしは同じとみなす）
    fn same(a: f64, b: f64) -> bool {
        a.to_bits() == b.to_bits() || a.is_nan() && b.is_nan()
    }

    fn plane() -> Vec<C> {
        SPECIAL.iter().flat_map(|&x| SPECIAL.iter().map(move |&y| C::new(x, y))).collect()
    }

    fn same_columns(o: BinOp, a: &[C], b: &[C], fixed: Option<C>) {
        let mut got = vec![C::new(7.0, 7.0); a.len()];
        bin_complex(o, a, b, fixed, &mut got);
        for ((x, y), g) in a.iter().zip(b).zip(&got) {
            let w = binop(o, *x, *y);
            assert!(same(g.re, w.re) && same(g.im, w.im), "{o:?} {x:?} {y:?}: {g:?} でなく {w:?}");
        }
    }

    #[test]
    fn complex_columns_are_the_same_bits() {
        let a = plane();
        let constants: Vec<C> = [0.0, -0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 12.0, 33.0, 1024.0, 1025.0, 2.5, 0.5, -0.5, 1e-200, 1e160]
            .iter()
            .flat_map(|&v| [C::new(v, 0.0), C::new(-v, 0.0), C::new(v, -0.0), C::new(v, 1.5)])
            .collect();
        for o in [BinOp::Add, BinOp::Sub, BinOp::Mul, BinOp::Div, BinOp::Pow] {
            for &c in &constants {
                let b = vec![c; a.len()];
                same_columns(o, &a, &b, Some(c));
                same_columns(o, &a, &b, None);
            }
            for shift in [1, 22, 200] {
                let mut b = a.clone();
                b.rotate_left(shift);
                same_columns(o, &a, &b, None);
            }
        }
    }

    #[test]
    fn complex_parts_are_the_same_bits() {
        let a = plane();
        let mut got = vec![C::new(7.0, 7.0); a.len()];
        for f in [Func::Abs, Func::Re, Func::Im] {
            assert!(call_complex(f, &a, &mut got));
            for (z, g) in a.iter().zip(&got) {
                let w = f.eval1(*z);
                assert!(same(g.re, w.re) && same(g.im, w.im), "{f:?} {z:?}: {g:?} でなく {w:?}");
            }
        }
        assert!(!call_complex(Func::Conj, &a, &mut got));
    }

    #[test]
    fn real_powers_are_the_same_bits() {
        let a: Vec<f64> = SPECIAL.iter().copied().chain((0..40).map(|k| 0.37 * k as f64 - 6.1)).collect();
        for e in (-40..=40).chain([255, 256, 1000, 1023, 1024, -1024]) {
            for n in [a.len(), 1, 3, 8, 17] {
                let mut got = vec![7.0; n];
                powi_real(&a[..n], &mut got, e);
                assert!(a.iter().zip(&got).all(|(x, g)| same(*g, x.powi(e))), "{e}");
            }
        }
        for e in [0.5, -1.3, 1025.0, 1500.0, -2001.0, 1e17, f64::INFINITY] {
            let mut got = vec![7.0; a.len()];
            // 底に負の数・NaN があれば、整数でない指数では複素数の計算へ回す
            assert_eq!(pow_real(&a, &mut got, e, false), e.fract() == 0.0, "{e}");
            let plus: Vec<f64> = a.iter().copied().filter(|x| *x >= 0.0).collect();
            assert!(pow_real(&plus, &mut got[..plus.len()], e, false));
            for (x, g) in plus.iter().zip(&got) {
                assert!(same(*g, if e.fract() == 0.0 { real_integer_pow(*x, e) } else { x.powf(e) }), "{x} ^ {e}");
            }
        }
    }

    #[test]
    fn finite_check_with_the_values() {
        let calm: Vec<f64> = (0..300).map(|k| k as f64 * 0.7 - 90.0).collect();
        for n in [0usize, 1, 7, 8, 9, 64, 255, 256, 300] {
            for bad in [None, Some(0), Some(n / 2), Some(n.saturating_sub(1))] {
                for v in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                    let mut a = calm[..n].to_vec();
                    if let Some(x) = bad.and_then(|k| a.get_mut(k)) {
                        *x = v;
                    }
                    let mut two = vec![7.0; n];
                    let done = map2_finite(&a, &calm[..n], &mut two, |x, y| x * y);
                    assert_eq!(done, all_finite(&two));
                    assert!(two.iter().zip(&a).zip(&calm).all(|((d, x), y)| same(*d, x * y)));
                    let mut one = vec![7.0; n];
                    assert_eq!(map1_finite(&a, &mut one, |x| -x), all_finite(&a));
                    assert!(one.iter().zip(&a).all(|(d, x)| same(*d, -x)));
                }
            }
        }
    }

    #[test]
    fn unreal_values_are_found() {
        for z in plane() {
            // 虚部が NaN の値は、実数の式の約束では今のまま
            assert_eq!(any_unreal(&[C::new(1.0, 0.0), z]), !real_ish(z) && !z.im.is_nan(), "{z:?}");
        }
    }
}
