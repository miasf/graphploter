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
/// 文書 22 の RC15 で直した: 中身の 2 次式の山の中心 c で区間を分ける（`breakpoints::quadratic_peaks`）。山から遠い x は #365 で直した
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

/// #365: 山から遠い x で、変数の端の細い山の積分が値なしになる（RC15 は山の中心で分けるだけ。区間が広いと山の両側の点が足りない）。
/// 直した: 山の幅 h（$e^{-(t-c)^2/w}$ なら $\sqrt{w}$）が分かれば、区間が山から遠くへ伸びうる側の $c \pm 28h$ でも分ける（曲線の場合）
#[test]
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

/// #366: 座標で動く細い山 $\int_0^{10} e^{-(t-x)^2/0.01}dt$ が多くの x で値なしになる（山の中心が座標で動くので RC15 では分けない）。
/// 直した: 端が両方とも座標を使わなければ、動く中心 $t = x$（端の間に寄せた $\min(\max(x, 0), 10)$）でも分ける
#[test]
fn narrow_peak_moving_with_the_coordinate() {
    let xs: Vec<f64> = (0..=40).map(|k| k as f64 * 0.25).collect();
    let src = "@int(t,0,10) e^(-(t-x)^2/0.01)";
    for (&x, v) in xs.iter().zip(values(src, &xs)) {
        let want = constant(&format!("@int(t,0,10) e^(-(t-({x}))^2/0.01)"));
        assert!((v - want).abs() <= 1e-8 * (1.0 + want.abs()), "{src}（x = {x}）: {v}（正しくは {want}）");
    }
}

/// 0.1√π・0.01√π（Wolfram の 20 桁 0.17724538509055160273…）
const WIDE: f64 = 0.177_245_385_090_551_6;
const NARROW: f64 = 0.017_724_538_509_055_16;

/// 値が `want` と相対 10⁻⁸ で合う
fn close(src: &str, xs: &[f64], want: impl Fn(f64) -> f64) {
    for (&x, v) in xs.iter().zip(values(src, xs)) {
        assert!((v - want(x)).abs() <= 1e-8 * (1.0 + want(x).abs()), "{src}（x = {x}）: {v}（正しくは {}）", want(x));
    }
}

/// #365: もっと遠い x（10³〜10⁵ と負の側）。ここでは端が数の積分（`constant`）も 0 を返す（山が 15 点の間に落ちる）ので、
/// 式の値と比べる: 細い山は 0.1√π・0.01√π・0（Wolfram）、裾の長い山 $\int_0^x \frac{dt}{0.01 + (t-5)^2} = 10\left(\arctan\frac{x-5}{0.1} + \arctan 50\right)$（Wolfram）
#[test]
fn narrow_peak_very_far_from_the_center() {
    let xs = [6.0, 40.0, 1e3, 1e4, 1e5, -40.0, -1e3, -1e5];
    close("@int(t,0,x) e^(-(t-5)^2/0.01)", &xs, |x| if x > 0.0 { WIDE } else { 0.0 });
    close("@int(t,0,x) e^(-(t-5)^2/0.0001)", &xs, |x| if x > 0.0 { NARROW } else { 0.0 });
    // 式が下の端（中心の下の側へ伸びる）
    close("@int(t,x,10) e^(-(t-5)^2/0.0001)", &xs, |x| if x < 5.0 { NARROW } else { 0.0 });
    // 半無限
    close("@int(t,-∞,x) e^(-(t-5)^2/0.0001)", &xs, |x| if x > 5.0 { NARROW } else { 0.0 });
    let xs = [6.0, 40.0, 100.0, 1e3, -40.0, -1e3];
    close("@int(t,0,x) 1/(0.01+(t-5)^2)", &xs, |x| 10.0 * (((x - 5.0) / 0.1).atan() + 50f64.atan()));
}

/// #366: 幅 0.0001 の動く山 $\int_0^{10} e^{-(t-x)^2/0.0001}dt$（中心だけで分けると、値なしのほかに誤った値を黙って出す x があった）。
/// 端が数の積分と比べ、x ∈ [0.2, 9.8] は 0.01√π（Wolfram）とも比べる。$\int_{-\infty}^{\infty}$ は x によらず 0.01√π
#[test]
fn narrow_moving_peak_of_width_0_0001() {
    let src = "@int(t,0,10) e^(-(t-x)^2/0.0001)";
    let xs: Vec<f64> = (-8..=88).map(|k| k as f64 * 0.125).collect();
    for (&x, v) in xs.iter().zip(values(src, &xs)) {
        let want = constant(&format!("@int(t,0,10) e^(-(t-({x}))^2/0.0001)"));
        assert!((v - want).abs() <= 1e-8 * (1.0 + want.abs()), "{src}（x = {x}）: {v}（正しくは {want}）");
    }
    let inner: Vec<f64> = (0..=240).map(|k| 0.2 + k as f64 * 0.04).collect();
    close(src, &inner, |_| NARROW);
    close("@int(t,-∞,∞) e^(-(t-x)^2/0.0001)", &xs, |_| NARROW);
    close("@int(t,0,10) e^(-(t-x)^2/0.01)", &inner[10..231], |_| WIDE);
}

/// 山が 2 つ（t = 3 と t = −4）: それぞれの山の、区間が伸びうる側で分ける。遠い x で ±0.1√π（Wolfram）。
/// 近い x は `rc15_other_peak_forms` が端が数の積分と比べる
#[test]
fn two_narrow_peaks_far_from_the_centers() {
    let src = "@int(t,0,x)(e^(-(t-3)^2/0.01) + e^(-(t+4)^2/0.01))";
    let xs = [5.0, 40.0, 100.0, 1e3, 1e4, -5.0, -40.0, -100.0, -1e3, -1e4];
    close(src, &xs, |x| WIDE * x.signum());
}

/// #365: 山の無い式・幅の広い山（$h \ge 1$）は両側で分けない。展開した式の節の数が RC15 の後と同じか少ない
/// （分けた小区間の端が式のときに点の位置を短く書くので、中心で分ける式は少し減る）
#[test]
fn wide_peaks_are_not_split_at_the_sides() {
    fn nodes(src: &str) -> usize {
        let params = Params::new();
        let _d = expand::install(expand::Defs::parse("", &params));
        let e = graph_core::parser::parse(src).unwrap();
        expand::expand(&e, &params).unwrap().node_count()
    }
    // (式, RC15 の後の節の数)。e^{−t²} の 5861 は `render_correctness.rs` の `rc7_smooth_integrals_are_unchanged` も見る
    for (src, before) in [
        ("@int(t,0,x) e^(-t^2)", 5861),
        ("@int(t,0,x) 1/(1+t^2)", 6277),
        ("@int(t,0,x) sin(t^2)", 5029),
        ("@int(t,-∞,x) e^(-t^2/2)/sqrt(2π)", 27531),
        ("@int(t,0,x) e^(-(t-5)^2)", 20043),
        ("@int(t,0,10) x e^(-(t-5)^2/0.01)", 13387),
        ("@int(t,0,x) e^(-(t-y)^2)", 3349),
    ] {
        let n = nodes(src);
        assert!(n <= before, "{src}: 節 {n}（RC15 の後は {before}）");
    }
}

/// #365・#366: 細い山の曲線が、遠くまで・動く山の全体で切れない（線の頂点が 1 本につながる）
#[test]
fn narrow_peak_curves_are_unbroken() {
    graph_core::mesh::set_fixed_timing(true);
    definitions("");
    for (src, lo, hi, plateau) in [
        ("y=@int(t,0,x) e^(-(t-5)^2/0.01)", -20.0, 120.0, (6.0, 120.0, WIDE)),
        ("y=@int(t,0,x) e^(-(t-5)^2/0.0001)", -20.0, 120.0, (6.0, 120.0, NARROW)),
        ("y=@int(t,0,10) e^(-(t-x)^2/0.01)", -5.0, 15.0, (0.6, 9.4, WIDE)),
        ("y=@int(t,0,10) e^(-(t-x)^2/0.0001)", -5.0, 15.0, (0.2, 9.8, NARROW)),
        // #376: 幅 1 の山を遠くまで
        ("y=@int(t,0,x) e^(-t^2)", -1000.0, 2000.0, (10.0, 2000.0, 5.0 * WIDE)),
        ("y=@int(t,0,x) e^(-(t-5)^2)", -1000.0, 2000.0, (20.0, 2000.0, 10.0 * WIDE)),
    ] {
        let m = plot(
            src, &[lo, hi, -1.0, 1.0, -3.0, 3.0], 40, 24, "t", &[0.0, 5.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3],
            &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 1,
        )
        .unwrap_or_else(|_| panic!("{src} が描けない"));
        let pos = m.positions();
        let pts: Vec<[f32; 3]> = pos.chunks_exact(3).map(|p| [p[0], p[1], p[2]]).collect();
        let finite: Vec<bool> = pts.iter().map(|p| p[0].is_finite() && p[1].is_finite()).collect();
        let first = finite.iter().position(|&f| f).unwrap_or_else(|| panic!("{src}: 頂点が無い"));
        let last = finite.iter().rposition(|&f| f).unwrap();
        let breaks = finite[first..=last].iter().filter(|&&f| !f).count();
        let xs: Vec<f32> = pts.iter().filter(|p| p[0].is_finite()).map(|p| p[0]).collect();
        let (xmin, xmax) = xs.iter().fold((f32::INFINITY, f32::NEG_INFINITY), |(a, b), &x| (a.min(x), b.max(x)));
        eprintln!("{src}: 頂点 {}、切れ目 {breaks}、x {xmin}〜{xmax}", xs.len());
        assert_eq!(breaks, 0, "{src}: 線が {breaks} か所で切れている");
        let margin = 1e-3 * (hi - lo) as f32;
        assert!(xmin <= lo as f32 + margin && xmax >= hi as f32 - margin, "{src}: x が {xmin}〜{xmax} だけ");
        let (a, b, c) = plateau;
        let flat = pts[first..=last].iter().filter(|p| p[0] > a as f32 && p[0] < b as f32);
        assert!(flat.clone().count() > 10 && flat.clone().all(|p| (p[1] - c as f32).abs() < 1e-4), "{src}: {a} < x < {b} の y が {c} でない");
    }
}

/// #365・#366 の時間（timing の印）: 山の両側で分けるのは細い山だけ。山の無い式・幅の広い山は今までどおり速く
/// （上限は 2026-12-18 の fasttest でほかの作業者の組み立てと同時に測った 19〜86 ms の 2 倍余り。両側で分けると e^{−t²} が 4 倍になった）、
/// 細い山の曲線は、中心だけで分ける幅の広い山 $e^{-(t-5)^2}$ の 4 倍以下（同じ時に 1.2〜3.2 倍だった）
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "timing")]
fn narrow_peak_split_times() {
    graph_core::mesh::set_fixed_timing(true);
    definitions("");
    let best = |src: &str| {
        let mut ms = f64::INFINITY;
        for _ in 0..5 {
            let t = std::time::Instant::now();
            let _ = plot(
                src, &[-10.0, 10.0, -10.0, 10.0, -10.0, 10.0], 40, 24, "t", &[0.0, 5.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3],
                &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 1,
            );
            ms = ms.min(t.elapsed().as_secs_f64() * 1e3);
        }
        ms
    };
    for (src, limit) in [
        ("y=@int(t,0,x) e^(-t^2)", 60.0),
        ("y=@int(t,0,x) 1/(1+t^2)", 60.0),
        ("y=@int(t,0,x) sin(t^2)", 80.0),
        ("y=@int(t,-∞,x) e^(-t^2/2)/sqrt(2π)", 200.0),
        ("y=@int(t,0,x) e^(-(t-5)^2)", 200.0),
    ] {
        let ms = best(src);
        eprintln!("{src}: {ms:.1} ms（上限 {limit} ms）");
        assert!(ms <= limit, "{src}: {ms:.1} ms（上限 {limit} ms）");
    }
    let wide = best("y=@int(t,0,x) e^(-(t-5)^2)");
    for src in ["y=@int(t,0,x) e^(-(t-5)^2/0.01)", "y=@int(t,0,x) e^(-(t-5)^2/0.0001)", "y=@int(t,0,x) 1/(0.01+(t-5)^2)", "y=@int(t,0,10) e^(-(t-x)^2/0.01)"] {
        let ms = best(src);
        eprintln!("{src}: {ms:.1} ms（幅の広い山 {wide:.1} ms の {:.2} 倍）", ms / wide);
        assert!(ms <= 4.0 * wide, "{src}: {ms:.1} ms（幅の広い山 {wide:.1} ms）");
    }
}

/// 誤差関数（テストの中だけの独立な計算: |x| < 3 はテイラー級数、それより遠くは連分数）
fn erf(x: f64) -> f64 {
    let z = x.abs();
    let v = if z < 3.0 {
        let (mut term, mut sum) = (z, z);
        for n in 1..200 {
            term *= -z * z / n as f64;
            sum += term / (2 * n + 1) as f64;
        }
        2.0 / std::f64::consts::PI.sqrt() * sum
    } else {
        let mut f = z;
        for k in (1..=60).rev() {
            f = z + 0.5 * k as f64 / f;
        }
        1.0 - (-z * z).exp() / (std::f64::consts::PI.sqrt() * f)
    };
    v.copysign(x)
}

/// 式を x・y の関数として展開・命令列にした値（実数でなければ NaN）
fn surface_values(src: &str, xs: &[f64], ys: &[f64]) -> Vec<f64> {
    let params = Params::new();
    let _d = expand::install(expand::Defs::parse("", &params));
    let e = graph_core::parser::parse(src).unwrap_or_else(|e| panic!("{src}: {e}"));
    let e = expand::expand(&e, &params).unwrap_or_else(|e| panic!("{src}: {e}"));
    let p = Program::compile_with(&e, &["x", "y"], &params).unwrap_or_else(|e| panic!("{src}: {e}"));
    let mut out = vec![num_complex::Complex64::new(0.0, 0.0); xs.len()];
    p.eval_batch(&[xs, ys], &mut out);
    out.iter().map(|c| if c.im == 0.0 { c.re } else { f64::NAN }).collect()
}

/// 山の近くから 10⁹ まで、正と負の x
fn near_and_far() -> Vec<f64> {
    let mut xs: Vec<f64> = (-80..=80).map(|k| k as f64 * 0.25).collect();
    for k in 0..=70 {
        let v = 20.0 * 10f64.powf(k as f64 * 0.11);
        xs.extend([v, -v]);
    }
    xs
}

/// #376 の 1: 幅 1 以上の指数の山は、端がどれだけ遠くても値がある（前は x ≥ 251 ほどで値なし）。
/// $\int_0^x e^{-t^2}dt = \frac{\sqrt\pi}{2}\operatorname{erf}x$ などの式と比べる
#[test]
fn wide_gaussian_at_any_distance() {
    let half = 0.5 * std::f64::consts::PI.sqrt();
    let s2 = std::f64::consts::SQRT_2;
    let xs = near_and_far();
    close("@int(t,0,x) e^(-t^2)", &xs, |x| half * erf(x));
    close("@int(t,x,0) e^(-t^2)", &xs, |x| -half * erf(x));
    close("@int(t,0,x) exp(-t^2)", &xs, |x| half * erf(x));
    close("@int(t,0,x) e^(-(t-5)^2)", &xs, |x| half * (erf(x - 5.0) + erf(5.0)));
    close("@int(t,0,x) e^(-(t-5)^2/9)", &xs, |x| 3.0 * half * (erf((x - 5.0) / 3.0) + erf(5.0 / 3.0)));
    close("@int(t,-∞,x) e^(-t^2/2)/sqrt(2π)", &xs, |x| 0.5 * (1.0 + erf(x / s2)));
    close("@int(t,x,∞) e^(-t^2/2)/sqrt(2π)", &xs, |x| 0.5 * (1.0 - erf(x / s2)));
    // 多項式の因子: ∫_0^x t² e^{−t²} dt = √π/4 erf x − x/2 e^{−x²}
    close("@int(t,0,x) t^2 e^(-t^2)", &xs, |x| 0.5 * half * erf(x) - 0.5 * x * (-x * x).exp());
    // 両端が式（窓に寄せない。区間が狭いので値はある）・端の式が 1 次式でない・山が 2 つ
    close("@int(t,x,x+1) e^(-t^2)", &xs, |x| half * (erf(x + 1.0) - erf(x)));
    close("@int(t,0,x^2) e^(-t^2)", &xs, |x| half * erf(x * x));
    close("@int(t,0,x)(e^(-(t-3)^2) + e^(-(t+4)^2))", &xs, |x| {
        half * (erf(x - 3.0) + erf(3.0) + erf(x + 4.0) - erf(4.0))
    });
    // 跳びと山: 窓の中の跳び（t = 1・−2）と、窓の外の跳び（t = 100・−40）
    close("@int(t,0,x) e^(-t^2) sign(t-1)", &xs, |x| half * if x > 1.0 { erf(x) - 2.0 * erf(1.0) } else { -erf(x) });
    close("@int(t,0,x) e^(-t^2) sign(t+2)", &xs, |x| half * if x < -2.0 { -erf(x) - 2.0 * erf(2.0) } else { erf(x) });
    close("@int(t,0,x) e^(-t^2) sign(t-100)", &xs, |x| -half * erf(x));
    close("@int(t,0,x) e^(-t^2) sign(t+40)", &xs, |x| half * erf(x));
    // 細い山（#365）も同じ
    close("@int(t,0,x) e^(-(t-5)^2/0.0001)", &xs, |x| 0.01 * half * (erf((x - 5.0) * 100.0) + 1.0));
}

/// #376: 窓に寄せるのは、中身のどの項も指数の山のときだけ。遠くで 0 にならない項があれば、寄せずに今までどおりの値
#[test]
fn bodies_with_a_tail_are_not_clamped() {
    let half = 0.5 * std::f64::consts::PI.sqrt();
    let xs = [-60.0, -40.0, -29.0, -3.0, 2.0, 29.0, 40.0, 60.0];
    close("@int(t,0,x)(e^(-t^2) + 1)", &xs, |x| half * erf(x) + x);
    close("@int(t,0,x)(e^(-t^2) + 1/(1+t^2))", &xs, |x| half * erf(x) + x.atan());
    // e^{10t−25} e^{−t²} の本当の山は t = 5
    close("@int(t,0,x) e^(10t-25) e^(-t^2)", &[-3.0, 2.0, 5.0], |x| half * (erf(x - 5.0) + erf(5.0)));
    // 窓が決まる中身・決まらない中身（e^{60t} e^{−t²} の本当の山 t = 30 は t² の山の窓の外。パラメータ a で動く山も入れない）
    let window = |src: &str| graph_core::breakpoints::vanishing_window(&graph_core::parser::parse(src).unwrap(), "t", 28.0);
    assert_eq!(window("e^(-t^2)"), Some((-28.0, 28.0)));
    assert_eq!(window("x t^2 cos(t) e^(-t^2)"), Some((-28.0, 28.0)));
    assert_eq!(window("e^(-(t-5)^2) - e^(-(t+4)^2)/2"), Some((-32.0, 33.0)));
    for src in ["e^(60t) e^(-t^2)", "e^(-t^2) + 1", "e^(-t^2) + 1/(1+t^2)", "e^(-t^2)/(t-50)", "e^(t^2)", "e^(-t)", "e^(-(t-a)^2)", "e^(-(t-x)^2)", "1/(1+t^2)", "x"] {
        assert_eq!(window(src), None, "{src}");
    }
}

/// #376 の 2: 裾の長い細い山は $t = c + h\sinh v$ の置き換えで、x = 10⁷ まで値がある（前は x ≥ 2800 ほどで値なし）。arctan の式と比べる
#[test]
fn narrow_long_tail_up_to_ten_million() {
    let xs: Vec<f64> = near_and_far().into_iter().filter(|x| x.abs() <= 1e7).collect();
    for (src, c, h) in [
        ("@int(t,0,x) 1/(0.01+(t-5)^2)", 5.0, 0.1),
        ("@int(t,0,x) 1/(0.0001+(t-5)^2)", 5.0, 0.01),
        ("@int(t,0,x) 1/(0.25+t^2)", 0.0, 0.5),
        ("@int(t,0,x) 2/(0.02+2(t+3)^2)", -3.0, 0.1),
    ] {
        close(src, &xs, |x: f64| (((x - c) / h).atan() + (c / h as f64).atan()) / h);
    }
    close("@int(t,x,0) 1/(0.01+(t-5)^2)", &xs, |x| -10.0 * (((x - 5.0) / 0.1).atan() + 50f64.atan()));
    // 2 乗の分母: ∫ dt/(h² + t²)² = t/(2h²(h² + t²)) + arctan(t/h)/(2h³)
    close("@int(t,0,x) 1/(0.25+t^2)^2", &xs, |x| 2.0 * x / (0.25 + x * x) + 4.0 * (2.0 * x).atan());
    // 分子に t（遠くで 1/t）: ½ log((0.25 + x²)/0.25)
    close("@int(t,0,x) t/(0.25+t^2)", &xs, |x| 0.5 * (1.0 + 4.0 * x * x).ln());
}

/// #376: 複素数の道の asinh も、負の大きい値で桁落ちしない（奇関数）
#[test]
fn complex_asinh_is_accurate_on_the_negative_side() {
    for x in [-1e9f64, -3e7, -1e3, -2.0, -1e-3, 0.0, 2.0, 1e9] {
        let v = graph_core::functions::Func::Asinh.call(&[num_complex::Complex64::new(x, 0.0)]);
        assert!((v.re - x.asinh()).abs() <= 1e-14 * (1.0 + x.asinh().abs()) && v.im == 0.0, "asinh({x}) = {v}");
    }
}

/// #376 の 3: 端が式の動く山の曲面 $z = \int_0^x e^{-(t-y)^2}dt = \frac{\sqrt\pi}{2}(\operatorname{erf}(x-y) + \operatorname{erf}y)$ は、
/// 既定の範囲 ±10 のすべての点で値がある（前は角で値なし）。山の中心が決まった曲面は、もっと遠くても値がある
#[test]
fn gaussian_surfaces_have_values_everywhere() {
    let half = 0.5 * std::f64::consts::PI.sqrt();
    let check = |src: &str, range: f64, want: &dyn Fn(f64, f64) -> f64| {
        let grid: Vec<(f64, f64)> =
            (0..=80).flat_map(|i| (0..=80).map(move |j| (range * (i as f64 / 40.0 - 1.0), range * (j as f64 / 40.0 - 1.0)))).collect();
        let (xs, ys): (Vec<f64>, Vec<f64>) = grid.iter().copied().unzip();
        for (&(x, y), v) in grid.iter().zip(surface_values(src, &xs, &ys)) {
            let w = want(x, y);
            assert!((v - w).abs() <= 1e-8 * (1.0 + w.abs()), "{src}（{x}, {y}）: {v}（正しくは {w}）");
        }
    };
    check("@int(t,0,x) e^(-(t-y)^2)", 10.0, &|x, y| half * (erf(x - y) + erf(y)));
    check("@int(t,0,x) e^(-(t-y)^2)", 12.0, &|x, y| half * (erf(x - y) + erf(y)));
    check("@int(t,0,x) y e^(-(t-1)^2)", 1000.0, &|x, y| y * half * (erf(x - 1.0) + erf(1.0)));
    check("@int(t,0,x) y e^(-t^2)", 1000.0, &|x, y| y * half * erf(x));
}
