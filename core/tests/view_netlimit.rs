//! 量が近づく極限（文書 28 の RL3・RL6。`core/src/netlimit.rs`）のテスト。RL0 では、分割の極限が名指しの誤りになることと、今までの極限が変わらないことを見る
#[path = "common/view.rs"]
mod view;

use view::Sheet;

const DELTA: &str = "{Delta} =[0,0.3,0.5,1]";

#[test]
fn limits_over_partitions_are_not_ready() {
    for q in ["abs( {Delta} )", "@norm({Delta})", "d( {Delta} )", " @mesh(x) "] {
        for row in [format!("@mlim(({q}),(0)) x_1"), format!("y=@mlim(({q}),(0)) x_1")] {
            let e = Sheet::new(&[DELTA, &row]).error(1);
            assert!(e.contains("lim_{|Δ|→0}") && e.contains("準備中"), "{row}: {e}");
        }
    }
}

#[test]
fn usual_limits_stay() {
    // sin h / h → 1（|h| → 0）、(x² − 1)/(x − 1) → 2（2x → 2）
    let at = |rows: &[&str]| Sheet::new(rows).graph(rows.len() - 1, &[0.0])[0];
    for rows in [&["y=@mlim((abs(h)),(0)) ((sin h)/(h))"][..], &[DELTA, "y=@mlim((abs(h)),(0)) ((sin h)/(h))"]] {
        assert!((at(rows) - 1.0).abs() < 1e-6);
    }
    assert!((at(&["y=@mlim((2x),(2)) ((x^(2)-1)/(x-1))"]) - 2.0).abs() < 1e-6);
    assert!((at(&["y=@lim(n,∞) (1+1/n)^(n)"]) - std::f64::consts::E).abs() < 1e-6);
}
