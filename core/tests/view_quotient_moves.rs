//! 商の見方の間で点を動かす（文書 27 の NQ4。`core/src/views/quotient/` の `moves.rs`・`far.rs`・`trace.rs`）のテスト:
//! 円・円柱・トーラスの上でつまんだ点を元の値に戻す・代表との差・平らな距離と最短の道・商の上の直線。答えは手で計算した値
#[path = "common/view.rs"]
mod view;

use graph_core::scene::{InputPoint, Layer, Part, Role, Scene, Target, Write, P3};
use std::f64::consts::TAU;
use view::{points, Sheet};

const PLANE: &str = "ℝ^(2)/ℤ^(2)";
/// 三角格子 ⟨(1, 0), (1/2, √3/2)⟩
const TRIANGLE: &str = "ℝ^(2)/⟨(1,0),(1/2, sqrt(3)/2)⟩";
/// 斜めの格子 ⟨(1, 0), (9/10, 1/10)⟩
const SLANTED: &str = "ℝ^(2)/⟨(1,0),(9/10,1/10)⟩";

fn sheet(rows: &[&str], half: f64) -> Sheet {
    let mut s = Sheet::new(rows);
    s.view = [-half, half, -half, half, -half, half];
    s
}

fn has(text: &str, parts: &[&str]) {
    for p in parts {
        assert!(text.contains(p), "「{text}」に「{p}」が無い");
    }
}

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-9, "{a} と {b}");
}

fn finite(l: &Layer) -> Vec<P3> {
    points(l).into_iter().filter(|p| p[0].is_finite()).collect()
}

/// 線の、切れ目で分けた本
fn pieces(l: &Layer) -> Vec<Vec<P3>> {
    points(l).split(|p| p[0].is_nan()).filter(|p| !p.is_empty()).map(<[P3]>::to_vec).collect()
}

fn gap(p: P3, q: P3) -> f64 {
    (0..3).map(|k| (p[k] - q[k]).powi(2)).sum::<f64>().sqrt()
}

fn length(l: &Layer) -> f64 {
    pieces(l).iter().flat_map(|p| p.windows(2)).map(|w| gap(w[0], w[1])).sum()
}

fn notes(s: &Scene) -> String {
    s.notes.join(" ")
}

// ---------------------------------------------------------------------------
// 平らな距離と最短の道
// ---------------------------------------------------------------------------

fn far(space: &str, p: &str, q: &str) -> Sheet {
    sheet(&[&format!("d([{p}]_({space}),[{q}]_({space}))")], 5.0)
}

/// 最短の道の層
fn ways(s: &Scene) -> &Layer {
    s.lines.iter().find(|l| l.name == "最短の道").unwrap_or_else(|| panic!("最短の道が無い: {}", s.kind))
}

/// 距離の値（文）と、最短の道の本数。割る前の平面での道の本数と長さも、文と合うかを見る
fn check(space: &str, p: &str, q: &str, value: &str, near: f64, n: usize) {
    for (p, q) in [(p, q), (q, p)] {
        let s = far(space, p, q).set("view", "cover").scene(0);
        has(&s.kind, &[&format!("= {value}"), &format!("最短の道は {n} 本")]);
        let list = pieces(ways(&s));
        assert_eq!(list.len(), n, "{}", s.kind);
        for l in list {
            close(gap(l[0], l[l.len() - 1]), near);
        }
    }
}

#[test]
fn flat_distance_on_the_circle() {
    check("ℝ/ℤ", "1/4", "7/8", "3/8", 0.375, 1);
    check("ℝ/ℤ", "0", "1/2", "1/2", 0.5, 2);
    // 代表をずらしても同じ
    check("ℝ/ℤ", "17/4", "-1/8", "3/8", 0.375, 1);
    check("ℝ/2 pi ℤ", "0", "3 pi /2", "π/2", TAU / 4.0, 1);
    check("ℝ/5ℤ", "1/2", "9/2", "1", 1.0, 1);
}

#[test]
fn flat_distance_on_the_square_torus() {
    check(PLANE, "(0,0)", "(1/2,1/2)", "√2/2", 0.5f64.sqrt(), 4);
    check(PLANE, "(1/10,1/10)", "(9/10,9/10)", "√2/5", 0.08f64.sqrt(), 1);
    check(PLANE, "(31/10,-9/10)", "(9/10,29/10)", "√2/5", 0.08f64.sqrt(), 1);
    // 左右だけ同じ近さ
    check(PLANE, "(0,0)", "(1/2,1/3)", "√13/6", 13f64.sqrt() / 6.0, 2);
    check("ℂ/(ℤ+iℤ)", "0", "3/4+i", "1/4", 0.25, 1);
}

#[test]
fn flat_distance_on_other_lattices() {
    // 三角格子: 正三角形の重心は 3 つの頂点から同じ遠さ √3/3
    check(TRIANGLE, "(0,0)", "(1/2, sqrt(3)/6)", "√3/3", 1.0 / 3f64.sqrt(), 3);
    check(TRIANGLE, "(0,0)", "(1/2,0)", "1/2", 0.5, 2);
    // 1 方向だけで割った円柱: 高さは縮まらない
    check("ℝ^(2)/(ℤ×⦃0⦄)", "(0,0)", "(3/4,1)", "√17/4", 17f64.sqrt() / 4.0, 1);
    check("ℝ^(2)/(ℤ×⦃0⦄)", "(0,0)", "(1/2,0)", "1/2", 0.5, 2);
    check("ℝ/ℤ×ℝ", "(1/8,-3)", "(7/8,-3)", "1/4", 0.25, 1);
}

/// d（平面の差）と格子点の、総当たりの最短の長さと本数
fn brute(a: [f64; 2], b: [f64; 2], d: [f64; 2]) -> (f64, usize) {
    let mut all = Vec::new();
    for i in -80..=80 {
        for j in -80..=80 {
            let (i, j) = (f64::from(i), f64::from(j));
            all.push((d[0] - i * a[0] - j * b[0]).hypot(d[1] - i * a[1] - j * b[1]));
        }
    }
    let least = all.iter().copied().fold(f64::INFINITY, f64::min);
    (least, all.iter().filter(|v| **v < least + 1e-9).count())
}

#[test]
fn a_slanted_lattice_is_searched_not_rounded() {
    let (a, b) = ([1.0, 0.0], [0.9, 0.1]);
    for (x, y) in [("1/4", "1/4"), ("1/2", "1/2"), ("3/10", "1/20"), ("-2/5", "7/10"), ("1/20", "-1/20"), ("1/3", "2/7")] {
        let value = |t: &str| t.split_once('/').map(|(p, q)| p.parse::<f64>().unwrap() / q.parse::<f64>().unwrap()).unwrap();
        let (least, n) = brute(a, b, [value(x), value(y)]);
        let s = far(SLANTED, "(0,0)", &format!("({x},{y})")).set("view", "cover").scene(0);
        if least < 1e-9 {
            has(&s.kind, &["= 0", "同じ類"]);
            continue;
        }
        let list = pieces(ways(&s));
        assert_eq!(list.len(), n, "({x},{y}) {}", s.kind);
        list.iter().for_each(|l| close(gap(l[0], l[l.len() - 1]), least));
    }
}

#[test]
fn the_same_distance_for_other_names_and_bases() {
    let kind = |rows: &[&str], k: usize, p: &[(&str, f64)]| {
        let s = p.iter().fold(sheet(rows, 5.0), |s, (n, v)| s.param(n, *v));
        s.kind(k)
    };
    for (p, q) in [("a", "b"), ("m", "n"), ("alpha", "beta")] {
        let text = |n: &str| if n.len() > 1 { format!("{{{n}}}") } else { n.to_string() };
        let row = format!("d([{}]_(ℝ/ℤ),[{}]_(ℝ/ℤ))", text(p), text(q));
        has(&kind(&[&row], 0, &[(p, 0.25), (q, 3.875)]), &["= 0.375"]);
    }
    // 名前つきの商（latex.ts は [a]_T を @class にする）・名前と式の混ざったもの
    has(&kind(&["T=ℝ/ℤ", "d( @class(1/4,T) , @class(7/8,T) )"], 1, &[]), &["= 3/8"]);
    has(&kind(&["K=ℝ/ℤ", "d([1/4]_(ℝ/ℤ), @class(7/8,K) )"], 1, &[]), &["= 3/8"]);
    // 同じ格子の、別の基底
    check("ℝ^(2)/⟨(1,0),(7,1)⟩", "(0,0)", "(1/2,1/2)", "√2/2", 0.5f64.sqrt(), 4);
    has(&kind(&["d([(0,0)]_(ℝ^(2)/ℤ^(2)),[(1/2,0)]_(ℝ^(2)/⟨(1,0),(7,1)⟩))"], 0, &[]), &["= 1/2"]);
}

#[test]
fn the_same_class_has_distance_zero() {
    let s = far(PLANE, "(1/3,1/5)", "(-2/3,16/5)").scene(0);
    has(&s.kind, &["= 0", "同じ類"]);
    assert!(s.lines.iter().all(|l| l.name != "最短の道"));
    // 見えない差も 0 ではない
    let s = far("ℝ/ℤ", "0", "10^(-20)").scene(0);
    has(&s.kind, &["= 10⁻²⁰"]);
}

#[test]
fn the_shortest_way_is_drawn_in_every_view() {
    // 円: 1/4 から 7/8 へは 0 を通る弧。長さ 3/8
    let s = far("ℝ/ℤ", "1/4", "7/8").scene(0);
    let l = ways(&s);
    assert!((length(l) - 0.375).abs() < 1e-3, "{}", length(l));
    finite(l).iter().for_each(|p| close(p[0].hypot(p[1]), 1.0 / TAU));
    // 0 の所を通る
    assert!(finite(l).iter().any(|p| gap(*p, [1.0 / TAU, 0.0, 0.0]) < 1e-9));
    // 基本の領域: [0, 1/4] と [7/8, 1] の 2 本に切れる
    let s = far("ℝ/ℤ", "1/4", "7/8").set("view", "domain").scene(0);
    assert_eq!(pieces(ways(&s)).len(), 2);
    close(length(ways(&s)), 0.375);
    // 正方形の角をまたぐ道。トーラスの上では、道の両端が 2 つの点に乗る
    let d = far(PLANE, "(1/10,1/10)", "(9/10,9/10)");
    let s = d.clone().set("view", "domain").scene(0);
    close(length(ways(&s)), 0.08f64.sqrt());
    assert!(finite(ways(&s)).iter().all(|p| (-1e-9..1.0 + 1e-9).contains(&p[0]) && (-1e-9..1.0 + 1e-9).contains(&p[1])));
    let s = d.solid().scene(0);
    assert!(s.frames.is_some(), "商の行と一緒に貼る");
    let line = finite(ways(&s));
    let dots: Vec<P3> = s.points.iter().flat_map(finite).collect();
    assert_eq!(dots.len(), 2);
    for p in dots {
        assert!([line[0], line[line.len() - 1]].iter().any(|q| gap(p, *q) < 1e-9));
    }
}

#[test]
fn mistakes_in_a_distance_are_explained() {
    let error = |row: &str| sheet(&[row], 5.0).error(0);
    has(&error("d([1/4]_(ℝ/ℤ),[7/8]_(ℝ/2ℤ))"), &["違う商", "同じ商"]);
    has(&error("d([1/4]_(ℝ/ℤ),[(0,0)]_(ℝ^(2)/ℤ^(2)))"), &["違う商"]);
    has(&error("d([0]_(ℝ/(x∼-x)),[1]_(ℝ/(x∼-x)))"), &["群で割った商"]);
}

#[test]
fn a_defined_d_keeps_its_own_reading() {
    // d がこの図の関数・スライダーなら、距離の行にしない
    let rows = ["d(x,y)=x-y", "d([1/4]_(ℝ/ℤ),[7/8]_(ℝ/ℤ))"];
    match sheet(&rows, 5.0).read(1) {
        Ok(l) => assert!(!l.kind.contains("平らな距離"), "{}", l.kind),
        Err(e) => assert!(!e.contains("平らな距離"), "{e}"),
    }
    assert!(sheet(&rows[1..], 5.0).param("d", 2.0).read(0).map_or(true, |l| !l.kind.contains("平らな距離")));
    has(&sheet(&["d(x,y)=x-y", "z=d(x,y)"], 5.0).kind(1), &["f(x, y)"]);
}

// ---------------------------------------------------------------------------
// 代表との差
// ---------------------------------------------------------------------------

#[test]
fn the_representative_and_the_lattice_element() {
    let note = |row: &str| {
        let s = sheet(&[row], 5.0).scene(0);
        format!("{} {}", s.kind, notes(&s))
    };
    has(&note("[7/4]_(ℝ/ℤ)"), &["代表 3/4", "7/4 − 3/4 = 1"]);
    has(&note("[-1/4]_(ℝ/ℤ)"), &["代表 3/4", "−1/4 − 3/4 = −1"]);
    has(&note("[(9/4,-1/2)]_(ℝ^(2)/ℤ^(2))"), &["代表 (1/4, 1/2)", "= (2, −1)"]);
    // 斜めの格子では、差は基底の整数倍の和: (5/2, 3/2) = 1·(2, 0) + 1·(1/2, 3/2)
    has(&note("[(5/2,3/2)]_(ℝ^(2)/⟨(2,0),(1/2,3/2)⟩)"), &["代表 (0, 0)", "= (5/2, 3/2)", "1 と 1"]);
    has(&note("[1/3]_(ℝ/ℤ)"), &["代表 1/3", "= 0"]);
}

// ---------------------------------------------------------------------------
// つまんで動かす
// ---------------------------------------------------------------------------

fn names(h: &InputPoint) -> Vec<String> {
    h.write.iter().map(|w| if let Write::Param(n) | Write::Turn(n) = w { n.clone() } else { String::new() }).collect()
}

fn turning(h: &InputPoint) -> bool {
    h.write.iter().any(|w| matches!(w, Write::Turn(_)))
}

/// つまんだ点 h を p（画面が 3D なら、p を通る向き ray の視線）へ動かしたときの、スライダーの値
fn drag(row: &str, now: &[(&str, f64)], h: &InputPoint, start: [f64; 2], p: P3, ray: P3) -> Vec<(String, f64)> {
    let three = |v: P3| v.map(|x| x.to_string()).join(",");
    let args = format!("{};{};{};{};{};{},{}", names(h)[..2].join(","), if turning(h) { "glued" } else { "flat" }, three(p), three(ray), three(h.at), start[0], start[1]);
    let values: Vec<f64> = now.iter().flat_map(|(_, v)| [*v, 0.0]).collect();
    graph_core::definitions(row);
    let answer = graph_core::view_answer("quotient", &args, row, &now.iter().map(|n| n.0).collect::<Vec<_>>().join(","), &values).unwrap_or_else(|e| panic!("{row}: {e}"));
    let body = answer.head.trim_matches(['{', '}']).to_string();
    body.split(',').filter(|t| !t.is_empty()).map(|t| t.split_once(':').unwrap()).map(|(n, v)| (n.trim_matches('"').into(), v.parse().unwrap())).collect()
}

fn value(list: &[(String, f64)], name: &str) -> f64 {
    list.iter().find(|v| v.0 == name).unwrap_or_else(|| panic!("{name} が無い: {list:?}")).1
}

/// 行を now の値で描いたときの、つかめる点
fn grips(row: &str, now: &[(&str, f64)], view: &str, solid: bool) -> Vec<InputPoint> {
    let s = now.iter().fold(sheet(&[row], 5.0), |s, (n, v)| s.param(n, *v)).set("view", view);
    (if solid { s.solid() } else { s }).scene(0).handles
}

const NONE: P3 = [0.0; 3];
const CIRCLE: &str = "[a]_(ℝ/ℤ)";
const TORUS: &str = "[(a,b)]_(ℝ^(2)/ℤ^(2))";

#[test]
fn a_point_dragged_around_the_circle_keeps_counting() {
    let r = 1.0 / TAU;
    let mut a = 0.1;
    // 角 2π(0.1 + 0.05k) へ順に動かす。2 周で 2 増える
    for k in 1..=40 {
        let want = 0.1 + 0.05 * f64::from(k);
        let h = grips(CIRCLE, &[("a", a)], "", false);
        assert_eq!(h.len(), 1);
        assert!(turning(&h[0]) && names(&h[0]) == ["a", "", ""]);
        // 円の外側をつまんでいても、角だけで決まる
        let (sin, cos) = (TAU * want).sin_cos();
        let next = value(&drag(CIRCLE, &[("a", a)], &h[0], [a, 0.0], [1.7 * r * cos, 1.7 * r * sin, 0.0], NONE), "a");
        close(next, want);
        a = next;
    }
    close(a, 2.1);
    // 逆に回せば減って、負になる
    let h = grips(CIRCLE, &[("a", 0.05)], "", false);
    let (sin, cos) = (-TAU * 0.1).sin_cos();
    close(value(&drag(CIRCLE, &[("a", 0.05)], &h[0], [0.05, 0.0], [r * cos, r * sin, 0.0], NONE), "a"), -0.1);
}

#[test]
fn ten_places_on_the_torus_go_back_to_the_values() {
    for k in 0..10 {
        let (a, b) = (0.083 + 0.31 * f64::from(k), -0.47 + 0.173 * f64::from(k));
        let at = grips(TORUS, &[("a", a), ("b", b)], "", true)[0].at;
        // 管の真ん中から外へ向かう視線（面の表をまっすぐ見る）
        let ring = at[0].hypot(at[1]);
        let out = [at[0] - 2.2 * at[0] / ring, at[1] - 2.2 * at[1] / ring, at[2]];
        // 今の値は、少し離れた所
        let (a0, b0) = (a - 0.13, b + 0.17);
        let now = [("a", a0), ("b", b0)];
        let h = grips(TORUS, &now, "", true);
        assert_eq!(h.len(), 1);
        for ray in [NONE, out.map(|v| -v)] {
            let v = drag(TORUS, &now, &h[0], [a0, b0], at, ray);
            close(value(&v, "a"), a);
            close(value(&v, "b"), b);
        }
    }
}

#[test]
fn turning_the_torus_once_adds_one() {
    // 上から見て、輪の向きに 1 周（視線は真下）
    let (mut a, b) = (0.0, 0.0);
    for k in 1..=24 {
        let phi = TAU * f64::from(k) / 24.0;
        let now = [("a", a), ("b", b)];
        let h = grips(TORUS, &now, "", true);
        let p = [-2.2 * phi.sin(), 2.2 * phi.cos(), 0.0];
        let v = drag(TORUS, &now, &h[0], [a, b], p, [0.0, 0.0, -1.0]);
        close(value(&v, "a"), f64::from(k) / 24.0);
        close(value(&v, "b"), 0.0);
        a = value(&v, "a");
    }
    close(a, 1.0);
}

#[test]
fn the_front_of_the_torus_is_followed_and_the_back_stays_behind() {
    // 斜め上から見る: 手前に見える点をつまめば、いつも手前の面。向こう側に隠れた点をつまめば、裏のまま
    let ray = [0.0, 0.8, -0.6];
    let at = |a: f64, b: f64| grips(TORUS, &[("a", a), ("b", b)], "", true)[0].at;
    // (a, b) = (0, 0) は輪の奥の上、(1/2, 0) は手前の上。間を通って動かす
    let h = grips(TORUS, &[("a", 0.0), ("b", 0.0)], "", true);
    let v = drag(TORUS, &[("a", 0.2), ("b", 0.3)], &h[0], [0.0, 0.0], at(0.45, 0.02), ray);
    close(value(&v, "a"), 0.45);
    close(value(&v, "b"), 0.02);
    close(value(&v, "@seen"), 1.0);
    // (1/2, 1/2) は手前の管の下: 上の面に隠れている
    let h = grips(TORUS, &[("a", 0.5), ("b", 0.5)], "", true);
    let v = drag(TORUS, &[("a", 0.5), ("b", 0.5)], &h[0], [0.5, 0.5], at(0.47, 0.52), ray);
    close(value(&v, "@seen"), 0.0);
    close(value(&v, "a"), 0.47);
    close(value(&v, "b"), 0.52);
    // 輪郭の外まで引けば、次からは表の点になる
    let v = drag(TORUS, &[("a", 0.5), ("b", 0.5)], &h[0], [0.5, 0.5], [0.0, -4.0, -3.0], ray);
    close(value(&v, "@seen"), 1.0);
}

#[test]
fn a_ray_past_the_torus_keeps_the_outline() {
    let now = [("a", 0.0), ("b", 0.0)];
    let h = grips(TORUS, &now, "", true);
    // 真上から見て、輪の外（半径 5）を指すと、いちばん外の輪（b = ±1/4）で止まる
    let v = drag(TORUS, &now, &h[0], [0.0, 0.0], [0.0, 5.0, 0.0], [0.0, 0.0, -1.0]);
    assert!((value(&v, "b").abs() - 0.25).abs() < 1e-3, "{v:?}");
    assert!(value(&v, "a").abs() < 1e-9);
}

#[test]
fn the_cylinder_gives_the_height_too() {
    let row = "[(a,b)]_(ℝ^(2)/(6ℤ×⦃0⦄))";
    let now = [("a", 5.8), ("b", 0.5)];
    let h = grips(row, &now, "", true);
    let r = 6.0 / TAU;
    // 周の座標 6.3（角 2π·6.3/6）・高さ −1.25 の点を、外から見る
    let (sin, cos) = (TAU * 6.3 / 6.0).sin_cos();
    let v = drag(row, &now, &h[0], [5.8, 0.5], [r * cos, r * sin, -1.25], [-cos, -sin, 0.0]);
    close(value(&v, "a"), 6.3);
    close(value(&v, "b"), -1.25);
}

#[test]
fn a_slanted_torus_goes_back_too() {
    let row = "[(a,b)]_(ℝ^(2)/⟨(2,0),(1/2,3/2)⟩)";
    let (a, b) = (1.9, 0.4);
    let at = grips(row, &[("a", a), ("b", b)], "", true)[0].at;
    let now = [("a", 1.6), ("b", 0.55)];
    let h = grips(row, &now, "", true);
    let v = drag(row, &now, &h[0], [1.6, 0.55], at, NONE);
    close(value(&v, "a"), a);
    close(value(&v, "b"), b);
}

#[test]
fn crossing_an_edge_enters_from_the_other_side() {
    let now = [("a", 0.9), ("b", 0.3)];
    let h = grips(TORUS, &now, "domain", false);
    assert_eq!(h.len(), 1);
    assert!(!turning(&h[0]));
    close(h[0].at[0], 0.9);
    // 右の辺を越えて 1.2 まで: a は 1.2（0.2 に戻らない）、点は左から 0.2 の所
    let v = drag(TORUS, &now, &h[0], [0.9, 0.3], [1.2, 0.35, 0.0], NONE);
    close(value(&v, "a"), 1.2);
    close(value(&v, "b"), 0.35);
    let next = grips(TORUS, &[("a", 1.2), ("b", 0.35)], "domain", false);
    close(next[0].at[0], 0.2);
    // 2 つ先の升まで続けても同じ
    close(value(&drag(TORUS, &now, &h[0], [0.9, 0.3], [2.6, 0.3, 0.0], NONE), "a"), 2.6);
    // 辺の上の点は 2 か所に見え、どちらもつまめる
    assert_eq!(grips(TORUS, &[("a", 1.0), ("b", 0.3)], "domain", false).len(), 2);
}

#[test]
fn any_point_of_the_class_can_be_held_in_the_plane() {
    let mut s = sheet(&[TORUS], 2.2).param("a", 0.5).param("b", 0.0).set("view", "cover");
    s.view = [-2.2, 2.2, -2.2, 2.2, -2.2, 2.2];
    let h = s.scene(0).handles;
    assert_eq!(h.len(), 20);
    // (−1.5, 1) の写しをつまんで (0.1, −0.2) だけ動かす
    let g = h.iter().find(|g| gap(g.at, [-1.5, 1.0, 0.0]) < 1e-9).expect("写し");
    let v = drag(TORUS, &[("a", 0.5), ("b", 0.0)], g, [0.5, 0.0], [-1.4, 0.8, 0.0], NONE);
    close(value(&v, "a"), 0.6);
    close(value(&v, "b"), -0.2);
}

#[test]
fn only_the_components_that_are_sliders_move() {
    // (0, b): b だけ
    let row = "[(0,b)]_(ℝ^(2)/ℤ^(2))";
    let at = grips(TORUS, &[("a", 0.0), ("b", 0.8)], "", true)[0].at;
    let h = grips(row, &[("b", 0.9)], "", true);
    let v = drag(row, &[("b", 0.9)], &h[0], [0.0, 0.9], at, NONE);
    assert!(v.iter().all(|v| v.0 != "a"), "{v:?}");
    close(value(&v, "b"), 0.8);
    // 式の成分・同じスライダーを 2 度・スライダーでない点は、つまめない
    for row in ["[(2 a,b+1)]_(ℝ^(2)/ℤ^(2))", "[(a,a)]_(ℝ^(2)/ℤ^(2))", "[(a,a/2)]_(ℝ^(2)/ℤ^(2))", "[(1/4,1/2)]_(ℝ^(2)/ℤ^(2))"] {
        assert!(grips(row, &[("a", 0.2), ("b", 0.4)], "", true).is_empty(), "{row}");
    }
    // 複素数の a + bi
    let h = grips("[a+bi]_(ℂ/(ℤ+iℤ))", &[("a", 0.2), ("b", 0.4)], "domain", false);
    assert_eq!(names(&h[0])[..2], ["a", "b"]);
    // ℤ/nℤ の点は整数のまま
    let row = "[k]_(ℤ/12ℤ)";
    let h = grips(row, &[("k", 11.0)], "", false);
    let (sin, cos) = (TAU * 0.04).sin_cos();
    close(value(&drag(row, &[("k", 11.0)], &h[0], [11.0, 0.0], [cos, sin, 0.0], NONE), "k"), 12.0);
}

#[test]
fn both_ends_of_a_distance_can_be_held() {
    let row = "d([a]_(ℝ/ℤ),[b]_(ℝ/ℤ))";
    let now = [("a", 0.25), ("b", 0.875)];
    let h = grips(row, &now, "", false);
    let mut n: Vec<String> = h.iter().map(|h| names(h)[0].clone()).collect();
    n.sort();
    assert_eq!(n, ["a", "b"]);
    let b = h.iter().find(|h| names(h)[0] == "b").unwrap();
    let v = drag(row, &now, b, [0.875, 0.0], [1.0, 0.0, 0.0], NONE);
    close(value(&v, "b"), 1.0);
}

// ---------------------------------------------------------------------------
// 商の上の直線
// ---------------------------------------------------------------------------

/// 傾きの文（計算エンジンの文）の直線 (t, 傾き t)
fn line(slope: &str) -> Sheet {
    sheet(&[&format!("[(t,{slope} t)]_(ℝ^(2)/ℤ^(2))")], 5.0)
}

/// 曲線の層（行の色の線）
fn curve(s: &Scene) -> (usize, &Layer) {
    s.lines.iter().enumerate().find(|l| l.1.role == Role::Main).expect("曲線")
}

#[test]
fn rational_slopes_close_up() {
    for (slope, period, turns) in [("(1/2)", 2.0, "(2, 1)"), ("(2/3)", 3.0, "(3, 2)"), ("(-1/2)", 2.0, "(2, −1)"), ("0", 1.0, "(1, 0)"), ("1.5", 2.0, "(2, 3)")] {
        let s = line(slope).set("view", "domain").scene(0);
        has(&s.kind, &[&format!("{turns} で閉じる")]);
        let f = s.frames.as_ref().expect("▶");
        assert_eq!(f.name, "t");
        close(f.times[0], 0.0);
        close(*f.times.last().unwrap(), period);
    }
    has(&notes(&line("(1/2)").scene(0)), &["2 周", "1 周"]);
}

#[test]
fn an_irrational_slope_does_not_close() {
    let s = line(" sqrt(2)").scene(0);
    has(&s.kind, &["閉じない"]);
    has(&notes(&s), &["有理数でない"]);
    has(&line(" pi ").scene(0).kind, &["閉じない"]);
    // 式の形から分からなければ、断定しない
    let s = line(" sin(1)").scene(0);
    has(&s.kind, &["判定できません"]);
    assert!(!s.kind.contains("閉じない"));
    // スライダーの小数は有理数
    has(&sheet(&["[(t,k t)]_(ℝ^(2)/ℤ^(2))"], 5.0).param("k", 0.25).scene(0).kind, &["(4, 1) で閉じる"]);
    // 文字の名前・代表のずれによらない
    has(&sheet(&["[(t+3/7,m t-5)]_(ℝ^(2)/ℤ^(2))"], 5.0).param("m", 0.25).scene(0).kind, &["(4, 1) で閉じる"]);
}

#[test]
fn a_line_is_cut_at_the_edges_and_straight_in_the_plane() {
    let s = line("(2/3)").set("view", "domain").scene(0);
    let c = curve(&s).1;
    // 縦の辺を 2 回・横の辺を 1 回またぐ: 4 本に切れて、長さの合計は √13
    assert_eq!(pieces(c).len(), 4);
    close(length(c), 13f64.sqrt());
    assert!(finite(c).iter().all(|p| (-1e-9..1.0 + 1e-9).contains(&p[0]) && (-1e-9..1.0 + 1e-9).contains(&p[1])));
    // 元の点では、切れない 1 本の線分 (0, 0) → (3, 2)
    let s = line("(2/3)").set("view", "cover").scene(0);
    let c = curve(&s).1;
    assert_eq!(pieces(c).len(), 1);
    let p = finite(c);
    assert!(gap(p[0], NONE) < 1e-9 && gap(p[p.len() - 1], [3.0, 2.0, 0.0]) < 1e-9);
    p.iter().for_each(|p| close(p[1], 2.0 / 3.0 * p[0]));
}

#[test]
fn a_line_winds_around_the_torus_and_t_runs() {
    let s = line("(1/2)").solid().scene(0);
    let (k, c) = curve(&s);
    let p = finite(c);
    // 面の上にあり、初めと終わりが同じ点
    p.iter().for_each(|p| close((p[0].hypot(p[1]) - 2.2).hypot(p[2]), 0.8));
    assert!(gap(p[0], p[p.len() - 1]) < 1e-9);
    // ▶: 前のほう（lead）は商の行と一緒に貼る 49 コマ、その後で t が進む
    let f = s.frames.as_ref().expect("▶");
    assert_eq!(s.lead, 49);
    assert_eq!(f.at + 1, f.times.len());
    let t = f.tracks.iter().find(|t| t.target == Target::Lines(k) && t.part == Part::Shown).expect("見せる範囲");
    let shown: Vec<f64> = t.data.chunks_exact(2).map(|v| v[1]).collect();
    assert!(shown[..49].iter().all(|n| *n as usize == c.len()));
    assert!(shown[49..].windows(2).all(|w| w[0] < w[1]));
    assert_eq!(*shown.last().unwrap() as usize, c.len());
    // 動く点は、線の見せた所の端にいる
    let dot = f.tracks.iter().find(|t| matches!(t.target, Target::Points(_)) && t.part == Part::All).expect("点");
    let all = f.tracks.iter().find(|t| t.target == Target::Lines(k) && t.part == Part::All).expect("貼る");
    let n = 3 * c.len();
    for j in [49, 90, f.times.len() - 1] {
        let end = 3 * (shown[j] as usize - 1);
        let (a, b) = (&all.data[j * n + end..], &dot.data[3 * j..]);
        assert!(gap([a[0], a[1], a[2]], [b[0], b[1], b[2]]) < 1e-9, "{j}");
    }
    // 初めのコマは平ら
    assert!(all.data[..n].chunks_exact(3).all(|p| p[2].is_nan() || p[2].abs() < 1e-9));
}

#[test]
fn lines_on_the_circle_and_the_cylinder() {
    // ℝ/5ℤ の [2t] は、t が 5/2 進むと 1 周
    let s = sheet(&["[2 t]_(ℝ/5ℤ)"], 5.0).scene(0);
    has(&s.kind, &["閉じる"]);
    close(*s.frames.as_ref().unwrap().times.last().unwrap(), 2.5);
    assert!((length(curve(&s).1) - 5.0).abs() < 5e-3);
    // 円柱: 傾けば、らせんで閉じない。水平なら閉じる
    let row = |y: &str| format!("[(t,{y})]_(ℝ^(2)/(ℤ×⦃0⦄))");
    let s = sheet(&[&row("t/3")], 5.0).solid().scene(0);
    has(&s.kind, &["閉じない"]);
    let z: Vec<f64> = finite(curve(&s).1).iter().map(|p| p[2]).collect();
    assert!(z.iter().copied().fold(0.0, f64::max) > 4.9 && z.iter().copied().fold(0.0, f64::min) < -4.9);
    has(&sheet(&[&row("2")], 5.0).solid().scene(0).kind, &["閉じる"]);
}

#[test]
fn a_curved_line_is_drawn_without_a_verdict() {
    let s = sheet(&["[(t,sin(t)/3)]_(ℝ^(2)/ℤ^(2))"], 5.0).set("view", "domain").scene(0);
    has(&s.kind, &["判定できません"]);
    close(*s.frames.as_ref().unwrap().times.last().unwrap(), TAU);
    // ⚙ の範囲
    let s = line(" sqrt(2)").set("t0", "-1").set("t1", "2 pi ").scene(0);
    let t = &s.frames.as_ref().unwrap().times;
    close(t[s.lead], -1.0);
    close(*t.last().unwrap(), TAU);
    // t のスライダーがあれば、1 つの点（今までどおり）
    has(&sheet(&["[(t,t/2)]_(ℝ^(2)/ℤ^(2))"], 5.0).param("t", 0.5).kind(0), &["代表 (0.5, 0.25)"]);
    has(&sheet(&["[t]_(ℤ/12ℤ)"], 5.0).error(0), &["ℝ"]);
}
