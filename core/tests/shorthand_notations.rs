//! 教科書の略した書き方: 射影 π₁(A)・集合の演算の中の S¹ と D²・引数を略した積分・D_x f・A^t など。
//! 真と偽・値を手計算で。式は計算エンジンの文
#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

fn list(rows: &[&str]) -> Sets {
    rows.iter().fold(Sets::new().set("line=true"), |s, r| s.def(r))
}

#[track_caller]
fn check(rows: &[&str], claim: &str, truth: bool) {
    let k = list(rows).shape(claim).kind;
    let want = if truth { "成り立つ（真）" } else { "成り立たない（偽）" };
    assert!(k.starts_with(want), "{rows:?} {claim}: {k}");
}

/// 左の略した式と、書き下した式が等しい（`wrong` とは違う）
#[track_caller]
fn equal(rows: &[&str], short: &str, value: &str, wrong: &str) {
    check(rows, &format!("{short}={value}"), true);
    check(rows, &format!("{short}={wrong}"), false);
}

#[test]
fn projections_of_sets() {
    let disc = "A=⦃(x,y)∣x^(2)+y^(2)<1⦄";
    check(&[disc], "{pi}_1(A)=(-1,1)", true);
    check(&[disc], "{pi}_1(A)=[-1,1]", false);
    check(&[disc], "0.5∈{pr}_1(A)", true);
    check(&[disc], "1∈{pr}_1(A)", false);
    // π[A ∩ B] ⊆ π[A] ∩ π[B] で、等しいとは限らない
    let points = ["A=(⦃(0,0)⦄)", "B=(⦃(0,1)⦄)"];
    check(&points, "{pi}_(x) @gauss(A∩B)⊆{pi}_(x) @gauss(A)∩{pi}_(x) @gauss(B)", true);
    check(&points, "{pi}_(x) @gauss(A∩B)={pi}_(x) @gauss(A)∩{pi}_(x) @gauss(B)", false);
    check(&points, "{pi}_(x) @gauss(A∪B)={pi}_(x) @gauss(A)∪{pi}_(x) @gauss(B)", true);
    // 自分で決めた π_1 は、そのまま
    assert!(list(&["{pi}_1(x)=x+5"]).read("{pi}_1(2)").is_ok());
}

#[test]
fn circles_and_discs_in_set_operations() {
    check(&[], "S^(1)∖⦃(1,0)⦄⊆S^(1)", true);
    check(&[], "S^(1)⊆S^(1)∖⦃(1,0)⦄", false);
    check(&[], "(0,1)∈S^(1)∖⦃(1,0)⦄", true);
    check(&[], "(1,0)∈S^(1)∖⦃(1,0)⦄", false);
    check(&[], "(1,0,1/2)∈S^(1)×[0,1]", true);
    check(&[], "(1,0,2)∈S^(1)×[0,1]", false);
    // {0} の 0 は原点
    check(&[], "(1/2,0)∈D^(2)∖⦃0⦄", true);
    check(&[], "(0,0)∈D^(2)∖⦃0⦄", false);
    check(&[], "S^(1)⊆D^(2)", true);
    check(&[], "D^(2)⊆S^(1)", false);
    // トーラスの図の行と、自分で決めた S は、そのまま
    assert!(list(&[]).shape("S^(1)×S^(1)").kind.contains("トーラス"));
}

#[test]
fn contradictory_equations_are_the_empty_set() {
    for r in ["⦃(0,0)⦄∩⦃(0,1)⦄", "⦃(x,y)∣x=0⦄∩⦃(x,y)∣x=1⦄"] {
        let k = list(&[]).shape(r).kind;
        assert!(k.contains("空集合"), "{r}: {k}");
    }
    // 矛盾しない枝は残る
    let s = list(&["R=⦃(x,y)∣x=0⦄", "S=⦃(x,y)∣x=1⦄"]);
    assert!(s.shape("R∩S").kind.contains("空集合"));
    let k = s.shape("R∪S");
    assert!(!k.kind.contains("空集合") && k.solid > 0.0, "{k:?}");
}

#[test]
fn integrals_without_arguments() {
    let f = ["f(x)=x^(2)", "g(x)=x"];
    equal(&f, "@int(x,0,1)(f)", "1/3", "1/2");
    equal(&f, "@int(x,0,1)(fg)", "1/4", "1/3");
    equal(&f, "@int(x,0,1)((f+g))", "5/6", "2/3");
    equal(&f, "@int(x,0,1)(f^(2))", "1/5", "1/3");
    equal(&f, "@int(t,0,1)(f)", "1/3", "1/4");
    equal(&["f(x,y)=x y"], "@int(y,0,2)(@int(x,0,1)(f))", "1", "2");
}

#[test]
fn letters_that_stand_for_operations() {
    equal(&["f(x)=x^3"], "D_(x)f(2)", "12", "8");
    equal(&["f(x)=x^3"], "D_(x)^(2)f(1)", "6", "3");
    equal(&["A=⟦1,2;3,4⟧"], "A^(t)", "⟦1,3;2,4⟧", "⟦1,2;3,4⟧");
    // 期待値は、値の行で
    let k = list(&["X∼B(10,0.3)"]).shape("E[X]").kind;
    assert!(k.starts_with("値 3（正確）"), "{k}");
    equal(&[], "{frac} (2.75)", "3/4", "1/4");
    equal(&[], "{frak_I} (1+2i)", "2", "1");
}
