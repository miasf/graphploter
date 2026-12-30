//! 担当 rx1: 数列と極限・零点の重複度・集合の演算と量化の、教科書の書き方のままの行が、正しい答えになること。
//!
//! 文の答えは `data/orders_limits_and_sets.tsv`（番号・分野・行（LaTeX）・答え・理由）。`data/orders_limits_and_sets.txt` は、その行を画面が
//! 計算エンジンの文に直したもの（同じ順。web の `latexOrdersLimitsAndSets.test.ts` が、今の変換と同じかを見る）
#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

/// 表を分けて流す（1 つのテストが長くならないように）
fn table(part: usize) {
    const PARTS: usize = 16;
    let pick = |t: &str| t.lines().filter(|l| !l.is_empty() && !l.starts_with('#')).skip(part).step_by(PARTS).collect::<Vec<_>>().join("\n");
    sets::check_table(&pick(include_str!("data/orders_limits_and_sets.tsv")), &pick(include_str!("data/orders_limits_and_sets.txt")));
}

#[test]
fn every_written_form_gets_the_right_answer_01() {
    table(0);
}

#[test]
fn every_written_form_gets_the_right_answer_02() {
    table(1);
}

#[test]
fn every_written_form_gets_the_right_answer_03() {
    table(2);
}

#[test]
fn every_written_form_gets_the_right_answer_04() {
    table(3);
}

#[test]
fn every_written_form_gets_the_right_answer_05() {
    table(4);
}

#[test]
fn every_written_form_gets_the_right_answer_06() {
    table(5);
}

#[test]
fn every_written_form_gets_the_right_answer_07() {
    table(6);
}

#[test]
fn every_written_form_gets_the_right_answer_08() {
    table(7);
}

#[test]
fn every_written_form_gets_the_right_answer_09() {
    table(8);
}

#[test]
fn every_written_form_gets_the_right_answer_10() {
    table(9);
}

#[test]
fn every_written_form_gets_the_right_answer_11() {
    table(10);
}

#[test]
fn every_written_form_gets_the_right_answer_12() {
    table(11);
}

#[test]
fn every_written_form_gets_the_right_answer_13() {
    table(12);
}

#[test]
fn every_written_form_gets_the_right_answer_14() {
    table(13);
}

#[test]
fn every_written_form_gets_the_right_answer_15() {
    table(14);
}

#[test]
fn every_written_form_gets_the_right_answer_16() {
    table(15);
}

fn read(defs: &[&str], row: &str) -> String {
    defs.iter().fold(Sets::new().set("line=true"), |s, d| s.def(d)).read(row).unwrap_or_else(|e| format!("誤り: {e}"))
}

fn says(defs: &[&str], row: &str, words: &[&str]) {
    let k = read(defs, row);
    assert!(!k.contains("（真）") && !k.contains("（偽）"), "{defs:?} {row}: {k}");
    for w in words {
        assert!(k.contains(w), "{defs:?} {row}: 「{w}」が無い: {k}");
    }
}

/// 誤りの文は、何を足せばよいかを言う
#[test]
fn errors_say_what_to_add() {
    says(&[], "abs(S_(n))=n^(2)", &["対称群", "n = 3 のような行", "S_n = … の行"]);
    says(&["S_(n)=⦃j∣(j∈ℤ)∧(1<=j<=n)⦄"], "abs(S_(n))=n^(2)", &["値が決まらない", "n = 3 のような行", "∀n ∈ ℕ"]);
    says(&[], "@sum(k,1,10) k^(2)+k", &["Σ の中身は、すぐ後ろの項 1 つだけ", "括弧で囲んで"]);
    says(&[], "@prod(j,1,5) j+j", &["Π の中身は、すぐ後ろの項 1 つだけ"]);
}

/// 番号の外に k が残った等式は、反例に同じ注を付ける
#[test]
fn a_letter_left_outside_the_sum_is_noted() {
    let k = read(&[], "@sum(k,1,10) k^(2)+k=440");
    assert!(k.contains("（偽）") && k.contains("括弧で囲んで"), "{k}");
    let k = read(&[], "@sum(k,1,10) (k^(2)+k)=440");
    assert!(k.contains("（真）") && !k.contains("括弧で囲んで"), "{k}");
}

/// 3 項で決まらない並びは、続きの候補を 2 つ挙げて断る。4 項あれば、読んだ規則で答える
#[test]
fn three_terms_do_not_decide_a_rule() {
    says(&[], "a_(n)=[1,2,4,…]", &["3 項だけでは", "次は 8", "次は 7", "4 項目からも書く", "a_n = …"]);
    says(&[], "1,2,4,…", &["3 項だけでは", "次は 8", "次は 7"]);
    says(&[], "⦃1,2,4,…⦄", &["3 項だけでは"]);
    assert!(read(&["a_(n)=[1,2,4,8,…]"], "a_(6)=32").contains("（真）"));
    assert!(read(&["a_(n)=[1,2,4,8,…]"], "a_(6)=31").contains("（偽）"));
}

/// f(z) = z^k g(z) の g を決める行が無いとき、g(0) を数の文字と読んで反例を答えない
#[test]
fn a_factor_without_a_row_is_not_a_number() {
    let d = ["f(z)=z^(4) cos z", "f(z)=z^(4)g(z)"];
    says(&d, "g(0)=1", &["g を決める行がありません", "g(z) = …"]);
    says(&d, "g(0)=0", &["g を決める行がありません"]);
}

/// 区間の共通部分を、ベクトルの外積と読まない（前は ⋂ B_k = (1,2) を偽と答えた）
#[test]
fn intersections_of_named_intervals_are_not_wedges() {
    let d = ["B_1=(0,2)", "B_2=(1,3)"];
    assert!(read(&d, "@bigcap(k; 1<=k<=2) B_(k)=(1,2)").contains("（真）"));
    assert!(read(&d, "@bigcap(k; 1<=k<=2) B_(k)=(0,2)").contains("（偽）"));
}
