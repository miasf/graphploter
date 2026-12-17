//! 実数の n 乗根（#165）: `\sqrt[n]{x}`（計算エンジンでは `surd(x, n)`）と `cbrt(x)` は、n が奇数で中身が実数なら実数の根。
//! `x^(1/3)`・i のある行・複素数の中身は、今までどおり主値。値・実数だけの道・区間演算・微分・GLSL・厳密値・積分で同じ根になること
use graph_core::eval::{GlslOptions, Program};
use graph_core::interval::Interval;
use graph_core::parser::parse;
use graph_core::{definitions, plot};
use num_complex::Complex64 as C;

fn prog(src: &str, vars: &[&str]) -> Program {
    Program::compile(&parse(src).unwrap(), vars).unwrap()
}

/// 定数の式の値（複素数）
fn value(src: &str) -> C {
    let p = prog(src, &[]);
    let mut out = [C::new(0.0, 0.0)];
    p.eval_batch(&[], &mut out);
    out[0]
}

fn near(a: C, b: C) -> bool {
    (a - b).norm() <= 1e-12 * b.norm().max(1.0)
}

#[test]
fn odd_roots_of_negative_numbers_are_real() {
    assert_eq!(value("surd(-8, 3)"), C::new(-2.0, 0.0));
    assert_eq!(value("cbrt(-8)"), C::new(-2.0, 0.0));
    assert_eq!(value("cbrt(27)"), C::new(3.0, 0.0));
    assert!(near(value("surd(-32, 5)"), C::new(-2.0, 0.0)));
    assert!(near(value("surd(-8, -3)"), C::new(-0.5, 0.0)));
    assert_eq!(value("surd(0, 3)"), C::new(0.0, 0.0));
    // 偶数の根・整数でない n は主値（前と同じ）。実数の式では実数でない値は値なし（文書 22 の D11）なので、主値は i のある行で見る
    assert!(near(value("surd(-4, 2) + 0i"), C::new(0.0, 2.0)));
    assert!(value("surd(-4, 2)").re.is_nan());
    assert!(near(value("surd(16, 4)"), C::new(2.0, 0.0)));
    assert!(value("surd(-16, 4) + 0i").im > 1.0);
    assert!(near(value("surd(8, 1.5)"), C::new(4.0, 0.0)));
    // x^(1/3) は主値のまま（実数の式では値なし）
    let principal = C::new(1.0, 3f64.sqrt());
    assert!(near(value("(-8)^(1/3) + 0i"), principal));
    assert!(value("(-8)^(1/3)").re.is_nan());
}

#[test]
fn complex_lines_and_complex_radicands_use_the_principal_value() {
    let principal = C::new(1.0, 3f64.sqrt());
    // i のある行（+0i を書いた式）は複素数の式: 主値
    assert!(near(value("surd(-8 + 0i, 3)"), principal));
    assert!(near(value("surd(-8, 3) + 0i"), principal));
    assert!(near(value("cbrt(-8) + 0 i"), principal));
    // 中身が実数でない値なら主値（実数の式の √−8 は値なし（文書 22 の D11）なので、i のある行で見る）
    assert!(near(value("surd(sqrt(-8) + 0i, 3)"), C::new(0.0, 8f64.sqrt()).powf(1.0 / 3.0)));
    // 解析の後で i が入った式（写像 z = x + i y など）も主値: 実軸の上で実数の根に飛ばない
    let z = graph_core::diff::add(parse("x").unwrap(), graph_core::diff::mul(parse("i").unwrap(), parse("y").unwrap()));
    let e = graph_core::parser::Expr::Call(graph_core::functions::Func::Surd, vec![z, graph_core::parser::Expr::Num(3.0)]);
    let p = Program::compile(&e, &["x", "y"]).unwrap();
    let mut out = [C::new(0.0, 0.0)];
    p.eval_batch(&[&[-8.0], &[0.0]], &mut out);
    assert!(near(out[0], principal), "{}", out[0]);
}

#[test]
fn cube_root_of_x_cubed_is_x() {
    // 実数だけの道（f64）と複素数の道が同じ値: cbrt(x³) = x（負の側も）
    let p = prog("cbrt(x^3) - x", &["x"]);
    let xs: Vec<f64> = (0..41).map(|k| -4.0 + 0.2 * k as f64).collect();
    let mut real = vec![0.0; xs.len()];
    p.eval_batch_real(&[&xs], &mut real);
    let mut cx = vec![C::new(0.0, 0.0); xs.len()];
    p.eval_batch(&[&xs], &mut cx);
    for (k, x) in xs.iter().enumerate() {
        assert!(real[k].abs() < 1e-12 * x.abs().max(1.0), "x = {x}: {}", real[k]);
        assert!(cx[k].norm() < 1e-12 * x.abs().max(1.0), "x = {x}: {}", cx[k]);
    }
}

#[test]
fn interval_contains_the_real_root() {
    let p = prog("surd(x, 3)", &["x"]);
    match p.eval_interval(&[Interval::new(-8.0, 1.0)]) {
        graph_core::interval::Range::Known(i) => {
            assert!(i.lo <= -2.0 && i.lo > -2.001 && i.hi >= 1.0 && i.hi < 1.001, "{i:?}");
        }
        other => panic!("区間が分からない: {other:?}"),
    }
    let d = p.eval_interval_dec(&[Interval::new(-8.0, 1.0)]);
    assert!(d.interval().contains(-1.0) && d.interval().contains(0.5));
}

#[test]
fn derivative_is_real_on_the_negative_side() {
    // (∛x)' = 1 / (3 ∛x²)。x = −8 で 1/12
    let d = graph_core::diff::diff(&parse("surd(x, 3)").unwrap(), "x").unwrap();
    let p = Program::compile(&d, &["x"]).unwrap();
    let mut out = [C::new(0.0, 0.0)];
    p.eval_batch(&[&[-8.0]], &mut out);
    assert!(near(out[0], C::new(1.0 / 12.0, 0.0)), "{}", out[0]);
}

#[test]
fn glsl_uses_the_real_root() {
    let g = prog("surd(x, 3) - y", &["x", "y"]).to_glsl(&GlslOptions::default()).unwrap();
    let src = g.source();
    assert!(src.contains("gf_surd(") && src.contains("gd_surd(") && src.contains("gi_surd("), "{src}");
    assert!(src.contains("float gf_surd(float x, float e) { return sign(x) * gf_powc(abs(x), e); }"));
    // 指数が奇数の定数でなければ GPU では使えない（偶数の根は主値・変数の n は分からない）
    assert!(prog("surd(x, 2) - y", &["x", "y"]).to_glsl(&GlslOptions::default()).is_err());
    assert!(prog("surd(x, y)", &["x", "y"]).to_glsl(&GlslOptions::default()).is_err());
}

#[test]
fn antiderivative_and_definite_integral() {
    // ∫ ∛x dx = (3/4) x ∛x。∫_{−1}^{1} ∛x dx = 0
    let f = graph_core::integrate::antiderivative(&parse("surd(x, 3)").unwrap(), "x").unwrap();
    let p = Program::compile(&f, &["x"]).unwrap();
    let mut out = [C::new(0.0, 0.0); 2];
    p.eval_batch(&[&[1.0, -1.0]], &mut out);
    assert!(near(out[0] - out[1], C::new(0.0, 0.0)), "{out:?}");
    assert!(near(out[1], C::new(0.75, 0.0)), "{out:?}");
}

fn plot_values(src: &str) -> Vec<f64> {
    definitions("");
    plot(
        src, &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 40, 24, "t", &[0.0, 5.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16,
        &[0.0; 10], &[0.0; 5], 0.0, 0, false, false, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("{src} が描けない"))
    .values()
}

#[test]
fn integrals_of_odd_roots_vanish() {
    for src in ["@int(x, -1, 1) surd(x, 3)", "@int(x, -1, 1) cbrt(x)"] {
        let v = plot_values(src);
        assert!(v[5].abs() < 1e-12 && v[6] == 0.0, "{src}: {v:?}");
    }
}

#[test]
fn exact_values() {
    let params = graph_core::eval::Params::new();
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse("", &params));
    let latex = |src: &str| {
        let r = graph_core::exact::evaluate(src, &params);
        assert!(matches!(r.outcome, graph_core::exact::Outcome::Found(_)), "{src}: 見つからない");
        r.latex
    };
    assert_eq!(latex("surd(-8, 3)"), "-2");
    assert_eq!(latex("cbrt(-27)"), "-3");
    assert_eq!(latex("surd(-2, 3)"), "-\\sqrt[3]{2}");
    // i のある行は主値
    assert_eq!(latex("surd(-8, 3) + 0i"), latex("(-8)^(1/3)"));
    assert_eq!(latex("@int(x, -1, 1) surd(x, 3)"), "0");
}

#[test]
fn sum_index_i_keeps_real_roots() {
    // 添字の i は虚数単位ではない: 実数の 3 乗根
    let v = graph_core::equation::eval_constant("@sum(i,1,1) surd(-8,3)");
    assert!(matches!(v, Ok(r) if (r + 2.0).abs() < 1e-12), "{v:?}");
    let want = -(1.0 + 2f64.cbrt() + 3f64.cbrt());
    let got = graph_core::equation::eval_batch_check("@sum(i,1,3) surd(x-i,3)", &[0.0]);
    assert!((got[0] - want).abs() < 1e-12, "{got:?}");
    // 虚数単位 i のある行は今までどおり主値（∛(−8) = 1 + √3 i）
    let params = graph_core::eval::Params::new();
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse("", &params));
    let latex = |src: &str| graph_core::exact::evaluate(src, &params).latex;
    assert_eq!(latex("surd(-8, 3) + i"), latex("(-8)^(1/3) + i"));
    assert_eq!(latex("@sum(i,1,1) surd(-8,3)"), "-2");
}
