//! $\mathbb Q(\sqrt d)$ の計算と、体を変えた根の集合 $V_K(f)$（文書 42 の ST8 の 5）。答えは手計算。

#[path = "common/rings.rs"]
mod rings;

use rings::*;

#[test]
fn quadratic_numbers() {
    let s = page(&["K=ℚ( sqrt(2))"]);
    says(&s, &[
        ("((1)/(3+ sqrt(2))) in K", "3/7 − (1/7)√2"),
        ("(1+ sqrt(2))^(5) in K", "41 + 29√2"),
        ("conj(3+ sqrt(2)) in K", "3 − √2"),
        ("sqrt(8) in K", "2√2"),
        ("(1+ sqrt(2))(1- sqrt(2)) in K", "値 −1"),
    ]);
    values(&s, &[("N(3+ sqrt(2)) in K", 7.0), ("N_(K/ℚ)(3+ sqrt(2))", 7.0), ("{Tr}_(K/ℚ)(3+ sqrt(2))", 6.0), ("N_(K/ℚ)(1+ sqrt(2))", -1.0)]);
    truths(&s, &[
        ("(1+ sqrt(2))(1- sqrt(2))=-1 in K", true),
        ("(1+ sqrt(2))(1- sqrt(2))=1 in K", false),
        ("((1)/(1+ sqrt(2)))= sqrt(2)-1 in K", true),
        ("((1)/(1+ sqrt(2)))= sqrt(2)+1 in K", false),
    ]);
    refuses(&s, &[("sqrt(3) in K", "元ではありません"), ("((1)/( sqrt(2)- sqrt(2))) in K", "0 には逆元がありません")]);
}

#[test]
fn other_square_roots() {
    says(&page(&[]), &[
        ("((1)/(1+ sqrt(-1))) in ℚ( sqrt(-1))", "1/2 − (1/2)√(−1)"),
        ("((1+ sqrt(5))/(2))^(2) in ℚ( sqrt(5))", "3/2 + (1/2)√5"),
    ]);
    values(&page(&[]), &[("N_(ℚ( sqrt(5))/ℚ)(((1+ sqrt(5))/(2)))", -1.0)]);
    refuses(&page(&[]), &[("1+ sqrt(4) in ℚ( sqrt(4))", "平方数"), ("2 in ℚ( sqrt(1))", "平方数")]);
    // d と係数のスライダー
    let s = |d: f64| page(&[]).slider("d", d).slider("a", 1.5);
    says(&s(3.0), &[("(a+ sqrt(d))^(2) in ℚ( sqrt(d))", "21/4 + 3√3")]);
    refuses(&s(9.0), &[("(a+ sqrt(d))^(2) in ℚ( sqrt(d))", "平方数")]);
    let t = scene(&s(3.0), "a+ sqrt(d) in ℚ( sqrt(d))");
    assert_eq!(t.labels.len(), 2);
}

/// 体を書かない今までの行は、小数・集合のまま
#[test]
fn rows_without_a_field_stay() {
    says(&page(&[]), &[("ℚ( sqrt(2))", "稠密")]);
    values(&page(&["N(x)=x^(2)"]), &[("N(3)", 9.0)]);
    values(&page(&["V(x)=x^(2)"]), &[("V(3)", 9.0)]);
}

#[test]
fn zero_sets_over_different_fields() {
    let s = page(&[]);
    says(&s, &[
        ("V_(ℚ)(x^(2)-2)", "∅（0 個）"),
        ("V_(ℝ)(x^(2)-2)", "{−√2, √2}（2 個）"),
        ("V_(ℂ)(x^(2)+1)", "{−i, i}（2 個）"),
        ("V_(ℝ)(x^(2)+1)", "∅（0 個）"),
        ("V_({vec_F}_5)(x^(2)+1)", "{2, 3}（2 個）"),
        ("V_({vec_F}_7)(x^(2)+1)", "∅（0 個）"),
        ("V_({vec_F}_7)(x^(2)-2)", "{3, 4}（2 個）"),
        ("V_(ℚ)((x-1)^(2)(2x+3))", "{−3/2, 1}（2 個）"),
        ("V_({vec_F}_5)(y^(2)-x^(3)-x-1)", "8 個"),
    ]);
    // 定義のままの集合と同じ
    truths(&s, &[
        ("V_({vec_F}_5)(x^(2)+1)=⦃x∣(x∈{vec_F}_5)∧(x^(2)+1=0)⦄", true),
        ("V_({vec_F}_5)(x^(2)+1)=⦃x∣(x∈{vec_F}_5)∧(x^(2)-1=0)⦄", false),
        ("abs(V_({vec_F}_5)(x^(2)+1))=2", true),
        ("abs(V_({vec_F}_7)(x^(2)+1))=2", false),
    ]);
    says(&page(&["K= {vec_F}_2 @gauss(t) /(t^(2)+t+1)"]), &[("V_(K)(x^(2)+x+1)", "2 個: {t, t + 1}")]);
    refuses(&s, &[("V_(ℚ)(2)", "根がありません"), ("V_({vec_F}_5)(((x)/(5))+1)", "単元でない")]);
    let t = scene(&s, "V_({vec_F}_5)(x^(2)+1)");
    assert_eq!(t.labels.len(), 4);
    assert!(t.frames.is_some());
}
