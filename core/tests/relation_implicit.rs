//! 式で解けない写像の `f(x)`（`docs/plan-relations.md` の RL9）: `f = ⦃(x, y) ∣ x = y^3 + y⦄` の y を点ごとに数で解く。
//! 式は latex.ts が変えた後の、計算エンジンの文字（`\{…\}` は `⦃…⦄`）で書く

use graph_core::equation::{compile, Plot};
use graph_core::eval::{GlslOptions, Params, Program};
use graph_core::expand::{install, Defs};
use graph_core::parser::parse_with;
use num_complex::Complex64 as C;

/// $x = y^3 + y$（どの x にも y がちょうど 1 つ。y = … の形には解けない）
const CUBIC: &str = "f= ⦃(x,y)∣x=y^(3)+y⦄";

/// 定義 `defs` の下で、式 `src` を展開して x の値ごとに求める（座標を使わない式は 1 つの値）
fn values_at(src: &str, defs: &str, ps: &Params, xs: &[f64]) -> Result<Vec<f64>, String> {
    let _d = install(Defs::parse(defs, ps));
    let e = parse_with(src, &graph_core::expand::names()).map_err(|e| e.to_string())?;
    let e = graph_core::expand::expand(&e, ps)?;
    let p = Program::compile_with(&e, &["x"], ps)?;
    let mut out = vec![C::new(0.0, 0.0); xs.len()];
    p.eval_batch(&[xs], &mut out);
    Ok(out.iter().map(|v| graph_core::eval::as_real(*v)).collect())
}

fn value_of(src: &str, defs: &str) -> Result<f64, String> {
    Ok(values_at(src, defs, &Params::new(), &[0.0])?[0])
}

/// `y=f(x)` の行の式（陽関数）
fn explicit(src: &str, defs: &str) -> Program {
    let _d = install(Defs::parse(defs, &Params::new()));
    match compile(src) {
        Ok(Plot::Explicit { prog, .. }) => prog,
        Ok(p) => panic!("{src} が陽関数にならない（{}）", p.kind_label()),
        Err(e) => panic!("{src}: {e}"),
    }
}

#[test]
fn cubic_value_and_derivatives() {
    // f(2) = 1（2 = 1 + 1）。f(10) = 2、f(0) = 0
    assert!((value_of("f(2)", CUBIC).unwrap() - 1.0).abs() <= 1e-12);
    assert!((value_of("f(10)", CUBIC).unwrap() - 2.0).abs() <= 1e-12);
    assert_eq!(value_of("f(0)", CUBIC).unwrap(), 0.0);
    // 陰関数の微分: f'(x) = 1/(3y² + 1)、f''(x) = −6y/(3y² + 1)³（y = f(x)）。x = 2 で 1/4 と −6/64
    assert!((value_of("f'(2)", CUBIC).unwrap() - 0.25).abs() <= 1e-12);
    assert!((value_of("f''(2)", CUBIC).unwrap() + 6.0 / 64.0).abs() <= 1e-12);
    // 合成: f(f(10)) = f(2) = 1。式の中でも使える
    assert!((value_of("f(f(10))", CUBIC).unwrap() - 1.0).abs() <= 1e-12);
    assert!((value_of("2*f(2)+1", CUBIC).unwrap() - 3.0).abs() <= 1e-12);
    // 入れ子の微分: d/dx f(f(x)) = f'(f(x)) f'(x)。x = 10 で f'(2)·f'(10) = (1/4)(1/13)
    let d = values_at("@diff(x) f(f(x))", CUBIC, &Params::new(), &[10.0]).unwrap()[0];
    assert!((d - 1.0 / 52.0).abs() <= 1e-12, "{d}");
    // 1000 点の f(x) が全部 x = y³ + y を 10⁻⁹ で満たし、f'(x) が 1/(3y² + 1)
    let xs: Vec<f64> = (0..1000).map(|k| -50.0 + 0.1 * k as f64 + 0.0123).collect();
    let ys = values_at("f(x)", CUBIC, &Params::new(), &xs).unwrap();
    for (x, y) in xs.iter().zip(&ys) {
        assert!((y * y * y + y - x).abs() <= 1e-9, "x = {x}: y = {y}");
    }
    let ds = values_at("f'(x)", CUBIC, &Params::new(), &xs).unwrap();
    for ((x, y), d) in xs.iter().zip(&ys).zip(&ds) {
        assert!((d - 1.0 / (3.0 * y * y + 1.0)).abs() <= 1e-12, "x = {x}: f' = {d}");
    }
    // 値の行（数の欄と厳密値の欄）も同じ値。厳密値の道は答えを作れなくてよいが、近似は 1
    let _d = install(Defs::parse(CUBIC, &Params::new()));
    assert!((graph_core::equation::eval_constant("f(2)").unwrap() - 1.0).abs() <= 1e-12);
    let r = graph_core::exact::evaluate_with("f(2)", &Params::new(), graph_core::exact::DEFAULT_WORK);
    if let Some((re, im)) = r.approx {
        assert!((re - 1.0).abs() <= 1e-9 && im == 0.0, "{re} {im}");
    }
}

#[test]
fn explicit_curve_uses_the_root() {
    // y = f(x) の行は陽関数。区間演算・GPU には移さない（点の値だけ）
    let prog = explicit("y=f(x)", CUBIC);
    assert!(!prog.supports_interval());
    let e = prog.to_glsl(&GlslOptions::default()).unwrap_err();
    assert!(e.contains("式で解けない写像の値は GPU の描き方では使えません"), "{e}");
    // 説明に、数で解いていること
    let _d = install(Defs::parse(CUBIC, &Params::new()));
    compile("y=f(x)").unwrap();
    let notes = graph_core::expand::notes();
    assert!(notes.iter().any(|n| n.contains("f(x) は、y を数値で解いています")), "{notes:?}");
    drop(_d);
    // 画面と同じ入口（2D、表示範囲 ±3）で描いた点が x = y³ + y に乗る（頂点は f32）
    graph_core::definitions(CUBIC);
    let m = graph_core::plot(
        "y=f(x)", &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 150, 80, "t", &[0.0, 5.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16,
        &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("y=f(x) が描けない"));
    let pts: Vec<(f64, f64)> = m.positions().chunks_exact(3).filter(|c| c.iter().all(|v| v.is_finite())).map(|c| (c[0] as f64, c[1] as f64)).collect();
    assert!(pts.len() > 50, "{}", pts.len());
    for (x, y) in &pts {
        assert!((y * y * y + y - x).abs() <= 1e-5 * (1.0 + x.abs()), "({x}, {y})");
    }
    graph_core::definitions("");
}

#[test]
fn roots_must_be_unique_in_the_codomain() {
    // x = y² は式で解けて、終域が無ければ今までどおり「y が 2 つ以上」
    let e = value_of("f(4)", "f= ⦃(x,y)∣x=y^(2)⦄").unwrap_err();
    assert!(e.contains("y が 2 つ以上あります"), "{e}");
    // x = y³ − y: |x| < 2/(3√3) は y が 3 つ（NaN）、x = 5 は 1 つ
    let g = "g= ⦃(x,y)∣x=y^(3)-y⦄";
    assert!(value_of("g(0.1)", g).unwrap().is_nan());
    let y = value_of("g(5)", g).unwrap();
    assert!((y * y * y - y - 5.0).abs() < 1e-12, "{y}");
    // 終域 [0, ∞) では、x = −0.1 の y は 2 つ（0.10…, 0.94…）で NaN、x = 0.3 は 1 つ（負の 2 つは終域の外）
    let h = "h= ⦃(x,y)∣((x,y)∈ℝ×[0,∞))∧(x=y^(3)-y)⦄";
    assert!(value_of("h(-0.1)", h).unwrap().is_nan());
    let y = value_of("h(0.3)", h).unwrap();
    assert!(y > 0.0 && (y * y * y - y - 0.3).abs() < 1e-12, "{y}");
    // 定義域の外は NaN
    let p = "p= ⦃(x,y)∣((x,y)∈[0,∞)×ℝ)∧(x=y^(3)+y)⦄";
    assert!(value_of("p(-2)", p).unwrap().is_nan());
    assert!((value_of("p(2)", p).unwrap() - 1.0).abs() <= 1e-12);
    // 終域 [0, 1] の外にしか y が無い x は NaN（x = 5 の y ≈ 1.52）。端の y = 1（x = 2）は値
    let r = "r= ⦃(x,y)∣((x,y)∈ℝ×[0,1])∧(x=y^(3)+y)⦄";
    assert!(value_of("r(5)", r).unwrap().is_nan());
    assert!((value_of("r(2)", r).unwrap() - 1.0).abs() <= 1e-12);
    // 初等関数の混ざった式: x = eʸ + y³
    let q = "q= ⦃(x,y)∣x=e^(y)+y^(3)⦄";
    let y = value_of("q(2)", q).unwrap();
    assert!((y.exp() + y * y * y - 2.0).abs() < 1e-12, "{y}");
    // 不等式・等式が 2 本は、今までどおり写像として使えない
    let e = value_of("s(1)", "s= ⦃(x,y)∣y<x⦄").unwrap_err();
    assert!(e.contains("s は写像として使えません（y = … の形に解けません）"), "{e}");
}

#[test]
fn sliders_in_the_relation() {
    // x = y³ + a y（a はスライダー）。a = 2 で f(3) = 1
    let mut ps = Params::new();
    ps.insert("a".into(), C::new(2.0, 0.0));
    let defs = "f= ⦃(x,y)∣x=y^(3)+a y⦄";
    let v = values_at("f(3)", defs, &ps, &[0.0]).unwrap()[0];
    assert!((v - 1.0).abs() <= 1e-12, "{v}");
    let _d = install(Defs::parse(defs, &ps));
    let e = parse_with("f(x)", &graph_core::expand::names()).unwrap();
    let e = graph_core::expand::expand(&e, &ps).unwrap();
    let p = Program::compile_with(&e, &["x"], &ps).unwrap();
    assert!(p.used_params().iter().any(|n| n == "a"), "{:?}", p.used_params());
}

/// 1000 点の y = f(x) が 2 ms 以内（release。ほかの作業でCPU が混んでいると落ちることがある）
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "時間だけを測る（cargo test --release --features timing）")]
fn thousand_points_are_fast() {
    let prog = explicit("y=f(x)", CUBIC);
    let best = (0..5)
        .map(|r| {
            // 毎回ちがう点（前の呼び出しの覚えを使わない）
            let xs: Vec<f64> = (0..1000).map(|k| -5.0 + 0.01 * k as f64 + 1e-4 * r as f64).collect();
            let zs = vec![0.0; xs.len()];
            let mut out = vec![C::new(0.0, 0.0); xs.len()];
            let t = std::time::Instant::now();
            prog.eval_batch(&[&xs, &zs], &mut out);
            let ms = t.elapsed().as_secs_f64() * 1e3;
            assert!(out.iter().all(|v| v.re.is_finite()));
            ms
        })
        .fold(f64::INFINITY, f64::min);
    eprintln!("1000 点: {best:.3} ms");
    assert!(best <= 2.0, "{best} ms");
    // 単調でない（∂g/∂y の符号が変わる）x = y³ − y は全部の標本を調べるので重い（目安。根は x > 2/(3√3) で 1 つ）
    let prog = explicit("y=g(x)", "g= ⦃(x,y)∣x=y^(3)-y⦄");
    let xs: Vec<f64> = (0..1000).map(|k| 1.0 + 0.005 * k as f64).collect();
    let zs = vec![0.0; xs.len()];
    let mut out = vec![C::new(0.0, 0.0); xs.len()];
    let t = std::time::Instant::now();
    prog.eval_batch(&[&xs, &zs], &mut out);
    let ms = t.elapsed().as_secs_f64() * 1e3;
    assert!(out.iter().all(|v| v.re.is_finite()));
    eprintln!("単調でない 1000 点: {ms:.3} ms");
    assert!(ms <= 20.0, "{ms} ms");
}
