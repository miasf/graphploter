//! 1 階の常微分方程式の厳密解（文書 8 の OD0。`core/src/exact/ode.rs`）

use graph_core::exact::{self, Outcome, Report};

fn run(src: &str) -> Report {
    run_with(src, &[])
}

fn run_with(src: &str, params: &[(&str, f64)]) -> Report {
    let mut p = graph_core::eval::Params::new();
    for (n, v) in params {
        p.insert(n.to_string(), num_complex::Complex64::new(*v, 0.0));
    }
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse("", &p));
    exact::evaluate(src, &p)
}

fn latex(src: &str) -> String {
    let r = run(src);
    match r.outcome {
        Outcome::Found(_) => {
            assert!(r.equation, "{src}: 方程式の行として出していない");
            r.latex
        }
        other => panic!("{src}: 見つからない（{other:?}）"),
    }
}

#[test]
#[ignore = "調べるときだけ"]
fn show() {
    for s in [
        "y'=2x y",
        "y'+y=x, y(0)=1",
        "y'=y^2",
        "y'+y=y^2",
        "(2x y+1)+(x^2+2y)y'=0",
        "y'=y",
        "y'=x/y",
        "y'=-x/y",
        "y'=x y^2",
        "y'=e^(x-y)",
        "y'=1+y^2",
        "y'=y(1-y)",
        "y'=-x(y+1)",
        "y'=2sqrt(y)",
        "y'=cos(x)/sin(y)",
        "y'-y=e^(2x)",
        "y'+2x y=x",
        "x y'+y=x^2",
        "y'+y tan(x)=1/cos(x)",
        "y'-2y=4",
        "y'=x+y",
        "y'+y=sin(x)",
        "x y'-2y=x^3",
        "y'+y/x=x y^2",
        "x y'+y=y^2",
        "y'+y=e^x y^2",
        "y y'=1",
        "y'=(x^2+y^2)/(x y)",
        "y'=y/x+tan(y/x)",
        "2x y+(x^2+y^2)y'=0",
        "cos(y)-(x sin(y)-y^2)y'=0",
        "(3x y+y^2)+(x^2+x y)y'=0",
        "y'=2x y, y(0)=3",
        "y'=y^2, y(0)=1",
        "y'=y^2, y(0)=0",
        "y'+y/x=1, y(1)=2",
        "(2x y+1)+(x^2+2y)y'=0, y(0)=1",
        "x'=-2x, x(0)=5",
        "y'=0.5y",
        "(x^2+1)y'=y^2+1",
        "y'=sin(x y)",
        "y'=x^2+y^2",
        "y'=y, y(0)={1,2}",
        "y'=y, y(0)=0.5",
        "y'=y, y(1)=e",
        "y'=(x^3+y^3)/(x y^2)",
        "y'=e^(x^2) y+sin(x)",
        "y'=y^3+x",
        "y'=(x^5+3x^2 y^3+y^5)/(x^4 y+x y^4+7)",
        "y'=sin(x)^7 cos(x)^5 y+tan(x)^3",
        "y'=1/(x^6+1) y",
        "y''+y=0",
        "x'=-y, y'=x",
        "y'=x/y, y(0)=-2",
        "y'=sqrt(1-y^2)",
        "y'=y ln(y)",
        "y'=x sqrt(1+y^2)",
        "y'=-y/x, y(1)=3",
        "y'=y/x",
        "x y'=2y",
        "y'=(y-x)/(y+x)",
        "y'=x^2/y^2",
        "y'=3x^2 y",
        "y'=y^(1/3)",
    ] {
        let t0 = std::time::Instant::now();
        let r = run(s);
        let ms = t0.elapsed().as_secs_f64() * 1e3;
        match &r.outcome {
            Outcome::Found(_) => println!("{s}  →  {}   [{}] ({ms:.0} ms)", r.latex, r.rules.join(" / ")),
            o => println!("{s}  →  {o:?} ({ms:.0} ms)"),
        }
    }
}

/// 表（`exact_cases/ode.tsv`）の行の答えと期待の違いを書き出す（調べるとき: cargo test --test exact_ode -- --nocapture --ignored table_diff）
#[test]
#[ignore = "調べるときだけ"]
fn table_diff() {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/exact_cases/ode.tsv")).unwrap();
    let (mut same, mut all) = (0, 0);
    for line in text.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()) {
        let cols: Vec<&str> = line.split('\t').collect();
        all += 1;
        let r = run(cols[0]);
        let got = match &r.outcome {
            Outcome::Found(_) => r.latex.clone(),
            o => format!("{o:?}"),
        };
        if got == cols[1] {
            same += 1;
        } else {
            println!("違う: {}\n  答え: {got}\n  期待: {}", cols[0], cols[1]);
        }
    }
    println!("{same} / {all}");
}

fn rules(src: &str) -> Vec<&'static str> {
    run(src).rules
}

/// 計画（文書 8 の OD0）の完了の条件の 5 つ
#[test]
fn plan_examples() {
    assert_eq!(latex("y'=2x y"), r"y=C_1e^{x^{2}}");
    assert_eq!(latex("y'+y=x, y(0)=1"), r"y=x-1+2e^{-x}\quad\left(\text{一般解 }y=x-1+C_1e^{-x}\right)");
    assert_eq!(latex("y'=y^2"), r"y=-\frac{1}{x+C_1},\ y=0");
    assert_eq!(latex("y'+y=y^2"), r"y=\frac{1}{1+C_1e^{x}},\ y=0");
    assert_eq!(latex("(2x y+1)+(x^2+2y)y'=0"), r"x^{2}y+x+y^{2}=C_1");
}

/// 型ごとに 1 つ（規則の名前も）
#[test]
fn each_type() {
    let cases = [
        ("y'=y tan(x)", r"y=\frac{C_1}{\cos x}", "変数分離形"),
        ("y'+y tan(x)=1/cos(x)", r"y=\sin x+C_1\cos x", "1 階線形"),
        ("y'+y/x=x y^2", r"y=-\frac{1}{x^{2}+C_1x},\ y=0", "ベルヌーイ形"),
        ("y'=y/x+tan(y/x)", r"y=x\arcsin\left(C_1x\right)", "同次形"),
        ("cos(y)-(x sin(y)-y^2)y'=0", r"3x\cos y+y^{3}=C_1", "完全微分形"),
        // 積分因子 μ(x) = x
        ("(3x y+y^2)+(x^2+x y)y'=0", r"2x^{3}y+x^{2}y^{2}=C_1", "完全微分形"),
    ];
    for (src, want, method) in cases {
        assert_eq!(latex(src), want, "{src}");
        let r = rules(src);
        assert!(r.iter().any(|s| s.contains(method)), "{src}: {r:?}");
        assert!(r.iter().any(|s| s.contains("記号で 0")), "{src}: {r:?}");
    }
}

/// 割り算で失う解: 一般解に入らないものだけ添える
#[test]
fn lost_solutions() {
    // y = 0 は C_1 = 0 で一般解に入る
    assert_eq!(latex("y'=y"), r"y=C_1e^{x}");
    assert_eq!(latex("x y'=y"), r"y=C_1x");
    // y = 1 は C_1 = 0 で入る、y = 0 は入らない
    assert_eq!(latex("y'=y(1-y)"), r"y=\frac{1}{1+C_1e^{-x}},\ y=0");
    // y = 1 は入る、y = −1 は入らない
    assert_eq!(latex("y'=y^2-1"), r"y=\frac{1+C_1e^{2x}}{1-C_1e^{2x}},\ y=-1");
    // 陰の形でも
    assert_eq!(latex("y'=2sqrt(y)"), r"\sqrt{y}=x+C_1,\ y=0");
    // 右辺が定義されない定数（y ln y の y = 0）は解でない
    assert_eq!(latex("y'=y ln(y)"), r"y=e^{C_1e^{x}}");
    assert!(rules("y'=y^2").contains(&"常微分方程式: 割り算で失う解を添えた"));
}

/// 初期値の特殊解（行の条件。欄の初期値は画面が行の条件にして送る）
#[test]
fn initial_values() {
    assert_eq!(latex("y'=2x y, y(0)=3"), r"y=3e^{x^{2}}\quad\left(\text{一般解 }y=C_1e^{x^{2}}\right)");
    assert_eq!(latex("y'=y^2, y(0)=1"), r"y=\frac{1}{1-x}\quad\left(\text{一般解 }y=-\frac{1}{x+C_1},\ y=0\right)");
    // 失う解を通る初期値
    assert_eq!(latex("y'=y^2, y(0)=0"), r"y=0\quad\left(\text{一般解 }y=-\frac{1}{x+C_1},\ y=0\right)");
    // 初期時刻が 0 でない・小数の値・陰の形
    assert_eq!(latex("y'+y/x=1, y(1)=2"), r"y=\frac{x}{2}+\frac{3}{2x}\quad\left(\text{一般解 }y=\frac{x}{2}+\frac{C_1}{x}\right)");
    assert_eq!(latex("y'=y, y(0)=0.5"), r"y=0.5e^{x}\quad\left(\text{一般解 }y=C_1e^{x}\right)");
    assert_eq!(latex("(2x y+1)+(x^2+2y)y'=0, y(0)=1"), r"x^{2}y+x+y^{2}=1\quad\left(\text{一般解 }x^{2}y+x+y^{2}=C_1\right)");
    assert_eq!(latex("y'=x/y, y(0)=-2"), r"y^{2}=x^{2}+4\quad\left(\text{一般解 }y^{2}=x^{2}+C_1\right)");
    // 連立の書き方の 1 本（独立変数は t）
    assert_eq!(latex("x'=-2x, x(0)=5"), r"x=5e^{-2t}\quad\left(\text{一般解 }x=C_1e^{-2t}\right)");
    let r = run("y'+y=x, y(0)=1");
    assert!(r.rules.contains(&"常微分方程式: 初期値で定数を決め、今の数値解と 5 点で照らし合わせた"), "{:?}", r.rules);
    // エンジンの文字列は陽の形の特殊解（OD2 で描き直すときに使う）。陰の形は空
    assert!(!r.engine.is_empty() && r.engine.contains('x'), "{}", r.engine);
    assert!(run("(2x y+1)+(x^2+2y)y'=0, y(0)=1").engine.is_empty());
    // 「行に追加」の行: 特殊解があればそれ、無ければ一般解（失う解は入れない）。x′ = … の解（独立変数 t）は足さない
    assert!(r.add_row);
    assert_eq!(r.input_latex, r"y=x-1+2e^{-x}");
    let r = run("y'=y^2");
    assert!(r.add_row);
    assert_eq!(r.input_latex, r"y=-\frac{1}{x+C_1}");
    assert_eq!(run("(2x y+1)+(x^2+2y)y'=0").input_latex, r"x^{2}y+x+y^{2}=C_1");
    assert!(!run("x'=-2x, x(0)=5").add_row);
    // 初期値がリストなら一般解だけ
    let r = run("y'=y, y(0)=[1,2]");
    assert!(matches!(r.outcome, Outcome::Found(_)), "{:?}", r.outcome);
    assert_eq!(r.latex, r"y=C_1e^{x}");
    assert!(r.rules.contains(&"常微分方程式: 初期値の特殊解は出さない"), "{:?}", r.rules);
}

/// 1 階の 1 本でない行・解けない行
#[test]
fn other_rows() {
    // 2 階・連立は OD1 の道（`exact_ode_linear.rs`）。1 階の型（OD0）の規則は付かない
    for src in ["y''+y=0", "x'=-y, y'=x", "y''+y=0, y(0)=1, y'(0)=0"] {
        let r = run(src);
        let first_order = ["変数分離形", "1 階線形", "ベルヌーイ形", "同次形", "完全微分形"];
        assert!(!r.rules.iter().any(|s| first_order.iter().any(|k| s.contains(k))), "{src}: {:?}", r.rules);
        assert!(matches!(r.outcome, Outcome::Found(_)), "{src}: {:?}", r.outcome);
    }
    // 1 階でも型が分からない（リッカチ形など）
    for src in ["y'=x^2+y^2", "y'=sin(x y)", "y'=y^3+x"] {
        let r = run(src);
        assert!(matches!(r.outcome, Outcome::NotFound(_)), "{src}: {:?}", r.outcome);
    }
    // 方程式の行は今までどおり
    let r = run("x^2-5x+6=0");
    assert!(matches!(r.outcome, Outcome::Found(_)) && r.equation, "{:?}", r.outcome);
    assert!(!r.rules.iter().any(|s| s.starts_with("常微分方程式")));
}

/// スライダーの文字は値を入れて解く
#[test]
fn parameters() {
    let r = run_with("y'=a y", &[("a", 2.0)]);
    assert!(matches!(r.outcome, Outcome::Found(_)), "{:?}", r.outcome);
    assert_eq!(r.latex, r"y=C_1e^{2x}");
}
