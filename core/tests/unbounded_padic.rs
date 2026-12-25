//! p 進の絶対値と付値（文書 42 の ST9）。答えは手計算（真と偽を対で）。

#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

fn page(defs: &[&str]) -> Sets {
    defs.iter().fold(Sets::new().set("line=true"), |s, d| s.def(d))
}

#[track_caller]
fn truths(s: &Sets, rows: &[(&str, bool)]) {
    for (row, v) in rows {
        let got = s.read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
        assert!(got.contains(if *v { "（真）" } else { "（偽）" }), "{row}: {got}");
    }
}

/// 種類の文と図の注
fn whole(s: &Sets, row: &str) -> String {
    match s.plot(row) {
        Ok(graph_core::equation::Plot::Scene(p)) => format!("{} ／ {}", s.read(row).unwrap_or_default(), p.notes.join(" ／ ")),
        Ok(_) => s.read(row).unwrap_or_default(),
        Err(e) => format!("誤り: {e}"),
    }
}

#[track_caller]
fn says(s: &Sets, row: &str, words: &[&str]) {
    let got = whole(s, row);
    for w in words {
        assert!(got.contains(w), "{row}: {got} に {w} が無い");
    }
}

/// 12 = 2²·3、3/8 = 3·2⁻³、18 = 2·3²
#[test]
fn values() {
    let s = page(&[]);
    says(&s, "@padicabs(2,12)", &["= 1/4", "2 回割れる"]);
    says(&s, "@padicabs(3,12)", &["= 1/3"]);
    says(&s, "@padicabs(5,12)", &["= 1（"]);
    says(&s, "@padicabs(2,((3)/(8)))", &["= 8", "整数でない"]);
    says(&s, "@padicabs(7,0)", &["= 0"]);
    says(&s, "v_2(12)", &["= 2"]);
    says(&s, "v_(3)(((2)/(9)))", &["= −2"]);
    says(&s, "{nu}_5(50)", &["= 2"]);
    truths(&s, &[
        ("@padicabs(2,12)=((1)/(4))", true),
        ("@padicabs(2,12)=((1)/(2))", false),
        ("@padicabs(2,12)<@padicabs(3,12)", true),
        ("@padicabs(2,-12)=@padicabs(2,12)", true),
        ("v_2(12)=2", true),
        ("v_2(12)=3", false),
        ("v_2(0)=∞", true),
        ("@padicabs(5,0)=0", true),
        ("@padicabs(∞,-3)=3", true),
    ]);
    assert!((s.mesh("8 @padicabs(2,12) +1").values()[5] - 3.0).abs() < 1e-12);
}

/// p は素数の数か、素数の値のスライダー
#[test]
fn only_primes() {
    let s = page(&[]);
    for row in ["@padicabs(4,12)", "@padicabs(1,3)=1", "v_6(12)", "@padicabs(4,12)=3"] {
        says(&s, row, &["誤り", "素数ではありません"]);
    }
    says(&s, "@padicabs(p,18)", &["誤り", "変数 'p'"]);
    let t = s.clone().slider("p", 3.0);
    says(&t, "@padicabs(p,18)", &["= 1/9"]);
    truths(&t, &[("@padicabs(p,18)=p^(-2)", true), ("v_(p)(18)=1", false)]);
    assert!(t.used_sliders("@padicabs(p,18)=p^(-2)").unwrap().contains(&"p".to_string()));
    says(&s.slider("p", 4.0), "@padicabs(p,18)", &["誤り", "4 は素数ではありません"]);
}

/// 自分で決めた v・関数の列 v_n は、付値でない
#[test]
fn own_names_win() {
    assert_eq!(page(&["v_1(t)=cos(t)"]).mesh("v_1(0)").values()[5], 1.0);
    assert_eq!(page(&["v_2(x)=x^(2)"]).mesh("v_2(5)").values()[5], 25.0);
    assert!(!whole(&page(&["v_(n)(x)=x^(n)"]), "v_3(2)").contains("付値"));
    assert_eq!(page(&[]).slider("v2", 3.0).mesh("v_2(12)").values()[5], 36.0);
}

/// 定義のまま書いた行と、組み込みが同じ
#[test]
fn the_definitions() {
    let s = page(&[]);
    says(&s, "v_(p)(x)=max ⦃k∣p^(k)∣x⦄", &["付値の定義"]);
    let t = page(&["v_(p)(x)=max ⦃k∣p^(k)∣x⦄"]);
    says(&t, "v_2(40)", &["= 3"]);
    truths(&s, &[
        ("v_2(40)=max ⦃k∣(k∈(ℤ∩[0,∞)))∧(2^(k)∣40)⦄", true),
        ("v_2(40)=max ⦃k∣(k∈(ℤ∩[0,∞)))∧(2^(k)∣12)⦄", false),
        ("@padicabs(p,x) =p^(-v_(p)(x))", true),
        ("@padicabs(p,x) =p^(v_(p)(x))", false),
        ("@padicabs(3,x) =3^(-v_3(x))", true),
        ("@padicabs(3,x) =2^(-v_3(x))", false),
    ]);
}

/// 積の形・強い三角不等式・その等号
#[test]
fn laws() {
    let s = page(&[]);
    truths(&s, &[
        ("@forall(x∈ℚ) @forall(y∈ℚ) @padicabs(p,xy) = @padicabs(p,x) @padicabs(p,y)", true),
        ("@forall(a∈ℤ) @forall(b∈ℤ) @padicabs(5,ab) = @padicabs(5,a) @padicabs(5,b)", true),
        ("@forall(a∈ℤ) @forall(b∈ℤ) @padicabs(5,ab) = @padicabs(5,a) + @padicabs(5,b)", false),
        ("@forall(x∈ℚ) @padicabs(2,x^(2)) = @padicabs(2,x) ^(2)", true),
        ("@forall(x∈ℚ) @padicabs(2,x^(2)) = 2 @padicabs(2,x)", false),
        ("@padicabs(2,2x) =((1)/(2)) @padicabs(2,x)", true),
        ("@padicabs(3,2x) =((1)/(2)) @padicabs(3,x)", false),
        ("@padicabs(3,x+y) <= max ( @padicabs(3,x) , @padicabs(3,y) )", true),
        ("@padicabs(3,x-y) <= max ( @padicabs(3,x) , @padicabs(3,y) )", true),
        ("@padicabs(3,x+3y) <= max ( @padicabs(3,x) , @padicabs(3,y) )", true),
        ("@padicabs(3,x+y) = max ( @padicabs(3,x) , @padicabs(3,y) )", false),
        ("@padicabs(3,x+y) <= min ( @padicabs(3,x) , @padicabs(3,y) )", false),
        ("@padicabs(3,x+y) <= @padicabs(3,x) + @padicabs(3,y)", true),
        ("@padicabs(3,x+y) < @padicabs(3,x) + @padicabs(3,y)", false),
        ("@padicabs(2,x) ≠ @padicabs(2,y) ⇒ @padicabs(2,x+y) = max ( @padicabs(2,x) , @padicabs(2,y) )", true),
        ("@padicabs(2,x) = @padicabs(2,y) ⇒ @padicabs(2,x+y) = max ( @padicabs(2,x) , @padicabs(2,y) )", false),
        ("v_3(xy)=v_3(x)+v_3(y)", true),
        ("v_3(xy)=v_3(x)*v_3(y)", false),
        ("v_(p)(x+y)>= min (v_(p)(x),v_(p)(y))", true),
        ("v_(p)(x+y)= min (v_(p)(x),v_(p)(y))", false),
        ("@forall(x∈ℤ) @padicabs(5,x) <=1", true),
        ("@forall(x∈ℚ) @padicabs(5,x) <=1", false),
        ("@exists(x∈ℚ) @padicabs(5,x) =25", true),
    ]);
    // 小さい分数に反例が無くても、示せなければ真と言わない: |x|₂ は 2⁻¹⁰⁰ にもなる
    says(&s, "@forall(x∈ℚ) @padicabs(2,x) ≠ 2^(-100)", &["決められません"]);
    says(&s, "@exists(x∈ℚ) @padicabs(2,x) =3", &["決められません"]);
}

/// 整数の条件は、割り切れる条件と同じ
#[test]
fn balls_are_residue_classes() {
    let s = page(&[]);
    truths(&s, &[
        ("⦃x∣(x∈ℤ)∧(@padicabs(2,x-3) <=2^(-2))⦄=3+4ℤ", true),
        ("⦃x∣(x∈ℤ)∧(@padicabs(2,x-3) <=2^(-2))⦄=3+2ℤ", false),
        ("⦃x∣(x∈ℤ)∧(@padicabs(2,x-3) <2^(-2))⦄=3+8ℤ", true),
        ("⦃x∣(x∈ℤ)∧(@padicabs(3,x-1) <1)⦄=1+3ℤ", true),
        ("⦃x∣(x∈ℤ)∧(v_3(x)>=2)⦄=9ℤ", true),
        ("⦃x∣(x∈ℤ)∧(v_3(x)>=2)⦄=3ℤ", false),
        ("5∈⦃x∣(x∈ℤ)∧(@padicabs(2,x) =1)⦄", true),
        ("6∈⦃x∣(x∈ℤ)∧(@padicabs(2,x) =1)⦄", false),
        ("@forall(x∈ℤ) @padicabs(2,x) <=((1)/(4))⇔4∣x", true),
        ("@forall(x∈ℤ) @padicabs(2,x) <=((1)/(4))⇔2∣x", false),
        ("@forall(x∈ℚ) @padicabs(2,x) =0⇔x=0", true),
    ]);
    // 段のスライダー
    let t = s.slider("k", 1.0);
    truths(&t, &[("⦃x∣(x∈ℤ)∧(@padicabs(2,x) <=2^(-k))⦄=2ℤ", true)]);
    truths(&t.slider("k", 3.0), &[("⦃x∣(x∈ℤ)∧(@padicabs(2,x) <=2^(-k))⦄=2ℤ", false), ("⦃x∣(x∈ℤ)∧(@padicabs(2,x) <=2^(-k))⦄=8ℤ", true)]);
}

/// |2ⁿ|₂ → 0・|2ⁿ|₃ = 1。1 + 2 + 4 + … = −1 は 2 進だけ
#[test]
fn limits_and_series() {
    let s = page(&[]);
    truths(&s, &[
        ("@lim(n,∞) @padicabs(2,2^(n)) =0", true),
        ("@lim(n,∞) @padicabs(2,2^(n)) =1", false),
        ("@lim(n,∞) @padicabs(3,2^(n)) =1", true),
        ("@lim(n,∞) @padicabs(3,5*3^(2n)) =0", true),
        ("@sum(n,0,∞) 2^(n)=-1", false),
        ("@padicin(2) @sum(n,0,∞) 2^(n)=-1", true),
        ("@padicin(2) @sum(n,0,∞) 2^(n)=1", false),
        ("@padicin(3) @sum(n,0,∞) 2^(n)=-1", false),
        // 5 + 50 + 500 + … = 5/(1 − 10) = −5/9（2 進でも 5 進でも）
        ("@padicin(5) @sum(n,0,∞) 5*10^(n)=-((5)/(9))", true),
        ("@padicin(5) @sum(n,1,∞) 5*10^(n)=-((5)/(9))", false),
        // 1/3 の級数は 2 進では収束しない
        ("@padicin(2) @sum(n,0,∞) ((1)/(3))^(n)=((3)/(2))", false),
    ]);
    says(&s, "@sum(n,0,∞) 2^(n)=-1", &["（偽）", "2 進の距離では −1 に収束"]);
    assert!(!whole(&s, "@sum(n,0,∞) 2^(n)=5").contains("2 進"));
    says(&s, "@padicin(2) @sum(n,0,∞) n*2^(n)=2", &["決められません"]);
}

/// 決めた距離 d(x,y)=|x−y|₂
#[test]
fn a_distance_of_ones_own() {
    let s = page(&["d(x,y)= @padicabs(2,x-y)"]);
    says(&s, "d(3,7)", &["3 − 7", "= 1/4"]);
    truths(&s, &[
        ("d(3,7)=((1)/(4))", true),
        ("d(1,17)<d(1,3)", true),
        ("d(x,y)=d(y,x)", true),
        ("d(x,z)<= max (d(x,y),d(y,z))", true),
        ("d(x,z)= max (d(x,y),d(y,z))", false),
        ("d(x,z)<=d(x,y)+d(y,z)", true),
    ]);
    assert!(s.used("d(3,7)=((1)/(4))").unwrap().iter().any(|n| n == "d"));
    says(&s, "d(x,y)= @padicabs(2,x-y)", &["d(1, 5) = 1/4", "段目"]);
    // つかんだ点（⚙）で、値が変わる。左の端の葉は 0
    let t = s.set("uba=-5").set("ubb=5");
    says(&t, "d(x,y)= @padicabs(2,x-y)", &["d(0, 31) = 1", "0 段目"]);
}

/// 実数の変数には使えない
#[test]
fn reals_are_refused() {
    let s = page(&[]);
    says(&s, "y= @padicabs(2,x)", &["誤り"]);
    says(&s, "@forall(x) @padicabs(2,x) >=0", &["誤り", "有理数"]);
    says(&s, "@padicabs(2,sqrt(2))", &["誤り", "有理数"]);
}
