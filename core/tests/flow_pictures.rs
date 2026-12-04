//! 流れの絵（文書 4 `docs/plan-visual-extras.md` の B 系）。B6: ポアンカレ断面、B1: 点をまとめて流す解法（後半）

use graph_core::equation::compile_vars;
use graph_core::eval::{as_real, Params, Program};
use graph_core::flowmap::{flow_batch, FlowOptions, FlowSystem, Stop};
use graph_core::ode::{self, Options};
use graph_core::section::{self, SectionKind};
use std::f64::consts::PI;
use num_complex::Complex64;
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
#[cfg_attr(not(feature = "timing"), ignore = "時間を測るテスト。区切りで cargo test --release --features timing")]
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

// ---- B1: 点をまとめて流す解法 ----
//
// まとめて解いた答えが、1 点ずつ `ode::solve` で解いた最後の点と同じになること・止まった点がほかの点を乱さないこと・時間

/// 右辺の式（変数は状態の名前と t）
fn system(srcs: &[&str], state: &[&str]) -> Vec<Program> {
    let mut vars: Vec<&str> = state.to_vec();
    vars.push("t");
    srcs.iter().map(|s| compile_vars(s, &vars, &Params::new()).unwrap_or_else(|e| panic!("{s}: {e}"))).collect()
}

/// `lib.rs` の `ode_rhs` と同じ 1 点の右辺
fn one_point(rhs: &[Program]) -> impl FnMut(f64, &[f64], &mut [f64]) + '_ {
    let mut out = [Complex64::new(0.0, 0.0)];
    move |t, y, dy| {
        let mut cols: Vec<[f64; 1]> = y.iter().map(|v| [*v]).collect();
        cols.push([t]);
        let inputs: Vec<&[f64]> = cols.iter().map(|c| &c[..]).collect();
        for (k, p) in rhs.iter().enumerate() {
            p.eval_batch(&inputs[..p.vars().len()], &mut out);
            dy[k] = as_real(out[0]);
        }
    }
}

fn grid(nx: usize, ny: usize, x: [f64; 2], y: [f64; 2]) -> Vec<Vec<f64>> {
    let mut v = Vec::with_capacity(nx * ny);
    for j in 0..ny {
        for i in 0..nx {
            v.push(vec![x[0] + (x[1] - x[0]) * i as f64 / (nx - 1) as f64, y[0] + (y[1] - y[0]) * j as f64 / (ny - 1) as f64]);
        }
    }
    v
}

/// まとめて解いた最後の状態と、1 点ずつ `ode::solve` で解いた最後の点が、相対 1e-9 以内で合うこと
fn same_as_one_by_one(rhs: &[Program], starts: &[Vec<f64>], opt: FlowOptions) -> usize {
    let sys = FlowSystem { rhs, dims: 2 };
    let ends = flow_batch(&sys, starts, opt, &mut |_, _, _, _| false);
    let mut f = one_point(rhs);
    let o = ode::Options { limit: opt.limit, chord: f64::INFINITY, max_arc: f64::INFINITY, arc_dims: 2, max_steps: opt.max_steps as usize };
    let mut worst = 0.0f64;
    let mut reached = 0;
    for (k, (s, e)) in starts.iter().zip(&ends).enumerate() {
        let sol = ode::solve(&mut f, opt.t0, s, opt.t1, o);
        let (t, y) = sol.points.last().unwrap();
        let rel = |a: f64, b: f64| (a - b).abs() / b.abs().max(1.0);
        let d = rel(e.t, *t).max(rel(e.state[0], y[0])).max(rel(e.state[1], y[1]));
        assert!(d <= 1e-9, "点 {k} {s:?}: まとめて {:?} t = {} ({:?})、1 点ずつ {y:?} t = {t}", e.state, e.t, e.stop);
        assert_eq!(sol.truncated, e.stop == Stop::StepLimit, "点 {k}: 打ち切りの判定");
        worst = worst.max(d);
        reached += (e.stop == Stop::Reached) as usize;
    }
    eprintln!("{} 点、t1 に着いた点 {reached}、最大の相対の差 {worst:e}", starts.len());
    reached
}

#[test]
fn damped_pendulum_matches_ode_solve() {
    let rhs = system(&["y", "-sin(x) - 0.5 y"], &["x", "y"]);
    let starts = grid(64, 64, [-10.0, 10.0], [-6.0, 6.0]);
    let reached = same_as_one_by_one(&rhs, &starts, FlowOptions::new(0.0, 30.0, 80.0));
    assert_eq!(reached, starts.len(), "減衰のある振り子は全部の点が t = 30 に着く");
}

#[test]
fn time_dependent_rhs_matches_ode_solve() {
    // 強制振動のダフィング（右辺に t を使う）。過去へも解く
    let rhs = system(&["y", "-0.1 y + x - x^3 + 0.3 cos(t)"], &["x", "y"]);
    let starts = grid(32, 32, [-2.0, 2.0], [-2.0, 2.0]);
    same_as_one_by_one(&rhs, &starts, FlowOptions::new(0.0, 20.0, 40.0));
    same_as_one_by_one(&rhs, &starts, FlowOptions::new(1.0, -15.0, 40.0));
}

#[test]
fn blow_up_stops_without_disturbing_others() {
    // x′ = x²: x0 = 1 は t = 1 で発散する。x0 ≤ 0 は t = 2 まで有限
    let rhs = system(&["x^2", "0"], &["x", "y"]);
    let starts: Vec<Vec<f64>> = [-1.0, 0.0, 1.0, -0.5, 2.0].iter().map(|&x| vec![x, 0.0]).collect();
    let ends = flow_batch(&FlowSystem { rhs: &rhs, dims: 2 }, &starts, FlowOptions::new(0.0, 2.0, 1e6), &mut |_, _, _, _| false);
    for k in [2, 4] {
        assert!(matches!(ends[k].stop, Stop::Escaped | Stop::NotFinite), "x0 = {}: {:?}", starts[k][0], ends[k].stop);
        assert!(ends[k].t < 1.0, "x0 = {}: 発散の手前で止まる（t = {}）", starts[k][0], ends[k].t);
    }
    // ほかの点: x(t) = x0 / (1 − x0 t)。NaN が混ざらない
    for k in [0, 1, 3] {
        let x0 = starts[k][0];
        assert_eq!(ends[k].stop, Stop::Reached);
        assert!((ends[k].state[0] - x0 / (1.0 - 2.0 * x0)).abs() < 1e-6, "x0 = {x0}: {:?}", ends[k].state);
        assert!(ends[k].state.iter().all(|v| v.is_finite()));
    }
    // 1 点だけで解いても同じ（ほかの点の有無で答えが変わらない）
    let alone = flow_batch(&FlowSystem { rhs: &rhs, dims: 2 }, &starts[3..4], FlowOptions::new(0.0, 2.0, 1e6), &mut |_, _, _, _| false);
    assert_eq!(alone[0], ends[3]);
}

#[test]
fn caller_stop_and_undefined_start() {
    // 回転 x′ = −y, y′ = x。呼び出し側が「y > 0.5」で止める
    let rhs = system(&["-y", "x"], &["x", "y"]);
    let starts = vec![vec![1.0, 0.0], vec![1.0, 0.9], vec![1.0, -0.9]];
    let mut asked = Vec::new();
    let ends = flow_batch(&FlowSystem { rhs: &rhs, dims: 2 }, &starts, FlowOptions::new(0.0, 1.0, 100.0), &mut |i, y, _, _| {
        let s = y[1] > 0.5;
        if s {
            asked.push(i);
        }
        s
    });
    assert_eq!(ends[0].stop, Stop::Asked);
    assert!(ends[0].state[1] > 0.5 && ends[0].t > 0.5 && ends[0].t < 0.8, "{:?}", ends[0]);
    assert_eq!(ends[1].stop, Stop::Asked, "最初の歩で止まる");
    assert_eq!(ends[1].steps, 1);
    assert_eq!(ends[2].stop, Stop::Reached, "y は −0.9 から 0.5 まで上がらない: {:?}", ends[2]);
    asked.sort();
    assert_eq!(asked, vec![0, 1], "止めた点は 1 回だけ呼ばれる");
    // 初めの点で右辺が定義されない（y′ = 1/x の x = 0）点は、解き始めない
    let rhs = system(&["1", "1/x"], &["x", "y"]);
    let ends = flow_batch(&FlowSystem { rhs: &rhs, dims: 2 }, &[vec![0.0, 0.0], vec![1.0, 0.0]], FlowOptions::new(0.0, 1.0, 100.0), &mut |_, _, _, _| false);
    assert_eq!((ends[0].stop, ends[0].steps), (Stop::NotFinite, 0));
    assert_eq!(ends[1].stop, Stop::Reached);
    assert!((ends[1].state[1] - 2f64.ln()).abs() < 1e-6);
    // t0 = t1 なら動かさない
    let ends = flow_batch(&FlowSystem { rhs: &rhs, dims: 2 }, &[vec![1.0, 2.0]], FlowOptions::new(3.0, 3.0, 100.0), &mut |_, _, _, _| false);
    assert_eq!((ends[0].state.clone(), ends[0].t, ends[0].stop), (vec![1.0, 2.0], 3.0, Stop::Reached));
}

#[test]
fn step_limit() {
    // 歩数の上限 10 で、長い時間を解く: 全部の点が打ち切り、1 点ずつの ode::solve も打ち切り
    let rhs = system(&["y", "-x"], &["x", "y"]);
    let starts = grid(4, 4, [-1.0, 1.0], [-1.0, 1.0]);
    let opt = FlowOptions { max_steps: 10, ..FlowOptions::new(0.0, 1000.0, 100.0) };
    let ends = flow_batch(&FlowSystem { rhs: &rhs, dims: 2 }, &starts, opt, &mut |_, _, _, _| false);
    assert!(ends.iter().all(|e| e.stop == Stop::StepLimit && e.steps == 10));
    same_as_one_by_one(&rhs, &starts, opt);
}

#[test]
#[cfg_attr(debug_assertions, ignore)]
#[cfg_attr(not(feature = "timing"), ignore = "時間を測るテスト。区切りで cargo test --release --features timing")]
fn duffing_256_squared_is_fast() {
    // ダフィング x″ = −0.25x′ + x − x³ の 256² 点を t = 40 まで（1.2 では 1 点ずつ 18 秒。目標 1.5 秒）
    let rhs = system(&["y", "-0.25 y + x - x^3"], &["x", "y"]);
    let starts = grid(256, 256, [-2.0, 2.0], [-2.0, 2.0]);
    let sys = FlowSystem { rhs: &rhs, dims: 2 };
    let mut best = f64::INFINITY;
    let mut ends = Vec::new();
    for _ in 0..3 {
        let t = Instant::now();
        ends = flow_batch(&sys, &starts, FlowOptions::new(0.0, 40.0, 1e3), &mut |_, _, _, _| false);
        best = best.min(t.elapsed().as_secs_f64());
    }
    let steps: u64 = ends.iter().map(|e| e.steps as u64).sum();
    eprintln!("ダフィング 256² 点: {best:.3} 秒、歩数の平均 {:.1}", steps as f64 / ends.len() as f64);
    assert!(ends.iter().all(|e| e.stop == Stop::Reached));
    // 抜き取り（97 点に 1 点）で、1 点ずつ ode::solve で解いた最後の点と合う
    let mut f = one_point(&rhs);
    let o = ode::Options { limit: 1e3, chord: f64::INFINITY, max_arc: f64::INFINITY, arc_dims: 2, max_steps: 20_000 };
    for k in (0..starts.len()).step_by(97) {
        let sol = ode::solve(&mut f, 0.0, &starts[k], 40.0, o);
        let y = &sol.points.last().unwrap().1;
        assert!((0..2).all(|c| (ends[k].state[c] - y[c]).abs() <= 1e-9 * y[c].abs().max(1.0)), "点 {k}: {:?} と {y:?}", ends[k].state);
    }
    // 減衰は e^{−t/8} なので、t = 40 では (±1, 0) から 0.1 以内（分かれ目の近くの点を除く）
    let near = ends.iter().filter(|e| ((e.state[0].abs() - 1.0).abs() < 0.1) && e.state[1].abs() < 0.1).count();
    eprintln!("(±1, 0) から 0.1 以内: {near} / {}", ends.len());
    assert!(near as f64 > 0.95 * ends.len() as f64, "{near} / {}", ends.len());
    assert!(best < 1.5, "{best:.3} 秒");
}

// ---- B5: 吸引域 ----

use graph_core::basin::{self, BasinOptions};

fn basin_of(rhs: &[Program], rect: [f64; 4], n: usize, time: f64, targets: Option<Vec<[f64; 2]>>) -> basin::BasinResult {
    let reach = rect.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    basin::basin(&FlowSystem { rhs, dims: 2 }, rect, n, n, &BasinOptions { t0: 0.0, time, limit: 8.0 * reach, swap: false, targets })
}

#[test]
fn basin_damped_pendulum_matches_one_by_one() {
    // 減衰のある振り子: 行き先（まとまりの重心の round(x / 2π)）が、1 点ずつ ode::solve で解いた最後の点の round(x / 2π) と 99.9 % 以上で一致
    let rhs = system(&["y", "-sin(x) - 0.5 y"], &["x", "y"]);
    let rect = [-10.0, 10.0, -6.0, 6.0];
    let b = basin_of(&rhs, rect, 128, 30.0, None);
    let well = |x: f64| (x / std::f64::consts::TAU).round() as i64;
    let mut f = one_point(&rhs);
    let o = ode::Options { limit: 80.0, chord: f64::INFINITY, max_arc: f64::INFINITY, arc_dims: 2, max_steps: 20_000 };
    let (xs, ys) = b.raster.centers();
    let mut same = 0;
    for i in 0..xs.len() {
        let end = ode::solve(&mut f, 0.0, &[xs[i], ys[i]], 30.0, o).points.last().unwrap().1.clone();
        let k = b.dest_of[i];
        if k >= 0 && well(b.dests[k as usize].center[0]) == well(end[0]) {
            same += 1;
        }
    }
    let ratio = same as f64 / xs.len() as f64;
    let names: Vec<String> = b.dests.iter().map(|d| format!("{} {}", basin::point_text(d.center, false, 0.02), d.pixels)).collect();
    eprintln!("振り子: 行き先 {} 個 {names:?}、一致 {:.4}、無限へ {}・打ち切り {}", b.dests.len(), ratio, b.escaped, b.truncated);
    assert!(ratio >= 0.999, "{ratio}");
    assert!(b.dests.iter().all(|d| d.equilibrium && d.center[1].abs() < 1e-3));
    assert_eq!(b.raster.labels[0], "(0, 0) の近く");
    assert_eq!((b.escaped, b.truncated, b.undefined), (0, 0, 0));
}

#[test]
#[cfg_attr(debug_assertions, ignore)]
fn basin_duffing_two_symmetric_basins() {
    // 減衰のあるダフィング: まとまり 2 つ、数が同じ（原点について対称な画素の組が違う番号）。時間 1.5 秒以内
    let rhs = system(&["y", "-0.25 y + x - x^3"], &["x", "y"]);
    let rect = [-2.0, 2.0, -2.0, 2.0];
    let n = 256;
    let mut best = f64::INFINITY;
    let mut b = None;
    for _ in 0..3 {
        let t = Instant::now();
        b = Some(basin_of(&rhs, rect, n, 40.0, None));
        best = best.min(t.elapsed().as_secs_f64());
    }
    let b = b.unwrap();
    eprintln!("ダフィングの吸引域 256²: {best:.3} 秒、行き先 {:?}", b.dests.iter().map(|d| (basin::point_text(d.center, false, 0.02), d.pixels)).collect::<Vec<_>>());
    assert_eq!(b.dests.len(), 2);
    let (p, q) = (b.dests[0].pixels as f64, b.dests[1].pixels as f64);
    assert!((p - q).abs() <= 1e-3 * (n * n) as f64, "{p} {q}");
    let mut opposite = 0;
    for j in 0..n {
        for i in 0..n {
            let (a, c) = (b.dest_of[j * n + i], b.dest_of[(n - 1 - j) * n + (n - 1 - i)]);
            opposite += (a >= 0 && c >= 0 && a != c) as usize;
        }
    }
    assert!(opposite as f64 >= 0.999 * (n * n) as f64, "{opposite}");
    // 中心は (±1, 0)。時間のチャンネルは 0〜1
    for d in &b.dests {
        assert!((d.center[0].abs() - 1.0).abs() < 0.01 && d.center[1].abs() < 0.01 && d.equilibrium, "{:?}", d.center);
    }
    assert!(b.raster.data.chunks(2).all(|c| (0.0..=1.0).contains(&c[1])));
    assert!(best < 1.5, "{best:.3} 秒");

    // 行き先のリスト [(1, 0), (−1, 0)] でも同じ塗り分け（番号の付け替えを除く）
    let l = basin_of(&rhs, rect, n, 40.0, Some(vec![[1.0, 0.0], [-1.0, 0.0]]));
    let to_list: Vec<i32> = b.dests.iter().map(|d| if d.center[0] > 0.0 { 0 } else { 1 }).collect();
    let agree = (0..n * n).filter(|&i| b.dest_of[i] >= 0 && l.dest_of[i] == to_list[b.dest_of[i] as usize]).count();
    eprintln!("リストとの一致 {agree} / {}、その他 {}", n * n, l.other);
    assert!(agree as f64 >= 0.999 * (n * n) as f64, "{agree}");
    assert_eq!(l.raster.labels, vec!["(1, 0) の近く", "(−1, 0) の近く"]);
}

#[test]
fn basin_colors_do_not_swap_for_symmetric_basins() {
    // 左右対称な二重井戸 x″ = x − x³ − c x′ を対称な範囲で: 2 つの吸引域の画素の数はほぼ同じで、どちらが多いかは c・画素の数で揺れる。
    // 番号（= 色）は大きさが同じくらいなら位置の順なので、c を変えても (−1, 0) がいつも 0 番（スライダーで色が入れ替わらない）
    let mut right_bigger = 0;
    for (c, n) in [(0.2, 96), (0.25, 128), (0.3, 96), (0.35, 160), (0.4, 128), (0.45, 96), (0.3, 112), (0.5, 144)] {
        let damp = format!("x - x^3 - {c} y");
        let rhs = system(&["y", &damp], &["x", "y"]);
        let b = basin_of(&rhs, [-2.0, 2.0, -2.0, 2.0], n, 30.0, None);
        assert_eq!(b.dests.len(), 2, "c = {c}");
        let (p, q) = (b.dests[0].pixels as f64, b.dests[1].pixels as f64);
        assert!(p.min(q) >= 0.95 * p.max(q), "c = {c}: {p} {q}（大きさがほぼ同じでなければ、このテストの前提が崩れている）");
        assert!(b.dests[0].center[0] < 0.0 && b.dests[1].center[0] > 0.0, "c = {c}: {:?}", b.dests.iter().map(|d| d.center).collect::<Vec<_>>());
        right_bigger += (q > p) as usize;
    }
    // 大きさの順だけで番号を付けていたら、(1, 0) が 0 番になる場合があった（このテストが前の決め方を見分けられること）
    eprintln!("(1, 0) のほうが大きかった回数: {right_bigger} / 8");
    assert!(right_bigger > 0);
}

#[test]
fn basin_van_der_pol_is_one_cycle() {
    // ファン・デル・ポール: まとまり 1 つ（輪）。打ち切り 0
    let rhs = system(&["y", "(1 - x^2) y - x"], &["x", "y"]);
    let b = basin_of(&rhs, [-3.0, 3.0, -3.0, 3.0], 128, 50.0, None);
    eprintln!("ファン・デル・ポール: {:?}", b.dests);
    assert_eq!(b.dests.len(), 1);
    assert!(!b.dests[0].equilibrium);
    assert_eq!(b.raster.labels, vec!["周期的な動き"]);
    assert_eq!((b.truncated, b.escaped, b.other), (0, 0, 0));
    // 輪の画素は時間のチャンネルが 0
    assert!(b.raster.data.chunks(2).all(|c| c[0] == 0.0 && c[1] == 0.0));
}

#[test]
fn basin_escape_and_undefined() {
    // x′ = x, y′ = −y: |x| が増え続けて箱を出る（無限へ）。x = 0 の列はないので全部 −1。y′ = 1/(x − 0.25) の x = 0.25 の列は塗らない
    let rhs = system(&["x", "-y"], &["x", "y"]);
    let b = basin_of(&rhs, [-1.0, 1.0, -1.0, 1.0], 20, 50.0, None);
    assert_eq!(b.escaped, 400);
    assert!(b.raster.data.chunks(2).all(|c| c[0] == basin::ESCAPED));
    let rhs = system(&["0", "1/(x - 0.25)"], &["x", "y"]);
    let b = basin_of(&rhs, [-1.0, 1.0, -1.0, 1.0], 4, 1.0, None);
    assert_eq!(b.undefined, 4, "x = 0.25 の列（4 画素）");
    assert!(b.raster.data.chunks(2).filter(|c| c[0].is_nan()).count() == 4);
}

/// 常微分方程式の行を、吸引域つきで 2D 表示に描く（flat）。（説明, 画像の [種類, w, h, x0, x1, y0, y1, channels], 番号ごとの説明, 印）
fn plot_basin(src: &str, flat: bool, targets: &str, flags: u32) -> (String, Vec<f64>, String, Vec<f32>) {
    graph_core::definitions("");
    graph_core::flow_style(3, 30.0, 0.0, targets, 800, 600);
    let mut m = graph_core::plot(
        src, &[-10.0, 10.0, -6.0, 6.0, -1.0, 1.0], 40, 24, "t", &[0.0, 10.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3],
        &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, flat, 1, false, flags,
    )
    .unwrap_or_else(|_| panic!("{src} が描けない"));
    (m.kind().to_string(), m.raster_info(), m.raster_labels(), m.take_marks())
}

#[test]
fn basin_in_plot() {
    let src = "x'=y, y'=-sin(x)-0.5y";
    let (kind, info, labels, marks) = plot_basin(src, true, "", 0);
    eprintln!("{kind}\n{info:?}\n{labels}\n{marks:?}");
    assert!(kind.starts_with("吸引域（7 つの行き先: (0, 0)・"), "{kind}");
    assert!(kind.contains("T = 30）と常微分方程式"), "{kind}");
    // 画面 800 × 600 の半分の中に、表示範囲の比 20 : 12 で: 400 × 240
    assert_eq!(info, vec![0.0, 400.0, 240.0, -10.0, 10.0, -6.0, 6.0, 2.0]);
    assert_eq!(marks.len(), 7 * 3);
    assert!(labels.contains("(0, 0) の近く"));
    // 動かしている間（PLOT_NO_REFINE = 1）は 1/4
    let (_, info, _, _) = plot_basin(src, true, "", 1);
    assert_eq!(&info[..3], &[0.0, 200.0, 120.0]);
    // 3D では描かず、説明に出す
    let (kind, info, _, _) = plot_basin(src, false, "", 0);
    assert!(info.is_empty() && kind.contains("吸引域は 2D 表示で描きます"), "{kind} {info:?}");
    // 行き先のリスト
    let (kind, _, labels, _) = plot_basin(src, true, "(0, 0), (2pi, 0)", 0);
    assert!(kind.starts_with("吸引域（2 つの行き先: (0, 0)・(2π, 0) の近く・どこにも着かない"), "{kind}");
    assert!(labels.starts_with("(0, 0) の近く"), "{labels}");
    let (kind, info, _, _) = plot_basin(src, true, "(0, 0", 0);
    assert!(info.is_empty() && kind.contains("点を並べて書いてください"), "{kind}");
    // 状態が 3 つ・1 本の形は描かない
    let (kind, info, _, _) = plot_basin("x'=y, y'=-x, z'=1", true, "", 0);
    assert!(info.is_empty() && kind.contains("状態が 2 つ"), "{kind}");
}

// ---- LIC（文書 4 の B3） ----

/// ベクトル場の行を、LIC を頼んで（`arrows` なら矢印も）2D で描く。表示範囲 [-2, 2]²、画面 1024 × 1024（画像は 512²）
fn plot_lic(src: &str, flat: bool, arrows: bool, length: f64) -> graph_core::MeshResult {
    graph_core::definitions("");
    graph_core::flow_style(1, if arrows { 1.0 } else { 0.0 }, length, "", 1024, 1024);
    graph_core::plot(
        src, &[-2.0, 2.0, -2.0, 2.0, -2.0, 2.0], 40, 24, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3],
        &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, flat, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("{src} が描けない"))
}

fn corr(a: &[f64], b: &[f64]) -> f64 {
    let n = a.len() as f64;
    let (ma, mb) = (a.iter().sum::<f64>() / n, b.iter().sum::<f64>() / n);
    let (mut sab, mut saa, mut sbb) = (0.0, 0.0, 0.0);
    for (x, y) in a.iter().zip(b) {
        sab += (x - ma) * (y - mb);
        saa += (x - ma) * (x - ma);
        sbb += (y - mb) * (y - mb);
    }
    sab / (saa * sbb).sqrt()
}

#[test]
fn lic_through_plot_follows_the_flow() {
    // B2 の相関の条件（渦 (-y, x)・512²・x ≈ 1.2・|y| ≤ 0.1 の帯で、縦に 3 画素ずらした相関 ≥ 0.5、横 ≤ 0.2）を、plot の入口で
    let mut m = plot_lic("(-y, x)", true, true, 20.0);
    let info = m.raster_info();
    assert_eq!(info, vec![2.0, 512.0, 512.0, -2.0, 2.0, -2.0, 2.0, 2.0], "筋・512²・チャンネル 2 つ");
    assert!(m.kind().starts_with("LIC（筋の長さ 20）とベクトル場 · "), "{}", m.kind());
    let data = m.take_raster();
    let n = 512;
    let px = |x: f64| ((x + 2.0) / 4.0 * n as f64) as usize;
    let at = |i: usize, j: usize| data[2 * (j * n + i)] as f64;
    let (mut a, mut up, mut side) = (Vec::new(), Vec::new(), Vec::new());
    for j in px(-0.1)..px(0.1) {
        for i in px(1.1)..px(1.3) {
            a.push(at(i, j));
            up.push(at(i, j + 3));
            side.push(at(i + 3, j));
        }
    }
    let (cv, ch) = (corr(&a, &up), corr(&a, &side));
    assert!(cv >= 0.5 && ch <= 0.2, "縦 {cv:.3}・横 {ch:.3}");
    // チャンネル 2 は大きさ |F| = r（画素 (i, j) の中心）
    let (i, j) = (px(1.2), px(0.0));
    let (x, y) = (-2.0 + (i as f64 + 0.5) * 4.0 / n as f64, -2.0 + (j as f64 + 0.5) * 4.0 / n as f64);
    assert!((data[2 * (j * n + i) + 1] as f64 - x.hypot(y)).abs() < 1e-4);
    // 動かしている間（PLOT_NO_REFINE）は粗い（B0 の raster_size）
    graph_core::flow_style(1, 1.0, 20.0, "", 1024, 1024);
    let m = graph_core::plot(
        "(-y, x)", &[-2.0, 2.0, -2.0, 2.0, -2.0, 2.0], 40, 24, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3],
        &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 1,
    )
    .unwrap_or_else(|_| panic!("描けない"));
    assert_eq!(&m.raster_info()[..3], &[2.0, 256.0, 256.0]);
}

#[test]
fn lic_only_drops_the_arrows_and_length_is_clamped() {
    let mut m = plot_lic("(y, -sin(x) - 0.2y)", true, false, 100.0);
    assert!(m.kind().starts_with("LIC（筋の長さ 60）とベクトル場"), "{}", m.kind());
    assert!(m.take_positions().is_empty(), "LIC だけなら矢印は描かない");
    assert!(!m.take_raster().is_empty());
}

#[test]
fn arrows_are_unchanged_without_lic() {
    // 描き方が「矢印」（flow_style を呼ばない）の返事は、LIC と矢印の返事の矢印と同じ
    graph_core::definitions("");
    let run = |lic: bool| {
        if lic {
            graph_core::flow_style(1, 1.0, 20.0, "", 1024, 1024);
        }
        let mut m = graph_core::plot(
            "(y, -sin(x) - 0.2y)", &[-2.0, 2.0, -2.0, 2.0, -2.0, 2.0], 40, 24, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3],
            &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0,
        )
        .unwrap_or_else(|_| panic!("描けない"));
        (m.take_positions(), m.take_raster().len(), m.kind())
    };
    let (plain, none, kind) = run(false);
    let (with, some, _) = run(true);
    assert_eq!(plain, with);
    assert_eq!(none, 0);
    assert!(some > 0);
    assert!(!kind.contains("LIC"));
}

#[test]
fn lic_is_not_drawn_in_3d() {
    let mut m = plot_lic("(-y, x, 0)", false, true, 20.0);
    assert!(m.take_raster().is_empty());
    assert!(m.kind().contains("LIC は 2D 表示で"), "{}", m.kind());
}

// ---- FTLE と点のかたまり（文書 4 の B4） ----

use graph_core::ftle;

fn ftle_of(srcs: &[&str], rect: [f64; 4], w: usize, h: usize, t: f64) -> Vec<f32> {
    let p = rhs(srcs, &["x", "y"]);
    ftle::ftle(&FlowSystem { rhs: &p, dims: 2 }, rect, w, h, 0.0, t, 1e9, false)
}

#[test]
fn ftle_known_values() {
    let rect = [-1.0, 1.0, -1.0, 1.0];
    let all = |v: &[f32], want: f64, tol: f64, what: &str| {
        for (k, &x) in v.iter().enumerate() {
            assert!((x as f64 - want).abs() < tol, "{what}: 画素 {k} が {x}");
        }
    };
    // 鞍点 (x, −y)・T = 2: どの画素も 1（前向きも後ろ向きも）
    all(&ftle_of(&["x", "-y"], rect, 16, 16, 2.0), 1.0, 1e-6, "鞍点 前向き");
    all(&ftle_of(&["x", "-y"], rect, 16, 16, -2.0), 1.0, 1e-6, "鞍点 後ろ向き");
    // ずれ (y, 0)・T = 2: ½ ln σ²/T（σ² = (2 + T² + T√(T² + 4))/2）= 0.440687
    all(&ftle_of(&["y", "0"], rect, 16, 16, 2.0), 0.440687, 1e-5, "ずれ");
    // 回転 (−y, x): 0
    all(&ftle_of(&["-y", "x"], rect, 16, 16, 2.0), 0.0, 1e-6, "回転");
    // 状態の順が（縦, 横）でも同じ
    let p = rhs(&["x", "-y"], &["x", "y"]);
    let v = ftle::ftle(&FlowSystem { rhs: &p, dims: 2 }, rect, 8, 8, 0.0, 2.0, 1e9, true);
    all(&v, 1.0, 1e-6, "入れ替え");
}

const GYRE: [&str; 2] = [
    "-pi*0.1*sin(pi*(e1*sin(pi/5*t)*x^2+(1-2*e1*sin(pi/5*t))*x))*cos(pi*y)",
    "pi*0.1*cos(pi*(e1*sin(pi/5*t)*x^2+(1-2*e1*sin(pi/5*t))*x))*sin(pi*y)*(2*e1*sin(pi/5*t)*x+1-2*e1*sin(pi/5*t))",
];

fn gyre(eps: &str) -> Vec<Program> {
    let src: Vec<String> = GYRE.iter().map(|s| s.replace("e1", eps)).collect();
    rhs(&[&src[0], &src[1]], &["x", "y"])
}

#[test]
#[cfg_attr(debug_assertions, ignore)]
#[cfg_attr(not(feature = "timing"), ignore = "時間を測るテスト。区切りで cargo test --release --features timing")]
fn ftle_double_gyre_is_fast() {
    // 時間に依るダブルジャイア（ε = 0.25・ω = 2π/10）の 256 × 128 画素・T = 15 が 3 秒以内
    let p = gyre("0.25");
    let t = Instant::now();
    let v = ftle::ftle(&FlowSystem { rhs: &p, dims: 2 }, [0.0, 2.0, 0.0, 1.0], 256, 128, 0.0, 15.0, 100.0, false);
    let el = t.elapsed().as_secs_f64();
    assert!(v.iter().filter(|x| x.is_finite()).count() > 256 * 128 * 9 / 10);
    assert!(el < 3.0, "{el:.2} 秒");
}

#[test]
#[cfg_attr(debug_assertions, ignore)]
fn ftle_static_double_gyre_ridge() {
    // 時間に依らないダブルジャイア（ε = 0）・T = 15: 前向きの上位 1 % の画素は全部、|x − 1| < 0.1 の帯か縁から 0.05 以内。
    // 最大は 0.32〜0.34。後ろ向きの最大も同じ（時間を逆にすると左右・上下が入れ替わるだけ）
    let p = gyre("0");
    let (w, h) = (256, 128);
    let rect = [0.0, 2.0, 0.0, 1.0];
    let fwd = ftle::ftle(&FlowSystem { rhs: &p, dims: 2 }, rect, w, h, 0.0, 15.0, 100.0, false);
    let bwd = ftle::ftle(&FlowSystem { rhs: &p, dims: 2 }, rect, w, h, 0.0, -15.0, 100.0, false);
    let mut s: Vec<f32> = fwd.iter().copied().filter(|x| x.is_finite()).collect();
    s.sort_by(|a, b| a.total_cmp(b));
    let top = s[(s.len() as f64 * 0.99) as usize];
    let mx = *s.last().unwrap();
    for (k, &v) in fwd.iter().enumerate() {
        if v >= top {
            let (x, y) = ((k % w) as f64 * 2.0 / w as f64 + 1.0 / w as f64, (k / w) as f64 / h as f64 + 0.5 / h as f64);
            let edge = x < 0.05 || x > 1.95 || y < 0.05 || y > 0.95;
            assert!((x - 1.0).abs() < 0.1 || edge, "({x:.3}, {y:.3}) が {v}");
        }
    }
    assert!((0.32..=0.34).contains(&mx), "前向きの最大 {mx}");
    let mb = bwd.iter().copied().filter(|x| x.is_finite()).fold(f32::MIN, f32::max);
    assert!((mb - mx).abs() < 0.01, "後ろ向きの最大 {mb}・前向き {mx}");
}

#[test]
fn blobs_stretch_on_a_saddle_and_keep_shape_in_a_rotation() {
    // 鞍点 (x, −y) で T = 1: 横に e 倍、縦に 1/e 倍。回転 (−y, x): 点どうしの距離は変わらない
    let pts = ftle::blob_points([0.0, 0.0], 0.1);
    assert!(pts.len() > 250 && pts.len() < 400, "{}", pts.len());
    let n = pts.len();
    let span = |f: &[f32], frame: usize, c: usize| {
        let v: Vec<f32> = (0..n).map(|i| f[(frame * n + i) * 2 + c]).collect();
        v.iter().copied().fold(f32::MIN, f32::max) - v.iter().copied().fold(f32::MAX, f32::min)
    };
    let p = rhs(&["x", "-y"], &["x", "y"]);
    let f = ftle::flow_blobs(&FlowSystem { rhs: &p, dims: 2 }, &pts, 0.0, 1.0, 1e9, false);
    assert_eq!(f.len(), ftle::BLOB_FRAMES * n * 2);
    let last = ftle::BLOB_FRAMES - 1;
    assert!((span(&f, last, 0) / span(&f, 0, 0) - std::f32::consts::E).abs() < 1e-3);
    assert!((span(&f, last, 1) / span(&f, 0, 1) - 1.0 / std::f32::consts::E).abs() < 1e-3);
    let p = rhs(&["-y", "x"], &["x", "y"]);
    let f = ftle::flow_blobs(&FlowSystem { rhs: &p, dims: 2 }, &[[1.0, 0.0], [1.1, 0.0]], 0.0, 1.0, 1e9, false);
    let d = |k: usize| ((f[k * 4] - f[k * 4 + 2]) as f64).hypot((f[k * 4 + 1] - f[k * 4 + 3]) as f64);
    assert!((d(last) - 0.1).abs() < 1e-6, "{}", d(last));
    // 状態の順が（縦, 横）でも、返す位置は表示の座標
    let p = rhs(&["-y", "x"], &["y", "x"]); // 状態 (y, x): y' = −y, x' = x
    let f = ftle::flow_blobs(&FlowSystem { rhs: &p, dims: 2 }, &[[0.5, 0.5]], 0.0, 1.0, 1e9, true);
    let e = std::f32::consts::E;
    assert!((f[last * 2] - 0.5 * e).abs() < 1e-4 && (f[last * 2 + 1] - 0.5 / e).abs() < 1e-4, "{:?}", &f[last * 2..]);
}

fn plot_ftle(src: &str, flat: bool, dir: u32, centers: &str, flags: u32) -> graph_core::MeshResult {
    graph_core::definitions("");
    graph_core::flow_style(2, 2.0, 0.0, "", 800, 600);
    graph_core::ftle_style(dir, true, centers, 0);
    graph_core::plot(
        src, &[-2.0, 2.0, -1.0, 1.0, -1.0, 1.0], 40, 24, "t", &[0.0, 10.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3],
        &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, flat, 1, false, flags,
    )
    .unwrap_or_else(|_| panic!("{src} が描けない"))
}

#[test]
fn ftle_in_plot() {
    // ベクトル場の行（鞍点）: 画像は値の種類・2 チャンネル。画面 800 × 600 の半分の中に比 2 : 1 で 400 × 200 → 長いほう 256 まで
    let mut m = plot_ftle("(x, -y)", true, 3, "", 0);
    let info = m.raster_info();
    assert_eq!(info, vec![1.0, 256.0, 128.0, -2.0, 2.0, -1.0, 1.0, 2.0]);
    assert!(m.kind().starts_with("FTLE（近似。格子の幅で差分。T = 2・前向き 最大 1・後ろ向き 最大 1。点のかたまり 2 つ（自動"), "{}", m.kind());
    let blobs = m.take_raster_blobs();
    assert!(!blobs.is_empty() && blobs.len() % (2 * ftle::BLOB_FRAMES) == 0);
    let data = m.take_raster();
    assert!(data.iter().all(|v| (v - 1.0).abs() < 1e-5), "どの画素も前と後ろで 1");
    // 動かしている間は 128 まで
    assert_eq!(&plot_ftle("(x, -y)", true, 1, "", 1).raster_info()[..3], &[1.0, 128.0, 64.0]);
    // 前向きだけ: 後ろ向きのチャンネルは NaN。中心を書けば、その数のかたまり
    let mut m = plot_ftle("(x, -y)", true, 1, "(0.5, 0.5), (-1, 0), (0, 0)", 0);
    assert!(m.kind().contains("点のかたまり 3 つを前へ流す"), "{}", m.kind());
    let data = m.take_raster();
    assert!(data.chunks(2).all(|c| c[1].is_nan()));
    // 常微分方程式の行（状態が 2 つ）でも描ける。後ろ向きだけなら、かたまりは過去へ
    let m = plot_ftle("x'=x, y'=-y", true, 2, "", 0);
    assert!(m.kind().starts_with("FTLE（近似。格子の幅で差分。T = 2・後ろ向き 最大 1。点のかたまり 2 つ（自動: いちばん大きい所と小さい所）を過去へ流す）と"), "{}", m.kind());
    // 3D・誤った中心は説明に出す
    let m = plot_ftle("(x, -y, 0)", false, 1, "", 0);
    assert!(m.raster_info().is_empty() && m.kind().contains("FTLE は 2D 表示で描きます"), "{}", m.kind());
    let m = plot_ftle("(x, -y)", true, 1, "(0, 0", 0);
    assert!(m.raster_info().is_empty() && m.kind().contains("かたまりの中心は (1, 0), (−1, 0) のように"), "{}", m.kind());
}

// ---- B9: FTLE の点を一面に並べて流す（市松の色） ----

#[test]
fn sheet_points_fill_the_view() {
    for (rect, target, want) in [([0.0, 2.0, 0.0, 1.0], 1024, (45, 23)), ([-1.0, 1.0, -1.0, 1.0], 4096, (64, 64))] {
        let (pts, nx, ny) = ftle::sheet_points(rect, target);
        assert_eq!((nx, ny), want);
        assert_eq!(pts.len(), nx * ny);
        let (dx, dy) = ((rect[1] - rect[0]) / nx as f64, (rect[3] - rect[2]) / ny as f64);
        for (k, p) in pts.iter().enumerate() {
            let (i, j) = (k % nx, k / nx);
            // 行ごと・下の行から、升の中心（縁から升の半分）
            assert!((p[0] - (rect[0] + (i as f64 + 0.5) * dx)).abs() < 1e-12 && (p[1] - (rect[2] + (j as f64 + 0.5) * dy)).abs() < 1e-12, "{k}: {p:?}");
            assert!(p[0] > rect[0] && p[0] < rect[1] && p[1] > rect[2] && p[1] < rect[3]);
        }
        let xs = pts.iter().map(|p| p[0]);
        assert!((xs.clone().fold(f64::MAX, f64::min) - rect[0] - dx / 2.0).abs() < 1e-12);
        assert!((rect[1] - xs.fold(f64::MIN, f64::max) - dx / 2.0).abs() < 1e-12);
        let c = ftle::sheet_classes(nx, ny);
        assert_eq!(c.len(), nx * ny);
        for (k, &v) in c.iter().enumerate() {
            let (i, j) = (k % nx, k / nx);
            assert_eq!(v as usize, (i / ftle::SHEET_BLOCK + j / ftle::SHEET_BLOCK) % 2);
        }
    }
    assert_eq!(ftle::SHEET_BLOCK, 8);
    // 2 つの組がおよそ半分ずつ
    let c = ftle::sheet_classes(64, 64);
    assert_eq!(c.iter().filter(|&&v| v == 1).count(), 64 * 32);
}

/// 鞍点・回転の点（[-1, 1]² に約 1,024 点）を流したコマ
fn frames_of(srcs: &[&str], rect: [f64; 4], target: usize, t: f64, limit: f64) -> (Vec<[f64; 2]>, Vec<f32>) {
    let p = rhs(srcs, &["x", "y"]);
    let (pts, ..) = ftle::sheet_points(rect, target);
    let f = ftle::flow_frames(&FlowSystem { rhs: &p, dims: 2 }, &pts, 0.0, t, limit, false);
    assert_eq!(f.len(), ftle::BLOB_FRAMES * pts.len() * 2);
    (pts, f)
}

fn diag(rect: [f64; 4]) -> f64 {
    (rect[1] - rect[0]).hypot(rect[3] - rect[2])
}

#[test]
fn flow_frames_match_exact_flows() {
    let rect = [-1.0, 1.0, -1.0, 1.0];
    let tol = 2e-4 * diag(rect);
    let n_frames = ftle::BLOB_FRAMES;
    type Exact = fn([f64; 2], f64) -> [f64; 2];
    let cases: [(&[&str], Exact); 2] = [
        (&["-y", "x"], |p, t| [p[0] * t.cos() - p[1] * t.sin(), p[0] * t.sin() + p[1] * t.cos()]),
        (&["x", "-y"], |p, t| [p[0] * t.exp(), p[1] * (-t).exp()]),
    ];
    for (srcs, exact) in cases {
        let (pts, f) = frames_of(srcs, rect, 1024, 1.0, 1e9);
        let n = pts.len();
        let mut worst: f64 = 0.0;
        for k in 0..n_frames {
            let t = k as f64 / (n_frames - 1) as f64;
            for (i, &p) in pts.iter().enumerate() {
                let e = exact(p, t);
                let d = (f[(k * n + i) * 2] as f64 - e[0]).hypot(f[(k * n + i) * 2 + 1] as f64 - e[1]);
                worst = worst.max(d);
            }
        }
        eprintln!("{srcs:?}: 差の最大 {:.2e}（対角線の {:.2e} 倍）", worst, worst / diag(rect));
        assert!(worst < tol, "{srcs:?}: {worst}");
    }
}

#[test]
fn flow_frames_agree_with_flow_blobs() {
    // カオス的でない例だけ（時間で動くダブルジャイアは、歩の切り方の差が広げられるので比べない）
    let cases: [(&[&str], [f64; 4], f64); 3] = [
        (&["y", "-sin(x)-0.5y"], [-10.0, 10.0, -6.0, 6.0], 10.0),
        (&["y", "x-x^3-0.3y"], [-3.0, 3.0, -3.0, 3.0], 10.0),
        (&["y", "x-x^3"], [-2.0, 2.0, -2.0, 2.0], 10.0),
    ];
    for (srcs, rect, t) in cases {
        let p = rhs(srcs, &["x", "y"]);
        let sys = FlowSystem { rhs: &p, dims: 2 };
        let limit = 8.0 * rect.iter().fold(1.0f64, |a, v| a.max(v.abs()));
        let (pts, ..) = ftle::sheet_points(rect, 1024);
        let a = ftle::flow_frames(&sys, &pts, 0.0, t, limit, false);
        let b = ftle::flow_blobs(&sys, &pts, 0.0, t, limit, false);
        assert_eq!(a.len(), b.len());
        let mut worst: f64 = 0.0;
        for (u, v) in a.chunks(2).zip(b.chunks(2)) {
            assert_eq!(u[0].is_nan(), v[0].is_nan(), "{srcs:?}");
            if u[0].is_finite() {
                worst = worst.max(((u[0] - v[0]) as f64).hypot((u[1] - v[1]) as f64));
            }
        }
        eprintln!("{srcs:?}: flow_frames と flow_blobs の差の最大は対角線の {:.2e} 倍", worst / diag(rect));
        assert!(worst < 2e-4 * diag(rect), "{srcs:?}: {worst}");
    }
}

#[test]
fn flow_frames_stop_at_the_box() {
    // 鞍点 (x, −y)・箱 3・点 (2, 0): t = ln 1.5 ≈ 0.405 で箱を出る。その後のコマは全部 NaN
    let p = rhs(&["x", "-y"], &["x", "y"]);
    let f = ftle::flow_frames(&FlowSystem { rhs: &p, dims: 2 }, &[[2.0, 0.0]], 0.0, 1.0, 3.0, false);
    let last = ftle::BLOB_FRAMES - 1;
    assert!(f[0].is_finite() && f[1].is_finite());
    assert!(f[last * 2].is_nan() && f[last * 2 + 1].is_nan());
    let first_nan = (0..ftle::BLOB_FRAMES).find(|&k| f[k * 2].is_nan()).unwrap();
    assert!((first_nan..ftle::BLOB_FRAMES).all(|k| f[k * 2].is_nan() && f[k * 2 + 1].is_nan()));
    // 箱を出る前のコマは正しい位置（2eᵗ < 3）
    for k in 0..first_nan {
        let t = k as f64 / last as f64;
        assert!((f[k * 2] as f64 - 2.0 * t.exp()).abs() < 1e-3, "{k}: {}", f[k * 2]);
    }
    // 箱に着く（t ≈ 0.405）まで見える: t = 0.4（コマ 24）は有限、t = 0.41667（コマ 25）は NaN。flow_blobs と同じ
    assert_eq!(first_nan, 25);
    let b = ftle::flow_blobs(&FlowSystem { rhs: &p, dims: 2 }, &[[2.0, 0.0]], 0.0, 1.0, 3.0, false);
    assert_eq!((0..ftle::BLOB_FRAMES).find(|&k| b[k * 2].is_nan()), Some(25));
    // 状態の順が（縦, 横）でも、返す位置は表示の座標
    let p = rhs(&["-y", "x"], &["y", "x"]); // 状態 (y, x): y' = −y, x' = x
    let f = ftle::flow_frames(&FlowSystem { rhs: &p, dims: 2 }, &[[0.5, 0.5]], 0.0, 1.0, 1e9, true);
    let e = std::f32::consts::E;
    assert!((f[last * 2] - 0.5 * e).abs() < 1e-4 && (f[last * 2 + 1] - 0.5 / e).abs() < 1e-4, "{:?}", &f[last * 2..]);
}

/// 8 × 8 に分けた升の点の数の、標準偏差 ÷ 平均（表示範囲の外・NaN の点は数えない）
fn cell_spread(f: &[f32], n: usize, k: usize, rect: [f64; 4]) -> f64 {
    let mut cells = [0usize; 64];
    for i in 0..n {
        let (x, y) = (f[(k * n + i) * 2] as f64, f[(k * n + i) * 2 + 1] as f64);
        let (u, v) = ((x - rect[0]) / (rect[1] - rect[0]), (y - rect[2]) / (rect[3] - rect[2]));
        if (0.0..1.0).contains(&u) && (0.0..1.0).contains(&v) {
            cells[(v * 8.0) as usize * 8 + (u * 8.0) as usize] += 1;
        }
    }
    let mean = cells.iter().sum::<usize>() as f64 / 64.0;
    let var = cells.iter().map(|&c| (c as f64 - mean).powi(2)).sum::<f64>() / 64.0;
    var.sqrt() / mean
}

#[test]
fn sheet_stays_even_in_an_area_preserving_flow() {
    // ダブルジャイア（サンプルの式。発散 0）: 全部のコマで NaN が無く、点は表示範囲の中、混み具合は一様のまま
    let rect = [-1.0, 1.0, -1.0, 1.0];
    let (pts, f) = frames_of(&["-0.1 pi sin(pi x) cos(pi y)", "0.1 pi cos(pi x) sin(pi y)"], rect, 1024, 15.0, 8.0);
    let n = pts.len();
    assert!(f.iter().all(|v| v.is_finite()));
    for c in f.chunks(2) {
        assert!(c[0] as f64 > rect[0] - 1e-6 && (c[0] as f64) < rect[1] + 1e-6 && c[1] as f64 > rect[2] - 1e-6 && (c[1] as f64) < rect[3] + 1e-6, "{c:?}");
    }
    let s = cell_spread(&f, n, ftle::BLOB_FRAMES - 1, rect);
    eprintln!("ダブルジャイア: 升のばらつき {s:.3}");
    assert!(s < 0.5, "{s}");
    // 減衰のある振り子: 点が集まる
    let rect = [-10.0, 10.0, -6.0, 6.0];
    let (pts, f) = frames_of(&["y", "-sin(x)-0.5y"], rect, 1024, 10.0, 80.0);
    let s = cell_spread(&f, pts.len(), ftle::BLOB_FRAMES - 1, rect);
    eprintln!("振り子: 升のばらつき {s:.3}");
    assert!(s > 1.5, "{s}");
}

#[test]
#[cfg_attr(debug_assertions, ignore)]
#[cfg_attr(not(feature = "timing"), ignore = "時間を測るテスト。区切りで cargo test --release --features timing")]
fn flow_frames_is_fast() {
    // 時間で動くダブルジャイア（ε = 0.25）・T = 15・4,095 点: flow_frames が 0.25 秒以内で、flow_blobs の半分以下
    let p = gyre("0.25");
    let sys = FlowSystem { rhs: &p, dims: 2 };
    let (pts, nx, ny) = ftle::sheet_points([0.0, 2.0, 0.0, 1.0], 4096);
    assert_eq!((nx, ny, pts.len()), (91, 45, 4095));
    let best = |f: &dyn Fn() -> Vec<f32>| (0..3).map(|_| { let s = Instant::now(); std::hint::black_box(f()); s.elapsed().as_secs_f64() }).fold(f64::MAX, f64::min);
    let a = best(&|| ftle::flow_frames(&sys, &pts, 0.0, 15.0, 16.0, false));
    let b = best(&|| ftle::flow_blobs(&sys, &pts, 0.0, 15.0, 16.0, false));
    eprintln!("flow_frames {a:.3} 秒・flow_blobs {b:.3} 秒");
    assert!(a < 0.25, "{a:.3} 秒");
    assert!(a < 0.5 * b, "{a:.3} 秒・{b:.3} 秒");
}

/// FNV-1a（点の位置の指紋）
fn fingerprint(v: &[f32]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for x in v {
        for b in x.to_bits().to_le_bytes() {
            h ^= b as u64;
            h = h.wrapping_mul(0x100000001b3);
        }
    }
    h
}

fn plot_sheet(src: &str, dom: [f64; 6], dir: u32, blobs: bool, centers: &str, sheet: u32, flags: u32) -> graph_core::MeshResult {
    graph_core::definitions("");
    graph_core::flow_style(2, 10.0, 0.0, "", 800, 600);
    graph_core::ftle_style(dir, blobs, centers, sheet);
    graph_core::plot(
        src, &dom, 40, 24, "t", &[0.0, 10.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0,
        false, true, 1, false, flags,
    )
    .unwrap_or_else(|_| panic!("{src} が描けない"))
}

#[test]
fn sheet_in_plot() {
    let saddle = "(y, x - x^3)";
    let sq2 = [-2.0, 2.0, -2.0, 2.0, -1.0, 1.0];
    // 一面に: 点の数だけの組と、61 コマの位置。説明の文
    let mut m = plot_sheet(saddle, sq2, 1, true, "", 1024, 0);
    let class = m.take_raster_blob_class();
    assert_eq!(class.len(), 32 * 32);
    assert_eq!(m.take_raster_blobs().len(), ftle::BLOB_FRAMES * 1024 * 2);
    assert!(m.kind().contains("。点 1,024 個を一面に並べ、初めの位置で白と橙の市松に塗って前へ流す）"), "{}", m.kind());
    assert!(!m.kind().contains("かたまり"), "{}", m.kind());
    // 動かしている間は行・列とも 1 つおき（32 × 32 → 16 × 16）。点と組は、止めた後の格子の偶数番目の行・列と同じ
    let full = plot_sheet(saddle, sq2, 1, true, "", 1024, 0).take_raster_blobs();
    let mut m = plot_sheet(saddle, sq2, 1, true, "", 1024, 1);
    let thin_class = m.take_raster_blob_class();
    let thin = m.take_raster_blobs();
    assert_eq!(thin_class.len(), 16 * 16);
    assert_eq!(thin.len(), ftle::BLOB_FRAMES * 256 * 2);
    assert!(m.kind().contains("。点 256 個を一面に並べ"), "{}", m.kind());
    let kept: Vec<usize> = (0..1024).filter(|k| (k % 32) % 2 == 0 && (k / 32) % 2 == 0).collect();
    assert_eq!(thin_class, kept.iter().map(|&k| class[k]).collect::<Vec<u8>>());
    for (t, &k) in kept.iter().enumerate() {
        // コマ 0（初めの位置）は同じ点
        assert_eq!(thin[t * 2].to_bits(), full[k * 2].to_bits());
        assert_eq!(thin[t * 2 + 1].to_bits(), full[k * 2 + 1].to_bits());
    }
    // 後ろ向きだけなら過去へ。画面の目安より大きい・小さい数は収める
    let mut m = plot_sheet(saddle, sq2, 2, true, "", 100_000, 0);
    assert!(m.kind().contains("。点 4,096 個を一面に並べ、初めの位置で白と橙の市松に塗って過去へ流す）"), "{}", m.kind());
    assert_eq!(m.take_raster_blob_class().len(), 4096);
    let mut m = plot_sheet(saddle, sq2, 1, true, "", 10, 0);
    assert_eq!(m.take_raster_blob_class().len(), 64);
    // 点のかたまりのチェックが外れていれば、置き方によらず何も作らない
    let mut m = plot_sheet(saddle, sq2, 1, false, "", 1024, 0);
    assert!(m.take_raster_blobs().is_empty() && m.take_raster_blob_class().is_empty());
    assert!(!m.kind().contains("一面") && !m.kind().contains("かたまり"), "{}", m.kind());
    // 置き方を変えても FTLE の画像は 1 ビットも変わらない
    let a = plot_sheet(saddle, sq2, 3, true, "", 1024, 0).take_raster();
    let b = plot_sheet(saddle, sq2, 3, true, "", 0, 0).take_raster();
    assert_eq!(bits(&a), bits(&b));
    // かたまり 2 つ（sheet = 0）の位置は、B9 の前とビット単位で同じ（直す前に取った指紋）。組は空
    let gyre_src = "(-0.1 pi sin(pi x) cos(pi y), 0.1 pi cos(pi x) sin(pi y))";
    let sq1 = [-1.0, 1.0, -1.0, 1.0, -1.0, 1.0];
    let cases: [(&str, [f64; 6], u32, &str, u32, u64); 8] = [
        (saddle, sq2, 3, "", 0, 0xb11bf233a65677c8),
        (saddle, sq2, 3, "", 1, 0x3464aa51e2cbdf12),
        (gyre_src, sq1, 1, "", 0, 0x8289eefdec1f7e8b),
        (gyre_src, sq1, 1, "", 1, 0x19829968f5f0d321),
        (gyre_src, sq1, 2, "(0.3, 0.2), (-0.5, 0.5)", 0, 0x9d30ef3b2762e47c),
        (gyre_src, sq1, 2, "(0.3, 0.2), (-0.5, 0.5)", 1, 0x9d30ef3b2762e47c),
        ("x'=y, y'=-sin(x)-0.5y", [-10.0, 10.0, -6.0, 6.0, -1.0, 1.0], 1, "", 0, 0x28a00eadbdec5617),
        ("x'=y, y'=-sin(x)-0.5y", [-10.0, 10.0, -6.0, 6.0, -1.0, 1.0], 1, "", 1, 0x34f143c2d194fcc3),
    ];
    for (src, dom, dir, centers, flags, want) in cases {
        let mut m = plot_sheet(src, dom, dir, true, centers, 0, flags);
        let b = m.take_raster_blobs();
        assert_eq!(b.len(), 77348, "{src}");
        assert_eq!(fingerprint(&b), want, "{src}（flags {flags}）");
        assert!(m.take_raster_blob_class().is_empty());
        assert!(m.kind().contains("点のかたまり 2 つ"), "{}", m.kind());
    }
}

// ---- B8: 画素ごとの計算を速くする（帯に分けて求める・操作中の使い回し・安定を確かめて早く止める・境目だけ細かく） ----

use graph_core::basin::{BasinPlan, PixelEnd};
use graph_core::lic;
use std::ops::Range;

/// 行の切れ目 `cuts`（昇順。0 と h は含めない）で 0..h を帯に分ける
fn bands(h: usize, cuts: &[usize]) -> Vec<Range<usize>> {
    let mut v = Vec::new();
    let mut a = 0;
    for &c in cuts.iter().chain(std::iter::once(&h)) {
        v.push(a..c);
        a = c;
    }
    v
}

fn bits(v: &[f32]) -> Vec<u32> {
    v.iter().map(|x| x.to_bits()).collect()
}

#[test]
fn basin_strips_match_whole() {
    // 帯の数 1〜4（1 行だけの帯・4 の倍数でない境を含む）で求めてつないだ答えが、分けない答えと全部の画素で同じ（番号・時間・行き先まで）。
    // 計画と帯の答えは、Worker の間の受け渡しと同じく数の配列を通す
    let pendulum = system(&["y", "-sin(x) - 0.5 y"], &["x", "y"]);
    let duffing = system(&["y", "x - x^3 - 0.3 y"], &["x", "y"]);
    let cases: Vec<(&str, &[Program], [f64; 4], usize, usize, Option<Vec<[f64; 2]>>, bool)> = vec![
        ("振り子", &pendulum, [-10.0, 10.0, -6.0, 6.0], 120, 72, None, false),
        ("ダフィング", &duffing, [-10.0, 10.0, -6.0, 6.0], 128, 77, None, false),
        ("二重井戸", &duffing, [-3.0, 3.0, -3.0, 3.0], 101, 97, None, false),
        ("二重井戸（リスト）", &duffing, [-3.0, 3.0, -3.0, 3.0], 90, 83, Some(vec![[1.0, 0.0], [-1.0, 0.0]]), false),
        ("二重井戸（状態の順が縦, 横）", &duffing, [-3.0, 3.0, -2.0, 2.0], 75, 50, None, true),
    ];
    for (name, rhs, rect, w, h, targets, swap) in cases {
        let sys = FlowSystem { rhs, dims: 2 };
        let opt = BasinOptions { t0: 0.0, time: 30.0, limit: 80.0, swap, targets };
        let plan = basin::basin_plan(&sys, rect, w, h, &opt);
        let plan = BasinPlan::decode(&plan.encode()).expect("計画が読める");
        let whole = basin::basin_rows(&sys, &plan, 0..h);
        let reference = basin::basin_finish(&plan, &whole);
        assert_eq!(bits(&reference.raster.data), bits(&basin::basin(&sys, rect, w, h, &opt).raster.data), "{name}: basin と同じ");
        let mut crossing = 0;
        for cuts in [vec![], vec![h / 2], vec![1, h / 3 + 1, h / 3 + 2], vec![5, 17, h - 1]] {
            let mut parts: Vec<PixelEnd> = Vec::new();
            for r in bands(h, &cuts) {
                let mut enc = Vec::new();
                for e in basin::basin_rows(&sys, &plan, r) {
                    e.encode(&mut enc);
                }
                parts.extend(enc.chunks_exact(PixelEnd::WIDTH).map(|c| PixelEnd::decode(c).expect("答えが読める")));
            }
            assert!(parts == whole, "{name} {cuts:?}: 帯の答えが違う");
            let res = basin::basin_finish(&plan, &parts);
            assert_eq!(bits(&res.raster.data), bits(&reference.raster.data), "{name} {cuts:?}");
            assert_eq!(res.dests, reference.dests, "{name} {cuts:?}");
            assert_eq!(res.dest_of, reference.dest_of, "{name} {cuts:?}");
            // 帯の境の上下で番号が違う画素（帯の境が縞の境目にかかっている所）
            for &c in &cuts {
                crossing += (0..w).filter(|&i| reference.dest_of[(c - 1) * w + i] != reference.dest_of[c * w + i]).count();
            }
        }
        eprintln!("{name}: 行き先 {}・帯の境で番号が変わる画素 {crossing}", reference.dests.len());
        assert!(crossing > 0, "{name}: 帯の境が縞の境目にかからない");
    }
}

#[test]
fn ftle_and_lic_strips_match_whole() {
    // FTLE（時間に依るダブルジャイア。前と後ろ）: 帯ごとに求めてつなぐと、分けない値とビット単位で同じ
    let p = gyre("0.25");
    let sys = FlowSystem { rhs: &p, dims: 2 };
    let (w, h, rect) = (64, 37, [0.0, 2.0, 0.0, 1.0]);
    for t in [15.0, -15.0] {
        let whole = ftle::ftle(&sys, rect, w, h, 0.0, t, 100.0, false);
        for cuts in [vec![h / 2], vec![1, 12, 36]] {
            let parts: Vec<f32> = bands(h, &cuts).into_iter().flat_map(|r| ftle::ftle_rows(&sys, rect, w, h, r, 0.0, t, 100.0, false)).collect();
            assert_eq!(bits(&parts), bits(&whole), "T = {t} {cuts:?}");
        }
    }
    // LIC（振り子の場。余白 15 画素より細い帯を含む）: 濃さと |F| が同じ
    let f = rhs(&["y", "-sin(x) - 0.2 y"], &["x", "y"]);
    let (w, h, rect, length) = (90, 61, [-4.0, 4.0, -3.0, 3.0], 20);
    let pad = lic::pad_for(length);
    let full = lic::sample_field(&f, rect, w, h, 0.0, pad);
    let whole = lic::lic(&full, length);
    let whole_mag: Vec<f32> = (0..w * h).map(|k| full.magnitude(k % w, k / w)).collect();
    for cuts in [vec![30], vec![1, 7, 8, 60]] {
        let (mut v, mut m) = (Vec::new(), Vec::new());
        for r in bands(h, &cuts) {
            let g = lic::sample_field_rows(&f, rect, w, h, 0.0, pad, r.clone());
            assert_eq!(g.image_rows(), r);
            v.extend(lic::lic(&g, length));
            for j in r {
                m.extend((0..w).map(|i| g.magnitude(i, j)));
            }
        }
        assert_eq!(bits(&v), bits(&whole), "{cuts:?}");
        assert_eq!(bits(&m), bits(&whole_mag), "{cuts:?}");
    }
}

/// 2D 表示で描く（範囲 `dom`。媒介変数 t は 0〜10）
fn plot_2d(src: &str, dom: &[f64; 6], flags: u32) -> graph_core::MeshResult {
    graph_core::plot(
        src, dom, 40, 24, "t", &[0.0, 10.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0,
        false, true, 1, false, flags,
    )
    .unwrap_or_else(|_| panic!("{src} が描けない"))
}

#[test]
fn plot_strips_match_whole() {
    // 画面の Worker と同じ呼び方（計画 → 帯の行 → 仕上げ）で描いた結果が、ふつうの plot と同じ: 画像（ビット単位）・説明の文・
    // 番号ごとの説明・行き先の印・点のかたまり・矢印や解曲線。止まっているとき・動かしている間の両方。
    // FTLE は「一面に」（B9。最後の要素が点の数の目安）の点の位置と市松の組も
    type Case = (&'static str, [f64; 6], u32, f64, f64, &'static str, (u32, u32), u32);
    let cases: [Case; 7] = [
        ("x'=y, y'=-sin(x)-0.5y", [-10.0, 10.0, -6.0, 6.0, -1.0, 1.0], 3, 30.0, 0.0, "", (800, 600), 0),
        ("x'=y, y'=x-x^3-0.3y", [-3.0, 3.0, -3.0, 3.0, -1.0, 1.0], 3, 30.0, 0.0, "(1, 0), (-1, 0)", (600, 600), 0),
        ("(-0.1 pi sin(pi x) cos(pi y), 0.1 pi cos(pi x) sin(pi y))", [-1.0, 1.0, -1.0, 1.0, -1.0, 1.0], 2, 5.0, 0.0, "", (300, 300), 0),
        ("x'=y, y'=-x-0.2y+0.3 cos(t)", [-2.0, 2.0, -1.0, 1.0, -1.0, 1.0], 2, 3.0, 0.0, "", (300, 200), 0),
        ("(y, -sin(x) - 0.2y)", [-5.0, 5.0, -3.0, 3.0, -1.0, 1.0], 1, 1.0, 20.0, "", (800, 600), 0),
        ("(-0.1 pi sin(pi x) cos(pi y), 0.1 pi cos(pi x) sin(pi y))", [-1.0, 1.0, -1.0, 1.0, -1.0, 1.0], 2, 5.0, 0.0, "", (300, 300), 1024),
        ("x'=y, y'=-x-0.2y+0.3 cos(t)", [-2.0, 2.0, -1.0, 1.0, -1.0, 1.0], 2, 3.0, 0.0, "", (300, 200), 300),
    ];
    for (src, dom, kind, time, length, targets, px, sheet) in cases {
        let style = || {
            graph_core::definitions("");
            graph_core::flow_style(kind, time, length, targets, px.0, px.1);
            if kind == 2 {
                graph_core::ftle_style(3, true, "", sheet);
            }
        };
        for flags in [0, 1] {
            style();
            let mut whole = plot_2d(src, &dom, flags);
            style();
            graph_core::raster_mode_plan(Vec::new());
            plot_2d(src, &dom, flags);
            let plan = graph_core::take_raster_out();
            assert!(plan.len() >= 4 && plan[0] == kind as f64, "{src}: 計画 {:?}", &plan[..plan.len().min(4)]);
            let (w, h, width) = (plan[1] as usize, plan[2] as usize, plan[3] as usize);
            let mut parts = Vec::new();
            for r in bands(h, &[3, h / 2, h / 2 + 1]) {
                style();
                graph_core::raster_mode_rows(r.start as u32, r.end as u32, plan.clone());
                plot_2d(src, &dom, flags);
                let p = graph_core::take_raster_out();
                assert_eq!(p.len(), w * r.len() * width, "{src} {r:?}");
                parts.extend(p);
            }
            style();
            graph_core::raster_mode_given(plan.clone(), parts);
            let mut split = plot_2d(src, &dom, flags);
            assert_eq!(split.raster_info(), whole.raster_info(), "{src}");
            assert_eq!(bits(&split.take_raster()), bits(&whole.take_raster()), "{src}");
            assert_eq!(split.kind(), whole.kind(), "{src}");
            assert_eq!(split.raster_labels(), whole.raster_labels(), "{src}");
            assert_eq!(bits(&split.take_marks()), bits(&whole.take_marks()), "{src}");
            assert_eq!(bits(&split.take_raster_blobs()), bits(&whole.take_raster_blobs()), "{src}");
            let class = whole.take_raster_blob_class();
            assert_eq!(split.take_raster_blob_class(), class, "{src}");
            assert_eq!(class.is_empty(), sheet == 0, "{src}");
            assert_eq!(bits(&split.take_positions()), bits(&whole.take_positions()), "{src}");
            eprintln!("{src}（flags {flags}）: {} × {h}・{}", w, whole.kind());
        }
    }
    // 流れの絵を作らない式・3D 表示: 計画は空（画面はふつうに計算する）。次の plot に段階が残らない
    graph_core::definitions("");
    graph_core::flow_style(3, 30.0, 0.0, "", 800, 600);
    graph_core::raster_mode_plan(Vec::new());
    plot_2d("y = x^2", &[-1.0, 1.0, -1.0, 1.0, -1.0, 1.0], 0);
    assert!(graph_core::take_raster_out().is_empty());
    graph_core::definitions("");
    graph_core::flow_style(3, 30.0, 0.0, "", 800, 600);
    let m = plot_2d("x'=y, y'=-sin(x)-0.5y", &[-10.0, 10.0, -6.0, 6.0, -1.0, 1.0], 0);
    assert!(!m.raster_info().is_empty(), "ふつうの plot に戻っている");
}

#[test]
fn settling_never_stops_at_the_saddle() {
    // 1 段目で早く止める判定（B8 の 4）: ダフィング x″ = x − x³ − 0.25x′ の鞍点 (0, 0) に入ってくる線（安定多様体。固有値
    // λ = (−0.25 − √4.0625)/2 の固有ベクトルの向き）のすぐ近くから出た点は、鞍点のそばをゆっくり通る（右辺が小さい）。
    // そこでは止めず（ヤコビ行列の行列式が負）、止めるのは (±1, 0) の近くだけ
    let rhs = system(&["y", "x - x^3 - 0.25 y"], &["x", "y"]);
    let sys = FlowSystem { rhs: &rhs, dims: 2 };
    let ls = (-0.25 - (0.0625f64 + 4.0).sqrt()) / 2.0;
    let n = (1.0 + ls * ls).sqrt();
    let (ux, uy) = (1.0 / n, ls / n);
    let mut starts = Vec::new();
    for k in 1..=20 {
        let s = 0.05 * k as f64;
        for off in [-1e-6, 0.0, 1e-6, 1e-3] {
            for sign in [1.0, -1.0] {
                starts.push(vec![sign * s * ux - off * uy, sign * s * uy + off * ux]);
            }
        }
    }
    starts.push(vec![1e-4, 0.0]);
    starts.push(vec![0.0, 1e-4]);
    let eps2 = 1e-2 * 4.0f64.hypot(4.0); // [−2, 2]² の ε₂
    let ends = basin::flow_until_settled(&sys, &starts, FlowOptions::new(0.0, 40.0, 100.0), eps2);
    let mut settled = 0;
    for (s, (e, p)) in starts.iter().zip(&ends) {
        match p {
            Some(p) => {
                settled += 1;
                assert!((p[0].abs() - 1.0).abs() < 1e-6 && p[1].abs() < 1e-6, "{s:?} が {p:?} で止まった");
                assert_eq!(e.stop, Stop::Asked);
                assert!((e.state[0] - p[0]).hypot(e.state[1] - p[1]) <= 2.0 * eps2, "{s:?}: {:?}", e.state);
            }
            None => assert_eq!(e.stop, Stop::Reached, "{s:?}"),
        }
    }
    eprintln!("T = 40: 早く止めた点 {settled} / {}（全部 (±1, 0) の近く）", starts.len());
    assert!(settled > starts.len() / 2);
    // T = 4 では、多様体の上（とそのすぐ近く）から出た点は、まだ鞍点のそばをゆっくり通っている（右辺が ε₂ より小さく、何度も調べられる）。
    // そこでは止めない
    let ends = basin::flow_until_settled(&sys, &starts, FlowOptions::new(0.0, 4.0, 100.0), eps2);
    let mut lingering = 0;
    for (s, (e, p)) in starts.iter().zip(&ends) {
        let near = e.state[0].hypot(e.state[1]) < 0.05;
        lingering += near as usize;
        if near {
            assert!(p.is_none() && e.stop == Stop::Reached, "{s:?}: 鞍点のそばで止めた {:?}", e.state);
        }
    }
    eprintln!("T = 4: 鞍点のそばにいて止めなかった点 {lingering}");
    assert!(lingering >= 30, "{lingering}");
    // 自動の行き先にも鞍点は出ない（安定多様体を細かく横切る [−0.3, 0.3]² の吸引域）
    let b = basin_of(&rhs, [-0.3, 0.3, -0.3, 0.3], 96, 40.0, None);
    assert_eq!(b.dests.len(), 2);
    for d in &b.dests {
        assert!((d.center[0].abs() - 1.0).abs() < 1e-3 && d.center[1].abs() < 1e-3, "行き先 {:?}", d.center);
    }
}

#[test]
#[cfg_attr(debug_assertions, ignore)]
fn basin_levels_agree_with_one_by_one() {
    // 4 → 2 → 1 の間隔で写す（B8 の 5）・1 段目で早く止める（B8 の 4）を入れても、1 点ずつ流した答え（止めずに T まで。
    // B1 のとおり 1 点ずつの ode::solve とビット単位で同じ）との行き先の一致が、振り子 400 × 240・ダフィング 512 × 307 で 99.9 % 以上
    let cases = [
        ("振り子", system(&["y", "-sin(x) - 0.5 y"], &["x", "y"]), 400, 240, true),
        ("ダフィング", system(&["y", "x - x^3 - 0.3 y"], &["x", "y"]), 512, 307, false),
    ];
    for (name, rhs, w, h, pendulum) in cases {
        let rect = [-10.0, 10.0, -6.0, 6.0];
        let sys = FlowSystem { rhs: &rhs, dims: 2 };
        let opt = BasinOptions { t0: 0.0, time: 30.0, limit: 80.0, swap: false, targets: None };
        let b = basin::basin(&sys, rect, w, h, &opt);
        let (xs, ys) = b.raster.centers();
        let starts: Vec<Vec<f64>> = xs.iter().zip(&ys).map(|(&x, &y)| vec![x, y]).collect();
        let ends = flow_batch(&sys, &starts, FlowOptions::new(0.0, 30.0, 80.0), &mut |_, _, _, _| false);
        let class = |p: [f64; 2]| if pendulum { (p[0] / std::f64::consts::TAU).round() as i64 } else { p[0].signum() as i64 };
        let same = (0..starts.len())
            .filter(|&i| {
                let k = b.dest_of[i];
                k >= 0 && class(b.dests[k as usize].center) == class([ends[i].state[0], ends[i].state[1]])
            })
            .count();
        let ratio = same as f64 / starts.len() as f64;
        eprintln!("{name} {w} × {h}: 1 点ずつとの一致 {ratio:.5}・行き先 {}", b.dests.len());
        assert!(ratio >= 0.999, "{name}: {ratio}");
    }
}

#[test]
fn basin_plan_reuse_while_dragging() {
    // 傾いた二重井戸 x″ = x − x³ + a − 0.3x′: a = 0 の計画の行き先 (±1, 0) を、a = 0.1 の平衡点（x − x³ + 0.1 = 0 の両端の根）へ直して使い回す
    let make = |a: f64| system(&["y", &format!("x - x^3 + {a} - 0.3 y")], &["x", "y"]);
    let (rect, w, h) = ([-3.0, 3.0, -3.0, 3.0], 100, 100);
    let opt = BasinOptions { t0: 0.0, time: 30.0, limit: 24.0, swap: false, targets: None };
    let r0 = make(0.0);
    let prev = basin::basin_plan(&FlowSystem { rhs: &r0, dims: 2 }, rect, w, h, &opt);
    assert_eq!(prev.dests.len(), 2);
    let r1 = make(0.1);
    let sys = FlowSystem { rhs: &r1, dims: 2 };
    let reused = basin::basin_plan_reuse(&sys, &prev, rect, w, h, &opt).expect("使い回せる");
    for d in &reused.dests {
        let x = d.center[0];
        assert!((x - x.powi(3) + 0.1).abs() < 1e-9 && d.center[1].abs() < 1e-9 && x.abs() > 0.9, "{:?}", d.center);
    }
    assert_eq!(reused.cloud.len(), prev.cloud.len());
    // 使い回した計画の吸引域と、1 段目からやり直した吸引域が、ほぼ同じ（行き先を中心の x の符号でそろえて 99.9 % 以上）
    let a = basin::basin_finish(&reused, &basin::basin_rows(&sys, &reused, 0..h));
    let fresh = basin::basin(&sys, rect, w, h, &opt);
    let side = |r: &basin::BasinResult, i: usize| {
        let k = r.dest_of[i];
        if k < 0 { 0 } else { r.dests[k as usize].center[0].signum() as i32 }
    };
    let same = (0..w * h).filter(|&i| side(&a, i) == side(&fresh, i)).count();
    eprintln!("使い回しとやり直しの一致 {same} / {}", w * h);
    assert!(same as f64 >= 0.999 * (w * h) as f64, "{same}");
    // 使い回せない: 平衡点が消える（a = 0.5 では x − x³ + 0.5 = 0 の根が 1 つ）・表示範囲が違う・時間に依る式・輪（ファン・デル・ポール）
    let r2 = make(0.5);
    assert!(basin::basin_plan_reuse(&FlowSystem { rhs: &r2, dims: 2 }, &prev, rect, w, h, &opt).is_none());
    assert!(basin::basin_plan_reuse(&sys, &prev, [-3.0, 3.0, -2.0, 2.0], w, h, &opt).is_none());
    let rt = system(&["y", "x - x^3 - 0.3 y + 0.1 cos(t)"], &["x", "y"]);
    assert!(basin::basin_plan_reuse(&FlowSystem { rhs: &rt, dims: 2 }, &prev, rect, w, h, &opt).is_none());
    let vdp = system(&["y", "(1 - x^2) y - x"], &["x", "y"]);
    let cyc = basin::basin_plan(&FlowSystem { rhs: &vdp, dims: 2 }, rect, w, h, &opt);
    assert!(basin::basin_plan_reuse(&FlowSystem { rhs: &vdp, dims: 2 }, &cyc, rect, w, h, &opt).is_none());
}

#[test]
#[cfg_attr(debug_assertions, ignore)]
#[cfg_attr(not(feature = "timing"), ignore = "時間を測るテスト。区切りで cargo test --release --features timing")]
fn basin_duffing_512_is_fast() {
    // B8 の表の 1 行目: ダフィング x″ = x − x³ − 0.3x′（[−10, 10] × [−6, 6]・512 × 307・T = 30）。B8 の前は 1 つのスレッドで 2.1 秒。
    // 画面の 4 つの Worker と同じ分け方（帯 28 行）で、4 つのスレッドで並べると 0.7 秒以内。答えは分けないときと同じ
    let src = ["y", "x - x^3 - 0.3 y"];
    let rhs = system(&src, &["x", "y"]);
    let sys = FlowSystem { rhs: &rhs, dims: 2 };
    let (rect, w, h) = ([-10.0, 10.0, -6.0, 6.0], 512, 307);
    let opt = BasinOptions { t0: 0.0, time: 30.0, limit: 80.0, swap: false, targets: None };
    let (mut one, mut four) = (f64::INFINITY, f64::INFINITY);
    let mut whole = None;
    for _ in 0..3 {
        let t = Instant::now();
        whole = Some(basin::basin(&sys, rect, w, h, &opt));
        one = one.min(t.elapsed().as_secs_f64());
    }
    let whole = whole.unwrap();
    // 画面（plotClient.ts の stripRows）と同じ帯の行の数（6 万画素以上なので、Worker 1 つに 3 帯ほど）
    let rows = (h.div_ceil(3 * 4).div_ceil(4) * 4).clamp(8, 64);
    let parts: Vec<Range<usize>> = (0..h).step_by(rows).map(|a| a..(a + rows).min(h)).collect();
    for _ in 0..3 {
        let t = Instant::now();
        let plan = basin::basin_plan(&sys, rect, w, h, &opt);
        let next = std::sync::atomic::AtomicUsize::new(0);
        let got = std::sync::Mutex::new(vec![Vec::new(); parts.len()]);
        std::thread::scope(|s| {
            for _ in 0..4 {
                s.spawn(|| {
                    // 式は Worker ごとに読む（画面と同じ）
                    let rhs = system(&src, &["x", "y"]);
                    let sys = FlowSystem { rhs: &rhs, dims: 2 };
                    loop {
                        let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        if k >= parts.len() {
                            break;
                        }
                        let e = basin::basin_rows(&sys, &plan, parts[k].clone());
                        got.lock().unwrap()[k] = e;
                    }
                });
            }
        });
        let ends: Vec<PixelEnd> = got.into_inner().unwrap().into_iter().flatten().collect();
        let res = basin::basin_finish(&plan, &ends);
        four = four.min(t.elapsed().as_secs_f64());
        assert_eq!(bits(&res.raster.data), bits(&whole.raster.data));
    }
    eprintln!("ダフィング 512 × 307: 1 つのスレッド {one:.3} 秒・帯 {rows} 行を 4 つのスレッドで {four:.3} 秒");
    assert!(four < 0.7, "{four:.3} 秒");
}
