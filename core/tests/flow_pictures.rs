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
    let ends = flow_batch(&sys, starts, opt, &mut |_, _, _| false);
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
    let ends = flow_batch(&FlowSystem { rhs: &rhs, dims: 2 }, &starts, FlowOptions::new(0.0, 2.0, 1e6), &mut |_, _, _| false);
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
    let alone = flow_batch(&FlowSystem { rhs: &rhs, dims: 2 }, &starts[3..4], FlowOptions::new(0.0, 2.0, 1e6), &mut |_, _, _| false);
    assert_eq!(alone[0], ends[3]);
}

#[test]
fn caller_stop_and_undefined_start() {
    // 回転 x′ = −y, y′ = x。呼び出し側が「y > 0.5」で止める
    let rhs = system(&["-y", "x"], &["x", "y"]);
    let starts = vec![vec![1.0, 0.0], vec![1.0, 0.9], vec![1.0, -0.9]];
    let mut asked = Vec::new();
    let ends = flow_batch(&FlowSystem { rhs: &rhs, dims: 2 }, &starts, FlowOptions::new(0.0, 1.0, 100.0), &mut |i, y, _| {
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
    let ends = flow_batch(&FlowSystem { rhs: &rhs, dims: 2 }, &[vec![0.0, 0.0], vec![1.0, 0.0]], FlowOptions::new(0.0, 1.0, 100.0), &mut |_, _, _| false);
    assert_eq!((ends[0].stop, ends[0].steps), (Stop::NotFinite, 0));
    assert_eq!(ends[1].stop, Stop::Reached);
    assert!((ends[1].state[1] - 2f64.ln()).abs() < 1e-6);
    // t0 = t1 なら動かさない
    let ends = flow_batch(&FlowSystem { rhs: &rhs, dims: 2 }, &[vec![1.0, 2.0]], FlowOptions::new(3.0, 3.0, 100.0), &mut |_, _, _| false);
    assert_eq!((ends[0].state.clone(), ends[0].t, ends[0].stop), (vec![1.0, 2.0], 3.0, Stop::Reached));
}

#[test]
fn step_limit() {
    // 歩数の上限 10 で、長い時間を解く: 全部の点が打ち切り、1 点ずつの ode::solve も打ち切り
    let rhs = system(&["y", "-x"], &["x", "y"]);
    let starts = grid(4, 4, [-1.0, 1.0], [-1.0, 1.0]);
    let opt = FlowOptions { max_steps: 10, ..FlowOptions::new(0.0, 1000.0, 100.0) };
    let ends = flow_batch(&FlowSystem { rhs: &rhs, dims: 2 }, &starts, opt, &mut |_, _, _| false);
    assert!(ends.iter().all(|e| e.stop == Stop::StepLimit && e.steps == 10));
    same_as_one_by_one(&rhs, &starts, opt);
}

#[test]
#[cfg_attr(debug_assertions, ignore)]
fn duffing_256_squared_is_fast() {
    // ダフィング x″ = −0.25x′ + x − x³ の 256² 点を t = 40 まで（1.2 では 1 点ずつ 18 秒。目標 1.5 秒）
    let rhs = system(&["y", "-0.25 y + x - x^3"], &["x", "y"]);
    let starts = grid(256, 256, [-2.0, 2.0], [-2.0, 2.0]);
    let sys = FlowSystem { rhs: &rhs, dims: 2 };
    let mut best = f64::INFINITY;
    let mut ends = Vec::new();
    for _ in 0..3 {
        let t = Instant::now();
        ends = flow_batch(&sys, &starts, FlowOptions::new(0.0, 40.0, 1e3), &mut |_, _, _| false);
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
