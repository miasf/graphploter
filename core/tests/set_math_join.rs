//! 集合の計算（文書 26 の SN18）と、番号・点ごとの集合（SN16）・点の並びの凸包 hull(P)（文書 25 の FV12）の組み合わせ。答えは手計算

#[path = "common/sets.rs"]
mod sets;

use sets::Sets;
use std::f64::consts::PI;

fn base() -> Sets {
    Sets::new()
        .set("line=true")
        .def("F_(a)=⦃(x,y)∣y>=ax^(2)⦄")
        .def("G(x)=([0,x])")
        .def("A=⦃x∣x∈([0,2])⦄")
        .def("D=⦃(x,y)∣x^2+y^2<=1⦄")
        .def("P=[(0,0),(2,0),(1,2)]")
        .def("K= {hull} (P)")
        .def("B=F_2")
        .def("Q(t)=(t,t^2)")
        .slider("b", 1.0)
}

#[track_caller]
fn says(s: &Sets, row: &str, what: &str) {
    let k = s.read(row).unwrap_or_else(|e| panic!("{row} が誤り: {e}"));
    assert!(k.contains(what), "{row}: {k}");
}

/// 面積と周の長さ
#[track_caller]
fn region(s: &Sets, row: &str, area: f64, around: f64) {
    let g = s.shape(row);
    let near = |a: f64, b: f64| (a - b).abs() < 0.02 + 0.005 * b;
    assert!(near(g.area, area) && near(g.solid, around), "{row}: 面積 {area}・周 {around} のはず: {g:?}");
}

/// 族の 1 つの和・差・倍
#[test]
fn members_of_a_family() {
    let s = base();
    says(&s, "A+G(3)", "[0, 5]");
    says(&s, "G(3)+[0,1)", "[0, 4)");
    says(&s, "2G(3)", "[0, 6]");
    says(&s, "G(3)-G(2)", "[−2, 3]");
    says(&s, "C=G(3)+[0,1)", "[0, 4)");
    says(&s, "{dom} (sqrt(x-1))∩G(3)", "[1, 3]");
    // 頂点を (1, 2) へ
    for row in ["F_2+(1,2)", "B+(1,2)", "F_2+Q(1)+(0,1)"] {
        s.member(row, &[(1.0, 2.0), (2.0, 4.0)], &[(0.0, 0.0), (2.0, 3.9)]);
    }
    s.member("F_(b)+(0,1)", &[(0.0, 1.0), (1.0, 2.0)], &[(0.0, 0.9)]);
    // 2F_1 は y/2 ≥ (x/2)²、つまり y ≥ x²/2
    s.member("2F_1", &[(2.0, 2.0)], &[(2.0, 1.9)]);
}

/// 点の並びの凸包（三角形 (0,0),(2,0),(1,2)。面積 2、周 2 + 2√5）
#[test]
fn hulls_of_lists() {
    let s = base();
    let around = 2.0 + 2.0 * 5f64.sqrt();
    // 半径 1 の円板を足すと、面積は 2 + 周 + π、周は 周 + 2π
    for row in ["{hull}(P)+D", "K+D", "{hull}(P)-D", "{conv}(P)+D", "C= {hull} (P)-D"] {
        region(&s, row, 2.0 + around + PI, around + 2.0 * PI);
    }
    region(&s, "2{hull}(P)", 8.0, 2.0 * around);
    region(&s, "{hull}(P)+(1,1)", 2.0, around);
    region(&s, "{conv}({hull}(P))", 2.0, around);
    s.member("{hull}(P)+D", &[(-1.0, 0.0), (1.0, 3.0)], &[(-0.9, -0.9), (1.0, 3.1)]);
    s.same("({hull}(P))∩(D+(1,0))", "K∩(D+(1,0))");
    says(&s, "{conv}(P)={hull}(P)", "成り立つ（真）");
    says(&s, "(1,1)∈{hull}(P)+D", "成り立つ（真）");
    // 凸包だけの行・比べる行は、今までの道
    says(&s, "{hull}(P)", "凸包（頂点 3 個）");
    says(&s, "{hull}(P)⊆K", "成り立つ（真）");
}

/// 関数の値の分だけずらす。関数の値どうしは、今までどおり点
#[test]
fn shifts_by_values() {
    let s = base();
    s.member("D+Q(1)", &[(1.0, 1.0), (2.0, 1.0)], &[(0.0, 0.0)]);
    s.member("D-Q(b)", &[(-1.0, -1.0)], &[(0.5, 0.5)]);
    assert_eq!(s.shape("Q(1)+Q(2)").points, [[3.0, 5.0, 0.0]]);
    assert_eq!(s.shape("2Q(1)").points, [[2.0, 2.0, 0.0]]);
}
