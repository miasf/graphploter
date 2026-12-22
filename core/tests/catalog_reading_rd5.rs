//! 文書 21（`docs/plan-catalog-reading.md`）の RD5: 数・並び・集合の書き方の意味。
//!
//! 式は `latex.ts` が変えた後の計算エンジンの文字で書く（`web/src/lib/latexCatalogRd5.test.ts` が変換を固定している）。
//! 値の正解は分数・整数（Wolfram で確かめるまでもない形）: $0.\dot3 = \frac13$・$0.\dot14\dot2 = \frac{142}{999}$・$2\frac13 = \frac73$・
//! $\{2.7\} = 0.7$・$[2.7] = 2$・$[-2.5] = -3$・$\{-2.5\} = 0.5$。
//! 名前は文書 21 の 2.5 の `catalog_reading.rs` を、ほかのステップと同時に作ってぶつからないよう、ステップの名前を付けて分けた。

use graph_core::eval::Params;
use graph_core::exact::{evaluate, Outcome};
use graph_core::{definitions, expand, plot, MeshResult};

fn value(src: &str) -> f64 {
    let _d = expand::install(expand::Defs::parse("", &Params::new()));
    graph_core::equation::eval_constant(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

/// 厳密値の答えの LaTeX（「=」で見つかったときだけ）
fn latex(src: &str) -> String {
    let params = Params::new();
    let _d = expand::install(expand::Defs::parse("", &params));
    let r = evaluate(src, &params);
    match r.outcome {
        Outcome::Found(_) => r.latex,
        other => panic!("{src}: {other:?}"),
    }
}

fn kind(src: &str) -> Result<String, String> {
    let _d = expand::install(expand::Defs::parse("", &Params::new()));
    graph_core::equation::compile_with(src, &Params::new(), &graph_core::equation::Space::standard()).map(|p| p.kind_label())
}

/// 3 次元・既定に近い範囲で描く（`ellipsis.rs` と同じ入口）
fn run(src: &str) -> MeshResult {
    graph_core::mesh::set_fixed_timing(true);
    definitions("");
    plot(
        src,
        &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0],
        40,
        24,
        "t",
        &[0.0, 5.0],
        "",
        &[],
        "",
        3,
        &[0, 1, 2],
        &[0.0; 3],
        &[f64::NAN; 6],
        "",
        &[],
        16,
        &[0.0; 10],
        &[0.0; 5],
        0.0,
        0,
        false,
        false,
        1,
        false,
        0,
    )
    .unwrap_or_else(|_| panic!("{src} が描けない"))
}

/// 2 つの行の図（頂点と三角形）がビットまで同じ
fn same_mesh(a: &str, b: &str) {
    let (ma, mb) = (run(a), run(b));
    let bits = |m: &MeshResult| m.positions().iter().map(|v| v.to_bits()).collect::<Vec<_>>();
    assert_eq!(bits(&ma), bits(&mb), "{a} と {b} の頂点");
    assert_eq!(ma.indices(), mb.indices(), "{a} と {b} の三角形");
}

// ---------------------------------------------------------------- 循環小数の点（EL7 の上線と同じ文）

#[test]
fn rd5_repeating_dots() {
    // 0.\dot{3} と 0.\dot{1}4\dot{2} は latex.ts が 0. conj(3)・0. conj(142) にする
    assert_eq!(value("0. conj(3)").to_bits(), (1.0f64 / 3.0).to_bits());
    assert_eq!(value("0. conj(142)").to_bits(), (142.0f64 / 999.0).to_bits());
    assert_eq!(latex("0. conj(3)"), r"\frac{1}{3}");
    assert_eq!(latex("0. conj(142)"), r"\frac{142}{999}");
}

// ---------------------------------------------------------------- D6: 帯分数・小数部分・ガウス記号

#[test]
fn rd5_mixed_number() {
    assert_eq!(value("@mixed(2,1,3)").to_bits(), (7.0f64 / 3.0).to_bits());
    assert_eq!(value("@mixed(3,1,2)"), 3.5);
    assert_eq!(value("@mixed(1,2,2)"), 2.0);
    assert_eq!(latex("@mixed(2,1,3)"), r"\frac{7}{3}");
    // 7/3 と同じ値・同じ厳密値
    assert_eq!(value("@mixed(2,1,3)").to_bits(), value("7/3").to_bits());
    assert!(kind("@mixed(2,1,0)").is_err());
}

#[test]
fn rd5_fractional_part_and_gauss() {
    assert!((value("@fracpart(2.7)") - 0.7).abs() <= 1e-15);
    assert_eq!(value("@gauss(2.7)"), 2.0);
    assert_eq!(value("@gauss(-2.5)"), -3.0);
    assert_eq!(value("@fracpart(-2.5)"), 0.5);
    // 書き直した明示の形と同じ図
    same_mesh("z= @gauss(x)", "z=floor(x)");
    same_mesh("z= @fracpart(x)", "z=x-floor(x)");
}

/// 読み方の行（2.3）
#[test]
fn rd5_reading_lines() {
    assert_eq!(run("z= @gauss(x)").ellipsis_reading(), r"\left[x\right]\ \text{をガウス記号}\ \lfloor x\rfloor\ \text{と読みました}");
    assert_eq!(run("z= @fracpart(x)").ellipsis_reading(), r"\{x\}\ \text{を小数部分}\ x-\lfloor x\rfloor\ \text{と読みました}");
    assert_eq!(run("z= @mixed(2,1,3) x").ellipsis_reading(), r"2\frac{1}{3}\ \text{を帯分数}\ \frac{7}{3}\ \text{と読みました}");
    assert_eq!(run("z=floor(x)").ellipsis_reading(), "");
}

// ---------------------------------------------------------------- 点の並び

#[test]
fn rd5_point_lists() {
    assert_eq!(kind("[(0,0,0),(1,1,1),(2,0.5,-1),(3,-1,0.5)]").unwrap(), "点 × 4");
    assert_eq!(kind("(0,0,0),(1,1,1),(2,0.5,-1),(3,-1,0.5)").unwrap(), "点 × 4");
    assert_eq!(kind("(0,0),(1,1),(2,0)").unwrap(), "点 × 3");
    same_mesh("[(0,0,0),(1,1,1),(2,0.5,-1),(3,-1,0.5)]", "(0,0,0),(1,1,1),(2,0.5,-1),(3,-1,0.5)");
    // 1 点の並びは、組 1 つの点と同じ図
    same_mesh("[(1,2,0)]", "(1,2,0)");
    // 成分の数がそろわない並びは誤り。媒介変数を使う組は今の道（媒介変数表示は 1 行だけ）
    assert!(kind("[(0,0),(1,1,1)]").is_err());
    assert_eq!(kind("(cos t, sin t),(t,0)").unwrap_err(), "媒介変数表示は 1 行だけにしてください");
    // 組の中のリスト（成分ごとの直積）は今のまま
    assert_eq!(kind("([1,2],0,0)").unwrap(), "点 × 2");
}

// ---------------------------------------------------------------- 区間の直積・⋃⋂ の区間

#[test]
fn rd5_interval_products() {
    // [-1,1]×[0,2]×[-0.5,1.5] は latex.ts が点の集合にする。不等式の連立と同じ図
    same_mesh("⦃(x,y,z)∣(x,y,z)∈[-1,1]×[0,2]×[-0.5,1.5]⦄", "-1<=x<=1∧0<=y<=2∧-0.5<=z<=1.5");
    assert_eq!(run("Q=⦃(x,y,z)∣(x,y,z)∈[-1,1]×[0,2]×[-0.5,1.5]⦄").kind(), "Q の定義");
}

#[test]
fn rd5_big_union_of_intervals() {
    // \mathcal{C}_2 = ⋂ ⋃ [a, b] の定義の行は誤りにしない（名前 {cal_C}_2 は C_1 と同じく cal_C2）
    let k = run("{cal_C}_2=⦃x∣@bigcap(n; 1<=n<=2) @bigcup(k; 0<=k<=3^(n-1)-1) (((3k)/(3^(n)))<=x<=((3k+1)/(3^(n))))⦄").kind();
    assert_eq!(k, "cal_C2 の定義");
    // 名前の無い ⋃_k [k, k+0.5) は数直線の集合の行
    assert!(kind("⦃x∣@bigcup(k; 0<=k<=3) (k<=x<k+0.5)⦄").is_ok());
}

/// 集合の書き方を = で並べた行（937）は、2 つの包含で確かめる主張（文書 26 の SN12。前は誤り「集合どうしの等式は描けません」）。
/// 集合として読めない辺があれば、今までの誤りの文
#[test]
fn rd5_set_equality_message() {
    assert!(kind("⦃x∣x>0⦄ = ⦃x∣x>0⦄ = ⦃x∣x>0⦄").is_ok());
    assert_eq!(graph_core::expand::kind_label().as_deref(), Some("成り立つ（真）"));
    // 右の辺は、1 だけずらした集合（文書 26 の SN18。前は「集合どうしの等式は描けません」の誤り）
    assert!(kind("⦃x∣x>0⦄ = ⦃x∣x>0⦄ + 1").is_ok());
    assert!(graph_core::expand::kind_label().is_some_and(|k| k.starts_with("成り立たない（偽）")));
    let e = kind("⦃x∣x>0⦄ = ⦃x∣x>0⦄ + ⦃x∣").unwrap_err();
    assert!(!e.is_empty());
}
