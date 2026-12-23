//! 教科書の式を、専用の命令を使わずにそのまま書いた行（文書 33）。答えは手計算

#[path = "common/sets.rs"]
mod sets;

use graph_core::eval::Params;
use graph_core::exact::{evaluate, Outcome};
use sets::Sets;

/// 大きな数が打ち消し合う和: 厳密値も、行の数の値も（f64 のままでは 0 になる）
#[test]
fn cancelled_sums_keep_their_value() {
    for (row, value) in [
        ("3^(50)+2-3^(50)", 2.0),
        ("7-10^(30)+10^(30)", 7.0),
        ("sqrt(5^(40)+9-5^(40))", 3.0),
        ("(10^(18)+1)^(2)-10^(36)-2*10^(18)", 1.0),
        ("0.1+0.2-0.3", 0.0),
    ] {
        let r = evaluate(row, &Params::new());
        assert!(matches!(r.outcome, Outcome::Found(_)), "{row}: {:?}", r.outcome);
        assert_eq!(r.approx.map(|v| v.0), Some(value), "{row}");
        let shown = Sets::new().mesh(row).values();
        // 形・個数・長さ・数値か・全部の個数の後に、実部と虚部
        assert_eq!(shown[5..], [value, 0.0], "{row}");
    }
}

/// 極形式の大きさと e が、つながって別の命令にならない
#[test]
fn polar_forms_do_not_glue_commands() {
    let r = graph_core::exact_eval("ln(-1)", "", "", &[], 0.0);
    assert_eq!(r.polar(), r"\pi e^{\frac{\pi}{2}i}");
}
