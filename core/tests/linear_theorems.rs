//! 文書 37 の LN8: 定理のつながり（同値な条件・階数の不等式・トレースの巡回・固有値のはさみ込み・行列の微分・整数の行列）。
//!
//! 文の答えは手計算で決めた表 `data/linear_theorems.tsv`（番号・分野・行（LaTeX）・答え・理由）。`data/linear_theorems.txt` は、その行を画面が
//! 計算エンジンの文に直したもの（同じ順。web の `latexLinearTheorems.test.ts` が、今の変換と同じかを見る）
#[path = "common/sets.rs"]
mod sets;

use graph_core::equation::Plot;
use graph_core::scene::{Scene, Write};
use sets::Sets;

#[test]
fn every_statement_gets_the_right_answer() {
    sets::check_table(include_str!("data/linear_theorems.tsv"), include_str!("data/linear_theorems.txt"));
}

fn read(defs: &[&str], row: &str) -> String {
    defs.iter().fold(Sets::new().set("line=true"), |s, d| s.def(d)).read(row).unwrap_or_else(|e| format!("誤り: {e}"))
}

fn scene(s: &Sets, row: &str) -> Scene {
    match s.plot(row) {
        Ok(Plot::Scene(s)) => *s,
        _ => panic!("{row}: 絵が無い"),
    }
}

/// 短い書き方と、定義のまま書いた行が、どの行列でも同じ答え
#[test]
fn short_words_agree_with_the_definitions() {
    let truth = |defs: &[&str], row: &str| {
        let k = read(defs, row);
        match (k.contains("（真）"), k.contains("（偽）")) { (true, false) => true, (false, true) => false, _ => panic!("{defs:?} {row}: {k}") }
    };
    for m in ["⟦2,1;1,3⟧", "⟦1,2;2,4⟧", "⟦0,0;0,0⟧", "⟦0,1;1,0⟧", "⟦2,3;3,4⟧", "⟦1/2,1;1,2⟧"] {
        let d = [&*format!("M={m}")];
        let want = truth(&d, "{invertible}(M)");
        for row in [
            "@det M≠0∧0=0",
            "@ker M=@fracpart(0)∧0=0",
            "Im M=ℝ^(2)∧0=0",
            "@forall(x∈[-∞,∞]×[-∞,∞]) Mx=0⇒x=0",
            "@forall(b∈[-∞,∞]×[-∞,∞]) @exists(x∈[-∞,∞]×[-∞,∞]) Mx=b",
            "@exists(B∈ℝ^(2×2)) MB=I∧BM=I",
        ] {
            assert_eq!(truth(&d, row), want, "{m}: {row}");
        }
    }
    // 整数の行列: 成分ごとに書いた行と
    for m in ["⟦2,1;1,1⟧", "⟦2,3;3,4⟧", "⟦2,0;0,1⟧", "⟦3,1;1,1⟧"] {
        let d = [&*format!("M={m}")];
        let parts = "(M^(-1))_(1,1)∈ℤ∧(M^(-1))_(1,2)∈ℤ∧(M^(-1))_(2,1)∈ℤ∧(M^(-1))_(2,2)∈ℤ".replace("(M^(-1))_(", "@submat(M^(-1),");
        let short = truth(&d, "M^(-1)∈ℤ^(2×2)");
        assert_eq!(truth(&d, &parts), short, "{m}");
        assert_eq!(truth(&d, "M^(-1)∈ℤ^(2×2)∧0=0"), short, "{m}");
        assert_eq!(truth(&d, "abs(@det M)=1"), short, "{m}");
        assert_eq!(truth(&d, "M^(-1)∉ℤ^(2×2)"), !short, "{m}");
    }
}

/// 固有値の番号: 大きい順に、重なりも数える。前からの読み（関数・スライダー・決めた名前）は変えない
#[test]
fn eigenvalues_are_numbered_from_the_largest() {
    let h = ["H=⟦2,0,0;0,5,0;0,0,2⟧"];
    for (row, want) in [("{lambda}_1(H)=5", "（真）"), ("{lambda}_2(H)=2", "（真）"), ("{lambda}_3(H)=2", "（真）"), ("{lambda}_2(H)=5", "（偽）"), ("{lambda}_(min)(H)={lambda}_3(H)", "（真）"), ("{lambda}_(max)(H)={lambda}_2(H)", "（偽）")] {
        assert!(read(&h, row).contains(want), "{row}: {}", read(&h, row));
    }
    assert!(read(&h, "{lambda}_4(H)=2").contains("3 個"), "{}", read(&h, "{lambda}_4(H)=2"));
    assert!(read(&["R=⟦0,-1;1,0⟧"], "{lambda}_1(R)=1").contains("実数でない固有値"));
    assert!(read(&["W=⟦1,2,3;0,1,4⟧"], "{lambda}_1(W)=1").contains("正方行列"));
    // 数を渡す関数の定義は、関数のまま
    let line = "{lambda}_1(t)=t^(2)";
    assert!(read(&[line], line).contains("定義"), "{}", read(&[line], line));
    let s = Sets::new().def("{lambda}_1(x)=x^2").def("H=⟦2,1;1,3⟧");
    assert!(s.read("{lambda}_1(3)=9").unwrap().contains("（真）"));
}

/// 決めていない文字: 行列の成分にあるときだけ、どの値でも成り立つかを答える。行に書いた決めていない文字は、今までどおり知らせる
#[test]
fn letters_are_answered_only_inside_matrices() {
    let x = ["X=⟦a,b;b,d⟧", "A=⟦2,1;1,3⟧"];
    let k = read(&x, "@det X=a d-b^(2)");
    assert!(k.contains("（真）。どの a、b、d でも"), "{k}");
    let k = read(&x, "@det X=a d+b^(2)");
    assert!(k.contains("（偽）。反例"), "{k}");
    assert!(read(&x, "@det A=k").contains("k = 5 のとき"), "{}", read(&x, "@det A=k"));
    assert!(read(&x, "@det X=k").starts_with("誤り: 変数"), "{}", read(&x, "@det X=k"));
    // 逆行列のある値についてだけ言う
    let k = read(&["X=⟦a,b;c,d⟧", "H=⟦1,0;0,2⟧"], "D(X^(-1)) @gauss(H)=-X^(-1)H X^(-1)");
    assert!(k.contains("（真）") && k.contains("両辺が決まるどの"), "{k}");
}

/// 微分で動かす行列が 1 つに決まらない行は、わけを言って断る
#[test]
fn derivatives_need_one_moving_matrix() {
    let d = ["A=⟦1,2;3,4⟧", "B=⟦0,1;1,1⟧", "H=⟦1,0;0,2⟧"];
    let k = read(&d, "D(A B) @gauss(H)=H B");
    assert!(k.contains("A・B のどれで微分するか"), "{k}");
    // ふつうの床関数は、今までのまま
    assert!(read(&[], "@gauss(2.5)=2").contains("（真）"));
}

/// 表の図: つかめる列は、行に書いた数かスライダーに書き戻す
#[test]
fn columns_can_be_grabbed() {
    let s = Sets::new().def("A=⟦2,-1;1,3⟧").set("linalg=equiv");
    let g = scene(&s, "A=⟦2,-1;1,3⟧");
    assert_eq!(g.arrows.len(), 2);
    assert_eq!(g.handles.iter().map(|h| h.write.clone()).collect::<Vec<_>>(), [[Write::Number(0), Write::Number(2), Write::None], [Write::Number(1), Write::Number(3), Write::None]]);
    assert!(g.kind.contains("同値な 8 つの条件"), "{}", g.kind);
    let s = Sets::new().def("A=⟦2,a;1,3⟧").slider("a", 6.0);
    let g = scene(&s, "{invertible}(A)");
    assert_eq!(g.handles.iter().map(|h| h.write.clone()).collect::<Vec<_>>(), [[Write::Param("a".into()), Write::None, Write::None]]);
    assert!(g.kind.contains("（偽）"), "{}", g.kind);
    assert_eq!(s.used_sliders("{invertible}(A)").unwrap(), ["a"]);
    assert_eq!(s.used("{invertible}(A)").unwrap(), ["A"]);
    // ⚙ を入れなければ、行列の行は今までの図
    assert!(!matches!(Sets::new().def("A=⟦2,1;1,3⟧").plot("A=⟦2,1;1,3⟧"), Ok(Plot::Scene(_))));
}

/// 断るときは、何が足りないかを言う
#[test]
fn refusals_say_what_is_missing() {
    let e = |defs: &[&str], row: &str| defs.iter().fold(Sets::new(), |s, d| s.def(d)).error(row);
    assert!(e(&["k=3"], "{invertible}(k)").contains("行列ではありません"));
    assert!(e(&["A=⟦x,1;1,2⟧"], "{invertible}(A)").contains("数とスライダー"));
    assert!(e(&["A=⟦i,1;1,2⟧"], "{invertible}(A)").contains("数とスライダー"));
}

/// スライダーの入った行列の文は、そのスライダーを使ったと数える（数えないと、画面で動かしても前の答えが残る）
#[test]
fn sliders_inside_matrices_are_counted() {
    let s = Sets::new().def("N=⟦2,k;1,2⟧").slider("k", 3.0).set("line=true");
    for row in ["abs(@det N)=1", "N^(-1)∈ℤ^(2×2)", "@det N≠0⇔@ker N=@fracpart(0)", "{lambda}_1(N)<=5", "@rank N+@dim@ker N=2", "{invertible}(N)", "@forall(x∈[-∞,∞]×[-∞,∞]) Nx=0⇒x=0"] {
        assert!(s.read(row).unwrap().contains("（真）"), "{row}: {:?}", s.read(row));
        assert_eq!(s.used_sliders(row).unwrap(), ["k"], "{row}");
    }
    // 行列式が 0 になっても、整数の行列への所属の行は誤りにならない
    let s = s.slider("k", 4.0);
    for row in ["N^(-1)∈ℤ^(2×2)", "N^(-1)∉ℤ^(2×2)"] {
        let k = s.read(row).unwrap();
        assert!(k.contains("（偽）") && k.contains("左辺に値がありません"), "{row}: {k}");
        assert_eq!(s.used_sliders(row).unwrap(), ["k"], "{row}");
    }
}

/// 答えに、行列の中のスライダーの今の値を書く。スライダーがまだ無ければ、その名前の誤り（画面が、届くまで赤字を出さずに待つ）
#[test]
fn answers_say_which_slider_value_they_are_for() {
    let at = |row: &str, a: &str| Sets::new().set("line=true").slider("a", a.parse().unwrap()).def("A=⟦2,a;1,2⟧").read(row).unwrap_or_else(|e| format!("誤り: {e}"));
    for row in ["{invertible}(A)", "@det A≠0⇔@ker A=@fracpart(0)", "@rank A=2⇔@det A=3", "@det A≠0⇔@det A=3", "A^(-1)∈ℚ^(2×2)"] {
        let k = at(row, "1");
        assert!(k.starts_with("成り立つ（真）") && k.contains("（a = 1 のとき）"), "{row}: {k}");
    }
    let k = at("{invertible}(A)", "4");
    assert!(k.starts_with("成り立たない（偽）") && k.contains("（a = 4 のとき）"), "{k}");
    let k = read(&["A=⟦2,a;1,2⟧"], "{invertible}(A)");
    assert!(k.contains("変数 'a' はここでは使えません"), "{k}");
}
