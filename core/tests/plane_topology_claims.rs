//! 平面・空間の集合の閉包・内部・境界についての主張と、端の値が取られない像の所属。どれも真と偽を対で見る。答えは手計算。
//! 式は計算エンジンの文（新しく打った行の `line=true` と、保存した行の両方）
#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

/// 定義の行の後の主張が、真か偽か
#[track_caller]
fn check(rows: &[&str], claim: &str, truth: bool) {
    for start in [Sets::new(), Sets::new().set("line=true")] {
        let s = rows.iter().fold(start, |s, r| s.def(r));
        let k = s.shape(claim).kind;
        let want = if truth { "成り立つ（真）" } else { "成り立たない（偽）" };
        assert!(k.starts_with(want), "{rows:?} {claim}: {k}");
    }
}

const OPEN_DISC: &str = "A=⦃(x,y)∣x^(2)+y^(2)<1⦄";
const DISC: &str = "A=⦃(x,y)∣x^(2)+y^(2)≤1⦄";
const CIRCLE: &str = "A=⦃(x,y)∣x^(2)+y^(2)=1⦄";

#[test]
fn an_overline_on_the_left_is_not_a_definition() {
    // 行 conj(A)=A が、関数 conj の定義と読まれて、いつでも真になっていた
    check(&[OPEN_DISC], "conj(A)=A", false);
    check(&[DISC], "conj(A)=A", true);
    check(&[OPEN_DISC], "conj(A)=∅", false);
    check(&["A=⦃(x,y)∣0<x<1,0<y<1⦄"], "conj(A)=[0,1]×[0,1)", false);
    check(&["A=⦃(x,y)∣0<x<1,0<y<1⦄"], "conj(A)=[0,1]×[0,1]", true);
}

#[test]
fn boundary_is_closure_without_interior() {
    for a in [OPEN_DISC, DISC, CIRCLE] {
        check(&[a], "∂A=conj(A)∖@interior(A)", true);
    }
    check(&[OPEN_DISC], "∂A=conj(A)", false);
    check(&[OPEN_DISC], "∂A⊆A", false);
    check(&[DISC], "∂A⊆A", true);
    check(&[OPEN_DISC], "@interior(A)=A", true);
    check(&[DISC], "@interior(A)=A", false);
    // 角のある境目
    check(&["A=⦃(x,y)∣abs(x)+abs(y)<1⦄"], "conj(A)=⦃(x,y)∣abs(x)+abs(y)≤1⦄", true);
}

#[test]
fn closures_of_unions_and_intersections() {
    let halves = ["A=⦃(x,y)∣x<0⦄", "B=⦃(x,y)∣x>0⦄"];
    check(&halves, "@cl(A∪B)=conj(A)∪conj(B)", true);
    // 左は空、右は直線 x = 0
    check(&halves, "@cl(A∩B)=conj(A)∩conj(B)", false);
    check(&["A=⦃(x,y)∣x≤0⦄", "B=⦃(x,y)∣x≥0⦄"], "@interior(A∪B)=@interior(A)∪@interior(B)", false);
}

#[test]
fn a_bound_that_is_not_reached_is_not_a_member() {
    check(&["S=⦃tanh t∣t∈ℝ⦄"], "1∈S", false);
    check(&["S=⦃tanh t∣t∈ℝ⦄"], "0.5∈S", true);
    check(&["S=⦃arctan t∣t∈ℝ⦄"], "pi/2∈S", false);
    check(&["S=⦃arctan t∣t∈ℝ⦄"], "1.5∈S", true);
    check(&["S=⦃e^(-t)∣t∈ℝ⦄"], "0∈S", false);
    check(&["S=⦃cos t∣t∈ℝ⦄"], "1∈S", true);
}

#[test]
fn elements_that_round_to_the_same_decimal_stay_apart() {
    check(&[], "⦃1,1+10^(-20)⦄=⦃1⦄", false);
    check(&[], "⦃1,1+10^(-20)⦄⊆⦃1⦄", false);
    check(&[], "⦃1⦄⊆⦃1,1+10^(-20)⦄", true);
    check(&[], "⦃1,3-2⦄=⦃1⦄", true);
}

#[test]
fn a_letter_without_a_value_is_asked_for() {
    // a も自由に動くと読んで「真」と答えていた
    let e = Sets::new().def("S=⦃a n∣n∈ℤ⦄").error("1∈S");
    assert!(e.contains("変数 'a'"), "{e}");
}
