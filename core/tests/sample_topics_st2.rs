//! 文書 23（`docs/plan-sample-topics.md`）の ST2（行の種類の見分け）の確かめ。式は latex.ts が変えた後の、計算エンジンの文字で書く。

use graph_core::equation::{compile_with, Space};
use graph_core::eval::Params;
use graph_core::expand::{install, kind_label, Defs};
use graph_core::plot;

struct Out {
    kind: String,
    verts: usize,
    tris: usize,
}

/// 2D 表示で描いた結果（表示範囲 ±d）。defs はシートの全部の行（画面と同じく、描く行も入れる）
fn drawn(src: &str, defs: &str, d: f64) -> Out {
    graph_core::definitions(defs);
    let m = plot(src, &[-d, d, -d, d, -d, d], 64, 48, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0)
        .unwrap_or_else(|_| panic!("{src} が描けない"));
    graph_core::definitions("");
    let verts = m.positions().chunks_exact(3).filter(|p| p[0].is_finite()).count();
    Out { kind: m.kind(), verts, tris: m.indices().len() / 3 }
}

/// 計算エンジンだけで読んだ種類の文（誤りなら Err）
fn kind(src: &str) -> Result<String, String> {
    let params = Params::new();
    let _d = install(Defs::parse("", &params));
    compile_with(src, &params, &Space::standard()).map(|p| kind_label().unwrap_or_else(|| p.kind_label()))
}

/// ST2・D9: 場合分けの定義の行は、条件に =・≠・≤ があっても定義の行（y = f(x) の曲線）。
/// 前は条件の ≠ を行の論理式と読み、`f(x) = …` を恒等式として平面の全部を塗っていた（115,200 三角形）
#[test]
fn cases_definition_rows_with_equal_and_not_equal() {
    for def in [
        "f(x)= @cases(x^(2), x≠0; 1, x=0)",
        "f(x)= @cases(e^(-((1)/(x^(2)))), x≠0; 0, x=0)",
        "f(x)= @cases(x^(2), x<=0; 1, x>0)",
        "f(x)= @cases(1, x=0; 0)",
        "f(x)= @cases(x, x≠1, x≠-1; 0)",
    ] {
        let o = drawn(def, &format!("{def}\ny=f(x)"), 2.0);
        assert_eq!(o.kind, "f の定義（y = f(x)）", "{def}");
        assert_eq!(o.tris, 0, "{def}: 平面を塗らない");
        assert!(o.verts >= 400, "{def}: 曲線の点 {}", o.verts);
        // 同じシートの y = f(x) は前から正しい
        let y = drawn("y=f(x)", &format!("{def}\ny=f(x)"), 2.0);
        assert_eq!(y.kind, "y = f(x)", "{def}");
        assert!(y.verts >= 400, "{def}: y = f(x) の点 {}", y.verts);
    }
    // 条件が ≥・< だけの場合分け（前から定義の行）は同じ
    let def = "f(x)= @cases(x^(2), x>=0; 0, x<0)";
    let o = drawn(def, def, 2.0);
    assert_eq!((o.kind.as_str(), o.tris), ("f の定義（y = f(x)）", 0));
    // 集合の名前の所属を条件にした定義（ST1 の指示関数の書き換え先と同じ形）も、定義の行
    let defs = "A=⦃x ∣ 0<=x<1⦄\ng(x)= @cases(1, x∈A; 0)";
    let o = drawn("g(x)= @cases(1, x∈A; 0)", defs, 2.0);
    assert_eq!((o.kind.as_str(), o.tris), ("g の定義（y = g(x)）", 0), "{defs}");
    assert!(o.verts > 0);
}

/// ST2: 場合分けの定義の行の後のテイラー多項式（なめらかで平らな関数 e^{-1/x²}）。T₄ = 0、6 次は「5 次までなら」（今と同じ）
#[test]
fn flat_function_taylor_rows() {
    let def = "f(x)= @cases(e^(-((1)/(x^(2)))), x≠0; 0, x=0)";
    let t4 = drawn("y= @taylor (f,x,0,4)", &format!("{def}\ny= @taylor (f,x,0,4)"), 1.5);
    assert!(t4.kind.contains("T₄(x) = 0"), "{}", t4.kind);
    // 誤りは計算エンジンの文で見る（plot の誤りは WASM の外では読めない）
    let params = Params::new();
    let _d = install(Defs::parse(def, &params));
    let e = compile_with("y= @taylor (f,x,0,6)", &params, &Space::standard()).err().expect("6 次は誤り");
    assert!(e.contains("5 次までなら作れます"), "{e}");
}

/// ST2: 場合分けを使うほかの行は今までどおり（場合分けの陽関数・場合分けの条件の ≠ を使う式の行・場合分け = 0 の陰関数）
#[test]
fn other_cases_rows_unchanged() {
    let o = drawn("y=@cases(x^(2), x≠0; 1, x=0)", "", 2.0);
    assert_eq!(o.kind, "y = f(x)");
    assert!(o.verts >= 400);
    // 場合分け = 0（文書 22 の後回しの 1 つ。x = 0 の線を描かないのは、両辺の差が符号を変えない別の原因。ST2 では直さない）
    let o = drawn("@cases(e^(-1/x^(2)), x≠0; 0, x=0) =0", "", 2.0);
    assert_eq!(o.kind, "陰関数の曲線");
}

/// ST2・D20: パラメータも座標も使わない不等式は、計算エンジンでは主張の行（画面はスライダーの値の条件にしない。App.svelte の isCondition）
#[test]
fn constant_inequalities_are_claims() {
    for src in [
        "((1)/(3))<=((1)/(2))",
        "@int(x,0,1)(x^(2)) <=1",
        "@int(x,0,1)(x^(2)) <=( @int(x,0,1)(x^(4)) )^(((1)/(2)))",
        // ヘルダーの不等式を数で書いた行: 両辺が 1/3 で等しい（等号と同じ丸めの誤差を許して ≤ は真）
        "@int(x,0,1)(x*x) <=( @int(x,0,1)(x^(2)) )^(((1)/(2)))( @int(x,0,1)(x^(2)) )^(((1)/(2)))",
    ] {
        let k = kind(src).unwrap_or_else(|e| panic!("{src}: {e}"));
        assert!(k.starts_with("成り立つ（真）"), "{src}: {k}");
    }
    let k = kind("((1)/(2))<=((1)/(3))").unwrap();
    assert!(k.starts_with("成り立たない（偽）"), "{k}");
    assert!(k.contains("左 0.5、右 0.3333…"), "{k}");
}
