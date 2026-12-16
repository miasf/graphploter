//! 方程式の厳密な解（計画 `docs/plan-exact-areas.md` の SC1）の完了の条件の例。表の全体は `exact_cases/equations.tsv`（`exact.rs`）

use graph_core::eval::Params;
use graph_core::exact::{evaluate, Outcome};

fn solve(src: &str) -> String {
    let r = evaluate(src, &Params::new());
    match r.outcome {
        Outcome::Found(_) => r.latex,
        other => format!("{other:?}"),
    }
}

#[test]
fn completion_examples() {
    let cases = [
        ("x^2 = 2", "x=\\pm \\sqrt{2}"),
        ("x^3 - 6x^2 + 11x - 6 = 0", "x=1,\\ 2,\\ 3"),
        ("x^4 - 10x^2 + 1 = 0", "x=\\pm \\left(\\sqrt{3}-\\sqrt{2}\\right),\\ \\pm \\left(\\sqrt{2}+\\sqrt{3}\\right)"),
        ("x^3 - 3x + 1 = 0", "x=-2\\cos\\left(\\frac{\\pi}{9}\\right),\\ 2\\cos\\left(\\frac{4\\pi}{9}\\right),\\ 2\\cos\\left(\\frac{2\\pi}{9}\\right)"),
        ("sqrt(x + 2) = x", "x=2"),
        ("4^x - 3·2^x + 2 = 0", "x=0,\\ 1"),
        ("sin(x) = 1/2", "x=\\frac{\\pi}{6}+2\\pi n,\\ \\frac{5\\pi}{6}+2\\pi n\\quad\\left(n\\in\\mathbb{Z}\\right)"),
        ("x^2 + y^2 = 1, y = x", "\\left(x,y\\right)=\\left(-\\frac{\\sqrt{2}}{2},-\\frac{\\sqrt{2}}{2}\\right),\\ \\left(\\frac{\\sqrt{2}}{2},\\frac{\\sqrt{2}}{2}\\right)"),
        ("x + y = 3, x y = 2", "\\left(x,y\\right)=\\left(1,2\\right),\\ \\left(2,1\\right)"),
    ];
    let mut bad = Vec::new();
    for (src, want) in cases {
        let got = solve(src);
        println!("{src}  →  {got}");
        if !want.is_empty() && got != want {
            bad.push(format!("{src}: {got} （期待 {want}）"));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn equation_rows_that_are_not_solved() {
    // 曲線（文字が 2 つ）・縦の直線そのもの（x = 3）は、方程式の解を出さない（今までどおり何も出さない）
    for src in ["y = x^2", "x = 3", "x^2 + y^2 = 1"] {
        let r = evaluate(src, &Params::new());
        assert!(!r.equation || !matches!(r.outcome, Outcome::Found(_)), "{src}: {:?}", r.outcome);
    }
    // 方程式でない行は今までどおり
    let r = evaluate("1/3 + 1/6", &Params::new());
    assert!(!r.equation && r.latex == "\\frac{1}{2}", "{}", r.latex);
}

#[test]
fn domain_of_the_original_expression() {
    // 正規化で (x − 1)²/(x − 1) = x − 1 にまとまっても、元の式は x = 1 で 0 で割る（SymPy も式を作った時点でまとめるので、表には入れない）
    assert_eq!(solve("(x - 1)^2/(x - 1) = 0"), "\\text{実数の解はありません}");
    assert_eq!(solve("(x^2 - 1)/(x - 1) = 2"), "\\text{実数の解はありません}");
}

// ---- 不具合予想の確かめ（BF0）で再現したもの ----

#[test]
fn families_respect_the_domain() {
    let cases = [
        ("sqrt(x)*sin(x) = 0", "x=\\pi n\\quad\\left(n\\in\\mathbb{Z},\\ n\\ge 0\\right)"),
        ("sin(x)/(x+pi) = 0", "x=\\pi n\\quad\\left(n\\in\\mathbb{Z},\\ n\\ne -1\\right)"),
        // 定義域の中の n が 1 つだけなら点（√(1 − x²) sin x = 0 の x = 0 と ±1）
        ("sqrt(1-x^2)*sin(x) = 0", "x=0,\\ \\pm 1"),
        // 定義域の境目が標本の n = ±16 の外（√(x − 100) の n ≥ 32）
        ("sqrt(x-100)*sin(x) = 0", "x=100,\\ \\pi n\\ \\left(n\\in\\mathbb{Z},\\ n\\ge 32\\right)"),
        // 定義域に制限が無い族は今までどおり
        ("x sin(x) = 0", "x=\\pi n\\quad\\left(n\\in\\mathbb{Z}\\right)"),
    ];
    let mut bad = Vec::new();
    for (src, want) in cases {
        let got = solve(src);
        println!("{src}  →  {got}");
        if got != want {
            bad.push(format!("{src}: {got} （期待 {want}）"));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn quartic_with_cubic_term() {
    // (x+1)^4 − 10(x+1)^2 + 1 = 0 → x = −1 ± √2 ± √3
    let got = solve("x^4+4x^3-4x^2-16x-8 = 0");
    assert!(got.starts_with("x=") && got.contains("\\sqrt{3}"), "{got}");
    // x^4 + 4x^3 + 6x^2 − x − 3 = (x+1)^4 − 5(x+1) + 1: 分解方程式 8m³ − 8m − 25 に有理数の根が無い（Wolfram）。
    // 前は余分な y^5 で誤った根を作り、照らし合わせで捨てていた（Rejected）
    let got = solve("x^4+4x^3+6x^2-x-3 = 0");
    assert!(got.starts_with("NotFound") && got.contains("分解方程式"), "{got}");
}

#[test]
fn trig_with_irrational_coefficient() {
    // 値は手で確かめた（cos(√2 x) = 0 → √2 x = π/2 + πn）
    let cases = [
        ("sin(pi x) = 0", "x=n\\quad\\left(n\\in\\mathbb{Z}\\right)"),
        ("cos(sqrt(2) x) = 0", "x=\\frac{\\sqrt{2}\\pi}{4}+\\frac{\\pi\\sqrt{2}n}{2}\\quad\\left(n\\in\\mathbb{Z}\\right)"),
        ("sin(pi x) = 1/2", "x=\\frac{1}{6}+2n,\\ \\frac{5}{6}+2n\\quad\\left(n\\in\\mathbb{Z}\\right)"),
        ("tan(-pi x + 1) = 1", "x=\\frac{1}{\\pi}-\\frac{1}{4}+n\\quad\\left(n\\in\\mathbb{Z}\\right)"),
        ("cos(e x) = 1", "x=\\frac{2\\pi n}{e}\\quad\\left(n\\in\\mathbb{Z}\\right)"),
    ];
    let mut bad = Vec::new();
    for (src, want) in cases {
        let got = solve(src);
        println!("{src}  →  {got}");
        if got != want {
            bad.push(format!("{src}: {got} （期待 {want}）"));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}
