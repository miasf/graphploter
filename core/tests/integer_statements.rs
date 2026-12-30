//! 整数の 1 次式・合同式だけの文（`judge/presburger.rs`）。真と偽の対で。答えは手計算（割り算の定理・ベズーの等式・硬貨の問題）

#[path = "common/view.rs"]
mod view;
use view::Sheet;

fn kind(row: &str) -> String {
    Sheet::new(&[row]).set("line", true).kind(0)
}

#[test]
fn quantifiers_over_the_integers() {
    for (row, truth) in [
        // 割り算の定理
        ("@forall(n∈ℤ) @exists(q∈ℤ) @exists(r∈⦃0,1,2⦄) n=3q+r", true),
        ("@forall(n∈ℤ) @exists(q∈ℤ) @exists(r∈⦃0,1⦄) n=3q+r", false),
        ("@forall(n∈ℕ) @unique(q∈ℤ) @unique(r∈⦃0,1,2⦄) n=3q+r", true),
        ("@forall(n∈ℕ) @unique(q∈ℤ) @unique(r∈⦃0,1,2,3⦄) n=3q+r", false),
        ("@forall(n∈ℕ) @exists(q∈ℤ) (n=2q∨n=2q+1)", true),
        ("@forall(n∈ℕ) @exists(q∈ℤ) (n=4q∨n=2q+1)", false),
        // 硬貨の問題: 3 と 5 で払えない最大は 7
        ("@forall(n∈ℕ) (n>=8⇒@exists(a∈ℤ) @exists(b∈ℤ) (a>=0∧b>=0∧n=3a+5b))", true),
        ("@forall(n∈ℕ) (n>=7⇒@exists(a∈ℤ) @exists(b∈ℤ) (a>=0∧b>=0∧n=3a+5b))", false),
        // 最大公約数が 1 なら、どの整数も作れる
        ("@forall(m∈ℤ) @exists(a∈ℤ) @exists(b∈ℤ) @exists(c∈ℤ) m=6a+10b+15c", true),
        ("@forall(m∈ℤ) @exists(a∈ℤ) @exists(b∈ℤ) m=6a+10b", false),
        // 床と天井
        ("@forall(n∈ℤ) floor(n/2)+ceil(n/2)=n", true),
        ("@forall(n∈ℤ) floor(n/2)+floor(n/3)<=n", false),
        ("@forall(n∈ℤ) @exists(m∈ℤ) (m=abs(n)∧(m=n∨m=-n))", true),
        ("@forall(a∈ℤ) @forall(b∈ℤ) (a<b⇒@exists(c∈ℤ) (a<c∧c<b))", false),
    ] {
        let k = kind(row);
        assert!(k.starts_with(if truth { "成り立つ（真）" } else { "成り立たない（偽）" }), "{row}: {k}");
    }
    let k = kind("@forall(n∈ℕ) (n>=7⇒@exists(a∈ℤ) @exists(b∈ℤ) (a>=0∧b>=0∧n=3a+5b))");
    assert!(k.contains("反例: n = 7"), "{k}");
}

/// スライダーの整数が係数に入る文。整数でない値なら、この道は使わない
#[test]
fn a_whole_slider_may_be_a_coefficient() {
    let at = |a: f64| Sheet::new(&["@forall(m∈ℤ) @exists(x∈ℤ) @exists(y∈ℤ) m=a x+15y"]).param("a", a).set("line", true).read(0).map_or_else(|e| e, |l| l.kind);
    assert!(at(4.0).starts_with("成り立つ（真）"), "{}", at(4.0));
    assert!(at(6.0).starts_with("成り立たない（偽）"), "{}", at(6.0));
    assert!(!at(2.5).starts_with("成り立つ（真）") || !at(2.5).contains("合同式"), "{}", at(2.5));
}
