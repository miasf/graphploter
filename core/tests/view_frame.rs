//! 曲線・曲面の枠（文書 25 の FV10）のテスト。中身は `core/src/views/frame.rs`。
//! 書き方の見本は `core/tests/view_probe.rs`、図を文の並びで書く道具 `Sheet` は `core/tests/common/view.rs`。流すのは
//! `cd core && cargo nextest run --cargo-profile fasttest -E 'binary(view_frame)' < /dev/null`
#[path = "common/view.rs"]
mod view;

use graph_core::scene::{Follow, Scene, P3};
use graph_core::timing;
use graph_core::views::frame::{moving_frame, Missing};
use std::f64::consts::{FRAC_PI_2, PI, SQRT_2, TAU};
use view::{points, Sheet};

const HELIX: &str = "{gamma}(t)=(r cos(t), r sin(t), h t)";
const ELLIPSE: &str = "{gamma}(t)=(2 cos(t), sin(t))";
const FRAME: &str = "{frame}({gamma},a)";

fn sub(a: P3, b: P3) -> P3 {
    [0, 1, 2].map(|k| a[k] - b[k])
}
fn dot(a: P3, b: P3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn len(a: P3) -> f64 {
    dot(a, a).sqrt()
}
#[track_caller]
fn near(got: f64, want: f64, tol: f64) {
    assert!((got - want).abs() <= tol * want.abs().max(1.0), "{got} のはずが {want}（許す差 {tol}）");
}
#[track_caller]
fn near3(got: P3, want: P3, tol: f64) {
    (0..3).for_each(|k| assert!((got[k] - want[k]).abs() <= tol, "{got:?} のはずが {want:?}"));
}

/// 位置 a での絵（曲線の行と frame の行だけ）
fn at(curve: &str, a: f64, solid: bool) -> Scene {
    let s = Sheet::new(&[curve, FRAME]).param("a", a);
    if solid { s.solid() } else { s }.scene(1)
}

/// [`at`] で、曲線の範囲を −3 〜 3 にしたもの
fn both_sides(curve: &str, a: f64, solid: bool) -> Scene {
    let s = Sheet::new(&[curve, FRAME]).param("a", a).set("@gamma range.t", "-3,3");
    if solid { s.solid() } else { s }.scene(1)
}

/// 小さなグラフの、今の位置での値（曲率・捩率の順）
fn now(s: &Scene) -> Vec<f64> {
    s.graphs
        .iter()
        .map(|g| {
            let Follow::At(a) = g.follow else { panic!("今の位置が無い") };
            g.series[0].ys[g.xs.iter().position(|x| *x == a).expect("グラフの点に今の位置がある")]
        })
        .collect()
}

/// 接触円の（中心, 半径）。円の点が全部、中心から同じ遠さにあることも見る
fn circle(s: &Scene) -> (P3, f64) {
    let layer = s.lines.iter().find(|l| l.name == "接触円").expect("接触円");
    let center = points(&s.points[1])[0];
    let r = len(sub(points(&s.points[0])[0], center));
    for p in points(layer) {
        near(len(sub(p, center)) / r, 1.0, 1e-9);
    }
    (center, r)
}

/// 矢印の（札, 向き。長さ 1 にしたもの）
fn arrows(s: &Scene) -> Vec<(String, P3)> {
    s.arrows.iter().map(|a| (a.tag.clone(), sub(a.to, a.from))).map(|(t, v)| (t, v.map(|c| c / len(v)))).collect()
}
fn arrow(s: &Scene, tag: &str) -> P3 {
    arrows(s).into_iter().find(|a| a.0 == tag).unwrap_or_else(|| panic!("矢印 {tag} が無い")).1
}

fn says(s: &Scene, text: &str) -> bool {
    s.notes.iter().any(|n| n.contains(text))
}
#[track_caller]
fn has(s: &Scene, text: &str) {
    assert!(says(s, text), "「{text}」が無い: {:?}", s.notes);
}

#[test]
fn a_helix_has_constant_curvature_and_torsion() {
    for (r, h) in [(1.0, 1.0), (2.0, 0.5), (3.0, -0.7)] {
        for a in [0.0, 0.7, 4.0] {
            let s = Sheet::new(&[HELIX, FRAME]).param("r", r).param("h", h).param("a", a).solid().scene(1);
            let d = r * r + h * h;
            let v = now(&s);
            near(v[0], r / d, 1e-11);
            near(v[1], h / d, 1e-11);
            // どこでも同じ
            assert!(s.graphs[0].series[0].ys.iter().all(|k| (k - r / d).abs() < 1e-11));
            assert!(s.graphs[1].series[0].ys.iter().all(|k| (k - h / d).abs() < 1e-11));
            near(circle(&s).1, d / r, 1e-10);
            has(&s, if h > 0.0 { "右ねじ" } else { "左ねじ" });
        }
    }
}

#[test]
fn the_three_arrows_are_orthonormal() {
    // 描く前の値: 長さ 1・互いに直交・右手系
    let curve = |t: f64| ([1.0, 2.0 * t, 3.0 * t * t], [0.0, 2.0, 6.0 * t], [0.0, 0.0, 6.0]);
    for t in [-1.3, 0.0, 0.4, 2.0] {
        let (d1, d2, d3) = curve(t);
        let f = moving_frame(d1, d2, d3, TAU);
        assert_eq!(f.missing, Missing::Nothing);
        for v in [f.t, f.n, f.b] {
            near(len(v), 1.0, 1e-14);
        }
        for (u, v) in [(f.t, f.n), (f.n, f.b), (f.t, f.b)] {
            assert!(dot(u, v).abs() < 1e-14);
        }
        let cross = [f.t[1] * f.n[2] - f.t[2] * f.n[1], f.t[2] * f.n[0] - f.t[0] * f.n[2], f.t[0] * f.n[1] - f.t[1] * f.n[0]];
        near3(cross, f.b, 1e-14);
        // (t, t², t³): κ = 2√(1+9t²+9t⁴)/(1+4t²+9t⁴)^{3/2}、τ = 3/(1+9t²+9t⁴)
        let g = 1.0 + 9.0 * t * t + 9.0 * t.powi(4);
        near(f.kappa, 2.0 * g.sqrt() / (1.0 + 4.0 * t * t + 9.0 * t.powi(4)).powf(1.5), 1e-13);
        near(f.tau, 3.0 / g, 1e-13);
    }
    // 描いた 3 本は、どれも同じ長さ
    let s = at("{gamma}(t)=(t,t^2,t^3)", 0.4, true);
    let l: Vec<f64> = s.arrows.iter().map(|a| len(sub(a.to, a.from))).collect();
    assert_eq!(s.arrows.iter().map(|a| a.tag.as_str()).collect::<Vec<_>>(), ["T", "N", "B"]);
    assert!(l[0] > 0.0 && l.iter().all(|v| (v / l[0] - 1.0).abs() < 1e-12), "{l:?}");
}

#[test]
fn circles_of_a_parabola_and_an_ellipse() {
    let s = at("{gamma}(t)=(t,t^2)", 0.0, false);
    let (c, r) = circle(&s);
    near(r, 0.5, 1e-13);
    near3(c, [0.0, 0.5, 0.0], 1e-13);
    // 端は b²/a = 1/2、平らな所は a²/b = 4
    for (a, want, center) in [(0.0, 0.5, [1.5, 0.0, 0.0]), (PI, 0.5, [-1.5, 0.0, 0.0]), (FRAC_PI_2, 4.0, [0.0, -3.0, 0.0])] {
        let (c, r) = circle(&at(ELLIPSE, a, false));
        near(r, want, 1e-12);
        near3(c, center, 1e-12);
    }
}

#[test]
fn a_line_has_only_a_tangent() {
    // 速さが変わっても、まっすぐなら同じ
    for curve in ["{gamma}(t)=(3t+1,-2t)", "{gamma}(t)=(t^3+t,2t^3+2t)"] {
        let s = at(curve, 0.5, false);
        has(&s, "法線の向きが決まりません");
        assert_eq!(s.arrows.iter().map(|a| a.tag.as_str()).collect::<Vec<_>>(), ["T"], "{curve}");
        assert!(s.lines.iter().all(|l| l.name != "接触円"));
    }
    let s = at("{gamma}(t)=(t,2t,2t)", 0.5, true);
    has(&s, "法線の向きが決まりません");
    near3(arrow(&s, "T"), [1.0 / 3.0, 2.0 / 3.0, 2.0 / 3.0], 1e-14);
}

#[test]
fn an_inflection_loses_the_normal_and_turns_it_over() {
    let curve = "{gamma}(t)=(t,t^3)";
    let (before, on, after) = (both_sides(curve, -0.5, false), both_sides(curve, 0.0, false), both_sides(curve, 0.5, false));
    // 符号つきの曲率: 右に曲がる（−）から、左に曲がる（＋）へ。κ = 6t/(1+9t⁴)^{3/2}
    let want = 3.0 / (1.0f64 + 9.0 / 16.0).powf(1.5);
    near(now(&before)[0], -want, 1e-13);
    near(now(&on)[0], 0.0, 1e-13);
    near(now(&after)[0], want, 1e-13);
    has(&before, "右に曲がる");
    has(&after, "左に曲がる");
    // 法線は、いつも曲がる側（円の中心の側）
    assert!(arrow(&before, "N")[1] < 0.0 && arrow(&after, "N")[1] > 0.0);
    has(&on, "法線の向きが決まりません");
    assert_eq!(on.arrows.len(), 1);
    // 下の欄の数は変わらない（行の高さが動かない）
    assert_eq!((before.graphs.len(), on.graphs.len()), (1, 1));
}

#[test]
fn stops_and_corners_say_why() {
    // 尖った所（速さ 0）
    let s = at("{gamma}(t)=(t^2,t^3)", 0.0, false);
    has(&s, "速さが 0");
    assert!(s.arrows.is_empty());
    assert_eq!(points(&s.points[0]), [[0.0; 3]]);
    // 折れた所
    let s = at("{gamma}(t)=(t,abs(t))", 0.0, false);
    has(&s, "折れて");
    assert!(s.arrows.is_empty());
    assert!(!at("{gamma}(t)=(t,abs(t))", 0.1, false).arrows.is_empty());
    // 動かない点
    has(&at("{gamma}(t)=(1+0t,2)", 0.3, false), "速さが 0");
    // 値の無い所
    let s = at("{gamma}(t)=(t,ln(t))", -1.0, false);
    has(&s, "値がありません");
    assert!(s.arrows.is_empty() && s.points.iter().all(|p| p.is_empty()));
}

#[test]
fn speed_does_not_change_curvature() {
    // 同じ曲線を u = t³ + t の速さで動く。t = 0.6 と u = 0.816 は同じ点
    let (t, u) = (0.6, 0.6f64.powi(3) + 0.6);
    let a = at("{gamma}(t)=(cos(t),sin(2t),t^2)", u, true);
    let b = at("{gamma}(t)=(cos(t^3+t),sin(2(t^3+t)),(t^3+t)^2)", t, true);
    for (p, q) in now(&a).iter().zip(now(&b)) {
        near(*p, q, 1e-11);
    }
    for tag in ["T", "N", "B"] {
        near3(arrow(&a, tag), arrow(&b, tag), 1e-12);
    }
    // 逆向きに進むと、平面の符号つきの曲率だけ符号が変わり、法線（曲がる側）は同じ
    let (a, b) = (at(ELLIPSE, 1.0, false), both_sides("{gamma}(t)=(2 cos(-t),sin(-t))", -1.0, false));
    near(now(&a)[0], -now(&b)[0], 1e-13);
    near3(arrow(&a, "N"), arrow(&b, "N"), 1e-13);
}

#[test]
fn moving_and_mirroring_the_curve() {
    let (a, x, y, z) = (0.8, "(t cos(t))", "(t sin(t))", "exp(t/3)");
    let base = now(&at(&format!("{{gamma}}(t)=({x},{y},{z})"), a, true));
    assert!(base[1].abs() > 1e-3);
    // z 軸のまわりに 30° 回してから x 軸のまわりに 90° 回し、(5, −2, 7) ずらす
    let (c, s) = (3f64.sqrt() / 2.0, 0.5);
    let (u, v) = (format!("({c}{x}-{s}{y})"), format!("({s}{x}+{c}{y})"));
    let moved = now(&at(&format!("{{gamma}}(t)=({u}+5,-{z}-2,{v}+7)"), a, true));
    near(moved[0], base[0], 1e-12);
    near(moved[1], base[1], 1e-11);
    // 鏡に映すと、捩率の符号だけが変わる
    let mirror = now(&at(&format!("{{gamma}}(t)=(-{x},{y},{z})"), a, true));
    near(mirror[0], base[0], 1e-13);
    near(mirror[1], -base[1], 1e-12);
    // 2 倍に大きくすると、どちらも半分
    let twice = now(&at(&format!("{{gamma}}(t)=(2{x},2{y},2{z})"), a, true));
    near(twice[0], base[0] / 2.0, 1e-13);
    near(twice[1], base[1] / 2.0, 1e-12);
}

#[test]
fn names_do_not_matter() {
    let want = at(ELLIPSE, 1.2, false);
    for (def, row) in [
        ("c(t)=(2 cos(t), sin(t))", "{frame}(c,a)"),
        ("{gamma}_1(s)=(2 cos(s), sin(s))", "{frame}({gamma}_1,a)"),
        ("r(a)=(2 cos(a), sin(a))", "{frame}(r,a)"),
        ("{vec_r}(theta)=(2 cos(theta), sin(theta))", "{frame}({vec_r}(theta),a)"),
        ("k=1", "{frame}((2 cos(t), sin(t)),a)"),
        ("P(t)=⟦2 cos(t);sin(t)⟧", "{frame}(P,a)"),
    ] {
        let s = Sheet::new(&[def, row]).param("a", 1.2).scene(1);
        near(now(&s)[0], now(&want)[0], 1e-14);
        near3(arrow(&s, "T"), arrow(&want, "T"), 1e-14);
        near3(circle(&s).0, circle(&want).0, 1e-13);
    }
    // 位置は式でもよい。同じ名前の文字 t のスライダーがあっても、曲線の文字は曲線のもの
    let s = Sheet::new(&[ELLIPSE, "{frame}({gamma},2b+0.2)"]).param("b", 0.5).param("t", 9.0).scene(1);
    near(now(&s)[0], now(&want)[0], 1e-14);
}

#[test]
fn other_kinds_of_curves() {
    // 複素数の曲線（だんだん広がる渦 e^{(0.2+i)t}: κ = 1/(√(1.04) r)·…。|γ′| = √1.04 r で κ = 1/(√1.04 r)）
    let s = at("{gamma}(t)=exp((0.2+i)t)", 1.0, false);
    near(now(&s)[0], 1.0 / (1.04f64.sqrt() * 0.2f64.exp()), 1e-12);
    // 関数のグラフ y = f(x): f = cosh の κ = 1/cosh²
    let s = Sheet::new(&["f(x)=cosh(x)", "{frame}(f,a)"]).param("a", 0.7).scene(1);
    near(now(&s)[0], 1.0 / 0.7f64.cosh().powi(2), 1e-13);
    near(points(&s.points[0])[0][1], 0.7f64.cosh(), 1e-15);
    // 積分で書いた曲線（曲率が道のりに比例）: κ = 2s
    let s = at("{gamma}(t)=(@int(p,0,t)(cos(p^2)),@int(p,0,t)(sin(p^2)))", 1.1, false);
    near(now(&s)[0], 2.2, 1e-12);
    // 場合分けでつないだ曲線: まっすぐな道から半径 1 の円へ。つなぎ目で曲率が跳ぶ
    let road = "{gamma}(t)=(@cases(t,t<0;sin(t),t>=0),@cases(0,t<0;1-cos(t),t>=0))";
    has(&at(road, 0.0, false), "曲率が跳んで");
    let s = at(road, 0.5, false);
    near(now(&s)[0], 1.0, 1e-13);
    assert!(!says(&s, "跳んで"));
    has(&at(road, -0.5, false), "法線の向きが決まりません");
}

#[test]
fn sliders_in_the_curve_are_used() {
    let sheet = Sheet::new(&["{gamma}(t)=(p cos(t),q sin(t))", FRAME]).param("p", 3.0).param("q", 1.0).param("a", 0.0);
    near(circle(&sheet.scene(1)).1, 1.0 / 3.0, 1e-13);
    near(circle(&sheet.clone().param("q", 2.0).scene(1)).1, 4.0 / 3.0, 1e-13);
    let l = sheet.read(1).unwrap();
    for n in ["p", "q", "a"] {
        assert!(l.used_params.iter().any(|u| u == n), "{n}: {:?}", l.used_params);
    }
    assert!(l.used.iter().any(|u| u == "gamma"));
}

#[test]
fn a_plane_curve_in_space_and_a_space_curve_from_above() {
    // 平面の曲線を 3D で: z = 0 の上。従法線は、左に曲がる所で上向き
    let s = at(ELLIPSE, 1.0, true);
    near3(arrow(&s, "B"), [0.0, 0.0, 1.0], 1e-15);
    assert_eq!(s.graphs.len(), 1);
    // 空間の曲線を 2D で: 上から見た絵（z = 0）でも、曲率・捩率は空間のもの
    let s = Sheet::new(&[HELIX, FRAME]).param("r", 1.0).param("h", 1.0).param("a", 0.3).scene(1);
    near(now(&s)[0], 0.5, 1e-13);
    near(now(&s)[1], 0.5, 1e-13);
    assert!(s.arrows.iter().all(|a| a.from[2] == 0.0 && a.to[2] == 0.0));
    has(&s, "上から見た");
}

#[test]
fn the_graph_covers_the_range_of_the_curve() {
    let s = Sheet::new(&["{gamma}(s)=(s,s^2)", FRAME]).param("a", 0.25).set("@gamma range.s", "-1,3");
    let g = &s.scene(1).graphs[0];
    assert_eq!((g.xs[0], *g.xs.last().unwrap(), g.follow), (-1.0, 3.0, Follow::At(0.25)));
    assert!(g.xs.windows(2).all(|w| w[0] < w[1]));
    for (x, y) in g.xs.iter().zip(&g.series[0].ys) {
        near(*y, 2.0 / (1.0 + 4.0 * x * x).powf(1.5), 1e-13);
    }
    // 範囲の外でも描けて、そう言う
    let s = s.param("a", 5.0).scene(1);
    assert_eq!(s.arrows.len(), 2);
    has(&s, "範囲の外");
}

#[test]
fn a_cusp_does_not_flatten_the_graph() {
    // サイクロイドは端で曲率が無限に大きくなる。止まる点のすぐ近くは切って、ほかの所の形が見える高さにする
    let s = at("{gamma}(t)=(t-sin(t),1-cos(t))", PI, false);
    let ys = &s.graphs[0].series[0].ys;
    assert!(ys[0].is_nan() && ys.last().unwrap().is_nan());
    // κ = −1/(4 sin(t/2))（右に曲がる）
    near(now(&s)[0], -0.25, 1e-13);
    let low = ys.iter().copied().filter(|v| v.is_finite()).fold(0.0, f64::min);
    assert!(low > -8.0, "{low}");
    // 細い楕円の端の鋭い山は、本当の値なので切らない（κ = 20/1 = 20）
    let s = at("{gamma}(t)=(20cos(t),sin(t))", 1.0, false);
    near(s.graphs[0].series[0].ys[0], 20.0, 1e-12);
}

#[test]
fn a_nearly_straight_curve_has_a_smooth_circle() {
    // 半径 10⁶ の円でも、画面の中では曲線に接して見える（折れ線のずれが 1 画素より小さい）
    let s = at("{gamma}(t)=(t,t^2/2000000)", 0.0, false);
    let layer = s.lines.iter().find(|l| l.name == "接触円").unwrap();
    let p: Vec<P3> = points(layer).into_iter().filter(|p| p[0].abs() <= 12.0 && p[1].abs() <= 12.0).collect();
    assert!(p.len() > 40, "{}", p.len());
    assert!(p.windows(2).all(|w| len(sub(w[0], w[1])) < 1.0));
    assert!(p.iter().all(|q| (q[1] - q[0] * q[0] / 2e6).abs() < 1e-9));
    assert!(layer.len() < 20_000);
}

#[test]
fn the_evolute_is_the_path_of_the_centers() {
    // 楕円 (2cos t, sin t) の縮閉線は (3/2 cos³t, −3 sin³t)
    let s = Sheet::new(&[ELLIPSE, FRAME]).param("a", 1.0).set("evolute", true).scene(1);
    let l = s.lines.iter().find(|l| l.name == "縮閉線").unwrap();
    let p: Vec<P3> = points(l).into_iter().filter(|p| p[0].is_finite()).collect();
    assert!(p.len() > 200);
    for q in p {
        near((q[0] / 1.5).abs().powf(2.0 / 3.0) + (q[1] / 3.0).abs().powf(2.0 / 3.0), 1.0, 1e-9);
    }
    // 変曲点で遠くへ行く所は、つながない
    let s = Sheet::new(&["{gamma}(t)=(t,sin(t))", FRAME]).param("a", 1.0).set("evolute", "true").scene(1);
    let p = points(s.lines.iter().find(|l| l.name == "縮閉線").unwrap());
    let jumps = p.windows(2).filter(|w| w[0][0].is_finite() && w[1][0].is_finite() && (w[0][1] > 5.0) != (w[1][1] > 5.0) && len(sub(w[0], w[1])) > 40.0).count();
    assert_eq!(jumps, 0);
    assert!(p.iter().any(|q| q[0].is_nan()));
}

#[test]
fn velocity_and_acceleration_split() {
    // (t, t²) の t = 1: v = (1,2)、加速度 (0,2) = 接線 4/√5 + 法線 2/√5
    let s = Sheet::new(&["{gamma}(t)=(t,t^2)", FRAME]).param("a", 1.0).set("arrows", "motion").scene(1);
    let get = |tag: &str| s.arrows.iter().find(|a| a.tag == tag).map(|a| sub(a.to, a.from)).unwrap();
    let (v, acc, along, across) = (get("v"), get("a"), get("aT"), get("aN"));
    near(v[1] / v[0], 2.0, 1e-14);
    near(acc[0], 0.0, 1e-14);
    near3([0, 1, 2].map(|k| along[k] + across[k]), acc, 1e-13);
    near(len(along) / len(across), 2.0, 1e-13);
    assert!(dot(along, across).abs() < 1e-13);
    has(&s, "速さ 2.2361");
    // 同じ速さで回る円では、加速度の全部が法線の向き（重なる矢印は 1 本にまとめる）
    let s = Sheet::new(&["{gamma}(t)=(cos(t),sin(t))", FRAME]).param("a", 1.0).set("arrows", "motion").scene(1);
    assert_eq!(s.arrows.iter().map(|a| a.tag.as_str()).collect::<Vec<_>>(), ["v", "a = aN"]);
    // 止まる点でも、加速度は描ける
    let s = Sheet::new(&["{gamma}(t)=(t^2,t^3)", FRAME]).param("a", 0.0).set("arrows", "motion").scene(1);
    assert_eq!(s.arrows.iter().map(|a| a.tag.as_str()).collect::<Vec<_>>(), ["a"]);
}

#[test]
fn settings_hide_and_scale() {
    let sheet = Sheet::new(&[ELLIPSE, FRAME]).param("a", 1.0);
    let s = sheet.clone().set("circle", false).scene(1);
    assert!(s.lines.iter().all(|l| l.name != "接触円"));
    let size = |s: &Scene| len(sub(s.arrows[0].to, s.arrows[0].from));
    near(size(&sheet.clone().set("length", 2).scene(1)), 2.0 * size(&sheet.scene(1)), 1e-13);
    // 拡大すると、矢印も画面に合わせて短くなる
    let mut close = sheet.clone();
    close.view = [-0.1, 0.1, -0.1, 0.1, -0.1, 0.1];
    assert!(size(&close.scene(1)) < 0.1);
}

#[test]
fn a_surface_has_two_principal_directions() {
    let frame = "{frame}(S,(a,b))";
    let on = |def: &str, a: f64, b: f64| Sheet::new(&[def, frame]).param("a", a).param("b", b).solid().scene(1);
    // 鞍 z = (x² − y²)/2 の原点: 曲がり方は ±1、向きは x 軸と y 軸
    let s = on("S(u,v)=(u,v,(u^2-v^2)/2)", 0.0, 0.0);
    let axis = |v: P3| v.map(f64::abs);
    near3(axis(arrow(&s, "n")), [0.0, 0.0, 1.0], 1e-14);
    near3(axis(arrow(&s, "e₁")), [1.0, 0.0, 0.0], 1e-14);
    near3(axis(arrow(&s, "e₂")), [0.0, 1.0, 0.0], 1e-14);
    has(&s, "K = −1");
    has(&s, "鞍の形");
    // 半径 2 の円柱: 曲がる向きが 1/2、まっすぐな向きが 0
    let s = on("S(u,v)=(2cos(u),2sin(u),v)", 0.0, 1.0);
    near3(axis(arrow(&s, "e₁")), [0.0, 0.0, 1.0], 1e-14);
    near3(axis(arrow(&s, "e₂")), [0.0, 1.0, 0.0], 1e-14);
    has(&s, "K = 0");
    // 斜めの媒介変数でも同じ（向きは曲面のもの）
    let s = on("S(u,v)=(u+v,v,((u+v)^2-v^2)/2)", 0.0, 0.0);
    near3(axis(arrow(&s, "e₁")), [1.0, 0.0, 0.0], 1e-13);
    // 球はどこも同じ曲がり方（臍点）: 主方向は描かない
    let s = on("S(u,v)=(3cos(u)sin(v),3sin(u)sin(v),3cos(v))", 0.4, 1.0);
    assert_eq!(s.arrows.iter().map(|a| a.tag.as_str()).collect::<Vec<_>>(), ["n"]);
    has(&s, "どの向きにも同じ");
    // 高さの関数も
    let s = Sheet::new(&["f(x,y)=x y", "{frame}(f,(0,0))"]).solid().scene(1);
    near3(axis(arrow(&s, "e₁")), [1.0 / SQRT_2, 1.0 / SQRT_2, 0.0], 1e-13);
    // 円弧は、向きごとに半径 1/|k| の円の一部
    let s = on("S(u,v)=(u,v,u^2-v^2/4)", 0.0, 0.0);
    for (name, center) in [("e₁ の向きの曲がり方", [0.0, 0.0, 0.5]), ("e₂ の向きの曲がり方", [0.0, 0.0, -2.0])] {
        let l = s.lines.iter().find(|l| l.name == name).unwrap();
        points(l).into_iter().for_each(|p| near(len(sub(p, center)), center[2].abs(), 1e-12));
    }
}

#[test]
fn mistakes_are_explained() {
    let e = |rows: &[&str], k: usize| Sheet::new(rows).param("a", 1.0).error(k);
    assert!(e(&["{frame}({gamma},a)"], 0).contains("γ(t) ="), "{}", e(&["{frame}({gamma},a)"], 0));
    assert!(e(&[ELLIPSE, "{frame}({gamma})"], 1).contains("位置"));
    assert!(e(&[ELLIPSE, "{frame}({gamma},(1,2))"], 1).contains("位置"));
    // スライダーが無い文字は、画面が「スライダーを足す」ボタンを出せる文で
    assert!(e(&[ELLIPSE, "{frame}({gamma},c)"], 1).starts_with("変数 'c' はここでは使えません"));
    assert!(e(&["{gamma}(t)=(1,t,t,t)", FRAME], 1).contains("平面か空間"));
    assert!(e(&["S(u,v)=(u,v,u v)", "{frame}(S,a)"], 1).contains("(a, b)"));
    assert!(e(&["S(u,v)=(u,v,u v)", "{frame}(S,(1,a))"], 1).contains("3D"));
}

#[test]
fn the_graph_is_the_same_when_cut_by_time() {
    // 時間で区切って続きを計算しても、一度に計算したものと同じ（スライダー a だけが変わる間は、覚えたグラフを使う）
    let whole = at(ELLIPSE, 1.0, false);
    timing::forget_all();
    timing::set_work_slice(1e-6);
    let mut cut = None;
    for _ in 0..10_000 {
        let _slice = timing::begin_slice();
        let s = at(ELLIPSE, 1.0, false);
        if timing::take_unfinished().is_empty() {
            cut = Some(s);
            break;
        }
    }
    timing::set_work_slice(f64::NAN);
    let cut = cut.expect("最後まで進む");
    assert_eq!(format!("{:?}", whole.graphs), format!("{:?}", cut.graphs));
}
