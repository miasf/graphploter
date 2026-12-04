//! 等角写像の行 `z ↦ f(z)`（文書 4 `docs/plan-visual-extras.md` の C0）
use graph_core::conformal::{self, Conformal, Grid};
use graph_core::equation::{compile_with, set_conformal_style, Plot, Space};
use graph_core::eval::Params;
use num_complex::Complex64 as C;
use std::f64::consts::PI;

fn make(src: &str, polar: bool, lines: u32) -> Conformal {
    set_conformal_style(polar, lines);
    match compile_with(src, &Params::new(), &Space::standard()) {
        Ok(Plot::Conformal(c)) => *c,
        Ok(_) => panic!("{src}: 写像の行にならない"),
        Err(e) => panic!("{src}: {e}"),
    }
}

/// 線分（族, 元の 2 点, 像の 2 点）。NaN で切れた所はつながない
fn segments(g: &Grid) -> Vec<(usize, [C; 2], [C; 2])> {
    let mut out = Vec::new();
    for f in 0..2 {
        let (s, t) = (&g.source[f], &g.target[f]);
        let n = s.len() / 3;
        let at = |v: &Vec<f32>, k: usize| C::new(v[3 * k] as f64, v[3 * k + 1] as f64);
        for k in 0..n.saturating_sub(1) {
            if s[3 * k].is_finite() && s[3 * k + 3].is_finite() {
                out.push((f, [at(s, k), at(s, k + 1)], [at(t, k), at(t, k + 1)]));
            }
        }
    }
    out
}

fn points(g: &Grid) -> Vec<(C, C)> {
    let mut out = Vec::new();
    for f in 0..2 {
        for (p, q) in g.source[f].chunks_exact(3).zip(g.target[f].chunks_exact(3)) {
            if p[0].is_finite() {
                out.push((C::new(p[0] as f64, p[1] as f64), C::new(q[0] as f64, q[1] as f64)));
            }
        }
    }
    out
}

fn segment_distance(p: C, a: C, b: C) -> f64 {
    let d = b - a;
    let l2 = d.norm_sqr();
    let t = if l2 > 0.0 { (((p - a) * d.conj()).re / l2).clamp(0.0, 1.0) } else { 0.0 };
    (p - (a + d * t)).norm()
}

#[test]
fn square_map_moves_every_point_and_bends_u_lines_into_parabolas() {
    let c = make("@conformal(z^2)", false, 16);
    let g = conformal::grid(&c, [-2.0, 2.0, -2.0, 2.0], 10.0);
    assert_eq!(g.count, [17, 17]);
    let pts = points(&g);
    assert!(pts.len() > 2 * 17 * 64 - 100, "点 {}", pts.len());
    let worst = pts.iter().map(|(z, w)| (w - z * z).norm()).fold(0.0, f64::max);
    assert!(worst < 1e-5, "w = z² からのずれ {worst:e}");
    // u = 1 の線（族 1）の像は放物線 Re w = 1 − (Im w)²/4
    let on: Vec<C> = pts.iter().filter(|(z, _)| (z.re - 1.0).abs() < 1e-7).map(|(_, w)| *w).collect();
    assert!(on.len() >= 64, "u = 1 の点 {}", on.len());
    let worst = on.iter().map(|w| (w.re - (1.0 - w.im * w.im / 4.0)).abs()).fold(0.0, f64::max);
    assert!(worst < 1e-5, "放物線からのずれ {worst:e}");
}

#[test]
fn refined_lines_follow_the_image_within_the_tolerance() {
    let span = 10.0;
    for (src, r) in [("@conformal(e^z)", [-2.0, 2.0, -PI, PI]), ("@conformal(1/z)", [-2.0, 2.0, -2.0, 2.0])] {
        let c = make(src, false, 16);
        let g = conformal::grid(&c, r, span);
        let f = |z: C| if src.contains("e^z") { z.exp() } else { 1.0 / z };
        let mut worst = 0.0f64;
        for (_, [a, b], [wa, wb]) in segments(&g) {
            worst = worst.max(segment_distance(f((a + b) * 0.5), wa, wb));
        }
        // 頂点は f32 なので、その丸めの分（像の大きさ 10³ 倍まで × 10⁻⁷）だけ許す
        assert!(worst <= 1e-3 * span + 1e-4, "{src}: 弦と中点の像の距離 {worst:e}");
    }
}

#[test]
fn reciprocal_cuts_the_lines_through_the_pole() {
    let span = 10.0;
    let c = make("@conformal(1/z)", false, 16);
    let g = conformal::grid(&c, [-2.0, 2.0, -2.0, 2.0], span);
    let far = points(&g).iter().map(|(_, w)| w.norm()).fold(0.0, f64::max);
    assert!(far <= 1e3 * span, "像の大きさ {far:e}");
    // 原点を通る線（v = 0 と u = 0）は、原点の前後がつながっていない
    for (f, [a, b], _) in segments(&g) {
        let (x, y) = if f == 0 { (a.re, b.re) } else { (a.im, b.im) };
        let on_axis = if f == 0 { a.im.abs() < 1e-9 } else { a.re.abs() < 1e-9 };
        assert!(!(on_axis && x * y <= 0.0), "原点をまたぐ線分 {a} → {b}");
    }
}

#[test]
fn square_root_cuts_at_the_branch_cut() {
    let span = 10.0;
    let c = make("@conformal(sqrt(z))", false, 16);
    let g = conformal::grid(&c, [-2.0, 2.0, -2.0, 2.0], span);
    let segs = segments(&g);
    assert!(!segs.is_empty());
    for (_, [a, b], [wa, wb]) in &segs {
        // 負の実軸をまたぐ（Im z の符号が変わる）線分は無い
        if a.re < 0.0 && b.re < 0.0 {
            assert!((a.im < 0.0) == (b.im < 0.0), "枝の切れ目をまたぐ線分 {a} → {b}（像 {wa} → {wb}）");
        }
        // 長い線分も無い
        assert!((wb - wa).norm() <= 16e-3 * span + 1e-9, "長い線分 {wa} → {wb}");
    }
}

#[test]
#[cfg_attr(any(debug_assertions, not(feature = "timing")), ignore = "時間を測るテスト。区切りで cargo test --release --features timing")]
fn exponential_grid_is_fast() {
    let c = make("@conformal(e^z)", false, 16);
    let mut best = f64::INFINITY;
    for _ in 0..5 {
        let t = std::time::Instant::now();
        let g = conformal::grid(&c, [-2.0, 2.0, -PI, PI], 10.0);
        best = best.min(t.elapsed().as_secs_f64() * 1e3);
        assert_eq!(g.count, [17, 17]);
    }
    assert!(best < 20.0, "e^z の格子 {best:.1} ms");
}

#[test]
fn polar_grid_uses_r_and_theta() {
    let c = make("@conformal(ln(z))", true, 8);
    assert!(c.polar);
    let g = conformal::grid(&c, [0.25, 2.0, -PI, PI], 10.0);
    assert_eq!(g.count, [9, 9]);
    // 元の位置は円環の中、像は w = ln z（θ = ±π の線は、切れ目の両側のどちらかの値）
    for (z, w) in points(&g) {
        assert!(z.norm() <= 2.0 + 1e-6 && z.norm() >= 0.25 - 1e-6, "{z}");
        assert!((w.re - z.norm().ln()).abs() < 1e-5, "{z} → {w}");
    }
}

#[test]
fn plot_entry_returns_both_families_with_targets() {
    graph_core::definitions("");
    let run = |src: &str, polar: bool, names: &str, ranges: &[f64], flat: bool| {
        graph_core::conformal_style(polar, 16);
        graph_core::plot(
            src, &[-5.0, 5.0, -5.0, 5.0, -5.0, 5.0], 60, 40, names, ranges, "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16,
            &[0.0; 10], &[0.0; 5], 0.0, 0, false, flat, 1, false, 0,
        )
    };
    // latexToText の形（z\mapsto z^2 → @conformal (z^(2))）
    let mut r = run("@conformal (z^(2))", false, "", &[], true).ok().expect("描ける");
    assert!(r.kind().starts_with("等角写像 w = z^2（格子 17 + 17 本）"), "{}", r.kind());
    assert_eq!(r.params(), "re,im");
    let (p, t, e, et) = (r.take_positions(), r.take_target(), r.take_extra(), r.take_extra_target());
    assert!(!p.is_empty() && p.len() == t.len() && !e.is_empty() && e.len() == et.len());
    let r1 = run("@conformal(((1)/(z)))", false, "", &[], true).ok().expect("描ける");
    assert!(r1.kind().starts_with("等角写像 w = (1)/(z)（格子 17 + 17 本）"), "{}", r1.kind());
    // 範囲を送らなければ [−2, 2]²
    let m = p.iter().chain(&e).filter(|v| v.is_finite()).fold(0.0f32, |a, v| a.max(v.abs()));
    assert!((m - 2.0).abs() < 1e-6, "元の位置の大きさ {m}");
    // 範囲を送れば、その範囲
    let mut r = run("@conformal (z^(2))", false, "re,im", &[0.0, 1.0, 0.0, 1.0], false).ok().expect("描ける");
    assert!(r.kind().contains("縦 0 の平面"), "{}", r.kind());
    let p = r.take_positions();
    assert!(p.iter().filter(|v| v.is_finite()).all(|&v| (-1e-6..=1.0 + 1e-6).contains(&v)));
    // 極の格子
    let r = run("@conformal (z^(2))", true, "", &[], true).ok().expect("描ける");
    assert!(r.kind().contains("極の格子 17 + 17 本"), "{}", r.kind());
    assert_eq!(r.params(), "r,theta");
    // z 以外の文字はパラメータでなければ誤り（誤りの中身は WASM でしか読めないので、失敗することだけ見る）
    let bad = std::panic::catch_unwind(|| run("@conformal (x^(2))", false, "", &[], true).is_ok());
    assert!(!matches!(bad, Ok(true)));
}

// ---- C1: 臨界点・極の印と、角の確かめ ----

#[test]
fn critical_points_and_their_angle_factor() {
    let near = |got: &[(C, usize)], want: &[C], tol: f64| {
        assert_eq!(got.len(), want.len(), "{got:?}");
        for w in want {
            assert!(got.iter().any(|(z, _)| (z - w).norm() < tol), "{w} が無い: {got:?}");
        }
    };
    let c = make("@conformal(z^2)", false, 16);
    let m = conformal::marks(&c, [-1.0, 1.0, -1.0, 1.0]);
    assert_eq!(m.critical.len(), 1);
    assert!(m.critical[0].0.norm() < 1e-10 && m.critical[0].1 == 2, "{:?}", m.critical);
    assert!(m.poles.is_empty());
    assert_eq!(conformal::notes(&m), vec!["等角でない点: z = 0（角が 2 倍）".to_string()]);
    let c = make("@conformal(z^3-3z)", false, 16);
    let m = conformal::marks(&c, [-2.0, 2.0, -2.0, 2.0]);
    near(&m.critical, &[C::new(-1.0, 0.0), C::new(1.0, 0.0)], 1e-10);
    assert_eq!(conformal::notes(&m), vec!["等角でない点: z = −1, 1（角が 2 倍）".to_string()]);
    let c = make("@conformal(e^z)", false, 16);
    let m = conformal::marks(&c, [-2.0, 2.0, -PI, PI]);
    assert!(m.critical.is_empty() && m.poles.is_empty(), "{m:?}");
    let c = make("@conformal(sin(z))", false, 16);
    let m = conformal::marks(&c, [-4.0, 4.0, -1.0, 1.0]);
    near(&m.critical, &[C::new(-PI / 2.0, 0.0), C::new(PI / 2.0, 0.0)], 1e-10);
    assert_eq!(conformal::notes(&m), vec!["等角でない点: z = −1.5708, 1.5708（角が 2 倍）".to_string()]);
    // z³ の原点は角が 3 倍
    let c = make("@conformal(z^3)", false, 16);
    let m = conformal::marks(&c, [-1.0, 1.0, -1.0, 1.0]);
    assert_eq!(m.critical.len(), 1, "{m:?}");
    assert!(m.critical[0].0.norm() < 1e-6 && m.critical[0].1 == 3, "{m:?}");
    // 極の格子でも、範囲の中の点だけ（r ∈ [0.5, 2] に z² の臨界点 0 は無い）
    let c = make("@conformal(z^2)", true, 16);
    assert!(conformal::marks(&c, [0.5, 2.0, -PI, PI]).critical.is_empty());
    assert_eq!(conformal::marks(&c, [0.0, 2.0, -PI, PI]).critical.len(), 1);
}

#[test]
fn poles_are_zeros_of_the_reciprocal() {
    let c = make("@conformal(1/z)", false, 16);
    let m = conformal::marks(&c, [-2.0, 2.0, -2.0, 2.0]);
    assert!(m.critical.is_empty(), "{m:?}");
    assert_eq!(m.poles.len(), 1);
    assert!(m.poles[0].norm() < 1e-10, "{m:?}");
    assert_eq!(conformal::notes(&m), vec!["極: z = 0".to_string()]);
    // 2 つの極 ±i と、臨界点の無い z/(z²+1)… の代わりに 1/(z²+1)（臨界点は 0）
    let c = make("@conformal(1/(z^2+1))", false, 16);
    let m = conformal::marks(&c, [-2.0, 2.0, -2.0, 2.0]);
    assert_eq!(m.poles.len(), 2, "{m:?}");
    assert!(m.poles.iter().all(|p| (p.norm() - 1.0).abs() < 1e-10 && p.re.abs() < 1e-10));
    assert_eq!(m.critical.len(), 1);
    // tan z の極 ±π/2（エンジンは極ちょうどの点で NaN を返す）
    let c = make("@conformal(tan(z))", false, 16);
    let m = conformal::marks(&c, [-4.0, 4.0, -1.0, 1.0]);
    assert!(m.critical.is_empty(), "{m:?}");
    assert_eq!(m.poles.len(), 2, "{m:?}");
    assert!(m.poles.iter().all(|p| (p.re.abs() - PI / 2.0).abs() < 1e-8 && p.im.abs() < 1e-8), "{m:?}");
    assert_eq!(conformal::format_z(C::new(0.0, -1.0)), "−i");
    assert_eq!(conformal::format_z(C::new(1.0, 2.5)), "1 + 2.5i");
}

#[test]
fn grid_crossings_stay_at_right_angles() {
    for (src, r, crit) in [
        ("@conformal(z^2)", [-2.0, 2.0, -2.0, 2.0], vec![C::new(0.0, 0.0)]),
        ("@conformal(e^z)", [-2.0, 2.0, -PI, PI], vec![]),
        ("@conformal(sin(z))", [-4.0, 4.0, -1.0, 1.0], vec![C::new(-PI / 2.0, 0.0), C::new(PI / 2.0, 0.0)]),
    ] {
        let c = make(src, false, 16);
        let (mut worst, mut count) = (0.0f64, 0);
        for i in 0..=16 {
            for j in 0..=16 {
                let (u, v) = (r[0] + (r[1] - r[0]) * i as f64 / 16.0, r[2] + (r[3] - r[2]) * j as f64 / 16.0);
                if crit.iter().any(|z| (C::new(u, v) - z).norm() < 0.05) {
                    continue;
                }
                worst = worst.max((conformal::angle_at(&c, u, v) - 90.0).abs());
                count += 1;
            }
        }
        assert!(count > 280 && worst <= 0.05, "{src}: 交点 {count} 個、90° からのずれ {worst}°");
    }
    let c = make("@conformal(z^2)", false, 16);
    let a = conformal::angle_at(&c, 0.0, 0.0);
    assert!((a - 180.0).abs() <= 0.5, "z² の原点の角 {a}°");
}

#[test]
#[cfg_attr(any(debug_assertions, not(feature = "timing")), ignore = "時間を測るテスト。区切りで cargo test --release --features timing")]
fn critical_search_is_fast() {
    let c = make("@conformal(sin(z))", false, 32);
    let mut best = f64::INFINITY;
    for _ in 0..5 {
        let t = std::time::Instant::now();
        let m = conformal::marks(&c, [-4.0, 4.0, -1.0, 1.0]);
        best = best.min(t.elapsed().as_secs_f64() * 1e3);
        assert_eq!(m.critical.len(), 2);
    }
    assert!(best < 5.0, "臨界点の探索 {best:.2} ms");
}

#[test]
fn plot_entry_marks_critical_points_and_poles() {
    graph_core::definitions("");
    let run = |src: &str| {
        graph_core::conformal_style(false, 16);
        graph_core::plot(
            src, &[-5.0, 5.0, -5.0, 5.0, -5.0, 5.0], 60, 40, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16,
            &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0,
        )
        .ok()
        .expect("描ける")
    };
    let mut r = run("@conformal (z^(2))");
    assert!(r.kind().contains("等角でない点: z = 0（角が 2 倍）"), "{}", r.kind());
    let (m, mt) = (r.take_marks(), r.take_marks_target());
    assert_eq!(m.len(), 3);
    assert_eq!(mt.len(), 3);
    assert!(m.iter().chain(&mt).all(|v| v.abs() < 1e-6), "{m:?} → {mt:?}");
    let mut r = run("@conformal ((1)/(z))");
    assert!(r.kind().contains("極: z = 0"), "{}", r.kind());
    let (h, ht) = (r.take_holes(), r.take_holes_target());
    assert_eq!(h.len(), 3);
    assert!(h.iter().all(|v| v.abs() < 1e-6) && ht.len() == 3 && ht.iter().all(|v| v.is_nan()), "{h:?} → {ht:?}");
    // z³ − 3z は ±1 の像 ∓2 へ
    let mut r = run("@conformal (z^(3)-3z)");
    let (m, mt) = (r.take_marks(), r.take_marks_target());
    assert_eq!(m.len(), 6);
    for (p, q) in m.chunks_exact(3).zip(mt.chunks_exact(3)) {
        assert!(((q[0] as f64) + 2.0 * p[0] as f64).abs() < 1e-5 && q[1].abs() < 1e-6, "{p:?} → {q:?}");
    }
}

// ---- C2: ほかの式を写像で移す（写像の行を座標系として使う） ----

/// 座標系 `map` で `src` を 2D 表示で描き、(元の位置, 移した先) の有限な点を返す
fn mapped(map: &str, src: &str, range: f64) -> Vec<(C, C)> {
    graph_core::definitions("");
    graph_core::coord_system(map, "");
    let mut r = graph_core::plot(
        src, &[-range, range, -range, range, -range, range], 60, 120, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16,
        &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0,
    )
    .ok()
    .expect("描ける");
    let (p, t) = (r.take_positions(), r.take_target());
    assert_eq!(p.len(), t.len(), "{src}: 移した先が無い");
    p.chunks_exact(3)
        .zip(t.chunks_exact(3))
        .filter(|(a, b)| a[0].is_finite() && b[0].is_finite())
        .map(|(a, b)| (C::new(a[0] as f64, a[1] as f64), C::new(b[0] as f64, b[1] as f64)))
        .collect()
}

#[test]
fn disk_automorphism_keeps_the_unit_disk() {
    let pts = mapped("@conformal (((z-0.5))/((1-0.5z)))", "x^(2)+y^(2)<1", 2.0);
    assert!(pts.len() > 100, "点 {}", pts.len());
    let worst = pts.iter().map(|(_, w)| w.norm()).fold(0.0, f64::max);
    assert!(worst <= 1.0 + 1e-6, "|w| の最大 {worst}");
    // 移した先は、元の位置を写像で移した値
    let f = |z: C| (z - 0.5) / (1.0 - 0.5 * z);
    let off = pts.iter().map(|(z, w)| (f(*z) - w).norm()).fold(0.0, f64::max);
    assert!(off < 1e-5, "写像とのずれ {off:e}");
}

#[test]
fn joukowsky_maps_a_circle_to_an_ellipse() {
    let pts = mapped("@conformal (z+((1)/(z)))", "x^(2)+y^(2)=4", 3.0);
    assert!(pts.len() > 50, "点 {}", pts.len());
    // 元の点は円 |z| = 2 の上（陰関数の曲線の精度）。移した先は楕円 (u/2.5)² + (v/1.5)² = 1
    let worst = pts.iter().map(|(_, w)| ((w.re / 2.5).powi(2) + (w.im / 1.5).powi(2) - 1.0).abs()).fold(0.0, f64::max);
    let circle = pts.iter().map(|(z, _)| (z.norm() - 2.0).abs()).fold(0.0, f64::max);
    assert!(worst <= 1e-4, "楕円からのずれ {worst:e}（円からのずれ {circle:e}）");
}

#[test]
fn conformal_coordinate_map_rejects_other_letters() {
    let bad = std::panic::catch_unwind(|| mapped("@conformal (x^(2))", "y=x", 2.0).len());
    assert!(bad.is_err());
}

/// サンプル（群「等角写像」）の写像の行が、エラー無く描ける（文書 4 の C3）
#[test]
fn sample_rows_plot_without_error() {
    graph_core::definitions("");
    graph_core::coord_system("", "");
    for src in [
        "@conformal(z^(2))",
        "@conformal(e^(z))",
        "@conformal(ln(z))",
        "@conformal(((1)/(z)))",
        "@conformal(sin(z))",
        "@conformal(sqrt(z))",
        "@conformal(((z-0.5+0.25i))/((1-conj(0.5-0.25i) z)))",
        "@conformal(z+((1)/(z)))",
    ] {
        let mut r = graph_core::plot(
            src, &[-4.0, 4.0, -4.0, 4.0, -4.0, 4.0], 60, 120, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16,
            &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0,
        )
        .ok()
        .unwrap_or_else(|| panic!("{src} が描けない"));
        assert!(!r.take_positions().is_empty(), "{src}: 線が無い");
    }
}
