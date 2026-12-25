//! 足し算でない積分（文書 41 の CG8）: 集合関数の行・ショケ積分・上限と最小の積分。
//! 文は `latexToText` の出力（LaTeX からの読みは web/src/lib/nonadditive.test.ts）。答えは手計算で、短い書き方と定義どおりの行の両方で確かめる。

#[path = "common/view.rs"]
mod view;

use graph_core::eval::Params;
use graph_core::scene::Part;
use view::Sheet;

fn params(ps: &[(&str, f64)]) -> Params {
    ps.iter().map(|(n, v)| (n.to_string(), num_complex::Complex64::new(*v, 0.0))).collect()
}

/// 最後の行の値（今の道）と、厳密値の道の LaTeX
fn value(rows: &[&str], ps: &[(&str, f64)]) -> (Result<f64, String>, String) {
    let params = params(ps);
    let mut own = [rows[rows.len() - 1].to_string()];
    let _defs = graph_core::generic::install(&rows.join("\n"), &mut own, &params).unwrap();
    let v = graph_core::equation::eval_constant_with(&own[0], &params).map(|v| v.0);
    (v, graph_core::exact::evaluate(&own[0], &params).latex)
}

fn near_with(rows: &[&str], ps: &[(&str, f64)], want: f64) {
    let v = value(rows, ps).0.unwrap_or_else(|e| panic!("{rows:?}: {e}"));
    assert!((v - want).abs() < 1e-8 * (1.0 + want.abs()), "{rows:?}: {v} ≠ {want}");
}

fn near(rows: &[&str], want: f64) {
    near_with(rows, &[], want);
}

/// 値と厳密値
fn is(rows: &[&str], want: f64, exact: &str) {
    near(rows, want);
    assert_eq!(value(rows, &[]).1, exact, "{rows:?}");
}

fn refused(rows: &[&str], why: &str) {
    let (v, latex) = value(rows, &[]);
    assert!(latex.is_empty(), "{rows:?}: {latex}");
    match v {
        Ok(v) => panic!("{rows:?}: 断るはずが {v}"),
        Err(e) => assert!(e.contains(why), "{rows:?}: {e}"),
    }
}

fn kind(rows: &[&str]) -> String {
    Sheet::new(rows).kind(rows.len() - 1)
}

fn holds(rows: &[&str], want: bool) {
    let k = kind(rows);
    assert!(k.starts_with(if want { "成り立つ（真）" } else { "成り立たない（偽）" }), "{rows:?}: {k}");
}

/// 行の下の注（種類の文に入る分と、絵の注）
fn notes(rows: &[&str]) -> String {
    let look = Sheet::new(rows).read(rows.len() - 1).unwrap_or_else(|e| panic!("{rows:?}: {e}"));
    let over = look.over.map(|s| s.notes.join("\n")).unwrap_or_default();
    let own = if let graph_core::equation::Plot::Scene(s) = look.plot { s.notes.join("\n") } else { String::new() };
    format!("{}\n{own}\n{over}", look.kind)
}

const TABLE: &str = "nu (∅)=0, nu (⦃1⦄) =0.3, nu (⦃2⦄) =0.4, nu (⦃1,2⦄) =1";

// ---- 1. 集合関数の行 ----

#[test]
fn values_of_set_functions() {
    let square = "nu (A)= {lambda} (A)^(2)";
    near(&[square, "nu ([0,3])"], 9.0);
    near(&[square, "nu ([0,1]∪[2,4])"], 9.0);
    near(&["m_1 (B)= sqrt({lambda} (B))", "m_1 ([1,5])"], 2.0);
    // 個数の式
    near(&["nu (A)= abs(A)^(2)", "nu (⦃1,2,5⦄)"], 9.0);
    near(&["nu (A)= {count} (A) ^(2)-{count} (A)", "nu (⦃1,2,5⦄)"], 6.0);
    // 区間なら長さ
    near(&["nu (A)= abs(A)^(2)", "nu ([0,3])"], 9.0);
    // 関数・ほかの測度をはさむ: P = λ の [0,1] への制限、g(p) = p²
    near(&["P=@restrict({lambda},[0,1])", "g(p)=p^(2)", "nu (A)=g(P(A))", "nu ([0,1/2])"], 0.25);
    near(&["mu={lambda}+3{delta}_1", "nu (A)= sqrt(mu(A))", "nu ([0,1])"], 2.0);
    // 全体の集合を書いた行・平面の集合・確率の分布（標準正規の半分は 1/2）
    near(&["nu (A)= {lambda} (A)(2- {lambda} (A)), A⊆[0,1]", "nu ([0,1/2])"], 0.75);
    refused(&["nu (A)= {lambda} (A)(2- {lambda} (A)), A⊆[0,1]", "nu ([0,2])"], "はみ出しています");
    near(&["nu (A)= {lambda} (A)^(2)", "nu (⦃(x,y)∣(x^(2)+y^(2)<=1)⦄)"], std::f64::consts::PI.powi(2));
    near(&["X∼N(0,1)", "nu (A)=P_(X)(A)^(2)", "nu ([0,∞))"], 0.25);
    // 値だけの行も描ける
    assert!(!kind(&["nu (A)= {lambda} (A)^(2)", "nu ([0,3])"]).is_empty());
    // スライダー
    near_with(&["nu (A)= {lambda} (A)^(p)", "nu ([0,4])"], &[("p", 0.5)], 2.0);
    // 等式: 真と偽を同じ数だけ
    holds(&[square, "nu ([0,1]∪[2,3])= nu ([0,1])+ nu ([2,3])"], false);
    holds(&[square, "nu ([0,1]∪[2,3])= nu ([0,1])+ nu ([2,3])+2"], true);
    holds(&["nu (A)= abs(A)^(2)", "nu (⦃1,2⦄)=4"], true);
    holds(&["nu (A)= abs(A)^(2)", "nu (⦃1,2⦄)=2"], false);
}

#[test]
fn values_of_a_table() {
    near(&[TABLE, "nu (⦃2⦄)"], 0.4);
    near(&[TABLE, "nu (⦃2,1⦄)"], 1.0);
    near(&[TABLE, "nu (∅)"], 0.0);
    near(&[TABLE, "nu (⦃x∣(x∈⦃1,2⦄)∧(x>=2)⦄)"], 0.4);
    near(&[TABLE, "X=⦃1,2⦄", "nu (X)"], 1.0);
    // 行を分けても、∅ を書かなくても
    let rows = ["nu (⦃3⦄) =1/4", "nu (⦃5⦄) =1/2", "nu (⦃3,5⦄) =2/3"];
    near(&[rows[0], rows[1], rows[2], "nu (⦃5,3⦄)-nu (⦃3⦄)"], 5.0 / 12.0);
    holds(&[TABLE, "nu (⦃1,2⦄) = nu (⦃1⦄) + nu (⦃2⦄)"], false);
    holds(&[TABLE, "nu (⦃1,2⦄) = nu (⦃1⦄) + nu (⦃2⦄)+0.3"], true);
    // 値の無い集合・全体に入らない点
    refused(&["nu (⦃1⦄) =0.3, nu (⦃2⦄) =0.4", "nu (⦃1⦄)"], "ν({1, 2}) の値がありません");
    refused(&[TABLE, "nu (⦃1,3⦄)"], "3 は");
    refused(&["nu (⦃1⦄) =0.3, nu (⦃1⦄) =0.4", "nu (⦃1⦄)"], "値が 2 つ");
}

#[test]
fn the_definition_row_says_what_it_found() {
    let k = kind(&["nu (A)= {lambda} (A)^(2)"]);
    assert!(k.contains("ν の定義（集合関数。増えるだけ"), "{k}");
    assert!(notes(&["nu (A)= {lambda} (A)^(2)"]).contains("ν([0, 1]) + ν((1, 2]) = 1 + 1、ν([0, 2]) = 4（足し算は成り立ちません）"));
    let t = notes(&[TABLE]);
    assert!(t.contains("増えるだけ") && t.contains("足し算は成り立ちません") && t.contains("凸:"), "{t}");
    let low = notes(&["nu (⦃1⦄) =0.7, nu (⦃2⦄) =0.6, nu (⦃1,2⦄) =1"]);
    assert!(low.contains("凹:"), "{low}");
    let sum = notes(&["nu (⦃1⦄) =0.7, nu (⦃2⦄) =0.3, nu (⦃1,2⦄) =1"]);
    assert!(sum.contains("測度: "), "{sum}");
    // 0.1 + 0.2 = 0.3（丸めても、分数で比べる）
    let sum = notes(&["nu (⦃1⦄) =0.1, nu (⦃2⦄) =0.2, nu (⦃1,2⦄) =0.3"]);
    assert!(sum.contains("測度: "), "{sum}");
}

#[test]
fn a_set_function_that_falls_is_refused() {
    let error = |rows: &[&str]| Sheet::new(rows).error(rows.len() - 1);
    // λ(2 − λ): 長さ 1 を超えると下がる
    let e = error(&["nu (A)= {lambda} (A)(2- {lambda} (A))"]);
    assert!(e.contains("増えるだけの集合関数ではありません") && e.contains("⊆"), "{e}");
    // 全体を [0, 1] と書けば、増えるだけ
    assert!(kind(&["nu (A)= {lambda} (A)(2- {lambda} (A)), A⊆[0,1]"]).contains("増えるだけ"));
    assert!(kind(&["nu (A)= {lambda} (A)(2- {lambda} (A)) (A⊆[0,1])"]).contains("増えるだけ"));
    assert!(error(&["nu (A)= {lambda} (A)(2- {lambda} (A)), A⊆[0,3]"]).contains("⊆"));
    assert!(error(&["nu (A)= {lambda} (A)e^(-{lambda} (A))"]).contains("⊆"));
    // 確率なら 1 まで
    assert!(kind(&["P=@restrict({lambda},[0,1])", "nu (A)=1-(1-P(A))^(2)"]).contains("増えるだけ"));
    // ν(∅) ≠ 0
    assert!(error(&["nu (A)= {lambda} (A)+1"]).contains("ν(∅) = 1"));
    assert!(error(&["nu (∅)=0.1, nu (⦃1⦄) =0.3, nu (⦃2⦄) =0.4, nu (⦃1,2⦄) =1"]).contains("ν(∅) = 0.1"));
    // 表の、減る組
    let e = error(&["nu (⦃1⦄) =0.5, nu (⦃2⦄) =0.4, nu (⦃1,2⦄) =0.45"]);
    assert!(e.contains("{1} ⊆ {1, 2} なのに、ν({1}) = 0.5 > ν({1, 2}) = 0.45"), "{e}");
    // 個数は整数だけ: n² − n は 0, 0, 2, 6 で減らない。n² − 2n は 0, −1
    // |A| は区間なら長さなので、全体を有限集合と書いたときだけ
    assert!(error(&["nu (A)= abs(A)^(2)-abs(A)"]).contains("[0, 0.25]"));
    assert!(kind(&["nu (A)= abs(A)^(2)-abs(A), A⊆⦃1,2,3⦄"]).contains("増えるだけ"));
    assert!(kind(&["X∼N(0,1)", "nu (A)=P_(X)(A)^(2)"]).contains("増えるだけ"));
    assert!(error(&["nu (A)= {count} (A)^(2)-2{count} (A)"]).contains("⊆"));
    assert!(kind(&["nu (A)= {count} (A)^(2)-{count} (A)"]).contains("増えるだけ"));
    // 測度の名前でない、|A| の式の定義は、今までどおり使える（積分には使えないと言う）
    assert!(notes(&["d(A)=2abs(A)+1"]).contains("には使えません"));
    near(&["d(A)=2abs(A)+1", "d(⦃1,2⦄)"], 5.0);
    refused(&["d(A)=2abs(A)+1", "(C) @lebint(⦃1,2⦄; {dx}; d)(x)"], "増えるだけの集合関数ではない");
    // 使う所でも断る
    refused(&["nu (A)= {lambda} (A)(2- {lambda} (A))", "(C) @lebint([0,3]; nu)(x)"], "増えるだけの集合関数ではない");
    refused(&["nu (⦃1⦄) =0.5, nu (⦃2⦄) =0.4, nu (⦃1,2⦄) =0.45", "(C) @lebint(⦃1,2⦄; nu)(x)"], "増えるだけの集合関数ではない");
}

// ---- 2. ショケ積分 ----

/// 定義どおりの行（正の部分と負の部分）
fn by_definition(set: &str, f: &str, whole: &str) -> String {
    format!("@int(t,0,∞)(nu (⦃x∣(x∈{set})∧({f}>=t)⦄)) + @int(t,-∞,0)((nu (⦃x∣(x∈{set})∧({f}>=t)⦄) - nu ({whole})))")
}

/// 短い書き方と、定義どおりの行が、どちらも手計算の値になる
fn choquet(defs: &[&str], set: &str, f: &str, want: f64) {
    let short = format!("(C) @lebint({set}; nu)({f})");
    let long = by_definition(set, f, set);
    for last in [short, long] {
        let rows: Vec<&str> = defs.iter().copied().chain([last.as_str()]).collect();
        near(&rows, want);
    }
}

#[test]
fn choquet_on_an_interval() {
    let square = "nu (A)= {lambda} (A)^(2)";
    let root = "nu (A)= sqrt({lambda} (A))";
    // {x ≥ t} の長さは 1 − t
    choquet(&[square], "[0,1]", "x", 1.0 / 3.0);
    choquet(&[root], "[0,1]", "x", 2.0 / 3.0);
    // x² ≥ t は x ≥ √t: ∫(1 − √t)² = 1 − 4/3 + 1/2
    choquet(&[square], "[0,1]", "x^(2)", 1.0 / 6.0);
    // 全体が [0, 2]: ∫₀²(2 − t)² = 8/3
    choquet(&[square], "[0,2]", "x", 8.0 / 3.0);
    // 山形 x(1 − x): 長さ √(1 − 4t)、2 乗して 1 − 4t、∫₀^{1/4} = 1/8
    choquet(&[square], "[0,1]", "x(1-x)", 0.125);
    // 下がる関数でも、同じ大きさの層なら同じ値
    choquet(&[square], "[0,1]", "(1-x)", 1.0 / 3.0);
    // 定数は ν(X) 倍
    choquet(&[square], "[0,3]", "2", 18.0);
    // 端が底上げされた関数: 1 + x は ν(X) + ∫x
    choquet(&[root], "[0,1]", "(1+x)", 5.0 / 3.0);
    // 負の所: x − 1（[0,2]）: ∫₀¹(1 − t)² + ∫_{−1}⁰((1 − t)² − 4) = 1/3 + 7/3 − 4
    choquet(&[square], "[0,2]", "(x-1)", 1.0 / 3.0 + 7.0 / 3.0 - 4.0);
    // いつも負: −1 − x（[0,1]）: −ν(X) − ∫(1 − (1 − s)²)
    choquet(&[square], "[0,1]", "(-1-x)", -1.0 - (1.0 - 1.0 / 3.0));
    // 開いた区間・2 つの区間（(2 − t)²・1・(3 − t)² を順に）
    choquet(&[square], "(0,1)", "x", 1.0 / 3.0);
    choquet(&[square], "([0,1]∪[2,3])", "x", 7.0 / 3.0 + 1.0 + 1.0 / 3.0);
}

#[test]
fn choquet_on_a_finite_set() {
    // f(1) = 1, f(2) = 4, f(3) = 9: 1·9 + 3·4 + 5·1
    let count = "nu (A)= abs(A)^(2)";
    choquet(&[count, "f(x)=x^(2)"], "⦃1,2,3⦄", "f(x)", 26.0);
    choquet(&["nu (A)= {count} (A)^(2)"], "⦃1,2,3⦄", "x", 9.0 + 4.0 + 1.0);
    // 値の同じ点・負の値: −1·9（下駄）+ 1·4（0 まで）+ 2·4
    choquet(&[count], "⦃-1,1,2⦄", "x", -9.0 + 4.0 + 4.0 + 1.0);
    // 表: min·ν(X) + 差·ν({2})
    choquet(&[TABLE], "⦃1,2⦄", "x", 1.0 + 0.4);
    choquet(&[TABLE], "⦃1,2⦄", "(3-x)", 1.0 + 0.3);
    choquet(&[TABLE], "⦃1,2⦄", "x^(3)", 1.0 + 7.0 * 0.4);
    choquet(&[TABLE], "⦃1,2⦄", "(x-3)", -2.0 + 0.4);
    // 上下の端で書いた ∫ x dN（N を積む文字と読まない）: [1, 2] の長さの 2 乗で 1 + 1/3
    near(&["N (A)= abs(A)^(2)", "(C) @int(N,1,2)(x)"], 4.0 / 3.0);
    near(&["N (A)= abs(A)^(2)", " @int(N,1,2)(x)"], 4.0 / 3.0);
    near(&["P=2{lambda}+{delta}_1", " @int(P,0,1)(x)"], 2.0);
    // 範囲を書かなければ、表の全体の集合
    near(&[TABLE, "(C) @lebint(ℝ; nu)(x)"], 1.4);
    near(&[TABLE, "f(x)=x^(3)", "(C) @lebint(ℝ; nu)(f)"], 3.8);
    near(&[TABLE, "X=⦃1,2⦄", "(C) @lebint(X; nu)(x)"], 1.4);
    // 関数の名前だけの層 {f ≥ t} は、表の全体の中で: 1 + 3·0.4
    near(&[TABLE, "f(x)=x^(2)", "@int(t,0,∞)(nu (⦃f>=t⦄))"], 2.2);
    near(&[TABLE, "f(x)=x^(2)", "@sup(t∈[0,∞)) min (t,nu (⦃f>=t⦄) )"], 1.0);
    near(&[TABLE, "f(x)=x^(2)", "(S) @lebint(ℝ; nu)(f)"], 1.0);
    near(&[TABLE, "(C) @lebint(⦃1,2⦄; nu; x)(x)"], 1.4);
}

#[test]
fn choquet_with_exact_values() {
    // 定義どおりの行も、切れ目ごとに分けて厳密に
    is(&["nu (A)= {lambda} (A)^(2)", "@int(t,0,∞)(nu (⦃x∣(x∈[0,1])∧(x>=t)⦄))"], 1.0 / 3.0, r"\frac{1}{3}");
    is(&["nu (A)= abs(A)^(2)", "f(x)=x^(2)", "@int(t,0,∞)(nu (⦃x∣(x∈⦃1,2,3⦄)∧(f(x)>=t)⦄))"], 26.0, "26");
    // 途中の高さまで: 順序の入れ替え（足し算の成り立つ測度だけの公式）は使えない。∫₀^{1/2}(1 − t)² = 7/24
    is(&["nu (A)= {lambda} (A)^(2)", "@int(t,0,1/2)(nu (⦃x∣(x∈[0,1])∧(x>=t)⦄))"], 7.0 / 24.0, r"\frac{7}{24}");
    is(&["nu (A)= {lambda} (A)^(2)", "(C) @lebint([0,1]; nu)(x)"], 1.0 / 3.0, r"\frac{1}{3}");
    is(&["nu (A)= sqrt({lambda} (A))", "(C) @lebint([0,1]; nu)(x)"], 2.0 / 3.0, r"\frac{2}{3}");
    is(&["nu (A)= {lambda} (A)^(2)", "(C) @lebint([0,1]; nu)(x(1-x))"], 0.125, r"\frac{1}{8}");
    is(&["nu (A)= abs(A)^(2)", "f(x)=x^(2)", "(C) @lebint(⦃1,2,3⦄; nu)(f)"], 26.0, "26");
    // √2 の段: 個数の 2 乗で、√2·4 + (√3 − √2)·1
    is(&["nu (A)= abs(A)^(2)", "(C) @lebint(⦃2,3⦄; nu)(sqrt(x))"], 3.0 * 2f64.sqrt() + 3f64.sqrt(), r"3\sqrt{2}+\sqrt{3}");
}

#[test]
fn definition_rows_that_were_silently_zero() {
    let f = "f(x)=x^(2)";
    near(&[f, "@int(t,0,∞)(abs(⦃x∣(x∈⦃1,2,3⦄)∧(f(x)>=t)⦄))"], 14.0);
    near(&[f, "@int(t,0,∞)(abs(⦃x∣(x∈⦃1,2,3⦄)∧(f(x)>=t)⦄)^(2))"], 26.0);
    near(&["@int(t,0,∞)({count} (⦃x∣(x∈⦃1,2⦄)∧(x>=t)⦄)^(3))"], 9.0);
    near(&["@int(t,0,∞)(abs(⦃x∣(x∈[0,2])∧(x>=t)⦄))"], 2.0);
    near(&["mu (A)= {lambda} (A)", "@int(t,0,∞)(mu (⦃x∣(x∈[0,2])∧(x^(2)>=t)⦄))"], 8.0 / 3.0);
    // 番号の全体を絞る個数は、0 個と数えない: 引数を入れれば数え、並べられない層は断る
    near(&["g(m)=abs(⦃k∣(k∈ℤ)∧(k^(2)<=m)⦄)", "g(4)"], 5.0);
    near(&["@sum(m,1,4) abs(⦃k∣(k∈ℕ)∧(k<=m)⦄)"], 10.0);
    // √ のある有限集合を条件で絞ると、3 だけが残る
    near(&["nu (A)= abs(A)^(2)", "(C) @lebint(⦃x∣(x∈⦃sqrt(2),3⦄)∧(x>2)⦄; nu)(x)"], 3.0);
    near(&["N(t)=abs(⦃k∣(k∈ℤ)∧(k^(2)<=t)⦄)", "N(4)"], 5.0);
    // 高さごとに数え直して積む: 0 + 1 + 2。跳びが目標の細かさに届かなければ、0 と言わずに断る
    near(&["@int(t,0,3)(abs(⦃k∣(k∈ℕ)∧(k<=t)⦄))"], 3.0);
    refused(&["@int(t,0,3)(abs(⦃k∣(k∈ℤ)∧(k^(2)<=t)⦄))"], "実数の値になりません");
    refused(&["abs(⦃k∣(k∈ℕ)∧(k<=t)⦄)"], "個数を決められません");
    // 曲線 y = ν({f ≥ x}) は段になる
    let s = Sheet::new(&["nu (A)= abs(A)^(2)", "y=nu (⦃u∣(u∈⦃1,2,3⦄)∧(u>=x)⦄)"]);
    assert_eq!(s.graph(1, &[0.5, 1.0, 1.5, 2.5, 3.0, 3.5]), [9.0, 9.0, 4.0, 1.0, 1.0, 0.0]);
    let s = Sheet::new(&[TABLE, "y=nu (⦃u∣(u∈⦃1,2⦄)∧(u>=x)⦄)"]);
    assert_eq!(s.graph(1, &[0.5, 1.5, 2.5]), [1.0, 0.4, 0.0]);
}

#[test]
fn the_plain_sign_says_how_it_was_read() {
    let rows = ["nu (A)= {lambda} (A)^(2)", " @lebint([0,1]; nu)(x)"];
    near(&rows, 1.0 / 3.0);
    let k = kind(&rows);
    assert!(k.contains("ショケ積分として読みました") && !k.contains("長さで測りました"), "{k}");
    // 測度の行は、今までどおり
    near(&["nu=2{lambda}+{delta}_0", " @lebint([0,1]; nu)(x+1)"], 4.0);
    near(&["nu (A)=2{lambda} (A)", " @lebint([0,1]; nu)(x)"], 1.0);
    assert!(!kind(&["nu (A)=2{lambda} (A)", " @lebint([0,1]; nu)(x)"]).contains("ショケ"));
    // ν の行が無いのに (C) と書けば、長さで測らずに断る
    refused(&["(C) @lebint([0,1]; nu)(x)"], "決める行がありません");
    // C・S が数なら、今までどおり積
    near_with(&["mu={lambda}", "(C) @lebint([0,1]; mu)(x)"], &[("C", 4.0)], 2.0);
    near_with(&["mu={lambda}", "(S) @lebint([0,1]; mu)(x)"], &[("S", 6.0)], 3.0);
    // 足し算の成り立たない ν は、測度の計算に使えない
    refused(&["nu (A)= {lambda} (A)^(2)", "@lpnorm(x,2,nu)"], "足し算の成り立たない");
}

// ---- 3. 上限と最小の積分 ----

/// 短い書き方と、定義の sup の行
fn sugeno(defs: &[&str], set: &str, f: &str, want: f64) {
    let short = format!("(S) @lebint({set}; nu)({f})");
    let long = format!("@sup(t∈[0,∞)) min (t,nu (⦃x∣(x∈{set})∧({f}>=t)⦄) )");
    for last in [short, long] {
        let rows: Vec<&str> = defs.iter().copied().chain([last.as_str()]).collect();
        near(&rows, want);
    }
}

#[test]
fn the_largest_square_under_the_layers() {
    // t = 1 − t・t = (1 − t)²・t = 1 − √t（u² + u = 1）
    sugeno(&["nu (A)= {lambda} (A)^(1)"], "[0,1]", "x", 0.5);
    sugeno(&["nu (A)= {lambda} (A)^(2)"], "[0,1]", "x", (3.0 - 5f64.sqrt()) / 2.0);
    sugeno(&["nu (A)= sqrt({lambda} (A))"], "[0,1]", "x", (5f64.sqrt() - 1.0) / 2.0);
    is(&["nu (A)= {lambda} (A)^(2)", "(S) @lebint([0,1]; nu)(x)"], (3.0 - 5f64.sqrt()) / 2.0, r"\frac{3-\sqrt{5}}{2}");
    // 有限集合: max min(値, ν)
    sugeno(&["nu (⦃1⦄) =0.3, nu (⦃2⦄) =0.6, nu (⦃1,2⦄) =1"], "⦃1,2⦄", "x/2", 0.6);
    sugeno(&["nu (⦃1⦄) =0.3, nu (⦃2⦄) =0.4, nu (⦃1,2⦄) =1"], "⦃1,2⦄", "x/2", 0.5);
    sugeno(&["nu (A)= abs(A)^(2)"], "⦃1,2,3⦄", "x", 2.0);
    // 定数 c は min(c, ν(X))
    sugeno(&["nu (A)= {lambda} (A)^(2)"], "[0,2]", "3", 3.0);
    sugeno(&["nu (A)= {lambda} (A)^(2)"], "[0,1]", "3", 1.0);
    refused(&["nu (A)= {lambda} (A)^(2)", "(S) @lebint([0,2]; nu)(x-1)"], "0 以上の関数だけ");
}

// ---- 4. 測度との関係・足し算 ----

#[test]
fn a_measure_gives_the_usual_integral() {
    let rows = ["mu={lambda}", "(C) @lebint([0,2]; mu)(x^(2))"];
    near(&rows, 8.0 / 3.0);
    assert!(kind(&rows).contains("普通の積分"), "{}", kind(&rows));
    near(&["mu=2{lambda}+3{delta}_1", "(C) @lebint([0,1]; mu)(x^(2))"], 11.0 / 3.0);
    holds(&["mu={lambda}+{delta}_1", "(C) @lebint([0,2]; mu)(x) = @lebint([0,2]; mu)(x)"], true);
    holds(&["mu={lambda}+{delta}_1", "(C) @lebint([0,2]; mu)(x) = @lebint([0,2]; mu)(x)+1"], false);
    let sum = ["nu (⦃1⦄) =0.7, nu (⦃2⦄) =0.3, nu (⦃1,2⦄) =1", "(C) @lebint(⦃1,2⦄; nu)(x)"];
    near(&sum, 1.3);
    assert!(kind(&sum).contains("足し算が成り立つ"), "{}", kind(&sum));
    let bent = [TABLE, "(C) @lebint(⦃1,2⦄; nu)(x)"];
    assert!(kind(&bent).contains("普通の積分とは違う量"), "{}", kind(&bent));
}

#[test]
fn sums_of_functions() {
    let sum = |defs: &[&str], set: &str, rel: &str| -> String {
        let last = format!("(C) @lebint({set}; nu)((f+g)) {rel}(C) @lebint({set}; nu)(f) +(C) @lebint({set}; nu)(g)");
        let rows: Vec<&str> = defs.iter().copied().chain([last.as_str()]).collect();
        notes(&rows)
    };
    let yes = |k: &str| assert!(k.starts_with("成り立つ（真）"), "{k}");
    let no = |k: &str| assert!(k.starts_with("成り立たない（偽）"), "{k}");
    // 逆の順に並ぶ f・g: 左 3·1 = 3、右 1.4 + 1.3
    let k = sum(&[TABLE, "f(x)=x", "g(x)=3-x"], "⦃1,2⦄", "=");
    no(&k);
    assert!(k.contains("x = 1 と x = 2 で大小が逆"), "{k}");
    // 同じ順なら足せる
    let k = sum(&[TABLE, "f(x)=x", "g(x)=x^(2)"], "⦃1,2⦄", "=");
    yes(&k);
    assert!(k.contains("同じ順に並ぶ"), "{k}");
    // 凸なら ≥
    let k = sum(&[TABLE, "f(x)=x", "g(x)=3-x"], "⦃1,2⦄", ">=");
    yes(&k);
    assert!(k.contains("凸（"), "{k}");
    let low = "nu (⦃1⦄) =0.7, nu (⦃2⦄) =0.6, nu (⦃1,2⦄) =1";
    no(&sum(&[low, "f(x)=x", "g(x)=3-x"], "⦃1,2⦄", ">="));
    let k = sum(&[low, "f(x)=x", "g(x)=3-x"], "⦃1,2⦄", "<=");
    yes(&k);
    assert!(k.contains("凹（"), "{k}");
    // 区間: λ² で x と 1 − x は 1 と 2/3、x と x² は足せる
    let square = "nu (A)= {lambda} (A)^(2)";
    no(&sum(&[square, "f(x)=x", "g(x)=1-x"], "[0,1]", "="));
    let k = sum(&[square, "f(x)=x", "g(x)=x^(2)"], "[0,1]", "=");
    yes(&k);
    assert!(k.contains("同じ順に並ぶ"), "{k}");
}

// ---- 5. 絵 ----

#[test]
fn the_picture_puts_the_layers_side_by_side() {
    let s = Sheet::new(&["nu (A)= sqrt({lambda} (A))", "(C) @lebint([0,1]; nu)(x)"]).over(1);
    let names: Vec<&str> = s.fills.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(names, ["横に切った層", "ν の帯", "長さの帯"]);
    let f = s.frames.as_ref().unwrap();
    assert_eq!((f.times.len(), f.tracks.len(), f.at), (12, 3, 11));
    assert!(f.tracks.iter().all(|t| t.part == Part::Shown));
    // 帯の面積の合計は、値に近い（12 枚の真ん中の高さで）
    let last = |k: usize| *s.graphs[0].series[k].ys.last().unwrap();
    assert!((last(0) - 2.0 / 3.0).abs() < 1e-3 && (last(1) - 0.5).abs() < 1e-9, "{} {}", last(0), last(1));
    assert_eq!(s.handles.len(), 1);
    // 切る高さを動かす
    let s = Sheet::new(&["nu (A)= sqrt({lambda} (A))", "(C) @lebint([0,1]; nu)(x)"]).set("capcut", 0.75).set("caplayers", 5).over(1);
    assert_eq!(s.frames.as_ref().unwrap().times.len(), 5);
    assert!(s.notes.join("").contains("t = 0.75 で切ると、ν({f ≥ t}) = 0.5"), "{:?}", s.notes);
    // ν の形を変えるスライダーを動かしても、普通の測度の帯と、帯の始まりの場所は動かない
    let place = |p: f64| {
        let s = Sheet::new(&["nu (A)= {lambda} (A)^(p)", "(C) @lebint([0,1]; nu)(x)"]).param("p", p).over(1);
        let left = |k: usize| view::points(&s.fills[k]).iter().map(|q| q[0]).fold(f64::INFINITY, f64::min);
        (s.fills[0].points.clone(), s.fills[2].points.clone(), left(1))
    };
    assert_eq!(place(0.3), place(2.5));
    // 有限集合は、値の所で切る
    let s = Sheet::new(&[TABLE, "(C) @lebint(⦃1,2⦄; nu)(x)"]).over(1);
    assert_eq!(s.frames.as_ref().unwrap().times.len(), 2);
    assert!((s.graphs[0].series[0].ys[1] - 1.4).abs() < 1e-12 && (s.graphs[0].series[1].ys[1] - 1.1).abs() < 1e-12);
    // 上限と最小は、正方形
    let s = Sheet::new(&["nu (A)= {lambda} (A)^(2)", "(S) @lebint([0,1]; nu)(x)"]).over(1);
    assert!(s.lines.iter().any(|l| l.name == "入る正方形"));
}

/// 上の端が文字のショケ積分（文書 41 の CG9）: F(a) = (C)∫_[0,a] f dν。答えは、端をスライダーにした今までの層の計算と同じ
#[test]
fn an_end_that_is_a_letter() {
    let nu = "nu (A)= {lambda} (A)^(2)";
    // ∫_0^a (a−t)² dt = a³/3
    is(&[nu, "F(a)=(C) @lebint([0,a]; nu)(x)", "F(3)"], 9.0, "9");
    let both = |nu: &str, f: &str, from: &str, a: f64| {
        let whole = value(&[nu, &format!("(C) @lebint([{from},a]; nu)({f})")], &[("a", a)]).0.unwrap();
        near(&[nu, &format!("F(b)=(C) @lebint([{from},b]; nu)({f})"), &format!("F({a})")], whole);
    };
    // 上がるだけ・下がるだけ・負の値・0 でない下の端・ほかの集合関数
    both(nu, "x^(2)", "0", 2.0);
    both(nu, "e^(-x)", "0", 1.5);
    both(nu, "x-1", "0", 3.0);
    both(nu, "x", "1", 2.5);
    both("nu (A)= sqrt( {lambda} (A))", "x", "0", 2.0);
    // 上がったり下がったりする f・上限と最小の積分は、理由を言って断る
    refused(&[nu, "F(a)=(C) @lebint([0,a]; nu)((x-1)^(2))", "F(3)"], "上がるだけか下がるだけ");
    refused(&[nu, "F(a)=(S) @lebint([0,a]; nu)(x)", "F(3)"], "まだ式にできません");
}
