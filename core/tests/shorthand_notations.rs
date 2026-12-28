//! 教科書の略した書き方: 射影 π₁(A)・集合の演算の中の S¹ と D²・引数を略した積分・D_x f・A^t など。
//! 真と偽・値を手計算で。式は計算エンジンの文
#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

fn list(rows: &[&str]) -> Sets {
    rows.iter().fold(Sets::new().set("line=true"), |s, r| s.def(r))
}

#[track_caller]
fn check(rows: &[&str], claim: &str, truth: bool) {
    let k = list(rows).shape(claim).kind;
    let want = if truth { "成り立つ（真）" } else { "成り立たない（偽）" };
    assert!(k.starts_with(want), "{rows:?} {claim}: {k}");
}

/// 左の略した式と、書き下した式が等しい（`wrong` とは違う）
#[track_caller]
fn equal(rows: &[&str], short: &str, value: &str, wrong: &str) {
    check(rows, &format!("{short}={value}"), true);
    check(rows, &format!("{short}={wrong}"), false);
}

#[test]
fn projections_of_sets() {
    let disc = "A=⦃(x,y)∣x^(2)+y^(2)<1⦄";
    check(&[disc], "{pi}_1(A)=(-1,1)", true);
    check(&[disc], "{pi}_1(A)=[-1,1]", false);
    check(&[disc], "0.5∈{pr}_1(A)", true);
    check(&[disc], "1∈{pr}_1(A)", false);
    // π[A ∩ B] ⊆ π[A] ∩ π[B] で、等しいとは限らない
    let points = ["A=(⦃(0,0)⦄)", "B=(⦃(0,1)⦄)"];
    check(&points, "{pi}_(x) @gauss(A∩B)⊆{pi}_(x) @gauss(A)∩{pi}_(x) @gauss(B)", true);
    check(&points, "{pi}_(x) @gauss(A∩B)={pi}_(x) @gauss(A)∩{pi}_(x) @gauss(B)", false);
    check(&points, "{pi}_(x) @gauss(A∪B)={pi}_(x) @gauss(A)∪{pi}_(x) @gauss(B)", true);
    // 自分で決めた π_1 は、そのまま
    assert!(list(&["{pi}_1(x)=x+5"]).read("{pi}_1(2)").is_ok());
}

#[test]
fn circles_and_discs_in_set_operations() {
    check(&[], "S^(1)∖⦃(1,0)⦄⊆S^(1)", true);
    check(&[], "S^(1)⊆S^(1)∖⦃(1,0)⦄", false);
    check(&[], "(0,1)∈S^(1)∖⦃(1,0)⦄", true);
    check(&[], "(1,0)∈S^(1)∖⦃(1,0)⦄", false);
    check(&[], "(1,0,1/2)∈S^(1)×[0,1]", true);
    check(&[], "(1,0,2)∈S^(1)×[0,1]", false);
    // {0} の 0 は原点
    check(&[], "(1/2,0)∈D^(2)∖⦃0⦄", true);
    check(&[], "(0,0)∈D^(2)∖⦃0⦄", false);
    check(&[], "S^(1)⊆D^(2)", true);
    check(&[], "D^(2)⊆S^(1)", false);
    // トーラスの図の行と、自分で決めた S は、そのまま
    assert!(list(&[]).shape("S^(1)×S^(1)").kind.contains("トーラス"));
}

#[test]
fn contradictory_equations_are_the_empty_set() {
    for r in ["⦃(0,0)⦄∩⦃(0,1)⦄", "⦃(x,y)∣x=0⦄∩⦃(x,y)∣x=1⦄"] {
        let k = list(&[]).shape(r).kind;
        assert!(k.contains("空集合"), "{r}: {k}");
    }
    // 矛盾しない枝は残る
    let s = list(&["R=⦃(x,y)∣x=0⦄", "S=⦃(x,y)∣x=1⦄"]);
    assert!(s.shape("R∩S").kind.contains("空集合"));
    let k = s.shape("R∪S");
    assert!(!k.kind.contains("空集合") && k.solid > 0.0, "{k:?}");
}

#[test]
fn integrals_without_arguments() {
    let f = ["f(x)=x^(2)", "g(x)=x"];
    equal(&f, "@int(x,0,1)(f)", "1/3", "1/2");
    equal(&f, "@int(x,0,1)(fg)", "1/4", "1/3");
    equal(&f, "@int(x,0,1)((f+g))", "5/6", "2/3");
    equal(&f, "@int(x,0,1)(f^(2))", "1/5", "1/3");
    equal(&f, "@int(t,0,1)(f)", "1/3", "1/4");
    equal(&["f(x,y)=x y"], "@int(y,0,2)(@int(x,0,1)(f))", "1", "2");
}

#[test]
fn letters_that_stand_for_operations() {
    equal(&["f(x)=x^3"], "D_(x)f(2)", "12", "8");
    equal(&["f(x)=x^3"], "D_(x)^(2)f(1)", "6", "3");
    equal(&["A=⟦1,2;3,4⟧"], "A^(t)", "⟦1,3;2,4⟧", "⟦1,2;3,4⟧");
    // 期待値は、値の行で
    let k = list(&["X∼B(10,0.3)"]).shape("E[X]").kind;
    assert!(k.starts_with("値 3（正確）"), "{k}");
    equal(&[], "{frac} (2.75)", "3/4", "1/4");
    equal(&[], "{frak_I} (1+2i)", "2", "1");
}

#[test]
fn small_set_notations() {
    // 導集合・部分空間の中の閉包
    check(&[], "0∈⦃1/n∣n∈ℕ⦄ '", true);
    check(&[], "1∈⦃1/n∣n∈ℕ⦄ '", false);
    assert!(list(&[]).shape("@cl((0,1))^((0,∞))").kind.contains("(0, 1]"));
    // 括弧の中の [0,1]²
    check(&[], "(1,1)∈([0,1]^(2)∪[1,2]^(2))∖⦃(1,1)⦄", false);
    check(&[], "(1/2,1)∈([0,1]^(2)∪[1,2]^(2))∖⦃(1,1)⦄", true);
    // 集合までの距離
    check(&["A=⦃x∣1<=x<=2⦄"], "0∈⦃x∣d(x,A)=1⦄", true);
    check(&["A=⦃x∣1<=x<=2⦄"], "0.5∈⦃x∣d(x,A)=1⦄", false);
    // 閉包の直積
    assert!(list(&[]).shape("conj(ℚ×ℤ)").kind.starts_with("ℝ×ℤ"));
    check(&[], "(2∣4)", true);
    check(&[], "(3∣4)", false);
}

#[test]
fn elements_named_by_a_letter() {
    // 中心から [0, 1] の端までは 1/2
    let s = "S=⦃s∣@exists(y,0,1) @forall(x,0,1) abs(x-y)<=s⦄";
    check(&[s], "0.6∈S", true);
    check(&[s], "0.4∈S", false);
    let t = "T=⦃(s,t^2)∣0<=t<=s⦄";
    check(&[t], "(2,1)∈T", true);
    check(&[t], "(1,2)∈T", false);
}

#[test]
fn suprema_of_images() {
    let rows = ["g(x)=x^(2)", "S=[0,3)"];
    for (op, value) in [("supof", 9.0), ("infof", 0.0)] {
        for call in [format!("@{op}(g) @gauss(S)"), format!("@{op}(g) (S)")] {
            let s = list(&rows);
            let k = s.shape(&call).kind;
            assert!(k.contains(&format!("= {value}")), "{call}: {k}");
        }
    }
}

#[test]
fn whole_letters_and_removed_points() {
    // 分母が 8 以下の既約分数は 23 個
    let f = "F=⦃((p)/(q))∣1<=q<=8,0<=p<=q,gcd(p,q)=1⦄";
    check(&[f], "abs(F)=23", true);
    check(&[f], "abs(F)=24", false);
    let t = "T=⦃(cos t,sin t)∣0<=t<2pi⦄";
    check(&[t], "(1,0)∈T∖⦃(1,0)⦄", false);
    check(&[t], "(0,1)∈T∖⦃(1,0)⦄", true);
    assert!(list(&[t]).shape("T∖⦃(1,0)⦄").solid > 6.0);
}

#[test]
fn named_boxes_with_many_components() {
    for (line, k) in [("X=([-1,1]×[-1,1]×[-1,1]×[-1,1])", 4), ("X=([-1,1]×[-1,1]×[-1,1]×[-1,1]×[-1,1])", 5)] {
        let s = list(&[]).shape(line);
        assert!(s.kind.contains(&format!("次元を {k} に")), "{line}: {}", s.kind);
    }
    let x = "X=([-1,1]×[-1,1]×[-1,1]×[-1,1])";
    check(&[x], "(0,0,0,1)∈X", true);
    check(&[x], "(0,0,0,2)∈X", false);
}

#[test]
fn letters_that_are_not_bare_functions() {
    // 添字の J_F は関数の値ではない: ∫₀¹∫₀¹ |det J_F| = ∫∫ 4(u²+v²) = 8/3
    check(&["F(u,v)=(u^(2)-v^(2),2uv)"], "@int(v,0,1)(@int(u,0,1)(abs( @det J_(F)(u,v))))=8/3", true);
    // gcd に使った文字でも、元に出てこない n は外の引数
    let a = "a(n)=abs(⦃k∣(k∈ℕ)∧(1<=k<=n, gcd (k,n)=1)⦄)";
    check(&[a], "a(10)=4", true);
    check(&[a], "a(10)=5", false);
    // 線分までの距離・商の類の距離は、前からの読み
    assert!(list(&[]).shape("⦃p∣d(p,((-2,0),(2,0)))<1⦄").kind.contains("領域"));
}

/// 略した積分の読みを広げすぎない: 高さの集合 {f ≥ t} の f・∫ g df の g は、そのまま
#[test]
fn integrals_against_a_function_stay() {
    let s = Sets::new().set("line=true").def("f(x)=x").def("g(x)=x^2");
    let shown = |row: &str| s.shape(row).kind;
    assert!(!shown("@int(g,0,2)(f)").contains("積分の中の"), "{}", shown("@int(g,0,2)(f)"));
}
