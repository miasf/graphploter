//! 表示範囲に意味を預けている所（文書 10 `docs/plan-2d-view.md` の 2.3・VW3）。
//! 2D では計算エンジンに渡す表示範囲が「画面に合わせた計算する範囲」になるので、拡大・移動しただけで答えが変わってはいけない所を、
//! 画面と同じ入口（`graph_core::plot`）で確かめる

use graph_core::{definitions, field_style, home_box, ode_init, plot, MeshResult};

/// 2D で描く。`domain` は [x の最小, 最大, y の最小, 最大, z の最小, 最大]、`home` は設定の箱（None なら呼ばない）
fn flat_plot(src: &str, domain: [f64; 6], home: Option<[f64; 6]>, t: (f64, f64)) -> MeshResult {
    definitions("");
    if let Some(h) = home {
        home_box(&h);
    }
    plot(
        src, &domain, 40, 24, "t", &[t.0, t.1], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true,
        1, false, 0,
    )
    .unwrap_or_else(|_| panic!("{src} が描けない"))
}

/// 常微分方程式の解（初期値の欄 `init`）を 2D で描き、点（NaN で区切った列）を返す
fn ode(src: &str, init: &[&str], domain: [f64; 6], home: Option<[f64; 6]>) -> Vec<[f64; 2]> {
    ode_init(&init.join("\n"));
    let m = flat_plot(src, domain, home, (0.0, std::f64::consts::TAU));
    m.positions().chunks_exact(3).map(|v| [v[0] as f64, v[1] as f64]).collect()
}

/// 点の列のうち、範囲 [x0, x1] × [y0, y1] に入る点のひと続き（弧）の数
fn runs_inside(points: &[[f64; 2]], [x0, x1, y0, y1]: [f64; 4]) -> usize {
    let mut runs = 0;
    let mut inside = false;
    for p in points {
        let now = p[0].is_finite() && p[0] >= x0 && p[0] <= x1 && p[1] >= y0 && p[1] <= y1;
        if now && !inside {
            runs += 1;
        }
        inside = now;
    }
    runs
}

const HOME: [f64; 6] = [-3.0, 3.0, -3.0, 3.0, -3.0, 3.0];

#[test]
fn ode_is_not_cut_by_zooming_in() {
    // 半径 2 の円（(2, 0) から t ∈ [0, 2π] で 1 周）。拡大した範囲 [1.9, 2.1] × [-0.1, 0.1] には、1 周の始めと終わりの 2 つの弧が入る
    let zoom = [1.9, 2.1, -0.1, 0.1, -3.0, 3.0];
    let p = ode("x' = y, y' = -x", &["2", "0"], zoom, Some(HOME));
    let fin: Vec<_> = p.iter().filter(|v| v[0].is_finite()).collect();
    assert!(fin.len() > 50 && fin.iter().all(|v| ((v[0] * v[0] + v[1] * v[1]).sqrt() - 2.0).abs() < 1e-3), "{} 点", fin.len());
    // 1 周ぶん全部（円の左端・上・下も通る）
    assert!(fin.iter().any(|v| v[0] < -1.99) && fin.iter().any(|v| v[1] > 1.99) && fin.iter().any(|v| v[1] < -1.99));
    assert_eq!(runs_inside(&p, [1.9, 2.1, -0.1, 0.1]), 2);

    // 中心 (10, 0)・半径 8 の円（(2, 0) から。x は 18 まで行く）。止める箱は「設定の箱と表示範囲を合わせた箱」の 8 倍なので、
    // 縦も小さい範囲 [1.9, 2.1] × [-0.1, 0.1] × [-0.1, 0.1] に拡大しても、設定の箱 [-3, 3]³ の 8 倍（24）までは止めない
    let tiny = [1.9, 2.1, -0.1, 0.1, -0.1, 0.1];
    let far = "x' = y, y' = 10 - x";
    let p = ode(far, &["2", "0"], tiny, Some(HOME));
    assert!(p.iter().any(|v| v[0] > 17.99), "設定の箱があれば 1 周する");
    assert_eq!(runs_inside(&p, [1.9, 2.1, -0.1, 0.1]), 2);
    // 設定の箱を渡さなければ今までどおり表示範囲の 8 倍（2.1 × 8 = 16.8。越えた 1 歩までは残る）で止まる（弧は 1 つ）
    let p = ode(far, &["2", "0"], tiny, None);
    assert!(p.iter().filter(|v| v[0].is_finite()).all(|v| v[0] < 17.9));
    assert_eq!(runs_inside(&p, [1.9, 2.1, -0.1, 0.1]), 1);
    // home_box はその 1 回だけ効く（次の plot には残らない）
    let _ = ode(far, &["2", "0"], tiny, Some(HOME));
    let p = ode(far, &["2", "0"], tiny, None);
    assert_eq!(runs_inside(&p, [1.9, 2.1, -0.1, 0.1]), 1);
}

/// 2D のベクトル場の矢印（1 本 = 頂点 8 個: 軸の帯 4 個・矢じり 4 個）の頂点の組を、ビットの並びで
fn arrows(src: &str, domain: [f64; 6], unit: bool) -> Vec<Vec<u32>> {
    field_style(0, unit, 0, 0.0, true);
    let m = flat_plot(src, domain, None, (0.0, 1.0));
    assert!(m.kind().contains("ベクトル場"), "{}", m.kind());
    let p = m.positions();
    assert_eq!(p.len() % 24, 0);
    p.chunks_exact(24).map(|c| c.iter().map(|v| v.to_bits()).collect()).collect()
}

/// 矢印の真ん中（軸の尾の中点と先の中点）
fn center(a: &[u32]) -> [f64; 2] {
    let v = |k: usize, c: usize| f32::from_bits(a[3 * k + c]) as f64;
    [0, 1].map(|c| ((v(0, c) + v(1, c)) / 2.0 + v(4, c)) / 2.0)
}

#[test]
fn flat_arrows_stay_on_a_fixed_lattice() {
    // 範囲 [-3, 3]² と [-2.9, 3.1] × [-3, 3]: 両方に入る矢印は、頂点までビットまで同じ
    let a = arrows("(-y, x)", [-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], false);
    let b = arrows("(-y, x)", [-2.9, 3.1, -3.0, 3.0, -3.0, 3.0], false);
    assert!(a.len() > 50, "{} 本", a.len());
    let common = |x0: f64, x1: f64| move |c: [f64; 2]| c[0] > x0 && c[0] < x1;
    let ina: Vec<_> = a.iter().filter(|g| common(-2.9, 3.0)(center(g))).collect();
    let inb: Vec<_> = b.iter().filter(|g| common(-2.9, 3.0)(center(g))).collect();
    assert_eq!(ina.len(), inb.len());
    assert!(ina.iter().all(|g| b.contains(g)), "矢印の位置・形が範囲で変わった");
    // 升の中心は、間隔（6 / 18 を 1・2・5 × 10ⁿ に丸めた 0.5）の整数倍 + 半分
    for g in &a {
        for v in center(g) {
            let k = (v - 0.25) / 0.5;
            assert!((k - k.round()).abs() < 1e-4, "{v}");
        }
    }
    // 長さをそろえる矢印なら、範囲の大きさが同じで格子がずれる移動（[-2.6, 3.4]）でも、重なる所の矢印はビットまで同じ
    let a = arrows("(-y, x)", [-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], true);
    let b = arrows("(-y, x)", [-2.6, 3.4, -3.0, 3.0, -3.0, 3.0], true);
    let ina: Vec<_> = a.iter().filter(|g| common(-2.6, 3.0)(center(g))).collect();
    assert_eq!(ina.len(), 11 * 12);
    assert!(ina.iter().all(|g| b.contains(g)), "矢印の位置が範囲の移動で変わった");
}

#[test]
fn flat_arrow_spacing_follows_the_screen_width() {
    // 画面の幅（field_style の view）を渡すと、間隔はその幅 / 本数（計算する範囲は画面の 1.5 倍でも、画面の上の本数は同じ）
    field_style(0, false, 0, 10.0, true);
    let m = flat_plot("(-y, x)", [-7.5, 7.5, -7.5, 7.5, -3.0, 3.0], None, (0.0, 1.0));
    // 10 / 18 → 0.5。[-7.5, 7.5] に 30 × 30 本（原点の矢印は無い。升の中心は原点を通らない）
    assert_eq!(m.positions().len() / 24, 30 * 30);
    // 呼ばなければ範囲の幅（15 / 18 → 1。升の中心 ±0.5, …, ±7.5 の 16 × 16 本）
    let m = flat_plot("(-y, x)", [-7.5, 7.5, -7.5, 7.5, -3.0, 3.0], None, (0.0, 1.0));
    assert_eq!(m.positions().len() / 24, 16 * 16);
}

#[test]
fn nice_step_and_lattice() {
    use graph_core::field::{lattice, nice_step};
    assert_eq!(nice_step(10.0, 18), 0.5);
    assert_eq!(nice_step(6.0, 18), 0.5);
    assert_eq!(nice_step(15.0, 18), 1.0);
    assert_eq!(nice_step(3.0, 18), 0.2);
    assert_eq!(nice_step(2.0e-3, 18), 1e-4);
    // 範囲をずらしても、同じ所の中心はビットまで同じ
    let a = lattice(-3.0, 3.0, 0.5);
    let b = lattice(-2.6, 3.4, 0.5);
    assert_eq!(a.len(), 12);
    assert_eq!(b.first(), Some(&-2.25));
    assert!(a.iter().filter(|&&x| x > -2.6).all(|x| b.iter().any(|y| y.to_bits() == x.to_bits())));
}

/// 横・奥の座標を使わない行（定数・定積分の値）は、2D では画面を 1 色に塗らない（ほかの図形を隠すため。2026-12-04）
#[test]
fn constant_rows_are_not_painted_in_2d() {
    let d = [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0];
    for src in ["3", "z = 2", "@int(x,0,2)(x^2)"] {
        let m = flat_plot(src, d, None, (0.0, 1.0));
        assert!(m.positions().is_empty(), "{src} が塗られた（{}）", m.kind());
        // 積分で始まる値だけの行は種類「積分の値」（文書 21 の D11。3D でも平面を描かない）
        assert!(m.kind().contains("定数") || m.kind() == "積分の値", "{src} の説明: {}", m.kind());
    }
    // x・y を使う行は今までどおり塗る
    let m = flat_plot("z = x + y", d, None, (0.0, 1.0));
    assert!(!m.positions().is_empty());
}
