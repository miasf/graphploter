//! サンプルと新しい題材（文書 23。`docs/plan-sample-topics.md`）で直したアプリの読み取り。
//! 式は latex.ts が変えた後の、計算エンジンの文字で書く（LaTeX → 文は `web/src/lib/latex.test.ts`）。
//!
//! ST1: 指示関数の値（D8）。引数のある `\mathbf{1}_S(x)` を latex.ts が `@indicator(@cases(1, 条件; 0))` にする。
//! 値は場合分けで書いた形（拡張編を試した 3100・3107・3108）と同じで、読み方の行を出す

use graph_core::{definitions, plot, MeshResult};

fn run(src: &str, defs: &str) -> MeshResult {
    graph_core::mesh::set_fixed_timing(true);
    definitions(defs);
    let m = plot(src, &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 40, 24, "t", &[0.0, 5.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, false, 1, false, 0)
        .unwrap_or_else(|_| panic!("{src} が描けない"));
    definitions("");
    m
}

/// 指示関数の文 `a` と場合分けの文 `b` が同じメッシュ（頂点がビットまで同じ・説明が同じ）になること。`a` の読み方の行
fn same(a: &str, b: &str, defs: &str) -> String {
    let ma = run(a, defs);
    let reading = ma.ellipsis_reading();
    let mb = run(b, defs);
    let (pa, pb) = (ma.positions(), mb.positions());
    assert!(!pa.is_empty(), "{a} が空");
    assert_eq!(pa.len(), pb.len(), "{a} と {b} の頂点の数");
    assert!(pa.iter().zip(&pb).all(|(x, y)| x.to_bits() == y.to_bits() || (x.is_nan() && y.is_nan())), "{a} と {b} の頂点");
    assert_eq!(ma.indices(), mb.indices(), "{a} と {b} の線");
    assert_eq!(ma.kind(), mb.kind(), "{a} と {b} の説明");
    reading
}

fn value(src: &str) -> f64 {
    graph_core::equation::eval_constant(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

/// 区間の直書き $y = \mathbf 1_{[0,1)}(x)$（3002・3102）と集合の名前 $\mathbf 1_A(x)$（3101）は、場合分けの 3100 と同じ図。読み方の行が出る
#[test]
fn indicator_graphs_match_cases() {
    let cases = "y= @cases(1, 0<=x<1; 0)";
    let r = same("y= @indicator( @cases(1, 0<=x<1; 0) )", cases, "");
    assert!(r.contains(r"\mathbf{1}_S(x)") && r.contains("入れば"), "{r}");
    let r = same("y= @indicator( @cases(1, x∈A; 0) )", "y= @cases(1, x∈A; 0)", "A= ⦃x∣0<=x<1⦄");
    assert!(r.contains(r"\mathbf{1}_S(x)"), "{r}");
    // 集合の名前でも、区間で書いた場合分けと同じ値（x = −1, 0, 0.5, 1 で 0, 1, 1, 0）
    let defs = "A= ⦃x∣0<=x<1⦄";
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(defs, &Default::default()));
    for (x, want) in [(-1.0, 0.0), (0.0, 1.0), (0.5, 1.0), (1.0, 0.0)] {
        assert_eq!(value(&format!("@indicator( @cases(1, {x}∈A; 0) )")), want, "x = {x}");
    }
    // 場合分けで書いた形には読み方の行を出さない
    assert_eq!(run(cases, "").ellipsis_reading(), "");
}

/// 条件の添字 $y = \mathbf 1_{x > 0}$（引数なし）は x > 0 で 1、それ以外 0
#[test]
fn indicator_condition_subscript() {
    same("y= @indicator( @cases(1, x>0; 0) )", "y= @cases(1, x>0; 0)", "");
    for (x, want) in [(-2.0, 0.0), (0.0, 0.0), (0.5, 1.0), (3.0, 1.0)] {
        assert_eq!(value(&format!("@indicator( @cases(1, {x}>0; 0) )")), want, "x = {x}");
    }
    // 直積の区間（引数 2 つ）: [0, 1) × [0, 2) の中で 1
    for (x, y, want) in [(0.5, 1.5, 1.0), (0.5, 2.0, 0.0), (1.0, 0.0, 0.0), (0.0, 0.0, 1.0)] {
        assert_eq!(value(&format!("@indicator( @cases(1, 0<=({x})<1∧0<=({y})<2; 0) )")), want, "({x}, {y})");
    }
}

/// 積分の中の指示関数: $\int_0^x \mathbf 1_{[1/3, 2/3]}(s)\,ds$ の x = 1 の値が 1/3（3010）、$\int_{-3}^{3}\mathbf 1_{[1,4)}(x^2)\,dx = 2$（3003）、
/// $L^p$ ノルム $\left(\int_0^1 (n^\alpha \mathbf 1_{(0,1/n)}(x))^p dx\right)^{1/p}$ が場合分けの 3107 と同じ値（n = 4・α = 1/2・p = 2 で 1）
#[test]
fn indicator_integrals() {
    let v = value("@int(s,0,1)(@indicator( @cases(1, ((1)/(3))<=s<=((2)/(3)); 0) ))");
    assert!((v - 1.0 / 3.0).abs() < 1e-6, "{v}");
    let v = value("@int(x,-3,3)(@indicator( @cases(1, 1<=x^(2)<4; 0) ))");
    assert!((v - 2.0).abs() < 1e-6, "{v}");
    let a = value("( @int(x,0,1)((4^(0.5) @indicator( @cases(1, 0<x<((1)/(4)); 0) ))^(2)) )^(((1)/(2)))");
    let b = value("( @int(x,0,1)((4^(0.5) @cases(1, 0<x<((1)/(4)); 0))^(2)) )^(((1)/(2)))");
    assert_eq!(a.to_bits(), b.to_bits(), "{a} と {b}");
    assert!((a - 1.0).abs() < 1e-3, "{a}");
    // 累積の関数 y = ∫_0^x 𝟙_{[1/3, 2/3]}(s) ds は、場合分けで書いた 3108 と同じ図
    same(
        "y= @int(s,0,x)(@indicator( @cases(1, ((1)/(3))<=s<=((2)/(3)); 0) ))",
        "y= @int(s,0,x)(@cases(1, ((1)/(3))<=s<=((2)/(3)); 0))",
        "",
    );
}
