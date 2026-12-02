//! 流れの絵（文書 4 `docs/plan-visual-extras.md` の B 系）。B6: ポアンカレ断面

use graph_core::equation::compile_vars;
use graph_core::eval::{Params, Program};
use graph_core::ode::{self, Options};
use graph_core::section::{self, SectionKind};
use std::f64::consts::PI;
use std::time::Instant;

/// 右辺の式（変数は `vars` と、最後に t）
fn rhs(srcs: &[&str], vars: &[&str]) -> Vec<Program> {
    let mut all = vars.to_vec();
    all.push("t");
    srcs.iter().map(|s| compile_vars(s, &all, &Params::new()).unwrap_or_else(|e| panic!("{s}: {e}"))).collect()
}

const LORENZ: [&str; 3] = ["10*(y-x)", "x*(28-z)-y", "x*y-8/3*z"];

/// 解法の設定（断面と同じ。比べる相手）
fn plain() -> Options {
    Options { limit: 1e12, chord: 0.0, max_arc: f64::INFINITY, arc_dims: 0, max_steps: 2_000_000 }
}

#[test]
fn harmonic_plane() {
    // x' = y, y' = -x、(1, 0) から。y = 0 を増える向き（y' = -x > 0、つまり x = -1）: t = π + 2πk ≤ 100 の 16 個
    let p = rhs(&["y", "-x"], &["x", "y"]);
    let mut f = section::rhs_fn(&p);
    let s = section::collect(&mut f, &[1.0, 0.0], 0.0, 100.0, SectionKind::Plane { coord: 1, value: 0.0, both: false }, 0.0, 20_000, section::options(1e12));
    assert_eq!(s.marks.len(), 16);
    for (k, (t, m)) in s.marks.iter().enumerate() {
        // 平面の上（二分法で 1e-12 まで詰めた時刻）
        assert!(m[1].abs() < 1e-11, "{m:?}");
        assert!((t - (PI + 2.0 * PI * k as f64)).abs() < 1e-4, "{t}");
        // (-1, 0) から、解法の誤差の分だけ（1 歩の誤差 1e-9 + 1e-6‖y‖ が積もって、t = 97 で 1.9e-5）
        assert!((m[0] + 1.0).abs() < 3e-5, "{m:?}");
        // 歩の中の補間（密な出力）は、解法の誤差をほとんど増やさない: その時刻まで解いた状態と 1e-6 以内（エルミートの 3 次補間では 8e-6 だった）
        let mut g = section::rhs_fn(&p);
        let end = ode::solve(&mut g, 0.0, &[1.0, 0.0], *t, plain()).points.pop().unwrap().1;
        assert!((end[0] - m[0]).abs() < 1e-6 && (end[1] - m[1]).abs() < 1e-6, "{k}: {end:?} と {m:?}");
    }
    // 命令列でなく Rust の関数でも同じ数
    assert_eq!(section::section(&p, &[1.0, 0.0], 0.0, 100.0, SectionKind::Plane { coord: 1, value: 0.0, both: false }, 0.0, 20_000).len(), 16);
}

#[test]
fn lorenz_plane() {
    let p = rhs(&LORENZ, &["x", "y", "z"]);
    let kind = SectionKind::Plane { coord: 2, value: 27.0, both: false };
    let marks = section::section(&p, &[1.0, 1.0, 1.0], 0.0, 1000.0, kind, 0.0, 20_000);
    assert!((1300..=1370).contains(&marks.len()), "{} 点", marks.len());
    for m in &marks {
        assert!((m[2] - 27.0).abs() < 1e-9, "{m:?}");
        // 印の所の z' > 0（上向き）
        assert!(m[0] * m[1] - 8.0 / 3.0 * m[2] > 0.0, "{m:?}");
    }
}

/// 時間の条件はリリースの組み立てで（CI のデバッグの組み立てでは遅い）
#[test]
#[cfg_attr(debug_assertions, ignore)]
fn lorenz_time() {
    let p = rhs(&LORENZ, &["x", "y", "z"]);
    let kind = SectionKind::Plane { coord: 2, value: 27.0, both: false };
    let _ = section::section(&p, &[1.0, 1.0, 1.0], 0.0, 1000.0, kind, 0.0, 20_000);
    let start = Instant::now();
    let marks = section::section(&p, &[1.0, 1.0, 1.0], 0.0, 1000.0, kind, 0.0, 20_000);
    let ms = start.elapsed().as_secs_f64() * 1e3;
    assert!(ms < 100.0, "{ms:.1} ms（{} 点）", marks.len());
}

#[test]
fn ueda_period() {
    // 上田の方程式 x' = y, y' = -0.05y - x³ + 7.5 cos t、周期 2π ごと、t ∈ [0, 2000π]: ちょうど 1,000 個（t0 そのものは数えない）
    let p = rhs(&["y", "-0.05*y-x^3+7.5*cos(t)"], &["x", "y"]);
    let y0 = [1.0, 0.0];
    let mut f = section::rhs_fn(&p);
    let s = section::collect(&mut f, &y0, 0.0, 2000.0 * PI, SectionKind::Period { t0: 0.0, period: 2.0 * PI }, 0.0, 20_000, section::options(1e12));
    assert!(!s.truncated && !s.full);
    assert_eq!(s.marks.len(), 1000);
    // 最初の 10 個が、その時刻まで解いた状態と 1e-4 以内。`solve` は最初の刻みを解く長さで決めるので、0〜2π と 0〜2000π では歩の並びが違い、
    // カオスの方程式では解法の誤差の分（1 歩 1e-6 の相対誤差）の違いが育つ（測った最大は 1.5e-5）。補間の精度は単振動の方で確かめる
    for (k, (t, y)) in s.marks.iter().take(10).enumerate() {
        assert_eq!(*t, (k + 1) as f64 * 2.0 * PI);
        let mut g = section::rhs_fn(&p);
        let end = ode::solve(&mut g, 0.0, &y0, *t, plain()).points.pop().unwrap().1;
        assert!((end[0] - y[0]).abs() < 1e-4 && (end[1] - y[1]).abs() < 1e-4, "{k}: {end:?} と {y:?}");
    }
}

#[test]
fn skip_and_cap() {
    let p = rhs(&["y", "-x"], &["x", "y"]);
    let kind = SectionKind::Plane { coord: 1, value: 0.0, both: false };
    // t < 50 の印を捨てる: π + 2πk ≥ 50 は k = 8..=15 の 8 個
    assert_eq!(section::section(&p, &[1.0, 0.0], 0.0, 100.0, kind, 50.0, 20_000).len(), 8);
    // 上限
    let mut f = section::rhs_fn(&p);
    let s = section::collect(&mut f, &[1.0, 0.0], 0.0, 100.0, kind, 0.0, 5, section::options(1e12));
    assert!(s.full && s.marks.len() == 5);
}

// ---- 常微分方程式の行から（⚙ の欄） ----

/// `section_style` を付けて描く。(説明, 点 (x, y, z) の列)
fn plot_section(src: &str, t_range: [f64; 2], kind: u32, coord: &str, value: &str, period: &str, skip: &str, curves: bool) -> (String, Vec<[f32; 3]>) {
    graph_core::definitions("");
    graph_core::section_style(kind, coord, value, false, period, skip, curves);
    let m = graph_core::plot(
        src, &[-30.0, 30.0, -30.0, 30.0, 0.0, 50.0], 40, 24, "t", &t_range, "", &[], "", 3, &[0, 1, 2], &[0.0; 3],
        &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, false, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("{src} が描けない"));
    let points = m.positions().chunks_exact(3).map(|p| [p[0], p[1], p[2]]).collect();
    (m.kind().to_string(), points)
}

/// NaN で区切られた一続きの点の列
fn runs(points: &[[f32; 3]]) -> Vec<Vec<[f32; 3]>> {
    points.split(|p| !p[0].is_finite()).filter(|r| !r.is_empty()).map(|r| r.to_vec()).collect()
}

#[test]
fn ode_row_section() {
    let lorenz = "x'=10(y-x), y'=x(28-z)-y, z'=xy-8/3 z";
    let (kind, points) = plot_section(lorenz, [0.0, 1000.0], 1, "z", "27", "", "", false);
    let marks = runs(&points);
    assert!(kind.starts_with("ポアンカレ断面（z = 27 を上向き、1,"), "{kind}");
    assert!((1300..=1370).contains(&marks.len()), "{} 点: {kind}", marks.len());
    // 点は 1 つずつ（線でつながない）、z = 27 の平面の上
    assert!(marks.iter().all(|r| r.len() == 1 && (r[0][2] - 27.0).abs() < 1e-4));
    // 解曲線も一緒に
    let (kind2, points2) = plot_section(lorenz, [0.0, 50.0], 1, "z", "27", "", "", true);
    assert!(kind2.starts_with("ポアンカレ断面（z = 27 を上向き、") && kind2.contains("と常微分方程式の解曲線"), "{kind2}");
    assert!(runs(&points2).iter().any(|r| r.len() > 100), "解曲線が無い");
    // 断面を付けなければ、今までどおり（section_style はその 1 回だけ効く）
    graph_core::definitions("");
    let m = graph_core::plot(lorenz, &[-30.0, 30.0, -30.0, 30.0, 0.0, 50.0], 40, 24, "t", &[0.0, 50.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, false, 1, false, 0).unwrap_or_else(|_| panic!());
    assert_eq!(m.kind(), "常微分方程式の解曲線");
    // 周期ごと・スライダーの文字・捨てる時間
    let ueda = "x'=y, y'=-0.05y-x^3+7.5cos(t)";
    let (kind, points) = plot_section(ueda, [0.0, 200.0 * std::f64::consts::PI], 2, "", "", "2pi", "20pi", false);
    assert_eq!(runs(&points).len(), 91, "{kind}");
    assert!(kind.starts_with("ポアンカレ断面（周期 "), "{kind}");
    // 状態に無い座標・周期が正でない（`plot` のエラーはこの組み立てでは読めないので、行の読み取りで確かめる）
    let errs = |src: graph_core::section::SectionSrc| {
        let _d = graph_core::expand::install(graph_core::expand::Defs::parse("", &Params::new()));
        graph_core::expand::set_ode_section(Some(src));
        graph_core::equation::compile(lorenz).err().unwrap_or_default()
    };
    let base = graph_core::section::SectionSrc { kind: 1, coord: "z".into(), value: "27".into(), ..Default::default() };
    assert_eq!(errs(base.clone()), "");
    assert_eq!(errs(graph_core::section::SectionSrc { coord: "w".into(), ..base.clone() }), "断面の座標 w は、この常微分方程式の状態にありません（x, y, z）");
    assert_eq!(errs(graph_core::section::SectionSrc { kind: 2, period: "-1".into(), ..base }), "断面の周期は正の数にしてください");
}
