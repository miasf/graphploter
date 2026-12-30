//! 確率・平均の不等式と、大数の法則・中心極限定理（文書 36 の RG9）。答えは教科書の定理と手計算。真の行と、右辺を 1 つ変えた偽の行を対に置く。

#[path = "common/sets.rs"]
mod sets;

use graph_core::equation::Plot;
use sets::Sets;

fn sheet(defs: &[&str]) -> Sets {
    defs.iter().fold(Sets::new(), |s, d| s.def(d))
}

#[track_caller]
fn truths(defs: &[&str], rows: &[(&str, bool)]) {
    for (row, v) in rows {
        let got = sheet(defs).read(row).unwrap_or_else(|e| panic!("{defs:?} {row}: {e}"));
        assert!(got.contains(if *v { "（真）" } else { "（偽）" }), "{defs:?} {row}: {got}");
    }
}

#[track_caller]
fn notes(defs: &[&str], row: &str) -> Vec<String> {
    match sheet(defs).plot(row).unwrap() {
        Plot::Scene(s) => s.notes,
        p => panic!("{row}: {}", p.kind_label()),
    }
}

#[test]
fn inequalities() {
    truths(&["X∼ {Exp} (1)"], &[
        // e⁻³ と 1/3
        ("@prob(@cases(1,X>=3;0)) <=((E[X])/(3))", true),
        ("@prob(@cases(1,X>=3;0)) >=((E[X])/(3))", false),
        ("@prob(@cases(1,abs(X-E[X])>=2;0)) <=(({Var} (X))/(4))", true),
        ("@prob(@cases(1,abs(X-E[X])>=2;0)) <=(({Var} (X))/(40))", false),
        ("E[X]^(2)<=E[X^(2)]", true),
        ("E[X]^(2)>=E[X^(2)]", false),
        // E[e^X] は +∞
        ("e^(E[X])<=E[e^(X)]", true),
        ("e^(E[X])>=E[e^(X)]", false),
        // 等号の場合
        ("E[X]<=1", true),
        ("E[X]<1", false),
    ]);
    truths(&["X∼U(0,1)"], &[
        ("e^(E[X])<=E[e^(X)]", true),
        ("e^(E[X])>=E[e^(X)]", false),
        ("ln E[X]>=E[ ln X]", true),
        ("ln E[X]<=E[ ln X]", false),
    ]);
    truths(&["X,Y∼U(0,1)"], &[("abs(E[XY])<= sqrt(E[X^(2)]E[Y^(2)])", true), ("E[XY]> sqrt(E[X^(2)]E[Y^(2)])", false)]);
}

/// 標本の値・全部の a についての行は、真と言わない
#[test]
fn samples_are_not_proofs() {
    let got = sheet(&["X,Y,Z∼U(0,1)"]).read("@prob(@cases(1,X^(2)+Y^(2)+Z^(2)>1;0)) >=((1)/(4))").unwrap();
    assert!(got.contains("標本からは") && !got.contains("（真）"), "{got}");
    let got = sheet(&["X,Y∼U(0,1)"]).read("@forall(a∈(0,∞)) @prob(@cases(1,XY>=a;0)) <=((1)/(a))").unwrap();
    assert!(got.contains("調べた") && got.contains("決められません"), "{got}");
    // 分布の式から正確に決まる行は、証明できた答え
    truths(&["X,Y,Z∼U(0,1)"], &[("@prob(@cases(1,X+Y+Z>1;0)) >=((1)/(2))", true), ("@prob(@cases(1,X+Y+Z>1;0)) =((5)/(6))", true)]);
    truths(&["X∼U(0,1)"], &[("@forall(a∈(0,∞)) @prob(@cases(1,X>=a;0)) <=((E[X])/(a))", true), ("@forall(a∈(0,∞)) @prob(@cases(1,X>=a;0)) <=((E[X])/(3a))", false)]);
    // 条件だけの行・座標の入った領域は、今までどおり
    assert!(sheet(&["X∼N(0,1)"]).error("X<=1").contains("P(X ≤ 1)"));
    assert!(sheet(&["X∼N(0,1)"]).read("y<= @prob(@cases(1,X<=x;0))").unwrap().contains("領域"));
}

const MEAN: &str = "((1)/(n)) @sum(k,1,n) X_(k)";

#[test]
fn law_of_large_numbers() {
    let row = |mode: &str, l: &str, r: &str| format!("@converges({mode},({l}),({r}))");
    let u = ["X_(k)∼U(0,1)"];
    truths(&u, &[
        (&row("P", MEAN, "((1)/(2))"), true),
        (&row("P", MEAN, "((1)/(3))"), false),
        (&row("as", MEAN, "E[X_1]"), true),
        (&row("as", MEAN, "2E[X_1]"), false),
        (&format!("@lim(n,∞) {MEAN}=((1)/(2))"), true),
        (&format!("@lim(n,∞) {MEAN}=1"), false),
        // 二乗の平均は 1/3（0.333… の丸めで偽と言わない）
        (&row("P", "((1)/(n)) @sum(k,1,n) X_(k)^(2)", "((1)/(3))"), true),
        (&row("P", "((1)/(n)) @sum(k,1,n) X_(k)^(2)", "((1)/(4))"), false),
        // 割らない和は集まらない
        (&row("P", "@sum(k,1,n) X_(k)", "((1)/(2))"), false),
    ]);
    truths(&["X_(k)∼⦃0,1⦄"], &[(&row("P", MEAN, "((1)/(2))"), true), (&row("P", MEAN, "1"), false)]);
    // 分散が無限大でも平均があれば強法則。平均の無いコーシー分布では集まらない
    truths(&["X_(k)∼t_2"], &[(&row("as", MEAN, "0"), true), (&row("as", MEAN, "1"), false)]);
    truths(&["X_(k)∼ {Cauchy} (0,1)"], &[(&row("P", MEAN, "0"), false)]);
    // 自分で決めた列の名前
    truths(&["X_(k)∼U(0,1)", &format!("M_(n)={MEAN}")], &[(&row("P", "M_(n)", "((1)/(2))"), true), (&row("P", "M_(n)", "0"), false)]);
    // 値だけを聞く行
    let got = sheet(&u).read(&format!("@lim(n,∞) {MEAN}")).unwrap();
    assert!(got.contains("極限 0.5") && got.contains("強法則"), "{got}");
    // 標本のことと、分布の極限のことを分けて言う
    let n = notes(&u, &row("P", MEAN, "((1)/(2))"));
    assert!(n.iter().any(|n| n.starts_with("真偽は、分布の極限の定理から")) && n.iter().any(|n| n.starts_with("標本では") && n.contains("標本から")), "{n:?}");
}

#[test]
fn central_limit_theorem() {
    let row = |mode: &str, l: &str, r: &str| format!("@converges({mode},({l}),({r}))");
    let u = "sqrt(12n)(((1)/(n)) @sum(k,1,n) X_(k)-((1)/(2)))";
    let v = "sqrt(n)(((1)/(n)) @sum(k,1,n) X_(k)-((1)/(2)))";
    truths(&["X_(k)∼U(0,1)"], &[
        (&row("d", u, "N(0,1)"), true),
        (&row("d", v, "N(0,1)"), false),
        (&row("d", v, "N(0,((1)/(12)))"), true),
        (&row("d", u, "N(1,1)"), false),
        // 分布が近づいても、数 0 には集まらない
        (&row("P", u, "0"), false),
        (&row("d", MEAN, "N(0,1)"), false),
        ("@lim(n,∞) @prob(@cases(1,abs(((1)/(n)) @sum(k,1,n) X_(k)-((1)/(2)))>0.1;0))=0", true),
        ("@lim(n,∞) @prob(@cases(1,abs(((1)/(n)) @sum(k,1,n) X_(k)-((1)/(2)))>0.1;0))=1", false),
    ]);
    truths(&["X_(k)∼ {Exp} (2)"], &[(&row("d", "((@sum(k,1,n) X_(k)-((n)/(2)))/(sqrt(((n)/(4)))))", "N(0,1)"), true), (&row("d", "((@sum(k,1,n) X_(k)-n)/(sqrt(((n)/(4)))))", "N(0,1)"), false)]);
    // Φ(1)
    let got = sheet(&["X_(k)∼U(0,1)"]).read(&format!("@lim(n,∞) @prob(@cases(1,{u}<=1;0))")).unwrap();
    assert!(got.contains("極限 0.841345") && got.contains("中心極限定理"), "{got}");
    // 平均の無い分布には使えない
    let got = sheet(&["X_(k)∼t_1"]).read(&row("d", u, "N(0,1)")).unwrap();
    assert!(!got.contains("（真）"), "{got}");
}
