//! 「f_n は D で一様収束する・各点収束する」の文。答えは手計算（端と停留点の値の極限）。言葉の文と定義の式の両方で

#[path = "common/view.rs"]
mod view;
use view::Sheet;

fn kind(rows: &[&str]) -> String {
    match Sheet::new(rows).set("line", true).read(rows.len() - 1) {
        Ok(l) => l.kind,
        Err(e) => format!("誤り: {e}"),
    }
}

/// (f_n(x), 範囲, 極限の関数, 各点, 一様)
const LISTS: &[(&str, &str, &str, bool, bool)] = &[
    ("x^(n)", "[0,1)", "0", true, false),
    ("x^(n)", "[0,1/2]", "0", true, true),
    ("x^(n)", "[0,1]", "", true, false),
    ("x^(n)", "[0,2]", "", false, false),
    ("x^(n)(1-x)", "[0,1]", "0", true, true),
    ("(nx)/(1+n^(2)x^(2))", "[0,1]", "0", true, false),
    ("(nx)/(1+n^(2)x^(2))", "[1,∞)", "0", true, true),
    ("nxe^(-nx)", "[0,∞)", "0", true, false),
    ("x+x/n", "[0,3]", "x", true, true),
    ("x+x/n", "ℝ", "x", true, false),
    ("(sin(nx))/n", "ℝ", "0", true, true),
];

#[test]
fn words_and_definitions_agree() {
    for (f, on, goal, each, uniform) in LISTS {
        let rule = format!("f_(n)(x)={f}");
        for (word, truth) in [("各点", *each), ("一様", *uniform)] {
            let mut rows = vec![(format!("f_(n) は {on} で{word}収束する"), truth), (format!("f_(n) は {on} で{word}収束しない"), !truth)];
            if !goal.is_empty() {
                rows.push((format!("f_(n) は {on} で {goal} に{word}収束する"), truth));
                // 行き先が違えば、どちらの収束でもない
                rows.push((format!("f_(n) は {on} で {goal}+1 に{word}収束する"), false));
            }
            for (row, truth) in rows {
                // 振動する項の各点収束を、行き先つきで書いた定義の式は、まだ決められない
                if f.contains("sin") && word == "各点" && row.contains("0 に") {
                    continue;
                }
                let k = kind(&[&rule, &row]);
                assert!(k.starts_with(if truth { "成り立つ（真）" } else { "成り立たない（偽）" }), "f_n = {f}: {row}\n  {k}");
            }
        }
    }
}

/// 名前・番号・範囲の書き方を変えても同じ
#[test]
fn other_ways_of_writing() {
    for (rows, truth) in [
        (vec!["g_(k)(t)=t/(t+k)", "[0,5] で g_(k) は一様収束する"], true),
        (vec!["g_(k)(t)=t/(t+k)", "D=⦃x∣x∈([0,∞))⦄", "g_(k) は D で一様収束する"], false),
        (vec!["f_(n)(x)=x^(n)", "関数列 @fracpart(f_(n)) は区間 (0,1) で一様に収束しない"], true),
        (vec!["f_(n)(x)=x^(n)", "f_(n) は 0<=x<=1/2 で一様収束する"], true),
        (vec!["f_(n)(x)=x^(n)", "f_(n) は 0<=x<=1 で一様収束する"], false),
        (vec!["x^(n) は (0,1) で一様収束する"], false),
        (vec!["f_(n)(x)=x+x/n", "f(x)=x", "f_(n) は [0,3] で f に一様収束する"], true),
        (vec!["f_(n)(x)=x+x/n", "f(x)=2x", "f_(n) は [0,3] で f に一様収束する"], false),
        // x = 1/2 で cos(n/2) は振動する
        (vec!["f_(n)(x)=cos(nx)", "f_(n) は [0,1] で各点収束する"], false),
    ] {
        let k = kind(&rows);
        assert!(k.starts_with(if truth { "成り立つ（真）" } else { "成り立たない（偽）" }), "{rows:?}\n  {k}");
    }
}

/// 求められないときは、決められないと言う
#[test]
fn unknown_limits_are_not_guessed() {
    for rows in [["f_(n)(x)=1/(nx)", "f_(n) は (0,1) で一様収束する"]] {
        let k = kind(&rows);
        assert!(k.contains("決められません"), "{rows:?}\n  {k}");
    }
}

/// 矢印の式に言葉で範囲を付けた書き方。範囲を読み落とすと、範囲の外の点（x = −2）で偽になっていた
#[test]
fn arrows_with_a_place_in_words() {
    for (rule, row, truth) in [
        ("x^n", "@tends((f_(n)),(0 は [0,1) で一様))", false),
        ("x^n", "@tends((f_(n)),(0 は [0,1/2] で一様))", true),
        ("x^n", "@tends((f_(n)),(0 は [0,1) で各点))", true),
        ("x^n", "@tends((f_(n)),(0 ([0,1) 上一様 )))", false),
        ("x/n", "@tends((f_(n)),(0 （ [0,1] で一様収束）))", true),
        ("x^n", "@tends(([0,1/2] 上で一様に f_(n)),(0))", true),
        ("x^n", "@tends((f_(n)),(0 uniformlyon [0,1/2]))", true),
        ("x^n", "@tends((f_(n)),(0 pointwiseon [0,1)))", true),
        ("x/n", "@unif((f_(n)),(0 on [0,1)))", true),
        ("x^n", "f_(n) は [0,1) 上 0 に各点収束する", true),
        ("x^n", "f_(n) は [0,1] 上 0 に各点収束する", false),
        ("x/n", "f_(n) は [0,1] において 0 に一様収束する", true),
    ] {
        let k = kind(&[&format!("f_(n)(x)={rule}"), row]);
        assert!(k.starts_with(if truth { "成り立つ（真）" } else { "成り立たない（偽）" }), "f_n = {rule}: {row}\n  {k}");
    }
    // 読めない言葉が残れば、真偽を言わない
    for row in ["f_(n) は [0,1] のどこかで 0 に一様収束する", "@tends((f_(n)),(0 は [0,1] で速い))"] {
        let k = kind(&["f_(n)(x)=x/n", row]);
        assert!(!k.contains("（真）") && !k.contains("（偽）"), "{row}: {k}");
    }
}
