//! 広義積分・特異点のある積分（計画 `docs/plan-stage2b-integrals.md` の 4 章。#109 #110 #111 #112 #113 #159）。
//! 式は利用者が打つ LaTeX を `web/src/lib/latex.ts` で変換したもの。値は手で計算した厳密な値

use graph_core::equation::{compile_with, eval_constant, Plot, Space};
use std::f64::consts::{E, PI};

fn close(src: &str, want: f64, rel: f64) {
    match eval_constant(src) {
        Ok(v) => assert!((v - want).abs() <= rel * want.abs().max(1.0), "{src}: {v} （正しくは {want}）"),
        Err(e) => panic!("{src}: {e}（正しくは {want}）"),
    }
}

/// 値を出さずに、理由を出す（発散する・収束を確かめられない）。理由の文に `why` が入っていること
fn refused(src: &str, why: &str) {
    match eval_constant(src) {
        Ok(v) => panic!("{src}: {v} を返した（{why}と出すはず）"),
        Err(e) => assert!(e.contains(why), "{src}: 「{e}」（{why}と出すはず）"),
    }
}

const DIVERGES: &str = "発散";

/// 4.1 発散するものは、値を出さない（#109 #111）
#[test]
fn divergent_integrals_are_refused() {
    refused("@int(t,0,1)(((1)/(t)))", DIVERGES);
    refused("@int(t,-1,1)(((1)/(t)))", DIVERGES);
    refused("@int(t,-1,1)(((1)/(t^(2))))", DIVERGES);
    refused("@int(t,0,2)(tan t)", DIVERGES);
    refused("@int(t,0,1)(((1)/(t-0.3)))", DIVERGES);
    refused("@int(t,0,1)(((1)/(t^(1.5))))", DIVERGES);
    // ∞ までの積分
    refused("@int(t,0,∞)(sin (t))", "収束しません");
    refused("@int(t,0,∞)(cos (t))", "収束しません");
    refused("@int(t,0,∞)(t sin t)", "収束しません");
    // 今まで弾いていたものも弾いたまま
    refused("@int(t,1,∞)(((1)/(t)))", "収束しない");
    refused("@int(t,0,∞)(((1)/(1+t)))", "収束しない");
    refused("@int(t,0,∞)(1)", "収束しない");
}

/// 4.1 収束が遅すぎて確かめられないものは、そう出して値を出さない（決めたこと 2）
#[test]
fn too_slow_integrals_say_so() {
    // 端が 0 なら、前は「確かめられません」だったこの 2 つも値が出る（quad_tail.rs）。0 でない端では、点の丸めで決められないまま
    close("@int(t,0,1)(((1)/(t^(0.97))))", 100.0 / 3.0, 1e-9);
    close("@int(t,0,0.5)(((1)/(t (ln t)^(2))))", 1.0 / 2f64.ln(), 1e-9);
    refused("@int(t,1,2)(((1)/((t-1)^(0.97))))", "確かめられません");
    // 振動の小さくなり方が遅い（収束はするが、零点 48 個では確かめられない）
    refused("@int(t,1,∞)(((sin t)/(t^(0.1))))", "確かめられません");
}

/// 4.2 端で発散するが積分できるもの（#109 の対照）
#[test]
fn integrable_end_singularities() {
    close("@int(t,0,1)(((1)/(sqrt(t))))", 2.0, 1e-8);
    close("@int(t,-1,1)(((1)/(sqrt(abs(t)))))", 4.0, 1e-8);
    close("@int(t,0,1)(((1)/(t^(0.9))))", 10.0, 1e-8);
    close("@int(t,0,1)(ln t)", -1.0, 1e-8);
    close("@int(t,0,1)(((ln t)^(2)))", 2.0, 1e-8);
    // sin 1 − Ci(1)
    close("@int(t,0,1)(sin (((1)/(t))))", 0.504_067_061_906_928_4, 1e-8);
    // 1/√ の形で発散する端が両方
    close("@int(t,-1,1)(((1)/(sqrt(1-t^(2)))))", PI, 1e-8);
}

/// 4.2 区間の中の特異点（#110）。どこに置いても、そこで分けた計算と同じ
#[test]
fn interior_singularities() {
    for c in [0.25f64, 0.5, 0.3183, 0.123_456_789] {
        let src = format!("@int(t,0,1)(((1)/(sqrt(abs(t-{c})))))");
        close(&src, 2.0 * (c.sqrt() + (1.0 - c).sqrt()), 1e-8);
    }
    // 区間の外の特異点
    close("@int(t,0,1)(((1)/(sqrt(abs(t-2)))))", 2.0 * (2f64.sqrt() - 1.0), 1e-8);
}

/// 4.2 場合分けの細いパルス（#159）
#[test]
fn narrow_pulses() {
    for left in [0.123456, 0.234567, 0.435678, 0.765432, 0.891234] {
        for w in [0.01, 1e-4, 1e-6] {
            let right = format!("{:.9}", left + w);
            let src = format!("@int(t,0,1)(@cases(1, {left}<t<{right}; 0))");
            close(&src, w, 1e-6);
        }
    }
    close("@int(t,0,1)(@cases(1, t>=0.99999; 0))", 1e-5, 1e-6);
}

/// 4.2 振動する ∞ までの積分（#111 の対照・#112）
#[test]
fn oscillatory_infinite_integrals() {
    close("@int(t,0,∞)(((sin (t))/(t)))", PI / 2.0, 1e-8);
    close("@int(t,0,∞)(sinc(t))", PI / 2.0, 1e-8);
    close("@int(t,0,∞)(@cases(1, t=0; ((sin (t))/(t))))", PI / 2.0, 1e-8);
    close("@int(t,0,∞)(((sin t)/(sqrt(t))))", (PI / 2.0).sqrt(), 1e-8);
    close("@int(t,0,∞)(e^(-t) sin (t))", 0.5, 1e-8);
    close("@int(t,0,∞)(sin (t^(2)))", (PI / 8.0).sqrt(), 1e-8);
    close("@int(t,1,∞)(((sin (t))/(t)))", 0.624_713_256_427_713_6, 1e-8);
    close("@int(t,0,∞)(((cos t)/(1+t^(2))))", PI / (2.0 * E), 1e-8);
}

/// 4.2 ふつうの積分は今までどおり
#[test]
fn ordinary_integrals() {
    close("@int(t,0,1)(t^(2))", 1.0 / 3.0, 1e-12);
    close("@int(t,0,100)(sin (t))", 1.0 - 100f64.cos(), 1e-10);
    close("@int(t,0,1)(abs(t-0.3))", 0.29, 1e-12);
    close("@int(t,0,∞)(e^(-t^(2)))", PI.sqrt() / 2.0, 1e-10);
    close("@int(t,1,0)(t)", -0.5, 1e-12);
    close("@int(t,0,100)(sin (t^(2)))", 0.631_417_921_867_157_2, 1e-8);
    close("@int(t,0,3)(floor(t))", 3.0, 1e-10);
}

/// 4.2 変数上限の積分の曲線（#113）: 描いた点は正しく、誤差の大きい点は描かない（NaN）
#[test]
fn variable_upper_limit() {
    let sp = Space::standard();
    let ps = Default::default();
    let at = |src: &str, xs: &[f64]| -> Vec<f64> {
        let Ok(Plot::Explicit { prog, .. }) = compile_with(src, &ps, &sp) else { panic!("{src} が陽関数にならない") };
        let ys = vec![0.0; xs.len()];
        let mut out = vec![num_complex::Complex64::new(0.0, 0.0); xs.len()];
        prog.eval_batch(&[xs, &ys], &mut out);
        out.iter().map(|c| if c.im == 0.0 { c.re } else { f64::NAN }).collect()
    };
    let xs = [0.5, 1.0, 3.0, 10.0, 50.0, 100.0];
    for (x, v) in xs.iter().zip(at("z= @int(t,0,x)(t^(2))", &xs)) {
        assert!((v - x * x * x / 3.0).abs() <= 1e-9 * (x * x * x), "∫_0^{x} t² dt = {v}");
    }
    for (x, v) in xs.iter().zip(at("z= @int(t,0,x)(((1)/(sqrt(t))))", &xs)) {
        assert!(v.is_nan() || (v - 2.0 * x.sqrt()).abs() <= 1e-6 * x.sqrt(), "∫_0^{x} 1/√t dt = {v}");
    }
    let near = |x: f64| eval_constant(&format!("@int(t,0,{x})(sin (t^(2)))")).unwrap();
    let xs: Vec<f64> = (1..=200).map(|k| k as f64 * 0.5).collect();
    let vs = at("z= @int(t,0,x)(sin (t^(2)))", &xs);
    let mut drawn = 0;
    for (x, v) in xs.iter().zip(&vs) {
        if v.is_nan() {
            continue;
        }
        drawn += 1;
        assert!((v - near(*x)).abs() <= 1e-3, "∫_0^{x} sin t² dt = {v}（正しくは {}）", near(*x));
    }
    assert!(drawn >= 8, "x の小さい所は描く（{drawn} 点）");
    // 下の端で発散する積分は、曲線にしない
    assert!(compile_with("z= @int(t,0,x)(((1)/(t)))", &ps, &sp).is_err());
}

/// コーシーの主値（決めたこと 1: ふつうの積分では出さず、PV と書いたときだけ）
#[test]
fn principal_values() {
    close("@pvint(t,-1,1)(((1)/(t)))", 0.0, 1e-10);
    close("@pvint(t,-1,2)(((1)/(t)))", 2f64.ln(), 1e-9);
    close("@pvint(t,0,3)(((1)/(t-1)))", 2f64.ln(), 1e-9);
    // 2 Shi(1)
    close("@pvint(t,-1,1)(((e^(t))/(t)))", 2.114_501_750_751_457, 1e-9);
    // 特異点の無い積分は、ふつうの積分と同じ
    close("@pvint(t,0,1)(t^(2))", 1.0 / 3.0, 1e-12);
    // 主値でも発散するもの
    refused("@pvint(t,-1,1)(((1)/(t^(2))))", DIVERGES);
    refused("@pvint(t,0,1)(((1)/(t)))", DIVERGES);
    // ふつうの積分では、主値を出さない
    refused("@int(t,-1,2)(((1)/(t)))", DIVERGES);
}

/// 区間の中の偶数位の極（1 − cos x の 0・(x² − 2)²・(x − 3)²）で発散する積分は「発散」と出す。
/// 「実数の値になりません」や有限の値（累次積分で 78.05、(x² − 2)² で 3.0 × 10^{15}）にしない
#[test]
fn even_order_interior_poles_diverge() {
    refused("@int(x,-1,2)(1/(1-cos x))", DIVERGES);
    refused("@int(x,0,2)(1/(x^4-4x^2+4))", DIVERGES);
    refused("@int(x,0,2)(1/(x^2-2)^2)", DIVERGES);
    refused("@int(x,2,4)(1/(x^2-6x+9))", DIVERGES);
    refused("@int(y,0,1)(@int(x,-1,2)(1/(1-cos x)))", DIVERGES);
}

/// 端の大きさに比べてとても短い区間（10^6 から 10^{−4}）でも、端の発散を見る
#[test]
fn tiny_interval_far_from_origin_diverges() {
    refused("@int(x,10^6,10^6+10^(-4))(1/(x-10^6))", DIVERGES);
    refused("@int(x,10^6,10^6+10^(-4))(1/(x-10^6)^2)", DIVERGES);
}

/// #299・#302 を直したときの対照: 今までの発散の文はそのまま、収束する積分は値を出す
#[test]
fn even_order_and_tiny_interval_controls() {
    // 相対誤差で比べる（値が小さいので、`close` の絶対の許し幅では緩すぎる）
    let rel = |src: &str, want: f64, tol: f64| {
        let v = eval_constant(src).unwrap_or_else(|e| panic!("{src}: {e}（正しくは {want}）"));
        assert!((v - want).abs() <= tol * want.abs(), "{src}: {v} （正しくは {want}）");
    };
    // ∫_{−1}^{1} dx/x² の文は今のまま
    assert_eq!(
        eval_constant("@int(x,-1,1)(1/x^2)").unwrap_err(),
        "積分は発散します（x = 0 の近くで、中身の大きさが |x|^(−2) のように大きくなる。−1 乗かそれより速く大きくなると、面積は有限になりません）"
    );
    // 1 − cos x の 0 は、丸めで cos x = 1 になる幅（|x| < 1.05 × 10⁻⁸）の真ん中 0 で分けて、その点と累乗を言う
    let e = eval_constant("@int(x,-1,2)(1/(1-cos x))").unwrap_err();
    assert!(e.contains("x = 0 の近く") && e.contains("|x|^(−2)"), "{e}");
    // 累次積分は内側の発散を外へ伝え、内側が収束するなら今までどおり値を出す（∫₀¹∫₀¹ dx/√x dy = 2・∫₀¹∫₋₁² √(1 − cos x) dx dy）
    let e = eval_constant("@int(y,0,1)(@int(x,-1,2)(1/(1-cos x)))").unwrap_err();
    assert!(e.contains("内側の x の積分が発散"), "{e}");
    close("@int(y,0,1)(@int(x,0,1)(1/sqrt(x)))", 2.0, 1e-8);
    close("@int(y,0,1)(@int(x,-1,2)(sqrt(1-cos x)))", 2f64.sqrt() * (4.0 - 2.0 * 0.5f64.cos() - 2.0 * 1f64.cos()), 1e-8);
    // 端の大きさに比べて短い区間でも、収束する積分は値を出す。端の数 10⁶ の丸めで点の位置が 1.2 × 10⁻¹⁰ 刻みにしか取れないので、
    // 相対 10⁻⁴ ほどしか合わない（区間の幅は f64 で 0.0000999999465。mpmath: 2√(b − a)、(b − a)(ln(b − a) − 1)、cos a − cos b）
    rel("@int(x,10^6,10^6+10^(-4))(1/sqrt(x-10^6))", 0.019_999_994_654_207_707, 2e-4);
    rel("@int(x,10^6,10^6+10^(-4))(ln(x-10^6))", -0.001_021_033_544_832_004, 2e-4);
    rel("@int(x,10^6,10^6+10^(-4))(sin(x))", -0.000_034_994_647_693_247_89, 2e-4);
    // 端の数の ulp の数個分しかない区間は、端の近くを調べられないので値を出さない（前は端の近くを全部捨てて 0 を返していた）
    refused("@int(x,10^6,10^6+10^(-9))(1/(x-10^6))", "調べられません");
}

/// 累次積分の内側の区間の途中にある特異点・境目（x = y。外側の変数で動く）も分けて計算する（#356）。
/// 値は mpmath と手の計算（∫₀¹ |x − y|^(−1/2) dx = 2√y + 2√(1 − y)、∫₀¹ ln|x − y| dx = y ln y + (1 − y) ln(1 − y) − 1）
#[test]
fn iterated_inner_singularity_moving_with_outer_variable() {
    close("@int(y,0,1)(@int(x,0,1)(abs(x-y)^(-1/2)))", 8.0 / 3.0, 1e-9);
    close("@int(y,0,1)(@int(x,0,1)(ln(abs(x-y))))", -1.5, 1e-9);
    close("@int(y,0,1)(@int(x,0,y)((y-x)^(-1/2)))", 4.0 / 3.0, 1e-12);
    // 折れる・飛ぶ所が動く形も、分けると丸めの程度まで合う（前は 0.33333330・0.66666665・−1.3 × 10⁻⁵・5.99999999998）
    close("@int(y,0,1)(@int(x,0,1)(abs(x-y)))", 1.0 / 3.0, 1e-14);
    close("@int(y,0,1)(@int(x,0,1)(max(x,y)))", 2.0 / 3.0, 1e-14);
    close("@int(y,0,1)(@int(x,0,1)(sign(x-y)))", 0.0, 1e-14);
    close("@int(y,0,2)(@int(x,0,2)(floor(x+y)))", 6.0, 1e-14);
    close("@int(y,0,π)(@int(x,0,π)(abs(sin(x-y))))", 2.0 * PI, 1e-14);
    close("@int(z,0,1)(@int(y,0,1)(@int(x,0,1)(abs(x-y))))", 1.0 / 3.0, 1e-14);
    // 動かない点も、外側の変数の値ごとに同じ所で分ける（mpmath: 2(√0.3 + √0.7)）
    close("@int(y,0,1)(@int(x,0,1)(abs(x-0.3)^(-1/2)))", 2.768_765_168_078_483_3, 1e-12);
}

/// 内側の分ける点（±y）が外側の点（y = 0）で重なっても、誤った値を出さない（#360）。外側の積分を、内側の分ける点が
/// 重なる所・内側の端から出ていく所で分ける。値は mpmath（3B(1/2, 2/3) とその 1/4、8√2/3、16√2/3、2π/3、
/// 3B(1/2, 2/3) + ∫₁^1.3∫₋₁¹ (y² − x²)^(−1/3) dx dy）と手の計算（2∫∫ ln|x − y| = 8 ln 2 − 12）
#[test]
fn iterated_moving_breakpoints_that_merge() {
    close("@int(y,-1,1)(@int(x,-1,1)(abs(x^2-y^2)^(-1/3)))", 7.761_328_677_689_372, 1e-9);
    close("@int(y,0,1)(@int(x,0,1)(abs(x^2-y^2)^(-1/3)))", 1.940_332_169_422_342_9, 1e-9);
    close("@int(y,-1,1.3)(@int(x,-1,1)(abs(x^2-y^2)^(-1/3)))", 8.390_488_812_164_194, 1e-9);
    close("@int(y,-1,1)(@int(x,-1,1)(ln(abs(x^2-y^2))))", 8.0 * 2f64.ln() - 12.0, 1e-9);
    close("@int(y,-1,1)(@int(x,-1,1)(abs(x^2-y^2)^(1/2)))", 2.0 * PI / 3.0, 1e-9);
    // 分ける点 x = y が内側の端から出ていく所（y = 1）・内側の端の上を動く所（y = ±1）。前は 3.7336・6.9251（正しくは 3.7712・7.5425）
    close("@int(y,0,2)(@int(x,0,1)(abs(x-y)^(-1/2)))", 8.0 * 2f64.sqrt() / 3.0, 1e-9);
    close("@int(y,-1,1)(@int(x,-1,1)(abs(x-y)^(-1/2)))", 16.0 * 2f64.sqrt() / 3.0, 1e-9);
    // 求めきれないときは、値を出さずに理由を言う（前は、点の和の道に戻って誤りの印なしに外れた値を出していた）。
    // 円 x² + y² = 1/2 の上で、y = ±1/√2 では内側の積分が対数で発散する（累次積分は 9.8877。mpmath）
    match eval_constant("@int(y,-1,1)(@int(x,-1,1)(abs(x^2+y^2-0.5)^(-1/2)))") {
        Ok(v) => assert!((v - 9.887_690_178_592_206).abs() <= 1e-6 * 9.9, "{v}（正しくは 9.8877）"),
        Err(e) => assert!(e.contains("確かめられません"), "{e}"),
    }
}

/// 2 つの速さで揺れる積分: 積を和に直すと、位相が 1 つの項ごとに収束を確かめられる。
/// 値は ∫_{-∞}^∞ e^{i(x² + bx)} dx = √π e^{iπ/4} e^{−ib²/4} から
#[test]
fn products_of_waves_are_taken_apart() {
    let half = |b: f64| 0.5 * PI.sqrt() * (PI / 4.0 - b * b / 4.0).cos();
    close("@int(x,0,∞)(cos x cos x^(2))", half(1.0), 1e-8);
    close("@int(x,0,∞)(cos (2x) cos (x^(2)))", half(2.0), 1e-8);
    close("@int(x,-∞,∞)(cos x cos x^(2))", 2.0 * half(1.0), 1e-8);
    close("@int(x,0,∞)(cos x sin x^(2))", 0.5 * PI.sqrt() * (PI / 4.0 - 0.25).sin(), 1e-8);
    // 奇関数との積（全体では 0）と、和の形で書いた行・定義どおりに分けた行が、同じ値
    close("@int(x,-∞,∞)(sin x cos x^(2))", 0.0, 1e-8);
    let v = eval_constant("@int(x,0,∞)(sin x sin x^(2))").unwrap();
    close("@int(x,0,∞)(((cos (x^(2)-x)- cos (x^(2)+x))/(2)))", v, 1e-9);
    assert!((v - 0.491_699_677_7).abs() < 1e-8, "{v}");
    // 定数の項が残るもの・大きさが減らないものは、値を出さない
    refused("@int(x,0,∞)(cos ^(2)(x^(2)))", "収束しない");
    refused("@int(x,0,∞)((cos x^(2))^(2))", "収束しない");
    for src in ["@int(x,0,∞)(sin x cos x)", "@int(x,0,∞)(cos x cos (2x))", "@int(x,0,∞)(x cos x cos x^(2))", "@int(x,1,∞)(((sin x cos x)/(x^(0.05))))"] {
        assert!(eval_constant(src).is_err(), "{src} に値を出した");
    }
}
