//! 関数の空間に入るかの行 $f\in C^k(D)$・$f\in C^\infty(D)$・$f\in L^p(D)$（`views/function_spaces.rs`）

#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

fn read(f: &str, row: &str) -> String {
    Sets::new().set("line=true").def(&format!("f(x)={f}")).read(row).unwrap_or_else(|e| format!("誤り: {e}"))
}

fn check(cases: &[(&str, &str, &str)]) {
    for (f, row, mark) in cases {
        let got = read(f, row);
        assert!(got.contains(mark), "f(x)={f}, {row}: {got}");
    }
}

const YES: &str = "（真）";
const NO: &str = "（偽）";
const OPEN: &str = "決められません";

#[test]
fn continuity_and_derivatives() {
    check(&[
        ("abs(x)", "f∈C(ℝ)", YES),
        ("abs(x)", "f∈C^(1)(ℝ)", NO),
        ("abs(x)", "f∉C^(1)(ℝ)", YES),
        ("abs(x)", "f∈C^(1)([1,2])", YES),
        ("x abs(x)", "f∈C^(1)(ℝ)", YES),
        ("x abs(x)", "f∈C^(2)(ℝ)", NO),
        ("x abs(x)", "f∈C^(∞)(ℝ)", NO),
        ("sin(x) e^(-x^2)", "f∈C^(∞)(ℝ)", YES),
        ("1/(1+x^2)", "f∈C^(∞)(ℝ)", YES),
        ("floor(x)", "f∈C(ℝ)", NO),
        ("floor(x)", "f∈C((0,1))", YES),
    ]);
}

#[test]
fn the_domain_matters() {
    check(&[
        ("1/x", "f∈C(ℝ)", NO),
        ("1/x", "f∈C((0,1])", YES),
        ("1/x", "f∈C[0,1]", NO),
        ("sqrt(x)", "f∈C([0,∞))", YES),
        ("sqrt(x)", "f∈C^(1)([0,1])", NO),
        ("sqrt(x)", "f∈C^(1)((0,1])", YES),
        ("sqrt(x)", "f∈C(ℝ)", NO),
        ("ln(x)", "f∈C((0,∞))", YES),
        ("ln(x)", "f∈C([0,1])", NO),
        ("tan(x)", "f∈C(ℝ)", NO),
        ("tan(x)", "f∈C((-1,1))", YES),
        ("sin(x)/x", "f∈C(ℝ)", NO),
        ("(x^2-2)/(x-sqrt(2))", "f∈C(ℝ)", NO),
        ("1/(x^2-2)", "f∈C([0,1])", YES),
    ]);
}

#[test]
fn undecided_rows_are_not_called_true() {
    check(&[("abs(sin(x))^3", "f∈C^(∞)(ℝ)", NO), ("abs(sin(x))", "f∈C(ℝ)", OPEN), ("abs(x)^2", "f∈C^(∞)(ℝ)", OPEN)]);
}

#[test]
fn integrable_powers() {
    check(&[
        ("e^(-x^2)", "f∈L^(2)(ℝ)", YES),
        ("1/sqrt(x)", "f∈L^(1)(0,1)", YES),
        ("1/sqrt(x)", "f∈L^(2)(0,1)", NO),
        ("1/sqrt(x)", "f∉L^(2)([0,1])", YES),
        ("sin(x)/x", "f∈L^(2)(ℝ)", YES),
        ("sin(x)", "f∈L^(∞)(ℝ)", YES),
        ("1/x", "f∈L^(∞)((0,1))", NO),
    ]);
}

#[test]
fn names_of_the_user_stay() {
    // 自分で決めた集合 C
    let got = Sets::new().set("line=true").def("C=⦃1,2⦄").read("1∈C").unwrap();
    assert!(got.contains(YES), "{got}");
    let got = read("x^2", "g∈C(ℝ)");
    assert!(got.contains("足してください"), "{got}");
}
