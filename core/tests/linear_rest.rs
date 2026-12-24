//! 文書 37 の LN9: ブロック行列・もう決めた行列の等式・複素の空間・始域が部分空間の写像・$\forall$ と $\Rightarrow$。
//!
//! 文の答えは手計算で決めた表 `data/linear_rest.tsv`（番号・分野・行（LaTeX）・答え・理由）。`data/linear_rest.txt` は、その行を画面が
//! 計算エンジンの文に直したもの（同じ順。web の `latexLinearRest.test.ts` が、今の変換と同じかを見る）
#[path = "common/sets.rs"]
mod sets;
#[path = "common/view.rs"]
mod view;

use sets::Sets;
use view::Sheet;

#[test]
fn every_statement_gets_the_right_answer() {
    sets::check_table(include_str!("data/linear_rest.tsv"), include_str!("data/linear_rest.txt"));
}

fn with(defs: &[&str]) -> Sets {
    defs.iter().fold(Sets::new().set("line=true"), |s, d| s.def(d))
}

const A: &str = "A=⟦1,2;3,5⟧";

/// ブロック行列: 大きさが合わない・逆行列が無いときは、答えを言わない
#[test]
fn blocks_that_do_not_fit_are_refused() {
    let e = with(&[A, "B=⟦1,0,2;2,1,1⟧", "D=⟦2,1;1,3⟧"]).error("@det ⟦A,B;O,D⟧=@det A @det D");
    assert!(e.contains("2 列目に、3 列と 2 列のブロック"), "{e}");
    // A が正則でなければ、シューア補行列の等式は言わない
    let e = with(&["A=⟦1,2;2,4⟧", "B=⟦1,0;2,1⟧", "C=⟦0,1;1,1⟧", "D=⟦2,1;1,3⟧"]).error("@det ⟦A,B;C,D⟧=@det A @det(D-CA^(-1)B)");
    assert!(e.contains("逆行列はありません"), "{e}");
    let e = with(&[A, "B=⟦2,0;0,3⟧"]).error("@det AB=-6");
    assert!(e.contains("det(AB) と書いて"), "{e}");
}

/// もう決めた名前が左の行は、新しく打った行だけ等式。保存した行（印 `line` が無い）と、まだ決めていない名前のある分解の行は、今までのまま
#[test]
fn a_name_already_given_makes_an_equation() {
    let defs = [A, "P=⟦1,1;1,-1⟧", "D=⟦3,0;0,1⟧"];
    let saved = Sheet::new(&[defs[0], defs[1], defs[2], "A=PDP^(-1)"]);
    assert!(saved.kind(3).starts_with("A の定義"));
    assert!(with(&defs).read("A=PDP^(-1)").unwrap().contains("（偽）"));
    // 自分しか決めていない名前・まだ決めていない名前
    assert!(Sheet::new(&[defs[0], defs[1], defs[2], "B=PDP^(-1)"]).set("line", true).kind(3).starts_with("B の定義"));
    let new = Sheet::new(&[A, "A=LU"]).set("line", true).kind(1);
    assert!(new.contains("A = LU") && !new.contains("（真）"), "{new}");
    // 自分の行も一覧に入る（画面は、定義の後ろに自分の行を付けて渡す）
    let own = Sheet::new(&[A, "P=⟦1,1;1,-1⟧", "A=PA"]).set("line", true);
    assert!(own.kind(2).contains("（偽）"));
    // スライダーの名前は、今までどおりスライダー
    assert!(with(&[A]).slider("M", 2.0).read("M=3").unwrap().contains("パラメータ"));
    // 成分 A_{12}。行列が無ければスライダー
    assert!(with(&[A]).read("A_12=2").unwrap().contains("（真）"));
    assert!(with(&[A]).read("A_21=2").unwrap().contains("（偽）"));
    assert!(with(&[A]).read("B_12=2").unwrap().contains("パラメータ"));
    assert!(with(&[A]).read("A_33=2").unwrap().contains("パラメータ"));
}
