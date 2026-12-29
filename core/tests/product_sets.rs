//! 次元の高い、とびとびの成分の集合 $\{x\in\{0,1\}^n\mid\dots\}$ と、とびとびと連続の混ざった直積・$\mathbb R^n$ の n がスライダーの領域。
//! 個数は 2 項係数・$2^{n-1}$・フィボナッチ数の手計算と、点を 1 つずつ数える別の数え方（このファイルの [`brute`]）で比べる

#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

fn with(defs: &[&str]) -> Sets {
    defs.iter().fold(Sets::new(), |s, d| s.def(d))
}

#[track_caller]
fn kind(s: &Sets, row: &str) -> String {
    s.read(row).unwrap_or_else(|e| panic!("{row}: {e}"))
}

#[track_caller]
fn holds(s: &Sets, rows: &[(&str, bool)]) {
    for (row, want) in rows {
        let k = kind(s, row);
        assert!(k.contains(if *want { "成り立つ（真）" } else { "成り立たない（偽）" }), "{row}: {want} のはず: {k}");
    }
}

/// {0, …, m−1}^n の点で `ok` をみたすものの数
fn brute(m: usize, n: u32, ok: impl Fn(&[usize]) -> bool) -> usize {
    (0..m.pow(n)).filter(|r| ok(&(0..n).map(|k| r / m.pow(k) % m).collect::<Vec<_>>())).count()
}

/// 数になる行の値（高さ 0〜10⁴ の範囲）
#[track_caller]
fn value(s: &Sets, row: &str) -> f64 {
    let m = s.clone().half(20000.0).solid().mesh(row);
    let z: Vec<f32> = m.positions().chunks_exact(3).map(|c| c[2]).filter(|z| z.is_finite()).collect();
    assert!(!z.is_empty() && z.iter().all(|v| *v == z[0]), "{row}: 1 つの値のはず");
    f64::from(z[0])
}

const EVEN: &str = "⦃x∣(x∈⦃0,1⦄^(4))∧(mod(( @sum(i,1,4) x_(i))-(0),2)=0)⦄";

#[test]
fn even_words_of_length_four() {
    let s = Sets::new();
    let k = kind(&s, &format!("E= {EVEN}"));
    assert_eq!(k, "E の定義（有限集合（8 個: (0, 0, 0, 0), (0, 0, 1, 1), (0, 1, 0, 1), (0, 1, 1, 0), (1, 0, 0, 1), (1, 0, 1, 0), (1, 1, 0, 0), (1, 1, 1, 1)））");
    // 名前・番号の文字・式を変える
    for (row, n) in [
        ("C= ⦃c∣(c∈⦃0,1⦄^(4))∧(mod(( @sum(k,1,4) c_(k))-(1),2)=0)⦄", 8),
        ("E= ⦃x∣(x∈⦃0,1⦄^(5))∧(@sum(i,1,5) x_(i)=2)⦄", 10),
        ("E= ⦃x∣(x∈⦃0,1⦄^(6))∧(@sum(i,1,6) x_(i)>=5)⦄", 7),
        ("E= ⦃x∣(x∈⦃-1,1⦄^(6))∧(@sum(i,1,6) x_(i)=0)⦄", 20),
        ("E= ⦃x∣(x∈⦃0,1⦄^(5))∧(x_1=x_2)⦄", 16),
        ("E= ⦃x∣(x∈⦃0,1,2⦄^(4))∧(@sum(i,1,4) x_(i)=4)⦄", brute(3, 4, |x| x.iter().sum::<usize>() == 4)),
        ("E= ⦃x∣(x∈⦃0,1,2⦄^(4))∧(@sum(i,1,4) x_(i)^(2)=4)⦄", brute(3, 4, |x| x.iter().map(|v| v * v).sum::<usize>() == 4)),
        ("E= ⦃x∣(x∈⦃0,1⦄^(6))∧(mod(( @sum(i,1,6) i x_(i))-(0),7)=0)⦄", brute(2, 6, |x| x.iter().enumerate().map(|(k, v)| (k + 1) * v).sum::<usize>() % 7 == 0)),
        ("E= ⦃x∣(x∈⦃0,1⦄^(6))∧(@sum(i,1,6) x_(i)=3)∧(x_1=1)⦄", 10),
        ("E= ⦃x∣(x∈⦃0,1⦄^(5))∧(x_1+x_2=1)∧(x_3+x_4+x_5=1)⦄", 6),
    ] {
        let k = kind(&s, row);
        assert!(k.contains(&format!("有限集合（{n} 個")), "{row}: {n} 個のはず: {k}");
    }
    // 空・全部
    assert!(kind(&s, "E= ⦃x∣(x∈⦃0,1⦄^(4))∧(@sum(i,1,4) x_(i)=9)⦄").contains("空集合"));
    assert!(kind(&s, "E= ⦃x∣(x∈⦃0,1⦄^(4))∧(@sum(i,1,4) x_(i)<=4)⦄").contains("（16 個"));
}

#[test]
fn a_condition_that_is_not_a_sum_is_checked_point_by_point() {
    let s = Sets::new();
    // 1 の並ばない語: フィボナッチ数 F_{n+2}
    let k = kind(&s, "E= ⦃x∣(x∈⦃0,1⦄^(6))∧(@sum(i,1,5) x_(i)x_(i+1)=0)⦄");
    assert!(k.contains("（21 個"), "{k}");
    let k = kind(&s, "E= ⦃x∣(x∈⦃0,1⦄^(5))∧(@sum(i,1,4) x_(i)x_(i+1)=4)⦄");
    assert!(k.contains("（1 個: (1, 1, 1, 1, 1)）"), "{k}");
    // 大きければ、数えずに「調べ終わらない」
    let e = s.error("E= ⦃x∣(x∈⦃0,1⦄^(40))∧(@sum(i,1,39) x_(i)x_(i+1)=0)⦄");
    assert!(e.contains("調べ終わりません") && e.contains("1099511627776"), "{e}");
}

#[test]
fn large_words_are_counted_without_listing() {
    let row = "E= ⦃x∣(x∈⦃0,1⦄^(n))∧(mod(( @sum(i,1,n) x_(i))-(0),2)=0)⦄";
    for (n, want) in [(4.0, "（8 個"), (10.0, "（512 個"), (20.0, "（2¹⁹ = 524288 個"), (40.0, "（2³⁹ = 549755813888 個"), (64.0, "（2⁶³ = 9223372036854775808 個"), (300.0, "（2²⁹⁹ 個")] {
        let s = Sets::new().slider("n", n);
        let k = kind(&s, row);
        assert!(k.contains(want), "n = {n}: {k}");
        assert!(s.used_sliders(row).unwrap().contains(&"n".to_string()), "n = {n}");
    }
    // C(40, 20)
    let k = kind(&Sets::new(), "E= ⦃x∣(x∈⦃0,1⦄^(40))∧(@sum(i,1,40) x_(i)=20)⦄");
    assert!(k.contains("（137846528820 個"), "{k}");
    // 個数の値・空かどうか・所属
    let e = "E= ⦃x∣(x∈⦃0,1⦄^(14))∧(mod(( @sum(i,1,14) x_(i))-(0),2)=0)⦄";
    assert_eq!(value(&with(&[e]), "{count} (E)"), 8192.0);
    assert_eq!(value(&with(&[e]), "abs(E)"), 8192.0);
    holds(&with(&["E= ⦃x∣(x∈⦃0,1⦄^(40))∧(@sum(i,1,40) x_(i)=41)⦄", "F= ⦃x∣(x∈⦃0,1⦄^(40))∧(@sum(i,1,40) x_(i)=39)⦄"]), &[("E=∅", true), ("F=∅", false), ("E≠∅", false), ("F≠∅", true)]);
}

#[test]
fn old_answers_for_small_words_stay() {
    let s = with(&[&format!("E= {EVEN}")]);
    holds(&s, &[("(1,1,0,0)∈E", true), ("(1,0,0,0)∈E", false), ("(1,0,0,0)∉E", true), ("E=∅", false)]);
    assert_eq!(value(&s, "{count} (E)"), 8.0);
    let s = Sets::new();
    assert_eq!(kind(&s, "E= ⦃x∣(x∈⦃0,1⦄^(3))∧(mod(( @sum(i,1,3) x_(i))-(0),2)=0)⦄"), "有限集合の点 4 個（すべての点 8 個を調べた）");
    assert_eq!(kind(&s, "E= ⦃x∣(x∈⦃0,1⦄^(2))∧(x_1=x_2)⦄"), "有限集合の点 2 個（すべての点 4 個を調べた）");
    assert!(kind(&s, "E= ⦃(a,b,c,d)∣((a,b,c,d)∈⦃0,1⦄^(4))∧(a+b+c+d=2)⦄").contains("平面の点どうしの関係"));
    assert_eq!(kind(&s, "⦃0,1⦄×⦃0,1⦄×⦃0,1⦄×⦃0,1⦄"), "成分が 4 個の点の集合（16 個の点。次元を 4 にしてください。切り口か射影を描けます）");
}

// ---------------------------------------------------------------------------
// とびとびと連続の混ざった直積
// ---------------------------------------------------------------------------

const MIXED: &str = "S= ⦃(x,y)∣((x,y)∈⦃0,1⦄^(4)×[0,1])∧(@sum(i,1,4) x_(i)+y=2)⦄";

#[test]
fn a_word_and_a_number_in_an_interval() {
    let s = Sets::new();
    assert_eq!(kind(&s, MIXED), "S の定義（有限集合（10 個: y = 0 で 6 個、y = 1 で 4 個））");
    for (row, want) in [
        // 端の開閉
        ("S= ⦃(x,y)∣((x,y)∈⦃0,1⦄^(4)×(0,1])∧(@sum(i,1,4) x_(i)+y=2)⦄", "（4 個: y = 1 で 4 個）"),
        ("S= ⦃(x,y)∣((x,y)∈⦃0,1⦄^(4)×[0,1))∧(@sum(i,1,4) x_(i)+y=2)⦄", "（6 個: y = 0 で 6 個）"),
        ("S= ⦃(x,y)∣((x,y)∈⦃0,1⦄^(4)×(0,1))∧(@sum(i,1,4) x_(i)+y=2)⦄", "空集合"),
        // 名前・順番を変える
        ("T= ⦃(t,v)∣((t,v)∈[0,1]×⦃0,1⦄^(3))∧(t+ @sum(j,1,3) v_(j)=1)⦄", "（4 個: t = 0 で 3 個、t = 1 で 1 個）"),
        // y が分数でも決まる: x の和 0, 1, 2 と y = (2 − 和)/2
        ("S= ⦃(x,y)∣((x,y)∈⦃0,1⦄^(2)×[0,1])∧(@sum(i,1,2) x_(i)+2y=2)⦄", "（4 個: y = 0 で 1 個、y = 0.5 で 2 個、y = 1 で 1 個）"),
        ("S= ⦃(x,y)∣((x,y)∈⦃0,1⦄^(2)×[0,1])∧(x_1+x_2+y=1)⦄", "（3 個: y = 0 で 2 個、y = 1 で 1 個）"),
        ("S= ⦃(x,y)∣((x,y)∈⦃0,1⦄^(4)×[0,1])∧(@sum(i,1,4) x_(i)+y=7)⦄", "空集合"),
        // 不等式: 和 0（1 通り）・1（2 通り）は全部の y、和 2（1 通り）は y = 0 だけ
        ("S= ⦃(x,y)∣((x,y)∈⦃0,1⦄^(2)×[0,1])∧(@sum(i,1,2) x_(i)+y<=2)⦄", "y ∈ [0, 1] が 3 通り"),
    ] {
        let k = kind(&s, row);
        assert!(k.contains(want), "{row}: {k}");
    }
    let k = kind(&s, "S= ⦃(x,y)∣((x,y)∈⦃0,1⦄^(2)×[0,1])∧(@sum(i,1,2) x_(i)+y<=2)⦄");
    assert!(k.contains("無限集合") && k.contains("y ∈ {0} が 1 通り"), "{k}");
    // n がスライダー: C(n, 2) + C(n, 1)
    for (n, want) in [(3.0, "（6 個"), (5.0, "（15 個"), (30.0, "（465 個")] {
        let k = kind(&Sets::new().slider("n", n), "S= ⦃(x,y)∣((x,y)∈⦃0,1⦄^(n)×[0,1])∧(@sum(i,1,n) x_(i)+y=2)⦄");
        assert!(k.contains(want), "n = {n}: {k}");
    }
    // 連続の成分が 2 つ: 和 0 で y + z = 2 の 1 点 (1, 1)、和 1（2 通り）で線分、和 2 で (0, 0)。前は誤りだった（`set_pairs_rest.rs`）
    let k = kind(&s, "S= ⦃(x,y,z)∣((x,y,z)∈⦃0,1⦄^(2)×[0,1]×[0,1])∧(@sum(i,1,2) x_(i)+y+z=2)⦄");
    assert!(k.contains("次元 1") && k.contains("(1, 1) の 1 点（1 通り）") && k.contains("を結ぶ線分（2 通り）") && k.contains("(0, 0) の 1 点（1 通り）"), "{k}");
}

#[test]
fn a_vector_component_is_not_a_relation_of_numbers() {
    // 単射・全射などの表を作らない（x は数でない）。数どうしの組なら、今までどおり作る
    let (vector, plain) = (MIXED, "R= ⦃(x,y)∣((x,y)∈⦃0,1⦄×[0,1])∧(x+y=1)⦄");
    for (row, name, want) in [(vector, "S", false), (plain, "R", true)] {
        let params = graph_core::eval::Params::new();
        let mut rows = [row.to_string()];
        let _defs = graph_core::generic::install(row, &mut rows, &params).unwrap();
        assert_eq!(graph_core::relation::of(name).is_some(), want, "{row}");
    }
}

#[test]
fn points_of_the_mixed_set() {
    let s = with(&[MIXED]);
    holds(&s, &[
        ("((1,1,0,0),0)∈S", true),
        ("(1,1,0,0,0)∈S", true),
        ("((1,0,0,0),1)∈S", true),
        ("((1,0,0,0),1/2)∈S", false),
        ("((1,1,0,0),1)∈S", false),
        ("((1,1,0,0),1)∉S", true),
        ("((1,1/2,0,0),1/2)∈S", false),
        ("((1,1,1,0),-1)∈S", false),
        ("S=∅", false),
        ("S≠∅", true),
    ]);
    assert!(s.error("((1,1,0),0)∈S").contains("成分の数"));
    assert_eq!(value(&s, "{count} (S)"), 10.0);
}

// ---------------------------------------------------------------------------
// ℝ^n の n がスライダー
// ---------------------------------------------------------------------------

const BALL: &str = "D= ⦃x∣(x∈ℝ^(n))∧(@sum(i,1,n) abs(x_(i))<=1)⦄";

#[test]
fn the_dimension_is_a_slider() {
    let two = Sets::new().slider("n", 2.0);
    let g = two.shape(BALL);
    assert!((g.area - 2.0).abs() < 0.03, "{}", g.area);
    assert!(two.used_sliders(BALL).unwrap().contains(&"n".to_string()));
    two.same(BALL, "D= ⦃x∣(x∈[-∞,∞]×[-∞,∞])∧(@sum(i,1,2) abs(x_(i))<=1)⦄");
    // 正八面体の表面: 8 枚の三角形、表面積 4√3
    let three = Sets::new().slider("n", 3.0).solid();
    let g = three.shape(BALL);
    assert!((g.area - 4.0 * 3f64.sqrt()).abs() < 0.05, "{}", g.area);
    three.same(BALL, "D= ⦃x∣(x∈[-∞,∞]×[-∞,∞]×[-∞,∞])∧(@sum(i,1,3) abs(x_(i))<=1)⦄");
    // 4 次元以上は、案内と所属
    for (n, want) in [(4.0, "次元を 4 にしてください"), (5.0, "次元を 5 にしてください"), (12.0, "10 次元まで")] {
        let k = kind(&Sets::new().slider("n", n), BALL);
        assert!(k.contains(&format!("成分が {n} 個の点の集合")) && k.contains(want), "n = {n}: {k}");
    }
    let four = Sets::new().slider("n", 4.0).def(BALL);
    holds(&four, &[("(1/4,1/4,1/4,1/4)∈D", true), ("(1/4,1/4,1/4,1/2)∈D", false), ("(1/2,1/2,0,0)∈D", true), ("(1/2,1/2,0,1/100)∈D", false)]);
    holds(&Sets::new().slider("n", 5.0).def(BALL), &[("(1/5,1/5,1/5,1/5,1/5)∈D", true), ("(1/5,1/5,1/5,1/5,1/4)∈D", false)]);
}

#[test]
fn other_regions_with_a_slider_dimension() {
    let s = Sets::new().slider("n", 2.0);
    s.same("D= ⦃x∣(x∈ℝ^(n))∧(@norm(x) <=1)⦄", "D= ⦃x∣(x∈[-∞,∞]×[-∞,∞])∧(@norm(x) <=1)⦄");
    let g = s.shape("D= ⦃x∣(x∈[-1,1]^(n))∧(@sum(i,1,n) x_(i)<=0)⦄");
    assert!((g.area - 2.0).abs() < 0.03, "{}", g.area);
    // 1 次元は線分
    let g = Sets::new().slider("n", 1.0).shape("⦃x∣(x∈ℝ^(n))∧(@sum(i,1,n) abs(x_(i))<=1)⦄");
    assert!((g.solid - 2.0).abs() < 1e-3 || g.triangles > 0, "{g:?}");
    // 決まっていない n・整数でない n
    assert!(Sets::new().error(BALL).contains("ℝ^n の n の値が決まっていません"));
    for n in [2.5, 0.0, -1.0] {
        assert!(Sets::new().slider("n", n).error(BALL).contains("1 以上の整数"), "{n}");
    }
    assert!(Sets::new().slider("n", 0.0).error("E= ⦃x∣(x∈⦃0,1⦄^(n))∧(@sum(i,1,n) x_(i)=1)⦄").contains("1 以上の整数"));
}
