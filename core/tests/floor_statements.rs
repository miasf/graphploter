//! 実数の変数・整数の変数・床が混ざった 1 次の文と、「ある T で、どの x でも等しい」文を、真と偽の対で確かめる
#[path = "common/view.rs"]
mod view;

use view::Sheet;

fn kind(rows: &str) -> String {
    let rows: Vec<&str> = rows.split(";;").collect();
    Sheet::new(&rows).set("line", true).read(rows.len() - 1).map(|l| l.kind).unwrap_or_else(|e| format!("誤り: {e}"))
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
fn identities_with_floors() {
    check(
        &[
            "@forall(x∈ℝ) floor(x+1)=floor(x)+1",
            "@forall(x∈ℝ) floor(2x)=floor(x)+floor(x+1/2)",
            "@forall(t∈ℝ) floor(3t)=floor(t)+floor(t+1/3)+floor(t+2/3)",
            "@forall(x∈ℝ) floor((floor(x))/3)=floor(x/3)",
            "@forall(x∈ℝ) @forall(y∈ℝ) floor(x)+floor(y)<=floor(x+y)",
            "@forall(x∈ℝ) @forall(n∈ℤ) floor(x+n)=floor(x)+n",
            "@forall(x∈ℝ) ceil(x)-floor(x)<=1",
        ],
        &[
            "@forall(x∈ℝ) floor(x+1/2)=floor(x)",
            "@forall(x∈ℝ) floor(2x)=floor(x)+floor(x+1/3)",
            "@forall(x∈ℝ) floor((floor(x))/3)=floor((x+1)/3)",
            "@forall(x∈ℝ) @forall(y∈ℝ) floor(x)+floor(y)>=floor(x+y)",
            "@forall(x∈ℝ) ceil(x)=floor(x)+1",
        ],
    );
}

/// 床の定義と性質を、整数の変数で書いた文
#[test]
fn floors_by_their_definition() {
    check(
        &[
            "@forall(x∈ℝ) @exists(n∈ℤ) (n<=x ∧ x<n+1)",
            "@forall(x∈ℝ) @forall(n∈ℤ) (n<=x ⇔ n<=floor(x))",
            "@exists(x∈ℝ) (x-floor(x)=1/2 ∧ floor(2x)=7)",
        ],
        &[
            "@forall(x∈ℝ) @exists(n∈ℤ) (n<=x ∧ x<n+1/2)",
            "@forall(x∈ℝ) @forall(n∈ℤ) (n<x ⇔ n<floor(x))",
            "@exists(x∈ℝ) (x-floor(x)=1/2 ∧ floor(2x)=8)",
            // 有理数の範囲と実数の範囲は、混ぜると答えが違う
            "@forall(x∈ℝ) @exists(q∈ℚ) x=q",
        ],
    );
}

#[test]
fn one_value_for_every_point() {
    check(
        &[
            "@exists(T∈(0,∞)) @forall(x∈ℝ) cos(3x+T)=cos(3x)",
            "@exists(c∈ℝ) @forall(x∈ℝ) sin(x+c)=cos(x)",
            "@exists(b∈ℝ) @forall(x∈ℝ) e^(x+b)=2e^(x)",
            "@exists(T∈(0,∞)) @forall(x∈ℝ) (x+T)-floor(x+T)=x-floor(x)",
        ],
        &[
            "f(x)=x+sin(x);;@exists(T∈(0,∞)) @forall(x∈ℝ) f(x+T)=f(x)",
            "@exists(T∈(0,2)) @forall(x∈ℝ) cos(x+T)=cos(x)",
            "@exists(T∈(0,∞)) @forall(x∈ℝ) sin(x+T)=-2sin(x)",
            "@exists(a∈(0,∞)) @forall(x∈ℝ) cosh(x+a)=cosh(x)",
        ],
    );
    assert!(kind("@exists(b∈ℝ) @forall(x∈ℝ) e^(x+b)=2e^(x)").contains("b = ln 2"));
}

/// 範囲の端だけが解の方程式: 端が範囲に入るかどうかで答えが変わる
#[test]
fn a_root_at_the_end_only() {
    check(&["@exists(t∈[0,2)) cos(t)=1", "@exists(t∈[0,∞)) t+sin(t)=0"], &["@exists(t∈(0,2)) cos(t)=1", "@exists(t∈(0,∞)) t+sin(t)=0"]);
}
