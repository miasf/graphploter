//! 点を取る関数に、動く成分のある点・名前の点・零ベクトルを渡す: $f(x)=\max_{1\le i\le2}x_i$ の $f((t,0))$・$f(v)$・$f(0)$ と、
//! 定義域を後ろに書いた関数 $f(x)=\dots,\ x\in\{0,1\}^n$。答えは手計算

#[path = "common/sets.rs"]
mod sets;

use graph_core::{exact_eval, ExactResult};
use sets::Sets;

fn exact(defs: &str, row: &str, n: f64) -> ExactResult {
    exact_eval(row, &defs.replace(" ; ", "\n"), "n", &[n], "", 0.0)
}

#[track_caller]
fn value(defs: &str, row: &str, n: f64, want: f64) {
    let r = exact(defs, row, n);
    assert!(r.status() == 1, "{row}（n = {n}）の厳密値が出ない: {}", r.reason());
    let got = r.approx()[0];
    assert!((got - want).abs() < 1e-9, "{row}（n = {n}）: {got} ≠ {want}");
}

/// 値を出してはいけない
#[track_caller]
fn no_value(defs: &str, row: &str, n: f64) {
    let r = exact(defs, row, n);
    assert!(r.status() != 1, "{row}（n = {n}）に値 {:?} が出た", r.approx());
}

fn with(defs: &str, n: f64) -> Sets {
    defs.split(" ; ").fold(Sets::new(), |s, d| s.def(d)).slider("n", n)
}

const MOST: &str = "f(x)= @max(i∈ℤ∩[1,2]) x_(i)";
const LEAST: &str = "f(x)= @min(i∈ℤ∩[1,2]) x_(i)";

/// 番号を動かす max・min に、動く文字の入った点を渡す
#[test]
fn extremum_over_components_takes_moving_points() {
    let h = format!("{MOST} ; h(t)=f((t,0))");
    value(&h, "h(2)", 2.0, 2.0);
    value(&h, "h(-2)", 2.0, 0.0);
    value(&format!("{LEAST} ; h(t)=f((t,0))"), "h(-2)", 2.0, -2.0);
    with(MOST, 2.0).same("y=f((x,0))", "y=max(x,0)");
    with(LEAST, 2.0).same("y=f((x,0))", "y=min(x,0)");
}

/// 式で書いた成分の、名前の点
#[test]
fn extremum_over_components_takes_named_points() {
    let v = "v=( cos (0.7), sin (0.7))";
    let (c, s) = (0.7f64.cos(), 0.7f64.sin());
    value(&format!("{MOST} ; {v}"), "f(v)", 2.0, c.max(s));
    value(&format!("{MOST} ; {v}"), "f(-v)", 2.0, (-c).max(-s));
    value(&format!("{LEAST} ; {v}"), "f(v)", 2.0, c.min(s));
}

/// 成分の数が分かる f の f(0) は、零ベクトルの値
#[test]
fn zero_is_the_zero_vector_only_for_functions_of_points() {
    value(MOST, "f(0)", 2.0, 0.0);
    value("f(x)=x_1+x_2+7", "f(0)", 2.0, 7.0);
    value("f(x)= @sum(i,1,n) (x_(i)+1)", "f(0)", 3.0, 3.0);
    // 数の関数の 0 は、数の 0。ほかの数は、点に読まない
    value("f(x)=x+1", "f(0)", 2.0, 1.0);
    no_value("f(x)=x_1+x_2+7", "f(1)", 2.0);
}

const MAJORITY: &str = "f(x)= @indicator( @cases(1, 2 @sum(i,1,n) x_(i)>n; 0) ), x∈⦃0,1⦄^(n)";

/// 定義域の中の値と、外（値が無い）
#[test]
fn a_domain_after_the_rule_limits_the_function() {
    value(MAJORITY, "f((1,1,0))", 3.0, 1.0);
    value(MAJORITY, "f((1,0,0))", 3.0, 0.0);
    value(MAJORITY, "f((1,1,1,0,0))", 5.0, 1.0);
    value(MAJORITY, "f((1,1,0,0,0))", 5.0, 0.0);
    value(&format!("{MAJORITY} ; a=(1,1,1,0,0)"), "f(a)", 5.0, 1.0);
    no_value(MAJORITY, "f((2,0,0))", 3.0);
    let square = "f(x)=x^(2), x∈[0,1]";
    value(square, "f(0.5)", 1.0, 0.25);
    no_value(square, "f(3)", 1.0);
    // 全体を定義域に書いたものは、書かないのと同じ
    value("f(x)=x^(2), x∈ℝ", "f(3)", 1.0, 9.0);
    value("f(x)=x_1+x_2, x∈ℝ^(2)", "f((3,1))", 1.0, 4.0);
}

/// 点を動かす文の中の f(x)
#[test]
fn functions_of_points_inside_counts_and_sums() {
    // 5 個のうち 3 個以上が 1: 10 + 5 + 1
    value(MAJORITY, "{count} (⦃x∣(x∈⦃0,1⦄^(n))∧(f(x)=1)⦄)", 5.0, 16.0);
    value(MAJORITY, "@sumset(x; x∈⦃0,1⦄^(n)) f(x)", 5.0, 16.0);
    // 動かす文字の名前がちがっても同じ
    value(MAJORITY, "@sumset(y; y∈⦃0,1⦄^(n)) f(y)", 3.0, 4.0);
    value("f(x)= @sum(i,1,n) x_(i)", "@sumset(x; x∈⦃0,1⦄^(n)) f(x)", 5.0, 80.0);
}
