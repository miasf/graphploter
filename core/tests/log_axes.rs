//! 2D 表示の対数の軸（文書 25 の FV23b。`core/src/log_axes.rs`）。横は X = log₁₀ x、縦は Y = log₁₀ y。
//! 渡す表示範囲は X, Y の値で、注目する点は本当の値で返る。流すのは
//! `cd core && cargo nextest run --cargo-profile fasttest -E 'binary(log_axes)' < /dev/null`
//!
//! 正解は x = 10^X の置き換えで手計算したもの: y = x^k は両対数で傾き k の直線、y = a·b^x は縦だけの対数で傾き log₁₀ b の直線

#[path = "common/view.rs"]
mod view;

use graph_core::equation::Plot;
use graph_core::{definitions, flat_log, log_axes, mesh, ode_init, plot, poi_spec, view_settings, MeshResult};
use view::Sheet;

const BOTH: [bool; 2] = [true, true];
const X: [bool; 2] = [true, false];
const Y: [bool; 2] = [false, true];
/// 0.01 〜 1000 の両対数
const WIDE: [f64; 4] = [-2.0, 3.0, -2.0, 3.0];

/// 図 1 枚（最後の行を描く）
struct Fig<'a> {
    rows: &'a [&'a str],
    logs: [bool; 2],
    view: [f64; 4],
    params: &'a [(&'a str, f64)],
    /// 媒介変数 t の範囲
    t: [f64; 2],
    poi: bool,
    settings: &'a str,
    ode: &'a str,
    slice: bool,
    mode: u32,
}

impl<'a> Fig<'a> {
    fn new(rows: &'a [&'a str], logs: [bool; 2], view: [f64; 4]) -> Fig<'a> {
        Fig { rows, logs, view, params: &[], t: [0.0, 10.0], poi: false, settings: "", ode: "", slice: false, mode: 0 }
    }

    fn draw(&self) -> MeshResult {
        mesh::set_fixed_timing(true);
        let v = self.view;
        definitions(&self.rows.join("\n"));
        view_settings(self.settings);
        ode_init(self.ode);
        flat_log(self.logs[0], self.logs[1]);
        if self.poi {
            poi_spec("", &v, true);
        }
        let names: Vec<&str> = self.params.iter().map(|p| p.0).collect();
        let values: Vec<f64> = self.params.iter().flat_map(|p| [p.1, 0.0]).collect();
        let src = self.rows.last().unwrap();
        plot(
            src, &[v[0], v[1], v[2], v[3], -6.0, 6.0], 100, 60, "t", &self.t, &names.join(","), &values, "", 3, &[0, 1, 2], &[0.0; 3],
            &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, self.mode, false, true, 1, self.slice, if self.poi { 16 } else { 0 },
        )
        .unwrap_or_else(|_| panic!("{src} が描けない"))
    }
}

fn draw(src: &str, logs: [bool; 2], view: [f64; 4]) -> MeshResult {
    Fig::new(&[src], logs, view).draw()
}

fn xy(v: &[f32]) -> Vec<[f64; 2]> {
    v.chunks_exact(3).filter(|p| p[0].is_finite() && p[1].is_finite()).map(|p| [p[0] as f64, p[1] as f64]).collect()
}

/// 線分（NaN で切る）
fn segments(v: &[f32]) -> Vec<[[f64; 2]; 2]> {
    let ok = |p: &[f32]| p[0].is_finite() && p[1].is_finite();
    let at = |p: &[f32]| [p[0] as f64, p[1] as f64];
    v.chunks_exact(3).zip(v.chunks_exact(3).skip(1)).filter(|(a, b)| ok(a) && ok(b)).map(|(a, b)| [at(a), at(b)]).collect()
}

/// 線の上の点の、線分のまん中も含めたずれの最大（`f` は横から縦）
fn worst(v: &[f32], view: [f64; 4], f: impl Fn(f64) -> f64) -> f64 {
    let inside = |p: &[f64; 2]| p[0] >= view[0] && p[0] <= view[1] && p[1] >= view[2] && p[1] <= view[3];
    let segs = segments(v);
    assert!(!segs.is_empty());
    segs.iter().flat_map(|[a, b]| [*a, [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0], *b]).filter(inside).map(|p| (p[1] - f(p[0])).abs()).fold(0.0, f64::max)
}

/// 線が横に届く範囲（画面の中）
fn reach(v: &[f32], view: [f64; 4]) -> [f64; 2] {
    xy(v).iter().filter(|p| p[1] >= view[2] - 1e-6 && p[1] <= view[3] + 1e-6).fold([f64::INFINITY, f64::NEG_INFINITY], |r, p| [r[0].min(p[0]), r[1].max(p[0])])
}

fn area(m: &MeshResult) -> f64 {
    let (p, i) = (m.positions(), m.indices());
    let at = |k: u32| [p[3 * k as usize] as f64, p[3 * k as usize + 1] as f64];
    i.chunks_exact(3).map(|t| [at(t[0]), at(t[1]), at(t[2])]).map(|[a, b, c]| 0.5 * ((b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])).abs()).sum()
}

const LOST: &str = "対数の軸では、0 以下の所は描けません";
const REFUSED: &str = "対数の軸では描きません";

// ---- y = f(x) ----

#[test]
fn a_power_is_a_straight_line() {
    // y = 3x^{-1.5}: Y = log₁₀ 3 − 1.5 X
    let mut m = draw("y=3x^(-1.5)", BOTH, WIDE);
    let p = m.take_positions();
    assert!(worst(&p, WIDE, |x| 3f64.log10() - 1.5 * x) < 1e-5);
    assert!(m.kind().contains("y = f(x)") && !m.kind().contains(LOST), "{}", m.kind());
    // 端: 0.01 から（Y = 3 になる X = (log₁₀ 3 − 3)/1.5 = −1.68 から）Y = −2 になる X = 1.65 まで
    let r = reach(&p, WIDE);
    assert!((r[0] + 1.682).abs() < 0.02 && (r[1] - 1.651).abs() < 0.02, "{r:?}");
}

#[test]
fn an_exponential_is_straight_with_only_the_vertical_axis() {
    let v = [0.0, 20.0, -3.0, 3.0];
    let mut m = draw("y=5*2^(-x)", Y, v);
    assert!(worst(&m.take_positions(), v, |x| 5f64.log10() - x * 2f64.log10()) < 1e-5);
}

#[test]
fn a_logarithm_is_straight_with_only_the_horizontal_axis() {
    let v = [-3.0, 3.0, -10.0, 10.0];
    let mut m = draw("y=ln(x)", X, v);
    assert!(worst(&m.take_positions(), v, |x| x * std::f64::consts::LN_10) < 1e-3);
}

#[test]
fn a_function_of_y_is_drawn_too() {
    // x = y^2 は Y = X/2
    let mut m = draw("x=y^2", BOTH, WIDE);
    assert!(worst(&m.take_positions(), WIDE, |x| x / 2.0) < 1e-5);
}

#[test]
fn small_wiggles_are_not_missed() {
    // y = 2 + sin(1/x): x = 0.02 の近くで細かく揺れる。極大の間隔は X で 0.05 ほど。線分のまん中まで式の上
    let v = [-1.7, 1.0, -0.5, 1.0];
    let mut m = draw("y=2+sin(1/x)", BOTH, v);
    assert!(worst(&m.take_positions(), v, |x| (2.0 + (10f64.powf(-x)).sin()).log10()) < 2e-3);
}

#[test]
fn values_below_zero_are_not_drawn_and_said() {
    // y = x − 1 は x > 1 だけ
    let mut m = draw("y=x-1", BOTH, WIDE);
    assert!(m.kind().contains(LOST), "{}", m.kind());
    let p = m.take_positions();
    assert!(xy(&p).iter().all(|q| q[0] > 0.0));
    assert!(worst(&p, WIDE, |x| (10f64.powf(x) - 1.0).log10()) < 0.02);
    // 横だけ対数なら、値が負でも描ける
    let m = draw("y=x-1", X, [-2.0, 1.0, -5.0, 5.0]);
    assert!(!m.kind().contains(LOST) && !m.positions().is_empty());
    // どこでも負
    let m = draw("y=-x^2-1", BOTH, WIDE);
    assert!(m.kind().contains(LOST) && xy(&m.positions()).is_empty(), "{}", m.kind());
}

#[test]
fn sliders_and_definitions_work_inside() {
    let mut f = Fig::new(&["f(s)=a s^k", "y=f(2x)"], BOTH, WIDE);
    f.params = &[("a", 0.5), ("k", 1.25)];
    let mut m = f.draw();
    // 0.5·(2x)^{1.25}: Y = log₁₀(0.5·2^{1.25}) + 1.25 X
    assert!(worst(&m.take_positions(), WIDE, |x| 0.25 * 2f64.log10() + 1.25 * x) < 1e-5);
    let used = m.used_params();
    assert!(used.contains('a') && used.contains('k'), "{used}");
}

#[test]
fn a_pole_does_not_join_the_two_sides() {
    // y = 1/(x − 2)²: X = log₁₀ 2 で上へ。横断する線分は無い
    let v = [-1.0, 1.0, -2.0, 4.0];
    let mut m = draw("y=1/(x-2)^2", BOTH, v);
    let p = m.take_positions();
    let at = 2f64.log10();
    assert!(worst(&p, v, |x| -2.0 * (10f64.powf(x) - 2.0).abs().log10()) < 0.02);
    assert!(segments(&p).iter().all(|[a, b]| (a[0] < at) == (b[0] < at) || a[1].min(b[1]) > v[3]));
}

#[test]
fn steps_have_their_open_and_closed_ends() {
    // y = ⌊x⌋（x から 1〜9）: x = 3 で 2 → 3。○ は (3, 2)、● は (3, 3)
    let v = [-0.5, 0.95, -0.2, 1.0];
    let mut m = draw("y=floor(x)", BOTH, v);
    let (open, closed) = (xy(&m.take_holes()), xy(&m.take_marks()));
    let near = |ps: &[[f64; 2]], x: f64, y: f64| ps.iter().any(|p| (p[0] - x.log10()).abs() < 1e-4 && (p[1] - y.log10()).abs() < 1e-4);
    assert!(near(&open, 3.0, 2.0) && near(&closed, 3.0, 3.0), "{open:?} {closed:?}");
    assert!(m.kind().contains(LOST));
}

// ---- 陰関数・領域 ----

#[test]
fn a_circle_is_where_it_should_be() {
    // (x − 5)² + (y − 5)² = 16
    let v = [-0.5, 1.5, -0.5, 1.5];
    let mut m = draw("(x-5)^2+(y-5)^2=16", BOTH, v);
    let p = xy(&m.take_positions());
    assert!(p.len() > 100);
    assert!(p.iter().all(|q| ((10f64.powf(q[0]) - 5.0).hypot(10f64.powf(q[1]) - 5.0) - 4.0).abs() < 0.02));
    // いちばん左は x = 1
    assert!(p.iter().map(|q| q[0]).fold(1.0, f64::min).abs() < 2e-3);
    // GPU の式も 10^X で読む
    assert!(m.gpu2d_glsl().contains("10."), "{}", m.gpu2d_glsl());
}

#[test]
fn a_hyperbola_is_a_line_over_ten_decades() {
    let v = [-5.0, 5.0, -5.0, 5.0];
    let mut m = draw("x y=2", BOTH, v);
    assert!(worst(&m.take_positions(), v, |x| 2f64.log10() - x) < 2e-3);
}

#[test]
fn regions_have_the_right_area_and_edges() {
    // xy < 1 は X + Y < 0: [−1, 1]² の半分 = 2。境目は破線
    let v = [-1.0, 1.0, -1.0, 1.0];
    let mut m = draw("x y<1", BOTH, v);
    assert!((area(&m) - 2.0).abs() < 1e-3, "{}", area(&m));
    assert!(m.take_outline().is_empty());
    assert!(worst(&m.take_outline_dashed(), v, |x| -x) < 1e-3);
    // 1 ≤ x ≤ 10 の帯: 幅 1 × 高さ 2
    let m = draw("1<=x<=10", BOTH, [-1.0, 2.0, -1.0, 1.0]);
    assert!((area(&m) - 2.0).abs() < 1e-3, "{}", area(&m));
}

#[test]
fn small_values_are_not_lost_beside_huge_ones() {
    // xy < c は X + Y < log₁₀ c。±5 の正方形（値は 10⁻¹⁰ 〜 10¹⁰）で、対角線の下の面積
    let v = [-5.0, 5.0, -5.0, 5.0];
    for (src, want) in [("x y<1", 50.0), ("x y<=1", 50.0), ("x y>1", 50.0), ("x y<0.000001", 8.0), ("x y>1000000", 8.0), ("y<x^2", 50.0), ("y/x>100", 32.0)] {
        let m = draw(src, BOTH, v);
        assert!((area(&m) - want).abs() < 0.05, "{src}: {} {}", area(&m), m.kind());
    }
    // 小さい円 (x − 0.002)² + (y − 0.003)² = 10⁻⁶ と、大きい円
    for (src, c, r) in [("(x-0.002)^2+(y-0.003)^2=0.000001", [0.002, 0.003], 0.001), ("(x-5000)^2+(y-9000)^2=16000000", [5000.0, 9000.0], 4000.0)] {
        let p = xy(&draw(src, BOTH, v).positions());
        assert!(p.len() > 50, "{src}");
        assert!(p.iter().all(|q| (((10f64.powf(q[0]) - c[0]).hypot(10f64.powf(q[1]) - c[1])) / r - 1.0).abs() < 0.05), "{src}");
    }
    // 触れるだけの零点・両辺が同時に 0 になる点
    let p = xy(&draw("(x-1)^2=0", BOTH, [-1.0, 1.0, -1.0, 1.0]).positions());
    assert!(!p.is_empty() && p.iter().all(|q| q[0].abs() < 1e-4), "{p:?}");
    let mut m = draw("x-1=(y-1)^2", BOTH, [-0.5, 1.0, -1.0, 0.6]);
    assert!(xy(&m.take_positions()).iter().any(|q| q[0].abs() < 1e-3 && q[1].abs() < 0.05));
}

#[test]
fn sets_of_points_by_conditions_are_regions() {
    // {(x, y) ∣ x < y < 10x}: 両対数で幅 1 の斜めの帯。[0, 2] × [0, 3] に全部入る
    let m = draw("⦃(x,y)∣x<y∧y<10x⦄", BOTH, [0.0, 2.0, 0.0, 3.0]);
    assert!((area(&m) - 2.0).abs() < 5e-3, "{} {}", area(&m), m.kind());
}

#[test]
fn a_curve_cut_by_a_condition_ends_there() {
    let v = [-2.0, 3.0, -2.0, 3.0];
    let mut m = draw("y=x^2,x>=0.1,x<=3", BOTH, v);
    let p = m.take_positions();
    assert!(worst(&p, v, |x| 2.0 * x) < 5e-3);
    let r = reach(&p, v);
    assert!((r[0] + 1.0).abs() < 5e-3 && (r[1] - 3f64.log10()).abs() < 5e-3, "{r:?}");
}

#[test]
fn two_equations_meet_at_a_point() {
    // y = x², xy = 8 → (2, 4)
    let mut m = draw("y=x^2,x y=8", BOTH, WIDE);
    let p = xy(&m.take_positions());
    assert!(!p.is_empty() && p.iter().all(|q| (q[0] - 2f64.log10()).abs() < 1e-5 && (q[1] - 4f64.log10()).abs() < 1e-5), "{p:?} {}", m.kind());
}

#[test]
fn a_colored_function_uses_the_real_values() {
    // z = x y の塗り: 切り口 z = 0 でなく投影。GLSL も 10^X
    let m = draw("z=x y", BOTH, [0.0, 1.0, 0.0, 1.0]);
    assert!(!m.indices().is_empty() && m.kind().contains("値で塗り分け"), "{}", m.kind());
    let c = m.grid_coords();
    let p = m.positions();
    // 格子線用の座標の 3 つ目が値
    let bad = p.chunks_exact(3).zip(c.chunks_exact(3)).filter(|(p, c)| ((p[0] + p[1]) as f64 - (c[2] as f64).log10()).abs() > 1e-3).count();
    assert!(c.is_empty() || bad == 0, "{bad}");
}

// ---- 点・媒介変数 ----

#[test]
fn points_are_moved() {
    let m = draw("(20,0.5)", BOTH, WIDE);
    let p = xy(&m.positions());
    assert!(!p.is_empty() && p.iter().all(|q| (q[0] - 20f64.log10()).abs() < 1e-6 && (q[1] - 0.5f64.log10()).abs() < 1e-6), "{p:?}");
    assert!(!m.kind().contains(LOST));
    // 0 以下の点は描かない
    let m = draw("(0,3)", BOTH, WIDE);
    assert!(xy(&m.positions()).is_empty() && m.kind().contains(LOST), "{}", m.kind());
    // 縦だけなら、横は負でもよい
    let m = draw("(-4,100)", Y, [-10.0, 10.0, -1.0, 3.0]);
    assert!(xy(&m.positions()).iter().all(|q| (q[0] + 4.0).abs() < 1e-6 && (q[1] - 2.0).abs() < 1e-6));
}

#[test]
fn a_list_of_points_drops_only_the_bad_ones() {
    let m = draw("[(1,10),(10,100),(-1,5),(100,1000)]", BOTH, WIDE);
    let mut p = xy(&m.positions());
    p.dedup();
    assert!(m.kind().contains(LOST), "{}", m.kind());
    assert!([[0.0, 1.0], [1.0, 2.0], [2.0, 3.0]].iter().all(|w| p.iter().any(|q| (q[0] - w[0]).abs() < 1e-6 && (q[1] - w[1]).abs() < 1e-6)), "{p:?}");
}

#[test]
fn a_parametric_curve_follows_its_components() {
    // (t, t³), 0 ≤ t ≤ 10: 0 の近くまで直線
    let mut m = draw("(t,t^3)", BOTH, WIDE);
    let p = m.take_positions();
    assert!(worst(&p, WIDE, |x| 3.0 * x) < 1e-4);
    // 無限の点は渡さない
    assert!(p.iter().all(|v| !v.is_infinite()));
    let r = reach(&p, WIDE);
    assert!(r[0] < -0.6 && xy(&p).iter().any(|q| q[1] < -4.0) && (r[1] - 1.0).abs() < 1e-3, "{r:?}");
}

// ---- 本当の値で描いてから写すもの ----

#[test]
fn solutions_of_equations_are_moved() {
    // y′ = −y, y(0) = 100: 縦だけ対数で直線。0 が範囲に入る横のふつうの軸
    let v = [0.0, 10.0, -3.0, 3.0];
    let mut m = draw("y'=-y,y(0)=100", Y, v);
    let p = m.take_positions();
    assert!(worst(&p, v, |x| 2.0 - x / std::f64::consts::LN_10) < 2e-3, "{}", m.kind());
    assert!(!m.kind().contains(LOST) && m.kind().contains("傾きの場は、対数の軸では描きません") && m.kind().starts_with("常微分方程式の解曲線"), "{}", m.kind());
    // 10⁻²⁰ まで縮んでも直線のまま（解くときの誤差の床に埋もれない）
    let v = [0.0, 60.0, -20.0, 1.0];
    let mut m = draw("y'=-y+0x,y(0)=1", Y, v);
    assert!(worst(&m.take_positions(), v, |x| -x / std::f64::consts::LN_10) < 5e-3);
    // y′ = 2y/x, y(1) = 1 → y = x²。小さい側でも曲がらない
    let mut m = draw("y'=2y/x,y(1)=1", BOTH, WIDE);
    let p = m.take_positions();
    assert!(worst(&p, WIDE, |x| 2.0 * x) < 2e-3);
    assert!(reach(&p, WIDE)[0] < -0.98 && !m.kind().contains(LOST));
    // 始まり x = 0 は対数の軸に無いが、描ける所には影響しない: y′ = −y, y(0) = 500
    let mut m = draw("y'=-y,y(0)=500", BOTH, WIDE);
    assert!(!m.kind().contains(LOST), "{}", m.kind());
    assert!(worst(&m.take_positions(), WIDE, |x| 500f64.log10() - 10f64.powf(x) / std::f64::consts::LN_10) < 5e-3);
}

#[test]
fn images_of_sets_are_moved() {
    // {(s, s²) ∣ 1 ≤ s ≤ 100}
    let v = [-1.0, 3.0, -1.0, 5.0];
    let mut m = draw("⦃(s,s^2)∣1<=s∧s<=100⦄", BOTH, v);
    let p = m.take_positions();
    assert!(worst(&p, v, |x| 2.0 * x) < 1e-3, "{}", worst(&p, v, |x| 2.0 * x));
    // 点の列 (n, 1/n)
    let m = draw("⦃(n,1/n)∣n∈ℕ⦄", BOTH, [-0.5, 3.0, -3.0, 0.5]);
    let p = xy(&m.positions());
    assert!(p.len() > 1000 && p.iter().all(|q| (q[0] + q[1]).abs() < 1e-5), "{} {}", p.len(), m.kind());
}

#[test]
fn a_union_with_an_image_keeps_its_area() {
    // {(x, y) ∣ 1<x<10, 1<y<10} ∪ {(s+100, 10) ∣ 0 ≤ s ≤ 900}: 塗りは 1 × 1
    let m = draw("⦃(x,y)∣1<x∧x<10∧1<y∧y<10⦄∪⦃(s+100,10)∣0<=s∧s<=900⦄", BOTH, [-0.5, 3.5, -0.5, 1.5]);
    assert!((area(&m) - 1.0).abs() < 0.02, "{} {}", area(&m), m.kind());
}

#[test]
fn a_limit_keeps_its_open_circle() {
    // lim_{x→1} (x²−1)/(x−1) = 2: ○ は (0, log₁₀ 2)
    let mut m = draw("@lim(x,1) (x^2-1)/(x-1)", BOTH, [-1.0, 1.0, -1.0, 1.5]);
    let holes = xy(&m.take_holes());
    assert!(holes.iter().any(|p| p[0].abs() < 1e-6 && (p[1] - 2f64.log10()).abs() < 1e-6), "{holes:?} {}", m.kind());
}

// ---- 描かないもの ----

#[test]
fn what_has_no_meaning_is_refused_in_words() {
    for src in ["(y,-x)", "(1,2+0x)", "@conformal(z^2)"] {
        let m = draw(src, BOTH, WIDE);
        assert!(m.kind().contains(REFUSED) && m.positions().is_empty(), "{src}: {}", m.kind());
    }
    // 複素数の色分け
    let mut f = Fig::new(&["z=x+i y"], BOTH, WIDE);
    f.mode = 1;
    assert!(f.draw().kind().contains(REFUSED));
    // スライダーの定義はそのまま
    let m = draw("a=3", BOTH, WIDE);
    assert_eq!((m.param_name().as_str(), m.kind().contains(REFUSED)), ("a", false));
}

// ---- 機能の絵 ----

#[test]
fn bars_reach_the_bottom_and_curves_bend() {
    // 当てはめ: べき乗の点に c x^k。曲線は両対数で直線、ずれの線の両端は点と式の上
    let rows = ["P=[(1,3),(10,30),(100,300)]", "f(x)={fit}(P,a x)"];
    let mut m = Fig::new(&rows, BOTH, WIDE).draw();
    assert!(worst(&m.take_positions(), WIDE, |x| x + 3f64.log10()) < 1e-5, "{}", m.kind());
    // ヒストグラム: 棒の底 0 は、画面の下の外まで届く（切れて消えない）
    let m = Fig::new(&["X∼U(1,10)"], BOTH, [-0.5, 1.5, -3.0, 0.5]).draw();
    let mut m = m;
    let (tops, bottoms): (Vec<f64>, Vec<f64>) = {
        let ys: Vec<f64> = fills(&mut m).iter().map(|p| p[1]).collect();
        (ys.iter().copied().filter(|y| *y > -2.0).collect(), ys.iter().copied().filter(|y| *y <= -2.0).collect())
    };
    // 密度 1/9 の棒の上は log₁₀(1/9) = −0.954（端の束は低い）、底は画面の下（−3）より下
    assert!(tops.iter().any(|y| (y + 0.954).abs() < 0.05), "{tops:?}");
    assert!(!bottoms.is_empty() && bottoms.iter().any(|y| *y < -4.0) && bottoms.iter().all(|y| y.is_finite()));
}

/// どの機能の絵も、写した後も層・コマ・値の数がそろっている（`Scene::check`）。▶ のコマの端の絵は、層に入れた絵と同じ
#[test]
fn moving_pictures_keep_their_counts() {
    let dom = mesh::Domain { lo: [-2.0, -3.0, -6.0], hi: [3.0, 3.0, 6.0] };
    let rows: [&[&str]; 6] = [
        &["X_(k)∼U(0,1)", "M=((1)/(30)) @sum(k,1,30) X_(k)"],
        &["X∼N(5,1)"],
        &["S=⦃(x,y)∣(x-3)^2+4(y-2)^2<=1/4⦄", "r(x,y)=(2x,y+1)", "{act}(S,r)"],
        &["{table}(c,12,12)", "c(i,j)=mod(ij,7)"],
        &["P=[(1,2),(2,1),(5,7),(9,3)]", "{hull}(P)"],
        &["P=[(1,3),(10,30),(100,250)]", "f(x)={fit}(P,a x)"],
    ];
    let mut moving = 0;
    for r in rows {
        for k in 0..r.len() {
            let look = Sheet::new(r).read(k).unwrap_or_else(|e| panic!("{}: {e}", r[k]));
            let scene = match look.plot {
                Plot::Scene(s) => Some(*s),
                _ => look.over,
            };
            let Some(mut s) = scene else { continue };
            s.check().unwrap();
            for l in [BOTH, X, Y] {
                let mut t = s.clone();
                log_axes::scene(&mut t, log_axes::Logs(l), dom);
                t.check().unwrap_or_else(|e| panic!("{} {l:?}: {e}", r[k]));
                let bad = t.lines.iter().chain(&t.points).chain(&t.fills).flat_map(|l| &l.points).any(|v| v.is_infinite());
                assert!(!bad, "{} {l:?}", r[k]);
                moving += usize::from(t.frames.as_ref().is_some_and(|f| !f.tracks.is_empty()));
            }
            // どちらもふつうの軸なら、点の場所は変わらない
            let mut t = s.clone();
            log_axes::scene(&mut t, log_axes::Logs([false; 2]), dom);
            assert!(t.points.iter().zip(&s.points).all(|(a, b)| a.points.iter().zip(&b.points).all(|(p, q)| p == q || p.is_nan() && q.is_nan())));
            s.frames = None;
        }
    }
    assert!(moving >= 3, "{moving}");
}

/// 絵の 1 つ目の塗りの頂点
fn fills(m: &mut MeshResult) -> Vec<[f64; 2]> {
    let head = m.scene_head();
    let data = m.take_scene_data();
    let part = &head[head.find("\"fills\":[").expect("塗り")..];
    let number = |key: &str| -> usize {
        let at = part.find(key).unwrap() + key.len();
        part[at..].chars().take_while(char::is_ascii_digit).collect::<String>().parse().unwrap()
    };
    let (at, n) = (number("\"at\":"), number("\"n\":"));
    xy(&data[at..at + n])
}

#[test]
fn the_three_ways_of_scenes_agree_on_where_things_are() {
    // 当てはめのずれの線: 点 (1, 2) と式 f(1) の間。点と式の上の端が、写した所にある
    let rows = ["P=[(1,2),(10,10),(100,200)]", "f(x)={fit}(P,a x)"];
    let mut m = Fig::new(&rows, BOTH, WIDE).draw();
    let data = m.take_scene_data();
    let p = xy(&data);
    for want in [[0.0, 2f64.log10()], [1.0, 1.0], [2.0, 200f64.log10()]] {
        assert!(p.iter().any(|q| (q[0] - want[0]).abs() < 1e-5 && (q[1] - want[1]).abs() < 1e-5), "{want:?} {p:?}");
    }
    // 集合の段・番号の並びなど、機能の絵が 0 以下にあれば、そう言う
    let m = Fig::new(&["P=[(-1,2),(1,1)]", "f(x)={fit}(P,a x+b)"], BOTH, WIDE).draw();
    assert!(m.kind().contains(LOST), "{}", m.kind());
}

// ---- 注目する点 ----

/// 注目する点 (x, y, 種類)
fn interest(src: &str, logs: [bool; 2], view: [f64; 4]) -> Vec<[f64; 3]> {
    let mut f = Fig::new(std::slice::from_ref(&src), logs, view);
    f.poi = true;
    f.draw();
    graph_core::last_poi().chunks_exact(6).map(|p| [p[0], p[1], p[3]]).collect()
}

#[test]
fn points_of_interest_are_real_values() {
    // y = x e^{−x}: 極大は (1, 1/e)。log で見た極大も同じ所だが、値は本当の値
    let p = interest("y=x e^(-x)", BOTH, WIDE);
    assert!(p.iter().any(|q| (q[0] - 1.0).abs() < 1e-9 && (q[1] - (-1f64).exp()).abs() < 1e-9 && q[2] == 0.0), "{p:?}");
    // 1 つの区切りに 1 回だけ
    assert_eq!(p.iter().filter(|q| q[2] == 0.0).count(), 1);
    // 範囲 0.01〜1000 の等間隔では見落とす、x = 0.05 の極小: y = x + 0.0025/x → (0.05, 0.1)
    let p = interest("y=x+0.0025/x", BOTH, WIDE);
    assert!(p.iter().any(|q| (q[0] - 0.05).abs() < 1e-9 && (q[1] - 0.1).abs() < 1e-9 && q[2] == 1.0), "{p:?}");
    // 横だけ対数: 零点 ln x = 0
    let p = interest("y=ln(x)", X, [-2.0, 2.0, -5.0, 5.0]);
    assert!(p.iter().any(|q| (q[0] - 1.0).abs() < 1e-9 && q[1].abs() < 1e-9), "{p:?}");
}

// ---- 前のまま ----

#[test]
fn ordinary_axes_are_untouched_and_the_request_lasts_once() {
    let v = [-2.0, 3.0, -2.0, 3.0];
    let a = draw("y=x^2", [false, false], v).positions();
    draw("y=x^2", BOTH, v);
    // 次の計算には効かない
    definitions("y=x^2");
    let b = plot(
        "y=x^2", &[-2.0, 3.0, -2.0, 3.0, -6.0, 6.0], 100, 60, "t", &[0.0, 10.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16,
        &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!())
    .positions();
    assert_eq!(a, b);
}
