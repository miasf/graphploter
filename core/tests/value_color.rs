//! 像集合の最後の成分を点の色の値にする（積分の図。flags のビット 9）

use graph_core::{plot, MeshResult};

const VALUE_COLOR: u32 = 512;

fn run(src: &str, flags: u32) -> MeshResult {
    run_with(src, "", flags)
}

/// ほかの行の定義 `defs` を渡して描く
fn run_with(src: &str, defs: &str, flags: u32) -> MeshResult {
    graph_core::definitions(defs);
    plot(
        src,
        &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0],
        40,
        40,
        "",
        &[],
        "",
        &[],
        "",
        3,
        &[0, 1, 2],
        &[0.0; 3],
        &[f64::NAN; 6],
        "",
        &[],
        16,
        &[0.0; 10],
        &[0.0; 5],
        0.0,
        0,
        false,
        false,
        1,
        false,
        flags,
    )
    .unwrap_or_else(|_| panic!("{defs} ;; {src} が描けない"))
}

#[test]
fn space_curve_carries_values() {
    let m = run("⦃(cos t, sin t, t, t - 0.5)∣0 <= t <= 1⦄", VALUE_COLOR);
    assert!(m.curve());
    let pos = m.positions();
    let vals = m.complex_values();
    assert_eq!(pos.len(), vals.len());
    // 点の値は、z 座標（= t）から 0.5 を引いたもの
    let mut seen = 0;
    for (p, v) in pos.chunks_exact(3).zip(vals.chunks_exact(3)) {
        if p[2].is_finite() {
            assert!((v[0] - (p[2] - 0.5)).abs() < 1e-4, "{p:?} {v:?}");
            seen += 1;
        }
    }
    assert!(seen > 10);
    let r = m.value_range();
    assert_eq!(r.len(), 2);
    assert!((r[0] + r[1]).abs() < 1e-12 && r[1] > 0.4 && r[1] <= 0.5 + 1e-9, "{r:?}");
    assert!(m.diverging());
}

#[test]
fn surface_carries_values() {
    let m = run("⦃(u, v, u v, u + v)∣0 <= u <= 1, 0 <= v <= 1⦄", VALUE_COLOR);
    assert!(!m.curve());
    let pos = m.positions();
    let vals = m.complex_values();
    assert_eq!(pos.len(), vals.len());
    for (p, v) in pos.chunks_exact(3).zip(vals.chunks_exact(3)) {
        assert!((v[0] - (p[0] + p[1])).abs() < 1e-4, "{p:?} {v:?}");
    }
    assert!(m.diverging());
}

#[test]
fn implicit_surface_carries_values() {
    // 等式で書いた曲面の上の値（球面の上の z）
    let m = run("⦃(x, y, z, z)∣x^2 + y^2 + z^2 = 1⦄", VALUE_COLOR);
    assert!(!m.curve());
    let pos = m.positions();
    let vals = m.complex_values();
    assert_eq!(pos.len(), vals.len());
    for (p, v) in pos.chunks_exact(3).zip(vals.chunks_exact(3)) {
        assert!((v[0] - p[2]).abs() < 1e-3, "{p:?} {v:?}");
    }
}

#[test]
fn without_flag_the_last_component_is_a_coordinate() {
    // ビットが無ければ、今までどおり 3 成分の曲線（色は付かない）
    let m = run("⦃(cos t, sin t, t)∣0 <= t <= 1⦄", 0);
    assert!(m.value_range().is_empty());
    // 次の呼び出しには効かない（ビットは 1 回だけ）
    run("⦃(cos t, sin t, t, t)∣0 <= t <= 1⦄", VALUE_COLOR);
    let m = run("⦃(cos t, sin t, t)∣0 <= t <= 1⦄", 0);
    assert!(m.value_range().is_empty() && !m.diverging());
}

/// 面積分の図の値の成分 F·∇G/|∇G| は、名前で書いた場 F の点での値 `@at(F, …)` でも、成分で書いた場と同じ
#[test]
fn a_named_field_colors_the_surface() {
    let grad = "(@diff(x)((x^2 + y^2 + z^2) - (1)), @diff(y)((x^2 + y^2 + z^2) - (1)), @diff(z)((x^2 + y^2 + z^2) - (1)))";
    for (def, field) in [
        ("", "(x^3, y^3, z^3)"),
        ("F(x, y, z) = (x^3, y^3, z^3)", "F(x, y, z)"),
        ("F(x, y, z) = (x^3, y^3, z^3)", "@at(F, x, x, y, y, z, z)"),
        ("{vec_F}(x, y, z) = (x^3, y^3, z^3)", "@at({vec_F}, x, x, y, y, z, z)"),
        ("F = (x^3, y^3, z^3)", "@at(F, x, x, y, y, z, z)"),
    ] {
        let m = run_with(&format!("⦃(x, y, z, (({field})*{grad})/(abs({grad})))∣x^2 + y^2 + z^2 = 1⦄"), def, VALUE_COLOR);
        let (pos, vals) = (m.positions(), m.complex_values());
        assert!(!pos.is_empty() && pos.len() == vals.len(), "{def}");
        for (p, v) in pos.chunks_exact(3).zip(vals.chunks_exact(3)) {
            let want = p.iter().map(|c| c.powi(4)).sum::<f32>();
            assert!((v[0] - want).abs() < 1e-2, "{def}: {p:?} {v:?}");
        }
    }
}
