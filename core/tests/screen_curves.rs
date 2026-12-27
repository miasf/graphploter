//! 2D の曲線を、画面に映る長さで細かくする（`mesh::with_window`）: 縦だけの拡大・媒介変数の曲線の小さなループ。
//! 窓から離れた所は粗いままにして、点の数の上限を使い切らない。

use graph_core::eval::Program;
use graph_core::mesh::{explicit_curve_2d, fill_unresolved, parametric_curve_nd, with_window, Domain, Window};
use graph_core::parser::parse;

fn program(src: &str, vars: &[&str]) -> Program {
    Program::compile(&parse(src).unwrap(), vars).unwrap()
}

fn window(x: [f64; 2], y: [f64; 2]) -> Domain {
    Domain { lo: [x[0], y[0], -6.0], hi: [x[1], y[1], 6.0] }
}

/// 前からの許容差（z の範囲 ±6 も入った表示の大きさの 10⁻⁴）
fn old_tol(d: &Domain) -> f64 {
    1e-4 * (0..3).map(|k| (d.hi[k] - d.lo[k]).powi(2)).sum::<f64>().sqrt()
}

/// 窓に映る線分の真ん中が、曲線から画面の対角線の何倍離れているか（最大）。f は線分の両端から、真ん中のずれ（横の単位の長さ）
fn worst(points: &[[f64; 2]], d: &Domain, up: f64, off: impl Fn([f64; 2], [f64; 2]) -> f64) -> f64 {
    let inside = |p: &[f64; 2]| (0..2).all(|k| p[k] >= d.lo[k] && p[k] <= d.hi[k]);
    let diag = (d.hi[0] - d.lo[0]).hypot((d.hi[1] - d.lo[1]) * up);
    points.windows(2).filter(|w| inside(&w[0]) && inside(&w[1])).map(|w| off(w[0], w[1]) / diag).fold(0.0, f64::max)
}

#[test]
fn stretching_only_the_height_refines_the_curve() {
    // 振幅 10⁻⁴ の波を、縦だけ 10⁴ 倍に拡大した窓
    let (f, up, d) = (program("10^(-4)*sin(50x)", &["x", "y"]), 1e4, window([-1.5, 1.5], [-1.5e-4, 1.5e-4]));
    let points = |stretched: bool| -> Vec<[f64; 2]> {
        graph_core::aspect::set(up);
        let w = stretched.then(|| Window::new(d, None));
        let m = with_window(w, || explicit_curve_2d(&f, 1, d, old_tol(&d)));
        graph_core::aspect::set(1.0);
        m.positions.chunks_exact(3).map(|p| [p[0] as f64, p[1] as f64]).collect()
    };
    let off = |a: [f64; 2], b: [f64; 2]| ((a[1] + b[1]) / 2.0 - 1e-4 * (25.0 * (a[0] + b[0])).sin()).abs() * up;
    let (before, after) = (worst(&points(false), &d, up, off), worst(&points(true), &d, up, off));
    assert!(before > 1e-3, "窓を渡さないと粗い: {before}");
    assert!(after < 1.5e-4, "画面で 0.2 画素ほど: {after}");
}

#[test]
fn a_small_loop_of_a_parametric_curve_is_round_when_zoomed() {
    // (t², t³ − at) のループは 0 ≤ x ≤ a。a = 10⁻⁸ の大きさまで拡大する
    let a = 1e-8;
    let sets = vec![vec![program("t^2", &["t"]), program("t^3-10^(-8)*t", &["t"])]];
    let half = 1.2 * a;
    let d = window([a / 2.0 - half, a / 2.0 + half], [-half, half]);
    let run = |w: Option<Window>| -> Vec<[f64; 2]> {
        with_window(w, || parametric_curve_nd(&sets, (-1.0, 1.0), 400, old_tol(&d))).points.chunks_exact(2).map(|p| [p[0], p[1]]).collect()
    };
    let inner = |p: &[[f64; 2]]| p.iter().filter(|q| q[0] <= d.hi[0]).count();
    let (before, after) = (run(None), run(Some(Window::new(d, None))));
    assert!(inner(&before) <= 3, "窓を渡さないと、ループの中に点が無い: {}", inner(&before));
    assert!(inner(&after) > 20, "ループの中の点: {}", inner(&after));
    // 点はどれも曲線の上にあり、隣どうしの間のふくらみも小さい（y² = x(x − a)²）
    let off = |p: [f64; 2], q: [f64; 2]| {
        let t = |p: [f64; 2]| if p[0] == a { p[0].sqrt() } else { p[1] / (p[0] - a) };
        let (s, m) = ((t(p) + t(q)) / 2.0, [(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0]);
        (m[0] - s * s).hypot(m[1] - s * (s * s - a))
    };
    assert!(worst(&after, &d, 1.0, off) < 1e-3, "{}", worst(&after, &d, 1.0, off));
    // 窓の外は、離れるほど粗い
    assert!(after.len() < 6000, "点の数: {}", after.len());
}

#[test]
fn far_from_the_window_the_curve_stays_coarse() {
    let sets = vec![vec![program("cos(t)", &["t"]), program("sin(t)", &["t"])]];
    let d = window([-1e-6, 1e-6], [-1e-6, 1e-6]);
    let shape = with_window(Some(Window::new(d, None)), || parametric_curve_nd(&sets, (0.0, 6.283185307179586), 400, old_tol(&d)));
    assert_eq!(shape.points.len() / 2, 401);
}

/// 画面の 1 画素より細い谷 y = 10¹²(x − 1)² も、広い窓で消えない（谷の底まで点が届き、点の数は少ないまま）
#[test]
fn a_valley_thinner_than_a_pixel_is_still_drawn() {
    let f = program("10^(12)*(x-1)^2", &["x", "y"]);
    for shift in [0.0, 0.013, 0.37] {
        for half in [1.0, 0.1, 1e-3, 1e-5] {
            let d = window([1.0 - half * (1.0 + shift), 1.0 + half * (1.0 - shift)], [-1.0, 3.0]);
            let up = half / 2.0;
            graph_core::aspect::set(up);
            let m = with_window(Some(Window::new(d, None)), || explicit_curve_2d(&f, 1, d, old_tol(&d)));
            graph_core::aspect::set(1.0);
            let p: Vec<&[f32]> = m.positions.chunks_exact(3).collect();
            let low = p.iter().map(|q| q[1]).fold(f32::INFINITY, f32::min);
            assert!((0.0..0.5).contains(&low), "窓 ±{half}・ずれ {shift}: 一番低い点 {low}（{} 点）", p.len());
            // 谷の左右の腕が、窓の上の端 y = 3 まで続く
            let arm = |s: f32| p.windows(2).any(|w| w.iter().all(|q| (q[0] - 1.0) * s >= 0.0) && w[0][1].min(w[1][1]) < 3.0 && w[0][1].max(w[1][1]) > 3.0);
            assert!(half < 1e-5 || (arm(1.0) || arm(-1.0)), "窓 ±{half}: 腕が無い");
            assert!(p.len() < 20_000, "窓 ±{half}: {} 点", p.len());
        }
    }
}

/// 定義域の端で伸びていく線（ln x の x → 0）は、窓の端まで届く。有限の値で終わる線（√x）は、端の点のすぐ近くまで
#[test]
fn a_line_runs_to_the_edge_of_the_window() {
    let run = |src: &str, d: Domain, up: f64| -> Vec<[f64; 2]> {
        let f = program(src, &["x", "y"]);
        graph_core::aspect::set(up);
        let m = with_window(Some(Window::new(d, None)), || explicit_curve_2d(&f, 1, d, old_tol(&d)));
        graph_core::aspect::set(1.0);
        m.positions.chunks_exact(3).map(|p| [p[0] as f64, p[1] as f64]).filter(|p| p[1].is_finite()).collect()
    };
    let low = |p: &[[f64; 2]]| p.iter().map(|q| q[1]).fold(f64::INFINITY, f64::min);
    let p = run("ln(x)", window([-2.5e-7, 1.25e-6], [-37.5, 7.5]), 1e-6 / 30.0);
    assert!(low(&p) < -37.5, "{}", low(&p));
    assert!(p.iter().all(|q| q[0] > 0.0 && (q[1] - q[0].ln()).abs() < 1e-4 * 45.0), "点は曲線の上");
    assert!(p.len() < 1500, "{}", p.len());
    // 左へ伸びる鏡の線も
    let p = run("ln(-x)", window([-1.25e-6, 2.5e-7], [-37.5, 7.5]), 1e-6 / 30.0);
    assert!(low(&p) < -37.5 && p.iter().all(|q| q[0] < 0.0), "{}", low(&p));
    let p = run("sqrt(x-0.123)", window([-1.0, 1.0], [-1.0, 1.0]), 1.0);
    assert!(low(&p) < 1e-3 && p[0][0] - 0.123 < 1e-5, "{:?}", p[0]);
    let p = run("1/x", window([-1.0, 1.0], [-1e6, 1e6]), 1e-6);
    assert!(low(&p) <= -1e6 && p.iter().all(|q| q[0] != 0.0));
}

/// 1 画素の中で何度も振れる所は、値の範囲の帯。見分けられる波と、とびとびの値の式は折れ線のまま
#[test]
fn oscillation_finer_than_a_pixel_is_a_band() {
    let run = |src: &str, r: f64| -> (bool, Vec<[f64; 2]>) {
        let f = program(src, &["x", "y"]);
        let d = window([-r, r], [-1.5, 1.5]);
        graph_core::aspect::set(r / 1.5);
        let mut m = with_window(Some(Window::new(d, None)), || explicit_curve_2d(&f, 1, d, old_tol(&d)));
        graph_core::aspect::set(1.0);
        let band = fill_unresolved(&f, 1, d, &mut m.positions);
        (band, m.positions.chunks_exact(3).map(|p| [p[0] as f64, p[1] as f64]).collect())
    };
    let (band, p) = run("sin(1/x)", 5e-7);
    assert!(band);
    // どの列（窓の 1/1200）でも、−1 から 1 まで塗る
    let mut reach = vec![[f64::INFINITY, f64::NEG_INFINITY]; 1200];
    for q in p.iter().filter(|q| q[1].is_finite()) {
        let k = (((q[0] / 5e-7 + 1.0) * 600.0) as usize).min(1199);
        reach[k] = [reach[k][0].min(q[1]), reach[k][1].max(q[1])];
    }
    assert!(reach.iter().all(|r| r[0] < -0.98 && r[1] > 0.98), "{:?}", reach.iter().find(|r| r[0] > -0.98 || r[1] < 0.98));
    assert!(p.len() < 6000, "{}", p.len());
    // 帯は、値の範囲の外へ出ない
    let (band, p) = run("0.5sin(1/x)+0.25", 1e-6);
    assert!(band && p.iter().filter(|q| q[1].is_finite()).all(|q| (-0.2501..=0.7501).contains(&q[1])));
    for (src, r) in [("sin(200x)", 3.0), ("sign(sin(1/x))", 5e-7)] {
        let (band, _) = run(src, r);
        assert!(!band, "{src}");
    }
}
