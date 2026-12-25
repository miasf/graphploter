//! 剰余の集合 $G=\mathbb Z/n\mathbb Z$ を台にする文と部分集合（文書 42 の ST4）。答えは手計算。真と偽を対で。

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

#[track_caller]
fn says(s: &Sets, row: &str, word: &str) {
    let got = s.read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
    assert!(got.contains(word), "{row}: {got} に {word} が無い");
}

fn ring(n: u32) -> Sets {
    Sets::new().set("line=true").def(&format!("G=ℤ/{n}ℤ"))
}

const INVERSES: &str = "@forall(a∈G) (a≠0⇒ @exists(b∈G) ab=1)";
const ZERO_DIVISORS: &str = "@exists(a∈G) @exists(b∈G) (a≠0∧b≠0∧ab=0)";

#[test]
fn quantifiers_run_over_the_classes() {
    for (n, field) in [(2, true), (3, true), (4, false), (5, true), (6, false), (7, true), (9, false)] {
        truths(&ring(n), &[(INVERSES, field), (ZERO_DIVISORS, !field)]);
    }
    truths(&ring(6), &[
        ("@forall(a∈G) @exists(b∈G) a+b=0", true),
        ("@forall(a∈G) @exists(b∈G) 2b=a", false),
        ("@forall(a∈G) 6a=0", true),
        ("@forall(a∈G) 3a=0", false),
        ("@forall(a∈G) a^(3)=a", true),
        ("@forall(a∈G) a^(2)=a", false),
        ("@exists(a∈G) a=7", true),
        ("@exists(a∈G) 2a=7", false),
    ]);
    // 台の名前を付けずに書いても同じ
    truths(&Sets::new(), &[("@forall(a∈ℤ/6ℤ) 6a=0", true), ("@forall(a∈ℤ/6ℤ) 4a=0", false)]);
}

#[test]
fn subsets_and_sizes() {
    let s = ring(6);
    says(&s, "⦃a∣(a∈G)∧(2a=0)⦄", "2 個: 0, 3");
    says(&s, "⦃a∣(a∈G)∧(a^(2)=a)⦄", "4 個: 0, 1, 3, 4");
    says(&s, "⦃2a∣a∈G⦄", "3 個: 0, 2, 4");
    says(&s, "G∖⦃0⦄", "5 個: 1, 2, 3, 4, 5");
    assert_eq!(s.mesh("abs(G)").values()[5], 6.0);
    let u = s.def("U= ⦃a∣(a∈G)∧(@exists(b∈G) ab=1)⦄");
    says(&u, "U", "2 個: 1, 5");
    assert_eq!(u.mesh("abs(U)").values()[5], 2.0);
    truths(&u, &[("U⊆G", true), ("G⊆U", false), ("@forall(a∈U) @forall(b∈U) ab∈U", true), ("@forall(a∈U) @forall(b∈U) a+b∈U", false), ("⦃1,5⦄=U", true), ("⦃1,7⦄=U", false), ("U≠⦃1,5⦄", false), ("⦃1,11⦄=U", true)]);
}

#[test]
fn classes_written_with_brackets() {
    let s = ring(6).def("H=(⦃@gauss(0) , @gauss(2) , @gauss(4)⦄)");
    truths(&s, &[
        ("H⊆G", true),
        ("@forall(a∈H) @forall(b∈H) a+b∈H", true),
        ("@gauss(2) ∈G", true),
        ("@gauss(8) ∈H", true),
        ("@gauss(3) ∈H", false),
        ("@gauss(2) + @gauss(5) = @gauss(1)", true),
        ("@gauss(2) + @gauss(5) = @gauss(2)", false),
        ("@gauss(2) @gauss(3) = @gauss(0)", true),
    ]);
    let s = ring(6).def("K=(⦃@gauss(0) , @gauss(1) , @gauss(5)⦄)");
    truths(&s, &[("@forall(a∈K) @forall(b∈K) a+b∈K", false)]);
}

/// 短い書き方 $G^\times$ は、定義のまま書いた単元の集合と同じ
#[test]
fn units() {
    for (n, list) in [(5, "4 個: 1, 2, 3, 4"), (6, "2 個: 1, 5"), (8, "4 個: 1, 3, 5, 7"), (12, "4 個: 1, 5, 7, 11")] {
        let s = ring(n);
        says(&s, "G^(×)", list);
        says(&s, "⦃a∣(a∈G)∧(@exists(b∈G) ab=1)⦄", list);
        says(&Sets::new().set("line=true"), &format!("(ℤ/{n}ℤ)^(×)"), list);
        truths(&s, &[("G^(×)=⦃a∣(a∈G)∧(@exists(b∈G) ab=1)⦄", true), ("G^(×)=G∖⦃0⦄", n == 5), ("@forall(a∈G^(×)) @exists(b∈G^(×)) ab=1", true)]);
    }
    assert_eq!(ring(12).mesh("abs(G^(×))").values()[5], 4.0);
}

/// 束縛も角括弧も無い数の文と、整数の集合の文は、ふつうの整数のまま
#[test]
fn plain_integers_stay() {
    let s = ring(6).def("H=(⦃0,2,4⦄)");
    truths(&s, &[("2*3=0", false), ("2+5=1", false), ("@forall(a∈H) @forall(b∈H) a+b∈H", false), ("H⊆G", true), ("@forall(k∈⦃1,2⦄) 6k=0", false)]);
}

/// 法がスライダーでも、今の値で決まる
#[test]
fn a_slider_modulus() {
    for (n, field) in [(5.0, true), (6.0, false)] {
        let s = Sets::new().slider("n", n).def("G=ℤ/nℤ");
        truths(&s, &[(INVERSES, field)]);
        assert!(s.used_sliders(INVERSES).unwrap().contains(&"n".to_string()));
        assert_eq!(s.mesh("abs(G)").values()[5], n);
    }
}

/// 代表元の選び方で変わる計算は、断る
#[test]
fn what_depends_on_the_representative_is_refused() {
    let s = ring(6);
    for row in ["@forall(a∈G) a<6", "@exists(a∈G) a/2=1", "@exists(a∈G) 2^(a)=1", "@forall(a∈G) a^(-1)=a"] {
        let e = s.read(row).err().unwrap_or_else(|| panic!("{row} は断るはず"));
        assert!(e.contains("ℤ/6ℤ"), "{row}: {e}");
    }
    let e = s.def("K=ℤ/4ℤ").read("@forall(a∈G) @exists(b∈K) a+b=0").unwrap_err();
    assert!(e.contains("ℤ/4ℤ"), "{e}");
}
