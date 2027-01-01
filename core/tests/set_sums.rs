//! 集合の計算の主張と個数の記号 n(A)（`core/src/textbook/set_sums.rs`）。真と偽を対で

#[path = "common/view.rs"]
mod view;

use view::Sheet;

fn kind(rows: &str) -> String {
    let rows: Vec<&str> = rows.split(";;").collect();
    Sheet::new(&rows).set("line", true).read(rows.len() - 1).map(|l| l.kind).unwrap_or_else(|e| format!("誤り: {e}"))
}

fn check(defs: &str, rows: &[(&str, bool)]) {
    for (row, want) in rows {
        let k = kind(&format!("{defs};;{row}"));
        let head = if *want { "成り立つ（真）" } else { "成り立たない（偽）" };
        assert!(k.starts_with(head), "{defs};;{row}: {k}");
    }
}

/// 個数の記号 $n(A)$（高校の書き方）
#[test]
fn n_counts_the_elements() {
    check("A=(⦃1,2,3⦄);;B=(⦃2,3,4,5⦄)", &[
        ("n(A)=3", true),
        ("n(A)=4", false),
        ("n(A∪B)=5", true),
        ("n(A∩B)=3", false),
        ("n(A∪B)=n(A)+n(B)-n(A∩B)", true),
        ("n(A∪B)=n(A)+n(B)", false),
        ("n(⦃1,2,2⦄)=2", true),
        ("n(A∖B)=1", true),
    ]);
    // n を決めた一覧では、その n
    check("A=(⦃1,2,3⦄);;n(k)=k^(2)", &[("n(3)=9", true), ("n(3)=3", false)]);
}

/// 倍・和・差・積
#[test]
fn sums_of_named_sets() {
    check("A=(⦃1,2,3⦄);;B=(⦃2,3,4⦄)", &[
        ("2A=⦃2,4,6⦄", true),
        ("2A=⦃2,4⦄", false),
        ("A+B=⦃3,4,5,6,7⦄", true),
        ("A+B=⦃3,5,7⦄", false),
        ("A+A=2A", false),
        ("2A⊆A+A", true),
        ("{count} (A+B)=5", true),
        ("{count} (A+B)=6", false),
        ("n(A+B)=5", true),
        ("A-B=⦃-3,-2,-1,0,1⦄", true),
        // 元どうしの差の集合ではないが、差集合 A∖B と読むと成り立つ（second_reading/usual.rs。読みを注に書く）
        ("A-B= @fracpart(1)", true),
        ("A-B= @fracpart(2)", false),
        ("2A=B", false),
        ("A+1=B", true),
    ]);
    check("A=(⦃1,2⦄);;C= @fracpart(3)", &[("A*A=⦃1,2,4⦄", true), ("A*A=⦃1,4⦄", false), ("C+C=2C", true)]);
    check("A=⦃x∣x∈([0,1])⦄;;B=⦃x∣x∈([2,3])⦄", &[("A+B=⦃x∣x∈([2,4])⦄", true), ("A+B=⦃x∣x∈([2,5])⦄", false), ("A+A=2A", true), ("2A=A+A", true), ("2A=A+B", false)]);
    // 平面の集合どうしの和は、足す側の読みのまま
    check("K=(⦃(0,0),(1,0)⦄);;D=(⦃(0,0),(0,1)⦄)", &[("K+D=D+K", true), ("2K=⦃(0,0),(2,0)⦄", true), ("2K=⦃(0,0),(1,0)⦄", false)]);
}

/// 最小・最大を取る点と、値 1 つの等式
#[test]
fn places_of_the_extremes() {
    check("k=1", &[
        ("{argmin}_(x∈ℝ)(x-2)^(2)=2", true),
        ("{argmin}_(x∈ℝ)(x-2)^(2)=3", false),
        ("{argmin}_(x)(x-2)^(2)=2", true),
        ("{argmin}_(x∈ℝ)(x^(2)-1)^(2)=⦃-1,1⦄", true),
        ("{argmin}_(x∈ℝ)(x^(2)-1)^(2)=1", false),
        ("{argmax}_(x∈[0,3])x= @fracpart(3)", true),
    ]);
}

/// 転置を ' と書く本の書き方
#[test]
fn a_prime_is_the_transpose_of_a_matrix() {
    check("A= ⟦1,2;3,4⟧", &[("A'=⟦1,3;2,4⟧", true), ("A'=⟦1,2;3,4⟧", false), ("AA'=⟦5,11;11,25⟧", true), ("{Tr} (A)=5", true), ("{Tr} (AA)=5", false)]);
}

/// 区間 1 つの 1 次式だけの行 C=2A・-A+1 は、区間と長さを言う
#[test]
fn moved_intervals_say_what_they_are() {
    let a = "A=⦃x∣x∈([0,1])⦄";
    for (row, want) in [("C=2A", "長さ 2"), ("C=A+2", "長さ 1"), ("C=1-3A", "長さ 3"), ("2A", "長さ 2"), ("-A", "長さ 1")] {
        let k = kind(&format!("{a};;{row}"));
        assert!(k.contains(want), "{row}: {k}");
    }
    check(&format!("{a};;C=-2A+1"), &[("-1∈C", true), ("1.5∈C", false), ("0.5∈C", true), ("[-1,1]=C", true), ("[-1,2]=C", false)]);
    // 点の集合・整数の全体は今までどおり
    assert!(kind("A=(⦃1,2⦄);;C=2A").contains("2, 4"));
    // 「リスト」の読みを選んだ [1,2] は、区間ではなく 2 つの数
    for rows in [["L=[1,2]", "M=2L", "(L,M)"], ["L=[1,2]", "M=L^2", "(L,M+1)"]] {
        let k = Sheet::new(&rows).kind(2);
        assert!(k.contains("点"), "{rows:?}: {k}");
    }
    // スライダーの倍
    let k = Sheet::new(&[a, "C=kA"]).set("line", true).param("k", 3.0).kind(1);
    assert!(k.contains("長さ 3"), "{k}");
}
