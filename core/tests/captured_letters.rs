//! 引数と同じ文字を使う値の定義。$a=(2,b,1)$ と $m(b)=\max_{x\in D}a^\top x$ の $b$ は同じもの。値は手計算

#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

/// 値の厳密な文（スライダー b = 1.5 の有る・無し）
fn exact(row: &str, defs: &[&str], slider: bool) -> (String, String) {
    let all = [4.0, 0.0, 1.5, 0.0];
    let (names, values) = if slider { ("n,b", &all[..]) } else { ("n", &all[..2]) };
    let r = graph_core::exact_eval(row, &defs.join("\n"), names, values, "", 0.0);
    (r.latex(), r.reason())
}

#[track_caller]
fn is(row: &str, defs: &[&str], want: &str) {
    for slider in [false, true] {
        let (got, why) = exact(row, defs, slider);
        assert_eq!(got, want, "{defs:?} | {row}（スライダー {slider}）: {why}");
    }
}

#[test]
fn a_value_that_uses_the_letter_of_the_argument() {
    is("h(3)", &["a=b+1", "h(b)=a*b"], "12");
    is("h(3)", &["h(b)=a*b", "a=b+1"], "12");
    // 2 段
    is("h(3)", &["c=b^2", "a=c+1", "h(b)=a*b"], "30");
    is("p(2,5)", &["s=k+l", "p(k,l)=s^2"], "49");
    // 座標の文字は、前からこの読み
    is("h(3)", &["a=x+1", "h(x)=a*x"], "12");
}

#[test]
fn letters_with_another_meaning_stay() {
    // 和の中だけで動く b は、引数の b ではない
    let (_, why) = exact("h(3)", &["a=@sum(b,1,3) b", "h(b)=a*b"], false);
    assert!(!why.contains("引数"), "{why}");
    let note = |defs: &[&str], row: &str| defs.iter().chain([&row]).fold(Sets::new().slider("b", 1.5).slider("k", 2.0).slider("a", 2.5), |s, d| s.def(d)).read(row).unwrap();
    assert!(note(&["a=b+1"], "h(b)=a*b").contains("a の中の b は、h の引数の b と読みました"));
    for (defs, row) in [(["a=k+1"], "h(b)=a*b"), (["a=b+1"], "h(c)=a*c")] {
        assert!(!note(&defs, row).contains("引数の"), "{defs:?} {row}");
    }
}

#[test]
fn the_largest_product_over_a_polytope() {
    // |x₁|+…+|x₄| ≤ 1 の上の最大は、係数の絶対値の最大 max(2, |b|)
    let d = "D= ⦃x∣(x∈ℝ^(n))∧(@sum(i,1,n) abs(x_(i))<=1)⦄";
    let row = |a, r: &str| {
        let s = [d, a, "m(b)= @choicemax(x∈D) a^(T)x"].iter().fold(Sets::new().slider("n", 4.0).slider("b", 1.5), |s, d| s.def(d));
        let k = s.read(r).unwrap();
        let m = s.half(20.0).solid().mesh(r);
        let z = m.positions().chunks_exact(3).map(|c| c[2]).find(|z| z.is_finite()).unwrap();
        (z, k)
    };
    let a = "a=(2,b,1,…,1)∈ℝ^(n)";
    for (b, want) in [("0", 2.0), ("2", 2.0), ("3", 3.0), ("(-5)", 5.0)] {
        assert_eq!(row(a, &format!("m({b})")).0, want, "{b}");
    }
    let text = row(a, "m(3)").1;
    assert!(text.contains("b = 2 では (0, 1, 0, 0)・(1, 0, 0, 0) を結ぶ辺の全部"), "{text}");
    // 係数を変える: max(3, |2b|)
    for (b, want) in [("1", 3.0), ("1.5", 3.0), ("4", 8.0)] {
        assert_eq!(row("a=(1,-3,2*b,0)", &format!("m({b})")).0, want, "{b}");
    }
}

/// 定義の本体の積分・和の変数は、渡した値の中の同じ文字と混ざらない。$G(a)=\int_0^1ax\,dx=a/2$ の $G(x)$ は $x/2$
#[test]
fn letters_of_integrals_and_sums_stay_inside() {
    let g = "G(a)=@int(x,0,1)(a x)";
    is("@int(x,0,2)(G(x))", &[g], "1");
    is("@lim(x,2) G(x)", &[g], "1");
    is("@sum(x,1,3) G(x)", &[g], "3");
    // 2 段: H(x) = ∫₀¹ G(t x) dt = x/4
    is("@int(x,0,4)(H(x))", &[g, "H(a)=@int(t,0,1)(G(a t))"], "2");
    is("@int(t,0,4)(H(t))", &[g, "H(a)=@int(t,0,1)(G(a t))"], "2");
    // 和の番号（a_k = 1 + 2 + … + k）
    is("@sum(k,1,3) a_(k)", &["a_(n)=@sum(k,1,n) k"], "10");
}

/// ガウス関数のフーリエ変換は、自分自身。前は積分の $x$ と混ざって「実数の解はありません」と答えた
#[test]
fn the_transform_of_a_gaussian_at_x() {
    let defs = ["f(x)=e^(- pi x^2)", "{hat_f}({xi})=@int(x,-∞,∞)(f(x)e^(-2 pi i x {xi}))"];
    for row in ["{hat_f}(x)=f(x)", "{hat_f}(x)=2f(x)"] {
        let (got, _) = exact(row, &defs, false);
        assert!(row.contains('2') || !got.contains("ありません"), "{row}: {got}");
    }
    is("{hat_f}(1)", &defs, r"e^{-\pi}");
}

/// ギリシャ文字の恒等式も、a・b と同じに判定する
#[test]
fn identities_in_greek_letters() {
    let read = |defs: &[&str], row: &str| defs.iter().fold(Sets::new().set("line=true"), |s, d| s.def(d)).read(row).unwrap_or_else(|e| format!("誤り: {e}"));
    let hat = ["f(x)=e^(- pi x^2)", "{hat_f}({xi})=@int(x,-∞,∞)(f(x)e^(-2 pi i x {xi}))"];
    for (defs, row, mark) in [
        (&hat[..], "{hat_f}({xi})=f({xi})", "成り立つ"),
        (&hat[..], "{hat_f}({xi})=2f({xi})", "（偽）"),
        (&["G(a)=@int(x,0,1)(a x)"][..], "G({tau})={tau}/2", "（真）"),
        (&["G(a)=@int(x,0,1)(a x)"][..], "G({tau})={tau}/3", "（偽）"),
        (&[][..], "({xi}+{eta})^2={xi}^2+2{xi} {eta}+{eta}^2", "（真）"),
    ] {
        let got = read(defs, row);
        assert!(got.contains(mark), "{defs:?} {row}: {got}");
    }
}
