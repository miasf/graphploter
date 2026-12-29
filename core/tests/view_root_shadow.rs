//! 判別式の曲線（core/src/views/root_shadow.rs）: (x, y) の平面の、z の重根をもつ所と、根が無限遠へ発散する所。
//! 答えは手計算（$y^2=4x$・$4x^3+27y^2=0$ など）。同じ曲線を、ボタン・判別式の等式・∃z の定義の 3 通りで比べる

#[path = "common/view.rs"]
mod view;

use graph_core::scene::{Role, Scene};
use view::Sheet;

fn sheet(rows: &[&str]) -> Sheet {
    let mut s = Sheet::new(rows).set("fold", true);
    s.view = [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0];
    s
}

fn shadow(rows: &[&str]) -> Scene {
    sheet(rows).scene(rows.len() - 1)
}

/// 線の層の点
fn curve(s: &Scene, role: Role) -> Vec<[f64; 2]> {
    s.lines.iter().filter(|l| l.role == role).flat_map(|l| l.points.chunks_exact(3).filter(|p| p[0].is_finite()).map(|p| [p[0], p[1]]).collect::<Vec<_>>()).collect()
}

/// 線の全部の点で g = 0 で、長さが `want` に近い
#[track_caller]
fn on(s: &Scene, role: Role, g: &dyn Fn(f64, f64) -> f64, want: f64) {
    let p = curve(s, role);
    for q in &p {
        assert!(g(q[0], q[1]).abs() < 1e-6, "{q:?}: {}", g(q[0], q[1]));
    }
    let long: f64 = p.chunks_exact(2).map(|c| (c[0][0] - c[1][0]).hypot(c[0][1] - c[1][1])).sum();
    assert!((long - want).abs() < 0.03 * want + 0.05, "長さ {long}（期待 {want}）");
}

#[track_caller]
fn has(s: &Scene, words: &[&str]) {
    let all = format!("{} / {}", s.kind, s.notes.join(" / "));
    for w in words {
        assert!(all.contains(w), "「{w}」が無い: {all}");
    }
}

/// 塗りの層の名前と面積
fn areas(s: &Scene) -> Vec<(String, f64)> {
    s.fills
        .iter()
        .map(|l| (l.name.clone(), l.points.chunks_exact(9).map(|t| ((t[3] - t[0]) * (t[7] - t[1]) - (t[4] - t[1]) * (t[6] - t[0])).abs() / 2.0).sum()))
        .collect()
}

/// xz² + yz + 1 = 0: 重なるのは y² = 4x、逃げるのは x = 0
#[test]
fn quadratic_with_a_moving_lead() {
    let s = shadow(&["xz^2+yz+1=0"]);
    on(&s, Role::Result, &|x, y| y * y - 4.0 * x, 14.27);
    on(&s, Role::Warn, &|x, _| x, 10.2);
    has(&s, &["判別式 y² − 4x = 0", "最高次の係数 x = 0", "0 個・2 個"]);
    // 実根 0 個の所: x > y²/4 の面積は ∫(5 − y²/4)dy を |y| ≤ √20 で = 29.8
    let a = areas(&s);
    let zero = a.iter().find(|x| x.0 == "実根が 0 個").expect("0 個の所").1;
    assert!((zero - 29.8).abs() < 1.5, "{a:?}");
    assert_eq!(a.len(), 2);
}

/// 名前・文字・並べ方を変えても同じ。宣言 z ∈ ℂ があっても同じ
#[test]
fn the_same_shadow_from_other_spellings() {
    let want = curve(&shadow(&["xz^2+yz+1=0"]), Role::Result);
    for rows in [
        &["1=-xz^2-yz"][..],
        &["xw^2+yw+1=0"],
        &["z∈ℂ", "xz^2+yz+1=0"],
        &["xz^2+yz+1=0,z∈ℂ"],
        &["a(x,y)=x", "b(x,y)=y", "a(x,y)z^2+b(x,y)z+1=0"],
        &["P(z,x,y)=xz^2+yz+1", "P(z,x,y)=0"],
        &["(x,y)∈ℝ^(2)", "z∈ℂ", "xz^2+yz+1=0"],
        &["a=x", "b=y", "az^2+bz+1=0"],
        &["@sum(k,0,1) x^k y^(1-k) z^(k+1)+1=0"],
    ] {
        assert_eq!(curve(&shadow(rows), Role::Result), want, "{rows:?}");
    }
    // 係数の違う式は、違う線
    assert_ne!(curve(&shadow(&["xz^2+yz-1=0"]), Role::Result), want);
}

/// 宣言 z ∈ ℂ の下では、ボタンを押さなくてもこの図（x, y は実数）。多項式でない行は今までの誤りのまま
#[test]
fn a_complex_unknown_with_real_coefficients() {
    let rows = ["z∈ℂ", "xz^2+yz+1=0"];
    let mut s = Sheet::new(&rows);
    s.view = [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0];
    let s = s.scene(1);
    assert_eq!(curve(&s, Role::Result), curve(&shadow(&["xz^2+yz+1=0"]), Role::Result));
    has(&s, &["z は複素数、x と y は実数"]);
    assert!(Sheet::new(&["z∈ℂ", "sin(z)+x=0"]).error(1).contains("宣言"));
}

/// 教科書の定義 ∃z (P = 0 ∧ P_z = 0)・判別式 b² − 4ac = 0 の所属と、図の点の文が合う
#[test]
fn the_shadow_agrees_with_the_definition() {
    let set = "⦃(x,y)∣@exists(z∈ℝ) (xz^2+yz+1=0∧2xz+y=0)⦄";
    for (x, y, on) in [(1.0, 2.0, true), (1.0, -2.0, true), (2.25, 3.0, true), (1.0, 3.0, false), (4.0, 2.0, false), (-1.0, 2.0, false)] {
        let told = sheet(&["xz^2+yz+1=0"]).set("foldx", x).set("foldy", y).scene(0).notes[3].contains("（2 重）");
        assert_eq!(told, on, "{x} {y}");
        let k = Sheet::new(&[&format!("({x},{y})∈{set}")]).kind(0);
        assert_eq!(k.starts_with("成り立つ（真）"), on, "{x} {y}: {k}");
        let k = Sheet::new(&["a(x,y)=x", "b(x,y)=y", &format!("({x},{y})∈⦃(x,y)∣b(x,y)^2-4a(x,y)=0⦄")]).kind(2);
        assert_eq!(k.starts_with("成り立つ（真）"), on, "{x} {y}: {k}");
    }
}

/// z³ + xz + y = 0: 4x³ + 27y² = 0 の尖った曲線で、実根は 3 個と 1 個。最高次の係数は 1
#[test]
fn cubic_with_a_cusp() {
    let s = shadow(&["z^3+xz+y=0"]);
    let p = curve(&s, Role::Result);
    assert!(p.len() > 200 && p.iter().all(|q| (4.0 * q[0].powi(3) + 27.0 * q[1] * q[1]).abs() < 1e-5));
    assert!(curve(&s, Role::Warn).is_empty());
    // 尖点まで切れずに続く: 横に 0.1 ごとの帯の、上と下の枝のどちらにも点がある
    for k in 1..48 {
        let (a, b) = (-0.1 * k as f64 - 0.05, -0.1 * k as f64 + 0.05);
        for side in [-1.0, 1.0] {
            assert!(p.iter().any(|q| a <= q[0] && q[0] <= b && q[1] * side > 0.0), "{a} {side}");
        }
    }
    // となりどうしの線分がつながっている（切れ目が無い）
    let ends = s.lines.iter().filter(|l| l.role == Role::Result).flat_map(|l| l.points.chunks_exact(9).map(|c| [[c[0], c[1]], [c[3], c[4]]]).collect::<Vec<_>>()).flatten().collect::<Vec<_>>();
    let loose = ends.iter().filter(|e| e[0].abs() < 4.9 && ends.iter().filter(|o| (o[0] - e[0]).hypot(o[1] - e[1]) < 2e-2).count() < 2).count();
    assert_eq!(loose, 0, "切れた端");
    has(&s, &["−4x³ − 27y²", "無限遠へ発散する根はありません", "1 個・3 個"]);
    // 3 根が重なる原点・2 根が重なる点・ばらばらの点
    let at = |x: f64, y: f64| sheet(&["z^3+xz+y=0"]).set("foldx", x).set("foldy", y).scene(0);
    has(&at(0.0, 0.0), &["（3 重）", "異なる根 1 個"]);
    has(&at(-3.0, 2.0), &["（2 重）", "異なる根 2 個", "重複こみ 3 個"]);
    has(&at(-3.0, 0.0), &["異なる根 3 個・実根 3 個"]);
    has(&at(1.0, 0.0), &["異なる根 3 個・実根 1 個"]);
}

/// 点の上の根: 線の上・外・最高次の係数が 0
#[test]
fn roots_over_a_point() {
    let at = |x: f64, y: f64| sheet(&["xz^2+yz+1=0"]).set("foldx", x).set("foldy", y).scene(0);
    has(&at(1.0, 2.0), &["z = −1（2 重）: 重複こみ 2 個・異なる根 1 個・実根 1 個"]);
    has(&at(1.0, 0.0), &["異なる根 2 個・実根 0 個"]);
    has(&at(0.0, 2.0), &["次数が 1 に下がり（根 1 個が無限遠）", "z = −0.5: 重複こみ 1 個"]);
    has(&at(0.0, 0.0), &["根がありません"]);
    // 線のすぐ近くは、重なっているとは言わない
    has(&at(1.0, 2.0001), &["異なる根 2 個・実根 2 個"]);
    let n = |x: f64, y: f64| at(x, y).notes.len();
    assert!([(1.0, 2.0), (0.0, 0.0), (-3.0, 1.0)].iter().all(|p| n(p.0, p.1) == n(1.0, 1.0)));
}

/// 判別式が 0 に触れるだけの線（符号が変わらない）: z² + 2xz + x² − y² は (z+x−y)(z+x+y) で、y = 0 で重なる
#[test]
fn touching_zeros_are_found() {
    let s = shadow(&["z^2+2xz+x^2-y^2=0"]);
    on(&s, Role::Result, &|_, y| y, 10.2);
    has(&s, &["異なる実根の数: 2 個"]);
    // 触れない z² + 2xz + x² − y² − 1 には、線が無い
    let s = shadow(&["z^2+2xz+x^2-y^2-1=0"]);
    assert!(curve(&s, Role::Result).is_empty());
    has(&s, &["見えている範囲には見つかりません"]);
}

/// 複素数の係数: z² + (x+iy)z + 1 は (x+iy)² = 4 の 2 点だけ
#[test]
fn complex_coefficients_give_points() {
    let s = shadow(&["z^2+(x+iy)z+1=0"]);
    assert!(curve(&s, Role::Result).is_empty());
    let mut p: Vec<[f64; 2]> = s.points.iter().filter(|l| l.role == Role::Result).flat_map(|l| l.points.chunks_exact(3).map(|p| [p[0], p[1]]).collect::<Vec<_>>()).collect();
    p.sort_by(|a, b| a[0].total_cmp(&b[0]));
    assert_eq!(p.len(), 2, "{p:?}");
    assert!((p[0][0] + 2.0).abs() < 1e-9 && (p[1][0] - 2.0).abs() < 1e-9 && p.iter().all(|q| q[1].abs() < 1e-9));
    assert!(s.fills.is_empty());
    has(&s, &["実部と虚部の 2 つの条件", "最高次の係数がいつも 1 なので"]);
    // 最高次の係数 x + iy が 0 になるのは原点だけ
    let s = shadow(&["(x+iy)z^2+z+1=0"]);
    let far: Vec<f64> = s.points.iter().filter(|l| l.role == Role::Warn).flat_map(|l| l.points.clone()).collect();
    assert!(far.len() == 3 && far.iter().all(|v| v.abs() < 1e-9), "{far:?}");
    // z³ − 3z + (x+iy) は ±2
    let s = shadow(&["z^3-3z+x+iy=0"]);
    has(&s, &["(−2, 0)", "(2, 0)"]);
}

/// 多項式でない係数（数値の近似）と、スライダーの入った係数
#[test]
fn other_coefficients() {
    // 判別式 4 sin²x − 4y
    let s = shadow(&["z^2+2 sin(x)z+y=0"]);
    let p = curve(&s, Role::Result);
    assert!(p.len() > 200 && p.iter().all(|q| (q[0].sin().powi(2) - q[1]).abs() < 1e-7));
    has(&s, &["数値の近似"]);
    let s = sheet(&["kz^2+xz+y=0"]).param("k", 2.0).scene(0);
    let p = curve(&s, Role::Result);
    assert!(p.len() > 200 && p.iter().all(|q| (q[0] * q[0] - 8.0 * q[1]).abs() < 1e-7));
    has(&s, &["x² − 8y"]);
}

/// 描けない行は理由を書く
#[test]
fn refusals() {
    let why = |row: &str| sheet(&[row]).over(0).notes[0].clone();
    assert!(why("z^2+2xz+x^2=0").contains("判別式がいつも 0"));
    assert!(why("xz+y=0").contains("1 次以下"));
    assert!(why("sin(z)+x=0").contains("多項式ではない"));
}

/// 4 次: z⁴ + xz² + y の判別式 16y(x² − 4y)²。y = 0 と放物線（x² = 4y は、x の符号によらず重なる）
#[test]
fn quartic_with_a_squared_factor() {
    let s = shadow(&["z^4+xz^2+y=0"]);
    let p = curve(&s, Role::Result);
    assert!(p.iter().all(|q| q[1].abs() < 1e-6 || (q[0] * q[0] - 4.0 * q[1]).abs() < 1e-4), "{:?}", p.iter().find(|q| q[1].abs() > 1e-6 && (q[0] * q[0] - 4.0 * q[1]).abs() > 1e-4));
    assert!(p.iter().any(|q| q[1].abs() < 1e-6 && q[0] > 1.0) && p.iter().any(|q| (q[0] * q[0] - 4.0 * q[1]).abs() < 1e-4 && q[0] > 2.0));
    has(&s, &["0 個・2 個・4 個"]);
}
