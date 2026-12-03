//! 積分の見せ方（計画 `docs/plan-integral-views.md`）の物差し。
//! IV1: 累積関数 $F(x) = \int_a^x f(t)\,dt$ の値・上端についての微分・定義されない所（#167）

use graph_core::equation::{compile_with, eval_constant, Plot, Space};

fn close(src: &str, want: f64, tol: f64) {
    match eval_constant(src) {
        Ok(v) => assert!((v - want).abs() <= tol, "{src}: {v}（正しくは {want}）"),
        Err(e) => panic!("{src}: {e}（正しくは {want}）"),
    }
}

/// 値なし（誤りか NaN）
fn undefined(src: &str) {
    if let Ok(v) = eval_constant(src) {
        assert!(!v.is_finite(), "{src}: {v} を返した（値なしのはず）");
    }
}

/// 曲線 `y = …` を 2D 表示で描いたときの、有限な頂点 (x, y)
fn curve(src: &str) -> Vec<[f32; 2]> {
    let dom = [-5.0, 5.0, -5.0, 5.0, -1.0, 1.0];
    let m = graph_core::plot(
        src, &dom, 40, 24, "t", &[0.0, 10.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0,
        false, true, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("{src} が描けない"));
    m.positions().chunks(3).filter(|p| p[0].is_finite() && p[1].is_finite()).map(|p| [p[0], p[1]]).collect()
}

/// 端に座標のある積分の値（x に数を入れたもの）と、上端についての微分（連鎖律も）
#[test]
fn cumulative_values() {
    close("@int(t,0,π)(sin t)", 2.0, 1e-9);
    close("@int(t,0,-2)(sin t)", 1.0 - 2f64.cos(), 1e-9);
    close("@int(t,0,-2)(sin t)", 1.4161468365, 1e-9);
    close("@at(@diff(x) ( @int(t,0,x)(sin t)),x,1)", 1f64.sin(), 1e-8);
    close("@at(@diff(x) ( @int(t,0,x^(2))(sin t)),x,1)", 2.0 * 1f64.sin(), 1e-8);
    // 上端 < 下端（∫_1^0 = −∫_0^1）
    close("@int(t,1,0)(t)", -0.5, 1e-12);
}

/// 定義されない所: 区間の中・端に、積分できない極がある
#[test]
fn cumulative_holes() {
    for x in ["-1", "-0.5", "0"] {
        undefined(&format!("@int(t,1,{x})(((1)/(t)))"));
    }
    close("@int(t,1,0.5)(((1)/(t)))", -std::f64::consts::LN_2, 1e-9);
    close("@int(t,0,1.5)(tan t)", 2.6487836540, 1e-8);
    undefined("@int(t,0,2)(tan t)");
}

/// 曲線の道（変数の端の積分を点ごとに求める）でも、区間の中の極で発散する所は描かない（#167 で見つけた誤り）
#[test]
fn cumulative_curves_skip_poles() {
    graph_core::definitions("");
    // 1/t: x ≤ 0 では、1 から x までの間に t = 0 がある（今までは x = −1 の点が 1 つ出ていた）
    let pts = curve("y= @int(t,1,x)(((1)/(t)))");
    assert!(pts.iter().any(|p| p[0] > 2.0), "x > 0 は描く");
    let bad: Vec<_> = pts.iter().filter(|p| p[0] <= 0.0).collect();
    assert!(bad.is_empty(), "x ≤ 0 に有限な頂点がある: {:?}", &bad[..bad.len().min(5)]);
    for p in pts.iter().filter(|p| p[0] > 0.2) {
        assert!((p[1] as f64 - (p[0] as f64).ln()).abs() < 1e-3, "ln x からずれた点 {p:?}");
    }
    // 1/(t − 2)²: x ≥ 2 は描かない
    let pts = curve("y= @int(t,0,x)(((1)/((t-2)^(2))))");
    assert!(pts.iter().any(|p| p[0] < 1.0), "x < 2 は描く");
    assert!(pts.iter().all(|p| p[0] < 2.0), "x ≥ 2 に有限な頂点がある");
    // tan: x = ±π/2 を越えた所は描かない
    let pts = curve("y= @int(t,0,x)(tan t)");
    assert!(pts.iter().any(|p| (p[0] - 1.0).abs() < 0.1), "x = 1 の近くは描く");
    assert!(pts.iter().all(|p| (p[0] as f64).abs() < std::f64::consts::FRAC_PI_2), "|x| ≥ π/2 に有限な頂点がある");
    // 積分できる特異点（1/√|t|）は、極として扱わない（越えた所は、点ごとの和の誤差の見積もりで描くかが決まる）
    let mut f = |ts: &[f64], out: &mut [f64]| {
        for (o, t) in out.iter_mut().zip(ts) {
            *o = 1.0 / t.abs().sqrt();
        }
    };
    assert!(graph_core::quad::end_check(&mut f, 0.0, 1.0, 1.0).is_none() && graph_core::quad::end_check(&mut f, 0.0, -1.0, 1.0).is_none(), "1/√|t| は積分できる");
    let pts = curve("y= @int(t,1,x)(((1)/(sqrt(abs(t)))))");
    assert!(pts.iter().any(|p| p[0] > 3.0), "1/√|t| の x > 0 は描く");
    for p in &pts {
        let (x, y) = (p[0] as f64, p[1] as f64);
        let want = if x >= 0.0 { 2.0 * x.sqrt() - 2.0 } else { -2.0 - 2.0 * (-x).sqrt() };
        assert!((y - want).abs() < 1e-3, "1/√|t| の点 {p:?}（正しくは {want}）");
    }
    // 極の無い sin は全体を描く
    let pts = curve("y= @int(t,0,x)(sin t)");
    assert!(pts.iter().any(|p| p[0] < -4.5) && pts.iter().any(|p| p[0] > 4.5), "sin は全体を描く");
}

/// 陽関数としての値（x の点ごと）も同じ
#[test]
fn cumulative_explicit_values() {
    let sp = Space::standard();
    let ps = Default::default();
    let Ok(Plot::Explicit { prog, .. }) = compile_with("y= @int(t,1,x)(((1)/(t)))", &ps, &sp) else { panic!("陽関数にならない") };
    let xs = [-2.0, -1.0, -0.5, 0.0, 0.5, 2.0];
    let zs = vec![0.0; xs.len()];
    let mut out = vec![num_complex::Complex64::new(0.0, 0.0); xs.len()];
    prog.eval_batch(&[&xs, &zs], &mut out);
    for (x, v) in xs.iter().zip(&out) {
        let v = if v.im == 0.0 { v.re } else { f64::NAN };
        if *x <= 0.0 {
            assert!(!v.is_finite(), "x = {x}: {v}（値なしのはず）");
        } else {
            assert!((v - x.ln()).abs() < 1e-6, "x = {x}: {v}");
        }
    }
}

/// 曲面 `z = …` を 3D 表示（表示範囲 ±5）で描いたときの、頂点の高さの最大と三角形の数
fn surface3d(src: &str) -> (f32, usize) {
    let dom = [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0];
    let m = graph_core::plot(
        src, &dom, 40, 24, "t", &[0.0, 10.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0,
        false, false, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("{src} が描けない"));
    let top = m.positions().chunks(3).map(|p| p[2]).filter(|z| z.is_finite()).fold(f32::MIN, f32::max);
    (top, m.indices().len() / 3)
}

/// IV3: 持ち上げを使う行の高さの切り詰め（integral_view_style の tall）。次の plot には効かない
#[test]
fn lift_widens_height_clamp() {
    graph_core::definitions("");
    let (top0, tris0) = surface3d("z=x^(2)+y^(2)-3");
    assert!((top0 - 15.0).abs() < 0.01, "設定なしの最大は 15（箱の上の端 + 箱の高さ）: {top0}");
    graph_core::integral_view_style(16.0);
    let (top, tris) = surface3d("z=x^(2)+y^(2)-3");
    assert!((top - 47.0).abs() < 0.01, "tall = 16 の最大は本当の最大 47: {top}");
    assert!(tris >= 3000, "tall = 16 の三角形は 3,000 個以上: {tris}（設定なしは {tris0}）");
    // 次の plot には効かない
    let (top1, tris1) = surface3d("z=x^(2)+y^(2)-3");
    assert!((top1 - 15.0).abs() < 0.01 && tris1 == tris0, "設定は 1 回だけ効く: {top1}, {tris1}");
    // 広げた所は細かくしない（表示範囲の高さの中だけ細かくする）ので、三角形はふつうの数倍まで
    let (_, plain) = surface3d("z=((x^(2))/(5))+((y)/(2))");
    graph_core::integral_view_style(16.0);
    let (_, wide) = surface3d("z=((x^(2))/(5))+((y)/(2))");
    eprintln!("x²+y²−3: {tris0} → {tris}、x²/5 + y/2: {plain} → {wide}");
    assert!(wide <= 4 * plain, "x²/5 + y/2 の三角形が増えすぎる: {plain} → {wide}");
}
