//! 多項式の剰余環 ℝ[X]/(X² + 1) の類の計算（文書 34 の NS7 の F）。答えは手計算。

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

fn ring(text: &str) -> Sets {
    Sets::new().def(&format!("R={text}"))
}

/// X² = −1。書き方（分数・小文字の x・下付き）が違っても同じ
#[test]
fn complex_numbers_as_remainders() {
    for text in ["ℝ @gauss(X) /(X^(2)+1)", "((ℝ @gauss(X))/((X^(2)+1)))", "ℝ @gauss(X) /(2X^(2)+2)"] {
        truths(&ring(text), &[
            ("@gauss(X) ^(2)= @gauss(-1)", true),
            ("@gauss(X) ^(2)= @gauss(1)", false),
            ("@gauss(X) ^(2)+ @gauss(1) = @gauss(0)", true),
            ("@gauss(X^(3)) = @gauss(-X)", true),
            ("@gauss(X^(3)) = @gauss(X)", false),
            ("@gauss(X+1) = @gauss(X)", false),
            ("@gauss(X+1) ≠ @gauss(X)", true),
            ("[X+1]^(2)=@gauss(2X)", true),
            ("@gauss(X) @gauss(X) =- @gauss(1)", true),
            ("@gauss(X^(101)) = @gauss(X)", true),
            ("@gauss(X^(102)) = @gauss(X)", false),
            ("@class(X^(3),R) = @class(-X,R)", true),
            ("@evaldiff(X,R,2) = @class(-1,R)", true),
            // 逆元
            ("@gauss(X) @gauss(-X) = @gauss(1)", true),
            ("[1+X]*[((1-X)/(2))]=@gauss(1)", true),
            // 係数が根号
            ("@gauss(sqrt(2)X) ^(2)= @gauss(-2)", true),
            ("@gauss(sqrt(2)X) ^(2)= @gauss(-3)", false),
        ]);
    }
}

/// 係数が文字の文: 複素数の積の公式
#[test]
fn sentences_with_letters() {
    let s = ring("ℝ @gauss(X) /(X^(2)+1)");
    let all = "@forall(a) @forall(b) @forall(c) @forall(d)";
    truths(&s, &[
        (&format!("{all} @gauss(a+bX) @gauss(c+dX)=[(ac-bd)+(ad+bc)X]"), true),
        (&format!("{all} @gauss(a+bX) @gauss(c+dX)=[(ac+bd)+(ad+bc)X]"), false),
        (&format!("{all} @gauss(a+bX) @gauss(c+dX)=@gauss(c+dX) @gauss(a+bX)"), true),
        ("@forall(a) @forall(b) @gauss(a+bX) = @gauss(0) ⇒a=0∧b=0", true),
        ("@forall(a) @forall(b) @gauss(a+bX) = @gauss(0) ⇒a=b∧b=1", false),
        ("@forall(a) @forall(b) @gauss(a+bX) = @gauss(b+aX)", false),
        ("@exists(a) @gauss(aX) ^(2)= @gauss(-9)", true),
        ("@exists(a) @gauss(aX) ^(2)= @gauss(9)", false),
    ]);
    // 類の無い所は、ふつうの文
    truths(&s, &[("@gauss(X) ^(2)= @gauss(-1) ∧1<2", true), ("@gauss(X) ^(2)= @gauss(-1) ∧2<1", false)]);
}

#[test]
fn other_moduli() {
    // ∛2 の体: X³ = 2
    truths(&ring("ℚ @gauss(x) /(x^(3)-2)"), &[("@gauss(x) ^(4)= @gauss(2x)", true), ("@gauss(x) ^(4)= @gauss(x)", false), ("@gauss(x-1) *[x^(2)+x+1]=@gauss(1)", true)]);
    truths(&ring("ℚ @gauss(X) /(X^(2)-2)"), &[("@gauss((1+X)(X-1)) = @gauss(1)", true), ("@gauss((1+X)(X-1)) = @gauss(3)", false)]);
    truths(&ring("ℚ @gauss(X) /(2X^(2)-1)"), &[("@gauss(X^(2)) = @gauss(((1)/(2)))", true), ("@gauss(X^(2)) = @gauss(2)", false)]);
    truths(&ring("ℤ @gauss(X) /(X^(2)+X+1)"), &[("@gauss(X) ^(3)= @gauss(1)", true), ("@gauss(X) ^(2)= @gauss(1)", false)]);
    // スライダーの入った多項式
    let s = ring("ℝ @gauss(X) /(X^(2)-p)");
    truths(&s.clone().slider("p", 5.0), &[("@gauss(X) ^(2)= @gauss(5)", true), ("@gauss(X) ^(2)= @gauss(4)", false)]);
    truths(&s.slider("p", 4.0), &[("@gauss(X) ^(2)= @gauss(5)", false), ("@gauss(X) ^(2)= @gauss(4)", true)]);
}

#[test]
fn what_is_told() {
    let s = ring("ℝ @gauss(X) /(X^(2)+1)");
    let got = s.read("@gauss(X+1) = @gauss(X)").unwrap();
    assert!(got.contains("（左の余り X + 1、右の余り X）"), "{got}");
    let got = s.read("[X^(5)+3X]").unwrap();
    assert!(got.contains("R の類 [4X]"), "{got}");
    for row in ["ℝ @gauss(X) /(X^(2)+1)", "R=ℝ @gauss(X) /(X^(2)+1)"] {
        assert!(Sets::new().read(row).unwrap().contains("剰余環 ℝ[X]/(X²+1)"), "{row}");
    }
    assert!(s.used("@gauss(X) ^(2)= @gauss(-1)").unwrap().contains(&"R".to_string()));
    // X の無い [2.5] = [2] は、床関数のまま
    truths(&s, &[("@gauss(2.5) = @gauss(2)", true), ("@gauss(2.5) = @gauss(3)", false)]);
}

#[test]
fn errors_say_what_to_do() {
    let two = ring("ℝ @gauss(X) /(X^(2)+1)").def("S=ℝ @gauss(X) /(X^(2)-1)");
    let e = two.error("@gauss(X) ^(2)= @gauss(1)");
    assert!(e.contains("どれの類か決められません（R・S）"), "{e}");
    truths(&two, &[("@class(X^(2),S) = @class(1,S)", true), ("@class(X^(2),R) = @class(1,R)", false)]);
    for (text, row, word) in [
        ("ℤ @gauss(X) /(2X^(2)-1)", "@gauss(X) = @gauss(1)", "係数が 1 か −1"),
        ("ℝ @gauss(X) /(3)", "@gauss(X) = @gauss(1)", "1 次以上"),
        ("ℝ @gauss(X) /(X^(2)+1)", "@gauss(X) ^(((1)/(2)))= @gauss(X)", "0 以上の整数"),
        // 逆元は読める（文書 42 の ST8）が、単元のときだけ
        ("ℝ @gauss(X) /(X^(2)-1)", "@gauss(X-1) ^(-1)= @gauss(X)", "単元ではありません"),
        ("ℝ @gauss(X) /(X^(2)+1)", "@gauss(sin(X)) = @gauss(X)", "X の多項式で"),
        ("ℝ @gauss(X) /(X^(2)+1)", "@gauss(X) < @gauss(1)", "大小の関係はありません"),
    ] {
        let e = ring(text).error(row);
        assert!(e.contains(word), "{row}: {e}");
    }
    truths(&ring("ℝ @gauss(X) /(X^(2)+1)"), &[("@gauss(X) ^(-1)= @gauss(-X)", true), ("@gauss(X) ^(-1)= @gauss(X)", false)]);
}

/// 類の行に、角括弧をガウス記号と読んだという説明を出さない。剰余環と関係の無い行では、今までどおり出す
#[test]
fn a_class_is_not_explained_as_a_floor() {
    let s = ring("ℝ @gauss(X) /(X^(2)+1)");
    for row in ["@gauss(X) ^(2)= @gauss(-1)", "@gauss(X+1) = @gauss(X)", "@gauss(X^(3))"] {
        assert_eq!(s.mesh(row).ellipsis_reading(), "", "{row}");
    }
    assert!(Sets::new().mesh("y= @gauss(x)").ellipsis_reading().contains("ガウス記号"));
}
