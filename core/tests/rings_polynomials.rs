//! $\mathbb F_p[t]/(f)$ と $\mathbb Q[t]/(f)$（文書 42 の ST8 の 3）。答えは手計算。

#[path = "common/rings.rs"]
mod rings;

use rings::*;

#[test]
fn four_elements() {
    let s = page(&["K= {vec_F}_2 @gauss(t) /(t^(2)+t+1)", "a= @gauss(t)"]);
    says(&s, &[
        ("K", "元 4 個の体"),
        ("a^(2)", "[t + 1]"),
        ("a^(-1)", "[t + 1]"),
        ("a^(7)", "[t]"),
        ("((a+1)/(a))", "[t]"),
        ("K^(×)", "3 個: {1, t, t + 1}"),
        ("⦃x∣(x∈K)∧(x^(2)+x+1=0)⦄", "2 個: {t, t + 1}"),
        ("⦃a^(n)∣n∈ℕ⦄", "3 個"),
        ("b=a^(2)+1", "b = [t]"),
    ]);
    truths(&s, &[
        ("a^(2)=a+1", true),
        ("a^(2)=a", false),
        ("a^(3)=1", true),
        ("@gauss(t+1) @gauss(t) = @gauss(1)", true),
        ("@gauss(t+1) @gauss(t) = @gauss(t)", false),
        ("@forall(x∈K) x≠0⇒ @exists(y∈K) xy=1", true),
        ("@forall(x∈K) x^(4)=x", true),
        ("@forall(x∈K) x^(3)=x", false),
        ("@forall(x∈K) x+x=0", true),
        ("K は体", true),
        ("K^(×)=⦃1,a,a^(2)⦄", true),
        ("K^(×)=⦃1,a⦄", false),
    ]);
    values(&s, &[("abs(K)", 4.0), ("{ord} (a)", 3.0)]);
}

/// 係数・次数・文字の名前を変えても
#[test]
fn other_polynomials() {
    says(&page(&[]), &[
        ("{vec_F}_3 @gauss(t) /(t^(2)+1)", "元 9 個の体"),
        ("{vec_F}_2 @gauss(X) /(X^(3)+X+1)", "元 8 個の体"),
        ("{vec_F}_5 @gauss(t) /(t^(2)+1)", "元 25 個の環。体ではない"),
        ("{vec_F}_3 @gauss(t) /(2t^(2)+2)", "𝔽₃[t]/(t² + 1)"),
        ("{vec_F}_7 @gauss(s) /(s-3)", "元 7 個の体"),
        // 元が多ければ、個数を先に言う
        ("{vec_F}_3 @gauss(t) /(t^(20)+1)", "元 3486784401 個の環"),
    ]);
    truths(&page(&[]), &[
        ("t^(2)+1 は {vec_F}_3 @gauss(t) で既約", true),
        ("t^(2)+1 は {vec_F}_5 @gauss(t) で既約", false),
        ("x^(4)+x^(2)+1 は {vec_F}_2 @gauss(x) で既約", false),
        ("x^(4)+x+1 は {vec_F}_2 @gauss(x) で既約", true),
    ]);
    notes(&page(&[]), &[
        ("t^(2)+1 は {vec_F}_5 @gauss(t) で既約", "(t + 2)(t + 3)"),
        ("{vec_F}_2 @gauss(t) /(t^(2)+1)", "[t + 1]·[t + 1] = [0]"),
        ("{vec_F}_3 @gauss(t) /(t^(2)+1)", "g = [t + 1] の累乗"),
    ]);
    // p のスライダー
    let s = |p: f64| page(&["K= {vec_F}_(p) @gauss(t) /(t^(2)+1)"]).slider("p", p);
    truths(&s(7.0), &[("K は体", true)]);
    truths(&s(5.0), &[("K は体", false)]);
    refuses(&page(&[]), &[("{vec_F}_4 @gauss(t) /(t^(2)+1)", "素数でない"), ("{vec_F}_5 @gauss(t) /(5t)", "0")]);
}

#[test]
fn when_the_polynomial_splits() {
    let s = page(&["K= {vec_F}_2 @gauss(t) /(t^(2)+1)", "a= @gauss(t)"]);
    truths(&s, &[("(a+1)^(2)=0", true), ("a+1=0", false), ("K は整域", false), ("K は体", false)]);
    refuses(&s, &[("(a+1)^(-1)", "単元でない")]);
    says(&s, &[("⦃I∣I⊴K⦄", "イデアル 3 個"), ("K/(t+1)", "元 2 個の体"), ("(t+1) in K", "2 個: {0, t + 1}"), ("K^(×)", "2 個: {1, t}")]);
}

/// 単元の群の円: 生成元の累乗で 1 周する
#[test]
fn the_cycle_of_powers() {
    let t = scene(&page(&[]), "{vec_F}_3 @gauss(t) /(t^(2)+1)");
    let f = t.frames.expect("▶");
    assert_eq!(f.times.len(), 9);
    assert!(f.texts[0].ends_with("= 1") && f.texts[8].ends_with("= 1"), "{:?}", f.texts);
    assert_eq!(t.arrows.len(), 8);
}

#[test]
fn rational_coefficients() {
    let s = page(&["K=ℚ @gauss(t) /(t^(3)-2)", "a= @gauss(t)"]);
    truths(&s, &[("a^(3)=2", true), ("a^(3)=3", false), ("(1+a)(a^(2)-a+1)=3", true), ("(1+a)(a^(2)-a+1)=2", false)]);
    says(&s, &[("a^(7)", "[4t]"), ("a^(-1)", "[(1/2)t²]"), ("((1)/(1+a))", "[(1/3)t² − (1/3)t + 1/3]")]);
    values(&s, &[("N_(K/ℚ)(1+a)", 3.0), ("{Tr}_(K/ℚ)(1+a)", 3.0)]);
    let s = page(&["K=ℝ @gauss(t) /(t^(2)+1)", "a= @gauss(t)"]);
    truths(&s, &[("a^(2)=-1", true), ("a^(2)=1", false)]);
    says(&s, &[("(1+a)^(2)", "[2t]"), ("((1)/(1+a))", "[−(1/2)t + 1/2]")]);
    let s = page(&["K=ℚ @gauss(t) /(t^(2)-1)", "a= @gauss(t)"]);
    truths(&s, &[("(a-1)(a+1)=0", true), ("a-1=0", false)]);
    refuses(&s, &[("((1)/(a-1))", "共通の因数 t − 1")]);
    // 名前を付けない今までの行は、今までの道のまま
    let s = page(&["K=ℚ @gauss(t) /(t^(2)-2)"]);
    truths(&s, &[("@gauss(t) ^(2)= @gauss(2)", true), ("@gauss(t) ^(2)= @gauss(3)", false)]);
}

/// 角括弧の類がどの環のものか決まらなければ、断る
#[test]
fn two_rings_with_one_letter() {
    let s = page(&["K= {vec_F}_2 @gauss(t) /(t^(2)+t+1)", "L= {vec_F}_3 @gauss(t) /(t^(2)+1)"]);
    refuses(&s, &[("@gauss(t) ^(2)", "決まりません")]);
    says(&s, &[("@gauss(t) ^(2) in L", "2")]);
    truths(&s, &[("@forall(x∈K) @exists(y∈L) x=0∧y=0", false)]);
}
