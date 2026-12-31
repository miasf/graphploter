//! 行列の群の宣言と所属・書き並べる和と積・漸化式の中の導関数・範囲を略した argmin（どれも真偽の対で）
#[path = "common/view.rs"]
mod view;
use view::Sheet;

fn kind(rows: &[&str]) -> String {
    let k = rows.len() - 1;
    match Sheet::new(rows).set("line", true).read(k) {
        Ok(l) => l.kind,
        Err(e) => format!("誤り: {e}"),
    }
}

fn holds(rows: &[&str]) {
    let k = kind(rows);
    assert!(k.contains("真") && !k.contains("偽"), "{rows:?}: {k}");
}

fn fails(rows: &[&str]) {
    let k = kind(rows);
    assert!(k.contains("（偽）"), "{rows:?}: {k}");
}

#[test]
fn letters_of_a_matrix_group_are_not_numbers() {
    // 前は宣言が読めず、A・B を数と読んで「真」と答えていた
    fails(&["A,B∈GL_2(ℝ)", "AB=BA"]);
    fails(&["A,B∈GL_2(ℝ)", "(AB)^(-1)=A^(-1)B^(-1)"]);
    holds(&["A,B∈GL_2(ℝ)", "(AB)^(-1)=B^(-1)A^(-1)"]);
    fails(&["A,B∈GL_2(ℂ)", "AB=BA"]);
    holds(&["A,B∈SL_2(ℝ)", "@det (AB)=1"]);
    fails(&["A,B∈SL(2,ℝ)", "@det (A+B)=2"]);
    holds(&["P∈O_2(ℝ)", "( @det P)^(2)=1"]);
    fails(&["P∈O_2(ℝ)", "@det P=1"]);
    holds(&["A,B∈SO_2(ℝ)", "AB=BA"]);
    fails(&["A,B∈O_2(ℝ)", "AB=BA"]);
    assert!(kind(&["A,B∈GL_2(ℝ)"]).contains("正則な行列"));
}

#[test]
fn defined_matrices_belong_to_groups() {
    holds(&["A=⟦2,1;1,1⟧", "A∈SL_2(ℝ)"]);
    fails(&["A=⟦2,1;1,2⟧", "A∈SL_2(ℝ)"]);
    holds(&["A=⟦2,1;4,2⟧", "A∉GL_2(ℝ)"]);
    fails(&["A=⟦2,1;1,2⟧", "A∉GL_2(ℝ)"]);
    holds(&["A=⟦0,-1;1,0⟧", "A∈SO(2)"]);
    fails(&["A=⟦0,1;1,0⟧", "A∈SO(2)"]);
    holds(&["A=⟦2,1;1,1⟧", "B=⟦1,3;0,1⟧", "AB^(-1)∈SL_2(ℝ)"]);
}

#[test]
fn inner_ranges_that_move_with_the_outer_index() {
    // ラグランジュ補間
    holds(&["@forall(x) @sum(i,0,2) @prodset(j; j≠i) ((x-j)/(i-j))=1"]);
    fails(&["@forall(x) @sum(i,0,2) @prodset(j; j≠i) ((x-j)/(i-j))=2"]);
    holds(&["@forall(x) @sum(i,0,2) i^(2) @prodset(j; j≠i) ((x-j)/(i-j))=x^(2)"]);
    // 3 点では 3 次式は再現しない
    fails(&["@forall(x) @sum(i,0,2) i^(3) @prodset(j; j≠i) ((x-j)/(i-j))=x^(3)"]);
}

#[test]
fn newton_steps_are_exact_fractions() {
    let rows = |last: &'static str| ["f(x)=x^(2)-2", "x_(n+1)=x_(n)-((f(x_(n)))/(f'(x_(n))))", last];
    let told = |last: &'static str, v: f64| Sheet::new(&rows(last)).set("line", true).param("x0", 1.0).param(&last[..3].replace('_', ""), v).read(2).unwrap().kind;
    let k = told("x_2=((17)/(12))", 17.0 / 12.0);
    assert!(k.contains("成り立つ（真）"), "{k}");
    let k = told("x_2=((17)/(13))", 17.0 / 13.0);
    assert!(k.contains("成り立たない（偽）"), "{k}");
}

#[test]
fn minimizers_over_the_whole_plane() {
    let s = "S(a,b)=(1-a-b)^(2)+(2-2a-b)^(2)+(2-3a-b)^(2)";
    holds(&[s, "{argmin}_((a,b))S(a,b)=(((1)/(2)),((2)/(3)))"]);
    fails(&[s, "{argmin}_(a,b)S(a,b)=(((1)/(2)),1)"]);
}

#[test]
fn marked_letters_keep_their_marks() {
    let k = Sheet::new(&["{bar_X}-((5)/(2))=0"]).set("line", true).param("bar_X", 2.5).read(0).unwrap().kind;
    assert!(k.contains("（真）") && k.contains("X\u{304} = 2.5"), "{k}");
}
