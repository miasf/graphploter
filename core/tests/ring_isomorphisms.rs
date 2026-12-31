//! 環の同型の文と、剰余環の元の数（`core/src/rings/isomorphism.rs`）。真と偽を対で確かめる。

#[path = "common/view.rs"]
mod view;

use view::Sheet;

const TRUE: &str = "成り立つ（真）";
const FALSE: &str = "成り立たない（偽）";

fn kind(rows: &[&str]) -> String {
    Sheet::new(rows).set("line", true).kind(rows.len() - 1)
}

fn told(row: &str, want: &str) {
    let kind = kind(&[row]);
    assert!(kind.starts_with(want), "{row}: {kind}");
}

#[test]
fn quotients_of_gaussian_integers() {
    for (row, want) in [
        ("ℤ @gauss(i) /(2+i)≅ {vec_F}_5", TRUE),
        ("ℤ @gauss(i) /(2+i)≅ℤ/5ℤ", TRUE),
        ("ℤ @gauss(i) /(5)≅ {vec_F}_5× {vec_F}_5", TRUE),
        ("ℤ @gauss(i) /(5)≅ℤ/25ℤ", FALSE),
        ("ℤ @gauss(i) /(3+4i)≅ℤ/25ℤ", TRUE),
        ("ℤ @gauss(i) /(3)≅ {vec_F}_9", TRUE),
        ("ℤ @gauss(i) /(3)≅ {vec_F}_3× {vec_F}_3", FALSE),
        ("ℤ @gauss(i) /(2)≅ {vec_F}_2 @gauss(x) /(x^(2))", TRUE),
        ("ℤ @gauss(i) /(2)≅ℤ/4ℤ", FALSE),
        ("ℤ @gauss(sqrt(-5)) /(2,1+sqrt(-5))≅ {vec_F}_2", TRUE),
        ("ℤ @gauss(sqrt(-5)) /(3)≅ {vec_F}_3× {vec_F}_3", TRUE),
        ("ℤ @gauss(sqrt(-5)) /(3)≅ {vec_F}_9", FALSE),
    ] {
        told(row, want);
    }
}

#[test]
fn quotients_of_polynomial_rings() {
    for (row, want) in [
        ("ℝ @gauss(x) /(x^(2)+1)≅ℂ", TRUE),
        ("ℝ @gauss(x) /(x^(2)-1)≅ℂ", FALSE),
        ("ℝ @gauss(x) /(x^(2)-1)≅ℝ×ℝ", TRUE),
        ("ℝ @gauss(x) /(x^(2))≅ℝ×ℝ", FALSE),
        ("ℝ @gauss(x) /(x^(3)-3x+1)≅ℝ^(3)", TRUE),
        ("ℝ @gauss(x) /(x^(3)-3x+3)≅ℝ^(3)", FALSE),
        ("ℝ @gauss(x) /(x^(3)-3x+3)≅ℝ×ℂ", TRUE),
        ("ℂ @gauss(x) /(x^(2)+1)≅ℂ×ℂ", TRUE),
        ("ℚ @gauss(x) /(x^(2)-8)≅ℚ( sqrt(2))", TRUE),
        ("ℚ @gauss(x) /(x^(2)-3)≅ℚ( sqrt(2))", FALSE),
        ("ℤ @gauss(x) /(x^(2)+1)≅ℤ @gauss(i)", TRUE),
        ("ℤ @gauss(x) /(x^(2)+2x+2)≅ℤ @gauss(i)", TRUE),
        ("ℤ @gauss(x) /(x^(2)-2)≅ℤ @gauss(sqrt(3))", FALSE),
        ("ℤ @gauss(x) /(3,x^(2)+1)≅ {vec_F}_9", TRUE),
        ("ℤ @gauss(x) /(5,x^(2)+1)≅ {vec_F}_25", FALSE),
        ("{vec_F}_2 @gauss(x) /(x^(3)+x+1)≅ {vec_F}_2 @gauss(x) /(x^(3)+x^(2)+1)", TRUE),
        ("{vec_F}_2 @gauss(x) /(x^(2)+1)≅ {vec_F}_4", FALSE),
        ("{vec_F}_4≅ℤ/4ℤ", FALSE),
        ("{vec_F}_4≇ℤ/4ℤ", TRUE),
        ("ℚ @gauss(x) /(x^(3)-2)≅ℚ @gauss(x) /(x^(3)-3)", "真偽は決められません"),
    ] {
        told(row, want);
    }
}

#[test]
fn numbers_of_elements_and_named_rings() {
    for (row, want) in [
        ("abs(ℤ @gauss(i) /(2+i))=5", TRUE),
        ("abs(ℤ @gauss(i) /(2+i))=3", FALSE),
        ("abs(ℤ @gauss(i) /(a+bi))=a^(2)+b^(2)", TRUE),
        ("abs(ℤ @gauss(i) /(a+bi))=a^(2)-b^(2)", FALSE),
        ("abs( {vec_F}_9)=9", TRUE),
        ("ℤ @gauss(i) /(3)", "ℤ[i]/(3)（元 9 個の体"),
        ("ℤ @gauss(i) /(5)", "ℤ[i]/(5)（元 25 個の環"),
        ("{vec_F}_8", "𝔽₈（元 8 個の体"),
        // 群の同型の行は、今までの道のまま
        ("ℤ/6ℤ≅ℤ/2ℤ×ℤ/3ℤ", TRUE),
        ("ℤ/4ℤ≅ℤ/2ℤ×ℤ/2ℤ", FALSE),
    ] {
        told(row, want);
    }
    assert!(!kind(&["ℤ/6ℤ≅ℤ/2ℤ×ℤ/3ℤ"]).contains("環として"));
    let named = ["R=ℤ @gauss(i) /(2+i)", "R≅ {vec_F}_5"];
    assert!(kind(&named).starts_with(TRUE), "{}", kind(&named));
    let named = ["R=ℤ @gauss(i) /(2+i)", "R≅ {vec_F}_7"];
    assert!(kind(&named).starts_with(FALSE), "{}", kind(&named));
}
