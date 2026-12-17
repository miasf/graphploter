//! 変数の端の半無限の積分（$\int_{-\infty}^{x}$・$\int_{x}^{\infty}$）の値。2026-12-17 に文書 22 の RC7 の作業者が見つけた（#363）。
//! 値は Wolfram で確かめた: $\int_{-\infty}^{x} e^{-t^2}\,dt = \frac{\sqrt\pi}{2}(1 + \operatorname{erf} x)$

use graph_core::eval::{Params, Program};
use graph_core::expand;

/// 式を x の関数として展開・命令列にした値（実数でなければ NaN）
fn values(src: &str, xs: &[f64]) -> Vec<f64> {
    let params = Params::new();
    let _d = expand::install(expand::Defs::parse("", &params));
    let e = graph_core::parser::parse(src).unwrap_or_else(|e| panic!("{src}: {e}"));
    let e = expand::expand(&e, &params).unwrap_or_else(|e| panic!("{src}: {e}"));
    let p = Program::compile_with(&e, &["x"], &params).unwrap_or_else(|e| panic!("{src}: {e}"));
    let mut out = vec![num_complex::Complex64::new(0.0, 0.0); xs.len()];
    p.eval_batch(&[xs], &mut out);
    out.iter().map(|c| if c.im == 0.0 { c.re } else { f64::NAN }).collect()
}

/// 端が数の積分の値（今も正しい道。erf の近似式より正確）
fn constant(src: &str) -> f64 {
    graph_core::equation::eval_constant(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
#[ignore = "#363: 変数の端の半無限の積分が、被積分関数の山が区間の真ん中に来ない x で値なし"]
fn half_infinite_integrals_have_values_everywhere() {
    let xs: Vec<f64> = (-30..=30).map(|k| k as f64 * 0.1).collect();
    for (src, constant_of) in [
        ("@int(t,-∞,x) e^(-t^2)", "@int(t,-∞,{x}) e^(-t^2)"),
        ("@int(t,x,∞) e^(-t^2)", "@int(t,{x},∞) e^(-t^2)"),
    ] {
        let vs = values(src, &xs);
        for (&x, v) in xs.iter().zip(vs) {
            let want = constant(&constant_of.replace("{x}", &format!("({x})")));
            assert!((v - want).abs() <= 1e-8, "{src}（x = {x}）: {v}（正しくは {want}）");
        }
    }
}

/// 今も正しいもの（端が数の積分・x ≤ 0 の側）
#[test]
fn constant_bounds_and_the_good_side() {
    assert!((constant("@int(t,-∞,1) e^(-t^2)") - 1.6330510582651852).abs() < 1e-9);
    let vs = values("@int(t,-∞,x) e^(-t^2)", &[-2.0, -0.3, 0.0]);
    assert!((vs[2] - std::f64::consts::PI.sqrt() / 2.0).abs() < 1e-9, "{vs:?}");
    assert!(vs.iter().all(|v| v.is_finite()), "{vs:?}");
}
