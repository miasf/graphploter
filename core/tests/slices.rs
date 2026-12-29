//! 断面の物差し（文書 10 の SL0・SL1）。「平面 = 位置で切ると、この形になるはず」という答えの表のテスト。
//!
//! `run` は、`graph_core::flat_position(pos)` を呼んでから画面と同じ入口の `plot`（`flat`・`flat_slice`）を呼ぶ（SL1）。
//! SL0 で使った 4 次元の回り道（縦の座標を隠して断面の値に位置を入れる）は消した。
//! 表の後ろに、SL1 の完了の条件（位置を渡さなければ今と同じ・GLSL が位置によらない・時間・継ぎ目の上の切り口）を足した。
//! SL6 の断面の積分 A(c)（`slice_area_spec` を呼んでから `plot`）を、真の値と照らし合わせるテスト。
//! 最後に、SL8 のベクトル場の断面（矢印の点が縦 = c・面に垂直な成分の色・平面の巡回）のテスト。

use graph_core::{definitions, equation, field_style, flat_position, home_box, last_uses_vertical, plot, slice_area_spec};
use std::f64::consts::{PI, TAU};

const DOM: f64 = 3.0;
/// 媒介変数 v の範囲の始まり。0 だと平面 z = 0 が格子の継ぎ目と頂点の上に重なり、外側の円（v = 0）が切れない
/// （SL0 で見つけた今の動き。0 章）。閉じた曲面なので、始まりをずらしても同じ形
const V0: f64 = 0.3;
/// メッシュから出す円（媒介変数の曲面）の許し。格子の弦の分だけ半径が縮む
const MESH_TOL: f64 = 3e-3;

/// 断面の平面。画面の（横, 奥, 縦）= yz なら (y, z, x)、zx なら (z, x, y)、xy なら (x, y, z)（文書 10 の 2.4 の巡回）
#[derive(Clone, Copy)]
enum Plane {
    Yz,
    Zx,
    Xy,
}

impl Plane {
    /// 巡回させた `axes`（3 次元のとき）
    fn axes3(self) -> [u32; 3] {
        match self {
            Plane::Yz => [1, 2, 0],
            Plane::Zx => [2, 0, 1],
            Plane::Xy => [0, 1, 2],
        }
    }
}

enum Want {
    /// 中心が原点、半径 r の円
    Circle { r: f64 },
    /// 中心が原点の円がいくつか（半径の組。どの頂点もどれかの上、どの半径にも頂点がある）
    Circles(&'static [f64]),
    /// 中心 $(h_0, d_0)$ の円がいくつか
    CirclesAt(&'static [(f64, f64, f64)]),
    /// 軸が横・奥にそろった中心が原点の楕円（横の最大 a・奥の最大 b）
    Ellipse { a: f64, b: f64 },
    /// 原点 1 点
    Point,
    /// 何も無い（頂点 0）
    Empty,
    /// 三角形の面積の和
    Area(f64),
    /// 横 = 奥² + 1 のような関係（横の座標が奥の座標の関数）
    Curve(fn(f64) -> f64),
}

struct Case {
    src: &'static str,
    plane: Plane,
    pos: f64,
    /// 回転（`rotation` の添字 → 角度）。(0, 2) の組 = 添字 1
    rot: Option<(usize, f64)>,
    want: Want,
}

/// 画面と同じ入口で 2D の切り口を出し、頂点（x, y）と三角形の索引を返す。誤りになったら Err。
/// 位置は `flat_position` で渡す（SL1。SL0 の 4 次元の回り道は消した）
fn run(c: &Case) -> Result<(Vec<[f64; 2]>, Vec<[f64; 2]>, usize, f32), String> {
    run_with(c, V0, true)
}

/// `run` の、媒介変数 v の範囲の始まりと、`flat_position` を呼ぶか（false なら呼ばない。位置 0 の行と比べる）を選べる版
fn run_with(c: &Case, v0: f64, call_position: bool) -> Result<(Vec<[f64; 2]>, Vec<[f64; 2]>, usize, f32), String> {
    let m = plot_case(c, v0, call_position)?;
    Ok(vertices_of(m))
}

fn plot_case(c: &Case, v0: f64, call_position: bool) -> Result<graph_core::MeshResult, String> {
    definitions("");
    let (dims, axes, slice) = (3u32, c.plane.axes3(), vec![0.0; 3]);
    let rd = equation::rot_dims(dims as usize);
    let mut rotation = vec![0.0; rd * (rd - 1) / 2];
    if let Some((k, a)) = c.rot {
        rotation[k] = a;
    }
    let src = c.src;
    let pos = c.pos;
    std::panic::catch_unwind(|| {
        if call_position {
            flat_position(pos);
        }
        plot(
            src,
            &[-DOM, DOM, -DOM, DOM, -DOM, DOM],
            150,
            80,
            "u,v",
            &[0.0, TAU, v0, v0 + TAU],
            "",
            &[],
            "",
            dims,
            &axes,
            &slice,
            &vec![f64::NAN; 2 * dims as usize],
            "",
            &[],
            16,
            &rotation,
            &vec![0.0; rd],
            0.0,
            0,
            false,
            true,
            1,
            true,
            0,
        )
    })
    .map_err(|_| format!("{src}: panic"))?
    .map_err(|_| format!("{src}: 誤り"))
}

fn vertices_of(m: graph_core::MeshResult) -> (Vec<[f64; 2]>, Vec<[f64; 2]>, usize, f32) {
    let pos = m.positions();
    let mut pts: Vec<[f64; 2]> = vec![];
    for p in pos.chunks_exact(3) {
        if p.iter().all(|v| v.is_finite()) {
            pts.push([p[0] as f64, p[1] as f64]);
        }
    }
    // 三角形（領域）の面積の和
    let idx = m.indices();
    let mut tri = 0.0;
    for t in idx.chunks_exact(3) {
        let q = |i: u32| [pos[i as usize * 3] as f64, pos[i as usize * 3 + 1] as f64];
        let (a, b, c) = (q(t[0]), q(t[1]), q(t[2]));
        tri += 0.5 * ((b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])).abs();
    }
    // 線の図形は outline に入るものもある
    let mut m = m;
    let mut line_pts: Vec<[f64; 2]> = vec![];
    for seg in [m.take_outline(), m.take_outline_dashed()] {
        for p in seg.chunks_exact(3) {
            if p.iter().all(|v| v.is_finite()) {
                line_pts.push([p[0] as f64, p[1] as f64]);
            }
        }
    }
    (pts, line_pts, idx.len() / 3, tri as f32)
}

fn vertices(c: &Case) -> Vec<[f64; 2]> {
    let (mut a, b, _, _) = run(c).unwrap_or_else(|e| panic!("{e}"));
    a.extend(b);
    a
}

fn check(c: &Case) {
    let label = format!("{} pos={}", c.src, c.pos);
    let v = vertices(c);
    match &c.want {
        Want::Circle { r } => {
            assert!(v.len() > 20, "{label}: 頂点 {} 個", v.len());
            for p in &v {
                assert!((p[0].hypot(p[1]) - r).abs() < 1e-4, "{label}: {p:?} の半径が {r} でない");
            }
        }
        Want::Circles(rs) => {
            assert!(v.len() > 20, "{label}: 頂点 {} 個", v.len());
            for p in &v {
                let rr = p[0].hypot(p[1]);
                assert!(rs.iter().any(|r| (rr - r).abs() < MESH_TOL), "{label}: {p:?} の半径 {rr} が {rs:?} のどれでもない");
            }
            for r in rs.iter() {
                assert!(v.iter().any(|p| (p[0].hypot(p[1]) - r).abs() < MESH_TOL), "{label}: 半径 {r} の頂点が無い");
            }
        }
        Want::CirclesAt(cs) => {
            assert!(v.len() > 20, "{label}: 頂点 {} 個", v.len());
            for p in &v {
                assert!(cs.iter().any(|&(h, d, r)| ((p[0] - h).hypot(p[1] - d) - r).abs() < MESH_TOL), "{label}: {p:?} がどの円の上にもない");
            }
            for &(h, d, r) in cs.iter() {
                assert!(v.iter().any(|p| ((p[0] - h).hypot(p[1] - d) - r).abs() < MESH_TOL), "{label}: 円 ({h}, {d}, {r}) の頂点が無い");
            }
        }
        Want::Ellipse { a, b } => {
            assert!(v.len() > 20, "{label}: 頂点 {} 個", v.len());
            for p in &v {
                let e = (p[0] / a).powi(2) + (p[1] / b).powi(2);
                assert!((e - 1.0).abs() < 1e-3, "{label}: {p:?} が楕円の上にない（{e}）");
            }
            let (mh, md) = v.iter().fold((0.0f64, 0.0f64), |(h, d), p| (h.max(p[0].abs()), d.max(p[1].abs())));
            assert!((mh - a).abs() < 1e-3 && (md - b).abs() < 1e-3, "{label}: 最大 ({mh}, {md}) が ({a}, {b}) でない");
        }
        Want::Point => {
            assert!(!v.is_empty(), "{label}: 1 点も無い");
            for p in &v {
                assert!(p[0].hypot(p[1]) < 1e-3, "{label}: {p:?} が原点でない");
            }
        }
        Want::Empty => assert!(v.is_empty(), "{label}: 何も無いはずが頂点 {} 個（先頭 {:?}）", v.len(), v.first()),
        Want::Area(a) => {
            let (_, _, _, tri) = run(c).unwrap();
            assert!((tri as f64 - a).abs() < 0.01 * a, "{label}: 面積 {tri} が {a} の 1 % 以内でない");
        }
        Want::Curve(f) => {
            assert!(v.len() > 20, "{label}: 頂点 {} 個", v.len());
            for p in &v {
                assert!((p[0] - f(p[1])).abs() < 1e-3, "{label}: {p:?} が曲線の上にない（{}）", f(p[1]));
            }
            let (lo, hi) = v.iter().fold((f64::MAX, f64::MIN), |(l, h), p| (l.min(p[1]), h.max(p[1])));
            assert!(hi - lo > 1.0, "{label}: 奥の幅 {} が狭い", hi - lo);
        }
    }
}

fn case(src: &'static str, plane: Plane, pos: f64, want: Want) -> Case {
    Case { src, plane, pos, rot: None, want }
}

const SPHERE: &str = "x^2+y^2+z^2=4";
const ELLIPSOID: &str = "x^2+y^2/4+z^2/9=1";
const PARABOLOID: &str = "z=x^2+y^2";
const BALL: &str = "x^2+y^2+z^2<=4";
const TORUS: &str = "((2+0.5cos(v))cos(u),(2+0.5cos(v))sin(u),0.5sin(v))";

// ---------------------------------------------------------------- 1. 球

#[test]
fn r1_sphere_xy_c0() {
    check(&case(SPHERE, Plane::Xy, 0.0, Want::Circle { r: 2.0 }));
}
#[test]
fn r1_sphere_xy_c1() {
    check(&case(SPHERE, Plane::Xy, 1.0, Want::Circle { r: 3f64.sqrt() }));
}
#[test]
fn r1_sphere_xy_c19() {
    check(&case(SPHERE, Plane::Xy, 1.9, Want::Circle { r: (4.0f64 - 1.9 * 1.9).sqrt() }));
}

// ---------------------------------------------------------------- 2. 球の外

#[test]
fn r2_sphere_xy_outside() {
    check(&case(SPHERE, Plane::Xy, 2.5, Want::Empty));
}

// ---------------------------------------------------------------- 3. 楕円体を yz で

#[test]
fn r3_ellipsoid_yz_c05() {
    let s = 0.75f64.sqrt();
    check(&case(ELLIPSOID, Plane::Yz, 0.5, Want::Ellipse { a: 2.0 * s, b: 3.0 * s }));
}
/// 位置 0 の同じ式（巡回した軸だけを確かめる。今の `plot` で通る）
#[test]
fn r3_ellipsoid_yz_c0() {
    check(&case(ELLIPSOID, Plane::Yz, 0.0, Want::Ellipse { a: 2.0, b: 3.0 }));
}

// ---------------------------------------------------------------- 4. 放物面（縦 = 式）

#[test]
fn r4_paraboloid_xy_c1() {
    check(&case(PARABOLOID, Plane::Xy, 1.0, Want::Circle { r: 1.0 }));
}
#[test]
fn r4_paraboloid_xy_c0() {
    check(&case(PARABOLOID, Plane::Xy, 0.0, Want::Point));
}
#[test]
fn r4_paraboloid_xy_cm1() {
    check(&case(PARABOLOID, Plane::Xy, -1.0, Want::Empty));
}

// ---------------------------------------------------------------- 5. 放物面を zx で（y = 1）

#[test]
fn r5_paraboloid_zx_y1() {
    check(&case(PARABOLOID, Plane::Zx, 1.0, Want::Curve(|d| d * d + 1.0)));
}

// ---------------------------------------------------------------- 6. 球体（領域）

#[test]
fn r6_ball_xy_c1() {
    check(&case(BALL, Plane::Xy, 1.0, Want::Area(3.0 * PI)));
}

// ---------------------------------------------------------------- 7. トーラス（媒介変数）を xy で

#[test]
fn r7_torus_xy_c0() {
    check(&case(TORUS, Plane::Xy, 0.0, Want::Circles(&[1.5, 2.5])));
}
#[test]
fn r7_torus_xy_c03() {
    check(&case(TORUS, Plane::Xy, 0.3, Want::Circles(&[1.6, 2.4])));
}

// ---------------------------------------------------------------- 8. トーラスを yz で

#[test]
fn r8_torus_yz_c0() {
    check(&case(TORUS, Plane::Yz, 0.0, Want::CirclesAt(&[(2.0, 0.0, 0.5), (-2.0, 0.0, 0.5)])));
}

// ---------------------------------------------------------------- 9. z = 0 の上の円板（#162）

#[test]
fn r9_disk_on_the_plane_c0() {
    check(&case("z=0,x^2+y^2<=1", Plane::Xy, 0.0, Want::Area(PI)));
}
#[test]
fn r9_disk_on_the_plane_c01() {
    check(&case("z=0,x^2+y^2<=1", Plane::Xy, 0.1, Want::Empty));
}

// ---------------------------------------------------------------- 10. 縦の座標を使わない式

#[test]
fn r10_cylinder_ignores_the_position() {
    let a = case("x^2+y^2=4", Plane::Xy, 0.0, Want::Circle { r: 2.0 });
    let b = case("x^2+y^2=4", Plane::Xy, 1.0, Want::Circle { r: 2.0 });
    check(&a);
    check(&b);
    let (pa, la, ..) = run(&a).unwrap();
    let (pb, lb, ..) = run(&b).unwrap();
    assert_eq!(pa.len(), pb.len());
    assert_eq!(la.len(), lb.len());
    for (p, q) in pa.iter().chain(&la).zip(pb.iter().chain(&lb)) {
        assert_eq!(p[0].to_bits(), q[0].to_bits());
        assert_eq!(p[1].to_bits(), q[1].to_bits());
    }
}

// ---------------------------------------------------------------- 11. 回した球

/// 球 `(x-1)^2+y^2+z^2=1` を、xz の回転 90° で回す（中心は (1, 0, 0) → (0, 0, 1)。`excluded.rs` の回転の向き）。
/// xy で c = 0.5 の円: 半径 $\sqrt{1 - (c - 1)^2} = \sqrt{0.75}$、中心は原点
#[test]
fn r11_rotated_sphere_xy_c05() {
    let c = Case { src: "(x-1)^2+y^2+z^2=1", plane: Plane::Xy, pos: 0.5, rot: Some((1, PI / 2.0)), want: Want::Circle { r: 0.75f64.sqrt() } };
    check(&c);
}

// ---------------------------------------------------------------- SL1 の完了の条件

/// 頂点・索引・線のビット
fn bits(m: graph_core::MeshResult) -> (Vec<u32>, Vec<u32>, Vec<u32>, Vec<u32>, String) {
    let mut m = m;
    let kind = m.kind();
    let p = m.positions().iter().map(|v| v.to_bits()).collect();
    let i = m.indices();
    let o = m.take_outline().iter().map(|v| v.to_bits()).collect();
    let d = m.take_outline_dashed().iter().map(|v| v.to_bits()).collect();
    (p, i, o, d, kind)
}

/// 位置を渡さないときと 0 を渡すときで、結果がビットまで同じ。位置は次の 1 回の plot だけに効く
#[test]
fn position_zero_is_bit_identical() {
    graph_core::mesh::set_fixed_timing(true);
    let srcs = [SPHERE, ELLIPSOID, PARABOLOID, BALL, TORUS, "z=0,x^2+y^2<=1", "x^2+y^2=4", "y=sin(x)", "(cos(t),sin(t),t)", "x^2+y^2+z^2<=4, z>=x"];
    for src in srcs {
        for plane in [Plane::Xy, Plane::Yz] {
            let c = case(src, plane, 0.0, Want::Empty);
            let a = bits(plot_case(&c, V0, false).unwrap());
            let b = bits(plot_case(&c, V0, true).unwrap());
            assert!(a == b, "{src}: flat_position(0) で変わった");
            // 位置 1 を渡した次の plot は、位置 0 に戻る
            let one = case(src, plane, 1.0, Want::Empty);
            let _ = plot_case(&one, V0, true);
            let again = bits(plot_case(&c, V0, false).unwrap());
            assert!(a == again, "{src}: 位置が次の plot に残った");
        }
    }
}

/// GPU の式は位置によらない（GLSL は同じ文字列、1 次式は同じ数）。GLSL に uPos がある
#[test]
fn gpu_glsl_does_not_depend_on_the_position() {
    for (src, plane, other) in [(SPHERE, Plane::Xy, 1.7), (PARABOLOID, Plane::Xy, 1.0), (BALL, Plane::Xy, 1.0), (ELLIPSOID, Plane::Yz, 0.5), ("x^2+y^2+z^2=4, y>=0", Plane::Xy, 1.0)] {
        let m0 = plot_case(&case(src, plane, 0.0, Want::Empty), V0, true).unwrap();
        let m1 = plot_case(&case(src, plane, other, Want::Empty), V0, true).unwrap();
        let (g0, g1) = (m0.gpu2d_glsl(), m1.gpu2d_glsl());
        assert!(!g0.is_empty(), "{src}: GPU の式が無い");
        assert!(g0.contains("uPos"), "{src}: GLSL に uPos が無い");
        assert_eq!(g0, g1, "{src}: 位置で GLSL が変わった");
        assert_eq!(m0.gpu2d_affine(), m1.gpu2d_affine(), "{src}: 位置で 1 次式が変わった");
        assert_eq!(m0.gpu2d_info(), m1.gpu2d_info(), "{src}");
    }
    // 回した球も（1 次式は回転で決まり、位置によらない）
    let rot = |pos| Case { src: "(x-1)^2+y^2+z^2=1", plane: Plane::Xy, pos, rot: Some((1, PI / 2.0)), want: Want::Empty };
    let (m0, m1) = (plot_case(&rot(0.0), V0, true).unwrap(), plot_case(&rot(0.5), V0, true).unwrap());
    assert!(!m0.gpu2d_glsl().is_empty());
    assert_eq!(m0.gpu2d_glsl(), m1.gpu2d_glsl());
    assert_eq!(m0.gpu2d_affine(), m1.gpu2d_affine());
    // 数だけになる行がある式（z = 0 の上の円板）は、位置 ≠ 0 では GPU の式を作らない（c を畳み込んだ式になるため）
    let disk = plot_case(&case("z=0,x^2+y^2<=1", Plane::Xy, 0.1, Want::Empty), V0, true).unwrap();
    assert!(disk.gpu2d_glsl().is_empty());
}

/// 形が切り口の位置によるか（MeshResult::uses_vertical）
#[test]
fn uses_vertical_flags() {
    for (src, want) in [(SPHERE, true), (PARABOLOID, true), (BALL, true), (TORUS, true), ("x^2+y^2=4", false), ("y=sin(x)", false), ("(cos(t),sin(t),t)", false)] {
        let m = plot_case(&case(src, Plane::Xy, 0.5, Want::Empty), V0, true).unwrap();
        assert_eq!(m.uses_vertical(), want, "{src}");
    }
}

/// 時間: 球の切り口（陰関数の細かさ 80）が、位置 1 で 12 ms 以内（位置 0 は 9.3 ms。文書 10 の 1.2）。
/// ほかのビルドで PC が忙しいと落ちることがあるので、位置 0 の 1.3 倍以内でもよい
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "時間を測るテスト。区切りで cargo test --release --features timing")]
fn sphere_slice_is_fast() {
    let best = |pos: f64| {
        (0..5)
            .map(|_| {
                let t = std::time::Instant::now();
                plot_case(&case(SPHERE, Plane::Xy, pos, Want::Empty), V0, true).unwrap();
                t.elapsed().as_secs_f64() * 1e3
            })
            .fold(f64::INFINITY, f64::min)
    };
    let (t0, t1) = (best(0.0), best(1.0));
    println!("球の切り口: 位置 0 で {t0:.2} ms、位置 1 で {t1:.2} ms");
    assert!(t1 <= 12.0 || t1 <= 1.3 * t0, "位置 1 で {t1:.2} ms（位置 0 は {t0:.2} ms）");
}

/// トーラスの継ぎ目（v = 0 と 2π）の上の切り口: v の範囲を [0, 2π] にしても、外側の円（半径 2.5）が出る
#[test]
fn torus_seam_on_the_plane() {
    for (pos, rs) in [(0.0, &[1.5, 2.5][..]), (0.3, &[1.6, 2.4][..])] {
        let c = case(TORUS, Plane::Xy, pos, Want::Empty);
        let (v, ..) = run_with(&c, 0.0, true).unwrap();
        for r in rs {
            assert!(v.iter().any(|p| (p[0].hypot(p[1]) - r).abs() < MESH_TOL), "位置 {pos}: 半径 {r} の頂点が無い");
        }
    }
}

// ---- SL6: 断面の積分 A(c) ----

/// 断面の積分の結果（`MeshResult::take_slice_area` を読んだもの）
#[derive(Debug, Clone)]
struct Area {
    support: Option<(f64, f64)>,
    total: f64,
    approximate: bool,
    c: Vec<f64>,
    a: Vec<f64>,
}

/// 画面と同じ入口で断面の積分を求める。設定の箱は各軸 [-box, box]（`home_box`）、縦の座標の範囲 [lo, hi]、点 n 個。
/// 2D の切り口（平面 `plane`、位置 `pos`）で頼む（位置は結果に関わらないはず）
fn slice_area_of(src: &str, plane: Plane, half: f64, lo: f64, hi: f64, n: u32, pos: f64) -> Result<Area, String> {
    definitions("");
    let axes = plane.axes3();
    let rd = equation::rot_dims(3);
    let src = src.to_string();
    let mut m = std::panic::catch_unwind(|| {
        let b = [-half, half, -half, half, -half, half];
        home_box(&b);
        flat_position(pos);
        slice_area_spec(lo, hi, n);
        plot(
            &src,
            // 2D の計算する範囲（画面）。設定の箱とは違う小さな範囲でも、結果は設定の箱で決まる
            &[-1.0, 1.0, -1.0, 1.0, -half, half],
            150,
            80,
            "",
            &[],
            "",
            &[],
            "",
            3,
            &axes,
            &[0.0; 3],
            &[f64::NAN; 6],
            "",
            &[],
            16,
            &vec![0.0; rd * (rd - 1) / 2],
            &vec![0.0; rd],
            0.0,
            0,
            false,
            true,
            1,
            true,
            0,
        )
    })
    .map_err(|_| "panic".to_string())?
    .map_err(|_| "誤り".to_string())?;
    let v = m.take_slice_area();
    assert!(v.len() >= 5, "{v:?}");
    let k = v[4] as usize;
    assert_eq!(v.len(), 5 + 2 * k);
    Ok(Area {
        support: v[0].is_finite().then_some((v[0], v[1])),
        total: v[2],
        approximate: v[3] != 0.0,
        c: v[5..5 + k].to_vec(),
        a: v[5 + k..].to_vec(),
    })
}

/// A(c) が真の値 `want` と相対 `tol` 以内（真の値の最大で割る）、合計が `total` と相対 `ttol` 以内
fn check_area(r: &Area, want: impl Fn(f64) -> f64, total: f64, tol: f64, ttol: f64) {
    let scale = r.c.iter().map(|&c| want(c).abs()).fold(0.0, f64::max).max(1e-300);
    for (c, a) in r.c.iter().zip(&r.a) {
        assert!((a - want(*c)).abs() <= tol * scale, "c = {c}: A = {a}、真の値 {}", want(*c));
    }
    assert!((r.total - total).abs() <= ttol * total.abs(), "合計 {}、真の値 {total}", r.total);
}

/// 球体 x² + y² + z² ≤ 4・f = 1（不等式の領域・3 重積分の図の式の両方）: A(c) = π(4 − c²)、∫A dc = 32π/3。
/// 縦の範囲は設定の箱の [-5, 5] で、点は領域の広がり [-2, 2] に置く
#[test]
fn sl6_ball_cross_section() {
    for src in [BALL, "@cases(1, x^2+y^2+z^2<=4) = 0"] {
        let r = slice_area_of(src, Plane::Xy, 5.0, -5.0, 5.0, 65, 0.0).unwrap();
        let (a, b) = r.support.unwrap();
        assert!((a + 2.0).abs() < 1e-6 && (b - 2.0).abs() < 1e-6, "{src}: 範囲 {a} 〜 {b}");
        assert_eq!(r.c.len(), 65);
        assert!(!r.approximate, "{src}");
        check_area(&r, |c| PI * (4.0 - c * c), 32.0 * PI / 3.0, 1e-6, 1e-5);
        println!("{src}: 合計 {}（真の値 {}）", r.total, 32.0 * PI / 3.0);
    }
}

/// 同じ球体・f = 1 − (x² + y² + z²)/4（3 重積分の図の式）: A(c) = π(4 − c²)²/8（A(0) = 2π）、∫A dc = 64π/15
#[test]
fn sl6_ball_density() {
    let r = slice_area_of("@cases(1-(x^2+y^2+z^2)/4, x^2+y^2+z^2<=4) = 0", Plane::Xy, 5.0, -5.0, 5.0, 65, 0.0).unwrap();
    check_area(&r, |c| PI * (4.0 - c * c).powi(2) / 8.0, 64.0 * PI / 15.0, 1e-6, 1e-5);
    let mid = r.c.iter().position(|c| c.abs() < 1e-12).unwrap();
    assert!((r.a[mid] - TAU).abs() < 1e-6 * TAU);
}

/// 立方体 [-1, 1]³・f = xyz + 1: A(c) = 4、合計 8
#[test]
fn sl6_cube() {
    let r = slice_area_of("@cases(x y z+1, -1<=x<=1, -1<=y<=1, -1<=z<=1) = 0", Plane::Xy, 5.0, -5.0, 5.0, 33, 0.0).unwrap();
    let (a, b) = r.support.unwrap();
    assert!((a + 1.0).abs() < 1e-6 && (b - 1.0).abs() < 1e-6, "範囲 {a} 〜 {b}");
    check_area(&r, |_| 4.0, 8.0, 1e-6, 1e-5);
}

/// 3 変数の関数（領域は設定の箱 [-1, 1]³）: A(c) = ∬(1 − (x² + y² + c²)/4) = 10/3 − c²、合計 6
#[test]
fn sl6_scalar_in_the_box() {
    let r = slice_area_of("1-(x^2+y^2+z^2)/4", Plane::Xy, 1.0, -1.0, 1.0, 17, 0.0).unwrap();
    assert_eq!(r.support, Some((-1.0, 1.0)));
    check_area(&r, |c| 10.0 / 3.0 - c * c, 6.0, 1e-8, 1e-8);
}

/// 平面が yz（縦 = x）: 箱 [0, 1] × [0, 2] × [0, 3] の上の f = x は A(c) = 6c（c ∈ [0, 1]）、合計 3。
/// 不等式の領域は設定の箱で切る（半空間 z ≤ x は箱の中だけ。zx 平面（縦 = y）で A(c) = ∬_{[-1,1]², z ≤ x} 1 = 2）
#[test]
fn sl6_other_planes() {
    let r = slice_area_of("@cases(x, 0<=x<=1, 0<=y<=2, 0<=z<=3) = 0", Plane::Yz, 5.0, -5.0, 5.0, 17, 0.0).unwrap();
    let (a, b) = r.support.unwrap();
    assert!(a.abs() < 1e-6 && (b - 1.0).abs() < 1e-6, "範囲 {a} 〜 {b}");
    check_area(&r, |c| 6.0 * c, 3.0, 1e-6, 1e-5);
    let r = slice_area_of("z<=x", Plane::Zx, 1.0, -1.0, 1.0, 9, 0.0).unwrap();
    check_area(&r, |_| 2.0, 4.0, 1e-6, 1e-6);
}

/// 断面の位置・画面の範囲によらない（同じ値。位置は結果に関わらない）。点を 9 → 17 と増やすと、前の点の値はビットまで同じ
#[test]
fn sl6_position_and_refinement() {
    let src = "@cases(1-(x^2+y^2+z^2)/4, x^2+y^2+z^2<=4) = 0";
    let r9 = slice_area_of(src, Plane::Xy, 5.0, -5.0, 5.0, 9, 0.0).unwrap();
    let r9b = slice_area_of(src, Plane::Xy, 5.0, -5.0, 5.0, 9, 1.3).unwrap();
    assert_eq!(r9.a.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), r9b.a.iter().map(|v| v.to_bits()).collect::<Vec<_>>());
    let r17 = slice_area_of(src, Plane::Xy, 5.0, -5.0, 5.0, 17, 0.0).unwrap();
    for (c, a) in r9.c.iter().zip(&r9.a) {
        let j = r17.c.iter().position(|x| x.to_bits() == c.to_bits()).unwrap_or_else(|| panic!("c = {c} が 17 点に無い"));
        assert_eq!(r17.a[j].to_bits(), a.to_bits());
    }
    // A(c) は c の 4 次式なので、9 点でも合計は正確
    assert!((r9.total - 64.0 * PI / 15.0).abs() < 1e-6 * r9.total);
}

/// 領域が縦の範囲の外（空）なら A ≡ 0・合計 0。対象でない式（陽関数）は誤り
#[test]
fn sl6_empty_and_not_a_target() {
    let r = slice_area_of("@cases(1, x^2+y^2+(z-10)^2<=1) = 0", Plane::Xy, 5.0, -5.0, 5.0, 9, 0.0).unwrap();
    assert_eq!(r.support, None);
    assert_eq!(r.total, 0.0);
    assert!(r.c.is_empty());
    assert!(slice_area_of("z = x^2", Plane::Xy, 5.0, -5.0, 5.0, 9, 0.0).is_err());
    assert!(slice_area_of("x^2+y^2+z^2=4", Plane::Xy, 5.0, -5.0, 5.0, 9, 0.0).is_err());
}

/// 時間: f = 1 − r²/4 の球体で、最初の 9 点が 50 ms 以内、65 点（何も覚えていない所から）が 0.5 秒以内
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "時間を測るテスト。区切りで cargo test --release --features timing")]
fn sl6_is_fast() {
    let src = "@cases(1-(x^2+y^2+z^2)/4, x^2+y^2+z^2<=4) = 0";
    // 覚えた値を使わないよう、範囲を少しずつ変える（鍵に範囲が入る）
    let time = |n: u32, hi: f64| {
        let t = std::time::Instant::now();
        slice_area_of(src, Plane::Xy, 5.0, -5.0, hi, n, 0.0).unwrap();
        t.elapsed().as_secs_f64() * 1e3
    };
    let t9 = (0..3).map(|k| time(9, 5.0 + 1e-9 * (k + 1) as f64)).fold(f64::INFINITY, f64::min);
    let t65 = (0..2).map(|k| time(65, 5.0 + 1e-6 * (k + 1) as f64)).fold(f64::INFINITY, f64::min);
    println!("断面の積分: 9 点 {t9:.1} ms、65 点 {t65:.1} ms");
    assert!(t9 <= 50.0, "9 点 {t9:.1} ms");
    assert!(t65 <= 500.0, "65 点 {t65:.1} ms");
}


// ---- SL8: ベクトル場の断面 ----

/// 2D の切り口で描いたベクトル場。矢印は（中心, 向き（尾 → 先）, 頂点の値）、丸は（中心, 値）
struct FieldCut {
    arrows: Vec<([f64; 2], [f64; 2], f64)>,
    dots: Vec<([f64; 2], f64)>,
    range: Vec<f64>,
    diverging: bool,
    uses_vertical: bool,
    kind: String,
    /// 頂点・値のビットの並び（同じ絵かを比べる）
    bits: (Vec<u32>, Vec<u32>),
}

/// 説明の「N 本の矢印」「M 個の点」の数
fn count_in(kind: &str, unit: &str) -> usize {
    let Some(end) = kind.find(unit) else { return 0 };
    let head = kind[..end].trim_end();
    let digits: String = head.chars().rev().take_while(|c| c.is_ascii_digit()).collect::<Vec<_>>().into_iter().rev().collect();
    digits.parse().unwrap_or(0)
}

/// ベクトル場 `src` を平面 `plane`・位置 `pos`（None なら flat_position を呼ばない）の 2D の切り口で描く。
/// `dom` は表示範囲（画面の順ではなく、巡回した後の横・奥・縦の順）、`view` は画面の横の幅（0 なら範囲の幅）、
/// `normal` は垂直な成分を色にするか、`home` は設定の箱、`flat` が偽なら 3D
fn field_cut(src: &str, plane: Plane, pos: Option<f64>, dom: [f64; 6], view: f64, normal: bool, home: Option<[f64; 6]>, flat: bool) -> FieldCut {
    definitions("");
    field_style(0, false, 0, view, normal);
    if let Some(h) = home {
        home_box(&h);
    }
    if let Some(c) = pos {
        flat_position(c);
    }
    let rd = equation::rot_dims(3);
    let m = plot(
        src, &dom, 150, 80, "u,v", &[0.0, TAU, 0.0, TAU], "", &[], "", 3, &plane.axes3(), &[0.0; 3], &[f64::NAN; 6], "", &[], 16,
        &vec![0.0; rd * (rd - 1) / 2], &vec![0.0; rd], 0.0, 0, false, flat, 1, flat, 0,
    )
    .unwrap_or_else(|_| panic!("{src}: 誤り"));
    let kind = m.kind();
    assert!(kind.contains("ベクトル場"), "{src}: {kind}");
    // 画面が読む「縦の座標を使ったか」（plot.worker.ts の last_uses_vertical）も、結果の uses_vertical と同じ
    assert_eq!(last_uses_vertical(), m.uses_vertical(), "{src}");
    let (n, nd) = (count_in(&kind, "本の矢印"), count_in(&kind, "個の点"));
    let p = m.positions();
    let v = m.complex_values();
    let vert = |k: usize| [p[3 * k] as f64, p[3 * k + 1] as f64];
    let mut arrows = vec![];
    let mut dots = vec![];
    if flat {
        assert_eq!(p.len() / 3, 8 * n + 13 * nd, "{src}: 頂点の数（矢印 1 本 8 個・丸 1 個 13 個）");
        for a in 0..n {
            let k = 8 * a;
            let (t0, t1, tip) = (vert(k), vert(k + 1), vert(k + 4));
            let tail = [(t0[0] + t1[0]) / 2.0, (t0[1] + t1[1]) / 2.0];
            let center = [(tail[0] + tip[0]) / 2.0, (tail[1] + tip[1]) / 2.0];
            arrows.push((center, [tip[0] - tail[0], tip[1] - tail[1]], v[3 * k] as f64));
        }
        for d in 0..nd {
            let k = 8 * n + 13 * d;
            dots.push((vert(k), v[3 * k] as f64));
        }
    }
    FieldCut {
        arrows,
        dots,
        range: m.value_range(),
        diverging: m.diverging(),
        uses_vertical: m.uses_vertical(),
        kind,
        bits: (p.iter().map(|x| x.to_bits()).collect(), v.iter().map(|x| x.to_bits()).collect()),
    }
}

/// 2 つの向きのなす角（ラジアン）
fn angle(a: [f64; 2], b: [f64; 2]) -> f64 {
    let dot = a[0] * b[0] + a[1] * b[1];
    let cross = a[0] * b[1] - a[1] * b[0];
    cross.atan2(dot).abs()
}

/// 範囲 ±h の立方体
fn cube(h: f64) -> [f64; 6] {
    [-h, h, -h, h, -h, h]
}

/// (−y z, x z, 0) の c = 1: 矢印が 324 本（18 × 18）で、どれも (−y c, x c) の向き。点 (1, 0) の矢印は (0, 1)、c = −1 で逆向き。
/// c = 0 では場が 0 で矢印 0 本（今までの「縦 = 0」の切り口と同じ）。垂直な成分は 0 なので、色は大きさのまま
#[test]
fn sl8_arrows_on_the_plane_c() {
    let src = "(-y z, x z, 0)";
    let f = field_cut(src, Plane::Xy, Some(1.0), cube(4.5), 0.0, true, None, true);
    assert_eq!(f.arrows.len(), 324, "{}", f.kind);
    assert!(f.dots.is_empty() && !f.diverging, "{}", f.kind);
    assert!(f.uses_vertical);
    for &(c, d, value) in &f.arrows {
        let want = [-c[1], c[0]];
        assert!(angle(d, want) < 1e-4, "{c:?}: 向き {d:?}、場 {want:?}");
        // 色は大きさ ‖F‖（今までと同じ）
        assert!((value - (c[0] * c[0] + c[1] * c[1]).sqrt()).abs() < 1e-3 * (1.0 + value), "{c:?}: 値 {value}");
    }
    // 点 (1, 0) の近く（画面を [0.9, 1.1] × [−0.1, 0.1] に拡大。間隔 0.02 の格子で (1, 0) に一番近い矢印）
    let near = |pos: f64| {
        let f = field_cut(src, Plane::Xy, Some(pos), [0.9, 1.1, -0.1, 0.1, -3.0, 3.0], 0.36, true, None, true);
        let best = f.arrows.iter().min_by(|a, b| {
            let d = |p: [f64; 2]| (p[0] - 1.0).hypot(p[1]);
            d(a.0).total_cmp(&d(b.0))
        });
        let (c, d, _) = *best.expect("矢印がある");
        assert!((c[0] - 1.0).hypot(c[1]) < 0.02, "{c:?}");
        d
    };
    assert!(angle(near(1.0), [0.0, 1.0]) < 0.02, "c = 1 で (0, 1) の向き");
    assert!(angle(near(-1.0), [0.0, -1.0]) < 0.02, "c = −1 で逆向き");
    let zero = field_cut(src, Plane::Xy, Some(0.0), cube(4.5), 0.0, true, None, true);
    assert!(zero.arrows.is_empty() && zero.dots.is_empty(), "{}", zero.kind);
}

/// (0, 0, x): 面の中の成分が無いので矢印 0 本。面に垂直な成分 x を色にした丸が、x の符号の色（値の符号）で置かれる。
/// 色の範囲は設定の箱の 16³ の |F_縦| の 99 % の所で、断面の位置・画面の移動で変わらない
#[test]
fn sl8_normal_component_is_the_color() {
    let home = cube(4.5);
    let f = field_cut("(0, 0, x)", Plane::Xy, Some(0.5), cube(4.5), 0.0, true, Some(home), true);
    assert!(f.arrows.is_empty(), "{}", f.kind);
    assert_eq!(f.dots.len(), 324, "{}", f.kind);
    assert!(f.diverging, "{}", f.kind);
    for &(c, value) in &f.dots {
        assert_eq!(value.signum(), c[0].signum(), "{c:?}: 値 {value}");
        assert!((value - c[0]).abs() < 1e-5, "{c:?}: 値 {value}");
    }
    // 16³ の升の中心の |x| の最大は 4.5 × 15/16（上の 1/8 が最大なので、99 % の所も同じ）
    let m = 4.5 * 15.0 / 16.0;
    assert_eq!(f.range.len(), 2);
    assert!((f.range[0] + m).abs() < 1e-9 && (f.range[1] - m).abs() < 1e-9, "{:?}", f.range);
    // 位置・画面を変えても同じ範囲（2.6）
    let g = field_cut("(0, 0, x)", Plane::Xy, Some(-2.0), [-1.0, 2.0, -0.5, 3.0, -4.5, 4.5], 0.0, true, Some(home), true);
    assert_eq!(f.range, g.range);
    // 垂直な成分の色を切ると、今までどおり（矢印も丸も無い）
    let off = field_cut("(0, 0, x)", Plane::Xy, Some(0.5), cube(4.5), 0.0, false, Some(home), true);
    assert!(off.arrows.is_empty() && off.dots.is_empty() && !off.diverging, "{}", off.kind);
    // 面の中の成分もある場: 矢印の値が垂直な成分（手前 + が赤・奥 − が青の発散型の色）
    let f = field_cut("(-y, x, z - 1)", Plane::Xy, Some(0.25), cube(4.5), 0.0, true, Some(home), true);
    assert_eq!(f.arrows.len(), 324);
    assert!(f.diverging && f.kind.contains("面に垂直な成分"), "{}", f.kind);
    for &(c, _, value) in &f.arrows {
        assert!((value - (0.25 - 1.0)).abs() < 1e-6, "{c:?}: 値 {value}");
    }
}

/// yz 平面（画面の横 y・奥 z・縦 x）: (−y, x, z) の矢印は (横, 奥) の成分 (x₀, z)（x = c を入れた値）。色は x の成分 −y
#[test]
fn sl8_components_follow_the_plane() {
    let x0 = 0.7;
    let f = field_cut("(-y, x, z)", Plane::Yz, Some(x0), cube(4.5), 0.0, true, None, true);
    assert_eq!(f.arrows.len(), 324, "{}", f.kind);
    assert!(f.diverging && f.uses_vertical);
    for &(c, d, value) in &f.arrows {
        // c = (y, z)
        assert!(angle(d, [x0, c[1]]) < 1e-4, "{c:?}: 向き {d:?}");
        assert!((value + c[0]).abs() < 1e-5, "{c:?}: 値 {value}");
    }
    // zx 平面（横 z・奥 x・縦 y）: (−y, x, z) の (F_z, F_x) = (z, −y₀)
    let y0 = -1.5;
    let f = field_cut("(-y, x, z)", Plane::Zx, Some(y0), cube(4.5), 0.0, true, None, true);
    assert_eq!(f.arrows.len(), 324);
    for &(c, d, value) in &f.arrows {
        assert!(angle(d, [c[0], -y0]) < 1e-4, "{c:?}: 向き {d:?}");
        assert!((value - c[1]).abs() < 1e-5, "{c:?}: 値 {value}");
    }
}

/// 壊してはいけないもの: 2 成分の場は位置によらず今と同じ絵（ビットまで）・縦の座標を使わない。3D の場は位置・色の設定によらない
#[test]
fn sl8_two_components_and_3d_are_unchanged() {
    let a = field_cut("(-y, x)", Plane::Xy, None, cube(4.5), 0.0, true, None, true);
    let b = field_cut("(-y, x)", Plane::Xy, Some(0.8), cube(4.5), 0.0, true, None, true);
    assert_eq!(a.bits, b.bits);
    assert!(!b.uses_vertical && !b.diverging, "{}", b.kind);
    assert_eq!(a.kind, "ベクトル場 · 324 本の矢印 · 原点: 渦心点（中心。τ = 0 の境目。τ = 0、Δ = 1、固有値 ±i）", "種類の文（PP6）は後ろに足すだけ");
    for src in ["(-y z, x z, x)", "(-y, x)"] {
        let a = field_cut(src, Plane::Xy, None, cube(3.0), 0.0, true, None, false);
        let b = field_cut(src, Plane::Xy, Some(1.0), cube(3.0), 0.0, false, None, false);
        assert_eq!(a.bits, b.bits, "{src}");
        assert!(!a.diverging && !a.kind.contains("点") && !a.bits.0.is_empty(), "{src}: {}", a.kind);
    }
}

/// 時間（文書 10 の SL8 のやることの 4）: 細かさの既定（18 本）で、画面の 1.5 倍の範囲の矢印を作る 1 回の時間。
/// 動かしている間は道 2（毎コマ頼む）なので、持ち時間 12 ms に収まるか
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "時間を測るテスト。区切りで cargo test --release --features timing")]
fn sl8_field_is_fast() {
    let best = (0..5)
        .map(|k| {
            let t = std::time::Instant::now();
            field_cut("(-y z, x z, x)", Plane::Xy, Some(0.5 + 0.01 * k as f64), cube(7.5), 10.0, true, Some(cube(5.0)), true);
            t.elapsed().as_secs_f64() * 1e3
        })
        .fold(f64::INFINITY, f64::min);
    println!("ベクトル場の断面: 1 回 {best:.2} ms");
    assert!(best <= 12.0, "{best:.2} ms");
}

// ---------------------------------------------------------------- SL10: 斜めの断面

/// 画面（web/src/lib/flatTilt.ts）と同じ傾きの回転 T（q0 = T q̂。中心は箱の中心 = 原点）。T = Sᵀ、S は縦の軸を法線へ倒す回転
fn tilt_matrix(theta: f64, phi: f64) -> [[f64; 3]; 3] {
    let (c, s) = (theta.to_radians().cos(), theta.to_radians().sin());
    let (kx, ky) = (-phi.to_radians().sin(), phi.to_radians().cos());
    let v = 1.0 - c;
    let sm = [[c + v * kx * kx, v * kx * ky, s * ky], [v * kx * ky, c + v * ky * ky, -s * kx], [-s * ky, s * kx, c]];
    [[sm[0][0], sm[1][0], sm[2][0]], [sm[0][1], sm[1][1], sm[2][1]], [sm[0][2], sm[1][2], sm[2][2]]]
}

/// 画面と同じ、回転行列を計算エンジンの回転角に分ける（flatTilt.ts の givensAngles）
fn givens_angles(m: &[Vec<f64>]) -> Vec<f64> {
    let n = m.len();
    let mut x: Vec<Vec<f64>> = m.to_vec();
    let mut out = Vec::new();
    for i in 0..n {
        for j in i + 1..n {
            let a = (-x[i][j]).atan2(x[i][i]);
            if a != 0.0 {
                let (c, s) = (a.cos(), a.sin());
                for row in x.iter_mut() {
                    let (xi, xj) = (row[i], row[j]);
                    row[i] = xi * c - xj * s;
                    row[j] = xi * s + xj * c;
                }
            }
            out.push(a);
        }
    }
    out
}

/// 傾きの回転角（3 次元・回転なしの式。巡回させた軸 axes の所に T を埋め込む）
fn tilt_rotation(plane: Plane, theta: f64, phi: f64) -> Vec<f64> {
    let t = tilt_matrix(theta, phi);
    let axes = plane.axes3();
    let rd = equation::rot_dims(3);
    let mut m: Vec<Vec<f64>> = (0..rd).map(|i| (0..rd).map(|j| (i == j) as u8 as f64).collect()).collect();
    for a in 0..3 {
        for b in 0..3 {
            m[axes[a] as usize][axes[b] as usize] = t[a][b];
        }
    }
    let angles = givens_angles(&m);
    // 計算エンジンの回転行列が T と同じこと
    let mut sp = equation::Space::basic(3, [axes[0] as usize, axes[1] as usize, axes[2] as usize], vec![0.0; 3]);
    sp.rotation = angles.clone();
    if theta != 0.0 {
        let r = sp.rotation_matrix().unwrap();
        for i in 0..rd {
            for j in 0..rd {
                assert!((r[i][j] - m[i][j]).abs() < 1e-14, "回転角に分けて戻した行列が違う");
            }
        }
    }
    angles
}

/// 斜めの断面（傾き θ・φ、位置 c）を画面と同じ入口で描く
fn plot_tilted(src: &str, plane: Plane, theta: f64, phi: f64, c: f64) -> graph_core::MeshResult {
    definitions("");
    let rotation = tilt_rotation(plane, theta, phi);
    let rd = equation::rot_dims(3);
    flat_position(c);
    plot(src, &[-DOM, DOM, -DOM, DOM, -DOM, DOM], 150, 160, "u,v", &[0.0, TAU, V0, V0 + TAU], "", &[], "", 3, &plane.axes3(), &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &rotation, &vec![0.0; rd], 0.0, 0, false, true, 1, true, 0)
        .unwrap_or_else(|_| panic!("{src}: 誤り"))
}

/// 面の上の点 (u, v)（位置 c）の、元の座標（巡回を戻した x, y, z）
fn to_space(plane: Plane, theta: f64, phi: f64, c: f64, p: [f64; 2]) -> [f64; 3] {
    let t = tilt_matrix(theta, phi);
    let q = [p[0], p[1], c];
    let qh: Vec<f64> = (0..3).map(|i| (0..3).map(|k| t[k][i] * q[k]).sum()).collect();
    let axes = plane.axes3();
    let mut out = [0.0; 3];
    for a in 0..3 {
        out[axes[a] as usize] = qh[a];
    }
    out
}

/// 線の図形の頂点（面の上の 2D の座標）
fn tilted_points(src: &str, plane: Plane, theta: f64, phi: f64, c: f64) -> Vec<[f64; 2]> {
    let (mut a, b, _, _) = vertices_of(plot_tilted(src, plane, theta, phi, c));
    a.extend(b);
    a
}

/// 球 `x^2+y^2+z^2=4` を、どの傾きでも位置 c で切ると、半径 √(4 − c²) の円（中心は原点）
#[test]
fn sl10_tilted_sphere_is_a_circle() {
    for (theta, phi, c) in [(30.0, 0.0, 1.0), (54.7356103172453, 45.0, 0.0), (75.0, -120.0, 1.5), (90.0, 10.0, -0.5), (12.5, 170.0, 1.9)] {
        for plane in [Plane::Xy, Plane::Yz, Plane::Zx] {
            let v = tilted_points(SPHERE, plane, theta, phi, c);
            let r = (4.0f64 - c * c).sqrt();
            assert!(v.len() > 20, "({theta}, {phi}, {c}): 頂点 {}", v.len());
            for p in &v {
                assert!((p[0].hypot(p[1]) - r).abs() < 1e-4, "({theta}, {phi}, {c}): {p:?} の半径が {r} でない");
            }
        }
    }
}

/// 円錐 `x^2+y^2=z^2` を、面の傾きで切ると楕円（θ < 45°）・放物線（θ = 45°）・双曲線（θ > 45°）。
/// どの頂点も、3D に戻すと円錐の上。楕円は閉じて箱の中、放物線・双曲線は箱の端まで続く（双曲線は 2 本）
#[test]
fn sl10_cone_sections() {
    let cone = "x^2+y^2=z^2";
    for (theta, kind) in [(20.0, "楕円"), (45.0, "放物線"), (60.0, "双曲線")] {
        let (phi, c) = (20.0, 0.5);
        let v = tilted_points(cone, Plane::Xy, theta, phi, c);
        assert!(v.len() > 20, "{kind}: 頂点 {}", v.len());
        for p in &v {
            let q = to_space(Plane::Xy, theta, phi, c, *p);
            assert!((q[0] * q[0] + q[1] * q[1] - q[2] * q[2]).abs() < 2e-3, "{kind}: {p:?} → {q:?} が円錐の上にない");
        }
        let far = v.iter().map(|p| p[0].abs().max(p[1].abs())).fold(0.0, f64::max);
        // 円錐の頂点の側（v の負の側）と反対側に分かれる点（双曲線は 2 本: 面の中の、頂点を挟む両側）
        let t = tilt_matrix(theta, phi);
        // 面の中で、円錐の軸 (0, 0, 1) が向く向き
        let axis = [t[0][2], t[1][2]];
        let side = |p: &[f64; 2]| p[0] * axis[0] + p[1] * axis[1];
        let (neg, pos) = (v.iter().filter(|p| side(p) < -1.0).count(), v.iter().filter(|p| side(p) > 1.0).count());
        match kind {
            "楕円" => {
                // c = 0.5, θ = 20°: 楕円は面の中で −1.07 ≤ s ≤ 0.23（傾けた向き）に収まる
                assert!(far < 2.9, "楕円が箱の端まで行った（{far}）");
            }
            "放物線" => {
                assert!(far > 2.99, "放物線が箱の端まで続かない（{far}）");
                assert!(neg == 0 || pos == 0, "放物線は 1 本（{neg}, {pos}）");
            }
            _ => {
                assert!(far > 2.99, "双曲線が箱の端まで続かない（{far}）");
                assert!(neg > 0 && pos > 0, "双曲線は 2 本（{neg}, {pos}）");
            }
        }
    }
}

/// 立方体 |x|, |y|, |z| ≤ 1 を法線 (1, 1, 1)・c = 0 で切ると正六角形（頂点は辺の中点 (±1, ∓1, 0) など、辺の長さ √2、面積 3√3）。
/// 平面 yz から測っても同じ六角形（面の中の向きは違ってよい）
#[test]
fn sl10_cube_hexagon() {
    let theta = (1.0f64 / 3.0f64.sqrt()).acos().to_degrees();
    for plane in [Plane::Xy, Plane::Yz] {
        let m = plot_tilted("abs(x)<=1,abs(y)<=1,abs(z)<=1", plane, theta, 45.0, 0.0);
        let (pts, lines, tris, area) = vertices_of(m);
        assert!(tris > 0, "三角形が無い");
        let want = 3.0 * 3.0f64.sqrt();
        assert!((area as f64 - want).abs() < 0.01 * want, "面積 {area} が 3√3 でない");
        // 六角形の頂点（面の上の座標）: 辺の中点 6 つを面に写したもの
        let t = tilt_matrix(theta, 45.0);
        let axes = plane.axes3();
        let mids = [[1.0, -1.0, 0.0], [1.0, 0.0, -1.0], [0.0, 1.0, -1.0], [-1.0, 1.0, 0.0], [-1.0, 0.0, 1.0], [0.0, -1.0, 1.0]];
        let hex: Vec<[f64; 2]> = mids
            .iter()
            .map(|p: &[f64; 3]| {
                let q = [p[axes[0] as usize], p[axes[1] as usize], p[axes[2] as usize]];
                let q0: Vec<f64> = (0..3).map(|i| (0..3).map(|k| t[i][k] * q[k]).sum()).collect();
                assert!(q0[2].abs() < 1e-12, "辺の中点が面の上にない");
                [q0[0], q0[1]]
            })
            .collect();
        for k in 0..6 {
            let (a, b) = (hex[k], hex[(k + 1) % 6]);
            assert!(((a[0] - b[0]).hypot(a[1] - b[1]) - 2.0f64.sqrt()).abs() < 1e-12, "辺の長さ");
        }
        // 描いた頂点は全部六角形の中か縁（縁からの距離 2e-3 以内。角の所はメッシュの頂点が 1e-4〜5e-4 はみ出す。
        // 辺の長さ √2 の 1e-12 は、上の、式で決めた六角形の頂点で確かめる）
        let inside = |p: &[f64; 2]| {
            (0..6).all(|k| {
                let (a, b) = (hex[k], hex[(k + 1) % 6]);
                let cross = (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
                cross / 2.0f64.sqrt() > -2e-3
            }) || (0..6).all(|k| {
                let (a, b) = (hex[k], hex[(k + 1) % 6]);
                let cross = (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
                cross / 2.0f64.sqrt() < 2e-3
            })
        };
        let bad: Vec<_> = pts.iter().chain(&lines).filter(|p| !inside(p)).take(5).collect();
        assert!(bad.is_empty(), "平面 {:?}: {bad:?} が六角形の外（六角形 {hex:?}）", plane.axes3());
        // 六角形の 6 つの角の近く（1e-3 以内）に、描いた頂点がある
        for h in &hex {
            assert!(pts.iter().chain(&lines).any(|p| (p[0] - h[0]).hypot(p[1] - h[1]) < 1e-3), "角 {h:?} の近くに頂点が無い");
        }
    }
}

/// 傾き 0 は今の絵とビットまで同じ（回転角がすべて 0 になる）
#[test]
fn sl10_zero_tilt_is_unchanged() {
    assert!(tilt_rotation(Plane::Xy, 0.0, 37.0).iter().all(|&a| a == 0.0));
    graph_core::mesh::set_fixed_timing(true);
    let c = case(SPHERE, Plane::Xy, 1.0, Want::Empty);
    let a = bits(plot_case(&c, V0, true).unwrap());
    let b = bits(plot_case(&c, V0, true).unwrap());
    assert!(a == b);
}

/// GLSL は傾きによらない（画素ごとの層は 1 次式だけを直す。SL10 の 4）。回転がある式の 1 次式は傾きで変わる
#[test]
fn sl10_glsl_does_not_depend_on_the_tilt() {
    for src in [SPHERE, BALL, "x^2+y^2=z^2", "abs(x)<=1,abs(y)<=1,abs(z)<=1"] {
        let a = plot_tilted(src, Plane::Xy, 20.0, 10.0, 0.5);
        let b = plot_tilted(src, Plane::Xy, 70.0, -100.0, 0.5);
        let z = plot_case(&case(src, Plane::Xy, 0.5, Want::Empty), V0, true).unwrap();
        assert!(!a.gpu2d_glsl().is_empty(), "{src}: GPU の式が無い");
        assert_eq!(a.gpu2d_glsl(), b.gpu2d_glsl(), "{src}: 傾きで GLSL が変わった");
        // 立方体は、傾き 0 では縦の座標の行（|z| ≤ 1）が数だけになるので GPU の式を作らない（SL1 の #162 の形）。傾けると作る
        if !src.starts_with("abs") {
            assert_eq!(a.gpu2d_glsl(), z.gpu2d_glsl(), "{src}: 傾き 0 と GLSL が違う");
        } else {
            assert!(z.gpu2d_glsl().is_empty());
        }
        assert_ne!(a.gpu2d_affine(), b.gpu2d_affine(), "{src}");
    }
}

/// 面の式の欄（D17）: 係数と定数項。誤りの文
#[test]
fn sl10_plane_of() {
    let names = ["x".to_string(), "y".to_string(), "z".to_string()];
    let p = |s: &str| equation::plane_of(s, &names);
    assert_eq!(p("x+y+z=0").unwrap(), [1.0, 1.0, 1.0, 0.0]);
    assert_eq!(p("-x-y-z=0").unwrap(), [-1.0, -1.0, -1.0, 0.0]);
    let r = p("x+y+z=sqrt(3)").unwrap();
    assert!((r[3] - 3.0f64.sqrt()).abs() < 1e-15 && r[..3] == [1.0, 1.0, 1.0]);
    assert_eq!(p("2z=2").unwrap(), [0.0, 0.0, 2.0, 2.0]);
    assert_eq!(p("x=y").unwrap(), [1.0, -1.0, 0.0, 0.0]);
    assert_eq!(p("2x-z=1").unwrap(), [2.0, 0.0, -1.0, 1.0]);
    let r = p("x+pi y=2pi").unwrap();
    assert!((r[1] - std::f64::consts::PI).abs() < 1e-15 && (r[3] - TAU).abs() < 1e-15);
    let lin = "1 次式で書いてください（例: x+y+z=0）";
    assert_eq!(p("x^2+y=0").unwrap_err(), lin);
    assert_eq!(p("xy=1").unwrap_err(), lin);
    assert_eq!(p("x+y").unwrap_err(), lin);
    assert_eq!(p("sin(x)=0").unwrap_err(), lin);
    assert_eq!(p("x+y=1,z=0").unwrap_err(), lin);
    assert_eq!(p("x<=1").unwrap_err(), lin);
    assert_eq!(p("0x=1").unwrap_err(), "x, y, z のどれかを含めてください");
    assert_eq!(p("x+y+z=a").unwrap_err(), "面の式には数だけを使ってください。動かすときは、位置の欄に a などのパラメータを書けます");
    // 表示中の座標の名前で（4 次元で x, z, w を出しているとき）
    let n4 = ["x".to_string(), "z".to_string(), "w".to_string()];
    assert_eq!(equation::plane_of("w-x=1", &n4).unwrap(), [-1.0, 0.0, 1.0, 1.0]);
    assert!(equation::plane_of("y=1", &n4).is_err());
}

/// 2D の切り口で、パラメータだけの定数の行（√(4−a²)）も、使ったパラメータ a を報告する
/// （画面は報告された名前の行だけ a が動いたときに計算し直す。報告が空だと、値が a に付いていかない）
fn used_params_in_slice(src: &str, on: bool, pos: f64) -> String {
    definitions(src);
    let (dims, axes, slice) = (3u32, Plane::Xy.axes3(), vec![0.0; 3]);
    let rd = equation::rot_dims(dims as usize);
    let rotation = vec![0.0; rd * (rd - 1) / 2];
    flat_position(pos);
    let m = plot(
        src,
        &[-DOM, DOM, -DOM, DOM, -DOM, DOM],
        150,
        80,
        "u,v",
        &[0.0, TAU, V0, V0 + TAU],
        "a",
        &[1.0, 0.0],
        "",
        dims,
        &axes,
        &slice,
        &vec![f64::NAN; 2 * dims as usize],
        "",
        &[],
        16,
        &rotation,
        &vec![0.0; rd],
        0.0,
        0,
        false,
        true,
        1,
        on,
        0,
    )
    .map_err(|_| "誤り")
    .unwrap();
    m.used_params()
}

#[test]
fn constant_row_in_slice_reports_its_params() {
    for slice in [false, true] {
        for pos in [0.0, 0.5] {
            for src in ["sqrt(4-a^2)", "x^2+y^2+z^2=a", "x^2+y^2+z^2-a"] {
                let used = used_params_in_slice(src, slice, pos);
                assert!(used.split(',').any(|n| n == "a"), "{src} slice={slice} pos={pos}: [{used}]");
            }
        }
    }
}
