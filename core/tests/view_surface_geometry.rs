//! 曲面の法線・主方向・平行移動（文書 30 の DF6）のテスト。中身は `core/src/views/surface_geometry.rs`。流すのは
//! `cd core && cargo nextest run --cargo-profile fasttest -E 'binary(view_surface_geometry)' < /dev/null`
//!
//! 答えは手計算: 球 $K = 1/R^2$、トーラス $K = \cos v / (r(R + r\cos v))$、緯度の円の一周 $2\pi(1 - \cos\theta)$、円すいの一周 $2\pi(1 - \sin\alpha)$ など。

use graph_core::scene::{Role, Scene, Target, Write};
use graph_core::views::surface_geometry::{take_last, Report};
use std::f64::consts::{FRAC_PI_2, FRAC_PI_3, PI, TAU};

const SPHERE: &str = "(sin(u)cos(v),sin(u)sin(v),cos(u))";
const CYLINDER: &str = "(cos(u),sin(u),v)";
const TORUS: &str = "((2+cos(v))cos(u),(2+cos(v))sin(u),sin(v))";
const CONE: &str = "(u cos(v),u sin(v),u)";
const BALL: ([f64; 2], [f64; 2]) = ([0.0, PI], [0.0, TAU]);
const ROUND: ([f64; 2], [f64; 2]) = ([0.0, TAU], [0.0, TAU]);

struct Drawn {
    kind: String,
    head: String,
    out: Option<(Report, Scene)>,
}

/// 面 1 枚を、画面と同じ入口で描く。`half` は表示範囲の半分、`ranges` は u・v の範囲
fn look(rows: &[&str], ranges: ([f64; 2], [f64; 2]), half: f64, params: &[(&str, f64)], settings: &str) -> Drawn {
    let _ = take_last();
    graph_core::definitions(&rows.join("\n"));
    graph_core::view_settings(settings);
    let names: Vec<&str> = params.iter().map(|p| p.0).collect();
    let values: Vec<f64> = params.iter().flat_map(|p| [p.1, 0.0]).collect();
    let view = [-half, half, -half, half, -half, half];
    let ends = [ranges.0, ranges.1].concat();
    let r = graph_core::plot(
        rows[0], &view, 40, 40, "u,v", &ends, &names.join(","), &values, "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, false, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("{} が描けない", rows[0]));
    Drawn { kind: r.kind(), head: r.scene_head(), out: take_last() }
}

impl Drawn {
    fn report(&self) -> &Report {
        &self.out.as_ref().unwrap_or_else(|| panic!("重ねた絵が無い: {}", self.kind)).0
    }
    fn scene(&self) -> &Scene {
        &self.out.as_ref().unwrap_or_else(|| panic!("重ねた絵が無い: {}", self.kind)).1
    }
    #[track_caller]
    fn says(&self, words: &str) {
        let notes = &self.scene().notes;
        assert!(notes.iter().any(|n| n.contains(words)), "「{words}」が無い: {notes:#?}");
    }
}

#[track_caller]
fn near(got: f64, want: f64, tol: f64) {
    assert!((got - want).abs() <= tol, "{got} のはずが {want}（許す差 {tol}）");
}
fn wrapped(a: f64) -> f64 {
    a - TAU * (a / TAU).round()
}
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
/// 向き（符号は問わない）が同じ
#[track_caller]
fn same_line(got: [f64; 3], want: [f64; 3]) {
    near(dot(got, want).abs() / dot(want, want).sqrt(), 1.0, 1e-6);
}

// ---- 法線の写す先 ----

#[test]
fn nothing_is_drawn_without_settings() {
    for s in ["", "normals=false\nspot0=1", "patch=0.2"] {
        let d = look(&[SPHERE], BALL, 2.0, &[], s);
        assert!(d.out.is_none() && d.head.is_empty(), "{s}");
    }
}

/// 半径 3 の球: 法線の像は、面積が 1/9 倍で向きを保つ
#[test]
fn sphere_shrinks_by_its_curvature() {
    let d = look(&["(3sin(u)cos(v),3sin(u)sin(v),3cos(u))"], BALL, 4.0, &[], "normals=true\nspot0=1\nspot1=2");
    let r = d.report();
    near(r.gauss, 1.0 / 9.0, 1e-7);
    let (area, image) = r.patch.unwrap();
    near(image / area, 1.0 / 9.0, 1e-3);
    // 外向き（r_u × r_v）の法線は、位置と同じ向き
    near(dot(r.normal, r.point), 3.0, 1e-9);
    assert!(r.turning.is_empty());
    let s = d.scene().surface.as_ref().unwrap();
    assert_eq!(s.names, ["u", "v"]);
    assert_eq!(s.at, [1.0, 2.0]);
    assert_eq!(s.fills.len(), 1);
}

/// 円柱: 像は大円の一部につぶれて、面積 0
#[test]
fn cylinder_collapses_to_a_curve() {
    let d = look(&[CYLINDER], ([0.0, TAU], [-2.0, 2.0]), 3.0, &[], "normals=true");
    near(d.report().gauss, 0.0, 1e-7);
    let (area, image) = d.report().patch.unwrap();
    assert!(area > 0.1);
    near(image, 0.0, 1e-9);
    d.says("K = 0・像の面積は 0");
    assert!(d.report().turning.is_empty(), "丸めの誤差を境目にしない");
}

/// 鞍 z = (x² − y²)/2: 原点で K = −1。像は裏返る
#[test]
fn saddle_turns_over() {
    let d = look(&["z=(x^2-y^2)/2"], BALL, 2.0, &[], "normals=true\npatch=0.02\nspot0=0\nspot1=0");
    near(d.report().gauss, -1.0, 1e-7);
    let (area, image) = d.report().patch.unwrap();
    near(image / area, -1.0, 2e-2);
    d.says("裏返る");
    // 範囲の面の塗りは「裏返る」の 1 色だけ
    assert_eq!(d.scene().fills.len(), 1);
    assert!(d.scene().fills[0].name.contains("裏返る"));
}

/// トーラス: K = cos v / (2 + cos v)。符号は、てっぺんと底の円（z = ±1）で変わる
#[test]
fn torus_changes_sign_on_two_circles() {
    for v in [0.3, 1.2, 2.5, PI] {
        let d = look(&[TORUS], ROUND, 3.5, &[], &format!("normals=true\nspot0=0.7\nspot1={v}"));
        near(d.report().gauss, v.cos() / (2.0 + v.cos()), 1e-6);
        assert!(!d.report().turning.is_empty());
        for p in &d.report().turning {
            near(p[2].abs(), 1.0, 5e-3);
        }
    }
    // 境目をまたぐ範囲は、2 色に塗り分ける
    let d = look(&[TORUS], ROUND, 3.5, &[], &format!("normals=true\nspot0=0.7\nspot1={FRAC_PI_2}"));
    assert_eq!(d.scene().fills.len(), 2);
}

/// 反対側の法線: 法線と主曲率の符号だけが変わり、K と像の向きは同じ
#[test]
fn flipping_the_normal_keeps_the_gauss_curvature() {
    let row = "z=x^2+y^2/2";
    let set = "normals=true\nprincipal=true\nspot0=0\nspot1=0";
    let a = look(&[row], BALL, 2.0, &[], set);
    let b = look(&[row], BALL, 2.0, &[], &format!("{set}\nflip=true"));
    near(a.report().gauss, 2.0, 1e-6);
    near(b.report().gauss, 2.0, 1e-6);
    near(a.report().normal[2], 1.0, 1e-9);
    near(b.report().normal[2], -1.0, 1e-9);
    let ((ka, da), (kb, db)) = (a.report().principal.unwrap(), b.report().principal.unwrap());
    near(ka[0], 2.0, 1e-6);
    near(ka[1], 1.0, 1e-6);
    near(kb[0], -1.0, 1e-6);
    near(kb[1], -2.0, 1e-6);
    same_line(da[0], db[1]);
}

/// 陰関数の球と、媒介変数の球で同じ答え
#[test]
fn implicit_surfaces_work_too() {
    let d = look(&["x^2+y^2+z^2=4"], BALL, 3.0, &[], "normals=true\nspot0=1\nspot1=1\nspot2=1.4");
    let r = d.report();
    near(r.gauss, 0.25, 1e-6);
    near(dot(r.point, r.point), 4.0, 1e-9);
    let (area, image) = r.patch.unwrap();
    near(image / area, 0.25, 1e-3);
    assert_eq!(d.scene().surface.as_ref().unwrap().names, ["x", "y", "z"]);
    assert!(matches!(&d.scene().handles[0].write[2], Write::Setting(k) if k == "spot2"));
}

// ---- 主方向 ----

#[test]
fn every_point_of_a_sphere_and_a_plane_is_umbilic() {
    let d = look(&[SPHERE], BALL, 2.0, &[], "principal=true\nspot0=1");
    assert!(d.report().everywhere && d.report().principal.is_none() && d.report().lines.is_empty());
    d.says("すべての点が臍点");
    let d = look(&["z=2x-y+1"], BALL, 2.0, &[], "principal=true");
    assert!(d.report().everywhere && d.report().lines.is_empty());
    d.says("どこも平ら");
    let d = look(&["x^2+y^2+z^2=4"], BALL, 3.0, &[], "principal=true");
    assert!(d.report().everywhere, "陰関数の球");
}

/// 円柱: 主曲率は 0 と −1（法線は外向き）。向きは軸と、それに直交する円
#[test]
fn cylinder_has_lines_and_circles() {
    let d = look(&[CYLINDER], ([0.0, TAU], [-2.0, 2.0]), 3.0, &[], "principal=true\nspot0=0.5\nspot1=0.2");
    let (k, dir) = d.report().principal.unwrap();
    near(k[0], 0.0, 1e-6);
    near(k[1], -1.0, 1e-6);
    same_line(dir[0], [0.0, 0.0, 1.0]);
    assert!(d.report().umbilics.is_empty());
    let lines = &d.report().lines;
    assert!(lines.iter().filter(|l| l.0 == 0).count() > 8 && lines.iter().filter(|l| l.0 == 1).count() > 8);
    for (family, points) in lines {
        for p in points {
            near(p[0].hypot(p[1]), 1.0, 1e-6);
            if *family == 1 {
                near(p[2], points[0][2], 1e-6);
            } else {
                near(p[0], points[0][0], 1e-6);
            }
        }
    }
    // 軸の向きの線は、上から下まで届く
    let long = lines.iter().filter(|l| l.0 == 0).map(|l| (l.1[0][2] - l.1[l.1.len() - 1][2]).abs()).fold(0.0, f64::max);
    near(long, 4.0, 1e-6);
}

/// 回転面の主方向は、経線と緯線（トーラス）
#[test]
fn torus_lines_are_meridians_and_parallels() {
    let d = look(&[TORUS], ROUND, 3.5, &[], "principal=true\nspot0=0.7\nspot1=0.4");
    let (k, _) = d.report().principal.unwrap();
    // r_u × r_v は外向き。経線の曲率 −1、緯線の曲率 −cos v/(2 + cos v)
    near(k[1], -1.0, 1e-6);
    near(k[0], -0.4f64.cos() / (2.0 + 0.4f64.cos()), 1e-6);
    assert!(d.report().umbilics.is_empty());
    for (family, points) in &d.report().lines {
        for p in points {
            if *family == 0 {
                near(p[2], points[0][2], 1e-5);
            } else {
                near((p[1].atan2(p[0]) - points[0][1].atan2(points[0][0])).sin(), 0.0, 1e-5);
            }
        }
    }
}

/// 3 つの軸の違う楕円面 x²/9 + y²/4 + z² = 1 の臍点は 4 つ: x² = 9·5/8、y = 0、z² = 3/8
#[test]
fn an_ellipsoid_has_four_umbilics() {
    for row in ["x^2/9+y^2/4+z^2=1", "(3sin(u)cos(v),2sin(u)sin(v),cos(u))"] {
        let d = look(&[row], BALL, 3.5, &[], "principal=true\nspot0=1\nspot1=1");
        let found = &d.report().umbilics;
        assert_eq!(found.len(), 4, "{row}: {found:?}");
        for p in found {
            near(p[0].abs(), 45f64.sqrt() / 8f64.sqrt(), 1e-3);
            near(p[1], 0.0, 1e-3);
            near(p[2].abs(), (3.0f64 / 8.0).sqrt(), 1e-3);
        }
        assert!(!d.report().lines.is_empty());
    }
}

/// 放物面の臍点は頂点だけ、猿の腰かけの臍点（平らな点）は原点だけ。鞍には無い
#[test]
fn isolated_umbilics_are_marked() {
    for (row, want) in [("z=x^2+y^2", 1), ("z=x^3-3x y^2", 1), ("z=x^2-y^2", 0)] {
        let d = look(&[row], BALL, 1.5, &[], "principal=true\nspot0=0\nspot1=0");
        let found = &d.report().umbilics;
        assert_eq!(found.len(), want, "{row}: {found:?}");
        if want == 1 {
            assert!(found[0].iter().all(|v| v.abs() < 2e-3), "{row}: {found:?}");
            assert!(d.report().principal.is_none(), "{row}: 臍点では向きを決めない");
            d.says("主方向は決まりません");
        }
    }
}

/// つぶれた球（回転の軸が短い）の臍点は、2 つの極。極は媒介変数の範囲の端
#[test]
fn poles_of_a_spheroid_are_umbilic() {
    let d = look(&["(2sin(u)cos(v),2sin(u)sin(v),cos(u))"], BALL, 2.5, &[], "principal=true\nspot0=1");
    let mut z: Vec<f64> = d.report().umbilics.iter().map(|p| p[2]).collect();
    z.sort_by(f64::total_cmp);
    assert_eq!(z.len(), 2, "{:?}", d.report().umbilics);
    near(z[0], -1.0, 1e-6);
    near(z[1], 1.0, 1e-6);
}

/// 円すいの頂点は臍点ではない（とがっている）
#[test]
fn a_cone_tip_is_not_umbilic() {
    let d = look(&[CONE], ([0.0, 2.0], [0.0, TAU]), 2.5, &[], "principal=true");
    assert!(d.report().umbilics.is_empty(), "{:?}", d.report().umbilics);
    let (k, dir) = d.report().principal.unwrap();
    // 母線はまっすぐ、直交する向きの曲率は 1/(√2 u)（u = 1、内向きの法線）
    near(k[0], 0.5f64.sqrt(), 1e-6);
    near(k[1], 0.0, 1e-6);
    near(dir[1][2].abs(), 0.5f64.sqrt(), 1e-6);
}

/// 法断面のグラフ: z = x² の e₁ の断面は、その放物線
#[test]
fn normal_sections_are_the_cut_curves() {
    let d = look(&["z=x^2"], BALL, 2.0, &[], "principal=true\nspot0=0\nspot1=0");
    let g = &d.scene().graphs[0];
    let mut seen = 0;
    for (x, y) in g.xs.iter().zip(&g.series[1].ys).filter(|(_, y)| y.is_finite()) {
        near(*y, x * x, 2e-3);
        seen += 1;
    }
    assert!(seen > 60);
    g.series[2].ys.iter().filter(|y| y.is_finite()).for_each(|y| near(*y, 0.0, 1e-9));
}

// ---- 平行移動 ----

/// 球の緯度 θ の円を一周: ずれは 2π(1 − cos θ)（ふたの面積）
#[test]
fn a_circle_of_latitude_turns_by_the_cap_area() {
    for t in [0.2, 0.7, FRAC_PI_3, 1.4, 2.0, 2.9] {
        let d = look(&[SPHERE], BALL, 2.0, &[], &format!("carry=true\ncurve=({t},t)\nfrom=0\nto=2pi"));
        let r = d.report();
        assert!(r.angle.is_some(), "{t}: {:?}", d.scene().notes);
        near(wrapped(r.angle.unwrap() - TAU * (1.0 - t.cos())), 0.0, 1e-6);
        let (k, area) = r.integral.unwrap();
        near(wrapped(k - r.angle.unwrap()), 0.0, 1e-5);
        // 近いほうの極の側を囲むと数える（南なら、右に見て回るので負）
        let want = if t < FRAC_PI_2 { TAU * (1.0 - t.cos()) } else { -TAU * (1.0 + t.cos()) };
        near(k, want, 1e-5);
        near(area, want, 1e-5);
    }
    // θ = 60° の円は、ちょうど半回転
    let d = look(&[SPHERE], BALL, 2.0, &[], "carry=true\ncurve=(pi/3,t)");
    near(d.report().angle.unwrap().abs(), PI, 1e-6);
}

/// 半径によらない: 半径 3 の球でも角度は同じで、面積だけ 9 倍
#[test]
fn the_angle_does_not_depend_on_the_radius() {
    let d = look(&["(3sin(u)cos(v),3sin(u)sin(v),3cos(u))"], BALL, 4.0, &[], "carry=true\ncurve=(0.8,t)");
    let (k, area) = d.report().integral.unwrap();
    near(k, TAU * (1.0 - 0.8f64.cos()), 1e-5);
    near(area, 9.0 * k, 1e-4);
    near(d.report().angle.unwrap(), k, 1e-5);
    d.says("ずれと等しい");
}

/// 平らな面・円柱に巻いた小さな円: ずれは 0
#[test]
fn flat_surfaces_do_not_turn() {
    for (row, curve) in [("z=2x-y", "(cos(t),sin(t)/2)"), (CYLINDER, "(1+cos(t)/2,sin(t))"), ("(u,v,sin(u))", "(3+cos(t),sin(2t))")] {
        let d = look(&[row], ([0.0, TAU], [-2.0, 2.0]), 3.0, &[], &format!("carry=true\ncurve={curve}"));
        near(d.report().angle.unwrap(), 0.0, 1e-8);
        near(d.report().integral.unwrap().0, 0.0, 1e-6);
    }
}

/// 円柱・トーラスを一回りする曲線は、面の一部を囲まない
#[test]
fn a_loop_around_a_tube_encloses_nothing() {
    for (row, curve) in [(CYLINDER, "(t,0.3)"), (TORUS, "(t,1)"), (TORUS, "(1,t)")] {
        let d = look(&[row], ROUND, 3.5, &[], &format!("carry=true\ncurve={curve}"));
        assert!(d.report().integral.is_none() && d.report().angle.is_some(), "{row}");
        d.says("囲んでいません");
    }
}

/// 鞍・トーラスの上の閉じた曲線: ずれ = 囲んだ所の曲率の積分（別の計算どうし）
#[test]
fn the_angle_equals_the_integral_on_any_surface() {
    for (row, curve, sign) in [("z=x y", "(cos(t),sin(t))", -1.0), ("z=x^2+y^2", "(cos(t)/2+0.3,sin(t)/2)", 1.0), (TORUS, "(1+cos(t)/2,sin(t)/2)", 1.0), (TORUS, "(1+cos(t)/2,3+sin(t)/2)", -1.0)] {
        let d = look(&[row], ROUND, 3.5, &[], &format!("carry=true\ncurve={curve}"));
        let r = d.report();
        let (k, area) = r.integral.unwrap();
        assert!(k * sign > 0.0 && area > 0.0, "{row}: {k}");
        near(wrapped(r.angle.unwrap() - k), 0.0, 1e-5);
    }
    // 放物面 z = r²/2 の円 r = 1: ずれは 2π(1 − 1/√2)
    let d = look(&["z=(x^2+y^2)/2"], BALL, 2.0, &[], "carry=true\ncurve=(cos(t),sin(t))");
    near(wrapped(d.report().angle.unwrap() - TAU * (1.0 - 0.5f64.sqrt())), 0.0, 1e-6);
    near(d.report().integral.unwrap().0, TAU * (1.0 - 0.5f64.sqrt()), 1e-5);
}

/// 反対回り・2 周: ずれは −1 倍・2 倍
#[test]
fn direction_and_turns_count() {
    let run = |curve: &str| {
        let d = look(&["z=(x^2+y^2)/2"], BALL, 2.0, &[], &format!("carry=true\ncurve={curve}"));
        (d.report().angle.unwrap(), d.report().integral.unwrap())
    };
    let (a, k) = run("(cos(t)/2,sin(t)/2)");
    let (b, l) = run("(cos(t)/2,-sin(t)/2)");
    let (c, m) = run("(cos(2t)/2,sin(2t)/2)");
    near(b, -a, 1e-6);
    near(l.0, -k.0, 1e-6);
    near(c, 2.0 * a, 1e-6);
    near(m.0, 2.0 * k.0, 1e-5);
}

/// 円すい: 曲率はどこも 0 でも、頂点のまわりを回ると 2π(1 − 1/√2) ずれる（頂点に集まっている）
#[test]
fn a_cone_keeps_its_curvature_at_the_tip() {
    let d = look(&[CONE], ([0.0, 2.0], [0.0, TAU]), 2.5, &[], "carry=true\ncurve=(1,t)");
    let want = TAU * (1.0 - 0.5f64.sqrt());
    near(wrapped(d.report().angle.unwrap().abs() - want), 0.0, 1e-6);
    near(d.report().integral.unwrap().0, 0.0, 1e-6);
    d.says("とがった点");
}

/// 測地線の三角形: 角の和 − 180° = ずれ = 曲率の積分
#[test]
fn geodesic_triangles_show_the_angle_excess() {
    // 半径 1 の球の 1/8（陰関数）: 角は 3 つとも 90°
    let d = look(&["x^2+y^2+z^2=1"], BALL, 1.5, &[], "carry=true\npath=polygon\ncorners=(1,0,0),(0,1,0),(0,0,1)");
    let r = d.report();
    near(r.angle.unwrap().abs(), FRAC_PI_2, 1e-6);
    r.angles.iter().for_each(|a| near(*a, FRAC_PI_2, 1e-3));
    near(r.integral.unwrap().0.abs(), FRAC_PI_2, 1e-3);
    d.says("角の和 270°");
    // 媒介変数の球の三角形と、鞍の上の三角形（和が 180° より小さい）
    for (row, corners, more) in [(SPHERE, "(1,0),(2,0.3),(1.4,1.2)", true), ("z=x y", "(0,0),(1,0.2),(0.3,1)", false)] {
        let d = look(&[row], BALL, 2.0, &[], &format!("carry=true\npath=polygon\ncorners={corners}"));
        let r = d.report();
        let excess = r.angles.iter().sum::<f64>() - PI;
        assert_eq!(excess > 0.0, more, "{row}: {excess}");
        near(excess.abs(), r.integral.unwrap().0.abs(), 1e-3);
        near(wrapped(r.angle.unwrap() - r.integral.unwrap().0), 0.0, 1e-5);
    }
}

/// まっすぐな線（大円）に沿って運ぶと、進む向きとの角度は変わらない。初めの向きは ⚙ の値
#[test]
fn a_geodesic_keeps_the_angle() {
    let d = look(&[SPHERE], BALL, 2.0, &[], "carry=true\ncurve=(pi/2,t)\ndir=35");
    assert!(d.report().bearing.len() > 100);
    d.report().bearing.iter().for_each(|b| near(*b, 35.0, 1e-4));
    // 緯度の円は曲がっているので変わる。一周のずれは初めの向きによらない
    let run = |dir: f64| look(&[SPHERE], BALL, 2.0, &[], &format!("carry=true\ncurve=(0.7,t)\ndir={dir}"));
    let (a, b) = (run(0.0), run(100.0));
    near(a.report().angle.unwrap(), b.report().angle.unwrap(), 1e-9);
    near(b.report().bearing[0], 100.0, 1e-4);
    // 終わりの角度は、初めの角度 + 一周のずれ
    let end = b.report().bearing.last().unwrap() - 100.0;
    near(wrapped(end.to_radians() - b.report().angle.unwrap()), 0.0, 1e-5);
    assert!((a.report().bearing.last().unwrap() - a.report().bearing[0]).abs() > 90.0);
}

/// 陰関数の面では (x, y, z) の曲線を面の上へ寄せて運ぶ
#[test]
fn curves_are_moved_onto_implicit_surfaces() {
    let d = look(&["x^2+y^2+z^2=4"], BALL, 3.0, &[], "carry=true\ncurve=(cos(t),sin(t),1.8)");
    // 寄せた先は z = 2·1.8/√(1 + 1.8²) の円
    let z = 1.8 / (1.0f64 + 1.8 * 1.8).sqrt();
    let want = TAU * (1.0 - z);
    near(wrapped(d.report().angle.unwrap().abs() - want), 0.0, 1e-3);
    near(d.report().integral.unwrap().0.abs(), want, 2e-3);
}

/// メビウスの帯の一周は裏側へ出るので、角度を比べない。開いた曲線も
#[test]
fn reversed_and_open_curves_are_not_compared() {
    let mobius = "((2+v cos(u/2))cos(u),(2+v cos(u/2))sin(u),v sin(u/2))";
    let d = look(&[mobius], ([0.0, TAU], [-0.5, 0.5]), 3.0, &[], "carry=true\ncurve=(t,0)");
    assert!(d.report().angle.is_none());
    d.says("裏側");
    let d = look(&[SPHERE], BALL, 2.0, &[], "carry=true\ncurve=(1+t/10,t)");
    assert!(d.report().angle.is_none() && d.report().integral.is_none());
    d.says("始点に戻らない");
}

/// ▶ のコマ: 矢印の長さは変わらず、曲線の上を進む
#[test]
fn frames_move_one_arrow_along_the_curve() {
    let d = look(&[SPHERE], BALL, 2.0, &[], "carry=true\ncurve=(0.7,t)\nnormals=true\nprincipal=true\nspot0=1");
    let s = d.scene();
    let f = s.frames.as_ref().unwrap();
    assert_eq!(f.tracks[0].target, Target::Arrows);
    let per = 6 * s.arrows.len();
    let moving = s.arrows.iter().position(|a| a.role == Role::Result).unwrap();
    let mut lengths = Vec::new();
    for frame in f.tracks[0].data.chunks_exact(per) {
        let a = &frame[6 * moving..6 * moving + 6];
        lengths.push((0..3).map(|k| (a[k + 3] - a[k]).powi(2)).sum::<f64>().sqrt());
        near(a[2], 0.7f64.cos(), 0.03);
    }
    lengths.iter().for_each(|l| near(*l, lengths[0], 1e-9));
    near(*f.times.last().unwrap(), TAU * 0.7f64.sin(), 1e-4);
    assert_eq!(f.texts.len(), f.times.len());
}

// ---- スライダー・誤り ----

/// 面・曲線の式にスライダーを使える。同じ名前の変数 t のスライダーがあっても、曲線の文字は t
#[test]
fn sliders_work_in_the_surface_and_the_curve() {
    let d = look(&["(a sin(u)cos(v),a sin(u)sin(v),a cos(u))"], BALL, 4.0, &[("a", 2.0), ("b", 0.5)], "carry=true\nnormals=true\nspot0=1\ncurve=(b,t)");
    near(d.report().gauss, 0.25, 1e-6);
    near(d.report().angle.unwrap(), TAU * (1.0 - 0.5f64.cos()), 1e-6);
}

/// 名前を付けた面・閉じた曲線の名前も使える
#[test]
fn named_surfaces_and_curves() {
    let rows = ["S(u,v)=((2+cos(v))cos(u),(2+cos(v))sin(u),sin(v))", "c(t)=(cos(t),sin(t)/2)"];
    let d = look(&rows, ROUND, 3.5, &[], "carry=true\ncurve=c(t)");
    near(wrapped(d.report().angle.unwrap() - d.report().integral.unwrap().0), 0.0, 1e-5);
    let one = look(&[TORUS], ROUND, 3.5, &[], "carry=true\ncurve=(cos(t),sin(t)/2)");
    near(one.report().angle.unwrap(), d.report().angle.unwrap(), 1e-9);
}

/// 曲線の誤りは文だけで、面とほかの絵は残る
#[test]
fn a_bad_curve_does_not_hide_the_rest() {
    for (settings, words) in [
        ("curve=(1,q)", "'q'"),
        ("curve=(1,2,t)", "2 つの成分"),
        ("curve=(1,2)", "1 点にとどまって"),
        ("curve=(1,t)\nfrom=1\nto=1", "始まりと終わりが同じ"),
        ("path=polygon\ncorners=(1,2),(1,1)", "3 つ以上"),
        ("path=polygon\ncorners=(0,0),(1,1),(1,2)", "1 番目"),
    ] {
        let d = look(&[SPHERE], BALL, 2.0, &[], &format!("normals=true\nspot0=1\ncarry=true\n{settings}"));
        d.says(words);
        assert!(d.report().patch.is_some());
    }
}

/// 強く曲がる面でも、欄が空のままで比べられる（範囲・曲線が、曲がりに合わせて小さくなる）
#[test]
fn defaults_follow_the_curvature() {
    for (row, x) in [("z=x^2-y^2/2", 0.1), ("z=5x^2+3y^2", 0.1), ("z=sin(3x)cos(3y)", 0.5)] {
        for path in ["curve", "polygon"] {
            let d = look(&[row], BALL, 10.0, &[], &format!("normals=true\ncarry=true\npath={path}\nspot0={x}\nspot1=0"));
            let r = d.report();
            let (area, image) = r.patch.unwrap();
            assert!(image * r.gauss > 0.0 && (image / area / r.gauss - 1.0).abs() < 0.5, "{row}: {} と {}", image / area, r.gauss);
            let (Some(a), Some((k, _))) = (r.angle, r.integral) else { panic!("{row} {path}: {:?}", d.scene().notes) };
            near(wrapped(a - k), 0.0, 1e-3);
        }
    }
}

/// 極を選ぶと、決まらないと知らせる（ほかの点の線は引く）
#[test]
fn the_pole_has_no_normal_from_the_parameters() {
    let d = look(&["(2sin(u)cos(v),2sin(u)sin(v),cos(u))"], BALL, 2.5, &[], "principal=true\nnormals=true\nspot0=0");
    d.says("法線の向きが決まりません");
    assert!(d.report().principal.is_none() && !d.report().lines.is_empty());
}

/// 欄を空にしたときの曲線: 球はそのまわりの一周、鞍は選んだ点のまわり、陰関数も
#[test]
fn empty_fields_still_draw_a_closed_curve() {
    for (row, ranges) in [(SPHERE, BALL), ("z=x y", BALL), (TORUS, ROUND), ("x^2+y^2-z^2=1", BALL)] {
        for path in ["curve", "polygon"] {
            let d = look(&[row], ranges, 3.0, &[], &format!("carry=true\npath={path}\nspot0=0.9\nspot1=0.6"));
            let r = d.report();
            let (Some(a), Some((k, _))) = (r.angle, r.integral) else { panic!("{row} {path}: {:?}", d.scene().notes) };
            near(wrapped(a - k), 0.0, 2e-3);
        }
    }
}
