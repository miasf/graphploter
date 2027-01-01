//! 文字の範囲だけの行 $a>0$・$n\in\mathbb N$・$m\ne n$・$0<\theta<\pi$ を、下の積分・和・極限・関数の主張の条件にする（core/src/textbook/letter_conditions.rs）。
//! 教科書の定義そのままの $\Gamma(s)=\int_0^\infty t^{s-1}e^{-t}dt$・$B(p,q)=\dots$ と、サンプルの点検で見つかった読み違い。
//!
//! 表 `data/letter_conditions.txt` の 1 行は「答え | 行 ; 行 ; 調べる行」。答えは手計算（真・偽）。「調」は、正しいが示せない行で、偽と言わないことだけを見る。
//! 正しい行とほとんど同じ、間違った行を対で入れてある

#[path = "common/view.rs"]
mod view;

use view::Sheet;

fn kind(rows: &[&str]) -> String {
    told(Sheet::new(rows), rows.len() - 1)
}

fn told(sheet: Sheet, k: usize) -> String {
    graph_core::mesh::set_fixed_timing(true);
    match sheet.set("line", true).read(k) {
        Ok(l) => l.kind,
        Err(e) => format!("誤り: {e}"),
    }
}

#[test]
fn every_row_gets_the_right_answer() {
    let mut bad = Vec::new();
    let mut count = [0; 3];
    for line in include_str!("data/letter_conditions.txt").lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()) {
        let (want, rows) = line.split_once(" | ").expect("答え | 行");
        let rows: Vec<&str> = rows.split(" ; ").collect();
        let got = kind(&rows);
        let good = match want {
            "真" => got.contains("（真）") && !got.contains("（偽）"),
            "偽" => got.contains("（偽）") && !got.contains("（真）"),
            _ => !got.contains("（偽）"),
        };
        count[["真", "偽", "調"].iter().position(|w| *w == want).expect("真・偽・調")] += 1;
        if !good {
            bad.push(format!("{line}\n    {got}"));
        }
    }
    assert!(bad.is_empty(), "違う行が {} 個（真 {}・偽 {}・調 {}）:\n{}", bad.len(), count[0], count[1], count[2], bad.join("\n"));
}

/// 条件に合わない値は、例外とも反例とも言わない。条件が無ければ、今までどおり例外を言う
#[test]
fn excluded_values_are_not_exceptions() {
    let bare = kind(&["@int(x,0,2 pi)(sin ^(2)nx) = pi"]);
    assert!(bare.contains("（偽）") && bare.contains("n = 0"), "{bare}");
    let natural = kind(&["n∈ℕ", "@int(x,0,2 pi)(sin ^(2)nx) = pi"]);
    assert!(natural.contains("（真）"), "{natural}");
    // ℕ₀ は 0 を含む
    let from_zero = kind(&["n∈ℕ₀", "@int(x,0,2 pi)(sin ^(2)nx) = pi"]);
    assert!(from_zero.contains("（偽）"), "{from_zero}");
    // m≠n だけの行は、教科書のとおり自然数と読み、そう読んだことを書く。整数なら m = −n が残る
    let apart = kind(&["m≠n", "@int(x,0,2 pi)(sin mx sin nx) =0"]);
    assert!(apart.contains("（真）") && apart.contains("違う自然数"), "{apart}");
    let integers = kind(&["m,n∈ℤ", "m≠n", "@int(x,0,2 pi)(sin mx sin nx) =0"]);
    assert!(!integers.contains("（真）") && !integers.contains("m = n（"), "{integers}");
}

/// 条件を満たす値が無いときは、何でも真と言わない
#[test]
fn impossible_conditions_prove_nothing() {
    let got = kind(&["a>0", "a<0", "@int(x,0,1)(ax) =7"]);
    assert!(!got.contains("（真）"), "{got}");
}

/// 漸化式の項 |z₂₀| は、決めていない複素数でない（マンデルブロ集合の例の曲線）
#[test]
fn a_term_of_a_recurrence_is_not_a_free_letter() {
    let got = told(Sheet::new(&["z_(n+1)=z_(n)^(2)+x+iy", "abs(z_20)=2"]).param("z0", 0.0), 1);
    assert!(!got.contains("（偽）") && !got.starts_with("誤り"), "{got}");
    // 漸化式が無ければ、ふつうの文字
    assert!(kind(&["abs(z_20)=2"]).contains("（偽）"));
}

/// 写像 D:V→V を決めた行の下の D² = O は、「どの正方行列 D でも」の文でない
#[test]
fn a_linear_map_is_not_any_matrix() {
    let map = "@arrow D=⦃(p,y)∣((p,y)∈V×V)∧(y=p')⦄";
    for (row, want) in [("D^(3)=O", "（真）"), ("D^(2)=O", "（偽）")] {
        let got = kind(&["V= {polys} (ℝ,t,2)", map, row]);
        assert!(!got.contains("どの大きさの正方行列"), "{row}: {got}");
        assert!(got.starts_with("誤り") || got.contains(want), "{row}: {got}");
    }
}

/// 厳密値の積の中の和は、括弧に入れる（前は (1 − q)(1 + √…) が 1 − q√… + 1 と出た）
#[test]
fn sums_inside_a_product_keep_their_parentheses() {
    let g = "g(s)=sqrt((2)/(1+sqrt(1+30sin ^(2)(2s))))";
    let r = graph_core::exact_eval("((g(0.35)^(2)sin(0.7))/(1-((30)/(4))g(0.35)^(4)sin ^(2)(0.7)))", g, "", &[], "", 0.0);
    let latex = r.latex();
    assert!(latex.contains(r"\right)\left("), "{latex}");
    assert!((r.approx()[0] - 0.644217687237691).abs() < 1e-12, "{:?}", r.approx());
}

/// n = 1, 2, 3, … の行は、並びの定義でなく、下の公式の条件
#[test]
fn an_endless_list_of_integers_is_a_condition() {
    let whole = "@int(x,0,2 pi)(sin ^(2)nx) = pi";
    for list in ["n=[1,2,3,…]", "n=[1,2,…]", "n = [2, 3, …]"] {
        let got = kind(&[list, whole]);
        assert!(got.contains("（真）"), "{list}: {got}");
    }
    let got = kind(&["n=[0,1,2,…]", whole]);
    assert!(got.contains("（偽）"), "{got}");
    assert!(kind(&["n=[1,2,3,…]"]).contains("1 以上の整数"));
    // 1 ずつ増えない並びは、今までどおり
    assert!(kind(&["n=[1,3,5,…]", whole]).starts_with("誤り"));
}
