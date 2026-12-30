//! 「ただ 1 つある」の文: 幅が 1 の範囲の整数と、$y^3=x$ の解。真と偽を対で

#[path = "common/view.rs"]
mod view;
use view::Sheet;

#[test]
fn one_and_only_one() {
    for (row, truth) in [
        ("@forall(x) @unique(n∈ℤ) n<=x<n+1", true),
        ("@forall(x) @unique(n∈ℤ) x-1<n<=x", true),
        ("@forall(x) @unique(m∈ℤ) (m-1<x∧x<=m)", true),
        ("@forall(x) @exists(n∈ℤ) n<=x<n+1", true),
        ("@forall(x) @exists(n∈ℤ) (x<=n∧n<=x+1)", true),
        ("@forall(x) @unique(n∈ℤ) n<=x<=n+1", false),
        ("@forall(x) @unique(n∈ℤ) n<=x<n+2", false),
        ("@forall(x) @exists(n∈ℤ) n<x<n+1", false),
        ("@forall(x) @unique(y) y^3=x", true),
        ("@forall(x) @unique(y) y^3+y=x", true),
        ("@forall(x) @unique(y) y^2=x", false),
        ("@forall(x) @unique(y) y^3-y=x", false),
        ("@forall(x∈[0,∞)) @unique(y∈[0,∞)) y^2=x", true),
        ("@forall(x∈[0,∞)) @unique(y) y^2=x", false),
    ] {
        let kind = Sheet::new(&[row]).set("line", true).kind(0);
        assert!(kind.contains(if truth { "成り立つ（真）" } else { "成り立たない（偽）" }), "{row}\n  {kind}");
    }
}

#[test]
fn eliminating_a_letter_keeps_its_range() {
    for (row, truth) in [
        ("@forall(x) @forall(y) (x=y^2⇒x>=0)", true),
        ("@forall(x) @forall(y) (x=y^2⇒x>0)", false),
        // x は [1, ∞) だけなので y = 0 は数えない
        ("@forall(x∈[1,∞)) @forall(y) (x=y^2⇒y≠0)", true),
        ("@forall(x∈[0,∞)) @forall(y) (x=y^2⇒y≠0)", false),
    ] {
        let kind = Sheet::new(&[row]).set("line", true).kind(0);
        assert!(kind.contains(if truth { "成り立つ（真）" } else { "成り立たない（偽）" }), "{row}\n  {kind}");
    }
}
