//! 像集合の最後の成分を点の色の値にする（積分の図。flags のビット 9）

use graph_core::{plot, MeshResult};

const VALUE_COLOR: u32 = 512;

fn run(src: &str, flags: u32) -> MeshResult {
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
    .unwrap_or_else(|_| panic!("{src} が描けない"))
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
