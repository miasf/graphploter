//! 教科書の定義の式をそのまま書いた行（確率と統計・漸化式・離散数学・数論・環と群）が、手計算で決めた答えになるか。
//!
//! 表 `data/defined_*.tsv`（番号・分野・行（LaTeX）・答え・理由）の行を、画面が計算エンジンの文に直したもの（`data/defined_*.txt`。
//! web の `latexDefined.test.ts` が、今の変換と同じかを見る）で流す。「真?」「偽?」は、まだ決められない行で、反対を言わないことだけを見る
#[path = "common/sets.rs"]
mod sets;
#[path = "common/view.rs"]
mod view;

use view::Sheet;

macro_rules! tables {
    ($($name:ident)*) => {
        $(
            #[test]
            fn $name() {
                sets::check_table(include_str!(concat!("data/", stringify!($name), ".tsv")), include_str!(concat!("data/", stringify!($name), ".txt")));
            }
        )*
    };
}

tables!(defined_probability defined_recurrences defined_counting defined_numbers defined_groups defined_more);

/// 終わりの行の種類の文（真偽）
fn read(rows: &[&str]) -> String {
    match Sheet::new(rows).set("line", true).read(rows.len() - 1) {
        Ok(l) => l.kind,
        Err(e) => format!("誤り: {e}"),
    }
}

/// スライダーで真偽が入れ替わっても、曲線の図の注の数は同じ（下の行が揺れない）
#[test]
fn a_slider_does_not_change_the_number_of_notes() {
    let row = "@forall(a∈(0,∞)) @prob(@cases(1,abs(X)>=a;0)) <=((c)/(a^(2)))";
    let look = |c: f64| {
        let s = Sheet::new(&["X∼N(0,1)", row]).set("line", true).param("c", c);
        (s.kind(1), s.scene(1).notes.len())
    };
    let ((no, few), (yes, many)) = (look(0.3), look(1.0));
    assert!(no.contains("（偽）") && yes.contains("（真）"), "{no} / {yes}");
    assert_eq!(few, many);
}

/// 決められない・値の無いものを、真とも偽とも言わない
#[test]
fn undecided_rows_do_not_claim_a_truth() {
    for rows in [
        // 近似の値だけでは、等しいと言わない（右辺は e の 12 桁）
        &["@sum(k,0,∞) ((1)/(k!))=2.718281828459"][..],
        // 発散する積分
        &["X∼ {Exp} (2)", "E[X]=@int(x,0,∞)(@prob(@cases(1,X<=x;0)))"],
        // 代表元の取り方で値の変わる「写像」には、核が無い
        &["@quotmap(f;ℤ/6ℤ;ℤ/5ℤ;x;2x)", "@ker f=⦃0⦄"],
    ] {
        let got = read(rows);
        assert!(!got.contains("成り立つ（真）"), "{rows:?}: {got}");
    }
}
