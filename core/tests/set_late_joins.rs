//! 文書 26 の後の組（SN19・SN21・SN22）と、集合の計算（SN18）・区間を使った定義のつなぎ。答えは手計算
#[path = "common/sets.rs"]
mod sets;

use sets::{Sets, Shape};

fn xs(v: &[[f64; 3]]) -> Vec<f64> {
    v.iter().map(|p| (p[0] * 1e3).round() / 1e3 + 0.0).collect()
}

#[track_caller]
fn line(s: &Sets, row: &str, points: &[f64], ends: &[f64], holes: &[f64]) -> Shape {
    let g = s.shape(row);
    assert_eq!((xs(&g.points), xs(&g.ends), xs(&g.holes)), (points.to_vec(), ends.to_vec(), holes.to_vec()), "{row}: {g:?}");
    g
}

/// 新しく打った行の `D=C∪[3,4]` は、右辺が括弧に入って届く。保存した行（括弧なし）と同じ集合
#[test]
fn a_union_with_an_interval_in_parentheses_is_a_set() {
    for (d, name) in [("D=C∪[3,4]", "D"), ("D=(C∪[3,4])", "D"), ("E=(C∪[3,4])", "E"), ("E=([3,4]∪C)", "E")] {
        let s = Sets::new().def("C=⦃x∣1<x<2⦄").def(d).set("line=true");
        line(&s, &format!("∂{name}"), &[1.0, 2.0, 3.0, 4.0], &[], &[]);
        line(&s, &format!("conj({name})"), &[], &[1.0, 2.0, 3.0, 4.0], &[]);
        let k = s.shape(&format!("@supof({name})")).kind;
        assert!(k.contains(&format!("sup {name} = 4")), "{d}: {k}");
        assert!(s.shape(&format!("3∈{name}")).kind.contains("真"), "{d}");
    }
    // 半開区間・差・共通部分
    let s = Sets::new().def("C=⦃x∣0<x<5⦄").def("D=(C∖(1,2])").def("E=(C∩[4,9))");
    line(&s, "conj(D)", &[], &[0.0, 1.0, 2.0, 5.0], &[]);
    line(&s, "∂E", &[4.0, 5.0], &[], &[]);
}

/// 集合の計算の結果の閉包・内部・外部（∂ と同じように）
#[test]
fn closures_of_set_sums() {
    let s = Sets::new().def("A=⦃x∣x∈([0,1))⦄").def("B=⦃x∣x∈⦃0,2⦄⦄").set("line=true");
    line(&s, "conj(A+B)", &[], &[0.0, 1.0, 2.0, 3.0], &[]);
    line(&s, "@interior (A+B)", &[], &[0.0, 1.0, 2.0, 3.0], &[0.0, 1.0, 2.0, 3.0]);
    line(&s, "@cl(A+B)", &[], &[0.0, 1.0, 2.0, 3.0], &[]);
    for row in ["(A+B)^(°)", "(A+B) ^(°)"] {
        line(&s, row, &[], &[0.0, 1.0, 2.0, 3.0], &[0.0, 1.0, 2.0, 3.0]);
    }
    let k = s.shape("(A+B)^(c)").kind;
    assert!(k.contains("(−∞, 0) ∪ [1, 2) ∪ [3, ∞)"), "{k}");
    // 名前を付けても
    let s = s.def("C=conj(A+B)");
    line(&s, "C", &[], &[0.0, 1.0, 2.0, 3.0], &[]);
    // 複素数の共役は、今までどおり
    let k = Sets::new().shape("conj(1+2i)").kind;
    assert!(!k.contains("集合"), "{k}");
}

/// 複素数の方程式の解は有限個: 冪集合は 2³ 個
#[test]
fn the_power_set_of_complex_roots() {
    let s = Sets::new().def("A=⦃z∣(z∈ℂ)∧(z^(3)=1)⦄");
    let k = s.shape("{cal_P} (A)").kind;
    assert!(k.contains("2³ = 8 個"), "{k}");
    assert!(s.shape("abs({cal_P} (A))=8").kind.contains("真"));
    // e^z = 1 の解は限りなくあるので、見えている分だけを数えない
    let k = Sets::new().def("A=⦃z∣(z∈ℂ)∧(e^(z)=1)⦄").shape("{cal_P} (A)").kind;
    assert!(!k.contains("個:"), "{k}");
}

/// 名前が座標でない 1 文字でも、3 乗の方程式の集合（前は「ベクトルのべき」の誤り）
#[test]
fn cubic_sets_with_any_name() {
    for v in ["x", "a", "k", "w", "{zeta}"] {
        line(&Sets::new(), &format!("⦃{v}∣{v}^(3)=8⦄"), &[2.0], &[], &[]);
    }
}

/// 括弧の中の集合の演算の補集合・1 要素の集合が先に来る合併（画面の `(A∪B)^c`・`{5}∪A` の届く形）
#[test]
fn complements_and_singletons_first() {
    let s = Sets::new().def("A=⦃x∣x∈([0,1))⦄").def("B=(⦃0,2⦄)").set("line=true");
    line(&s, "(⦃5⦄∪A)", &[5.0], &[0.0, 1.0], &[1.0]);
    let k = s.shape("(A∪B)ᶜ").kind;
    assert!(k.contains("(−∞, 0) ∪ [1, 2) ∪ (2, ∞)"), "{k}");
}

/// 平面・複素数の集合の閉包・境界への所属
#[test]
#[ignore = "#388: 平面・複素数の集合の閉包・境界・内部に、点が入るかを決める"]
fn closures_in_the_plane_contain_points() {
    let s = Sets::new().def("A=⦃(x,y)∣x^(2)+y^(2)<1⦄").def("B=⦃z∣(z∈ℂ)∧(1<abs(z)<2)⦄").set("line=true");
    for (row, want) in [("(1,0)∈conj(A)", "真"), ("(1,0)∈∂A", "真"), ("(0,0)∈∂A", "偽"), ("2∈conj(B)", "真")] {
        assert!(s.shape(row).kind.contains(want), "{row}");
    }
}
