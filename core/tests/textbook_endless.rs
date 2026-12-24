//! 終わりの無い列挙 {1, 2, 3, …}（文書 34 の NS7 の A）。答えは手計算。
//!
//! 文は、画面が送る形で書く。新しい行の定義は `A=(⦃1,2,3,…⦄)`、保存した行は `A=⦃1,2,3,…⦄`

#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

#[track_caller]
fn truths(s: &Sets, rows: &[(&str, bool)]) {
    for (row, v) in rows {
        let got = s.read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
        assert!(got.contains(if *v { "（真）" } else { "（偽）" }), "{row}: {got}");
    }
}

/// `list` に名前を付けたとき（新しい行・保存した行）と、直に書いたときの所属が、どれも同じ
#[track_caller]
fn members(list: &str, yes: &[&str], no: &[&str]) {
    let named = [Sets::new().def(&format!("A=({list})")), Sets::new().def(&format!("A={list}"))];
    for (points, v) in [(yes, true), (no, false)] {
        for p in points {
            for s in &named {
                truths(s, &[(&format!("{p}∈A"), v)]);
            }
            truths(&Sets::new(), &[(&format!("{p}∈{list}"), v)]);
        }
    }
}

#[test]
fn arithmetic_lists() {
    members("⦃1,2,3,…⦄", &["1", "7", "10000"], &["0", "-1", "1/2"]);
    members("⦃0,1,2,…⦄", &["0", "3"], &["-1"]);
    members("⦃2,4,6,…⦄", &["2", "100"], &["7", "0"]);
    members("⦃1,4,7,10,…⦄", &["1", "31"], &["-2", "3"]);
    members("⦃5,4,3,…⦄", &["5", "-100"], &["6", "9/2"]);
    members("⦃-3,-6,-9,…⦄", &["-300"], &["0", "-4"]);
    members("⦃…,-2,-1,0,1,2,…⦄", &["-50", "0", "50"], &["1/3"]);
    members("⦃…,-3,0,3,…⦄", &["-9", "0", "300"], &["-10", "1"]);
    members("⦃…,3,4,5⦄", &["5", "-6"], &["6"]);
    members("⦃((1)/(2)),((3)/(2)),((5)/(2)),…⦄", &["7/2"], &["3", "-1/2"]);
    members("⦃0.1,0.2,0.3,…⦄", &["0.4", "7"], &["0.45", "0"]);
    // 値が分数にならない並び
    members("⦃0,pi,2 pi,…⦄", &["3pi", "0"], &["-pi", "3"]);
}

#[test]
fn plus_and_minus() {
    members("⦃0,±1,±2,…⦄", &["-7", "0", "7"], &["1/2"]);
    members("⦃0,±2,±4,…⦄", &["-6"], &["3"]);
    members("⦃±1,±3,±5,…⦄", &["-7", "9"], &["0", "2"]);
    // 折り返しの間隔が違うもの
    members("⦃±1,±5,±9,…⦄", &["-5", "5", "-1"], &["3", "-3"]);
}

#[test]
fn sentences_and_claims() {
    let s = Sets::new().def("A=(⦃1,2,3,…⦄)").def("E=(⦃2,4,6,…⦄)").def("Z=(⦃…,-1,0,1,…⦄)");
    truths(&s, &[
        ("@forall(x∈A) x+1∈A", true),
        ("@forall(x∈A) x-1∈A", false),
        ("@forall(x∈E) x+2∈E", true),
        ("@forall(x∈E) x+1∈E", false),
        ("@forall(x∈Z) -x∈Z", true),
        ("@forall(x∈A) -x∈A", false),
        ("@forall(n∈⦃1,2,3,…⦄) n^(2)>=n", true),
        ("@exists(n∈⦃1,2,3,…⦄) n^(2)=2", false),
        ("E⊆A", true),
        ("A⊆E", false),
        // もう決めた名前の行は、定義でなく等しさの文
        ("A=ℕ", true),
        ("E=ℕ", false),
        ("Z=ℤ", true),
        ("Z=ℕ", false),
        ("A=⦃k∣(k∈ℤ)∧(k>=1)⦄", true),
        ("A=⦃0,1,2,…⦄", false),
        ("⦃0,1,2,…⦄=(ℤ∩[0,∞))", true),
        ("⦃0,1,2,…⦄=ℕ", false),
    ]);
    let u = Sets::new().def("B=(⦃1,2,3,…⦄∪⦃0⦄)").def("C=(⦃1,2,3,…⦄∖⦃4⦄)");
    truths(&u, &[("0∈B", true), ("-1∈B", false), ("5∈C", true), ("4∈C", false)]);
}

/// 定義の行は、定義のまま。注に読み方を書く
#[test]
fn the_rule_is_told() {
    for row in ["A=(⦃1,2,3,…⦄)", "A=⦃1,2,3,…⦄", "⦃1,2,3,…⦄"] {
        let got = Sets::new().read(row).unwrap();
        assert!(got.contains("1 から 1 ずつ増える並び（等差）と読みました"), "{row}: {got}");
    }
    assert!(Sets::new().read("⦃5,3,1,…⦄").unwrap().contains("5 から 2 ずつ減る並び"));
    assert!(Sets::new().read("⦃…,0,3,6,…⦄").unwrap().contains("両側に 3 間隔で"));
    // 使う行には付かない
    assert!(!Sets::new().def("A=(⦃1,2,3,…⦄)").read("7∈A").unwrap().contains("等差"));
}

/// 当てずに、規則を書いてもらう
#[test]
fn no_guessing() {
    for (list, word) in [
        ("⦃1,2,4,…⦄", "等差（同じ数ずつ進む並び）ではない"),
        ("⦃1,2,3,5,…⦄", "等差（同じ数ずつ進む並び）ではない"),
        ("⦃…,-4,-1,0,1,4,…⦄", "等差（同じ数ずつ進む並び）ではない"),
        ("⦃3,3,3,…⦄", "同じ数が並んでいる"),
        ("⦃1,2,…⦄", "3 つ以上並べて"),
        ("⦃…,0,…⦄", "3 つ以上並べて"),
        ("⦃1,2,3,…,7,…⦄", "始めか終わりにだけ"),
        ("⦃0,1,±2,±3,…⦄", "0 のほかの全部に"),
    ] {
        for row in [list.to_string(), format!("A=({list})"), format!("7∈{list}")] {
            let e = Sets::new().error(&row);
            assert!(e.contains(word) && (word.contains("±") || word.contains("始め") || word.contains("0 の") || e.contains("規則を条件で")), "{row}: {e}");
        }
    }
}

/// スライダーの入った並びは、値を変えても付いてくる
#[test]
fn sliders_in_the_list() {
    let s = Sets::new().slider("h", 0.5);
    truths(&s, &[("3∈⦃0,h,2h,…⦄", true), ("3.2∈⦃0,h,2h,…⦄", false)]);
    truths(&Sets::new().slider("h", 0.4), &[("3∈⦃0,h,2h,…⦄", false), ("3.2∈⦃0,h,2h,…⦄", true)]);
    // 同じ名前のスライダー k があっても、動かす文字と混ざらない
    truths(&Sets::new().slider("k", 3.0), &[("8∈⦃2,4,6,…⦄", true), ("k∈⦃2,4,6,…⦄", false)]);
}

/// 図は点の並び
#[test]
fn drawn_as_points() {
    let seen = |s: &Sets, row: &str| s.shape(row).xs().into_iter().filter(|x| x.abs() <= 5.0).collect::<Vec<_>>();
    assert_eq!(seen(&Sets::new(), "⦃1,2,3,…⦄"), [1.0, 2.0, 3.0, 4.0, 5.0]);
    assert_eq!(seen(&Sets::new().def("A=(⦃…,-3,0,3,…⦄)"), "A"), [-3.0, 0.0, 3.0]);
}
