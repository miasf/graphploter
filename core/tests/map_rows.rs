//! 平面の写像の、教科書の書き方の行（`complex_rows/plane_maps.rs`）。答えは手計算。正しい主張と、間違った主張を対で

#[path = "common/rows.rs"]
mod rows;

use rows::{check, Sets};

const MIX: &str = "f(z)=z^(2)+((conj(z))/(2))";
const SHEAR: &str = "F(x,y)=(x+y,y)";
const FOLD: &str = "F(u,v)=(u^(2),v) ; D=⦃(x,y)∣(x,y)∈[-1,1]×[0,1]⦄";
const TWO: &str = "F(u,v)=(u^(2)-v,v^(2)-u)";

/// f(z) に掛けた ∂_x・∂_y の演算子（前は f を定数と見て、0 や偽と答えた行）
#[test]
fn operators_on_a_complex_function() {
    check(&[
        (MIX, "((1)/(2))( @diff(x) +i @diff(y) )f", "~0.5"),
        (MIX, "((1)/(2))( @diff(x) +i @diff(y) )f=((1)/(2))", "真"),
        (MIX, "((1)/(2))( @diff(x) +i @diff(y) )f=((1)/(3))", "偽"),
        (MIX, "((1)/(2))( @diff(x) -i @diff(y) )f=2z", "真"),
        (MIX, "((1)/(2))( @diff(x) -i @diff(y) )f=z", "偽"),
        (MIX, "((1)/(2))( @diff(x) -i @diff(y) )f(z)=2z", "真"),
        // (∂_x + i∂_y) = 2∂_z̄: z z̄ → 2z
        ("g(z)=z*conj(z)", "( @diff(x) +i @diff(y) )g=2z", "真"),
        ("g(z)=z*conj(z)", "( @diff(x) +i @diff(y) )g=2conj(z)", "偽"),
        // ラプラシアン = 4∂_z∂_z̄: |z|² → 4、正則な z³ → 0
        ("g(z)=z*conj(z)", "( @diff(x,2) + @diff(y,2) )g", "~4"),
        ("g(z)=z*conj(z)", "( @diff(x,2) + @diff(y,2) )g=4", "真"),
        ("g(z)=z^(3)", "( @diff(x,2) + @diff(y,2) )g=0", "真"),
        ("g(z)=z^(2)*conj(z)", "( @diff(x,2) + @diff(y,2) )g=0", "偽"),
        // スライダー
        ("$a=3 ; h(z)=a*conj(z)+z^(2)", "((1)/(2))( @diff(x) +i @diff(y) )h=3", "真"),
        ("$a=3 ; h(z)=a*conj(z)+z^(2)", "((1)/(2))( @diff(x) +i @diff(y) )h=2", "偽"),
    ]);
}

/// F_z・F_z̄ の添字の書き方と比
#[test]
fn slopes_and_their_ratio() {
    let third = "f(z)=z+((conj(z))/(3))";
    check(&[
        (MIX, "f_(conj(z))", "~0.5"),
        (MIX, "f_(conj(z))=1/2", "真"),
        (MIX, "f_(conj(z))=1/3", "偽"),
        (third, "abs(((f_(conj(z)))/(f_(z))))", "~0.3333333333333"),
        (third, "abs(((f_(conj(z)))/(f_(z))))=((1)/(3))", "真"),
        (third, "abs(((f_(conj(z)))/(f_(z))))=((1)/(2))", "偽"),
        (third, "abs((((@diff({bar_z}) f))/(@diff(z) f)))=((1)/(3))", "真"),
        (third, "abs(((∂f/∂ conj(z))/(∂f/∂z)))=((1)/(3))", "真"),
        (third, "abs(((∂f/∂ conj(z))/(∂f/∂z)))=3", "偽"),
        // (x + y, y): F_z = 1 − i/2、F_z̄ = i/2、比 1/√5
        (SHEAR, "F_(conj(z))=((i)/(2))", "真"),
        (SHEAR, "F_(conj(z))=-((i)/(2))", "偽"),
        (SHEAR, "F_(z)=1-((i)/(2))", "真"),
        (SHEAR, "abs(((F_(conj(z)))/(F_(z))))", "~0.4472135954999579"),
        (SHEAR, "abs((@diff({bar_z}) F)/(@diff(z) F))=((1)/(sqrt(5)))", "真"),
        (SHEAR, "abs((@diff({bar_z}) F)/(@diff(z) F))=((1)/(2))", "偽"),
        // 点の値: z² + z̄ の比は 1/(2|z|)
        ("g(z)=z^(2)+conj(z)", "abs(((g_(conj(z))(2))/(g_(z)(2))))", "~0.25"),
        // (x² − y², 2xy) = z² と同じ
        ("G(p,q)=(p^(2)-q^(2),2p q)", "G_(conj(z))=0", "真"),
        ("G(p,q)=(p^(2)-q^(2),2p q)", "G_(conj(z))=1", "偽"),
        // 分母が 0: ∞
        ("f(z)=conj(z)", "abs(((f_(conj(z)))/(f_(z))))=∞", "真"),
        ("f(z)=conj(z)", "abs(((f_(conj(z)))/(f_(z))))=1", "偽"),
    ]);
    let s = Sets::new().def("f(z)=conj(z)");
    assert!(s.read("abs(((f_(conj(z)))/(f_(z))))").unwrap().contains('∞'));
    let s = Sets::new().def("f(z)=3");
    let k = s.read("abs(((f_(conj(z)))/(f_(z))))").unwrap();
    assert!(k.contains("決まりません") && !k.contains('∞'), "{k}");
    let k = s.read("abs(((f_(conj(z)))/(f_(z))))=∞").unwrap();
    assert!(!k.contains("成り立つ"), "{k}");
}

/// 戻る点の個数（異なる点を数える）
#[test]
fn numbers_of_points_that_come_back() {
    let cos = "F(u,v)=(cos(u),v)";
    check(&[
        (FOLD, "abs(F^(-1)(((1,0))))", "~2"),
        (FOLD, "abs(F^(-1)(((1,0))))=2", "真"),
        (FOLD, "abs(F^(-1)(((1,0))))=1", "偽"),
        // 新しく打った行は、集合の印が付いて届く
        (FOLD, "abs(F^(-1)(⦃(1,0)⦄))=2", "真"),
        (FOLD, "abs(F^(-1)(⦃(1,0)⦄))=4", "偽"),
        (FOLD, "F^(-1)(⦃(1,0)⦄)", "図⦃(u,v)∣F(u,v)=(1,0)⦄"),
        (FOLD, "{count} (F) ^(-1)(⦃(1,0)⦄)=2", "真"),
        ("f(z)=z^(3)", "abs(f^(-1)(⦃1⦄))=3", "真"),
        ("f(x)=x^(2)", "abs(f^(-1)(⦃4⦄))=3", "偽"),
        (FOLD, "abs(F^(-1)(((0,0))))=1", "真"),
        (FOLD, "abs(F^(-1)(((0,0))))=2", "偽"),
        (FOLD, "abs(F^(-1)(((-1,0))))=0", "真"),
        (FOLD, "{count} (F) ^(-1)(1,0)=2", "真"),
        (FOLD, "{count} (F) ^(-1)(1,0)=3", "偽"),
        (FOLD, "abs( ⦃(u,v)∣F(u,v)=(1,0)⦄ )=2", "真"),
        (FOLD, "abs( ⦃(u,v)∣F(u,v)=(1,0)⦄ )>=3", "偽"),
        (FOLD, "F^(-1)(((1,0)))", "図⦃(u,v)∣F(u,v)=(1,0)⦄"),
        (TWO, "abs( ⦃(u,v)∣((u,v)∈[-∞,∞]×[-∞,∞])∧(F(u,v)=(0,0))⦄ )=2", "真"),
        (TWO, "abs(F^(-1)(((0,0))))=4", "偽"),
        ("f(z)=z^(3)", "abs(f^(-1)( @fracpart(1) ))=3", "真"),
        ("f(z)=z^(3)", "abs(f^(-1)( @fracpart(1) ))=2", "偽"),
        ("f(z)=z^(3)", "abs(f^(-1)( @fracpart(0) ))=1", "真"),
        ("f(x)=x^(2)", "abs(f^(-1)( @fracpart(4) ))=2", "真"),
        ("f(x)=x^(2)", "abs(f^(-1)( @fracpart(4) ))=1", "偽"),
        ("$a=0.25 ; F(u,v)=(u^(2),v)", "abs(F^(-1)(((a,1))))=2", "真"),
        ("$a=-0.25 ; F(u,v)=(u^(2),v)", "abs(F^(-1)(((a,1))))=2", "偽"),
        ("F(u,v)=(u^(2),v) ; N(x,y)= abs( ⦃(u,v)∣F(u,v)=(x,y)⦄ )", "N(1,0)", "~2"),
        ("F(u,v)=(u^(2),v) ; N(x,y)= abs( ⦃(u,v)∣F(u,v)=(x,y)⦄ )", "N(0,3)=1", "真"),
        ("F(u,v)=(u^(2),v) ; N(x,y)= abs( ⦃(u,v)∣F(u,v)=(x,y)⦄ )", "N(0,3)=2", "偽"),
        (FOLD, "(1/2,1/2)∈F(D)", "真"),
        (FOLD, "(-1/2,1/2)∈F(D)", "偽"),
        (FOLD, "(-1/2,1/2)∉F(D)", "真"),
    ]);
    // 無限個は、数を言わない
    let e = Sets::new().def(cos).error("abs(F^(-1)(((1,0))))=1");
    assert!(e.contains("個数を決められません"), "{e}");
}

/// ∬_D … du dv の文字
#[test]
fn integrals_over_a_named_region() {
    let tri = "F(u,v)=(u^(2),v) ; D= ⦃(u,v)∣u>=0,v>=0,u+v<=1⦄";
    let over = |f: &str| format!("@intset((x,y),(x,y)∈D; {{d_u}},{{d_v}})({f})");
    let rows = [
        (FOLD, over("abs( @det DF(u,v))"), "~2"),
        (FOLD, over("abs( @det DF(u,v))") + "=2", "真"),
        (FOLD, over("abs( @det DF(u,v))") + "=1", "偽"),
        (FOLD, over("abs( @det DF)"), "~2"),
        (FOLD, over(" @det J_(F)(u,v)") + "=0", "真"),
        // f(z) = z²: ∬_D |2z|² = 4·π/2
        ("f(z)=z^(2) ; D=⦃(x,y)∣x^(2)+y^(2)<=1⦄", "@intset((x,y),(x,y)∈D; {d_A})( @det Df)=2pi".to_string(), "真"),
        ("f(z)=z^(2) ; D=⦃(x,y)∣x^(2)+y^(2)<=1⦄", "@intset((x,y),(x,y)∈D; {d_A})( @det Df)=pi".to_string(), "偽"),
        (FOLD, over(" @det DF(u,v)") + "=0", "真"),
        (FOLD, over(" @det DF(u,v)") + "=2", "偽"),
        (tri, over("abs( @det DF(u,v))") + "=1/3", "真"),
        (tri, over("abs( @det DF(u,v))") + "=1/2", "偽"),
        // 文字の順: D は (u, v) = [0,2] × [0,1]、∬u = 2、∬v = 1（dv du と書いても同じ）
        ("D= ⦃(u,v)∣0<=u<=2,0<=v<=1⦄", over("u") + "=2", "真"),
        ("D= ⦃(u,v)∣0<=u<=2,0<=v<=1⦄", "@intset((x,y),(x,y)∈D; {d_v},{d_u})(u)=2".to_string(), "真"),
        ("D= ⦃(u,v)∣0<=u<=2,0<=v<=1⦄", "@intset((x,y),(x,y)∈D; {d_v},{d_u})(u)=1".to_string(), "偽"),
    ];
    let table: Vec<(&str, &str, &str)> = rows.iter().map(|r| (r.0, r.1.as_str(), r.2)).collect();
    check(&table);
}

/// 像そのものの面積: 正確に求まらなければ、近似の一致は「真」と言わず、離れていれば偽
#[test]
fn areas_of_images() {
    let area = |defs: &[&str], row: &str| defs.iter().fold(Sets::new(), |s, d| s.def(d)).read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
    let fold = ["F(u,v)=(u^(2),v)", "D=⦃(x,y)∣(x,y)∈[-1,1]×[0,1]⦄"];
    let cube = ["f(z)=z^(3)", "D= ⦃z∣(z∈ℂ)∧(abs(z)<=1)⦄"];
    let uneven = ["F(u,v)=(u^(2),v)", "D=⦃(x,y)∣(x,y)∈[-1,2]×[0,1]⦄"];
    for (defs, row, want) in [
        // 成分がそれぞれ 1 つの文字だけの写像は、像が長方形なので正確に（varieties/folds.rs）
        (&fold, "{Area} (F(D))", "面積 1"),
        (&fold, "{lambda} (F(D))", "面積 1"),
        (&fold, "@intset((x,y),(x,y)∈F(D); {d_A})(1)", "≈ 1（近似）"),
        (&uneven, "@intset((x,y),(x,y)∈F(D); {d_A})(1)", "≈ 4（近似）"),
        // ∬x = [0,4] で 8
        (&uneven, "@intset((x,y),(x,y)∈F(D); {d_A})(x)", "≈ 8（近似）"),
        (&cube, "{Area} (f(D))", "≈ 3.141"),
        (&fold, "{Area} (F(D))=1", "成り立つ（真）"),
        (&fold, "{Area} (F(D))=2", "成り立たない（偽）"),
        (&cube, "{Area} (f(D))= pi", "近似では一致します"),
        (&cube, "{Area} (f(D))=3 pi", "成り立たない（偽）"),
        (&fold, "{Area} (F(D))= @intset((x,y),(x,y)∈D; {d_u},{d_v})(abs( @det DF(u,v)))", "成り立たない（偽）"),
        (&fold, "{Area} (F(D))<= @intset((x,y),(x,y)∈D; {d_u},{d_v})(abs( @det DF(u,v)))", "成り立つ（真）"),
        (&fold, "{Area} (F(D))> @intset((x,y),(x,y)∈D; {d_u},{d_v})(abs( @det DF(u,v)))", "成り立たない（偽）"),
        (&fold, "∂F(D)=F(∂D)", "成り立たない（偽）"),
    ] {
        let k = area(defs, row);
        assert!(k.starts_with(want), "{row}: {k}（{want} のはず）");
    }
    // 重ならず、向きも保つ写像は、今までの正確な値のまま。裏返すだけの写像は負にしない
    let square = "D=⦃(x,y)∣(x,y)∈[-1,1]×[0,1]⦄";
    check(&[(&format!("F(u,v)=(2u,v) ; {square}"), "@intset((x,y),(x,y)∈F(D); {d_A})(1)", "=4")]);
    // 1 次の写像は正確に
    let swap = format!("F(u,v)=(v,u) ; {square}");
    check(&[
        (&swap, "@intset((x,y),(x,y)∈F(D); {d_A})(1)", "=2"),
        (&swap, "@intset((x,y),(x,y)∈F(D); {d_A})(1)=2", "真"),
        (&swap, "@intset((x,y),(x,y)∈F(D); {d_A})(1)=-2", "偽"),
        (&swap, "{lambda} (F(D))=2", "真"),
        (&swap, "{Area} (F(D))=3", "偽"),
        (&swap, "{area} (F(D))", "=2"),
    ]);
    assert!(area(&["F(u,v)=(2u+v,v)", square], "∂F(D)=F(∂D)").starts_with("近似では一致します"));
    // 名前の無い Area は area と同じ
    check(&[("D=⦃(x,y)∣x^(2)+y^(2)<=1⦄", "{Area} (D)", "=\\pi")]);
    // 有界でない領域
    let e = Sets::new().def("F(u,v)=(u^(2),v)").def("D=⦃(x,y)∣x>=0⦄").error("{Area} (F(D))");
    assert!(e.contains("有界"), "{e}");
}

/// F(D) = S は、関数の定義でなく集合の等式
#[test]
fn an_image_equals_a_set() {
    let uneven = "F(u,v)=(u^(2),v) ; D=⦃(x,y)∣(x,y)∈[-1,2]×[0,1]⦄";
    check(&[(uneven, "F(D)=[0,4]×[0,1]", "真"), (uneven, "F(D)=[1,4]×[0,1]", "偽"), (uneven, "F(D)=[0,5]×[0,1]", "偽")]);
}

/// 今まで正しく答えていた行は、そのまま
#[test]
fn other_rows_are_untouched() {
    // 個数の関数の定義の行は、グラフのまま（戻る点の個数の定義と取り違えない）
    let row = "c(n)=abs(⦃k∣(k∈ℤ)∧(1<=k<=n)⦄)";
    let kind = Sets::new().def(row).read(row).unwrap();
    assert!(!kind.contains("戻る点"), "{kind}");
    check(&[
        (MIX, "(@diff({bar_z}) f)", "=\\frac{1}{2}"),
        (MIX, "(@diff({bar_z}) f) =((1)/(2))( @diff(x) f +i @diff(y) f )", "真"),
        (MIX, "(@diff({bar_z}) f) =((1)/(2))( @diff(x) f -i @diff(y) f )", "偽"),
        (SHEAR, "(@diff({bar_z}) F)", "=\\left(\\frac{1}{2}+\\frac{1}{2}i,\\frac{1}{2}i\\right)"),
        (TWO, "@det DF(u,v)=4uv-1", "真"),
        (TWO, "@det DF(u,v)=4uv+1", "偽"),
        ("f(x,y)=x^(2) y", "( @diff(x) + @diff(y) )f=2x y+x^(2)", "真"),
        ("f(x)=x^(2)", "abs(f(-3))", "~9"),
        // 整数の条件の個数の関数は、戻る点の個数ではない
        ("c(n)=abs(⦃k∣(k∈ℤ)∧(1<=k<=n)⦄)", "c(5)", "~5"),
        ("D=⦃(x,y)∣x^(2)+y^(2)<=1⦄", "@intset((x,y),(x,y)∈D; {d_A})(1)", "=\\pi"),
        ("f(z)=z^(3)", "abs( ⦃z∣(z∈ℂ)∧(f(z)=1)⦄ )=3", "真"),
    ]);
}
