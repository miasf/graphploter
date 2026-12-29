//! 座標でない文字 1 つの方程式 $s^2-5s+6=0$ の行は、解を答える

#[path = "common/view.rs"]
mod view;
use view::Sheet;

fn kind(rows: &[&str], k: usize) -> String {
    Sheet::new(rows).set("line", true).read(k).map(|l| l.kind).unwrap_or_else(|e| format!("誤り: {e}"))
}

#[test]
fn equations_in_a_letter() {
    for (row, want) in [
        ("t^2=4", "実数の解は 2 個: t = -2、2"),
        ("s^2-5s+6=0", "実数の解は 2 個: s = 2、3"),
        ("m+3=7", "実数の解は 1 個: m = 4"),
        ("2^k=8", "実数の解は 1 個: k = 3"),
        ("s^2+1=0", "実数の解はありません"),
        ("abs(t-1)=3", "実数の解は 2 個: t = -2、4"),
        ("sin(t)=1/2", "解は下の厳密な答えに"),
    ] {
        let got = kind(&[row], 0);
        assert!(got.contains(want), "{row}: {got}");
    }
}

/// 値を決める行・文字が 2 つ以上の行・座標の方程式・恒等式は、今までどおり
#[test]
fn other_rows_are_unchanged() {
    for row in ["a+b=3", "x^2=4", "(s+1)^2=s^2+2s+1", "s=3", "t^2=x"] {
        let got = kind(&[row], 0);
        assert!(!got.contains("図の座標ではない文字"), "{row}: {got}");
    }
    // スライダーの s（画面では `s=2` の行も同じ）は、値を入れた主張のまま
    let slid = Sheet::new(&["s^2=4"]).set("line", true).param("s", 2.0).read(0).map(|l| l.kind).unwrap_or_else(|e| e);
    assert!(!slid.contains("図の座標ではない文字"), "{slid}");
}

/// 厳密な答えの行にも、同じ解が出る
#[test]
fn exact_answers_in_a_letter() {
    for (row, want) in [("s^2=2", r"s=\pm\sqrt{2}"), ("t^2=4", r"t=\pm2"), ("sin(t)=1/2", r"n\in\mathbb{Z}")] {
        let got = graph_core::exact_eval(row, "", "", &[], "", 0.0).latex();
        println!("{row}: {got:?}");
        assert!(got.to_string().replace(' ', "").contains(want), "{row}: {got:?}");
    }
}
