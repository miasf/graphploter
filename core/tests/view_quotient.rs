//! 群で割った商の行（文書 27 の NQ2。`core/src/views/quotient.rs`）のテスト: ℝ/Lℤ は周の長さ L の円、ℝ²/Λ はトーラスか円柱、ℤ/nℤ は円周の上の n 点。
//! 見方は ⚙ `view`（無ければ貼った形・`domain` 基本の領域・`cover` 元の点）、点は ⚙ `a`。同じ類かは元の値で決まる。
//! 届く文は `latexToText` の出力（`web/src/lib/latexSets.test.ts` が同じ文を留めている）。答えは手で計算した値
#[path = "common/view.rs"]
mod view;

use graph_core::scene::{Layer, Part, Role, Scene, Target, P3};
use std::f64::consts::{PI, TAU};
use view::{points, Sheet};

fn sheet(rows: &[&str], half: f64) -> Sheet {
    let mut s = Sheet::new(rows);
    s.view = [-half, half, -half, half, -half, half];
    s
}

/// 1 行だけの図の絵
fn flat(row: &str) -> Scene {
    sheet(&[row], 5.0).scene(0)
}

fn solid(row: &str) -> Scene {
    sheet(&[row], 5.0).solid().scene(0)
}

fn seen(row: &str, view: &str) -> Scene {
    sheet(&[row], 5.0).set("view", view).scene(0)
}

fn finite(l: &Layer) -> Vec<P3> {
    points(l).into_iter().filter(|p| p[0].is_finite()).collect()
}

/// 役目 role の点（小さい順）
fn dots(s: &Scene, role: Role) -> Vec<P3> {
    let mut v: Vec<P3> = s.points.iter().filter(|l| l.role == role).flat_map(finite).collect();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v
}

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-9, "{a} と {b}");
}

fn near(got: &[P3], want: &[P3]) {
    assert_eq!(got.len(), want.len(), "{got:?} と {want:?}");
    for (g, w) in got.iter().zip(want) {
        for k in 0..3 {
            assert!((g[k] - w[k]).abs() < 1e-9, "{got:?} と {want:?}");
        }
    }
}

fn length(l: &Layer) -> f64 {
    points(l).windows(2).filter(|w| w[0][0].is_finite() && w[1][0].is_finite()).map(|w| (0..3).map(|k| (w[1][k] - w[0][k]).powi(2)).sum::<f64>().sqrt()).sum()
}

fn area(l: &Layer) -> f64 {
    points(l)
        .chunks_exact(3)
        .map(|t| {
            let (u, v) = ([0, 1, 2].map(|k| t[1][k] - t[0][k]), [0, 1, 2].map(|k| t[2][k] - t[0][k]));
            let c = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
            0.5 * (c[0] * c[0] + c[1] * c[1] + c[2] * c[2]).sqrt()
        })
        .sum()
}

/// 本体の線
fn body(s: &Scene) -> &Layer {
    s.lines.iter().find(|l| l.role == Role::Main && l.tone == 0).expect("本体の線")
}

/// 2 つの点の類が同じか（`[p]_X=[q]_X` の行）
fn same(space: &str, p: &str, q: &str) -> bool {
    let kind = sheet(&[&format!("[{p}]_({space})=[{q}]_({space})")], 5.0).kind(0);
    assert!(kind.contains("同じ類") != kind.contains("違う類"), "{kind}");
    kind.contains("同じ類")
}

fn error(row: &str) -> String {
    sheet(&[row], 5.0).error(0)
}

fn has(text: &str, parts: &[&str]) {
    for p in parts {
        assert!(text.contains(p), "「{text}」に「{p}」が無い");
    }
}

// ---------------------------------------------------------------------------
// 同じ類か（元の値で決める）
// ---------------------------------------------------------------------------

#[test]
fn classes_on_the_circle() {
    assert!(same("ℝ/ℤ", "-1/4", "3/4") && same("ℝ/ℤ", "3/4", "7/4") && same("ℝ/ℤ", "-1/4", "7/4"));
    has(&sheet(&["[-1/4]_(ℝ/ℤ)"], 5.0).kind(0), &["代表 3/4"]);
    has(&sheet(&["[7/4]_(ℝ/ℤ)"], 5.0).kind(0), &["代表 3/4"]);
    has(&sheet(&["[-3]_(ℝ/ℤ)"], 5.0).kind(0), &["代表 0"]);
    // 小数で書いた数は、小数で答える
    has(&sheet(&["[a+1]_(ℝ/ℤ)"], 5.0).param("a", -0.92).kind(0), &["[0.08] の類"]);
    has(&sheet(&["[-1/4]_(ℝ/((1)/(2))ℤ)"], 5.0).kind(0), &["ℝ/(1/2)ℤ", "代表 1/4"]);
}

#[test]
fn points_that_overlap_on_the_screen_are_still_different_classes() {
    assert!(!same("ℝ/ℤ", "0", "10^(-20)"));
    assert!(!same("ℝ/ℤ", "0", "1-10^(-20)"));
    has(&sheet(&["[0]_(ℝ/ℤ)=[10^(-20)]_(ℝ/ℤ)"], 5.0).kind(0), &["[0] ≠ [10⁻²⁰]"]);
    assert!(same("ℝ/ℤ", "10^(-20)", "3+10^(-20)"));
    // 倍精度の 0.1 + 0.2 は 0.3 と違うが、分数では同じ
    assert!(same("ℝ/ℤ", "0.1+0.2", "1.3"));
}

#[test]
fn classes_with_roots_and_pi_are_decided_exactly() {
    assert!(same("ℝ/2 pi ℤ", "pi /3", "7 pi /3"));
    assert!(!same("ℝ/2 pi ℤ", "0", "3 pi "));
    assert!(same("ℝ/ sqrt(2)ℤ", "0", " sqrt(8)"));
    // 6.283185307 は 2π ではない
    assert!(!same("ℝ/2 pi ℤ", "0", "6.283185307"));
}

#[test]
fn classes_in_the_plane() {
    let t = "ℝ^(2)/ℤ^(2)";
    for q in ["(1,0)", "(0,1)", "(1,1)", "(-7,12)"] {
        assert!(same(t, "(0,0)", q), "{q}");
    }
    assert!(!same(t, "(1/4,0)", "(0,1/4)"));
    let c = "ℝ^(2)/(ℤ×⦃0⦄)";
    assert!(same(c, "(1/2,3)", "(-5/2,3)") && !same(c, "(0,0)", "(0,1)"));
    let l = "ℤ^(2)/⟨(2,1),(0,3)⟩";
    assert!(same(l, "(2,1)", "(0,0)") && !same(l, "(1,0)", "(0,0)"));
    assert!(same("ℂ/(ℤ+iℤ)", "1/4+i/2", "9/4-i/2"));
}

#[test]
fn the_quotient_does_not_depend_on_the_basis() {
    // ⟨(1,0),(0,1)⟩ = ⟨(1,0),(7,1)⟩ = ⟨(0,1),(1,0)⟩（向きの逆な基底）
    for (p, q) in [("(1/3,1/5)", "(22/3,6/5)"), ("(1/3,1/5)", "(1/5,1/3)"), ("(0,1/2)", "(1/2,0)")] {
        let want = same("ℝ^(2)/ℤ^(2)", p, q);
        for b in ["ℝ^(2)/⟨(1,0),(7,1)⟩", "ℝ^(2)/⟨(0,1),(1,0)⟩", "ℝ^(2)/⟨(1,0),(0,1),(3,5)⟩"] {
            assert_eq!(same(b, p, q), want, "{b} {p} {q}");
        }
    }
    // ⟨2, 3⟩ = ℤ
    has(&flat("ℝ/(2ℤ+3ℤ)").kind, &["周の長さ 1 "]);
}

#[test]
fn flat_distance_is_told_for_different_classes() {
    let kind = |r: &str| sheet(&[r], 5.0).kind(0);
    has(&kind("[(0.98,0.2)]_(ℝ^(2)/ℤ^(2))=[(0.03,0.2)]_(ℝ^(2)/ℤ^(2))"), &["違う類", "平らな距離 0.05"]);
    has(&kind("[1/8]_(ℝ/ℤ)=[7/8]_(ℝ/ℤ)"), &["違う類", "平らな距離 0.25"]);
}

// ---------------------------------------------------------------------------
// ℝ/Lℤ
// ---------------------------------------------------------------------------

#[test]
fn the_circle_has_length_l() {
    for (row, l) in [("ℝ/ℤ", 1.0), ("ℝ/3ℤ", 3.0), ("ℝ/2 pi ℤ", TAU), ("ℝ/-2ℤ", 2.0), ("ℝ/(2ℤ)", 2.0)] {
        let s = flat(row);
        for p in finite(body(&s)) {
            close(p[0].hypot(p[1]), l / TAU);
        }
        assert!((length(body(&s)) - l).abs() < 1e-3 * l, "{row}: {}", length(body(&s)));
    }
    has(&flat("ℝ/2 pi ℤ").kind, &["ℝ/2πℤ", "円"]);
}

#[test]
fn the_length_may_be_a_slider() {
    let s = sheet(&["ℝ/(2 L+1)ℤ"], 5.0).param("L", 2.0);
    has(&s.kind(0), &["周の長さ 5 "]);
    assert!((length(body(&s.scene(0))) - 5.0).abs() < 5e-3);
    has(&sheet(&["ℝ/Lℤ"], 5.0).param("L", 0.0).error(0), &["0"]);
}

#[test]
fn the_interval_is_rolled_into_the_circle() {
    let s = flat("ℝ/2ℤ");
    let f = s.frames.as_ref().expect("▶");
    assert_eq!(f.at + 1, f.times.len());
    let k = s.lines.iter().position(|l| std::ptr::eq(l, body(&s))).unwrap();
    let t = f.tracks.iter().find(|t| t.target == Target::Lines(k) && t.part == Part::All).unwrap();
    let n = s.lines[k].len();
    // 初めのコマは [0, 2] の線分、終わりは、両端が (1/π, 0) で会う円
    close(t.data[0], 0.0);
    close(t.data[3 * (n - 1)], 2.0);
    assert!((0..n).all(|v| t.data[3 * v + 1].abs() < 1e-9));
    let last = &t.data[t.data.len() - 3 * n..];
    close(last[0], 1.0 / PI);
    close(last[3 * (n - 1)], 1.0 / PI);
    // 途中のどのコマでも長さは 2
    for c in t.data.chunks_exact(3 * n) {
        let l: f64 = (1..n).map(|v| (c[3 * v] - c[3 * v - 3]).hypot(c[3 * v + 1] - c[3 * v - 2])).sum();
        assert!((l - 2.0).abs() < 2e-3, "{l}");
    }
}

#[test]
fn a_point_is_marked_the_same_way_in_all_three_views() {
    let s = sheet(&["ℝ/ℤ"], 2.4).set("a", "-1/4");
    // 円では角 2π·3/4
    near(&dots(&s.scene(0), Role::Result), &[[0.0, -1.0 / TAU, 0.0]]);
    near(&dots(&s.clone().set("view", "domain").scene(0), Role::Result), &[[0.75, 0.0, 0.0]]);
    let all: Vec<P3> = [-2.25, -1.25, -0.25, 0.75, 1.75].iter().map(|x| [*x, 0.0, 0.0]).collect();
    near(&dots(&s.set("view", "cover").scene(0), Role::Result), &all);
}

#[test]
fn the_ends_of_the_interval_are_one_point() {
    let s = seen("ℝ/3ℤ", "domain");
    near(&dots(&s, Role::Closed), &[[0.0; 3]]);
    near(&dots(&s, Role::Open), &[[3.0, 0.0, 0.0]]);
    close(length(body(&s)), 3.0);
    // 0 の類は、両方の端に出る
    near(&dots(&sheet(&["ℝ/3ℤ"], 5.0).set("view", "domain").set("a", 6).scene(0), Role::Result), &[[0.0; 3], [3.0, 0.0, 0.0]]);
}

// ---------------------------------------------------------------------------
// ℤ/nℤ・有限の群
// ---------------------------------------------------------------------------

#[test]
fn twelve_points_on_a_circle() {
    let s = flat("ℤ/12ℤ");
    let p = dots(&s, Role::Main);
    assert_eq!(p.len(), 12);
    p.iter().for_each(|p| close(p[0].hypot(p[1]), 12.0 / TAU));
    has(&s.kind, &["ℤ/12ℤ", "12 個"]);
    // −1 と 11 は同じ点
    assert!(same("ℤ/12ℤ", "-1", "11"));
    let at = |a: i32| dots(&sheet(&["ℤ/12ℤ"], 5.0).set("a", a).scene(0), Role::Result);
    near(&at(-1), &at(11));
    let angle = -TAU / 12.0;
    near(&at(-1), &[[12.0 / TAU * angle.cos(), 12.0 / TAU * angle.sin(), 0.0]]);
    // 元の点: [−13, 13] の 11 + 12k は −13, −1, 11
    let c = sheet(&["ℤ/12ℤ"], 13.5).set("view", "cover").set("a", -1).scene(0);
    near(&dots(&c, Role::Result), &[[-13.0, 0.0, 0.0], [-1.0, 0.0, 0.0], [11.0, 0.0, 0.0]]);
    assert_eq!(dots(&seen("ℤ/12ℤ", "domain"), Role::Main).len(), 12);
}

#[test]
fn step_arrows_join_j_and_j_plus_k() {
    let s = sheet(&["ℤ/nℤ"], 5.0).param("n", 6.0).set("step", 4).scene(0);
    let long: Vec<_> = s.arrows.iter().filter(|a| a.from != a.to).collect();
    assert_eq!(long.len(), 6);
    // gcd(6, 4) = 2 個の輪に分かれる
    has(&s.notes.join(" "), &["2 個の輪"]);
    has(&sheet(&["ℤ/nℤ"], 5.0).param("n", 2.5).error(0), &["整数"]);
}

#[test]
fn twenty_points_with_four_neighbours_each() {
    for row in ["ℤ/4ℤ×ℤ/5ℤ", "(ℤ/4ℤ)×(ℤ/5ℤ)", "ℤ^(2)/(4ℤ×5ℤ)", "ℤ^(2)/⟨(4,0),(0,5)⟩"] {
        let s = solid(row);
        assert_eq!(dots(&s, Role::Main).len(), 20, "{row}");
        has(&s.kind, &["20 個"]);
        // 隣どうしを結ぶ線は 40 本（どの点からも 4 本）: 端は全部、点の上
        let l = s.lines.iter().find(|l| l.name == "隣").expect("隣の線");
        let pieces = points(l).split(|p| p[0].is_nan()).filter(|p| !p.is_empty()).count();
        assert_eq!(pieces, 40, "{row}");
    }
    // ℤ/4 × ℤ/5 は ℤ/20 と同じ形、ℤ/2 × ℤ/2 は違う
    has(&solid("ℤ/4ℤ×ℤ/5ℤ").notes.join(" "), &["ℤ/20ℤ"]);
    has(&solid("(ℤ/2ℤ)^(2)").notes.join(" "), &["ℤ/2ℤ×ℤ/2ℤ"]);
}

#[test]
fn six_classes_of_a_slanted_lattice() {
    let row = "ℤ^(2)/⟨(2,1),(0,3)⟩";
    has(&solid(row).kind, &["6 個"]);
    assert_eq!(dots(&solid(row), Role::Main).len(), 6);
    let s = seen(row, "domain");
    let p = dots(&s, Role::Main);
    assert_eq!(p.len(), 6);
    // どれも整数の点で、互いに違う類
    p.iter().for_each(|p| assert!((p[0] - p[0].round()).abs() < 1e-9 && (p[1] - p[1].round()).abs() < 1e-9, "{p:?}"));
}

#[test]
fn rationals_modulo_one() {
    let s = sheet(&["ℚ/ℤ"], 1.0).set("q", 5).scene(0);
    // [0, 1) の分母 5 以下は φ(1)+…+φ(5) = 10 個（1 は 0 と同じ点）
    assert_eq!(dots(&s, Role::Main).len(), 10);
    assert!(same("ℚ/ℤ", "-1/3", "2/3"));
    has(&sheet(&["[ sqrt(2)]_(ℚ/ℤ)"], 5.0).error(0), &["ℚ"]);
}

// ---------------------------------------------------------------------------
// ℝ²/Λ・ℂ/Λ
// ---------------------------------------------------------------------------

#[test]
fn the_square_becomes_a_torus() {
    let s = solid("ℝ^(2)/ℤ^(2)");
    has(&s.kind, &["ℝ²/ℤ²", "トーラス"]);
    has(&s.notes.join(" "), &["χ = 0", "向き付け可能"]);
    let f = s.frames.as_ref().expect("▶");
    // 面は閉じている: 辺は、ちょうど 2 つの三角形が使う
    let key = |p: P3| p.map(|v| (v * 1e6).round() as i64);
    let mut edges = std::collections::HashMap::new();
    for t in finite(&s.fills[0]).chunks_exact(3) {
        for (a, b) in [(0, 1), (1, 2), (2, 0)] {
            let (a, b) = (key(t[a]), key(t[b]));
            *edges.entry((a.min(b), a.max(b))).or_insert(0) += 1;
        }
    }
    assert!(edges.values().all(|n| *n == 2));
    let v: std::collections::HashSet<_> = finite(&s.fills[0]).into_iter().map(key).collect();
    assert_eq!(v.len() as i64 - edges.len() as i64 + s.fills[0].len() as i64 / 3, 0);
    // 初めのコマは平ら
    let t = f.tracks.iter().find(|t| t.target == Target::Fills(0)).unwrap();
    let n = 3 * s.fills[0].len();
    assert!(t.data[..n].chunks_exact(3).all(|p| p[2].abs() < 1e-9));
    assert!(t.data[..n].chunks_exact(3).any(|p| p[0].abs() > 1.0));
}

#[test]
fn a_basis_of_named_points() {
    let s = sheet(&["b_1=(2,0)", "b_2=(1,3)", "ℝ^(2)/⟨b_1,b_2⟩", "ℝ^(2)/(ℤb_1+ℤb_2)"], 5.0);
    has(&s.kind(2), &["面積 6"]);
    has(&s.kind(3), &["面積 6"]);
}

#[test]
fn an_edge_point_is_seen_twice_until_it_is_glued() {
    let s = sheet(&["ℝ^(2)/ℤ^(2)"], 5.0).set("a", "(1,1/2)");
    // 基本の領域では左右の辺の 2 点、角は 4 点
    let d = s.clone().set("view", "domain");
    near(&dots(&d.scene(0), Role::Result), &[[0.0, 0.5, 0.0], [1.0, 0.5, 0.0]]);
    let corner = sheet(&["ℝ^(2)/ℤ^(2)"], 5.0).set("view", "domain").set("a", "(3,-2)");
    assert_eq!(dots(&corner.scene(0), Role::Result).len(), 4);
    // トーラスでは同じ所
    let p = dots(&s.solid().scene(0), Role::Result);
    assert_eq!(p.len(), 2);
    near(&p[..1], &p[1..]);
}

#[test]
fn two_dimensions_show_the_domain_instead_of_the_torus() {
    let s = flat("ℝ^(2)/ℤ^(2)");
    has(&s.notes.join(" "), &["2D", "基本の領域", "3D"]);
    close(area(&s.fills[0]), 1.0);
    assert!(s.frames.is_none());
}

#[test]
fn the_domain_has_pairs_of_edges() {
    let s = seen("ℝ^(2)/⟨(2,0),(1,3/2)⟩", "domain");
    close(area(&s.fills[0]), 3.0);
    let edge = |name: &str| s.lines.iter().find(|l| l.name == name).unwrap_or_else(|| panic!("{name}"));
    close(length(edge("貼る辺 a")), 4.0);
    close(length(edge("貼る辺 b")), 2.0 * 1f64.hypot(1.5));
    assert_ne!(edge("貼る辺 a").tone, edge("貼る辺 b").tone);
    // 矢印は辺ごとに 1 つで、向かい合う辺は同じ向き
    let arrows: Vec<_> = s.arrows.iter().filter(|a| a.from != a.to).collect();
    assert_eq!(arrows.len(), 4);
    let way = |tag: &str| arrows.iter().filter(|a| a.tag == tag).map(|a| [a.to[0] - a.from[0], a.to[1] - a.from[1]]).collect::<Vec<_>>();
    for tag in ["a", "b"] {
        let w = way(tag);
        assert_eq!(w.len(), 2);
        close(w[0][0], w[1][0]);
        close(w[0][1], w[1][1]);
    }
}

#[test]
fn a_cylinder_is_cut_only_by_the_view() {
    let mut sh = sheet(&["ℝ^(2)/(ℤ×⦃0⦄)"], 5.0).solid();
    sh.view = [-2.0, 2.0, -3.0, 4.0, -2.0, 2.0];
    let s = sh.scene(0);
    has(&s.kind, &["円柱"]);
    for p in finite(&s.fills[0]) {
        close(p[0].hypot(p[1]), 1.0 / TAU);
    }
    let z = finite(&s.fills[0]).iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), p| (a.min(p[2]), b.max(p[2])));
    // 高さは表示範囲いっぱいで、縁の印は無い
    assert!(z.0 <= -2.0 && z.1 >= 2.0, "{z:?}");
    assert!(dots(&s, Role::Closed).is_empty() && dots(&s, Role::Open).is_empty());
    // 同じ形の別の書き方
    for row in ["ℝ/ℤ×ℝ", "ℝ^(2)/⟨(1,0)⟩"] {
        has(&solid(row).kind, &["円柱"]);
    }
    // 斜めの向き (1, 1) で割った円柱の周は √2
    for p in finite(&solid("ℝ^(2)/⟨(1,1)⟩").fills[0]) {
        close(p[0].hypot(p[1]), 2f64.sqrt() / TAU);
    }
}

#[test]
fn a_complex_torus() {
    let read = |re: f64, im: f64| sheet(&[&format!("ℂ/(ℤ+({re}+{im}i)ℤ)")], 5.0).set("view", "domain");
    close(area(&read(0.5, 1.0).scene(0).fills[0]), 1.0);
    has(&read(0.5, 1.0).kind(0), &["面積 1"]);
    has(&read(0.5, 0.0).error(0), &["Im", "0"]);
    // τ は、ほかの行の関数の値でもよい
    has(&sheet(&["f(x)=x/2+i", "ℂ/(ℤ+f(1)ℤ)"], 5.0).kind(1), &["面積 1"]);
    has(&flat("ℂ/ℤ[i]").kind, &["ℂ/ℤ[i]", "面積 1"]);
    // 点は複素数で書く
    near(&dots(&read(0.5, 1.0).set("a", "3/2+i/2").scene(0), Role::Result), &[[0.5, 0.5, 0.0]]);
}

#[test]
fn translates_of_a_point_fill_the_plane() {
    let s = sheet(&["ℝ^(2)/ℤ^(2)"], 2.2).set("view", "cover").set("a", "(1/2,0)").scene(0);
    // x = −1.5, …, 1.5 の 4 個 × y = −2, …, 2 の 5 個
    assert_eq!(dots(&s, Role::Result).len(), 20);
}

#[test]
fn lines_and_rings() {
    // ℤ/3ℤ × ℝ は円柱の上の縦の線 3 本、ℝ/ℤ × ℤ は輪の列
    let s = solid("ℤ/3ℤ×ℝ");
    let n = points(body(&s)).split(|p| p[0].is_nan()).filter(|p| !p.is_empty()).count();
    assert_eq!(n, 3);
    let s = solid("ℝ/ℤ×ℤ");
    let mut z: Vec<i64> = finite(body(&s)).iter().map(|p| p[2].round() as i64).collect();
    z.sort_unstable();
    z.dedup();
    assert!((-5..=5).all(|k| z.contains(&k)), "{z:?}");
}

// ---------------------------------------------------------------------------
// 類の行・名前
// ---------------------------------------------------------------------------

#[test]
fn a_class_row_follows_the_views_in_the_sheet() {
    let s = sheet(&["ℝ/ℤ", "[5/4]_(ℝ/ℤ)"], 1.0);
    let p = |s: Sheet| dots(&s.scene(1), Role::Closed);
    near(&p(s.clone()), &[[0.0, 1.0 / TAU, 0.0]]);
    near(&p(s.clone().set("follow", "domain")), &[[0.25, 0.0, 0.0]]);
    // 円と区間の行が両方あれば、両方に出る
    near(&p(s.set("follow", "glued,domain")), &[[0.0, 1.0 / TAU, 0.0], [0.25, 0.0, 0.0]]);
}

#[test]
fn the_class_moves_with_the_gluing() {
    let host = solid("ℝ^(2)/ℤ^(2)");
    let s = solid("[(1/3,1/2)]_(ℝ^(2)/ℤ^(2))");
    assert_eq!(s.frames.as_ref().unwrap().times, host.frames.as_ref().unwrap().times);
}

#[test]
fn a_named_quotient() {
    let s = sheet(&["T=ℝ^(2)/ℤ^(2)", "@class((5/4,0),T)", "T"], 5.0).solid();
    has(&s.kind(0), &["T の定義", "トーラス"]);
    has(&s.kind(1), &["代表 (1/4, 0)"]);
    has(&s.kind(2), &["トーラス"]);
}

// ---------------------------------------------------------------------------
// 誤り・まだ描けないもの・変えない行
// ---------------------------------------------------------------------------

#[test]
fn mistakes_are_explained() {
    // 割る側が左に入らない
    has(&error("ℤ/ℝ"), &["ℝ", "ℤ", "入って"]);
    has(&error("ℤ/(1/2)ℤ"), &["整数"]);
    has(&error("ℚ/ sqrt(2)ℤ"), &["有理数"]);
    has(&error("ℤ^(2)/⟨(1/2,0),(0,1)⟩"), &["整数"]);
    has(&error("ℝ/iℤ"), &["実数"]);
    // つぶれた格子
    has(&error("ℝ^(2)/⟨(1,2),(2,4)⟩"), &["同じ向き", "2 次元の格子になりません"]);
    // 次元の違い
    has(&error("ℝ^(2)/ℤ"), &["2", "ℤ^2"]);
    has(&error("ℝ^(3)/ℤ^(3)"), &["3 次元"]);
    has(&error("ℕ/2ℤ"), &["ℕ"]);
    has(&error("ℤ/12"), &["ℤ/12ℤ"]);
    has(&error("ℝ/aℤ"), &["a"]);
}

#[test]
fn quotients_of_later_steps_say_so() {
    // 割る側が詰まった商は、元の点の見方だけで描く（NQ5。number_sets.rs）。決められないものは誤り
    for row in ["ℝ/ℚ", "ℝ/(ℤ+ sqrt(2)ℤ)"] {
        has(&flat(row).kind, &["割る側が詰まっている商"]);
    }
    has(&error("ℝ/(ℤ+ sin(1)ℤ)"), &["判定できません"]);
    // 同一視で割った商は view_quotient_glue.rs
    has(&error("ℝ^(2)/((x,y)∼(-x,-y))"), &["同一視", "まだ描けません"]);
    has(&error("ℝ/(∼)"), &["同一視", "∼ の左右"]);
}

#[test]
fn a_bad_point_in_the_settings_does_not_hide_the_picture() {
    let s = sheet(&["ℝ/ℤ"], 5.0).set("a", "(1,2)").scene(0);
    assert!(dots(&s, Role::Result).is_empty());
    has(&s.notes.join(" "), &["点 a"]);
    assert!(length(body(&s)) > 0.9);
}

#[test]
fn a_fraction_of_sets_is_the_same_row() {
    has(&flat("((ℝ)/(ℤ))").kind, &["円"]);
    has(&solid("((ℝ^(2))/(ℤ×ℤ))").kind, &["トーラス"]);
}

#[test]
fn crowded_points_are_painted() {
    // 100 万個の類: 点は画素より詰まるので、輪にする
    let s = sheet(&["ℤ/1000000ℤ"], 2e5).scene(0);
    has(&s.notes.join(" "), &["細かい"]);
    assert!(s.points.iter().map(Layer::len).sum::<usize>() < 10_000);
    assert!(s.lines.iter().any(|l| !l.is_empty()));
}
