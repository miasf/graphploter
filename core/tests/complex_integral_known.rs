//! 複素積分の、まだ直していない不具合（GitHub の issue の番号つき。直したら `#[ignore]` を外す）。

use graph_core::eval::{Params, Program};
use graph_core::parser::parse;
use num_complex::Complex64 as C;
use std::f64::consts::PI;

fn cval(src: &str) -> Result<C, String> {
    let e = graph_core::expand::expand(&parse(src).map_err(|e| e.to_string())?, &Default::default())?;
    let p = Program::compile_with(&e, &[], &Params::new())?;
    let mut o = [C::new(0.0, 0.0)];
    p.eval_batch(&[], &mut o);
    Ok(o[0])
}

/// 端で $\sqrt{\ }$ の中身が 0 になる被積分関数に、複素数の係数が掛かると、誤差の見積もりが目標に届かない（Z5 の作業者が見つけた。2026-12-10）。
/// $\int_0^{2\pi} \sqrt{1 - t/(2\pi)}\,(1 + i)\,dt = (1 + i)\,\tfrac{4\pi}{3}$。係数の無い $\sqrt{2\pi - t}$ は通る。
/// このため、内へ巻くらせん $(1 - t/2\pi)e^{it}$ に沿った $\sqrt z$ の積分（Z5）も値が出ない
/// 2026-12-11 に直した（文書 8 の CF0）: 式の計算の複素数の割り算が、実数で割るときも $(ac+bd)/c^2$ で $t/2\pi$ を 1 ulp ずらし、
/// 端の打ち消し合い $1 - t/2\pi$ で相対誤差 10⁻⁶ になっていた（`core/src/eval.rs` の `div`）
#[test]
fn sqrt_endpoint_with_complex_factor() {
    let want = C::new(1.0, 1.0) * (4.0 * PI / 3.0);
    let v = cval("@int(t, 0, 2 pi)(sqrt(1 - t/(2 pi)) * (1 + i))").unwrap_or_else(|e| panic!("{e}"));
    assert!((v - want).norm() <= 1e-9 * want.norm(), "{v}（正解 {want}）");
}

/// 比べ: 係数の無い形は今も通る
#[test]
fn sqrt_endpoint_without_factor() {
    let want = C::new(2.0 / 3.0 * (2.0 * PI).powf(1.5), 0.0);
    let v = cval("@int(t, 0, 2 pi)(sqrt(2 pi - t))").unwrap_or_else(|e| panic!("{e}"));
    assert!((v - want).norm() <= 1e-9 * want.norm(), "{v}（正解 {want}）");
}

/// 数値の留数 `@res` が、極の近くで分母が打ち消し合う式で値を出さない（文書 8 の CF0 の作業者が見つけた。2026-12-11）。
/// $1-\cos z$ は $\lvert z\rvert \lesssim 10^{-8}$ で丸めて 0 になり、偽の特異点がたくさん見つかって留数の円が小さくなりすぎる、と見ている。
/// 厳密値の道はローラン展開で求められるが、照らし合わせる数値が無いので出せない
#[test]
#[ignore = "#274: 数値の留数が、極の近くで分母が打ち消し合う式（z/(1−cos z) など）で値を出さない"]
fn residue_with_cancelling_denominator() {
    for (src, want) in [
        ("@res(z,0) z/(1-cos(z))", 2.0),
        ("@res(z,0) 1/(z(1-cos(z)))", 1.0 / 6.0),
        ("@res(z,0) 1/(e^z-1-z)", -2.0 / 3.0),
        ("@res(z,0) 1/(z-sin(z))", 0.3),
        ("@res(z,2 pi) z/(1-cos(z))", 2.0),
    ] {
        let v = cval(src).unwrap_or_else(|e| panic!("{src}: {e}"));
        assert!((v - C::new(want, 0.0)).norm() <= 1e-9, "{src}: {v}（正解 {want}）");
    }
}
