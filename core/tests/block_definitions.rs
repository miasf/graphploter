//! ブロック行列を、教科書の定義の式のまま（∀・∃・Σ・場合分け・成分の番号）書いた行と、名前・大きさを変えた行。
//!
//! 真か偽かの答えは、手計算で決めた表 `data/block_definitions.tsv`（`.txt` は、その行を画面が計算エンジンの文に直したもの）。
//! ここでは、短い書き方・定義の式・名前を変えた形の 3 つが同じ答えになることと、断り方の文を見る
#[path = "common/sets.rs"]
mod sets;
#[path = "common/view.rs"]
mod view;

use view::Sheet;

fn say(rows: &[&str]) -> String {
    Sheet::new(rows).set("line", true).read(rows.len() - 1).map_or_else(|e| format!("誤り: {e}"), |l| l.kind)
}

#[track_caller]
fn says(rows: &[&str], parts: &[&str]) {
    let got = say(rows);
    for p in parts {
        assert!(got.contains(p), "{rows:?}\n    「{p}」が無い: {got}");
    }
}

/// 真とも偽とも言わない
#[track_caller]
fn undecided(rows: &[&str], parts: &[&str]) {
    says(rows, parts);
    let got = say(rows);
    assert!(!got.contains("（真）") && !got.contains("（偽）"), "{rows:?}: {got}");
}

#[test]
fn every_statement_gets_the_right_answer() {
    sets::check_table(include_str!("data/block_definitions.tsv"), include_str!("data/block_definitions.txt"));
}

/// 画面と同じに、自分の行も式の一覧に入れて読んでも、同じ答え
#[test]
fn the_row_itself_in_the_list_changes_nothing() {
    let want = include_str!("data/block_definitions.tsv").lines().filter(|l| !l.starts_with('#')).map(|l| l.split('\t').nth(3).unwrap());
    let wrong: Vec<String> = include_str!("data/block_definitions.txt")
        .lines()
        .zip(want)
        .filter_map(|(row, want)| {
            let got = say(&row.split(" ; ").collect::<Vec<_>>());
            (!got.contains(&format!("（{want}）"))).then(|| format!("{row}\n    答え {want}、判定 {got}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// 同じ主張の、短い書き方・定義の式のまま・名前と大きさを変えた形
#[test]
fn three_ways_of_writing_agree() {
    const A: &str = "A=⟦1,2;3,5⟧";
    let groups: &[(&str, &[&[&str]])] = &[
        ("（真）", &[
            &[A, "B=⟦0,1;1,1⟧", "⟦A,B;B,A⟧^(T)=⟦A^(T),B^(T);B^(T),A^(T)⟧"],
            &[A, "B=⟦0,1;1,1⟧", "M=⟦A,B;B,A⟧", "@forall(i∈⦃1,2,3,4⦄) @forall(j∈⦃1,2,3,4⦄) @falling(M^(T),ij)=M_(ji)"],
            &["P,Q∈M_3(ℝ)", "⟦P,Q;Q,P⟧^(T)=⟦P^(T),Q^(T);Q^(T),P^(T)⟧"],
        ]),
        ("（偽）", &[
            &[A, "B=⟦0,1;0,1⟧", "⟦A,B;B,A⟧^(T)=⟦A,B;B,A⟧"],
            &[A, "B=⟦0,1;0,1⟧", "M=⟦A,B;B,A⟧", "@forall(i∈⦃1,2,3,4⦄) @forall(j∈⦃1,2,3,4⦄) @falling(M^(T),ij)=M_(ij)"],
            &["P,Q∈M_3(ℝ)", "⟦P,Q;Q,P⟧^(T)=⟦P,Q;Q,P⟧"],
        ]),
        ("（真）", &[
            &["@det ⟦O,I_(n);I_(n),O⟧=(-1)^(n)"],
            &["@forall(n∈ℕ) @det ⟦O,I_(n);I_(n),O⟧=(-1)^(n)"],
            &["@forall(m∈ℤ∩[2,∞)) @det ⟦O,I_(m);I_(m),O⟧=(-1)^(m)"],
        ]),
        ("（偽）", &[
            &["@det ⟦O,I_(n);I_(n),O⟧=1"],
            &["@forall(n∈ℕ) @det ⟦O,I_(n);I_(n),O⟧=1"],
            &["@forall(m∈ℤ∩[2,∞)) @det ⟦O,I_(m);I_(m),O⟧=1"],
        ]),
        ("（真）", &[
            &["A,B∈M_2(ℝ)", "@tr(A⊗I+I⊗B)=2@tr A+2@tr B"],
            &["@forall(A∈M_2(ℝ)) @forall(B∈M_2(ℝ)) @tr(A⊗I+I⊗B)= @sum(i,1,2) @sum(j,1,2) (A_(ii)+B_(jj))"],
            &["S∈M_3(ℝ),T_1∈M_2(ℝ)", "@tr(S⊗I+I⊗T_1)=2@tr S+3@tr T_1"],
        ]),
    ];
    for (want, rows) in groups {
        for r in *rows {
            let got = say(r);
            assert!(got.contains(want), "{r:?}: 答えは {want}、判定 {got}");
        }
    }
}

/// 決めていない行列の宣言。前は A・B を数と読んで、AB = BA を「真」と答えた
#[test]
fn declared_matrices_are_not_numbers() {
    says(&["A,B∈M_2(ℝ)", "AB=BA"], &["（偽）", "反例: A = [["]);
    says(&["A,B∈M_2(ℂ)", "AB=BA"], &["（偽）"]);
    says(&["A,B∈M_2(ℝ)"], &["A、B は、成分が実数の 2×2 の行列（決めていない）"]);
    says(&["A∈M_(2,3)(ℝ)"], &["2×3 の行列"]);
    // 宣言した行列で決めた名前
    says(&["A,B∈M_2(ℝ)", "S=A+B"], &["S の定義", "決めていない行列 A、B の式"]);
    says(&["A,B∈M_2(ℝ)", "S=A+B", "S^(T)S=SS^(T)"], &["（偽）"]);
    says(&["A∈M_2(ℝ)", "A^(2)=I"], &["A についての仮定"]);
    // 決めた行列なら、所属の文・値の等式
    says(&["A=⟦1,2;3,4⟧", "A∈M_2(ℝ)"], &["（真）"]);
    says(&["A∈M_2(ℝ)", "A=⟦1,2;2,1⟧", "B=⟦0,1;1,0⟧", "AB=BA"], &["（真）"]);
    // 大きさの文字が決まっていなければ、どの大きさでも（前は「大きさ n を決めてください」の誤り）
    says(&["A∈M_(n)(ℝ)", "@tr A=@tr(A^(T))"], &["（真）", "どの大きさ"]);
    says(&["A∈M_(n)(ℝ)", "@det A=@tr A"], &["（偽）", "反例"]);
    // 複素数の † は、断る
    undecided(&["A∈M_2(ℂ)", "A^(†)A=AA^(†)"], &["成分が ℂ の行列 A"]);
    undecided(&["A∈M_2(ℝ)", "AB=BA"], &["変数 'B'"]);
}

/// ∀ の中でも、大きさの決まらない I を黙って 1×1 にしない（前は「真」）
#[test]
fn sizes_inside_quantifiers_are_not_guessed() {
    undecided(&["@forall(A∈M_2(ℝ)) @tr ⟦A,O;O,I⟧=@tr A+1"], &["I が 1×1 なら成り立つ", "I が 2×2 なら成り立たない"]);
    undecided(&["A∈M_2(ℝ)", "@rank ⟦A,O;O,I⟧=@rank A+2"], &["ブロックの大きさで変わります"]);
    says(&["@forall(A∈M_2(ℝ)) ⟦A,O;O,I⟧^(2)=⟦A^(2),O;O,I⟧"], &["（真）", "どの大きさでも"]);
    says(&["@forall(A∈M_2(ℝ)) @tr ⟦A,O;O,I⟧=@tr A"], &["（偽）", "反例"]);
    // 合わない大きさ
    undecided(&["@forall(A∈M_2(ℝ)) ⟦A,O;O,I_3⟧=I_6"], &["誤り", "並べたブロックの大きさの和は 5"]);
    undecided(&["@forall(n∈ℕ) ⟦I_(n),O;O,I_(n)⟧=I_4"], &["誤り", "n = 2 のときだけ"]);
    undecided(&["@forall(n∈⦃1,2⦄) ⟦I_(n),O;O,I_2⟧=I_4"], &["誤り", "大きさが合いません"]);
    says(&["@exists(n∈ℕ) ⟦I_(n),O;O,I_(n)⟧=I_4"], &["（真）", "例: n = 2"]);
    undecided(&["@forall(n∈ℕ) @det ⟦A,O;O,I_(n)⟧=1"], &["変数 'A'"]);
}

/// 番号 i の量化と、添字 M_{ij} を一緒に書いた行（前は「∀ の後には…」の誤り）
#[test]
fn an_index_i_with_subscripts() {
    let m = "M=⟦1,2;3,4⟧";
    says(&[m, "@forall(i∈⦃1,2⦄) M_(i,1)>0"], &["（真）"]);
    says(&[m, "@forall(i∈⦃1,2⦄) @forall(j∈⦃1,2⦄) M_(ij)=M_(ji)"], &["（偽）", "(1, 2)"]);
    says(&["a_(n)=n^2", "@forall(i∈ℕ) a_(i)>=i"], &["（真）"]);
    says(&["a_(n)=n^2", "@forall(i∈ℕ) a_(i)>=2i"], &["（偽）"]);
}
