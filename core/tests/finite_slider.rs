//! 有限集合の条件・台にスライダーの文字を使った行が、その文字を「使った」と返すこと。
//! 点の所属は数にしてしまうので、数え忘れると、スライダーを動かしても画面の行が計算し直されない（前は点が変わらなかった）
#[path = "common/view.rs"]
mod view;

use graph_core::equation::Plot;
use view::Sheet;

/// k 行目が描く点の数。スライダー m を使ったと返すことも確かめる
fn count(rows: &[&str], k: usize, m: f64) -> usize {
    let look = Sheet::new(rows).param("m", m).read(k).unwrap_or_else(|e| panic!("{}: {e}", rows[k]));
    assert!(look.used_params.contains(&"m".to_string()), "{}: 使った名前 {:?}", rows[k], look.used_params);
    match look.plot {
        Plot::Points { points, .. } => points.len(),
        _ => panic!("{} が点の行でない（{}）", rows[k], look.kind),
    }
}

#[test]
fn sliders_in_a_finite_set_are_reported() {
    // 条件に m（整数・半端な値）: a + m = b
    let direct = ["A=⦃1,2,3⦄", "⦃(a,b)∣((a,b)∈A×A)∧(a+m=b)⦄"];
    assert_eq!([1.0, 2.0, 3.0, 0.5].map(|m| count(&direct, 1, m)), [2, 1, 0, 0]);
    // 名前のある集合を通す・関数の本体の m を通す
    let named = ["A=⦃1,2,3⦄", "P=⦃(a,b)∣((a,b)∈A×A)∧(a+m=b)⦄", "P"];
    assert_eq!([1.0, 2.0, 3.0].map(|m| count(&named, 2, m)), [2, 1, 0]);
    let through = ["A=⦃1,2,3⦄", "f(x)=x+m", "⦃(a,b)∣((a,b)∈A×A)∧(f(a)=b)⦄"];
    assert_eq!([1.0, 2.0, 3.0].map(|m| count(&through, 2, m)), [2, 1, 0]);
    // 不等式・台の要素
    let order = ["A=⦃1,2,3⦄", "⦃(a,b)∣((a,b)∈A×A)∧(a*b>m)⦄"];
    assert_eq!([0.0, 3.0, 9.0].map(|m| count(&order, 1, m)), [9, 4, 0]);
    let carrier = ["A=⦃1,m⦄", "⦃(a,b)∣((a,b)∈A×A)∧(a<b)⦄"];
    assert_eq!([1.0, 2.0].map(|m| count(&carrier, 1, m)), [0, 1]);
}
