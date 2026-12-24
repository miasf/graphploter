//! 所属を 1 つに（文書 26 の SN6）。答えは手計算。式は計算エンジンの文（latexToText の出力）

#[path = "common/sets.rs"]
mod sets;
use sets::{openings, same_points, Sets};

fn ends(s: &Sets, row: &str) -> Vec<f64> {
    s.shape(row).ends.iter().map(|p| p[0]).collect()
}

#[track_caller]
fn near(got: &[f64], want: &[f64]) {
    assert!(got.len() == want.len() && got.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-4), "{got:?} ≠ {want:?}");
}

// ---------------------------------------------------------------- 像

#[test]
fn image_of_one_number() {
    let s = Sets::new();
    s.member("⦃t^2∣t∈[0,4]⦄", &[0.0, 9.0, 16.0], &[-1.0, 17.0]);
    s.member("⦃t^2∣t∈[0,4)⦄", &[0.0, 9.0, 15.9], &[16.0, -1.0]);
    // t² − t は t = 1/2 で最小 −1/4、t = 3 で 6
    s.member("⦃t^2-t∣t∈(0,3)⦄", &["-1/4", "0", "5"], &["-1/3", "6"]);
    s.member("⦃2^t∣t∈ℕ⦄", &[2.0, 8.0, 1024.0], &[1.0, 3.0, 0.0]);
}

#[test]
fn image_with_several_components() {
    let s = Sets::new();
    s.member("⦃(t,t^2)∣t∈ℝ⦄", &[(1.0, 1.0), (-2.0, 4.0)], &[(1.0, 2.0)]);
    s.member("⦃(t^2,t^3)∣t∈ℝ⦄", &[(4.0, 8.0), (4.0, -8.0)], &[(4.0, 7.0), (-1.0, 1.0)]);
    let half = "⦃(cos(t),sin(t))∣0<=t<π⦄";
    s.member(half, &[(0.0, 1.0), (1.0, 0.0)], &[(-1.0, 0.0), (0.0, -1.0)]);
    // 3-4-5 の三角形の角
    s.member(half, &["(3/5,4/5)"], &["(3/5,-4/5)", "(3/5,3/5)"]);
    // 入力が 2 つ: s + t = 3、s t = 2 は s, t = 1, 2。s + t = 1、s t = 1 は実数の解が無い
    s.member("⦃(s+t,s*t)∣0<=s<=5, 0<=t<=5⦄", &[(3.0, 2.0)], &[(1.0, 1.0)]);
}

#[test]
fn image_of_integers() {
    let s = Sets::new();
    s.member("⦃1/n∣n∈ℕ⦄", &["1/10", "1", "1/1000003"], &["2/7", "0", "-1", "2"]);
    s.member("⦃n^2∣n∈ℤ⦄", &[0.0, 49.0], &[50.0, -4.0]);
    s.member("⦃(n,n^2)∣n∈ℤ⦄", &["(-3,9)"], &["(1/2,1/4)"]);
    s.member("⦃k^2∣k∈⦃0,1,2⦄⦄", &[0.0, 1.0, 4.0], &[9.0, 2.0]);
}

#[test]
fn integers_with_a_curved_range() {
    let s = Sets::new();
    // 2 つの平方数の和: 13 = 4 + 9、7 は 0・1・4 の 2 つの和にならない
    s.member("⦃a^2+b^2∣a∈ℤ, b∈ℤ⦄", &[13.0, 0.0, 1000.0], &[7.0, 1003.0, -1.0]);
    assert!(!s.read("7∈⦃a^2+b^2∣a∈ℤ, b∈ℤ⦄").unwrap().contains("数値"));
    // 分母に限りが無くても、√2 は有理数でないので入らない（式の種類から。文書 33 の「集合の個数と等しさの直し」）。数え終わらないものは、そう書く
    s.member("⦃a/b∣a∈ℤ, b∈ℕ⦄", &["22/7"], &["sqrt(2)"]);
    assert!(s.read("sqrt(2)∈⦃a+b*sqrt(3)∣a∈ℤ, b∈ℕ⦄").unwrap().contains("決められません"));
    // 点の列 1/n は、0 の近くまで描く
    let xs = s.shape("⦃x∣x∈⦃1/n∣n∈ℕ⦄⦄").xs();
    assert!([1.0, 0.5, 1.0 / 3.0, 0.1].iter().all(|w| xs.iter().any(|x| (x - w).abs() < 1e-6)) && xs.iter().all(|x| *x > 0.0));
}

/// 三角関数の 1 周期でずらすと、整数でなくなる
#[test]
fn integers_do_not_turn() {
    let s = Sets::new();
    assert!(!s.read("sin(10)∈⦃sin(n)∣n∈ℤ⦄").unwrap().contains("成り立たない"));
    s.member("⦃sin(π*n/6)∣n∈ℤ⦄", &["1/2", "-1"], &["1/3"]);
    // 2¹⁰⁰ + 1 は 2 の累乗でない（f64 では 2¹⁰⁰ と同じ数）
    s.member("⦃2^n∣n∈ℕ⦄", &["2^100"], &["2^100+1"]);
}

#[test]
fn a_whole_turn() {
    let s = Sets::new();
    // 1 周期だけ調べれば、見つからないことも言える
    s.member("⦃(cos(t),sin(t))∣t∈ℝ⦄", &["(3/5,4/5)", "(-1,0)", "(0,-1)"], &["(1,1)", "(3/5,3/5)"]);
    s.member("⦃(cos(3t),sin(2t))∣t∈ℝ⦄", &["(1,0)", "(0,sqrt(3)/2)"], &["(1,1)", "(0,1)"]);
    s.member("⦃sin(t)∣t∈ℝ⦄", &["1", "-1/2"], &["2"]);
}

#[test]
fn image_meets_an_interval() {
    let s = Sets::new();
    s.member("⦃t^2∣t∈[0,2]⦄∩[1,9]", &[1.0, 2.5, 4.0], &[0.5, 4.5]);
    near(&ends(&s, "⦃x∣x∈⦃t^2∣t∈[0,2]⦄∩[1,9]⦄"), &[1.0, 4.0]);
    s.same("⦃x∣x∈⦃t^2∣t∈[0,2]⦄∩[1,9]⦄", "⦃x∣1<=x<=4⦄");
    // 名前の集合を通しても同じ
    let a = Sets::new().def("A=⦃t^2∣t∈[0,2]⦄");
    a.same("⦃x∣x∈A∩[1,9]⦄", "⦃x∣1<=x<=4⦄");
    a.member("A", &[4.0, 0.0], &[5.0, -1.0]);
    // 差（箱は、集合の全体が入る ±12）
    a.clone().half(12.0).same("⦃x∣x∈[-1,9]∖A⦄", "⦃x∣(-1<=x<0)∨(4<x<=9)⦄");
}

#[test]
fn curve_meets_a_half_plane() {
    let s = Sets::new();
    s.same("⦃(t,t^2)∣t∈[0,2]⦄∩⦃(x,y)∣y>=1⦄", "⦃(x,y)∣y=x^2, 1<=x<=2⦄");
}

#[test]
fn the_element_may_use_the_same_name() {
    let s = Sets::new();
    s.same("⦃x∣x∈⦃x^2∣x∈[0,2]⦄⦄", "⦃x∣0<=x<=4⦄");
    s.same("⦃t∣t∈⦃t^2∣t∈[0,2]⦄⦄", "⦃x∣0<=x<=4⦄");
}

#[test]
fn an_image_that_cannot_be_solved() {
    let s = Sets::new();
    // t + sin t は増える: [0, π] の像は [0, π]
    s.member("⦃t+sin(t)∣t∈[0,π]⦄", &["0", "1", "π"], &["-1/10", "4"]);
    s.member("⦃t+sin(t)∣0<=t<π⦄", &["0", "1"], &["π"]);
    assert!(s.read("1∈⦃t+sin(t)∣t∈[0,π]⦄").unwrap().contains("数値で確かめた"));
    // 2 成分（サイクロイド）: 頂点 (π, 2)
    s.member("⦃(t-sin(t),1-cos(t))∣t∈[0,2π]⦄", &["(π,2)", "(0,0)"], &["(π,1)"]);
    // 正確に決まる答えには付けない
    assert!(!s.read("9∈⦃t^2∣t∈[0,4]⦄").unwrap().contains("数値で確かめた"));
}

// ---------------------------------------------------------------- ∈ ℝ・ℂ

#[test]
fn where_a_value_exists() {
    let s = Sets::new();
    s.same("⦃x∣sqrt(x+1)∈ℝ⦄", "⦃x∣x>=-1⦄");
    s.same("⦃x∣1/(x-2)∈ℝ⦄", "⦃x∣x!=2⦄".replace("!=", "≠").as_str());
    s.same("⦃x∣ln(x-1)∈ℝ⦄", "⦃x∣x>1⦄");
    s.same("⦃x∣sqrt(1-ln(x))∈ℝ⦄", "⦃x∣0<x<=e⦄");
    // 関数の定義は開いてから
    s.clone().def("f(x)=sqrt(4-x^2)").same("⦃x∣f(x)∈ℝ⦄", "⦃x∣-2<=x<=2⦄");
    // 開区間 (−∞, ∞) も同じ
    s.same("⦃x∣sqrt(x+1)∈(-∞,∞)⦄", "⦃x∣x>=-1⦄");
    // 値のある式は、今までどおり全体
    s.same("⦃x∣x^2+1∈ℝ⦄", "⦃x∣x∈ℝ⦄");
}

#[test]
fn numbers_without_a_value() {
    let s = Sets::new();
    s.member("ℝ", &["2", "π", "sqrt(2)"], &["1/0", "sqrt(-1)", "ln(0)", "i"]);
    s.member("ℂ", &["sqrt(-1)", "i", "1+2i", "3"], &["1/0", "ln(0)"]);
    s.member("ℤ", &["3", "-2", "6/3", "sqrt(9)"], &["1/0", "1/2", "π"]);
    s.member("ℕ", &["3"], &["0", "-2", "1/0"]);
    assert!(s.read("1/0∈ℝ").unwrap().contains("左辺に値がありません"));
    assert!(s.read("1/0∉ℝ").unwrap().contains("成り立つ（真）"));
}

// ---------------------------------------------------------------- ℚ

#[test]
fn rational_numbers() {
    let s = Sets::new();
    s.member("ℚ", &["1", "-3/7", "0.125", "sqrt(4)", "sqrt(2)*sqrt(8)", "cos(π/3)", "ln(e^2)", "log(1000)", "ln(8)/ln(2)", "(1+sqrt(2))^2-2sqrt(2)"], &["sqrt(2)", "π", "e", "sqrt(2)+sqrt(3)", "2^(1/3)", "ln(2)", "cos(1)", "cos(π/7)", "log(2)", "ln(3)/ln(2)", "i", "π^2+1", "1/0"]);
    s.member("ℚ×ℚ", &["(1,2)"], &["(1,sqrt(2))"]);
    s.member("ℚ^(2)", &["(1,2)", "(1/3,-2)"], &["(1,sqrt(2))", "(π,1)"]);
    s.member("ℝ^(2)", &["(1,2)", "(1,sqrt(2))"], &["(1,1/0)"]);
    s.member("ℤ^(3)", &["(1,2,3)"], &["(1,2,1/2)"]);
    s.clone().def("A=ℚ").member("A", &["1/3"], &["sqrt(2)", "ln(2)"]);
    s.clone().def("A=ℚ^(2)").member("A", &["(1,2)"], &["(1,sqrt(2))"]);
    // 近い小数でなく、元の式で決める
    s.member("ℚ", &["1.41421356237"], &["sqrt(2)+10^(-12)"]);
    // 集合の中・差の中でも
    s.member("ℝ∖ℚ", &["sqrt(2)"], &["1/2"]);
    s.member("⦃q^2∣q∈ℚ⦄", &["4/9"], &["2"]);
    s.member("⦃x∣x∈ℚ, x>0⦄", &["1/2"], &["-1", "sqrt(2)"]);
}

#[test]
fn undecided_is_said() {
    let s = Sets::new();
    let k = s.read("π+e∈ℚ").unwrap();
    assert!(k.contains("決められません") && !k.contains("成り立"), "{k}");
    // スライダーの丸めた値からは、元の数が分からない。短い小数なら有理数
    let c = Sets::new().slider("c", 2.0f64.sqrt()).slider("d", 0.75);
    assert!(c.read("c∈ℚ").unwrap().contains("決められません"));
    c.member("ℚ", &["d", "1/d"], &[]);
    // 片方で決まれば答える
    s.member("ℚ×ℚ", &[] as &[&str], &["(π+e,sqrt(2))"]);
}

// ---------------------------------------------------------------- 束縛でない名前

#[test]
fn a_free_name_is_not_bound() {
    let s = Sets::new().slider("a", 2.0);
    s.member("⦃(a,y)∣0<=y<=1⦄", &[(2.0, 1.0)], &[(3.0, 1.0), (2.0, 2.0)]);
    s.member("⦃(x,a*x)∣x∈[0,1]⦄", &[(1.0, 2.0), (0.5, 1.0)], &[(1.0, 1.0)]);
    // t がスライダーで、条件が宣言していなければ外の名前
    Sets::new().slider("t", 2.0).member("⦃(t,y)∣0<=y<=1⦄", &[(2.0, 1.0)], &[(3.0, 1.0)]);
    // 宣言していれば束縛
    Sets::new().slider("t", 2.0).member("⦃t^2∣t∈[0,3]⦄", &[9.0, 1.0], &[10.0]);
    Sets::new().slider("p", 2.0).member("⦃(p,q)∣p^2+q^2<1⦄", &[(0.0, 0.5)], &[(2.0, 0.0)]);
}

// ---------------------------------------------------------------- 定義の中の ⋃・⋂

#[test]
fn a_union_in_a_definition() {
    let s = Sets::new().def("A=@bigcup(k; 0<=k<=2) ⦃x∣2k<=x<=2k+1⦄");
    s.member("A", &[1.0, 5.0], &[1.5, 6.0]);
    near(&ends(&s, "⦃x∣x∈A⦄"), &[0.0, 1.0, 2.0, 3.0, 4.0, 5.0]);
    // ほかの集合との演算
    s.member("A∩[1,2]", &[1.0, 2.0], &[1.5, 3.0]);
    // 行そのもの
    assert!(s.read("A=@bigcup(k; 0<=k<=2) ⦃x∣2k<=x<=2k+1⦄").is_ok());
    // スライダーの上限
    let n = |v: f64| Sets::new().slider("n", v).def("B=@bigcup(k; 0<=k<=n) ⦃(x,y)∣(x-k)^2+y^2<=1/9⦄");
    n(1.0).member("B", &[(1.0, 0.0)], &[(2.0, 0.0)]);
    n(2.0).member("B", &[(2.0, 0.0)], &[(3.0, 0.0)]);
    // ⋂
    let c = Sets::new().def("C=@bigcap(k; 1<=k<=3) ⦃x∣0<=x<1+1/k⦄");
    c.member("C", &["0", "5/4"], &["4/3"]);
}

#[test]
fn a_long_union_has_no_limit() {
    // [2k, 2k+1] を 1001 個: 1001 = 2·500 + 1 は入り、1001.5 は入らない
    let s = Sets::new().def("A=@bigcup(k; 0<=k<=1000) ⦃x∣2k<=x<=2k+1⦄");
    s.member("A", &[1001.0, 2000.0], &[1001.5, 2002.0]);
    s.member("@bigcup(k; 0<=k<=1000) ⦃x∣2k<=x<=2k+1⦄", &[1001.0], &[1001.5]);
}

// ---------------------------------------------------------------- 性質（2.5）

/// 内包・像・∃・直接の条件が同じ
#[test]
fn ways_of_writing() {
    let s = Sets::new();
    for (range, lo_open, hi_open) in openings("0", "1") {
        let rel = |open: bool| if open { "<" } else { "<=" };
        // 3t は [0, 3]、t² は [0, 1]、t² − t は [−1/4, 0]（0 は t = 0 か t = 1 で取る）
        let direct = [
            ("3t", format!("⦃x∣0{}x{}3⦄", rel(lo_open), rel(hi_open)), ["0", "1", "3"]),
            ("t^2", format!("⦃x∣0{}x{}1⦄", rel(lo_open), rel(hi_open)), ["0", "1/2", "1"]),
            ("t^2-t", format!("⦃x∣-1/4<=x{}0⦄", rel(lo_open && hi_open)), ["-1/4", "-1/8", "0"]),
        ];
        for (f, want, points) in direct {
            let image = format!("⦃{f}∣t∈{range}⦄");
            let exists = format!("⦃x∣@exists(t∈{range}) x={f}⦄");
            let inside = format!("⦃x∣x∈{image}⦄");
            for set in [&image, &exists, &inside] {
                s.same(set, &want);
                s.same_at(set, &want, &points);
                s.same_at(set, &want, &["-1/3", "4", "-1"]);
            }
        }
    }
}

#[test]
fn names_do_not_matter() {
    let s = Sets::new();
    s.names("⦃x∣x∈⦃$^2∣$∈[0,2]⦄∩[1,9]⦄", &["t", "s", "k", "y", "a", "q"]);
    for v in ["t", "s", "k", "i", "y", "a", "q", "n"] {
        let set = format!("⦃{v}^2-{v}∣{v}∈(0,3)⦄");
        for s in [Sets::new(), Sets::new().slider("a", 7.0).slider("s", 1.0), Sets::new().slider("t", 0.0).slider("q", 2.0)] {
            s.member(&set, &["-1/4", "0"], &["6", "-1"]);
        }
    }
}

#[test]
fn an_empty_range() {
    let s = Sets::new();
    s.member("⦃t^2∣t∈(1,1)⦄", &[] as &[f64], &[1.0, 0.0]);
    s.member("⦃t^2∣t∈∅⦄", &[] as &[f64], &[1.0, 0.0]);
    assert!(s.shape("⦃x∣x∈⦃t^2∣2<=t<=1⦄∩[0,9]⦄").is_empty());
}

#[test]
fn an_isolated_point_adds_one_point() {
    let s = Sets::new();
    let (a, b) = (s.shape("⦃x∣x∈⦃t^2∣t∈[0,1]⦄⦄"), s.shape("⦃x∣x∈⦃t^2∣t∈[0,1]⦄∪⦃3⦄⦄"));
    assert!(same_points(&a.ends, &b.ends) && b.points.len() == a.points.len() + 1 && (b.points[0][0] - 3.0).abs() < 1e-6);
    s.steady("⦃x∣x∈⦃t^2∣t∈[0,2]⦄∩[1,9]⦄");
}

// ---------------------------------------------------------------- 節に無い例

#[test]
fn other_examples() {
    let s = Sets::new();
    // √t の像と 1/(1+t²) の像
    s.member("⦃sqrt(t)∣t∈[1,9]⦄", &["1", "sqrt(2)", "3"], &["1/2", "-1", "4"]);
    s.member("⦃1/(1+t^2)∣t∈ℝ⦄", &["1", "1/2", "1/100"], &["0", "2", "-1"]);
    // 直積・入れ子の像: {2u ∣ u ∈ {t² ∣ t ∈ [0, 2]}} = [0, 8]
    s.member("⦃2u∣u∈⦃t^2∣t∈[0,2]⦄⦄", &[0.0, 8.0], &[9.0, -1.0]);
    s.member("⦃t^2∣t∈[0,2]⦄×⦃0,1⦄", &[(4.0, 1.0)], &[(5.0, 1.0), (4.0, 2.0)]);
    // 分数の集合 a/b（a は整数、b は 1〜9）: 5/7 は入り、1/11 は入らない
    s.member("⦃a/b∣a∈ℤ, b∈⦃1,2,3,4,5,6,7,8,9⦄⦄", &["5/7", "-2"], &["1/11"]);
    // 等式がちょうど成り立つか（丸めの近さでない）
    s.member("⦃(x,y)∣x^2+y^2=1⦄", &["(cos(1),sin(1))", "(3/5,4/5)", "(sqrt(2)/2,sqrt(2)/2)"], &["(3/5,0.8000000001)"]);
    // 像の和の像・∀ のある条件: {2s ∣ s ∈ {t² ∣ 0 ≤ t ≤ 1} ∪ {t² + 5 ∣ 0 ≤ t ≤ 1}} = [0, 2] ∪ [10, 12]
    s.member("⦃2s∣s∈⦃t^2∣t∈[0,1]⦄∪⦃t^2+5∣t∈[0,1]⦄⦄", &[0.0, 2.0, 11.0], &[3.0, 13.0]);
    s.member("⦃x∣@forall(t∈[0,1]) x>=t^2⦄", &["1", "2"], &["1/2"]);
    // 補集合・対称差
    s.member("(⦃t^2∣t∈[0,2]⦄)ᶜ", &[-1.0, 5.0], &[0.0, 4.0]);
    s.member("⦃t^2∣t∈[0,2]⦄△[1,9]", &[0.5, 9.0], &[1.0, 4.0]);
}

/// 整数を途中まで調べて見つからなくても、「偽」と言わない（見つかったときの「真」は言う）
#[test]
fn a_partial_search_never_says_false() {
    let s = Sets::new();
    for q in ["sqrt(2)∈⦃a+b*sqrt(3)∣a∈ℤ, b∈ℤ⦄", "sqrt(2)+sqrt(3)∈⦃a*sqrt(5)+b∣a∈ℤ, b∈ℤ⦄"] {
        let text = s.read(q).unwrap();
        assert!(text.contains("決められません"), "{q}: {text}");
    }
    s.member("⦃a+b*sqrt(3)∣a∈ℤ, b∈ℤ⦄", &["5-2sqrt(3)"], &[]);
    // 無理数が分数の集合に入らないことは、探さなくても分かる
    for q in ["sqrt(2)∈⦃m/n∣m∈ℤ, n∈ℕ⦄", "sqrt(3)∈⦃a/b∣a∈ℤ, b∈ℤ⦄", "π∈⦃a/b∣a∈ℤ, b∈ℕ⦄"] {
        assert!(s.read(q).unwrap().contains("成り立たない（偽）"), "{q}");
    }
}

/// 限りなく近づくだけの値を、丸めで「入る」と言わない
#[test]
fn a_limit_is_not_a_member() {
    let s = Sets::new();
    for row in ["1∈⦃t/sqrt(1+t^2)∣t∈ℝ⦄", "0∈⦃e^(-t^2)∣t∈ℝ⦄", "1∈⦃t^2/(1+t^2)∣t>0⦄"] {
        let k = s.read(row).unwrap();
        assert!(!k.contains("成り立つ（真）"), "{row}: {k}");
    }
    s.member("⦃t/sqrt(1+t^2)∣t∈ℝ⦄", &["1/2", "-3/5", "0"], &[] as &[&str]);
    s.member("⦃floor(t)∣0<t<1⦄", &["0"], &["1"]);
}

/// 番号に限りのない k/2ⁿ の集合: 大きな n では、丸めた値がどれも整数に見える。それで「真」と言わない（文書 26 の SN14）
#[test]
fn large_rounded_numbers_are_not_integers() {
    let s = Sets::new();
    let no = |q: &str| assert!(s.read(q).unwrap().contains("成り立たない（偽）"), "{q}: {:?}", s.read(q));
    let yes = |q: &str| assert!(s.read(q).unwrap().contains("成り立つ（真）"), "{q}: {:?}", s.read(q));
    // 分母の素因数から決まる
    for q in ["1/3∈⦃k/2^n∣n∈ℕ, k∈ℤ⦄", "1/7∈⦃k/10^n∣n∈ℕ, k∈ℤ⦄", "π∈⦃k/10^n∣n∈ℕ, k∈ℤ⦄", "sqrt(2)∈⦃k/2^n∣n∈ℕ, k∈ℤ⦄", "π∈⦃k/(2^n+1)∣n∈ℕ, k∈ℤ⦄", "10^20/3∈ℤ"] {
        no(q);
    }
    for q in ["1/8∈⦃k/10^n∣n∈ℕ, k∈ℤ⦄", "5/12∈⦃k/6^n∣n∈ℕ, k∈ℤ⦄", "1/2^70∈⦃k/2^n∣n∈ℕ, k∈ℤ⦄", "1/11∈⦃k/(2^n+1)∣n∈ℕ, k∈ℤ⦄", "π∈⦃kπ/2^n∣n∈ℕ, k∈ℤ⦄", "10^20/5∈ℤ"] {
        yes(q);
    }
    // 形から決まらないものは、見つからなければ「決められない」
    for q in ["1/3∈⦃k/(n^2+1)∣n∈ℕ, k∈ℤ⦄", "π*10^20∈ℤ"] {
        let text = s.read(q).unwrap();
        assert!(text.contains("決められません"), "{q}: {text}");
    }
}
