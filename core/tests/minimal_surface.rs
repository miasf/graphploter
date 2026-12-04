//! 極小曲面（ワイエルシュトラス・エンネパーの表現。文書 4 `docs/plan-visual-extras.md` の J0）
use graph_core::curvature::Which;
use graph_core::equation::{compile_with, set_weierstrass_polar, Plot, Space};
use graph_core::eval::Params;
use graph_core::weierstrass::{self, Weierstrass};
use num_complex::Complex64 as C;
use std::f64::consts::{E, PI, TAU};

fn make(src: &str, polar: bool, params: &Params) -> Weierstrass {
    set_weierstrass_polar(polar);
    match compile_with(src, params, &Space::standard()) {
        Ok(Plot::Weierstrass(w)) => *w,
        Ok(_) => panic!("{src}: 極小曲面にならない"),
        Err(e) => panic!("{src}: {e}"),
    }
}

/// 格子の点 k の (u, v)（1 辺 m 点、i が u の向き）
fn uv_of(k: usize, m: usize, ur: (f64, f64), vr: (f64, f64)) -> [f64; 2] {
    let n = (m - 1) as f64;
    let (i, j) = (k % m, k / m);
    [ur.0 + (ur.1 - ur.0) * i as f64 / n, vr.0 + (vr.1 - vr.0) * j as f64 / n]
}

fn points(made: &weierstrass::Made) -> Vec<[f64; 3]> {
    made.shape.points.chunks_exact(3).map(|p| [p[0], p[1], p[2]]).collect()
}

#[test]
fn enneper_matches_the_closed_form() {
    let w = make("@weierstrass(1, z)", false, &Params::new());
    let (ur, vr) = ((-1.5, 1.5), (-1.5, 1.5));
    let made = weierstrass::surface(&w, ur, vr, 150);
    assert!(!made.holes && made.period.is_none());
    let m = 151;
    let mut worst = 0.0f64;
    for (k, p) in points(&made).iter().enumerate() {
        let [u, v] = uv_of(k, m, ur, vr);
        // φ = (½(1 − z²), (i/2)(1 + z²), z) の積分の実部（基準の点 z = 0 で 0）
        let want = [0.5 * (u - u.powi(3) / 3.0 + u * v * v), -0.5 * (v - v.powi(3) / 3.0 + v * u * u), 0.5 * (u * u - v * v)];
        for a in 0..3 {
            worst = worst.max((p[a] - want[a]).abs());
        }
    }
    assert!(worst < 1e-10, "エンネパーのずれ {worst:e}");
}

/// 閉じた式 F(z) = ∫φ dz（定数を除く）の実部
fn closed(z: C, helicoid: bool) -> [f64; 3] {
    // カテノイド f = 1/z², g = z: F = (−½(1/z + z), (i/2)(z − 1/z), ln z)。ヘリコイドは i 倍
    let f = [-(1.0 / z + z) * 0.5, C::i() * 0.5 * (z - 1.0 / z), z.ln()];
    let s = if helicoid { C::i() } else { C::new(1.0, 0.0) };
    f.map(|c| (s * c).re)
}

#[test]
fn catenoid_closes_and_helicoid_has_a_period() {
    let (ur, vr) = ((1.0 / E, E), (0.0, TAU));
    let m = 151;
    for helicoid in [false, true] {
        let w = make(if helicoid { "@weierstrass(i/z^2, z)" } else { "@weierstrass(1/z^2, z)" }, true, &Params::new());
        let made = weierstrass::surface(&w, ur, vr, 150);
        assert!(!made.holes);
        // 基準の点（格子の真ん中）が閉じた式の値に重なるように平行移動して比べる
        let c = 75;
        let [u0, v0] = uv_of(c * m + c, m, ur, vr);
        let base = closed(C::from_polar(u0, v0), helicoid);
        let mut worst = 0.0f64;
        for (k, p) in points(&made).iter().enumerate() {
            let q = [p[0] + base[0], p[1] + base[1], p[2] + base[2]];
            let [u, v] = uv_of(k, m, ur, vr);
            let err = if helicoid {
                // z 成分 = −θ + 定数（ln の枝で θ が飛ばないよう、基準の点からの差で比べる）
                (q[2] - (base[2] - (v - v0))).abs()
            } else {
                ((q[0] * q[0] + q[1] * q[1]).sqrt() - q[2].cosh()).abs()
            };
            let _ = u;
            worst = worst.max(err);
        }
        assert!(worst < 1e-9, "{}: ずれ {worst:e}", if helicoid { "ヘリコイド" } else { "カテノイド" });
        let period = made.period.expect("極の格子で θ が 2π なら周期を調べる");
        if helicoid {
            assert!((period[2] + TAU).abs() < 1e-9 && period[0].abs() < 1e-9 && period[1].abs() < 1e-9, "周期 {period:?}");
        } else {
            assert!(period.iter().all(|c| c.abs() < 1e-9), "カテノイドは閉じる {period:?}");
        }
    }
}

#[test]
fn associate_family_keeps_lengths() {
    let (ur, vr) = ((1.0 / E, E), (0.0, TAU));
    let uv: Vec<[f64; 2]> = (0..400).map(|k| uv_of(k * 57 % (151 * 151), 151, ur, vr)).collect();
    let metric = |alpha: f64| {
        let mut ps = Params::new();
        ps.insert("a".into(), C::new(alpha, 0.0));
        weierstrass::metric(&make("@weierstrass(e^(i a)/z^2, z)", true, &ps), &uv)
    };
    let base = metric(0.0);
    for alpha in [PI / 4.0, PI / 2.0] {
        for (x, y) in metric(alpha).iter().zip(&base) {
            for a in 0..3 {
                assert!((x[a] - y[a]).abs() <= 1e-9 * y[a].abs().max(1.0), "α = {alpha}: {x:?} と {y:?}");
            }
        }
    }
}

#[test]
fn curvature_is_minimal() {
    let cases: [(&str, bool, (f64, f64), (f64, f64)); 3] = [
        ("@weierstrass(1, z)", false, (-1.5, 1.5), (-1.5, 1.5)),
        ("@weierstrass(1/z^2, z)", true, (1.0 / E, E), (0.0, TAU)),
        ("@weierstrass(i/z^2, z)", true, (1.0 / E, E), (0.0, TAU)),
    ];
    for (src, polar, ur, vr) in cases {
        let w = make(src, polar, &Params::new());
        let uv: Vec<[f64; 2]> = (0..151 * 151).step_by(7).map(|k| uv_of(k, 151, ur, vr)).collect();
        let h = weierstrass::curvature(&w, &uv, Which::Mean);
        let k = weierstrass::curvature(&w, &uv, Which::Gauss);
        let hmax = h.iter().fold(0.0f64, |a, v| a.max(v.abs()));
        let kmax = k.iter().fold(f64::NEG_INFINITY, |a, v| a.max(*v));
        assert!(hmax <= 1e-9, "{src}: |H| の最大 {hmax:e}");
        assert!(kmax <= 1e-12, "{src}: K の最大 {kmax:e}");
        assert!(k.iter().all(|v| v.is_finite()));
    }
}

#[test]
fn pole_inside_the_rectangle_leaves_a_hole() {
    // カテノイドを長方形の格子で原点を含めて描くと、原点の極より先は穴になる
    let w = make("@weierstrass(1/z^2, z)", false, &Params::new());
    let made = weierstrass::surface(&w, (-1.0, 1.0), (-1.0, 1.0), 40);
    assert!(made.holes);
    assert!(made.shape.points.iter().any(|v| v.is_nan()));
    assert!(made.shape.points.iter().any(|v| v.is_finite()));
}

#[test]
fn coarse_grids_have_no_false_holes() {
    // 極の無い範囲では、粗い格子（3 点の公式との差が大きくなりやすい）でも穴を空けない
    for n in [4, 8, 16] {
        for (src, polar, ur, vr) in [
            ("@weierstrass(1/z^2, z)", true, (1.0 / E, E), (0.0, TAU)),
            ("@weierstrass(i/z^2, z)", true, (0.2, 3.0), (0.0, TAU)),
            ("@weierstrass(1, z)", false, (-3.0, 3.0), (-3.0, 3.0)),
            ("@weierstrass(1, z^2)", false, (-1.5, 1.5), (-1.5, 1.5)),
        ] {
            let made = weierstrass::surface(&make(src, polar, &Params::new()), ur, vr, n);
            assert!(!made.holes, "{src}（細かさ {n}）に穴が空いた");
        }
    }
}

#[test]
#[cfg_attr(any(debug_assertions, not(feature = "timing")), ignore = "時間を測るテスト。区切りで cargo test --release --features timing")]
fn fast_enough() {
    let w = make("@weierstrass(1, z)", false, &Params::new());
    let mut best = f64::INFINITY;
    for _ in 0..3 {
        let t = std::time::Instant::now();
        let _ = weierstrass::surface(&w, (-1.5, 1.5), (-1.5, 1.5), 150);
        best = best.min(t.elapsed().as_secs_f64() * 1e3);
    }
    assert!(best < 30.0, "細かさ 150 で {best:.1} ms");
}

#[test]
fn through_plot_with_curvature_and_topology() {
    graph_core::definitions("");
    let run = |src: &str, polar: bool, names: &str, ranges: &[f64], flags: u32| {
        graph_core::weierstrass_style(polar);
        graph_core::plot(
            src, &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 60, 40, names, ranges, "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16,
            &[0.0; 10], &[0.0; 5], 0.0, 0, false, false, 1, false, flags,
        )
        .ok()
        .expect("描ける")
    };
    // 平均曲率で色分け（ビット 7）: H ≈ 0 と出る
    let r = run("@weierstrass(1, z)", false, "u,v", &[-1.5, 1.5, -1.5, 1.5], 128);
    assert!(r.kind().contains("極小曲面（ワイエルシュトラス・エンネパー、f = 1, g = z）"), "{}", r.kind());
    let r2 = run(" @weierstrass ((1)/(z^(2)),z)", true, "u,v", &[1.0 / E, E, 0.0, TAU], 0);
    assert!(r2.kind().contains("f = (1)/(z^(2)), g = z"), "{}", r2.kind());
    assert!(r.kind().contains("H ≈ 0"), "{}", r.kind());
    // 極の格子のカテノイド: 位相は円柱（χ = 0、縁 2 本）、周期の注意は出ない
    let r = run("@weierstrass(1/z^2, z)", true, "u,v", &[1.0 / E, E, 0.0, TAU], 8192);
    assert!(!r.kind().contains("つながりません"), "{}", r.kind());
    let t = r.topology();
    assert_eq!((t[3], t[4], t[5]), (0.0, 2.0, 1.0), "{t:?}");
    // ヘリコイドは θ の両端でつながらない
    let r = run("@weierstrass(i/z^2, z)", true, "u,v", &[1.0 / E, E, 0.0, TAU], 0);
    assert!(r.kind().contains("つながりません（周期 (0, 0, -6.28)）"), "{}", r.kind());
}
