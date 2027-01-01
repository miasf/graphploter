//! 特殊関数と同じ字の名前（$P_n$・$J$・$K$）を自分で決めた行は、特殊関数と読まない。教科書の定義の行の下では、特殊関数のまま
//! （textbook/special_rules.rs の own_letter）。画面は、自分で決めた名前を `P_2(3)`、決めていないルジャンドル多項式を `P_(2)(3)` と渡す

#[path = "common/view.rs"]
mod view;

use view::Sheet;

fn kind(rows: &[&str], at: usize) -> String {
    match Sheet::new(rows).set("line", true).read(at) {
        Ok(l) => l.kind,
        Err(e) => format!("誤り: {e}"),
    }
}

#[test]
fn own_families_keep_their_meaning() {
    for (rows, want) in [
        (["P_(n)(x)=x^(n)", "P_2(3)=9"], "（真）"),
        (["P_(n)(x)=x^(n)", "P_2(3)=13"], "（偽）"),
        (["H_(n)(x)=nx", "H_2(1)=2"], "（真）"),
        (["H_(n)(x)=nx", "H_2(1)=3"], "（偽）"),
    ] {
        let k = kind(&rows, 1);
        assert!(k.contains(want), "{rows:?}: {k}");
    }
}

/// 定義の行そのものを、偽と言わない
#[test]
fn definitions_are_not_judged_as_special_functions() {
    for row in ["J(x)= @sum(k,0,∞) ((((-1)^(k))/((k!)^(2)))((x/2))^(2k))", "K(t)= ln @int(x,0,∞)(e^(tx)e^(-x))", "P(x)=x^(2)+1"] {
        let k = kind(&[row], 0);
        assert!(!k.contains("（偽）"), "{row}: {k}");
    }
}

/// 名前を決めていないときは、ルジャンドル・ベッセルのまま
#[test]
fn undeclared_letters_are_still_special() {
    for (row, want) in [("P_(2)(3)=13", "（真）"), ("P_(2)(3)=9", "（偽）"), ("J_(0)(0)=2", "（偽）")] {
        let k = kind(&[row], 0);
        assert!(k.contains(want), "{row}: {k}");
    }
}
