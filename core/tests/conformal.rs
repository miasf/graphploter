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
    assert_eq!(r.kind(), "等角写像 w = z^2（格子 17 + 17 本）");
    assert_eq!(r.params(), "re,im");
    let (p, t, e, et) = (r.take_positions(), r.take_target(), r.take_extra(), r.take_extra_target());
    assert!(!p.is_empty() && p.len() == t.len() && !e.is_empty() && e.len() == et.len());
    let r1 = run("@conformal(((1)/(z)))", false, "", &[], true).ok().expect("描ける");
    assert_eq!(r1.kind(), "等角写像 w = (1)/(z)（格子 17 + 17 本）");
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
