//! 1 変数の不等式（テイラーの剰余の評価など、端や途中で両辺が接するもの）を、真と偽の対で確かめる
#[path = "common/view.rs"]
mod view;

use view::Sheet;

fn kind(row: &str) -> String {
    Sheet::new(&[row]).set("line", true).read(0).map(|l| l.kind).unwrap_or_else(|e| format!("誤り: {e}"))
}

fn check(yes: &[&str], no: &[&str]) {
    for row in yes {
        let k = kind(row);
        assert!(k.starts_with("成り立つ（真）"), "{row}: {k}");
    }
    for row in no {
        let k = kind(row);
        assert!(k.starts_with("成り立たない（偽）"), "{row}: {k}");
    }
}

#[test]
fn remainders_of_series() {
    check(
        &[
            "@forall(x∈[0,∞)) x-(x^(3))/6<=sin(x)",
            "@forall(x∈ℝ) abs(sin(x)-x)<=(abs(x)^(3))/6",
            "@forall(t∈ℝ) abs(cos(t)-1+(t^(2))/2)<=(t^(4))/24",
            "@forall(x∈(0,∞)) x-(x^(2))/2<ln(1+x)",
        ],
        &[
            "@forall(x∈[0,∞)) x-(x^(3))/7<=sin(x)",
            "@forall(x∈ℝ) abs(sin(x)-x)<=(abs(x)^(3))/7",
            "@forall(t∈ℝ) abs(cos(t)-1+(t^(2))/2)<=(t^(4))/25",
            "@forall(x∈(0,∞)) x-(x^(2))/3<ln(1+x)",
        ],
    );
}

/// 途中の 1 点で接するとき、≤ は真で < は偽。端で接するとき、端が範囲に入るかで < の答えが変わる
#[test]
fn touching_points() {
    check(
        &["@forall(x∈ℝ) abs(x)*e^(-abs(x))<=1/e", "@forall(x∈ℝ) x^(2)*e^(-x^(2))<=1/e", "@forall(x∈(0,∞)) atan(x)<x", "@forall(x∈(0,∞)) sin(x)<x"],
        &["@forall(x∈ℝ) abs(x)*e^(-abs(x))<1/e", "@forall(x∈ℝ) x^(2)*e^(-x^(2))<=1/3", "@forall(x∈[0,∞)) atan(x)<x", "@forall(x∈[0,∞)) sin(x)<x"],
    );
}

/// 切れ目や飛びのある式では、零点が無くても真と言わない
#[test]
fn jumps_are_not_missed() {
    for row in ["@forall(x∈(-1,1)) 1/x+5>0", "@forall(x∈(0,3)) tan(x)>-1", "@forall(x∈(-2,2)) floor(x)+1/2>0"] {
        assert!(!kind(row).starts_with("成り立つ（真）"), "{row}: {}", kind(row));
    }
}
