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
#[test]
#[ignore = "#257: 端で √ の中身が 0 になる被積分関数に複素数の係数が掛かると、誤差の見積もりが目標に届かない"]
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
