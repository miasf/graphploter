//! 有理数の列から実数を作る: コーシー列の同値 (a_n) ∼ (b_n) ⇔ lim (a_n − b_n) = 0 と、列の集まり ℚ^ℕ（文書 34 の NS6 の D）。答えは手計算。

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

fn cauchy() -> Sets {
    Sets::new()
        .def("(a_(n))∼(b_(n))⇔ @lim(n,∞) (a_(n)-b_(n))=0")
        // √3 の小数・2 進小数の切り捨て、√2 の切り捨て
        .def("a_(n)=((floor(10^(n) sqrt(3)))/(10^(n)))")
        .def("b_(n)=a_(n)+((1)/(n))")
        .def("c_(n)=((floor(2^(n) sqrt(3)))/(2^(n)))")
        .def("d_(n)=((floor(10^(n) sqrt(2)))/(10^(n)))")
}

#[test]
fn equivalent_sequences() {
    truths(&cauchy(), &[
        ("(a_(n))∼(b_(n))", true),
        ("(b_(n))∼(a_(n))", true),
        ("(a_(n))∼(a_(n))", true),
        ("(a_(n))∼(c_(n))", true),
        ("(a_(n))∼(d_(n))", false),
        ("(a_(n))∼(sqrt(3))", true),
        ("(a_(n))∼(sqrt(2))", false),
        ("(a_(n))∼(a_(n)+1)", false),
        ("(a_(n)+c_(n))∼(2sqrt(3))", true),
        // 番号の文字を変えても同じ
        ("(a_(k))∼(b_(k))", true),
        ("(a_(k))∼(d_(k))", false),
        // 一般項を直に書く
        ("(((1)/(n)))∼(((1)/(n^(2))))", true),
        ("(((1)/(n)))∼(1)", false),
        ("(((n+1)/(n)))∼(1)", true),
        // 差に極限が無い
        ("((-1)^(n))∼(1)", false),
        ("(n)∼(0)", false),
        ("(n)∼(n+1)", false),
        // 文の中・類
        ("(a_(n))∼(b_(n))∧(a_(n))∼(c_(n))", true),
        ("(a_(n))∼(b_(n))∧(a_(n))∼(d_(n))", false),
        ("(a_(n))∼(b_(n))⇒(a_(n))∼(d_(n))", false),
        ("¬((a_(n))∼(d_(n)))", true),
        ("@gauss((a_(n))) = @gauss((b_(n)))", true),
        ("@gauss((a_(n))) = @gauss((d_(n)))", false),
    ]);
}

/// 右辺は、ほかの文でもよい
#[test]
fn other_relations_of_sequences() {
    let same = Sets::new().def("(x_(k))≈(y_(k))⇔ @forall(k∈ℕ) x_(k)=y_(k)");
    truths(&same, &[("(2k)≈(k+k)", true), ("(2k)≈(k^(2))", false), ("(2n)≈(n+n)", true)]);
    let ratio = Sets::new().def("(a_(n))∼(b_(n))⇔ @lim(n,∞) ((a_(n))/(b_(n)))=1");
    truths(&ratio, &[("(n^(2)+n)∼(n^(2))", true), ("(2n)∼(n)", false)]);
}

#[test]
fn sets_of_sequences() {
    let s = cauchy().def("S=ℚ^(ℕ)").def("r_(n)=sqrt(n)").def("h_(n)=((1)/(n))");
    truths(&s, &[
        ("(a_(n))∈ℚ^(ℕ)", true),
        ("(b_(n))∈ℚ^(ℕ)", true),
        ("(a_(n))∈S", true),
        ("(r_(n))∈ℚ^(ℕ)", false),
        ("(r_(n))∉ℚ^(ℕ)", true),
        ("(a_(n))∉ℚ^(ℕ)", false),
        ("(r_(n))∈ℝ^(ℕ)", true),
        ("(h_(n))∈ℚ^(ℕ)", true),
        ("(h_(n))∈ℤ^(ℕ)", false),
        ("(n^(2))∈ℤ^(ℕ)", true),
        ("((-1)^(n))∈⦃-1,1⦄^(ℕ)", true),
        ("(n)∈⦃1,2⦄^(ℕ)", false),
    ]);
    let got = s.read("(h_(n))∈ℤ^(ℕ)").unwrap();
    assert!(got.contains("n = 2 の項が ℤ に入りません"), "{got}");
    for row in ["ℚ^(ℕ)", "S=ℚ^(ℕ)"] {
        let got = Sets::new().read(row).unwrap();
        assert!(got.contains("ℚ の数列の全部の集まり"), "{row}: {got}");
    }
}

/// 使った列・関係の名前（変わったら計算し直す）と、説明
#[test]
fn what_the_row_uses() {
    let used = cauchy().used("(a_(n))∼(b_(n))").unwrap();
    assert!(["∼", "a", "b"].iter().all(|n| used.iter().any(|u| u == n)), "{used:?}");
    let got = cauchy().read("(a_(n))∼(b_(n))⇔ @lim(n,∞) (a_(n)-b_(n))=0").unwrap();
    assert!(got.starts_with("∼ の定義（数列の関係。"), "{got}");
    let e = cauchy().error("(a_(n))∼(b_(k))");
    assert!(e.contains("番号の文字を決められません（n・k）"), "{e}");
}
