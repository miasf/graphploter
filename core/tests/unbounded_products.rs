//! 可算個の直積・濃度・順序数・逆極限（文書 42 の ST9）。答えは手計算（真と偽を対で）。

#[path = "common/sets.rs"]
mod sets;

use graph_core::equation::Plot;
use sets::Sets;

fn page(defs: &[&str]) -> Sets {
    defs.iter().fold(Sets::new().set("line=true").half(8.0), |s, d| s.def(d))
}

#[track_caller]
fn truths(s: &Sets, rows: &[(&str, bool)]) {
    for (row, v) in rows {
        let got = s.read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
        assert!(got.contains(if *v { "（真）" } else { "（偽）" }), "{row}: {got}");
    }
}

fn whole(s: &Sets, row: &str) -> String {
    match s.plot(row) {
        Ok(Plot::Scene(p)) => format!("{} ／ {}", s.read(row).unwrap_or_default(), p.notes.join(" ／ ")),
        Ok(_) => format!("{} ／ {}", s.read(row).unwrap_or_default(), s.over(row).map_or(String::new(), |o| o.notes.join(" ／ "))),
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

// ---- 可算個の直積 ----

/// 箱の位相はどの因数も開、積の位相は有限個を除いて ℝ
#[test]
fn boxes_and_products() {
    let s = page(&[]);
    truths(&s, &[
        ("@prod(n,1,∞) (-((1)/(n)),((1)/(n)))∈ {cal_T}_(box)", true),
        ("@prod(n,1,∞) (-((1)/(n)),((1)/(n)))∈ {cal_T}_(prod)", false),
        ("@prod(n,1,∞) (-((1)/(n)),((1)/(n)))∉ {cal_T}_(prod)", true),
        ("@prodsets(k;1) (0,1)∈ {cal_T}_(box)", true),
        ("@prodsets(k;1) [0,1]∈ {cal_T}_(box)", false),
        ("@prodsets(k;1) [0,((1)/(k)))∈ {cal_T}_(box)", false),
        ("@prod(n,1,∞) ℝ∈ {cal_T}_(prod)", true),
        ("(0,1)×(0,2)× @prod(n,3,∞) ℝ∈ {cal_T}_(prod)", true),
        ("(0,1)×[0,2]× @prod(n,3,∞) ℝ∈ {cal_T}_(prod)", false),
        ("(0,1)× @prod(n,2,∞) (0,1)∈ {cal_T}_(prod)", false),
    ]);
    says(&s, "@prod(n,1,∞) (-((1)/(n)),((1)/(n)))", &["可算個の直積", "箱の位相では開いている、積の位相では開いていない", "影"]);
    // 名前を付けた族
    says(&page(&["X_(n)=(0,((1)/(n)))"]), "@prod(n,1,∞) X_(n)", &["箱の位相では開いている、積の位相では開いていない"]);
    // 数の積は、数のまま（sinh π / π）
    assert!((s.mesh("@prod(n,1,∞) (1+((1)/(n^(2))))").values()[5] - std::f64::consts::PI.sinh() / std::f64::consts::PI).abs() < 1e-9);
}

/// 所属は、番号ごとの所属
#[test]
fn sequences_in_a_product() {
    let s = page(&["a_(n)=((1)/(n))"]);
    truths(&s, &[
        ("(((1)/(n)))∈ @prodsets(n;1) [0,1]", true),
        ("(n)∈ @prodsets(n;1) [0,1]", false),
        ("(((1)/(n)))∈ @prod(n,1,∞) (0,((1)/(n)))", false),
        ("(((1)/(n)))∈ @prodsets(n;1) (0,((1)/(n))]", true),
        ("a∈ @prodsets(n;1) [0,1]", true),
        ("a∈ @prodsets(k;1) [0,((1)/(2))]", false),
        ("a∉ @prodsets(k;1) [0,((1)/(2))]", true),
        ("(((1)/(k)))∈ @prodsets(n;2) [0,((1)/(2))]", true),
        ("(((1)/(n)))∈[0,1]^(ℕ)", true),
    ]);
    // 定義のまま書いた行と同じ
    truths(&s, &[("@forall(n∈ℕ) a_(n)∈[0,1]", true), ("@forall(n∈ℕ) a_(n)∈[0,((1)/(2))]", false)]);
}

/// x ↦ (x, x, …) の逆像。{0} は開いていない（箱の位相で連続でない）
#[test]
fn the_diagonal_map() {
    let s = page(&["f(x)= @seqof(n) (x)"]);
    says(&s, "f(x)= @seqof(n) (x)", &["積の位相では連続", "箱の位相では連続でありません"]);
    truths(&s, &[
        ("f^(-1)( @prod(n,1,∞) (-((1)/(n)),((1)/(n))))=⦃0⦄", true),
        ("f^(-1)( @prod(n,1,∞) (-((1)/(n)),((1)/(n))))=⦃1⦄", false),
        ("f^(-1)( @prodsets(n;1) (-1,1+((1)/(n))))=(-1,1]", true),
        ("f^(-1)( @prodsets(n;1) (-1,1+((1)/(n))))=(-1,1)", false),
    ]);
}

// ---- 濃度 ----

#[test]
fn countable_and_uncountable() {
    let s = page(&["A=(⦃1,2,3⦄)"]);
    truths(&s, &[
        ("abs(ℕ)= abs(ℚ)", true),
        ("abs(ℕ)≠ abs(ℚ)", false),
        ("abs(ℕ)= abs(ℝ)", false),
        ("abs(ℕ)< abs(ℝ)", true),
        ("abs(ℝ)<= abs(ℕ)", false),
        ("abs(ℕ×ℕ)= {aleph}_0", true),
        ("abs(ℤ×ℤ)= abs(ℤ)", true),
        ("abs(2ℤ)= abs(ℤ)", true),
        ("abs(3+4ℤ)= {frak_c}", false),
        ("abs( ⦃n∣(n∈ℕ)∧(2∣n)⦄ )= abs(ℕ)", true),
        ("abs( ⦃n∣(n∈ℕ)∧(4∣n^(2)+1)⦄ )= {aleph}_0", false),
        ("abs( ⦃n^(2)∣n∈ℕ⦄ )= abs(ℕ)", true),
        ("abs(ℚ∩[0,1])= {aleph}_0", true),
        ("abs([0,1])= abs(ℝ)", true),
        ("abs((0,1))= abs([5,9])", true),
        ("abs([0,1]∩ℤ)< {aleph}_0", true),
        ("abs(ℝ∖ℚ)= {frak_c}", true),
        ("abs(ℝ∖ℚ)= abs(ℚ)", false),
        ("abs(A)< {aleph}_0", true),
        ("abs(A)=3", true),
        ("abs(⦃0,1⦄^(ℕ))= abs(ℝ)", true),
        ("abs(ℝ^(ℕ))= {frak_c}", true),
        ("abs( {cal_P} (ℕ))=2^({aleph}_0)", true),
        ("abs( {cal_P} (ℝ))= abs(ℝ)", false),
        ("abs( {cal_P} (ℝ))> abs(ℝ)", true),
    ]);
    says(&s, "abs(ℚ)", &["ℵ₀", "約分", "25 番まで"]);
    says(&s, "abs(⦃0,1⦄^(ℕ))", &["𝔠"]);
    // 値だけの行の |A| は、前からの長さ・個数のまま（可算なら ∞ と、番号の図）
    assert_eq!(s.mesh("abs([0,2]∖[1,3])").values()[5], 1.0);
    assert_eq!(s.mesh("abs(ℚ)").values()[5], f64::INFINITY);
    // 番号の図が無い集合は、前からの図のまま（空の図で消さない）
    let mut m = s.mesh("abs(ℚ∩[0,1])");
    assert_eq!(m.values()[5], f64::INFINITY);
    assert!(m.take_extra().len() + m.take_marks().len() + m.take_scene_data().len() > 0);
    assert!(s.error("abs([0,2])=2").contains("λ(A)"));
}

/// ℵ・𝔠 の計算。連続体仮説は決まらない
#[test]
fn cardinal_arithmetic() {
    let s = page(&[]);
    truths(&s, &[
        ("{aleph}_0<2^({aleph}_0)", true),
        ("{aleph}_0>2^({aleph}_0)", false),
        ("{aleph}_0+1= {aleph}_0", true),
        ("{aleph}_0* {aleph}_0= {aleph}_0", true),
        ("{aleph}_0^({aleph}_0)=2^({aleph}_0)", true),
        ("2^({frak_c})= {frak_c}", false),
        ("{frak_c}=2^({aleph}_0)", true),
        ("{aleph}_1<=2^({aleph}_0)", true),
        ("{aleph}_1= {aleph}_0", false),
    ]);
    says(&s, "{aleph}_1=2^({aleph}_0)", &["この公理からは決まりません", "連続体仮説"]);
    says(&s, "{aleph}_1<2^({aleph}_0)", &["この公理からは決まりません"]);
    // 分割の端の名前は、今までどおり
    assert!(!whole(&page(&[]), "0=a_0<a_1<⋯<a_n=1").contains("濃度"));
}

#[test]
fn maps_that_exist() {
    let s = page(&[]);
    truths(&s, &[
        ("@mapexists(any;ℕ;ℚ)", true),
        ("@mapexists(any;ℕ;∅)", false),
        ("@mapexists(bijective;ℕ;ℚ)", true),
        ("@mapexists(bijective;ℕ;ℝ)", false),
        ("@mapexists(injective;ℕ;ℝ)", true),
        ("@mapexists(injective;ℝ;ℕ)", false),
        ("@mapexists(surjective;ℝ;ℕ)", true),
        ("@mapexists(surjective;ℕ;ℝ)", false),
        ("@mapexists(bijective;⦃1,2⦄;⦃5,6⦄)", true),
        ("@mapexists(bijective;⦃1,2⦄;⦃5,6,7⦄)", false),
    ]);
}

// ---- 順序数 ----

#[test]
fn ordinal_statements() {
    let s = page(&[]);
    truths(&s, &[
        ("1+ {omega} = {omega}", true),
        ("{omega} +1= {omega}", false),
        ("{omega} +1≠ {omega}", true),
        ("2* {omega} = {omega}", true),
        ("{omega} *2= {omega}", false),
        ("{omega} *2= {omega} + {omega}", true),
        ("( {omega} +1)*2= {omega} *2+1", true),
        ("( {omega} +1)*2= {omega} *2+2", false),
        ("( {omega} +1)^(2)= {omega} ^(2)+ {omega} +1", true),
        ("2^({omega})= {omega}", true),
        ("{omega} ^(2)= {omega}", false),
        ("{omega} < {omega} +1< {omega} *2", true),
        ("3∈ {omega}", true),
        ("{omega} ∈ {omega}", false),
        ("{omega} ∈ {omega} +1", true),
        ("{omega}=(⦃0,1,2,…⦄)", true),
        ("{omega} +1=⦃0,1,2,…⦄", false),
        ("{omega} +1=⦃j∣(j∈ℤ)∧(0<=j<={omega})⦄", true),
        ("@supof(⦃{omega},{omega} +1,{omega} +2,…⦄) = {omega} *2", true),
        ("@supof(⦃{omega},{omega} +1,{omega} +2,…⦄) = {omega} ^(2)", false),
        ("@supof(⦃{omega},{omega} ^(2),{omega} ^(3),…⦄) = {omega} ^({omega})", true),
        ("@choicesup(n∈ℕ) {omega} *n= {omega} ^(2)", true),
    ]);
    says(&s, "{omega} ^(2)+ {omega} *3+1", &["順序数 ω² + ω·3 + 1", "後続順序数", "最小の無限順序数"]);
}

/// 順序数の行をいくつ並べても、実数の条件と読まない（前は、1+ω≠ω+1 の行が自分を条件にして偽になった）
#[test]
fn ordinal_statements_side_by_side() {
    let s = page(&["1+ {omega} ≠ {omega} +1", "1+ {omega} = {omega}", "{omega} *2= {omega} + {omega}", "2* {omega} = {omega}"]);
    truths(&s, &[
        ("1+ {omega} ≠ {omega} +1", true),
        ("1+ {omega} = {omega}", true),
        ("{omega} *2= {omega} + {omega}", true),
        ("2* {omega} = {omega}", true),
        ("1+ {omega} = {omega} +1", false),
        ("2* {omega} = {omega} *2", false),
    ]);
}

/// ω は、ふつうは数の文字: スライダー・座標・三角関数のある行は、今までのまま
#[test]
fn omega_as_a_number() {
    let s = page(&[]);
    for row in ["{omega}", "sin {omega} t", "{omega} +x", "{omega} -1", "{omega} /2", "y= sin ( {omega} x)"] {
        let e = s.read(row).err().unwrap_or_else(|| panic!("{row} は、値が要るはず"));
        assert!(e.contains("変数 'omega'"), "{row}: {e}");
    }
    assert!(s.read("{omega} =3").unwrap().contains("パラメータ"));
    let t = s.slider("omega", 2.0);
    truths(&t, &[("1+ {omega} = {omega}", false), ("{omega} *2= {omega} + {omega}", true)]);
    assert_eq!(t.mesh("{omega} +1").values()[5], 3.0);
}

// ---- 逆極限 ----

#[test]
fn inverse_limits() {
    let s = page(&[]);
    says(&s, "@invlim(n) ℤ/2^(n)ℤ", &["逆極限", "ℤ_2", "段目", "(1, 3, 3, 11, 11, …)"]);
    truths(&s, &[
        ("-1∈ @invlim(n) ℤ/2^(n)ℤ", true),
        ("((1)/(3))∈ @invlim(n) ℤ/2^(n)ℤ", true),
        ("((1)/(2))∈ @invlim(n) ℤ/2^(n)ℤ", false),
        ("((1)/(2))∈ @invlim(n) ℤ/3^(n)ℤ", true),
        ("(1,2,3,…)∈ @invlim(n) ℤ/2^(n)ℤ", false),
        ("(1,2,3,…)∉ @invlim(n) ℤ/2^(n)ℤ", true),
        ("(2^(n)-1)∈ @invlim(n) ℤ/2^(n)ℤ", true),
        ("(2^(n)-1)∈ @invlim(n) ℤ/3^(n)ℤ", false),
        ("(3*5^(n)+2)∈ @invlim(n) ℤ/5^(n)ℤ", true),
        ("(n)∈ @invlim(n) ℤ/2^(n)ℤ", false),
    ]);
    // 書いた所までの一致から、真とは言わない
    says(&s, "(1,3,3,11,…)∈ @invlim(n) ℤ/2^(n)ℤ", &["決められません"]);
    says(&s, "@invlim(n) ℤ/p^(n)ℤ", &["誤り", "変数 'p'"]);
    says(&s.clone().slider("p", 3.0), "@invlim(n) ℤ/p^(n)ℤ", &["ℤ/3ⁿℤ"]);
    says(&s.set("ubdepth=4").set("uba=5"), "@invlim(n) ℤ/2^(n)ℤ", &["4 段目", "(1, 3, 7, 15, …)"]);
}

/// ℤ₂ は 2 通りの意味があるので、名前だけの行は聞く
#[test]
fn p_adic_integers_or_residues() {
    let s = page(&[]);
    says(&s, "@adic(ℤ,2)", &["2 通りの意味"]);
    let Ok(Plot::Scene(p)) = s.plot("@adic(ℤ,2)") else { panic!("絵でない") };
    assert_eq!(p.actions.len(), 2);
    truths(&s, &[("((1)/(3))∈ @adic(ℤ,2)", true), ("((1)/(2))∈ @adic(ℤ,2)", false), ("((1)/(2))∈ @adic(ℚ,2)", true)]);
}
