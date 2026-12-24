//! 引数を組で書いた関数 M((a, b), (c, d)) = (ac + bd, ad + bc)（文書 34 の NS6 の C）。答えは手計算。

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

/// 整数の構成: 和 P・積 M と、演算にならない Q
fn whole() -> Sets {
    Sets::new().def("(a,b)∼(c,d)⇔a+d=b+c").def("P((a,b),(c,d))=(a+c,b+d)").def("M((a,b),(c,d))=(ac+bd,ad+bc)").def("Q((a,b),(c,d))=(ac,bd)")
}

#[test]
fn values_of_pairs() {
    truths(&whole(), &[
        ("P((1,3),(2,5))=(3,8)", true),
        ("P((1,3),(2,5))=(8,3)", false),
        ("M((1,3),(2,5))=(17,11)", true),
        ("M((1,3),(2,5))=(17,12)", false),
        ("(17,11)=M((1,3),(2,5))", true),
        ("M((1/2,0),(4,1))=(2,1/2)", true),
        // 重ねた呼び出し
        ("M(M((1,3),(2,5)),(0,1))=(11,17)", true),
        ("M(P((1,0),(0,3)),(2,5))=(17,11)", true),
        ("M(P((1,0),(0,3)),(2,5))=(11,17)", false),
    ]);
    // (1 − 3)(2 − 5) = 6
    truths(&whole(), &[
        ("@gauss(M((1,3),(2,5))) = @gauss((6,0))", true),
        ("@gauss(M((1,3),(2,5))) = @gauss((0,6))", false),
        ("M((1,3),(2,5))∼(6,0)", true),
        ("M((1,3),(2,5))∼(0,6)", false),
        ("(6,0)∼M((1,3),(2,5))", true),
        ("P((1,3),(2,5))∼P((2,4),(3,6))", true),
        ("P((1,3),(2,5))∼P((2,4),(3,7))", false),
    ]);
    let e = whole().read("@gauss(M((1,3),(2,5))) = @gauss((0,6))").unwrap();
    assert!(e.contains("(17, 11) ∼ (0, 6) が成り立たない"), "{e}");
    let point = whole().shape("M((1,1),(2,0))");
    assert_eq!(point.points, [[2.0, 2.0, 0.0]], "{point:?}");
}

/// 名前を付けた点を渡す・値に名前を付ける・スライダー
#[test]
fn named_points() {
    let s = whole().def("p=(1,3)").def("q=(2,5)").def("A=M(p,q)");
    truths(&s, &[("M(p,q)=(17,11)", true), ("M(q,p)=(17,11)", true), ("P(p,q)=(17,11)", false), ("M(p,(0,1))=(3,1)", true), ("A∼(6,0)", true), ("A∼(5,0)", false), ("@gauss(A) = @gauss((7,1))", true)]);
    let k = whole().slider("k", 2.0);
    truths(&k, &[("P((k,0),(1,k))=(3,2)", true), ("P((k,0),(1,k))=(3,3)", false)]);
    // 右辺の文字と同じ名前のスライダーがあっても、引数の文字が勝つ
    truths(&whole().slider("a", 9.0), &[("P((1,3),(2,5))=(3,8)", true)]);
}

/// 演算が、代表の選び方によらないこと
#[test]
fn well_defined() {
    let head = "@forall(a∈ℕ) @forall(b∈ℕ) @forall(c∈ℕ) @forall(d∈ℕ) @forall({aʹ}∈ℕ) @forall({bʹ}∈ℕ)";
    truths(&whole(), &[
        (&format!("{head} {}", "(a,b)∼({aʹ},{bʹ})⇒P((a,b),(c,d))∼P(({aʹ},{bʹ}),(c,d))"), true),
        (&format!("{head} {}", "(a,b)∼({aʹ},{bʹ})⇒M((a,b),(c,d))∼M(({aʹ},{bʹ}),(c,d))"), true),
        (&format!("{head} {}", "(a,b)∼({aʹ},{bʹ})⇒Q((a,b),(c,d))∼Q(({aʹ},{bʹ}),(c,d))"), false),
        (&format!("{head} {}", "@gauss((a,b)) = @gauss(({aʹ},{bʹ})) ⇒ @gauss(M((a,b),(c,d))) = @gauss(M(({aʹ},{bʹ}),(c,d)))"), true),
        (&format!("{head} {}", "@gauss((a,b)) = @gauss(({aʹ},{bʹ})) ⇒ @gauss(Q((a,b),(c,d))) = @gauss(Q(({aʹ},{bʹ}),(c,d)))"), false),
        ("@forall(a∈ℕ) @forall(b∈ℕ) @forall(c∈ℕ) @forall(d∈ℕ) M((a,b),(c,d))=M((c,d),(a,b))", true),
        ("@forall(a∈ℕ) @forall(b∈ℕ) P((a,b),(b,a))∼(0,0)", true),
        ("@forall(a∈ℕ) @forall(b∈ℕ) M((a,b),(b,a))∼(0,0)", false),
    ]);
}

/// 数と組の混ざった引数・値が数・文の定義
#[test]
fn other_shapes() {
    let s = Sets::new().def("S(k,(a,b))=(ka,kb)").def("N((a,b))=a^(2)+b^(2)").def("D((a,b),(c,d))=ad-bc").def("E((a,b),(c,d)):⇔ad=bc").def("T((a,b,c))=(c,a,b)");
    truths(&s, &[
        ("S(3,(1,2))=(3,6)", true),
        ("S(3,(1,2))=(3,5)", false),
        ("N((3,4))=25", true),
        ("N((3,4))=24", false),
        ("D((1,2),(3,4))=-2", true),
        ("D((1,2),(2,4))=1", false),
        ("E((1,2),(3,6))", true),
        ("E((1,2),(3,5))", false),
        ("T((1,2,3))=(3,1,2)", true),
        ("T((1,2,3))=(1,2,3)", false),
    ]);
}

/// 成分で開いた M(a, b, c, d) とは混ざらない
#[test]
fn not_mixed_with_open_arguments() {
    for (row, word) in [
        ("M(1,3,2,5)", "引数は 2 個です（4 個あります）"),
        ("M((1,3))", "引数は 2 個です（1 個あります）"),
        ("M((1,3,4),(2,5))", "(1,3,4) は渡せません"),
        ("M(3,(2,5))", "3 は渡せません"),
    ] {
        let e = whole().error(row);
        assert!(e.contains(word) && e.contains("M((a,b),(c,d)) の形で"), "{row}: {e}");
    }
    let open = Sets::new().def("M(a,b,c,d)=(ac+bd,ad+bc)");
    truths(&open, &[("M(1,3,2,5)=(17,11)", true), ("M(1,3,2,5)=(11,17)", false)]);
    // 定義の行の説明
    let kind = whole().read("M((a,b),(c,d))=(ac+bd,ad+bc)").unwrap();
    assert!(kind.contains("M は、組（点）を取る関数です"), "{kind}");
}

/// 値が点の、ふつうの関数の値にも名前を付けられる・関係で使える。決めた点の p ∼ (2, 4) は、乱数の宣言でない
#[test]
fn points_from_functions() {
    let s = Sets::new().def("F(x,y)=(2x,y+1)").def("A=F(1,2)").def("(a,b)∼(c,d)⇔a+d=b+c").def("p=(1,3)");
    truths(&s, &[("A∼(3,4)", true), ("A∼(4,3)", false), ("F(1,2)∼(1,2)", true), ("F(1,2)∼(2,1)", false), ("p∼(2,4)", true), ("p∼(2,5)", false)]);
    // 関係が無ければ、今までどおり乱数
    assert!(Sets::new().read("X∼⦃2,4⦄").is_ok());
}
