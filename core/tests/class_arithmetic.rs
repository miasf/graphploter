//! 同値類の計算 $[3]^2=[1]$・$[2]+[3]=[1]$（文書 42）と、どの名前でも読む巡回の書き方。答えは手計算。真と偽を対で。

#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

#[track_caller]
fn truths(s: &Sets, rows: &[(&str, bool)]) {
    for (row, v) in rows {
        let got = s.read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
        assert!(got.contains(if *v { "（真）" } else { "（偽）" }), "{row}: {got}");
    }
}

fn modulo(n: u32) -> Sets {
    Sets::new().def(&format!("x∼y⇔mod((x)-(y),{n})=0"))
}

#[test]
fn powers_and_products() {
    truths(&modulo(4), &[
        ("@gauss(3) ^(2)= @gauss(1)", true),
        ("@gauss(3) ^(2)= @gauss(2)", false),
        ("@gauss(3) ^(2)≠ @gauss(2)", true),
        ("@gauss(2) + @gauss(3) = @gauss(1)", true),
        ("@gauss(2) + @gauss(3) = @gauss(2)", false),
        ("3 @gauss(3) - @gauss(1) = @gauss(0)", true),
        ("- @gauss(1) = @gauss(3)", true),
        ("- @gauss(1) = @gauss(1)", false),
        ("( @gauss(1) + @gauss(2) ) ^(2)= @gauss(1)", true),
    ]);
    truths(&modulo(6), &[("@gauss(2) @gauss(3) = @gauss(0)", true), ("@gauss(2) @gauss(3) = @gauss(1)", false)]);
    truths(&Sets::new().def("a∼b⇔5∣a-b"), &[("@gauss(2) @gauss(3) = @gauss(1)", true), ("@gauss(2) @gauss(3) = @gauss(0)", false)]);
    // 円周: 差が整数
    truths(&Sets::new().def("a∼b⇔a-b∈ℤ"), &[("@gauss(1/2) + @gauss(1/2) = @gauss(0)", true), ("@gauss(1/2) + @gauss(1/3) = @gauss(0)", false)]);
}

/// 法がスライダーでも、今の値で決まる
#[test]
fn the_modulus_may_be_a_slider() {
    let s = |n: f64| Sets::new().def("x∼y⇔mod((x)-(y),n)=0").slider("n", n);
    truths(&s(4.0), &[
        ("@gauss(5) = @gauss(1)", true),
        ("@gauss(5) = @gauss(2)", false),
        ("@gauss(3) + @gauss(2) = @gauss(1)", true),
        ("@forall(a∈ℤ) @gauss(a) ^(2)= @gauss(0) ∨ @gauss(a) ^(2)= @gauss(1)", true),
        ("@exists(a∈ℤ) @gauss(3) @gauss(a) = @gauss(1)", true),
    ]);
    truths(&s(5.0), &[("@gauss(5) = @gauss(1)", false), ("@gauss(3) + @gauss(2) = @gauss(1)", false), ("@forall(a∈ℤ) @gauss(a) ^(2)= @gauss(0) ∨ @gauss(a) ^(2)= @gauss(1)", false)]);
    truths(&s(6.0), &[("@exists(a∈ℤ) @gauss(3) @gauss(a) = @gauss(1)", false)]);
    // 関係 ∼ を使ったので、その中のスライダーが変われば計算し直す
    assert!(s(4.0).used("@gauss(5) = @gauss(1)").unwrap().contains(&"∼".to_string()));
}

/// 短い書き方と、定義のままの x ∼ y は同じ答え
#[test]
fn same_as_the_relation() {
    truths(&modulo(7), &[("@gauss(3) ^(2)+ @gauss(5) = @gauss(0)", true), ("3^(2)+5∼0", true), ("@gauss(3) ^(2)+ @gauss(4) = @gauss(0)", false), ("3^(2)+4∼0", false)]);
}

/// 余りの全部を調べて決める
#[test]
fn every_residue() {
    truths(&modulo(4), &[
        ("@forall(a∈ℤ) @gauss(a) ^(2)= @gauss(0) ∨ @gauss(a) ^(2)= @gauss(1)", true),
        ("@forall(a∈ℤ) @gauss(a) ^(2)= @gauss(1)", false),
        ("@forall(a∈ℤ) @forall(b∈ℤ) @gauss(a) + @gauss(b) = @gauss(b) + @gauss(a)", true),
    ]);
    truths(&modulo(7), &[("@exists(a∈ℤ) @gauss(3) @gauss(a)= @gauss(1)", true), ("@exists(a∈ℤ) @gauss(a) ^(2)= @gauss(3)", false)]);
    truths(&modulo(6), &[("@exists(a∈ℤ) @gauss(3) @gauss(a)= @gauss(1)", false), ("@exists(a∈ℤ) @gauss(5) @gauss(a)= @gauss(1)", true)]);
    // 類の外にも出る文字は、余りだけでは決まらない: a = 6 が例
    truths(&modulo(4), &[("@exists(a∈ℤ) @gauss(a) + @gauss(0) = @gauss(2) ∧a>5", true)]);
}

/// 代表元によらないと示せない計算は、断る
#[test]
fn not_well_defined() {
    let e = Sets::new().def("a∼b⇔a^(2)=b^(2)").error("@gauss(1) + @gauss(1) = @gauss(2)");
    assert!(e.contains("代表元の選び方によらない"), "{e}");
    let e = Sets::new().def("a∼b⇔a-b∈ℤ").error("@gauss(1/2) @gauss(2) = @gauss(1)");
    assert!(e.contains("掛け算が代表元"), "{e}");
    let e = modulo(4).error("@gauss(0.5) @gauss(2) = @gauss(1)");
    assert!(e.contains("0.5 は整数でありません"), "{e}");
}

/// 関係の行が無ければ、床関数のまま
#[test]
fn floors_stay() {
    truths(&Sets::new(), &[("@gauss(2.5) + @gauss(0.5) = @gauss(2.9)", true), ("@gauss(3) ^(2)= @gauss(1)", false)]);
    truths(&modulo(4), &[("@gauss(2.5) +1=3", true), ("@gauss(2.5) +1=7", false)]);
}

#[test]
fn cycles_under_any_name() {
    let s = Sets::new().def("s=(1 2)").def("r=(1 2 3)");
    truths(&s, &[("r s=s r^(2)", true), ("r s=s r", false), ("r^(3)=s^(2)", true)]);
    truths(&Sets::new(), &[("(1 2)(2 3)=(1 2 3)", true), ("(1 2)(2 3)=(1 3 2)", false), ("(1 2)=(2 1)", true)]);
    assert!(Sets::new().read("s=(1 2)").unwrap().contains("置換 (2, 1) = (1 2)"));
    assert!(Sets::new().read("(1 2)(2 3)").unwrap().contains("(1 2 3)"));
    // 数の積・組は、そのまま
    assert_eq!(Sets::new().read("s=(1)(2)").unwrap(), "パラメータ");
}
