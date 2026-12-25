//! 体 $\mathbb F_p$ の集合・個数・∀∃・単元・割り算、曲線の点の数（文書 42 の ST8 の 1）。答えは手計算。真と偽を対で。

#[path = "common/rings.rs"]
mod rings;

use rings::*;

#[test]
fn subsets_of_a_prime_field() {
    says(&page(&[]), &[
        ("⦃x∣(x∈{vec_F}_5)∧(x^(2)=4)⦄", "2 個: 2, 3"),
        ("⦃a∣(a∈{vec_F}_7)∧(a^(3)=1)⦄", "3 個: 1, 2, 4"),
        ("⦃2b∣b∈{vec_F}_3⦄", "3 個: 0, 1, 2"),
        ("{vec_F}_7^(×)", "6 個: 1, 2, 3, 4, 5, 6"),
        ("⦃(x,y)∣((x,y)∈{vec_F}_5× {vec_F}_5)∧(xy=1)⦄", "4 個: (1, 1), (2, 3), (3, 2), (4, 4)"),
        ("⦃(x,y)∣x,y∈ {vec_F}_3, x+y=0⦄", "3 個: (0, 0), (1, 2), (2, 1)"),
    ]);
    // ℤ/pℤ と書いても同じ
    truths(&page(&[]), &[
        ("⦃x∣(x∈{vec_F}_5)∧(x^(2)=4)⦄=⦃x∣(x∈ℤ/5ℤ)∧(x^(2)=4)⦄", true),
        ("⦃x∣(x∈{vec_F}_5)∧(x^(2)=4)⦄=⦃x∣(x∈ℤ/5ℤ)∧(x^(2)=1)⦄", false),
        ("{vec_F}_5=ℤ/5ℤ", true),
        ("{vec_F}_5=ℤ/7ℤ", false),
    ]);
    // 名前を付けた体
    let s = page(&["F= {vec_F}_11"]);
    says(&s, &[("⦃x∣(x∈F)∧(x^(2)=3)⦄", "2 個: 5, 6"), ("F^(×)", "10 個")]);
    values(&s, &[("abs(F)", 11.0), ("abs(F^(×))", 10.0), ("abs( {vec_F}_7^(×))", 6.0)]);
}

#[test]
fn statements_over_a_prime_field() {
    truths(&page(&[]), &[
        ("@forall(a∈{vec_F}_5) a≠0⇒a^(4)=1", true),
        ("@forall(a∈{vec_F}_5) a≠0⇒a^(3)=1", false),
        ("@forall(x∈{vec_F}_7) x^(7)=x", true),
        ("@forall(x∈{vec_F}_7) x^(6)=x", false),
        ("@exists(x∈{vec_F}_7) x^(2)=2", true),
        ("@exists(x∈{vec_F}_7) x^(2)=3", false),
        ("@forall(x∈{vec_F}_3) @forall(y∈{vec_F}_3) (x+y)^(3)=x^(3)+y^(3)", true),
        ("@forall(x∈{vec_F}_3) @forall(y∈{vec_F}_3) (x+y)^(2)=x^(2)+y^(2)", false),
        ("abs({vec_F}_7^(×))=6", true),
        ("abs({vec_F}_7^(×))=7", false),
    ]);
    notes(&page(&[]), &[("@forall(x∈{vec_F}_5) x^(4)=x", "反例: x = 2"), ("@exists(x∈{vec_F}_7) x^(2)=2", "例: x = 3")]);
}

/// 曲線の点の数。右の数は $1+\left(\frac{f(x)}p\right)$ を足した手計算
#[test]
fn points_of_a_cubic() {
    let row = |p: u32, a: u32, b: u32| format!("⦃(x,y)∣((x,y)∈{{vec_F}}_{p}^(2))∧(y^(2)=x^(3)+{a}x+{b})⦄");
    for (p, a, b, n) in [(5, 1, 1, 8.0), (5, 2, 1, 6.0), (7, 0, 1, 11.0), (3, 2, 1, 6.0)] {
        // 別の道: 平方剰余の数え上げ
        let by_squares: usize = (0..p).map(|x| (0..p).filter(|y| (y * y) % p == (x * x * x + a * x + b) % p).count()).sum();
        assert_eq!(by_squares as f64, n);
        values(&page(&[]), &[(&format!("abs({})", row(p, a, b)), n)]);
    }
    // スライダーの係数と、名前を付けた曲線
    let s = page(&["C= ⦃(x,y)∣((x,y)∈{vec_F}_(p)^(2))∧(y^(2)=x^(3)+ax+b)⦄"]).slider("a", 2.0).slider("b", 1.0).slider("p", 5.0);
    values(&s, &[("abs(C)", 6.0), ("abs(C)+1", 7.0)]);
    truths(&s, &[("(0,1)∈C", true), ("(1,1)∈C", false), ("abs(C)=6", true), ("abs(C)=5", false), ("@forall((x,y)∈C) (x,-y)∈C", true), ("@forall((x,y)∈C) (-x,y)∈C", false)]);
    let used = s.used_sliders("abs(C)").unwrap();
    assert!(["a", "b", "p"].iter().all(|n| used.contains(&n.to_string())), "{used:?}");
}

#[test]
fn division_only_by_units() {
    truths(&page(&[]), &[
        ("@forall(a∈{vec_F}_5) @forall(b∈{vec_F}_5) b≠0⇒((a)/(b))b=a", true),
        ("@forall(a∈{vec_F}_5) @forall(b∈{vec_F}_5) b≠0⇒((a)/(b))b=b", false),
        ("@forall(a∈(ℤ/12ℤ)^(×)) a^(-1)=a", true),
        ("@forall(a∈(ℤ/10ℤ)^(×)) a^(-1)=a", false),
    ]);
    says(&page(&[]), &[("((1)/(2)) in {vec_F}_5", "値 3"), ("3^(-1) in {vec_F}_7", "値 5"), ("3^(-1) in ℤ/10ℤ", "値 7"), ("2^(-3) in {vec_F}_7", "値 1")]);
    let s = page(&["R=ℤ/12ℤ"]);
    truths(&s, &[("@gauss(5) ^(-1)= @gauss(5)", true), ("@gauss(7) ^(-1)= @gauss(5)", false)]);
    says(&s, &[("⦃a^(-1)∣a∈R^(×)⦄", "4 個: 1, 5, 7, 11")]);
    // 単元でない元が出たら、その元を言う
    refuses(&s, &[
        ("@forall(a∈R) a≠0⇒a^(-1)a=1", "a = 2"),
        ("@gauss(2) ^(-1)", "2 は ℤ/12ℤ の単元でない"),
        ("⦃((1)/(a))∣a∈R⦄", "a = 0"),
    ]);
    refuses(&page(&[]), &[("((1)/(5)) in {vec_F}_5", "0 は 𝔽₅ の単元でない")]);
}

#[test]
fn the_modulus_must_be_prime() {
    refuses(&page(&[]), &[("{vec_F}_6^(×)", "素数でない"), ("⦃x∣(x∈{vec_F}_9)∧(x=0)⦄", "素数でない")]);
    let s = |p: f64| page(&[]).slider("p", p);
    says(&s(7.0), &[("⦃x∣(x∈{vec_F}_(p))∧(x^(3)=1)⦄", "3 個: 1, 2, 4")]);
    refuses(&s(8.0), &[("⦃x∣(x∈{vec_F}_(p))∧(x^(3)=1)⦄", "p = 8 は素数でない")]);
}

/// 空間の道が前から読んでいた行・数だけの行は、そのまま
#[test]
fn older_readings_stay() {
    says(&page(&[]), &[("{vec_F}_5", "1 次元の空間"), ("{vec_F}_5^(2)", "2 次元の空間"), ("ℤ/2ℤ×ℤ/3ℤ", "6 個の類")]);
    truths(&page(&["F= {vec_F}_5"]), &[("2*3=1", false), ("2+4=6", true)]);
    refuses(&page(&["R=ℤ/6ℤ"]), &[("@forall(a∈R) a^(-1)<3", "")]);
}

/// 同じ字のベクトル F⃗ を決めていれば、添字は成分
#[test]
fn a_vector_named_f() {
    values(&page(&["{vec_F}=(4,5,6)"]), &[("2{vec_F}_3", 12.0)]);
}

/// 多すぎる計算は、途中の答えを出さずに断る
#[test]
fn too_much_is_refused() {
    refuses(&page(&[]), &[
        ("@forall(a∈{vec_F}_997) @forall(b∈{vec_F}_997) @forall(c∈{vec_F}_997) (a+b)c=ac+bc", "計算が大きすぎます"),
        ("⦃(x,y)∣((x,y)∈{vec_F}_10007^(2))∧(x=y)⦄", "計算が大きすぎます"),
    ]);
}
