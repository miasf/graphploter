//! 有限の群（文書 42 の ST5）: 部分群・剰余類・正規・準同型・作用。答えは手計算。真と偽を対で、短い書き方と定義の行を対で。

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
fn says(s: &Sets, row: &str, words: &[&str]) {
    let got = s.read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
    let scene = match s.plot(row) {
        Ok(graph_core::equation::Plot::Scene(x)) => x.notes.join(" / "),
        _ => String::new(),
    };
    for w in words {
        assert!(got.contains(w) || scene.contains(w), "{row}: {got} / {scene} に {w} が無い");
    }
}

#[track_caller]
fn refuses(s: &Sets, row: &str, word: &str) {
    match s.read(row) {
        Err(e) => assert!(e.contains(word), "{row}: {e} に {word} が無い"),
        Ok(t) => panic!("{row} は断るはず: {t}"),
    }
}

#[track_caller]
fn number(s: &Sets, row: &str, v: f64) {
    let got = s.mesh(row).values()[5];
    assert!((got - v).abs() < 1e-12, "{row}: {got}");
}

fn sheet(rows: &[&str]) -> Sets {
    rows.iter().fold(Sets::new().set("line=true"), |s, r| s.def(r))
}

/// 1. 核と像は、宣言した群の中で（前は ℝ の中で {0} と答えていた）
#[test]
fn kernels_are_in_the_group() {
    let s = sheet(&["G=ℤ/6ℤ", "f(x)=2x", "@groupmap(f;ℤ/6ℤ;ℤ/6ℤ)"]);
    says(&s, "@ker f", &["部分群 {0, 3}"]);
    says(&s, "Im f", &["部分群 {0, 2, 4}"]);
    truths(&s, &[
        ("@ker f=⦃0,3⦄", true),
        ("@ker f=⦃0⦄", false),
        // 定義のままの行と同じ
        ("@ker f=⦃x∣(x∈G)∧(f(x)=0)⦄", true),
        ("Im f=⦃f(x)∣x∈G⦄", true),
        ("Im f=G", false),
        ("@forall(a∈G) @forall(b∈G) f(a+b)=f(a)+f(b)", true),
        ("G/ @ker f≅ Im f", true),
        ("G/ @ker f≅ G", false),
        ("@ker f⊴G", true),
    ]);
    // 名前だけの宣言・ほかの名前
    let s = sheet(&["K=ℤ/12ℤ", "h(t)=3t", "h:K→K"]);
    says(&s, "@ker h", &["{0, 4, 8}"]);
    says(&s, "Im h", &["{0, 3, 6, 9}"]);
    // 宣言の無い f の核は、今までの道
    let s = sheet(&["f(x)=2x"]);
    let real = s.read("@ker f").unwrap_or_else(|e| e);
    assert!(!real.contains("部分群 {0, 3}"), "{real}");
}

/// 準同型でない・代表元の選び方によるものは、反例を言う
#[test]
fn maps_are_checked() {
    let s = sheet(&["G=ℤ/6ℤ", "f(x)=x^(2)"]);
    says(&s, "@groupmap(f;ℤ/6ℤ;ℤ/6ℤ)", &["準同型ではない", "f(1 + 1) = 4", "= 2"]);
    truths(&s.clone().def("@groupmap(f;ℤ/6ℤ;ℤ/6ℤ)"), &[("@forall(a∈G) @forall(b∈G) f(a+b)=f(a)+f(b)", false), ("@forall(a∈G) @forall(b∈G) f(ab)=f(a)f(b)", true)]);
    // ℤ/6 → ℤ/4, x ↦ x は決まらない（0 と 6 で値が 0 と 2）。x ↦ 2x は決まる
    refuses(&sheet(&["f(x)=x"]), "@groupmap(f;ℤ/6ℤ;ℤ/4ℤ)", "代表元の選び方");
    says(&sheet(&["f(x)=2x"]), "@groupmap(f;ℤ/6ℤ;ℤ/4ℤ)", &["準同型）", "核 {0, 2, 4}", "像 {0, 2}"]);
    // ℤ/6 → ℤ/3 は決まり、ℤ/3 → ℤ/6 は決まらない
    says(&sheet(&["p(k)=k"]), "@groupmap(p;ℤ/6ℤ;ℤ/3ℤ)", &["準同型）", "全射"]);
    refuses(&sheet(&["p(k)=k"]), "@groupmap(p;ℤ/3ℤ;ℤ/6ℤ)", "代表元の選び方");
    // 指数の写像 k ↦ (1 2 3 4)^k は ℤ/4 で決まり、ℤ/6 では決まらない
    says(&Sets::new(), "@groupmap(phi;ℤ/4ℤ;S_4;k;(1 2 3 4)^(k))", &["準同型）", "単射"]);
    refuses(&Sets::new(), "@groupmap(phi;ℤ/6ℤ;S_4;k;(1 2 3 4)^(k))", "代表元の選び方");
    // 2^k mod 7 は 3 で繰り返す
    says(&Sets::new(), "@groupmap(psi;ℤ/3ℤ;(ℤ/7ℤ)^(×);k;2^(k))", &["準同型）", "像 {1, 2, 4}"]);
    refuses(&Sets::new(), "@groupmap(psi;ℤ/4ℤ;(ℤ/7ℤ)^(×);k;2^(k))", "代表元の選び方");
}

/// 2. H = {0,4,8} は整数の集合。H ≤ G と書けば G の中
#[test]
fn a_set_declared_in_a_group() {
    let closed = "@forall(a∈H) @forall(b∈H) a-b∈H";
    let s = sheet(&["G=ℤ/12ℤ", "H=(⦃0,4,8⦄)"]);
    truths(&s, &[(closed, false), ("H<=G", true)]);
    says(&s, "H<=G", &["空でない", "9 組の全部", "12 = 4 · 3"]);
    let s = s.def("H<=G");
    truths(&s, &[(closed, true), ("@forall(a∈H) @forall(b∈H) a+b∈H", true), ("@forall(a∈H) a+1∈H", false)]);
    says(&s, closed, &["ℤ/12ℤ の中で"]);
    says(&s, "1+H", &["剰余類 {1, 5, 9}"]);
    says(&s, "7+H", &["{3, 7, 11}"]);
    says(&s, "G/H", &["剰余類 4 個", "{1, 5, 9}", "{3, 7, 11}"]);
    number(&s, "[G:H]", 4.0);
    number(&s, "abs(H)", 3.0);
    truths(&s, &[
        ("abs(G)=[G:H] abs(H)", true),
        ("abs(G)=[G:H]", false),
        // 定義の行と対
        ("1+H=⦃1+h∣h∈H⦄", true),
        ("1+H=⦃2+h∣h∈H⦄", false),
        ("⦃g+H∣g∈G⦄=G/H", true),
        ("5+H=1+H", true),
        ("2+H=1+H", false),
    ]);
    // 閉じていない集合
    let s = sheet(&["G=ℤ/12ℤ", "H=(⦃0,4,9⦄)"]);
    truths(&s, &[("H<=G", false)]);
    says(&s, "H<=G", &["閉じていない", "4 + 4 = 8"]);
    refuses(&s.def("H<=G"), "G/H", "部分群ではありません");
}

/// 生成する部分群・位数
#[test]
fn spans_and_orders() {
    let s = sheet(&["G=ℤ/12ℤ"]);
    says(&s, "@gen(4)", &["{0, 4, 8}"]);
    says(&s, "H= @dot(4,6)", &["H = 部分群", "{0, 2, 4, 6, 8, 10}"]);
    says(&s, "@dot(4,6)_(G)", &["{0, 2, 4, 6, 8, 10}"]);
    for (a, n) in [(1, 12.0), (2, 6.0), (3, 4.0), (4, 3.0), (6, 2.0), (0, 1.0), (5, 12.0), (8, 3.0)] {
        number(&s, &format!("{{ord}} ({a})"), n);
        number(&s, &format!("abs( @gen({a}))"), n);
    }
    truths(&s, &[("@gen(4)<=G", true), ("@gen(2)+@gen(3)=G", true), ("@gen(4)+@gen(6)=G", false), ("@gen(4)∩@gen(6)=⦃0⦄", true), ("@gen(4)=⦃4k∣k∈G⦄", true), ("@gen(4)=⦃3k∣k∈G⦄", false)]);
    says(&s, "⦃a∣(a∈G)∧({ord} (a)=3)⦄", &["{4, 8}"]);
    // 置換
    let s = Sets::new();
    says(&s, "@dot((1 2),(1 2 3))", &["元 6 個"]);
    says(&s, "@gen((1 2 3))", &["{e, (1 2 3), (1 3 2)}"]);
    says(&s, "@dot((1 2)(3 4),(1 3)(2 4))", &["元 4 個"]);
    number(&s, "{ord} (1 2 3)", 3.0);
    number(&s, "{ord} ((1 2)(3 4 5))", 6.0);
    number(&s, "{ord} ((1 2)(3 4))", 2.0);
    truths(&s, &[("@dot((1 2),(1 2 3))=S_3", true), ("@dot((1 2 3),(1 2)(3 4))=A_4", true), ("@dot((1 2 3),(1 2 4))=S_4", false)]);
    // 2 つの数・ベクトルは、内積のまま
    for s in [Sets::new(), sheet(&["G=ℤ/12ℤ"])] {
        assert_eq!(s.read("@dot((1,2),(3,4))").ok(), Sets::new().read("@dot((1,2),(3,4))").ok());
    }
    refuses(&Sets::new(), "@gen(4)", "内積");
}

/// 単元の群・直積
#[test]
fn units_and_products() {
    let s = sheet(&["U=(ℤ/15ℤ)^(×)"]);
    says(&s, "@gen(2)", &["{1, 2, 4, 8}"]);
    number(&s, "{ord} (2)", 4.0);
    number(&s, "[U:@gen(2)]", 2.0);
    truths(&s, &[("U≅ℤ/2ℤ×ℤ/4ℤ", true), ("U≅ℤ/8ℤ", false)]);
    let s = sheet(&["G=ℤ/2ℤ×ℤ/3ℤ"]);
    truths(&s, &[("G≅ℤ/6ℤ", true), ("G≅S_3", false), ("@gen((1,1))=G", true), ("@gen((0,1))=G", false), ("@forall(a∈G) @forall(b∈G) a+b=b+a", true)]);
    number(&s, "{ord} ((1,1))", 6.0);
    truths(&Sets::new(), &[("ℤ/2ℤ×ℤ/2ℤ≅ℤ/4ℤ", false), ("(ℤ/8ℤ)^(×)≅ℤ/2ℤ×ℤ/2ℤ", true), ("(ℤ/5ℤ)^(×)≅ℤ/4ℤ", true)]);
}

/// 部分群の全部
#[test]
fn all_subgroups() {
    says(&Sets::new(), "{Sub} (ℤ/12ℤ)", &["部分群 6 個", "正規なもの 6 個"]);
    says(&Sets::new(), "{Sub} (S_3)", &["部分群 6 個", "正規なもの 3 個"]);
    says(&Sets::new(), "{Sub} (D_4)", &["部分群 10 個", "正規なもの 6 個"]);
    says(&Sets::new(), "{Sub} (A_4)", &["部分群 10 個", "正規なもの 3 個"]);
    number(&Sets::new(), "abs({Sub} (S_4))", 30.0);
    refuses(&Sets::new(), "{Sub} (S_6)", "720");
    refuses(&Sets::new(), "{Sub} (S_7)", "5040");
}

/// 3・4. 左と右の剰余類、正規
#[test]
fn left_and_right() {
    let s = sheet(&["G=S_3", "H=(⦃e,(1 2)⦄)"]);
    truths(&s, &[("H<=G", true), ("H⊴G", false), ("H⋬G", true), ("H⊴S_3", false), ("A_3⊴S_3", true), ("@gen((1 2 3))⊴G", true)]);
    says(&s, "H⊴S_3", &["ghg⁻¹"]);
    // (1 3)H = {(1 3), (1 3)(1 2)}。(1 3)(1 2): 1→2→2、2→1→3、3→3→1 = (1 2 3)。H(1 3): (1 2)(1 3) = (1 3 2)
    says(&s, "(1 3)H", &["左剰余類 {(1 2 3), (1 3)}", "Hg = {(1 3 2), (1 3)}"]);
    says(&s, "H(1 3)", &["右剰余類 {(1 3 2), (1 3)}"]);
    truths(&s, &[
        ("@forall(g∈G) gH=Hg", false),
        ("@forall(g∈G) gHg^(-1)=H", false),
        ("@forall(g∈G) @forall(h∈H) ghg^(-1)∈H", false),
        ("⦃gH∣g∈G⦄=⦃Hg∣g∈G⦄", false),
        ("(1 3)H=⦃(1 3)h∣h∈H⦄", true),
        ("(1 3)H=⦃h(1 3)∣h∈H⦄", false),
        ("⦃gH∣g∈G⦄=G/H", true),
        ("⦃Hg∣g∈G⦄=G/H", false),
    ]);
    says(&s, "G/H", &["剰余類 3 個", "正規ではない"]);
    number(&s, "[G:H]", 3.0);
    let s = sheet(&["G=S_3", "N=A_3"]);
    truths(&s, &[("@forall(g∈G) gN=Ng", true), ("@forall(g∈G) @forall(h∈N) ghg^(-1)∈N", true), ("⦃gN∣g∈G⦄=⦃Ng∣g∈G⦄", true), ("G/N≅ℤ/2ℤ", true), ("G/N≅ℤ/3ℤ", false)]);
    says(&s, "G/N", &["剰余類 2 個", "群です"]);
    // S_4/V_4 ≅ S_3
    truths(&Sets::new(), &[("V_4⊴S_4", true), ("S_4/V_4≅S_3", true), ("S_4/V_4≅ℤ/6ℤ", false), ("A_4/V_4≅ℤ/3ℤ", true)]);
    refuses(&sheet(&["G=S_3", "H=(⦃e,(1 2)⦄)"]), "G/H≅ℤ/3ℤ", "正規");
}

/// 中心・中心化群・正規化群・交換子・共役類
#[test]
fn center_and_classes() {
    let s = sheet(&["G=D_4"]);
    says(&s, "G", &["元 8 個"]);
    says(&s, "Z(G)", &["{e, r²}"]);
    says(&s, "[G,G]", &["{e, r²}"]);
    says(&s, "C_(G)(r)", &["{e, r, r², r³}"]);
    says(&s, "@cl (s)", &["{s, r²s}"]);
    truths(&s, &[
        ("Z(G)=⦃a∣(a∈G)∧(@forall(g∈G) ag=ga)⦄", true),
        ("Z(G)=⦃a∣(a∈G)∧(@forall(g∈G) ag=g)⦄", false),
        ("C_(G)(r)=⦃g∣(g∈G)∧(gr=rg)⦄", true),
        ("@cl (s)=⦃gsg^(-1)∣g∈G⦄", true),
        ("[G,G]=@gen(⦃aba^(-1)b^(-1)∣a∈G,b∈G⦄)", true),
        ("srs=r^(-1)", true),
        ("sr=rs", false),
        ("r^(4)=e", true),
        ("r^(2)=e", false),
        ("Z(G)⊴G", true),
        ("@gen(s)⊴G", false),
        ("G/Z(G)≅ℤ/2ℤ×ℤ/2ℤ", true),
        // 定義で作った同じ群
        ("G≅@dot((1 2 3 4),(2 4))", true),
        ("G≅Q_8", false),
    ]);
    says(&s, "N_(G)(@gen(s))", &["元 4 個"]);
    truths(&sheet(&["G=Q_8"]), &[("ij=k", true), ("ji=k", false), ("ji=-k", true), ("i^(2)=-1", true), ("ijk=-1", true), ("Z(G)=⦃1,-1⦄", true), ("G≅D_4", false)]);
    truths(&Sets::new(), &[("[S_3,S_3]=A_3", true), ("[S_4,S_4]=A_4", true), ("[A_4,A_4]=A_4", false), ("Z(S_3)=⦃e⦄", true), ("Z(S_4)=A_4", false)]);
    // S_3 の共役類は {e}・互換 3 個・3 の巡回 2 個
    let s = sheet(&["G=S_3"]);
    says(&s, "@cl (G)", &["共役類 3 個"]);
    says(&s, "@cl ((1 2))", &["元 3 個"]);
    says(&s, "@relcl(G) ((1 2 3))", &["{(1 2 3), (1 3 2)}"]);
}

/// 5. 作用
#[test]
fn actions() {
    let square = |g: &str| sheet(&[&format!("G={g}"), "X=(⦃1,2,3,4⦄)", "G↷X"]);
    let s = square("D_4");
    says(&s, "G↷X", &["軌道 1 個", "群の元 8 個"]);
    says(&s, "G*1", &["軌道 {1, 2, 3, 4}", "8 = 4 · 2"]);
    says(&s, "G_(1)", &["固定群 {e, s}"]);
    truths(&s, &[("abs(G)=abs(G*1) abs(G_(1))", true), ("abs(G)=abs(G*1)", false), ("abs(X/G)=((1)/(abs(G))) @sumset(g; g∈G) abs(X^(g))", true)]);
    // 対角の向かいどうしを入れ替えるだけの群では、軌道が分かれる
    let s = sheet(&["G=@gen((1 3))", "X=(⦃1,2,3,4⦄)", "G↷X", "sigma*k=sigma(k)"]);
    says(&s, "X/G", &["軌道 3 個", "{1, 3}"]);
    says(&s, "X^((1 3))", &["{2, 4}"]);
    says(&s, "{Orb} (1)", &["{1, 3}"]);
    says(&s, "{Stab} (2)", &["元 2 個"]);
    // 頂点を 2 色で塗る: 回すだけなら 6 通り、裏返しも入れて 6 通り。3 頂点は 4 通り
    for (g, n, count) in [("@gen((1 2 3 4))", 4, 6.0), ("D_4", 4, 6.0), ("@gen((1 2 3))", 3, 4.0), ("@gen((1 2 3 4 5 6))", 6, 14.0), ("D_6", 6, 13.0)] {
        let s = sheet(&[&format!("G={g}"), &format!("X=⦃0,1⦄^({n})"), "G↷X"]);
        number(&s, "abs(X/G)", count);
        number(&s, "((1)/(abs(G))) @sumset(g; g∈G) abs(X^(g))", count);
    }
    // 自分への共役の作用: 軌道は共役類
    let s = sheet(&["G=S_3", "G↷G", "g*x=gxg^(-1)"]);
    says(&s, "G↷G", &["軌道 3 個"]);
    // ℤ/6 が ℤ/6 に足し算で
    let s = sheet(&["G=ℤ/6ℤ", "X=ℤ/6ℤ", "G↷X", "g*x=x+2g"]);
    number(&s, "abs(X/G)", 2.0);
    // 組の集合だけの行も、作用する集合なら名前として読む
    says(&sheet(&["G=D_4", "G↷X"]), "X=(⦃0,1⦄×⦃0,1⦄×⦃0,1⦄×⦃0,1⦄)", &["組 16 個"]);
    // 作用にならない決め方
    refuses(&sheet(&["G=ℤ/6ℤ", "X=ℤ/6ℤ", "g*x=x+g^(2)"]), "G↷X", "作用になっていません");
    refuses(&sheet(&["G=S_3", "g*x=gx^(-1)"]), "G↷G", "作用になっていません");
    // 自分自身を使う決め方・添字の中の群の元で、止まらなくならない
    refuses(&sheet(&["G=S_3", "X=(⦃1,2,3⦄)", "g*x=1+gx"]), "G↷X", "置換の演算は合成");
    assert!(sheet(&["f(x)=abs(x)"]).read("D_(sym)f(0)").is_ok());
    for row in ["S_(s)", "D_(r)", "ℤ/sℤ", "@gen(@gauss(2))"] {
        assert!(sheet(&["G=S_(s)"]).read(row).is_err(), "{row}");
    }
    refuses(&sheet(&["G=S_4", "X=(⦃1,2,3⦄)"]), "G↷X", "X に入りません");
}

/// 6. 符号の核・置換の共役
#[test]
fn signs_and_conjugates() {
    let s = Sets::new();
    truths(&s, &[("@ker sign =A_4", true), ("@ker sign =S_4", false), ("A_5= @ker sign", true), ("A_4=[S_4,S_4]", true), ("A_4=[A_4,A_4]", false)]);
    let s = sheet(&["@op(sign;S_4;⦃1,-1⦄)"]);
    truths(&sheet(&["@op(sign;S_4;(1,-1))"]), &[("@ker sign=A_4", true)]);
    truths(&s, &[("@ker sign=A_4", true), ("S_4/ @ker sign≅ Im sign", true)]);
    says(&s, "@ker sign", &["元 12 個"]);
    truths(&sheet(&["sigma=(1 2 3)", "tau=(1 2)"]), &[("sigma tau sigma^(-1)=(2 3)", true), ("sigma tau sigma^(-1)=(1 3)", false), ("(1 2 3)^(-1)=(1 3 2)", true), ("(1 2 3)^(2)=(1 2 3)", false)]);
    // (1 2)(2 3) = (1 2 3) の 2 乗
    says(&s, "[(1 2),(2 3)]", &["(1 3 2)"]);
    truths(&sheet(&["H=(⦃e,(1 2)⦄)", "K=(⦃e,(1 3)⦄)"]), &[("H∪K<=S_3", false), ("H∩K<=S_3", true), ("HK<=S_3", false), ("H∪K=⦃e,(1 2),(1 3)⦄", true)]);
    says(&sheet(&["H=(⦃e,(1 2)⦄)", "K=(⦃e,(1 3)⦄)"]), "H∪K", &["元 3 個"]);
}

/// 群の言葉の無い行は、今までの答えのまま
#[test]
fn other_rows_stay() {
    let s = sheet(&["G=ℤ/12ℤ", "H=(⦃0,4,8⦄)"]);
    for (row, word) in [("H", "0, 4, 8"), ("G∖⦃0⦄", "11 個"), ("⦃a∣(a∈G)∧(2a=0)⦄", "2 個: 0, 6")] {
        says(&s, row, &[word]);
    }
    number(&Sets::new(), "abs(S_4)", 24.0);
    // 群の無い一覧では、画面が渡した宣言の行は、無いのと同じ
    let plain = sheet(&["A=(⦃1,2⦄)", "B=(⦃1,2,3⦄)"]);
    let declared = sheet(&["A=(⦃1,2⦄)", "A⊆B", "B=(⦃1,2,3⦄)", "A<=B", "g*x=x+g"]);
    for row in ["A∪B", "A⊆B", "B⊆A", "abs(B)", "x^(2)+y^(2)=1"] {
        assert_eq!(declared.read(row), plain.read(row), "{row}");
    }
    says(&Sets::new(), "S_3", &["S_3 の置換 6 個"]);
    // 剰余の集合の直積だけの行は、トーラスの上の点の図のまま
    says(&Sets::new(), "ℤ/4ℤ×ℤ/5ℤ", &["20 個の類", "トーラス"]);
    says(&Sets::new(), "G=ℤ/4ℤ×ℤ/5ℤ", &["20 個の類"]);
    // A_4・D_4 という名前を自分で決めていれば、それ（番号つきの集合・点・数列）
    for (def, row) in [
        ("D_(n)=⦃(x,y)∣x^(2)+y^(2)<=n⦄", "D_2"),
        ("D_1=⦃(x,y)∣x^(2)+y^(2)<=1⦄", "D_1"),
        ("A=⟦0,dx;dy,0⟧", "A_13"),
        ("f(x)=x^(3)", "D_(q)f(1)"),
        ("G=⦃sigma∣(sigma∈S_4)∧(sign ( sigma )=1)⦄", "G⊆H"),
        ("A_(n)=⦃x∣0<x<n⦄", "A_4"),
        ("S_(n)=n^(2)", "S_3"),
    ] {
        let got = sheet(&[def]).read(row).unwrap_or_else(|e| e);
        assert!(!got.contains("群") && !got.contains("置換"), "{def} の後の {row}: {got}");
    }
    says(&Sets::new(), "D_2", &["群 {e, r, s, rs}"]);
    // 条件で選んだ部分集合も、群の言葉を使えば群の中
    let s = sheet(&["H=⦃sigma∣(sigma∈S_4)∧(sigma(1)=1)⦄"]);
    says(&s, "H", &["S_4 の置換 6 個"]);
    truths(&s, &[("H<=S_4", true), ("H⊴S_4", false), ("H≅S_3", true)]);
    number(&s, "[S_4:H]", 4.0);
    number(&Sets::new().slider("A4", 3.0), "A_4+1", 4.0);
}

/// スライダーで動かす
#[test]
fn sliders_move_the_coset() {
    for (k, want) in [(0.0, "{0, 4, 8}"), (1.0, "{1, 5, 9}"), (6.0, "{2, 6, 10}")] {
        let s = sheet(&["G=ℤ/12ℤ", "H=@gen(4)"]).slider("a", k);
        says(&s, "a+H", &[want]);
        assert!(s.used_sliders("a+H").unwrap().contains(&"a".to_string()));
        assert!(s.used("a+H").unwrap().contains(&"H".to_string()));
    }
    let s = sheet(&["G=ℤ/12ℤ", "H=@gen(4)"]).slider("a", 0.5);
    refuses(&s, "a+H", "整数");
    let s = sheet(&["G=ℤ/nℤ"]).slider("n", 10.0);
    says(&s, "@gen(4)", &["{0, 2, 4, 6, 8}"]);
    says(&Sets::new().slider("n", 3.0), "{Sub} (S_(n))", &["部分群 6 個"]);
}
