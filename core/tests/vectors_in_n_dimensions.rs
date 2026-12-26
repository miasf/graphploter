//! 成分の数が文字 n のベクトル: $(1,\ldots,1)$・$(1,2,\ldots,16)$・$\mathbf 1_n$・$e_1$ と、番号の和で書いた関数 $f(x)=\sum_{i=1}^nx_i$。
//! 答えは手計算。n は、スライダーでも定義の行でも同じ

#[path = "common/sets.rs"]
mod sets;

use graph_core::{exact_eval, ExactResult};
use sets::Sets;

fn exact(defs: &str, row: &str, n: f64) -> ExactResult {
    exact_eval(row, &defs.replace(" ; ", "\n"), "n", &[n], "", 0.0)
}

/// 厳密値と、描く道の両方で
#[track_caller]
fn value(defs: &str, row: &str, n: f64, want: f64) {
    let r = exact(defs, row, n);
    assert!(r.status() == 1, "{row}（n = {n}）の厳密値が出ない: {}", r.reason());
    let got = r.approx()[0];
    assert!((got - want).abs() < 1e-9, "{row}（n = {n}）: {got} ≠ {want}");
    defs.split(" ; ").filter(|d| !d.is_empty()).fold(Sets::new(), |s, d| s.def(d)).slider("n", n).read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
}

/// 値が出ず、理由に `word` が入る
#[track_caller]
fn refused(defs: &str, row: &str, n: f64, word: &str) {
    let r = exact(defs, row, n);
    assert!(r.status() != 1 && r.reason().contains(word), "{row}（n = {n}）: {} {:?}", r.status(), r.reason());
}

const SUM: &str = "f(x)= @sum(i,1,n) x_(i)";
const SQUARES: &str = "f(x)= @sum(i,1,n) x_(i)^(2)";

/// 番号の和で書いた関数に、成分が 4 つ以上の点を渡す
#[test]
fn functions_take_points_with_n_components() {
    value(SUM, "f((1,2,3,4))", 4.0, 10.0);
    value(SUM, "f((1,2,3,4,5,6))", 6.0, 21.0);
    // 和が途中までなら、残りの成分は使わない
    value(SUM, "f((1,2,3,4))", 3.0, 6.0);
    value(SUM, "f(1,2,3,4)", 4.0, 10.0);
    value(&format!("{SUM} ; h(t)=f((1,1,1,1)+t(0,0,1,0))"), "h(2)", 4.0, 6.0);
    // 成分が足りなければ、値を作らない
    refused(SUM, "f((1,2,3))", 4.0, "成分");
}

/// … の入った並びは、書いた規則どおりに開く
#[test]
fn listed_components_are_filled_in() {
    value("v=(1,2,…,16)", "v_(16)", 4.0, 16.0);
    value("v=(1,3,…,9)", "v_(4)", 4.0, 7.0);
    value("v=(3,2,…,0)", "v_(4)", 4.0, 0.0);
    refused("", "(1,3,…,8)", 4.0, "届きません");
    value(SUM, "f(1,…,1)", 4.0, 4.0);
    value(SUM, "f((1,…,1))", 7.0, 7.0);
    // 並びの前後に、ほかの成分があってもよい
    value(&format!("{SQUARES} ; h(t)=f(1,…,1,1+t)"), "h(2)", 4.0, 12.0);
    value("a=(2,3,1,…,1)∈ℝ^(n)", "@sum(i,1,n) a_(i)", 5.0, 8.0);
}

/// 成分の数と、書いた空間の次元を照らし合わせる
#[test]
fn a_point_belongs_to_its_space() {
    value("a=(2,3,1)∈ℝ^(3)", "a_1", 4.0, 2.0);
    value("a=(2,3,1)∈ℝ^(n)", "a_2", 3.0, 3.0);
    refused("", "a=(2,3,1)∈ℝ^(n)", 4.0, "成分が 3 個");
}

/// 大きさを書かない e_1 と 𝟏_n は、同じ式のほかの点か n の値に合わせる
#[test]
fn unit_vectors_take_the_size_of_the_space() {
    value(&format!("{SQUARES} ; h(t)=f(e_1+t(e_1-e_2))"), "h(2)", 4.0, 13.0);
    value(&format!("{SQUARES} ; h(t)=f(e_1+t(1,…,1))"), "h(2)", 4.0, 21.0);
    value(&format!("{SQUARES} ; h(t)=f((1,1,1,1)+te_4)"), "h(2)", 4.0, 12.0);
    value(&format!("{SUM} ; p=0.5 {{one_n}}"), "f(p)", 4.0, 2.0);
    value(&format!("{SUM} ; p(t)=((t)/(n)) {{one_n}}"), "f(p(3))", 4.0, 3.0);
    // 谷の底に沿う向きでは変わらず、横切る向きでは n²t²
    let valley = "f(x)=( @sum(i,1,n) x_(i)-1)^(2)";
    value(&format!("{valley} ; g(t)=f(e_1+t(e_1-e_2))"), "g(3)", 5.0, 0.0);
    value(&format!("{valley} ; h(t)=f(e_1+t(1,…,1))"), "h(3)", 5.0, 225.0);
}

/// 縦ベクトルとして定義した単位ベクトルと、その向きの反射 H = I − 2uu^T。2 回で元に戻り、行列式は −1
#[test]
fn a_reflection_along_the_diagonal() {
    let defs = "u=((1)/(sqrt(n)))(1,…,1)^(T) ; H=I_(n)-2uu^(T)";
    for (row, n, want) in [
        ("u^(T)u", 4.0, "1"),
        ("He_1", 4.0, r"\left(\frac{1}{2},-\frac{1}{2},-\frac{1}{2},-\frac{1}{2}\right)"),
        ("H^(2)e_1", 4.0, r"\left(1,0,0,0\right)"),
        ("@det(H)", 5.0, "-1"),
    ] {
        let r = exact(defs, row, n);
        assert!(r.status() == 1 && r.latex() == want, "{row}（n = {n}）: {:?} {:?} ≠ {want}", r.latex(), r.reason());
    }
    // 書いた行列と組の積も、同じ厳密値の道で。成分の数が合わなければ、値を作らない
    let a = "A=⟦1,2;3,4⟧";
    assert_eq!(exact(a, "A(1,0)", 4.0).latex(), r"\left(1,3\right)");
    assert_eq!(exact(a, "Ae_2", 4.0).latex(), r"\left(2,4\right)");
    assert!(exact(a, "A(1,0,0)", 4.0).status() != 1);
}

/// 小数の角で回した点は、成分ごとの近い値も出す。計算の残らない点には付けない
#[test]
fn components_with_decimals_show_near_values() {
    let latex = |row: &str| exact("", row, 4.0).latex();
    let l = latex("(1+cos(1.5707963267948966),2,4+sin(1.5707963267948966))");
    assert!(l.ends_with(r"\approx \left(1,2,5\right)"), "{l}");
    for plain in ["(1.5,2,3)", "(1/3,sqrt(2))"] {
        assert!(!latex(plain).contains("approx"), "{plain}");
    }
}

/// 整数の点の上の最小（平坦トーラスの距離）は、成分ごとに一番近い整数で。直線の距離とは違う
#[test]
fn the_nearest_lattice_point_is_found_by_component() {
    let torus = "p=0.99 {one_n} ; q=0.01 {one_n} ; d(p,q)= @choicemin(m∈ℤ^(n)) @lpnorm(p-q-m,2)";
    for n in [2.0, 5.0] {
        value(torus, "d(p,q)", n, 0.02 * n.sqrt());
        value(torus, "@lpnorm(p-q,2)", n, 0.98 * n.sqrt());
    }
    // 半分の所は、どちらの整数でも同じ。大きさ 1 のノルムも
    value("", "@choicemin(m∈ℤ^(3)) @lpnorm((0.5,2.25,-1.9)-m,1)", 2.0, 0.85);
    value("", "@min(m; m∈ℤ×ℤ) @norm((0.3,1.6)-m)", 2.0, 0.5);
    // m が 2 倍なら、一番近い整数では決まらない
    assert!(exact("", "@choicemin(m∈ℤ^(2)) @lpnorm((0.5,0.5)-2m,2)", 2.0).approx().first().is_none_or(|v| (v - 0.5f64.sqrt()).abs() < 1e-9));
}

/// ベクトルの床は成分ごと。基本領域の切れ目 a を動かす代表元 x − ⌊x − a𝟏⌋
#[test]
fn floors_of_vectors_go_by_component() {
    let defs = "p=0.99 {one_n} ; q=0.01 {one_n}";
    let by_argument = format!("{defs} ; r(x,a)=x-floor(x-a {{one_n}} )");
    let by_index = format!("{defs} ; R_(a)(x)=x-floor(x-a {{one_n}} )");
    for (point, a, want) in [("p", "0", "0.99"), ("p", "1", "1.99"), ("q", "0", "0.01"), ("q", "0.5", "1.01")] {
        let want = format!(r"\left({want},{want}\right)");
        for (defs, row) in [(&by_argument, format!("r({point},{a})")), (&by_index, format!("R_({a})({point})"))] {
            let got = exact(defs, &row, 2.0);
            assert!(got.latex() == want, "{row}: {} {} ≠ {want}", got.latex(), got.reason());
        }
    }
    assert_eq!(exact("", "floor((1.5,-2.7,3))", 2.0).latex(), r"\left(1,-3,3\right)");
    // 数の関数の列は、今までの読み方
    value("f_(n)(x)=x^(n)", "f_(3)(2)", 2.0, 8.0);
    value("f_(k)(x)=x+k", "f_(3)(2)", 2.0, 5.0);
}
