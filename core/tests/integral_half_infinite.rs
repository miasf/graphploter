//! 変数の端の半無限の積分（$\int_{-\infty}^{x}$・$\int_{x}^{\infty}$）の値。2026-12-17 に文書 22 の RC7 の作業者が見つけた（#363）。
//! 値は Wolfram で確かめた: $\int_{-\infty}^{x} e^{-t^2}\,dt = \frac{\sqrt\pi}{2}(1 + \operatorname{erf} x)$
//!
//! 文書 22 の RC14 で直した: 片方の端が ±∞ の積分を 0 で 2 つに分ける（$\int_{-\infty}^{x} = \int_{-\infty}^{\min(x,0)} + \int_{\min(x,0)}^{x}$）。
//! 前は $(-\infty, x]$ の 1 つの変換で、$x > 0$ のとき中身の山が変換した区間の真ん中に来て、誤差の見積もりが大きく値を出さなかった

use graph_core::eval::{Params, Program};
use graph_core::{definitions, expand, plot};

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

/// x = −3, −2.9, …, 3
fn grid() -> Vec<f64> {
    (-30..=30).map(|k| k as f64 * 0.1).collect()
}

/// 変数の端の積分（`src`）の値が、x ごとに端が数の積分（`constant_of` の `{x}` に x を入れたもの）と 10⁻⁸ で合う
fn agrees_with_constant(src: &str, constant_of: &str) {
    let xs = grid();
    let vs = values(src, &xs);
    for (&x, v) in xs.iter().zip(vs) {
        let want = constant(&constant_of.replace("{x}", &format!("({x})")));
        assert!((v - want).abs() <= 1e-8, "{src}（x = {x}）: {v}（正しくは {want}）");
    }
}

#[test]
fn half_infinite_integrals_have_values_everywhere() {
    agrees_with_constant("@int(t,-∞,x) e^(-t^2)", "@int(t,-∞,{x}) e^(-t^2)");
    agrees_with_constant("@int(t,x,∞) e^(-t^2)", "@int(t,{x},∞) e^(-t^2)");
}

/// 今も正しいもの（端が数の積分・x ≤ 0 の側）
#[test]
fn constant_bounds_and_the_good_side() {
    assert!((constant("@int(t,-∞,1) e^(-t^2)") - 1.6330510582651852).abs() < 1e-9);
    let vs = values("@int(t,-∞,x) e^(-t^2)", &[-2.0, -0.3, 0.0]);
    assert!((vs[2] - std::f64::consts::PI.sqrt() / 2.0).abs() < 1e-9, "{vs:?}");
    assert!(vs.iter().all(|v| v.is_finite()), "{vs:?}");
}

/// RC14: 半無限の積分のほかの形。端が数の積分（x = −3, …, 3 の 0.1 刻み）と、Wolfram の式の値（17 桁）の両方と比べる
#[test]
fn rc14_other_half_infinite_forms() {
    // (x, (1 + erf(x/√2))/2, arctan x + π/2, e^{−x}, e^x)。Wolfram: ∫_{−∞}^x e^{−t²/2}/√(2π) dt = (1 + erf(x/√2))/2、
    // ∫_{−∞}^x 1/(1+t²) dt = π/2 + arctan x、∫_x^∞ e^{−t} dt = e^{−x}（x は実数のどれでも）、∫_{−∞}^x e^t dt = e^x
    let wolfram = [
        (-2.5, 0.006209665325776159, 0.3805063771123649, 12.182493960703473, 0.0820849986238988),
        (-1.0, 0.15865525393145705, 0.7853981633974483, 2.718281828459045, 0.36787944117144233),
        (0.0, 0.5, 1.5707963267948966, 1.0, 1.0),
        (0.7, 0.758036347776927, 2.181522291184105, 0.4965853037914095, 2.0137527074704766),
        (1.5, 0.9331927987311419, 2.5535900500422257, 0.22313016014842982, 4.4816890703380645),
        (2.5, 0.9937903346742238, 2.761086276477428, 0.0820849986238988, 12.182493960703473),
    ];
    let xs: Vec<f64> = wolfram.iter().map(|w| w.0).collect();
    let forms: [(&str, &str, fn(&(f64, f64, f64, f64, f64)) -> f64); 4] = [
        ("@int(t,-∞,x) e^(-t^2/2)/sqrt(2π)", "@int(t,-∞,{x}) e^(-t^2/2)/sqrt(2π)", |w| w.1),
        ("@int(t,-∞,x) 1/(1+t^2)", "@int(t,-∞,{x}) 1/(1+t^2)", |w| w.2),
        ("@int(t,x,∞) e^(-t)", "@int(t,{x},∞) e^(-t)", |w| w.3),
        ("@int(t,-∞,x) e^t", "@int(t,-∞,{x}) e^t", |w| w.4),
    ];
    for (src, constant_of, want) in forms {
        agrees_with_constant(src, constant_of);
        for (w, v) in wolfram.iter().zip(values(src, &xs)) {
            assert!((v - want(w)).abs() <= 1e-8 * (1.0 + want(w).abs()), "{src}（x = {}）: {v}（Wolfram {}）", w.0, want(w));
        }
    }
}

/// RC14: RC7 の跳びで分けた半無限の小区間も 0 で分ける（$\int_{-\infty}^{x} e^{-t^2}\operatorname{sign}(t - 1)\,dt$。Wolfram の値）。
/// 中身が座標を使い、端が 0 の向こう側の数（$\int_{-\infty}^{2} x e^{-t^2}\,dt = \frac{\sqrt\pi}{2}(1 + \operatorname{erf} 2)\,x$）も
#[test]
fn rc14_split_pieces_and_constant_ends() {
    let wolfram = [
        (-2.5, -0.0003606518352270431),
        (-1.0, -0.13940279264033099),
        (0.0, -0.886226925452758),
        (0.7, -1.4869125935355023),
        (1.5, -1.523686797452711),
        (2.5, -1.494008917460081),
    ];
    let xs: Vec<f64> = wolfram.iter().map(|w| w.0).collect();
    let src = "@int(t,-∞,x)(e^(-t^2) sign(t-1))";
    for (w, v) in wolfram.iter().zip(values(src, &xs)) {
        assert!((v - w.1).abs() <= 1e-8, "{src}（x = {}）: {v}（Wolfram {}）", w.0, w.1);
    }
    agrees_with_constant(src, "@int(t,-∞,{x})(e^(-t^2) sign(t-1))");
    // √π/2 (1 + erf 2)（Wolfram の 20 桁）
    let c = 1.768_308_316_215_179_7;
    let src = "@int(t,-∞,2)(x e^(-t^2))";
    for (&x, v) in grid().iter().zip(values(src, &grid())) {
        assert!((v - c * x).abs() <= 1e-8, "{src}（x = {x}）: {v}（正しくは {}）", c * x);
    }
    let src = "@int(t,-2,∞)(x e^(-t^2))";
    for (&x, v) in grid().iter().zip(values(src, &grid())) {
        assert!((v - c * x).abs() <= 1e-8, "{src}（x = {x}）: {v}（正しくは {}）", c * x);
    }
}

/// RC14（#363）: 標準正規分布の累積のグラフが、表示範囲 ±3 の全体で切れない（線の頂点が 1 本につながり、x が −3 から 3 まで届く）
#[test]
fn rc14_normal_cdf_curve_is_unbroken() {
    graph_core::mesh::set_fixed_timing(true);
    definitions("");
    let src = "y=@int(t,-∞,x) e^(-t^2/2)/sqrt(2π)";
    let (lo, hi) = (-3.0, 3.0);
    let m = plot(
        src, &[lo, hi, lo, hi, -3.0, 3.0], 40, 24, "t", &[0.0, 5.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3],
        &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 1,
    )
    .unwrap_or_else(|_| panic!("{src} が描けない"));
    let pos = m.positions();
    let pts: Vec<[f32; 3]> = pos.chunks_exact(3).map(|p| [p[0], p[1], p[2]]).collect();
    // NaN の区切り（線の切れ目）の数。頭と尻の区切りは数えない
    let finite: Vec<bool> = pts.iter().map(|p| p[0].is_finite() && p[1].is_finite()).collect();
    let first = finite.iter().position(|&f| f).expect("頂点が無い");
    let last = finite.iter().rposition(|&f| f).unwrap();
    let breaks = finite[first..=last].iter().filter(|&&f| !f).count();
    let xs: Vec<f32> = pts.iter().filter(|p| p[0].is_finite()).map(|p| p[0]).collect();
    let right = xs.iter().filter(|&&x| x > 0.5).count();
    let (xmin, xmax) = xs.iter().fold((f32::INFINITY, f32::NEG_INFINITY), |(a, b), &x| (a.min(x), b.max(x)));
    // 隣の頂点の x の間（切れ目なら大きく開く）
    let gap = pts[first..=last].windows(2).map(|w| (w[1][0] - w[0][0]).abs()).fold(0.0f32, f32::max);
    eprintln!("{src}: 頂点 {}（x > 0.5 は {right}）、切れ目 {breaks}、x {xmin}〜{xmax}、隣の x の間の最大 {gap}", xs.len());
    assert_eq!(breaks, 0, "{src}: 線が {breaks} か所で切れている");
    assert!(xmin <= -2.99 && xmax >= 2.99, "{src}: x が {xmin}〜{xmax} だけ");
    assert!(gap < 0.1, "{src}: 隣の頂点の x が {gap} 開いている");
    assert!(right * 3 > xs.len(), "{src}: x > 0.5 の頂点が {right}（全部で {}）", xs.len());
    // y は 0〜1 の中
    assert!(pts[first..=last].iter().all(|p| (-1e-6..=1.0 + 1e-6).contains(&p[1])), "{src}: y が 0〜1 の外");
}

/// 区間の中の細い山（#364）: 端が式の有限の区間 [0, x] が広がって山 t = 5 が 15 点の間に落ちると、値を出さなくなる。
/// 値は端が数の積分（今も正しい道）と比べる
/// 文書 22 の RC15 で直した: 中身の 2 次式の山の中心 c と、その両側 c ± 8σ で区間を分ける（`breakpoints::quadratic_peaks`）
#[test]
fn narrow_peak_inside_a_variable_interval() {
    let xs: Vec<f64> = (0..=12).map(|k| k as f64).collect();
    for (src, constant_of) in [
        ("@int(t,0,x) e^(-(t-5)^2/0.01)", "@int(t,0,{x}) e^(-(t-5)^2/0.01)"),
        ("@int(t,0,x) e^(-(t-5)^2)", "@int(t,0,{x}) e^(-(t-5)^2)"),
        ("@int(t,-∞,x) e^(-(t-5)^2)", "@int(t,-∞,{x}) e^(-(t-5)^2)"),
    ] {
        let vs = values(src, &xs);
        for (&x, v) in xs.iter().zip(vs) {
            let want = constant(&constant_of.replace("{x}", &format!("({x})")));
            assert!((v - want).abs() <= 1e-8, "{src}（x = {x}）: {v}（正しくは {want}）");
        }
    }
}

/// RC15（#364）: 山の形・向き。Wolfram の値（20 桁）と、端が数の積分（x = −20, …, 25 の 0.5 刻み）と比べる。
/// $\int_0^x e^{-(t-5)^2/0.01}dt$（狭い山）・$\int_0^x \frac{dt}{0.01 + (t-5)^2}$（裾の長い山）・$\int_0^x e^{-(t-0.3)^2/0.01}dt$（山の片側 c − 8σ が下の端の向こう）
#[test]
fn rc15_peaks_against_wolfram() {
    // (x, ∫_0^x e^{−(t−5)²/0.01}, ∫_0^x 1/(0.01+(t−5)²), ∫_0^x e^{−(t−0.3)²/0.01})。Wolfram
    let wolfram = [
        (-2.0, 0.0, -0.05712591385753902624, -1.9577193236779754599e-6),
        (1.0, 0.0, 0.04997459645769626441, 0.17724342737122792475),
        (4.9, 0.013940279264033098825, 7.6540082942429777655, 0.17724342737122792475),
        (5.0, 0.088622692545275801365, 15.507989928217460862, 0.17724342737122792475),
        (5.05, 0.13475079318655504624, 20.144466018225522024, 0.17724342737122792475),
        (6.0, 0.17724538509055160273, 30.219266671254806780, 0.17724342737122792475),
        (12.0, 0.17724538509055160273, 31.073105770292460750, 0.17724342737122792475),
        (20.0, 0.17724538509055160273, 31.149287517127744763, 0.17724342737122792475),
    ];
    let xs: Vec<f64> = wolfram.iter().map(|w| w.0).collect();
    let forms: [(&str, &str, fn(&(f64, f64, f64, f64)) -> f64); 3] = [
        ("@int(t,0,x) e^(-(t-5)^2/0.01)", "@int(t,0,{x}) e^(-(t-5)^2/0.01)", |w| w.1),
        ("@int(t,0,x) 1/(0.01+(t-5)^2)", "@int(t,0,{x}) 1/(0.01+(t-5)^2)", |w| w.2),
        ("@int(t,0,x) e^(-(t-0.3)^2/0.01)", "@int(t,0,{x}) e^(-(t-0.3)^2/0.01)", |w| w.3),
    ];
    let far: Vec<f64> = (-40..=50).map(|k| k as f64 * 0.5).collect();
    for (src, constant_of, want) in forms {
        for (w, v) in wolfram.iter().zip(values(src, &xs)) {
            assert!((v - want(w)).abs() <= 1e-8 * (1.0 + want(w).abs()), "{src}（x = {}）: {v}（Wolfram {}）", w.0, want(w));
        }
        for (&x, v) in far.iter().zip(values(src, &far)) {
            let want = constant(&constant_of.replace("{x}", &format!("({x})")));
            assert!((v - want).abs() <= 1e-8 * (1.0 + want.abs()), "{src}（x = {x}）: {v}（正しくは {want}）");
        }
    }
}

/// RC15: 端が逆（式が下の端 $\int_x^{10}$）・跳びと山の両方（$\int_0^x e^{-(t-5)^2/0.01}\operatorname{sign}(t-2)\,dt$）・
/// 端が数で中身が座標を使う（$\int_0^{10} x e^{-(t-5)^2/0.01}dt = 0.1\sqrt\pi\,x$）・下の端より下の山・下の端の両側の山
#[test]
fn rc15_other_peak_forms() {
    let far: Vec<f64> = (-40..=50).map(|k| k as f64 * 0.5).collect();
    for (src, constant_of) in [
        ("@int(t,x,10) e^(-(t-5)^2/0.01)", "@int(t,{x},10) e^(-(t-5)^2/0.01)"),
        ("@int(t,0,x)(e^(-(t-5)^2/0.01) sign(t-2))", "@int(t,0,{x})(e^(-(t-5)^2/0.01) sign(t-2))"),
        ("@int(t,2,x) e^(-(t+3)^2/0.01)", "@int(t,2,{x}) e^(-(t+3)^2/0.01)"),
        ("@int(t,0,x)(e^(-(t-3)^2/0.01) + e^(-(t+4)^2/0.01))", "@int(t,0,{x})(e^(-(t-3)^2/0.01) + e^(-(t+4)^2/0.01))"),
        ("@int(t,-∞,x) e^(-(t-5)^2/0.01)", "@int(t,-∞,{x}) e^(-(t-5)^2/0.01)"),
        ("@int(t,-∞,x) e^(-(t+5)^2/0.01)", "@int(t,-∞,{x}) e^(-(t+5)^2/0.01)"),
    ] {
        for (&x, v) in far.iter().zip(values(src, &far)) {
            let want = constant(&constant_of.replace("{x}", &format!("({x})")));
            assert!((v - want).abs() <= 1e-8 * (1.0 + want.abs()), "{src}（x = {x}）: {v}（正しくは {want}）");
        }
    }
    // 0.1 √π（Wolfram）
    let c = 0.177_245_385_090_551_6;
    let src = "@int(t,0,10)(x e^(-(t-5)^2/0.01))";
    for (&x, v) in far.iter().zip(values(src, &far)) {
        assert!((v - c * x).abs() <= 1e-8 * (1.0 + (c * x).abs()), "{src}（x = {x}）: {v}（正しくは {}）", c * x);
    }
}

/// RC15: 山でない 2 乗（多項式の中の $(t-1)^2$）・端と同じ中心（$\int_0^x e^{-t^2}$）は分けない（展開した式の大きさが今までどおり）
#[test]
fn rc15_no_split_without_an_inner_peak() {
    fn nodes(src: &str) -> usize {
        let params = Params::new();
        let _d = expand::install(expand::Defs::parse("", &params));
        let e = graph_core::parser::parse(src).unwrap();
        expand::expand(&e, &params).unwrap().node_count()
    }
    let plain = nodes("@int(t,0,x) t^2");
    let n = nodes("@int(t,0,x) (t-1)^2");
    assert!(n < 2 * plain, "(t − 1)²: {n}（t² は {plain}）");
    let one = nodes("@int(t,0,x) e^(-t)");
    let n = nodes("@int(t,0,x) e^(-t^2)");
    assert!(n < 2 * one, "e^(−t²): {n}（e^(−t) は {one}）");
    let n = nodes("@int(t,0,x) e^(-(t-5)^2)");
    assert!(n > 2 * one, "e^(−(t − 5)²) は分ける: {n}（e^(−t) は {one}）");
}

/// RC15（#364）: $y = \int_0^x e^{-(t-5)^2/0.01}dt$ のグラフが、表示範囲 [−5, 25] の全体で切れない
#[test]
fn rc15_narrow_peak_curve_is_unbroken() {
    graph_core::mesh::set_fixed_timing(true);
    definitions("");
    let src = "y=@int(t,0,x) e^(-(t-5)^2/0.01)";
    let m = plot(
        src, &[-5.0, 25.0, -1.0, 1.0, -3.0, 3.0], 40, 24, "t", &[0.0, 5.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3],
        &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 1,
    )
    .unwrap_or_else(|_| panic!("{src} が描けない"));
    let pos = m.positions();
    let pts: Vec<[f32; 3]> = pos.chunks_exact(3).map(|p| [p[0], p[1], p[2]]).collect();
    let finite: Vec<bool> = pts.iter().map(|p| p[0].is_finite() && p[1].is_finite()).collect();
    let first = finite.iter().position(|&f| f).expect("頂点が無い");
    let last = finite.iter().rposition(|&f| f).unwrap();
    let breaks = finite[first..=last].iter().filter(|&&f| !f).count();
    let xs: Vec<f32> = pts.iter().filter(|p| p[0].is_finite()).map(|p| p[0]).collect();
    let (xmin, xmax) = xs.iter().fold((f32::INFINITY, f32::NEG_INFINITY), |(a, b), &x| (a.min(x), b.max(x)));
    eprintln!("{src}: 頂点 {}、切れ目 {breaks}、x {xmin}〜{xmax}", xs.len());
    assert_eq!(breaks, 0, "{src}: 線が {breaks} か所で切れている");
    assert!(xmin <= -4.99 && xmax >= 24.99, "{src}: x が {xmin}〜{xmax} だけ");
    // x > 6 は 0.1√π（Wolfram）
    let c = 0.177_245_385_090_551_6f32;
    assert!(pts[first..=last].iter().filter(|p| p[0] > 6.0).all(|p| (p[1] - c).abs() < 1e-4), "{src}: x > 6 の y が 0.1√π でない");
}

/// #365: 山から遠い x で、変数の端の細い山の積分が値なしになる（RC15 は山の中心で分けるだけ。区間が広いと山の両側の点が足りない）
#[test]
#[ignore = "#365"]
fn narrow_peak_far_from_the_center() {
    for (src, constant_of, xs) in [
        ("@int(t,0,x) e^(-(t-5)^2/0.01)", "@int(t,0,{x}) e^(-(t-5)^2/0.01)", vec![40.0, 60.0, 100.0]),
        ("@int(t,0,x) e^(-(t-5)^2/0.0001)", "@int(t,0,{x}) e^(-(t-5)^2/0.0001)", vec![11.0, 20.0, -3.0]),
    ] {
        for (&x, v) in xs.iter().zip(values(src, &xs)) {
            let want = constant(&constant_of.replace("{x}", &format!("({x})")));
            assert!((v - want).abs() <= 1e-8 * (1.0 + want.abs()), "{src}（x = {x}）: {v}（正しくは {want}）");
        }
    }
}

/// #366: 座標で動く細い山 $\int_0^{10} e^{-(t-x)^2/0.01}dt$ が多くの x で値なしになる（山の中心が座標で動くので RC15 では分けない）
#[test]
#[ignore = "#366"]
fn narrow_peak_moving_with_the_coordinate() {
    let xs: Vec<f64> = (0..=40).map(|k| k as f64 * 0.25).collect();
    let src = "@int(t,0,10) e^(-(t-x)^2/0.01)";
    for (&x, v) in xs.iter().zip(values(src, &xs)) {
        let want = constant(&format!("@int(t,0,10) e^(-(t-({x}))^2/0.01)"));
        assert!((v - want).abs() <= 1e-8 * (1.0 + want.abs()), "{src}（x = {x}）: {v}（正しくは {want}）");
    }
}
