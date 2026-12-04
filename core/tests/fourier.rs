//! フーリエ級数 `@fourier(f, N)`（文書 4 `docs/plan-visual-extras.md` の E0）
use graph_core::equation::{compile_1var, eval_batch_check};
use graph_core::eval::Params;
use graph_core::fourier::{self, fft, real_series, Series};
use num_complex::Complex64 as C;
use std::f64::consts::PI;
use std::time::Instant;

/// x の式の係数（展開の道と同じ標本）
fn series(src: &str, period: f64, n: usize) -> Series {
    let prog = compile_1var(src, "x", &Params::new()).unwrap();
    let xs = fourier::sample_points(period, fourier::SAMPLES);
    let mut out = vec![C::new(0.0, 0.0); xs.len()];
    prog.eval_batch(&[&xs], &mut out);
    let values: Vec<f64> = out.iter().map(|c| c.re).collect();
    real_series(&values, period, n).unwrap()
}

#[test]
fn fft_round_trip() {
    // 線形合同法の乱数（依存を増やさない）
    let mut seed: u64 = 0x2545_f491_4f6c_dd1d;
    let mut rnd = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (seed >> 11) as f64 / (1u64 << 53) as f64 - 0.5
    };
    let re0: Vec<f64> = (0..1024).map(|_| rnd()).collect();
    let im0: Vec<f64> = (0..1024).map(|_| rnd()).collect();
    let (mut re, mut im) = (re0.clone(), im0.clone());
    fft(&mut re, &mut im, false);
    // 直接の DFT と 1 つの係数を比べる
    let k = 37;
    let direct: C = (0..1024).map(|j| C::new(re0[j], im0[j]) * C::from_polar(1.0, -2.0 * PI * (k * j) as f64 / 1024.0)).sum();
    assert!((direct - C::new(re[k], im[k])).norm() < 1e-10, "{direct} vs {} {}", re[k], im[k]);
    fft(&mut re, &mut im, true);
    let err = (0..1024).map(|j| (re[j] - re0[j]).abs().max((im[j] - im0[j]).abs())).fold(0.0, f64::max);
    assert!(err < 1e-12, "FFT → 逆 FFT のずれ {err}");
}

#[test]
fn square_wave_coefficients() {
    let s = series("sign(sin(x))", 2.0 * PI, 50);
    for k in 1..=50 {
        let want = if k % 2 == 1 { 4.0 / (PI * k as f64) } else { 0.0 };
        assert!((s.b[k] - want).abs() < 1e-6, "b_{k} = {} (正しくは {want})", s.b[k]);
        assert!(s.a[k].abs() < 1e-6, "a_{k} = {}", s.a[k]);
    }
    assert!(s.a[0].abs() < 1e-6);
}

/// 部分和の最大（x = π/20 のまわり）。展開の道の式を、細かい点で計算する
fn peak(src: &str, around: f64) -> (f64, f64) {
    let xs: Vec<f64> = (0..=4000).map(|i| around * (0.5 + i as f64 / 4000.0)).collect();
    let ys = eval_batch_check(src, &xs);
    let i = (0..ys.len()).max_by(|&a, &b| ys[a].total_cmp(&ys[b])).unwrap();
    (xs[i], ys[i])
}

#[test]
fn gibbs_overshoot() {
    // 奇数の項 10 個（N = 19）
    let (x, y) = peak("@fourier(sign(sin(x)), 19)", PI / 20.0);
    assert!((y - 1.179814).abs() < 1e-4, "S₁₉ の最大 {y}");
    assert!((x - PI / 20.0).abs() < 1e-3, "S₁₉ の最大の位置 {x}");
    // 奇数の項 50 個（N = 99）
    let (x, y) = peak("@fourier(sign(sin(x)), 99)", PI / 100.0);
    assert!((y - 1.179013).abs() < 1e-4, "S₉₉ の最大 {y}");
    assert!((x - PI / 100.0).abs() < 1e-3, "S₉₉ の最大の位置 {x}");
}

#[test]
fn parabola_coefficients() {
    let s = series("x^2", 2.0 * PI, 50);
    assert!((0.5 * s.a[0] - PI * PI / 3.0).abs() < 1e-6, "a₀/2 = {}", 0.5 * s.a[0]);
    for k in 1..=50 {
        let want = 4.0 * if k % 2 == 0 { 1.0 } else { -1.0 } / (k * k) as f64;
        assert!((s.a[k] - want).abs() < 1e-6, "a_{k} = {} (正しくは {want})", s.a[k]);
        assert_eq!(s.b[k], 0.0, "b_{k}");
    }
}

#[test]
fn period_argument_and_values() {
    // 周期 2 のこぎり波 x（[−1, 1)）: b_k = 2(−1)^{k+1}/(πk)
    let s = series("x", 2.0, 10);
    for k in 1..=10 {
        let want = 2.0 * if k % 2 == 1 { 1.0 } else { -1.0 } / (PI * k as f64);
        assert!((s.b[k] - want).abs() < 1e-6, "b_{k} = {}", s.b[k]);
    }
    // 式の値が、係数から直接計算した部分和と同じ
    let xs = [-0.9, -0.3, 0.0, 0.25, 0.7];
    let ys = eval_batch_check("@fourier(x, 10, 2)", &xs);
    for (x, y) in xs.iter().zip(&ys) {
        assert!((y - s.value(*x)).abs() < 1e-12, "S₁₀({x}) = {y} / {}", s.value(*x));
    }
    // N = 0 は平均の値（x² の平均 π²/3）
    let ys = eval_batch_check("@fourier(x^2, 0)", &[0.0, 1.0]);
    assert!(ys.iter().all(|y| (y - PI * PI / 3.0).abs() < 1e-6), "{ys:?}");
    // 有限の三角多項式は、N がその次数以上でそのまま
    let ys = eval_batch_check("@fourier(3 + 2cos(x) - sin(3x), 5)", &[0.4]);
    let want = 3.0 + 2.0 * 0.4f64.cos() - (1.2f64).sin();
    assert!((ys[0] - want).abs() < 1e-12, "{} / {want}", ys[0]);
}

#[test]
fn errors() {
    let fails = |src: &str| assert!(compile_1var(src, "x", &Params::new()).is_err(), "{src} はエラーになるはず");
    fails("@fourier(x, 501)");
    fails("@fourier(x, 2.5)");
    fails("@fourier(x, 3, -1)");
    fails("@fourier(1/x - 1/x + sqrt(x), 3)");
    fails("@fourier(x y, 3)");
}

/// 時間はリリースだけで測る（デバッグでは何倍も遅い）
#[test]
#[cfg_attr(debug_assertions, ignore)]
#[cfg_attr(not(feature = "timing"), ignore = "時間を測るテスト。区切りで cargo test --release --features timing")]
fn time_n50() {
    let start = Instant::now();
    let xs: Vec<f64> = (0..2000).map(|i| -PI + 2.0 * PI * i as f64 / 2000.0).collect();
    let _ = eval_batch_check("@fourier(sign(sin(x)), 50)", &xs);
    let ms = start.elapsed().as_secs_f64() * 1e3;
    assert!(ms < 20.0, "N = 50 で {ms:.1} ms");
}

/// 画面と同じ入口（`graph_core::plot` と `definitions`）
fn run(src: &str, defs: &str, params: &[(&str, f64)]) -> Result<graph_core::MeshResult, String> {
    graph_core::definitions(defs);
    let names: Vec<&str> = params.iter().map(|p| p.0).collect();
    let values: Vec<f64> = params.iter().flat_map(|p| [p.1, 0.0]).collect();
    graph_core::plot(
        src, &[-4.0, 4.0, -2.0, 2.0, -2.0, 2.0], 40, 24, "t", &[0.0, 5.0], &names.join(","), &values, "", 3, &[0, 1, 2], &[0.0; 3],
        &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, false, 1, false, 0,
    )
    .map_err(|_| format!("{src} が描けない"))
}

#[test]
fn plotted_rows() {
    // y = の形・1 行にそれだけ・定義した関数・スライダーの N
    for (src, defs, params) in [
        ("y = @fourier(sign(sin(x)), 10)", "", vec![]),
        ("@fourier(sign(sin(x)), 10)", "", vec![]),
        ("y = @fourier(f, 10)", "f(x) = sign(sin(x))", vec![]),
        ("@fourier(f, N)", "f(x) = sign(sin(x))", vec![("N", 10.0)]),
    ] {
        let r = run(src, defs, &params).unwrap();
        assert!(!r.positions().is_empty(), "{src}: 図形が空");
        assert!(r.kind().contains("フーリエ級数の部分和 S₁₀（係数は 16,384 点の FFT）: b₁ = 1.273"), "{src}: {}", r.kind());
        assert!(r.kind().starts_with("y = f(x"), "{src}: y = S(x) のグラフにならない: {}", r.kind());
        if !params.is_empty() {
            assert!(r.used_params().contains(&"N".to_string()), "{src}: N を使うと記録されない");
        }
    }
    let r = run("y = @fourier(x, 3, 2)", "", &[]).unwrap();
    assert!(r.kind().contains("周期 2"), "{}", r.kind());
}

// ---- 周転円（E1） ----

fn epicycles_of(src: &str, n: usize) -> fourier::Epicycles {
    let prog = compile_1var(src, "t", &Params::new()).unwrap();
    let m = fourier::EPICYCLE_SAMPLES;
    let ts: Vec<f64> = (0..m).map(|j| 2.0 * PI * j as f64 / m as f64).collect();
    let mut out = vec![C::new(0.0, 0.0); m];
    prog.eval_batch(&[&ts], &mut out);
    fourier::epicycles(&out, n, true)
}

#[test]
fn epicycles_of_circles() {
    let e = epicycles_of("e^(i t)", 50);
    assert_eq!(e.circles(), 1, "{:?}", e.coeffs);
    assert_eq!(e.coeffs[1].0, 1);
    assert!((e.coeffs[1].1 - C::new(1.0, 0.0)).norm() < 1e-12);
    assert!(e.coeffs[0].1.norm() < 1e-12);

    let e = epicycles_of("2e^(i t) + 0.5e^(-3i t)", 2);
    assert_eq!(e.circles(), 2);
    assert!((e.coeffs[1].1.norm() - 2.0).abs() < 1e-12 && e.coeffs[1].0 == 1);
    assert!((e.coeffs[2].1.norm() - 0.5).abs() < 1e-12 && e.coeffs[2].0 == -3);
    for tau in [0.0, 0.3, 1.7, 4.0, 2.0 * PI] {
        let want = 2.0 * C::from_polar(1.0, tau) + 0.5 * C::from_polar(1.0, -3.0 * tau);
        let (_, pen) = fourier::arms(&e, tau);
        assert!((C::new(pen[0], pen[1]) - want).norm() < 1e-12, "τ = {tau}");
    }
}

/// 点と折れ線（閉じた）の距離
fn polygon_distance(p: C, poly: &[[f64; 2]]) -> f64 {
    let n = poly.len();
    (0..n)
        .map(|i| {
            let (a, b) = (C::new(poly[i][0], poly[i][1]), C::new(poly[(i + 1) % n][0], poly[(i + 1) % n][1]));
            let d = b - a;
            let u = (((p - a) * d.conj()).re / d.norm_sqr()).clamp(0.0, 1.0);
            (p - (a + d * u)).norm()
        })
        .fold(f64::INFINITY, f64::min)
}

#[test]
fn square_gets_closer() {
    let square = [[1.0, 1.0], [-1.0, 1.0], [-1.0, -1.0], [1.0, -1.0]];
    let samples = fourier::resample_polygon(&square, fourier::EPICYCLE_SAMPLES).unwrap();
    let mut last = f64::INFINITY;
    for n in [50, 100, 200] {
        let e = fourier::epicycles(&samples, n, true);
        let curve = fourier::trace(&e, 0.0, 2.0 * PI, 4096);
        let worst = curve.chunks_exact(3).map(|p| polygon_distance(C::new(p[0] as f64, p[1] as f64), &square)).fold(0.0, f64::max);
        assert!(worst <= 0.7 * last, "N = {n}: {worst}（前は {last}）");
        last = worst;
    }
}

#[test]
fn tuple_and_complex_forms_agree() {
    let a = epicycles_of("cos(t) + i sin(2t)", 20);
    // 組の形は equation の道で（係数の説明が同じ）
    let r1 = run("@epicycles((cos(t), sin(2t)), 20, 1)", "", &[]).unwrap();
    let r2 = run("@epicycles(cos(t) + i sin(2t), 20, 1)", "", &[]).unwrap();
    assert_eq!(r1.kind(), r2.kind());
    assert_eq!(r1.positions(), r2.positions());
    assert_eq!(a.circles(), 4, "{:?}", a.coeffs);
    let mut ks: Vec<i32> = a.coeffs[1..].iter().map(|c| c.0).collect();
    ks.sort();
    assert_eq!(ks, vec![-2, -1, 1, 2]);
    for &(_, c) in &a.coeffs[1..] {
        assert!((c.norm() - 0.5).abs() < 1e-12);
    }
}

#[test]
fn epicycle_rows() {
    let r = run("@epicycles([(1,1),(-1,1),(-1,-1),(1,-1)], 50, 3)", "", &[]).unwrap();
    assert!(r.kind().contains("周転円 50 個（係数は 1,024 点の FFT。元の曲線とのずれの最大"), "{}", r.kind());
    assert!(!r.positions().is_empty());
    // 定義した点のリストと、スライダーの N・τ
    let r = run("@epicycles(P_1, N, s)", "P_1 = [(0,0),(2,0),(1,1.5)]", &[("N", 10.0), ("s", 2.0)]).unwrap();
    assert!(r.kind().contains("周転円 10 個"), "{}", r.kind());
    let used = r.used_params();
    assert!(used.contains(&"N".to_string()) && used.contains(&"s".to_string()), "{used:?}");
    assert!(r.used_defs().split(',').any(|d| d == "P1"), "P_1 を使うと記録されない: {}", r.used_defs());
    // k の順
    graph_core::epicycles_style(true);
    let r = run("@epicycles(e^(i t) + 0.2e^(5i t), 3, 1)", "", &[]).unwrap();
    assert!(r.kind().contains("周転円 1 個"), "k の順で 1, −1, 2 の 3 個のうち 0 でないのは 1 だけ: {}", r.kind());
    let r = run("@epicycles(e^(i t) + 0.2e^(5i t), 3, 1)", "", &[]).unwrap();
    assert!(r.kind().contains("周転円 2 個"), "既定（大きい順）に戻る: {}", r.kind());
}

/// 時間はリリースだけで測る（デバッグでは何倍も遅い）
#[test]
#[cfg_attr(debug_assertions, ignore)]
#[cfg_attr(not(feature = "timing"), ignore = "時間を測るテスト。区切りで cargo test --release --features timing")]
fn epicycles_time_n200() {
    let square = [[1.0, 1.0], [-1.0, 1.0], [-1.0, -1.0], [1.0, -1.0]];
    let samples = fourier::resample_polygon(&square, fourier::EPICYCLE_SAMPLES).unwrap();
    let start = Instant::now();
    let e = fourier::epicycles(&samples, 200, true);
    let _ = fourier::trace(&e, 0.0, 2.0 * PI, e.resolution());
    let _ = fourier::arms(&e, 1.0);
    let ms = start.elapsed().as_secs_f64() * 1e3;
    assert!(ms < 10.0, "N = 200 で {ms:.1} ms");
}

/// サンプルの群「フーリエ」の行（E3）。`web/src/lib/samples.ts` の LaTeX を latexToText にかけた文字列
#[test]
fn sample_rows_plot_without_error() {
    let star = "[(0,1),(0.225,0.309),(0.951,0.309),(0.363,-0.118),(0.588,-0.809),(0,-0.382),(-0.588,-0.809),(-0.363,-0.118),(-0.951,0.309),(-0.225,0.309)]";
    let hand = "P_1=[(-2,0),(-1.4,0.9),(-0.3,1.2),(0.8,0.7),(1.6,0),(2.3,0.8),(2.3,-0.8),(1.6,0),(0.8,-0.7),(-0.3,-1.2),(-1.4,-0.9)]";
    let rows: Vec<(String, &str, Vec<(&str, f64)>)> = vec![
        ("@fourier ( sign ( sin x),N)".into(), "", vec![("N", 7.0)]),
        ("y=x-2 pi floor(((x+ pi)/(2 pi)))".into(), "", vec![]),
        ("@fourier (x,N)".into(), "", vec![("N", 7.0)]),
        ("y= abs(x-2 pi floor(((x+ pi)/(2 pi))))".into(), "", vec![]),
        ("@fourier ( abs(x),N)".into(), "", vec![("N", 7.0)]),
        ("@fourier (x^(2),N,4)".into(), "", vec![("N", 3.0)]),
        ("@epicycles (e^(it)+0.3e^(-4it),2, tau )".into(), "", vec![("tau", 1.0)]),
        (format!("@epicycles ({star},N, tau )"), "", vec![("N", 20.0), ("tau", 1.0)]),
        ("@epicycles ((16 sin ^(3)t,13 cos t-5 cos 2t-2 cos 3t- cos 4t),N, tau )".into(), "", vec![("N", 8.0), ("tau", 1.0)]),
        ("@epicycles (P_1,N, tau )".into(), hand, vec![("N", 30.0), ("tau", 1.0)]),
    ];
    for (src, defs, params) in &rows {
        let r = run(src, defs, params).unwrap_or_else(|e| panic!("{e}"));
        assert!(!r.positions().is_empty() || src.contains("tau"), "{src}: 線が無い");
    }
    // 円と高調波: 円 2 つ（半径 1 と 0.3）、ペン先は γ(τ)
    let r = run("@epicycles (e^(it)+0.3e^(-4it),2, tau )", "", &[("tau", 1.0)]).unwrap();
    assert!(r.kind().contains("周転円 2 個") && shown_error(&r.kind()) < 1e-9, "{}", r.kind());
    // ハート: 8 個で元の曲線と同じ（三角多項式で、k は −4〜4）
    let r = run("@epicycles ((16 sin ^(3)t,13 cos t-5 cos 2t-2 cos 3t- cos 4t),N, tau )", "", &[("N", 8.0), ("tau", 1.0)]).unwrap();
    assert!(r.kind().contains("周転円 8 個") && shown_error(&r.kind()) < 1e-9, "{}", r.kind());
}

/// 説明の「元の曲線とのずれの最大」の数
fn shown_error(kind: &str) -> f64 {
    let rest = kind.split("ずれの最大 ").nth(1).expect("ずれの最大が無い");
    rest.split('）').next().unwrap().replace('−', "-").parse().unwrap()
}
