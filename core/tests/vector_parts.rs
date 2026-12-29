//! 太字・矢印のベクトル $\vec a=(1,2,3)$ の、細字で書いた成分 $a_1$・$a_i$。真と偽を対で

#[path = "common/view.rs"]
mod view;
use view::Sheet;

fn kind(rows: &[&str]) -> String {
    Sheet::new(rows).set("line", true).read(rows.len() - 1).map(|l| l.kind).unwrap_or_else(|e| e)
}

#[test]
fn thin_letters_are_the_parts_of_a_bold_vector() {
    let vectors = ["{vec_a}=(1,2,3)", "{vec_u}=(2,0,1)", "{vec_b}=(3,4)"];
    for (row, truth) in [
        ("a_2=2", true),
        ("a_2=3", false),
        ("{vec_a}_2=2", true),
        ("{vec_a}_(3)=2", false),
        ("abs({vec_a})^2=a_1^2+a_2^2+a_3^2", true),
        ("abs({vec_a})^2=a_1^2+a_2^2", false),
        ("{vec_a}·{vec_u}=a_1u_1+a_2u_2+a_3u_3", true),
        ("{vec_a}·{vec_u}=@sum(i,1,3) a_(i)u_(i)", true),
        ("{vec_a}·{vec_u}=@sum(i,1,2) a_(i)u_(i)", false),
        ("abs({vec_b})=sqrt(b_1^2+b_2^2)", true),
    ] {
        let rows = [vectors[0], vectors[1], vectors[2], row];
        let want = if truth { "成り立つ（真）" } else { "成り立たない（偽）" };
        assert!(kind(&rows).starts_with(want), "{row} → {}", kind(&rows));
    }
}

#[test]
fn the_largest_part_of_any_vector() {
    for (row, truth) in [
        ("@forall(x∈ℝ^(4)) @max(i∈ℤ∩[1,4]) abs(x_(i)) ≤ abs(x)", true),
        ("@forall(x∈ℝ^(3)) @max(i∈ℤ∩[1,3]) abs(x_(i)) ≥ abs(x)", false),
        ("@forall(x∈ℝ^(3)) @min(i∈ℤ∩[1,3]) abs(x_(i)) ≤ abs(x)", true),
    ] {
        let want = if truth { "成り立つ（真）" } else { "成り立たない（偽）" };
        assert!(kind(&[row]).starts_with(want), "{row} → {}", kind(&[row]));
    }
}

#[test]
fn letters_with_a_meaning_of_their_own_stay() {
    // 数列 a_n を決めた一覧の a_2 は、数列の項（ベクトルの行が無いときと同じ答え）
    for claim in ["a_2=4", "a_2+1=5", "a_2+1=3"] {
        assert_eq!(kind(&["{vec_a}=(1,2,3)", "a_(n)=n^2", claim]), kind(&["a_(n)=n^2", claim]), "{claim}");
    }
    // 成分の番号が、書き並べた数より大きい a_4 は、別の文字のまま
    assert!(kind(&["{vec_a}=(1,2,3)", "a_4=2"]).starts_with("パラメータ"));
    // ベクトルを決める右辺の a_1 は、決めていない文字
    assert!(!kind(&["{vec_a}=(a_1,a_2)", "a_1=5"]).starts_with("成り立"));
}

#[test]
fn a_matrix_made_of_undecided_entries_says_what_is_missing() {
    let said = kind(&["A=@matrixof(i,1,2;j,1,2)(a_(ij))"]);
    assert!(said.contains("a_{ij}") && said.contains("決まっていません"), "{said}");
    assert!(kind(&["a_(ij)=i+j", "A=@matrixof(i,1,2;j,1,2)(a_(ij))", "@tr (A)=6"]).starts_with("成り立つ（真）"));
    assert!(kind(&["a_(ij)=i+j", "A=@matrixof(i,1,2;j,1,2)(a_(ij))", "@tr (A)=5"]).starts_with("成り立たない（偽）"));
}
