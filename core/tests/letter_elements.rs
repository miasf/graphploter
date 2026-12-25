//! 値を決めていない文字の元 $X=\{a,b,c\}$（文書 42 の ST1）。答えは手計算。真と偽を対で。

#[path = "common/sets.rs"]
mod sets;

use graph_core::equation::Plot;
use sets::Sets;

const X: &str = "X=(⦃a,b,c⦄)";

#[track_caller]
fn truths(s: &Sets, rows: &[(&str, bool)]) {
    for (row, v) in rows {
        let got = s.read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
        assert!(got.contains(if *v { "（真）" } else { "（偽）" }), "{row}: {got}");
        assert!(!got.contains(".00") && !got.contains("8192"), "{row}: {got}");
    }
}

#[track_caller]
fn says(s: &Sets, row: &str, words: &[&str]) {
    let got = s.read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
    for w in words {
        assert!(got.contains(w), "{row}: {got} に {w} が無い");
    }
    assert!(!got.contains(".00") && !got.contains("8192") && !got.contains("ℝ"), "{row}: {got}");
}

fn new() -> Sets {
    Sets::new().set("line=true")
}

#[test]
fn letters_are_different_elements() {
    says(&new(), X, &["3 個: a, b, c"]);
    says(&new(), "⦃p,q,p⦄", &["2 個: p, q"]);
    says(&new(), "⦃a,1,b⦄", &["3 個", "1", "a", "b"]);
    truths(&new().def(X), &[
        ("a∈X", true),
        ("a∉X", false),
        ("⦃a,b⦄⊆X", true),
        ("⦃a,d⦄⊆X", false),
        ("⦃c,b,a⦄=X", true),
        ("⦃a,b⦄=X", false),
        ("a=b", false),
        ("a≠b", true),
        ("1∈X", false),
    ]);
    truths(&new(), &[("⦃a,b⦄=⦃b,a⦄", true), ("⦃a,b⦄=⦃a,c⦄", false), ("⦃a⦄∈⦃a,⦃a⦄⦄", true), ("⦃b⦄∈⦃a,⦃a⦄⦄", false)]);
}

#[test]
fn operations_on_letter_sets() {
    let s = new().def(X).def("Y=(⦃b,d⦄)");
    says(&s, "X∩Y", &["1 個: b"]);
    says(&s, "X∪Y", &["4 個: a, b, c, d"]);
    says(&s, "X∖Y", &["2 個: a, c"]);
    says(&s, "X△Y", &["3 個: a, c, d"]);
    says(&s, "{cal_P} (X)", &["2³ = 8 個", "{a, b, c}"]);
    says(&s, "X×Y", &["6 個"]);
    truths(&s, &[("(a,d)∈X×Y", true), ("(d,a)∈X×Y", false), ("X∩Y=⦃b⦄", true), ("X∩Y=∅", false)]);
    assert_eq!(s.mesh("abs(X)").values()[5], 3.0);
    assert_eq!(s.mesh("abs(X∪Y)").values()[5], 4.0);
}

#[test]
fn quantifiers_and_families() {
    let s = new().def(X).def("T=(⦃∅,⦃a⦄,X⦄)");
    truths(&s, &[
        ("@forall(x∈X) @exists(y∈X) x≠y", true),
        ("@exists(x∈X) @forall(y∈X) x=y", false),
        ("⦃a⦄∈T", true),
        ("⦃b⦄∈T", false),
        ("⦃a⦄∪⦃b⦄∈T", false),
        ("⦃a⦄∪X∈T", true),
        ("@forall(U∈T) @forall(V∈T) U∩V∈T", true),
    ]);
    says(&s, "T=(⦃∅,⦃a⦄,X⦄)", &["3 個: ∅, {a}, {a, b, c}"]);
    // 束縛した a は、元の a でない
    truths(&s, &[("@forall(a∈X) a∈X", true), ("@forall(a∈⦃1,2⦄) a∈X", false)]);
}

#[test]
fn relations_and_quotients() {
    let s = new().def(X).def("R=(⦃(a,a),(b,b),(c,c),(a,b),(b,a)⦄)");
    truths(&s, &[("(a,b)∈R", true), ("(a,c)∈R", false)]);
    says(&s, "X/R", &["2 個の類"]);
    let Ok(Plot::Scene(p)) = s.plot("X/R") else { panic!("商の図が無い") };
    assert!(p.notes.iter().any(|n| n.contains("{a, b}") && n.contains("{c}")), "{:?}", p.notes);
}

/// 図の点に、文字の名前が付く
#[test]
fn points_carry_their_names() {
    let Ok(Plot::Scene(p)) = new().plot("⦃a,b,c⦄") else { panic!("図が無い") };
    let names: Vec<&str> = p.labels.iter().map(|l| l.text.as_str()).collect();
    assert_eq!(names, ["a", "b", "c"]);
    let Ok(Plot::Scene(p)) = new().def("X=(⦃a,b⦄)").plot("X×⦃1,2⦄") else { panic!("図が無い") };
    let mut names: Vec<&str> = p.labels.iter().map(|l| l.text.as_str()).collect();
    names.sort_unstable();
    assert_eq!(names, ["(a, 1)", "(a, 2)", "(b, 1)", "(b, 2)"]);
}

/// 値を決めれば、数の集合に戻る
#[test]
fn a_value_makes_it_a_number() {
    says_number(&new().slider("a", 1.0).slider("b", 5.0).slider("c", 5.0), X, "2 個: 1, 5");
    // 1 つだけ決めたら、残りは文字
    let got = new().slider("a", 2.0).read(X).unwrap();
    assert!(got.contains("3 個") && got.contains('2') && got.contains('b') && got.contains('c'), "{got}");
}

#[track_caller]
fn says_number(s: &Sets, row: &str, word: &str) {
    let got = s.read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
    assert!(got.contains(word), "{row}: {got}");
}

/// 計算・大小・数の関数は断り、画面が「スライダーを追加」を出せる文で言う
#[test]
fn letters_are_not_numbers() {
    let s = new().def(X);
    for row in ["a+b", "a<b", "2a", "ab", "sqrt(a)", "X+1", "@maxof(X)", "a^(2)∈X", "⦃x+1∣x∈X⦄", "⦃x∣(x∈X)∧(x<2)⦄", "@forall(x∈X) x>0"] {
        let e = match s.read(row) {
            Ok(k) => panic!("{row} は断るはず: {k}"),
            Err(e) => e,
        };
        assert!(e.starts_with("変数 '"), "{row}: {e}");
        assert!(!e.contains(".00"), "{row}: {e}");
    }
    // {a, a+1} の a は数
    assert!(new().read("⦃a,a+1⦄").is_err());
}

/// 名前を替えても、並べる順を替えても、同じ答え
#[test]
fn names_do_not_matter() {
    for (a, b, c) in [("a", "b", "c"), ("p", "q", "r"), ("c", "a", "b"), ("k", "m", "s")] {
        let s = new().def(&format!("S=(⦃{a},{b},{c}⦄)")).def(&format!("Q=(⦃{b}⦄)"));
        says(&s, "S∖Q", &[&format!("2 個: {a}, {c}")]);
        truths(&s, &[(&format!("{b}∈S∖Q"), false), (&format!("{c}∈S∖Q"), true)]);
    }
}

/// $e$・$i$ は、文字と並べれば名前。計算に使う行があれば数のまま
#[test]
fn e_and_i_beside_letters() {
    let s = new().def("G=(⦃e,a,b⦄)");
    says(&s, "G", &["3 個: e, a, b"]);
    truths(&s, &[("e∈G", true), ("e=a", false), ("⦃e⦄⊆G", true), ("⦃e,c⦄⊆G", false)]);
    says(&new(), "⦃i,j,k⦄", &["3 個: i, j, k"]);
    let got = new().def("y=e^(x)").read("⦃e,a⦄").unwrap();
    assert!(got.contains("2.718"), "{got}");
}

/// 仮引数・決めた演算の文字は、置き換えない
#[test]
fn bound_letters_stay() {
    let s = new().def(X).def("f(a)=a^(2)").def("a⋆b=a+b+1");
    assert_eq!(s.mesh("f(3)").values()[5], 9.0);
    assert_eq!(s.mesh("2⋆3").values()[5], 6.0);
    truths(&s, &[("a∈X", true), ("a∈⦃b,c⦄", false)]);
}

/// 座標の字だけの集合に名前を付けた一覧では、$x,y,z$ も元（文書 42 の ST1 の残り）
#[test]
fn coordinate_letters_as_elements() {
    let s = new().def("X=(⦃x,y,z⦄)");
    says(&s, "X", &["3 個: x, y, z"]);
    truths(&s, &[("x∈X", true), ("x∉X", false), ("⦃x,z⦄⊆X", true), ("⦃x,w⦄⊆X", false), ("x=y", false), ("x≠y", true), ("⦃z,y,x⦄=X", true), ("⦃x,y⦄=X", false)]);
    assert_eq!(s.mesh("abs(X)").values()[5], 3.0);
    says(&s, "{cal_P} (X)", &["2³ = 8 個", "{x, y, z}"]);
    // ほかの文字と混ぜる・関係・写像の表
    let s = new().def("S=(⦃a,x⦄)").def("R=(⦃(a,a),(x,x),(a,x)⦄)");
    truths(&s, &[("(a,x)∈R", true), ("(x,a)∈R", false), ("@forall(p∈S) (p,p)∈R", true), ("@forall(p∈S) @forall(q∈S) (p,q)∈R", false)]);
    let s = new().def("X=(⦃x,y⦄)").def("f(x)=1").def("f(y)=2");
    truths(&s, &[("f(x)=f(y)", false), ("f(x)<f(y)", true)]);
}

/// 座標として使っている一覧の答えは、文字を並べた集合の行も含めて、変わらない
#[test]
fn coordinates_stay_coordinates() {
    let x = "X=(⦃x,y⦄)";
    // 座標を使う行が一覧にあれば、X の行も今までどおり（値を決めていない元と読まない）
    for other in ["y=x^(2)", "⦃x∣x>0⦄", "x∈([0,1])", "x=3", "f(x)=x+1", "A=⦃(x,y)∣x<y⦄", "z=sin(x)", "x∈ℝ", "2x+y=1", "x^(2)+y^(2)=4"] {
        let k = new().def(other).read(x);
        assert!(!format!("{k:?}").contains("2 個: x, y"), "{other}: {k:?}");
        // その行の答えは、X の行があっても同じ
        let (alone, beside) = (new().read(other), new().def(x).read(other));
        assert_eq!(alone, beside, "{other}");
    }
    // 名前を付けた文字の集合が無い
    let k = new().read("x∈⦃1,2⦄").unwrap();
    assert!(!k.contains("（真）") && !k.contains("（偽）"), "{k}");
    // 数と混ぜた集合の x は、座標の式
    assert!(!format!("{:?}", new().read("X=(⦃x,1⦄)")).contains("2 個: x, 1"));
}
