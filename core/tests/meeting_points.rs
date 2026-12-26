//! 動かすと消えたり重なったりする所の答え: 交わりの点の個数・空かどうか・空の領域の積分・ちょうど 0 になる和。
//! どれも、境目の前・ちょうど・後ろの 3 つで調べ、正しい主張と間違った主張を対にする

#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

fn sheet(a: f64) -> Sets {
    Sets::new()
        .slider("a", a)
        .def("A= ⦃(x,y)∣x^(2) +y^(2) =1,(x-a)^(2) +y^(2) =1⦄")
        .def("P= ⦃(x,y,z)∣x^(2) +y^(2) +z^(2) =1, z=a⦄")
        .def("K= ⦃(x,y)∣y=x^(3) -3x, y=a⦄")
        .def("E= ⦃(x,y)∣x^(2) +4y^(2) =4, 4x^(2) +y^(2) =4⦄")
        .def("L= ⦃(x,y)∣x(y-1)=0, x(x-1)=0⦄")
        .def("R= ⦃(x,y,z)∣x^(2) =1,y^(2) =1,z^(2) =a⦄")
        .def("N= ⦃(x,y)∣(x^(2) +y^(2) -1)^(2) =a-1⦄")
        .def("D= ⦃(x,y)∣a^(2) <=x^(2) +y^(2) <=1⦄")
        .def("f(x)=sqrt(x-a)+sqrt(a-x)")
}

fn says(a: f64, row: &str, want: bool) {
    let got = sheet(a).read(row).unwrap_or_else(|e| panic!("a = {a}: {row}: {e}"));
    let right = if want { got.starts_with("成り立つ（真）") } else { got.starts_with("成り立たない（偽）") };
    assert!(right, "a = {a}: {row} は {want} のはず: {got}");
}

/// 個数 n。1 つ違いの数では偽
fn count(a: f64, name: &str, n: usize) {
    says(a, &format!("{{count}} ({name}) ={n}"), true);
    says(a, &format!("{{count}} ({name}) ={}", n + 1), false);
}

#[test]
fn two_circles_meet_touch_and_part() {
    count(0.5, "A", 2);
    count(2.0, "A", 1);
    count(3.0, "A", 0);
    // 重なった円は、点が無限にある
    says(0.0, "{count} (A) =2", false);
    says(0.0, "{count} (A) =∞", true);
}

#[test]
fn a_plane_leaves_the_sphere() {
    says(0.5, "{count} (P) =1", false);
    count(1.0, "P", 1);
    count(1.1, "P", 0);
}

/// 同じ高さに並ぶ点・同じ横の位置に並ぶ点・無理数の点も、落とさない
#[test]
fn points_in_line_are_all_counted() {
    count(0.0, "K", 3);
    count(2.0, "K", 2);
    count(3.0, "K", 1);
    count(1.0, "E", 4);
    count(2.0, "R", 8);
    count(0.0, "R", 4);
    count(-1.0, "R", 0);
    says(1.0, "{count} (L) =1", false);
}

#[test]
fn a_square_below_zero_is_nowhere() {
    for (a, empty) in [(0.9, true), (2.0, false)] {
        says(a, "N=∅", empty);
        says(a, "N≠∅", !empty);
    }
    says(0.9, "{count} (N) =0", true);
    says(1.0, "⦃(x,y)∣(x-y)^(2) +y^(4) =-1⦄=∅", true);
    says(1.0, "⦃(x,y)∣(x-y)^(2) +y^(4) =1⦄=∅", false);
    says(1.0, "⦃(x,y)∣(x-y)^(2) +y^(4) =0⦄=∅", false);
}

/// 輪の穴が広がって領域が消える
#[test]
fn an_integral_over_nothing_is_zero() {
    for (a, zero) in [(0.5, false), (1.0, true), (1.2, true)] {
        says(a, "@intset((x,y),(x,y)∈D)(1)=0", zero);
        says(a, "@intset((x,y),(x,y)∈D)(1)=1", false);
    }
    // 遠くにあるだけの領域を、空と言わない
    let far = sheet(1.0).read("@intset((x,y),(x-10^(9))^(2) +y^(2) <=1)(1)=0");
    assert!(!far.as_ref().is_ok_and(|t| t.starts_with("成り立つ")), "{far:?}");
}

/// √(x−a)+√(a−x) は x = a の 1 点だけ。どちらの項もちょうど 0
#[test]
fn a_sum_that_is_exactly_zero() {
    for a in [2.0, 0.3, -7.0] {
        says(a, "f(a)=0", true);
        says(a, "f(a)=1", false);
        says(a, "f(a)>0", false);
        says(a, "sqrt(a-a)=0", true);
    }
    // f64 では消える差を、0 と言わない
    for row in ["sqrt(a+10^(-20)-a)=0", "sqrt(a+10^(-20)-a)>0"] {
        let t = sheet(2.0).read(row).unwrap();
        assert!(!t.starts_with("成り立たない") || row.ends_with("=0"), "{row}: {t}");
        assert!(!t.starts_with("成り立つ") || row.ends_with(">0"), "{row}: {t}");
    }
}
