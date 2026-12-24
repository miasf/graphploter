//! フォン・ノイマンの自然数と、段で作る集合の集合（文書 34 の NS5）。答えは手計算: v_n = {v_0, …, v_{n−1}}。
//!
//! 文は、画面が送る形（`latexToSetText`）で書く

#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

/// 段の書き方 2 通り: 直に書く・自作の定義 s を通す
fn both() -> [Sets; 2] {
    let base = || Sets::new().def("s(A)=A∪⦃A⦄").def("v_0=∅");
    [base().def("v_(n+1)=v_(n)∪⦃v_(n)⦄"), base().def("v_(n+1)=s(v_(n))")]
}

#[track_caller]
fn truths(s: &Sets, rows: &[(&str, bool)]) {
    for (row, v) in rows {
        let got = s.read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
        assert!(got.contains(if *v { "（真）" } else { "（偽）" }), "{row}: {got}");
    }
}

#[test]
fn stages_are_the_numerals() {
    for s in both() {
        truths(&s, &[
            ("v_1=(⦃∅⦄)", true),
            ("v_2=(⦃∅,⦃∅⦄⦄)", true),
            ("v_3=(⦃v_0,v_1,v_2⦄)", true),
            ("v_3=(⦃∅,⦃∅⦄,⦃∅,⦃∅⦄⦄⦄)", true),
            ("v_3=(⦃∅,⦃∅⦄⦄)", false),
            ("v_2=v_3", false),
            ("abs(v_0)=0", true),
            ("abs(v_4)=4", true),
            ("abs(v_5)=4", false),
            ("v_2∈v_3", true),
            ("v_3∈v_2", false),
            ("v_3∈v_3", false),
            ("∅∈v_3", true),
            ("v_2⊆v_3", true),
            ("v_3⊆v_2", false),
            ("v_2⊊v_3", true),
            ("v_3∩v_2=v_2", true),
            ("@cupof v_4=v_3", true),
            ("@cupof ⦃v_1,v_3⦄=v_3", true),
            ("@capof(v_3∖v_1)=v_1", true),
        ]);
        assert!(s.read("v_3").unwrap().contains("3 個: ∅, {∅}, {∅, {∅}}"), "{:?}", s.read("v_3"));
        assert!(s.read("v_3∖v_2").unwrap().contains("1 個: {∅, {∅}}"), "{:?}", s.read("v_3∖v_2"));
    }
}

/// 範囲の中の文字を集合として動かす
#[test]
fn sentences_about_the_numerals() {
    for s in both() {
        truths(&s, &[
            // 推移的・∈ で一列に並ぶ
            ("@forall(x∈v_4) x⊆v_4", true),
            ("@forall(x∈v_4) @forall(y∈v_4) (x∈y∨x=y∨y∈x)", true),
            ("@forall(x∈v_4) @forall(y∈v_4) (x∈y∨y∈x)", false),
            ("@exists(x∈v_4) x∉v_3", true),
            ("@forall(x∈v_3) s(x)∈v_4", true),
            ("@forall(x∈v_3) s(x)∈v_3", false),
            // 終わりの無い範囲
            ("@forall(m∈(ℤ∩[0,∞))) @forall(n∈(ℤ∩[0,∞))) (m<n⇔v_(m)∈v_(n))", true),
            ("@forall(m∈(ℤ∩[0,∞))) @forall(n∈(ℤ∩[0,∞))) (m<n⇔v_(m)⊆v_(n))", false),
            ("@forall(n∈(ℤ∩[0,∞))) abs(v_(n))=n", true),
            ("@forall(n∈(ℤ∩[0,∞))) abs(v_(n+1))=n", false),
            ("@forall(n∈(ℤ∩[0,∞))) v_(n+1)=v_(n)∪⦃v_(n)⦄", true),
        ]);
    }
}

/// 全部の集合 ω の 3 つの書き方
#[test]
fn omega_three_ways() {
    let least = "@capof ⦃I∣∅∈I∧ @forall(x∈I) s(x)∈I⦄";
    for omega in ["⦃v_(n)∣n∈(ℤ∩[0,∞))⦄", "@bigcup(n; 0<=n<=∞) v_(n)", least, "@capof(⦃J⊆K∣∅∈J∧ @forall(x∈J) x∪⦃x⦄∈J⦄)"] {
        for s in both() {
            let s = s.def(&format!("{{omega}} = {omega}"));
            truths(&s, &[
                ("∅∈ {omega}", true),
                ("v_5∈ {omega}", true),
                ("s(s(∅))∈ {omega}", true),
                ("v_3⊆ {omega}", true),
                ("⦃⦃∅⦄⦄∈ {omega}", false),
                ("{omega} ∈ {omega}", false),
                ("@forall(x∈{omega}) s(x)∈ {omega}", true),
                ("@forall(x∈{omega}) x⊆ {omega}", true),
                ("@exists(x∈{omega}) s(x)=∅", false),
                ("@forall(x∈{omega}) @forall(y∈{omega}) (s(x)=s(y)⇒x=y)", true),
                ("∅∈ {omega}∖⦃∅⦄", false),
                ("v_1∈ {omega}∖⦃∅⦄", true),
                ("@cupof({omega})={omega}", true),
            ]);
            assert!(s.read("{omega}").unwrap().contains("フォン・ノイマンの自然数"), "{omega}: {:?}", s.read("{omega}"));
        }
    }
}

/// s が違えば、フォン・ノイマンの自然数とは読まない（ツェルメロの {x}）
#[test]
fn other_successors() {
    let z = Sets::new().def("t(A)=⦃A⦄").def("z_0=∅").def("z_(n+1)=t(z_(n))");
    // 同じ形の輪は、段の上限なしに深くなる（文は途中まで）
    assert!(z.read("z_40").unwrap().contains("1 個"));
    truths(&z, &[("z_2=(⦃⦃∅⦄⦄)", true), ("z_1∈z_2", true), ("z_1∈z_3", false), ("abs(z_3)=1", true), ("abs(z_3)=3", false)]);
    // 累積階層 V_{n+1} = 𝒫(V_n): 0, 1, 2, 4, 16, 65536 個
    let v = Sets::new().def("V_0=∅").def("V_(n+1)={cal_P}(V_(n))");
    truths(&v, &[("abs(V_4)=16", true), ("abs(V_5)=65536", true), ("V_2∈V_3", true), ("V_3⊆V_4", true), ("V_4⊆V_3", false), ("⦃⦃∅⦄⦄∈V_3", true)]);
}

/// 名前を 1 つずつ付けても同じ
#[test]
fn numerals_one_by_one() {
    let s = Sets::new().def("a=∅").def("b=(a∪⦃a⦄)").def("c=(b∪⦃b⦄)").def("d=(c∪⦃c⦄)");
    truths(&s, &[("a∈d", true), ("c∈d", true), ("d∈c", false), ("c=(⦃a,b⦄)", true), ("abs(d)=3", true), ("@forall(x∈d) x⊆d", true)]);
}

/// 数の集合の漸化式は、今までどおり
#[test]
fn number_sets_stay() {
    let s = Sets::new().def("C_0=[0,1]").def("C_(n+1)=((1)/(3))C_(n)∪(((2)/(3))+((1)/(3))C_(n))");
    truths(&s, &[("(1)/(4)∈C_3", true), ("(1)/(2)∈C_1", false)]);
}

/// ⋃F・⋂F は、数の集合の集まりでも
#[test]
fn union_of_a_family() {
    let s = Sets::new().def("F=⦃([0,1]),([2,3])⦄");
    truths(&s, &[("((5)/(2))∈ @cupof F", true), ("((3)/(2))∈ @cupof F", false), ("1∈ @capof ⦃([0,1]),([1,3])⦄", true), ("2∈ @capof ⦃([0,1]),([1,3])⦄", false)]);
}
