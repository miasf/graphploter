//! 像の 1 点に来る元の上の和・個数（`core/src/discrete/real_index.rs`・`core/src/textbook/fibre_sums.rs`）と、
//! 量 $Y=g(X)$ の密度・分布関数（`core/src/views/random/folding.rs`）。答えは手計算。
//! 1 行が（ほかの行の定義, 行, 期待する答え）。書き方は `common/rows.rs`
#[path = "common/rows.rs"]
mod rows;

const X: &str = "X=(⦃-3,-2,-1,0,1,2,3⦄) ; g(x)=x^(2)-1";

#[track_caller]
fn check(table: &[(&str, &str, &str)]) {
    let bad: Vec<String> = table.iter().filter_map(|(d, r, w)| rows::wrong(d, r, w).map(|e| format!("{d} ; {r}: {w} のはず: {e}"))).collect();
    assert!(bad.is_empty(), "{} 行:\n{}", bad.len(), bad.join("\n"));
}

/// 有限個の元: 重なりは集合では 1 つ、和では全部
#[test]
fn finite_sources_right() {
    check(&[
        (X, "abs(g(X))", "=4"),
        (X, "abs( ⦃x∣(x∈X)∧(g(x)=3)⦄ )", "=2"),
        (X, "@sumset(x; x∈X,g(x)=3) 1", "=2"),
        (X, "@sumset(x; x∈X,g(x)=3) x", "=0"),
        (X, "@sumset(x; x∈X,g(x)=3) x^(2)", "=8"),
        (X, "@sumset(x; x∈X,g(x)=-1) 1", "=1"),
        (X, "@sumset(x; x∈X,g(x)=4) 1", "=0"),
        (X, "@prodset(x; x∈X,g(x)=3) x", "=-4"),
        (X, "@sumset(x; x∈X∩g^(-1)(⦃3⦄)) x^(2)", "=8"),
        (X, "@sumset(x; x∈X, g(x)∈⦃0,3⦄) 1", "=4"),
        // 像の点ごとの個数を足すと、元の全部
        (X, "@sumset(y; y∈g(X)) abs( ⦃x∣(x∈X)∧(g(x)=y)⦄ )", "=7"),
        (X, "@sumset(y; y∈g(X)) y", "=10"),
        // いちばん重なる所
        (X, "@choicemax(y∈g(X)) abs( ⦃x∣(x∈X)∧(g(x)=y)⦄ )", "~2"),
        (X, "@choicemin(y∈g(X)) abs( ⦃x∣(x∈X)∧(g(x)=y)⦄ )", "~1"),
        (X, "@choicemax(y∈g(X)) y", "~8"),
        ("A=(⦃1,2,3⦄) ; B=(⦃1,2⦄)", "@sumset(s; s∈⦃a+b∣a∈A,b∈B⦄) s", "=14"),
        // 名前・式・元を替えて
        ("K=(⦃0,1,2,3,4,5,6⦄) ; r(k)= mod (k^(2),7)", "@sumset(k; k∈K,r(k)=2) k", "=7"),
        ("K=(⦃0,1,2,3,4,5,6⦄) ; r(k)= mod (k^(2),7)", "@sumset(k; k∈K,r(k)=2) 1", "=2"),
        ("H=(⦃((1)/(2)),((3)/(2)),((5)/(2))⦄)", "@sumset(t; t∈ ⦃s∣(s∈H)∧(s^(2)=((9)/(4)))⦄) t", "=\\frac{3}{2}"),
    ]);
}

/// 元が実数の範囲: 整数でない元を落とさない
#[test]
fn real_sources_right() {
    let g = "g(x)=x^(2)";
    check(&[
        ("", "@sumset(x; x∈ ⦃t∣(t∈[-1,3])∧(t^(2)=((1)/(4)))⦄) ((1)/(abs(2x)))", "=2"),
        ("", "@sumset(x; x∈[-1,3],x^(2)=((1)/(4))) ((1)/(abs(2x)))", "=2"),
        ("", "@sumset(x; x∈[-1,3],x^(2)=4) ((1)/(abs(2x)))", "=\\frac{1}{4}"),
        ("", "@sumset(x; x∈ℝ,x^(2)=2) 1", "=2"),
        ("", "@sumset(x; x∈ℝ,x^(3)-x=0) ((1)/(abs(3x^(2)-1)))", "=2"),
        ("", "@sumset(x; x∈ℝ,x^(2)=-1) 1", "=0"),
        (g, "@sumset(x; x∈g^(-1)(⦃4⦄)) ((1)/(abs(g'(x))))", "=\\frac{1}{2}"),
        (g, "@sumset(x; x∈g^(-1)(⦃4⦄)) x", "=0"),
        (g, "@sumset(x; x∈g^(-1)(⦃0⦄)) 1", "=1"),
        (g, "@sumset(x; x∈g^(-1)(⦃1,4⦄)) 1", "=4"),
        (g, "@sumset(x; x∈g^(-1)(⦃1,4⦄)) abs(x)", "=6"),
        (g, "@sumset(x; x∈g^(-1)(⦃-1,4⦄)) 1", "=2"),
        ("h(y)= @sumset(x; x∈[-1,3],x^(2)=y) ((1)/(abs(2x)))", "h(((1)/(4)))", "=2"),
        ("h(y)= @sumset(x; x∈[-1,3],x^(2)=y) ((1)/(abs(2x)))", "h(4)", "=\\frac{1}{4}"),
        ("h(y)= @sumset(x; x∈[-1,3],x^(2)=y) ((1)/(abs(2x)))", "h(-1)", "=0"),
        ("h(y)= @sumset(x; x∈[-1,3],x^(2)=y) ((1)/(abs(2x)))", "h(16)", "=0"),
        ("c(y)= @sumset(x; x∈[-1,3],x^(2)=y) 1", "c(0)", "=1"),
        ("q(s)= @sumset(u; u∈ ⦃t∣(t∈[0,4])∧((t-1)^(2)=s)⦄) 1", "q(((1)/(4)))", "=2"),
        ("q(s)= @sumset(u; u∈ ⦃t∣(t∈[0,4])∧((t-1)^(2)=s)⦄) 1", "q(4)", "=1"),
        // 整数を動く番号は、今までどおり
        ("", "@sumset(n; n∈[1,10]) n", "=55"),
        ("", "@sumset(n; n∈ℤ,n^(2)=4) 1", "=2"),
        ("", "@sumset(d; d∣12) d", "=28"),
    ]);
}

/// 関数の引数に、番号と同じ名前の座標を入れる: $n(y)=\sum_{x\in A,\,x\le y}1$ の $n(x)$ は、条件が $x\le x$ にならない
#[test]
fn arguments_named_like_the_index_right() {
    let steps = "A=(⦃1,2,3⦄) ; n(y)= @sumset(x; x∈A,x<=y) 1";
    let twice = "n(y)= @sumset(x; x∈ℝ,x^(2)=y) x^(2)";
    check(&[
        (steps, "@int(x,0,4)(n(x))", "~6"),
        (steps, "@int(y,0,4)(n(y))", "~6"),
        (twice, "@int(x,1,4)(n(x))", "~15"),
        ("n(y)= @sumset(x; x∈ ⦃x∣x^(2)=y⦄) x^(2)", "@int(x,1,4)(n(x))", "~15"),
        ("g(x)=x^(2) ; n(y)= @sumset(x; x∈g^(-1)(⦃y⦄)) ((1)/(abs(g'(x))))", "@int(x,1,4)(n(x))", "~2"),
        ("", "@sumset(x; x∈ℝ,e^(x)=2) e^(x)", "=2"),
    ]);
}

/// 逆像の個数・平面の写像
#[test]
fn preimages_right() {
    let f = "F(x,y)=(x^(2)-y^(2),2xy)";
    check(&[
        ("g(x)=x^(3)-3x ; n(y)= abs(g^(-1)(⦃y⦄))", "n(1)", "~3"),
        ("g(x)=x^(3)-3x ; n(y)= abs(g^(-1)(⦃y⦄))", "n(2)", "~2"),
        ("g(x)=x^(3)-3x ; n(y)= abs(g^(-1)(⦃y⦄))", "n(5)", "~1"),
        ("g(x)=x^(2)-1 ; m(x)= abs(g^(-1)(⦃x⦄))", "m(3)", "~2"),
        ("X=(⦃-3,-2,-1,0,1⦄) ; g:X→ℝ ; g(x)=x^(2)-1 ; n(y)= abs(g^(-1)(⦃y⦄))", "n(3)", "~1"),
        ("X=(⦃-3,-2,-1,0,1⦄) ; @arrow g=⦃(x,y)∣((x,y)∈X×ℝ)∧(y=x^(2)-1)⦄", "abs(g^(-1)(⦃3⦄))", "=1"),
        ("X=(⦃-3,-2,-1,0,1⦄) ; @arrow g=⦃(x,y)∣((x,y)∈X×ℝ)∧(y=x^(2)-1)⦄", "abs(g^(-1)(⦃0,3⦄))", "=3"),
        (f, "@sumset((x,y); (x,y)∈F^(-1)(⦃(3,4)⦄)) 1", "=2"),
        (f, "@sumset((x,y); (x,y)∈F^(-1)(⦃(3,4)⦄)) x", "=0"),
        // |det DF| = 4(x² + y²) = 20 が 2 つ
        (f, "@sumset((x,y); (x,y)∈F^(-1)(⦃(3,4)⦄)) ((1)/(4(x^(2)+y^(2))))", "=\\frac{1}{10}"),
        (f, "@sumset((x,y); (x,y)∈ℝ×ℝ,F(x,y)=(3,4)) ((1)/(4(x^(2)+y^(2))))", "=\\frac{1}{10}"),
        (f, "@sumset((x,y); (x,y)∈F^(-1)(⦃(3,4)⦄)) ((1)/(abs( @det J_(F)(x,y))))", "=\\frac{1}{10}"),
    ]);
}

/// 平面の写像の重みの定義の行は、誤りでなく定義
#[test]
fn definitions_waiting_for_values() {
    let k = rows::Sets::new().def("F(x,y)=(x+y,x-y)");
    let row = "w(u,v)= @sumset((x,y); (x,y)∈F^(-1)(⦃(u,v)⦄)) ((1)/(abs( @det DF(x,y))))";
    let text = k.clone().def(row).read(row).unwrap();
    assert!(text.starts_with("w の定義"), "{text}");
    check(&[(&format!("F(x,y)=(x+y,x-y) ; {row}"), "w(3,4)", "=\\frac{1}{2}")]);
}

/// 複素数の番号: 根の全部を数える
#[test]
fn complex_sources_right() {
    let h = "h(z)=z^(3)";
    check(&[
        (h, "@sumset(z; z∈h^(-1)(⦃8⦄)) 1", "=3"),
        (h, "abs(h^(-1)(⦃8⦄))", "~3"),
        (h, "@sumset(w; w∈h^(-1)(⦃8⦄)) w", "=0"),
        ("", "@sumset(z; z∈ℂ,z^(2)+1=0) 1", "=2"),
        ("", "@sumset(z; z∈ℂ,z^(2)+1=0) z^(2)", "=-2"),
        ("", "@sumset(z; z^(3)=8) 1", "=3"),
        // 実数の文字なら、実数の根だけ
        ("h(x)=x^(3)", "@sumset(x; x∈h^(-1)(⦃8⦄)) 1", "=1"),
    ]);
    // 並べられない番号を、整数だけで数えない
    for row in ["@sumset(z; z∈ℂ, e^(z)=1) 1", "@sumset(z; z∈ℂ, abs(z)=1) 1"] {
        assert!(rows::Sets::new().read(row).is_err(), "{row}: {:?}", rows::Sets::new().read(row));
    }
}

/// 関係の合成の組の数・矢印で決めた写像の像・並べた集合の上の一様分布
#[test]
fn relations_and_draws_right() {
    let pairs = "R=(⦃(1,2),(2,3),(1,4)⦄) ; S=(⦃(2,5),(4,5),(3,6)⦄)";
    let less = "A=(⦃1,2,3,4⦄) ; R=⦃(x,y)∣((x,y)∈A×A)∧(x<y)⦄";
    let same = "A=(⦃1,2,3,4,5,6⦄) ; R=⦃(x,y)∣((x,y)∈A×A)∧( mod (x-y,3)=0)⦄";
    let arrow = "@arrow g=⦃(x,y)∣((x,y)∈ℝ×ℝ)∧(y=x^(2)-1)⦄";
    let die = "X∼U(⦃-3,-2,-1,0,1,2,3⦄) ; Y=X^(2)-1";
    check(&[
        // (1,5) は 2 通りの途中があっても 1 組
        (pairs, "abs(S∘R)", "=2"),
        (pairs, "abs(R∘S)", "=0"),
        (&format!("{pairs} ; T=S∘R"), "abs(T)", "=2"),
        (less, "abs(R∘R)", "=3"),
        (less, "abs(R^(-1))", "=6"),
        (less, "abs(R^(-1)∘R)", "=9"),
        (less, "abs(R∘R^(-1))=9", "真"),
        (less, "abs(R∘R^(-1))=6", "偽"),
        (same, "R∘R=R", "真"),
        (same, "R=R^(-1)", "真"),
        (less, "R∘R=R", "偽"),
        (less, "R^(-1)=R", "偽"),
        (less, "(R∘R)=R", "偽"),
        (less, "R∘R≠R", "真"),
        (same, "R∘R≠R", "偽"),
        (pairs, "(S∘R)^(-1)=R^(-1)∘S^(-1)", "真"),
        (pairs, "(S∘R)^(-1)=S^(-1)∘R^(-1)", "偽"),
        (pairs, "abs((S∘R)^(-1))", "=2"),
        (less, "abs(R∘R∘R)", "=1"),
        (pairs, "abs(S∘R)=2", "真"),
        (pairs, "abs(S∘R)=3", "偽"),
        (arrow, "g([0,2])=⦃x∣x∈([-1,3])⦄", "真"),
        (arrow, "g([0,2])=⦃x∣x∈([0,3])⦄", "偽"),
        (die, " @prob(@cases(1,Y=3;0))", "=\\frac{2}{7}"),
        (die, " @prob(@cases(1,Y=4;0))", "=0"),
        ("A=(⦃1,2,3,4⦄) ; Z∼U(A)", " @prob(@cases(1,Z>2;0))", "=\\frac{1}{2}"),
    ]);
}

/// 量の密度・分布関数: 来る元の全部から
#[test]
fn densities_right() {
    let q = "X∼U(-1,3) ; Y=X^(2)-2X";
    let c = "X∼U(-2,2) ; Y=X^(3)-3X";
    let s = "X∼U(0,2 pi ) ; Y= sin X";
    let near = |defs: &str, row: &str, want: f64| {
        let k = rows::Sets::new();
        let k = defs.split(" ; ").fold(k, |k, d| k.def(d));
        let text = k.read(row).unwrap_or_else(|e| panic!("{defs} ; {row}: {e}"));
        let got: f64 = text.trim_start_matches("値 ").split('（').next().unwrap().replace('−', "-").parse().unwrap_or_else(|_| panic!("{row}: {text}"));
        assert!((got - want).abs() < 2e-6 * want.abs().max(1.0), "{defs} ; {row}: {text}（正しくは {want}）");
    };
    // (x − 1)² − 1 = 0 は x = 0, 2 で傾き ∓2: ¼(½ + ½)
    near(q, "f_(Y)(0)", 0.25);
    near(q, "f_(Y)(3)", 0.125);
    near(q, "f_(Y)(4)", 0.0);
    // 0, ±√3 で傾き −3, 6, 6
    near(c, "f_(Y)(0)", 1.0 / 6.0);
    // 1/(π√(1 − y²))。0 では端の 0・2π と中の π
    near(s, "f_(Y)(0)", std::f64::consts::FRAC_1_PI);
    near(s, "f_(Y)(((1)/(2)))", 2.0 / (std::f64::consts::PI * 3f64.sqrt()));
    near("Z∼N(0,1) ; W=Z^(2)+Z", "f_(W)(0)", (1.0 + (-0.5f64).exp()) / (2.0 * std::f64::consts::PI).sqrt());
}

/// 真偽の対
#[test]
fn claims_right() {
    check(&[
        (X, "@sumset(x; x∈X,g(x)=3) x=0", "真"),
        (X, "@sumset(x; x∈X,g(x)=3) 1=0", "偽"),
        (X, "@sumset(y; y∈g(X)) abs( ⦃x∣(x∈X)∧(g(x)=y)⦄ )= abs(X)", "真"),
        (X, "@sumset(y; y∈g(X)) abs( ⦃x∣(x∈X)∧(g(x)=y)⦄ )= abs(g(X))", "偽"),
        ("g(x)=x^(2)", "@sumset(x; x∈g^(-1)(⦃4⦄)) ((1)/(abs(g'(x))))=((1)/(2))", "真"),
        ("g(x)=x^(2)", "@sumset(x; x∈g^(-1)(⦃4⦄)) ((1)/(abs(g'(x))))=2", "偽"),
        ("", "⦃sqrt(4-a^(2)-b^(2))∣a^(2)+b^(2)<=4⦄=[0,2]", "真"),
        ("", "⦃sqrt(4-a^(2)-b^(2))∣a^(2)+b^(2)<=4⦄=[0,4]", "偽"),
    ]);
}

/// 量の行で決めた名前の P(Y=3)=2/7 は、分布の表の一部でなく、確かめる等式
#[test]
fn laws_of_defined_quantities_right() {
    let k = rows::Sets::new().def("X∼U⦃-3,-2,-1,0,1,2,3⦄").def("Y=X^(2)-1");
    let text = k.read(" @prob(@cases(1,Y=3;0)) =((2)/(7))").unwrap();
    assert!(text.starts_with("成り立つ（真）") && text.contains("0.285714（正確）"), "{text}");
    // 決めていない名前なら、分布の表の一部のまま
    let text = rows::Sets::new().read(" @prob(@cases(1,Z=1;0)) =((1)/(6))").unwrap();
    assert!(text.contains("分布の一部"), "{text}");
}

/// 折り返しの値では、密度の 1 点の値を 0 とも大きな数とも言わない
#[test]
fn densities_at_folds_are_refused() {
    for (law, y, at) in [("X∼U(-1,1)", "Y=X^(2)", "0"), ("X∼U(-1,3)", "Y=X^(2)-2X", "-1"), ("X∼U(0,2 pi )", "Y= sin X", "1"), ("X∼N(0,1)", "Y=X^(3)", "0"), ("X∼N(0,1)", "Y=X^(3)-3X", "2")] {
        let k = rows::Sets::new().def(law).def(y);
        let e = k.read(&format!("f_(Y)({at})")).expect_err(y);
        assert!(e.contains("限りなく大きく"), "{y}: {e}");
    }
    // 端で跳ぶだけ・0 になるだけの所は、値がある
    for (law, y, at) in [("X∼U(-1,1)", "Y=2X", "0"), ("X∼U(0,1)", "Y= sqrt(X)", "0"), ("X∼N(0,1)", "Y=e^(X)", "0")] {
        let k = rows::Sets::new().def(law).def(y);
        assert!(k.read(&format!("f_(Y)({at})")).is_ok(), "{y}");
    }
}

/// 像・逆像を動く ∀・∃ と、文字で動く逆像の個数（定義のまま）。真偽の対
#[test]
fn quantifiers_over_images_and_preimages() {
    check(&[
        (X, "@forall(y∈g(X)) @exists(x∈X) g(x)=y", "真"),
        (X, "@forall(y∈g(X)) @exists(x∈X) g(x)=y+1", "偽"),
        (X, "@forall(y∈g(X)) y<=8", "真"),
        (X, "@forall(y∈g(X)) y<=7", "偽"),
        (X, "@exists(y∈g(X)) y=3", "真"),
        (X, "@exists(y∈g(X)) y=4", "偽"),
        (X, "@forall(x∈g^(-1)(⦃3⦄)) x^(2)=4", "真"),
        (X, "@forall(x∈g^(-1)(⦃3⦄)) x=2", "偽"),
        (X, "@exists(x∈X∩g^(-1)(⦃3⦄)) x=-2", "真"),
        (X, "@exists(x∈X∩g^(-1)(⦃3⦄)) x=1", "偽"),
        (X, "@sumset(y; y∈g(X)) {count} (g^(-1)(⦃y⦄)∩X)=7", "真"),
        (X, "@sumset(y; y∈g(X)) {count} (g^(-1)(⦃y⦄)∩X)=6", "偽"),
        // 区間の像・逆像
        ("f(x)=x^(2)", "@forall(y∈f([-1,2])) y<=4", "真"),
        ("f(x)=x^(2)", "@forall(y∈f([-1,2])) y>0", "偽"),
        ("f(x)=x^(2)", "@forall(x∈f^(-1)([0,4])) abs(x)<=2", "真"),
        ("f(x)=x^(2)", "@forall(x∈f^(-1)([0,4])) x>=0", "偽"),
        // 名前を変えた例: 束縛の文字が引数と同じでも、ほかの束縛とぶつかっても
        ("A=⦃1,2,3⦄ ; h(t)=2t+1", "@forall(t∈h(A)) @exists(s∈A) t=2s+1", "真"),
        ("A=⦃1,2,3⦄ ; h(t)=2t+1", "@forall(t∈h(A)) t<7", "偽"),
    ]);
}
