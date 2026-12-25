//! 環の性質とイデアル（文書 42 の ST8 の 2）。短い書き方と、定義のままの行を対で。

#[path = "common/rings.rs"]
mod rings;

use rings::*;

fn ring(n: u32) -> Sets {
    page(&[&format!("R=ℤ/{n}ℤ")])
}

#[test]
fn special_elements_by_definition() {
    says(&ring(12), &[
        ("⦃a∣(a∈R)∧(@exists(b∈R) b≠0∧ab=0)⦄", "8 個: 0, 2, 3, 4, 6, 8, 9, 10"),
        ("⦃a∣(a∈R)∧(@exists(n∈ℕ) a^(n)=0)⦄", "2 個: 0, 6"),
        ("⦃e∣(e∈R)∧(e^(2)=e)⦄", "4 個: 0, 1, 4, 9"),
        ("R^(×)", "4 個: 1, 5, 7, 11"),
    ]);
    says(&ring(8), &[("⦃a∣(a∈R)∧(@exists(n∈ℕ) a^(n)=0)⦄", "4 個: 0, 2, 4, 6")]);
}

#[test]
fn domains_and_fields() {
    for (n, field) in [(2, true), (5, true), (13, true), (4, false), (6, false), (12, false), (1, false)] {
        let s = ring(n);
        truths(&s, &[("R は整域", field), ("R は体", field)]);
        // 定義のままの文と同じ
        if n > 1 {
            truths(&s, &[("@forall(a∈R) @forall(b∈R) ab=0⇒a=0∨b=0", field), ("@forall(a∈R) a≠0⇒ @exists(b∈R) ab=1", field)]);
        }
    }
    truths(&page(&[]), &[("ℤ/12ℤは整域", false), ("{vec_F}_7 は体", true)]);
    notes(&ring(12), &[("R は整域", "2·6 = 0"), ("R は体", "2 には、掛けて 1 になる元がありません")]);
}

#[test]
fn ideal_arithmetic() {
    let s = ring(12);
    says(&s, &[
        ("(4) in R", "3 個: 0, 4, 8"),
        ("(4,6) in R", "6 個: 0, 2, 4, 6, 8, 10"),
        ("(8) in R", "3 個: 0, 4, 8"),
        ("(4)+(6) in R", "6 個: 0, 2, 4, 6, 8, 10"),
        ("(2)(3) in R", "2 個: 0, 6"),
        ("(2)∩(3) in R", "2 個: 0, 6"),
        ("sqrt((4)) in R", "6 個: 0, 2, 4, 6, 8, 10"),
        ("(2)^(2) in R", "3 個: 0, 4, 8"),
    ]);
    truths(&s, &[
        ("(4)+(6)=(2) in R", true),
        ("(4)+(6)=(3) in R", false),
        ("(4)∩(6)=(0) in R", true),
        ("(4)∩(6)=(6) in R", false),
        ("sqrt((0))=(6) in R", true),
        ("(4)⊆(2) in R", true),
        ("(2)⊆(4) in R", false),
        // 丸括弧のイデアルが無ければ、類の等式
        ("3*4=0 in R", true),
        ("2*3=0 in R", false),
    ]);
}

#[test]
fn named_ideals_and_their_definitions() {
    let s = page(&["R=ℤ/12ℤ", "I=(4) in R", "J=(6) in R"]);
    says(&s, &[("I", "3 個: 0, 4, 8"), ("I+J", "6 個"), ("IJ", "1 個: 0"), ("1+I", "3 個: 1, 5, 9")]);
    truths(&s, &[
        ("I=⦃4r∣r∈R⦄", true),
        ("I=⦃3r∣r∈R⦄", false),
        ("I+J=⦃a+b∣a∈I,b∈J⦄", true),
        ("I+J=⦃ab∣a∈I,b∈J⦄", false),
        ("sqrt(I)=⦃a∣(a∈R)∧(@exists(n∈ℕ) a^(n)∈I)⦄", true),
        ("sqrt(I)=I", false),
        ("I∩J=⦃a∣(a∈I)∧(a∈J)⦄", true),
        ("I∩J=J", false),
        ("@forall(a∈I) @forall(r∈R) ra∈I", true),
        ("@forall(a∈I) @forall(b∈J) a+b∈I", false),
        ("I⊴R", true),
        ("I∪J⊴R", false),
        ("4∈I", true),
        ("5∈I", false),
        ("abs(R/I)=((abs(R))/(abs(I)))", true),
        ("abs(R/I)=abs(I)", false),
    ]);
    values(&s, &[("abs(I)", 3.0), ("abs(R/I)", 4.0)]);
    notes(&s, &[("I∪J⊴R", "和 10 が入っていません")]);
}

/// 丸括弧の数は、環が相手のときだけイデアル
#[test]
fn a_parenthesized_number_stays_a_number() {
    says(&ring(12), &[("I=(4)", "パラメータ")]);
    values(&ring(12), &[("(4)+(6)", 10.0), ("sqrt((4))", 2.0)]);
    refuses(&page(&["R=ℤ/12ℤ"]).slider("I", 4.0), &[("R/I", "I=(4) in")]);
    refuses(&ring(12), &[("R/⦃0,5⦄", "イデアルではない")]);
}

#[test]
fn quotient_rings() {
    let s = ring(12);
    says(&s, &[("R/(4)", "元 4 個の環。体ではない"), ("R/(3)", "元 3 個の体"), ("Q=R/(4)", "元 4 個"), ("R/(1)", "0 だけの環")]);
    truths(&s, &[("R/(3) は体", true), ("R/(4) は体", false), ("R/(2) は整域", true), ("R/(6) は整域", false)]);
    let s = page(&["R=ℤ/12ℤ", "Q=R/(4)"]);
    truths(&s, &[("@forall(a∈Q) 4a=0", true), ("@forall(a∈Q) 2a=0", false)]);
    let t = scene(&ring(12), "R/(4)");
    // 足し算と掛け算の表: 4×4 が 2 つと見出し、行は 4 コマ
    assert_eq!(t.cells.map(|c| c.texts.iter().filter(|t| !t.is_empty()).count()), Some(2 * (16 + 8 + 1)));
    assert_eq!(t.frames.map(|f| f.times.len()), Some(4));
}

/// 素・極大は、割った環が整域・体であることと同じ（右は別に計算する）
#[test]
fn prime_and_maximal() {
    for n in [6, 8, 12, 30] {
        let s = ring(n);
        for d in (1..=n).filter(|d| n % d == 0) {
            let prime = (2..d).all(|k| d % k != 0) && d > 1;
            truths(&s, &[
                (&format!("({d}) は R の素イデアル"), prime),
                (&format!("({d}) は R の極大イデアル"), prime),
                (&format!("R/({d}) は整域"), prime),
                (&format!("R/({d}) は体"), prime),
            ]);
        }
    }
    notes(&ring(12), &[("(4) は R の素イデアル", "2·2 = 4 は入っていますが、2 は入っていません"), ("(4) は R の極大イデアル", "間に (2)")]);
}

#[test]
fn the_lattice_of_ideals() {
    let s = ring(12);
    for row in ["⦃I∣I⊴R⦄", "⦃I∣I は R のイデアル⦄", "{ideals} (R)"] {
        says(&s, &[(row, "イデアル 6 個")]);
        let t = scene(&s, row);
        assert_eq!(t.frames.map(|f| f.times.len()), Some(6));
    }
    says(&s, &[("{Spec} R", "イデアル 2 個"), ("{Max} (R)", "イデアル 2 個"), ("⦃P∣P は R の素イデアル⦄", "イデアル 2 個")]);
    truths(&s, &[("{Spec} (R)={Max} (R)", true), ("{Spec} (R)={ideals} (R)", false), ("{Spec} (R)⊆{ideals} (R)", true)]);
    says(&ring(7), &[("⦃I∣I⊴R⦄", "イデアル 2 個")]);
    // 法のスライダー
    let s = page(&["R=ℤ/nℤ"]).slider("n", 16.0);
    says(&s, &[("⦃I∣I⊴R⦄", "イデアル 5 個")]);
    assert!(s.used_sliders("⦃I∣I⊴R⦄").unwrap().contains(&"n".to_string()));
}
