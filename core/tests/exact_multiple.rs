//! 重積分・線積分・面積分の厳密値（計画 `docs/plan-exact-areas.md` の IG3）。答えの形の表は `exact_cases/vector.tsv`（`exact.rs`）。
//! ここでは計画の完了の例、グリーン・ガウス・ストークスの定理の両辺、数値の道を壊していないことを確かめる

use graph_core::eval::Params;
use graph_core::exact::{evaluate, Outcome};
use num_complex::Complex64;

fn run(src: &str, params: &Params) -> graph_core::exact::Report {
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse("", params));
    evaluate(src, params)
}

fn found(src: &str) -> String {
    let r = run(src, &Params::new());
    match r.outcome {
        Outcome::Found(_) => r.latex,
        other => panic!("{src}: 見つからない（{other:?}）"),
    }
}

#[test]
fn completion_examples() {
    // 計画の完了の条件の例
    assert_eq!(found("@int(x,0,1)(@int(y,0,1-x)(x y))"), r"\frac{1}{24}");
    assert_eq!(found("@intset((x,y),-∞<=x<=∞,-∞<=y<=∞; {d_A})(e^(-x^(2)-y^(2)))"), r"\pi");
    assert_eq!(found("@intset(( cos t, sin t),0<=t<=2 pi; {vec},{d_r})((-y,x))"), r"2\pi");
    assert_eq!(found("@intset((x,y,z),x^(2)+y^(2)+z^(2)=1; {vec},{d_S})((x,y,z))"), r"4\pi");
    assert_eq!(found("@intset((x,y,z),x^(2)+y^(2)+z^(2)<=1; {d_V})(3)"), r"4\pi");
}

#[test]
fn theorems_both_sides() {
    // グリーン: ∮_{∂D} (−y dx + x dy) = ∬_D (∂Q/∂x − ∂P/∂y) dA = ∬_D 2 dA（媒介変数の形と陰の形の両方の境界）
    let disk = found("@intset((x,y),x^(2)+y^(2)<=1; {d_A})(2)");
    assert_eq!(disk, r"2\pi");
    assert_eq!(found("@intset(( cos t, sin t),0<=t<=2 pi; {vec},{d_r})((-y,x))"), disk);
    assert_eq!(found("@intset((x,y),x^(2)+y^(2)=1; {vec},{d_r})((-y,x))"), disk);
    // 楕円でも（面積 6π の 2 倍）
    assert_eq!(found("@intset((x,y),x^(2)/4+y^(2)/9=1; {vec},{d_r})((-y,x))"), found("@intset((x,y),x^(2)/4+y^(2)/9<=1; {d_A})(2)"));
    // ガウス: 単位球面の外向きの流束 = 球の上の div の積分。媒介変数の形の球面でも同じ
    let ball = found("@intset((x,y,z),x^(2)+y^(2)+z^(2)<=1; {d_V})(@div((x,y,z)))");
    assert_eq!(ball, r"4\pi");
    assert_eq!(found("@intset((x,y,z),x^(2)+y^(2)+z^(2)=1; {vec},{d_S})((x,y,z))"), ball);
    assert_eq!(found("@intset((sin u cos v, sin u sin v, cos u),0<=u<=pi,0<=v<=2 pi; {vec},{d_S})((x,y,z))"), ball);
    // ストークス: 単位円の周の線積分 = 上半球面の rot の流束（上向き）
    let circle = found("@intset(( cos t, sin t,0),0<=t<=2 pi; {vec},{d_r})((-y,x,z))");
    assert_eq!(circle, r"2\pi");
    assert_eq!(found("@intset((x,y,z),x^(2)+y^(2)+z^(2)=1,z>=0; {vec},{d_S})(@rot((-y,x,z)))"), circle);
    // 両辺の差を 1 つの式で
    assert_eq!(
        found("@intset((x,y,z),x^(2)+y^(2)+z^(2)=1; {vec},{d_S})((x,y,z)) - @intset((x,y,z),x^(2)+y^(2)+z^(2)<=1; {d_V})(3)"),
        "0"
    );
}

#[test]
fn reversed_orientation() {
    // {rev} は向きを逆にする（向きの付いた積分だけ）
    assert_eq!(found("@intset((x,y),x^(2)+y^(2)=1; {vec},{d_r},{rev})((-y,x))"), r"-2\pi");
    assert_eq!(found("@intset(( cos t, sin t),0<=t<=2 pi; {d_s})(1)"), r"2\pi");
}

#[test]
fn order_swap() {
    // 内側の原始関数が初等関数で書けないときは、範囲を不等式に直して順序を替える
    assert_eq!(found("@int(y,0,1)(@int(x,y,1)(e^(x^2)))"), r"\frac{e}{2}-\frac{1}{2}");
}

#[test]
fn numeric_path_is_unchanged() {
    // 数値の道（f64）の値は今までどおり（|x|+|y| ≤ 1 は、2026-12-11 から厳密値の道でも見つかる。下の absolute_value_region_is_split_by_signs）
    for (src, want) in [
        ("@intset((x,y),x^(2)+y^(2)<=1; {d_A})(1)", std::f64::consts::PI),
        ("@intset((x,y),abs(x)+abs(y)<=1; {d_A})(1)", 2.0),
        ("@intset(( cos t, sin t),0<=t<=2 pi; {vec},{d_r})((-y,x))", 2.0 * std::f64::consts::PI),
        ("@int(x,0,1)(@int(y,0,1-x)(x y))", 1.0 / 24.0),
    ] {
        let v = graph_core::equation::eval_constant(src).unwrap_or_else(|e| panic!("{src}: {e}"));
        assert!((v - want).abs() < 1e-6, "{src}: {v}");
    }
}

#[test]
fn slider_in_the_integrand() {
    // 中身のスライダーは今の値
    let mut p = Params::new();
    p.insert("a".into(), Complex64::new(3.0, 0.0));
    let r = run("@int(x,0,1)(@int(y,0,1)(a x y))", &p);
    assert!(matches!(r.outcome, Outcome::Found(_)), "{:?}", r.outcome);
    assert_eq!(r.latex, r"\frac{3}{4}");
}

/// 条件に座標の絶対値がある領域（|x| + |y| ≤ 1 の正方形）は、中身の符号で 4 つの三角形に分けて足す（2026-12-11 に利用者が決めた）。
/// 中身の同じ絶対値（|x|）も符号を決めて外す
#[test]
fn absolute_value_region_is_split_by_signs() {
    assert_eq!(found("@intset((x,y),abs(x)+abs(y)<=1; {d_A})(1)"), "2");
    assert_eq!(found("@intset((x,y),abs(x)+abs(y)<=1; {d_A})(x^(2))"), r"\frac{1}{3}");
    assert_eq!(found("@intset((x,y),abs(x)+abs(y)<=1; {d_A})(abs(x))"), r"\frac{2}{3}");
    // 1 つだけ絶対値（|x| ≤ y ≤ 1 の三角形。面積 1）・中身が 1 次式（|x − y| ≤ 1 かつ 0 ≤ x, y ≤ 1。面積 1）
    assert_eq!(found("@intset((x,y),abs(x)<=y<=1; {d_A})(1)"), "1");
    assert_eq!(found("@intset((x,y),abs(x-y)<=1,0<=x<=1,0<=y<=1; {d_A})(1)"), "1");
    // 立体: |x| + |y| + |z| ≤ 1 の正八面体の体積 4/3
    assert_eq!(found("@intset((x,y,z),abs(x)+abs(y)+abs(z)<=1; {d_V})(1)"), r"\frac{4}{3}");
}
