//! 倍精度では同じ数に見える 2 つの数の大小（e⁻¹⁰⁰⁰ と 0・tanh 100 と 1）。数の主張でも、集合の条件でも、微分方程式の解の値でも同じ答えになること

#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

fn says(s: &Sets, row: &str, want: bool) {
    let got = s.read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
    let right = if want { got.starts_with("成り立つ（真）") } else { got.starts_with("成り立たない（偽）") };
    assert!(right, "{row} は {want} のはず: {got}");
}

/// 値がごく小さいだけの正の数
#[test]
fn a_tiny_number_is_not_zero() {
    let s = Sets::new().slider("a", 1000.0).def("f(x)=e^(-x)");
    for v in ["e^(-1000)", "e^(-a)", "f(a)", "e^(-10^(20))", "10^(-400)", "1/cosh(30000)"] {
        says(&s, &format!("{v}>0"), true);
        says(&s, &format!("{v}=0"), false);
        says(&s, &format!("{v}≠0"), true);
        says(&s, &format!("{v}<=0"), false);
        says(&s, &format!("-{v}>0"), false);
    }
    for v in ["e^(-1000)", "e^(-a)"] {
        says(&s, &format!("{v}∈⦃x∣x>0⦄"), true);
        says(&s, &format!("{v}∈⦃0⦄"), false);
        says(&s, &format!("-{v}∈⦃x∣x>0⦄"), false);
    }
    says(&s, "e^(-1000)>e^(-1001)", true);
    says(&s, "e^(-1000)=e^(-1001)", false);
    says(&s, "e^(-1000)-e^(-1000)=0", true);
}

/// 1 に近づくだけの値
#[test]
fn a_value_near_one_is_not_one() {
    let s = Sets::new().slider("a", 1000.0);
    for (v, below) in [("tanh(100)", true), ("tanh(a)", true), ("1-e^(-a)", true), ("cos(10^(-20))", true), ("1-1/cosh(a)", true), ("coth(100)", false)] {
        says(&s, &format!("{v}<1"), below);
        says(&s, &format!("{v}>1"), !below);
        says(&s, &format!("{v}=1"), false);
    }
    says(&s, "tanh(-a)>-1", true);
    // 本当に 1 の値は、1 のまま
    for one in ["sin(1)^(2)+cos(1)^(2)", "sin(a)^(2)+cos(a)^(2)", "cosh(2)^(2)-sinh(2)^(2)"] {
        says(&s, &format!("{one}=1"), true);
        says(&s, &format!("{one}<1"), false);
    }
}

/// 丸めたスライダーの値: 丸めのせいの差からは何も言わず、丸めによらない差は言う
#[test]
fn a_rounded_slider() {
    let s = Sets::new().slider("a", 2f64.sqrt());
    for row in ["a^(2)=2", "a^(2)>2", "a^(2)<2"] {
        let got = s.read(row).unwrap();
        assert!(!got.starts_with("成り立"), "{row}: {got}");
    }
    let s = Sets::new().slider("a", 2000.0 / 3.0);
    says(&s, "e^(-a)>0", true);
    says(&s, "e^(-a)=0", false);
}
