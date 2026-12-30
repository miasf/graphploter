//! 担当 df2: 教科書の定義の式をそのまま書いた行が、短い書き方と同じ正しい答えになること
//! （線型代数・多変数の微積分・幾何・微分方程式・関数の列と関数空間）。
//!
//! 文の答えは手計算で決めた表 `data/definition_forms.tsv`（番号・分野・行（LaTeX）・答え・理由）。`data/definition_forms.txt` は、その行を画面が
//! 計算エンジンの文に直したもの（同じ順。web の `latexDefinitionForms.test.ts` が、今の変換と同じかを見る）
#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

/// 表を分けて流す（1 つのテストが長くならないように）
fn table(part: usize) {
    const PARTS: usize = 6;
    let pick = |t: &str| t.lines().filter(|l| !l.is_empty() && !l.starts_with('#')).skip(part).step_by(PARTS).collect::<Vec<_>>().join("\n");
    sets::check_table(&pick(include_str!("data/definition_forms.tsv")), &pick(include_str!("data/definition_forms.txt")));
}

#[test]
fn every_definition_gets_the_right_answer_1() {
    table(0);
}

#[test]
fn every_definition_gets_the_right_answer_2() {
    table(1);
}

#[test]
fn every_definition_gets_the_right_answer_3() {
    table(2);
}

#[test]
fn every_definition_gets_the_right_answer_4() {
    table(3);
}

#[test]
fn every_definition_gets_the_right_answer_5() {
    table(4);
}

#[test]
fn every_definition_gets_the_right_answer_6() {
    table(5);
}

fn read(defs: &[&str], row: &str) -> String {
    defs.iter().fold(Sets::new().set("line=true"), |s, d| s.def(d)).read(row).unwrap_or_else(|e| format!("誤り: {e}"))
}

fn truth(defs: &[&str], row: &str) -> bool {
    let k = read(defs, row);
    match (k.contains("（真）"), k.contains("（偽）")) {
        (true, false) => true,
        (false, true) => false,
        _ => panic!("{defs:?} {row}: {k}"),
    }
}

/// 微分方程式だけの行は解の図のままで、一覧の y がその解かを注に書く
#[test]
fn a_given_function_is_checked_against_the_equation() {
    for (y, equation, solves) in [
        ("y=xe^(2x)", "y''-4y'+4y=0", true),
        ("y=xe^(2x)", "y''-4y'+3y=0", false),
        ("y=sin(pi x)", "y''+pi^(2)y=0", true),
        ("y=sin(pi x)", "y''+pi y=0", false),
        ("y=e^(-x)cos(sqrt(2)x)", "y''+2y'+3y=0", true),
        ("y=e^(-x)cos(sqrt(2)x)", "y''+2y'+2y=0", false),
    ] {
        let k = read(&[y], equation);
        assert!(k.contains("解曲線"), "{y} {equation}: {k}");
        assert_eq!(k.contains("この方程式の解です"), solves, "{y} {equation}: {k}");
        assert_eq!(k.contains("この方程式の解ではありません"), !solves, "{y} {equation}: {k}");
    }
}

/// 集合の条件の中の ∇・Δ に点を入れるのは、微分した後（前は Δf(3,2) を、定数 f(3,2) の Δ と読んで 0 と答えた）
#[test]
fn points_are_put_in_after_differentiating() {
    let f = ["f(x,y)=x^(2)+3y^(2)"];
    for (row, want) in [
        ("(3,2)∈⦃(x,y)∣@lap f(x,y)=8⦄", true),
        ("(3,2)∈⦃(x,y)∣@lap f(x,y)=0⦄", false),
        ("(3,2)∈⦃(x,y)∣@grad f(x,y)=(6,12)⦄", true),
        ("(3,2)∈⦃(x,y)∣@grad f(x,y)=(0,0)⦄", false),
        ("(1,1)∈⦃(x,y)∣@exists(l) @grad f(x,y)=l(1,3)⦄", true),
        ("(1,1)∈⦃(x,y)∣@exists(l) @grad f(x,y)=l(1,1)⦄", false),
    ] {
        assert_eq!(truth(&f, row), want, "{row}");
    }
}

/// 単位ベクトルを動く最大値の v はベクトル（前は数として調べ、|Av| を行列式と読んで「max = 2」を真と答えた）
#[test]
fn the_norm_of_a_matrix_is_not_its_determinant() {
    let a = ["A=⟦2,1;0,1⟧"];
    for (row, want) in [
        ("@max(v; abs(v)=1) abs(Av)=2", false),
        ("@max(v; abs(v)=1) abs(Av)=@det A", false),
        ("@max(v; abs(v)=1) abs(Av)=@lpnorm(A,2)", true),
        ("(@min(v; abs(v)=1) abs(Av))*(@max(v; abs(v)=1) abs(Av))=2", true),
        ("@min(v; abs(v)=1) abs(Av)*@max(v; abs(v)=1) abs(Av)=3", false),
    ] {
        assert_eq!(truth(&a, row), want, "{row}");
    }
    // 括弧の無い min … max … は、max まで min の中身。近似の値なので、真とも偽とも言わない（前は偽と答えた）
    let k = read(&a, "@min(v; abs(v)=1) abs(Av)*@max(v; abs(v)=1) abs(Av)=2");
    assert!(!k.contains("（偽）"), "{k}");
}

/// 「かつ」でつないだ、虚数の成分のベクトルの等式（前は 0∧… を外積と読んで、真の文を偽と答えた）
#[test]
fn complex_vectors_are_compared_by_components() {
    let d = ["v=(1,-i)", "A=⟦0,-1;1,0⟧"];
    for (row, want) in [("Av=iv∧v≠0", true), ("Av=-iv∧v≠0", false), ("v≠0∧1=1", true), ("Av=iv", true), ("Av=2iv", false), ("iv=(i,1)∧0=0", true), ("iv=(i,2)∧0=0", false)] {
        assert_eq!(truth(&d, row), want, "{row}");
    }
}

/// 相似の判定（連立一次方程式の階数）は、大きさによらない
#[test]
fn similarity_needs_the_same_jordan_form() {
    let x = "X=⟦2,1,0,0;0,2,0,0;0,0,2,1;0,0,0,2⟧";
    let same = "Y=⟦2,0,1,0;0,2,0,1;0,0,2,0;0,0,0,2⟧";
    let other = "Y=⟦2,1,0,0;0,2,1,0;0,0,2,0;0,0,0,2⟧";
    assert!(truth(&[x, same], "X と Y は相似"));
    assert!(!truth(&[x, other], "X と Y は相似"));
    assert!(truth(&[x, same], "@exists(P∈M_4(ℝ)) @det P≠0∧XP=PY"));
    assert!(!truth(&[x, other], "@exists(P∈M_4(ℝ)) @det P≠0∧XP=PY"));
}

/// 範囲を書かない ∃B の B は、行列の等式にしか合わないときだけ行列（前は数と読んで、∃B(AB=I) を偽、∀B(AB=BA) を真と答えた）
#[test]
fn letters_next_to_a_matrix_are_matrices() {
    let a = ["A=⟦1,2;3,4⟧"];
    for (row, want) in [
        ("@exists(B) AB=I", true),
        ("@forall(B) AB=BA", false),
        ("@exists(M) @forall(v∈[-∞,∞]×[-∞,∞]) abs(Av)<=M abs(v)", true),
        ("@exists(C) A=CI", false),
    ] {
        assert_eq!(truth(&a, row), want, "{row}");
    }
}

/// 番号つきの座標の関数 f(x_1, x_2) = 1 は、文ではなく図
#[test]
fn numbered_coordinates_stay_a_picture() {
    let k = read(&["f(x_1,x_2)=x_1^(2)+x_2^(2)"], "f(x_1,x_2)=1");
    assert!(!k.contains("（偽）") && !k.contains("（真）"), "{k}");
}

/// 決めた行と同じ引数の行列式は、どの値でも成り立つかを答える
#[test]
fn arguments_of_the_definition_are_moved() {
    assert!(truth(&["T(r,s)=(r cos s,r sin s)"], "@det DT(r,s)=r"));
    assert!(!truth(&["T(r,s)=(r cos s,r sin s)"], "@det DT(r,s)=r^(2)"));
}
