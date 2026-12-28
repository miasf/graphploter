//! ブロック行列の区切りと、大きさを書かない $I$・$O$（`core/src/expand/block_sizes.rs`・`kron_sizes.rs`・`core/src/views/block_rows.rs`）。
//!
//! 真か偽かの答えは、手計算で決めた表 `data/block_matrices.tsv`（`data/block_matrices.txt` は、その行を画面が計算エンジンの文に直したもの）。
//! ここでは、断り方・補い方の文・値の行・定義の行を見る
#[path = "common/sets.rs"]
mod sets;
#[path = "common/view.rs"]
mod view;

use view::Sheet;

#[test]
fn every_statement_gets_the_right_answer() {
    sets::check_table(include_str!("data/block_matrices.tsv"), include_str!("data/block_matrices.txt"));
}

/// 画面と同じに、自分の行も式の一覧に入れて読んでも、同じ答え
#[test]
fn the_row_itself_in_the_list_changes_nothing() {
    let want = include_str!("data/block_matrices.tsv").lines().filter(|l| !l.starts_with('#')).map(|l| l.split('\t').nth(3).unwrap());
    let wrong: Vec<String> = include_str!("data/block_matrices.txt")
        .lines()
        .zip(want)
        .filter_map(|(row, want)| {
            let got = say(&row.split(" ; ").collect::<Vec<_>>());
            (!got.contains(&format!("（{want}）"))).then(|| format!("{row}\n    答え {want}、判定 {got}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

const A: &str = "A=⟦1,2;3,5⟧";

/// 最後の行の文か、誤りの文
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

/// 行の厳密値の欄（LaTeX）
fn exact(rows: &[&str]) -> String {
    let params = graph_core::eval::Params::new();
    let mut own = [rows[rows.len() - 1].to_string()];
    let _d = graph_core::generic::install(&rows.join("\n"), &mut own, &params).unwrap_or_else(|e| panic!("{rows:?}: {e}"));
    graph_core::exact::evaluate(&own[0], &params).latex
}

/// 区切り 2＋1 と 1＋2 の積は、全部の成分が 3×3 と 3×2 の積と同じ
#[test]
fn products_with_different_cuts_are_refined() {
    let rows = ["P=⟦1,2;3,4;5,6⟧", "Q=⟦1;0;2⟧", "R=⟦1,1⟧", "S=⟦2,0;1,3⟧"];
    let with = |e: &'static str| [&rows[..], &[e]].concat();
    let cut = "左の列の区切り 2＋1 と右の行の区切り 1＋2 は違うので、1＋1＋1 に細かく分けて計算";
    says(&with("⟦P,Q⟧⟦R;S⟧"), &[cut]);
    // 手計算: (1,2,1)(1,1; 2,0; 1,3) = (6, 4) など
    assert_eq!(exact(&with("⟦P,Q⟧⟦R;S⟧")), r"\begin{pmatrix}6 & 4\\11 & 3\\19 & 11\end{pmatrix}");
    // ブロックごとの積 PR + QS には書けない
    says(&with("⟦P,Q⟧⟦R;S⟧=PR+QS"), &["誤り", cut, "ブロックごとの積には分けられません"]);
    // 区切りが同じなら、断りは要らない
    let same = say(&["P=⟦1,2;3,4;5,6⟧", "Q=⟦1;0;2⟧", "R=⟦1,1;0,2⟧", "S=⟦1,3⟧", "⟦P,Q⟧⟦R;S⟧=PR+QS"]);
    assert_eq!(same, "成り立つ（真）");
}

/// 全体の大きさが分かれば、分け方の全部で比べる
#[test]
fn every_way_of_cutting_is_tried() {
    let two = "⟦I,O;O,I⟧";
    // 2×2 なら、どちらの I も 1×1 と決まる
    assert_eq!(say(&[&format!("{two}=⟦1,0;0,1⟧")]), "成り立つ（真）");
    says(&[&format!("{two}=⟦1,0;0,2⟧")], &["（偽）", "(2, 2) 成分"]);
    says(&[&format!("{two}=⟦1,0,0,0;0,1,0,0;0,0,1,0;0,0,0,1⟧")], &["（真）", "1 つに決まらないが、どの分け方でも"]);
    // 1×1 の O と、1×2 の O の混じる分け方（0 の升を、周りに合わせて広げない）
    undecided(&["⟦O,I;I,O⟧=⟦0,0,1;1,0,0;0,1,0⟧"], &["行を 1＋2、列を 2＋1 に分けると成り立つ", "行を 2＋1、列を 1＋2 に分けると成り立たない", "I_2 のように"]);
}

/// 大きさで答えが変わる文は、真とも偽とも言わない
#[test]
fn answers_that_depend_on_the_size_are_not_given() {
    undecided(&[A, "@rank ⟦A,O;O,I⟧=3"], &["I が 1×1 なら成り立つ", "I が 2×2 なら成り立たない"]);
    undecided(&[A, "@det ⟦A,O;O,2I⟧=-4"], &["I が 2×2 なら成り立つ", "I が 1×1 なら成り立たない"]);
    undecided(&["@det ⟦O,I;I,O⟧=1"], &["ブロックの大きさで変わります"]);
    // 2^s = 3 は、調べた大きさで成り立たないだけ
    undecided(&["@det ⟦I,O;O,2I⟧=3"], &["決められません", "全部の大きさでは確かめていません"]);
    // どの大きさでも同じ答え
    says(&[A, "@det ⟦A,O;O,I⟧=-1"], &["（真）", "どの大きさでも"]);
    says(&[A, "@tr ⟦A,O;O,I⟧=5"], &["（偽）", "どの大きさでも"]);
    says(&[A, "@tr ⟦A,O;O,2I⟧=9"], &["（偽）", "どの大きさでも"]);
    undecided(&[A, "@tr ⟦A,O;O,I⟧=9"], &["I が 3×3 なら成り立つ"]);
}

/// 区切りの数が同じだけでは、区切りが同じとは限らない。補ったときは、そう書く
#[test]
fn equal_cuts_are_an_assumption() {
    let same = "同じ番号の区切りが同じ大きさのとき";
    says(&["⟦O,I;I,O⟧^(2)=I"], &["（真）", same, "行を 2＋1、列を 1＋2 に分けると成り立たない"]);
    says(&["J=⟦O,I;-I,O⟧", "J^(2)=-I"], &["（真）", same]);
    says(&["J=⟦O,I;-I,O⟧", "J^(2)=I"], &["（偽）", same]);
    // 同じ書き方の行列は、同じ行列。合わなければ、別々の大きさ
    says(&["S=⟦1,2;2,4⟧", "@rank ⟦I,O;O,S⟧=@rank ⟦I,O;O,S⟧"], &["（真）", "どの大きさでも"]);
    says(&["X=⟦1,2;3,4⟧", "Y=⟦1,0,0;0,1,0;0,0,1⟧", "@rank (⟦I;O⟧X)=@rank (⟦I;O⟧Y)"], &["（偽）", "どの大きさでも"]);
    says(&["J=⟦O,I;-I,O⟧", "v=⟦1;2;3;4⟧", "Jv"], &["同じ番号の区切りを同じ大きさとした"]);
    assert_eq!(exact(&["J=⟦O,I;-I,O⟧", "v=⟦1;2;3;4⟧", "Jv"]), r"\left(3,4,-1,-2\right)");
}

/// 値の行・定義の行は、決まっていることと、補ったことを書く
#[test]
fn values_say_how_the_size_was_filled_in() {
    let filled = ["一番小さい大きさで補った", "行の高さ 2＋?、列の幅 2＋?", "I_2 のように"];
    says(&[A, "⟦A,O;O,I⟧"], &filled);
    says(&[A, "@tr ⟦A,O;O,I⟧"], &[&["tr = 7"], &filled[..]].concat());
    says(&[A, "@det ⟦A,O;O,I⟧"], &["det = −1", "どの大きさでも同じ"]);
    says(&["@det ⟦I,O;O,I⟧"], &["det = 1", "どの大きさでも同じ"]);
    says(&["@det ⟦O,I;I,O⟧"], &["ブロックの大きさによります", "行を 1＋1、列を 1＋1 に分けると −1", "行を 2＋1、列を 1＋2 に分けると 1"]);
    says(&["⟦I,O;O,I⟧"], &["大きさの決まらないブロック行列", "行の高さ ?＋?"]);
    // 決まった大きさなら、断りは付かない
    assert!(!say(&[A, "⟦A,O;O,A⟧"]).contains("補った"));
    assert!(!say(&["P=⟦1,2;3,5⟧", "⟦I,P;O,I⟧"]).contains("補った"));
    // 定義の行と、それを使う行
    says(&[A, "M=⟦A,O;O,I⟧"], &["使う行の相手の行列から決め", "行の高さ 2＋?"]);
    says(&["J=⟦O,I;-I,O⟧"], &["J の定義", "大きさの決まらないブロック行列"]);
    says(&["J=⟦O,I_(n);-I_(n),O⟧"], &["J の定義", "行の高さ n＋n"]);
    let use_it = [A, "M=⟦A,O;O,I⟧", "v=⟦1;1;1;1⟧", "Mv"];
    assert_eq!(exact(&use_it), r"\left(3,8,1,1\right)");
    says(&use_it, &["4 成分のベクトル"]);
    // 逆行列が無いのは、大きさのせいではない
    says(&["S=⟦1,2;2,4⟧", "⟦S,O;O,I⟧^(-1)"], &["誤り", "逆行列はありません"]);
}

/// 合わない所は、どの升とどの升かを言う
#[test]
fn clashes_name_the_cells() {
    let b = "B=⟦1;2;3⟧";
    says(&[A, b, "⟦A,B⟧"], &["誤り", "1 行目に、2 行と 3 行のブロック", "(1, 1) の升と(1, 2) の升"]);
    says(&[A, "C=⟦1,2,3⟧", "⟦A,O;O,A;C,C⟧"], &["誤り", "1 列目に、2 列と 3 列のブロック", "(1, 1) の升と(3, 1) の升"]);
    says(&[A, "⟦A,O;O,I⟧=⟦1,2;3,5⟧"], &["誤り", "全体は 2 なのに", "3 以上"]);
}

/// 自分で決めた I・O・E の行があれば、そちら
#[test]
fn own_letters_win() {
    let e = |rows: &[&str]| exact(rows);
    assert_eq!(e(&["I=⟦0,1;1,0⟧", A, "⟦A,I;I,A⟧"]), r"\begin{pmatrix}1 & 2 & 0 & 1\\3 & 5 & 1 & 0\\0 & 1 & 1 & 2\\1 & 0 & 3 & 5\end{pmatrix}");
    says(&["I=⟦0,1;1,0⟧", "O=⟦0,0;0,0⟧", "⟦I,O;O,I⟧=⟦1,0,0,0;0,1,0,0;0,0,1,0;0,0,0,1⟧"], &["（偽）"]);
    says(&["I=⟦0,1;1,0⟧", "O=⟦0,0;0,0⟧", "⟦I,O;O,I⟧=⟦0,1,0,0;1,0,0,0;0,0,0,1;0,0,1,0⟧"], &["（真）"]);
    // I がスライダーなら、数の行列
    let slid = |v: f64| Sheet::new(&["⟦I,O;O,I⟧=⟦3,0;0,3⟧"]).set("line", true).param("I", v).param("O", 0.0).kind(0);
    assert!(slid(3.0).contains("（真）") && slid(1.0).contains("（偽）"), "{}", slid(3.0));
}

/// $I_n$ の n が文字のままなら、どの n でもを言う。スライダーなら、その値だけ
#[test]
fn letters_as_sizes() {
    let d = "@det ⟦O,I_(n);I_(n),O⟧";
    says(&[d], &["det = (−1)^n", "どの n でも"]);
    says(&[&format!("{d}=1")], &["（偽）", "n = 1 のとき"]);
    says(&["@det ⟦2I_(n),I_(n);I_(n),2I_(n)⟧"], &["det = 3^n"]);
    says(&["@tr ⟦I_(n),O;O,2I_(n)⟧"], &["tr = 3n"]);
    // 相手から大きさが決まる文字・同じでなければならない 2 つの文字
    says(&["⟦1,0;0,1⟧=I_(n)"], &["（真）", "n = 2 のときだけ"]);
    says(&["⟦1,0;0,2⟧=I_(n)"], &["（偽）", "n = 2 のときだけ"]);
    says(&["I_(m)I_(n)=I_(n)"], &["（真）", "m = n のときだけ"]);
    let at = |n: f64| Sheet::new(&[&format!("{d}=1")]).set("line", true).param("n", n).kind(0);
    assert!(at(2.0).contains("（真）") && at(3.0).contains("（偽）"), "{} {}", at(2.0), at(3.0));
}

/// 大きさがスライダー n で変わる行列（帯・三重対角・ブロック対角）を 2 → 3 → 2 と動かしても、前の行が残らない
#[test]
fn sizes_follow_the_slider_both_ways() {
    let band = "T=@matrixof(i,1,n;j,1,n)(@cases(2,i=j;-1,abs(i-j)=1;0))";
    for (rows, sizes) in [
        (vec![band, "T"], [2, 3]),
        (vec![band, "⟦T,O;O,T⟧"], [4, 6]),
        (vec![band, "⟦T,O;O,I_(n)⟧"], [4, 6]),
        (vec!["D=@matrixof(i,1,n;j,1,n)(@cases(i,i=j;0))", "D^(2)"], [2, 3]),
        (vec!["K=⟦I_(n),O;O,3I_(n)⟧", "K"], [4, 6]),
    ] {
        let at = |n: f64| {
            let mut p = graph_core::eval::Params::new();
            p.insert("n".into(), num_complex::Complex64::new(n, 0.0));
            let mut own = [rows[rows.len() - 1].to_string()];
            let _d = graph_core::generic::install(&rows.join("\n"), &mut own, &p).unwrap();
            let kind = Sheet::new(&rows).set("line", true).param("n", n).kind(rows.len() - 1);
            (graph_core::exact::evaluate(&own[0], &p).latex, kind)
        };
        let (two, three, again) = (at(2.0), at(3.0), at(2.0));
        assert_eq!(two, again, "{rows:?}");
        for ((latex, _), size) in [(two, sizes[0]), (three, sizes[1])] {
            assert_eq!(latex.matches(r"\\").count() + 1, size, "{rows:?}: {latex}");
            assert_eq!(latex.matches('&').count(), size * (size - 1), "{rows:?}: {latex}");
        }
    }
}

/// 成分の場合分け・δ の始めに番号の文字だけを書いても、番号（虚数単位 i・決めていない文字 k にしない。前は $\det$ が 0 になった）
#[test]
fn an_index_alone_in_a_case_is_the_index() {
    let det = |body: &str| exact(&[&format!("W=@matrixof(i,1,3;j,1,3)({body})"), "@det W"]);
    assert_eq!(det("@cases(i,i=j;0)"), "6");
    // 1·(2·3 − 1) − 1·3 = 2
    assert_eq!(det("@cases(j,i=j;1,abs(i-j)=1;0)"), "2");
    assert_eq!(exact(&["W=@matrixof(k,1,3;l,1,3)(k @cdiff(kl)+@cdiff(k,l+1))", "W"]), r"\begin{pmatrix}1 & 0 & 0\\1 & 2 & 0\\0 & 1 & 3\end{pmatrix}");
    // 中の Σ が使い直した文字は、Σ のもの: 行の番号によらず 1 + 2 = 3
    assert_eq!(exact(&["W=@matrixof(i,1,2;j,1,2)(@sum(i,1,2)i+j)", "W"]), r"\begin{pmatrix}4 & 5\\4 & 5\end{pmatrix}");
}

/// ⊗ の中の I は、同じ位置の行列と同じ大きさ。決まらなければ言う
#[test]
fn kronecker_sums_take_the_other_size() {
    let (a, b) = ("A=⟦1,2;0,4⟧", "B=⟦5,1,0;0,7,0;0,0,2⟧");
    let sum = "A⊗I+I⊗B";
    let note = "同じ位置に並ぶ行列と同じ大きさ";
    says(&[a, b, sum], &["6×6 の行列", note]);
    // 固有値は 1, 4 と 5, 7, 2 の和
    says(&[a, b, &format!("@eig({sum})")], &["λ = 3", "λ = 6", "λ = 8", "λ = 9", "λ = 11"]);
    says(&[a, b, &format!("K={sum}")], &[note]);
    undecided(&[a, "A⊗I"], &["大きさの決まらない行列"]);
    // 相手の大きさから決まる
    says(&[a, "A⊗I=⟦1,0,2,0;0,1,0,2;0,0,4,0;0,0,0,4⟧"], &["（真）"]);
    says(&[a, "I⊗A=⟦1,0,2,0;0,1,0,2;0,0,4,0;0,0,0,4⟧"], &["（偽）"]);
}
