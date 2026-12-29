//! 下付きの無い同値類 [(1, 3)] = [(2, 4)]（文書 34 の NS6 の B）。答えは手計算。
//!
//! 文は、画面が送る形（`latexToSetText`）で書く。行の中の [a] は、画面が床関数の `@gauss(a)` にして送る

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

/// 整数を自然数の組から: (a, b) は a − b
fn whole() -> Sets {
    Sets::new().def("(a,b)∼(c,d)⇔a+d=b+c")
}

/// 有理数を整数の組から: (a, b) は a/b
fn fraction() -> [Sets; 3] {
    [
        Sets::new().def("(a,b)≈(c,d)⇔ad=bc"),
        Sets::new().def("(a,b)≈(c,d)⇔ad=bc, b≠0, d≠0"),
        Sets::new().def("(a,b)≈(c,d)⇔ad=bc∧b≠0∧d≠0"),
    ]
}

#[test]
fn differences_of_pairs() {
    truths(&whole(), &[
        ("@gauss((1,3)) = @gauss((2,4))", true),
        ("@gauss((1,3)) = @gauss((3,1))", false),
        ("@gauss((1,3)) ≠ @gauss((3,1))", true),
        ("@gauss((1,3)) ≠ @gauss((2,4))", false),
        ("@gauss((5,5)) = @gauss((0,0))", true),
        ("@gauss((1/2,0)) = @gauss((1,1/2))", true),
        ("@gauss((1/2,0)) = @gauss((1,1/3))", false),
        ("@gauss((1,3)) = @gauss((2,4)) = @gauss((5,7))", true),
        ("@gauss((1,3)) = @gauss((2,4)) = @gauss((5,8))", false),
        ("(1,3)∼(2,4)", true),
        ("(1,3)∼(2,5)", false),
        // 下付きで書いても同じ
        ("@class((1,3),∼) = @class((2,4),∼)", true),
        ("@class((1,3),∼) = @class((3,1),∼)", false),
        // 類は、要素の集合
        ("(5,7)∈[(1,3)]", true),
        ("(5,8)∈[(1,3)]", false),
    ]);
    let named = whole().def("C= @gauss((1,3))").def("p=(1,3)").def("q=(4,6)").def("r=(4,7)");
    truths(&named, &[("(5,7)∈C", true), ("(7,5)∈C", false), ("@gauss(p) = @gauss(q)", true), ("@gauss(p) = @gauss(r)", false)]);
}

#[test]
fn ratios_of_pairs() {
    for s in fraction() {
        truths(&s, &[
            ("@gauss((1,2)) = @gauss((3,6))", true),
            ("@gauss((1,2)) = @gauss((3,5))", false),
            ("@gauss((1,2)) = @gauss((-3,-6))", true),
            ("@gauss((1,2)) = @gauss((3,-6))", false),
            ("@class((1,2),≈) = @class((3,6),≈)", true),
            ("(1,2)≈(3,6)", true),
            ("(1,2)≈(3,5)", false),
        ]);
    }
    // 分母が 0 でないことを書けば、同値類。書かなければ、(0, 0) がどの点とも関係を持つので、同値関係でない
    let [all, .., nonzero] = fraction();
    assert!(!nonzero.read("@gauss((1,2)) = @gauss((3,6))").unwrap().contains("同値関係ではない"));
    assert!(nonzero.read("[(1,2)]").unwrap().starts_with("同値類 [(1, 2)]"), "{:?}", nonzero.read("[(1,2)]"));
    assert!(nonzero.read("[(1,0)]").unwrap().contains("類ではありません"));
    assert!(all.read("@gauss((1,2)) = @gauss((3,6))").unwrap().contains("同値関係ではない"));
    // [(0, 0)] は平面の全部、[(3, 5)] は直線
    truths(&all, &[("@gauss((0,0)) = @gauss((3,5))", false)]);
}

/// 数の関係: 角括弧を床関数と読まない。関係が無ければ床関数
#[test]
fn classes_of_numbers() {
    let mod1 = Sets::new().def("a∼b⇔a-b∈ℤ");
    truths(&mod1, &[("@gauss(0.5) = @gauss(1.5)", true), ("@gauss(0.5) = @gauss(0.2)", false), ("@gauss(1/3) = @gauss(-2/3)", true)]);
    truths(&Sets::new(), &[("@gauss(0.5) = @gauss(1.5)", false), ("@gauss(0.5) = @gauss(0.2)", true)]);
    for def in ["a∼b⇔3∣a-b", "a∼b⇔mod((a)-(b),3)=0"] {
        truths(&Sets::new().def(def), &[("@gauss(1) = @gauss(4)", true), ("@gauss(1) = @gauss(5)", false), ("@gauss(-1) = @gauss(2)", true)]);
    }
    truths(&Sets::new().def("a∼b⇔a^(2)=b^(2)"), &[("@gauss(2) = @gauss(-2)", true), ("@gauss(2) = @gauss(3)", false), ("@forall(a) @gauss(a) = @gauss(-a)", true), ("@forall(a) @gauss(a) = @gauss(a+1)", false)]);
    // 有限の集合の上の関係
    let six = Sets::new().def("X=(⦃1,2,3,4,5,6⦄)").def("a∼b⇔a∈X∧b∈X∧2∣a-b");
    truths(&six, &[("@gauss(1) = @gauss(5)", true), ("@gauss(1) = @gauss(4)", false)]);
    // 座標を使う行 [x] = [y]・y = [x] は、床関数のまま
    for row in ["@gauss(x) = @gauss(y)", "y= @gauss(x)"] {
        assert_eq!(mod1.read(row), Sets::new().read(row), "{row}");
    }
}

/// 同値関係でない関係は、{r ∣ p ∼ r} を集合として比べる
#[test]
fn sets_of_related_points() {
    truths(&Sets::new().def("a∼b⇔a<=b"), &[("@gauss(1) = @gauss(1)", true), ("@gauss(1) = @gauss(2)", false)]);
    // [1] = (0, 2)、[1.5] = (0.5, 2.5)
    let near = Sets::new().def("a∼b⇔abs(a-b)<1");
    truths(&near, &[("@gauss(1) = @gauss(1.5)", false), ("@gauss(1) = @gauss(1)", true)]);
    assert!(near.read("@gauss(1) = @gauss(1.5)").unwrap().contains("同値関係ではない"));
}

#[test]
fn sentences_with_classes() {
    truths(&whole(), &[
        ("@forall(a∈ℕ) @forall(b∈ℕ) @forall(c∈ℕ) @forall(d∈ℕ) @gauss((a,b)) = @gauss((c,d)) ⇔a+d=b+c", true),
        ("@forall(a∈ℕ) @forall(b∈ℕ) @forall(c∈ℕ) @forall(d∈ℕ) @gauss((a,b)) = @gauss((c,d)) ⇔a+c=b+d", false),
        ("@forall(a∈ℕ) @forall(b∈ℕ) @gauss((a,b)) = @gauss((a+1,b+1))", true),
        ("@forall(a∈ℕ) @forall(b∈ℕ) @gauss((a,b)) = @gauss((b,a))", false),
        ("@forall(a∈ℕ) @forall(b∈ℕ) @gauss((a,b)) = @gauss((b,a)) ⇒a=b", true),
        ("@exists(a∈ℕ) @gauss((a,5)) = @gauss((1,3))", true),
        ("@exists(a∈ℕ) @gauss((a,2)) = @gauss((1,3))", false),
    ]);
    // ps = qr は、2 つ目の成分が 0 でない組（ℕ は 1 以上）の上では同値関係で、類は比
    let ratio = Sets::new().def("(a,b)∼(c,d)⇔ad=bc");
    truths(&ratio, &[("@forall(a∈ℕ) @forall(b∈ℕ) @gauss((a,b)) = @gauss((2a,2b))", true), ("@forall(a∈ℕ) @forall(b∈ℕ) @gauss((a,b)) = @gauss((2a,3b))", false)]);
    // 0 を入れうる ℤ の組では、真とも偽とも言わない
    let open = ratio.read("@forall(a∈ℤ) @forall(b∈ℤ) @gauss((a,b)) = @gauss((2a,2b))").unwrap_or_default();
    assert!(!open.contains("（真）") && !open.contains("（偽）"), "{open}");
}

/// 類どうしの ∩・∪・⊆
#[test]
fn classes_as_sets() {
    truths(&whole(), &[
        ("@gauss((1,3))∩@gauss((2,5))=∅", true),
        ("@gauss((1,3))∩@gauss((2,4))=∅", false),
        ("@gauss((1,3))∩@gauss((2,4))≠∅", true),
        ("@gauss((1,3))∩@gauss((2,4))=@gauss((5,7))", true),
        ("@gauss((1,3))⊆@gauss((2,4))∪@gauss((0,0))", true),
        ("@gauss((1,3))∪@gauss((2,5))⊆@gauss((2,4))", false),
        ("@gauss((1,3))∖@gauss((2,4))=∅", true),
    ]);
    truths(&Sets::new().def("a∼b⇔a-b∈ℤ"), &[("@class(0,∼)∩@class(1/2,∼)=∅", true), ("@class(0,∼)∩@class(2,∼)=∅", false)]);
}

/// 関係が 2 つあるとき・書き方の誤り
#[test]
fn which_relation() {
    let two = Sets::new().def("a∼b⇔a-b∈ℤ").def("(a,b)≈(c,d)⇔a+d=b+c");
    truths(&two, &[("@gauss((1,3)) = @gauss((2,4))", true), ("@class(1,∼) = @class(4,∼)", true)]);
    let same = Sets::new().def("(a,b)∼(c,d)⇔ad=bc").def("(a,b)≈(c,d)⇔a+d=b+c");
    let e = same.error("@gauss((1,3)) = @gauss((2,4))");
    assert!(e.contains("どれの同値類か決められません（∼・≈）"), "{e}");
    truths(&same, &[("@class((1,3),≈) = @class((2,4),≈)", true), ("@class((1,3),∼) = @class((2,4),∼)", false)]);
    let e = whole().error("@gauss((1,3)) = @gauss(2)");
    assert!(e.contains("成分の数"), "{e}");
    // 関係を決めていない ≈ は、近似のまま
    truths(&Sets::new(), &[("pi ≈3.14", true), ("pi ≈3.24", false)]);
}
