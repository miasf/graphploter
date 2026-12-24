//! 実数を作る: デデキントの切断の集まり D = {A ⊆ ℚ ∣ …}（文書 34 の NS6 の D）。答えは手計算。
//!
//! 切断は、∅ でも ℚ でもなく、下に閉じていて、最大元の無い有理数の集合

#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

const DOWN: &str = "@forall(x∈A) @forall(y∈ℚ) (y<x⇒y∈A)";
const NO_MAX: &str = "@forall(x∈A) @exists(y∈A) x<y";

/// 切断の集まり（条件の書き方・順番を変えて）
fn cuts() -> [Sets; 4] {
    [
        format!("D= ⦃A⊆ℚ∣A≠∅, A≠ℚ, {DOWN}, {NO_MAX}⦄"),
        format!("D=⦃A∣(A⊆ℚ)∧({DOWN}, {NO_MAX}, A≠∅, A≠ℚ)⦄"),
        format!("D=⦃A⊂ℚ∣A≠∅∧A≠ℚ∧({DOWN})∧({NO_MAX})⦄"),
        format!("D=⦃X⊆ℚ∣X≠∅, X≠ℚ, {}, {}⦄", DOWN.replace('A', "X"), NO_MAX.replace('A', "X")),
    ]
    .map(|d| Sets::new().def(&d))
}

#[track_caller]
fn truths(s: &Sets, rows: &[(&str, bool)]) {
    for (row, v) in rows {
        let got = s.read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
        assert!(got.contains(if *v { "（真）" } else { "（偽）" }), "{row}: {got}");
    }
}

#[test]
fn members_of_the_cuts() {
    for s in cuts() {
        let s = s.def("L= ⦃q∣(q∈ℚ)∧(q<0∨q^(2)<3)⦄").def("M=⦃q∣(q∈ℚ)∧(q<=1)⦄");
        truths(&s, &[
            ("L∈D", true),
            ("L∉D", false),
            ("M∈D", false),
            ("M∉D", true),
            ("ℚ∈D", false),
            ("∅∈D", false),
            ("⦃q∣(q∈ℚ)∧(q<1)⦄∈D", true),
            ("⦃q∣(q∈ℚ)∧(q<=1)⦄∈D", false),
            ("⦃q∣(q∈ℚ)∧(q<-1/3)⦄∈D", true),
            // 端が無理数なら、≤ でも最大元は無い
            ("⦃q∣(q∈ℚ)∧(q<=sqrt(3))⦄∈D", true),
            ("⦃q∣(q∈ℚ)∧(q<pi)⦄∈D", true),
            ("⦃q∣(q∈ℚ)∧(q^(3)<2)⦄∈D", true),
            ("⦃q∣(q∈ℚ)∧(q<0∨q^(2)<4)⦄∈D", true),
            ("⦃q∣(q∈ℚ)∧(q<0∨q^(2)<=4)⦄∈D", false),
            // 下に閉じていない
            ("⦃q∣(q∈ℚ)∧(q^(2)<3)⦄∈D", false),
            ("⦃q∣(q∈ℚ)∧(q>1)⦄∈D", false),
            ("⦃q∣(q∈ℚ)∧(q<0∨(1<q∧q<2))⦄∈D", false),
            // ℚ の部分集合でない・有限・整数だけ
            ("⦃q∣(q∈ℝ)∧(q<1)⦄∈D", false),
            ("⦃0,1⦄∈D", false),
            ("ℤ∈D", false),
            ("3∈D", false),
        ]);
    }
}

/// 偽なら、破れた条件と、そのときの数を言う
#[test]
fn reasons() {
    let [s, ..] = cuts();
    for (row, word) in [
        ("⦃q∣(q∈ℚ)∧(q<=1)⦄∈D", "条件「∀x∈A ∃y∈A x < y」が成り立ちません（x = 1 のとき）"),
        ("ℚ∈D", "条件「A ≠ ℚ」が"),
        ("∅∈D", "条件「A ≠ ∅」が"),
        ("⦃q∣(q∈ℚ)∧(q>1)⦄∈D", "条件「∀x∈A ∀y∈ℚ (y < x ⇒ y ∈ A)」が成り立ちません（x = 2、y = 1 のとき）"),
        ("⦃q∣(q∈ℝ)∧(q<1)⦄∈D", "ℚ の部分集合ではありません（無理数"),
        ("3∈D", "3 は集合ではありません"),
    ] {
        let got = s.read(row).unwrap();
        assert!(got.contains(word), "{row}: {got}");
    }
    let row = s.read("D").unwrap();
    assert!(row.contains("ℚ の部分集合を、条件で選んだもの") && row.contains("集合の集合"), "{row}");
}

/// ほかの集まり: 最小元の無い集合・上に有界な集合・0 を含む集合・1 を足して閉じた集合
#[test]
fn other_families() {
    let s = Sets::new()
        .def("U=⦃A⊆ℝ∣@forall(x∈A) @exists(a∈A) a<x⦄")
        .def("B=⦃A⊆ℝ∣@exists(m) @forall(x∈A) x<=m⦄")
        .def("Z=⦃A⊆ℝ∣0∈A⦄")
        .def("I=⦃K⊆ℝ∣0∈K, @forall(x∈K) x+1∈K⦄");
    truths(&s, &[
        // 名前の無い (0,1) は、部分集合の集まりの前では開区間
        ("(0,1)∈U", true),
        ("[0,1)∈U", false),
        ("(0,1]∈U", true),
        ("(0,1)∪⦃-1⦄∈U", false),
        ("(0,1)∈B", true),
        ("[0,∞)∈B", false),
        ("(-∞,5]∈B", true),
        ("ℝ∈B", false),
        ("[0,1]∈Z", true),
        ("(0,1]∈Z", false),
        ("[0,∞)∈I", true),
        ("[0,5]∈I", false),
        ("ℝ∈I", true),
        ("[1,∞)∈I", false),
        ("Z⊆{cal_P}(ℝ)", true),
        ("Z=Z", true),
    ]);
}

/// 決められないときは、理由を言う（真とも偽とも言わない）
#[test]
fn undecided_with_a_reason() {
    let s = Sets::new().def("W=⦃A⊆ℝ∣@forall(x∈A) sin(x)+2^(x)∈A⦄");
    let got = s.read("[0,9]∈W").unwrap();
    assert!(!got.contains("（真）") || got.contains("決められません"), "{got}");
    let e = got.contains("決められません（条件「") || got.contains("（偽）");
    assert!(e, "{got}");
}

/// 打っている途中の文で落ちない
#[test]
fn unfinished_rows() {
    let s = Sets::new().def("D=⦃A⊆ℚ∣A≠∅⦄").def("(a,b)∼(c,d)⇔a+d=b+c").def("(a_(n))∼(b_(n))⇔@lim(n,∞)(a_(n)-b_(n))=0").def("M((a,b),(c,d))=(a+c,b+d)").def("R=ℝ @gauss(X) /(X^(2)+1)");
    for row in [
        "⦃x∣@existsRANGE x=t^2⦄", "⦃A⊆ℚ∣@forall⦄", "⦃A⊆ℚ∣@forall(x∈A)⦄", "⦃A⊆ℚ∣@forall(x∈A) @exists⦄", "⦃A⊆ℚ∣@forall(x∈A) (x<1),⦄", "⦃A⊆ℚ∣A≠⦄", "⦃A⊆ℚ∣⦄",
        "@capof", "@capof ⦃K⊆ℝ∣⦄", "@capof ⦃K⊆ℝ∣0∈K,⦄", "@capof ⦃K⊆ℝ∣@forall⦄", "@capof ⦃K⊆ℝ∣0∈K, @forall(x∈K)⦄", "@capof ⦃K⊆ℝ∣0∈K, @forall(x∈K) x+∈K⦄",
        "⦃1,2,3,…", "⦃…⦄", "⦃…,…⦄", "⦃1,,2,…⦄", "⦃±,±1,±2,…⦄", "A=⦃1,2,3,…", "∈⦃1,2,3,…⦄",
        "[(1,3)]=", "=[(1,3)]", "@gauss((1,3)) =", "@gauss((1,3)) = @gauss()", "@gauss((1,)) = @gauss((2,4))", "[(1,3)]∩", "@class(,∼)=@class((1,2),∼)", "@class((1,3),∼)=",
        "M(", "M((1,3),)", "M()", "M((1,3),(2,5)", "M((a,b),(c,d))=", "M((a,a),(c,d))=(a,c)", "(a_(n))∼", "∼(a_(n))", "(a_(n))∼()", "()∼()", "(a_())∼(b_(n))", "(1/n)∈ℚ^(ℕ", "∈ℚ^(ℕ)", "()∈ℚ^(ℕ)",
        "R=ℝ @gauss(X) /()", "R=ℝ @gauss() /(X)", "ℝ @gauss(X) /", "@gauss(X) ^()= @gauss(1)", "@gauss(X) ^(2)=", "[X", "[]", "[]=[X]", "@gauss(X) /0= @gauss(1)",
        "∅∈", "∈D", "D∈D", "⦃q∣q∈ℚ⦄∈", "(0,)∈D", "(,)∈D",
    ] {
        // 誤りでも答えでもよい。落ちなければよい
        let _ = s.read(row);
        let _ = Sets::new().def(row).read("1∈A");
    }
}

/// 数の集合の集まり {ℕ, ℤ}
#[test]
fn families_of_number_sets() {
    let s = Sets::new().def("F=(⦃ℕ,ℤ⦄)");
    truths(&s, &[("ℕ∈F", true), ("ℚ∈F", false), ("⦃1,2⦄∈F", false), ("abs(F)=2", true), ("abs(F)=3", false)]);
}
