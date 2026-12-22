//! 選んだ元（文書 28 の RL1。`core/src/views/choice.rs`）のテスト。RL0 では、今までの読みが変わらないことを見る
#[path = "common/view.rs"]
mod view;

use view::Sheet;

const DELTA: &str = "{Delta} =[0,0.3,0.5,1]";

#[test]
fn numbered_choice_is_not_ready() {
    let e = Sheet::new(&[DELTA, "{zeta}_(k)∈[x_(k-1),x_(k)]"]).error(1);
    assert!(e.contains("代表点") && e.contains("準備中"), "{e}");
}

#[test]
fn usual_readings_stay() {
    // 決めてある名前・座標の所属は、今までの行のまま（分割の行があっても同じ）
    for (row, name) in [("c∈[0,1]", "c"), ("x∈[0,1]", ""), ("(x,y)∈⦃(x,y)∣x<y⦄", "")] {
        let kind = |rows: &[&str]| {
            let s = Sheet::new(rows);
            if name.is_empty() { s } else { s.param(name, 0.5) }.read(0).map(|l| l.kind)
        };
        assert_eq!(kind(&[row]), kind(&[row, DELTA]), "{row}");
    }
    // 手で書いた代表点の並びは、数の並び（番号は 1 から）。0.1²·0.3 + 0.4²·0.2 + 0.9²·0.5 = 0.44
    let rows = ["{zeta}=[0.1,0.4,0.9]", DELTA, "y=@sum(k,1,3) {zeta}_(k)^(2) @lap x_(k)"];
    assert!((Sheet::new(&rows).graph(2, &[0.0])[0] - 0.44).abs() < 1e-12);
}
