//! 式では解けない方程式の実数解の個数と、「ただ 1 つ」の文。期待値は増減表から

#[path = "common/view.rs"]
mod view;
use view::Sheet;

/// (方程式と条件, 個数)
const COUNTS: &[(&str, usize)] = &[
    ("e^(x)=x+2", 2),
    // 接する
    ("e^(x)=x+1", 1),
    ("e^(x)=x", 0),
    ("e^(x)=3x", 2),
    ("cos(x)=x", 1),
    ("cos(x)=x/5", 3),
    ("sin(x)=x", 1),
    ("sin(x)=x/2", 3),
    ("ln(x)=x-2", 2),
    ("ln(x)=x-1", 1),
    ("x e^(-x)=1/10", 2),
    ("x e^(-x)=1/2", 0),
    ("x^2=2^x", 3),
    ("x^5+x=1", 1),
    // 条件で減るもの
    ("e^(x)=x+2, x>0", 1),
    ("e^(x)=x+2, x>2", 0),
    ("x cos(x)=1, 0<=x, x<=10", 2),
    ("sin(x)=x/2, x>=0", 2),
    ("sin(x)=x/2, x>0", 1),
];

#[test]
fn counts_right() {
    for (cond, n) in COUNTS {
        for (m, truth) in [(*n, true), (n + 1, false)] {
            let row = format!("{{count}} (⦃x∣(x∈ℝ)∧({cond})⦄)={m}");
            let kind = Sheet::new(&[&row]).set("line", true).kind(0);
            assert!(kind.contains(if truth { "成り立つ（真）" } else { "成り立たない（偽）" }), "{row}\n  {kind}");
        }
        let row = format!("@unique(x) ({})", cond.replace(", ", "∧"));
        let kind = Sheet::new(&[&row]).set("line", true).kind(0);
        assert!(kind.contains(if *n == 1 { "成り立つ（真）" } else { "成り立たない（偽）" }), "{row}\n  {kind}");
    }
}

#[test]
fn one_point_of_the_plane() {
    for (row, truth) in [
        ("@unique((x,y)∈[-∞,∞]×[-∞,∞]) (x+y=3∧x-y=1)", true),
        ("@unique((x,y)∈[-∞,∞]×[-∞,∞]) (x+y=3∧2x+2y=6)", false),
        ("@unique((x,y)∈[-∞,∞]×[-∞,∞]) (x+y=3∧2x+2y=5)", false),
        ("@unique((x,y)∈[-∞,∞]×[-∞,∞]) x^2+y^2=0", true),
        ("@unique((x,y)∈[-∞,∞]×[-∞,∞]) x^2+y^2=1", false),
    ] {
        let kind = Sheet::new(&[row]).set("line", true).kind(0);
        assert!(kind.contains(if truth { "成り立つ（真）" } else { "成り立たない（偽）" }), "{row}\n  {kind}");
    }
}

/// 仮定の方程式の解だけで決まる「ならば」の文
#[test]
fn what_follows_from_an_equation() {
    for (row, truth) in [
        ("@forall(x) (e^(x)=x+1⇒x=0)", true),
        ("@forall(x) (e^(x)=x+2⇒x>0)", false),
        ("@forall(x) (e^(x)=x+2⇒abs(x)<2)", true),
        ("@forall(x) (e^(x)=x+2⇒(x<-1∨x>1))", true),
        ("@forall(x) (cos(x)=x⇒x<3/4)", true),
        ("@forall(x) (cos(x)=x⇒x<7/10)", false),
        // 仮定を満たす x が無い
        ("@forall(x) (e^(x)=x⇒x=5)", true),
        ("@forall(x∈[0,∞)) (e^(x)=x+2⇒x>1)", true),
        ("@forall(x) (sin(x)=x⇒x=0)", true),
        ("@forall(x) (sin(x)=x⇒x≠0)", false),
    ] {
        let kind = Sheet::new(&[row]).set("line", true).kind(0);
        assert!(kind.contains(if truth { "成り立つ（真）" } else { "成り立たない（偽）" }), "{row}\n  {kind}");
    }
}

/// 分けて調べた文でも、反例を言う
#[test]
fn a_false_one_shows_where() {
    let kind = Sheet::new(&["@forall(x) @unique(y) x*y=1"]).set("line", true).kind(0);
    assert!(kind.contains("反例: x = 0"), "{kind}");
}
