//! 2 枚の行列を混ぜる図と、スライダー 2 つの平面（`core/src/views/tensor_picture.rs`）。答えは手で求めたもの
#[path = "common/view.rs"]
mod view;

use graph_core::scene::{Role, Scene, Write};
use view::{points, Sheet};

fn mixed(a: &str, b: &str, u: f64, v: f64) -> Scene {
    Sheet::new(&[&format!("A= {a}"), &format!("B= {b}"), "M=uA+vB"]).param("u", u).param("v", v).set("linalg", "mix").scene(2)
}

fn plane(rows: &[&str], sliders: &[(&str, f64)]) -> Sheet {
    sliders.iter().fold(Sheet::new(rows), |s, (n, v)| s.param(n, *v)).set("plane", true)
}

fn has(s: &Scene, k: usize, words: &[&str]) {
    for w in words {
        assert!(s.notes[k].contains(w), "「{w}」が無い: {:?}", s.notes);
    }
}

fn layer(s: &Scene, name: &str) -> Vec<[f64; 3]> {
    points(s.lines.iter().find(|l| l.name == name).unwrap_or_else(|| panic!("{name} の線が無い")))
}

const FLIP: &str = "⟦0,1;1,0⟧";
const ONE: &str = "⟦1,0;0,1⟧";

// ---- 像 ----

#[test]
fn the_image_and_the_flip() {
    // uA+vB = [[u+v, 2u],[v, u−v]]、det = u² − 2uv − v²
    let s = mixed("⟦1,2;0,1⟧", "⟦1,0;1,-1⟧", 1.0, 0.5);
    assert_eq!(s.notes.len(), 3, "{:?}", s.notes);
    has(&s, 1, &["det M = −0.25", "0.25 倍", "裏返し"]);
    has(&s, 2, &["det M = u² − 2uv − v²", "2 本の直線", "v ≈ −2.414214u", "v ≈ 0.414214u"]);
    // t = 0 の像は 1 列目 (1.5, 0.5)
    let p = layer(&s, "像")[0];
    assert!((p[0] - 1.5).abs() < 1e-12 && (p[1] - 0.5).abs() < 1e-12);
    let s = mixed("⟦1,2;0,1⟧", "⟦1,0;1,-1⟧", 1.0, 0.0);
    has(&s, 0, &["つぶれる向きはありません"]);
    has(&s, 1, &["det M = 1:", "そのまま"]);
}

#[test]
fn on_the_curve_the_image_is_a_segment() {
    // I + 裏返し = [[1,1],[1,1]]: (1, −1) が消え、(1,1)/√2 が 2 倍 → 長さ 4 の線分
    let s = mixed(ONE, FLIP, 1.0, 1.0);
    has(&s, 0, &["長さ 4 の線分", "(1, −1) の向き"]);
    has(&s, 1, &["det M = 0", "0 倍"]);
    has(&s, 2, &["u² − v²", "v = −u、v = u"]);
    // 像の点は、全部 y = x の上
    assert!(layer(&s, "像").iter().all(|p| (p[0] - p[1]).abs() < 1e-12));
    let k = layer(&s, "0 につぶれる直径（核）");
    assert!((k[1][0] + k[1][1]).abs() < 1e-12 && (k[1][0].hypot(k[1][1]) - 1.0).abs() < 1e-12);
    // 少し外れれば、核の線は無い
    let s = mixed(ONE, FLIP, 1.0, 1.01);
    assert!(layer(&s, "0 につぶれる直径（核）").is_empty());
    has(&s, 1, &["裏返し"]);
    // 短い小数の値でも、0 は 0（0.3² − 0.3²）
    has(&mixed(ONE, FLIP, 0.3, 0.3), 1, &["det M = 0"]);
}

#[test]
fn where_it_collapses() {
    // 回転: u² + v² は原点だけ
    let s = mixed(ONE, "⟦0,-1;1,0⟧", 1.0, 1.0);
    has(&s, 2, &["u² + v²", "原点 (0, 0) だけ"]);
    has(&s, 1, &["det M = 2:", "そのまま"]);
    has(&mixed(ONE, "⟦0,-1;1,0⟧", 0.0, 0.0), 0, &["1 点 0", "どの向きも 0"]);
    // 符号が変わらない所 u² = 0 も落とさない
    has(&mixed(ONE, "⟦0,1;0,0⟧", 1.0, 1.0), 2, &["det M = u²", "原点を通る直線 u = 0"]);
    // どこでも 0
    has(&mixed("⟦1,0;0,0⟧", "⟦0,1;0,0⟧", 1.0, 1.0), 2, &["det M = 0", "どの (u, v) でも"]);
    // 分数の傾き: diag(2u+3v, u) → v = −2u/3 と u = 0
    has(&mixed("⟦2,0;0,1⟧", "⟦3,0;0,0⟧", 1.0, 1.0), 2, &["2u² + 3uv", "v = −2u/3", "u = 0"]);
    // 成分が 1/3 でも、分数のまま
    has(&mixed("⟦1/3,0;0,1⟧", "⟦0,1;1,0⟧", 1.0, 1.0), 2, &["(1/3)u² − v²", "2 本の直線"]);
}

#[test]
fn cubes_and_shapes_without_a_determinant() {
    // (u+v)(2u+v)(3u+v)
    let s = mixed("⟦1,0,0;0,2,0;0,0,3⟧", "⟦1,0,0;0,1,0;0,0,1⟧", 1.0, -2.0);
    has(&s, 1, &["det M = 0", "体積"]);
    has(&s, 2, &["3 本の直線", "v = −3u、v = −2u、v = −u"]);
    assert!(s.notes.iter().any(|n| n.contains("3D 表示")));
    assert!(s.lines.is_empty());
    // u³ + v³ の実の直線は 1 本
    has(&mixed("⟦1,0,0;0,1,0;0,0,1⟧", "⟦0,1,0;0,0,1;1,0,0⟧", 1.0, 1.0), 2, &["u³ + v³", "通る直線 v = −u"]);
    // 3D 表示なら描ける
    let s = Sheet::new(&["A= ⟦1,0,0;0,2,0;0,0,3⟧", "B= ⟦1,0,0;0,1,0;0,0,1⟧", "M=uA+vB"]).param("u", 1.0).param("v", 1.0).set("linalg", "mix").solid().scene(2);
    assert!(!layer(&s, "像").is_empty());
    // 2×3: 像は描けて、行列式は無い
    let s = mixed("⟦1,2,0;0,1,1⟧", "⟦1,0,1;1,-1,0⟧", 1.0, 0.5);
    has(&s, 1, &["2×3", "正方行列ではない", "ありません"]);
    has(&s, 0, &["単位球", "楕円", "核"]);
    assert_eq!(s.notes.len(), 3);
    assert!(!layer(&s, "像").is_empty());
    // 2×3 の像の楕円は MMᵀ の軸: M = [[1.5,2,0.5],[0.5,0.5,1]]、縁の点 p は pᵀ(MMᵀ)⁻¹p = 1
    let (a, b, c) = (1.5f64.powi(2) + 4.0 + 0.25, 0.75 + 1.0 + 0.5, 0.25 + 0.25 + 1.0);
    let d = a * c - b * b;
    for p in layer(&s, "像").iter().filter(|p| p[0].is_finite()) {
        assert!(((c * p[0] * p[0] - 2.0 * b * p[0] * p[1] + a * p[1] * p[1]) / d - 1.0).abs() < 1e-9);
    }
}

#[test]
fn other_names_and_one_slider() {
    let s = Sheet::new(&["C= ⟦2,0;0,1⟧", "D= ⟦1,1;0,3⟧", "qD+pC"]).param("p", 1.0).param("q", -1.0).set("linalg", "mix").scene(2);
    // 書いた順に q が先。det = (2p+q)(p+3q)
    has(&s, 2, &["3q² + 7qp + 2p²", "(q, p)"]);
    has(&s, 1, &["det (qD + pC) = −2"]);
    let s = Sheet::new(&["C= ⟦2,0;0,1⟧", "D= ⟦1,1;0,3⟧", "N=C-kD"]).param("k", 2.0).set("linalg", "mix").scene(2);
    has(&s, 1, &["det N = 0"]);
    has(&s, 2, &["スライダー 2 つ"]);
    // ほかのスライダー a は、今の値を入れて言う: det(u(1,a;a,1)+vI) = (u+v)² − a²u²
    let s = Sheet::new(&["A= ⟦1,a;a,1⟧", "B= ⟦1,0;0,1⟧", "M=uA+vB"]).param("a", 2.0).param("u", 1.0).param("v", 1.0).set("linalg", "mix").scene(2);
    has(&s, 2, &["−3u² + 2uv + v²", "v = −3u、v = u"]);
}

// ---- 平面 ----

const PAIR: [&str; 3] = ["A= ⟦1,0;0,1⟧", "B= ⟦0,1;1,0⟧", "@det (uA+vB)=0"];

#[test]
fn the_plane_shows_the_lines_and_the_point() {
    let s = plane(&PAIR, &[("u", 1.0), ("v", 2.0)]).scene(2);
    assert!(s.kind.starts_with("スライダーの平面 (u, v)"));
    has(&s, 0, &["左辺 = u² − v²", "v = −u、v = u"]);
    has(&s, 1, &["(1, 2)", "左辺 −3", "成り立ちません"]);
    for w in layer(&s, "成り立つ所").iter().filter(|p| p[0].is_finite()) {
        assert!((w[0].abs() - w[1].abs()).abs() < 1e-9);
    }
    // つかめる点は、2 つのスライダーへ書き戻す
    assert_eq!(s.handles[0].at, [1.0, 2.0, 0.0]);
    assert_eq!(s.handles[0].write, [Write::Param("u".into()), Write::Param("v".into()), Write::None]);
    let on = plane(&PAIR, &[("u", 0.7), ("v", -0.7)]).scene(2);
    assert!(on.notes[1].ends_with("成り立ちます"), "{:?}", on.notes);
    assert_eq!(on.notes.len(), s.notes.len());
}

#[test]
fn without_the_setting_nothing_changes() {
    let bare = Sheet::new(&PAIR).param("u", 1.0).param("v", 1.0);
    assert!(!bare.kind(2).contains("平面 ("), "{}", bare.kind(2));
    assert!(!Sheet::new(&["A= ⟦1,0;0,1⟧", "B= ⟦0,1;1,0⟧", "M=uA+vB"]).param("u", 1.0).param("v", 1.0).kind(2).contains("混ぜ方"));
}

#[test]
fn the_named_matrix_and_the_chosen_axes() {
    let rows = ["A= ⟦1,0;0,1⟧", "B= ⟦0,1;1,0⟧", "M=uA+vB", "@det (M)=0"];
    let s = plane(&rows, &[("u", 1.0), ("v", 1.0)]).scene(3);
    has(&s, 0, &["u² − v²"]);
    assert!(s.notes[1].ends_with("成り立ちます"));
    // 横を v に
    let s = plane(&rows, &[("u", 1.0), ("v", 3.0)]).set("planeX", "v").set("planeY", "u").scene(3);
    assert_eq!(s.handles[0].at, [3.0, 1.0, 0.0]);
    assert_eq!(s.handles[0].write[0], Write::Param("v".into()));
    has(&s, 0, &["−v² + u²"]);
    // 無くなった名前が残っていても、すり替えずに書いた順へ
    let s = plane(&rows, &[("u", 1.0), ("v", 3.0)]).set("planeX", "s").scene(3);
    assert_eq!(s.handles[0].write[0], Write::Param("u".into()));
}

#[test]
fn the_other_zero_sets_on_the_plane() {
    let turn = ["A= ⟦1,0;0,1⟧", "B= ⟦0,-1;1,0⟧", "@det (uA+vB)=0"];
    let s = plane(&turn, &[("u", 1.0), ("v", 0.0)]).scene(2);
    has(&s, 0, &["原点 (0, 0) だけ"]);
    assert!(s.points.iter().any(|l| l.role == Role::Main && points(l) == [[0.0; 3]]));
    let flat = ["A= ⟦1,0;0,0⟧", "B= ⟦0,1;0,0⟧", "@det (uA+vB)=0"];
    let s = plane(&flat, &[("u", 1.0), ("v", 0.0)]).scene(2);
    assert_eq!(s.fills.len(), 1);
    assert!(s.notes[1].ends_with("成り立ちます"));
}

/// 行列式でなくても、数の等式・不等式なら同じ道
#[test]
fn any_equation_of_two_sliders() {
    // 重根の条件 b² = 4c は放物線
    let s = plane(&["b^(2)=4c"], &[("b", 2.0), ("c", 1.0)]);
    let o = s.over(0);
    has(&o, 0, &["左辺 − 右辺 = b² − 4c"]);
    assert!(o.notes[1].ends_with("成り立ちます"));
    assert!(s.kind(0).contains("陰関数"), "{}", s.kind(0));
    assert!(plane(&["b^(2)=4c"], &[("b", 2.0), ("c", 1.5)]).over(0).notes[1].ends_with("成り立ちません"));
    // 1 − p² − q² = 0 は円。行列の成分が 1 次式でも
    let s = plane(&["C= ⟦1+p,q;q,1-p⟧", "@det (C)=0"], &[("p", 0.6), ("q", 0.8)]);
    has(&s.over(1), 0, &["−p² − q² + 1"]);
    assert!(s.over(1).notes[1].ends_with("成り立ちます"));
    assert!(s.kind(1).contains("陰関数"));
    // 不等式は領域: 向きがそのままの混ぜ方
    let s = plane(&["A= ⟦1,0;0,1⟧", "B= ⟦0,1;1,0⟧", "@det (uA+vB)>0"], &[("u", 2.0), ("v", 1.0)]);
    assert!(s.kind(2).contains("不等式"), "{}", s.kind(2));
    assert!(s.over(2).notes[1].ends_with("成り立ちます"));
    let s = plane(&["A= ⟦1,0;0,1⟧", "B= ⟦0,1;1,0⟧", "@det (uA+vB)>0"], &[("u", 1.0), ("v", 1.0)]);
    assert!(s.over(2).notes[1].ends_with("成り立ちません"));
}

#[test]
fn what_it_cannot_draw_it_says() {
    // 正方でない行列: 行列式の行の誤りはそのまま
    let long = plane(&["A= ⟦1,2,0;0,1,1⟧", "B= ⟦1,0,1;1,-1,0⟧", "@det (uA+vB)=0"], &[("u", 1.0), ("v", 1.0)]);
    assert!(long.error(2).contains("正方"), "{}", long.error(2));
    // スライダーが 1 つ・座標の入った式は、今までの図
    let one = ["A= ⟦1,0;0,1⟧", "B= ⟦0,1;1,0⟧", "@det (A+kB)=0"];
    let k = plane(&one, &[("k", 1.0)]).kind(2);
    assert!(k.starts_with(&Sheet::new(&one).param("k", 1.0).kind(2)) && k.contains("2 つ以上"), "{k}");
    let xy = ["A= ⟦1,0;0,1⟧", "B= ⟦0,1;1,0⟧", "@det (xA+yB)=0"];
    assert!(plane(&xy, &[("u", 1.0), ("v", 1.0)]).kind(2).contains("陰関数"));
}

// ---- 読み: M(cos t, sin t)^T と、スライダーの u・v ----

/// 紙の上の書き方 M(cos t, sin t)^T は、縦のベクトルに掛けたもの
#[test]
fn a_column_written_sideways() {
    let a = "A= ⟦1,2;0,1⟧";
    let curve = "媒介変数表示の曲線";
    for e in ["A( cos t, sin t)^(T)", "A⟦cos t;sin t⟧", "A( cos t, sin t)"] {
        assert_eq!(Sheet::new(&[a, e]).kind(1), curve, "{e}");
    }
    // A(1,2)^T = (5, 2)
    let y = |e: &str| Sheet::new(&[a, &format!("Q={e}"), "y=Q_(1)+10Q_(2)"]).graph(2, &[0.0])[0];
    assert_eq!(y("A(1,2)^(T)"), 25.0);
    assert_eq!(y("2A(1,2)^(T)"), 50.0);
    assert_eq!(y("A A(1,2)^(T)"), 29.0); // A(5,2) = (9, 2)
    // 縦と横の決まっている名前・大きさの合わない組は、誤りのまま。(1,2)^T だけの行は今までどおり横の行列
    assert!(Sheet::new(&[a, "v=(1,2)", "A v^(T)"]).error(2).contains("掛けられません"));
    assert!(Sheet::new(&[a, "A(1,2,3)^(T)"]).error(1).contains("掛けられません"));
    assert!(Sheet::new(&["(1,2)^(T)"]).kind(0).contains("1×2"));
    // 正しい積 (2,1)^T の列 × 横の行は、今までどおり 2×2
    assert_eq!(Sheet::new(&["C= ⟦3;4⟧", "P=C (1,2)^(T)", "y=P_(2,2)"]).graph(2, &[0.0]), [8.0]);
}

/// u・v がスライダーなら、M = uA + vB の中の u・v は値。円の像は曲線（u・v を媒介変数と見て立体にしない）
#[test]
fn sliders_named_u_and_v_inside_a_definition() {
    let rows = ["A= ⟦1,0;0,1⟧", "B= ⟦0,1;1,0⟧", "M=uA+vB", "M( cos t, sin t)^(T)", "M(1,1)^(T)"];
    let s = Sheet::new(&rows).param("u", 2.0).param("v", 1.0);
    assert_eq!(s.kind(3), "媒介変数表示の曲線");
    assert!(s.kind(4).starts_with("点") || s.kind(4) == "媒介変数表示の曲線", "{}", s.kind(4));
    // 名前が p・q のときと、同じ形
    let other = Sheet::new(&["A= ⟦1,0;0,1⟧", "B= ⟦0,1;1,0⟧", "M=pA+qB", "M( cos t, sin t)^(T)"]).param("p", 2.0).param("q", 1.0);
    let (a, b) = (s.mesh(3), other.mesh(3));
    let (a, b) = (a.positions(), b.positions());
    assert!(!a.is_empty() && a == b);
    // 行に u・v を書いた面は、スライダーがあっても今までどおり面
    assert_eq!(Sheet::new(&["(u cos v,u sin v,v)"]).param("u", 1.0).param("v", 1.0).solid().kind(0), "媒介変数表示の曲面");
    // スライダーが無ければ、W = u + iv は使う行の媒介変数
    assert_eq!(Sheet::new(&["W=u+i v", "(Re(W^(2)),Im(W^(2)),u)"]).solid().kind(1), "媒介変数表示の曲面");
}

// ---- 成分の格子 ----

/// 番号の付いた族 T_{ijk} = 100i + 10j + k（2×3×2）
fn family(sets: &[(&str, &str)]) -> Scene {
    let s = Sheet::new(&["T_(ijk)=100i+10j+k,1<=i<=2,1<=j<=3,1<=k<=2"]).set("tcells", true);
    sets.iter().fold(s, |s, (k, v)| s.set(k, v)).scene(0)
}

/// 格子の数（上の行から。値の無いマスは飛ばす）
fn texts(s: &Scene) -> Vec<Vec<String>> {
    let c = s.cells.as_ref().expect("格子が無い");
    c.texts.chunks(c.raster.w).rev().map(|r| r.iter().filter(|t| !t.is_empty()).cloned().collect()).collect()
}

#[test]
fn a_slice_of_three_axes() {
    let s = family(&[]);
    assert!(s.kind.contains("3 軸") && s.kind.contains("2×3×2"), "{}", s.kind);
    assert_eq!(texts(&s), [["111", "121", "131"], ["211", "221", "231"]]);
    has(&s, 0, &["(1, 1, 1) 成分 = 111"]);
    // 3 番目の番号を 2 に。色の目盛りは、断面でなく全体の最小〜最大のまま
    let t = family(&[("tat3", "2")]);
    assert_eq!(texts(&t)[1], ["212", "222", "232"]);
    assert_eq!((s.cell_style.range, t.cell_style.range), (Some((111.0, 232.0)), Some((111.0, 232.0))));
    // i を固定して j を縦、k を横
    let u = family(&[("tax1", "fix"), ("tat1", "2"), ("tax2", "down"), ("tax3", "across")]);
    assert_eq!(texts(&u), [["211", "212"], ["221", "222"], ["231", "232"]]);
    // マスを押した所（2 行 3 列）
    has(&family(&[("tcx", "3.2"), ("tcy", "-1.8")]), 0, &["(2, 3, 1) 成分 = 231"]);
}

#[test]
fn an_index_outside_is_said_and_not_replaced() {
    for k in ["3", "0", "-2"] {
        let s = family(&[("tat3", k)]);
        assert!(s.cells.is_none());
        has(&s, 0, &["3 番目の軸", "範囲の外", "1〜2"]);
        // ⚙ の項目は出したまま（直せるように）
        assert_eq!(s.knobs.iter().filter(|k| k.key == "taxis").count(), 3);
    }
    has(&family(&[("tat3", "1.5")]), 0, &["整数ではありません"]);
    has(&family(&[("tcx", "9"), ("tcy", "-1")]), 0, &["今の格子の外"]);
}

#[test]
fn the_terms_of_a_contraction() {
    // Σ_k T_{21k} w_k、w = (3, −1): 633 − 212 = 421
    let s = family(&[("tax3", "sum"), ("tw3", "3,-1"), ("tcx", "1"), ("tcy", "-2")]);
    assert_eq!(texts(&s)[1], ["211", "221", "231", "212", "222", "232", "421", "441", "461"]);
    has(&s, 0, &["k について足す", "(2, 1) 成分 = 421", "2 個の項", "成分 × 重み"]);
    has(&s, 1, &["421 = 633 + (−212)"]);
    // 元の成分 2 つと和が囲まれる
    assert_eq!(layer(&s, "足している成分と、和").iter().filter(|p| p[0].is_nan()).count(), 3);
    // 和の棒の高さは、項の棒の和（正負の向きも）
    let bar = |name: &str| points(s.fills.iter().find(|l| l.name == name).unwrap());
    let height = |p: &[[f64; 3]]| p[2][1] - p[0][1];
    let (plus, minus) = (bar("足す項（正）と和"), bar("足す項（負）"));
    assert!((height(&plus[..6]) + height(&minus[..6]) - height(&plus[6..])).abs() < 1e-12);
    // 重みはスライダーの式でもよい。個数が違えば言う
    // 番号 2 つの族は行列になるので、行列の見せ方から
    let own = Sheet::new(&["T_(ij)=i+j,1<=i<=2,1<=j<=2"]).param("a", 2.0).set("linalg", "cells").set("tax2", "sum").set("tw2", "a,a^(2)");
    has(&own.scene(0), 1, &["16 = 4 + 12"]);
    has(&family(&[("tax3", "sum"), ("tw3", "1,2,3")]), 0, &["2 個にしてください", "今は 3 個"]);
}

#[test]
fn four_axes_and_matrices() {
    let four = Sheet::new(&["R_(ijkl)=i+2j+4k+8l,1<=i<=2,1<=j<=2,1<=k<=2,1<=l<=2"]).set("tcells", true).set("tax4", "sum").set("tat3", 2);
    // k = 2 で、l について足す: Σ_l (i+2j+8+8l) = 2(i+2j+8) + 24。(1,1) は 46
    let s = four.scene(0);
    has(&s, 0, &["(1, 1) 成分 = 46"]);
    has(&s, 1, &["46 = 19 + 27"]);
    // 行列の行（2 軸）: 行の和
    let m = Sheet::new(&["A= ⟦1/2,1/3;-1,0⟧"]).set("linalg", "cells").set("tax2", "sum");
    has(&m.scene(0), 1, &["5/6 = 0.5 + 1/3"]);
    assert_eq!(texts(&m.scene(0))[1], ["−1", "0", "−1"]);
    // 正と負は形でも分ける。0 には形が無い
    let s = Sheet::new(&["A= ⟦2,-2;0,1⟧"]).set("linalg", "cells").scene(0);
    let marks = |s: &Scene, n: &str| layer(s, n).iter().filter(|p| p[0].is_nan()).count();
    assert_eq!((marks(&s, "正（四角の大きさが絶対値）"), marks(&s, "負（ひし形の大きさが絶対値）")), (2, 1));
}

#[test]
fn families_that_are_not_boxes_keep_their_own_picture() {
    for (e, why) in [("T_(ij)=i+j", "終わりが決まっていません"), ("T_(ij)=i+j,0<=i<=2,1<=j<=2", "1 から始まっていません"), ("T_(ij)=i+j,1<=i<j<=3", "1 から始まっていません"), ("T_(ij)=i+j,1<=i<=2,1<=j<=2,i≠j", "値がありません")] {
        let on = Sheet::new(&[e]).set("tcells", true);
        assert!(on.kind(0).starts_with(Sheet::new(&[e]).kind(0).split('（').next().unwrap()), "{e}");
        assert!(on.scene(0).notes.iter().all(|n| !n.contains("成分 =")), "{e}");
        assert!(on.kind(0).contains(why), "{}", on.kind(0));
    }
}

// ---- テンソルの行（土台は tensors.rs）----

#[test]
fn tensor_rows_use_the_same_grid() {
    // u⊗v⊗w の (i, j, k) 成分は u_i v_j w_k
    let rows = ["a=(1,2)", "b=(3,-1)", "c=(1,0,5)", "T=a⊗b⊗c"];
    let s = Sheet::new(&rows).set("tcells", true).set("tat3", 3).scene(3);
    assert!(s.kind.contains("3 軸") && s.kind.contains("2×2×3"), "{}", s.kind);
    assert_eq!(texts(&s), [["15", "−5"], ["30", "−10"]]);
    // Σ_k: (1 + 0 + 5) 倍
    let s = Sheet::new(&rows).set("tcells", true).set("tax3", "sum").set("tcy", -2).set("tcx", 1).scene(3);
    has(&s, 1, &["36 = 6 + 0 + 30"]);
    // ⚙ が切ってあれば、土台の絵のまま
    assert!(!Sheet::new(&rows).kind(3).contains("成分の格子"));
}

#[test]
fn undecided_entries_are_not_zero() {
    // 1 つ目の断面だけを決めた 2×2×2
    let rows = ["A= ⟦1,2;3,4⟧", "T∈ℝ^(2×2×2)", "T_(ij1)=A_(ij)", "S=2T"];
    let sheet = Sheet::new(&rows).set("tcells", true);
    let s = sheet.clone().set("tat3", 2).scene(3);
    assert_eq!(texts(&s), [["未定", "未定"], ["未定", "未定"]]);
    assert!(s.notes.iter().any(|n| n.contains("0 とは限りません")));
    let s = sheet.set("tax3", "sum").scene(3);
    assert!(s.notes.iter().any(|n| n.contains("和も未定")), "{:?}", s.notes);
}
